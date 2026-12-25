// Converted from the JS world "slotcanyon" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("slotcanyon.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    slt_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), slt_: Ld::ld(r) } } }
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
    wt_: JC<Ta<f64>>,
    first_: Cell<bool>,
    hw_: JC<Ta<f64>>,
    g_: JC<NMap<f64>>,
    sc_: Cell<Sym>,
    hr_: Cell<f64>,
    ka_: Cell<f64>,
    cv_: Cell<f64>,
    ft_: Cell<f64>,
    cy_: Cell<f64>,
    bp_: Cell<f64>,
    dd_: Cell<f64>,
    wp_: Cell<f64>,
    et_: Cell<f64>,
    ev_: JC<R<S13>>,
    gt_: Cell<f64>,
    hp_: Cell<f64>,
    fo_: Cell<f64>,
    rg_: JC<Arr<Arr<f64>>>,
    ne_: Cell<f64>,
    bx_: Cell<f64>,
    fx_: Cell<f64>,
    fu_: Cell<f64>,
    fn__: Cell<f64>,
    sfr_: JC<R<S14>>,
    su_: Cell<f64>,
    rn_: JC<Arr<R<S15>>>,
    rnl_: Cell<f64>,
    fk_: JC<Arr<R<S15>>>,
    fl_: Cell<f64>,
    hb_: JC<Arr<R<S15>>>,
    hbl_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { wt_: Ld::ld(r), first_: Ld::ld(r), hw_: Ld::ld(r), g_: Ld::ld(r), sc_: Ld::ld(r), hr_: Ld::ld(r), ka_: Ld::ld(r), cv_: Ld::ld(r), ft_: Ld::ld(r), cy_: Ld::ld(r), bp_: Ld::ld(r), dd_: Ld::ld(r), wp_: Ld::ld(r), et_: Ld::ld(r), ev_: Ld::ld(r), gt_: Ld::ld(r), hp_: Ld::ld(r), fo_: Ld::ld(r), rg_: Ld::ld(r), ne_: Ld::ld(r), bx_: Ld::ld(r), fx_: Ld::ld(r), fu_: Ld::ld(r), fn__: Ld::ld(r), sfr_: Ld::ld(r), su_: Ld::ld(r), rn_: Ld::ld(r), rnl_: Ld::ld(r), fk_: Ld::ld(r), fl_: Ld::ld(r), hb_: Ld::ld(r), hbl_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S37>>,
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
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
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
static K_S11: [Sym; 3] = [Sym(208), Sym(137), Sym(136)];
#[inline] fn K_S11_(k: Sym) -> Option<usize> { match k.0 { 208 => Some(0), 137 => Some(1), 136 => Some(2), _ => None } }
impl S11 {
    fn dg(&self, k: Sym) -> R<S10> { match K_S11_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S10>) { match K_S11_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S12 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S13 {
    n_: Cell<Sym>,
    t_: Cell<f64>,
    k_: Cell<f64>,
    w_: Cell<bool>,
    n8_: Cell<bool>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { n_: Ld::ld(r), t_: Ld::ld(r), k_: Ld::ld(r), w_: Ld::ld(r), n8_: Ld::ld(r) } } }
pub struct S14 {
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
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S15 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    v_: Cell<f64>,
    k_: Cell<f64>,
    b_: Cell<f64>,
    on_: Cell<bool>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), v_: Ld::ld(r), k_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S16 {
    s_: Cell<f64>,
    e_: JC<Arr<[f64; 2]>>,
    r_: Cell<u16>,
    f_: Cell<f64>,
    g_: Cell<f64>,
    z_: Cell<f64>,
    all_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { s_: Ld::ld(r), e_: Ld::ld(r), r_: Ld::ld(r), f_: Ld::ld(r), g_: Ld::ld(r), z_: Ld::ld(r), all_: Ld::ld(r) } } }
pub struct S17 {
    m_: JC<Ta<u8>>,
    z_: JC<Ta<f32>>,
    A_: JC<Ta<f32>>,
    B_: JC<Ta<f32>>,
    U_: JC<Ta<f32>>,
    K_: JC<Ta<f32>>,
    M_: JC<Ta<f32>>,
    sn_: JC<Ta<f32>>,
    ha_: JC<Ta<f32>>,
    sl_: JC<Ta<f32>>,
    fl_: JC<Ta<f32>>,
    pd_: JC<Ta<f32>>,
    ph_: JC<Ta<u8>>,
    p2_: JC<Ta<u8>>,
    wl_: JC<Ta<i8>>,
    N_: JC<Ta<f32>>,
    S_: JC<Ta<f32>>,
    lv_: JC<Ta<f32>>,
    sky_: JC<Arr<f64>>,
    u_: JC<Ta<i16>>,
    v_: JC<Ta<i16>>,
    mi_: JC<Ta<i16>>,
    ed_: JC<Ta<f32>>,
    cv_: JC<Ta<u8>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { m_: Ld::ld(r), z_: Ld::ld(r), A_: Ld::ld(r), B_: Ld::ld(r), U_: Ld::ld(r), K_: Ld::ld(r), M_: Ld::ld(r), sn_: Ld::ld(r), ha_: Ld::ld(r), sl_: Ld::ld(r), fl_: Ld::ld(r), pd_: Ld::ld(r), ph_: Ld::ld(r), p2_: Ld::ld(r), wl_: Ld::ld(r), N_: Ld::ld(r), S_: Ld::ld(r), lv_: Ld::ld(r), sky_: Ld::ld(r), u_: Ld::ld(r), v_: Ld::ld(r), mi_: Ld::ld(r), ed_: Ld::ld(r), cv_: Ld::ld(r) } } }
