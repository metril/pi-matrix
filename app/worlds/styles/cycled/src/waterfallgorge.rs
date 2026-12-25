// Converted from the JS world "waterfallgorge" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("waterfallgorge.bin");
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
    wfg_: JC<R<S5>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), wfg_: Ld::ld(r) } } }
pub struct S4 {
    act_: Cell<f64>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { act_: Ld::ld(r) } } }
pub struct S5 {
    /// el bx by wind dr sw fl acc smt lx ly sa rot cr hot tw g0 hr ka gt ft wp mt dd bow bi et en sg lg rk bd sf ib sd dfa
    d: [Cell<f64>; 36],
    x: Extra<f64>,
    p_: JC<Arr<f64>>,
    rp_: JC<Arr<f64>>,
    sm_: JC<Arr<f64>>,
    wt_: JC<Ta<f64>>,
    hw_: JC<Arr<f64>>,
    g_: JC<Ta<f64>>,
    sc_: Cell<Sym>,
    ev_: JC<R<S11>>,
    sfr_: JC<R<S12>>,
    rn_: JC<Arr<R<S13>>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), p_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), wt_: Ld::ld(r), hw_: Ld::ld(r), g_: Ld::ld(r), sc_: Ld::ld(r), ev_: Ld::ld(r), sfr_: Ld::ld(r), rn_: Ld::ld(r) } } }
static K_S5: [Sym; 36] = [Sym(206), Sym(207), Sym(208), Sym(209), Sym(210), Sym(211), Sym(188), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216), Sym(217), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(139), Sym(195), Sym(197), Sym(138), Sym(196), Sym(198), Sym(199), Sym(233)];
#[inline] fn K_S5_(k: Sym) -> Option<usize> { match k.0 { 206 => Some(0), 207 => Some(1), 208 => Some(2), 209 => Some(3), 210 => Some(4), 211 => Some(5), 188 => Some(6), 212 => Some(7), 213 => Some(8), 214 => Some(9), 215 => Some(10), 216 => Some(11), 217 => Some(12), 218 => Some(13), 219 => Some(14), 220 => Some(15), 221 => Some(16), 222 => Some(17), 223 => Some(18), 224 => Some(19), 225 => Some(20), 226 => Some(21), 227 => Some(22), 228 => Some(23), 229 => Some(24), 230 => Some(25), 231 => Some(26), 232 => Some(27), 139 => Some(28), 195 => Some(29), 197 => Some(30), 138 => Some(31), 196 => Some(32), 198 => Some(33), 199 => Some(34), 233 => Some(35), _ => None } }
impl S5 {
    fn dg(&self, k: Sym) -> f64 { match K_S5_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S5_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S6 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S29>>,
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
    n_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { a_: Ld::ld(r), n_: Ld::ld(r) } } }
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
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 {  } } }
pub struct S12 {
    m_: JC<R<S25>>,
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
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S13 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    r_: Cell<f64>,
    k_: Cell<f64>,
    b_: Cell<f64>,
    g_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), k_: Ld::ld(r), b_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S14 {
    /// day dusk night
    d: [JC<R<S10>>; 3],
    x: Extra<R<S10>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 3] = [Sym(234), Sym(235), Sym(236)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 234 => Some(0), 235 => Some(1), 236 => Some(2), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> R<S10> { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S10>) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S16 {
    t_: Cell<f64>,
    e_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { t_: Ld::ld(r), e_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r) } } }
pub struct S17 {
    m_: JC<Ta<u8>>,
    sh_: JC<Ta<u8>>,
    z_: JC<Ta<f32>>,
    sn_: JC<Ta<f32>>,
    sl_: JC<Ta<f32>>,
    ha_: JC<Ta<f32>>,
    fl_: JC<Ta<f32>>,
    L_: JC<Arr<Ta<u8>>>,
    pb_: JC<Ta<f32>>,
    pa_: JC<Ta<f32>>,
    pp_: JC<Ta<f32>>,
    ip_: JC<Ta<f32>>,
    ik_: JC<Ta<u8>>,
    nb_: JC<Ta<f32>>,
    st_: JC<Ta<f32>>,
    tx_: JC<Ta<f32>>,
    ed_: JC<Ta<u8>>,
    hn_: JC<Ta<u8>>,
    ft_: JC<Ta<f32>>,
    fq_: JC<Ta<f32>>,
    fc_: JC<Ta<u8>>,
    fb_: JC<Ta<f32>>,
    fi_: JC<Ta<f32>>,
    fs_: JC<Ta<u8>>,
    af_: JC<Arr<[f64; 4]>>,
    rb_: JC<Arr<[f64; 5]>>,
    surf_: JC<Ta<f32>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { m_: Ld::ld(r), sh_: Ld::ld(r), z_: Ld::ld(r), sn_: Ld::ld(r), sl_: Ld::ld(r), ha_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), pb_: Ld::ld(r), pa_: Ld::ld(r), pp_: Ld::ld(r), ip_: Ld::ld(r), ik_: Ld::ld(r), nb_: Ld::ld(r), st_: Ld::ld(r), tx_: Ld::ld(r), ed_: Ld::ld(r), hn_: Ld::ld(r), ft_: Ld::ld(r), fq_: Ld::ld(r), fc_: Ld::ld(r), fb_: Ld::ld(r), fi_: Ld::ld(r), fs_: Ld::ld(r), af_: Ld::ld(r), rb_: Ld::ld(r), surf_: Ld::ld(r) } } }
