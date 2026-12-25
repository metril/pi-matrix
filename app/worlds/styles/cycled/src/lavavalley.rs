// Converted from the JS world "lavavalley" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("lavavalley.bin");
static BLOBS: [&[u8]; 2] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin")];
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
    ev_: JC<R<S2>>,
    wk_: JC<R<S3>>,
    lvv_: JC<R<S3>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { ev_: Ld::ld(r), wk_: Ld::ld(r), lvv_: Ld::ld(r) } } }
pub struct S2 {
    act_: Cell<f64>,
}
impl Ld for S2 { fn ld(r: &mut Rd) -> Self { let _ = &r; S2 { act_: Ld::ld(r) } } }
pub struct S3 {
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
    wt_: JC<R<S9>>,
    first_: Cell<bool>,
    hw_: JC<Arr<f64>>,
    g_: JC<NMap<f64>>,
    sc_: Cell<Sym>,
    hr_: Cell<f64>,
    ka_: Cell<f64>,
    kh_: Cell<f64>,
    gt_: Cell<f64>,
    lf_: Cell<f64>,
    ft_: Cell<f64>,
    wp_: Cell<f64>,
    dd_: Cell<f64>,
    sd_: Cell<f64>,
    pp_: Cell<f64>,
    et_: Cell<f64>,
    bow_: Cell<f64>,
    sf_: Cell<f64>,
    bi_: Cell<f64>,
    pt_: JC<Arr<Arr<f64>>>,
    hs_: JC<Arr<Arr<f64>>>,
    em_: JC<Arr<R<S10>>>,
    rn_: JC<Arr<R<S11>>>,
    rg_: JC<Arr<Arr<f64>>>,
    fk_: JC<Arr<R<S12>>>,
    hb_: JC<Arr<R<S13>>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), p_: Ld::ld(r), acc_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), smt_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sa_: Ld::ld(r), rot_: Ld::ld(r), cr_: Ld::ld(r), hot_: Ld::ld(r), tw_: Ld::ld(r), wt_: Ld::ld(r), first_: Ld::ld(r), hw_: Ld::ld(r), g_: Ld::ld(r), sc_: Ld::ld(r), hr_: Ld::ld(r), ka_: Ld::ld(r), kh_: Ld::ld(r), gt_: Ld::ld(r), lf_: Ld::ld(r), ft_: Ld::ld(r), wp_: Ld::ld(r), dd_: Ld::ld(r), sd_: Ld::ld(r), pp_: Ld::ld(r), et_: Ld::ld(r), bow_: Ld::ld(r), sf_: Ld::ld(r), bi_: Ld::ld(r), pt_: Ld::ld(r), hs_: Ld::ld(r), em_: Ld::ld(r), rn_: Ld::ld(r), rg_: Ld::ld(r), fk_: Ld::ld(r), hb_: Ld::ld(r) } } }
pub struct S4 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S1>>,
    s_: JC<R<S32>>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S5 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S6 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S3>>,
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
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S7 {
    a_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { a_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S8 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S9 {
    ord: Ord_,
    /// lightning partly windy rain sleet snow downpour storm
    d: [Cell<f64>; 8],
    x: Extra<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S9: [Sym; 8] = [Sym(137), Sym(136), Sym(135), Sym(132), Sym(138), Sym(131), Sym(139), Sym(130)];
#[inline] fn K_S9_(k: Sym) -> Option<usize> { match k.0 { 137 => Some(0), 136 => Some(1), 135 => Some(2), 132 => Some(3), 138 => Some(4), 131 => Some(5), 139 => Some(6), 130 => Some(7), _ => None } }
impl S9 {
    fn dg(&self, k: Sym) -> f64 { match K_S9_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S9_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S10 {
    u_: Cell<f64>,
    on_: Cell<bool>,
    x_: Cell<f64>,
    r_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { u_: Ld::ld(r), on_: Ld::ld(r), x_: Ld::ld(r), r_: Ld::ld(r) } } }
pub struct S11 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    on_: Cell<bool>,
    r_: Cell<f64>,
    d_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), on_: Ld::ld(r), r_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S12 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<bool>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S13 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<f64>,
    on_: Cell<bool>,
    k_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), k_: Ld::ld(r) } } }
pub struct S14 {
    /// day dusk night
    d: [JC<R<S8>>; 3],
    x: Extra<R<S8>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 3] = [Sym(190), Sym(191), Sym(192)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 190 => Some(0), 191 => Some(1), 192 => Some(2), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> R<S8> { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S8>) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S16 {
    s_: Cell<f64>,
    v_: Cell<f64>,
    d_: Cell<f64>,
    w_: Cell<f64>,
    S_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { s_: Ld::ld(r), v_: Ld::ld(r), d_: Ld::ld(r), w_: Ld::ld(r), S_: Ld::ld(r) } } }
pub struct S17 {
    i_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    w_: Cell<f64>,
    v_: Cell<f64>,
    e_: Cell<f64>,
    k_: Cell<f64>,
    u_: Cell<f64>,
    n_: Cell<f64>,
    p_: Cell<f64>,
    z_: Cell<f64>,
    b_: Cell<f64>,
    r3_: Cell<f64>,
    r2_: Cell<f64>,
    r1_: Cell<f64>,
    hs_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { i_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), w_: Ld::ld(r), v_: Ld::ld(r), e_: Ld::ld(r), k_: Ld::ld(r), u_: Ld::ld(r), n_: Ld::ld(r), p_: Ld::ld(r), z_: Ld::ld(r), b_: Ld::ld(r), r3_: Ld::ld(r), r2_: Ld::ld(r), r1_: Ld::ld(r), hs_: Ld::ld(r) } } }
pub struct S18 {
    m_: JC<Ta<u8>>,
    sh_: JC<Ta<u8>>,
    z_: JC<Ta<f32>>,
    sn_: JC<Ta<f32>>,
    ha_: JC<Ta<f32>>,
    sl_: JC<Ta<f32>>,
    fl_: JC<Ta<f32>>,
    ic_: JC<Ta<f32>>,
    ph_: JC<Ta<u8>>,
    gl_: JC<Ta<f32>>,
    lv_: JC<Ta<u8>>,
    ck_: JC<Ta<f32>>,
    rf_: JC<Ta<f32>>,
    vl_: JC<Ta<f32>>,
    L_: JC<Arr<Ta<f32>>>,
    ft_: JC<Ta<f32>>,
    st_: JC<Ta<f32>>,
    nb_: JC<Ta<f32>>,
    la_: JC<Arr<R<S17>>>,
    pe_: JC<Ta<f32>>,
    ph__: JC<Ta<f32>>,
    pc_: JC<Ta<f32>>,
    tr_: JC<Arr<R<S19>>>,
    bo_: JC<Arr<R<S20>>>,
    D_: JC<Ta<f32>>,
    fe_: JC<Arr<[f64; 3]>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { m_: Ld::ld(r), sh_: Ld::ld(r), z_: Ld::ld(r), sn_: Ld::ld(r), ha_: Ld::ld(r), sl_: Ld::ld(r), fl_: Ld::ld(r), ic_: Ld::ld(r), ph_: Ld::ld(r), gl_: Ld::ld(r), lv_: Ld::ld(r), ck_: Ld::ld(r), rf_: Ld::ld(r), vl_: Ld::ld(r), L_: Ld::ld(r), ft_: Ld::ld(r), st_: Ld::ld(r), nb_: Ld::ld(r), la_: Ld::ld(r), pe_: Ld::ld(r), ph__: Ld::ld(r), pc_: Ld::ld(r), tr_: Ld::ld(r), bo_: Ld::ld(r), D_: Ld::ld(r), fe_: Ld::ld(r) } } }
pub struct S19 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    n_: Cell<f64>,
    b_: Cell<f64>,
    s_: Cell<f64>,
    l_: Cell<f64>,
    m_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x_: Ld::ld(r), y_: Ld::ld(r), n_: Ld::ld(r), b_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S20 {
    i_: Cell<f64>,
    s_: Cell<f64>,
    e_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { i_: Ld::ld(r), s_: Ld::ld(r), e_: Ld::ld(r) } } }
pub struct S21 {
    k_: Cell<f64>,
    f_: Cell<f64>,
    p_: JC<Arr<[f64; 3]>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { k_: Ld::ld(r), f_: Ld::ld(r), p_: Ld::ld(r) } } }
pub struct S22 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S25>>; 12],
    x: Extra<R<S25>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(156), Sym(132), Sym(139), Sym(157), Sym(138), Sym(131), Sym(137), Sym(130)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 156 => Some(4), 132 => Some(5), 139 => Some(6), 157 => Some(7), 138 => Some(8), 131 => Some(9), 137 => Some(10), 130 => Some(11), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> R<S25> { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S25>) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// day dusk night
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 3] = [Sym(190), Sym(191), Sym(192)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 190 => Some(0), 191 => Some(1), 192 => Some(2), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> f64 { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    /// rain downpour
    d: [Cell<f64>; 2],
    x: Extra<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 2] = [Sym(132), Sym(139)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 132 => Some(0), 139 => Some(1), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> f64 { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// cl w1 ct sk ht vp pz qn rp cr v em pl as sm oc ms bl lu rn fl hz ld sg dr su nr fk sn ic w2 gs st sl hl ha wd lc dl sp fg sh
    d: [Cell<f64>; 42],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 42] = [Sym(158), Sym(159), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(171), Sym(172), Sym(140), Sym(120), Sym(174), Sym(176), Sym(177), Sym(175), Sym(180), Sym(181), Sym(173), Sym(142), Sym(184), Sym(146), Sym(179), Sym(188), Sym(170), Sym(148), Sym(182), Sym(167), Sym(187), Sym(143), Sym(147), Sym(160), Sym(166), Sym(186), Sym(145), Sym(185), Sym(144), Sym(169), Sym(189), Sym(141), Sym(168), Sym(178), Sym(183)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 158 => Some(0), 159 => Some(1), 161 => Some(2), 162 => Some(3), 163 => Some(4), 164 => Some(5), 165 => Some(6), 171 => Some(7), 172 => Some(8), 140 => Some(9), 120 => Some(10), 174 => Some(11), 176 => Some(12), 177 => Some(13), 175 => Some(14), 180 => Some(15), 181 => Some(16), 173 => Some(17), 142 => Some(18), 184 => Some(19), 146 => Some(20), 179 => Some(21), 188 => Some(22), 170 => Some(23), 148 => Some(24), 182 => Some(25), 167 => Some(26), 187 => Some(27), 143 => Some(28), 147 => Some(29), 160 => Some(30), 166 => Some(31), 186 => Some(32), 145 => Some(33), 185 => Some(34), 144 => Some(35), 169 => Some(36), 189 => Some(37), 141 => Some(38), 168 => Some(39), 178 => Some(40), 183 => Some(41), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    /// bl vp rn ms as dk ed oc fg su fa dl dr gs nr qn wd pl cr v lu sl sn ha fl ic sh ld cl w1 w2 ct sk ht rp sg sp pz sm fk hz em st hl
    d: [Cell<f64>; 44],
    x: Extra<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 44] = [Sym(173), Sym(164), Sym(184), Sym(181), Sym(177), Sym(193), Sym(194), Sym(180), Sym(178), Sym(182), Sym(195), Sym(141), Sym(148), Sym(166), Sym(167), Sym(171), Sym(169), Sym(176), Sym(140), Sym(120), Sym(142), Sym(145), Sym(143), Sym(144), Sym(146), Sym(147), Sym(183), Sym(188), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(172), Sym(170), Sym(168), Sym(165), Sym(175), Sym(187), Sym(179), Sym(174), Sym(186), Sym(185)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 173 => Some(0), 164 => Some(1), 184 => Some(2), 181 => Some(3), 177 => Some(4), 193 => Some(5), 194 => Some(6), 180 => Some(7), 178 => Some(8), 182 => Some(9), 195 => Some(10), 141 => Some(11), 148 => Some(12), 166 => Some(13), 167 => Some(14), 171 => Some(15), 169 => Some(16), 176 => Some(17), 140 => Some(18), 120 => Some(19), 142 => Some(20), 145 => Some(21), 143 => Some(22), 144 => Some(23), 146 => Some(24), 147 => Some(25), 183 => Some(26), 188 => Some(27), 158 => Some(28), 159 => Some(29), 160 => Some(30), 161 => Some(31), 162 => Some(32), 163 => Some(33), 172 => Some(34), 170 => Some(35), 168 => Some(36), 165 => Some(37), 175 => Some(38), 187 => Some(39), 179 => Some(40), 174 => Some(41), 186 => Some(42), 185 => Some(43), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> f64 { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
    ord: Ord_,
    /// sn ha sl fl ic cr dl lu v dr
    d: [Cell<f64>; 10],
    x: Extra<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 10] = [Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(140), Sym(141), Sym(142), Sym(120), Sym(148)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 143 => Some(0), 144 => Some(1), 145 => Some(2), 146 => Some(3), 147 => Some(4), 140 => Some(5), 141 => Some(6), 142 => Some(7), 120 => Some(8), 148 => Some(9), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> f64 { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S28 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Arr<[f64; 3]>>>; 12],
    x: Extra<Arr<Arr<[f64; 3]>>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 12] = [Sym(133), Sym(136), Sym(135), Sym(134), Sym(156), Sym(132), Sym(139), Sym(157), Sym(138), Sym(131), Sym(137), Sym(130)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 136 => Some(1), 135 => Some(2), 134 => Some(3), 156 => Some(4), 132 => Some(5), 139 => Some(6), 157 => Some(7), 138 => Some(8), 131 => Some(9), 137 => Some(10), 130 => Some(11), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> Arr<Arr<[f64; 3]>> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<[f64; 3]>>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
    d_: JC<Arr<[f64; 3]>>,
    l_: JC<Arr<[f64; 3]>>,
    y_: JC<Arr<[f64; 3]>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d_: Ld::ld(r), l_: Ld::ld(r), y_: Ld::ld(r) } } }
pub struct S30 {
    /// fount tip rocks ring burst tip2 fount2
    d: [Cell<[f64; 2]>; 7],
    x: Extra<[f64; 2]>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 7] = [Sym(151), Sym(154), Sym(153), Sym(149), Sym(150), Sym(155), Sym(152)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 151 => Some(0), 154 => Some(1), 153 => Some(2), 149 => Some(3), 150 => Some(4), 155 => Some(5), 152 => Some(6), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> [f64; 2] { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 2]) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    s_: Cell<f64>,
    v_: Cell<f64>,
    a_: Cell<f64>,
    b_: Cell<f64>,
    c_: Cell<f64>,
    d_: Cell<f64>,
    E_: JC<Arr<f64>>,
    r_: Cell<f64>,
    R_: Cell<f64>,
    n_: Cell<f64>,
    f_: Cell<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { s_: Ld::ld(r), v_: Ld::ld(r), a_: Ld::ld(r), b_: Ld::ld(r), c_: Ld::ld(r), d_: Ld::ld(r), E_: Ld::ld(r), r_: Ld::ld(r), R_: Ld::ld(r), n_: Ld::ld(r), f_: Ld::ld(r) } } }
