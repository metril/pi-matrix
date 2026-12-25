// Converted from the JS world "geyserbasin" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("geyserbasin.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/64c4e736b6.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    gsb_: JC<R<S5>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), gsb_: Ld::ld(r) } } }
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
    wt_: JC<R<S11>>,
    first_: Cell<bool>,
    hw_: JC<Ta<f64>>,
    bow_: Cell<f64>,
    bi_: Cell<f64>,
    g_: JC<NMap<f64>>,
    sc_: Cell<Sym>,
    hr_: Cell<f64>,
    ka_: Cell<f64>,
    kh_: Cell<f64>,
    gt_: Cell<f64>,
    wp_: Cell<f64>,
    dd_: Cell<f64>,
    vr_: Cell<f64>,
    vd_: Cell<f64>,
    ey_: Cell<f64>,
    er_: Cell<f64>,
    pu_: Cell<f64>,
    br_: Cell<f64>,
    bt_: Cell<f64>,
    wq_: Cell<f64>,
    sunx_: Cell<f64>,
    ac_: JC<R<S12>>,
    lm_: Cell<f64>,
    sfr_: JC<R<S13>>,
    dfa_: Cell<f64>,
    rn_: JC<Arr<R<S14>>>,
    rg_: JC<Arr<Arr<f64>>>,
    fk_: JC<Arr<R<S15>>>,
    hb_: JC<Arr<R<S16>>>,
    lf_: JC<Arr<R<S17>>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), p_: Ld::ld(r), acc_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), smt_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sa_: Ld::ld(r), rot_: Ld::ld(r), cr_: Ld::ld(r), hot_: Ld::ld(r), tw_: Ld::ld(r), wt_: Ld::ld(r), first_: Ld::ld(r), hw_: Ld::ld(r), bow_: Ld::ld(r), bi_: Ld::ld(r), g_: Ld::ld(r), sc_: Ld::ld(r), hr_: Ld::ld(r), ka_: Ld::ld(r), kh_: Ld::ld(r), gt_: Ld::ld(r), wp_: Ld::ld(r), dd_: Ld::ld(r), vr_: Ld::ld(r), vd_: Ld::ld(r), ey_: Ld::ld(r), er_: Ld::ld(r), pu_: Ld::ld(r), br_: Ld::ld(r), bt_: Ld::ld(r), wq_: Ld::ld(r), sunx_: Ld::ld(r), ac_: Ld::ld(r), lm_: Ld::ld(r), sfr_: Ld::ld(r), dfa_: Ld::ld(r), rn_: Ld::ld(r), rg_: Ld::ld(r), fk_: Ld::ld(r), hb_: Ld::ld(r), lf_: Ld::ld(r) } } }
pub struct S6 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S37>>,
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
    x_: Cell<f64>,
    y_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { a_: Ld::ld(r), n_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r) } } }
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
    /// lightning partly rain sleet snow downpour hail windy
    d: [Cell<f64>; 8],
    x: Extra<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S11: [Sym; 8] = [Sym(172), Sym(139), Sym(132), Sym(171), Sym(131), Sym(138), Sym(170), Sym(135)];
#[inline] fn K_S11_(k: Sym) -> Option<usize> { match k.0 { 172 => Some(0), 139 => Some(1), 132 => Some(2), 171 => Some(3), 131 => Some(4), 138 => Some(5), 170 => Some(6), 135 => Some(7), _ => None } }
impl S11 {
    fn dg(&self, k: Sym) -> f64 { match K_S11_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S11_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S12 {
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 {  } } }
pub struct S13 {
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
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S14 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    on_: Cell<bool>,
    r_: Cell<f64>,
    d_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), on_: Ld::ld(r), r_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S15 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<bool>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S16 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<f64>,
    on_: Cell<bool>,
    k_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), k_: Ld::ld(r) } } }
pub struct S17 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S18 {
    /// day dusk night
    d: [JC<R<S10>>; 3],
    x: Extra<R<S10>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 3] = [Sym(219), Sym(137), Sym(136)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 219 => Some(0), 137 => Some(1), 136 => Some(2), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> R<S10> { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S10>) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S20 {
    m_: JC<Ta<u8>>,
    sh_: JC<Ta<u8>>,
    z_: JC<Ta<f32>>,
    sn_: JC<Ta<f32>>,
    ha_: JC<Ta<f32>>,
    sl_: JC<Ta<f32>>,
    fl_: JC<Ta<f32>>,
    pd_: JC<Ta<f32>>,
    e_: JC<Ta<f32>>,
    br_: JC<Ta<f32>>,
    ic_: JC<Ta<u8>>,
    ph_: JC<Ta<u8>>,
    L_: JC<Arr<Ta<f32>>>,
    nb_: JC<Ta<f32>>,
    st_: JC<Ta<f32>>,
    pool_: JC<Ta<u8>>,
    un_: JC<Arr<f64>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { m_: Ld::ld(r), sh_: Ld::ld(r), z_: Ld::ld(r), sn_: Ld::ld(r), ha_: Ld::ld(r), sl_: Ld::ld(r), fl_: Ld::ld(r), pd_: Ld::ld(r), e_: Ld::ld(r), br_: Ld::ld(r), ic_: Ld::ld(r), ph_: Ld::ld(r), L_: Ld::ld(r), nb_: Ld::ld(r), st_: Ld::ld(r), pool_: Ld::ld(r), un_: Ld::ld(r) } } }
pub struct S21 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S22>>; 12],
    x: Extra<R<S22>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 12] = [Sym(133), Sym(139), Sym(135), Sym(134), Sym(169), Sym(132), Sym(138), Sym(170), Sym(171), Sym(131), Sym(172), Sym(130)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 139 => Some(1), 135 => Some(2), 134 => Some(3), 169 => Some(4), 132 => Some(5), 138 => Some(6), 170 => Some(7), 171 => Some(8), 131 => Some(9), 172 => Some(10), 130 => Some(11), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> R<S22> { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S22>) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
    /// ge sm bl ms rn lu fl sp pd hz ld wt mx th dr su oc fk sn st sl hl ha lc fg sh
    d: [Cell<f64>; 26],
    x: Extra<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 26] = [Sym(173), Sym(174), Sym(175), Sym(180), Sym(186), Sym(140), Sym(193), Sym(176), Sym(194), Sym(183), Sym(195), Sym(196), Sym(197), Sym(185), Sym(178), Sym(177), Sym(179), Sym(189), Sym(190), Sym(188), Sym(192), Sym(187), Sym(191), Sym(181), Sym(182), Sym(184)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 173 => Some(0), 174 => Some(1), 175 => Some(2), 180 => Some(3), 186 => Some(4), 140 => Some(5), 193 => Some(6), 176 => Some(7), 194 => Some(8), 183 => Some(9), 195 => Some(10), 196 => Some(11), 197 => Some(12), 185 => Some(13), 178 => Some(14), 177 => Some(15), 179 => Some(16), 189 => Some(17), 190 => Some(18), 188 => Some(19), 192 => Some(20), 187 => Some(21), 191 => Some(22), 181 => Some(23), 182 => Some(24), 184 => Some(25), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> f64 { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 12] = [Sym(133), Sym(139), Sym(135), Sym(134), Sym(169), Sym(132), Sym(138), Sym(170), Sym(171), Sym(131), Sym(172), Sym(130)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 139 => Some(1), 135 => Some(2), 134 => Some(3), 169 => Some(4), 132 => Some(5), 138 => Some(6), 170 => Some(7), 171 => Some(8), 131 => Some(9), 172 => Some(10), 130 => Some(11), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> f64 { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    /// ge sm bl sp su lu dr oc ms lc fg hz sh th rn hl st fk sn ha sl fl pd ld wt mx ed cold dk
    d: [Cell<f64>; 29],
    x: Extra<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 29] = [Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(140), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(220), Sym(221), Sym(222)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 173 => Some(0), 174 => Some(1), 175 => Some(2), 176 => Some(3), 177 => Some(4), 140 => Some(5), 178 => Some(6), 179 => Some(7), 180 => Some(8), 181 => Some(9), 182 => Some(10), 183 => Some(11), 184 => Some(12), 185 => Some(13), 186 => Some(14), 187 => Some(15), 188 => Some(16), 189 => Some(17), 190 => Some(18), 191 => Some(19), 192 => Some(20), 193 => Some(21), 194 => Some(22), 195 => Some(23), 196 => Some(24), 197 => Some(25), 220 => Some(26), 221 => Some(27), 222 => Some(28), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> f64 { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// sn ha sl fl pd lu dr sp
    d: [Cell<f64>; 8],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 8] = [Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(140), Sym(178), Sym(176)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 190 => Some(0), 191 => Some(1), 192 => Some(2), 193 => Some(3), 194 => Some(4), 140 => Some(5), 178 => Some(6), 176 => Some(7), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Arr<[f64; 3]>>>; 12],
    x: Extra<Arr<Arr<[f64; 3]>>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 12] = [Sym(133), Sym(139), Sym(135), Sym(134), Sym(169), Sym(132), Sym(138), Sym(170), Sym(171), Sym(131), Sym(172), Sym(130)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 139 => Some(1), 135 => Some(2), 134 => Some(3), 169 => Some(4), 132 => Some(5), 138 => Some(6), 170 => Some(7), 171 => Some(8), 131 => Some(9), 172 => Some(10), 130 => Some(11), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> Arr<Arr<[f64; 3]>> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<[f64; 3]>>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
    a_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { a_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r) } } }
pub struct S31 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<i8>>,
    b_: JC<Ta<i8>>,
    e_: JC<Ta<f32>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r), b_: Ld::ld(r), e_: Ld::ld(r) } } }
pub struct S32 {
    d_: JC<Arr<[f64; 3]>>,
    l_: JC<Arr<[f64; 3]>>,
    y_: JC<Arr<[f64; 3]>>,
    m_: JC<Arr<[f64; 3]>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d_: Ld::ld(r), l_: Ld::ld(r), y_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S33 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    pal_: JC<R<S34>>,
    up_: JC<Arr<Sym>>,
    dn_: JC<Arr<Sym>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { x_: Ld::ld(r), y_: Ld::ld(r), pal_: Ld::ld(r), up_: Ld::ld(r), dn_: Ld::ld(r) } } }
pub struct S34 {
    ord: Ord_,
    /// b B d h l
    d: [JC<Arr<f64>>; 5],
    x: Extra<Arr<f64>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 5] = [Sym(100), Sym(68), Sym(102), Sym(106), Sym(110)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 68 => Some(1), 102 => Some(2), 106 => Some(3), 110 => Some(4), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S35 {
    y_: Cell<f64>,
    z_: Cell<f64>,
    p_: JC<Arr<[f64; 4]>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { y_: Ld::ld(r), z_: Ld::ld(r), p_: Ld::ld(r) } } }
pub struct S36 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    h_: Cell<f64>,
    n_: Cell<f64>,
    r_: JC<Arr<[f64; 2]>>,
    z_: Cell<f64>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { x_: Ld::ld(r), y_: Ld::ld(r), h_: Ld::ld(r), n_: Ld::ld(r), r_: Ld::ld(r), z_: Ld::ld(r) } } }