pub struct S18 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S19>>; 12],
    x: Extra<R<S19>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 12] = [Sym(133), Sym(179), Sym(135), Sym(134), Sym(180), Sym(132), Sym(181), Sym(182), Sym(183), Sym(131), Sym(184), Sym(130)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 179 => Some(1), 135 => Some(2), 134 => Some(3), 180 => Some(4), 132 => Some(5), 181 => Some(6), 182 => Some(7), 183 => Some(8), 131 => Some(9), 184 => Some(10), 130 => Some(11), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> R<S19> { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S19>) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    /// ms rn bl lu wf fl sp pd th sf oc fk sn be st sl ic hz hc hl ha lc fg sh
    d: [Cell<f64>; 24],
    x: Extra<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 24] = [Sym(191), Sym(196), Sym(188), Sym(200), Sym(201), Sym(138), Sym(202), Sym(203), Sym(193), Sym(187), Sym(189), Sym(199), Sym(204), Sym(185), Sym(198), Sym(206), Sym(207), Sym(195), Sym(192), Sym(197), Sym(205), Sym(190), Sym(194), Sym(186)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 191 => Some(0), 196 => Some(1), 188 => Some(2), 200 => Some(3), 201 => Some(4), 138 => Some(5), 202 => Some(6), 203 => Some(7), 193 => Some(8), 187 => Some(9), 189 => Some(10), 199 => Some(11), 204 => Some(12), 185 => Some(13), 198 => Some(14), 206 => Some(15), 207 => Some(16), 195 => Some(17), 192 => Some(18), 197 => Some(19), 205 => Some(20), 190 => Some(21), 194 => Some(22), 186 => Some(23), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> f64 { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    /// be sh sf bl oc lc ms hc th fg hz rn hl st fk lu wf fl sp pd sn ha sl ic dk nt bq fa sun
    d: [Cell<f64>; 29],
    x: Extra<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 29] = [Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(138), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 185 => Some(0), 186 => Some(1), 187 => Some(2), 188 => Some(3), 189 => Some(4), 190 => Some(5), 191 => Some(6), 192 => Some(7), 193 => Some(8), 194 => Some(9), 195 => Some(10), 196 => Some(11), 197 => Some(12), 198 => Some(13), 199 => Some(14), 200 => Some(15), 201 => Some(16), 138 => Some(17), 202 => Some(18), 203 => Some(19), 204 => Some(20), 205 => Some(21), 206 => Some(22), 207 => Some(23), 209 => Some(24), 210 => Some(25), 211 => Some(26), 212 => Some(27), 213 => Some(28), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> f64 { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    /// lu wf fl sp pd sn ha sl ic
    d: [Cell<f64>; 9],
    x: Extra<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 9] = [Sym(200), Sym(201), Sym(138), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 200 => Some(0), 201 => Some(1), 138 => Some(2), 202 => Some(3), 203 => Some(4), 204 => Some(5), 205 => Some(6), 206 => Some(7), 207 => Some(8), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> f64 { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
    /// lu wf fl sp pd sn ha sl ic
    d: [Cell<f64>; 9],
    x: Extra<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 9] = [Sym(200), Sym(201), Sym(138), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 200 => Some(0), 201 => Some(1), 138 => Some(2), 202 => Some(3), 203 => Some(4), 204 => Some(5), 205 => Some(6), 206 => Some(7), 207 => Some(8), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> f64 { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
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
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Arr<[f64; 3]>>>; 12],
    x: Extra<Arr<Arr<[f64; 3]>>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 12] = [Sym(133), Sym(179), Sym(135), Sym(134), Sym(180), Sym(132), Sym(181), Sym(182), Sym(183), Sym(131), Sym(184), Sym(130)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 179 => Some(1), 135 => Some(2), 134 => Some(3), 180 => Some(4), 132 => Some(5), 181 => Some(6), 182 => Some(7), 183 => Some(8), 131 => Some(9), 184 => Some(10), 130 => Some(11), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> Arr<Arr<[f64; 3]>> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<[f64; 3]>>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Ta<f64>>; 12],
    x: Extra<Ta<f64>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 12] = [Sym(133), Sym(179), Sym(135), Sym(134), Sym(180), Sym(132), Sym(181), Sym(182), Sym(183), Sym(131), Sym(184), Sym(130)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 179 => Some(1), 135 => Some(2), 134 => Some(3), 180 => Some(4), 132 => Some(5), 181 => Some(6), 182 => Some(7), 183 => Some(8), 131 => Some(9), 184 => Some(10), 130 => Some(11), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> Ta<f64> { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Ta<f64>) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
    wh_: JC<Arr<f64>>,
    snS_: JC<Arr<f64>>,
    snM_: JC<Arr<f64>>,
    snL_: JC<Arr<f64>>,
    w0_: JC<Arr<f64>>,
    w1_: JC<Arr<f64>>,
    w3_: JC<Arr<f64>>,
    w2_: JC<Arr<f64>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { wh_: Ld::ld(r), snS_: Ld::ld(r), snM_: Ld::ld(r), snL_: Ld::ld(r), w0_: Ld::ld(r), w1_: Ld::ld(r), w3_: Ld::ld(r), w2_: Ld::ld(r) } } }
pub struct S29 {
    /// slip bird lizard tumble tumble2 pour drop branch trunk surge icicle
    d: [Cell<f64>; 11],
    x: Extra<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 11] = [Sym(148), Sym(150), Sym(147), Sym(151), Sym(152), Sym(153), Sym(154), Sym(139), Sym(140), Sym(149), Sym(155)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 148 => Some(0), 150 => Some(1), 147 => Some(2), 151 => Some(3), 152 => Some(4), 153 => Some(5), 154 => Some(6), 139 => Some(7), 140 => Some(8), 149 => Some(9), 155 => Some(10), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> f64 { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S30 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Sym>>; 12],
    x: Extra<Arr<Sym>>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 12] = [Sym(133), Sym(179), Sym(135), Sym(134), Sym(180), Sym(132), Sym(181), Sym(182), Sym(183), Sym(131), Sym(184), Sym(130)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 179 => Some(1), 135 => Some(2), 134 => Some(3), 180 => Some(4), 132 => Some(5), 181 => Some(6), 182 => Some(7), 183 => Some(8), 131 => Some(9), 184 => Some(10), 130 => Some(11), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> Arr<Sym> { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Sym>) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<u8>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S32 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<u8>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S33 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    b_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { x_: Ld::ld(r), y_: Ld::ld(r), b_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S34 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<u8>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S35 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<u8>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S36 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S37 {
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S11>,
    g_SKY_KEYS_85: Arr<R<S12>>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S7>,
    g_DATA_3697: Arr<R<S2>>,
    g_MAPS_3702: Arr<R<S1>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_RAMP_3706: Arr<Arr<[f64; 3]>>,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_WX_7127: Arr<Sym>,
    g_NUM_7128: R<S18>,
    g_KEYS_7129: Arr<Sym>,
    g_UP_7130: R<S22>,
    g_COME_7131: R<S21>,
    g_UPS_7132: Arr<Sym>,
    g_LT_7133: R<S26>,
    g_LW_7135: R<S27>,
    g_NV_7136: Arr<Ta<f64>>,
    g_G_7138: JC<R<S17>>,
    g_WL_7143: Arr<R<S16>>,
    g_FALL_7144: Arr<R<S33>>,
    g_RIV_7145: Arr<[f64; 2]>,
    g_P_7150: R<S20>,
    g_CUR_7151: JC<Arr<Arr<f64>>>,
    g_LV_7152: Ta<f64>,
    g_WR_7153: Ta<u8>,
    g_SR_7154: Ta<u8>,
    g_WV_7156: Ta<f32>,
    g_BX_7157: Ta<f32>,
    g_PAL_7158: R<S28>,
    g_FLS_7162: Arr<[f64; 3]>,
    g_CU_7166: R<S31>,
    g_CV_7167: Cell<i64>,
    g_SKYMASK_7168: JC<Ta<u8>>,
    g_LG_7182: R<S36>,
    g_JU_7184: R<S35>,
    g_EV_7199: R<S30>,
    g_DUR_7200: R<S29>,
    g_RAV_7203: Arr<R<S32>>,
    g_OWL_7204: Arr<R<S32>>,
    g_LZ_7206: Arr<R<S34>>,
}
impl Core for W {
    const ID: &'static str = "slotcanyon";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_WX_7127: Ld::ld(r), g_NUM_7128: Ld::ld(r), g_KEYS_7129: Ld::ld(r), g_UP_7130: Ld::ld(r), g_COME_7131: Ld::ld(r), g_UPS_7132: Ld::ld(r), g_LT_7133: Ld::ld(r), g_LW_7135: Ld::ld(r), g_NV_7136: Ld::ld(r), g_G_7138: Ld::ld(r), g_WL_7143: Ld::ld(r), g_FALL_7144: Ld::ld(r), g_RIV_7145: Ld::ld(r), g_P_7150: Ld::ld(r), g_CUR_7151: Ld::ld(r), g_LV_7152: Ld::ld(r), g_WR_7153: Ld::ld(r), g_SR_7154: Ld::ld(r), g_WV_7156: Ld::ld(r), g_BX_7157: Ld::ld(r), g_PAL_7158: Ld::ld(r), g_FLS_7162: Ld::ld(r), g_CU_7166: Ld::ld(r), g_CV_7167: Ld::ld(r), g_SKYMASK_7168: Ld::ld(r), g_LG_7182: Ld::ld(r), g_JU_7184: Ld::ld(r), g_EV_7199: Ld::ld(r), g_DUR_7200: Ld::ld(r), g_RAV_7203: Ld::ld(r), g_OWL_7204: Ld::ld(r), g_LZ_7206: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1167(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8944: i64 = 0;
        let mut k_3_8945: i64 = 0;
        let mut k_4_8946: i64 = 0;
        let mut i_2_8947: i64 = 0;
        let mut i_3_8948: i64 = 0;
        let mut i_4_8949: i64 = 0;
        let mut p_2_8954: i64 = 0;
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
        i_2_8947 = 0;;
        'l2: while (i_2_8947 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8947 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8947 = i_2_8947 + 1;
        }
        i_3_8948 = 0;;
        'l3: while (i_3_8948 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8948 = i_3_8948 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8949 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8949 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8949 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8949; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8949, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8949, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8944 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8949; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8944) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8945 = (H_3761.geti(i_4_8949) - p_3765);;
                    k_4_8946 = (if (k_3_8945 < (-1)) { 0 } else { (if (k_3_8945 < 0) { 1 } else { (if (k_3_8945 == 0) { 2 } else { (if (k_3_8945 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8954 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8949; let t6 = self.f_sym_594((4096 + (((p_2_8954 * 5) + k_4_8946) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7798: Arr<f64> = <Arr<f64>>::u();
        c_2_7798 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7798.get(0));
        g_341 = self.f_lin_9(c_2_7798.get(1));
        b_342 = self.f_lin_9(c_2_7798.get(2));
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
        let mut l_2_7799: f64 = f64::NAN;
        let mut m_2_7800: f64 = f64::NAN;
        let mut s_2_7801: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7799 = ((l_347 * l_347) * l_347);;
        m_2_7800 = ((m_348 * m_348) * m_348);;
        s_2_7801 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7799) - (3.3077115913 * m_2_7800)) + (0.2309699292 * s_2_7801))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7799) + (2.6097574011 * m_2_7800)) - (0.3413193965 * s_2_7801))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7799) - (0.7034186147 * m_2_7800)) + (1.707614701 * s_2_7801))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S12>> = <Arr<R<S12>>>::u();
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

    fn f_wk_88(&self, c_813: &R<S7>, o_814: &R<S0>) -> R<S9> {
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
            s_815 = { let t0 = c_813.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_814.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_814.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_814.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_f_1117(&self) -> Ta<f32> {
        return Ta::<f32>::new(8192.0);
    }

    fn f_hsh_615_0(&self, n_4044: f64) -> f64 {
        let mut n_2_9128: f64 = f64::NAN;
        n_2_9128 = (m::sin(((n_4044 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9128 - (i64f(m::floor(n_2_9128)) as f64));
    }

    fn f_lat_1118(&self, x_7261: f64, y_7262: f64, a_7263: i64, b_7264: i64, sd_7265: i64) -> f64 {
        let mut xi_7266: f64 = f64::NAN;
        let mut yi_7267: f64 = f64::NAN;
        let mut u_7268: f64 = f64::NAN;
        let mut v_7269: f64 = f64::NAN;
        let mut x1_7270: f64 = f64::NAN;
        let mut y1_7271: f64 = f64::NAN;
        let mut p_7272: f64 = f64::NAN;
        let mut q_7273: f64 = f64::NAN;
        let mut r_7274: f64 = f64::NAN;
        let mut s_7275: f64 = f64::NAN;
        let mut u_2_10161: f64 = f64::NAN;
        let mut v_2_10162: f64 = f64::NAN;
        xi_7266 = (i64f(m::floor(x_7261)) as f64);
        yi_7267 = (i64f(m::floor(y_7262)) as f64);
        u_7268 = (x_7261 - xi_7266);
        v_7269 = (y_7262 - yi_7267);
        x1_7270 = ((xi_7266 + 1.0) % (a_7263 as f64));
        y1_7271 = ((yi_7267 + 1.0) % (b_7264 as f64));
        xi_7266 = (xi_7266 % (a_7263 as f64));;
        yi_7267 = (yi_7267 % (b_7264 as f64));;
        u_2_10161 = ((u_7268 * u_7268) * (3.0 - (2.0 * u_7268)));;
        v_2_10162 = ((v_7269 * v_7269) * (3.0 - (2.0 * v_7269)));;
        p_7272 = self.f_hsh_615_0(((xi_7266 + (yi_7267 * 57.0)) + (sd_7265 as f64)));
        q_7273 = self.f_hsh_615_0(((x1_7270 + (yi_7267 * 57.0)) + (sd_7265 as f64)));
        r_7274 = self.f_hsh_615_0(((xi_7266 + (y1_7271 * 57.0)) + (sd_7265 as f64)));
        s_7275 = self.f_hsh_615_0(((x1_7270 + (y1_7271 * 57.0)) + (sd_7265 as f64)));
        return (((p_7272 + ((q_7273 - p_7272) * u_2_10161)) + ((r_7274 - p_7272) * v_2_10162)) + (((((p_7272 - q_7273) - r_7274) + s_7275) * u_2_10161) * v_2_10162));
    }

    fn f_tile_1119(&self, a_7276: i64, b_7277: i64, sd_7278: i64) -> Ta<f32> {
        let mut N_7279: Ta<f32> = <Ta<f32>>::u();
        let mut x_7280: i64 = 0;
        let mut y_7281: i64 = 0;
        N_7279 = Ta::<f32>::new(((256 * 64) as f64));
        y_7281 = 0;;
        'l1: while (y_7281 < 64) {
            x_7280 = 0;;
            'l2: while (x_7280 < 256) {
                { let t0 = ((y_7281 * 256) + x_7280); let t1 = (((self.f_lat_1118((((x_7280 as f64) / 256.0) * (a_7276 as f64)), (((y_7281 as f64) / 64.0) * (b_7277 as f64)), a_7276, b_7277, sd_7278) * 0.55) + (self.f_lat_1118((((x_7280 as f64) / 128.0) * (a_7276 as f64)), (((y_7281 as f64) / 32.0) * (b_7277 as f64)), (a_7276 * 2), (b_7277 * 2), (sd_7278 + 9)) * 0.29)) + (self.f_lat_1118((((x_7280 as f64) / 64.0) * (a_7276 as f64)), (((y_7281 as f64) / 16.0) * (b_7277 as f64)), (a_7276 * 4), (b_7277 * 4), (sd_7278 + 23)) * 0.16)); N_7279.set(t0, t1); };
                x_7280 = x_7280 + 1;
            }
            y_7281 = y_7281 + 1;
        }
        return N_7279.clone();
    }

    fn f_pl_1108_0(&self, P__7221: &Arr<[f64; 2]>, x_7222: i64) -> f64 {
        let mut i_7223: i64 = 0;
        let mut a_7224: [f64; 2] = <[f64; 2]>::u();
        let mut b_7225: [f64; 2] = <[f64; 2]>::u();
        let mut u_7226: f64 = f64::NAN;
        let mut u_2_10107: f64 = f64::NAN;
        let mut u_3_10108: f64 = f64::NAN;
        i_7223 = 1;
        'l1: while (i_7223 < P__7221.len()) {
            if ((x_7222 as f64) <= P__7221.at(i_7223)[0]) {
                a_7224 = P__7221.get((i_7223 - 1));
                b_7225 = P__7221.get(i_7223);
                u_7226 = (((x_7222 as f64) - a_7224[0]) / (b_7225[0] - a_7224[0]));
                u_2_10107 = self.f_clamp_2_0(u_7226, 0, 1);;
                u_3_10108 = ((u_2_10107 * u_2_10107) * (3.0 - (2.0 * u_2_10107)));;
                return (a_7224[1] + ((b_7225[1] - a_7224[1]) * u_3_10108));
            }
            i_7223 = i_7223 + 1;
        }
        return P__7221.at((P__7221.len() - 1))[1];
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hsh_615_1(&self, n_4044: i64) -> f64 {
        let mut n_2_9128: f64 = f64::NAN;
        n_2_9128 = (m::sin((((n_4044 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9128 - (i64f(m::floor(n_2_9128)) as f64));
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
        let mut xf_2_9129: f64 = f64::NAN;
        let mut yf_2_9130: f64 = f64::NAN;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9129 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9130 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9129)) + ((c_4053 - a_4051) * yf_2_9130)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9129) * yf_2_9130));
    }

    fn f_smooth01_150_1(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_wfbm_617(&self, x_4055: f64, y_4056: f64) -> f64 {
        return (((self.f_wnoise_616(x_4055, y_4056) * 0.55) + (self.f_wnoise_616(((x_4055 * 2.1) + 5.2), ((y_4056 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_616(((x_4055 * 4.3) + 9.1), ((y_4056 * 4.3) + 3.7)) * 0.15));
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_m1_619_0(&self, v_4060: i64, n_4061: i64) -> f64 {
        let mut v_2_9131: f64 = f64::NAN;
        v_2_9131 = ((v_4060 as f64) % (n_4061 as f64));;
        return (if (v_2_9131 < 0.0) { (v_2_9131 + (n_4061 as f64)) } else { v_2_9131 });
    }

    fn f_build_1116(&self) {
        let mut x_7231: i64 = 0;
        let mut y_7232: i64 = 0;
        let mut i_7233: i64 = 0;
        let mut n_7234: f64 = f64::NAN;
        let mut q_7235: R<S16> = <R<S16>>::u();
        let mut d_7236: f64 = f64::NAN;
        let mut a_7237: f64 = f64::NAN;
        let mut b_7238: f64 = f64::NAN;
        let mut e_7239: f64 = f64::NAN;
        let mut m_7240: i64 = 0;
        let mut z_7241: f64 = f64::NAN;
        let mut A_7242: f64 = f64::NAN;
        let mut B_7243: f64 = f64::NAN;
        let mut U_7244: f64 = f64::NAN;
        let mut K_7245: f64 = f64::NAN;
        let mut M_7246: f64 = f64::NAN;
        let mut sn_7247: f64 = f64::NAN;
        let mut ha_7248: f64 = f64::NAN;
        let mut sl_7249: f64 = f64::NAN;
        let mut fl__7250: f64 = f64::NAN;
        let mut pd_7251: f64 = f64::NAN;
        let mut wl_7252: i64 = 0;
        let mut st_7253: f64 = f64::NAN;
        let mut ed_7254: f64 = f64::NAN;
        let mut pr_7255: f64 = f64::NAN;
        let mut dd_7256: f64 = f64::NAN;
        let mut h_7257: f64 = f64::NAN;
        let mut X_7258: i64 = 0;
        let mut sw_7259: f64 = f64::NAN;
        let mut sc_7260: f64 = f64::NAN;
        let mut fl__2_10121: i64 = 0;
        let mut a_2_10127: f64 = f64::NAN;
        let mut a_3_10128: f64 = f64::NAN;
        let mut a_5_10130: f64 = f64::NAN;
        let mut a_6_10131: f64 = f64::NAN;
        let mut a_7_10132: f64 = f64::NAN;
        let mut a_8_10133: f64 = f64::NAN;
        let mut a_9_10134: f64 = f64::NAN;
        let mut a_10_10135: f64 = f64::NAN;
        let mut e_3_10137: f64 = f64::NAN;
        let mut e_4_10138: f64 = f64::NAN;
        let mut e_5_10139: f64 = f64::NAN;
        let mut e_6_10140: f64 = f64::NAN;
        let mut d_3_10142: f64 = f64::NAN;
        let mut d_4_10143: f64 = f64::NAN;
        let mut d_5_10144: f64 = f64::NAN;
        let mut b_2_10145: f64 = f64::NAN;
        let mut b_4_10147: f64 = f64::NAN;
        let mut b_5_10148: f64 = f64::NAN;
        let mut b_6_10149: f64 = f64::NAN;
        let mut b_7_10150: f64 = f64::NAN;
        let mut n_3_10152: i64 = 0;
        let mut pr_3_10154: f64 = f64::NAN;
        self.g_G_7138.set({ let t0: Ta<u8> = Ta::<u8>::new(8192.0); let t1: Ta<f32> = self.f_f_1117(); let t2: Ta<f32> = self.f_f_1117(); let t3: Ta<f32> = self.f_f_1117(); let t4: Ta<f32> = self.f_f_1117(); let t5: Ta<f32> = self.f_f_1117(); let t6: Ta<f32> = self.f_f_1117(); let t7: Ta<f32> = self.f_f_1117(); let t8: Ta<f32> = self.f_f_1117(); let t9: Ta<f32> = self.f_f_1117(); let t10: Ta<f32> = self.f_f_1117(); let t11: Ta<f32> = self.f_f_1117(); let t12: Ta<u8> = Ta::<u8>::new(8192.0); let t13: Ta<u8> = Ta::<u8>::new(8192.0); let t14: Ta<i8> = Ta::<i8>::new(8192.0); let t15: Ta<f32> = self.f_tile_1119(16, 8, 3); let t16: Ta<f32> = self.f_tile_1119(40, 6, 71); let t17: Ta<f32> = self.f_f_1117(); let t18: Arr<f64> = Arr::<f64>::of(vec![]); let t19: Ta<i16> = Ta::<i16>::new(8192.0); let t20: Ta<i16> = Ta::<i16>::new(8192.0); let t21: Ta<i16> = Ta::<i16>::new(8192.0); let t22: Ta<f32> = self.f_f_1117(); let t23: Ta<u8> = Ta::<u8>::new(8192.0); R::new(S17 { m_: JC::new(t0), z_: JC::new(t1), A_: JC::new(t2), B_: JC::new(t3), U_: JC::new(t4), K_: JC::new(t5), M_: JC::new(t6), sn_: JC::new(t7), ha_: JC::new(t8), sl_: JC::new(t9), fl_: JC::new(t10), pd_: JC::new(t11), ph_: JC::new(t12), p2_: JC::new(t13), wl_: JC::new(t14), N_: JC::new(t15), S_: JC::new(t16), lv_: JC::new(t17), sky_: JC::new(t18), u_: JC::new(t19), v_: JC::new(t20), mi_: JC::new(t21), ed_: JC::new(t22), cv_: JC::new(t23) }) });;
        y_7232 = 0;;
        'l1: while (y_7232 < 64) {
            x_7231 = 0;;
            'l2: while (x_7231 < 128) {
                i_7233 = ((y_7232 * 128) + x_7231);;
                m_7240 = 0;
                z_7241 = 1.0;
                A_7242 = 0.0;
                B_7243 = 0.0;
                U_7244 = 0.0;
                K_7245 = 0.0;
                M_7246 = 0.0;
                sn_7247 = 9.0;
                ha_7248 = 9.0;
                sl_7249 = 9.0;
                fl__7250 = 9.0;
                pd_7251 = 9.0;
                wl_7252 = (-1);
                st_7253 = 0.0;
                ed_7254 = 0.0;
                if (y_7232 >= 37) {
                    m_7240 = 2;;
                    z_7241 = m::max(0.04, (0.74 - (((y_7232 - 37) as f64) * 0.027)));;
                    a_7237 = self.f_pl_1108_0(&self.g_RIV_7145, y_7232);;
                    e_7239 = m::abs(((x_7231 as f64) - a_7237));;
                    d_7236 = (2.4 + (((y_7232 - 36) as f64) * 0.2));;
                    A_7242 = (0.56 - (0.1 * self.f_smooth01_150_0(e_7239, 14, 52)));;
                    B_7243 = (0.5 * m::exp((-((((((x_7231 - 77) * (x_7231 - 77)) as f64) / 260.0) + ((((y_7232 - 37) * (y_7232 - 37)) as f64) / 90.0))))));;
                    M_7246 = 0.3;;
                    b_7238 = m::sin(((((y_7232 as f64) * 1.25) + (1.8 * m::sin((((x_7231 as f64) * 0.055) + 1.0)))) + ((x_7231 as f64) * 0.045)));;
                    K_7245 = (if (b_7238 > 0.62) { 0.055 } else { (if (b_7238 < (-0.72)) { (-0.055) } else { 0.0 }) });;
                    st_7253 = (((y_7232 as f64) * 0.4) + ((x_7231 as f64) * 0.02));;
                    n_7234 = self.f_wnoise_616(((x_7231 as f64) * 0.12), ((y_7232 as f64) * 0.35));;
                    sn_7247 = (((0.16 + (0.3 * n_7234)) + (0.5 * self.f_smooth01_150_0(e_7239, 20, 50))) + (0.16 * self.f_smooth01_150_1(y_7232, 58, 64)));;
                    ha_7248 = (0.2 + (0.72 * self.f_wfbm_617(((x_7231 as f64) * 0.17), ((y_7232 as f64) * 0.5))));;
                    sl_7249 = (0.12 + (0.86 * self.f_wfbm_617((((x_7231 as f64) * 0.15) + 9.0), ((y_7232 as f64) * 0.55))));;
                    fl__7250 = m::max(0.03, (0.07 + (((e_7239 - (d_7236 * 0.4)) + ((self.f_wnoise_616(((x_7231 as f64) * 0.35), ((y_7232 as f64) * 0.6)) - 0.5) * 2.0)) / (11.0 + (((y_7232 - 36) as f64) * 1.9)))));;
                    if (fl__7250 > 0.5) {
                        fl__7250 = (0.5 + (0.14 * (1.0 - m::exp(((0.5 - fl__7250) * 3.0)))));;
                    }
                    a_2_10127 = ((((x_7231 - 83) as f64) + (((y_7232 - 53) as f64) * 0.7)) / 29.0);;
                    b_2_10145 = (((y_7232 as f64) - 53.4) / 8.4);;
                    a_3_10128 = ((m::sqrt(((a_2_10127 * a_2_10127) + (b_2_10145 * b_2_10145))) + ((self.f_wnoise_616((((x_7231 as f64) * 0.16) + 3.0), ((y_7232 as f64) * 0.3)) - 0.5) * 0.2)) + (0.05 * m::sin(((x_7231 as f64) * 0.24))));;
                    pd_7251 = a_3_10128;;
                    { let t24 = (self.g_G_7138.r().mi_.get()); let t25 = i_7233; let t26 = self.f_clamp_2_1(i64f(m::round((39.0 - (((y_7232 - 47) as f64) * 1.35)))), 2, 45); t24.seti(t25, t26); };
                    pr_7255 = (34.0 / ((y_7232 - 32) as f64));
                    { let t27 = (self.g_G_7138.r().u_.get()); let t28 = i_7233; let t29 = i64f(m::round((((((x_7231 as f64) - self.f_pl_1108_0(&self.g_RIV_7145, y_7232)) * pr_7255) * 1.8) + 400.0))); t27.seti(t28, t29); };
                    self.g_G_7138.r().v_.r().seti(i_7233, i64f(m::round((pr_7255 * 34.0))));;
                }
                n_3_10152 = 0;;
                'l3: while (n_3_10152 < self.g_WL_7143.len()) {
                    'c3: {
                        q_7235 = self.g_WL_7143.get(n_3_10152);;
                        e_3_10137 = self.f_pl_1108_0(&q_7235.e_.get(), y_7232);;
                        d_3_10142 = (if tr(q_7235.s_.get()) { ((x_7231 as f64) - e_3_10137) } else { (e_3_10137 - (x_7231 as f64)) });;
                        if tr(q_7235.all_.get()) {
                            d_3_10142 = (if ((x_7231 > 62) && (x_7231 < 92)) { (6.0 + (((x_7231 - 62) as f64) * 0.3)) } else { -1.0 });;
                        }
                        if ((d_3_10142 < 0.0) || ((y_7232 as f64) < self.call0(q_7235.r_.get(), (x_7231 as f64)))) {
                            break 'c3;
                        }
                        a_5_10130 = ((q_7235.f_.get() + (d_3_10142 * q_7235.g_.get())) + (0.7 * m::sin((((x_7231 as f64) * 0.4) + (n_3_10152 as f64)))));;
                        if ((y_7232 as f64) >= a_5_10130) {
                            break 'c3;
                        }
                        m_7240 = 1;;
                        z_7241 = q_7235.z_.get();;
                        wl_7252 = n_3_10152;;
                        fl__2_10121 = 9;;
                        pd_7251 = 9.0;;
                        ed_7254 = d_3_10142;;
                        dd_7256 = ((((x_7231 - 76).abs() as f64) * 0.5) + ((if (n_3_10152 < 3) { 16 } else { 21 }) as f64));
                        h_7257 = ((((33 - y_7232) as f64) / dd_7256) * (if (n_3_10152 < 3) { 4.4 } else { (if (n_3_10152 < 5) { 5.6 } else { 7.4 }) }));
                        X_7258 = (if tr(q_7235.s_.get()) { (127 - x_7231) } else { x_7231 });
                        sw_7259 = ((1.15 * m::sin(((((X_7258 as f64) * 0.085) + ((y_7232 as f64) * 0.055)) + ((n_3_10152 as f64) * 1.3)))) + (0.7 * m::sin(((((X_7258 as f64) * 0.16) - ((y_7232 as f64) * 0.1)) + ((n_3_10152 as f64) * 2.1)))));
                        sc_7260 = (m::cos(((((X_7258 as f64) * 0.085) + ((y_7232 as f64) * 0.055)) + ((n_3_10152 as f64) * 1.3))) + (0.6 * m::cos(((((X_7258 as f64) * 0.16) - ((y_7232 as f64) * 0.1)) + ((n_3_10152 as f64) * 2.1)))));
                        st_7253 = ((h_7257 + sw_7259) + ((n_3_10152 as f64) * 0.7));;
                        b_4_10147 = (st_7253 - (i64f(m::floor(st_7253)) as f64));;
                        if (n_3_10152 < 3) {
                            sw_7259 = (sw_7259 * 0.7);;
                        }
                        K_7245 = (if (b_4_10147 < 0.16) { 0.075 } else { (if (b_4_10147 < 0.5) { 0.02 } else { (if (b_4_10147 < 0.84) { (-0.02) } else { (-0.075) }) }) });;
                        A_7242 = ((((0.36 + (0.13 * sc_7260)) + (0.3 * m::exp(((-d_3_10142) / ((if (n_3_10152 > 4) { 7 } else { 5 }) as f64))))) + (0.1 * (1.0 - ((y_7232 as f64) / 45.0)))) + (if (n_3_10152 == 0) { 0.24 } else { (if (n_3_10152 < 3) { 0.12 } else { 0.0 }) }));;
                        if (n_3_10152 > 4) {
                            A_7242 = (A_7242 + (0.06 - (0.16 * self.f_smooth01_150_0(d_3_10142, 14, 60))));;
                        }
                        if ((d_3_10142 < 1.3) && (n_3_10152 != 0)) {
                            A_7242 = (A_7242 + 0.12);;
                        }
                        e_4_10138 = m::sqrt(((((x_7231 - 78) * (x_7231 - 78)) as f64) + ((((y_7232 - 27) * (y_7232 - 27)) as f64) * 1.3)));;
                        B_7243 = ((m::exp(((-e_4_10138) / ((if (n_3_10152 == 0) { 30 } else { (if (n_3_10152 < 3) { 17 } else { 24 }) }) as f64))) * (if (n_3_10152 == 0) { 0.92 } else { 0.8 })) * (0.86 + (0.24 * sc_7260)));;
                        a_6_10131 = (if tr(q_7235.s_.get()) { 7.0 } else { (24.0 - (((60 - x_7231) as f64) * 0.1)) });;
                        U_7244 = (if (n_3_10152 == 0) { 0.35 } else { (((if ((y_7232 as f64) < (a_6_10131 + (2.2 * m::sin((((X_7258 as f64) * 0.13) + (n_3_10152 as f64)))))) { 1.0 } else { (if ((y_7232 as f64) < ((a_6_10131 + 3.0) + (2.2 * m::sin((((X_7258 as f64) * 0.13) + (n_3_10152 as f64)))))) { 0.55 } else { 0.0 }) }) * (if tr(q_7235.s_.get()) { 0.5 } else { 0.8 })) * (0.8 + (0.25 * sc_7260))) });;
                        M_7246 = ((((0.5 + (0.4 * m::exp(((-d_3_10142) / 12.0)))) * self.f_smooth01_150_1(y_7232, (-6), 40)) * (if (n_3_10152 == 0) { 0.3 } else { 1.0 })) * (0.8 + (0.3 * sc_7260)));;
                        a_7_10132 = ((q_7235.f_.get() + (d_3_10142 * q_7235.g_.get())) - (y_7232 as f64));;
                        if (a_7_10132 < 2.5) {
                            A_7242 = (A_7242 - 0.07);;
                        }
                        sn_7247 = (if (((b_4_10147 < 0.36) && (sc_7260 < 0.75)) && (d_3_10142 < 60.0)) { ((((0.7 + (b_4_10147 * 0.8)) + (0.75 * (self.f_wnoise_616((((X_7258 as f64) * 0.07) + ((n_3_10152 * 3) as f64)), ((i64f(m::floor(st_7253)) as f64) * 1.7)) - 0.3))) + (if ((i32i(i64f(m::floor(st_7253))) & i32i(1)) != 0) { 0.35 } else { 0.0 })) - (if ((y_7232 as f64) < (self.call0(q_7235.r_.get(), (x_7231 as f64)) + 1.6)) { 0.5 } else { 0.0 })) } else { 9.0 });;
                        if ((n_3_10152 == 0) && ((y_7232 as f64) < (self.call0(q_7235.r_.get(), (x_7231 as f64)) + 1.7))) {
                            sn_7247 = 0.15;;
                        }
                        if (((n_3_10152 == 1) || (n_3_10152 == 2)) && ((y_7232 as f64) < (self.call0(q_7235.r_.get(), (x_7231 as f64)) + 1.7))) {
                            sn_7247 = 0.15;;
                        }
                        ha_7248 = (if (sn_7247 < 9.0) { (sn_7247 + 0.24) } else { 9.0 });;
                        sl_7249 = (if (sn_7247 < 9.0) { (sn_7247 + 0.16) } else { 9.0 });;
                        fl__7250 = (0.6 + (m::max(0.0, a_7_10132) / (3.0 + ((1.0 - q_7235.z_.get()) * 19.0))));;
                        self.g_G_7138.r().mi_.r().seti(i_7233, 0);;
                        if (y_7232 > 36) {
                            pr_3_10154 = (34.0 / ((y_7232 - 32) as f64));;
                            { let t30 = (self.g_G_7138.r().u_.get()); let t31 = i_7233; let t32 = i64f(m::round((((((x_7231 as f64) - self.f_pl_1108_0(&self.g_RIV_7145, y_7232)) * pr_3_10154) * 1.8) + 400.0))); t30.seti(t31, t32); };
                            self.g_G_7138.r().v_.r().seti(i_7233, i64f(m::round((pr_3_10154 * 34.0))));;
                        } else {
                            self.g_G_7138.r().u_.r().seti(i_7233, (400 + x_7231));;
                            self.g_G_7138.r().v_.r().seti(i_7233, (280 + (x_7231 * 5)));;
                        }
                    }
                    n_3_10152 = n_3_10152 + 1;
                }
                a_8_10133 = ((27.0 + ((0.9 * m::sin(((x_7231 as f64) * 0.2))) * self.f_smooth01_150_1((46 - x_7231), 2, 12))) + (if (x_7231 < 22) { (((22 - x_7231) as f64) * 0.2) } else { 0.0 }));;
                d_4_10143 = (46.8 - (x_7231 as f64));;
                if ((((d_4_10143 > 0.0) && (x_7231 > 7)) && ((y_7232 as f64) >= a_8_10133)) && ((y_7232 as f64) < ((a_8_10133 + (5.0 * self.f_smooth01_150_1(x_7231, 6, 22))) + 0.4))) {
                    b_5_10148 = ((y_7232 as f64) - a_8_10133);;
                    m_7240 = (if (b_5_10148 < 1.8) { 2 } else { 1 });;
                    wl_7252 = 8;;
                    z_7241 = 0.1;;
                    pd_7251 = { let a_ = 9.0; fl__7250 = a_; a_ };;
                    K_7245 = 0.0;;
                    ed_7254 = d_4_10143;;
                    A_7242 = (if (b_5_10148 < 1.0) { 0.74 } else { (if (b_5_10148 < 1.8) { 0.6 } else { (if (b_5_10148 < 3.0) { 0.4 } else { 0.26 }) }) });;
                    B_7243 = (if (b_5_10148 < 1.8) { 0.2 } else { 0.06 });;
                    U_7244 = 0.0;;
                    M_7246 = (if (b_5_10148 < 1.8) { 0.7 } else { 0.35 });;
                    sn_7247 = (if (b_5_10148 < 1.8) { 0.2 } else { 9.0 });;
                    ha_7248 = (if (b_5_10148 < 1.0) { (0.3 + (0.5 * self.f_hsh_615_1((i32i(x_7231) >> (1 & 31))))) } else { 9.0 });;
                    sl_7249 = (if (b_5_10148 < 1.8) { 0.35 } else { 9.0 });;
                    if (d_4_10143 < 1.5) {
                        A_7242 = (A_7242 + 0.12);;
                    }
                }
                a_9_10134 = ((21.0 - (((x_7231 - 101) as f64) * 0.05)) + (0.8 * m::sin(((x_7231 as f64) * 0.24))));;
                d_5_10144 = ((x_7231 as f64) - 99.6);;
                if ((((d_5_10144 > 0.0) && (x_7231 < 124)) && ((y_7232 as f64) >= a_9_10134)) && ((y_7232 as f64) < ((a_9_10134 + (4.6 * self.f_smooth01_150_1((124 - x_7231), 0, 12))) + 0.4))) {
                    b_6_10149 = ((y_7232 as f64) - a_9_10134);;
                    m_7240 = (if (b_6_10149 < 1.8) { 2 } else { 1 });;
                    wl_7252 = 8;;
                    z_7241 = 0.12;;
                    pd_7251 = { let a_ = 9.0; fl__7250 = a_; a_ };;
                    K_7245 = 0.0;;
                    ed_7254 = d_5_10144;;
                    A_7242 = (if (b_6_10149 < 1.0) { 0.72 } else { (if (b_6_10149 < 1.8) { 0.58 } else { (if (b_6_10149 < 3.0) { 0.38 } else { 0.24 }) }) });;
                    B_7243 = (if (b_6_10149 < 1.8) { 0.24 } else { 0.08 });;
                    U_7244 = 0.0;;
                    M_7246 = (if (b_6_10149 < 1.8) { 0.7 } else { 0.35 });;
                    sn_7247 = (if (b_6_10149 < 1.8) { 0.2 } else { 9.0 });;
                    ha_7248 = (if (b_6_10149 < 1.0) { (0.3 + (0.5 * self.f_hsh_615_1((i32i(x_7231) >> (1 & 31))))) } else { 9.0 });;
                    sl_7249 = (if (b_6_10149 < 1.8) { 0.35 } else { 9.0 });;
                }
                a_10_10135 = ((50.5 + (m::sq(((0.max((112 - x_7231)) as f64) / 7.0)) * 2.4)) + (0.6 * m::sin(((x_7231 as f64) * 0.3))));;
                if (((x_7231 > 101) && ((y_7232 as f64) >= a_10_10135)) && ((y_7232 as f64) < (60.5 + (0.8 * m::sin(((x_7231 as f64) * 0.4)))))) {
                    b_7_10150 = ((y_7232 as f64) - a_10_10135);;
                    m_7240 = 1;;
                    wl_7252 = 9;;
                    z_7241 = 0.05;;
                    pd_7251 = 9.0;;
                    ed_7254 = ((x_7231 - 101) as f64);;
                    e_5_10139 = ((b_7_10150 + (1.2 * m::sin(((x_7231 as f64) * 0.11)))) / 3.1);;
                    e_5_10139 = (e_5_10139 - (i64f(m::floor(e_5_10139)) as f64));;
                    K_7245 = (if (e_5_10139 < 0.24) { 0.05 } else { (if (e_5_10139 > 0.75) { (-0.05) } else { 0.0 }) });;
                    A_7242 = (if (b_7_10150 < 1.2) { 0.74 } else { (if (b_7_10150 < 2.4) { 0.6 } else { (0.46 - (b_7_10150 * 0.02)) }) });;
                    B_7243 = 0.1;;
                    U_7244 = 0.0;;
                    M_7246 = (if (b_7_10150 < 2.4) { 0.7 } else { 0.45 });;
                    sn_7247 = (if (b_7_10150 < 2.6) { (0.24 + (b_7_10150 * 0.08)) } else { 9.0 });;
                    ha_7248 = (if (b_7_10150 < 1.4) { (0.35 + (0.4 * self.f_hsh_615_1((i32i(x_7231) >> (1 & 31))))) } else { 9.0 });;
                    sl_7249 = (if (b_7_10150 < 2.0) { 0.4 } else { 9.0 });;
                    fl__7250 = (0.66 + (((60 - y_7232) as f64) * 0.055));;
                    self.g_G_7138.r().mi_.r().seti(i_7233, 0);;
                }
                self.g_G_7138.r().m_.r().seti(i_7233, m_7240);;
                self.g_G_7138.r().z_.r().set(i_7233, z_7241);;
                self.g_G_7138.r().A_.r().set(i_7233, A_7242);;
                self.g_G_7138.r().B_.r().set(i_7233, B_7243);;
                self.g_G_7138.r().U_.r().set(i_7233, U_7244);;
                self.g_G_7138.r().K_.r().set(i_7233, K_7245);;
                self.g_G_7138.r().M_.r().set(i_7233, M_7246);;
                self.g_G_7138.r().sn_.r().set(i_7233, sn_7247);;
                self.g_G_7138.r().ha_.r().set(i_7233, ha_7248);;
                self.g_G_7138.r().sl_.r().set(i_7233, sl_7249);;
                self.g_G_7138.r().fl_.r().set(i_7233, fl__7250);;
                self.g_G_7138.r().pd_.r().set(i_7233, pd_7251);;
                self.g_G_7138.r().wl_.r().seti(i_7233, wl_7252);;
                self.g_G_7138.r().ed_.r().set(i_7233, ed_7254);;
                e_6_10140 = m::sqrt(((((x_7231 - 76) * (x_7231 - 76)) + ((y_7232 - 30) * (y_7232 - 30))) as f64));;
                { let t33 = (self.g_G_7138.r().ph_.get()); let t34 = i_7233; let t35 = self.f_m1_619_0(i64f(m::round(((((-e_6_10140) * 4.6) + (st_7253 * 26.0)) + ((if (x_7231 < 76) { 90 } else { 0 }) as f64)))), 256); t33.set(t34, t35); };
                { let t36 = (self.g_G_7138.r().p2_.get()); let t37 = i_7233; let t38 = self.f_m1_619_0(i64f(m::round(((st_7253 * 64.0) + (e_6_10140 * 1.4)))), 256); t36.set(t37, t38); };
                if !(m_7240 != 0) {
                    let _ = self.g_G_7138.r().sky_.r().push((i_7233 as f64));
                }
                x_7231 = x_7231 + 1;
            }
            y_7232 = y_7232 + 1;
        }
    }

    fn f_setup_1122(&self, s_7293: &R<S6>, sc_7294: Sym, n_7295: i64) {
        s_7293.first_.set(true);;
        s_7293.wt_.set(Ta::<f64>::new(12.0));;
        s_7293.wt_.r().seti({ let x_ = sc_7294; self.g_WX_7127.index_by(|y| *y == x_) }, 1);;
        s_7293.hw_.set(Ta::<f64>::new(3.0));;
        s_7293.hw_.r().seti(n_7295, 1);;
        s_7293.g_.set(<NMap<f64>>::of());;
        self.g_UPS_7132.clone().for_each(|b0_: Sym, b1_: i64| { let mut q_7296: Sym = b0_;         s_7293.g_.r().set((q_7296.0 as f64), ({ let t0 = self.g_NUM_7128.dg(sc_7294).dg(q_7296); if tr(t0) { t0 } else { 0.0 } } + 1e-9));;
 });
        s_7293.sc_.set(sc_7294);;
        s_7293.hr_.set((n_7295 as f64));;
        s_7293.ka_.set(99.001);;
        s_7293.cv_.set(6.001);;
        s_7293.ft_.set(1.001);;
        s_7293.cy_.set(0.001);;
        s_7293.bp_.set((2.8 + 1e-9));;
        s_7293.dd_.set(1e-9);;
        s_7293.wp_.set(1e-9);;
        s_7293.et_.set(8.001);;
        s_7293.ev_.set(<R<S13>>::u());;
        s_7293.gt_.set((0.2 + 1e-9));;
        s_7293.hp_.set((0.6 + 1e-9));;
        s_7293.fo_.set(1e-9);;
        s_7293.rg_.set(Arr::<Arr<f64>>::of(vec![]));;
        s_7293.ne_.set(0.0);;
    }

    fn f_ease__1124(&self, w_7297: &Ta<f64>, n_7298: i64, dt_7299: f64, T_7300: i64) {
        let mut z_7301: i64 = 0;
        let mut t_7302: f64 = f64::NAN;
        let mut i_7303: f64 = f64::NAN;
        if (w_7297.get(n_7298) >= 1.0) {
            return;
        }
        t_7302 = m::min(1.0, (w_7297.get(n_7298) + (dt_7299 / (T_7300 as f64))));
        i_7303 = ((1.0 - t_7302) / (1.0 - w_7297.get(n_7298)));
        z_7301 = 0;;
        'l1: while (z_7301 < w_7297.len()) {
            { let t0 = z_7301; let t1 = w_7297.get(t0); let t2 = (t1 * i_7303); w_7297.set(t0, t2);  };
            z_7301 = z_7301 + 1;
        }
        w_7297.set(n_7298, t_7302);;
    }

    fn f_ground_1125(&self, s_7304: &R<S6>, sc_7305: Sym, dt_7306: f64) {
        let mut i_7307: i64 = 0;
        let mut q_7308: Sym = Sym(0);
        let mut v_7309: f64 = f64::NAN;
        let mut t_7310: f64 = f64::NAN;
        i_7307 = 0;;
        'l1: while (i_7307 < self.g_UPS_7132.len()) {
            q_7308 = self.g_UPS_7132.get(i_7307);;
            v_7309 = s_7304.g_.r().get((q_7308.0 as f64));;
            t_7310 = { let t0 = self.g_NUM_7128.dg(sc_7305).dg(q_7308); if tr(t0) { t0 } else { 0.0 } };;
            if (((q_7308 == Sym(138)) && s_7304.ev_.get().some()) && ((s_7304.ev_.r().n_.get() == Sym(139)) || (s_7304.ev_.r().n_.get() == Sym(140)))) {
                t_7310 = m::max(t_7310, m::min(v_7309, 0.17));;
            }
            if ((s_7304.ka_.get() > self.g_COME_7131.dg(q_7308)) || ((v_7309 > t_7310) && (s_7304.ka_.get() > 2.0))) {
                v_7309 = (if (v_7309 < t_7310) { m::min(t_7310, (v_7309 + (dt_7306 / self.g_UP_7130.dg(q_7308)))) } else { m::max(t_7310, (v_7309 - ((dt_7306 / self.g_UP_7130.dg(q_7308)) * (if (q_7308 == Sym(138)) { 1.3 } else { 1.0 })))) });;
            }
            { let t1 = s_7304.g_.get(); let t2 = q_7308; let t3 = { let t4 = q_7308; let t5 = v_7309; self.g_P_7150.ds(t4, t5); t5 }; t1.set((t2.0 as f64), t3); };
            i_7307 = i_7307 + 1;
        }
    }

    fn f_m1_619_1(&self, v_4060: f64, n_4061: i64) -> f64 {
        let mut v_2_9131: f64 = f64::NAN;
        v_2_9131 = (v_4060 % (n_4061 as f64));;
        return (if (v_2_9131 < 0.0) { (v_2_9131 + (n_4061 as f64)) } else { v_2_9131 });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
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

    fn f_make_595(&self, c_3777: &R<S23>) -> R<S14> {
        let mut f_3778: R<S14> = <R<S14>>::u();
        f_3778 = R::new(S14 { m_: JC::new(<R<S24>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(144)) { 1.0 } else { (if (c_3777.size_.get() == Sym(145)) { 0.66 } else { (if (c_3777.size_.get() == Sym(142)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8957: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8957 = (K_3783 - 1);;
        'l2: while (i_2_8957 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8957) * ((i_2_8957 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8957);;
            o_3795.set(i_2_8957, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8957 = i_2_8957 - 1;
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
        let mut j_2_8941: i64 = 0;
        let mut f_2_8942: f64 = f64::NAN;
        let mut g_2_8943: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8942 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8943 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8941 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8942)) + (l_g_NZ_3703.get((a_3745 + j_2_8941)) * f_2_8942)) * (1.0 - g_2_8943)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8942)) + (l_g_NZ_3703.get((b_3746 + j_2_8941)) * f_2_8942)) * g_2_8943));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S14>) {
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
        let mut m_3824: R<S24> = <R<S24>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8960: i64 = 0;
        let mut y_3_8961: i64 = 0;
        let mut y_4_8962: i64 = 0;
        let mut y_5_8963: i64 = 0;
        let mut y_6_8964: i64 = 0;
        let mut x_3_8966: i64 = 0;
        let mut x_4_8967: i64 = 0;
        let mut x_5_8968: i64 = 0;
        let mut d_3_8970: f64 = f64::NAN;
        let mut c_3_8972: i64 = 0;
        let mut c_4_8973: i64 = 0;
        let mut c_5_8974: i64 = 0;
        let mut b_3_8976: f64 = f64::NAN;
        let mut a_3_8978: f64 = f64::NAN;
        let mut a_4_8979: f64 = f64::NAN;
        let mut i_3_8981: i64 = 0;
        let mut i_4_8982: i64 = 0;
        let mut i_5_8983: i64 = 0;
        let mut p_3_8985: i64 = 0;
        let mut p_4_8986: f64 = f64::NAN;
        let mut j_3_8988: i64 = 0;
        let mut j_4_8989: i64 = 0;
        let mut q_3_8991: i64 = 0;
        let mut q_4_8992: f64 = f64::NAN;
        let mut g_3_8994: i64 = 0;
        let mut g_4_8995: f64 = f64::NAN;
        let mut g_5_8996: f64 = f64::NAN;
        let mut g_6_8997: f64 = f64::NAN;
        let mut g_7_8998: f64 = f64::NAN;
        let mut g_8_8999: f64 = f64::NAN;
        let mut e_3_9001: f64 = f64::NAN;
        let mut e_4_9002: R<S25> = <R<S25>>::u();
        let mut hi_3_9005: f64 = f64::NAN;
        let mut lo_3_9007: f64 = f64::NAN;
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
                g_3_8994 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8994, (a_3813 / d_3816));;
                    H_3822.set(g_3_8994, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8994, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_9001 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_9001 > 1.01) {
            i_3_8981 = 0;;
            'l5: while (i_3_8981 < A_3821.len()) {
                { let t0 = i_3_8981; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8981) - 0.45) * e_3_9001)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8981; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8981) - 0.4) * e_3_9001)), 0, 1); U_3823.set(t2, t3); };
                i_3_8981 = i_3_8981 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S24 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S25>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8966 = 0;;
        'l6: while (x_3_8966 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8966; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8966; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8960 = 0;;
            'l7: while (y_2_8960 < h_3806) {
                if (A_3821.get(((((y_2_8960 + 1) * s_3807) + x_3_8966) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8966) < 0) {
                        m_3824.ty_.r().seti(x_3_8966, y_2_8960);;
                    }
                    m_3824.by_.r().seti(x_3_8966, y_2_8960);;
                }
                y_2_8960 = y_2_8960 + 1;
            }
            x_3_8966 = x_3_8966 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S25>>::of(vec![]));;
        i_4_8982 = 0;;
        'l8: while (i_4_8982 < 2) {
            c_3_8972 = 0;; y_3_8961 = 1;;
            'l9: while (y_3_8961 <= h_3806) {
                if (A_3821.get(((y_3_8961 * s_3807) + (if (i_4_8982 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8972 = c_3_8972 + 1;
                }
                y_3_8961 = y_3_8961 + 1;
            }
            q_3_8991 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8982; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8972 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8972 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_9002 = R::new(S25 { p_: JC::new(Ta::<i32>::new(((q_3_8991 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8991 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8991 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8991 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_9002.clone());
            d_3_8970 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8982 * 40) as f64));;
            x_4_8967 = 0;;
            'l10: while (x_4_8967 < q_3_8991) {
                u_3802 = (((x_4_8967 as f64) + 0.5) / (q_3_8991 as f64));;
                j_3_8988 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8967 as f64) * 1.35)))));;
                if (i_4_8982 != 0) {
                    j_3_8988 = ((w_3805 - 1) - j_3_8988);;
                }
                g_4_8995 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8978 = self.f_cl_590_1((m::pow(g_4_8995, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8967 as f64) * 0.17) / sx_3803) + d_3_8970), 3.0) * 2.0) + self.f_nz_591(((((x_4_8967 as f64) * 0.45) / sx_3803) + d_3_8970), 9.0))))), 0.05, 1);;
                a_4_8979 = (1.0 - ((1.0 - a_3_8978) * m::min(1.0, ((x_4_8967 as f64) / 3.0))));;
                b_3_8976 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8967 as f64) * 0.09) / sx_3803) + d_3_8970), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8962 = (h_3806 - 1);;
                'l11: while (y_4_8962 >= 0) {
                    if (A_3821.get(((((y_4_8962 + 1) * s_3807) + j_3_8988) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8962 as f64);;
                        }
                        lo_3826 = (y_4_8962 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8962 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8962 = y_4_8962 - 1;
                }
                if ((x_4_8967 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8967 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_9002.m_.r().set(x_4_8967, (0.85 * m::min(1.0, (((x_4_8967 + 1) as f64) / 4.0))));;
                y_5_8963 = 0;;
                'l12: while (y_5_8963 < h_3806) {
                    'c12: {
                        g_5_8996 = (b_3_8976 + ((((y_5_8963 as f64) + 0.5) - b_3_8976) / (if ((y_5_8963 as f64) < b_3_8976) { a_4_8979 } else { (0.2 + (0.8 * a_4_8979)) })));;
                        p_3_8985 = i64f(m::floor(g_5_8996));;
                        if (((p_3_8985 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8985 > (-5))) {
                            p_3_8985 = 0;;
                        }
                        c_4_8973 = ((y_5_8963 * q_3_8991) + x_4_8967);;
                        if ((p_3_8985 < 0) || (p_3_8985 >= h_3806)) {
                            e_4_9002.k_.r().seti(c_4_8973, 0);;
                            break 'c12;
                        }
                        e_4_9002.p_.r().seti(c_4_8973, ((p_3_8985 * w_3805) + j_3_8988));;
                        g_6_8997 = ((0.5 + (self.f_nz_591((((((x_4_8967 as f64) * 0.1) / sx_3803) + ((y_5_8963 as f64) * 0.05)) + d_3_8970), ((((y_5_8963 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8967 as f64) * 0.31) / sx_3803) + d_3_8970), ((((y_5_8963 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_9002.k_.get(); let t15 = c_4_8973; let t16 = self.f_cl_590_0((((g_6_8997 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8985 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_9002.k_.get(); let t18 = c_4_8973; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8967 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8998 = self.f_cl_590_0((((p_3_8985 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_9002.v_.get(); let t22 = c_4_8973; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8998)) + (0.4 * self.f_nz_591(((((x_4_8967 as f64) * 0.13) / sx_3803) + d_3_8970), ((((y_5_8963 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8982 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8963 = y_5_8963 + 1;
                }
                x_4_8967 = x_4_8967 + 1;
            }
            i_4_8982 = i_4_8982 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8983 = 0;;
        'l13: while (i_5_8983 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8983)) {
                y_6_8964 = 0;;
                'l14: while (y_6_8964 < h_3806) {
                    'c14: {
                        x_5_8968 = 0;;
                        'l15: while ((x_5_8968 < w_3805) && (A_3821.get((((y_6_8964 + 1) * s_3807) + (if (i_5_8983 != 0) { (w_3805 - x_5_8968) } else { (x_5_8968 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8964 * w_3805) + (if (i_5_8983 != 0) { ((w_3805 - 1) - x_5_8968) } else { x_5_8968 })), 1);;
                            x_5_8968 = x_5_8968 + 1;
                        }
                        if (x_5_8968 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8989 = 0;;
                        'l16: while ((j_4_8989 < 26) && ((x_5_8968 + j_4_8989) < w_3805)) {
                            c_5_8974 = (if (i_5_8983 != 0) { (((w_3805 - 1) - x_5_8968) - j_4_8989) } else { (x_5_8968 + j_4_8989) });;
                            g_8_8999 = ((0.45 + (self.f_nz_591(((((c_5_8974 as f64) * 0.09) / sx_3803) + ((i_5_8983 * 40) as f64)), ((((y_6_8964 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8974 as f64) * 0.3) / sx_3803), ((((y_6_8964 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8964 * w_3805) + c_5_8974); let t26 = m::max(m_3824.F_.r().get(((y_6_8964 * w_3805) + c_5_8974)), (1.0 - self.f_cl_590_0((((j_4_8989 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8999, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8964 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8974 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8964 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8989 = j_4_8989 + 1;
                        }
                    }
                    y_6_8964 = y_6_8964 + 1;
                }
            }
            i_5_8983 = i_5_8983 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8986 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8992 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8986) + (((v3_3801 - 0.5) * q_4_8992) * 0.4)));;
        lo_3_9007 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_9005 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_9007 = { let a_ = f_3796.rest_.get(); hi_3_9005 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_9007, hi_3_9005))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S14>, w_3831: f64, t_3832: f64) -> R<S14> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S24> = <R<S24>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_9008: f64 = f64::NAN;
        let mut p_2_9009: i64 = 0;
        let mut p_3_9010: f64 = f64::NAN;
        let mut p_4_9011: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_9012: i64 = 0;
        let mut a_3_9013: f64 = f64::NAN;
        let mut u_2_9014: f64 = f64::NAN;
        let mut u_3_9015: f64 = f64::NAN;
        let mut u_4_9016: f64 = f64::NAN;
        let mut i_3_9018: i64 = 0;
        let mut k_3_9020: f64 = f64::NAN;
        let mut k_4_9021: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_9008 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_9008 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_9008) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_9008);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_9008);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_9008 < 0.004)) {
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
        if ((w_2_9008 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_9008 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_9012 = 0;;
            'l1: while (a_2_9012 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_9012 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_9009 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_9009 > 0) && ((p_2_9009 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_9009) - m_3838.ty_.r().geti(p_2_9009)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_9012 = a_2_9012 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_9010 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_9010) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_9010) as f64)) + (((m_3838.by_.r().getif(p_3_9010) - m_3838.ty_.r().getif(p_3_9010)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_9013 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_9011 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_9011 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_9018 = 0;;
            'l2: while (i_3_9018 < p_4_9011.len()) {
                'c2: {
                    u_2_9014 = (f_3830.ub_.get() - p_4_9011.at(i_3_9018)[0]);;
                    if (u_2_9014 < 0.0) {
                        break 'c2;
                    }
                    u_3_9015 = ((if (u_2_9014 < 0.07) { (u_2_9014 / 0.07) } else { m::exp(((-(u_2_9014 - 0.07)) * 4.2)) }) * p_4_9011.at(i_3_9018)[1]);;
                    if (u_3_9015 >= a_3_9013) {
                        a_3_9013 = u_3_9015;;
                        {  let t16 = ((if (((i_3_9018 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_9018) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_9018 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_9018 = i_3_9018 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_9016 = ((f_3830.ub_.get() - p_4_9011.at(1)[0]) - 0.03);;
                k_3_9020 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_9016 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_9016 < k_3_9020) { 1.0 } else { m::exp(((-(u_4_9016 - k_3_9020)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_9021 = (self.f_cl_590_0(((w_2_9008 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_9013 < 0.02) { 1e-9 } else { (a_3_9013 * k_4_9021) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_9021)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7794: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7795: Arr<f64> = <Arr<f64>>::u();
        a_2_7794 = self.f_C_1(&a_324);;
        b_2_7795 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7794.get(0) + ((b_2_7795.get(0) - a_2_7794.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7794.get(1) + ((b_2_7795.get(1) - a_2_7794.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7794.get(2) + ((b_2_7795.get(2) - a_2_7794.get(2)) * t_326)))) as f64)]);
    }

    fn f_hues_1126(&self, s_7311: &R<S6>) {
        let l_g_LV_7152 = self.g_LV_7152.sl();
        let l_g_WR_7153 = self.g_WR_7153.sl();
        let l_g_SR_7154 = self.g_SR_7154.sl();
        let mut i_7312: i64 = 0;
        let mut j_7313: i64 = 0;
        let mut z_7314: i64 = 0;
        let mut t_7315: [f64; 3] = <[f64; 3]>::u();
        let mut w_7316: f64 = f64::NAN;
        let mut c_7317: Arr<f64> = <Arr<f64>>::u();
        let mut b_7318: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut u_7319: f64 = f64::NAN;
        let mut fv_7320: [f64; 3] = <[f64; 3]>::u();
        let mut wd_7321: f64 = f64::NAN;
        let mut j_2_10167: i64 = 0;
        let mut j_3_10168: i64 = 0;
        let mut j_4_10169: i64 = 0;
        let mut j_5_10170: i64 = 0;
        let mut z_2_10171: i64 = 0;
        let mut z_3_10172: i64 = 0;
        let mut i_3_10174: i64 = 0;
        let mut i_4_10175: i64 = 0;
        let mut w_3_10177: f64 = f64::NAN;
        let mut w_4_10178: f64 = f64::NAN;
        let mut t_3_10182: Ta<f64> = <Ta<f64>>::u();
        let mut t_4_10183: f64 = f64::NAN;
        let mut t_5_10184: f64 = f64::NAN;
        let mut u_3_10186: f64 = f64::NAN;
        self.g_CUR_7151.set(Arr::<Arr<f64>>::of(vec![]));;
        j_7313 = 0;;
        'l1: while (j_7313 < 12) {
            let _ = self.g_CUR_7151.r().push(Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]));
            j_7313 = j_7313 + 1;
        }
        {  let t2 = {  let t1 = {  let t0 = 1e-9; l_g_LV_7152.set(2, t0); t0 }; l_g_LV_7152.set(1, t1); t1 }; l_g_LV_7152.set(0, t2); };
        z_7314 = 0;;
        'l2: while (z_7314 < 12) {
            i_7312 = 0;;
            'l3: while (i_7312 < 3) {
                'c3: {
                    w_7316 = (s_7311.wt_.r().get(z_7314) * s_7311.hw_.r().get(i_7312));;
                    if (w_7316 < 0.0008) {
                        break 'c3;
                    }
                    b_7318 = (self.g_LT_7133.dg(self.g_WX_7127.get(z_7314))).get(i_7312);;
                    j_2_10167 = 0;;
                    'l4: while (j_2_10167 < 12) {
                        c_7317 = self.g_CUR_7151.r().get(j_2_10167);;
                        t_7315 = b_7318.get(j_2_10167);;
                        {  let t3 = c_7317.get(0); let t4 = (t3 + (t_7315[0] * w_7316)); c_7317.set(0, t4);  };
                        {  let t5 = c_7317.get(1); let t6 = (t5 + (t_7315[1] * w_7316)); c_7317.set(1, t6);  };
                        {  let t7 = c_7317.get(2); let t8 = (t7 + (t_7315[2] * w_7316)); c_7317.set(2, t8);  };
                        j_2_10167 = j_2_10167 + 1;
                    }
                    t_3_10182 = self.g_LW_7135.dg(self.g_WX_7127.get(z_7314));;
                    j_3_10168 = 0;;
                    'l5: while (j_3_10168 < 3) {
                        { let t9 = j_3_10168; let t10 = l_g_LV_7152.get(t9); let t11 = (t10 + (t_3_10182.get(((i_7312 * 3) + j_3_10168)) * w_7316)); l_g_LV_7152.set(t9, t11);  };
                        j_3_10168 = j_3_10168 + 1;
                    }
                }
                i_7312 = i_7312 + 1;
            }
            z_7314 = z_7314 + 1;
        }
        fv_7320 = [186.0, 128.0, 255.0];
        wd_7321 = (1.0 - (0.1 * self.g_P_7150.d[15].get()));
        i_3_10174 = 0;;
        'l6: while (i_3_10174 < 20) {
            u_7319 = (((i_3_10174 as f64) / ((20 - 1) as f64)) * 4.0);;
            j_4_10169 = 3.min(i64f(m::floor(u_7319)));;
            t_4_10183 = (u_7319 - (j_4_10169 as f64));;
            z_2_10171 = 0;;
            'l7: while (z_2_10171 < 3) {
                w_3_10177 = (self.g_CUR_7151.r().at((5 + j_4_10169)).get(z_2_10171) + ((self.g_CUR_7151.r().at((6 + j_4_10169)).get(z_2_10171) - self.g_CUR_7151.r().at((5 + j_4_10169)).get(z_2_10171)) * t_4_10183));;
                w_3_10177 = (w_3_10177 * (wd_7321 + ((0.12 * self.g_P_7150.d[15].get()) * ((i_3_10174 as f64) / 20.0))));;
                w_3_10177 = (w_3_10177 + ((((vg(&fv_7320, z_2_10171) * (0.35 + ((0.65 * (i_3_10174 as f64)) / 20.0))) - w_3_10177) * self.g_P_7150.d[27].get()) * 0.66));;
                l_g_WR_7153.set(((i_3_10174 * 3) + z_2_10171), w_3_10177);;
                z_2_10171 = z_2_10171 + 1;
            }
            i_3_10174 = i_3_10174 + 1;
        }
        i_4_10175 = 0;;
        'l8: while (i_4_10175 < 20) {
            u_3_10186 = (((i_4_10175 as f64) / ((20 - 1) as f64)) * 3.0);;
            j_5_10170 = 2.min(i64f(m::floor(u_3_10186)));;
            t_5_10184 = (u_3_10186 - (j_5_10170 as f64));;
            z_3_10172 = 0;;
            'l9: while (z_3_10172 < 3) {
                w_4_10178 = (self.g_CUR_7151.r().at((6 + j_5_10170)).get(z_3_10172) + ((self.g_CUR_7151.r().at((7 + j_5_10170)).get(z_3_10172) - self.g_CUR_7151.r().at((6 + j_5_10170)).get(z_3_10172)) * t_5_10184));;
                w_4_10178 = (w_4_10178 + (((self.g_CUR_7151.r().at(10).get(z_3_10172) * (0.45 + ((0.55 * (i_4_10175 as f64)) / 20.0))) - w_4_10178) * 0.34));;
                w_4_10178 = (w_4_10178 * wd_7321);;
                w_4_10178 = (w_4_10178 + ((((vg(&fv_7320, z_3_10172) * (0.4 + ((0.6 * (i_4_10175 as f64)) / 20.0))) - w_4_10178) * self.g_P_7150.d[27].get()) * 0.4));;
                l_g_SR_7154.set(((i_4_10175 * 3) + z_3_10172), w_4_10178);;
                z_3_10172 = z_3_10172 + 1;
            }
            i_4_10175 = i_4_10175 + 1;
        }
        {  let t12 = self.f_mix_4(&self.g_CUR_7151.r().get(10), &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 + (0.35 * s_7311.hw_.r().get(0)))); self.g_PAL_7158.wh_.set(t12); };
        {  let t13 = self.f_mix_4(&self.g_CUR_7151.r().get(10), &self.g_CUR_7151.r().get(6), (0.42 + (0.1 * self.g_P_7150.d[24].get()))); self.g_PAL_7158.snS_.set(t13); };
        {  let t14 = self.f_mix_4(&self.g_CUR_7151.r().get(10), &self.g_CUR_7151.r().get(7), (0.2 + (0.1 * self.g_P_7150.d[24].get()))); self.g_PAL_7158.snM_.set(t14); };
        self.g_PAL_7158.snL_.set(self.g_PAL_7158.wh_.get());;
        {  let t15 = self.f_mix_4(&self.f_mix_4(&self.g_CUR_7151.r().get(5), &self.g_CUR_7151.r().get(1), 0.42), &self.g_CUR_7151.r().get(7), (self.g_P_7150.d[18].get() * 0.45)); self.g_PAL_7158.w0_.set(t15); };
        {  let t16 = self.f_mix_4(&self.f_mix_4(&self.g_CUR_7151.r().get(6), &self.g_CUR_7151.r().get(1), 0.6), &self.g_CUR_7151.r().get(7), (self.g_P_7150.d[18].get() * 0.42)); self.g_PAL_7158.w1_.set(t16); };
        {  let t17 = self.f_mix_4(&self.f_mix_4(&self.g_CUR_7151.r().get(10), &self.g_CUR_7151.r().get(9), (0.2 * self.g_P_7150.d[18].get())), &self.g_CUR_7151.r().get(1), (0.24 * self.g_P_7150.d[18].get())); self.g_PAL_7158.w3_.set(t17); };
        {  let t18 = self.f_mix_4(&self.f_mix_4(&self.g_PAL_7158.w1_.get(), &self.g_PAL_7158.w3_.get(), 0.55), &self.g_CUR_7151.r().get(7), (0.16 * self.g_P_7150.d[18].get())); self.g_PAL_7158.w2_.set(t18); };
    }

    fn f_state_1127(&self, k_7322: &R<S9>, s_7323: &R<S6>, o_7324: &R<S0>) -> Sym {
        let mut sc_7325: Sym = Sym(0);
        let mut n_7326: i64 = 0;
        let mut dt_7327: f64 = f64::NAN;
        let mut i_7328: i64 = 0;
        let mut j_7329: i64 = 0;
        let mut v_7330: f64 = f64::NAN;
        let mut a_7331: f64 = f64::NAN;
        let mut u_7332: f64 = f64::NAN;
        let mut i_2_10187: i64 = 0;
        let mut v_3_10189: f64 = f64::NAN;
        let mut v_4_10190: f64 = f64::NAN;
        sc_7325 = (if (o_7324.page_.get().some() && (self.g_NUM_7128.dg(o_7324.page_.get())).some()) { o_7324.page_.get() } else { (if (o_7324.wx_.get() == Sym(134)) { Sym(134) } else { (if (o_7324.wx_.get() == Sym(132)) { Sym(132) } else { (if (o_7324.wx_.get() == Sym(131)) { Sym(131) } else { (if (o_7324.wx_.get() == Sym(130)) { Sym(130) } else { (if (o_7324.wind_.get() > 22.0) { Sym(135) } else { Sym(133) }) }) }) }) }) });
        n_7326 = (if (o_7324.tod_.get() == Sym(136)) { 2 } else { (if (o_7324.tod_.get() == Sym(137)) { 1 } else { 0 }) });
        dt_7327 = k_7322.dt_.get();
        if !s_7323.wt_.get().some() {
            self.f_setup_1122(&s_7323, sc_7325, n_7326);
        }
        if (s_7323.sc_.get() != sc_7325) {
            s_7323.sc_.set(sc_7325);;
            s_7323.ka_.set(1e-9);;
            s_7323.et_.set(m::max((s_7323.et_.get() % 15.0), 6.001));;
        }
        s_7323.hr_.set((n_7326 as f64));;
        {  let t0 = s_7323.ka_.get(); let t1 = (t0 + dt_7327); s_7323.ka_.set(t1);  };
        self.f_ease__1124(&s_7323.wt_.get(), { let x_ = sc_7325; self.g_WX_7127.index_by(|y| *y == x_) }, dt_7327, 10);
        self.f_ease__1124(&s_7323.hw_.get(), n_7326, dt_7327, 12);
        i_7328 = 0;;
        'l1: while (i_7328 < self.g_KEYS_7129.len()) {
            v_7330 = 1e-12;;
            j_7329 = 0;;
            'l2: while (j_7329 < 12) {
                v_7330 = (v_7330 + (self.g_NV_7136.at(j_7329).get(i_7328) * s_7323.wt_.r().get(j_7329)));;
                j_7329 = j_7329 + 1;
            }
            self.g_P_7150.ds(self.g_KEYS_7129.get(i_7328), v_7330);;
            i_7328 = i_7328 + 1;
        }
        self.f_ground_1125(&s_7323, sc_7325, dt_7327);
        self.g_P_7150.d[25].set(s_7323.hw_.r().get(2));;
        self.g_P_7150.d[24].set((1.0 - s_7323.hw_.r().get(0)));;
        {  let t2 = s_7323.cy_.get(); let t3 = (t2 + (dt_7327 * ((1.0 + (0.7 * self.g_P_7150.d[3].get())) + (0.3 * self.g_P_7150.d[15].get())))); s_7323.cy_.set(t3);  };
        {  let t4 = s_7323.dd_.get(); let t5 = (t4 + (dt_7327 * (1.0 + (9.0 * self.g_P_7150.d[3].get())))); s_7323.dd_.set(t5);  };
        {  let t6 = s_7323.wp_.get(); let t7 = (t6 + (dt_7327 * ((9.0 + (10.0 * self.g_P_7150.d[17].get())) + (7.0 * self.g_P_7150.d[18].get())))); s_7323.wp_.set(t7);  };
        {  let t8 = s_7323.gt_.get(); let t9 = (t8 + (dt_7327 / 6.0)); s_7323.gt_.set(t9);  };
        {  let t10 = s_7323.bp_.get(); let t11 = (t10 + (dt_7327 * 0.075)); s_7323.bp_.set(t11);  };
        {  let t12 = s_7323.cv_.get(); let t13 = (t12 + dt_7327); s_7323.cv_.set(t13);  };
        {  let t14 = s_7323.fo_.get(); let t15 = (t14 + dt_7327); s_7323.fo_.set(t15);  };
        s_7323.bx_.set((73.0 + (15.0 * m::sin(s_7323.bp_.get()))));;
        v_3_10189 = self.f_m1_619_1(s_7323.cv_.get(), 21);;
        {  let t16 = (1.0 - ((self.g_P_7150.d[1].get() * self.f_smooth01_150_0(v_3_10189, 5, 8)) * (1.0 - self.f_smooth01_150_0(v_3_10189, 14, 17)))); self.g_P_7150.d[28].set(t16); };
        self.g_P_7150.d[26].set(((self.g_P_7150.d[0].get() * self.g_P_7150.d[28].get()) * ((s_7323.hw_.r().get(0) + (0.92 * s_7323.hw_.r().get(2))) + (0.08 * s_7323.hw_.r().get(1)))));;
        {  let t17 = self.f_clamp_2_2((s_7323.hp_.get() + ((if (self.g_P_7150.d[2].get() > 0.6) { dt_7327 } else { ((-dt_7327) * 0.4) }) / 18.0)), 0.5, 1); s_7323.hp_.set(t17); };
        {  let t18 = self.f_m1_619_1((s_7323.ft_.get() + dt_7327), 29); s_7323.ft_.set(t18); };
        a_7331 = 1e-9;;
        s_7323.fx_.set(78.0);;
        i_2_10187 = 0;;
        'l3: while (i_2_10187 < self.g_FLS_7162.len()) {
            u_7332 = (s_7323.ft_.get() - self.g_FLS_7162.at(i_2_10187)[0]);;
            if ((u_7332 >= 0.0) && (u_7332 < 2.4)) {
                v_4_10190 = ((if (u_7332 < 0.2) { (u_7332 / 0.2) } else { m::exp(((-(u_7332 - 0.2)) * 2.2)) }) * self.g_FLS_7162.at(i_2_10187)[2]);;
                if (v_4_10190 > a_7331) {
                    a_7331 = v_4_10190;;
                    s_7323.fx_.set(self.g_FLS_7162.at(i_2_10187)[1]);;
                    s_7323.fu_.set(u_7332);;
                    s_7323.fn__.set((i_2_10187 as f64));;
                }
            }
            i_2_10187 = i_2_10187 + 1;
        }
        if !s_7323.sfr_.get().some() {
            {  let t19 = self.f_make_595(&R::new(S23 { id_: Cell::new(Sym(141)), x0_: Cell::new(62.0), x1_: Cell::new(100.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(20.0), top_: Cell::new(0.0), base_: Cell::new(11.0), ground_: Cell::new(19.0), light_: Cell::new(-1.0), from_: Cell::new(1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.1), tint_: Cell::new(0.7), designs_: Cell::new(Sym(143)), free_: Cell::new([72.0, 92.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(142)) })); s_7323.sfr_.set(t19); };
        }
        let _ = self.f_step_599(&s_7323.sfr_.get(), self.f_smooth01_150_0(self.g_P_7150.d[8].get(), 0, 1), k_7322.t_.get());
        if (tr(s_7323.sfr_.r().on_.get()) && (self.g_P_7150.d[6].get() < 0.1)) {
            a_7331 = s_7323.sfr_.r().flash_.get();;
            s_7323.fx_.set(s_7323.sfr_.r().fx_.get());;
        }
        self.g_P_7150.d[27].set((a_7331 * (self.g_P_7150.d[8].get() + (0.8 * self.g_P_7150.d[6].get()))));;
        if (self.g_P_7150.d[27].get() < 0.015) {
            self.g_P_7150.d[27].set(1e-9);;
        }
        self.f_hues_1126(&s_7323);
        return sc_7325;
    }

    fn f_events_1156(&self, k_7638: &R<S9>, s_7639: &R<S6>) {
        let mut e_7640: R<S13> = <R<S13>>::u();
        let mut n_7641: Sym = Sym(0);
        e_7640 = s_7639.ev_.get();
        {  let t0 = s_7639.et_.get(); let t1 = (t0 + k_7638.dt_.get()); s_7639.et_.set(t1);  };
        if e_7640.clone().some() {
            {  let t2 = e_7640.t_.get(); let t3 = (t2 + k_7638.dt_.get()); e_7640.t_.set(t3);  };
            if (e_7640.t_.get() > self.g_DUR_7200.dg(e_7640.n_.get())) {
                {  let t4 = { let a_ = <R<S13>>::u(); e_7640 = a_.clone(); a_ }; s_7639.ev_.set(t4); };
            }
        }
        if (!e_7640.clone().some() && (s_7639.et_.get() > 11.0)) {
            s_7639.et_.set(1e-9);;
            n_7641 = (self.g_EV_7199.dg(s_7639.sc_.get())).getf((s_7639.ne_.get() % 4.0));;
            {  let t5 = s_7639.ne_.get(); let n_ = t5 + 1.0; s_7639.ne_.set(n_);  };
            if ((n_7641 == Sym(147)) && tr(s_7639.hr_.get())) {
                n_7641 = Sym(148);;
            }
            if ((s_7639.ka_.get() > 9.0) || s_7639.first_.get()) {
                s_7639.ev_.set(R::new(S13 { n_: Cell::new(n_7641), t_: Cell::new(1e-9), k_: Cell::new(s_7639.ne_.get()), w_: Cell::new((((self.g_P_7150.d[20].get() > 0.4) || (self.g_P_7150.d[21].get() > 0.3)) || (self.g_P_7150.d[22].get() > 0.4))), n8_: Cell::new((self.g_P_7150.d[25].get() > 0.5)) }));;
            }
        }
        s_7639.su_.set((if (s_7639.ev_.get().some() && (s_7639.ev_.r().n_.get() == Sym(149))) { (36.0 + (30.0 * m::pow((s_7639.ev_.r().t_.get() / 5.0), 1.6))) } else { -1.0 }));;
    }

    fn f_waves_1134(&self, s_7383: &R<S6>) {
        let l_g_WV_7156 = self.g_WV_7156.sl();
        let mut i_7384: i64 = 0;
        let mut u_7385: f64 = f64::NAN;
        let mut sh1_7386: f64 = f64::NAN;
        let mut u_2_10223: f64 = f64::NAN;
        sh1_7386 = (s_7383.cy_.get() * 21.0);
        i_7384 = 0;;
        'l1: while (i_7384 < 256) {
            u_7385 = (self.f_m1_619_1(((i_7384 as f64) + sh1_7386), 256) / 256.0);;
            u_2_10223 = (if (u_7385 < 0.34) { m::sin(((u_7385 / 0.34) * 3.141592653589793)) } else { ((-0.3) * m::sin((((u_7385 - 0.34) / 0.66) * 3.141592653589793))) });;
            l_g_WV_7156.set(i_7384, u_2_10223);;
            i_7384 = i_7384 + 1;
        }
    }

    fn f_sm__1120(&self, N_7282: &Ta<f32>, x_7283: f64, y_7284: f64) -> f64 {
        let mut xi_7285: i64 = 0;
        let mut yi_7286: i64 = 0;
        let mut u_7287: f64 = f64::NAN;
        let mut v_7288: f64 = f64::NAN;
        let mut a_7289: i64 = 0;
        let mut b_7290: i64 = 0;
        let mut z_7291: i64 = 0;
        xi_7285 = i64f(m::floor(x_7283));
        yi_7286 = i64f(m::floor(y_7284));
        u_7287 = (x_7283 - (xi_7285 as f64));
        v_7288 = (y_7284 - (yi_7286 as f64));
        a_7289 = i32i(i32i((i32i(yi_7286) & i32i(63))) << (8 & 31));
        b_7290 = i32i(i32i((i32i((yi_7286 + 1)) & i32i(63))) << (8 & 31));
        z_7291 = (i32i((xi_7285 + 1)) & i32i(255));
        xi_7285 = (i32i(xi_7285) & i32i(255));;
        return ((((N_7282.get((a_7289 + xi_7285)) * (1.0 - u_7287)) + (N_7282.get((a_7289 + z_7291)) * u_7287)) * (1.0 - v_7288)) + (((N_7282.get((b_7290 + xi_7285)) * (1.0 - u_7287)) + (N_7282.get((b_7290 + z_7291)) * u_7287)) * v_7288));
    }

    fn f_bl__1130(&self, c_7369: &Arr<f64>, d_7370: &Arr<f64>, a_7371: f64) {
        {  let t0 = c_7369.get(0); let t1 = (t0 + ((d_7370.get(0) - c_7369.get(0)) * a_7371)); c_7369.set(0, t1);  };
        {  let t2 = c_7369.get(1); let t3 = (t2 + ((d_7370.get(1) - c_7369.get(1)) * a_7371)); c_7369.set(1, t3);  };
        {  let t4 = c_7369.get(2); let t5 = (t4 + ((d_7370.get(2) - c_7369.get(2)) * a_7371)); c_7369.set(2, t5);  };
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S14>, hw_3877: &Ta<f64>, sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_9038: f64 = f64::NAN;
        let mut u_4_9040: f64 = f64::NAN;
        let mut n_2_9042: i64 = 0;
        let mut n_3_9043: i64 = 0;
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
                n_2_9042 = 0;;
                'l3: while (n_2_9042 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_9042), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_9042) * hw_3877.get(0)) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_9042) * hw_3877.get(1))) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_9042) * hw_3877.get(2))));;
                    n_2_9042 = n_2_9042 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_9038 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_9038)) + (self.f_lum_601(&b_3886) * u_2_9038)));;
                    n_3_9043 = 0;;
                    'l4: while (n_3_9043 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_9043) * (1.0 - u_2_9038)) + (b_3886.get(n_3_9043) * u_2_9038)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_9043); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_9043))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_9043 = n_3_9043 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_9040 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_9040)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_9040)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877.get(2))) - c_3880.get(23)) * u_4_9040)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S14>, hw_3843: &Ta<f64>) {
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
        let mut q_2_9025: f64 = f64::NAN;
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
                    q_2_9025 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_9025) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_9025 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_9025 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_9025 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_9025) * a_3862) + (H_3849.getf((q_2_9025 + 1.0)) * b_3863)) + (H_3849.getf((q_2_9025 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_9025 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_9025) * a_3862) + (U_3850.getf((q_2_9025 + 1.0)) * b_3863)) + (U_3850.getf((q_2_9025 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_9025 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3889: &R<S14>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S14>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Ta<u8>) {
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
                    n_3911 = m::min((r_3902[2] * m_3897.sy_.get()), ((self.f_gnd_603(&f_3891, (x_3900 + X_3895)) - y_3901) + 1.0));;
                    d_3906 = 0;;
                    'l3: while ((d_3906 as f64) < n_3911) {
                        'c3: {
                            xs_3907 = ((X_3895 + x_3900) - i64f(m::round(((((y_3901 + (d_3906 as f64)) - m_3897.Y_.get()) - (26.0 * m_3897.sy_.get())) * sl_3910))));;
                            if (((((((xs_3907 as f64) < f_3891.x0_.get()) || ((xs_3907 as f64) >= f_3891.x1_.get())) || ((y_3901 + (d_3906 as f64)) < f_3891.y0_.get())) || ((y_3901 + (d_3906 as f64)) >= f_3891.y1_.get())) || ((y_3901 + (d_3906 as f64)) >= bh_3894)) || (mask_3896.clone().some() && !(mask_3896.getif((((y_3901 + (d_3906 as f64)) * bw_3893) + (xs_3907 as f64))) != 0))) {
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S14>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S14>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Ta<u8>) {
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
        let mut lean_2_9061: f64 = f64::NAN;
        let mut run_2_9062: i64 = 0;
        let mut x_3_9064: i64 = 0;
        let mut k_3_9066: i64 = 0;
        let mut k_4_9067: f64 = f64::NAN;
        let mut k_5_9068: i64 = 0;
        let mut k_6_9069: i64 = 0;
        let mut k_7_9070: i64 = 0;
        let mut y0_3_9072: f64 = f64::NAN;
        let mut g_3_9074: f64 = f64::NAN;
        let mut n_3_9076: f64 = f64::NAN;
        let mut y_3_9079: f64 = f64::NAN;
        let mut y_4_9080: i64 = 0;
        let mut v_3_9082: f64 = f64::NAN;
        let mut v_4_9083: f64 = f64::NAN;
        let mut xx_2_9084: f64 = f64::NAN;
        let mut d_2_9085: i64 = 0;
        let mut i_3_9087: i64 = 0;
        let mut bn_3_9089: i64 = 0;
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
                    if (!mask_3918.clone().some() || (((mask_3918.getif(((y_3924 * bw_3916) + (x_3923 as f64))) != 0) && (mask_3918.getif((((y_3924 * bw_3916) + (x_3923 as f64)) + 2.0)) != 0)) && (mask_3918.getif((((y_3924 * bw_3916) + (x_3923 as f64)) - 2.0)) != 0))) {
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
        x_3_9064 = best_3939;;
        k_3_9066 = (x_3_9064 - X_3915);;
        y0_3_9072 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_9066) as f64));;
        g_3_9074 = self.f_gnd_603(&f_3914, x_3_9064);;
        f_3914.bx_.set((x_3_9064 as f64));;
        f_3914.by_.set(y0_3_9072);;
        n_3_9076 = (g_3_9074 - y0_3_9072);;
        lean_2_9061 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_9082 = 0.0;;
        run_2_9062 = 0;;
        xx_3941 = (x_3_9064 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_9079 = (y0_3_9072 - 3.0);;
        'l3: while (y_3_9079 < g_3_9074) {
            if ({ let o_ = run_2_9062; run_2_9062 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_9064 as f64))) > (3.0 + (n_3_9076 * 0.2))) { (if (xx_3941 > (x_3_9064 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_9067 = self.f_R_607(sd_3920, &r_3931);;
                v_3_9082 = (((d_3928 as f64) * (if (k_4_9067 < 0.3) { 0.2 } else { (if (k_4_9067 < 0.65) { 0.5 } else { (if (k_4_9067 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_9061);;
                run_2_9062 = (if ((v_3_9082 * v_3_9082) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_9082), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_9068 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_9079, (if (y_3_9079 < y0_3_9072) { (0.35 + (0.2 * ((y_3_9079 - y0_3_9072) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_9068 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_9068 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_9068) {
                    self.f_put_606(bn_3932, y_3_9079, (if (y_3_9079 < y0_3_9072) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_9068 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_9079, v_3_9082]);
            y_3_9079 = y_3_9079 + 1.0;
        }
        bn_3_9089 = (if (n_3_9076 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_9087 = 0;;
        'l5: while (i_3_9087 < bn_3_9089) {
            'c5: {
                k_6_9069 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_9087 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_9089 as f64))) * n_3_9076))));;
                if (k_6_9069 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_9069)[0];;
                by_3934 = S_3937.at(k_6_9069)[1];;
                d_2_9085 = (if ((i_3_9087 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_9085 = (-d_2_9085);;
                }
                len_3935 = m::min(((g_3_9074 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_9076)))) as f64));;
                v_4_9083 = ((d_2_9085 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_9084 = (bx_3933 + (d_2_9085 as f64));;
                y_4_9080 = 1;;
                'l6: while ((y_4_9080 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_9084)), (by_3934 + (y_4_9080 as f64)), (0.72 - ((0.5 * (y_4_9080 as f64)) / len_3935)), &f_3914);
                    k_7_9070 = i64f(m::round(xx_2_9084));;
                    xx_2_9084 = (xx_2_9084 + (v_4_9083 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_9084)) - k_7_9070)).abs() > 1) && ((y_4_9080 as f64) < len_3935)) {
                        self.f_put_606((k_7_9070 + d_2_9085), (by_3934 + (y_4_9080 as f64)), (0.66 - ((0.5 * (y_4_9080 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_9080 = y_4_9080 + 1;
                }
            }
            i_3_9087 = i_3_9087 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S14>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7778: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_7778 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7778; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7778) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7778 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7778 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7778 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7778 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S14>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: &Ta<f64>, mask_3954: &Ta<u8>) {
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
        let mut q_2_9097: f64 = f64::NAN;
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
                    q_2_9097 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_9097)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_9097)), (hb_3965 + ((246.0 - hb_3965) * q_2_9097)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S14>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: &Ta<f64>, sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Ta<u8>) {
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
        let mut e_2_9099: f64 = f64::NAN;
        let mut R_2_9100: f64 = f64::NAN;
        let mut x_3_9103: f64 = f64::NAN;
        let mut x_4_9104: f64 = f64::NAN;
        let mut v_3_9106: f64 = f64::NAN;
        let mut v_4_9107: f64 = f64::NAN;
        let mut v_5_9108: f64 = f64::NAN;
        let mut v_6_9109: f64 = f64::NAN;
        let mut v_7_9110: f64 = f64::NAN;
        let mut v_8_9111: f64 = f64::NAN;
        let mut y_3_9113: f64 = f64::NAN;
        let mut y_4_9114: f64 = f64::NAN;
        let mut E_2_9116: R<S25> = <R<S25>>::u();
        let mut q_2_9117: f64 = f64::NAN;
        let mut p_3_9119: f64 = f64::NAN;
        let mut j_3_9122: f64 = f64::NAN;
        let mut i_3_9126: f64 = f64::NAN;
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
            R_2_9100 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_9106 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_9100);;
                if (v_3_9106 > 0.0) {
                    v_3_9106 = (v_3_9106 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_9106) * v_3_9106)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_9113 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_9113 < h_3985) && ((y_3_9113 + Y_3987) < f_3974.y1_.get())) && ((y_3_9113 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_9113 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_9103 = xa_4000;;
            'l4: while (x_3_9103 < xb_4001) {
                'c4: {
                    e_2_9099 = 0.0;;
                    if ((x_3_9103 < 0.0) || (x_3_9103 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_9103 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_9103 < 0.0) { (((y_3_9113 * L_4006) - 1.0) - x_3_9103) } else { (((y_3_9113 * M_4007) + x_3_9103) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_9099 = E_4005.m_.r().getf((if (x_3_9103 < 0.0) { (-1.0 - x_3_9103) } else { (x_3_9103 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_9113 * w_3984) + x_3_9103);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_9103 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_9103));;
                            } else {
                                if (x_3_9103 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_9103 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_9113 + Y_3987) * bw_3976) + x_3_9103) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_9107 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_9099 != 0.0) {
                        v_4_9107 = (v_4_9107 + ((E_4005.v_.r().getf(q_3997) - v_4_9107) * e_2_9099));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_9103 + 50.0)) * m_3982.gy_.r().getf(y_3_9113));;
                        v_4_9107 = (v_4_9107 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_9107))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_9108 = ((((i64f(m::floor(((v_4_9107 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_9108 > 7.99) && (F_4002 == 0.0)) {
                            v_5_9108 = 7.99;;
                        }
                        k_3996 = (v_5_9108 - ((i32f(v_5_9108) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_9108) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_9107) | i32i(0));;
                        v_4_9107 = (v_4_9107 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_9107 } else { (if (v_4_9107 > 0.68) { ((v_4_9107 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_9109 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_9109 = (v_6_9109 + ((hz_4010.get(0) - v_6_9109) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_9109 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_9110 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_9110 = (v_7_9110 + ((hz_4010.get(1) - v_7_9110) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_9110 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_9111 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_9111 = (v_8_9111 + ((hz_4010.get(2) - v_8_9111) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_9111 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_9103 = x_3_9103 + 1.0;
            }
            y_3_9113 = y_3_9113 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_9114 = f_3974.y0_.get();;
            'l5: while (y_4_9114 < Y_3987) {
                x_4_9104 = f_3974.x0_.get();;
                'l6: while (x_4_9104 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_9119 = (x_4_9104 - (X_3986 as f64));;
                        if ((p_3_9119 < (-L_4006)) || (p_3_9119 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_9119 < 0.0) || (p_3_9119 >= w_3984)) {
                            E_2_9116 = m_3982.en_.r().get((if (p_3_9119 < 0.0) { 0 } else { 1 }));;
                            q_2_9117 = (if (p_3_9119 < 0.0) { (-1.0 - p_3_9119) } else { (p_3_9119 - w_3984) });;
                            if ((E_2_9116.k_.r().getf(q_2_9117) * m_3982.a_.r().get(E_2_9116.p_.r().getif(q_2_9117))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_9119) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_9122 = (((y_4_9114 * bw_3976) + x_4_9104) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_9122 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_9126 = (((Y_3987 * bw_3976) + x_4_9104) * 3.0);;
                        buf_3975.setif(j_3_9122, buf_3975.getif(i_3_9126));;
                        buf_3975.setif((j_3_9122 + 1.0), buf_3975.getif((i_3_9126 + 1.0)));;
                        buf_3975.setif((j_3_9122 + 2.0), buf_3975.getif((i_3_9126 + 2.0)));;
                    }
                    x_4_9104 = x_4_9104 + 1.0;
                }
                y_4_9114 = y_4_9114 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, &hw_3978, &mask_3981);
        }
    }

    fn f_sky_1129(&self, k_7339: &R<S9>, s_7340: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut L_7341: Arr<f64> = <Arr<f64>>::u();
        let mut n_7342: i64 = 0;
        let mut i_7343: f64 = f64::NAN;
        let mut q_7344: i64 = 0;
        let mut x_7345: i64 = 0;
        let mut y_7346: i64 = 0;
        let mut u_7347: f64 = f64::NAN;
        let mut v_7348: f64 = f64::NAN;
        let mut a_7349: Arr<f64> = <Arr<f64>>::u();
        let mut j_7350: i64 = 0;
        let mut c_7351: Arr<f64> = <Arr<f64>>::u();
        let mut R_7352: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut t_7353: f64 = f64::NAN;
        let mut d_7354: Arr<f64> = <Arr<f64>>::u();
        let mut l_7355: Arr<f64> = <Arr<f64>>::u();
        let mut N_7356: Ta<f32> = <Ta<f32>>::u();
        let mut S_7357: Ta<f32> = <Ta<f32>>::u();
        let mut cl_7358: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut z_7359: i64 = 0;
        let mut cx_7360: f64 = f64::NAN;
        let mut ov_7361: f64 = f64::NAN;
        let mut wi_7362: f64 = f64::NAN;
        let mut ms_7363: f64 = f64::NAN;
        let mut lc_7364: f64 = f64::NAN;
        let mut hc_7365: f64 = f64::NAN;
        let mut fa_7366: f64 = f64::NAN;
        let mut cu_7367: f64 = f64::NAN;
        let mut w_7368: i64 = 0;
        let mut j_2_10196: f64 = f64::NAN;
        let mut y_2_10197: i64 = 0;
        let mut u_3_10199: i64 = 0;
        let mut a_3_10201: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_10202: i64 = 0;
        let mut i_3_10204: i64 = 0;
        let mut w_2_10206: i64 = 0;
        let mut w_3_10207: i64 = 0;
        let mut w_4_10208: i64 = 0;
        let mut v_3_10211: f64 = f64::NAN;
        let mut v_4_10212: f64 = f64::NAN;
        let mut v_5_10213: f64 = f64::NAN;
        let mut v_6_10214: f64 = f64::NAN;
        let mut v_7_10215: i64 = 0;
        L_7341 = self.g_G_7138.r().sky_.get();
        n_7342 = L_7341.len();
        j_7350 = 0;
        c_7351 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        R_7352 = Arr::<Arr<f64>>::of(vec![]);
        t_7353 = k_7339.t_.get();
        d_7354 = self.g_CUR_7151.r().get(3);
        l_7355 = self.g_CUR_7151.r().get(4);
        N_7356 = self.g_G_7138.r().N_.get();
        S_7357 = self.g_G_7138.r().S_.get();
        cl_7358 = Arr::<Arr<f64>>::of(vec![]);
        cx_7360 = ((self.f_m1_619_1(s_7340.cv_.get(), 21) * 4.6) + 21.0);
        ov_7361 = self.g_P_7150.d[4].get();
        wi_7362 = (self.g_P_7150.d[3].get() * (1.0 - self.g_P_7150.d[6].get()));
        ms_7363 = self.g_P_7150.d[6].get();
        lc_7364 = self.g_P_7150.d[5].get();
        hc_7365 = self.g_P_7150.d[7].get();
        fa_7366 = self.g_P_7150.d[27].get();
        cu_7367 = self.g_P_7150.d[1].get();
        z_7359 = 0;;
        'l1: while (z_7359 < 6) {
            let _ = cl_7358.clone().push(self.f_mix_4(&d_7354, &l_7355, (if (z_7359 == 0) { 0.0 } else { (((z_7359 - 1) as f64) / 4.0) })));
            z_7359 = z_7359 + 1;
        }
        y_7346 = 0;;
        'l2: while (y_7346 < 40) {
            u_7347 = ((i64f(m::floor((self.f_clamp_2_0(((y_7346 as f64) / 18.0), 0, 1) * 9.0))) as f64) / 9.0);;
            a_7349 = (if (u_7347 < 0.5) { self.f_mix_4(&self.g_CUR_7151.r().get(0), &self.g_CUR_7151.r().get(1), (u_7347 * 2.0)) } else { self.f_mix_4(&self.g_CUR_7151.r().get(1), &self.g_CUR_7151.r().get(2), ((u_7347 * 2.0) - 1.0)) });;
            let _ = R_7352.push(a_7349.clone());
            y_7346 = y_7346 + 1;
        }
        q_7344 = 0;;
        'l3: while (q_7344 < n_7342) {
            i_7343 = L_7341.get(q_7344);;
            x_7345 = (i32f(i_7343) & i32i(127));;
            y_2_10197 = (i32f(i_7343) >> (7 & 31));;
            a_3_10201 = R_7352.get(y_2_10197);;
            c_7351.set(0, a_3_10201.get(0));;
            c_7351.set(1, a_3_10201.get(1));;
            c_7351.set(2, a_3_10201.get(2));;
            w_7368 = 0;;
            self.g_CV_7167.set(0);;
            if (ov_7361 > 0.02) {
                v_7348 = (self.f_sm__1120(&N_7356, ((((x_7345 as f64) * 0.8) + (s_7340.dd_.get() * 1.5)) + 30.0), ((((y_2_10197 as f64) * 1.9) + ((x_7345 as f64) * 0.3)) + 5.0)) + ((ov_7361 - 1.0) * 0.5));;
                w_2_10206 = (if (v_7348 > 0.6) { 2 } else { (if (v_7348 > 0.5) { 3 } else { (if (v_7348 > 0.4) { 4 } else { 0 }) }) });;
                if (w_2_10206 != 0) {
                    self.f_bl__1130(&c_7351, &cl_7358.get(w_2_10206), (0.55 * m::min(1.0, (ov_7361 * 1.4))));
                }
            }
            if (wi_7362 > 0.05) {
                v_3_10211 = (self.f_sm__1120(&N_7356, ((((x_7345 as f64) * 1.1) - (s_7340.dd_.get() * 2.2)) + ((y_2_10197 as f64) * 1.6)), ((((y_2_10197 as f64) * 2.6) - ((x_7345 as f64) * 0.5)) + 40.0)) - ((1.0 - wi_7362) * 0.4));;
                if (v_3_10211 > 0.56) {
                    self.g_CV_7167.set(1);;
                }
                if (v_3_10211 > 0.56) {
                    self.f_bl__1130(&c_7351, &cl_7358.get((if (v_3_10211 > 0.66) { 5 } else { 4 })), 0.85);
                }
            }
            if (hc_7365 > 0.05) {
                v_4_10212 = (((self.f_sm__1120(&N_7356, (((x_7345 as f64) * 0.7) + (s_7340.dd_.get() * 2.0)), (((y_2_10197 as f64) * 1.6) + 12.0)) + (((74 - x_7345) as f64) * 0.012)) - ((y_2_10197 as f64) * 0.012)) - ((1.0 - hc_7365) * 0.7));;
                if (v_4_10212 > 0.5) {
                    self.g_CV_7167.set(1);;
                }
                if (v_4_10212 > 0.5) {
                    self.f_bl__1130(&c_7351, &cl_7358.get((if (v_4_10212 > 0.72) { 1 } else { (if (v_4_10212 > 0.6) { 2 } else { (if (v_4_10212 > 0.54) { 3 } else { 4 }) }) })), 1.0);
                }
            }
            if (lc_7364 > 0.05) {
                v_5_10213 = ((self.f_sm__1120(&N_7356, (((x_7345 as f64) * 1.1) + (s_7340.dd_.get() * 4.0)), (((y_2_10197 as f64) * 1.5) + 50.0)) - ((y_2_10197 as f64) * 0.006)) - ((1.0 - lc_7364) * 0.8));;
                if (v_5_10213 > 0.36) {
                    self.f_bl__1130(&c_7351, &cl_7358.get((if (v_5_10213 > 0.62) { 0 } else { (if (v_5_10213 > 0.52) { 1 } else { (if (v_5_10213 > 0.44) { 2 } else { 3 }) }) })), 1.0);
                }
            }
            if (ms_7363 > 0.05) {
                v_6_10214 = (((((self.f_sm__1120(&N_7356, (((x_7345 as f64) * 1.3) + (s_7340.dd_.get() * 0.9)), ((((y_2_10197 as f64) * 2.2) + ((x_7345 as f64) * 0.5)) + 30.0)) - 0.5) * 2.2) + 0.4) + ((((11 - y_2_10197) as f64) - (((x_7345 - 78) as f64) * 0.22)) * 0.05)) - ((1.0 - ms_7363) * 1.4));;
                if (v_6_10214 > 0.32) {
                    w_3_10207 = (if (v_6_10214 > 1.08) { 0 } else { (if (v_6_10214 > 0.84) { 1 } else { (if (v_6_10214 > 0.6) { 2 } else { (if (v_6_10214 > 0.42) { 3 } else { 4 }) }) }) });;
                    self.f_bl__1130(&c_7351, &cl_7358.get(w_3_10207), 1.0);
                    if (fa_7366 > 0.02) {
                        self.f_bl__1130(&c_7351, &Arr::<f64>::of(vec![214.0, 206.0, 255.0]), (((fa_7366 * 0.6) * m::exp((((-((x_7345 as f64) - s_7340.fx_.get())) * ((x_7345 as f64) - s_7340.fx_.get())) / 120.0))) * (if (w_3_10207 > 1) { 1.0 } else { 0.5 })));
                    }
                }
            }
            if (cu_7367 > 0.02) {
                u_3_10199 = i64f(m::floor((((x_7345 as f64) - cx_7360) + 17.0)));;
                v_7_10215 = ((y_2_10197 - 3) - i64f(m::round((((1.0 - cu_7367) * 14.0) * -1.0))));;
                if (((((u_3_10199 >= 0) && ((u_3_10199 as f64) < self.g_CU_7166.w_.get())) && (v_7_10215 >= 0)) && ((v_7_10215 as f64) < self.g_CU_7166.h_.get())) && (self.g_CU_7166.a_.r().getif((((v_7_10215 as f64) * self.g_CU_7166.w_.get()) + (u_3_10199 as f64))) != 0)) {
                    self.g_CV_7167.set(1);;
                    w_4_10208 = self.g_CU_7166.a_.r().getif((((v_7_10215 as f64) * self.g_CU_7166.w_.get()) + (u_3_10199 as f64)));;
                    c_7351.set(0, cl_7358.at(w_4_10208).get(0));;
                    c_7351.set(1, cl_7358.at(w_4_10208).get(1));;
                    c_7351.set(2, cl_7358.at(w_4_10208).get(2));;
                }
            }
            j_2_10196 = (i_7343 * 3.0);;
            l_g_fb_5.setf(j_2_10196, c_7351.get(0));;
            l_g_fb_5.setf((j_2_10196 + 1.0), c_7351.get(1));;
            l_g_fb_5.setf((j_2_10196 + 2.0), c_7351.get(2));;
            self.g_G_7138.r().cv_.r().setif(i_7343, self.g_CV_7167.get());;
            q_7344 = q_7344 + 1;
        }
        if tr(s_7340.sfr_.r().on_.get()) {
            if !self.g_SKYMASK_7168.get().some() {
                self.g_SKYMASK_7168.set(Ta::<u8>::new(((128 * 64) as f64)));;
                i_3_10204 = 0;;
                'l4: while (i_3_10204 < (128 * 64)) {
                    self.g_SKYMASK_7168.r().seti(i_3_10204, (if (self.g_G_7138.r().m_.r().geti(i_3_10204) != 0) { 0 } else { 1 }));;
                    i_3_10204 = i_3_10204 + 1;
                }
            }
            self.f_draw_610(&s_7340.sfr_.get(), &self.g_fb_5, 128.0, 64.0, &s_7340.hw_.get(), &Arr::<Arr<f64>>::of(vec![self.g_CUR_7151.r().get(0), self.g_CUR_7151.r().get(1), self.g_CUR_7151.r().get(2)]), &<Arr<Arr<f64>>>::u(), &self.g_SKYMASK_7168.get());
            q_2_10202 = 0;;
            'l5: while (q_2_10202 < n_7342) {
                if (L_7341.get(q_2_10202) < ((13 * 128) as f64)) {
                    self.g_G_7138.r().cv_.r().setif(L_7341.get(q_2_10202), 1);;
                }
                q_2_10202 = q_2_10202 + 1;
            }
        }
    }

    fn f_inSky_1131_0(&self, x_7372: i64, y_7373: i64) -> bool {
        let mut x_2_10216: i64 = 0;
        let mut y_2_10217: i64 = 0;
        x_2_10216 = x_7372;;
        y_2_10217 = y_7373;;
        return (((((x_2_10216 >= 0) && (x_2_10216 < 128)) && (y_2_10217 >= 0)) && (y_2_10217 < 64)) && !(self.g_G_7138.r().m_.r().geti(((y_2_10217 * 128) + x_2_10216)) != 0));
    }

    fn f_open__1132(&self, x_7374: i64, y_7375: i64) -> bool {
        return (self.f_inSky_1131_0(x_7374, y_7375) && !(self.g_G_7138.r().cv_.r().geti(((y_7375 * 128) + x_7374)) != 0));
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7803: i64 = 0;
        let mut y_2_7804: i64 = 0;
        let mut c_2_7805: Arr<f64> = <Arr<f64>>::u();
        x_2_7803 = x_367;;
        y_2_7804 = y_368;;
        if (((((x_2_7803 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7803 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7804 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7804 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7805 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7804 * 128) + x_2_7803) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7805.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7805.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7805.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7805.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7805.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7805.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_nightSky_1133(&self, k_7376: &R<S9>, s_7377: &R<S6>) {
        let mut i_7378: i64 = 0;
        let mut x_7379: i64 = 0;
        let mut y_7380: i64 = 0;
        let mut a_7381: f64 = f64::NAN;
        let mut c_7382: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10218: i64 = 0;
        let mut x_3_10220: i64 = 0;
        let mut y_3_10222: i64 = 0;
        a_7381 = (s_7377.hw_.r().get(2) * self.f_clamp_2_0((((((1.0 - (self.g_P_7150.d[4].get() * 1.3)) - self.g_P_7150.d[5].get()) - self.g_P_7150.d[6].get()) - self.g_P_7150.d[9].get()) - (self.g_P_7150.d[1].get() * 0.1)), 0, 1));
        c_7382 = self.g_CUR_7151.r().get(10);
        if (a_7381 < 0.03) {
            return;
        }
        i_7378 = 0;;
        'l1: while (i_7378 < 26) {
            x_7379 = (60 + i64f(m::floor((self.f_hsh_615_0(((i_7378 as f64) * 3.3)) * 38.0))));;
            y_7380 = i64f(m::floor((self.f_hsh_615_0(((i_7378 as f64) * 7.9)) * 17.0)));;
            if self.f_open__1132(x_7379, y_7380) {
                self.f_px_20_0(x_7379, y_7380, &c_7382, ((a_7381 * (0.55 + (0.45 * self.f_hsh_615_1(i_7378)))) * (0.78 + (0.22 * m::sin(((k_7376.t_.get() * 0.9) + ((i_7378 * 2) as f64)))))));
            }
            i_7378 = i_7378 + 1;
        }
        a_7381 = (a_7381 * self.f_clamp_2_0(((1.0 - (self.g_P_7150.d[8].get() * 1.5)) - self.g_P_7150.d[14].get()), 0, 1));;
        if (a_7381 < 0.03) {
            return;
        }
        y_3_10222 = (-4);;
        'l2: while (y_3_10222 < 5) {
            x_3_10220 = (-4);;
            'l3: while (x_3_10220 < 5) {
                i_2_10218 = ((x_3_10220 * x_3_10220) + (y_3_10222 * y_3_10222));;
                if ((i_2_10218 < 13) && self.f_open__1132((85 + x_3_10220), (6 + y_3_10222))) {
                    self.f_px_20_0((85 + x_3_10220), (6 + y_3_10222), &(if ((i_2_10218 < 9) && ((x_3_10220 + y_3_10222) < 2)) { Arr::<f64>::of(vec![250.0, 250.0, 240.0]) } else { Arr::<f64>::of(vec![214.0, 222.0, 244.0]) }), a_7381);
                } else {
                    if ((i_2_10218 < 24) && self.f_open__1132((85 + x_3_10220), (6 + y_3_10222))) {
                        self.f_px_20_0((85 + x_3_10220), (6 + y_3_10222), &c_7382, (a_7381 * 0.16));
                    }
                }
                x_3_10220 = x_3_10220 + 1;
            }
            y_3_10222 = y_3_10222 + 1;
        }
    }

    fn f_inSky_1131_1(&self, x_7372: f64, y_7373: i64) -> bool {
        let mut x_2_10216: i64 = 0;
        let mut y_2_10217: i64 = 0;
        x_2_10216 = i64f(m::floor(x_7372));;
        y_2_10217 = y_7373;;
        return (((((x_2_10216 >= 0) && (x_2_10216 < 128)) && (y_2_10217 >= 0)) && (y_2_10217 < 64)) && !(self.g_G_7138.r().m_.r().geti(((y_2_10217 * 128) + x_2_10216)) != 0));
    }

    fn f_px_20_1(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7803: i64 = 0;
        let mut y_2_7804: i64 = 0;
        let mut c_2_7805: Arr<f64> = <Arr<f64>>::u();
        x_2_7803 = i64f(m::floor(x_367));;
        y_2_7804 = y_368;;
        if (((((x_2_7803 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7803 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7804 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7804 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7805 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7804 * 128) + x_2_7803) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7805.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7805.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7805.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7805.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7805.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7805.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_bolt_1155(&self, s_7633: &R<S6>) {
        let mut x_7634: f64 = f64::NAN;
        let mut y_7635: i64 = 0;
        let mut n_7636: f64 = f64::NAN;
        let mut a_7637: f64 = f64::NAN;
        if ((((self.g_P_7150.d[6].get() < 0.5) || (self.g_P_7150.d[27].get() < 0.12)) || (s_7633.fu_.get() > 0.5)) || tr((s_7633.fn__.get() % 2.0))) {
            return;
        }
        x_7634 = s_7633.fx_.get();
        n_7636 = s_7633.fn__.get();
        a_7637 = self.f_clamp_2_0((1.2 - (s_7633.fu_.get() * 2.2)), 0, 1);
        y_7635 = 3;;
        'l1: while (y_7635 < 20) {
            if self.f_inSky_1131_1(x_7634, y_7635) {
                self.f_px_20_1(x_7634, y_7635, &Arr::of(vec![255.0, 244.0, 255.0]), a_7637);
                self.f_px_20_1((x_7634 + 1.0), y_7635, &Arr::of(vec![224.0, 208.0, 255.0]), (a_7637 * 0.7));
            }
            if ((y_7635 % 3) == 0) {
                x_7634 = (x_7634 + ((if (self.f_hsh_615_0(((n_7636 * 9.0) + (y_7635 as f64))) > 0.42) { 2 } else { (-2) }) as f64));;
            }
            y_7635 = y_7635 + 1;
        }
    }

    fn f_inSky_1131_2(&self, x_7372: f64, y_7373: f64) -> bool {
        let mut x_2_10216: i64 = 0;
        let mut y_2_10217: i64 = 0;
        x_2_10216 = i64f(m::floor(x_7372));;
        y_2_10217 = i64f(m::floor(y_7373));;
        return (((((x_2_10216 >= 0) && (x_2_10216 < 128)) && (y_2_10217 >= 0)) && (y_2_10217 < 64)) && !(self.g_G_7138.r().m_.r().geti(((y_2_10217 * 128) + x_2_10216)) != 0));
    }

    fn f_px_20_2(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7803: i64 = 0;
        let mut y_2_7804: i64 = 0;
        let mut c_2_7805: Arr<f64> = <Arr<f64>>::u();
        x_2_7803 = i64f(m::floor(x_367));;
        y_2_7804 = i64f(m::floor(y_368));;
        if (((((x_2_7803 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7803 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7804 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7804 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7805 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7804 * 128) + x_2_7803) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7805.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7805.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7805.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7805.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7805.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7805.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_bird_1158(&self, k_7660: &R<S9>, s_7661: &R<S6>, e_7662: &R<S13>) {
        let mut n_7663: bool = false;
        let mut u_7664: f64 = f64::NAN;
        let mut x_7665: f64 = f64::NAN;
        let mut y_7666: f64 = f64::NAN;
        let mut ph_7667: f64 = f64::NAN;
        let mut S_7668: R<S32> = <R<S32>>::u();
        let mut X_7669: i64 = 0;
        let mut Y_7670: i64 = 0;
        let mut c_7671: i64 = 0;
        let mut D_7672: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        n_7663 = e_7662.n8_.get();
        u_7664 = (e_7662.t_.get() / self.g_DUR_7200.d[1].get());
        x_7665 = (104.0 - (u_7664 * 56.0));
        y_7666 = ((4.5 + (2.0 * m::sin((u_7664 * 3.0)))) - (u_7664 * 2.0));
        ph_7667 = self.f_m1_619_1((e_7662.t_.get() * (if n_7663 { 1.6 } else { 2.1 })), 1);
        S_7668 = (if n_7663 { self.g_OWL_7204.clone() } else { self.g_RAV_7203.clone() }).get((if (ph_7667 < 0.25) { 0 } else { (if (ph_7667 < 0.5) { 1 } else { (if (ph_7667 < 0.75) { 2 } else { 1 }) }) }));
        D_7672 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&self.g_CUR_7151.r().get(5), &Arr::of(vec![20.0, 16.0, 36.0]), 0.85), self.f_mix_4(&self.g_CUR_7151.r().get(10), &Arr::of(vec![200.0, 184.0, 192.0]), 0.5), self.f_mix_4(&self.g_CUR_7151.r().get(1), &Arr::of(vec![128.0, 112.0, 144.0]), 0.6)]);
        Y_7670 = 0;;
        'l1: while ((Y_7670 as f64) < S_7668.h_.get()) {
            X_7669 = 0;;
            'l2: while ((X_7669 as f64) < S_7668.w_.get()) {
                'c2: {
                    c_7671 = S_7668.a_.r().getif((((Y_7670 as f64) * S_7668.w_.get()) + (X_7669 as f64)));;
                    if (!(c_7671 != 0) || !self.f_inSky_1131_2((x_7665 + (X_7669 as f64)), (y_7666 + (Y_7670 as f64)))) {
                        break 'c2;
                    }
                    self.f_px_20_2((x_7665 + (X_7669 as f64)), (y_7666 + (Y_7670 as f64)), &(if (c_7671 == 108) { D_7672.get(1) } else { (if (c_7671 == 100) { D_7672.get(2) } else { D_7672.get(0) }) }), 1);
                }
                X_7669 = X_7669 + 1;
            }
            Y_7670 = Y_7670 + 1;
        }
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_px_20_3(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7803: i64 = 0;
        let mut y_2_7804: i64 = 0;
        let mut c_2_7805: Arr<f64> = <Arr<f64>>::u();
        x_2_7803 = x_367;;
        y_2_7804 = i64f(m::floor(y_368));;
        if (((((x_2_7803 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7803 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7804 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7804 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7805 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7804 * 128) + x_2_7803) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7805.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7805.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7805.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7805.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7805.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7805.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_px_20_4(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7803: i64 = 0;
        let mut y_2_7804: i64 = 0;
        let mut c_2_7805: Arr<f64> = <Arr<f64>>::u();
        x_2_7803 = i64f(m::floor(x_367));;
        y_2_7804 = i64f(m::floor(y_368));;
        if (((((x_2_7803 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7803 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7804 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7804 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7805 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7804 * 128) + x_2_7803) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7805.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7805.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7805.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7805.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7805.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7805.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_slip_1157(&self, k_7642: &R<S9>, e_7643: &R<S13>) {
        let l_g_SR_7154 = self.g_SR_7154.sl();
        let mut i_7644: f64 = f64::NAN;
        let mut u_7645: f64 = f64::NAN;
        let mut x_7646: i64 = 0;
        let mut y_7647: f64 = f64::NAN;
        let mut t_7648: f64 = f64::NAN;
        let mut w_7649: bool = false;
        let mut c0_7650: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7651: Arr<f64> = <Arr<f64>>::u();
        let mut v_7652: f64 = f64::NAN;
        let mut r_7653: i64 = 0;
        let mut f_7654: R<S33> = <R<S33>>::u();
        let mut d_7655: i64 = 0;
        let mut hd_7656: f64 = f64::NAN;
        let mut tl_7657: f64 = f64::NAN;
        let mut wd_7658: f64 = f64::NAN;
        let mut X_7659: f64 = f64::NAN;
        let mut y_2_10372: i64 = 0;
        let mut v_3_10374: f64 = f64::NAN;
        let mut x_3_10378: i64 = 0;
        t_7648 = e_7643.t_.get();
        w_7649 = e_7643.w_.get();
        c0_7650 = (if w_7649 { self.g_PAL_7158.snM_.get() } else { Arr::<f64>::of(vec![(l_g_SR_7154.geti(39) as f64), (l_g_SR_7154.geti(40) as f64), (l_g_SR_7154.geti(41) as f64)]) });
        c1_7651 = (if w_7649 { self.g_PAL_7158.wh_.get() } else { Arr::<f64>::of(vec![(l_g_SR_7154.geti(54) as f64), (l_g_SR_7154.geti(55) as f64), (l_g_SR_7154.geti(56) as f64)]) });
        r_7653 = (if (tr((e_7643.k_.get() % 2.0)) && !w_7649) { 1 } else { 0 });
        f_7654 = self.g_FALL_7144.get(r_7653);
        d_7655 = (if (r_7653 != 0) { (-1) } else { 1 });
        hd_7656 = (f_7654.y_.get() + ((46.0 * t_7648) * t_7648));
        tl_7657 = (if (t_7648 > 2.6) { (f_7654.y_.get() + ((46.0 * (t_7648 - 2.6)) * (t_7648 - 2.6))) } else { f_7654.y_.get() });
        y_7647 = f_7654.y_.get();;
        'l1: while (y_7647 < m::min(hd_7656, (f_7654.b_.get() + 1.0))) {
            'c1: {
                if (y_7647 < tl_7657) {
                    break 'c1;
                }
                v_7652 = ((y_7647 - f_7654.y_.get()) / 22.0);;
                wd_7658 = ((1.2 + (2.2 * m::min(1.0, v_7652))) * (0.75 + (0.5 * self.f_smooth01_150_2(t_7648, 0, 0.8))));;
                X_7659 = ((f_7654.x_.get() + ((d_7655 as f64) * m::min(2.4, (0.5 + (v_7652 * 2.0))))) + (((self.g_P_7150.d[3].get() * v_7652) * v_7652) * 3.0));;
                x_7646 = i64f(m::round((X_7659 - wd_7658)));;
                'l2: while (x_7646 <= i64f(m::round((X_7659 + wd_7658)))) {
                    i_7644 = (self.g_G_7138.r().S_.r().get(((i32i((x_7646 * 29)) & i32i(255)) + i32i(i32i((i32i(i64f(m::floor(((y_7647 * 2.3) - (t_7648 * 70.0))))) & i32i(63))) << (8 & 31)))) - ((0.12 * m::abs(((x_7646 as f64) - X_7659))) / wd_7658));;
                    if (i_7644 > 0.36) {
                        self.f_px_20_3(x_7646, y_7647, &(if (i_7644 > 0.5) { c1_7651.clone() } else { c0_7650.clone() }), 1);
                    }
                    x_7646 = x_7646 + 1;
                }
            }
            y_7647 = y_7647 + 1.0;
        }
        u_7645 = self.f_clamp_2_0(((t_7648 - 0.8) / 4.0), 0, 1);;
        if ((u_7645 > 0.0) && (u_7645 < 1.0)) {
            y_2_10372 = 0;;
            'l3: while (y_2_10372 < 9) {
                x_3_10378 = (-15);;
                'l4: while (x_3_10378 < 16) {
                    v_3_10374 = ((((x_3_10378.abs() as f64) / (4.0 + (13.0 * u_7645))) + (((9 - y_2_10372) as f64) / (3.0 + (7.0 * u_7645)))) + ((self.f_sm__1120(&self.g_G_7138.r().N_.get(), (((x_3_10378 * 3) as f64) + (t_7648 * 5.0)), (((y_2_10372 * 4) as f64) + (t_7648 * 3.0))) - 0.5) * 1.1));;
                    if (v_3_10374 < 0.9) {
                        self.f_px_20_4((f_7654.x_.get() + (x_3_10378 as f64)), ((f_7654.b_.get() - 7.5) + (y_2_10372 as f64)), &c1_7651, ((0.8 * (1.0 - u_7645)) * (if (v_3_10374 < 0.55) { 1.0 } else { 0.55 })));
                    }
                    x_3_10378 = x_3_10378 + 1;
                }
                y_2_10372 = y_2_10372 + 1;
            }
        }
    }

    fn f_px_20_5(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7803: i64 = 0;
        let mut y_2_7804: i64 = 0;
        let mut c_2_7805: Arr<f64> = <Arr<f64>>::u();
        x_2_7803 = i64f(m::floor(x_367));;
        y_2_7804 = y_368;;
        if (((((x_2_7803 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7803 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7804 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7804 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7805 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7804 * 128) + x_2_7803) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7805.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7805.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7805.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7805.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7805.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7805.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_lizard_1159(&self, k_7673: &R<S9>, s_7674: &R<S6>, e_7675: &R<S13>) {
        let mut t_7676: f64 = f64::NAN;
        let mut x_7677: f64 = f64::NAN;
        let mut run_7678: bool = false;
        let mut S_7679: R<S34> = <R<S34>>::u();
        let mut X_7680: i64 = 0;
        let mut Y_7681: i64 = 0;
        let mut c_7682: i64 = 0;
        let mut l_7683: bool = false;
        let mut by_7684: i64 = 0;
        let mut D_7685: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        t_7676 = e_7675.t_.get();
        x_7677 = (if (t_7676 < 1.1) { (128.0 - ((t_7676 / 1.1) * 19.0)) } else { (if (t_7676 < 5.6) { 109.0 } else { (109.0 + (((t_7676 - 5.9) / 1.1) * 20.0)) }) });
        run_7678 = ((t_7676 < 1.1) || (t_7676 > 5.9));
        l_7683 = (t_7676 > 5.7);
        by_7684 = (if ((t_7676 > 2.0) && (t_7676 < 3.6)) { (if (m::sin(((t_7676 - 2.0) * 8.0)) > 0.0) { 1 } else { 0 }) } else { 0 });
        D_7685 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&self.g_CUR_7151.r().get(5), &Arr::of(vec![24.0, 120.0, 104.0]), 0.7), self.f_mix_4(&self.g_CUR_7151.r().get(9), &Arr::of(vec![156.0, 224.0, 168.0]), 0.6), Arr::<f64>::of(vec![30.0, 20.0, 40.0])]);
        if ((t_7676 > 5.6) && (t_7676 < 5.9)) {
            x_7677 = 109.0;;
        }
        S_7679 = self.g_LZ_7206.clone().get((if (run_7678 && (self.f_m1_619_1((t_7676 * 9.0), 1) > 0.5)) { 1 } else { 0 }));;
        Y_7681 = 0;;
        'l1: while ((Y_7681 as f64) < S_7679.h_.get()) {
            X_7680 = 0;;
            'l2: while ((X_7680 as f64) < S_7679.w_.get()) {
                'c2: {
                    c_7682 = S_7679.a_.r().getif((((Y_7681 as f64) * S_7679.w_.get()) + (X_7680 as f64)));;
                    if !(c_7682 != 0) {
                        break 'c2;
                    }
                    self.f_px_20_5((x_7677 + (if l_7683 { (X_7680 as f64) } else { ((S_7679.w_.get() - 1.0) - (X_7680 as f64)) })), ((48 + Y_7681) - (if ((Y_7681 < 3) && (X_7680 > 6)) { by_7684 } else { 0 })), &(if (c_7682 == 108) { D_7685.get(1) } else { (if (c_7682 == 107) { D_7685.get(2) } else { D_7685.get(0) }) }), 1);
                }
                X_7680 = X_7680 + 1;
            }
            Y_7681 = Y_7681 + 1;
        }
    }

    fn f_tumble_1160(&self, k_7686: &R<S9>, s_7687: &R<S6>, e_7688: &R<S13>) {
        let mut u_7689: f64 = f64::NAN;
        let mut d_7690: f64 = f64::NAN;
        let mut g_7691: f64 = f64::NAN;
        let mut z_7692: f64 = f64::NAN;
        let mut x_7693: f64 = f64::NAN;
        let mut y_7694: f64 = f64::NAN;
        let mut r_7695: f64 = f64::NAN;
        let mut b_7696: f64 = f64::NAN;
        let mut a_7697: f64 = f64::NAN;
        let mut X_7698: f64 = f64::NAN;
        let mut Y_7699: i64 = 0;
        let mut v_7700: f64 = f64::NAN;
        let mut q_7701: f64 = f64::NAN;
        let mut c0_7702: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7703: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7704: Arr<f64> = <Arr<f64>>::u();
        let mut X_2_10384: i64 = 0;
        let mut v_2_10386: f64 = f64::NAN;
        u_7689 = (e_7688.t_.get() / self.g_DUR_7200.d[3].get());
        d_7690 = (if (e_7688.n_.get() == Sym(151)) { u_7689 } else { (1.0 - u_7689) });
        g_7691 = (1.0 - d_7690);
        z_7692 = (0.22 + ((0.78 * g_7691) * g_7691));
        x_7693 = (if (e_7688.n_.get() == Sym(151)) { ((79.0 - (g_7691 * 14.0)) - ((g_7691 * g_7691) * 74.0)) } else { ((79.0 + (g_7691 * 6.0)) + ((g_7691 * g_7691) * 52.0)) });
        y_7694 = (38.0 + ((21.0 * g_7691) * g_7691));
        r_7695 = (6.4 * z_7692);
        b_7696 = ((m::abs(m::sin((e_7688.t_.get() * 2.9))) * 7.0) * z_7692);
        a_7697 = ((e_7688.t_.get() * 5.0) * ((if (e_7688.n_.get() == Sym(151)) { 1 } else { (-1) }) as f64));
        c0_7702 = self.f_mix_4(&self.g_CUR_7151.r().get(6), &Arr::of(vec![160.0, 104.0, 72.0]), 0.6);
        c1_7703 = self.f_mix_4(&self.g_CUR_7151.r().get(8), &Arr::of(vec![220.0, 168.0, 104.0]), 0.55);
        c2_7704 = self.f_mix_4(&self.g_CUR_7151.r().get(5), &Arr::of(vec![92.0, 48.0, 64.0]), 0.7);
        if (g_7691 < 0.05) {
            return;
        }
        X_7698 = (-r_7695);;
        'l1: while (X_7698 <= r_7695) {
            self.f_px_20_4((x_7693 + X_7698), (y_7694 + (r_7695 * 0.8)), &c2_7704, (0.35 * (1.0 - (m::abs(X_7698) / r_7695))));
            X_7698 = X_7698 + 1.0;
        }
        y_7694 = (y_7694 - b_7696);;
        Y_7699 = (-(i64f(m::ceil((r_7695 + 1.0)))));;
        'l2: while ((Y_7699 as f64) <= (r_7695 + 1.0)) {
            X_2_10384 = (-(i64f(m::ceil((r_7695 + 1.0)))));;
            'l3: while ((X_2_10384 as f64) <= (r_7695 + 1.0)) {
                'c3: {
                    q_7701 = (m::sqrt((((X_2_10384 * X_2_10384) + (Y_7699 * Y_7699)) as f64)) / r_7695);;
                    v_7700 = (m::atan2((Y_7699 as f64), (X_2_10384 as f64)) + a_7697);;
                    if (q_7701 > ((0.86 + (0.24 * m::sin((v_7700 * 3.0)))) + (0.12 * m::sin(((v_7700 * 7.0) + 1.0))))) {
                        break 'c3;
                    }
                    v_2_10386 = (m::sin(((v_7700 * 2.0) + (q_7701 * 6.0))) + (m::sin(((v_7700 * 5.0) - (q_7701 * 4.0))) * 0.6));;
                    self.f_px_20_2((x_7693 + (X_2_10384 as f64)), (y_7694 + (Y_7699 as f64)), &(if ((v_2_10386 > 0.6) && (q_7701 < 0.9)) { c1_7703.clone() } else { (if (v_2_10386 > (-0.55)) { c0_7702.clone() } else { c2_7704.clone() }) }), 1);
                }
                X_2_10384 = X_2_10384 + 1;
            }
            Y_7699 = Y_7699 + 1;
        }
    }

    fn f_pl_1108_1(&self, P__7221: &Arr<[f64; 2]>, x_7222: f64) -> f64 {
        let mut i_7223: i64 = 0;
        let mut a_7224: [f64; 2] = <[f64; 2]>::u();
        let mut b_7225: [f64; 2] = <[f64; 2]>::u();
        let mut u_7226: f64 = f64::NAN;
        let mut u_2_10107: f64 = f64::NAN;
        let mut u_3_10108: f64 = f64::NAN;
        i_7223 = 1;
        'l1: while (i_7223 < P__7221.len()) {
            if (x_7222 <= P__7221.at(i_7223)[0]) {
                a_7224 = P__7221.get((i_7223 - 1));
                b_7225 = P__7221.get(i_7223);
                u_7226 = ((x_7222 - a_7224[0]) / (b_7225[0] - a_7224[0]));
                u_2_10107 = self.f_clamp_2_0(u_7226, 0, 1);;
                u_3_10108 = ((u_2_10107 * u_2_10107) * (3.0 - (2.0 * u_2_10107)));;
                return (a_7224[1] + ((b_7225[1] - a_7224[1]) * u_3_10108));
            }
            i_7223 = i_7223 + 1;
        }
        return P__7221.at((P__7221.len() - 1))[1];
    }

    fn f_ep_141_0(&self, x_1316: i64, y_1317: i64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_8200: i64 = 0;
        let mut y_2_8201: i64 = 0;
        x_2_8200 = x_1316;;
        y_2_8201 = y_1317;;
        if ((((x_2_8200 < 0) || (y_2_8201 < 0)) || (x_2_8200 >= 128)) || (y_2_8201 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_8201 * 128) + x_2_8200)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_0(x_2_8200, y_2_8201, &col_1318, a_1319);
    }

    fn f_eline_143(&self, x0_1328: f64, y0_1329: f64, x1_1330: f64, y1_1331: f64, col_1332: &Arr<f64>, a_1333: i64) {
        let mut dx_1334: i64 = 0;
        let mut dy_1335: i64 = 0;
        let mut sx_1336: i64 = 0;
        let mut sy_1337: i64 = 0;
        let mut e_1338: i64 = 0;
        let mut n_1339: i64 = 0;
        let mut e2_1340: i64 = 0;
        let mut x0_2_8203: i64 = 0;
        let mut y0_2_8204: i64 = 0;
        let mut x1_2_8205: i64 = 0;
        let mut y1_2_8206: i64 = 0;
        x0_2_8203 = i64f(m::round(x0_1328));;
        y0_2_8204 = i64f(m::round(y0_1329));;
        x1_2_8205 = i64f(m::round(x1_1330));;
        y1_2_8206 = i64f(m::round(y1_1331));;
        dx_1334 = (x1_2_8205 - x0_2_8203).abs();
        dy_1335 = (-((y1_2_8206 - y0_2_8204).abs()));
        sx_1336 = (if (x0_2_8203 < x1_2_8205) { 1 } else { (-1) });
        sy_1337 = (if (y0_2_8204 < y1_2_8206) { 1 } else { (-1) });
        e_1338 = (dx_1334 + dy_1335);
        n_1339 = 0;
        'l1: loop {
            self.f_ep_141_0(x0_2_8203, y0_2_8204, &col_1332, (a_1333 as f64));
            if (((x0_2_8203 == x1_2_8205) && (y0_2_8204 == y1_2_8206)) || ({ let o_ = n_1339; n_1339 = o_ + 1; o_ } > 300)) {
                break 'l1;
            }
            e2_1340 = (2 * e_1338);
            if (e2_1340 >= dy_1335) {
                e_1338 = (e_1338 + dy_1335);;
                x0_2_8203 = (x0_2_8203 + sx_1336);;
            }
            if (e2_1340 <= dx_1334) {
                e_1338 = (e_1338 + dx_1334);;
                y0_2_8204 = (y0_2_8204 + sy_1337);;
            }
        }
    }

    fn f_drift_1161(&self, k_7705: &R<S9>, s_7706: &R<S6>, e_7707: &R<S13>) {
        let mut T_7708: f64 = f64::NAN;
        let mut big_7709: bool = false;
        let mut u_7710: f64 = f64::NAN;
        let mut y_7711: f64 = f64::NAN;
        let mut x_7712: f64 = f64::NAN;
        let mut L_7713: f64 = f64::NAN;
        let mut a_7714: f64 = f64::NAN;
        let mut i_7715: f64 = f64::NAN;
        let mut h_7716: f64 = f64::NAN;
        let mut Y_7717: i64 = 0;
        let mut c0_7718: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7719: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_10388: f64 = f64::NAN;
        T_7708 = self.g_DUR_7200.dg(e_7707.n_.get());
        big_7709 = (e_7707.n_.get() == Sym(140));
        u_7710 = m::pow((e_7707.t_.get() / T_7708), 1.5);
        y_7711 = (38.0 + (32.0 * u_7710));
        x_7712 = ((self.f_pl_1108_1(&self.g_RIV_7145, m::min(64.0, y_7711)) + (((if big_7709 { 5 } else { (-2) }) as f64) * u_7710)) + ((2.0 * m::sin((e_7707.t_.get() * 1.3))) * u_7710));
        L_7713 = (((if big_7709 { 16 } else { 8 }) as f64) * (0.18 + (0.95 * u_7710)));
        a_7714 = (0.25 * m::sin(((e_7707.t_.get() * 0.9) + 1.0)));
        h_7716 = ((if big_7709 { 4.6 } else { 2.6 }) * (0.3 + (0.8 * u_7710)));
        c0_7718 = self.f_mix_4(&self.g_CUR_7151.r().get(5), &Arr::of(vec![44.0, 20.0, 40.0]), 0.75);
        c1_7719 = self.f_mix_4(&self.g_CUR_7151.r().get(8), &Arr::of(vec![232.0, 160.0, 120.0]), 0.6);
        i_7715 = (-L_7713);;
        'l1: while (i_7715 <= L_7713) {
            Y_7717 = 0;;
            'l2: while ((Y_7717 as f64) < h_7716) {
                self.f_px_20_2((x_7712 + i_7715), ((y_7711 + (i_7715 * a_7714)) + (Y_7717 as f64)), &(if ((Y_7717 as f64) < (h_7716 * 0.4)) { c1_7719.clone() } else { c0_7718.clone() }), 1);
                Y_7717 = Y_7717 + 1;
            }
            i_7715 = i_7715 + 1.0;
        }
        i_2_10388 = ((-L_7713) - 1.0);;
        'l3: while (i_2_10388 <= (L_7713 + 1.0)) {
            if (self.f_hsh_615_1(i64f(m::floor((i_2_10388 + (e_7707.t_.get() * 5.0))))) > 0.3) {
                self.f_px_20_4((x_7712 + i_2_10388), ((y_7711 + (i_2_10388 * a_7714)) + h_7716), &self.g_PAL_7158.w3_.get(), 0.85);
            }
            i_2_10388 = i_2_10388 + 1.0;
        }
        if (u_7710 > 0.2) {
            self.f_eline_143((x_7712 + (L_7713 * 0.4)), (y_7711 + ((L_7713 * 0.4) * a_7714)), (x_7712 + (L_7713 * 0.62)), (((y_7711 + ((L_7713 * 0.4) * a_7714)) - h_7716) - 1.0), &c0_7718, 1);
            if big_7709 {
                self.f_eline_143((x_7712 - (L_7713 * 0.5)), (y_7711 - ((L_7713 * 0.5) * a_7714)), (x_7712 - (L_7713 * 0.72)), (((y_7711 - ((L_7713 * 0.5) * a_7714)) - h_7716) - 2.0), &c1_7719, 1);
            }
        }
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_pour_1162(&self, k_7720: &R<S9>, s_7721: &R<S6>, e_7722: &R<S13>) {
        let mut u_7723: f64 = f64::NAN;
        let mut x_7724: i64 = 0;
        let mut y_7725: i64 = 0;
        let mut v_7726: f64 = f64::NAN;
        let mut c_7727: Arr<f64> = <Arr<f64>>::u();
        let mut f_7729: f64 = f64::NAN;
        u_7723 = (e_7722.t_.get() / self.g_DUR_7200.d[5].get());
        c_7727 = self.g_PAL_7158.wh_.get();
        f_7729 = (self.f_smooth01_150_2(u_7723, 0, 0.35) * 26.0);
        y_7725 = 0;;
        'l1: while ((y_7725 as f64) < f_7729) {
            x_7724 = (-9);;
            'l2: while (x_7724 < 11) {
                v_7726 = (((m::abs(((x_7724 as f64) - ((y_7725 as f64) * 0.12))) / (4.0 + ((y_7725 as f64) * 0.22))) + ((self.f_sm__1120(&self.g_G_7138.r().N_.get(), ((x_7724 as f64) * 2.4), (((y_7725 as f64) * 1.5) - (e_7722.t_.get() * 6.0))) - 0.5) * 1.7)) + (if ((y_7725 as f64) > (f_7729 - 6.0)) { ((((y_7725 as f64) - f_7729) + 6.0) * 0.1) } else { 0.0 }));;
                if (v_7726 < 0.75) {
                    self.f_px_20_0((43 + x_7724), (25 + y_7725), &c_7727, (((0.5 * self.g_P_7150.d[9].get()) * (1.0 - self.f_smooth01_150_3(u_7723, 0.6, 1))) * (if (v_7726 < 0.35) { 1.0 } else { 0.55 })));
                }
                x_7724 = x_7724 + 1;
            }
            y_7725 = y_7725 + 1;
        }
    }

    fn f_px_20_6(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7803: i64 = 0;
        let mut y_2_7804: i64 = 0;
        let mut c_2_7805: Arr<f64> = <Arr<f64>>::u();
        x_2_7803 = x_367;;
        y_2_7804 = i64f(m::floor(y_368));;
        if (((((x_2_7803 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7803 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7804 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7804 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7805 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7804 * 128) + x_2_7803) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7805.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7805.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7805.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7805.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7805.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7805.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_dropFall__1163(&self, s_7730: &R<S6>, e_7731: &R<S13>) {
        let mut y_7732: f64 = f64::NAN;
        let mut i_7733: i64 = 0;
        let mut r_7734: f64 = f64::NAN;
        let mut a_7735: f64 = f64::NAN;
        let mut x_7736: i64 = 0;
        let mut y_2_10392: i64 = 0;
        y_7732 = (26.0 + ((60.0 * e_7731.t_.get()) * e_7731.t_.get()));
        if (y_7732 < 52.0) {
            self.f_px_20_3(79, y_7732, &self.g_PAL_7158.w3_.get(), 1);
            self.f_px_20_6(79, (y_7732 - 1.0), &self.g_PAL_7158.w3_.get(), 0.8);
            if (e_7731.n_.get() == Sym(155)) {
                self.f_px_20_3(79, (y_7732 - 2.0), &self.g_PAL_7158.wh_.get(), 1);
                self.f_px_20_3(79, (y_7732 - 3.0), &self.g_PAL_7158.wh_.get(), 1);
                self.f_px_20_3(80, (y_7732 - 2.0), &self.g_PAL_7158.snM_.get(), 1);
            }
        } else {
            r_7734 = ((e_7731.t_.get() - 0.66) * 7.0);;
            i_7733 = 0;;
            'l1: while (i_7733 < 40) {
                a_7735 = (((i_7733 as f64) / 40.0) * 6.283185307179586);;
                x_7736 = i64f(m::round((79.0 + (m::cos(a_7735) * r_7734))));;
                y_2_10392 = i64f(m::round((52.5 + ((m::sin(a_7735) * r_7734) * 0.3))));;
                if ((((x_7736 > 0) && (x_7736 < 128)) && (y_2_10392 < 64)) && (self.g_G_7138.r().pd_.r().get(((y_2_10392 * 128) + x_7736)) < self.g_P_7150.d[19].get())) {
                    self.f_px_20_0(x_7736, y_2_10392, &self.g_PAL_7158.w3_.get(), (0.7 * self.f_clamp_2_0((1.0 - ((e_7731.t_.get() - 0.66) / 2.0)), 0, 1)));
                }
                i_7733 = i_7733 + 1;
            }
        }
    }

    fn f_happen_1164(&self, k_7737: &R<S9>, s_7738: &R<S6>, late_7739: i64) {
        let mut e_7740: R<S13> = <R<S13>>::u();
        let mut n_7741: Sym = Sym(0);
        e_7740 = s_7738.ev_.get();
        if !e_7740.clone().some() {
            return;
        }
        n_7741 = e_7740.n_.get();;
        if !(late_7739 != 0) {
            if (n_7741 == Sym(150)) {
                self.f_bird_1158(&k_7737, &s_7738, &e_7740);
            }
            return;
        }
        if (n_7741 == Sym(148)) {
            self.f_slip_1157(&k_7737, &e_7740);
        } else {
            if (n_7741 == Sym(147)) {
                self.f_lizard_1159(&k_7737, &s_7738, &e_7740);
            } else {
                if ((n_7741 == Sym(151)) || (n_7741 == Sym(152))) {
                    self.f_tumble_1160(&k_7737, &s_7738, &e_7740);
                } else {
                    if ((n_7741 == Sym(139)) || (n_7741 == Sym(140))) {
                        self.f_drift_1161(&k_7737, &s_7738, &e_7740);
                    } else {
                        if (n_7741 == Sym(153)) {
                            self.f_pour_1162(&k_7737, &s_7738, &e_7740);
                        } else {
                            if ((n_7741 == Sym(154)) || (n_7741 == Sym(155))) {
                                self.f_dropFall__1163(&s_7738, &e_7740);
                            }
                        }
                    }
                }
            }
        }
    }

    fn f_stone_1135(&self, s_7387: &R<S6>) {
        let l_g_LV_7152 = self.g_LV_7152.sl();
        let l_g_BX_7157 = self.g_BX_7157.sl();
        let l_g_WV_7156 = self.g_WV_7156.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7388: i64 = 0;
        let mut j_7389: i64 = 0;
        let mut l_7390: f64 = f64::NAN;
        let mut m_7391: i64 = 0;
        let mut a_7392: f64 = f64::NAN;
        let mut b_7393: f64 = f64::NAN;
        let mut c_7394: f64 = f64::NAN;
        let mut A_7395: Ta<f32> = <Ta<f32>>::u();
        let mut B_7396: Ta<f32> = <Ta<f32>>::u();
        let mut U_7397: Ta<f32> = <Ta<f32>>::u();
        let mut K_7398: Ta<f32> = <Ta<f32>>::u();
        let mut M_7399: Ta<f32> = <Ta<f32>>::u();
        let mut ph_7400: Ta<u8> = <Ta<u8>>::u();
        let mut p2_7401: Ta<u8> = <Ta<u8>>::u();
        let mut lv_7402: Ta<f32> = <Ta<f32>>::u();
        let mut wv_7403: f64 = f64::NAN;
        let mut w2_7404: f64 = f64::NAN;
        let mut s2_7405: i64 = 0;
        let mut bq_7406: f64 = f64::NAN;
        let mut fa_7407: f64 = f64::NAN;
        let mut T_7408: Ta<u8> = <Ta<u8>>::u();
        let mut Q_7409: Ta<u8> = <Ta<u8>>::u();
        let mut x_7410: i64 = 0;
        let mut ko_7411: f64 = f64::NAN;
        let mut l_3_10226: f64 = f64::NAN;
        let mut l_4_10227: i64 = 0;
        a_7392 = l_g_LV_7152.get(0);
        b_7393 = l_g_LV_7152.get(1);
        c_7394 = l_g_LV_7152.get(2);
        A_7395 = self.g_G_7138.r().A_.get();
        B_7396 = self.g_G_7138.r().B_.get();
        U_7397 = self.g_G_7138.r().U_.get();
        K_7398 = self.g_G_7138.r().K_.get();
        M_7399 = self.g_G_7138.r().M_.get();
        ph_7400 = self.g_G_7138.r().ph_.get();
        p2_7401 = self.g_G_7138.r().p2_.get();
        lv_7402 = self.g_G_7138.r().lv_.get();
        wv_7403 = (0.14 * ((1.0 - (0.35 * self.g_P_7150.d[4].get())) - (0.3 * self.g_P_7150.d[9].get())));
        w2_7404 = 0.045;
        s2_7405 = i64f(m::round((s_7387.cy_.get() * 17.0)));
        bq_7406 = self.g_P_7150.d[26].get();
        fa_7407 = (self.g_P_7150.d[27].get() * 0.25);
        Q_7409 = self.g_G_7138.r().m_.get();
        ko_7411 = (1.0 + (0.35 * self.g_P_7150.d[15].get()));
        x_7410 = 0;;
        'l1: while (x_7410 < 128) {
            l_7390 = (((x_7410 as f64) - s_7387.bx_.get()) / 17.0);;
            l_g_BX_7157.set(x_7410, ((bq_7406 * 0.52) / (1.0 + ((l_7390 * l_7390) * 1.3))));;
            x_7410 = x_7410 + 1;
        }
        i_7388 = 0;; j_7389 = 0;;
        'l2: while (i_7388 < 8192) {
            'c2: {
                m_7391 = Q_7409.geti(i_7388);;
                if !(m_7391 != 0) {
                    break 'c2;
                }
                if (m_7391 == 1) {
                    l_3_10226 = ((((((((A_7395.get(i_7388) * a_7392) + (B_7396.get(i_7388) * b_7393)) + (U_7397.get(i_7388) * c_7394)) + (K_7398.get(i_7388) * ko_7411)) + (wv_7403 * l_g_WV_7156.get(ph_7400.geti(i_7388)))) + (w2_7404 * l_g_WV_7156.get((i32i((p2_7401.geti(i_7388) + s2_7405)) & i32i(255))))) + (l_g_BX_7157.get((i32i(i_7388) & i32i(127))) * M_7399.get(i_7388))) + fa_7407);;
                } else {
                    l_3_10226 = ((((((A_7395.get(i_7388) * a_7392) + (B_7396.get(i_7388) * b_7393)) + K_7398.get(i_7388)) + (0.03 * l_g_WV_7156.get(ph_7400.geti(i_7388)))) + ((l_g_BX_7157.get((i32i(i_7388) & i32i(127))) * M_7399.get(i_7388)) * 0.55)) + fa_7407);;
                }
                lv_7402.set(i_7388, l_3_10226);;
                l_4_10227 = (i32f((l_3_10226 * 20.0)) | i32i(0));;
                if (l_4_10227 < 0) {
                    l_4_10227 = 0;;
                } else {
                    if (l_4_10227 >= 20) {
                        l_4_10227 = (20 - 1);;
                    }
                }
                l_4_10227 = (l_4_10227 * 3);;
                T_7408 = (if (m_7391 == 1) { self.g_WR_7153.clone() } else { self.g_SR_7154.clone() });;
                l_g_fb_5.seti(j_7389, T_7408.geti(l_4_10227));;
                l_g_fb_5.seti((j_7389 + 1), T_7408.geti((l_4_10227 + 1)));;
                l_g_fb_5.seti((j_7389 + 2), T_7408.geti((l_4_10227 + 2)));;
            }
            i_7388 = i_7388 + 1; j_7389 = (j_7389 + 3);;
        }
    }

    fn f_polish_1136(&self, k_7412: &R<S9>, s_7413: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7414: i64 = 0;
        let mut j_7415: i64 = 0;
        let mut x_7416: i64 = 0;
        let mut y_7417: i64 = 0;
        let mut S_7418: Ta<f32> = <Ta<f32>>::u();
        let mut lu_7419: f64 = f64::NAN;
        let mut c_7420: Arr<f64> = <Arr<f64>>::u();
        let mut a_7421: f64 = f64::NAN;
        let mut v_7422: f64 = f64::NAN;
        let mut w_7423: i64 = 0;
        let mut wl_7424: Ta<i8> = <Ta<i8>>::u();
        let mut lv_7425: Ta<f32> = <Ta<f32>>::u();
        S_7418 = self.g_G_7138.r().S_.get();
        lu_7419 = self.g_P_7150.d[15].get();
        c_7420 = self.g_CUR_7151.r().get(10);
        w_7423 = i64f(m::floor((s_7413.fo_.get() * 14.0)));
        wl_7424 = self.g_G_7138.r().wl_.get();
        lv_7425 = self.g_G_7138.r().lv_.get();
        if (lu_7419 < 0.03) {
            return;
        }
        y_7417 = 0;;
        'l1: while (y_7417 < 52) {
            x_7416 = 0;;
            'l2: while (x_7416 < 128) {
                'c2: {
                    i_7414 = ((y_7417 * 128) + x_7416);;
                    if ((self.g_G_7138.r().m_.r().geti(i_7414) != 1) || (wl_7424.geti(i_7414) > 8)) {
                        break 'c2;
                    }
                    v_7422 = S_7418.get((2304 + (i32i(((x_7416 * 11) + ((i32i(y_7417) >> (4 & 31)) * 53))) & i32i(255))));;
                    if (v_7422 < (0.62 - (0.06 * lu_7419))) {
                        break 'c2;
                    }
                    a_7421 = (if ((i32i((((y_7417 * 3) - (w_7423 * 1)) + (i32i((x_7416 * 37)) & i32i(63)))) & i32i(31)) < 9) { 0.34 } else { 0.05 });;
                    j_7415 = (i_7414 * 3);;
                    a_7421 = (a_7421 * (lu_7419 * (0.35 + lv_7425.get(i_7414))));;
                    { let t0 = j_7415; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7420.get(0) - (l_g_fb_5.geti(j_7415) as f64)) * a_7421)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7415 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7420.get(1) - (l_g_fb_5.geti((j_7415 + 1)) as f64)) * a_7421)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7415 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7420.get(2) - (l_g_fb_5.geti((j_7415 + 2)) as f64)) * a_7421)); l_g_fb_5.set(t6, t8);  };
                }
                x_7416 = x_7416 + 1;
            }
            y_7417 = y_7417 + 1;
        }
    }

    fn f_put_1137(&self, j_7426: i64, c_7427: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        l_g_fb_5.set(j_7426, c_7427.get(0));;
        l_g_fb_5.set((j_7426 + 1), c_7427.get(1));;
        l_g_fb_5.set((j_7426 + 2), c_7427.get(2));;
    }

    fn f_cover_1138(&self, s_7428: &R<S6>) {
        let mut i_7429: i64 = 0;
        let mut j_7430: i64 = 0;
        let mut sn_7431: f64 = f64::NAN;
        let mut ha_7432: f64 = f64::NAN;
        let mut sl_7433: f64 = f64::NAN;
        let mut lv_7434: Ta<f32> = <Ta<f32>>::u();
        let mut c_7435: i64 = 0;
        let mut l_7436: f64 = f64::NAN;
        let mut S_7437: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut I_7438: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        sn_7431 = self.g_P_7150.d[20].get();
        ha_7432 = self.g_P_7150.d[21].get();
        sl_7433 = self.g_P_7150.d[22].get();
        lv_7434 = self.g_G_7138.r().lv_.get();
        S_7437 = Arr::<Arr<f64>>::of(vec![self.g_PAL_7158.snS_.get(), self.g_PAL_7158.snM_.get(), self.g_PAL_7158.snL_.get()]);
        I_7438 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&self.g_PAL_7158.snS_.get(), &self.g_CUR_7151.r().get(1), 0.35), self.f_mix_4(&self.g_PAL_7158.snM_.get(), &self.g_CUR_7151.r().get(1), 0.3), self.f_mix_4(&self.g_PAL_7158.snM_.get(), &self.g_CUR_7151.r().get(10), 0.5)]);
        if (((sn_7431 < 0.02) && (ha_7432 < 0.02)) && (sl_7433 < 0.02)) {
            return;
        }
        i_7429 = 0;; j_7430 = 0;;
        'l1: while (i_7429 < 8192) {
            'c1: {
                if !(self.g_G_7138.r().m_.r().geti(i_7429) != 0) {
                    break 'c1;
                }
                l_7436 = lv_7434.get(i_7429);;
                c_7435 = (if (l_7436 > 0.52) { 2 } else { (if (l_7436 > 0.36) { 1 } else { 0 }) });;
                if (self.g_G_7138.r().sn_.r().get(i_7429) < sn_7431) {
                    self.f_put_1137(j_7430, &S_7437.get(c_7435));
                } else {
                    if (self.g_G_7138.r().ha_.r().get(i_7429) < (ha_7432 * 0.62)) {
                        self.f_put_1137(j_7430, &S_7437.get(c_7435));
                    } else {
                        if (self.g_G_7138.r().sl_.r().get(i_7429) < (sl_7433 * 0.6)) {
                            self.f_put_1137(j_7430, &I_7438.get(c_7435));
                        }
                    }
                }
            }
            i_7429 = i_7429 + 1; j_7430 = (j_7430 + 3);;
        }
    }

    fn f_bl3_618(&self, j_4057: i64, c_4058: &Arr<f64>, a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_4058.get(0) - (l_g_fb_5.geti(j_4057) as f64)) * a_4059)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_4057 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_4058.get(1) - (l_g_fb_5.geti((j_4057 + 1)) as f64)) * a_4059)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_4057 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_4058.get(2) - (l_g_fb_5.geti((j_4057 + 2)) as f64)) * a_4059)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_evening_1147(&self, k_7552: &R<S9>, s_7553: &R<S6>) {
        let mut a_7554: f64 = f64::NAN;
        let mut x_7555: i64 = 0;
        let mut y_7556: i64 = 0;
        let mut u_7557: f64 = f64::NAN;
        let mut c_7558: Arr<f64> = <Arr<f64>>::u();
        a_7554 = (s_7553.hw_.r().get(1) * self.f_clamp_2_0((((((1.0 - self.g_P_7150.d[4].get()) - self.g_P_7150.d[5].get()) - (self.g_P_7150.d[9].get() * 0.6)) - (self.g_P_7150.d[6].get() * 0.5)) - (self.g_P_7150.d[7].get() * 0.2)), 0, 1));
        c_7558 = self.g_CUR_7151.r().get(9);
        if (a_7554 < 0.03) {
            return;
        }
        y_7556 = 38;;
        'l1: while (y_7556 < 60) {
            u_7557 = (((y_7556 - 38) as f64) / 22.0);;
            x_7555 = i64f(m::round((((77.0 - (u_7557 * 13.0)) - 3.0) - (u_7557 * 3.0))));;
            'l2: while ((x_7555 as f64) < (((77.0 - (u_7557 * 13.0)) + 4.0) + (u_7557 * 5.0))) {
                if (self.g_G_7138.r().m_.r().geti(((y_7556 * 128) + x_7555)) == 2) {
                    self.f_bl3_618((((y_7556 * 128) + x_7555) * 3), &c_7558, (((a_7554 * 0.62) * (1.0 - u_7557)) * (if (((x_7555 as f64) < ((77.0 - (u_7557 * 13.0)) - 1.0)) || ((x_7555 as f64) > (((77.0 - (u_7557 * 13.0)) + 2.0) + (u_7557 * 3.0)))) { 0.55 } else { 1.0 })));
                }
                x_7555 = x_7555 + 1;
            }
            y_7556 = y_7556 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_px_20_7(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7803: i64 = 0;
        let mut y_2_7804: i64 = 0;
        let mut c_2_7805: Arr<f64> = <Arr<f64>>::u();
        x_2_7803 = x_367;;
        y_2_7804 = y_368;;
        if (((((x_2_7803 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7803 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7804 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7804 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7805 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7804 * 128) + x_2_7803) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7805.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7805.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7805.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7805.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7805.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7805.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_heap_1144(&self, s_7524: &R<S6>) {
        let l_g_SR_7154 = self.g_SR_7154.sl();
        let mut x_7525: i64 = 0;
        let mut y_7526: i64 = 0;
        let mut h_7527: f64 = f64::NAN;
        let mut v_7528: f64 = f64::NAN;
        let mut a_7529: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        h_7527 = ((1.2 + (3.4 * s_7524.hp_.get())) * (1.0 - (self.g_P_7150.d[16].get() * 4.8)));
        a_7529 = (if (self.g_P_7150.d[20].get() > 0.4) { Arr::<Arr<f64>>::of(vec![self.g_PAL_7158.snS_.get(), self.g_PAL_7158.snL_.get()]) } else { Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![(l_g_SR_7154.geti(27) as f64), (l_g_SR_7154.geti(28) as f64), (l_g_SR_7154.geti(29) as f64)]), Arr::<f64>::of(vec![(l_g_SR_7154.geti(45) as f64), (l_g_SR_7154.geti(46) as f64), (l_g_SR_7154.geti(47) as f64)])]) });
        x_7525 = 37;;
        'l1: while (x_7525 < 57) {
            'c1: {
                v_7528 = (h_7527 - (m::abs(((x_7525 as f64) - 46.5)) * (if (x_7525 < 46) { 0.55 } else { 0.46 })));;
                if (v_7528 <= 0.0) {
                    break 'c1;
                }
                y_7526 = i64f(m::ceil((49.5 - v_7528)));;
                'l2: while (y_7526 < 50) {
                    self.f_px_20_7(x_7525, y_7526, &(if (x_7525 < 47) { a_7529.get(1) } else { a_7529.get(0) }), 1);
                    y_7526 = y_7526 + 1;
                }
            }
            x_7525 = x_7525 + 1;
        }
    }

    fn f_falls_1143(&self, k_7501: &R<S9>, s_7502: &R<S6>, far_7503: bool) {
        let l_g_SR_7154 = self.g_SR_7154.sl();
        let l_g_BX_7157 = self.g_BX_7157.sl();
        let mut n_7504: i64 = 0;
        let mut f_7505: R<S33> = <R<S33>>::u();
        let mut x_7506: i64 = 0;
        let mut y_7507: f64 = f64::NAN;
        let mut v_7508: f64 = f64::NAN;
        let mut w_7509: f64 = f64::NAN;
        let mut S_7510: Ta<f32> = <Ta<f32>>::u();
        let mut sd_7511: f64 = f64::NAN;
        let mut c0_7512: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7513: Arr<f64> = <Arr<f64>>::u();
        let mut a_7514: i64 = 0;
        let mut i_7515: f64 = f64::NAN;
        let mut t_7516: f64 = f64::NAN;
        let mut wa_7517: f64 = f64::NAN;
        let mut bm_7518: f64 = f64::NAN;
        let mut sl_7519: R<S13> = <R<S13>>::u();
        let mut q_7520: f64 = f64::NAN;
        let mut X_7521: i64 = 0;
        let mut dr_7522: f64 = f64::NAN;
        let mut c2_7523: Arr<f64> = <Arr<f64>>::u();
        let mut w_3_10273: f64 = f64::NAN;
        let mut c0_3_10275: Arr<f64> = <Arr<f64>>::u();
        let mut c1_3_10277: Arr<f64> = <Arr<f64>>::u();
        let mut y_3_10280: f64 = f64::NAN;
        let mut y_4_10281: f64 = f64::NAN;
        let mut v_3_10283: f64 = f64::NAN;
        let mut v_4_10284: f64 = f64::NAN;
        let mut x_3_10287: i64 = 0;
        let mut x_4_10288: f64 = f64::NAN;
        let mut i_3_10290: f64 = f64::NAN;
        let mut i_4_10291: i64 = 0;
        let mut X_3_10293: f64 = f64::NAN;
        S_7510 = self.g_G_7138.r().S_.get();
        sd_7511 = (((self.g_P_7150.d[2].get() * (1.0 - self.g_P_7150.d[16].get())) * (1.0 - self.g_P_7150.d[20].get())) * (1.0 - self.g_P_7150.d[21].get()));
        t_7516 = s_7502.fo_.get();
        wa_7517 = self.g_P_7150.d[16].get();
        sl_7519 = (if (s_7502.ev_.get().some() && (s_7502.ev_.r().n_.get() == Sym(148))) { s_7502.ev_.get() } else { <R<S13>>::u() });
        n_7504 = 0;;
        'l1: while (n_7504 < 4) {
            'c1: {
                if ((n_7504 == 2) != far_7503) {
                    break 'c1;
                }
                f_7505 = self.g_FALL_7144.get(n_7504);;
                if ((sd_7511 > 0.02) && (n_7504 < 3)) {
                    w_7509 = ((if (n_7504 == 2) { 0.4 } else { (0.7 + (1.1 * sd_7511)) }) * m::min(1.0, (sd_7511 * 5.0)));;
                    c0_7512 = Arr::<f64>::of(vec![(l_g_SR_7154.geti(45) as f64), (l_g_SR_7154.geti(46) as f64), (l_g_SR_7154.geti(47) as f64)]);;
                    c1_7513 = self.g_PAL_7158.wh_.get();;
                    c2_7523 = Arr::<f64>::of(vec![(l_g_SR_7154.geti(30) as f64), (l_g_SR_7154.geti(31) as f64), (l_g_SR_7154.geti(32) as f64)]);
                    y_7507 = f_7505.y_.get();;
                    'l2: while (y_7507 < f_7505.b_.get()) {
                        v_7508 = ((y_7507 - f_7505.y_.get()) / (f_7505.b_.get() - f_7505.y_.get()));;
                        dr_7522 = ((((self.g_P_7150.d[3].get() * v_7508) * v_7508) * (3.0 + (2.0 * m::sin(((t_7516 * 1.1) + (n_7504 as f64)))))) + (m::min(1.0, (v_7508 * 6.0)) * (if (n_7504 == 1) { (-0.6) } else { 0.6 })));;
                        x_7506 = i64f(m::round((f_7505.x_.get() - w_7509)));;
                        'l3: while (x_7506 <= i64f(m::round((f_7505.x_.get() + w_7509)))) {
                            'c3: {
                                i_7515 = S_7510.get(((i32i(((x_7506 * 19) + (n_7504 * 40))) & i32i(255)) + i32i(i32i((i32i(i64f(m::floor(((y_7507 * 1.3) - (t_7516 * 34.0))))) & i32i(63))) << (8 & 31))));;
                                if ((x_7506 != i64f(m::round(f_7505.x_.get()))) && (i_7515 < (0.6 - (sd_7511 * 0.12)))) {
                                    break 'c3;
                                }
                                X_7521 = i64f(m::round(((x_7506 as f64) + dr_7522)));;
                                bm_7518 = l_g_BX_7157.get(self.f_clamp_2_1(X_7521, 0, 127));;
                                a_7514 = (if ((bm_7518 > 0.1) && ((i32i(((x_7506 * 11) + (i64f(m::floor((y_7507 - (t_7516 * 26.0)))) * 7))) & i32i(31)) < 3)) { 1 } else { 0 });;
                                self.f_px_20_6(X_7521, y_7507, &(if (a_7514 != 0) { c1_7513.clone() } else { (if (i_7515 > 0.53) { c0_7512.clone() } else { c2_7523.clone() }) }), (if (a_7514 != 0) { 0.95 } else { 0.85 }));
                            }
                            x_7506 = x_7506 + 1;
                        }
                        y_7507 = y_7507 + 1.0;
                    }
                }
                if (wa_7517 > 0.03) {
                    w_3_10273 = (f_7505.w_.get() * self.f_clamp_2_3(((wa_7517 * 1.5) - (if (n_7504 == 3) { 0.5 } else { 0.1 })), 0, 1.5));;
                    if (w_3_10273 <= 0.05) {
                        break 'c1;
                    }
                    c0_3_10275 = self.g_PAL_7158.w2_.get();;
                    c1_3_10277 = self.g_PAL_7158.w3_.get();;
                    y_3_10280 = f_7505.y_.get();;
                    'l4: while (y_3_10280 < f_7505.b_.get()) {
                        v_3_10283 = ((y_3_10280 - f_7505.y_.get()) / (f_7505.b_.get() - f_7505.y_.get()));;
                        if (v_3_10283 > (wa_7517 * 9.0)) {
                            break 'l4;
                        }
                        X_3_10293 = ((f_7505.x_.get() + (((self.g_P_7150.d[3].get() * v_3_10283) * v_3_10283) * 3.0)) + (((if (n_7504 == 1) { (-1) } else { (if (n_7504 == 3) { 0 } else { 1 }) }) as f64) * m::min(1.5, (v_3_10283 * 7.0))));;
                        q_7520 = (w_3_10273 * (0.75 + (0.5 * v_3_10283)));;
                        x_3_10287 = i64f(m::round((X_3_10293 - q_7520)));;
                        'l5: while (x_3_10287 <= i64f(m::round((X_3_10293 + q_7520)))) {
                            'c5: {
                                i_3_10290 = S_7510.get(((i32i(((x_3_10287 * 17) + (n_7504 * 40))) & i32i(255)) + i32i(i32i((i32i(i64f(m::floor(((y_3_10280 * 0.9) - (t_7516 * 26.0))))) & i32i(63))) << (8 & 31))));;
                                if (i_3_10290 < (0.38 + ((0.2 * m::abs(((x_3_10287 as f64) - X_3_10293))) / (q_7520 + 0.5)))) {
                                    break 'c5;
                                }
                                self.f_px_20_6(x_3_10287, y_3_10280, &(if (i_3_10290 > 0.56) { c1_3_10277.clone() } else { c0_3_10275.clone() }), 0.92);
                            }
                            x_3_10287 = x_3_10287 + 1;
                        }
                        y_3_10280 = y_3_10280 + 1.0;
                    }
                    if (wa_7517 > 0.3) {
                        i_4_10291 = 0;;
                        'l6: while (i_4_10291 < 7) {
                            v_4_10284 = self.f_m1_619_1(((t_7516 * 1.4) + self.f_hsh_615_1(((i_4_10291 * 3) + n_7504))), 1);;
                            x_4_10288 = (f_7505.x_.get() + ((((self.f_hsh_615_1(((i_4_10291 * 7) + (n_7504 * 5))) - 0.5) * 12.0) * w_3_10273) * v_4_10284));;
                            y_4_10281 = (f_7505.b_.get() - (((m::sin((v_4_10284 * 3.141592653589793)) * (1.5 + (3.0 * self.f_hsh_615_1((i_4_10291 + (n_7504 * 9)))))) * w_3_10273) * 0.7));;
                            self.f_px_20_4(x_4_10288, y_4_10281, &c1_3_10277, 0.85);
                            if ((i32i(i_4_10291) & i32i(1)) != 0) {
                                self.f_px_20_4((x_4_10288 + 1.0), y_4_10281, &c1_3_10277, 0.6);
                            }
                            i_4_10291 = i_4_10291 + 1;
                        }
                    }
                }
            }
            n_7504 = n_7504 + 1;
        }
        if ((!far_7503 && (self.g_P_7150.d[16].get() < 0.2)) && (self.g_P_7150.d[17].get() < 0.3)) {
            self.f_heap_1144(&s_7502);
        }
    }

    fn f_juniper_1142(&self, k_7488: &R<S9>, s_7489: &R<S6>) {
        let mut x_7490: i64 = 0;
        let mut y_7491: i64 = 0;
        let mut c_7492: i64 = 0;
        let mut w_7493: f64 = f64::NAN;
        let mut i_7494: i64 = 0;
        let mut bo_7495: f64 = f64::NAN;
        let mut sn_7496: f64 = f64::NAN;
        let mut X_7497: i64 = 0;
        let mut g0_7498: Arr<f64> = <Arr<f64>>::u();
        let mut g1_7499: Arr<f64> = <Arr<f64>>::u();
        let mut b_7500: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut y_2_10263: i64 = 0;
        let mut x_3_10265: i64 = 0;
        let mut c_2_10268: Arr<f64> = <Arr<f64>>::u();
        bo_7495 = self.g_P_7150.d[3].get();
        sn_7496 = (self.g_P_7150.d[20].get() + (0.5 * self.g_P_7150.d[22].get()));
        g0_7498 = self.f_mix_4(&self.g_CUR_7151.r().get(5), &Arr::of(vec![20.0, 112.0, 92.0]), 0.7);
        g1_7499 = self.f_mix_4(&self.f_mix_4(&self.g_CUR_7151.r().get(7), &Arr::of(vec![88.0, 184.0, 120.0]), 0.74), &self.g_CUR_7151.r().get(10), 0.1);
        b_7500 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&self.g_CUR_7151.r().get(5), &Arr::of(vec![44.0, 20.0, 48.0]), 0.55), self.f_mix_4(&self.g_CUR_7151.r().get(7), &Arr::of(vec![160.0, 120.0, 128.0]), 0.5)]);
        y_7491 = 0;;
        'l1: while (y_7491 < 4) {
            x_7490 = (-8);;
            'l2: while (x_7490 < 9) {
                if (((x_7490 as f64) > vg(&([-3.0, -5.0, -7.0, -7.0]), y_7491)) && ((x_7490 as f64) < vg(&([3.0, 4.0, 6.0, 8.0]), y_7491))) {
                    i_7494 = (71 + x_7490);;
                    self.f_px_20_7(i_7494, (39 + y_7491), &(if ((y_7491 < 1) || ((y_7491 == 1) && (x_7490 < (-3)))) { (if (sn_7496 > 0.35) { self.g_PAL_7158.snL_.get() } else { self.g_CUR_7151.r().get(8) }) } else { (if ((i32i((y_7491 + (i32i(x_7490) >> (2 & 31)))) & i32i(1)) != 0) { self.f_mix_4(&self.g_CUR_7151.r().get(6), &self.g_CUR_7151.r().get(7), (if (x_7490 < 0) { 0.75 } else { 0.45 })) } else { self.f_mix_4(&self.g_CUR_7151.r().get(6), &self.g_CUR_7151.r().get(7), (if (x_7490 < 0) { 0.4 } else { 0.1 })) }) }), 1);
                }
                x_7490 = x_7490 + 1;
            }
            y_7491 = y_7491 + 1;
        }
        y_2_10263 = 0;;
        'l3: while ((y_2_10263 as f64) < self.g_JU_7184.h_.get()) {
            w_7493 = (m::pow(((self.g_JU_7184.h_.get() - (y_2_10263 as f64)) / self.g_JU_7184.h_.get()), 1.5) * ((bo_7495 * (1.6 + (1.1 * m::sin((k_7488.t_.get() * 3.1))))) + (0.35 * m::sin((k_7488.t_.get() * 0.9)))));;
            x_3_10265 = 0;;
            'l4: while ((x_3_10265 as f64) < self.g_JU_7184.w_.get()) {
                'c4: {
                    c_7492 = self.g_JU_7184.a_.r().getif((((y_2_10263 as f64) * self.g_JU_7184.w_.get()) + (x_3_10265 as f64)));;
                    if !(c_7492 != 0) {
                        break 'c4;
                    }
                    X_7497 = ((64 + x_3_10265) + i64f(m::round(w_7493)));;
                    if (c_7492 == 98) {
                        c_2_10268 = b_7500.get((if (self.g_JU_7184.a_.r().getif(((((y_2_10263 as f64) * self.g_JU_7184.w_.get()) + (x_3_10265 as f64)) - 1.0)) == 98) { 1 } else { 0 }));;
                    } else {
                        c_2_10268 = (if (c_7492 == 71) { g1_7499.clone() } else { g0_7498.clone() });;
                    }
                    if ((((sn_7496 > 0.3) && (y_2_10263 < 9)) && (!(y_2_10263 != 0) || !(self.g_JU_7184.a_.r().getif(((((y_2_10263 - 1) as f64) * self.g_JU_7184.w_.get()) + (x_3_10265 as f64))) != 0))) && (self.g_JU_7184.a_.r().getif((((y_2_10263 as f64) * self.g_JU_7184.w_.get()) + (x_3_10265 as f64))) != 98)) {
                        c_2_10268 = self.g_PAL_7158.snL_.get();;
                    }
                    self.f_px_20_7(X_7497, (27 + y_2_10263), &c_2_10268, 1);
                }
                x_3_10265 = x_3_10265 + 1;
            }
            y_2_10263 = y_2_10263 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_log__1141(&self, k_7475: &R<S9>, s_7476: &R<S6>) {
        let l_g_BX_7157 = self.g_BX_7157.sl();
        let l_g_LV_7152 = self.g_LV_7152.sl();
        let mut x_7477: f64 = f64::NAN;
        let mut y_7478: i64 = 0;
        let mut v_7479: f64 = f64::NAN;
        let mut c_7480: i64 = 0;
        let mut b_7481: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut yy_7482: f64 = f64::NAN;
        let mut h_7483: f64 = f64::NAN;
        let mut sn_7484: f64 = f64::NAN;
        let mut i_7485: i64 = 0;
        let mut q_7486: f64 = f64::NAN;
        let mut bq_7487: f64 = f64::NAN;
        let mut x_2_10250: f64 = f64::NAN;
        let mut yy_3_10253: f64 = f64::NAN;
        let mut h_3_10255: f64 = f64::NAN;
        let mut y_3_10258: i64 = 0;
        let mut q_3_10260: f64 = f64::NAN;
        b_7481 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&self.g_CUR_7151.r().get(5), &Arr::of(vec![60.0, 36.0, 56.0]), 0.35), self.f_mix_4(&self.g_CUR_7151.r().get(6), &Arr::of(vec![124.0, 88.0, 104.0]), 0.45), self.f_mix_4(&self.g_CUR_7151.r().get(8), &Arr::of(vec![200.0, 168.0, 152.0]), 0.45), self.f_mix_4(&self.g_CUR_7151.r().get(9), &self.g_CUR_7151.r().get(10), 0.35)]);
        sn_7484 = ((self.g_P_7150.d[20].get() + (self.g_P_7150.d[22].get() * 0.6)) + (self.g_P_7150.d[21].get() * 0.7));
        x_7477 = self.g_LG_7182.x0_.get();;
        'l1: while (x_7477 <= self.g_LG_7182.x1_.get()) {
            'c1: {
                v_7479 = ((x_7477 - self.g_LG_7182.x0_.get()) / (self.g_LG_7182.x1_.get() - self.g_LG_7182.x0_.get()));;
                yy_7482 = (self.g_LG_7182.y0_.get() + ((self.g_LG_7182.y1_.get() - self.g_LG_7182.y0_.get()) * v_7479));;
                h_7483 = (3.6 - (v_7479 * 1.1));;
                if (self.g_G_7138.r().wl_.r().getif((((i64f(m::floor(yy_7482)) * 128) as f64) + x_7477)) > 4) {
                    break 'c1;
                }
                bq_7487 = (l_g_BX_7157.getf(x_7477) * 0.7);;
                y_7478 = i64f(m::round(yy_7482));;
                'l2: while (y_7478 < i64f(m::round((yy_7482 + h_7483)))) {
                    q_7486 = ((y_7478 as f64) - yy_7482);;
                    c_7480 = (if (q_7486 < 0.8) { 2 } else { (if (q_7486 < 2.0) { 1 } else { 0 }) });;
                    if ((bq_7487 > 0.2) && (c_7480 < 2)) {
                        c_7480 = c_7480 + 1;
                    }
                    if ((q_7486 < 0.8) && ((bq_7487 > 0.2) || (l_g_LV_7152.get(1) > 0.7))) {
                        c_7480 = 3;;
                    }
                    if (((((x_7477 * 3.0) + ((y_7478 * 5) as f64)) % 17.0) < 3.0) && (c_7480 != 0)) {
                        c_7480 = c_7480 - 1;
                    }
                    self.f_px_20_5(x_7477, y_7478, &b_7481.get(c_7480), 1);
                    y_7478 = y_7478 + 1;
                }
                if (sn_7484 > 0.25) {
                    self.f_px_20_1(x_7477, (i64f(m::round(yy_7482)) - 1), &self.g_PAL_7158.snM_.get(), self.f_clamp_2_0(((sn_7484 * 2.0) - 0.5), 0, 1));
                    if (sn_7484 > 0.6) {
                        self.f_px_20_5(x_7477, i64f(m::round(yy_7482)), &self.g_PAL_7158.snL_.get(), 1);
                    }
                }
            }
            x_7477 = x_7477 + 1.0;
        }
        q_3_10260 = (m::sin((k_7475.t_.get() * (1.0 + (2.0 * self.g_P_7150.d[3].get())))) * (0.3 + self.g_P_7150.d[3].get()));;
        self.f_eline_143(66.0, 27.0, 64.0, 32.0, &b_7481.get(1), 1);
        self.f_eline_143(65.0, 27.0, (67.0 + q_3_10260), 30.0, &b_7481.get(1), 1);
        self.f_eline_143(83.0, 25.0, 85.0, 28.0, &b_7481.get(0), 1);
        self.f_eline_143(87.0, 22.0, 90.0, 17.0, &b_7481.get(1), 1);
        self.f_eline_143(88.0, 20.0, 87.0, 17.0, &b_7481.get(1), 1);
        if (self.g_P_7150.d[23].get() > 0.15) {
            i_7485 = 0;;
            'l3: while (i_7485 < 6) {
                'c3: {
                    x_2_10250 = vg(&([60.0, 70.0, 74.0, 79.0, 82.0, 91.0]), i_7485);;
                    h_3_10255 = (vg(&([3.0, 4.0, 2.0, 5.0, 3.0, 3.0]), i_7485) * self.f_smooth01_150_4(self.g_P_7150.d[23].get(), (0.1 + ((i_7485 as f64) * 0.05)), 0.9));;
                    yy_3_10253 = ((self.g_LG_7182.y0_.get() + (((self.g_LG_7182.y1_.get() - self.g_LG_7182.y0_.get()) * (x_2_10250 - self.g_LG_7182.x0_.get())) / 39.0)) + 3.0);;
                    if (((s_7476.ev_.get().some() && (s_7476.ev_.r().n_.get() == Sym(155))) && (i_7485 == 3)) && (s_7476.ev_.r().t_.get() > 0.6)) {
                        break 'c3;
                    }
                    y_3_10258 = 0;;
                    'l4: while ((y_3_10258 as f64) < h_3_10255) {
                        self.f_px_20_4(x_2_10250, (yy_3_10253 + (y_3_10258 as f64)), &(if ((y_3_10258 as f64) > (h_3_10255 - 2.0)) { self.g_PAL_7158.wh_.get() } else { self.g_PAL_7158.snM_.get() }), 0.95);
                        y_3_10258 = y_3_10258 + 1;
                    }
                }
                i_7485 = i_7485 + 1;
            }
        }
    }

    fn f_beam_1146(&self, k_7538: &R<S9>, s_7539: &R<S6>) {
        let mut y_7540: i64 = 0;
        let mut x_7541: i64 = 0;
        let mut u_7542: f64 = f64::NAN;
        let mut xt_7543: f64 = f64::NAN;
        let mut w_7544: f64 = f64::NAN;
        let mut a_7545: f64 = f64::NAN;
        let mut c_7546: Arr<f64> = <Arr<f64>>::u();
        let mut v_7547: f64 = f64::NAN;
        let mut e_7548: f64 = f64::NAN;
        let mut B_7549: f64 = f64::NAN;
        let mut i_7550: i64 = 0;
        let mut q_7551: f64 = f64::NAN;
        let mut y_2_10305: i64 = 0;
        let mut y_3_10306: i64 = 0;
        let mut y_4_10307: f64 = f64::NAN;
        let mut x_3_10309: i64 = 0;
        let mut x_4_10310: i64 = 0;
        let mut x_5_10311: f64 = f64::NAN;
        let mut u_3_10313: f64 = f64::NAN;
        let mut u_4_10314: f64 = f64::NAN;
        let mut v_3_10316: f64 = f64::NAN;
        let mut v_4_10317: f64 = f64::NAN;
        let mut v_5_10318: f64 = f64::NAN;
        let mut e_3_10320: f64 = f64::NAN;
        let mut e_4_10321: f64 = f64::NAN;
        let mut xt_3_10323: f64 = f64::NAN;
        let mut w_3_10325: f64 = f64::NAN;
        let mut i_3_10327: i64 = 0;
        a_7545 = self.g_P_7150.d[26].get();
        c_7546 = self.g_CUR_7151.r().get(10);
        B_7549 = (49.0 + (3.0 * m::sin((s_7539.bp_.get() * 0.7))));
        if (a_7545 < 0.02) {
            return;
        }
        y_7540 = i64f(m::floor((B_7549 - 4.0)));;
        'l1: while ((y_7540 as f64) < (B_7549 + 5.0)) {
            x_7541 = i64f(m::floor((s_7539.bx_.get() - 13.0)));;
            'l2: while ((x_7541 as f64) < (s_7539.bx_.get() + 14.0)) {
                u_7542 = (((x_7541 as f64) - s_7539.bx_.get()) / 12.0);;
                v_7547 = (((y_7540 as f64) - B_7549) / 3.7);;
                e_7548 = ((u_7542 * u_7542) + (v_7547 * v_7547));;
                if ((e_7548 < 1.0) && (self.g_G_7138.r().m_.r().geti(((y_7540 * 128) + x_7541)) == 2)) {
                    self.f_bl3_618((((y_7540 * 128) + x_7541) * 3), &c_7546, (a_7545 * (if (e_7548 < 0.4) { 0.85 } else { (if (e_7548 < 0.72) { 0.58 } else { 0.3 }) })));
                }
                x_7541 = x_7541 + 1;
            }
            y_7540 = y_7540 + 1;
        }
        y_2_10305 = 0;;
        'l3: while ((y_2_10305 as f64) < B_7549) {
            u_3_10313 = ((y_2_10305 as f64) / B_7549);;
            xt_7543 = (83.0 + ((s_7539.bx_.get() - 83.0) * u_3_10313));;
            w_7544 = (2.4 + (6.0 * u_3_10313));;
            x_3_10309 = i64f(m::ceil((xt_7543 - w_7544)));;
            'l4: while ((x_3_10309 as f64) <= (xt_7543 + w_7544)) {
                'c4: {
                    v_3_10316 = (m::abs(((x_3_10309 as f64) - xt_7543)) / w_7544);;
                    if ((x_3_10309 < 0) || (x_3_10309 > 127)) {
                        break 'c4;
                    }
                    e_3_10320 = (if (self.g_G_7138.r().m_.r().geti(((y_2_10305 * 128) + x_3_10309)) != 0) { 1.0 } else { 0.45 });;
                    self.f_bl3_618((((y_2_10305 * 128) + x_3_10309) * 3), &c_7546, (((a_7545 * (if (v_3_10316 < 0.45) { 0.62 } else { (if (v_3_10316 < 0.8) { 0.44 } else { 0.2 }) })) * (0.7 + (0.3 * u_3_10313))) * e_3_10320));
                }
                x_3_10309 = x_3_10309 + 1;
            }
            y_2_10305 = y_2_10305 + 1;
        }
        e_4_10321 = self.g_G_7138.r().pd_.r().get(((i64f(m::floor(B_7549)) * 128) + i64f(m::round(s_7539.bx_.get()))));;
        q_7551 = ((a_7545 * (1.0 - self.f_smooth01_150_4(e_4_10321, 0.35, 0.8))) * self.f_smooth01_150_4(self.g_P_7150.d[19].get(), 0.2, 0.5));;
        if (q_7551 > 0.04) {
            y_3_10306 = 24;;
            'l5: while (y_3_10306 < 47) {
                x_4_10310 = 92;;
                'l6: while (x_4_10310 < 124) {
                    'c6: {
                        i_7550 = ((y_3_10306 * 128) + x_4_10310);;
                        if ((self.g_G_7138.r().m_.r().geti(i_7550) != 1) || (self.g_G_7138.r().wl_.r().geti(i_7550) == 8)) {
                            break 'c6;
                        }
                        v_4_10317 = m::abs((m::sin(((((x_4_10310 as f64) * 0.3) + (m::sin((((y_3_10306 as f64) * 0.36) + (k_7538.t_.get() * 0.8))) * 1.7)) + (k_7538.t_.get() * 0.4))) + m::sin(((((y_3_10306 as f64) * 0.44) - ((x_4_10310 as f64) * 0.12)) - (k_7538.t_.get() * 0.6)))));;
                        if (v_4_10317 < 0.3) {
                            self.f_bl3_618((i_7550 * 3), &c_7546, ((q_7551 * 0.42) * (1.0 - (((x_4_10310 - 92) as f64) / 40.0))));
                        }
                    }
                    x_4_10310 = x_4_10310 + 1;
                }
                y_3_10306 = y_3_10306 + 1;
            }
        }
        i_3_10327 = 0;;
        'l7: while (i_3_10327 < 20) {
            u_4_10314 = self.f_m1_619_1((self.f_hsh_615_0(((i_3_10327 as f64) * 5.1)) + ((k_7538.t_.get() * (0.012 + (0.014 * self.f_hsh_615_1(i_3_10327)))) * (1.0 + (3.0 * self.g_P_7150.d[3].get())))), 1);;
            y_4_10307 = (u_4_10314 * (B_7549 - 1.0));;
            xt_3_10323 = (83.0 + ((s_7539.bx_.get() - 83.0) * u_4_10314));;
            w_3_10325 = (1.6 + (4.6 * u_4_10314));;
            x_5_10311 = (xt_3_10323 + (w_3_10325 * m::sin((((i_3_10327 as f64) * 2.4) + ((k_7538.t_.get() * 0.35) * ((if ((i32i(i_3_10327) & i32i(1)) != 0) { 1 } else { (-1) }) as f64))))));;
            v_5_10318 = (0.5 + (0.5 * m::sin(((k_7538.t_.get() * 1.6) + ((i_3_10327 as f64) * 1.9)))));;
            if (v_5_10318 > 0.3) {
                self.f_px_20_4(x_5_10311, y_4_10307, &Arr::of(vec![255.0, 255.0, 255.0]), ((a_7545 * v_5_10318) * 0.95));
            }
            if ((i_3_10327 < 5) && (v_5_10318 > 0.6)) {
                self.f_px_20_4((x_5_10311 + 1.0), y_4_10307, &c_7546, (a_7545 * 0.7));
            }
            i_3_10327 = i_3_10327 + 1;
        }
    }

    fn f_pool_1139(&self, k_7439: &R<S9>, s_7440: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7441: i64 = 0;
        let mut y_7442: i64 = 0;
        let mut i_7443: i64 = 0;
        let mut j_7444: i64 = 0;
        let mut z_7445: i64 = 0;
        let mut v_7446: f64 = f64::NAN;
        let mut p_7447: f64 = f64::NAN;
        let mut q_7448: i64 = 0;
        let mut t_7449: f64 = f64::NAN;
        let mut r_7450: f64 = f64::NAN;
        let mut c_7451: Arr<f64> = <Arr<f64>>::u();
        let mut ed_7452: Arr<f64> = <Arr<f64>>::u();
        let mut a_7453: f64 = f64::NAN;
        let mut ice_7454: f64 = f64::NAN;
        let mut I_7455: Arr<f64> = <Arr<f64>>::u();
        p_7447 = self.g_P_7150.d[19].get();
        t_7449 = k_7439.t_.get();
        r_7450 = (((0.4 + (1.5 * self.g_P_7150.d[3].get())) + (0.8 * self.g_P_7150.d[11].get())) + (0.4 * self.g_P_7150.d[12].get()));
        c_7451 = self.g_PAL_7158.w1_.get();
        ed_7452 = self.g_PAL_7158.w3_.get();
        ice_7454 = m::max((self.g_P_7150.d[22].get() * 0.8), (self.g_P_7150.d[20].get() * 0.66));
        I_7455 = self.f_mix_4(&self.g_PAL_7158.snM_.get(), &self.g_CUR_7151.r().get(1), 0.4);
        if (p_7447 < 0.02) {
            return;
        }
        y_7442 = 46;;
        'l1: while (y_7442 < 63) {
            x_7441 = 52;;
            'l2: while (x_7441 < 114) {
                'c2: {
                    i_7443 = ((y_7442 * 128) + x_7441);;
                    v_7446 = self.g_G_7138.r().pd_.r().get(i_7443);;
                    if (v_7446 >= p_7447) {
                        break 'c2;
                    }
                    j_7444 = (i_7443 * 3);;
                    if ((ice_7454 > 0.05) && (v_7446 > (p_7447 - (0.3 * ice_7454)))) {
                        self.f_put_1137(j_7444, &(if (v_7446 > (p_7447 - (0.14 * ice_7454))) { self.g_PAL_7158.snM_.get() } else { I_7455.clone() }));
                        break 'c2;
                    }
                    z_7445 = ((self.g_G_7138.r().mi_.r().geti(i_7443) * 128) + self.f_clamp_2_1((x_7441 + i64f(m::round(((m::sin((((y_7442 as f64) * 1.1) + (t_7449 * 1.5))) * r_7450) + (((x_7441 - 83) as f64) * (-0.12)))))), 0, 127));;
                    q_7448 = (z_7445 * 3);;
                    a_7453 = (0.2 + (0.1 * ((if (v_7446 > (p_7447 - 0.1)) { 1 } else { 0 }) as f64)));;
                    l_g_fb_5.set(j_7444, ((l_g_fb_5.geti(q_7448) as f64) + ((c_7451.get(0) - (l_g_fb_5.geti(q_7448) as f64)) * a_7453)));;
                    l_g_fb_5.set((j_7444 + 1), ((l_g_fb_5.geti((q_7448 + 1)) as f64) + ((c_7451.get(1) - (l_g_fb_5.geti((q_7448 + 1)) as f64)) * a_7453)));;
                    l_g_fb_5.set((j_7444 + 2), ((l_g_fb_5.geti((q_7448 + 2)) as f64) + ((c_7451.get(2) - (l_g_fb_5.geti((q_7448 + 2)) as f64)) * a_7453)));;
                    if ((v_7446 > (p_7447 - 0.075)) && (y_7442 < 54)) {
                        self.f_bl3_618(j_7444, &ed_7452, 0.4);
                    } else {
                        if (((i32i((((y_7442 * 5) + i64f(m::round((m::sin(((t_7449 * 0.5) + (y_7442 as f64))) * 6.0)))) + x_7441)) & i32i(31)) < 5) && ((i32i(y_7442) & i32i(1)) != 0)) {
                            self.f_bl3_618(j_7444, &ed_7452, 0.3);
                        }
                    }
                }
                x_7441 = x_7441 + 1;
            }
            y_7442 = y_7442 + 1;
        }
    }

    fn f_water_1140(&self, k_7456: &R<S9>, s_7457: &R<S6>) {
        let mut i_7458: i64 = 0;
        let mut j_7459: i64 = 0;
        let mut u_7460: i64 = 0;
        let mut v_7461: f64 = f64::NAN;
        let mut l_7462: f64 = f64::NAN;
        let mut F_7463: f64 = f64::NAN;
        let mut sp_7464: f64 = f64::NAN;
        let mut N_7465: Ta<f32> = <Ta<f32>>::u();
        let mut S_7466: Ta<f32> = <Ta<f32>>::u();
        let mut U_7467: Ta<i16> = <Ta<i16>>::u();
        let mut V_7468: Ta<i16> = <Ta<i16>>::u();
        let mut f_7469: Ta<f32> = <Ta<f32>>::u();
        let mut w_7470: f64 = f64::NAN;
        let mut T_7471: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut fr_7472: f64 = f64::NAN;
        let mut su_7473: f64 = f64::NAN;
        let mut y_7474: i64 = 0;
        let mut l_2_10247: f64 = f64::NAN;
        i_7458 = (36 * 128);
        F_7463 = self.g_P_7150.d[17].get();
        sp_7464 = self.g_P_7150.d[18].get();
        N_7465 = self.g_G_7138.r().N_.get();
        S_7466 = self.g_G_7138.r().S_.get();
        U_7467 = self.g_G_7138.r().u_.get();
        V_7468 = self.g_G_7138.r().v_.get();
        f_7469 = self.g_G_7138.r().fl_.get();
        w_7470 = s_7457.wp_.get();
        T_7471 = Arr::<Arr<f64>>::of(vec![self.g_PAL_7158.w0_.get(), self.f_mix_4(&self.g_PAL_7158.w0_.get(), &self.g_PAL_7158.w1_.get(), 0.6), self.f_mix_4(&self.g_PAL_7158.w1_.get(), &self.g_PAL_7158.w2_.get(), 0.25), self.g_PAL_7158.w2_.get(), self.g_PAL_7158.w3_.get()]);
        su_7473 = (if (s_7457.su_.get().is_nan()) { -1.0 } else { s_7457.su_.get() });
        if (F_7463 < 0.03) {
            return;
        }
        j_7459 = (i_7458 * 3);;
        'l1: while (i_7458 < 8192) {
            'c1: {
                v_7461 = f_7469.get(i_7458);;
                if (v_7461 >= F_7463) {
                    break 'c1;
                }
                y_7474 = (i32i(i_7458) >> (7 & 31));;
                u_7460 = U_7467.geti(i_7458);;
                l_7462 = self.f_sm__1120(&N_7465, ((u_7460 as f64) * 0.95), (((V_7468.geti(i_7458) as f64) * 0.5) + (w_7470 * 0.6)));;
                l_2_10247 = (((((l_7462 * 0.72) + (self.f_sm__1120(&N_7465, (((u_7460 as f64) * 1.5) + 40.0), (((V_7468.geti(i_7458) as f64) * 0.95) + (w_7470 * 1.3))) * 0.44)) + ((0.05 + (0.07 * F_7463)) * m::sin((((((V_7468.geti(i_7458) as f64) * 0.34) + (w_7470 * 0.3)) + (l_7462 * 9.0)) + ((u_7460 as f64) * 0.03))))) + ((F_7463 - 0.5) * 0.1)) - 0.02);;
                if (v_7461 > (F_7463 - 0.045)) {
                    l_2_10247 = (l_2_10247 + (0.14 * (l_2_10247 - 0.2)));;
                }
                if (su_7473 > 0.0) {
                    fr_7472 = ((((y_7474 as f64) - su_7473) + (((((i_7458 % 128) - 72) * ((i_7458 % 128) - 72)) as f64) * 0.0022)) - (5.0 * (N_7465.get(((i32i(((i32i(i_7458) & i32i(127)) * 3)) & i32i(255)) + 2560)) - 0.5)));;
                    if ((fr_7472 < 0.0) && (fr_7472 > (-3.0 - ((su_7473 - 36.0) * 0.24)))) {
                        l_2_10247 = (l_2_10247 + ((0.22 * (1.0 + (fr_7472 / (3.0 + ((su_7473 - 36.0) * 0.24))))) + 0.06));;
                    }
                }
                self.f_put_1137(j_7459, &T_7471.get((if (l_2_10247 > 0.8) { 4 } else { (if (l_2_10247 > 0.7) { 3 } else { (if (l_2_10247 > 0.58) { 2 } else { (if (l_2_10247 > 0.47) { 1 } else { 0 }) }) }) })));
            }
            i_7458 = i_7458 + 1; j_7459 = (j_7459 + 3);;
        }
    }

    fn f_drips_1145(&self, k_7530: &R<S9>, s_7531: &R<S6>) {
        let mut i_7532: i64 = 0;
        let mut x_7533: i64 = 0;
        let mut y_7534: i64 = 0;
        let mut h_7535: f64 = f64::NAN;
        let mut a_7536: f64 = f64::NAN;
        let mut y0_7537: i64 = 0;
        let mut y_2_10302: f64 = f64::NAN;
        let mut y_3_10303: f64 = f64::NAN;
        a_7536 = self.g_P_7150.d[23].get();
        if (a_7536 < 0.1) {
            return;
        }
        i_7532 = 0;;
        'l1: while (i_7532 < 11) {
            x_7533 = (if (i_7532 < 6) { ((19 + (i_7532 * 5)) + (i32i(i_7532) & i32i(1))) } else { (101 + ((i_7532 - 6) * 5)) });;
            y0_7537 = (if (i_7532 < 6) { 31 } else { 25 });;
            h_7535 = ((2.0 + (3.4 * self.f_hsh_615_0(((i_7532 as f64) * 3.7)))) * self.f_smooth01_150_3(a_7536, (0.1 + (0.4 * self.f_hsh_615_1(i_7532))), 1));;
            'l2: while ((y0_7537 < 40) && (self.g_G_7138.r().wl_.r().geti(((y0_7537 * 128) + x_7533)) == 8)) {
                y0_7537 = y0_7537 + 1;
            }
            y_7534 = 0;;
            'l3: while ((y_7534 as f64) < h_7535) {
                self.f_px_20_0(x_7533, (y0_7537 + y_7534), &(if ((y_7534 as f64) > (h_7535 - 2.0)) { self.g_PAL_7158.wh_.get() } else { self.g_PAL_7158.snM_.get() }), 0.95);
                if ((y_7534 as f64) < (h_7535 - 2.0)) {
                    self.f_px_20_0((x_7533 + 1), (y0_7537 + y_7534), &self.g_PAL_7158.snS_.get(), 0.9);
                }
                y_7534 = y_7534 + 1;
            }
            y_2_10302 = self.f_m1_619_1(((k_7530.t_.get() * 0.5) + self.f_hsh_615_1((i_7532 * 9))), 1);;
            if (y_2_10302 > 0.5) {
                y_3_10303 = (((y0_7537 as f64) + h_7535) + ((((y_2_10302 - 0.5) * (y_2_10302 - 0.5)) * 4.0) * 20.0));;
                if (y_3_10303 < 50.0) {
                    self.f_px_20_6(x_7533, y_3_10303, &self.g_PAL_7158.w3_.get(), 0.9);
                }
            }
            i_7532 = i_7532 + 1;
        }
    }

    fn f_sheets_1153(&self, k_7603: &R<S9>, s_7604: &R<S6>) {
        let mut a_7605: f64 = f64::NAN;
        let mut x_7606: i64 = 0;
        let mut y_7607: i64 = 0;
        let mut g_7608: f64 = f64::NAN;
        let mut v_7609: f64 = f64::NAN;
        let mut c_7610: Arr<f64> = <Arr<f64>>::u();
        let mut N_7611: Ta<f32> = <Ta<f32>>::u();
        let mut i_7612: i64 = 0;
        let mut q_7613: f64 = f64::NAN;
        let mut y_2_10353: f64 = f64::NAN;
        let mut q_3_10355: i64 = 0;
        let mut x_3_10357: f64 = f64::NAN;
        let mut i_3_10359: i64 = 0;
        let mut g_2_10360: f64 = f64::NAN;
        let mut v_3_10363: f64 = f64::NAN;
        a_7605 = (self.g_P_7150.d[3].get() * (1.0 - self.g_P_7150.d[15].get()));
        c_7610 = self.g_PAL_7158.wh_.get();
        N_7611 = self.g_G_7138.r().S_.get();
        if (a_7605 < 0.04) {
            return;
        }
        y_7607 = 40;;
        'l1: while (y_7607 < 64) {
            q_7613 = (((y_7607 - 34) as f64) / 26.0);;
            x_7606 = 0;;
            'l2: while (x_7606 < 128) {
                'c2: {
                    i_7612 = ((y_7607 * 128) + x_7606);;
                    if (self.g_G_7138.r().m_.r().geti(i_7612) != 2) {
                        break 'c2;
                    }
                    g_7608 = self.f_m1_619_1((((s_7604.gt_.get() * 1.1) - ((x_7606 as f64) / 190.0)) + ((y_7607 as f64) * 0.004)), 1);;
                    g_2_10360 = (self.f_smooth01_150_2(g_7608, 0, 0.2) * (1.0 - self.f_smooth01_150_4(g_7608, 0.4, 0.8)));;
                    if (g_2_10360 < 0.08) {
                        break 'c2;
                    }
                    v_7609 = N_7611.get(((i32i(i64f(m::floor(((((x_7606 as f64) * 0.42) / q_7613) - (s_7604.fo_.get() * 26.0))))) & i32i(255)) + i32i(i32i((i32i(y_7607) & i32i(63))) << (8 & 31))));;
                    if (v_7609 > (0.58 - (0.1 * g_2_10360))) {
                        self.f_bl3_618((i_7612 * 3), &c_7610, ((a_7605 * g_2_10360) * (if (v_7609 > 0.64) { 0.8 } else { 0.5 })));
                    }
                }
                x_7606 = x_7606 + 1;
            }
            y_7607 = y_7607 + 1;
        }
        i_3_10359 = 0;;
        'l3: while (i_3_10359 < 26) {
            v_3_10363 = self.f_m1_619_1(((s_7604.fo_.get() * (0.7 + (0.4 * self.f_hsh_615_1(i_3_10359)))) + self.f_hsh_615_1((i_3_10359 * 3))), 1);;
            q_3_10355 = (i_3_10359 % 3);;
            x_3_10357 = (vg(&([46.0, 60.0, 88.0]), q_3_10355) + (v_3_10363 * 24.0));;
            y_2_10353 = (((vg(&([26.0, 23.0, 20.0]), q_3_10355) - (3.0 * m::sin((v_3_10363 * 3.0)))) - (2.0 * self.f_hsh_615_1((i_3_10359 * 5)))) + ((v_3_10363 * v_3_10363) * 5.0));;
            self.f_px_20_4(x_3_10357, y_2_10353, &c_7610, ((a_7605 * (1.0 - v_3_10363)) * 0.8));
            self.f_px_20_4((x_3_10357 - 1.0), y_2_10353, &c_7610, ((a_7605 * (1.0 - v_3_10363)) * 0.5));
            i_3_10359 = i_3_10359 + 1;
        }
    }

    fn f_haze_1154(&self, k_7614: &R<S9>, s_7615: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7616: i64 = 0;
        let mut j_7617: i64 = 0;
        let mut x_7618: i64 = 0;
        let mut y_7619: i64 = 0;
        let mut a_7620: f64 = f64::NAN;
        let mut f_7621: f64 = f64::NAN;
        let mut h_7622: f64 = f64::NAN;
        let mut z_7623: Ta<f32> = <Ta<f32>>::u();
        let mut N_7624: Ta<f32> = <Ta<f32>>::u();
        let mut c_7625: Arr<f64> = <Arr<f64>>::u();
        let mut g_7626: Arr<f64> = <Arr<f64>>::u();
        let mut d_7627: f64 = f64::NAN;
        let mut n_7628: f64 = f64::NAN;
        let mut r_7629: f64 = f64::NAN;
        let mut t_7630: f64 = f64::NAN;
        let mut q_7631: f64 = f64::NAN;
        let mut u_7632: f64 = f64::NAN;
        let mut r_2_10364: f64 = f64::NAN;
        let mut a_2_10369: f64 = f64::NAN;
        i_7616 = 0;
        j_7617 = 0;
        f_7621 = self.g_P_7150.d[9].get();
        h_7622 = self.g_P_7150.d[10].get();
        z_7623 = self.g_G_7138.r().z_.get();
        N_7624 = self.g_G_7138.r().N_.get();
        c_7625 = self.g_CUR_7151.r().get(11);
        g_7626 = self.g_CUR_7151.r().get(2);
        n_7628 = 1e-9;
        r_7629 = 1e-9;
        t_7630 = s_7615.fo_.get();
        if ((f_7621 < 0.02) && (h_7622 < 0.02)) {
            return;
        }
        y_7619 = 0;;
        'l1: while (y_7619 < 64) {
            u_7632 = (f_7621 * (0.86 - (0.7 * self.f_smooth01_150_1(y_7619, 8, 50))));;
            q_7631 = (((y_7619 as f64) * 0.8) - (t_7630 * 1.7));;
            x_7618 = 0;;
            'l2: while (x_7618 < 128) {
                if !((i32i(x_7618) & i32i(1)) != 0) {
                    n_7628 = ((f_7621 * (self.f_sm__1120(&N_7624, (((x_7618 as f64) * 0.8) + (t_7630 * 1.4)), q_7631) - 0.5)) * 1.25);;
                }
                d_7627 = z_7623.get(i_7616);;
                a_7620 = (((u_7632 * (0.5 + (0.7 * d_7627))) + (n_7628 * (0.75 - (0.25 * d_7627)))) + (((f_7621 * 0.36) + (h_7622 * 0.8)) * d_7627));;
                if (a_7620 > 0.05) {
                    if (a_7620 > 0.9) {
                        a_7620 = 0.9;;
                    }
                    a_2_10369 = (((i32f((a_7620 * 14.0)) | i32i(0)) as f64) / 14.0);;
                    r_2_10364 = ((d_7627 * f_7621) * 0.6);;
                    { let t0 = j_7617; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c_7625.get(0) + ((g_7626.get(0) - c_7625.get(0)) * r_2_10364)) - (l_g_fb_5.geti(j_7617) as f64)) * a_2_10369)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7617 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c_7625.get(1) + ((g_7626.get(1) - c_7625.get(1)) * r_2_10364)) - (l_g_fb_5.geti((j_7617 + 1)) as f64)) * a_2_10369)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7617 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c_7625.get(2) + ((g_7626.get(2) - c_7625.get(2)) * r_2_10364)) - (l_g_fb_5.geti((j_7617 + 2)) as f64)) * a_2_10369)); l_g_fb_5.set(t6, t8);  };
                }
                x_7618 = x_7618 + 1; i_7616 = i_7616 + 1; j_7617 = (j_7617 + 3);;
            }
            y_7619 = y_7619 + 1;
        }
    }

    fn f_drop0_1148(&self, q_7559: &R<S15>, first_7560: bool) {
        let mut u_7561: f64 = f64::NAN;
        u_7561 = self.rng.next();
        q_7559.g_.set((if (u_7561 < 0.6) { (44.0 + (self.rng.next() * 19.0)) } else { (38.0 + (self.rng.next() * 8.0)) }));;
        q_7559.x_.set((if (q_7559.g_.get() > 46.0) { (30.0 + (self.rng.next() * 78.0)) } else { (58.0 + (self.rng.next() * 40.0)) }));;
        q_7559.y_.set((if first_7560 { (self.rng.next() * q_7559.g_.get()) } else { (-2.0 - (self.rng.next() * 12.0)) }));;
        q_7559.on_.set(false);;
        q_7559.b_.set(0.0);;
        q_7559.v_.set(0.001);;
        q_7559.k_.set(1e-9);;
    }

    fn f_rain__1149(&self, k_7562: &R<S9>, s_7563: &R<S6>) {
        let mut i_7564: i64 = 0;
        let mut q_7565: R<S15> = <R<S15>>::u();
        let mut n_7566: i64 = 0;
        let mut a_7567: f64 = f64::NAN;
        let mut R_7568: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut c_7569: Arr<f64> = <Arr<f64>>::u();
        let mut dt_7570: f64 = f64::NAN;
        let mut L_7571: f64 = f64::NAN;
        let mut sl_7572: f64 = f64::NAN;
        let mut g_7573: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_3_10331: i64 = 0;
        let mut q_3_10333: R<S15> = <R<S15>>::u();
        let mut n_3_10335: i64 = 0;
        a_7567 = self.f_clamp_2_0(((self.g_P_7150.d[11].get() - 0.08) * 1.1), 0, 1);
        R_7568 = { let t0 = s_7563.rn_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S15>>::of(vec![]); s_7563.rn_.set(t1.clone()); t1 } } };
        c_7569 = self.g_PAL_7158.w3_.get();
        dt_7570 = k_7562.dt_.get();
        L_7571 = ((4.0 + (4.0 * self.g_P_7150.d[5].get())) + (1.5 * self.g_P_7150.d[6].get()));
        sl_7572 = (0.75 * self.g_P_7150.d[3].get());
        g_7573 = s_7563.rg_.get();
        if ((a_7567 <= 0.01) && !tr(s_7563.rnl_.get())) {
            return;
        }
        if !(R_7568.len() != 0) {
            i_7564 = 0;;
            'l1: while (i_7564 < 80) {
                q_7565 = R::new(S15 { x_: Cell::new(0.1), y_: Cell::new(0.1), g_: Cell::new(0.1), v_: Cell::new(0.1), k_: Cell::new(0.1), b_: Cell::new(0.0), on_: Cell::new(false) });;
                self.f_drop0_1148(&q_7565, true);
                {  let t2 = (s_7563.first_.get() && (self.f_hsh_615_0(((i_7564 as f64) * 2.7)) < a_7567)); q_7565.on_.set(t2); };
                let _ = R_7568.push(q_7565.clone());
                i_7564 = i_7564 + 1;
            }
        }
        s_7563.rnl_.set(0.0);;
        i_3_10331 = 0;;
        'l2: while (i_3_10331 < 80) {
            'c2: {
                q_3_10333 = R_7568.get(i_3_10331);;
                {  let t3 = q_3_10333.y_.get(); let t4 = (t3 + (dt_7570 * (((62 + ((i_3_10331 % 5) * 5)) as f64) + (26.0 * self.g_P_7150.d[5].get())))); q_3_10333.y_.set(t4);  };
                {  let t5 = q_3_10333.x_.get(); let t6 = (t5 + ((dt_7570 * 62.0) * sl_7572)); q_3_10333.x_.set(t6);  };
                if (q_3_10333.y_.get() > q_3_10333.g_.get()) {
                    if ((q_3_10333.on_.get() && (q_3_10333.x_.get() > 0.0)) && (q_3_10333.x_.get() < 128.0)) {
                        n_7566 = ((i64f(m::floor(q_3_10333.g_.get())) * 128) + i64f(m::floor(q_3_10333.x_.get())));;
                        if ((self.g_G_7138.r().pd_.r().get(n_7566) < self.g_P_7150.d[19].get()) || (self.g_G_7138.r().fl_.r().get(n_7566) < self.g_P_7150.d[17].get())) {
                            let _ = g_7573.push(Arr::<f64>::of(vec![(i64f(m::floor(q_3_10333.x_.get())) as f64), (i64f(m::floor(q_3_10333.g_.get())) as f64), 0.001]));
                        } else {
                            self.f_px_20_4((q_3_10333.x_.get() - 1.0), (q_3_10333.g_.get() - 1.0), &c_7569, 0.7);
                            self.f_px_20_4((q_3_10333.x_.get() + 1.0), (q_3_10333.g_.get() - 1.0), &c_7569, 0.7);
                        }
                    }
                    self.f_drop0_1148(&q_3_10333, false);
                    q_3_10333.on_.set((self.rng.next() < a_7567));;
                }
                if !q_3_10333.on_.get() {
                    break 'c2;
                }
                {  let t7 = s_7563.rnl_.get(); let n_ = t7 + 1.0; s_7563.rnl_.set(n_);  };
                n_3_10335 = 0;;
                'l3: while ((n_3_10335 as f64) < L_7571) {
                    self.f_px_20_4((q_3_10333.x_.get() - ((n_3_10335 as f64) * sl_7572)), (q_3_10333.y_.get() - (n_3_10335 as f64)), &c_7569, (if (n_3_10335 < 2) { 0.8 } else { 0.5 }));
                    n_3_10335 = n_3_10335 + 1;
                }
            }
            i_3_10331 = i_3_10331 + 1;
        }
    }

    fn f_flakes_1150(&self, k_7574: &R<S9>, s_7575: &R<S6>) {
        let mut i_7576: i64 = 0;
        let mut q_7577: R<S15> = <R<S15>>::u();
        let mut fk_7578: f64 = f64::NAN;
        let mut st_7579: f64 = f64::NAN;
        let mut F_7580: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut dt_7581: f64 = f64::NAN;
        let mut c_7582: Arr<f64> = <Arr<f64>>::u();
        let mut n_7583: f64 = f64::NAN;
        let mut x_7584: i64 = 0;
        let mut i_3_10337: i64 = 0;
        let mut q_3_10339: R<S15> = <R<S15>>::u();
        let mut n_3_10341: i64 = 0;
        let mut n_4_10342: f64 = f64::NAN;
        fk_7578 = self.f_clamp_2_0(((self.g_P_7150.d[14].get() - 0.08) * 1.1), 0, 1);
        st_7579 = self.f_clamp_2_0(((self.g_P_7150.d[13].get() - 0.08) * 1.1), 0, 1);
        F_7580 = s_7575.fk_.get();
        dt_7581 = k_7574.dt_.get();
        c_7582 = self.g_PAL_7158.wh_.get();
        if (((fk_7578 <= 0.01) && (st_7579 <= 0.01)) && !tr(s_7575.fl_.get())) {
            return;
        }
        if !F_7580.clone().some() {
            F_7580 = {  let t0 = Arr::<R<S15>>::of(vec![]); s_7575.fk_.set(t0.clone()); t0 };;
            i_7576 = 0;;
            'l1: while (i_7576 < 90) {
                q_7577 = R::new(S15 { x_: Cell::new(0.1), y_: Cell::new(0.1), g_: Cell::new(0.1), v_: Cell::new(0.1), k_: Cell::new(0.1), b_: Cell::new(0.0), on_: Cell::new(false) });;
                self.f_drop0_1148(&q_7577, true);
                n_7583 = self.f_hsh_615_0(((i_7576 as f64) * 2.3));;
                q_7577.on_.set((s_7575.first_.get() && (n_7583 < m::max(fk_7578, st_7579))));;
                q_7577.b_.set(((if (st_7579 > fk_7578) { 1 } else { 0 }) as f64));;
                let _ = F_7580.push(q_7577.clone());
                i_7576 = i_7576 + 1;
            }
        }
        s_7575.fl_.set(0.0);;
        i_3_10337 = 0;;
        'l2: while (i_3_10337 < 90) {
            'c2: {
                q_3_10339 = F_7580.get(i_3_10337);;
                {  let t1 = q_3_10339.y_.get(); let t2 = (t1 + (dt_7581 * (if tr(q_3_10339.b_.get()) { ((36 + ((i_3_10337 % 4) * 3)) as f64) } else { (6.5 + ((i_3_10337 % 5) as f64)) }))); q_3_10339.y_.set(t2);  };
                {  let t3 = q_3_10339.x_.get(); let t4 = (t3 + (dt_7581 * (if tr(q_3_10339.b_.get()) { 9.0 } else { ((1.5 * m::sin(((k_7574.t_.get() * 0.7) + (i_3_10337 as f64)))) + 1.0) }))); q_3_10339.x_.set(t4);  };
                if (q_3_10339.y_.get() > q_3_10339.g_.get()) {
                    if (q_3_10339.on_.get() && tr(q_3_10339.b_.get())) {
                        n_3_10341 = ((i64f(m::floor(q_3_10339.g_.get())) * 128) + self.f_clamp_2_1(i64f(m::floor(q_3_10339.x_.get())), 0, 127));;
                        if (self.g_G_7138.r().pd_.r().get(n_3_10341) < self.g_P_7150.d[19].get()) {
                            let _ = s_7575.rg_.r().push(Arr::<f64>::of(vec![(i64f(m::floor(q_3_10339.x_.get())) as f64), (i64f(m::floor(q_3_10339.g_.get())) as f64), 0.3]));
                        }
                    }
                    self.f_drop0_1148(&q_3_10339, false);
                    n_4_10342 = self.rng.next();;
                    q_3_10339.b_.set(((if (n_4_10342 < fk_7578) { 0 } else { 1 }) as f64));;
                    q_3_10339.on_.set(((n_4_10342 < fk_7578) || (self.rng.next() < st_7579)));;
                }
                if !q_3_10339.on_.get() {
                    break 'c2;
                }
                {  let t5 = s_7575.fl_.get(); let n_ = t5 + 1.0; s_7575.fl_.set(n_);  };
                x_7584 = i64f(m::floor(q_3_10339.x_.get()));;
                if tr(q_3_10339.b_.get()) {
                    self.f_px_20_6(x_7584, q_3_10339.y_.get(), &c_7582, 0.9);
                    self.f_px_20_6(x_7584, (q_3_10339.y_.get() - 1.0), &c_7582, 0.7);
                    if ((i32i(i_3_10337) & i32i(1)) != 0) {
                        self.f_px_20_6((x_7584 - 1), (q_3_10339.y_.get() - 2.0), &c_7582, 0.4);
                    }
                } else {
                    self.f_px_20_3(x_7584, q_3_10339.y_.get(), &c_7582, 1);
                    if ((i_3_10337 % 3) == 0) {
                        self.f_px_20_3((x_7584 + 1), q_3_10339.y_.get(), &c_7582, 1);
                        self.f_px_20_6(x_7584, (q_3_10339.y_.get() + 1.0), &c_7582, 0.8);
                        self.f_px_20_6((x_7584 + 1), (q_3_10339.y_.get() + 1.0), &c_7582, 0.8);
                    }
                }
            }
            i_3_10337 = i_3_10337 + 1;
        }
    }

    fn f_hail__1151(&self, k_7585: &R<S9>, s_7586: &R<S6>) {
        let mut i_7587: i64 = 0;
        let mut q_7588: R<S15> = <R<S15>>::u();
        let mut a_7589: f64 = f64::NAN;
        let mut Q_7590: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut dt_7591: f64 = f64::NAN;
        let mut w_7592: Arr<f64> = <Arr<f64>>::u();
        let mut d_7593: Arr<f64> = <Arr<f64>>::u();
        let mut n_7594: i64 = 0;
        let mut i_3_10345: i64 = 0;
        let mut q_3_10347: R<S15> = <R<S15>>::u();
        a_7589 = self.f_clamp_2_0(((self.g_P_7150.d[12].get() - 0.08) * 1.1), 0, 1);
        Q_7590 = s_7586.hb_.get();
        dt_7591 = k_7585.dt_.get();
        w_7592 = self.g_PAL_7158.wh_.get();
        d_7593 = self.f_mix_4(&w_7592, &self.g_CUR_7151.r().get(1), 0.4);
        if ((a_7589 <= 0.01) && !tr(s_7586.hbl_.get())) {
            return;
        }
        if !Q_7590.clone().some() {
            Q_7590 = {  let t0 = Arr::<R<S15>>::of(vec![]); s_7586.hb_.set(t0.clone()); t0 };;
            i_7587 = 0;;
            'l1: while (i_7587 < 46) {
                q_7588 = R::new(S15 { x_: Cell::new(0.1), y_: Cell::new(0.1), g_: Cell::new(0.1), v_: Cell::new(0.1), k_: Cell::new(0.1), b_: Cell::new(0.0), on_: Cell::new(false) });;
                self.f_drop0_1148(&q_7588, true);
                q_7588.v_.set(60.001);;
                {  let t1 = (s_7586.first_.get() && (self.f_hsh_615_0(((i_7587 as f64) * 3.1)) < a_7589)); q_7588.on_.set(t1); };
                let _ = Q_7590.push(q_7588.clone());
                i_7587 = i_7587 + 1;
            }
        }
        s_7586.hbl_.set(0.0);;
        i_3_10345 = 0;;
        'l2: while (i_3_10345 < 46) {
            'c2: {
                q_3_10347 = Q_7590.get(i_3_10345);;
                if tr(q_3_10347.b_.get()) {
                    {  let t2 = q_3_10347.v_.get(); let t3 = (t2 + (130.0 * dt_7591)); q_3_10347.v_.set(t3);  };
                } else {
                    q_3_10347.v_.set(((60 + (i_3_10345 % 7)) as f64));;
                }
                {  let t4 = q_3_10347.y_.get(); let t5 = (t4 + (q_3_10347.v_.get() * dt_7591)); q_3_10347.y_.set(t5);  };
                {  let t6 = q_3_10347.x_.get(); let t7 = (t6 + (q_3_10347.k_.get() * dt_7591)); q_3_10347.x_.set(t7);  };
                if ((q_3_10347.y_.get() > q_3_10347.g_.get()) && (q_3_10347.v_.get() > 0.0)) {
                    n_7594 = ((i64f(m::floor(self.f_clamp_2_0(q_3_10347.g_.get(), 0, 63))) * 128) + self.f_clamp_2_1(i64f(m::floor(q_3_10347.x_.get())), 0, 127));;
                    if ((q_3_10347.on_.get() && (q_3_10347.b_.get() < 3.0)) && (self.g_G_7138.r().pd_.r().get(n_7594) >= self.g_P_7150.d[19].get())) {
                        q_3_10347.y_.set(q_3_10347.g_.get());;
                        q_3_10347.v_.set(vgf(&([-46.0, -28.0, -15.0]), q_3_10347.b_.get()));;
                        {  let t8 = q_3_10347.b_.get(); let n_ = t8 + 1.0; q_3_10347.b_.set(n_);  };
                        q_3_10347.k_.set(((self.rng.next() - 0.5) * 24.0));;
                    } else {
                        if (q_3_10347.on_.get() && (q_3_10347.b_.get() < 3.0)) {
                            let _ = s_7586.rg_.r().push(Arr::<f64>::of(vec![(i64f(m::floor(q_3_10347.x_.get())) as f64), (i64f(m::floor(q_3_10347.g_.get())) as f64), 0.001]));
                        }
                        self.f_drop0_1148(&q_3_10347, false);
                        q_3_10347.on_.set((self.rng.next() < a_7589));;
                    }
                }
                if !q_3_10347.on_.get() {
                    break 'c2;
                }
                {  let t9 = s_7586.hbl_.get(); let n_ = t9 + 1.0; s_7586.hbl_.set(n_);  };
                self.f_px_20_2(q_3_10347.x_.get(), q_3_10347.y_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 1);
                self.f_px_20_2((q_3_10347.x_.get() + 1.0), q_3_10347.y_.get(), &w_7592, 1);
                self.f_px_20_2(q_3_10347.x_.get(), (q_3_10347.y_.get() + 1.0), &w_7592, 1);
                self.f_px_20_2((q_3_10347.x_.get() + 1.0), (q_3_10347.y_.get() + 1.0), &d_7593, 1);
            }
            i_3_10345 = i_3_10345 + 1;
        }
    }

    fn f_rings_1152(&self, k_7595: &R<S9>, g_7596: &Arr<Arr<f64>>) {
        let mut i_7597: i64 = 0;
        let mut q_7598: Arr<f64> = <Arr<f64>>::u();
        let mut a_7599: i64 = 0;
        let mut X_7600: f64 = f64::NAN;
        let mut j_7601: i64 = 0;
        let mut c_7602: Arr<f64> = <Arr<f64>>::u();
        c_7602 = self.g_PAL_7158.w3_.get();
        if (g_7596.len() > 40) {
            let _ = g_7596.splice(0.0, ((g_7596.len() - 40) as f64), vec![]);
        }
        i_7597 = (g_7596.len() - 1);;
        'l1: while (i_7597 >= 0) {
            'c1: {
                q_7598 = g_7596.get(i_7597);;
                {  let t0 = q_7598.get(2); let t1 = (t0 + (k_7595.dt_.get() * 1.7)); q_7598.set(2, t1);  };
                if (q_7598.get(2) >= 1.0) {
                    let _ = g_7596.splice((i_7597 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_7599 = (1 + i64f(m::floor((q_7598.get(2) * 3.0))));;
                j_7601 = (-1);;
                'l2: while (j_7601 < 2) {
                    X_7600 = (q_7598.get(0) + ((j_7601 * a_7599) as f64));;
                    self.f_px_20_4(X_7600, q_7598.get(1), &c_7602, (0.8 * (1.0 - q_7598.get(2))));
                    if (a_7599 > 1) {
                        self.f_px_20_4((X_7600 - (j_7601 as f64)), (q_7598.get(1) + (j_7601 as f64)), &c_7602, (0.5 * (1.0 - q_7598.get(2))));
                    }
                    j_7601 = (j_7601 + 2);;
                }
            }
            i_7597 = i_7597 - 1;
        }
    }

    fn f_anon_1165(&self, c_7742: &R<S7>, o_7743: &R<S0>) {
        let mut k_7744: R<S9> = <R<S9>>::u();
        let mut s_7745: R<S6> = <R<S6>>::u();
        let mut sc_7746: Sym = Sym(0);
        k_7744 = self.f_wk_88(&c_7742, &o_7743);
        s_7745 = { let t0 = c_7742.st_.r().slt_.get(); if t0.some() { t0 } else { { let t1 = c_7742.st_.get(); let t2 = R::new(S6 { wt_: JC::new(<Ta<f64>>::u()), first_: Cell::new(false), hw_: JC::new(<Ta<f64>>::u()), g_: JC::new(<NMap<f64>>::u()), sc_: Cell::new(Sym(0)), hr_: Cell::new(f64::NAN), ka_: Cell::new(f64::NAN), cv_: Cell::new(f64::NAN), ft_: Cell::new(f64::NAN), cy_: Cell::new(f64::NAN), bp_: Cell::new(f64::NAN), dd_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), et_: Cell::new(f64::NAN), ev_: JC::new(<R<S13>>::u()), gt_: Cell::new(f64::NAN), hp_: Cell::new(f64::NAN), fo_: Cell::new(f64::NAN), rg_: JC::new(<Arr<Arr<f64>>>::u()), ne_: Cell::new(f64::NAN), bx_: Cell::new(f64::NAN), fx_: Cell::new(f64::NAN), fu_: Cell::new(f64::NAN), fn__: Cell::new(f64::NAN), sfr_: JC::new(<R<S14>>::u()), su_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S15>>>::u()), rnl_: Cell::new(f64::NAN), fk_: JC::new(<Arr<R<S15>>>::u()), fl_: Cell::new(f64::NAN), hb_: JC::new(<Arr<R<S15>>>::u()), hbl_: Cell::new(f64::NAN) }); t1.slt_.set(t2.clone()); t2 } } };
        if !self.g_G_7138.get().some() {
            self.f_build_1116();
        }
        sc_7746 = self.f_state_1127(&k_7744, &s_7745, &o_7743);;
        self.f_events_1156(&k_7744, &s_7745);
        self.f_waves_1134(&s_7745);
        self.f_sky_1129(&k_7744, &s_7745);
        self.f_nightSky_1133(&k_7744, &s_7745);
        self.f_bolt_1155(&s_7745);
        self.f_happen_1164(&k_7744, &s_7745, 0);
        self.f_stone_1135(&s_7745);
        self.f_polish_1136(&k_7744, &s_7745);
        self.f_cover_1138(&s_7745);
        self.f_evening_1147(&k_7744, &s_7745);
        self.f_falls_1143(&k_7744, &s_7745, true);
        self.f_juniper_1142(&k_7744, &s_7745);
        self.f_log__1141(&k_7744, &s_7745);
        self.f_beam_1146(&k_7744, &s_7745);
        self.f_pool_1139(&k_7744, &s_7745);
        self.f_water_1140(&k_7744, &s_7745);
        self.f_falls_1143(&k_7744, &s_7745, false);
        self.f_drips_1145(&k_7744, &s_7745);
        self.f_sheets_1153(&k_7744, &s_7745);
        self.f_haze_1154(&k_7744, &s_7745);
        self.f_happen_1164(&k_7744, &s_7745, 1);
        self.f_rain__1149(&k_7744, &s_7745);
        self.f_flakes_1150(&k_7744, &s_7745);
        self.f_hail__1151(&k_7744, &s_7745);
        self.f_rings_1152(&k_7744, &s_7745.rg_.get());
        s_7745.first_.set(false);;
    }

    fn f___frame_1167(&self, op_7748: f64, t_7749: f64, dt_7750: f64, tod_7751: Sym, wx_7752: Sym, wind_7753: f64, page_7754: Sym, haze_7755: f64, lights_7756: bool, k_7757: f64, tt_7758: f64, p_7759: f64) {
        let mut o_7760: R<S0> = <R<S0>>::u();
        if (op_7748 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), slt_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7760 = R::new(S0 { tod_: Cell::new(tod_7751), wx_: Cell::new(wx_7752), wind_: Cell::new(wind_7753), haze_: Cell::new(haze_7755), lights_: Cell::new(lights_7756), future_: Cell::new(wx_7752), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7754) });
        self.g___c_308.t_.set(t_7749);;
        self.g___c_308.dt_.set(dt_7750);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1165(&self.g___c_308, &o_7760);
        self.f_noClip_19();
    }

    fn f_anon_1115(&self) -> i64 {
        return (-9);
    }

    fn f_anon_1114(&self) -> i64 {
        return (-9);
    }

    fn f_anon_1113(&self) -> i64 {
        return (-9);
    }

    fn f_anon_1112(&self) -> i64 {
        return (-9);
    }

    fn f_anon_1111(&self, x_7229: f64) -> f64 {
        return (6.0 - ((68.0 - x_7229) * 0.6));
    }

    fn f_anon_1110(&self, x_7228: f64) -> f64 {
        return (5.0 - ((x_7228 - 86.0) * 0.5));
    }

    fn f_anon_1109(&self, x_7227: f64) -> f64 {
        return (((19.0 - ((if (x_7227 < 81.0) { (81.0 - x_7227) } else { 0.0 }) * 0.62)) - ((if (x_7227 > 84.0) { (x_7227 - 84.0) } else { 0.0 }) * 1.5)) + (0.7 * m::sin((x_7227 * 0.8))));
    }

    fn call0(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            1115 => (self.f_anon_1115() as f64),
            1114 => (self.f_anon_1114() as f64),
            1113 => (self.f_anon_1113() as f64),
            1112 => (self.f_anon_1112() as f64),
            1111 => self.f_anon_1111(a0_),
            1110 => self.f_anon_1110(a0_),
            1109 => self.f_anon_1109(a0_),
            _ => undef_fn(f_),
        }
    }
}