pub struct S32 {
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S5>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_BAY_44: Arr<f64>,
    g_TOD_84: R<S14>,
    g_SKY_KEYS_85: Arr<R<S15>>,
    g_WFLOOR_300: Cell<f64>,
    g___c_308: R<S4>,
    g_WX_7127: Arr<Sym>,
    g_MT_7128: Arr<R<S29>>,
    g_NUM_7129: R<S22>,
    g_KEYS_7130: Arr<Sym>,
    g_LT_7131: R<S28>,
    g_G_7133: JC<R<S18>>,
    g_FLOWS_7141: Arr<R<S21>>,
    g_ROPES_7144: Arr<[f64; 6]>,
    g_STEPS_7145: Arr<[f64; 3]>,
    g_P_7149: R<S26>,
    g_SK_7150: JC<Arr<Arr<Arr<f64>>>>,
    g_CUR_7151: JC<Arr<Arr<f64>>>,
    g_HWT_7152: JC<Arr<f64>>,
    g_BR_7153: Cell<f64>,
    g_UP_7156: R<S27>,
    g_AT_7164: Arr<Arr<[f64; 3]>>,
    g_HOTC_7165: Arr<f64>,
    g_FORK_7169: Arr<Arr<[f64; 2]>>,
    g_PA_7174: Arr<Ta<f32>>,
    g_PB_7175: Arr<Ta<f32>>,
    g_PG_7176: Ta<f32>,
    g_WL_7177: Ta<u8>,
    g_NN_7178: Ta<u8>,
    g_RAMP_7185: Arr<[f64; 3]>,
    g_HR_7186: JC<Arr<Arr<f64>>>,
    g_PLT_7188: Arr<[f64; 7]>,
    g_PN_7189: JC<Arr<R<S31>>>,
    g_PLE_7190: Arr<Arr<f64>>,
    g_WOUND_7193: Arr<[f64; 4]>,
    g_EV_7197: R<S30>,
    g_ST_7208: Arr<[f64; 6]>,
    g_SX_7209: Arr<[f64; 6]>,
    g_WV_7213: Arr<[f64; 2]>,
}
impl Core for W {
    const ID: &'static str = "lavavalley";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_BAY_44: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_WX_7127: Ld::ld(r), g_MT_7128: Ld::ld(r), g_NUM_7129: Ld::ld(r), g_KEYS_7130: Ld::ld(r), g_LT_7131: Ld::ld(r), g_G_7133: Ld::ld(r), g_FLOWS_7141: Ld::ld(r), g_ROPES_7144: Ld::ld(r), g_STEPS_7145: Ld::ld(r), g_P_7149: Ld::ld(r), g_SK_7150: Ld::ld(r), g_CUR_7151: Ld::ld(r), g_HWT_7152: Ld::ld(r), g_BR_7153: Ld::ld(r), g_UP_7156: Ld::ld(r), g_AT_7164: Ld::ld(r), g_HOTC_7165: Ld::ld(r), g_FORK_7169: Ld::ld(r), g_PA_7174: Ld::ld(r), g_PB_7175: Ld::ld(r), g_PG_7176: Ld::ld(r), g_WL_7177: Ld::ld(r), g_NN_7178: Ld::ld(r), g_RAMP_7185: Ld::ld(r), g_HR_7186: Ld::ld(r), g_PLT_7188: Ld::ld(r), g_PN_7189: Ld::ld(r), g_PLE_7190: Ld::ld(r), g_WOUND_7193: Ld::ld(r), g_EV_7197: Ld::ld(r), g_ST_7208: Ld::ld(r), g_SX_7209: Ld::ld(r), g_WV_7213: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1193(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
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
        let mut c_2_8023: Arr<f64> = <Arr<f64>>::u();
        c_2_8023 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_8023.get(0));
        g_341 = self.f_lin_9(c_2_8023.get(1));
        b_342 = self.f_lin_9(c_2_8023.get(2));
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
        let mut l_2_8024: f64 = f64::NAN;
        let mut m_2_8025: f64 = f64::NAN;
        let mut s_2_8026: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_8024 = ((l_347 * l_347) * l_347);;
        m_2_8025 = ((m_348 * m_348) * m_348);;
        s_2_8026 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_8024) - (3.3077115913 * m_2_8025)) + (0.2309699292 * s_2_8026))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_8024) + (2.6097574011 * m_2_8025)) - (0.3413193965 * s_2_8026))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_8024) - (0.7034186147 * m_2_8025)) + (1.707614701 * s_2_8026))) as f64)]);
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

    fn f_wk_88(&self, c_813: &R<S4>, o_814: &R<S0>) -> R<S6> {
        let mut s_815: R<S3> = <R<S3>>::u();
        let mut T_816: R<S8> = <R<S8>>::u();
        let mut dt_817: f64 = f64::NAN;
        let mut t_818: f64 = f64::NAN;
        let mut storm_819: bool = false;
        let mut kk_820: f64 = f64::NAN;
        let mut wf_821: f64 = f64::NAN;
        let mut el_822: f64 = f64::NAN;
        s_815 = c_813.st_.r().wk_.get();
        if !s_815.clone().some() {
            s_815 = { let t0 = c_813.st_.get(); let t1 = R::new(S3 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_814.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_814.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_814.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0), wt_: JC::new(<R<S9>>::u()), first_: Cell::new(false), hw_: JC::new(<Arr<f64>>::u()), g_: JC::new(<NMap<f64>>::u()), sc_: Cell::new(Sym(0)), hr_: Cell::new(f64::NAN), ka_: Cell::new(f64::NAN), kh_: Cell::new(f64::NAN), gt_: Cell::new(f64::NAN), lf_: Cell::new(f64::NAN), ft_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), dd_: Cell::new(f64::NAN), sd_: Cell::new(f64::NAN), pp_: Cell::new(f64::NAN), et_: Cell::new(f64::NAN), bow_: Cell::new(f64::NAN), sf_: Cell::new(f64::NAN), bi_: Cell::new(f64::NAN), pt_: JC::new(<Arr<Arr<f64>>>::u()), hs_: JC::new(<Arr<Arr<f64>>>::u()), em_: JC::new(<Arr<R<S10>>>::u()), rn_: JC::new(<Arr<R<S11>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), fk_: JC::new(<Arr<R<S12>>>::u()), hb_: JC::new(<Arr<R<S13>>>::u()) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_816 = { let t2 = self.g_TOD_84.dg(o_814.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_817 = m::min(0.1, { let t3 = c_813.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_818 = c_813.t_.get();
        storm_819 = (o_814.wx_.get() == Sym(130));
        if (s_815.el_.get().is_nan()) {
            s_815.el_.set(T_816.el_.get());;
            s_815.bx_.set(T_816.bx_.get());;
            s_815.by_.set(T_816.by_.get());;
        }
        kk_820 = (1.0 - m::exp(((-dt_817) * 1.3)));
        {  let t4 = s_815.el_.get(); let t5 = (t4 + ((T_816.el_.get() - s_815.el_.get()) * kk_820)); s_815.el_.set(t5);  };
        {  let t6 = s_815.bx_.get(); let t7 = (t6 + ((T_816.bx_.get() - s_815.bx_.get()) * kk_820)); s_815.bx_.set(t7);  };
        {  let t8 = s_815.by_.get(); let t9 = (t8 + ((T_816.by_.get() - s_815.by_.get()) * kk_820)); s_815.by_.set(t9);  };
        {  let t10 = s_815.wind_.get(); let t11 = (t10 + ((o_814.wind_.get() - s_815.wind_.get()) * (1.0 - m::exp(((-dt_817) * 0.8))))); s_815.wind_.set(t11);  };
        wf_821 = (s_815.wind_.get() / 40.0);
        {  let t12 = s_815.dr_.get(); let t13 = (t12 + (dt_817 * (0.9 + (s_815.wind_.get() * 0.35)))); s_815.dr_.set(t13);  };
        {  let t14 = s_815.sw_.get(); let t15 = (t14 + (dt_817 * (0.7 + (wf_821 * 3.0)))); s_815.sw_.set(t15);  };
        if (storm_819 && (self.rng.next() < (dt_817 * 0.45))) {
            s_815.fl_.set(1.0);;
            s_815.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_815.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_815.fl_.set(m::max(0.0, (s_815.fl_.get() - (dt_817 * 4.5))));;
        {  let t16 = self.f_clamp_2_0((s_815.sa_.get() + (dt_817 * (if (o_814.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_814.wx_.get() == Sym(132)) || storm_819) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_815.sa_.set(t16); };
        el_822 = s_815.el_.get();
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S3> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S6 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_m1_619_0(&self, v_4060: i64, n_4061: f64) -> f64 {
        let mut v_2_9356: f64 = f64::NAN;
        v_2_9356 = ((v_4060 as f64) % n_4061);;
        return (if (v_2_9356 < 0.0) { (v_2_9356 + n_4061) } else { v_2_9356 });
    }

    fn f_hsh_615_0(&self, n_4044: f64) -> f64 {
        let mut n_2_9353: f64 = f64::NAN;
        n_2_9353 = (m::sin(((n_4044 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9353 - (i64f(m::floor(n_2_9353)) as f64));
    }

    fn f_h_1106(&self, a_7245: i64, b_7246: i64, nx_7236: f64, ny_7237: f64, sd_7231: i64) -> f64 {
        return self.f_hsh_615_0((((self.f_m1_619_0(a_7245, nx_7236) * 1.31) + (self.f_m1_619_0(b_7246, ny_7237) * 57.7)) + (sd_7231 as f64)));
    }

    fn f_tn_1105(&self, x_7227: i64, y_7228: i64, cx_7229: i64, cy_7230: i64, sd_7231: i64) -> f64 {
        let mut u_7232: f64 = f64::NAN;
        let mut v_7233: f64 = f64::NAN;
        let mut xi_7234: i64 = 0;
        let mut yi_7235: i64 = 0;
        let mut nx_7236: f64 = f64::NAN;
        let mut ny_7237: f64 = f64::NAN;
        let mut f_7238: f64 = f64::NAN;
        let mut g_7239: f64 = f64::NAN;
        let mut a_7241: f64 = f64::NAN;
        let mut b_7242: f64 = f64::NAN;
        let mut c_7243: f64 = f64::NAN;
        let mut d_7244: f64 = f64::NAN;
        let mut f_2_10333: f64 = f64::NAN;
        let mut g_2_10334: f64 = f64::NAN;
        u_7232 = ((x_7227 as f64) / (cx_7229 as f64));
        v_7233 = ((y_7228 as f64) / (cy_7230 as f64));
        xi_7234 = i64f(m::floor(u_7232));
        yi_7235 = i64f(m::floor(v_7233));
        nx_7236 = (256.0 / (cx_7229 as f64));
        ny_7237 = (64.0 / (cy_7230 as f64));
        f_7238 = (u_7232 - (xi_7234 as f64));
        g_7239 = (v_7233 - (yi_7235 as f64));
        f_2_10333 = ((f_7238 * f_7238) * (3.0 - (2.0 * f_7238)));;
        g_2_10334 = ((g_7239 * g_7239) * (3.0 - (2.0 * g_7239)));;
        a_7241 = self.f_h_1106(xi_7234, yi_7235, nx_7236, ny_7237, sd_7231);
        b_7242 = self.f_h_1106((xi_7234 + 1), yi_7235, nx_7236, ny_7237, sd_7231);
        c_7243 = self.f_h_1106(xi_7234, (yi_7235 + 1), nx_7236, ny_7237, sd_7231);
        d_7244 = self.f_h_1106((xi_7234 + 1), (yi_7235 + 1), nx_7236, ny_7237, sd_7231);
        return (((a_7241 + ((b_7242 - a_7241) * f_2_10333)) + ((c_7243 - a_7241) * g_2_10334)) + (((((a_7241 - b_7242) - c_7243) + d_7244) * f_2_10333) * g_2_10334));
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hsh_615_1(&self, n_4044: i64) -> f64 {
        let mut n_2_9353: f64 = f64::NAN;
        n_2_9353 = (m::sin((((n_4044 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9353 - (i64f(m::floor(n_2_9353)) as f64));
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
        let mut xf_2_9354: f64 = f64::NAN;
        let mut yf_2_9355: f64 = f64::NAN;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9354 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9355 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9354)) + ((c_4053 - a_4051) * yf_2_9355)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9354) * yf_2_9355));
    }

    fn f_cells_1115(&self, cw_7304: f64, ch_7305: i64, seed_7306: i64, out_7307: &Ta<f32>, id_7308: &Ta<f32>) {
        let mut nx_7309: i64 = 0;
        let mut X_7310: i64 = 0;
        let mut Y_7311: i64 = 0;
        let mut f1_7312: f64 = f64::NAN;
        let mut f2_7313: f64 = f64::NAN;
        let mut h_7314: f64 = f64::NAN;
        let mut ax_7315: i64 = 0;
        let mut ay_7316: i64 = 0;
        let mut dx_7317: f64 = f64::NAN;
        let mut dy_7318: f64 = f64::NAN;
        let mut q_7319: f64 = f64::NAN;
        let mut cx_7320: i64 = 0;
        let mut cy_7321: i64 = 0;
        let mut d_8017: f64 = f64::NAN;
        nx_7309 = i64f(m::round((256.0 / cw_7304)));
        Y_7311 = 0;;
        'l1: while (Y_7311 < 64) {
            X_7310 = 0;;
            'l2: while (X_7310 < 256) {
                f1_7312 = { let a_ = 99.0; f2_7313 = a_; a_ };;
                h_7314 = 0.0;;
                cx_7320 = i64f(m::floor(((X_7310 as f64) / cw_7304)));;
                cy_7321 = i64f(m::floor(((Y_7311 as f64) / (ch_7305 as f64))));;
                ay_7316 = (cy_7321 - 1);;
                'l3: while (ay_7316 <= (cy_7321 + 1)) {
                    ax_7315 = (cx_7320 - 1);;
                    'l4: while (ax_7315 <= (cx_7320 + 1)) {
                        q_7319 = ((((((ax_7315 as f64) % (nx_7309 as f64)) + (nx_7309 as f64)) % (nx_7309 as f64)) + ((ay_7316 * 61) as f64)) + (seed_7306 as f64));;
                        dx_7317 = (((((ax_7315 as f64) + 0.15) + (0.7 * self.f_hsh_615_0(q_7319))) * cw_7304) - (X_7310 as f64));;
                        dy_7318 = (((((ay_7316 as f64) + 0.15) + (0.7 * self.f_hsh_615_0((q_7319 + 0.37)))) * (ch_7305 as f64)) - (Y_7311 as f64));;
                        d_8017 = m::sqrt(((dx_7317 * dx_7317) + (dy_7318 * dy_7318)));;
                        if (d_8017 < f1_7312) {
                            f2_7313 = f1_7312;;
                            f1_7312 = d_8017;;
                            h_7314 = self.f_hsh_615_0(((q_7319 * 1.7) + 5.0));;
                        } else {
                            if (d_8017 < f2_7313) {
                                f2_7313 = d_8017;;
                            }
                        }
                        ax_7315 = ax_7315 + 1;
                    }
                    ay_7316 = ay_7316 + 1;
                }
                out_7307.set(((Y_7311 * 256) + X_7310), (f2_7313 - f1_7312));;
                if id_7308.clone().some() {
                    id_7308.set(((Y_7311 * 256) + X_7310), h_7314);;
                }
                X_7310 = X_7310 + 1;
            }
            Y_7311 = Y_7311 + 1;
        }
    }

    fn f_flowAt_1111(&self, F_7251: &R<S21>, x_7252: f64, y_7253: f64) -> R<S16> {
        let mut P_7254: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut i_7255: i64 = 0;
        let mut a_7256: [f64; 3] = <[f64; 3]>::u();
        let mut b_7257: [f64; 3] = <[f64; 3]>::u();
        let mut dx_7258: f64 = f64::NAN;
        let mut dy_7259: f64 = f64::NAN;
        let mut L_7260: f64 = f64::NAN;
        let mut u_7261: f64 = f64::NAN;
        let mut px__7262: f64 = f64::NAN;
        let mut py__7263: f64 = f64::NAN;
        let mut d_7264: f64 = f64::NAN;
        let mut best_7265: f64 = f64::NAN;
        let mut r_7266: R<S16> = <R<S16>>::u();
        let mut S_7267: f64 = f64::NAN;
        P_7254 = F_7251.p_.get();
        best_7265 = 1000000000.0;
        r_7266 = <R<S16>>::u();
        S_7267 = 0.0;
        i_7255 = 0;;
        'l1: while (i_7255 < (P_7254.len() - 1)) {
            a_7256 = P_7254.get(i_7255);;
            b_7257 = P_7254.get((i_7255 + 1));;
            dx_7258 = (b_7257[0] - a_7256[0]);;
            dy_7259 = ((b_7257[1] - a_7256[1]) * F_7251.f_.get());;
            L_7260 = m::sqrt(((dx_7258 * dx_7258) + (dy_7259 * dy_7259)));;
            u_7261 = self.f_clamp_2_0((((((x_7252 - a_7256[0]) * dx_7258) + (((y_7253 - a_7256[1]) * F_7251.f_.get()) * dy_7259)) / L_7260) / L_7260), 0, (if (i_7255 == (P_7254.len() - 2)) { 2 } else { 1 }));;
            px__7262 = ((x_7252 - a_7256[0]) - (dx_7258 * u_7261));;
            py__7263 = (((y_7253 - a_7256[1]) * F_7251.f_.get()) - (dy_7259 * u_7261));;
            d_7264 = m::sqrt(((px__7262 * px__7262) + (py__7263 * py__7263)));;
            if (d_7264 < best_7265) {
                best_7265 = d_7264;;
                r_7266 = R::new(S16 { s_: Cell::new((S_7267 + (u_7261 * L_7260))), v_: Cell::new((((px__7262 * dy_7259) - (py__7263 * dx_7258)) / L_7260)), d_: Cell::new(d_7264), w_: Cell::new((a_7256[2] + ((b_7257[2] - a_7256[2]) * m::min(1.0, u_7261)))), S_: Cell::new(f64::NAN) });;
            }
            S_7267 = (S_7267 + L_7260);;
            i_7255 = i_7255 + 1;
        }
        r_7266.S_.set(S_7267);;
        return r_7266.clone();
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
        let mut xf_2_9354: f64 = f64::NAN;
        let mut yf_2_9355: i64 = 0;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = y_4046;
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - yi_4048);
        xf_2_9354 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9355 = ((yf_4050 * yf_4050) * (3 - (2 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9354)) + ((c_4053 - a_4051) * (yf_2_9355 as f64))) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9354) * (yf_2_9355 as f64)));
    }

    fn f_smooth01_150_1(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_shore_1107_0(&self, x_7247: i64) -> f64 {
        return (((50.6 + (0.8 * m::sin((((x_7247 as f64) * 0.21) + 1.0)))) + (0.6 * m::sin(((x_7247 as f64) * 0.53)))) + (2.0 * self.f_smooth01_150_1(x_7247, 40, 60)));
    }

    fn f_archIn_1113_0(&self, x_7269: i64, y_7270: i64) -> i64 {
        let mut o_7271: f64 = f64::NAN;
        let mut n_7272: f64 = f64::NAN;
        let mut a_7273: f64 = f64::NAN;
        let mut b_7274: f64 = f64::NAN;
        a_7273 = (((x_7269 - 26) as f64) / 16.5);;
        o_7271 = ((26.4 + (9.0 * m::pow(m::abs(a_7273), 3.2))) + (0.7 * m::sin((((x_7269 as f64) * 0.4) + 2.0))));;
        if (m::abs(a_7273) > ((1.06 + (0.05 * m::sin(((y_7270 as f64) * 0.8)))) + (if (y_7270 > 46) { (((y_7270 - 46) as f64) * 0.03) } else { 0.0 }))) {
            return 0;
        }
        if (((y_7270 as f64) < o_7271) || ((y_7270 as f64) > (self.f_shore_1107_0(x_7269) + 1.4))) {
            return 0;
        }
        b_7274 = (((x_7269 - 27) as f64) / 9.4);;
        n_7272 = ((32.8 + (7.5 * m::pow(m::abs(b_7274), 2.6))) + (0.7 * m::sin(((x_7269 as f64) * 0.9))));;
        if ((m::abs(b_7274) < (1.0 + ((((y_7270 - 45) as f64) * 0.012) * ((if (x_7269 < 27) { (-1) } else { 1 }) as f64)))) && ((y_7270 as f64) > n_7272)) {
            return 0;
        }
        return (if (((y_7270 as f64) - o_7271) < 2.0) { 2 } else { (if (((((y_7270 as f64) - n_7272) > (-1.5)) && (m::abs(b_7274) < 1.12)) || (((m::abs(b_7274) >= 1.0) && (m::abs(b_7274) < 1.2)) && (y_7270 > 40))) { 3 } else { 1 }) });
    }

    fn f_lip_1112_0(&self, x_7268: i64) -> f64 {
        return (33.6 + (4.6 * self.f_wnoise_616_1(((x_7268 as f64) * 0.34), 11)));
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_edge_1108_0(&self, x_7248: i64) -> f64 {
        return ((36.4 + (4.0 * self.f_smooth01_150_1(x_7248, 101, 108))) + (1.8 * (self.f_wnoise_616_1(((x_7248 as f64) * 0.33), 7) - 0.5)));
    }

    fn f_foot_1109_0(&self, x_7249: i64) -> f64 {
        return (((47.5 - (11.5 * self.f_smooth01_150_1(x_7249, 82, 67))) + (5.5 * self.f_smooth01_150_1(x_7249, 100, 112))) + (1.1 * self.f_wnoise_616_1(((x_7249 as f64) * 0.4), 3)));
    }

    fn f_coneW_1110(&self, y_7250: i64) -> f64 {
        let mut y_2_10335: i64 = 0;
        y_2_10335 = 0.max((y_7250 - 15));;
        return ((5.6 + (0.85 * (y_2_10335 as f64))) + ((0.055 * (y_2_10335 as f64)) * (y_2_10335 as f64)));
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_bayer_32(&self, x_474: i64, y_475: i64) -> f64 {
        return ((self.g_BAY_44.get((i32i(i32i(i32i((i32i(y_475) & i32i(3))) << (2 & 31))) | i32i((i32i(x_474) & i32i(3))))) + 0.5) / 16.0);
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_wfbm_617(&self, x_4055: f64, y_4056: f64) -> f64 {
        return (((self.f_wnoise_616_0(x_4055, y_4056) * 0.55) + (self.f_wnoise_616_0(((x_4055 * 2.1) + 5.2), ((y_4056 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_616_0(((x_4055 * 4.3) + 9.1), ((y_4056 * 4.3) + 3.7)) * 0.15));
    }

    fn f_add_1127(&self, x_7352: f64, y_7353: i64, m_7354: i64, v_7355: f64, b_7356: f64, top_7357: bool, seen_7350: &NMap<f64>, T_7343: &Arr<R<S19>>) {
        let mut k_7358: i64 = 0;
        let mut x_2_10450: i64 = 0;
        x_2_10450 = i64f(m::round(x_7352));;
        k_7358 = (x_2_10450 + (y_7353 * 200));
        if ((x_2_10450 < 0) || (x_2_10450 >= 128)) {
            return;
        }
        if !((seen_7350.get((k_7358 as f64))).is_nan()) {
            T_7343.setf(seen_7350.get((k_7358 as f64)), <R<S19>>::u());;
        }
        seen_7350.set((k_7358 as f64), (T_7343.len() as f64));;
        let _ = T_7343.clone().push({ let t0: f64 = (x_2_10450 as f64); let t1: f64 = (y_7353 as f64); let t2: f64 = (((m_7354 * 5) + self.f_clamp_2_1(i64f(m::floor((v_7355 * 5.0))), 0, 4)) as f64); let t3: f64 = b_7356; let t4: f64 = ((if top_7357 { 0.1 } else { 0.55 }) + (0.75 * self.f_wnoise_616_0(((x_2_10450 as f64) * 0.45), (((y_7353 as f64) * 0.6) + 40.0)))); let t5: f64 = v_7355; let t6: f64 = (m_7354 as f64); R::new(S19 { x_: Cell::new(t0), y_: Cell::new(t1), n_: Cell::new(t2), b_: Cell::new(t3), s_: Cell::new(t4), l_: Cell::new(t5), m_: Cell::new(t6) }) });
    }

    fn f_trees_1126(&self) {
        let mut T_7343: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut x_7344: i64 = 0;
        let mut y_7345: i64 = 0;
        let mut i_7346: f64 = f64::NAN;
        let mut u_7347: f64 = f64::NAN;
        let mut w_7348: f64 = f64::NAN;
        let mut a_7349: f64 = f64::NAN;
        let mut seen_7350: NMap<f64> = <NMap<f64>>::u();
        let mut y_3_10436: i64 = 0;
        let mut y_4_10437: i64 = 0;
        let mut u_3_10439: f64 = f64::NAN;
        let mut u_4_10440: f64 = f64::NAN;
        let mut u_5_10441: f64 = f64::NAN;
        let mut w_3_10443: f64 = f64::NAN;
        let mut x_3_10445: f64 = f64::NAN;
        let mut x_4_10446: i64 = 0;
        let mut a_3_10448: f64 = f64::NAN;
        T_7343 = self.g_G_7133.r().tr_.get();
        seen_7350 = <NMap<f64>>::of();
        (Arr::<[f64; 4]>::of(vec![[126.0, 22.0, 37.0, 4.6], [120.5, 25.5, 38.0, 4.0], [106.5, 30.0, 40.0, 2.8], [123.0, 30.0, 40.0, 3.6], [116.5, 29.5, 39.0, 3.2]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut q_7359: [f64; 4] = b0_; let mut n_7360: i64 = b1_;         y_7345 = i64f(m::round(q_7359[1]));;
        'l1: while ((y_7345 as f64) < q_7359[2]) {
            u_7347 = (((y_7345 as f64) - q_7359[1]) / (q_7359[2] - q_7359[1]));;
            w_7348 = (0.5 + ((q_7359[3] * u_7347) * (0.72 + (0.28 * ((((y_7345 + n_7360) % 3) as f64) / 2.0)))));;
            x_7344 = i64f(m::ceil((q_7359[0] - w_7348)));;
            'l2: while ((x_7344 as f64) <= (q_7359[0] + w_7348)) {
                a_7349 = (((x_7344 as f64) - q_7359[0]) / (w_7348 + 0.5));;
                self.f_add_1127((x_7344 as f64), y_7345, 12, (((0.5 - (a_7349 * 0.36)) - (if (((y_7345 + n_7360) % 3) == 2) { (0.02 + (0.2 * self.f_hsh_615_0((((x_7344 as f64) * 7.7) + ((y_7345 as f64) * 1.3))))) } else { 0.0 })) + (0.12 * self.f_hsh_615_1((x_7344 + (y_7345 * 3))))), (m::pow((1.0 - u_7347), 1.5) * 1.5), ((((y_7345 + n_7360) % 3) == 0) || (((y_7345 as f64) - q_7359[1]) < 2.0)), &seen_7350, &T_7343);
                x_7344 = x_7344 + 1;
            }
            y_7345 = y_7345 + 1;
        }
 });
        y_3_10436 = 41;;
        'l3: while (y_3_10436 > 29) {
            u_3_10439 = (((41 - y_3_10436) as f64) / 11.0);;
            x_3_10445 = (111.0 + (m::sin((u_3_10439 * 3.0)) * 1.4));;
            self.f_add_1127(x_3_10445, y_3_10436, 14, 0.75, (u_3_10439 * 0.9), false, &seen_7350, &T_7343);
            self.f_add_1127((x_3_10445 + 1.0), y_3_10436, 14, 0.35, (u_3_10439 * 0.9), false, &seen_7350, &T_7343);
            if (y_3_10436 > 39) {
                self.f_add_1127((x_3_10445 + 2.0), y_3_10436, 14, 0.25, 0.0, false, &seen_7350, &T_7343);
            }
            if (y_3_10436 < 36) {
                self.f_add_1127((x_3_10445 - (((36 - y_3_10436) as f64) * 0.8)), y_3_10436, 14, 0.6, u_3_10439, false, &seen_7350, &T_7343);
            }
            if (y_3_10436 < 35) {
                self.f_add_1127(((x_3_10445 + 1.0) + ((35 - y_3_10436) as f64)), y_3_10436, 14, 0.4, u_3_10439, false, &seen_7350, &T_7343);
            }
            y_3_10436 = y_3_10436 - 1;
        }
        y_4_10437 = 20;;
        'l4: while (y_4_10437 < 36) {
            x_4_10446 = 101;;
            'l5: while (x_4_10446 < 124) {
                'c5: {
                    u_4_10440 = (((x_4_10446 as f64) - 111.5) / 9.8);;
                    w_3_10443 = (((y_4_10437 as f64) - 27.2) / 6.0);;
                    a_3_10448 = m::sqrt(((u_4_10440 * u_4_10440) + ((w_3_10443 * w_3_10443) * (if (w_3_10443 > 0.0) { 1.7 } else { 1.0 }))));;
                    a_3_10448 = (a_3_10448 + (((self.f_wnoise_616_0(((x_4_10446 as f64) * 0.42), (((y_4_10437 as f64) * 0.5) + 8.0)) - 0.5) * (if (a_3_10448 < 0.72) { 0.3 } else { 0.85 })) + ((self.f_hsh_615_0((((x_4_10446 as f64) * 5.1) + ((y_4_10437 as f64) * 9.7))) - 0.5) * 0.12)));;
                    if (a_3_10448 > 0.99) {
                        break 'c5;
                    }
                    i_7346 = (self.f_wnoise_616_0((((x_4_10446 as f64) * 0.55) + 4.0), ((y_4_10437 as f64) * 0.7)) - 0.5);;
                    u_5_10441 = (((0.56 - (w_3_10443 * 0.34)) - (u_4_10440 * 0.2)) + (i_7346 * 0.7));;
                    self.f_add_1127((x_4_10446 as f64), y_4_10437, (if (i_7346 > ((-0.16) - (if (w_3_10443 < 0.0) { 0.1 } else { 0.0 }))) { 13 } else { 12 }), (if (i_7346 > ((-0.16) - (if (w_3_10443 < 0.0) { 0.1 } else { 0.0 }))) { u_5_10441 } else { (u_5_10441 - 0.1) }), (0.8 + (((36 - y_4_10437) as f64) * 0.1)), (w_3_10443 < (-0.3)), &seen_7350, &T_7343);
                }
                x_4_10446 = x_4_10446 + 1;
            }
            y_4_10437 = y_4_10437 + 1;
        }
        { let t0 = self.g_G_7133.get(); let t1 = T_7343.clone().filter(|b0_: R<S19>, b1_: i64| b0_.some()); t0.tr_.set(t1); };
        let _ = (self.g_G_7133.r().tr_.get()).sort(|b0_: R<S19>, b1_: R<S19>| -> f64 { let mut a_7361: R<S19> = b0_; let mut b_7362: R<S19> = b1_;         return (a_7361.y_.get() - b_7362.y_.get());
 });
    }

    fn f_build_1114(&self) {
        let mut x_7275: i64 = 0;
        let mut y_7276: i64 = 0;
        let mut i_7277: i64 = 0;
        let mut n_7278: i64 = 0;
        let mut m_7279: i64 = 0;
        let mut v_7280: f64 = f64::NAN;
        let mut z_7281: f64 = f64::NAN;
        let mut a_7282: f64 = f64::NAN;
        let mut b_7283: f64 = f64::NAN;
        let mut d_7284: f64 = f64::NAN;
        let mut j_7285: f64 = f64::NAN;
        let mut u_7286: f64 = f64::NAN;
        let mut q_7287: R<S16> = <R<S16>>::u();
        let mut LP_7290: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut D_7291: Ta<f32> = <Ta<f32>>::u();
        let mut DF_7292: Ta<f32> = <Ta<f32>>::u();
        let mut LK_7293: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut sn_7294: f64 = f64::NAN;
        let mut L0_7295: f64 = f64::NAN;
        let mut L1_7296: f64 = f64::NAN;
        let mut L2_7297: f64 = f64::NAN;
        let mut ed_7298: f64 = f64::NAN;
        let mut ft_7299: f64 = f64::NAN;
        let mut cw_7300: f64 = f64::NAN;
        let mut so_7301: f64 = f64::NAN;
        let mut way_7302: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut s_7303: f64 = f64::NAN;
        let mut y_2_10345: i64 = 0;
        let mut y_3_10346: i64 = 0;
        let mut y_4_10347: i64 = 0;
        let mut y_5_10348: i64 = 0;
        let mut y_6_10349: i64 = 0;
        let mut y_7_10350: i64 = 0;
        let mut y_8_10351: f64 = f64::NAN;
        let mut x_3_10353: i64 = 0;
        let mut x_4_10354: i64 = 0;
        let mut x_5_10355: i64 = 0;
        let mut x_6_10356: i64 = 0;
        let mut x_7_10357: i64 = 0;
        let mut x_8_10358: i64 = 0;
        let mut x_9_10359: f64 = f64::NAN;
        let mut i_3_10361: i64 = 0;
        let mut i_4_10362: i64 = 0;
        let mut i_5_10363: i64 = 0;
        let mut i_6_10364: i64 = 0;
        let mut i_7_10365: i64 = 0;
        let mut b_3_10367: f64 = f64::NAN;
        let mut b_4_10368: f64 = f64::NAN;
        let mut b_5_10369: f64 = f64::NAN;
        let mut b_6_10370: f64 = f64::NAN;
        let mut b_7_10371: f64 = f64::NAN;
        let mut a_3_10373: f64 = f64::NAN;
        let mut a_4_10374: f64 = f64::NAN;
        let mut a_5_10375: f64 = f64::NAN;
        let mut a_6_10376: f64 = f64::NAN;
        let mut a_7_10377: f64 = f64::NAN;
        let mut a_8_10378: f64 = f64::NAN;
        let mut a_9_10379: f64 = f64::NAN;
        let mut a_10_10380: f64 = f64::NAN;
        let mut a_11_10381: f64 = f64::NAN;
        let mut a_12_10382: f64 = f64::NAN;
        let mut a_13_10383: i64 = 0;
        let mut a_14_10384: f64 = f64::NAN;
        let mut a_15_10385: f64 = f64::NAN;
        let mut a_16_10386: f64 = f64::NAN;
        let mut q_3_10388: R<S17> = <R<S17>>::u();
        let mut u_3_10390: R<S17> = <R<S17>>::u();
        let mut u_4_10391: f64 = f64::NAN;
        let mut u_5_10392: f64 = f64::NAN;
        let mut u_6_10393: f64 = f64::NAN;
        let mut u_7_10394: f64 = f64::NAN;
        let mut u_8_10395: f64 = f64::NAN;
        let mut u_9_10396: f64 = f64::NAN;
        let mut d_3_10398: f64 = f64::NAN;
        let mut d_4_10399: f64 = f64::NAN;
        let mut d_5_10400: f64 = f64::NAN;
        let mut d_6_10401: f64 = f64::NAN;
        let mut d_7_10402: f64 = f64::NAN;
        let mut n_2_10403: i64 = 0;
        let mut n_4_10405: f64 = f64::NAN;
        let mut z_3_10407: f64 = f64::NAN;
        let mut z_4_10408: f64 = f64::NAN;
        let mut z_5_10409: i64 = 0;
        let mut j_3_10421: i64 = 0;
        self.g_G_7133.set(R::new(S18 { m_: JC::new(Ta::<u8>::new(8192.0)), sh_: JC::new(Ta::<u8>::new(8192.0)), z_: JC::new(Ta::<f32>::new(8192.0)), sn_: JC::new(Ta::<f32>::new(8192.0)), ha_: JC::new(Ta::<f32>::new(8192.0)), sl_: JC::new(Ta::<f32>::new(8192.0)), fl_: JC::new(Ta::<f32>::new(8192.0)), ic_: JC::new(Ta::<f32>::new(8192.0)), ph_: JC::new(Ta::<u8>::new(8192.0)), gl_: JC::new(Ta::<f32>::new(8192.0)), lv_: JC::new(Ta::<u8>::new(8192.0)), ck_: JC::new(Ta::<f32>::new(8192.0)), rf_: JC::new(Ta::<f32>::new(8192.0)), vl_: JC::new(Ta::<f32>::new(8192.0)), L_: JC::new(Arr::<Ta<f32>>::of(vec![Ta::<f32>::new(8192.0), Ta::<f32>::new(8192.0), Ta::<f32>::new(8192.0)])), ft_: JC::new(Ta::<f32>::new(((48 * 128) as f64))), st_: JC::new(Ta::<f32>::new(((256 * 64) as f64))), nb_: JC::new(Ta::<f32>::new(((256 * 64) as f64))), la_: JC::new(Arr::<R<S17>>::of(vec![])), pe_: JC::new(Ta::<f32>::new(((256 * 64) as f64))), ph__: JC::new(Ta::<f32>::new(((256 * 64) as f64))), pc_: JC::new(Ta::<f32>::new(((256 * 64) as f64))), tr_: JC::new(Arr::<R<S19>>::of(vec![])), bo_: JC::new(Arr::<R<S20>>::of(vec![])), D_: JC::new(<Ta<f32>>::u()), fe_: JC::new(<Arr<[f64; 3]>>::u()) }));;
        y_7276 = 0;;
        'l1: while (y_7276 < 64) {
            x_7275 = 0;;
            'l2: while (x_7275 < 256) {
                i_7277 = ((y_7276 * 256) + x_7275);;
                { let t0 = (self.g_G_7133.r().st_.get()); let t1 = i_7277; let t2 = (((self.f_tn_1105(x_7275, y_7276, 64, 8, 3) * 0.55) + (self.f_tn_1105(x_7275, y_7276, 32, 4, 11) * 0.3)) + (self.f_tn_1105(x_7275, y_7276, 16, 2, 19) * 0.15)); t0.set(t1, t2); };
                { let t3 = (self.g_G_7133.r().nb_.get()); let t4 = i_7277; let t5 = (((self.f_tn_1105(x_7275, y_7276, 16, 16, 7) * 0.55) + (self.f_tn_1105(x_7275, y_7276, 8, 8, 23) * 0.3)) + (self.f_tn_1105(x_7275, y_7276, 4, 4, 31) * 0.15)); t3.set(t4, t5); };
                x_7275 = x_7275 + 1;
            }
            y_7276 = y_7276 + 1;
        }
        y_2_10345 = 0;;
        'l3: while (y_2_10345 < 128) {
            x_3_10353 = 0;;
            'l4: while (x_3_10353 < 48) {
                b_7283 = self.f_smooth01_150_0(((y_2_10345 as f64) / 128.0), 0.75, 1);;
                a_7282 = (self.f_hsh_615_0((((i32i(x_3_10353) >> (1 & 31)) as f64) * 3.3)) * 40.0);;
                { let t6 = (self.g_G_7133.r().ft_.get()); let t7 = ((y_2_10345 * 48) + x_3_10353); let t8 = ((self.f_wnoise_616_0((((i32i(x_3_10353) >> (1 & 31)) as f64) * 1.7), (((y_2_10345 as f64) * 0.12) + a_7282)) * (1.0 - b_7283)) + (self.f_wnoise_616_0((((i32i(x_3_10353) >> (1 & 31)) as f64) * 1.7), ((((y_2_10345 - 128) as f64) * 0.12) + a_7282)) * b_7283)); t6.set(t7, t8); };
                x_3_10353 = x_3_10353 + 1;
            }
            y_2_10345 = y_2_10345 + 1;
        }
        self.f_cells_1115(14.2222, 11, 3, &self.g_G_7133.r().pe_.get(), &self.g_G_7133.r().ph__.get());
        self.f_cells_1115(7.1111, 6, 90, &self.g_G_7133.r().pc_.get(), &<Ta<f32>>::u());
        self.g_FLOWS_7141.clone().for_each(|b0_: R<S21>, b1_: i64| { let mut F_7322: R<S21> = b0_; let mut n_7323: i64 = b1_;         y_3_10346 = 13;;
        'l5: while (y_3_10346 < 64) {
            x_4_10354 = 10;;
            'l6: while (x_4_10354 < 112) {
                'c6: {
                    i_3_10361 = ((y_3_10346 * 128) + x_4_10354);;
                    if ((self.g_G_7133.r().lv_.r().geti(i_3_10361) != 0) && (n_7323 != 4)) {
                        break 'c6;
                    }
                    q_7287 = self.f_flowAt_1111(&F_7322, ((x_4_10354 as f64) + 0.5), ((y_3_10346 as f64) + 0.5));;
                    a_3_10373 = (q_7287.w_.get() * (0.86 + (0.28 * self.f_wnoise_616_1(((q_7287.s_.get() * 0.35) + ((n_7323 * 9) as f64)), (if (q_7287.v_.get() > 0.0) { 3 } else { 8 })))));;
                    if (((n_7323 == 0) && (y_3_10346 < 15)) || (q_7287.d_.get() > a_3_10373)) {
                        break 'c6;
                    }
                    if (n_7323 == 4) {
                        if ((y_3_10346 as f64) < (((46.0 + (4.2 * self.f_wnoise_616_1(((x_4_10354 as f64) * 0.3), 5))) - (if (x_4_10354 < 80) { 1.2 } else { 0.0 })) + (2.6 * m::max(0.0, (1.0 - (((x_4_10354 - 98).abs() as f64) / 3.0)))))) {
                            break 'c6;
                        }
                        if (q_7287.s_.get() > (((q_7287.S_.get() - 1.5) + (5.5 * (self.f_wnoise_616_1(((q_7287.v_.get() * 0.24) + 4.0), 2) - 0.5))) + (1.2 * m::cos((q_7287.v_.get() * 0.9))))) {
                            break 'c6;
                        }
                    }
                    if ((n_7323 == 3) && ((x_4_10354 as f64) > (74.0 + (1.5 * m::sin(((y_3_10346 as f64) * 2.1)))))) {
                        break 'c6;
                    }
                    if ((n_7323 == 3) && ((self.f_archIn_1113_0(x_4_10354, y_3_10346) != 0) || ((y_3_10346 as f64) > (self.f_shore_1107_0(x_4_10354) + 0.8)))) {
                        break 'c6;
                    }
                    if ((n_7323 == 2) && (((y_3_10346 as f64) > self.f_lip_1112_0(x_4_10354)) || (x_4_10354 > 103))) {
                        break 'c6;
                    }
                    self.g_G_7133.r().lv_.r().seti(i_3_10361, 1);;
                    let _ = (self.g_G_7133.r().la_.get()).push(R::new(S17 { i_: Cell::new((i_3_10361 as f64)), x_: Cell::new((x_4_10354 as f64)), y_: Cell::new((y_3_10346 as f64)), s_: Cell::new((if (n_7323 == 4) { q_7287.s_.get() } else { (q_7287.s_.get() + ((n_7323 * 31) as f64)) })), w_: Cell::new(a_3_10373), v_: Cell::new((self.f_clamp_2_1(i64f(m::round((32.0 + q_7287.v_.get()))), 0, 63) as f64)), e_: Cell::new((1.0 - (q_7287.d_.get() / a_3_10373))), k_: Cell::new(F_7322.k_.get()), u_: Cell::new((q_7287.s_.get() / q_7287.S_.get())), n_: Cell::new(f64::NAN), p_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN), b_: Cell::new(f64::NAN), r3_: Cell::new(f64::NAN), r2_: Cell::new(f64::NAN), r1_: Cell::new(f64::NAN), hs_: Cell::new(f64::NAN) }));
                }
                x_4_10354 = x_4_10354 + 1;
            }
            y_3_10346 = y_3_10346 + 1;
        }
 });
        self.g_ROPES_7144.clone().for_each(|b0_: [f64; 6], b1_: i64| { let mut R_7324: [f64; 6] = b0_; let mut n_7325: i64 = b1_;         y_4_10347 = 33;;
        'l7: while (y_4_10347 < 50) {
            x_5_10355 = 80;;
            'l8: while (x_5_10355 < 108) {
                'c8: {
                    i_4_10362 = ((y_4_10347 * 128) + x_5_10355);;
                    u_7286 = (((y_4_10347 as f64) - R_7324[4]) / (R_7324[5] - R_7324[4]));;
                    if ((u_7286 < 0.0) || (u_7286 > 1.05)) {
                        break 'c8;
                    }
                    a_4_10374 = ((R_7324[0] + ((R_7324[1] - R_7324[0]) * m::pow(u_7286, 1.5))) + (m::sin(((u_7286 * 5.5) + ((n_7325 as f64) * 2.3))) * (if ((n_7325 == 1) || (n_7325 == 2)) { 0.5 } else { 1.0 })));;
                    b_3_10367 = (((R_7324[2] + (((R_7324[3] - R_7324[2]) * u_7286) * u_7286)) * (1.0 + (0.28 * m::sin(((u_7286 * 8.0) + ((n_7325 as f64) * 1.9)))))) + (if (u_7286 > 0.8) { ((u_7286 - 0.8) * 6.0) } else { 0.0 }));;
                    d_7284 = (((x_5_10355 as f64) + 0.5) - a_4_10374);;
                    if ((m::abs(d_7284) > b_3_10367) || ((y_4_10347 as f64) < (self.f_lip_1112_0(x_5_10355) - 0.5))) {
                        break 'c8;
                    }
                    q_3_10388 = (if (self.g_G_7133.r().lv_.r().geti(i_4_10362) != 0) { ((self.g_G_7133.r().la_.get()).filter(|b0_: R<S17>, b1_: i64| -> bool { let mut q_7326: R<S17> = b0_;         return (q_7326.i_.get() == (i_4_10362 as f64));
 })).get(0) } else { <R<S17>>::u() });;
                    if q_3_10388.clone().some() {
                        if (((q_3_10388.k_.get() != 2.0) && (y_4_10347 < 48)) && ((y_4_10347 as f64) > self.f_lip_1112_0(x_5_10355))) {
                            q_3_10388.k_.set(2.0);;
                            q_3_10388.e_.set((1.0 - (m::abs(d_7284) / b_3_10367)));;
                            q_3_10388.u_.set((d_7284 / b_3_10367));;
                            q_3_10388.n_.set((n_7325 as f64));;
                        } else {
                            if ((q_3_10388.k_.get() == 2.0) && ((1.0 - (m::abs(d_7284) / b_3_10367)) > q_3_10388.e_.get())) {
                                q_3_10388.e_.set((1.0 - (m::abs(d_7284) / b_3_10367)));;
                                q_3_10388.u_.set((d_7284 / b_3_10367));;
                                q_3_10388.n_.set((n_7325 as f64));;
                            }
                        }
                        break 'c8;
                    }
                    self.g_G_7133.r().lv_.r().seti(i_4_10362, 1);;
                    let _ = self.g_G_7133.r().la_.r().push(R::new(S17 { i_: Cell::new((i_4_10362 as f64)), x_: Cell::new((x_5_10355 as f64)), y_: Cell::new((y_4_10347 as f64)), s_: Cell::new((y_4_10347 as f64)), w_: Cell::new(b_3_10367), v_: Cell::new(32.0), e_: Cell::new((1.0 - (m::abs(d_7284) / b_3_10367))), k_: Cell::new(2.0), u_: Cell::new((d_7284 / b_3_10367)), n_: Cell::new((n_7325 as f64)), p_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN), b_: Cell::new(f64::NAN), r3_: Cell::new(f64::NAN), r2_: Cell::new(f64::NAN), r1_: Cell::new(f64::NAN), hs_: Cell::new(f64::NAN) }));
                }
                x_5_10355 = x_5_10355 + 1;
            }
            y_4_10347 = y_4_10347 + 1;
        }
 });
        (self.g_G_7133.r().la_.get()).for_each(|b0_: R<S17>, b1_: i64| { let mut q_7327: R<S17> = b0_;         if (q_7327.n_.get().is_nan()) {
            q_7327.n_.set(0.0);;
        }
        if (q_7327.w_.get().is_nan()) {
            q_7327.w_.set(1.0);;
        }
        q_7327.p_.set((if (q_7327.k_.get() == 0.0) { q_7327.s_.get() } else { (if (q_7327.k_.get() == 5.0) { (q_7327.s_.get() - 26.0) } else { (if (q_7327.k_.get() == 2.0) { (q_7327.y_.get() - 6.0) } else { (if (q_7327.k_.get() == 4.0) { (q_7327.s_.get() - 67.0) } else { (if (q_7327.s_.get() >= 60.0) { (q_7327.s_.get() - 42.0) } else { (q_7327.s_.get() + 44.0) }) }) }) }) }));;
        q_7327.z_.set((if (q_7327.k_.get() == 2.0) { ((32.0 + (q_7327.n_.get() * 9.0)) + (i64f(m::round((q_7327.u_.get() * 3.0))) as f64)) } else { q_7327.v_.get() }));;
        q_7327.b_.set(((if ((q_7327.k_.get() == 1.0) && (q_7327.y_.get() < 40.0)) { 0 } else { (if (q_7327.k_.get() == 1.0) { 1 } else { 0 }) }) as f64));;
        q_7327.r3_.set((self.g_G_7133.r().nb_.r().get((((i32f((q_7327.y_.get() * 3.0)) & i32i(63)) * 256) + (i32f((q_7327.x_.get() * 3.0)) & i32i(255)))) - 0.5));;
        q_7327.r2_.set(self.g_G_7133.r().nb_.r().get((((i32f((q_7327.y_.get() * 2.0)) & i32i(63)) * 256) + (i32f((q_7327.x_.get() * 2.0)) & i32i(255)))));;
        q_7327.r1_.set((((q_7327.x_.get() * 0.95) + (q_7327.y_.get() * 0.6)) + (self.g_G_7133.r().nb_.r().get((((i32f((q_7327.y_.get() * 2.0)) & i32i(63)) * 256) + (i32f(q_7327.x_.get()) >> (1 & 31)))) * 2.0)));;
        {  let t9 = self.f_hsh_615_0(((((i32f(q_7327.x_.get()) >> (1 & 31)) as f64) * 5.3) + (((i32f((q_7327.y_.get() + (((i32f(q_7327.x_.get()) >> (1 & 31)) % 2) as f64))) >> (1 & 31)) as f64) * 11.9))); q_7327.hs_.set(t9); };
 });
        LP_7290 = self.g_G_7133.r().la_.get();
        D_7291 = { let t10 = self.g_G_7133.get(); let t11 = Ta::<f32>::new(8192.0); t10.D_.set(t11.clone()); t11 };
        DF_7292 = Ta::<f32>::new(8192.0);
        LK_7293 = LP_7290.clone().filter(|b0_: R<S17>, b1_: i64| -> bool { let mut q_7328: R<S17> = b0_;         return ((q_7328.k_.get() == 1.0) && (q_7328.y_.get() > 50.0));
 });
        y_5_10348 = 0;;
        'l9: while (y_5_10348 < 64) {
            x_6_10356 = 0;;
            'l10: while (x_6_10356 < 128) {
                i_5_10363 = ((y_5_10348 * 128) + x_6_10356);;
                a_5_10375 = 1000000000.0;;
                n_7278 = 0;;
                'l11: while (n_7278 < LP_7290.len()) {
                    u_3_10390 = LP_7290.get(n_7278);;
                    b_4_10368 = ((u_3_10390.y_.get() - (y_5_10348 as f64)) * 1.5);;
                    d_3_10398 = (u_3_10390.x_.get() - (x_6_10356 as f64));;
                    z_7281 = ((d_3_10398 * d_3_10398) + (b_4_10368 * b_4_10368));;
                    if (u_3_10390.k_.get() == 0.0) {
                        z_7281 = ((z_7281 * 4.0) + 5.0);;
                    } else {
                        if (u_3_10390.k_.get() == 4.0) {
                            z_7281 = ((z_7281 * 1.7) + 1.0);;
                        } else {
                            if (u_3_10390.k_.get() == 5.0) {
                                z_7281 = (((z_7281 * 5.0) + 6.0) + (u_3_10390.u_.get() * 60.0));;
                            }
                        }
                    }
                    if (z_7281 < a_5_10375) {
                        a_5_10375 = z_7281;;
                    }
                    n_7278 = n_7278 + 1;
                }
                D_7291.set(i_5_10363, (m::sqrt(a_5_10375) / (0.42 + ((0.max((y_5_10348 - 22)) as f64) / 42.0))));;
                a_6_10376 = 1000000000.0;;
                if (y_5_10348 > 49) {
                    n_2_10403 = 0;;
                    'l12: while (n_2_10403 < LK_7293.len()) {
                        d_4_10399 = (LK_7293.at(n_2_10403).x_.get() - (x_6_10356 as f64));;
                        b_5_10369 = (LK_7293.at(n_2_10403).y_.get() - (y_5_10348 as f64));;
                        z_3_10407 = ((d_4_10399 * d_4_10399) + ((b_5_10369 * b_5_10369) * 3.0));;
                        if (z_3_10407 < a_6_10376) {
                            a_6_10376 = z_3_10407;;
                        }
                        n_2_10403 = n_2_10403 + 1;
                    }
                }
                DF_7292.set(i_5_10363, m::sqrt(a_6_10376));;
                x_6_10356 = x_6_10356 + 1;
            }
            y_5_10348 = y_5_10348 + 1;
        }
        y_6_10349 = 0;;
        'l13: while (y_6_10349 < 64) {
            x_7_10357 = 0;;
            'l14: while (x_7_10357 < 128) {
                i_6_10364 = ((y_6_10349 * 128) + x_7_10357);;
                m_7279 = 0;;
                v_7280 = 0.5;;
                z_4_10408 = 1.0;;
                sn_7294 = 9.0;
                L0_7295 = 0.8;
                L1_7296 = 0.1;
                L2_7297 = 0.12;
                ed_7298 = self.f_edge_1108_0(x_7_10357);
                ft_7299 = self.f_foot_1109_0(x_7_10357);
                cw_7300 = self.f_coneW_1110(y_6_10349);
                so_7301 = self.f_shore_1107_0(x_7_10357);
                d_5_10400 = (((x_7_10357 as f64) + 0.5) - 82.0);;
                { let t18 = (self.g_G_7133.r().fl_.get()); let t19 = i_6_10364; let t20 = { let t15 = (self.g_G_7133.r().ic_.get()); let t16 = i_6_10364; let t17 = { let t12 = (self.g_G_7133.r().sl_.get()); let t13 = i_6_10364; let t14 = 9; t12.seti(t13, t14); t14 }; t15.seti(t16, t17); t17 }; t18.seti(t19, t20); };
                a_7_10377 = (if (x_7_10357 < 84) { ((25.0 + (2.0 * m::sin((((x_7_10357 as f64) * 0.06) + 0.4)))) + (1.1 * m::sin(((x_7_10357 as f64) * 0.17)))) } else { (26.0 - (2.0 * m::exp((-(m::sq((((x_7_10357 - 126) as f64) / 10.0))))))) });;
                if ((y_6_10349 as f64) >= a_7_10377) {
                    m_7279 = 1;;
                    v_7280 = (if (((y_6_10349 as f64) - a_7_10377) < 1.0) { 0.8 } else { (0.55 - (((y_6_10349 as f64) - a_7_10377) * 0.05)) });;
                    z_4_10408 = 0.95;;
                    sn_7294 = ((0.3 + (((y_6_10349 as f64) - a_7_10377) * 0.12)) + (0.2 * self.f_wnoise_616_1(((x_7_10357 as f64) * 0.3), y_6_10349)));;
                    L1_7296 = (if (((y_6_10349 as f64) - a_7_10377) < 1.0) { 0.75 } else { 0.18 });;
                    L2_7297 = (if (((y_6_10349 as f64) - a_7_10377) < 1.0) { 0.7 } else { 0.25 });;
                }
                b_6_10370 = ((((15.0 - 0.6) + (if ((d_5_10400 > (-3.4)) && (d_5_10400 < 3.8)) { 1.4 } else { 0.0 })) + (if (d_5_10400 > 3.8) { 1.3 } else { 0.0 })) + (if (d_5_10400 < -5.0) { 0.8 } else { 0.0 }));;
                if ((((y_6_10349 as f64) >= b_6_10370) && (y_6_10349 < 36)) && (m::abs(d_5_10400) < (cw_7300 + (0.8 * self.f_wnoise_616_1(((y_6_10349 as f64) * 0.6), (if (d_5_10400 > 0.0) { 1 } else { 6 })))))) {
                    m_7279 = 2;;
                    a_8_10378 = (d_5_10400 / cw_7300);;
                    u_4_10391 = (self.f_wnoise_616_0(((a_8_10378 * 7.0) + 20.0), (((y_6_10349 as f64) * 0.05) + 2.0)) - 0.5);;
                    v_7280 = (((0.62 - (a_8_10378 * 0.42)) + (u_4_10391 * 0.75)) - (if (((y_6_10349 as f64) < (15.0 + 1.6)) && (m::abs(d_5_10400) < 5.0)) { (-0.15) } else { 0.0 }));;
                    z_4_10408 = (0.8 - (((y_6_10349 - 14) as f64) * 0.014));;
                    sn_7294 = ((0.1 + (((y_6_10349 - 14) as f64) * 0.03)) + (0.35 * self.f_wnoise_616_0(((a_8_10378 * 9.0) + 3.0), ((y_6_10349 as f64) * 0.18))));;
                    L1_7296 = self.f_clamp_2_2(((0.55 - (a_8_10378 * 1.5)) + (u_4_10391 * 1.2)), 0.05, 1);;
                    L2_7297 = self.f_clamp_2_2(((0.1 + (a_8_10378 * 1.5)) + (u_4_10391 * 1.2)), 0.05, 1);;
                    if (a_8_10378 > 0.02) {
                        L1_7296 = (L1_7296 * 0.3);;
                    }
                    L0_7295 = self.f_clamp_2_2(((0.92 - (self.f_smooth01_150_2(a_8_10378, (-0.15), 0.2) * 0.42)) + (u_4_10391 * 0.3)), 0.3, 1);;
                }
                if (((y_6_10349 as f64) >= ((32.4 + (1.2 * self.f_wnoise_616_1(((x_7_10357 as f64) * 0.2), 5))) + (2.2 * self.f_smooth01_150_1(x_7_10357, 60, 20)))) && ((y_6_10349 as f64) < (if (x_7_10357 < 58) { so_7301 } else { ed_7298 }))) {
                    m_7279 = 3;;
                    a_9_10379 = self.f_wnoise_616_0(((x_7_10357 as f64) * 0.09), (((y_6_10349 as f64) * 0.42) + 3.0));;
                    v_7280 = (0.5 + ((a_9_10379 - 0.5) * 0.75));;
                    z_4_10408 = (0.62 - (((y_6_10349 - 32) as f64) * 0.016));;
                    sn_7294 = (0.28 + (0.6 * self.f_wnoise_616_0(((x_7_10357 as f64) * 0.2), (((y_6_10349 as f64) * 0.5) + 9.0))));;
                    L1_7296 = (0.18 + (0.7 * self.f_smooth01_150_2(a_9_10379, 0.5, 0.75)));;
                    L2_7297 = (0.2 + (0.5 * self.f_smooth01_150_2(a_9_10379, 0.45, 0.75)));;
                    if ((x_7_10357 > 57) && ((ed_7298 - (y_6_10349 as f64)) < 1.2)) {
                        v_7280 = 0.95;;
                        sn_7294 = 0.15;;
                        L1_7296 = 0.75;;
                        L2_7297 = 0.7;;
                    }
                    if (x_7_10357 < 48) {
                        v_7280 = ((v_7280 * 0.7) + 0.32);;
                        L0_7295 = 0.95;;
                    }
                    if (((so_7301 - (y_6_10349 as f64)) < 2.4) && (x_7_10357 < 60)) {
                        m_7279 = 6;;
                        v_7280 = 0.55;;
                    }
                }
                if (((x_7_10357 > 57) && ((y_6_10349 as f64) >= ed_7298)) && ((y_6_10349 as f64) < ft_7299)) {
                    n_4_10405 = self.f_wnoise_616_0((((x_7_10357 as f64) * 0.36) + ((y_6_10349 as f64) * 0.2)), ((((y_6_10349 as f64) * 0.55) - ((x_7_10357 as f64) * 0.1)) + 6.0));;
                    u_5_10392 = self.f_wnoise_616_0(((((x_7_10357 as f64) * 0.36) + ((y_6_10349 as f64) * 0.2)) - 0.5), ((((y_6_10349 as f64) * 0.55) - ((x_7_10357 as f64) * 0.1)) + 5.4));;
                    a_10_10380 = (self.f_clamp_2_3(((u_5_10392 - n_4_10405) * 1.6), (-0.3), 0.45) * (if (x_7_10357 > 101) { 0.25 } else { ((if (x_7_10357 > 82) { 0 } else { 1 }) as f64) }));;
                    m_7279 = 5;;
                    v_7280 = ((0.27 + (a_10_10380 * 0.75)) + (if (((y_6_10349 as f64) - ed_7298) < 1.2) { 0.25 } else { 0.0 }));;
                    z_4_10408 = 0.42;;
                    sn_7294 = (if (((y_6_10349 as f64) - ed_7298) < 1.6) { 0.3 } else { (if (a_10_10380 > 0.16) { 0.62 } else { 1.5 }) });;
                    L0_7295 = (0.5 + a_10_10380);;
                    L1_7296 = (if (a_10_10380 > 0.08) { 0.4 } else { 0.08 });;
                    L2_7297 = (if (a_10_10380 > 0.1) { 0.35 } else { 0.08 });;
                }
                if (((y_6_10349 as f64) >= (ed_7298 + 1.0)) && ((y_6_10349 as f64) < (ft_7299 + 1.0))) {
                    self.g_STEPS_7145.clone().for_each(|b0_: [f64; 3], b1_: i64| { let mut c_7329: [f64; 3] = b0_; let mut n_7330: i64 = b1_;         if ((((x_7_10357 as f64) < c_7329[0]) || ((x_7_10357 as f64) >= (c_7329[0] + c_7329[1]))) || ((y_6_10349 as f64) < (c_7329[2] + ((if ((c_7329[1] > 3.0) && ((x_7_10357 as f64) > ((c_7329[0] + c_7329[1]) - 2.0))) { 1 } else { 0 }) as f64)))) {
            return;
        }
        j_7285 = ((x_7_10357 as f64) - c_7329[0]);;
        b_7_10371 = ((y_6_10349 as f64) - c_7329[2]);;
        m_7279 = 5;;
        v_7280 = (if (b_7_10371 < 1.2) { 0.95 } else { (if (j_7285 == (c_7329[1] - 1.0)) { 0.22 } else { (if ((i32i(n_7330) & i32i(1)) != 0) { 0.7 } else { 0.58 }) }) });;
        z_4_10408 = 0.38;;
        sn_7294 = (if (b_7_10371 < 1.4) { 0.2 } else { 1.6 });;
        L0_7295 = (if (b_7_10371 < 1.2) { 1.0 } else { 0.72 });;
        L1_7296 = (if (b_7_10371 < 1.2) { 0.7 } else { (if (j_7285 == 0.0) { 0.45 } else { 0.12 }) });;
        L2_7297 = (if (b_7_10371 < 1.2) { 0.7 } else { (if (j_7285 == (c_7329[1] - 1.0)) { 0.35 } else { 0.14 }) });;
 });
                }
                a_11_10381 = (104.0 + (1.6 * m::sin(((y_6_10349 as f64) * 0.9))));;
                if ((((x_7_10357 as f64) > a_11_10381) && ((y_6_10349 as f64) > ((34.6 + (0.8 * m::sin(((x_7_10357 as f64) * 0.4)))) + (4.0 * self.f_smooth01_150_1(x_7_10357, 110, 103))))) && ((y_6_10349 as f64) < ((ed_7298 + 0.6) + (2.4 * self.f_wnoise_616_1(((x_7_10357 as f64) * 0.55), 21))))) {
                    m_7279 = 4;;
                    u_6_10393 = self.f_wnoise_616_0(((x_7_10357 as f64) * 0.16), (((y_6_10349 as f64) * 0.4) + 2.0));;
                    v_7280 = (0.35 + (u_6_10393 * 0.55));;
                    z_4_10408 = 0.4;;
                    sn_7294 = (0.24 + (0.5 * self.f_wnoise_616_0(((x_7_10357 as f64) * 0.18), ((y_6_10349 as f64) * 0.4))));;
                    L0_7295 = (0.55 + (0.4 * u_6_10393));;
                    L1_7296 = (0.2 + (0.5 * u_6_10393));;
                    L2_7297 = (0.2 + (0.6 * u_6_10393));;
                    if ((y_6_10349 as f64) >= ed_7298) {
                        v_7280 = 0.3;;
                        sn_7294 = 2.0;;
                    }
                }
                if (((y_6_10349 as f64) >= ft_7299) && (x_7_10357 > 57)) {
                    a_12_10382 = self.f_wnoise_616_0((((x_7_10357 as f64) * 0.1) + 7.0), ((y_6_10349 as f64) * 0.3));;
                    m_7279 = 3;;
                    v_7280 = (0.5 + ((a_12_10382 - 0.5) * 0.62));;
                    if (((y_6_10349 as f64) - ft_7299) < 1.2) {
                        v_7280 = (v_7280 - 0.2);;
                    }
                    L0_7295 = (0.62 + (0.3 * self.f_smooth01_150_2(a_12_10382, 0.35, 0.65)));;
                    z_4_10408 = (0.3 - (((y_6_10349 - 50) as f64) * 0.014));;
                    sn_7294 = (0.3 + (0.5 * self.f_wnoise_616_0(((x_7_10357 as f64) * 0.14), (((y_6_10349 as f64) * 0.33) + 2.0))));;
                    L1_7296 = (0.2 + (0.55 * self.f_smooth01_150_2(a_12_10382, 0.42, 0.62)));;
                    L2_7297 = (0.2 + (0.5 * self.f_smooth01_150_2(a_12_10382, 0.4, 0.62)));;
                    if ((x_7_10357 > 98) && ((y_6_10349 as f64) > ((58.8 + (1.6 * m::sin(((x_7_10357 as f64) * 0.35)))) - (((x_7_10357 - 100) as f64) * 0.09)))) {
                        m_7279 = 4;;
                        v_7280 = (0.36 + (0.5 * self.f_wnoise_616_0(((x_7_10357 as f64) * 0.35), ((y_6_10349 as f64) * 0.5))));;
                        L0_7295 = 0.8;;
                    }
                }
                if ((((y_6_10349 as f64) >= so_7301) && (x_7_10357 < 74)) && ((x_7_10357 < 58) || ((((y_6_10349 as f64) > (ft_7299 + 1.5)) && !(self.g_G_7133.r().lv_.r().geti(i_6_10364) != 0)) && (x_7_10357 < 62)))) {
                    m_7279 = 7;;
                    v_7280 = 0.5;;
                    z_4_10408 = (0.42 - (((y_6_10349 - 50) as f64) * 0.02));;
                    sn_7294 = 9.0;;
                    u_7_10394 = DF_7292.get(i_6_10364);;
                    { let t21 = (self.g_G_7133.r().ic_.get()); let t22 = i_6_10364; let t23 = self.f_clamp_2_2(((((1.2 - (u_7_10394 / 40.0)) + (0.9 * (self.f_wnoise_616_0((((x_7_10357 as f64) * 0.09) + ((y_6_10349 as f64) * 0.12)), ((y_6_10349 as f64) * 0.42)) - 0.5))) + (0.12 * m::sin(((y_6_10349 as f64) * 1.9)))) + (0.4 * self.f_smooth01_150_1((x_7_10357 - 24).abs(), 10, 3))), 0.1, 3); t21.set(t22, t23); };
                    { let t24 = (self.g_G_7133.r().ph_.get()); let t25 = i_6_10364; let t26 = (i32i(i64f(m::floor(((((x_7_10357 as f64) * 0.5) + ((y_6_10349 * 5) as f64)) + (self.f_wnoise_616_1(((x_7_10357 as f64) * 0.2), y_6_10349) * 6.0))))) & i32i(31)); t24.seti(t25, t26); };
                    L0_7295 = (0.62 + (if (((y_6_10349 as f64) - so_7301) < 1.2) { 0.3 } else { 0.0 }));;
                    L1_7296 = self.f_clamp_2_2((1.0 - (((x_7_10357 - 46).abs() as f64) / 12.0)), 0.25, 1);;
                    L2_7297 = 0.35;;
                    { let t27 = (self.g_G_7133.r().rf_.get()); let t28 = i_6_10364; let t29 = self.f_clamp_2_0(((m::exp(((-u_7_10394) / 9.0)) * 1.15) + ((0.8 * m::exp((((-((x_7_10357 - 26).abs())) as f64) / 4.5))) * m::exp(((-((y_6_10349 as f64) - so_7301)) / 7.0)))), 0, 1); t27.set(t28, t29); };
                }
                a_13_10383 = self.f_archIn_1113_0(x_7_10357, y_6_10349);;
                if (a_13_10383 != 0) {
                    m_7279 = 5;;
                    u_8_10395 = self.f_wnoise_616_0(((x_7_10357 as f64) * 0.3), (((y_6_10349 as f64) * 0.22) + 5.0));;
                    v_7280 = (if (a_13_10383 == 2) { 0.98 } else { (if (a_13_10383 == 3) { 0.18 } else { ((0.46 + ((u_8_10395 - 0.5) * 0.8)) - (if (x_7_10357 > 32) { 0.1 } else { 0.0 })) }) });;
                    z_4_10408 = 0.2;;
                    sn_7294 = (if (a_13_10383 == 2) { (0.2 + (0.15 * u_8_10395)) } else { 1.4 });;
                    L0_7295 = (if (a_13_10383 == 2) { 1.0 } else { (if (a_13_10383 == 3) { 0.35 } else { (0.75 - (if (x_7_10357 > 32) { 0.2 } else { 0.0 })) }) });;
                    L1_7296 = (if (a_13_10383 == 2) { 0.9 } else { (if (x_7_10357 > 34) { 0.55 } else { 0.12 }) });;
                    L2_7297 = (if (a_13_10383 == 2) { 0.8 } else { (if (x_7_10357 > 34) { 0.5 } else { 0.1 }) });;
                    self.g_G_7133.r().rf_.r().seti(i_6_10364, (if (a_13_10383 == 3) { 1 } else { 0 }));;
                }
                (Arr::<[f64; 4]>::of(vec![[109.0, 56.6, 4.6, 3.4], [121.0, 58.8, 5.4, 4.4], [61.0, 50.4, 3.0, 2.2], [48.0, 48.8, 2.6, 1.7], [6.0, 49.8, 3.8, 2.4], [103.0, 52.4, 2.6, 1.7]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut q_7331: [f64; 4] = b0_;         let mut a_7332: f64 = f64::NAN;
        let mut b_7333: f64 = f64::NAN;
        a_7332 = (((x_7_10357 as f64) - q_7331[0]) / q_7331[2]);
        b_7333 = (((y_6_10349 as f64) - q_7331[1]) / q_7331[3]);
        b_7333 = (b_7333 + ((0.22 * m::abs(a_7332)) * (self.f_hsh_615_0(q_7331[0]) - 0.2)));;
        if ((((m::abs(a_7332) * 0.45) + m::max((m::abs(a_7332) * 0.55), m::abs(b_7333))) < 0.98) && (b_7333 < 0.6)) {
            m_7279 = 5;;
            v_7280 = (if (b_7333 < (-0.35)) { 0.94 } else { ((0.62 - (b_7333 * 0.35)) - (a_7332 * 0.26)) });;
            sn_7294 = (if (b_7333 < (-0.15)) { 0.25 } else { 1.2 });;
            z_4_10408 = 0.22;;
            L0_7295 = (if (b_7333 < (-0.35)) { 1.0 } else { 0.7 });;
            L1_7296 = (if ((a_7332 < (-0.15)) || (b_7333 < (-0.5))) { 0.8 } else { 0.08 });;
            L2_7297 = (if ((a_7332 > 0.2) || (b_7333 < (-0.5))) { 0.75 } else { 0.1 });;
            { let t33 = (self.g_G_7133.r().fl_.get()); let t34 = i_6_10364; let t35 = { let t30 = (self.g_G_7133.r().ic_.get()); let t31 = i_6_10364; let t32 = 9; t30.seti(t31, t32); t32 }; t33.seti(t34, t35); };
            self.g_G_7133.r().rf_.r().seti(i_6_10364, 0);;
        }
 });
                if ((m_7279 == 3) || (m_7279 == 6)) {
                    (Arr::<[f64; 5]>::of(vec![[52.0, 46.0, 5.0, 0.9, 0.5], [68.0, 46.5, 5.0, 1.0, 0.6], [112.0, 61.0, 6.0, 1.4, 0.5], [118.0, 53.0, 6.0, 1.1, 0.35], [8.0, 45.5, 5.0, 0.9, 0.6]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut q_7334: [f64; 5] = b0_;         let mut a_7335: f64 = f64::NAN;
        let mut b_7336: f64 = f64::NAN;
        let mut a_2_10434: f64 = f64::NAN;
        a_7335 = (((x_7_10357 as f64) - q_7334[0]) / q_7334[2]);
        b_7336 = (((y_6_10349 as f64) - q_7334[1]) / q_7334[3]);
        a_2_10434 = (((a_7335 * a_7335) + (b_7336 * b_7336)) + ((self.f_wnoise_616_1(((x_7_10357 as f64) * 0.4), y_6_10349) - 0.5) * 0.3));;
        if (a_2_10434 < 1.5) {
            self.g_G_7133.r().fl_.r().set(i_6_10364, m::min(self.g_G_7133.r().fl_.r().get(i_6_10364), (q_7334[4] + (a_2_10434 * 0.4))));;
            self.g_G_7133.r().ph_.r().seti(i_6_10364, (i32i((x_7_10357 + (y_6_10349 * 5))) & i32i(31)));;
        }
 });
                }
                a_14_10384 = (D_7291.get(i_6_10364) + ((self.f_wnoise_616_0(((x_7_10357 as f64) * 0.35), ((y_6_10349 as f64) * 0.5)) - 0.5) * 3.4));;
                if (((((y_6_10349 > 31) && (a_14_10384 < 5.5)) && (m_7279 != 0)) && (m_7279 != 5)) && (m_7279 != 7)) {
                    self.g_G_7133.r().sl_.r().seti(i_6_10364, 8);;
                    sn_7294 = 9.0;;
                    self.g_G_7133.r().fl_.r().seti(i_6_10364, 9);;
                    if (a_14_10384 < 3.0) {
                        m_7279 = 8;;
                        v_7280 = ((0.55 - (a_14_10384 * 0.1)) + ((self.f_wnoise_616_0(((x_7_10357 as f64) * 0.4), ((y_6_10349 as f64) * 0.6)) - 0.5) * 0.5));;
                        L1_7296 = { let a_ = 0.15; L2_7297 = a_; a_ };;
                    }
                } else {
                    if ((y_6_10349 > 31) && (a_14_10384 < 8.5)) {
                        sn_7294 = (sn_7294 + 0.35);;
                    }
                }
                if ((m_7279 == 2) && (D_7291.get(i_6_10364) < 7.0)) {
                    sn_7294 = 9.0;;
                }
                if ((m_7279 == 5) && (D_7291.get(i_6_10364) < 7.0)) {
                    sn_7294 = 9.0;;
                }
                v_7280 = (v_7280 + ((self.f_bayer_32(x_7_10357, y_6_10349) - 0.5) * (if (((m_7279 == 1) || (m_7279 == 5)) || (m_7279 == 3)) { 0.02 } else { 0.08 })));;
                self.g_G_7133.r().m_.r().seti(i_6_10364, m_7279);;
                { let t36 = (self.g_G_7133.r().sh_.get()); let t37 = i_6_10364; let t38 = self.f_clamp_2_1(i64f(m::floor((v_7280 * 5.0))), 0, 4); t36.seti(t37, t38); };
                self.g_G_7133.r().z_.r().set(i_6_10364, (if (m_7279 != 0) { z_4_10408 } else { 1.0 }));;
                self.g_G_7133.r().sn_.r().set(i_6_10364, sn_7294);;
                self.g_G_7133.r().L_.r().at(0).set(i_6_10364, L0_7295);;
                { let t39 = (self.g_G_7133.r().L_.r().get(1)); let t40 = i_6_10364; let t41 = self.f_clamp_2_4(L1_7296, 0, 1.1); t39.set(t40, t41); };
                { let t42 = (self.g_G_7133.r().L_.r().get(2)); let t43 = i_6_10364; let t44 = self.f_clamp_2_4(L2_7297, 0, 1.1); t42.set(t43, t44); };
                if (((self.g_G_7133.r().sl_.r().get(i_6_10364) > 8.5) && (m_7279 != 0)) && (m_7279 != 7)) {
                    self.g_G_7133.r().sl_.r().set(i_6_10364, (if (sn_7294 < 2.0) { sn_7294 } else { 9.0 }));;
                }
                a_15_10385 = self.f_hsh_615_0(((((i32i(x_7_10357) >> (1 & 31)) as f64) * 7.1) + (((i32i(y_6_10349) >> (1 & 31)) as f64) * 13.3)));;
                { let t45 = (self.g_G_7133.r().ha_.get()); let t46 = i_6_10364; let t47 = (if (((m_7279 > 1) && (m_7279 != 7)) && (sn_7294 < 2.0)) { ((if (m_7279 == 5) { (0.3 + (sn_7294 * 0.6)) } else { ((0.12 + (0.8 * self.f_wfbm_617(((x_7_10357 as f64) * 0.17), ((y_6_10349 as f64) * 0.5)))) + (0.42 * a_15_10385)) }) + (if (m_7279 == 2) { 0.2 } else { 0.0 })) } else { 9.0 }); t45.set(t46, t47); };
                d_6_10401 = D_7291.get(i_6_10364);;
                { let t48 = (self.g_G_7133.r().gl_.get()); let t49 = i_6_10364; let t50 = (if ((y_6_10349 < 13) || (m_7279 == 7)) { 0.0 } else { (self.f_clamp_2_0(((0.85 * m::exp(((-d_6_10401) / 3.6))) + (0.42 * m::exp(((-d_6_10401) / 12.0)))), 0, 1) * (if (m_7279 == 1) { 0.25 } else { 1.0 })) }); t48.set(t49, t50); };
                if (tr(self.g_G_7133.r().rf_.r().get(i_6_10364)) && (m_7279 == 5)) {
                    { let t51 = (self.g_G_7133.r().gl_.get()); let t52 = i_6_10364; let t53 = m::max(self.g_G_7133.r().gl_.r().get(i_6_10364), (0.75 * self.f_smooth01_150_1(y_6_10349, 30, 44))); t51.set(t52, t53); };
                }
                if (((m_7279 == 3) || (m_7279 == 8)) && (y_6_10349 > 33)) {
                    a_16_10386 = self.g_G_7133.r().pc_.r().get((((i32i((y_6_10349 * 2)) & i32i(63)) * 256) + x_7_10357));;
                    self.g_G_7133.r().ck_.r().seti(i_6_10364, (if (((a_16_10386 < 0.9) && (D_7291.get(i_6_10364) < 9.0)) && (x_7_10357 > 40)) { 1 } else { 0 }));;
                }
                { let t54 = (self.g_G_7133.r().vl_.get()); let t55 = i_6_10364; let t56 = (self.f_clamp_2_0(((1.05 * m::exp(((-D_7291.get(i_6_10364)) / 13.0))) + ((if (m_7279 == 7) { 0.5 } else { 0.25 }) * self.f_smooth01_150_1(y_6_10349, 30, 50))), 0, 1) * self.f_smooth01_150_1(y_6_10349, 20, 34)); t54.set(t55, t56); };
                x_7_10357 = x_7_10357 + 1;
            }
            y_6_10349 = y_6_10349 + 1;
        }
        y_7_10350 = 34;;
        'l15: while (y_7_10350 < 62) {
            x_8_10358 = 64;;
            'l16: while (x_8_10358 < 124) {
                'c16: {
                    i_7_10365 = ((y_7_10350 * 128) + x_8_10358);;
                    if (self.g_G_7133.r().m_.r().geti(i_7_10365) == 7) {
                        break 'c16;
                    }
                    d_7_10402 = m::sqrt(((((x_8_10358 - 94) * (x_8_10358 - 94)) as f64) + ((((y_7_10350 - 46) * (y_7_10350 - 46)) as f64) * 2.2)));;
                    { let t57 = (self.g_G_7133.r().gl_.get()); let t58 = i_7_10365; let t59 = self.f_clamp_2_0((self.g_G_7133.r().gl_.r().get(i_7_10365) + (0.4 * m::exp(((-d_7_10402) / 13.0)))), 0, 1); t57.set(t58, t59); };
                }
                x_8_10358 = x_8_10358 + 1;
            }
            y_7_10350 = y_7_10350 + 1;
        }
        self.f_trees_1126();
        way_7302 = Arr::<[f64; 2]>::of(vec![[84.0, 34.0], [79.5, 36.5], [77.5, 38.5], [79.5, 41.0], [76.5, 45.0], [79.0, 50.0]]);
        s_7303 = 0.0;
        way_7302.clone().for_each(|b0_: [f64; 2], b1_: i64| { let mut a_7337: [f64; 2] = b0_; let mut n_7338: i64 = b1_;         let mut b_7339: [f64; 2] = <[f64; 2]>::u();
        let mut L_7340: f64 = f64::NAN;
        let mut t_7341: i64 = 0;
        if !(n_7338 != 0) {
            return;
        }
        b_7339 = way_7302.get((n_7338 - 1));
        L_7340 = (m::abs((a_7337[0] - b_7339[0])) + m::abs((a_7337[1] - b_7339[1])));
        t_7341 = 0;;
        'l17: while ((t_7341 as f64) < (L_7340 * 2.0)) {
            u_9_10396 = (((t_7341 as f64) / L_7340) / 2.0);;
            x_9_10359 = (b_7339[0] + ((a_7337[0] - b_7339[0]) * u_9_10396));;
            y_8_10351 = (b_7339[1] + ((a_7337[1] - b_7339[1]) * u_9_10396));;
            j_3_10421 = 0;;
            'l18: while (j_3_10421 < (3 + (if (n_7338 > 1) { 1 } else { 0 }))) {
                z_5_10409 = ((((i64f(m::floor(y_8_10351)) * 128) + i64f(m::floor(x_9_10359))) - 1) + j_3_10421);;
                if (!(self.g_G_7133.r().lv_.r().geti(z_5_10409) != 0) && !(self.g_G_7133.r().bo_.get()).any(|b0_: R<S20>, b1_: i64| -> bool { let mut q_7342: R<S20> = b0_;         return (q_7342.i_.get() == (z_5_10409 as f64));
 })) {
                    let _ = self.g_G_7133.r().bo_.r().push(R::new(S20 { i_: Cell::new((z_5_10409 as f64)), s_: Cell::new(((s_7303 + (u_9_10396 * L_7340)) + (if (j_3_10421 == 1) { 0.0 } else { 1.2 }))), e_: Cell::new(((if ((j_3_10421 == 0) || (j_3_10421 == (2 + (if (n_7338 > 1) { 1 } else { 0 })))) { 0 } else { 1 }) as f64)) }));
                }
                j_3_10421 = j_3_10421 + 1;
            }
            t_7341 = t_7341 + 1;
        }
        s_7303 = (s_7303 + L_7340);;
 });
    }

    fn f_ease__1130_0(&self, w_7363: &R<S9>, n_7364: Sym, dt_7365: f64, T_7366: i64) {
        let mut z_7367: Sym = Sym(0);
        let mut t_7368: f64 = f64::NAN;
        let mut i_7369: f64 = f64::NAN;
        if (w_7363.dg(n_7364) >= 1.0) {
            return;
        }
        t_7368 = m::min(1.0, (w_7363.dg(n_7364) + (dt_7365 / (T_7366 as f64))));
        i_7369 = ((1.0 - t_7368) / (1.0 - w_7363.dg(n_7364)));
        let t0 = w_7363.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(137), Sym(136), Sym(135), Sym(132), Sym(138), Sym(131), Sym(139), Sym(130)]) {
            let on_ = match k_ { _ => !t0.dg(k_).is_nan() };
            if !on_ { continue; }
            z_7367 = k_;
                { let t1 = z_7367; let t2 = w_7363.dg(t1); let t3 = (t2 * i_7369); w_7363.ds(t1, t3);  };
        }
        w_7363.ds(n_7364, t_7368);;
    }

    fn f_ease__1130_1(&self, w_7363: &Arr<f64>, n_7364: f64, dt_7365: f64, T_7366: i64) {
        let mut z_7367: i64 = 0;
        let mut t_7368: f64 = f64::NAN;
        let mut i_7369: f64 = f64::NAN;
        if (w_7363.getf(n_7364) >= 1.0) {
            return;
        }
        t_7368 = m::min(1.0, (w_7363.getf(n_7364) + (dt_7365 / (T_7366 as f64))));
        i_7369 = ((1.0 - t_7368) / (1.0 - w_7363.getf(n_7364)));
        let t0 = w_7363.clone();
        'l1: for i_ in 0..t0.len() {
            z_7367 = i_;
                { let t1 = z_7367; let t2 = w_7363.get(t1); let t3 = (t2 * i_7369); w_7363.set(t1, t3);  };
        }
        w_7363.setf(n_7364, t_7368);;
    }

    fn f_state_1132(&self, k_7373: &R<S6>, s_7374: &R<S3>, o_7375: &R<S0>) -> Sym {
        let mut sc_7376: Sym = Sym(0);
        let mut n_7377: f64 = f64::NAN;
        let mut i_7378: i64 = 0;
        let mut j_7379: i64 = 0;
        let mut w_7380: Sym = Sym(0);
        let mut q_7381: Sym = Sym(0);
        let mut dt_7382: f64 = f64::NAN;
        let mut a_7383: Arr<f64> = <Arr<f64>>::u();
        let mut b_7384: [f64; 3] = <[f64; 3]>::u();
        let mut t_7385: f64 = f64::NAN;
        let mut v_7386: f64 = f64::NAN;
        let mut w_3_10453: Sym = Sym(0);
        let mut q_3_10455: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut t_3_10458: f64 = f64::NAN;
        let mut t_4_10459: i64 = 0;
        let mut j_2_10460: i64 = 0;
        sc_7376 = (if (o_7375.page_.get().some() && (self.g_NUM_7129.dg(o_7375.page_.get())).some()) { o_7375.page_.get() } else { (if (o_7375.wx_.get() == Sym(134)) { Sym(134) } else { (if (o_7375.wx_.get() == Sym(132)) { Sym(132) } else { (if (o_7375.wx_.get() == Sym(131)) { Sym(131) } else { (if (o_7375.wx_.get() == Sym(130)) { Sym(130) } else { (if (o_7375.wind_.get() > 22.0) { Sym(135) } else { Sym(133) }) }) }) }) }) });
        n_7377 = { let t0 = ({ let t1: f64 = 0.0; let t2: f64 = 1.0; let t3: f64 = 2.0; R::new(S23 { d: [Cell::new(t1), Cell::new(t2), Cell::new(t3)], x: Default::default() }) }).dg(o_7375.tod_.get()); if tr(t0) { t0 } else { 0.0 } };
        dt_7382 = k_7373.dt_.get();
        if !s_7374.wt_.get().some() {
            s_7374.first_.set(true);;
            s_7374.wt_.set(R::new(S9 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), ord: Ord_::of(vec![]) }));;
            self.g_WX_7127.clone().for_each(|b0_: Sym, b1_: i64| { let mut w_7387: Sym = b0_;         s_7374.wt_.r().ds(w_7387, 0.0);;
 });
            s_7374.wt_.r().ds(sc_7376, 1.0);;
            s_7374.hw_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0]));;
            s_7374.hw_.r().setf(n_7377, 1.0);;
            s_7374.g_.set(<NMap<f64>>::of());;
            s_7374.sc_.set(sc_7376);;
            s_7374.hr_.set(n_7377);;
            s_7374.ka_.set(99.0);;
            s_7374.kh_.set(99.0);;
            s_7374.gt_.set(0.3);;
            s_7374.lf_.set(0.0);;
            s_7374.ft_.set(0.0);;
            s_7374.wp_.set(0.0);;
            s_7374.dd_.set(0.0);;
            s_7374.sd_.set(0.0);;
            s_7374.pp_.set(0.0);;
            s_7374.et_.set(0.0);;
        }
        if (s_7374.sc_.get() != sc_7376) {
            if ((((sc_7376 == Sym(133)) || (sc_7376 == Sym(136))) && tr(({ let t4: f64 = 1.0; let t5: f64 = 1.0; R::new(S24 { d: [Cell::new(t4), Cell::new(t5)], x: Default::default() }) }).dg(s_7374.sc_.get()))) && (s_7374.ka_.get() > 6.0)) {
                s_7374.bow_.set(0.0);;
            } else {
                if ((sc_7376 != Sym(133)) && (sc_7376 != Sym(136))) {
                    s_7374.bow_.set(f64::NAN);;
                }
            }
            s_7374.sc_.set(sc_7376);;
            s_7374.ka_.set(0.0);;
        }
        if !same(s_7374.hr_.get(), n_7377) {
            s_7374.hr_.set(n_7377);;
            s_7374.kh_.set(0.0);;
        }
        {  let t6 = s_7374.ka_.get(); let t7 = (t6 + dt_7382); s_7374.ka_.set(t7);  };
        {  let t8 = s_7374.kh_.get(); let t9 = (t8 + dt_7382); s_7374.kh_.set(t9);  };
        self.f_ease__1130_0(&s_7374.wt_.get(), sc_7376, dt_7382, 10);
        self.f_ease__1130_1(&s_7374.hw_.get(), n_7377, dt_7382, 12);
        self.g_HWT_7152.set(s_7374.hw_.get());;
        self.g_KEYS_7130.clone().for_each(|b0_: Sym, b1_: i64| { let mut q_7388: Sym = b0_;         let mut v_7389: f64 = f64::NAN;
        v_7389 = 0.0;
        let t10 = s_7374.wt_.get();
        'l1: for k_ in t10.ord.keys(&[Sym(137), Sym(136), Sym(135), Sym(132), Sym(138), Sym(131), Sym(139), Sym(130)]) {
            let on_ = match k_ { _ => !t10.dg(k_).is_nan() };
            if !on_ { continue; }
            w_7380 = k_;
                v_7389 = (v_7389 + ({ let t11 = self.g_NUM_7129.dg(w_7380).dg(q_7388); if tr(t11) { t11 } else { 0.0 } } * s_7374.wt_.r().dg(w_7380)));;
        }
        self.g_P_7149.ds(q_7388, v_7389);;
 });
        let t12 = self.g_UP_7156.clone();
        'l2: for k_ in t12.ord.keys(&[Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(140), Sym(141), Sym(142), Sym(120), Sym(148)]) {
            let on_ = match k_ { _ => !t12.dg(k_).is_nan() };
            if !on_ { continue; }
            q_7381 = k_;
                v_7386 = s_7374.g_.r().get((q_7381.0 as f64));
                t_7385 = { let t13 = self.g_NUM_7129.dg(sc_7376).dg(q_7381); if tr(t13) { t13 } else { 0.0 } };;
                if v_7386.is_nan() {
                    v_7386 = t_7385;;
                } else {
                    if ((s_7374.ka_.get() > ((if ((((q_7381 == Sym(140)) || (q_7381 == Sym(141))) || (q_7381 == Sym(120))) || (q_7381 == Sym(142))) { 2 } else { 4 }) as f64)) || ((v_7386 > t_7385) && (s_7374.ka_.get() > 2.0))) {
                        v_7386 = (if (v_7386 < t_7385) { m::min(t_7385, (v_7386 + (dt_7382 / self.g_UP_7156.dg(q_7381)))) } else { m::max(t_7385, (v_7386 - (dt_7382 / self.g_UP_7156.dg(q_7381)))) });;
                    }
                }
                { let t14 = s_7374.g_.get(); let t15 = q_7381; let t16 = { let t17 = q_7381; let t18 = v_7386; self.g_P_7149.ds(t17, t18); t18 }; t14.set((t15.0 as f64), t16); };
        }
        {  let t19 = s_7374.gt_.get(); let t20 = (t19 + (dt_7382 / (6.5 - (2.0 * self.g_P_7149.d[0].get())))); s_7374.gt_.set(t20);  };
        {  let t21 = s_7374.lf_.get(); let t22 = (t21 + (dt_7382 * self.g_P_7149.d[1].get())); s_7374.lf_.set(t22);  };
        {  let t23 = s_7374.ft_.get(); let t24 = (t23 + (dt_7382 * (2.0 + (3.6 * self.g_P_7149.d[1].get())))); s_7374.ft_.set(t24);  };
        s_7374.sf_.set(({ let t25 = s_7374.sf_.get(); if tr(t25) { t25 } else { 0.0 } } + (dt_7382 * 11.0)));;
        {  let t26 = s_7374.wp_.get(); let t27 = (t26 + (dt_7382 * ((3.0 + (9.0 * self.g_P_7149.d[0].get())) + (3.0 * self.g_P_7149.d[2].get())))); s_7374.wp_.set(t27);  };
        {  let t28 = s_7374.dd_.get(); let t29 = (t28 + (dt_7382 * ((1.0 + (9.0 * self.g_P_7149.d[0].get())) + (1.6 * self.g_P_7149.d[3].get())))); s_7374.dd_.set(t29);  };
        {  let t30 = s_7374.sd_.get(); let t31 = (t30 + (dt_7382 * 6.5)); s_7374.sd_.set(t31);  };
        {  let t32 = s_7374.et_.get(); let t33 = (t32 + dt_7382); s_7374.et_.set(t33);  };
        {  let t34 = s_7374.pp_.get(); let t35 = (t34 + (dt_7382 * ((0.05 + (0.05 * self.g_P_7149.d[0].get())) + (0.03 * self.g_P_7149.d[4].get())))); s_7374.pp_.set(t35);  };
        self.g_CUR_7151.set(Arr::<Arr<f64>>::of(vec![]));;
        j_7379 = 0;;
        'l3: while (j_7379 < 8) {
            let _ = self.g_CUR_7151.r().push(Arr::<f64>::of(vec![0.0, 0.0, 0.0]));
            j_7379 = j_7379 + 1;
        }
        self.g_SK_7150.set(Arr::<Arr<Arr<f64>>>::of(vec![<Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u()]));;
        i_7378 = 0;;
        'l4: while (i_7378 < 3) {
            'c4: {
                if (s_7374.hw_.r().get(i_7378) < 0.001) {
                    break 'c4;
                }
                q_3_10455 = { let t36 = self.g_SK_7150.get(); let t37 = i_7378; let t38 = Arr::<Arr<f64>>::of(vec![]); t36.set(t37, t38.clone()); t38 };;
                j_2_10460 = 0;;
                'l5: while (j_2_10460 < 8) {
                    a_7383 = { let t39 = j_2_10460; let t40 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]); q_3_10455.set(t39, t40.clone()); t40 };;
                    let t41 = s_7374.wt_.get();
                    'l6: for k_ in t41.ord.keys(&[Sym(137), Sym(136), Sym(135), Sym(132), Sym(138), Sym(131), Sym(139), Sym(130)]) {
                        let on_ = match k_ { _ => !t41.dg(k_).is_nan() };
                        if !on_ { continue; }
                        w_3_10453 = k_;
                            if (s_7374.wt_.r().dg(w_3_10453) > 0.001) {
                                b_7384 = self.g_LT_7131.dg(w_3_10453).at(i_7378).get(j_2_10460);;
                                t_3_10458 = s_7374.wt_.r().dg(w_3_10453);;
                                {  let t42 = a_7383.get(0); let t43 = (t42 + (b_7384[0] * t_3_10458)); a_7383.set(0, t43);  };
                                {  let t44 = a_7383.get(1); let t45 = (t44 + (b_7384[1] * t_3_10458)); a_7383.set(1, t45);  };
                                {  let t46 = a_7383.get(2); let t47 = (t46 + (b_7384[2] * t_3_10458)); a_7383.set(2, t47);  };
                            }
                    }
                    t_4_10459 = 0;;
                    'l7: while (t_4_10459 < 3) {
                        { let t48 = (self.g_CUR_7151.r().get(j_2_10460)); let t49 = t_4_10459; let t50 = t48.get(t49); let t51 = (t50 + (a_7383.get(t_4_10459) * s_7374.hw_.r().get(i_7378))); t48.set(t49, t51);  };
                        t_4_10459 = t_4_10459 + 1;
                    }
                    j_2_10460 = j_2_10460 + 1;
                }
            }
            i_7378 = i_7378 + 1;
        }
        self.g_P_7149.d[5].set((1.0 - s_7374.hw_.r().get(0)));;
        self.g_P_7149.d[6].set((s_7374.hw_.r().get(0) * s_7374.wt_.r().d[0].get()));;
        self.g_BR_7153.set((0.94 + (0.06 * m::sin((k_7373.t_.get() * 0.9)))));;
        return sc_7376;
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8028: i64 = 0;
        let mut y_2_8029: i64 = 0;
        let mut c_2_8030: Arr<f64> = <Arr<f64>>::u();
        x_2_8028 = x_367;;
        y_2_8029 = y_368;;
        if (((((x_2_8028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8030 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8029 * 128) + x_2_8028) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8030.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8030.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8030.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8030.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8030.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8030.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_bl3_618_0(&self, j_4057: i64, c_4058: &Arr<f64>, a_4059: f64) {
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
        let mut col_2_9452: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9452 = self.f_C_1(&col_4314);;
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
                    self.f_bl3_618_0((((y_4317 * 128) + x_4316) * 3), &col_2_9452, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
                }
                x_4316 = x_4316 + 1;
            }
            y_4317 = y_4317 + 1;
        }
    }

    fn f_puff_659_1(&self, cx_4311: i64, cy_4312: f64, r_4313: i64, col_4314: &Arr<f64>, a_4315: f64) {
        let mut x_4316: i64 = 0;
        let mut y_4317: i64 = 0;
        let mut d_4318: f64 = f64::NAN;
        let mut x0_4319: i64 = 0;
        let mut x1_4320: i64 = 0;
        let mut y1_4321: f64 = f64::NAN;
        let mut q_4322: f64 = f64::NAN;
        let mut col_2_9452: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9452 = self.f_C_1(&col_4314);;
        x0_4319 = 0.max((cx_4311 - r_4313));
        x1_4320 = (128 - 1).min((cx_4311 + r_4313));
        y1_4321 = m::min(((64 - 1) as f64), (cy_4312 + (r_4313 as f64)));
        q_4322 = ((1.0 / (r_4313 as f64)) / (r_4313 as f64));
        y_4317 = 0.max(i64f(m::floor((cy_4312 - (r_4313 as f64)))));;
        'l1: while ((y_4317 as f64) <= y1_4321) {
            x_4316 = x0_4319;;
            'l2: while (x_4316 <= x1_4320) {
                d_4318 = (((((x_4316 - cx_4311) * (x_4316 - cx_4311)) as f64) + (((y_4317 as f64) - cy_4312) * ((y_4317 as f64) - cy_4312))) * q_4322);;
                if (d_4318 < 1.0) {
                    self.f_bl3_618_0((((y_4317 * 128) + x_4316) * 3), &col_2_9452, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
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

    fn f_m1_619_1(&self, v_4060: f64, n_4061: i64) -> f64 {
        let mut v_2_9356: f64 = f64::NAN;
        v_2_9356 = (v_4060 % (n_4061 as f64));;
        return (if (v_2_9356 < 0.0) { (v_2_9356 + (n_4061 as f64)) } else { v_2_9356 });
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_8019: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_8020: Arr<f64> = <Arr<f64>>::u();
        a_2_8019 = self.f_C_1(&a_324);;
        b_2_8020 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_8019.get(0) + ((b_2_8020.get(0) - a_2_8019.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_8019.get(1) + ((b_2_8020.get(1) - a_2_8019.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_8019.get(2) + ((b_2_8020.get(2) - a_2_8019.get(2)) * t_326)))) as f64)]);
    }

    fn f_mx3_1137(&self, j_7412: i64, p_7413: &Arr<f64>, q_7414: &Arr<f64>, u_7415: f64, a_7416: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_7412; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((p_7413.get(0) + ((q_7414.get(0) - p_7413.get(0)) * u_7415)) - (l_g_fb_5.geti(j_7412) as f64)) * a_7416)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_7412 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((p_7413.get(1) + ((q_7414.get(1) - p_7413.get(1)) * u_7415)) - (l_g_fb_5.geti((j_7412 + 1)) as f64)) * a_7416)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_7412 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((p_7413.get(2) + ((q_7414.get(2) - p_7413.get(2)) * u_7415)) - (l_g_fb_5.geti((j_7412 + 2)) as f64)) * a_7416)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_clouds_1141(&self, s_7471: &R<S3>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7472: i64 = 0;
        let mut y_7473: i64 = 0;
        let mut i_7474: i64 = 0;
        let mut v_7475: f64 = f64::NAN;
        let mut a_7476: f64 = f64::NAN;
        let mut f_7477: f64 = f64::NAN;
        let mut cov_7478: f64 = f64::NAN;
        let mut d_7479: i64 = 0;
        let mut c0_7480: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7481: Arr<f64> = <Arr<f64>>::u();
        let mut q_7482: i64 = 0;
        let mut pw_7483: f64 = f64::NAN;
        let mut ww_7484: f64 = f64::NAN;
        let mut y_3_10506: i64 = 0;
        let mut y_4_10507: i64 = 0;
        let mut y_5_10508: i64 = 0;
        let mut x_3_10511: i64 = 0;
        let mut x_4_10512: i64 = 0;
        let mut x_5_10513: i64 = 0;
        let mut v_3_10515: f64 = f64::NAN;
        let mut v_4_10516: f64 = f64::NAN;
        let mut a_3_10518: f64 = f64::NAN;
        let mut a_4_10519: f64 = f64::NAN;
        let mut a_5_10520: f64 = f64::NAN;
        let mut f_2_10521: f64 = f64::NAN;
        let mut f_4_10523: f64 = f64::NAN;
        d_7479 = i64f(m::floor(s_7471.dd_.get()));
        c0_7480 = self.g_CUR_7151.r().get(6);
        c1_7481 = self.g_CUR_7151.r().get(7);
        pw_7483 = s_7471.wt_.r().d[1].get();
        ww_7484 = s_7471.wt_.r().d[2].get();
        if (self.g_P_7149.d[7].get() > 0.02) {
            q_7482 = i64f(m::round(((((6.0 * s_7471.wt_.r().d[3].get()) + (21.0 * s_7471.wt_.r().d[4].get())) + (33.0 * s_7471.wt_.r().d[5].get())) + (44.0 * s_7471.wt_.r().d[6].get()))));;
            y_7473 = 0;; i_7474 = 0;;
            'l1: while (y_7473 < 22) {
                x_7472 = 0;;
                'l2: while (x_7472 < 128) {
                    v_7475 = self.g_G_7133.r().st_.r().get((((i32i(((y_7473 + 8) + q_7482)) & i32i(63)) * 256) + (i32i((x_7472 - (i32i(d_7479) >> (1 & 31)))) & i32i(255))));;
                    a_7476 = (self.f_clamp_2_0((((v_7475 - 0.8) + (self.g_P_7149.d[7].get() * 0.56)) * 4.0), 0, 1) * (1.0 - ((y_7473 as f64) / 30.0)));;
                    if (a_7476 > 0.0) {
                        f_7477 = self.f_clamp_2_0((((self.g_G_7133.r().st_.r().get((((i32i(((y_7473 + 10) + q_7482)) & i32i(63)) * 256) + (i32i(((x_7472 - (i32i(d_7479) >> (1 & 31))) + 30)) & i32i(255)))) - 0.34) * 3.0) + ((y_7473 as f64) * 0.02)), 0, 1);;
                        f_2_10521 = ((i64f(m::floor((f_7477 * 4.0))) as f64) / 4.0);;
                        cov_7478 = (a_7476 * 0.85);;
                        { let t0 = i_7474; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c0_7480.get(0) + ((c1_7481.get(0) - c0_7480.get(0)) * f_2_10521)) - (l_g_fb_5.geti(i_7474) as f64)) * cov_7478)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (i_7474 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c0_7480.get(1) + ((c1_7481.get(1) - c0_7480.get(1)) * f_2_10521)) - (l_g_fb_5.geti((i_7474 + 1)) as f64)) * cov_7478)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (i_7474 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c0_7480.get(2) + ((c1_7481.get(2) - c0_7480.get(2)) * f_2_10521)) - (l_g_fb_5.geti((i_7474 + 2)) as f64)) * cov_7478)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_7472 = x_7472 + 1; i_7474 = (i_7474 + 3);;
                }
                y_7473 = y_7473 + 1;
            }
        }
        if (pw_7483 > 0.01) {
            (Arr::<[f64; 5]>::of(vec![[8.0, 11.0, 23.0, 9.0, 96.0], [98.0, 7.0, 15.0, 5.0, 130.0]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut q_7485: [f64; 5] = b0_;         let mut cx_7486: f64 = f64::NAN;
        let mut u_7487: f64 = f64::NAN;
        let mut e_7488: f64 = f64::NAN;
        let mut cm_7489: Arr<f64> = <Arr<f64>>::u();
        cx_7486 = (self.f_m1_619_1(((q_7485[0] + 34.0) + (s_7471.dd_.get() * 0.9)), 200) - 34.0);
        cm_7489 = self.f_mix_4(&c0_7480, &c1_7481, 0.65);
        y_3_10506 = 0;;
        'l3: while ((y_3_10506 as f64) < (q_7485[1] + 2.0)) {
            x_3_10511 = 0.max(i64f(m::floor((cx_7486 - q_7485[2]))));;
            'l4: while ((x_3_10511 as f64) < m::min(128.0, (cx_7486 + q_7485[2]))) {
                u_7487 = (((x_3_10511 as f64) - cx_7486) / q_7485[2]);;
                e_7488 = (m::pow((1.0 - m::abs(u_7487)), 0.8) * ((0.1 + (1.2 * self.g_G_7133.r().nb_.r().get(((30 * 256) + (i32f(((((x_3_10511 - i64f(m::floor(cx_7486))) * 2) as f64) + q_7485[4])) & i32i(255)))))) + (0.7 * self.g_G_7133.r().nb_.r().get(((50 * 256) + (i32f(((((x_3_10511 - i64f(m::floor(cx_7486))) * 5) as f64) + q_7485[4])) & i32i(255)))))));;
                v_3_10515 = (if ((y_3_10506 as f64) > q_7485[1]) { (((y_3_10506 as f64) - q_7485[1]) / 2.0) } else { ((q_7485[1] - (y_3_10506 as f64)) / q_7485[3]) });;
                a_3_10518 = self.f_clamp_2_0((((e_7488 - v_3_10515) - ((1.0 - pw_7483) * 1.4)) * 5.0), 0, 1);;
                if (a_3_10518 > 0.0) {
                    self.f_bl3_618_0((((y_3_10506 * 128) + x_3_10511) * 3), &(if ((y_3_10506 as f64) > (q_7485[1] - 1.0)) { c0_7480.clone() } else { (if (v_3_10515 > (e_7488 - 0.4)) { c1_7481.clone() } else { cm_7489.clone() }) }), (a_3_10518 * 0.95));
                }
                x_3_10511 = x_3_10511 + 1;
            }
            y_3_10506 = y_3_10506 + 1;
        }
 });
        }
        if (ww_7484 > 0.01) {
            (Arr::<[f64; 4]>::of(vec![[20.0, 6.0, 34.0, 2.4], [92.0, 15.0, 22.0, 1.7], [150.0, 3.0, 28.0, 1.8]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut q_7490: [f64; 4] = b0_; let mut n_7491: i64 = b1_;         let mut cx_7492: f64 = f64::NAN;
        let mut u_7493: f64 = f64::NAN;
        let mut h_7494: f64 = f64::NAN;
        cx_7492 = (self.f_m1_619_1(((q_7490[0] + 45.0) + (s_7471.dd_.get() * (0.8 + ((n_7491 as f64) * 0.12)))), 230) - 45.0);
        x_4_10512 = 0.max(i64f(m::floor((cx_7492 - q_7490[2]))));;
        'l5: while ((x_4_10512 as f64) < m::min(128.0, (cx_7492 + q_7490[2]))) {
            u_7493 = (((x_4_10512 as f64) - cx_7492) / q_7490[2]);;
            h_7494 = (((q_7490[3] * (1.0 - (m::abs(u_7493) * m::abs(u_7493)))) * (0.4 + (1.2 * self.g_G_7133.r().nb_.r().get((((12 + (n_7491 * 9)) * 256) + (i32i((((x_4_10512 - i64f(m::floor(cx_7492))) * 3) + 200)) & i32i(255))))))) * (if (u_7493 < 0.0) { (1.0 + (u_7493 * 0.5)) } else { 1.0 }));;
            y_4_10507 = i64f(m::round(((q_7490[1] - h_7494) - (u_7493 * 1.5))));;
            'l6: while ((y_4_10507 as f64) <= ((q_7490[1] + (h_7494 * 0.5)) - (u_7493 * 1.5))) {
                if (y_4_10507 >= 0) {
                    self.f_bl3_618_0((((y_4_10507 * 128) + x_4_10512) * 3), &(if ((y_4_10507 as f64) > (q_7490[1] - (u_7493 * 1.5))) { c0_7480.clone() } else { c1_7481.clone() }), (0.8 * ww_7484));
                }
                y_4_10507 = y_4_10507 + 1;
            }
            x_4_10512 = x_4_10512 + 1;
        }
 });
        }
        if (self.g_P_7149.d[3].get() > 0.02) {
            x_5_10513 = 0;;
            'l7: while (x_5_10513 < 128) {
                f_4_10523 = ((((11.0 + (4.0 * self.f_smooth01_150_1(x_5_10513, 0, 30))) + (9.0 * self.f_smooth01_150_1(x_5_10513, 52, 80))) + ((self.g_G_7133.r().nb_.r().get(((10 * 256) + (i32i((x_5_10513 - (i32i(d_7479) >> (1 & 31)))) & i32i(255)))) - 0.5) * 8.0)) - ((1.0 - self.g_P_7149.d[3].get()) * 22.0));;
                y_5_10508 = 0;;
                'l8: while ((y_5_10508 as f64) < m::min(24.0, f_4_10523)) {
                    v_4_10516 = self.f_clamp_2_0(((f_4_10523 - (y_5_10508 as f64)) / 3.0), 0, 1);;
                    a_4_10519 = self.f_clamp_2_0(((0.2 + ((f_4_10523 - (y_5_10508 as f64)) * 0.07)) + ((self.g_G_7133.r().st_.r().get(((y_5_10508 * 256) + (i32i((x_5_10513 - (i32i(d_7479) >> (1 & 31)))) & i32i(255)))) - 0.5) * 1.3)), 0, 1);;
                    a_5_10520 = ((i64f(m::floor((a_4_10519 * 6.0))) as f64) / 6.0);;
                    self.f_mx3_1137((((y_5_10508 * 128) + x_5_10513) * 3), &c1_7481, &c0_7480, a_5_10520, (v_4_10516 * 0.95));
                    y_5_10508 = y_5_10508 + 1;
                }
                x_5_10513 = x_5_10513 + 1;
            }
        }
    }

    fn f_heaven_1139(&self, k_7453: &R<S6>, s_7454: &R<S3>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7455: i64 = 0;
        let mut y_7456: i64 = 0;
        let mut i_7457: i64 = 0;
        let mut f_7458: f64 = f64::NAN;
        let mut c_7459: [f64; 3] = <[f64; 3]>::u();
        let mut a_7460: f64 = f64::NAN;
        let mut w_7462: Arr<f64> = <Arr<f64>>::u();
        let mut N_7463: i64 = 0;
        let mut top_7464: i64 = 0;
        let mut j_7465: i64 = 0;
        let mut open_7466: f64 = f64::NAN;
        let mut sa_7467: f64 = f64::NAN;
        let mut sy_7468: f64 = f64::NAN;
        let mut my_7469: f64 = f64::NAN;
        let mut y_2_10494: i64 = 0;
        let mut i_2_10495: i64 = 0;
        let mut f_2_10496: f64 = f64::NAN;
        let mut x_3_10501: i64 = 0;
        let mut a_3_10503: f64 = f64::NAN;
        w_7462 = s_7454.hw_.get();
        N_7463 = 9;
        top_7464 = 32;
        y_7456 = 0;; i_7457 = 0;;
        'l1: while (y_7456 < top_7464) {
            f_7458 = (((i64f(m::floor((((y_7456 as f64) / 28.0) * (N_7463 as f64)))) as f64) / ((N_7463 - 1) as f64)) * 2.0);;
            f_2_10496 = m::min(2.0, f_7458);;
            j_7465 = (if (f_2_10496 < 1.0) { 0 } else { 1 });;
            f_2_10496 = (f_2_10496 - (j_7465 as f64));;
            c_7459 = Arr::of([0.0, 1.0, 2.0].to_vec()).mapv::<f64, 3>(|b0_: f64, b1_: i64| -> f64 { let mut n_7470: f64 = b0_;         return (self.g_CUR_7151.r().at(j_7465).getf(n_7470) + ((self.g_CUR_7151.r().at((j_7465 + 1)).getf(n_7470) - self.g_CUR_7151.r().at(j_7465).getf(n_7470)) * f_2_10496));
 });;
            x_7455 = 0;;
            'l2: while (x_7455 < 128) {
                l_g_fb_5.set(i_7457, c_7459[0]);;
                l_g_fb_5.set((i_7457 + 1), c_7459[1]);;
                l_g_fb_5.set((i_7457 + 2), c_7459[2]);;
                x_7455 = x_7455 + 1; i_7457 = (i_7457 + 3);;
            }
            y_7456 = y_7456 + 1;
        }
        open_7466 = self.f_clamp_2_0((((1.0 - (self.g_P_7149.d[7].get() * 1.2)) - (self.g_P_7149.d[3].get() * 0.8)) - self.g_P_7149.d[8].get()), 0, 1);
        sa_7467 = (open_7466 * self.f_smooth01_150_0(w_7462.get(2), 0.5, 1));
        if (sa_7467 > 0.02) {
            i_2_10495 = 0;;
            'l3: while (i_2_10495 < 44) {
                x_3_10501 = i64f(m::floor((self.f_hsh_615_0((((i_2_10495 as f64) * 3.7) + 2.0)) * 128.0)));;
                y_2_10494 = i64f(m::floor((self.f_hsh_615_0((((i_2_10495 as f64) * 9.1) + 4.0)) * 20.0)));;
                self.f_px_20_0(x_3_10501, y_2_10494, &(if ((i_2_10495 % 5) != 0) { Arr::of(vec![208.0, 216.0, 255.0]) } else { Arr::of(vec![255.0, 232.0, 208.0]) }), ((sa_7467 * (0.4 + (0.5 * self.f_hsh_615_0(((i_2_10495 as f64) * 1.9))))) * (if ((x_3_10501 < 62) && (y_2_10494 < 18)) { 0.6 } else { 1.0 })));
                i_2_10495 = i_2_10495 + 1;
            }
        }
        sy_7468 = (((-14.0 * w_7462.get(0)) + (21.0 * w_7462.get(1))) + (36.0 * w_7462.get(2)));
        my_7469 = (14.0 + (22.0 * (1.0 - self.f_smooth01_150_3(w_7462.get(2), 0, 0.9))));
        if (w_7462.get(1) > 0.02) {
            self.f_puff_659_0(46, 22, 40, &self.g_SK_7150.r().at(1).get(4), ((0.7 * w_7462.get(1)) * (0.3 + (0.7 * self.g_P_7149.d[9].get()))));
            if (self.g_P_7149.d[9].get() > 0.05) {
                a_7460 = m::min(1.0, (w_7462.get(1) * 12.0));;
                self.f_puff_659_1(46, sy_7468, 12, &Arr::of(vec![255.0, 240.0, 184.0]), ((0.75 * self.g_P_7149.d[9].get()) * a_7460));
                self.f_disc_27(46, i64f(m::round(sy_7468)), 4, &Arr::of(vec![255.0, 244.0, 200.0]), (self.f_smooth01_150_2(self.g_P_7149.d[9].get(), 0.3, 0.8) * a_7460));
            }
        }
        if ((w_7462.get(2) > 0.02) && (self.g_P_7149.d[9].get() > 0.05)) {
            self.f_puff_659_1(113, my_7469, 14, &self.g_SK_7150.r().at(2).get(4), ((0.45 * self.g_P_7149.d[9].get()) * w_7462.get(2)));
            a_3_10503 = (self.f_smooth01_150_2(self.g_P_7149.d[9].get(), 0.2, 0.8) * self.f_smooth01_150_2(w_7462.get(2), 0.1, 0.5));;
            self.f_disc_27(113, i64f(m::round(my_7469)), 3, &Arr::of(vec![246.0, 244.0, 230.0]), a_3_10503);
            self.f_px_20_0(114, (i64f(m::round(my_7469)) - 1), &Arr::of(vec![212.0, 214.0, 220.0]), a_3_10503);
            self.f_px_20_0(112, (i64f(m::round(my_7469)) + 1), &Arr::of(vec![220.0, 222.0, 228.0]), a_3_10503);
        }
        self.f_clouds_1141(&s_7454);
    }

    fn f_m1_619_2(&self, v_4060: i64, n_4061: i64) -> f64 {
        let mut v_2_9356: f64 = f64::NAN;
        v_2_9356 = ((v_4060 as f64) % (n_4061 as f64));;
        return (if (v_2_9356 < 0.0) { (v_2_9356 + (n_4061 as f64)) } else { v_2_9356 });
    }

    fn f_flash_1148(&self, k_7510: &R<S6>, w_7511: f64) -> R<S7> {
        let mut T_7512: i64 = 0;
        let mut n_7513: i64 = 0;
        let mut u_7514: f64 = f64::NAN;
        let mut a_7515: f64 = f64::NAN;
        let mut i_7516: f64 = f64::NAN;
        T_7512 = 6;
        n_7513 = i64f(m::floor((k_7510.t_.get() / (T_7512 as f64))));
        u_7514 = ((k_7510.t_.get() - ((n_7513 * T_7512) as f64)) - 1.5);
        a_7515 = (if (u_7514 < 0.0) { 0.0 } else { (if (u_7514 < 0.2) { (u_7514 / 0.2) } else { m::exp(((-(u_7514 - 0.2)) * 1.7)) }) });
        i_7516 = self.f_m1_619_2(n_7513, 3);
        return R::new(S7 { a_: Cell::new((if (a_7515 < 0.02) { 0.0 } else { (a_7515 * w_7511) })), x_: Cell::new(vgf(&([86.0, 90.0, 84.0]), i_7516)), y_: Cell::new(vgf(&([6.0, 6.0, 5.0]), i_7516)), n_: Cell::new(i_7516) });
    }

    fn f_lit_1135_0(&self, c_7390: [f64; 3], L_7391: [f64; 3], bo_7392: f64) -> [f64; 3] {
        let mut r_7393: [f64; 3] = <[f64; 3]>::u();
        let mut i_7394: i64 = 0;
        let mut j_7395: i64 = 0;
        let mut m_7396: f64 = f64::NAN;
        let mut w_7397: f64 = f64::NAN;
        let mut l_7398: f64 = f64::NAN;
        let mut u_7399: f64 = f64::NAN;
        let mut q_7400: f64 = f64::NAN;
        let mut j_3_10467: i64 = 0;
        r_7393 = [0.0, 0.0, 0.0];
        m_7396 = (((c_7390[0] * 0.3) + (c_7390[1] * 0.55)) + (c_7390[2] * 0.15));
        i_7394 = 0;;
        'l1: while (i_7394 < 3) {
            'c1: {
                w_7397 = self.g_HWT_7152.r().get(i_7394);;
                if (w_7397 < 0.001) {
                    break 'c1;
                }
                l_7398 = vg(&L_7391, i_7394);;
                q_7400 = (if (i_7394 != 0) { 0.72 } else { 0.95 });;
                j_7395 = 0;;
                'l2: while (j_7395 < 3) {
                    u_7399 = ((vg(&c_7390, j_7395) * q_7400) + (m_7396 * (1.0 - q_7400)));;
                    { let t0 = j_7395; let t1 = vg(&r_7393, t0); let t2 = (t1 + (((w_7397 * u_7399) * (((self.g_SK_7150.r().at(i_7394).at(3).get(j_7395) * (1.0 - l_7398)) * (if (i_7394 != 0) { { let t3 = bo_7392; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7150.r().at(i_7394).at(4).get(j_7395) * l_7398))) / 255.0)); r_7393[t0 as usize] = t2;  };
                    j_7395 = j_7395 + 1;
                }
            }
            i_7394 = i_7394 + 1;
        }
        j_3_10467 = 0;;
        'l3: while (j_3_10467 < 3) {
            r_7393[j_3_10467 as usize] = m::min(255.0, vg(&r_7393, j_3_10467));;
            j_3_10467 = j_3_10467 + 1;
        }
        return r_7393;
    }

    fn f_lit_1135_1(&self, c_7390: [f64; 3], L_7391: [f64; 3], bo_7392: f64) -> Arr<f64> {
        let mut r_7393: Arr<f64> = <Arr<f64>>::u();
        let mut i_7394: i64 = 0;
        let mut j_7395: i64 = 0;
        let mut m_7396: f64 = f64::NAN;
        let mut w_7397: f64 = f64::NAN;
        let mut l_7398: f64 = f64::NAN;
        let mut u_7399: f64 = f64::NAN;
        let mut q_7400: f64 = f64::NAN;
        let mut j_3_10467: i64 = 0;
        r_7393 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        m_7396 = (((c_7390[0] * 0.3) + (c_7390[1] * 0.55)) + (c_7390[2] * 0.15));
        i_7394 = 0;;
        'l1: while (i_7394 < 3) {
            'c1: {
                w_7397 = self.g_HWT_7152.r().get(i_7394);;
                if (w_7397 < 0.001) {
                    break 'c1;
                }
                l_7398 = vg(&L_7391, i_7394);;
                q_7400 = (if (i_7394 != 0) { 0.72 } else { 0.95 });;
                j_7395 = 0;;
                'l2: while (j_7395 < 3) {
                    u_7399 = ((vg(&c_7390, j_7395) * q_7400) + (m_7396 * (1.0 - q_7400)));;
                    { let t0 = j_7395; let t1 = r_7393.get(t0); let t2 = (t1 + (((w_7397 * u_7399) * (((self.g_SK_7150.r().at(i_7394).at(3).get(j_7395) * (1.0 - l_7398)) * (if (i_7394 != 0) { { let t3 = bo_7392; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7150.r().at(i_7394).at(4).get(j_7395) * l_7398))) / 255.0)); r_7393.set(t0, t2);  };
                    j_7395 = j_7395 + 1;
                }
            }
            i_7394 = i_7394 + 1;
        }
        j_3_10467 = 0;;
        'l3: while (j_3_10467 < 3) {
            r_7393.set(j_3_10467, m::min(255.0, r_7393.get(j_3_10467)));;
            j_3_10467 = j_3_10467 + 1;
        }
        return r_7393.clone();
    }

    fn f_lit_1135_2(&self, c_7390: &Arr<f64>, L_7391: [f64; 3], bo_7392: f64) -> Arr<f64> {
        let mut r_7393: Arr<f64> = <Arr<f64>>::u();
        let mut i_7394: i64 = 0;
        let mut j_7395: i64 = 0;
        let mut m_7396: f64 = f64::NAN;
        let mut w_7397: f64 = f64::NAN;
        let mut l_7398: f64 = f64::NAN;
        let mut u_7399: f64 = f64::NAN;
        let mut q_7400: f64 = f64::NAN;
        let mut j_3_10467: i64 = 0;
        r_7393 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        m_7396 = (((c_7390.get(0) * 0.3) + (c_7390.get(1) * 0.55)) + (c_7390.get(2) * 0.15));
        i_7394 = 0;;
        'l1: while (i_7394 < 3) {
            'c1: {
                w_7397 = self.g_HWT_7152.r().get(i_7394);;
                if (w_7397 < 0.001) {
                    break 'c1;
                }
                l_7398 = vg(&L_7391, i_7394);;
                q_7400 = (if (i_7394 != 0) { 0.72 } else { 0.95 });;
                j_7395 = 0;;
                'l2: while (j_7395 < 3) {
                    u_7399 = ((c_7390.get(j_7395) * q_7400) + (m_7396 * (1.0 - q_7400)));;
                    { let t0 = j_7395; let t1 = r_7393.get(t0); let t2 = (t1 + (((w_7397 * u_7399) * (((self.g_SK_7150.r().at(i_7394).at(3).get(j_7395) * (1.0 - l_7398)) * (if (i_7394 != 0) { { let t3 = bo_7392; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7150.r().at(i_7394).at(4).get(j_7395) * l_7398))) / 255.0)); r_7393.set(t0, t2);  };
                    j_7395 = j_7395 + 1;
                }
            }
            i_7394 = i_7394 + 1;
        }
        j_3_10467 = 0;;
        'l3: while (j_3_10467 < 3) {
            r_7393.set(j_3_10467, m::min(255.0, r_7393.get(j_3_10467)));;
            j_3_10467 = j_3_10467 + 1;
        }
        return r_7393.clone();
    }

    fn f_heat_1157(&self) {
        let mut i_7617: i64 = 0;
        let mut c_7618: Arr<f64> = <Arr<f64>>::u();
        let mut a_7619: [f64; 3] = <[f64; 3]>::u();
        let mut u_7620: f64 = f64::NAN;
        let mut a_2_10579: f64 = f64::NAN;
        let mut a_4_10581: Arr<f64> = <Arr<f64>>::u();
        u_7620 = self.g_P_7149.d[11].get();
        self.g_HR_7186.set(self.g_RAMP_7185.clone().map(|b0_: [f64; 3], b1_: i64| -> Arr<f64> { let mut c_7621: [f64; 3] = b0_; let mut n_7622: i64 = b1_;         if (n_7622 < 3) {
            a_7619 = self.f_lit_1135_0(c_7621, [(0.6 - ((0.35 * self.g_P_7149.d[12].get()) * 0.0)), 0.25, 0.25], f64::NAN);;
            return Arr::<f64>::of(vec![(((a_7619[0] * 0.75) + (46.0 * self.g_P_7149.d[5].get())) + 16.0), ((a_7619[1] * 0.75) + 10.0), ((a_7619[2] * 0.75) + 14.0)]);
        }
        a_2_10579 = (u_7620 * 0.5);;
        return Arr::<f64>::of(vec![(c_7621[0] * (1.0 - (0.1 * a_2_10579))), (c_7621[1] * (1.0 - (0.55 * a_2_10579))), (c_7621[2] * (1.0 - (0.4 * a_2_10579)))]);
 }));;
        a_4_10581 = self.f_lit_1135_1(self.g_MT_7128.at(10).d_.r().get(1), [0.6, 0.3, 0.3], f64::NAN);;
        c_7618 = self.f_lit_1135_1(self.g_MT_7128.at(10).d_.r().get(3), [0.8, 0.5, 0.45], f64::NAN);;
        i_7617 = 0;;
        'l1: while (i_7617 < 3) {
            { let t0 = self.g_HR_7186.get(); let t1 = i_7617; let t2 = self.f_mix_4(&self.g_HR_7186.r().get(i_7617), &(if (i_7617 == 2) { c_7618.clone() } else { a_4_10581.clone() }), (self.g_P_7149.d[13].get() * (if (i_7617 != 0) { 0.85 } else { 0.6 }))); t0.set(t1, t2); };
            i_7617 = i_7617 + 1;
        }
        self.g_HR_7186.r().set(11, Arr::<f64>::of(vec![(14.0 + (12.0 * self.g_P_7149.d[5].get())), (8.0 + (6.0 * self.g_P_7149.d[5].get())), (24.0 + (6.0 * self.g_P_7149.d[5].get()))]));;
        { let t3 = self.g_HR_7186.get(); let t4 = self.f_lit_1135_1(self.g_MT_7128.at(9).d_.r().get(3), [0.95, 0.75, 0.7], f64::NAN); t3.set(12, t4); };
        { let t5 = self.g_HR_7186.get(); let t6 = self.f_lit_1135_1(self.g_MT_7128.at(9).d_.r().get(1), [0.7, 0.5, 0.45], f64::NAN); t5.set(13, t6); };
        { let t7 = self.g_HR_7186.get(); let t8 = self.f_lit_1135_2(&self.f_C_1(&Arr::of(vec![140.0, 148.0, 184.0])), [0.9, 0.7, 0.8], f64::NAN); t7.set(14, t8); };
    }

    fn f_tones_1145(&self, lo_7496: &Arr<f64>, hi_7497: &Arr<f64>, w_7498: &Arr<f64>) -> Arr<Arr<f64>> {
        return Arr::<Arr<f64>>::of(vec![self.f_mix_4(&lo_7496, &hi_7497, 0.05), self.f_mix_4(&lo_7496, &hi_7497, 0.4), self.f_mix_4(&lo_7496, &hi_7497, 0.75), self.f_mix_4(&hi_7497, &w_7498, 0.25)]);
    }

    fn f_side_1146(&self) -> i64 {
        return (if (self.g_HWT_7152.r().get(2) > 0.5) { 1 } else { (-1) });
    }

    fn f_column_1138(&self, q_7417: [f64; 7], cs_7418: &Arr<Arr<f64>>, al_7419: f64, sd_7420: i64, rise_7421: f64, hot_7422: &Arr<f64>, ha_7423: f64, f_7424: &R<S7>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7425: i64 = 0;
        let mut y_7426: i64 = 0;
        let mut h_7427: f64 = f64::NAN;
        let mut y0_7428: i64 = 0;
        let mut y1_7429: i64 = 0;
        let mut u_7430: f64 = f64::NAN;
        let mut cx_7431: f64 = f64::NAN;
        let mut w_7432: f64 = f64::NAN;
        let mut e_7433: f64 = f64::NAN;
        let mut n_7434: f64 = f64::NAN;
        let mut d_7435: f64 = f64::NAN;
        let mut a_7436: f64 = f64::NAN;
        let mut l_7437: f64 = f64::NAN;
        let mut c_7438: Arr<f64> = <Arr<f64>>::u();
        let mut i_7439: i64 = 0;
        let mut ro_7440: i64 = 0;
        let mut ox_7441: f64 = f64::NAN;
        let mut r_7442: i64 = 0;
        let mut g_7443: i64 = 0;
        let mut x0_7444: i64 = 0;
        let mut x1_7445: f64 = f64::NAN;
        let mut nb_7446: Ta<f32> = <Ta<f32>>::u();
        let mut k_7447: i64 = 0;
        let mut hx_7448: f64 = f64::NAN;
        let mut fa_7449: f64 = f64::NAN;
        let mut fi_7450: f64 = f64::NAN;
        let mut ff_7451: i64 = 0;
        let mut fy_7452: i64 = 0;
        let mut r_2_10471: i64 = 0;
        let mut e_2_10482: f64 = f64::NAN;
        let mut a_2_10486: f64 = f64::NAN;
        let mut fi_2_10492: f64 = f64::NAN;
        if (al_7419 < 0.03) {
            return;
        }
        h_7427 = q_7417[2];
        y0_7428 = i64f(m::floor(q_7417[1]));
        y1_7429 = 0.max(i64f(m::ceil((q_7417[1] - h_7427))));
        ox_7441 = (q_7417[6] * 41.0);
        r_7442 = i64f(m::floor((rise_7421 * 3.0)));
        nb_7446 = self.g_G_7133.r().nb_.get();
        ff_7451 = (if (q_7417[4] > 13.0) { 2 } else { 4 });
        fy_7452 = (if (q_7417[4] > 13.0) { 2 } else { 3 });
        r_2_10471 = i64f(m::floor((rise_7421 * (fy_7452 as f64))));;
        y_7426 = (64 - 1).min(y0_7428);;
        'l1: while (y_7426 >= y1_7429) {
            u_7430 = ((q_7417[1] - (y_7426 as f64)) / h_7427);;
            cx_7431 = ((q_7417[0] + (q_7417[5] * m::pow(u_7430, 1.35))) + (((m::sin((((u_7430 * 5.0) + q_7417[6]) - (rise_7421 * 0.09))) * u_7430) * q_7417[4]) * 0.22));;
            w_7432 = (q_7417[3] + ((q_7417[4] - q_7417[3]) * m::pow(u_7430, 0.75)));;
            ro_7440 = i32i(i32i((i32i(((y_7426 * fy_7452) + r_2_10471)) & i32i(63))) << (8 & 31));;
            g_7443 = (i64f(m::floor(cx_7431)) * (ff_7451 - 1));;
            x0_7444 = 0.max(i64f(m::floor((cx_7431 - (w_7432 * 1.8)))));;
            x1_7445 = m::min(((128 - 1) as f64), (cx_7431 + (w_7432 * 1.8)));;
            fa_7449 = (al_7419 * (if (q_7417[4] > 13.0) { 1.0 } else { ((if (u_7430 > 0.5) { (1.0 - ((u_7430 - 0.5) * 1.7)) } else { 1.0 }) * (if ((u_7430 < 0.14) && (q_7417[1] > 48.0)) { (0.15 + (u_7430 * 6.0)) } else { 1.0 })) }));;
            hx_7448 = (self.f_clamp_2_0((1.0 - (u_7430 * 2.6)), 0, 1) * ha_7423);;
            x_7425 = x0_7444;;
            'l2: while ((x_7425 as f64) <= x1_7445) {
                'c2: {
                    e_7433 = ((((x_7425 as f64) + 0.5) - cx_7431) / w_7432);;
                    n_7434 = (nb_7446.get((ro_7440 + (i32f(((((x_7425 * ff_7451) - g_7443) as f64) + ox_7441)) & i32i(255)))) - 0.5);;
                    d_7435 = (((1.0 - m::abs(e_7433)) + (n_7434 * 1.5)) - (u_7430 * 0.25));;
                    if (d_7435 <= 0.0) {
                        break 'c2;
                    }
                    a_7436 = (if (d_7435 > 0.3) { fa_7449 } else { (fa_7449 * 0.55) });;
                    l_7437 = ((0.5 + ((e_7433 * (sd_7420 as f64)) * 0.5)) + (n_7434 * 0.75));;
                    k_7447 = (if (l_7437 > 0.78) { 3 } else { (if (l_7437 > 0.5) { 2 } else { (if (l_7437 > 0.24) { 1 } else { 0 }) }) });;
                    c_7438 = cs_7418.get(k_7447);;
                    i_7439 = (((y_7426 * 128) + x_7425) * 3);;
                    a_2_10486 = ((i64f(m::round((a_7436 * 16.0))) as f64) / 16.0);;
                    if (a_2_10486 <= 0.0) {
                        break 'c2;
                    }
                    fi_7450 = 0.0;;
                    if (f_7424.clone().some() && (f_7424.a_.get() > 0.01)) {
                        fi_2_10492 = (((((x_7425 as f64) - f_7424.x_.get()) * ((x_7425 as f64) - f_7424.x_.get())) + ((((y_7426 as f64) - f_7424.y_.get()) * ((y_7426 as f64) - f_7424.y_.get())) * 1.6)) / 420.0);;
                        fi_7450 = (if (fi_2_10492 < 1.0) { ((f_7424.a_.get() * (1.0 - fi_2_10492)) * (0.45 + (0.17 * (k_7447 as f64)))) } else { 0.0 });;
                    }
                    e_2_10482 = (1.0 - fi_7450);;
                    { let t0 = i_7439; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((((c_7438.get(0) + ((hot_7422.get(0) - c_7438.get(0)) * hx_7448)) * e_2_10482) + (246.0 * fi_7450)) - (l_g_fb_5.geti(i_7439) as f64)) * a_2_10486)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_7439 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((((c_7438.get(1) + ((hot_7422.get(1) - c_7438.get(1)) * hx_7448)) * e_2_10482) + (232.0 * fi_7450)) - (l_g_fb_5.geti((i_7439 + 1)) as f64)) * a_2_10486)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_7439 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((((c_7438.get(2) + ((hot_7422.get(2) - c_7438.get(2)) * hx_7448)) * e_2_10482) + (255.0 * fi_7450)) - (l_g_fb_5.geti((i_7439 + 2)) as f64)) * a_2_10486)); l_g_fb_5.set(t6, t8);  };
                }
                x_7425 = x_7425 + 1;
            }
            y_7426 = y_7426 - 1;
        }
    }

    fn f_plume_1147(&self, k_7499: &R<S6>, s_7500: &R<S3>, f_7501: &R<S7>) {
        let mut as_7502: f64 = f64::NAN;
        let mut b_7503: f64 = f64::NAN;
        let mut i_7504: i64 = 0;
        let mut h_7505: i64 = 0;
        let mut x_7506: i64 = 0;
        let mut c_7507: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7508: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut hi_7509: Arr<f64> = <Arr<f64>>::u();
        as_7502 = self.g_P_7149.d[4].get();
        b_7503 = self.g_P_7149.d[0].get();
        cs_7508 = Arr::<Arr<f64>>::of(vec![]);
        hi_7509 = self.f_mix_4(&self.g_CUR_7151.r().get(7), &Arr::of(vec![255.0, 244.0, 240.0]), (0.4 * (1.0 - self.g_P_7149.d[5].get())));
        if (as_7502 < 0.97) {
            self.f_column_1138([(82.0 + 0.5), ((15 + 1) as f64), (17.0 - (7.0 * b_7503)), 2.6, (6.5 + (2.0 * b_7503)), (5.0 + (40.0 * b_7503)), 1.0], &self.f_tones_1145(&self.f_mix_4(&self.g_CUR_7151.r().get(6), &hi_7509, 0.45), &hi_7509, &Arr::of(vec![255.0, 255.0, 255.0])), ((0.45 + (0.5 * self.g_P_7149.d[17].get())) * (1.0 - as_7502)), self.f_side_1146(), (s_7500.pp_.get() * 90.0), &self.g_HOTC_7165, (0.5 + (0.35 * self.g_P_7149.d[5].get())), &<R<S7>>::u());
        }
        if (as_7502 > 0.03) {
            i_7504 = 0;;
            'l1: while (i_7504 < 4) {
                c_7507 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
                h_7505 = 0;;
                'l2: while (h_7505 < 3) {
                    x_7506 = 0;;
                    'l3: while (x_7506 < 3) {
                        { let t0 = x_7506; let t1 = c_7507.get(t0); let t2 = (t1 + (vg(&self.g_AT_7164.at(h_7505).at(i_7504), x_7506) * self.g_HWT_7152.r().get(h_7505))); c_7507.set(t0, t2);  };
                        x_7506 = x_7506 + 1;
                    }
                    h_7505 = h_7505 + 1;
                }
                let _ = cs_7508.clone().push(self.f_mix_4(&c_7507, &self.f_mix_4(&self.g_CUR_7151.r().get(6), &self.g_CUR_7151.r().get(7), ((i_7504 as f64) / 3.0)), (0.45 * s_7500.wt_.r().d[7].get())));
                i_7504 = i_7504 + 1;
            }
            self.f_column_1138([(82.0 + 0.5), ((15 + 1) as f64), (10.0 + (17.0 * as_7502)), 4.5, (10.5 + (11.0 * as_7502)), (18.0 + (12.0 * b_7503)), 2.0], &cs_7508, m::min(1.0, (as_7502 * 1.6)), self.f_side_1146(), (s_7500.pp_.get() * 60.0), &self.g_HOTC_7165, 0.9, &f_7501);
        }
        self.f_puff_659_0(82, 15, 8, &Arr::of(vec![255.0, 122.0, 52.0]), ((0.2 + (0.42 * self.g_P_7149.d[5].get())) * self.g_BR_7153.get()));
    }

    fn f_streak_1149(&self, a_7517: [f64; 2], b_7518: [f64; 2], c_7519: &Arr<f64>, al_7520: f64, w_7521: f64) {
        let mut n_7522: f64 = f64::NAN;
        let mut i_7523: i64 = 0;
        let mut x_7524: i64 = 0;
        let mut y_7525: i64 = 0;
        n_7522 = m::max(m::abs((b_7518[0] - a_7517[0])), m::abs((b_7518[1] - a_7517[1])));
        i_7523 = 0;;
        'l1: while ((i_7523 as f64) <= n_7522) {
            x_7524 = i64f(m::round((a_7517[0] + (((b_7518[0] - a_7517[0]) * (i_7523 as f64)) / n_7522))));;
            y_7525 = i64f(m::round((a_7517[1] + (((b_7518[1] - a_7517[1]) * (i_7523 as f64)) / n_7522))));;
            self.f_px_20_0(x_7524, y_7525, &c_7519, al_7520);
            if tr(w_7521) {
                self.f_px_20_0((x_7524 + 1), y_7525, &Arr::of(vec![232.0, 212.0, 255.0]), (al_7520 * 0.5));
            }
            i_7523 = i_7523 + 1;
        }
    }

    fn f_bolt_1150(&self, f_7526: &R<S7>) {
        let mut F_7527: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_7528: f64 = f64::NAN;
        let mut i_7529: i64 = 0;
        if (f_7526.a_.get() < 0.05) {
            return;
        }
        F_7527 = self.g_FORK_7169.getf(f_7526.n_.get());
        a_7528 = self.f_clamp_2_0(((f_7526.a_.get() - 0.35) * 2.2), 0, 1);
        if (a_7528 < 0.05) {
            return;
        }
        i_7529 = 0;;
        'l1: while (i_7529 < 4) {
            self.f_streak_1149(F_7527.get(i_7529), F_7527.get((i_7529 + 1)), &Arr::of(vec![255.0, 255.0, 255.0]), a_7528, 1.0);
            i_7529 = i_7529 + 1;
        }
        self.f_streak_1149(F_7527.getf(F_7527.at(5)[0]), F_7527.get(6), &Arr::of(vec![244.0, 232.0, 255.0]), (a_7528 * 0.85), f64::NAN);
        self.f_streak_1149(F_7527.getf(F_7527.at(7)[0]), F_7527.get(8), &Arr::of(vec![244.0, 232.0, 255.0]), (a_7528 * 0.85), f64::NAN);
    }

    fn f_at_1167(&self, s_7711: &R<S3>, n_7712: Sym) -> f64 {
        let mut u_7713: f64 = f64::NAN;
        u_7713 = ((self.f_m1_619_1(s_7711.et_.get(), 100) - self.g_EV_7197.dg(n_7712)[0]) / self.g_EV_7197.dg(n_7712)[1]);
        return (if ((u_7713 >= 0.0) && (u_7713 < 1.0)) { u_7713 } else { -1.0 });
    }

    fn f_px_20_1(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8028: i64 = 0;
        let mut y_2_8029: i64 = 0;
        let mut c_2_8030: Arr<f64> = <Arr<f64>>::u();
        x_2_8028 = i64f(m::floor(x_367));;
        y_2_8029 = i64f(m::floor(y_368));;
        if (((((x_2_8028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8030 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8029 * 128) + x_2_8028) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8030.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8030.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8030.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8030.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8030.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8030.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ring_1172(&self, k_7745: &R<S6>, s_7746: &R<S3>) {
        let mut u_7747: f64 = f64::NAN;
        let mut i_7748: i64 = 0;
        let mut n_7749: i64 = 0;
        let mut a_7750: f64 = f64::NAN;
        let mut rx_7751: f64 = f64::NAN;
        let mut ry_7752: f64 = f64::NAN;
        let mut cx_7753: f64 = f64::NAN;
        let mut cy_7754: f64 = f64::NAN;
        let mut al_7755: f64 = f64::NAN;
        let mut x_7756: f64 = f64::NAN;
        let mut y_7757: f64 = f64::NAN;
        let mut hi_7758: Arr<f64> = <Arr<f64>>::u();
        let mut lo_7759: Arr<f64> = <Arr<f64>>::u();
        u_7747 = self.f_at_1167(&s_7746, Sym(149));
        if (u_7747 < 0.0) {
            return;
        }
        al_7755 = (((((1.0 - self.g_P_7149.d[4].get()) * (1.0 - self.g_P_7149.d[8].get())) * (1.0 - self.g_P_7149.d[11].get())) * (1.0 - self.g_P_7149.d[0].get())) * (1.0 - self.g_P_7149.d[2].get()));;
        if (al_7755 < 0.3) {
            return;
        }
        al_7755 = (al_7755 * (self.f_smooth01_150_3(u_7747, 0, 0.12) * (1.0 - self.f_smooth01_150_0(u_7747, 0.62, 1))));;
        rx_7751 = (3.0 + (8.0 * m::sqrt(u_7747)));;
        ry_7752 = (1.3 + (3.0 * m::sqrt(u_7747)));;
        cx_7753 = (((82 - 3) as f64) - (u_7747 * 7.0));;
        cy_7754 = (((15 - 2) as f64) - (u_7747 * 15.0));;
        hi_7758 = self.f_mix_4(&self.g_CUR_7151.r().get(7), &Arr::of(vec![255.0, 255.0, 255.0]), (0.4 * (1.0 - self.g_P_7149.d[5].get())));;
        lo_7759 = self.f_mix_4(&self.g_CUR_7151.r().get(6), &self.g_CUR_7151.r().get(7), 0.35);;
        n_7749 = 64;;
        i_7748 = 0;;
        'l1: while (i_7748 < n_7749) {
            a_7750 = (((i_7748 as f64) / (n_7749 as f64)) * 6.283185307179586);;
            x_7756 = (cx_7753 + (m::cos(a_7750) * rx_7751));;
            y_7757 = (cy_7754 + (m::sin(a_7750) * ry_7752));;
            self.f_px_20_1(x_7756, y_7757, &(if (m::sin(a_7750) < 0.0) { hi_7758.clone() } else { lo_7759.clone() }), (al_7755 * 0.5));
            if (self.g_G_7133.r().nb_.r().get((((i32i((i_7748 * 4)) & i32i(63)) * 256) + 7)) > 0.42) {
                self.f_px_20_1(x_7756, (y_7757 + 1.0), &lo_7759, (al_7755 * 0.4));
            }
            if (m::abs(m::cos(a_7750)) > 0.45) {
                self.f_px_20_1((x_7756 + ((if (m::cos(a_7750) > 0.0) { (-1) } else { 1 }) as f64)), y_7757, &hi_7758, (al_7755 * 0.35));
            }
            i_7748 = i_7748 + 1;
        }
    }

    fn f_pals_1152(&self) {
        let l_g_PG_7176 = self.g_PG_7176.sl();
        let mut m_7532: i64 = 0;
        let mut j_7533: i64 = 0;
        let mut c_7534: [f64; 3] = <[f64; 3]>::u();
        let mut a_7535: R<S29> = <R<S29>>::u();
        let mut l_7536: f64 = f64::NAN;
        let mut n_7537: i64 = 0;
        let mut h_7538: i64 = 0;
        let mut t_7539: i64 = 0;
        let mut q_7540: f64 = f64::NAN;
        let mut v_7541: f64 = f64::NAN;
        let mut z_7542: i64 = 0;
        let mut z_3_10539: i64 = 0;
        let mut z_4_10540: i64 = 0;
        m_7532 = 1;;
        'l1: while (m_7532 < 15) {
            j_7533 = 0;;
            'l2: while (j_7533 < 5) {
                a_7535 = self.g_MT_7128.get(m_7532);;
                c_7534 = a_7535.d_.r().get(j_7533);;
                if a_7535.l_.get().some() {
                    z_7542 = 0;;
                    'l3: while (z_7542 < 3) {
                        { let t0 = z_7542; let t1 = vg(&c_7534, t0); let t2 = (t1 + ((vg(&a_7535.l_.r().at(j_7533), z_7542) - vg(&c_7534, z_7542)) * self.g_P_7149.d[20].get())); c_7534[t0 as usize] = t2;  };
                        z_7542 = z_7542 + 1;
                    }
                }
                if a_7535.y_.get().some() {
                    z_3_10539 = 0;;
                    'l4: while (z_3_10539 < 3) {
                        { let t3 = z_3_10539; let t4 = vg(&c_7534, t3); let t5 = (t4 + ((vg(&a_7535.y_.r().at(j_7533), z_3_10539) - vg(&c_7534, z_3_10539)) * self.g_P_7149.d[12].get())); c_7534[t3 as usize] = t5;  };
                        z_3_10539 = z_3_10539 + 1;
                    }
                }
                l_7536 = (((c_7534[0] * 0.3) + (c_7534[1] * 0.55)) + (c_7534[2] * 0.15));;
                n_7537 = (((m_7532 * 5) + j_7533) * 3);;
                l_g_PG_7176.set(n_7537, (c_7534[0] * 0.98));;
                l_g_PG_7176.set((n_7537 + 1), (c_7534[1] * 0.44));;
                l_g_PG_7176.set((n_7537 + 2), (c_7534[2] * 0.2));;
                if ((m_7532 == 8) && (self.g_P_7149.d[22].get() > 0.0)) {
                    z_4_10540 = 0;;
                    'l5: while (z_4_10540 < 3) {
                        { let t6 = z_4_10540; let t7 = vg(&c_7534, t6); let t8 = (t7 * (1.0 - (0.42 * self.g_P_7149.d[22].get()))); c_7534[t6 as usize] = t8;  };
                        z_4_10540 = z_4_10540 + 1;
                    }
                }
                if (m_7532 == 7) {
                    { let t9 = n_7537; let t10 = l_g_PG_7176.get(t9); let t11 = (t10 * 0.15); l_g_PG_7176.set(t9, t11);  };
                    { let t12 = (n_7537 + 1); let t13 = l_g_PG_7176.get(t12); let t14 = (t13 * 0.2); l_g_PG_7176.set(t12, t14);  };
                    l_g_PG_7176.seti((n_7537 + 2), 0);;
                }
                h_7538 = 0;;
                'l6: while (h_7538 < 3) {
                    if (self.g_SK_7150.r().get(h_7538)).some() {
                        q_7540 = (if (h_7538 != 0) { 0.68 } else { 0.97 });;
                        t_7539 = 0;;
                        'l7: while (t_7539 < 3) {
                            v_7541 = ((vg(&c_7534, t_7539) * q_7540) + (l_7536 * (1.0 - q_7540)));;
                            self.g_PA_7174.at(h_7538).set((n_7537 + t_7539), ((v_7541 * self.g_SK_7150.r().at(h_7538).at(3).get(t_7539)) / 255.0));;
                            self.g_PB_7175.at(h_7538).set((n_7537 + t_7539), ((v_7541 * self.g_SK_7150.r().at(h_7538).at(4).get(t_7539)) / 255.0));;
                            t_7539 = t_7539 + 1;
                        }
                    }
                    h_7538 = h_7538 + 1;
                }
                j_7533 = j_7533 + 1;
            }
            m_7532 = m_7532 + 1;
        }
    }

    fn f_shade__1153_0(&self, s_7543: &R<S3>, x_7544: i64, y_7545: i64) -> f64 {
        let mut u_7546: f64 = f64::NAN;
        let mut v_7547: f64 = f64::NAN;
        u_7546 = self.f_m1_619_1(((((x_7544 as f64) + ((y_7545 as f64) * 0.7)) - s_7543.sd_.get()) / 118.0), 1);
        v_7547 = (self.f_smooth01_150_2(u_7546, 0.02, 0.14) * (1.0 - self.f_smooth01_150_2(u_7546, 0.5, 0.62)));
        return v_7547;
    }

    fn f_row__1155(&self, s_7558: &R<S3>, y_7559: i64, hs_7560: &Arr<f64>, one_7561: bool, h0_7562: f64, ph_7563: i64, hw_7564: &Arr<f64>, gA_7565: f64, rA_7566: f64, cA_7567: f64, off_7568: i64) {
        let l_g_NN_7178 = self.g_NN_7178.sl();
        let l_g_WL_7177 = self.g_WL_7177.sl();
        let l_g_PG_7176 = self.g_PG_7176.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7569: i64 = 0;
        let mut n_7570: i64 = 0;
        let mut m_7571: i64 = 0;
        let mut x_7572: i64 = 0;
        let mut h_7573: i64 = 0;
        let mut j_7574: i64 = 0;
        let mut v_7575: i64 = 0;
        let mut r_7576: f64 = f64::NAN;
        let mut g_7577: f64 = f64::NAN;
        let mut b_7578: f64 = f64::NAN;
        let mut L_7579: f64 = f64::NAN;
        let mut q_7580: f64 = f64::NAN;
        let mut cs_7581: f64 = f64::NAN;
        let mut GL_7582: Ta<f32> = <Ta<f32>>::u();
        let mut A0_7583: Ta<f32> = <Ta<f32>>::u();
        let mut B0_7584: Ta<f32> = <Ta<f32>>::u();
        let mut sn_7585: f64 = f64::NAN;
        let mut ha_7586: f64 = f64::NAN;
        let mut sl_7587: f64 = f64::NAN;
        let mut fl_7588: f64 = f64::NAN;
        let mut ic_7589: f64 = f64::NAN;
        let mut sh_7590: f64 = f64::NAN;
        let mut bl_7591: f64 = f64::NAN;
        let mut ld_7592: f64 = f64::NAN;
        let mut ed_7593: f64 = f64::NAN;
        let mut n_2_10548: i64 = 0;
        let mut v_3_10551: f64 = f64::NAN;
        let mut v_4_10552: f64 = f64::NAN;
        let mut v_5_10553: f64 = f64::NAN;
        let mut v_6_10554: f64 = f64::NAN;
        let mut v_7_10555: f64 = f64::NAN;
        let mut v_8_10556: f64 = f64::NAN;
        let mut v_9_10557: f64 = f64::NAN;
        let mut L_2_10563: f64 = f64::NAN;
        let mut q_2_10565: f64 = f64::NAN;
        i_7569 = (y_7559 * 128);
        GL_7582 = self.g_G_7133.r().L_.r().getf(h0_7562);
        A0_7583 = self.g_PA_7174.getf(h0_7562);
        B0_7584 = self.g_PB_7175.getf(h0_7562);
        sn_7585 = self.g_P_7149.d[22].get();
        ha_7586 = self.g_P_7149.d[23].get();
        sl_7587 = (self.g_P_7149.d[21].get() * 0.62);
        fl_7588 = self.g_P_7149.d[24].get();
        ic_7589 = self.g_P_7149.d[25].get();
        sh_7590 = self.g_P_7149.d[26].get();
        bl_7591 = self.g_P_7149.d[0].get();
        ld_7592 = (1.0 - self.g_P_7149.d[27].get());
        ed_7593 = self.g_P_7149.d[6].get();
        x_7572 = 0;;
        'l1: while (x_7572 < 128) {
            'c1: {
                m_7571 = self.g_G_7133.r().m_.r().geti(i_7569);;
                if (!(m_7571 != 0) || (self.g_G_7133.r().lv_.r().geti(i_7569) != 0)) {
                    l_g_NN_7178.seti(i_7569, 0);;
                    break 'c1;
                }
                if ((m_7571 == 7) || (self.g_G_7133.r().fl_.r().get(i_7569) < fl_7588)) {
                    if ((m_7571 == 7) && (self.g_G_7133.r().ic_.r().get(i_7569) < (ic_7589 * 0.8))) {
                        n_7570 = (57 + (if (self.g_G_7133.r().ic_.r().get(i_7569) > ((ic_7589 * 0.8) - 0.07)) { 1 } else { 0 }));;
                    } else {
                        v_7575 = l_g_WL_7177.geti((i32i((self.g_G_7133.r().ph_.r().geti(i_7569) - ph_7563)) & i32i(31)));;
                        n_7570 = (35 + v_7575);;
                        if (m_7571 != 7) {
                            n_7570 = (if ((self.g_G_7133.r().fl_.r().get(i_7569) > (fl_7588 - 0.1)) && (sl_7587 > 0.1)) { 58 } else { (36 + (i32i(v_7575) >> (1 & 31))) });;
                        }
                    }
                } else {
                    if (self.g_G_7133.r().sn_.r().get(i_7569) < sn_7585) {
                        n_7570 = (45 + 4.min((2 + (i32i((self.g_G_7133.r().sh_.r().geti(i_7569) + 1)) >> (1 & 31)))));;
                    } else {
                        if (self.g_G_7133.r().sl_.r().get(i_7569) < sl_7587) {
                            n_7570 = (50 + 4.min((1 + self.g_G_7133.r().sh_.r().geti(i_7569))));;
                        } else {
                            if (self.g_G_7133.r().ha_.r().get(i_7569) < ha_7586) {
                                n_7570 = (47 + (i32i(self.g_G_7133.r().sh_.r().geti(i_7569)) >> (1 & 31)));;
                            } else {
                                n_7570 = ((m_7571 * 5) + self.g_G_7133.r().sh_.r().geti(i_7569));;
                                if ((m_7571 == 4) && (bl_7591 > 0.15)) {
                                    v_3_10551 = self.g_G_7133.r().nb_.r().get((((i32i((y_7559 * 2)) & i32i(63)) * 256) + (i32i((((x_7572 * 2) - off_7568) - (y_7559 * 3))) & i32i(255))));;
                                    if (v_3_10551 > (0.66 - (bl_7591 * 0.08))) {
                                        n_7570 = 24.min((n_7570 + 2));;
                                    } else {
                                        if (v_3_10551 < (0.3 + (bl_7591 * 0.06))) {
                                            n_7570 = 20.max((n_7570 - 1));;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_NN_7178.seti(i_7569, n_7570);;
                j_7574 = n_7570;;
                n_7570 = (n_7570 * 3);;
                r_7576 = { let a_ = { let a_ = 0.0; b_7578 = a_; a_ }; g_7577 = a_; a_ };;
                cs_7581 = (if (sh_7590 > 0.01) { (1.0 - ((sh_7590 * 0.85) * self.f_shade__1153_0(&s_7558, x_7572, y_7559))) } else { 1.0 });;
                if one_7561 {
                    L_7579 = ((GL_7582.get(i_7569) * cs_7581) * (if tr(h0_7562) { 1.0 } else { ld_7592 }));;
                    q_7580 = (1.0 - L_7579);;
                    r_7576 = ((A0_7583.get(n_7570) * q_7580) + (B0_7584.get(n_7570) * L_7579));;
                    g_7577 = ((A0_7583.get((n_7570 + 1)) * q_7580) + (B0_7584.get((n_7570 + 1)) * L_7579));;
                    b_7578 = ((A0_7583.get((n_7570 + 2)) * q_7580) + (B0_7584.get((n_7570 + 2)) * L_7579));;
                } else {
                    h_7573 = 0;;
                    'l2: while (h_7573 < hs_7560.len()) {
                        v_4_10552 = hs_7560.get(h_7573);;
                        L_2_10563 = ((self.g_G_7133.r().L_.r().atf(v_4_10552).get(i_7569) * cs_7581) * (if tr(v_4_10552) { 1.0 } else { ld_7592 }));;
                        q_2_10565 = hw_7564.getf(v_4_10552);;
                        r_7576 = (r_7576 + (q_2_10565 * ((self.g_PA_7174.atf(v_4_10552).get(n_7570) * (1.0 - L_2_10563)) + (self.g_PB_7175.atf(v_4_10552).get(n_7570) * L_2_10563))));;
                        g_7577 = (g_7577 + (q_2_10565 * ((self.g_PA_7174.atf(v_4_10552).get((n_7570 + 1)) * (1.0 - L_2_10563)) + (self.g_PB_7175.atf(v_4_10552).get((n_7570 + 1)) * L_2_10563))));;
                        b_7578 = (b_7578 + (q_2_10565 * ((self.g_PA_7174.atf(v_4_10552).get((n_7570 + 2)) * (1.0 - L_2_10563)) + (self.g_PB_7175.atf(v_4_10552).get((n_7570 + 2)) * L_2_10563))));;
                        h_7573 = h_7573 + 1;
                    }
                }
                v_5_10553 = self.g_G_7133.r().gl_.r().get(i_7569);;
                if (v_5_10553 > 0.02) {
                    v_6_10554 = ((((i64f(m::floor(((v_5_10553 * 14.0) + 0.5))) as f64) / 14.0) * gA_7565) * (if (cs_7581 < 1.0) { (2.0 - cs_7581) } else { 1.0 }));;
                    r_7576 = (r_7576 + (l_g_PG_7176.get(n_7570) * v_6_10554));;
                    g_7577 = (g_7577 + (l_g_PG_7176.get((n_7570 + 1)) * v_6_10554));;
                    b_7578 = (b_7578 + (l_g_PG_7176.get((n_7570 + 2)) * v_6_10554));;
                }
                if (m_7571 == 7) {
                    v_7_10555 = self.g_G_7133.r().rf_.r().get(i_7569);;
                    if (v_7_10555 > 0.04) {
                        v_7_10555 = (v_7_10555 * (rA_7566 * (if ((j_7574 == 37) || (j_7574 == 38)) { 1.0 } else { (if (j_7574 == 36) { 0.72 } else { (if (j_7574 > 50) { 0.35 } else { 0.4 }) }) })));;
                        v_8_10556 = ((i64f(m::floor(((v_7_10555 * 10.0) + 0.5))) as f64) / 10.0);;
                        r_7576 = (r_7576 + ((255.0 - r_7576) * v_8_10556));;
                        g_7577 = (g_7577 + ((((if (v_8_10556 > 0.6) { 140 } else { 96 }) as f64) - g_7577) * v_8_10556));;
                        b_7578 = (b_7578 + ((60.0 - b_7578) * v_8_10556));;
                    }
                } else {
                    if (((cA_7567 > 0.02) && tr(self.g_G_7133.r().ck_.r().get(i_7569))) && (j_7574 < 45)) {
                        v_9_10557 = (cA_7567 * (0.45 + (0.55 * self.g_G_7133.r().nb_.r().get((((i32i(((y_7559 * 2) + (i32i(ph_7563) >> (2 & 31)))) & i32i(63)) * 256) + (i32i((x_7572 * 2)) & i32i(255)))))));;
                        r_7576 = (r_7576 + ((255.0 - r_7576) * v_9_10557));;
                        g_7577 = (g_7577 + ((104.0 - g_7577) * v_9_10557));;
                        b_7578 = (b_7578 + ((44.0 - b_7578) * v_9_10557));;
                    }
                }
                if (((ed_7593 > 0.01) && ((m_7571 == 5) || (m_7571 == 2))) && (self.g_G_7133.r().m_.r().geti((i_7569 - 128)) != m_7571)) {
                    r_7576 = (r_7576 + (((255.0 - r_7576) * ed_7593) * 0.5));;
                    g_7577 = (g_7577 + (((226.0 - g_7577) * ed_7593) * 0.5));;
                    b_7578 = (b_7578 + (((216.0 - b_7578) * ed_7593) * 0.5));;
                }
                n_2_10548 = (i_7569 * 3);;
                l_g_fb_5.set(n_2_10548, (if (r_7576 > 255.0) { 255.0 } else { r_7576 }));;
                l_g_fb_5.set((n_2_10548 + 1), (if (g_7577 > 255.0) { 255.0 } else { g_7577 }));;
                l_g_fb_5.set((n_2_10548 + 2), (if (b_7578 > 255.0) { 255.0 } else { b_7578 }));;
            }
            x_7572 = x_7572 + 1; i_7569 = i_7569 + 1;
        }
    }

    fn f_land_1154(&self, k_7548: &R<S6>, s_7549: &R<S3>) {
        let mut h_7550: i64 = 0;
        let mut hs_7551: Arr<f64> = <Arr<f64>>::u();
        let mut ph_7552: i64 = 0;
        let mut hw_7553: Arr<f64> = <Arr<f64>>::u();
        let mut gA_7554: f64 = f64::NAN;
        let mut y_7555: i64 = 0;
        let mut rA_7556: f64 = f64::NAN;
        let mut cA_7557: f64 = f64::NAN;
        hs_7551 = Arr::<f64>::of(vec![]);
        ph_7552 = i64f(m::floor(s_7549.wp_.get()));
        hw_7553 = s_7549.hw_.get();
        gA_7554 = ((((((0.2 * hw_7553.get(0)) + (0.85 * hw_7553.get(1))) + (1.15 * hw_7553.get(2))) * self.g_BR_7153.get()) * (1.12 - (self.g_P_7149.d[18].get() * 0.3))) * (1.0 + (0.2 * self.g_P_7149.d[19].get())));
        rA_7556 = ((((((0.42 * hw_7553.get(0)) + (0.95 * hw_7553.get(1))) + (1.05 * hw_7553.get(2))) * self.g_BR_7153.get()) * (1.0 - (0.35 * self.g_P_7149.d[11].get()))) * (1.0 - (0.3 * self.g_P_7149.d[0].get())));
        cA_7557 = (m::max(0.0, (((((hw_7553.get(1) * 0.3) + (hw_7553.get(2) * 0.6)) + ((0.25 * self.g_P_7149.d[12].get()) * hw_7553.get(0))) - (0.55 * self.g_P_7149.d[20].get())) - (0.3 * self.g_P_7149.d[21].get()))) * (0.8 + (0.2 * m::sin((k_7548.t_.get() * 0.8)))));
        self.f_pals_1152();
        h_7550 = 0;;
        'l1: while (h_7550 < 3) {
            if (hw_7553.get(h_7550) > 0.001) {
                let _ = hs_7551.push((h_7550 as f64));
            }
            h_7550 = h_7550 + 1;
        }
        y_7555 = 13;;
        'l2: while (y_7555 < 64) {
            self.f_row__1155(&s_7549, y_7555, &hs_7551, (hs_7551.len() == 1), hs_7551.get(0), ph_7552, &hw_7553, gA_7554, rA_7556, cA_7557, i64f(m::floor((s_7549.gt_.get() * 260.0))));
            y_7555 = y_7555 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_plates_1159(&self, t_7623: f64) {
        self.g_PN_7189.set(Arr::<R<S31>>::of(vec![]));;
        self.g_PLT_7188.clone().for_each(|b0_: [f64; 7], b1_: i64| { let mut p_7624: [f64; 7] = b0_; let mut n_7625: i64 = b1_;         let mut s_7626: f64 = f64::NAN;
        let mut i_7627: i64 = 0;
        let mut a_7628: f64 = f64::NAN;
        let mut k_7629: f64 = f64::NAN;
        let mut E_7630: Arr<f64> = <Arr<f64>>::u();
        let mut ro_7631: f64 = f64::NAN;
        let mut w_7632: f64 = f64::NAN;
        s_7626 = (self.f_m1_619_1((p_7624[0] + t_7623), 64) - 8.0);
        k_7629 = (self.f_smooth01_150_4(s_7626, (-8), 5) * self.g_P_7149.d[37].get());
        E_7630 = self.g_PLE_7190.get(n_7625);
        ro_7631 = (p_7624[4] + (p_7624[5] * t_7623));
        w_7632 = (10.5 + (7.5 * self.f_clamp_2_0((s_7626 / 48.0), 0, 1)));
        if (k_7629 < 0.12) {
            return;
        }
        if !E_7630.clone().some() {
            E_7630 = { let t0 = n_7625; let t1 = Arr::<f64>::of(vec![]); self.g_PLE_7190.set(t0, t1.clone()); t1 };; i_7627 = 0;;
            'l1: while ((i_7627 as f64) < p_7624[6]) {
                a_7628 = ((((i_7627 as f64) + (0.5 * self.f_hsh_615_0((((n_7625 * 7) as f64) + ((i_7627 as f64) * 3.1))))) / p_7624[6]) * 6.283185307179586);;
                let _ = { let t2 = E_7630.clone(); t2.push(m::cos(a_7628)); t2.push(m::sin(a_7628)); t2.push((0.62 + (0.56 * self.f_hsh_615_0((((n_7625 * 5) as f64) + ((i_7627 as f64) * 1.7)))))); t2.len() };
                i_7627 = i_7627 + 1;
            }
        }
        let _ = self.g_PN_7189.get().push(R::new(S31 { s_: Cell::new(s_7626), v_: Cell::new((p_7624[1] * w_7632)), a_: Cell::new((1.0 / (p_7624[2] * k_7629))), b_: Cell::new((1.0 / (p_7624[3] * k_7629))), c_: Cell::new(m::cos(ro_7631)), d_: Cell::new(m::sin(ro_7631)), E_: JC::new(E_7630.clone()), r_: Cell::new((m::min(p_7624[2], p_7624[3]) * k_7629)), R_: Cell::new((((p_7624[2] * k_7629) * 1.35) + 2.0)), n_: Cell::new((n_7625 as f64)), f_: Cell::new(self.f_hsh_615_0(((n_7625 as f64) * 3.3))) }));
 });
    }

    fn f_plate_1161(&self, s_7633: f64, v_7634: f64) -> f64 {
        let mut i_7635: i64 = 0;
        let mut j_7636: i64 = 0;
        let mut p_7637: R<S31> = <R<S31>>::u();
        let mut x_7638: f64 = f64::NAN;
        let mut y_7639: f64 = f64::NAN;
        let mut X_7640: f64 = f64::NAN;
        let mut Y_7641: f64 = f64::NAN;
        let mut d_7642: f64 = f64::NAN;
        let mut m_7643: f64 = f64::NAN;
        let mut E_7644: Arr<f64> = <Arr<f64>>::u();
        let mut best_7645: f64 = f64::NAN;
        let mut d_3_10593: f64 = f64::NAN;
        let mut d_4_10594: f64 = f64::NAN;
        best_7645 = -99.0;
        i_7635 = 0;;
        'l1: while (i_7635 < self.g_PN_7189.r().len()) {
            'c1: {
                p_7637 = self.g_PN_7189.r().get(i_7635);;
                x_7638 = (s_7633 - p_7637.s_.get());;
                y_7639 = (v_7634 - p_7637.v_.get());;
                if ((((x_7638 > p_7637.R_.get()) || (x_7638 < (-p_7637.R_.get()))) || (y_7639 > p_7637.R_.get())) || (y_7639 < (-p_7637.R_.get()))) {
                    break 'c1;
                }
                X_7640 = (((x_7638 * p_7637.c_.get()) + (y_7639 * p_7637.d_.get())) * p_7637.a_.get());;
                Y_7641 = (((y_7639 * p_7637.c_.get()) - (x_7638 * p_7637.d_.get())) * p_7637.b_.get());;
                E_7644 = p_7637.E_.get();;
                m_7643 = -9.0;;
                j_7636 = 0;;
                'l2: while (j_7636 < E_7644.len()) {
                    d_7642 = (((X_7640 * E_7644.get(j_7636)) + (Y_7641 * E_7644.get((j_7636 + 1)))) - E_7644.get((j_7636 + 2)));;
                    if (d_7642 > m_7643) {
                        m_7643 = d_7642;;
                    }
                    j_7636 = (j_7636 + 3);;
                }
                m_7643 = (m_7643 * p_7637.r_.get());;
                if (m_7643 > 1.5) {
                    break 'c1;
                }
                if (m_7643 > 0.0) {
                    best_7645 = m::max(best_7645, (if (m_7643 < 0.8) { 5.4 } else { 8.4 }));;
                } else {
                    if (m_7643 > (-0.9)) {
                        return (if (Y_7641 < 0.1) { 3.25 } else { 3.0 });
                    } else {
                        if (p_7637.r_.get() > 3.1) {
                            d_3_10593 = (((((X_7640 + 0.35) - (0.5 * p_7637.f_.get())) + (0.55 * Y_7641)) + (0.12 * m::sin(((Y_7641 * 7.0) + p_7637.n_.get())))) / p_7637.a_.get());;
                            if (d_3_10593 < 0.0) {
                                d_3_10593 = (-d_3_10593);;
                            }
                            if (d_3_10593 < 1.1) {
                                return 5.0;
                            }
                            if ((p_7637.r_.get() > 4.4) && (X_7640 > (0.2 - (0.5 * p_7637.f_.get())))) {
                                d_4_10594 = (((Y_7641 - 0.15) + (0.5 * X_7640)) / p_7637.b_.get());;
                                if (d_4_10594 < 0.0) {
                                    d_4_10594 = (-d_4_10594);;
                                }
                                if (d_4_10594 < 1.1) {
                                    return 4.0;
                                }
                            }
                        }
                        return ((if (Y_7641 < 0.25) { 0.5 } else { 0.0 }) + ((if (Y_7641 < (-0.25)) { 2 } else { (if ((i32f(p_7637.n_.get()) & i32i(1)) != 0) { 1 } else { 0 }) }) as f64));
                    }
                }
            }
            i_7635 = i_7635 + 1;
        }
        return best_7645;
    }

    fn f_shade__1153_1(&self, s_7543: &R<S3>, x_7544: f64, y_7545: f64) -> f64 {
        let mut u_7546: f64 = f64::NAN;
        let mut v_7547: f64 = f64::NAN;
        u_7546 = self.f_m1_619_1((((x_7544 + (y_7545 * 0.7)) - s_7543.sd_.get()) / 118.0), 1);
        v_7547 = (self.f_smooth01_150_2(u_7546, 0.02, 0.14) * (1.0 - self.f_smooth01_150_2(u_7546, 0.5, 0.62)));
        return v_7547;
    }

    fn f_lava_1162(&self, k_7646: &R<S6>, s_7647: &R<S3>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut LP_7648: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut n_7649: i64 = 0;
        let mut i_7650: i64 = 0;
        let mut q_7651: R<S17> = <R<S17>>::u();
        let mut t_7652: f64 = f64::NAN;
        let mut h_7653: f64 = f64::NAN;
        let mut u_7654: f64 = f64::NAN;
        let mut z_7655: f64 = f64::NAN;
        let mut j_7656: i64 = 0;
        let mut ft_7657: f64 = f64::NAN;
        let mut g_7658: f64 = f64::NAN;
        let mut c_7659: [f64; 4] = <[f64; 4]>::u();
        let mut a_7660: f64 = f64::NAN;
        let mut b_7661: f64 = f64::NAN;
        let mut nb_7662: Ta<f32> = <Ta<f32>>::u();
        let mut pe_7663: Ta<f32> = <Ta<f32>>::u();
        let mut pc_7664: Ta<f32> = <Ta<f32>>::u();
        let mut cl_7665: f64 = f64::NAN;
        let mut w1_7666: f64 = f64::NAN;
        let mut w2_7667: f64 = f64::NAN;
        let mut ct_7668: f64 = f64::NAN;
        let mut sk_7669: f64 = f64::NAN;
        let mut ht_7670: f64 = f64::NAN;
        let mut dk_7671: i64 = 0;
        let mut sh_7672: f64 = f64::NAN;
        let mut WD_7673: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut QN_7674: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut rp_7675: f64 = f64::NAN;
        let mut sg_7676: f64 = f64::NAN;
        let mut nr_7677: f64 = f64::NAN;
        let mut sp_7678: f64 = f64::NAN;
        let mut tm_7679: f64 = f64::NAN;
        let mut snw_7680: f64 = f64::NAN;
        let mut f_7681: f64 = f64::NAN;
        let mut i_3_10596: i64 = 0;
        let mut u_3_10598: f64 = f64::NAN;
        let mut u_4_10599: f64 = f64::NAN;
        let mut z_2_10604: f64 = f64::NAN;
        let mut a_3_10607: f64 = f64::NAN;
        let mut a_4_10608: f64 = f64::NAN;
        let mut a_5_10609: f64 = f64::NAN;
        let mut a_6_10610: f64 = f64::NAN;
        let mut a_7_10611: f64 = f64::NAN;
        let mut a_8_10612: f64 = f64::NAN;
        let mut a_9_10613: f64 = f64::NAN;
        let mut a_10_10614: f64 = f64::NAN;
        let mut j_2_10616: i64 = 0;
        let mut j_3_10617: f64 = f64::NAN;
        let mut c_3_10620: [f64; 3] = <[f64; 3]>::u();
        let mut c_4_10621: Arr<f64> = <Arr<f64>>::u();
        let mut b_3_10623: f64 = f64::NAN;
        LP_7648 = self.g_G_7133.r().la_.get();
        n_7649 = LP_7648.len();
        t_7652 = s_7647.lf_.get();
        ft_7657 = s_7647.ft_.get();
        nb_7662 = self.g_G_7133.r().nb_.get();
        pe_7663 = self.g_G_7133.r().pe_.get();
        pc_7664 = self.g_G_7133.r().pc_.get();
        cl_7665 = self.g_P_7149.d[28].get();
        w1_7666 = self.g_P_7149.d[29].get();
        w2_7667 = self.g_P_7149.d[30].get();
        ct_7668 = self.g_P_7149.d[31].get();
        sk_7669 = self.g_P_7149.d[32].get();
        ht_7670 = self.g_P_7149.d[33].get();
        sh_7672 = self.g_P_7149.d[26].get();
        WD_7673 = Arr::<[f64; 4]>::of(vec![]);
        QN_7674 = Arr::<[f64; 3]>::of(vec![]);
        rp_7675 = self.g_P_7149.d[34].get();
        sg_7676 = self.g_P_7149.d[35].get();
        nr_7677 = (self.g_P_7149.d[14].get() * 0.44);
        sp_7678 = self.g_P_7149.d[36].get();
        tm_7679 = k_7646.t_.get();
        snw_7680 = self.g_P_7149.d[22].get();
        self.f_plates_1159(t_7652);
        if (self.g_P_7149.d[16].get() > 0.02) {
            self.g_WOUND_7193.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut w_7682: [f64; 4] = b0_;         let mut u_7683: f64 = f64::NAN;
        let mut r_7684: f64 = f64::NAN;
        let mut h_7685: f64 = f64::NAN;
        u_7683 = self.f_m1_619_1(((tm_7679 / 11.0) + w_7682[3]), 1);
        r_7684 = (((w_7682[2] * self.g_P_7149.d[16].get()) * self.f_smooth01_150_3(u_7683, 0, 0.16)) * (1.0 - (0.5 * self.f_smooth01_150_2(u_7683, 0.3, 0.75))));
        h_7685 = (10.0 - (9.0 * self.f_smooth01_150_2(u_7683, 0.12, 0.75)));
        if (u_7683 < 0.75) {
            let _ = WD_7673.push([w_7682[0], (w_7682[1] + (u_7683 * 4.0)), r_7684, h_7685]);
        }
 });
        }
        if (self.g_P_7149.d[15].get() > 0.02) {
            i_7650 = 0;;
            'l1: while (i_7650 < 3) {
                u_7654 = (self.f_m1_619_1((((tm_7679 / 7.5) + self.g_WV_7213.at(i_7650)[1]) - 0.79), 1) * 7.5);;
                let _ = QN_7674.clone().push([(55.0 - ((self.g_WV_7213.at(i_7650)[0] - 56.0) * 0.6)), self.g_WV_7213.at(i_7650)[0], (((self.g_P_7149.d[15].get() * 1.35) * self.f_smooth01_150_3(u_7654, 0, 0.35)) * (1.0 - self.f_smooth01_150_2(u_7654, 1.2, 4.6)))]);
                i_7650 = i_7650 + 1;
            }
        }
        i_3_10596 = 0;;
        'l2: while (i_3_10596 < n_7649) {
            q_7651 = LP_7648.get(i_3_10596);;
            h_7653 = -99.0;;
            dk_7671 = 0;;
            if ((q_7651.k_.get() == 0.0) || (q_7651.k_.get() > 3.0)) {
                u_3_10598 = self.f_m1_619_1((((q_7651.s_.get() * (if tr(q_7651.k_.get()) { 0.62 } else { 0.9 })) - (t_7652 * (if tr(q_7651.k_.get()) { 1.1 } else { 1.6 }))) + (q_7651.e_.get() * 1.5)), 7);;
                g_7658 = ((6.0 + ((if (u_3_10598 < 3.5) { u_3_10598 } else { (7.0 - u_3_10598) }) * 1.05)) + (if (q_7651.e_.get() > 0.5) { 0.6 } else { (-0.5) }));;
                if ((q_7651.k_.get() != 4.0) && (q_7651.e_.get() < 0.25)) {
                    g_7658 = (g_7658 - 1.4);;
                }
                if (q_7651.k_.get() == 5.0) {
                    g_7658 = (g_7658 - (q_7651.u_.get() * (3.6 - (1.6 * sg_7676))));;
                }
                z_7655 = (((i32i(i64f(m::floor(((q_7651.s_.get() * 2.0) - (t_7652 * 2.0))))) & i32i(255)) + ((i32f((q_7651.v_.get() * 2.0)) & i32i(63)) * 256)) as f64);;
            } else {
                if (q_7651.k_.get() == 2.0) {
                    z_2_10604 = self.g_G_7133.r().ft_.r().getf((((((i32i(i64f(m::floor((((q_7651.y_.get() - 34.0) * (1.1 - ((q_7651.y_.get() - 34.0) * 0.02))) - (ft_7657 * (0.85 + (0.1 * q_7651.n_.get()))))))) & i32i(127)) * 48) as f64) + (q_7651.n_.get() * 9.0)) + ((i64f(m::round((q_7651.u_.get() * 1.4))) + 2) as f64)));;
                    g_7658 = (((4.9 + (m::sqrt(m::max(0.0, q_7651.e_.get())) * 3.6)) + ((z_2_10604 - 0.5) * 5.0)) - ((q_7651.y_.get() - 34.0) * 0.08));;
                    if ((q_7651.e_.get() < 0.25) && (q_7651.y_.get() < 47.0)) {
                        g_7658 = m::min(g_7658, 5.4);;
                    }
                    if (q_7651.y_.get() > 46.0) {
                        g_7658 = m::max(g_7658, (6.0 + (z_2_10604 * 3.2)));;
                    }
                    z_7655 = (((i32i(i64f(m::floor((((q_7651.y_.get() * 1.2) - (ft_7657 * 0.4)) + (q_7651.n_.get() * 40.0))))) & i32i(255)) as f64) + (q_7651.z_.get() * 256.0));;
                } else {
                    u_4_10599 = self.f_m1_619_1((((q_7651.s_.get() * 0.3) - (t_7652 * 0.9)) + (nb_7662.get((((i32f((q_7651.v_.get() * 2.0)) & i32i(63)) * 256) + (i32i(i64f(m::floor(((q_7651.s_.get() * 1.5) - (t_7652 * 1.5))))) & i32i(255)))) * 6.0)), 6);;
                    g_7658 = ((((6.0 + ((if (u_4_10599 < 3.0) { u_4_10599 } else { (6.0 - u_4_10599) }) * 1.05)) + (if (q_7651.e_.get() > 0.45) { 0.5 } else { 0.0 })) - (if (q_7651.e_.get() < 0.12) { 1.4 } else { 0.0 })) - (if tr(q_7651.b_.get()) { (q_7651.u_.get() * 0.6) } else { 0.0 }));;
                    z_7655 = (((i32i(i64f(m::floor((q_7651.s_.get() - t_7652)))) & i32i(255)) as f64) + (q_7651.v_.get() * 256.0));;
                    if tr(q_7651.b_.get()) {
                        h_7653 = self.f_plate_1161(q_7651.s_.get(), (q_7651.v_.get() - 32.0));;
                    }
                }
            }
            g_7658 = (g_7658 + ht_7670);;
            if (sh_7672 > 0.01) {
                g_7658 = (g_7658 + ((sh_7672 * 2.4) * self.f_shade__1153_1(&s_7647, q_7651.x_.get(), q_7651.y_.get())));;
            }
            if (rp_7675 > 0.02) {
                a_7660 = (if (q_7651.k_.get() == 2.0) { 0.0 } else { m::sin((q_7651.r1_.get() - (tm_7679 * 5.5))) });;
                if (a_7660 > 0.62) {
                    g_7658 = (g_7658 + (1.8 * rp_7675));;
                } else {
                    g_7658 = (g_7658 - (0.4 * rp_7675));;
                }
                if (q_7651.e_.get() < 0.24) {
                    g_7658 = m::max(g_7658, (g_7658 + ((9.0 - g_7658) * rp_7675)));;
                }
            }
            if (sg_7676 > 0.02) {
                a_3_10607 = self.f_m1_619_1((s_7647.sf_.get() - q_7651.p_.get()), 58);;
                if (a_3_10607 < 17.0) {
                    g_7658 = (g_7658 + ((sg_7676 * 3.0) * (1.0 - (a_3_10607 / 17.0))));;
                }
            }
            if (g_7658 < 4.0) {
                g_7658 = 4.0;;
            } else {
                if (g_7658 > 10.0) {
                    g_7658 = 10.0;;
                }
            }
            f_7681 = ((nb_7662.getf(z_7655) - 0.25) * 2.0);;
            if ((h_7653 > -9.0) && ((h_7653 < 3.5) || (f_7681 > cl_7665))) {
                g_7658 = h_7653;;
                if ((((h_7653 < 3.0) && (h_7653 > 1.99)) && ((h_7653 % 1.0) == 0.0)) && (self.g_P_7149.d[13].get() < 0.5)) {
                    g_7658 = 2.0;;
                }
            } else {
                if (f_7681 < (if tr(q_7651.b_.get()) { cl_7665 } else { ((cl_7665 * 2.0) - 1.0) })) {
                    a_4_10608 = m::min((pe_7663.getf(z_7655) - w1_7666), ((pc_7664.getf(z_7655) - w2_7667) * 1.3));;
                    if (a_4_10608 < 0.0) {
                        g_7658 = ((ct_7668 + (if (a_4_10608 < (-0.7)) { 0.8 } else { 0.0 })) - (if (q_7651.k_.get() == 2.0) { 0.4 } else { 0.0 }));;
                    } else {
                        if ((cl_7665 < 0.97) && (f_7681 > (cl_7665 - 0.1))) {
                            g_7658 = m::min(g_7658, 4.6);;
                        } else {
                            g_7658 = ((sk_7669 + ((if (nb_7662.get((i32f((z_7655 + 77.0)) & i32i(16383))) > 0.52) { 1 } else { 0 }) as f64)) + (if ((a_4_10608 < 0.6) && (ct_7668 > 6.0)) { 0.7 } else { 0.0 }));;
                        }
                    }
                }
            }
            if ((sp_7678 > 0.02) && (g_7658 >= 3.0)) {
                a_5_10609 = ((tm_7679 * 0.42) + q_7651.hs_.get());;
                a_5_10609 = (a_5_10609 - (i64f(m::floor(a_5_10609)) as f64));;
                if (a_5_10609 < (0.34 * sp_7678)) {
                    g_7658 = (if (a_5_10609 < (0.2 * sp_7678)) { 1.0 } else { 3.4 });;
                }
            }
            if ((((nr_7677 > 0.01) && (q_7651.k_.get() != 0.0)) && (q_7651.k_.get() != 5.0)) && (((q_7651.k_.get() != 2.0) || ((q_7651.n_.get() == 0.0) && (q_7651.u_.get() < 0.0))) || ((q_7651.n_.get() == 3.0) && (q_7651.u_.get() > 0.0)))) {
                a_6_10610 = ((nr_7677 * (if (q_7651.k_.get() == 2.0) { 0.75 } else { (if (q_7651.k_.get() == 4.0) { 0.8 } else { 1.0 }) })) * (0.7 + (0.7 * q_7651.r2_.get())));;
                if (q_7651.e_.get() < a_6_10610) {
                    dk_7671 = (if (q_7651.e_.get() < (a_6_10610 - 0.09)) { 1 } else { 2 });;
                }
            }
            j_7656 = 0;;
            'l3: while (j_7656 < WD_7673.len()) {
                'c3: {
                    c_7659 = WD_7673.get(j_7656);;
                    a_7_10611 = (q_7651.x_.get() - c_7659[0]);;
                    b_7661 = (q_7651.y_.get() - c_7659[1]);;
                    if ((a_7_10611 > 16.0) || (a_7_10611 < -16.0)) {
                        break 'c3;
                    }
                    if (q_7651.k_.get() == 2.0) {
                        a_7_10611 = (a_7_10611 * 1.9);;
                    } else {
                        b_7661 = ((b_7661 + (a_7_10611 * 0.28)) * 2.3);;
                    }
                    a_8_10612 = (m::sqrt(((a_7_10611 * a_7_10611) + (b_7661 * b_7661))) + ((nb_7662.get((((i32f((q_7651.y_.get() * 4.0)) & i32i(63)) * 256) + (i32f(((q_7651.x_.get() * 3.0) + ((j_7656 * 50) as f64))) & i32i(255)))) - 0.5) * 11.0));;
                    if (a_8_10612 < c_7659[2]) {
                        g_7658 = m::max(g_7658, (c_7659[3] - (m::max(0.0, a_8_10612) * 0.6)));;
                    }
                }
                j_7656 = j_7656 + 1;
            }
            if (tr(q_7651.b_.get()) && (QN_7674.len() != 0)) {
                j_2_10616 = 0;;
                'l4: while (j_2_10616 < 3) {
                    'c4: {
                        c_3_10620 = QN_7674.get(j_2_10616);;
                        if (c_3_10620[2] < 0.03) {
                            break 'c4;
                        }
                        a_9_10613 = (q_7651.x_.get() - c_3_10620[0]);;
                        b_3_10623 = ((q_7651.y_.get() - c_3_10620[1]) * 1.4);;
                        a_10_10614 = ((c_3_10620[2] * (1.25 - (m::sqrt(((a_9_10613 * a_9_10613) + (b_3_10623 * b_3_10623))) / 17.0))) + ((q_7651.r3_.get() * 0.5) * c_3_10620[2]));;
                        if (a_10_10614 > 0.04) {
                            g_7658 = (g_7658 - (a_10_10614 * 11.0));;
                            if (g_7658 < (-0.5)) {
                                dk_7671 = 1;;
                            }
                        }
                    }
                    j_2_10616 = j_2_10616 + 1;
                }
            }
            j_3_10617 = (q_7651.i_.get() * 3.0);;
            if (dk_7671 == 1) {
                c_4_10621 = (if ((snw_7680 > 0.3) && (nb_7662.get((((i32f((q_7651.y_.get() * 7.0)) & i32i(63)) * 256) + (i32f(((q_7651.x_.get() * 5.0) + (i64f(m::floor((tm_7679 * 2.0))) as f64))) & i32i(255)))) > 0.66)) { self.g_HR_7186.r().get(14) } else { self.g_HR_7186.r().get(11) });;
            } else {
                if (dk_7671 == 2) {
                    c_4_10621 = self.g_HR_7186.r().get(4);;
                } else {
                    if ((((((snw_7680 > 0.02) && (g_7658 < 3.5)) && (h_7653 > -9.0)) && (h_7653 < 3.5)) && tr((h_7653 % 1.0))) && (((if (h_7653 > 3.0) { 0.55 } else { 0.2 }) + (nb_7662.getf(z_7655) * 0.6)) < (snw_7680 * 0.8))) {
                        c_4_10621 = self.g_HR_7186.r().get((if (h_7653 > 1.9) { 12 } else { 13 }));;
                    } else {
                        c_4_10621 = self.g_HR_7186.r().get((if (g_7658 < 0.0) { 0 } else { (if (g_7658 > 10.0) { 10 } else { (i32f(g_7658) | i32i(0)) }) }));;
                    }
                }
            }
            l_g_fb_5.setf(j_3_10617, c_4_10621.get(0));;
            l_g_fb_5.setf((j_3_10617 + 1.0), c_4_10621.get(1));;
            l_g_fb_5.setf((j_3_10617 + 2.0), c_4_10621.get(2));;
            i_3_10596 = i_3_10596 + 1;
        }
    }

    fn f_onLava_1168(&self, x_7714: f64, y_7715: f64) -> i64 {
        let mut x_2_10639: i64 = 0;
        let mut y_2_10640: i64 = 0;
        x_2_10639 = i64f(m::round(x_7714));;
        y_2_10640 = i64f(m::round(y_7715));;
        return { let t0 = ({ let t1 = { let t2 = { let t3 = (x_2_10639 >= 0); if t3 { (x_2_10639 < 128) } else { t3 } }; if t2 { (y_2_10640 >= 0) } else { t2 } }; if t1 { (y_2_10640 < 64) } else { t1 } } as i64); if (t0 != 0) { self.g_G_7133.r().lv_.r().geti(((y_2_10640 * 128) + x_2_10639)) } else { t0 } };
    }

    fn f_pits_1164(&self, k_7686: &R<S6>, s_7687: &R<S3>) {
        let mut Q_7688: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7689: i64 = 0;
        let mut q_7690: Arr<f64> = <Arr<f64>>::u();
        let mut u_7691: f64 = f64::NAN;
        let mut r_7692: f64 = f64::NAN;
        let mut x_7693: i64 = 0;
        let mut y_7694: i64 = 0;
        let mut d_7695: f64 = f64::NAN;
        let mut g_7696: f64 = f64::NAN;
        Q_7688 = { let t0 = s_7687.pt_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<Arr<f64>>::of(vec![]); s_7687.pt_.set(t1.clone()); t1 } } };
        i_7689 = (Q_7688.len() - 1);;
        'l1: while (i_7689 >= 0) {
            'c1: {
                q_7690 = Q_7688.get(i_7689);;
                {  let t2 = q_7690.get(2); let t3 = (t2 + (k_7686.dt_.get() / 4.6)); q_7690.set(2, t3);  };
                if (q_7690.get(2) >= 1.0) {
                    let _ = Q_7688.splice((i_7689 as f64), 1.0, vec![]);
                    break 'c1;
                }
                u_7691 = q_7690.get(2);;
                r_7692 = ((1.7 + (q_7690.get(1) / 40.0)) * (1.0 - (u_7691 * u_7691)));;
                y_7694 = (-2);;
                'l2: while (y_7694 <= 2) {
                    x_7693 = (-3);;
                    'l3: while (x_7693 <= 3) {
                        'c3: {
                            d_7695 = m::sqrt((((x_7693 * x_7693) as f64) + (((y_7694 * y_7694) as f64) * 2.2)));;
                            if ((d_7695 > r_7692) || !(self.f_onLava_1168((q_7690.get(0) + (x_7693 as f64)), (q_7690.get(1) + (y_7694 as f64))) != 0)) {
                                break 'c3;
                            }
                            g_7696 = (if ((d_7695 > (r_7692 - 0.8)) && (y_7694 > 0)) { (5.0 + (u_7691 * 3.0)) } else { (if (u_7691 < 0.6) { ((if (y_7694 < 0) { 0 } else { 1 }) as f64) } else { 3.5 }) });;
                            self.f_px_20_1((q_7690.get(0) + (x_7693 as f64)), (q_7690.get(1) + (y_7694 as f64)), &self.g_HR_7186.r().get((i32f(g_7696) | i32i(0))), f64::NAN);
                        }
                        x_7693 = x_7693 + 1;
                    }
                    y_7694 = y_7694 + 1;
                }
            }
            i_7689 = i_7689 - 1;
        }
    }

    fn f_bl3_618_1(&self, j_4057: f64, c_4058: &Arr<f64>, a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_4058.get(0) - (l_g_fb_5.getif(j_4057) as f64)) * a_4059)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (j_4057 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_4058.get(1) - (l_g_fb_5.getif((j_4057 + 1.0)) as f64)) * a_4059)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (j_4057 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_4058.get(2) - (l_g_fb_5.getif((j_4057 + 2.0)) as f64)) * a_4059)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_px_20_2(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8028: i64 = 0;
        let mut y_2_8029: i64 = 0;
        let mut c_2_8030: Arr<f64> = <Arr<f64>>::u();
        x_2_8028 = i64f(m::floor(x_367));;
        y_2_8029 = y_368;;
        if (((((x_2_8028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8030 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8029 * 128) + x_2_8028) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8030.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8030.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8030.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8030.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8030.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8030.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_breakout_1175(&self, k_7783: &R<S6>, s_7784: &R<S3>) {
        let mut u_7785: f64 = f64::NAN;
        let mut B_7786: Arr<R<S20>> = <Arr<R<S20>>>::u();
        let mut i_7787: i64 = 0;
        let mut q_7788: R<S20> = <R<S20>>::u();
        let mut t_7789: f64 = f64::NAN;
        let mut g_7790: f64 = f64::NAN;
        let mut n_7791: f64 = f64::NAN;
        let mut j_7792: f64 = f64::NAN;
        let mut a_7793: f64 = f64::NAN;
        let mut c_7794: Arr<f64> = <Arr<f64>>::u();
        let mut n_2_10677: f64 = f64::NAN;
        let mut a_2_10679: f64 = f64::NAN;
        u_7785 = self.f_at_1167(&s_7784, Sym(150));
        B_7786 = self.g_G_7133.r().bo_.get();
        if (u_7785 < 0.0) {
            return;
        }
        t_7789 = (u_7785 * 30.0);;
        i_7787 = 0;;
        'l1: while (i_7787 < B_7786.len()) {
            'c1: {
                q_7788 = B_7786.get(i_7787);;
                g_7790 = ((t_7789 * 3.2) - q_7788.s_.get());;
                if (g_7790 < 0.0) {
                    break 'c1;
                }
                n_7791 = self.f_m1_619_1(((q_7788.s_.get() * 0.8) - (k_7783.t_.get() * 6.0)), 6);;
                n_2_10677 = ((6.0 + ((if (n_7791 < 3.0) { n_7791 } else { (6.0 - n_7791) }) * 1.1)) + (if tr(q_7788.e_.get()) { 0.6 } else { -1.0 }));;
                if (g_7790 < 1.4) {
                    n_2_10677 = 9.0;;
                }
                a_7793 = ((t_7789 - 13.0) - ((18.0 - q_7788.s_.get()) * 0.1));;
                if (a_7793 > 0.0) {
                    n_2_10677 = m::min(n_2_10677, ((9.0 - (a_7793 * 0.95)) - (2.6 * self.g_G_7133.r().nb_.r().get((((((i32f(q_7788.i_.get()) >> (7 & 31)) * 4) % 64) * 256) + (((i32f(q_7788.i_.get()) & i32i(127)) * 5) % 256))))));;
                }
                a_2_10679 = self.f_clamp_2_0(((n_2_10677 - 0.4) / 3.6), 0, 1);;
                if (a_2_10679 <= 0.0) {
                    break 'c1;
                }
                c_7794 = self.g_HR_7186.get().get(self.f_clamp_2_1(i64f(m::floor(n_2_10677)), (if (n_2_10677 < 3.0) { 1 } else { 3 }), 10));;
                j_7792 = (q_7788.i_.get() * 3.0);;
                self.f_bl3_618_1(j_7792, &c_7794, a_2_10679);
                if ((n_2_10677 > 4.0) && (self.g_G_7133.r().gl_.r().getf(q_7788.i_.get()) >= 0.0)) {
                    self.f_px_20_2(((q_7788.i_.get() % 128.0) - 2.0), (i32f((q_7788.i_.get() / 128.0)) | i32i(0)), &Arr::of(vec![255.0, 122.0, 52.0]), 0.1);
                    self.f_px_20_2(((q_7788.i_.get() % 128.0) + 2.0), (i32f((q_7788.i_.get() / 128.0)) | i32i(0)), &Arr::of(vec![255.0, 122.0, 52.0]), 0.1);
                }
            }
            i_7787 = i_7787 + 1;
        }
    }

    fn f_bl3_618_2(&self, j_4057: i64, c_4058: [f64; 3], a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_4058[0] - (l_g_fb_5.geti(j_4057) as f64)) * a_4059)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_4057 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_4058[1] - (l_g_fb_5.geti((j_4057 + 1)) as f64)) * a_4059)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_4057 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_4058[2] - (l_g_fb_5.geti((j_4057 + 2)) as f64)) * a_4059)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_bow__1136(&self, cx_7401: i64, cy_7402: i64, R_7403: i64, w_7404: i64, a_7405: f64, y1_7406: i64) {
        let mut x_7407: i64 = 0;
        let mut y_7408: i64 = 0;
        let mut d_7409: f64 = f64::NAN;
        let mut cl_7411: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        cl_7411 = Arr::<[f64; 3]>::of(vec![[255.0, 96.0, 96.0], [255.0, 176.0, 80.0], [255.0, 238.0, 112.0], [112.0, 224.0, 128.0], [96.0, 184.0, 255.0], [160.0, 128.0, 240.0]]);
        if (a_7405 < 0.01) {
            return;
        }
        y_7408 = 0.max(((cy_7402 - R_7403) - 1));;
        'l1: while (y_7408 < y1_7406) {
            x_7407 = 0.max(((cx_7401 - R_7403) - 1));;
            'l2: while (x_7407 < 128.min(((cx_7401 + R_7403) + 1))) {
                'c2: {
                    d_7409 = ((R_7403 as f64) - m::sqrt(((((x_7407 - cx_7401) * (x_7407 - cx_7401)) + ((y_7408 - cy_7402) * (y_7408 - cy_7402))) as f64)));;
                    if (((d_7409 < 0.0) || (d_7409 >= (w_7404 as f64))) || (self.g_G_7133.r().m_.r().geti(((y_7408 * 128) + x_7407)) > 1)) {
                        break 'c2;
                    }
                    self.f_bl3_618_2((((y_7408 * 128) + x_7407) * 3), cl_7411.get(i64f(m::floor(((d_7409 / (w_7404 as f64)) * 6.0)))), a_7405);
                }
                x_7407 = x_7407 + 1;
            }
            y_7408 = y_7408 + 1;
        }
    }

    fn f_jet_1170(&self, k_7721: &R<S6>, t_7722: f64, T_7723: i64, am_7724: f64) {
        let mut i_7725: i64 = 0;
        let mut p_7726: f64 = f64::NAN;
        let mut a_7727: f64 = f64::NAN;
        let mut x_7728: i64 = 0;
        let mut y_7729: i64 = 0;
        let mut g_7730: f64 = f64::NAN;
        let mut c_7731: Arr<f64> = <Arr<f64>>::u();
        let mut hgt_7732: f64 = f64::NAN;
        let mut y_3_10642: f64 = f64::NAN;
        let mut a_3_10644: f64 = f64::NAN;
        let mut x_3_10646: f64 = f64::NAN;
        let mut c_3_10648: Arr<f64> = <Arr<f64>>::u();
        hgt_7732 = ((((0.75 * am_7724) * self.f_smooth01_150_3(t_7722, 0, 1.6)) * (1.0 - self.f_smooth01_150_3(t_7722, (T_7723 - 3), ((T_7723 as f64) - 0.8)))) * (8.5 + (1.5 * m::sin((t_7722 * 2.1)))));
        if (hgt_7732 > 0.5) {
            y_7729 = 0;;
            'l1: while ((y_7729 as f64) < hgt_7732) {
                a_7727 = ((0.75 + ((0.75 * self.f_smooth01_150_2(((y_7729 as f64) / hgt_7732), 0.2, 0.7)) * (1.0 - self.f_smooth01_150_2(((y_7729 as f64) / hgt_7732), 0.8, 1.05)))) + (0.3 * self.g_G_7133.r().nb_.r().get((((i32i(i64f(m::floor((((y_7729 * 3) as f64) + (t_7722 * 40.0))))) & i32i(63)) * 256) + 9))));;
                x_7728 = (-(i64f(m::round(a_7727))));;
                'l2: while (x_7728 <= i64f(m::round(a_7727))) {
                    c_7731 = self.g_HR_7186.get().get(self.f_clamp_2_1(i64f(m::round(((10.0 - ((x_7728.abs() as f64) * 1.6)) - ((y_7729 as f64) * 0.25)))), 5, 10));;
                    self.f_px_20_2((((82 + x_7728) as f64) + ((self.g_P_7149.d[0].get() * (y_7729 as f64)) * 0.7)), (15 - y_7729), &c_7731, f64::NAN);
                    x_7728 = x_7728 + 1;
                }
                y_7729 = y_7729 + 1;
            }
        }
        i_7725 = 0;;
        'l3: while (i_7725 < 46) {
            'c3: {
                p_7726 = ((((i_7725 as f64) / 46.0) * ((T_7723 as f64) - 2.6)) + 0.3);;
                a_3_10644 = (t_7722 - p_7726);;
                if (((a_3_10644 < 0.3) || (a_3_10644 > 1.7)) || (self.f_hsh_615_0(((i_7725 as f64) * 2.3)) > am_7724)) {
                    break 'c3;
                }
                g_7730 = (self.f_hsh_615_0(((i_7725 as f64) * 3.1)) - 0.5);;
                x_3_10646 = (82.0 + (((g_7730 * 17.0) + (self.g_P_7149.d[0].get() * 9.0)) * a_3_10644));;
                y_3_10642 = ((15.0 - ((13.0 + (5.0 * self.f_hsh_615_0(((i_7725 as f64) * 7.7)))) * a_3_10644)) + ((9.5 * a_3_10644) * a_3_10644));;
                if (y_3_10642 > (((15 + 3) as f64) + (m::abs((x_3_10646 - 82.0)) * 0.55))) {
                    break 'c3;
                }
                c_3_10648 = self.g_HR_7186.r().get((if (a_3_10644 < 0.6) { 9 } else { (if (a_3_10644 < 1.2) { 7 } else { (if (a_3_10644 < 1.7) { 5 } else { 4 }) }) }));;
                self.f_px_20_1(x_3_10646, y_3_10642, &c_3_10648, f64::NAN);
            }
            i_7725 = i_7725 + 1;
        }
        self.f_puff_659_0(82, (15 - 3), 13, &Arr::of(vec![255.0, 138.0, 60.0]), ((0.5 * hgt_7732) / 9.0));
    }

    fn f_fountain_1169(&self, k_7716: &R<S6>, s_7717: &R<S3>) {
        let mut u_7718: f64 = f64::NAN;
        let mut T_7719: i64 = 0;
        let mut w_7720: f64 = f64::NAN;
        u_7718 = self.f_at_1167(&s_7717, Sym(151));
        T_7719 = 9;
        w_7720 = s_7717.wt_.r().d[0].get();
        if (u_7718 < 0.0) {
            u_7718 = self.f_at_1167(&s_7717, Sym(152));;
            T_7719 = 8;;
        }
        if (u_7718 >= 0.0) {
            self.f_jet_1170(&k_7716, (u_7718 * (T_7719 as f64)), T_7719, 1.0);
        } else {
            if (w_7720 > 0.15) {
                self.f_jet_1170(&k_7716, self.f_m1_619_1(k_7716.t_.get(), 8), 8, w_7720);
            }
        }
    }

    fn f_lit_1135_3(&self, c_7390: [f64; 3], L_7391: f64, bo_7392: f64) -> Arr<f64> {
        let mut r_7393: Arr<f64> = <Arr<f64>>::u();
        let mut i_7394: i64 = 0;
        let mut j_7395: i64 = 0;
        let mut m_7396: f64 = f64::NAN;
        let mut w_7397: f64 = f64::NAN;
        let mut l_7398: f64 = f64::NAN;
        let mut u_7399: f64 = f64::NAN;
        let mut q_7400: f64 = f64::NAN;
        let mut j_3_10467: i64 = 0;
        r_7393 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        m_7396 = (((c_7390[0] * 0.3) + (c_7390[1] * 0.55)) + (c_7390[2] * 0.15));
        i_7394 = 0;;
        'l1: while (i_7394 < 3) {
            'c1: {
                w_7397 = self.g_HWT_7152.r().get(i_7394);;
                if (w_7397 < 0.001) {
                    break 'c1;
                }
                l_7398 = L_7391;;
                q_7400 = (if (i_7394 != 0) { 0.72 } else { 0.95 });;
                j_7395 = 0;;
                'l2: while (j_7395 < 3) {
                    u_7399 = ((vg(&c_7390, j_7395) * q_7400) + (m_7396 * (1.0 - q_7400)));;
                    { let t0 = j_7395; let t1 = r_7393.get(t0); let t2 = (t1 + (((w_7397 * u_7399) * (((self.g_SK_7150.r().at(i_7394).at(3).get(j_7395) * (1.0 - l_7398)) * (if (i_7394 != 0) { { let t3 = bo_7392; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7150.r().at(i_7394).at(4).get(j_7395) * l_7398))) / 255.0)); r_7393.set(t0, t2);  };
                    j_7395 = j_7395 + 1;
                }
            }
            i_7394 = i_7394 + 1;
        }
        j_3_10467 = 0;;
        'l3: while (j_3_10467 < 3) {
            r_7393.set(j_3_10467, m::min(255.0, r_7393.get(j_3_10467)));;
            j_3_10467 = j_3_10467 + 1;
        }
        return r_7393.clone();
    }

    fn f_rocks_1171(&self, k_7733: &R<S6>, s_7734: &R<S3>) {
        let mut u_7735: f64 = f64::NAN;
        let mut i_7736: i64 = 0;
        let mut a_7737: f64 = f64::NAN;
        let mut x_7738: f64 = f64::NAN;
        let mut y_7739: f64 = f64::NAN;
        let mut b_7740: f64 = f64::NAN;
        let mut n_7741: f64 = f64::NAN;
        let mut c_7742: Arr<f64> = <Arr<f64>>::u();
        let mut d_7743: Arr<f64> = <Arr<f64>>::u();
        let mut j_7744: f64 = f64::NAN;
        let mut b_2_10652: f64 = f64::NAN;
        let mut b_3_10653: f64 = f64::NAN;
        let mut x_2_10655: f64 = f64::NAN;
        let mut n_2_10658: i64 = 0;
        let mut n_3_10659: i64 = 0;
        u_7735 = self.f_at_1167(&s_7734, Sym(153));
        c_7742 = self.f_lit_1135_3(self.g_MT_7128.at(5).d_.r().get(1), 0.5, f64::NAN);
        d_7743 = self.f_lit_1135_3(self.g_MT_7128.at(5).d_.r().get(4), 0.8, f64::NAN);
        if (u_7735 < 0.0) {
            return;
        }
        u_7735 = (u_7735 * 7.0);;
        i_7736 = 0;;
        'l1: while (i_7736 < 3) {
            'c1: {
                a_7737 = ((u_7735 - ((i_7736 as f64) * 0.75)) / (3.6 + ((i_7736 as f64) * 0.35)));;
                if (a_7737 < 0.0) {
                    break 'c1;
                }
                if (a_7737 < 1.0) {
                    b_7740 = m::pow(a_7737, 1.5);;
                    x_7738 = ((76.5 - (b_7740 * ((6 + (i_7736 * 3)) as f64))) + m::sin(((b_7740 * 9.0) + (i_7736 as f64))));;
                    y_7739 = (17.0 + (b_7740 * (20.0 - ((i_7736 as f64) * 0.2))));;
                    n_7741 = (a_7737 * ((6 + i_7736) as f64));;
                    j_7744 = (n_7741 - (i64f(m::floor(n_7741)) as f64));;
                    b_2_10652 = ((m::sin((j_7744 * 3.141592653589793)) * 2.6) * (0.4 + a_7737));;
                    self.f_px_20_1(x_7738, (y_7739 - b_2_10652), &d_7743, f64::NAN);
                    self.f_px_20_1((x_7738 + 1.0), (y_7739 - b_2_10652), &c_7742, f64::NAN);
                    self.f_px_20_1(x_7738, ((y_7739 + 1.0) - b_2_10652), &c_7742, f64::NAN);
                    self.f_px_20_1((x_7738 + 1.0), ((y_7739 + 1.0) - b_2_10652), &c_7742, f64::NAN);
                    if ((j_7744 < 0.4) && (a_7737 > 0.1)) {
                        n_2_10658 = 0;;
                        'l2: while (n_2_10658 < 3) {
                            self.f_px_20_1(((x_7738 + 2.0) + (((n_2_10658 as f64) * 1.5) * (1.0 + (j_7744 * 2.0)))), (y_7739 - (((n_2_10658 as f64) * j_7744) * 4.0)), &self.g_HR_7186.r().get((9 - (n_2_10658 * 2))), (1.0 - (j_7744 * 2.0)));
                            n_2_10658 = n_2_10658 + 1;
                        }
                    }
                } else {
                    if (a_7737 < 1.3) {
                        b_3_10653 = ((a_7737 - 1.0) / 0.3);;
                        x_2_10655 = (70.5 - ((i_7736 * 3) as f64));;
                        n_3_10659 = (-2);;
                        'l3: while (n_3_10659 < 3) {
                            self.f_px_20_1((x_2_10655 + ((n_3_10659 as f64) * (1.0 + (b_3_10653 * 2.0)))), (37.5 - (m::sin((b_3_10653 * 3.141592653589793)) * ((5 - n_3_10659.abs()) as f64))), &self.g_HR_7186.r().get((if ((i32i(n_3_10659) & i32i(1)) != 0) { 8 } else { 6 })), f64::NAN);
                            n_3_10659 = n_3_10659 + 1;
                        }
                    }
                }
            }
            i_7736 = i_7736 + 1;
        }
    }

    fn f_a_flare_1174(&self, x_7775: f64, y_7776: f64, u_7777: f64) {
        let mut i_7778: i64 = 0;
        let mut j_7779: i64 = 0;
        let mut r_7780: f64 = f64::NAN;
        let mut a_7781: f64 = f64::NAN;
        let mut d_7782: f64 = f64::NAN;
        let mut r_2_10671: f64 = f64::NAN;
        let mut i_3_10673: i64 = 0;
        r_7780 = (2.0 + (u_7777 * 8.0));
        a_7781 = (1.0 - u_7777);
        j_7779 = (-3);;
        'l1: while (j_7779 <= 3) {
            i_7778 = (-(i64f(m::ceil(r_7780))));;
            'l2: while ((i_7778 as f64) <= r_7780) {
                d_7782 = ((m::sqrt((((i_7778 * i_7778) + ((j_7779 * j_7779) * 7)) as f64)) / r_7780) + ((self.f_hsh_615_0((((i_7778 as f64) * 3.3) + ((j_7779 as f64) * 7.1))) - 0.5) * 0.5));;
                if ((d_7782 < 1.0) && (self.f_onLava_1168((x_7775 + (i_7778 as f64)), (y_7776 + (j_7779 as f64))) != 0)) {
                    self.f_px_20_1((x_7775 + (i_7778 as f64)), (y_7776 + (j_7779 as f64)), &self.g_HR_7186.r().get((if (d_7782 < 0.45) { 10 } else { 9 })), a_7781);
                }
                i_7778 = i_7778 + 1;
            }
            j_7779 = j_7779 + 1;
        }
        i_3_10673 = 0;;
        'l3: while (i_3_10673 < 9) {
            r_2_10671 = (u_7777 * 2.2);;
            self.f_px_20_1((x_7775 + (((self.f_hsh_615_1((i_3_10673 * 3)) - 0.5) * 16.0) * r_2_10671)), ((y_7776 - ((6.0 + (7.0 * self.f_hsh_615_1((i_3_10673 * 5)))) * r_2_10671)) + ((6.0 * r_2_10671) * r_2_10671)), &self.g_HR_7186.r().get((if (r_2_10671 < 0.8) { 9 } else { 6 })), a_7781);
            i_3_10673 = i_3_10673 + 1;
        }
    }

    fn f_tipping_1173(&self, k_7760: &R<S6>, s_7761: &R<S3>) {
        let mut u_7762: f64 = f64::NAN;
        let mut z_7763: i64 = 0;
        let mut a_7764: f64 = f64::NAN;
        let mut t_7765: f64 = f64::NAN;
        let mut x_7766: f64 = f64::NAN;
        let mut y_7767: f64 = f64::NAN;
        let mut h_7768: f64 = f64::NAN;
        let mut i_7769: i64 = 0;
        let mut j_7770: f64 = f64::NAN;
        let mut w_7771: i64 = 0;
        let mut c_7772: Arr<f64> = <Arr<f64>>::u();
        let mut n_7773: i64 = 0;
        let mut q_7774: i64 = 0;
        u_7762 = self.f_at_1167(&s_7761, Sym(154));
        z_7763 = 0;
        if (u_7762 < 0.0) {
            u_7762 = self.f_at_1167(&s_7761, Sym(155));;
            z_7763 = 1;;
        }
        if (u_7762 < 0.0) {
            return;
        }
        t_7765 = (u_7762 * 6.0);;
        x_7766 = (((if (z_7763 != 0) { 78 } else { 86 }) as f64) - (t_7765 * 1.9));;
        y_7767 = ((if (z_7763 != 0) { 58.0 } else { 54.5 }) + (t_7765 * 0.5));;
        h_7768 = (if (t_7765 < 1.8) { (5.5 * self.f_smooth01_150_3(t_7765, 0, 1.8)) } else { (if (t_7765 < 2.6) { 5.5 } else { (5.5 * (1.0 - self.f_smooth01_150_0(t_7765, 2.6, 4))) }) });;
        w_7771 = 5;;
        if (t_7765 < 4.0) {
            i_7769 = ((-w_7771) - 1);;
            'l1: while (i_7769 <= (w_7771 + 1)) {
                a_7764 = ((((i_7769 + w_7771) + 1) as f64) / (((2 * w_7771) + 2) as f64));;
                j_7770 = ((((h_7768 * 1.8) * (0.12 + (0.88 * m::pow(a_7764, 1.3)))) * (if (a_7764 > 0.86) { 0.72 } else { 1.0 })) * (0.86 + (0.28 * self.f_hsh_615_0((((i_7769 as f64) * 3.7) + (z_7763 as f64))))));;
                n_7773 = i64f(m::round(j_7770));;
                q_7774 = 0;;
                'l2: while (q_7774 < n_7773) {
                    c_7772 = (if ((q_7774 as f64) > ((n_7773 as f64) - 1.5)) { self.g_HR_7186.r().get((if (a_7764 > 0.5) { 2 } else { 3 })) } else { (if (q_7774 < 1) { self.g_HR_7186.r().get(8) } else { (if ((q_7774 as f64) < (1.0 + ((n_7773 as f64) * 0.3))) { self.g_HR_7186.r().get(6) } else { (if ((q_7774 as f64) < (1.0 + ((n_7773 as f64) * 0.5))) { self.g_HR_7186.r().get(4) } else { self.g_HR_7186.r().get((if (((i_7769 + q_7774) % 5) == 1) { 3 } else { (if ((i32i(i_7769) & i32i(2)) != 0) { 1 } else { 0 }) })) }) }) }) });;
                    self.f_px_20_1((x_7766 + (i_7769 as f64)), (y_7767 - (q_7774 as f64)), &c_7772, f64::NAN);
                    q_7774 = q_7774 + 1;
                }
                if (((n_7773 != 0) && (self.f_hsh_615_0(((i_7769 as f64) * 1.9)) > 0.3)) && (self.f_onLava_1168((x_7766 + (i_7769 as f64)), (y_7767 + 1.0)) != 0)) {
                    self.f_px_20_1((x_7766 + (i_7769 as f64)), (y_7767 + 1.0), &self.g_HR_7186.r().get(9), f64::NAN);
                }
                i_7769 = i_7769 + 1;
            }
        }
        if (t_7765 > 3.0) {
            self.f_a_flare_1174((x_7766 + 1.0), y_7767, ((t_7765 - 3.0) / 3.0));
        }
    }

    fn f_edge_1108_1(&self, x_7248: f64) -> f64 {
        return ((36.4 + (4.0 * self.f_smooth01_150_4(x_7248, 101, 108))) + (1.8 * (self.f_wnoise_616_1((x_7248 * 0.33), 7) - 0.5)));
    }

    fn f_foot_1109_1(&self, x_7249: f64) -> f64 {
        return (((47.5 - (11.5 * self.f_smooth01_150_4(x_7249, 82, 67))) + (5.5 * self.f_smooth01_150_4(x_7249, 100, 112))) + (1.1 * self.f_wnoise_616_1((x_7249 * 0.4), 3)));
    }

    fn f_runoff_1185(&self, k_7917: &R<S6>, s_7918: &R<S3>) {
        let mut a_7919: f64 = f64::NAN;
        let mut i_7920: i64 = 0;
        let mut y_7921: i64 = 0;
        let mut v_7923: f64 = f64::NAN;
        let mut c_7924: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        a_7919 = self.f_clamp_2_0(((self.g_P_7149.d[24].get() - 0.62) * 2.4), 0, 1);
        if (a_7919 <= 0.0) {
            return;
        }
        c_7924 = Arr::<Arr<f64>>::of(vec![self.f_lit_1135_1([232.0, 246.0, 255.0], [0.9, 0.7, 0.9], f64::NAN), self.f_lit_1135_1([168.0, 210.0, 240.0], [0.9, 0.6, 0.8], f64::NAN)]);;
        Arr::of([105.0, 113.0, 121.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut x_7925: f64 = b0_; let mut n_7926: i64 = b1_;         let mut y0_7927: i64 = 0;
        let mut y1_7928: i64 = 0;
        y0_7927 = i64f(m::ceil(self.f_edge_1108_1(x_7925)));
        y1_7928 = i64f(m::floor(self.f_foot_1109_1(x_7925)));
        y_7921 = y0_7927;;
        'l1: while ((y_7921 as f64) < ((y0_7927 as f64) + (((y1_7928 - y0_7927) as f64) * a_7919))) {
            v_7923 = self.f_wnoise_616_0(((n_7926 as f64) * 7.3), (((y_7921 as f64) - (k_7917.t_.get() * 17.0)) * 0.42));;
            if (v_7923 > 0.34) {
                self.f_px_20_2(x_7925, y_7921, &c_7924.get(0), 0.9);
                if (v_7923 > 0.6) {
                    self.f_px_20_2((x_7925 + 1.0), y_7921, &c_7924.get(1), 0.8);
                }
            }
            y_7921 = y_7921 + 1;
        }
        if (a_7919 == 1.0) {
            i_7920 = (-2);;
            'l2: while (i_7920 < 4) {
                if (self.f_wnoise_616_0((((i_7920 as f64) * 1.7) + ((n_7926 * 5) as f64)), (k_7917.t_.get() * 4.0)) > 0.5) {
                    self.f_px_20_2((x_7925 + (i_7920 as f64)), y1_7928, &c_7924.get(0), 0.85);
                }
                i_7920 = i_7920 + 1;
            }
        }
 });
    }

    fn f_glint_1187(&self, a_7929: f64) {
        let l_g_NN_7178 = self.g_NN_7178.sl();
        let mut i_7930: i64 = 0;
        i_7930 = (14 * 128);
        'l1: while (i_7930 < 8192) {
            if ((l_g_NN_7178.geti(i_7930) != 0) && (self.g_G_7133.r().L_.r().at(2).get(i_7930) > 0.42)) {
                self.f_bl3_618_2((i_7930 * 3), [232.0, 216.0, 255.0], ((a_7929 * (if (self.g_G_7133.r().m_.r().geti(i_7930) == 2) { 0.55 } else { 0.4 })) * m::min(1.0, (self.g_G_7133.r().L_.r().at(2).get(i_7930) * 1.3))));
            }
            i_7930 = i_7930 + 1;
        }
    }

    fn f_gust_1131(&self, k_7370: &R<S6>, x_7371: f64) -> f64 {
        let mut p_7372: f64 = f64::NAN;
        p_7372 = self.f_m1_619_1((k_7370.s_.r().gt_.get() - (x_7371 / 260.0)), 1);
        return (self.f_smooth01_150_3(p_7372, 0, 0.2) * (1.0 - self.f_smooth01_150_2(p_7372, 0.42, 0.8)));
    }

    fn f_flames_1165(&self, k_7697: &R<S6>, s_7698: &R<S3>) {
        let mut w_7699: f64 = f64::NAN;
        let mut F_7700: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut i_7701: i64 = 0;
        let mut j_7702: i64 = 0;
        let mut q_7703: [f64; 3] = <[f64; 3]>::u();
        let mut u_7704: f64 = f64::NAN;
        let mut L_7705: f64 = f64::NAN;
        let mut h_7706: f64 = f64::NAN;
        let mut x_7707: f64 = f64::NAN;
        let mut y_7708: f64 = f64::NAN;
        let mut g_7709: f64 = f64::NAN;
        w_7699 = self.f_clamp_2_0(self.g_P_7149.d[34].get(), 0, 1);
        F_7700 = self.g_G_7133.r().fe_.get();
        if (w_7699 < 0.05) {
            return;
        }
        if !F_7700.clone().some() {
            F_7700 = { let t0 = self.g_G_7133.get(); let t1 = Arr::<[f64; 3]>::of(vec![]); t0.fe_.set(t1.clone()); t1 };;
            (self.g_G_7133.r().la_.get()).for_each(|b0_: R<S17>, b1_: i64| { let mut q_7710: R<S17> = b0_;         if ((((q_7710.k_.get() != 0.0) && (q_7710.k_.get() != 5.0)) && !(self.g_G_7133.r().lv_.r().getif((q_7710.i_.get() - 128.0)) != 0)) && (self.f_hsh_615_0(((q_7710.x_.get() * 3.1) + q_7710.y_.get())) < 0.2)) {
            let _ = F_7700.clone().push([q_7710.x_.get(), q_7710.y_.get(), self.f_hsh_615_0((q_7710.x_.get() * 7.7))]);
        }
 });
        }
        i_7701 = 0;;
        'l1: while (i_7701 < F_7700.len()) {
            q_7703 = F_7700.get(i_7701);;
            u_7704 = self.f_m1_619_1(((k_7697.t_.get() * 0.8) + (q_7703[2] * 5.0)), 1);;
            g_7709 = (0.55 + (0.45 * self.f_gust_1131(&k_7697, q_7703[0])));;
            L_7705 = ((((6.0 + (6.0 * q_7703[2])) * m::sin((u_7704 * 3.141592653589793))) * g_7709) * w_7699);;
            j_7702 = 0;;
            'l2: while ((j_7702 as f64) < L_7705) {
                h_7706 = ((j_7702 as f64) / L_7705);;
                x_7707 = (q_7703[0] + (j_7702 as f64));;
                y_7708 = ((q_7703[1] - 1.0) - ((j_7702 as f64) * 0.34));;
                self.f_px_20_1(x_7707, y_7708, &self.g_HR_7186.r().get((if (h_7706 < 0.2) { 9 } else { (if (h_7706 < 0.45) { 7 } else { (if (h_7706 < 0.75) { 5 } else { 4 }) }) })), (if (h_7706 > 0.8) { 0.7 } else { 1.0 }));
                self.f_px_20_1(x_7707, (y_7708 + 1.0), &self.g_HR_7186.r().get((if (h_7706 < 0.3) { 9 } else { (if (h_7706 < 0.6) { 6 } else { 4 }) })), (if (h_7706 < 0.6) { 1.0 } else { 0.6 }));
                j_7702 = j_7702 + 1;
            }
            i_7701 = i_7701 + 1;
        }
    }

    fn f_wood_1156(&self, k_7594: &R<S6>, s_7595: &R<S3>, f_7596: &R<S7>) {
        let l_g_PG_7176 = self.g_PG_7176.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut T_7597: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut i_7598: i64 = 0;
        let mut q_7599: R<S19> = <R<S19>>::u();
        let mut x_7600: f64 = f64::NAN;
        let mut n_7601: f64 = f64::NAN;
        let mut L_7602: f64 = f64::NAN;
        let mut h_7603: i64 = 0;
        let mut v_7604: f64 = f64::NAN;
        let mut r_7605: f64 = f64::NAN;
        let mut g_7606: f64 = f64::NAN;
        let mut b_7607: f64 = f64::NAN;
        let mut w_7608: f64 = f64::NAN;
        let mut sn_7609: f64 = f64::NAN;
        let mut sw_7610: f64 = f64::NAN;
        let mut hw_7611: Arr<f64> = <Arr<f64>>::u();
        let mut ld_7612: f64 = f64::NAN;
        let mut j_7613: f64 = f64::NAN;
        let mut gA_7614: f64 = f64::NAN;
        let mut cs_7615: f64 = f64::NAN;
        let mut sd_7616: i64 = 0;
        let mut v_3_10576: f64 = f64::NAN;
        T_7597 = self.g_G_7133.r().tr_.get();
        w_7608 = self.g_P_7149.d[0].get();
        sn_7609 = m::max(m::max(self.g_P_7149.d[22].get(), (self.g_P_7149.d[21].get() * 0.42)), (self.g_P_7149.d[23].get() * 0.6));
        sw_7610 = ((w_7608 * (0.8 + (1.1 * self.f_gust_1131(&k_7594, 112.0)))) + (m::sin((k_7594.t_.get() * 0.9)) * (0.12 + (0.2 * w_7608))));
        hw_7611 = s_7595.hw_.get();
        ld_7612 = (1.0 - self.g_P_7149.d[27].get());
        gA_7614 = ((((0.14 * hw_7611.get(0)) + (0.6 * hw_7611.get(1))) + (0.75 * hw_7611.get(2))) * self.g_BR_7153.get());
        cs_7615 = (if (self.g_P_7149.d[26].get() > 0.01) { (1.0 - ((self.g_P_7149.d[26].get() * 0.8) * self.f_shade__1153_0(&s_7595, 112, 30))) } else { 1.0 });
        sd_7616 = (if ((self.g_P_7149.d[22].get() < 0.3) && (self.g_P_7149.d[23].get() > 0.3)) { 47 } else { (if (self.g_P_7149.d[21].get() > self.g_P_7149.d[22].get()) { 53 } else { 48 }) });
        i_7598 = 0;;
        'l1: while (i_7598 < T_7597.len()) {
            'c1: {
                q_7599 = T_7597.get(i_7598);;
                x_7600 = (q_7599.x_.get() + (i64f(m::round((sw_7610 * q_7599.b_.get()))) as f64));;
                if ((x_7600 >= 128.0) || (x_7600 < 0.0)) {
                    break 'c1;
                }
                n_7601 = q_7599.n_.get();;
                if (q_7599.s_.get() < sn_7609) {
                    n_7601 = ((sd_7616 + (if (q_7599.l_.get() > 0.6) { 1 } else { 0 })) as f64);;
                } else {
                    if (((w_7608 > 0.2) && (q_7599.m_.get() != 14.0)) && (self.g_G_7133.r().nb_.r().get((((i32f((q_7599.y_.get() * 3.0)) & i32i(63)) * 256) + (i32f(((x_7600 * 3.0) - (i64f(m::floor((s_7595.gt_.get() * 200.0))) as f64))) & i32i(255)))) > 0.6)) {
                        n_7601 = m::min(((q_7599.m_.get() * 5.0) + 4.0), (n_7601 + 1.0));;
                    }
                }
                n_7601 = (n_7601 * 3.0);;
                r_7605 = { let a_ = { let a_ = 0.0; b_7607 = a_; a_ }; g_7606 = a_; a_ };;
                h_7603 = 0;;
                'l2: while (h_7603 < 3) {
                    'c2: {
                        v_7604 = hw_7611.get(h_7603);;
                        if (v_7604 < 0.001) {
                            break 'c2;
                        }
                        L_7602 = ((self.f_clamp_2_0((if (h_7603 == 0) { (0.45 + (q_7599.l_.get() * 0.6)) } else { (if (h_7603 == 1) { (0.2 + (q_7599.l_.get() * 0.75)) } else { (0.35 + (q_7599.l_.get() * 0.6)) }) }), 0, 1) * cs_7615) * (if (h_7603 != 0) { 1.0 } else { ld_7612 }));;
                        r_7605 = (r_7605 + (v_7604 * ((self.g_PA_7174.at(h_7603).getf(n_7601) * (1.0 - L_7602)) + (self.g_PB_7175.at(h_7603).getf(n_7601) * L_7602))));;
                        g_7606 = (g_7606 + (v_7604 * ((self.g_PA_7174.at(h_7603).getf((n_7601 + 1.0)) * (1.0 - L_7602)) + (self.g_PB_7175.at(h_7603).getf((n_7601 + 1.0)) * L_7602))));;
                        b_7607 = (b_7607 + (v_7604 * ((self.g_PA_7174.at(h_7603).getf((n_7601 + 2.0)) * (1.0 - L_7602)) + (self.g_PB_7175.at(h_7603).getf((n_7601 + 2.0)) * L_7602))));;
                    }
                    h_7603 = h_7603 + 1;
                }
                v_3_10576 = (gA_7614 * self.f_clamp_2_2((((112.0 - x_7600) / 14.0) + 0.45), 0.1, 1));;
                r_7605 = (r_7605 + (l_g_PG_7176.getf(n_7601) * v_3_10576));;
                g_7606 = (g_7606 + (l_g_PG_7176.getf((n_7601 + 1.0)) * v_3_10576));;
                b_7607 = (b_7607 + (l_g_PG_7176.getf((n_7601 + 2.0)) * v_3_10576));;
                j_7613 = (((q_7599.y_.get() * 128.0) + x_7600) * 3.0);;
                l_g_fb_5.setf(j_7613, m::min(255.0, r_7605));;
                l_g_fb_5.setf((j_7613 + 1.0), m::min(255.0, g_7606));;
                l_g_fb_5.setf((j_7613 + 2.0), m::min(255.0, b_7607));;
            }
            i_7598 = i_7598 + 1;
        }
    }

    fn f_petals_1184(&self, k_7908: &R<S6>, s_7909: &R<S3>) {
        let mut i_7910: i64 = 0;
        let mut u_7911: f64 = f64::NAN;
        let mut x_7912: f64 = f64::NAN;
        let mut y_7913: f64 = f64::NAN;
        let mut n_7914: i64 = 0;
        let mut c_7915: Arr<f64> = <Arr<f64>>::u();
        let mut g_7916: f64 = f64::NAN;
        n_7914 = i64f(m::round((3.0 + (11.0 * self.g_P_7149.d[0].get()))));
        c_7915 = self.f_lit_1135_1(self.g_MT_7128.at(13).d_.r().get(3), [1.0, 0.8, 0.8], f64::NAN);
        if (((self.g_P_7149.d[22].get() > 0.5) || (self.g_P_7149.d[21].get() > 0.5)) || (self.g_P_7149.d[11].get() > 0.5)) {
            return;
        }
        i_7910 = 0;;
        'l1: while (i_7910 < n_7914) {
            'c1: {
                u_7911 = self.f_m1_619_1(((k_7908.t_.get() * (0.11 + (0.12 * self.g_P_7149.d[0].get()))) + self.f_hsh_615_0(((i_7910 as f64) * 3.7))), 1);;
                g_7916 = (0.5 + (0.5 * self.f_gust_1131(&k_7908, 110.0)));;
                x_7912 = ((((104.0 + (self.f_hsh_615_0(((i_7910 as f64) * 9.1)) * 15.0)) + (m::sin(((u_7911 * 9.0) + (i_7910 as f64))) * 1.5)) + (((self.g_P_7149.d[0].get() * g_7916) * u_7911) * 34.0)) - (((1.0 - self.g_P_7149.d[0].get()) * u_7911) * 5.0));;
                y_7913 = ((27.0 + (self.f_hsh_615_0(((i_7910 as f64) * 5.3)) * 5.0)) + (u_7911 * (14.0 - (6.0 * self.g_P_7149.d[0].get()))));;
                if (y_7913 > 41.0) {
                    break 'c1;
                }
                self.f_px_20_1(x_7912, y_7913, &c_7915, ((if (u_7911 > 0.9) { ((1.0 - u_7911) * 10.0) } else { 1.0 }) * (if (x_7912 > 116.0) { 0.6 } else { 1.0 })));
            }
            i_7910 = i_7910 + 1;
        }
    }

    fn f_swells_1181(&self, k_7861: &R<S6>, s_7862: &R<S3>) {
        let mut q_7863: i64 = 0;
        let mut g_7864: Arr<f64> = <Arr<f64>>::u();
        let mut a_7865: f64 = f64::NAN;
        let mut st_7866: f64 = f64::NAN;
        let mut i_7867: i64 = 0;
        let mut u_7868: f64 = f64::NAN;
        let mut x_7869: f64 = f64::NAN;
        let mut y_7870: f64 = f64::NAN;
        let mut X_7871: i64 = 0;
        let mut Y_7872: i64 = 0;
        let mut h_7873: f64 = f64::NAN;
        let mut w_7874: f64 = f64::NAN;
        let mut j_7875: i64 = 0;
        let mut e_7876: f64 = f64::NAN;
        let mut p_7877: f64 = f64::NAN;
        let mut tp_7878: i64 = 0;
        let mut cr_7879: Arr<f64> = <Arr<f64>>::u();
        let mut c_7880: Arr<f64> = <Arr<f64>>::u();
        let mut d_7881: Arr<f64> = <Arr<f64>>::u();
        let mut bt_7882: i64 = 0;
        a_7865 = self.f_clamp_2_0(((self.g_P_7149.d[0].get() * 1.1) - 0.15), 0, 1);
        st_7866 = s_7862.wt_.r().d[7].get();
        if (a_7865 < 0.03) {
            return;
        }
        cr_7879 = self.f_lit_1135_1([240.0, 248.0, 255.0], [0.95, 0.75, 0.8], f64::NAN);;
        c_7880 = self.f_lit_1135_1(self.g_MT_7128.at(7).d_.r().get(3), [0.8, 0.5, 0.5], f64::NAN);;
        d_7881 = self.f_mix_4(&self.f_lit_1135_1(self.g_MT_7128.at(7).d_.r().get(0), [0.35, 0.12, 0.15], f64::NAN), &Arr::of(vec![20.0, 48.0, 92.0]), 0.45);;
        g_7864 = self.f_mix_4(&c_7880, &d_7881, 0.55);;
        i_7867 = 0;;
        'l1: while (i_7867 < 3) {
            'c1: {
                y_7870 = self.g_WV_7213.at(i_7867)[0];;
                e_7876 = (53.0 - ((y_7870 - 54.0) * 1.2));;
                u_7868 = (self.f_m1_619_1(((k_7861.t_.get() / 7.5) + self.g_WV_7213.at(i_7867)[1]), 1) / 0.78);;
                if (u_7868 > 1.0) {
                    break 'c1;
                }
                x_7869 = (-10.0 + (u_7868 * (e_7876 + 10.0)));;
                h_7873 = (((0.8 + (5.6 * st_7866)) * self.f_smooth01_150_3(u_7868, 0, 0.55)) * a_7865);;
                w_7874 = (8.0 + (9.0 * st_7866));;
                j_7875 = (-(i64f(m::round((w_7874 * 1.3)))));;
                'l2: while (j_7875 <= 4) {
                    'c2: {
                        X_7871 = i64f(m::round((x_7869 + (j_7875 as f64))));;
                        if (((X_7871 < 0) || (X_7871 >= 128)) || ((X_7871 as f64) > (e_7876 + 2.0))) {
                            break 'c2;
                        }
                        p_7877 = (if (j_7875 <= 0) { m::pow(m::max(0.0, (1.0 + ((j_7875 as f64) / (w_7874 * 1.3)))), 1.8) } else { m::pow((1.0 - ((j_7875 as f64) / 4.6)), 0.7) });;
                        tp_7878 = i64f(m::round((y_7870 - (h_7873 * p_7877))));;
                        bt_7882 = i64f(m::round((y_7870 + ((if (j_7875 > 0) { 0 } else { 1 }) as f64))));;
                        Y_7872 = tp_7878;;
                        'l3: while (Y_7872 <= bt_7882) {
                            'c3: {
                                if (((Y_7872 >= 64) || ((Y_7872 as f64) < (self.f_shore_1107_0(X_7871) - 5.0))) || (self.g_G_7133.r().lv_.r().geti(((Y_7872 * 128) + X_7871)) != 0)) {
                                    break 'c3;
                                }
                                q_7863 = (Y_7872 - tp_7878);;
                                if (h_7873 < 1.6) {
                                    if (!(q_7863 != 0) && ((j_7875 as f64) > ((-w_7874) * 0.7))) {
                                        self.f_px_20_0(X_7871, Y_7872, &cr_7879, (0.8 * a_7865));
                                    }
                                    break 'c3;
                                }
                                if (j_7875 > 0) {
                                    self.f_px_20_0(X_7871, Y_7872, &(if (q_7863 != 0) { d_7881.clone() } else { (if (j_7875 < 3) { cr_7879.clone() } else { g_7864.clone() }) }), a_7865);
                                } else {
                                    if ((j_7875 > (-7)) && (q_7863 < (if (j_7875 > (-4)) { 2 } else { 1 }))) {
                                        self.f_px_20_0(X_7871, Y_7872, &cr_7879, a_7865);
                                    } else {
                                        self.f_px_20_0(X_7871, Y_7872, &(if ((q_7863 < 1) || (((q_7863 == 3) && ((j_7875 as f64) > ((-w_7874) * 0.8))) && (self.g_G_7133.r().nb_.r().get(((((i_7867 * 9) + 5) * 256) + (i32i(((j_7875 * 9) + 256)) & i32i(255)))) > 0.45))) { c_7880.clone() } else { (if (q_7863 < 3) { g_7864.clone() } else { d_7881.clone() }) }), a_7865);
                                    }
                                }
                            }
                            Y_7872 = Y_7872 + 1;
                        }
                    }
                    j_7875 = j_7875 + 1;
                }
            }
            i_7867 = i_7867 + 1;
        }
    }

    fn f_steam__1177(&self, k_7807: &R<S6>, s_7808: &R<S3>) {
        let mut hi_7809: Arr<f64> = <Arr<f64>>::u();
        let mut lo_7810: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7811: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7812: i64 = 0;
        let mut q_7813: [f64; 6] = <[f64; 6]>::u();
        let mut a_7814: f64 = f64::NAN;
        let mut m_7815: f64 = f64::NAN;
        let mut g_7816: f64 = f64::NAN;
        let mut sd_7817: i64 = 0;
        let mut ha_7818: f64 = f64::NAN;
        let mut i_2_10691: i64 = 0;
        let mut q_3_10693: [f64; 6] = <[f64; 6]>::u();
        let mut g_3_10695: f64 = f64::NAN;
        let mut a_3_10697: f64 = f64::NAN;
        hi_7809 = self.f_mix_4(&self.f_lit_1135_1([255.0, 255.0, 255.0], [1.0, 0.75, 0.75], f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), (0.2 + ((0.3 * self.g_P_7149.d[11].get()) * (1.0 - self.g_P_7149.d[5].get()))));
        lo_7810 = self.f_mix_4(&self.f_lit_1135_1([214.0, 220.0, 240.0], [0.8, 0.4, 0.4], f64::NAN), &self.g_CUR_7151.r().get(5), 0.35);
        cs_7811 = self.f_tones_1145(&lo_7810, &hi_7809, &Arr::of(vec![255.0, 255.0, 255.0]));
        m_7815 = self.g_P_7149.d[38].get();
        sd_7817 = self.f_side_1146();
        ha_7818 = (0.3 + (0.5 * self.g_P_7149.d[5].get()));
        i_7812 = 0;;
        'l1: while (i_7812 < 3) {
            q_7813 = self.g_ST_7208.get(i_7812);;
            g_7816 = (self.g_P_7149.d[0].get() * (0.5 + (0.5 * self.f_gust_1131(&k_7807, q_7813[0]))));;
            a_7814 = (((q_7813[2] * (1.0 - (0.42 * g_7816))) * (0.92 + (0.08 * m::sin(((k_7807.t_.get() * 0.5) + ((i_7812 * 2) as f64)))))) * (1.0 + (0.15 * m_7815)));;
            self.f_column_1138([q_7813[0], q_7813[1], a_7814, (q_7813[3] * (1.0 + (0.5 * self.g_P_7149.d[11].get()))), (q_7813[4] * (((1.0 + (0.3 * m_7815)) + (0.12 * self.g_P_7149.d[11].get())) + ((0.5 * self.g_P_7149.d[39].get()) * 0.3))), (4.0 + (28.0 * g_7816)), (((i_7812 * 3) + 1) as f64)], &cs_7811, 0.92, sd_7817, (k_7807.t_.get() * (3.6 - ((i_7812 as f64) * 0.4))), &self.g_HOTC_7165, ha_7818, &<R<S7>>::u());
            i_7812 = i_7812 + 1;
        }
        if (self.g_P_7149.d[11].get() > 0.05) {
            (Arr::<[f64; 5]>::of(vec![[36.0, 58.0, 27.0, 2.6, 6.5], [53.0, 60.0, 41.0, 3.6, 10.0], [64.0, 60.0, 29.0, 3.0, 8.0]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut q_7819: [f64; 5] = b0_; let mut i_7820: i64 = b1_;         self.f_column_1138([q_7819[0], q_7819[1], (q_7819[2] * (0.4 + (0.6 * self.g_P_7149.d[11].get()))), q_7819[3], q_7819[4], 5.0, (((i_7820 * 4) + 3) as f64)], &cs_7811, (self.g_P_7149.d[11].get() * 0.9), sd_7817, (k_7807.t_.get() * (3.0 + ((i_7820 as f64) * 0.5))), &self.g_HOTC_7165, ha_7818, &<R<S7>>::u());
 });
        }
        if (m_7815 > 0.06) {
            i_2_10691 = 0;;
            'l2: while (i_2_10691 < 5) {
                q_3_10693 = self.g_SX_7209.get(i_2_10691);;
                a_3_10697 = (self.f_clamp_2_0((((m_7815 * 1.15) - q_3_10693[5]) * 2.2), 0, 1) * (if (i_2_10691 == 1) { (1.0 - self.g_P_7149.d[11].get()) } else { 1.0 }));;
                if (a_3_10697 > 0.0) {
                    g_3_10695 = (self.g_P_7149.d[0].get() * (0.5 + (0.5 * self.f_gust_1131(&k_7807, q_3_10693[0]))));;
                    self.f_column_1138([q_3_10693[0], q_3_10693[1], (q_3_10693[2] * (0.6 + (0.5 * a_3_10697))), q_3_10693[3], (q_3_10693[4] * (0.7 + (0.4 * a_3_10697))), (2.0 + (24.0 * g_3_10695)), (((i_2_10691 * 5) + 2) as f64)], &cs_7811, (a_3_10697 * 0.72), sd_7817, (k_7807.t_.get() * (4.0 + ((i_2_10691 as f64) * 0.3))), &self.g_HOTC_7165, ha_7818, &<R<S7>>::u());
                }
                i_2_10691 = i_2_10691 + 1;
            }
        }
    }

    fn f_burst_1183(&self, k_7891: &R<S6>, x_7892: f64, y_7893: f64, u_7894: f64, c_7895: &Arr<f64>, a_7896: f64, sd_7897: i64) {
        let mut i_7898: i64 = 0;
        let mut j_7899: i64 = 0;
        let mut vx_7900: f64 = f64::NAN;
        let mut vy_7901: f64 = f64::NAN;
        let mut t_7902: f64 = f64::NAN;
        let mut n_7903: i64 = 0;
        let mut X_7904: f64 = f64::NAN;
        let mut Y_7905: f64 = f64::NAN;
        let mut f_7906: f64 = f64::NAN;
        let mut cs_7907: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        n_7903 = 11;
        f_7906 = (a_7896 * self.f_clamp_2_0(((1.0 - u_7894) * 2.2), 0, 1));
        cs_7907 = self.f_tones_1145(&self.f_mix_4(&c_7895, &self.g_HOTC_7165, 0.45), &c_7895, &Arr::of(vec![255.0, 255.0, 255.0]));
        self.f_column_1138([((x_7892 + 2.0) + (u_7894 * 5.0)), ((y_7893 + 1.0) - (u_7894 * 5.0)), (10.0 + (22.0 * m::sqrt(u_7894))), (1.5 + (4.0 * u_7894)), (4.0 + (8.0 * u_7894)), (5.0 + (10.0 * u_7894)), ((sd_7897 * 3) as f64)], &cs_7907, f_7906, (-1), (k_7891.t_.get() * 9.0), &self.g_HOTC_7165, (0.75 * (1.0 - u_7894)), &<R<S7>>::u());
        i_7898 = 0;;
        'l1: while (i_7898 < n_7903) {
            vx_7900 = ((((i_7898 - 5) as f64) * 3.4) + (self.f_hsh_615_1(((i_7898 * 3) + sd_7897)) * 5.0));;
            vy_7901 = ((15.0 + (15.0 * self.f_hsh_615_0((((i_7898 as f64) * 7.1) + (sd_7897 as f64))))) - (((i_7898 - 5).abs() as f64) * 1.3));;
            j_7899 = 0;;
            'l2: while (j_7899 < 6) {
                'c2: {
                    t_7902 = ((u_7894 * 1.7) - ((j_7899 as f64) * 0.07));;
                    if (t_7902 < 0.0) {
                        break 'c2;
                    }
                    X_7904 = (x_7892 + (vx_7900 * t_7902));;
                    Y_7905 = ((y_7893 - (vy_7901 * t_7902)) + ((11.0 * t_7902) * t_7902));;
                    if (Y_7905 > (y_7893 + 1.0)) {
                        break 'c2;
                    }
                    self.f_px_20_1(X_7904, Y_7905, &c_7895, (f_7906 * (1.0 - ((j_7899 as f64) * 0.14))));
                    if (j_7899 < 3) {
                        self.f_px_20_1((X_7904 + 1.0), Y_7905, &c_7895, (f_7906 * 0.85));
                    }
                }
                j_7899 = j_7899 + 1;
            }
            i_7898 = i_7898 + 1;
        }
    }

    fn f_bursts_1182(&self, k_7883: &R<S6>, s_7884: &R<S3>) {
        let mut st_7885: f64 = f64::NAN;
        let mut i_7886: i64 = 0;
        let mut u_7887: f64 = f64::NAN;
        let mut y_7888: f64 = f64::NAN;
        let mut x_7889: f64 = f64::NAN;
        let mut c_7890: Arr<f64> = <Arr<f64>>::u();
        st_7885 = s_7884.wt_.r().d[7].get();
        if (st_7885 < 0.25) {
            return;
        }
        c_7890 = self.f_mix_4(&self.f_lit_1135_1([244.0, 250.0, 255.0], [1.0, 0.85, 0.85], f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);;
        i_7886 = 0;;
        'l1: while (i_7886 < 3) {
            'c1: {
                u_7887 = ((self.f_m1_619_1(((k_7883.t_.get() / 7.5) + self.g_WV_7213.at(i_7886)[1]), 1) - 0.77) / 0.23);;
                if (u_7887 < 0.0) {
                    break 'c1;
                }
                y_7888 = self.g_WV_7213.at(i_7886)[0];;
                x_7889 = (54.0 - ((y_7888 - 54.0) * 1.2));;
                self.f_burst_1183(&k_7883, x_7889, y_7888, u_7887, &c_7890, st_7885, i_7886);
            }
            i_7886 = i_7886 + 1;
        }
    }

    fn f_mist_1180(&self, k_7829: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut gn_7830: f64 = f64::NAN;
        let mut F_7831: f64 = f64::NAN;
        let mut Z_7832: f64 = f64::NAN;
        let mut V_7833: f64 = f64::NAN;
        let mut j_7834: i64 = 0;
        let mut i_7835: i64 = 0;
        let mut x_7836: i64 = 0;
        let mut y_7837: i64 = 0;
        let mut a_7838: f64 = f64::NAN;
        let mut g_7839: f64 = f64::NAN;
        let mut c_7840: Arr<f64> = <Arr<f64>>::u();
        let mut c0_7841: f64 = f64::NAN;
        let mut c1_7842: f64 = f64::NAN;
        let mut c2_7843: f64 = f64::NAN;
        let mut w_7844: f64 = f64::NAN;
        let mut f_7845: f64 = f64::NAN;
        let mut gz_7846: Ta<f32> = <Ta<f32>>::u();
        let mut gg_7847: Ta<f32> = <Ta<f32>>::u();
        let mut lv_7848: Ta<u8> = <Ta<u8>>::u();
        let mut nb_7849: Ta<f32> = <Ta<f32>>::u();
        let mut sb_7850: Ta<f32> = <Ta<f32>>::u();
        let mut o1_7851: i64 = 0;
        let mut o2_7852: i64 = 0;
        let mut r1_7853: i64 = 0;
        let mut r2_7854: i64 = 0;
        let mut r3_7855: i64 = 0;
        let mut r_7856: f64 = f64::NAN;
        let mut o3_7857: i64 = 0;
        let mut wh_7858: Arr<f64> = <Arr<f64>>::u();
        let mut b_7859: f64 = f64::NAN;
        let mut n_7860: f64 = f64::NAN;
        let mut a_2_10704: f64 = f64::NAN;
        let mut f_3_10708: f64 = f64::NAN;
        let mut f_4_10709: f64 = f64::NAN;
        let mut b_2_10712: f64 = f64::NAN;
        let mut b_3_10713: f64 = f64::NAN;
        gn_7830 = (16.0 + (32.0 * self.g_HWT_7152.r().get(2)));
        F_7831 = self.g_P_7149.d[8].get();
        Z_7832 = (self.g_P_7149.d[40].get() * 0.7);
        V_7833 = self.g_P_7149.d[11].get();
        if (((F_7831 + self.g_P_7149.d[40].get()) + V_7833) < 0.01) {
            return;
        }
        j_7834 = 0;
        i_7835 = 0;
        c_7840 = self.g_CUR_7151.r().get(5);
        c0_7841 = c_7840.get(0);
        c1_7842 = c_7840.get(1);
        c2_7843 = c_7840.get(2);
        w_7844 = (((0.85 + (0.75 * self.g_P_7149.d[5].get())) * F_7831) * self.g_BR_7153.get());
        gz_7846 = self.g_G_7133.r().z_.get();
        gg_7847 = self.g_G_7133.r().gl_.get();
        lv_7848 = self.g_G_7133.r().lv_.get();
        nb_7849 = self.g_G_7133.r().nb_.get();
        sb_7850 = self.g_G_7133.r().st_.get();
        o1_7851 = i64f(m::floor((k_7829.t_.get() * 1.3)));
        o2_7852 = i64f(m::floor((k_7829.t_.get() * 2.0)));
        o3_7857 = i64f(m::floor((k_7829.t_.get() * 6.0)));
        wh_7858 = self.f_mix_4(&self.f_lit_1135_1([255.0, 255.0, 255.0], [1.0, 0.8, 0.8], f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), (0.5 * (1.0 - self.g_P_7149.d[5].get())));
        y_7837 = 0;;
        'l1: while (y_7837 < 64) {
            r1_7853 = i32i(i32i((i32i(((i32i(y_7837) >> (1 & 31)) + 20)) & i32i(63))) << (8 & 31));;
            r2_7854 = i32i(i32i((i32i(y_7837) & i32i(63))) << (8 & 31));;
            r3_7855 = i32i(i32i((i32i(((y_7837 * 2) + o3_7857)) & i32i(63))) << (8 & 31));;
            x_7836 = 0;;
            'l2: while (x_7836 < 128) {
                'c2: {
                    a_7838 = (gz_7846.get(i_7835) * Z_7832);;
                    if (F_7831 > 0.004) {
                        a_7838 = (a_7838 + (F_7831 * ((((gz_7846.get(i_7835) * 1.35) - 0.53) + (0.6 * nb_7849.get((r1_7853 + (i32i((x_7836 - o1_7851)) & i32i(255)))))) + (0.4 * sb_7850.get((r2_7854 + (i32i((x_7836 - o2_7852)) & i32i(255))))))));;
                    }
                    if (a_7838 < 0.0) {
                        a_7838 = 0.0;;
                    } else {
                        if (a_7838 > 0.92) {
                            a_7838 = 0.92;;
                        }
                    }
                    g_7839 = (if (y_7837 < 13) { 0.0 } else { (gg_7847.get(i_7835) * w_7844) });;
                    if (lv_7848.geti(i_7835) != 0) {
                        a_7838 = (a_7838 * 0.6);;
                        if tr(F_7831) {
                            a_7838 = m::max(a_7838, (0.22 * F_7831));;
                        }
                    } else {
                        a_7838 = (a_7838 + (g_7839 * 0.25));;
                        if (a_7838 > 0.92) {
                            a_7838 = 0.92;;
                        }
                    }
                    if (a_7838 >= 0.0625) {
                        a_2_10704 = ((i64f(m::floor((a_7838 * 16.0))) as f64) / 16.0);;
                        f_7845 = m::min(1.4, ((i64f(m::floor((g_7839 * 12.0))) as f64) / 12.0));;
                        r_7856 = (c0_7841 + (140.0 * f_7845));;
                        if (r_7856 > 255.0) {
                            r_7856 = 255.0;;
                        }
                        { let t0 = j_7834; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_7856 - (l_g_fb_5.geti(j_7834) as f64)) * a_2_10704)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_7834 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c1_7842 + (gn_7830 * f_7845)) - (l_g_fb_5.geti((j_7834 + 1)) as f64)) * a_2_10704)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_7834 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((m::max(0.0, (c2_7843 - (84.0 * f_7845))) - (l_g_fb_5.geti((j_7834 + 2)) as f64)) * a_2_10704)); l_g_fb_5.set(t6, t8);  };
                    }
                    if ((V_7833 > 0.02) && (self.g_G_7133.r().vl_.r().get(i_7835) > 0.05)) {
                        n_7860 = (nb_7849.get((r3_7855 + (i32i((x_7836 * 2)) & i32i(255)))) - 0.5);;
                        b_7859 = ((((self.g_G_7133.r().vl_.r().get(i_7835) * 1.25) * V_7833) + (n_7860 * 1.3)) - 0.3);;
                        if (b_7859 <= 0.0) {
                            break 'c2;
                        }
                        b_2_10712 = (if (b_7859 > 0.8) { 0.8 } else { b_7859 });;
                        if (lv_7848.geti(i_7835) != 0) {
                            b_2_10712 = (b_2_10712 * 0.3);;
                        }
                        b_3_10713 = ((i64f(m::floor(((b_2_10712 * 5.0) + 0.5))) as f64) / 5.0);;
                        f_3_10708 = self.f_clamp_2_4((((gg_7847.get(i_7835) * 1.1) - (n_7860 * 1.2)) - 0.1), 0, 0.9);;
                        f_4_10709 = (((i64f(m::floor((f_3_10708 * 6.0))) as f64) / 6.0) * (0.55 + (0.35 * self.g_P_7149.d[5].get())));;
                        { let t9 = j_7834; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + (((wh_7858.get(0) + ((255.0 - wh_7858.get(0)) * f_4_10709)) - (l_g_fb_5.geti(j_7834) as f64)) * b_3_10713)); l_g_fb_5.set(t9, t11);  };
                        { let t12 = (j_7834 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + (((wh_7858.get(1) + ((120.0 - wh_7858.get(1)) * f_4_10709)) - (l_g_fb_5.geti((j_7834 + 1)) as f64)) * b_3_10713)); l_g_fb_5.set(t12, t14);  };
                        { let t15 = (j_7834 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + (((wh_7858.get(2) + ((60.0 - wh_7858.get(2)) * f_4_10709)) - (l_g_fb_5.geti((j_7834 + 2)) as f64)) * b_3_10713)); l_g_fb_5.set(t15, t17);  };
                    }
                }
                x_7836 = x_7836 + 1; i_7835 = i_7835 + 1; j_7834 = (j_7834 + 3);;
            }
            y_7837 = y_7837 + 1;
        }
    }

    fn f_hiss_1179(&self, k_7821: &R<S6>, s_7822: &R<S3>) {
        let mut Q_7823: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7824: i64 = 0;
        let mut q_7825: Arr<f64> = <Arr<f64>>::u();
        let mut u_7826: f64 = f64::NAN;
        let mut hi_7827: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7828: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        Q_7823 = { let t0 = s_7822.hs_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<Arr<f64>>::of(vec![]); s_7822.hs_.set(t1.clone()); t1 } } };
        if !(Q_7823.len() != 0) {
            return;
        }
        hi_7827 = self.f_mix_4(&self.f_lit_1135_1([255.0, 255.0, 255.0], [1.0, 0.8, 0.8], f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);;
        cs_7828 = self.f_tones_1145(&self.f_mix_4(&hi_7827, &self.g_HOTC_7165, 0.25), &hi_7827, &Arr::of(vec![255.0, 255.0, 255.0]));;
        i_7824 = (Q_7823.len() - 1);;
        'l1: while (i_7824 >= 0) {
            'c1: {
                q_7825 = Q_7823.get(i_7824);;
                {  let t2 = q_7825.get(2); let t3 = (t2 + (k_7821.dt_.get() * 1.3)); q_7825.set(2, t3);  };
                if (q_7825.get(2) > 1.0) {
                    let _ = Q_7823.splice((i_7824 as f64), 1.0, vec![]);
                    break 'c1;
                }
                u_7826 = q_7825.get(2);;
                self.f_column_1138([q_7825.get(0), (q_7825.get(1) - (u_7826 * 3.0)), ((3.0 + (8.0 * m::sqrt(u_7826))) * q_7825.get(3)), (0.7 * q_7825.get(3)), ((1.0 + (1.6 * u_7826)) * q_7825.get(3)), (1.0 + (self.g_P_7149.d[0].get() * 9.0)), q_7825.get(0)], &cs_7828, (0.9 * (1.0 - (u_7826 * u_7826))), (-1), (k_7821.t_.get() * 4.0), &self.g_HOTC_7165, 0.3, &<R<S7>>::u());
            }
            i_7824 = i_7824 - 1;
        }
    }

    fn f_embers_1176(&self, k_7795: &R<S6>, s_7796: &R<S3>) {
        let mut E_7797: Arr<R<S10>> = <Arr<R<S10>>>::u();
        let mut i_7798: i64 = 0;
        let mut q_7799: R<S10> = <R<S10>>::u();
        let mut dt_7800: f64 = f64::NAN;
        let mut n_7801: i64 = 0;
        let mut a_7802: f64 = f64::NAN;
        let mut v_7803: bool = false;
        let mut X_7804: f64 = f64::NAN;
        let mut Y_7805: f64 = f64::NAN;
        let mut c_7806: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_10684: i64 = 0;
        E_7797 = { let t0 = s_7796.em_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S10>>::of(vec![]); s_7796.em_.set(t1.clone()); t1 } } };
        dt_7800 = k_7795.dt_.get();
        n_7801 = 30;
        if !(E_7797.len() != 0) {
            i_7798 = 0;;
            'l1: while (i_7798 < n_7801) {
                let _ = E_7797.clone().push({ let t2: f64 = self.f_hsh_615_0(((i_7798 as f64) * 3.3)); let t3: bool = (self.f_hsh_615_0(((i_7798 as f64) * 5.1)) < self.g_P_7149.d[41].get()); let t4: f64 = (self.f_hsh_615_1(i_7798) - 0.5); let t5: f64 = self.f_hsh_615_1((i_7798 * 7)); R::new(S10 { u_: Cell::new(t2), on_: Cell::new(t3), x_: Cell::new(t4), r_: Cell::new(t5) }) });
                i_7798 = i_7798 + 1;
            }
        }
        i_3_10684 = 0;;
        'l2: while (i_3_10684 < n_7801) {
            'c2: {
                q_7799 = E_7797.get(i_3_10684);;
                {  let t6 = q_7799.u_.get(); let t7 = (t6 + (dt_7800 / (2.4 + (q_7799.r_.get() * 1.8)))); q_7799.u_.set(t7);  };
                if (q_7799.u_.get() > 1.0) {
                    q_7799.u_.set(0.0);;
                    {  let t8 = (self.f_hsh_615_0(((i_3_10684 as f64) * 5.1)) < self.g_P_7149.d[41].get()); q_7799.on_.set(t8); };
                    q_7799.x_.set((self.rng.next() - 0.5));;
                }
                if !q_7799.on_.get() {
                    break 'c2;
                }
                v_7803 = ((i_3_10684 % 4) == 0);;
                X_7804 = ((((if v_7803 { 82.0 } else { (if ((i_3_10684 % 4) == 1) { (74.0 + (q_7799.x_.get() * 24.0)) } else { (94.0 + (q_7799.x_.get() * 13.0)) }) }) + ((q_7799.x_.get() * 8.0) * q_7799.u_.get())) + (m::sin(((q_7799.u_.get() * 5.0) + (i_3_10684 as f64))) * 1.6)) + ((self.g_P_7149.d[0].get() * ((if v_7803 { 26 } else { 40 }) as f64)) * m::pow(q_7799.u_.get(), 1.3)));;
                Y_7805 = (if v_7803 { ((15.0 - (m::sin((q_7799.u_.get() * 2.4)) * (7.0 + (5.0 * q_7799.r_.get())))) + (q_7799.u_.get() * 5.0)) } else { (((if ((i_3_10684 % 4) == 1) { 55 } else { 46 }) as f64) - ((q_7799.u_.get() * (12.0 + (12.0 * q_7799.r_.get()))) * (1.0 - (0.35 * self.g_P_7149.d[0].get())))) });;
                a_7802 = (1.0 - (q_7799.u_.get() * q_7799.u_.get()));;
                c_7806 = (if (q_7799.u_.get() < 0.35) { Arr::of(vec![255.0, 240.0, 160.0]) } else { (if (q_7799.u_.get() < 0.7) { Arr::of(vec![255.0, 176.0, 64.0]) } else { Arr::of(vec![240.0, 96.0, 44.0]) }) });;
                self.f_px_20_1(X_7804, Y_7805, &c_7806, a_7802);
                if ((self.g_P_7149.d[0].get() > 0.4) && !v_7803) {
                    self.f_px_20_1((X_7804 - 1.0), (Y_7805 + ((if (q_7799.u_.get() < 0.4) { 1 } else { 0 }) as f64)), &c_7806, ((a_7802 * 0.55) * self.g_P_7149.d[0].get()));
                    if ((i_3_10684 % 3) == 0) {
                        self.f_px_20_1((X_7804 - 2.0), (Y_7805 + 1.0), &c_7806, ((a_7802 * 0.4) * self.g_P_7149.d[0].get()));
                    }
                }
            }
            i_3_10684 = i_3_10684 + 1;
        }
    }

    fn f_puffAt_1189(&self, x_7959: f64, y_7960: f64, r_7961: f64, HS_7946: &Arr<Arr<f64>>) {
        if (HS_7946.len() < 16) {
            let _ = HS_7946.push(Arr::<f64>::of(vec![x_7959, y_7960, 0.0, r_7961]));
        }
    }

    fn f_px_20_3(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8028: i64 = 0;
        let mut y_2_8029: i64 = 0;
        let mut c_2_8030: Arr<f64> = <Arr<f64>>::u();
        x_2_8028 = i64f(m::floor(x_367));;
        y_2_8029 = i64f(m::floor(y_368));;
        if (((((x_2_8028 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8028 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8029 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8029 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8030 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8029 * 128) + x_2_8028) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_8030.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8030.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8030.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8030.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8030.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8030.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_falling_1188(&self, k_7931: &R<S6>, s_7932: &R<S3>) {
        let l_g_NN_7178 = self.g_NN_7178.sl();
        let mut i_7933: i64 = 0;
        let mut q_7934: R<S11> = <R<S11>>::u();
        let mut j_7935: i64 = 0;
        let mut a_7936: f64 = f64::NAN;
        let mut dt_7937: f64 = f64::NAN;
        let mut t_7938: f64 = f64::NAN;
        let mut R_7939: Arr<R<S11>> = <Arr<R<S11>>>::u();
        let mut c_7940: Arr<f64> = <Arr<f64>>::u();
        let mut n_7941: i64 = 0;
        let mut sl_7942: f64 = f64::NAN;
        let mut Lh_7943: i64 = 0;
        let mut x_7944: i64 = 0;
        let mut y_7945: i64 = 0;
        let mut HS_7946: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rn_7947: f64 = f64::NAN;
        let mut st_7948: f64 = f64::NAN;
        let mut hl_7949: f64 = f64::NAN;
        let mut fk_7950: f64 = f64::NAN;
        let mut big_7951: f64 = f64::NAN;
        let mut g_7953: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut F_7954: Arr<R<S12>> = <Arr<R<S12>>>::u();
        let mut wc_7955: Arr<f64> = <Arr<f64>>::u();
        let mut sc__7956: Arr<f64> = <Arr<f64>>::u();
        let mut Q_7957: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut gg_7958: f64 = f64::NAN;
        let mut i_3_10745: i64 = 0;
        let mut i_4_10746: i64 = 0;
        let mut i_5_10747: i64 = 0;
        let mut i_6_10748: i64 = 0;
        let mut i_7_10749: i64 = 0;
        let mut i_8_10750: i64 = 0;
        let mut q_3_10752: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_10753: R<S12> = <R<S12>>::u();
        let mut q_5_10754: R<S13> = <R<S13>>::u();
        let mut a_3_10756: i64 = 0;
        let mut x_3_10758: i64 = 0;
        let mut x_4_10759: i64 = 0;
        let mut y_3_10761: i64 = 0;
        let mut y_4_10762: i64 = 0;
        let mut j_3_10765: i64 = 0;
        let mut n_3_10767: f64 = f64::NAN;
        let mut n_4_10768: i64 = 0;
        dt_7937 = k_7931.dt_.get();
        t_7938 = k_7931.t_.get();
        R_7939 = { let t0 = s_7932.rn_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S11>>::of(vec![]); s_7932.rn_.set(t1.clone()); t1 } } };
        HS_7946 = { let t2 = s_7932.hs_.get(); if t2.some() { t2 } else { {  let t3 = Arr::<Arr<f64>>::of(vec![]); s_7932.hs_.set(t3.clone()); t3 } } };
        c_7940 = self.f_mix_4(&self.f_lit_1135_3([236.0, 246.0, 255.0], 0.95, f64::NAN), &Arr::of(vec![236.0, 246.0, 255.0]), (0.4 + (0.3 * self.g_HWT_7152.r().get(1))));;
        rn_7947 = self.f_clamp_2_0(((self.g_P_7149.d[2].get() - 0.12) * 1.15), 0, 1);
        st_7948 = self.f_clamp_2_0(((self.g_P_7149.d[42].get() - 0.25) * 1.35), 0, 1);
        hl_7949 = self.f_clamp_2_0(((self.g_P_7149.d[43].get() - 0.25) * 1.35), 0, 1);
        fk_7950 = self.f_clamp_2_0(((self.g_P_7149.d[39].get() - 0.25) * 1.35), 0, 1);
        big_7951 = s_7932.wt_.r().d[6].get();
        if !(R_7939.len() != 0) {
            i_7933 = 0;;
            'l1: while (i_7933 < 130) {
                let _ = R_7939.clone().push({ let t4: f64 = ((self.f_hsh_615_0(((i_7933 as f64) * 3.3)) * 150.0) - 20.0); let t5: f64 = (self.f_hsh_615_0(((i_7933 as f64) * 5.1)) * 70.0); let t6: f64 = (30.0 + (self.f_hsh_615_0(((i_7933 as f64) * 9.7)) * 34.0)); let t7: bool = (self.f_hsh_615_0(((i_7933 as f64) * 1.9)) < rn_7947); let t8: f64 = self.f_hsh_615_0(((i_7933 as f64) * 1.9)); let t9: f64 = ((i_7933 % 3) as f64); R::new(S11 { x_: Cell::new(t4), y_: Cell::new(t5), g_: Cell::new(t6), on_: Cell::new(t7), r_: Cell::new(t8), d_: Cell::new(t9) }) });
                i_7933 = i_7933 + 1;
            }
        }
        sl_7942 = ((self.g_P_7149.d[0].get() * 0.62) + 0.03);;
        i_3_10745 = 0;;
        'l2: while (i_3_10745 < 130) {
            'c2: {
                q_7934 = R_7939.get(i_3_10745);;
                a_7936 = (((if tr(q_7934.d_.get()) { 58 } else { 44 }) as f64) * (0.9 + (q_7934.r_.get() * 0.2)));;
                {  let t10 = q_7934.y_.get(); let t11 = (t10 + (a_7936 * dt_7937)); q_7934.y_.set(t11);  };
                {  let t12 = q_7934.x_.get(); let t13 = (t12 + ((a_7936 * sl_7942) * dt_7937)); q_7934.x_.set(t13);  };
                if (q_7934.y_.get() > q_7934.g_.get()) {
                    x_7944 = i64f(m::floor(q_7934.x_.get()));;
                    y_7945 = i64f(m::floor(q_7934.g_.get()));;
                    if (((q_7934.on_.get() && (x_7944 > 0)) && (x_7944 < 128)) && (y_7945 < 64)) {
                        if (self.g_G_7133.r().lv_.r().geti(((y_7945 * 128) + x_7944)) != 0) {
                            self.f_puffAt_1189((x_7944 as f64), (y_7945 as f64), (0.8 + ((y_7945 as f64) / 90.0)), &HS_7946);
                        } else {
                            let _ = ({  let t14 = { let t15 = s_7932.rg_.get(); if t15.some() { t15 } else { Arr::<Arr<f64>>::of(vec![]) } }; s_7932.rg_.set(t14.clone()); t14 }).push(Arr::<f64>::of(vec![(x_7944 as f64), (y_7945 as f64), 0.0]));
                        }
                    }
                    q_7934.y_.set((-4.0 - (self.rng.next() * 14.0)));;
                    q_7934.x_.set(((self.rng.next() * (128.0 + ((34.0 * sl_7942) * 2.0))) - (60.0 * sl_7942)));;
                    q_7934.g_.set((30.0 + (self.rng.next() * 34.0)));;
                    q_7934.on_.set((self.rng.next() < rn_7947));;
                }
                if !q_7934.on_.get() {
                    break 'c2;
                }
                Lh_7943 = i64f(m::round((((if tr(q_7934.d_.get()) { 4 } else { 2 }) as f64) + (big_7951 * 4.0))));;
                j_7935 = 0;;
                'l3: while (j_7935 < Lh_7943) {
                    x_3_10758 = i64f(m::floor((q_7934.x_.get() - ((j_7935 as f64) * sl_7942))));;
                    y_3_10761 = i64f(m::floor((q_7934.y_.get() - (j_7935 as f64))));;
                    if ((((x_3_10758 >= 0) && (x_3_10758 < 128)) && (y_3_10761 >= 0)) && (y_3_10761 < 64)) {
                        self.f_bl3_618_0((((y_3_10761 * 128) + x_3_10758) * 3), &c_7940, ((if tr(q_7934.d_.get()) { 0.62 } else { 0.34 }) * (1.0 - (((j_7935 as f64) / (Lh_7943 as f64)) * 0.6))));
                    }
                    j_7935 = j_7935 + 1;
                }
            }
            i_3_10745 = i_3_10745 + 1;
        }
        g_7953 = { let t16 = s_7932.rg_.get(); if t16.some() { t16 } else { Arr::<Arr<f64>>::of(vec![]) } };
        if (g_7953.len() > 26) {
            let _ = g_7953.splice(0.0, ((g_7953.len() - 26) as f64), vec![]);
        }
        i_4_10746 = (g_7953.len() - 1);;
        'l4: while (i_4_10746 >= 0) {
            'c4: {
                q_3_10752 = g_7953.get(i_4_10746);;
                {  let t17 = q_3_10752.get(2); let t18 = (t17 + (dt_7937 * 1.6)); q_3_10752.set(2, t18);  };
                if (q_3_10752.get(2) >= 1.0) {
                    let _ = g_7953.splice((i_4_10746 as f64), 1.0, vec![]);
                    break 'c4;
                }
                n_7941 = l_g_NN_7178.getif(((q_3_10752.get(1) * 128.0) + q_3_10752.get(0)));;
                if ((n_7941 >= 35) && (n_7941 < 40)) {
                    a_3_10756 = (1 + i64f(m::floor((q_3_10752.get(2) * 3.0))));;
                    self.f_px_20_1((q_3_10752.get(0) - (a_3_10756 as f64)), q_3_10752.get(1), &c_7940, (0.6 * (1.0 - q_3_10752.get(2))));
                    self.f_px_20_1((q_3_10752.get(0) + (a_3_10756 as f64)), q_3_10752.get(1), &c_7940, (0.6 * (1.0 - q_3_10752.get(2))));
                } else {
                    if ((q_3_10752.get(2) < 0.5) && (q_3_10752.get(1) > 44.0)) {
                        self.f_px_20_1((q_3_10752.get(0) - 1.0), (q_3_10752.get(1) - 1.0), &c_7940, 0.5);
                        self.f_px_20_1((q_3_10752.get(0) + 1.0), (q_3_10752.get(1) - 1.0), &c_7940, 0.5);
                    }
                }
            }
            i_4_10746 = i_4_10746 - 1;
        }
        F_7954 = { let t19 = s_7932.fk_.get(); if t19.some() { t19 } else { {  let t20 = Arr::<R<S12>>::of(vec![]); s_7932.fk_.set(t20.clone()); t20 } } };
        if !(F_7954.len() != 0) {
            i_5_10747 = 0;;
            'l5: while (i_5_10747 < 90) {
                let _ = F_7954.clone().push({ let t21: f64 = (self.f_hsh_615_0(((i_5_10747 as f64) * 4.1)) * 128.0); let t22: f64 = (self.f_hsh_615_0(((i_5_10747 as f64) * 6.3)) * 64.0); let t23: f64 = ((if (self.f_hsh_615_0(((i_5_10747 as f64) * 2.3)) < fk_7950) { 1 } else { (if ((i_5_10747 < 60) && (self.f_hsh_615_0(((i_5_10747 as f64) * 2.3)) < st_7948)) { 2 } else { 0 }) }) as f64); let t24: f64 = (5.5 + (self.f_hsh_615_1(i_5_10747) * 5.0)); let t25: bool = ((i_5_10747 % 3) == 0); R::new(S12 { x_: Cell::new(t21), y_: Cell::new(t22), on_: Cell::new(t23), v_: Cell::new(t24), b_: Cell::new(t25) }) });
                i_5_10747 = i_5_10747 + 1;
            }
        }
        wc_7955 = self.f_mix_4(&self.f_lit_1135_3([255.0, 255.0, 255.0], 0.95, f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        sc__7956 = self.f_mix_4(&wc_7955, &self.g_CUR_7151.r().get(5), 0.15);
        i_6_10748 = 0;;
        'l6: while (i_6_10748 < 90) {
            'c6: {
                q_4_10753 = F_7954.get(i_6_10748);;
                {  let t26 = q_4_10753.y_.get(); let t27 = (t26 + (dt_7937 * (if (q_4_10753.on_.get() == 2.0) { 30.0 } else { q_4_10753.v_.get() }))); q_4_10753.y_.set(t27);  };
                {  let t28 = q_4_10753.x_.get(); let t29 = (t28 + ((dt_7937 * (1.0 + (self.g_P_7149.d[0].get() * 26.0))) * ((if (q_4_10753.on_.get() == 2.0) { 3 } else { 1 }) as f64))); q_4_10753.x_.set(t29);  };
                if (q_4_10753.y_.get() > (if q_4_10753.b_.get() { 63.0 } else { (36.0 + (27.0 * self.f_hsh_615_1((i_6_10748 * 8)))) })) {
                    q_4_10753.y_.set((-2.0 - (self.rng.next() * 8.0)));;
                    q_4_10753.x_.set(((self.rng.next() * 132.0) - 4.0));;
                    n_3_10767 = self.rng.next();;
                    q_4_10753.on_.set(((if (n_3_10767 < fk_7950) { 1 } else { (if ((i_6_10748 < 60) && (self.rng.next() < st_7948)) { 2 } else { 0 }) }) as f64));;
                }
                if !tr(q_4_10753.on_.get()) {
                    break 'c6;
                }
                x_4_10759 = i64f(m::floor((q_4_10753.x_.get() + (if (q_4_10753.on_.get() == 1.0) { (m::sin(((t_7938 * 0.8) + (i_6_10748 as f64))) * 2.0) } else { 0.0 }))));;
                y_4_10762 = i64f(m::floor(q_4_10753.y_.get()));;
                if ((x_4_10759 < 0) || (x_4_10759 >= 128)) {
                    break 'c6;
                }
                if (((y_4_10762 > 26) && (y_4_10762 < 62)) && (self.g_G_7133.r().lv_.r().geti((((y_4_10762 + 1) * 128) + x_4_10759)) != 0)) {
                    break 'c6;
                }
                if (q_4_10753.on_.get() == 2.0) {
                    self.f_px_20_0(x_4_10759, y_4_10762, &sc__7956, 0.9);
                    self.f_px_20_0(x_4_10759, (y_4_10762 - 1), &sc__7956, 0.6);
                    if q_4_10753.b_.get() {
                        self.f_px_20_0((x_4_10759 + 1), y_4_10762, &sc__7956, 0.8);
                        self.f_px_20_0(x_4_10759, (y_4_10762 - 2), &sc__7956, 0.35);
                    }
                } else {
                    self.f_px_20_0(x_4_10759, y_4_10762, &wc_7955, 0.95);
                    if q_4_10753.b_.get() {
                        self.f_px_20_0((x_4_10759 + 1), y_4_10762, &wc_7955, 0.8);
                        self.f_px_20_0(x_4_10759, (y_4_10762 + 1), &wc_7955, 0.8);
                        self.f_px_20_0((x_4_10759 + 1), (y_4_10762 + 1), &wc_7955, 0.6);
                    }
                }
            }
            i_6_10748 = i_6_10748 + 1;
        }
        Q_7957 = { let t30 = s_7932.hb_.get(); if t30.some() { t30 } else { {  let t31 = Arr::<R<S13>>::of(vec![]); s_7932.hb_.set(t31.clone()); t31 } } };
        if !(Q_7957.len() != 0) {
            i_7_10749 = 0;;
            'l7: while (i_7_10749 < 44) {
                let _ = Q_7957.clone().push({ let t32: f64 = (self.f_hsh_615_0(((i_7_10749 as f64) * 4.7)) * 128.0); let t33: f64 = ((self.f_hsh_615_0(((i_7_10749 as f64) * 5.9)) * 60.0) - 4.0); let t34: f64 = (33.0 + (self.f_hsh_615_0(((i_7_10749 as f64) * 8.1)) * 30.0)); let t35: f64 = 58.0; let t36: f64 = 0.0; let t37: bool = (self.f_hsh_615_0(((i_7_10749 as f64) * 3.9)) < hl_7949); R::new(S13 { x_: Cell::new(t32), y_: Cell::new(t33), g_: Cell::new(t34), v_: Cell::new(t35), b_: Cell::new(t36), on_: Cell::new(t37), k_: Cell::new(f64::NAN) }) });
                i_7_10749 = i_7_10749 + 1;
            }
        }
        i_8_10750 = 0;;
        'l8: while (i_8_10750 < 44) {
            'c8: {
                q_5_10754 = Q_7957.get(i_8_10750);;
                gg_7958 = q_5_10754.g_.get();
                {  let t38 = q_5_10754.v_.get(); let t39 = (t38 + ((130.0 * dt_7937) * ((if tr(q_5_10754.b_.get()) { 1 } else { 0 }) as f64))); q_5_10754.v_.set(t39);  };
                {  let t40 = q_5_10754.y_.get(); let t41 = (t40 + (q_5_10754.v_.get() * dt_7937)); q_5_10754.y_.set(t41);  };
                {  let t42 = q_5_10754.x_.get(); let t43 = (t42 + (dt_7937 * (if tr(q_5_10754.b_.get()) { q_5_10754.k_.get() } else { 7.0 }))); q_5_10754.x_.set(t43);  };
                if ((q_5_10754.y_.get() >= gg_7958) && (q_5_10754.v_.get() > 0.0)) {
                    j_3_10765 = ((self.f_clamp_2_1(i64f(m::floor(gg_7958)), 0, 63) * 128) + self.f_clamp_2_1(i64f(m::floor(q_5_10754.x_.get())), 0, 127));;
                    n_4_10768 = l_g_NN_7178.geti(j_3_10765);;
                    if (q_5_10754.on_.get() && (self.g_G_7133.r().lv_.r().geti(j_3_10765) != 0)) {
                        self.f_puffAt_1189(q_5_10754.x_.get(), gg_7958, 1.1, &HS_7946);
                        let _ = ({  let t44 = { let t45 = s_7932.pt_.get(); if t45.some() { t45 } else { Arr::<Arr<f64>>::of(vec![]) } }; s_7932.pt_.set(t44.clone()); t44 }).push(Arr::<f64>::of(vec![(i64f(m::floor(q_5_10754.x_.get())) as f64), (i64f(m::floor(gg_7958)) as f64), 0.0]));
                        if (s_7932.pt_.r().len() > 24) {
                            let _ = s_7932.pt_.r().shift();
                        }
                    }
                    if (((q_5_10754.b_.get() < 2.0) && !(self.g_G_7133.r().lv_.r().geti(j_3_10765) != 0)) && !((n_4_10768 >= 35) && (n_4_10768 < 40))) {
                        q_5_10754.y_.set(gg_7958);;
                        {  let t46 = q_5_10754.b_.get(); let n_ = t46 + 1.0; q_5_10754.b_.set(n_);  };
                        q_5_10754.v_.set(((if (q_5_10754.b_.get() == 1.0) { (-36) } else { (-19) }) as f64));;
                        q_5_10754.k_.set(((self.rng.next() - 0.5) * 26.0));;
                    } else {
                        q_5_10754.y_.set((-3.0 - (self.rng.next() * 30.0)));;
                        q_5_10754.x_.set((if ((i_8_10750 % 5) < 2) { (60.0 + (self.rng.next() * 46.0)) } else { (self.rng.next() * 128.0) }));;
                        q_5_10754.g_.set((33.0 + (self.rng.next() * 30.0)));;
                        q_5_10754.v_.set(58.0);;
                        q_5_10754.b_.set(0.0);;
                        q_5_10754.on_.set((self.rng.next() < hl_7949));;
                    }
                }
                if !q_5_10754.on_.get() {
                    break 'c8;
                }
                self.f_px_20_3(q_5_10754.x_.get(), q_5_10754.y_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 1);
                if (q_5_10754.g_.get() > 44.0) {
                    self.f_px_20_3((q_5_10754.x_.get() + 1.0), q_5_10754.y_.get(), &wc_7955, 1);
                    self.f_px_20_3(q_5_10754.x_.get(), (q_5_10754.y_.get() + 1.0), &wc_7955, 1);
                    self.f_px_20_3((q_5_10754.x_.get() + 1.0), (q_5_10754.y_.get() + 1.0), &self.f_mix_4(&wc_7955, &Arr::of(vec![144.0, 176.0, 208.0]), 0.4), 1);
                }
            }
            i_8_10750 = i_8_10750 + 1;
        }
    }

    fn f_even_1190(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7962: i64 = 0;
        let mut n_7963: i64 = 0;
        i_7962 = 0;
        n_7963 = (8192 * 3);
        'l1: while (i_7962 < n_7963) {
            l_g_fb_5.seti(i_7962, (i32i((i32i(l_g_fb_5.geti(i_7962)) & i32i(252))) | i32i(2)));;
            i_7962 = i_7962 + 1;
        }
    }

    fn f_anon_1191(&self, c_7964: &R<S4>, o_7965: &R<S0>) {
        let mut k_7966: R<S6> = <R<S6>>::u();
        let mut s_7967: R<S3> = <R<S3>>::u();
        let mut sc_7968: Sym = Sym(0);
        let mut f_7969: R<S7> = <R<S7>>::u();
        k_7966 = self.f_wk_88(&c_7964, &o_7965);
        s_7967 = { let t0 = c_7964.st_.r().lvv_.get(); if t0.some() { t0 } else { { let t1 = c_7964.st_.get(); let t2 = R::new(S3 { el_: Cell::new(f64::NAN), bx_: Cell::new(f64::NAN), by_: Cell::new(f64::NAN), wind_: Cell::new(f64::NAN), dr_: Cell::new(f64::NAN), sw_: Cell::new(f64::NAN), fl_: Cell::new(f64::NAN), p_: JC::new(<Arr<f64>>::u()), acc_: Cell::new(f64::NAN), rp_: JC::new(<Arr<f64>>::u()), sm_: JC::new(<Arr<f64>>::u()), smt_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), rot_: Cell::new(f64::NAN), cr_: Cell::new(f64::NAN), hot_: Cell::new(f64::NAN), tw_: Cell::new(f64::NAN), wt_: JC::new(<R<S9>>::u()), first_: Cell::new(false), hw_: JC::new(<Arr<f64>>::u()), g_: JC::new(<NMap<f64>>::u()), sc_: Cell::new(Sym(0)), hr_: Cell::new(f64::NAN), ka_: Cell::new(f64::NAN), kh_: Cell::new(f64::NAN), gt_: Cell::new(f64::NAN), lf_: Cell::new(f64::NAN), ft_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), dd_: Cell::new(f64::NAN), sd_: Cell::new(f64::NAN), pp_: Cell::new(f64::NAN), et_: Cell::new(f64::NAN), bow_: Cell::new(f64::NAN), sf_: Cell::new(f64::NAN), bi_: Cell::new(f64::NAN), pt_: JC::new(<Arr<Arr<f64>>>::u()), hs_: JC::new(<Arr<Arr<f64>>>::u()), em_: JC::new(<Arr<R<S10>>>::u()), rn_: JC::new(<Arr<R<S11>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), fk_: JC::new(<Arr<R<S12>>>::u()), hb_: JC::new(<Arr<R<S13>>>::u()) }); t1.lvv_.set(t2.clone()); t2 } } };
        if !self.g_G_7133.get().some() {
            self.f_build_1114();
        }
        k_7966.s_.set(s_7967.clone());;
        sc_7968 = self.f_state_1132(&k_7966, &s_7967, &o_7965);;
        self.f_heaven_1139(&k_7966, &s_7967);
        f_7969 = self.f_flash_1148(&k_7966, self.f_clamp_2_0((s_7967.wt_.r().d[0].get() + (s_7967.wt_.r().d[7].get() * 0.8)), 0, 1));;
        self.g_P_7149.d[10].set(f_7969.a_.get());;
        self.f_heat_1157();
        self.g_WFLOOR_300.set((0.5 - (0.17 * m::min(1.0, ((self.g_P_7149.d[14].get() + (0.75 * self.g_P_7149.d[15].get())) + (0.7 * self.g_P_7149.d[16].get()))))));;
        self.f_plume_1147(&k_7966, &s_7967, &f_7969);
        self.f_bolt_1150(&f_7969);
        self.f_ring_1172(&k_7966, &s_7967);
        if !(s_7967.bow_.get().is_nan()) {
            {  let t3 = s_7967.bow_.get(); let t4 = (t3 + k_7966.dt_.get()); s_7967.bow_.set(t4);  };
            if (s_7967.bow_.get() > 80.0) {
                s_7967.bow_.set(f64::NAN);;
            }
        }
        {  let t5 = self.f_clamp_2_0(({ let t6 = s_7967.bi_.get(); if tr(t6) { t6 } else { 0.0 } } + (if ((s_7967.bow_.get() > 5.0) && (s_7967.hr_.get() == 0.0)) { (k_7966.dt_.get() / 7.0) } else { ((-k_7966.dt_.get()) / 12.0) })), 0, 1); s_7967.bi_.set(t5); };
        self.f_land_1154(&k_7966, &s_7967);
        self.f_lava_1162(&k_7966, &s_7967);
        self.f_pits_1164(&k_7966, &s_7967);
        self.f_breakout_1175(&k_7966, &s_7967);
        self.f_bow__1136(100, 48, 42, 6, ((self.f_smooth01_150_4(s_7967.bi_.get(), 0, 1) * s_7967.hw_.r().get(0)) * 0.45), 34);
        self.f_fountain_1169(&k_7966, &s_7967);
        self.f_rocks_1171(&k_7966, &s_7967);
        self.f_tipping_1173(&k_7966, &s_7967);
        self.f_runoff_1185(&k_7966, &s_7967);
        if (f_7969.a_.get() > 0.01) {
            self.f_glint_1187(f_7969.a_.get());
        }
        self.f_flames_1165(&k_7966, &s_7967);
        self.f_wood_1156(&k_7966, &s_7967, &f_7969);
        self.f_petals_1184(&k_7966, &s_7967);
        self.f_swells_1181(&k_7966, &s_7967);
        self.f_steam__1177(&k_7966, &s_7967);
        self.f_bursts_1182(&k_7966, &s_7967);
        self.f_mist_1180(&k_7966);
        self.f_hiss_1179(&k_7966, &s_7967);
        self.f_embers_1176(&k_7966, &s_7967);
        self.f_falling_1188(&k_7966, &s_7967);
        self.f_even_1190();
        s_7967.first_.set(false);;
    }

    fn f___frame_1193(&self, op_7972: f64, t_7973: f64, dt_7974: f64, tod_7975: Sym, wx_7976: Sym, wind_7977: f64, page_7978: Sym, haze_7979: f64, lights_7980: bool, k_7981: f64, tt_7982: f64, p_7983: f64) {
        let mut o_7984: R<S0> = <R<S0>>::u();
        if (op_7972 == 9.0) {
            self.g___c_308.st_.set(R::new(S1 { ev_: JC::new(R::new(S2 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S3>>::u()), lvv_: JC::new(<R<S3>>::u()) }));;
            return;
        }
        o_7984 = R::new(S0 { tod_: Cell::new(tod_7975), wx_: Cell::new(wx_7976), wind_: Cell::new(wind_7977), haze_: Cell::new(haze_7979), lights_: Cell::new(lights_7980), future_: Cell::new(wx_7976), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7978) });
        self.g___c_308.t_.set(t_7973);;
        self.g___c_308.dt_.set(dt_7974);;
        self.g_WFLOOR_300.set(1.0);;
        self.f_noClip_19();
        self.f_anon_1191(&self.g___c_308, &o_7984);
        self.f_noClip_19();
    }
}