pub struct S37 {
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S7>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_BAY_44: Arr<f64>,
    g_TOD_84: R<S18>,
    g_SKY_KEYS_85: Arr<R<S19>>,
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
    g_MT_7128: Arr<R<S32>>,
    g_NUM_7130: R<S21>,
    g_KEYS_7131: Arr<Sym>,
    g_LT_7132: R<S26>,
    g_G_7134: JC<R<S20>>,
    g_MUD_7142: [f64; 4],
    g_RIDGE_7147: Arr<[f64; 2]>,
    g_RW_7149: [f64; 6],
    g_RLUT_7150: Ta<u8>,
    g_LIP_7151: [f64; 5],
    g_P_7156: R<S24>,
    g_SK_7157: JC<Arr<Arr<Arr<f64>>>>,
    g_CUR_7158: JC<Arr<Arr<f64>>>,
    g_HWT_7159: JC<Ta<f64>>,
    g_UP_7160: R<S25>,
    g_HRS_7161: [f64; 3],
    g_UPS_7162: Arr<Sym>,
    g_NV_7163: Arr<Ta<f64>>,
    g_START_7167: R<S23>,
    g_CU1_7183: R<S31>,
    g_CU2_7184: R<S31>,
    g_PA_7194: Arr<Ta<f32>>,
    g_PB_7195: Arr<Ta<f32>>,
    g_NN_7196: Ta<u8>,
    g_WL_7197: Ta<u8>,
    g_RG_7198: [f64; 3],
    g_NG_7199: [f64; 3],
    g_NA_7200: [f64; 3],
    g_CSH_7206: Ta<f32>,
    g_PINES_7215: Arr<R<S36>>,
    g_DEAD_7216: Arr<R<S35>>,
    g_WOOD_7217: Arr<Arr<f64>>,
    g_BIS_7221: Arr<R<S33>>,
    g_BUB_7223: Arr<[f64; 4]>,
    g_JET_7228: Arr<[f64; 4]>,
    g_FUM_7237: Arr<[f64; 5]>,
}
impl Core for W {
    const ID: &'static str = "geyserbasin";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_BAY_44: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_WX_7127: Ld::ld(r), g_MT_7128: Ld::ld(r), g_NUM_7130: Ld::ld(r), g_KEYS_7131: Ld::ld(r), g_LT_7132: Ld::ld(r), g_G_7134: Ld::ld(r), g_MUD_7142: Ld::ld(r), g_RIDGE_7147: Ld::ld(r), g_RW_7149: Ld::ld(r), g_RLUT_7150: Ld::ld(r), g_LIP_7151: Ld::ld(r), g_P_7156: Ld::ld(r), g_SK_7157: Ld::ld(r), g_CUR_7158: Ld::ld(r), g_HWT_7159: Ld::ld(r), g_UP_7160: Ld::ld(r), g_HRS_7161: Ld::ld(r), g_UPS_7162: Ld::ld(r), g_NV_7163: Ld::ld(r), g_START_7167: Ld::ld(r), g_CU1_7183: Ld::ld(r), g_CU2_7184: Ld::ld(r), g_PA_7194: Ld::ld(r), g_PB_7195: Ld::ld(r), g_NN_7196: Ld::ld(r), g_WL_7197: Ld::ld(r), g_RG_7198: Ld::ld(r), g_NG_7199: Ld::ld(r), g_NA_7200: Ld::ld(r), g_CSH_7206: Ld::ld(r), g_PINES_7215: Ld::ld(r), g_DEAD_7216: Ld::ld(r), g_WOOD_7217: Ld::ld(r), g_BIS_7221: Ld::ld(r), g_BUB_7223: Ld::ld(r), g_JET_7228: Ld::ld(r), g_FUM_7237: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1209(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_9196: i64 = 0;
        let mut k_3_9197: i64 = 0;
        let mut k_4_9198: i64 = 0;
        let mut i_2_9199: i64 = 0;
        let mut i_3_9200: i64 = 0;
        let mut i_4_9201: i64 = 0;
        let mut p_2_9206: i64 = 0;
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
        i_2_9199 = 0;;
        'l2: while (i_2_9199 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_9199 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_9199 = i_2_9199 + 1;
        }
        i_3_9200 = 0;;
        'l3: while (i_3_9200 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_9200 = i_3_9200 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_9201 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_9201 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_9201 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_9201; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_9201, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_9201, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_9196 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_9201; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_9196) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_9197 = (H_3761.geti(i_4_9201) - p_3765);;
                    k_4_9198 = (if (k_3_9197 < (-1)) { 0 } else { (if (k_3_9197 < 0) { 1 } else { (if (k_3_9197 == 0) { 2 } else { (if (k_3_9197 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_9206 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_9201; let t6 = self.f_sym_594((4096 + (((p_2_9206 * 5) + k_4_9198) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_8050: Arr<f64> = <Arr<f64>>::u();
        c_2_8050 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_8050.get(0));
        g_341 = self.f_lin_9(c_2_8050.get(1));
        b_342 = self.f_lin_9(c_2_8050.get(2));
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
        let mut l_2_8051: f64 = f64::NAN;
        let mut m_2_8052: f64 = f64::NAN;
        let mut s_2_8053: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_8051 = ((l_347 * l_347) * l_347);;
        m_2_8052 = ((m_348 * m_348) * m_348);;
        s_2_8053 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_8051) - (3.3077115913 * m_2_8052)) + (0.2309699292 * s_2_8053))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_8051) + (2.6097574011 * m_2_8052)) - (0.3413193965 * s_2_8053))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_8051) - (0.7034186147 * m_2_8052)) + (1.707614701 * s_2_8053))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S19>> = <Arr<R<S19>>>::u();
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
            s_815 = { let t0 = c_813.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_814.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_814.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_814.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0), wt_: JC::new(<R<S11>>::u()), first_: Cell::new(false), hw_: JC::new(<Ta<f64>>::u()), bow_: Cell::new(f64::NAN), bi_: Cell::new(f64::NAN), g_: JC::new(<NMap<f64>>::u()), sc_: Cell::new(Sym(0)), hr_: Cell::new(f64::NAN), ka_: Cell::new(f64::NAN), kh_: Cell::new(f64::NAN), gt_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), dd_: Cell::new(f64::NAN), vr_: Cell::new(f64::NAN), vd_: Cell::new(f64::NAN), ey_: Cell::new(f64::NAN), er_: Cell::new(f64::NAN), pu_: Cell::new(f64::NAN), br_: Cell::new(f64::NAN), bt_: Cell::new(f64::NAN), wq_: Cell::new(f64::NAN), sunx_: Cell::new(f64::NAN), ac_: JC::new(<R<S12>>::u()), lm_: Cell::new(f64::NAN), sfr_: JC::new(<R<S13>>::u()), dfa_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S14>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), fk_: JC::new(<Arr<R<S15>>>::u()), hb_: JC::new(<Arr<R<S16>>>::u()), lf_: JC::new(<Arr<R<S17>>>::u()) }); t0.wk_.set(t1.clone()); t1 };;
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S8 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_f_1115(&self) -> Ta<f32> {
        return Ta::<f32>::new(8192.0);
    }

    fn f_hsh_615_0(&self, n_4044: f64) -> f64 {
        let mut n_2_9380: f64 = f64::NAN;
        n_2_9380 = (m::sin(((n_4044 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9380 - (i64f(m::floor(n_2_9380)) as f64));
    }

    fn f_lat_1107(&self, x_7252: f64, y_7253: f64, a_7254: i64, b_7255: i64, sd_7256: i64) -> f64 {
        let mut xi_7257: f64 = f64::NAN;
        let mut yi_7258: f64 = f64::NAN;
        let mut u_7259: f64 = f64::NAN;
        let mut v_7260: f64 = f64::NAN;
        let mut x1_7261: f64 = f64::NAN;
        let mut y1_7262: f64 = f64::NAN;
        let mut p_7263: f64 = f64::NAN;
        let mut q_7264: f64 = f64::NAN;
        let mut r_7265: f64 = f64::NAN;
        let mut s_7266: f64 = f64::NAN;
        let mut u_2_10360: f64 = f64::NAN;
        let mut v_2_10361: f64 = f64::NAN;
        xi_7257 = (i64f(m::floor(x_7252)) as f64);
        yi_7258 = (i64f(m::floor(y_7253)) as f64);
        u_7259 = (x_7252 - xi_7257);
        v_7260 = (y_7253 - yi_7258);
        x1_7261 = ((xi_7257 + 1.0) % (a_7254 as f64));
        y1_7262 = ((yi_7258 + 1.0) % (b_7255 as f64));
        xi_7257 = (xi_7257 % (a_7254 as f64));;
        yi_7258 = (yi_7258 % (b_7255 as f64));;
        u_2_10360 = ((u_7259 * u_7259) * (3.0 - (2.0 * u_7259)));;
        v_2_10361 = ((v_7260 * v_7260) * (3.0 - (2.0 * v_7260)));;
        p_7263 = self.f_hsh_615_0(((xi_7257 + (yi_7258 * 57.0)) + (sd_7256 as f64)));
        q_7264 = self.f_hsh_615_0(((x1_7261 + (yi_7258 * 57.0)) + (sd_7256 as f64)));
        r_7265 = self.f_hsh_615_0(((xi_7257 + (y1_7262 * 57.0)) + (sd_7256 as f64)));
        s_7266 = self.f_hsh_615_0(((x1_7261 + (y1_7262 * 57.0)) + (sd_7256 as f64)));
        return (((p_7263 + ((q_7264 - p_7263) * u_2_10360)) + ((r_7265 - p_7263) * v_2_10361)) + (((((p_7263 - q_7264) - r_7265) + s_7266) * u_2_10360) * v_2_10361));
    }

    fn f_tile_1108(&self, a_7267: i64, b_7268: i64, sd_7269: i64) -> Ta<f32> {
        let mut N_7270: Ta<f32> = <Ta<f32>>::u();
        let mut x_7271: i64 = 0;
        let mut y_7272: i64 = 0;
        N_7270 = Ta::<f32>::new(((256 * 64) as f64));
        y_7272 = 0;;
        'l1: while (y_7272 < 64) {
            x_7271 = 0;;
            'l2: while (x_7271 < 256) {
                { let t0 = ((y_7272 * 256) + x_7271); let t1 = (((self.f_lat_1107((((x_7271 as f64) / 256.0) * (a_7267 as f64)), (((y_7272 as f64) / 64.0) * (b_7268 as f64)), a_7267, b_7268, sd_7269) * 0.55) + (self.f_lat_1107((((x_7271 as f64) / 128.0) * (a_7267 as f64)), (((y_7272 as f64) / 32.0) * (b_7268 as f64)), (a_7267 * 2), (b_7268 * 2), (sd_7269 + 9)) * 0.29)) + (self.f_lat_1107((((x_7271 as f64) / 64.0) * (a_7267 as f64)), (((y_7272 as f64) / 16.0) * (b_7268 as f64)), (a_7267 * 4), (b_7268 * 4), (sd_7269 + 23)) * 0.16)); N_7270.set(t0, t1); };
                x_7271 = x_7271 + 1;
            }
            y_7272 = y_7272 + 1;
        }
        return N_7270.clone();
    }

    fn f_hsh_615_1(&self, n_4044: i64) -> f64 {
        let mut n_2_9380: f64 = f64::NAN;
        n_2_9380 = (m::sin((((n_4044 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9380 - (i64f(m::floor(n_2_9380)) as f64));
    }

    fn f_wnoise_616_0(&self, x_4045: f64, y_4046: i64) -> f64 {
        let mut xi_4047: i64 = 0;
        let mut yi_4048: i64 = 0;
        let mut xf_4049: f64 = f64::NAN;
        let mut yf_4050: i64 = 0;
        let mut a_4051: f64 = f64::NAN;
        let mut b_4052: f64 = f64::NAN;
        let mut c_4053: f64 = f64::NAN;
        let mut d_4054: f64 = f64::NAN;
        let mut xf_2_9381: f64 = f64::NAN;
        let mut yf_2_9382: i64 = 0;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = y_4046;
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - yi_4048);
        xf_2_9381 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9382 = ((yf_4050 * yf_4050) * (3 - (2 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9381)) + ((c_4053 - a_4051) * (yf_2_9382 as f64))) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9381) * (yf_2_9382 as f64)));
    }

    fn f_pl_1110_0(&self, P__7283: &Arr<[f64; 2]>, x_7284: i64) -> f64 {
        let mut i_7285: i64 = 0;
        let mut a_7286: [f64; 2] = <[f64; 2]>::u();
        let mut b_7287: [f64; 2] = <[f64; 2]>::u();
        i_7285 = 1;
        'l1: while (i_7285 < P__7283.len()) {
            if ((x_7284 as f64) <= P__7283.at(i_7285)[0]) {
                a_7286 = P__7283.get((i_7285 - 1));
                b_7287 = P__7283.get(i_7285);
                return (a_7286[1] + (((b_7287[1] - a_7286[1]) * ((x_7284 as f64) - a_7286[0])) / (b_7287[0] - a_7286[0])));
            }
            i_7285 = i_7285 + 1;
        }
        return P__7283.at((P__7283.len() - 1))[1];
    }

    fn f_pl_1110_1(&self, P__7283: &Arr<[f64; 2]>, x_7284: f64) -> f64 {
        let mut i_7285: i64 = 0;
        let mut a_7286: [f64; 2] = <[f64; 2]>::u();
        let mut b_7287: [f64; 2] = <[f64; 2]>::u();
        i_7285 = 1;
        'l1: while (i_7285 < P__7283.len()) {
            if (x_7284 <= P__7283.at(i_7285)[0]) {
                a_7286 = P__7283.get((i_7285 - 1));
                b_7287 = P__7283.get(i_7285);
                return (a_7286[1] + (((b_7287[1] - a_7286[1]) * (x_7284 - a_7286[0])) / (b_7287[0] - a_7286[0])));
            }
            i_7285 = i_7285 + 1;
        }
        return P__7283.at((P__7283.len() - 1))[1];
    }

    fn f_wnoise_616_1(&self, x_4045: f64, y_4046: f64) -> f64 {
        let mut xi_4047: i64 = 0;
        let mut yi_4048: i64 = 0;
        let mut xf_4049: f64 = f64::NAN;
        let mut yf_4050: f64 = f64::NAN;
        let mut a_4051: f64 = f64::NAN;
        let mut b_4052: f64 = f64::NAN;
        let mut c_4053: f64 = f64::NAN;
        let mut d_4054: f64 = f64::NAN;
        let mut xf_2_9381: f64 = f64::NAN;
        let mut yf_2_9382: f64 = f64::NAN;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9381 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9382 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9381)) + ((c_4053 - a_4051) * yf_2_9382)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9381) * yf_2_9382));
    }

    fn f_poolE_1111(&self, x_7288: i64, y_7289: i64) -> f64 {
        let mut dx_7290: f64 = f64::NAN;
        let mut dy_7291: f64 = f64::NAN;
        let mut an_7292: f64 = f64::NAN;
        let mut n_7293: f64 = f64::NAN;
        let mut n2_7294: f64 = f64::NAN;
        let mut r_7295: f64 = f64::NAN;
        dx_7290 = (((x_7288 - 54) as f64) * (if (x_7288 < 54) { 0.99 } else { 1.02 }));
        dy_7291 = (((y_7289 as f64) - 41.5) * (if ((y_7289 as f64) < 41.5) { 4.25 } else { 4.0 }));
        an_7292 = m::atan2(dy_7291, dx_7290);
        n_7293 = self.f_wnoise_616_1(((m::cos(an_7292) * 1.7) + 5.0), ((m::sin(an_7292) * 1.7) + 5.0));
        n2_7294 = self.f_wnoise_616_1(((m::cos(an_7292) * 5.0) + 15.0), ((m::sin(an_7292) * 5.0) + 15.0));
        r_7295 = m::sqrt(((dx_7290 * dx_7290) + (dy_7291 * dy_7291)));
        return (r_7295 + ((((n_7293 - 0.5) * 8.0) + ((n2_7294 - 0.5) * 5.0)) * m::min(1.0, (r_7295 / 24.0))));
    }

    fn f_edgeY_1113(&self, x_7298: i64) -> f64 {
        let mut u_7299: f64 = f64::NAN;
        let mut e_7300: f64 = f64::NAN;
        u_7299 = (((x_7298 - 54) as f64) / 55.0);
        e_7300 = (if ((u_7299 * u_7299) < 1.0) { (41.5 + (12.2 * m::sqrt((1.0 - (u_7299 * u_7299))))) } else { 0.0 });
        return m::max(e_7300, (45.4 + (0.8 * m::sin(((x_7298 as f64) * 0.2)))));
    }

    fn f_bayer_32(&self, x_474: i64, y_475: i64) -> f64 {
        return ((self.g_BAY_44.get((i32i(i32i(i32i((i32i(y_475) & i32i(3))) << (2 & 31))) | i32i((i32i(x_474) & i32i(3))))) + 0.5) / 16.0);
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_wfbm_617(&self, x_4055: f64, y_4056: f64) -> f64 {
        return (((self.f_wnoise_616_1(x_4055, y_4056) * 0.55) + (self.f_wnoise_616_1(((x_4055 * 2.1) + 5.2), ((y_4056 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_616_1(((x_4055 * 4.3) + 9.1), ((y_4056 * 4.3) + 3.7)) * 0.15));
    }

    fn f_build_1114(&self) {
        let mut x_7302: i64 = 0;
        let mut y_7303: i64 = 0;
        let mut i_7304: i64 = 0;
        let mut n_7305: i64 = 0;
        let mut m_7306: i64 = 0;
        let mut v_7307: f64 = f64::NAN;
        let mut z_7308: f64 = f64::NAN;
        let mut a_7309: f64 = f64::NAN;
        let mut b_7310: f64 = f64::NAN;
        let mut d_7311: f64 = f64::NAN;
        let mut e_7312: i64 = 0;
        let mut L0_7313: f64 = f64::NAN;
        let mut L1_7314: f64 = f64::NAN;
        let mut L2_7315: f64 = f64::NAN;
        let mut sn_7316: f64 = f64::NAN;
        let mut fl_7317: f64 = f64::NAN;
        let mut j_7318: i64 = 0;
        let mut r_7319: f64 = f64::NAN;
        let mut tops_7320: Arr<f64> = <Arr<f64>>::u();
        let mut h_7321: f64 = f64::NAN;
        let mut beam_7322: f64 = f64::NAN;
        let mut mbeam_7323: f64 = f64::NAN;
        let mut ter_7324: i64 = 0;
        let mut rim_7325: bool = false;
        let mut face_7326: bool = false;
        let mut calm_7327: f64 = f64::NAN;
        let mut fh_7328: i64 = 0;
        let mut x_2_10363: i64 = 0;
        let mut x_3_10364: i64 = 0;
        let mut n_2_10365: i64 = 0;
        let mut n_3_10366: i64 = 0;
        let mut v_2_10371: f64 = f64::NAN;
        let mut e_2_10379: f64 = f64::NAN;
        let mut r_2_10386: f64 = f64::NAN;
        let mut r_3_10387: f64 = f64::NAN;
        let mut r_4_10388: f64 = f64::NAN;
        let mut r_5_10389: f64 = f64::NAN;
        let mut b_2_10391: f64 = f64::NAN;
        let mut d_3_10393: f64 = f64::NAN;
        let mut d_4_10394: f64 = f64::NAN;
        let mut a_3_10396: f64 = f64::NAN;
        let mut a_4_10397: f64 = f64::NAN;
        let mut a_5_10398: f64 = f64::NAN;
        let mut a_6_10399: f64 = f64::NAN;
        let mut a_7_10400: f64 = f64::NAN;
        self.g_G_7134.set({ let t0: Ta<u8> = Ta::<u8>::new(8192.0); let t1: Ta<u8> = Ta::<u8>::new(8192.0); let t2: Ta<f32> = self.f_f_1115(); let t3: Ta<f32> = self.f_f_1115(); let t4: Ta<f32> = self.f_f_1115(); let t5: Ta<f32> = self.f_f_1115(); let t6: Ta<f32> = self.f_f_1115(); let t7: Ta<f32> = self.f_f_1115(); let t8: Ta<f32> = self.f_f_1115(); let t9: Ta<f32> = self.f_f_1115().fill(9.0, f64::NAN, f64::NAN); let t10: Ta<u8> = Ta::<u8>::new(8192.0); let t11: Ta<u8> = Ta::<u8>::new(8192.0); let t12: Arr<Ta<f32>> = Arr::<Ta<f32>>::of(vec![self.f_f_1115(), self.f_f_1115(), self.f_f_1115()]); let t13: Ta<f32> = self.f_tile_1108(16, 8, 3); let t14: Ta<f32> = self.f_tile_1108(5, 12, 71); let t15: Ta<u8> = Ta::<u8>::new(8192.0); R::new(S20 { m_: JC::new(t0), sh_: JC::new(t1), z_: JC::new(t2), sn_: JC::new(t3), ha_: JC::new(t4), sl_: JC::new(t5), fl_: JC::new(t6), pd_: JC::new(t7), e_: JC::new(t8), br_: JC::new(t9), ic_: JC::new(t10), ph_: JC::new(t11), L_: JC::new(t12), nb_: JC::new(t13), st_: JC::new(t14), pool_: JC::new(t15), un_: JC::new(<Arr<f64>>::u()) }) });;
        tops_7320 = Arr::<f64>::of(vec![]);
        x_7302 = 0;;
        'l1: while (x_7302 < 128) {
            let _ = tops_7320.clone().push((23.4 - (self.f_wnoise_616_0(((x_7302 as f64) * 0.12), 4) * 1.6)));
            x_7302 = x_7302 + 1;
        }
        x_2_10363 = 0;; n_7305 = 0;;
        'l2: while (x_2_10363 < 130) {
            h_7321 = (((2.2 + (self.f_hsh_615_0(((n_7305 as f64) * 3.7)) * 3.6)) * (if ((x_2_10363 > 80) && (x_2_10363 < 100)) { 0.6 } else { 1.0 })) * (if ((x_2_10363 > 46) && (x_2_10363 < 76)) { 0.7 } else { 1.0 }));
            j_7318 = (-2);;
            'l3: while (j_7318 < 3) {
                if (((x_2_10363 + j_7318) >= 0) && ((x_2_10363 + j_7318) < 128)) {
                    { let t16 = (x_2_10363 + j_7318); let t17 = m::min(tops_7320.get((x_2_10363 + j_7318)), ((23.6 - h_7321) + ((j_7318.abs() as f64) * (1.5 + self.f_hsh_615_1((n_7305 + 4)))))); tops_7320.set(t16, t17); };
                }
                j_7318 = j_7318 + 1;
            }
            x_2_10363 = (x_2_10363 + (2 + i64f(m::floor((self.f_hsh_615_0(((n_7305 as f64) * 7.1)) * 2.6)))));;
            n_7305 = n_7305 + 1;
        }
        y_7303 = 0;;
        'l4: while (y_7303 < 64) {
            x_3_10364 = 0;;
            'l5: while (x_3_10364 < 128) {
                i_7304 = ((y_7303 * 128) + x_3_10364);;
                m_7306 = 0;;
                v_7307 = 0.5;;
                z_7308 = 1.0;;
                L0_7313 = 0.85;;
                L1_7314 = 0.1;;
                L2_7315 = 0.2;;
                sn_7316 = 9.0;;
                fl_7317 = 9.0;;
                self.g_G_7134.r().sl_.r().seti(i_7304, 9);;
                self.g_G_7134.r().pd_.r().seti(i_7304, 9);;
                e_7312 = 99;;
                beam_7322 = m::exp(((-(m::abs((((x_3_10364 - 62) as f64) - (((y_7303 - 26) as f64) * 0.1))))) / 36.0));
                mbeam_7323 = m::exp((((-((x_3_10364 - 66).abs())) as f64) / 44.0));
                ter_7324 = (-1);
                rim_7325 = false;
                face_7326 = false;
                r_7319 = self.f_pl_1110_0(&self.g_RIDGE_7147, x_3_10364);;
                if ((y_7303 as f64) >= r_7319) {
                    b_7310 = ((y_7303 as f64) - r_7319);;
                    d_7311 = ((x_3_10364 as f64) - (b_7310 * 0.62));;
                    a_7309 = (self.f_pl_1110_1(&self.g_RIDGE_7147, (d_7311 + 1.2)) - self.f_pl_1110_1(&self.g_RIDGE_7147, (d_7311 - 1.2)));;
                    m_7306 = 1;;
                    v_7307 = (if (a_7309 < (-0.15)) { 0.66 } else { (if (a_7309 > 0.9) { 0.22 } else { 0.44 }) });;
                    if (b_7310 < 1.0) {
                        v_7307 = 0.75;;
                    }
                    z_7308 = 0.92;;
                    L1_7314 = (if (x_3_10364 < 62) { (if (a_7309 > 0.1) { 0.6 } else { 0.12 }) } else { (if (a_7309 < (-0.1)) { 0.6 } else { 0.15 }) });;
                    L2_7315 = (if (b_7310 < 1.2) { 0.6 } else { 0.3 });;
                    sn_7316 = (0.2 + (b_7310 * 0.06));;
                    if (((r_7319 < 17.5) && (b_7310 < 9.0)) && (self.f_wnoise_616_1(((d_7311 * 0.62) + 3.0), (6.0 + (b_7310 * 0.09))) > (0.42 + (b_7310 * 0.045)))) {
                        v_7307 = (if (a_7309 > 0.3) { 0.75 } else { 1.0 });;
                    }
                }
                if ((y_7303 as f64) >= tops_7320.get(x_3_10364)) {
                    m_7306 = 2;;
                    v_7307 = ((0.42 + (if (((y_7303 as f64) - tops_7320.get(x_3_10364)) < 1.0) { 0.3 } else { 0.0 })) - (((y_7303 - 20) as f64) * 0.05));;
                    z_7308 = 0.78;;
                    L1_7314 = (if (((y_7303 as f64) - tops_7320.get(x_3_10364)) < 1.0) { ((0.65 * beam_7322) + 0.1) } else { 0.06 });;
                    L2_7315 = (if (((y_7303 as f64) - tops_7320.get(x_3_10364)) < 1.0) { 0.65 } else { 0.2 });;
                    sn_7316 = ((0.32 + (((y_7303 as f64) - tops_7320.get(x_3_10364)) * 0.42)) + (self.f_hsh_615_1((x_3_10364 * 3)) * 0.24));;
                }
                if (y_7303 >= 24) {
                    m_7306 = 3;;
                    z_7308 = (0.66 - (((y_7303 - 24) as f64) * 0.018));;
                    v_7307 = (0.62 + ((self.f_wnoise_616_1(((x_3_10364 as f64) * 0.05), ((y_7303 as f64) * 0.3)) - 0.5) * 0.6));;
                    if (((self.f_wnoise_616_1((((x_3_10364 as f64) * 0.07) + 9.0), (((y_7303 as f64) * 0.42) + 2.0)) > (0.6 - (if (y_7303 < 27) { 0.2 } else { 0.0 }))) && (y_7303 < 33)) && ((x_3_10364 - 90).abs() > 12)) {
                        m_7306 = 5;;
                        v_7307 = (0.45 + (if (y_7303 < 26) { 0.0 } else { 0.2 }));;
                    }
                    L1_7314 = (0.2 + (0.62 * beam_7322));;
                    L2_7315 = (0.4 + (0.42 * mbeam_7323));;
                    sn_7316 = (0.3 + (0.35 * self.f_wnoise_616_1(((x_3_10364 as f64) * 0.12), ((y_7303 as f64) * 0.35))));;
                    if (((y_7303 < 30) && (self.f_hsh_615_1((i64f(m::floor(((((x_3_10364 - 62) as f64) / (1.0 + (((y_7303 - 25) as f64) * 0.05))) * 0.36))) + 5)) > 0.5)) && ((x_3_10364 - 62).abs() > 5)) {
                        L1_7314 = (L1_7314 * 0.35);;
                    }
                    d_3_10393 = (((m::abs((((x_3_10364 - 90) as f64) - (((y_7303 - 27) as f64) * 0.25))) - 2.1) - (((y_7303 - 27) as f64) * 1.45)) - (1.4 * (self.f_wnoise_616_1(((x_3_10364 as f64) * 0.5), ((y_7303 as f64) * 0.9)) - 0.5)));;
                    if (((y_7303 >= 27) && (y_7303 < 34)) && (d_3_10393 < 0.0)) {
                        m_7306 = 4;;
                        a_3_10396 = (((x_3_10364 - 90) as f64) / (3.0 + (((y_7303 - 27) as f64) * 1.6)));;
                        v_7307 = ((0.68 - (a_3_10396 * 0.42)) + (if ((y_7303 == (27 + 3)) || (y_7303 == (27 + 5))) { (-0.12) } else { 0.05 }));;
                        L1_7314 = (if (a_3_10396 < 0.15) { 0.95 } else { 0.12 });;
                        L2_7315 = (if (a_3_10396 < 0.3) { 0.9 } else { 0.35 });;
                        sn_7316 = (if (y_7303 < 32) { 9.0 } else { 0.75 });;
                        fl_7317 = (0.2 + (m::abs((a_3_10396 + 0.25)) * 0.9));;
                        if ((y_7303 == 27) && ((x_3_10364 - 90).abs() < 2)) {
                            v_7307 = 0.2;;
                            fl_7317 = 9.0;;
                        }
                    }
                    e_2_10379 = self.f_poolE_1111(x_3_10364, y_7303);;
                    d_4_10394 = (e_2_10379 - 50.0);;
                    a_4_10397 = ((((y_7303 as f64) - self.f_edgeY_1113(x_3_10364)) + (2.6 * (self.f_wnoise_616_0(((x_3_10364 as f64) * 0.1), 7) - 0.5))) + (0.5 * m::sin((((x_3_10364 as f64) * 0.31) + (1.3 * m::sin(((x_3_10364 as f64) * 0.11)))))));;
                    calm_7327 = (if ((x_3_10364 < 54) && (y_7303 > 52)) { 0.45 } else { 1.0 });
                    if (((y_7303 > 44) && (a_4_10397 >= self.g_LIP_7151[0])) && (d_4_10394 > 0.0)) {
                        n_2_10365 = 0;;
                        'l6: while (a_4_10397 >= vg(&self.g_LIP_7151, (n_2_10365 + 1))) {
                            n_2_10365 = n_2_10365 + 1;
                        }
                        b_2_10391 = (a_4_10397 - vg(&self.g_LIP_7151, n_2_10365));;
                        ter_7324 = n_2_10365;;
                        z_7308 = 0.2;;
                        m_7306 = 4;;
                        fh_7328 = (if (n_2_10365 == 0) { 2 } else { 3 });
                        if (b_2_10391 < 1.0) {
                            rim_7325 = true;;
                            v_2_10371 = 0.92;;
                            L1_7314 = ((0.95 * beam_7322) + 0.1);;
                            L2_7315 = 0.9;;
                            sn_7316 = 0.62;;
                        } else {
                            if (b_2_10391 < ((1 + fh_7328) as f64)) {
                                face_7326 = true;;
                                v_2_10371 = (if (b_2_10391 < 2.0) { 0.6 } else { (if (b_2_10391 < 3.0) { 0.44 } else { 0.3 }) });;
                                L1_7314 = 0.12;;
                                L2_7315 = 0.3;;
                                sn_7316 = (0.95 + (0.4 * self.f_hsh_615_0(((x_3_10364 as f64) * 2.3))));;
                            } else {
                                m_7306 = 7;;
                                v_2_10371 = (if (b_2_10391 < ((2 + fh_7328) as f64)) { 0.42 } else { 0.7 });;
                                L1_7314 = (0.35 + (0.5 * beam_7322));;
                                L2_7315 = 0.65;;
                                sn_7316 = (1.02 + (0.4 * self.f_wnoise_616_0(((x_3_10364 as f64) * 0.3), y_7303)));;
                            }
                        }
                        v_7307 = (0.6 + ((v_2_10371 - 0.6) * (if (calm_7327 < 1.0) { 0.7 } else { 1.0 })));;
                        r_2_10386 = self.f_wnoise_616_1((((x_3_10364 as f64) * 0.15) + ((n_2_10365 as f64) * 7.3)), ((n_2_10365 as f64) * 3.1));;
                        fl_7317 = (if (m_7306 == 7) { 9.0 } else { (0.1 + (m::max(0.0, (r_2_10386 - 0.16)) * 1.15)) });;
                        if rim_7325 {
                            fl_7317 = (fl_7317 + 0.05);;
                        }
                        if (face_7326 && (n_2_10365 == 0)) {
                            m_7306 = 8;;
                            v_7307 = ((0.95 - (b_2_10391 * 0.16)) + ((self.f_wnoise_616_0(((x_3_10364 as f64) * 0.2), 5) - 0.5) * 0.4));;
                            L1_7314 = 0.45;;
                            L2_7315 = 0.55;;
                            fl_7317 = m::min(fl_7317, 0.72);;
                        }
                        if ((calm_7327 < 1.0) && rim_7325) {
                            L2_7315 = 0.6;;
                            L1_7314 = (L1_7314 * 0.75);;
                        }
                        if (n_2_10365 >= 0) {
                            r_3_10387 = (m::abs((((x_3_10364 - 80) as f64) - (((y_7303 - 53) as f64) * 0.35))) / (if (n_2_10365 == 0) { 5.5 } else { ((6.5 + (((n_2_10365 - 0) * 2) as f64)) + (if (b_2_10391 > 2.0) { 1.5 } else { 0.0 })) }));;
                            { let t18 = (self.g_G_7134.r().br_.get()); let t19 = i_7304; let t20 = ((r_3_10387 + (((n_2_10365 - 0) as f64) * 0.05)) + ((self.f_hsh_615_0(((x_3_10364 as f64) * 5.1)) - 0.5) * 0.12)); t18.set(t19, t20); };
                        }
                    } else {
                        if ((d_4_10394 >= 0.0) && (y_7303 > 33)) {
                            m_7306 = 4;;
                            v_7307 = (if (d_4_10394 < 2.4) { 0.9 } else { 0.66 });;
                            if (d_4_10394 < 2.4) {
                                L1_7314 = m::max(L1_7314, ((0.6 * beam_7322) + 0.2));;
                                L2_7315 = 0.8;;
                            }
                            if (y_7303 > 43) {
                                sn_7316 = 0.8;;
                            }
                        }
                    }
                    if (((d_4_10394 >= 0.0) && (d_4_10394 < 9.0)) && (ter_7324 < 0)) {
                        r_4_10388 = m::atan2((((y_7303 as f64) - 41.5) * 4.1), ((x_3_10364 - 54) as f64));;
                        if ((self.f_wnoise_616_0(((r_4_10388 * 9.0) + 20.0), 3) * 9.5) > (d_4_10394 + 2.2)) {
                            m_7306 = 8;;
                            v_7307 = (0.55 - (d_4_10394 * 0.03));;
                            L1_7314 = (0.3 + (0.55 * beam_7322));;
                            L2_7315 = 0.6;;
                        }
                    }
                    a_5_10398 = (((x_3_10364 as f64) - self.g_MUD_7142[0]) / self.g_MUD_7142[2]);;
                    b_7310 = (((y_7303 as f64) - self.g_MUD_7142[1]) / self.g_MUD_7142[3]);;
                    r_5_10389 = (m::sqrt(((a_5_10398 * a_5_10398) + (b_7310 * b_7310))) + ((self.f_wnoise_616_1(((x_3_10364 as f64) * 0.5), ((y_7303 as f64) * 0.8)) - 0.5) * 0.24));;
                    if ((r_5_10389 < 1.45) && (ter_7324 < 0)) {
                        fl_7317 = 9.0;;
                        if (r_5_10389 < 1.0) {
                            m_7306 = 6;;
                            v_7307 = (0.5 - (b_7310 * 0.12));;
                            L1_7314 = (0.3 + (0.3 * beam_7322));;
                            L2_7315 = 0.5;;
                            sn_7316 = 9.0;;
                            self.g_G_7134.r().pd_.r().seti(i_7304, 9);;
                        } else {
                            m_7306 = 13;;
                            v_7307 = (if (b_7310 < 0.0) { 0.1 } else { 0.85 });;
                            sn_7316 = 1.3;;
                            L2_7315 = 0.6;;
                        }
                    }
                    sn_7316 = (sn_7316 + ((1.1 * m::exp(((-(m::max(0.0, d_4_10394))) / 4.5))) * (if (ter_7324 < 0) { 1.0 } else { 0.12 })));;
                    sn_7316 = (sn_7316 + (if (ter_7324 < 0) { m::max(0.0, ((0.9 - (m::abs(((x_3_10364 as f64) - self.g_MUD_7142[0])) / 12.0)) - (m::abs(((y_7303 as f64) - self.g_MUD_7142[1])) / 5.0))) } else { 0.0 }));;
                    if (d_4_10394 < 0.0) {
                        n_3_10366 = 0;;
                        'l7: while ((n_3_10366 < 6) && (e_2_10379 > vg(&self.g_RW_7149, n_3_10366))) {
                            n_3_10366 = n_3_10366 + 1;
                        }
                        m_7306 = (14 + n_3_10366);;
                        v_7307 = 0.5;;
                        z_7308 = (0.42 - (((y_7303 - 27) as f64) * 0.01));;
                        sn_7316 = 9.0;;
                        fl_7317 = 9.0;;
                        self.g_G_7134.r().pool_.r().seti(i_7304, 1);;
                        L1_7314 = (0.35 + (0.5 * m::exp((((-((x_3_10364 - 62).abs())) as f64) / 16.0))));;
                        L2_7315 = (0.4 + (0.4 * m::exp((((-((x_3_10364 - 66).abs())) as f64) / 18.0))));;
                    }
                    self.g_G_7134.r().e_.r().set(i_7304, (e_2_10379 + 0.001));;
                    { let t21 = (self.g_G_7134.r().ph_.get()); let t22 = i_7304; let t23 = (if (d_4_10394 < 0.0) { (i32i(i64f(m::floor(((e_2_10379 * 1.7) + (self.f_wnoise_616_1(((x_3_10364 as f64) * 0.1), ((y_7303 as f64) * 0.35)) * 9.0))))) & i32i(31)) } else { (i32i(i64f(m::floor((((if (face_7326 || rim_7325) { ((y_7303 * 5) as f64) } else { (((y_7303 as f64) * 2.6) + ((x_3_10364 as f64) * 0.5)) }) + (self.f_wnoise_616_1(((x_3_10364 as f64) * 0.4), ((y_7303 as f64) * 0.12)) * 12.0)) + ((if ((m_7306 == 4) && (y_7303 < 36)) { (y_7303 * 2) } else { 0 }) as f64))))) & i32i(31)) }); t21.seti(t22, t23); };
                    if (((((ter_7324 < 0) && (d_4_10394 > 3.0)) && (y_7303 > 26)) && (y_7303 < 44)) && (m_7306 == 3)) {
                        a_6_10399 = self.f_wnoise_616_1((((x_3_10364 as f64) * 0.13) + 30.0), ((y_7303 as f64) * 0.6));;
                        if (a_6_10399 > 0.62) {
                            self.g_G_7134.r().pd_.r().set(i_7304, (0.3 + ((0.95 - a_6_10399) * 2.0)));;
                        }
                    }
                }
                v_7307 = (v_7307 + ((self.f_bayer_32(x_3_10364, y_7303) - 0.5) * (if ((m_7306 == 3) || (m_7306 == 5)) { 0.1 } else { 0.0 })));;
                self.g_G_7134.r().m_.r().seti(i_7304, m_7306);;
                { let t24 = (self.g_G_7134.r().sh_.get()); let t25 = i_7304; let t26 = self.f_clamp_2_1(i64f(m::floor((v_7307 * 5.0))), 0, 4); t24.seti(t25, t26); };
                self.g_G_7134.r().z_.r().set(i_7304, (if (m_7306 != 0) { z_7308 } else { 1.0 }));;
                self.g_G_7134.r().sn_.r().set(i_7304, sn_7316);;
                self.g_G_7134.r().fl_.r().set(i_7304, fl_7317);;
                { let t27 = (self.g_G_7134.r().L_.r().get(0)); let t28 = i_7304; let t29 = self.f_clamp_2_0(L0_7313, 0, 1); t27.set(t28, t29); };
                { let t30 = (self.g_G_7134.r().L_.r().get(1)); let t31 = i_7304; let t32 = self.f_clamp_2_0(L1_7314, 0, 1); t30.set(t31, t32); };
                { let t33 = (self.g_G_7134.r().L_.r().get(2)); let t34 = i_7304; let t35 = self.f_clamp_2_0(L2_7315, 0, 1); t33.set(t34, t35); };
                if (((self.g_G_7134.r().sl_.r().get(i_7304) == 9.0) && (sn_7316 < 1.2)) && (m_7306 != 7)) {
                    self.g_G_7134.r().sl_.r().set(i_7304, (0.12 + (sn_7316 * 0.62)));;
                }
                if face_7326 {
                    a_7_10400 = self.f_hsh_615_0((((x_3_10364 as f64) * 3.7) + ((ter_7324 * 11) as f64)));;
                    if ((ter_7324 != 0) && (a_7_10400 > (if (b_7310 < 2.0) { 0.12 } else { (if (b_7310 < 3.0) { 0.45 } else { 0.75 }) }))) {
                        self.g_G_7134.r().ic_.r().seti(i_7304, 1);;
                    }
                }
                { let t36 = (self.g_G_7134.r().ha_.get()); let t37 = i_7304; let t38 = (if (((m_7306 > 1) && (m_7306 < 14)) && (sn_7316 < 1.45)) { ((0.12 + (if (sn_7316 < 0.5) { 0.0 } else { ((sn_7316 - 0.5) * 0.42) })) + (if (m_7306 == 2) { ((sn_7316 * 0.6) + (0.6 * self.f_hsh_615_0(((((i32i(x_3_10364) >> (1 & 31)) as f64) * 7.1) + (((i32i(y_7303) >> (1 & 31)) as f64) * 13.3))))) } else { ((0.95 * self.f_wfbm_617(((x_3_10364 as f64) * 0.17), ((y_7303 as f64) * 0.5))) + (0.35 * self.f_hsh_615_0(((((i32i(x_3_10364) >> (1 & 31)) as f64) * 7.1) + (((i32i(y_7303) >> (1 & 31)) as f64) * 13.3))))) })) } else { 9.0 }); t36.set(t37, t38); };
                x_3_10364 = x_3_10364 + 1;
            }
            y_7303 = y_7303 + 1;
        }
    }

    fn f_setup_1124(&self, s_7352: &R<S5>, sc_7353: Sym, n_7354: i64) {
        let mut y__7355: i64 = 0;
        s_7352.first_.set(true);;
        s_7352.wt_.set(R::new(S11 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }));;
        self.g_WX_7127.clone().for_each(|b0_: Sym, b1_: i64| { let mut w_7356: Sym = b0_;         s_7352.wt_.r().ds(w_7356, 1e-12);;
 });
        s_7352.wt_.r().ds(sc_7353, 1.0);;
        s_7352.hw_.set(Ta::<f64>::new(3.0));;
        s_7352.hw_.r().seti(n_7354, 1);;
        s_7352.bow_.set(f64::NAN);;
        s_7352.bi_.set(1e-9);;
        s_7352.g_.set(<NMap<f64>>::of());;
        self.g_UPS_7162.clone().for_each(|b0_: Sym, b1_: i64| { let mut q_7357: Sym = b0_;         s_7352.g_.r().set((q_7357.0 as f64), ({ let t0 = self.g_NUM_7130.dg(sc_7353).dg(q_7357); if tr(t0) { t0 } else { 0.0 } } + 1e-9));;
 });
        s_7352.sc_.set(sc_7353);;
        s_7352.hr_.set((n_7354 as f64));;
        s_7352.ka_.set(99.001);;
        s_7352.kh_.set(99.001);;
        s_7352.gt_.set(0.3);;
        s_7352.wp_.set(1e-9);;
        s_7352.dd_.set(1e-9);;
        s_7352.vr_.set(1e-9);;
        s_7352.vd_.set(1e-9);;
        s_7352.ey_.set((self.g_START_7167.dg(sc_7353) + 1e-9));;
        s_7352.er_.set(1e-9);;
        s_7352.pu_.set((0.3 + 1e-9));;
        s_7352.sw_.set(1e-9);;
        s_7352.br_.set((-(1e-9)));;
        s_7352.bt_.set(((6.0 + (1.5 * self.g_START_7167.dg(sc_7353))) + 1e-9));;
        s_7352.wq_.set(1e-9);;
        s_7352.by_.set(0.001);;
        y__7355 = 44;
        'l1: while (y__7355 < 63) {
            if (self.g_G_7134.r().br_.r().get(((y__7355 * 128) + 80)) < 9.0) {
                s_7352.by_.set(((y__7355 as f64) + 0.001));;
                break 'l1;
            }
            y__7355 = y__7355 + 1;
        }
        s_7352.sunx_.set(19.001);;
        s_7352.ac_.set(R::new(S12 {  }));;
        s_7352.lm_.set((((if (((n_7354 != 0) || (sc_7353 == Sym(130))) || (sc_7353 == Sym(138))) { 1 } else { 0 }) as f64) + 1e-9));;
    }

    fn f_turned_1127(&self, s_7358: &R<S5>, sc_7359: Sym) {
        if ((((sc_7359 == Sym(133)) || (sc_7359 == Sym(139))) && ((s_7358.sc_.get() == Sym(132)) || (s_7358.sc_.get() == Sym(138)))) && (s_7358.ka_.get() > 6.0)) {
            s_7358.bow_.set(0.0);;
        } else {
            if ((sc_7359 != Sym(133)) && (sc_7359 != Sym(139))) {
                s_7358.bow_.set(f64::NAN);;
            }
        }
        s_7358.sc_.set(sc_7359);;
        s_7358.ka_.set(1e-9);;
    }

    fn f_ease__1120_0(&self, w_7335: &R<S11>, L_7336: &Arr<Sym>, n_7337: Sym, dt_7338: f64, T_7339: i64) {
        let mut z_7340: i64 = 0;
        let mut t_7341: f64 = f64::NAN;
        let mut i_7342: f64 = f64::NAN;
        if (w_7335.dg(n_7337) >= 1.0) {
            return;
        }
        t_7341 = m::min(1.0, (w_7335.dg(n_7337) + (dt_7338 / (T_7339 as f64))));
        i_7342 = ((1.0 - t_7341) / (1.0 - w_7335.dg(n_7337)));
        z_7340 = 0;;
        'l1: while (z_7340 < L_7336.len()) {
            { let t0 = L_7336.get(z_7340); let t1 = w_7335.dg(t0); let t2 = (t1 * i_7342); w_7335.ds(t0, t2);  };
            z_7340 = z_7340 + 1;
        }
        w_7335.ds(n_7337, t_7341);;
    }

    fn f_ease__1120_1(&self, w_7335: &Ta<f64>, L_7336: [f64; 3], n_7337: i64, dt_7338: f64, T_7339: i64) {
        let mut z_7340: i64 = 0;
        let mut t_7341: f64 = f64::NAN;
        let mut i_7342: f64 = f64::NAN;
        if (w_7335.get(n_7337) >= 1.0) {
            return;
        }
        t_7341 = m::min(1.0, (w_7335.get(n_7337) + (dt_7338 / (T_7339 as f64))));
        i_7342 = ((1.0 - t_7341) / (1.0 - w_7335.get(n_7337)));
        z_7340 = 0;;
        'l1: while (z_7340 < 3) {
            { let t0 = vg(&L_7336, z_7340); let t1 = w_7335.getf(t0); let t2 = (t1 * i_7342); w_7335.setf(t0, t2);  };
            z_7340 = z_7340 + 1;
        }
        w_7335.set(n_7337, t_7341);;
    }

    fn f_sums_1128(&self, s_7360: &R<S5>) {
        let mut i_7361: i64 = 0;
        let mut j_7362: i64 = 0;
        let mut v_7363: f64 = f64::NAN;
        i_7361 = 0;;
        'l1: while (i_7361 < self.g_KEYS_7131.len()) {
            v_7363 = 1e-12;;
            j_7362 = 0;;
            'l2: while (j_7362 < 12) {
                v_7363 = (v_7363 + (self.g_NV_7163.at(j_7362).get(i_7361) * s_7360.wt_.r().dg(self.g_WX_7127.get(j_7362))));;
                j_7362 = j_7362 + 1;
            }
            self.g_P_7156.ds(self.g_KEYS_7131.get(i_7361), v_7363);;
            i_7361 = i_7361 + 1;
        }
    }

    fn f_ground_1129(&self, s_7364: &R<S5>, sc_7365: Sym, dt_7366: f64) {
        let mut i_7367: i64 = 0;
        let mut q_7368: Sym = Sym(0);
        let mut v_7369: f64 = f64::NAN;
        let mut t_7370: f64 = f64::NAN;
        i_7367 = 0;;
        'l1: while (i_7367 < self.g_UPS_7162.len()) {
            q_7368 = self.g_UPS_7162.get(i_7367);;
            v_7369 = s_7364.g_.r().get((q_7368.0 as f64));;
            t_7370 = { let t0 = self.g_NUM_7130.dg(sc_7365).dg(q_7368); if tr(t0) { t0 } else { 0.0 } };;
            if ((s_7364.ka_.get() > ((if (q_7368 == Sym(140)) { 2 } else { 4 }) as f64)) || ((v_7369 > t_7370) && (s_7364.ka_.get() > 2.0))) {
                v_7369 = (if (v_7369 < t_7370) { m::min(t_7370, (v_7369 + (dt_7366 / self.g_UP_7160.dg(q_7368)))) } else { m::max(t_7370, (v_7369 - (dt_7366 / self.g_UP_7160.dg(q_7368)))) });;
            }
            { let t1 = s_7364.g_.get(); let t2 = q_7368; let t3 = { let t4 = q_7368; let t5 = v_7369; self.g_P_7156.ds(t4, t5); t5 }; t1.set((t2.0 as f64), t3); };
            i_7367 = i_7367 + 1;
        }
    }

    fn f_m1_619(&self, v_4060: f64, n_4061: i64) -> f64 {
        let mut v_2_9383: f64 = f64::NAN;
        v_2_9383 = (v_4060 % (n_4061 as f64));;
        return (if (v_2_9383 < 0.0) { (v_2_9383 + (n_4061 as f64)) } else { v_2_9383 });
    }

    fn f_bump_1122(&self, p_7346: f64, a_7347: f64, b_7348: f64) -> f64 {
        return (if ((p_7346 > a_7347) && (p_7346 < b_7348)) { m::sin((m::pow(((p_7346 - a_7347) / (b_7348 - a_7347)), 0.7) * 3.141592653589793)) } else { 0.0 });
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_round__1123(&self, p_7349: f64) -> f64 {
        let mut e_7350: f64 = f64::NAN;
        let mut sp_7351: f64 = f64::NAN;
        e_7350 = 0.0;
        sp_7351 = (((0.16 * self.f_bump_1122(p_7349, 3.0, 4.6)) + (0.27 * self.f_bump_1122(p_7349, 5.6, 7.6))) + (0.44 * self.f_bump_1122(p_7349, 8.8, 11.4)));
        if ((p_7349 >= 13.0) && (p_7349 < 14.8)) {
            e_7350 = (1.0 - m::pow((1.0 - ((p_7349 - 13.0) / 1.8)), 2.4));;
        } else {
            if ((p_7349 >= 14.8) && (p_7349 < 24.0)) {
                e_7350 = 1.0;;
            } else {
                if ((p_7349 >= 24.0) && (p_7349 < 28.5)) {
                    e_7350 = (1.0 - self.f_smooth01_150_0(p_7349, 24, 28.5));;
                }
            }
        }
        return m::max(e_7350, sp_7351);
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hues_1130(&self, s_7371: &R<S5>) {
        let mut i_7372: i64 = 0;
        let mut j_7373: i64 = 0;
        let mut q_7375: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_7376: Arr<f64> = <Arr<f64>>::u();
        let mut b_7377: [f64; 3] = <[f64; 3]>::u();
        let mut t_7378: f64 = f64::NAN;
        let mut z_7379: i64 = 0;
        let mut m_7380: Arr<f64> = <Arr<f64>>::u();
        let mut j_2_10408: i64 = 0;
        let mut t_3_10413: i64 = 0;
        self.g_CUR_7158.set(Arr::<Arr<f64>>::of(vec![]));;
        j_7373 = 0;;
        'l1: while (j_7373 < 8) {
            let _ = self.g_CUR_7158.r().push(Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]));
            j_7373 = j_7373 + 1;
        }
        self.g_SK_7157.set(Arr::<Arr<Arr<f64>>>::of(vec![<Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u()]));;
        i_7372 = 0;;
        'l2: while (i_7372 < 3) {
            'c2: {
                if (s_7371.hw_.r().get(i_7372) < 0.001) {
                    break 'c2;
                }
                q_7375 = { let t0 = self.g_SK_7157.get(); let t1 = i_7372; let t2 = Arr::<Arr<f64>>::of(vec![]); t0.set(t1, t2.clone()); t2 };;
                j_2_10408 = 0;;
                'l3: while (j_2_10408 < 8) {
                    a_7376 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);;
                    let _ = q_7375.push(a_7376.clone());
                    z_7379 = 0;;
                    'l4: while (z_7379 < 12) {
                        t_7378 = s_7371.wt_.r().dg(self.g_WX_7127.get(z_7379));;
                        if (t_7378 > 0.001) {
                            b_7377 = (self.g_LT_7132.dg(self.g_WX_7127.get(z_7379))).at(i_7372).get(j_2_10408);;
                            {  let t3 = a_7376.get(0); let t4 = (t3 + (b_7377[0] * t_7378)); a_7376.set(0, t4);  };
                            {  let t5 = a_7376.get(1); let t6 = (t5 + (b_7377[1] * t_7378)); a_7376.set(1, t6);  };
                            {  let t7 = a_7376.get(2); let t8 = (t7 + (b_7377[2] * t_7378)); a_7376.set(2, t8);  };
                        }
                        z_7379 = z_7379 + 1;
                    }
                    m_7380 = self.g_CUR_7158.r().get(j_2_10408);;
                    t_3_10413 = 0;;
                    'l5: while (t_3_10413 < 3) {
                        { let t9 = t_3_10413; let t10 = m_7380.get(t9); let t11 = (t10 + (a_7376.get(t_3_10413) * s_7371.hw_.r().get(i_7372))); m_7380.set(t9, t11);  };
                        t_3_10413 = t_3_10413 + 1;
                    }
                    j_2_10408 = j_2_10408 + 1;
                }
            }
            i_7372 = i_7372 + 1;
        }
    }

    fn f_state_1131(&self, k_7381: &R<S8>, s_7382: &R<S5>, o_7383: &R<S0>) -> Sym {
        let mut sc_7384: Sym = Sym(0);
        let mut n_7385: i64 = 0;
        let mut dt_7386: f64 = f64::NAN;
        let mut v_7387: i64 = 0;
        sc_7384 = (if (o_7383.page_.get().some() && (self.g_NUM_7130.dg(o_7383.page_.get())).some()) { o_7383.page_.get() } else { (if (o_7383.wx_.get() == Sym(134)) { Sym(134) } else { (if (o_7383.wx_.get() == Sym(132)) { Sym(132) } else { (if (o_7383.wx_.get() == Sym(131)) { Sym(131) } else { (if (o_7383.wx_.get() == Sym(130)) { Sym(130) } else { (if (o_7383.wind_.get() > 22.0) { Sym(135) } else { Sym(133) }) }) }) }) }) });
        n_7385 = (if (o_7383.tod_.get() == Sym(136)) { 2 } else { (if (o_7383.tod_.get() == Sym(137)) { 1 } else { 0 }) });
        dt_7386 = k_7381.dt_.get();
        if !s_7382.wt_.get().some() {
            self.f_setup_1124(&s_7382, sc_7384, n_7385);
        }
        if (s_7382.sc_.get() != sc_7384) {
            self.f_turned_1127(&s_7382, sc_7384);
        }
        if (s_7382.hr_.get() != (n_7385 as f64)) {
            s_7382.hr_.set((n_7385 as f64));;
            s_7382.kh_.set(1e-9);;
        }
        {  let t0 = s_7382.ka_.get(); let t1 = (t0 + dt_7386); s_7382.ka_.set(t1);  };
        {  let t2 = s_7382.kh_.get(); let t3 = (t2 + dt_7386); s_7382.kh_.set(t3);  };
        self.f_ease__1120_0(&s_7382.wt_.get(), &self.g_WX_7127, sc_7384, dt_7386, 10);
        self.f_ease__1120_1(&s_7382.hw_.get(), self.g_HRS_7161, n_7385, dt_7386, 12);
        self.g_HWT_7159.set(s_7382.hw_.get());;
        self.f_sums_1128(&s_7382);
        self.f_ground_1129(&s_7382, sc_7384, dt_7386);
        {  let t4 = self.f_m1_619((s_7382.ey_.get() + dt_7386), 32); s_7382.ey_.set(t4); };
        {  let t5 = (self.f_round__1123(s_7382.ey_.get()) * self.g_P_7156.d[0].get()); s_7382.er_.set(t5); };
        {  let t6 = s_7382.pu_.get(); let t7 = (t6 + ((m::min(1.0, (s_7382.er_.get() * 1.1)) - s_7382.pu_.get()) * (1.0 - m::exp(((-dt_7386) * (if (s_7382.er_.get() > s_7382.pu_.get()) { 1.6 } else { 0.3 })))))); s_7382.pu_.set(t7);  };
        {  let t8 = (self.f_smooth01_150_1(s_7382.ey_.get(), 15, 21) * (1.0 - self.f_smooth01_150_1(s_7382.ey_.get(), 25, 32))); s_7382.sw_.set(t8); };
        {  let t9 = s_7382.wq_.get(); let t10 = (t9 + (dt_7386 * ((2.2 + (7.0 * self.g_P_7156.d[2].get())) + (5.0 * self.g_P_7156.d[25].get())))); s_7382.wq_.set(t10);  };
        {  let t11 = self.f_m1_619((s_7382.bt_.get() + dt_7386), 44); s_7382.bt_.set(t11); };
        {  let t12 = (self.f_smooth01_150_2(s_7382.bt_.get(), 25.9, 27) * (1.05 - (1.1 * self.f_smooth01_150_0(s_7382.bt_.get(), 31, 42.5)))); s_7382.br_.set(t12); };
        {  let t13 = s_7382.gt_.get(); let t14 = (t13 + (dt_7386 / (6.5 - (2.0 * m::min(1.0, self.g_P_7156.d[2].get()))))); s_7382.gt_.set(t14);  };
        {  let t15 = s_7382.wp_.get(); let t16 = (t15 + (dt_7386 * ((7.0 + (7.0 * self.g_P_7156.d[21].get())) + (3.0 * self.g_P_7156.d[2].get())))); s_7382.wp_.set(t16);  };
        {  let t17 = s_7382.dd_.get(); let t18 = (t17 + (dt_7386 * (1.2 + (8.0 * self.g_P_7156.d[2].get())))); s_7382.dd_.set(t18);  };
        {  let t19 = s_7382.vr_.get(); let t20 = (t19 + (dt_7386 * (5.0 + (2.0 * self.g_P_7156.d[1].get())))); s_7382.vr_.set(t20);  };
        {  let t21 = s_7382.vd_.get(); let t22 = (t21 + (dt_7386 * (1.2 + (15.0 * self.g_P_7156.d[2].get())))); s_7382.vd_.set(t22);  };
        s_7382.sunx_.set((60.0 + (34.0 * m::sin(((k_7381.t_.get() * 0.17) + 0.4)))));;
        self.f_hues_1130(&s_7382);
        self.g_P_7156.d[28].set((1.0 - s_7382.hw_.r().get(0)));;
        self.g_P_7156.d[27].set(m::max(self.g_P_7156.d[18].get(), (self.g_P_7156.d[20].get() * 0.7)));;
        v_7387 = (if ((tr(s_7382.hr_.get()) || (sc_7384 == Sym(130))) || (sc_7384 == Sym(138))) { 1 } else { 0 });;
        if (!(v_7387 != 0) || ((s_7382.kh_.get() > 3.0) && (s_7382.ka_.get() > 1.5))) {
            {  let t23 = self.f_clamp_2_0((s_7382.lm_.get() + ((if (v_7387 != 0) { dt_7386 } else { (-dt_7386) }) / 1.6)), 0, 1); s_7382.lm_.set(t23); };
        }
        return sc_7384;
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

    fn f_make_595(&self, c_3777: &R<S27>) -> R<S13> {
        let mut f_3778: R<S13> = <R<S13>>::u();
        f_3778 = R::new(S13 { m_: JC::new(<R<S28>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(142)) { 1.0 } else { (if (c_3777.size_.get() == Sym(143)) { 0.66 } else { (if (c_3777.size_.get() == Sym(144)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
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
        let mut i_2_9209: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_9209 = (K_3783 - 1);;
        'l2: while (i_2_9209 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_9209) * ((i_2_9209 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_9209);;
            o_3795.set(i_2_9209, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_9209 = i_2_9209 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(145) } };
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
        let mut j_2_9193: i64 = 0;
        let mut f_2_9194: f64 = f64::NAN;
        let mut g_2_9195: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_9194 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_9195 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9193 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_9194)) + (l_g_NZ_3703.get((a_3745 + j_2_9193)) * f_2_9194)) * (1.0 - g_2_9195)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_9194)) + (l_g_NZ_3703.get((b_3746 + j_2_9193)) * f_2_9194)) * g_2_9195));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S13>) {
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
        let mut m_3824: R<S28> = <R<S28>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_9212: i64 = 0;
        let mut y_3_9213: i64 = 0;
        let mut y_4_9214: i64 = 0;
        let mut y_5_9215: i64 = 0;
        let mut y_6_9216: i64 = 0;
        let mut x_3_9218: i64 = 0;
        let mut x_4_9219: i64 = 0;
        let mut x_5_9220: i64 = 0;
        let mut d_3_9222: f64 = f64::NAN;
        let mut c_3_9224: i64 = 0;
        let mut c_4_9225: i64 = 0;
        let mut c_5_9226: i64 = 0;
        let mut b_3_9228: f64 = f64::NAN;
        let mut a_3_9230: f64 = f64::NAN;
        let mut a_4_9231: f64 = f64::NAN;
        let mut i_3_9233: i64 = 0;
        let mut i_4_9234: i64 = 0;
        let mut i_5_9235: i64 = 0;
        let mut p_3_9237: i64 = 0;
        let mut p_4_9238: f64 = f64::NAN;
        let mut j_3_9240: i64 = 0;
        let mut j_4_9241: i64 = 0;
        let mut q_3_9243: i64 = 0;
        let mut q_4_9244: f64 = f64::NAN;
        let mut g_3_9246: i64 = 0;
        let mut g_4_9247: f64 = f64::NAN;
        let mut g_5_9248: f64 = f64::NAN;
        let mut g_6_9249: f64 = f64::NAN;
        let mut g_7_9250: f64 = f64::NAN;
        let mut g_8_9251: f64 = f64::NAN;
        let mut e_3_9253: f64 = f64::NAN;
        let mut e_4_9254: R<S29> = <R<S29>>::u();
        let mut hi_3_9257: f64 = f64::NAN;
        let mut lo_3_9259: f64 = f64::NAN;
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
                g_3_9246 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_9246, (a_3813 / d_3816));;
                    H_3822.set(g_3_9246, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_9246, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_9253 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_9253 > 1.01) {
            i_3_9233 = 0;;
            'l5: while (i_3_9233 < A_3821.len()) {
                { let t0 = i_3_9233; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_9233) - 0.45) * e_3_9253)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_9233; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_9233) - 0.4) * e_3_9253)), 0, 1); U_3823.set(t2, t3); };
                i_3_9233 = i_3_9233 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S28 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S29>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_9218 = 0;;
        'l6: while (x_3_9218 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_9218; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_9218; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_9212 = 0;;
            'l7: while (y_2_9212 < h_3806) {
                if (A_3821.get(((((y_2_9212 + 1) * s_3807) + x_3_9218) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_9218) < 0) {
                        m_3824.ty_.r().seti(x_3_9218, y_2_9212);;
                    }
                    m_3824.by_.r().seti(x_3_9218, y_2_9212);;
                }
                y_2_9212 = y_2_9212 + 1;
            }
            x_3_9218 = x_3_9218 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S29>>::of(vec![]));;
        i_4_9234 = 0;;
        'l8: while (i_4_9234 < 2) {
            c_3_9224 = 0;; y_3_9213 = 1;;
            'l9: while (y_3_9213 <= h_3806) {
                if (A_3821.get(((y_3_9213 * s_3807) + (if (i_4_9234 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_9224 = c_3_9224 + 1;
                }
                y_3_9213 = y_3_9213 + 1;
            }
            q_3_9243 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_9234; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_9224 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_9224 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_9254 = R::new(S29 { p_: JC::new(Ta::<i32>::new(((q_3_9243 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_9243 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_9243 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_9243 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_9254.clone());
            d_3_9222 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_9234 * 40) as f64));;
            x_4_9219 = 0;;
            'l10: while (x_4_9219 < q_3_9243) {
                u_3802 = (((x_4_9219 as f64) + 0.5) / (q_3_9243 as f64));;
                j_3_9240 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_9219 as f64) * 1.35)))));;
                if (i_4_9234 != 0) {
                    j_3_9240 = ((w_3805 - 1) - j_3_9240);;
                }
                g_4_9247 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_9230 = self.f_cl_590_1((m::pow(g_4_9247, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_9219 as f64) * 0.17) / sx_3803) + d_3_9222), 3.0) * 2.0) + self.f_nz_591(((((x_4_9219 as f64) * 0.45) / sx_3803) + d_3_9222), 9.0))))), 0.05, 1);;
                a_4_9231 = (1.0 - ((1.0 - a_3_9230) * m::min(1.0, ((x_4_9219 as f64) / 3.0))));;
                b_3_9228 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_9219 as f64) * 0.09) / sx_3803) + d_3_9222), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_9214 = (h_3806 - 1);;
                'l11: while (y_4_9214 >= 0) {
                    if (A_3821.get(((((y_4_9214 + 1) * s_3807) + j_3_9240) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_9214 as f64);;
                        }
                        lo_3826 = (y_4_9214 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_9214 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_9214 = y_4_9214 - 1;
                }
                if ((x_4_9219 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_9219 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_9254.m_.r().set(x_4_9219, (0.85 * m::min(1.0, (((x_4_9219 + 1) as f64) / 4.0))));;
                y_5_9215 = 0;;
                'l12: while (y_5_9215 < h_3806) {
                    'c12: {
                        g_5_9248 = (b_3_9228 + ((((y_5_9215 as f64) + 0.5) - b_3_9228) / (if ((y_5_9215 as f64) < b_3_9228) { a_4_9231 } else { (0.2 + (0.8 * a_4_9231)) })));;
                        p_3_9237 = i64f(m::floor(g_5_9248));;
                        if (((p_3_9237 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_9237 > (-5))) {
                            p_3_9237 = 0;;
                        }
                        c_4_9225 = ((y_5_9215 * q_3_9243) + x_4_9219);;
                        if ((p_3_9237 < 0) || (p_3_9237 >= h_3806)) {
                            e_4_9254.k_.r().seti(c_4_9225, 0);;
                            break 'c12;
                        }
                        e_4_9254.p_.r().seti(c_4_9225, ((p_3_9237 * w_3805) + j_3_9240));;
                        g_6_9249 = ((0.5 + (self.f_nz_591((((((x_4_9219 as f64) * 0.1) / sx_3803) + ((y_5_9215 as f64) * 0.05)) + d_3_9222), ((((y_5_9215 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_9219 as f64) * 0.31) / sx_3803) + d_3_9222), ((((y_5_9215 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_9254.k_.get(); let t15 = c_4_9225; let t16 = self.f_cl_590_0((((g_6_9249 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_9237 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_9254.k_.get(); let t18 = c_4_9225; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_9219 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_9250 = self.f_cl_590_0((((p_3_9237 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_9254.v_.get(); let t22 = c_4_9225; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_9250)) + (0.4 * self.f_nz_591(((((x_4_9219 as f64) * 0.13) / sx_3803) + d_3_9222), ((((y_5_9215 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_9234 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_9215 = y_5_9215 + 1;
                }
                x_4_9219 = x_4_9219 + 1;
            }
            i_4_9234 = i_4_9234 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_9235 = 0;;
        'l13: while (i_5_9235 < 2) {
            if !tr(m_3824.L_.r().get(i_5_9235)) {
                y_6_9216 = 0;;
                'l14: while (y_6_9216 < h_3806) {
                    'c14: {
                        x_5_9220 = 0;;
                        'l15: while ((x_5_9220 < w_3805) && (A_3821.get((((y_6_9216 + 1) * s_3807) + (if (i_5_9235 != 0) { (w_3805 - x_5_9220) } else { (x_5_9220 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_9216 * w_3805) + (if (i_5_9235 != 0) { ((w_3805 - 1) - x_5_9220) } else { x_5_9220 })), 1);;
                            x_5_9220 = x_5_9220 + 1;
                        }
                        if (x_5_9220 >= w_3805) {
                            break 'c14;
                        }
                        j_4_9241 = 0;;
                        'l16: while ((j_4_9241 < 26) && ((x_5_9220 + j_4_9241) < w_3805)) {
                            c_5_9226 = (if (i_5_9235 != 0) { (((w_3805 - 1) - x_5_9220) - j_4_9241) } else { (x_5_9220 + j_4_9241) });;
                            g_8_9251 = ((0.45 + (self.f_nz_591(((((c_5_9226 as f64) * 0.09) / sx_3803) + ((i_5_9235 * 40) as f64)), ((((y_6_9216 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_9226 as f64) * 0.3) / sx_3803), ((((y_6_9216 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_9216 * w_3805) + c_5_9226); let t26 = m::max(m_3824.F_.r().get(((y_6_9216 * w_3805) + c_5_9226)), (1.0 - self.f_cl_590_0((((j_4_9241 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_9251, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_9216 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_9226 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_9216 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_9241 = j_4_9241 + 1;
                        }
                    }
                    y_6_9216 = y_6_9216 + 1;
                }
            }
            i_5_9235 = i_5_9235 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_9238 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_9244 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_9238) + (((v3_3801 - 0.5) * q_4_9244) * 0.4)));;
        lo_3_9259 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_9257 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_9259 = { let a_ = f_3796.rest_.get(); hi_3_9257 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_9259, hi_3_9257))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S13>, w_3831: f64, t_3832: f64) -> R<S13> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S28> = <R<S28>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_9260: f64 = f64::NAN;
        let mut p_2_9261: i64 = 0;
        let mut p_3_9262: f64 = f64::NAN;
        let mut p_4_9263: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_9264: i64 = 0;
        let mut a_3_9265: f64 = f64::NAN;
        let mut u_2_9266: f64 = f64::NAN;
        let mut u_3_9267: f64 = f64::NAN;
        let mut u_4_9268: f64 = f64::NAN;
        let mut i_3_9270: i64 = 0;
        let mut k_3_9272: f64 = f64::NAN;
        let mut k_4_9273: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_9260 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_9260 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_9260) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_9260);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_9260);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_9260 < 0.004)) {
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
        if ((w_2_9260 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_9260 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_9264 = 0;;
            'l1: while (a_2_9264 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_9264 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_9261 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_9261 > 0) && ((p_2_9261 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_9261) - m_3838.ty_.r().geti(p_2_9261)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_9264 = a_2_9264 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_9262 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_9262) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_9262) as f64)) + (((m_3838.by_.r().getif(p_3_9262) - m_3838.ty_.r().getif(p_3_9262)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_9265 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_9263 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_9263 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_9270 = 0;;
            'l2: while (i_3_9270 < p_4_9263.len()) {
                'c2: {
                    u_2_9266 = (f_3830.ub_.get() - p_4_9263.at(i_3_9270)[0]);;
                    if (u_2_9266 < 0.0) {
                        break 'c2;
                    }
                    u_3_9267 = ((if (u_2_9266 < 0.07) { (u_2_9266 / 0.07) } else { m::exp(((-(u_2_9266 - 0.07)) * 4.2)) }) * p_4_9263.at(i_3_9270)[1]);;
                    if (u_3_9267 >= a_3_9265) {
                        a_3_9265 = u_3_9267;;
                        {  let t16 = ((if (((i_3_9270 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_9270) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_9270 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_9270 = i_3_9270 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_9268 = ((f_3830.ub_.get() - p_4_9263.at(1)[0]) - 0.03);;
                k_3_9272 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_9268 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_9268 < k_3_9272) { 1.0 } else { m::exp(((-(u_4_9268 - k_3_9272)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_9273 = (self.f_cl_590_0(((w_2_9260 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_9265 < 0.02) { 1e-9 } else { (a_3_9265 * k_4_9273) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_9273)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__1134(&self, k_7404: &R<S8>, s_7405: &R<S5>) {
        let mut f_7406: R<S13> = <R<S13>>::u();
        f_7406 = { let t0 = s_7405.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S27 { id_: Cell::new(Sym(141)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(26.0), top_: Cell::new(0.0), base_: Cell::new(13.0), ground_: Cell::new(20.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([6.0, 80.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(142)) })); s_7405.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_7406, self.f_smooth01_150_0(s_7405.wt_.r().d[0].get(), 0, 0.45), k_7404.t_.get());
        {  let t2 = (if (s_7405.dfa_.get().is_nan()) { ((if tr(f_7406.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((s_7405.dfa_.get() + ((if tr(f_7406.on_.get()) { (-k_7404.dt_.get()) } else { k_7404.dt_.get() }) / 1.5)), 0, 1) }); s_7405.dfa_.set(t2); };
    }

    fn f_flash_1143(&self, k_7466: &R<S8>, s_7467: &R<S5>) -> R<S9> {
        let mut f_7468: R<S13> = <R<S13>>::u();
        f_7468 = s_7467.sfr_.get();
        return R::new(S9 { a_: Cell::new((if tr(f_7468.on_.get()) { f_7468.flash_.get() } else { 0.0 })), n_: Cell::new(((i32f(f_7468.nb_.get()) | i32i(0)) as f64)), x_: Cell::new({ let t0 = f_7468.fx_.get(); if tr(t0) { t0 } else { 64.0 } }), y_: Cell::new({ let t1 = f_7468.fy_.get(); if tr(t1) { t1 } else { 10.0 } }) });
    }

    fn f_skyRows_1135(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_7407: i64 = 0;
        let mut x_7408: i64 = 0;
        let mut i_7409: i64 = 0;
        let mut f_7410: f64 = f64::NAN;
        let mut A_7411: Arr<f64> = <Arr<f64>>::u();
        let mut B_7412: Arr<f64> = <Arr<f64>>::u();
        let mut r_7413: f64 = f64::NAN;
        let mut g_7414: f64 = f64::NAN;
        let mut b_7415: f64 = f64::NAN;
        i_7409 = 0;
        y_7407 = 0;;
        'l1: while (y_7407 < 27) {
            f_7410 = (m::min(2.0, (((i64f(m::floor((((y_7407.min(23) as f64) / 24.0) * 10.0))) as f64) / 9.0) * 2.0)) + 1e-9);;
            if (f_7410 < 1.0) {
                A_7411 = self.g_CUR_7158.r().get(0);;
                B_7412 = self.g_CUR_7158.r().get(1);;
            } else {
                A_7411 = self.g_CUR_7158.r().get(1);;
                B_7412 = self.g_CUR_7158.r().get(2);;
                f_7410 = (f_7410 - 1.0);;
            }
            r_7413 = (A_7411.get(0) + ((B_7412.get(0) - A_7411.get(0)) * f_7410));;
            g_7414 = (A_7411.get(1) + ((B_7412.get(1) - A_7411.get(1)) * f_7410));;
            b_7415 = (A_7411.get(2) + ((B_7412.get(2) - A_7411.get(2)) * f_7410));;
            x_7408 = 0;;
            'l2: while (x_7408 < 128) {
                l_g_fb_5.set(i_7409, r_7413);;
                l_g_fb_5.set((i_7409 + 1), g_7414);;
                l_g_fb_5.set((i_7409 + 2), b_7415);;
                x_7408 = x_7408 + 1; i_7409 = (i_7409 + 3);;
            }
            y_7407 = y_7407 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8055: i64 = 0;
        let mut y_2_8056: i64 = 0;
        let mut c_2_8057: Arr<f64> = <Arr<f64>>::u();
        x_2_8055 = x_367;;
        y_2_8056 = y_368;;
        if (((((x_2_8055 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8055 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8056 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8056 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8057 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8056 * 128) + x_2_8055) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8057.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8057.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8057.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8057.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8057.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8057.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_starry_1136(&self, sa_7416: f64) {
        let mut i_7417: i64 = 0;
        let mut x_7418: i64 = 0;
        let mut y_7419: i64 = 0;
        i_7417 = 0;;
        'l1: while (i_7417 < 44) {
            x_7418 = i64f(m::floor((self.f_hsh_615_0((((i_7417 as f64) * 3.3) + 2.0)) * 128.0)));;
            y_7419 = i64f(m::floor((self.f_hsh_615_0((((i_7417 as f64) * 8.1) + 4.0)) * 17.0)));;
            self.f_px_20_0(x_7418, y_7419, &(if ((i_7417 % 5) != 0) { Arr::of(vec![208.0, 224.0, 255.0]) } else { Arr::of(vec![255.0, 232.0, 208.0]) }), ((sa_7416 * (0.4 + (0.5 * self.f_hsh_615_0(((i_7417 as f64) * 1.9))))) * (if (x_7418 < 62) { 0.6 } else { 1.0 })));
            i_7417 = i_7417 + 1;
        }
    }

    fn f_bl3_618(&self, j_4057: i64, c_4058: &Arr<f64>, a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_4058.get(0) - (l_g_fb_5.geti(j_4057) as f64)) * a_4059)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_4057 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_4058.get(1) - (l_g_fb_5.geti((j_4057 + 1)) as f64)) * a_4059)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_4057 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_4058.get(2) - (l_g_fb_5.geti((j_4057 + 2)) as f64)) * a_4059)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_puff_659(&self, cx_4311: i64, cy_4312: f64, r_4313: i64, col_4314: &Arr<f64>, a_4315: f64) {
        let mut x_4316: i64 = 0;
        let mut y_4317: i64 = 0;
        let mut d_4318: f64 = f64::NAN;
        let mut x0_4319: i64 = 0;
        let mut x1_4320: i64 = 0;
        let mut y1_4321: f64 = f64::NAN;
        let mut q_4322: f64 = f64::NAN;
        let mut col_2_9479: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9479 = self.f_C_1(&col_4314);;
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
                    self.f_bl3_618((((y_4317 * 128) + x_4316) * 3), &col_2_9479, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
                }
                x_4316 = x_4316 + 1;
            }
            y_4317 = y_4317 + 1;
        }
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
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

    fn f_heaven_1137(&self, k_7420: &R<S8>, s_7421: &R<S5>) {
        let mut a_7422: f64 = f64::NAN;
        let mut w_7423: Ta<f64> = <Ta<f64>>::u();
        let mut open_7424: f64 = f64::NAN;
        let mut sa_7425: f64 = f64::NAN;
        let mut sy_7426: f64 = f64::NAN;
        let mut my_7427: f64 = f64::NAN;
        let mut su_7428: f64 = f64::NAN;
        let mut a_3_10432: f64 = f64::NAN;
        w_7423 = s_7421.hw_.get();
        self.f_skyRows_1135();
        open_7424 = self.f_clamp_2_0((((((1.0 - (self.g_P_7156.d[7].get() * 1.3)) - self.g_P_7156.d[8].get()) - self.g_P_7156.d[10].get()) - self.g_P_7156.d[9].get()) - (self.g_P_7156.d[13].get() * 0.4)), 0, 1);
        sa_7425 = (open_7424 * self.f_smooth01_150_2(w_7423.get(2), 0.5, 1));
        if (sa_7425 > 0.02) {
            self.f_starry_1136(sa_7425);
        }
        sy_7426 = (((-14.0 * w_7423.get(0)) + (17.0 * w_7423.get(1))) + (40.0 * w_7423.get(2)));
        my_7427 = (8.0 + (24.0 * (1.0 - self.f_smooth01_150_0(w_7423.get(2), 0, 0.9))));
        su_7428 = self.g_P_7156.d[4].get();
        if (w_7423.get(1) > 0.02) {
            self.f_puff_659(62, 20.0, 40, &self.g_SK_7157.r().at(1).get(4), ((0.6 * w_7423.get(1)) * (0.15 + (0.85 * su_7428))));
            if (su_7428 > 0.4) {
                a_7422 = ((m::min(1.0, (w_7423.get(1) * 12.0)) * self.f_smooth01_150_3(su_7428, 0.4, 0.8)) * s_7421.dfa_.get());;
                self.f_puff_659(62, sy_7426, 12, &Arr::of(vec![255.0, 250.0, 200.0]), (0.75 * a_7422));
                self.f_disc_27(62, i64f(m::round(sy_7426)), 4, &Arr::of(vec![255.0, 251.0, 216.0]), a_7422);
            }
        }
        if ((w_7423.get(2) > 0.02) && (su_7428 > 0.4)) {
            a_3_10432 = ((self.f_smooth01_150_3(su_7428, 0.4, 0.8) * self.f_smooth01_150_3(w_7423.get(2), 0.1, 0.5)) * s_7421.dfa_.get());;
            self.f_puff_659(66, my_7427, 14, &self.g_SK_7157.r().at(2).get(4), (0.45 * a_3_10432));
            self.f_disc_27(66, i64f(m::round(my_7427)), 3, &Arr::of(vec![244.0, 246.0, 234.0]), a_3_10432);
            self.f_px_20_0((66 + 1), (i64f(m::round(my_7427)) - 1), &Arr::of(vec![208.0, 214.0, 220.0]), a_3_10432);
            self.f_px_20_0((66 - 1), (i64f(m::round(my_7427)) + 1), &Arr::of(vec![216.0, 220.0, 228.0]), a_3_10432);
        }
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_8046: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_8047: Arr<f64> = <Arr<f64>>::u();
        a_2_8046 = self.f_C_1(&a_324);;
        b_2_8047 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_8046.get(0) + ((b_2_8047.get(0) - a_2_8046.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_8046.get(1) + ((b_2_8047.get(1) - a_2_8046.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_8046.get(2) + ((b_2_8047.get(2) - a_2_8046.get(2)) * t_326)))) as f64)]);
    }

    fn f_tones_1142(&self, n_7461: i64, a_7462: f64, b_7463: f64) -> Arr<Arr<f64>> {
        let mut o_7464: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7465: i64 = 0;
        o_7464 = Arr::<Arr<f64>>::of(vec![]);
        i_7465 = 0;
        'l1: while (i_7465 < n_7461) {
            let _ = o_7464.clone().push(self.f_mix_4(&self.g_CUR_7158.r().get(6), &self.g_CUR_7158.r().get(7), (a_7462 + (((b_7463 - a_7462) * (i_7465 as f64)) / ((n_7461 - 1) as f64)))));
            i_7465 = i_7465 + 1;
        }
        return o_7464.clone();
    }

    fn f_sm__1109_0(&self, N_7273: &Ta<f32>, x_7274: i64, y_7275: i64) -> f64 {
        let mut xi_7276: i64 = 0;
        let mut yi_7277: i64 = 0;
        let mut u_7278: i64 = 0;
        let mut v_7279: i64 = 0;
        let mut a_7280: i64 = 0;
        let mut b_7281: i64 = 0;
        let mut z_7282: i64 = 0;
        xi_7276 = x_7274;
        yi_7277 = y_7275;
        u_7278 = (x_7274 - xi_7276);
        v_7279 = (y_7275 - yi_7277);
        a_7280 = i32i(i32i((i32i(yi_7277) & i32i(63))) << (8 & 31));
        b_7281 = i32i(i32i((i32i((yi_7277 + 1)) & i32i(63))) << (8 & 31));
        z_7282 = (i32i((xi_7276 + 1)) & i32i(255));
        xi_7276 = (i32i(xi_7276) & i32i(255));;
        return ((((N_7273.get((a_7280 + xi_7276)) * ((1 - u_7278) as f64)) + (N_7273.get((a_7280 + z_7282)) * (u_7278 as f64))) * ((1 - v_7279) as f64)) + (((N_7273.get((b_7281 + xi_7276)) * ((1 - u_7278) as f64)) + (N_7273.get((b_7281 + z_7282)) * (u_7278 as f64))) * (v_7279 as f64)));
    }

    fn f_show_1141(&self, S_7446: &R<S31>, X_7447: f64, Y_7448: i64, cs_7449: &Arr<Arr<f64>>, w_7450: f64, F_7451: &R<S30>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7452: i64 = 0;
        let mut y_7453: i64 = 0;
        let mut q_7454: f64 = f64::NAN;
        let mut i_7455: i64 = 0;
        let mut a_7456: f64 = f64::NAN;
        let mut c_7457: Arr<f64> = <Arr<f64>>::u();
        let mut d_7458: f64 = f64::NAN;
        let mut dk_7459: f64 = f64::NAN;
        let mut th_7460: f64 = f64::NAN;
        let mut X_2_10445: i64 = 0;
        let mut Y_2_10446: i64 = 0;
        dk_7459 = self.g_HWT_7159.r().get(1);
        th_7460 = ((1.0 - w_7450) * 11.0);
        if (w_7450 < 0.01) {
            return;
        }
        X_2_10445 = i64f(m::round(X_7447));;
        Y_2_10446 = Y_7448;;
        y_7453 = 0;;
        'l1: while ((y_7453 as f64) < S_7446.h_.get()) {
            x_7452 = 0;;
            'l2: while ((x_7452 as f64) < S_7446.w_.get()) {
                'c2: {
                    q_7454 = (((y_7453 as f64) * S_7446.w_.get()) + (x_7452 as f64));;
                    if ((((S_7446.a_.r().getif(q_7454) < 0) || ((X_2_10445 + x_7452) < 0)) || ((X_2_10445 + x_7452) >= 128)) || ((Y_2_10446 + y_7453) < 0)) {
                        break 'c2;
                    }
                    a_7456 = self.f_clamp_2_0((S_7446.e_.r().getf(q_7454) - th_7460), 0, 1);;
                    if (a_7456 <= 0.0) {
                        break 'c2;
                    }
                    c_7457 = cs_7449.get(i64f(m::round((((S_7446.a_.r().getif(q_7454) as f64) * (1.0 - dk_7459)) + ((S_7446.b_.r().getif(q_7454) as f64) * dk_7459)))));;
                    i_7455 = (((((Y_2_10446 + y_7453) * 128) + X_2_10445) + x_7452) * 3);;
                    d_7458 = 0.0;;
                    if (F_7451.clone().some() && (F_7451.a_.get() > 0.01)) {
                        d_7458 = ((i64f(m::floor((((F_7451.a_.get() * m::exp(((-(((((x_7452 as f64) - F_7451.x_.get()) * ((x_7452 as f64) - F_7451.x_.get())) + ((((y_7453 as f64) - F_7451.y_.get()) * ((y_7453 as f64) - F_7451.y_.get())) * 1.8)))) / 170.0))) * ((0.25 + (0.16 * (S_7446.a_.r().getif(q_7454) as f64))) + (0.7 * self.f_sm__1109_0(&self.g_G_7134.r().nb_.get(), (x_7452 * 5), (y_7453 * 5))))) * 5.0))) as f64) / 5.0);;
                    }
                    { let t0 = i_7455; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c_7457.get(0) + ((255.0 - c_7457.get(0)) * d_7458)) - (l_g_fb_5.geti(i_7455) as f64)) * a_7456)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_7455 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c_7457.get(1) + ((246.0 - c_7457.get(1)) * d_7458)) - (l_g_fb_5.geti((i_7455 + 1)) as f64)) * a_7456)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_7455 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c_7457.get(2) + ((255.0 - c_7457.get(2)) * d_7458)) - (l_g_fb_5.geti((i_7455 + 2)) as f64)) * a_7456)); l_g_fb_5.set(t6, t8);  };
                }
                x_7452 = x_7452 + 1;
            }
            y_7453 = y_7453 + 1;
        }
    }

    fn f_sm__1109_1(&self, N_7273: &Ta<f32>, x_7274: f64, y_7275: f64) -> f64 {
        let mut xi_7276: i64 = 0;
        let mut yi_7277: i64 = 0;
        let mut u_7278: f64 = f64::NAN;
        let mut v_7279: f64 = f64::NAN;
        let mut a_7280: i64 = 0;
        let mut b_7281: i64 = 0;
        let mut z_7282: i64 = 0;
        xi_7276 = i64f(m::floor(x_7274));
        yi_7277 = i64f(m::floor(y_7275));
        u_7278 = (x_7274 - (xi_7276 as f64));
        v_7279 = (y_7275 - (yi_7277 as f64));
        a_7280 = i32i(i32i((i32i(yi_7277) & i32i(63))) << (8 & 31));
        b_7281 = i32i(i32i((i32i((yi_7277 + 1)) & i32i(63))) << (8 & 31));
        z_7282 = (i32i((xi_7276 + 1)) & i32i(255));
        xi_7276 = (i32i(xi_7276) & i32i(255));;
        return ((((N_7273.get((a_7280 + xi_7276)) * (1.0 - u_7278)) + (N_7273.get((a_7280 + z_7282)) * u_7278)) * (1.0 - v_7279)) + (((N_7273.get((b_7281 + xi_7276)) * (1.0 - u_7278)) + (N_7273.get((b_7281 + z_7282)) * u_7278)) * v_7279));
    }

    fn f_overcast__1144(&self, k_7469: &R<S8>, s_7470: &R<S5>, F_7471: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_7472: R<S11> = <R<S11>>::u();
        let mut x_7473: i64 = 0;
        let mut y_7474: i64 = 0;
        let mut i_7475: i64 = 0;
        let mut v_7476: f64 = f64::NAN;
        let mut a_7477: f64 = f64::NAN;
        let mut f_7478: f64 = f64::NAN;
        let mut cov_7479: f64 = f64::NAN;
        let mut d_7480: f64 = f64::NAN;
        let mut c0_7481: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7482: Arr<f64> = <Arr<f64>>::u();
        let mut q_7483: f64 = f64::NAN;
        let mut o1_7484: f64 = f64::NAN;
        let mut g_7485: f64 = f64::NAN;
        let mut f_2_10459: f64 = f64::NAN;
        w_7472 = s_7470.wt_.get();
        d_7480 = s_7470.dd_.get();
        c0_7481 = self.g_CUR_7158.r().get(6);
        c1_7482 = self.g_CUR_7158.r().get(7);
        if (self.g_P_7156.d[7].get() > 0.02) {
            q_7483 = (((((5.0 * w_7472.d[2].get()) + (19.0 * w_7472.d[3].get())) + (34.0 * w_7472.d[4].get())) + (47.0 * w_7472.d[5].get())) + (12.0 * w_7472.d[6].get()));;
            o1_7484 = ((-d_7480) * 0.5);;
            y_7474 = 0;; i_7475 = 0;;
            'l1: while (y_7474 < 24) {
                x_7473 = 0;;
                'l2: while (x_7473 < 128) {
                    if !((i32i(x_7473) & i32i(1)) != 0) {
                        v_7476 = self.f_sm__1109_1(&self.g_G_7134.r().st_.get(), ((x_7473 as f64) + o1_7484), ((((y_7474 as f64) * 0.8) + 8.0) + q_7483));;
                        g_7485 = (if ((v_7476 > (0.5 - (self.g_P_7156.d[7].get() * 0.1))) || (self.g_P_7156.d[7].get() > 0.5)) { self.f_sm__1109_1(&self.g_G_7134.r().st_.get(), (((x_7473 as f64) + o1_7484) + 30.0), ((((y_7474 as f64) * 0.8) + 10.0) + q_7483)) } else { 0.5 });;
                    }
                    a_7477 = (self.f_clamp_2_0((((v_7476 - 0.78) + (self.g_P_7156.d[7].get() * 0.55)) * 4.0), 0, 1) * (1.0 - ((y_7474 as f64) / 32.0)));;
                    if (a_7477 > 0.0) {
                        f_7478 = self.f_clamp_2_0((((g_7485 - 0.3) * 2.6) + ((y_7474 as f64) * 0.012)), 0, 1);;
                        f_2_10459 = ((i64f(m::floor((f_7478 * 5.0))) as f64) / 5.0);;
                        cov_7479 = (a_7477 * 0.88);;
                        { let t0 = i_7475; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c0_7481.get(0) + ((c1_7482.get(0) - c0_7481.get(0)) * f_2_10459)) - (l_g_fb_5.geti(i_7475) as f64)) * cov_7479)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (i_7475 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c0_7481.get(1) + ((c1_7482.get(1) - c0_7481.get(1)) * f_2_10459)) - (l_g_fb_5.geti((i_7475 + 1)) as f64)) * cov_7479)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (i_7475 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c0_7481.get(2) + ((c1_7482.get(2) - c0_7481.get(2)) * f_2_10459)) - (l_g_fb_5.geti((i_7475 + 2)) as f64)) * cov_7479)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_7473 = x_7473 + 1; i_7475 = (i_7475 + 3);;
                }
                y_7474 = y_7474 + 1;
            }
        }
    }

    fn f_sm__1109_2(&self, N_7273: &Ta<f32>, x_7274: f64, y_7275: i64) -> f64 {
        let mut xi_7276: i64 = 0;
        let mut yi_7277: i64 = 0;
        let mut u_7278: f64 = f64::NAN;
        let mut v_7279: i64 = 0;
        let mut a_7280: i64 = 0;
        let mut b_7281: i64 = 0;
        let mut z_7282: i64 = 0;
        xi_7276 = i64f(m::floor(x_7274));
        yi_7277 = y_7275;
        u_7278 = (x_7274 - (xi_7276 as f64));
        v_7279 = (y_7275 - yi_7277);
        a_7280 = i32i(i32i((i32i(yi_7277) & i32i(63))) << (8 & 31));
        b_7281 = i32i(i32i((i32i((yi_7277 + 1)) & i32i(63))) << (8 & 31));
        z_7282 = (i32i((xi_7276 + 1)) & i32i(255));
        xi_7276 = (i32i(xi_7276) & i32i(255));;
        return ((((N_7273.get((a_7280 + xi_7276)) * (1.0 - u_7278)) + (N_7273.get((a_7280 + z_7282)) * u_7278)) * ((1 - v_7279) as f64)) + (((N_7273.get((b_7281 + xi_7276)) * (1.0 - u_7278)) + (N_7273.get((b_7281 + z_7282)) * u_7278)) * (v_7279 as f64)));
    }

    fn f_streamers_1145(&self, k_7486: &R<S8>, s_7487: &R<S5>, F_7488: f64) {
        let mut w_7489: R<S11> = <R<S11>>::u();
        let mut x_7490: i64 = 0;
        let mut y_7491: i64 = 0;
        let mut i_7492: i64 = 0;
        let mut v_7493: f64 = f64::NAN;
        let mut d_7497: f64 = f64::NAN;
        let mut c0_7498: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7499: Arr<f64> = <Arr<f64>>::u();
        w_7489 = s_7487.wt_.get();
        d_7497 = s_7487.dd_.get();
        c0_7498 = self.g_CUR_7158.r().get(6);
        c1_7499 = self.g_CUR_7158.r().get(7);
        if (w_7489.d[7].get() > 0.01) {
            y_7491 = 0;; i_7492 = 0;;
            'l1: while (y_7491 < 13) {
                x_7490 = 0;;
                'l2: while (x_7490 < 128) {
                    v_7493 = ((((self.f_sm__1109_2(&self.g_G_7134.r().nb_.get(), ((((x_7490 as f64) * 0.9) - (d_7497 * 0.55)) - ((y_7491 as f64) * 2.2)), ((y_7491 * 3) + 40)) - 0.53) - ((1.0 - w_7489.d[7].get()) * 0.3)) - (((y_7491 - 5).abs() as f64) * 0.012)) - ((self.g_HWT_7159.r().get(2) * 0.3) * m::exp((((-((((x_7490 - 66) * (x_7490 - 66)) + (((y_7491 - 8) * (y_7491 - 8)) * 2)))) as f64) / 50.0))));;
                    if (v_7493 > 0.0) {
                        self.f_bl3_618(i_7492, &(if (v_7493 > 0.07) { c1_7499.clone() } else { self.f_mix_4(&c0_7498, &c1_7499, 0.6) }), m::min(0.85, (v_7493 * 14.0)));
                    }
                    x_7490 = x_7490 + 1; i_7492 = (i_7492 + 3);;
                }
                y_7491 = y_7491 + 1;
            }
        }
    }

    fn f_smooth01_150_4(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_stormMass_1146(&self, k_7503: &R<S8>, s_7504: &R<S5>, F_7505: f64) {
        let mut w_7506: R<S11> = <R<S11>>::u();
        let mut x_7507: i64 = 0;
        let mut y_7508: i64 = 0;
        let mut v_7510: f64 = f64::NAN;
        let mut a_7511: f64 = f64::NAN;
        let mut f_7512: f64 = f64::NAN;
        let mut d_7514: f64 = f64::NAN;
        let mut c0_7515: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7516: Arr<f64> = <Arr<f64>>::u();
        let mut q_7517: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        w_7506 = s_7504.wt_.get();
        d_7514 = s_7504.dd_.get();
        c0_7515 = self.g_CUR_7158.r().get(6);
        c1_7516 = self.g_CUR_7158.r().get(7);
        if (self.g_P_7156.d[8].get() > 0.02) {
            q_7517 = self.f_tones_1142(6, 0.0, 1.0);;
        }
        if (self.g_P_7156.d[8].get() > 0.02) {
            x_7507 = 0;;
            'l1: while (x_7507 < 128) {
                f_7512 = (((((13.5 + (2.6 * self.f_smooth01_150_4(x_7507, 22, 6))) + (13.0 * self.f_smooth01_150_4(x_7507, 62, 96))) + ((self.f_sm__1109_2(&self.g_G_7134.r().nb_.get(), (((x_7507 as f64) * 2.3) - (d_7514 * 0.6)), 20) - 0.5) * 9.0)) + ((self.f_sm__1109_2(&self.g_G_7134.r().nb_.get(), (((x_7507 * 6) as f64) - (d_7514 * 0.8)), 40) - 0.5) * 3.4)) - ((1.0 - self.g_P_7156.d[8].get()) * 30.0));;
                y_7508 = 0;;
                'l2: while ((y_7508 as f64) < m::min(26.0, f_7512)) {
                    v_7510 = self.f_clamp_2_0(((f_7512 - (y_7508 as f64)) / 1.8), 0, 1);;
                    a_7511 = self.f_clamp_2_0((((0.62 + ((self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), ((((x_7507 as f64) * 1.5) + ((y_7508 as f64) * 1.7)) - (d_7514 * 0.7)), ((((y_7508 as f64) * 3.1) + 5.0) - ((x_7507 as f64) * 0.6))) - 0.5) * 2.8)) - ((f_7512 - (y_7508 as f64)) * 0.012)) + (if ((f_7512 - (y_7508 as f64)) < 2.0) { 0.2 } else { 0.0 })), 0, 1);;
                    self.f_bl3_618((((y_7508 * 128) + x_7507) * 3), &q_7517.get(i64f(m::floor((a_7511 * 5.0)))), (v_7510 * 0.97));
                    y_7508 = y_7508 + 1;
                }
                x_7507 = x_7507 + 1;
            }
        }
    }

    fn f_lowCloud_1147(&self, k_7520: &R<S8>, s_7521: &R<S5>, F_7522: f64) {
        let mut w_7523: R<S11> = <R<S11>>::u();
        let mut x_7524: i64 = 0;
        let mut y_7525: i64 = 0;
        let mut v_7527: f64 = f64::NAN;
        let mut f_7529: f64 = f64::NAN;
        let mut d_7531: f64 = f64::NAN;
        let mut c0_7532: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7533: Arr<f64> = <Arr<f64>>::u();
        let mut q_7534: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut g_7536: f64 = f64::NAN;
        w_7523 = s_7521.wt_.get();
        d_7531 = s_7521.dd_.get();
        c0_7532 = self.g_CUR_7158.r().get(6);
        c1_7533 = self.g_CUR_7158.r().get(7);
        if (self.g_P_7156.d[9].get() > 0.02) {
            q_7534 = self.f_tones_1142(4, 0.15, 1.05);;
            y_7525 = 0;;
            'l1: while (y_7525 < 25) {
                x_7524 = 0;;
                'l2: while (x_7524 < 128) {
                    'c2: {
                        f_7529 = (((21.0 - (4.0 * self.f_smooth01_150_4(x_7524, 66, 84))) + (3.0 * self.f_smooth01_150_4(x_7524, 98, 120))) - ((1.0 - self.g_P_7156.d[9].get()) * 32.0));;
                        if (((f_7529 - (y_7525 as f64)) + 8.0) <= 0.0) {
                            break 'c2;
                        }
                        g_7536 = (self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), ((((x_7524 as f64) * 1.5) - ((y_7525 as f64) * 1.2)) - (d_7531 * 1.2)), ((((y_7525 as f64) * 2.4) + ((x_7524 as f64) * 0.5)) + 11.0)) - 0.5);;
                        v_7527 = ((f_7529 - (y_7525 as f64)) + (g_7536 * 13.0));;
                        if (v_7527 <= 0.0) {
                            break 'c2;
                        }
                        self.f_bl3_618((((y_7525 * 128) + x_7524) * 3), &q_7534.clone().get(self.f_clamp_2_1(i64f(m::floor((((0.42 + (g_7536 * 2.1)) + (if (v_7527 < 3.0) { 0.25 } else { 0.0 })) * 4.0))), 0, 3)), m::min(0.94, (v_7527 * 0.3)));
                    }
                    x_7524 = x_7524 + 1;
                }
                y_7525 = y_7525 + 1;
            }
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S13>, hw_3877: &Ta<f64>, sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_9290: f64 = f64::NAN;
        let mut u_4_9292: f64 = f64::NAN;
        let mut n_2_9294: i64 = 0;
        let mut n_3_9295: i64 = 0;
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
                n_2_9294 = 0;;
                'l3: while (n_2_9294 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_9294), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_9294) * hw_3877.get(0)) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_9294) * hw_3877.get(1))) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_9294) * hw_3877.get(2))));;
                    n_2_9294 = n_2_9294 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_9290 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_9290)) + (self.f_lum_601(&b_3886) * u_2_9290)));;
                    n_3_9295 = 0;;
                    'l4: while (n_3_9295 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_9295) * (1.0 - u_2_9290)) + (b_3886.get(n_3_9295) * u_2_9290)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_9295); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_9295))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_9295 = n_3_9295 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_9292 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_9292)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_9292)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877.get(2))) - c_3880.get(23)) * u_4_9292)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S13>, hw_3843: &Ta<f64>) {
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
        let mut q_2_9277: f64 = f64::NAN;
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
                    q_2_9277 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_9277) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_9277 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_9277 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_9277 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_9277) * a_3862) + (H_3849.getf((q_2_9277 + 1.0)) * b_3863)) + (H_3849.getf((q_2_9277 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_9277 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_9277) * a_3862) + (U_3850.getf((q_2_9277 + 1.0)) * b_3863)) + (U_3850.getf((q_2_9277 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_9277 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3889: &R<S13>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S13>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S13>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S13>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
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
        let mut lean_2_9313: f64 = f64::NAN;
        let mut run_2_9314: i64 = 0;
        let mut x_3_9316: i64 = 0;
        let mut k_3_9318: i64 = 0;
        let mut k_4_9319: f64 = f64::NAN;
        let mut k_5_9320: i64 = 0;
        let mut k_6_9321: i64 = 0;
        let mut k_7_9322: i64 = 0;
        let mut y0_3_9324: f64 = f64::NAN;
        let mut g_3_9326: f64 = f64::NAN;
        let mut n_3_9328: f64 = f64::NAN;
        let mut y_3_9331: f64 = f64::NAN;
        let mut y_4_9332: i64 = 0;
        let mut v_3_9334: f64 = f64::NAN;
        let mut v_4_9335: f64 = f64::NAN;
        let mut xx_2_9336: f64 = f64::NAN;
        let mut d_2_9337: i64 = 0;
        let mut i_3_9339: i64 = 0;
        let mut bn_3_9341: i64 = 0;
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
        x_3_9316 = best_3939;;
        k_3_9318 = (x_3_9316 - X_3915);;
        y0_3_9324 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_9318) as f64));;
        g_3_9326 = self.f_gnd_603(&f_3914, x_3_9316);;
        f_3914.bx_.set((x_3_9316 as f64));;
        f_3914.by_.set(y0_3_9324);;
        n_3_9328 = (g_3_9326 - y0_3_9324);;
        lean_2_9313 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_9334 = 0.0;;
        run_2_9314 = 0;;
        xx_3941 = (x_3_9316 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_9331 = (y0_3_9324 - 3.0);;
        'l3: while (y_3_9331 < g_3_9326) {
            if ({ let o_ = run_2_9314; run_2_9314 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_9316 as f64))) > (3.0 + (n_3_9328 * 0.2))) { (if (xx_3941 > (x_3_9316 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_9319 = self.f_R_607(sd_3920, &r_3931);;
                v_3_9334 = (((d_3928 as f64) * (if (k_4_9319 < 0.3) { 0.2 } else { (if (k_4_9319 < 0.65) { 0.5 } else { (if (k_4_9319 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_9313);;
                run_2_9314 = (if ((v_3_9334 * v_3_9334) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_9334), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_9320 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_9331, (if (y_3_9331 < y0_3_9324) { (0.35 + (0.2 * ((y_3_9331 - y0_3_9324) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_9320 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_9320 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_9320) {
                    self.f_put_606(bn_3932, y_3_9331, (if (y_3_9331 < y0_3_9324) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_9320 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_9331, v_3_9334]);
            y_3_9331 = y_3_9331 + 1.0;
        }
        bn_3_9341 = (if (n_3_9328 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_9339 = 0;;
        'l5: while (i_3_9339 < bn_3_9341) {
            'c5: {
                k_6_9321 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_9339 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_9341 as f64))) * n_3_9328))));;
                if (k_6_9321 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_9321)[0];;
                by_3934 = S_3937.at(k_6_9321)[1];;
                d_2_9337 = (if ((i_3_9339 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_9337 = (-d_2_9337);;
                }
                len_3935 = m::min(((g_3_9326 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_9328)))) as f64));;
                v_4_9335 = ((d_2_9337 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_9336 = (bx_3933 + (d_2_9337 as f64));;
                y_4_9332 = 1;;
                'l6: while ((y_4_9332 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_9336)), (by_3934 + (y_4_9332 as f64)), (0.72 - ((0.5 * (y_4_9332 as f64)) / len_3935)), &f_3914);
                    k_7_9322 = i64f(m::round(xx_2_9336));;
                    xx_2_9336 = (xx_2_9336 + (v_4_9335 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_9336)) - k_7_9322)).abs() > 1) && ((y_4_9332 as f64) < len_3935)) {
                        self.f_put_606((k_7_9322 + d_2_9337), (by_3934 + (y_4_9332 as f64)), (0.66 - ((0.5 * (y_4_9332 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_9332 = y_4_9332 + 1;
                }
            }
            i_3_9339 = i_3_9339 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S13>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_8029: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_8029 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_8029; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_8029) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_8029 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_8029 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_8029 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_8029 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S13>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: &Ta<f64>, mask_3954: &Arr<f64>) {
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
        let mut q_2_9349: f64 = f64::NAN;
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
                    q_2_9349 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_9349)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_9349)), (hb_3965 + ((246.0 - hb_3965) * q_2_9349)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S13>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: &Ta<f64>, sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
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
        let mut e_2_9351: f64 = f64::NAN;
        let mut R_2_9352: f64 = f64::NAN;
        let mut x_3_9355: f64 = f64::NAN;
        let mut x_4_9356: f64 = f64::NAN;
        let mut v_3_9358: f64 = f64::NAN;
        let mut v_4_9359: f64 = f64::NAN;
        let mut v_5_9360: f64 = f64::NAN;
        let mut v_6_9361: f64 = f64::NAN;
        let mut v_7_9362: f64 = f64::NAN;
        let mut v_8_9363: f64 = f64::NAN;
        let mut y_3_9365: f64 = f64::NAN;
        let mut y_4_9366: f64 = f64::NAN;
        let mut E_2_9368: R<S29> = <R<S29>>::u();
        let mut q_2_9369: f64 = f64::NAN;
        let mut p_3_9371: f64 = f64::NAN;
        let mut j_3_9374: f64 = f64::NAN;
        let mut i_3_9378: f64 = f64::NAN;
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
            R_2_9352 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_9358 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_9352);;
                if (v_3_9358 > 0.0) {
                    v_3_9358 = (v_3_9358 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_9358) * v_3_9358)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_9365 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_9365 < h_3985) && ((y_3_9365 + Y_3987) < f_3974.y1_.get())) && ((y_3_9365 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_9365 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_9355 = xa_4000;;
            'l4: while (x_3_9355 < xb_4001) {
                'c4: {
                    e_2_9351 = 0.0;;
                    if ((x_3_9355 < 0.0) || (x_3_9355 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_9355 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_9355 < 0.0) { (((y_3_9365 * L_4006) - 1.0) - x_3_9355) } else { (((y_3_9365 * M_4007) + x_3_9355) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_9351 = E_4005.m_.r().getf((if (x_3_9355 < 0.0) { (-1.0 - x_3_9355) } else { (x_3_9355 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_9365 * w_3984) + x_3_9355);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_9355 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_9355));;
                            } else {
                                if (x_3_9355 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_9355 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_9365 + Y_3987) * bw_3976) + x_3_9355) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_9359 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_9351 != 0.0) {
                        v_4_9359 = (v_4_9359 + ((E_4005.v_.r().getf(q_3997) - v_4_9359) * e_2_9351));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_9355 + 50.0)) * m_3982.gy_.r().getf(y_3_9365));;
                        v_4_9359 = (v_4_9359 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_9359))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_9360 = ((((i64f(m::floor(((v_4_9359 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_9360 > 7.99) && (F_4002 == 0.0)) {
                            v_5_9360 = 7.99;;
                        }
                        k_3996 = (v_5_9360 - ((i32f(v_5_9360) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_9360) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_9359) | i32i(0));;
                        v_4_9359 = (v_4_9359 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_9359 } else { (if (v_4_9359 > 0.68) { ((v_4_9359 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_9361 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_9361 = (v_6_9361 + ((hz_4010.get(0) - v_6_9361) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_9361 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_9362 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_9362 = (v_7_9362 + ((hz_4010.get(1) - v_7_9362) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_9362 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_9363 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_9363 = (v_8_9363 + ((hz_4010.get(2) - v_8_9363) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_9363 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_9355 = x_3_9355 + 1.0;
            }
            y_3_9365 = y_3_9365 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_9366 = f_3974.y0_.get();;
            'l5: while (y_4_9366 < Y_3987) {
                x_4_9356 = f_3974.x0_.get();;
                'l6: while (x_4_9356 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_9371 = (x_4_9356 - (X_3986 as f64));;
                        if ((p_3_9371 < (-L_4006)) || (p_3_9371 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_9371 < 0.0) || (p_3_9371 >= w_3984)) {
                            E_2_9368 = m_3982.en_.r().get((if (p_3_9371 < 0.0) { 0 } else { 1 }));;
                            q_2_9369 = (if (p_3_9371 < 0.0) { (-1.0 - p_3_9371) } else { (p_3_9371 - w_3984) });;
                            if ((E_2_9368.k_.r().getf(q_2_9369) * m_3982.a_.r().get(E_2_9368.p_.r().getif(q_2_9369))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_9371) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_9374 = (((y_4_9366 * bw_3976) + x_4_9356) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_9374 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_9378 = (((Y_3987 * bw_3976) + x_4_9356) * 3.0);;
                        buf_3975.setif(j_3_9374, buf_3975.getif(i_3_9378));;
                        buf_3975.setif((j_3_9374 + 1.0), buf_3975.getif((i_3_9378 + 1.0)));;
                        buf_3975.setif((j_3_9374 + 2.0), buf_3975.getif((i_3_9378 + 2.0)));;
                    }
                    x_4_9356 = x_4_9356 + 1.0;
                }
                y_4_9366 = y_4_9366 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, &hw_3978, &mask_3981);
        }
    }

    fn f_clouds_1148(&self, k_7537: &R<S8>, s_7538: &R<S5>, F_7539: &R<S9>) {
        let mut w_7540: R<S11> = <R<S11>>::u();
        let mut d_7541: f64 = f64::NAN;
        let mut q_7542: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        w_7540 = s_7538.wt_.get();
        d_7541 = s_7538.dd_.get();
        if (w_7540.d[1].get() > 0.01) {
            q_7542 = self.f_tones_1142(5, 0.1, 1.0);;
            self.f_show_1141(&self.g_CU1_7183, (self.f_m1_619((20.0 + (d_7541 * 0.8)), 200) - 40.0), 4, &q_7542, self.f_smooth01_150_1(w_7540.d[1].get(), 0, 1), &<R<S30>>::u());
            self.f_show_1141(&self.g_CU2_7184, (self.f_m1_619((116.0 + (d_7541 * 0.8)), 200) - 40.0), 10, &q_7542, self.f_smooth01_150_1(w_7540.d[1].get(), 0, 1), &<R<S30>>::u());
        }
        if (self.g_P_7156.d[7].get() > 0.02) {
            self.f_overcast__1144(&k_7537, &s_7538, f64::NAN);
        }
        if (w_7540.d[7].get() > 0.01) {
            self.f_streamers_1145(&k_7537, &s_7538, f64::NAN);
        }
        if (self.g_P_7156.d[8].get() > 0.02) {
            self.f_stormMass_1146(&k_7537, &s_7538, f64::NAN);
        }
        if (self.g_P_7156.d[9].get() > 0.02) {
            self.f_lowCloud_1147(&k_7537, &s_7538, f64::NAN);
        }
        if tr(s_7538.sfr_.r().on_.get()) {
            self.f_draw_610(&s_7538.sfr_.get(), &self.g_fb_5, 128.0, 64.0, &s_7538.hw_.get(), &Arr::<Arr<f64>>::of(vec![self.g_CUR_7158.r().get(0), self.g_CUR_7158.r().get(1), self.g_CUR_7158.r().get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
    }

    fn f_to_1154(&self, b_7566: [f64; 3], u_7567: f64, c_7559: &Arr<f64>) {
        let mut z_7568: i64 = 0;
        z_7568 = 0;
        'l1: while (z_7568 < 3) {
            { let t0 = z_7568; let t1 = c_7559.get(t0); let t2 = (t1 + ((vg(&b_7566, z_7568) - c_7559.get(z_7568)) * u_7567)); c_7559.set(t0, t2);  };
            z_7568 = z_7568 + 1;
        }
    }

    fn f_pals_1153(&self) {
        let mut m_7554: i64 = 0;
        let mut j_7555: i64 = 0;
        let mut h_7556: i64 = 0;
        let mut t_7557: f64 = f64::NAN;
        let mut n_7558: i64 = 0;
        let mut c_7559: Arr<f64> = <Arr<f64>>::u();
        let mut l_7560: f64 = f64::NAN;
        let mut q_7561: f64 = f64::NAN;
        let mut u_7562: f64 = f64::NAN;
        let mut a_7563: R<S32> = <R<S32>>::u();
        let mut ring_7565: bool = false;
        let mut t_3_10486: i64 = 0;
        let mut u_2_10489: f64 = f64::NAN;
        let mut u_3_10490: f64 = f64::NAN;
        m_7554 = 1;;
        'l1: while (m_7554 < 21) {
            j_7555 = 0;;
            'l2: while (j_7555 < 5) {
                a_7563 = self.g_MT_7128.get(m_7554);;
                c_7559 = Arr::of(a_7563.d_.r().get(j_7555).to_vec());;
                if a_7563.l_.get().some() {
                    self.f_to_1154(a_7563.l_.r().get(j_7555), self.g_P_7156.d[5].get(), &c_7559);
                }
                if a_7563.y_.get().some() {
                    self.f_to_1154(a_7563.y_.r().get(j_7555), self.g_P_7156.d[6].get(), &c_7559);
                }
                if a_7563.m_.get().some() {
                    self.f_to_1154(a_7563.m_.r().get(j_7555), self.g_P_7156.d[3].get(), &c_7559);
                    self.f_to_1154([232.0, 236.0, 224.0], ((1.6 * self.g_P_7156.d[3].get()) * (1.0 - self.g_P_7156.d[3].get())), &c_7559);
                }
                l_7560 = (((c_7559.get(0) * 0.3) + (c_7559.get(1) * 0.55)) + (c_7559.get(2) * 0.15));;
                n_7558 = (((m_7554 * 5) + j_7555) * 3);;
                ring_7565 = ((((m_7554 > 13) || (m_7554 == 9)) || (m_7554 == 7)) || (m_7554 == 8));
                if (m_7554 > 13) {
                    t_7557 = (((((0.3 * self.g_P_7156.d[7].get()) + (0.45 * self.g_P_7156.d[10].get())) + (0.3 * self.g_P_7156.d[8].get())) + (0.35 * self.g_P_7156.d[9].get())) + (0.14 * self.g_P_7156.d[27].get()));;
                    self.f_to_1154([(l_7560 * 0.92), (l_7560 * 0.98), (l_7560 * 1.08)], m::min(0.42, (t_7557 * 0.55)), &c_7559);
                }
                h_7556 = 0;;
                'l3: while (h_7556 < 3) {
                    if (self.g_SK_7157.r().get(h_7556)).some() {
                        q_7561 = (if (h_7556 != 0) { 0.7 } else { 0.97 });;
                        t_3_10486 = 0;;
                        'l4: while (t_3_10486 < 3) {
                            u_7562 = ((c_7559.get(t_3_10486) * q_7561) + (l_7560 * (1.0 - q_7561)));;
                            self.g_PA_7194.at(h_7556).set((n_7558 + t_3_10486), ((u_7562 * self.g_SK_7157.r().at(h_7556).at(3).get(t_3_10486)) / 255.0));;
                            self.g_PB_7195.at(h_7556).set((n_7558 + t_3_10486), ((u_7562 * self.g_SK_7157.r().at(h_7556).at(4).get(t_3_10486)) / 255.0));;
                            if ((m_7554 == 10) && (h_7556 != 0)) {
                                { let t0 = self.g_PA_7194.get(h_7556); let t1 = (n_7558 + t_3_10486); let t2 = t0.get(t1); let t3 = (t2 + (((self.g_PB_7195.at(h_7556).get((n_7558 + t_3_10486)) * 0.92) - self.g_PA_7194.at(h_7556).get((n_7558 + t_3_10486))) * 0.45)); t0.set(t1, t3);  };
                            }
                            if (ring_7565 && !(h_7556 != 0)) {
                                u_2_10489 = (((0.3 * self.g_P_7156.d[7].get()) + (0.5 * self.g_P_7156.d[9].get())) + (0.55 * self.g_P_7156.d[8].get()));;
                                { let t4 = self.g_PA_7194.get(0); let t5 = (n_7558 + t_3_10486); let t6 = t4.get(t5); let t7 = (t6 + (((c_7559.get(t_3_10486) * 0.72) - self.g_PA_7194.at(0).get((n_7558 + t_3_10486))) * u_2_10489)); t4.set(t5, t7);  };
                                { let t8 = self.g_PB_7195.get(0); let t9 = (n_7558 + t_3_10486); let t10 = t8.get(t9); let t11 = (t10 + (((c_7559.get(t_3_10486) * 0.9) - self.g_PB_7195.at(0).get((n_7558 + t_3_10486))) * u_2_10489)); t8.set(t9, t11);  };
                            }
                            if (ring_7565 && (h_7556 != 0)) {
                                u_3_10490 = (if (h_7556 == 2) { ((c_7559.get(t_3_10486) * vg(&self.g_NG_7199, t_3_10486)) + vg(&self.g_NA_7200, t_3_10486)) } else { (c_7559.get(t_3_10486) * vg(&self.g_RG_7198, h_7556)) });;
                                { let t12 = self.g_PA_7194.get(h_7556); let t13 = (n_7558 + t_3_10486); let t14 = t12.get(t13); let t15 = (t14 + (((u_3_10490 * 0.72) - self.g_PA_7194.at(h_7556).get((n_7558 + t_3_10486))) * 0.72)); t12.set(t13, t15);  };
                                { let t16 = self.g_PB_7195.get(h_7556); let t17 = (n_7558 + t_3_10486); let t18 = t16.get(t17); let t19 = (t18 + (((u_3_10490 * 1.1) - self.g_PB_7195.at(h_7556).get((n_7558 + t_3_10486))) * 0.6)); t16.set(t17, t19);  };
                            }
                            t_3_10486 = t_3_10486 + 1;
                        }
                    }
                    h_7556 = h_7556 + 1;
                }
                j_7555 = j_7555 + 1;
            }
            m_7554 = m_7554 + 1;
        }
    }

    fn f_wear_1157(&self, s_7595: &R<S5>, ph_7596: i64, bl_7597: f64) {
        let l_g_NN_7196 = self.g_NN_7196.sl();
        let l_g_WL_7197 = self.g_WL_7197.sl();
        let mut M_7598: Ta<u8> = <Ta<u8>>::u();
        let mut SH_7599: Ta<u8> = <Ta<u8>>::u();
        let mut FL_7600: Ta<f32> = <Ta<f32>>::u();
        let mut PD_7601: Ta<f32> = <Ta<f32>>::u();
        let mut SN_7602: Ta<f32> = <Ta<f32>>::u();
        let mut SL_7603: Ta<f32> = <Ta<f32>>::u();
        let mut HA_7604: Ta<f32> = <Ta<f32>>::u();
        let mut PH_7605: Ta<u8> = <Ta<u8>>::u();
        let mut BR_7606: Ta<f32> = <Ta<f32>>::u();
        let mut IC_7607: Ta<u8> = <Ta<u8>>::u();
        let mut fl_7608: f64 = f64::NAN;
        let mut pd_7609: f64 = f64::NAN;
        let mut sn_7610: f64 = f64::NAN;
        let mut sl_7611: f64 = f64::NAN;
        let mut ha_7612: f64 = f64::NAN;
        let mut icy_7613: bool = false;
        let mut ice_7614: bool = false;
        let mut br_7615: f64 = f64::NAN;
        let mut x_7616: i64 = 0;
        let mut y_7617: i64 = 0;
        let mut i_7618: i64 = 0;
        let mut m_7619: i64 = 0;
        let mut n_7620: i64 = 0;
        M_7598 = self.g_G_7134.r().m_.get();
        SH_7599 = self.g_G_7134.r().sh_.get();
        FL_7600 = self.g_G_7134.r().fl_.get();
        PD_7601 = self.g_G_7134.r().pd_.get();
        SN_7602 = self.g_G_7134.r().sn_.get();
        SL_7603 = self.g_G_7134.r().sl_.get();
        HA_7604 = self.g_G_7134.r().ha_.get();
        PH_7605 = self.g_G_7134.r().ph_.get();
        BR_7606 = self.g_G_7134.r().br_.get();
        IC_7607 = self.g_G_7134.r().ic_.get();
        fl_7608 = self.g_P_7156.d[21].get();
        pd_7609 = self.g_P_7156.d[22].get();
        sn_7610 = (self.g_P_7156.d[18].get() * 1.02);
        sl_7611 = (self.g_P_7156.d[20].get() * 0.72);
        ha_7612 = (self.g_P_7156.d[19].get() * 0.92);
        icy_7613 = (self.g_P_7156.d[20].get() > 0.3);
        ice_7614 = (m::max(self.g_P_7156.d[20].get(), self.g_P_7156.d[18].get()) > 0.55);
        br_7615 = s_7595.br_.get();
        i_7618 = (8 * 128);
        y_7617 = 8;;
        'l1: while (y_7617 < 64) {
            x_7616 = 0;;
            'l2: while (x_7616 < 128) {
                'c2: {
                    m_7619 = M_7598.geti(i_7618);;
                    if (m_7619 == 0) {
                        l_g_NN_7196.seti(i_7618, 0);;
                        break 'c2;
                    }
                    if (m_7619 > 13) {
                        break 'c2;
                    }
                    if (BR_7606.get(i_7618) < br_7615) {
                        n_7620 = (45 + 4.min((l_g_WL_7197.geti((i32i((PH_7605.geti(i_7618) - (ph_7596 * 2))) & i32i(31))) + 1)));;
                    } else {
                        if (FL_7600.get(i_7618) < fl_7608) {
                            n_7620 = (45 + (if (FL_7600.get(i_7618) > (fl_7608 - 0.03)) { 1 } else { (1 + (i32i((l_g_WL_7197.geti((i32i((PH_7605.geti(i_7618) - ph_7596)) & i32i(31))) * 3)) >> (2 & 31))) }));;
                        } else {
                            if (ice_7614 && (IC_7607.geti(i_7618) != 0)) {
                                n_7620 = (63 + (i32i(y_7617) & i32i(1)));;
                            } else {
                                if (PD_7601.get(i_7618) < pd_7609) {
                                    n_7620 = (60 + (if (icy_7613 && (PD_7601.get(i_7618) > (pd_7609 - 0.14))) { 4 } else { (if ((i32i((x_7616 + (i32i(ph_7596) >> (3 & 31)))) & i32i(8)) != 0) { 1 } else { 2 }) }));;
                                } else {
                                    if (SN_7602.get(i_7618) < sn_7610) {
                                        n_7620 = (50 + (if (SH_7599.geti(i_7618) > 2) { 4 } else { (2 + (i32i((SH_7599.geti(i_7618) + 1)) >> (1 & 31))) }));;
                                    } else {
                                        if (SL_7603.get(i_7618) < sl_7611) {
                                            n_7620 = (55 + (if (SH_7599.geti(i_7618) > 3) { 4 } else { (1 + SH_7599.geti(i_7618)) }));;
                                        } else {
                                            if (HA_7604.get(i_7618) < ha_7612) {
                                                n_7620 = (53 + (if (SH_7599.geti(i_7618) > 2) { 1 } else { 0 }));;
                                            } else {
                                                if (m_7619 == 7) {
                                                    n_7620 = (35 + 4.min((SH_7599.geti(i_7618) + (if (l_g_WL_7197.geti((i32i((PH_7605.geti(i_7618) - (i32i(ph_7596) >> (1 & 31)))) & i32i(31))) > 2) { 1 } else { 0 }))));;
                                                } else {
                                                    n_7620 = ((m_7619 * 5) + SH_7599.geti(i_7618));;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l_g_NN_7196.seti(i_7618, n_7620);;
                }
                x_7616 = x_7616 + 1; i_7618 = i_7618 + 1;
            }
            y_7617 = y_7617 + 1;
        }
    }

    fn f_spring__1156(&self, s_7572: &R<S5>, t_7573: f64, bl_7574: f64) {
        let l_g_RLUT_7150 = self.g_RLUT_7150.sl();
        let l_g_WL_7197 = self.g_WL_7197.sl();
        let l_g_NN_7196 = self.g_NN_7196.sl();
        let mut M_7575: Ta<u8> = <Ta<u8>>::u();
        let mut E_7576: Ta<f32> = <Ta<f32>>::u();
        let mut PL_7577: Ta<u8> = <Ta<u8>>::u();
        let mut PH_7578: Ta<u8> = <Ta<u8>>::u();
        let mut N_7579: Ta<f32> = <Ta<f32>>::u();
        let mut ST_7580: Ta<f32> = <Ta<f32>>::u();
        let mut x_7581: i64 = 0;
        let mut y_7582: i64 = 0;
        let mut i_7583: i64 = 0;
        let mut m_7584: i64 = 0;
        let mut w_7585: f64 = f64::NAN;
        let mut rp_7586: i64 = 0;
        let mut ph_7587: i64 = 0;
        let mut blow_7588: bool = false;
        let mut bt_7589: f64 = f64::NAN;
        let mut a_7590: i64 = 0;
        let mut b_7591: i64 = 0;
        let mut am_7592: f64 = f64::NAN;
        let mut off_7593: f64 = f64::NAN;
        let mut q_7594: i64 = 0;
        M_7575 = self.g_G_7134.r().m_.get();
        E_7576 = self.g_G_7134.r().e_.get();
        PL_7577 = self.g_G_7134.r().pool_.get();
        PH_7578 = self.g_G_7134.r().ph_.get();
        N_7579 = self.g_G_7134.r().nb_.get();
        ST_7580 = self.g_G_7134.r().st_.get();
        i_7583 = (28 * 128);
        rp_7586 = i64f(m::floor((s_7572.vr_.get() * 0.9)));
        ph_7587 = i64f(m::floor(s_7572.wp_.get()));
        blow_7588 = (bl_7574 > 0.1);
        bt_7589 = (0.66 - (bl_7574 * 0.1));
        a_7590 = i64f(m::floor(s_7572.wq_.get()));
        b_7591 = i64f(m::floor((s_7572.wq_.get() * 0.6)));
        am_7592 = (5.0 + (40.0 * self.g_P_7156.d[25].get()));
        off_7593 = (((1.3 * m::sin((t_7573 * 0.62))) - (2.4 * s_7572.sw_.get())) - (am_7592 * 0.5));
        y_7582 = 28;;
        'l1: while (y_7582 < 57) {
            x_7581 = 0;;
            'l2: while (x_7581 < 128) {
                'c2: {
                    if !(PL_7577.geti(i_7583) != 0) {
                        break 'c2;
                    }
                    w_7585 = (N_7579.get((i32i(i32i((i32i(((y_7582 * 3) - b_7591)) & i32i(63))) << (8 & 31)) + (i32i(((x_7581 * 2) - a_7590)) & i32i(255)))) * am_7592);;
                    q_7594 = (i32f((((E_7576.get(i_7583) + off_7593) + w_7585) * 2.0)) | i32i(0));;
                    m_7584 = l_g_RLUT_7150.geti((if (q_7594 < 0) { 0 } else { q_7594 }));;
                    if ((q_7594 < 26) && (E_7576.get(i_7583) < 9.0)) {
                        m_7584 = 14;;
                    }
                    l_g_NN_7196.seti(i_7583, ((m_7584 * 5) + (if (blow_7588 && (ST_7580.get((i32i(i32i((i32i((y_7582 * 2)) & i32i(63))) << (8 & 31)) + (i32i(((x_7581 * 3) - (ph_7587 * 2))) & i32i(255)))) > bt_7589)) { 4 } else { l_g_WL_7197.geti((i32i((PH_7578.geti(i_7583) - rp_7586)) & i32i(31))) })));;
                }
                x_7581 = x_7581 + 1; i_7583 = i_7583 + 1;
            }
            y_7582 = y_7582 + 1;
        }
    }

    fn f_gust_1121(&self, k_7343: &R<S8>, x_7344: f64) -> f64 {
        let mut p_7345: f64 = f64::NAN;
        p_7345 = self.f_m1_619((k_7343.s_.r().gt_.get() - (x_7344 / 260.0)), 1);
        return (self.f_smooth01_150_0(p_7345, 0, 0.22) * (1.0 - self.f_smooth01_150_3(p_7345, 0.45, 0.85)));
    }

    fn f_grass__1160(&self, k_7642: &R<S8>, a_7643: f64) {
        let l_g_NN_7196 = self.g_NN_7196.sl();
        let mut x_7644: i64 = 0;
        let mut y_7645: i64 = 0;
        let mut i_7646: i64 = 0;
        let mut n_7647: i64 = 0;
        let mut q_7648: f64 = f64::NAN;
        y_7645 = 25;;
        'l1: while (y_7645 < 64) {
            x_7644 = 0;;
            'l2: while (x_7644 < 128) {
                'c2: {
                    i_7646 = ((y_7645 * 128) + x_7644);;
                    n_7647 = l_g_NN_7196.geti(i_7646);;
                    if ((n_7647 < 25) || (n_7647 > 29)) {
                        break 'c2;
                    }
                    q_7648 = self.f_gust_1121(&k_7642, (((x_7644 as f64) * 1.6) + (y_7645 as f64)));;
                    { let t0 = i_7646; let t1 = (25 + self.f_clamp_2_1(((n_7647 - 25) + i64f(m::floor((((q_7648 * a_7643) * 2.4) - 0.2)))), 0, 4)); l_g_NN_7196.seti(t0, t1); };
                }
                x_7644 = x_7644 + 1;
            }
            y_7645 = y_7645 + 1;
        }
    }

    fn f_shadeAt_1155(&self, x_7569: i64, y_7570: i64, off_7571: f64) -> f64 {
        return self.f_clamp_2_0(((self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), ((((x_7569 as f64) * 0.45) - ((y_7570 as f64) * 0.35)) - off_7571), (((y_7570 as f64) * 0.4) + 9.0)) - 0.46) * 9.0), 0, 1);
    }

    fn f_cloudShade_1159(&self, s_7633: &R<S5>) {
        let l_g_CSH_7206 = self.g_CSH_7206.sl();
        let mut x_7634: i64 = 0;
        let mut y_7635: i64 = 0;
        let mut i_7636: i64 = 0;
        let mut q_7637: f64 = f64::NAN;
        let mut L_7638: f64 = f64::NAN;
        let mut g_7639: f64 = f64::NAN;
        let mut off_7640: f64 = f64::NAN;
        let mut sh_7641: f64 = f64::NAN;
        let mut g_2_10504: f64 = f64::NAN;
        i_7636 = (10 * 128);
        q_7637 = 0.0;
        off_7640 = (s_7633.dd_.get() * 0.5);
        sh_7641 = self.g_P_7156.d[12].get();
        y_7635 = 10;;
        'l1: while (y_7635 < 64) {
            x_7634 = 0;;
            'l2: while (x_7634 < 128) {
                if !((i32i(x_7634) & i32i(1)) != 0) {
                    q_7637 = self.f_shadeAt_1155(x_7634, y_7635, off_7640);;
                }
                L_7638 = ((((x_7634 as f64) - s_7633.sunx_.get()) - (((y_7635 - 42) as f64) * 0.3)) / 24.0);;
                g_7639 = (((y_7635 - 42) as f64) / 11.0);;
                g_2_10504 = ((L_7638 * L_7638) + (g_7639 * g_7639));;
                { let t0 = i_7636; let t1 = (1.0 - (((sh_7641 * m::min(0.95, q_7637)) * (if (g_2_10504 > 1.2) { 1.0 } else { self.f_smooth01_150_3(g_2_10504, 0.7, 1.2) })) * 0.85)); l_g_CSH_7206.set(t0, t1); };
                x_7634 = x_7634 + 1; i_7636 = i_7636 + 1;
            }
            y_7635 = y_7635 + 1;
        }
    }

    fn f_relight_1158(&self, A_7621: &Ta<f32>, B_7622: &Ta<f32>, L__7623: &Ta<f32>, q_7624: f64, dim_7625: f64, CS_7626: &Ta<f32>, first_7627: bool) {
        let l_g_NN_7196 = self.g_NN_7196.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7628: i64 = 0;
        let mut n_7629: i64 = 0;
        let mut j_7630: i64 = 0;
        let mut L_7631: f64 = f64::NAN;
        let mut K_7632: f64 = f64::NAN;
        j_7630 = ((10 * 128) * 3);
        i_7628 = (10 * 128);;
        'l1: while (i_7628 < 8192) {
            'c1: {
                n_7629 = l_g_NN_7196.geti(i_7628);;
                if (n_7629 == 0) {
                    break 'c1;
                }
                n_7629 = (n_7629 * 3);;
                L_7631 = (L__7623.get(i_7628) * dim_7625);;
                if CS_7626.clone().some() {
                    L_7631 = (L_7631 * CS_7626.get(i_7628));;
                }
                K_7632 = ((1.0 - L_7631) * q_7624);;
                L_7631 = (L_7631 * q_7624);;
                if first_7627 {
                    l_g_fb_5.set(j_7630, ((A_7621.get(n_7629) * K_7632) + (B_7622.get(n_7629) * L_7631)));;
                    l_g_fb_5.set((j_7630 + 1), ((A_7621.get((n_7629 + 1)) * K_7632) + (B_7622.get((n_7629 + 1)) * L_7631)));;
                    l_g_fb_5.set((j_7630 + 2), ((A_7621.get((n_7629 + 2)) * K_7632) + (B_7622.get((n_7629 + 2)) * L_7631)));;
                } else {
                    { let t0 = j_7630; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((A_7621.get(n_7629) * K_7632) + (B_7622.get(n_7629) * L_7631))); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7630 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((A_7621.get((n_7629 + 1)) * K_7632) + (B_7622.get((n_7629 + 1)) * L_7631))); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7630 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((A_7621.get((n_7629 + 2)) * K_7632) + (B_7622.get((n_7629 + 2)) * L_7631))); l_g_fb_5.set(t6, t8);  };
                }
            }
            i_7628 = i_7628 + 1; j_7630 = (j_7630 + 3);;
        }
    }

    fn f_land_1161(&self, k_7649: &R<S8>, s_7650: &R<S5>) {
        let mut h_7651: i64 = 0;
        let mut one_7652: bool = false;
        let mut a_7653: f64 = f64::NAN;
        let mut cs_7654: Ta<f32> = <Ta<f32>>::u();
        one_7652 = true;
        a_7653 = (self.g_P_7156.d[2].get() * (1.0 - self.g_P_7156.d[18].get()));
        cs_7654 = (if (self.g_P_7156.d[12].get() > 0.01) { self.g_CSH_7206.clone() } else { <Ta<f32>>::u() });
        self.f_pals_1153();
        self.f_wear_1157(&s_7650, i64f(m::floor(s_7650.wp_.get())), self.g_P_7156.d[2].get());
        self.f_spring__1156(&s_7650, k_7649.t_.get(), self.g_P_7156.d[2].get());
        if (a_7653 > 0.1) {
            self.f_grass__1160(&k_7649, a_7653);
        }
        if cs_7654.clone().some() {
            self.f_cloudShade_1159(&s_7650);
        }
        h_7651 = 0;;
        'l1: while (h_7651 < 3) {
            if (s_7650.hw_.r().get(h_7651) > 0.001) {
                self.f_relight_1158(&self.g_PA_7194.get(h_7651), &self.g_PB_7195.get(h_7651), &self.g_G_7134.r().L_.r().get(h_7651), s_7650.hw_.r().get(h_7651), (if (h_7651 != 0) { 1.0 } else { (1.0 - self.g_P_7156.d[23].get()) }), &cs_7654, one_7652);
                one_7652 = false;;
            }
            h_7651 = h_7651 + 1;
        }
    }

    fn f_sm__1109_3(&self, N_7273: &Ta<f32>, x_7274: i64, y_7275: f64) -> f64 {
        let mut xi_7276: i64 = 0;
        let mut yi_7277: i64 = 0;
        let mut u_7278: i64 = 0;
        let mut v_7279: f64 = f64::NAN;
        let mut a_7280: i64 = 0;
        let mut b_7281: i64 = 0;
        let mut z_7282: i64 = 0;
        xi_7276 = x_7274;
        yi_7277 = i64f(m::floor(y_7275));
        u_7278 = (x_7274 - xi_7276);
        v_7279 = (y_7275 - (yi_7277 as f64));
        a_7280 = i32i(i32i((i32i(yi_7277) & i32i(63))) << (8 & 31));
        b_7281 = i32i(i32i((i32i((yi_7277 + 1)) & i32i(63))) << (8 & 31));
        z_7282 = (i32i((xi_7276 + 1)) & i32i(255));
        xi_7276 = (i32i(xi_7276) & i32i(255));;
        return ((((N_7273.get((a_7280 + xi_7276)) * ((1 - u_7278) as f64)) + (N_7273.get((a_7280 + z_7282)) * (u_7278 as f64))) * (1.0 - v_7279)) + (((N_7273.get((b_7281 + xi_7276)) * ((1 - u_7278) as f64)) + (N_7273.get((b_7281 + z_7282)) * (u_7278 as f64))) * v_7279));
    }

    fn f_glitter_1162(&self, k_7655: &R<S8>, s_7656: &R<S5>) {
        let l_g_NN_7196 = self.g_NN_7196.sl();
        let mut h_7657: i64 = 0;
        let mut y_7658: i64 = 0;
        let mut x_7659: i64 = 0;
        let mut n_7660: i64 = 0;
        let mut c_7661: Arr<f64> = <Arr<f64>>::u();
        let mut a_7662: f64 = f64::NAN;
        let mut X_7663: i64 = 0;
        let mut u_7664: f64 = f64::NAN;
        let mut hw_7665: f64 = f64::NAN;
        let mut w_7666: f64 = f64::NAN;
        let mut x0_7667: f64 = f64::NAN;
        let mut v_7668: f64 = f64::NAN;
        let mut q_7669: i64 = 0;
        let mut b_7670: f64 = f64::NAN;
        let mut N_7671: Ta<f32> = <Ta<f32>>::u();
        N_7671 = self.g_G_7134.r().nb_.get();
        h_7657 = 1;;
        'l1: while (h_7657 < 3) {
            'c1: {
                a_7662 = (s_7656.hw_.r().get(h_7657) * self.f_smooth01_150_3(self.g_P_7156.d[4].get(), 0.4, 0.8));;
                if (a_7662 < 0.02) {
                    break 'c1;
                }
                c_7661 = self.f_mix_4(&self.g_SK_7157.r().at(h_7657).get(4), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);;
                X_7663 = (if (h_7657 == 1) { (62 - 1) } else { (66 - 2) });;
                y_7658 = 33;;
                'l2: while (y_7658 < 51) {
                    u_7664 = (((y_7658 - 33) as f64) / 17.0);;
                    hw_7665 = (1.5 + (9.0 * u_7664));;
                    n_7660 = 0;;
                    'l3: while (n_7660 < 2) {
                        'c3: {
                            v_7668 = self.f_sm__1109_3(&N_7671, (((y_7658 * 23) + (n_7660 * 97)) + 11), ((k_7655.t_.get() * 1.5) + ((y_7658 * 7) as f64)));;
                            b_7670 = self.f_clamp_2_0(((v_7668 - 0.38) * 5.0), 0, 1);;
                            if (b_7670 <= 0.0) {
                                break 'c3;
                            }
                            w_7666 = ((0.8 + (3.4 * u_7664)) * (0.5 + v_7668));;
                            x0_7667 = (((X_7663 as f64) + (((if (n_7660 != 0) { 0.45 } else { (-0.45) }) * hw_7665) * ((if ((y_7658 % 4) == 1) { 1 } else { (-1) }) as f64))) + (((self.f_sm__1109_3(&N_7671, (((y_7658 * 31) + (n_7660 * 61)) + 40), ((k_7655.t_.get() * 0.8) + 9.0)) - 0.5) * hw_7665) * 1.1));;
                            x_7659 = i64f(m::round((x0_7667 - w_7666)));;
                            'l4: while ((x_7659 as f64) <= (x0_7667 + w_7666)) {
                                'c4: {
                                    if ((x_7659 < 0) || (x_7659 >= 128)) {
                                        break 'c4;
                                    }
                                    q_7669 = ((y_7658 * 128) + x_7659);;
                                    if (!(self.g_G_7134.r().pool_.r().geti(q_7669) != 0) || (l_g_NN_7196.geti(q_7669) >= 90)) {
                                        break 'c4;
                                    }
                                    self.f_bl3_618((q_7669 * 3), &c_7661, ((a_7662 * b_7670) * (if (m::abs(((x_7659 as f64) - x0_7667)) < (w_7666 * 0.5)) { 0.78 } else { 0.42 })));
                                }
                                x_7659 = x_7659 + 1;
                            }
                        }
                        n_7660 = n_7660 + 1;
                    }
                    y_7658 = (y_7658 + 2);;
                }
            }
            h_7657 = h_7657 + 1;
        }
    }

    fn f_starpool_1198(&self, k_7922: &R<S8>, s_7923: &R<S5>) {
        let mut a_7924: f64 = f64::NAN;
        let mut i_7925: i64 = 0;
        let mut x_7926: i64 = 0;
        let mut y_7927: i64 = 0;
        a_7924 = ((self.f_clamp_2_0((((((1.0 - (self.g_P_7156.d[7].get() * 1.3)) - self.g_P_7156.d[8].get()) - self.g_P_7156.d[10].get()) - self.g_P_7156.d[9].get()) - (self.g_P_7156.d[13].get() * 0.4)), 0, 1) * self.f_smooth01_150_2(s_7923.hw_.r().get(2), 0.5, 1)) * (1.0 - (self.g_P_7156.d[2].get() * 0.8)));
        if (a_7924 < 0.03) {
            return;
        }
        i_7925 = 0;;
        'l1: while (i_7925 < 26) {
            'c1: {
                x_7926 = i64f(m::floor((16.0 + (self.f_hsh_615_0(((i_7925 as f64) * 4.7)) * 78.0))));;
                y_7927 = i64f(m::floor((34.0 + (self.f_hsh_615_0(((i_7925 as f64) * 9.3)) * 16.0))));;
                if (!(self.g_G_7134.r().pool_.r().geti(((y_7927 * 128) + x_7926)) != 0) || (self.g_G_7134.r().e_.r().get(((y_7927 * 128) + x_7926)) > 34.0)) {
                    break 'c1;
                }
                x_7926 = (x_7926 + i64f(m::round((m::sin(((k_7922.t_.get() * 0.7) + ((i_7925 * 2) as f64))) * 0.55))));;
                self.f_px_20_0(x_7926, y_7927, &(if ((i_7925 % 4) != 0) { Arr::of(vec![224.0, 240.0, 255.0]) } else { Arr::of(vec![255.0, 240.0, 208.0]) }), (a_7924 * (0.6 + (0.35 * m::sin(((k_7922.t_.get() * 0.9) + ((i_7925 as f64) * 1.7)))))));
                if ((i_7925 % 5) == 0) {
                    self.f_px_20_0((x_7926 + 1), y_7927, &Arr::of(vec![168.0, 208.0, 255.0]), (a_7924 * 0.5));
                }
            }
            i_7925 = i_7925 + 1;
        }
    }

    fn f_bow__1149(&self, cx_7543: f64, cy_7544: i64, R_7545: f64, w_7546: i64, a_7547: f64) {
        let mut x_7548: i64 = 0;
        let mut y_7549: i64 = 0;
        let mut d_7550: f64 = f64::NAN;
        let mut cl_7551: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        cl_7551 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![255.0, 96.0, 96.0]), Arr::<f64>::of(vec![255.0, 176.0, 80.0]), Arr::<f64>::of(vec![255.0, 238.0, 112.0]), Arr::<f64>::of(vec![112.0, 224.0, 128.0]), Arr::<f64>::of(vec![96.0, 184.0, 255.0]), Arr::<f64>::of(vec![160.0, 128.0, 240.0])]);
        if (a_7547 < 0.01) {
            return;
        }
        y_7549 = 2;;
        'l1: while (y_7549 < 40) {
            x_7548 = 40;;
            'l2: while (x_7548 < 128) {
                'c2: {
                    d_7550 = (R_7545 - m::sqrt(((((x_7548 as f64) - cx_7543) * ((x_7548 as f64) - cx_7543)) + (((y_7549 - cy_7544) * (y_7549 - cy_7544)) as f64))));;
                    if (((d_7550 < 0.0) || (d_7550 >= (w_7546 as f64))) || (self.g_G_7134.r().m_.r().geti(((y_7549 * 128) + x_7548)) > 5)) {
                        break 'c2;
                    }
                    self.f_bl3_618((((y_7549 * 128) + x_7548) * 3), &cl_7551.get(i64f(m::floor(((d_7550 / (w_7546 as f64)) * 6.0)))), (a_7547 * (if (self.g_G_7134.r().m_.r().geti(((y_7549 * 128) + x_7548)) != 0) { (1.0 - self.f_smooth01_150_4(y_7549, 26, 38)) } else { 1.0 })));
                }
                x_7548 = x_7548 + 1;
            }
            y_7549 = y_7549 + 1;
        }
    }

    fn f_fogs_1165(&self, c_7681: &Arr<f64>, t_7682: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7683: i64 = 0;
        let mut j_7684: i64 = 0;
        let mut x_7685: i64 = 0;
        let mut y_7686: i64 = 0;
        let mut a_7687: f64 = f64::NAN;
        let mut nz_7688: f64 = f64::NAN;
        let mut zz_7689: f64 = f64::NAN;
        let mut f_7690: f64 = f64::NAN;
        let mut z_7691: Ta<f32> = <Ta<f32>>::u();
        let mut nb_7692: Ta<f32> = <Ta<f32>>::u();
        let mut st_7693: Ta<f32> = <Ta<f32>>::u();
        i_7683 = 0;
        j_7684 = 0;
        nz_7688 = 1e-9;
        zz_7689 = ((self.g_P_7156.d[10].get() * 1.42) + (self.g_P_7156.d[11].get() * 0.75));
        f_7690 = self.g_P_7156.d[10].get();
        z_7691 = self.g_G_7134.r().z_.get();
        nb_7692 = self.g_G_7134.r().nb_.get();
        st_7693 = self.g_G_7134.r().st_.get();
        y_7686 = 0;;
        'l1: while (y_7686 < 64) {
            x_7685 = 0;;
            'l2: while (x_7685 < 128) {
                'c2: {
                    if !tr(z_7691.get(i_7683)) {
                        break 'c2;
                    }
                    if !((i32i(x_7685) & i32i(1)) != 0) {
                        nz_7688 = (f_7690 * (((-0.07) + (0.62 * (self.f_sm__1109_1(&nb_7692, ((x_7685 as f64) - (t_7682 * 1.3)), (((y_7686 as f64) * 0.6) + 20.0)) - 0.5))) + (0.3 * (self.f_sm__1109_2(&st_7693, ((x_7685 as f64) - (t_7682 * 2.0)), y_7686) - 0.5))));;
                    }
                    a_7687 = ((i64f(m::floor((m::min(0.93, ((z_7691.get(i_7683) * zz_7689) + nz_7688)) * 16.0))) as f64) / 16.0);;
                    if (a_7687 > 0.02) {
                        { let t0 = j_7684; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7681.get(0) - (l_g_fb_5.geti(j_7684) as f64)) * a_7687)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (j_7684 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7681.get(1) - (l_g_fb_5.geti((j_7684 + 1)) as f64)) * a_7687)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (j_7684 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7681.get(2) - (l_g_fb_5.geti((j_7684 + 2)) as f64)) * a_7687)); l_g_fb_5.set(t6, t8);  };
                    }
                }
                x_7685 = x_7685 + 1; i_7683 = i_7683 + 1; j_7684 = (j_7684 + 3);;
            }
            y_7686 = y_7686 + 1;
        }
    }

    fn f_haze_1164(&self, c_7676: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7677: i64 = 0;
        let mut j_7678: i64 = 0;
        let mut a_7679: f64 = f64::NAN;
        let mut h_7680: f64 = f64::NAN;
        h_7680 = (self.g_P_7156.d[11].get() * 0.75);
        i_7677 = 0;; j_7678 = 0;;
        'l1: while (i_7677 < 8192) {
            a_7679 = ((i64f(m::floor(((h_7680 * self.g_G_7134.r().z_.r().get(i_7677)) * 16.0))) as f64) / 16.0);;
            if (a_7679 > 0.02) {
                { let t0 = j_7678; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7676.get(0) - (l_g_fb_5.geti(j_7678) as f64)) * a_7679)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (j_7678 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7676.get(1) - (l_g_fb_5.geti((j_7678 + 1)) as f64)) * a_7679)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (j_7678 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7676.get(2) - (l_g_fb_5.geti((j_7678 + 2)) as f64)) * a_7679)); l_g_fb_5.set(t6, t8);  };
            }
            i_7677 = i_7677 + 1; j_7678 = (j_7678 + 3);;
        }
    }

    fn f_mist_1166(&self, k_7694: &R<S8>) {
        if (self.g_P_7156.d[10].get() > 0.01) {
            self.f_fogs_1165(&self.g_CUR_7158.r().get(5), k_7694.t_.get());
        } else {
            if (self.g_P_7156.d[11].get() > 0.01) {
                self.f_haze_1164(&self.g_CUR_7158.r().get(5));
            }
        }
    }

    fn f_lit_1132_0(&self, c_7388: [f64; 3], L_7389: [f64; 3], bo_7390: f64) -> [f64; 3] {
        let mut r_7391: [f64; 3] = <[f64; 3]>::u();
        let mut i_7392: i64 = 0;
        let mut j_7393: i64 = 0;
        let mut m_7394: f64 = f64::NAN;
        let mut w_7395: f64 = f64::NAN;
        let mut l_7396: f64 = f64::NAN;
        let mut u_7397: f64 = f64::NAN;
        let mut q_7398: f64 = f64::NAN;
        let mut j_3_10420: i64 = 0;
        r_7391 = [1e-7, 1e-7, 1e-7];
        m_7394 = (((c_7388[0] * 0.3) + (c_7388[1] * 0.55)) + (c_7388[2] * 0.15));
        i_7392 = 0;;
        'l1: while (i_7392 < 3) {
            'c1: {
                w_7395 = self.g_HWT_7159.r().get(i_7392);;
                if (w_7395 < 0.001) {
                    break 'c1;
                }
                l_7396 = vg(&L_7389, i_7392);;
                q_7398 = (if (i_7392 != 0) { 0.74 } else { 0.97 });;
                j_7393 = 0;;
                'l2: while (j_7393 < 3) {
                    u_7397 = ((vg(&c_7388, j_7393) * q_7398) + (m_7394 * (1.0 - q_7398)));;
                    { let t0 = j_7393; let t1 = vg(&r_7391, t0); let t2 = (t1 + (((w_7395 * u_7397) * (((self.g_SK_7157.r().at(i_7392).at(3).get(j_7393) * (1.0 - l_7396)) * (if (i_7392 != 0) { { let t3 = bo_7390; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7157.r().at(i_7392).at(4).get(j_7393) * l_7396))) / 255.0)); r_7391[t0 as usize] = t2;  };
                    j_7393 = j_7393 + 1;
                }
            }
            i_7392 = i_7392 + 1;
        }
        j_3_10420 = 0;;
        'l3: while (j_3_10420 < 3) {
            r_7391[j_3_10420 as usize] = m::min(255.0, vg(&r_7391, j_3_10420));;
            j_3_10420 = j_3_10420 + 1;
        }
        return r_7391;
    }

    fn f_white_1133_0(&self, L_7399: [f64; 3], lean_7400: f64) -> Arr<f64> {
        let mut c_7401: [f64; 3] = <[f64; 3]>::u();
        let mut m_7402: f64 = f64::NAN;
        let mut l_7403: f64 = f64::NAN;
        c_7401 = self.f_lit_1132_0([255.0, 255.0, 255.0], L_7399, f64::NAN);
        m_7402 = m::max(m::max(c_7401[0], c_7401[1]), c_7401[2]);
        l_7403 = (if lean_7400.is_nan() { 0.6 } else { lean_7400 });
        return Arr::<f64>::of(vec![(m_7402 + ((c_7401[0] - m_7402) * l_7403)), (m_7402 + ((c_7401[1] - m_7402) * l_7403)), (m_7402 + ((c_7401[2] - m_7402) * l_7403))]);
    }

    fn f_tones__1189(&self, lo_7874: f64) -> Arr<Arr<f64>> {
        let mut t_7875: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        t_7875 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&self.f_white_1133_0([0.72, 0.25, 0.38], 0.8), &self.g_CUR_7158.r().get(5), 0.3), self.f_white_1133_0([0.88, 0.62, 0.66], 0.8), self.f_white_1133_0([1.0, 1.05, 1.0], 0.8)]);
        if (self.g_P_7156.d[28].get() < 0.98) {
            {  let t0 = self.f_mix_4(&t_7875.get(0), &self.f_C_1(&Arr::of(vec![168.0, 192.0, 228.0])), (0.4 * (1.0 - self.g_P_7156.d[28].get()))); t_7875.set(0, t0); };
        }
        if (self.g_P_7156.d[26].get() > 0.01) {
            t_7875 = t_7875.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut q_7876: Arr<f64> = b0_; let mut i_7877: i64 = b1_;         return self.f_mix_4(&q_7876, &Arr::<f64>::of(vec![255.0, 236.0, 255.0]), (self.g_P_7156.d[26].get() * (0.75 - ((i_7877 as f64) * 0.1))));
 });;
        }
        return t_7875.clone();
    }

    fn f_lit_1132_1(&self, c_7388: &Arr<f64>, L_7389: [f64; 3], bo_7390: f64) -> Arr<f64> {
        let mut r_7391: Arr<f64> = <Arr<f64>>::u();
        let mut i_7392: i64 = 0;
        let mut j_7393: i64 = 0;
        let mut m_7394: f64 = f64::NAN;
        let mut w_7395: f64 = f64::NAN;
        let mut l_7396: f64 = f64::NAN;
        let mut u_7397: f64 = f64::NAN;
        let mut q_7398: f64 = f64::NAN;
        let mut j_3_10420: i64 = 0;
        r_7391 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7394 = (((c_7388.get(0) * 0.3) + (c_7388.get(1) * 0.55)) + (c_7388.get(2) * 0.15));
        i_7392 = 0;;
        'l1: while (i_7392 < 3) {
            'c1: {
                w_7395 = self.g_HWT_7159.r().get(i_7392);;
                if (w_7395 < 0.001) {
                    break 'c1;
                }
                l_7396 = vg(&L_7389, i_7392);;
                q_7398 = (if (i_7392 != 0) { 0.74 } else { 0.97 });;
                j_7393 = 0;;
                'l2: while (j_7393 < 3) {
                    u_7397 = ((c_7388.get(j_7393) * q_7398) + (m_7394 * (1.0 - q_7398)));;
                    { let t0 = j_7393; let t1 = r_7391.get(t0); let t2 = (t1 + (((w_7395 * u_7397) * (((self.g_SK_7157.r().at(i_7392).at(3).get(j_7393) * (1.0 - l_7396)) * (if (i_7392 != 0) { { let t3 = bo_7390; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7157.r().at(i_7392).at(4).get(j_7393) * l_7396))) / 255.0)); r_7391.set(t0, t2);  };
                    j_7393 = j_7393 + 1;
                }
            }
            i_7392 = i_7392 + 1;
        }
        j_3_10420 = 0;;
        'l3: while (j_3_10420 < 3) {
            r_7391.set(j_3_10420, m::min(255.0, r_7391.get(j_3_10420)));;
            j_3_10420 = j_3_10420 + 1;
        }
        return r_7391.clone();
    }

    fn f_lit_1132_2(&self, c_7388: [f64; 3], L_7389: [f64; 3], bo_7390: f64) -> Arr<f64> {
        let mut r_7391: Arr<f64> = <Arr<f64>>::u();
        let mut i_7392: i64 = 0;
        let mut j_7393: i64 = 0;
        let mut m_7394: f64 = f64::NAN;
        let mut w_7395: f64 = f64::NAN;
        let mut l_7396: f64 = f64::NAN;
        let mut u_7397: f64 = f64::NAN;
        let mut q_7398: f64 = f64::NAN;
        let mut j_3_10420: i64 = 0;
        r_7391 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7394 = (((c_7388[0] * 0.3) + (c_7388[1] * 0.55)) + (c_7388[2] * 0.15));
        i_7392 = 0;;
        'l1: while (i_7392 < 3) {
            'c1: {
                w_7395 = self.g_HWT_7159.r().get(i_7392);;
                if (w_7395 < 0.001) {
                    break 'c1;
                }
                l_7396 = vg(&L_7389, i_7392);;
                q_7398 = (if (i_7392 != 0) { 0.74 } else { 0.97 });;
                j_7393 = 0;;
                'l2: while (j_7393 < 3) {
                    u_7397 = ((vg(&c_7388, j_7393) * q_7398) + (m_7394 * (1.0 - q_7398)));;
                    { let t0 = j_7393; let t1 = r_7391.get(t0); let t2 = (t1 + (((w_7395 * u_7397) * (((self.g_SK_7157.r().at(i_7392).at(3).get(j_7393) * (1.0 - l_7396)) * (if (i_7392 != 0) { { let t3 = bo_7390; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7157.r().at(i_7392).at(4).get(j_7393) * l_7396))) / 255.0)); r_7391.set(t0, t2);  };
                    j_7393 = j_7393 + 1;
                }
            }
            i_7392 = i_7392 + 1;
        }
        j_3_10420 = 0;;
        'l3: while (j_3_10420 < 3) {
            r_7391.set(j_3_10420, m::min(255.0, r_7391.get(j_3_10420)));;
            j_3_10420 = j_3_10420 + 1;
        }
        return r_7391.clone();
    }

    fn f_px_20_1(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8055: i64 = 0;
        let mut y_2_8056: i64 = 0;
        let mut c_2_8057: Arr<f64> = <Arr<f64>>::u();
        x_2_8055 = i64f(m::floor(x_367));;
        y_2_8056 = i64f(m::floor(y_368));;
        if (((((x_2_8055 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8055 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8056 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8056 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8057 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8056 * 128) + x_2_8055) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8057.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8057.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8057.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8057.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8057.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8057.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_bisons_1178(&self, k_7764: &R<S8>) {
        let mut n_7765: i64 = 0;
        let mut D_7766: R<S33> = <R<S33>>::u();
        let mut R_7767: Arr<Sym> = <Arr<Sym>>::u();
        let mut i_7768: i64 = 0;
        let mut j_7769: i64 = 0;
        let mut c_7770: Arr<f64> = <Arr<f64>>::u();
        let mut ch_7771: Sym = Sym(0);
        let mut f_7772: f64 = f64::NAN;
        let mut t_7773: f64 = f64::NAN;
        let mut u_7774: f64 = f64::NAN;
        let mut sn_7775: f64 = f64::NAN;
        let mut wc_7776: Arr<f64> = <Arr<f64>>::u();
        let mut q_7777: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut ch_3_10564: Sym = Sym(0);
        let mut ch_4_10565: f64 = f64::NAN;
        let mut j_2_10567: f64 = f64::NAN;
        let mut i_3_10570: i64 = 0;
        f_7772 = ((self.g_P_7156.d[10].get() * 0.82) + (self.g_P_7156.d[11].get() * 0.4));
        t_7773 = k_7764.t_.get();
        sn_7775 = m::max(self.g_P_7156.d[18].get(), (self.g_P_7156.d[20].get() * 0.4));
        n_7765 = 0;;
        'l1: while (n_7765 < 2) {
            D_7766 = self.g_BIS_7221.get(n_7765);;
            R_7767 = (if ((((self.f_m1_619((t_7773 + ((n_7765 * 7) as f64)), (17 + (n_7765 * 4))) < 10.0) && (self.g_P_7156.d[18].get() < 0.8)) && (self.g_P_7156.d[2].get() < 0.8)) && (self.g_P_7156.d[14].get() < 0.8)) { D_7766.dn_.get() } else { D_7766.up_.get() });;
            q_7777 = <NMap<Arr<f64>>>::of();;
            let t0 = D_7766.pal_.get();
            'l2: for k_ in t0.ord.keys(&[Sym(100), Sym(68), Sym(102), Sym(106), Sym(110)]) {
                let on_ = match k_ { _ => t0.dg(k_).some() };
                if !on_ { continue; }
                ch_7771 = k_;
                    { let t1 = ch_7771; let t2 = self.f_mix_4(&self.f_lit_1132_1(&self.f_C_1(&D_7766.pal_.r().dg(ch_7771)), (if (ch_7771 == Sym(68)) { [1.0, 0.9, 0.9] } else { [0.95, 0.3, 0.5] }), 1.35), &self.g_CUR_7158.r().get(5), f_7772); q_7777.set((t1.0 as f64), t2); };
            }
            wc_7776 = self.f_mix_4(&self.f_lit_1132_2(self.g_MT_7128.at(10).d_.r().get(4), [0.95, 0.7, 0.8], f64::NAN), &self.g_CUR_7158.r().get(5), f_7772);;
            j_7769 = 0;;
            'l3: while (j_7769 < R_7767.len()) {
                i_7768 = 0;;
                'l4: while (i_7768 < self.st.len(R_7767.get(j_7769))) {
                    ch_3_10564 = self.st.char_at(R_7767.get(j_7769), (i_7768 as f64));;
                    if (ch_3_10564 != Sym(48)) {
                        self.f_px_20_1((D_7766.x_.get() + (i_7768 as f64)), (D_7766.y_.get() + (j_7769 as f64)), &(if (((ch_3_10564 == Sym(68)) && (sn_7775 > 0.3)) || (((j_7769 < 2) && (sn_7775 > 0.7)) && (self.f_hsh_615_1(((i_7768 * 3) + n_7765)) > 0.4))) { wc_7776.clone() } else { q_7777.get((ch_3_10564.0 as f64)) }), f64::NAN);
                    }
                    i_7768 = i_7768 + 1;
                }
                j_7769 = j_7769 + 1;
            }
            c_7770 = self.f_white_1133_0([0.95, 0.9, 0.8], f64::NAN);;
            u_7774 = m::max(m::max(m::max(self.g_P_7156.d[18].get(), (self.g_P_7156.d[20].get() * 0.8)), (self.g_P_7156.d[14].get() * 0.6)), (self.g_P_7156.d[28].get() * 0.5));;
            if (u_7774 > 0.1) {
                i_3_10570 = 0;;
                'l5: while (i_3_10570 < 3) {
                    ch_4_10565 = self.f_m1_619((((t_7773 * 0.32) + ((i_3_10570 as f64) / 3.0)) + ((n_7765 as f64) * 0.2)), 1);;
                    j_2_10567 = ((m::sin((((ch_4_10565 * 5.0) + ((i_3_10570 * 2) as f64)) + (n_7765 as f64))) * 1.2) + ((self.g_P_7156.d[2].get() * ch_4_10565) * 9.0));;
                    self.f_px_20_1((((D_7766.x_.get() + 2.0) + ((i_3_10570 * 2) as f64)) + j_2_10567), ((D_7766.y_.get() - 1.0) - (ch_4_10565 * 7.0)), &c_7770, ((u_7774 * 0.75) * (1.0 - ch_4_10565)));
                    self.f_px_20_1((((D_7766.x_.get() + 3.0) + ((i_3_10570 * 2) as f64)) + j_2_10567), ((D_7766.y_.get() - 1.0) - (ch_4_10565 * 7.0)), &c_7770, ((u_7774 * 0.6) * (1.0 - ch_4_10565)));
                    i_3_10570 = i_3_10570 + 1;
                }
            }
            n_7765 = n_7765 + 1;
        }
    }

    fn f_snag_1172(&self, k_7724: &R<S8>, n_7725: i64) {
        let mut T_7726: R<S35> = <R<S35>>::u();
        let mut f_7727: f64 = f64::NAN;
        let mut L_7728: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut c_7729: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7730: i64 = 0;
        let mut q_7731: [f64; 4] = <[f64; 4]>::u();
        let mut w_7732: f64 = f64::NAN;
        let mut wc_7733: Arr<f64> = <Arr<f64>>::u();
        let mut wd_7734: Arr<f64> = <Arr<f64>>::u();
        let mut fr_7735: bool = false;
        T_7726 = self.g_DEAD_7216.get(n_7725);
        f_7727 = ((self.g_P_7156.d[10].get() * ((T_7726.z_.get() * 1.35) - 0.03)) + ((self.g_P_7156.d[11].get() * 0.4) * T_7726.z_.get()));
        L_7728 = Arr::<[f64; 3]>::of(vec![[0.7, 0.1, 0.15], [0.85, 0.2, 0.35], [0.95, 0.55, 0.6], [1.0, 1.0, 0.95]]);
        w_7732 = self.f_clamp_2_0(m::max(m::max(self.g_P_7156.d[18].get(), (self.g_P_7156.d[20].get() * 0.5)), (self.g_P_7156.d[19].get() * 0.4)), 0, 1);
        fr_7735 = (self.g_P_7156.d[18].get() > 0.4);
        c_7729 = self.g_WOOD_7217.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut h_7736: Arr<f64> = b0_; let mut i_7737: i64 = b1_;         return self.f_mix_4(&self.f_lit_1132_1(&self.f_C_1(&h_7736), L_7728.get(i_7737), 1.25), &self.g_CUR_7158.r().get(5), m::max(0.0, f_7727));
 });;
        wc_7733 = self.f_mix_4(&self.f_lit_1132_2(self.g_MT_7128.at(10).d_.r().get(4), [1.0, 0.8, 0.9], f64::NAN), &self.g_CUR_7158.r().get(5), m::max(0.0, f_7727));;
        wd_7734 = self.f_mix_4(&self.f_lit_1132_2(self.g_MT_7128.at(10).d_.r().get(2), [0.9, 0.4, 0.6], f64::NAN), &self.g_CUR_7158.r().get(5), m::max(0.0, f_7727));;
        if (self.g_P_7156.d[26].get() > 0.01) {
            {  let t0 = self.f_mix_4(&c_7729.get(3), &Arr::of(vec![255.0, 244.0, 255.0]), (self.g_P_7156.d[26].get() * 0.8)); c_7729.set(3, t0); };
        }
        i_7730 = 0;;
        'l1: while (i_7730 < T_7726.p_.r().len()) {
            q_7731 = T_7726.p_.r().get(i_7730);;
            if ((w_7732 > 0.04) && (self.f_hsh_615_0(((q_7731[0] * 3.1) + (q_7731[1] * 1.7))) < ((w_7732 * (if tr(q_7731[3]) { 1.5 } else { (if (q_7731[2] == 3.0) { 1.3 } else { 0.22 }) })) - 0.12))) {
                self.f_px_20_1(q_7731[0], q_7731[1], &(if ((q_7731[2] > 1.0) || tr(q_7731[3])) { wc_7733.clone() } else { wd_7734.clone() }), f64::NAN);
                if ((tr(q_7731[3]) && (w_7732 > 0.55)) && (self.f_hsh_615_0((q_7731[0] * 5.3)) < w_7732)) {
                    self.f_px_20_1(q_7731[0], (q_7731[1] - 1.0), &wc_7733, f64::NAN);
                }
            } else {
                self.f_px_20_1(q_7731[0], q_7731[1], &c_7729.getf(q_7731[2]), f64::NAN);
            }
            i_7730 = i_7730 + 1;
        }
    }

    fn f_steam__1188(&self, k_7852: &R<S8>, s_7853: &R<S5>, x0_7854: i64, x1_7855: i64, y0_7856: i64, y1_7857: f64, den_7858: &FnV<dyn Fn(&W, f64, f64) -> f64 + '_>, tone_7859: &Arr<Arr<f64>>, amax_7860: f64, sc_7861: f64, sd_7862: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_7854 = x0_7854;
        let mut x1_7855 = x1_7855;
        let mut y0_7856 = y0_7856;
        let mut x_7863: i64 = 0;
        let mut y_7864: i64 = 0;
        let mut i_7865: i64 = 0;
        let mut d_7866: f64 = f64::NAN;
        let mut v_7867: f64 = f64::NAN;
        let mut a_7868: f64 = f64::NAN;
        let mut bl_7869: f64 = f64::NAN;
        let mut ox_7870: f64 = f64::NAN;
        let mut oy_7871: f64 = f64::NAN;
        let mut c_7872: Arr<f64> = <Arr<f64>>::u();
        let mut N_7873: Ta<f32> = <Ta<f32>>::u();
        let mut a_3_10618: f64 = f64::NAN;
        bl_7869 = self.g_P_7156.d[2].get();
        ox_7870 = s_7853.vd_.get();
        oy_7871 = (s_7853.vr_.get() * sc_7861);
        N_7873 = self.g_G_7134.r().nb_.get();
        if (y0_7856 < 0) {
            y0_7856 = 0;;
        }
        if (x0_7854 < 0) {
            x0_7854 = 0;;
        }
        if (x1_7855 > 128) {
            x1_7855 = 128;;
        }
        y_7864 = y0_7856;;
        'l1: while ((y_7864 as f64) < y1_7857) {
            x_7863 = x0_7854;;
            'l2: while (x_7863 < x1_7855) {
                'c2: {
                    d_7866 = (den_7858.f())(self, (x_7863 as f64), (y_7864 as f64));;
                    if (d_7866 <= 0.02) {
                        break 'c2;
                    }
                    v_7867 = self.f_sm__1109_1(&N_7873, ((((((x_7863 as f64) * 2.7) * sc_7861) - (ox_7870 * 2.2)) + ((y_7864 as f64) * (1.0 + (bl_7869 * 2.0)))) + (sd_7862 as f64)), ((((y_7864 * 2) as f64) + (oy_7871 * 1.8)) + ((x_7863 as f64) * 0.5)));;
                    a_7868 = (((v_7867 * 1.15) + d_7866) - 1.0);;
                    if (a_7868 <= 0.0) {
                        break 'c2;
                    }
                    i_7865 = (((y_7864 * 128) + x_7863) * 3);;
                    c_7872 = tone_7859.get((if (v_7867 > 0.58) { 2 } else { (if (v_7867 > 0.45) { 1 } else { 0 }) }));;
                    a_3_10618 = (amax_7860 * (if (a_7868 > 0.3) { 1.0 } else { (if (a_7868 > 0.19) { 0.78 } else { (if (a_7868 > 0.09) { 0.5 } else { 0.24 }) }) }));;
                    if ((y_7864 < 18) && (x_7863 < 62)) {
                        a_3_10618 = (a_3_10618 * 0.7);;
                    }
                    { let t0 = i_7865; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7872.get(0) - (l_g_fb_5.geti(i_7865) as f64)) * a_3_10618)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_7865 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7872.get(1) - (l_g_fb_5.geti((i_7865 + 1)) as f64)) * a_3_10618)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_7865 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7872.get(2) - (l_g_fb_5.geti((i_7865 + 2)) as f64)) * a_3_10618)); l_g_fb_5.set(t6, t8);  };
                }
                x_7863 = x_7863 + 1;
            }
            y_7864 = y_7864 + 1;
        }
    }

    fn f_anon_1196(&self, F_7913: [f64; 5], k_7908: &R<S8>, s_7909: &R<S5>, T_7910: &Arr<Arr<f64>>, i_7912: i64) {
        let mut g_7914: f64 = f64::NAN;
        let mut h_7915: f64 = f64::NAN;
        let mut d0_7916: f64 = f64::NAN;
        let mut bl_7917: f64 = f64::NAN;
        g_7914 = (0.5 + (0.5 * m::sin(((k_7908.t_.get() * F_7913[3]) + F_7913[4]))));
        h_7915 = (F_7913[2] * ((0.7 + (0.4 * g_7914)) + (0.4 * self.g_P_7156.d[27].get())));
        d0_7916 = ((0.42 + (0.3 * g_7914)) + (0.22 * self.g_P_7156.d[1].get()));
        bl_7917 = m::min(1.2, self.g_P_7156.d[2].get());
        self.f_steam__1188(&k_7908, &s_7909, i64f(m::floor((F_7913[0] - 6.0))), i64f(m::ceil(((F_7913[0] + 9.0) + (bl_7917 * 18.0)))), i64f(m::floor((F_7913[1] - h_7915))), (F_7913[1] + 1.0), &{ let F_7913 = F_7913.clone(); let bl_7917 = bl_7917.clone(); let d0_7916 = d0_7916.clone(); let h_7915 = h_7915.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut x_7918: f64 = a0_; let mut y_7919: f64 = a1_;         let mut q_7920: f64 = f64::NAN;
        let mut u_7921: f64 = f64::NAN;
        let mut u_2_10623: f64 = f64::NAN;
        q_7920 = (F_7913[1] - y_7919);
        u_7921 = ((((x_7918 - F_7913[0]) - (q_7920 * 0.16)) - ((bl_7917 * q_7920) * 1.5)) / ((1.0 + (q_7920 * 0.3)) + ((bl_7917 * q_7920) * 0.2)));
        u_2_10623 = (1.0 - (u_7921 * u_7921));;
        return (if (u_2_10623 <= 0.0) { 0.0 } else { ((d0_7916 * (0.6 + (0.4 * u_2_10623))) * m::max(0.0, (1.2 - (0.95 * m::pow((q_7920 / h_7915), 1.4))))) });
 } }); FnV::of(r_) }, &T_7910, 0.85, 1.2, (90 * i_7912));
    }

    fn f_fumaroles_1195(&self, k_7908: &R<S8>, s_7909: &R<S5>, T_7910: &Arr<Arr<f64>>, near__7911: bool) {
        let mut i_7912: i64 = 0;
        i_7912 = 0;
        'l1: while (i_7912 < 3) {
            if ((i_7912 == 1) == near__7911) {
                self.f_anon_1196(self.g_FUM_7237.get(i_7912), &k_7908, &s_7909, &T_7910, i_7912);
            }
            i_7912 = i_7912 + 1;
        }
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_lean_1182_0(&self, k_7803: &R<S8>, q_7804: f64) -> f64 {
        let mut g_7805: f64 = f64::NAN;
        g_7805 = (self.g_P_7156.d[2].get() * (0.5 + (0.5 * self.f_gust_1121(&k_7803, 60.0))));
        return (((((g_7805 * (0.052 + (0.04 * self.g_P_7156.d[8].get()))) * q_7804) * q_7804) + (q_7804 * 0.04)) + (((m::sin((k_7803.t_.get() * 0.5)) * q_7804) * q_7804) * 0.004));
    }

    fn f_gsteam_1191(&self, k_7878: &R<S8>, s_7879: &R<S5>, T_7880: &Arr<Arr<f64>>) {
        let mut er_7881: f64 = f64::NAN;
        let mut A_7882: f64 = f64::NAN;
        let mut st_7883: f64 = f64::NAN;
        let mut bl_7884: f64 = f64::NAN;
        let mut wd_7885: f64 = f64::NAN;
        let ly_7886 = Cell::new(f64::NAN);
        let mut q_7887: i64 = 0;
        let cx_7888 = Cell::new(f64::NAN);
        let w_7889 = Cell::new(f64::NAN);
        let dq_7890 = Cell::new(f64::NAN);
        er_7881 = s_7879.er_.get();
        A_7882 = (26.0 * er_7881);
        st_7883 = self.f_clamp_2_2(((0.36 + (self.g_P_7156.d[1].get() * 0.3)) + (s_7879.pu_.get() * 0.52)), 0, 1.08);
        bl_7884 = self.g_P_7156.d[2].get();
        wd_7885 = ((1.4 + (s_7879.pu_.get() * 4.4)) + (self.g_P_7156.d[1].get() * 2.4));
        ly_7886.set(-1.0);
        q_7887 = 0;
        cx_7888.set(0.0);
        w_7889.set(1.0);
        dq_7890.set(1.0);
        self.f_steam__1188(&k_7878, &s_7879, 60, 128, 0, ((27 + 1) as f64), &{ let ly_7886 = &ly_7886; let cx_7888 = &cx_7888; let k_7878 = k_7878.clone(); let A_7882 = A_7882.clone(); let bl_7884 = bl_7884.clone(); let s_7879 = s_7879.clone(); let w_7889 = &w_7889; let wd_7885 = wd_7885.clone(); let dq_7890 = &dq_7890; let st_7883 = st_7883.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut x_7891: f64 = a0_; let mut y_7892: f64 = a1_;         let mut u_7893: f64 = f64::NAN;
        let mut q_8044: f64 = f64::NAN;
        let mut u_2_10622: f64 = f64::NAN;
        if (y_7892 != ly_7886.get()) {
            ly_7886.set(y_7892);;
            q_8044 = (27.0 - y_7892);;
            cx_7888.set((((90.0 + w_.f_lean_1182_0(&k_7878, m::min(q_8044, (A_7882 * 0.9)))) + (if (q_8044 > (A_7882 * 0.9)) { ((q_8044 - (A_7882 * 0.9)) * (0.3 + (bl_7884 * 2.6))) } else { 0.0 })) + (s_7879.pu_.get() * 3.0)));;
            w_7889.set(((wd_7885 + (q_8044 * ((0.16 + (0.24 * s_7879.pu_.get())) + (0.07 * w_.g_P_7156.d[1].get())))) + ((bl_7884 * q_8044) * 0.3)));;
            w_7889.set((w_7889.get() * (0.35 + (0.65 * m::min(1.0, (q_8044 / 9.0))))));;
            dq_7890.set(((st_7883 * m::min(1.0, (0.74 + (q_8044 * 0.05)))) * (1.0 - ((q_8044 * 0.006) * (1.6 - s_7879.pu_.get())))));;
        }
        u_7893 = ((x_7891 - cx_7888.get()) / w_7889.get());
        if (u_7893 < 0.0) {
            u_7893 = (u_7893 * 1.6);;
        } else {
            u_7893 = (u_7893 * ((1.0 - (0.4 * s_7879.pu_.get())) - (bl_7884 * 0.12)));;
        }
        u_2_10622 = (1.0 - (u_7893 * u_7893));;
        return (if (u_2_10622 <= 0.0) { 0.0 } else { ((dq_7890.get() * (0.6 + (0.4 * u_2_10622))) * m::min(1.0, (u_2_10622 * 2.4))) });
 } }); FnV::of(r_) }, &T_7880, 0.86, 1.0, 0);
    }

    fn f_shed_1185(&self, s_7813: &R<S5>, t_7814: f64, c_7815: &Arr<Arr<f64>>) {
        let mut i_7816: i64 = 0;
        let mut y_7817: i64 = 0;
        let mut v_7818: f64 = f64::NAN;
        i_7816 = (-7);;
        'l1: while (i_7816 < 8) {
            y_7817 = (27 + 1);;
            'l2: while (y_7817 < 34) {
                v_7818 = self.f_sm__1109_3(&self.g_G_7134.r().nb_.get(), ((i_7816 * 17) + 40), (((y_7817 * 6) as f64) - (t_7814 * 13.0)));;
                if ((v_7818 > 0.5) && (self.g_G_7134.r().m_.r().geti((((y_7817 * 128) + 90) + i_7816)) == 4)) {
                    self.f_px_20_0((90 + i_7816), y_7817, &c_7815.get((if (v_7818 > 0.6) { 3 } else { 1 })), (0.75 * self.f_smooth01_150_2(s_7813.ey_.get(), 13.5, 16)));
                }
                y_7817 = y_7817 + 1;
            }
            i_7816 = i_7816 + 1;
        }
    }

    fn f_spray_1187(&self, A_7840: f64, t_7841: f64, c_7842: &Arr<Arr<f64>>) {
        let mut i_7843: i64 = 0;
        let mut x_7844: i64 = 0;
        let mut y_7845: i64 = 0;
        let mut q_7846: i64 = 0;
        let mut v_7847: f64 = f64::NAN;
        let mut m__7848: f64 = f64::NAN;
        let mut hi_7849: f64 = f64::NAN;
        let mut R_7850: f64 = f64::NAN;
        let mut L_7851: i64 = 0;
        R_7850 = (9.0 + (self.g_P_7156.d[2].get() * 24.0));
        L_7851 = (if (self.g_P_7156.d[2].get() > 0.3) { (-2) } else { (-8) });
        i_7843 = L_7851;;
        'l1: while ((i_7843 as f64) < R_7850) {
            'c1: {
                x_7844 = (90 + i_7843);;
                if ((x_7844 < 0) || (x_7844 >= 128)) {
                    break 'c1;
                }
                m__7848 = (if (i_7843 < 0) { (((-i_7843) as f64) / 8.0) } else { ((i_7843 as f64) / R_7850) });;
                hi_7849 = (A_7840 * (0.8 - (0.6 * m__7848)));;
                q_7846 = 0;;
                'l2: while ((q_7846 as f64) < hi_7849) {
                    y_7845 = (((27 + 4) + (if (i_7843 > 9) { 3 } else { 0 })) - q_7846);;
                    v_7847 = self.f_sm__1109_3(&self.g_G_7134.r().nb_.get(), ((i_7843 * 19) + 11), ((((q_7846 as f64) * 1.9) + (t_7841 * 24.0)) + ((i_7843 * 5) as f64)));;
                    if (((v_7847 > (0.55 + (0.12 * m__7848))) && (y_7845 > 0)) && (self.g_G_7134.r().m_.r().geti(((y_7845 * 128) + x_7844)) < 6)) {
                        self.f_bl3_618((((y_7845 * 128) + x_7844) * 3), &c_7842.get((if (v_7847 > 0.66) { 3 } else { 2 })), (0.75 * (1.0 - (m__7848 * 0.5))));
                    }
                    q_7846 = q_7846 + 1;
                }
            }
            i_7843 = i_7843 + 1;
        }
    }

    fn f_lean_1182_1(&self, k_7803: &R<S8>, q_7804: i64) -> f64 {
        let mut g_7805: f64 = f64::NAN;
        g_7805 = (self.g_P_7156.d[2].get() * (0.5 + (0.5 * self.f_gust_1121(&k_7803, 60.0))));
        return (((((g_7805 * (0.052 + (0.04 * self.g_P_7156.d[8].get()))) * (q_7804 as f64)) * (q_7804 as f64)) + ((q_7804 as f64) * 0.04)) + (((m::sin((k_7803.t_.get() * 0.5)) * (q_7804 as f64)) * (q_7804 as f64)) * 0.004));
    }

    fn f_column_1186(&self, k_7819: &R<S8>, s_7820: &R<S5>, A_7821: f64, t_7822: f64, c_7823: &Arr<Arr<f64>>) {
        let mut q_7824: i64 = 0;
        let mut j_7825: i64 = 0;
        let mut J_7826: [f64; 4] = <[f64; 4]>::u();
        let mut h_7827: f64 = f64::NAN;
        let mut cx_7828: f64 = f64::NAN;
        let mut w_7829: f64 = f64::NAN;
        let mut hw_7830: f64 = f64::NAN;
        let mut x0_7831: i64 = 0;
        let mut x1_7832: i64 = 0;
        let mut x_7833: i64 = 0;
        let mut y_7834: i64 = 0;
        let mut v_7835: f64 = f64::NAN;
        let mut T_7836: f64 = f64::NAN;
        let mut lo_7837: f64 = f64::NAN;
        let mut big_7838: f64 = f64::NAN;
        let mut sl_7839: f64 = f64::NAN;
        T_7836 = (t_7822 * 26.0);
        lo_7837 = m::max(A_7821, (1.4 + (0.9 * m::sin((t_7822 * 5.0)))));
        big_7838 = (if (A_7821 > 9.0) { m::min(1.0, ((A_7821 - 9.0) / 10.0)) } else { 0.0 });
        j_7825 = 0;;
        'l1: while (j_7825 < 6) {
            'c1: {
                J_7826 = self.g_JET_7228.get(j_7825);;
                h_7827 = ((lo_7837 * J_7826[1]) * (0.86 + (0.3 * self.f_sm__1109_3(&self.g_G_7134.r().nb_.get(), ((j_7825 * 41) + 5), (t_7822 * 7.0)))));;
                if ((lo_7837 < 4.0) && (j_7825 < 4)) {
                    break 'c1;
                }
                q_7824 = 0;;
                'l2: while ((q_7824 as f64) < h_7827) {
                    y_7834 = (27 - q_7824);;
                    if (y_7834 < 0) {
                        break 'l2;
                    }
                    sl_7839 = (self.f_lean_1182_1(&k_7819, (q_7824 + 1)) - self.f_lean_1182_1(&k_7819, q_7824));;
                    w_7829 = ((0.8 + ((big_7838 * 5.2) * m::pow(((q_7824 as f64) / 27.0), 0.62))) + (sl_7839 * 0.5));;
                    cx_7828 = ((90.0 + self.f_lean_1182_1(&k_7819, q_7824)) + (J_7826[0] * w_7829));;
                    hw_7830 = ((m::pow((1.0 - ((q_7824 as f64) / h_7827)), 0.5) * (0.7 + (((0.35 + (big_7838 * 0.65)) * J_7826[2]) * (0.6 + ((1.5 * (q_7824 as f64)) / 27.0))))) + (sl_7839 * 0.45));;
                    if ((q_7824 as f64) > (h_7827 - 1.6)) {
                        hw_7830 = (0.5 + (sl_7839 * 0.4));;
                    }
                    x0_7831 = i64f(m::round((cx_7828 - hw_7830)));;
                    x1_7832 = i64f(m::round((cx_7828 + hw_7830)));;
                    x_7833 = x0_7831;;
                    'l3: while (x_7833 <= x1_7832) {
                        'c3: {
                            if ((x_7833 < 0) || (x_7833 >= 128)) {
                                break 'c3;
                            }
                            v_7835 = self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), (((((j_7825 * 37) as f64) + (((x_7833 as f64) - cx_7828) * 3.0)) + 90.0) - (if (sl_7839 > 0.7) { (T_7836 * 1.2) } else { 0.0 })), (((q_7824 * 3) as f64) - (T_7836 * 1.5)));;
                            if ((sl_7839 > 0.7) && (v_7835 < (0.26 + ((0.24 * (q_7824 as f64)) / h_7827)))) {
                                break 'c3;
                            }
                            self.f_bl3_618((((y_7834 * 128) + x_7833) * 3), &c_7823.clone().getf(self.f_clamp_2_0(((J_7826[3] + ((if (v_7835 > 0.6) { 1 } else { (if (v_7835 < 0.36) { (-1) } else { 0 }) }) as f64)) - ((if ((x_7833 == x1_7832) && (x1_7832 > (x0_7831 + 1))) { 1 } else { 0 }) as f64)), 0, 3)), 0.97);
                        }
                        x_7833 = x_7833 + 1;
                    }
                    q_7824 = q_7824 + 1;
                }
            }
            j_7825 = j_7825 + 1;
        }
    }

    fn f_geyser_1183(&self, k_7806: &R<S8>, s_7807: &R<S5>) {
        let mut A_7808: f64 = f64::NAN;
        let mut pale_7809: f64 = f64::NAN;
        let mut t_7810: f64 = f64::NAN;
        let mut c_7811: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        A_7808 = (28.0 * s_7807.er_.get());
        pale_7809 = ((0.5 * m::min(1.0, (self.g_P_7156.d[10].get() + self.g_P_7156.d[18].get()))) * (1.0 - self.g_P_7156.d[28].get()));
        t_7810 = k_7806.t_.get();
        c_7811 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&self.f_lit_1132_1(&self.f_C_1(&Arr::of(vec![164.0, 200.0, 240.0])), [0.85, 0.1, 0.35], f64::NAN), &self.f_C_1(&Arr::of(vec![92.0, 152.0, 212.0])), pale_7809), self.f_mix_4(&self.f_white_1133_0([0.88, 0.4, 0.55], f64::NAN), &self.f_C_1(&Arr::of(vec![140.0, 188.0, 236.0])), ((0.4 * (1.0 - self.g_P_7156.d[28].get())) + (pale_7809 * 0.4))), self.f_mix_4(&self.f_white_1133_0([0.96, 0.75, 0.78], 0.8), &self.f_C_1(&Arr::of(vec![196.0, 224.0, 248.0])), ((0.25 * (1.0 - self.g_P_7156.d[28].get())) + (pale_7809 * 0.6))), self.f_white_1133_0([1.0, 1.05, 1.05], 0.6)]);;
        if (self.g_P_7156.d[26].get() > 0.01) {
            c_7811 = c_7811.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut q_7812: Arr<f64> = b0_;         return self.f_mix_4(&q_7812, &Arr::<f64>::of(vec![255.0, 240.0, 255.0]), (self.g_P_7156.d[26].get() * 0.6));
 });;
        }
        if ((s_7807.er_.get() > 0.3) || ((s_7807.ey_.get() > 24.0) && (s_7807.ey_.get() < 30.0))) {
            self.f_shed_1185(&s_7807, t_7810, &c_7811);
        }
        if (A_7808 > 6.0) {
            self.f_spray_1187(A_7808, t_7810, &c_7811);
        }
        self.f_column_1186(&k_7806, &s_7807, A_7808, t_7810, &c_7811);
    }

    fn f_pines_1175(&self, k_7747: &R<S8>) {
        let mut c_7748: Arr<f64> = <Arr<f64>>::u();
        let mut f_7749: f64 = f64::NAN;
        let mut i_7750: f64 = f64::NAN;
        let mut j_7751: i64 = 0;
        let mut b_7752: f64 = f64::NAN;
        let mut u_7753: f64 = f64::NAN;
        let mut dx_7754: i64 = 0;
        let mut e_7755: [f64; 2] = <[f64; 2]>::u();
        let mut L_7756: i64 = 0;
        let mut x_7757: f64 = f64::NAN;
        let mut base_7759: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut c_2_10550: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        c_7748 = Arr::<f64>::of(vec![]);
        base_7759 = Arr::of([0.0, 1.0, 2.0, 3.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut i_7760: f64 = b0_;         return self.f_mix_4(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![44.0, 124.0, 108.0]), Arr::of(vec![60.0, 144.0, 116.0]), Arr::of(vec![84.0, 164.0, 124.0]), Arr::of(vec![116.0, 184.0, 140.0])])).getf(i_7760), &(Arr::<Arr<f64>>::of(vec![Arr::of(vec![80.0, 132.0, 120.0]), Arr::of(vec![100.0, 148.0, 128.0]), Arr::of(vec![124.0, 164.0, 140.0]), Arr::of(vec![152.0, 180.0, 152.0])])).getf(i_7760), (self.g_P_7156.d[6].get() * 0.6));
 });
        self.g_PINES_7215.clone().for_each(|b0_: R<S36>, b1_: i64| { let mut T_7761: R<S36> = b0_; let mut n_7762: i64 = b1_;         let mut snowy_7763: f64 = f64::NAN;
        f_7749 = ((self.g_P_7156.d[10].get() * ((T_7761.z_.get() * 1.35) - 0.05)) + (self.g_P_7156.d[11].get() * 0.4));;
        c_2_10550 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&self.f_lit_1132_1(&base_7759.get(0), [0.7, 0.05, 0.12], f64::NAN), &self.g_CUR_7158.r().get(5), f_7749), self.f_mix_4(&self.f_lit_1132_1(&base_7759.get(1), [0.85, 0.1, 0.2], f64::NAN), &self.g_CUR_7158.r().get(5), f_7749), self.f_mix_4(&self.f_lit_1132_1(&base_7759.get(2), [0.9, 0.2, 0.45], f64::NAN), &self.g_CUR_7158.r().get(5), f_7749), self.f_mix_4(&self.f_lit_1132_1(&base_7759.get(3), [1.0, (if (T_7761.x_.get() < 62.0) { 0.7 } else { 0.85 }), 0.85], f64::NAN), &self.g_CUR_7158.r().get(5), f_7749), self.f_mix_4(&self.f_lit_1132_2(self.g_MT_7128.at(10).d_.r().get(4), [0.9, 0.5, 0.75], f64::NAN), &self.g_CUR_7158.r().get(5), f_7749), self.f_mix_4(&self.f_lit_1132_1(&self.f_C_1(&Arr::of(vec![140.0, 108.0, 128.0])), [0.7, 0.2, 0.3], f64::NAN), &self.g_CUR_7158.r().get(5), f_7749)]);;
        b_7752 = (((self.g_P_7156.d[2].get() * (0.25 + (0.75 * self.f_gust_1121(&k_7747, T_7761.x_.get())))) * 5.0) + (m::sin(((k_7747.t_.get() * (1.0 + (self.g_P_7156.d[2].get() * 1.4))) + T_7761.n_.get())) * (0.22 + (self.g_P_7156.d[2].get() * 0.6))));;
        snowy_7763 = m::max(m::max(self.g_P_7156.d[18].get(), (self.g_P_7156.d[20].get() * 0.45)), (self.g_P_7156.d[19].get() * 0.3));
        j_7751 = 0;;
        'l1: while ((j_7751 as f64) < T_7761.h_.get()) {
            'c1: {
                u_7753 = ((j_7751 as f64) / T_7761.h_.get());;
                dx_7754 = i64f(m::round((b_7752 * m::pow(u_7753, 1.7))));;
                e_7755 = T_7761.r_.r().get(j_7751);;
                if (j_7751 < 4) {
                    self.f_px_20_1((T_7761.x_.get() + (dx_7754 as f64)), (T_7761.y_.get() - (j_7751 as f64)), &c_2_10550.get(5), f64::NAN);
                    break 'c1;
                }
                i_7750 = (-(e_7755[0]));;
                'l2: while (i_7750 <= e_7755[1]) {
                    x_7757 = ((T_7761.x_.get() + i_7750) + (dx_7754 as f64));;
                    L_7756 = (if ((i_7750 == (if (T_7761.x_.get() < 62.0) { e_7755[1] } else { (-(e_7755[0])) })) && tr(e_7755[0])) { 3 } else { (if (i_7750 < 0.0) { 2 } else { (if (i_7750 > (e_7755[1] * 0.4)) { 0 } else { 1 }) }) });;
                    if (((i32i(j_7751) & i32i(1)) == 0) && (L_7756 > 0)) {
                        L_7756 = L_7756 - 1;
                    }
                    if (((snowy_7763 > 0.05) && (snowy_7763 > (0.15 + (0.7 * self.f_hsh_615_0(((T_7761.n_.get() * 31.0) + ((j_7751 as f64) * 2.7))))))) && (((((i32i(j_7751) & i32i(1)) == 0) && (i_7750 < e_7755[1])) || (i_7750 == (-(e_7755[0])))) || ((j_7751 as f64) > (T_7761.h_.get() - 3.0)))) {
                        L_7756 = 4;;
                    }
                    self.f_px_20_1(x_7757, (T_7761.y_.get() - (j_7751 as f64)), &c_2_10550.get(L_7756), f64::NAN);
                    i_7750 = i_7750 + 1.0;
                }
            }
            j_7751 = j_7751 + 1;
        }
 });
    }

    fn f_mudpot_1179(&self, k_7778: &R<S8>) {
        let mut i_7779: i64 = 0;
        let mut q_7780: [f64; 4] = <[f64; 4]>::u();
        let mut u_7781: f64 = f64::NAN;
        let mut c_7782: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_7783: f64 = f64::NAN;
        let mut y_7784: f64 = f64::NAN;
        let mut w_7785: i64 = 0;
        let mut v_7786: i64 = 0;
        let mut w_2_10577: f64 = f64::NAN;
        let mut w_3_10578: i64 = 0;
        let mut v_2_10580: i64 = 0;
        let mut v_3_10581: f64 = f64::NAN;
        c_7782 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&self.f_lit_1132_1(&self.f_C_1(&Arr::of(vec![117.0, 112.0, 154.0])), [0.8, 0.2, 0.3], f64::NAN), &self.g_CUR_7158.r().get(5), (self.g_P_7156.d[10].get() * 0.5)), self.f_mix_4(&self.f_lit_1132_1(&self.f_C_1(&Arr::of(vec![170.0, 160.0, 186.0])), [0.9, 0.4, 0.5], f64::NAN), &self.g_CUR_7158.r().get(5), (self.g_P_7156.d[10].get() * 0.5)), self.f_mix_4(&self.f_lit_1132_1(&self.f_C_1(&Arr::of(vec![228.0, 220.0, 228.0])), [1.0, 0.9, 0.9], f64::NAN), &self.g_CUR_7158.r().get(5), (self.g_P_7156.d[10].get() * 0.5))]);
        i_7779 = 0;;
        'l1: while (i_7779 < 3) {
            q_7780 = self.g_BUB_7223.get(i_7779);;
            u_7781 = self.f_m1_619(((k_7778.t_.get() / q_7780[2]) + q_7780[3]), 1);;
            x_7783 = q_7780[0];;
            y_7784 = q_7780[1];;
            if (u_7781 < 0.45) {
                w_7785 = i64f(m::floor(((u_7781 / 0.45) * 2.99)));;
                v_7786 = (-w_7785);;
                'l2: while (v_7786 <= w_7785) {
                    self.f_px_20_1((x_7783 + (v_7786 as f64)), y_7784, &c_7782.get(1), f64::NAN);
                    v_7786 = v_7786 + 1;
                }
                if (w_7785 != 0) {
                    v_2_10580 = (1 - w_7785);;
                    'l3: while (v_2_10580 < w_7785) {
                        self.f_px_20_1((x_7783 + (v_2_10580 as f64)), (y_7784 - 1.0), &c_7782.get(2), f64::NAN);
                        v_2_10580 = v_2_10580 + 1;
                    }
                }
                if (w_7785 == 2) {
                    self.f_px_20_1((x_7783 + 1.0), y_7784, &c_7782.get(0), f64::NAN);
                }
            } else {
                if (u_7781 < 0.75) {
                    v_3_10581 = ((u_7781 - 0.45) / 0.3);;
                    w_2_10577 = (2.0 + (v_3_10581 * 3.0));;
                    self.f_px_20_1((x_7783 - w_2_10577), y_7784, &c_7782.get(2), (1.0 - v_3_10581));
                    self.f_px_20_1((x_7783 + w_2_10577), y_7784, &c_7782.get(2), (1.0 - v_3_10581));
                    w_3_10578 = (-1);;
                    'l4: while (w_3_10578 < 2) {
                        self.f_px_20_1((x_7783 + (w_3_10578 as f64)), y_7784, &c_7782.get(0), (1.0 - v_3_10581));
                        w_3_10578 = w_3_10578 + 1;
                    }
                    if (v_3_10581 < 0.9) {
                        self.f_px_20_1(((x_7783 - 1.0) - (v_3_10581 * 3.0)), ((y_7784 - 1.0) - (m::sin((v_3_10581 * 3.141592653589793)) * 5.0)), &c_7782.get(1), f64::NAN);
                        self.f_px_20_1(((x_7783 + 1.0) + (v_3_10581 * 2.0)), ((y_7784 - 1.0) - (m::sin((v_3_10581 * 3.141592653589793)) * 7.0)), &c_7782.get(2), f64::NAN);
                        self.f_px_20_1((x_7783 + v_3_10581), ((y_7784 - 1.0) - (m::sin((v_3_10581 * 3.141592653589793)) * 4.0)), &c_7782.get(1), f64::NAN);
                    }
                }
            }
            i_7779 = i_7779 + 1;
        }
    }

    fn f_psteam_1193(&self, k_7894: &R<S8>, s_7895: &R<S5>, T_7896: &Arr<Arr<f64>>) {
        let mut S_7897: f64 = f64::NAN;
        let mut bl_7898: f64 = f64::NAN;
        let mut reach_7899: f64 = f64::NAN;
        let mut cold_7900: f64 = f64::NAN;
        S_7897 = self.g_P_7156.d[1].get();
        bl_7898 = m::min(1.1, self.g_P_7156.d[2].get());
        reach_7899 = (8.0 + (17.0 * S_7897));
        cold_7900 = self.g_P_7156.d[18].get();
        self.f_steam__1188(&k_7894, &s_7895, 2, i64f(m::round((104.0 + (bl_7898 * 14.0)))), i64f(m::round((43.0 - reach_7899))), 50.0, &{ let bl_7898 = bl_7898.clone(); let cold_7900 = cold_7900.clone(); let reach_7899 = reach_7899.clone(); let S_7897 = S_7897.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut x_7901: f64 = a0_; let mut y_7902: f64 = a1_;         let mut X_7903: f64 = f64::NAN;
        let mut u_7904: f64 = f64::NAN;
        let mut e_7905: f64 = f64::NAN;
        let mut b_7906: f64 = f64::NAN;
        let mut q_7907: f64 = f64::NAN;
        X_7903 = (x_7901 - ((bl_7898 * m::max(0.0, (42.0 - y_7902))) * 1.5));
        u_7904 = ((X_7903 - 54.0) / (40.0 + (6.0 * cold_7900)));
        e_7905 = (1.0 - (u_7904 * u_7904));
        if (e_7905 <= 0.0) {
            return 0.0;
        }
        b_7906 = (47.0 - ((5.0 * u_7904) * u_7904));;
        if (y_7902 > b_7906) {
            return 0.0;
        }
        q_7907 = ((b_7906 - y_7902) / reach_7899);;
        if (q_7907 > 1.0) {
            return 0.0;
        }
        return ((((0.36 + (0.34 * S_7897)) * m::sqrt(m::sqrt(e_7905))) * m::min(1.0, (((b_7906 - y_7902) * 0.14) + 0.2))) * (1.0 - ((q_7907 * q_7907) * 0.7)));
 } }); FnV::of(r_) }, &T_7896, (0.3 + (0.4 * m::min(1.0, S_7897))), 0.9, 60);
    }

    fn f_px_20_2(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8055: i64 = 0;
        let mut y_2_8056: i64 = 0;
        let mut c_2_8057: Arr<f64> = <Arr<f64>>::u();
        x_2_8055 = i64f(m::floor(x_367));;
        y_2_8056 = y_368;;
        if (((((x_2_8055 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8055 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8056 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8056 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8057 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8056 * 128) + x_2_8055) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8057.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8057.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8057.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8057.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8057.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8057.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_lipfall_1180(&self, k_7787: &R<S8>, s_7788: &R<S5>, T_7789: &Arr<Arr<f64>>) {
        let mut p_7790: f64 = f64::NAN;
        let mut c_7791: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut y0_7792: i64 = 0;
        let mut i_7793: i64 = 0;
        let mut u_7794: f64 = f64::NAN;
        let mut x_7795: i64 = 0;
        let mut y_7796: f64 = f64::NAN;
        let mut d_7797: f64 = f64::NAN;
        let mut v_7798: f64 = f64::NAN;
        let mut i_2_10583: i64 = 0;
        let mut i_3_10584: i64 = 0;
        let mut x_3_10586: f64 = f64::NAN;
        let mut u_3_10588: f64 = f64::NAN;
        let mut u_4_10589: f64 = f64::NAN;
        let mut y_3_10591: i64 = 0;
        let mut y_4_10592: i64 = 0;
        p_7790 = s_7788.bt_.get();
        if ((p_7790 < 24.0) || (p_7790 > 40.0)) {
            return;
        }
        c_7791 = Arr::<Arr<f64>>::of(vec![self.f_lit_1132_2(self.g_MT_7128.at(4).d_.r().get(4), [1.0, 0.8, 0.9], f64::NAN), self.f_lit_1132_2(self.g_MT_7128.at(4).d_.r().get(1), [0.9, 0.3, 0.4], f64::NAN), self.f_white_1133_0([1.0, 1.0, 0.95], f64::NAN)]);;
        y0_7792 = i64f(m::round(s_7788.by_.get()));;
        if (p_7790 < 26.0) {
            i_7793 = 0;;
            'l1: while (i_7793 < i64f(m::floor(((p_7790 - 24.0) * 4.0)))) {
                x_7795 = ((80 - 5) + ((i_7793 * 3) % 11));;
                self.f_px_20_0(x_7795, y0_7792, &c_7791.get(1), f64::NAN);
                if ((i32i(i_7793) & i32i(1)) != 0) {
                    self.f_px_20_0(x_7795, (y0_7792 + 1), &c_7791.get(1), f64::NAN);
                }
                i_7793 = i_7793 + 1;
            }
            return;
        }
        d_7797 = (p_7790 - 26.0);;
        i_2_10583 = 0;;
        'l2: while (i_2_10583 < 4) {
            'c2: {
                u_7794 = (d_7797 - ((i_2_10583 as f64) * 0.12));;
                if ((u_7794 < 0.0) || (u_7794 > 1.3)) {
                    break 'c2;
                }
                x_3_10586 = ((((80 - 5) + (i_2_10583 * 3)) as f64) + ((((i_2_10583 as f64) - 1.5) * u_7794) * 2.0));;
                y_7796 = ((y0_7792 as f64) + ((22.0 * u_7794) * u_7794));;
                if (y_7796 > 63.0) {
                    break 'c2;
                }
                self.f_px_20_1(x_3_10586, y_7796, &c_7791.get(0), f64::NAN);
                self.f_px_20_1((x_3_10586 + 1.0), y_7796, &c_7791.get(0), f64::NAN);
                self.f_px_20_1(x_3_10586, (y_7796 + 1.0), &c_7791.get(1), f64::NAN);
                self.f_px_20_1((x_3_10586 + 1.0), (y_7796 + 1.0), &c_7791.get(1), f64::NAN);
            }
            i_2_10583 = i_2_10583 + 1;
        }
        v_7798 = (m::min(1.0, d_7797) * (1.0 - self.f_smooth01_150_1(p_7790, 31, 36)));;
        i_3_10584 = (-7);;
        'l3: while (i_3_10584 < 8) {
            u_3_10588 = ((self.f_sm__1109_3(&self.g_G_7134.r().nb_.get(), ((i_3_10584 * 23) + 60), (k_7787.t_.get() * 9.0)) - 0.36) - ((i_3_10584.abs() as f64) * 0.018));;
            y_3_10591 = 0;;
            'l4: while ((y_3_10591 as f64) < ((u_3_10588 * 11.0) * v_7798)) {
                self.f_px_20_0(((80 + 1) + i_3_10584), ((y0_7792 + 5) - y_3_10591), &c_7791.get(2), 0.8);
                y_3_10591 = y_3_10591 + 1;
            }
            u_4_10589 = ((self.f_sm__1109_3(&self.g_G_7134.r().nb_.get(), ((i_3_10584 * 19) + 130), (k_7787.t_.get() * 7.0)) - 0.4) - ((i_3_10584.abs() as f64) * 0.012));;
            y_4_10592 = 0;;
            'l5: while ((y_4_10592 as f64) < ((u_4_10589 * 11.0) * v_7798)) {
                self.f_px_20_2((((80 + 3) as f64) + ((i_3_10584 as f64) * 1.3)), ((y0_7792 + 10) - y_4_10592), &c_7791.get(2), 0.75);
                y_4_10592 = y_4_10592 + 1;
            }
            i_3_10584 = i_3_10584 + 1;
        }
        if (v_7798 > 0.02) {
            self.f_steam__1188(&k_7787, &s_7788, (80 - 12), i64f(m::ceil((((80 + 16) as f64) + (self.g_P_7156.d[2].get() * 12.0)))), (y0_7792 - 16), ((y0_7792 + 5) as f64), &{ let y0_7792 = y0_7792.clone(); let v_7798 = v_7798.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut x_7799: f64 = a0_; let mut y_7800: f64 = a1_;         let mut q_7801: f64 = f64::NAN;
        let mut u_7802: f64 = f64::NAN;
        let mut u_2_10593: f64 = f64::NAN;
        q_7801 = (((y0_7792 + 5) as f64) - y_7800);
        u_7802 = (((((x_7799 - 80.0) - 1.0) - (q_7801 * 0.2)) - ((w_.g_P_7156.d[2].get() * q_7801) * 0.9)) / (5.0 + (q_7801 * 0.35)));
        u_2_10593 = (1.0 - (u_7802 * u_7802));;
        return (if (u_2_10593 <= 0.0) { 0.0 } else { ((v_7798 * (0.82 - ((0.4 * q_7801) / 20.0))) * (0.5 + (0.5 * u_2_10593))) });
 } }); FnV::of(r_) }, &T_7789, 0.8, 1.0, 30);
        }
    }

    fn f_rime_1174(&self, k_7738: &R<S8>) {
        let mut T_7739: R<S35> = <R<S35>>::u();
        let mut i_7740: i64 = 0;
        let mut q_7741: [f64; 4] = <[f64; 4]>::u();
        let mut h_7742: f64 = f64::NAN;
        let mut n_7743: i64 = 0;
        let mut a_7744: f64 = f64::NAN;
        let mut c_7745: Arr<f64> = <Arr<f64>>::u();
        let mut y_7746: i64 = 0;
        let mut h_3_10547: f64 = f64::NAN;
        T_7739 = self.g_DEAD_7216.get(2);
        a_7744 = m::max(self.g_P_7156.d[20].get(), (self.g_P_7156.d[18].get() * 0.8));
        if (a_7744 < 0.3) {
            return;
        }
        c_7745 = self.f_lit_1132_2(self.g_MT_7128.at(12).d_.r().get(4), [0.95, 0.8, 0.9], f64::NAN);;
        i_7740 = 0;;
        'l1: while (i_7740 < T_7739.p_.r().len()) {
            'c1: {
                q_7741 = T_7739.p_.r().get(i_7740);;
                if (((q_7741[2] != 2.0) || (q_7741[1] > 50.0)) || (q_7741[1] < 33.0)) {
                    break 'c1;
                }
                h_7742 = self.f_hsh_615_0(((q_7741[0] * 7.7) + 2.0));;
                if ((h_7742 < 0.6) || ((self.g_G_7134.r().un_.get()).some() && tr(self.g_G_7134.r().un_.r().getf(((q_7741[1] * 128.0) + q_7741[0]))))) {
                    break 'c1;
                }
                n_7743 = i64f(m::floor((((h_7742 - 0.5) * 7.0) * a_7744)));;
                y_7746 = 1;;
                'l2: while (y_7746 <= n_7743) {
                    self.f_px_20_1(q_7741[0], (q_7741[1] + (y_7746 as f64)), &c_7745, 0.9);
                    y_7746 = y_7746 + 1;
                }
                if (self.g_P_7156.d[20].get() > 0.3) {
                    h_3_10547 = self.f_m1_619(((k_7738.t_.get() * 0.55) + (h_7742 * 9.0)), 1);;
                    if (h_3_10547 > 0.4) {
                        self.f_px_20_1(q_7741[0], (((q_7741[1] + (n_7743 as f64)) + 1.0) + (m::sq(((h_3_10547 - 0.4) / 0.6)) * ((58.0 - q_7741[1]) - (n_7743 as f64)))), &c_7745, 0.9);
                    }
                }
            }
            i_7740 = i_7740 + 1;
        }
    }

    fn f_lit_1132_3(&self, c_7388: [f64; 3], L_7389: f64, bo_7390: f64) -> [f64; 3] {
        let mut r_7391: [f64; 3] = <[f64; 3]>::u();
        let mut i_7392: i64 = 0;
        let mut j_7393: i64 = 0;
        let mut m_7394: f64 = f64::NAN;
        let mut w_7395: f64 = f64::NAN;
        let mut l_7396: f64 = f64::NAN;
        let mut u_7397: f64 = f64::NAN;
        let mut q_7398: f64 = f64::NAN;
        let mut j_3_10420: i64 = 0;
        r_7391 = [1e-7, 1e-7, 1e-7];
        m_7394 = (((c_7388[0] * 0.3) + (c_7388[1] * 0.55)) + (c_7388[2] * 0.15));
        i_7392 = 0;;
        'l1: while (i_7392 < 3) {
            'c1: {
                w_7395 = self.g_HWT_7159.r().get(i_7392);;
                if (w_7395 < 0.001) {
                    break 'c1;
                }
                l_7396 = L_7389;;
                q_7398 = (if (i_7392 != 0) { 0.74 } else { 0.97 });;
                j_7393 = 0;;
                'l2: while (j_7393 < 3) {
                    u_7397 = ((vg(&c_7388, j_7393) * q_7398) + (m_7394 * (1.0 - q_7398)));;
                    { let t0 = j_7393; let t1 = vg(&r_7391, t0); let t2 = (t1 + (((w_7395 * u_7397) * (((self.g_SK_7157.r().at(i_7392).at(3).get(j_7393) * (1.0 - l_7396)) * (if (i_7392 != 0) { { let t3 = bo_7390; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7157.r().at(i_7392).at(4).get(j_7393) * l_7396))) / 255.0)); r_7391[t0 as usize] = t2;  };
                    j_7393 = j_7393 + 1;
                }
            }
            i_7392 = i_7392 + 1;
        }
        j_3_10420 = 0;;
        'l3: while (j_3_10420 < 3) {
            r_7391[j_3_10420 as usize] = m::min(255.0, vg(&r_7391, j_3_10420));;
            j_3_10420 = j_3_10420 + 1;
        }
        return r_7391;
    }

    fn f_white_1133_1(&self, L_7399: f64, lean_7400: f64) -> Arr<f64> {
        let mut c_7401: [f64; 3] = <[f64; 3]>::u();
        let mut m_7402: f64 = f64::NAN;
        let mut l_7403: f64 = f64::NAN;
        c_7401 = self.f_lit_1132_3([255.0, 255.0, 255.0], L_7399, f64::NAN);
        m_7402 = m::max(m::max(c_7401[0], c_7401[1]), c_7401[2]);
        l_7403 = (if lean_7400.is_nan() { 0.6 } else { lean_7400 });
        return Arr::<f64>::of(vec![(m_7402 + ((c_7401[0] - m_7402) * l_7403)), (m_7402 + ((c_7401[1] - m_7402) * l_7403)), (m_7402 + ((c_7401[2] - m_7402) * l_7403))]);
    }

    fn f_rain__1200(&self, k_7930: &R<S8>, s_7931: &R<S5>) {
        let mut i_7932: i64 = 0;
        let mut q_7933: R<S14> = <R<S14>>::u();
        let mut j_7934: i64 = 0;
        let mut a_7935: f64 = f64::NAN;
        let mut dt_7936: f64 = f64::NAN;
        let mut R_7937: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut c_7938: Arr<f64> = <Arr<f64>>::u();
        let mut n_7939: f64 = f64::NAN;
        let mut sl_7940: f64 = f64::NAN;
        let mut Lh_7941: i64 = 0;
        let mut x_7942: i64 = 0;
        let mut y_7943: i64 = 0;
        let mut g_7944: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut X_7945: f64 = f64::NAN;
        let mut Y_7946: f64 = f64::NAN;
        let mut rn_7947: f64 = f64::NAN;
        let mut i_3_10627: i64 = 0;
        let mut i_4_10628: i64 = 0;
        let mut q_3_10630: Arr<f64> = <Arr<f64>>::u();
        let mut a_3_10632: i64 = 0;
        let mut j_3_10635: i64 = 0;
        dt_7936 = k_7930.dt_.get();
        R_7937 = { let t0 = s_7931.rn_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S14>>::of(vec![]); s_7931.rn_.set(t1.clone()); t1 } } };
        c_7938 = self.f_mix_4(&self.f_white_1133_1(0.95, f64::NAN), &Arr::of(vec![220.0, 232.0, 255.0]), 0.35);;
        rn_7947 = self.f_clamp_2_0(((self.g_P_7156.d[14].get() - 0.1) * 1.12), 0, 1);
        if !(R_7937.len() != 0) {
            i_7932 = 0;;
            'l1: while (i_7932 < 130) {
                let _ = R_7937.clone().push({ let t2: f64 = ((self.f_hsh_615_0(((i_7932 as f64) * 3.3)) * 150.0) - 20.0); let t3: f64 = (self.f_hsh_615_0(((i_7932 as f64) * 5.1)) * 70.0); let t4: f64 = (30.0 + (self.f_hsh_615_0(((i_7932 as f64) * 9.7)) * 34.0)); let t5: bool = (self.f_hsh_615_0(((i_7932 as f64) * 1.9)) < rn_7947); let t6: f64 = self.f_hsh_615_0(((i_7932 as f64) * 1.9)); let t7: f64 = ((i_7932 % 3) as f64); R::new(S14 { x_: Cell::new(t2), y_: Cell::new(t3), g_: Cell::new(t4), on_: Cell::new(t5), r_: Cell::new(t6), d_: Cell::new(t7) }) });
                i_7932 = i_7932 + 1;
            }
        }
        g_7944 = { let t8 = s_7931.rg_.get(); if t8.some() { t8 } else { {  let t9 = Arr::<Arr<f64>>::of(vec![]); s_7931.rg_.set(t9.clone()); t9 } } };;
        sl_7940 = (m::min(0.85, (self.g_P_7156.d[2].get() * 0.62)) + 0.04);;
        i_3_10627 = 0;;
        'l2: while (i_3_10627 < 130) {
            'c2: {
                q_7933 = R_7937.get(i_3_10627);;
                a_7935 = (((if tr(q_7933.d_.get()) { 58 } else { 44 }) as f64) * (0.9 + (q_7933.r_.get() * 0.2)));;
                {  let t10 = q_7933.y_.get(); let t11 = (t10 + (a_7935 * dt_7936)); q_7933.y_.set(t11);  };
                {  let t12 = q_7933.x_.get(); let t13 = (t12 + ((a_7935 * sl_7940) * dt_7936)); q_7933.x_.set(t13);  };
                if (q_7933.y_.get() > q_7933.g_.get()) {
                    if ((q_7933.on_.get() && (q_7933.x_.get() > 0.0)) && (q_7933.x_.get() < 128.0)) {
                        let _ = g_7944.push(Arr::<f64>::of(vec![(i64f(m::floor(q_7933.x_.get())) as f64), (i64f(m::floor(q_7933.g_.get())) as f64), 0.0]));
                    }
                    q_7933.y_.set((-4.0 - (self.rng.next() * 14.0)));;
                    q_7933.x_.set(((self.rng.next() * (128.0 + ((34.0 * sl_7940) * 2.0))) - (60.0 * sl_7940)));;
                    q_7933.g_.set((29.0 + (self.rng.next() * 35.0)));;
                    q_7933.on_.set((self.rng.next() < rn_7947));;
                }
                if !q_7933.on_.get() {
                    break 'c2;
                }
                Lh_7941 = i64f(m::round((((if tr(q_7933.d_.get()) { 4 } else { 2 }) as f64) + (self.g_P_7156.d[9].get() * 4.0))));;
                j_7934 = 0;;
                'l3: while (j_7934 < Lh_7941) {
                    x_7942 = i64f(m::floor((q_7933.x_.get() - ((j_7934 as f64) * sl_7940))));;
                    y_7943 = i64f(m::floor((q_7933.y_.get() - (j_7934 as f64))));;
                    if ((((x_7942 >= 0) && (x_7942 < 128)) && (y_7943 >= 0)) && (y_7943 < 64)) {
                        self.f_bl3_618((((y_7943 * 128) + x_7942) * 3), &c_7938, ((if tr(q_7933.d_.get()) { 0.6 } else { 0.34 }) * (1.0 - (((j_7934 as f64) / (Lh_7941 as f64)) * 0.6))));
                    }
                    j_7934 = j_7934 + 1;
                }
            }
            i_3_10627 = i_3_10627 + 1;
        }
        if (g_7944.len() > 40) {
            let _ = g_7944.splice(0.0, ((g_7944.len() - 40) as f64), vec![]);
        }
        i_4_10628 = (g_7944.len() - 1);;
        'l4: while (i_4_10628 >= 0) {
            'c4: {
                q_3_10630 = g_7944.get(i_4_10628);;
                {  let t14 = q_3_10630.get(2); let t15 = (t14 + (dt_7936 * 1.5)); q_3_10630.set(2, t15);  };
                if (q_3_10630.get(2) >= 1.0) {
                    let _ = g_7944.splice((i_4_10628 as f64), 1.0, vec![]);
                    break 'c4;
                }
                n_7939 = ((q_3_10630.get(1) * 128.0) + q_3_10630.get(0));;
                if (self.g_G_7134.r().pool_.r().getif(n_7939) != 0) {
                    a_3_10632 = (1 + i64f(m::floor((q_3_10630.get(2) * 3.0))));;
                    Y_7946 = (0.8 * (1.0 - q_3_10630.get(2)));;
                    if (q_3_10630.get(2) < 0.25) {
                        self.f_px_20_1(q_3_10630.get(0), q_3_10630.get(1), &c_7938, 0.95);
                        self.f_px_20_1(q_3_10630.get(0), (q_3_10630.get(1) - 1.0), &c_7938, 0.7);
                    }
                    Arr::of([-1.0, 1.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut d_7948: f64 = b0_;         X_7945 = (q_3_10630.get(0) + (d_7948 * (a_3_10632 as f64)));;
        if (((X_7945 >= 0.0) && (X_7945 < 128.0)) && (self.g_G_7134.r().pool_.r().getif(((q_3_10630.get(1) * 128.0) + X_7945)) != 0)) {
            self.f_px_20_1(X_7945, q_3_10630.get(1), &c_7938, Y_7946);
        }
 });
                    if (a_3_10632 > 1) {
                        j_3_10635 = (1 - a_3_10632);;
                        'l5: while (j_3_10635 < a_3_10632) {
                            if (self.g_G_7134.r().pool_.r().getif(((((q_3_10630.get(1) - 1.0) * 128.0) + q_3_10630.get(0)) + (j_3_10635 as f64))) != 0) {
                                self.f_px_20_1((q_3_10630.get(0) + (j_3_10635 as f64)), (q_3_10630.get(1) - 1.0), &c_7938, (Y_7946 * 0.55));
                            }
                            j_3_10635 = j_3_10635 + 1;
                        }
                    }
                } else {
                    if (((q_3_10630.get(2) < 0.45) && (q_3_10630.get(1) > 40.0)) && ((q_3_10630.get(0) > 52.0) || ((i32f(q_3_10630.get(0)) & i32i(1)) != 0))) {
                        self.f_px_20_1((q_3_10630.get(0) - 1.0), (q_3_10630.get(1) - 1.0), &c_7938, 0.6);
                        self.f_px_20_1((q_3_10630.get(0) + 1.0), (q_3_10630.get(1) - 1.0), &c_7938, 0.6);
                    }
                }
            }
            i_4_10628 = i_4_10628 - 1;
        }
    }

    fn f_flakes_1202(&self, k_7949: &R<S8>, s_7950: &R<S5>) {
        let mut i_7951: i64 = 0;
        let mut q_7952: R<S15> = <R<S15>>::u();
        let mut dt_7953: f64 = f64::NAN;
        let mut t_7954: f64 = f64::NAN;
        let mut n_7955: f64 = f64::NAN;
        let mut x_7956: i64 = 0;
        let mut y_7957: i64 = 0;
        let mut st_7958: f64 = f64::NAN;
        let mut fk_7959: f64 = f64::NAN;
        let mut F_7960: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut wc_7961: Arr<f64> = <Arr<f64>>::u();
        let mut sc__7962: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_10642: i64 = 0;
        let mut x_2_10644: f64 = f64::NAN;
        let mut y_2_10646: f64 = f64::NAN;
        dt_7953 = k_7949.dt_.get();
        t_7954 = k_7949.t_.get();
        st_7958 = self.f_clamp_2_0(((self.g_P_7156.d[16].get() - 0.25) * 1.35), 0, 1);
        fk_7959 = self.f_clamp_2_0(((self.g_P_7156.d[17].get() - 0.25) * 1.35), 0, 1);
        F_7960 = { let t0 = s_7950.fk_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S15>>::of(vec![]); s_7950.fk_.set(t1.clone()); t1 } } };
        wc_7961 = self.f_mix_4(&self.f_white_1133_1(0.95, f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        sc__7962 = self.f_mix_4(&wc_7961, &self.g_CUR_7158.r().get(5), 0.15);
        if !(F_7960.len() != 0) {
            i_7951 = 0;;
            'l1: while (i_7951 < 90) {
                let _ = F_7960.clone().push({ let t2: f64 = (self.f_hsh_615_0(((i_7951 as f64) * 4.1)) * 128.0); let t3: f64 = (self.f_hsh_615_0(((i_7951 as f64) * 6.3)) * 64.0); let t4: f64 = ((if (self.f_hsh_615_0(((i_7951 as f64) * 2.3)) < fk_7959) { 1 } else { (if ((i_7951 < 64) && (self.f_hsh_615_0(((i_7951 as f64) * 2.3)) < st_7958)) { 2 } else { 0 }) }) as f64); let t5: f64 = (6.0 + (self.f_hsh_615_1(i_7951) * 5.0)); let t6: bool = ((i_7951 % 3) == 0); R::new(S15 { x_: Cell::new(t2), y_: Cell::new(t3), on_: Cell::new(t4), v_: Cell::new(t5), b_: Cell::new(t6) }) });
                i_7951 = i_7951 + 1;
            }
        }
        i_3_10642 = 0;;
        'l2: while (i_3_10642 < 90) {
            'c2: {
                q_7952 = F_7960.get(i_3_10642);;
                {  let t7 = q_7952.y_.get(); let t8 = (t7 + (dt_7953 * (if (q_7952.on_.get() == 2.0) { 30.0 } else { q_7952.v_.get() }))); q_7952.y_.set(t8);  };
                {  let t9 = q_7952.x_.get(); let t10 = (t9 + ((dt_7953 * (1.0 + (self.g_P_7156.d[2].get() * 26.0))) * ((if (q_7952.on_.get() == 2.0) { 3 } else { 1 }) as f64))); q_7952.x_.set(t10);  };
                x_7956 = i64f(m::floor(self.f_clamp_2_0(q_7952.x_.get(), 0, 127)));;
                y_7957 = i64f(m::floor(self.f_clamp_2_0(q_7952.y_.get(), 0, 63)));;
                if ((q_7952.y_.get() > (if q_7952.b_.get() { 63.0 } else { (50.0 + (13.0 * self.f_hsh_615_1((i_3_10642 * 8)))) })) || ((((q_7952.y_.get() > 0.0) && (self.g_G_7134.r().pool_.r().geti(((y_7957 * 128) + x_7956)) != 0)) && (q_7952.on_.get() == 1.0)) && (self.f_hsh_615_1(((i_3_10642 * 3) + i64f(m::floor(q_7952.y_.get())))) > 0.8))) {
                    q_7952.y_.set((-2.0 - (self.rng.next() * 8.0)));;
                    q_7952.x_.set(((self.rng.next() * 134.0) - 5.0));;
                    n_7955 = self.rng.next();;
                    q_7952.on_.set(((if (n_7955 < fk_7959) { 1 } else { (if ((i_3_10642 < 64) && (self.rng.next() < st_7958)) { 2 } else { 0 }) }) as f64));;
                }
                if !tr(q_7952.on_.get()) {
                    break 'c2;
                }
                x_2_10644 = (q_7952.x_.get() + (if (q_7952.on_.get() == 1.0) { (m::sin(((t_7954 * 0.8) + (i_3_10642 as f64))) * 2.0) } else { 0.0 }));;
                y_2_10646 = q_7952.y_.get();;
                if (q_7952.on_.get() == 2.0) {
                    self.f_px_20_1(x_2_10644, y_2_10646, &sc__7962, 0.9);
                    self.f_px_20_1(x_2_10644, (y_2_10646 - 1.0), &sc__7962, 0.6);
                    if q_7952.b_.get() {
                        self.f_px_20_1((x_2_10644 + 1.0), y_2_10646, &sc__7962, 0.8);
                        self.f_px_20_1(x_2_10644, (y_2_10646 - 2.0), &sc__7962, 0.35);
                    }
                } else {
                    self.f_px_20_1(x_2_10644, y_2_10646, &wc_7961, 0.95);
                    if q_7952.b_.get() {
                        self.f_px_20_1((x_2_10644 + 1.0), y_2_10646, &wc_7961, 0.8);
                        self.f_px_20_1(x_2_10644, (y_2_10646 + 1.0), &wc_7961, 0.8);
                        self.f_px_20_1((x_2_10644 + 1.0), (y_2_10646 + 1.0), &wc_7961, 0.6);
                    }
                }
            }
            i_3_10642 = i_3_10642 + 1;
        }
    }

    fn f_px_20_3(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8055: i64 = 0;
        let mut y_2_8056: i64 = 0;
        let mut c_2_8057: Arr<f64> = <Arr<f64>>::u();
        x_2_8055 = i64f(m::floor(x_367));;
        y_2_8056 = i64f(m::floor(y_368));;
        if (((((x_2_8055 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8055 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8056 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8056 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8057 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8056 * 128) + x_2_8055) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_8057.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8057.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8057.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8057.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8057.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8057.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_hail__1203(&self, k_7963: &R<S8>, s_7964: &R<S5>) {
        let mut i_7965: i64 = 0;
        let mut q_7966: R<S16> = <R<S16>>::u();
        let mut dt_7967: f64 = f64::NAN;
        let mut n_7968: i64 = 0;
        let mut x_7969: i64 = 0;
        let mut g_7970: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wc_7971: Arr<f64> = <Arr<f64>>::u();
        let mut hl_7972: f64 = f64::NAN;
        let mut Q_7973: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut i_3_10650: i64 = 0;
        dt_7967 = k_7963.dt_.get();
        g_7970 = { let t0 = s_7964.rg_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<Arr<f64>>::of(vec![]); s_7964.rg_.set(t1.clone()); t1 } } };
        wc_7971 = self.f_mix_4(&self.f_white_1133_1(0.95, f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        hl_7972 = self.f_clamp_2_0(((self.g_P_7156.d[15].get() - 0.25) * 1.35), 0, 1);
        Q_7973 = { let t2 = s_7964.hb_.get(); if t2.some() { t2 } else { {  let t3 = Arr::<R<S16>>::of(vec![]); s_7964.hb_.set(t3.clone()); t3 } } };
        if !(Q_7973.len() != 0) {
            i_7965 = 0;;
            'l1: while (i_7965 < 42) {
                let _ = Q_7973.clone().push({ let t4: f64 = (self.f_hsh_615_0(((i_7965 as f64) * 4.7)) * 128.0); let t5: f64 = ((self.f_hsh_615_0(((i_7965 as f64) * 5.9)) * 60.0) - 4.0); let t6: f64 = 0.0; let t7: f64 = 58.0; let t8: f64 = 0.0; let t9: bool = (self.f_hsh_615_0(((i_7965 as f64) * 3.9)) < hl_7972); R::new(S16 { x_: Cell::new(t4), y_: Cell::new(t5), g_: Cell::new(t6), v_: Cell::new(t7), b_: Cell::new(t8), on_: Cell::new(t9), k_: Cell::new(f64::NAN) }) });
                i_7965 = i_7965 + 1;
            }
        }
        i_3_10650 = 0;;
        'l2: while (i_3_10650 < 42) {
            'c2: {
                q_7966 = Q_7973.get(i_3_10650);;
                if !tr(q_7966.g_.get()) {
                    {  let t10 = (27.0 + (self.f_hsh_615_0((((i_3_10650 as f64) * 8.1) + q_7966.x_.get())) * 35.0)); q_7966.g_.set(t10); };
                }
                {  let t11 = q_7966.v_.get(); let t12 = (t11 + ((130.0 * dt_7967) * ((if tr(q_7966.b_.get()) { 1 } else { 0 }) as f64))); q_7966.v_.set(t12);  };
                {  let t13 = q_7966.y_.get(); let t14 = (t13 + (q_7966.v_.get() * dt_7967)); q_7966.y_.set(t14);  };
                {  let t15 = q_7966.x_.get(); let t16 = (t15 + (dt_7967 * (if tr(q_7966.b_.get()) { q_7966.k_.get() } else { 7.0 }))); q_7966.x_.set(t16);  };
                if ((q_7966.y_.get() >= q_7966.g_.get()) && (q_7966.v_.get() > 0.0)) {
                    x_7969 = self.f_clamp_2_1(i64f(m::floor(q_7966.x_.get())), 0, 127);;
                    n_7968 = ((i64f(m::floor(self.f_clamp_2_0(q_7966.g_.get(), 0, 63))) * 128) + x_7969);;
                    if ((q_7966.b_.get() < 2.0) && !(self.g_G_7134.r().pool_.r().geti(n_7968) != 0)) {
                        q_7966.y_.set(q_7966.g_.get());;
                        {  let t17 = q_7966.b_.get(); let n_ = t17 + 1.0; q_7966.b_.set(n_);  };
                        q_7966.v_.set(((if (q_7966.b_.get() == 1.0) { (-34) } else { (-18) }) as f64));;
                        q_7966.k_.set(((self.rng.next() - 0.5) * 26.0));;
                    } else {
                        if (q_7966.on_.get() && (self.g_G_7134.r().pool_.r().geti(n_7968) != 0)) {
                            let _ = g_7970.push(Arr::<f64>::of(vec![(x_7969 as f64), (i64f(m::floor(q_7966.g_.get())) as f64), 0.0]));
                        }
                        q_7966.y_.set((-3.0 - (self.rng.next() * 30.0)));;
                        q_7966.x_.set((self.rng.next() * 128.0));;
                        q_7966.g_.set(0.0);;
                        q_7966.v_.set(58.0);;
                        q_7966.b_.set(0.0);;
                        q_7966.on_.set((self.rng.next() < hl_7972));;
                    }
                }
                if !q_7966.on_.get() {
                    break 'c2;
                }
                self.f_px_20_3(q_7966.x_.get(), q_7966.y_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 1);
                self.f_px_20_3((q_7966.x_.get() + 1.0), q_7966.y_.get(), &wc_7971, 1);
                self.f_px_20_3(q_7966.x_.get(), (q_7966.y_.get() + 1.0), &wc_7971, 1);
                self.f_px_20_3((q_7966.x_.get() + 1.0), (q_7966.y_.get() + 1.0), &self.f_mix_4(&wc_7971, &Arr::of(vec![144.0, 176.0, 208.0]), 0.4), 1);
            }
            i_3_10650 = i_3_10650 + 1;
        }
    }

    fn f_lit_1132_4(&self, c_7388: &Arr<f64>, L_7389: f64, bo_7390: f64) -> Arr<f64> {
        let mut r_7391: Arr<f64> = <Arr<f64>>::u();
        let mut i_7392: i64 = 0;
        let mut j_7393: i64 = 0;
        let mut m_7394: f64 = f64::NAN;
        let mut w_7395: f64 = f64::NAN;
        let mut l_7396: f64 = f64::NAN;
        let mut u_7397: f64 = f64::NAN;
        let mut q_7398: f64 = f64::NAN;
        let mut j_3_10420: i64 = 0;
        r_7391 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7394 = (((c_7388.get(0) * 0.3) + (c_7388.get(1) * 0.55)) + (c_7388.get(2) * 0.15));
        i_7392 = 0;;
        'l1: while (i_7392 < 3) {
            'c1: {
                w_7395 = self.g_HWT_7159.r().get(i_7392);;
                if (w_7395 < 0.001) {
                    break 'c1;
                }
                l_7396 = L_7389;;
                q_7398 = (if (i_7392 != 0) { 0.74 } else { 0.97 });;
                j_7393 = 0;;
                'l2: while (j_7393 < 3) {
                    u_7397 = ((c_7388.get(j_7393) * q_7398) + (m_7394 * (1.0 - q_7398)));;
                    { let t0 = j_7393; let t1 = r_7391.get(t0); let t2 = (t1 + (((w_7395 * u_7397) * (((self.g_SK_7157.r().at(i_7392).at(3).get(j_7393) * (1.0 - l_7396)) * (if (i_7392 != 0) { { let t3 = bo_7390; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7157.r().at(i_7392).at(4).get(j_7393) * l_7396))) / 255.0)); r_7391.set(t0, t2);  };
                    j_7393 = j_7393 + 1;
                }
            }
            i_7392 = i_7392 + 1;
        }
        j_3_10420 = 0;;
        'l3: while (j_3_10420 < 3) {
            r_7391.set(j_3_10420, m::min(255.0, r_7391.get(j_3_10420)));;
            j_3_10420 = j_3_10420 + 1;
        }
        return r_7391.clone();
    }

    fn f_seeds_1204(&self, k_7974: &R<S8>, s_7975: &R<S5>) {
        let mut i_7976: i64 = 0;
        let mut q_7977: R<S17> = <R<S17>>::u();
        let mut dt_7978: f64 = f64::NAN;
        let mut t_7979: f64 = f64::NAN;
        let mut a_7980: f64 = f64::NAN;
        let mut c_7981: Arr<f64> = <Arr<f64>>::u();
        let mut j_7982: i64 = 0;
        let mut Z_7983: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut lc_7984: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_3_10655: i64 = 0;
        dt_7978 = k_7974.dt_.get();
        t_7979 = k_7974.t_.get();
        Z_7983 = { let t0 = s_7975.lf_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S17>>::of(vec![]); s_7975.lf_.set(t1.clone()); t1 } } };
        if !(Z_7983.len() != 0) {
            i_7976 = 0;;
            'l1: while (i_7976 < 12) {
                let _ = Z_7983.clone().push({ let t2: f64 = (self.f_hsh_615_0(((i_7976 as f64) * 3.1)) * 150.0); let t3: f64 = (22.0 + (self.f_hsh_615_0(((i_7976 as f64) * 7.9)) * 32.0)); let t4: bool = (self.f_hsh_615_0(((i_7976 as f64) * 5.5)) < self.g_P_7156.d[2].get()); R::new(S17 { x_: Cell::new(t2), y_: Cell::new(t3), on_: Cell::new(t4) }) });
                i_7976 = i_7976 + 1;
            }
        }
        lc_7984 = Arr::<Arr<f64>>::of(vec![self.f_lit_1132_4(&self.f_C_1(&Arr::of(vec![244.0, 208.0, 96.0])), 0.8, f64::NAN), self.f_lit_1132_4(&self.f_C_1(&Arr::of(vec![232.0, 136.0, 80.0])), 0.8, f64::NAN), self.f_lit_1132_4(&self.f_C_1(&Arr::of(vec![140.0, 200.0, 104.0])), 0.8, f64::NAN)]);
        if ((self.g_P_7156.d[2].get() < 0.2) && !Z_7983.clone().any(|b0_: R<S17>, b1_: i64| -> bool { let mut q_7985: R<S17> = b0_;         return q_7985.on_.get();
 })) {
            return;
        }
        i_3_10655 = 0;;
        'l2: while (i_3_10655 < 12) {
            'c2: {
                q_7977 = Z_7983.get(i_3_10655);;
                a_7980 = (16.0 + (34.0 * self.f_gust_1121(&k_7974, q_7977.x_.get())));;
                {  let t5 = q_7977.x_.get(); let t6 = (t5 + ((a_7980 * dt_7978) * (0.8 + (0.4 * self.f_hsh_615_1(i_3_10655))))); q_7977.x_.set(t6);  };
                {  let t7 = q_7977.y_.get(); let t8 = (t7 + (((m::sin(((t_7979 * 1.6) + ((i_3_10655 * 2) as f64))) * 7.0) + 1.0) * dt_7978)); q_7977.y_.set(t8);  };
                if (q_7977.x_.get() > 132.0) {
                    q_7977.x_.set((-4.0 - (self.rng.next() * 30.0)));;
                    q_7977.y_.set((20.0 + (self.rng.next() * 34.0)));;
                    q_7977.on_.set((self.rng.next() < ((self.g_P_7156.d[2].get() - 0.3) * 1.5)));;
                }
                if !q_7977.on_.get() {
                    break 'c2;
                }
                c_7981 = lc_7984.get((i_3_10655 % 3));;
                j_7982 = (i64f(m::floor(((t_7979 * 4.0) + (i_3_10655 as f64)))) % 3);;
                self.f_px_20_1(q_7977.x_.get(), q_7977.y_.get(), &c_7981, f64::NAN);
                self.f_px_20_1((q_7977.x_.get() + 1.0), (q_7977.y_.get() + ((if (j_7982 == 1) { 1 } else { 0 }) as f64)), &c_7981, f64::NAN);
                if (j_7982 == 2) {
                    self.f_px_20_1(q_7977.x_.get(), (q_7977.y_.get() + 1.0), &c_7981, f64::NAN);
                }
            }
            i_3_10655 = i_3_10655 + 1;
        }
    }

    fn f_falling_1199(&self, k_7928: &R<S8>, s_7929: &R<S5>) {
        self.f_rain__1200(&k_7928, &s_7929);
        self.f_flakes_1202(&k_7928, &s_7929);
        self.f_hail__1203(&k_7928, &s_7929);
        self.f_seeds_1204(&k_7928, &s_7929);
    }

    fn f_hiss_1206(&self, k_7986: &R<S8>, g_7987: &Arr<Arr<f64>>) {
        let mut i_7988: i64 = 0;
        let mut q_7989: Arr<f64> = <Arr<f64>>::u();
        let mut c_7990: Arr<f64> = <Arr<f64>>::u();
        if (self.g_P_7156.d[14].get() < 0.05) {
            return;
        }
        c_7990 = self.f_white_1133_0([1.0, 0.95, 0.9], f64::NAN);;
        i_7988 = 0;;
        'l1: while (i_7988 < g_7987.len()) {
            'c1: {
                q_7989 = g_7987.get(i_7988);;
                if ((self.g_G_7134.r().pool_.r().getif(((q_7989.get(1) * 128.0) + q_7989.get(0))) != 0) || (q_7989.get(1) < 26.0)) {
                    break 'c1;
                }
                self.f_px_20_1(((q_7989.get(0) + (m::sin(((q_7989.get(2) * 5.0) + q_7989.get(0))) * 1.2)) + ((self.g_P_7156.d[2].get() * q_7989.get(2)) * 5.0)), ((q_7989.get(1) - 1.0) - (q_7989.get(2) * 6.0)), &c_7990, (0.7 * (1.0 - q_7989.get(2))));
                self.f_px_20_1((((q_7989.get(0) + 1.0) + (m::sin(((q_7989.get(2) * 5.0) + q_7989.get(0))) * 1.2)) + ((self.g_P_7156.d[2].get() * q_7989.get(2)) * 5.0)), ((q_7989.get(1) - 1.0) - (q_7989.get(2) * 5.0)), &c_7990, (0.5 * (1.0 - q_7989.get(2))));
            }
            i_7988 = i_7988 + 1;
        }
    }

    fn f_anon_1207(&self, c_7991: &R<S6>, o_7992: &R<S0>) {
        let l_g_NN_7196 = self.g_NN_7196.sl();
        let mut k_7993: R<S8> = <R<S8>>::u();
        let mut s_7994: R<S5> = <R<S5>>::u();
        let mut f_7995: R<S9> = <R<S9>>::u();
        let mut i_7996: i64 = 0;
        let mut T_7997: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        k_7993 = self.f_wk_88(&c_7991, &o_7992);
        s_7994 = { let t0 = c_7991.st_.r().gsb_.get(); if t0.some() { t0 } else { { let t1 = c_7991.st_.get(); let t2 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(f64::NAN), by_: Cell::new(f64::NAN), wind_: Cell::new(f64::NAN), dr_: Cell::new(f64::NAN), sw_: Cell::new(f64::NAN), fl_: Cell::new(f64::NAN), p_: JC::new(<Arr<f64>>::u()), acc_: Cell::new(f64::NAN), rp_: JC::new(<Arr<f64>>::u()), sm_: JC::new(<Arr<f64>>::u()), smt_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), rot_: Cell::new(f64::NAN), cr_: Cell::new(f64::NAN), hot_: Cell::new(f64::NAN), tw_: Cell::new(f64::NAN), wt_: JC::new(<R<S11>>::u()), first_: Cell::new(false), hw_: JC::new(<Ta<f64>>::u()), bow_: Cell::new(f64::NAN), bi_: Cell::new(f64::NAN), g_: JC::new(<NMap<f64>>::u()), sc_: Cell::new(Sym(0)), hr_: Cell::new(f64::NAN), ka_: Cell::new(f64::NAN), kh_: Cell::new(f64::NAN), gt_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), dd_: Cell::new(f64::NAN), vr_: Cell::new(f64::NAN), vd_: Cell::new(f64::NAN), ey_: Cell::new(f64::NAN), er_: Cell::new(f64::NAN), pu_: Cell::new(f64::NAN), br_: Cell::new(f64::NAN), bt_: Cell::new(f64::NAN), wq_: Cell::new(f64::NAN), sunx_: Cell::new(f64::NAN), ac_: JC::new(<R<S12>>::u()), lm_: Cell::new(f64::NAN), sfr_: JC::new(<R<S13>>::u()), dfa_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S14>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), fk_: JC::new(<Arr<R<S15>>>::u()), hb_: JC::new(<Arr<R<S16>>>::u()), lf_: JC::new(<Arr<R<S17>>>::u()) }); t1.gsb_.set(t2.clone()); t2 } } };
        if !self.g_G_7134.get().some() {
            self.f_build_1114();
        }
        k_7993.s_.set(s_7994.clone());;
        let _ = self.f_state_1131(&k_7993, &s_7994, &o_7992);
        self.f_storm__1134(&k_7993, &s_7994);
        f_7995 = self.f_flash_1143(&k_7993, &s_7994);;
        self.g_P_7156.d[26].set((f_7995.a_.get() * 0.9));;
        self.f_heaven_1137(&k_7993, &s_7994);
        self.f_clouds_1148(&k_7993, &s_7994, &f_7995);
        self.f_land_1161(&k_7993, &s_7994);
        self.f_glitter_1162(&k_7993, &s_7994);
        self.f_starpool_1198(&k_7993, &s_7994);
        if !(s_7994.bow_.get().is_nan()) {
            {  let t3 = s_7994.bow_.get(); let t4 = (t3 + k_7993.dt_.get()); s_7994.bow_.set(t4);  };
            if (s_7994.bow_.get() > 80.0) {
                s_7994.bow_.set(f64::NAN);;
            }
        }
        {  let t5 = self.f_clamp_2_0(({ let t6 = s_7994.bi_.get(); if tr(t6) { t6 } else { 0.0 } } + (if ((s_7994.bow_.get() > 5.0) && (s_7994.hr_.get() == 0.0)) { (k_7993.dt_.get() / 7.0) } else { ((-k_7993.dt_.get()) / 11.0) })), 0, 1); s_7994.bi_.set(t5); };
        self.f_bow__1149(80.5, 46, 41.7, 6, ((self.f_smooth01_150_1(s_7994.bi_.get(), 0, 1) * 0.6) * s_7994.hw_.r().get(0)));
        self.f_mist_1166(&k_7993);
        T_7997 = self.f_tones__1189(f64::NAN);;
        self.f_bisons_1178(&k_7993);
        self.f_snag_1172(&k_7993, 0);
        self.f_snag_1172(&k_7993, 1);
        self.f_fumaroles_1195(&k_7993, &s_7994, &T_7997, false);
        self.f_gsteam_1191(&k_7993, &s_7994, &T_7997);
        self.f_geyser_1183(&k_7993, &s_7994);
        self.f_pines_1175(&k_7993);
        self.f_mudpot_1179(&k_7993);
        self.f_fumaroles_1195(&k_7993, &s_7994, &T_7997, true);
        self.f_psteam_1193(&k_7993, &s_7994, &T_7997);
        self.f_lipfall_1180(&k_7993, &s_7994, &T_7997);
        if (f_7995.a_.get() > 0.01) {
            i_7996 = (14 * 128);;
            'l1: while (i_7996 < 8192) {
                if ((l_g_NN_7196.geti(i_7996) != 0) && (self.g_G_7134.r().sh_.r().geti(i_7996) > 3)) {
                    self.f_bl3_618((i_7996 * 3), &Arr::<f64>::of(vec![240.0, 226.0, 255.0]), (f_7995.a_.get() * 0.42));
                }
                i_7996 = i_7996 + 1;
            }
        }
        self.f_snag_1172(&k_7993, 3);
        self.f_snag_1172(&k_7993, 2);
        self.f_rime_1174(&k_7993);
        self.f_falling_1199(&k_7993, &s_7994);
        if s_7994.rg_.get().some() {
            self.f_hiss_1206(&k_7993, &s_7994.rg_.get());
        }
        s_7994.first_.set(false);;
    }

    fn f___frame_1209(&self, op_7999: f64, t_8000: f64, dt_8001: f64, tod_8002: Sym, wx_8003: Sym, wind_8004: f64, page_8005: Sym, haze_8006: f64, lights_8007: bool, k_8008: f64, tt_8009: f64, p_8010: f64) {
        let mut o_8011: R<S0> = <R<S0>>::u();
        if (op_7999 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), gsb_: JC::new(<R<S5>>::u()) }));;
            return;
        }
        o_8011 = R::new(S0 { tod_: Cell::new(tod_8002), wx_: Cell::new(wx_8003), wind_: Cell::new(wind_8004), haze_: Cell::new(haze_8006), lights_: Cell::new(lights_8007), future_: Cell::new(wx_8003), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_8005) });
        self.g___c_308.t_.set(t_8000);;
        self.g___c_308.dt_.set(dt_8001);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1207(&self.g___c_308, &o_8011);
        self.f_noClip_19();
    }
}
