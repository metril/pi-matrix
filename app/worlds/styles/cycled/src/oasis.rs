// Converted from the JS world "oasis" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("oasis.bin");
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
    oas_: JC<R<S5>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), oas_: Ld::ld(r) } } }
pub struct S4 {
    act_: Cell<f64>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { act_: Ld::ld(r) } } }
pub struct S5 {
    /// el bx by wind dr sw fl acc smt lx ly sa rot cr hot tw g0 hr ka gt ft wp mt dd wx bow bi et en dt_ dn aft ss sb dv sg rk lean fr dry
    d: [Cell<f64>; 40],
    x: Extra<f64>,
    p_: JC<Arr<f64>>,
    rp_: JC<Arr<f64>>,
    sm_: JC<Arr<f64>>,
    wt_: JC<Ta<f64>>,
    hw_: JC<Arr<f64>>,
    g_: JC<Ta<f64>>,
    sc_: Cell<Sym>,
    sf_: JC<R<S11>>,
    rn_: JC<Arr<R<S12>>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), p_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), wt_: Ld::ld(r), hw_: Ld::ld(r), g_: Ld::ld(r), sc_: Ld::ld(r), sf_: Ld::ld(r), rn_: Ld::ld(r) } } }
static K_S5: [Sym; 40] = [Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(201), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(204), Sym(139), Sym(140), Sym(138), Sym(202), Sym(203), Sym(205), Sym(240)];
#[inline] fn K_S5_(k: Sym) -> Option<usize> { match k.0 { 209 => Some(0), 210 => Some(1), 211 => Some(2), 212 => Some(3), 213 => Some(4), 214 => Some(5), 201 => Some(6), 215 => Some(7), 216 => Some(8), 217 => Some(9), 218 => Some(10), 219 => Some(11), 220 => Some(12), 221 => Some(13), 222 => Some(14), 223 => Some(15), 224 => Some(16), 225 => Some(17), 226 => Some(18), 227 => Some(19), 228 => Some(20), 229 => Some(21), 230 => Some(22), 231 => Some(23), 232 => Some(24), 233 => Some(25), 234 => Some(26), 235 => Some(27), 236 => Some(28), 237 => Some(29), 238 => Some(30), 239 => Some(31), 204 => Some(32), 139 => Some(33), 140 => Some(34), 138 => Some(35), 202 => Some(36), 203 => Some(37), 205 => Some(38), 240 => Some(39), _ => None } }
impl S5 {
    fn dg(&self, k: Sym) -> f64 { match K_S5_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S5_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S6 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S27>>,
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
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S5>>,
    el_: Cell<f64>,
    sky_: JC<Arr<Arr<f64>>>,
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
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S9 {
    a_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { a_: Ld::ld(r) } } }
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
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S12 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    r_: Cell<f64>,
    k_: Cell<f64>,
    b_: Cell<f64>,
    g_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), k_: Ld::ld(r), b_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S13 {
    /// day dusk night
    d: [JC<R<S10>>; 3],
    x: Extra<R<S10>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S13: [Sym; 3] = [Sym(241), Sym(242), Sym(243)];
#[inline] fn K_S13_(k: Sym) -> Option<usize> { match k.0 { 241 => Some(0), 242 => Some(1), 243 => Some(2), _ => None } }
impl S13 {
    fn dg(&self, k: Sym) -> R<S10> { match K_S13_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S10>) { match K_S13_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S14 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S15 {
    m_: JC<Ta<u8>>,
    S_: JC<Arr<Ta<u8>>>,
    z_: JC<Ta<f32>>,
    sn_: JC<Ta<f32>>,
    ha_: JC<Ta<f32>>,
    sl_: JC<Ta<f32>>,
    gr_: JC<Ta<f32>>,
    wd_: JC<Ta<f32>>,
    wt_: JC<Ta<f32>>,
    gm_: JC<Ta<u8>>,
    gs_: JC<Ta<u8>>,
    pp_: JC<Ta<f32>>,
    pb_: JC<Ta<f32>>,
    pa_: JC<Ta<f32>>,
    hol_: JC<Arr<f64>>,
    rip_: JC<Ta<u8>>,
    nb_: JC<Ta<f32>>,
    st_: JC<Ta<f32>>,
    ds_: JC<Ta<f32>>,
    tx_: JC<Ta<f32>>,
    bw_: JC<Ta<f32>>,
    yl_: JC<Ta<f32>>,
    ct_: JC<Ta<f32>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { m_: Ld::ld(r), S_: Ld::ld(r), z_: Ld::ld(r), sn_: Ld::ld(r), ha_: Ld::ld(r), sl_: Ld::ld(r), gr_: Ld::ld(r), wd_: Ld::ld(r), wt_: Ld::ld(r), gm_: Ld::ld(r), gs_: Ld::ld(r), pp_: Ld::ld(r), pb_: Ld::ld(r), pa_: Ld::ld(r), hol_: Ld::ld(r), rip_: Ld::ld(r), nb_: Ld::ld(r), st_: Ld::ld(r), ds_: Ld::ld(r), tx_: Ld::ld(r), bw_: Ld::ld(r), yl_: Ld::ld(r), ct_: Ld::ld(r) } } }
pub struct S16 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S18>>; 12],
    x: Extra<R<S18>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(170), Sym(132), Sym(137), Sym(171), Sym(172), Sym(131), Sym(145), Sym(130)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 170 => Some(4), 132 => Some(5), 137 => Some(6), 171 => Some(7), 172 => Some(8), 131 => Some(9), 145 => Some(10), 130 => Some(11), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> R<S18> { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S18>) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    /// day dusk night
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 3] = [Sym(241), Sym(242), Sym(243)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 241 => Some(0), 242 => Some(1), 243 => Some(2), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    /// v bl sm ms su rf cp hz fl sk wc th oc fk sn ps ic xf st sl wt sf hl ha hf gr rn fg sh gl
    d: [Cell<f64>; 30],
    x: Extra<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 30] = [Sym(120), Sym(174), Sym(175), Sym(179), Sym(181), Sym(187), Sym(188), Sym(177), Sym(201), Sym(190), Sym(194), Sym(180), Sym(178), Sym(186), Sym(198), Sym(189), Sym(195), Sym(173), Sym(185), Sym(200), Sym(197), Sym(191), Sym(184), Sym(199), Sym(192), Sym(196), Sym(183), Sym(176), Sym(182), Sym(193)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 120 => Some(0), 174 => Some(1), 175 => Some(2), 179 => Some(3), 181 => Some(4), 187 => Some(5), 188 => Some(6), 177 => Some(7), 201 => Some(8), 190 => Some(9), 194 => Some(10), 180 => Some(11), 178 => Some(12), 186 => Some(13), 198 => Some(14), 189 => Some(15), 195 => Some(16), 173 => Some(17), 185 => Some(18), 200 => Some(19), 197 => Some(20), 191 => Some(21), 184 => Some(22), 199 => Some(23), 192 => Some(24), 196 => Some(25), 183 => Some(26), 176 => Some(27), 182 => Some(28), 193 => Some(29), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> f64 { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    /// v xf bl sm fg hz oc ms th su sh rn hl st fk rf cp ps sk sf hf gl wc ic gr wt sn ha sl fl
    d: [Cell<f64>; 30],
    x: Extra<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 30] = [Sym(120), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 120 => Some(0), 173 => Some(1), 174 => Some(2), 175 => Some(3), 176 => Some(4), 177 => Some(5), 178 => Some(6), 179 => Some(7), 180 => Some(8), 181 => Some(9), 182 => Some(10), 183 => Some(11), 184 => Some(12), 185 => Some(13), 186 => Some(14), 187 => Some(15), 188 => Some(16), 189 => Some(17), 190 => Some(18), 191 => Some(19), 192 => Some(20), 193 => Some(21), 194 => Some(22), 195 => Some(23), 196 => Some(24), 197 => Some(25), 198 => Some(26), 199 => Some(27), 200 => Some(28), 201 => Some(29), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> f64 { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Arr<[f64; 3]>>>; 12],
    x: Extra<Arr<Arr<[f64; 3]>>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(170), Sym(132), Sym(137), Sym(171), Sym(172), Sym(131), Sym(145), Sym(130)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 170 => Some(4), 132 => Some(5), 137 => Some(6), 171 => Some(7), 172 => Some(8), 131 => Some(9), 145 => Some(10), 130 => Some(11), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> Arr<Arr<[f64; 3]>> { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<[f64; 3]>>) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Sym>>; 12],
    x: Extra<Arr<Sym>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(170), Sym(132), Sym(137), Sym(171), Sym(172), Sym(131), Sym(145), Sym(130)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 170 => Some(4), 132 => Some(5), 137 => Some(6), 171 => Some(7), 172 => Some(8), 131 => Some(9), 145 => Some(10), 130 => Some(11), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> Arr<Sym> { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Sym>) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
    z_: Cell<f64>,
    d_: JC<Arr<[f64; 3]>>,
    u_: JC<Arr<[f64; 3]>>,
    n_: JC<Arr<[f64; 3]>>,
    h_: JC<Arr<Arr<[f64; 3]>>>,
    w_: JC<Arr<[f64; 3]>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { z_: Ld::ld(r), d_: Ld::ld(r), u_: Ld::ld(r), n_: Ld::ld(r), h_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S26 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Arr<[f64; 3]>>>; 12],
    x: Extra<Arr<Arr<[f64; 3]>>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(170), Sym(132), Sym(137), Sym(171), Sym(172), Sym(131), Sym(145), Sym(130)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 170 => Some(4), 132 => Some(5), 137 => Some(6), 171 => Some(7), 172 => Some(8), 131 => Some(9), 145 => Some(10), 130 => Some(11), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> Arr<Arr<[f64; 3]>> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<[f64; 3]>>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S7>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S13>,
    g_SKY_KEYS_85: Arr<R<S14>>,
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
    g_WX_7127: Arr<Sym>,
    g_MT_7129: Arr<R<S25>>,
    g_WC_7130: R<S26>,
    g_NUM_7134: R<S16>,
    g_KEYS_7135: Arr<Sym>,
    g_SLOW_7136: Arr<Sym>,
    g_UP_7137: [f64; 8],
    g_DN_7138: [f64; 8],
    g_LT_7139: R<S20>,
    g_G_7141: JC<R<S15>>,
    g_P_7154: R<S19>,
    g_SK_7155: Arr<Arr<Arr<f64>>>,
    g_CUR_7156: Arr<Arr<f64>>,
    g_HW_7157: JC<Arr<f64>>,
    g_PAL_7158: Arr<Ta<f32>>,
    g_MIX_7159: Ta<f32>,
    g_HS_7160: JC<Arr<f64>>,
    g_FCL_7171: Arr<Arr<[f64; 3]>>,
    g_XF_7177: Arr<[f64; 4]>,
    g_PL_7179: Arr<[f64; 8]>,
    g_FA_7180: Arr<f64>,
    g_RW_7184: Ta<f32>,
    g_BG_7185: Ta<f32>,
    g_RS_7186: Arr<[f64; 3]>,
    g_WB_7197: Ta<f64>,
    g_EVK_7204: Arr<Sym>,
    g_EV_7205: R<S21>,
}
impl Core for W {
    const ID: &'static str = "oasis";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_WX_7127: Ld::ld(r), g_MT_7129: Ld::ld(r), g_WC_7130: Ld::ld(r), g_NUM_7134: Ld::ld(r), g_KEYS_7135: Ld::ld(r), g_SLOW_7136: Ld::ld(r), g_UP_7137: Ld::ld(r), g_DN_7138: Ld::ld(r), g_LT_7139: Ld::ld(r), g_G_7141: Ld::ld(r), g_P_7154: Ld::ld(r), g_SK_7155: Ld::ld(r), g_CUR_7156: Ld::ld(r), g_HW_7157: Ld::ld(r), g_PAL_7158: Ld::ld(r), g_MIX_7159: Ld::ld(r), g_HS_7160: Ld::ld(r), g_FCL_7171: Ld::ld(r), g_XF_7177: Ld::ld(r), g_PL_7179: Ld::ld(r), g_FA_7180: Ld::ld(r), g_RW_7184: Ld::ld(r), g_BG_7185: Ld::ld(r), g_RS_7186: Ld::ld(r), g_WB_7197: Ld::ld(r), g_EVK_7204: Ld::ld(r), g_EV_7205: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1171(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8918: i64 = 0;
        let mut k_3_8919: i64 = 0;
        let mut k_4_8920: i64 = 0;
        let mut i_2_8921: i64 = 0;
        let mut i_3_8922: i64 = 0;
        let mut i_4_8923: i64 = 0;
        let mut p_2_8928: i64 = 0;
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
        i_2_8921 = 0;;
        'l2: while (i_2_8921 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8921 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8921 = i_2_8921 + 1;
        }
        i_3_8922 = 0;;
        'l3: while (i_3_8922 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8922 = i_3_8922 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8923 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8923 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8923 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8923; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8923, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8923, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8918 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8923; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8918) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8919 = (H_3761.geti(i_4_8923) - p_3765);;
                    k_4_8920 = (if (k_3_8919 < (-1)) { 0 } else { (if (k_3_8919 < 0) { 1 } else { (if (k_3_8919 == 0) { 2 } else { (if (k_3_8919 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8928 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8923; let t6 = self.f_sym_594((4096 + (((p_2_8928 * 5) + k_4_8920) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_clamp_2_0(&self, v_318: f64, a_319: i64, b_320: i64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_C_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_lin9_6(&self, v_329: f64) -> f64 {
        let mut v_329 = v_329;
        v_329 = (v_329 / 255.0);;
        return (if (v_329 <= 0.04045) { (v_329 / 12.92) } else { m::pow(((v_329 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_335: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_335 >= 0.0) && (v_335 <= 255.0)) && (v_335 == (i64f(m::floor(v_335)) as f64))) { l_g_LIN9_17.getf(v_335) } else { self.f_lin9_6(v_335) });
    }

    fn f_toLab_11(&self, c_339: &Arr<f64>) -> [f64; 3] {
        let mut r_340: f64 = f64::NAN;
        let mut g_341: f64 = f64::NAN;
        let mut b_342: f64 = f64::NAN;
        let mut l_343: f64 = f64::NAN;
        let mut m_344: f64 = f64::NAN;
        let mut s_345: f64 = f64::NAN;
        let mut c_2_7772: Arr<f64> = <Arr<f64>>::u();
        c_2_7772 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7772.get(0));
        g_341 = self.f_lin_9(c_2_7772.get(1));
        b_342 = self.f_lin_9(c_2_7772.get(2));
        l_343 = m::cbrt((((0.4122214708 * r_340) + (0.5363325363 * g_341)) + (0.0514459929 * b_342)));
        m_344 = m::cbrt((((0.2119034982 * r_340) + (0.6806995451 * g_341)) + (0.1073969566 * b_342)));
        s_345 = m::cbrt((((0.0883024619 * r_340) + (0.2817188376 * g_341)) + (0.6299787005 * b_342)));
        return [(((0.2104542553 * l_343) + (0.793617785 * m_344)) - (0.0040720468 * s_345)), (((1.9779984951 * l_343) - (2.428592205 * m_344)) + (0.4505937099 * s_345)), (((0.0259040371 * l_343) + (0.7827717662 * m_344)) - (0.808675766 * s_345))];
    }

    fn f_labOf_13(&self, h_350: &Arr<f64>) -> [f64; 3] {
        return self.f_toLab_11(&h_350);
    }

    fn f_dlin_10(&self, v_336: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_337: i64 = 0;
        let mut i_338: i64 = 0;
        a_337 = 0;
        i_338 = 128;;
        'l1: while (i_338 >= 1) {
            if (v_336 >= l_g_DLI9_18.get(((a_337 + i_338) - 1))) {
                a_337 = (a_337 + i_338);;
            }
            i_338 = (i32i(i_338) >> (1 & 31));;
        }
        return a_337;
    }

    fn f_fromLab_12(&self, L_346: [f64; 3]) -> Arr<f64> {
        let mut l_347: f64 = f64::NAN;
        let mut m_348: f64 = f64::NAN;
        let mut s_349: f64 = f64::NAN;
        let mut l_2_7773: f64 = f64::NAN;
        let mut m_2_7774: f64 = f64::NAN;
        let mut s_2_7775: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7773 = ((l_347 * l_347) * l_347);;
        m_2_7774 = ((m_348 * m_348) * m_348);;
        s_2_7775 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7773) - (3.3077115913 * m_2_7774)) + (0.2309699292 * s_2_7775))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7773) + (2.6097574011 * m_2_7774)) - (0.3413193965 * s_2_7775))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7773) - (0.7034186147 * m_2_7774)) + (1.707614701 * s_2_7775))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut i_717: i64 = 0;
        let mut t_718: f64 = f64::NAN;
        k_716 = self.g_SKY_KEYS_85.clone();
        if (el_715 <= k_716.at(0).e_.get()) {
            return k_716.at(0).c_.get();
        }
        if (el_715 >= k_716.at((k_716.len() - 1)).e_.get()) {
            return k_716.at((k_716.len() - 1)).c_.get();
        }
        i_717 = 1;;
        'l1: while (i_717 < k_716.len()) {
            if (el_715 <= k_716.at(i_717).e_.get()) {
                t_718 = ((el_715 - k_716.at((i_717 - 1)).e_.get()) / (k_716.at(i_717).e_.get() - k_716.at((i_717 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_719: f64 = b0_;         return self.f_mixLab_14(&k_716.at((i_717 - 1)).c_.r().getf(n_719), &k_716.at(i_717).c_.r().getf(n_719), t_718);
 });
            }
            i_717 = i_717 + 1;
        }
        <Arr<Arr<f64>>>::u()
    }

    fn f_wk_88(&self, c_813: &R<S6>, o_814: &R<S0>) -> R<S8> {
        let mut s_815: R<S5> = <R<S5>>::u();
        let mut T_816: R<S10> = <R<S10>>::u();
        let mut dt_817: f64 = f64::NAN;
        let mut t_818: f64 = f64::NAN;
        let mut storm_819: bool = false;
        let mut kk_820: f64 = f64::NAN;
        let mut wf_821: f64 = f64::NAN;
        let mut el_822: f64 = f64::NAN;
        s_815 = c_813.st_.r().wk_.get();
        if !s_815.clone().some() {
            s_815 = { let t0 = c_813.st_.get(); let t1 = { let t2: f64 = f64::NAN; let t3: f64 = 0.0; let t4: f64 = 0.0; let t5: f64 = o_814.wind_.get(); let t6: f64 = 0.0; let t7: f64 = 0.0; let t8: f64 = (if (o_814.wx_.get() == Sym(130)) { 0.7 } else { 0.0 }); let t9: Arr<f64> = Arr::<f64>::of(vec![]); let t10: f64 = 0.0; let t11: Arr<f64> = Arr::<f64>::of(vec![]); let t12: Arr<f64> = Arr::<f64>::of(vec![]); let t13: f64 = 0.0; let t14: f64 = 70.0; let t15: f64 = 48.0; let t16: f64 = (if (o_814.wx_.get() == Sym(131)) { 0.8 } else { 0.0 }); let t17: f64 = 0.0; let t18: f64 = 0.0; let t19: f64 = 0.0; let t20: f64 = 0.0; R::new(S5 { d: [Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t10), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), p_: JC::new(t9), rp_: JC::new(t11), sm_: JC::new(t12), wt_: JC::new(<Ta<f64>>::u()), hw_: JC::new(<Arr<f64>>::u()), g_: JC::new(<Ta<f64>>::u()), sc_: Cell::new(Sym(0)), sf_: JC::new(<R<S11>>::u()), rn_: JC::new(<Arr<R<S12>>>::u()) }) }; t0.wk_.set(t1.clone()); t1 };;
        }
        T_816 = { let t21 = self.g_TOD_84.dg(o_814.tod_.get()); if t21.some() { t21 } else { self.g_TOD_84.d[0].get() } };
        dt_817 = m::min(0.1, { let t22 = c_813.dt_.get(); if tr(t22) { t22 } else { 0.0 } });
        t_818 = c_813.t_.get();
        storm_819 = (o_814.wx_.get() == Sym(130));
        if ((s_815.d[0].get()).is_nan()) {
            s_815.d[0].set(T_816.el_.get());;
            s_815.d[1].set(T_816.bx_.get());;
            s_815.d[2].set(T_816.by_.get());;
        }
        kk_820 = (1.0 - m::exp(((-dt_817) * 1.3)));
        {  let t23 = s_815.d[0].get(); let t24 = (t23 + ((T_816.el_.get() - s_815.d[0].get()) * kk_820)); s_815.d[0].set(t24);  };
        {  let t25 = s_815.d[1].get(); let t26 = (t25 + ((T_816.bx_.get() - s_815.d[1].get()) * kk_820)); s_815.d[1].set(t26);  };
        {  let t27 = s_815.d[2].get(); let t28 = (t27 + ((T_816.by_.get() - s_815.d[2].get()) * kk_820)); s_815.d[2].set(t28);  };
        {  let t29 = s_815.d[3].get(); let t30 = (t29 + ((o_814.wind_.get() - s_815.d[3].get()) * (1.0 - m::exp(((-dt_817) * 0.8))))); s_815.d[3].set(t30);  };
        wf_821 = (s_815.d[3].get() / 40.0);
        {  let t31 = s_815.d[4].get(); let t32 = (t31 + (dt_817 * (0.9 + (s_815.d[3].get() * 0.35)))); s_815.d[4].set(t32);  };
        {  let t33 = s_815.d[5].get(); let t34 = (t33 + (dt_817 * (0.7 + (wf_821 * 3.0)))); s_815.d[5].set(t34);  };
        if (storm_819 && (self.rng.next() < (dt_817 * 0.45))) {
            s_815.d[6].set(1.0);;
            s_815.d[9].set((8.0 + (self.rng.next() * 110.0)));;
            s_815.d[10].set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_815.d[6].set(m::max(0.0, (s_815.d[6].get() - (dt_817 * 4.5))));;
        {  let t35 = self.f_clamp_2_0((s_815.d[11].get() + (dt_817 * (if (o_814.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_814.wx_.get() == Sym(132)) || storm_819) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_815.d[11].set(t35); };
        el_822 = s_815.d[0].get();
        return { let t36: f64 = t_818; let t37: f64 = dt_817; let t38: R<S5> = s_815.clone(); let t39: f64 = el_822; let t40: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t41: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t42: f64 = (i64f(m::round(s_815.d[1].get())) as f64); let t43: f64 = (i64f(m::round(s_815.d[2].get())) as f64); let t44: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t45: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t46: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t47: f64 = s_815.d[3].get(); let t48: f64 = wf_821; let t49: f64 = s_815.d[4].get(); let t50: f64 = s_815.d[5].get(); let t51: f64 = s_815.d[6].get(); let t52: Sym = o_814.wx_.get(); let t53: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t54: bool = (o_814.wx_.get() == Sym(131)); let t55: bool = storm_819; let t56: bool = (o_814.wx_.get() != Sym(133)); let t57: bool = o_814.lights_.get(); let t58: f64 = o_814.haze_.get(); let t59: Sym = o_814.future_.get(); let t60: f64 = s_815.d[11].get(); R::new(S8 { t_: Cell::new(t36), dt_: Cell::new(t37), s_: JC::new(t38), el_: Cell::new(t39), sky_: JC::new(t40), sunA_: Cell::new(t41), bx_: Cell::new(t42), by_: Cell::new(t43), dayF_: Cell::new(t44), nightF_: Cell::new(t45), duskF_: Cell::new(t46), wind_: Cell::new(t47), wf_: Cell::new(t48), dr_: Cell::new(t49), sw_: Cell::new(t50), fl_: Cell::new(t51), wx_: Cell::new(t52), rain_: Cell::new(t53), snow_: Cell::new(t54), storm_: Cell::new(t55), cloudy_: Cell::new(t56), lights_: Cell::new(t57), haze_: Cell::new(t58), future_: Cell::new(t59), sa_: Cell::new(t60) }) };
    }

    fn f_nines_1122(&self) -> Ta<f32> {
        return (Ta::<f32>::new(8192.0)).fill(9.0, f64::NAN, f64::NAN);
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_tile_1120(&self, fn_7232: u16, sx_7233: f64, sy_7234: f64, o_7235: i64) -> Ta<f32> {
        let mut t_7236: Ta<f32> = <Ta<f32>>::u();
        let mut x_7237: i64 = 0;
        let mut y_7238: i64 = 0;
        let mut a_7239: f64 = f64::NAN;
        let mut b_7240: f64 = f64::NAN;
        t_7236 = Ta::<f32>::new(((256 * 64) as f64));
        y_7238 = 0;;
        'l1: while (y_7238 < 64) {
            x_7237 = 0;;
            'l2: while (x_7237 < 256) {
                a_7239 = self.f_smooth01_150_0(((x_7237 as f64) / 256.0), 0.75, 1);;
                b_7240 = self.f_smooth01_150_0(((y_7238 as f64) / 64.0), 0.7, 1);;
                { let t0 = ((y_7238 * 256) + x_7237); let t1 = ((((self.call0(fn_7232, ((x_7237 as f64) * sx_7233), (((y_7238 as f64) * sy_7234) + (o_7235 as f64))) * (1.0 - a_7239)) + (self.call0(fn_7232, (((x_7237 - 256) as f64) * sx_7233), (((y_7238 as f64) * sy_7234) + (o_7235 as f64))) * a_7239)) * (1.0 - b_7240)) + (((self.call0(fn_7232, ((x_7237 as f64) * sx_7233), ((((y_7238 - 64) as f64) * sy_7234) + (o_7235 as f64))) * (1.0 - a_7239)) + (self.call0(fn_7232, (((x_7237 - 256) as f64) * sx_7233), ((((y_7238 - 64) as f64) * sy_7234) + (o_7235 as f64))) * a_7239)) * b_7240)); t_7236.set(t0, t1); };
                x_7237 = x_7237 + 1;
            }
            y_7238 = y_7238 + 1;
        }
        return t_7236.clone();
    }

    fn f_hsh_615_0(&self, n_4044: f64) -> f64 {
        let mut n_2_9102: f64 = f64::NAN;
        n_2_9102 = (m::sin(((n_4044 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9102 - (i64f(m::floor(n_2_9102)) as f64));
    }

    fn f_hsh_615_1(&self, n_4044: i64) -> f64 {
        let mut n_2_9102: f64 = f64::NAN;
        n_2_9102 = (m::sin((((n_4044 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9102 - (i64f(m::floor(n_2_9102)) as f64));
    }

    fn f_wnoise_616(&self, x_4045: f64, y_4046: f64) -> f64 {
        let mut xi_4047: i64 = 0;
        let mut yi_4048: i64 = 0;
        let mut xf_4049: f64 = f64::NAN;
        let mut yf_4050: f64 = f64::NAN;
        let mut a_4051: f64 = f64::NAN;
        let mut b_4052: f64 = f64::NAN;
        let mut c_4053: f64 = f64::NAN;
        let mut d_4054: f64 = f64::NAN;
        let mut xf_2_9103: f64 = f64::NAN;
        let mut yf_2_9104: f64 = f64::NAN;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9103 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9104 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9103)) + ((c_4053 - a_4051) * yf_2_9104)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9103) * yf_2_9104));
    }

    fn f_smooth01_150_1(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_back_1118(&self, x_7230: i64) -> f64 {
        return (if (x_7230 < 56) { ((50.5 - (5.4 * self.f_smooth01_150_1(x_7230, 31, 56))) + (0.4 * m::sin(((x_7230 as f64) * 0.7)))) } else { (if (x_7230 < 88) { (45.0 + (0.7 * m::sin(((x_7230 as f64) * 0.33)))) } else { 46.4 }) });
    }

    fn f_duneTop_1113_0(&self, x_7222: i64) -> f64 {
        return (if (x_7222 < 27) { (20.0 + (14.0 * m::pow((((27 - x_7222) as f64) / 30.0), 1.3))) } else { (20.0 + (24.0 * m::pow((((x_7222 - 27) as f64) / 50.0), 0.88))) });
    }

    fn f_midTop_1112_0(&self, x_7220: i64) -> f64 {
        let mut u_7221: i64 = 0;
        u_7221 = (x_7220 - 80);
        return (if (u_7221 < 0) { (28.5 + (13.0 * m::pow((((-u_7221) as f64) / 44.0), 1.25))) } else { (28.5 + (9.0 * m::pow(((u_7221 as f64) / 26.0), 1.1))) });
    }

    fn f_farTop_1111_0(&self, x_7219: i64) -> f64 {
        return ((32.0 - (2.6 * m::sin((((x_7219 + 8) as f64) * 0.055)))) - (1.4 * m::sin((((x_7219 as f64) * 0.13) + 2.0))));
    }

    fn f_crestX_1114(&self, y_7223: i64) -> f64 {
        let mut u_7224: f64 = f64::NAN;
        u_7224 = (((y_7223 - 20) as f64) / 24.0);
        return ((27.0 - (5.0 * u_7224)) + ((4.6 * m::sin((u_7224 * 6.283185307179586))) * m::min(1.0, ((u_7224 * 3.0) + 0.3))));
    }

    fn f_m1_619_0(&self, v_4060: f64, n_4061: i64) -> f64 {
        let mut v_2_9105: f64 = f64::NAN;
        v_2_9105 = (v_4060 % (n_4061 as f64));;
        return (if (v_2_9105 < 0.0) { (v_2_9105 + (n_4061 as f64)) } else { v_2_9105 });
    }

    fn f_cliffT_1116(&self, x_7227: i64) -> f64 {
        return (if (x_7227 < 99) { (9.4 - (2.6 * self.f_smooth01_150_1(x_7227, 90, 97))) } else { (6.8 + (0.7 * m::sin((((x_7227 - 100) as f64) * 0.16)))) });
    }

    fn f_cliffL_1115(&self, y_7225: i64) -> f64 {
        let mut a_7226: f64 = f64::NAN;
        a_7226 = (91.5 - (((y_7225 - 10) as f64) * 0.05));
        a_7226 = (a_7226 + (((2.8 * m::sin((((y_7225 as f64) * 0.4) + 0.9))) * self.f_smooth01_150_1(y_7225, 9, 18)) - (6.0 * self.f_smooth01_150_1(y_7225, 33, 46))));;
        return a_7226;
    }

    fn f_holT_1117_0(&self, x_7228: i64) -> f64 {
        let mut u_7229: f64 = f64::NAN;
        u_7229 = (((x_7228 - 109) as f64) / 18.0);
        return (if (m::abs(u_7229) >= 1.0) { 99.0 } else { ((46.5 - (20.5 * m::pow((1.0 - m::pow(m::abs(u_7229), 2.3)), 0.62))) + (0.8 * m::sin(((x_7228 as f64) * 0.9)))) });
    }

    fn f_front_1119(&self, x_7231: i64) -> f64 {
        return (if (x_7231 < 33) { 0.0 } else { (((50.8 + (12.4 * m::pow(self.f_smooth01_150_1(x_7231, 30, 76), 0.75))) - (if (x_7231 > 98) { (((x_7231 - 98) as f64) * 0.16) } else { 0.0 })) + (0.5 * m::sin(((x_7231 as f64) * 0.37)))) });
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_duneTop_1113_1(&self, x_7222: f64) -> f64 {
        return (if (x_7222 < 27.0) { (20.0 + (14.0 * m::pow(((27.0 - x_7222) / 30.0), 1.3))) } else { (20.0 + (24.0 * m::pow(((x_7222 - 27.0) / 50.0), 0.88))) });
    }

    fn f_midTop_1112_1(&self, x_7220: f64) -> f64 {
        let mut u_7221: f64 = f64::NAN;
        u_7221 = (x_7220 - 80.0);
        return (if (u_7221 < 0.0) { (28.5 + (13.0 * m::pow(((-u_7221) / 44.0), 1.25))) } else { (28.5 + (9.0 * m::pow((u_7221 / 26.0), 1.1))) });
    }

    fn f_farTop_1111_1(&self, x_7219: f64) -> f64 {
        return ((32.0 - (2.6 * m::sin(((x_7219 + 8.0) * 0.055)))) - (1.4 * m::sin(((x_7219 * 0.13) + 2.0))));
    }

    fn f_build_1121(&self) {
        let mut x_7241: i64 = 0;
        let mut y_7242: i64 = 0;
        let mut i_7243: i64 = 0;
        let mut h_7244: i64 = 0;
        let mut a_7245: f64 = f64::NAN;
        let mut b_7246: f64 = f64::NAN;
        let mut d_7247: f64 = f64::NAN;
        let mut u_7248: i64 = 0;
        let mut v_7249: i64 = 0;
        let mut n_7250: i64 = 0;
        let mut r_7251: f64 = f64::NAN;
        let mut m_7252: Ta<u8> = <Ta<u8>>::u();
        let mut S_7253: Arr<Ta<u8>> = <Arr<Ta<u8>>>::u();
        let mut t_7254: Ta<f32> = <Ta<f32>>::u();
        let mut ft_7255: f64 = f64::NAN;
        let mut mt_7256: f64 = f64::NAN;
        let mut dt_7257: f64 = f64::NAN;
        let mut e_7259: f64 = f64::NAN;
        let mut lay_7260: i64 = 0;
        let mut t_2_10085: f64 = f64::NAN;
        let mut t_3_10086: f64 = f64::NAN;
        let mut y_2_10087: i64 = 0;
        let mut y_3_10088: i64 = 0;
        let mut y_4_10089: i64 = 0;
        let mut y_5_10090: i64 = 0;
        let mut y_6_10091: i64 = 0;
        let mut y_7_10092: i64 = 0;
        let mut x_3_10094: i64 = 0;
        let mut x_4_10095: i64 = 0;
        let mut x_5_10096: i64 = 0;
        let mut x_6_10097: i64 = 0;
        let mut x_7_10098: i64 = 0;
        let mut x_8_10099: f64 = f64::NAN;
        let mut x_9_10100: i64 = 0;
        let mut x_10_10101: i64 = 0;
        let mut b_3_10103: f64 = f64::NAN;
        let mut b_4_10104: f64 = f64::NAN;
        let mut b_5_10105: f64 = f64::NAN;
        let mut a_3_10107: f64 = f64::NAN;
        let mut a_4_10108: f64 = f64::NAN;
        let mut a_5_10109: f64 = f64::NAN;
        let mut a_6_10110: f64 = f64::NAN;
        let mut a_7_10111: f64 = f64::NAN;
        let mut a_8_10112: f64 = f64::NAN;
        let mut a_9_10113: f64 = f64::NAN;
        let mut a_10_10114: f64 = f64::NAN;
        let mut a_11_10115: f64 = f64::NAN;
        let mut a_12_10116: f64 = f64::NAN;
        let mut i_3_10118: i64 = 0;
        let mut i_4_10119: i64 = 0;
        let mut i_5_10120: i64 = 0;
        let mut i_6_10121: i64 = 0;
        let mut i_7_10122: i64 = 0;
        let mut h_3_10124: i64 = 0;
        let mut v_3_10126: i64 = 0;
        let mut v_4_10127: i64 = 0;
        let mut v_5_10128: i64 = 0;
        let mut u_3_10130: f64 = f64::NAN;
        let mut u_4_10131: f64 = f64::NAN;
        let mut n_3_10133: f64 = f64::NAN;
        let mut n_4_10134: f64 = f64::NAN;
        let mut d_3_10139: f64 = f64::NAN;
        let mut d_4_10140: f64 = f64::NAN;
        let mut d_5_10141: f64 = f64::NAN;
        let mut d_6_10142: f64 = f64::NAN;
        let mut d_7_10143: f64 = f64::NAN;
        let mut d_8_10144: f64 = f64::NAN;
        let mut d_9_10145: f64 = f64::NAN;
        let mut e_3_10147: f64 = f64::NAN;
        let mut e_4_10148: i64 = 0;
        let mut r_3_10150: f64 = f64::NAN;
        let mut r_4_10151: f64 = f64::NAN;
        let mut r_5_10152: f64 = f64::NAN;
        let mut r_6_10153: f64 = f64::NAN;
        m_7252 = Ta::<u8>::new(8192.0);
        S_7253 = Arr::<Ta<u8>>::of(vec![Ta::<u8>::new(8192.0), Ta::<u8>::new(8192.0), Ta::<u8>::new(8192.0)]);
        self.g_G_7141.set({ let t0: Ta<u8> = m_7252.clone(); let t1: Arr<Ta<u8>> = S_7253.clone(); let t2: Ta<f32> = Ta::<f32>::new(8192.0); let t3: Ta<f32> = self.f_nines_1122(); let t4: Ta<f32> = self.f_nines_1122(); let t5: Ta<f32> = self.f_nines_1122(); let t6: Ta<f32> = self.f_nines_1122(); let t7: Ta<f32> = self.f_nines_1122(); let t8: Ta<f32> = self.f_nines_1122(); let t9: Ta<u8> = Ta::<u8>::new(8192.0); let t10: Ta<u8> = Ta::<u8>::new(8192.0); let t11: Ta<f32> = Ta::<f32>::new(8192.0); let t12: Ta<f32> = Ta::<f32>::new(8192.0); let t13: Ta<f32> = Ta::<f32>::new(8192.0); let t14: Arr<f64> = Arr::<f64>::of(vec![]); let t15: Ta<u8> = Ta::<u8>::new(8192.0); let t16: Ta<f32> = self.f_tile_1120(617, 0.075, 0.13, 7); let t17: Ta<f32> = self.f_tile_1120(617, 0.022, 0.17, 3); let t18: Ta<f32> = self.f_tile_1120(617, 0.05, 0.1, 21); let t19: Ta<f32> = Ta::<f32>::new(((128 * 64) as f64)); let t20: Ta<f32> = <Ta<f32>>::u(); let t21: Ta<f32> = Ta::<f32>::new(128.0); let t22: Ta<f32> = Ta::<f32>::new(128.0); R::new(S15 { m_: JC::new(t0), S_: JC::new(t1), z_: JC::new(t2), sn_: JC::new(t3), ha_: JC::new(t4), sl_: JC::new(t5), gr_: JC::new(t6), wd_: JC::new(t7), wt_: JC::new(t8), gm_: JC::new(t9), gs_: JC::new(t10), pp_: JC::new(t11), pb_: JC::new(t12), pa_: JC::new(t13), hol_: JC::new(t14), rip_: JC::new(t15), nb_: JC::new(t16), st_: JC::new(t17), ds_: JC::new(t18), tx_: JC::new(t19), bw_: JC::new(t20), yl_: JC::new(t21), ct_: JC::new(t22) }) });;
        t_7254 = self.f_tile_1120(1123, 0.062, 0.1, 40);;
        self.g_G_7141.r().bw_.set(Ta::<f32>::new(((256 * 64) as f64)));;
        y_7242 = 0;;
        'l1: while (y_7242 < 64) {
            x_7241 = 0;;
            'l2: while (x_7241 < 256) {
                self.g_G_7141.r().bw_.r().set(((y_7242 * 256) + x_7241), ((t_7254.get(((y_7242 * 256) + x_7241)) - t_7254.get((((i32i((y_7242 + 61)) & i32i(63)) * 256) + (i32i((x_7241 + (i32i(y_7242) & i32i(1)))) & i32i(255))))) * 9.5));;
                x_7241 = x_7241 + 1;
            }
            y_7242 = y_7242 + 1;
        }
        y_2_10087 = 0;;
        'l3: while (y_2_10087 < 128) {
            x_3_10094 = 0;;
            'l4: while (x_3_10094 < 64) {
                b_7246 = self.f_smooth01_150_0(((y_2_10087 as f64) / 128.0), 0.75, 1);;
                a_7245 = (self.f_hsh_615_0(((x_3_10094 as f64) * 3.3)) * 40.0);;
                { let t23 = (self.g_G_7141.r().tx_.get()); let t24 = ((y_2_10087 * 64) + x_3_10094); let t25 = self.f_clamp_2_0((((((self.f_wnoise_616(((x_3_10094 as f64) * 1.7), (((y_2_10087 as f64) * 0.12) + a_7245)) * (1.0 - b_7246)) + (self.f_wnoise_616(((x_3_10094 as f64) * 1.7), ((((y_2_10087 - 128) as f64) * 0.12) + a_7245)) * b_7246)) - 0.5) * 1.4) + 0.5), 0, 1); t23.set(t24, t25); };
                x_3_10094 = x_3_10094 + 1;
            }
            y_2_10087 = y_2_10087 + 1;
        }
        x_4_10095 = 0;;
        'l5: while (x_4_10095 < 128) {
            { let t26 = (self.g_G_7141.r().yl_.get()); let t27 = x_4_10095; let t28 = (if (x_4_10095 < 76) { self.f_back_1118(x_4_10095) } else { (45.2 + (0.9 * self.f_smooth01_150_1(x_4_10095, 76, 104))) }); t26.set(t27, t28); };
            { let t29 = (self.g_G_7141.r().ct_.get()); let t30 = x_4_10095; let t31 = m::min(self.f_duneTop_1113_0(x_4_10095), self.f_midTop_1112_0(x_4_10095)); t29.set(t30, t31); };
            x_4_10095 = x_4_10095 + 1;
        }
        y_3_10088 = 0;;
        'l6: while (y_3_10088 < 64) {
            x_5_10096 = 0;;
            'l7: while (x_5_10096 < 128) {
                i_7243 = ((y_3_10088 * 128) + x_5_10096);;
                h_7244 = 0;;
                v_7249 = 0;;
                u_7248 = 0;;
                n_7250 = 0;;
                ft_7255 = self.f_farTop_1111_0(x_5_10096);;
                mt_7256 = self.f_midTop_1112_0(x_5_10096);;
                dt_7257 = self.f_duneTop_1113_0(x_5_10096);;
                if ((y_3_10088 as f64) >= ft_7255) {
                    h_7244 = 1;;
                    d_7247 = ((y_3_10088 as f64) - ft_7255);;
                    e_7259 = m::sin(((((x_5_10096 + 8) as f64) * 0.055) + 0.6));;
                    v_7249 = (if (d_7247 < 1.0) { 5 } else { (if (e_7259 > 0.0) { 3 } else { 4 }) });;
                    u_7248 = (if (d_7247 < 1.0) { 5 } else { (if (e_7259 > 0.0) { 1 } else { 2 }) });;
                    n_7250 = (if (d_7247 < 1.0) { 5 } else { (if (e_7259 > 0.0) { 3 } else { 1 }) });;
                }
                if (((y_3_10088 as f64) >= mt_7256) && (x_5_10096 > 34)) {
                    h_7244 = 2;;
                    d_3_10139 = ((y_3_10088 as f64) - mt_7256);;
                    a_3_10107 = ((((x_5_10096 - 80) as f64) - (d_3_10139 * 0.85)) + (2.5 * m::sin((d_3_10139 * 0.3))));;
                    if (d_3_10139 < 1.0) {
                        v_7249 = 5;;
                        u_7248 = 5;;
                        n_7250 = 5;;
                    } else {
                        if (a_3_10107 < 0.0) {
                            v_7249 = (if (d_3_10139 < 6.0) { 4 } else { 3 });;
                            u_7248 = (if (d_3_10139 < 5.0) { 4 } else { (if (d_3_10139 < 10.0) { 3 } else { 2 }) });;
                            n_7250 = 2;;
                        } else {
                            v_7249 = (if (d_3_10139 < 4.0) { 1 } else { 2 });;
                            u_7248 = 1;;
                            n_7250 = (if (d_3_10139 < 6.0) { 4 } else { 3 });;
                        }
                    }
                }
                if (((y_3_10088 as f64) >= dt_7257) && (x_5_10096 < 80)) {
                    h_7244 = 3;;
                    d_4_10140 = ((y_3_10088 as f64) - dt_7257);;
                    a_4_10108 = ((x_5_10096 as f64) - self.f_crestX_1114(y_3_10088));;
                    if (a_4_10108 < 0.0) {
                        v_7249 = 4;;
                        if ((d_4_10140 > 6.0) && (a_4_10108 < -11.0)) {
                            v_7249 = 3;;
                        }
                        u_7248 = (if (d_4_10140 < 8.0) { 4 } else { 3 });;
                        if (d_4_10140 > 15.0) {
                            u_7248 = 2;;
                        }
                        n_7250 = (if (d_4_10140 > 9.0) { 1 } else { 2 });;
                        if (a_4_10108 > (-1.5)) {
                            v_7249 = 5;;
                            u_7248 = (if (y_3_10088 < 38) { 5 } else { 4 });;
                            n_7250 = (if (y_3_10088 < 38) { 5 } else { 3 });;
                        } else {
                            if ((self.f_m1_619_0((((y_3_10088 as f64) + (2.2 * m::sin(((x_5_10096 as f64) * 0.13)))) + ((x_5_10096 as f64) * 0.2)), 5) < 1.0) && (d_4_10140 > 3.0)) {
                                v_7249 = v_7249 - 1;
                                u_7248 = u_7248 - 1;
                            }
                        }
                    } else {
                        r_7251 = ((((a_4_10108 * 0.55) + (((y_3_10088 - 20) as f64) * 0.5)) + (2.2 * m::sin(((a_4_10108 * 0.11) + ((y_3_10088 as f64) * 0.16))))) + (1.2 * (self.f_wnoise_616(((x_5_10096 as f64) * 0.09), (((y_3_10088 as f64) * 0.3) + 7.0)) - 0.5)));;
                        v_7249 = (if (r_7251 < 9.0) { 0 } else { 1 });;
                        u_7248 = (if (r_7251 < 13.0) { 0 } else { 1 });;
                        n_7250 = (if (r_7251 < 9.0) { 4 } else { (if (r_7251 < 19.0) { 3 } else { 2 }) });;
                        t_2_10085 = (((43.4 - (y_3_10088 as f64)) + (1.6 * m::sin(((x_5_10096 as f64) * 0.19)))) + (1.8 * (self.f_wnoise_616(((x_5_10096 as f64) * 0.14), 3.0) - 0.5)));;
                        if (t_2_10085 < 5.0) {
                            v_7249 = 1;;
                            u_7248 = 1;;
                        }
                        if (t_2_10085 < 3.0) {
                            v_7249 = 2;;
                            u_7248 = 1;;
                            n_7250 = 3;;
                        }
                        if (t_2_10085 < 1.4) {
                            v_7249 = 3;;
                        }
                    }
                    if (d_4_10140 < 1.0) {
                        v_7249 = 5;;
                        u_7248 = 5;;
                        n_7250 = 5;;
                    }
                }
                a_5_10109 = (if (x_5_10096 < 40) { (43.5 + (1.2 * m::sin(((x_5_10096 as f64) * 0.12)))) } else { (42.6 + ((if (x_5_10096 > 60) { 1 } else { 0 }) as f64)) });;
                if (((y_3_10088 as f64) >= a_5_10109) && !((y_3_10088 < 45) && (x_5_10096 > 84))) {
                    h_7244 = 4;;
                    r_3_10150 = (self.f_m1_619_0((((((y_3_10088 * 1) as f64) + (1.9 * m::sin((((x_5_10096 as f64) * 0.085) + ((y_3_10088 as f64) * 0.12))))) + (0.05 * (x_5_10096 as f64))) + (1.5 * self.f_wnoise_616(((x_5_10096 as f64) * 0.05), ((y_3_10088 as f64) * 0.1)))), 4) + ((if (self.f_wnoise_616(((x_5_10096 as f64) * 0.13), (((y_3_10088 as f64) * 0.35) + 3.0)) < 0.4) { 1 } else { 0 }) as f64));;
                    v_7249 = (if (r_3_10150 < 1.0) { 5 } else { (if (r_3_10150 < 3.0) { 4 } else { 3 }) });;
                    u_7248 = (if (r_3_10150 < 1.0) { 3 } else { (if (y_3_10088 > 53) { 1 } else { 2 }) });;
                    n_7250 = (if (r_3_10150 < 1.0) { 4 } else { (if (r_3_10150 < 3.0) { 3 } else { 2 }) });;
                    if ((y_3_10088 as f64) < (a_5_10109 + 1.0)) {
                        v_7249 = 5;;
                        u_7248 = 3;;
                        n_7250 = 4;;
                    }
                    self.g_G_7141.r().rip_.r().seti(i_7243, (if (r_3_10150 < 1.0) { 1 } else { (if (r_3_10150 < 3.0) { 2 } else { 3 }) }));;
                }
                if ((((y_3_10088 as f64) >= self.f_cliffT_1116(x_5_10096)) && ((x_5_10096 as f64) >= self.f_cliffL_1115(y_3_10088))) && (y_3_10088 < 62)) {
                    t_3_10086 = self.f_holT_1117_0(x_5_10096);;
                    if (((y_3_10088 as f64) >= t_3_10086) && (x_5_10096 > 91)) {
                        h_7244 = 6;;
                        d_5_10141 = ((y_3_10088 as f64) - t_3_10086);;
                        a_6_10110 = ((y_3_10088 as f64) + (1.6 * m::sin(((x_5_10096 as f64) * 0.17))));;
                        v_7249 = (if (d_5_10141 < 1.5) { 0 } else { (if (d_5_10141 < 5.0) { 1 } else { 2 }) });;
                        if ((d_5_10141 > 5.0) && (self.f_m1_619_0(a_6_10110, 5) < 1.0)) {
                            v_7249 = 1;;
                        }
                        if ((d_5_10141 > 5.0) && (self.f_m1_619_0(a_6_10110, 5) >= 4.0)) {
                            v_7249 = 3;;
                        }
                        if (x_5_10096 > 120) {
                            v_7249 = 0.max((v_7249 - 1));;
                        }
                        u_7248 = (if (d_5_10141 < 3.0) { 0 } else { v_7249 });;
                        n_7250 = (if (d_5_10141 < 4.0) { 0 } else { (if (v_7249 > 1) { (v_7249 - 1) } else { 0 }) });;
                        let _ = self.g_G_7141.r().hol_.r().push((i_7243 as f64));
                    } else {
                        h_7244 = 5;;
                        a_7_10111 = (((y_3_10088 as f64) + (1.5 * m::sin((((x_5_10096 as f64) * 0.11) + 1.0)))) + (0.9 * m::sin(((x_5_10096 as f64) * 0.31))));;
                        lay_7260 = i64f(m::floor((a_7_10111 / 7.0)));;
                        d_6_10142 = (a_7_10111 - ((lay_7260 * 7) as f64));;
                        e_3_10147 = self.f_m1_619_0((((d_6_10142 * 1.6) + ((x_5_10096 as f64) * (if ((i32i(lay_7260) & i32i(1)) != 0) { 0.34 } else { (-0.28) }))) + ((lay_7260 * 3) as f64)), 9);;
                        b_3_10103 = ((x_5_10096 as f64) - self.f_cliffL_1115(y_3_10088));;
                        v_7249 = (if (d_6_10142 < 1.1) { 5 } else { (if (d_6_10142 < 5.4) { 4 } else { 2 }) });;
                        if (((e_3_10147 < 1.1) && (d_6_10142 > 1.1)) && (d_6_10142 < 5.4)) {
                            v_7249 = 3;;
                        }
                        if (((m::abs((((x_5_10096 - 101) as f64) - m::sin(((y_3_10088 as f64) * 0.3)))) < 1.2) && (y_3_10088 < 21)) || ((m::abs((((x_5_10096 as f64) - 117.5) + (0.8 * m::sin(((y_3_10088 as f64) * 0.25))))) < 1.4) && (y_3_10088 < 27))) {
                            v_7249 = 2.max((v_7249 - 1));;
                        }
                        if (b_3_10103 < 2.0) {
                            v_7249 = 5;;
                        }
                        if (b_3_10103 > 22.0) {
                            v_7249 = 4.min(v_7249);;
                        }
                        if ((y_3_10088 as f64) < (self.f_cliffT_1116(x_5_10096) + 1.2)) {
                            v_7249 = 5;;
                        }
                        u_7248 = v_7249;;
                        if (((y_3_10088 as f64) > (33.0 - (((x_5_10096 - 94) as f64) * 0.1))) && (b_3_10103 > 0.0)) {
                            u_7248 = 0.max((v_7249 - 3));;
                        } else {
                            if ((y_3_10088 as f64) > (31.5 - (((x_5_10096 - 94) as f64) * 0.1))) {
                                u_7248 = 0.max((v_7249 - 1));;
                            }
                        }
                        n_7250 = (if (b_3_10103 < 1.6) { 5 } else { (if (d_6_10142 < 1.1) { 4 } else { (if (d_6_10142 < 5.4) { (if (b_3_10103 < 10.0) { 3 } else { 2 }) } else { 1 }) }) });;
                        if (((e_3_10147 < 1.1) && (d_6_10142 > 1.1)) && (d_6_10142 < 5.4)) {
                            n_7250 = 1.max((n_7250 - 1));;
                        }
                        if ((y_3_10088 as f64) < (self.f_cliffT_1116(x_5_10096) + 1.2)) {
                            n_7250 = 5;;
                        }
                        if (((y_3_10088 as f64) > (t_3_10086 - 2.2)) && (x_5_10096 > 91)) {
                            v_7249 = v_7249.min(3);;
                        }
                    }
                }
                m_7252.seti(i_7243, h_7244);;
                S_7253.at(0).seti(i_7243, v_7249);;
                S_7253.at(1).seti(i_7243, u_7248);;
                S_7253.at(2).seti(i_7243, n_7250);;
                x_5_10096 = x_5_10096 + 1;
            }
            y_3_10088 = y_3_10088 + 1;
        }
        (Arr::<[f64; 5]>::of(vec![[88.0, 48.5, 5.0, 5.5, 1.0], [96.0, 48.8, 3.5, 2.8, 2.0], [124.0, 50.0, 6.0, 6.5, 3.0], [121.0, 63.5, 9.0, 7.5, 4.0], [109.0, 64.0, 6.0, 4.0, 5.0], [47.0, 47.5, 3.0, 2.6, 6.0]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut q_7264: [f64; 5] = b0_;         let mut uu_7265: f64 = f64::NAN;
        let mut tp_7266: f64 = f64::NAN;
        let mut y2_7267: i64 = 0;
        let mut f_7268: f64 = f64::NAN;
        let mut s0_7269: i64 = 0;
        x_6_10097 = i64f(m::floor((q_7264[0] - q_7264[2])));;
        'l8: while ((x_6_10097 as f64) <= (q_7264[0] + q_7264[2])) {
            uu_7265 = (((x_6_10097 as f64) - q_7264[0]) / q_7264[2]);
            tp_7266 = (q_7264[1] - ((q_7264[3] * m::pow(m::max(0.0, (1.0 - m::pow(m::abs((uu_7265 + 0.15)), 2.6))), 0.5)) * (0.84 + (0.26 * self.f_wnoise_616(((x_6_10097 as f64) * 0.4), (q_7264[4] * 7.0))))));
            y2_7267 = i64f(m::round(tp_7266));;
            'l9: while (((y2_7267 as f64) < q_7264[1]) && (y2_7267 < 64)) {
                'c9: {
                    if ((x_6_10097 < 0) || (x_6_10097 > 127)) {
                        break 'c9;
                    }
                    f_7268 = (((y2_7267 as f64) - tp_7266) / q_7264[3]);;
                    s0_7269 = (if (f_7268 < 0.22) { 5 } else { (if (f_7268 < 0.55) { (if (uu_7265 < 0.1) { 4 } else { 2 }) } else { (if (uu_7265 < (-0.35)) { 3 } else { 1 }) }) });;
                    i_3_10118 = ((y2_7267 * 128) + x_6_10097);;
                    m_7252.seti(i_3_10118, 8);;
                    S_7253.at(0).seti(i_3_10118, s0_7269);;
                    S_7253.at(1).seti(i_3_10118, (if (q_7264[1] > 55.0) { 0.max((s0_7269 - 1)) } else { (if (uu_7265 < 0.0) { s0_7269 } else { 0.max((s0_7269 - 2)) }) }));;
                    S_7253.at(2).seti(i_3_10118, (if (f_7268 < 0.22) { 5 } else { (if (uu_7265 < 0.2) { 3 } else { 1 }) }));;
                }
                y2_7267 = y2_7267 + 1;
            }
            x_6_10097 = x_6_10097 + 1;
        }
 });
        y_4_10089 = 43;;
        'l10: while (y_4_10089 < 64) {
            x_7_10098 = 0;;
            'l11: while (x_7_10098 < 128) {
                'c11: {
                    i_4_10119 = ((y_4_10089 * 128) + x_7_10098);;
                    a_8_10112 = self.f_back_1118(x_7_10098);;
                    b_4_10104 = self.f_front_1119(x_7_10098);;
                    if (((m_7252.geti(i_4_10119) == 8) && (y_4_10089 > 40)) && !((x_7_10098 > 91) && (x_7_10098 < 100))) {
                        if ((x_7_10098 > 100) && (y_4_10089 > 55)) {
                            break 'c11;
                        }
                        if ((y_4_10089 as f64) < (a_8_10112 + 2.5)) {
                            break 'c11;
                        }
                    }
                    if (((x_7_10098 >= 33) && ((y_4_10089 as f64) >= a_8_10112)) && ((y_4_10089 as f64) < b_4_10104)) {
                        { let t32 = (self.g_G_7141.r().wt_.get()); let t33 = i_4_10119; let t34 = (-(m::max(0.001, m::min(m::min((((b_4_10104 - (y_4_10089 as f64)) / 6.0) + (0.1 * self.f_wnoise_616(((x_7_10098 as f64) * 0.2), ((y_4_10089 as f64) * 0.4)))), (((x_7_10098 - 33) as f64) / 24.0)), 2.0)))); t32.set(t33, t34); };
                    } else {
                        if (((x_7_10098 >= 30) && ((y_4_10089 as f64) >= (a_8_10112 - 1.0))) && (m_7252.geti(i_4_10119) == 4)) {
                            { let t35 = (self.g_G_7141.r().wt_.get()); let t36 = i_4_10119; let t37 = self.f_clamp_2_1((((if ((y_4_10089 as f64) < a_8_10112) { 0.7 } else { (((y_4_10089 as f64) - b_4_10104) / 3.4) }) + 0.12) + (0.2 * self.f_wnoise_616(((x_7_10098 as f64) * 0.3), ((y_4_10089 as f64) * 0.4)))), 0.13, 9); t35.set(t36, t37); };
                        }
                    }
                    if ((x_7_10098 < 44) && (m_7252.geti(i_4_10119) == 4)) {
                        d_7_10143 = m::abs(((y_4_10089 as f64) - ((46.4 + ((x_7_10098 as f64) * 0.115)) + (0.9 * m::sin(((x_7_10098 as f64) * 0.16))))));;
                        u_3_10130 = ((0.3 + (d_7_10143 / 4.6)) + (0.14 * self.f_wnoise_616(((x_7_10098 as f64) * 0.25), ((y_4_10089 as f64) * 0.5))));;
                        self.g_G_7141.r().wd_.r().set(i_4_10119, u_3_10130);;
                    }
                    r_4_10151 = m::sqrt((((((x_7_10098 - 103) * (x_7_10098 - 103)) as f64) / 3.4) + ((((y_4_10089 - 48) * (y_4_10089 - 48)) as f64) * 2.2)));;
                    { let t38 = (self.g_G_7141.r().pp_.get()); let t39 = i_4_10119; let t40 = self.f_m1_619_0(((r_4_10151 * 5.2) + (16.0 * self.f_wnoise_616(((x_7_10098 as f64) * 0.09), ((y_4_10089 as f64) * 0.3)))), 64); t38.set(t39, t40); };
                    { let t41 = (self.g_G_7141.r().pa_.get()); let t42 = i_4_10119; let t43 = ((0.4 + (0.9 * m::exp(((-r_4_10151) / 6.0)))) + (0.3 * self.f_wnoise_616(((x_7_10098 as f64) * 0.08), (((y_4_10089 as f64) * 0.3) + 9.0)))); t41.set(t42, t43); };
                    d_8_10144 = m::min((b_4_10104 - (y_4_10089 as f64)), (((x_7_10098 - 33) as f64) * 0.33));;
                    { let t44 = (self.g_G_7141.r().pb_.get()); let t45 = i_4_10119; let t46 = (if ((x_7_10098 > 92) && (y_4_10089 < 50)) { 0.9 } else { (if (d_8_10144 < 1.2) { 3.7 } else { (if (d_8_10144 < 2.6) { 2.9 } else { (if (d_8_10144 < 5.0) { 2.1 } else { (1.1 + (0.5 * self.f_wnoise_616(((x_7_10098 as f64) * 0.07), ((y_4_10089 as f64) * 0.2)))) }) }) }) }); t44.set(t45, t46); };
                }
                x_7_10098 = x_7_10098 + 1;
            }
            y_4_10089 = y_4_10089 + 1;
        }
        i_5_10120 = 0;;
        'l12: while (i_5_10120 < 8192) {
            'c12: {
                x_8_10099 = ((i_5_10120 % 128) as f64);;
                y_5_10090 = (i32f(((i_5_10120 as f64) / 128.0)) | i32i(0));;
                h_3_10124 = m_7252.geti(i_5_10120);;
                e_4_10148 = (if (((y_5_10090 > 0) && (m_7252.geti((i_5_10120 - 128)) != h_3_10124)) && (h_3_10124 != 0)) { 1 } else { 0 });;
                v_3_10126 = S_7253.at(0).geti(i_5_10120);;
                r_5_10152 = self.f_wnoise_616((x_8_10099 * 0.35), ((y_5_10090 as f64) * 0.3));;
                u_4_10131 = self.f_hsh_615_0(((x_8_10099 * 7.7) + ((y_5_10090 as f64) * 3.1)));;
                a_9_10113 = self.f_m1_619_0(((((y_5_10090 as f64) * 0.9) + (2.2 * m::sin(((x_8_10099 * 0.1) + ((y_5_10090 as f64) * 0.1))))) + (x_8_10099 * 0.12)), 5);;
                { let t47 = (self.g_G_7141.r().z_.get()); let t48 = i_5_10120; let t49 = (Arr::<f64>::of(vec![1.0, 0.95, 0.8, 0.62, self.f_clamp_2_2((((58 - y_5_10090) as f64) / 24.0), 0.1, 0.6), 0.45, 0.55, 0.2, 0.25])).get(h_3_10124); t47.set(t48, t49); };
                if (!(h_3_10124 != 0) || (h_3_10124 == 6)) {
                    break 'c12;
                }
                d_9_10145 = (if (h_3_10124 == 3) { ((y_5_10090 as f64) - self.f_duneTop_1113_1(x_8_10099)) } else { (if (h_3_10124 == 2) { ((y_5_10090 as f64) - self.f_midTop_1112_1(x_8_10099)) } else { (if (h_3_10124 == 1) { ((y_5_10090 as f64) - self.f_farTop_1111_1(x_8_10099)) } else { ((y_5_10090 - 43) as f64) }) }) });;
                if (h_3_10124 < 4) {
                    { let t50 = (self.g_G_7141.r().sn_.get()); let t51 = i_5_10120; let t52 = ((((if (d_9_10145 < 1.6) { 0.1 } else { ((0.42 + (d_9_10145 * 0.03)) + (if (a_9_10113 < 2.0) { 0.0 } else { 0.42 })) }) + ((self.f_wnoise_616((x_8_10099 * 0.12), ((y_5_10090 as f64) * 0.3)) - 0.5) * 0.9)) + (if ((h_3_10124 == 3) && (x_8_10099 < (self.f_crestX_1114(y_5_10090) - 1.0))) { 0.14 } else { (-0.16) })) + (if ((h_3_10124 == 3) && (m::abs((x_8_10099 - self.f_crestX_1114(y_5_10090))) < 2.0)) { (-0.5) } else { 0.0 })); t50.set(t51, t52); };
                } else {
                    if (h_3_10124 == 4) {
                        { let t53 = (self.g_G_7141.r().sn_.get()); let t54 = i_5_10120; let t55 = (((0.76 + (if (a_9_10113 < 1.6) { 0.0 } else { 0.5 })) + ((self.f_wnoise_616((x_8_10099 * 0.09), (((y_5_10090 as f64) * 0.24) + 40.0)) - 0.5) * 1.1)) + (if (y_5_10090 > 54) { 0.2 } else { 0.0 })); t53.set(t54, t55); };
                    } else {
                        if (h_3_10124 == 5) {
                            { let t56 = (self.g_G_7141.r().sn_.get()); let t57 = i_5_10120; let t58 = (if ((e_4_10148 != 0) || (((S_7253.at(0).geti(i_5_10120) == 5) && (y_5_10090 > 8)) && (x_8_10099 > (self.f_cliffL_1115(y_5_10090) + 2.0)))) { (0.2 + (r_5_10152 * 0.6)) } else { 1.5 }); t56.set(t57, t58); };
                        } else {
                            if (h_3_10124 == 8) {
                                self.g_G_7141.r().sn_.r().set(i_5_10120, (if (v_3_10126 == 5) { 0.2 } else { 1.4 }));;
                            }
                        }
                    }
                }
                { let t59 = (self.g_G_7141.r().ha_.get()); let t60 = i_5_10120; let t61 = (if (h_3_10124 == 4) { (((if (self.g_G_7141.r().rip_.r().geti(i_5_10120) == 3) { 0.78 } else { 1.12 }) + ((self.f_hsh_615_0(((((i32f(x_8_10099) >> (1 & 31)) as f64) * 3.7) + ((y_5_10090 as f64) * 5.1))) - 0.4) * 0.7)) + ((self.f_wnoise_616((x_8_10099 * 0.1), (((y_5_10090 as f64) * 0.24) + 7.0)) - 0.5) * 1.3)) } else { (if ((h_3_10124 == 3) || (h_3_10124 == 2)) { ((if ((d_9_10145 < 1.5) && ((i32f(x_8_10099) & i32i(2)) != 0)) { 0.8 } else { (if (a_9_10113 < 1.5) { 1.05 } else { 1.5 }) }) + ((self.f_hsh_615_0(((((i32f(x_8_10099) >> (1 & 31)) as f64) * 1.7) + ((y_5_10090 as f64) * 3.1))) - 0.5) * 0.8)) } else { (if (((h_3_10124 == 8) && (v_3_10126 == 5)) || ((e_4_10148 != 0) && (h_3_10124 == 5))) { (0.3 + (u_4_10131 * 0.7)) } else { 9.0 }) }) }); t59.set(t60, t61); };
                { let t62 = (self.g_G_7141.r().sl_.get()); let t63 = i_5_10120; let t64 = (if (h_3_10124 == 4) { (0.92 + ((self.f_wnoise_616((x_8_10099 * 0.12), (((y_5_10090 as f64) * 0.42) + 5.0)) - 0.5) * 1.7)) } else { (if ((h_3_10124 == 3) || (h_3_10124 == 2)) { ((1.05 + ((self.f_wnoise_616((x_8_10099 * 0.12), (((y_5_10090 as f64) * 0.36) + 2.0)) - 0.5) * 1.5)) + (if (d_9_10145 < 1.5) { (-0.5) } else { 0.0 })) } else { (if (((h_3_10124 == 8) && (v_3_10126 == 5)) || ((e_4_10148 != 0) && (h_3_10124 == 5))) { (0.35 + (r_5_10152 * 0.5)) } else { 9.0 }) }) }); t62.set(t63, t64); };
                if (((h_3_10124 == 4) || ((h_3_10124 == 3) && (y_5_10090 > 32))) || ((h_3_10124 == 2) && (y_5_10090 > 35))) {
                    b_5_10105 = ((self.f_wnoise_616((x_8_10099 * 0.085), (((y_5_10090 as f64) * 0.2) + 30.0)) * 0.7) + (self.f_wnoise_616((x_8_10099 * 0.3), (((y_5_10090 as f64) * 0.5) + 8.0)) * 0.3));;
                    self.g_G_7141.r().gr_.r().set(i_5_10120, (((0.22 + (if (b_5_10105 < 0.44) { 0.3 } else { (1.1 - ((0.6 - b_5_10105) * 2.0)) })) + (if (h_3_10124 == 4) { 0.0 } else { (((43 - y_5_10090) as f64) * 0.09) })) + (0.14 * u_4_10131)));;
                    self.g_G_7141.r().gm_.r().seti(i_5_10120, 7);;
                    self.g_G_7141.r().gs_.r().seti(i_5_10120, (if (b_5_10105 < 0.3) { 3 } else { (2 + (if (u_4_10131 > 0.7) { 2 } else { 0 })) }));;
                    a_10_10114 = self.f_wnoise_616(((x_8_10099 * 0.1) + 50.0), (((y_5_10090 as f64) * 0.17) + 4.0));;
                    r_6_10153 = self.f_wnoise_616(((x_8_10099 * 0.42) + 9.0), ((y_5_10090 as f64) * 0.8));;
                    if ((((h_3_10124 == 4) && (a_10_10114 > 0.4)) && (r_6_10153 > 0.5)) && !(((y_5_10090 > 54) && (x_8_10099 < 50.0)) && (r_6_10153 < 0.7))) {
                        self.g_G_7141.r().gm_.r().seti(i_5_10120, 18);;
                        { let t65 = (self.g_G_7141.r().gs_.get()); let t66 = i_5_10120; let t67 = vg(&([1.0, 3.0, 4.0, 0.0, 5.0]), i64f(m::floor((self.f_wnoise_616(((x_8_10099 * 0.05) + 3.0), ((y_5_10090 as f64) * 0.09)) * 4.9)))); t65.set(t66, t67); };
                        if (u_4_10131 > 0.75) {
                            self.g_G_7141.r().gs_.r().seti(i_5_10120, (if (self.g_G_7141.r().gs_.r().geti(i_5_10120) == 1) { 2 } else { self.g_G_7141.r().gs_.r().geti(i_5_10120) }));;
                        }
                        { let t68 = (self.g_G_7141.r().gr_.get()); let t69 = i_5_10120; let t70 = t68.get(t69); let t71 = (t70 + 0.1); t68.set(t69, t71);  };
                    }
                }
                self.g_G_7141.r().sn_.r().set(i_5_10120, m::max(0.03, self.g_G_7141.r().sn_.r().get(i_5_10120)));;
                self.g_G_7141.r().ha_.r().set(i_5_10120, m::max(0.03, self.g_G_7141.r().ha_.r().get(i_5_10120)));;
                self.g_G_7141.r().sl_.r().set(i_5_10120, m::max(0.03, self.g_G_7141.r().sl_.r().get(i_5_10120)));;
            }
            i_5_10120 = i_5_10120 + 1;
        }
        x_9_10100 = 31;;
        'l13: while (x_9_10100 < 90) {
            a_11_10115 = self.f_back_1118(x_9_10100);;
            n_3_10133 = (1.2 + ((2.6 * self.f_hsh_615_0((((i32i(x_9_10100) >> (1 & 31)) as f64) * 2.7))) * (if ((x_9_10100 > 48) && (x_9_10100 < 80)) { 1.0 } else { 0.5 })));;
            y_6_10091 = 0;;
            'l14: while ((y_6_10091 as f64) < n_3_10133) {
                i_6_10121 = ((i64f(m::round(((a_11_10115 - 1.0) - (y_6_10091 as f64)))) * 128) + x_9_10100);;
                if (((m_7252.geti(i_6_10121) == 4) || (m_7252.geti(i_6_10121) == 2)) || (m_7252.geti(i_6_10121) == 3)) {
                    m_7252.seti(i_6_10121, 7);;
                    v_4_10127 = (if ((y_6_10091 as f64) > (n_3_10133 - 1.2)) { 4 } else { (if (y_6_10091 < 1) { 1 } else { (2 + (if (self.f_hsh_615_1(x_9_10100) > 0.5) { 1 } else { 0 })) }) });;
                    S_7253.at(0).seti(i_6_10121, v_4_10127);;
                    S_7253.at(1).seti(i_6_10121, v_4_10127);;
                    S_7253.at(2).seti(i_6_10121, v_4_10127);;
                    self.g_G_7141.r().sn_.r().set(i_6_10121, (if (((y_6_10091 as f64) > (n_3_10133 - 1.2)) && ((x_9_10100 % 5) < 3)) { 0.4 } else { 1.5 }));;
                    { let t78 = (self.g_G_7141.r().ha_.get()); let t79 = i_6_10121; let t80 = { let t75 = (self.g_G_7141.r().sl_.get()); let t76 = i_6_10121; let t77 = { let t72 = (self.g_G_7141.r().gr_.get()); let t73 = i_6_10121; let t74 = 9; t72.seti(t73, t74); t74 }; t75.seti(t76, t77); t77 }; t78.seti(t79, t80); };
                    self.g_G_7141.r().wt_.r().seti(i_6_10121, 9);;
                }
                y_6_10091 = y_6_10091 + 1;
            }
            x_9_10100 = x_9_10100 + 1;
        }
        x_10_10101 = 36;;
        'l15: while (x_10_10101 < 108) {
            a_12_10116 = self.f_front_1119(x_10_10101);;
            n_4_10134 = (0.4 + ((1.8 * self.f_hsh_615_0((((i32i(x_10_10101) >> (1 & 31)) as f64) * 5.9))) * (if (self.f_wnoise_616(((x_10_10101 as f64) * 0.16), 3.0) > 0.45) { 1.0 } else { 0.2 })));;
            y_7_10092 = 0;;
            'l16: while ((y_7_10092 as f64) < n_4_10134) {
                i_7_10122 = ((63.min(i64f(m::ceil((a_12_10116 + (y_7_10092 as f64))))) * 128) + x_10_10101);;
                if ((m_7252.geti(i_7_10122) == 4) && (self.g_G_7141.r().wt_.r().get(i_7_10122) > 0.0)) {
                    m_7252.seti(i_7_10122, 7);;
                    v_5_10128 = (if (y_7_10092 < 1) { 3 } else { 2 });;
                    S_7253.at(0).seti(i_7_10122, (v_5_10128 + 1));;
                    S_7253.at(1).seti(i_7_10122, v_5_10128);;
                    S_7253.at(2).seti(i_7_10122, v_5_10128);;
                    { let t90 = (self.g_G_7141.r().sn_.get()); let t91 = i_7_10122; let t92 = { let t87 = (self.g_G_7141.r().ha_.get()); let t88 = i_7_10122; let t89 = { let t84 = (self.g_G_7141.r().sl_.get()); let t85 = i_7_10122; let t86 = { let t81 = (self.g_G_7141.r().gr_.get()); let t82 = i_7_10122; let t83 = 9; t81.seti(t82, t83); t83 }; t84.seti(t85, t86); t86 }; t87.seti(t88, t89); t89 }; t90.seti(t91, t92); };
                }
                y_7_10092 = y_7_10092 + 1;
            }
            x_10_10101 = x_10_10101 + 1;
        }
    }

    fn f_ease__1127_0(&self, w_7273: &Ta<f64>, n_7274: i64, dt_7275: f64, T_7276: i64) {
        let mut z_7277: i64 = 0;
        let mut t_7278: f64 = f64::NAN;
        let mut i_7279: f64 = f64::NAN;
        if (w_7273.get(n_7274) >= 1.0) {
            return;
        }
        t_7278 = m::min(1.0, (w_7273.get(n_7274) + (dt_7275 / (T_7276 as f64))));;
        i_7279 = ((1.0 - t_7278) / (1.0 - w_7273.get(n_7274)));;
        z_7277 = 0;;
        'l1: while (z_7277 < w_7273.len()) {
            { let t0 = z_7277; let t1 = w_7273.get(t0); let t2 = (t1 * i_7279); w_7273.set(t0, t2);  };
            z_7277 = z_7277 + 1;
        }
        w_7273.set(n_7274, t_7278);;
    }

    fn f_ease__1127_1(&self, w_7273: &Arr<f64>, n_7274: f64, dt_7275: f64, T_7276: i64) {
        let mut z_7277: i64 = 0;
        let mut t_7278: f64 = f64::NAN;
        let mut i_7279: f64 = f64::NAN;
        if (w_7273.getf(n_7274) >= 1.0) {
            return;
        }
        t_7278 = m::min(1.0, (w_7273.getf(n_7274) + (dt_7275 / (T_7276 as f64))));;
        i_7279 = ((1.0 - t_7278) / (1.0 - w_7273.getf(n_7274)));;
        z_7277 = 0;;
        'l1: while (z_7277 < w_7273.len()) {
            { let t0 = z_7277; let t1 = w_7273.get(t0); let t2 = (t1 * i_7279); w_7273.set(t0, t2);  };
            z_7277 = z_7277 + 1;
        }
        w_7273.setf(n_7274, t_7278);;
    }

    fn f_state_1130(&self, k_7285: &R<S8>, s_7286: &R<S5>, o_7287: &R<S0>) -> Sym {
        let mut sc_7288: Sym = Sym(0);
        let mut n_7289: f64 = f64::NAN;
        let mut i_7290: i64 = 0;
        let mut j_7291: i64 = 0;
        let mut w_7292: i64 = 0;
        let mut q_7293: Sym = Sym(0);
        let mut dt_7294: f64 = f64::NAN;
        let mut a_7295: Arr<f64> = <Arr<f64>>::u();
        let mut b_7296: [f64; 3] = <[f64; 3]>::u();
        let mut t_7297: f64 = f64::NAN;
        let mut v_7298: f64 = f64::NAN;
        let mut z_7299: i64 = 0;
        let mut j_2_10160: i64 = 0;
        let mut j_3_10161: i64 = 0;
        let mut j_4_10162: i64 = 0;
        let mut v_3_10164: f64 = f64::NAN;
        let mut q_3_10166: Sym = Sym(0);
        let mut w_3_10168: i64 = 0;
        let mut t_3_10170: f64 = f64::NAN;
        sc_7288 = (if (o_7287.page_.get().some() && (self.g_NUM_7134.dg(o_7287.page_.get())).some()) { o_7287.page_.get() } else { (if (o_7287.wx_.get() == Sym(134)) { Sym(134) } else { (if (o_7287.wx_.get() == Sym(132)) { Sym(132) } else { (if (o_7287.wx_.get() == Sym(131)) { Sym(131) } else { (if (o_7287.wx_.get() == Sym(130)) { Sym(130) } else { (if (o_7287.wind_.get() > 22.0) { Sym(135) } else { Sym(133) }) }) }) }) }) });
        n_7289 = { let t0 = ({ let t1: f64 = 0.0; let t2: f64 = 1.0; let t3: f64 = 2.0; R::new(S17 { d: [Cell::new(t1), Cell::new(t2), Cell::new(t3)], x: Default::default() }) }).dg(o_7287.tod_.get()); if tr(t0) { t0 } else { 0.0 } };
        dt_7294 = k_7285.dt_.get();
        if !s_7286.wt_.get().some() {
            s_7286.wt_.set(Ta::<f64>::new(12.0));;
            s_7286.wt_.r().seti({ let x_ = sc_7288; self.g_WX_7127.index_by(|y| *y == x_) }, 1);;
            s_7286.hw_.set(Arr::<f64>::of(vec![0.0; 3 as usize]));;
            s_7286.hw_.r().setf(n_7289, 1.0);;
            s_7286.g_.set(Ta::<f64>::new(8.0));;
            s_7286.d[16].set(1.0);;
            s_7286.sc_.set(sc_7288);;
            s_7286.d[17].set(n_7289);;
            s_7286.d[18].set(99.0);;
            s_7286.d[19].set(((k_7285.t_.get() / 6.0) % 1.0));;
            s_7286.d[20].set(((k_7285.t_.get() * 20.0) % 128.0));;
            s_7286.d[21].set(((k_7285.t_.get() * 5.0) % 64.0));;
            s_7286.d[22].set(((k_7285.t_.get() * 5.0) % 1024.0));;
            s_7286.d[23].set((((k_7285.t_.get() * 1.5) % 2048.0) + 0.000001));;
            s_7286.d[5].set(((k_7285.t_.get() * 1.1) + 0.000001));;
            s_7286.d[24].set((((k_7285.t_.get() * 9.0) % 256.0) + 0.000001));;
            s_7286.d[25].set(-1.0);;
            s_7286.d[26].set(0.0);;
            s_7286.d[27].set((3.0 + 1e-9));;
            s_7286.d[28].set(0.0);;
            self.g_EVK_7204.clone().for_each(|b0_: Sym, b1_: i64| { let mut e_7300: Sym = b0_;         s_7286.ds(e_7300, 99.5);;
 });
            s_7286.d[29].set((1.5 + 1e-9));;
            s_7286.d[30].set(0.0);;
        }
        if (s_7286.sc_.get() != sc_7288) {
            if ((((sc_7288 == Sym(133)) || (sc_7288 == Sym(136))) && ((s_7286.sc_.get() == Sym(132)) || (s_7286.sc_.get() == Sym(137)))) && (s_7286.d[18].get() > 6.0)) {
                s_7286.d[25].set(0.0);;
                s_7286.d[27].set(5.0);;
                s_7286.d[28].set(0.0);;
                s_7286.d[31].set(1.0);;
            } else {
                if ((sc_7288 != Sym(133)) && (sc_7288 != Sym(136))) {
                    s_7286.d[25].set(-1.0);;
                }
            }
            s_7286.sc_.set(sc_7288);;
            s_7286.d[18].set(0.0);;
        }
        s_7286.d[17].set(n_7289);;
        {  let t4 = s_7286.d[18].get(); let t5 = (t4 + dt_7294); s_7286.d[18].set(t5);  };
        self.f_ease__1127_0(&s_7286.wt_.get(), { let x_ = sc_7288; self.g_WX_7127.index_by(|y| *y == x_) }, dt_7294, 10);
        self.f_ease__1127_1(&s_7286.hw_.get(), n_7289, dt_7294, 12);
        self.g_HW_7157.set(s_7286.hw_.get());;
        j_7291 = 0;;
        'l1: while (j_7291 < self.g_KEYS_7135.len()) {
            v_7298 = 0.0;;
            q_7293 = self.g_KEYS_7135.get(j_7291);;
            w_7292 = 0;;
            'l2: while (w_7292 < 12) {
                if (s_7286.wt_.r().get(w_7292) > 0.0) {
                    v_7298 = (v_7298 + ({ let t6 = (self.g_NUM_7134.dg(self.g_WX_7127.get(w_7292))).dg(q_7293); if tr(t6) { t6 } else { 0.0 } } * s_7286.wt_.r().get(w_7292)));;
                }
                w_7292 = w_7292 + 1;
            }
            self.g_P_7154.ds(q_7293, v_7298);;
            j_7291 = j_7291 + 1;
        }
        j_2_10160 = 0;;
        'l3: while (j_2_10160 < 8) {
            q_3_10166 = self.g_SLOW_7136.get(j_2_10160);;
            t_7297 = (if ((j_2_10160 == 0) && (s_7286.d[25].get() >= 0.0)) { 1.0 } else { { let t7 = self.g_NUM_7134.dg(sc_7288).dg(q_3_10166); if tr(t7) { t7 } else { 0.0 } } });;
            v_3_10164 = s_7286.g_.r().get(j_2_10160);;
            if tr(s_7286.d[16].get()) {
                v_3_10164 = t_7297;;
            } else {
                if (s_7286.d[18].get() > ((if (j_2_10160 > 5) { 2 } else { 4 }) as f64)) {
                    v_3_10164 = (if (v_3_10164 < t_7297) { m::min(t_7297, (v_3_10164 + (dt_7294 / vg(&self.g_UP_7137, j_2_10160)))) } else { m::max(t_7297, (v_3_10164 - (dt_7294 / vg(&self.g_DN_7138, j_2_10160)))) });;
                }
            }
            s_7286.g_.r().set(j_2_10160, v_3_10164);;
            self.g_P_7154.ds(q_3_10166, v_3_10164);;
            j_2_10160 = j_2_10160 + 1;
        }
        s_7286.d[16].set(0.0);;
        {  let t8 = s_7286.d[19].get(); let t9 = (t8 + (dt_7294 / 6.0)); s_7286.d[19].set(t9);  };
        {  let t10 = self.f_m1_619_0((s_7286.d[20].get() + (dt_7294 * (26.0 + (6.0 * self.g_P_7154.d[0].get())))), 128); s_7286.d[20].set(t10); };
        {  let t11 = self.f_m1_619_0((s_7286.d[21].get() + (dt_7294 * ((7.0 + (10.0 * self.g_P_7154.d[2].get())) + (3.0 * self.g_P_7154.d[0].get())))), 64); s_7286.d[21].set(t11); };
        {  let t12 = s_7286.d[22].get(); let t13 = (t12 + (dt_7294 * 4.0)); s_7286.d[22].set(t13);  };
        {  let t14 = s_7286.d[23].get(); let t15 = (t14 + (dt_7294 * (1.3 + (6.0 * self.g_P_7154.d[2].get())))); s_7286.d[23].set(t15);  };
        {  let t16 = s_7286.d[5].get(); let t17 = (t16 + (dt_7294 * (1.0 + (2.4 * self.g_P_7154.d[2].get())))); s_7286.d[5].set(t17);  };
        {  let t18 = s_7286.d[24].get(); let t19 = (t18 + (dt_7294 * (5.0 + (30.0 * self.g_P_7154.d[2].get())))); s_7286.d[24].set(t19);  };
        self.g_HS_7160.set(Arr::<f64>::of(vec![]));;
        j_3_10161 = 0;;
        'l4: while (j_3_10161 < 9) {
            let _ = self.g_CUR_7156.at(j_3_10161).fill(0.0);
            j_3_10161 = j_3_10161 + 1;
        }
        i_7290 = 0;;
        'l5: while (i_7290 < 3) {
            'c5: {
                if (s_7286.hw_.r().get(i_7290) < 0.001) {
                    break 'c5;
                }
                let _ = self.g_HS_7160.r().push((i_7290 as f64));
                j_4_10162 = 0;;
                'l6: while (j_4_10162 < 9) {
                    a_7295 = self.g_SK_7155.at(i_7290).get(j_4_10162);;
                    let _ = a_7295.fill(0.0);
                    w_3_10168 = 0;;
                    'l7: while (w_3_10168 < 12) {
                        if (s_7286.wt_.r().get(w_3_10168) > 0.001) {
                            b_7296 = (self.g_LT_7139.dg(self.g_WX_7127.get(w_3_10168))).at(i_7290).get(j_4_10162);;
                            t_3_10170 = s_7286.wt_.r().get(w_3_10168);;
                            {  let t20 = a_7295.get(0); let t21 = (t20 + (b_7296[0] * t_3_10170)); a_7295.set(0, t21);  };
                            {  let t22 = a_7295.get(1); let t23 = (t22 + (b_7296[1] * t_3_10170)); a_7295.set(1, t23);  };
                            {  let t24 = a_7295.get(2); let t25 = (t24 + (b_7296[2] * t_3_10170)); a_7295.set(2, t25);  };
                        }
                        w_3_10168 = w_3_10168 + 1;
                    }
                    z_7299 = 0;;
                    'l8: while (z_7299 < 3) {
                        { let t26 = self.g_CUR_7156.get(j_4_10162); let t27 = z_7299; let t28 = t26.get(t27); let t29 = (t28 + (a_7295.get(z_7299) * s_7286.hw_.r().get(i_7290))); t26.set(t27, t29);  };
                        z_7299 = z_7299 + 1;
                    }
                    j_4_10162 = j_4_10162 + 1;
                }
            }
            i_7290 = i_7290 + 1;
        }
        return sc_7288;
    }

    fn f_events_1163(&self, k_7656: &R<S8>, s_7657: &R<S5>) {
        let mut i_7658: i64 = 0;
        let mut q_7659: Sym = Sym(0);
        let mut L_7660: Arr<Sym> = <Arr<Sym>>::u();
        let mut dt_7661: f64 = f64::NAN;
        L_7660 = self.g_EV_7205.dg(s_7657.sc_.get());
        dt_7661 = k_7656.dt_.get();
        i_7658 = 0;;
        'l1: while (i_7658 < 7) {
            if (s_7657.dg(self.g_EVK_7204.get(i_7658)) < 90.0) {
                { let t0 = self.g_EVK_7204.get(i_7658); let t1 = s_7657.dg(t0); let t2 = (t1 + dt_7661); s_7657.ds(t0, t2);  };
            }
            i_7658 = i_7658 + 1;
        }
        {  let t3 = s_7657.d[27].get(); let t4 = (t3 - dt_7661); s_7657.d[27].set(t4);  };
        if (s_7657.d[27].get() <= 0.0) {
            q_7659 = L_7660.getf((s_7657.d[28].get() % (L_7660.len() as f64)));;
            if tr(s_7657.d[31].get()) {
                q_7659 = Sym(138);;
                s_7657.d[31].set(0.0);;
            }
            {  let t5 = s_7657.d[28].get(); let n_ = t5 + 1.0; s_7657.d[28].set(n_);  };
            if (((self.g_HW_7157.r().get(2) > 0.5) && tr((s_7657.d[28].get() % 2.0))) && (self.g_P_7154.d[6].get() < 0.5)) {
                s_7657.d[32].set(0.0);;
            }
            if (s_7657.dg(q_7659) > ((if (q_7659 == Sym(139)) { 60 } else { (if (q_7659 == Sym(140)) { 17 } else { 14 }) }) as f64)) {
                s_7657.ds(q_7659, 0.0);;
            }
            {  let t6 = (9.0 + (3.0 * self.f_hsh_615_0((s_7657.d[28].get() * 3.7)))); s_7657.d[27].set(t6); };
        }
        {  let t7 = s_7657.d[29].get(); let t8 = (t7 + dt_7661); s_7657.d[29].set(t8);  };
        if (s_7657.d[29].get() > 5.0) {
            {  let t9 = s_7657.d[29].get(); let t10 = (t9 - 5.0); s_7657.d[29].set(t10);  };
            {  let t11 = s_7657.d[30].get(); let n_ = t11 + 1.0; s_7657.d[30].set(n_);  };
        }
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

    fn f_make_595(&self, c_3777: &R<S22>) -> R<S11> {
        let mut f_3778: R<S11> = <R<S11>>::u();
        f_3778 = R::new(S11 { m_: JC::new(<R<S23>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(142)) { 1.0 } else { (if (c_3777.size_.get() == Sym(143)) { 0.66 } else { (if (c_3777.size_.get() == Sym(144)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_wt_1129(&self, s_7283: &R<S5>, n_7284: Sym) -> f64 {
        return s_7283.wt_.r().get({ let x_ = n_7284; self.g_WX_7127.index_by(|y| *y == x_) });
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
        let mut i_2_8931: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8931 = (K_3783 - 1);;
        'l2: while (i_2_8931 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8931) * ((i_2_8931 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8931);;
            o_3795.set(i_2_8931, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8931 = i_2_8931 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(146) } };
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
        let mut j_2_8915: i64 = 0;
        let mut f_2_8916: f64 = f64::NAN;
        let mut g_2_8917: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8916 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8917 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8915 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8916)) + (l_g_NZ_3703.get((a_3745 + j_2_8915)) * f_2_8916)) * (1.0 - g_2_8917)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8916)) + (l_g_NZ_3703.get((b_3746 + j_2_8915)) * f_2_8916)) * g_2_8917));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S11>) {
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
        let mut m_3824: R<S23> = <R<S23>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8934: i64 = 0;
        let mut y_3_8935: i64 = 0;
        let mut y_4_8936: i64 = 0;
        let mut y_5_8937: i64 = 0;
        let mut y_6_8938: i64 = 0;
        let mut x_3_8940: i64 = 0;
        let mut x_4_8941: i64 = 0;
        let mut x_5_8942: i64 = 0;
        let mut d_3_8944: f64 = f64::NAN;
        let mut c_3_8946: i64 = 0;
        let mut c_4_8947: i64 = 0;
        let mut c_5_8948: i64 = 0;
        let mut b_3_8950: f64 = f64::NAN;
        let mut a_3_8952: f64 = f64::NAN;
        let mut a_4_8953: f64 = f64::NAN;
        let mut i_3_8955: i64 = 0;
        let mut i_4_8956: i64 = 0;
        let mut i_5_8957: i64 = 0;
        let mut p_3_8959: i64 = 0;
        let mut p_4_8960: f64 = f64::NAN;
        let mut j_3_8962: i64 = 0;
        let mut j_4_8963: i64 = 0;
        let mut q_3_8965: i64 = 0;
        let mut q_4_8966: f64 = f64::NAN;
        let mut g_3_8968: i64 = 0;
        let mut g_4_8969: f64 = f64::NAN;
        let mut g_5_8970: f64 = f64::NAN;
        let mut g_6_8971: f64 = f64::NAN;
        let mut g_7_8972: f64 = f64::NAN;
        let mut g_8_8973: f64 = f64::NAN;
        let mut e_3_8975: f64 = f64::NAN;
        let mut e_4_8976: R<S24> = <R<S24>>::u();
        let mut hi_3_8979: f64 = f64::NAN;
        let mut lo_3_8981: f64 = f64::NAN;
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
                g_3_8968 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8968, (a_3813 / d_3816));;
                    H_3822.set(g_3_8968, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8968, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8975 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8975 > 1.01) {
            i_3_8955 = 0;;
            'l5: while (i_3_8955 < A_3821.len()) {
                { let t0 = i_3_8955; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8955) - 0.45) * e_3_8975)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8955; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8955) - 0.4) * e_3_8975)), 0, 1); U_3823.set(t2, t3); };
                i_3_8955 = i_3_8955 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S23 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S24>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8940 = 0;;
        'l6: while (x_3_8940 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8940; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8940; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8934 = 0;;
            'l7: while (y_2_8934 < h_3806) {
                if (A_3821.get(((((y_2_8934 + 1) * s_3807) + x_3_8940) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8940) < 0) {
                        m_3824.ty_.r().seti(x_3_8940, y_2_8934);;
                    }
                    m_3824.by_.r().seti(x_3_8940, y_2_8934);;
                }
                y_2_8934 = y_2_8934 + 1;
            }
            x_3_8940 = x_3_8940 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S24>>::of(vec![]));;
        i_4_8956 = 0;;
        'l8: while (i_4_8956 < 2) {
            c_3_8946 = 0;; y_3_8935 = 1;;
            'l9: while (y_3_8935 <= h_3806) {
                if (A_3821.get(((y_3_8935 * s_3807) + (if (i_4_8956 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8946 = c_3_8946 + 1;
                }
                y_3_8935 = y_3_8935 + 1;
            }
            q_3_8965 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8956; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8946 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8946 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8976 = R::new(S24 { p_: JC::new(Ta::<i32>::new(((q_3_8965 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8965 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8965 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8965 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8976.clone());
            d_3_8944 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8956 * 40) as f64));;
            x_4_8941 = 0;;
            'l10: while (x_4_8941 < q_3_8965) {
                u_3802 = (((x_4_8941 as f64) + 0.5) / (q_3_8965 as f64));;
                j_3_8962 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8941 as f64) * 1.35)))));;
                if (i_4_8956 != 0) {
                    j_3_8962 = ((w_3805 - 1) - j_3_8962);;
                }
                g_4_8969 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8952 = self.f_cl_590_1((m::pow(g_4_8969, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8941 as f64) * 0.17) / sx_3803) + d_3_8944), 3.0) * 2.0) + self.f_nz_591(((((x_4_8941 as f64) * 0.45) / sx_3803) + d_3_8944), 9.0))))), 0.05, 1);;
                a_4_8953 = (1.0 - ((1.0 - a_3_8952) * m::min(1.0, ((x_4_8941 as f64) / 3.0))));;
                b_3_8950 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8941 as f64) * 0.09) / sx_3803) + d_3_8944), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8936 = (h_3806 - 1);;
                'l11: while (y_4_8936 >= 0) {
                    if (A_3821.get(((((y_4_8936 + 1) * s_3807) + j_3_8962) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8936 as f64);;
                        }
                        lo_3826 = (y_4_8936 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8936 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8936 = y_4_8936 - 1;
                }
                if ((x_4_8941 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8941 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8976.m_.r().set(x_4_8941, (0.85 * m::min(1.0, (((x_4_8941 + 1) as f64) / 4.0))));;
                y_5_8937 = 0;;
                'l12: while (y_5_8937 < h_3806) {
                    'c12: {
                        g_5_8970 = (b_3_8950 + ((((y_5_8937 as f64) + 0.5) - b_3_8950) / (if ((y_5_8937 as f64) < b_3_8950) { a_4_8953 } else { (0.2 + (0.8 * a_4_8953)) })));;
                        p_3_8959 = i64f(m::floor(g_5_8970));;
                        if (((p_3_8959 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8959 > (-5))) {
                            p_3_8959 = 0;;
                        }
                        c_4_8947 = ((y_5_8937 * q_3_8965) + x_4_8941);;
                        if ((p_3_8959 < 0) || (p_3_8959 >= h_3806)) {
                            e_4_8976.k_.r().seti(c_4_8947, 0);;
                            break 'c12;
                        }
                        e_4_8976.p_.r().seti(c_4_8947, ((p_3_8959 * w_3805) + j_3_8962));;
                        g_6_8971 = ((0.5 + (self.f_nz_591((((((x_4_8941 as f64) * 0.1) / sx_3803) + ((y_5_8937 as f64) * 0.05)) + d_3_8944), ((((y_5_8937 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8941 as f64) * 0.31) / sx_3803) + d_3_8944), ((((y_5_8937 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8976.k_.get(); let t15 = c_4_8947; let t16 = self.f_cl_590_0((((g_6_8971 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8959 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8976.k_.get(); let t18 = c_4_8947; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8941 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8972 = self.f_cl_590_0((((p_3_8959 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8976.v_.get(); let t22 = c_4_8947; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8972)) + (0.4 * self.f_nz_591(((((x_4_8941 as f64) * 0.13) / sx_3803) + d_3_8944), ((((y_5_8937 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8956 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8937 = y_5_8937 + 1;
                }
                x_4_8941 = x_4_8941 + 1;
            }
            i_4_8956 = i_4_8956 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8957 = 0;;
        'l13: while (i_5_8957 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8957)) {
                y_6_8938 = 0;;
                'l14: while (y_6_8938 < h_3806) {
                    'c14: {
                        x_5_8942 = 0;;
                        'l15: while ((x_5_8942 < w_3805) && (A_3821.get((((y_6_8938 + 1) * s_3807) + (if (i_5_8957 != 0) { (w_3805 - x_5_8942) } else { (x_5_8942 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8938 * w_3805) + (if (i_5_8957 != 0) { ((w_3805 - 1) - x_5_8942) } else { x_5_8942 })), 1);;
                            x_5_8942 = x_5_8942 + 1;
                        }
                        if (x_5_8942 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8963 = 0;;
                        'l16: while ((j_4_8963 < 26) && ((x_5_8942 + j_4_8963) < w_3805)) {
                            c_5_8948 = (if (i_5_8957 != 0) { (((w_3805 - 1) - x_5_8942) - j_4_8963) } else { (x_5_8942 + j_4_8963) });;
                            g_8_8973 = ((0.45 + (self.f_nz_591(((((c_5_8948 as f64) * 0.09) / sx_3803) + ((i_5_8957 * 40) as f64)), ((((y_6_8938 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8948 as f64) * 0.3) / sx_3803), ((((y_6_8938 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8938 * w_3805) + c_5_8948); let t26 = m::max(m_3824.F_.r().get(((y_6_8938 * w_3805) + c_5_8948)), (1.0 - self.f_cl_590_0((((j_4_8963 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8973, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8938 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8948 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8938 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8963 = j_4_8963 + 1;
                        }
                    }
                    y_6_8938 = y_6_8938 + 1;
                }
            }
            i_5_8957 = i_5_8957 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8960 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8966 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8960) + (((v3_3801 - 0.5) * q_4_8966) * 0.4)));;
        lo_3_8981 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8979 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8981 = { let a_ = f_3796.rest_.get(); hi_3_8979 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8981, hi_3_8979))) as f64); f_3796.rest_.set(t27); };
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
        let mut m_3838: R<S23> = <R<S23>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8982: f64 = f64::NAN;
        let mut p_2_8983: i64 = 0;
        let mut p_3_8984: f64 = f64::NAN;
        let mut p_4_8985: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8986: i64 = 0;
        let mut a_3_8987: f64 = f64::NAN;
        let mut u_2_8988: f64 = f64::NAN;
        let mut u_3_8989: f64 = f64::NAN;
        let mut u_4_8990: f64 = f64::NAN;
        let mut i_3_8992: i64 = 0;
        let mut k_3_8994: f64 = f64::NAN;
        let mut k_4_8995: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8982 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8982 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8982) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8982);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8982);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8982 < 0.004)) {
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
        if ((w_2_8982 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8982 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8986 = 0;;
            'l1: while (a_2_8986 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8986 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8983 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8983 > 0) && ((p_2_8983 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8983) - m_3838.ty_.r().geti(p_2_8983)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8986 = a_2_8986 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8984 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8984) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8984) as f64)) + (((m_3838.by_.r().getif(p_3_8984) - m_3838.ty_.r().getif(p_3_8984)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8987 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8985 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8985 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8992 = 0;;
            'l2: while (i_3_8992 < p_4_8985.len()) {
                'c2: {
                    u_2_8988 = (f_3830.ub_.get() - p_4_8985.at(i_3_8992)[0]);;
                    if (u_2_8988 < 0.0) {
                        break 'c2;
                    }
                    u_3_8989 = ((if (u_2_8988 < 0.07) { (u_2_8988 / 0.07) } else { m::exp(((-(u_2_8988 - 0.07)) * 4.2)) }) * p_4_8985.at(i_3_8992)[1]);;
                    if (u_3_8989 >= a_3_8987) {
                        a_3_8987 = u_3_8989;;
                        {  let t16 = ((if (((i_3_8992 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8992) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8992 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8992 = i_3_8992 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8990 = ((f_3830.ub_.get() - p_4_8985.at(1)[0]) - 0.03);;
                k_3_8994 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8990 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8990 < k_3_8994) { 1.0 } else { m::exp(((-(u_4_8990 - k_3_8994)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8995 = (self.f_cl_590_0(((w_2_8982 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8987 < 0.02) { 1e-9 } else { (a_3_8987 * k_4_8995) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8995)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_pals_1132(&self, fa_7301: f64, w12_7302: &Ta<f64>) {
        let l_g_MIX_7159 = self.g_MIX_7159.sl();
        let mut hh_7303: i64 = 0;
        let mut h_7304: f64 = f64::NAN;
        let mut m_7305: i64 = 0;
        let mut s_7306: i64 = 0;
        let mut z_7307: i64 = 0;
        let mut a_7308: R<S25> = <R<S25>>::u();
        let mut c_7309: [f64; 3] = <[f64; 3]>::u();
        let mut r_7310: i64 = 0;
        let mut b_7311: f64 = f64::NAN;
        let mut t_7312: f64 = f64::NAN;
        let mut dk_7313: Arr<f64> = <Arr<f64>>::u();
        let mut li_7314: Arr<f64> = <Arr<f64>>::u();
        let mut air_7315: Arr<f64> = <Arr<f64>>::u();
        let mut am_7316: f64 = f64::NAN;
        let mut lm_7317: f64 = f64::NAN;
        let mut gy_7318: f64 = f64::NAN;
        let mut cl_7319: [f64; 3] = <[f64; 3]>::u();
        let mut wet_7320: f64 = f64::NAN;
        let mut g_7321: f64 = f64::NAN;
        let mut hh_2_10174: i64 = 0;
        let mut hh_3_10175: i64 = 0;
        let mut h_3_10177: f64 = f64::NAN;
        let mut m_3_10183: i64 = 0;
        let mut s_3_10188: i64 = 0;
        let mut c_3_10190: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut r_3_10192: i64 = 0;
        let mut t_3_10195: f64 = f64::NAN;
        let mut z_3_10197: i64 = 0;
        let mut b_3_10199: f64 = f64::NAN;
        let mut b_4_10200: f64 = f64::NAN;
        cl_7319 = [235.0, 222.0, 255.0];
        wet_7320 = m::min(1.0, (self.g_P_7154.d[25].get() * 1.05));
        hh_7303 = 0;;
        'l1: while (hh_7303 < self.g_HS_7160.r().len()) {
            h_7304 = self.g_HS_7160.r().get(hh_7303);;
            dk_7313 = self.g_SK_7155.atf(h_7304).get(3);;
            li_7314 = self.g_SK_7155.atf(h_7304).get(4);;
            air_7315 = self.g_SK_7155.atf(h_7304).get(5);;
            gy_7318 = self.g_SK_7155.atf(h_7304).at(8).get(0);;
            m_7305 = 1;;
            'l2: while (m_7305 < 19) {
                a_7308 = self.g_MT_7129.get(m_7305);;
                am_7316 = (a_7308.z_.get() * ((0.12 + (0.5 * self.g_P_7154.d[5].get())) + (if tr(h_7304) { 0.1 } else { 0.0 })));;
                g_7321 = (if ((((m_7305 == 12) || (m_7305 == 16)) || (m_7305 == 7)) || (m_7305 == 14)) { (gy_7318 * 0.62) } else { (if ((m_7305 == 18) || (m_7305 == 15)) { (gy_7318 * 0.4) } else { gy_7318 }) });;
                s_7306 = 0;;
                'l3: while (s_7306 < 6) {
                    c_7309 = a_7308.h_.r().atf(h_7304).get(s_7306);;
                    r_7310 = (((m_7305 * 6) + s_7306) * 3);;
                    lm_7317 = ((((c_7309[0] * 0.3) + (c_7309[1] * 0.55)) + (c_7309[2] * 0.15)) / 255.0);;
                    t_7312 = (if (h_7304 == 0.0) { ((lm_7317 - 0.36) / 0.6) } else { (if (h_7304 == 1.0) { ((lm_7317 - 0.18) / 0.65) } else { ((lm_7317 - 0.12) / 0.7) }) });;
                    z_7307 = 0;;
                    'l4: while (z_7307 < 3) {
                        b_7311 = vg(&c_7309, z_7307);;
                        if (a_7308.w_.get().some() && (wet_7320 > 0.01)) {
                            b_7311 = (b_7311 + (((if (h_7304 == 0.0) { vg(&a_7308.w_.r().at(s_7306), z_7307) } else { (b_7311 * 0.82) }) - b_7311) * wet_7320));;
                        }
                        b_7311 = (b_7311 + (((dk_7313.get(z_7307) + ((li_7314.get(z_7307) - dk_7313.get(z_7307)) * t_7312)) - b_7311) * g_7321));;
                        if (((self.g_P_7154.d[9].get() < 0.5) && (h_7304 == 0.0)) && (m_7305 < 9)) {
                            b_7311 = (b_7311 + ((((dk_7313.get(z_7307) + ((li_7314.get(z_7307) - dk_7313.get(z_7307)) * 0.62)) - b_7311) * 0.18) * (1.0 - (self.g_P_7154.d[9].get() * 2.0))));;
                        }
                        b_7311 = (b_7311 + ((air_7315.get(z_7307) - b_7311) * am_7316));;
                        if (fa_7301 > 0.01) {
                            b_7311 = (b_7311 + (((vg(&cl_7319, z_7307) - b_7311) * fa_7301) * (if (s_7306 > 3) { 0.5 } else { 0.12 })));;
                        }
                        self.g_PAL_7158.atf(h_7304).set((r_7310 + z_7307), (if (b_7311 < 0.0) { 0.0 } else { (if (b_7311 > 255.0) { 255.0 } else { b_7311 }) }));;
                        z_7307 = z_7307 + 1;
                    }
                    s_7306 = s_7306 + 1;
                }
                m_7305 = m_7305 + 1;
            }
            hh_7303 = hh_7303 + 1;
        }
        hh_2_10174 = 0;;
        'l5: while (hh_2_10174 < self.g_HS_7160.r().len()) {
            h_3_10177 = self.g_HS_7160.r().get(hh_2_10174);;
            s_3_10188 = 0;;
            'l6: while (s_3_10188 < 6) {
                t_3_10195 = ((s_3_10188 as f64) / 5.0);;
                z_3_10197 = 0;;
                'l7: while (z_3_10197 < 3) {
                    b_3_10199 = 0.0;;
                    m_3_10183 = 0;;
                    'l8: while (m_3_10183 < 12) {
                        if (w12_7302.get(m_3_10183) > 0.001) {
                            c_3_10190 = (self.g_WC_7130.dg(self.g_WX_7127.get(m_3_10183))).getf(h_3_10177);;
                            b_3_10199 = (b_3_10199 + ((if (t_3_10195 < 0.5) { (vg(&c_3_10190.at(0), z_3_10197) + (((vg(&c_3_10190.at(1), z_3_10197) - vg(&c_3_10190.at(0), z_3_10197)) * t_3_10195) * 2.0)) } else { (vg(&c_3_10190.at(1), z_3_10197) + ((vg(&c_3_10190.at(2), z_3_10197) - vg(&c_3_10190.at(1), z_3_10197)) * ((t_3_10195 * 2.0) - 1.0))) }) * w12_7302.get(m_3_10183)));;
                        }
                        m_3_10183 = m_3_10183 + 1;
                    }
                    self.g_PAL_7158.atf(h_3_10177).set((((72 + s_3_10188) * 3) + z_3_10197), (b_3_10199 + (((vg(&cl_7319, z_3_10197) - b_3_10199) * fa_7301) * 0.15)));;
                    z_3_10197 = z_3_10197 + 1;
                }
                s_3_10188 = s_3_10188 + 1;
            }
            hh_2_10174 = hh_2_10174 + 1;
        }
        r_3_10192 = 0;;
        'l9: while (r_3_10192 < (114 * 3)) {
            b_4_10200 = 0.0;;
            hh_3_10175 = 0;;
            'l10: while (hh_3_10175 < self.g_HS_7160.r().len()) {
                b_4_10200 = (b_4_10200 + (self.g_PAL_7158.atf(self.g_HS_7160.r().get(hh_3_10175)).get(r_3_10192) * self.g_HW_7157.r().getf(self.g_HS_7160.r().get(hh_3_10175))));;
                hh_3_10175 = hh_3_10175 + 1;
            }
            l_g_MIX_7159.set(r_3_10192, b_4_10200);;
            r_3_10192 = r_3_10192 + 1;
        }
    }

    fn f_bl3_618_0(&self, j_4057: i64, c_4058: [f64; 3], a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_4058[0] - (l_g_fb_5.geti(j_4057) as f64)) * a_4059)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_4057 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_4058[1] - (l_g_fb_5.geti((j_4057 + 1)) as f64)) * a_4059)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_4057 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_4058[2] - (l_g_fb_5.geti((j_4057 + 2)) as f64)) * a_4059)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7777: i64 = 0;
        let mut y_2_7778: i64 = 0;
        let mut c_2_7779: Arr<f64> = <Arr<f64>>::u();
        x_2_7777 = x_367;;
        y_2_7778 = y_368;;
        if (((((x_2_7777 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7777 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7778 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7778 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7779 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7778 * 128) + x_2_7777) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7779.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7779.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7779.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7779.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7779.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7779.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_px_20_1(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7777: i64 = 0;
        let mut y_2_7778: i64 = 0;
        let mut c_2_7779: Arr<f64> = <Arr<f64>>::u();
        x_2_7777 = i64f(m::floor(x_367));;
        y_2_7778 = i64f(m::floor(y_368));;
        if (((((x_2_7777 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7777 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7778 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7778 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7779 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7778 * 128) + x_2_7777) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7779.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7779.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7779.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7779.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7779.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7779.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_stars_1138(&self, k_7367: &R<S8>, s_7368: &R<S5>, a_7369: f64) {
        let mut i_7370: i64 = 0;
        let mut x_7371: i64 = 0;
        let mut y_7372: i64 = 0;
        let mut d_7373: f64 = f64::NAN;
        let mut v_7374: f64 = f64::NAN;
        let mut u_7375: f64 = f64::NAN;
        let mut y_2_10239: i64 = 0;
        let mut y_3_10240: f64 = f64::NAN;
        let mut x_3_10242: i64 = 0;
        let mut x_4_10243: f64 = f64::NAN;
        let mut d_2_10244: f64 = f64::NAN;
        let mut v_2_10246: i64 = 0;
        let mut i_2_10248: i64 = 0;
        y_7372 = 0;;
        'l1: while (y_7372 < 34) {
            x_7371 = 20;;
            'l2: while (x_7371 < 84) {
                'c2: {
                    d_7373 = (((y_7372 as f64) - (33.0 - (((x_7371 - 34) as f64) * 0.86))) / 7.0);;
                    d_2_10244 = m::exp(((-d_7373) * d_7373));;
                    if (d_2_10244 < 0.14) {
                        break 'c2;
                    }
                    v_7374 = (d_2_10244 * (0.55 + (0.9 * (self.g_G_7141.r().nb_.r().get((((i32i((y_7372 * 2)) & i32i(63)) * 256) + (i32i((x_7371 * 2)) & i32i(255)))) - 0.3))));;
                    v_2_10246 = 3.min(i64f(m::floor((v_7374 * 5.0))));;
                    if (v_2_10246 > 0) {
                        self.f_bl3_618_0((((y_7372 * 128) + x_7371) * 3), [170.0, 176.0, 240.0], ((a_7369 * (v_2_10246 as f64)) * (if ((x_7371 < 62) && (y_7372 < 18)) { 0.08 } else { 0.14 })));
                    }
                }
                x_7371 = x_7371 + 1;
            }
            y_7372 = y_7372 + 1;
        }
        i_7370 = 0;;
        'l3: while (i_7370 < 70) {
            x_3_10242 = i64f(m::floor((self.f_hsh_615_0(((i_7370 as f64) * 3.1)) * 128.0)));;
            y_2_10239 = i64f(m::floor((self.f_hsh_615_0(((i_7370 as f64) * 7.7)) * 30.0)));;
            self.f_px_20_0(x_3_10242, y_2_10239, &(if ((i_7370 % 5) != 0) { Arr::of(vec![216.0, 228.0, 255.0]) } else { Arr::of(vec![255.0, 232.0, 208.0]) }), ((a_7369 * (0.4 + (0.6 * self.f_hsh_615_0(((i_7370 as f64) * 1.9))))) * (if ((x_3_10242 < 62) && (y_2_10239 < 18)) { 0.6 } else { 1.0 })));
            i_7370 = i_7370 + 1;
        }
        u_7375 = s_7368.d[32].get();;
        if (u_7375 < 1.1) {
            i_2_10248 = 0;;
            'l4: while (i_2_10248 < 9) {
                x_4_10243 = (58.0 + ((u_7375 - ((i_2_10248 as f64) * 0.022)) * 34.0));;
                y_3_10240 = (5.0 + ((u_7375 - ((i_2_10248 as f64) * 0.022)) * 15.0));;
                self.f_px_20_1(x_4_10243, y_3_10240, &Arr::of(vec![255.0, 255.0, 255.0]), (((a_7369 * (1.0 - ((i_2_10248 as f64) / 9.0))) * m::min(1.0, (u_7375 * 5.0))) * (1.0 - self.f_smooth01_150_2(u_7375, 0.8, 1.1))));
                i_2_10248 = i_2_10248 + 1;
            }
        }
    }

    fn f_bl3_618_1(&self, j_4057: i64, c_4058: &Arr<f64>, a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_4058.get(0) - (l_g_fb_5.geti(j_4057) as f64)) * a_4059)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_4057 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_4058.get(1) - (l_g_fb_5.geti((j_4057 + 1)) as f64)) * a_4059)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_4057 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_4058.get(2) - (l_g_fb_5.geti((j_4057 + 2)) as f64)) * a_4059)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_puff_659(&self, cx_4311: i64, cy_4312: i64, r_4313: i64, col_4314: &Arr<f64>, a_4315: f64) {
        let mut x_4316: i64 = 0;
        let mut y_4317: i64 = 0;
        let mut d_4318: f64 = f64::NAN;
        let mut x0_4319: i64 = 0;
        let mut x1_4320: i64 = 0;
        let mut y1_4321: i64 = 0;
        let mut q_4322: f64 = f64::NAN;
        let mut col_2_9201: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9201 = self.f_C_1(&col_4314);;
        x0_4319 = 0.max((cx_4311 - r_4313));
        x1_4320 = (128 - 1).min((cx_4311 + r_4313));
        y1_4321 = (64 - 1).min((cy_4312 + r_4313));
        q_4322 = ((1.0 / (r_4313 as f64)) / (r_4313 as f64));
        y_4317 = 0.max((cy_4312 - r_4313));;
        'l1: while (y_4317 <= y1_4321) {
            x_4316 = x0_4319;;
            'l2: while (x_4316 <= x1_4320) {
                d_4318 = (((((x_4316 - cx_4311) * (x_4316 - cx_4311)) + ((y_4317 - cy_4312) * (y_4317 - cy_4312))) as f64) * q_4322);;
                if (d_4318 < 1.0) {
                    self.f_bl3_618_1((((y_4317 * 128) + x_4316) * 3), &col_2_9201, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
                }
                x_4316 = x_4316 + 1;
            }
            y_4317 = y_4317 + 1;
        }
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_disc_27(&self, cx_413: i64, cy_414: i64, r_415: i64, c_416: &Arr<f64>, a_417: f64) {
        let mut rr_418: f64 = f64::NAN;
        let mut j_419: i64 = 0;
        let mut i_420: i64 = 0;
        rr_418 = (((r_415 * r_415) as f64) + ((r_415 as f64) * 0.6));
        j_419 = (-r_415);
        'l1: while (j_419 <= r_415) {
            i_420 = (-r_415);
            'l2: while (i_420 <= r_415) {
                if ((((i_420 * i_420) + (j_419 * j_419)) as f64) <= rr_418) {
                    self.f_px_20_0((cx_413 + i_420), (cy_414 + j_419), &c_416, a_417);
                }
                i_420 = i_420 + 1;
            }
            j_419 = j_419 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7768: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7769: Arr<f64> = <Arr<f64>>::u();
        a_2_7768 = self.f_C_1(&a_324);;
        b_2_7769 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7768.get(0) + ((b_2_7769.get(0) - a_2_7768.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7768.get(1) + ((b_2_7769.get(1) - a_2_7768.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7768.get(2) + ((b_2_7769.get(2) - a_2_7768.get(2)) * t_326)))) as f64)]);
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S11>, hw_3877: &Arr<f64>, sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_9012: f64 = f64::NAN;
        let mut u_4_9014: f64 = f64::NAN;
        let mut n_2_9016: i64 = 0;
        let mut n_3_9017: i64 = 0;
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
                n_2_9016 = 0;;
                'l3: while (n_2_9016 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_9016), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_9016) * hw_3877.get(0)) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_9016) * hw_3877.get(1))) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_9016) * hw_3877.get(2))));;
                    n_2_9016 = n_2_9016 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_9012 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_9012)) + (self.f_lum_601(&b_3886) * u_2_9012)));;
                    n_3_9017 = 0;;
                    'l4: while (n_3_9017 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_9017) * (1.0 - u_2_9012)) + (b_3886.get(n_3_9017) * u_2_9012)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_9017); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_9017))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_9017 = n_3_9017 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_9014 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_9014)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_9014)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877.get(2))) - c_3880.get(23)) * u_4_9014)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S11>, hw_3843: &Arr<f64>) {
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
        let mut q_2_8999: f64 = f64::NAN;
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
                    q_2_8999 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8999) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8999 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8999 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8999 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8999) * a_3862) + (H_3849.getf((q_2_8999 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8999 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8999 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8999) * a_3862) + (U_3850.getf((q_2_8999 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8999 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8999 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3889: &R<S11>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S11>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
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
                    n_3911 = m::min((r_3902[2] * m_3897.sy_.get()), ((self.f_gnd_603(&f_3891, (x_3900 + X_3895)) - y_3901) + 1.0));;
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
        let mut lean_2_9035: f64 = f64::NAN;
        let mut run_2_9036: i64 = 0;
        let mut x_3_9038: i64 = 0;
        let mut k_3_9040: i64 = 0;
        let mut k_4_9041: f64 = f64::NAN;
        let mut k_5_9042: i64 = 0;
        let mut k_6_9043: i64 = 0;
        let mut k_7_9044: i64 = 0;
        let mut y0_3_9046: f64 = f64::NAN;
        let mut g_3_9048: f64 = f64::NAN;
        let mut n_3_9050: f64 = f64::NAN;
        let mut y_3_9053: f64 = f64::NAN;
        let mut y_4_9054: i64 = 0;
        let mut v_3_9056: f64 = f64::NAN;
        let mut v_4_9057: f64 = f64::NAN;
        let mut xx_2_9058: f64 = f64::NAN;
        let mut d_2_9059: i64 = 0;
        let mut i_3_9061: i64 = 0;
        let mut bn_3_9063: i64 = 0;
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
                g_3926 = self.f_gnd_603(&f_3914, x_3923);;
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
        x_3_9038 = best_3939;;
        k_3_9040 = (x_3_9038 - X_3915);;
        y0_3_9046 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_9040) as f64));;
        g_3_9048 = self.f_gnd_603(&f_3914, x_3_9038);;
        f_3914.bx_.set((x_3_9038 as f64));;
        f_3914.by_.set(y0_3_9046);;
        n_3_9050 = (g_3_9048 - y0_3_9046);;
        lean_2_9035 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_9056 = 0.0;;
        run_2_9036 = 0;;
        xx_3941 = (x_3_9038 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_9053 = (y0_3_9046 - 3.0);;
        'l3: while (y_3_9053 < g_3_9048) {
            if ({ let o_ = run_2_9036; run_2_9036 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_9038 as f64))) > (3.0 + (n_3_9050 * 0.2))) { (if (xx_3941 > (x_3_9038 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_9041 = self.f_R_607(sd_3920, &r_3931);;
                v_3_9056 = (((d_3928 as f64) * (if (k_4_9041 < 0.3) { 0.2 } else { (if (k_4_9041 < 0.65) { 0.5 } else { (if (k_4_9041 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_9035);;
                run_2_9036 = (if ((v_3_9056 * v_3_9056) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_9056), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_9042 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_9053, (if (y_3_9053 < y0_3_9046) { (0.35 + (0.2 * ((y_3_9053 - y0_3_9046) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_9042 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_9042 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_9042) {
                    self.f_put_606(bn_3932, y_3_9053, (if (y_3_9053 < y0_3_9046) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_9042 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_9053, v_3_9056]);
            y_3_9053 = y_3_9053 + 1.0;
        }
        bn_3_9063 = (if (n_3_9050 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_9061 = 0;;
        'l5: while (i_3_9061 < bn_3_9063) {
            'c5: {
                k_6_9043 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_9061 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_9063 as f64))) * n_3_9050))));;
                if (k_6_9043 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_9043)[0];;
                by_3934 = S_3937.at(k_6_9043)[1];;
                d_2_9059 = (if ((i_3_9061 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_9059 = (-d_2_9059);;
                }
                len_3935 = m::min(((g_3_9048 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_9050)))) as f64));;
                v_4_9057 = ((d_2_9059 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_9058 = (bx_3933 + (d_2_9059 as f64));;
                y_4_9054 = 1;;
                'l6: while ((y_4_9054 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_9058)), (by_3934 + (y_4_9054 as f64)), (0.72 - ((0.5 * (y_4_9054 as f64)) / len_3935)), &f_3914);
                    k_7_9044 = i64f(m::round(xx_2_9058));;
                    xx_2_9058 = (xx_2_9058 + (v_4_9057 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_9058)) - k_7_9044)).abs() > 1) && ((y_4_9054 as f64) < len_3935)) {
                        self.f_put_606((k_7_9044 + d_2_9059), (by_3934 + (y_4_9054 as f64)), (0.66 - ((0.5 * (y_4_9054 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_9054 = y_4_9054 + 1;
                }
            }
            i_3_9061 = i_3_9061 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S11>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7752: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7752 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7752; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7752) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7752 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7752 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7752 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7752 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S11>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: &Arr<f64>, mask_3954: &Arr<f64>) {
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
        let mut q_2_9071: f64 = f64::NAN;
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
                    q_2_9071 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_9071)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_9071)), (hb_3965 + ((246.0 - hb_3965) * q_2_9071)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S11>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: &Arr<f64>, sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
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
        let mut e_2_9073: f64 = f64::NAN;
        let mut R_2_9074: f64 = f64::NAN;
        let mut x_3_9077: f64 = f64::NAN;
        let mut x_4_9078: f64 = f64::NAN;
        let mut v_3_9080: f64 = f64::NAN;
        let mut v_4_9081: f64 = f64::NAN;
        let mut v_5_9082: f64 = f64::NAN;
        let mut v_6_9083: f64 = f64::NAN;
        let mut v_7_9084: f64 = f64::NAN;
        let mut v_8_9085: f64 = f64::NAN;
        let mut y_3_9087: f64 = f64::NAN;
        let mut y_4_9088: f64 = f64::NAN;
        let mut E_2_9090: R<S24> = <R<S24>>::u();
        let mut q_2_9091: f64 = f64::NAN;
        let mut p_3_9093: f64 = f64::NAN;
        let mut j_3_9096: f64 = f64::NAN;
        let mut i_3_9100: f64 = f64::NAN;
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
            R_2_9074 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_9080 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_9074);;
                if (v_3_9080 > 0.0) {
                    v_3_9080 = (v_3_9080 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_9080) * v_3_9080)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_9087 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_9087 < h_3985) && ((y_3_9087 + Y_3987) < f_3974.y1_.get())) && ((y_3_9087 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_9087 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_9077 = xa_4000;;
            'l4: while (x_3_9077 < xb_4001) {
                'c4: {
                    e_2_9073 = 0.0;;
                    if ((x_3_9077 < 0.0) || (x_3_9077 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_9077 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_9077 < 0.0) { (((y_3_9087 * L_4006) - 1.0) - x_3_9077) } else { (((y_3_9087 * M_4007) + x_3_9077) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_9073 = E_4005.m_.r().getf((if (x_3_9077 < 0.0) { (-1.0 - x_3_9077) } else { (x_3_9077 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_9087 * w_3984) + x_3_9077);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_9077 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_9077));;
                            } else {
                                if (x_3_9077 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_9077 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_9087 + Y_3987) * bw_3976) + x_3_9077) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_9081 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_9073 != 0.0) {
                        v_4_9081 = (v_4_9081 + ((E_4005.v_.r().getf(q_3997) - v_4_9081) * e_2_9073));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_9077 + 50.0)) * m_3982.gy_.r().getf(y_3_9087));;
                        v_4_9081 = (v_4_9081 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_9081))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_9082 = ((((i64f(m::floor(((v_4_9081 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_9082 > 7.99) && (F_4002 == 0.0)) {
                            v_5_9082 = 7.99;;
                        }
                        k_3996 = (v_5_9082 - ((i32f(v_5_9082) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_9082) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_9081) | i32i(0));;
                        v_4_9081 = (v_4_9081 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_9081 } else { (if (v_4_9081 > 0.68) { ((v_4_9081 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_9083 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_9083 = (v_6_9083 + ((hz_4010.get(0) - v_6_9083) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_9083 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_9084 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_9084 = (v_7_9084 + ((hz_4010.get(1) - v_7_9084) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_9084 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_9085 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_9085 = (v_8_9085 + ((hz_4010.get(2) - v_8_9085) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_9085 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_9077 = x_3_9077 + 1.0;
            }
            y_3_9087 = y_3_9087 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_9088 = f_3974.y0_.get();;
            'l5: while (y_4_9088 < Y_3987) {
                x_4_9078 = f_3974.x0_.get();;
                'l6: while (x_4_9078 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_9093 = (x_4_9078 - (X_3986 as f64));;
                        if ((p_3_9093 < (-L_4006)) || (p_3_9093 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_9093 < 0.0) || (p_3_9093 >= w_3984)) {
                            E_2_9090 = m_3982.en_.r().get((if (p_3_9093 < 0.0) { 0 } else { 1 }));;
                            q_2_9091 = (if (p_3_9093 < 0.0) { (-1.0 - p_3_9093) } else { (p_3_9093 - w_3984) });;
                            if ((E_2_9090.k_.r().getf(q_2_9091) * m_3982.a_.r().get(E_2_9090.p_.r().getif(q_2_9091))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_9093) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_9096 = (((y_4_9088 * bw_3976) + x_4_9078) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_9096 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_9100 = (((Y_3987 * bw_3976) + x_4_9078) * 3.0);;
                        buf_3975.setif(j_3_9096, buf_3975.getif(i_3_9100));;
                        buf_3975.setif((j_3_9096 + 1.0), buf_3975.getif((i_3_9100 + 1.0)));;
                        buf_3975.setif((j_3_9096 + 2.0), buf_3975.getif((i_3_9100 + 2.0)));;
                    }
                    x_4_9078 = x_4_9078 + 1.0;
                }
                y_4_9088 = y_4_9088 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, &hw_3978, &mask_3981);
        }
    }

    fn f_heaven_1137(&self, k_7346: &R<S8>, s_7347: &R<S5>, F_7348: &R<S9>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7349: i64 = 0;
        let mut y_7350: i64 = 0;
        let mut i_7351: i64 = 0;
        let mut j_7352: i64 = 0;
        let mut f_7353: f64 = f64::NAN;
        let mut c_7354: [f64; 3] = <[f64; 3]>::u();
        let mut a_7355: f64 = f64::NAN;
        let mut z_7356: i64 = 0;
        let mut w_7357: Arr<f64> = <Arr<f64>>::u();
        let mut top_7358: i64 = 0;
        let mut c0_7359: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7360: Arr<f64> = <Arr<f64>>::u();
        let mut q_7361: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut X_7362: i64 = 0;
        let mut ob_7363: i64 = 0;
        let mut v_7364: f64 = f64::NAN;
        let mut open_7365: f64 = f64::NAN;
        let mut sa_7366: f64 = f64::NAN;
        let mut i_2_10207: i64 = 0;
        let mut i_3_10208: i64 = 0;
        let mut i_4_10209: i64 = 0;
        let mut y_2_10210: i64 = 0;
        let mut y_3_10211: i64 = 0;
        let mut y_4_10212: i64 = 0;
        let mut y_5_10213: i64 = 0;
        let mut y_6_10214: i64 = 0;
        let mut f_2_10215: f64 = f64::NAN;
        let mut f_4_10217: f64 = f64::NAN;
        let mut f_5_10218: f64 = f64::NAN;
        let mut f_6_10219: i64 = 0;
        let mut j_3_10221: i64 = 0;
        let mut j_4_10222: i64 = 0;
        let mut x_3_10225: i64 = 0;
        let mut x_4_10226: i64 = 0;
        let mut x_5_10227: f64 = f64::NAN;
        let mut x_6_10228: i64 = 0;
        let mut a_3_10230: f64 = f64::NAN;
        let mut a_4_10231: f64 = f64::NAN;
        let mut a_5_10232: f64 = f64::NAN;
        let mut a_6_10233: f64 = f64::NAN;
        let mut v_3_10235: f64 = f64::NAN;
        let mut X_3_10238: f64 = f64::NAN;
        i_7351 = 0;
        c_7354 = [0.0, 0.0, 0.0];
        w_7357 = s_7347.hw_.get();
        top_7358 = 36;
        c0_7359 = self.g_CUR_7156.get(6);
        c1_7360 = self.g_CUR_7156.get(7);
        ob_7363 = i64f(m::floor((s_7347.d[23].get() * 0.5)));
        y_7350 = 0;;
        'l1: while (y_7350 < top_7358) {
            f_7353 = (((i64f(m::floor((((y_7350 as f64) / (top_7358 as f64)) * 13.0))) as f64) / 12.0) * 2.0);;
            j_7352 = (if (f_7353 < 1.0) { 0 } else { 1 });;
            f_2_10215 = m::min(1.0, (f_7353 - (j_7352 as f64)));;
            z_7356 = 0;;
            'l2: while (z_7356 < 3) {
                c_7354[z_7356 as usize] = (self.g_CUR_7156.at(j_7352).get(z_7356) + ((self.g_CUR_7156.at((j_7352 + 1)).get(z_7356) - self.g_CUR_7156.at(j_7352).get(z_7356)) * f_2_10215));;
                z_7356 = z_7356 + 1;
            }
            x_7349 = 0;;
            'l3: while (x_7349 < 128) {
                l_g_fb_5.set(i_7351, c_7354[0]);;
                l_g_fb_5.set((i_7351 + 1), c_7354[1]);;
                l_g_fb_5.set((i_7351 + 2), c_7354[2]);;
                x_7349 = x_7349 + 1; i_7351 = (i_7351 + 3);;
            }
            y_7350 = y_7350 + 1;
        }
        open_7365 = self.f_clamp_2_0(((((1.0 - (self.g_P_7154.d[6].get() * 1.2)) - self.g_P_7154.d[7].get()) - self.g_P_7154.d[8].get()) - (self.g_P_7154.d[4].get() * 0.4)), 0, 1);
        sa_7366 = (w_7357.get(2) * open_7365);
        if (sa_7366 > 0.02) {
            self.f_stars_1138(&k_7346, &s_7347, sa_7366);
        }
        if (w_7357.get(1) > 0.02) {
            a_7355 = (((w_7357.get(1) * (0.25 + (0.75 * self.g_P_7154.d[9].get()))) * (1.0 - (self.g_P_7154.d[6].get() * 0.8))) * (1.0 - (self.g_P_7154.d[8].get() * 0.8)));;
            self.f_puff_659(7, 33, 44, &self.g_SK_7155.at(1).get(2), (0.8 * a_7355));
            self.f_puff_659(7, 31, 20, &Arr::of(vec![255.0, 240.0, 184.0]), (0.75 * a_7355));
            y_2_10210 = ((29 + i64f(m::round((9.0 * self.f_smooth01_150_3(w_7357.get(2), 0, 0.5))))) - i64f(m::round((9.0 * self.f_smooth01_150_3(w_7357.get(0), 0, 0.6)))));;
            if (((self.g_P_7154.d[9].get() > 0.4) && (self.g_P_7154.d[6].get() < 0.6)) && (self.g_P_7154.d[8].get() < 0.5)) {
                self.f_disc_27(6, y_2_10210, 4, &Arr::of(vec![255.0, 244.0, 192.0]), self.f_smooth01_150_2(a_7355, 0.1, 0.5));
            }
        }
        if ((w_7357.get(2) > 0.02) && (self.g_P_7154.d[9].get() > 0.05)) {
            a_3_10230 = (((self.f_smooth01_150_2(self.g_P_7154.d[9].get(), 0.25, 0.7) * w_7357.get(2)) * (1.0 - self.g_P_7154.d[6].get())) * (1.0 - self.g_P_7154.d[8].get()));;
            y_3_10211 = (8 + i64f(m::round((22.0 * (1.0 - self.f_smooth01_150_3(w_7357.get(2), 0, 0.85))))));;
            self.f_puff_659(83, y_3_10211, 12, &self.g_SK_7155.at(2).get(4), (0.42 * a_3_10230));
            i_2_10207 = (-4);;
            'l4: while (i_2_10207 < 5) {
                x_3_10225 = (-4);;
                'l5: while (x_3_10225 < 5) {
                    if ((((x_3_10225 * x_3_10225) + (i_2_10207 * i_2_10207)) < 18) && (((((x_3_10225 + 2) * (x_3_10225 + 2)) as f64) + (((i_2_10207 as f64) + 1.4) * ((i_2_10207 as f64) + 1.4))) > 12.0)) {
                        self.f_px_20_0((83 + x_3_10225), (y_3_10211 + i_2_10207), &Arr::of(vec![255.0, 248.0, 220.0]), a_3_10230);
                    }
                    x_3_10225 = x_3_10225 + 1;
                }
                i_2_10207 = i_2_10207 + 1;
            }
            i_3_10208 = 0;;
        }
        if ((self.g_P_7154.d[6].get() > 0.02) && !false) {
            y_4_10212 = 0;; i_4_10209 = 0;;
            'l6: while (y_4_10212 < 30) {
                x_4_10226 = 0;;
                'l7: while (x_4_10226 < 128) {
                    v_7364 = self.g_G_7141.r().st_.r().get((((y_4_10212 + 8) * 256) + (i32i((x_4_10226 - ob_7363)) & i32i(255))));;
                    a_4_10231 = self.f_clamp_2_0((((v_7364 - 0.8) + (self.g_P_7154.d[6].get() * 0.52)) * 5.0), 0, 1);;
                    if (a_4_10231 > 0.0) {
                        f_4_10217 = self.f_clamp_2_0((((self.g_G_7141.r().st_.r().get((((y_4_10212 + 9) * 256) + (i32i((x_4_10226 - ob_7363)) & i32i(255)))) - 0.36) * 3.0) + ((y_4_10212 as f64) * 0.012)), 0, 1);;
                        f_5_10218 = ((i64f(m::floor((f_4_10217 * 4.0))) as f64) / 4.0);;
                        a_4_10231 = (a_4_10231 * (0.8 * (1.0 - self.f_smooth01_150_1(y_4_10212, 20, 30))));;
                        { let t0 = i_4_10209; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c0_7359.get(0) + ((c1_7360.get(0) - c0_7359.get(0)) * f_5_10218)) - (l_g_fb_5.geti(i_4_10209) as f64)) * a_4_10231)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (i_4_10209 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c0_7359.get(1) + ((c1_7360.get(1) - c0_7359.get(1)) * f_5_10218)) - (l_g_fb_5.geti((i_4_10209 + 1)) as f64)) * a_4_10231)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (i_4_10209 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c0_7359.get(2) + ((c1_7360.get(2) - c0_7359.get(2)) * f_5_10218)) - (l_g_fb_5.geti((i_4_10209 + 2)) as f64)) * a_4_10231)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_4_10226 = x_4_10226 + 1; i_4_10209 = (i_4_10209 + 3);;
                }
                y_4_10212 = y_4_10212 + 1;
            }
        }
        if false {
            return;
        }
        a_5_10232 = self.f_wt_1129(&s_7347, Sym(136));;
        if (a_5_10232 > 0.01) {
            j_3_10221 = 0;;
            'l8: while (j_3_10221 < 3) {
                q_7361 = self.g_FCL_7171.get(j_3_10221);;
                X_7362 = i64f(m::round(((self.f_m1_619_0(((s_7347.d[23].get() * 0.8) + vg(&([66.0, 128.0, 4.0]), j_3_10221)), 190) - 45.0) - ((1.0 - self.f_smooth01_150_4(a_5_10232, 0, 1)) * 190.0))));;
                y_5_10213 = 0;;
                'l9: while (y_5_10213 < q_7361.len()) {
                    x_5_10227 = q_7361.at(y_5_10213)[0];;
                    'l10: while (x_5_10227 <= q_7361.at(y_5_10213)[1]) {
                        self.f_px_20_1((x_5_10227 + (X_7362 as f64)), ((y_5_10213 as f64) + vg(&([5.0, 13.0, 2.0]), j_3_10221)), &(if (q_7361.at(y_5_10213)[2] < 0.0) { self.f_mix_4(&c0_7359, &self.g_CUR_7156.get(1), 0.35) } else { (if (x_5_10227 <= q_7361.at(y_5_10213)[2]) { c1_7360.clone() } else { (if ((x_5_10227 <= (q_7361.at(y_5_10213)[2] + 6.0)) && (y_5_10213 < (q_7361.len() - 2))) { self.f_mix_4(&c0_7359, &c1_7360, 0.6) } else { c0_7359.clone() }) }) }), f64::NAN);
                        x_5_10227 = x_5_10227 + 1.0;
                    }
                    y_5_10213 = y_5_10213 + 1;
                }
                j_3_10221 = j_3_10221 + 1;
            }
        }
        a_6_10233 = self.f_wt_1129(&s_7347, Sym(135));;
        if (a_6_10233 > 0.01) {
            j_4_10222 = 0;;
            'l11: while (j_4_10222 < 4) {
                X_3_10238 = (self.f_m1_619_0(((s_7347.d[23].get() * (0.9 + ((j_4_10222 as f64) * 0.13))) + ((j_4_10222 * 53) as f64)), 210) - 60.0);;
                f_6_10219 = (36 - (j_4_10222 * 4));;
                x_6_10228 = 0;;
                'l12: while (x_6_10228 < f_6_10219) {
                    v_3_10235 = ((m::sin((((x_6_10228 as f64) / (f_6_10219 as f64)) * 3.141592653589793)) * (1.3 + ((i32i(j_4_10222) & i32i(1)) as f64))) * self.f_smooth01_150_4(a_6_10233, 0, 1));;
                    y_6_10214 = 0;;
                    'l13: while ((y_6_10214 as f64) < v_3_10235) {
                        self.f_px_20_1((X_3_10238 + (x_6_10228 as f64)), (((4.0 + ((j_4_10222 as f64) * 4.6)) - ((x_6_10228 as f64) * 0.06)) + (y_6_10214 as f64)), &(if (y_6_10214 < 1) { c1_7360.clone() } else { self.f_mix_4(&c0_7359, &c1_7360, 0.5) }), 0.7);
                        y_6_10214 = y_6_10214 + 1;
                    }
                    x_6_10228 = x_6_10228 + 1;
                }
                j_4_10222 = j_4_10222 + 1;
            }
        }
        if tr(s_7347.sf_.r().on_.get()) {
            self.f_draw_610(&s_7347.sf_.get(), &self.g_fb_5, 128.0, 64.0, &self.g_HW_7157.get(), &Arr::<Arr<f64>>::of(vec![self.g_CUR_7156.get(0), self.g_CUR_7156.get(1), self.g_CUR_7156.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
    }

    fn f_clamp_2_3(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_put_1133(&self, i_7322: i64, m_7323: i64, d_7324: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut h_7325: f64 = f64::NAN;
        let mut n_7326: i64 = 0;
        let mut q_7327: Ta<f32> = <Ta<f32>>::u();
        let mut w_7328: f64 = f64::NAN;
        let mut r_7329: f64 = f64::NAN;
        let mut g_7330: f64 = f64::NAN;
        let mut b_7331: f64 = f64::NAN;
        let mut j_7332: i64 = 0;
        let mut k_7333: i64 = 0;
        r_7329 = 1e-7;
        g_7330 = 1e-7;
        b_7331 = 1e-7;
        j_7332 = (i_7322 * 3);
        n_7326 = 0;;
        'l1: while (n_7326 < self.g_HS_7160.r().len()) {
            h_7325 = self.g_HS_7160.r().get(n_7326);;
            w_7328 = self.g_HW_7157.r().getf(h_7325);;
            k_7333 = (((m_7323 * 6) + self.f_clamp_2_3((self.g_G_7141.r().S_.r().atf(h_7325).geti(i_7322) + d_7324), 0, 5)) * 3);;
            q_7327 = self.g_PAL_7158.getf(h_7325);;
            r_7329 = (r_7329 + (q_7327.get(k_7333) * w_7328));;
            g_7330 = (g_7330 + (q_7327.get((k_7333 + 1)) * w_7328));;
            b_7331 = (b_7331 + (q_7327.get((k_7333 + 2)) * w_7328));;
            n_7326 = n_7326 + 1;
        }
        l_g_fb_5.set(j_7332, r_7329);;
        l_g_fb_5.set((j_7332 + 1), g_7330);;
        l_g_fb_5.set((j_7332 + 2), b_7331);;
    }

    fn f_pm_1134_0(&self, i_7334: i64, m_7335: i64, s_7336: i64) {
        let l_g_MIX_7159 = self.g_MIX_7159.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_7337: i64 = 0;
        let mut j_7338: i64 = 0;
        k_7337 = (((m_7335 * 6) + s_7336) * 3);
        j_7338 = (i_7334 * 3);
        l_g_fb_5.set(j_7338, l_g_MIX_7159.get(k_7337));;
        l_g_fb_5.set((j_7338 + 1), l_g_MIX_7159.get((k_7337 + 1)));;
        l_g_fb_5.set((j_7338 + 2), l_g_MIX_7159.get((k_7337 + 2)));;
    }

    fn f_land_1139(&self, s_7376: &R<S5>) {
        let mut i_7377: i64 = 0;
        let mut m_7378: i64 = 0;
        let mut sn_7379: f64 = f64::NAN;
        let mut sl_7380: f64 = f64::NAN;
        let mut ha_7381: f64 = f64::NAN;
        let mut gr_7382: f64 = f64::NAN;
        let mut set_7383: bool = false;
        sn_7379 = (self.g_P_7154.d[26].get() * (0.93 + (0.07 * m::sin((s_7376.d[22].get() * 0.03)))));
        sl_7380 = self.g_P_7154.d[28].get();
        ha_7381 = self.g_P_7154.d[27].get();
        gr_7382 = (self.g_P_7154.d[24].get() * 1.02);
        set_7383 = ((((sn_7379 + sl_7380) + ha_7381) + gr_7382) > 0.02);
        i_7377 = (6 * 128);;
        'l1: while (i_7377 < 8192) {
            'c1: {
                m_7378 = self.g_G_7141.r().m_.r().geti(i_7377);;
                if (!(m_7378 != 0) || ((self.g_G_7141.r().wt_.r().get(i_7377) <= self.g_P_7154.d[29].get()) && (self.g_P_7154.d[29].get() <= 0.0))) {
                    break 'c1;
                }
                if (self.g_G_7141.r().wt_.r().get(i_7377) < 0.0) {
                    self.f_put_1133(i_7377, 4, (if (((self.g_G_7141.r().wt_.r().get(i_7377) - self.g_P_7154.d[29].get()) * 6.0) > 0.7) { (-1) } else { (-2) }));
                    break 'c1;
                }
                if set_7383 {
                    if (self.g_G_7141.r().sn_.r().get(i_7377) < sn_7379) {
                        self.f_put_1133(i_7377, 9, (if (m_7378 == 5) { 0 } else { 1 }));
                        break 'c1;
                    }
                    if (self.g_G_7141.r().ha_.r().get(i_7377) < ha_7381) {
                        self.f_put_1133(i_7377, 11, 1);
                        break 'c1;
                    }
                    if (self.g_G_7141.r().sl_.r().get(i_7377) < sl_7380) {
                        self.f_put_1133(i_7377, 10, 0);
                        break 'c1;
                    }
                    if (self.g_G_7141.r().gr_.r().get(i_7377) < gr_7382) {
                        self.f_pm_1134_0(i_7377, self.g_G_7141.r().gm_.r().geti(i_7377), self.g_G_7141.r().gs_.r().geti(i_7377));
                        break 'c1;
                    }
                }
                self.f_put_1133(i_7377, m_7378, 0);
            }
            i_7377 = i_7377 + 1;
        }
    }

    fn f_hue_1136(&self, m_7343: i64, s_7344: i64) -> Arr<f64> {
        let l_g_MIX_7159 = self.g_MIX_7159.sl();
        let mut k_7345: i64 = 0;
        k_7345 = (((m_7343 * 6) + s_7344) * 3);
        return Arr::<f64>::of(vec![l_g_MIX_7159.get(k_7345), l_g_MIX_7159.get((k_7345 + 1)), l_g_MIX_7159.get((k_7345 + 2))]);
    }

    fn f_slab_1155(&self, s_7567: &R<S5>) {
        let mut u_7568: f64 = f64::NAN;
        let mut x_7569: i64 = 0;
        let mut y_7570: i64 = 0;
        let mut f_7571: f64 = f64::NAN;
        let mut a_7572: f64 = f64::NAN;
        let mut b_7573: f64 = f64::NAN;
        let mut w_7574: f64 = f64::NAN;
        let mut e_7575: f64 = f64::NAN;
        let mut i_7576: i64 = 0;
        let mut v_7577: f64 = f64::NAN;
        let mut f_2_10355: f64 = f64::NAN;
        let mut y_2_10356: f64 = f64::NAN;
        let mut x_3_10361: f64 = f64::NAN;
        let mut i_3_10363: i64 = 0;
        let mut v_3_10365: f64 = f64::NAN;
        u_7568 = s_7567.d[33].get();
        if (u_7568 > 60.0) {
            return;
        }
        e_7575 = (1.0 - self.f_smooth01_150_4(u_7568, 36, 58));;
        f_7571 = self.f_clamp_2_0((u_7568 / 4.5), 0, 1);;
        f_2_10355 = ((f_7571 * f_7571) * (3.0 - (2.0 * f_7571)));;
        y_7570 = 24;;
        'l1: while (y_7570 < 43) {
            a_7572 = self.f_crestX_1114(y_7570);;
            b_7573 = (((y_7570 - 24) as f64) / 19.0);;
            w_7574 = (4.0 + (7.0 * b_7573));;
            x_7569 = i64f(m::ceil((a_7572 + 1.0)));;
            'l2: while ((x_7569 as f64) < (((a_7572 + 4.0) + w_7574) + (6.0 * b_7573))) {
                'c2: {
                    i_7576 = ((y_7570 * 128) + x_7569);;
                    if (self.g_G_7141.r().m_.r().geti(i_7576) != 3) {
                        break 'c2;
                    }
                    v_7577 = ((((x_7569 as f64) - a_7572) - 1.5) - (5.0 * b_7573));;
                    if (m::abs((v_7577 - (w_7574 * 0.45))) > ((w_7574 * 0.55) + (m::sin(((y_7570 as f64) * 1.3)) * 0.8))) {
                        break 'c2;
                    }
                    if (b_7573 < (f_2_10355 * 1.05)) {
                        if ((b_7573 > (f_2_10355 - 0.3)) && (u_7568 < 5.2)) {
                            self.f_put_1133(i_7576, 3, (if (self.g_G_7141.r().nb_.r().get((((i32i(((y_7570 * 3) - i64f(m::floor((u_7568 * 22.0))))) & i32i(63)) * 256) + (x_7569 * 3))) > 0.5) { 2 } else { 1 }));
                        } else {
                            if ((b_7573 < 0.16) && (self.f_hsh_615_1(x_7569) < (e_7575 * 1.2))) {
                                self.f_put_1133(i_7576, 3, (-1));
                            } else {
                                if ((v_7577 < 1.0) && (e_7575 > 0.2)) {
                                    self.f_put_1133(i_7576, 3, (-1));
                                } else {
                                    if (((v_7577 > (w_7574 * 0.9)) && (e_7575 > 0.1)) || (((b_7573 > 0.84) && (f_2_10355 > 0.9)) && (e_7575 > self.f_hsh_615_1((x_7569 * 3))))) {
                                        self.f_put_1133(i_7576, 3, 1);
                                    } else {
                                        if (e_7575 > 0.5) {
                                            self.f_put_1133(i_7576, 3, 1);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                x_7569 = x_7569 + 1;
            }
            y_7570 = y_7570 + 1;
        }
        if ((u_7568 > 2.0) && (u_7568 < 7.0)) {
            i_3_10363 = 0;;
            'l3: while (i_3_10363 < 26) {
                v_3_10365 = ((u_7568 - 2.0) / 5.0);;
                x_3_10361 = ((44.0 + (15.0 * self.f_hsh_615_0(((i_3_10363 as f64) * 3.1)))) + (v_3_10365 * 6.0));;
                y_2_10356 = ((41.0 - ((6.0 * v_3_10365) * self.f_hsh_615_0(((i_3_10363 as f64) * 5.7)))) - (2.0 * self.f_hsh_615_0(((i_3_10363 as f64) * 1.7))));;
                self.f_px_20_1(x_3_10361, y_2_10356, &self.f_hue_1136(3, 4), (0.6 * (1.0 - v_3_10365)));
                self.f_px_20_1((x_3_10361 + 1.0), y_2_10356, &self.f_hue_1136(3, 5), (0.4 * (1.0 - v_3_10365)));
                i_3_10363 = i_3_10363 + 1;
            }
        }
    }

    fn f_smoke_1153(&self, k_7542: &R<S8>, s_7543: &R<S5>) {
        let mut x_7544: i64 = 0;
        let mut y_7545: i64 = 0;
        let mut a_7546: f64 = f64::NAN;
        let mut h_7547: f64 = f64::NAN;
        let mut n_7548: f64 = f64::NAN;
        let mut d_7549: f64 = f64::NAN;
        let mut e_7550: f64 = f64::NAN;
        let mut t_7551: i64 = 0;
        let mut c_7552: Arr<f64> = <Arr<f64>>::u();
        let mut q_7553: i64 = 0;
        let mut u_7554: i64 = 0;
        let mut j_7555: i64 = 0;
        let mut R_7556: f64 = f64::NAN;
        e_7550 = self.g_P_7154.d[3].get();
        t_7551 = i64f(m::floor((s_7543.d[24].get() * 1.4)));
        c_7552 = self.f_mix_4(&self.f_hue_1136(3, 5), &self.g_CUR_7156.get(2), (self.g_HW_7157.r().get(0) * 0.25));
        if (e_7550 < 0.03) {
            return;
        }
        q_7553 = 0;;
        'l1: while (q_7553 < 2) {
            x_7544 = (if (q_7553 != 0) { 60 } else { 4 });;
            'l2: while (x_7544 < (if (q_7553 != 0) { 98 } else { 76 })) {
                'c2: {
                    u_7554 = (if (q_7553 != 0) { (x_7544 - 80) } else { (x_7544 - 27) });;
                    R_7556 = (if (u_7554 < 0) { (1.0 + ((u_7554 as f64) / ((if (q_7553 != 0) { 20 } else { 24 }) as f64))) } else { (1.0 - ((u_7554 as f64) / ((if (q_7553 != 0) { 18 } else { 50 }) as f64))) });;
                    if (R_7556 <= 0.0) {
                        break 'c2;
                    }
                    d_7549 = (if (q_7553 != 0) { self.f_midTop_1112_0(x_7544) } else { self.f_duneTop_1113_0(x_7544) });;
                    if (u_7554 > 0) {
                        d_7549 = ((d_7549 * (1.0 - (0.5 * e_7550))) + (((if (q_7553 != 0) { 28.5 } else { 20.0 }) * 0.5) * e_7550));;
                    }
                    h_7547 = (((2.5 + (8.0 * e_7550)) * (0.55 + (0.6 * self.g_G_7141.r().ds_.r().get(((i32i((x_7544 - t_7551)) & i32i(255)) + (256 * 20)))))) * (if (q_7553 != 0) { 0.6 } else { 1.0 }));;
                    y_7545 = 0;;
                    'l3: while ((y_7545 as f64) < h_7547) {
                        j_7555 = i64f(m::floor((d_7549 - (y_7545 as f64))));;
                        if (j_7555 < 0) {
                            break 'l3;
                        }
                        n_7548 = self.g_G_7141.r().ds_.r().get((((i32i((j_7555 * 3)) & i32i(63)) * 256) + (i32i((((x_7544 * 2) - (t_7551 * 2)) + (y_7545 * 2))) & i32i(255))));;
                        a_7546 = (((((n_7548 - 0.34) * 2.6) * (1.0 - ((y_7545 as f64) / h_7547))) * m::min(1.0, (R_7556 * 1.6))) * (0.45 + (0.75 * e_7550)));;
                        if (a_7546 > 0.08) {
                            self.f_bl3_618_1((((j_7555 * 128) + x_7544) * 3), &c_7552, ((4.min(i64f(m::ceil((a_7546 * 5.0)))) as f64) * 0.2));
                        }
                        y_7545 = y_7545 + 1;
                    }
                }
                x_7544 = x_7544 + 1;
            }
            q_7553 = q_7553 + 1;
        }
    }

    fn f_devil_1156(&self, k_7578: &R<S8>, s_7579: &R<S5>) {
        let mut u_7580: f64 = f64::NAN;
        let mut x_7581: f64 = f64::NAN;
        let mut y_7582: i64 = 0;
        let mut h_7583: f64 = f64::NAN;
        let mut f_7584: f64 = f64::NAN;
        let mut w_7585: f64 = f64::NAN;
        let mut c0_7586: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7587: Arr<f64> = <Arr<f64>>::u();
        let mut X_7588: f64 = f64::NAN;
        let mut j_7589: f64 = f64::NAN;
        let mut a_7590: f64 = f64::NAN;
        let mut v_7591: f64 = f64::NAN;
        u_7580 = s_7579.d[34].get();
        if (u_7580 > 17.0) {
            return;
        }
        a_7590 = (self.f_smooth01_150_3(u_7580, 0, 2.5) * (1.0 - self.f_smooth01_150_4(u_7580, 14, 17)));;
        c0_7586 = self.f_hue_1136(4, 5);;
        c1_7587 = self.f_mix_4(&self.f_hue_1136(4, 5), &self.f_hue_1136(3, 2), 0.6);;
        X_7588 = ((2.0 + (u_7580 * 1.9)) + (2.0 * m::sin((u_7580 * 0.9))));;
        h_7583 = (22.0 * a_7590);;
        y_7582 = 0;;
        'l1: while ((y_7582 as f64) < h_7583) {
            f_7584 = ((y_7582 as f64) / 22.0);;
            w_7585 = (if (y_7582 < 3) { ((5.5 - ((y_7582 as f64) * 1.5)) * a_7590) } else { (1.3 + (4.4 * m::pow(f_7584, 1.25))) });;
            v_7591 = ((X_7588 + ((4.0 * f_7584) * f_7584)) + ((1.3 * m::sin((((y_7582 as f64) * 0.33) - (u_7580 * 2.1)))) * f_7584));;
            j_7589 = (-w_7585);;
            'l2: while (j_7589 <= w_7585) {
                'c2: {
                    x_7581 = self.g_G_7141.r().nb_.r().get((((i32i(((y_7582 * 5) - i64f(m::floor((u_7580 * 26.0))))) & i32i(63)) * 256) + (i32i(i64f(m::floor(((j_7589 * 6.0) + (u_7580 * 40.0))))) & i32i(255))));;
                    if (x_7581 < ((0.3 + ((0.17 * f_7584) * f_7584)) + (if (y_7582 < 3) { 0.12 } else { 0.0 }))) {
                        break 'c2;
                    }
                    if ((v_7591 + j_7589) > 91.0) {
                        break 'c2;
                    }
                    self.f_px_20_1((v_7591 + j_7589), (47.5 - (y_7582 as f64)), &(if (j_7589 < ((-w_7585) * 0.1)) { c0_7586.clone() } else { c1_7587.clone() }), ((0.8 - (0.42 * f_7584)) * a_7590));
                }
                j_7589 = j_7589 + 1.0;
            }
            y_7582 = y_7582 + 1;
        }
    }

    fn f_bl3_618_2(&self, j_4057: f64, c_4058: [f64; 3], a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_4058[0] - (l_g_fb_5.getif(j_4057) as f64)) * a_4059)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (j_4057 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_4058[1] - (l_g_fb_5.getif((j_4057 + 1.0)) as f64)) * a_4059)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (j_4057 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_4058[2] - (l_g_fb_5.getif((j_4057 + 2.0)) as f64)) * a_4059)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_nets_1140(&self, k_7384: &R<S8>, s_7385: &R<S5>) {
        let mut n_7386: i64 = 0;
        let mut i_7387: f64 = f64::NAN;
        let mut x_7388: i64 = 0;
        let mut y_7389: i64 = 0;
        let mut a_7390: f64 = f64::NAN;
        let mut b_7391: f64 = f64::NAN;
        let mut t_7392: f64 = f64::NAN;
        let mut e_7393: f64 = f64::NAN;
        let mut d_7394: f64 = f64::NAN;
        let mut c_7395: [f64; 3] = <[f64; 3]>::u();
        let mut t1_7396: i64 = 0;
        let mut t2_7397: i64 = 0;
        t_7392 = (s_7385.d[22].get() * 0.55);
        e_7393 = ((((0.25 + (0.75 * self.g_P_7154.d[9].get())) * (1.0 - (0.7 * self.g_P_7154.d[7].get()))) * (1.0 - (0.6 * m::max(0.0, self.g_P_7154.d[29].get())))) * (1.0 - (0.5 * self.g_P_7154.d[6].get())));
        if (e_7393 < 0.05) {
            return;
        }
        c_7395 = (if (self.g_HW_7157.r().get(1) > 0.5) { [255.0, 190.0, 110.0] } else { (if (self.g_HW_7157.r().get(2) > 0.5) { [150.0, 210.0, 255.0] } else { [255.0, 246.0, 190.0] }) });
        t1_7396 = i64f(m::floor(t_7392));
        t2_7397 = i64f(m::floor((t_7392 * 0.7)));
        n_7386 = 0;;
        'l1: while (n_7386 < self.g_G_7141.r().hol_.r().len()) {
            i_7387 = self.g_G_7141.r().hol_.r().get(n_7386);;
            x_7388 = (i32f(i_7387) & i32i(127));;
            y_7389 = (i32f(i_7387) >> (7 & 31));;
            a_7390 = self.g_G_7141.r().nb_.r().get((((i32i(((y_7389 * 2) + (i32i(t2_7397) >> (1 & 31)))) & i32i(63)) * 256) + (i32i(((x_7388 * 2) + t1_7396)) & i32i(255))));;
            b_7391 = self.g_G_7141.r().ds_.r().get((((i32i(((y_7389 * 2) + 17)) & i32i(63)) * 256) + (i32i((((x_7388 * 2) - t1_7396) + 60)) & i32i(255))));;
            d_7394 = m::abs((a_7390 - b_7391));;
            if (d_7394 < 0.06) {
                self.f_bl3_618_2((i_7387 * 3.0), c_7395, (e_7393 * (if (d_7394 < 0.03) { 0.55 } else { 0.25 })));
            }
            n_7386 = n_7386 + 1;
        }
    }

    fn f_holT_1117_1(&self, x_7228: f64) -> f64 {
        let mut u_7229: f64 = f64::NAN;
        u_7229 = ((x_7228 - 109.0) / 18.0);
        return (if (m::abs(u_7229) >= 1.0) { 99.0 } else { ((46.5 - (20.5 * m::pow((1.0 - m::pow(m::abs(u_7229), 2.3)), 0.62))) + (0.8 * m::sin((x_7228 * 0.9)))) });
    }

    fn f_gust_1128(&self, s_7280: &R<S5>, x_7281: f64) -> f64 {
        let mut p_7282: f64 = f64::NAN;
        p_7282 = self.f_m1_619_0((s_7280.d[19].get() - (x_7281 / 260.0)), 1);
        return (self.f_smooth01_150_3(p_7282, 0, 0.25) * (1.0 - self.f_smooth01_150_2(p_7282, 0.45, 0.9)));
    }

    fn f_pm_1134_1(&self, i_7334: f64, m_7335: i64, s_7336: i64) {
        let l_g_MIX_7159 = self.g_MIX_7159.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_7337: i64 = 0;
        let mut j_7338: f64 = f64::NAN;
        k_7337 = (((m_7335 * 6) + s_7336) * 3);
        j_7338 = (i_7334 * 3.0);
        l_g_fb_5.setf(j_7338, l_g_MIX_7159.get(k_7337));;
        l_g_fb_5.setf((j_7338 + 1.0), l_g_MIX_7159.get((k_7337 + 1)));;
        l_g_fb_5.setf((j_7338 + 2.0), l_g_MIX_7159.get((k_7337 + 2)));;
    }

    fn f_px_20_2(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7777: i64 = 0;
        let mut y_2_7778: i64 = 0;
        let mut c_2_7779: Arr<f64> = <Arr<f64>>::u();
        x_2_7777 = i64f(m::floor(x_367));;
        y_2_7778 = y_368;;
        if (((((x_2_7777 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7777 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7778 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7778 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7779 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7778 * 128) + x_2_7777) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7779.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7779.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7779.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7779.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7779.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7779.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_fall_1141(&self, s_7398: &R<S5>, x0_7399: f64, y0_7400: f64, y1_7401: i64, w_7402: f64, id_7403: i64, yb_7404: f64, mud_7405: i64) {
        let mut x_7406: i64 = 0;
        let mut y_7407: f64 = f64::NAN;
        let mut f_7408: f64 = f64::NAN;
        let mut dx_7409: f64 = f64::NAN;
        let mut c_7410: f64 = f64::NAN;
        let mut v_7411: f64 = f64::NAN;
        let mut b_7412: f64 = f64::NAN;
        let mut i_7413: f64 = f64::NAN;
        let mut q_7414: f64 = f64::NAN;
        let mut x_3_10260: i64 = 0;
        let mut v_2_10261: f64 = f64::NAN;
        let mut v_4_10263: f64 = f64::NAN;
        b_7412 = ((self.g_P_7154.d[2].get() * (0.55 + (0.45 * self.f_gust_1128(&s_7398, x0_7399)))) + (0.03 * m::sin(s_7398.d[5].get())));
        if (w_7402 < 0.25) {
            return;
        }
        y_7407 = y0_7400;;
        'l1: while (y_7407 < (y1_7401 as f64)) {
            f_7408 = (m::max(0.0, (y_7407 - yb_7404)) / (47.0 - yb_7404));;
            dx_7409 = (((b_7412 * 9.0) * m::pow(f_7408, 1.5)) + (0.35 * m::sin(((y_7407 * 0.4) + (id_7403 as f64)))));;
            q_7414 = (w_7402 * (0.8 + (0.45 * f_7408)));;
            x_7406 = i64f(m::floor(((x0_7399 + dx_7409) - q_7414)));;
            'l2: while ((x_7406 as f64) < ((x0_7399 + dx_7409) + q_7414)) {
                'c2: {
                    v_7411 = self.g_G_7141.r().tx_.r().get((((i32i(i64f(m::floor((((7.5 * m::sqrt((((y_7407 - y0_7400) + 1.0) * 6.0))) - s_7398.d[20].get()) + ((id_7403 * 23) as f64))))) & i32i(127)) * 64) + (i32i((x_7406 + (id_7403 * 11))) & i32i(63))));;
                    c_7410 = (m::abs(((((x_7406 as f64) + 0.5) - x0_7399) - dx_7409)) / q_7414);;
                    if (v_7411 < (0.2 + ((0.3 * c_7410) * f_7408))) {
                        break 'c2;
                    }
                    i_7413 = ((y_7407 * 128.0) + (self.f_clamp_2_3(x_7406, 0, 127) as f64));;
                    v_2_10261 = ((2.2 + (v_7411 * 3.2)) - (c_7410 * 0.7));;
                    self.f_pm_1134_1(i_7413, (if ((mud_7405 as f64) > 0.5) { 17 } else { 16 }), self.f_clamp_2_3((i32f(v_2_10261) | i32i(0)), 1, 5));
                }
                x_7406 = x_7406 + 1;
            }
            y_7407 = y_7407 + 1.0;
        }
        if (y1_7401 > 45) {
            x_3_10260 = ((-3) - i64f(m::round((w_7402 * 1.6))));;
            'l3: while ((x_3_10260 as f64) <= (3.0 + (w_7402 * 1.6))) {
                v_4_10263 = self.g_G_7141.r().tx_.r().get((((i32i((i64f(m::floor((s_7398.d[20].get() * 0.5))) + (id_7403 * 9))) & i32i(127)) * 64) + (i32i((x_3_10260 + 20)) & i32i(63))));;
                if (v_4_10263 > (0.35 + (((x_3_10260.abs() as f64) * 0.07) / (0.6 + (w_7402 * 0.3))))) {
                    self.f_px_20_2(((x0_7399 + (b_7412 * 9.0)) + (x_3_10260 as f64)), ((y1_7401 - 1) - (if (v_4_10263 > 0.75) { 1 } else { 0 })), &self.f_hue_1136(16, 5), f64::NAN);
                    if (v_4_10263 > 0.6) {
                        self.f_px_20_2(((x0_7399 + (b_7412 * 9.0)) + (x_3_10260 as f64)), y1_7401, &self.f_hue_1136(16, 4), f64::NAN);
                    }
                }
                x_3_10260 = x_3_10260 + 1;
            }
        }
    }

    fn f_pq_1135_0(&self, x_7339: i64, y_7340: i64, m_7341: i64, s_7342: i64) {
        let mut x_2_10205: i64 = 0;
        let mut y_2_10206: i64 = 0;
        x_2_10205 = x_7339;;
        y_2_10206 = y_7340;;
        if ((((x_2_10205 < 0) || (y_2_10206 < 0)) || (x_2_10205 > 127)) || (y_2_10206 > 63)) {
            return;
        }
        self.f_pm_1134_0(((y_2_10206 * 128) + x_2_10205), m_7341, s_7342);
    }

    fn f_falls_1142(&self, s_7415: &R<S5>) {
        let mut n_7416: i64 = 0;
        let mut q_7417: [f64; 4] = <[f64; 4]>::u();
        let mut w_7418: f64 = f64::NAN;
        let mut su_7419: f64 = f64::NAN;
        let mut xf_7420: f64 = f64::NAN;
        let mut mud_7421: i64 = 0;
        let mut su_2_10266: i64 = 0;
        let mut mud_2_10267: f64 = f64::NAN;
        let mut n_2_10268: i64 = 0;
        let mut q_3_10270: i64 = 0;
        let mut w_3_10272: i64 = 0;
        su_7419 = (if (s_7415.d[35].get() < 12.0) { (self.f_smooth01_150_3(s_7415.d[35].get(), 0, 1.4) * (1.0 - self.f_smooth01_150_4(s_7415.d[35].get(), 5, 11))) } else { 0.0 });
        xf_7420 = m::max(self.g_P_7154.d[1].get(), (su_7419 * 0.8));
        mud_7421 = 0;
        n_7416 = 0;;
        'l1: while (n_7416 < self.g_XF_7177.len()) {
            'c1: {
                q_7417 = self.g_XF_7177.get(n_7416);;
                if (xf_7420 <= q_7417[2]) {
                    break 'c1;
                }
                w_7418 = self.f_clamp_2_0(((xf_7420 - q_7417[2]) * 2.6), 0, 1);;
                self.f_fall_1141(&s_7415, q_7417[0], q_7417[1], i64f(m::round((q_7417[1] + ((47.0 - q_7417[1]) * (if ((self.g_P_7154.d[1].get() < { let t0 = (self.g_NUM_7134.dg(s_7415.sc_.get())).d[17].get(); if tr(t0) { t0 } else { 0.0 } }) || (s_7415.d[35].get() < 2.0)) { self.f_smooth01_150_3(w_7418, 0, 0.3) } else { 1.0 }))))), (q_7417[3] * (if (w_7418 < 0.3) { (0.2 + (1.6 * w_7418)) } else { (0.455 + (0.75 * w_7418)) })), (n_7416 + 1), (if (n_7416 < 1) { 40.0 } else { m::min(40.0, (self.f_holT_1117_1(q_7417[0]) + 1.0)) }), mud_7421);
            }
            n_7416 = n_7416 + 1;
        }
        self.f_fall_1141(&s_7415, 105.0, 24.0, 48, ((0.75 + (1.75 * self.g_P_7154.d[0].get())) + (su_7419 * 1.2)), 0, 26.0, 0);
        n_2_10268 = 0;;
        'l2: while (n_2_10268 < 15) {
            w_3_10272 = (98 + n_2_10268);;
            q_3_10270 = i64f(m::round(((23.4 + ((0.045 * ((n_2_10268 - 7) as f64)) * ((n_2_10268 - 7) as f64))) + (0.8 * self.f_hsh_615_0(((n_2_10268 as f64) * 3.1))))));;
            self.f_pq_1135_0(w_3_10272, q_3_10270, 7, (if ((n_2_10268 % 3) != 0) { 4 } else { 3 }));
            if ((n_2_10268 > 2) && (n_2_10268 < 13)) {
                self.f_pq_1135_0(w_3_10272, (q_3_10270 + 1), 7, 2);
            }
            if ((self.f_hsh_615_0(((n_2_10268 as f64) * 1.7)) > 0.3) && ((n_2_10268 < 5) || (n_2_10268 > 9))) {
                mud_2_10267 = (1.5 + ((6.0 * self.f_hsh_615_0(((n_2_10268 as f64) * 5.3))) * (1.0 - (((n_2_10268 - 7).abs() as f64) / 10.0))));;
                su_2_10266 = 0;;
                'l3: while ((su_2_10266 as f64) < mud_2_10267) {
                    self.f_pq_1135_0((w_3_10272 + i64f(m::round(((((m::sin((s_7415.d[5].get() + (n_2_10268 as f64))) * 0.4) + (self.g_P_7154.d[2].get() * 2.4)) * (su_2_10266 as f64)) / 6.0)))), ((q_3_10270 + 2) + su_2_10266), 7, (if ((su_2_10266 as f64) > (mud_2_10267 - 1.5)) { 4 } else { (if ((i32i(n_2_10268) & i32i(1)) != 0) { 1 } else { 2 }) }));
                    su_2_10266 = su_2_10266 + 1;
                }
            }
            n_2_10268 = n_2_10268 + 1;
        }
    }

    fn f_pq_1135_1(&self, x_7339: f64, y_7340: f64, m_7341: i64, s_7342: i64) {
        let mut x_2_10205: i64 = 0;
        let mut y_2_10206: i64 = 0;
        x_2_10205 = i64f(m::floor(x_7339));;
        y_2_10206 = i64f(m::floor(y_7340));;
        if ((((x_2_10205 < 0) || (y_2_10206 < 0)) || (x_2_10205 > 127)) || (y_2_10206 > 63)) {
            return;
        }
        self.f_pm_1134_0(((y_2_10206 * 128) + x_2_10205), m_7341, s_7342);
    }

    fn f_splash_1152(&self, x_7534: f64, y_7535: f64, u_7536: f64, h_7537: i64, c_7538: &Arr<f64>) {
        let mut i_7539: i64 = 0;
        let mut a_7540: f64 = f64::NAN;
        let mut b_7541: i64 = 0;
        if ((u_7536 < 0.0) || (u_7536 > 1.0)) {
            return;
        }
        i_7539 = (-3);;
        'l1: while (i_7539 <= 3) {
            a_7540 = ((((h_7537 as f64) * (1.0 - ((i_7539.abs() as f64) / 4.4))) * (0.6 + (0.6 * self.f_hsh_615_0((((i_7539 as f64) * 3.3) + x_7534))))) * m::sin((u_7536 * 3.141592653589793)));;
            b_7541 = 0;;
            'l2: while ((b_7541 as f64) < a_7540) {
                self.f_px_20_1((x_7534 + ((i_7539 as f64) * (0.8 + (u_7536 * 0.7)))), (y_7535 - (b_7541 as f64)), &c_7538, (if ((b_7541 as f64) > (a_7540 - 1.5)) { 0.7 } else { 1.0 }));
                b_7541 = b_7541 + 1;
            }
            i_7539 = i_7539 + 1;
        }
    }

    fn f_ringw_1151_0(&self, x_7522: f64, y_7523: i64, u_7524: f64, c_7525: &Arr<f64>, R_7526: i64) {
        let mut r_7527: f64 = f64::NAN;
        let mut i_7528: i64 = 0;
        let mut X_7529: f64 = f64::NAN;
        let mut a_7530: i64 = 0;
        let mut b_7531: i64 = 0;
        let mut la_7532: i64 = 0;
        let mut lb_7533: i64 = 0;
        r_7527 = (3.6 + (u_7524 * ({ let t0 = R_7526; if (t0 != 0) { t0 } else { 9 } } as f64)));
        la_7532 = (-9);
        lb_7533 = (-9);
        if ((u_7524 < 0.0) || (u_7524 > 1.0)) {
            return;
        }
        i_7528 = 0;;
        'l1: while (i_7528 < 36) {
            'c1: {
                X_7529 = (((i_7528 as f64) / 36.0) * 6.283185307179586);;
                a_7530 = i64f(m::round((x_7522 + (m::cos(X_7529) * r_7527))));;
                b_7531 = i64f(m::round(((y_7523 as f64) + ((m::sin(X_7529) * r_7527) * 0.36))));;
                if ((a_7530 == la_7532) && (b_7531 == lb_7533)) {
                    break 'c1;
                }
                la_7532 = a_7530;;
                lb_7533 = b_7531;;
                if (if (((r_7527 < 7.0) && (a_7530 != i64f(m::round((x_7522 - r_7527))))) && (a_7530 != i64f(m::round((x_7522 + r_7527))))) { (m::abs(((a_7530 as f64) - x_7522)) > (r_7527 - 1.6)) } else { (((b_7531 != y_7523) && (r_7527 < 7.0)) && (m::abs(((a_7530 as f64) - x_7522)) > (r_7527 - 1.0))) }) {
                    break 'c1;
                }
                if (((((a_7530 >= 0) && (a_7530 < 128)) && (b_7531 > 44)) && (b_7531 < 64)) && (self.g_G_7141.r().wt_.r().get(((b_7531 * 128) + a_7530)) <= self.g_P_7154.d[29].get())) {
                    self.f_px_20_0(a_7530, b_7531, &c_7525, ((1.0 - u_7524) * 0.7));
                }
            }
            i_7528 = i_7528 + 1;
        }
    }

    fn f_rocks_1165(&self, k_7673: &R<S8>, s_7674: &R<S5>) {
        let mut u_7675: f64 = f64::NAN;
        let mut n_7676: i64 = 0;
        let mut t_7677: f64 = f64::NAN;
        let mut x_7678: f64 = f64::NAN;
        let mut y_7679: f64 = f64::NAN;
        let mut T_7680: f64 = f64::NAN;
        let mut w_7681: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10431: f64 = f64::NAN;
        u_7675 = s_7674.d[36].get();
        w_7681 = self.f_hue_1136(16, 5);
        if (u_7675 > 5.0) {
            return;
        }
        n_7676 = 0;;
        'l1: while (n_7676 < 3) {
            'c1: {
                t_7677 = (u_7675 - ((n_7676 as f64) * 0.35));;
                if (t_7677 < 0.0) {
                    break 'c1;
                }
                x_7678 = ((95.5 + ((n_7676 as f64) * 1.8)) - (3.0 * m::min(t_7677, 1.0)));;
                T_7680 = 1.05;;
                if (t_7677 < T_7680) {
                    y_7679 = (16.0 + ((32.0 * t_7677) * t_7677));;
                    self.f_pq_1135_1(x_7678, y_7679, 8, 4);
                    self.f_pq_1135_1((x_7678 + 1.0), y_7679, 8, 3);
                    self.f_pq_1135_1(x_7678, (y_7679 + 1.0), 8, 1);
                    if (n_7676 < 2) {
                        self.f_pq_1135_1((x_7678 + 1.0), (y_7679 + 1.0), 8, 1);
                    }
                } else {
                    x_2_10431 = ((95.5 + ((n_7676 as f64) * 1.8)) - 3.0);;
                    self.f_splash_1152(x_2_10431, 51.0, ((t_7677 - T_7680) / 0.8), (7 + (2 * (i32i(n_7676) & i32i(1)))), &w_7681);
                    self.f_ringw_1151_0(x_2_10431, 52, ((t_7677 - T_7680) / 2.4), &w_7681, 15);
                }
            }
            n_7676 = n_7676 + 1;
        }
    }

    fn f_bow_1161(&self, s_7640: &R<S5>, a_7641: f64) {
        let mut x_7642: i64 = 0;
        let mut y_7643: i64 = 0;
        let mut d_7644: f64 = f64::NAN;
        let mut i_7645: i64 = 0;
        let mut cl_7646: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        cl_7646 = Arr::<[f64; 3]>::of(vec![[255.0, 110.0, 110.0], [255.0, 186.0, 90.0], [255.0, 240.0, 120.0], [124.0, 228.0, 140.0], [110.0, 194.0, 255.0], [168.0, 140.0, 244.0]]);
        if (a_7641 < 0.01) {
            return;
        }
        y_7643 = 5;;
        'l1: while (y_7643 < 45) {
            x_7642 = 62;;
            'l2: while (x_7642 < 128) {
                'c2: {
                    d_7644 = (46.0 - m::sqrt(((((x_7642 - 116) * (x_7642 - 116)) + ((y_7643 - 52) * (y_7643 - 52))) as f64)));;
                    if ((d_7644 < 0.0) || (d_7644 >= 5.5)) {
                        break 'c2;
                    }
                    i_7645 = i64f(m::floor(((d_7644 / 5.5) * 6.0)));;
                    self.f_bl3_618_0((((y_7643 * 128) + x_7642) * 3), cl_7646.get(i_7645), ((a_7641 * (if ((self.g_G_7141.r().m_.r().geti(((y_7643 * 128) + x_7642)) == 5) || (self.g_G_7141.r().m_.r().geti(((y_7643 * 128) + x_7642)) == 6)) { 0.32 } else { 0.6 })) * self.f_smooth01_150_1(y_7643, 4, 14)));
                }
                x_7642 = x_7642 + 1;
            }
            y_7643 = y_7643 + 1;
        }
    }

    fn f_shadows_1158(&self, k_7609: &R<S8>) {
        let l_g_BG_7185 = self.g_BG_7185.sl();
        let mut x_7610: i64 = 0;
        let mut y_7611: i64 = 0;
        let mut a_7612: f64 = f64::NAN;
        let mut b_7613: f64 = f64::NAN;
        let mut j_7614: i64 = 0;
        let mut m_7615: i64 = 0;
        let mut a_2_10387: f64 = f64::NAN;
        if (self.g_P_7154.d[10].get() < 0.02) {
            return;
        }
        y_7611 = 19;;
        'l1: while (y_7611 < 64) {
            b_7613 = ((((y_7611 as f64) * 0.9) + (3.0 * m::sin(((y_7611 as f64) * 0.2)))) - (k_7609.t_.get() * 7.0));;
            x_7610 = 0;;
            'l2: while (x_7610 < 128) {
                'c2: {
                    m_7615 = self.g_G_7141.r().m_.r().geti(((y_7611 * 128) + x_7610));;
                    if !(m_7615 != 0) {
                        break 'c2;
                    }
                    a_7612 = self.f_clamp_2_0(((self.g_G_7141.r().nb_.r().get((((i32f((((y_7611 as f64) * 0.9) + 14.0)) & i32i(63)) * 256) + (i32f((((x_7610 as f64) + b_7613) * 0.42)) & i32i(255)))) - 0.47) * 9.0), 0, 1);;
                    a_2_10387 = ((i64f(m::ceil((a_7612 * 3.0))) as f64) / 3.0);;
                    if (a_2_10387 > 0.0) {
                        a_2_10387 = (a_2_10387 * (0.3 * self.g_P_7154.d[10].get()));;
                        j_7614 = (((y_7611 * 128) + x_7610) * 3);;
                        { let t0 = j_7614; let t1 = l_g_BG_7185.get(t0); let t2 = (t1 * (1.0 - a_2_10387)); l_g_BG_7185.set(t0, t2);  };
                        { let t3 = (j_7614 + 1); let t4 = l_g_BG_7185.get(t3); let t5 = (t4 * (1.0 - (a_2_10387 * 1.2))); l_g_BG_7185.set(t3, t5);  };
                        { let t6 = (j_7614 + 2); let t7 = l_g_BG_7185.get(t6); let t8 = (t7 * (1.0 - (a_2_10387 * 0.25))); l_g_BG_7185.set(t6, t8);  };
                    }
                }
                x_7610 = x_7610 + 1;
            }
            y_7611 = y_7611 + 1;
        }
    }

    fn f_mirror_1148(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_BG_7185 = self.g_BG_7185.sl();
        let mut x_7468: i64 = 0;
        let mut y_7469: i64 = 0;
        let mut z_7470: i64 = 0;
        let mut j_7471: i64 = 0;
        let mut a_7472: i64 = 0;
        let mut b_7473: i64 = 0;
        let mut S_7474: i64 = 0;
        let mut v_7475: i64 = 0;
        let mut y_2_10286: i64 = 0;
        let mut v_3_10290: f64 = f64::NAN;
        let mut x_2_10291: i64 = 0;
        let mut j_3_10294: i64 = 0;
        S_7474 = (128 * 3);
        y_7469 = 0;;
        'l1: while (y_7469 < 46) {
            z_7470 = 0;;
            'l2: while (z_7470 < 3) {
                a_7472 = ((y_7469 * S_7474) + z_7470);;
                v_7475 = (l_g_fb_5.geti(a_7472) * 5);;
                x_7468 = 1;;
                'l3: while (x_7468 < 5) {
                    v_7475 = (v_7475 + l_g_fb_5.geti((a_7472 + (x_7468 * 3))));;
                    x_7468 = x_7468 + 1;
                }
                x_2_10291 = 0;;
                'l4: while (x_2_10291 < 128) {
                    l_g_BG_7185.set((a_7472 + (x_2_10291 * 3)), ((v_7475 as f64) / 9.0));;
                    v_7475 = (v_7475 + (l_g_fb_5.geti((a_7472 + ((if ((x_2_10291 + 5) > 127) { 127 } else { (x_2_10291 + 5) }) * 3))) - l_g_fb_5.geti((a_7472 + ((if (x_2_10291 < 4) { 0 } else { (x_2_10291 - 4) }) * 3)))));;
                    x_2_10291 = x_2_10291 + 1;
                }
                z_7470 = z_7470 + 1;
            }
            y_7469 = y_7469 + 1;
        }
        y_2_10286 = 0;;
        'l5: while (y_2_10286 < 44) {
            j_7471 = (y_2_10286 * S_7474);; b_7473 = (j_7471 + S_7474);;
            'l6: while (j_7471 < b_7473) {
                l_g_BG_7185.set(j_7471, (((l_g_BG_7185.get(j_7471) + l_g_BG_7185.get((j_7471 + S_7474))) + l_g_BG_7185.get(((j_7471 + S_7474) + S_7474))) / 3.0));;
                j_7471 = j_7471 + 1;
            }
            y_2_10286 = y_2_10286 + 1;
        }
        if (self.g_HW_7157.r().get(1) > 0.02) {
            j_3_10294 = 0;;
            'l7: while (j_3_10294 < (44 * S_7474)) {
                v_3_10290 = l_g_BG_7185.get(j_3_10294);;
                l_g_BG_7185.set(j_3_10294, (v_3_10290 * (1.0 - ((0.18 + (0.34 * self.g_P_7154.d[8].get())) * self.g_HW_7157.r().get(1)))));;
                { let t0 = (j_3_10294 + 1); let t1 = l_g_BG_7185.get(t0); let t2 = (t1 * (1.0 - (0.36 * self.g_HW_7157.r().get(1)))); l_g_BG_7185.set(t0, t2);  };
                { let t3 = (j_3_10294 + 2); let t4 = l_g_BG_7185.get(t3); let t5 = (t4 + (((v_3_10290 * 0.42) - (l_g_BG_7185.get((j_3_10294 + 2)) * 0.25)) * self.g_HW_7157.r().get(1))); l_g_BG_7185.set(t3, t5);  };
                j_3_10294 = (j_3_10294 + 3);;
            }
        }
    }

    fn f_m1_619_1(&self, v_4060: i64, n_4061: i64) -> f64 {
        let mut v_2_9105: f64 = f64::NAN;
        v_2_9105 = ((v_4060 as f64) % (n_4061 as f64));;
        return (if (v_2_9105 < 0.0) { (v_2_9105 + (n_4061 as f64)) } else { v_2_9105 });
    }

    fn f_frond_1145(&self, s_7448: &R<S5>, x_7449: f64, y_7450: f64, a_7451: f64, len_7452: f64, tn_7453: i64, lean_7454: f64, ph_7455: i64, sn_7456: i64) {
        let mut x_7449 = x_7449;
        let mut y_7450 = y_7450;
        let mut a_7451 = a_7451;
        let mut n_7457: i64 = 0;
        let mut u_7458: f64 = f64::NAN;
        let mut sw_7459: f64 = f64::NAN;
        let mut l_7460: f64 = f64::NAN;
        let mut X_7461: i64 = 0;
        let mut Y_7462: i64 = 0;
        let mut i_7463: i64 = 0;
        let mut c_7464: i64 = 0;
        let mut gq_7465: f64 = f64::NAN;
        sw_7459 = ((0.09 * m::sin(((s_7448.d[5].get() * 1.25) + ((ph_7455 as f64) * 1.7)))) + ((self.g_P_7154.d[2].get() * 0.09) * m::sin(((s_7448.d[5].get() * 4.1) + ((ph_7455 as f64) * 2.3)))));
        c_7464 = (tn_7453 + 1);
        a_7451 = (a_7451 + (sw_7459 + ((m::min(1.3, lean_7454) * 0.3) * m::max(((-0.4) - a_7451), (-0.2)))));;
        gq_7465 = (1.5 / len_7452);
        n_7457 = 0;;
        'l1: while ((n_7457 as f64) < len_7452) {
            u_7458 = ((n_7457 as f64) / len_7452);;
            a_7451 = (a_7451 + (((((gq_7465 * m::cos(a_7451)) * (0.55 + u_7458)) * (1.0 - (0.45 * m::min(1.0, lean_7454)))) - ((lean_7454 * 0.12) * m::sin(a_7451))) + (sw_7459 * 0.03)));;
            x_7449 = (x_7449 + m::cos(a_7451));;
            y_7450 = (y_7450 + (m::sin(a_7451) * 0.86));;
            X_7461 = i64f(m::floor(x_7449));;
            Y_7462 = i64f(m::floor(y_7450));;
            l_7460 = (if (n_7457 < 2) { 0.0 } else { ((if ((i32i(n_7457) & i32i(1)) != 0) { 2.4 } else { 1.5 }) * (1.0 - ((u_7458 * u_7458) * 0.75))) });;
            i_7463 = 1;;
            'l2: while ((i_7463 as f64) <= l_7460) {
                self.f_pq_1135_0((X_7461 + (if (lean_7454 > 0.6) { (i_7463 - 1) } else { 0 })), (Y_7462 + i_7463), 14, (if (i_7463 > 1) { 0.max((tn_7453 - 1)) } else { tn_7453 }));
                i_7463 = i_7463 + 1;
            }
            self.f_pq_1135_0(X_7461, Y_7462, 14, (if (u_7458 > 0.72) { (c_7464 + 2) } else { (c_7464 + 1) }));
            if ((((tn_7453 != 0) && (u_7458 < 0.6)) && (n_7457 > 1)) && ((i32i(n_7457) & i32i(1)) != 0)) {
                self.f_pq_1135_0(X_7461, (Y_7462 - 1), 14, (c_7464 + 1));
            }
            if ((((sn_7456 != 0) && (u_7458 > 0.15)) && (u_7458 < 0.9)) && ((self.g_P_7154.d[26].get() > 0.45) || ((n_7457 % 3) != 0))) {
                self.f_pq_1135_0(X_7461, (Y_7462 - 1), (if (self.g_P_7154.d[26].get() > 0.45) { 9 } else { (if (self.g_P_7154.d[27].get() > 0.5) { 11 } else { 10 }) }), 5);
            }
            n_7457 = n_7457 + 1;
        }
    }

    fn f_bunch_1144(&self, s_7440: &R<S5>, cx_7441: f64, cy_7442: f64, n_7443: i64) {
        let mut i_7444: i64 = 0;
        let mut x_7445: f64 = f64::NAN;
        let mut y_7446: i64 = 0;
        let mut d_7447: f64 = f64::NAN;
        d_7447 = ((m::sin(((s_7440.d[5].get() * 0.9) + (n_7443 as f64))) * 0.5) + (self.g_P_7154.d[2].get() * 1.6));
        i_7444 = 0;;
        'l1: while (i_7444 < 2) {
            x_7445 = (cx_7441 + (if (i_7444 != 0) { 2.6 } else { (-2.6) }));;
            y_7446 = 1;;
            'l2: while (y_7446 < (5 + (if (n_7443 != 0) { 1 } else { 0 }))) {
                self.f_pq_1135_1((x_7445 + ((d_7447 * (y_7446 as f64)) / 5.0)), (cy_7442 + (y_7446 as f64)), 15, (if (y_7446 < 2) { 1 } else { 3 }));
                if ((y_7446 > 1) && (y_7446 < 5)) {
                    self.f_pq_1135_1(((x_7445 + ((if (i_7444 != 0) { 1 } else { (-1) }) as f64)) + ((d_7447 * (y_7446 as f64)) / 5.0)), (cy_7442 + (y_7446 as f64)), 15, (if ((i32i(y_7446) & i32i(1)) != 0) { 4 } else { 1 }));
                }
                y_7446 = y_7446 + 1;
            }
            i_7444 = i_7444 + 1;
        }
    }

    fn f_palm_1143(&self, k_7422: &R<S8>, s_7423: &R<S5>, q_7424: [f64; 8], n_7425: i64) {
        let mut i_7426: f64 = f64::NAN;
        let mut u_7427: f64 = f64::NAN;
        let mut x_7428: f64 = f64::NAN;
        let mut y_7429: i64 = 0;
        let mut a_7430: i64 = 0;
        let mut g_7431: f64 = f64::NAN;
        let mut lean_7432: f64 = f64::NAN;
        let mut hh_7433: f64 = f64::NAN;
        let mut cx_7434: f64 = f64::NAN;
        let mut cy_7435: f64 = f64::NAN;
        let mut sn_7436: i64 = 0;
        let mut side_7437: i64 = 0;
        let mut w_7438: f64 = f64::NAN;
        let mut j_7439: i64 = 0;
        let mut i_3_10277: i64 = 0;
        g_7431 = self.f_gust_1128(&s_7423, q_7424[2]);
        lean_7432 = ((self.g_P_7154.d[2].get() * (0.5 + (0.9 * g_7431))) + (if (s_7423.d[37].get() < 7.0) { ((self.f_smooth01_150_3(s_7423.d[37].get(), 0, 1.4) * (1.0 - self.f_smooth01_150_0(s_7423.d[37].get(), 2.6, 6))) * 0.7) } else { 0.0 }));
        hh_7433 = (q_7424[1] - q_7424[3]);
        cx_7434 = ((q_7424[2] + ((lean_7432 * hh_7433) * 0.19)) + (m::sin(((s_7423.d[5].get() * 0.8) + (n_7425 as f64))) * 0.4));
        cy_7435 = (q_7424[3] + (((lean_7432 * lean_7432) * hh_7433) * 0.03));
        sn_7436 = (if (((self.g_P_7154.d[26].get() > 0.45) || (self.g_P_7154.d[27].get() > 0.5)) || (self.g_P_7154.d[28].get() > 0.6)) { 1 } else { 0 });
        side_7437 = (if (self.g_HW_7157.r().get(2) > 0.5) { 1 } else { 0 });
        w_7438 = q_7424[5];
        y_7429 = i64f(m::round(cy_7435));;
        'l1: while ((y_7429 as f64) <= q_7424[1]) {
            u_7427 = ((q_7424[1] - (y_7429 as f64)) / (q_7424[1] - cy_7435));;
            x_7428 = ((q_7424[0] + ((cx_7434 - q_7424[0]) * m::pow(u_7427, 1.35))) + ((q_7424[4] * m::sin((u_7427 * 3.141592653589793))) * 0.6));;
            a_7430 = i64f(m::round((x_7428 - (w_7438 / 2.0))));;
            i_7426 = self.f_m1_619_1((y_7429 + n_7425), 3);;
            j_7439 = 0;
            'l2: while ((j_7439 as f64) < w_7438) {
                self.f_pq_1135_0((a_7430 + j_7439), y_7429, 13, (i32f(self.f_clamp_2_0((((if (side_7437 != 0) { (j_7439 as f64) } else { ((w_7438 - 1.0) - (j_7439 as f64)) }) * (if (w_7438 > 2.0) { 1.5 } else { 2.4 })) + (if (i_7426 == 0.0) { 0.0 } else { 1.6 })), 0, 5)) | i32i(0)));
                j_7439 = j_7439 + 1;
            }
            if ((u_7427 < 0.1) && (w_7438 > 2.0)) {
                self.f_pq_1135_0((a_7430 - 1), y_7429, 13, 1);
            }
            y_7429 = y_7429 + 1;
        }
        i_3_10277 = 0;;
        'l3: while (i_3_10277 < 13) {
            self.f_frond_1145(&s_7423, cx_7434, cy_7435, (self.g_FA_7180.get(i_3_10277) + ((self.f_hsh_615_0((q_7424[7] + ((i_3_10277 as f64) * 3.1))) - 0.5) * 0.3)), (q_7424[6] * (0.86 + (0.28 * self.f_hsh_615_0(((q_7424[7] * 3.0) + (i_3_10277 as f64)))))), (if (i_3_10277 < 4) { 0 } else { (if (i_3_10277 < 9) { 1 } else { 2 }) }), lean_7432, (i_3_10277 + (n_7425 * 4)), (if (i_3_10277 > 3) { sn_7436 } else { 0 }));
            if ((i_3_10277 == 8) && (n_7425 != 1)) {
                self.f_bunch_1144(&s_7423, cx_7434, cy_7435, n_7425);
            }
            i_3_10277 = i_3_10277 + 1;
        }
    }

    fn f_wadi_1150(&self, s_7514: &R<S5>) {
        let mut x_7515: i64 = 0;
        let mut y_7516: i64 = 0;
        let mut i_7517: i64 = 0;
        let mut v_7518: f64 = f64::NAN;
        let mut f_7519: f64 = f64::NAN;
        let mut t_7520: i64 = 0;
        let mut rd_7521: f64 = f64::NAN;
        f_7519 = (((self.g_P_7154.d[29].get() - 0.4) / 0.6) * 1.18);
        if (f_7519 <= 0.02) {
            return;
        }
        t_7520 = i64f(m::floor(((s_7514.d[20].get() * 0.5) + (s_7514.d[22].get() * 6.0))));
        rd_7521 = (self.f_smooth01_150_3(f_7519, 0, 0.5) * 60.0);
        y_7516 = 43;;
        'l1: while (y_7516 < 56) {
            x_7515 = 0;;
            'l2: while ((x_7515 < 44) && ((x_7515 as f64) < rd_7521)) {
                'c2: {
                    i_7517 = ((y_7516 * 128) + x_7515);;
                    if ((self.g_G_7141.r().wd_.r().get(i_7517) > f_7519) || ((self.g_G_7141.r().wt_.r().get(i_7517) <= 0.0) && (x_7515 > 38))) {
                        break 'c2;
                    }
                    v_7518 = self.g_G_7141.r().tx_.r().get((((i32i((t_7520 - (x_7515 * 3))) & i32i(127)) * 64) + (i32i(((y_7516 * 5) + (i32i(x_7515) >> (4 & 31)))) & i32i(63))));;
                    self.f_pm_1134_0(i_7517, 17, self.f_clamp_2_3((i32f(((1.2 + (v_7518 * 3.6)) + ((if (self.g_G_7141.r().wd_.r().get(i_7517) > (f_7519 - 0.14)) { 1 } else { 0 }) as f64))) | i32i(0)), 0, 5));
                }
                x_7515 = x_7515 + 1;
            }
            y_7516 = y_7516 + 1;
        }
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_MIXc_1147(&self, i_7467: i64) -> Arr<f64> {
        let l_g_MIX_7159 = self.g_MIX_7159.sl();
        return Arr::<f64>::of(vec![l_g_MIX_7159.get((i_7467 * 3)), l_g_MIX_7159.get(((i_7467 * 3) + 1)), l_g_MIX_7159.get(((i_7467 * 3) + 2))]);
    }

    fn f_pool_1149(&self, s_7476: &R<S5>) {
        let l_g_RW_7184 = self.g_RW_7184.sl();
        let l_g_MIX_7159 = self.g_MIX_7159.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_BG_7185 = self.g_BG_7185.sl();
        let mut x_7477: i64 = 0;
        let mut y_7478: i64 = 0;
        let mut i_7479: i64 = 0;
        let mut j_7480: i64 = 0;
        let mut w_7481: f64 = f64::NAN;
        let mut am_7482: f64 = f64::NAN;
        let mut dx_7483: i64 = 0;
        let mut sy_7484: i64 = 0;
        let mut fl_7485: f64 = f64::NAN;
        let mut wp_7486: f64 = f64::NAN;
        let mut rf_7487: f64 = f64::NAN;
        let mut d_7488: f64 = f64::NAN;
        let mut c_7489: f64 = f64::NAN;
        let mut k_7490: i64 = 0;
        let mut q_7491: f64 = f64::NAN;
        let mut r_7492: i64 = 0;
        let mut wx_7493: i64 = 0;
        let mut sk_7494: f64 = f64::NAN;
        let mut sf_7495: f64 = f64::NAN;
        let mut hf_7496: f64 = f64::NAN;
        let mut gl_7497: f64 = f64::NAN;
        let mut wc_7498: f64 = f64::NAN;
        let mut ic_7499: f64 = f64::NAN;
        let mut flo_7500: bool = false;
        let mut drift_7501: i64 = 0;
        let mut wv_7502: i64 = 0;
        let mut mud_7503: f64 = f64::NAN;
        let mut f_7504: f64 = f64::NAN;
        let mut cp_7505: f64 = f64::NAN;
        let mut dark_7506: f64 = f64::NAN;
        let mut yl_7507: f64 = f64::NAN;
        let mut hb_7508: f64 = f64::NAN;
        let mut n_7509: i64 = 0;
        let mut a0_7510: f64 = f64::NAN;
        let mut nt_7511: f64 = f64::NAN;
        let mut tr_7512: f64 = f64::NAN;
        let mut tg_7513: f64 = f64::NAN;
        let mut y_2_10296: i64 = 0;
        let mut y_3_10297: i64 = 0;
        let mut x_3_10299: i64 = 0;
        let mut x_4_10300: i64 = 0;
        let mut w_3_10304: f64 = f64::NAN;
        let mut q_2_10305: f64 = f64::NAN;
        let mut q_3_10306: f64 = f64::NAN;
        let mut q_5_10308: i64 = 0;
        let mut q_6_10309: i64 = 0;
        let mut q_7_10310: Arr<f64> = <Arr<f64>>::u();
        let mut d_3_10314: f64 = f64::NAN;
        let mut d_4_10315: f64 = f64::NAN;
        let mut j_3_10318: i64 = 0;
        let mut c_2_10319: i64 = 0;
        let mut f_3_10322: i64 = 0;
        let mut f_4_10323: f64 = f64::NAN;
        let mut f_5_10324: f64 = f64::NAN;
        let mut f_6_10325: f64 = f64::NAN;
        let mut f_7_10326: [f64; 3] = <[f64; 3]>::u();
        let mut rf_2_10328: f64 = f64::NAN;
        let mut r_3_10331: [f64; 8] = <[f64; 8]>::u();
        fl_7485 = self.g_P_7154.d[29].get();
        wp_7486 = s_7476.d[21].get();
        wx_7493 = i64f(m::floor((s_7476.d[24].get() * 0.55)));
        sk_7494 = self.g_P_7154.d[18].get();
        sf_7495 = self.g_P_7154.d[19].get();
        hf_7496 = self.g_P_7154.d[20].get();
        gl_7497 = (self.g_P_7154.d[21].get() * self.g_P_7154.d[9].get());
        wc_7498 = self.g_P_7154.d[22].get();
        ic_7499 = self.g_P_7154.d[23].get();
        flo_7500 = ((((sk_7494 + sf_7495) + hf_7496) + ic_7499) > 0.02);
        drift_7501 = i64f(m::floor((s_7476.d[22].get() * 0.25)));
        wv_7502 = i64f(m::floor((s_7476.d[24].get() * 1.5)));
        mud_7503 = self.f_smooth01_150_2(self.g_P_7154.d[29].get(), 0.4, 0.9);
        cp_7505 = self.g_P_7154.d[16].get();
        dark_7506 = (1.0 - (0.18 * self.g_P_7154.d[7].get()));
        hb_7508 = (((0.9 + (0.1 * (1.0 - self.g_HW_7157.r().get(0)))) - (0.12 * self.g_HW_7157.r().get(1))) + (0.1 * self.g_HW_7157.r().get(2)));
        nt_7511 = (((1.0 - self.g_P_7154.d[6].get()) * (1.0 - self.g_P_7154.d[4].get())) * (1.0 - self.g_P_7154.d[18].get()));
        tr_7512 = ((1.0 - ((0.48 * self.g_HW_7157.r().get(0)) * nt_7511)) - (0.2 * self.g_HW_7157.r().get(2)));
        tg_7513 = (1.0 - ((0.04 * self.g_HW_7157.r().get(0)) * nt_7511));
        y_7478 = 44;;
        'l1: while (y_7478 < 64) {
            x_7477 = 28;;
            'l2: while (x_7477 < 128) {
                'c2: {
                    i_7479 = ((y_7478 * 128) + x_7477);;
                    if (self.g_G_7141.r().wt_.r().get(i_7479) > fl_7485) {
                        break 'c2;
                    }
                    yl_7507 = self.g_G_7141.r().yl_.r().get(x_7477);;
                    w_7481 = l_g_RW_7184.get((i32f((self.g_G_7141.r().pp_.r().get(i_7479) - wp_7486)) & i32i(63)));;
                    q_7491 = (((self.g_G_7141.r().st_.r().get((((i32i((y_7478 * 3)) & i32i(63)) * 256) + (i32i(((x_7477 * 2) - wx_7493)) & i32i(255)))) - 0.5) * 5.0) * cp_7505);;
                    am_7482 = (self.g_G_7141.r().pa_.r().get(i_7479) * (0.35 + (0.4 * cp_7505)));;
                    dx_7483 = i64f(m::round((((w_7481 * am_7482) * 1.5) + (q_7491 * 0.9))));;
                    d_7488 = m::max(0.0, ((y_7478 as f64) - yl_7507));;
                    sy_7484 = i64f(m::floor((((yl_7507 - 1.5) - (d_7488 * 2.7)) + (w_7481 * am_7482))));;
                    if (sy_7484 < 0) {
                        sy_7484 = 0;;
                    }
                    if (sy_7484 > 44) {
                        sy_7484 = 44;;
                    }
                    j_7480 = (((sy_7484 * 128) + self.f_clamp_2_3((x_7477 + dx_7483), 0, 127)) * 3);;
                    c_7489 = ((self.g_G_7141.r().pb_.r().get(i_7479) + ((w_7481 * am_7482) * 0.75)) + (q_7491 * 0.8));;
                    if (wc_7498 > 0.02) {
                        f_7504 = self.g_G_7141.r().nb_.r().get((((i32i((y_7478 * 3)) & i32i(63)) * 256) + (i32i((x_7477 - (i32i(wv_7502) >> (1 & 31)))) & i32i(255))));;
                        q_2_10305 = l_g_RW_7184.get((i32i(((((x_7477 * 4) + (y_7478 * 17)) - (wv_7502 * 2)) + i64f(m::floor((f_7504 * 190.0))))) & i32i(63)));;
                        c_7489 = (c_7489 + ((q_2_10305 * 0.9) * wc_7498));;
                        if ((q_2_10305 > 0.9) && (self.g_G_7141.r().ds_.r().get((((i32i(((y_7478 * 3) + 20)) & i32i(63)) * 256) + (i32i((x_7477 - (i32i(wv_7502) >> (1 & 31)))) & i32i(255)))) > 0.53)) {
                            c_7489 = (c_7489 + (3.2 * wc_7498));;
                        }
                    }
                    if (((gl_7497 > 0.02) && (w_7481 > 0.9)) && (self.g_G_7141.r().ds_.r().get((((i32i((y_7478 * 7)) & i32i(63)) * 256) + (i32i(((x_7477 * 2) + drift_7501)) & i32i(255)))) > 0.6)) {
                        c_7489 = (c_7489 + (2.6 * gl_7497));;
                    }
                    c_2_10319 = (if (c_7489 < 0.0) { 0 } else { (if (c_7489 > 5.0) { 5 } else { (i32f(c_7489) | i32i(0)) }) });;
                    k_7490 = ((72 + c_2_10319) * 3);;
                    f_3_10322 = (if (self.g_G_7141.r().wt_.r().get((i_7479 - 128)) > fl_7485) { 1 } else { (if (((y_7478 < 63) && (self.g_G_7141.r().wt_.r().get((i_7479 + 128)) > fl_7485)) && (x_7477 < 104)) { 2 } else { 0 }) });;
                    if (f_3_10322 != 0) {
                        k_7490 = ((if (f_3_10322 == 1) { 72 } else { 76 }) * 3);;
                    }
                    rf_7487 = (((self.g_P_7154.d[15].get() * hb_7508) * (if (c_2_10319 > 3) { 0.45 } else { 1.0 })) * (0.72 + (0.5 * m::min(1.0, (d_7488 / 9.0)))));;
                    rf_2_10328 = (if (rf_7487 > 0.92) { 0.92 } else { (if (f_3_10322 != 0) { (rf_7487 * 0.35) } else { rf_7487 }) });;
                    r_7492 = (i_7479 * 3);;
                    if flo_7500 {
                        q_3_10306 = m::min(((self.g_P_7154.d[29].get() - self.g_G_7141.r().wt_.r().get(i_7479)) * 2.2), ((d_7488 * 0.35) + 0.4));;
                        f_4_10323 = (self.g_G_7141.r().nb_.r().get((((i32i(((y_7478 * 2) + 11)) & i32i(63)) * 256) + (i32i((x_7477 - drift_7501)) & i32i(255)))) - (q_3_10306 * 0.1));;
                        if ((sf_7495 > 0.02) && (f_4_10323 > (0.9 - (0.5 * sf_7495)))) {
                            self.f_pm_1134_0(i_7479, 10, (if (f_4_10323 > (0.95 - (0.5 * sf_7495))) { (if (f_4_10323 > (1.04 - (0.5 * sf_7495))) { 4 } else { 3 }) } else { 1 }));
                            break 'c2;
                        }
                        if ((ic_7499 > 0.02) && ((f_4_10323 - (q_3_10306 * 0.16)) > (0.92 - (0.6 * ic_7499)))) {
                            self.f_pm_1134_0(i_7479, 9, (if ((f_4_10323 - (q_3_10306 * 0.16)) > (0.97 - (0.6 * ic_7499))) { 2 } else { 4 }));
                            break 'c2;
                        }
                        if ((hf_7496 > 0.02) && (self.f_hsh_615_0(((((i32i(x_7477) >> (1 & 31)) as f64) * 1.9) + ((y_7478 as f64) * 7.3))) < ((hf_7496 * 0.5) * (f_4_10323 - 0.28)))) {
                            self.f_pm_1134_0(i_7479, 11, (if ((i32i(x_7477) & i32i(1)) != 0) { 5 } else { 4 }));
                            break 'c2;
                        }
                        if ((sk_7494 > 0.02) && (self.g_G_7141.r().ds_.r().get((((i32i((y_7478 * 11)) & i32i(63)) * 256) + (i32i(((i32i(x_7477) >> (1 & 31)) - (i32i(wv_7502) >> (2 & 31)))) & i32i(255)))) > (0.94 - (0.36 * sk_7494)))) {
                            q_5_10308 = (27 * 3);;
                            l_g_fb_5.set(r_7492, l_g_MIX_7159.get(q_5_10308));;
                            l_g_fb_5.set((r_7492 + 1), (l_g_MIX_7159.get((q_5_10308 + 1)) * 0.96));;
                            l_g_fb_5.set((r_7492 + 2), (l_g_MIX_7159.get((q_5_10308 + 2)) * 0.94));;
                            break 'c2;
                        }
                    }
                    if (mud_7503 > 0.0) {
                        f_5_10324 = self.g_G_7141.r().nb_.r().get((((i32i((y_7478 * 3)) & i32i(63)) * 256) + (i32i(((x_7477 * 2) - (wx_7493 * 2))) & i32i(255))));;
                        f_6_10325 = (self.f_clamp_2_0((((mud_7503 * 1.5) - (0.6 * self.f_smooth01_150_1(x_7477, 86, 108))) - f_5_10324), 0, 1) * mud_7503);;
                        q_6_10309 = ((102 + (if (c_2_10319 < 1) { 1 } else { (if (c_2_10319 > 4) { 5 } else { (c_2_10319 + 1) }) })) * 3);;
                        l_g_fb_5.set(r_7492, ((((l_g_MIX_7159.get(k_7490) + ((l_g_MIX_7159.get(q_6_10309) - l_g_MIX_7159.get(k_7490)) * f_6_10325)) * (1.0 - rf_2_10328)) + (l_g_BG_7185.get(j_7480) * rf_2_10328)) * dark_7506));;
                        l_g_fb_5.set((r_7492 + 1), ((((l_g_MIX_7159.get((k_7490 + 1)) + ((l_g_MIX_7159.get((q_6_10309 + 1)) - l_g_MIX_7159.get((k_7490 + 1))) * f_6_10325)) * (1.0 - rf_2_10328)) + (l_g_BG_7185.get((j_7480 + 1)) * rf_2_10328)) * dark_7506));;
                        l_g_fb_5.set((r_7492 + 2), ((((l_g_MIX_7159.get((k_7490 + 2)) + ((l_g_MIX_7159.get((q_6_10309 + 2)) - l_g_MIX_7159.get((k_7490 + 2))) * f_6_10325)) * (1.0 - rf_2_10328)) + (l_g_BG_7185.get((j_7480 + 2)) * rf_2_10328)) * dark_7506));;
                        break 'c2;
                    }
                    l_g_fb_5.set(r_7492, (((l_g_MIX_7159.get(k_7490) * (1.0 - rf_2_10328)) + ((l_g_BG_7185.get(j_7480) * rf_2_10328) * tr_7512)) * dark_7506));;
                    l_g_fb_5.set((r_7492 + 1), (((l_g_MIX_7159.get((k_7490 + 1)) * (1.0 - rf_2_10328)) + ((l_g_BG_7185.get((j_7480 + 1)) * rf_2_10328) * tg_7513)) * dark_7506));;
                    l_g_fb_5.set((r_7492 + 2), (((l_g_MIX_7159.get((k_7490 + 2)) * (1.0 - rf_2_10328)) + (l_g_BG_7185.get((j_7480 + 2)) * rf_2_10328)) * dark_7506));;
                }
                x_7477 = x_7477 + 1;
            }
            y_7478 = y_7478 + 1;
        }
        a0_7510 = (((self.f_clamp_2_4((self.g_P_7154.d[15].get() * 1.5), 0, 0.8) * (1.0 - (self.g_P_7154.d[4].get() * 0.7))) * (1.0 - mud_7503)) * (1.0 - (0.8 * m::min(1.0, (sf_7495 + ic_7499)))));;
        if (a0_7510 > 0.04) {
            q_7_10310 = self.f_mix_4(&self.f_MIXc_1147(72), &self.f_hue_1136(14, 0), (0.35 + (0.3 * self.g_HW_7157.r().get(0))));;
            n_7509 = 0;;
            'l3: while (n_7509 < 3) {
                j_3_10318 = 0;;
                'l4: while (j_3_10318 < 7) {
                    r_3_10331 = self.g_PL_7179.get(n_7509);;
                    f_7_10326 = self.g_RS_7186.get(j_3_10318);;
                    y_2_10296 = i64f(m::round((r_3_10331[1] + ((f_7_10326[1] * (r_3_10331[1] - r_3_10331[3])) / 37.0))));;
                    'l5: while ((y_2_10296 as f64) <= (r_3_10331[1] + ((f_7_10326[2] * (r_3_10331[1] - r_3_10331[3])) / 37.0))) {
                        'c5: {
                            d_3_10314 = m::sin(((((y_2_10296 as f64) * 0.95) + ((j_3_10318 as f64) * 1.7)) - ((s_7476.d[21].get() * 6.283185307179586) / 64.0)));;
                            if (d_3_10314 < (((-0.8) + (0.4 * cp_7505)) + (0.4 * wc_7498))) {
                                break 'c5;
                            }
                            x_3_10299 = i64f(m::round((((r_3_10331[0] + ((r_3_10331[2] - r_3_10331[0]) * (if (j_3_10318 != 0) { 1.0 } else { self.f_clamp_2_0((((y_2_10296 as f64) - r_3_10331[1]) / 14.0), 0, 1) }))) + f_7_10326[0]) + (m::sin(((((y_2_10296 as f64) * 0.45) + (n_7509 as f64)) - ((s_7476.d[21].get() * 6.283185307179586) / 64.0))) * (0.35 + (0.9 * cp_7505))))));;
                            if (((y_2_10296 > 45) && (y_2_10296 < 64)) && (self.g_G_7141.r().wt_.r().get(((y_2_10296 * 128) + x_3_10299)) <= fl_7485)) {
                                self.f_px_20_0(x_3_10299, y_2_10296, &q_7_10310, a0_7510);
                                if !(j_3_10318 != 0) {
                                    self.f_px_20_0((x_3_10299 + 1), y_2_10296, &q_7_10310, (a0_7510 * 0.8));
                                }
                            }
                        }
                        y_2_10296 = y_2_10296 + 1;
                    }
                    j_3_10318 = j_3_10318 + 1;
                }
                n_7509 = n_7509 + 1;
            }
        }
        if (((self.g_HW_7157.r().get(2) > 0.05) && (self.g_P_7154.d[9].get() > 0.3)) && (self.g_P_7154.d[6].get() < 0.6)) {
            d_4_10315 = (((self.g_HW_7157.r().get(2) * self.g_P_7154.d[9].get()) * (1.0 - self.g_P_7154.d[8].get())) * (1.0 - (self.g_P_7154.d[4].get() * 0.7)));;
            y_3_10297 = 50;;
            'l6: while (y_3_10297 < 61) {
                w_3_10304 = ((1.0 + (1.9 * (0.5 + (0.5 * m::sin(((((s_7476.d[21].get() * 6.283185307179586) / 64.0) * 2.0) + ((y_3_10297 as f64) * 1.9))))))) + ((if (y_3_10297 > 57) { 1 } else { 0 }) as f64));;
                x_4_10300 = i64f(m::floor(((85.0 - w_3_10304) + m::sin((((y_3_10297 as f64) * 2.3) + (s_7476.d[5].get() * 0.7))))));;
                'l7: while ((x_4_10300 as f64) < (85.0 + w_3_10304)) {
                    if (self.g_G_7141.r().wt_.r().get(((y_3_10297 * 128) + x_4_10300)) <= fl_7485) {
                        self.f_px_20_0(x_4_10300, y_3_10297, &Arr::of(vec![244.0, 244.0, 228.0]), ((d_4_10315 * (if (y_3_10297 > 55) { 0.9 } else { 0.6 })) * (0.2 + (0.8 * self.f_smooth01_150_2(m::sin(((((y_3_10297 as f64) * 2.7) + ((s_7476.d[21].get() * 6.283185307179586) / 64.0)) + (0.6 * m::sin(((y_3_10297 as f64) * 5.1))))), (-0.5), 0.3)))));
                    }
                    x_4_10300 = x_4_10300 + 1;
                }
                y_3_10297 = y_3_10297 + 1;
            }
        }
    }

    fn f_ribbons_1154(&self, s_7557: &R<S5>) {
        let mut x_7558: i64 = 0;
        let mut y_7559: i64 = 0;
        let mut v_7560: f64 = f64::NAN;
        let mut a_7561: f64 = f64::NAN;
        let mut e_7562: f64 = f64::NAN;
        let mut t_7563: i64 = 0;
        let mut c_7564: Arr<f64> = <Arr<f64>>::u();
        let mut i_7565: i64 = 0;
        let mut yy_7566: i64 = 0;
        e_7562 = (self.f_clamp_2_0(((self.g_P_7154.d[2].get() - 0.25) * 1.4), 0, 1) * (1.0 - self.g_P_7154.d[25].get()));
        t_7563 = i64f(m::floor((s_7557.d[24].get() * 1.8)));
        c_7564 = self.f_hue_1136(4, 5);
        if (e_7562 < 0.02) {
            return;
        }
        y_7559 = 36;;
        'l1: while (y_7559 < 64) {
            x_7558 = 0;;
            'l2: while (x_7558 < 128) {
                'c2: {
                    i_7565 = ((y_7559 * 128) + x_7558);;
                    if (((self.g_G_7141.r().m_.r().geti(i_7565) != 4) && (self.g_G_7141.r().m_.r().geti(i_7565) != 3)) && (self.g_G_7141.r().m_.r().geti(i_7565) != 2)) {
                        if ((y_7559 < 58) && (self.g_G_7141.r().m_.r().geti(i_7565) != 7)) {
                            break 'c2;
                        }
                    }
                    if (self.g_G_7141.r().wt_.r().get(i_7565) <= self.g_P_7154.d[29].get()) {
                        break 'c2;
                    }
                    yy_7566 = ((y_7559 * 4) + i64f(m::floor((3.0 * m::sin((((x_7558 as f64) - ((t_7563 as f64) * 0.5)) * 0.09))))));;
                    v_7560 = self.g_G_7141.r().ds_.r().get((((i32i(yy_7566) & i32i(63)) * 256) + (i32i((x_7558 - t_7563)) & i32i(255))));;
                    a_7561 = (((v_7560 - 0.56) * 9.0) * e_7562);;
                    if (a_7561 > 0.1) {
                        self.f_bl3_618_1((i_7565 * 3), &c_7564, (m::min(1.0, ((i64f(m::ceil((a_7561 * 3.0))) as f64) / 3.0)) * 0.62));
                    }
                }
                x_7558 = x_7558 + 1;
            }
            y_7559 = y_7559 + 1;
        }
    }

    fn f_ringw_1151_1(&self, x_7522: f64, y_7523: f64, u_7524: f64, c_7525: &Arr<f64>, R_7526: i64) {
        let mut r_7527: f64 = f64::NAN;
        let mut i_7528: i64 = 0;
        let mut X_7529: f64 = f64::NAN;
        let mut a_7530: i64 = 0;
        let mut b_7531: i64 = 0;
        let mut la_7532: i64 = 0;
        let mut lb_7533: i64 = 0;
        r_7527 = (3.6 + (u_7524 * ({ let t0 = R_7526; if (t0 != 0) { t0 } else { 9 } } as f64)));
        la_7532 = (-9);
        lb_7533 = (-9);
        if ((u_7524 < 0.0) || (u_7524 > 1.0)) {
            return;
        }
        i_7528 = 0;;
        'l1: while (i_7528 < 36) {
            'c1: {
                X_7529 = (((i_7528 as f64) / 36.0) * 6.283185307179586);;
                a_7530 = i64f(m::round((x_7522 + (m::cos(X_7529) * r_7527))));;
                b_7531 = i64f(m::round((y_7523 + ((m::sin(X_7529) * r_7527) * 0.36))));;
                if ((a_7530 == la_7532) && (b_7531 == lb_7533)) {
                    break 'c1;
                }
                la_7532 = a_7530;;
                lb_7533 = b_7531;;
                if (if (((r_7527 < 7.0) && (a_7530 != i64f(m::round((x_7522 - r_7527))))) && (a_7530 != i64f(m::round((x_7522 + r_7527))))) { (m::abs(((a_7530 as f64) - x_7522)) > (r_7527 - 1.6)) } else { (((b_7531 != i64f(m::round(y_7523))) && (r_7527 < 7.0)) && (m::abs(((a_7530 as f64) - x_7522)) > (r_7527 - 1.0))) }) {
                    break 'c1;
                }
                if (((((a_7530 >= 0) && (a_7530 < 128)) && (b_7531 > 44)) && (b_7531 < 64)) && (self.g_G_7141.r().wt_.r().get(((b_7531 * 128) + a_7530)) <= self.g_P_7154.d[29].get())) {
                    self.f_px_20_0(a_7530, b_7531, &c_7525, ((1.0 - u_7524) * 0.7));
                }
            }
            i_7528 = i_7528 + 1;
        }
    }

    fn f_pq_1135_2(&self, x_7339: f64, y_7340: i64, m_7341: i64, s_7342: i64) {
        let mut x_2_10205: i64 = 0;
        let mut y_2_10206: i64 = 0;
        x_2_10205 = i64f(m::floor(x_7339));;
        y_2_10206 = y_7340;;
        if ((((x_2_10205 < 0) || (y_2_10206 < 0)) || (x_2_10205 > 127)) || (y_2_10206 > 63)) {
            return;
        }
        self.f_pm_1134_0(((y_2_10206 * 128) + x_2_10205), m_7341, s_7342);
    }

    fn f_dates_1164(&self, k_7662: &R<S8>, s_7663: &R<S5>) {
        let mut i_7664: i64 = 0;
        let mut t_7665: f64 = f64::NAN;
        let mut x_7666: f64 = f64::NAN;
        let mut y_7667: f64 = f64::NAN;
        let mut u_7668: f64 = f64::NAN;
        let mut q_7669: [f64; 8] = <[f64; 8]>::u();
        let mut c_7670: Arr<f64> = <Arr<f64>>::u();
        let mut w_7671: Arr<f64> = <Arr<f64>>::u();
        let mut n_7672: f64 = f64::NAN;
        let mut n_2_10415: f64 = f64::NAN;
        let mut i_2_10416: i64 = 0;
        let mut q_2_10417: i64 = 0;
        let mut q_4_10419: i64 = 0;
        let mut t_3_10421: f64 = f64::NAN;
        let mut x_3_10423: f64 = f64::NAN;
        let mut y_2_10424: i64 = 0;
        let mut y_4_10426: f64 = f64::NAN;
        let mut u_2_10427: f64 = f64::NAN;
        let mut u_4_10429: f64 = f64::NAN;
        c_7670 = self.f_hue_1136(15, 3);
        w_7671 = self.f_hue_1136(12, 5);
        n_7672 = (1.0 + (s_7663.d[30].get() % 3.0));
        i_7664 = 0;;
        'l1: while ((i_7664 as f64) < n_7672) {
            'c1: {
                q_7669 = self.g_PL_7179.get((if (((s_7663.d[30].get() + (i_7664 as f64)) % 3.0) == 0.0) { 2 } else { (if (((s_7663.d[30].get() + (i_7664 as f64)) % 3.0) == 1.0) { 2 } else { 0 }) }));;
                t_7665 = ((s_7663.d[29].get() - 0.2) - ((i_7664 as f64) * 0.55));;
                x_7666 = ((q_7669[2] + vgf(&([4.0, 13.0, -2.0]), ((s_7663.d[30].get() + (i_7664 as f64)) % 3.0))) + (self.g_P_7154.d[2].get() * 6.0));;
                y_7667 = (q_7669[3] + 5.0);;
                u_7668 = m::sqrt(((((51 + (i_7664 * 2)) as f64) - y_7667) / 55.0));;
                if (t_7665 < 0.0) {
                    break 'c1;
                }
                if (t_7665 < u_7668) {
                    y_7667 = (y_7667 + ((55.0 * t_7665) * t_7665));;
                    self.f_px_20_1(x_7666, y_7667, &c_7670, f64::NAN);
                    self.f_px_20_1(x_7666, (y_7667 - 1.0), &self.f_hue_1136(15, 4), f64::NAN);
                } else {
                    t_7665 = (t_7665 - u_7668);;
                    q_2_10417 = (51 + (i_7664 * 2));;
                    if (self.g_G_7141.r().wt_.r().get(((q_2_10417 * 128) + self.f_clamp_2_3(i64f(m::round(x_7666)), 0, 127))) > self.g_P_7154.d[29].get()) {
                        if (t_7665 < 6.0) {
                            self.f_px_20_2(x_7666, q_2_10417, &c_7670, m::min(1.0, (6.0 - t_7665)));
                        }
                        break 'c1;
                    }
                    if (t_7665 < 0.36) {
                        u_2_10427 = (m::sin(((t_7665 / 0.36) * 3.141592653589793)) * 4.0);;
                        y_2_10424 = 0;;
                        'l2: while ((y_2_10424 as f64) < u_2_10427) {
                            self.f_px_20_2(x_7666, (q_2_10417 - y_2_10424), &w_7671, f64::NAN);
                            y_2_10424 = y_2_10424 + 1;
                        }
                        self.f_px_20_1(((x_7666 - 1.0) - (t_7665 * 5.0)), ((q_2_10417 as f64) - (u_2_10427 * 0.6)), &w_7671, f64::NAN);
                        self.f_px_20_1(((x_7666 + 1.0) + (t_7665 * 5.0)), ((q_2_10417 as f64) - (u_2_10427 * 0.6)), &w_7671, f64::NAN);
                    }
                    self.f_ringw_1151_0(x_7666, (51 + (i_7664 * 2)), ((t_7665 - 0.25) / 2.6), &w_7671, 12);
                }
            }
            i_7664 = i_7664 + 1;
        }
        t_3_10421 = s_7663.d[38].get();;
        if (t_3_10421 < 13.0) {
            u_4_10429 = self.f_clamp_2_0((t_3_10421 / 1.7), 0, 1);;
            if (t_3_10421 < 1.7) {
                x_3_10423 = ((72.0 + (5.0 * m::sin((t_3_10421 * 3.0)))) + ((self.g_P_7154.d[2].get() * 7.0) * u_4_10429));;
                y_4_10426 = (21.0 + ((31.0 * u_4_10429) * u_4_10429));;
            } else {
                x_3_10423 = (((72.0 + (5.0 * m::sin(5.1))) + (self.g_P_7154.d[2].get() * 7.0)) + ((t_3_10421 - 1.7) * (2.2 + (self.g_P_7154.d[2].get() * 2.0))));;
                y_4_10426 = (52.0 + (5.0 * self.f_smooth01_150_4(t_3_10421, 2, 9)));;
                if (t_3_10421 < 4.0) {
                    self.f_ringw_1151_1(x_3_10423, y_4_10426, ((t_3_10421 - 1.7) / 2.3), &w_7671, 13);
                }
            }
            n_2_10415 = (9.0 * (1.0 - self.f_smooth01_150_4(t_3_10421, 11, 13)));;
            i_2_10416 = 0;;
            'l3: while ((i_2_10416 as f64) < n_2_10415) {
                'c3: {
                    q_4_10419 = i64f(m::round((y_4_10426 - (if (t_3_10421 < 1.7) { ((m::sin((t_3_10421 * 5.0)) * ((i_2_10416 - 4) as f64)) * 0.6) } else { ((if (i_2_10416 > 6) { 1 } else { 0 }) as f64) }))));;
                    if ((t_3_10421 >= 1.7) && (self.g_G_7141.r().wt_.r().get(((self.f_clamp_2_3(q_4_10419, 0, 63) * 128) + self.f_clamp_2_3(i64f(m::round(((x_3_10423 + (i_2_10416 as f64)) - 4.0))), 0, 127))) > self.g_P_7154.d[29].get())) {
                        break 'c3;
                    }
                    self.f_pq_1135_2(((x_3_10423 + (i_2_10416 as f64)) - 4.0), q_4_10419, 14, (if (i_2_10416 > 6) { 4 } else { 3 }));
                    if (((i32i(i_2_10416) & i32i(1)) != 0) && (i_2_10416 < 8)) {
                        self.f_pq_1135_2(((x_3_10423 + (i_2_10416 as f64)) - 4.0), (q_4_10419 + 1), 14, 1);
                    }
                }
                i_2_10416 = i_2_10416 + 1;
            }
        }
    }

    fn f_steam__1160(&self, k_7632: &R<S8>, s_7633: &R<S5>) {
        let mut x_7634: i64 = 0;
        let mut y_7635: i64 = 0;
        let mut n_7636: f64 = f64::NAN;
        let mut a_7637: f64 = f64::NAN;
        let mut t_7638: i64 = 0;
        let mut c_7639: Arr<f64> = <Arr<f64>>::u();
        t_7638 = i64f(m::floor((s_7633.d[22].get() * 0.8)));
        c_7639 = self.f_mix_4(&self.g_CUR_7156.get(4), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        if (self.g_P_7154.d[17].get() < 0.03) {
            return;
        }
        y_7635 = 34;;
        'l1: while (y_7635 < 56) {
            x_7634 = 40;;
            'l2: while (x_7634 < 112) {
                n_7636 = self.g_G_7141.r().nb_.r().get((((i32i(((y_7635 * 2) + (t_7638 * 2))) & i32i(63)) * 256) + (i32i(((x_7634 + (i32i(y_7635) >> (1 & 31))) - (i32i(t_7638) >> (2 & 31)))) & i32i(255))));;
                a_7637 = ((((self.f_clamp_2_0(((n_7636 - 0.42) * 3.4), 0, 1) * self.f_smooth01_150_1(y_7635, 34, 46)) * (1.0 - self.f_smooth01_150_1(y_7635, 49, 56))) * self.f_smooth01_150_1(x_7634, 40, 56)) * (1.0 - self.f_smooth01_150_1(x_7634, 98, 112)));;
                if (a_7637 > 0.1) {
                    self.f_bl3_618_1((((y_7635 * 128) + x_7634) * 3), &c_7639, (((i64f(m::ceil((a_7637 * 4.0))) as f64) * 0.13) * self.g_P_7154.d[17].get()));
                }
                x_7634 = x_7634 + 1;
            }
            y_7635 = y_7635 + 1;
        }
    }

    fn f_wall_1157(&self, k_7592: &R<S8>, s_7593: &R<S5>) {
        let mut x_7594: i64 = 0;
        let mut y_7595: i64 = 0;
        let mut a_7596: f64 = f64::NAN;
        let mut X_7597: f64 = f64::NAN;
        let mut t_7598: i64 = 0;
        let mut up_7599: f64 = f64::NAN;
        let mut t2_7600: i64 = 0;
        let mut d_7601: f64 = f64::NAN;
        let mut n_7602: f64 = f64::NAN;
        let mut i_7603: i64 = 0;
        let mut c_7604: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut j_7605: i64 = 0;
        let mut b_7607: Ta<f64> = <Ta<f64>>::u();
        let mut e_7608: f64 = f64::NAN;
        let mut j_2_10371: i64 = 0;
        let mut y_2_10372: i64 = 0;
        let mut y_3_10373: i64 = 0;
        let mut n_3_10376: f64 = f64::NAN;
        let mut n_4_10377: f64 = f64::NAN;
        let mut x_3_10379: i64 = 0;
        let mut a_3_10383: f64 = f64::NAN;
        X_7597 = ((-74.0 + (self.f_smooth01_150_4(self.g_P_7154.d[7].get(), 0, 1) * 118.0)) + (9.0 * m::sin(((k_7592.t_.get() * 0.15) + 0.6))));
        t_7598 = i64f(m::floor((s_7593.d[24].get() * 0.5)));
        up_7599 = (s_7593.d[24].get() * 0.1);
        t2_7600 = i64f(m::floor((s_7593.d[24].get() * 0.25)));
        c_7604 = Arr::<Arr<f64>>::of(vec![]);
        b_7607 = self.g_WB_7197.clone();
        if (self.g_P_7154.d[7].get() < 0.01) {
            return;
        }
        j_7605 = 0;;
        'l1: while (j_7605 < 6) {
            let _ = c_7604.clone().push(self.f_mix_4(&self.g_CUR_7156.get(6), &self.g_CUR_7156.get(7), ((j_7605 as f64) / 5.0)));
            j_7605 = j_7605 + 1;
        }
        y_7595 = 0;;
        'l2: while (y_7595 < 62) {
            e_7608 = (((17.0 * m::sin(((1.0 - ((y_7595 as f64) / 60.0)) * 2.2))) - 12.0) + (if (y_7595 > 40) { (9.0 * self.f_smooth01_150_1(y_7595, 40, 56)) } else { 0.0 }));;
            n_7602 = (((y_7595 as f64) * 0.075) + (up_7599 * 0.7));;
            { let t0 = y_7595; let t1 = (((((X_7597 + e_7608) + (self.f_wnoise_616(n_7602, 3.0) * 17.0)) - 8.0) + (m::pow(self.f_wnoise_616((n_7602 * 2.6), 9.0), 1.4) * 9.0)) + ((self.f_wnoise_616((n_7602 * 7.0), 5.0) - 0.5) * 4.0)); b_7607.set(t0, t1); };
            y_7595 = y_7595 + 1;
        }
        y_2_10372 = 0;;
        'l3: while (y_2_10372 < 60) {
            x_7594 = 0;;
            'l4: while (((x_7594 as f64) < b_7607.get(y_2_10372)) && (x_7594 < 128)) {
                d_7601 = (b_7607.get(y_2_10372) - (x_7594 as f64));;
                i_7603 = (((y_2_10372 * 128) + x_7594) * 3);;
                n_3_10376 = ((self.g_G_7141.r().bw_.r().get((((i32i((y_2_10372 + i64f(m::floor((up_7599 * 9.0))))) & i32i(63)) * 256) + (i32i(((x_7594 + 30) - t2_7600)) & i32i(255)))) - (((y_2_10372 - 24) as f64) * 0.022)) + (if (d_7601 < 5.0) { 1.1 } else { (if (d_7601 < 14.0) { 0.4 } else { (-0.1) }) }));;
                j_2_10371 = (if (n_3_10376 > 1.7) { 5 } else { (if (n_3_10376 > 0.75) { 4 } else { (if (n_3_10376 > (-0.25)) { 3 } else { (if (n_3_10376 > (-1.15)) { 2 } else { 1 }) }) }) });;
                if ((d_7601 < 1.4) && (y_2_10372 < 48)) {
                    j_2_10371 = 5;;
                }
                a_7596 = (if (y_2_10372 > 47) { (0.88 - (((y_2_10372 - 47) as f64) * 0.07)) } else { 0.88 });;
                self.f_bl3_618_1(i_7603, &c_7604.get(j_2_10371), a_7596);
                x_7594 = x_7594 + 1;
            }
            y_2_10372 = y_2_10372 + 1;
        }
        y_3_10373 = 0;;
        'l5: while (y_3_10373 < 64) {
            x_3_10379 = 28;;
            'l6: while (x_3_10379 < 128) {
                n_4_10377 = self.g_G_7141.r().ds_.r().get((((i32i(((y_3_10373 * 3) + (i32i(x_3_10379) >> (3 & 31)))) & i32i(63)) * 256) + (i32i((x_3_10379 - (t_7598 * 5))) & i32i(255))));;
                a_3_10383 = ((((n_4_10377 - 0.42) * 3.0) * self.g_P_7154.d[7].get()) * self.f_smooth01_150_1(x_3_10379, 26, 64));;
                if (a_3_10383 > 0.12) {
                    self.f_bl3_618_1((((y_3_10373 * 128) + x_3_10379) * 3), &c_7604.get(3), ((3.min(i64f(m::ceil((a_3_10383 * 3.0)))) as f64) * 0.13));
                }
                x_3_10379 = x_3_10379 + 1;
            }
            y_3_10373 = y_3_10373 + 1;
        }
    }

    fn f_smooth01_150_5(&self, p_1385: i64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 as f64) - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_fogs_1159(&self, k_7616: &R<S8>, s_7617: &R<S5>) {
        let mut x_7618: i64 = 0;
        let mut y_7619: i64 = 0;
        let mut i_7620: i64 = 0;
        let mut z_7621: f64 = f64::NAN;
        let mut a_7622: f64 = f64::NAN;
        let mut n_7623: f64 = f64::NAN;
        let mut f_7624: f64 = f64::NAN;
        let mut c_7625: Arr<f64> = <Arr<f64>>::u();
        let mut d1_7626: i64 = 0;
        let mut d2_7627: i64 = 0;
        let mut lv_7628: f64 = f64::NAN;
        let mut op_7629: f64 = f64::NAN;
        let mut cc_7630: Arr<f64> = <Arr<f64>>::u();
        let mut hi_7631: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_10390: i64 = 0;
        let mut x_3_10392: i64 = 0;
        let mut n_3_10397: f64 = f64::NAN;
        let mut a_2_10399: f64 = f64::NAN;
        let mut a_4_10401: f64 = f64::NAN;
        f_7624 = self.g_P_7154.d[4].get();
        c_7625 = self.g_CUR_7156.get(5);
        d1_7626 = i64f(m::floor((s_7617.d[22].get() * 0.55)));
        d2_7627 = i64f(m::floor((s_7617.d[22].get() * 0.3)));
        hi_7631 = self.f_mix_4(&self.g_CUR_7156.get(5), &self.g_CUR_7156.get(4), 0.5);
        y_7619 = 18;;
        'l1: while (y_7619 < 64) {
            x_7618 = 0;;
            'l2: while (x_7618 < 128) {
                'c2: {
                    i_7620 = ((y_7619 * 128) + x_7618);;
                    z_7621 = (if (self.g_G_7141.r().wt_.r().get(i_7620) <= self.g_P_7154.d[29].get()) { 0.42 } else { self.g_G_7141.r().z_.r().get(i_7620) });;
                    lv_7628 = (((33.5 + (2.4 * m::sin((((x_7618 as f64) * 0.07) + (s_7617.d[22].get() * 0.035))))) + (1.6 * m::sin((((x_7618 as f64) * 0.19) - (s_7617.d[22].get() * 0.05))))) + ((if (x_7618 > 90) { 6 } else { 0 }) as f64));;
                    n_7623 = (self.g_G_7141.r().nb_.r().get((((i32i(((y_7619 * 2) + 5)) & i32i(63)) * 256) + (i32i((x_7618 + d1_7626)) & i32i(255)))) - 0.47);;
                    op_7629 = self.f_smooth01_150_5(y_7619, (lv_7628 - 3.0), (lv_7628 + 6.0));;
                    if (y_7619 > 50) {
                        op_7629 = (op_7629 * (1.0 - (((y_7619 - 50) as f64) * 0.045)));;
                    }
                    a_7622 = (((op_7629 * (0.35 + (0.75 * z_7621))) + ((n_7623 * 1.5) * op_7629)) + (if (z_7621 > 0.7) { 0.22 } else { 0.0 }));;
                    a_2_10399 = (((i64f(m::ceil((self.f_clamp_2_0(a_7622, 0, 1) * 7.0))) as f64) / 7.0) * f_7624);;
                    if (a_2_10399 <= 0.0) {
                        break 'c2;
                    }
                    cc_7630 = (if (((y_7619 as f64) < (lv_7628 + 1.0)) && (n_7623 > (-0.05))) { hi_7631.clone() } else { c_7625.clone() });;
                    self.f_bl3_618_1((i_7620 * 3), &cc_7630, (a_2_10399 * 0.92));
                }
                x_7618 = x_7618 + 1;
            }
            y_7619 = y_7619 + 1;
        }
        y_2_10390 = 40;;
        'l3: while (y_2_10390 < 56) {
            x_3_10392 = 0;;
            'l4: while (x_3_10392 < 128) {
                n_3_10397 = self.g_G_7141.r().st_.r().get((((i32i(((y_2_10390 * 2) + 9)) & i32i(63)) * 256) + (i32i((x_3_10392 - (d2_7627 * 2))) & i32i(255))));;
                a_4_10401 = ((self.f_clamp_2_0(((n_3_10397 - 0.5) * 4.0), 0, 1) * (1.0 - (((y_2_10390 - 47).abs() as f64) / 9.0))) * f_7624);;
                if (a_4_10401 > 0.1) {
                    self.f_bl3_618_1((((y_2_10390 * 128) + x_3_10392) * 3), &hi_7631, ((i64f(m::ceil((a_4_10401 * 3.0))) as f64) * 0.2));
                }
                x_3_10392 = x_3_10392 + 1;
            }
            y_2_10390 = y_2_10390 + 1;
        }
    }

    fn f_reeds_1162(&self, s_7647: &R<S5>) {
        let mut i_7648: i64 = 0;
        let mut j_7649: i64 = 0;
        let mut x_7650: f64 = f64::NAN;
        let mut y_7651: f64 = f64::NAN;
        let mut h_7652: f64 = f64::NAN;
        let mut l_7653: f64 = f64::NAN;
        let mut sn_7654: bool = false;
        let mut b_7655: f64 = f64::NAN;
        l_7653 = (self.g_P_7154.d[2].get() * (0.5 + (0.6 * self.f_gust_1128(&s_7647, 112.0))));
        sn_7654 = (((self.g_P_7154.d[26].get() > 0.45) || (self.g_P_7154.d[28].get() > 0.5)) || (self.g_P_7154.d[27].get() > 0.5));
        i_7648 = 0;;
        'l1: while (i_7648 < 10) {
            x_7650 = ((109.0 + ((i_7648 as f64) * 1.7)) + (self.f_hsh_615_1(i_7648) * 2.0));;
            h_7652 = (5.0 + ((6.5 * self.f_hsh_615_0(((i_7648 as f64) * 2.3))) * m::sin(((((i_7648 + 3) as f64) / 13.0) * 3.141592653589793))));;
            b_7655 = ((((self.f_hsh_615_0(((i_7648 as f64) * 7.1)) - 0.5) * 0.6) + (l_7653 * 1.1)) + (0.1 * m::sin(((s_7647.d[5].get() * 1.1) + ((i_7648 as f64) * 0.6)))));;
            j_7649 = 0;;
            'l2: while ((j_7649 as f64) < h_7652) {
                y_7651 = (63.5 - (j_7649 as f64));;
                self.f_pq_1135_1((x_7650 + ((((b_7655 * (j_7649 as f64)) * (j_7649 as f64)) / h_7652) * 0.75)), y_7651, 7, (if ((j_7649 as f64) > (h_7652 - 2.0)) { 5 } else { (if (j_7649 < 2) { 1 } else { ((i_7648 % 3) + 1) }) }));
                j_7649 = j_7649 + 1;
            }
            if (sn_7654 && ((i32i(i_7648) & i32i(1)) != 0)) {
                self.f_pq_1135_1((x_7650 + ((b_7655 * h_7652) * 0.75)), (63.0 - h_7652), 9, 5);
            } else {
                if ((i_7648 % 4) == 1) {
                    self.f_pq_1135_1((x_7650 + ((b_7655 * h_7652) * 0.75)), (63.0 - h_7652), 13, 3);
                    self.f_pq_1135_1((x_7650 + ((b_7655 * h_7652) * 0.75)), (62.0 - h_7652), 13, 4);
                }
            }
            i_7648 = i_7648 + 1;
        }
    }

    fn f_chaff_1168(&self, k_7708: &R<S8>, s_7709: &R<S5>) {
        let mut i_7710: i64 = 0;
        let mut n_7711: f64 = f64::NAN;
        let mut x_7712: f64 = f64::NAN;
        let mut y_7713: f64 = f64::NAN;
        let mut a_7714: f64 = f64::NAN;
        a_7714 = self.f_clamp_2_0(((self.g_P_7154.d[2].get() - 0.35) * 1.5), 0, 1);
        if (a_7714 < 0.05) {
            return;
        }
        i_7710 = 0;;
        'l1: while (i_7710 < 9) {
            'c1: {
                if (((i_7710 as f64) / 9.0) > a_7714) {
                    break 'c1;
                }
                n_7711 = self.f_m1_619_0(((k_7708.t_.get() * (0.2 + (0.05 * self.f_hsh_615_0(((i_7710 as f64) * 3.1))))) + self.f_hsh_615_0(((i_7710 as f64) * 5.7))), 1);;
                x_7712 = (-6.0 + (n_7711 * 142.0));;
                y_7713 = ((26.0 + (30.0 * self.f_hsh_615_0(((i_7710 as f64) * 8.3)))) + (4.0 * m::sin(((n_7711 * 11.0) + (i_7710 as f64)))));;
                self.f_pq_1135_1(x_7712, y_7713, (if ((i_7710 % 3) != 0) { 14 } else { 13 }), 4);
                self.f_pq_1135_1((x_7712 + 1.0), (y_7713 + ((i32i(i64f(m::floor(((k_7708.t_.get() * 3.0) + (i_7710 as f64))))) & i32i(1)) as f64)), (if ((i_7710 % 3) != 0) { 14 } else { 13 }), 4);
                if ((i_7710 % 2) != 0) {
                    self.f_pq_1135_1((x_7712 + 2.0), (y_7713 + ((i32i(i64f(m::floor(((k_7708.t_.get() * 3.0) + (i_7710 as f64))))) & i32i(1)) as f64)), (if ((i_7710 % 3) != 0) { 14 } else { 13 }), 3);
                }
            }
            i_7710 = i_7710 + 1;
        }
    }

    fn f_kind_1166(&self, r_7682: f64, rn_7683: f64, hl_7684: f64, st_7685: f64, fk_7686: f64) -> i64 {
        return (if (r_7682 < (rn_7683 * 0.95)) { 0 } else { (if (r_7682 < (hl_7684 * 0.27)) { 1 } else { (if (r_7682 < (st_7685 * 0.45)) { 2 } else { (if (r_7682 < (fk_7686 * 0.4)) { 3 } else { (-1) }) }) }) });
    }

    fn f_sky__1167(&self, k_7687: &R<S8>, s_7688: &R<S5>) {
        let mut R_7689: Arr<R<S12>> = <Arr<R<S12>>>::u();
        let mut i_7690: i64 = 0;
        let mut q_7691: R<S12> = <R<S12>>::u();
        let mut a_7692: f64 = f64::NAN;
        let mut dt_7693: f64 = f64::NAN;
        let mut x_7694: i64 = 0;
        let mut y_7695: f64 = f64::NAN;
        let mut n_7696: f64 = f64::NAN;
        let mut sl_7697: f64 = f64::NAN;
        let mut big_7698: f64 = f64::NAN;
        let mut rn_7699: f64 = f64::NAN;
        let mut hl_7700: f64 = f64::NAN;
        let mut st_7701: f64 = f64::NAN;
        let mut fk_7702: f64 = f64::NAN;
        let mut l_7703: f64 = f64::NAN;
        let mut cr_7704: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7705: Arr<f64> = <Arr<f64>>::u();
        let mut rp_7706: Arr<f64> = <Arr<f64>>::u();
        let mut wtr_7707: bool = false;
        let mut i_2_10435: i64 = 0;
        let mut i_4_10437: i64 = 0;
        let mut i_5_10438: i64 = 0;
        let mut a_3_10441: i64 = 0;
        let mut a_4_10442: f64 = f64::NAN;
        let mut x_2_10443: f64 = f64::NAN;
        let mut x_4_10445: f64 = f64::NAN;
        let mut x_5_10446: f64 = f64::NAN;
        let mut y_3_10448: f64 = f64::NAN;
        let mut y_4_10449: i64 = 0;
        let mut y_5_10450: i64 = 0;
        let mut n_3_10452: f64 = f64::NAN;
        let mut l_3_10455: f64 = f64::NAN;
        if false {
            return;
        }
        R_7689 = s_7688.rn_.get();
        dt_7693 = k_7687.dt_.get();
        sl_7697 = ((self.g_P_7154.d[2].get() * 0.55) + 0.04);
        big_7698 = self.f_clamp_2_0(((self.g_P_7154.d[11].get() - 0.5) * 2.0), 0, 1);
        rn_7699 = self.f_clamp_2_0(((self.g_P_7154.d[11].get() - 0.1) * 1.2), 0, 1);
        hl_7700 = self.f_clamp_2_0(((self.g_P_7154.d[12].get() - 0.25) * 1.35), 0, 1);
        st_7701 = self.f_clamp_2_0(((self.g_P_7154.d[13].get() - 0.25) * 1.35), 0, 1);
        fk_7702 = self.f_clamp_2_0(((self.g_P_7154.d[14].get() - 0.25) * 1.35), 0, 1);
        if !R_7689.clone().some() {
            R_7689 = {  let t0 = Arr::<R<S12>>::of(vec![]); s_7688.rn_.set(t0.clone()); t0 };;
            i_7690 = 0;;
            'l1: while (i_7690 < 170) {
                let _ = R_7689.clone().push({ let t1: f64 = ((self.f_hsh_615_0(((i_7690 as f64) * 3.3)) * 170.0) - 40.0); let t2: f64 = ((self.f_hsh_615_0(((i_7690 as f64) * 5.1)) * 70.0) + 1e-9); let t3: f64 = self.f_hsh_615_0(((i_7690 as f64) * 1.9)); let t4: f64 = -1.0; let t5: f64 = 1e-9; let t6: f64 = (44.5 + (self.f_hsh_615_0(((i_7690 as f64) * 9.7)) * 19.0)); R::new(S12 { x_: Cell::new(t1), y_: Cell::new(t2), r_: Cell::new(t3), k_: Cell::new(t4), b_: Cell::new(t5), g_: Cell::new(t6) }) });
                i_7690 = i_7690 + 1;
            }
            i_2_10435 = 0;;
            'l2: while (i_2_10435 < 170) {
                { let t7 = R_7689.get(i_2_10435); let t8 = (self.f_kind_1166(R_7689.at(i_2_10435).r_.get(), rn_7699, hl_7700, st_7701, fk_7702) as f64); t7.k_.set(t8); };
                i_2_10435 = i_2_10435 + 1;
            }
        }
        if (((((rn_7699 + hl_7700) + st_7701) + fk_7702) < 0.005) && (s_7688.d[39].get() > 4.0)) {
            return;
        }
        s_7688.d[39].set((if ((((rn_7699 + hl_7700) + st_7701) + fk_7702) < 0.005) { ({ let t9 = s_7688.d[39].get(); if tr(t9) { t9 } else { 0.0 } } + dt_7693) } else { 0.0 }));;
        cr_7704 = self.f_mix_4(&self.f_hue_1136(16, 4), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.3);
        cs_7705 = self.f_hue_1136(9, 5);
        rp_7706 = self.f_hue_1136(12, 5);
        i_4_10437 = 0;;
        'l3: while (i_4_10437 < 170) {
            'c3: {
                q_7691 = R_7689.get(i_4_10437);;
                if (q_7691.b_.get() > 0.001) {
                    {  let t10 = q_7691.b_.get(); let t11 = (t10 + dt_7693); q_7691.b_.set(t11);  };
                    a_7692 = (q_7691.b_.get() / 0.55);;
                    if (a_7692 > 1.0) {
                        q_7691.b_.set(1e-9);;
                        {  let t12 = (-3.0 - (16.0 * self.f_hsh_615_0((((i_4_10437 as f64) * 2.9) + k_7687.t_.get())))); q_7691.y_.set(t12); };
                        {  let t13 = ((self.f_hsh_615_0((((i_4_10437 as f64) * 3.3) + k_7687.t_.get())) * 150.0) - 14.0); q_7691.x_.set(t13); };
                        {  let t14 = (self.f_kind_1166(q_7691.r_.get(), rn_7699, hl_7700, st_7701, fk_7702) as f64); q_7691.k_.set(t14); };
                    } else {
                        x_7694 = self.f_clamp_2_3(i64f(m::floor(q_7691.x_.get())), 0, 127);;
                        if (self.g_G_7141.r().wt_.r().get((((i32f(q_7691.g_.get()) | i32i(0)) * 128) + x_7694)) <= self.g_P_7154.d[29].get()) {
                            self.f_splash_1152(q_7691.x_.get(), q_7691.g_.get(), a_7692, 4, &cs_7705);
                        } else {
                            x_2_10443 = (q_7691.x_.get() + (((self.f_hsh_615_1(i_4_10437) - 0.5) * 10.0) * a_7692));;
                            y_7695 = (q_7691.g_.get() - (6.0 * m::sin((a_7692 * 3.141592653589793))));;
                            self.f_px_20_1(x_2_10443, y_7695, &cs_7705, f64::NAN);
                            self.f_px_20_1((x_2_10443 + 1.0), y_7695, &cs_7705, f64::NAN);
                        }
                    }
                    break 'c3;
                }
                n_7696 = q_7691.k_.get();;
                if (n_7696 < 0.0) {
                    {  let t15 = q_7691.y_.get(); let t16 = (t15 + (dt_7693 * 60.0)); q_7691.y_.set(t16);  };
                    if (q_7691.y_.get() > 64.0) {
                        {  let t17 = (-3.0 - (20.0 * self.f_hsh_615_0(((i_4_10437 as f64) * 2.2)))); q_7691.y_.set(t17); };
                        {  let t18 = (self.f_kind_1166(q_7691.r_.get(), rn_7699, hl_7700, st_7701, fk_7702) as f64); q_7691.k_.set(t18); };
                        {  let t19 = (((self.f_hsh_615_0((((i_4_10437 as f64) * 3.3) + k_7687.t_.get())) * (150.0 + (40.0 * sl_7697))) - 14.0) - (40.0 * sl_7697)); q_7691.x_.set(t19); };
                    }
                    break 'c3;
                }
                {  let t20 = q_7691.y_.get(); let t21 = (t20 + (dt_7693 * (if (n_7696 == 0.0) { ((64.0 + (26.0 * q_7691.r_.get())) + (14.0 * big_7698)) } else { (if (n_7696 == 1.0) { 62.0 } else { (if (n_7696 == 2.0) { (34.0 + (12.0 * self.f_hsh_615_0(((i_4_10437 as f64) * 1.3)))) } else { (7.0 + (5.0 * self.f_hsh_615_0(((i_4_10437 as f64) * 1.3)))) }) }) }))); q_7691.y_.set(t21);  };
                {  let t22 = q_7691.x_.get(); let t23 = (t22 + ((dt_7693 * (if (n_7696 == 0.0) { 70.0 } else { (if (n_7696 == 1.0) { 12.0 } else { (if (n_7696 == 2.0) { 16.0 } else { (7.0 + (20.0 * self.g_P_7154.d[2].get())) }) }) })) * (sl_7697 + (if (n_7696 == 3.0) { 0.1 } else { 0.0 })))); q_7691.x_.set(t23);  };
                x_4_10445 = q_7691.x_.get();;
                y_3_10448 = q_7691.y_.get();;
                if ((y_3_10448 > q_7691.g_.get()) || (y_3_10448 > 64.0)) {
                    if ((n_7696 == 1.0) && (y_3_10448 <= 66.0)) {
                        q_7691.b_.set(0.01);;
                        break 'c3;
                    }
                    if (n_7696 == 0.0) {
                        wtr_7707 = (((x_4_10445 > 0.0) && (x_4_10445 < 127.0)) && (self.g_G_7141.r().wt_.r().get((((i32f(q_7691.g_.get()) | i32i(0)) * 128) + (i32f(x_4_10445) | i32i(0)))) <= self.g_P_7154.d[29].get()));;
                        if (wtr_7707 || ((i32i(i_4_10437) & i32i(1)) != 0)) {
                            self.f_px_20_1((x_4_10445 - 1.0), q_7691.g_.get(), &rp_7706, 0.8);
                            self.f_px_20_1((x_4_10445 + 1.0), q_7691.g_.get(), &rp_7706, 0.8);
                            if (big_7698 > 0.5) {
                                self.f_px_20_1(x_4_10445, (q_7691.g_.get() - 1.0), &rp_7706, 0.8);
                            }
                        }
                    }
                    q_7691.y_.set(-3.0);;
                    {  let t24 = (((self.f_hsh_615_0((((i_4_10437 as f64) * 3.3) + k_7687.t_.get())) * (150.0 + (60.0 * sl_7697))) - 14.0) - (60.0 * sl_7697)); q_7691.x_.set(t24); };
                    {  let t25 = (self.f_kind_1166(q_7691.r_.get(), rn_7699, hl_7700, st_7701, fk_7702) as f64); q_7691.k_.set(t25); };
                    break 'c3;
                }
                if (n_7696 == 0.0) {
                    l_7703 = (3.0 + (3.0 * big_7698));;
                    a_3_10441 = 0;;
                    'l4: while ((a_3_10441 as f64) < l_7703) {
                        self.f_px_20_1((x_4_10445 - (((a_3_10441 as f64) * sl_7697) * 0.9)), (y_3_10448 - (a_3_10441 as f64)), &cr_7704, ((0.62 + (0.2 * big_7698)) * (1.0 - (((a_3_10441 as f64) / l_7703) * 0.6))));
                        a_3_10441 = a_3_10441 + 1;
                    }
                } else {
                    if (n_7696 == 1.0) {
                        self.f_px_20_1(x_4_10445, y_3_10448, &cs_7705, f64::NAN);
                        self.f_px_20_1((x_4_10445 + 1.0), y_3_10448, &cs_7705, f64::NAN);
                        self.f_px_20_1(x_4_10445, (y_3_10448 + 1.0), &cs_7705, f64::NAN);
                        self.f_px_20_1((x_4_10445 + 1.0), (y_3_10448 + 1.0), &cs_7705, 0.8);
                    } else {
                        if (n_7696 == 2.0) {
                            self.f_px_20_1(x_4_10445, y_3_10448, &cs_7705, f64::NAN);
                            self.f_px_20_1((x_4_10445 - 0.3), (y_3_10448 - 1.0), &(if ((i_4_10437 % 3) != 0) { cr_7704.clone() } else { cs_7705.clone() }), 0.75);
                            if ((i_4_10437 % 3) == 0) {
                                self.f_px_20_1((x_4_10445 + 1.0), y_3_10448, &cs_7705, 0.8);
                            }
                        } else {
                            x_4_10445 = (x_4_10445 + (m::sin(((k_7687.t_.get() * 0.9) + (i_4_10437 as f64))) * 2.0));;
                            self.f_px_20_1(x_4_10445, y_3_10448, &cs_7705, f64::NAN);
                            if ((i_4_10437 % 3) == 0) {
                                self.f_px_20_1((x_4_10445 + 1.0), y_3_10448, &cs_7705, 0.9);
                                self.f_px_20_1(x_4_10445, (y_3_10448 + 1.0), &cs_7705, 0.9);
                            }
                        }
                    }
                }
            }
            i_4_10437 = i_4_10437 + 1;
        }
        a_4_10442 = m::max(m::max(rn_7699, (hl_7700 * 0.6)), (st_7701 * 0.6));;
        if (a_4_10442 > 0.03) {
            i_5_10438 = 0;;
            'l5: while (i_5_10438 < 34) {
                'c5: {
                    if (self.f_hsh_615_0(((i_5_10438 as f64) * 6.1)) > a_4_10442) {
                        break 'c5;
                    }
                    n_3_10452 = ((k_7687.t_.get() * (1.1 + (0.4 * self.f_hsh_615_0(((i_5_10438 as f64) * 2.7))))) + self.f_hsh_615_0(((i_5_10438 as f64) * 9.1)));;
                    y_4_10449 = i64f(m::floor(n_3_10452));;
                    n_3_10452 = (n_3_10452 - (y_4_10449 as f64));;
                    x_5_10446 = (40.0 + (self.f_hsh_615_0((((y_4_10449 as f64) * 1.7) + ((i_5_10438 as f64) * 11.3))) * 78.0));;
                    y_5_10450 = i64f(m::floor((47.0 + (self.f_hsh_615_0((((y_4_10449 as f64) * 3.1) + ((i_5_10438 as f64) * 7.9))) * 13.0))));;
                    if (self.g_G_7141.r().wt_.r().get(((y_5_10450 * 128) + (i32f(x_5_10446) | i32i(0)))) > self.g_P_7154.d[29].get()) {
                        break 'c5;
                    }
                    l_3_10455 = (0.6 + (n_3_10452 * 3.0));;
                    a_4_10442 = ((1.0 - n_3_10452) * 0.75);;
                    self.f_px_20_2((x_5_10446 - l_3_10455), y_5_10450, &rp_7706, a_4_10442);
                    self.f_px_20_2((x_5_10446 + l_3_10455), y_5_10450, &rp_7706, a_4_10442);
                    if (n_3_10452 > 0.25) {
                        self.f_px_20_2(((x_5_10446 - l_3_10455) + 1.0), (y_5_10450 + 1), &rp_7706, (a_4_10442 * 0.7));
                        self.f_px_20_2(((x_5_10446 + l_3_10455) - 1.0), (y_5_10450 + 1), &rp_7706, (a_4_10442 * 0.7));
                        if (n_3_10452 > 0.6) {
                            self.f_px_20_2(x_5_10446, (y_5_10450 + 1), &rp_7706, (a_4_10442 * 0.6));
                        }
                    }
                }
                i_5_10438 = i_5_10438 + 1;
            }
        }
    }

    fn f_anon_1169(&self, c_7715: &R<S6>, o_7716: &R<S0>) {
        let mut k_7717: R<S8> = <R<S8>>::u();
        let mut s_7718: R<S5> = <R<S5>>::u();
        let mut F_7719: R<S9> = <R<S9>>::u();
        let mut n_7720: i64 = 0;
        k_7717 = self.f_wk_88(&c_7715, &o_7716);
        s_7718 = { let t0 = c_7715.st_.r().oas_.get(); if t0.some() { t0 } else { { let t1 = c_7715.st_.get(); let t2 = R::new(S5 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), p_: JC::new(<Arr<f64>>::u()), rp_: JC::new(<Arr<f64>>::u()), sm_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Ta<f64>>::u()), hw_: JC::new(<Arr<f64>>::u()), g_: JC::new(<Ta<f64>>::u()), sc_: Cell::new(Sym(0)), sf_: JC::new(<R<S11>>::u()), rn_: JC::new(<Arr<R<S12>>>::u()) }); t1.oas_.set(t2.clone()); t2 } } };
        if !self.g_G_7141.get().some() {
            self.f_build_1121();
        }
        k_7717.s_.set(s_7718.clone());;
        let _ = self.f_state_1130(&k_7717, &s_7718, &o_7716);
        self.f_events_1163(&k_7717, &s_7718);
        if !s_7718.sf_.get().some() {
            {  let t3 = self.f_make_595(&R::new(S22 { id_: Cell::new(Sym(141)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(0.0), y1_: Cell::new(32.0), top_: Cell::new(1.0), base_: Cell::new(20.0), ground_: Cell::new(31.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([4.0, 58.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(142)) })); s_7718.sf_.set(t3); };
        }
        let _ = self.f_step_599(&s_7718.sf_.get(), self.f_wt_1129(&s_7718, Sym(145)), k_7717.t_.get());
        F_7719 = R::new(S9 { a_: Cell::new((s_7718.sf_.r().flash_.get() * 0.8)) });;
        if (F_7719.a_.get() < 0.02) {
            F_7719.a_.set(0.0);;
        }
        self.f_pals_1132(F_7719.a_.get(), &s_7718.wt_.get());
        self.f_heaven_1137(&k_7717, &s_7718, &F_7719);
        self.f_land_1139(&s_7718);
        self.f_slab_1155(&s_7718);
        self.f_smoke_1153(&k_7717, &s_7718);
        self.f_devil_1156(&k_7717, &s_7718);
        self.f_nets_1140(&k_7717, &s_7718);
        self.f_falls_1142(&s_7718);
        self.f_rocks_1165(&k_7717, &s_7718);
        if (s_7718.d[25].get() >= 0.0) {
            {  let t4 = s_7718.d[25].get(); let t5 = (t4 + k_7717.dt_.get()); s_7718.d[25].set(t5);  };
            if (s_7718.d[25].get() > 85.0) {
                s_7718.d[25].set(-1.0);;
            }
        }
        {  let t6 = self.f_clamp_2_0((s_7718.d[26].get() + (if ((s_7718.d[25].get() > 6.0) && (s_7718.d[17].get() == 0.0)) { (k_7717.dt_.get() / 7.0) } else { ((-k_7717.dt_.get()) / 12.0) })), 0, 1); s_7718.d[26].set(t6); };
        self.f_bow_1161(&s_7718, (self.f_smooth01_150_4(s_7718.d[26].get(), 0, 1) * self.g_HW_7157.r().get(0)));
        self.f_shadows_1158(&k_7717);
        self.f_mirror_1148();
        n_7720 = 0;
        'l1: while (n_7720 < 3) {
            self.f_palm_1143(&k_7717, &s_7718, self.g_PL_7179.get(n_7720), n_7720);
            n_7720 = n_7720 + 1;
        }
        self.f_wadi_1150(&s_7718);
        self.f_pool_1149(&s_7718);
        self.f_ribbons_1154(&s_7718);
        self.f_dates_1164(&k_7717, &s_7718);
        self.f_steam__1160(&k_7717, &s_7718);
        self.f_wall_1157(&k_7717, &s_7718);
        if (self.g_P_7154.d[4].get() > 0.02) {
            self.f_fogs_1159(&k_7717, &s_7718);
        }
        self.f_reeds_1162(&s_7718);
        self.f_chaff_1168(&k_7717, &s_7718);
        self.f_sky__1167(&k_7717, &s_7718);
    }

    fn f___frame_1171(&self, op_7722: f64, t_7723: f64, dt_7724: f64, tod_7725: Sym, wx_7726: Sym, wind_7727: f64, page_7728: Sym, haze_7729: f64, lights_7730: bool, k_7731: f64, tt_7732: f64, p_7733: f64) {
        let mut o_7734: R<S0> = <R<S0>>::u();
        if (op_7722 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), oas_: JC::new(<R<S5>>::u()) }));;
            return;
        }
        o_7734 = R::new(S0 { tod_: Cell::new(tod_7725), wx_: Cell::new(wx_7726), wind_: Cell::new(wind_7727), haze_: Cell::new(haze_7729), lights_: Cell::new(lights_7730), future_: Cell::new(wx_7726), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7728) });
        self.g___c_308.t_.set(t_7723);;
        self.g___c_308.dt_.set(dt_7724);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1169(&self.g___c_308, &o_7734);
        self.f_noClip_19();
    }

    fn f_wfbm_617(&self, x_4055: f64, y_4056: f64) -> f64 {
        return (((self.f_wnoise_616(x_4055, y_4056) * 0.55) + (self.f_wnoise_616(((x_4055 * 2.1) + 5.2), ((y_4056 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_616(((x_4055 * 4.3) + 9.1), ((y_4056 * 4.3) + 3.7)) * 0.15));
    }

    fn f_anon_1123(&self, p_7262: f64, q_7263: f64) -> f64 {
        return ((self.f_wnoise_616(p_7262, q_7263) * 0.62) + (self.f_wnoise_616(((p_7262 * 2.1) + 4.3), ((q_7263 * 2.1) + 1.7)) * 0.38));
    }

    fn call0(&self, f_: u16, a0_: f64, a1_: f64) -> f64 {
        match f_ {
            617 => self.f_wfbm_617(a0_, a1_),
            1123 => self.f_anon_1123(a0_, a1_),
            _ => undef_fn(f_),
        }
    }
}