pub struct S18 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S20>>; 12],
    x: Extra<R<S20>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(147), Sym(132), Sym(137), Sym(171), Sym(172), Sym(131), Sym(145), Sym(130)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 147 => Some(4), 132 => Some(5), 137 => Some(6), 171 => Some(7), 172 => Some(8), 131 => Some(9), 145 => Some(10), 130 => Some(11), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> R<S20> { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S20>) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    /// day dusk night
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 3] = [Sym(234), Sym(235), Sym(236)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 234 => Some(0), 235 => Some(1), 236 => Some(2), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> f64 { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    /// v bl ff mu oc ms gw lu rn fl hz sp th su fk sn ice st sl hl ha fg sh
    d: [Cell<f64>; 23],
    x: Extra<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 23] = [Sym(120), Sym(173), Sym(176), Sym(174), Sym(179), Sym(180), Sym(183), Sym(182), Sym(190), Sym(188), Sym(178), Sym(194), Sym(181), Sym(184), Sym(193), Sym(185), Sym(175), Sym(192), Sym(187), Sym(191), Sym(186), Sym(177), Sym(189)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 120 => Some(0), 173 => Some(1), 176 => Some(2), 174 => Some(3), 179 => Some(4), 180 => Some(5), 183 => Some(6), 182 => Some(7), 190 => Some(8), 188 => Some(9), 178 => Some(10), 194 => Some(11), 181 => Some(12), 184 => Some(13), 193 => Some(14), 185 => Some(15), 175 => Some(16), 192 => Some(17), 187 => Some(18), 191 => Some(19), 186 => Some(20), 177 => Some(21), 189 => Some(22), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> f64 { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    /// ice sp v bl ms su hz lu gw mu oc fg th sn sl ha fl rn ff sh hl st fk
    d: [Cell<f64>; 23],
    x: Extra<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 23] = [Sym(175), Sym(194), Sym(120), Sym(173), Sym(180), Sym(184), Sym(178), Sym(182), Sym(183), Sym(174), Sym(179), Sym(177), Sym(181), Sym(185), Sym(187), Sym(186), Sym(188), Sym(190), Sym(176), Sym(189), Sym(191), Sym(192), Sym(193)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 175 => Some(0), 194 => Some(1), 120 => Some(2), 173 => Some(3), 180 => Some(4), 184 => Some(5), 178 => Some(6), 182 => Some(7), 183 => Some(8), 174 => Some(9), 179 => Some(10), 177 => Some(11), 181 => Some(12), 185 => Some(13), 187 => Some(14), 186 => Some(15), 188 => Some(16), 190 => Some(17), 176 => Some(18), 189 => Some(19), 191 => Some(20), 192 => Some(21), 193 => Some(22), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> f64 { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Arr<[f64; 3]>>>; 12],
    x: Extra<Arr<Arr<[f64; 3]>>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(147), Sym(132), Sym(137), Sym(171), Sym(172), Sym(131), Sym(145), Sym(130)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 147 => Some(4), 132 => Some(5), 137 => Some(6), 171 => Some(7), 172 => Some(8), 131 => Some(9), 145 => Some(10), 130 => Some(11), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> Arr<Arr<[f64; 3]>> { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<[f64; 3]>>) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Sym>>; 12],
    x: Extra<Arr<Sym>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(147), Sym(132), Sym(137), Sym(171), Sym(172), Sym(131), Sym(145), Sym(130)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 147 => Some(4), 132 => Some(5), 137 => Some(6), 171 => Some(7), 172 => Some(8), 131 => Some(9), 145 => Some(10), 130 => Some(11), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> Arr<Sym> { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Sym>) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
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
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S25 {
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
    en_: JC<Arr<R<S26>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S26 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S27 {
    z_: Cell<f64>,
    d_: JC<Arr<[f64; 3]>>,
    l_: JC<Arr<[f64; 3]>>,
    w_: Cell<f64>,
    g_: JC<Arr<[f64; 3]>>,
    m_: JC<Arr<[f64; 3]>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { z_: Ld::ld(r), d_: Ld::ld(r), l_: Ld::ld(r), w_: Ld::ld(r), g_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S28 {
    /// b h o w k
    d: [JC<Arr<f64>>; 5],
    x: Extra<Arr<f64>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 5] = [Sym(100), Sym(106), Sym(113), Sym(121), Sym(109)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 106 => Some(1), 113 => Some(2), 121 => Some(3), 109 => Some(4), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S7>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S14>,
    g_SKY_KEYS_85: Arr<R<S15>>,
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
    g_MT_7128: Arr<R<S27>>,
    g_DW_7129: Arr<Arr<[f64; 3]>>,
    g_NUM_7132: R<S18>,
    g_KEYS_7133: Arr<Sym>,
    g_SLOW_7134: Arr<Sym>,
    g_UP_7135: [f64; 8],
    g_LT_7136: R<S22>,
    g_G_7138: JC<R<S17>>,
    g_RP_7141: Arr<[f64; 7]>,
    g_COL_7150: Arr<[f64; 3]>,
    g_COF_7151: Arr<[f64; 3]>,
    g_BD_7154: Arr<[f64; 5]>,
    g_P_7157: R<S21>,
    g_SK_7158: Arr<Arr<Arr<f64>>>,
    g_CUR_7159: Arr<Arr<f64>>,
    g_HW_7160: JC<Arr<f64>>,
    g_PAL_7161: Arr<Ta<f32>>,
    g_HS_7162: JC<Arr<f64>>,
    g_VR_7163: Ta<f32>,
    g_DX_7164: Ta<f32>,
    g_FCL_7173: Arr<Arr<[f64; 3]>>,
    g_RW_7178: Ta<f32>,
    g_FNC_7190: JC<Arr<Arr<f64>>>,
    g_SNC_7191: JC<Arr<f64>>,
    g_FR_7192: Arr<[f64; 8]>,
    g_FG__7196: Arr<[f64; 3]>,
    g_EV_7199: R<S23>,
    g_EVK_7200: Arr<Sym>,
    g_KF_7206: Arr<Arr<Sym>>,
}
impl Core for W {
    const ID: &'static str = "waterfallgorge";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_WX_7127: Ld::ld(r), g_MT_7128: Ld::ld(r), g_DW_7129: Ld::ld(r), g_NUM_7132: Ld::ld(r), g_KEYS_7133: Ld::ld(r), g_SLOW_7134: Ld::ld(r), g_UP_7135: Ld::ld(r), g_LT_7136: Ld::ld(r), g_G_7138: Ld::ld(r), g_RP_7141: Ld::ld(r), g_COL_7150: Ld::ld(r), g_COF_7151: Ld::ld(r), g_BD_7154: Ld::ld(r), g_P_7157: Ld::ld(r), g_SK_7158: Ld::ld(r), g_CUR_7159: Ld::ld(r), g_HW_7160: Ld::ld(r), g_PAL_7161: Ld::ld(r), g_HS_7162: Ld::ld(r), g_VR_7163: Ld::ld(r), g_DX_7164: Ld::ld(r), g_FCL_7173: Ld::ld(r), g_RW_7178: Ld::ld(r), g_FNC_7190: Ld::ld(r), g_SNC_7191: Ld::ld(r), g_FR_7192: Ld::ld(r), g_FG__7196: Ld::ld(r), g_EV_7199: Ld::ld(r), g_EVK_7200: Ld::ld(r), g_KF_7206: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1173(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8933: i64 = 0;
        let mut k_3_8934: i64 = 0;
        let mut k_4_8935: i64 = 0;
        let mut i_2_8936: i64 = 0;
        let mut i_3_8937: i64 = 0;
        let mut i_4_8938: i64 = 0;
        let mut p_2_8943: i64 = 0;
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
        i_2_8936 = 0;;
        'l2: while (i_2_8936 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8936 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8936 = i_2_8936 + 1;
        }
        i_3_8937 = 0;;
        'l3: while (i_3_8937 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8937 = i_3_8937 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8938 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8938 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8938 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8938; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8938, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8938, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8933 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8938; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8933) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8934 = (H_3761.geti(i_4_8938) - p_3765);;
                    k_4_8935 = (if (k_3_8934 < (-1)) { 0 } else { (if (k_3_8934 < 0) { 1 } else { (if (k_3_8934 == 0) { 2 } else { (if (k_3_8934 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8943 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8938; let t6 = self.f_sym_594((4096 + (((p_2_8943 * 5) + k_4_8935) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7787: Arr<f64> = <Arr<f64>>::u();
        c_2_7787 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7787.get(0));
        g_341 = self.f_lin_9(c_2_7787.get(1));
        b_342 = self.f_lin_9(c_2_7787.get(2));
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
        let mut l_2_7788: f64 = f64::NAN;
        let mut m_2_7789: f64 = f64::NAN;
        let mut s_2_7790: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7788 = ((l_347 * l_347) * l_347);;
        m_2_7789 = ((m_348 * m_348) * m_348);;
        s_2_7790 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7788) - (3.3077115913 * m_2_7789)) + (0.2309699292 * s_2_7790))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7788) + (2.6097574011 * m_2_7789)) - (0.3413193965 * s_2_7790))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7788) - (0.7034186147 * m_2_7789)) + (1.707614701 * s_2_7790))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S15>> = <Arr<R<S15>>>::u();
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
            s_815 = { let t0 = c_813.st_.get(); let t1 = { let t2: f64 = f64::NAN; let t3: f64 = 0.0; let t4: f64 = 0.0; let t5: f64 = o_814.wind_.get(); let t6: f64 = 0.0; let t7: f64 = 0.0; let t8: f64 = (if (o_814.wx_.get() == Sym(130)) { 0.7 } else { 0.0 }); let t9: Arr<f64> = Arr::<f64>::of(vec![]); let t10: f64 = 0.0; let t11: Arr<f64> = Arr::<f64>::of(vec![]); let t12: Arr<f64> = Arr::<f64>::of(vec![]); let t13: f64 = 0.0; let t14: f64 = 70.0; let t15: f64 = 48.0; let t16: f64 = (if (o_814.wx_.get() == Sym(131)) { 0.8 } else { 0.0 }); let t17: f64 = 0.0; let t18: f64 = 0.0; let t19: f64 = 0.0; let t20: f64 = 0.0; R::new(S5 { d: [Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t10), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), p_: JC::new(t9), rp_: JC::new(t11), sm_: JC::new(t12), wt_: JC::new(<Ta<f64>>::u()), hw_: JC::new(<Arr<f64>>::u()), g_: JC::new(<Ta<f64>>::u()), sc_: Cell::new(Sym(0)), ev_: JC::new(<R<S11>>::u()), sfr_: JC::new(<R<S12>>::u()), rn_: JC::new(<Arr<R<S13>>>::u()) }) }; t0.wk_.set(t1.clone()); t1 };;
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

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hsh_615_0(&self, n_4044: i64) -> f64 {
        let mut n_2_9117: f64 = f64::NAN;
        n_2_9117 = (m::sin((((n_4044 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9117 - (i64f(m::floor(n_2_9117)) as f64));
    }

    fn f_wnoise_616_0(&self, x_4045: f64, y_4046: f64) -> f64 {
        let mut xi_4047: i64 = 0;
        let mut yi_4048: i64 = 0;
        let mut xf_4049: f64 = f64::NAN;
        let mut yf_4050: f64 = f64::NAN;
        let mut a_4051: f64 = f64::NAN;
        let mut b_4052: f64 = f64::NAN;
        let mut c_4053: f64 = f64::NAN;
        let mut d_4054: f64 = f64::NAN;
        let mut xf_2_9118: f64 = f64::NAN;
        let mut yf_2_9119: f64 = f64::NAN;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9118 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9119 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_0((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_0(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_0((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_0(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9118)) + ((c_4053 - a_4051) * yf_2_9119)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9118) * yf_2_9119));
    }

    fn f_wfbm_617(&self, x_4055: f64, y_4056: f64) -> f64 {
        return (((self.f_wnoise_616_0(x_4055, y_4056) * 0.55) + (self.f_wnoise_616_0(((x_4055 * 2.1) + 5.2), ((y_4056 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_616_0(((x_4055 * 4.3) + 9.1), ((y_4056 * 4.3) + 3.7)) * 0.15));
    }

    fn f_r_1126(&self, sx_7291: f64, sy_7292: f64, o_7293: i64, x_7270: f64, y_7271: f64, a_7278: f64, b_7279: f64) -> f64 {
        return ((((self.f_wfbm_617((x_7270 * sx_7291), ((y_7271 * sy_7292) + (o_7293 as f64))) * (1.0 - a_7278)) + (self.f_wfbm_617(((x_7270 - 256.0) * sx_7291), ((y_7271 * sy_7292) + (o_7293 as f64))) * a_7278)) * (1.0 - b_7279)) + (((self.f_wfbm_617((x_7270 * sx_7291), (((y_7271 - 64.0) * sy_7292) + (o_7293 as f64))) * (1.0 - a_7278)) + (self.f_wfbm_617(((x_7270 - 256.0) * sx_7291), (((y_7271 - 64.0) * sy_7292) + (o_7293 as f64))) * a_7278)) * b_7279));
    }

    fn f_hsh_615_1(&self, n_4044: f64) -> f64 {
        let mut n_2_9117: f64 = f64::NAN;
        n_2_9117 = (m::sin(((n_4044 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9117 - (i64f(m::floor(n_2_9117)) as f64));
    }

    fn f_wnoise_616_1(&self, x_4045: f64, y_4046: i64) -> f64 {
        let mut xi_4047: i64 = 0;
        let mut yi_4048: i64 = 0;
        let mut xf_4049: f64 = f64::NAN;
        let mut yf_4050: i64 = 0;
        let mut a_4051: f64 = f64::NAN;
        let mut b_4052: f64 = f64::NAN;
        let mut c_4053: f64 = f64::NAN;
        let mut d_4054: f64 = f64::NAN;
        let mut xf_2_9118: f64 = f64::NAN;
        let mut yf_2_9119: i64 = 0;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = y_4046;
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - yi_4048);
        xf_2_9118 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9119 = ((yf_4050 * yf_4050) * (3 - (2 * yf_4050)));;
        a_4051 = self.f_hsh_615_0((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_0(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_0((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_0(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9118)) + ((c_4053 - a_4051) * (yf_2_9119 as f64))) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9118) * (yf_2_9119 as f64)));
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_rimL_1117(&self, x_7230: f64) -> f64 {
        return (if (x_7230 < 24.0) { ((16.5 + (x_7230 * 0.12)) + ((0.9 * m::sin((x_7230 * 0.7))) * m::sin((x_7230 * 0.21)))) } else { (if (x_7230 < 48.0) { (19.4 + (1.2 * m::sin((((x_7230 - 24.0) / 24.0) * 3.141592653589793)))) } else { (19.4 - (5.4 * self.f_smooth01_150_1(x_7230, 47, 61))) }) });
    }

    fn f_shore_1120(&self, x_7233: f64) -> f64 {
        return (if (x_7233 < 16.0) { (52.6 - (0.6 * m::sin((x_7233 * 0.5)))) } else { (if (x_7233 < 42.0) { 49.4 } else { (if (x_7233 < 56.0) { (52.2 + (0.7 * m::sin((x_7233 * 0.8)))) } else { (if (x_7233 < 100.0) { 53.4 } else { ((55.0 + ((x_7233 - 100.0) * 0.2)) + m::sin((x_7233 * 0.6))) }) }) }) });
    }

    fn f_block_1121(&self, x_7234: f64, y_7235: f64, su_7236: f64, sv_7237: i64, sd_7238: i64) -> R<S16> {
        let mut u_7239: f64 = f64::NAN;
        let mut v_7240: f64 = f64::NAN;
        let mut xi_7241: i64 = 0;
        let mut yi_7242: i64 = 0;
        let mut a_7243: f64 = f64::NAN;
        let mut b_7244: f64 = f64::NAN;
        let mut i_7245: i64 = 0;
        let mut j_7246: i64 = 0;
        let mut h_7247: f64 = f64::NAN;
        let mut e_7248: f64 = f64::NAN;
        let mut dx_7249: f64 = f64::NAN;
        let mut dy_7250: f64 = f64::NAN;
        let mut d_7251: f64 = f64::NAN;
        let mut bx_7252: f64 = f64::NAN;
        let mut by_7253: f64 = f64::NAN;
        u_7239 = ((x_7234 / su_7236) + (self.f_wnoise_616_1(((y_7235 * 0.07) + (sd_7238 as f64)), 3) * 0.9));
        v_7240 = (y_7235 / (sv_7237 as f64));
        xi_7241 = i64f(m::floor(u_7239));
        yi_7242 = i64f(m::floor(v_7240));
        a_7243 = 9.0;
        b_7244 = 9.0;
        bx_7252 = 0.0;
        by_7253 = 0.0;
        j_7246 = (-1);;
        'l1: while (j_7246 < 2) {
            i_7245 = (-1);;
            'l2: while (i_7245 < 2) {
                h_7247 = (((((xi_7241 + i_7245) as f64) * 13.7) + (((yi_7242 + j_7246) as f64) * 71.3)) + (sd_7238 as f64));;
                dx_7249 = (((u_7239 - ((xi_7241 + i_7245) as f64)) - 0.2) - (0.6 * self.f_hsh_615_1(h_7247)));;
                dy_7250 = (((v_7240 - ((yi_7242 + j_7246) as f64)) - 0.2) - (0.6 * self.f_hsh_615_1((h_7247 + 5.1))));;
                d_7251 = ((dx_7249 * dx_7249) + (dy_7250 * dy_7250));;
                if (d_7251 < a_7243) {
                    b_7244 = a_7243;;
                    a_7243 = d_7251;;
                    e_7248 = h_7247;;
                    bx_7252 = dx_7249;;
                    by_7253 = dy_7250;;
                } else {
                    if (d_7251 < b_7244) {
                        b_7244 = d_7251;;
                    }
                }
                i_7245 = i_7245 + 1;
            }
            j_7246 = j_7246 + 1;
        }
        return R::new(S16 { t_: Cell::new(self.f_hsh_615_1((e_7248 + 9.0))), e_: Cell::new((m::sqrt(b_7244) - m::sqrt(a_7243))), x_: Cell::new(bx_7252), y_: Cell::new(by_7253) });
    }

    fn f_archL_1119(&self, y_7232: f64) -> f64 {
        return ((15.5 + (m::pow(self.f_clamp_2_0(((38.0 - y_7232) / 12.0), 0, 1), 1.7) * 10.0)) + (m::sin(((y_7232 * 0.6) + 1.0)) * 0.7));
    }

    fn f_archR_1118(&self, y_7231: f64) -> f64 {
        return ((41.5 - (m::pow(self.f_clamp_2_0(((37.0 - y_7231) / 11.0), 0, 1), 2.1) * 13.0)) + (m::sin((y_7231 * 0.55)) * 0.8));
    }

    fn f_colAt_1122(&self, L_7254: &Arr<[f64; 3]>, x_7255: f64) -> i64 {
        let mut n_7256: i64 = 0;
        n_7256 = (L_7254.len() - 1);
        'l1: while (n_7256 >= 0) {
            if ((x_7255 >= L_7254.at(n_7256)[0]) && (x_7255 < (L_7254.at(n_7256)[0] + L_7254.at(n_7256)[1]))) {
                return n_7256;
            }
            n_7256 = n_7256 - 1;
        }
        return (-1);
    }

    fn f_m1_619(&self, v_4060: f64, n_4061: i64) -> f64 {
        let mut v_2_9120: f64 = f64::NAN;
        v_2_9120 = (v_4060 % (n_4061 as f64));;
        return (if (v_2_9120 < 0.0) { (v_2_9120 + (n_4061 as f64)) } else { v_2_9120 });
    }

    fn f_colShade_1123(&self, u_7257: f64, w_7258: f64, y_7259: f64, n_7260: i64) -> i64 {
        let mut v_7261: i64 = 0;
        v_7261 = (if (u_7257 == 0.0) { 4 } else { (if (u_7257 == 1.0) { 3 } else { (if (u_7257 >= (w_7258 - 1.0)) { 0 } else { 2 }) }) });
        if (self.f_m1_619((y_7259 + ((n_7260 * 5) as f64)), 11) == 0.0) {
            v_7261 = 0.max((v_7261 - 1));;
        } else {
            if ((self.f_m1_619((y_7259 + ((n_7260 * 5) as f64)), 11) == 1.0) && (u_7257 < 3.0)) {
                v_7261 = 5.min((v_7261 + 1));;
            }
        }
        return v_7261;
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_rock_1124(&self, m_7262: &Ta<u8>, sh_7263: &Ta<u8>, q_7264: [f64; 5]) {
        let mut x_7265: i64 = 0;
        let mut u_7266: f64 = f64::NAN;
        let mut top_7267: f64 = f64::NAN;
        let mut y_7268: i64 = 0;
        let mut f_7269: f64 = f64::NAN;
        x_7265 = i64f(m::floor((q_7264[0] - q_7264[2])));
        'l1: while ((x_7265 as f64) <= (q_7264[0] + q_7264[2])) {
            u_7266 = (((x_7265 as f64) - q_7264[0]) / q_7264[2]);
            top_7267 = (q_7264[1] - ((q_7264[3] * m::pow(m::max(0.0, (1.0 - m::pow(m::abs((u_7266 + 0.12)), 2.4))), 0.55)) * (0.82 + (0.3 * self.f_wnoise_616_0(((x_7265 as f64) * 0.45), (q_7264[4] * 7.0))))));
            y_7268 = i64f(m::round(top_7267));;
            'l2: while ((y_7268 as f64) < q_7264[1]) {
                'c2: {
                    if ((x_7265 < 0) || (x_7265 > 127)) {
                        break 'c2;
                    }
                    f_7269 = (((y_7268 as f64) - top_7267) / q_7264[3]);;
                    m_7262.seti(((y_7268 * 128) + x_7265), 8);;
                    sh_7263.seti(((y_7268 * 128) + x_7265), (if (f_7269 < 0.3) { (if (u_7266 < 0.35) { 5 } else { 4 }) } else { (if (f_7269 < 0.62) { (if (u_7266 < (-0.1)) { 4 } else { 2 }) } else { (if (u_7266 < (-0.3)) { 2 } else { 1 }) }) }));;
                    if ((((self.f_hsh_615_1((q_7264[4] * 3.3)) > 0.3) && (f_7269 < 0.24)) && (u_7266 > (-0.75))) && (u_7266 < 0.5)) {
                        m_7262.seti(((y_7268 * 128) + x_7265), 6);;
                        sh_7263.seti(((y_7268 * 128) + x_7265), (if (u_7266 < 0.0) { 5 } else { 4 }));;
                    }
                }
                y_7268 = y_7268 + 1;
            }
            x_7265 = x_7265 + 1;
        }
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_ropeX_1115(&self, q_7220: [f64; 7], y_7221: f64) -> f64 {
        let mut f_7222: f64 = f64::NAN;
        let mut o_7223: f64 = f64::NAN;
        let mut a_7224: f64 = f64::NAN;
        let mut b_7225: f64 = f64::NAN;
        f_7222 = ((y_7221 - 16.0) / 39.0);
        o_7223 = (q_7220[1] - q_7220[0]);
        a_7224 = self.f_smooth01_150_2(y_7221, q_7220[5], (q_7220[5] + 4.0));
        b_7225 = self.f_smooth01_150_2(y_7221, q_7220[6], (q_7220[6] + 4.0));
        return ((q_7220[0] + (o_7223 * (((0.24 * f_7222) + (0.38 * a_7224)) + (0.38 * b_7225)))) + (0.35 * m::sin(((y_7221 * 0.31) + q_7220[0]))));
    }

    fn f_ropeW_1116(&self, q_7226: [f64; 7], y_7227: f64) -> f64 {
        let mut w_7228: f64 = f64::NAN;
        let mut n_7229: i64 = 0;
        w_7228 = (q_7226[2] + (((q_7226[3] - q_7226[2]) * (y_7227 - 16.0)) / 39.0));
        n_7229 = 5;;
        'l1: while (n_7229 < 7) {
            if ((y_7227 >= vg(&q_7226, n_7229)) && (y_7227 < (vg(&q_7226, n_7229) + 2.0))) {
                w_7228 = (w_7228 * 1.18);;
            } else {
                if ((y_7227 >= (vg(&q_7226, n_7229) + 2.0)) && (y_7227 < (vg(&q_7226, n_7229) + 5.0))) {
                    w_7228 = (w_7228 * 0.86);;
                } else {
                    if ((y_7227 < vg(&q_7226, n_7229)) && (y_7227 > (vg(&q_7226, n_7229) - 3.0))) {
                        w_7228 = (w_7228 * 1.08);;
                    }
                }
            }
            n_7229 = n_7229 + 1;
        }
        return w_7228;
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_build_1125(&self) {
        let mut x_7270: f64 = f64::NAN;
        let mut y_7271: f64 = f64::NAN;
        let mut i_7272: f64 = f64::NAN;
        let mut j_7273: i64 = 0;
        let mut n_7274: i64 = 0;
        let mut d_7275: i64 = 0;
        let mut f_7276: f64 = f64::NAN;
        let mut v_7277: f64 = f64::NAN;
        let mut a_7278: f64 = f64::NAN;
        let mut b_7279: f64 = f64::NAN;
        let mut q_7281: [f64; 7] = <[f64; 7]>::u();
        let mut h_7282: i64 = 0;
        let mut m_7283: Ta<u8> = <Ta<u8>>::u();
        let mut sh_7284: Ta<u8> = <Ta<u8>>::u();
        let mut top_7285: f64 = f64::NAN;
        let mut B_7286: R<S16> = <R<S16>>::u();
        let mut bk_7287: [f64; 3] = <[f64; 3]>::u();
        let mut up_7288: i64 = 0;
        let mut open_7289: i64 = 0;
        let mut QS_7290: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut r_3_10106: f64 = f64::NAN;
        let mut r_4_10107: f64 = f64::NAN;
        let mut r_5_10108: [f64; 4] = <[f64; 4]>::u();
        let mut i_3_10110: f64 = f64::NAN;
        let mut i_4_10111: i64 = 0;
        let mut i_5_10112: i64 = 0;
        let mut i_6_10113: i64 = 0;
        let mut i_7_10114: f64 = f64::NAN;
        let mut i_8_10115: i64 = 0;
        let mut i_9_10116: f64 = f64::NAN;
        let mut h_3_10118: i64 = 0;
        let mut h_4_10119: i64 = 0;
        let mut h_5_10120: f64 = f64::NAN;
        let mut v_3_10122: f64 = f64::NAN;
        let mut v_4_10123: f64 = f64::NAN;
        let mut v_5_10124: f64 = f64::NAN;
        let mut B_3_10127: R<S16> = <R<S16>>::u();
        let mut n_2_10128: i64 = 0;
        let mut n_4_10130: i64 = 0;
        let mut n_5_10131: i64 = 0;
        let mut n_6_10132: i64 = 0;
        let mut n_7_10133: f64 = f64::NAN;
        let mut n_8_10134: i64 = 0;
        let mut n_9_10135: i64 = 0;
        let mut n_10_10136: i64 = 0;
        let mut n_11_10137: i64 = 0;
        let mut bk_3_10139: [f64; 3] = <[f64; 3]>::u();
        let mut f_2_10140: f64 = f64::NAN;
        let mut f_3_10141: f64 = f64::NAN;
        let mut j_3_10143: i64 = 0;
        let mut j_4_10144: f64 = f64::NAN;
        let mut j_5_10145: f64 = f64::NAN;
        let mut q_3_10147: [f64; 7] = <[f64; 7]>::u();
        let mut q_4_10148: [f64; 7] = <[f64; 7]>::u();
        let mut q_5_10149: [f64; 7] = <[f64; 7]>::u();
        let mut d_2_10150: i64 = 0;
        m_7283 = Ta::<u8>::new(8192.0);
        sh_7284 = Ta::<u8>::new(8192.0);
        self.g_G_7138.set({ let t0: Ta<u8> = m_7283.clone(); let t1: Ta<u8> = sh_7284.clone(); let t2: Ta<f32> = Ta::<f32>::new(8192.0); let t3: Ta<f32> = (Ta::<f32>::new(8192.0)).fill(9.0, f64::NAN, f64::NAN); let t4: Ta<f32> = (Ta::<f32>::new(8192.0)).fill(9.0, f64::NAN, f64::NAN); let t5: Ta<f32> = (Ta::<f32>::new(8192.0)).fill(9.0, f64::NAN, f64::NAN); let t6: Ta<f32> = (Ta::<f32>::new(8192.0)).fill(9.0, f64::NAN, f64::NAN); let t7: Arr<Ta<u8>> = Arr::<Ta<u8>>::of(vec![Ta::<u8>::new(8192.0), Ta::<u8>::new(8192.0), Ta::<u8>::new(8192.0)]); let t8: Ta<f32> = Ta::<f32>::new(8192.0); let t9: Ta<f32> = Ta::<f32>::new(8192.0); let t10: Ta<f32> = Ta::<f32>::new(8192.0); let t11: Ta<f32> = (Ta::<f32>::new(8192.0)).fill(9.0, f64::NAN, f64::NAN); let t12: Ta<u8> = Ta::<u8>::new(8192.0); let t13: Ta<f32> = Ta::<f32>::new(((256 * 64) as f64)); let t14: Ta<f32> = Ta::<f32>::new(((256 * 64) as f64)); let t15: Ta<f32> = Ta::<f32>::new(((128 * 64) as f64)); let t16: Ta<u8> = Ta::<u8>::new(8192.0); R::new(S17 { m_: JC::new(t0), sh_: JC::new(t1), z_: JC::new(t2), sn_: JC::new(t3), sl_: JC::new(t4), ha_: JC::new(t5), fl_: JC::new(t6), L_: JC::new(t7), pb_: JC::new(t8), pa_: JC::new(t9), pp_: JC::new(t10), ip_: JC::new(t11), ik_: JC::new(t12), nb_: JC::new(t13), st_: JC::new(t14), tx_: JC::new(t15), ed_: JC::new(t16), hn_: JC::new(<Ta<u8>>::u()), ft_: JC::new(<Ta<f32>>::u()), fq_: JC::new(<Ta<f32>>::u()), fc_: JC::new(<Ta<u8>>::u()), fb_: JC::new(<Ta<f32>>::u()), fi_: JC::new(<Ta<f32>>::u()), fs_: JC::new(<Ta<u8>>::u()), af_: JC::new(<Arr<[f64; 4]>>::u()), rb_: JC::new(<Arr<[f64; 5]>>::u()), surf_: JC::new(<Ta<f32>>::u()) }) });;
        y_7271 = 0.0;;
        'l1: while (y_7271 < 64.0) {
            x_7270 = 0.0;;
            'l2: while (x_7270 < 256.0) {
                a_7278 = self.f_smooth01_150_0((x_7270 / 256.0), 0.75, 1);;
                b_7279 = self.f_smooth01_150_0((y_7271 / 64.0), 0.7, 1);;
                
                { let t17 = (self.g_G_7138.r().nb_.get()); let t18 = ((y_7271 * 256.0) + x_7270); let t19 = self.f_r_1126(0.075, 0.13, 7, x_7270, y_7271, a_7278, b_7279); t17.setf(t18, t19); };
                { let t20 = (self.g_G_7138.r().st_.get()); let t21 = ((y_7271 * 256.0) + x_7270); let t22 = self.f_r_1126(0.022, 0.17, 3, x_7270, y_7271, a_7278, b_7279); t20.setf(t21, t22); };
                x_7270 = x_7270 + 1.0;
            }
            y_7271 = y_7271 + 1.0;
        }
        y_7271 = 0.0;;
        'l3: while (y_7271 < 128.0) {
            x_7270 = 0.0;;
            'l4: while (x_7270 < 64.0) {
                b_7279 = self.f_smooth01_150_0((y_7271 / 128.0), 0.75, 1);;
                a_7278 = (self.f_hsh_615_1((((i32f(x_7270) >> (1 & 31)) as f64) * 3.3)) * 40.0);;
                { let t23 = (self.g_G_7138.r().tx_.get()); let t24 = ((y_7271 * 64.0) + x_7270); let t25 = self.f_clamp_2_0((((((self.f_wnoise_616_0((((i32f(x_7270) >> (1 & 31)) as f64) * 1.7), ((y_7271 * 0.11) + a_7278)) * (1.0 - b_7279)) + (self.f_wnoise_616_0((((i32f(x_7270) >> (1 & 31)) as f64) * 1.7), (((y_7271 - 128.0) * 0.11) + a_7278)) * b_7279)) - 0.5) * 1.35) + 0.5), 0, 1); t23.setf(t24, t25); };
                x_7270 = x_7270 + 1.0;
            }
            y_7271 = y_7271 + 1.0;
        }
        x_7270 = 0.0;;
        'l5: while (x_7270 < 128.0) {
            y_7271 = 0.0;;
            'l6: while (y_7271 < 64.0) {
                i_7272 = ((y_7271 * 128.0) + x_7270);;
                h_7282 = 0;;
                v_7277 = 2.0;;
                a_7278 = ((17.4 - (1.8 * self.f_wnoise_616_1((x_7270 * 0.16), 4))) - (1.1 * self.f_hsh_615_1((((i32f(x_7270) >> (1 & 31)) as f64) * 1.7))));;
                if ((x_7270 < 66.0) && (y_7271 >= a_7278)) {
                    h_7282 = 1;;
                    v_7277 = ((if (y_7271 < (a_7278 + 1.0)) { 4 } else { (if (y_7271 < (a_7278 + 2.5)) { 3 } else { 2 }) }) as f64);;
                }
                top_7285 = self.f_rimL_1117(x_7270);;
                if (((x_7270 < 65.0) && (y_7271 >= top_7285)) && (y_7271 < self.f_shore_1120(x_7270))) {
                    h_7282 = 3;;
                    B_7286 = self.f_block_1121(x_7270, y_7271, 7.5, 13, 3);;
                    v_7277 = ((((1.3 + (B_7286.t_.get() * 2.1)) - (B_7286.x_.get() * 1.7)) - (if (B_7286.e_.get() < 0.1) { 1.2 } else { 0.0 })) - (B_7286.y_.get() * 0.8));;
                    if (y_7271 > 46.0) {
                        v_7277 = (v_7277 - 0.6);;
                    }
                    if (((y_7271 > 25.0) && (x_7270 > self.f_archL_1119(y_7271))) && (x_7270 < self.f_archR_1118(y_7271))) {
                        h_7282 = 7;;
                        v_7277 = ((2.6 + ((y_7271 - 26.0) * 0.05)) + ((self.f_wnoise_616_0((x_7270 * 0.35), (y_7271 * 0.12)) - 0.5) * 2.2));;
                        if (x_7270 > 34.0) {
                            v_7277 = (v_7277 - 0.8);;
                        }
                        if (y_7271 > (44.0 - (1.6 * self.f_hsh_615_1((((i32f(x_7270) >> (1 & 31)) as f64) * 2.3))))) {
                            h_7282 = 1;;
                            v_7277 = ((if (y_7271 > 46.0) { 1 } else { 2 }) as f64);;
                        }
                    } else {
                        if ((((y_7271 > 22.0) && (x_7270 > (self.f_archL_1119(m::max(26.0, y_7271)) - 2.2))) && (x_7270 < (self.f_archR_1118(m::max(26.0, y_7271)) + (if (y_7271 < 38.0) { 1.8 } else { 1.2 })))) && (y_7271 > 24.4)) {
                            v_7277 = (if (x_7270 > 30.0) { 0.4 } else { 1.0 });;
                        }
                    }
                    a_7278 = ((1.4 + (1.8 * self.f_wnoise_616_1((x_7270 * 0.4), 9))) + (if (self.f_hsh_615_1((x_7270 * 2.9)) > 0.6) { 1.6 } else { 0.0 }));;
                    if (y_7271 < (top_7285 + a_7278)) {
                        h_7282 = 6;;
                        v_7277 = (if (y_7271 < (top_7285 + 1.0)) { 5.0 } else { (if (y_7271 < (top_7285 + 2.0)) { 3.6 } else { 2.0 }) });;
                    }
                    (Arr::<[f64; 4]>::of(vec![[0.0, 13.0, 28.0, 0.12], [44.0, 60.0, 32.0, (-0.1)], [2.0, 16.0, 41.0, (-0.05)], [43.0, 56.0, 44.5, 0.1]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut g_7294: [f64; 4] = b0_; let mut n_7295: i64 = b1_;         let mut t_7296: f64 = f64::NAN;
        let mut l_7297: f64 = f64::NAN;
        t_7296 = ((g_7294[2] + ((x_7270 - g_7294[0]) * g_7294[3])) + (m::sin(((x_7270 * 0.5) + (n_7295 as f64))) * 0.6));
        l_7297 = (1.6 + ((3.4 * self.f_wnoise_616_1((x_7270 * 0.55), ((n_7295 * 6) + 2))) * (if (self.f_hsh_615_1(((((i32f(x_7270) >> (1 & 31)) as f64) * 4.7) + (n_7295 as f64))) > 0.35) { 1.0 } else { 0.4 })));
        if (((((h_7282 == 3) && (x_7270 >= g_7294[0])) && (x_7270 < g_7294[1])) && (y_7271 >= t_7296)) && (y_7271 < (t_7296 + l_7297))) {
            h_7282 = 6;;
            v_7277 = (if (y_7271 < (t_7296 + 1.0)) { 4.6 } else { (if (y_7271 < (t_7296 + 2.0)) { 3.2 } else { (1.6 + (self.f_hsh_615_1((x_7270 * 3.1)) * 1.2)) }) });;
        }
 });
                }
                if ((((x_7270 >= 58.0) && (x_7270 < 103.0)) && (y_7271 >= (14.6 + (0.8 * m::sin(x_7270))))) && (y_7271 < 55.0)) {
                    if (!((x_7270 < 62.0) && (h_7282 == 6)) && !(x_7270 < (62.5 + (1.6 * m::sin((y_7271 * 0.4)))))) {
                        h_7282 = 5;;
                        B_3_10127 = self.f_block_1121(x_7270, y_7271, 4.6, 9, 8);;
                        v_7277 = (((0.6 + (B_3_10127.t_.get() * 2.6)) - (B_3_10127.x_.get() * 1.2)) - (if (B_3_10127.e_.get() < 0.12) { 0.8 } else { 0.0 }));;
                    }
                }
                n_7274 = self.f_colAt_1122(&self.g_COL_7150, x_7270);;
                if ((n_7274 >= 0) && (y_7271 >= self.g_COL_7150.at(n_7274)[2])) {
                    bk_7287 = self.g_COL_7150.get(n_7274);
                    h_7282 = 4;;
                    v_7277 = ((self.f_colShade_1123((x_7270 - bk_7287[0]), bk_7287[1], y_7271, n_7274) as f64) - (if (y_7271 > 40.0) { 0.5 } else { 0.0 }));;
                    a_7278 = ((1.2 + (1.6 * self.f_hsh_615_1((x_7270 * 5.3)))) + ((if (self.f_hsh_615_1((x_7270 * 1.9)) > 0.7) { 2 } else { 0 }) as f64));;
                    if (y_7271 < (bk_7287[2] + a_7278)) {
                        h_7282 = 6;;
                        v_7277 = ((if (y_7271 < (bk_7287[2] + 1.0)) { 5 } else { (3 - (if ((x_7270 - bk_7287[0]) > 2.0) { 1 } else { 0 })) }) as f64);;
                    }
                    if (((y_7271 > ((23 + n_7274) as f64)) && (y_7271 < (((23 + n_7274) as f64) + (3.4 * self.f_wnoise_616_1((x_7270 * 0.6), 5))))) && ((n_7274 % 3) == 1)) {
                        h_7282 = 6;;
                        v_7277 = (3.0 - ((y_7271 - 23.0) - (n_7274 as f64)));;
                    }
                }
                n_2_10128 = self.f_colAt_1122(&self.g_COF_7151, x_7270);;
                if (((n_2_10128 >= 0) && (y_7271 >= self.g_COF_7151.at(n_2_10128)[2])) && (y_7271 < 63.0)) {
                    bk_3_10139 = self.g_COF_7151.get(n_2_10128);
                    h_7282 = 4;;
                    v_7277 = ((self.f_colShade_1123((x_7270 - bk_3_10139[0]), bk_3_10139[1], y_7271, (n_2_10128 + 3)) as f64) + 0.3);;
                    a_7278 = ((1.8 + (1.2 * self.f_hsh_615_1((x_7270 * 7.3)))) + ((if (self.f_hsh_615_1((x_7270 * 2.9)) > 0.72) { 2 } else { 0 }) as f64));;
                    if (y_7271 < (bk_3_10139[2] + a_7278)) {
                        h_7282 = 6;;
                        v_7277 = ((if (y_7271 < (bk_3_10139[2] + 1.0)) { 5 } else { (if (y_7271 < (bk_3_10139[2] + 2.0)) { 4 } else { 2 }) }) as f64);;
                    }
                }
                if (((x_7270 > 57.0) && (x_7270 < 104.0)) && (y_7271 < 18.0)) {
                    a_7278 = ((80.5 + ((16.0 - y_7271) * 0.7)) + (if (y_7271 < 13.0) { ((13.0 - y_7271) * 1.6) } else { 0.0 }));;
                    b_7279 = (10.8 - ((16.0 - y_7271) * 1.25));;
                    f_7276 = (if (x_7270 < a_7278) { ((12.2 - (1.6 * self.f_smooth01_150_1(x_7270, 60, 70))) + (0.8 * m::sin((x_7270 * 0.9)))) } else { (11.4 + (0.8 * m::sin(((x_7270 * 0.8) + 1.0)))) });;
                    if (((m::abs((x_7270 - a_7278)) < b_7279) && (y_7271 > 9.0)) && (y_7271 < (16.4 + (2.2 * m::sq(((x_7270 - 80.5) / 10.5)))))) {
                        h_7282 = 15;;
                        v_7277 = 3.0;;
                    } else {
                        if ((((y_7271 >= f_7276) && (h_7282 != 4)) && !((h_7282 == 6) && (x_7270 > 96.0))) && (y_7271 < 17.0)) {
                            h_7282 = (if ((y_7271 > 14.0) && ((x_7270 < 66.0) || (x_7270 > 94.0))) { 3 } else { 6 });;
                            v_7277 = ((if (h_7282 == 3) { 2 } else { (if (y_7271 < (f_7276 + 1.0)) { 5 } else { (if (y_7271 < (f_7276 + 2.0)) { 3 } else { (if (m::abs((x_7270 - a_7278)) < (b_7279 + 1.2)) { 1 } else { 2 }) }) }) }) as f64);;
                        } else {
                            if (((h_7282 == 0) && (y_7271 >= ((9.6 - (1.4 * m::sin(((x_7270 - 66.0) * 0.09)))) + (0.6 * self.f_hsh_615_0((i32f(x_7270) >> (1 & 31))))))) && (x_7270 > 66.0)) {
                                h_7282 = 1;;
                                v_7277 = ((if (y_7271 < 10.0) { 4 } else { 2 }) as f64);;
                            }
                        }
                    }
                }
                (Arr::<[f64; 4]>::of(vec![[64.0, 12.5, 7.0, 2.4], [58.0, 15.5, 6.0, 2.2], [96.0, 12.0, 6.0, 2.2], [17.0, 18.5, 5.0, 1.9], [21.0, 19.4, 7.0, 2.3], [4.0, 17.0, 5.0, 2.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut t_7298: [f64; 4] = b0_;         let mut u_7299: f64 = f64::NAN;
        let mut w_7300: f64 = f64::NAN;
        u_7299 = (y_7271 - (t_7298[1] - t_7298[2]));
        w_7300 = (((0.3 + ((u_7299 / t_7298[2]) * t_7298[3])) - (self.f_m1_619(u_7299, 3) * 0.45)) + (if (self.f_m1_619(u_7299, 3) < 1.0) { (-0.4) } else { 0.2 }));
        if (((u_7299 >= 0.0) && (y_7271 < (t_7298[1] + 1.0))) && (m::abs((x_7270 - t_7298[0])) <= w_7300)) {
            h_7282 = 2;;
            v_7277 = (if (x_7270 < (t_7298[0] - 0.4)) { (3.4 - (self.f_m1_619(u_7299, 3) * 0.6)) } else { (1.6 - (self.f_m1_619(u_7299, 3) * 0.4)) });;
        }
 });
                if (((((h_7282 == 0) || (h_7282 == 3)) || (h_7282 == 1)) && (y_7271 >= self.f_shore_1120(x_7270))) || ((h_7282 == 0) && (y_7271 > 54.0))) {
                    h_7282 = 16;;
                    v_7277 = 2.0;;
                }
                if ((((h_7282 == 4) && (x_7270 < 104.0)) && (y_7271 > 57.0)) || ((h_7282 == 5) && (y_7271 > 53.0))) {
                    h_7282 = 16;;
                    v_7277 = 2.0;;
                }
                m_7283.setif(i_7272, h_7282);;
                { let t26 = i_7272; let t27 = self.f_clamp_2_1(i64f(m::round(v_7277)), 0, 5); sh_7284.setif(t26, t27); };
                y_7271 = y_7271 + 1.0;
            }
            x_7270 = x_7270 + 1.0;
        }
        self.g_BD_7154.clone().for_each(|b0_: [f64; 5], b1_: i64| { let mut q_7301: [f64; 5] = b0_;         self.f_rock_1124(&m_7283, &sh_7284, q_7301);
 });
        self.g_G_7138.r().hn_.set(Ta::<u8>::new(8192.0));;
        x_7270 = 61.0;;
        'l7: while (x_7270 < 101.0) {
            n_4_10130 = 0;;
            'l8: while (n_4_10130 < 7) {
                j_7273 = 5;;
                'l9: while (j_7273 < 7) {
                    'c9: {
                        q_7281 = self.g_RP_7141.get(n_4_10130);;
                        a_7278 = ((i64f(m::round(vg(&q_7281, j_7273))) + 1) as f64);;
                        if (m::abs(((x_7270 - self.f_ropeX_1115(q_7281, a_7278)) - 0.5)) > ((self.f_ropeW_1116(q_7281, a_7278) * 1.25) + 1.6)) {
                            break 'c9;
                        }
                        d_7275 = 0;;
                        'l10: while (d_7275 < 3) {
                            i_3_10110 = (((a_7278 + (d_7275 as f64)) * 128.0) + x_7270);;
                            if ((m_7283.getif(i_3_10110) == 5) || ((m_7283.getif(i_3_10110) == 3) && (x_7270 > 60.0))) {
                                m_7283.setif(i_3_10110, (if ((n_4_10130 == 4) || (n_4_10130 == 3)) { (if (d_7275 < 1) { 6 } else { 5 }) } else { 5 }));;
                                sh_7284.setif(i_3_10110, (if (d_7275 < 1) { 4 } else { (if (d_7275 < 2) { 2 } else { 0 }) }));;
                            }
                            d_7275 = d_7275 + 1;
                        }
                    }
                    j_7273 = j_7273 + 1;
                }
                n_4_10130 = n_4_10130 + 1;
            }
            x_7270 = x_7270 + 1.0;
        }
        n_5_10131 = 0;;
        'l11: while (n_5_10131 <= 70) {
            f_7276 = ((n_5_10131 as f64) / 70.0);;
            x_7270 = (119.0 - (33.0 * f_7276));;
            y_7271 = ((54.5 + (6.0 * f_7276)) - (1.2 * m::sin((f_7276 * 3.141592653589793))));;
            a_7278 = (4.0 - (1.6 * f_7276));;
            j_3_10143 = 0;;
            'l12: while ((j_3_10143 as f64) < a_7278) {
                i_4_10111 = ((i64f(m::round(((y_7271 + (j_3_10143 as f64)) - (a_7278 / 2.0)))) * 128) + i64f(m::round(x_7270)));;
                { let t28 = i_4_10111; let t29 = (if ((((j_3_10143 < 1) && (f_7276 > 0.12)) && (f_7276 < 0.66)) && (self.f_hsh_615_1(((i64f(m::round((x_7270 / 2.0))) as f64) * 1.3)) > 0.25)) { 6 } else { 10 }); m_7283.seti(t28, t29); };
                sh_7284.seti(i_4_10111, (if (j_3_10143 < 1) { 5 } else { (if (j_3_10143 < 2) { 3 } else { (if (j_3_10143 < 3) { 1 } else { 0 }) }) }));;
                j_3_10143 = j_3_10143 + 1;
            }
            n_5_10131 = n_5_10131 + 1;
        }
        (Arr::<[f64; 4]>::of(vec![[96.0, 58.0, -2.0, -4.0], [106.0, 56.0, 3.0, -5.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut q_7302: [f64; 4] = b0_;         n_6_10132 = 0;;
        'l13: while (n_6_10132 <= 5) {
            i_5_10112 = ((i64f(m::round((q_7302[1] + ((q_7302[3] * (n_6_10132 as f64)) / 5.0)))) * 128) + i64f(m::round((q_7302[0] + ((q_7302[2] * (n_6_10132 as f64)) / 5.0)))));;
            m_7283.seti(i_5_10112, 10);;
            sh_7284.seti(i_5_10112, (if (n_6_10132 > 3) { 5 } else { 3 }));;
            n_6_10132 = n_6_10132 + 1;
        }
 });
        i_6_10113 = 0;;
        'l14: while (i_6_10113 < 8192) {
            x_7270 = ((i_6_10113 % 128) as f64);;
            y_7271 = ((i32f(((i_6_10113 as f64) / 128.0)) | i32i(0)) as f64);;
            h_3_10118 = m_7283.geti(i_6_10113);;
            up_7288 = (if tr(y_7271) { m_7283.geti((i_6_10113 - 128)) } else { 0 });
            open_7289 = (if ((((((h_3_10118 != 0) && (h_3_10118 != 16)) && (h_3_10118 != 7)) && (h_3_10118 != 1)) && ((((up_7288 != h_3_10118) && !((up_7288 == 3) && (h_3_10118 == 6))) && !((up_7288 == 6) && ((h_3_10118 == 3) || (h_3_10118 == 4)))) && (up_7288 != 16))) && !((up_7288 == 3) || ((((up_7288 == 4) && (h_3_10118 == 6)) && (y_7271 > 20.0)) && !(self.g_G_7138.r().hn_.r().geti(i_6_10113) != 0)))) { 1 } else { 0 });
            self.g_G_7138.r().ed_.r().seti(i_6_10113, open_7289);;
            { let t30 = (self.g_G_7138.r().z_.get()); let t31 = i_6_10113; let t32 = (if (h_3_10118 == 0) { 1.0 } else { (if (h_3_10118 == 15) { 0.85 } else { (if (h_3_10118 == 1) { (if (y_7271 > 40.0) { 0.72 } else { 0.95 }) } else { (if (h_3_10118 == 2) { 0.8 } else { (if (h_3_10118 == 7) { 0.84 } else { (if (h_3_10118 == 3) { (0.62 - ((y_7271 - 17.0) * 0.004)) } else { (if (h_3_10118 == 5) { (0.86 - ((y_7271 - 15.0) * 0.014)) } else { (if (h_3_10118 == 4) { (if ((((x_7270 > 98.0) && (y_7271 > 34.0)) && (self.f_colAt_1122(&self.g_COF_7151, x_7270) >= 0)) && (y_7271 >= (self.g_COF_7151.clone().get(self.f_colAt_1122(&self.g_COF_7151, x_7270)))[2])) { 0.26 } else { 0.56 }) } else { (if (h_3_10118 == 16) { (0.16 + ((63.0 - y_7271) * 0.028)) } else { (if (h_3_10118 == 8) { 0.2 } else { (if (h_3_10118 == 10) { 0.12 } else { (if ((x_7270 > 98.0) && (y_7271 > 33.0)) { 0.26 } else { 0.58 }) }) }) }) }) }) }) }) }) }) }) }); t30.set(t31, t32); };
            a_7278 = ((if (h_3_10118 == 7) { 3 } else { (if (h_3_10118 == 5) { 2 } else { (if (x_7270 < 60.0) { (if (y_7271 < 24.0) { 3 } else { 2 }) } else { 3 }) }) }) as f64);;
            if ((h_3_10118 == 3) && (sh_7284.geti(i_6_10113) == 0)) {
                a_7278 = 1.0;;
            }
            if ((y_7271 > 47.0) && (h_3_10118 != 16)) {
                a_7278 = m::min(a_7278, 2.0);;
            }
            if (open_7289 != 0) {
                a_7278 = 3.0;;
            }
            self.g_G_7138.r().L_.r().at(0).set(i_6_10113, a_7278);;
            b_7279 = ((28.0 + ((x_7270 - 76.0) * (-0.09))) + ((if (x_7270 > 92.0) { 3 } else { 0 }) as f64));;
            a_7278 = ((if ((x_7270 >= 58.0) && (y_7271 < b_7279)) { 3 } else { (if ((x_7270 >= 58.0) && (y_7271 < (b_7279 + 1.5))) { 2 } else { (if (h_3_10118 == 7) { 3 } else { (if (h_3_10118 == 1) { 2 } else { (if (h_3_10118 == 16) { (if (m::abs((x_7270 - 29.5)) < ((12.0 - ((y_7271 - 49.0) * 0.9)) + (2.5 * m::sin((y_7271 * 2.9))))) { 2 } else { 1 }) } else { (if (x_7270 < 58.0) { (if (y_7271 < (self.f_rimL_1117(x_7270) + 1.2)) { 3 } else { (if (y_7271 < 23.0) { 1 } else { 1 }) }) } else { 1 }) }) }) }) }) }) as f64);;
            if (((h_3_10118 == 3) && (sh_7284.geti(i_6_10113) < 2)) && (a_7278 < 2.0)) {
                a_7278 = 0.0;;
            }
            if ((((h_3_10118 == 3) && (x_7270 > self.f_archL_1119(30.0))) && (y_7271 > 24.0)) && (y_7271 < 27.0)) {
                a_7278 = 2.0;;
            }
            if ((h_3_10118 == 1) && (y_7271 > 40.0)) {
                a_7278 = 2.0;;
            }
            if ((open_7289 != 0) && (a_7278 < 2.0)) {
                a_7278 = 2.0;;
            }
            if (((y_7271 > 50.0) && (h_3_10118 != 16)) && !(open_7289 != 0)) {
                a_7278 = m::min(a_7278, 1.0);;
            }
            self.g_G_7138.r().L_.r().at(1).set(i_6_10113, a_7278);;
            a_7278 = ((if (h_3_10118 == 7) { 2 } else { (if (h_3_10118 == 1) { 1 } else { (if (h_3_10118 == 5) { 1 } else { (if (h_3_10118 == 4) { (if (sh_7284.geti(i_6_10113) > 2) { 2 } else { 0 }) } else { (if (h_3_10118 == 3) { (if ((x_7270 > 42.0) && (sh_7284.geti(i_6_10113) > 2)) { 2 } else { (if (sh_7284.geti(i_6_10113) > 3) { 1 } else { 0 }) }) } else { (if (h_3_10118 == 16) { 1 } else { (if ((h_3_10118 == 8) || (h_3_10118 == 10)) { (if (sh_7284.geti(i_6_10113) > 3) { 3 } else { 1 }) } else { 1 }) }) }) }) }) }) }) as f64);;
            if (h_3_10118 == 16) {
                a_7278 = ((if (m::abs((x_7270 - 76.0)) < ((25.0 - ((y_7271 - 52.0) * 1.4)) + (3.0 * m::sin((y_7271 * 2.9))))) { 3 } else { (if (m::abs((x_7270 - 76.0)) < (38.0 + (4.0 * m::sin((y_7271 * 1.9))))) { 2 } else { 1 }) }) as f64);;
            }
            if (h_3_10118 == 6) {
                a_7278 = ((if (sh_7284.geti(i_6_10113) > 3) { 2 } else { 1 }) as f64);;
            }
            if (open_7289 != 0) {
                a_7278 = 3.0;;
            }
            self.g_G_7138.r().L_.r().at(2).set(i_6_10113, a_7278);;
            i_6_10113 = i_6_10113 + 1;
        }
        x_7270 = 0.0;;
        'l15: while (x_7270 < 128.0) {
            d_7275 = 99;;
            y_7271 = 0.0;;
            'l16: while (y_7271 < 64.0) {
                'c16: {
                    i_7_10114 = ((y_7271 * 128.0) + x_7270);;
                    h_4_10119 = m_7283.getif(i_7_10114);;
                    if ((self.g_G_7138.r().ed_.r().getif(i_7_10114) != 0) || ((h_4_10119 == 6) && (sh_7284.getif(i_7_10114) > 3))) {
                        d_7275 = 0;;
                    } else {
                        d_7275 = d_7275 + 1;
                    }
                    if (h_4_10119 == 15) {
                        a_7278 = ((80.5 + ((16.0 - y_7271) * 0.7)) + (if (y_7271 < 13.0) { ((13.0 - y_7271) * 1.6) } else { 0.0 }));;
                        b_7279 = (10.8 - ((16.0 - y_7271) * 1.25));;
                        self.g_G_7138.r().pp_.r().setf(i_7_10114, ((y_7271 - 9.0) * 6.0));;
                        self.g_G_7138.r().pb_.r().setif(i_7_10114, (30 + (i64f(m::round((((x_7270 - a_7278) / b_7279) * 6.0))) * 2)));;
                    }
                    if (((!(h_4_10119 != 0) || (h_4_10119 == 7)) || (h_4_10119 == 16)) || (h_4_10119 == 15)) {
                        break 'c16;
                    }
                    n_7_10133 = self.f_wnoise_616_0((x_7270 * 0.4), (y_7271 * 0.3));;
                    r_3_10106 = self.f_hsh_615_1(((((i32f(x_7270) >> (1 & 31)) as f64) * 7.1) + (((i32f(y_7271) >> (1 & 31)) as f64) * 13.3)));;
                    if (h_4_10119 == 1) {
                        self.g_G_7138.r().sn_.r().setf(i_7_10114, (0.3 + (0.5 * n_7_10133)));;
                        self.g_G_7138.r().ha_.r().setf(i_7_10114, 1.4);;
                        break 'c16;
                    }
                    if (h_4_10119 == 5) {
                        self.g_G_7138.r().sn_.r().setf(i_7_10114, 1.4);;
                        break 'c16;
                    }
                    self.g_G_7138.r().sn_.r().setf(i_7_10114, (if (d_7275 < 1) { (0.1 + (0.2 * n_7_10133)) } else { (if (h_4_10119 == 2) { (if (sh_7284.getif(i_7_10114) > 2) { (0.4 + (0.4 * n_7_10133)) } else { 1.4 }) } else { ((((0.3 + ((d_7275 as f64) * 0.16)) + ((n_7_10133 - 0.5) * 0.5)) + (if ((h_4_10119 == 3) || (h_4_10119 == 4)) { 0.25 } else { 0.0 })) + (if (h_4_10119 == 6) { (-0.1) } else { 0.0 })) }) }));;
                    self.g_G_7138.r().sl_.r().setf(i_7_10114, (if (d_7275 < 1) { (0.2 + (0.3 * n_7_10133)) } else { (((0.62 + ((d_7275 as f64) * 0.22)) + ((n_7_10133 - 0.5) * 0.4)) + (if (h_4_10119 == 2) { 0.3 } else { 0.0 })) }));;
                    self.g_G_7138.r().ha_.r().setf(i_7_10114, (if (d_7275 < 1) { (0.15 + (0.5 * r_3_10106)) } else { (if (((d_7275 as f64) < 2.6) && (h_4_10119 != 2)) { (0.45 + (0.8 * r_3_10106)) } else { (if ((h_4_10119 == 2) && (r_3_10106 > 0.6)) { 0.9 } else { 1.6 }) }) }));;
                    if (y_7271 > 47.0) {
                        { let t33 = (self.g_G_7138.r().fl_.get()); let t34 = i_7_10114; let t35 = (if (h_4_10119 == 8) { (0.25 + (self.f_clamp_2_0((((self.f_shore_1120(x_7270) + 4.0) - y_7271) / 7.0), 0, 1) * 1.3)) } else { (if (h_4_10119 == 10) { (0.6 + ((61.0 - y_7271) * 0.09)) } else { (((((self.f_shore_1120(x_7270) + 0.5) - y_7271) / 4.0) + (if (h_4_10119 == 6) { 0.15 } else { 0.0 })) + (if (x_7270 > 98.0) { ((62.0 - y_7271) / 9.0) } else { 0.0 })) }) }); t33.setf(t34, t35); };
                    }
                }
                y_7271 = y_7271 + 1.0;
            }
            x_7270 = x_7270 + 1.0;
        }
        i_8_10115 = 0;;
        'l17: while (i_8_10115 < 8192) {
            'c17: {
                if (((m_7283.geti(i_8_10115) == 16) || (self.g_G_7138.r().fl_.r().get(i_8_10115) < 1.3)) || (y_7271 > 50.0)) {
                    x_7270 = ((i_8_10115 % 128) as f64);;
                    y_7271 = ((i32f(((i_8_10115 as f64) / 128.0)) | i32i(0)) as f64);;
                    if (y_7271 < 47.0) {
                        break 'c17;
                    }
                    a_7278 = ((x_7270 - 76.0) / 1.9);;
                    b_7279 = ((y_7271 - 52.0) * 1.25);;
                    r_4_10107 = m::sqrt(((a_7278 * a_7278) + (b_7279 * b_7279)));;
                    { let t36 = (self.g_G_7138.r().pp_.get()); let t37 = i_8_10115; let t38 = ((r_4_10107 * 3.1) + (self.f_wnoise_616_0((x_7270 * 0.11), (y_7271 * 0.35)) * 14.0)); t36.set(t37, t38); };
                    { let t39 = (self.g_G_7138.r().pp_.get()); let t40 = i_8_10115; let t41 = self.f_m1_619(self.g_G_7138.r().pp_.r().get(i_8_10115), 64); t39.set(t40, t41); };
                    v_3_10122 = (1.0 + (0.5 * self.f_wnoise_616_0((x_7270 * 0.06), (y_7271 * 0.25))));;
                    v_3_10122 = (v_3_10122 + ((2.3 * m::exp((((-r_4_10107) * r_4_10107) / 70.0))) + (if (m::abs(((x_7270 - 29.5) - (1.5 * m::sin((y_7271 * 2.3))))) < ((6.5 - ((y_7271 - 49.0) * 0.45)) - ((y_7271 % 2.0) * 1.5))) { 0.9 } else { 0.0 })));;
                    if (y_7271 > 60.0) {
                        v_3_10122 = (v_3_10122 - 0.4);;
                    }
                    if (((y_7271 - self.f_shore_1120(x_7270)) < 1.2) && (x_7270 < 56.0)) {
                        v_3_10122 = (v_3_10122 - 0.8);;
                    }
                    self.g_G_7138.r().pb_.r().set(i_8_10115, v_3_10122);;
                    self.g_G_7138.r().pa_.r().set(i_8_10115, (0.35 + (1.5 * m::exp(((-r_4_10107) / 9.0)))));;
                    if ((x_7270 < 52.0) && (y_7271 > 53.0)) {
                        self.g_G_7138.r().pa_.r().set(i_8_10115, m::min(self.g_G_7138.r().pa_.r().get(i_8_10115), 0.42));;
                    }
                    { let t42 = (self.g_G_7138.r().ip_.get()); let t43 = i_8_10115; let t44 = (self.f_clamp_2_2(((1.25 - (r_4_10107 / 34.0)) + (if ((y_7271 - self.f_shore_1120(x_7270)) < 2.0) { (-0.25) } else { 0.0 })), 0.3, 1.4) + (0.36 * (self.f_wnoise_616_0((x_7270 * 0.13), (y_7271 * 0.4)) - 0.5))); t42.set(t43, t44); };
                    a_7278 = m::abs((self.f_wfbm_617((x_7270 * 0.05), ((y_7271 * 0.16) + 5.0)) - 0.5));;
                    { let t45 = (self.g_G_7138.r().ik_.get()); let t46 = i_8_10115; let t47 = (if (a_7278 < 0.012) { 5 } else { (if (self.f_wnoise_616_0((x_7270 * 0.07), ((y_7271 * 0.3) + 20.0)) > 0.55) { 4 } else { 3 }) }); t45.seti(t46, t47); };
                }
            }
            i_8_10115 = i_8_10115 + 1;
        }
        { let t48 = self.g_G_7138.get(); let t49 = (Ta::<f32>::new(((80 * 64) as f64))).fill(9.0, f64::NAN, f64::NAN); t48.ft_.set(t49); };
        self.g_G_7138.r().fq_.set(Ta::<f32>::new(((80 * 64) as f64)));;
        self.g_G_7138.r().fc_.set(Ta::<u8>::new(((80 * 64) as f64)));;
        self.g_G_7138.r().fb_.set(Ta::<f32>::new(((80 * 64) as f64)));;
        { let t50 = self.g_G_7138.get(); let t51 = (Ta::<f32>::new(((80 * 64) as f64))).fill(9.0, f64::NAN, f64::NAN); t50.fi_.set(t51); };
        self.g_G_7138.r().fs_.set(Ta::<u8>::new(((80 * 64) as f64)));;
        QS_7290 = self.g_RP_7141.clone().map(|b0_: [f64; 7], b1_: i64| -> Arr<f64> { let mut q_7303: [f64; 7] = b0_;         let mut o_7304: Arr<f64> = <Arr<f64>>::u();
        let mut z_7305: f64 = f64::NAN;
        let mut y_7306: i64 = 0;
        let mut d_7307: f64 = f64::NAN;
        o_7304 = Arr::<f64>::of(vec![]);
        z_7305 = 0.0;
        y_7306 = 0;;
        'l18: while (y_7306 < 64) {
            let _ = o_7304.push(z_7305);
            d_7307 = (if ((y_7306 as f64) < q_7303[5]) { ((y_7306 - 13) as f64) } else { (if ((y_7306 as f64) < q_7303[6]) { (((y_7306 as f64) - q_7303[5]) + 2.5) } else { (((y_7306 as f64) - q_7303[6]) + 2.5) }) });;
            if (y_7306 > 14) {
                z_7305 = (z_7305 + (5.4 / m::sqrt((d_7307 + 1.5))));;
            }
            y_7306 = y_7306 + 1;
        }
        return o_7304.clone();
 });
        y_7271 = 15.0;;
        'l19: while (y_7271 < 55.0) {
            x_7270 = 20.0;;
            'l20: while (x_7270 < 62.0) {
                j_4_10144 = ((y_7271 * 80.0) + x_7270);;
                b_7279 = 9.0;;
                n_8_10134 = 0;;
                'l21: while (n_8_10134 < 7) {
                    q_3_10147 = self.g_RP_7141.get(n_8_10134);;
                    a_7278 = ((((x_7270 + 40.0) + 0.5) - self.f_ropeX_1115(q_3_10147, y_7271)) / self.f_ropeW_1116(q_3_10147, y_7271));;
                    v_4_10123 = (q_3_10147[4] + (m::abs(a_7278) * 0.5));;
                    if (v_4_10123 < b_7279) {
                        b_7279 = v_4_10123;;
                        d_7275 = n_8_10134;;
                        f_7276 = a_7278;;
                    }
                    n_8_10134 = n_8_10134 + 1;
                }
                if (b_7279 < 1.4) {
                    b_7279 = (b_7279 - (0.42 * (1.0 - self.f_smooth01_150_1(y_7271, 26, 34))));;
                }
                q_4_10148 = self.g_RP_7141.get(d_7275);;
                a_7278 = f_7276;;
                { let t52 = (self.g_G_7138.r().ft_.get()); let t53 = j_4_10144; let t54 = ((if (y_7271 < ((16.0 + (2.2 * m::sq((((x_7270 + 40.0) - 80.5) / 10.5)))) - (0.6 * self.f_hsh_615_1((((i32f(x_7270) >> (1 & 31)) as f64) * 3.1))))) { 9.0 } else { b_7279 }) + (if (b_7279 > 1.15) { ((b_7279 - 1.15) * 3.0) } else { 0.0 })); t52.setf(t53, t54); };
                self.g_G_7138.r().fq_.r().setf(j_4_10144, (QS_7290.at(d_7275).getf(y_7271) + ((d_7275 * 23) as f64)));;
                { let t55 = (self.g_G_7138.r().fc_.get()); let t56 = j_4_10144; let t57 = (i32i((((d_7275 * 13) + 8) + i64f(m::round((a_7278 * self.f_ropeW_1116(q_4_10148, y_7271)))))) & i32i(63)); t55.setif(t56, t57); };
                v_5_10124 = (if ((a_7278 > (-0.66)) && (a_7278 < 0.12)) { 4.1 } else { (if ((a_7278 > -1.0) && (a_7278 < 0.66)) { 2.5 } else { (if (m::abs(a_7278) < 1.2) { 1.3 } else { 0.4 }) }) });;
                if (y_7271 < 20.0) {
                    v_5_10124 = m::min(v_5_10124, (1.7 + ((y_7271 - 16.0) * 0.6)));;
                }
                if ((y_7271 > 18.0) && (y_7271 < 28.0)) {
                    v_5_10124 = m::max(v_5_10124, 2.3);;
                }
                n_9_10135 = 5;;
                'l22: while (n_9_10135 < 7) {
                    if (((y_7271 >= vg(&q_4_10148, n_9_10135)) && (y_7271 < (vg(&q_4_10148, n_9_10135) + 2.2))) && (m::abs(a_7278) < 0.85)) {
                        v_5_10124 = 4.5;;
                    }
                    n_9_10135 = n_9_10135 + 1;
                }
                self.g_G_7138.r().fb_.r().setf(j_4_10144, v_5_10124);;
                x_7270 = x_7270 + 1.0;
            }
            y_7271 = y_7271 + 1.0;
        }
        x_7270 = 24.0;;
        'l23: while (x_7270 < 60.0) {
            d_2_10150 = 0;;
            b_7279 = 99.0;;
            n_10_10136 = 0;;
            'l24: while (n_10_10136 < 7) {
                a_7278 = m::abs((((x_7270 + 40.0) + 0.5) - self.f_ropeX_1115(self.g_RP_7141.get(n_10_10136), 30.0)));;
                if (a_7278 < b_7279) {
                    b_7279 = a_7278;;
                    d_2_10150 = n_10_10136;;
                }
                n_10_10136 = n_10_10136 + 1;
            }
            q_5_10149 = self.g_RP_7141.get(d_2_10150);;
            r_5_10108 = [(15.6 + (0.8 * self.f_hsh_615_1(x_7270))), (q_5_10149[5] + 0.5), (q_5_10149[6] + 0.5), 56.0];;
            h_5_10120 = (0.3 + (0.72 * self.f_hsh_615_1((((i32f(x_7270) >> (1 & 31)) as f64) * 3.7))));;
            y_7271 = 15.0;;
            'l25: while (y_7271 < 55.0) {
                n_11_10137 = (if (y_7271 < r_5_10108[1]) { 0 } else { (if (y_7271 < r_5_10108[2]) { 1 } else { 2 }) });;
                j_5_10145 = ((y_7271 * 80.0) + x_7270);;
                f_2_10140 = ((y_7271 - vg(&r_5_10108, n_11_10137)) / (vg(&r_5_10108, (n_11_10137 + 1)) - vg(&r_5_10108, n_11_10137)));;
                a_7278 = ((m::abs(((((x_7270 + 40.0) + 0.5) - 79.0) + ((y_7271 - 16.0) * 0.03))) - 11.0) - ((y_7271 - 16.0) * 0.16));;
                { let t58 = (self.g_G_7138.r().fi_.get()); let t59 = j_5_10145; let t60 = (if (f_2_10140 < 0.0) { 9.0 } else { ((((f_2_10140 / (h_5_10120 * (0.75 + (0.25 * (n_11_10137 as f64))))) + 0.08) + (m::max(0.0, a_7278) * 0.3)) + ((if (m::abs((((x_7270 + 40.0) + 0.5) - self.f_ropeX_1115(self.g_RP_7141.get(0), y_7271))) < 2.4) { 2 } else { 0 }) as f64)) }); t58.setf(t59, t60); };
                { let t61 = (self.g_G_7138.r().fs_.get()); let t62 = j_5_10145; let t63 = self.f_clamp_2_1(i64f(m::round((((1.0 + (3.0 * self.f_hsh_615_1((x_7270 * 1.9)))) + (if tr((x_7270 % 2.0)) { 0.8 } else { (-0.3) })) - (f_2_10140 * 0.6)))), 1, 5); t61.setif(t62, t63); };
                y_7271 = y_7271 + 1.0;
            }
            x_7270 = x_7270 + 1.0;
        }
        self.g_G_7138.r().af_.set(Arr::<[f64; 4]>::of(vec![]));;
        y_7271 = 26.0;;
        'l26: while (y_7271 < 49.0) {
            x_7270 = 24.0;;
            'l27: while (x_7270 < 35.0) {
                'c27: {
                    i_9_10116 = ((y_7271 * 128.0) + x_7270);;
                    if ((m_7283.getif(i_9_10116) != 7) && (m_7283.getif(i_9_10116) != 1)) {
                        break 'c27;
                    }
                    f_3_10141 = ((y_7271 - 26.0) / 23.0);;
                    a_7278 = (m::abs(((x_7270 - 29.5) + (0.7 * m::sin((y_7271 * 0.2))))) / (2.2 + (1.6 * f_3_10141)));;
                    if (a_7278 < 1.5) {
                        let _ = self.g_G_7138.r().af_.r().push([i_9_10116, (30.0 * m::sqrt((f_3_10141 + 0.1))), ((i32f((x_7270 * 3.0)) & i32i(63)) as f64), a_7278]);
                    }
                }
                x_7270 = x_7270 + 1.0;
            }
            y_7271 = y_7271 + 1.0;
        }
        self.g_G_7138.r().rb_.set(Arr::<[f64; 5]>::of(vec![[0.02, 105.0, 15.0, 43.0, 0.4], [0.1, 53.0, 18.0, 32.0, (-0.7)], [0.1, 57.0, 34.0, 53.0, (-0.6)], [0.45, 112.0, 14.0, 45.0, 0.6], [0.5, 9.0, 18.0, 52.0, 1.0], [0.6, 121.0, 13.0, 34.0, (-0.4)], [0.72, 46.0, 20.0, 50.0, 0.8], [0.8, 3.0, 17.0, 52.0, (-0.6)], [0.55, 117.0, 40.0, 60.0, 0.5]]));;
        self.g_G_7138.r().surf_.set(Ta::<f32>::new(128.0));;
        x_7270 = 0.0;;
        'l28: while (x_7270 < 128.0) {
            { let t64 = (self.g_G_7138.r().surf_.get()); let t65 = x_7270; let t66 = self.f_shore_1120(x_7270); t64.setf(t65, t66); };
            x_7270 = x_7270 + 1.0;
        }
    }

    fn f_ease__1133_0(&self, w_7310: &Ta<f64>, n_7311: i64, dt_7312: f64, T_7313: i64) {
        let mut z_7314: i64 = 0;
        let mut t_7315: f64 = f64::NAN;
        let mut i_7316: f64 = f64::NAN;
        if (w_7310.get(n_7311) >= 1.0) {
            return;
        }
        t_7315 = m::min(1.0, (w_7310.get(n_7311) + (dt_7312 / (T_7313 as f64))));;
        i_7316 = ((1.0 - t_7315) / (1.0 - w_7310.get(n_7311)));;
        z_7314 = 0;;
        'l1: while (z_7314 < w_7310.len()) {
            { let t0 = z_7314; let t1 = w_7310.get(t0); let t2 = (t1 * i_7316); w_7310.set(t0, t2);  };
            z_7314 = z_7314 + 1;
        }
        w_7310.set(n_7311, t_7315);;
    }

    fn f_ease__1133_1(&self, w_7310: &Arr<f64>, n_7311: f64, dt_7312: f64, T_7313: i64) {
        let mut z_7314: i64 = 0;
        let mut t_7315: f64 = f64::NAN;
        let mut i_7316: f64 = f64::NAN;
        if (w_7310.getf(n_7311) >= 1.0) {
            return;
        }
        t_7315 = m::min(1.0, (w_7310.getf(n_7311) + (dt_7312 / (T_7313 as f64))));;
        i_7316 = ((1.0 - t_7315) / (1.0 - w_7310.getf(n_7311)));;
        z_7314 = 0;;
        'l1: while (z_7314 < w_7310.len()) {
            { let t0 = z_7314; let t1 = w_7310.get(t0); let t2 = (t1 * i_7316); w_7310.set(t0, t2);  };
            z_7314 = z_7314 + 1;
        }
        w_7310.setf(n_7311, t_7315);;
    }

    fn f_state_1135(&self, k_7320: &R<S8>, s_7321: &R<S5>, o_7322: &R<S0>) -> Sym {
        let mut sc_7323: Sym = Sym(0);
        let mut n_7324: f64 = f64::NAN;
        let mut i_7325: i64 = 0;
        let mut j_7326: i64 = 0;
        let mut w_7327: i64 = 0;
        let mut q_7328: Sym = Sym(0);
        let mut dt_7329: f64 = f64::NAN;
        let mut a_7330: Arr<f64> = <Arr<f64>>::u();
        let mut b_7331: [f64; 3] = <[f64; 3]>::u();
        let mut t_7332: f64 = f64::NAN;
        let mut v_7333: f64 = f64::NAN;
        let mut z_7334: i64 = 0;
        let mut j_2_10154: i64 = 0;
        let mut j_3_10155: i64 = 0;
        let mut j_4_10156: i64 = 0;
        let mut v_3_10158: f64 = f64::NAN;
        let mut q_3_10160: Sym = Sym(0);
        let mut w_3_10162: i64 = 0;
        let mut t_3_10164: f64 = f64::NAN;
        sc_7323 = (if (o_7322.page_.get().some() && (self.g_NUM_7132.dg(o_7322.page_.get())).some()) { o_7322.page_.get() } else { (if (o_7322.wx_.get() == Sym(134)) { Sym(134) } else { (if (o_7322.wx_.get() == Sym(132)) { Sym(132) } else { (if (o_7322.wx_.get() == Sym(131)) { Sym(131) } else { (if (o_7322.wx_.get() == Sym(130)) { Sym(130) } else { (if (o_7322.wind_.get() > 22.0) { Sym(135) } else { Sym(133) }) }) }) }) }) });
        n_7324 = { let t0 = ({ let t1: f64 = 0.0; let t2: f64 = 1.0; let t3: f64 = 2.0; R::new(S19 { d: [Cell::new(t1), Cell::new(t2), Cell::new(t3)], x: Default::default() }) }).dg(o_7322.tod_.get()); if tr(t0) { t0 } else { 0.0 } };
        dt_7329 = k_7320.dt_.get();
        if !s_7321.wt_.get().some() {
            s_7321.wt_.set(Ta::<f64>::new(12.0));;
            s_7321.wt_.r().seti({ let x_ = sc_7323; self.g_WX_7127.index_by(|y| *y == x_) }, 1);;
            s_7321.hw_.set(Arr::<f64>::of(vec![0.0; 3 as usize]));;
            s_7321.hw_.r().setf(n_7324, 1.0);;
            s_7321.g_.set(Ta::<f64>::new(8.0));;
            s_7321.d[16].set(1.0);;
            s_7321.sc_.set(sc_7323);;
            s_7321.d[17].set(n_7324);;
            s_7321.d[18].set(99.0);;
            s_7321.d[19].set(((k_7320.t_.get() / 6.0) % 1.0));;
            s_7321.d[20].set(((k_7320.t_.get() * 20.0) % 128.0));;
            s_7321.d[21].set(((k_7320.t_.get() * 5.0) % 64.0));;
            s_7321.d[22].set(((k_7320.t_.get() * 5.0) % 1024.0));;
            s_7321.d[23].set(((k_7320.t_.get() * 1.5) % 2048.0));;
            s_7321.d[5].set((k_7320.t_.get() * 1.1));;
            s_7321.d[24].set(-1.0);;
            s_7321.d[25].set(0.0);;
            s_7321.d[26].set((4.0 + 1e-9));;
            s_7321.d[27].set(0.0);;
            s_7321.ev_.set(R::new(S11 {  }));;
            s_7321.d[28].set(99.5);;
            s_7321.d[29].set(99.5);;
            s_7321.d[30].set(99.5);;
            s_7321.d[31].set(99.5);;
            s_7321.d[32].set(99.5);;
            s_7321.d[33].set(99.5);;
            s_7321.d[34].set(99.5);;
        }
        if (s_7321.sc_.get() != sc_7323) {
            if ((((sc_7323 == Sym(133)) || (sc_7323 == Sym(136))) && ((s_7321.sc_.get() == Sym(132)) || (s_7321.sc_.get() == Sym(137)))) && (s_7321.d[18].get() > 6.0)) {
                s_7321.d[24].set(0.0);;
            } else {
                if ((sc_7323 != Sym(133)) && (sc_7323 != Sym(136))) {
                    s_7321.d[24].set(-1.0);;
                }
            }
            s_7321.sc_.set(sc_7323);;
            s_7321.d[18].set(0.0);;
        }
        s_7321.d[17].set(n_7324);;
        {  let t4 = s_7321.d[18].get(); let t5 = (t4 + dt_7329); s_7321.d[18].set(t5);  };
        self.f_ease__1133_0(&s_7321.wt_.get(), { let x_ = sc_7323; self.g_WX_7127.index_by(|y| *y == x_) }, dt_7329, 10);
        self.f_ease__1133_1(&s_7321.hw_.get(), n_7324, dt_7329, 12);
        self.g_HW_7160.set(s_7321.hw_.get());;
        j_7326 = 0;;
        'l1: while (j_7326 < self.g_KEYS_7133.len()) {
            v_7333 = 0.0;;
            q_7328 = self.g_KEYS_7133.get(j_7326);;
            w_7327 = 0;;
            'l2: while (w_7327 < 12) {
                if (s_7321.wt_.r().get(w_7327) > 0.0) {
                    v_7333 = (v_7333 + ({ let t6 = (self.g_NUM_7132.dg(self.g_WX_7127.get(w_7327))).dg(q_7328); if tr(t6) { t6 } else { 0.0 } } * s_7321.wt_.r().get(w_7327)));;
                }
                w_7327 = w_7327 + 1;
            }
            self.g_P_7157.ds(q_7328, v_7333);;
            j_7326 = j_7326 + 1;
        }
        j_2_10154 = 0;;
        'l3: while (j_2_10154 < 8) {
            q_3_10160 = self.g_SLOW_7134.get(j_2_10154);;
            t_7332 = { let t7 = self.g_NUM_7132.dg(sc_7323).dg(q_3_10160); if tr(t7) { t7 } else { 0.0 } };;
            v_3_10158 = s_7321.g_.r().get(j_2_10154);;
            if tr(s_7321.d[16].get()) {
                v_3_10158 = t_7332;;
            } else {
                if (s_7321.d[18].get() > ((if ((j_2_10154 > 5) || ((j_2_10154 == 4) && (t_7332 > v_3_10158))) { 2 } else { 4 }) as f64)) {
                    v_3_10158 = (if (v_3_10158 < t_7332) { m::min(t_7332, (v_3_10158 + (dt_7329 / vg(&self.g_UP_7135, j_2_10154)))) } else { m::max(t_7332, (v_3_10158 - (dt_7329 / (vg(&self.g_UP_7135, j_2_10154) + (if (j_2_10154 > 6) { ((9.0 * self.g_P_7157.d[0].get()) + 5.0) } else { 0.0 }))))) });;
                }
            }
            s_7321.g_.r().set(j_2_10154, v_3_10158);;
            self.g_P_7157.ds(q_3_10160, v_3_10158);;
            j_2_10154 = j_2_10154 + 1;
        }
        s_7321.d[16].set(0.0);;
        {  let t8 = s_7321.d[19].get(); let t9 = (t8 + (dt_7329 / (6.5 - (1.5 * self.g_P_7157.d[1].get())))); s_7321.d[19].set(t9);  };
        {  let t10 = self.f_m1_619((s_7321.d[20].get() + (dt_7329 * (14.5 + (3.5 * self.g_P_7157.d[2].get())))), 128); s_7321.d[20].set(t10); };
        {  let t11 = self.f_m1_619((s_7321.d[21].get() + (dt_7329 * ((4.5 + (2.5 * self.g_P_7157.d[2].get())) + (3.0 * self.g_P_7157.d[3].get())))), 64); s_7321.d[21].set(t11); };
        {  let t12 = s_7321.d[22].get(); let t13 = (t12 + (dt_7329 * (3.5 + (3.0 * self.g_P_7157.d[2].get())))); s_7321.d[22].set(t13);  };
        {  let t14 = s_7321.d[23].get(); let t15 = (t14 + (dt_7329 * ((1.2 + (7.0 * self.g_P_7157.d[3].get())) + (2.0 * self.g_P_7157.d[4].get())))); s_7321.d[23].set(t15);  };
        {  let t16 = s_7321.d[5].get(); let t17 = (t16 + (dt_7329 * (0.9 + (1.6 * self.g_P_7157.d[3].get())))); s_7321.d[5].set(t17);  };
        self.g_HS_7162.set(Arr::<f64>::of(vec![]));;
        j_3_10155 = 0;;
        'l4: while (j_3_10155 < 8) {
            let _ = self.g_CUR_7159.at(j_3_10155).fill(0.0);
            j_3_10155 = j_3_10155 + 1;
        }
        i_7325 = 0;;
        'l5: while (i_7325 < 3) {
            'c5: {
                if (s_7321.hw_.r().get(i_7325) < 0.001) {
                    break 'c5;
                }
                let _ = self.g_HS_7162.r().push((i_7325 as f64));
                j_4_10156 = 0;;
                'l6: while (j_4_10156 < 8) {
                    a_7330 = self.g_SK_7158.at(i_7325).get(j_4_10156);;
                    let _ = a_7330.fill(0.0);
                    w_3_10162 = 0;;
                    'l7: while (w_3_10162 < 12) {
                        if (s_7321.wt_.r().get(w_3_10162) > 0.001) {
                            b_7331 = (self.g_LT_7136.dg(self.g_WX_7127.get(w_3_10162))).at(i_7325).get(j_4_10156);;
                            t_3_10164 = s_7321.wt_.r().get(w_3_10162);;
                            {  let t18 = a_7330.get(0); let t19 = (t18 + (b_7331[0] * t_3_10164)); a_7330.set(0, t19);  };
                            {  let t20 = a_7330.get(1); let t21 = (t20 + (b_7331[1] * t_3_10164)); a_7330.set(1, t21);  };
                            {  let t22 = a_7330.get(2); let t23 = (t22 + (b_7331[2] * t_3_10164)); a_7330.set(2, t23);  };
                        }
                        w_3_10162 = w_3_10162 + 1;
                    }
                    z_7334 = 0;;
                    'l8: while (z_7334 < 3) {
                        { let t24 = self.g_CUR_7159.get(j_4_10156); let t25 = z_7334; let t26 = t24.get(t25); let t27 = (t26 + (a_7330.get(z_7334) * s_7321.hw_.r().get(i_7325))); t24.set(t25, t27);  };
                        z_7334 = z_7334 + 1;
                    }
                    j_4_10156 = j_4_10156 + 1;
                }
            }
            i_7325 = i_7325 + 1;
        }
        return sc_7323;
    }

    fn f_events_1161(&self, s_7641: &R<S5>, dt_7642: f64) {
        let mut i_7643: i64 = 0;
        let mut q_7644: Sym = Sym(0);
        let mut L_7645: Arr<Sym> = <Arr<Sym>>::u();
        L_7645 = self.g_EV_7199.dg(s_7641.sc_.get());
        i_7643 = 0;;
        'l1: while (i_7643 < 7) {
            if (s_7641.dg(self.g_EVK_7200.get(i_7643)) < 90.0) {
                { let t0 = self.g_EVK_7200.get(i_7643); let t1 = s_7641.dg(t0); let t2 = (t1 + dt_7642); s_7641.ds(t0, t2);  };
            }
            i_7643 = i_7643 + 1;
        }
        {  let t3 = s_7641.d[26].get(); let t4 = (t3 - dt_7642); s_7641.d[26].set(t4);  };
        if (s_7641.d[26].get() <= 0.0) {
            q_7644 = L_7645.getf((s_7641.d[27].get() % (L_7645.len() as f64)));;
            {  let t5 = s_7641.d[27].get(); let n_ = t5 + 1.0; s_7641.d[27].set(n_);  };
            if ((q_7644 == Sym(138)) && (self.g_HW_7160.r().get(2) > 0.5)) {
                q_7644 = Sym(139);;
            }
            if (s_7641.dg(q_7644) > 14.0) {
                s_7641.ds(q_7644, 0.0);;
            }
            {  let t6 = (9.0 + (3.0 * self.f_hsh_615_1((s_7641.d[27].get() * 3.7)))); s_7641.d[26].set(t6); };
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

    fn f_make_595(&self, c_3777: &R<S24>) -> R<S12> {
        let mut f_3778: R<S12> = <R<S12>>::u();
        f_3778 = R::new(S12 { m_: JC::new(<R<S25>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(143)) { 1.0 } else { (if (c_3777.size_.get() == Sym(144)) { 0.66 } else { (if (c_3777.size_.get() == Sym(141)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_wt_1140(&self, s_7390: &R<S5>, n_7391: Sym) -> f64 {
        return s_7390.wt_.r().get({ let x_ = n_7391; self.g_WX_7127.index_by(|y| *y == x_) });
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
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
        let mut i_2_8946: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8946 = (K_3783 - 1);;
        'l2: while (i_2_8946 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8946) * ((i_2_8946 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8946);;
            o_3795.set(i_2_8946, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8946 = i_2_8946 - 1;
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
        let mut j_2_8930: i64 = 0;
        let mut f_2_8931: f64 = f64::NAN;
        let mut g_2_8932: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8931 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8932 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8930 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8931)) + (l_g_NZ_3703.get((a_3745 + j_2_8930)) * f_2_8931)) * (1.0 - g_2_8932)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8931)) + (l_g_NZ_3703.get((b_3746 + j_2_8930)) * f_2_8931)) * g_2_8932));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S12>) {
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
        let mut m_3824: R<S25> = <R<S25>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8949: i64 = 0;
        let mut y_3_8950: i64 = 0;
        let mut y_4_8951: i64 = 0;
        let mut y_5_8952: i64 = 0;
        let mut y_6_8953: i64 = 0;
        let mut x_3_8955: i64 = 0;
        let mut x_4_8956: i64 = 0;
        let mut x_5_8957: i64 = 0;
        let mut d_3_8959: f64 = f64::NAN;
        let mut c_3_8961: i64 = 0;
        let mut c_4_8962: i64 = 0;
        let mut c_5_8963: i64 = 0;
        let mut b_3_8965: f64 = f64::NAN;
        let mut a_3_8967: f64 = f64::NAN;
        let mut a_4_8968: f64 = f64::NAN;
        let mut i_3_8970: i64 = 0;
        let mut i_4_8971: i64 = 0;
        let mut i_5_8972: i64 = 0;
        let mut p_3_8974: i64 = 0;
        let mut p_4_8975: f64 = f64::NAN;
        let mut j_3_8977: i64 = 0;
        let mut j_4_8978: i64 = 0;
        let mut q_3_8980: i64 = 0;
        let mut q_4_8981: f64 = f64::NAN;
        let mut g_3_8983: i64 = 0;
        let mut g_4_8984: f64 = f64::NAN;
        let mut g_5_8985: f64 = f64::NAN;
        let mut g_6_8986: f64 = f64::NAN;
        let mut g_7_8987: f64 = f64::NAN;
        let mut g_8_8988: f64 = f64::NAN;
        let mut e_3_8990: f64 = f64::NAN;
        let mut e_4_8991: R<S26> = <R<S26>>::u();
        let mut hi_3_8994: f64 = f64::NAN;
        let mut lo_3_8996: f64 = f64::NAN;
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
                g_3_8983 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8983, (a_3813 / d_3816));;
                    H_3822.set(g_3_8983, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8983, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8990 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8990 > 1.01) {
            i_3_8970 = 0;;
            'l5: while (i_3_8970 < A_3821.len()) {
                { let t0 = i_3_8970; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8970) - 0.45) * e_3_8990)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8970; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8970) - 0.4) * e_3_8990)), 0, 1); U_3823.set(t2, t3); };
                i_3_8970 = i_3_8970 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S25 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S26>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8955 = 0;;
        'l6: while (x_3_8955 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8955; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8955; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8949 = 0;;
            'l7: while (y_2_8949 < h_3806) {
                if (A_3821.get(((((y_2_8949 + 1) * s_3807) + x_3_8955) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8955) < 0) {
                        m_3824.ty_.r().seti(x_3_8955, y_2_8949);;
                    }
                    m_3824.by_.r().seti(x_3_8955, y_2_8949);;
                }
                y_2_8949 = y_2_8949 + 1;
            }
            x_3_8955 = x_3_8955 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S26>>::of(vec![]));;
        i_4_8971 = 0;;
        'l8: while (i_4_8971 < 2) {
            c_3_8961 = 0;; y_3_8950 = 1;;
            'l9: while (y_3_8950 <= h_3806) {
                if (A_3821.get(((y_3_8950 * s_3807) + (if (i_4_8971 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8961 = c_3_8961 + 1;
                }
                y_3_8950 = y_3_8950 + 1;
            }
            q_3_8980 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8971; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8961 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8961 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8991 = R::new(S26 { p_: JC::new(Ta::<i32>::new(((q_3_8980 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8980 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8980 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8980 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8991.clone());
            d_3_8959 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8971 * 40) as f64));;
            x_4_8956 = 0;;
            'l10: while (x_4_8956 < q_3_8980) {
                u_3802 = (((x_4_8956 as f64) + 0.5) / (q_3_8980 as f64));;
                j_3_8977 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8956 as f64) * 1.35)))));;
                if (i_4_8971 != 0) {
                    j_3_8977 = ((w_3805 - 1) - j_3_8977);;
                }
                g_4_8984 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8967 = self.f_cl_590_1((m::pow(g_4_8984, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8956 as f64) * 0.17) / sx_3803) + d_3_8959), 3.0) * 2.0) + self.f_nz_591(((((x_4_8956 as f64) * 0.45) / sx_3803) + d_3_8959), 9.0))))), 0.05, 1);;
                a_4_8968 = (1.0 - ((1.0 - a_3_8967) * m::min(1.0, ((x_4_8956 as f64) / 3.0))));;
                b_3_8965 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8956 as f64) * 0.09) / sx_3803) + d_3_8959), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8951 = (h_3806 - 1);;
                'l11: while (y_4_8951 >= 0) {
                    if (A_3821.get(((((y_4_8951 + 1) * s_3807) + j_3_8977) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8951 as f64);;
                        }
                        lo_3826 = (y_4_8951 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8951 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8951 = y_4_8951 - 1;
                }
                if ((x_4_8956 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8956 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8991.m_.r().set(x_4_8956, (0.85 * m::min(1.0, (((x_4_8956 + 1) as f64) / 4.0))));;
                y_5_8952 = 0;;
                'l12: while (y_5_8952 < h_3806) {
                    'c12: {
                        g_5_8985 = (b_3_8965 + ((((y_5_8952 as f64) + 0.5) - b_3_8965) / (if ((y_5_8952 as f64) < b_3_8965) { a_4_8968 } else { (0.2 + (0.8 * a_4_8968)) })));;
                        p_3_8974 = i64f(m::floor(g_5_8985));;
                        if (((p_3_8974 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8974 > (-5))) {
                            p_3_8974 = 0;;
                        }
                        c_4_8962 = ((y_5_8952 * q_3_8980) + x_4_8956);;
                        if ((p_3_8974 < 0) || (p_3_8974 >= h_3806)) {
                            e_4_8991.k_.r().seti(c_4_8962, 0);;
                            break 'c12;
                        }
                        e_4_8991.p_.r().seti(c_4_8962, ((p_3_8974 * w_3805) + j_3_8977));;
                        g_6_8986 = ((0.5 + (self.f_nz_591((((((x_4_8956 as f64) * 0.1) / sx_3803) + ((y_5_8952 as f64) * 0.05)) + d_3_8959), ((((y_5_8952 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8956 as f64) * 0.31) / sx_3803) + d_3_8959), ((((y_5_8952 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8991.k_.get(); let t15 = c_4_8962; let t16 = self.f_cl_590_0((((g_6_8986 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8974 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8991.k_.get(); let t18 = c_4_8962; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8956 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8987 = self.f_cl_590_0((((p_3_8974 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8991.v_.get(); let t22 = c_4_8962; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8987)) + (0.4 * self.f_nz_591(((((x_4_8956 as f64) * 0.13) / sx_3803) + d_3_8959), ((((y_5_8952 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8971 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8952 = y_5_8952 + 1;
                }
                x_4_8956 = x_4_8956 + 1;
            }
            i_4_8971 = i_4_8971 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8972 = 0;;
        'l13: while (i_5_8972 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8972)) {
                y_6_8953 = 0;;
                'l14: while (y_6_8953 < h_3806) {
                    'c14: {
                        x_5_8957 = 0;;
                        'l15: while ((x_5_8957 < w_3805) && (A_3821.get((((y_6_8953 + 1) * s_3807) + (if (i_5_8972 != 0) { (w_3805 - x_5_8957) } else { (x_5_8957 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8953 * w_3805) + (if (i_5_8972 != 0) { ((w_3805 - 1) - x_5_8957) } else { x_5_8957 })), 1);;
                            x_5_8957 = x_5_8957 + 1;
                        }
                        if (x_5_8957 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8978 = 0;;
                        'l16: while ((j_4_8978 < 26) && ((x_5_8957 + j_4_8978) < w_3805)) {
                            c_5_8963 = (if (i_5_8972 != 0) { (((w_3805 - 1) - x_5_8957) - j_4_8978) } else { (x_5_8957 + j_4_8978) });;
                            g_8_8988 = ((0.45 + (self.f_nz_591(((((c_5_8963 as f64) * 0.09) / sx_3803) + ((i_5_8972 * 40) as f64)), ((((y_6_8953 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8963 as f64) * 0.3) / sx_3803), ((((y_6_8953 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8953 * w_3805) + c_5_8963); let t26 = m::max(m_3824.F_.r().get(((y_6_8953 * w_3805) + c_5_8963)), (1.0 - self.f_cl_590_0((((j_4_8978 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8988, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8953 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8963 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8953 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8978 = j_4_8978 + 1;
                        }
                    }
                    y_6_8953 = y_6_8953 + 1;
                }
            }
            i_5_8972 = i_5_8972 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8975 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8981 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8975) + (((v3_3801 - 0.5) * q_4_8981) * 0.4)));;
        lo_3_8996 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8994 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8996 = { let a_ = f_3796.rest_.get(); hi_3_8994 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8996, hi_3_8994))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S12>, w_3831: f64, t_3832: f64) -> R<S12> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S25> = <R<S25>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8997: f64 = f64::NAN;
        let mut p_2_8998: i64 = 0;
        let mut p_3_8999: f64 = f64::NAN;
        let mut p_4_9000: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_9001: i64 = 0;
        let mut a_3_9002: f64 = f64::NAN;
        let mut u_2_9003: f64 = f64::NAN;
        let mut u_3_9004: f64 = f64::NAN;
        let mut u_4_9005: f64 = f64::NAN;
        let mut i_3_9007: i64 = 0;
        let mut k_3_9009: f64 = f64::NAN;
        let mut k_4_9010: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8997 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8997 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8997) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8997);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8997);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8997 < 0.004)) {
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
        if ((w_2_8997 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8997 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_9001 = 0;;
            'l1: while (a_2_9001 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_9001 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8998 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8998 > 0) && ((p_2_8998 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8998) - m_3838.ty_.r().geti(p_2_8998)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_9001 = a_2_9001 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8999 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8999) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8999) as f64)) + (((m_3838.by_.r().getif(p_3_8999) - m_3838.ty_.r().getif(p_3_8999)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_9002 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_9000 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_9000 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_9007 = 0;;
            'l2: while (i_3_9007 < p_4_9000.len()) {
                'c2: {
                    u_2_9003 = (f_3830.ub_.get() - p_4_9000.at(i_3_9007)[0]);;
                    if (u_2_9003 < 0.0) {
                        break 'c2;
                    }
                    u_3_9004 = ((if (u_2_9003 < 0.07) { (u_2_9003 / 0.07) } else { m::exp(((-(u_2_9003 - 0.07)) * 4.2)) }) * p_4_9000.at(i_3_9007)[1]);;
                    if (u_3_9004 >= a_3_9002) {
                        a_3_9002 = u_3_9004;;
                        {  let t16 = ((if (((i_3_9007 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_9007) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_9007 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_9007 = i_3_9007 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_9005 = ((f_3830.ub_.get() - p_4_9000.at(1)[0]) - 0.03);;
                k_3_9009 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_9005 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_9005 < k_3_9009) { 1.0 } else { m::exp(((-(u_4_9005 - k_3_9009)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_9010 = (self.f_cl_590_0(((w_2_8997 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_9002 < 0.02) { 1e-9 } else { (a_3_9002 * k_4_9010) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_9010)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__1142(&self, k_7398: &R<S8>, s_7399: &R<S5>) {
        let mut f_7400: R<S12> = <R<S12>>::u();
        f_7400 = { let t0 = s_7399.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S24 { id_: Cell::new(Sym(140)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(22.0), top_: Cell::new(0.0), base_: Cell::new(9.0), ground_: Cell::new(16.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(142)), free_: Cell::new([6.0, 52.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(141)) })); s_7399.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_7400, self.f_smooth01_150_3(self.f_wt_1140(&s_7399, Sym(145)), 0, 0.45), k_7398.t_.get());
        {  let t2 = (if ((s_7399.d[35].get()).is_nan()) { ((if tr(f_7400.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((s_7399.d[35].get() + ((if tr(f_7400.on_.get()) { (-k_7398.dt_.get()) } else { k_7398.dt_.get() }) / 1.5)), 0, 1) }); s_7399.d[35].set(t2); };
    }

    fn f_flash_1141(&self, k_7392: &R<S8>, s_7393: &R<S5>) -> R<S9> {
        let mut T_7394: f64 = f64::NAN;
        let mut n_7395: i64 = 0;
        let mut u_7396: f64 = f64::NAN;
        let mut a_7397: f64 = f64::NAN;
        T_7394 = 6.5;
        n_7395 = i64f(m::floor((k_7392.t_.get() / T_7394)));
        u_7396 = ((k_7392.t_.get() - ((n_7395 as f64) * T_7394)) - 2.0);
        a_7397 = (if (u_7396 < 0.0) { 0.0 } else { (if (u_7396 < 0.25) { (u_7396 / 0.25) } else { m::exp(((-(u_7396 - 0.25)) * 1.9)) }) });
        return R::new(S9 { a_: Cell::new((if (a_7397 < 0.02) { 0.0 } else { a_7397 })), n_: Cell::new(((i32i(n_7395) & i32i(3)) as f64)) });
    }

    fn f_pals_1136(&self, fa_7335: f64) {
        let mut hh_7336: i64 = 0;
        let mut h_7337: f64 = f64::NAN;
        let mut m_7338: i64 = 0;
        let mut s_7339: i64 = 0;
        let mut l_7340: i64 = 0;
        let mut z_7341: i64 = 0;
        let mut a_7342: R<S27> = <R<S27>>::u();
        let mut c_7343: [f64; 3] = <[f64; 3]>::u();
        let mut r_7344: i64 = 0;
        let mut b_7345: f64 = f64::NAN;
        let mut e_7346: f64 = f64::NAN;
        let mut g_7347: f64 = f64::NAN;
        let mut t_7348: f64 = f64::NAN;
        let mut sh_7349: Arr<f64> = <Arr<f64>>::u();
        let mut li_7350: Arr<f64> = <Arr<f64>>::u();
        let mut md_7351: [f64; 3] = <[f64; 3]>::u();
        let mut am_7352: f64 = f64::NAN;
        let mut L4_7353: [f64; 4] = <[f64; 4]>::u();
        let mut K_7354: Arr<Arr<Arr<f64>>> = <Arr<Arr<Arr<f64>>>>::u();
        let mut air_7355: Arr<f64> = <Arr<f64>>::u();
        let mut y_7356: f64 = f64::NAN;
        let mut lm_7357: f64 = f64::NAN;
        md_7351 = [0.0, 0.0, 0.0];
        L4_7353 = [0.0, 0.36, 0.72, 1.04];
        K_7354 = self.g_SK_7158.clone();
        hh_7336 = 0;;
        'l1: while (hh_7336 < self.g_HS_7162.r().len()) {
            h_7337 = self.g_HS_7162.r().get(hh_7336);;
            sh_7349 = K_7354.atf(h_7337).get(3);;
            li_7350 = K_7354.atf(h_7337).get(4);;
            air_7355 = K_7354.atf(h_7337).get(5);;
            e_7346 = ((0.5 * (1.0 - self.g_P_7157.d[5].get())) * (if tr(h_7337) { 1.0 } else { 0.4 }));;
            m_7338 = 1;;
            'l2: while (m_7338 < 18) {
                a_7342 = self.g_MT_7128.get(m_7338);;
                am_7352 = (a_7342.z_.get() * ((0.1 + (0.4 * self.g_P_7157.d[6].get())) + (if tr(h_7337) { 0.12 } else { 0.04 })));;
                g_7347 = (if (h_7337 == 0.0) { 1.0 } else { (if tr(a_7342.w_.get()) { (if (h_7337 == 1.0) { 1.08 } else { 1.12 }) } else { (if (h_7337 == 1.0) { 1.04 } else { 1.02 }) }) });;
                s_7339 = 0;;
                'l3: while (s_7339 < 6) {
                    c_7343 = a_7342.d_.r().get(s_7339);;
                    lm_7357 = (((c_7343[0] * 0.3) + (c_7343[1] * 0.55)) + (c_7343[2] * 0.15));;
                    l_7340 = 0;;
                    'l4: while (l_7340 < 4) {
                        t_7348 = vg(&L4_7353, l_7340);;
                        t_7348 = (t_7348 + ((0.5 - t_7348) * (if (tr(a_7342.w_.get()) && (h_7337 == 1.0)) { m::min(0.95, (e_7346 * 1.9)) } else { e_7346 })));;
                        if (tr(a_7342.w_.get()) && tr(h_7337)) {
                            t_7348 = (0.18 + (0.82 * t_7348));;
                        }
                        r_7344 = (((((m_7338 * 6) + s_7339) * 4) + l_7340) * 3);;
                        z_7341 = 0;;
                        'l5: while (z_7341 < 3) {
                            b_7345 = vg(&c_7343, z_7341);;
                            if a_7342.l_.get().some() {
                                b_7345 = (b_7345 + ((vg(&a_7342.l_.r().at(s_7339), z_7341) - b_7345) * self.g_P_7157.d[7].get()));;
                            }
                            if tr(a_7342.w_.get()) {
                                if tr(h_7337) {
                                    b_7345 = (b_7345 + (((if (h_7337 == 2.0) { vg(&self.g_DW_7129.at(2).at(s_7339), z_7341) } else { (if ((l_7340 > 1) && (m_7338 != 16)) { (vg(&self.g_DW_7129.at(1).at(s_7339), z_7341) + ((vg(&self.g_DW_7129.at(0).at(s_7339), z_7341) - vg(&self.g_DW_7129.at(1).at(s_7339), z_7341)) * self.g_P_7157.d[5].get())) } else { vg(&self.g_DW_7129.at(1).at(s_7339), z_7341) }) }) - b_7345) * 0.85));;
                                }
                                b_7345 = (b_7345 + (((vg(&a_7342.g_.r().at(s_7339), z_7341) - b_7345) * self.g_P_7157.d[8].get()) * (if tr(h_7337) { 0.4 } else { 1.0 })));;
                                b_7345 = (b_7345 + (((vg(&a_7342.m_.r().at(s_7339), z_7341) - b_7345) * self.g_P_7157.d[9].get()) * 0.92));;
                            }
                            if (tr(h_7337) && !tr(a_7342.w_.get())) {
                                b_7345 = (b_7345 + ((lm_7357 - b_7345) * (if (h_7337 == 1.0) { (if (((m_7338 == 6) || (m_7338 == 9)) || (m_7338 == 2)) { 0.35 } else { 0.65 }) } else { 0.1 })));;
                            }
                            if (tr(h_7337) && tr(a_7342.w_.get())) {
                                y_7356 = (((b_7345 * (150.0 + ((sh_7349.get(z_7341) + ((li_7350.get(z_7341) - sh_7349.get(z_7341)) * t_7348)) * 0.42))) / 255.0) * (if (l_7340 < 2) { (0.78 + (if (h_7337 == 1.0) { (0.14 * (1.0 - self.g_P_7157.d[5].get())) } else { 0.0 })) } else { (if (h_7337 == 1.0) { (1.0 - (0.06 * (1.0 - self.g_P_7157.d[5].get()))) } else { 1.0 }) }));;
                            } else {
                                y_7356 = (((b_7345 * (sh_7349.get(z_7341) + ((li_7350.get(z_7341) - sh_7349.get(z_7341)) * t_7348))) / 255.0) * g_7347);;
                            }
                            if (tr(h_7337) && (((m_7338 == 6) || (m_7338 == 9)) || (m_7338 == 2))) {
                                y_7356 = (y_7356 + (((vg(&c_7343, z_7341) * (if (h_7337 == 1.0) { 0.62 } else { 0.5 })) - y_7356) * 0.3));;
                            }
                            y_7356 = (y_7356 + ((air_7355.get(z_7341) - y_7356) * am_7352));;
                            if (fa_7335 > 0.01) {
                                y_7356 = (y_7356 + (((vg(&([226.0, 216.0, 255.0]), z_7341) - y_7356) * fa_7335) * (if tr(a_7342.w_.get()) { 0.5 } else { (if (m_7338 == 5) { 0.3 } else { (if (l_7340 > 2) { 0.4 } else { 0.08 }) }) })));;
                            }
                            self.g_PAL_7161.atf(h_7337).set((r_7344 + z_7341), (if (y_7356 > 255.0) { 255.0 } else { y_7356 }));;
                            z_7341 = z_7341 + 1;
                        }
                        l_7340 = l_7340 + 1;
                    }
                    s_7339 = s_7339 + 1;
                }
                m_7338 = m_7338 + 1;
            }
            hh_7336 = hh_7336 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7792: i64 = 0;
        let mut y_2_7793: i64 = 0;
        let mut c_2_7794: Arr<f64> = <Arr<f64>>::u();
        x_2_7792 = x_367;;
        y_2_7793 = y_368;;
        if (((((x_2_7792 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7792 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7793 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7793 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7794 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7793 * 128) + x_2_7792) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7794.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7794.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7794.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7794.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7794.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7794.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_bl3_618(&self, j_4057: i64, c_4058: &Arr<f64>, a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_4058.get(0) - (l_g_fb_5.geti(j_4057) as f64)) * a_4059)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_4057 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_4058.get(1) - (l_g_fb_5.geti((j_4057 + 1)) as f64)) * a_4059)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_4057 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_4058.get(2) - (l_g_fb_5.geti((j_4057 + 2)) as f64)) * a_4059)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_puff_659_0(&self, cx_4311: i64, cy_4312: i64, r_4313: i64, col_4314: &Arr<f64>, a_4315: f64) {
        let mut x_4316: i64 = 0;
        let mut y_4317: i64 = 0;
        let mut d_4318: f64 = f64::NAN;
        let mut x0_4319: i64 = 0;
        let mut x1_4320: i64 = 0;
        let mut y1_4321: i64 = 0;
        let mut q_4322: f64 = f64::NAN;
        let mut col_2_9216: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9216 = self.f_C_1(&col_4314);;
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
                    self.f_bl3_618((((y_4317 * 128) + x_4316) * 3), &col_2_9216, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
                }
                x_4316 = x_4316 + 1;
            }
            y_4317 = y_4317 + 1;
        }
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

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7783: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7784: Arr<f64> = <Arr<f64>>::u();
        a_2_7783 = self.f_C_1(&a_324);;
        b_2_7784 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7783.get(0) + ((b_2_7784.get(0) - a_2_7783.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7783.get(1) + ((b_2_7784.get(1) - a_2_7783.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7783.get(2) + ((b_2_7784.get(2) - a_2_7783.get(2)) * t_326)))) as f64)]);
    }

    fn f_px_20_1(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7792: i64 = 0;
        let mut y_2_7793: i64 = 0;
        let mut c_2_7794: Arr<f64> = <Arr<f64>>::u();
        x_2_7792 = i64f(m::floor(x_367));;
        y_2_7793 = i64f(m::floor(y_368));;
        if (((((x_2_7792 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7792 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7793 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7793 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7794 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7793 * 128) + x_2_7792) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7794.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7794.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7794.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7794.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7794.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7794.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_smooth01_150_4(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_mass_1144(&self, s_7422: &R<S5>, F_7423: &R<S9>) {
        let mut x_7424: i64 = 0;
        let mut y_7425: i64 = 0;
        let mut b_7426: f64 = f64::NAN;
        let mut v_7427: f64 = f64::NAN;
        let mut a_7428: f64 = f64::NAN;
        let mut c0_7429: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7430: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7431: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7432: Arr<f64> = <Arr<f64>>::u();
        let mut d_7433: f64 = f64::NAN;
        let mut up_7434: f64 = f64::NAN;
        let mut e_7435: f64 = f64::NAN;
        a_7428 = self.g_P_7157.d[4].get();
        c0_7429 = self.g_CUR_7159.get(6);
        c1_7430 = self.g_CUR_7159.get(7);
        c2_7431 = self.f_mix_4(&c0_7429, &c1_7430, 0.4);
        c3_7432 = self.f_mix_4(&c0_7429, &c1_7430, 0.75);
        d_7433 = (s_7422.d[23].get() * 0.35);
        up_7434 = ((1.0 - self.f_smooth01_150_1(a_7428, 0, 1)) * 20.0);
        x_7424 = 0;;
        'l1: while (x_7424 < 128) {
            b_7426 = ((((17.0 - (9.0 * self.f_smooth01_150_4(x_7424, 46, 104))) + ((self.f_wnoise_616_1((((x_7424 as f64) - d_7433) * 0.16), 2) - 0.5) * 7.0)) + ((self.f_hsh_615_1(((i64f(m::floor((((x_7424 as f64) - d_7433) / 3.0))) as f64) * 1.7)) - 0.5) * 2.0)) - up_7434);;
            y_7425 = 0;;
            'l2: while ((y_7425 as f64) < b_7426) {
                v_7427 = (self.g_G_7138.r().nb_.r().get((((i32i(((y_7425 * 2) + 9)) & i32i(63)) * 256) + (i32i(i64f(m::floor((((x_7424 as f64) * 0.7) - d_7433)))) & i32i(255)))) - ((y_7425 as f64) * 0.006));;
                e_7435 = ((F_7423.a_.get() * m::exp(((((-(x_7424 - 60)) * (x_7424 - 60)) as f64) / 700.0))) * 0.5);;
                self.f_px_20_0(x_7424, y_7425, &(if (e_7435 > 0.03) { self.f_mix_4(&(if ((b_7426 - (y_7425 as f64)) < 1.5) { c3_7432.clone() } else { (if (v_7427 > 0.56) { c2_7431.clone() } else { c0_7429.clone() }) }), &Arr::of(vec![244.0, 236.0, 255.0]), e_7435) } else { (if ((b_7426 - (y_7425 as f64)) < 1.5) { c2_7431.clone() } else { (if (v_7427 > 0.6) { c3_7432.clone() } else { (if (v_7427 > 0.47) { c2_7431.clone() } else { c0_7429.clone() }) }) }) }), f64::NAN);
                y_7425 = y_7425 + 1;
            }
            x_7424 = x_7424 + 1;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S12>, hw_3877: &Arr<f64>, sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_9027: f64 = f64::NAN;
        let mut u_4_9029: f64 = f64::NAN;
        let mut n_2_9031: i64 = 0;
        let mut n_3_9032: i64 = 0;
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
                n_2_9031 = 0;;
                'l3: while (n_2_9031 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_9031), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_9031) * hw_3877.get(0)) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_9031) * hw_3877.get(1))) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_9031) * hw_3877.get(2))));;
                    n_2_9031 = n_2_9031 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_9027 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_9027)) + (self.f_lum_601(&b_3886) * u_2_9027)));;
                    n_3_9032 = 0;;
                    'l4: while (n_3_9032 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_9032) * (1.0 - u_2_9027)) + (b_3886.get(n_3_9032) * u_2_9027)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_9032); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_9032))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_9032 = n_3_9032 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_9029 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_9029)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_9029)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877.get(2))) - c_3880.get(23)) * u_4_9029)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S12>, hw_3843: &Arr<f64>) {
        let mut m_3844: R<S25> = <R<S25>>::u();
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
        let mut q_2_9014: f64 = f64::NAN;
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
                    q_2_9014 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_9014) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_9014 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_9014 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_9014 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_9014) * a_3862) + (H_3849.getf((q_2_9014 + 1.0)) * b_3863)) + (H_3849.getf((q_2_9014 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_9014 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_9014) * a_3862) + (U_3850.getf((q_2_9014 + 1.0)) * b_3863)) + (U_3850.getf((q_2_9014 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_9014 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3889: &R<S12>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S12>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S25> = <R<S25>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S12>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S12>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S25> = <R<S25>>::u();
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
        let mut lean_2_9050: f64 = f64::NAN;
        let mut run_2_9051: i64 = 0;
        let mut x_3_9053: i64 = 0;
        let mut k_3_9055: i64 = 0;
        let mut k_4_9056: f64 = f64::NAN;
        let mut k_5_9057: i64 = 0;
        let mut k_6_9058: i64 = 0;
        let mut k_7_9059: i64 = 0;
        let mut y0_3_9061: f64 = f64::NAN;
        let mut g_3_9063: f64 = f64::NAN;
        let mut n_3_9065: f64 = f64::NAN;
        let mut y_3_9068: f64 = f64::NAN;
        let mut y_4_9069: i64 = 0;
        let mut v_3_9071: f64 = f64::NAN;
        let mut v_4_9072: f64 = f64::NAN;
        let mut xx_2_9073: f64 = f64::NAN;
        let mut d_2_9074: i64 = 0;
        let mut i_3_9076: i64 = 0;
        let mut bn_3_9078: i64 = 0;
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
        x_3_9053 = best_3939;;
        k_3_9055 = (x_3_9053 - X_3915);;
        y0_3_9061 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_9055) as f64));;
        g_3_9063 = self.f_gnd_603(&f_3914, x_3_9053);;
        f_3914.bx_.set((x_3_9053 as f64));;
        f_3914.by_.set(y0_3_9061);;
        n_3_9065 = (g_3_9063 - y0_3_9061);;
        lean_2_9050 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_9071 = 0.0;;
        run_2_9051 = 0;;
        xx_3941 = (x_3_9053 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_9068 = (y0_3_9061 - 3.0);;
        'l3: while (y_3_9068 < g_3_9063) {
            if ({ let o_ = run_2_9051; run_2_9051 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_9053 as f64))) > (3.0 + (n_3_9065 * 0.2))) { (if (xx_3941 > (x_3_9053 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_9056 = self.f_R_607(sd_3920, &r_3931);;
                v_3_9071 = (((d_3928 as f64) * (if (k_4_9056 < 0.3) { 0.2 } else { (if (k_4_9056 < 0.65) { 0.5 } else { (if (k_4_9056 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_9050);;
                run_2_9051 = (if ((v_3_9071 * v_3_9071) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_9071), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_9057 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_9068, (if (y_3_9068 < y0_3_9061) { (0.35 + (0.2 * ((y_3_9068 - y0_3_9061) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_9057 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_9057 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_9057) {
                    self.f_put_606(bn_3932, y_3_9068, (if (y_3_9068 < y0_3_9061) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_9057 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_9068, v_3_9071]);
            y_3_9068 = y_3_9068 + 1.0;
        }
        bn_3_9078 = (if (n_3_9065 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_9076 = 0;;
        'l5: while (i_3_9076 < bn_3_9078) {
            'c5: {
                k_6_9058 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_9076 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_9078 as f64))) * n_3_9065))));;
                if (k_6_9058 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_9058)[0];;
                by_3934 = S_3937.at(k_6_9058)[1];;
                d_2_9074 = (if ((i_3_9076 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_9074 = (-d_2_9074);;
                }
                len_3935 = m::min(((g_3_9063 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_9065)))) as f64));;
                v_4_9072 = ((d_2_9074 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_9073 = (bx_3933 + (d_2_9074 as f64));;
                y_4_9069 = 1;;
                'l6: while ((y_4_9069 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_9073)), (by_3934 + (y_4_9069 as f64)), (0.72 - ((0.5 * (y_4_9069 as f64)) / len_3935)), &f_3914);
                    k_7_9059 = i64f(m::round(xx_2_9073));;
                    xx_2_9073 = (xx_2_9073 + (v_4_9072 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_9073)) - k_7_9059)).abs() > 1) && ((y_4_9069 as f64) < len_3935)) {
                        self.f_put_606((k_7_9059 + d_2_9074), (by_3934 + (y_4_9069 as f64)), (0.66 - ((0.5 * (y_4_9069 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_9069 = y_4_9069 + 1;
                }
            }
            i_3_9076 = i_3_9076 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S12>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7767: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7767 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7767; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7767) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7767 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7767 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7767 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7767 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S12>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: &Arr<f64>, mask_3954: &Arr<f64>) {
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
        let mut q_2_9086: f64 = f64::NAN;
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
                    q_2_9086 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_9086)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_9086)), (hb_3965 + ((246.0 - hb_3965) * q_2_9086)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S12>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: &Arr<f64>, sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S25> = <R<S25>>::u();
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
        let mut E_4005: R<S26> = <R<S26>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_9088: f64 = f64::NAN;
        let mut R_2_9089: f64 = f64::NAN;
        let mut x_3_9092: f64 = f64::NAN;
        let mut x_4_9093: f64 = f64::NAN;
        let mut v_3_9095: f64 = f64::NAN;
        let mut v_4_9096: f64 = f64::NAN;
        let mut v_5_9097: f64 = f64::NAN;
        let mut v_6_9098: f64 = f64::NAN;
        let mut v_7_9099: f64 = f64::NAN;
        let mut v_8_9100: f64 = f64::NAN;
        let mut y_3_9102: f64 = f64::NAN;
        let mut y_4_9103: f64 = f64::NAN;
        let mut E_2_9105: R<S26> = <R<S26>>::u();
        let mut q_2_9106: f64 = f64::NAN;
        let mut p_3_9108: f64 = f64::NAN;
        let mut j_3_9111: f64 = f64::NAN;
        let mut i_3_9115: f64 = f64::NAN;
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
            R_2_9089 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_9095 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_9089);;
                if (v_3_9095 > 0.0) {
                    v_3_9095 = (v_3_9095 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_9095) * v_3_9095)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_9102 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_9102 < h_3985) && ((y_3_9102 + Y_3987) < f_3974.y1_.get())) && ((y_3_9102 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_9102 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_9092 = xa_4000;;
            'l4: while (x_3_9092 < xb_4001) {
                'c4: {
                    e_2_9088 = 0.0;;
                    if ((x_3_9092 < 0.0) || (x_3_9092 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_9092 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_9092 < 0.0) { (((y_3_9102 * L_4006) - 1.0) - x_3_9092) } else { (((y_3_9102 * M_4007) + x_3_9092) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_9088 = E_4005.m_.r().getf((if (x_3_9092 < 0.0) { (-1.0 - x_3_9092) } else { (x_3_9092 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_9102 * w_3984) + x_3_9092);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_9092 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_9092));;
                            } else {
                                if (x_3_9092 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_9092 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_9102 + Y_3987) * bw_3976) + x_3_9092) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_9096 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_9088 != 0.0) {
                        v_4_9096 = (v_4_9096 + ((E_4005.v_.r().getf(q_3997) - v_4_9096) * e_2_9088));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_9092 + 50.0)) * m_3982.gy_.r().getf(y_3_9102));;
                        v_4_9096 = (v_4_9096 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_9096))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_9097 = ((((i64f(m::floor(((v_4_9096 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_9097 > 7.99) && (F_4002 == 0.0)) {
                            v_5_9097 = 7.99;;
                        }
                        k_3996 = (v_5_9097 - ((i32f(v_5_9097) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_9097) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_9096) | i32i(0));;
                        v_4_9096 = (v_4_9096 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_9096 } else { (if (v_4_9096 > 0.68) { ((v_4_9096 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_9098 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_9098 = (v_6_9098 + ((hz_4010.get(0) - v_6_9098) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_9098 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_9099 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_9099 = (v_7_9099 + ((hz_4010.get(1) - v_7_9099) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_9099 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_9100 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_9100 = (v_8_9100 + ((hz_4010.get(2) - v_8_9100) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_9100 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_9092 = x_3_9092 + 1.0;
            }
            y_3_9102 = y_3_9102 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_9103 = f_3974.y0_.get();;
            'l5: while (y_4_9103 < Y_3987) {
                x_4_9093 = f_3974.x0_.get();;
                'l6: while (x_4_9093 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_9108 = (x_4_9093 - (X_3986 as f64));;
                        if ((p_3_9108 < (-L_4006)) || (p_3_9108 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_9108 < 0.0) || (p_3_9108 >= w_3984)) {
                            E_2_9105 = m_3982.en_.r().get((if (p_3_9108 < 0.0) { 0 } else { 1 }));;
                            q_2_9106 = (if (p_3_9108 < 0.0) { (-1.0 - p_3_9108) } else { (p_3_9108 - w_3984) });;
                            if ((E_2_9105.k_.r().getf(q_2_9106) * m_3982.a_.r().get(E_2_9105.p_.r().getif(q_2_9106))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_9108) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_9111 = (((y_4_9103 * bw_3976) + x_4_9093) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_9111 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_9115 = (((Y_3987 * bw_3976) + x_4_9093) * 3.0);;
                        buf_3975.setif(j_3_9111, buf_3975.getif(i_3_9115));;
                        buf_3975.setif((j_3_9111 + 1.0), buf_3975.getif((i_3_9115 + 1.0)));;
                        buf_3975.setif((j_3_9111 + 2.0), buf_3975.getif((i_3_9115 + 2.0)));;
                    }
                    x_4_9093 = x_4_9093 + 1.0;
                }
                y_4_9103 = y_4_9103 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, &hw_3978, &mask_3981);
        }
    }

    fn f_heaven_1143(&self, k_7401: &R<S8>, s_7402: &R<S5>, F_7403: &R<S9>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7404: i64 = 0;
        let mut y_7405: i64 = 0;
        let mut i_7406: i64 = 0;
        let mut j_7407: i64 = 0;
        let mut f_7408: f64 = f64::NAN;
        let mut c_7409: [f64; 3] = <[f64; 3]>::u();
        let mut a_7410: f64 = f64::NAN;
        let mut v_7411: f64 = f64::NAN;
        let mut z_7412: i64 = 0;
        let mut w_7413: Arr<f64> = <Arr<f64>>::u();
        let mut top_7414: i64 = 0;
        let mut d_7415: i64 = 0;
        let mut c0_7416: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7417: Arr<f64> = <Arr<f64>>::u();
        let mut q_7418: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut X_7419: i64 = 0;
        let mut open_7420: f64 = f64::NAN;
        let mut sa_7421: f64 = f64::NAN;
        let mut i_2_10197: i64 = 0;
        let mut i_3_10198: i64 = 0;
        let mut i_4_10199: i64 = 0;
        let mut y_2_10200: i64 = 0;
        let mut y_3_10201: i64 = 0;
        let mut y_4_10202: i64 = 0;
        let mut y_5_10203: i64 = 0;
        let mut y_6_10204: i64 = 0;
        let mut f_2_10205: f64 = f64::NAN;
        let mut f_4_10207: f64 = f64::NAN;
        let mut f_5_10208: f64 = f64::NAN;
        let mut f_6_10209: i64 = 0;
        let mut j_3_10211: i64 = 0;
        let mut j_4_10212: i64 = 0;
        let mut x_3_10215: i64 = 0;
        let mut x_4_10216: i64 = 0;
        let mut x_5_10217: f64 = f64::NAN;
        let mut x_6_10218: i64 = 0;
        let mut a_3_10220: f64 = f64::NAN;
        let mut a_4_10221: f64 = f64::NAN;
        let mut a_5_10222: f64 = f64::NAN;
        let mut v_3_10224: f64 = f64::NAN;
        let mut X_3_10227: f64 = f64::NAN;
        i_7406 = 0;
        c_7409 = [0.0, 0.0, 0.0];
        w_7413 = s_7402.hw_.get();
        top_7414 = 22;
        d_7415 = i64f(m::floor(s_7402.d[23].get()));
        c0_7416 = self.g_CUR_7159.get(6);
        c1_7417 = self.g_CUR_7159.get(7);
        y_7405 = 0;;
        'l1: while (y_7405 < top_7414) {
            f_7408 = (((i64f(m::floor((((y_7405 as f64) / (top_7414 as f64)) * 11.0))) as f64) / 10.0) * 2.0);;
            j_7407 = (if (f_7408 < 1.0) { 0 } else { 1 });;
            f_2_10205 = m::min(1.0, (f_7408 - (j_7407 as f64)));;
            z_7412 = 0;;
            'l2: while (z_7412 < 3) {
                c_7409[z_7412 as usize] = (self.g_CUR_7159.at(j_7407).get(z_7412) + ((self.g_CUR_7159.at((j_7407 + 1)).get(z_7412) - self.g_CUR_7159.at(j_7407).get(z_7412)) * f_2_10205));;
                z_7412 = z_7412 + 1;
            }
            x_7404 = 0;;
            'l3: while (x_7404 < 128) {
                l_g_fb_5.set(i_7406, c_7409[0]);;
                l_g_fb_5.set((i_7406 + 1), c_7409[1]);;
                l_g_fb_5.set((i_7406 + 2), c_7409[2]);;
                x_7404 = x_7404 + 1; i_7406 = (i_7406 + 3);;
            }
            y_7405 = y_7405 + 1;
        }
        open_7420 = self.f_clamp_2_0(((((1.0 - (self.g_P_7157.d[10].get() * 1.2)) - (self.g_P_7157.d[4].get() * 0.6)) - self.g_P_7157.d[11].get()) - (self.g_P_7157.d[12].get() * 0.4)), 0, 1);
        sa_7421 = (w_7413.get(2) * open_7420);
        if (sa_7421 > 0.02) {
            i_2_10197 = 0;;
            'l4: while (i_2_10197 < 34) {
                x_3_10215 = i64f(m::floor((self.f_hsh_615_1(((i_2_10197 as f64) * 3.1)) * 128.0)));;
                y_2_10200 = i64f(m::floor((self.f_hsh_615_1(((i_2_10197 as f64) * 7.7)) * 15.0)));;
                self.f_px_20_0(x_3_10215, y_2_10200, &(if ((i_2_10197 % 5) != 0) { Arr::of(vec![208.0, 220.0, 255.0]) } else { Arr::of(vec![255.0, 232.0, 208.0]) }), ((sa_7421 * (0.35 + (0.5 * self.f_hsh_615_1(((i_2_10197 as f64) * 1.9))))) * (if (x_3_10215 < 58) { 0.55 } else { 1.0 })));
                i_2_10197 = i_2_10197 + 1;
            }
        }
        if (w_7413.get(1) > 0.02) {
            self.f_puff_659_0(56, 21, 40, &self.g_SK_7158.at(1).get(4), ((0.5 * w_7413.get(1)) * (0.3 + (0.7 * self.g_P_7157.d[5].get()))));
        }
        if ((w_7413.get(2) > 0.02) && (self.g_P_7157.d[5].get() > 0.05)) {
            a_7410 = ((self.f_smooth01_150_2(self.g_P_7157.d[5].get(), 0.25, 0.8) * w_7413.get(2)) * s_7402.d[35].get());;
            y_3_10201 = (5 + i64f(m::round((20.0 * (1.0 - self.f_smooth01_150_3(w_7413.get(2), 0, 0.85))))));;
            self.f_puff_659_0(71, y_3_10201, 15, &self.g_SK_7158.at(2).get(4), (((0.5 * self.g_P_7157.d[5].get()) * w_7413.get(2)) * s_7402.d[35].get()));
            self.f_disc_27(71, y_3_10201, 3, &Arr::of(vec![246.0, 246.0, 236.0]), a_7410);
            self.f_px_20_0(72, (y_3_10201 - 1), &Arr::of(vec![216.0, 220.0, 230.0]), a_7410);
            self.f_px_20_0(73, y_3_10201, &Arr::of(vec![220.0, 224.0, 234.0]), a_7410);
            self.f_px_20_0(70, (y_3_10201 + 1), &Arr::of(vec![224.0, 228.0, 236.0]), a_7410);
        }
        if false {
            return;
        }
        if (self.g_P_7157.d[10].get() > 0.02) {
            y_4_10202 = 0;; i_3_10198 = 0;;
            'l5: while (y_4_10202 < top_7414) {
                x_4_10216 = 0;;
                'l6: while (x_4_10216 < 128) {
                    v_7411 = self.g_G_7138.r().st_.r().get((((y_4_10202 + 8) * 256) + (i32i((x_4_10216 - (i32i(d_7415) >> (1 & 31)))) & i32i(255))));;
                    a_3_10220 = self.f_clamp_2_0((((v_7411 - 0.78) + (self.g_P_7157.d[10].get() * 0.5)) * 5.0), 0, 1);;
                    if (a_3_10220 > 0.0) {
                        f_4_10207 = self.f_clamp_2_0((((self.g_G_7138.r().st_.r().get((((y_4_10202 + 9) * 256) + (i32i((x_4_10216 - (i32i(d_7415) >> (1 & 31)))) & i32i(255)))) - 0.36) * 3.0) + ((y_4_10202 as f64) * 0.012)), 0, 1);;
                        f_5_10208 = ((i64f(m::floor((f_4_10207 * 4.0))) as f64) / 4.0);;
                        a_3_10220 = (a_3_10220 * 0.8);;
                        { let t0 = i_3_10198; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c0_7416.get(0) + ((c1_7417.get(0) - c0_7416.get(0)) * f_5_10208)) - (l_g_fb_5.geti(i_3_10198) as f64)) * a_3_10220)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (i_3_10198 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c0_7416.get(1) + ((c1_7417.get(1) - c0_7416.get(1)) * f_5_10208)) - (l_g_fb_5.geti((i_3_10198 + 1)) as f64)) * a_3_10220)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (i_3_10198 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c0_7416.get(2) + ((c1_7417.get(2) - c0_7416.get(2)) * f_5_10208)) - (l_g_fb_5.geti((i_3_10198 + 2)) as f64)) * a_3_10220)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_4_10216 = x_4_10216 + 1; i_3_10198 = (i_3_10198 + 3);;
                }
                y_4_10202 = y_4_10202 + 1;
            }
        }
        a_4_10221 = self.f_wt_1140(&s_7402, Sym(136));;
        if (a_4_10221 > 0.01) {
            j_3_10211 = 0;;
            'l7: while (j_3_10211 < 2) {
                q_7418 = self.g_FCL_7173.get(j_3_10211);;
                X_7419 = i64f(m::round(((self.f_m1_619(((s_7402.d[23].get() * 0.7) + vg(&([44.0, 128.0]), j_3_10211)), 190) - 45.0) - (((1.0 - self.f_smooth01_150_1(a_4_10221, 0, 1)) * 60.0) * ((if (s_7402.sc_.get() == Sym(136)) { 1 } else { (-1) }) as f64)))));;
                y_5_10203 = 0;;
                'l8: while (y_5_10203 < q_7418.len()) {
                    x_5_10217 = q_7418.at(y_5_10203)[0];;
                    'l9: while (x_5_10217 <= q_7418.at(y_5_10203)[1]) {
                        self.f_px_20_1((x_5_10217 + (X_7419 as f64)), ((y_5_10203 as f64) + vg(&([4.0, 3.0]), j_3_10211)), &(if (q_7418.at(y_5_10203)[2] < 0.0) { self.f_mix_4(&c0_7416, &self.g_CUR_7159.get(1), 0.35) } else { (if (x_5_10217 <= q_7418.at(y_5_10203)[2]) { c1_7417.clone() } else { (if ((x_5_10217 <= (q_7418.at(y_5_10203)[2] + 6.0)) && (y_5_10203 < (q_7418.len() - 2))) { self.f_mix_4(&c0_7416, &c1_7417, 0.6) } else { c0_7416.clone() }) }) }), f64::NAN);
                        x_5_10217 = x_5_10217 + 1.0;
                    }
                    y_5_10203 = y_5_10203 + 1;
                }
                j_3_10211 = j_3_10211 + 1;
            }
        }
        a_5_10222 = self.f_wt_1140(&s_7402, Sym(135));;
        if (a_5_10222 > 0.01) {
            j_4_10212 = 0;;
            'l10: while (j_4_10212 < 4) {
                X_3_10227 = (self.f_m1_619(((s_7402.d[23].get() * (0.9 + ((j_4_10212 as f64) * 0.13))) + ((j_4_10212 * 53) as f64)), 210) - 60.0);;
                f_6_10209 = (34 - (j_4_10212 * 4));;
                x_6_10218 = 0;;
                'l11: while (x_6_10218 < f_6_10209) {
                    v_3_10224 = ((m::sin((((x_6_10218 as f64) / (f_6_10209 as f64)) * 3.141592653589793)) * (1.2 + ((i32i(j_4_10212) & i32i(1)) as f64))) * self.f_smooth01_150_1(a_5_10222, 0, 1));;
                    y_6_10204 = 0;;
                    'l12: while ((y_6_10204 as f64) < v_3_10224) {
                        self.f_px_20_1((X_3_10227 + (x_6_10218 as f64)), (((3.0 + ((j_4_10212 as f64) * 3.6)) - ((x_6_10218 as f64) * 0.07)) + (y_6_10204 as f64)), &(if (y_6_10204 < 1) { c1_7417.clone() } else { self.f_mix_4(&c0_7416, &c1_7417, 0.5) }), 0.75);
                        y_6_10204 = y_6_10204 + 1;
                    }
                    x_6_10218 = x_6_10218 + 1;
                }
                j_4_10212 = j_4_10212 + 1;
            }
        }
        if ((F_7403.a_.get() > 0.0) && !tr(s_7402.sfr_.r().on_.get())) {
            self.f_puff_659_0((if (self.g_P_7157.d[12].get() > 0.5) { 70 } else { 84 }), 14, 34, &Arr::of(vec![239.0, 230.0, 255.0]), (F_7403.a_.get() * 0.6));
        }
        if (self.g_P_7157.d[4].get() > 0.02) {
            self.f_mass_1144(&s_7402, &F_7403);
        }
        if tr(s_7402.sfr_.r().on_.get()) {
            self.f_draw_610(&s_7402.sfr_.get(), &self.g_fb_5, 128.0, 64.0, &w_7413, &Arr::<Arr<f64>>::of(vec![self.g_CUR_7159.get(0), self.g_CUR_7159.get(1), self.g_CUR_7159.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (self.g_P_7157.d[11].get() > 0.02) {
            i_4_10199 = 0;;
            'l13: while (i_4_10199 < ((top_7414 * 128) * 3)) {
                self.f_bl3_618(i_4_10199, &self.g_CUR_7159.get(2), self.g_P_7157.d[11].get());
                i_4_10199 = (i_4_10199 + 3);;
            }
        }
    }

    fn f_gust_1134_0(&self, s_7317: &R<S5>, x_7318: i64) -> f64 {
        let mut p_7319: f64 = f64::NAN;
        p_7319 = self.f_m1_619((s_7317.d[19].get() - ((x_7318 as f64) / 260.0)), 1);
        return (self.f_smooth01_150_3(p_7319, 0, 0.25) * (1.0 - self.f_smooth01_150_2(p_7319, 0.45, 0.9)));
    }

    fn f_river_1147(&self, s_7450: &R<S5>) {
        let l_g_VR_7163 = self.g_VR_7163.sl();
        let l_g_DX_7164 = self.g_DX_7164.sl();
        let mut y_7451: i64 = 0;
        let mut a_7454: f64 = f64::NAN;
        let mut su_7455: f64 = f64::NAN;
        let mut base_7456: i64 = 0;
        let mut b_7457: f64 = f64::NAN;
        let mut y_2_10236: i64 = 0;
        a_7454 = s_7450.d[28].get();
        base_7456 = 0;
        b_7457 = ((self.g_P_7157.d[3].get() * (0.55 + (0.45 * self.f_gust_1134_0(&s_7450, 76)))) + (0.03 * m::sin(s_7450.d[5].get())));
        y_7451 = 8;;
        'l1: while (y_7451 < 56) {
            su_7455 = (if (a_7454 < 12.0) { ((0.42 * self.f_smooth01_150_1(((a_7454 * 15.0) - ((y_7451 - 15) as f64)), 0, 5)) * (1.0 - self.f_smooth01_150_0((a_7454 - (((y_7451 - 15) as f64) / 15.0)), 3.2, 7))) } else { 0.0 });;
            l_g_VR_7163.set(y_7451, (self.g_P_7157.d[2].get() + ((su_7455 * (1.0 - (0.6 * self.g_P_7157.d[0].get()))) * (if (self.g_P_7157.d[2].get() > 1.1) { 0.4 } else { 1.0 }))));;
            y_7451 = y_7451 + 1;
        }
        y_2_10236 = 15;;
        'l2: while (y_2_10236 < 56) {
            l_g_DX_7164.set(y_2_10236, ((b_7457 * 15.0) * m::pow((((y_2_10236 - 15) as f64) / 40.0), 1.35)));;
            y_2_10236 = y_2_10236 + 1;
        }
    }

    fn f_putF_1138(&self, i_7370: i64, s_7371: i64, d_7372: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut h_7373: f64 = f64::NAN;
        let mut n_7374: i64 = 0;
        let mut q_7375: Ta<f32> = <Ta<f32>>::u();
        let mut w_7376: f64 = f64::NAN;
        let mut r_7377: f64 = f64::NAN;
        let mut g_7378: f64 = f64::NAN;
        let mut b_7379: f64 = f64::NAN;
        let mut j_7380: i64 = 0;
        let mut k_7381: i64 = 0;
        r_7377 = 0.0;
        g_7378 = 0.0;
        b_7379 = 0.0;
        j_7380 = (i_7370 * 3);
        n_7374 = 0;;
        'l1: while (n_7374 < self.g_HS_7162.r().len()) {
            h_7373 = self.g_HS_7162.r().get(n_7374);;
            w_7376 = self.g_HW_7160.r().getf(h_7373);;
            k_7381 = ((((90 + s_7371) * 4) + (if (h_7373 == 1.0) { self.g_G_7138.r().L_.r().at(1).geti(i_7370) } else { d_7372 })) * 3);;
            q_7375 = self.g_PAL_7161.getf(h_7373);;
            r_7377 = (r_7377 + (q_7375.get(k_7381) * w_7376));;
            g_7378 = (g_7378 + (q_7375.get((k_7381 + 1)) * w_7376));;
            b_7379 = (b_7379 + (q_7375.get((k_7381 + 2)) * w_7376));;
            n_7374 = n_7374 + 1;
        }
        l_g_fb_5.set(j_7380, r_7377);;
        l_g_fb_5.set((j_7380 + 1), g_7378);;
        l_g_fb_5.set((j_7380 + 2), b_7379);;
    }

    fn f_put_1137_0(&self, i_7358: i64, m_7359: i64, s_7360: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut h_7361: f64 = f64::NAN;
        let mut n_7362: i64 = 0;
        let mut q_7363: Ta<f32> = <Ta<f32>>::u();
        let mut w_7364: f64 = f64::NAN;
        let mut r_7365: f64 = f64::NAN;
        let mut g_7366: f64 = f64::NAN;
        let mut b_7367: f64 = f64::NAN;
        let mut j_7368: i64 = 0;
        let mut k_7369: i64 = 0;
        r_7365 = 0.0;
        g_7366 = 0.0;
        b_7367 = 0.0;
        j_7368 = (i_7358 * 3);
        n_7362 = 0;;
        'l1: while (n_7362 < self.g_HS_7162.r().len()) {
            h_7361 = self.g_HS_7162.r().get(n_7362);;
            w_7364 = self.g_HW_7160.r().getf(h_7361);;
            k_7369 = (((((m_7359 * 6) + s_7360) * 4) + self.g_G_7138.r().L_.r().atf(h_7361).geti(i_7358)) * 3);;
            q_7363 = self.g_PAL_7161.getf(h_7361);;
            r_7365 = (r_7365 + (q_7363.get(k_7369) * w_7364));;
            g_7366 = (g_7366 + (q_7363.get((k_7369 + 1)) * w_7364));;
            b_7367 = (b_7367 + (q_7363.get((k_7369 + 2)) * w_7364));;
            n_7362 = n_7362 + 1;
        }
        l_g_fb_5.set(j_7368, r_7365);;
        l_g_fb_5.set((j_7368 + 1), g_7366);;
        l_g_fb_5.set((j_7368 + 2), b_7367);;
    }

    fn f_land_1146(&self, s_7437: &R<S5>) {
        let l_g_RW_7178 = self.g_RW_7178.sl();
        let mut i_7438: i64 = 0;
        let mut m_7439: i64 = 0;
        let mut sh_7440: i64 = 0;
        let mut sn_7441: f64 = f64::NAN;
        let mut sl_7442: f64 = f64::NAN;
        let mut ha_7443: f64 = f64::NAN;
        let mut fl_7444: f64 = f64::NAN;
        let mut set_7445: bool = false;
        let mut wp_7446: f64 = f64::NAN;
        let mut t_7447: f64 = f64::NAN;
        let mut ip_7448: f64 = f64::NAN;
        let mut wet_7449: f64 = f64::NAN;
        let mut t_3_10235: f64 = f64::NAN;
        sn_7441 = (self.g_P_7157.d[13].get() * 1.02);
        sl_7442 = self.g_P_7157.d[14].get();
        ha_7443 = self.g_P_7157.d[15].get();
        fl_7444 = self.g_P_7157.d[16].get();
        set_7445 = ((((sn_7441 + sl_7442) + ha_7443) + fl_7444) > 0.02);
        wp_7446 = s_7437.d[21].get();
        ip_7448 = ((self.g_P_7157.d[0].get() * 0.98) + (self.g_P_7157.d[14].get() * 0.05));
        wet_7449 = (self.g_P_7157.d[17].get() * 0.3);
        i_7438 = (8 * 128);;
        'l1: while (i_7438 < 8192) {
            'c1: {
                m_7439 = self.g_G_7138.r().m_.r().geti(i_7438);;
                if !(m_7439 != 0) {
                    break 'c1;
                }
                sh_7440 = self.g_G_7138.r().sh_.r().geti(i_7438);;
                if (m_7439 == 15) {
                    t_7447 = ((1.2 + (3.4 * self.g_G_7138.r().tx_.r().get((((i32f((self.g_G_7138.r().pp_.r().get(i_7438) - s_7437.d[20].get())) & i32i(127)) * 64) + (i32f(self.g_G_7138.r().pb_.r().get(i_7438)) & i32i(63)))))) + ((if (i_7438 < (13 * 128)) { 1 } else { 0 }) as f64));;
                    self.f_putF_1138(i_7438, (if (t_7447 < 1.0) { 1 } else { (if (t_7447 > 5.0) { 5 } else { (i32f(t_7447) | i32i(0)) }) }), 3);
                    break 'c1;
                }
                if (set_7445 && (m_7439 != 16)) {
                    if (self.g_G_7138.r().fl_.r().get(i_7438) < fl_7444) {
                        m_7439 = 16;;
                    } else {
                        if (self.g_G_7138.r().sn_.r().get(i_7438) < sn_7441) {
                            m_7439 = 11;;
                            sh_7440 = 5.min((((i32i(sh_7440) >> (1 & 31)) + 2) + self.g_G_7138.r().ed_.r().geti(i_7438)));;
                        } else {
                            if (self.g_G_7138.r().ha_.r().get(i_7438) < ha_7443) {
                                m_7439 = 14;;
                                sh_7440 = 5.min((3 + (i32i(sh_7440) >> (1 & 31))));;
                            } else {
                                if (self.g_G_7138.r().sl_.r().get(i_7438) < sl_7442) {
                                    m_7439 = 12;;
                                    sh_7440 = 5.min((((i32i(sh_7440) >> (1 & 31)) + 1) + self.g_G_7138.r().ed_.r().geti(i_7438)));;
                                }
                            }
                        }
                    }
                }
                if (m_7439 == 16) {
                    if (self.g_G_7138.r().ip_.r().get(i_7438) < ip_7448) {
                        self.f_put_1137_0(i_7438, 13, (if (self.g_G_7138.r().ip_.r().get(i_7438) > (ip_7448 - 0.05)) { 5 } else { self.g_G_7138.r().ik_.r().geti(i_7438) }));
                        break 'c1;
                    }
                    t_3_10235 = ((self.g_G_7138.r().pb_.r().get(i_7438) + ((self.g_G_7138.r().pa_.r().get(i_7438) + wet_7449) * l_g_RW_7178.get((i32f((self.g_G_7138.r().pp_.r().get(i_7438) - wp_7446)) & i32i(63))))) + 0.35);;
                    sh_7440 = (if (t_3_10235 < 0.0) { 0 } else { (if (t_3_10235 > 5.0) { 5 } else { (i32f(t_3_10235) | i32i(0)) }) });;
                }
                self.f_put_1137_0(i_7438, m_7439, sh_7440);
            }
            i_7438 = i_7438 + 1;
        }
    }

    fn f_gust_1134_1(&self, s_7317: &R<S5>, x_7318: f64) -> f64 {
        let mut p_7319: f64 = f64::NAN;
        p_7319 = self.f_m1_619((s_7317.d[19].get() - (x_7318 / 260.0)), 1);
        return (self.f_smooth01_150_3(p_7319, 0, 0.25) * (1.0 - self.f_smooth01_150_2(p_7319, 0.45, 0.9)));
    }

    fn f_put_1137_1(&self, i_7358: f64, m_7359: i64, s_7360: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut h_7361: f64 = f64::NAN;
        let mut n_7362: i64 = 0;
        let mut q_7363: Ta<f32> = <Ta<f32>>::u();
        let mut w_7364: f64 = f64::NAN;
        let mut r_7365: f64 = f64::NAN;
        let mut g_7366: f64 = f64::NAN;
        let mut b_7367: f64 = f64::NAN;
        let mut j_7368: f64 = f64::NAN;
        let mut k_7369: i64 = 0;
        r_7365 = 0.0;
        g_7366 = 0.0;
        b_7367 = 0.0;
        j_7368 = (i_7358 * 3.0);
        n_7362 = 0;;
        'l1: while (n_7362 < self.g_HS_7162.r().len()) {
            h_7361 = self.g_HS_7162.r().get(n_7362);;
            w_7364 = self.g_HW_7160.r().getf(h_7361);;
            k_7369 = (((((m_7359 * 6) + s_7360) * 4) + self.g_G_7138.r().L_.r().atf(h_7361).getif(i_7358)) * 3);;
            q_7363 = self.g_PAL_7161.getf(h_7361);;
            r_7365 = (r_7365 + (q_7363.get(k_7369) * w_7364));;
            g_7366 = (g_7366 + (q_7363.get((k_7369 + 1)) * w_7364));;
            b_7367 = (b_7367 + (q_7363.get((k_7369 + 2)) * w_7364));;
            n_7362 = n_7362 + 1;
        }
        l_g_fb_5.setf(j_7368, r_7365);;
        l_g_fb_5.setf((j_7368 + 1.0), g_7366);;
        l_g_fb_5.setf((j_7368 + 2.0), b_7367);;
    }

    fn f_ribbons_1150(&self, s_7485: &R<S5>) {
        let mut n_7486: i64 = 0;
        let mut r_7487: [f64; 5] = <[f64; 5]>::u();
        let mut a_7488: f64 = f64::NAN;
        let mut y_7489: f64 = f64::NAN;
        let mut x_7490: f64 = f64::NAN;
        let mut w_7491: f64 = f64::NAN;
        let mut u_7492: f64 = f64::NAN;
        let mut t_7493: i64 = 0;
        let mut i_7494: f64 = f64::NAN;
        let mut f_7495: f64 = f64::NAN;
        let mut ft_7496: f64 = f64::NAN;
        let mut c_7497: f64 = f64::NAN;
        let mut e_7498: f64 = f64::NAN;
        let mut n_2_10257: i64 = 0;
        let mut r_3_10259: [f64; 4] = <[f64; 4]>::u();
        let mut t_3_10267: i64 = 0;
        let mut i_3_10270: f64 = f64::NAN;
        f_7495 = (self.g_P_7157.d[18].get() + 0.02);
        ft_7496 = (s_7485.d[20].get() * 0.8);
        n_7486 = 0;;
        'l1: while (n_7486 < self.g_G_7138.r().rb_.r().len()) {
            'c1: {
                r_7487 = self.g_G_7138.r().rb_.r().get(n_7486);;
                a_7488 = self.f_clamp_2_0((((f_7495 - r_7487[0]) * 3.2) + 0.25), 0, 1);;
                if (f_7495 < r_7487[0]) {
                    break 'c1;
                }
                e_7498 = (r_7487[2] + ((r_7487[3] - r_7487[2]) * self.f_smooth01_150_1(((f_7495 - r_7487[0]) * 12.0), 0, 1)));;
                y_7489 = r_7487[2];;
                'l2: while (y_7489 < e_7498) {
                    u_7492 = ((y_7489 - r_7487[2]) / (r_7487[3] - r_7487[2]));;
                    x_7490 = (((r_7487[1] + (r_7487[4] * m::sin(((y_7489 * 0.23) + (n_7486 as f64))))) + ((((u_7492 * u_7492) * 5.0) * self.g_P_7157.d[3].get()) * self.f_gust_1134_1(&s_7485, r_7487[1]))) + (if (y_7489 > (r_7487[2] + 12.0)) { r_7487[4] } else { 0.0 }));;
                    w_7491 = (0.8 + ((1.7 * a_7488) * (0.55 + (0.45 * u_7492))));;
                    t_7493 = 0;;
                    'l3: while ((t_7493 as f64) < w_7491) {
                        'c3: {
                            c_7497 = self.g_G_7138.r().tx_.r().get((((i32f((((y_7489 * 2.1) - ft_7496) + ((n_7486 * 23) as f64))) & i32i(127)) * 64) + (i32i(((n_7486 * 7) + t_7493)) & i32i(63))));;
                            if (c_7497 < (0.36 - (0.25 * a_7488))) {
                                break 'c3;
                            }
                            i_7494 = ((y_7489 * 128.0) + (self.f_clamp_2_1(i64f(m::round((x_7490 + (t_7493 as f64)))), 0, 127) as f64));;
                            self.f_put_1137_1(i_7494, 15, self.f_clamp_2_1(i64f(m::floor(((c_7497 * 4.0) + 1.4))), 0, 5));
                        }
                        t_7493 = t_7493 + 1;
                    }
                    y_7489 = y_7489 + 1.0;
                }
                if (e_7498 > (r_7487[3] - 1.0)) {
                    t_3_10267 = (-2);;
                    'l4: while (t_3_10267 < 4) {
                        if (self.f_hsh_615_1(((((t_3_10267 as f64) * 3.1) + (i64f(m::floor((s_7485.d[20].get() / 6.0))) as f64)) + ((n_7486 * 7) as f64))) < (0.5 * a_7488)) {
                            i_3_10270 = (((r_7487[3] - 1.0) * 128.0) + (self.f_clamp_2_1(i64f(m::round((((r_7487[1] + r_7487[4]) + (t_3_10267 as f64)) + ((5.0 * self.g_P_7157.d[3].get()) * self.f_gust_1134_1(&s_7485, r_7487[1]))))), 0, 127) as f64));;
                            self.f_put_1137_1(i_3_10270, 15, 5);
                        }
                        t_3_10267 = t_3_10267 + 1;
                    }
                }
            }
            n_7486 = n_7486 + 1;
        }
        n_2_10257 = 0;;
        'l5: while (n_2_10257 < self.g_G_7138.r().af_.r().len()) {
            'c5: {
                r_3_10259 = self.g_G_7138.r().af_.r().get(n_2_10257);;
                if (r_3_10259[3] > (0.55 + (0.6 * self.g_P_7157.d[2].get()))) {
                    break 'c5;
                }
                if ((self.g_P_7157.d[0].get() > 0.4) && (r_3_10259[3] > 0.45)) {
                    self.f_put_1137_1(r_3_10259[0], 13, (3 + (i32f(r_3_10259[2]) & i32i(1))));
                    break 'c5;
                }
                self.f_put_1137_1(r_3_10259[0], 17, self.f_clamp_2_1(i64f(m::floor((((self.g_G_7138.r().tx_.r().getf(((((i32f((r_3_10259[1] - (ft_7496 * 0.6))) & i32i(127)) * 64) as f64) + r_3_10259[2])) * 3.4) + 2.4) - r_3_10259[3]))), 1, 5));
            }
            n_2_10257 = n_2_10257 + 1;
        }
    }

    fn f_hue_1139_0(&self, m_7382: i64, s_7383: i64, l_7384: i64) -> Arr<f64> {
        let mut h_7385: f64 = f64::NAN;
        let mut n_7386: i64 = 0;
        let mut k_7387: i64 = 0;
        let mut c_7388: Arr<f64> = <Arr<f64>>::u();
        let mut z_7389: i64 = 0;
        c_7388 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        n_7386 = 0;;
        'l1: while (n_7386 < self.g_HS_7162.r().len()) {
            h_7385 = self.g_HS_7162.r().get(n_7386);;
            k_7387 = (((((m_7382 * 6) + s_7383) * 4) + l_7384) * 3);;
            z_7389 = 0;;
            'l2: while (z_7389 < 3) {
                { let t0 = z_7389; let t1 = c_7388.get(t0); let t2 = (t1 + (self.g_PAL_7161.atf(h_7385).get((k_7387 + z_7389)) * self.g_HW_7160.r().getf(h_7385))); c_7388.set(t0, t2);  };
                z_7389 = z_7389 + 1;
            }
            n_7386 = n_7386 + 1;
        }
        return c_7388.clone();
    }

    fn f_leaps_1149(&self, s_7475: &R<S5>) {
        let l_g_DX_7164 = self.g_DX_7164.sl();
        let mut n_7476: i64 = 0;
        let mut j_7477: i64 = 0;
        let mut q_7478: [f64; 7] = <[f64; 7]>::u();
        let mut u_7479: f64 = f64::NAN;
        let mut i_7480: i64 = 0;
        let mut x_7481: f64 = f64::NAN;
        let mut y_7482: f64 = f64::NAN;
        let mut o_7483: i64 = 0;
        let mut c_7484: Arr<f64> = <Arr<f64>>::u();
        c_7484 = self.f_hue_1139_0(15, 5, 3);
        n_7476 = 0;;
        'l1: while (n_7476 < 7) {
            'c1: {
                q_7478 = self.g_RP_7141.get(n_7476);;
                if ((self.g_P_7157.d[2].get() < (q_7478[4] + 0.12)) || ((self.g_P_7157.d[0].get() > 0.6) && (n_7476 != 0))) {
                    break 'c1;
                }
                j_7477 = 5;;
                'l2: while (j_7477 < 7) {
                    i_7480 = 0;;
                    'l3: while (i_7480 < 2) {
                        u_7479 = self.f_m1_619(((s_7475.d[22].get() * 0.14) + self.f_hsh_615_1(((((n_7476 as f64) * 5.1) + ((i_7480 as f64) * 3.3)) + (j_7477 as f64)))), 1);;
                        o_7483 = (if ((i32i(i_7480) & i32i(1)) != 0) { 1 } else { (-1) });;
                        y_7482 = (((vg(&q_7478, j_7477) + 1.0) - (((7.0 * u_7479) * (1.0 - u_7479)) * (0.7 + (0.6 * self.f_hsh_615_0((i_7480 + n_7476)))))) + ((5.0 * u_7479) * u_7479));;
                        x_7481 = ((self.f_ropeX_1115(q_7478, vg(&q_7478, j_7477)) + ((o_7483 as f64) * ((self.f_ropeW_1116(q_7478, vg(&q_7478, j_7477)) * 0.8) + (u_7479 * 3.4)))) + l_g_DX_7164.get(i64f(m::round(vg(&q_7478, j_7477)))));;
                        self.f_px_20_1(x_7481, y_7482, &c_7484, (if (u_7479 < 0.75) { 0.95 } else { 0.6 }));
                        i_7480 = i_7480 + 1;
                    }
                    j_7477 = j_7477 + 1;
                }
            }
            n_7476 = n_7476 + 1;
        }
    }

    fn f_falls_1148(&self, s_7459: &R<S5>) {
        let l_g_VR_7163 = self.g_VR_7163.sl();
        let l_g_DX_7164 = self.g_DX_7164.sl();
        let mut x_7460: i64 = 0;
        let mut y_7461: i64 = 0;
        let mut j_7462: i64 = 0;
        let mut xs_7464: i64 = 0;
        let mut T_7465: f64 = f64::NAN;
        let mut v_7466: f64 = f64::NAN;
        let mut t_7467: f64 = f64::NAN;
        let mut dx_7469: f64 = f64::NAN;
        let mut ft_7470: f64 = f64::NAN;
        let mut tx_7471: Ta<f32> = <Ta<f32>>::u();
        let mut ice_7472: f64 = f64::NAN;
        let mut ibx_7474: f64 = f64::NAN;
        let mut y_3_10239: i64 = 0;
        let mut x_3_10241: i64 = 0;
        let mut j_3_10243: i64 = 0;
        let mut T_3_10245: f64 = f64::NAN;
        ft_7470 = s_7459.d[20].get();
        tx_7471 = self.g_G_7138.r().tx_.get();
        ice_7472 = (self.g_P_7157.d[0].get() * 1.05);
        ibx_7474 = (if (s_7459.d[33].get() < 9.0) { (1.0 - (self.f_smooth01_150_2(s_7459.d[33].get(), 0.4, 0.5) * (1.0 - self.f_smooth01_150_1(s_7459.d[33].get(), 4, 9)))) } else { 1.0 });
        if (ice_7472 > 0.02) {
            y_7461 = 15;;
            'l1: while (y_7461 < 55) {
                x_7460 = 0;;
                'l2: while (x_7460 < 80) {
                    j_7462 = ((y_7461 * 80) + x_7460);;
                    T_7465 = self.g_G_7138.r().fi_.r().get(j_7462);;
                    if ((((y_7461 > 27) && (y_7461 < 45)) && (x_7460 > 23)) && (x_7460 < 31)) {
                        T_7465 = (T_7465 / m::max(0.05, ibx_7474));;
                    }
                    if (T_7465 < ice_7472) {
                        self.f_put_1137_0((((y_7461 * 128) + x_7460) + 40), 13, (if (T_7465 > (ice_7472 - 0.12)) { 5 } else { self.g_G_7138.r().fs_.r().geti(j_7462) }));
                    }
                    x_7460 = x_7460 + 1;
                }
                y_7461 = y_7461 + 1;
            }
        }
        y_3_10239 = 15;;
        'l3: while (y_3_10239 < 55) {
            v_7466 = l_g_VR_7163.get(y_3_10239);;
            dx_7469 = l_g_DX_7164.get(y_3_10239);;
            x_3_10241 = 50;;
            'l4: while (x_3_10241 < 119) {
                'c4: {
                    xs_7464 = (i64f(m::round(((x_3_10241 as f64) - dx_7469))) - 40);;
                    if ((xs_7464 < 0) || (xs_7464 >= 80)) {
                        break 'c4;
                    }
                    j_3_10243 = ((y_3_10239 * 80) + xs_7464);;
                    T_3_10245 = (v_7466 - self.g_G_7138.r().ft_.r().get(j_3_10243));;
                    if (T_3_10245 < 0.0) {
                        break 'c4;
                    }
                    t_7467 = ((((self.g_G_7138.r().fb_.r().get(j_3_10243) + 0.5) + ((tx_7471.get((((i32f((self.g_G_7138.r().fq_.r().get(j_3_10243) - ft_7470)) & i32i(127)) * 64) + self.g_G_7138.r().fc_.r().geti(j_3_10243))) - 0.5) * (2.0 - (0.7 * self.g_P_7157.d[9].get())))) + (0.35 * self.g_P_7157.d[9].get())) + (0.5 * self.g_P_7157.d[1].get()));;
                    self.f_putF_1138(((y_3_10239 * 128) + x_3_10241), (if (t_7467 < 0.0) { 0 } else { (if (t_7467 > 5.0) { 5 } else { (i32f(t_7467) | i32i(0)) }) }), 3);
                }
                x_3_10241 = x_3_10241 + 1;
            }
            y_3_10239 = y_3_10239 + 1;
        }
        self.f_leaps_1149(&s_7459);
    }

    fn f_hue_1139_1(&self, m_7382: i64, s_7383: i64, l_7384: [f64; 3]) -> Arr<f64> {
        let mut h_7385: f64 = f64::NAN;
        let mut n_7386: i64 = 0;
        let mut k_7387: f64 = f64::NAN;
        let mut c_7388: Arr<f64> = <Arr<f64>>::u();
        let mut z_7389: i64 = 0;
        c_7388 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        n_7386 = 0;;
        'l1: while (n_7386 < self.g_HS_7162.r().len()) {
            h_7385 = self.g_HS_7162.r().get(n_7386);;
            k_7387 = ((((((m_7382 * 6) + s_7383) * 4) as f64) + vgf(&l_7384, h_7385)) * 3.0);;
            z_7389 = 0;;
            'l2: while (z_7389 < 3) {
                { let t0 = z_7389; let t1 = c_7388.get(t0); let t2 = (t1 + (self.g_PAL_7161.atf(h_7385).getf((k_7387 + (z_7389 as f64))) * self.g_HW_7160.r().getf(h_7385))); c_7388.set(t0, t2);  };
                z_7389 = z_7389 + 1;
            }
            n_7386 = n_7386 + 1;
        }
        return c_7388.clone();
    }

    fn f_px_20_2(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7792: i64 = 0;
        let mut y_2_7793: i64 = 0;
        let mut c_2_7794: Arr<f64> = <Arr<f64>>::u();
        x_2_7792 = i64f(m::floor(x_367));;
        y_2_7793 = y_368;;
        if (((((x_2_7792 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7792 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7793 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7793 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7794 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7793 * 128) + x_2_7792) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7794.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7794.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7794.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7794.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7794.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7794.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_splash_1162_0(&self, x_7646: f64, y_7647: i64, u_7648: f64, h_7649: i64, c_7650: &Arr<f64>) {
        let mut i_7651: i64 = 0;
        let mut a_7652: f64 = f64::NAN;
        let mut b_7653: i64 = 0;
        if ((u_7648 < 0.0) || (u_7648 > 1.0)) {
            return;
        }
        i_7651 = (-4);;
        'l1: while (i_7651 <= 4) {
            a_7652 = ((((h_7649 as f64) * (1.0 - ((i_7651.abs() as f64) / 5.5))) * (0.6 + (0.6 * self.f_hsh_615_1((((i_7651 as f64) * 3.3) + x_7646))))) * m::sin((u_7648 * 3.141592653589793)));;
            b_7653 = 0;;
            'l2: while ((b_7653 as f64) < a_7652) {
                self.f_px_20_2((x_7646 + ((i_7651 as f64) * (0.8 + (u_7648 * 0.7)))), (y_7647 - b_7653), &c_7650, (if ((b_7653 as f64) > (a_7652 - 1.5)) { 0.75 } else { 1.0 }));
                b_7653 = b_7653 + 1;
            }
            i_7651 = i_7651 + 1;
        }
    }

    fn f_ringw_1163(&self, x_7654: f64, y_7655: f64, u_7656: f64, c_7657: &Arr<f64>) {
        let mut r_7658: f64 = f64::NAN;
        let mut i_7659: i64 = 0;
        let mut X_7660: f64 = f64::NAN;
        let mut a_7661: i64 = 0;
        let mut b_7662: i64 = 0;
        r_7658 = (2.0 + (u_7656 * 11.0));
        if ((u_7656 < 0.0) || (u_7656 > 1.0)) {
            return;
        }
        i_7659 = 0;;
        'l1: while (i_7659 < 40) {
            X_7660 = (((i_7659 as f64) / 40.0) * 6.283185307179586);;
            a_7661 = i64f(m::round((x_7654 + (m::cos(X_7660) * r_7658))));
            b_7662 = i64f(m::round((y_7655 + ((m::sin(X_7660) * r_7658) * 0.3))));
            if (((((a_7661 >= 0) && (a_7661 < 128)) && (b_7662 > 49)) && (b_7662 < 64)) && (self.g_G_7138.r().m_.r().geti(((b_7662 * 128) + a_7661)) == 16)) {
                self.f_px_20_0(a_7661, b_7662, &c_7657, ((1.0 - u_7656) * 0.8));
            }
            i_7659 = i_7659 + 1;
        }
    }

    fn f_rocks_1166(&self, k_7680: &R<S8>, s_7681: &R<S5>) {
        let mut u_7682: f64 = f64::NAN;
        let mut n_7683: i64 = 0;
        let mut t_7684: f64 = f64::NAN;
        let mut x_7685: f64 = f64::NAN;
        let mut y_7686: f64 = f64::NAN;
        let mut c_7687: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut w_7688: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10367: f64 = f64::NAN;
        u_7682 = s_7681.d[30].get();
        w_7688 = self.f_hue_1139_1(15, 5, [3.0, 2.0, 3.0]);
        if (u_7682 > 6.0) {
            return;
        }
        c_7687 = Arr::<Arr<f64>>::of(vec![self.f_hue_1139_1(10, 2, [2.0, 2.0, 2.0]), self.f_hue_1139_1(10, 0, [1.0, 1.0, 0.0])]);;
        n_7683 = 0;;
        'l1: while (n_7683 < 4) {
            'c1: {
                t_7684 = ((u_7682 - ((n_7683 as f64) * 0.32)) - (if (n_7683 > 2) { 0.4 } else { 0.0 }));;
                if (t_7684 < 0.0) {
                    break 'c1;
                }
                if (t_7684 < 1.05) {
                    x_7685 = ((94.5 - ((n_7683 as f64) * 2.6)) + (m::sin((t_7684 * 9.0)) * 0.3));;
                    y_7686 = (17.0 + ((27.0 * t_7684) * t_7684));;
                } else {
                    if (t_7684 < 1.85) {
                        x_7685 = ((94.5 - ((n_7683 as f64) * 2.6)) - ((t_7684 - 1.05) * ((9 - (n_7683 * 5)) as f64)));;
                        y_7686 = ((46.5 - (13.0 * (t_7684 - 1.05))) + ((32.0 * (t_7684 - 1.05)) * (t_7684 - 1.05)));;
                    } else {
                        x_2_10367 = ((94.5 - ((n_7683 as f64) * 2.6)) - (0.8 * ((9 - (n_7683 * 5)) as f64)));;
                        self.f_splash_1162_0(x_2_10367, 56, ((t_7684 - 1.85) / 0.8), (5 + (2 * (i32i(n_7683) & i32i(1)))), &w_7688);
                        self.f_ringw_1163(x_2_10367, 57.5, ((t_7684 - 1.85) / 1.5), &w_7688);
                        break 'c1;
                    }
                }
                self.f_px_20_1(x_7685, y_7686, &c_7687.get(0), f64::NAN);
                self.f_px_20_1((x_7685 + 1.0), y_7686, &c_7687.get(0), f64::NAN);
                self.f_px_20_1(x_7685, (y_7686 + 1.0), &c_7687.get(1), f64::NAN);
                self.f_px_20_1((x_7685 + 1.0), (y_7686 + 1.0), &c_7687.get(1), f64::NAN);
                if (n_7683 < 2) {
                    self.f_px_20_1((x_7685 - 1.0), (y_7686 + 1.0), &c_7687.get(1), f64::NAN);
                    self.f_px_20_1((x_7685 - 1.0), y_7686, &c_7687.get(0), f64::NAN);
                    self.f_px_20_1(x_7685, (y_7686 + 2.0), &c_7687.get(1), f64::NAN);
                    self.f_px_20_1((x_7685 + 1.0), (y_7686 + 2.0), &c_7687.get(1), f64::NAN);
                    self.f_px_20_1(x_7685, (y_7686 - 1.0), &c_7687.get(0), f64::NAN);
                }
            }
            n_7683 = n_7683 + 1;
        }
    }

    fn f_splash_1162_1(&self, x_7646: i64, y_7647: f64, u_7648: f64, h_7649: i64, c_7650: &Arr<f64>) {
        let mut i_7651: i64 = 0;
        let mut a_7652: f64 = f64::NAN;
        let mut b_7653: i64 = 0;
        if ((u_7648 < 0.0) || (u_7648 > 1.0)) {
            return;
        }
        i_7651 = (-4);;
        'l1: while (i_7651 <= 4) {
            a_7652 = ((((h_7649 as f64) * (1.0 - ((i_7651.abs() as f64) / 5.5))) * (0.6 + (0.6 * self.f_hsh_615_1((((i_7651 as f64) * 3.3) + (x_7646 as f64)))))) * m::sin((u_7648 * 3.141592653589793)));;
            b_7653 = 0;;
            'l2: while ((b_7653 as f64) < a_7652) {
                self.f_px_20_1(((x_7646 as f64) + ((i_7651 as f64) * (0.8 + (u_7648 * 0.7)))), (y_7647 - (b_7653 as f64)), &c_7650, (if ((b_7653 as f64) > (a_7652 - 1.5)) { 0.75 } else { 1.0 }));
                b_7653 = b_7653 + 1;
            }
            i_7651 = i_7651 + 1;
        }
    }

    fn f_log_1164(&self, k_7663: &R<S8>, s_7664: &R<S5>) {
        let l_g_DX_7164 = self.g_DX_7164.sl();
        let mut u_7665: f64 = f64::NAN;
        let mut x_7666: f64 = f64::NAN;
        let mut y_7667: f64 = f64::NAN;
        let mut a_7668: f64 = f64::NAN;
        let mut l_7669: i64 = 0;
        let mut i_7670: i64 = 0;
        let mut c_7671: Arr<f64> = <Arr<f64>>::u();
        let mut d_7672: i64 = 0;
        let mut f_7673: f64 = f64::NAN;
        let mut W5_7674: Arr<f64> = <Arr<f64>>::u();
        let mut D_7675: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut X_7676: i64 = 0;
        let mut Y_7677: i64 = 0;
        let mut f_2_10357: f64 = f64::NAN;
        let mut f_3_10358: f64 = f64::NAN;
        let mut i_3_10362: f64 = f64::NAN;
        u_7665 = s_7664.d[29].get();
        l_7669 = 9;
        if (u_7665 > 24.0) {
            return;
        }
        W5_7674 = self.f_hue_1139_1(15, 5, [3.0, 2.0, 3.0]);
        D_7675 = Arr::<Arr<f64>>::of(vec![self.f_hue_1139_1(10, 0, [1.0, 1.0, 1.0]), self.f_hue_1139_1(10, 2, [2.0, 2.0, 2.0]), self.f_hue_1139_1(10, 4, [3.0, 3.0, 3.0])]);
        if (u_7665 < 1.6) {
            x_7666 = (84.0 - (u_7665 * 1.5));;
            y_7667 = 14.6;;
            a_7668 = 0.05;;
        } else {
            if (u_7665 < 2.3) {
                f_7673 = ((u_7665 - 1.6) / 0.7);;
                x_7666 = 81.6;;
                y_7667 = (14.6 + ((f_7673 * f_7673) * 4.0));;
                a_7668 = (f_7673 * 1.35);;
            } else {
                if (u_7665 < 3.7) {
                    f_2_10357 = ((u_7665 - 2.3) / 1.4);;
                    y_7667 = (18.6 + ((37.0 * f_2_10357) * (0.45 + (0.55 * f_2_10357))));;
                    x_7666 = ((81.6 - (6.0 * f_2_10357)) + (l_g_DX_7164.get(self.f_clamp_2_1(i64f(m::round(y_7667)), 15, 54)) * 0.5));;
                    a_7668 = (1.35 + (0.5 * m::sin((f_2_10357 * 7.0))));;
                    if (y_7667 > 54.0) {
                        return;
                    }
                } else {
                    if (u_7665 < 5.0) {
                        self.f_splash_1162_0(75.6, 55, ((u_7665 - 3.7) / 1.1), 13, &W5_7674);
                        self.f_ringw_1163(75.0, 57.0, ((u_7665 - 3.7) / 1.3), &W5_7674);
                        if (u_7665 < 4.6) {
                            return;
                        }
                        f_3_10358 = ((u_7665 - 4.6) / 0.4);;
                        x_7666 = 72.0;;
                        y_7667 = (61.0 - (f_3_10358 * 2.0));;
                        a_7668 = ((0.5 * (1.0 - f_3_10358)) + 0.1);;
                    } else {
                        x_7666 = (72.0 - ((u_7665 - 5.0) * 4.6));;
                        y_7667 = ((59.4 + (1.4 * self.f_smooth01_150_1(u_7665, 5, 9))) + (0.5 * m::sin((k_7663.t_.get() * 1.6))));;
                        a_7668 = (0.1 * m::sin((k_7663.t_.get() * 0.9)));;
                        if (x_7666 < -9.0) {
                            return;
                        }
                        c_7671 = self.f_hue_1139_0(16, 4, 2);;
                        i_7670 = 0;;
                        'l1: while ((i_7670 as f64) < (6.0 + (3.0 * m::sin((u_7665 * 2.0))))) {
                            if ((i_7670 % 4) != 3) {
                                self.f_px_20_1(((x_7666 + 6.0) + (i_7670 as f64)), (y_7667 + 1.0), &c_7671, 0.7);
                                if (i_7670 > 2) {
                                    self.f_px_20_1(((x_7666 + 5.0) + (i_7670 as f64)), (y_7667 + 2.0), &c_7671, 0.4);
                                }
                            }
                            i_7670 = i_7670 + 1;
                        }
                    }
                }
            }
        }
        i_3_10362 = (((-l_7669) as f64) / 2.0);;
        'l2: while (i_3_10362 <= ((l_7669 as f64) / 2.0)) {
            d_7672 = 0;;
            'l3: while (d_7672 < 3) {
                'c3: {
                    X_7676 = i64f(m::round(((x_7666 + (m::cos(a_7668) * i_3_10362)) - (m::sin(a_7668) * ((d_7672 - 1) as f64)))));
                    Y_7677 = i64f(m::round(((y_7667 + (m::sin(a_7668) * i_3_10362)) + (m::cos(a_7668) * ((d_7672 - 1) as f64)))));
                    if (((u_7665 >= 4.6) && (d_7672 == 2)) || ((u_7665 < 1.7) && (Y_7677 > 15))) {
                        break 'c3;
                    }
                    if (((u_7665 > 2.3) && (u_7665 < 3.7)) && (self.f_m1_619((((i_3_10362 * 3.0) + ((d_7672 * 5) as f64)) + (i64f(m::floor((u_7665 * 9.0))) as f64)), 7) < 1.0)) {
                        break 'c3;
                    }
                    self.f_px_20_0(X_7676, Y_7677, &(if (a_7668 > 0.8) { D_7675.get((if (d_7672 == 0) { 1 } else { (if (d_7672 == 1) { 2 } else { 0 }) })) } else { D_7675.get((2 - d_7672)) }), f64::NAN);
                }
                d_7672 = d_7672 + 1;
            }
            i_3_10362 = (i_3_10362 + 0.5);;
        }
        if (((u_7665 > 2.0) && (u_7665 < 2.3)) || (u_7665 >= 4.6)) {
            return;
        }
        Arr::of([29.0, 43.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut Y_7678: f64 = b0_; let mut n_7679: i64 = b1_;         self.f_splash_1162_1((80 - (n_7679 * 3)), Y_7678, ((u_7665 - (if (n_7679 != 0) { 3.32 } else { 2.95 })) / 0.6), 6, &W5_7674);
 });
    }

    fn f_breaks_1168(&self, k_7695: &R<S8>, s_7696: &R<S5>) {
        let mut u_7697: f64 = f64::NAN;
        let mut i_7698: i64 = 0;
        let mut x_7699: f64 = f64::NAN;
        let mut y_7700: f64 = f64::NAN;
        let mut c_7701: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut w_7702: Arr<f64> = <Arr<f64>>::u();
        let mut q_7703: i64 = 0;
        let mut u_2_10370: f64 = f64::NAN;
        let mut c_3_10372: Arr<f64> = <Arr<f64>>::u();
        let mut w_3_10374: f64 = f64::NAN;
        let mut i_3_10376: i64 = 0;
        let mut y_3_10378: f64 = f64::NAN;
        let mut x_3_10380: f64 = f64::NAN;
        u_7697 = (s_7696.d[33].get() - 0.4);
        if (((u_7697 > 0.0) && (u_7697 < 2.4)) && (self.g_P_7157.d[0].get() > 0.3)) {
            c_7701 = Arr::<Arr<f64>>::of(vec![self.f_hue_1139_0(13, 5, 3), self.f_hue_1139_0(13, 2, 2)]);;
            w_7702 = self.f_hue_1139_1(15, 5, [3.0, 2.0, 3.0]);;
            i_7698 = 0;;
            'l1: while (i_7698 < 7) {
                y_7700 = ((((30 + ((i_7698 % 3) * 3)) as f64) + ((22.0 * m::max(0.0, (u_7697 - ((i_7698 as f64) * 0.03)))) * m::max(0.0, (u_7697 - ((i_7698 as f64) * 0.03))))) + (3.0 * u_7697));;
                x_7699 = (63.5 + ((i_7698 as f64) * 1.2));;
                if (y_7700 < 54.0) {
                    q_7703 = 0;
                    'l2: while (q_7703 < (4 + (i_7698 % 3))) {
                        self.f_px_20_1(x_7699, (y_7700 + (q_7703 as f64)), &c_7701.get((i32i((q_7703 + i_7698)) & i32i(1))), f64::NAN);
                        q_7703 = q_7703 + 1;
                    }
                } else {
                    self.f_splash_1162_0((x_7699 + (((i_7698 - 3) * 2) as f64)), 55, (((u_7697 - 0.95) - ((i_7698 as f64) * 0.02)) / 1.0), 7, &w_7702);
                }
                i_7698 = i_7698 + 1;
            }
            self.f_ringw_1163(66.0, 57.0, ((u_7697 - 1.0) / 1.3), &w_7702);
        }
        u_2_10370 = s_7696.d[34].get();;
        if ((u_2_10370 < 3.4) && (self.g_P_7157.d[13].get() > 0.4)) {
            c_3_10372 = self.f_hue_1139_1(11, 5, [3.0, 2.0, 3.0]);;
            i_3_10376 = 0;;
            'l3: while (i_3_10376 < 46) {
                'c3: {
                    x_3_10380 = (47.0 + (9.0 * self.f_hsh_615_1(((i_3_10376 as f64) * 3.7))));;
                    w_3_10374 = (u_2_10370 - (self.f_hsh_615_1(((i_3_10376 as f64) * 1.3)) * 1.5));;
                    y_3_10378 = ((19.0 + ((17.0 * w_3_10374) * w_3_10374)) + (3.0 * w_3_10374));;
                    if ((w_3_10374 < 0.0) || (y_3_10378 > 52.0)) {
                        break 'c3;
                    }
                    self.f_px_20_1((x_3_10380 + m::sin(((i_3_10376 as f64) + (u_2_10370 * 2.0)))), y_3_10378, &c_3_10372, (if ((i_3_10376 % 3) != 0) { 0.9 } else { 0.55 }));
                    if ((i_3_10376 % 2) != 0) {
                        self.f_px_20_1(((x_3_10380 + m::sin(((i_3_10376 as f64) + (u_2_10370 * 2.0)))) + 1.0), y_3_10378, &c_3_10372, 0.7);
                    }
                }
                i_3_10376 = i_3_10376 + 1;
            }
        }
    }

    fn f_foam_1151(&self, k_7499: &R<S8>, s_7500: &R<S5>) {
        let l_g_VR_7163 = self.g_VR_7163.sl();
        let l_g_DX_7164 = self.g_DX_7164.sl();
        let mut x_7501: i64 = 0;
        let mut y_7502: i64 = 0;
        let mut h_7503: f64 = f64::NAN;
        let mut i_7504: i64 = 0;
        let mut v_7505: f64 = f64::NAN;
        let mut sh_7506: f64 = f64::NAN;
        let mut t_7507: f64 = f64::NAN;
        let mut u_7508: f64 = f64::NAN;
        let mut w_7509: f64 = f64::NAN;
        let mut n_7510: i64 = 0;
        let mut hw_7511: f64 = f64::NAN;
        let mut y_2_10274: i64 = 0;
        let mut i_3_10277: i64 = 0;
        v_7505 = (l_g_VR_7163.get(53) * (1.0 - (0.5 * self.g_P_7157.d[0].get())));
        sh_7506 = (l_g_DX_7164.get(53) * 0.7);
        t_7507 = (s_7500.d[22].get() * 0.16);
        hw_7511 = (11.5 + (5.5 * v_7505));
        x_7501 = i64f(m::floor(((79.0 - hw_7511) + sh_7506)));;
        'l1: while ((x_7501 as f64) < ((79.0 + hw_7511) + sh_7506)) {
            u_7508 = (m::abs((((x_7501 - 79) as f64) - sh_7506)) / hw_7511);;
            w_7509 = ((1.0 - (u_7508 * u_7508)) * v_7505);;
            h_7503 = (w_7509 * (1.0 + ((8.5 * m::pow(self.f_wnoise_616_0(((x_7501 as f64) * 0.42), ((t_7507 * 2.2) + 3.0)), 1.6)) * (0.5 + (0.8 * self.f_hsh_615_1(((i64f(m::floor(((x_7501 as f64) / 2.0))) as f64) * 5.7)))))));;
            y_7502 = 0;;
            'l2: while ((y_7502 as f64) < h_7503) {
                i_7504 = ((self.f_clamp_2_1((54 - y_7502), 0, 63) * 128) + self.f_clamp_2_1(i64f(m::round(((x_7501 as f64) + (((y_7502 as f64) * self.g_P_7157.d[3].get()) * 0.7)))), 0, 127));;
                self.f_put_1137_0(i_7504, 15, (if ((y_7502 as f64) > (h_7503 - 1.4)) { 4 } else { 5 }));
                y_7502 = y_7502 + 1;
            }
            n_7510 = (2 + i64f(m::floor(((w_7509 * 2.6) * self.f_wnoise_616_0(((x_7501 as f64) * 0.3), (t_7507 + 9.0))))));;
            y_2_10274 = 0;;
            'l3: while (y_2_10274 < n_7510) {
                if (self.f_wnoise_616_0((((x_7501 as f64) * 0.33) - (((if (x_7501 > 79) { 1 } else { (-1) }) as f64) * t_7507)), (((y_2_10274 as f64) * 1.3) + t_7507)) > (0.3 + ((y_2_10274 as f64) * 0.09))) {
                    i_3_10277 = (((55 + y_2_10274) * 128) + self.f_clamp_2_1(x_7501, 0, 127));;
                    if (self.g_G_7138.r().m_.r().geti(i_3_10277) == 16) {
                        self.f_put_1137_0(i_3_10277, 15, (if (y_2_10274 < 1) { 5 } else { 4 }));
                    }
                }
                y_2_10274 = y_2_10274 + 1;
            }
            x_7501 = x_7501 + 1;
        }
    }

    fn f_bridge_1158(&self, k_7609: &R<S8>, s_7610: &R<S5>) {
        let mut x_7611: i64 = 0;
        let mut u_7612: f64 = f64::NAN;
        let mut y_7613: i64 = 0;
        let mut g_7614: f64 = f64::NAN;
        let mut y0_7615: i64 = 0;
        let mut y1_7616: i64 = 0;
        let mut d_7617: f64 = f64::NAN;
        let mut c_7618: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7619: Arr<f64> = <Arr<f64>>::u();
        let mut r_7620: Arr<f64> = <Arr<f64>>::u();
        let mut r2_7621: Arr<f64> = <Arr<f64>>::u();
        let mut sno_7622: Arr<f64> = <Arr<f64>>::u();
        let mut sn_7623: f64 = f64::NAN;
        let mut sg_7624: f64 = f64::NAN;
        let mut w_7625: f64 = f64::NAN;
        let mut d_2_10339: i64 = 0;
        let mut y_3_10342: i64 = 0;
        g_7614 = (self.g_P_7157.d[3].get() * self.f_gust_1134_0(&s_7610, 76));
        c_7618 = self.f_hue_1139_1(10, 0, [1.0, 1.0, 0.0]);
        c1_7619 = self.f_hue_1139_1(10, 4, [3.0, 3.0, 2.0]);
        r_7620 = self.f_hue_1139_1(10, 1, [1.0, 1.0, 1.0]);
        r2_7621 = self.f_hue_1139_1(10, 2, [2.0, 2.0, 2.0]);
        sno_7622 = self.f_hue_1139_1(11, 5, [3.0, 3.0, 3.0]);
        sn_7623 = m::max(m::max(self.g_P_7157.d[13].get(), (self.g_P_7157.d[14].get() * 0.7)), (self.g_P_7157.d[15].get() * 0.7));
        x_7611 = 49;;
        'l1: while (x_7611 <= 103) {
            'c1: {
                u_7612 = (((x_7611 - 49) as f64) / 54.0);;
                sg_7624 = ((4.0 * u_7612) * (1.0 - u_7612));;
                w_7625 = (sg_7624 * (((0.55 * m::sin(((k_7609.t_.get() * 0.95) + (u_7612 * 1.5)))) + (self.g_P_7157.d[3].get() * (0.7 * m::sin(((k_7609.t_.get() * 2.4) + (u_7612 * 6.0)))))) - (g_7614 * 1.6)));;
                d_7617 = (((18.5 - (u_7612 * 5.0)) + (10.0 * sg_7624)) + w_7625);;
                y_7613 = i64f(m::round(d_7617));;
                y0_7615 = i64f(m::round(((((18.5 - (u_7612 * 5.0)) - 5.0) + (10.8 * sg_7624)) + (w_7625 * 1.15))));;
                y1_7616 = (y0_7615 - 1);;
                self.f_px_20_0(x_7611, y0_7615, &r_7620, f64::NAN);
                if ((((((((x_7611 == 53) || (x_7611 == 58)) || (x_7611 == 64)) || (x_7611 == 69)) || (x_7611 == 81)) || (x_7611 == 87)) || (x_7611 == 94)) || (x_7611 == 99)) {
                    d_2_10339 = (y0_7615 + 1);;
                    'l2: while (d_2_10339 < y_7613) {
                        self.f_px_20_0(x_7611, d_2_10339, &r2_7621, f64::NAN);
                        d_2_10339 = d_2_10339 + 1;
                    }
                }
                if (((x_7611 == 66) || (x_7611 == 67)) || (x_7611 == 90)) {
                    self.f_px_20_0(x_7611, (y_7613 + 1), &r_7620, f64::NAN);
                    break 'c1;
                }
                self.f_px_20_0(x_7611, y_7613, &(if ((x_7611 % 3) == 2) { r2_7621.clone() } else { c1_7619.clone() }), f64::NAN);
                self.f_px_20_0(x_7611, (y_7613 + 1), &c_7618, f64::NAN);
                if (sn_7623 > 0.25) {
                    self.f_px_20_0(x_7611, (y_7613 - (if (sn_7623 > 0.6) { 1 } else { 0 })), &sno_7622, f64::NAN);
                }
            }
            x_7611 = x_7611 + 1;
        }
        y_3_10342 = 0;;
        'l3: while (y_3_10342 < 8) {
            self.f_px_20_0(48, (12 + y_3_10342), &r2_7621, f64::NAN);
            self.f_px_20_0(49, (12 + y_3_10342), &c_7618, f64::NAN);
            self.f_px_20_0(103, (7 + y_3_10342), &r2_7621, f64::NAN);
            self.f_px_20_0(104, (7 + y_3_10342), &c_7618, f64::NAN);
            y_3_10342 = y_3_10342 + 1;
        }
        if (sn_7623 > 0.25) {
            self.f_px_20_0(48, 11, &sno_7622, f64::NAN);
            self.f_px_20_0(49, 11, &sno_7622, f64::NAN);
            self.f_px_20_0(103, 6, &sno_7622, f64::NAN);
            self.f_px_20_0(104, 6, &sno_7622, f64::NAN);
        }
    }

    fn f_mist_1152(&self, k_7512: &R<S8>, s_7513: &R<S5>, F_7514: &R<S9>) {
        let l_g_VR_7163 = self.g_VR_7163.sl();
        let l_g_DX_7164 = self.g_DX_7164.sl();
        let mut x_7515: i64 = 0;
        let mut y_7516: i64 = 0;
        let mut j_7518: i64 = 0;
        let mut a_7519: f64 = f64::NAN;
        let mut e_7520: f64 = f64::NAN;
        let mut v_7521: f64 = f64::NAN;
        let mut dx_7522: f64 = f64::NAN;
        let mut sx_7523: i64 = 0;
        let mut sy_7524: i64 = 0;
        let mut nb_7525: Ta<f32> = <Ta<f32>>::u();
        let mut dn_7526: f64 = f64::NAN;
        let mut c0_7527: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7528: Arr<f64> = <Arr<f64>>::u();
        let mut bl_7530: f64 = f64::NAN;
        let mut amp_7531: f64 = f64::NAN;
        let mut r_7534: f64 = f64::NAN;
        let mut sx_2_10279: i64 = 0;
        let mut c0_2_10280: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_10281: i64 = 0;
        let mut x_3_10283: i64 = 0;
        let mut e_3_10285: f64 = f64::NAN;
        let mut a_3_10289: f64 = f64::NAN;
        let mut a_4_10290: f64 = f64::NAN;
        v_7521 = self.f_clamp_2_2(l_g_VR_7163.get(50), 0.1, 1.4);
        dx_7522 = l_g_DX_7164.get(53);
        sx_7523 = i64f(m::floor((s_7513.d[22].get() * (0.5 + (1.6 * self.g_P_7157.d[3].get())))));
        sy_7524 = i64f(m::floor(s_7513.d[22].get()));
        nb_7525 = self.g_G_7138.r().nb_.get();
        bl_7530 = self.g_P_7157.d[3].get();
        amp_7531 = ((((0.42 + (0.62 * v_7521)) * (1.0 - (0.55 * self.g_P_7157.d[0].get()))) * (1.0 - (0.35 * self.f_wt_1140(&s_7513, Sym(145))))) * (1.0 - (0.4 * self.g_P_7157.d[9].get())));
        c0_7527 = self.f_mix_4(&self.f_hue_1139_1(15, 5, [3.0, 1.0, 2.0]), &self.g_CUR_7159.get(5), 0.35);;
        c1_7528 = self.f_mix_4(&self.f_hue_1139_0(15, 5, 3), &self.g_CUR_7159.get(5), 0.15);;
        c0_2_10280 = self.f_mix_4(&c0_7527, &Arr::<f64>::of(vec![(c0_7527.get(0) * 1.04), (c0_7527.get(1) * 0.96), (c0_7527.get(2) * 0.84)]), self.g_P_7157.d[9].get());;
        y_7516 = 24;;
        'l1: while (y_7516 < 63) {
            x_7515 = 34;;
            'l2: while (x_7515 < 128) {
                'c2: {
                    e_7520 = ((((x_7515 - 79) as f64) - (dx_7522 * 1.1)) / ((21.0 + (14.0 * bl_7530)) + (6.0 * v_7521)));;
                    if ((bl_7530 > 0.05) && (e_7520 > 0.0)) {
                        e_7520 = (e_7520 * (1.0 - (0.45 * bl_7530)));;
                    }
                    r_7534 = (((y_7516 - 54) as f64) / (if (y_7516 < 54) { (8.0 + (4.0 * v_7521)) } else { 6.0 }));;
                    dn_7526 = m::exp(((-((e_7520 * e_7520) + (r_7534 * r_7534))) * 1.5));;
                    if (dn_7526 < 0.12) {
                        break 'c2;
                    }
                    a_7519 = ((((((nb_7525.get((((i32i((y_7516 + sy_7524)) & i32i(63)) * 256) + (i32i((x_7515 - sx_7523)) & i32i(255)))) * 0.75) + 0.18) * dn_7526) * amp_7531) * 1.75) - 0.2);;
                    if (a_7519 <= 0.06) {
                        break 'c2;
                    }
                    a_3_10289 = ((4.min(i64f(m::ceil((a_7519 * 6.0)))) as f64) * 0.155);;
                    j_7518 = (((y_7516 * 128) + x_7515) * 3);;
                    self.f_bl3_618(j_7518, &(if ((y_7516 < 31) && (self.g_HW_7160.r().get(1) > 0.5)) { c1_7528.clone() } else { c0_2_10280.clone() }), a_3_10289);
                }
                x_7515 = x_7515 + 1;
            }
            y_7516 = y_7516 + 1;
        }
        if ((self.g_P_7157.d[1].get() > 0.02) || (bl_7530 > 0.4)) {
            e_3_10285 = m::max(self.g_P_7157.d[1].get(), ((bl_7530 - 0.4) * 0.6));;
            sx_2_10279 = i64f(m::floor((s_7513.d[22].get() * 5.0)));;
            y_2_10281 = 16;;
            'l3: while (y_2_10281 < 64) {
                x_3_10283 = 60;;
                'l4: while (x_3_10283 < 128) {
                    a_4_10290 = ((((nb_7525.get((((i32i((((y_2_10281 * 2) + (i32i(x_3_10283) >> (1 & 31))) + 11)) & i32i(63)) * 256) + (i32i((x_3_10283 - sx_2_10279)) & i32i(255)))) - 0.5) * 3.0) * self.f_smooth01_150_4(x_3_10283, 66, 90)) * (0.5 + (0.5 * self.f_gust_1134_0(&s_7513, x_3_10283))));;
                    if (a_4_10290 > 0.05) {
                        self.f_bl3_618((((y_2_10281 * 128) + x_3_10283) * 3), &c0_2_10280, ((((3.min(i64f(m::ceil((a_4_10290 * 3.0)))) as f64) * 0.1) * e_3_10285) * self.f_smooth01_150_4(y_2_10281, 26, 44)));
                    }
                    x_3_10283 = x_3_10283 + 1;
                }
                y_2_10281 = y_2_10281 + 1;
            }
        }
    }

    fn f_light_1153(&self, k_7535: &R<S8>, s_7536: &R<S5>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7537: i64 = 0;
        let mut y_7538: i64 = 0;
        let mut j_7539: i64 = 0;
        let mut a_7540: f64 = f64::NAN;
        let mut b_7541: f64 = f64::NAN;
        let mut d_7542: i64 = 0;
        let mut c_7543: Arr<f64> = <Arr<f64>>::u();
        let mut L_7544: f64 = f64::NAN;
        let mut X_7545: f64 = f64::NAN;
        let mut w_7546: f64 = f64::NAN;
        let mut y_3_10293: i64 = 0;
        let mut b_3_10295: f64 = f64::NAN;
        let mut x_3_10297: i64 = 0;
        let mut a_2_10298: f64 = f64::NAN;
        let mut a_4_10300: f64 = f64::NAN;
        let mut j_3_10302: i64 = 0;
        if (self.g_P_7157.d[19].get() > 0.02) {
            y_7538 = 14;;
            'l1: while (y_7538 < 64) {
                b_7541 = ((((y_7538 as f64) * 0.55) + (3.0 * m::sin(((y_7538 as f64) * 0.21)))) - (k_7535.t_.get() * 6.5));;
                x_7537 = 0;;
                'l2: while (x_7537 < 128) {
                    'c2: {
                        if !(self.g_G_7138.r().m_.r().geti(((y_7538 * 128) + x_7537)) != 0) {
                            break 'c2;
                        }
                        a_7540 = self.f_clamp_2_0(((self.g_G_7138.r().nb_.r().get(((37 * 256) + (i32f((((x_7537 as f64) + b_7541) * 0.42)) & i32i(255)))) - 0.47) * 8.0), 0, 1);;
                        a_2_10298 = ((i64f(m::ceil((a_7540 * 3.0))) as f64) / 3.0);;
                        if (a_2_10298 > 0.0) {
                            a_2_10298 = (a_2_10298 * (0.32 * self.g_P_7157.d[19].get()));;
                            j_7539 = (((y_7538 * 128) + x_7537) * 3);;
                            { let t0 = j_7539; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * (1.0 - (a_2_10298 * 1.1))); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (j_7539 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * (1.0 - (a_2_10298 * 0.95))); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (j_7539 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * (1.0 - (a_2_10298 * 0.55))); l_g_fb_5.set(t6, t8);  };
                        }
                    }
                    x_7537 = x_7537 + 1;
                }
                y_7538 = y_7538 + 1;
            }
        }
        b_3_10295 = (((self.f_wt_1140(&s_7536, Sym(133)) + (0.8 * self.f_wt_1140(&s_7536, Sym(136)))) + (0.4 * self.f_wt_1140(&s_7536, Sym(135)))) + (0.5 * self.f_wt_1140(&s_7536, Sym(147))));;
        if (b_3_10295 < 0.02) {
            return;
        }
        a_4_10300 = (if (s_7536.d[32].get() < 10.0) { (self.f_smooth01_150_1(s_7536.d[32].get(), 0, 3) * (1.0 - self.f_smooth01_150_1(s_7536.d[32].get(), 7, 10))) } else { 0.0 });;
        L_7544 = (b_3_10295 * (((self.g_HW_7160.r().get(0) * (0.16 + (0.24 * a_4_10300))) + (self.g_HW_7160.r().get(2) * (0.1 + (0.16 * a_4_10300)))) + (self.g_HW_7160.r().get(1) * 0.05)));;
        c_7543 = (if (self.g_HW_7160.r().get(2) > 0.5) { Arr::<f64>::of(vec![150.0, 190.0, 255.0]) } else { Arr::<f64>::of(vec![255.0, 246.0, 200.0]) });;
        d_7542 = 0;;
        'l3: while (d_7542 < 3) {
            X_7545 = ((((52 + (d_7542 * 11)) as f64) + (5.0 * m::sin(((k_7535.t_.get() * 0.13) + ((d_7542 * 2) as f64))))) + (if (s_7536.d[32].get() < 10.0) { (s_7536.d[32].get() * 1.2) } else { 0.0 }));
            w_7546 = vg(&([5.0, 3.0, 6.0]), d_7542);
            y_3_10293 = 16;;
            'l4: while (y_3_10293 < 58) {
                x_3_10297 = i64f(m::floor((X_7545 + (((y_3_10293 - 16) as f64) * 0.55))));;
                'l5: while ((x_3_10297 as f64) < (((X_7545 + (((y_3_10293 - 16) as f64) * 0.55)) + w_7546) + (((y_3_10293 - 16) as f64) * 0.08))) {
                    if ((x_3_10297 < 128) && (x_3_10297 > 0)) {
                        j_3_10302 = (((y_3_10293 * 128) + x_3_10297) * 3);;
                        self.f_bl3_618(j_3_10302, &c_7543, (L_7544 * (1.0 - (((y_3_10293 - 36).abs() as f64) / 36.0))));
                    }
                    x_3_10297 = x_3_10297 + 1;
                }
                y_3_10293 = y_3_10293 + 1;
            }
            d_7542 = d_7542 + 1;
        }
    }

    fn f_bow_1160(&self, s_7633: &R<S5>, dt_7634: f64, a_7635: f64) {
        let mut x_7636: i64 = 0;
        let mut y_7637: i64 = 0;
        let mut d_7638: f64 = f64::NAN;
        let mut i_7639: i64 = 0;
        let mut cl_7640: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        cl_7640 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![255.0, 110.0, 110.0]), Arr::<f64>::of(vec![255.0, 186.0, 90.0]), Arr::<f64>::of(vec![255.0, 240.0, 120.0]), Arr::<f64>::of(vec![124.0, 228.0, 140.0]), Arr::<f64>::of(vec![110.0, 194.0, 255.0]), Arr::<f64>::of(vec![168.0, 140.0, 244.0])]);
        if (a_7635 < 0.01) {
            return;
        }
        y_7637 = 22;;
        'l1: while (y_7637 < 56) {
            x_7636 = 45;;
            'l2: while (x_7636 < 128) {
                'c2: {
                    d_7638 = (33.0 - m::sqrt(((((x_7636 - 80) * (x_7636 - 80)) + ((y_7637 - 60) * (y_7637 - 60))) as f64)));;
                    if ((d_7638 < 0.0) || (d_7638 >= 5.5)) {
                        break 'c2;
                    }
                    i_7639 = i64f(m::floor(((d_7638 / 5.5) * 6.0)));;
                    self.f_bl3_618((((y_7637 * 128) + x_7636) * 3), &cl_7640.get(i_7639), (((a_7635 * 0.6) * (0.45 + (0.55 * self.f_smooth01_150_4(y_7637, 22, 40)))) * self.f_smooth01_150_4(x_7636, 46, 60)));
                }
                x_7636 = x_7636 + 1;
            }
            y_7637 = y_7637 + 1;
        }
    }

    fn f_px_20_3(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7792: i64 = 0;
        let mut y_2_7793: i64 = 0;
        let mut c_2_7794: Arr<f64> = <Arr<f64>>::u();
        x_2_7792 = x_367;;
        y_2_7793 = i64f(m::floor(y_368));;
        if (((((x_2_7792 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7792 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7793 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7793 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7794 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7793 * 128) + x_2_7792) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7794.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7794.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7794.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7794.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7794.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7794.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_near__1156(&self, k_7586: &R<S8>, s_7587: &R<S5>) {
        let mut i_7588: i64 = 0;
        let mut q_7589: i64 = 0;
        let mut x_7590: f64 = f64::NAN;
        let mut y_7591: f64 = f64::NAN;
        let mut n_7592: i64 = 0;
        let mut u_7593: f64 = f64::NAN;
        let mut l_7594: f64 = f64::NAN;
        let mut sn_7596: f64 = f64::NAN;
        let mut wd_7599: f64 = f64::NAN;
        let mut wood_7600: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut ms_7601: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut ic_7602: Arr<f64> = <Arr<f64>>::u();
        let mut wc_7603: Arr<f64> = <Arr<f64>>::u();
        let mut sno_7604: Arr<f64> = <Arr<f64>>::u();
        let mut n_2_10320: i64 = 0;
        let mut x_3_10322: i64 = 0;
        let mut x_4_10323: i64 = 0;
        let mut l_3_10325: f64 = f64::NAN;
        let mut y_3_10327: f64 = f64::NAN;
        let mut y_4_10328: f64 = f64::NAN;
        let mut q_2_10329: i64 = 0;
        let mut q_4_10331: i64 = 0;
        let mut q_5_10332: i64 = 0;
        let mut u_3_10334: f64 = f64::NAN;
        sn_7596 = m::max(m::max(self.g_P_7157.d[13].get(), (self.g_P_7157.d[15].get() * 0.45)), (self.g_P_7157.d[14].get() * 0.5));
        wd_7599 = (self.g_P_7157.d[3].get() * (0.3 + self.f_gust_1134_0(&s_7587, 115)));
        wood_7600 = Arr::<Arr<f64>>::of(vec![self.f_hue_1139_1(10, 1, [2.0, 1.0, 1.0]), self.f_hue_1139_1(10, 3, [3.0, 2.0, 2.0])]);
        ms_7601 = Arr::<Arr<f64>>::of(vec![self.f_hue_1139_1(6, 1, [2.0, 1.0, 1.0]), self.f_hue_1139_1(6, 2, [2.0, 2.0, 1.0]), self.f_hue_1139_1(6, 4, [3.0, 2.0, 2.0])]);
        ic_7602 = self.f_hue_1139_1(13, 4, [3.0, 2.0, 3.0]);
        wc_7603 = self.f_hue_1139_1(15, 5, [3.0, 2.0, 3.0]);
        sno_7604 = self.f_hue_1139_1(11, 5, [3.0, 2.0, 3.0]);
        n_7592 = 0;;
        'l1: while (n_7592 < 7) {
            x_7590 = (21.0 + ((n_7592 as f64) * 2.6));;
            l_7594 = (3.0 + (5.0 * self.f_hsh_615_1(((n_7592 as f64) * 3.7))));;
            y_7591 = (24.5 + (((0.09 * (x_7590 - 30.0)) * (x_7590 - 30.0)) * 0.6));;
            q_7589 = 0;;
            'l2: while ((q_7589 as f64) < l_7594) {
                self.f_px_20_1(((x_7590 + 0.5) + (i64f(m::round((((((m::sin((s_7587.d[5].get() + (n_7592 as f64))) * 0.5) + (wd_7599 * 2.5)) * (q_7589 as f64)) / l_7594) * 0.8))) as f64)), (y_7591 + (q_7589 as f64)), &(if ((q_7589 as f64) > (l_7594 - 2.0)) { ms_7601.get(2) } else { ms_7601.get(1) }), f64::NAN);
                q_7589 = q_7589 + 1;
            }
            if (self.g_P_7157.d[0].get() > 0.1) {
                q_2_10329 = 0;;
                'l3: while ((q_2_10329 as f64) < ((self.g_P_7157.d[0].get() * 6.0) * self.f_hsh_615_1(((n_7592 as f64) * 2.3)))) {
                    self.f_px_20_1((x_7590 + 1.5), (y_7591 + (q_2_10329 as f64)), &ic_7602, f64::NAN);
                    q_2_10329 = q_2_10329 + 1;
                }
            }
            n_7592 = n_7592 + 1;
        }
        i_7588 = 0;;
        'l4: while (i_7588 < 24) {
            x_3_10322 = (127 - i_7588);;
            y_3_10327 = ((13.4 - (2.6 * m::sin((((i_7588 as f64) / 24.0) * 2.4)))) + (if (i_7588 > 18) { (((i_7588 - 18) as f64) * 0.35) } else { 0.0 }));;
            self.f_px_20_3(x_3_10322, y_3_10327, &(if (i_7588 < 20) { wood_7600.get(1) } else { wood_7600.get(0) }), f64::NAN);
            if (i_7588 < 19) {
                self.f_px_20_3(x_3_10322, (y_3_10327 + 1.0), &wood_7600.get(0), f64::NAN);
            }
            if (i_7588 < 9) {
                self.f_px_20_3(x_3_10322, (y_3_10327 + 2.0), &wood_7600.get(0), f64::NAN);
            }
            if (sn_7596 > 0.25) {
                self.f_px_20_3(x_3_10322, (y_3_10327 - 1.0), &sno_7604, f64::NAN);
            } else {
                if (self.f_hsh_615_1(((i_7588 as f64) * 1.7)) > 0.4) {
                    self.f_px_20_3(x_3_10322, (y_3_10327 - 1.0), &ms_7601.get(2), f64::NAN);
                }
            }
            l_3_10325 = (if (self.f_hsh_615_1((((i32i(i_7588) >> (1 & 31)) as f64) * 5.3)) > 0.3) { (((4.0 + (11.0 * self.f_hsh_615_1((((i32i(i_7588) >> (1 & 31)) as f64) * 2.1)))) * (if ((i32i(i_7588) & i32i(1)) != 0) { 0.72 } else { 1.0 })) * (1.0 - (0.3 * ((if (i_7588 > 14) { 1 } else { 0 }) as f64)))) } else { 1.5 });;
            q_4_10331 = 1;;
            'l5: while ((q_4_10331 as f64) < l_3_10325) {
                u_7593 = ((q_4_10331 as f64) / l_3_10325);;
                self.f_px_20_3((x_3_10322 + i64f(m::round(((((m::sin(((s_7587.d[5].get() * 0.9) + ((i_7588 as f64) * 0.35))) * 0.9) + (wd_7599 * 7.0)) * u_7593) * u_7593)))), (((y_3_10327 + 1.0) + (q_4_10331 as f64)) - (((wd_7599 * 2.0) * u_7593) * u_7593)), &(if (u_7593 > 0.8) { ms_7601.get(2) } else { (if ((i32i(i_7588) & i32i(1)) != 0) { ms_7601.get(0) } else { ms_7601.get(1) }) }), f64::NAN);
                q_4_10331 = q_4_10331 + 1;
            }
            if ((self.g_P_7157.d[0].get() > 0.1) && ((i_7588 % 3) == 0)) {
                q_5_10332 = 0;;
                'l6: while ((q_5_10332 as f64) < (self.g_P_7157.d[0].get() * (3.0 + (6.0 * self.f_hsh_615_1(((i_7588 as f64) * 3.9)))))) {
                    self.f_px_20_3(x_3_10322, ((y_3_10327 + 2.0) + (q_5_10332 as f64)), &ic_7602, f64::NAN);
                    q_5_10332 = q_5_10332 + 1;
                }
            }
            i_7588 = i_7588 + 1;
        }
        if (self.g_P_7157.d[0].get() < 0.9) {
            n_2_10320 = 0;;
            'l7: while (n_2_10320 < 7) {
                'c7: {
                    u_3_10334 = (self.f_m1_619(((k_7586.t_.get() * (0.32 + (0.4 * self.g_P_7157.d[17].get()))) + self.f_hsh_615_1(((n_2_10320 as f64) * 7.7))), 1) * 1.9);;
                    if (u_3_10334 > 1.0) {
                        break 'c7;
                    }
                    x_4_10323 = (if (n_2_10320 < 3) { (23 + (n_2_10320 * 6)) } else { (107 + ((n_2_10320 - 3) * 5)) });;
                    y_4_10328 = (((if (n_2_10320 < 3) { 31 } else { 25 }) as f64) + ((u_3_10334 * u_3_10334) * ((if (n_2_10320 < 3) { 18 } else { 26 }) as f64)));;
                    self.f_px_20_1(((x_4_10323 as f64) + ((wd_7599 * 6.0) * u_3_10334)), y_4_10328, &wc_7603, f64::NAN);
                    if (u_3_10334 > 0.4) {
                        self.f_px_20_1(((x_4_10323 as f64) + ((wd_7599 * 6.0) * u_3_10334)), (y_4_10328 - 1.0), &wc_7603, 0.5);
                    }
                }
                n_2_10320 = n_2_10320 + 1;
            }
        }
    }

    fn f_fogs_1154(&self, k_7547: &R<S8>, s_7548: &R<S5>) {
        let mut x_7549: i64 = 0;
        let mut y_7550: i64 = 0;
        let mut i_7551: i64 = 0;
        let mut z_7552: f64 = f64::NAN;
        let mut a_7553: f64 = f64::NAN;
        let mut n_7554: f64 = f64::NAN;
        let mut f_7555: f64 = f64::NAN;
        let mut c_7556: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7557: Arr<f64> = <Arr<f64>>::u();
        let mut d1_7558: i64 = 0;
        let mut th_7559: f64 = f64::NAN;
        let mut e_7560: f64 = f64::NAN;
        let mut cc_7561: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_10305: f64 = f64::NAN;
        let mut a_2_10311: f64 = f64::NAN;
        f_7555 = self.g_P_7157.d[11].get();
        c_7556 = self.g_CUR_7159.get(5);
        c2_7557 = self.g_CUR_7159.get(2);
        d1_7558 = i64f(m::floor((s_7548.d[22].get() * 0.5)));
        th_7559 = (0.12 * m::sin((k_7547.t_.get() * 0.21)));
        y_7550 = 0;; i_7551 = 0;;
        'l1: while (y_7550 < 64) {
            e_7560 = self.f_clamp_2_0((((y_7550 - 22) as f64) / 26.0), 0, 1);;
            cc_7561 = Arr::<f64>::of(vec![(c2_7557.get(0) + ((c_7556.get(0) - c2_7557.get(0)) * e_7560)), (c2_7557.get(1) + ((c_7556.get(1) - c2_7557.get(1)) * e_7560)), (c2_7557.get(2) + ((c_7556.get(2) - c2_7557.get(2)) * e_7560))]);;
            x_7549 = 0;;
            'l2: while (x_7549 < 128) {
                z_7552 = (if ((y_7550 < 14) && !(self.g_G_7138.r().m_.r().geti(i_7551) != 0)) { 1.0 } else { (if ((x_7549 > 104) && (y_7550 < 24)) { 0.4 } else { self.g_G_7138.r().z_.r().get(i_7551) }) });;
                n_7554 = (self.g_G_7138.r().nb_.r().get((((i32i((y_7550 + 5)) & i32i(63)) * 256) + (i32i((x_7549 + d1_7558)) & i32i(255)))) - 0.47);;
                e_2_10305 = (((x_7549 - 76) as f64) / 26.0);;
                a_7553 = (((((z_7552 * 1.18) - 0.06) + (th_7559 * z_7552)) + ((n_7554 * 1.3) * (1.0 - m::abs((z_7552 - 0.5))))) - (0.28 * m::exp((((-e_2_10305) * e_2_10305) - ((((y_7550 - 48) * (y_7550 - 48)) as f64) / 160.0)))));;
                a_2_10311 = (((12.min(i64f(m::floor((a_7553 * 12.0)))) as f64) / 12.0) * f_7555);;
                if (a_2_10311 > 0.0) {
                    self.f_bl3_618((i_7551 * 3), &cc_7561, m::min(0.95, a_2_10311));
                }
                x_7549 = x_7549 + 1; i_7551 = i_7551 + 1;
            }
            y_7550 = y_7550 + 1;
        }
    }

    fn f_sprite_30(&self, rows_450: &Arr<Sym>, pal_451: &R<S28>, x_452: f64, y_453: f64, flip_454: i64, a_455: f64) {
        let mut j_456: i64 = 0;
        let mut row_457: Sym = Sym(0);
        let mut n_458: i64 = 0;
        let mut i_459: i64 = 0;
        let mut ch_460: Sym = Sym(0);
        let mut col_461: Arr<f64> = <Arr<f64>>::u();
        j_456 = 0;
        'l1: while (j_456 < rows_450.len()) {
            row_457 = rows_450.get(j_456);
            n_458 = self.st.len(row_457);
            i_459 = 0;
            'l2: while (i_459 < n_458) {
                'c2: {
                    ch_460 = self.st.char_at(row_457, ((if (flip_454 != 0) { ((n_458 - 1) - i_459) } else { i_459 }) as f64));
                    if ((ch_460 == Sym(48)) || (ch_460 == Sym(34))) {
                        break 'c2;
                    }
                    col_461 = pal_451.dg(ch_460);
                    if col_461.clone().some() {
                        self.f_px_20_1((x_452 + (i_459 as f64)), (y_453 + (j_456 as f64)), &col_461, a_455);
                    }
                }
                i_459 = i_459 + 1;
            }
            j_456 = j_456 + 1;
        }
    }

    fn f_bird_1167(&self, k_7689: &R<S8>, s_7690: &R<S5>) {
        let mut u_7691: f64 = f64::NAN;
        let mut f_7692: i64 = 0;
        let mut x_7693: f64 = f64::NAN;
        let mut y_7694: f64 = f64::NAN;
        u_7691 = (s_7690.d[31].get() / 2.7);
        f_7692 = (i32f(s_7690.d[27].get()) & i32i(1));
        if (u_7691 > 1.05) {
            return;
        }
        x_7693 = (if (f_7692 != 0) { (134.0 - (146.0 * u_7691)) } else { (-10.0 + (146.0 * u_7691)) });;
        y_7694 = ((49.0 - (9.0 * m::sin((u_7691 * 3.141592653589793)))) + m::sin((u_7691 * 9.0)));;
        self.f_sprite_30(&self.g_KF_7206.get((i32i(i64f(m::floor((k_7689.t_.get() * 6.0)))) & i32i(1))), &{ let t0: Arr<f64> = self.f_mix_4(&Arr::of(vec![40.0, 180.0, 232.0]), &self.g_CUR_7159.get(3), (0.35 * (1.0 - self.g_HW_7160.r().get(0)))); let t1: Arr<f64> = self.f_mix_4(&Arr::of(vec![28.0, 140.0, 204.0]), &self.g_CUR_7159.get(3), (0.35 * (1.0 - self.g_HW_7160.r().get(0)))); let t2: Arr<f64> = Arr::of(vec![255.0, 152.0, 80.0]); let t3: Arr<f64> = Arr::of(vec![255.0, 255.0, 255.0]); let t4: Arr<f64> = self.f_mix_4(&Arr::of(vec![60.0, 76.0, 132.0]), &self.g_CUR_7159.get(3), 0.3); R::new(S28 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4)], x: Default::default() }) }, x_7693, y_7694, f_7692, f64::NAN);
    }

    fn f_puff_659_1(&self, cx_4311: f64, cy_4312: f64, r_4313: f64, col_4314: &Arr<f64>, a_4315: f64) {
        let mut x_4316: i64 = 0;
        let mut y_4317: i64 = 0;
        let mut d_4318: f64 = f64::NAN;
        let mut x0_4319: i64 = 0;
        let mut x1_4320: f64 = f64::NAN;
        let mut y1_4321: f64 = f64::NAN;
        let mut q_4322: f64 = f64::NAN;
        let mut col_2_9216: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9216 = self.f_C_1(&col_4314);;
        x0_4319 = 0.max(i64f(m::floor((cx_4311 - r_4313))));
        x1_4320 = m::min(((128 - 1) as f64), (cx_4311 + r_4313));
        y1_4321 = m::min(((64 - 1) as f64), (cy_4312 + r_4313));
        q_4322 = ((1.0 / r_4313) / r_4313);
        y_4317 = 0.max(i64f(m::floor((cy_4312 - r_4313))));;
        'l1: while ((y_4317 as f64) <= y1_4321) {
            x_4316 = x0_4319;;
            'l2: while ((x_4316 as f64) <= x1_4320) {
                d_4318 = (((((x_4316 as f64) - cx_4311) * ((x_4316 as f64) - cx_4311)) + (((y_4317 as f64) - cy_4312) * ((y_4317 as f64) - cy_4312))) * q_4322);;
                if (d_4318 < 1.0) {
                    self.f_bl3_618((((y_4317 * 128) + x_4316) * 3), &col_2_9216, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
                }
                x_4316 = x_4316 + 1;
            }
            y_4317 = y_4317 + 1;
        }
    }

    fn f_fungi_1159(&self, k_7626: &R<S8>) {
        let mut n_7627: i64 = 0;
        let mut a_7628: f64 = f64::NAN;
        let mut b_7629: f64 = f64::NAN;
        let mut q_7630: [f64; 3] = <[f64; 3]>::u();
        let mut x_7631: i64 = 0;
        let mut c_7632: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        b_7629 = ((self.g_HW_7160.r().get(2) + (0.35 * self.g_HW_7160.r().get(1))) * (1.0 - (0.55 * self.g_P_7157.d[13].get())));
        c_7632 = Arr::<Arr<f64>>::of(vec![Arr::of(vec![124.0, 255.0, 208.0]), Arr::of(vec![164.0, 255.0, 156.0]), Arr::of(vec![124.0, 228.0, 255.0])]);
        if (b_7629 < 0.03) {
            return;
        }
        n_7627 = 0;;
        'l1: while (n_7627 < self.g_FG__7196.len()) {
            'c1: {
                q_7630 = self.g_FG__7196.get(n_7627);;
                if ((q_7630[1] > 54.0) && (self.g_P_7157.d[16].get() > 0.6)) {
                    break 'c1;
                }
                a_7628 = ((b_7629 * (0.72 + (0.28 * m::sin(((k_7626.t_.get() * 0.7) + ((n_7627 as f64) * 1.9)))))) * (if (n_7627 == 3) { (1.0 - self.f_smooth01_150_2(self.g_P_7157.d[2].get(), 0.88, 1.1)) } else { 1.0 }));;
                self.f_puff_659_1((q_7630[0] + 1.0), q_7630[1], (7.0 + q_7630[2]), &c_7632.get((n_7627 % 3)), (0.34 * a_7628));
                x_7631 = 0;;
                'l2: while ((x_7631 as f64) < q_7630[2]) {
                    self.f_px_20_1((q_7630[0] + (x_7631 as f64)), (q_7630[1] + ((i32i(x_7631) & i32i(1)) as f64)), &c_7632.get((n_7627 % 3)), a_7628);
                    if ((i32i(x_7631) & i32i(1)) != 0) {
                        self.f_px_20_1((q_7630[0] + (x_7631 as f64)), (q_7630[1] - 1.0), &c_7632.get((n_7627 % 3)), (a_7628 * 0.5));
                    }
                    x_7631 = x_7631 + 1;
                }
            }
            n_7627 = n_7627 + 1;
        }
    }

    fn f_frond_1155(&self, s_7562: &R<S5>, bx_7563: f64, by_7564: f64, an_7565: f64, len_7566: f64, cv_7567: f64, w_7568: f64, ph_7569: f64, tn_7570: f64, sn_7571: f64) {
        let mut an_7565 = an_7565;
        let mut n_7572: i64 = 0;
        let mut x_7573: f64 = f64::NAN;
        let mut y_7574: f64 = f64::NAN;
        let mut u_7575: f64 = f64::NAN;
        let mut l_7576: f64 = f64::NAN;
        let mut q_7577: f64 = f64::NAN;
        let mut sw_7578: f64 = f64::NAN;
        let mut ca_7579: f64 = f64::NAN;
        let mut sa_7580: f64 = f64::NAN;
        let mut c0_7581: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7582: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7583: Arr<f64> = <Arr<f64>>::u();
        let mut c_7584: Arr<f64> = <Arr<f64>>::u();
        let mut fl__7585: i64 = 0;
        let mut n_2_10313: i64 = 0;
        n_7572 = 0;
        x_7573 = bx_7563;
        y_7574 = by_7564;
        sw_7578 = ((0.05 * m::sin(((s_7562.d[5].get() * 1.3) + ph_7569))) + ((self.g_P_7157.d[3].get() * (0.1 + (0.36 * self.f_gust_1134_1(&s_7562, bx_7563)))) * 0.9));
        c0_7581 = self.g_FNC_7190.r().getf(tn_7570);
        c1_7582 = self.g_FNC_7190.r().getf((tn_7570 + 1.0));
        c2_7583 = self.g_FNC_7190.r().getf((tn_7570 + 2.0));
        fl__7585 = (if ((m::cos(an_7565) + (cv_7567 * 6.0)) > 0.0) { 1 } else { (-1) });
        an_7565 = (an_7565 + (sw_7578 * 0.35));;
        n_2_10313 = 0;;
        'l1: while ((n_2_10313 as f64) < len_7566) {
            u_7575 = ((n_2_10313 as f64) / len_7566);;
            an_7565 = (an_7565 + (((cv_7567 + (sw_7578 * 0.05)) + ((sn_7571 * 0.02) * ((if (cv_7567 > 0.0) { 1 } else { (-1) }) as f64))) * (0.4 + u_7575)));;
            ca_7579 = m::cos(an_7565);;
            sa_7580 = m::sin(an_7565);;
            x_7573 = (x_7573 + ca_7579);;
            y_7574 = (y_7574 + sa_7580);;
            if (u_7575 > 0.08) {
                l_7576 = ((w_7568 * m::pow(m::sin((m::min(1.0, ((u_7575 * 0.96) + 0.08)) * 3.141592653589793)), 0.75)) * vg(&([1.0, 0.72, 0.4]), (n_2_10313 % 3)));;
                q_7577 = 1.0;;
                'l2: while (q_7577 <= (l_7576 + 0.3)) {
                    c_7584 = (if ((q_7577 > (l_7576 - 0.8)) && ((n_2_10313 % 3) == 0)) { c2_7583.clone() } else { c1_7582.clone() });;
                    if ((sn_7571 > 0.4) && (q_7577 > (l_7576 * 0.3))) {
                        c_7584 = self.g_SNC_7191.get();;
                    }
                    self.f_px_20_1(((x_7573 + ((ca_7579 * q_7577) * 0.5)) - (((fl__7585 as f64) * sa_7580) * q_7577)), ((y_7574 + ((sa_7580 * q_7577) * 0.5)) + (((fl__7585 as f64) * ca_7579) * q_7577)), &c0_7581, f64::NAN);
                    self.f_px_20_1(((x_7573 + ((ca_7579 * q_7577) * 0.5)) + (((fl__7585 as f64) * sa_7580) * q_7577)), ((y_7574 + ((sa_7580 * q_7577) * 0.5)) - (((fl__7585 as f64) * ca_7579) * q_7577)), &c_7584, f64::NAN);
                    q_7577 = (q_7577 + 0.5);;
                }
            }
            self.f_px_20_1(x_7573, y_7574, &c1_7582, f64::NAN);
            n_2_10313 = n_2_10313 + 1;
        }
    }

    fn f_ferns_1157(&self, s_7605: &R<S5>) {
        let mut n_7606: i64 = 0;
        let mut q_7607: [f64; 8] = <[f64; 8]>::u();
        let mut sn_7608: f64 = f64::NAN;
        sn_7608 = m::max(m::max(self.g_P_7157.d[13].get(), (self.g_P_7157.d[15].get() * 0.45)), (self.g_P_7157.d[14].get() * 0.5));
        self.g_SNC_7191.set((if ((self.g_P_7157.d[13].get() > 0.5) || (self.g_P_7157.d[15].get() > 0.3)) { self.f_hue_1139_1(11, 5, [3.0, 2.0, 3.0]) } else { self.f_hue_1139_1(12, 4, [3.0, 2.0, 2.0]) }));;
        self.g_FNC_7190.set(Arr::<Arr<f64>>::of(vec![self.f_hue_1139_1(9, 0, [2.0, 0.0, 0.0]), self.f_hue_1139_1(9, 1, [3.0, 1.0, 1.0]), self.f_hue_1139_1(9, 2, [3.0, 1.0, 1.0]), self.f_hue_1139_1(9, 3, [3.0, 2.0, 2.0]), self.f_hue_1139_1(9, 5, [3.0, 2.0, 2.0])]));;
        n_7606 = 0;;
        'l1: while (n_7606 < self.g_FR_7192.len()) {
            q_7607 = self.g_FR_7192.get(n_7606);;
            self.f_frond_1155(&s_7605, q_7607[0], q_7607[1], q_7607[2], q_7607[3], q_7607[4], q_7607[5], q_7607[6], q_7607[7], sn_7608);
            n_7606 = n_7606 + 1;
        }
    }

    fn f_kind_1170(&self, r_7725: f64, rn_7726: f64, hl_7727: f64, st_7728: f64, fk_7729: f64) -> i64 {
        return (if (r_7725 < (rn_7726 * 0.95)) { 0 } else { (if (r_7725 < (hl_7727 * 0.27)) { 1 } else { (if (r_7725 < (st_7728 * 0.45)) { 2 } else { (if (r_7725 < (fk_7729 * 0.52)) { 3 } else { (-1) }) }) }) });
    }

    fn f_sky__1169(&self, k_7704: &R<S8>, s_7705: &R<S5>) {
        let mut R_7706: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut i_7707: i64 = 0;
        let mut q_7708: R<S13> = <R<S13>>::u();
        let mut a_7709: f64 = f64::NAN;
        let mut dt_7710: f64 = f64::NAN;
        let mut x_7711: f64 = f64::NAN;
        let mut y_7712: f64 = f64::NAN;
        let mut n_7713: f64 = f64::NAN;
        let mut sl_7714: f64 = f64::NAN;
        let mut big_7715: f64 = f64::NAN;
        let mut rn_7716: f64 = f64::NAN;
        let mut hl_7717: f64 = f64::NAN;
        let mut st_7718: f64 = f64::NAN;
        let mut fk_7719: f64 = f64::NAN;
        let mut c_7720: Arr<f64> = <Arr<f64>>::u();
        let mut l_7721: f64 = f64::NAN;
        let mut cr_7722: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7723: Arr<f64> = <Arr<f64>>::u();
        let mut rp_7724: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10382: i64 = 0;
        let mut i_4_10384: i64 = 0;
        let mut i_5_10385: i64 = 0;
        let mut i_6_10386: i64 = 0;
        let mut a_3_10389: i64 = 0;
        let mut a_4_10390: f64 = f64::NAN;
        let mut a_5_10391: f64 = f64::NAN;
        let mut x_3_10393: f64 = f64::NAN;
        let mut x_4_10394: f64 = f64::NAN;
        let mut x_5_10395: f64 = f64::NAN;
        let mut n_3_10397: f64 = f64::NAN;
        let mut n_4_10398: f64 = f64::NAN;
        let mut y_3_10400: i64 = 0;
        let mut y_4_10401: f64 = f64::NAN;
        let mut y_5_10402: f64 = f64::NAN;
        let mut l_3_10404: f64 = f64::NAN;
        if false {
            return;
        }
        R_7706 = s_7705.rn_.get();
        dt_7710 = k_7704.dt_.get();
        sl_7714 = ((self.g_P_7157.d[3].get() * 0.55) + 0.04);
        big_7715 = self.f_clamp_2_0(((self.g_P_7157.d[17].get() - 0.5) * 2.0), 0, 1);
        rn_7716 = self.f_clamp_2_0(((self.g_P_7157.d[17].get() - 0.1) * 1.2), 0, 1);
        hl_7717 = self.f_clamp_2_0(((self.g_P_7157.d[20].get() - 0.25) * 1.35), 0, 1);
        st_7718 = self.f_clamp_2_0(((self.g_P_7157.d[21].get() - 0.25) * 1.35), 0, 1);
        fk_7719 = self.f_clamp_2_0(((self.g_P_7157.d[22].get() - 0.25) * 1.35), 0, 1);
        if !R_7706.clone().some() {
            R_7706 = {  let t0 = Arr::<R<S13>>::of(vec![]); s_7705.rn_.set(t0.clone()); t0 };;
            i_7707 = 0;;
            'l1: while (i_7707 < 170) {
                let _ = R_7706.clone().push({ let t1: f64 = ((self.f_hsh_615_1(((i_7707 as f64) * 3.3)) * 170.0) - 40.0); let t2: f64 = ((self.f_hsh_615_1(((i_7707 as f64) * 5.1)) * 70.0) + 1e-9); let t3: f64 = self.f_hsh_615_1(((i_7707 as f64) * 1.9)); let t4: f64 = -1.0; let t5: f64 = 1e-9; let t6: f64 = (52.5 + (self.f_hsh_615_1(((i_7707 as f64) * 9.7)) * 11.0)); R::new(S13 { x_: Cell::new(t1), y_: Cell::new(t2), r_: Cell::new(t3), k_: Cell::new(t4), b_: Cell::new(t5), g_: Cell::new(t6) }) });
                i_7707 = i_7707 + 1;
            }
            i_2_10382 = 0;;
            'l2: while (i_2_10382 < 170) {
                { let t7 = R_7706.get(i_2_10382); let t8 = (self.f_kind_1170(R_7706.at(i_2_10382).r_.get(), rn_7716, hl_7717, st_7718, fk_7719) as f64); t7.k_.set(t8); };
                i_2_10382 = i_2_10382 + 1;
            }
        }
        cr_7722 = self.f_mix_4(&self.f_hue_1139_1(15, 5, [3.0, 2.0, 3.0]), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.3);
        cs_7723 = self.f_hue_1139_1(11, 5, [3.0, 2.0, 3.0]);
        rp_7724 = self.f_hue_1139_0(16, 5, 3);
        i_4_10384 = 0;;
        'l3: while (i_4_10384 < 170) {
            'c3: {
                q_7708 = R_7706.get(i_4_10384);;
                if (q_7708.b_.get() > 0.001) {
                    {  let t9 = q_7708.b_.get(); let t10 = (t9 + dt_7710); q_7708.b_.set(t10);  };
                    a_7709 = (q_7708.b_.get() / 0.55);;
                    if (a_7709 > 1.0) {
                        q_7708.b_.set(1e-9);;
                        q_7708.y_.set(-3.0);;
                        {  let t11 = ((self.f_hsh_615_1((((i_4_10384 as f64) * 3.3) + k_7704.t_.get())) * 150.0) - 14.0); q_7708.x_.set(t11); };
                        {  let t12 = (self.f_kind_1170(q_7708.r_.get(), rn_7716, hl_7717, st_7718, fk_7719) as f64); q_7708.k_.set(t12); };
                    } else {
                        x_7711 = (q_7708.x_.get() + (((self.f_hsh_615_0(i_4_10384) - 0.5) * 9.0) * a_7709));;
                        self.f_px_20_1(x_7711, (q_7708.g_.get() - (5.0 * m::sin((a_7709 * 3.141592653589793)))), &cs_7723, f64::NAN);
                        self.f_px_20_1((x_7711 + 1.0), (q_7708.g_.get() - (5.0 * m::sin((a_7709 * 3.141592653589793)))), &cs_7723, f64::NAN);
                    }
                    break 'c3;
                }
                n_7713 = q_7708.k_.get();;
                if (n_7713 < 0.0) {
                    {  let t13 = q_7708.y_.get(); let t14 = (t13 + (dt_7710 * 60.0)); q_7708.y_.set(t14);  };
                    if (q_7708.y_.get() > 64.0) {
                        {  let t15 = (-3.0 - (20.0 * self.f_hsh_615_1(((i_4_10384 as f64) * 2.2)))); q_7708.y_.set(t15); };
                        {  let t16 = (self.f_kind_1170(q_7708.r_.get(), rn_7716, hl_7717, st_7718, fk_7719) as f64); q_7708.k_.set(t16); };
                        {  let t17 = (((self.f_hsh_615_1((((i_4_10384 as f64) * 3.3) + k_7704.t_.get())) * (150.0 + (40.0 * sl_7714))) - 14.0) - (40.0 * sl_7714)); q_7708.x_.set(t17); };
                    }
                    break 'c3;
                }
                {  let t18 = q_7708.y_.get(); let t19 = (t18 + (dt_7710 * (if (n_7713 == 0.0) { ((64.0 + (26.0 * q_7708.r_.get())) + (14.0 * big_7715)) } else { (if (n_7713 == 1.0) { 62.0 } else { (if (n_7713 == 2.0) { (34.0 + (12.0 * self.f_hsh_615_1(((i_4_10384 as f64) * 1.3)))) } else { (7.0 + (5.0 * self.f_hsh_615_1(((i_4_10384 as f64) * 1.3)))) }) }) }))); q_7708.y_.set(t19);  };
                {  let t20 = q_7708.x_.get(); let t21 = (t20 + ((dt_7710 * (if (n_7713 == 0.0) { 70.0 } else { (if (n_7713 == 1.0) { 12.0 } else { (if (n_7713 == 2.0) { 16.0 } else { (7.0 + (20.0 * self.g_P_7157.d[3].get())) }) }) })) * (sl_7714 + (if (n_7713 == 3.0) { 0.1 } else { 0.0 })))); q_7708.x_.set(t21);  };
                x_3_10393 = q_7708.x_.get();;
                y_7712 = q_7708.y_.get();;
                if ((y_7712 > q_7708.g_.get()) || (y_7712 > 64.0)) {
                    if ((n_7713 == 1.0) && (y_7712 <= 66.0)) {
                        q_7708.b_.set(0.01);;
                        break 'c3;
                    }
                    if ((((n_7713 == 0.0) && ((i_4_10384 % 2) != 0)) && (x_3_10393 > 0.0)) && (x_3_10393 < 100.0)) {
                        self.f_px_20_1((x_3_10393 - 1.0), q_7708.g_.get(), &rp_7724, 0.8);
                        self.f_px_20_1((x_3_10393 + 1.0), q_7708.g_.get(), &rp_7724, 0.8);
                        if (big_7715 > 0.5) {
                            self.f_px_20_1(x_3_10393, (q_7708.g_.get() - 1.0), &rp_7724, 0.8);
                        }
                    }
                    q_7708.y_.set(-3.0);;
                    {  let t22 = (((self.f_hsh_615_1((((i_4_10384 as f64) * 3.3) + k_7704.t_.get())) * (150.0 + (60.0 * sl_7714))) - 14.0) - (60.0 * sl_7714)); q_7708.x_.set(t22); };
                    {  let t23 = (self.f_kind_1170(q_7708.r_.get(), rn_7716, hl_7717, st_7718, fk_7719) as f64); q_7708.k_.set(t23); };
                    break 'c3;
                }
                if (n_7713 == 0.0) {
                    l_7721 = (3.0 + (3.0 * big_7715));;
                    a_3_10389 = 0;;
                    'l4: while ((a_3_10389 as f64) < l_7721) {
                        self.f_px_20_1((x_3_10393 - (((a_3_10389 as f64) * sl_7714) * 0.9)), (y_7712 - (a_3_10389 as f64)), &cr_7722, ((0.66 + (0.2 * big_7715)) * (1.0 - (((a_3_10389 as f64) / l_7721) * 0.6))));
                        a_3_10389 = a_3_10389 + 1;
                    }
                } else {
                    if (n_7713 == 1.0) {
                        self.f_px_20_1(x_3_10393, y_7712, &cs_7723, f64::NAN);
                        self.f_px_20_1((x_3_10393 + 1.0), y_7712, &cs_7723, f64::NAN);
                        self.f_px_20_1(x_3_10393, (y_7712 + 1.0), &cs_7723, f64::NAN);
                        self.f_px_20_1((x_3_10393 + 1.0), (y_7712 + 1.0), &cs_7723, 0.8);
                    } else {
                        if (n_7713 == 2.0) {
                            self.f_px_20_1(x_3_10393, y_7712, &cs_7723, f64::NAN);
                            self.f_px_20_1((x_3_10393 - 0.3), (y_7712 - 1.0), &(if ((i_4_10384 % 3) != 0) { cr_7722.clone() } else { cs_7723.clone() }), 0.75);
                            if ((i_4_10384 % 3) == 0) {
                                self.f_px_20_1((x_3_10393 + 1.0), y_7712, &cs_7723, 0.8);
                            }
                        } else {
                            x_3_10393 = (x_3_10393 + (m::sin(((k_7704.t_.get() * 0.9) + (i_4_10384 as f64))) * 2.0));;
                            self.f_px_20_1(x_3_10393, y_7712, &cs_7723, f64::NAN);
                            if ((i_4_10384 % 3) == 0) {
                                self.f_px_20_1((x_3_10393 + 1.0), y_7712, &cs_7723, 0.9);
                                self.f_px_20_1(x_3_10393, (y_7712 + 1.0), &cs_7723, 0.9);
                            }
                        }
                    }
                }
            }
            i_4_10384 = i_4_10384 + 1;
        }
        a_4_10390 = m::max(m::max(rn_7716, hl_7717), (st_7718 * 0.6));;
        if (a_4_10390 > 0.03) {
            i_5_10385 = 0;;
            'l5: while (i_5_10385 < 26) {
                'c5: {
                    if (self.f_hsh_615_1(((i_5_10385 as f64) * 6.1)) > a_4_10390) {
                        break 'c5;
                    }
                    n_3_10397 = ((k_7704.t_.get() * (1.1 + (0.4 * self.f_hsh_615_1(((i_5_10385 as f64) * 2.7))))) + self.f_hsh_615_1(((i_5_10385 as f64) * 9.1)));;
                    y_3_10400 = i64f(m::floor(n_3_10397));;
                    n_3_10397 = (n_3_10397 - (y_3_10400 as f64));;
                    x_4_10394 = (self.f_hsh_615_1((((y_3_10400 as f64) * 1.7) + ((i_5_10385 as f64) * 11.3))) * 104.0);;
                    y_4_10401 = (55.0 + (self.f_hsh_615_1((((y_3_10400 as f64) * 3.1) + ((i_5_10385 as f64) * 7.9))) * 8.0));;
                    l_3_10404 = (1.0 + (n_3_10397 * 3.0));;
                    if ((hl_7717 > 0.5) && (n_3_10397 < 0.35)) {
                        self.f_px_20_1(x_4_10394, (y_4_10401 - 1.0), &cs_7723, f64::NAN);
                        self.f_px_20_1(x_4_10394, (y_4_10401 - 2.0), &cs_7723, 0.7);
                    }
                    self.f_px_20_1((x_4_10394 - l_3_10404), y_4_10401, &rp_7724, ((1.0 - n_3_10397) * 0.8));
                    self.f_px_20_1((x_4_10394 + l_3_10404), y_4_10401, &rp_7724, ((1.0 - n_3_10397) * 0.8));
                    if (n_3_10397 > 0.3) {
                        self.f_px_20_1(((x_4_10394 - l_3_10404) + 1.0), (y_4_10401 - 1.0), &rp_7724, ((1.0 - n_3_10397) * 0.5));
                        self.f_px_20_1(((x_4_10394 + l_3_10404) - 1.0), (y_4_10401 - 1.0), &rp_7724, ((1.0 - n_3_10397) * 0.5));
                    }
                }
                i_5_10385 = i_5_10385 + 1;
            }
        }
        a_5_10391 = m::max(self.f_wt_1140(&s_7705, Sym(135)), (0.6 * self.f_wt_1140(&s_7705, Sym(130))));;
        if (a_5_10391 > 0.05) {
            i_6_10386 = 0;;
            'l6: while (i_6_10386 < 9) {
                'c6: {
                    if (((i_6_10386 as f64) / 9.0) > a_5_10391) {
                        break 'c6;
                    }
                    n_4_10398 = self.f_m1_619(((k_7704.t_.get() * (0.17 + (0.05 * self.f_hsh_615_1(((i_6_10386 as f64) * 3.1))))) + self.f_hsh_615_1(((i_6_10386 as f64) * 5.7))), 1);;
                    x_5_10395 = (-6.0 + (n_4_10398 * 142.0));;
                    y_5_10402 = ((20.0 + (34.0 * self.f_hsh_615_1(((i_6_10386 as f64) * 8.3)))) + (5.0 * m::sin(((n_4_10398 * 11.0) + (i_6_10386 as f64)))));;
                    c_7720 = self.f_hue_1139_0((if ((i_6_10386 % 3) != 0) { 6 } else { 9 }), (if ((i_6_10386 % 2) != 0) { 5 } else { 4 }), 3);;
                    self.f_px_20_1(x_5_10395, y_5_10402, &c_7720, f64::NAN);
                    self.f_px_20_1((x_5_10395 + 1.0), (y_5_10402 + ((if ((i32i(i64f(m::floor(((k_7704.t_.get() * 3.0) + (i_6_10386 as f64))))) & i32i(1)) != 0) { 1 } else { 0 }) as f64)), &c_7720, f64::NAN);
                    if ((i_6_10386 % 2) != 0) {
                        self.f_px_20_1((x_5_10395 + 2.0), (y_5_10402 + ((if ((i32i(i64f(m::floor(((k_7704.t_.get() * 3.0) + (i_6_10386 as f64))))) & i32i(1)) != 0) { 1 } else { 0 }) as f64)), &c_7720, f64::NAN);
                    }
                }
                i_6_10386 = i_6_10386 + 1;
            }
        }
    }

    fn f_anon_1171(&self, c_7730: &R<S6>, o_7731: &R<S0>) {
        let mut k_7732: R<S8> = <R<S8>>::u();
        let mut s_7733: R<S5> = <R<S5>>::u();
        let mut F_7734: R<S9> = <R<S9>>::u();
        k_7732 = self.f_wk_88(&c_7730, &o_7731);
        s_7733 = { let t0 = c_7730.st_.r().wfg_.get(); if t0.some() { t0 } else { { let t1 = c_7730.st_.get(); let t2 = R::new(S5 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), p_: JC::new(<Arr<f64>>::u()), rp_: JC::new(<Arr<f64>>::u()), sm_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Ta<f64>>::u()), hw_: JC::new(<Arr<f64>>::u()), g_: JC::new(<Ta<f64>>::u()), sc_: Cell::new(Sym(0)), ev_: JC::new(<R<S11>>::u()), sfr_: JC::new(<R<S12>>::u()), rn_: JC::new(<Arr<R<S13>>>::u()) }); t1.wfg_.set(t2.clone()); t2 } } };
        if !self.g_G_7138.get().some() {
            self.f_build_1125();
        }
        k_7732.s_.set(s_7733.clone());;
        let _ = self.f_state_1135(&k_7732, &s_7733, &o_7731);
        self.f_events_1161(&s_7733, k_7732.dt_.get());
        self.f_storm__1142(&k_7732, &s_7733);
        F_7734 = self.f_flash_1141(&k_7732, &s_7733);;
        {  let t3 = F_7734.a_.get(); let t4 = (t3 * m::max(self.f_wt_1140(&s_7733, Sym(145)), (self.f_wt_1140(&s_7733, Sym(130)) * 0.75))); F_7734.a_.set(t4);  };
        if (F_7734.a_.get() < 0.02) {
            F_7734.a_.set(0.0);;
        }
        if (tr(s_7733.sfr_.r().on_.get()) && (self.f_wt_1140(&s_7733, Sym(130)) < 0.5)) {
            F_7734 = R::new(S9 { a_: Cell::new(s_7733.sfr_.r().flash_.get()), n_: Cell::new(F_7734.n_.get()) });;
        }
        self.f_pals_1136(F_7734.a_.get());
        self.f_heaven_1143(&k_7732, &s_7733, &F_7734);
        self.f_river_1147(&s_7733);
        self.f_land_1146(&s_7733);
        self.f_ribbons_1150(&s_7733);
        self.f_falls_1148(&s_7733);
        self.f_rocks_1166(&k_7732, &s_7733);
        self.f_log_1164(&k_7732, &s_7733);
        self.f_breaks_1168(&k_7732, &s_7733);
        self.f_foam_1151(&k_7732, &s_7733);
        self.f_bridge_1158(&k_7732, &s_7733);
        self.f_mist_1152(&k_7732, &s_7733, &F_7734);
        self.f_light_1153(&k_7732, &s_7733);
        if (s_7733.d[24].get() >= 0.0) {
            {  let t5 = s_7733.d[24].get(); let t6 = (t5 + k_7732.dt_.get()); s_7733.d[24].set(t6);  };
            if (s_7733.d[24].get() > 85.0) {
                s_7733.d[24].set(-1.0);;
            }
        }
        {  let t7 = self.f_clamp_2_0((s_7733.d[25].get() + (if ((s_7733.d[24].get() > 6.0) && (s_7733.d[17].get() == 0.0)) { (k_7732.dt_.get() / 7.0) } else { ((-k_7732.dt_.get()) / 12.0) })), 0, 1); s_7733.d[25].set(t7); };
        self.f_bow_1160(&s_7733, k_7732.dt_.get(), (self.f_smooth01_150_1(s_7733.d[25].get(), 0, 1) * self.g_HW_7160.r().get(0)));
        self.f_near__1156(&k_7732, &s_7733);
        if (self.g_P_7157.d[11].get() > 0.02) {
            self.f_fogs_1154(&k_7732, &s_7733);
        }
        self.f_bird_1167(&k_7732, &s_7733);
        self.f_fungi_1159(&k_7732);
        self.f_ferns_1157(&s_7733);
        self.f_sky__1169(&k_7732, &s_7733);
    }

    fn f___frame_1173(&self, op_7737: f64, t_7738: f64, dt_7739: f64, tod_7740: Sym, wx_7741: Sym, wind_7742: f64, page_7743: Sym, haze_7744: f64, lights_7745: bool, k_7746: f64, tt_7747: f64, p_7748: f64) {
        let mut o_7749: R<S0> = <R<S0>>::u();
        if (op_7737 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), wfg_: JC::new(<R<S5>>::u()) }));;
            return;
        }
        o_7749 = R::new(S0 { tod_: Cell::new(tod_7740), wx_: Cell::new(wx_7741), wind_: Cell::new(wind_7742), haze_: Cell::new(haze_7744), lights_: Cell::new(lights_7745), future_: Cell::new(wx_7741), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7743) });
        self.g___c_308.t_.set(t_7738);;
        self.g___c_308.dt_.set(dt_7739);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1171(&self.g___c_308, &o_7749);
        self.f_noClip_19();
    }
}
