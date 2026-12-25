// Converted from the JS world "icecave" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("icecave.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/396b9c8421.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    icv_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), icv_: Ld::ld(r) } } }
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
    T_: Cell<f64>,
    wt_: JC<R<S14>>,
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
    rp_: Cell<f64>,
    cy_: Cell<f64>,
    dd_: Cell<f64>,
    bd_: Cell<f64>,
    rg_: JC<Arr<Arr<f64>>>,
    pq_: Cell<f64>,
    gh_: Cell<f64>,
    cal_: Cell<f64>,
    roll_: Cell<f64>,
    seal_: Cell<f64>,
    ra_: Cell<f64>,
    et_: Cell<f64>,
    sfr_: JC<R<S15>>,
    tk_: Cell<f64>,
    wi_: JC<Ta<u16>>,
    rn_: JC<Arr<R<S16>>>,
    fk_: JC<Arr<R<S17>>>,
    hb_: JC<Arr<R<S18>>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { T_: Ld::ld(r), wt_: Ld::ld(r), first_: Ld::ld(r), hw_: Ld::ld(r), bow_: Ld::ld(r), bi_: Ld::ld(r), g_: Ld::ld(r), sc_: Ld::ld(r), hr_: Ld::ld(r), ka_: Ld::ld(r), kh_: Ld::ld(r), gt_: Ld::ld(r), wp_: Ld::ld(r), rp_: Ld::ld(r), cy_: Ld::ld(r), dd_: Ld::ld(r), bd_: Ld::ld(r), rg_: Ld::ld(r), pq_: Ld::ld(r), gh_: Ld::ld(r), cal_: Ld::ld(r), roll_: Ld::ld(r), seal_: Ld::ld(r), ra_: Ld::ld(r), et_: Ld::ld(r), sfr_: Ld::ld(r), tk_: Ld::ld(r), wi_: Ld::ld(r), rn_: Ld::ld(r), fk_: Ld::ld(r), hb_: Ld::ld(r) } } }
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
    icv_: JC<R<S6>>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), icv_: Ld::ld(r) } } }
pub struct S10 {
    a_: Cell<f64>,
    n_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { a_: Ld::ld(r), n_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r) } } }
pub struct S11 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S12 {
    /// day dusk night
    d: [JC<R<S11>>; 3],
    x: Extra<R<S11>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S12: [Sym; 3] = [Sym(268), Sym(137), Sym(136)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 268 => Some(0), 137 => Some(1), 136 => Some(2), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> R<S11> { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S11>) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S14 {
    /// lightning windy partly rain sleet snow downpour hail cloudy
    d: [Cell<f64>; 9],
    x: Extra<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 9] = [Sym(171), Sym(135), Sym(138), Sym(132), Sym(170), Sym(131), Sym(139), Sym(169), Sym(134)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 171 => Some(0), 135 => Some(1), 138 => Some(2), 132 => Some(3), 170 => Some(4), 131 => Some(5), 139 => Some(6), 169 => Some(7), 134 => Some(8), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> f64 { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    t_: Cell<f64>,
    on_: Cell<f64>,
    flash_: Cell<f64>,
    bolt_: Cell<f64>,
    w_: Cell<f64>,
    born_: Cell<f64>,
    storm_: Cell<f64>,
    kind_: Cell<f64>,
    id_: Cell<f64>,
    only_: Cell<Sym>,
    side_: Cell<f64>,
    clk_: Cell<f64>,
    nb_: Cell<f64>,
    tb_: Cell<f64>,
    ub_: Cell<f64>,
    bid_: Cell<f64>,
    u_: Cell<f64>,
    sx_: Cell<f64>,
    sa_: Cell<f64>,
    sy_: Cell<f64>,
    light_: Cell<f64>,
    x1_: Cell<f64>,
    x0_: Cell<f64>,
    m_: JC<R<S29>>,
    free_: Cell<[f64; 2]>,
    rest_: Cell<f64>,
    base_: Cell<f64>,
    row_: Cell<f64>,
    fresh_: Cell<f64>,
    sl_: Cell<f64>,
    from_: Cell<f64>,
    X_: Cell<f64>,
    bs_: Cell<f64>,
    last_: Cell<f64>,
    px_: Cell<f64>,
    py_: Cell<f64>,
    fx_: Cell<f64>,
    pn_: Cell<f64>,
    bx_: Cell<f64>,
    fy_: Cell<f64>,
    gain_: Cell<f64>,
    y0_: Cell<f64>,
    y1_: Cell<f64>,
    top_: Cell<f64>,
    ground_: Cell<f64>,
    levels_: Cell<f64>,
    haze_: Cell<f64>,
    tint_: Cell<f64>,
    rain_: Cell<f64>,
    by_: Cell<f64>,
    pt_: Cell<f64>,
    pp_: JC<Ta<i16>>,
    pa_: JC<Ta<f32>>,
    c_: JC<Ta<f64>>,
    q_: Cell<[f64; 3]>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { t_: Ld::ld(r), on_: Ld::ld(r), flash_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), storm_: Ld::ld(r), kind_: Ld::ld(r), id_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), nb_: Ld::ld(r), tb_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), x1_: Ld::ld(r), x0_: Ld::ld(r), m_: Ld::ld(r), free_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), row_: Ld::ld(r), fresh_: Ld::ld(r), sl_: Ld::ld(r), from_: Ld::ld(r), X_: Ld::ld(r), bs_: Ld::ld(r), last_: Ld::ld(r), px_: Ld::ld(r), py_: Ld::ld(r), fx_: Ld::ld(r), pn_: Ld::ld(r), bx_: Ld::ld(r), fy_: Ld::ld(r), gain_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), ground_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), rain_: Ld::ld(r), by_: Ld::ld(r), pt_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), c_: Ld::ld(r), q_: Ld::ld(r) } } }
pub struct S16 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    on_: Cell<bool>,
    r_: Cell<f64>,
    d_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), on_: Ld::ld(r), r_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S17 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    on_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<bool>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), on_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S18 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<f64>,
    k_: Cell<f64>,
    z_: Cell<f64>,
    on_: Cell<bool>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), k_: Ld::ld(r), z_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S19 {
    d_: Cell<f64>,
    s_: Cell<f64>,
    side_: Cell<bool>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d_: Ld::ld(r), s_: Ld::ld(r), side_: Ld::ld(r) } } }
pub struct S20 {
    m_: JC<Ta<u8>>,
    sh_: JC<Ta<u8>>,
    z_: JC<Ta<f32>>,
    sn_: JC<Ta<f32>>,
    ha_: JC<Ta<f32>>,
    sl_: JC<Ta<f32>>,
    fl_: JC<Ta<f32>>,
    L_: JC<Arr<Ta<f32>>>,
    T_: JC<Arr<Ta<f32>>>,
    ph_: JC<Ta<u8>>,
    nb_: JC<Ta<f32>>,
    st_: JC<Ta<f32>>,
    wn_: JC<Ta<f32>>,
    op_: JC<Ta<u8>>,
    tx_: JC<Ta<u8>>,
    ty_: JC<Ta<f32>>,
    w0_: JC<Ta<f32>>,
    rv_: JC<Arr<f64>>,
    wm_: JC<Ta<u8>>,
    wall_: JC<Arr<f64>>,
    wi_: JC<Ta<u16>>,
    kind_: JC<Ta<u8>>,
    hole_: JC<Arr<f64>>,
    str_: JC<Arr<f64>>,
    ash_: JC<Ta<u8>>,
    cap_: JC<Arr<f64>>,
    wa_: JC<Ta<u16>>,
    lip_: JC<Arr<f64>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { m_: Ld::ld(r), sh_: Ld::ld(r), z_: Ld::ld(r), sn_: Ld::ld(r), ha_: Ld::ld(r), sl_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), T_: Ld::ld(r), ph_: Ld::ld(r), nb_: Ld::ld(r), st_: Ld::ld(r), wn_: Ld::ld(r), op_: Ld::ld(r), tx_: Ld::ld(r), ty_: Ld::ld(r), w0_: Ld::ld(r), rv_: Ld::ld(r), wm_: Ld::ld(r), wall_: Ld::ld(r), wi_: Ld::ld(r), kind_: Ld::ld(r), hole_: Ld::ld(r), str_: Ld::ld(r), ash_: Ld::ld(r), cap_: Ld::ld(r), wa_: Ld::ld(r), lip_: Ld::ld(r) } } }
pub struct S21 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<Sym>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S22 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S23>>; 12],
    x: Extra<R<S23>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 12] = [Sym(133), Sym(138), Sym(135), Sym(134), Sym(145), Sym(132), Sym(139), Sym(169), Sym(170), Sym(131), Sym(171), Sym(130)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 138 => Some(1), 135 => Some(2), 134 => Some(3), 145 => Some(4), 132 => Some(5), 139 => Some(6), 169 => Some(7), 170 => Some(8), 131 => Some(9), 171 => Some(10), 130 => Some(11), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> R<S23> { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S23>) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// lv fo bl ms rn gr hz ic wt dr th su oc fk sn mo co st sl hl ha lc si fg au sh
    d: [Cell<f64>; 26],
    x: Extra<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 26] = [Sym(172), Sym(173), Sym(177), Sym(183), Sym(189), Sym(176), Sym(186), Sym(196), Sym(181), Sym(197), Sym(188), Sym(178), Sym(182), Sym(192), Sym(193), Sym(179), Sym(175), Sym(191), Sym(195), Sym(190), Sym(194), Sym(184), Sym(174), Sym(185), Sym(180), Sym(187)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 172 => Some(0), 173 => Some(1), 177 => Some(2), 183 => Some(3), 189 => Some(4), 176 => Some(5), 186 => Some(6), 196 => Some(7), 181 => Some(8), 197 => Some(9), 188 => Some(10), 178 => Some(11), 182 => Some(12), 192 => Some(13), 193 => Some(14), 179 => Some(15), 175 => Some(16), 191 => Some(17), 195 => Some(18), 190 => Some(19), 194 => Some(20), 184 => Some(21), 174 => Some(22), 185 => Some(23), 180 => Some(24), 187 => Some(25), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> f64 { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    /// lv fo si co gr bl su mo au wt oc ms lc fg hz sh th rn hl st fk sn ha sl ic dr wood ed cold dk
    d: [Cell<f64>; 30],
    x: Extra<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 30] = [Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(269), Sym(270), Sym(271), Sym(272)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 172 => Some(0), 173 => Some(1), 174 => Some(2), 175 => Some(3), 176 => Some(4), 177 => Some(5), 178 => Some(6), 179 => Some(7), 180 => Some(8), 181 => Some(9), 182 => Some(10), 183 => Some(11), 184 => Some(12), 185 => Some(13), 186 => Some(14), 187 => Some(15), 188 => Some(16), 189 => Some(17), 190 => Some(18), 191 => Some(19), 192 => Some(20), 193 => Some(21), 194 => Some(22), 195 => Some(23), 196 => Some(24), 197 => Some(25), 269 => Some(26), 270 => Some(27), 271 => Some(28), 272 => Some(29), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> f64 { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// lv si sn ha sl ic wt
    d: [Cell<f64>; 7],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 7] = [Sym(172), Sym(174), Sym(193), Sym(194), Sym(195), Sym(196), Sym(181)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 172 => Some(0), 174 => Some(1), 193 => Some(2), 194 => Some(3), 195 => Some(4), 196 => Some(5), 181 => Some(6), _ => None } }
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
static K_S26: [Sym; 12] = [Sym(133), Sym(138), Sym(135), Sym(134), Sym(145), Sym(132), Sym(139), Sym(169), Sym(170), Sym(131), Sym(171), Sym(130)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 138 => Some(1), 135 => Some(2), 134 => Some(3), 145 => Some(4), 132 => Some(5), 139 => Some(6), 169 => Some(7), 170 => Some(8), 131 => Some(9), 171 => Some(10), 130 => Some(11), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> Arr<Arr<[f64; 3]>> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<[f64; 3]>>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
    /// clear partly cloudy rain snow sleet lightning hail
    d: [Cell<f64>; 8],
    x: Extra<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 8] = [Sym(133), Sym(138), Sym(134), Sym(132), Sym(131), Sym(170), Sym(171), Sym(169)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 138 => Some(1), 134 => Some(2), 132 => Some(3), 131 => Some(4), 170 => Some(5), 171 => Some(6), 169 => Some(7), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> f64 { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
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
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S29 {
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
    en_: JC<Arr<R<S30>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S30 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S31 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<i8>>,
    e_: JC<Ta<f32>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r), e_: Ld::ld(r) } } }
pub struct S32 {
    d_: JC<Arr<[f64; 3]>>,
    l_: JC<Arr<[f64; 3]>>,
    m_: JC<Arr<[f64; 3]>>,
    c_: JC<Arr<[f64; 3]>>,
    g_: JC<Arr<[f64; 3]>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d_: Ld::ld(r), l_: Ld::ld(r), m_: Ld::ld(r), c_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S33 {
    b_: Cell<Sym>,
    x_: Cell<f64>,
    a_: Cell<f64>,
    p_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    z_: Cell<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { b_: Ld::ld(r), x_: Ld::ld(r), a_: Ld::ld(r), p_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), z_: Ld::ld(r) } } }
pub struct S34 {
    /// slab arch far chip pan tall
    d: [JC<R<S35>>; 6],
    x: Extra<R<S35>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 6] = [Sym(256), Sym(255), Sym(254), Sym(257), Sym(273), Sym(274)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 256 => Some(0), 255 => Some(1), 254 => Some(2), 257 => Some(3), 273 => Some(4), 274 => Some(5), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> R<S35> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S35>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    r_: JC<Arr<Sym>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { w_: Ld::ld(r), h_: Ld::ld(r), r_: Ld::ld(r) } } }
pub struct S36 {
    /// b B e n m
    d: [JC<Arr<f64>>; 5],
    x: Extra<Arr<f64>>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S36: [Sym; 5] = [Sym(100), Sym(68), Sym(103), Sym(112), Sym(111)];
#[inline] fn K_S36_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 68 => Some(1), 103 => Some(2), 112 => Some(3), 111 => Some(4), _ => None } }
impl S36 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S36_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S36_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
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
    g_BAY_44: Arr<f64>,
    g_TOD_84: R<S12>,
    g_SKY_KEYS_85: Arr<R<S13>>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S7>,
    g_DATA_3697: Arr<R<S2>>,
    g_MAPS_3702: Arr<R<S1>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_WX_7127: Arr<Sym>,
    g_MT_7128: Arr<R<S32>>,
    g_NUM_7131: R<S22>,
    g_KEYS_7132: Arr<Sym>,
    g_LT_7133: R<S26>,
    g_IC_7134: R<S26>,
    g_G_7135: JC<R<S20>>,
    g_MO_7150: Arr<[f64; 2]>,
    g_SHORE_7151: Arr<[f64; 2]>,
    g_FOOT_7152: Arr<[f64; 2]>,
    g_PK_7155: Arr<[f64; 4]>,
    g_CH_7156: Arr<R<S21>>,
    g_P_7160: R<S24>,
    g_SK_7161: JC<Arr<Arr<Arr<f64>>>>,
    g_CUR_7162: JC<Arr<Arr<f64>>>,
    g_HWT_7163: JC<Ta<f64>>,
    g_UP_7164: R<S25>,
    g_HRS_7165: [f64; 3],
    g_UPS_7166: Arr<Sym>,
    g_NV_7167: Arr<Ta<f64>>,
    g_AUR_7184: Ta<f32>,
    g_AUC_7185: Arr<[f64; 3]>,
    g_CU1_7188: R<S31>,
    g_CU2_7189: R<S31>,
    g_WPAL_7199: Ta<f32>,
    g_PA_7203: Arr<Ta<f32>>,
    g_PB_7204: Arr<Ta<f32>>,
    g_NN_7205: Ta<u8>,
    g_RB_7208: Ta<f32>,
    g_CSH_7213: Ta<f32>,
    g_SW_7219: Arr<[f64; 4]>,
    g_BG_7226: R<S34>,
    g_DR_7227: Arr<R<S33>>,
    g_BO_7232: Arr<[f64; 2]>,
    g_e__7235: Cell<i64>,
    g_SEAL_7242: Arr<Arr<Sym>>,
    g_ICI_7252: Arr<[f64; 2]>,
    g_BIG_7253: Arr<[f64; 3]>,
    g_DRP_7254: Arr<[f64; 5]>,
    g_THR_7257: [f64; 8],
    g_CALM_7265: R<S27>,
}
impl Core for W {
    const ID: &'static str = "icecave";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_BAY_44: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_WX_7127: Ld::ld(r), g_MT_7128: Ld::ld(r), g_NUM_7131: Ld::ld(r), g_KEYS_7132: Ld::ld(r), g_LT_7133: Ld::ld(r), g_IC_7134: Ld::ld(r), g_G_7135: Ld::ld(r), g_MO_7150: Ld::ld(r), g_SHORE_7151: Ld::ld(r), g_FOOT_7152: Ld::ld(r), g_PK_7155: Ld::ld(r), g_CH_7156: Ld::ld(r), g_P_7160: Ld::ld(r), g_SK_7161: Ld::ld(r), g_CUR_7162: Ld::ld(r), g_HWT_7163: Ld::ld(r), g_UP_7164: Ld::ld(r), g_HRS_7165: Ld::ld(r), g_UPS_7166: Ld::ld(r), g_NV_7167: Ld::ld(r), g_AUR_7184: Ld::ld(r), g_AUC_7185: Ld::ld(r), g_CU1_7188: Ld::ld(r), g_CU2_7189: Ld::ld(r), g_WPAL_7199: Ld::ld(r), g_PA_7203: Ld::ld(r), g_PB_7204: Ld::ld(r), g_NN_7205: Ld::ld(r), g_RB_7208: Ld::ld(r), g_CSH_7213: Ld::ld(r), g_SW_7219: Ld::ld(r), g_BG_7226: Ld::ld(r), g_DR_7227: Ld::ld(r), g_BO_7232: Ld::ld(r), g_e__7235: Ld::ld(r), g_SEAL_7242: Ld::ld(r), g_ICI_7252: Ld::ld(r), g_BIG_7253: Ld::ld(r), g_DRP_7254: Ld::ld(r), g_THR_7257: Ld::ld(r), g_CALM_7265: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1223(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_9365: i64 = 0;
        let mut k_3_9366: i64 = 0;
        let mut k_4_9367: i64 = 0;
        let mut i_2_9368: i64 = 0;
        let mut i_3_9369: i64 = 0;
        let mut i_4_9370: i64 = 0;
        let mut p_2_9375: i64 = 0;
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
        i_2_9368 = 0;;
        'l2: while (i_2_9368 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_9368 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_9368 = i_2_9368 + 1;
        }
        i_3_9369 = 0;;
        'l3: while (i_3_9369 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_9369 = i_3_9369 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_9370 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_9370 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_9370 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_9370; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_9370, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_9370, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_9365 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_9370; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_9365) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_9366 = (H_3761.geti(i_4_9370) - p_3765);;
                    k_4_9367 = (if (k_3_9366 < (-1)) { 0 } else { (if (k_3_9366 < 0) { 1 } else { (if (k_3_9366 == 0) { 2 } else { (if (k_3_9366 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_9375 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_9370; let t6 = self.f_sym_594((4096 + (((p_2_9375 * 5) + k_4_9367) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_8219: Arr<f64> = <Arr<f64>>::u();
        c_2_8219 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_8219.get(0));
        g_341 = self.f_lin_9(c_2_8219.get(1));
        b_342 = self.f_lin_9(c_2_8219.get(2));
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
        let mut l_2_8220: f64 = f64::NAN;
        let mut m_2_8221: f64 = f64::NAN;
        let mut s_2_8222: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_8220 = ((l_347 * l_347) * l_347);;
        m_2_8221 = ((m_348 * m_348) * m_348);;
        s_2_8222 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_8220) - (3.3077115913 * m_2_8221)) + (0.2309699292 * s_2_8222))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_8220) + (2.6097574011 * m_2_8221)) - (0.3413193965 * s_2_8222))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_8220) - (0.7034186147 * m_2_8221)) + (1.707614701 * s_2_8222))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S13>> = <Arr<R<S13>>>::u();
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
        let mut T_816: R<S11> = <R<S11>>::u();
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), icv_: JC::new(<R<S6>>::u()) }) };
    }

    fn f_f_1118(&self) -> Ta<f32> {
        return Ta::<f32>::new(8192.0);
    }

    fn f_hsh_615_0(&self, n_4044: f64) -> f64 {
        let mut n_2_9549: f64 = f64::NAN;
        n_2_9549 = (m::sin(((n_4044 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9549 - (i64f(m::floor(n_2_9549)) as f64));
    }

    fn f_lat_1108(&self, x_7275: f64, y_7276: f64, a_7277: i64, b_7278: i64, sd_7279: i64) -> f64 {
        let mut xi_7280: f64 = f64::NAN;
        let mut yi_7281: f64 = f64::NAN;
        let mut u_7282: f64 = f64::NAN;
        let mut v_7283: f64 = f64::NAN;
        let mut x1_7284: f64 = f64::NAN;
        let mut y1_7285: f64 = f64::NAN;
        let mut p_7286: f64 = f64::NAN;
        let mut q_7287: f64 = f64::NAN;
        let mut r_7288: f64 = f64::NAN;
        let mut s_7289: f64 = f64::NAN;
        let mut u_2_10530: f64 = f64::NAN;
        let mut v_2_10531: f64 = f64::NAN;
        xi_7280 = (i64f(m::floor(x_7275)) as f64);
        yi_7281 = (i64f(m::floor(y_7276)) as f64);
        u_7282 = (x_7275 - xi_7280);
        v_7283 = (y_7276 - yi_7281);
        x1_7284 = ((xi_7280 + 1.0) % (a_7277 as f64));
        y1_7285 = ((yi_7281 + 1.0) % (b_7278 as f64));
        xi_7280 = (xi_7280 % (a_7277 as f64));;
        yi_7281 = (yi_7281 % (b_7278 as f64));;
        u_2_10530 = ((u_7282 * u_7282) * (3.0 - (2.0 * u_7282)));;
        v_2_10531 = ((v_7283 * v_7283) * (3.0 - (2.0 * v_7283)));;
        p_7286 = self.f_hsh_615_0(((xi_7280 + (yi_7281 * 57.0)) + (sd_7279 as f64)));
        q_7287 = self.f_hsh_615_0(((x1_7284 + (yi_7281 * 57.0)) + (sd_7279 as f64)));
        r_7288 = self.f_hsh_615_0(((xi_7280 + (y1_7285 * 57.0)) + (sd_7279 as f64)));
        s_7289 = self.f_hsh_615_0(((x1_7284 + (y1_7285 * 57.0)) + (sd_7279 as f64)));
        return (((p_7286 + ((q_7287 - p_7286) * u_2_10530)) + ((r_7288 - p_7286) * v_2_10531)) + (((((p_7286 - q_7287) - r_7288) + s_7289) * u_2_10530) * v_2_10531));
    }

    fn f_tile_1109(&self, a_7290: i64, b_7291: i64, sd_7292: i64, w_7293: [f64; 3]) -> Ta<f32> {
        let mut N_7294: Ta<f32> = <Ta<f32>>::u();
        let mut x_7295: i64 = 0;
        let mut y_7296: i64 = 0;
        N_7294 = Ta::<f32>::new(((256 * 64) as f64));
        y_7296 = 0;;
        'l1: while (y_7296 < 64) {
            x_7295 = 0;;
            'l2: while (x_7295 < 256) {
                { let t0 = ((y_7296 * 256) + x_7295); let t1 = (((self.f_lat_1108((((x_7295 as f64) / 256.0) * (a_7290 as f64)), (((y_7296 as f64) / 64.0) * (b_7291 as f64)), a_7290, b_7291, sd_7292) * w_7293[0]) + (self.f_lat_1108((((x_7295 as f64) / 128.0) * (a_7290 as f64)), (((y_7296 as f64) / 32.0) * (b_7291 as f64)), (a_7290 * 2), (b_7291 * 2), (sd_7292 + 9)) * w_7293[1])) + (self.f_lat_1108((((x_7295 as f64) / 64.0) * (a_7290 as f64)), (((y_7296 as f64) / 16.0) * (b_7291 as f64)), (a_7290 * 4), (b_7291 * 4), (sd_7292 + 23)) * w_7293[2])); N_7294.set(t0, t1); };
                x_7295 = x_7295 + 1;
            }
            y_7296 = y_7296 + 1;
        }
        return N_7294.clone();
    }

    fn f_toMouth_1115(&self, x_7320: f64, y_7321: f64) -> R<S19> {
        let mut i_7322: i64 = 0;
        let mut b_7323: f64 = f64::NAN;
        let mut r_7324: R<S19> = <R<S19>>::u();
        let mut L_7325: f64 = f64::NAN;
        let mut p_7326: [f64; 2] = <[f64; 2]>::u();
        let mut q_7327: [f64; 2] = <[f64; 2]>::u();
        let mut dx_7328: f64 = f64::NAN;
        let mut dy_7329: f64 = f64::NAN;
        let mut l_7330: f64 = f64::NAN;
        let mut t_7331: f64 = f64::NAN;
        let mut ex_7332: f64 = f64::NAN;
        let mut ey_7333: f64 = f64::NAN;
        let mut d_7334: f64 = f64::NAN;
        b_7323 = 1000000000.0;
        r_7324 = <R<S19>>::u();
        L_7325 = 0.0;
        i_7322 = 1;;
        'l1: while (i_7322 < self.g_MO_7150.len()) {
            p_7326 = self.g_MO_7150.get((i_7322 - 1));
            q_7327 = self.g_MO_7150.get(i_7322);
            dx_7328 = (q_7327[0] - p_7326[0]);
            dy_7329 = (q_7327[1] - p_7326[1]);
            l_7330 = m::sqrt(((dx_7328 * dx_7328) + (dy_7329 * dy_7329)));
            t_7331 = self.f_clamp_2_0((((((x_7320 - p_7326[0]) * dx_7328) + ((y_7321 - p_7326[1]) * dy_7329)) / l_7330) / l_7330), 0, 1);
            ex_7332 = ((x_7320 - p_7326[0]) - (dx_7328 * t_7331));
            ey_7333 = ((y_7321 - p_7326[1]) - (dy_7329 * t_7331));
            d_7334 = m::sqrt(((ex_7332 * ex_7332) + (ey_7333 * ey_7333)));
            if (d_7334 < b_7323) {
                b_7323 = d_7334;;
                r_7324 = R::new(S19 { d_: Cell::new(d_7334), s_: Cell::new((L_7325 + (l_7330 * t_7331))), side_: Cell::new((((dx_7328 * ey_7333) - (dy_7329 * ex_7332)) > 0.0)) });;
            }
            L_7325 = (L_7325 + l_7330);;
            i_7322 = i_7322 + 1;
        }
        return r_7324.clone();
    }

    fn f_pl_1111_0(&self, P__7307: &Arr<[f64; 2]>, x_7308: i64) -> f64 {
        let mut i_7309: i64 = 0;
        let mut a_7310: [f64; 2] = <[f64; 2]>::u();
        let mut b_7311: [f64; 2] = <[f64; 2]>::u();
        i_7309 = 1;
        'l1: while (i_7309 < P__7307.len()) {
            if ((x_7308 as f64) <= P__7307.at(i_7309)[0]) {
                a_7310 = P__7307.get((i_7309 - 1));
                b_7311 = P__7307.get(i_7309);
                return (a_7310[1] + (((b_7311[1] - a_7310[1]) * ((x_7308 as f64) - a_7310[0])) / (b_7311[0] - a_7310[0])));
            }
            i_7309 = i_7309 + 1;
        }
        return P__7307.at((P__7307.len() - 1))[1];
    }

    fn f_hsh_615_1(&self, n_4044: i64) -> f64 {
        let mut n_2_9549: f64 = f64::NAN;
        n_2_9549 = (m::sin((((n_4044 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9549 - (i64f(m::floor(n_2_9549)) as f64));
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
        let mut xf_2_9550: f64 = f64::NAN;
        let mut yf_2_9551: i64 = 0;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = y_4046;
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - yi_4048);
        xf_2_9550 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9551 = ((yf_4050 * yf_4050) * (3 - (2 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9550)) + ((c_4053 - a_4051) * (yf_2_9551 as f64))) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9550) * (yf_2_9551 as f64)));
    }

    fn f_smooth01_150_0(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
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
        let mut xf_2_9550: f64 = f64::NAN;
        let mut yf_2_9551: f64 = f64::NAN;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9550 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9551 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9550)) + ((c_4053 - a_4051) * yf_2_9551)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9550) * yf_2_9551));
    }

    fn f_scoop_1116(&self, a_7335: f64, q_7336: f64) -> Arr<f64> {
        let mut i_7337: i64 = 0;
        let mut j_7338: i64 = 0;
        let mut n_7339: i64 = 0;
        let mut m_7340: i64 = 0;
        let mut b_7341: f64 = f64::NAN;
        let mut c_7342: f64 = f64::NAN;
        let mut o_7343: Arr<f64> = <Arr<f64>>::u();
        let mut d_7344: f64 = f64::NAN;
        let mut x_7345: f64 = f64::NAN;
        let mut y_7346: f64 = f64::NAN;
        let mut u_7347: f64 = f64::NAN;
        let mut v_7348: f64 = f64::NAN;
        n_7339 = i64f(m::floor(a_7335));
        m_7340 = i64f(m::floor(q_7336));
        b_7341 = 9.0;
        c_7342 = 9.0;
        o_7343 = <Arr<f64>>::u();
        j_7338 = (m_7340 - 1);;
        'l1: while (j_7338 <= (m_7340 + 1)) {
            i_7337 = (n_7339 - 1);;
            'l2: while (i_7337 <= (n_7339 + 1)) {
                x_7345 = ((((i_7337 as f64) + 0.5) + ((self.f_hsh_615_0((((i_7337 as f64) * 7.3) + ((j_7338 as f64) * 31.7))) - 0.5) * 0.62)) + (((i32i(j_7338) & i32i(1)) as f64) * 0.5));;
                y_7346 = (((j_7338 as f64) + 0.5) + ((self.f_hsh_615_0(((((i_7337 as f64) * 13.1) + ((j_7338 as f64) * 17.9)) + 4.0)) - 0.5) * 0.5));;
                u_7347 = (a_7335 - x_7345);;
                v_7348 = ((q_7336 - y_7346) * 1.15);;
                d_7344 = ((u_7347 * u_7347) + (v_7348 * v_7348));;
                if (d_7344 < b_7341) {
                    c_7342 = b_7341;;
                    b_7341 = d_7344;;
                    o_7343 = Arr::<f64>::of(vec![self.f_hsh_615_0((((i_7337 as f64) * 3.7) + ((j_7338 as f64) * 9.1))), u_7347, v_7348]);;
                } else {
                    if (d_7344 < c_7342) {
                        c_7342 = d_7344;;
                    }
                }
                i_7337 = i_7337 + 1;
            }
            j_7338 = j_7338 + 1;
        }
        let _ = o_7343.push((m::sqrt(c_7342) - m::sqrt(b_7341)));
        return o_7343.clone();
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_midS_1113(&self, y_7317: i64) -> f64 {
        return ((80.0 - (8.5 * m::sin((self.f_clamp_2_2((((y_7317 - 46) as f64) / 19.0), 0, 1.1) * 2.5)))) + (if (y_7317 > 56) { (((y_7317 - 56) as f64) * 0.25) } else { 0.0 }));
    }

    fn f_halfS_1114(&self, y_7318: i64) -> f64 {
        let mut u_7319: f64 = f64::NAN;
        u_7319 = ((0.max((y_7318 - 46)) as f64) / 17.0);
        return (4.6 + (13.0 * m::pow(u_7319, 1.25)));
    }

    fn f_bayer_32(&self, x_474: i64, y_475: i64) -> f64 {
        return ((self.g_BAY_44.get((i32i(i32i(i32i((i32i(y_475) & i32i(3))) << (2 & 31))) | i32i((i32i(x_474) & i32i(3))))) + 0.5) / 16.0);
    }

    fn f_clamp_2_3(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_anon_1122(&self, __7391: f64, x_7392: i64) -> i64 {
        let mut y_7393: i64 = 0;
        y_7393 = 1;
        'l1: while (y_7393 < 50) {
            if (self.g_G_7135.r().op_.r().geti(((y_7393 * 128) + x_7392)) != 0) {
                return y_7393;
            }
            y_7393 = y_7393 + 1;
        }
        return 50;
    }

    fn f_anon_1121(&self) -> Arr<f64> {
        let mut r3__7389: Arr<f64> = <Arr<f64>>::u();
        let mut i3__7390: i64 = 0;
        r3__7389 = Arr::<f64>::of(vec![]);
        i3__7390 = 0;;
        'l1: while (i3__7390 < 128) {
            let _ = r3__7389.clone().push((self.f_anon_1122(f64::NAN, i3__7390) as f64));
            i3__7390 = i3__7390 + 1;
        }
        return r3__7389.clone();
    }

    fn f_build_1117(&self) {
        let mut x_7350: i64 = 0;
        let mut y_7351: i64 = 0;
        let mut i_7352: i64 = 0;
        let mut n_7353: i64 = 0;
        let mut m_7354: i64 = 0;
        let mut v_7355: f64 = f64::NAN;
        let mut z_7356: f64 = f64::NAN;
        let mut a_7357: f64 = f64::NAN;
        let mut b_7358: i64 = 0;
        let mut d_7359: f64 = f64::NAN;
        let mut q_7360: Arr<f64> = <Arr<f64>>::u();
        let mut p_7361: f64 = f64::NAN;
        let mut t_7362: f64 = f64::NAN;
        let mut L0_7363: f64 = f64::NAN;
        let mut L1_7364: f64 = f64::NAN;
        let mut L2_7365: f64 = f64::NAN;
        let mut sn_7366: f64 = f64::NAN;
        let mut fl_7367: f64 = f64::NAN;
        let mut r_7368: R<S19> = <R<S19>>::u();
        let mut c_7370: f64 = f64::NAN;
        let mut u_7371: f64 = f64::NAN;
        let mut w_7372: f64 = f64::NAN;
        let mut sh__7373: f64 = f64::NAN;
        let mut foot_7374: f64 = f64::NAN;
        let mut hx_7375: f64 = f64::NAN;
        let mut hy_7376: f64 = f64::NAN;
        let mut hd_7377: f64 = f64::NAN;
        let mut rim_7378: bool = false;
        let mut calm_7379: f64 = f64::NAN;
        let mut crest_7380: i64 = 0;
        let mut big_7381: f64 = f64::NAN;
        let mut hg_7382: f64 = f64::NAN;
        let mut sc_7383: f64 = f64::NAN;
        let mut y_2_10548: f64 = f64::NAN;
        let mut y_3_10549: i64 = 0;
        let mut x_3_10551: f64 = f64::NAN;
        let mut x_4_10552: f64 = f64::NAN;
        let mut i_3_10554: f64 = f64::NAN;
        let mut i_4_10555: i64 = 0;
        let mut v_3_10559: f64 = f64::NAN;
        let mut a_2_10571: f64 = f64::NAN;
        let mut a_4_10573: f64 = f64::NAN;
        let mut a_5_10574: bool = false;
        let mut a_6_10575: f64 = f64::NAN;
        let mut a_7_10576: f64 = f64::NAN;
        let mut a_8_10577: f64 = f64::NAN;
        let mut a_9_10578: f64 = f64::NAN;
        let mut a_10_10579: f64 = f64::NAN;
        let mut q_2_10581: f64 = f64::NAN;
        let mut q_4_10583: f64 = f64::NAN;
        let mut crest_2_10586: i64 = 0;
        let mut p_2_10590: f64 = f64::NAN;
        let mut p_3_10591: f64 = f64::NAN;
        let mut p_4_10592: [f64; 4] = <[f64; 4]>::u();
        let mut p_6_10594: [f64; 4] = <[f64; 4]>::u();
        let mut d_2_10596: f64 = f64::NAN;
        let mut d_4_10598: f64 = f64::NAN;
        let mut d_5_10599: f64 = f64::NAN;
        let mut w_3_10601: f64 = f64::NAN;
        let mut b_2_10604: f64 = f64::NAN;
        let mut t_3_10607: f64 = f64::NAN;
        let mut t_4_10608: f64 = f64::NAN;
        let mut t_5_10609: f64 = f64::NAN;
        self.g_G_7135.set({ let t0: Ta<u8> = Ta::<u8>::new(8192.0); let t1: Ta<u8> = Ta::<u8>::new(8192.0); let t2: Ta<f32> = self.f_f_1118(); let t3: Ta<f32> = self.f_f_1118(); let t4: Ta<f32> = self.f_f_1118(); let t5: Ta<f32> = self.f_f_1118(); let t6: Ta<f32> = self.f_f_1118(); let t7: Arr<Ta<f32>> = Arr::<Ta<f32>>::of(vec![self.f_f_1118(), self.f_f_1118(), self.f_f_1118()]); let t8: Arr<Ta<f32>> = Arr::<Ta<f32>>::of(vec![self.f_f_1118(), self.f_f_1118(), self.f_f_1118()]); let t9: Ta<u8> = Ta::<u8>::new(8192.0); let t10: Ta<f32> = self.f_tile_1109(16, 8, 3, [0.55, 0.29, 0.16]); let t11: Ta<f32> = self.f_tile_1109(5, 12, 71, [0.55, 0.29, 0.16]); let t12: Ta<f32> = self.f_tile_1109(16, 8, 31, [0.6, 0.4, 0.0]); let t13: Ta<u8> = Ta::<u8>::new(8192.0); let t14: Ta<u8> = Ta::<u8>::new(8192.0); let t15: Ta<f32> = self.f_f_1118(); let t16: Ta<f32> = self.f_f_1118(); let t17: Arr<f64> = Arr::<f64>::of(vec![]); let t18: Ta<u8> = Ta::<u8>::new(8192.0); let t19: Arr<f64> = Arr::<f64>::of(vec![]); let t20: Ta<u16> = Ta::<u16>::new(8192.0); let t21: Ta<u8> = Ta::<u8>::new(8192.0); let t22: Arr<f64> = Arr::<f64>::of(vec![]); let t23: Arr<f64> = Arr::<f64>::of(vec![]); let t24: Ta<u8> = Ta::<u8>::new(8192.0); let t25: Arr<f64> = Arr::<f64>::of(vec![]); R::new(S20 { m_: JC::new(t0), sh_: JC::new(t1), z_: JC::new(t2), sn_: JC::new(t3), ha_: JC::new(t4), sl_: JC::new(t5), fl_: JC::new(t6), L_: JC::new(t7), T_: JC::new(t8), ph_: JC::new(t9), nb_: JC::new(t10), st_: JC::new(t11), wn_: JC::new(t12), op_: JC::new(t13), tx_: JC::new(t14), ty_: JC::new(t15), w0_: JC::new(t16), rv_: JC::new(t17), wm_: JC::new(t18), wall_: JC::new(t19), wi_: JC::new(t20), kind_: JC::new(t21), hole_: JC::new(t22), str_: JC::new(t23), ash_: JC::new(t24), cap_: JC::new(t25), wa_: JC::new(<Ta<u16>>::u()), lip_: JC::new(<Arr<f64>>::u()) }) });;
        y_7351 = 0;;
        'l1: while (y_7351 < 64) {
            x_7350 = 0;;
            'l2: while (x_7350 < 128) {
                i_7352 = ((y_7351 * 128) + x_7350);;
                r_7368 = self.f_toMouth_1115(((x_7350 as f64) + 0.5), ((y_7351 as f64) + 0.5));;
                m_7354 = 0;;
                v_7355 = 0.5;;
                z_7356 = 1.0;;
                L0_7363 = 0.9;;
                L1_7364 = 0.2;;
                L2_7365 = 0.2;;
                sn_7366 = 9.0;;
                fl_7367 = 9.0;;
                self.g_G_7135.r().sl_.r().seti(i_7352, 9);;
                self.g_G_7135.r().ha_.r().seti(i_7352, 9);;
                sh__7373 = (self.f_pl_1111_0(&self.g_SHORE_7151, x_7350) + ((self.f_wnoise_616_0(((x_7350 as f64) * 0.4), 7) - 0.5) * 1.2));
                foot_7374 = (self.f_pl_1111_0(&self.g_FOOT_7152, x_7350) + ((self.f_wnoise_616_0(((x_7350 as f64) * 0.3), 3) - 0.5) * 1.4));
                hx_7375 = ((((((x_7350 as f64) + 0.5) - 27.0) * 0.94) - ((((y_7351 as f64) + 0.5) - 22.0) * 0.342)) / 13.0);
                hy_7376 = ((((((x_7350 as f64) + 0.5) - 27.0) * 0.342) + ((((y_7351 as f64) + 0.5) - 22.0) * 0.94)) / 5.2);
                hd_7377 = m::sqrt(((hx_7375 * hx_7375) + (hy_7376 * hy_7376)));
                if ((!r_7368.side_.get() && ((y_7351 as f64) < foot_7374)) && (hd_7377 < 1.0)) {
                    let _ = self.g_G_7135.r().hole_.r().push((i_7352 as f64));
                    self.g_G_7135.r().kind_.r().seti(i_7352, 5);;
                    m_7354 = 255;;
                    z_7356 = 0.0;;
                    a_7357 = ((hy_7376 - (0.62 * m::sqrt(m::max(0.0, (1.0 - (hx_7375 * hx_7375)))))) + 0.5);;
                    self.g_G_7135.r().sh_.r().seti(i_7352, (if (a_7357 > 0.12) { 1 } else { 0 }));;
                    self.g_G_7135.r().ph_.r().seti(i_7352, (i32i(i64f(m::floor((((x_7350 as f64) * 1.2) + 20.0)))) & i32i(63)));;
                    { let t32 = (self.g_G_7135.r().T_.r().get(0)); let t33 = i_7352; let t34 = { let t29 = (self.g_G_7135.r().T_.r().get(1)); let t30 = i_7352; let t31 = { let t26 = (self.g_G_7135.r().T_.r().get(2)); let t27 = i_7352; let t28 = (if (a_7357 < 0.34) { 1.0 } else { (if (a_7357 < 0.6) { 0.82 } else { 0.66 }) }); t26.set(t27, t28); t28 }; t29.set(t30, t31); t31 }; t32.set(t33, t34); };
                } else {
                    if (!r_7368.side_.get() && ((y_7351 as f64) < foot_7374)) {
                        u_7371 = m::log((1.0 + (r_7368.d_.get() / 7.0)));;
                        q_7360 = self.f_scoop_1116(((((r_7368.s_.get() / 13.5) * (1.0 + (0.1 * u_7371))) + (u_7371 * (if ((x_7350 < 46) && (y_7351 > 26)) { (0.5 + (0.9 * self.f_smooth01_150_0(y_7351, 26, 40))) } else { 0.5 }))) + ((self.f_wnoise_616_1(((x_7350 as f64) * 0.06), (((y_7351 as f64) * 0.06) + 3.0)) - 0.5) * 0.7)), (((u_7371 * 2.35) + ((self.f_wnoise_616_1((r_7368.s_.get() * 0.05), (u_7371 + 2.0)) - 0.5) * 0.5)) + (if (x_7350 < 46) { ((self.f_smooth01_150_0(y_7351, 24, 44) * (self.f_wnoise_616_1((((x_7350 as f64) * 0.09) + 20.0), ((y_7351 as f64) * 0.12)) - 0.2)) * 1.5) } else { 0.0 })));;
                        rim_7378 = (r_7368.d_.get() < 1.25);
                        calm_7379 = (if (((x_7350 < 62) && (y_7351 < 18)) || ((x_7350 > 99) && (y_7351 < 10))) { 0.6 } else { 1.0 });
                        crest_7380 = (if (((q_7360.get(3) * (5.0 + (r_7368.d_.get() * 0.42))) < 1.25) && (q_7360.get(2) > (-0.35))) { 1 } else { 0 });
                        big_7381 = (self.f_wnoise_616_1((((x_7350 as f64) * 0.045) + 3.0), (((y_7351 as f64) * 0.06) + 8.0)) - 0.5);
                        hg_7382 = m::exp((-(m::sq((m::max(0.0, (hd_7377 - 1.0)) / 1.1)))));
                        p_7361 = self.f_clamp_2_0(((0.5 + (q_7360.get(2) * 0.95)) + (q_7360.get(1) * 0.22)), 0, 1);;
                        if (hd_7377 < 1.55) {
                            crest_7380 = 0;;
                        }
                        p_2_10590 = ((if (crest_7380 != 0) { 0.4 } else { (((p_7361 - 0.55) * 0.6) + ((q_7360.get(0) - 0.5) * 0.2)) }) * calm_7379);;
                        c_7370 = (if (hd_7377 < 1.3) { (if (hy_7376 > 0.0) { 0.34 } else { (-0.2) }) } else { 0.0 });;
                        d_7359 = (0.34 * m::exp((-((m::sq((((x_7350 - 31) as f64) / 14.0)) + m::sq((((y_7351 - 39) as f64) / 10.0)))))));;
                        if ((y_7351 > 25) && (x_7350 < 47)) {
                            hg_7382 = 0.0;;
                        }
                        if (hd_7377 < 1.55) {
                            crest_2_10586 = 0;;
                            p_2_10590 = (p_2_10590 * self.f_smooth01_150_1(hd_7377, 1.25, 1.55));;
                            hg_7382 = (hg_7382 * 0.6);;
                            c_7370 = (if (hd_7377 < 1.2) { (if (hy_7376 > 0.1) { 0.3 } else { (-0.16) }) } else { 0.0 });;
                        }
                        { let t35 = (self.g_G_7135.r().T_.r().get(0)); let t36 = i_7352; let t37 = (if rim_7378 { 1.0 } else { self.f_clamp_2_1(((((((0.62 - (0.13 * u_7371)) + (p_2_10590 * (1.0 - d_7359))) + (big_7381 * 0.2)) + (hg_7382 * 0.22)) + c_7370) - d_7359), 0.03, 0.98) }); t35.set(t36, t37); };
                        { let t38 = (self.g_G_7135.r().T_.r().get(1)); let t39 = i_7352; let t40 = (if rim_7378 { 1.0 } else { self.f_clamp_2_1((((((0.78 - (0.3 * u_7371)) + (p_2_10590 * 0.8)) + (big_7381 * 0.14)) + (hg_7382 * 0.08)) + (c_7370 * 0.5)), 0.03, 0.98) }); t38.set(t39, t40); };
                        { let t41 = (self.g_G_7135.r().T_.r().get(2)); let t42 = i_7352; let t43 = (if rim_7378 { 0.98 } else { self.f_clamp_2_1((((((0.64 - (0.2 * u_7371)) + (p_2_10590 * 0.85)) + (big_7381 * 0.14)) + (hg_7382 * 0.16)) + (c_7370 * 0.7)), 0.03, 0.96) }); t41.set(t42, t43); };
                        self.g_G_7135.r().ph_.r().seti(i_7352, (i32i(i64f(m::floor(((((u_7371 * 25.0) + (q_7360.get(0) * 20.0)) + (q_7360.get(3) * 9.0)) + 64.0)))) & i32i(63)));;
                        if (!rim_7378 && (r_7368.d_.get() > 1.2)) {
                            if ((x_7350 > 113) || (x_7350 < 45)) {
                                a_2_10571 = ((if (x_7350 < 78) { (31.0 + ((x_7350 as f64) * 0.12)) } else { (33.5 - (((x_7350 - 113) as f64) * 0.62)) }) + ((self.f_wnoise_616_0(((x_7350 as f64) * 0.09), 2) - 0.5) * 6.0));;
                                w_7372 = (0.5 + ((0.55 * ((x_7350 - 78).abs() as f64)) / 50.0));;
                                p_3_10591 = (((y_7351 as f64) + 0.5) - a_2_10571);;
                                if (((m::abs(p_3_10591) < (w_7372 * (0.15 + (1.3 * self.f_wnoise_616_0(((x_7350 as f64) * 0.16), 8))))) || (m::abs(((p_3_10591 - (3.2 * w_7372)) - 1.1)) < (w_7372 * ((1.3 * self.f_wnoise_616_0(((x_7350 as f64) * 0.13), 28)) - 0.25)))) || (m::abs(((p_3_10591 - (11.0 * w_7372)) - ((self.f_wnoise_616_0(((x_7350 as f64) * 0.12), 51) - 0.5) * 4.0))) < (w_7372 * ((1.5 * self.f_wnoise_616_0(((x_7350 as f64) * 0.12), 38)) - 0.2)))) {
                                    self.g_G_7135.r().ash_.r().seti(i_7352, 1);;
                                }
                            }
                        }
                        let _ = self.g_G_7135.r().wall_.r().push((i_7352 as f64));
                        self.g_G_7135.r().kind_.r().seti(i_7352, 1);;
                        m_7354 = 255;;
                        z_7356 = (0.04 + (0.1 * m::exp(((-r_7368.d_.get()) / 4.0))));;
                    } else {
                        if ((r_7368.side_.get() && ((y_7351 as f64) < sh__7373)) && (y_7351 >= 36)) {
                            m_7354 = 10;;
                            sc_7383 = ((((y_7351 - 36) as f64) + 2.4) / 15.0);
                            a_4_10573 = ((((x_7350 - 80) as f64) / sc_7383) * 0.6);;
                            self.g_G_7135.r().tx_.r().seti(i_7352, (i32i(i64f(m::floor((a_4_10573 + 512.0)))) & i32i(255)));;
                            self.g_G_7135.r().ty_.r().set(i_7352, (34.0 * m::log((((y_7351 - 36) as f64) + 3.2))));;
                            z_7356 = (0.74 - (((y_7351 - 36) as f64) * 0.036));;
                            fl_7367 = m::max(0.02, (0.4 - ((sh__7373 - (y_7351 as f64)) * 0.1)));;
                            let _ = self.g_G_7135.r().rv_.r().push((i_7352 as f64));
                            self.g_G_7135.r().kind_.r().seti(i_7352, 2);;
                            self.g_G_7135.r().op_.r().seti(i_7352, 1);;
                            { let t44 = (self.g_G_7135.r().w0_.get()); let t45 = i_7352; let t46 = (((if (y_7351 < (36 + 2)) { 0.16 } else { 0.0 }) + ((self.f_wnoise_616_1(((x_7350 as f64) * 0.06), ((y_7351 as f64) * 0.25)) - 0.5) * 0.3)) + (((y_7351 - 36) as f64) * 0.006)); t44.set(t45, t46); };
                        } else {
                            if (y_7351 < 36) {
                                self.g_G_7135.r().op_.r().seti(i_7352, 1);;
                                n_7353 = 0;; b_7358 = 99;;
                                'l3: while (n_7353 < self.g_PK_7155.len()) {
                                    p_4_10592 = self.g_PK_7155.get(n_7353);;
                                    t_7362 = (((p_4_10592[1] + (if ((x_7350 as f64) < p_4_10592[0]) { ((p_4_10592[0] - (x_7350 as f64)) * p_4_10592[2]) } else { (((x_7350 as f64) - p_4_10592[0]) * p_4_10592[3]) })) + (if (n_7353 < 6) { ((self.f_wnoise_616_0((((x_7350 as f64) * 0.55) + ((n_7353 * 9) as f64)), (n_7353 * 7)) - 0.5) * 2.6) } else { (self.f_wnoise_616_0(((x_7350 as f64) * 0.3), 2) - 0.5) })) - (if ((x_7350 as f64) == p_4_10592[0]) { 0.6 } else { 0.0 }));;
                                    if ((y_7351 as f64) >= t_7362) {
                                        b_7358 = n_7353;;
                                        break 'l3;
                                    }
                                    n_7353 = n_7353 + 1;
                                }
                                if (b_7358 < 99) {
                                    p_6_10594 = self.g_PK_7155.get(b_7358);;
                                    q_2_10581 = (p_6_10594[0] + (((self.f_wnoise_616_0(((y_7351 as f64) * 0.7), (b_7358 * 5)) - 0.5) * 4.0) * self.f_clamp_2_0((((y_7351 as f64) - p_6_10594[1]) / 6.0), 0, 1)));;
                                    a_5_10574 = ((x_7350 as f64) < q_2_10581);;
                                    d_2_10596 = ((p_6_10594[1] + 6.0) + ((self.f_wnoise_616_0(((x_7350 as f64) * 0.5), (b_7358 * 3)) - 0.5) * 6.0));;
                                    m_7354 = (if ((y_7351 as f64) < d_2_10596) { 1 } else { 2 });;
                                    v_7355 = (if a_5_10574 { 0.33 } else { 0.84 });;
                                    if ((((((((x_7350 as f64) - p_6_10594[0]) * (if a_5_10574 { 0.9 } else { (-0.9) })) + (((y_7351 as f64) - p_6_10594[1]) * 1.7)) + ((b_7358 * 3) as f64)) % 8.0) > 5.4) && ((y_7351 as f64) > (p_6_10594[1] + 3.0))) {
                                        v_7355 = (v_7355 + (if a_5_10574 { 0.2 } else { (-0.2) }));;
                                    }
                                    z_7356 = (if (b_7358 < 2) { 0.88 } else { 0.95 });;
                                    L1_7364 = (if (if (x_7350 < 84) { !a_5_10574 } else { a_5_10574 }) { 0.66 } else { 0.14 });;
                                    L2_7365 = (if (if (x_7350 < 93) { !a_5_10574 } else { a_5_10574 }) { 0.75 } else { 0.25 });;
                                    sn_7366 = (if (m_7354 == 2) { (0.5 + (0.6 * self.f_wnoise_616_1(((x_7350 as f64) * 0.4), ((y_7351 as f64) * 0.4)))) } else { 9.0 });;
                                }
                                a_6_10575 = ((((31.0 - (2.4 * m::exp((-(m::sq((((x_7350 - 68) as f64) / 5.0))))))) + (if (x_7350 < 63) { (((63 - x_7350) as f64) * 0.9) } else { 0.0 })) + (if (x_7350 > 75) { (((x_7350 - 75) as f64) * 0.9) } else { 0.0 })) + ((self.f_wnoise_616_0(((x_7350 as f64) * 0.5), 40) - 0.5) * 1.2));;
                                if ((y_7351 as f64) >= a_6_10575) {
                                    m_7354 = 3;;
                                    d_4_10598 = ((y_7351 as f64) - (32.0 + ((self.f_wnoise_616_0(((x_7350 as f64) * 0.7), 3) - 0.5) * 1.4)));;
                                    if (d_4_10598 > 0.0) {
                                        v_7355 = (0.3 + (0.24 * ((if (self.f_wnoise_616_0(((x_7350 as f64) * 0.5), 6) > 0.5) { 1 } else { 0 }) as f64)));;
                                        L1_7364 = 0.35;;
                                    } else {
                                        v_7355 = 0.92;;
                                        L1_7364 = 0.55;;
                                    }
                                    L2_7365 = 0.55;;
                                    z_7356 = 0.8;;
                                }
                            } else {
                                m_7354 = 4;;
                                d_5_10599 = ((y_7351 as f64) - m::min(sh__7373, foot_7374));;
                                z_7356 = (0.12 + (0.3 * m::exp((((-(0.max((y_7351 - 46)))) as f64) / 2.4))));;
                                self.g_G_7135.r().kind_.r().seti(i_7352, 3);;
                                a_7_10576 = (((x_7350 as f64) + 0.5) - self.f_midS_1113(y_7351));;
                                q_4_10583 = ((m::abs(a_7_10576) - self.f_halfS_1114(y_7351)) - ((self.f_wnoise_616_0(((y_7351 as f64) * 0.35), (if (a_7_10576 > 0.0) { 9 } else { 3 })) - 0.5) * 2.6));;
                                fl_7367 = m::min((0.4 + (q_4_10583 * 0.05)), 1.3);;
                                if r_7368.side_.get() {
                                    fl_7367 = m::min(fl_7367, (0.44 + (m::max(0.0, ((y_7351 as f64) - sh__7373)) * 0.09)));;
                                }
                                b_2_10604 = (((54 + 1) as f64) + (((x_7350 - 27) as f64) * 0.1));;
                                t_3_10607 = (m::abs(((((y_7351 as f64) + 0.5) - b_2_10604) - ((self.f_wnoise_616_0(((x_7350 as f64) * 0.12), 5) - 0.5) * 2.0))) / (1.6 + (if (x_7350 < 27) { 0.0 } else { (0.03 * ((x_7350 - 27) as f64)) })));;
                                if ((x_7350 > 15) && (x_7350 < 64)) {
                                    fl_7367 = m::min(fl_7367, ((0.76 + (t_3_10607 * 0.1)) + (if (x_7350 < 27) { (((27 - x_7350) as f64) * 0.02) } else { 0.0 })));;
                                }
                                v_7355 = ((0.4 + ((self.f_wnoise_616_1((((x_7350 as f64) * 0.06) + 5.0), ((y_7351 as f64) * 0.42)) - 0.5) * 0.7)) + (if (m::abs((q_4_10583 - 1.2)) < 1.0) { 0.14 } else { 0.0 }));;
                                if (q_4_10583 < 1.0) {
                                    v_7355 = 0.24;;
                                }
                                L0_7363 = (0.66 + (0.3 * m::exp((-(m::sq((((y_7351 - 46) as f64) / 5.0)))))));;
                                L1_7364 = ((0.14 + (0.34 * m::exp((-(m::sq(((((x_7350 - 84) as f64) - (((y_7351 - 48) as f64) * 0.1)) / (9.0 + (((y_7351 - 48) as f64) * 0.9))))))))) + (0.25 * m::exp((-(m::sq((((y_7351 - 46) as f64) / 4.0)))))));;
                                L2_7365 = ((0.3 + (0.4 * m::exp((-((m::sq((((x_7350 - 27) as f64) / 13.0)) + m::sq((((y_7351 - 54) as f64) / 5.0)))))))) + ((0.3 * m::exp((-(m::sq((((y_7351 - 46) as f64) / 6.0)))))) * (if (x_7350 > 40) { 1.0 } else { 0.3 })));;
                                t_4_10608 = m::sqrt((m::sq((((x_7350 - 27) as f64) / 24.0)) + m::sq((((y_7351 - 54) as f64) / 7.0))));;
                                a_8_10577 = m::sqrt((m::sq((((x_7350 - 78) as f64) / 44.0)) + m::sq((((y_7351 - 46) as f64) / 10.0))));;
                                t_5_10609 = (m::min(t_4_10608, a_8_10577) * 0.62);;
                                w_3_10601 = ((self.f_wnoise_616_1(((x_7350 as f64) * 0.14), ((y_7351 as f64) * 0.36)) - 0.5) * 0.5);;
                                sn_7366 = (((t_5_10609 * 0.86) + 0.06) + (w_3_10601 * 0.6));;
                                if (sn_7366 > 0.66) {
                                    sn_7366 = (0.66 + (0.29 * (1.0 - m::exp(((-(sn_7366 - 0.66)) / 0.29)))));;
                                }
                                self.g_G_7135.r().sl_.r().set(i_7352, (((t_5_10609 * 0.62) + 0.05) + w_3_10601));;
                                { let t47 = (self.g_G_7135.r().ha_.get()); let t48 = i_7352; let t49 = (((t_5_10609 * 0.82) + (w_3_10601 * 0.6)) + (0.3 * self.f_hsh_615_0(((((i32i(x_7350) >> (1 & 31)) as f64) * 7.1) + (((i32i(y_7351) >> (1 & 31)) as f64) * 13.3))))); t47.set(t48, t49); };
                                if (fl_7367 < 1.1) {
                                    let _ = self.g_G_7135.r().rv_.r().push((i_7352 as f64));
                                    self.g_G_7135.r().kind_.r().seti(i_7352, 4);;
                                    let _ = self.g_G_7135.r().str_.r().push((i_7352 as f64));
                                    if ((x_7350 < 52) && (q_4_10583 > 6.0)) {
                                        self.g_G_7135.r().tx_.r().seti(i_7352, (i32i(i64f(m::floor(((((y_7351 as f64) - b_2_10604) * 5.0) + 60.0)))) & i32i(255)));;
                                        self.g_G_7135.r().ty_.r().set(i_7352, (((-x_7350) as f64) * 1.1));;
                                    } else {
                                        { let t50 = (self.g_G_7135.r().tx_.get()); let t51 = i_7352; let t52 = (i32i(i64f(m::floor(((((((x_7350 as f64) + 0.5) - self.f_midS_1113(y_7351)) / self.f_halfS_1114(y_7351)) * 30.0) + 512.0)))) & i32i(255)); t50.seti(t51, t52); };
                                        self.g_G_7135.r().ty_.r().set(i_7352, (40.0 * m::log(((y_7351 - 40) as f64))));;
                                    }
                                    self.g_G_7135.r().w0_.r().set(i_7352, 0.05);;
                                }
                            }
                        }
                    }
                }
                v_7355 = (v_7355 + ((self.f_bayer_32(x_7350, y_7351) - 0.5) * 0.02));;
                self.g_G_7135.r().m_.r().seti(i_7352, m_7354);;
                if (self.g_G_7135.r().kind_.r().geti(i_7352) != 5) {
                    { let t53 = (self.g_G_7135.r().sh_.get()); let t54 = i_7352; let t55 = self.f_clamp_2_3(i64f(m::floor((v_7355 * 5.0))), 0, 4); t53.seti(t54, t55); };
                }
                self.g_G_7135.r().z_.r().set(i_7352, (if (m_7354 != 0) { z_7356 } else { 1.0 }));;
                self.g_G_7135.r().sn_.r().set(i_7352, sn_7366);;
                self.g_G_7135.r().fl_.r().set(i_7352, fl_7367);;
                { let t56 = (self.g_G_7135.r().L_.r().get(0)); let t57 = i_7352; let t58 = self.f_clamp_2_0(L0_7363, 0, 1); t56.set(t57, t58); };
                { let t59 = (self.g_G_7135.r().L_.r().get(1)); let t60 = i_7352; let t61 = self.f_clamp_2_0(L1_7364, 0, 1); t59.set(t60, t61); };
                { let t62 = (self.g_G_7135.r().L_.r().get(2)); let t63 = i_7352; let t64 = self.f_clamp_2_0(L2_7365, 0, 1); t62.set(t63, t64); };
                x_7350 = x_7350 + 1;
            }
            y_7351 = y_7351 + 1;
        }
        self.g_CH_7156.clone().for_each(|b0_: R<S21>, b1_: i64| { let mut c_7384: R<S21> = b0_; let mut n_7385: i64 = b1_;         c_7384._2_.get().for_each(|b0_: Sym, b1_: i64| { let mut R_7386: Sym = b0_; let mut j_7387: i64 = b1_;         let mut q_7388: i64 = 0;
        q_7388 = 0;
        'l4: while (q_7388 < self.st.len(R_7386)) {
            'c4: {
                if (self.st.char_at(R_7386, (q_7388 as f64)) == Sym(48)) {
                    break 'c4;
                }
                x_3_10551 = (c_7384._0_.get() + (q_7388 as f64));;
                y_2_10548 = (((c_7384._1_.get() - (c_7384._2_.r().len() as f64)) + 1.0) + (j_7387 as f64));;
                if ((x_3_10551 >= 128.0) || (y_2_10548 >= 64.0)) {
                    break 'c4;
                }
                i_3_10554 = ((y_2_10548 * 128.0) + x_3_10551);;
                v_3_10559 = ((self.st.code_at(R_7386, (q_7388 as f64)) - 48.0) / 4.0);;
                if (self.g_G_7135.r().kind_.r().getif(i_3_10554) != 1) {
                    let _ = self.g_G_7135.r().wall_.r().push(i_3_10554);
                }
                if (self.g_G_7135.r().kind_.r().getif(i_3_10554) == 4) {
                    let _ = self.g_G_7135.r().rv_.r().splice(({ let x_ = i_3_10554; self.g_G_7135.r().rv_.r().index_by(|y| *y == x_) } as f64), 1.0, vec![]);
                    let _ = self.g_G_7135.r().str_.r().splice(({ let x_ = i_3_10554; self.g_G_7135.r().str_.r().index_by(|y| *y == x_) } as f64), 1.0, vec![]);
                }
                self.g_G_7135.r().kind_.r().setif(i_3_10554, 6);;
                self.g_G_7135.r().m_.r().setif(i_3_10554, 255);;
                self.g_G_7135.r().ash_.r().setif(i_3_10554, 0);;
                self.g_G_7135.r().fl_.r().setif(i_3_10554, 9);;
                self.g_G_7135.r().op_.r().setif(i_3_10554, 0);;
                self.g_G_7135.r().z_.r().setf(i_3_10554, 0.1);;
                self.g_G_7135.r().T_.r().at(0).setf(i_3_10554, (0.3 + (0.66 * v_3_10559)));;
                self.g_G_7135.r().T_.r().at(1).setf(i_3_10554, (0.12 + (0.62 * v_3_10559)));;
                self.g_G_7135.r().T_.r().at(2).setf(i_3_10554, (0.2 + (0.62 * v_3_10559)));;
                self.g_G_7135.r().ph_.r().setif(i_3_10554, (i32i((((n_7385 * 23) + (q_7388 * 4)) + (j_7387 * 5))) & i32i(63)));;
                if (!(j_7387 != 0) || ((self.st.char_at(R_7386, (q_7388 as f64)) != Sym(48)) && ({ let t65 = self.st.char_at(c_7384._2_.r().get((j_7387 - 1)), (q_7388 as f64)); if t65.some() { t65 } else { Sym(48) } } == Sym(48)))) {
                    let _ = self.g_G_7135.r().cap_.r().push(i_3_10554);
                }
            }
            q_7388 = q_7388 + 1;
        }
 });
 });
        { let t66 = self.g_G_7135.get(); let t67 = Ta::<u16>::from(&self.g_G_7135.r().wall_.r()); t66.wa_.set(t67); };
        { let t68 = self.g_G_7135.get(); let t69 = self.f_anon_1121(); t68.lip_.set(t69); };
        i_4_10555 = 0;;
        'l5: while (i_4_10555 < 8192) {
            if ((self.g_G_7135.r().kind_.r().geti(i_4_10555) == 2) || ((self.g_G_7135.r().kind_.r().geti(i_4_10555) == 4) && (self.g_G_7135.r().fl_.r().get(i_4_10555) < 0.42))) {
                x_4_10552 = ((i_4_10555 % 128) as f64);;
                y_3_10549 = (i32f(((i_4_10555 as f64) / 128.0)) | i32i(0));;
                self.g_G_7135.r().L_.r().at(0).set(i_4_10555, 0.9);;
                a_9_10578 = (m::abs((x_4_10552 - 84.0)) / (2.4 + (((y_3_10549 - 36) as f64) * 0.3)));;
                self.g_G_7135.r().L_.r().at(1).set(i_4_10555, m::min(1.0, ((0.12 + (0.82 * m::exp(((-a_9_10578) * a_9_10578)))) + (0.14 * m::exp(((-(m::abs((x_4_10552 - 84.0)))) / 24.0))))));;
                a_10_10579 = (m::abs(((x_4_10552 - 93.0) + (((y_3_10549 - 36) as f64) * 0.5))) / (3.0 + (((y_3_10549 - 36) as f64) * 0.3)));;
                self.g_G_7135.r().L_.r().at(2).set(i_4_10555, m::min(1.0, ((0.4 + (0.42 * m::exp(((-a_10_10579) * a_10_10579)))) + (0.1 * m::exp(((-(m::abs((x_4_10552 - 80.0)))) / 26.0))))));;
            }
            i_4_10555 = i_4_10555 + 1;
        }
    }

    fn f_setup_1129(&self, s_7411: &R<S6>, sc_7412: Sym, n_7413: i64) {
        s_7411.first_.set(true);;
        s_7411.wt_.set(R::new(S14 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }));;
        self.g_WX_7127.clone().for_each(|b0_: Sym, b1_: i64| { let mut w_7414: Sym = b0_;         s_7411.wt_.r().ds(w_7414, 1e-12);;
 });
        s_7411.wt_.r().ds(sc_7412, 1.0);;
        s_7411.hw_.set(Ta::<f64>::new(3.0));;
        s_7411.hw_.r().seti(n_7413, 1);;
        s_7411.bow_.set(f64::NAN);;
        s_7411.bi_.set(1e-9);;
        s_7411.g_.set(<NMap<f64>>::of());;
        self.g_UPS_7166.clone().for_each(|b0_: Sym, b1_: i64| { let mut q_7415: Sym = b0_;         s_7411.g_.r().set((q_7415.0 as f64), ({ let t0 = self.g_NUM_7131.dg(sc_7412).dg(q_7415); if tr(t0) { t0 } else { 0.0 } } + 1e-9));;
 });
        s_7411.sc_.set(sc_7412);;
        s_7411.hr_.set((n_7413 as f64));;
        s_7411.ka_.set(99.001);;
        s_7411.kh_.set(99.001);;
        s_7411.gt_.set(0.3);;
        s_7411.wp_.set(1e-9);;
        s_7411.rp_.set(1e-9);;
        s_7411.cy_.set(1e-9);;
        s_7411.dd_.set(1e-9);;
        {  let t1 = (0.001 + (37.0 * self.f_hsh_615_0(((({ let x_ = sc_7412; self.g_WX_7127.index_by(|y| *y == x_) } as f64) * 3.1) + ((n_7413 as f64) * 7.7))))); s_7411.bd_.set(t1); };
        s_7411.rg_.set(Arr::<Arr<f64>>::of(vec![]));;
        s_7411.pq_.set((((if ((sc_7412 == Sym(134)) || (sc_7412 == Sym(131))) { 1 } else { 0 }) as f64) + 1e-9));;
        s_7411.gh_.set(-1.0);;
        s_7411.cal_.set(-1.0);;
        s_7411.roll_.set(-1.0);;
        s_7411.seal_.set(-1.0);;
        s_7411.ra_.set(1e-9);;
        {  let t2 = (56.0 * self.f_hsh_615_0((((({ let x_ = sc_7412; self.g_WX_7127.index_by(|y| *y == x_) } as f64) * 5.3) + ((n_7413 as f64) * 2.9)) + 1.0))); s_7411.et_.set(t2); };
    }

    fn f_turned_1132(&self, s_7416: &R<S6>, sc_7417: Sym) {
        if ((((sc_7417 == Sym(133)) || (sc_7417 == Sym(138))) && ((s_7416.sc_.get() == Sym(132)) || (s_7416.sc_.get() == Sym(139)))) && (s_7416.ka_.get() > 6.0)) {
            s_7416.bow_.set(0.0);;
        } else {
            if ((sc_7417 != Sym(133)) && (sc_7417 != Sym(138))) {
                s_7416.bow_.set(f64::NAN);;
            }
        }
        s_7416.sc_.set(sc_7417);;
        s_7416.ka_.set(1e-9);;
    }

    fn f_ease__1127_0(&self, w_7400: &R<S14>, L_7401: &Arr<Sym>, n_7402: Sym, dt_7403: f64, T_7404: i64) {
        let mut z_7405: i64 = 0;
        let mut t_7406: f64 = f64::NAN;
        let mut i_7407: f64 = f64::NAN;
        if (w_7400.dg(n_7402) >= 1.0) {
            return;
        }
        t_7406 = m::min(1.0, (w_7400.dg(n_7402) + (dt_7403 / (T_7404 as f64))));
        i_7407 = ((1.0 - t_7406) / (1.0 - w_7400.dg(n_7402)));
        z_7405 = 0;;
        'l1: while (z_7405 < L_7401.len()) {
            { let t0 = L_7401.get(z_7405); let t1 = w_7400.dg(t0); let t2 = (t1 * i_7407); w_7400.ds(t0, t2);  };
            z_7405 = z_7405 + 1;
        }
        w_7400.ds(n_7402, t_7406);;
    }

    fn f_ease__1127_1(&self, w_7400: &Ta<f64>, L_7401: [f64; 3], n_7402: i64, dt_7403: f64, T_7404: i64) {
        let mut z_7405: i64 = 0;
        let mut t_7406: f64 = f64::NAN;
        let mut i_7407: f64 = f64::NAN;
        if (w_7400.get(n_7402) >= 1.0) {
            return;
        }
        t_7406 = m::min(1.0, (w_7400.get(n_7402) + (dt_7403 / (T_7404 as f64))));
        i_7407 = ((1.0 - t_7406) / (1.0 - w_7400.get(n_7402)));
        z_7405 = 0;;
        'l1: while (z_7405 < 3) {
            { let t0 = vg(&L_7401, z_7405); let t1 = w_7400.getf(t0); let t2 = (t1 * i_7407); w_7400.setf(t0, t2);  };
            z_7405 = z_7405 + 1;
        }
        w_7400.set(n_7402, t_7406);;
    }

    fn f_sums_1133(&self, s_7418: &R<S6>) {
        let mut i_7419: i64 = 0;
        let mut j_7420: i64 = 0;
        let mut v_7421: f64 = f64::NAN;
        i_7419 = 0;;
        'l1: while (i_7419 < self.g_KEYS_7132.len()) {
            v_7421 = 1e-12;;
            j_7420 = 0;;
            'l2: while (j_7420 < 12) {
                v_7421 = (v_7421 + (self.g_NV_7167.at(j_7420).get(i_7419) * s_7418.wt_.r().dg(self.g_WX_7127.get(j_7420))));;
                j_7420 = j_7420 + 1;
            }
            self.g_P_7160.ds(self.g_KEYS_7132.get(i_7419), v_7421);;
            i_7419 = i_7419 + 1;
        }
    }

    fn f_ground_1134(&self, s_7422: &R<S6>, sc_7423: Sym, dt_7424: f64) {
        let mut i_7425: i64 = 0;
        let mut q_7426: Sym = Sym(0);
        let mut v_7427: f64 = f64::NAN;
        let mut t_7428: f64 = f64::NAN;
        i_7425 = 0;;
        'l1: while (i_7425 < self.g_UPS_7166.len()) {
            q_7426 = self.g_UPS_7166.get(i_7425);;
            v_7427 = s_7422.g_.r().get((q_7426.0 as f64));;
            t_7428 = { let t0 = self.g_NUM_7131.dg(sc_7423).dg(q_7426); if tr(t0) { t0 } else { 0.0 } };;
            if ((s_7422.ka_.get() > 4.0) || ((v_7427 > t_7428) && (s_7422.ka_.get() > 2.0))) {
                v_7427 = (if (v_7427 < t_7428) { m::min(t_7428, (v_7427 + (dt_7424 / self.g_UP_7164.dg(q_7426)))) } else { m::max(t_7428, (v_7427 - (dt_7424 / self.g_UP_7164.dg(q_7426)))) });;
            }
            { let t1 = s_7422.g_.get(); let t2 = q_7426; let t3 = { let t4 = q_7426; let t5 = v_7427; self.g_P_7160.ds(t4, t5); t5 }; t1.set((t2.0 as f64), t3); };
            i_7425 = i_7425 + 1;
        }
    }

    fn f_mixset_1135(&self, s_7429: &R<S6>, T_7430: &R<S26>, n_7431: i64) -> Arr<Arr<Arr<f64>>> {
        let mut i_7432: i64 = 0;
        let mut j_7433: i64 = 0;
        let mut z_7434: i64 = 0;
        let mut t_7435: f64 = f64::NAN;
        let mut a_7436: Arr<f64> = <Arr<f64>>::u();
        let mut b_7437: [f64; 3] = <[f64; 3]>::u();
        let mut o_7438: Arr<Arr<Arr<f64>>> = <Arr<Arr<Arr<f64>>>>::u();
        o_7438 = Arr::<Arr<Arr<f64>>>::of(vec![<Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u()]);
        i_7432 = 0;;
        'l1: while (i_7432 < 3) {
            'c1: {
                if (s_7429.hw_.r().get(i_7432) < 0.001) {
                    break 'c1;
                }
                o_7438.set(i_7432, Arr::<Arr<f64>>::of(vec![]));;
                j_7433 = 0;;
                'l2: while (j_7433 < n_7431) {
                    a_7436 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);;
                    let _ = o_7438.at(i_7432).push(a_7436.clone());
                    z_7434 = 0;;
                    'l3: while (z_7434 < 12) {
                        t_7435 = s_7429.wt_.r().dg(self.g_WX_7127.get(z_7434));;
                        if (t_7435 > 0.001) {
                            b_7437 = (T_7430.dg(self.g_WX_7127.get(z_7434))).at(i_7432).get(j_7433);;
                            {  let t0 = a_7436.get(0); let t1 = (t0 + (b_7437[0] * t_7435)); a_7436.set(0, t1);  };
                            {  let t2 = a_7436.get(1); let t3 = (t2 + (b_7437[1] * t_7435)); a_7436.set(1, t3);  };
                            {  let t4 = a_7436.get(2); let t5 = (t4 + (b_7437[2] * t_7435)); a_7436.set(2, t5);  };
                        }
                        z_7434 = z_7434 + 1;
                    }
                    j_7433 = j_7433 + 1;
                }
            }
            i_7432 = i_7432 + 1;
        }
        return o_7438.clone();
    }

    fn f_hues_1136(&self, s_7439: &R<S6>) {
        let mut i_7440: i64 = 0;
        let mut j_7441: i64 = 0;
        let mut t_7442: i64 = 0;
        self.g_SK_7161.set(self.f_mixset_1135(&s_7439, &self.g_LT_7133, 8));;
        self.g_CUR_7162.set(Arr::<Arr<f64>>::of(vec![]));;
        j_7441 = 0;;
        'l1: while (j_7441 < 8) {
            let _ = self.g_CUR_7162.r().push(Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]));
            i_7440 = 0;;
            'l2: while (i_7440 < 3) {
                if (self.g_SK_7161.r().get(i_7440)).some() {
                    t_7442 = 0;;
                    'l3: while (t_7442 < 3) {
                        { let t0 = (self.g_CUR_7162.r().get(j_7441)); let t1 = t_7442; let t2 = t0.get(t1); let t3 = (t2 + (self.g_SK_7161.r().at(i_7440).at(j_7441).get(t_7442) * s_7439.hw_.r().get(i_7440))); t0.set(t1, t3);  };
                        t_7442 = t_7442 + 1;
                    }
                }
                i_7440 = i_7440 + 1;
            }
            j_7441 = j_7441 + 1;
        }
    }

    fn f_state_1137(&self, k_7443: &R<S9>, s_7444: &R<S6>, o_7445: &R<S0>) -> Sym {
        let mut sc_7446: Sym = Sym(0);
        let mut n_7447: i64 = 0;
        let mut dt_7448: f64 = f64::NAN;
        s_7444.T_.set(k_7443.t_.get());;
        sc_7446 = (if (o_7445.page_.get().some() && (self.g_NUM_7131.dg(o_7445.page_.get())).some()) { o_7445.page_.get() } else { (if (o_7445.wx_.get() == Sym(134)) { Sym(134) } else { (if (o_7445.wx_.get() == Sym(132)) { Sym(132) } else { (if (o_7445.wx_.get() == Sym(131)) { Sym(131) } else { (if (o_7445.wx_.get() == Sym(130)) { Sym(130) } else { (if (o_7445.wind_.get() > 22.0) { Sym(135) } else { Sym(133) }) }) }) }) }) });
        n_7447 = (if (o_7445.tod_.get() == Sym(136)) { 2 } else { (if (o_7445.tod_.get() == Sym(137)) { 1 } else { 0 }) });
        dt_7448 = k_7443.dt_.get();
        if !s_7444.wt_.get().some() {
            self.f_setup_1129(&s_7444, sc_7446, n_7447);
        }
        if (s_7444.sc_.get() != sc_7446) {
            self.f_turned_1132(&s_7444, sc_7446);
        }
        if (s_7444.hr_.get() != (n_7447 as f64)) {
            s_7444.hr_.set((n_7447 as f64));;
            s_7444.kh_.set(1e-9);;
        }
        {  let t0 = s_7444.ka_.get(); let t1 = (t0 + dt_7448); s_7444.ka_.set(t1);  };
        {  let t2 = s_7444.kh_.get(); let t3 = (t2 + dt_7448); s_7444.kh_.set(t3);  };
        self.f_ease__1127_0(&s_7444.wt_.get(), &self.g_WX_7127, sc_7446, dt_7448, 10);
        self.f_ease__1127_1(&s_7444.hw_.get(), self.g_HRS_7165, n_7447, dt_7448, 12);
        self.g_HWT_7163.set(s_7444.hw_.get());;
        self.f_sums_1133(&s_7444);
        self.f_ground_1134(&s_7444, sc_7446, dt_7448);
        {  let t4 = s_7444.gt_.get(); let t5 = (t4 + (dt_7448 / (6.5 - (2.0 * m::min(1.0, self.g_P_7160.d[5].get()))))); s_7444.gt_.set(t5);  };
        {  let t6 = s_7444.wp_.get(); let t7 = (t6 + (dt_7448 * (2.2 + (6.0 * self.g_P_7160.d[5].get())))); s_7444.wp_.set(t7);  };
        {  let t8 = s_7444.rp_.get(); let t9 = (t8 + (dt_7448 * (13.0 + (22.0 * m::max(0.0, (self.g_P_7160.d[0].get() - 0.4)))))); s_7444.rp_.set(t9);  };
        {  let t10 = s_7444.cy_.get(); let t11 = (t10 + (dt_7448 * (5.5 + (5.0 * self.g_P_7160.d[5].get())))); s_7444.cy_.set(t11);  };
        {  let t12 = s_7444.dd_.get(); let t13 = (t12 + (dt_7448 * (1.2 + (8.0 * self.g_P_7160.d[5].get())))); s_7444.dd_.set(t13);  };
        {  let t14 = s_7444.bd_.get(); let t15 = (t14 + (dt_7448 * (0.42 + (0.9 * self.g_P_7160.d[5].get())))); s_7444.bd_.set(t15);  };
        self.f_hues_1136(&s_7444);
        self.g_P_7160.d[29].set((1.0 - s_7444.hw_.r().get(0)));;
        {  let t16 = m::max(self.f_clamp_2_0(((self.g_P_7160.d[21].get() - 0.3) * 1.5), 0, 1), (self.g_P_7160.d[23].get() * 0.7)); self.g_P_7160.d[28].set(t16); };
        return sc_7446;
    }

    fn f_m1_619_0(&self, v_4060: f64, n_4061: i64) -> f64 {
        let mut v_2_9552: f64 = f64::NAN;
        v_2_9552 = (v_4060 % (n_4061 as f64));;
        return (if (v_2_9552 < 0.0) { (v_2_9552 + (n_4061 as f64)) } else { v_2_9552 });
    }

    fn f_m1_619_1(&self, v_4060: f64, n_4061: f64) -> f64 {
        let mut v_2_9552: f64 = f64::NAN;
        v_2_9552 = (v_4060 % n_4061);;
        return (if (v_2_9552 < 0.0) { (v_2_9552 + n_4061) } else { v_2_9552 });
    }

    fn f_events_1220(&self, k_8158: &R<S9>, s_8159: &R<S6>) {
        let mut e_8160: f64 = f64::NAN;
        let mut dt_8161: f64 = f64::NAN;
        e_8160 = s_8159.et_.get();
        dt_8161 = k_8158.dt_.get();
        {  let t0 = self.f_m1_619_0((e_8160 + dt_8161), 56); s_8159.et_.set(t0); };
        if (((e_8160 < 6.0) && (s_8159.et_.get() >= 6.0)) && (s_8159.cal_.get() < 0.0)) {
            s_8159.cal_.set(1e-9);;
        }
        if (((e_8160 < 26.0) && (s_8159.et_.get() >= 26.0)) && (s_8159.roll_.get() < 0.0)) {
            s_8159.roll_.set(1e-9);;
        }
        if ((((e_8160 < 41.0) && (s_8159.et_.get() >= 41.0)) && (s_8159.seal_.get() < 0.0)) && tr(self.g_CALM_7265.dg(s_8159.sc_.get()))) {
            s_8159.seal_.set(1e-9);;
        }
        if (s_8159.cal_.get() >= 0.0) {
            {  let t1 = s_8159.cal_.get(); let t2 = (t1 + dt_8161); s_8159.cal_.set(t2);  };
            if (s_8159.cal_.get() > 34.0) {
                s_8159.cal_.set(-1.0);;
            }
        }
        if (s_8159.roll_.get() >= 0.0) {
            {  let t3 = s_8159.roll_.get(); let t4 = (t3 + dt_8161); s_8159.roll_.set(t4);  };
            if (s_8159.roll_.get() > 9.0) {
                s_8159.roll_.set(-1.0);;
                {  let t5 = self.f_m1_619_1((s_8159.ra_.get() + 3.141592653589793), 6.283185307179586); s_8159.ra_.set(t5); };
            }
        }
        if (s_8159.seal_.get() >= 0.0) {
            {  let t6 = s_8159.seal_.get(); let t7 = (t6 + dt_8161); s_8159.seal_.set(t7);  };
            if (s_8159.seal_.get() > 8.2) {
                s_8159.seal_.set(-1.0);;
            }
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

    fn f_make_595(&self, c_3777: &R<S28>) -> R<S15> {
        let mut f_3778: R<S15> = <R<S15>>::u();
        f_3778 = R::new(S15 { t_: Cell::new((-(1e-9))), on_: Cell::new(0.0), flash_: Cell::new(1e-9), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), kind_: Cell::new(-1.0), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), nb_: Cell::new(0.0), tb_: Cell::new(2.6), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), m_: JC::new(<R<S29>>::u()), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), row_: Cell::new(0.0), fresh_: Cell::new(1.0), sl_: Cell::new(1e-9), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), X_: Cell::new(1e-9), bs_: Cell::new(0.0), last_: Cell::new(0.5), px_: Cell::new(64.01), py_: Cell::new(12.01), fx_: Cell::new(64.01), pn_: Cell::new(0.0), bx_: Cell::new(64.0), fy_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), by_: Cell::new(30.0), pt_: Cell::new(0.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), c_: JC::new(Ta::<f64>::new(33.0)), q_: Cell::new([0.0, 0.0, 0.0]) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(142)) { 1.0 } else { (if (c_3777.size_.get() == Sym(141)) { 0.66 } else { (if (c_3777.size_.get() == Sym(143)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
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
        let mut i_2_9378: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_9378 = (K_3783 - 1);;
        'l2: while (i_2_9378 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_9378) * ((i_2_9378 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_9378);;
            o_3795.set(i_2_9378, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_9378 = i_2_9378 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(144) } };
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
        let mut j_2_9362: i64 = 0;
        let mut f_2_9363: f64 = f64::NAN;
        let mut g_2_9364: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_9363 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_9364 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9362 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_9363)) + (l_g_NZ_3703.get((a_3745 + j_2_9362)) * f_2_9363)) * (1.0 - g_2_9364)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_9363)) + (l_g_NZ_3703.get((b_3746 + j_2_9362)) * f_2_9363)) * g_2_9364));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S15>) {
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
        let mut m_3824: R<S29> = <R<S29>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_9381: i64 = 0;
        let mut y_3_9382: i64 = 0;
        let mut y_4_9383: i64 = 0;
        let mut y_5_9384: i64 = 0;
        let mut y_6_9385: i64 = 0;
        let mut x_3_9387: i64 = 0;
        let mut x_4_9388: i64 = 0;
        let mut x_5_9389: i64 = 0;
        let mut d_3_9391: f64 = f64::NAN;
        let mut c_3_9393: i64 = 0;
        let mut c_4_9394: i64 = 0;
        let mut c_5_9395: i64 = 0;
        let mut b_3_9397: f64 = f64::NAN;
        let mut a_3_9399: f64 = f64::NAN;
        let mut a_4_9400: f64 = f64::NAN;
        let mut i_3_9402: i64 = 0;
        let mut i_4_9403: i64 = 0;
        let mut i_5_9404: i64 = 0;
        let mut p_3_9406: i64 = 0;
        let mut p_4_9407: f64 = f64::NAN;
        let mut j_3_9409: i64 = 0;
        let mut j_4_9410: i64 = 0;
        let mut q_3_9412: i64 = 0;
        let mut q_4_9413: f64 = f64::NAN;
        let mut g_3_9415: i64 = 0;
        let mut g_4_9416: f64 = f64::NAN;
        let mut g_5_9417: f64 = f64::NAN;
        let mut g_6_9418: f64 = f64::NAN;
        let mut g_7_9419: f64 = f64::NAN;
        let mut g_8_9420: f64 = f64::NAN;
        let mut e_3_9422: f64 = f64::NAN;
        let mut e_4_9423: R<S30> = <R<S30>>::u();
        let mut hi_3_9426: f64 = f64::NAN;
        let mut lo_3_9428: f64 = f64::NAN;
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
                g_3_9415 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_9415, (a_3813 / d_3816));;
                    H_3822.set(g_3_9415, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_9415, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_9422 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_9422 > 1.01) {
            i_3_9402 = 0;;
            'l5: while (i_3_9402 < A_3821.len()) {
                { let t0 = i_3_9402; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_9402) - 0.45) * e_3_9422)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_9402; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_9402) - 0.4) * e_3_9422)), 0, 1); U_3823.set(t2, t3); };
                i_3_9402 = i_3_9402 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S29 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S30>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_9387 = 0;;
        'l6: while (x_3_9387 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_9387; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_9387; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_9381 = 0;;
            'l7: while (y_2_9381 < h_3806) {
                if (A_3821.get(((((y_2_9381 + 1) * s_3807) + x_3_9387) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_9387) < 0) {
                        m_3824.ty_.r().seti(x_3_9387, y_2_9381);;
                    }
                    m_3824.by_.r().seti(x_3_9387, y_2_9381);;
                }
                y_2_9381 = y_2_9381 + 1;
            }
            x_3_9387 = x_3_9387 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S30>>::of(vec![]));;
        i_4_9403 = 0;;
        'l8: while (i_4_9403 < 2) {
            c_3_9393 = 0;; y_3_9382 = 1;;
            'l9: while (y_3_9382 <= h_3806) {
                if (A_3821.get(((y_3_9382 * s_3807) + (if (i_4_9403 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_9393 = c_3_9393 + 1;
                }
                y_3_9382 = y_3_9382 + 1;
            }
            q_3_9412 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_9403; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_9393 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_9393 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_9423 = R::new(S30 { p_: JC::new(Ta::<i32>::new(((q_3_9412 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_9412 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_9412 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_9412 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_9423.clone());
            d_3_9391 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_9403 * 40) as f64));;
            x_4_9388 = 0;;
            'l10: while (x_4_9388 < q_3_9412) {
                u_3802 = (((x_4_9388 as f64) + 0.5) / (q_3_9412 as f64));;
                j_3_9409 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_9388 as f64) * 1.35)))));;
                if (i_4_9403 != 0) {
                    j_3_9409 = ((w_3805 - 1) - j_3_9409);;
                }
                g_4_9416 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_9399 = self.f_cl_590_1((m::pow(g_4_9416, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_9388 as f64) * 0.17) / sx_3803) + d_3_9391), 3.0) * 2.0) + self.f_nz_591(((((x_4_9388 as f64) * 0.45) / sx_3803) + d_3_9391), 9.0))))), 0.05, 1);;
                a_4_9400 = (1.0 - ((1.0 - a_3_9399) * m::min(1.0, ((x_4_9388 as f64) / 3.0))));;
                b_3_9397 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_9388 as f64) * 0.09) / sx_3803) + d_3_9391), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_9383 = (h_3806 - 1);;
                'l11: while (y_4_9383 >= 0) {
                    if (A_3821.get(((((y_4_9383 + 1) * s_3807) + j_3_9409) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_9383 as f64);;
                        }
                        lo_3826 = (y_4_9383 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_9383 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_9383 = y_4_9383 - 1;
                }
                if ((x_4_9388 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_9388 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_9423.m_.r().set(x_4_9388, (0.85 * m::min(1.0, (((x_4_9388 + 1) as f64) / 4.0))));;
                y_5_9384 = 0;;
                'l12: while (y_5_9384 < h_3806) {
                    'c12: {
                        g_5_9417 = (b_3_9397 + ((((y_5_9384 as f64) + 0.5) - b_3_9397) / (if ((y_5_9384 as f64) < b_3_9397) { a_4_9400 } else { (0.2 + (0.8 * a_4_9400)) })));;
                        p_3_9406 = i64f(m::floor(g_5_9417));;
                        if (((p_3_9406 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_9406 > (-5))) {
                            p_3_9406 = 0;;
                        }
                        c_4_9394 = ((y_5_9384 * q_3_9412) + x_4_9388);;
                        if ((p_3_9406 < 0) || (p_3_9406 >= h_3806)) {
                            e_4_9423.k_.r().seti(c_4_9394, 0);;
                            break 'c12;
                        }
                        e_4_9423.p_.r().seti(c_4_9394, ((p_3_9406 * w_3805) + j_3_9409));;
                        g_6_9418 = ((0.5 + (self.f_nz_591((((((x_4_9388 as f64) * 0.1) / sx_3803) + ((y_5_9384 as f64) * 0.05)) + d_3_9391), ((((y_5_9384 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_9388 as f64) * 0.31) / sx_3803) + d_3_9391), ((((y_5_9384 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_9423.k_.get(); let t15 = c_4_9394; let t16 = self.f_cl_590_0((((g_6_9418 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_9406 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_9423.k_.get(); let t18 = c_4_9394; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_9388 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_9419 = self.f_cl_590_0((((p_3_9406 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_9423.v_.get(); let t22 = c_4_9394; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_9419)) + (0.4 * self.f_nz_591(((((x_4_9388 as f64) * 0.13) / sx_3803) + d_3_9391), ((((y_5_9384 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_9403 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_9384 = y_5_9384 + 1;
                }
                x_4_9388 = x_4_9388 + 1;
            }
            i_4_9403 = i_4_9403 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_9404 = 0;;
        'l13: while (i_5_9404 < 2) {
            if !tr(m_3824.L_.r().get(i_5_9404)) {
                y_6_9385 = 0;;
                'l14: while (y_6_9385 < h_3806) {
                    'c14: {
                        x_5_9389 = 0;;
                        'l15: while ((x_5_9389 < w_3805) && (A_3821.get((((y_6_9385 + 1) * s_3807) + (if (i_5_9404 != 0) { (w_3805 - x_5_9389) } else { (x_5_9389 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_9385 * w_3805) + (if (i_5_9404 != 0) { ((w_3805 - 1) - x_5_9389) } else { x_5_9389 })), 1);;
                            x_5_9389 = x_5_9389 + 1;
                        }
                        if (x_5_9389 >= w_3805) {
                            break 'c14;
                        }
                        j_4_9410 = 0;;
                        'l16: while ((j_4_9410 < 26) && ((x_5_9389 + j_4_9410) < w_3805)) {
                            c_5_9395 = (if (i_5_9404 != 0) { (((w_3805 - 1) - x_5_9389) - j_4_9410) } else { (x_5_9389 + j_4_9410) });;
                            g_8_9420 = ((0.45 + (self.f_nz_591(((((c_5_9395 as f64) * 0.09) / sx_3803) + ((i_5_9404 * 40) as f64)), ((((y_6_9385 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_9395 as f64) * 0.3) / sx_3803), ((((y_6_9385 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_9385 * w_3805) + c_5_9395); let t26 = m::max(m_3824.F_.r().get(((y_6_9385 * w_3805) + c_5_9395)), (1.0 - self.f_cl_590_0((((j_4_9410 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_9420, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_9385 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_9395 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_9385 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_9410 = j_4_9410 + 1;
                        }
                    }
                    y_6_9385 = y_6_9385 + 1;
                }
            }
            i_5_9404 = i_5_9404 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_9407 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_9413 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_9407) + (((v3_3801 - 0.5) * q_4_9413) * 0.4)));;
        lo_3_9428 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_9426 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_9428 = { let a_ = f_3796.rest_.get(); hi_3_9426 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_9428, hi_3_9426))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S15>, w_3831: f64, t_3832: f64) -> R<S15> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S29> = <R<S29>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_9429: f64 = f64::NAN;
        let mut p_2_9430: i64 = 0;
        let mut p_3_9431: f64 = f64::NAN;
        let mut p_4_9432: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_9433: i64 = 0;
        let mut a_3_9434: f64 = f64::NAN;
        let mut u_2_9435: f64 = f64::NAN;
        let mut u_3_9436: f64 = f64::NAN;
        let mut u_4_9437: f64 = f64::NAN;
        let mut i_3_9439: i64 = 0;
        let mut k_3_9441: f64 = f64::NAN;
        let mut k_4_9442: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_9429 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_9429 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_9429) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_9429);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_9429);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_9429 < 0.004)) {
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
        if ((w_2_9429 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_9429 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_9433 = 0;;
            'l1: while (a_2_9433 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_9433 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_9430 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_9430 > 0) && ((p_2_9430 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_9430) - m_3838.ty_.r().geti(p_2_9430)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_9433 = a_2_9433 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_9431 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_9431) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_9431) as f64)) + (((m_3838.by_.r().getif(p_3_9431) - m_3838.ty_.r().getif(p_3_9431)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_9434 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_9432 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_9432 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_9439 = 0;;
            'l2: while (i_3_9439 < p_4_9432.len()) {
                'c2: {
                    u_2_9435 = (f_3830.ub_.get() - p_4_9432.at(i_3_9439)[0]);;
                    if (u_2_9435 < 0.0) {
                        break 'c2;
                    }
                    u_3_9436 = ((if (u_2_9435 < 0.07) { (u_2_9435 / 0.07) } else { m::exp(((-(u_2_9435 - 0.07)) * 4.2)) }) * p_4_9432.at(i_3_9439)[1]);;
                    if (u_3_9436 >= a_3_9434) {
                        a_3_9434 = u_3_9436;;
                        {  let t16 = ((if (((i_3_9439 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_9439) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_9439 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_9439 = i_3_9439 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_9437 = ((f_3830.ub_.get() - p_4_9432.at(1)[0]) - 0.03);;
                k_3_9441 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_9437 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_9437 < k_3_9441) { 1.0 } else { m::exp(((-(u_4_9437 - k_3_9441)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_9442 = (self.f_cl_590_0(((w_2_9429 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_9434 < 0.02) { 1e-9 } else { (a_3_9434 * k_4_9442) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_9442)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__1142(&self, k_7477: &R<S9>, s_7478: &R<S6>) {
        let mut f_7479: R<S15> = <R<S15>>::u();
        f_7479 = { let t0 = s_7478.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S28 { id_: Cell::new(Sym(140)), x0_: Cell::new(43.0), x1_: Cell::new(115.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(36.0), top_: Cell::new(8.0), base_: Cell::new(18.0), ground_: Cell::new(30.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([50.0, 100.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(141)) })); s_7478.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_7479, self.f_smooth01_150_2(s_7478.wt_.r().d[0].get(), 0, 0.45), k_7477.t_.get());
    }

    fn f_flash_1155(&self, k_7542: &R<S9>, s_7543: &R<S6>) -> R<S10> {
        let mut f_7544: R<S15> = <R<S15>>::u();
        f_7544 = s_7543.sfr_.get();
        return R::new(S10 { a_: Cell::new((if tr(f_7544.on_.get()) { f_7544.flash_.get() } else { 0.0 })), n_: Cell::new(((i32f(f_7544.nb_.get()) | i32i(0)) as f64)), x_: Cell::new({ let t0 = f_7544.fx_.get(); if tr(t0) { t0 } else { 64.0 } }), y_: Cell::new({ let t1 = f_7544.fy_.get(); if tr(t1) { t1 } else { 10.0 } }) });
    }

    fn f_skyRows_1141(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_7468: i64 = 0;
        let mut x_7469: i64 = 0;
        let mut i_7470: i64 = 0;
        let mut f_7471: f64 = f64::NAN;
        let mut A_7472: Arr<f64> = <Arr<f64>>::u();
        let mut B_7473: Arr<f64> = <Arr<f64>>::u();
        let mut r_7474: f64 = f64::NAN;
        let mut g_7475: f64 = f64::NAN;
        let mut b_7476: f64 = f64::NAN;
        let mut i_2_10628: i64 = 0;
        i_7470 = 0;
        y_7468 = 8;;
        'l1: while (y_7468 < 36) {
            f_7471 = (m::min(2.0, (((i64f(m::floor((((self.f_clamp_2_3((y_7468 - 8), 0, 25) as f64) / 26.0) * 10.0))) as f64) / 9.0) * 2.0)) + 1e-9);;
            if (f_7471 < 1.0) {
                A_7472 = self.g_CUR_7162.r().get(0);;
                B_7473 = self.g_CUR_7162.r().get(1);;
            } else {
                A_7472 = self.g_CUR_7162.r().get(1);;
                B_7473 = self.g_CUR_7162.r().get(2);;
                f_7471 = (f_7471 - 1.0);;
            }
            r_7474 = (A_7472.get(0) + ((B_7473.get(0) - A_7472.get(0)) * f_7471));;
            g_7475 = (A_7472.get(1) + ((B_7473.get(1) - A_7472.get(1)) * f_7471));;
            b_7476 = (A_7472.get(2) + ((B_7473.get(2) - A_7472.get(2)) * f_7471));;
            x_7469 = 43;; i_2_10628 = (((y_7468 * 128) + 43) * 3);;
            'l2: while (x_7469 < 115) {
                l_g_fb_5.set(i_2_10628, r_7474);;
                l_g_fb_5.set((i_2_10628 + 1), g_7475);;
                l_g_fb_5.set((i_2_10628 + 2), b_7476);;
                x_7469 = x_7469 + 1; i_2_10628 = (i_2_10628 + 3);;
            }
            y_7468 = y_7468 + 1;
        }
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8224: i64 = 0;
        let mut y_2_8225: i64 = 0;
        let mut c_2_8226: Arr<f64> = <Arr<f64>>::u();
        x_2_8224 = x_367;;
        y_2_8225 = y_368;;
        if (((((x_2_8224 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8224 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8225 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8225 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8226 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8225 * 128) + x_2_8224) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8226.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8226.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8226.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8226.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8226.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8226.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_starry_1143(&self, sa_7480: f64) {
        let mut i_7481: i64 = 0;
        let mut x_7482: i64 = 0;
        let mut y_7483: i64 = 0;
        i_7481 = 0;;
        'l1: while (i_7481 < 34) {
            x_7482 = i64f(m::floor((46.0 + (self.f_hsh_615_0((((i_7481 as f64) * 3.3) + 2.0)) * 66.0))));;
            y_7483 = i64f(m::floor((11.0 + (self.f_hsh_615_0((((i_7481 as f64) * 8.1) + 4.0)) * 15.0))));;
            self.f_px_20_0(x_7482, y_7483, &(if ((i_7481 % 5) != 0) { Arr::of(vec![208.0, 232.0, 255.0]) } else { Arr::of(vec![255.0, 232.0, 208.0]) }), ((sa_7480 * (0.4 + (0.5 * self.f_hsh_615_0(((i_7481 as f64) * 1.9))))) * (if ((x_7482 < 62) && (y_7483 < 18)) { 0.55 } else { 1.0 })));
            i_7481 = i_7481 + 1;
        }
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
        let mut col_2_9648: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9648 = self.f_C_1(&col_4314);;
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
                    self.f_bl3_618_0((((y_4317 * 128) + x_4316) * 3), &col_2_9648, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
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
        let mut col_2_9648: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9648 = self.f_C_1(&col_4314);;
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
                    self.f_bl3_618_0((((y_4317 * 128) + x_4316) * 3), &col_2_9648, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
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

    fn f_heaven_1144(&self, k_7484: &R<S9>, s_7485: &R<S6>) {
        let mut a_7486: f64 = f64::NAN;
        let mut w_7487: Ta<f64> = <Ta<f64>>::u();
        let mut su_7488: f64 = f64::NAN;
        let mut open_7489: f64 = f64::NAN;
        let mut sa_7490: f64 = f64::NAN;
        let mut sy_7491: f64 = f64::NAN;
        let mut my_7492: f64 = f64::NAN;
        let mut a_3_10639: f64 = f64::NAN;
        w_7487 = s_7485.hw_.get();
        su_7488 = self.g_P_7160.d[6].get();
        self.f_skyRows_1141();
        open_7489 = self.f_clamp_2_0((((((1.0 - (self.g_P_7160.d[10].get() * 1.3)) - self.g_P_7160.d[11].get()) - self.g_P_7160.d[13].get()) - self.g_P_7160.d[12].get()) - (self.g_P_7160.d[16].get() * 0.4)), 0, 1);;
        sa_7490 = (open_7489 * self.f_smooth01_150_3(w_7487.get(2), 0.5, 1));;
        if (sa_7490 > 0.02) {
            self.f_starry_1143(sa_7490);
        }
        sy_7491 = ((32.0 - (44.0 * w_7487.get(0))) + (22.0 * w_7487.get(2)));
        my_7492 = (18.0 + (24.0 * (1.0 - self.f_smooth01_150_2(w_7487.get(2), 0, 0.9))));
        if (w_7487.get(1) > 0.02) {
            self.f_puff_659_0(84, (32 - 2), 40, &self.g_SK_7161.r().at(1).get(4), ((0.62 * w_7487.get(1)) * (0.15 + (0.85 * su_7488))));
            if (su_7488 > 0.4) {
                a_7486 = (m::min(1.0, (w_7487.get(1) * 12.0)) * self.f_smooth01_150_1(su_7488, 0.4, 0.8));;
                self.f_puff_659_1(84, sy_7491, 13, &Arr::of(vec![255.0, 244.0, 200.0]), (0.7 * a_7486));
                self.f_disc_27(84, i64f(m::round(sy_7491)), 3, &Arr::of(vec![255.0, 248.0, 220.0]), a_7486);
            }
        }
        if ((w_7487.get(2) > 0.02) && (self.g_P_7160.d[7].get() > 0.4)) {
            a_3_10639 = (self.f_smooth01_150_1(self.g_P_7160.d[7].get(), 0.4, 0.7) * self.f_smooth01_150_1(w_7487.get(2), 0.1, 0.5));;
            self.f_puff_659_1(93, my_7492, 15, &self.g_SK_7161.r().at(2).get(4), (0.45 * a_3_10639));
            self.f_disc_27(93, i64f(m::round(my_7492)), 3, &Arr::of(vec![244.0, 246.0, 234.0]), a_3_10639);
            self.f_px_20_0((93 - 1), (i64f(m::round(my_7492)) - 1), &Arr::of(vec![208.0, 214.0, 220.0]), a_3_10639);
            self.f_px_20_0((93 + 1), (i64f(m::round(my_7492)) + 1), &Arr::of(vec![216.0, 220.0, 228.0]), a_3_10639);
        }
    }

    fn f_sm__1110_0(&self, N_7297: &Ta<f32>, x_7298: f64, y_7299: i64) -> f64 {
        let mut xi_7300: i64 = 0;
        let mut yi_7301: i64 = 0;
        let mut u_7302: f64 = f64::NAN;
        let mut v_7303: i64 = 0;
        let mut a_7304: i64 = 0;
        let mut b_7305: i64 = 0;
        let mut z_7306: i64 = 0;
        xi_7300 = i64f(m::floor(x_7298));
        yi_7301 = y_7299;
        u_7302 = (x_7298 - (xi_7300 as f64));
        v_7303 = (y_7299 - yi_7301);
        a_7304 = i32i(i32i((i32i(yi_7301) & i32i(63))) << (8 & 31));
        b_7305 = i32i(i32i((i32i((yi_7301 + 1)) & i32i(63))) << (8 & 31));
        z_7306 = (i32i((xi_7300 + 1)) & i32i(255));
        xi_7300 = (i32i(xi_7300) & i32i(255));;
        return ((((N_7297.get((a_7304 + xi_7300)) * (1.0 - u_7302)) + (N_7297.get((a_7304 + z_7306)) * u_7302)) * ((1 - v_7303) as f64)) + (((N_7297.get((b_7305 + xi_7300)) * (1.0 - u_7302)) + (N_7297.get((b_7305 + z_7306)) * u_7302)) * (v_7303 as f64)));
    }

    fn f_bl3_618_1(&self, j_4057: i64, c_4058: [f64; 3], a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_4058[0] - (l_g_fb_5.geti(j_4057) as f64)) * a_4059)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_4057 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_4058[1] - (l_g_fb_5.geti((j_4057 + 1)) as f64)) * a_4059)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_4057 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_4058[2] - (l_g_fb_5.geti((j_4057 + 2)) as f64)) * a_4059)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_aurora_1145(&self, k_7493: &R<S9>, s_7494: &R<S6>) {
        let l_g_AUR_7184 = self.g_AUR_7184.sl();
        let mut a_7495: f64 = f64::NAN;
        let mut n_7496: i64 = 0;
        let mut x_7497: i64 = 0;
        let mut y_7498: i64 = 0;
        let mut h_7499: f64 = f64::NAN;
        let mut b_7500: f64 = f64::NAN;
        let mut v_7501: f64 = f64::NAN;
        let mut t_7502: f64 = f64::NAN;
        let mut u_7503: f64 = f64::NAN;
        let mut c_7504: [f64; 3] = <[f64; 3]>::u();
        let mut wi_7505: i64 = 0;
        let mut len_7506: f64 = f64::NAN;
        let mut b_2_10646: f64 = f64::NAN;
        a_7495 = ((self.g_P_7160.d[8].get() * self.f_smooth01_150_3(s_7494.hw_.r().get(2), 0.35, 1)) * self.f_clamp_2_0(((((1.0 - self.g_P_7160.d[10].get()) - self.g_P_7160.d[11].get()) - self.g_P_7160.d[13].get()) - self.g_P_7160.d[12].get()), 0, 1));
        t_7502 = (k_7493.t_.get() * (0.5 + (0.7 * s_7494.wt_.r().d[1].get())));
        wi_7505 = (if (s_7494.wt_.r().d[1].get() > 0.5) { 1 } else { 0 });
        let _ = self.g_AUR_7184.fill(0.0, f64::NAN, f64::NAN);
        if (a_7495 < 0.01) {
            return;
        }
        n_7496 = 0;;
        'l1: while (n_7496 < 2) {
            x_7497 = 44;;
            'l2: while (x_7497 < 114) {
                'c2: {
                    h_7499 = ((((if (n_7496 != 0) { 20 } else { 27 }) as f64) + (3.4 * m::sin(((((x_7497 as f64) * 0.055) + (t_7502 * 0.16)) + ((n_7496 as f64) * 2.4))))) + (1.8 * m::sin(((((x_7497 as f64) * 0.13) - (t_7502 * 0.23)) + (n_7496 as f64)))));;
                    u_7503 = self.f_smooth01_150_1(self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), ((((x_7497 as f64) * 1.3) + ((n_7496 * 90) as f64)) + (t_7502 * 1.6)), (9 + (n_7496 * 20))), 0.3, 0.72);;
                    v_7501 = (((u_7503 * (0.55 + (0.45 * self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), (((x_7497 * 9) as f64) + (t_7502 * 5.0)), (40 + (n_7496 * 9)))))) * (if (n_7496 != 0) { 0.6 } else { 1.0 })) * (if (x_7497 < 60) { 0.62 } else { 1.0 }));;
                    l_g_AUR_7184.set(x_7497, m::max(l_g_AUR_7184.get(x_7497), (v_7501 * a_7495)));;
                    if (v_7501 < 0.05) {
                        break 'c2;
                    }
                    len_7506 = ((9.0 + (8.0 * v_7501)) + ((if (n_7496 != 0) { 0 } else { 3 }) as f64));
                    y_7498 = 2.max(i64f(m::ceil((h_7499 - len_7506))));;
                    'l3: while ((y_7498 as f64) <= (h_7499 + 1.0)) {
                        b_7500 = ((h_7499 - (y_7498 as f64)) / len_7506);;
                        b_2_10646 = (if (b_7500 < 0.0) { 0.5 } else { m::pow((1.0 - b_7500), 1.25) });;
                        c_7504 = (if (b_2_10646 > 0.5) { self.g_AUC_7185.get(wi_7505) } else { self.g_AUC_7185.get(2) });;
                        if ((b_2_10646 > 0.32) && (b_2_10646 <= 0.5)) {
                            c_7504 = self.g_AUC_7185.get(1);;
                        }
                        self.f_bl3_618_1((((y_7498 * 128) + x_7497) * 3), c_7504, m::min(0.86, (((b_2_10646 * v_7501) * a_7495) * 1.05)));
                        y_7498 = y_7498 + 1;
                    }
                }
                x_7497 = x_7497 + 1;
            }
            n_7496 = n_7496 + 1;
        }
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_8215: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_8216: Arr<f64> = <Arr<f64>>::u();
        a_2_8215 = self.f_C_1(&a_324);;
        b_2_8216 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_8215.get(0) + ((b_2_8216.get(0) - a_2_8215.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_8215.get(1) + ((b_2_8216.get(1) - a_2_8215.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_8215.get(2) + ((b_2_8216.get(2) - a_2_8215.get(2)) * t_326)))) as f64)]);
    }

    fn f_tones_1154(&self, n_7537: i64, a_7538: f64, b_7539: f64) -> Arr<Arr<f64>> {
        let mut o_7540: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7541: i64 = 0;
        o_7540 = Arr::<Arr<f64>>::of(vec![]);
        i_7541 = 0;
        'l1: while (i_7541 < n_7537) {
            let _ = o_7540.clone().push(self.f_mix_4(&self.g_CUR_7162.r().get(6), &self.g_CUR_7162.r().get(7), (a_7538 + (((b_7539 - a_7538) * (i_7541 as f64)) / ((n_7537 - 1) as f64)))));
            i_7541 = i_7541 + 1;
        }
        return o_7540.clone();
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_show_1153(&self, S_7525: &R<S31>, X_7526: f64, Y_7527: i64, cs_7528: &Arr<Arr<f64>>, w_7529: f64) {
        let mut x_7530: i64 = 0;
        let mut y_7531: i64 = 0;
        let mut q_7532: f64 = f64::NAN;
        let mut a_7534: f64 = f64::NAN;
        let mut th_7536: f64 = f64::NAN;
        let mut X_2_10652: i64 = 0;
        let mut Y_2_10653: i64 = 0;
        th_7536 = ((1.0 - w_7529) * 11.0);
        if (w_7529 < 0.01) {
            return;
        }
        X_2_10652 = i64f(m::round(X_7526));;
        Y_2_10653 = Y_7527;;
        y_7531 = 0;;
        'l1: while ((y_7531 as f64) < S_7525.h_.get()) {
            x_7530 = 0;;
            'l2: while ((x_7530 as f64) < S_7525.w_.get()) {
                'c2: {
                    q_7532 = (((y_7531 as f64) * S_7525.w_.get()) + (x_7530 as f64));;
                    if ((((S_7525.a_.r().getif(q_7532) < 0) || ((X_2_10652 + x_7530) < 0)) || ((X_2_10652 + x_7530) >= 128)) || ((Y_2_10653 + y_7531) < 0)) {
                        break 'c2;
                    }
                    a_7534 = self.f_clamp_2_0((S_7525.e_.r().getf(q_7532) - th_7536), 0, 1);;
                    if (a_7534 > 0.0) {
                        self.f_bl3_618_0((((((Y_2_10653 + y_7531) * 128) + X_2_10652) + x_7530) * 3), &cs_7528.get(S_7525.a_.r().getif(q_7532)), a_7534);
                    }
                }
                x_7530 = x_7530 + 1;
            }
            y_7531 = y_7531 + 1;
        }
    }

    fn f_sm__1110_1(&self, N_7297: &Ta<f32>, x_7298: f64, y_7299: f64) -> f64 {
        let mut xi_7300: i64 = 0;
        let mut yi_7301: i64 = 0;
        let mut u_7302: f64 = f64::NAN;
        let mut v_7303: f64 = f64::NAN;
        let mut a_7304: i64 = 0;
        let mut b_7305: i64 = 0;
        let mut z_7306: i64 = 0;
        xi_7300 = i64f(m::floor(x_7298));
        yi_7301 = i64f(m::floor(y_7299));
        u_7302 = (x_7298 - (xi_7300 as f64));
        v_7303 = (y_7299 - (yi_7301 as f64));
        a_7304 = i32i(i32i((i32i(yi_7301) & i32i(63))) << (8 & 31));
        b_7305 = i32i(i32i((i32i((yi_7301 + 1)) & i32i(63))) << (8 & 31));
        z_7306 = (i32i((xi_7300 + 1)) & i32i(255));
        xi_7300 = (i32i(xi_7300) & i32i(255));;
        return ((((N_7297.get((a_7304 + xi_7300)) * (1.0 - u_7302)) + (N_7297.get((a_7304 + z_7306)) * u_7302)) * (1.0 - v_7303)) + (((N_7297.get((b_7305 + xi_7300)) * (1.0 - u_7302)) + (N_7297.get((b_7305 + z_7306)) * u_7302)) * v_7303));
    }

    fn f_overcast__1156(&self, k_7545: &R<S9>, s_7546: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_7547: R<S14> = <R<S14>>::u();
        let mut x_7548: i64 = 0;
        let mut y_7549: i64 = 0;
        let mut i_7550: i64 = 0;
        let mut v_7551: f64 = f64::NAN;
        let mut a_7552: f64 = f64::NAN;
        let mut f_7553: f64 = f64::NAN;
        let mut cov_7554: f64 = f64::NAN;
        let mut d_7555: f64 = f64::NAN;
        let mut c0_7556: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7557: Arr<f64> = <Arr<f64>>::u();
        let mut q_7558: f64 = f64::NAN;
        let mut g_7559: f64 = f64::NAN;
        let mut f_2_10660: f64 = f64::NAN;
        w_7547 = s_7546.wt_.get();
        v_7551 = 1e-9;
        d_7555 = s_7546.dd_.get();
        c0_7556 = self.g_CUR_7162.r().get(6);
        c1_7557 = self.g_CUR_7162.r().get(7);
        g_7559 = 0.5;
        q_7558 = (((((11.0 * w_7547.d[3].get()) + (29.0 * w_7547.d[4].get())) + (47.0 * w_7547.d[5].get())) + (20.0 * w_7547.d[6].get())) + (38.0 * w_7547.d[7].get()));;
        y_7549 = 8;;
        'l1: while (y_7549 < 35) {
            x_7548 = 43;; i_7550 = (((y_7549 * 128) + 43) * 3);;
            'l2: while (x_7548 < 115) {
                if ((i32i(x_7548) & i32i(1)) != 0) {
                    v_7551 = self.f_sm__1110_1(&self.g_G_7135.r().st_.get(), (((x_7548 as f64) * 0.9) - (d_7555 * 0.45)), ((((y_7549 as f64) * 0.72) + 14.0) + q_7558));;
                    g_7559 = (if ((v_7551 > (0.5 - (self.g_P_7160.d[10].get() * 0.1))) || (self.g_P_7160.d[10].get() > 0.5)) { self.f_sm__1110_1(&self.g_G_7135.r().st_.get(), ((((x_7548 as f64) * 0.9) - (d_7555 * 0.45)) + 40.0), ((((y_7549 as f64) * 0.72) + 17.0) + q_7558)) } else { 0.5 });;
                }
                a_7552 = (self.f_clamp_2_0((((v_7551 - 0.78) + (self.g_P_7160.d[10].get() * 0.55)) * 4.0), 0, 1) * (1.0 - (((y_7549 - 6) as f64) / 36.0)));;
                if (a_7552 > 0.0) {
                    f_7553 = self.f_clamp_2_0((((g_7559 - 0.3) * 2.6) + ((y_7549 as f64) * 0.012)), 0, 1);;
                    f_2_10660 = ((i64f(m::floor((f_7553 * 5.0))) as f64) / 5.0);;
                    cov_7554 = (a_7552 * 0.88);;
                    { let t0 = i_7550; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c0_7556.get(0) + ((c1_7557.get(0) - c0_7556.get(0)) * f_2_10660)) - (l_g_fb_5.geti(i_7550) as f64)) * cov_7554)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_7550 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c0_7556.get(1) + ((c1_7557.get(1) - c0_7556.get(1)) * f_2_10660)) - (l_g_fb_5.geti((i_7550 + 1)) as f64)) * cov_7554)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_7550 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c0_7556.get(2) + ((c1_7557.get(2) - c0_7556.get(2)) * f_2_10660)) - (l_g_fb_5.geti((i_7550 + 2)) as f64)) * cov_7554)); l_g_fb_5.set(t6, t8);  };
                }
                x_7548 = x_7548 + 1; i_7550 = (i_7550 + 3);;
            }
            y_7549 = y_7549 + 1;
        }
    }

    fn f_streamers_1157(&self, k_7560: &R<S9>, s_7561: &R<S6>) {
        let mut w_7562: R<S14> = <R<S14>>::u();
        let mut x_7563: i64 = 0;
        let mut y_7564: i64 = 0;
        let mut i_7565: i64 = 0;
        let mut v_7566: f64 = f64::NAN;
        let mut d_7567: f64 = f64::NAN;
        let mut c1_7568: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7569: Arr<f64> = <Arr<f64>>::u();
        w_7562 = s_7561.wt_.get();
        d_7567 = s_7561.dd_.get();
        c1_7568 = self.g_CUR_7162.r().get(7);
        c2_7569 = self.f_mix_4(&self.g_CUR_7162.r().get(6), &c1_7568, 0.6);
        y_7564 = 9;;
        'l1: while (y_7564 < 26) {
            x_7563 = 43;; i_7565 = (((y_7564 * 128) + 43) * 3);;
            'l2: while (x_7563 < 115) {
                v_7566 = ((((self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), ((((x_7563 as f64) * 0.7) - (d_7567 * 0.5)) + ((y_7564 * 3) as f64)), ((y_7564 * 3) + 41)) - 0.57) - ((1.0 - w_7562.d[1].get()) * 0.3)) - (((y_7564 - 16).abs() as f64) * 0.012)) - (self.g_HWT_7163.r().get(2) * 0.12));;
                if (v_7566 > 0.0) {
                    self.f_bl3_618_0(i_7565, &(if (v_7566 > 0.07) { c1_7568.clone() } else { c2_7569.clone() }), m::min(0.85, (v_7566 * 14.0)));
                }
                x_7563 = x_7563 + 1; i_7565 = (i_7565 + 3);;
            }
            y_7564 = y_7564 + 1;
        }
    }

    fn f_stormMass_1158(&self, k_7570: &R<S9>, s_7571: &R<S6>) {
        let mut x_7572: i64 = 0;
        let mut y_7573: i64 = 0;
        let mut v_7574: f64 = f64::NAN;
        let mut a_7575: f64 = f64::NAN;
        let mut f_7576: f64 = f64::NAN;
        let mut d_7577: f64 = f64::NAN;
        let mut q_7578: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        d_7577 = s_7571.dd_.get();
        q_7578 = self.f_tones_1154(6, 0.0, 1.0);
        x_7572 = 43;;
        'l1: while (x_7572 < 115) {
            f_7576 = (((((31.0 - (7.0 * (1.0 - self.f_smooth01_150_0(x_7572, 88, 100)))) + (7.0 * (1.0 - self.f_smooth01_150_0(x_7572, 56, 68)))) + ((self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), (((x_7572 as f64) * 2.1) + (d_7577 * 0.6)), 20) - 0.5) * 8.0)) + ((self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), (((x_7572 * 6) as f64) + (d_7577 * 0.8)), 40) - 0.5) * 3.4)) - ((1.0 - self.g_P_7160.d[11].get()) * 36.0));;
            y_7573 = 8;;
            'l2: while ((y_7573 as f64) < m::min(((36 - 1) as f64), f_7576)) {
                v_7574 = self.f_clamp_2_0(((f_7576 - (y_7573 as f64)) / 1.8), 0, 1);;
                a_7575 = self.f_clamp_2_0((((0.6 + ((self.f_sm__1110_1(&self.g_G_7135.r().nb_.get(), ((((x_7572 as f64) * 1.4) + ((y_7573 as f64) * 1.8)) + (d_7577 * 0.7)), ((((y_7573 * 3) + 45) as f64) - ((x_7572 as f64) * 0.6))) - 0.5) * 2.8)) - ((f_7576 - (y_7573 as f64)) * 0.012)) + (if ((f_7576 - (y_7573 as f64)) < 2.0) { 0.2 } else { 0.0 })), 0, 1);;
                self.f_bl3_618_0((((y_7573 * 128) + x_7572) * 3), &q_7578.get(i64f(m::floor((a_7575 * 5.0)))), (v_7574 * 0.97));
                y_7573 = y_7573 + 1;
            }
            x_7572 = x_7572 + 1;
        }
    }

    fn f_lowCloud_1159(&self, k_7579: &R<S9>, s_7580: &R<S6>) {
        let mut x_7581: i64 = 0;
        let mut y_7582: i64 = 0;
        let mut v_7583: f64 = f64::NAN;
        let mut f_7584: f64 = f64::NAN;
        let mut d_7585: f64 = f64::NAN;
        let mut q_7586: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut g_7587: f64 = f64::NAN;
        d_7585 = s_7580.dd_.get();
        q_7586 = self.f_tones_1154(4, 0.15, 1.05);
        y_7582 = 8;;
        'l1: while (y_7582 < 34) {
            x_7581 = 43;;
            'l2: while (x_7581 < 115) {
                'c2: {
                    f_7584 = (((29.0 - (5.0 * self.f_smooth01_150_0(x_7581, 60, 70))) + (4.0 * self.f_smooth01_150_0(x_7581, 88, 104))) - ((1.0 - self.g_P_7160.d[12].get()) * 38.0));;
                    if (((f_7584 - (y_7582 as f64)) + 8.0) <= 0.0) {
                        break 'c2;
                    }
                    g_7587 = (self.f_sm__1110_1(&self.g_G_7135.r().nb_.get(), ((((x_7581 as f64) * 1.5) - ((y_7582 as f64) * 1.2)) - (d_7585 * 1.2)), ((((y_7582 as f64) * 2.2) + ((x_7581 as f64) * 0.5)) + 7.0)) - 0.5);;
                    v_7583 = ((f_7584 - (y_7582 as f64)) + (g_7587 * 13.0));;
                    if (v_7583 <= 0.0) {
                        break 'c2;
                    }
                    self.f_bl3_618_0((((y_7582 * 128) + x_7581) * 3), &q_7586.clone().get(self.f_clamp_2_3(i64f(m::floor((((0.42 + (g_7587 * 2.1)) + (if (v_7583 < 3.0) { 0.25 } else { 0.0 })) * 4.0))), 0, 3)), m::min(0.94, (v_7583 * 0.3)));
                }
                x_7581 = x_7581 + 1;
            }
            y_7582 = y_7582 + 1;
        }
    }

    fn f_clouds_1160(&self, k_7588: &R<S9>, s_7589: &R<S6>, F_7590: &R<S10>) {
        let mut w_7591: R<S14> = <R<S14>>::u();
        let mut d_7592: f64 = f64::NAN;
        let mut q_7593: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        w_7591 = s_7589.wt_.get();
        d_7592 = s_7589.dd_.get();
        if (w_7591.d[2].get() > 0.01) {
            q_7593 = self.f_tones_1154(5, 0.1, 1.0);;
            self.f_show_1153(&self.g_CU1_7188, (self.f_m1_619_0((92.0 + (d_7592 * 0.45)), 140) - 34.0), 13, &q_7593, self.f_smooth01_150_4(w_7591.d[2].get(), 0, 1));
            self.f_show_1153(&self.g_CU2_7189, (self.f_m1_619_0((24.0 + (d_7592 * 0.45)), 140) - 34.0), 17, &q_7593, self.f_smooth01_150_4(w_7591.d[2].get(), 0, 1));
        }
        if (self.g_P_7160.d[10].get() > 0.02) {
            self.f_overcast__1156(&k_7588, &s_7589);
        }
        if (w_7591.d[1].get() > 0.01) {
            self.f_streamers_1157(&k_7588, &s_7589);
        }
        if (self.g_P_7160.d[11].get() > 0.02) {
            self.f_stormMass_1158(&k_7588, &s_7589);
        }
        if (self.g_P_7160.d[12].get() > 0.02) {
            self.f_lowCloud_1159(&k_7588, &s_7589);
        }
    }

    fn f_to_1168(&self, b_7656: [f64; 3], u_7657: f64, c_7649: &Arr<f64>) {
        let mut z_7658: i64 = 0;
        z_7658 = 0;
        'l1: while (z_7658 < 3) {
            { let t0 = z_7658; let t1 = c_7649.get(t0); let t2 = (t1 + ((vg(&b_7656, z_7658) - c_7649.get(z_7658)) * u_7657)); c_7649.set(t0, t2);  };
            z_7658 = z_7658 + 1;
        }
    }

    fn f_pals_1167(&self) {
        let mut m_7644: i64 = 0;
        let mut j_7645: i64 = 0;
        let mut h_7646: i64 = 0;
        let mut t_7647: i64 = 0;
        let mut n_7648: i64 = 0;
        let mut c_7649: Arr<f64> = <Arr<f64>>::u();
        let mut l_7650: f64 = f64::NAN;
        let mut q_7651: f64 = f64::NAN;
        let mut u_7652: f64 = f64::NAN;
        let mut a_7653: R<S32> = <R<S32>>::u();
        let mut wet_7654: bool = false;
        m_7644 = 1;;
        'l1: while (m_7644 < 13) {
            j_7645 = 0;;
            'l2: while (j_7645 < 5) {
                a_7653 = self.g_MT_7128.get(m_7644);;
                c_7649 = Arr::of(a_7653.d_.r().get(j_7645).to_vec());;
                if a_7653.l_.get().some() {
                    self.f_to_1168(a_7653.l_.r().get(j_7645), self.g_P_7160.d[9].get(), &c_7649);
                }
                if a_7653.c_.get().some() {
                    self.f_to_1168(a_7653.c_.r().get(j_7645), self.g_P_7160.d[3].get(), &c_7649);
                }
                if a_7653.g_.get().some() {
                    self.f_to_1168(a_7653.g_.r().get(j_7645), self.g_P_7160.d[4].get(), &c_7649);
                }
                if a_7653.m_.get().some() {
                    self.f_to_1168(a_7653.m_.r().get(j_7645), self.g_P_7160.d[2].get(), &c_7649);
                }
                l_7650 = (((c_7649.get(0) * 0.3) + (c_7649.get(1) * 0.55)) + (c_7649.get(2) * 0.15));;
                n_7648 = (((m_7644 * 5) + j_7645) * 3);;
                wet_7654 = (m_7644 > 9);;
                h_7646 = 0;;
                'l3: while (h_7646 < 3) {
                    if (self.g_SK_7161.r().get(h_7646)).some() {
                        q_7651 = (if (h_7646 != 0) { 0.74 } else { 0.97 });;
                        t_7647 = 0;;
                        'l4: while (t_7647 < 3) {
                            u_7652 = ((c_7649.get(t_7647) * q_7651) + (l_7650 * (1.0 - q_7651)));;
                            self.g_PA_7203.at(h_7646).set((n_7648 + t_7647), ((u_7652 * self.g_SK_7161.r().at(h_7646).at(3).get(t_7647)) / 255.0));;
                            self.g_PB_7204.at(h_7646).set((n_7648 + t_7647), ((u_7652 * self.g_SK_7161.r().at(h_7646).at(4).get(t_7647)) / 255.0));;
                            if ((m_7644 == 4) && (h_7646 != 0)) {
                                { let t0 = self.g_PA_7203.get(h_7646); let t1 = (n_7648 + t_7647); let t2 = t0.get(t1); let t3 = (t2 * 1.55); t0.set(t1, t3);  };
                                if (h_7646 == 1) {
                                    self.g_PB_7204.at(1).set((n_7648 + t_7647), ((self.g_SK_7161.r().at(1).at(4).get(t_7647) * (0.78 + ((j_7645 as f64) * 0.06))) * (if (t_7647 != 0) { (if (t_7647 > 1) { 1.12 } else { 0.8 }) } else { 1.0 })));;
                                }
                            }
                            if (wet_7654 && (h_7646 != 0)) {
                                self.g_PA_7203.at(h_7646).set((n_7648 + t_7647), (if (h_7646 == 1) { ((self.g_PA_7203.at(1).get((n_7648 + t_7647)) * 0.3) + (0.7 * ((self.g_SK_7161.r().at(1).at(3).get(t_7647) * 0.78) + (((self.g_SK_7161.r().at(1).at(1).get(t_7647) * 1.12) - (self.g_SK_7161.r().at(1).at(3).get(t_7647) * 0.78)) * ((0.14 + ((j_7645 as f64) * 0.24)) + (if (m_7644 > 10) { 0.15 } else { 0.0 })))))) } else { ((self.g_PA_7203.at(h_7646).get((n_7648 + t_7647)) * 0.82) + (u_7652 * 0.1)) }));;
                                self.g_PB_7204.at(h_7646).set((n_7648 + t_7647), m::min(255.0, ((self.g_PB_7204.at(h_7646).get((n_7648 + t_7647)) * (if (h_7646 == 1) { 0.06 } else { 0.72 })) + (self.g_SK_7161.r().at(h_7646).at(4).get(t_7647) * ((if (h_7646 == 1) { 0.8 } else { 0.16 }) + ((j_7645 as f64) * 0.06))))));;
                            }
                            t_7647 = t_7647 + 1;
                        }
                    }
                    h_7646 = h_7646 + 1;
                }
                j_7645 = j_7645 + 1;
            }
            m_7644 = m_7644 + 1;
        }
    }

    fn f_wear_1169(&self) {
        let l_g_NN_7205 = self.g_NN_7205.sl();
        let mut M_7659: Ta<u8> = <Ta<u8>>::u();
        let mut SH_7660: Ta<u8> = <Ta<u8>>::u();
        let mut SN_7661: Ta<f32> = <Ta<f32>>::u();
        let mut SL_7662: Ta<f32> = <Ta<f32>>::u();
        let mut HA_7663: Ta<f32> = <Ta<f32>>::u();
        let mut sn_7664: f64 = f64::NAN;
        let mut sl_7665: f64 = f64::NAN;
        let mut ha_7666: f64 = f64::NAN;
        let mut i_7667: i64 = 0;
        let mut m_7668: i64 = 0;
        let mut n_7669: i64 = 0;
        M_7659 = self.g_G_7135.r().m_.get();
        SH_7660 = self.g_G_7135.r().sh_.get();
        SN_7661 = self.g_G_7135.r().sn_.get();
        SL_7662 = self.g_G_7135.r().sl_.get();
        HA_7663 = self.g_G_7135.r().ha_.get();
        sn_7664 = (self.g_P_7160.d[21].get() * 0.98);
        sl_7665 = (self.g_P_7160.d[23].get() * 0.66);
        ha_7666 = (self.g_P_7160.d[22].get() * 0.74);
        i_7667 = 0;;
        'l1: while (i_7667 < 8192) {
            'c1: {
                m_7668 = M_7659.geti(i_7667);;
                if ((m_7668 == 0) || (m_7668 == 255)) {
                    l_g_NN_7205.seti(i_7667, 0);;
                    break 'c1;
                }
                if (SN_7661.get(i_7667) < sn_7664) {
                    n_7669 = (30 + (if (SH_7660.geti(i_7667) > 2) { 4 } else { (2 + (i32i((SH_7660.geti(i_7667) + 1)) >> (1 & 31))) }));;
                } else {
                    if (SL_7662.get(i_7667) < sl_7665) {
                        n_7669 = (35 + (if (SH_7660.geti(i_7667) > 3) { 4 } else { (1 + SH_7660.geti(i_7667)) }));;
                    } else {
                        if (HA_7663.get(i_7667) < ha_7666) {
                            n_7669 = (41 + (if (SH_7660.geti(i_7667) > 2) { 2 } else { 1 }));;
                        } else {
                            n_7669 = ((m_7668 * 5) + SH_7660.geti(i_7667));;
                        }
                    }
                }
                l_g_NN_7205.seti(i_7667, n_7669);;
            }
            i_7667 = i_7667 + 1;
        }
    }

    fn f_stormFront_1170(&self, t_7670: f64, n_7671: i64) -> [f64; 2] {
        let mut u_7672: f64 = f64::NAN;
        u_7672 = (self.f_m1_619_0(((t_7670 / 7.4) + ((n_7671 as f64) * 0.5)), 1) * 7.4);
        return [u_7672, ((38.0 + (u_7672 * 1.7)) + ((u_7672 * u_7672) * 0.42))];
    }

    fn f_front_1196(&self, u_7883: f64) -> f64 {
        let mut u_7883 = u_7883;
        u_7883 = (u_7883 - 2.6);;
        return (if (u_7883 < 0.0) { -99.0 } else { ((37.0 + (u_7883 * 2.1)) + ((u_7883 * u_7883) * 0.3)) });
    }

    fn f_swash_1171(&self, s_7673: &R<S6>) {
        let l_g_RB_7208 = self.g_RB_7208.sl();
        let mut y_7674: i64 = 0;
        let mut n_7675: i64 = 0;
        let mut a_7676: f64 = f64::NAN;
        let mut f_7677: f64 = f64::NAN;
        let mut A_7678: f64 = f64::NAN;
        let mut d_7679: f64 = f64::NAN;
        let mut d_2_10714: f64 = f64::NAN;
        a_7676 = (self.f_clamp_2_0(((self.g_P_7160.d[5].get() - 0.6) * 1.7), 0, 1) * self.g_P_7160.d[11].get());
        let _ = self.g_RB_7208.fill(0.0, f64::NAN, f64::NAN);
        n_7675 = 0;;
        'l1: while (n_7675 < 3) {
            'c1: {
                if (n_7675 < 2) {
                    if (a_7676 < 0.02) {
                        break 'c1;
                    }
                    f_7677 = (self.f_stormFront_1170(s_7673.T_.get(), n_7675))[1];;
                    A_7678 = (0.62 * a_7676);;
                } else {
                    if ((s_7673.cal_.get() < 2.6) || (s_7673.cal_.get() > 16.0)) {
                        break 'c1;
                    }
                    f_7677 = self.f_front_1196(s_7673.cal_.get());;
                    A_7678 = (0.24 * (1.0 - self.g_P_7160.d[11].get()));;
                }
                y_7674 = 46;;
                'l2: while (y_7674 < 64) {
                    d_7679 = (f_7677 - (y_7674 as f64));;
                    d_2_10714 = (if (d_7679 < 0.0) { self.f_smooth01_150_4(d_7679, (-3), 0) } else { m::exp(((-d_7679) / 5.0)) });;
                    l_g_RB_7208.set(y_7674, m::max(l_g_RB_7208.get(y_7674), (A_7678 * d_2_10714)));;
                    y_7674 = y_7674 + 1;
                }
            }
            n_7675 = n_7675 + 1;
        }
    }

    fn f_water_1172(&self, s_7680: &R<S6>) {
        let l_g_RB_7208 = self.g_RB_7208.sl();
        let l_g_NN_7205 = self.g_NN_7205.sl();
        let mut R_7681: Arr<f64> = <Arr<f64>>::u();
        let mut FL_7682: Ta<f32> = <Ta<f32>>::u();
        let mut TX__7683: Ta<u8> = <Ta<u8>>::u();
        let mut TY__7684: Ta<f32> = <Ta<f32>>::u();
        let mut W0_7685: Ta<f32> = <Ta<f32>>::u();
        let mut N_7686: Ta<f32> = <Ta<f32>>::u();
        let mut WM_7687: Ta<u8> = <Ta<u8>>::u();
        let mut KI_7688: Ta<u8> = <Ta<u8>>::u();
        let mut lv_7689: f64 = f64::NAN;
        let mut ice_7690: f64 = f64::NAN;
        let mut slu_7691: f64 = f64::NAN;
        let mut chop_7692: f64 = f64::NAN;
        let mut rough_7693: f64 = f64::NAN;
        let mut q_7694: i64 = 0;
        let mut i_7695: f64 = f64::NAN;
        let mut d_7696: f64 = f64::NAN;
        let mut n_7697: f64 = f64::NAN;
        let mut e_7698: i64 = 0;
        let mut a_7699: i64 = 0;
        let mut b_7700: i64 = 0;
        let mut v_7701: f64 = f64::NAN;
        let mut u_7702: f64 = f64::NAN;
        let mut L_7703: i64 = 0;
        let mut ph_7704: f64 = f64::NAN;
        let mut k4_7705: bool = false;
        let mut a_2_10721: i64 = 0;
        let mut e_2_10724: i64 = 0;
        let mut n_3_10727: i64 = 0;
        let mut v_3_10729: f64 = f64::NAN;
        R_7681 = self.g_G_7135.r().rv_.get();
        FL_7682 = self.g_G_7135.r().fl_.get();
        TX__7683 = self.g_G_7135.r().tx_.get();
        TY__7684 = self.g_G_7135.r().ty_.get();
        W0_7685 = self.g_G_7135.r().w0_.get();
        N_7686 = self.g_G_7135.r().wn_.get();
        WM_7687 = self.g_G_7135.r().wm_.get();
        KI_7688 = self.g_G_7135.r().kind_.get();
        lv_7689 = self.g_P_7160.d[0].get();
        ice_7690 = (self.g_P_7160.d[28].get() * 0.045);
        slu_7691 = (1.1 - (self.g_P_7160.d[23].get() * 0.44));
        chop_7692 = ((self.g_P_7160.d[5].get() * 0.24) * (1.0 - (0.8 * self.g_P_7160.d[11].get())));
        rough_7693 = ((0.62 + ((self.g_P_7160.d[5].get() * 0.85) * (1.0 - self.g_P_7160.d[11].get()))) + (self.g_P_7160.d[17].get() * 0.25));
        L_7703 = R_7681.len();
        self.f_swash_1171(&s_7680);
        q_7694 = 0;;
        'l1: while (q_7694 < L_7703) {
            'c1: {
                i_7695 = R_7681.get(q_7694);;
                d_7696 = ((lv_7689 + (if (KI_7688.getif(i_7695) > 2) { l_g_RB_7208.get((i32f(i_7695) >> (7 & 31))) } else { 0.0 })) - FL_7682.getf(i_7695));;
                if (d_7696 <= 0.0) {
                    WM_7687.setif(i_7695, 0);;
                    break 'c1;
                }
                WM_7687.setif(i_7695, 1);;
                k4_7705 = (KI_7688.getif(i_7695) == 4);;
                ph_7704 = (if k4_7705 { s_7680.rp_.get() } else { s_7680.wp_.get() });;
                u_7702 = (TY__7684.getf(i_7695) - ph_7704);;
                a_7699 = i64f(m::floor(u_7702));;
                u_7702 = (u_7702 - (a_7699 as f64));;
                a_2_10721 = i32i(i32i((i32i(a_7699) & i32i(63))) << (8 & 31));;
                b_7700 = (i32i((a_2_10721 + 256)) & i32i(16128));;
                e_7698 = TX__7683.getif(i_7695);;
                n_7697 = ((N_7686.get((a_2_10721 + e_7698)) * (1.0 - u_7702)) + (N_7686.get((b_7700 + e_7698)) * u_7702));;
                e_2_10724 = (i32i(((e_7698 * 2) + 71)) & i32i(255));;
                v_7701 = ((N_7686.get(((i32i((a_2_10721 + 5632)) & i32i(16128)) + e_2_10724)) * 0.6) + (n_7697 * 0.4));;
                if (d_7696 < ice_7690) {
                    l_g_NN_7205.setif(i_7695, 34);;
                    break 'c1;
                }
                if ((((v_7701 + (n_7697 * 0.3)) + (if (d_7696 < 0.03) { 0.14 } else { 0.0 })) + (if k4_7705 { (0.06 + (self.g_P_7160.d[1].get() * 0.22)) } else { chop_7692 })) > 1.05) {
                    l_g_NN_7205.setif(i_7695, (60 + (if (v_7701 > 0.55) { 3 } else { (if (v_7701 > 0.42) { 2 } else { 1 }) })));;
                    break 'c1;
                }
                if (v_7701 > slu_7691) {
                    l_g_NN_7205.setif(i_7695, 37);;
                    break 'c1;
                }
                v_3_10729 = ((((0.44 + (if k4_7705 { 0.0 } else { (self.g_P_7160.d[11].get() * 0.04) })) + ((n_7697 - 0.5) * (if k4_7705 { 1.2 } else { rough_7693 }))) + W0_7685.getf(i_7695)) + ((v_7701 - 0.5) * 0.25));;
                n_3_10727 = (if (v_3_10729 < 0.0) { 0 } else { (if (v_3_10729 > 0.99) { 4 } else { i64f(m::floor((v_3_10729 * 5.0))) }) });;
                l_g_NN_7205.setif(i_7695, ((if (k4_7705 || (d_7696 < 0.1)) { 55 } else { 50 }) + n_3_10727));;
            }
            q_7694 = q_7694 + 1;
        }
    }

    fn f_shadeAt_1174(&self, x_7718: i64, y_7719: i64, off_7720: f64) -> f64 {
        return self.f_clamp_2_0(((self.f_sm__1110_1(&self.g_G_7135.r().nb_.get(), (((x_7718 as f64) * 0.5) - off_7720), (((y_7719 as f64) * 0.7) + 9.0)) - 0.44) * 9.0), 0, 1);
    }

    fn f_cloudShade_1175(&self, s_7721: &R<S6>) {
        let l_g_CSH_7213 = self.g_CSH_7213.sl();
        let mut x_7722: i64 = 0;
        let mut y_7723: i64 = 0;
        let mut i_7724: i64 = 0;
        let mut q_7725: f64 = f64::NAN;
        let mut off_7726: f64 = f64::NAN;
        i_7724 = 0;
        q_7725 = 0.0;
        off_7726 = (s_7721.dd_.get() * 0.7);
        y_7723 = 0;;
        'l1: while (y_7723 < 64) {
            x_7722 = 0;;
            'l2: while (x_7722 < 128) {
                if !((i32i(x_7722) & i32i(1)) != 0) {
                    q_7725 = self.f_shadeAt_1174(x_7722, y_7723, off_7726);;
                }
                l_g_CSH_7213.set(i_7724, (1.0 - ((self.g_P_7160.d[15].get() * q_7725) * 0.72)));;
                x_7722 = x_7722 + 1; i_7724 = i_7724 + 1;
            }
            y_7723 = y_7723 + 1;
        }
    }

    fn f_relight_1173(&self, A_7706: &Ta<f32>, B_7707: &Ta<f32>, L__7708: &Ta<f32>, q_7709: f64, dim_7710: i64, CS_7711: &Ta<f32>, first_7712: bool) {
        let l_g_NN_7205 = self.g_NN_7205.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7713: i64 = 0;
        let mut n_7714: i64 = 0;
        let mut j_7715: i64 = 0;
        let mut L_7716: f64 = f64::NAN;
        let mut K_7717: f64 = f64::NAN;
        j_7715 = 0;
        i_7713 = 0;;
        'l1: while (i_7713 < 8192) {
            'c1: {
                n_7714 = l_g_NN_7205.geti(i_7713);;
                if (n_7714 == 0) {
                    break 'c1;
                }
                L_7716 = (L__7708.get(i_7713) * (dim_7710 as f64));;
                n_7714 = (n_7714 * 3);;
                if CS_7711.clone().some() {
                    L_7716 = (L_7716 * CS_7711.get(i_7713));;
                }
                K_7717 = ((1.0 - L_7716) * q_7709);;
                L_7716 = (L_7716 * q_7709);;
                if first_7712 {
                    l_g_fb_5.set(j_7715, ((A_7706.get(n_7714) * K_7717) + (B_7707.get(n_7714) * L_7716)));;
                    l_g_fb_5.set((j_7715 + 1), ((A_7706.get((n_7714 + 1)) * K_7717) + (B_7707.get((n_7714 + 1)) * L_7716)));;
                    l_g_fb_5.set((j_7715 + 2), ((A_7706.get((n_7714 + 2)) * K_7717) + (B_7707.get((n_7714 + 2)) * L_7716)));;
                } else {
                    { let t0 = j_7715; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((A_7706.get(n_7714) * K_7717) + (B_7707.get(n_7714) * L_7716))); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7715 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((A_7706.get((n_7714 + 1)) * K_7717) + (B_7707.get((n_7714 + 1)) * L_7716))); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7715 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((A_7706.get((n_7714 + 2)) * K_7717) + (B_7707.get((n_7714 + 2)) * L_7716))); l_g_fb_5.set(t6, t8);  };
                }
            }
            i_7713 = i_7713 + 1; j_7715 = (j_7715 + 3);;
        }
    }

    fn f_land_1176(&self, k_7727: &R<S9>, s_7728: &R<S6>, F_7729: &R<S10>) {
        let mut h_7730: i64 = 0;
        let mut one_7731: bool = false;
        let mut cs_7732: Ta<f32> = <Ta<f32>>::u();
        one_7731 = true;
        cs_7732 = (if (self.g_P_7160.d[15].get() > 0.01) { self.g_CSH_7213.clone() } else { <Ta<f32>>::u() });
        self.f_pals_1167();
        self.f_wear_1169();
        self.f_water_1172(&s_7728);
        if cs_7732.clone().some() {
            self.f_cloudShade_1175(&s_7728);
        }
        h_7730 = 0;;
        'l1: while (h_7730 < 3) {
            if (s_7728.hw_.r().get(h_7730) > 0.001) {
                self.f_relight_1173(&self.g_PA_7203.get(h_7730), &self.g_PB_7204.get(h_7730), &self.g_G_7135.r().L_.r().get(h_7730), s_7728.hw_.r().get(h_7730), (if (h_7730 == 2) { 1 } else { 1 }), &cs_7732, one_7731);
                one_7731 = false;;
            }
            h_7730 = h_7730 + 1;
        }
    }

    fn f_auroraWater_1178(&self, k_7742: &R<S9>) {
        let l_g_AUR_7184 = self.g_AUR_7184.sl();
        let l_g_NN_7205 = self.g_NN_7205.sl();
        let mut x_7743: i64 = 0;
        let mut y_7744: i64 = 0;
        let mut i_7745: i64 = 0;
        let mut v_7746: f64 = f64::NAN;
        let mut a_7747: f64 = f64::NAN;
        let mut c_7748: [f64; 3] = <[f64; 3]>::u();
        a_7747 = (self.g_P_7160.d[8].get() * self.g_HWT_7163.r().get(2));
        c_7748 = (if (self.g_P_7160.d[5].get() > 0.5) { [70.0, 226.0, 190.0] } else { [80.0, 226.0, 160.0] });
        if (a_7747 < 0.02) {
            return;
        }
        y_7744 = 36;;
        'l1: while (y_7744 < 49) {
            x_7743 = 44;;
            'l2: while (x_7743 < 114) {
                'c2: {
                    i_7745 = ((y_7744 * 128) + x_7743);;
                    if (!(self.g_G_7135.r().wm_.r().geti(i_7745) != 0) || (self.g_G_7135.r().kind_.r().geti(i_7745) != 2)) {
                        break 'c2;
                    }
                    v_7746 = l_g_AUR_7184.get(self.f_clamp_2_3((x_7743 + i64f(m::round((m::sin((((y_7744 as f64) * 1.3) + k_7742.t_.get())) * 1.4)))), 0, 127));;
                    if (v_7746 > 0.12) {
                        self.f_bl3_618_1((i_7745 * 3), c_7748, (((v_7746 * a_7747) * (0.6 - (((y_7744 - 36) as f64) * 0.012))) * (if ((l_g_NN_7205.geti(i_7745) % 5) > 1) { 1.0 } else { 0.55 })));
                    }
                }
                x_7743 = x_7743 + 1;
            }
            y_7744 = y_7744 + 1;
        }
    }

    fn f_icePal_1162(&self, s_7604: &R<S6>, F_7605: &R<S10>) {
        let l_g_WPAL_7199 = self.g_WPAL_7199.sl();
        let mut i_7606: i64 = 0;
        let mut p_7607: i64 = 0;
        let mut t_7608: i64 = 0;
        let mut j_7609: i64 = 0;
        let mut o_7610: Arr<Arr<Arr<f64>>> = <Arr<Arr<Arr<f64>>>>::u();
        let mut h_7611: f64 = f64::NAN;
        let mut u_7612: f64 = f64::NAN;
        let mut w_7613: f64 = f64::NAN;
        let mut a_7614: f64 = f64::NAN;
        let mut b_7615: f64 = f64::NAN;
        let mut c_7616: f64 = f64::NAN;
        let mut n_7617: i64 = 0;
        let mut q_7618: f64 = f64::NAN;
        let mut dp_7619: f64 = f64::NAN;
        let mut ph_7620: f64 = f64::NAN;
        let mut sh_7621: f64 = f64::NAN;
        let mut fa_7622: f64 = f64::NAN;
        o_7610 = self.f_mixset_1135(&s_7604, &self.g_IC_7134, 4);
        fa_7622 = (F_7605.a_.get() * 0.75);
        let _ = self.g_WPAL_7199.fill(0.0, f64::NAN, f64::NAN);
        i_7606 = 0;;
        'l1: while (i_7606 < 3) {
            if o_7610.get(i_7606).some() {
                p_7607 = 0;;
                'l2: while (p_7607 < 64) {
                    ph_7620 = ((((p_7607 as f64) - s_7604.cy_.get()) / 64.0) * 6.283185307179586);;
                    h_7611 = (0.5 - (0.5 * m::cos(ph_7620)));;
                    dp_7619 = ((0.13 * m::sin((ph_7620 + 0.9))) - (self.g_P_7160.d[10].get() * 0.02));;
                    sh_7621 = (if ((self.g_P_7160.d[15].get() > 0.01) && (i_7606 < 1)) { ((self.g_P_7160.d[15].get() * 0.17) * self.f_smooth01_150_2(m::sin(((s_7604.dd_.get() * 0.13) + (((p_7607 as f64) / 64.0) * 1.6))), 0, 0.7)) } else { 1e-9 });;
                    t_7608 = 0;;
                    'l3: while (t_7608 < 16) {
                        u_7612 = self.f_clamp_2_1(((((t_7608 as f64) / 15.0) + (dp_7619 * (1.0 - (m::abs((((t_7608 as f64) / 7.5) - 1.0)) * 0.5)))) - sh_7621), 1e-7, 0.9999999);;
                        n_7617 = (((p_7607 * 16) + t_7608) * 3);;
                        w_7613 = s_7604.hw_.r().get(i_7606);;
                        j_7609 = 0;;
                        'l4: while (j_7609 < 3) {
                            b_7615 = (o_7610.at(i_7606).at(1).get(j_7609) + ((o_7610.at(i_7606).at(2).get(j_7609) - o_7610.at(i_7606).at(1).get(j_7609)) * h_7611));;
                            if (u_7612 < 0.5) {
                                a_7614 = o_7610.at(i_7606).at(0).get(j_7609);;
                                q_7618 = (a_7614 + (((b_7615 - a_7614) * u_7612) * 2.0));;
                            } else {
                                c_7616 = o_7610.at(i_7606).at(3).get(j_7609);;
                                q_7618 = (b_7615 + (((c_7616 - b_7615) * (u_7612 - 0.5)) * 2.0));;
                            }
                            if (fa_7622 > 0.01) {
                                q_7618 = (q_7618 + (((vg(&([236.0, 224.0, 255.0]), j_7609) - q_7618) * fa_7622) * m::max(0.0, (u_7612 - 0.25))));;
                            }
                            { let t0 = (n_7617 + j_7609); let t1 = l_g_WPAL_7199.get(t0); let t2 = (t1 + (q_7618 * w_7613)); l_g_WPAL_7199.set(t0, t2);  };
                            j_7609 = j_7609 + 1;
                        }
                        t_7608 = t_7608 + 1;
                    }
                    p_7607 = p_7607 + 1;
                }
            }
            i_7606 = i_7606 + 1;
        }
    }

    fn f_iceTone_1163(&self, s_7623: &R<S6>) {
        let mut A_7624: Ta<u16> = <Ta<u16>>::u();
        let mut T0_7625: Ta<f32> = <Ta<f32>>::u();
        let mut T1_7626: Ta<f32> = <Ta<f32>>::u();
        let mut T2_7627: Ta<f32> = <Ta<f32>>::u();
        let mut w0_7628: f64 = f64::NAN;
        let mut w1_7629: f64 = f64::NAN;
        let mut w2_7630: f64 = f64::NAN;
        let mut su_7631: f64 = f64::NAN;
        let mut i_7632: i64 = 0;
        let mut q_7633: i64 = 0;
        let mut v_7634: f64 = f64::NAN;
        let mut key_7635: f64 = f64::NAN;
        A_7624 = self.g_G_7135.r().wa_.get();
        T0_7625 = self.g_G_7135.r().T_.r().get(0);
        T1_7626 = self.g_G_7135.r().T_.r().get(1);
        T2_7627 = self.g_G_7135.r().T_.r().get(2);
        w0_7628 = s_7623.hw_.r().get(0);
        w1_7629 = s_7623.hw_.r().get(1);
        w2_7630 = s_7623.hw_.r().get(2);
        su_7631 = ((0.12 * (1.0 - self.g_P_7160.d[6].get())) * w1_7629);
        key_7635 = (((w1_7629 * 7.0) + (w2_7630 * 131.0)) + (su_7631 * 17.0));
        if same(s_7623.tk_.get(), key_7635) {
            return;
        }
        s_7623.tk_.set(key_7635);;
        s_7623.wi_.set({ let t0 = s_7623.wi_.get(); if t0.some() { t0 } else { Ta::<u16>::new((A_7624.len() as f64)) } });;
        q_7633 = 0;;
        'l1: while (q_7633 < A_7624.len()) {
            i_7632 = A_7624.geti(q_7633);;
            v_7634 = ((((T0_7625.get(i_7632) * w0_7628) + (T1_7626.get(i_7632) * w1_7629)) + (T2_7627.get(i_7632) * w2_7630)) - su_7631);;
            { let t1 = s_7623.wi_.get(); let t2 = q_7633; let t3 = ((i32i(i32i(self.g_G_7135.r().ash_.r().geti(i_7632)) << (10 & 31)) + i32i(i32i(self.g_G_7135.r().ph_.r().geti(i_7632)) << (4 & 31))) + self.f_clamp_2_3(i64f(m::round((v_7634 * 15.0))), 0, 15)); t1.seti(t2, t3); };
            q_7633 = q_7633 + 1;
        }
    }

    fn f_walls_1164(&self, s_7636: &R<S6>, F_7637: &R<S10>) {
        let l_g_WPAL_7199 = self.g_WPAL_7199.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut A_7638: Ta<u16> = <Ta<u16>>::u();
        let mut I_7639: Ta<u16> = <Ta<u16>>::u();
        let mut q_7640: i64 = 0;
        let mut j_7641: i64 = 0;
        let mut n_7642: i64 = 0;
        let mut a_7643: f64 = f64::NAN;
        let mut n_2_10694: i64 = 0;
        let mut q_3_10696: i64 = 0;
        let mut j_3_10699: i64 = 0;
        A_7638 = self.g_G_7135.r().wa_.get();
        self.f_icePal_1162(&s_7636, &F_7637);
        self.f_iceTone_1163(&s_7636);
        I_7639 = s_7636.wi_.get();;
        n_7642 = 0;;
        'l1: while (n_7642 < 1024) {
            q_7640 = (n_7642 * 3);;
            a_7643 = (((l_g_WPAL_7199.get(q_7640) * 0.3) + (l_g_WPAL_7199.get((q_7640 + 1)) * 0.5)) + (l_g_WPAL_7199.get((q_7640 + 2)) * 0.2));;
            j_7641 = 0;;
            'l2: while (j_7641 < 3) {
                l_g_WPAL_7199.set(((3072 + q_7640) + j_7641), ((((l_g_WPAL_7199.get((q_7640 + j_7641)) * 0.5) + (a_7643 * 0.5)) * 0.66) + ((j_7641 * 6) as f64)));;
                j_7641 = j_7641 + 1;
            }
            n_7642 = n_7642 + 1;
        }
        q_3_10696 = 0;;
        'l3: while (q_3_10696 < A_7638.len()) {
            j_3_10699 = (A_7638.geti(q_3_10696) * 3);;
            n_2_10694 = (I_7639.geti(q_3_10696) * 3);;
            l_g_fb_5.set(j_3_10699, l_g_WPAL_7199.get(n_2_10694));;
            l_g_fb_5.set((j_3_10699 + 1), l_g_WPAL_7199.get((n_2_10694 + 1)));;
            l_g_fb_5.set((j_3_10699 + 2), l_g_WPAL_7199.get((n_2_10694 + 2)));;
            q_3_10696 = q_3_10696 + 1;
        }
    }

    fn f_lit_1138_0(&self, c_7450: [f64; 3], L_7451: [f64; 3], bo_7452: f64) -> [f64; 3] {
        let mut r_7453: [f64; 3] = <[f64; 3]>::u();
        let mut i_7454: i64 = 0;
        let mut j_7455: i64 = 0;
        let mut m_7456: f64 = f64::NAN;
        let mut w_7457: f64 = f64::NAN;
        let mut l_7458: f64 = f64::NAN;
        let mut u_7459: f64 = f64::NAN;
        let mut q_7460: f64 = f64::NAN;
        let mut j_3_10626: i64 = 0;
        r_7453 = [1e-7, 1e-7, 1e-7];
        m_7456 = (((c_7450[0] * 0.3) + (c_7450[1] * 0.55)) + (c_7450[2] * 0.15));
        i_7454 = 0;;
        'l1: while (i_7454 < 3) {
            'c1: {
                w_7457 = self.g_HWT_7163.r().get(i_7454);;
                if (w_7457 < 0.001) {
                    break 'c1;
                }
                l_7458 = vg(&L_7451, i_7454);;
                q_7460 = (if (i_7454 != 0) { 0.76 } else { 0.97 });;
                j_7455 = 0;;
                'l2: while (j_7455 < 3) {
                    u_7459 = ((vg(&c_7450, j_7455) * q_7460) + (m_7456 * (1.0 - q_7460)));;
                    { let t0 = j_7455; let t1 = vg(&r_7453, t0); let t2 = (t1 + (((w_7457 * u_7459) * (((self.g_SK_7161.r().at(i_7454).at(3).get(j_7455) * (1.0 - l_7458)) * (if (i_7454 != 0) { { let t3 = bo_7452; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7161.r().at(i_7454).at(4).get(j_7455) * l_7458))) / 255.0)); r_7453[t0 as usize] = t2;  };
                    j_7455 = j_7455 + 1;
                }
            }
            i_7454 = i_7454 + 1;
        }
        j_3_10626 = 0;;
        'l3: while (j_3_10626 < 3) {
            r_7453[j_3_10626 as usize] = m::min(255.0, vg(&r_7453, j_3_10626));;
            j_3_10626 = j_3_10626 + 1;
        }
        return r_7453;
    }

    fn f_white_1139_0(&self, L_7461: [f64; 3], lean_7462: f64) -> [f64; 3] {
        let mut c_7463: [f64; 3] = <[f64; 3]>::u();
        let mut m_7464: f64 = f64::NAN;
        let mut l_7465: f64 = f64::NAN;
        c_7463 = self.f_lit_1138_0([255.0, 255.0, 255.0], L_7461, f64::NAN);
        m_7464 = m::max(m::max(c_7463[0], c_7463[1]), c_7463[2]);
        l_7465 = (if lean_7462.is_nan() { 0.6 } else { lean_7462 });
        return [(m_7464 + ((c_7463[0] - m_7464) * l_7465)), (m_7464 + ((c_7463[1] - m_7464) * l_7465)), (m_7464 + ((c_7463[2] - m_7464) * l_7465))];
    }

    fn f_bl3_618_2(&self, j_4057: f64, c_4058: [f64; 3], a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_4058[0] - (l_g_fb_5.getif(j_4057) as f64)) * a_4059)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (j_4057 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_4058[1] - (l_g_fb_5.getif((j_4057 + 1.0)) as f64)) * a_4059)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (j_4057 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_4058[2] - (l_g_fb_5.getif((j_4057 + 2.0)) as f64)) * a_4059)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_caps_1219(&self, k_8153: &R<S9>, s_8154: &R<S6>) {
        let mut a_8155: f64 = f64::NAN;
        let mut i_8156: i64 = 0;
        let mut c_8157: [f64; 3] = <[f64; 3]>::u();
        a_8155 = m::min(1.0, (((self.g_P_7160.d[21].get() * 1.3) + (self.g_P_7160.d[22].get() * 0.8)) + (self.g_P_7160.d[23].get() * 0.6)));
        if (a_8155 < 0.05) {
            return;
        }
        c_8157 = self.f_white_1139_0([1.0, 0.4, 0.8], f64::NAN);;
        i_8156 = 0;;
        'l1: while (i_8156 < self.g_G_7135.r().cap_.r().len()) {
            self.f_bl3_618_2((self.g_G_7135.r().cap_.r().get(i_8156) * 3.0), c_8157, (a_8155 * 0.95));
            i_8156 = i_8156 + 1;
        }
    }

    fn f_bow__1161(&self, cx_7594: i64, cy_7595: i64, R_7596: i64, w_7597: i64, a_7598: f64) {
        let mut x_7599: i64 = 0;
        let mut y_7600: i64 = 0;
        let mut d_7601: f64 = f64::NAN;
        let mut i_7602: i64 = 0;
        let mut cl_7603: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        cl_7603 = Arr::<[f64; 3]>::of(vec![[255.0, 96.0, 96.0], [255.0, 176.0, 80.0], [255.0, 238.0, 112.0], [112.0, 224.0, 128.0], [96.0, 184.0, 255.0], [160.0, 128.0, 240.0]]);
        if (a_7598 < 0.01) {
            return;
        }
        y_7600 = 9;;
        'l1: while (y_7600 < 36) {
            x_7599 = 44;;
            'l2: while (x_7599 < 114) {
                'c2: {
                    i_7602 = ((y_7600 * 128) + x_7599);;
                    if (!(self.g_G_7135.r().op_.r().geti(i_7602) != 0) || (self.g_G_7135.r().m_.r().geti(i_7602) == 3)) {
                        break 'c2;
                    }
                    d_7601 = ((R_7596 as f64) - m::sqrt(((((x_7599 - cx_7594) * (x_7599 - cx_7594)) + ((y_7600 - cy_7595) * (y_7600 - cy_7595))) as f64)));;
                    if ((d_7601 < 0.0) || (d_7601 >= (w_7597 as f64))) {
                        break 'c2;
                    }
                    self.f_bl3_618_1((i_7602 * 3), cl_7603.get(i64f(m::floor(((d_7601 / (w_7597 as f64)) * 6.0)))), (a_7598 * (if (self.g_G_7135.r().m_.r().geti(i_7602) != 0) { (1.0 - self.f_smooth01_150_0(y_7600, 26, 35)) } else { 1.0 })));
                }
                x_7599 = x_7599 + 1;
            }
            y_7600 = y_7600 + 1;
        }
    }

    fn f_fogs_1182(&self, c_7777: &Arr<f64>, t_7778: f64) {
        let mut i_7779: i64 = 0;
        let mut j_7780: i64 = 0;
        let mut x_7781: i64 = 0;
        let mut y_7782: i64 = 0;
        let mut a_7783: f64 = f64::NAN;
        let mut nz_7784: f64 = f64::NAN;
        let mut zz_7785: f64 = f64::NAN;
        let mut f_7786: f64 = f64::NAN;
        let mut z_7787: Ta<f32> = <Ta<f32>>::u();
        let mut nb_7788: Ta<f32> = <Ta<f32>>::u();
        let mut st_7789: Ta<f32> = <Ta<f32>>::u();
        let mut wm_7790: Ta<u8> = <Ta<u8>>::u();
        i_7779 = 0;
        j_7780 = 0;
        nz_7784 = 1e-9;
        zz_7785 = ((self.g_P_7160.d[13].get() * 1.32) + (self.g_P_7160.d[14].get() * 0.75));
        f_7786 = self.g_P_7160.d[13].get();
        z_7787 = self.g_G_7135.r().z_.get();
        nb_7788 = self.g_G_7135.r().nb_.get();
        st_7789 = self.g_G_7135.r().st_.get();
        wm_7790 = self.g_G_7135.r().wm_.get();
        y_7782 = 0;;
        'l1: while (y_7782 < 64) {
            x_7781 = 0;;
            'l2: while (x_7781 < 128) {
                'c2: {
                    if ((z_7787.get(i_7779) < 0.03) || ((z_7787.get(i_7779) == 1.0) && (y_7782 < 36))) {
                        break 'c2;
                    }
                    if !((i32i(x_7781) & i32i(1)) != 0) {
                        nz_7784 = (f_7786 * ((((-0.12) - (0.1 * self.g_HWT_7163.r().get(2))) + (0.7 * (self.f_sm__1110_1(&nb_7788, ((x_7781 as f64) - (t_7778 * 1.3)), (((y_7782 as f64) * 1.1) + 20.0)) - 0.5))) + (0.3 * (self.f_sm__1110_1(&st_7789, ((x_7781 as f64) - (t_7778 * 2.0)), ((y_7782 as f64) * 1.6)) - 0.5))));;
                    }
                    a_7783 = ((i64f(m::floor((m::min(0.94, (((z_7787.get(i_7779) * zz_7785) + (nz_7784 * (if (self.g_G_7135.r().kind_.r().geti(i_7779) == 1) { 0.3 } else { 1.0 }))) + (if (wm_7790.geti(i_7779) != 0) { (f_7786 * 0.1) } else { 0.0 }))) * 16.0))) as f64) / 16.0);;
                    if (a_7783 > 0.02) {
                        self.f_bl3_618_0(j_7780, &c_7777, a_7783);
                    }
                }
                x_7781 = x_7781 + 1; i_7779 = i_7779 + 1; j_7780 = (j_7780 + 3);;
            }
            y_7782 = y_7782 + 1;
        }
    }

    fn f_haze_1181(&self, c_7772: &Arr<f64>) {
        let mut i_7773: i64 = 0;
        let mut j_7774: i64 = 0;
        let mut a_7775: f64 = f64::NAN;
        let mut h_7776: f64 = f64::NAN;
        h_7776 = (self.g_P_7160.d[14].get() * 0.75);
        i_7773 = 0;; j_7774 = 0;;
        'l1: while (i_7773 < 8192) {
            'c1: {
                if (!(self.g_G_7135.r().m_.r().geti(i_7773) != 0) || (self.g_G_7135.r().kind_.r().geti(i_7773) == 1)) {
                    break 'c1;
                }
                a_7775 = ((i64f(m::floor(((h_7776 * self.g_G_7135.r().z_.r().get(i_7773)) * 16.0))) as f64) / 16.0);;
                if (a_7775 > 0.02) {
                    self.f_bl3_618_0(j_7774, &c_7772, a_7775);
                }
            }
            i_7773 = i_7773 + 1; j_7774 = (j_7774 + 3);;
        }
    }

    fn f_mist_1184(&self, k_7795: &R<S9>) {
        if (self.g_P_7160.d[13].get() > 0.01) {
            self.f_fogs_1182(&self.g_CUR_7162.r().get(5), k_7795.t_.get());
        } else {
            if (self.g_P_7160.d[14].get() > 0.01) {
                self.f_haze_1181(&self.g_CUR_7162.r().get(5));
            }
        }
    }

    fn f_fogc_1183(&self, x_7791: f64, y_7792: f64, z_7793: f64, t_7794: f64) -> f64 {
        return self.f_clamp_2_2(((self.g_P_7160.d[13].get() * (((z_7793 * 1.32) - 0.12) + (0.7 * (self.f_sm__1110_1(&self.g_G_7135.r().nb_.get(), (x_7791 - (t_7794 * 1.3)), ((y_7792 * 1.1) + 20.0)) - 0.5)))) + ((self.g_P_7160.d[14].get() * z_7793) * 0.75)), 0, 0.94);
    }

    fn f_lit_1138_1(&self, c_7450: &Arr<f64>, L_7451: [f64; 3], bo_7452: f64) -> Arr<f64> {
        let mut r_7453: Arr<f64> = <Arr<f64>>::u();
        let mut i_7454: i64 = 0;
        let mut j_7455: i64 = 0;
        let mut m_7456: f64 = f64::NAN;
        let mut w_7457: f64 = f64::NAN;
        let mut l_7458: f64 = f64::NAN;
        let mut u_7459: f64 = f64::NAN;
        let mut q_7460: f64 = f64::NAN;
        let mut j_3_10626: i64 = 0;
        r_7453 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7456 = (((c_7450.get(0) * 0.3) + (c_7450.get(1) * 0.55)) + (c_7450.get(2) * 0.15));
        i_7454 = 0;;
        'l1: while (i_7454 < 3) {
            'c1: {
                w_7457 = self.g_HWT_7163.r().get(i_7454);;
                if (w_7457 < 0.001) {
                    break 'c1;
                }
                l_7458 = vg(&L_7451, i_7454);;
                q_7460 = (if (i_7454 != 0) { 0.76 } else { 0.97 });;
                j_7455 = 0;;
                'l2: while (j_7455 < 3) {
                    u_7459 = ((c_7450.get(j_7455) * q_7460) + (m_7456 * (1.0 - q_7460)));;
                    { let t0 = j_7455; let t1 = r_7453.get(t0); let t2 = (t1 + (((w_7457 * u_7459) * (((self.g_SK_7161.r().at(i_7454).at(3).get(j_7455) * (1.0 - l_7458)) * (if (i_7454 != 0) { { let t3 = bo_7452; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7161.r().at(i_7454).at(4).get(j_7455) * l_7458))) / 255.0)); r_7453.set(t0, t2);  };
                    j_7455 = j_7455 + 1;
                }
            }
            i_7454 = i_7454 + 1;
        }
        j_3_10626 = 0;;
        'l3: while (j_3_10626 < 3) {
            r_7453.set(j_3_10626, m::min(255.0, r_7453.get(j_3_10626)));;
            j_3_10626 = j_3_10626 + 1;
        }
        return r_7453.clone();
    }

    fn f_bl3_618_3(&self, j_4057: i64, c_4058: &Arr<f64>, a_4059: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_4058.get(0) - (l_g_fb_5.geti(j_4057) as f64)) * (a_4059 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_4057 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_4058.get(1) - (l_g_fb_5.geti((j_4057 + 1)) as f64)) * (a_4059 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_4057 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_4058.get(2) - (l_g_fb_5.geti((j_4057 + 2)) as f64)) * (a_4059 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_calve_1195(&self, k_7868: &R<S9>, s_7869: &R<S6>) {
        let mut u_7870: f64 = f64::NAN;
        let mut x_7871: i64 = 0;
        let mut y_7872: i64 = 0;
        let mut a_7873: f64 = f64::NAN;
        let mut X_7874: i64 = 0;
        let mut Y_7875: i64 = 0;
        let mut i_7876: i64 = 0;
        let mut c_7877: Arr<f64> = <Arr<f64>>::u();
        let mut d_7878: Arr<f64> = <Arr<f64>>::u();
        let mut w_7879: Arr<f64> = <Arr<f64>>::u();
        let mut h_7880: f64 = f64::NAN;
        let mut q_7881: f64 = f64::NAN;
        let mut f_7882: f64 = f64::NAN;
        let mut a_2_10795: f64 = f64::NAN;
        let mut a_3_10796: f64 = f64::NAN;
        let mut y_3_10798: i64 = 0;
        let mut y_4_10799: i64 = 0;
        let mut x_3_10801: i64 = 0;
        let mut h_3_10803: f64 = f64::NAN;
        let mut X_3_10805: i64 = 0;
        u_7870 = s_7869.cal_.get();
        f_7882 = (if ((self.g_P_7160.d[13].get() > 0.02) || (self.g_P_7160.d[14].get() > 0.02)) { self.f_fogc_1183(72.0, 36.0, 0.76, k_7868.t_.get()) } else { 0.0 });
        if (u_7870 < 0.0) {
            return;
        }
        c_7877 = self.f_mix_4(&self.f_lit_1138_1(&self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])), [1.0, 0.95, 0.95], f64::NAN), &self.g_CUR_7162.r().get(5), f_7882);;
        d_7878 = self.f_mix_4(&self.f_lit_1138_1(&self.f_C_1(&Arr::of(vec![104.0, 184.0, 236.0])), [0.8, 0.3, 0.5], 1.2), &self.g_CUR_7162.r().get(5), f_7882);;
        w_7879 = d_7878.clone();;
        a_7873 = (self.f_smooth01_150_1(u_7870, 0.5, 0.9) * (1.0 - self.f_smooth01_150_4(u_7870, 22, 34)));;
        if (a_7873 > 0.01) {
            y_7872 = 31;;
            'l1: while (y_7872 < 36) {
                x_7871 = 71;;
                'l2: while (x_7871 < 76) {
                    if (self.g_G_7135.r().m_.r().geti(((y_7872 * 128) + x_7871)) == 3) {
                        self.f_bl3_618_0((((y_7872 * 128) + x_7871) * 3), &(if ((i32i(x_7871) & i32i(1)) != 0) { d_7878.clone() } else { self.f_mix_4(&d_7878, &c_7877, 0.22) }), (a_7873 * 0.9));
                    }
                    x_7871 = x_7871 + 1;
                }
                y_7872 = y_7872 + 1;
            }
        }
        if (u_7870 < 2.6) {
            h_7880 = m::max(0.0, (u_7870 - 0.8));;
            a_2_10795 = m::min(1.35, ((h_7880 * h_7880) * 0.9));;
            y_3_10798 = 0;;
            'l3: while (y_3_10798 < 5) {
                x_3_10801 = 0;;
                'l4: while (x_3_10801 < 5) {
                    X_7874 = i64f(m::round(((76.0 + (((x_3_10801 - 4) as f64) * m::cos(a_2_10795))) + ((y_3_10798 as f64) * m::sin(a_2_10795)))));;
                    Y_7875 = i64f(m::round((((35.0 + ((h_7880 * h_7880) * 1.7)) - ((y_3_10798 as f64) * m::cos(a_2_10795))) + (((x_3_10801 - 4) as f64) * m::sin(a_2_10795)))));;
                    if ((Y_7875 < 37) && (self.g_G_7135.r().op_.r().geti(((Y_7875 * 128) + X_7874)) != 0)) {
                        self.f_bl3_618_3((((Y_7875 * 128) + X_7874) * 3), &(if ((y_3_10798 > 3) || ((u_7870 > 0.8) && (x_3_10801 < 1))) { c_7877.clone() } else { (if ((i32i(x_3_10801) & i32i(1)) != 0) { self.f_mix_4(&c_7877, &d_7878, 0.6) } else { d_7878.clone() }) }), 1);
                    }
                    x_3_10801 = x_3_10801 + 1;
                }
                y_3_10798 = y_3_10798 + 1;
            }
        }
        if ((u_7870 > 1.5) && (u_7870 < 5.5)) {
            h_3_10803 = ((u_7870 - 1.5) / 4.0);;
            i_7876 = 0;;
            'l5: while (i_7876 < 17) {
                q_7881 = (((self.f_hsh_615_0(((i_7876 as f64) * 4.7)) + self.f_hsh_615_0((((i_7876 as f64) * 4.7) + 4.7))) + (((i32i(i_7876) & i32i(1)) as f64) * 0.3)) / 2.3);;
                a_3_10796 = (((4.0 + (14.0 * q_7881)) * m::pow(m::sin((m::min(1.0, (h_3_10803 * 1.05)) * 3.141592653589793)), 0.8)) * (1.0 - (((i_7876 - 7).abs() as f64) / 11.0)));;
                X_3_10805 = (67 + i_7876);;
                y_4_10799 = 0;;
                'l6: while ((y_4_10799 as f64) < a_3_10796) {
                    if ((self.g_G_7135.r().op_.r().geti((((37 - y_4_10799) * 128) + X_3_10805)) != 0) && (((y_4_10799 as f64) < (a_3_10796 - 2.0)) || (self.f_hsh_615_1((((i_7876 * 7) + (y_4_10799 * 3)) + i64f(m::floor((u_7870 * 5.0))))) > 0.4))) {
                        self.f_bl3_618_0(((((37 - y_4_10799) * 128) + X_3_10805) * 3), &(if ((y_4_10799 as f64) > (a_3_10796 * 0.4)) { c_7877.clone() } else { self.f_mix_4(&c_7877, &d_7878, 0.35) }), (0.97 * (1.0 - ((h_3_10803 * h_3_10803) * 0.7))));
                    }
                    y_4_10799 = y_4_10799 + 1;
                }
                i_7876 = i_7876 + 1;
            }
        }
    }

    fn f_wash_1197_0(&self, s_7884: &R<S6>, y_7885: f64) -> f64 {
        let mut d_7886: f64 = f64::NAN;
        if ((s_7884.cal_.get() < 2.6) || (s_7884.cal_.get() > 13.0)) {
            return 0.0;
        }
        d_7886 = ((y_7885 - self.f_front_1196(s_7884.cal_.get())) / 2.2);
        return m::exp(((-d_7886) * d_7886));
    }

    fn f_wcol_1177_0(&self, j_7733: i64, x_7734: f64, y_7735: i64) -> Arr<f64> {
        let mut i_7736: i64 = 0;
        let mut n_7737: i64 = 0;
        let mut h_7738: i64 = 0;
        let mut r_7739: Arr<f64> = <Arr<f64>>::u();
        let mut t_7740: i64 = 0;
        let mut l_7741: f64 = f64::NAN;
        i_7736 = ((self.f_clamp_2_3(y_7735, 36, 63) * 128) + self.f_clamp_2_3(i64f(m::round(x_7734)), 0, 127));
        n_7737 = ((if (j_7733 == 4) { 63 } else { (if (j_7733 == 3) { 58 } else { (50 + j_7733) }) }) * 3);
        r_7739 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        h_7738 = 0;;
        'l1: while (h_7738 < 3) {
            if (self.g_HWT_7163.r().get(h_7738) > 0.001) {
                l_7741 = self.g_G_7135.r().L_.r().at(h_7738).get(i_7736);;
                t_7740 = 0;;
                'l2: while (t_7740 < 3) {
                    { let t0 = t_7740; let t1 = r_7739.get(t0); let t2 = (t1 + (self.g_HWT_7163.r().get(h_7738) * ((self.g_PA_7203.at(h_7738).get((n_7737 + t_7740)) * (1.0 - l_7741)) + (self.g_PB_7204.at(h_7738).get((n_7737 + t_7740)) * l_7741)))); r_7739.set(t0, t2);  };
                    t_7740 = t_7740 + 1;
                }
            }
            h_7738 = h_7738 + 1;
        }
        return r_7739.clone();
    }

    fn f_bl3_618_4(&self, j_4057: f64, c_4058: &Arr<f64>, a_4059: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_4058.get(0) - (l_g_fb_5.getif(j_4057) as f64)) * (a_4059 as f64))); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (j_4057 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_4058.get(1) - (l_g_fb_5.getif((j_4057 + 1.0)) as f64)) * (a_4059 as f64))); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (j_4057 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_4058.get(2) - (l_g_fb_5.getif((j_4057 + 2.0)) as f64)) * (a_4059 as f64))); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_floeAt_1187(&self, k_7799: &R<S9>, s_7800: &R<S6>, B_7801: &R<S35>, x_7802: f64, y0_7803: f64, z_7804: f64, n_7805: i64, dim_7806: f64) {
        let mut bob_7807: f64 = f64::NAN;
        let mut y_7808: i64 = 0;
        let mut i_7809: i64 = 0;
        let mut j_7810: i64 = 0;
        let mut c_7811: f64 = f64::NAN;
        let mut X_7812: i64 = 0;
        let mut Y_7813: f64 = f64::NAN;
        let mut f_7814: f64 = f64::NAN;
        let mut le_7815: bool = false;
        let mut cs_7816: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut ph_7817: f64 = f64::NAN;
        let mut r_7818: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10756: i64 = 0;
        let mut f_2_10757: f64 = f64::NAN;
        let mut j_2_10758: i64 = 0;
        let mut i_3_10760: i64 = 0;
        let mut c_3_10762: f64 = f64::NAN;
        let mut X_3_10764: i64 = 0;
        let mut Y_3_10766: i64 = 0;
        bob_7807 = ((m::sin(((k_7799.t_.get() * (1.0 + self.g_P_7160.d[5].get())) + ((n_7805 * 2) as f64))) * (0.35 + ((m::max(0.0, (self.g_P_7160.d[5].get() - 0.4)) * 2.4) * (1.3 - z_7804)))) - (self.f_wash_1197_0(&s_7800, y0_7803) * 1.4));
        y_7808 = i64f(m::round((y0_7803 + bob_7807)));
        f_7814 = (if ((self.g_P_7160.d[13].get() > 0.02) || (self.g_P_7160.d[14].get() > 0.02)) { self.f_fogc_1183((x_7802 + (B_7801.w_.get() / 2.0)), y0_7803, z_7804, k_7799.t_.get()) } else { 0.0 });
        le_7815 = ((x_7802 + (B_7801.w_.get() / 2.0)) < 84.0);
        ph_7817 = (0.5 + (0.5 * m::sin(((s_7800.cy_.get() * 0.07) + ((n_7805 as f64) * 1.7)))));
        x_2_10756 = i64f(m::round(x_7802));;
        f_2_10757 = m::max(f_7814, { let t0 = dim_7806; if tr(t0) { t0 } else { 0.0 } });;
        cs_7816 = (Arr::<[f64; 3]>::of(vec![<[f64; 3]>::u(), <[f64; 3]>::u(), [0.55, (if le_7815 { 0.6 } else { 0.12 }), 0.3], [0.8, (if le_7815 { 0.35 } else { 0.4 }), 0.45], [1.0, (if le_7815 { 0.3 } else { 0.85 }), 0.85]])).map(|b0_: [f64; 3], b1_: i64| -> Arr<f64> { let mut L_7819: [f64; 3] = b0_; let mut t_7820: i64 = b1_;         return (if L_7819.some() { self.f_mix_4(&self.f_lit_1138_1(&self.f_C_1(&(if (t_7820 == 2) { Arr::of(vec![140.0, 196.0, 236.0]) } else { (if (t_7820 == 3) { Arr::of(vec![196.0, 228.0, 248.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }) })), L_7819, 1.25), &self.g_CUR_7162.r().get(5), f_2_10757) } else { <Arr<f64>>::u() });
 });;
        let _ = cs_7816.clone().push(self.f_mix_4(&self.f_lit_1138_1(&self.f_C_1(&(if (ph_7817 > 0.5) { Arr::of(vec![84.0, 196.0, 228.0]) } else { Arr::of(vec![92.0, 176.0, 236.0]) })), [0.9, 0.35, 0.5], 1.4), &self.g_CUR_7162.r().get(5), f_2_10757));
        r_7818 = self.f_mix_4(&self.f_wcol_1177_0(3, ((x_2_10756 as f64) + (B_7801.w_.get() / 2.0)), y_7808), &self.g_CUR_7162.r().get(5), f_2_10757);;
        j_7810 = 0;;
        'l1: while ((j_7810 as f64) < B_7801.h_.get()) {
            i_7809 = 0;;
            'l2: while (i_7809 < self.st.len(B_7801.r_.r().get(j_7810))) {
                'c2: {
                    c_7811 = (self.st.code_at(B_7801.r_.r().get(j_7810), (i_7809 as f64)) - 48.0);;
                    if (c_7811 < 0.0) {
                        break 'c2;
                    }
                    X_7812 = (x_2_10756 + i_7809);;
                    Y_7813 = ((((y_7808 as f64) - B_7801.h_.get()) + 1.0) + (j_7810 as f64));;
                    if (((X_7812 < 0) || (X_7812 >= 128)) || !(self.g_G_7135.r().op_.r().getif(((Y_7813 * 128.0) + (X_7812 as f64))) != 0)) {
                        break 'c2;
                    }
                    self.f_bl3_618_4((((Y_7813 * 128.0) + (X_7812 as f64)) * 3.0), &cs_7816.getf(c_7811), 1);
                }
                i_7809 = i_7809 + 1;
            }
            j_7810 = j_7810 + 1;
        }
        i_3_10760 = 0;;
        'l3: while ((i_3_10760 as f64) < B_7801.w_.get()) {
            'c3: {
                X_3_10764 = (x_2_10756 + i_3_10760);;
                if ((X_3_10764 < 0) || (X_3_10764 >= 128)) {
                    break 'c3;
                }
                j_2_10758 = 1;;
                'l4: while ((j_2_10758 as f64) < m::min(5.0, B_7801.h_.get())) {
                    'c4: {
                        c_3_10762 = (self.st.code_at(B_7801.r_.r().getf((B_7801.h_.get() - (j_2_10758 as f64))), (i_3_10760 as f64)) - 48.0);;
                        if (!(c_3_10762 > 0.0) && (j_2_10758 > 1)) {
                            break 'c4;
                        }
                        Y_3_10766 = (y_7808 + j_2_10758);;
                        if (!(self.g_G_7135.r().wm_.r().geti(((Y_3_10766 * 128) + X_3_10764)) != 0) || (self.g_G_7135.r().kind_.r().geti(((Y_3_10766 * 128) + X_3_10764)) != 2)) {
                            break 'c4;
                        }
                        self.f_bl3_618_0((((Y_3_10766 * 128) + X_3_10764) * 3), &(if (j_2_10758 == 1) { r_7818.clone() } else { { let t1 = cs_7816.getf(m::min(4.0, c_3_10762)); if t1.some() { t1 } else { r_7818.clone() } } }), ((if (j_2_10758 == 1) { 0.8 } else { (0.42 - ((j_2_10758 as f64) * 0.05)) }) * (1.0 - (0.6 * m::min(1.0, self.g_P_7160.d[5].get())))));
                    }
                    j_2_10758 = j_2_10758 + 1;
                }
            }
            i_3_10760 = i_3_10760 + 1;
        }
    }

    fn f_berg_1189(&self, k_7821: &R<S9>, s_7822: &R<S6>, n_7823: i64) {
        let mut q_7824: R<S33> = <R<S33>>::u();
        q_7824 = self.g_DR_7227.get(n_7823);
        self.f_floeAt_1187(&k_7821, &s_7822, &self.g_BG_7226.dg(q_7824.b_.get()), (q_7824.x_.get() - (q_7824.a_.get() * m::cos((((s_7822.bd_.get() * q_7824.v_.get()) / q_7824.a_.get()) + q_7824.p_.get())))), q_7824.y_.get(), q_7824.z_.get(), n_7823, f64::NAN);
    }

    fn f_wcol_1177_1(&self, j_7733: i64, x_7734: i64, y_7735: f64) -> Arr<f64> {
        let mut i_7736: i64 = 0;
        let mut n_7737: i64 = 0;
        let mut h_7738: i64 = 0;
        let mut r_7739: Arr<f64> = <Arr<f64>>::u();
        let mut t_7740: i64 = 0;
        let mut l_7741: f64 = f64::NAN;
        i_7736 = ((self.f_clamp_2_3(i64f(m::round(y_7735)), 36, 63) * 128) + self.f_clamp_2_3(x_7734, 0, 127));
        n_7737 = ((if (j_7733 == 4) { 63 } else { (if (j_7733 == 3) { 58 } else { (50 + j_7733) }) }) * 3);
        r_7739 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        h_7738 = 0;;
        'l1: while (h_7738 < 3) {
            if (self.g_HWT_7163.r().get(h_7738) > 0.001) {
                l_7741 = self.g_G_7135.r().L_.r().at(h_7738).get(i_7736);;
                t_7740 = 0;;
                'l2: while (t_7740 < 3) {
                    { let t0 = t_7740; let t1 = r_7739.get(t0); let t2 = (t1 + (self.g_HWT_7163.r().get(h_7738) * ((self.g_PA_7203.at(h_7738).get((n_7737 + t_7740)) * (1.0 - l_7741)) + (self.g_PB_7204.at(h_7738).get((n_7737 + t_7740)) * l_7741)))); r_7739.set(t0, t2);  };
                    t_7740 = t_7740 + 1;
                }
            }
            h_7738 = h_7738 + 1;
        }
        return r_7739.clone();
    }

    fn f_m1_619_2(&self, v_4060: i64, n_4061: i64) -> f64 {
        let mut v_2_9552: f64 = f64::NAN;
        v_2_9552 = ((v_4060 as f64) % (n_4061 as f64));;
        return (if (v_2_9552 < 0.0) { (v_2_9552 + (n_4061 as f64)) } else { v_2_9552 });
    }

    fn f_px_20_1(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8224: i64 = 0;
        let mut y_2_8225: i64 = 0;
        let mut c_2_8226: Arr<f64> = <Arr<f64>>::u();
        x_2_8224 = i64f(m::floor(x_367));;
        y_2_8225 = i64f(m::floor(y_368));;
        if (((((x_2_8224 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8224 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8225 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8225 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8226 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8225 * 128) + x_2_8224) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8226.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8226.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8226.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8226.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8226.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8226.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_swell__1179(&self, k_7749: &R<S9>, n_7750: i64) {
        let mut q_7751: [f64; 4] = <[f64; 4]>::u();
        let mut A_7752: f64 = f64::NAN;
        let mut x_7753: i64 = 0;
        let mut u_7754: f64 = f64::NAN;
        let mut c_7755: f64 = f64::NAN;
        let mut h_7756: f64 = f64::NAN;
        let mut y_7757: i64 = 0;
        let mut y0_7758: i64 = 0;
        let mut j_7759: i64 = 0;
        let mut i_7760: i64 = 0;
        let mut v_7761: f64 = f64::NAN;
        let mut C_7762: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut id_7763: i64 = 0;
        let mut g_7764: f64 = f64::NAN;
        let mut w_7765: f64 = f64::NAN;
        let mut D_7766: Arr<f64> = <Arr<f64>>::u();
        let mut off_7767: f64 = f64::NAN;
        let mut f_7768: bool = false;
        let mut e_7769: f64 = f64::NAN;
        let mut u_2_10739: i64 = 0;
        let mut v_2_10744: f64 = f64::NAN;
        let mut i_3_10752: i64 = 0;
        q_7751 = self.g_SW_7219.get(n_7750);
        A_7752 = ((q_7751[1] * self.f_clamp_2_0(((self.g_P_7160.d[5].get() - 0.4) / 0.85), 0, 1)) * (0.2 + (0.8 * self.g_P_7160.d[11].get())));
        off_7767 = (k_7749.t_.get() * q_7751[3]);
        if (A_7752 < 0.4) {
            return;
        }
        C_7762 = Arr::<Arr<f64>>::of(vec![self.f_wcol_1177_1(0, 50, q_7751[0]), self.f_wcol_1177_1(1, 50, q_7751[0]), self.f_wcol_1177_1(2, 50, q_7751[0]), self.f_wcol_1177_1(3, 50, q_7751[0]), self.f_wcol_1177_1(4, 50, q_7751[0])]);;
        D_7766 = Arr::of([C_7762.at(0).get(0), C_7762.at(0).get(1), C_7762.at(0).get(2)].to_vec()).map(|b0_: f64, b1_: i64| -> f64 { let mut v_7770: f64 = b0_; let mut i_7771: i64 = b1_;         return (v_7770 * ((vg(&([0.76, 0.79, 0.83]), i_7771) + ((0.2 - ((i_7771 as f64) * 0.03)) * self.g_HWT_7163.r().get(2))) + (0.06 * self.g_HWT_7163.r().get(1))));
 });;
        w_7765 = self.f_clamp_2_0((self.g_P_7160.d[11].get() * 1.6), 0, 1);;
        y0_7758 = i64f(m::round(q_7751[0]));;
        x_7753 = 44;;
        'l1: while (x_7753 < 114) {
            'c1: {
                u_7754 = (((((x_7753 as f64) - off_7767) / q_7751[2]) + ((n_7750 as f64) * 0.41)) + 0.1);;
                id_7763 = i64f(m::floor(u_7754));;
                c_7755 = (u_7754 - (id_7763 as f64));;
                g_7764 = (0.7 + (0.45 * self.f_hsh_615_0(((self.f_m1_619_2(id_7763, 97) * 5.3) + (n_7750 as f64)))));;
                v_7761 = self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), (((x_7753 * 6) as f64) - (off_7767 * 6.0)), ((n_7750 * 15) + 3));;
                f_7768 = (c_7755 < 0.7);;
                e_7769 = (if f_7768 { (c_7755 / 0.7) } else { ((1.0 - c_7755) / 0.3) });;
                h_7756 = (((A_7752 * g_7764) * (if f_7768 { m::pow(e_7769, 1.7) } else { m::pow(e_7769, 1.25) })) + (if (e_7769 > 0.2) { ((v_7761 - 0.5) * 0.8) } else { 0.0 }));;
                j_7759 = i64f(m::round(h_7756));;
                if (j_7759 < 1) {
                    break 'c1;
                }
                y_7757 = 0;;
                'l2: while (y_7757 < j_7759) {
                    'c2: {
                        i_7760 = (((y0_7758 - y_7757) * 128) + x_7753);;
                        if (((y0_7758 - y_7757) > 48) || (!(self.g_G_7135.r().op_.r().geti(i_7760) != 0) && !(self.g_G_7135.r().wm_.r().geti(i_7760) != 0))) {
                            break 'c2;
                        }
                        u_2_10739 = ((j_7759 - 1) - y_7757);;
                        self.f_bl3_618_0((i_7760 * 3), &(if (f_7768 || (c_7755 < (0.7 + (((u_2_10739 as f64) / (A_7752 + 1.0)) * 0.17)))) { (if (((u_2_10739 < 1) && (e_7769 > 0.45)) || ((e_7769 > 0.8) && (u_2_10739 < 2))) { C_7762.get(4) } else { (if ((u_2_10739 < 1) || (((u_2_10739 as f64) < (A_7752 * 0.3)) && (e_7769 > 0.5))) { C_7762.get(3) } else { (if (((e_7769 > 0.35) && ((((i64f(m::round(((x_7753 as f64) - off_7767))) + (u_2_10739 * 2)) + 9900) % 11) < 2)) && (u_2_10739 < 5)) { C_7762.get(3) } else { (if ((u_2_10739 as f64) < (A_7752 * 0.55)) { C_7762.get(2) } else { C_7762.get(1) }) }) }) }) } else { (if ((u_2_10739 < 1) && (e_7769 > 0.8)) { C_7762.get(4) } else { D_7766.clone() }) }), (w_7765 * 0.97));
                    }
                    y_7757 = y_7757 + 1;
                }
                if ((n_7750 > 0) && (e_7769 > 0.86)) {
                    i_3_10752 = 0;;
                    'l3: while (i_3_10752 < 4) {
                        v_2_10744 = self.f_hsh_615_0(((((id_7763 as f64) * 3.1) + ((i_3_10752 as f64) * 7.7)) + ((i64f(m::round(((x_7753 as f64) - off_7767))) as f64) * 1.7)));;
                        if (v_2_10744 > 0.5) {
                            self.f_px_20_1((((x_7753 + 1) as f64) + ((i_3_10752 as f64) * 1.5)), ((((y0_7758 - j_7759) + (if (i_3_10752 > 2) { 1 } else { 0 })) as f64) - (if (i_3_10752 < 3) { ((i_3_10752 as f64) * 0.8) } else { 0.0 })), &C_7762.get(4), (w_7765 * (0.95 - ((i_3_10752 as f64) * 0.2))));
                        }
                        i_3_10752 = i_3_10752 + 1;
                    }
                }
            }
            x_7753 = x_7753 + 1;
        }
    }

    fn f_pans_1190(&self, k_7825: &R<S9>, s_7826: &R<S6>) {
        let mut i_7827: i64 = 0;
        let mut x_7828: f64 = f64::NAN;
        let mut w_7829: R<S14> = <R<S14>>::u();
        let mut a_7830: f64 = f64::NAN;
        let mut u_7831: f64 = f64::NAN;
        w_7829 = s_7826.wt_.get();
        a_7830 = m::max(w_7829.d[8].get(), w_7829.d[5].get());
        {  let t0 = self.f_clamp_2_0((s_7826.pq_.get() + ((if ((s_7826.sc_.get() == Sym(134)) || (s_7826.sc_.get() == Sym(131))) { k_7825.dt_.get() } else { (-k_7825.dt_.get()) }) / 9.0)), 0, 1); s_7826.pq_.set(t0); };
        if (s_7826.pq_.get() > 0.01) {
            i_7827 = 0;;
            'l1: while (i_7827 < 5) {
                u_7831 = self.f_m1_619_0(((s_7826.bd_.get() * 1.6) + ((i_7827 * 17) as f64)), 85);;
                x_7828 = ((116.0 - u_7831) - ((1.0 - self.f_smooth01_150_4(s_7826.pq_.get(), 0, 1)) * -70.0));;
                self.f_floeAt_1187(&k_7825, &s_7826, &self.g_BG_7226.d[4].get(), (x_7828 - 4.0), vg(&([42.5, 45.0, 40.5, 46.0, 43.6]), i_7827), 0.46, (i_7827 + 5), f64::NAN);
                i_7827 = i_7827 + 1;
            }
        }
    }

    fn f_wash_1197_1(&self, s_7884: &R<S6>, y_7885: i64) -> f64 {
        let mut d_7886: f64 = f64::NAN;
        if ((s_7884.cal_.get() < 2.6) || (s_7884.cal_.get() > 13.0)) {
            return 0.0;
        }
        d_7886 = (((y_7885 as f64) - self.f_front_1196(s_7884.cal_.get())) / 2.2);
        return m::exp(((-d_7886) * d_7886));
    }

    fn f_lit_1138_2(&self, c_7450: &Arr<f64>, L_7451: &Arr<f64>, bo_7452: f64) -> Arr<f64> {
        let mut r_7453: Arr<f64> = <Arr<f64>>::u();
        let mut i_7454: i64 = 0;
        let mut j_7455: i64 = 0;
        let mut m_7456: f64 = f64::NAN;
        let mut w_7457: f64 = f64::NAN;
        let mut l_7458: f64 = f64::NAN;
        let mut u_7459: f64 = f64::NAN;
        let mut q_7460: f64 = f64::NAN;
        let mut j_3_10626: i64 = 0;
        r_7453 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7456 = (((c_7450.get(0) * 0.3) + (c_7450.get(1) * 0.55)) + (c_7450.get(2) * 0.15));
        i_7454 = 0;;
        'l1: while (i_7454 < 3) {
            'c1: {
                w_7457 = self.g_HWT_7163.r().get(i_7454);;
                if (w_7457 < 0.001) {
                    break 'c1;
                }
                l_7458 = L_7451.get(i_7454);;
                q_7460 = (if (i_7454 != 0) { 0.76 } else { 0.97 });;
                j_7455 = 0;;
                'l2: while (j_7455 < 3) {
                    u_7459 = ((c_7450.get(j_7455) * q_7460) + (m_7456 * (1.0 - q_7460)));;
                    { let t0 = j_7455; let t1 = r_7453.get(t0); let t2 = (t1 + (((w_7457 * u_7459) * (((self.g_SK_7161.r().at(i_7454).at(3).get(j_7455) * (1.0 - l_7458)) * (if (i_7454 != 0) { { let t3 = bo_7452; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7161.r().at(i_7454).at(4).get(j_7455) * l_7458))) / 255.0)); r_7453.set(t0, t2);  };
                    j_7455 = j_7455 + 1;
                }
            }
            i_7454 = i_7454 + 1;
        }
        j_3_10626 = 0;;
        'l3: while (j_3_10626 < 3) {
            r_7453.set(j_3_10626, m::min(255.0, r_7453.get(j_3_10626)));;
            j_3_10626 = j_3_10626 + 1;
        }
        return r_7453.clone();
    }

    fn f_inside_1192(&self, x_7836: f64, y_7837: f64) -> bool {
        let mut i_7838: i64 = 0;
        let mut j_7839: i64 = 0;
        let mut r_7840: bool = false;
        let mut a_7841: [f64; 2] = <[f64; 2]>::u();
        let mut b_7842: [f64; 2] = <[f64; 2]>::u();
        r_7840 = false;
        i_7838 = 0;; j_7839 = (self.g_BO_7232.len() - 1);;
        'l1: while (i_7838 < self.g_BO_7232.len()) {
            a_7841 = self.g_BO_7232.get(i_7838);;
            b_7842 = self.g_BO_7232.get(j_7839);;
            if (((a_7841[1] > y_7837) != (b_7842[1] > y_7837)) && (x_7836 < ((((b_7842[0] - a_7841[0]) * (y_7837 - a_7841[1])) / (b_7842[1] - a_7841[1])) + a_7841[0]))) {
                r_7840 = !r_7840;;
            }
            j_7839 = { let o_ = i_7838; i_7838 = o_ + 1; o_ };;
        }
        return r_7840;
    }

    fn f_sm__1110_2(&self, N_7297: &Ta<f32>, x_7298: i64, y_7299: f64) -> f64 {
        let mut xi_7300: i64 = 0;
        let mut yi_7301: i64 = 0;
        let mut u_7302: i64 = 0;
        let mut v_7303: f64 = f64::NAN;
        let mut a_7304: i64 = 0;
        let mut b_7305: i64 = 0;
        let mut z_7306: i64 = 0;
        xi_7300 = x_7298;
        yi_7301 = i64f(m::floor(y_7299));
        u_7302 = (x_7298 - xi_7300);
        v_7303 = (y_7299 - (yi_7301 as f64));
        a_7304 = i32i(i32i((i32i(yi_7301) & i32i(63))) << (8 & 31));
        b_7305 = i32i(i32i((i32i((yi_7301 + 1)) & i32i(63))) << (8 & 31));
        z_7306 = (i32i((xi_7300 + 1)) & i32i(255));
        xi_7300 = (i32i(xi_7300) & i32i(255));;
        return ((((N_7297.get((a_7304 + xi_7300)) * ((1 - u_7302) as f64)) + (N_7297.get((a_7304 + z_7306)) * (u_7302 as f64))) * (1.0 - v_7303)) + (((N_7297.get((b_7305 + xi_7300)) * ((1 - u_7302) as f64)) + (N_7297.get((b_7305 + z_7306)) * (u_7302 as f64))) * v_7303));
    }

    fn f_bigBerg_1193(&self, k_7843: &R<S9>, s_7844: &R<S6>) {
        let mut u_7845: f64 = f64::NAN;
        let mut A_7846: f64 = f64::NAN;
        let mut x0_7847: f64 = f64::NAN;
        let mut y0_7848: f64 = f64::NAN;
        let mut a_7849: f64 = f64::NAN;
        let mut x_7850: i64 = 0;
        let mut y_7851: i64 = 0;
        let mut X_7852: i64 = 0;
        let mut Y_7853: i64 = 0;
        let mut c_7854: [f64; 2] = <[f64; 2]>::u();
        let mut q_7855: i64 = 0;
        let mut e_7856: i64 = 0;
        let mut ca_7857: f64 = f64::NAN;
        let mut sa_7858: f64 = f64::NAN;
        let mut f_7859: f64 = f64::NAN;
        let mut cs_7860: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut le_7861: bool = false;
        let mut up_7862: f64 = f64::NAN;
        let mut i_7863: i64 = 0;
        let mut R_7864: i64 = 0;
        let mut top_7865: NMap<f64> = <NMap<f64>>::u();
        let mut w_7866: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_10773: i64 = 0;
        let mut x_3_10774: f64 = f64::NAN;
        let mut x_4_10775: i64 = 0;
        let mut e_3_10777: f64 = f64::NAN;
        let mut y_3_10779: f64 = f64::NAN;
        let mut y_4_10780: i64 = 0;
        let mut X_3_10782: i64 = 0;
        let mut X_4_10783: i64 = 0;
        let mut Y_3_10785: i64 = 0;
        let mut Y_4_10786: i64 = 0;
        let mut q_3_10788: f64 = f64::NAN;
        let mut q_4_10789: i64 = 0;
        let mut c_3_10791: f64 = f64::NAN;
        let mut i_3_10794: i64 = 0;
        u_7845 = s_7844.roll_.get();
        A_7846 = s_7844.ra_.get();
        x0_7847 = (87.5 + (3.0 * m::sin(((s_7844.bd_.get() * 0.05) + 1.0))));
        y0_7848 = ((42.4 + (m::sin((k_7843.t_.get() * (0.9 + self.g_P_7160.d[5].get()))) * (0.4 + (m::max(0.0, (self.g_P_7160.d[5].get() - 0.4)) * 1.6)))) - (self.f_wash_1197_1(&s_7844, 42) * 1.4));
        a_7849 = (A_7846 + ((0.05 * m::sin((k_7843.t_.get() * 0.8))) * (1.0 + self.g_P_7160.d[5].get())));
        le_7861 = (x0_7847 < 84.0);
        R_7864 = i64f(m::round(y0_7848));
        top_7865 = <NMap<f64>>::of();
        if (u_7845 >= 0.0) {
            a_7849 = (A_7846 + (3.141592653589793 * (self.f_smooth01_150_1(u_7845, 0.4, 3.4) + (if (u_7845 > 2.6) { (((0.2 * m::sin(((u_7845 - 2.6) * 2.4))) * m::exp(((-(u_7845 - 2.6)) * 0.7))) * self.f_smooth01_150_1(u_7845, 2.6, 3.2)) } else { 0.0 }))));;
            y0_7848 = (y0_7848 + ((0.8 * m::sin((m::min(u_7845, 5.0) * 2.0))) * m::exp(((-(m::abs((u_7845 - 2.4)))) * 0.6))));;
            R_7864 = i64f(m::round(y0_7848));;
        }
        ca_7857 = m::cos(a_7849);;
        sa_7858 = m::sin(a_7849);;
        f_7859 = (if ((self.g_P_7160.d[13].get() > 0.02) || (self.g_P_7160.d[14].get() > 0.02)) { self.f_fogc_1183(x0_7847, 42.0, 0.5, k_7843.t_.get()) } else { 0.0 });;
        cs_7860 = (Arr::<Arr<Arr<f64>>>::of(vec![Arr::<Arr<f64>>::of(vec![Arr::of(vec![100.0, 180.0, 232.0]), Arr::<f64>::of(vec![0.5, (if le_7861 { 0.55 } else { 0.1 }), 0.25])]), Arr::<Arr<f64>>::of(vec![Arr::of(vec![156.0, 212.0, 244.0]), Arr::<f64>::of(vec![0.75, (if le_7861 { 0.35 } else { 0.3 }), 0.42])]), Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 255.0, 255.0]), Arr::<f64>::of(vec![1.0, (if le_7861 { 0.35 } else { 0.8 }), 0.85])]), Arr::<Arr<f64>>::of(vec![Arr::of(vec![44.0, 124.0, 216.0]), Arr::<f64>::of(vec![0.6, (if le_7861 { 0.6 } else { 0.12 }), 0.3])]), Arr::<Arr<f64>>::of(vec![Arr::of(vec![72.0, 172.0, 244.0]), Arr::<f64>::of(vec![0.8, 0.35, 0.45])]), Arr::<Arr<f64>>::of(vec![Arr::of(vec![184.0, 240.0, 255.0]), Arr::<f64>::of(vec![1.0, (if le_7861 { 0.4 } else { 0.8 }), 0.85])])])).map(|b0_: Arr<Arr<f64>>, b1_: i64| -> Arr<f64> { let mut q_7867: Arr<Arr<f64>> = b0_;         return self.f_mix_4(&self.f_lit_1138_2(&self.f_C_1(&q_7867.get(0)), &q_7867.get(1), 1.3), &self.g_CUR_7162.r().get(5), f_7859);
 });;
        w_7866 = self.f_mix_4(&self.f_wcol_1177_0(4, x0_7847, 43), &self.g_CUR_7162.r().get(5), (f_7859 * 0.7));;
        x_7850 = (-11);;
        'l1: while (x_7850 <= 11) {
            e_7856 = 0;;
            y_7851 = 11;;
            'l2: while (y_7851 >= (-4)) {
                'c2: {
                    X_7852 = (i64f(m::round(x0_7847)) + x_7850);;
                    Y_7853 = (R_7864 - y_7851);;
                    if (Y_7853 > 47) {
                        break 'l2;
                    }
                    q_7855 = ((Y_7853 * 128) + X_7852);;
                    c_7854 = [(((x_7850 as f64) * ca_7857) + ((y_7851 as f64) * sa_7858)), ((((-x_7850) as f64) * sa_7858) + ((y_7851 as f64) * ca_7857))];;
                    if !self.f_inside_1192((c_7854[0] + 0.0001), (c_7854[1] + 0.0001)) {
                        break 'c2;
                    }
                    if !(e_7856 != 0) {
                        top_7865.set((x_7850 as f64), (y_7851 as f64));;
                    }
                    e_7856 = e_7856 + 1;
                    if !(self.g_G_7135.r().op_.r().geti(q_7855) != 0) {
                        break 'c2;
                    }
                    up_7862 = (((x_7850 as f64) + ((self.f_wnoise_616_0(((y_7851 as f64) * 0.5), 3) - 0.5) * 3.0)) + (if (y_7851 > 5) { 0.0 } else { 0.6 }));;
                    i_7863 = (if ((e_7856 < 2) || ((up_7862 < (-1.5)) && (((((x_7850 as f64) * 0.9) + (y_7851 as f64)) % 5.0) > -1.0))) { 2 } else { (if (up_7862 < 2.0) { 1 } else { 0 }) });;
                    if ((((i_7863 == 2) && (up_7862 < (-1.5))) && (m::abs((((x_7850 as f64) + 5.5) + ((y_7851 as f64) * 0.5))) < 0.8)) && (e_7856 > 2)) {
                        i_7863 = 1;;
                    }
                    if (c_7854[1] < 0.4) {
                        i_7863 = (i_7863 + 3);;
                    }
                    if (y_7851 > 0) {
                        self.f_bl3_618_3((q_7855 * 3), &cs_7860.get(i_7863), 1);
                    } else {
                        if (self.g_G_7135.r().wm_.r().geti(q_7855) != 0) {
                            self.f_bl3_618_0((q_7855 * 3), &cs_7860.get((if (c_7854[1] < 0.4) { 4 } else { 1 })), (if (y_7851 == 0) { 0.75 } else { (0.34 - (0.07 * ((-y_7851) as f64))) }));
                        }
                    }
                }
                y_7851 = y_7851 - 1;
            }
            x_7850 = x_7850 + 1;
        }
        x_2_10773 = (-11);;
        'l3: while (x_2_10773 <= 11) {
            if (((top_7865.get((x_2_10773 as f64)) > 0.0) || (top_7865.get(((x_2_10773 - 1) as f64)) > 0.0)) || (top_7865.get(((x_2_10773 + 1) as f64)) > 0.0)) {
                Y_3_10785 = (R_7864 + (if ((((x_2_10773 + 40) + i64f(m::floor((k_7843.t_.get() * 1.2)))) % 9) > 4) { 1 } else { 0 }));;
                X_3_10782 = (i64f(m::round(x0_7847)) + x_2_10773);;
                if (self.g_G_7135.r().wm_.r().geti(((Y_3_10785 * 128) + X_3_10782)) != 0) {
                    self.f_bl3_618_0((((Y_3_10785 * 128) + X_3_10782) * 3), &w_7866, (if ((u_7845 >= 0.6) && (u_7845 < 5.0)) { 0.95 } else { 0.45 }));
                }
            }
            x_2_10773 = x_2_10773 + 1;
        }
        if ((u_7845 > 0.8) && (u_7845 < 5.0)) {
            e_3_10777 = m::sin((((u_7845 - 0.8) / 4.2) * 3.141592653589793));;
            i_3_10794 = 0;;
            'l4: while (i_3_10794 < 26) {
                q_3_10788 = self.f_hsh_615_0(((i_3_10794 as f64) * 3.3));;
                c_3_10791 = self.f_m1_619_0(((u_7845 * (0.9 + (q_3_10788 * 0.4))) + self.f_hsh_615_0(((i_3_10794 as f64) * 1.7))), 1);;
                x_3_10774 = (((if ((i32i(i_3_10794) & i32i(1)) != 0) { 1 } else { (-1) }) as f64) * ((6.0 + (q_3_10788 * 3.0)) + (c_3_10791 * 5.0)));;
                y_3_10779 = (((((4.0 + (7.0 * self.f_hsh_615_0(((i_3_10794 as f64) * 5.1)))) * 4.0) * c_3_10791) * (1.0 - c_3_10791)) * e_3_10777);;
                X_4_10783 = i64f(m::round((x0_7847 + x_3_10774)));;
                Y_4_10786 = i64f(m::round((((R_7864 + 1) as f64) - y_3_10779)));;
                self.g_e__7235.set(0);;
                'l5: while (self.g_e__7235.get() < 2) {
                    if ((((Y_4_10786 + self.g_e__7235.get()) > 0) && ((Y_4_10786 + self.g_e__7235.get()) < 64)) && (self.g_G_7135.r().op_.r().geti((((Y_4_10786 + self.g_e__7235.get()) * 128) + X_4_10783)) != 0)) {
                        self.f_bl3_618_0(((((Y_4_10786 + self.g_e__7235.get()) * 128) + X_4_10783) * 3), &w_7866, (0.9 * (1.0 - (c_3_10791 * 0.5))));
                    }
                    self.g_e__7235.set(self.g_e__7235.get() + 1);
                }
                i_3_10794 = i_3_10794 + 1;
            }
            x_4_10775 = (-9);;
            'l6: while (x_4_10775 < 10) {
                y_4_10780 = 0;;
                'l7: while ((y_4_10780 as f64) < ({ let t0 = top_7865.get((x_4_10775 as f64)); if tr(t0) { t0 } else { 0.0 } } - 1.0)) {
                    if (self.f_sm__1110_2(&self.g_G_7135.r().nb_.get(), (x_4_10775 * 9), (((y_4_10780 * 4) as f64) + (k_7843.t_.get() * 30.0))) > 0.62) {
                        q_4_10789 = ((((R_7864 - y_4_10780) * 128) + i64f(m::round(x0_7847))) + x_4_10775);;
                        if (self.g_G_7135.r().op_.r().geti(q_4_10789) != 0) {
                            self.f_bl3_618_0((q_4_10789 * 3), &w_7866, (0.6 * e_3_10777));
                        }
                    }
                    y_4_10780 = y_4_10780 + 1;
                }
                x_4_10775 = x_4_10775 + 1;
            }
        }
    }

    fn f_ghost_1191(&self, k_7832: &R<S9>, s_7833: &R<S6>) {
        let mut on_7834: bool = false;
        let mut u_7835: f64 = f64::NAN;
        on_7834 = (s_7833.sc_.get() == Sym(145));
        if s_7833.first_.get() {
            s_7833.gh_.set(((if on_7834 { 40 } else { (-1) }) as f64));;
        }
        if (s_7833.gh_.get() < 0.0) {
            if (on_7834 && (self.g_P_7160.d[13].get() > 0.6)) {
                s_7833.gh_.set(1e-9);;
            } else {
                return;
            }
        }
        {  let t0 = s_7833.gh_.get(); let t1 = (t0 + (k_7832.dt_.get() * (if (on_7834 || (s_7833.gh_.get() < 12.0)) { 1.0 } else { 2.4 }))); s_7833.gh_.set(t1);  };
        if (s_7833.gh_.get() > 90.0) {
            s_7833.gh_.set((if on_7834 { 1e-9 } else { -1.0 }));;
        }
        if (s_7833.gh_.get() >= 0.0) {
            u_7835 = (s_7833.gh_.get() / 90.0);
            self.f_floeAt_1187(&k_7832, &s_7833, &self.g_BG_7226.d[5].get(), (116.0 - (u_7835 * 92.0)), 43.6, 0.3, 11, (0.2 * self.g_P_7160.d[13].get()));
        }
    }

    fn f_tint_1140_0(&self, c_7466: &Arr<f64>, l_7467: [f64; 3]) -> Arr<f64> {
        return self.f_lit_1138_1(&self.f_C_1(&c_7466), { let t0 = l_7467; if t0.some() { t0 } else { [0.9, 0.35, 0.55] } }, 1.4);
    }

    fn f_lit_1138_3(&self, c_7450: &Arr<f64>, L_7451: f64, bo_7452: f64) -> Arr<f64> {
        let mut r_7453: Arr<f64> = <Arr<f64>>::u();
        let mut i_7454: i64 = 0;
        let mut j_7455: i64 = 0;
        let mut m_7456: f64 = f64::NAN;
        let mut w_7457: f64 = f64::NAN;
        let mut l_7458: f64 = f64::NAN;
        let mut u_7459: f64 = f64::NAN;
        let mut q_7460: f64 = f64::NAN;
        let mut j_3_10626: i64 = 0;
        r_7453 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7456 = (((c_7450.get(0) * 0.3) + (c_7450.get(1) * 0.55)) + (c_7450.get(2) * 0.15));
        i_7454 = 0;;
        'l1: while (i_7454 < 3) {
            'c1: {
                w_7457 = self.g_HWT_7163.r().get(i_7454);;
                if (w_7457 < 0.001) {
                    break 'c1;
                }
                l_7458 = L_7451;;
                q_7460 = (if (i_7454 != 0) { 0.76 } else { 0.97 });;
                j_7455 = 0;;
                'l2: while (j_7455 < 3) {
                    u_7459 = ((c_7450.get(j_7455) * q_7460) + (m_7456 * (1.0 - q_7460)));;
                    { let t0 = j_7455; let t1 = r_7453.get(t0); let t2 = (t1 + (((w_7457 * u_7459) * (((self.g_SK_7161.r().at(i_7454).at(3).get(j_7455) * (1.0 - l_7458)) * (if (i_7454 != 0) { { let t3 = bo_7452; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7161.r().at(i_7454).at(4).get(j_7455) * l_7458))) / 255.0)); r_7453.set(t0, t2);  };
                    j_7455 = j_7455 + 1;
                }
            }
            i_7454 = i_7454 + 1;
        }
        j_3_10626 = 0;;
        'l3: while (j_3_10626 < 3) {
            r_7453.set(j_3_10626, m::min(255.0, r_7453.get(j_3_10626)));;
            j_3_10626 = j_3_10626 + 1;
        }
        return r_7453.clone();
    }

    fn f_tint_1140_1(&self, c_7466: &Arr<f64>, l_7467: f64) -> Arr<f64> {
        return self.f_lit_1138_3(&self.f_C_1(&c_7466), l_7467, 1.4);
    }

    fn f_wcol_1177_2(&self, j_7733: i64, x_7734: i64, y_7735: i64) -> Arr<f64> {
        let mut i_7736: i64 = 0;
        let mut n_7737: i64 = 0;
        let mut h_7738: i64 = 0;
        let mut r_7739: Arr<f64> = <Arr<f64>>::u();
        let mut t_7740: i64 = 0;
        let mut l_7741: f64 = f64::NAN;
        i_7736 = ((self.f_clamp_2_3(y_7735, 36, 63) * 128) + self.f_clamp_2_3(x_7734, 0, 127));
        n_7737 = ((if (j_7733 == 4) { 63 } else { (if (j_7733 == 3) { 58 } else { (50 + j_7733) }) }) * 3);
        r_7739 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        h_7738 = 0;;
        'l1: while (h_7738 < 3) {
            if (self.g_HWT_7163.r().get(h_7738) > 0.001) {
                l_7741 = self.g_G_7135.r().L_.r().at(h_7738).get(i_7736);;
                t_7740 = 0;;
                'l2: while (t_7740 < 3) {
                    { let t0 = t_7740; let t1 = r_7739.get(t0); let t2 = (t1 + (self.g_HWT_7163.r().get(h_7738) * ((self.g_PA_7203.at(h_7738).get((n_7737 + t_7740)) * (1.0 - l_7741)) + (self.g_PB_7204.at(h_7738).get((n_7737 + t_7740)) * l_7741)))); r_7739.set(t0, t2);  };
                    t_7740 = t_7740 + 1;
                }
            }
            h_7738 = h_7738 + 1;
        }
        return r_7739.clone();
    }

    fn f_seal_1202(&self, k_7924: &R<S9>, s_7925: &R<S6>) {
        let mut u_7926: f64 = f64::NAN;
        let mut y_7927: f64 = f64::NAN;
        let mut i_7928: i64 = 0;
        let mut j_7929: i64 = 0;
        let mut c_7930: Sym = Sym(0);
        let mut X_7931: f64 = f64::NAN;
        let mut Y_7932: i64 = 0;
        let mut up_7933: f64 = f64::NAN;
        let mut p_7934: R<S36> = <R<S36>>::u();
        let mut w_7935: Arr<f64> = <Arr<f64>>::u();
        let mut L_7936: Arr<Sym> = <Arr<Sym>>::u();
        let mut i_3_10824: i64 = 0;
        let mut Y_3_10827: i64 = 0;
        u_7926 = s_7925.seal_.get();
        if (u_7926 < 0.0) {
            return;
        }
        up_7933 = (self.f_smooth01_150_2(u_7926, 0, 1.1) * (1.0 - self.f_smooth01_150_4(u_7926, 7, 8)));;
        p_7934 = { let t0: Arr<f64> = self.f_tint_1140_0(&Arr::of(vec![102.0, 114.0, 142.0]), [0.9, 0.4, 0.75]); let t1: Arr<f64> = self.f_tint_1140_0(&Arr::of(vec![164.0, 176.0, 200.0]), [1.0, 0.6, 0.9]); let t2: Arr<f64> = self.f_tint_1140_1(&Arr::of(vec![16.0, 20.0, 28.0]), 0.6); let t3: Arr<f64> = self.f_tint_1140_1(&Arr::of(vec![32.0, 36.0, 44.0]), 0.6); let t4: Arr<f64> = self.f_tint_1140_0(&Arr::of(vec![232.0, 236.0, 248.0]), [1.0, 0.6, 0.9]); R::new(S36 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4)], x: Default::default() }) };;
        L_7936 = self.g_SEAL_7242.get((if ((u_7926 > 2.4) && (u_7926 < 5.0)) { 1 } else { 0 }));;
        y_7927 = ((45.4 + ((1.0 - up_7933) * 5.0)) + (m::sin((k_7924.t_.get() * 1.7)) * 0.4));;
        X_7931 = (57.0 + (u_7926 * 0.8));;
        w_7935 = self.f_wcol_1177_2(4, 68, 46);;
        j_7929 = 0;;
        'l1: while (j_7929 < 5) {
            i_7928 = 0;;
            'l2: while (i_7928 < 12) {
                'c2: {
                    c_7930 = self.st.char_at(L_7936.get(j_7929), (i_7928 as f64));;
                    Y_7932 = ((i64f(m::round(y_7927)) - 4) + j_7929);;
                    if ((c_7930 == Sym(48)) || (Y_7932 > 45)) {
                        break 'c2;
                    }
                    if (self.g_G_7135.r().op_.r().geti((((Y_7932 * 128) + i64f(m::round(X_7931))) + i_7928)) != 0) {
                        self.f_px_20_0((i64f(m::round(X_7931)) + i_7928), Y_7932, &p_7934.dg(c_7930), f64::NAN);
                    }
                }
                i_7928 = i_7928 + 1;
            }
            j_7929 = j_7929 + 1;
        }
        if (up_7933 > 0.2) {
            i_3_10824 = (-3);;
            'l3: while (i_3_10824 < 13) {
                if (((i_3_10824 + i64f(m::floor((k_7924.t_.get() * 2.0)))) % 3) != 0) {
                    Y_3_10827 = (46 + (if ((i_3_10824 < 0) || (i_3_10824 > 9)) { 0 } else { 1 }));;
                    if (self.g_G_7135.r().wm_.r().geti((((Y_3_10827 * 128) + i64f(m::round(X_7931))) + i_3_10824)) != 0) {
                        self.f_px_20_0((i64f(m::round(X_7931)) + i_3_10824), Y_3_10827, &w_7935, (0.7 * up_7933));
                    }
                }
                i_3_10824 = i_3_10824 + 1;
            }
        }
    }

    fn f_white_1139_1(&self, L_7461: [f64; 3], lean_7462: f64) -> Arr<f64> {
        let mut c_7463: [f64; 3] = <[f64; 3]>::u();
        let mut m_7464: f64 = f64::NAN;
        let mut l_7465: f64 = f64::NAN;
        c_7463 = self.f_lit_1138_0([255.0, 255.0, 255.0], L_7461, f64::NAN);
        m_7464 = m::max(m::max(c_7463[0], c_7463[1]), c_7463[2]);
        l_7465 = (if lean_7462.is_nan() { 0.6 } else { lean_7462 });
        return Arr::<f64>::of(vec![(m_7464 + ((c_7463[0] - m_7464) * l_7465)), (m_7464 + ((c_7463[1] - m_7464) * l_7465)), (m_7464 + ((c_7463[2] - m_7464) * l_7465))]);
    }

    fn f_powder_1218(&self, k_8142: &R<S9>, s_8143: &R<S6>) {
        let mut a_8144: f64 = f64::NAN;
        let mut i_8145: i64 = 0;
        let mut u_8146: f64 = f64::NAN;
        let mut x_8147: i64 = 0;
        let mut y_8148: i64 = 0;
        let mut q_8149: [f64; 2] = <[f64; 2]>::u();
        let mut c_8150: Arr<f64> = <Arr<f64>>::u();
        let mut j_8151: i64 = 0;
        let mut v_8152: f64 = f64::NAN;
        a_8144 = ((self.g_P_7160.d[5].get() * (1.0 - self.g_P_7160.d[10].get())) * (1.0 - (self.g_P_7160.d[11].get() * 0.7)));
        if (a_8144 < 0.2) {
            return;
        }
        c_8150 = self.f_white_1139_1([1.0, 0.9, 0.9], f64::NAN);;
        i_8145 = 0;;
        'l1: while (i_8145 < 2) {
            q_8149 = (Arr::<[f64; 2]>::of(vec![[60.0, 24.0], [101.0, 23.0]])).get(i_8145);;
            j_8151 = 0;;
            'l2: while (j_8151 < 17) {
                'c2: {
                    u_8146 = ((j_8151 as f64) / 17.0);;
                    v_8152 = self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), ((((j_8151 * 9) as f64) - (k_8142.t_.get() * 34.0)) + ((i_8145 * 50) as f64)), (12 + (i_8145 * 9)));;
                    if (v_8152 < (0.36 + (u_8146 * 0.24))) {
                        break 'c2;
                    }
                    x_8147 = i64f(m::round(((q_8149[0] + 1.0) + (j_8151 as f64))));;
                    y_8148 = i64f(m::round((((q_8149[1] - 1.0) - (u_8146 * 4.0)) + ((m::sin((((j_8151 as f64) * 0.5) - (k_8142.t_.get() * 3.0))) * u_8146) * 1.6))));;
                    if ((x_8147 < 128) && (self.g_G_7135.r().op_.r().geti(((y_8148 * 128) + x_8147)) != 0)) {
                        self.f_px_20_0(x_8147, y_8148, &c_8150, ((a_8144 * (1.0 - u_8146)) * 0.9));
                        if ((v_8152 > 0.55) && (self.g_G_7135.r().op_.r().geti((((y_8148 + 1) * 128) + x_8147)) != 0)) {
                            self.f_px_20_0(x_8147, (y_8148 + 1), &c_8150, ((a_8144 * (1.0 - u_8146)) * 0.6));
                        }
                    }
                }
                j_8151 = j_8151 + 1;
            }
            i_8145 = i_8145 + 1;
        }
    }

    fn f_lit_1138_4(&self, c_7450: [f64; 3], L_7451: f64, bo_7452: f64) -> [f64; 3] {
        let mut r_7453: [f64; 3] = <[f64; 3]>::u();
        let mut i_7454: i64 = 0;
        let mut j_7455: i64 = 0;
        let mut m_7456: f64 = f64::NAN;
        let mut w_7457: f64 = f64::NAN;
        let mut l_7458: f64 = f64::NAN;
        let mut u_7459: f64 = f64::NAN;
        let mut q_7460: f64 = f64::NAN;
        let mut j_3_10626: i64 = 0;
        r_7453 = [1e-7, 1e-7, 1e-7];
        m_7456 = (((c_7450[0] * 0.3) + (c_7450[1] * 0.55)) + (c_7450[2] * 0.15));
        i_7454 = 0;;
        'l1: while (i_7454 < 3) {
            'c1: {
                w_7457 = self.g_HWT_7163.r().get(i_7454);;
                if (w_7457 < 0.001) {
                    break 'c1;
                }
                l_7458 = L_7451;;
                q_7460 = (if (i_7454 != 0) { 0.76 } else { 0.97 });;
                j_7455 = 0;;
                'l2: while (j_7455 < 3) {
                    u_7459 = ((vg(&c_7450, j_7455) * q_7460) + (m_7456 * (1.0 - q_7460)));;
                    { let t0 = j_7455; let t1 = vg(&r_7453, t0); let t2 = (t1 + (((w_7457 * u_7459) * (((self.g_SK_7161.r().at(i_7454).at(3).get(j_7455) * (1.0 - l_7458)) * (if (i_7454 != 0) { { let t3 = bo_7452; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7161.r().at(i_7454).at(4).get(j_7455) * l_7458))) / 255.0)); r_7453[t0 as usize] = t2;  };
                    j_7455 = j_7455 + 1;
                }
            }
            i_7454 = i_7454 + 1;
        }
        j_3_10626 = 0;;
        'l3: while (j_3_10626 < 3) {
            r_7453[j_3_10626 as usize] = m::min(255.0, vg(&r_7453, j_3_10626));;
            j_3_10626 = j_3_10626 + 1;
        }
        return r_7453;
    }

    fn f_white_1139_2(&self, L_7461: f64, lean_7462: f64) -> Arr<f64> {
        let mut c_7463: [f64; 3] = <[f64; 3]>::u();
        let mut m_7464: f64 = f64::NAN;
        let mut l_7465: f64 = f64::NAN;
        c_7463 = self.f_lit_1138_4([255.0, 255.0, 255.0], L_7461, f64::NAN);
        m_7464 = m::max(m::max(c_7463[0], c_7463[1]), c_7463[2]);
        l_7465 = (if lean_7462.is_nan() { 0.6 } else { lean_7462 });
        return Arr::<f64>::of(vec![(m_7464 + ((c_7463[0] - m_7464) * l_7465)), (m_7464 + ((c_7463[1] - m_7464) * l_7465)), (m_7464 + ((c_7463[2] - m_7464) * l_7465))]);
    }

    fn f_rain__1214(&self, k_8089: &R<S9>, s_8090: &R<S6>) {
        let mut i_8091: i64 = 0;
        let mut q_8092: R<S16> = <R<S16>>::u();
        let mut j_8093: i64 = 0;
        let mut a_8094: f64 = f64::NAN;
        let mut dt_8095: f64 = f64::NAN;
        let mut R_8096: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut c_8097: Arr<f64> = <Arr<f64>>::u();
        let mut sl_8098: f64 = f64::NAN;
        let mut Lh_8099: i64 = 0;
        let mut x_8100: i64 = 0;
        let mut y_8101: i64 = 0;
        let mut g_8102: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rn_8103: f64 = f64::NAN;
        let mut i_3_10947: i64 = 0;
        dt_8095 = k_8089.dt_.get();
        R_8096 = { let t0 = s_8090.rn_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S16>>::of(vec![]); s_8090.rn_.set(t1.clone()); t1 } } };
        c_8097 = self.f_mix_4(&self.f_white_1139_2(0.95, f64::NAN), &Arr::of(vec![220.0, 236.0, 255.0]), 0.35);
        rn_8103 = self.f_clamp_2_0(((self.g_P_7160.d[17].get() - 0.1) * 1.12), 0, 1);
        if !(R_8096.len() != 0) {
            i_8091 = 0;;
            'l1: while (i_8091 < 80) {
                let _ = R_8096.clone().push({ let t2: f64 = (30.0 + (self.f_hsh_615_0(((i_8091 as f64) * 3.3)) * 90.0)); let t3: f64 = (8.0 + (self.f_hsh_615_0(((i_8091 as f64) * 5.1)) * 40.0)); let t4: f64 = (37.0 + (self.f_hsh_615_0(((i_8091 as f64) * 9.7)) * 12.0)); let t5: bool = (s_8090.first_.get() && (self.f_hsh_615_0(((i_8091 as f64) * 1.9)) < rn_8103)); let t6: f64 = self.f_hsh_615_0(((i_8091 as f64) * 1.9)); let t7: f64 = ((i_8091 % 3) as f64); R::new(S16 { x_: Cell::new(t2), y_: Cell::new(t3), g_: Cell::new(t4), on_: Cell::new(t5), r_: Cell::new(t6), d_: Cell::new(t7) }) });
                i_8091 = i_8091 + 1;
            }
        }
        g_8102 = s_8090.rg_.get();;
        sl_8098 = (m::min(0.85, (self.g_P_7160.d[5].get() * 0.62)) + 0.04);;
        i_3_10947 = 0;;
        'l2: while (i_3_10947 < 80) {
            'c2: {
                q_8092 = R_8096.get(i_3_10947);;
                a_8094 = (((if tr(q_8092.d_.get()) { 52 } else { 40 }) as f64) * (0.9 + (q_8092.r_.get() * 0.2)));;
                {  let t8 = q_8092.y_.get(); let t9 = (t8 + (a_8094 * dt_8095)); q_8092.y_.set(t9);  };
                {  let t10 = q_8092.x_.get(); let t11 = (t10 + ((a_8094 * sl_8098) * dt_8095)); q_8092.x_.set(t11);  };
                if (q_8092.y_.get() > q_8092.g_.get()) {
                    if ((((q_8092.on_.get() && ((self.g_P_7160.d[11].get() < 0.4) || ((i_3_10947 % 4) == 0))) && (q_8092.x_.get() > 44.0)) && (q_8092.x_.get() < 113.0)) && (self.g_G_7135.r().wm_.r().geti(((i64f(m::floor(q_8092.g_.get())) * 128) + i64f(m::floor(q_8092.x_.get())))) != 0)) {
                        let _ = g_8102.push(Arr::<f64>::of(vec![(i64f(m::floor(q_8092.x_.get())) as f64), (i64f(m::floor(q_8092.g_.get())) as f64), 0.0]));
                    }
                    q_8092.y_.set((4.0 - (self.rng.next() * 10.0)));;
                    q_8092.x_.set(((42.0 + (self.rng.next() * (72.0 + (20.0 * sl_8098)))) - (36.0 * sl_8098)));;
                    q_8092.g_.set((37.0 + (self.rng.next() * 12.0)));;
                    q_8092.on_.set((self.rng.next() < rn_8103));;
                }
                if !q_8092.on_.get() {
                    break 'c2;
                }
                Lh_8099 = i64f(m::round((((if tr(q_8092.d_.get()) { 4 } else { 2 }) as f64) + (self.g_P_7160.d[12].get() * 3.0))));;
                j_8093 = 0;;
                'l3: while (j_8093 < Lh_8099) {
                    x_8100 = i64f(m::floor((q_8092.x_.get() - ((j_8093 as f64) * sl_8098))));;
                    y_8101 = i64f(m::floor((q_8092.y_.get() - (j_8093 as f64))));;
                    if (((((x_8100 >= 0) && (x_8100 < 128)) && (y_8101 >= 0)) && (y_8101 < 64)) && (self.g_G_7135.r().op_.r().geti(((y_8101 * 128) + x_8100)) != 0)) {
                        self.f_bl3_618_0((((y_8101 * 128) + x_8100) * 3), &c_8097, ((if tr(q_8092.d_.get()) { 0.6 } else { 0.34 }) * (1.0 - (((j_8093 as f64) / (Lh_8099 as f64)) * 0.6))));
                    }
                    j_8093 = j_8093 + 1;
                }
            }
            i_3_10947 = i_3_10947 + 1;
        }
    }

    fn f_icol_1204_0(&self, ph_7953: i64, t_7954: f64) -> [f64; 3] {
        let l_g_WPAL_7199 = self.g_WPAL_7199.sl();
        let mut n_7955: i64 = 0;
        n_7955 = ((((i32i(ph_7953) & i32i(63)) * 16) + self.f_clamp_2_3(i64f(m::round((t_7954 * 15.0))), 0, 15)) * 3);
        return [l_g_WPAL_7199.get(n_7955), l_g_WPAL_7199.get((n_7955 + 1)), l_g_WPAL_7199.get((n_7955 + 2))];
    }

    fn f_hole_1205(&self, k_7956: &R<S9>, s_7957: &R<S6>, F_7958: &R<S10>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut q_7959: i64 = 0;
        let mut i_7960: f64 = f64::NAN;
        let mut L_7961: Arr<f64> = <Arr<f64>>::u();
        let mut y_7962: i64 = 0;
        let mut x_7963: f64 = f64::NAN;
        let mut f_7964: f64 = f64::NAN;
        let mut u_7965: f64 = f64::NAN;
        let mut v_7966: [f64; 3] = <[f64; 3]>::u();
        let mut n_7967: f64 = f64::NAN;
        let mut A_7968: Arr<f64> = <Arr<f64>>::u();
        let mut B_7969: Arr<f64> = <Arr<f64>>::u();
        let mut fg_7970: f64 = f64::NAN;
        let mut oc_7971: f64 = f64::NAN;
        let mut sh_7972: f64 = f64::NAN;
        let mut c_7973: [f64; 3] = <[f64; 3]>::u();
        let mut sn_7974: f64 = f64::NAN;
        let mut d_7975: Arr<f64> = <Arr<f64>>::u();
        let mut D_7976: Arr<f64> = <Arr<f64>>::u();
        let mut E_7977: Arr<f64> = <Arr<f64>>::u();
        let mut au_7978: f64 = f64::NAN;
        let mut q_2_10837: i64 = 0;
        let mut i_3_10839: i64 = 0;
        let mut x_3_10841: f64 = f64::NAN;
        let mut x_4_10842: i64 = 0;
        let mut y_2_10843: i64 = 0;
        let mut y_4_10845: f64 = f64::NAN;
        let mut y_5_10846: i64 = 0;
        let mut v_2_10847: f64 = f64::NAN;
        let mut f_2_10849: f64 = f64::NAN;
        let mut n_2_10854: f64 = f64::NAN;
        L_7961 = self.g_G_7135.r().hole_.get();
        fg_7970 = self.g_P_7160.d[13].get();
        oc_7971 = self.f_clamp_2_0(((self.g_P_7160.d[10].get() + self.g_P_7160.d[11].get()) + self.g_P_7160.d[12].get()), 0, 1);
        sh_7972 = self.f_clamp_2_0(self.g_P_7160.d[15].get(), 0, 1);
        c_7973 = [1e-7, 1e-7, 1e-7];
        sn_7974 = self.g_P_7160.d[21].get();
        d_7975 = self.f_white_1139_1([1.0, 0.4, 0.8], f64::NAN);
        D_7976 = self.g_CUR_7162.r().get(6);
        E_7977 = self.g_CUR_7162.r().get(7);
        au_7978 = (((self.g_P_7160.d[8].get() * s_7957.hw_.r().get(2)) * (1.0 - oc_7971)) * (1.0 - fg_7970));
        q_7959 = 0;;
        'l1: while (q_7959 < L_7961.len()) {
            'c1: {
                i_7960 = L_7961.get(q_7959);;
                x_7963 = (i_7960 % 128.0);;
                y_7962 = (i32f((i_7960 / 128.0)) | i32i(0));;
                if (self.g_G_7135.r().sh_.r().getif(i_7960) != 0) {
                    v_7966 = self.f_icol_1204_0(self.g_G_7135.r().ph_.r().getif(i_7960), (((self.g_G_7135.r().T_.r().at(0).getf(i_7960) * s_7957.hw_.r().get(0)) + ((self.g_G_7135.r().T_.r().at(1).getf(i_7960) - 0.08) * s_7957.hw_.r().get(1))) + ((self.g_G_7135.r().T_.r().at(2).getf(i_7960) - 0.06) * s_7957.hw_.r().get(2))));;
                    l_g_fb_5.setf((i_7960 * 3.0), v_7966[0]);;
                    l_g_fb_5.setf(((i_7960 * 3.0) + 1.0), v_7966[1]);;
                    l_g_fb_5.setf(((i_7960 * 3.0) + 2.0), v_7966[2]);;
                    break 'c1;
                }
                f_7964 = ((self.f_clamp_2_0(((i64f(m::floor((((y_7962 - 16) as f64) / 1.6))) as f64) / 5.0), 0, 1) * 1.2) + 1e-9);;
                A_7968 = (if (f_7964 < 1.0) { self.g_CUR_7162.r().get(0) } else { self.g_CUR_7162.r().get(1) });;
                B_7969 = (if (f_7964 < 1.0) { self.g_CUR_7162.r().get(1) } else { self.g_CUR_7162.r().get(2) });;
                f_2_10849 = (if (f_7964 < 1.0) { f_7964 } else { (f_7964 - 1.0) });;
                u_7965 = 1e-9;;
                if (oc_7971 > 0.02) {
                    n_7967 = ((i64f(m::floor((self.f_sm__1110_1(&self.g_G_7135.r().st_.get(), ((x_7963 * 0.9) - (s_7957.dd_.get() * 0.45)), (((y_7962 as f64) * 0.9) + 14.0)) * 5.0))) as f64) / 5.0);;
                    u_7965 = (oc_7971 * 0.85);;
                } else {
                    n_7967 = 0.5;;
                }
                v_2_10847 = (if (sh_7972 > 0.02) { ((sh_7972 * self.f_smooth01_150_1(self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), (((k_7956.t_.get() * 0.8) - ((x_7963 - 27.0) * 0.4)) - (((y_7962 - 22) as f64) * 0.7)), 9), 0.49, 0.53)) * (if (y_7962 > 21) { 0.72 } else { 0.92 })) } else { 0.0 });;
                n_2_10854 = (n_7967 + 1e-9);; y_2_10843 = 0;;
                'l2: while (y_2_10843 < 3) {
                    c_7973[y_2_10843 as usize] = (A_7968.get(y_2_10843) + ((B_7969.get(y_2_10843) - A_7968.get(y_2_10843)) * f_2_10849));;
                    { let t0 = y_2_10843; let t1 = vg(&c_7973, t0); let t2 = (t1 + (((D_7976.get(y_2_10843) + ((E_7977.get(y_2_10843) - D_7976.get(y_2_10843)) * n_2_10854)) - vg(&c_7973, y_2_10843)) * u_7965)); c_7973[t0 as usize] = t2;  };
                    { let t3 = y_2_10843; let t4 = vg(&c_7973, t3); let t5 = (t4 + ((E_7977.get(y_2_10843) - vg(&c_7973, y_2_10843)) * v_2_10847)); c_7973[t3 as usize] = t5;  };
                    { let t6 = y_2_10843; let t7 = vg(&c_7973, t6); let t8 = (t7 + ((self.g_CUR_7162.r().at(5).get(y_2_10843) - vg(&c_7973, y_2_10843)) * fg_7970)); c_7973[t6 as usize] = t8;  };
                    if (au_7978 > 0.02) {
                        { let t9 = y_2_10843; let t10 = vg(&c_7973, t9); let t11 = (t10 + ((((vg(&self.g_AUC_7185.at(0), y_2_10843) - vg(&c_7973, y_2_10843)) * au_7978) * 0.3) * f_2_10849)); c_7973[t9 as usize] = t11;  };
                    }
                    if (F_7958.a_.get() > 0.01) {
                        { let t12 = y_2_10843; let t13 = vg(&c_7973, t12); let t14 = (t13 + (((240.0 - vg(&c_7973, y_2_10843)) * F_7958.a_.get()) * 0.5)); c_7973[t12 as usize] = t14;  };
                    }
                    l_g_fb_5.setf(((i_7960 * 3.0) + (y_2_10843 as f64)), vg(&c_7973, y_2_10843));;
                    y_2_10843 = y_2_10843 + 1;
                }
            }
            q_7959 = q_7959 + 1;
        }
        if ((s_7957.hw_.r().get(2) > 0.5) && (oc_7971 < 0.4)) {
            q_2_10837 = 0;;
            'l3: while (q_2_10837 < 4) {
                x_3_10841 = vg(&([21.0, 27.0, 31.0, 35.0]), q_2_10837);;
                y_4_10845 = vg(&([22.0, 20.0, 18.0, 17.0]), q_2_10837);;
                if ((self.g_G_7135.r().kind_.r().getif(((y_4_10845 * 128.0) + x_3_10841)) == 5) && !(self.g_G_7135.r().sh_.r().getif(((y_4_10845 * 128.0) + x_3_10841)) != 0)) {
                    self.f_px_20_1(x_3_10841, y_4_10845, &Arr::of(vec![216.0, 236.0, 255.0]), (((((s_7957.hw_.r().get(2) - 0.5) * 1.6) * (1.0 - oc_7971)) * (1.0 - fg_7970)) * (1.0 - (sh_7972 * 0.6))));
                }
                q_2_10837 = q_2_10837 + 1;
            }
        }
        if (sn_7974 > 0.05) {
            x_4_10842 = (27 - 8);;
            'l4: while (x_4_10842 < (27 + 9)) {
                y_5_10846 = 21;;
                'l5: while (y_5_10846 < 28) {
                    i_3_10839 = ((y_5_10846 * 128) + x_4_10842);;
                    if ((self.g_G_7135.r().kind_.r().geti(i_3_10839) == 5) && (self.g_G_7135.r().kind_.r().geti((i_3_10839 + 128)) == 1)) {
                        self.f_px_20_0(x_4_10842, y_5_10846, &d_7975, m::min(1.0, (sn_7974 * 1.4)));
                        break 'l5;
                    }
                    y_5_10846 = y_5_10846 + 1;
                }
                x_4_10842 = x_4_10842 + 1;
            }
        }
    }

    fn f_mirror_1203(&self, k_7937: &R<S9>, s_7938: &R<S6>) {
        let l_g_NN_7205 = self.g_NN_7205.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut L_7939: Arr<f64> = <Arr<f64>>::u();
        let mut q_7940: i64 = 0;
        let mut i_7941: f64 = f64::NAN;
        let mut x_7942: f64 = f64::NAN;
        let mut y_7943: i64 = 0;
        let mut j_7944: i64 = 0;
        let mut a_7945: f64 = f64::NAN;
        let mut w_7946: f64 = f64::NAN;
        let mut m_7947: f64 = f64::NAN;
        let mut t_7948: f64 = f64::NAN;
        let mut yy_7949: i64 = 0;
        let mut ch_7950: f64 = f64::NAN;
        let mut wv_7951: f64 = f64::NAN;
        let mut c_7952: i64 = 0;
        L_7939 = self.g_G_7135.r().str_.get();
        m_7947 = self.f_clamp_2_2(((((0.74 - (self.g_P_7160.d[2].get() * 0.42)) - (self.g_P_7160.d[11].get() * 0.3)) - (self.g_P_7160.d[4].get() * 0.06)) - (self.g_P_7160.d[23].get() * 0.2)), 0, 0.8);
        t_7948 = k_7937.t_.get();
        ch_7950 = (((0.6 + (self.g_P_7160.d[17].get() * 0.7)) + (self.g_P_7160.d[5].get() * 0.8)) + (self.g_P_7160.d[25].get() * 0.2));
        if (m_7947 < 0.03) {
            return;
        }
        q_7940 = 0;;
        'l1: while (q_7940 < L_7939.len()) {
            'c1: {
                i_7941 = L_7939.get(q_7940);;
                if !(self.g_G_7135.r().wm_.r().getif(i_7941) != 0) {
                    break 'c1;
                }
                y_7943 = (i32f((i_7941 / 128.0)) | i32i(0));;
                x_7942 = (i_7941 % 128.0);;
                c_7952 = l_g_NN_7205.getif(i_7941);;
                if ((c_7952 == 34) || (c_7952 == 37)) {
                    break 'c1;
                }
                wv_7951 = (m::sin(((((y_7943 as f64) * 1.9) - (t_7948 * 2.6)) + (x_7942 * 0.05))) + m::sin(((((y_7943 as f64) * 0.9) + (t_7948 * 1.3)) + (x_7942 * 0.11))));;
                w_7946 = (x_7942 + ((wv_7951 * ch_7950) * (0.3 + (((y_7943 - 46) as f64) * 0.05))));;
                if (self.f_wash_1197_1(&s_7938, y_7943) > 0.2) {
                    w_7946 = (w_7946 + 3.0);;
                }
                yy_7949 = i64f(m::round(((36.0 - (((y_7943 - 37) as f64) * 1.28)) + (wv_7951 * 0.35))));;
                j_7944 = (((self.f_clamp_2_3(yy_7949, 0, 35) * 128) + self.f_clamp_2_3(i64f(m::round(w_7946)), 0, 127)) * 3);;
                a_7945 = (if (c_7952 > 60) { (m_7947 * 0.35) } else { (m_7947 * (if (c_7952 > 57) { 0.8 } else { 1.0 })) });;
                i_7941 = (i_7941 * 3.0);;
                { let t0 = i_7941; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((((l_g_fb_5.geti(j_7944) as f64) * 0.96) - (l_g_fb_5.getif(i_7941) as f64)) * a_7945)); l_g_fb_5.setf(t0, t2);  };
                { let t3 = (i_7941 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((((l_g_fb_5.geti((j_7944 + 1)) as f64) * 0.97) - (l_g_fb_5.getif((i_7941 + 1.0)) as f64)) * a_7945)); l_g_fb_5.setf(t3, t5);  };
                { let t6 = (i_7941 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + (((l_g_fb_5.geti((j_7944 + 2)) - l_g_fb_5.getif((i_7941 + 2.0))) as f64) * a_7945)); l_g_fb_5.setf(t6, t8);  };
            }
            q_7940 = q_7940 + 1;
        }
    }

    fn f_wcol_1177_3(&self, j_7733: i64, x_7734: i64, y_7735: i64) -> [f64; 3] {
        let mut i_7736: i64 = 0;
        let mut n_7737: i64 = 0;
        let mut h_7738: i64 = 0;
        let mut r_7739: [f64; 3] = <[f64; 3]>::u();
        let mut t_7740: i64 = 0;
        let mut l_7741: f64 = f64::NAN;
        i_7736 = ((self.f_clamp_2_3(y_7735, 36, 63) * 128) + self.f_clamp_2_3(x_7734, 0, 127));
        n_7737 = ((if (j_7733 == 4) { 63 } else { (if (j_7733 == 3) { 58 } else { (50 + j_7733) }) }) * 3);
        r_7739 = [1e-7, 1e-7, 1e-7];
        h_7738 = 0;;
        'l1: while (h_7738 < 3) {
            if (self.g_HWT_7163.r().get(h_7738) > 0.001) {
                l_7741 = self.g_G_7135.r().L_.r().at(h_7738).get(i_7736);;
                t_7740 = 0;;
                'l2: while (t_7740 < 3) {
                    { let t0 = t_7740; let t1 = vg(&r_7739, t0); let t2 = (t1 + (self.g_HWT_7163.r().get(h_7738) * ((self.g_PA_7203.at(h_7738).get((n_7737 + t_7740)) * (1.0 - l_7741)) + (self.g_PB_7204.at(h_7738).get((n_7737 + t_7740)) * l_7741)))); r_7739[t0 as usize] = t2;  };
                    t_7740 = t_7740 + 1;
                }
            }
            h_7738 = h_7738 + 1;
        }
        return r_7739;
    }

    fn f_bore_1198(&self, k_7887: &R<S9>, s_7888: &R<S6>, Y0_7889: f64, A_7890: f64, n_7891: i64) {
        let mut x_7892: i64 = 0;
        let mut y_7893: i64 = 0;
        let mut h_7894: i64 = 0;
        let mut y0_7895: i64 = 0;
        let mut i_7896: i64 = 0;
        let mut v_7897: f64 = f64::NAN;
        let mut g_7898: f64 = f64::NAN;
        let mut C4_7899: Arr<f64> = <Arr<f64>>::u();
        let mut C3_7900: Arr<f64> = <Arr<f64>>::u();
        let mut C1_7901: [f64; 3] = <[f64; 3]>::u();
        let mut sc_7902: f64 = f64::NAN;
        let mut C1_2_10809: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_10813: i64 = 0;
        C4_7899 = self.f_wcol_1177_2(4, 64, 50);
        C3_7900 = self.f_wcol_1177_2(3, 64, 50);
        C1_7901 = self.f_wcol_1177_3(0, 62, 50);
        sc_7902 = self.f_clamp_2_1(((Y0_7889 - 36.0) / 22.0), 0.05, 1.2);
        if ((A_7890 < 0.05) || (Y0_7889 > 70.0)) {
            return;
        }
        g_7898 = m::min(1.0, (A_7890 * 1.3));;
        C1_2_10809 = self.f_mix_4(&Arr::of([(C1_7901[0] * 0.82), (C1_7901[1] * 0.86), (C1_7901[2] * 0.88)].to_vec()).map(|b0_: f64, b1_: i64| -> f64 { let mut v_7903: f64 = b0_; let mut i_7904: i64 = b1_;         return (v_7903 + (((C3_7900.get(i_7904) - v_7903) * 0.22) * (self.g_P_7160.d[29].get() + 0.3)));
 }), &self.g_CUR_7162.r().get(5), (self.g_P_7160.d[13].get() * 0.75));;
        x_7892 = 12;;
        'l1: while (x_7892 < 122) {
            'c1: {
                v_7897 = self.f_sm__1110_2(&self.g_G_7135.r().nb_.get(), ((x_7892 * 5) + (n_7891 * 40)), (((n_7891 * 9) as f64) + (k_7887.t_.get() * 5.0)));;
                y0_7895 = i64f(m::round((((Y0_7889 + (m::sin((((x_7892 as f64) * 0.09) + ((n_7891 * 2) as f64))) * (0.8 + (1.2 * sc_7902)))) + ((v_7897 - 0.5) * (0.8 + (2.4 * sc_7902)))) - (((x_7892 - 78).abs() as f64) * 0.05))));;
                if ((y0_7895 < 37) || (y0_7895 > (63 + 8))) {
                    break 'c1;
                }
                i_7896 = ((63.min(y0_7895) * 128) + x_7892);;
                if !(self.g_G_7135.r().wm_.r().geti(i_7896) != 0) {
                    break 'c1;
                }
                h_7894 = 1.max(i64f(m::round(((1.0 + ((5.4 * sc_7902) * A_7890)) * (0.6 + (0.8 * v_7897))))));;
                y_7893 = (-2);;
                'l2: while (y_7893 < (h_7894 + 1)) {
                    'c2: {
                        i_3_10813 = ((((y0_7895 - h_7894) + y_7893) * 128) + x_7892);;
                        if ((((((y0_7895 - h_7894) + y_7893) > 63) || (((y0_7895 - h_7894) + y_7893) < 37)) || (self.g_G_7135.r().kind_.r().geti(i_3_10813) < 2)) || (self.g_G_7135.r().kind_.r().geti(i_3_10813) > 4)) {
                            break 'c2;
                        }
                        if ((sc_7902 < 0.45) && (v_7897 < (if (y_7893 > 0) { 0.62 } else { 0.5 }))) {
                            break 'c2;
                        }
                        self.f_bl3_618_0((i_3_10813 * 3), &(if (y_7893 < 0) { C3_7900.clone() } else { (if (y_7893 < (1 + (if ((h_7894 > 3) && (v_7897 > 0.55)) { 1 } else { 0 }))) { C4_7899.clone() } else { (if (y_7893 < h_7894) { C1_2_10809.clone() } else { C4_7899.clone() }) }) }), (g_7898 * (if (y_7893 < 0) { 0.4 } else { (if (y_7893 < 1) { 0.95 } else { (if (y_7893 < h_7894) { (if (sc_7902 < 0.45) { 0.5 } else { 0.95 }) } else { (if (v_7897 > 0.5) { 0.7 } else { 0.25 }) }) }) })));
                    }
                    y_7893 = y_7893 + 1;
                }
            }
            x_7892 = x_7892 + 1;
        }
    }

    fn f_burst_1200(&self, k_7905: &R<S9>, u_7906: f64, X_7907: i64, Y_7908: i64, a_7909: f64, n_7910: i64) {
        let mut u_7906 = u_7906;
        let mut i_7911: i64 = 0;
        let mut y_7912: i64 = 0;
        let mut e_7913: f64 = f64::NAN;
        let mut h_7914: f64 = f64::NAN;
        let mut c_7915: Arr<f64> = <Arr<f64>>::u();
        let mut d_7916: Arr<f64> = <Arr<f64>>::u();
        let mut q_7917: i64 = 0;
        if ((u_7906 < 0.0) || (u_7906 > 1.3)) {
            return;
        }
        u_7906 = (u_7906 / 1.3);;
        c_7915 = self.f_wcol_1177_2(4, 64, 50);;
        d_7916 = self.f_wcol_1177_2(3, 64, 50);;
        i_7911 = 0;;
        'l1: while (i_7911 < 9) {
            h_7914 = self.f_hsh_615_0((((n_7910 as f64) * 7.3) + ((i_7911 as f64) * 3.1)));;
            e_7913 = (((((2.0 + ((13.0 * h_7914) * (0.4 + (0.6 * m::sin(((((i_7911 + 1) as f64) / 10.0) * 3.141592653589793)))))) * a_7909) * 4.0) * u_7906) * (1.0 - u_7906));;
            y_7912 = 0;;
            'l2: while ((y_7912 as f64) < e_7913) {
                q_7917 = i64f(m::round((((((X_7907 - 4) + i_7911) as f64) + ((((i_7911 - 4) * y_7912) as f64) * 0.12)) - (u_7906 * 2.0))));;
                self.f_px_20_0(q_7917, (Y_7908 - y_7912), &(if (((y_7912 as f64) > (e_7913 - 2.0)) || (h_7914 > 0.6)) { c_7915.clone() } else { d_7916.clone() }), (if (((y_7912 as f64) > (e_7913 * 0.5)) && (self.f_hsh_615_1((((i_7911 * 5) + (y_7912 * 3)) + n_7910)) > 0.7)) { 0.0 } else { (0.95 * (1.0 - (u_7906 * 0.4))) }));
                y_7912 = y_7912 + 1;
            }
            i_7911 = i_7911 + 1;
        }
    }

    fn f_storms_1201(&self, k_7918: &R<S9>, s_7919: &R<S6>) {
        let mut a_7920: f64 = f64::NAN;
        let mut n_7921: i64 = 0;
        let mut u_7922: f64 = f64::NAN;
        let mut f_7923: [f64; 2] = <[f64; 2]>::u();
        a_7920 = (self.f_clamp_2_0(((self.g_P_7160.d[5].get() - 0.6) * 1.7), 0, 1) * self.g_P_7160.d[11].get());
        if (a_7920 > 0.05) {
            n_7921 = 0;;
            'l1: while (n_7921 < 2) {
                f_7923 = self.f_stormFront_1170(s_7919.T_.get(), n_7921);;
                u_7922 = f_7923[0];;
                self.f_bore_1198(&k_7918, &s_7919, f_7923[1], (a_7920 * (1.0 - (self.f_smooth01_150_1(u_7922, 5.4, 7.2) * 0.6))), (n_7921 + 1));
                self.f_burst_1200(&k_7918, (u_7922 - 3.2), 57, 52, a_7920, 1);
                self.f_burst_1200(&k_7918, (u_7922 - 3.7), 98, 54, (a_7920 * 1.15), 2);
                self.f_burst_1200(&k_7918, (u_7922 - 4.4), 48, 57, (a_7920 * 0.8), 3);
                n_7921 = n_7921 + 1;
            }
        }
        if ((s_7919.cal_.get() > 2.6) && (s_7919.cal_.get() < 11.0)) {
            self.f_bore_1198(&k_7918, &s_7919, self.f_front_1196(s_7919.cal_.get()), ((0.5 * (1.0 - self.g_P_7160.d[11].get())) * (1.0 - self.f_smooth01_150_4(s_7919.cal_.get(), 8, 11))), 0);
        }
    }

    fn f_lit_1138_5(&self, c_7450: [f64; 3], L_7451: [f64; 3], bo_7452: f64) -> Arr<f64> {
        let mut r_7453: Arr<f64> = <Arr<f64>>::u();
        let mut i_7454: i64 = 0;
        let mut j_7455: i64 = 0;
        let mut m_7456: f64 = f64::NAN;
        let mut w_7457: f64 = f64::NAN;
        let mut l_7458: f64 = f64::NAN;
        let mut u_7459: f64 = f64::NAN;
        let mut q_7460: f64 = f64::NAN;
        let mut j_3_10626: i64 = 0;
        r_7453 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7456 = (((c_7450[0] * 0.3) + (c_7450[1] * 0.55)) + (c_7450[2] * 0.15));
        i_7454 = 0;;
        'l1: while (i_7454 < 3) {
            'c1: {
                w_7457 = self.g_HWT_7163.r().get(i_7454);;
                if (w_7457 < 0.001) {
                    break 'c1;
                }
                l_7458 = vg(&L_7451, i_7454);;
                q_7460 = (if (i_7454 != 0) { 0.76 } else { 0.97 });;
                j_7455 = 0;;
                'l2: while (j_7455 < 3) {
                    u_7459 = ((vg(&c_7450, j_7455) * q_7460) + (m_7456 * (1.0 - q_7460)));;
                    { let t0 = j_7455; let t1 = r_7453.get(t0); let t2 = (t1 + (((w_7457 * u_7459) * (((self.g_SK_7161.r().at(i_7454).at(3).get(j_7455) * (1.0 - l_7458)) * (if (i_7454 != 0) { { let t3 = bo_7452; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7161.r().at(i_7454).at(4).get(j_7455) * l_7458))) / 255.0)); r_7453.set(t0, t2);  };
                    j_7455 = j_7455 + 1;
                }
            }
            i_7454 = i_7454 + 1;
        }
        j_3_10626 = 0;;
        'l3: while (j_3_10626 < 3) {
            r_7453.set(j_3_10626, m::min(255.0, r_7453.get(j_3_10626)));;
            j_3_10626 = j_3_10626 + 1;
        }
        return r_7453.clone();
    }

    fn f_cone_1207(&self, k_7994: &R<S9>, s_7995: &R<S6>) {
        let mut h_7996: f64 = f64::NAN;
        let mut w_7997: f64 = f64::NAN;
        let mut x_7998: i64 = 0;
        let mut y_7999: i64 = 0;
        let mut t_8000: f64 = f64::NAN;
        let mut a_8001: Arr<f64> = <Arr<f64>>::u();
        let mut b_8002: Arr<f64> = <Arr<f64>>::u();
        let mut c_8003: Arr<f64> = <Arr<f64>>::u();
        let mut d_8004: f64 = f64::NAN;
        let mut u_8005: f64 = f64::NAN;
        let mut i_8006: i64 = 0;
        let mut e_8007: f64 = f64::NAN;
        let mut u_3_10869: f64 = f64::NAN;
        let mut i_3_10873: i64 = 0;
        h_7996 = (((10.5 * self.g_P_7160.d[21].get()) + (4.6 * self.g_P_7160.d[22].get())) + (4.0 * self.g_P_7160.d[23].get()));
        w_7997 = (7.0 + (h_7996 * 1.05));
        if (h_7996 < 0.6) {
            return;
        }
        t_8000 = (self.g_P_7160.d[23].get() / (((self.g_P_7160.d[21].get() + self.g_P_7160.d[22].get()) + self.g_P_7160.d[23].get()) + 0.000001));;
        a_8001 = self.f_mix_4(&self.f_lit_1138_5([255.0, 255.0, 255.0], [1.0, 0.5, 0.95], 1.2), &self.f_lit_1138_1(&self.f_C_1(&Arr::of(vec![180.0, 200.0, 212.0])), [1.0, 0.5, 0.9], f64::NAN), t_8000);;
        b_8002 = self.f_mix_4(&self.f_lit_1138_1(&self.f_C_1(&Arr::of(vec![216.0, 232.0, 250.0])), [0.9, 0.3, 0.6], 1.3), &self.f_lit_1138_3(&self.f_C_1(&Arr::of(vec![148.0, 168.0, 184.0])), 0.6, f64::NAN), t_8000);;
        c_8003 = self.f_mix_4(&self.f_lit_1138_1(&self.f_C_1(&Arr::of(vec![168.0, 196.0, 236.0])), [0.75, 0.2, 0.35], 1.4), &self.f_lit_1138_3(&self.f_C_1(&Arr::of(vec![124.0, 144.0, 164.0])), 0.5, f64::NAN), t_8000);;
        x_7998 = i64f(m::ceil((27.0 - w_7997)));;
        'l1: while ((x_7998 as f64) <= (27.0 + w_7997)) {
            'c1: {
                u_8005 = (m::abs((((x_7998 - 27) as f64) + 0.4)) / w_7997);;
                e_8007 = ((h_7996 * m::pow((1.0 - u_8005), (if (self.g_P_7160.d[21].get() > 0.3) { 1.15 } else { 0.8 }))) + (((self.f_wnoise_616_0(((x_7998 as f64) * 0.5), 7) - 0.5) * 1.4) * (1.0 - u_8005)));;
                if (e_8007 < 0.5) {
                    break 'c1;
                }
                y_7999 = 0;;
                'l2: while ((y_7999 as f64) < (e_8007 + ((1.0 - u_8005) * 1.6))) {
                    i_8006 = i64f(m::round((((54.0 + 0.6) + ((1.0 - u_8005) * 1.4)) - (y_7999 as f64))));;
                    d_8004 = (((x_7998 - 27) as f64) + ((self.f_wnoise_616_0(((i_8006 as f64) * 0.6), 2) - 0.5) * 4.0));;
                    self.f_px_20_0(x_7998, i_8006, &(if (((y_7999 as f64) > ((e_8007 + ((1.0 - u_8005) * 1.6)) - 1.6)) && (d_8004 < 5.0)) { a_8001.clone() } else { (if (d_8004 < ((-h_7996) * 0.12)) { a_8001.clone() } else { (if (d_8004 < ((h_7996 * 0.45) + 1.0)) { b_8002.clone() } else { c_8003.clone() }) }) }), f64::NAN);
                    y_7999 = y_7999 + 1;
                }
            }
            x_7998 = x_7998 + 1;
        }
        if (self.g_P_7160.d[21].get() > 0.4) {
            u_3_10869 = self.f_m1_619_0((k_7994.t_.get() / 9.0), 1);;
            if (u_3_10869 < 0.3) {
                u_3_10869 = (u_3_10869 / 0.3);;
                i_3_10873 = 0;;
                'l3: while (i_3_10873 < 6) {
                    self.f_px_20_1((((((27 + 2) as f64) + ((u_3_10869 * w_7997) * 0.8)) + (self.f_hsh_615_1(i_3_10873) * 3.0)) - ((i_3_10873 as f64) * 0.6)), ((((54 + 1) as f64) - ((h_7996 * (1.0 - (u_3_10869 * 0.92))) * 0.9)) + ((i_3_10873 % 3) as f64)), &a_8001, 0.95);
                    i_3_10873 = i_3_10873 + 1;
                }
            }
        }
    }

    fn f_shaft_1206(&self, k_7979: &R<S9>, s_7980: &R<S6>) {
        let mut day_7981: f64 = f64::NAN;
        let mut moon_7982: f64 = f64::NAN;
        let mut a_7983: f64 = f64::NAN;
        let mut y_7984: i64 = 0;
        let mut x_7985: i64 = 0;
        let mut c_7986: Arr<f64> = <Arr<f64>>::u();
        let mut u_7987: f64 = f64::NAN;
        let mut x0_7988: f64 = f64::NAN;
        let mut x1_7989: f64 = f64::NAN;
        let mut xc_7990: f64 = f64::NAN;
        let mut v_7991: f64 = f64::NAN;
        let mut i_7992: i64 = 0;
        let mut dim_7993: f64 = f64::NAN;
        let mut y_2_10856: f64 = f64::NAN;
        let mut u_2_10857: f64 = f64::NAN;
        let mut u_4_10859: f64 = f64::NAN;
        let mut v_3_10863: f64 = f64::NAN;
        let mut x_3_10865: f64 = f64::NAN;
        let mut i_3_10867: i64 = 0;
        day_7981 = (((s_7980.hw_.r().get(0) * self.g_P_7160.d[6].get()) * (1.0 - (self.g_P_7160.d[16].get() * 0.4))) * (1.0 - self.g_P_7160.d[13].get()));
        moon_7982 = ((s_7980.hw_.r().get(2) * (if (self.g_P_7160.d[7].get() > 0.4) { self.g_P_7160.d[7].get() } else { 0.0 })) * 0.7);
        a_7983 = m::max(day_7981, moon_7982);
        dim_7993 = (1.0 - (self.g_P_7160.d[15].get() * self.f_smooth01_150_1(self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), (k_7979.t_.get() * 0.8), 9), 0.4, 0.62)));
        a_7983 = (a_7983 * dim_7993);;
        if (self.g_P_7160.d[13].get() > 0.02) {
            a_7983 = m::max(a_7983, (self.g_P_7160.d[13].get() * 0.5));;
        }
        if (self.g_P_7160.d[10].get() > 0.3) {
            a_7983 = m::max(a_7983, (((0.22 * s_7980.hw_.r().get(0)) * self.g_P_7160.d[10].get()) * (1.0 - self.g_P_7160.d[23].get())));;
        }
        if (a_7983 < 0.02) {
            return;
        }
        xc_7990 = (((27 + 3) as f64) + ((13.0 * m::sin(((k_7979.t_.get() * 0.09) + 0.6))) * (1.0 - m::max(self.g_P_7160.d[10].get(), self.g_P_7160.d[13].get()))));;
        c_7986 = self.f_white_1139_1([1.0, 0.7, 1.0], f64::NAN);;
        if (day_7981 > 0.1) {
            c_7986 = self.f_mix_4(&c_7986, &Arr::of(vec![255.0, 250.0, 228.0]), 0.9);;
        }
        y_7984 = (22 + 2);;
        'l1: while (y_7984 < 57) {
            u_7987 = ((((y_7984 - 22) - 2) as f64) / 32.0);;
            x0_7988 = ((27.0 - 5.5) + ((((xc_7990 - 7.0) - 27.0) + 5.5) * u_7987));;
            x1_7989 = ((27.0 + 5.5) + ((((xc_7990 + 7.0) - 27.0) - 5.5) * u_7987));;
            if (y_7984 > 49) {
                v_7991 = { let t0 = m::sqrt((1.0 - m::sq((((y_7984 - 53) as f64) / 3.8)))); if tr(t0) { t0 } else { 0.0 } };;
                x0_7988 = (xc_7990 - (8.0 * v_7991));;
                x1_7989 = (xc_7990 + (8.0 * v_7991));;
            }
            x_7985 = i64f(m::ceil(x0_7988));;
            'l2: while ((x_7985 as f64) < x1_7989) {
                i_7992 = ((y_7984 * 128) + x_7985);;
                u_2_10857 = (((x_7985 as f64) - x0_7988) / (x1_7989 - x0_7988));;
                v_3_10863 = (if (y_7984 > 49) { (if ((((u_2_10857 > 0.16) && (u_2_10857 < 0.84)) && (y_7984 > 50)) && (y_7984 < 56)) { 0.85 } else { 0.55 }) } else { ((if ((u_2_10857 > 0.24) && (u_2_10857 < 0.8)) { 0.56 } else { 0.36 }) - (((y_7984 - 24) as f64) * 0.004)) });;
                self.f_bl3_618_0((i_7992 * 3), &c_7986, m::min(1.0, (a_7983 * v_3_10863)));
                x_7985 = x_7985 + 1;
            }
            y_7984 = y_7984 + 1;
        }
        if (day_7981 > 0.3) {
            i_3_10867 = 0;;
            'l3: while (i_3_10867 < 9) {
                u_4_10859 = self.f_m1_619_0(((k_7979.t_.get() * 0.05) + self.f_hsh_615_0(((i_3_10867 as f64) * 3.1))), 1);;
                y_2_10856 = (28.0 + (u_4_10859 * 24.0));;
                x_3_10865 = (((27.0 + (((xc_7990 - 27.0) * (y_2_10856 - 24.0)) / 30.0)) + ((self.f_hsh_615_0(((i_3_10867 as f64) * 7.7)) - 0.5) * 9.0)) + (m::sin(((k_7979.t_.get() * 0.5) + (i_3_10867 as f64))) * 1.4));;
                self.f_px_20_1(x_3_10865, y_2_10856, &Arr::of(vec![255.0, 255.0, 255.0]), ((0.55 * a_7983) * m::sin((u_4_10859 * 3.141592653589793))));
                i_3_10867 = i_3_10867 + 1;
            }
        }
    }

    fn f_px_20_2(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8224: i64 = 0;
        let mut y_2_8225: i64 = 0;
        let mut c_2_8226: Arr<f64> = <Arr<f64>>::u();
        x_2_8224 = i64f(m::floor(x_367));;
        y_2_8225 = y_368;;
        if (((((x_2_8224 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8224 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8225 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8225 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8226 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8225 * 128) + x_2_8224) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8226.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8226.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8226.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8226.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8226.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8226.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pour_1208(&self, k_8008: &R<S9>, s_8009: &R<S6>) {
        let mut e_8010: f64 = f64::NAN;
        let mut r_8011: f64 = f64::NAN;
        let mut f_8012: f64 = f64::NAN;
        let mut n_8013: i64 = 0;
        let mut x_8014: i64 = 0;
        let mut y_8015: i64 = 0;
        let mut v_8016: f64 = f64::NAN;
        let mut u_8017: f64 = f64::NAN;
        let mut c_8018: Arr<f64> = <Arr<f64>>::u();
        let mut d_8019: Arr<f64> = <Arr<f64>>::u();
        let mut y0_8020: i64 = 0;
        let mut X_8021: f64 = f64::NAN;
        let mut y_3_10876: i64 = 0;
        let mut y_4_10877: f64 = f64::NAN;
        let mut y_5_10878: i64 = 0;
        let mut u_3_10880: f64 = f64::NAN;
        let mut u_4_10881: f64 = f64::NAN;
        let mut x_3_10883: f64 = f64::NAN;
        let mut x_4_10884: f64 = f64::NAN;
        let mut x_5_10885: i64 = 0;
        let mut v_3_10887: f64 = f64::NAN;
        let mut v_4_10888: f64 = f64::NAN;
        let mut n_2_10889: i64 = 0;
        r_8011 = self.f_clamp_2_0(((self.g_P_7160.d[17].get() * 1.3) * (1.0 - (self.g_P_7160.d[11].get() * 0.35))), 0, 1);
        f_8012 = self.g_P_7160.d[12].get();
        if ((r_8011 < 0.04) && (self.g_P_7160.d[9].get() < 0.1)) {
            return;
        }
        c_8018 = self.f_white_1139_1([1.0, 0.7, 0.9], f64::NAN);;
        d_8019 = self.f_mix_4(&self.f_lit_1138_1(&self.f_C_1(&Arr::of(vec![144.0, 208.0, 232.0])), [0.9, 0.5, 0.6], 1.3), &c_8018, 0.35);;
        if (f_8012 > 0.02) {
            y_8015 = 22;;
            'l1: while (y_8015 < (54 + 1)) {
                u_8017 = ((0.max((y_8015 - 25)) as f64) / 29.0);;
                x_8014 = i64f(m::round((((27 - 1) as f64) - (u_8017 * 2.0))));;
                'l2: while ((x_8014 as f64) <= (((27 + 4) as f64) + (u_8017 * 2.4))) {
                    'c2: {
                        if ((y_8015 < 25) && ((self.g_G_7135.r().kind_.r().geti(((y_8015 * 128) + x_8014)) != 5) || !(self.g_G_7135.r().sh_.r().geti(((y_8015 * 128) + x_8014)) != 0))) {
                            break 'c2;
                        }
                        v_8016 = self.f_sm__1110_2(&self.g_G_7135.r().nb_.get(), ((x_8014 * 23) + 5), ((((y_8015 as f64) * 1.5) - (u_8017 * 12.0)) - (k_8008.t_.get() * 30.0)));;
                        self.f_px_20_0(x_8014, y_8015, &(if (v_8016 > 0.53) { c_8018.clone() } else { d_8019.clone() }), (f_8012 * (if (v_8016 > 0.38) { 0.95 } else { 0.78 })));
                    }
                    x_8014 = x_8014 + 1;
                }
                y_8015 = y_8015 + 1;
            }
        }
        n_8013 = 0;;
        'l3: while (n_8013 < 8) {
            'c3: {
                if ((n_8013 > 2) && (f_8012 < (((n_8013 - 2) as f64) * 0.14))) {
                    break 'c3;
                }
                x_3_10883 = (27.0 + vg(&([1.0, 3.0, 5.0, -1.0, 6.0, 0.0, 4.0, -2.0]), n_8013));;
                y0_8020 = (24 - i64f(m::round(((x_3_10883 - 27.0) * 0.36))));;
                y_3_10876 = y0_8020;;
                'l4: while (y_3_10876 < (54 + 1)) {
                    'c4: {
                        u_3_10880 = (((y_3_10876 - y0_8020) as f64) / 30.0);;
                        v_3_10887 = self.f_sm__1110_2(&self.g_G_7135.r().nb_.get(), ((n_8013 * 37) + 5), ((((y_3_10876 as f64) * 1.9) - (u_3_10880 * 14.0)) - (k_8008.t_.get() * ((30 + (n_8013 * 2)) as f64))));;
                        e_8010 = ((((0.6 - (r_8011 * 0.1)) - (f_8012 * 0.1)) + (u_3_10880 * 0.05)) + (if (n_8013 > 4) { 0.06 } else { 0.0 }));;
                        if (v_3_10887 < e_8010) {
                            break 'c4;
                        }
                        X_8021 = ((x_3_10883 + (((vg(&([(-0.6), 0.4, 2.0, (-1.6), 3.0, -1.0, 1.0, (-2.4)]), n_8013) * u_3_10880) * u_3_10880) * f_8012)) + ((self.g_P_7160.d[5].get() * u_3_10880) * 3.0));;
                        self.f_px_20_2(X_8021, y_3_10876, &(if (v_3_10887 > (if (f_8012 > 0.3) { 0.5 } else { (e_8010 + 0.07) })) { c_8018.clone() } else { d_8019.clone() }), ((0.6 + (0.4 * f_8012)) * (if (n_8013 < 3) { (1.0 - (0.85 * f_8012)) } else { 1.0 })));
                        if (((f_8012 > 0.3) && (n_8013 > 2)) && (n_8013 < 6)) {
                            self.f_px_20_2((X_8021 + 1.0), y_3_10876, &(if (v_3_10887 > 0.44) { c_8018.clone() } else { d_8019.clone() }), ((if (v_3_10887 > (e_8010 + 0.04)) { 0.95 } else { 0.4 }) * f_8012));
                        }
                    }
                    y_3_10876 = y_3_10876 + 1;
                }
            }
            n_8013 = n_8013 + 1;
        }
        v_4_10888 = ((r_8011 * 0.5) + f_8012);;
        n_2_10889 = 0;;
        'l5: while (n_2_10889 < 12) {
            u_4_10881 = self.f_m1_619_0(((k_8008.t_.get() * (1.1 + (self.f_hsh_615_1(n_2_10889) * 0.5))) + self.f_hsh_615_0(((n_2_10889 as f64) * 3.3))), 1);;
            x_4_10884 = ((27.0 + (2.0 * f_8012)) + (((self.f_hsh_615_0((((n_2_10889 as f64) * 7.1) + 1.0)) - 0.5) * (5.0 + (9.0 * f_8012))) * (0.6 + u_4_10881)));;
            y_4_10877 = (54.0 - ((((2.0 + ((6.0 * f_8012) * self.f_hsh_615_0(((n_2_10889 as f64) * 1.9)))) * 4.0) * u_4_10881) * (1.0 - u_4_10881)));;
            if ((n_2_10889 as f64) < (3.0 + (9.0 * f_8012))) {
                self.f_px_20_1(x_4_10884, y_4_10877, &c_8018, (0.85 * m::min(1.0, v_4_10888)));
                if (f_8012 > 0.3) {
                    self.f_px_20_1((x_4_10884 + ((if ((i32i(n_2_10889) & i32i(1)) != 0) { 1 } else { (-1) }) as f64)), (y_4_10877 + 1.0), &d_8019, (0.6 * f_8012));
                }
            }
            n_2_10889 = n_2_10889 + 1;
        }
        if (f_8012 > 0.05) {
            x_5_10885 = (-11);;
            'l6: while (x_5_10885 < 12) {
                y_5_10878 = ((54 + 1) + i64f(m::round(((((x_5_10885.abs() as f64) * (-0.05)) + (self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), (((x_5_10885 * 9) as f64) + (k_8008.t_.get() * 9.0)), 4) * 2.4)) - 0.6))));;
                self.f_px_20_0((27 + x_5_10885), y_5_10878, &c_8018, ((f_8012 * (1.0 - ((x_5_10885.abs() as f64) / 13.0))) * 0.9));
                x_5_10885 = x_5_10885 + 1;
            }
        }
    }

    fn f_threads_1213(&self, k_8078: &R<S9>, s_8079: &R<S6>) {
        let mut a_8080: f64 = f64::NAN;
        let mut c_8081: Arr<f64> = <Arr<f64>>::u();
        let mut i_8082: i64 = 0;
        let mut x_8083: f64 = f64::NAN;
        let mut y_8084: f64 = f64::NAN;
        let mut y0_8085: f64 = f64::NAN;
        let mut v_8086: f64 = f64::NAN;
        let mut u_8087: f64 = f64::NAN;
        let mut e_8088: i64 = 0;
        a_8080 = (self.f_clamp_2_0(((self.g_P_7160.d[17].get() * 1.5) - 0.5), 0, 1) * (1.0 - (self.g_P_7160.d[11].get() * 0.4)));
        c_8081 = self.f_white_1139_1([1.0, 0.8, 0.8], f64::NAN);
        if (a_8080 < 0.03) {
            return;
        }
        i_8082 = 0;;
        'l1: while (i_8082 < 8) {
            'c1: {
                if (((i_8082 % 3) != 0) && (self.g_P_7160.d[12].get() < 0.3)) {
                    break 'c1;
                }
                x_8083 = vg(&self.g_THR_7257, i_8082);;
                y0_8085 = self.g_G_7135.r().lip_.r().getf(x_8083);;
                e_8088 = 48;;
                y_8084 = y0_8085;;
                'l2: while (y_8084 < (e_8088 as f64)) {
                    'c2: {
                        v_8086 = self.f_sm__1110_2(&self.g_G_7135.r().nb_.get(), ((i_8082 * 40) + 9), ((y_8084 * 2.6) - (k_8078.t_.get() * 44.0)));;
                        u_8087 = ((y_8084 - y0_8085) / 40.0);;
                        if (v_8086 < ((0.56 - (self.g_P_7160.d[12].get() * 0.08)) + (u_8087 * 0.08))) {
                            break 'c2;
                        }
                        self.f_px_20_1((x_8083 + ((self.g_P_7160.d[5].get() * u_8087) * 5.0)), y_8084, &c_8081, (0.8 * a_8080));
                        if (((self.g_P_7160.d[12].get() > 0.4) && ((i_8082 % 2) != 0)) && (v_8086 > 0.55)) {
                            self.f_px_20_1((x_8083 + 1.0), y_8084, &c_8081, (0.55 * self.g_P_7160.d[12].get()));
                        }
                    }
                    y_8084 = y_8084 + 1.0;
                }
                if (self.g_G_7135.r().wm_.r().getif((((e_8088 * 128) as f64) + x_8083)) != 0) {
                    self.f_px_20_2((x_8083 - 1.0), e_8088, &c_8081, (0.7 * a_8080));
                    self.f_px_20_2((x_8083 + 1.0), (e_8088 - 1), &c_8081, (0.6 * a_8080));
                }
            }
            i_8082 = i_8082 + 1;
        }
    }

    fn f_ring_1212(&self, x_8068: f64, y_8069: f64, r_8070: f64, a_8071: f64, c_8072: &Arr<f64>) {
        let mut i_8073: i64 = 0;
        let mut n_8074: i64 = 0;
        let mut X_8075: i64 = 0;
        let mut Y_8076: i64 = 0;
        let mut q_8077: f64 = f64::NAN;
        n_8074 = (i64f(m::ceil((r_8070 * 5.0))) + 6);
        i_8073 = 0;;
        'l1: while (i_8073 < n_8074) {
            'c1: {
                q_8077 = (((i_8073 as f64) / (n_8074 as f64)) * 6.283185307179586);;
                X_8075 = i64f(m::round((x_8068 + (m::cos(q_8077) * r_8070))));;
                Y_8076 = i64f(m::round((y_8069 + ((m::sin(q_8077) * r_8070) * 0.34))));;
                if (((((X_8075 < 0) || (X_8075 >= 128)) || (Y_8076 < 0)) || (Y_8076 >= 64)) || !(self.g_G_7135.r().wm_.r().geti(((Y_8076 * 128) + X_8075)) != 0)) {
                    break 'c1;
                }
                self.f_bl3_618_0((((Y_8076 * 128) + X_8075) * 3), &c_8072, (a_8071 * (if (m::sin(q_8077) > 0.0) { 0.8 } else { 0.45 })));
            }
            i_8073 = i_8073 + 1;
        }
        if (r_8070 < 1.6) {
            self.f_px_20_1(x_8068, (y_8069 - 1.0), &c_8072, a_8071);
            self.f_px_20_1((x_8068 - 1.0), (y_8069 - 2.0), &c_8072, (a_8071 * 0.5));
            self.f_px_20_1((x_8068 + 1.0), (y_8069 - 2.0), &c_8072, (a_8071 * 0.5));
        }
    }

    fn f_icicles_1211(&self, k_8052: &R<S9>, s_8053: &R<S6>) {
        let mut tip_8054: NMap<f64> = <NMap<f64>>::u();
        let mut i_8055: i64 = 0;
        let mut q_8056: [f64; 2] = <[f64; 2]>::u();
        let mut y_8057: i64 = 0;
        let mut n_8058: i64 = 0;
        let mut y0_8059: f64 = f64::NAN;
        let mut c_8060: Arr<f64> = <Arr<f64>>::u();
        let mut d_8061: Arr<f64> = <Arr<f64>>::u();
        let mut e_8062: Arr<f64> = <Arr<f64>>::u();
        let mut u_8063: f64 = f64::NAN;
        let mut x_8064: f64 = f64::NAN;
        let mut r_8065: f64 = f64::NAN;
        let mut v_8066: f64 = f64::NAN;
        let mut a_8067: i64 = 0;
        let mut i_2_10917: i64 = 0;
        let mut i_3_10918: i64 = 0;
        let mut q_3_10920: [f64; 3] = <[f64; 3]>::u();
        let mut q_4_10921: [f64; 5] = <[f64; 5]>::u();
        let mut y0_3_10923: f64 = f64::NAN;
        let mut n_3_10925: i64 = 0;
        let mut y_3_10927: i64 = 0;
        let mut y_4_10928: f64 = f64::NAN;
        let mut u_3_10930: f64 = f64::NAN;
        let mut v_2_10933: f64 = f64::NAN;
        let mut v_3_10934: f64 = f64::NAN;
        tip_8054 = <NMap<f64>>::of();
        c_8060 = self.f_white_1139_1([0.95, 0.75, 0.8], f64::NAN);
        d_8061 = self.f_lit_1138_1(&self.f_C_1(&Arr::of(vec![140.0, 208.0, 240.0])), [0.9, 0.45, 0.6], 1.3);
        e_8062 = self.f_lit_1138_1(&self.f_C_1(&Arr::of(vec![88.0, 172.0, 220.0])), [0.8, 0.3, 0.4], 1.3);
        i_8055 = 0;;
        'l1: while (i_8055 < self.g_ICI_7252.len()) {
            q_8056 = self.g_ICI_7252.get(i_8055);;
            y0_8059 = self.g_G_7135.r().lip_.r().getf(q_8056[0]);;
            n_8058 = i64f(m::round(((q_8056[1] * self.g_P_7160.d[24].get()) * 1.1)));;
            tip_8054.set(q_8056[0], (y0_8059 + (n_8058 as f64)));;
            y_8057 = 0;;
            'l2: while (y_8057 < n_8058) {
                self.f_px_20_1(q_8056[0], (y0_8059 + (y_8057 as f64)), &(if (y_8057 < (n_8058 - 2)) { c_8060.clone() } else { d_8061.clone() }), f64::NAN);
                if (((y_8057 as f64) < ((n_8058 as f64) * 0.4)) && (q_8056[1] > 4.0)) {
                    self.f_px_20_1((q_8056[0] + 1.0), (y0_8059 + (y_8057 as f64)), &d_8061, f64::NAN);
                }
                y_8057 = y_8057 + 1;
            }
            i_8055 = i_8055 + 1;
        }
        i_2_10917 = 0;;
        'l3: while (i_2_10917 < self.g_BIG_7253.len()) {
            q_3_10920 = self.g_BIG_7253.get(i_2_10917);;
            n_3_10925 = i64f(m::round((q_3_10920[2] * (0.62 + (0.55 * self.g_P_7160.d[24].get())))));;
            tip_8054.set(q_3_10920[0], (q_3_10920[1] + (n_3_10925 as f64)));;
            y_3_10927 = 0;;
            'l4: while (y_3_10927 < n_3_10925) {
                u_8063 = ((y_3_10927 as f64) / (n_3_10925 as f64));;
                self.f_px_20_1(q_3_10920[0], (q_3_10920[1] + (y_3_10927 as f64)), &c_8060, f64::NAN);
                if (u_8063 < 0.66) {
                    self.f_px_20_1((q_3_10920[0] + 1.0), (q_3_10920[1] + (y_3_10927 as f64)), &d_8061, f64::NAN);
                }
                if ((u_8063 < 0.3) && (q_3_10920[2] > 6.0)) {
                    self.f_px_20_1((q_3_10920[0] - 1.0), (q_3_10920[1] + (y_3_10927 as f64)), &c_8060, 0.8);
                    self.f_px_20_1((q_3_10920[0] + 2.0), (q_3_10920[1] + (y_3_10927 as f64)), &e_8062, f64::NAN);
                }
                y_3_10927 = y_3_10927 + 1;
            }
            i_2_10917 = i_2_10917 + 1;
        }
        i_3_10918 = 0;;
        'l5: while (i_3_10918 < self.g_DRP_7254.len()) {
            'c5: {
                if ((i_3_10918 > 4) && (self.g_P_7160.d[25].get() < (0.5 + (((i_3_10918 - 5) as f64) * 0.09)))) {
                    break 'c5;
                }
                q_4_10921 = self.g_DRP_7254.get(i_3_10918);;
                u_3_10930 = self.f_m1_619_0((((k_8052.t_.get() * q_4_10921[3]) * (if (i_3_10918 < 5) { 1.0 } else { 1.6 })) + q_4_10921[4]), 1);;
                r_8065 = 0.5;;
                x_8064 = q_4_10921[0];;
                y0_3_10923 = { let t0 = tip_8054.get(x_8064); if tr(t0) { t0 } else { (if (q_4_10921[1] > 8.0) { self.g_G_7135.r().lip_.r().getf(x_8064) } else { q_4_10921[1] }) } };;
                if (u_3_10930 < r_8065) {
                    if (u_3_10930 > 0.3) {
                        self.f_px_20_1(x_8064, y0_3_10923, &Arr::of(vec![255.0, 255.0, 255.0]), ((u_3_10930 - 0.3) / 0.2));
                    }
                    v_8066 = (u_3_10930 / r_8065);;
                    a_8067 = 0;;
                } else {
                    v_2_10933 = ((u_3_10930 - r_8065) / 0.2);;
                    if (v_2_10933 < 1.0) {
                        y_4_10928 = (y0_3_10923 + (((q_4_10921[2] - y0_3_10923) * v_2_10933) * v_2_10933));;
                        self.f_px_20_1(x_8064, y_4_10928, &Arr::of(vec![255.0, 255.0, 255.0]), 0.95);
                        self.f_px_20_1(x_8064, (y_4_10928 - 1.0), &c_8060, 0.7);
                        self.f_px_20_1(x_8064, (y_4_10928 - 2.0), &d_8061, (0.4 + (0.3 * v_2_10933)));
                    }
                }
                v_3_10934 = (self.f_m1_619_0((u_3_10930 - 0.7), 1) / 0.5);;
                if ((v_3_10934 < 1.0) && ((self.g_P_7160.d[21].get() < 0.5) || (q_4_10921[2] > 50.0))) {
                    self.f_ring_1212(x_8064, q_4_10921[2], (v_3_10934 * (2.0 + ((q_4_10921[2] - 44.0) * 0.42))), (1.0 - v_3_10934), &c_8060);
                }
            }
            i_3_10918 = i_3_10918 + 1;
        }
    }

    fn f_flakes_1215(&self, k_8104: &R<S9>, s_8105: &R<S6>) {
        let mut i_8106: i64 = 0;
        let mut q_8107: R<S17> = <R<S17>>::u();
        let mut dt_8108: f64 = f64::NAN;
        let mut t_8109: f64 = f64::NAN;
        let mut n_8110: f64 = f64::NAN;
        let mut x_8111: i64 = 0;
        let mut y_8112: i64 = 0;
        let mut st_8113: f64 = f64::NAN;
        let mut fk_8114: f64 = f64::NAN;
        let mut F_8115: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut wc_8116: Arr<f64> = <Arr<f64>>::u();
        let mut sc__8117: Arr<f64> = <Arr<f64>>::u();
        let mut g_8118: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut h_8119: bool = false;
        let mut i_3_10955: i64 = 0;
        let mut h_3_10957: bool = false;
        let mut x_3_10960: i64 = 0;
        let mut n_3_10962: i64 = 0;
        dt_8108 = k_8104.dt_.get();
        t_8109 = k_8104.t_.get();
        st_8113 = self.f_clamp_2_0(((self.g_P_7160.d[19].get() - 0.25) * 1.35), 0, 1);
        fk_8114 = self.f_clamp_2_0(((self.g_P_7160.d[20].get() - 0.25) * 1.35), 0, 1);
        F_8115 = { let t0 = s_8105.fk_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S17>>::of(vec![]); s_8105.fk_.set(t1.clone()); t1 } } };
        wc_8116 = self.f_mix_4(&self.f_white_1139_2(0.95, f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        sc__8117 = self.f_mix_4(&wc_8116, &self.g_CUR_7162.r().get(5), 0.12);
        g_8118 = s_8105.rg_.get();
        if !(F_8115.len() != 0) {
            i_8106 = 0;;
            'l1: while (i_8106 < 88) {
                h_8119 = ((i_8106 % 4) == 0);;
                let _ = F_8115.clone().push({ let t2: f64 = (if h_8119 { (((27 - 6) as f64) + (self.f_hsh_615_0(((i_8106 as f64) * 4.1)) * 12.0)) } else { (42.0 + (self.f_hsh_615_0(((i_8106 as f64) * 4.1)) * 72.0)) }); let t3: f64 = (if h_8119 { (23.0 + (self.f_hsh_615_0(((i_8106 as f64) * 6.3)) * 28.0)) } else { (8.0 + (self.f_hsh_615_0(((i_8106 as f64) * 6.3)) * 40.0)) }); let t4: f64 = (if h_8119 { (45.0 + (self.f_hsh_615_0(((i_8106 as f64) * 2.9)) * 10.0)) } else { (38.0 + (self.f_hsh_615_0(((i_8106 as f64) * 2.9)) * 14.0)) }); let t5: f64 = ((if !s_8105.first_.get() { 0 } else { (if (self.f_hsh_615_0(((i_8106 as f64) * 2.3)) < fk_8114) { 1 } else { (if (self.f_hsh_615_0(((i_8106 as f64) * 2.3)) < st_8113) { 2 } else { 0 }) }) }) as f64); let t6: f64 = (5.0 + (self.f_hsh_615_1(i_8106) * 4.0)); let t7: bool = ((i_8106 % 3) == 0); R::new(S17 { x_: Cell::new(t2), y_: Cell::new(t3), g_: Cell::new(t4), on_: Cell::new(t5), v_: Cell::new(t6), b_: Cell::new(t7) }) });
                i_8106 = i_8106 + 1;
            }
        }
        i_3_10955 = 0;;
        'l2: while (i_3_10955 < 88) {
            'c2: {
                q_8107 = F_8115.get(i_3_10955);;
                h_3_10957 = ((i_3_10955 % 4) == 0);;
                {  let t8 = q_8107.y_.get(); let t9 = (t8 + (dt_8108 * (if (q_8107.on_.get() == 2.0) { 32.0 } else { q_8107.v_.get() }))); q_8107.y_.set(t9);  };
                {  let t10 = q_8107.x_.get(); let t11 = (t10 + (dt_8108 * (if h_3_10957 { 0.3 } else { ((1.2 + (self.g_P_7160.d[5].get() * 20.0)) * (if (q_8107.on_.get() == 2.0) { 1.6 } else { 1.0 })) }))); q_8107.x_.set(t11);  };
                if (q_8107.y_.get() > q_8107.g_.get()) {
                    x_8111 = self.f_clamp_2_3(i64f(m::floor(q_8107.x_.get())), 0, 127);;
                    if ((q_8107.on_.get() == 2.0) && (self.g_G_7135.r().wm_.r().geti(((i64f(m::floor(q_8107.g_.get())) * 128) + x_8111)) != 0)) {
                        let _ = g_8118.push(Arr::<f64>::of(vec![(x_8111 as f64), (i64f(m::floor(q_8107.g_.get())) as f64), 0.0]));
                    }
                    q_8107.y_.set((if h_3_10957 { 23.0 } else { (6.0 - (self.rng.next() * 6.0)) }));;
                    q_8107.x_.set((if h_3_10957 { (((27 - 6) as f64) + (self.rng.next() * 12.0)) } else { (42.0 + (self.rng.next() * 74.0)) }));;
                    q_8107.g_.set((if h_3_10957 { (45.0 + (self.rng.next() * 10.0)) } else { (38.0 + (self.rng.next() * 14.0)) }));;
                    n_8110 = self.rng.next();;
                    q_8107.on_.set(((if (n_8110 < fk_8114) { 1 } else { (if (self.rng.next() < st_8113) { 2 } else { 0 }) }) as f64));;
                }
                if !tr(q_8107.on_.get()) {
                    break 'c2;
                }
                x_3_10960 = i64f(m::floor((q_8107.x_.get() + (if (q_8107.on_.get() == 1.0) { (m::sin(((t_8109 * 0.8) + (i_3_10955 as f64))) * 2.0) } else { 0.0 }))));;
                y_8112 = i64f(m::floor(q_8107.y_.get()));;
                if ((((x_3_10960 < 0) || (x_3_10960 >= 128)) || (y_8112 < 0)) || (y_8112 >= 64)) {
                    break 'c2;
                }
                n_3_10962 = ((y_8112 * 128) + x_3_10960);;
                if (((!h_3_10957 && !(self.g_G_7135.r().op_.r().geti(n_3_10962) != 0)) && (self.g_G_7135.r().kind_.r().geti(n_3_10962) != 3)) && (self.g_G_7135.r().kind_.r().geti(n_3_10962) != 4)) {
                    break 'c2;
                }
                if (q_8107.on_.get() == 2.0) {
                    self.f_px_20_0(x_3_10960, y_8112, &sc__8117, 0.95);
                    self.f_px_20_0(x_3_10960, (y_8112 - 1), &sc__8117, 0.6);
                    if q_8107.b_.get() {
                        self.f_px_20_0((x_3_10960 + 1), y_8112, &sc__8117, 0.85);
                        self.f_px_20_0((x_3_10960 + 1), (y_8112 + 1), &sc__8117, 0.5);
                    }
                } else {
                    self.f_px_20_0(x_3_10960, y_8112, &wc_8116, 0.95);
                    if (q_8107.b_.get() && (y_8112 > 14)) {
                        self.f_px_20_0((x_3_10960 + 1), y_8112, &wc_8116, 0.85);
                        self.f_px_20_0(x_3_10960, (y_8112 + 1), &wc_8116, 0.85);
                        self.f_px_20_0((x_3_10960 + 1), (y_8112 + 1), &wc_8116, 0.65);
                    }
                }
            }
            i_3_10955 = i_3_10955 + 1;
        }
    }

    fn f_pl_1111_1(&self, P__7307: &Arr<[f64; 2]>, x_7308: f64) -> f64 {
        let mut i_7309: i64 = 0;
        let mut a_7310: [f64; 2] = <[f64; 2]>::u();
        let mut b_7311: [f64; 2] = <[f64; 2]>::u();
        i_7309 = 1;
        'l1: while (i_7309 < P__7307.len()) {
            if (x_7308 <= P__7307.at(i_7309)[0]) {
                a_7310 = P__7307.get((i_7309 - 1));
                b_7311 = P__7307.get(i_7309);
                return (a_7310[1] + (((b_7311[1] - a_7310[1]) * (x_7308 - a_7310[0])) / (b_7311[0] - a_7310[0])));
            }
            i_7309 = i_7309 + 1;
        }
        return P__7307.at((P__7307.len() - 1))[1];
    }

    fn f_px_20_3(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8224: i64 = 0;
        let mut y_2_8225: i64 = 0;
        let mut c_2_8226: Arr<f64> = <Arr<f64>>::u();
        x_2_8224 = x_367;;
        y_2_8225 = y_368;;
        if (((((x_2_8224 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8224 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8225 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8225 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8226 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8225 * 128) + x_2_8224) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_8226.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8226.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8226.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8226.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8226.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8226.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_hail__1216(&self, k_8120: &R<S9>, s_8121: &R<S6>) {
        let mut i_8122: i64 = 0;
        let mut q_8123: R<S18> = <R<S18>>::u();
        let mut dt_8124: f64 = f64::NAN;
        let mut n_8125: i64 = 0;
        let mut x_8126: i64 = 0;
        let mut g_8127: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wc_8128: Arr<f64> = <Arr<f64>>::u();
        let mut wd_8129: Arr<f64> = <Arr<f64>>::u();
        let mut hl_8130: f64 = f64::NAN;
        let mut Q_8131: Arr<R<S18>> = <Arr<R<S18>>>::u();
        let mut h_8132: bool = false;
        let mut i_3_10965: i64 = 0;
        let mut h_3_10967: bool = false;
        let mut x_3_10970: i64 = 0;
        let mut n_3_10972: i64 = 0;
        dt_8124 = k_8120.dt_.get();
        g_8127 = s_8121.rg_.get();
        wc_8128 = self.f_mix_4(&self.f_white_1139_2(0.95, f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        wd_8129 = self.f_mix_4(&wc_8128, &Arr::of(vec![140.0, 180.0, 216.0]), 0.45);
        hl_8130 = self.f_clamp_2_0(((self.g_P_7160.d[18].get() - 0.25) * 1.35), 0, 1);
        Q_8131 = { let t0 = s_8121.hb_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S18>>::of(vec![]); s_8121.hb_.set(t1.clone()); t1 } } };
        if !(Q_8131.len() != 0) {
            i_8122 = 0;;
            'l1: while (i_8122 < 48) {
                h_8132 = ((i_8122 % 3) == 0);;
                let _ = Q_8131.clone().push({ let t2: f64 = (if h_8132 { (((27 - 5) as f64) + (self.f_hsh_615_0(((i_8122 as f64) * 4.7)) * 10.0)) } else { (46.0 + (self.f_hsh_615_0(((i_8122 as f64) * 4.7)) * 66.0)) }); let t3: f64 = (if h_8132 { (23.0 + (self.f_hsh_615_0(((i_8122 as f64) * 5.9)) * 24.0)) } else { (10.0 + (self.f_hsh_615_0(((i_8122 as f64) * 5.9)) * 30.0)) }); let t4: f64 = (if h_8132 { (52.0 + (self.f_hsh_615_0(((i_8122 as f64) * 8.1)) * 4.0)) } else { (39.0 + (self.f_hsh_615_0(((i_8122 as f64) * 8.1)) * 14.0)) }); let t5: f64 = 54.001; let t6: f64 = 0.0; let t7: f64 = 1e-9; let t8: f64 = 1e-9; let t9: bool = (s_8121.first_.get() && (self.f_hsh_615_0(((i_8122 as f64) * 3.9)) < hl_8130)); R::new(S18 { x_: Cell::new(t2), y_: Cell::new(t3), g_: Cell::new(t4), v_: Cell::new(t5), b_: Cell::new(t6), k_: Cell::new(t7), z_: Cell::new(t8), on_: Cell::new(t9) }) });
                i_8122 = i_8122 + 1;
            }
        }
        i_3_10965 = 0;;
        'l2: while (i_3_10965 < 48) {
            'c2: {
                q_8123 = Q_8131.get(i_3_10965);;
                h_3_10967 = ((i_3_10965 % 3) == 0);;
                if tr(q_8123.b_.get()) {
                    {  let t10 = q_8123.v_.get(); let t11 = (t10 + (120.0 * dt_8124)); q_8123.v_.set(t11);  };
                    {  let t12 = q_8123.g_.get(); let t13 = (t12 + (q_8123.z_.get() * dt_8124)); q_8123.g_.set(t13);  };
                }
                {  let t14 = q_8123.y_.get(); let t15 = (t14 + (q_8123.v_.get() * dt_8124)); q_8123.y_.set(t15);  };
                {  let t16 = q_8123.x_.get(); let t17 = (t16 + (dt_8124 * (if tr(q_8123.b_.get()) { q_8123.k_.get() } else { (if h_3_10967 { 0.5 } else { 5.0 }) }))); q_8123.x_.set(t17);  };
                if ((q_8123.y_.get() >= q_8123.g_.get()) && (q_8123.v_.get() > 0.0)) {
                    x_8126 = self.f_clamp_2_3(i64f(m::floor(q_8123.x_.get())), 0, 127);;
                    n_8125 = ((i64f(m::floor(self.f_clamp_2_0(q_8123.g_.get(), 0, 63))) * 128) + x_8126);;
                    if (((q_8123.b_.get() < 3.0) && !(self.g_G_7135.r().wm_.r().geti(n_8125) != 0)) && ((self.g_G_7135.r().kind_.r().geti(n_8125) == 3) || (self.g_G_7135.r().kind_.r().geti(n_8125) == 4))) {
                        q_8123.y_.set(q_8123.g_.get());;
                        q_8123.v_.set(vgf(&([-44.0, -27.0, -14.0]), q_8123.b_.get()));;
                        {  let t18 = q_8123.b_.get(); let n_ = t18 + 1.0; q_8123.b_.set(n_);  };
                        q_8123.k_.set(((self.rng.next() - (if h_3_10967 { 0.35 } else { 0.6 })) * 26.0));;
                        q_8123.z_.set((1.5 + (self.rng.next() * 5.0)));;
                    } else {
                        if ((q_8123.on_.get() && (q_8123.b_.get() < 3.0)) && (self.g_G_7135.r().wm_.r().geti(n_8125) != 0)) {
                            let _ = g_8127.push(Arr::<f64>::of(vec![(x_8126 as f64), (i64f(m::floor(q_8123.g_.get())) as f64), 0.0]));
                        }
                        q_8123.y_.set((if h_3_10967 { 22.0 } else { (4.0 - (self.rng.next() * 26.0)) }));;
                        q_8123.x_.set((if h_3_10967 { (((27 - 5) as f64) + (self.rng.next() * 10.0)) } else { (46.0 + (self.rng.next() * 66.0)) }));;
                        {  let t19 = (if h_3_10967 { (51.0 + (self.rng.next() * 5.0)) } else { (if ((i_3_10965 % 5) < 3) { ((self.f_pl_1111_1(&self.g_SHORE_7151, q_8123.x_.get()) + 1.0) + (self.rng.next() * 5.0)) } else { (38.0 + (self.rng.next() * 9.0)) }) }); q_8123.g_.set(t19); };
                        q_8123.v_.set(54.001);;
                        q_8123.b_.set(0.0);;
                        q_8123.on_.set((self.rng.next() < hl_8130));;
                    }
                }
                if !q_8123.on_.get() {
                    break 'c2;
                }
                x_3_10970 = i64f(m::floor(q_8123.x_.get()));;
                n_3_10972 = i64f(m::floor(q_8123.y_.get()));;
                if (((((x_3_10970 < 0) || (x_3_10970 >= 128)) || (n_3_10972 < 0)) || (n_3_10972 >= 64)) || (((!h_3_10967 && !tr(q_8123.b_.get())) && !(self.g_G_7135.r().op_.r().geti(((n_3_10972 * 128) + x_3_10970)) != 0)) && (n_3_10972 < 46))) {
                    break 'c2;
                }
                self.f_px_20_3(x_3_10970, n_3_10972, &Arr::of(vec![255.0, 255.0, 255.0]), 1);
                self.f_px_20_3((x_3_10970 + 1), n_3_10972, &wc_8128, 1);
                self.f_px_20_3(x_3_10970, (n_3_10972 + 1), &wc_8128, 1);
                self.f_px_20_3((x_3_10970 + 1), (n_3_10972 + 1), &wd_8129, 1);
            }
            i_3_10965 = i_3_10965 + 1;
        }
    }

    fn f_rings_1217(&self, k_8133: &R<S9>, g_8134: &Arr<Arr<f64>>, c_8135: &Arr<f64>) {
        let mut i_8136: i64 = 0;
        let mut q_8137: Arr<f64> = <Arr<f64>>::u();
        let mut a_8138: i64 = 0;
        let mut j_8139: i64 = 0;
        let mut X_8140: f64 = f64::NAN;
        let mut Y_8141: f64 = f64::NAN;
        if (g_8134.len() > 40) {
            let _ = g_8134.splice(0.0, ((g_8134.len() - 40) as f64), vec![]);
        }
        i_8136 = (g_8134.len() - 1);;
        'l1: while (i_8136 >= 0) {
            'c1: {
                q_8137 = g_8134.get(i_8136);;
                {  let t0 = q_8137.get(2); let t1 = (t0 + (k_8133.dt_.get() * 1.6)); q_8137.set(2, t1);  };
                if (q_8137.get(2) >= 1.0) {
                    let _ = g_8134.splice((i_8136 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_8138 = (1 + i64f(m::floor((q_8137.get(2) * 2.4))));;
                Y_8141 = (0.8 * (1.0 - q_8137.get(2)));;
                if (q_8137.get(2) < 0.25) {
                    self.f_px_20_1(q_8137.get(0), q_8137.get(1), &c_8135, 0.95);
                    self.f_px_20_1(q_8137.get(0), (q_8137.get(1) - 1.0), &c_8135, 0.7);
                }
                j_8139 = (-1);;
                'l2: while (j_8139 < 2) {
                    X_8140 = (q_8137.get(0) + ((j_8139 * a_8138) as f64));;
                    if (((X_8140 >= 0.0) && (X_8140 < 128.0)) && (self.g_G_7135.r().wm_.r().getif(((q_8137.get(1) * 128.0) + X_8140)) != 0)) {
                        self.f_px_20_1(X_8140, q_8137.get(1), &c_8135, Y_8141);
                    }
                    j_8139 = (j_8139 + 2);;
                }
            }
            i_8136 = i_8136 - 1;
        }
    }

    fn f_gust_1128(&self, k_7408: &R<S9>, x_7409: i64) -> f64 {
        let mut p_7410: f64 = f64::NAN;
        p_7410 = self.f_m1_619_0((k_7408.icv_.r().gt_.get() - ((x_7409 as f64) / 220.0)), 1);
        return (self.f_smooth01_150_2(p_7410, 0, 0.22) * (1.0 - self.f_smooth01_150_1(p_7410, 0.45, 0.85)));
    }

    fn f_spin_1209(&self, k_8023: &R<S9>, s_8024: &R<S6>) {
        let mut a_8025: f64 = f64::NAN;
        let mut i_8026: i64 = 0;
        let mut j_8027: i64 = 0;
        let mut u_8028: f64 = f64::NAN;
        let mut x_8029: f64 = f64::NAN;
        let mut y_8030: f64 = f64::NAN;
        let mut v_8031: f64 = f64::NAN;
        let mut c_8032: Arr<f64> = <Arr<f64>>::u();
        let mut g_8033: f64 = f64::NAN;
        let mut i_2_10893: i64 = 0;
        let mut j_3_10895: i64 = 0;
        let mut u_3_10897: f64 = f64::NAN;
        let mut v_3_10899: f64 = f64::NAN;
        let mut g_3_10901: f64 = f64::NAN;
        let mut x_3_10903: f64 = f64::NAN;
        let mut y_3_10905: f64 = f64::NAN;
        a_8025 = self.f_clamp_2_0((((self.g_P_7160.d[5].get() * (1.0 - self.g_P_7160.d[10].get())) * (1.0 - (self.g_P_7160.d[11].get() * 0.55))) - 0.2), 0, 1);
        if (a_8025 < 0.03) {
            return;
        }
        c_8032 = self.f_white_1139_1([1.0, 0.95, 0.9], f64::NAN);;
        i_8026 = 0;;
        'l1: while (i_8026 < 3) {
            j_8027 = 0;;
            'l2: while (j_8027 < 34) {
                'c2: {
                    u_8028 = ((j_8027 as f64) / 34.0);;
                    v_8031 = self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), ((((j_8027 * 5) as f64) - (k_8023.t_.get() * 30.0)) + ((i_8026 * 60) as f64)), (14 + (i_8026 * 11)));;
                    g_8033 = self.f_gust_1128(&k_8023, (i_8026 * 40));;
                    if (v_8031 < ((0.5 - (g_8033 * 0.14)) + (u_8028 * 0.1))) {
                        break 'c2;
                    }
                    x_8029 = (((((27 - 3) + (i_8026 * 3)) as f64) + ((u_8028 * u_8028) * 22.0)) + (m::sin((((u_8028 * 5.0) - (k_8023.t_.get() * 2.0)) + (i_8026 as f64))) * 1.5));;
                    y_8030 = ((25.0 + (u_8028 * 29.0)) - (if (u_8028 > 0.75) { ((u_8028 - 0.75) * 16.0) } else { 0.0 }));;
                    self.f_px_20_1(x_8029, y_8030, &c_8032, ((a_8025 * 0.8) * (1.0 - (u_8028 * 0.5))));
                    if (v_8031 > 0.58) {
                        self.f_px_20_1((x_8029 + 1.0), y_8030, &c_8032, ((a_8025 * 0.5) * (1.0 - u_8028)));
                    }
                }
                j_8027 = j_8027 + 1;
            }
            i_8026 = i_8026 + 1;
        }
        i_2_10893 = 0;;
        'l3: while (i_2_10893 < 4) {
            j_3_10895 = 0;;
            'l4: while (j_3_10895 < 46) {
                'c4: {
                    u_3_10897 = ((j_3_10895 as f64) / 46.0);;
                    v_3_10899 = self.f_sm__1110_0(&self.g_G_7135.r().nb_.get(), ((((j_3_10895 * 4) as f64) + (k_8023.t_.get() * ((26 + (i_2_10893 * 3)) as f64))) + ((i_2_10893 * 70) as f64)), (40 + (i_2_10893 * 6)));;
                    g_3_10901 = self.f_gust_1128(&k_8023, ((i_2_10893 * 60) + 20));;
                    if (v_3_10899 < ((0.54 - (g_3_10901 * 0.16)) + (u_3_10897 * 0.06))) {
                        break 'c4;
                    }
                    x_3_10903 = ((((100 - (i_2_10893 * 4)) as f64) - (u_3_10897 * 60.0)) - (((i_2_10893 as f64) * u_3_10897) * 7.0));;
                    y_3_10905 = (((48.5 + ((i_2_10893 as f64) * 2.4)) + ((u_3_10897 * (i_2_10893 as f64)) * 2.0)) + (m::sin((((u_3_10897 * 7.0) + (k_8023.t_.get() * 1.6)) + ((i_2_10893 * 2) as f64))) * 0.9));;
                    if (y_3_10905 < 63.0) {
                        self.f_px_20_1(x_3_10903, y_3_10905, &c_8032, ((a_8025 * 0.75) * (1.0 - (u_3_10897 * 0.7))));
                        self.f_px_20_1((x_3_10903 - 1.0), y_3_10905, &c_8032, ((a_8025 * 0.4) * (1.0 - u_3_10897)));
                    }
                }
                j_3_10895 = j_3_10895 + 1;
            }
            i_2_10893 = i_2_10893 + 1;
        }
    }

    fn f_icol_1204_1(&self, ph_7953: f64, t_7954: f64) -> [f64; 3] {
        let l_g_WPAL_7199 = self.g_WPAL_7199.sl();
        let mut n_7955: i64 = 0;
        n_7955 = ((((i32i(i64f(m::floor(ph_7953))) & i32i(63)) * 16) + self.f_clamp_2_3(i64f(m::round((t_7954 * 15.0))), 0, 15)) * 3);
        return [l_g_WPAL_7199.get(n_7955), l_g_WPAL_7199.get((n_7955 + 1)), l_g_WPAL_7199.get((n_7955 + 2))];
    }

    fn f_pillar_1210(&self, k_8034: &R<S9>, s_8035: &R<S6>, F_8036: &R<S10>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_8037: i64 = 0;
        let mut y_8038: i64 = 0;
        let mut h_8039: f64 = f64::NAN;
        let mut e_8040: f64 = f64::NAN;
        let mut cx_8041: f64 = f64::NAN;
        let mut i_8042: i64 = 0;
        let mut j_8043: i64 = 0;
        let mut a_8044: f64 = f64::NAN;
        let mut c_8045: [f64; 3] = <[f64; 3]>::u();
        let mut hi_8046: [f64; 3] = <[f64; 3]>::u();
        let mut g_8047: f64 = f64::NAN;
        let mut sl_8048: f64 = f64::NAN;
        let mut ph_8049: f64 = f64::NAN;
        let mut sx_8050: i64 = 0;
        let mut sy_8051: i64 = 0;
        hi_8046 = self.f_white_1139_0([1.0, 0.95, 0.95], f64::NAN);
        sl_8048 = self.g_P_7160.d[23].get();
        ph_8049 = s_8035.cy_.get();
        y_8038 = 8;;
        'l1: while (y_8038 < 59) {
            h_8039 = (((4.0 + (10.0 * m::exp((((-(y_8038 - 8)) as f64) / 3.6)))) + (5.5 * m::exp((((-(58 - y_8038)) as f64) / 2.6)))) + ((self.f_wnoise_616_0(((y_8038 as f64) * 0.25), 6) - 0.5) * 1.3));;
            cx_8041 = ((105.0 + (1.2 * m::sin((((y_8038 as f64) * 0.11) + 1.0)))) + (2.0 * m::exp((((-(y_8038 - 8)) as f64) / 5.0))));;
            g_8047 = (self.f_smooth01_150_0(y_8038, 12, 17) * (1.0 - (self.f_smooth01_150_0(y_8038, 52, 57) * 0.7)));;
            x_8037 = i64f(m::ceil((cx_8041 - h_8039)));;
            'l2: while ((x_8037 as f64) < (cx_8041 + h_8039)) {
                if (x_8037 > 127) {
                    break 'l2;
                }
                e_8040 = ((((x_8037 as f64) + 0.5) - cx_8041) / h_8039);;
                i_8042 = (((y_8038 * 128) + x_8037) * 3);;
                sx_8050 = i64f(m::round(((78.0 + (e_8040 * 19.0)) + (m::sin(((y_8038 as f64) * 0.5)) * 0.8))));;
                sy_8051 = self.f_clamp_2_3(i64f(m::round((33.0 + (((y_8038 - 33) as f64) * 0.86)))), 10, 47);;
                j_8043 = (((sy_8051 * 128) + sx_8050) * 3);;
                c_8045 = self.f_icol_1204_1(((((y_8038 as f64) * 1.7) + (e_8040 * 9.0)) + 200.0), ((((0.8 - (0.36 * m::abs((e_8040 + 0.25)))) - (0.2 * self.g_HWT_7163.r().get(1))) - (0.16 * self.g_HWT_7163.r().get(2))) + (0.08 * m::sin((((y_8038 as f64) * 0.4) + (e_8040 * 3.0))))));;
                a_8044 = (1.0 - (g_8047 * (0.78 - ((0.4 * e_8040) * e_8040))));;
                l_g_fb_5.set(i_8042, (((l_g_fb_5.geti(j_8043) as f64) * (1.0 - a_8044)) + (c_8045[0] * a_8044)));;
                l_g_fb_5.set((i_8042 + 1), (((l_g_fb_5.geti((j_8043 + 1)) as f64) * (1.0 - a_8044)) + (c_8045[1] * a_8044)));;
                l_g_fb_5.set((i_8042 + 2), (((l_g_fb_5.geti((j_8043 + 2)) as f64) * (1.0 - a_8044)) + (c_8045[2] * a_8044)));;
                if ((x_8037 as f64) < ((cx_8041 - h_8039) + 1.0)) {
                    self.f_bl3_618_1(i_8042, hi_8046, 0.9);
                } else {
                    if (((x_8037 + 1) as f64) >= (cx_8041 + h_8039)) {
                        self.f_bl3_618_1(i_8042, hi_8046, 0.5);
                    } else {
                        if ((((m::abs((e_8040 + 0.42)) < ((0.5 / h_8039) + 0.02)) && (y_8038 > 14)) && (y_8038 < 52)) && ((((y_8038 + 60) - i64f(m::floor((k_8034.t_.get() * 1.5)))) % 23) > 5)) {
                            self.f_bl3_618_1(i_8042, hi_8046, 0.6);
                        }
                    }
                }
                if (((sl_8048 > 0.05) && (g_8047 > 0.25)) && (self.f_sm__1110_2(&self.g_G_7135.r().nb_.get(), (x_8037 * 14), (((y_8038 as f64) * 1.8) - (k_8034.t_.get() * 3.0))) > (0.66 - (sl_8048 * 0.1)))) {
                    self.f_bl3_618_1(i_8042, hi_8046, (sl_8048 * 0.55));
                }
                x_8037 = x_8037 + 1;
            }
            y_8038 = y_8038 + 1;
        }
    }

    fn f_anon_1221(&self, c_8162: &R<S7>, o_8163: &R<S0>) {
        let mut k_8164: R<S9> = <R<S9>>::u();
        let mut s_8165: R<S6> = <R<S6>>::u();
        let mut sc_8166: Sym = Sym(0);
        let mut f_8167: R<S10> = <R<S10>>::u();
        k_8164 = self.f_wk_88(&c_8162, &o_8163);
        s_8165 = { let t0 = c_8162.st_.r().icv_.get(); if t0.some() { t0 } else { { let t1 = c_8162.st_.get(); let t2 = R::new(S6 { T_: Cell::new(f64::NAN), wt_: JC::new(<R<S14>>::u()), first_: Cell::new(false), hw_: JC::new(<Ta<f64>>::u()), bow_: Cell::new(f64::NAN), bi_: Cell::new(f64::NAN), g_: JC::new(<NMap<f64>>::u()), sc_: Cell::new(Sym(0)), hr_: Cell::new(f64::NAN), ka_: Cell::new(f64::NAN), kh_: Cell::new(f64::NAN), gt_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), rp_: Cell::new(f64::NAN), cy_: Cell::new(f64::NAN), dd_: Cell::new(f64::NAN), bd_: Cell::new(f64::NAN), rg_: JC::new(<Arr<Arr<f64>>>::u()), pq_: Cell::new(f64::NAN), gh_: Cell::new(f64::NAN), cal_: Cell::new(f64::NAN), roll_: Cell::new(f64::NAN), seal_: Cell::new(f64::NAN), ra_: Cell::new(f64::NAN), et_: Cell::new(f64::NAN), sfr_: JC::new(<R<S15>>::u()), tk_: Cell::new(f64::NAN), wi_: JC::new(<Ta<u16>>::u()), rn_: JC::new(<Arr<R<S16>>>::u()), fk_: JC::new(<Arr<R<S17>>>::u()), hb_: JC::new(<Arr<R<S18>>>::u()) }); t1.icv_.set(t2.clone()); t2 } } };
        if !self.g_G_7135.get().some() {
            self.f_build_1117();
        }
        k_8164.icv_.set(s_8165.clone());;
        sc_8166 = self.f_state_1137(&k_8164, &s_8165, &o_8163);;
        self.f_events_1220(&k_8164, &s_8165);
        self.f_storm__1142(&k_8164, &s_8165);
        f_8167 = self.f_flash_1155(&k_8164, &s_8165);;
        self.g_P_7160.d[27].set((f_8167.a_.get() * 0.9));;
        self.f_heaven_1144(&k_8164, &s_8165);
        self.f_aurora_1145(&k_8164, &s_8165);
        self.f_clouds_1160(&k_8164, &s_8165, &f_8167);
        self.f_land_1176(&k_8164, &s_8165, &f_8167);
        self.f_auroraWater_1178(&k_8164);
        self.f_walls_1164(&s_8165, &f_8167);
        self.f_caps_1219(&k_8164, &s_8165);
        if !(s_8165.bow_.get().is_nan()) {
            {  let t3 = s_8165.bow_.get(); let t4 = (t3 + k_8164.dt_.get()); s_8165.bow_.set(t4);  };
            if (s_8165.bow_.get() > 80.0) {
                s_8165.bow_.set(f64::NAN);;
            }
        }
        {  let t5 = self.f_clamp_2_0((s_8165.bi_.get() + (if ((s_8165.bow_.get() > 5.0) && (s_8165.hr_.get() == 0.0)) { (k_8164.dt_.get() / 7.0) } else { ((-k_8164.dt_.get()) / 11.0) })), 0, 1); s_8165.bi_.set(t5); };
        self.f_bow__1161(80, 46, 31, 5, ((self.f_smooth01_150_4(s_8165.bi_.get(), 0, 1) * 0.6) * s_8165.hw_.r().get(0)));
        self.f_mist_1184(&k_8164);
        self.f_calve_1195(&k_8164, &s_8165);
        self.f_berg_1189(&k_8164, &s_8165, 0);
        self.f_berg_1189(&k_8164, &s_8165, 1);
        self.f_swell__1179(&k_8164, 0);
        self.f_berg_1189(&k_8164, &s_8165, 2);
        self.f_pans_1190(&k_8164, &s_8165);
        self.f_bigBerg_1193(&k_8164, &s_8165);
        self.f_swell__1179(&k_8164, 1);
        self.f_ghost_1191(&k_8164, &s_8165);
        self.f_seal_1202(&k_8164, &s_8165);
        self.f_berg_1189(&k_8164, &s_8165, 3);
        self.f_berg_1189(&k_8164, &s_8165, 4);
        self.f_powder_1218(&k_8164, &s_8165);
        if (self.g_P_7160.d[17].get() > 0.02) {
            self.f_rain__1214(&k_8164, &s_8165);
        }
        self.f_hole_1205(&k_8164, &s_8165, &f_8167);
        self.f_mirror_1203(&k_8164, &s_8165);
        self.f_storms_1201(&k_8164, &s_8165);
        self.f_cone_1207(&k_8164, &s_8165);
        self.f_shaft_1206(&k_8164, &s_8165);
        self.f_pour_1208(&k_8164, &s_8165);
        self.f_threads_1213(&k_8164, &s_8165);
        self.f_icicles_1211(&k_8164, &s_8165);
        if (((self.g_P_7160.d[19].get() > 0.02) || (self.g_P_7160.d[20].get() > 0.02)) || s_8165.fk_.get().some()) {
            self.f_flakes_1215(&k_8164, &s_8165);
        }
        if ((self.g_P_7160.d[18].get() > 0.02) || s_8165.hb_.get().some()) {
            self.f_hail__1216(&k_8164, &s_8165);
        }
        self.f_rings_1217(&k_8164, &s_8165.rg_.get(), &self.f_white_1139_2(0.95, f64::NAN));
        self.f_spin_1209(&k_8164, &s_8165);
        self.f_pillar_1210(&k_8164, &s_8165, &f_8167);
        s_8165.first_.set(false);;
    }

    fn f___frame_1223(&self, op_8169: f64, t_8170: f64, dt_8171: f64, tod_8172: Sym, wx_8173: Sym, wind_8174: f64, page_8175: Sym, haze_8176: f64, lights_8177: bool, k_8178: f64, tt_8179: f64, p_8180: f64) {
        let mut o_8181: R<S0> = <R<S0>>::u();
        if (op_8169 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), icv_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_8181 = R::new(S0 { tod_: Cell::new(tod_8172), wx_: Cell::new(wx_8173), wind_: Cell::new(wind_8174), haze_: Cell::new(haze_8176), lights_: Cell::new(lights_8177), future_: Cell::new(wx_8173), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_8175) });
        self.g___c_308.t_.set(t_8170);;
        self.g___c_308.dt_.set(dt_8171);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1221(&self.g___c_308, &o_8181);
        self.f_noClip_19();
    }
}
