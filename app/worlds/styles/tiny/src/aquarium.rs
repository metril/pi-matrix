// Converted from the JS world "aquarium" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("aquarium.bin");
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
    aqua_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), aqua_: Ld::ld(r) } } }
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
    now_: Cell<f64>,
    ph_: Cell<f64>,
    W_: JC<Arr<f64>>,
    W1_: JC<Arr<f64>>,
    ev_: Cell<f64>,
    ch_: Cell<f64>,
    t_: Cell<f64>,
    dt_: Cell<f64>,
    g_: Cell<f64>,
    L_: JC<R<S15>>,
    px_: Cell<f64>,
    bub_: Cell<f64>,
    bb_: Cell<f64>,
    goal_: JC<R<S16>>,
    F_: JC<Arr<R<S17>>>,
    T_: JC<Arr<R<S17>>>,
    K_: JC<R<S18>>,
    kt_: Cell<f64>,
    D_: JC<R<S19>>,
    hy_: Cell<f64>,
    fa_: Cell<f64>,
    P_: JC<Arr<R<S20>>>,
    fz_: Cell<f64>,
    hl_: Cell<f64>,
    la_: Cell<f64>,
    sfr_: JC<R<S11>>,
    pw_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { now_: Ld::ld(r), ph_: Ld::ld(r), W_: Ld::ld(r), W1_: Ld::ld(r), ev_: Ld::ld(r), ch_: Ld::ld(r), t_: Ld::ld(r), dt_: Ld::ld(r), g_: Ld::ld(r), L_: Ld::ld(r), px_: Ld::ld(r), bub_: Ld::ld(r), bb_: Ld::ld(r), goal_: Ld::ld(r), F_: Ld::ld(r), T_: Ld::ld(r), K_: Ld::ld(r), kt_: Ld::ld(r), D_: Ld::ld(r), hy_: Ld::ld(r), fa_: Ld::ld(r), P_: Ld::ld(r), fz_: Ld::ld(r), hl_: Ld::ld(r), la_: Ld::ld(r), sfr_: Ld::ld(r), pw_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S32>>,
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
    T_: JC<FnV<dyn Fn(&W, &Arr<f64>, &Arr<f64>, &Arr<f64>) -> Arr<f64> + 'static>>,
    T3_: Cell<[f64; 3]>,
    w_: JC<Arr<f64>>,
    nd_: Cell<f64>,
    nF_: Cell<f64>,
    dkk_: Cell<f64>,
    s1_: JC<Arr<f64>>,
    s2_: JC<Arr<f64>>,
    s3_: JC<Arr<f64>>,
    wt_: JC<Arr<f64>>,
    wm_: JC<Arr<f64>>,
    wb_: JC<Arr<f64>>,
    sun_: JC<Arr<f64>>,
    lawn_: JC<Arr<f64>>,
    wal_: JC<Arr<f64>>,
    orb_: Cell<f64>,
    lo_: Cell<f64>,
    la_: Cell<f64>,
    am_: JC<Arr<f64>>,
    a2_: JC<Arr<f64>>,
    lv_: JC<Arr<f64>>,
    hl_: Cell<f64>,
    cg_: Cell<f64>,
    fl_: Cell<f64>,
    sf_: JC<R<S11>>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { T_: Ld::ld(r), T3_: Ld::ld(r), w_: Ld::ld(r), nd_: Ld::ld(r), nF_: Ld::ld(r), dkk_: Ld::ld(r), s1_: Ld::ld(r), s2_: Ld::ld(r), s3_: Ld::ld(r), wt_: Ld::ld(r), wm_: Ld::ld(r), wb_: Ld::ld(r), sun_: Ld::ld(r), lawn_: Ld::ld(r), wal_: Ld::ld(r), orb_: Ld::ld(r), lo_: Ld::ld(r), la_: Ld::ld(r), am_: Ld::ld(r), a2_: Ld::ld(r), lv_: Ld::ld(r), hl_: Ld::ld(r), cg_: Ld::ld(r), fl_: Ld::ld(r), sf_: Ld::ld(r) } } }
pub struct S11 {
    m_: JC<R<S26>>,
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
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S13 {
    /// day dusk night
    d: [JC<R<S12>>; 3],
    x: Extra<R<S12>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S13: [Sym; 3] = [Sym(352), Sym(134), Sym(135)];
#[inline] fn K_S13_(k: Sym) -> Option<usize> { match k.0 { 352 => Some(0), 134 => Some(1), 135 => Some(2), _ => None } }
impl S13 {
    fn dg(&self, k: Sym) -> R<S12> { match K_S13_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S12>) { match K_S13_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S14 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S15 {
    /// wi fo sc ss pu ra sl ha sn pd gr po he bc
    d: [Cell<f64>; 14],
    x: Extra<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 14] = [Sym(138), Sym(143), Sym(144), Sym(145), Sym(147), Sym(139), Sym(141), Sym(140), Sym(142), Sym(150), Sym(146), Sym(151), Sym(149), Sym(148)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 143 => Some(1), 144 => Some(2), 145 => Some(3), 147 => Some(4), 139 => Some(5), 141 => Some(6), 140 => Some(7), 142 => Some(8), 150 => Some(9), 146 => Some(10), 151 => Some(11), 149 => Some(12), 148 => Some(13), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> f64 { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S16 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    sp_: Cell<f64>,
    fc_: Cell<f64>,
    lay_: Cell<f64>,
    z_: Cell<f64>,
    push_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { x_: Ld::ld(r), y_: Ld::ld(r), sp_: Ld::ld(r), fc_: Ld::ld(r), lay_: Ld::ld(r), z_: Ld::ld(r), push_: Ld::ld(r) } } }
pub struct S17 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    sp_: Cell<f64>,
    h_: Cell<f64>,
    d_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    w_: Cell<f64>,
    z_: Cell<f64>,
    lay_: Cell<f64>,
    wx_: Cell<f64>,
    wy_: Cell<f64>,
    wt_: Cell<f64>,
    wn_: Cell<f64>,
    act_: Cell<Sym>,
    aw_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { x_: Ld::ld(r), y_: Ld::ld(r), sp_: Ld::ld(r), h_: Ld::ld(r), d_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), w_: Ld::ld(r), z_: Ld::ld(r), lay_: Ld::ld(r), wx_: Ld::ld(r), wy_: Ld::ld(r), wt_: Ld::ld(r), wn_: Ld::ld(r), act_: Ld::ld(r), aw_: Ld::ld(r) } } }
pub struct S18 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    lv_: Cell<f64>,
    h_: Cell<f64>,
    pose_: Cell<Sym>,
    tr_: Cell<f64>,
    j_: Cell<f64>,
    land_: Cell<f64>,
    st_: Cell<f64>,
    to_: Cell<Sym>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { x_: Ld::ld(r), y_: Ld::ld(r), lv_: Ld::ld(r), h_: Ld::ld(r), pose_: Ld::ld(r), tr_: Ld::ld(r), j_: Ld::ld(r), land_: Ld::ld(r), st_: Ld::ld(r), to_: Ld::ld(r) } } }
pub struct S19 {
    x_: Cell<f64>,
    w_: Cell<f64>,
    n_: Cell<f64>,
    s_: Cell<f64>,
    p_: Cell<f64>,
    go_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x_: Ld::ld(r), w_: Ld::ld(r), n_: Ld::ld(r), s_: Ld::ld(r), p_: Ld::ld(r), go_: Ld::ld(r) } } }
pub struct S20 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    l_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), l_: Ld::ld(r) } } }
pub struct S21 {
    ord: Ord_,
    /// wi ra ha sl sn fo sc ss gr pu bc he pd po
    d: [JC<Arr<f64>>; 14],
    x: Extra<Arr<f64>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 14] = [Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 139 => Some(1), 140 => Some(2), 141 => Some(3), 142 => Some(4), 143 => Some(5), 144 => Some(6), 145 => Some(7), 146 => Some(8), 147 => Some(9), 148 => Some(10), 149 => Some(11), 150 => Some(12), 151 => Some(13), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S22 {
    n_: Cell<Sym>,
    tl_: Cell<f64>,
    s_: JC<Arr<Sym>>,
    f_: JC<Arr<Sym>>,
    p_: JC<R<S30>>,
    rest_: Cell<[f64; 2]>,
    lane_: Cell<[f64; 4]>,
    sp_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { n_: Ld::ld(r), tl_: Ld::ld(r), s_: Ld::ld(r), f_: Ld::ld(r), p_: Ld::ld(r), rest_: Ld::ld(r), lane_: Ld::ld(r), sp_: Ld::ld(r) } } }
pub struct S23 {
    /// wi ra ha sl sn fo sc ss gr pu bc he pd po
    d: [Cell<[f64; 3]>; 14],
    x: Extra<[f64; 3]>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 14] = [Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 139 => Some(1), 140 => Some(2), 141 => Some(3), 142 => Some(4), 143 => Some(5), 144 => Some(6), 145 => Some(7), 146 => Some(8), 147 => Some(9), 148 => Some(10), 149 => Some(11), 150 => Some(12), 151 => Some(13), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    /// sleep hug glass hide heat nose look pack surf food
    d: [JC<Arr<Arr<f64>>>; 10],
    x: Extra<Arr<Arr<f64>>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 10] = [Sym(162), Sym(340), Sym(342), Sym(156), Sym(159), Sym(158), Sym(344), Sym(157), Sym(155), Sym(160)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 162 => Some(0), 340 => Some(1), 342 => Some(2), 156 => Some(3), 159 => Some(4), 158 => Some(5), 344 => Some(6), 157 => Some(7), 155 => Some(8), 160 => Some(9), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> Arr<Arr<f64>> { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<f64>>) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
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
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S26 {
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
    en_: JC<Arr<R<S27>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S27 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S28 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: JC<Arr<f64>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S29 {
    ord: Ord_,
    /// t r w k e v d l m o
    d: [JC<Arr<f64>>; 10],
    x: Extra<Arr<f64>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 10] = [Sym(118), Sym(116), Sym(121), Sym(109), Sym(103), Sym(120), Sym(102), Sym(110), Sym(111), Sym(113)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 118 => Some(0), 116 => Some(1), 121 => Some(2), 109 => Some(3), 103 => Some(4), 120 => Some(5), 102 => Some(6), 110 => Some(7), 111 => Some(8), 113 => Some(9), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S30 {
    ord: Ord_,
    /// b d s w k n m l v c o y t e r h p
    d: [Cell<[f64; 3]>; 17],
    x: Extra<[f64; 3]>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 17] = [Sym(100), Sym(102), Sym(117), Sym(121), Sym(109), Sym(112), Sym(111), Sym(110), Sym(120), Sym(101), Sym(113), Sym(123), Sym(118), Sym(103), Sym(116), Sym(106), Sym(114)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 100 => Some(0), 102 => Some(1), 117 => Some(2), 121 => Some(3), 109 => Some(4), 112 => Some(5), 111 => Some(6), 110 => Some(7), 120 => Some(8), 101 => Some(9), 113 => Some(10), 123 => Some(11), 118 => Some(12), 103 => Some(13), 116 => Some(14), 106 => Some(15), 114 => Some(16), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S31 {
    /// sit front loaf curl w1 w2 jump
    d: [JC<Arr<Sym>>; 7],
    x: Extra<Arr<Sym>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 7] = [Sym(137), Sym(353), Sym(165), Sym(163), Sym(171), Sym(354), Sym(355)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 137 => Some(0), 353 => Some(1), 165 => Some(2), 163 => Some(3), 171 => Some(4), 354 => Some(5), 355 => Some(6), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> Arr<Sym> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Sym>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S13>,
    g_SKY_KEYS_85: Arr<R<S14>>,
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
    g_PG_5947: Arr<Sym>,
    g_WT_5949: Arr<Arr<[f64; 3]>>,
    g_WM_5950: Arr<Arr<[f64; 3]>>,
    g_WB_5951: Arr<Arr<[f64; 3]>>,
    g_SK1_5952: Arr<Arr<[f64; 3]>>,
    g_SK2_5953: Arr<Arr<[f64; 3]>>,
    g_SK3_5954: Arr<Arr<[f64; 3]>>,
    g_WAL_5955: Arr<Arr<[f64; 3]>>,
    g_AMB_5956: Arr<Arr<[f64; 3]>>,
    g_SUN_5957: Arr<Arr<[f64; 3]>>,
    g_LAWN_5958: Arr<Arr<[f64; 3]>>,
    g_SHA_5959: Arr<[f64; 3]>,
    g_LOW_5960: Arr<[f64; 3]>,
    g_LMP_5961: Arr<[f64; 3]>,
    g_ORB_5962: Arr<[f64; 3]>,
    g_LV_5963: R<S21>,
    g_LT_5964: R<S23>,
    g_LMAP_5974: Ta<f32>,
    g_SMAP_5975: Ta<f32>,
    g_HMAP_5976: Ta<f32>,
    g_GRV_5977: Arr<f64>,
    g_FISH_5979: Arr<R<S22>>,
    g_TET_5980: Arr<Arr<Sym>>,
    g_TOF_5981: Arr<[f64; 2]>,
    g_TOC_5982: Arr<[f64; 2]>,
    g_CAT_5983: R<S31>,
    g_CP_5984: R<S30>,
    g_DEER_5985: Arr<Arr<Sym>>,
    g_PLAN_5986: Arr<Arr<Arr<Sym>>>,
    g_SPOT_5987: R<S24>,
    g_BBOD_5992: Arr<Sym>,
    g_BG_5995: Arr<Arr<f64>>,
}
impl Core for W {
    const ID: &'static str = "aquarium";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___c_310: Ld::ld(r), g_DATA_3700: Ld::ld(r), g_MAPS_3705: Ld::ld(r), g_NZ_3706: Ld::ld(r), g_C64_3707: Ld::ld(r), g_RAMP_3709: Ld::ld(r), g_GAP_3710: Ld::ld(r), g_BLT_3711: Ld::ld(r), g_PUL_3712: Ld::ld(r), g_PG_5947: Ld::ld(r), g_WT_5949: Ld::ld(r), g_WM_5950: Ld::ld(r), g_WB_5951: Ld::ld(r), g_SK1_5952: Ld::ld(r), g_SK2_5953: Ld::ld(r), g_SK3_5954: Ld::ld(r), g_WAL_5955: Ld::ld(r), g_AMB_5956: Ld::ld(r), g_SUN_5957: Ld::ld(r), g_LAWN_5958: Ld::ld(r), g_SHA_5959: Ld::ld(r), g_LOW_5960: Ld::ld(r), g_LMP_5961: Ld::ld(r), g_ORB_5962: Ld::ld(r), g_LV_5963: Ld::ld(r), g_LT_5964: Ld::ld(r), g_LMAP_5974: Ld::ld(r), g_SMAP_5975: Ld::ld(r), g_HMAP_5976: Ld::ld(r), g_GRV_5977: Ld::ld(r), g_FISH_5979: Ld::ld(r), g_TET_5980: Ld::ld(r), g_TOF_5981: Ld::ld(r), g_TOC_5982: Ld::ld(r), g_CAT_5983: Ld::ld(r), g_CP_5984: Ld::ld(r), g_DEER_5985: Ld::ld(r), g_PLAN_5986: Ld::ld(r), g_SPOT_5987: Ld::ld(r), g_BBOD_5992: Ld::ld(r), g_BG_5995: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_911(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_910(&self) {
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
        let mut k_2_7625: i64 = 0;
        let mut k_3_7626: i64 = 0;
        let mut k_4_7627: i64 = 0;
        let mut i_2_7628: i64 = 0;
        let mut i_3_7629: i64 = 0;
        let mut i_4_7630: i64 = 0;
        let mut p_2_7635: i64 = 0;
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
        i_2_7628 = 0;;
        'l2: while (i_2_7628 < self.st.len(s_3751)) {
            v_3757 = (i32i(i32i(i32i(v_3757) << (6 & 31))) | i32f(L_3752.get((self.st.char_at(s_3751, (i_2_7628 as f64)).0 as f64))));;
            k_3758 = (k_3758 + 6);;
            if (k_3758 >= 8) {
                k_3758 = (k_3758 - 8);;
                let _ = B_3756.push(((i32i((i32i(v_3757) >> (k_3758 & 31))) & i32i(255)) as f64));
                v_3757 = (i32i(v_3757) & i32i((i32i(i32i(1) << (k_3758 & 31)) - 1)));;
            }
            i_2_7628 = i_2_7628 + 1;
        }
        i_3_7629 = 0;;
        'l3: while (i_3_7629 < 4) {
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7629 = i_3_7629 + 1;
        }
        y_3755 = 0;;
        'l4: while (y_3755 < 40) {
            x_3754 = 0;;
            'l5: while (x_3754 < 148) {
                'c5: {
                    i_4_7630 = ((y_3755 * 148) + x_3754);;
                    l_3766 = (if (x_3754 != 0) { (i_4_7630 - 1) } else { (-1) });;
                    u_3767 = (if (y_3755 != 0) { (i_4_7630 - 148) } else { (-1) });;
                    a_3769 = { let t1 = i_4_7630; let t2 = self.f_sym_594((((((if (l_3766 < 0) { 0 } else { A_3763.geti(l_3766) }) * 16) + ((if (u_3767 < 0) { 0 } else { A_3763.geti(u_3767) }) * 4)) + (if ((u_3767 < 0) || (x_3754 == (148 - 1))) { 0 } else { A_3763.geti((u_3767 + 1)) })) * 4), 2, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); A_3763.seti(t1, t2); t2 };;
                    if !(a_3769 != 0) {
                        if (l_3766 >= 0) {
                            H_3764.seti(i_4_7630, H_3764.geti(l_3766));;
                            U_3765.seti(i_4_7630, U_3765.geti(l_3766));;
                        }
                        break 'c5;
                    }
                    p_3768 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { H_3764.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { H_3764.geti(l_3766) } else { (i32i(((H_3764.geti(l_3766) + H_3764.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    k_2_7625 = (if ((l_3766 < 0) || (u_3767 < 0)) { 0 } else { 3.min((H_3764.geti(l_3766) - H_3764.geti(u_3767)).abs()) });;
                    { let t3 = i_4_7630; let t4 = self.f_sym_594((1024 + (((p_3768 * 4) + k_2_7625) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); H_3764.seti(t3, t4); };
                    k_3_7626 = (H_3764.geti(i_4_7630) - p_3768);;
                    k_4_7627 = (if (k_3_7626 < (-1)) { 0 } else { (if (k_3_7626 < 0) { 1 } else { (if (k_3_7626 == 0) { 2 } else { (if (k_3_7626 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7635 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { U_3765.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { U_3765.geti(l_3766) } else { (i32i(((U_3765.geti(l_3766) + U_3765.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7630; let t6 = self.f_sym_594((4096 + (((p_2_7635 * 5) + k_4_7627) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); U_3765.seti(t5, t6); };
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

    fn f_C_1(&self, h_318: &Arr<f64>) -> Arr<f64> {
        let mut c_319: f64 = f64::NAN;
        let mut v_320: f64 = f64::NAN;
        return h_318.clone();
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

    fn f_toLab_11(&self, c_342: &Arr<f64>) -> [f64; 3] {
        let mut r_343: f64 = f64::NAN;
        let mut g_344: f64 = f64::NAN;
        let mut b_345: f64 = f64::NAN;
        let mut l_346: f64 = f64::NAN;
        let mut m_347: f64 = f64::NAN;
        let mut s_348: f64 = f64::NAN;
        let mut c_2_6479: Arr<f64> = <Arr<f64>>::u();
        c_2_6479 = self.f_C_1(&c_342);;
        r_343 = self.f_lin_9(c_2_6479.get(0));
        g_344 = self.f_lin_9(c_2_6479.get(1));
        b_345 = self.f_lin_9(c_2_6479.get(2));
        l_346 = m::cbrt((((0.4122214708 * r_343) + (0.5363325363 * g_344)) + (0.0514459929 * b_345)));
        m_347 = m::cbrt((((0.2119034982 * r_343) + (0.6806995451 * g_344)) + (0.1073969566 * b_345)));
        s_348 = m::cbrt((((0.0883024619 * r_343) + (0.2817188376 * g_344)) + (0.6299787005 * b_345)));
        return [(((0.2104542553 * l_346) + (0.793617785 * m_347)) - (0.0040720468 * s_348)), (((1.9779984951 * l_346) - (2.428592205 * m_347)) + (0.4505937099 * s_348)), (((0.0259040371 * l_346) + (0.7827717662 * m_347)) - (0.808675766 * s_348))];
    }

    fn f_labOf_13(&self, h_353: &Arr<f64>) -> [f64; 3] {
        return self.f_toLab_11(&h_353);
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

    fn f_fromLab_12(&self, L_349: [f64; 3]) -> Arr<f64> {
        let mut l_350: f64 = f64::NAN;
        let mut m_351: f64 = f64::NAN;
        let mut s_352: f64 = f64::NAN;
        let mut l_2_6480: f64 = f64::NAN;
        let mut m_2_6481: f64 = f64::NAN;
        let mut s_2_6482: f64 = f64::NAN;
        l_350 = ((L_349[0] + (0.3963377774 * L_349[1])) + (0.2158037573 * L_349[2]));
        m_351 = ((L_349[0] - (0.1055613458 * L_349[1])) - (0.0638541728 * L_349[2]));
        s_352 = ((L_349[0] - (0.0894841775 * L_349[1])) - (1.291485548 * L_349[2]));
        l_2_6480 = ((l_350 * l_350) * l_350);;
        m_2_6481 = ((m_351 * m_351) * m_351);;
        s_2_6482 = ((s_352 * s_352) * s_352);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6480) - (3.3077115913 * m_2_6481)) + (0.2309699292 * s_2_6482))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6480) + (2.6097574011 * m_2_6481)) - (0.3413193965 * s_2_6482))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6480) - (0.7034186147 * m_2_6481)) + (1.707614701 * s_2_6482))) as f64)]);
    }

    fn f_mixLab_14(&self, a_354: &Arr<f64>, b_355: &Arr<f64>, t_356: f64) -> Arr<f64> {
        let mut A_357: [f64; 3] = <[f64; 3]>::u();
        let mut B_358: [f64; 3] = <[f64; 3]>::u();
        A_357 = self.f_labOf_13(&a_354);
        B_358 = self.f_labOf_13(&b_355);
        return self.f_fromLab_12([(A_357[0] + ((B_358[0] - A_357[0]) * t_356)), (A_357[1] + ((B_358[1] - A_357[1]) * t_356)), (A_357[2] + ((B_358[2] - A_357[2]) * t_356))]);
    }

    fn f_skyAt_75(&self, el_718: f64) -> Arr<Arr<f64>> {
        let mut k_719: Arr<R<S14>> = <Arr<R<S14>>>::u();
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
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_722: f64 = b0_;         return self.f_mixLab_14(&k_719.at((i_720 - 1)).c_.r().getf(n_722), &k_719.at(i_720).c_.r().getf(n_722), t_721);
 });
            }
            i_720 = i_720 + 1;
        }
        <Arr<Arr<f64>>>::u()
    }

    fn f_wk_88(&self, c_816: &R<S7>, o_817: &R<S0>) -> R<S9> {
        let mut s_818: R<S5> = <R<S5>>::u();
        let mut T_819: R<S12> = <R<S12>>::u();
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
        return { let t17: f64 = t_821; let t18: f64 = dt_820; let t19: R<S5> = s_818.clone(); let t20: f64 = el_825; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_825); let t22: f64 = self.f_clamp_2_0(((el_825 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_818.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_818.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_825 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_825) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_825 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_818.wind_.get(); let t29: f64 = wf_824; let t30: f64 = s_818.dr_.get(); let t31: f64 = s_818.sw_.get(); let t32: f64 = s_818.fl_.get(); let t33: Sym = o_817.wx_.get(); let t34: bool = ((o_817.wx_.get() == Sym(132)) || storm_822); let t35: bool = (o_817.wx_.get() == Sym(131)); let t36: bool = storm_822; let t37: bool = (o_817.wx_.get() != Sym(133)); let t38: bool = o_817.lights_.get(); let t39: f64 = o_817.haze_.get(); let t40: Sym = o_817.future_.get(); let t41: f64 = s_818.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_smooth01_150(&self, p_1388: f64, a_1389: f64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - a_1389) / (b_1390 - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_hsh_622_0(&self, n_4187: f64) -> f64 {
        let mut n_2_7817: f64 = f64::NAN;
        n_2_7817 = (m::sin(((n_4187 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7817 - (i64f(m::floor(n_2_7817)) as f64));
    }

    fn f_goal_878(&self, S_6031: &R<S6>, f_6032: &R<S17>, i_6033: i64, act_6034: Sym) {
        let mut s_6035: Arr<f64> = <Arr<f64>>::u();
        let mut t_6036: f64 = f64::NAN;
        let mut L_6037: Sym = Sym(0);
        let mut g_6038: R<S16> = <R<S16>>::u();
        let mut a_6039: f64 = f64::NAN;
        let mut a_2_8591: f64 = f64::NAN;
        let mut a_3_8592: f64 = f64::NAN;
        let mut a_4_8593: i64 = 0;
        let mut a_5_8594: f64 = f64::NAN;
        let mut a_6_8595: f64 = f64::NAN;
        let mut L_2_8597: [f64; 4] = <[f64; 4]>::u();
        s_6035 = (if self.g_SPOT_5987.dg(act_6034).some() { self.g_SPOT_5987.dg(act_6034).get(i_6033) } else { <Arr<f64>>::u() });
        t_6036 = S_6031.t_.get();
        g_6038 = S_6031.goal_.get();
        g_6038.x_.set(f_6032.x_.get());;
        g_6038.y_.set(f_6032.y_.get());;
        g_6038.sp_.set(f_6032.sp_.get());;
        g_6038.fc_.set(0.0);;
        g_6038.lay_.set(0.0);;
        g_6038.z_.set(0.0);;
        if (act_6034 == Sym(152)) {
            a_6039 = S_6031.bub_.get();;
            if (a_6039 < 5.6) {
                g_6038.x_.set(40.0);;
                {  let t1 = self.f_clamp_2_0(((44.0 - (a_6039 * 6.4)) + 4.0), 29, 40); g_6038.y_.set(t1); };
                g_6038.fc_.set(1.0);;
                g_6038.sp_.set(10.0);;
            } else {
                g_6038.x_.set(39.0);;
                g_6038.y_.set(38.0);;
                g_6038.fc_.set(1.0);;
            }
            return;
        }
        if (act_6034 == Sym(153)) {
            a_2_8591 = S_6031.px_.get();;
            g_6038.x_.set((a_2_8591 + vg(&([-5.0, 11.0, -24.0, -4.0, 6.0]), i_6033)));;
            g_6038.y_.set(vg(&([37.5, 31.5, 32.0, 50.0, 15.4]), i_6033));;
            g_6038.fc_.set(((if (m::cos(((t_6036 * 0.34) - ((i_6033 as f64) * 0.1))) > 0.0) { 1 } else { (-1) }) as f64));;
            g_6038.sp_.set(10.0);;
            return;
        }
        if (act_6034 == Sym(154)) {
            a_3_8592 = m::sin(((t_6036 * 1.15) + (if ((i_6033 == 0) || (i_6033 == 2)) { 0.0 } else { 2.4 })));;
            g_6038.x_.set(vg(&([28.0, 59.0, 28.0, 0.0, 66.0]), i_6033));;
            g_6038.y_.set((vg(&([20.0, 35.0, 35.0, 0.0, 17.5]), i_6033) + (3.2 * a_3_8592)));;
            g_6038.fc_.set(((if ((i_6033 == 0) || (i_6033 == 2)) { 1 } else { (if (i_6033 == 1) { (-1) } else { 1 }) }) as f64));;
            g_6038.sp_.set(13.0);;
            return;
        }
        if s_6035.clone().some() {
            a_4_8593 = (if (act_6034 == Sym(155)) { 1 } else { 0 });;
            g_6038.x_.set(s_6035.get(0));;
            g_6038.y_.set(s_6035.get(1));;
            g_6038.fc_.set(s_6035.get(2));;
            g_6038.lay_.set({ let t2 = s_6035.get(3); if tr(t2) { t2 } else { 0.0 } });;
            g_6038.sp_.set(((if ((act_6034 == Sym(156)) || (act_6034 == Sym(157))) { 13 } else { 9 }) as f64));;
            if (a_4_8593 != 0) {
                {  let t3 = g_6038.x_.get(); let t4 = (t3 + ((3.4 * m::sin(((t_6036 * 0.5) + ((i_6033 as f64) * 1.7)))) + (1.5 * m::sin(((t_6036 * 0.83) + (i_6033 as f64)))))); g_6038.x_.set(t4);  };
                {  let t5 = g_6038.y_.get(); let t6 = (t5 + (1.2 * m::sin(((t_6036 * 0.41) + ((i_6033 as f64) * 2.2))))); g_6038.y_.set(t6);  };
            }
            if (act_6034 == Sym(158)) {
                {  let t7 = g_6038.y_.get(); let t8 = (t7 + (1.5 * m::sin((t_6036 * 0.5)))); g_6038.y_.set(t8);  };
            }
            if ((act_6034 == Sym(156)) && (i_6033 == 0)) {
                {  let t9 = g_6038.x_.get(); let t10 = (t9 + (1.5 * m::sin((t_6036 * 0.9)))); g_6038.x_.set(t10);  };
            }
            if (act_6034 == Sym(159)) {
                {  let t11 = g_6038.x_.get(); let t12 = (t11 + (0.8 * m::sin(((t_6036 * 0.4) + ((i_6033 * 2) as f64))))); g_6038.x_.set(t12);  };
            }
            if (act_6034 == Sym(160)) {
                {  let t13 = g_6038.x_.get(); let t14 = (t13 + (1.2 * m::sin(((t_6036 * 0.7) + ((i_6033 * 2) as f64))))); g_6038.x_.set(t14);  };
                {  let t15 = g_6038.y_.get(); let t16 = (t15 + (1.2 * m::sin(((t_6036 * 0.9) + ((i_6033 as f64) * 1.7))))); g_6038.y_.set(t16);  };
            }
            return;
        }
        if (i_6033 < 3) {
            a_5_8594 = m::sin(((t_6036 * 0.42) - ((i_6033 as f64) * 0.1)));;
            g_6038.fc_.set(((if (m::cos(((t_6036 * 0.42) - ((i_6033 as f64) * 0.1))) > 0.0) { 1 } else { (-1) }) as f64));;
            L_6037 = S_6031.F_.r().at(0).act_.get();;
            g_6038.x_.set((if (i_6033 == 0) { (43.0 + (10.0 * a_5_8594)) } else { (if (i_6033 == 1) { (if (L_6037 == Sym(161)) { (62.0 + (8.0 * a_5_8594)) } else { (if (L_6037 == Sym(158)) { (46.0 + (7.0 * a_5_8594)) } else { (63.0 + (6.0 * a_5_8594)) }) }) } else { (if (L_6037 == Sym(161)) { (19.0 + (6.0 * a_5_8594)) } else { (15.0 + (3.0 * a_5_8594)) }) }) }));;
            g_6038.y_.set((if (i_6033 == 0) { (37.0 + (1.5 * m::sin((t_6036 * 0.31)))) } else { (if (i_6033 == 1) { ((if (L_6037 == Sym(158)) { 30.5 } else { 32.0 }) + (0.9 * m::sin((t_6036 * 0.37)))) } else { (33.0 + (3.0 * m::sin(((t_6036 * 0.27) + 1.0)))) }) }));;
            {  let t17 = (if (S_6031.now_.get() == 4.0) { self.f_smooth01_150(m::sin(((t_6036 * 0.28) + ((i_6033 as f64) * 1.6))), (-0.5), 0.7) } else { 0.0 }); g_6038.z_.set(t17); };
            return;
        }
        L_2_8597 = (if (i_6033 < 4) { self.g_FISH_5979.at(i_6033).lane_.get() } else { [27.0, 64.0, 15.4, 16.0] });;
        {  let t18 = f_6032.wt_.get(); let t19 = (t18 - S_6031.dt_.get()); f_6032.wt_.set(t19);  };
        if ((f_6032.wt_.get() <= 0.0) || (m::abs((f_6032.x_.get() - f_6032.wx_.get())) < 3.0)) {
            {  let t20 = f_6032.wn_.get(); let n_ = t20 + 1.0; f_6032.wn_.set(n_);  };
            f_6032.wt_.set(11.0);;
            a_6_8595 = self.f_hsh_622_0(((f_6032.wn_.get() * 3.3) + ((i_6033 * 17) as f64)));;
            f_6032.wx_.set((if (f_6032.wx_.get() > ((L_2_8597[0] + L_2_8597[1]) / 2.0)) { (L_2_8597[0] + (a_6_8595 * 11.0)) } else { (L_2_8597[1] - (a_6_8595 * 11.0)) }));;
            {  let t21 = (L_2_8597[2] + (self.f_hsh_622_0(((f_6032.wn_.get() * 5.1) + ((i_6033 * 7) as f64))) * (L_2_8597[3] - L_2_8597[2]))); f_6032.wy_.set(t21); };
        }
        g_6038.x_.set(f_6032.wx_.get());;
        g_6038.y_.set(f_6032.wy_.get());;
        {  let t22 = (if (S_6031.now_.get() == 4.0) { self.f_smooth01_150(m::sin(((t_6036 * 0.28) + ((i_6033 as f64) * 1.6))), (-0.5), 0.7) } else { 0.0 }); g_6038.z_.set(t22); };
        if (S_6031.now_.get() == 4.0) {
            {  let t23 = g_6038.sp_.get(); let t24 = (t23 * 0.8); g_6038.sp_.set(t24);  };
        }
    }

    fn f_clamp_2_1(&self, v_321: f64, a_322: f64, b_323: f64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_swim_879(&self, f_6040: &R<S17>, g_6041: &R<S16>, dt_6042: f64) {
        let mut dx_6043: f64 = f64::NAN;
        let mut ad_6044: f64 = f64::NAN;
        let mut v_6045: f64 = f64::NAN;
        let mut e_6046: f64 = f64::NAN;
        dx_6043 = (g_6041.x_.get() - f_6040.x_.get());
        ad_6044 = m::abs(dx_6043);
        if (tr(g_6041.fc_.get()) && (ad_6044 < 5.0)) {
            if (ad_6044 < 3.5) {
                f_6040.d_.set(g_6041.fc_.get());;
            }
        } else {
            if (ad_6044 > ((if ((dx_6043 * f_6040.d_.get()) > 0.0) { 0 } else { 4 }) as f64)) {
                f_6040.d_.set(((if (dx_6043 > 0.0) { 1 } else { (-1) }) as f64));;
            }
        }
        f_6040.h_.set((if (f_6040.h_.get() < f_6040.d_.get()) { m::min(f_6040.d_.get(), (f_6040.h_.get() + (dt_6042 / 0.42))) } else { m::max(f_6040.d_.get(), (f_6040.h_.get() - (dt_6042 / 0.42))) }));;
        v_6045 = self.f_clamp_2_1((dx_6043 * 0.9), (-g_6041.sp_.get()), g_6041.sp_.get());;
        if ((v_6045 * f_6040.h_.get()) < 0.0) {
            v_6045 = self.f_clamp_2_1(v_6045, (-2.5), 2.5);;
        } else {
            v_6045 = (v_6045 * m::abs(f_6040.h_.get()));;
        }
        e_6046 = (1.0 - m::exp(((-dt_6042) * 2.2)));;
        {  let t0 = f_6040.vx_.get(); let t1 = (t0 + ((v_6045 - f_6040.vx_.get()) * e_6046)); f_6040.vx_.set(t1);  };
        {  let t2 = f_6040.vy_.get(); let t3 = (t2 + ((self.f_clamp_2_1(((g_6041.y_.get() - f_6040.y_.get()) * 0.8), ((-g_6041.sp_.get()) * 0.65), (g_6041.sp_.get() * 0.65)) - f_6040.vy_.get()) * e_6046)); f_6040.vy_.set(t3);  };
        {  let t4 = f_6040.x_.get(); let t5 = (t4 + (f_6040.vx_.get() * dt_6042)); f_6040.x_.set(t5);  };
        {  let t6 = f_6040.y_.get(); let t7 = (t6 + (f_6040.vy_.get() * dt_6042)); f_6040.y_.set(t7);  };
        {  let t8 = self.f_clamp_2_0(f_6040.x_.get(), (3 + 8), (78 - 8)); f_6040.x_.set(t8); };
        {  let t9 = f_6040.w_.get(); let t10 = (t9 + (dt_6042 * (3.2 + m::min(9.0, (((m::abs(f_6040.vx_.get()) + m::abs(f_6040.vy_.get())) * 0.8) + { let t11 = g_6041.push_.get(); if tr(t11) { t11 } else { 0.0 } }))))); f_6040.w_.set(t10);  };
        {  let t12 = f_6040.z_.get(); let t13 = (t12 + self.f_clamp_2_1((g_6041.z_.get() - f_6040.z_.get()), ((-dt_6042) * 0.5), (dt_6042 * 0.5))); f_6040.z_.set(t13);  };
    }

    fn f_lerp_3_0(&self, a_324: i64, b_325: i64, t_326: f64) -> f64 {
        return ((a_324 as f64) + (((b_325 - a_324) as f64) * t_326));
    }

    fn f_catStep_880(&self, S_6047: &R<S6>, K_6048: &R<S18>, want_6049: Sym, dt_6050: f64) {
        let mut sp_6051: Sym = Sym(0);
        let mut ps_6052: Sym = Sym(0);
        let mut tx_6053: i64 = 0;
        let mut lv_6054: i64 = 0;
        let mut d_6055: i64 = 0;
        let mut gx_6056: i64 = 0;
        let mut face_6057: i64 = 0;
        let mut pw_6058: Sym = Sym(0);
        sp_6051 = self.st.char_at(want_6049, 0.0);
        ps_6052 = self.st.slice(want_6049, 2.0, f64::NAN);
        tx_6053 = (if (sp_6051 == Sym(78)) { 91 } else { (if (sp_6051 == Sym(80)) { 86 } else { 109 }) });
        lv_6054 = (if (sp_6051 == Sym(78)) { 0 } else { 1 });
        d_6055 = 0;
        gx_6056 = tx_6053;
        if (K_6048.j_.get() >= 0.0) {
            {  let t0 = K_6048.j_.get(); let t1 = (t0 + (dt_6050 / 0.62)); K_6048.j_.set(t1);  };
            {  let t2 = (self.f_lerp_3_0((if tr(K_6048.lv_.get()) { 57 } else { 44 }), (if tr(K_6048.lv_.get()) { 44 } else { 57 }), ((K_6048.j_.get() * K_6048.j_.get()) * (3.0 - (2.0 * K_6048.j_.get())))) - (5.0 * m::sin((3.141592653589793 * self.f_clamp_2_0(K_6048.j_.get(), 0, 1))))); K_6048.y_.set(t2); };
            if (K_6048.j_.get() >= 1.0) {
                K_6048.j_.set(-1.0);;
                K_6048.lv_.set((1.0 - K_6048.lv_.get()));;
                K_6048.y_.set(((if tr(K_6048.lv_.get()) { 57 } else { 44 }) as f64));;
                K_6048.land_.set(0.25);;
            }
            return;
        }
        if (K_6048.land_.get() > 0.0) {
            {  let t3 = K_6048.land_.get(); let t4 = (t3 - dt_6050); K_6048.land_.set(t4);  };
            return;
        }
        if (K_6048.lv_.get() != (lv_6054 as f64)) {
            gx_6056 = 97;;
        }
        if (m::abs((K_6048.x_.get() - (gx_6056 as f64))) > 0.4) {
            d_6055 = (if (K_6048.x_.get() < (gx_6056 as f64)) { 1 } else { (-1) });;
        }
        face_6057 = { let t5 = d_6055; if (t5 != 0) { t5 } else { (if (K_6048.lv_.get() != (lv_6054 as f64)) { 1 } else { (if ((sp_6051 == Sym(80)) || (ps_6052 == Sym(163))) { (-1) } else { 1 }) }) } };
        pw_6058 = (if (d_6055 != 0) { Sym(164) } else { (if (K_6048.lv_.get() != (lv_6054 as f64)) { Sym(165) } else { ps_6052 }) });
        if (K_6048.pose_.get() != pw_6058) {
            if (K_6048.tr_.get() <= 0.0) {
                K_6048.tr_.set(0.5);;
                K_6048.to_.set(pw_6058);;
            }
            {  let t6 = K_6048.tr_.get(); let t7 = (t6 - dt_6050); K_6048.tr_.set(t7);  };
            if (K_6048.tr_.get() <= 0.0) {
                K_6048.pose_.set(pw_6058);;
                K_6048.tr_.set(0.0);;
            }
            return;
        }
        K_6048.tr_.set(0.0);;
        if (K_6048.h_.get() != (face_6057 as f64)) {
            K_6048.h_.set((if (K_6048.h_.get() < (face_6057 as f64)) { m::min((face_6057 as f64), (K_6048.h_.get() + (dt_6050 / 0.22))) } else { m::max((face_6057 as f64), (K_6048.h_.get() - (dt_6050 / 0.22))) }));;
            return;
        }
        if (d_6055 != 0) {
            {  let t8 = K_6048.x_.get(); let t9 = (t8 + ((d_6055 as f64) * m::min((9.0 * dt_6050), m::abs(((gx_6056 as f64) - K_6048.x_.get()))))); K_6048.x_.set(t9);  };
            {  let t10 = K_6048.st_.get(); let t11 = (t10 + (dt_6050 * 3.4)); K_6048.st_.set(t11);  };
            return;
        }
        if (K_6048.lv_.get() != (lv_6054 as f64)) {
            K_6048.j_.set(0.0);;
        }
    }

    fn f_step_881(&self, S_6059: &R<S6>, dt_6060: f64) {
        let mut now_6061: f64 = f64::NAN;
        let mut i_6062: i64 = 0;
        let mut j_6063: i64 = 0;
        let mut g_6064: R<S16> = <R<S16>>::u();
        let mut f_6065: R<S17> = <R<S17>>::u();
        let mut q_6066: Sym = Sym(0);
        let mut act_6067: Sym = Sym(0);
        let mut pl_6068: Arr<Sym> = <Arr<Sym>>::u();
        let mut big_6069: [f64; 3] = <[f64; 3]>::u();
        let mut tg_6070: f64 = f64::NAN;
        let mut ti_6071: [f64; 3] = <[f64; 3]>::u();
        let mut L_6072: R<S15> = <R<S15>>::u();
        let mut o_6073: R<S17> = <R<S17>>::u();
        let mut ax_6074: f64 = f64::NAN;
        let mut dy_6075: f64 = f64::NAN;
        let mut r_6076: f64 = f64::NAN;
        let mut hd_6077: R<S17> = <R<S17>>::u();
        let mut td_6078: Sym = Sym(0);
        let mut FO_6079: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut wd_6080: f64 = f64::NAN;
        let mut D_6081: R<S19> = <R<S19>>::u();
        let mut feed_6082: bool = false;
        let mut eat_6083: i64 = 0;
        let mut i_2_8602: i64 = 0;
        let mut i_3_8603: i64 = 0;
        let mut f_3_8605: R<S17> = <R<S17>>::u();
        let mut f_4_8606: R<S20> = <R<S20>>::u();
        let mut g_3_8609: R<S16> = <R<S16>>::u();
        let mut j_3_8611: i64 = 0;
        now_6061 = S_6059.now_.get();
        pl_6068 = self.g_PLAN_5986.atf(now_6061).getf(S_6059.ph_.get());
        big_6069 = [0.0, 1.0, 2.0];
        {  let t0 = S_6059.t_.get(); let t1 = (t0 + dt_6060); S_6059.t_.set(t1);  };
        S_6059.dt_.set(dt_6060);;
        {  let t2 = S_6059.ch_.get(); let t3 = (t2 + dt_6060); S_6059.ch_.set(t3);  };
        {  let t4 = S_6059.g_.get(); let t5 = (t4 + (dt_6060 * (0.8 + (S_6059.L_.r().d[0].get() * 2.0)))); S_6059.g_.set(t5);  };
        let t6 = self.g_LV_5963.clone();
        'l1: for k_ in t6.ord.keys(&[Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151)]) {
            let on_ = match k_ { _ => t6.dg(k_).some() };
            if !on_ { continue; }
            q_6066 = k_;
                tg_6070 = self.g_LV_5963.dg(q_6066).getf(now_6061);
                ti_6071 = self.g_LT_5964.dg(q_6066);
                L_6072 = S_6059.L_.get();
                if (S_6059.ch_.get() > (if (tg_6070 > L_6072.dg(q_6066)) { ti_6071[0] } else { 0.3 })) {
                    L_6072.ds(q_6066, (if (tg_6070 > L_6072.dg(q_6066)) { m::min(tg_6070, (L_6072.dg(q_6066) + (dt_6060 / ti_6071[1]))) } else { m::max(tg_6070, (L_6072.dg(q_6066) - (dt_6060 / ti_6071[2]))) }));;
                }
        }
        S_6059.px_.set((48.0 + (10.0 * m::sin((S_6059.t_.get() * 0.34)))));;
        {  let t7 = S_6059.bub_.get(); let t8 = (t7 + dt_6060); S_6059.bub_.set(t8);  };
        if ((S_6059.bub_.get() > 8.5) && (now_6061 != 10.0)) {
            S_6059.bub_.set(0.0);;
        }
        i_6062 = 0;;
        'l2: while (i_6062 < 5) {
            f_6065 = S_6059.F_.r().get(i_6062);;
            if (f_6065.act_.get() != pl_6068.get(i_6062)) {
                {  let t9 = f_6065.aw_.get(); let t10 = (t9 + dt_6060); f_6065.aw_.set(t10);  };
                if (!f_6065.act_.get().some() || (f_6065.aw_.get() > vg(&([0.2, 0.9, 0.5, 1.3, 0.1]), i_6062))) {
                    f_6065.act_.set(pl_6068.get(i_6062));;
                    f_6065.aw_.set(0.0);;
                }
            } else {
                f_6065.aw_.set(0.0);;
            }
            act_6067 = f_6065.act_.get();;
            self.f_goal_878(&S_6059, &f_6065, i_6062, act_6067);
            g_6064 = S_6059.goal_.get();;
            g_6064.push_.set((if (act_6067 == Sym(155)) { 4.0 } else { (if (act_6067 == Sym(162)) { (-1.4) } else { 0.0 }) }));;
            if ((i_6062 < 4) && !same(g_6064.lay_.get(), f_6065.lay_.get())) {
                if (((f_6065.y_.get() < 23.0) && (f_6065.x_.get() < 45.0)) && (f_6065.x_.get() > 14.0)) {
                    f_6065.lay_.set(g_6064.lay_.get());;
                } else {
                    g_6064.x_.set(vg(&([41.0, 21.0, 31.0, 34.0]), i_6062));;
                    g_6064.y_.set(vg(&([20.0, 18.0, 21.0, 19.0]), i_6062));;
                    g_6064.fc_.set(0.0);;
                    g_6064.sp_.set(14.0);;
                }
            } else {
                if (((i_6062 < 3) && !tr(g_6064.lay_.get())) && (m::abs((g_6064.x_.get() - f_6065.x_.get())) > 6.0)) {
                    j_6063 = 0;;
                    'l3: while (j_6063 < 3) {
                        if ((j_6063 != i_6062) && !tr(S_6059.F_.r().at(j_6063).lay_.get())) {
                            o_6073 = S_6059.F_.r().get(j_6063);
                            ax_6074 = m::abs((o_6073.x_.get() - f_6065.x_.get()));
                            dy_6075 = (f_6065.y_.get() - o_6073.y_.get());
                            r_6076 = (if ((i_6062 == 1) || (j_6063 == 1)) { 12.5 } else { 10.5 });
                            if ((ax_6074 < 20.0) && (m::abs(dy_6075) < r_6076)) {
                                {  let t11 = self.f_clamp_2_0((g_6064.y_.get() + (((((if ((dy_6075 >= 0.0) && !((dy_6075 == 0.0) && (i_6062 < j_6063))) { 1 } else { (-1) }) as f64) * (r_6076 - m::abs(dy_6075))) * 2.6) * (1.0 - (ax_6074 / 26.0)))), 18, 43); g_6064.y_.set(t11); };
                            }
                        }
                        j_6063 = j_6063 + 1;
                    }
                }
            }
            self.f_swim_879(&f_6065, &g_6064, dt_6060);
            i_6062 = i_6062 + 1;
        }
        hd_6077 = S_6059.F_.r().get(4);
        td_6078 = pl_6068.get(4);
        FO_6079 = (if ((td_6078 == Sym(159)) || (td_6078 == Sym(157))) { self.g_TOC_5982.clone() } else { self.g_TOF_5981.clone() });
        i_2_8602 = 0;;
        'l4: while (i_2_8602 < 5) {
            f_3_8605 = S_6059.T_.r().get(i_2_8602);;
            g_3_8609 = S_6059.goal_.get();;
            wd_6080 = hd_6077.d_.get();
            g_3_8609.fc_.set(0.0);;
            g_3_8609.z_.set(hd_6077.z_.get());;
            g_3_8609.lay_.set(0.0);;
            g_3_8609.push_.set(((if (td_6078 == Sym(155)) { 4 } else { 0 }) as f64));;
            g_3_8609.sp_.set((11.0 + ((i_2_8602 as f64) * 0.6)));;
            if (td_6078 == Sym(156)) {
                g_3_8609.x_.set(vg(&([65.0, 65.0, 66.0, 65.0, 68.0]), i_2_8602));;
                g_3_8609.y_.set(vg(&([46.0, 49.0, 33.0, 26.0, 36.0]), i_2_8602));;
                g_3_8609.fc_.set(((if ((i32i(i_2_8602) & i32i(1)) != 0) { 1 } else { (-1) }) as f64));;
            } else {
                {  let t12 = self.f_clamp_2_0((hd_6077.x_.get() + FO_6079.at(i_2_8602)[0]), (9 + i_2_8602), (72 - i_2_8602)); g_3_8609.x_.set(t12); };
                g_3_8609.y_.set(((hd_6077.y_.get() + FO_6079.at(i_2_8602)[1]) + ((if ((td_6078 == Sym(159)) || (td_6078 == Sym(157))) { 0.6 } else { 0.8 }) * m::sin(((S_6059.t_.get() * 0.7) + ((i_2_8602 as f64) * 1.9))))));;
                if ((td_6078 != Sym(161)) && (td_6078 != Sym(153))) {
                    g_3_8609.fc_.set(wd_6080);;
                } else {
                    if (m::abs((g_3_8609.x_.get() - f_3_8605.x_.get())) < 4.0) {
                        g_3_8609.fc_.set(wd_6080);;
                    }
                }
            }
            f_3_8605.lay_.set((if ((td_6078 == Sym(156)) && (i_2_8602 != 3)) { (if ((f_3_8605.y_.get() < 16.0) || (f_3_8605.x_.get() < 50.0)) { 1.0 } else { f_3_8605.lay_.get() }) } else { (if ((f_3_8605.y_.get() < 16.0) || (f_3_8605.x_.get() < 50.0)) { 0.0 } else { f_3_8605.lay_.get() }) }));;
            self.f_swim_879(&f_3_8605, &g_3_8609, dt_6060);
            i_2_8602 = i_2_8602 + 1;
        }
        self.f_catStep_880(&S_6059, &S_6059.K_.get(), pl_6068.get(5), dt_6060);
        {  let t13 = self.f_clamp_2_0((S_6059.kt_.get() + (if ((now_6061 == 2.0) && (S_6059.ph_.get() < 2.0)) { (if (S_6059.ch_.get() > 0.8) { (dt_6060 / 2.5) } else { 0.0 }) } else { ((-dt_6060) / 2.2) })), 0, 1); S_6059.kt_.set(t13); };
        D_6081 = S_6059.D_.get();
        {  let t14 = D_6081.w_.get(); let t15 = (t14 - dt_6060); D_6081.w_.set(t15);  };
        if (D_6081.x_.get() >= 116.0) {
            if (((now_6061 == 4.0) && (S_6059.ch_.get() > 6.0)) && (D_6081.w_.get() <= 0.0)) {
                D_6081.x_.set(115.9);;
                D_6081.n_.set(0.0);;
            }
        } else {
            D_6081.p_.set(((D_6081.w_.get() > 0.0) as i64 as f64));;
            D_6081.go_.set((!tr(D_6081.p_.get()) as i64 as f64));;
            if (now_6061 != 4.0) {
                D_6081.w_.set(m::min(D_6081.w_.get(), 0.0));;
            }
            if !tr(D_6081.p_.get()) {
                {  let t16 = D_6081.x_.get(); let t17 = (t16 - (dt_6060 * 2.3)); D_6081.x_.set(t17);  };
                {  let t18 = D_6081.s_.get(); let t19 = (t18 + (dt_6060 * 2.0)); D_6081.s_.set(t19);  };
                if (((D_6081.n_.get() == 0.0) && (D_6081.x_.get() < 105.5)) && (now_6061 == 4.0)) {
                    D_6081.n_.set(1.0);;
                    D_6081.w_.set(12.0);;
                }
                if (D_6081.x_.get() < 82.0) {
                    D_6081.x_.set(116.0);;
                    D_6081.w_.set(3.0);;
                }
            }
        }
        feed_6082 = ((pl_6068.get(4) == Sym(160)) && (S_6059.ch_.get() > 2.0));
        {  let t20 = self.f_clamp_2_0((S_6059.hy_.get() + (if feed_6082 { (dt_6060 / 2.2) } else { ((-dt_6060) / 2.0) })), 0, 1); S_6059.hy_.set(t20); };
        if (S_6059.hy_.get() >= 1.0) {
            {  let t21 = S_6059.fa_.get(); let t22 = (t21 + dt_6060); S_6059.fa_.set(t22);  };
            if (S_6059.fa_.get() > 0.55) {
                S_6059.fa_.set(0.0);;
                let _ = S_6059.P_.get().push({ let t23: f64 = (69.0 + (self.f_hsh_622_0((S_6059.t_.get() * 7.0)) * 6.0)); let t24: f64 = 8.0; let t25: f64 = self.f_hsh_622_0((S_6059.t_.get() * 3.7)); let t26: f64 = 0.0; R::new(S20 { x_: Cell::new(t23), y_: Cell::new(t24), s_: Cell::new(t25), l_: Cell::new(t26) }) });
            }
        }
        i_3_8603 = (S_6059.P_.r().len() - 1);;
        'l5: while (i_3_8603 >= 0) {
            f_4_8606 = S_6059.P_.r().get(i_3_8603);;
            {  let t27 = f_4_8606.l_.get(); let t28 = (t27 + dt_6060); f_4_8606.l_.set(t28);  };
            if (f_4_8606.y_.get() < 10.0) {
                {  let t29 = f_4_8606.y_.get(); let t30 = (t29 + (dt_6060 * 9.0)); f_4_8606.y_.set(t30);  };
            } else {
                {  let t31 = f_4_8606.y_.get(); let t32 = (t31 + (dt_6060 * (1.3 + f_4_8606.s_.get()))); f_4_8606.y_.set(t32);  };
                {  let t33 = f_4_8606.x_.get(); let t34 = (t33 - ((dt_6060 * (4.4 + (2.5 * f_4_8606.s_.get()))) * ((if (f_4_8606.x_.get() > 14.0) { 1 } else { 0 }) as f64))); f_4_8606.x_.set(t34);  };
            }
            eat_6083 = ((f_4_8606.y_.get() > 27.0) as i64);
            j_3_8611 = 0;;
            'l6: while (j_3_8611 < 5) {
                if (((f_4_8606.y_.get() > 12.0) && (m::abs(((S_6059.F_.r().at(j_3_8611).x_.get() + (S_6059.F_.r().at(j_3_8611).d_.get() * vg(&([8.0, 6.0, 8.0, 7.0, 3.0]), j_3_8611))) - f_4_8606.x_.get())) < 2.0)) && (m::abs((S_6059.F_.r().at(j_3_8611).y_.get() - f_4_8606.y_.get())) < 3.0)) {
                    eat_6083 = 1;;
                }
                j_3_8611 = j_3_8611 + 1;
            }
            if (eat_6083 != 0) {
                let _ = S_6059.P_.r().splice((i_3_8603 as f64), 1.0, vec![]);
            }
            i_3_8603 = i_3_8603 - 1;
        }
        {  let t35 = S_6059.fz_.get(); let t36 = (t35 + dt_6060); S_6059.fz_.set(t36);  };
        if ((((now_6061 == 10.0) && (S_6059.fz_.get() > 6.5)) || ((now_6061 == 11.0) && (S_6059.fz_.get() > 13.0))) && (S_6059.ch_.get() > 6.0)) {
            S_6059.fz_.set(0.0);;
        }
    }

    fn f_P_898(&self, tb_6330: &Arr<Arr<[f64; 3]>>, act_6322: &Arr<f64>, S_6312: &R<S6>, sum_6323: f64, T3_6326: [f64; 3]) -> Arr<f64> {
        let mut r_6331: f64 = f64::NAN;
        let mut g_6332: f64 = f64::NAN;
        let mut b_6333: f64 = f64::NAN;
        let mut m_6334: i64 = 0;
        let mut n_6335: i64 = 0;
        let mut w_6336: f64 = f64::NAN;
        let mut v_6337: [f64; 3] = <[f64; 3]>::u();
        r_6331 = 0.0;
        g_6332 = 0.0;
        b_6333 = 0.0;
        m_6334 = 0;;
        'l1: while (m_6334 < act_6322.len()) {
            n_6335 = 0;;
            'l2: while (n_6335 < 3) {
                w_6336 = ((S_6312.W_.r().getf(act_6322.get(m_6334)) / sum_6323) * vg(&T3_6326, n_6335));;
                if (w_6336 > 0.0) {
                    v_6337 = tb_6330.atf(act_6322.get(m_6334)).get(n_6335);;
                    r_6331 = (r_6331 + (v_6337[0] * w_6336));;
                    g_6332 = (g_6332 + (v_6337[1] * w_6336));;
                    b_6333 = (b_6333 + (v_6337[2] * w_6336));;
                }
                n_6335 = n_6335 + 1;
            }
            m_6334 = m_6334 + 1;
        }
        return Arr::<f64>::of(vec![r_6331, g_6332, b_6333]);
    }

    fn f_Q_899(&self, tb_6338: &Arr<[f64; 3]>, act_6322: &Arr<f64>, S_6312: &R<S6>, sum_6323: f64, T3_6326: [f64; 3]) -> f64 {
        let mut r_6339: f64 = f64::NAN;
        let mut m_6340: i64 = 0;
        let mut n_6341: i64 = 0;
        r_6339 = 0.0;
        m_6340 = 0;;
        'l1: while (m_6340 < act_6322.len()) {
            n_6341 = 0;;
            'l2: while (n_6341 < 3) {
                r_6339 = (r_6339 + (((S_6312.W_.r().getf(act_6322.get(m_6340)) / sum_6323) * vg(&T3_6326, n_6341)) * vg(&tb_6338.atf(act_6322.get(m_6340)), n_6341)));;
                n_6341 = n_6341 + 1;
            }
            m_6340 = m_6340 + 1;
        }
        return r_6339;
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

    fn f_make_595(&self, c_3780: &R<S25>) -> R<S11> {
        let mut f_3781: R<S11> = <R<S11>>::u();
        f_3781 = R::new(S11 { m_: JC::new(<R<S26>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3780.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3780.tint_.get().is_nan()) { 0.45 } else { c_3780.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3780.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3780.rain_.get().is_nan()) { 1.0 } else { c_3780.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3780.ground_.get(); if tr(t7) { t7 } else { c_3780.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3780.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3780.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3780.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3780.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3780.haze_.get().is_nan()) { 0.2 } else { c_3780.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3780.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3780.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3780.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3780.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3780.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3780.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3780.flash_.get().is_nan()) { 1.0 } else { c_3780.flash_.get() })), top_: Cell::new((if (c_3780.top_.get().is_nan()) { 1.0 } else { c_3780.top_.get() })), pt_: Cell::new(0.0) });
        f_3781.sy_.set(((f_3781.base_.get() - f_3781.top_.get()) / 29.0));;
        f_3781.sa_.set(m::min((f_3781.sy_.get() * 1.08), 1.0));;
        if !f_3781.free_.get().some() {
            f_3781.free_.set([f_3781.x0_.get(), f_3781.x1_.get()]);;
        }
        f_3781.sx_.set((if (c_3780.size_.get() == Sym(168)) { 1.0 } else { (if (c_3780.size_.get() == Sym(169)) { 0.66 } else { (if (c_3780.size_.get() == Sym(167)) { 0.42 } else { ((c_3780.size_.get().some() || tr(m::min(1.0, (f_3781.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_7638: i64 = 0;
        o_3798 = Arr::<f64>::of(vec![]);
        i_3795 = 0;;
        'l1: while (i_3795 < K_3786) {
            let _ = o_3798.push((i_3795 as f64));
            i_3795 = i_3795 + 1;
        }
        i_2_7638 = (K_3786 - 1);;
        'l2: while (i_2_7638 > 0) {
            j_3796 = i64f(m::floor((self.f_hs_588_0((id_3782 + ((b_3794 * 17) as f64)), i_2_7638) * ((i_2_7638 + 1) as f64))));;
            v_3797 = o_3798.get(i_2_7638);;
            o_3798.set(i_2_7638, o_3798.get(j_3796));;
            o_3798.set(j_3796, v_3797);;
            i_2_7638 = i_2_7638 - 1;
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
        L_3785 = { let t0 = only_3784; if t0.some() { t0 } else { Sym(170) } };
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
        let mut j_2_7622: i64 = 0;
        let mut f_2_7623: f64 = f64::NAN;
        let mut g_2_7624: f64 = f64::NAN;
        i_3744 = i64f(m::floor(x_3742));
        j_3745 = i64f(m::floor(y_3743));
        f_3746 = (x_3742 - (i_3744 as f64));
        g_3747 = (y_3743 - (j_3745 as f64));
        f_2_7623 = ((f_3746 * f_3746) * (3.0 - (2.0 * f_3746)));;
        g_2_7624 = ((g_3747 * g_3747) * (3.0 - (2.0 * g_3747)));;
        a_3748 = i32i(i32i((i32i(j_3745) & i32i(63))) << (6 & 31));;
        b_3749 = i32i(i32i((i32i((j_3745 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7622 = (i32i((i_3744 + 1)) & i32i(63));;
        i_3744 = (i32i(i_3744) & i32i(63));;
        return ((((l_g_NZ_3706.get((a_3748 + i_3744)) * (1.0 - f_2_7623)) + (l_g_NZ_3706.get((a_3748 + j_2_7622)) * f_2_7623)) * (1.0 - g_2_7624)) + (((l_g_NZ_3706.get((b_3749 + i_3744)) * (1.0 - f_2_7623)) + (l_g_NZ_3706.get((b_3749 + j_2_7622)) * f_2_7623)) * g_2_7624));
    }

    fn f_cl_590_2(&self, v_3739: f64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_cl_590_3(&self, v_3739: f64, a_3740: f64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_fit_598(&self, f_3799: &R<S11>) {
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
        let mut m_3827: R<S26> = <R<S26>>::u();
        let mut cw_3828: f64 = f64::NAN;
        let mut lo_3829: f64 = f64::NAN;
        let mut hi_3830: f64 = f64::NAN;
        let mut ma_3831: f64 = f64::NAN;
        let mut mb_3832: f64 = f64::NAN;
        let mut y_2_7641: i64 = 0;
        let mut y_3_7642: i64 = 0;
        let mut y_4_7643: i64 = 0;
        let mut y_5_7644: i64 = 0;
        let mut y_6_7645: i64 = 0;
        let mut x_3_7647: i64 = 0;
        let mut x_4_7648: i64 = 0;
        let mut x_5_7649: i64 = 0;
        let mut d_3_7651: f64 = f64::NAN;
        let mut c_3_7653: i64 = 0;
        let mut c_4_7654: i64 = 0;
        let mut c_5_7655: i64 = 0;
        let mut b_3_7657: f64 = f64::NAN;
        let mut a_3_7659: f64 = f64::NAN;
        let mut a_4_7660: f64 = f64::NAN;
        let mut i_3_7662: i64 = 0;
        let mut i_4_7663: i64 = 0;
        let mut i_5_7664: i64 = 0;
        let mut p_3_7666: i64 = 0;
        let mut p_4_7667: f64 = f64::NAN;
        let mut j_3_7669: i64 = 0;
        let mut j_4_7670: i64 = 0;
        let mut q_3_7672: i64 = 0;
        let mut q_4_7673: f64 = f64::NAN;
        let mut g_3_7675: i64 = 0;
        let mut g_4_7676: f64 = f64::NAN;
        let mut g_5_7677: f64 = f64::NAN;
        let mut g_6_7678: f64 = f64::NAN;
        let mut g_7_7679: f64 = f64::NAN;
        let mut g_8_7680: f64 = f64::NAN;
        let mut e_3_7682: f64 = f64::NAN;
        let mut e_4_7683: R<S27> = <R<S27>>::u();
        let mut hi_3_7686: f64 = f64::NAN;
        let mut lo_3_7688: f64 = f64::NAN;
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
                g_3_7675 = ((((y_3813 + 1) * s_3810) + x_3812) + 1);;
                if (a_3816 > 0.0) {
                    A_3824.set(g_3_7675, (a_3816 / d_3819));;
                    H_3825.set(g_3_7675, ((b_3817 / a_3816) / 15.0));;
                    U_3826.set(g_3_7675, ((c_3818 / a_3816) / 15.0));;
                }
                x_3812 = x_3812 + 1;
            }
            y_3813 = y_3813 + 1;
        }
        e_3_7682 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3806))));;
        if (e_3_7682 > 1.01) {
            i_3_7662 = 0;;
            'l5: while (i_3_7662 < A_3824.len()) {
                { let t0 = i_3_7662; let t1 = self.f_cl_590_0((0.45 + ((H_3825.get(i_3_7662) - 0.45) * e_3_7682)), 0, 1); H_3825.set(t0, t1); };
                { let t2 = i_3_7662; let t3 = self.f_cl_590_0((0.4 + ((U_3826.get(i_3_7662) - 0.4) * e_3_7682)), 0, 1); U_3826.set(t2, t3); };
                i_3_7662 = i_3_7662 + 1;
            }
        }
        m_3827 = {  let t4 = R::new(S26 { w_: Cell::new((w_3808 as f64)), h_: Cell::new((h_3809 as f64)), sx_: Cell::new(sx_3806), sy_: Cell::new(sy_3807), A_: JC::new(A_3824.clone()), H_: JC::new(H_3825.clone()), U_: JC::new(U_3826.clone()), a_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), t_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), by_: JC::new(Ta::<i16>::new((w_3808 as f64))), ty_: JC::new(Ta::<i16>::new((w_3808 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3808 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3809 as f64))), rn_: JC::new(k_3800.r_.get()), fl_: Cell::new(fl_3811), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S27>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3799.m_.set(t4.clone()); t4 };;
        x_3_7647 = 0;;
        'l6: while (x_3_7647 < w_3808) {
            { let t8 = m_3827.by_.get(); let t9 = x_3_7647; let t10 = { let t5 = m_3827.ty_.get(); let t6 = x_3_7647; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7641 = 0;;
            'l7: while (y_2_7641 < h_3809) {
                if (A_3824.get(((((y_2_7641 + 1) * s_3810) + x_3_7647) + 1)) > 0.6) {
                    if (m_3827.ty_.r().geti(x_3_7647) < 0) {
                        m_3827.ty_.r().seti(x_3_7647, y_2_7641);;
                    }
                    m_3827.by_.r().seti(x_3_7647, y_2_7641);;
                }
                y_2_7641 = y_2_7641 + 1;
            }
            x_3_7647 = x_3_7647 + 1;
        }
        ma_3831 = 0.0;
        mb_3832 = 0.0;
        m_3827.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3827.en_.set(Arr::<R<S27>>::of(vec![]));;
        i_4_7663 = 0;;
        'l8: while (i_4_7663 < 2) {
            c_3_7653 = 0;; y_3_7642 = 1;;
            'l9: while (y_3_7642 <= h_3809) {
                if (A_3824.get(((y_3_7642 * s_3810) + (if (i_4_7663 != 0) { (w_3808 - 1) } else { 2 }))) > 0.5) {
                    c_3_7653 = c_3_7653 + 1;
                }
                y_3_7642 = y_3_7642 + 1;
            }
            q_3_7672 = i64f({ let t11 = m_3827.L_.get(); let t12 = i_4_7663; let t13 = ((if (tr(k_3800.c_.get()) && ((c_3_7653 as f64) > (3.0 * sy_3807))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3806 * 1.1))) * self.f_cl_590_1((((c_3_7653 as f64) / 17.0) / sy_3807), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7683 = R::new(S27 { p_: JC::new(Ta::<i32>::new(((q_3_7672 * h_3809) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7672 * h_3809) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7672 * h_3809) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7672 as f64))) });;
            let _ = m_3827.en_.r().push(e_4_7683.clone());
            d_3_7651 = (((f_3799.storm_.get() * 5.0) + (f_3799.id_.get() % 97.0)) + ((i_4_7663 * 40) as f64));;
            x_4_7648 = 0;;
            'l10: while (x_4_7648 < q_3_7672) {
                u_3805 = (((x_4_7648 as f64) + 0.5) / (q_3_7672 as f64));;
                j_3_7669 = (w_3808 - 1).min((3 + i64f(m::round(((x_4_7648 as f64) * 1.35)))));;
                if (i_4_7663 != 0) {
                    j_3_7669 = ((w_3808 - 1) - j_3_7669);;
                }
                g_4_7676 = m::max(0.0, (1.0 - (1.12 * u_3805)));;
                a_3_7659 = self.f_cl_590_1((m::pow(g_4_7676, 0.95) * (1.0 + ((0.55 * u_3805) * ((self.f_nz_591(((((x_4_7648 as f64) * 0.17) / sx_3806) + d_3_7651), 3.0) * 2.0) + self.f_nz_591(((((x_4_7648 as f64) * 0.45) / sx_3806) + d_3_7651), 9.0))))), 0.05, 1);;
                a_4_7660 = (1.0 - ((1.0 - a_3_7659) * m::min(1.0, ((x_4_7648 as f64) / 3.0))));;
                b_3_7657 = (((25.5 - (4.0 * u_3805)) + (3.0 * self.f_nz_591(((((x_4_7648 as f64) * 0.09) / sx_3806) + d_3_7651), 20.0))) * sy_3807);;
                lo_3829 = { let a_ = -1.0; hi_3830 = a_; a_ };;
                y_4_7643 = (h_3809 - 1);;
                'l11: while (y_4_7643 >= 0) {
                    if (A_3824.get(((((y_4_7643 + 1) * s_3810) + j_3_7669) + 1)) > 0.5) {
                        if (hi_3830 < 0.0) {
                            hi_3830 = (y_4_7643 as f64);;
                        }
                        lo_3829 = (y_4_7643 as f64);;
                    } else {
                        if ((hi_3830 >= 0.0) && ((lo_3829 - (y_4_7643 as f64)) > (1.5 * sy_3807))) {
                            break 'l11;
                        }
                    }
                    y_4_7643 = y_4_7643 - 1;
                }
                if ((x_4_7648 != 0) && (hi_3830 >= 0.0)) {
                    lo_3829 = (ma_3831 + ((lo_3829 - ma_3831) * 0.25));;
                    hi_3830 = (mb_3832 + ((hi_3830 - mb_3832) * 0.25));;
                } else {
                    if (x_4_7648 != 0) {
                        lo_3829 = ma_3831;;
                        hi_3830 = mb_3832;;
                    }
                }
                ma_3831 = lo_3829;;
                mb_3832 = hi_3830;;
                e_4_7683.m_.r().set(x_4_7648, (0.85 * m::min(1.0, (((x_4_7648 + 1) as f64) / 4.0))));;
                y_5_7644 = 0;;
                'l12: while (y_5_7644 < h_3809) {
                    'c12: {
                        g_5_7677 = (b_3_7657 + ((((y_5_7644 as f64) + 0.5) - b_3_7657) / (if ((y_5_7644 as f64) < b_3_7657) { a_4_7660 } else { (0.2 + (0.8 * a_4_7660)) })));;
                        p_3_7666 = i64f(m::floor(g_5_7677));;
                        if (((p_3_7666 < 0) && (k_3800.c_.get() == 2.0)) && (p_3_7666 > (-5))) {
                            p_3_7666 = 0;;
                        }
                        c_4_7654 = ((y_5_7644 * q_3_7672) + x_4_7648);;
                        if ((p_3_7666 < 0) || (p_3_7666 >= h_3809)) {
                            e_4_7683.k_.r().seti(c_4_7654, 0);;
                            break 'c12;
                        }
                        e_4_7683.p_.r().seti(c_4_7654, ((p_3_7666 * w_3808) + j_3_7669));;
                        g_6_7678 = ((0.5 + (self.f_nz_591((((((x_4_7648 as f64) * 0.1) / sx_3806) + ((y_5_7644 as f64) * 0.05)) + d_3_7651), ((((y_5_7644 as f64) * 0.62) / sy_3807) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7648 as f64) * 0.31) / sx_3806) + d_3_7651), ((((y_5_7644 as f64) * 0.9) / sy_3807) + 31.0)) * 0.45));;
                        { let t14 = e_4_7683.k_.get(); let t15 = c_4_7654; let t16 = self.f_cl_590_0((((g_6_7678 + 0.62) - ((1.25 * u_3805) * m::sqrt(u_3805))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7666 as f64) < (lo_3829 - 1.0)) {
                            { let t17 = e_4_7683.k_.get(); let t18 = c_4_7654; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_7648 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7679 = self.f_cl_590_0((((p_3_7666 as f64) - lo_3829) / m::max(1.0, (hi_3830 - lo_3829))), 0, 1);;
                        { let t21 = e_4_7683.v_.get(); let t22 = c_4_7654; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_7679)) + (0.4 * self.f_nz_591(((((x_4_7648 as f64) * 0.13) / sx_3806) + d_3_7651), ((((y_5_7644 as f64) * 0.3) / sy_3807) + 50.0)))) + ((if ((((if (i_4_7663 != 0) { 1 } else { (-1) }) as f64) * f_3799.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3805 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7644 = y_5_7644 + 1;
                }
                x_4_7648 = x_4_7648 + 1;
            }
            i_4_7663 = i_4_7663 + 1;
        }
        m_3827.F_.set(Ta::<f32>::new(((w_3808 * h_3809) as f64)));;
        i_5_7664 = 0;;
        'l13: while (i_5_7664 < 2) {
            if !tr(m_3827.L_.r().get(i_5_7664)) {
                y_6_7645 = 0;;
                'l14: while (y_6_7645 < h_3809) {
                    'c14: {
                        x_5_7649 = 0;;
                        'l15: while ((x_5_7649 < w_3808) && (A_3824.get((((y_6_7645 + 1) * s_3810) + (if (i_5_7664 != 0) { (w_3808 - x_5_7649) } else { (x_5_7649 + 1) }))) < 0.3)) {
                            m_3827.F_.r().seti(((y_6_7645 * w_3808) + (if (i_5_7664 != 0) { ((w_3808 - 1) - x_5_7649) } else { x_5_7649 })), 1);;
                            x_5_7649 = x_5_7649 + 1;
                        }
                        if (x_5_7649 >= w_3808) {
                            break 'c14;
                        }
                        j_4_7670 = 0;;
                        'l16: while ((j_4_7670 < 26) && ((x_5_7649 + j_4_7670) < w_3808)) {
                            c_5_7655 = (if (i_5_7664 != 0) { (((w_3808 - 1) - x_5_7649) - j_4_7670) } else { (x_5_7649 + j_4_7670) });;
                            g_8_7680 = ((0.45 + (self.f_nz_591(((((c_5_7655 as f64) * 0.09) / sx_3806) + ((i_5_7664 * 40) as f64)), ((((y_6_7645 as f64) * 0.34) / sy_3807) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7655 as f64) * 0.3) / sx_3806), ((((y_6_7645 as f64) * 0.8) / sy_3807) + 90.0)) * 0.35));;
                            { let t24 = m_3827.F_.get(); let t25 = ((y_6_7645 * w_3808) + c_5_7655); let t26 = m::max(m_3827.F_.r().get(((y_6_7645 * w_3808) + c_5_7655)), (1.0 - self.f_cl_590_0((((j_4_7670 as f64) - (sx_3806 * ((6.5 * self.f_cl_590_2(g_8_7680, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7645 as f64) / sy_3807) - 25.5) - (2.0 * self.f_nz_591((((c_5_7655 as f64) * 0.1) / sx_3806), 7.0)))))) * self.f_cl_590_0(((((y_6_7645 as f64) / sy_3807) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7670 = j_4_7670 + 1;
                        }
                    }
                    y_6_7645 = y_6_7645 + 1;
                }
            }
            i_5_7664 = i_5_7664 + 1;
        }
        m_3827.c_.set(k_3800.c_.get());;
        p_4_7667 = ((if fl_3811 { (148.0 - (k_3800.f_.get() + 10.0)) } else { (k_3800.f_.get() + 10.0) }) * sx_3806);;
        q_4_7673 = (f_3799.free_.get()[1] - f_3799.free_.get()[0]);;
        f_3799.rest_.set(((((f_3799.free_.get()[0] + f_3799.free_.get()[1]) / 2.0) - p_4_7667) + (((v3_3804 - 0.5) * q_4_7673) * 0.4)));;
        lo_3_7688 = ((f_3799.x1_.get() - (w_3808 as f64)) + 4.0);;
        hi_3_7686 = (f_3799.x0_.get() - 4.0);;
        if !tr(k_3800.c_.get()) {
            lo_3_7688 = { let a_ = f_3799.rest_.get(); hi_3_7686 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3799.rest_.get(), lo_3_7688, hi_3_7686))) as f64); f_3799.rest_.set(t27); };
        m_3827.Y_.set((i64f(m::round(((f_3799.base_.get() - (30.0 * sy_3807)) + ((v2_3803 - 0.5) * 1.6)))) as f64));;
        f_3799.row_.set(0.0);;
        f_3799.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3739: i64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { (a_3740 as f64) } else { (if ((v_3739 as f64) > b_3741) { b_3741 } else { (v_3739 as f64) }) });
    }

    fn f_step_599(&self, f_3833: &R<S11>, w_3834: f64, t_3835: f64) -> R<S11> {
        let mut dt_3836: f64 = f64::NAN;
        let mut u_3837: f64 = f64::NAN;
        let mut i_3838: f64 = f64::NAN;
        let mut p_3839: f64 = f64::NAN;
        let mut a_3840: f64 = f64::NAN;
        let mut m_3841: R<S26> = <R<S26>>::u();
        let mut k_3842: f64 = f64::NAN;
        let mut x_3843: f64 = f64::NAN;
        let mut n_3844: f64 = f64::NAN;
        let mut w_2_7689: f64 = f64::NAN;
        let mut p_2_7690: i64 = 0;
        let mut p_3_7691: f64 = f64::NAN;
        let mut p_4_7692: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7693: i64 = 0;
        let mut a_3_7694: f64 = f64::NAN;
        let mut u_2_7695: f64 = f64::NAN;
        let mut u_3_7696: f64 = f64::NAN;
        let mut u_4_7697: f64 = f64::NAN;
        let mut i_3_7699: i64 = 0;
        let mut k_3_7701: f64 = f64::NAN;
        let mut k_4_7702: f64 = f64::NAN;
        dt_3836 = (t_3835 - f_3833.t_.get());
        f_3833.t_.set(t_3835);;
        if !((dt_3836 > 0.0) && (dt_3836 < 0.3)) {
            dt_3836 = (if (dt_3836 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7689 = self.f_cl_590_0(w_3834, 0, 1);;
        if !tr(f_3833.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3833.w_.set(t2); t2 }; f_3833.bolt_.set(t1); t1 }; f_3833.flash_.set(t0); };
            if (w_2_7689 < 0.004) {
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
            f_3833.u_.set((if tr(f_3833.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7689) + 1e-9) }));;
            self.f_fit_598(&f_3833);
        }
        m_3841 = f_3833.m_.get();;
        f_3833.born_.set(1.0);;
        p_3839 = (1.0 - w_2_7689);;
        a_3840 = (dt_3836 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3839 - f_3833.u_.get()))))), ((0.03 + (0.7 * (if (f_3833.side_.get() > 0.0) { (1.03 - f_3833.u_.get()) } else { (f_3833.u_.get() + 0.02) }))) + (if (f_3833.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3833.u_.set((if (p_3839 > f_3833.u_.get()) { m::min(p_3839, (f_3833.u_.get() + a_3840)) } else { m::max(p_3839, (f_3833.u_.get() - a_3840)) }));;
        f_3833.w_.set(w_2_7689);;
        u_3837 = self.f_cl_590_0(((f_3833.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3837 >= 0.999) && (w_2_7689 < 0.004)) {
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
        if ((w_2_7689 > 0.8) && (u_3837 < 0.2)) {
            {  let t8 = f_3833.clk_.get(); let t9 = (t8 + dt_3836); f_3833.clk_.set(t9);  };
        }
        {  let t10 = f_3833.ub_.get(); let t11 = (t10 + dt_3836); f_3833.ub_.set(t11);  };
        if (((f_3833.clk_.get() >= f_3833.tb_.get()) && (w_2_7689 > 0.8)) && (u_3837 < 0.2)) {
            i_3838 = ((f_3833.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3833.id_.get() + 5.0), f_3833.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3833.tb_.get(); let t13 = (t12 + self.g_GAP_3710.getf(i_3838)); f_3833.tb_.set(t13);  };
            f_3833.bs_.set(i_3838);;
            f_3833.ub_.set(0.0);;
            k_3842 = f_3833.last_.get();;
            a_2_7693 = 0;;
            'l1: while (a_2_7693 < 6) {
                x_3843 = (0.08 + (0.84 * self.f_hs_588_1(((f_3833.id_.get() + (f_3833.storm_.get() * 7.0)) + ((a_2_7693 * 3) as f64)), f_3833.nb_.get())));;
                if (m::abs((x_3843 - k_3842)) > 0.2) {
                    p_2_7690 = i64f(m::round(((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))) - f_3833.X_.get())));;
                    if (((p_2_7690 > 0) && ((p_2_7690 as f64) < m_3841.w_.get())) && (((m_3841.by_.r().geti(p_2_7690) - m_3841.ty_.r().geti(p_2_7690)) as f64) > (5.0 * m_3841.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7693 = a_2_7693 + 1;
            }
            f_3833.last_.set(x_3843);;
            f_3833.px_.set((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))));;
            p_3_7691 = self.f_cl_590_4(i64f(m::round((f_3833.px_.get() - f_3833.X_.get()))), 0, (m_3841.w_.get() - 1.0));;
            {  let t14 = (if (m_3841.by_.r().getif(p_3_7691) < 0) { (f_3833.base_.get() - (8.0 * m_3841.sy_.get())) } else { ((m_3841.Y_.get() + (m_3841.ty_.r().getif(p_3_7691) as f64)) + (((m_3841.by_.r().getif(p_3_7691) - m_3841.ty_.r().getif(p_3_7691)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3833.nb_.get(), f_3833.id_.get()))))) }); f_3833.py_.set(t14); };
            {  let t15 = f_3833.nb_.get(); let n_ = t15 + 1.0; f_3833.nb_.set(n_);  };
        }
        a_3_7694 = 0.0;;
        f_3833.bolt_.set(1e-9);;
        if (f_3833.ub_.get() < 2.4) {
            p_4_7692 = self.g_PUL_3712.getf(((((f_3833.nb_.get() * 2.0) + f_3833.id_.get()) + f_3833.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                p_4_7692 = self.g_PUL_3712.get(((i32f(f_3833.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7699 = 0;;
            'l2: while (i_3_7699 < p_4_7692.len()) {
                'c2: {
                    u_2_7695 = (f_3833.ub_.get() - p_4_7692.at(i_3_7699)[0]);;
                    if (u_2_7695 < 0.0) {
                        break 'c2;
                    }
                    u_3_7696 = ((if (u_2_7695 < 0.07) { (u_2_7695 / 0.07) } else { m::exp(((-(u_2_7695 - 0.07)) * 4.2)) }) * p_4_7692.at(i_3_7699)[1]);;
                    if (u_3_7696 >= a_3_7694) {
                        a_3_7694 = u_3_7696;;
                        {  let t16 = ((if (((i_3_7699 != 0) && same(f_3833.bid_.get(), f_3833.nb_.get())) && tr(f_3833.pn_.get())) { f_3833.bx_.get() } else { f_3833.px_.get() }) + (((self.f_hs_588_0(f_3833.nb_.get(), i_3_7699) - 0.5) * 17.0) * m_3841.sx_.get())); f_3833.fx_.set(t16); };
                        {  let t17 = (f_3833.py_.get() + (((self.f_hs_588_0(f_3833.nb_.get(), (i_3_7699 + 5)) - 0.5) * 6.0) * m_3841.sy_.get())); f_3833.fy_.set(t17); };
                    }
                }
                i_3_7699 = i_3_7699 + 1;
            }
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                u_4_7697 = ((f_3833.ub_.get() - p_4_7692.at(1)[0]) - 0.03);;
                k_3_7701 = (0.11 + (0.09 * self.f_hs_588_0(f_3833.nb_.get(), 9)));;
                if (u_4_7697 >= 0.0) {
                    f_3833.bolt_.set((if (u_4_7697 < k_3_7701) { 1.0 } else { m::exp(((-(u_4_7697 - k_3_7701)) * 6.0)) }));;
                }
                if (f_3833.bolt_.get() < 0.03) {
                    f_3833.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7702 = (self.f_cl_590_0(((w_2_7689 - 0.7) * 5.0), 0, 1) * f_3833.gain_.get());;
        f_3833.flash_.set((if (a_3_7694 < 0.02) { 1e-9 } else { (a_3_7694 * k_4_7702) }));;
        {  let t18 = f_3833.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7702)); f_3833.bolt_.set(t19);  };
        return f_3833.clone();
    }

    fn f_mul_886(&self, c_6142: &Arr<f64>, m_6143: &Arr<f64>) -> Arr<f64> {
        let mut c_2_8649: Arr<f64> = <Arr<f64>>::u();
        c_2_8649 = self.f_C_1(&c_6142);;
        return Arr::<f64>::of(vec![m::min(255.0, (c_2_8649.get(0) * m_6143.get(0))), m::min(255.0, (c_2_8649.get(1) * m_6143.get(1))), m::min(255.0, (c_2_8649.get(2) * m_6143.get(2)))]);
    }

    fn f_mix_615(&self, a_4147: &Arr<f64>, b_4148: &Arr<f64>, t_4149: f64) -> Arr<f64> {
        let mut a_4147 = a_4147.clone();
        let mut b_4148 = b_4148.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4147.get(0) + ((b_4148.get(0) - a_4147.get(0)) * t_4149)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4147.get(1) + ((b_4148.get(1) - a_4147.get(1)) * t_4149)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4147.get(2) + ((b_4148.get(2) - a_4147.get(2)) * t_4149)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_span_616_0(&self, x0_4150: f64, x1_4151: f64, y_4152: i64, c_4153: &Arr<f64>, a_4154: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_4150 = x0_4150;
        let mut x1_4151 = x1_4151;
        let mut i_4155: f64 = f64::NAN;
        let mut e_4156: f64 = f64::NAN;
        let mut r_4157: f64 = f64::NAN;
        let mut g_4158: f64 = f64::NAN;
        let mut b_4159: f64 = f64::NAN;
        if (((y_4152 as f64) < self.g_clip_6.y0_.get()) || ((y_4152 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        if (x0_4150 < self.g_clip_6.x0_.get()) {
            x0_4150 = self.g_clip_6.x0_.get();;
        }
        if (x1_4151 > self.g_clip_6.x1_.get()) {
            x1_4151 = self.g_clip_6.x1_.get();;
        }
        i_4155 = ((((y_4152 * 128) as f64) + x0_4150) * 3.0);
        e_4156 = ((((y_4152 * 128) as f64) + x1_4151) * 3.0);
        r_4157 = c_4153.get(0);
        g_4158 = c_4153.get(1);
        b_4159 = c_4153.get(2);
        if (a_4154 >= 1.0) {
            'l1: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, r_4157);;
                l_g_fb_5.setf((i_4155 + 1.0), g_4158);;
                l_g_fb_5.setf((i_4155 + 2.0), b_4159);;
                i_4155 = (i_4155 + 3.0);;
            }
        } else {
            'l2: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, (((l_g_fb_5.getif(i_4155) as f64) + ((r_4157 - (l_g_fb_5.getif(i_4155) as f64)) * a_4154)) + 0.5));;
                l_g_fb_5.setf((i_4155 + 1.0), (((l_g_fb_5.getif((i_4155 + 1.0)) as f64) + ((g_4158 - (l_g_fb_5.getif((i_4155 + 1.0)) as f64)) * a_4154)) + 0.5));;
                l_g_fb_5.setf((i_4155 + 2.0), (((l_g_fb_5.getif((i_4155 + 2.0)) as f64) + ((b_4159 - (l_g_fb_5.getif((i_4155 + 2.0)) as f64)) * a_4154)) + 0.5));;
                i_4155 = (i_4155 + 3.0);;
            }
        }
    }

    fn f_rect_618_0(&self, x_4164: i64, y_4165: i64, w_4166: i64, h_4167: i64, c_4168: &Arr<f64>, a_4169: f64) {
        let mut c_4168 = c_4168.clone();
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_7810: i64 = 0;
        let mut y_2_7811: i64 = 0;
        let mut w_2_7812: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_7810 = ((i32i((x_4164 + 512)) | i32i(0)) - 512);;
        y_2_7811 = ((i32i((y_4165 + 512)) | i32i(0)) - 512);;
        w_2_7812 = w_4166;;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_0((x_2_7810 as f64), ((x_2_7810 + w_2_7812) as f64), (y_2_7811 + j_4170), &c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_hl_619_0(&self, x_4171: i64, y_4172: i64, w_4173: i64, c_4174: &Arr<f64>, a_4175: f64) {
        self.f_rect_618_0(x_4171, y_4172, w_4173, 1, &c_4174, a_4175);
    }

    fn f_vl_620_0(&self, x_4176: i64, y_4177: i64, h_4178: i64, c_4179: &Arr<f64>, a_4180: f64) {
        self.f_rect_618_0(x_4176, y_4177, 1, h_4178, &c_4179, a_4180);
    }

    fn f_room_901(&self, S_6345: &R<S6>, V_6346: &R<S10>) {
        let mut w_6347: Arr<f64> = <Arr<f64>>::u();
        let mut m_6348: Arr<f64> = <Arr<f64>>::u();
        let mut sb_6349: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6350: Arr<f64> = <Arr<f64>>::u();
        let mut sd_6351: Arr<f64> = <Arr<f64>>::u();
        w_6347 = V_6346.wal_.get();
        m_6348 = V_6346.am_.get();
        sb_6349 = self.f_mul_886(&Arr::of(vec![88.0, 184.0, 188.0]), &m_6348);
        sl_6350 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![152.0, 224.0, 216.0]), &m_6348), &V_6346.sun_.get(), (0.15 + (0.3 * V_6346.lo_.get())));
        sd_6351 = self.f_mul_886(&Arr::of(vec![64.0, 152.0, 164.0]), &m_6348);
        self.f_rect_618_0(0, 0, 128, 57, &w_6347, f64::NAN);
        self.f_rect_618_0(0, 0, (78 + 2), 2, &self.f_mix_615(&w_6347, &Arr::of(vec![255.0, 255.0, 255.0]), 0.08), f64::NAN);
        self.f_rect_618_0((78 + 1), (44 + 3), 128, 10, &self.f_mix_615(&w_6347, &V_6346.wb_.get(), 0.16), f64::NAN);
        self.f_rect_618_0(0, 57, 128, 7, &sb_6349, f64::NAN);
        self.f_hl_619_0(0, 57, 128, &sl_6350, f64::NAN);
        self.f_hl_619_0(0, (57 + 1), 128, &self.f_mix_615(&sb_6349, &sl_6350, 0.4), f64::NAN);
        self.f_rect_618_0(0, 63, 128, 1, &sd_6351, f64::NAN);
        self.f_rect_618_0((3 + 1), (57 + 1), ((78 - 3) - 2), 1, &sd_6351, f64::NAN);
        self.f_vl_620_0(63, (57 + 2), 5, &sd_6351, 0.5);
        if ((V_6346.lo_.get() > 0.05) || (V_6346.nF_.get() > 0.2)) {
            self.f_rect_618_0((78 + 4), 57, ((128 - 78) - 4), 2, &V_6346.sun_.get(), (0.3 * V_6346.lo_.get()));
        }
    }

    fn f_box_628(&self, x_4220: i64, y_4221: i64, w_4222: i64, h_4223: i64) -> [f64; 4] {
        let mut o_4224: [f64; 4] = <[f64; 4]>::u();
        o_4224 = [self.g_clip_6.x0_.get(), self.g_clip_6.y0_.get(), self.g_clip_6.x1_.get(), self.g_clip_6.y1_.get()];
        self.g_clip_6.x0_.set(m::max(o_4224[0], (x_4220 as f64)));;
        self.g_clip_6.y0_.set(m::max(o_4224[1], (y_4221 as f64)));;
        self.g_clip_6.x1_.set(m::min(o_4224[2], ((x_4220 + w_4222) as f64)));;
        self.g_clip_6.y1_.set(m::min(o_4224[3], ((y_4221 + h_4223) as f64)));;
        return o_4224;
    }

    fn f_span_616_1(&self, x0_4150: f64, x1_4151: f64, y_4152: i64, c_4153: &Arr<f64>, a_4154: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_4150 = x0_4150;
        let mut x1_4151 = x1_4151;
        let mut i_4155: f64 = f64::NAN;
        let mut e_4156: f64 = f64::NAN;
        let mut r_4157: f64 = f64::NAN;
        let mut g_4158: f64 = f64::NAN;
        let mut b_4159: f64 = f64::NAN;
        if (((y_4152 as f64) < self.g_clip_6.y0_.get()) || ((y_4152 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        if (x0_4150 < self.g_clip_6.x0_.get()) {
            x0_4150 = self.g_clip_6.x0_.get();;
        }
        if (x1_4151 > self.g_clip_6.x1_.get()) {
            x1_4151 = self.g_clip_6.x1_.get();;
        }
        i_4155 = ((((y_4152 * 128) as f64) + x0_4150) * 3.0);
        e_4156 = ((((y_4152 * 128) as f64) + x1_4151) * 3.0);
        r_4157 = c_4153.get(0);
        g_4158 = c_4153.get(1);
        b_4159 = c_4153.get(2);
        if (a_4154 >= 1) {
            'l1: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, r_4157);;
                l_g_fb_5.setf((i_4155 + 1.0), g_4158);;
                l_g_fb_5.setf((i_4155 + 2.0), b_4159);;
                i_4155 = (i_4155 + 3.0);;
            }
        } else {
            'l2: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, (((l_g_fb_5.getif(i_4155) as f64) + ((r_4157 - (l_g_fb_5.getif(i_4155) as f64)) * (a_4154 as f64))) + 0.5));;
                l_g_fb_5.setf((i_4155 + 1.0), (((l_g_fb_5.getif((i_4155 + 1.0)) as f64) + ((g_4158 - (l_g_fb_5.getif((i_4155 + 1.0)) as f64)) * (a_4154 as f64))) + 0.5));;
                l_g_fb_5.setf((i_4155 + 2.0), (((l_g_fb_5.getif((i_4155 + 2.0)) as f64) + ((b_4159 - (l_g_fb_5.getif((i_4155 + 2.0)) as f64)) * (a_4154 as f64))) + 0.5));;
                i_4155 = (i_4155 + 3.0);;
            }
        }
    }

    fn f_hsh_622_1(&self, n_4187: i64) -> f64 {
        let mut n_2_7817: f64 = f64::NAN;
        n_2_7817 = (m::sin((((n_4187 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7817 - (i64f(m::floor(n_2_7817)) as f64));
    }

    fn f_span_616_2(&self, x0_4150: f64, x1_4151: f64, y_4152: i64, c_4153: [f64; 3], a_4154: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_4150 = x0_4150;
        let mut x1_4151 = x1_4151;
        let mut i_4155: f64 = f64::NAN;
        let mut e_4156: f64 = f64::NAN;
        let mut r_4157: f64 = f64::NAN;
        let mut g_4158: f64 = f64::NAN;
        let mut b_4159: f64 = f64::NAN;
        if (((y_4152 as f64) < self.g_clip_6.y0_.get()) || ((y_4152 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        if (x0_4150 < self.g_clip_6.x0_.get()) {
            x0_4150 = self.g_clip_6.x0_.get();;
        }
        if (x1_4151 > self.g_clip_6.x1_.get()) {
            x1_4151 = self.g_clip_6.x1_.get();;
        }
        i_4155 = ((((y_4152 * 128) as f64) + x0_4150) * 3.0);
        e_4156 = ((((y_4152 * 128) as f64) + x1_4151) * 3.0);
        r_4157 = c_4153[0];
        g_4158 = c_4153[1];
        b_4159 = c_4153[2];
        if (a_4154 >= 1.0) {
            'l1: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, r_4157);;
                l_g_fb_5.setf((i_4155 + 1.0), g_4158);;
                l_g_fb_5.setf((i_4155 + 2.0), b_4159);;
                i_4155 = (i_4155 + 3.0);;
            }
        } else {
            'l2: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, (((l_g_fb_5.getif(i_4155) as f64) + ((r_4157 - (l_g_fb_5.getif(i_4155) as f64)) * a_4154)) + 0.5));;
                l_g_fb_5.setf((i_4155 + 1.0), (((l_g_fb_5.getif((i_4155 + 1.0)) as f64) + ((g_4158 - (l_g_fb_5.getif((i_4155 + 1.0)) as f64)) * a_4154)) + 0.5));;
                l_g_fb_5.setf((i_4155 + 2.0), (((l_g_fb_5.getif((i_4155 + 2.0)) as f64) + ((b_4159 - (l_g_fb_5.getif((i_4155 + 2.0)) as f64)) * a_4154)) + 0.5));;
                i_4155 = (i_4155 + 3.0);;
            }
        }
    }

    fn f_px_617_0(&self, x_4160: f64, y_4161: f64, c_4162: [f64; 3], a_4163: f64) {
        let mut c_4162 = c_4162;
        let mut a_4163 = a_4163;
        let mut x_2_7809: i64 = 0;
        if a_4163.is_nan() {
            a_4163 = 1.0;;
        }
        if !(a_4163 > 0.0) {
            return;
        }
        x_2_7809 = ((i32f((x_4160 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_7809 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7809 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_2((x_2_7809 as f64), ((x_2_7809 + 1) as f64), ((i32f((y_4161 + 512.0)) | i32i(0)) - 512), c_4162, a_4163);
    }

    fn f_addpx_621(&self, x_4181: i64, y_4182: i64, c_4183: &Arr<f64>, a_4184: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4183 = c_4183.clone();
        let mut i_4185: i64 = 0;
        let mut v_4186: f64 = f64::NAN;
        let mut x_2_7813: i64 = 0;
        let mut y_2_7814: i64 = 0;
        let mut v_2_7815: f64 = f64::NAN;
        let mut v_3_7816: f64 = f64::NAN;
        x_2_7813 = ((i32i((x_4181 + 512)) | i32i(0)) - 512);;
        y_2_7814 = ((i32i((y_4182 + 512)) | i32i(0)) - 512);;
        if (((((x_2_7813 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7813 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7814 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7814 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4185 = (((y_2_7814 * 128) + x_2_7813) * 3);
        v_4186 = ((l_g_fb_5.geti(i_4185) as f64) + (c_4183.get(0) * a_4184));;
        l_g_fb_5.set(i_4185, (if (v_4186 > 255.0) { 255.0 } else { v_4186 }));;
        v_2_7815 = ((l_g_fb_5.geti((i_4185 + 1)) as f64) + (c_4183.get(1) * a_4184));;
        l_g_fb_5.set((i_4185 + 1), (if (v_2_7815 > 255.0) { 255.0 } else { v_2_7815 }));;
        v_3_7816 = ((l_g_fb_5.geti((i_4185 + 2)) as f64) + (c_4183.get(2) * a_4184));;
        l_g_fb_5.set((i_4185 + 2), (if (v_3_7816 > 255.0) { 255.0 } else { v_3_7816 }));;
    }

    fn f_pool_642(&self, cx_4346: i64, cy_4347: f64, r_4348: i64, col_4349: &Arr<f64>, a_4350: f64) {
        let mut x_4351: i64 = 0;
        let mut y_4352: i64 = 0;
        let mut d_4353: f64 = f64::NAN;
        let mut col_2_7861: Arr<f64> = <Arr<f64>>::u();
        if (a_4350 < 0.02) {
            return;
        }
        col_2_7861 = self.f_C_1(&col_4349);;
        y_4352 = i64f(m::floor((cy_4347 - (r_4348 as f64))));;
        'l1: while ((y_4352 as f64) <= (cy_4347 + (r_4348 as f64))) {
            x_4351 = (cx_4346 - r_4348);;
            'l2: while (x_4351 <= (cx_4346 + r_4348)) {
                d_4353 = (1.0 - (((((x_4351 - cx_4346) * (x_4351 - cx_4346)) as f64) + (((y_4352 as f64) - cy_4347) * ((y_4352 as f64) - cy_4347))) / ((r_4348 * r_4348) as f64)));;
                if (d_4353 > 0.0) {
                    self.f_addpx_621(x_4351, y_4352, &col_2_7861, ((a_4350 * d_4353) * d_4353));
                }
                x_4351 = x_4351 + 1;
            }
            y_4352 = y_4352 + 1;
        }
    }

    fn f_px_617_1(&self, x_4160: i64, y_4161: i64, c_4162: &Arr<f64>, a_4163: f64) {
        let mut c_4162 = c_4162.clone();
        let mut a_4163 = a_4163;
        let mut x_2_7809: i64 = 0;
        if a_4163.is_nan() {
            a_4163 = 1.0;;
        }
        if !(a_4163 > 0.0) {
            return;
        }
        x_2_7809 = ((i32i((x_4160 + 512)) | i32i(0)) - 512);;
        if (((x_2_7809 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7809 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_7809 as f64), ((x_2_7809 + 1) as f64), ((i32i((y_4161 + 512)) | i32i(0)) - 512), &c_4162, a_4163);
    }

    fn f_ell_638_0(&self, cx_4294: i64, cy_4295: f64, rx_4296: f64, ry_4297: f64, col_4298: &Arr<f64>, a_4299: f64) {
        let mut m_4300: f64 = f64::NAN;
        let mut x_4301: i64 = 0;
        let mut y_4302: i64 = 0;
        let mut x0_4303: i64 = 0;
        let mut x1_4304: i64 = 0;
        let mut y0_4305: i64 = 0;
        let mut y1_4306: i64 = 0;
        let mut u_4307: f64 = f64::NAN;
        let mut v_4308: f64 = f64::NAN;
        let mut d_4309: f64 = f64::NAN;
        let mut col_2_7839: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7840: f64 = f64::NAN;
        a_2_7840 = (if a_4299.is_nan() { 1.0 } else { a_4299 });;
        col_2_7839 = self.f_C_1(&col_4298);;
        m_4300 = m::min(rx_4296, ry_4297);
        x0_4303 = i64f(m::floor((((cx_4294 as f64) - rx_4296) - 1.0)));
        x1_4304 = i64f(m::ceil((((cx_4294 as f64) + rx_4296) + 1.0)));
        y0_4305 = i64f(m::floor(((cy_4295 - ry_4297) - 1.0)));
        y1_4306 = i64f(m::ceil(((cy_4295 + ry_4297) + 1.0)));
        y_4302 = y0_4305;;
        'l1: while (y_4302 <= y1_4306) {
            x_4301 = x0_4303;;
            'l2: while (x_4301 <= x1_4304) {
                u_4307 = ((((x_4301 as f64) + 0.5) - (cx_4294 as f64)) / rx_4296);
                v_4308 = ((((y_4302 as f64) + 0.5) - cy_4295) / ry_4297);
                d_4309 = (((1.0 - m::sqrt(((u_4307 * u_4307) + (v_4308 * v_4308)))) * m_4300) + 0.5);
                if (d_4309 > 0.0) {
                    self.f_px_617_1(x_4301, y_4302, &col_2_7839, (if (d_4309 >= 1.0) { a_2_7840 } else { (d_4309 * a_2_7840) }));
                }
                x_4301 = x_4301 + 1;
            }
            y_4302 = y_4302 + 1;
        }
    }

    fn f_ell_638_1(&self, cx_4294: i64, cy_4295: f64, rx_4296: i64, ry_4297: i64, col_4298: &Arr<f64>, a_4299: f64) {
        let mut m_4300: i64 = 0;
        let mut x_4301: i64 = 0;
        let mut y_4302: i64 = 0;
        let mut x0_4303: i64 = 0;
        let mut x1_4304: i64 = 0;
        let mut y0_4305: i64 = 0;
        let mut y1_4306: i64 = 0;
        let mut u_4307: f64 = f64::NAN;
        let mut v_4308: f64 = f64::NAN;
        let mut d_4309: f64 = f64::NAN;
        let mut col_2_7839: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7840: f64 = f64::NAN;
        a_2_7840 = (if a_4299.is_nan() { 1.0 } else { a_4299 });;
        col_2_7839 = self.f_C_1(&col_4298);;
        m_4300 = rx_4296.min(ry_4297);
        x0_4303 = ((cx_4294 - rx_4296) - 1);
        x1_4304 = ((cx_4294 + rx_4296) + 1);
        y0_4305 = i64f(m::floor(((cy_4295 - (ry_4297 as f64)) - 1.0)));
        y1_4306 = i64f(m::ceil(((cy_4295 + (ry_4297 as f64)) + 1.0)));
        y_4302 = y0_4305;;
        'l1: while (y_4302 <= y1_4306) {
            x_4301 = x0_4303;;
            'l2: while (x_4301 <= x1_4304) {
                u_4307 = ((((x_4301 as f64) + 0.5) - (cx_4294 as f64)) / (rx_4296 as f64));
                v_4308 = ((((y_4302 as f64) + 0.5) - cy_4295) / (ry_4297 as f64));
                d_4309 = (((1.0 - m::sqrt(((u_4307 * u_4307) + (v_4308 * v_4308)))) * (m_4300 as f64)) + 0.5);
                if (d_4309 > 0.0) {
                    self.f_px_617_1(x_4301, y_4302, &col_2_7839, (if (d_4309 >= 1.0) { a_2_7840 } else { (d_4309 * a_2_7840) }));
                }
                x_4301 = x_4301 + 1;
            }
            y_4302 = y_4302 + 1;
        }
    }

    fn f_ell_638_2(&self, cx_4294: f64, cy_4295: f64, rx_4296: f64, ry_4297: f64, col_4298: &Arr<f64>, a_4299: f64) {
        let mut m_4300: f64 = f64::NAN;
        let mut x_4301: i64 = 0;
        let mut y_4302: i64 = 0;
        let mut x0_4303: i64 = 0;
        let mut x1_4304: i64 = 0;
        let mut y0_4305: i64 = 0;
        let mut y1_4306: i64 = 0;
        let mut u_4307: f64 = f64::NAN;
        let mut v_4308: f64 = f64::NAN;
        let mut d_4309: f64 = f64::NAN;
        let mut col_2_7839: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7840: f64 = f64::NAN;
        a_2_7840 = (if a_4299.is_nan() { 1.0 } else { a_4299 });;
        col_2_7839 = self.f_C_1(&col_4298);;
        m_4300 = m::min(rx_4296, ry_4297);
        x0_4303 = i64f(m::floor(((cx_4294 - rx_4296) - 1.0)));
        x1_4304 = i64f(m::ceil(((cx_4294 + rx_4296) + 1.0)));
        y0_4305 = i64f(m::floor(((cy_4295 - ry_4297) - 1.0)));
        y1_4306 = i64f(m::ceil(((cy_4295 + ry_4297) + 1.0)));
        y_4302 = y0_4305;;
        'l1: while (y_4302 <= y1_4306) {
            x_4301 = x0_4303;;
            'l2: while (x_4301 <= x1_4304) {
                u_4307 = ((((x_4301 as f64) + 0.5) - cx_4294) / rx_4296);
                v_4308 = ((((y_4302 as f64) + 0.5) - cy_4295) / ry_4297);
                d_4309 = (((1.0 - m::sqrt(((u_4307 * u_4307) + (v_4308 * v_4308)))) * m_4300) + 0.5);
                if (d_4309 > 0.0) {
                    self.f_px_617_1(x_4301, y_4302, &col_2_7839, (if (d_4309 >= 1.0) { a_2_7840 } else { (d_4309 * a_2_7840) }));
                }
                x_4301 = x_4301 + 1;
            }
            y_4302 = y_4302 + 1;
        }
    }

    fn f_cloud_887(&self, cx_6144: f64, by_6145: i64, w_6146: f64, h_6147: f64, top_6148: &Arr<f64>, mid_6149: &Arr<f64>, bot_6150: &Arr<f64>) {
        let mut x_6151: i64 = 0;
        let mut x0_6152: i64 = 0;
        let mut x1_6153: i64 = 0;
        let mut u_6154: f64 = f64::NAN;
        let mut e_6155: f64 = f64::NAN;
        let mut p_6156: f64 = f64::NAN;
        let mut y0_6157: i64 = 0;
        let mut y1_6158: i64 = 0;
        let mut n_6159: i64 = 0;
        let mut a_6160: i64 = 0;
        let mut b_6161: i64 = 0;
        if ((w_6146 < 4.0) || (h_6147 < 1.5)) {
            return;
        }
        x0_6152 = i64f(m::floor((cx_6144 - (w_6146 / 2.0))));
        x1_6153 = i64f(m::ceil((cx_6144 + (w_6146 / 2.0))));
        x_6151 = x0_6152;;
        'l1: while (x_6151 < x1_6153) {
            'c1: {
                u_6154 = ((((x_6151 as f64) + 0.5) - (x0_6152 as f64)) / ((x1_6153 - x0_6152) as f64));
                e_6155 = m::sqrt((1.0 - m::pow(m::abs(((2.0 * u_6154) - 1.0)), 6.0)));
                p_6156 = (e_6155 * m::max(m::max(m::max(0.36, m::sqrt(m::max(0.0, (1.0 - m::sq(((u_6154 - 0.46) / 0.27)))))), (0.62 * m::sqrt(m::max(0.0, (1.0 - m::sq(((u_6154 - 0.76) / 0.2))))))), (0.5 * m::sqrt(m::max(0.0, (1.0 - m::sq(((u_6154 - 0.18) / 0.16))))))));
                y0_6157 = i64f(m::round(((by_6145 as f64) - (h_6147 * p_6156))));
                y1_6158 = i64f(m::round(((by_6145 as f64) + e_6155)));
                n_6159 = (y1_6158 - y0_6157);
                if (n_6159 < 1) {
                    break 'c1;
                }
                a_6160 = (y0_6157 + i64f(m::round(m::min(4.0, ((n_6159 as f64) * 0.4)))));
                b_6161 = (y1_6158 - i64f(m::round(m::min(3.0, ((n_6159 as f64) * 0.3)))));
                self.f_vl_620_0(x_6151, y0_6157, (a_6160 - y0_6157), &top_6148, f64::NAN);
                self.f_vl_620_0(x_6151, a_6160, (b_6161 - a_6160), &mid_6149, f64::NAN);
                self.f_vl_620_0(x_6151, b_6161, (y1_6158 - b_6161), &bot_6150, f64::NAN);
            }
            x_6151 = x_6151 + 1;
        }
    }

    fn f_rect_618_1(&self, x_4164: f64, y_4165: i64, w_4166: i64, h_4167: i64, c_4168: &Arr<f64>, a_4169: f64) {
        let mut c_4168 = c_4168.clone();
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_7810: i64 = 0;
        let mut y_2_7811: i64 = 0;
        let mut w_2_7812: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_7810 = ((i32f((x_4164 + 512.0)) | i32i(0)) - 512);;
        y_2_7811 = ((i32i((y_4165 + 512)) | i32i(0)) - 512);;
        w_2_7812 = w_4166;;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_0((x_2_7810 as f64), ((x_2_7810 + w_2_7812) as f64), (y_2_7811 + j_4170), &c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_vl_620_1(&self, x_4176: f64, y_4177: i64, h_4178: i64, c_4179: &Arr<f64>, a_4180: f64) {
        self.f_rect_618_1(x_4176, y_4177, 1, h_4178, &c_4179, a_4180);
    }

    fn f_band_888(&self, x0_6162: f64, y_6163: i64, w_6164: i64, h_6165: f64, c_6166: &Arr<f64>, a_6167: f64) {
        let mut x_6168: i64 = 0;
        let mut f_6169: f64 = f64::NAN;
        let mut n_6170: i64 = 0;
        x_6168 = 0;
        'l1: while (x_6168 < w_6164) {
            f_6169 = m::sin(((3.141592653589793 * ((x_6168 as f64) + 0.5)) / (w_6164 as f64)));
            n_6170 = 1.max(i64f(m::round((h_6165 * f_6169))));
            self.f_vl_620_1((x0_6162 + (x_6168 as f64)), ((y_6163 - (i32i(n_6170) >> (1 & 31))) + i64f(m::round((1.2 * m::sin((((x_6168 as f64) * 0.06) + (x0_6162 * 0.01))))))), n_6170, &c_6166, (a_6167 * m::min(1.0, (f_6169 * 1.7))));
            x_6168 = x_6168 + 1;
        }
    }

    fn f_lum_601(&self, c_3878: &Arr<f64>) -> f64 {
        return ((((c_3878.get(0) * 0.3) + (c_3878.get(1) * 0.59)) + (c_3878.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3879: &R<S11>, hw_3880: [f64; 3], sky_3881: &Arr<Arr<f64>>, tones_3882: &Arr<Arr<f64>>) {
        let mut c_3883: Ta<f64> = <Ta<f64>>::u();
        let mut i_3884: i64 = 0;
        let mut n_3885: i64 = 0;
        let mut u_3886: f64 = f64::NAN;
        let mut k_3887: i64 = 0;
        let mut a_3888: Arr<f64> = <Arr<f64>>::u();
        let mut b_3889: Arr<f64> = <Arr<f64>>::u();
        let mut s_3890: f64 = f64::NAN;
        let mut g_3891: f64 = f64::NAN;
        let mut u_2_7719: f64 = f64::NAN;
        let mut u_4_7721: f64 = f64::NAN;
        let mut n_2_7723: i64 = 0;
        let mut n_3_7724: i64 = 0;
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
                n_2_7723 = 0;;
                'l3: while (n_2_7723 < 3) {
                    c_3883.set(((i_3884 * 3) + n_2_7723), (((vg(&self.g_RAMP_3709.at(0).at(i_3884), n_2_7723) * hw_3880[0]) + (vg(&self.g_RAMP_3709.at(1).at(i_3884), n_2_7723) * hw_3880[1])) + (vg(&self.g_RAMP_3709.at(2).at(i_3884), n_2_7723) * hw_3880[2])));;
                    n_2_7723 = n_2_7723 + 1;
                }
                if sky_3881.clone().some() {
                    a_3888 = sky_3881.get(0);;
                    b_3889 = sky_3881.get((sky_3881.len() - 1));;
                    f_3879.q_.r().set(0, c_3883.get((i_3884 * 3)));;
                    f_3879.q_.r().set(1, c_3883.get(((i_3884 * 3) + 1)));;
                    f_3879.q_.r().set(2, c_3883.get(((i_3884 * 3) + 2)));;
                    u_2_7719 = ((i_3884 as f64) / 7.0);;
                    g_3891 = (self.f_lum_601(&f_3879.q_.get()) / ((self.f_lum_601(&a_3888) * (1.0 - u_2_7719)) + (self.f_lum_601(&b_3889) * u_2_7719)));;
                    n_3_7724 = 0;;
                    'l4: while (n_3_7724 < 3) {
                        s_3890 = m::min(255.0, (((a_3888.get(n_3_7724) * (1.0 - u_2_7719)) + (b_3889.get(n_3_7724) * u_2_7719)) * g_3891));;
                        { let t0 = ((i_3884 * 3) + n_3_7724); let t1 = c_3883.get(t0); let t2 = (t1 + ((s_3890 - c_3883.get(((i_3884 * 3) + n_3_7724))) * f_3879.tint_.get())); c_3883.set(t0, t2);  };
                        n_3_7724 = n_3_7724 + 1;
                    }
                }
            }
            i_3884 = i_3884 + 1;
        }
        'l5: while (i_3884 < 11) {
            u_4_7721 = vg(&([0.5, 0.85, 1.0]), (i_3884 - 8));;
            c_3883.set((i_3884 * 3), (c_3883.get(21) + ((255.0 - c_3883.get(21)) * u_4_7721)));;
            c_3883.set(((i_3884 * 3) + 1), (c_3883.get(22) + ((251.0 - c_3883.get(22)) * u_4_7721)));;
            c_3883.set(((i_3884 * 3) + 2), (c_3883.get(23) + (((240.0 + (14.0 * hw_3880[2])) - c_3883.get(23)) * u_4_7721)));;
            i_3884 = i_3884 + 1;
        }
    }

    fn f_boil_600(&self, f_3845: &R<S11>, hw_3846: [f64; 3]) {
        let mut m_3847: R<S26> = <R<S26>>::u();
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
        let mut q_2_7706: f64 = f64::NAN;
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
        hu_3875 = hw_3846[1];
        hd_3876 = (hw_3846[0] + hw_3846[2]);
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
                    q_2_7706 = (((j_3862 as f64) * s_3850) + (i_3861 as f64));;
                    a_3865 = ((A_3851.getf(q_2_7706) * (1.0 - u_3863)) * (1.0 - v_3864));;
                    b_3866 = ((A_3851.getf((q_2_7706 + 1.0)) * u_3863) * (1.0 - v_3864));;
                    c_3867 = ((A_3851.getf((q_2_7706 + s_3850)) * (1.0 - u_3863)) * v_3864);;
                    d_3868 = ((A_3851.getf(((q_2_7706 + s_3850) + 1.0)) * u_3863) * v_3864);;
                    e_3869 = (((a_3865 + b_3866) + c_3867) + d_3868);;
                    if (e_3869 < 0.05) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    m_3847.a_.r().setf(p_3857, (if (e_3869 > 0.72) { 1.0 } else { ((e_3869 - 0.05) * 1.49) }));;
                    m_3847.t_.r().setf(p_3857, (((((((H_3852.getf(q_2_7706) * a_3865) + (H_3852.getf((q_2_7706 + 1.0)) * b_3866)) + (H_3852.getf((q_2_7706 + s_3850)) * c_3867)) + (H_3852.getf(((q_2_7706 + s_3850) + 1.0)) * d_3868)) * hd_3876) + (((((U_3853.getf(q_2_7706) * a_3865) + (U_3853.getf((q_2_7706 + 1.0)) * b_3866)) + (U_3853.getf((q_2_7706 + s_3850)) * c_3867)) + (U_3853.getf(((q_2_7706 + s_3850) + 1.0)) * d_3868)) * hu_3875)) / e_3869));;
                }
                x_3855 = x_3855 + 1;
            }
            y_3856 = (y_3856 + ((if tr(f_3845.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3845.row_.set(((r_3854 + 1.0) % 3.0));;
        f_3845.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3892: &R<S11>, x_3893: i64) -> f64 {
        return f_3892.ground_.get();
    }

    fn f_rain_604(&self, f_3894: &R<S11>, buf_3895: &Ta<u8>, bw_3896: f64, bh_3897: f64, X_3898: i64, mask_3899: &Arr<f64>) {
        let mut m_3900: R<S26> = <R<S26>>::u();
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

    fn f_put_606(&self, x_3948: i64, y_3949: f64, a_3950: f64, f_3917: &R<S11>) {
        if (f_3917.pn_.get() < 200.0) {
            f_3917.pp_.r().setif((f_3917.pn_.get() * 2.0), x_3948);;
            f_3917.pp_.r().setf(((f_3917.pn_.get() * 2.0) + 1.0), y_3949);;
            { let t0 = f_3917.pa_.get(); let t2 = {  let t1 = f_3917.pn_.get(); let n_ = t1 + 1.0; f_3917.pn_.set(n_); t1 }; let t3 = a_3950; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3917: &R<S11>, X_3918: i64, bw_3919: f64, bh_3920: f64, mask_3921: &Arr<f64>) {
        let mut m_3922: R<S26> = <R<S26>>::u();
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
        let mut lean_2_7742: f64 = f64::NAN;
        let mut run_2_7743: i64 = 0;
        let mut x_3_7745: i64 = 0;
        let mut k_3_7747: i64 = 0;
        let mut k_4_7748: f64 = f64::NAN;
        let mut k_5_7749: i64 = 0;
        let mut k_6_7750: i64 = 0;
        let mut k_7_7751: i64 = 0;
        let mut y0_3_7753: f64 = f64::NAN;
        let mut g_3_7755: f64 = f64::NAN;
        let mut n_3_7757: f64 = f64::NAN;
        let mut y_3_7760: f64 = f64::NAN;
        let mut y_4_7761: i64 = 0;
        let mut v_3_7763: f64 = f64::NAN;
        let mut v_4_7764: f64 = f64::NAN;
        let mut xx_2_7765: f64 = f64::NAN;
        let mut d_2_7766: i64 = 0;
        let mut i_3_7768: i64 = 0;
        let mut bn_3_7770: i64 = 0;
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
        x_3_7745 = best_3942;;
        k_3_7747 = (x_3_7745 - X_3918);;
        y0_3_7753 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3_7747) as f64));;
        g_3_7755 = self.f_gnd_603_0(&f_3917, x_3_7745);;
        f_3917.bx_.set((x_3_7745 as f64));;
        f_3917.by_.set(y0_3_7753);;
        n_3_7757 = (g_3_7755 - y0_3_7753);;
        lean_2_7742 = ((self.f_R_607(sd_3923, &r_3934) - 0.5) * 0.7);;
        v_3_7763 = 0.0;;
        run_2_7743 = 0;;
        xx_3944 = (x_3_7745 as f64);;
        d_3931 = (if (self.f_R_607(sd_3923, &r_3934) < 0.5) { (-1) } else { 1 });;
        y_3_7760 = (y0_3_7753 - 3.0);;
        'l3: while (y_3_7760 < g_3_7755) {
            if ({ let o_ = run_2_7743; run_2_7743 = o_ - 1; o_ } <= 0) {
                d_3931 = (if (m::abs((xx_3944 - (x_3_7745 as f64))) > (3.0 + (n_3_7757 * 0.2))) { (if (xx_3944 > (x_3_7745 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3923, &r_3934) < 0.72) { (-d_3931) } else { d_3931 }) });;
                k_4_7748 = self.f_R_607(sd_3923, &r_3934);;
                v_3_7763 = (((d_3931 as f64) * (if (k_4_7748 < 0.3) { 0.2 } else { (if (k_4_7748 < 0.65) { 0.5 } else { (if (k_4_7748 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_7742);;
                run_2_7743 = (if ((v_3_7763 * v_3_7763) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 3.6)))) });;
            }
            i_3924 = i64f(m::round(xx_3944));;
            xx_3944 = self.f_cl_590_3((xx_3944 + v_3_7763), (f_3917.x0_.get() + 1.0), (f_3917.x1_.get() - 2.0));;
            k_5_7749 = i64f(m::round(xx_3944));;
            self.f_put_606(i_3924, y_3_7760, (if (y_3_7760 < y0_3_7753) { (0.35 + (0.2 * ((y_3_7760 - y0_3_7753) + 3.0))) } else { 1.0 }), &f_3917);
            if ((k_5_7749 - i_3924).abs() > 1) {
                bn_3935 = (i_3924 + (if (k_5_7749 > i_3924) { 1 } else { (-1) }));;
                'l4: while (bn_3935 != k_5_7749) {
                    self.f_put_606(bn_3935, y_3_7760, (if (y_3_7760 < y0_3_7753) { 0.4 } else { 1.0 }), &f_3917);
                    bn_3935 = (bn_3935 + (if (k_5_7749 > i_3924) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3940.push([(i_3924 as f64), y_3_7760, v_3_7763]);
            y_3_7760 = y_3_7760 + 1.0;
        }
        bn_3_7770 = (if (n_3_7757 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 2.99)))) });;
        i_3_7768 = 0;;
        'l5: while (i_3_7768 < bn_3_7770) {
            'c5: {
                k_6_7750 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_7768 as f64) + (self.f_R_607(sd_3923, &r_3934) * 0.8))) / (bn_3_7770 as f64))) * n_3_7757))));;
                if (k_6_7750 >= (S_3940.len() - 2)) {
                    break 'c5;
                }
                bx_3936 = S_3940.at(k_6_7750)[0];;
                by_3937 = S_3940.at(k_6_7750)[1];;
                d_2_7766 = (if ((i_3_7768 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3923, 3) < 0.5) {
                    d_2_7766 = (-d_2_7766);;
                }
                len_3938 = m::min(((g_3_7755 - 1.0) - by_3937), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3923, &r_3934))) * n_3_7757)))) as f64));;
                v_4_7764 = ((d_2_7766 as f64) * (0.8 + (self.f_R_607(sd_3923, &r_3934) * 0.7)));;
                xx_2_7765 = (bx_3936 + (d_2_7766 as f64));;
                y_4_7761 = 1;;
                'l6: while ((y_4_7761 as f64) <= len_3938) {
                    self.f_put_606(i64f(m::round(xx_2_7765)), (by_3937 + (y_4_7761 as f64)), (0.72 - ((0.5 * (y_4_7761 as f64)) / len_3938)), &f_3917);
                    k_7_7751 = i64f(m::round(xx_2_7765));;
                    xx_2_7765 = (xx_2_7765 + (v_4_7764 * (0.45 + (1.0 * self.f_R_607(sd_3923, &r_3934)))));;
                    if ((((i64f(m::round(xx_2_7765)) - k_7_7751)).abs() > 1) && ((y_4_7761 as f64) < len_3938)) {
                        self.f_put_606((k_7_7751 + d_2_7766), (by_3937 + (y_4_7761 as f64)), (0.66 - ((0.5 * (y_4_7761 as f64)) / len_3938)), &f_3917);
                    }
                    y_4_7761 = y_4_7761 + 1;
                }
            }
            i_3_7768 = i_3_7768 + 1;
        }
    }

    fn f_dot_609(&self, x_3971: i64, y_3972: i64, r_3973: f64, g_3974: f64, bl_3975: f64, a_3976: f64, f_3951: &R<S11>, bh_3954: f64, mask_3957: &Arr<f64>, bw_3953: f64, buf_3952: &Ta<u8>) {
        let mut j_6472: f64 = f64::NAN;
        if ((((((x_3971 as f64) < f_3951.x0_.get()) || ((x_3971 as f64) >= f_3951.x1_.get())) || ((y_3972 as f64) < f_3951.y0_.get())) || ((y_3972 as f64) >= bh_3954)) || (mask_3957.clone().some() && !tr(mask_3957.getf((((y_3972 as f64) * bw_3953) + (x_3971 as f64)))))) {
            return;
        }
        j_6472 = ((((y_3972 as f64) * bw_3953) + (x_3971 as f64)) * 3.0);;
        { let t0 = j_6472; let t1 = buf_3952.getif(t0); let t2 = ((t1 as f64) + ((r_3973 - (buf_3952.getif(j_6472) as f64)) * a_3976)); buf_3952.setf(t0, t2);  };
        { let t3 = (j_6472 + 1.0); let t4 = buf_3952.getif(t3); let t5 = ((t4 as f64) + ((g_3974 - (buf_3952.getif((j_6472 + 1.0)) as f64)) * a_3976)); buf_3952.setf(t3, t5);  };
        { let t6 = (j_6472 + 2.0); let t7 = buf_3952.getif(t6); let t8 = ((t7 as f64) + ((bl_3975 - (buf_3952.getif((j_6472 + 2.0)) as f64)) * a_3976)); buf_3952.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3951: &R<S11>, buf_3952: &Ta<u8>, bw_3953: f64, bh_3954: f64, X_3955: i64, hw_3956: [f64; 3], mask_3957: &Arr<f64>) {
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
        let mut q_2_7778: f64 = f64::NAN;
        b_3964 = f_3951.bolt_.get();
        core_3965 = m::min(1.0, (b_3964 * 1.25));
        hr_3966 = (210.0 + (45.0 * hw_3956[1]));
        hg_3967 = 200;
        hb_3968 = (255.0 - (40.0 * hw_3956[1]));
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
                    q_2_7778 = self.f_cl_590_0(((b_3964 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3959, y_3960, (hr_3966 + ((255.0 - hr_3966) * q_2_7778)), ((hg_3967 as f64) + (((254 - hg_3967) as f64) * q_2_7778)), (hb_3968 + ((246.0 - hb_3968) * q_2_7778)), (core_3965 * a_3961), &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                }
                i_3958 = i_3958 + 1;
            }
            k_3963 = k_3963 + 1;
        }
    }

    fn f_draw_610(&self, f_3977: &R<S11>, buf_3978: &Ta<u8>, bw_3979: f64, bh_3980: f64, hw_3981: [f64; 3], sky_3982: &Arr<Arr<f64>>, tones_3983: &Arr<Arr<f64>>, mask_3984: &Arr<f64>) {
        let mut m_3985: R<S26> = <R<S26>>::u();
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
        let mut E_4008: R<S27> = <R<S27>>::u();
        let mut L_4009: f64 = f64::NAN;
        let mut M_4010: f64 = f64::NAN;
        let mut R_4011: f64 = f64::NAN;
        let mut lv_4012: f64 = f64::NAN;
        let mut hz_4013: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_7780: f64 = f64::NAN;
        let mut R_2_7781: f64 = f64::NAN;
        let mut x_3_7784: f64 = f64::NAN;
        let mut x_4_7785: f64 = f64::NAN;
        let mut v_3_7787: f64 = f64::NAN;
        let mut v_4_7788: f64 = f64::NAN;
        let mut v_5_7789: f64 = f64::NAN;
        let mut v_6_7790: f64 = f64::NAN;
        let mut v_7_7791: f64 = f64::NAN;
        let mut v_8_7792: f64 = f64::NAN;
        let mut y_3_7794: f64 = f64::NAN;
        let mut y_4_7795: f64 = f64::NAN;
        let mut E_2_7797: R<S27> = <R<S27>>::u();
        let mut q_2_7798: f64 = f64::NAN;
        let mut p_3_7800: f64 = f64::NAN;
        let mut j_3_7803: f64 = f64::NAN;
        let mut i_3_7807: f64 = f64::NAN;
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
        self.f_ramp_602(&f_3977, hw_3981, &sky_3982, &tones_3983);
        self.f_boil_600(&f_3977, hw_3981);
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
            R_2_7781 = ((10.0 * m_3985.sy_.get()) + 1.5);;
            y_3992 = 0;;
            'l2: while ((y_3992 as f64) < h_3988) {
                v_3_7787 = ((((y_3992 as f64) + Y_3990) - f_3977.fy_.get()) / R_2_7781);;
                if (v_3_7787 > 0.0) {
                    v_3_7787 = (v_3_7787 * 1.15);;
                }
                m_3985.gy_.r().set(y_3992, m::exp(((-v_3_7787) * v_3_7787)));;
                y_3992 = y_3992 + 1;
            }
        } else {
            F_4005 = 0.0;;
        }
        xa_4003 = m::max((-L_4009), (f_3977.x0_.get() - (X_3989 as f64)));;
        xb_4004 = m::min((w_3987 + M_4010), (f_3977.x1_.get() - (X_3989 as f64)));;
        y_3_7794 = m::max(0.0, (f_3977.y0_.get() - Y_3990));;
        'l3: while (((y_3_7794 < h_3988) && ((y_3_7794 + Y_3990) < f_3977.y1_.get())) && ((y_3_7794 + Y_3990) < bh_3980)) {
            H_4002 = (if hz_4013.clone().some() { (f_3977.haze_.get() * self.f_cl_590_0(((y_3_7794 - (20.0 * m_3985.sy_.get())) / (14.0 * m_3985.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_7784 = xa_4003;;
            'l4: while (x_3_7784 < xb_4004) {
                'c4: {
                    e_2_7780 = 0.0;;
                    if ((x_3_7784 < 0.0) || (x_3_7784 >= w_3987)) {
                        E_4008 = m_3985.en_.r().get((if (x_3_7784 < 0.0) { 0 } else { 1 }));;
                        q_4000 = (if (x_3_7784 < 0.0) { (((y_3_7794 * L_4009) - 1.0) - x_3_7784) } else { (((y_3_7794 * M_4010) + x_3_7784) - w_3987) });;
                        if (E_4008.k_.r().getf(q_4000) == 0.0) {
                            break 'c4;
                        }
                        p_3993 = (E_4008.p_.r().getif(q_4000) as f64);;
                        a_3994 = (m_3985.a_.r().getf(p_3993) * E_4008.k_.r().getf(q_4000));;
                        e_2_7780 = E_4008.m_.r().getf((if (x_3_7784 < 0.0) { (-1.0 - x_3_7784) } else { (x_3_7784 - w_3987) }));;
                    } else {
                        p_3993 = ((y_3_7794 * w_3987) + x_3_7784);;
                        a_3994 = m_3985.a_.r().getf(p_3993);;
                        if (Z_4007 > 0.0) {
                            a_3994 = (a_3994 * (1.0 - (Z_4007 * m_3985.F_.r().getf(p_3993))));;
                            if (x_3_7784 < 3.0) {
                                p_3993 = (p_3993 + (3.0 - x_3_7784));;
                            } else {
                                if (x_3_7784 > (w_3987 - 4.0)) {
                                    p_3993 = (p_3993 - ((x_3_7784 - w_3987) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3994 == 0.0) {
                        break 'c4;
                    }
                    j_3998 = ((((y_3_7794 + Y_3990) * bw_3979) + x_3_7784) + (X_3989 as f64));;
                    if (mask_3984.clone().some() && !tr(mask_3984.getf(j_3998))) {
                        break 'c4;
                    }
                    v_4_7788 = (m_3985.t_.r().getf(p_3993) * 7.4);;
                    if (e_2_7780 != 0.0) {
                        v_4_7788 = (v_4_7788 + ((E_4008.v_.r().getf(q_4000) - v_4_7788) * e_2_7780));;
                    }
                    g_3996 = 0.0;;
                    if (F_4005 > 0.0) {
                        g_3996 = (m_3985.gx_.r().getf((x_3_7784 + 50.0)) * m_3985.gy_.r().getf(y_3_7794));;
                        v_4_7788 = (v_4_7788 + ((F_4005 * ((g_3996 * (2.1 + (0.5 * v_4_7788))) + 0.45)) * (if tr(lv_4012) { 0.55 } else { 1.0 })));;
                        g_3996 = (g_3996 * (F_4005 * 0.35));;
                    }
                    if tr(lv_4012) {
                        if (a_3994 < 0.5) {
                            break 'c4;
                        }
                        a_3994 = 1.0;;
                        v_5_7789 = ((((i64f(m::floor(((v_4_7788 / 8.0) * lv_4012))) as f64) + 0.5) / lv_4012) * 7.99);;
                        if ((v_5_7789 > 7.99) && (F_4005 == 0.0)) {
                            v_5_7789 = 7.99;;
                        }
                        k_3999 = (v_5_7789 - ((i32f(v_5_7789) | i32i(0)) as f64));;
                        i_3997 = (i32f(v_5_7789) | i32i(0));;
                    } else {
                        i_3997 = (i32f(v_4_7788) | i32i(0));;
                        v_4_7788 = (v_4_7788 - (i_3997 as f64));;
                        k_3999 = (if (i_3997 > 6) { v_4_7788 } else { (if (v_4_7788 > 0.68) { ((v_4_7788 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_7790 = (c_3986.getf(q_4000) + ((c_3986.getf((q_4000 + 3.0)) - c_3986.getf(q_4000)) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_6_7790 = (v_6_7790 + ((hz_4013.get(0) - v_6_7790) * n_4001));;
                    }
                    { let t0 = j_3998; let t1 = buf_3978.getif(t0); let t2 = ((t1 as f64) + ((v_6_7790 - (buf_3978.getif(j_3998) as f64)) * a_3994)); buf_3978.setf(t0, t2);  };
                    v_7_7791 = (c_3986.getf((q_4000 + 1.0)) + ((c_3986.getf((q_4000 + 4.0)) - c_3986.getf((q_4000 + 1.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_7_7791 = (v_7_7791 + ((hz_4013.get(1) - v_7_7791) * n_4001));;
                    }
                    { let t3 = (j_3998 + 1.0); let t4 = buf_3978.getif(t3); let t5 = ((t4 as f64) + ((v_7_7791 - (buf_3978.getif((j_3998 + 1.0)) as f64)) * a_3994)); buf_3978.setf(t3, t5);  };
                    v_8_7792 = (c_3986.getf((q_4000 + 2.0)) + ((c_3986.getf((q_4000 + 5.0)) - c_3986.getf((q_4000 + 2.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_8_7792 = (v_8_7792 + ((hz_4013.get(2) - v_8_7792) * n_4001));;
                    }
                    { let t6 = (j_3998 + 2.0); let t7 = buf_3978.getif(t6); let t8 = ((t7 as f64) + ((v_8_7792 - (buf_3978.getif((j_3998 + 2.0)) as f64)) * a_3994)); buf_3978.setf(t6, t8);  };
                }
                x_3_7784 = x_3_7784 + 1.0;
            }
            y_3_7794 = y_3_7794 + 1.0;
        }
        if ((m_3985.c_.get() == 2.0) && (Y_3990 > f_3977.y0_.get())) {
            y_4_7795 = f_3977.y0_.get();;
            'l5: while (y_4_7795 < Y_3990) {
                x_4_7785 = f_3977.x0_.get();;
                'l6: while (x_4_7785 < f_3977.x1_.get()) {
                    'c6: {
                        p_3_7800 = (x_4_7785 - (X_3989 as f64));;
                        if ((p_3_7800 < (-L_4009)) || (p_3_7800 >= (w_3987 + M_4010))) {
                            break 'c6;
                        }
                        if ((p_3_7800 < 0.0) || (p_3_7800 >= w_3987)) {
                            E_2_7797 = m_3985.en_.r().get((if (p_3_7800 < 0.0) { 0 } else { 1 }));;
                            q_2_7798 = (if (p_3_7800 < 0.0) { (-1.0 - p_3_7800) } else { (p_3_7800 - w_3987) });;
                            if ((E_2_7797.k_.r().getf(q_2_7798) * m_3985.a_.r().get(E_2_7797.p_.r().getif(q_2_7798))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3985.a_.r().getf(p_3_7800) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_7803 = (((y_4_7795 * bw_3979) + x_4_7785) * 3.0);;
                        if (mask_3984.clone().some() && !tr(mask_3984.getf((j_3_7803 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_7807 = (((Y_3990 * bw_3979) + x_4_7785) * 3.0);;
                        buf_3978.setif(j_3_7803, buf_3978.getif(i_3_7807));;
                        buf_3978.setif((j_3_7803 + 1.0), buf_3978.getif((i_3_7807 + 1.0)));;
                        buf_3978.setif((j_3_7803 + 2.0), buf_3978.getif((i_3_7807 + 2.0)));;
                    }
                    x_4_7785 = x_4_7785 + 1.0;
                }
                y_4_7795 = y_4_7795 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3711.getf(f_3977.bs_.get())) && (f_3977.ub_.get() < 0.3)) && !same(f_3977.bid_.get(), f_3977.nb_.get())) {
            self.f_forge_605(&f_3977, X_3989, bw_3979, bh_3980, &mask_3984);
        }
        if (f_3977.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, hw_3981, &mask_3984);
        }
    }

    fn f_hl_619_1(&self, x_4171: f64, y_4172: i64, w_4173: i64, c_4174: &Arr<f64>, a_4175: f64) {
        self.f_rect_618_1(x_4171, y_4172, w_4173, 1, &c_4174, a_4175);
    }

    fn f_rect_618_2(&self, x_4164: i64, y_4165: i64, w_4166: f64, h_4167: i64, c_4168: &Arr<f64>, a_4169: f64) {
        let mut c_4168 = c_4168.clone();
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_7810: i64 = 0;
        let mut y_2_7811: i64 = 0;
        let mut w_2_7812: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_7810 = ((i32i((x_4164 + 512)) | i32i(0)) - 512);;
        y_2_7811 = ((i32i((y_4165 + 512)) | i32i(0)) - 512);;
        w_2_7812 = i64f(m::ceil(w_4166));;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_0((x_2_7810 as f64), ((x_2_7810 + w_2_7812) as f64), (y_2_7811 + j_4170), &c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_hl_619_2(&self, x_4171: i64, y_4172: i64, w_4173: f64, c_4174: &Arr<f64>, a_4175: f64) {
        self.f_rect_618_2(x_4171, y_4172, w_4173, 1, &c_4174, a_4175);
    }

    fn f_rect_618_3(&self, x_4164: f64, y_4165: i64, w_4166: f64, h_4167: i64, c_4168: [f64; 3], a_4169: f64) {
        let mut c_4168 = c_4168;
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_7810: i64 = 0;
        let mut y_2_7811: i64 = 0;
        let mut w_2_7812: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_7810 = ((i32f((x_4164 + 512.0)) | i32i(0)) - 512);;
        y_2_7811 = ((i32i((y_4165 + 512)) | i32i(0)) - 512);;
        w_2_7812 = i64f(m::ceil(w_4166));;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_2((x_2_7810 as f64), ((x_2_7810 + w_2_7812) as f64), (y_2_7811 + j_4170), c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_hl_619_3(&self, x_4171: f64, y_4172: i64, w_4173: f64, c_4174: [f64; 3], a_4175: f64) {
        self.f_rect_618_3(x_4171, y_4172, w_4173, 1, c_4174, a_4175);
    }

    fn f_px_617_2(&self, x_4160: i64, y_4161: i64, c_4162: [f64; 3], a_4163: f64) {
        let mut c_4162 = c_4162;
        let mut a_4163 = a_4163;
        let mut x_2_7809: i64 = 0;
        if a_4163.is_nan() {
            a_4163 = 1.0;;
        }
        if !(a_4163 > 0.0) {
            return;
        }
        x_2_7809 = ((i32i((x_4160 + 512)) | i32i(0)) - 512);;
        if (((x_2_7809 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7809 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_2((x_2_7809 as f64), ((x_2_7809 + 1) as f64), ((i32i((y_4161 + 512)) | i32i(0)) - 512), c_4162, a_4163);
    }

    fn f_rect_618_4(&self, x_4164: i64, y_4165: i64, w_4166: i64, h_4167: i64, c_4168: [f64; 3], a_4169: f64) {
        let mut c_4168 = c_4168;
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_7810: i64 = 0;
        let mut y_2_7811: i64 = 0;
        let mut w_2_7812: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_7810 = ((i32i((x_4164 + 512)) | i32i(0)) - 512);;
        y_2_7811 = ((i32i((y_4165 + 512)) | i32i(0)) - 512);;
        w_2_7812 = w_4166;;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_2((x_2_7810 as f64), ((x_2_7810 + w_2_7812) as f64), (y_2_7811 + j_4170), c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_hl_619_4(&self, x_4171: i64, y_4172: i64, w_4173: i64, c_4174: [f64; 3], a_4175: f64) {
        self.f_rect_618_4(x_4171, y_4172, w_4173, 1, c_4174, a_4175);
    }

    fn f_vl_620_2(&self, x_4176: i64, y_4177: i64, h_4178: i64, c_4179: [f64; 3], a_4180: f64) {
        self.f_rect_618_4(x_4176, y_4177, 1, h_4178, c_4179, a_4180);
    }

    fn f_lerp_3_1(&self, a_324: i64, b_325: f64, t_326: f64) -> f64 {
        return ((a_324 as f64) + ((b_325 - (a_324 as f64)) * t_326));
    }

    fn f_px_617_3(&self, x_4160: f64, y_4161: f64, c_4162: &Arr<f64>, a_4163: f64) {
        let mut c_4162 = c_4162.clone();
        let mut a_4163 = a_4163;
        let mut x_2_7809: i64 = 0;
        if a_4163.is_nan() {
            a_4163 = 1.0;;
        }
        if !(a_4163 > 0.0) {
            return;
        }
        x_2_7809 = ((i32f((x_4160 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_7809 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7809 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_7809 as f64), ((x_2_7809 + 1) as f64), ((i32f((y_4161 + 512.0)) | i32i(0)) - 512), &c_4162, a_4163);
    }

    fn f_line_623(&self, x0_4188: f64, y0_4189: f64, x1_4190: f64, y1_4191: f64, c_4192: &Arr<f64>, a_4193: f64) {
        let mut c_4192 = c_4192.clone();
        let mut n_4194: i64 = 0;
        let mut i_4195: i64 = 0;
        let mut x0_2_7818: i64 = 0;
        let mut y0_2_7819: i64 = 0;
        let mut x1_2_7820: i64 = 0;
        let mut y1_2_7821: i64 = 0;
        x0_2_7818 = i64f(m::round(x0_4188));;
        y0_2_7819 = i64f(m::round(y0_4189));;
        x1_2_7820 = i64f(m::round(x1_4190));;
        y1_2_7821 = i64f(m::round(y1_4191));;
        n_4194 = (((x1_2_7820 - x0_2_7818).abs()).max((y1_2_7821 - y0_2_7819).abs())).max(1);
        i_4195 = 0;;
        'l1: while (i_4195 <= n_4194) {
            self.f_px_617_3((((x0_2_7818 as f64) + ((((x1_2_7820 - x0_2_7818) * i_4195) as f64) / (n_4194 as f64))) + 0.5), (((y0_2_7819 as f64) + ((((y1_2_7821 - y0_2_7819) * i_4195) as f64) / (n_4194 as f64))) + 0.5), &c_4192, a_4193);
            i_4195 = i_4195 + 1;
        }
    }

    fn f_rect_618_5(&self, x_4164: f64, y_4165: f64, w_4166: i64, h_4167: i64, c_4168: [f64; 3], a_4169: f64) {
        let mut c_4168 = c_4168;
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_7810: i64 = 0;
        let mut y_2_7811: i64 = 0;
        let mut w_2_7812: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_7810 = ((i32f((x_4164 + 512.0)) | i32i(0)) - 512);;
        y_2_7811 = ((i32f((y_4165 + 512.0)) | i32i(0)) - 512);;
        w_2_7812 = w_4166;;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_2((x_2_7810 as f64), ((x_2_7810 + w_2_7812) as f64), (y_2_7811 + j_4170), c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_vl_620_3(&self, x_4176: f64, y_4177: f64, h_4178: i64, c_4179: [f64; 3], a_4180: f64) {
        self.f_rect_618_5(x_4176, y_4177, 1, h_4178, c_4179, a_4180);
    }

    fn f_rect_618_6(&self, x_4164: f64, y_4165: f64, w_4166: i64, h_4167: i64, c_4168: &Arr<f64>, a_4169: f64) {
        let mut c_4168 = c_4168.clone();
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_7810: i64 = 0;
        let mut y_2_7811: i64 = 0;
        let mut w_2_7812: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_7810 = ((i32f((x_4164 + 512.0)) | i32i(0)) - 512);;
        y_2_7811 = ((i32f((y_4165 + 512.0)) | i32i(0)) - 512);;
        w_2_7812 = w_4166;;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_0((x_2_7810 as f64), ((x_2_7810 + w_2_7812) as f64), (y_2_7811 + j_4170), &c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_rect_618_7(&self, x_4164: i64, y_4165: f64, w_4166: i64, h_4167: i64, c_4168: &Arr<f64>, a_4169: f64) {
        let mut c_4168 = c_4168.clone();
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_7810: i64 = 0;
        let mut y_2_7811: i64 = 0;
        let mut w_2_7812: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_7810 = ((i32i((x_4164 + 512)) | i32i(0)) - 512);;
        y_2_7811 = ((i32f((y_4165 + 512.0)) | i32i(0)) - 512);;
        w_2_7812 = w_4166;;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_0((x_2_7810 as f64), ((x_2_7810 + w_2_7812) as f64), (y_2_7811 + j_4170), &c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_vl_620_4(&self, x_4176: i64, y_4177: f64, h_4178: i64, c_4179: &Arr<f64>, a_4180: f64) {
        self.f_rect_618_7(x_4176, y_4177, 1, h_4178, &c_4179, a_4180);
    }

    fn f_rect_618_8(&self, x_4164: i64, y_4165: f64, w_4166: i64, h_4167: i64, c_4168: [f64; 3], a_4169: f64) {
        let mut c_4168 = c_4168;
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_7810: i64 = 0;
        let mut y_2_7811: i64 = 0;
        let mut w_2_7812: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_7810 = ((i32i((x_4164 + 512)) | i32i(0)) - 512);;
        y_2_7811 = ((i32f((y_4165 + 512.0)) | i32i(0)) - 512);;
        w_2_7812 = w_4166;;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_2((x_2_7810 as f64), ((x_2_7810 + w_2_7812) as f64), (y_2_7811 + j_4170), c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_vl_620_5(&self, x_4176: i64, y_4177: f64, h_4178: i64, c_4179: [f64; 3], a_4180: f64) {
        self.f_rect_618_8(x_4176, y_4177, 1, h_4178, c_4179, a_4180);
    }

    fn f_unbox_629(&self, o_4225: [f64; 4]) {
        self.g_clip_6.x0_.set(o_4225[0]);;
        self.g_clip_6.y0_.set(o_4225[1]);;
        self.g_clip_6.x1_.set(o_4225[2]);;
        self.g_clip_6.y1_.set(o_4225[3]);;
    }

    fn f_outside_890(&self, S_6191: &R<S6>, V_6192: &R<S10>) {
        let mut L_6193: R<S15> = <R<S15>>::u();
        let mut w_6194: Arr<f64> = <Arr<f64>>::u();
        let mut T_6195: FnV<dyn Fn(&W, &Arr<f64>, &Arr<f64>, &Arr<f64>) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>, &Arr<f64>, &Arr<f64>) -> Arr<f64> + '_>>::u();
        let mut t_6196: f64 = f64::NAN;
        let mut x_6197: i64 = 0;
        let mut y_6198: i64 = 0;
        let mut i_6199: i64 = 0;
        let mut j_6200: i64 = 0;
        let mut a_6201: f64 = f64::NAN;
        let mut c_6202: Arr<f64> = <Arr<f64>>::u();
        let mut q_6203: Arr<f64> = <Arr<f64>>::u();
        let mut fo_6204: f64 = f64::NAN;
        let mut o_6205: [f64; 4] = <[f64; 4]>::u();
        let mut s1_6206: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6207: Arr<f64> = <Arr<f64>>::u();
        let mut s3_6208: Arr<f64> = <Arr<f64>>::u();
        let mut SX_6209: i64 = 0;
        let mut sy_6210: f64 = f64::NAN;
        let mut my_6211: f64 = f64::NAN;
        let mut top_6212: Arr<f64> = <Arr<f64>>::u();
        let mut bot_6213: Arr<f64> = <Arr<f64>>::u();
        let mut mid_6214: Arr<f64> = <Arr<f64>>::u();
        let mut sm_6215: Arr<f64> = <Arr<f64>>::u();
        let mut hz_6216: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6217: f64 = f64::NAN;
        let mut white_6218: Arr<f64> = <Arr<f64>>::u();
        let mut ln_6219: Arr<f64> = <Arr<f64>>::u();
        let mut hill_6220: Arr<f64> = <Arr<f64>>::u();
        let mut fx_6221: i64 = 0;
        let mut sw_6222: f64 = f64::NAN;
        let mut g1_6223: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6224: Arr<f64> = <Arr<f64>>::u();
        let mut D_6225: R<S19> = <R<S19>>::u();
        let mut hw_6226: Arr<f64> = <Arr<f64>>::u();
        let mut hr_6227: Arr<f64> = <Arr<f64>>::u();
        let mut hd_6228: Arr<f64> = <Arr<f64>>::u();
        let mut ex_6229: f64 = f64::NAN;
        let mut sl_6230: f64 = f64::NAN;
        let mut n_6231: f64 = f64::NAN;
        let mut y_2_8672: i64 = 0;
        let mut y_3_8673: i64 = 0;
        let mut y_4_8674: i64 = 0;
        let mut y_5_8675: i64 = 0;
        let mut y_6_8676: i64 = 0;
        let mut y_7_8677: i64 = 0;
        let mut y_8_8678: i64 = 0;
        let mut y_9_8679: f64 = f64::NAN;
        let mut y_10_8680: f64 = f64::NAN;
        let mut y_11_8681: f64 = f64::NAN;
        let mut y_12_8682: f64 = f64::NAN;
        let mut y_13_8683: f64 = f64::NAN;
        let mut y_14_8684: f64 = f64::NAN;
        let mut a_3_8686: f64 = f64::NAN;
        let mut a_4_8687: f64 = f64::NAN;
        let mut a_5_8688: f64 = f64::NAN;
        let mut a_6_8689: f64 = f64::NAN;
        let mut a_7_8690: f64 = f64::NAN;
        let mut a_8_8691: f64 = f64::NAN;
        let mut a_9_8692: f64 = f64::NAN;
        let mut a_10_8693: f64 = f64::NAN;
        let mut a_11_8694: f64 = f64::NAN;
        let mut a_12_8695: f64 = f64::NAN;
        let mut a_13_8696: f64 = f64::NAN;
        let mut i_3_8698: i64 = 0;
        let mut i_4_8699: i64 = 0;
        let mut i_5_8700: i64 = 0;
        let mut i_6_8701: i64 = 0;
        let mut i_7_8702: i64 = 0;
        let mut i_8_8703: Arr<f64> = <Arr<f64>>::u();
        let mut i_9_8704: i64 = 0;
        let mut i_10_8705: i64 = 0;
        let mut i_11_8706: i64 = 0;
        let mut i_12_8707: i64 = 0;
        let mut i_13_8708: i64 = 0;
        let mut i_14_8709: i64 = 0;
        let mut i_15_8710: i64 = 0;
        let mut i_16_8711: i64 = 0;
        let mut i_17_8712: i64 = 0;
        let mut i_18_8713: i64 = 0;
        let mut i_19_8714: i64 = 0;
        let mut i_20_8715: i64 = 0;
        let mut i_21_8716: i64 = 0;
        let mut i_22_8717: i64 = 0;
        let mut x_3_8719: i64 = 0;
        let mut x_4_8720: i64 = 0;
        let mut x_5_8721: i64 = 0;
        let mut x_6_8722: i64 = 0;
        let mut x_7_8723: f64 = f64::NAN;
        let mut x_8_8724: i64 = 0;
        let mut x_9_8725: i64 = 0;
        let mut x_10_8726: f64 = f64::NAN;
        let mut x_11_8727: f64 = f64::NAN;
        let mut x_12_8728: f64 = f64::NAN;
        let mut x_13_8729: f64 = f64::NAN;
        let mut x_14_8730: i64 = 0;
        let mut x_15_8731: i64 = 0;
        let mut x_16_8732: i64 = 0;
        let mut c_3_8735: f64 = f64::NAN;
        let mut c_4_8736: Arr<f64> = <Arr<f64>>::u();
        let mut c_5_8737: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_8739: i64 = 0;
        let mut q_4_8740: f64 = f64::NAN;
        let mut q_5_8741: i64 = 0;
        let mut q_6_8742: Arr<f64> = <Arr<f64>>::u();
        let mut q_7_8743: bool = false;
        let mut q_8_8744: f64 = f64::NAN;
        let mut q_9_8745: f64 = f64::NAN;
        let mut q_10_8746: f64 = f64::NAN;
        let mut q_11_8747: f64 = f64::NAN;
        let mut ln_2_8748: Arr<f64> = <Arr<f64>>::u();
        let mut hill_2_8749: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_8751: Arr<f64> = <Arr<f64>>::u();
        let mut j_4_8752: i64 = 0;
        let mut j_5_8753: i64 = 0;
        let mut j_6_8754: i64 = 0;
        L_6193 = S_6191.L_.get();
        w_6194 = V_6192.w_.get();
        T_6195 = V_6192.T_.get();
        t_6196 = S_6191.t_.get();
        fo_6204 = L_6193.d[1].get();
        o_6205 = self.f_box_628(84, 0, (128 - 84), 44);
        s1_6206 = V_6192.s1_.get();
        s2_6207 = V_6192.s2_.get();
        s3_6208 = V_6192.s3_.get();
        SX_6209 = 101;
        y_6198 = 0;;
        'l1: while (y_6198 < 38) {
            a_6201 = ((((i64f(m::floor(((y_6198 as f64) / 3.0))) * 3) as f64) + 1.5) / 36.0);;
            self.f_span_616_1(84.0, 128.0, y_6198, &(if (a_6201 < 0.5) { self.f_mix_615(&s1_6206, &s2_6207, (a_6201 * 2.0)) } else { self.f_mix_615(&s2_6207, &s3_6208, ((a_6201 * 2.0) - 1.0)) }), 1);
            y_6198 = y_6198 + 1;
        }
        a_3_8686 = (V_6192.nF_.get() * self.f_clamp_2_0((((w_6194.get(0) + (w_6194.get(1) * 0.7)) + w_6194.get(2)) + (w_6194.get(7) * 0.5)), 0, 1));;
        if (a_3_8686 > 0.02) {
            i_6199 = 0;;
            'l2: while (i_6199 < 13) {
                self.f_px_617_0((((84 + 1) as f64) + (self.f_hsh_622_0((((i_6199 as f64) * 7.3) + 2.0)) * 38.0)), (2.0 + (self.f_hsh_622_0((((i_6199 as f64) * 3.1) + 1.0)) * 26.0)), [220.0, 232.0, 255.0], (a_3_8686 * ((0.5 + (0.35 * self.f_hsh_622_1(i_6199))) + (0.12 * m::sin(((t_6196 * 0.8) + (i_6199 as f64)))))));
                i_6199 = i_6199 + 1;
            }
        }
        sy_6210 = ((31.0 - (45.0 * (1.0 - V_6192.nd_.get()))) + (14.0 * V_6192.nF_.get()));
        my_6211 = (15.0 + (26.0 * (1.0 - V_6192.nF_.get())));
        if (((V_6192.orb_.get() > 0.01) && (V_6192.nd_.get() > 0.02)) && (V_6192.nF_.get() < 0.98)) {
            self.f_pool_642(SX_6209, sy_6210, 17, &V_6192.sun_.get(), (((0.5 * V_6192.orb_.get()) * V_6192.nd_.get()) * (1.0 - V_6192.nF_.get())));
            self.f_ell_638_0(SX_6209, sy_6210, 4.5, 4.5, &self.f_mix_615(&V_6192.sun_.get(), &Arr::of(vec![255.0, 251.0, 224.0]), 0.65), V_6192.orb_.get());
        }
        if ((V_6192.orb_.get() > 0.01) && (V_6192.nF_.get() > 0.02)) {
            self.f_pool_642((SX_6209 + 1), my_6211, 12, &Arr::of(vec![96.0, 144.0, 224.0]), ((0.45 * V_6192.orb_.get()) * V_6192.nF_.get()));
            self.f_ell_638_1((SX_6209 + 1), my_6211, 4, 4, &Arr::of(vec![255.0, 248.0, 220.0]), V_6192.orb_.get());
            self.f_ell_638_2(((SX_6209 as f64) + 2.4), (my_6211 + 0.8), 1.2, 1.1, &Arr::of(vec![220.0, 216.0, 200.0]), (V_6192.orb_.get() * 0.8));
        }
        top_6212 = self.f_mix_615(&(T_6195.f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])), &(Arr::of(vec![108.0, 108.0, 136.0])), &(Arr::of(vec![164.0, 180.0, 224.0]))), &s1_6206, 0.12);
        bot_6213 = self.f_mix_615(&s2_6207, &(T_6195.f())(self, &(Arr::of(vec![144.0, 168.0, 208.0])), &(Arr::of(vec![255.0, 184.0, 120.0])), &(Arr::of(vec![40.0, 56.0, 108.0]))), 0.6);
        mid_6214 = self.f_mix_615(&top_6212, &bot_6213, 0.5);
        if (w_6194.get(1) > 0.02) {
            a_4_8687 = self.f_smooth01_150(w_6194.get(1), 0.0, 1.0);;
            self.f_cloud_887((66.0 + (((t_6196 * 1.5) + 34.0) % 82.0)), 18, (36.0 * a_4_8687), (11.0 * a_4_8687), &top_6212, &mid_6214, &bot_6213);
            self.f_band_888(((66.0 + (((t_6196 * 1.5) + 78.0) % 82.0)) - 11.0), 9, 24, (4.0 * a_4_8687), &self.f_mix_615(&top_6212, &mid_6214, 0.3), a_4_8687);
        }
        if (w_6194.get(2) > 0.02) {
            i_3_8698 = 0;;
            'l3: while (i_3_8698 < 3) {
                self.f_band_888((((((i_3_8698 * 47) as f64) + (t_6196 * 8.0)) % 110.0) + 44.0), (7 + (i_3_8698 * 8)), (30 - (i_3_8698 * 5)), 3.0, &self.f_mix_615(&top_6212, &bot_6213, (0.6 * V_6192.dkk_.get())), (0.8 * w_6194.get(2)));
                i_3_8698 = i_3_8698 + 1;
            }
        }
        if (w_6194.get(3) > 0.02) {
            i_4_8699 = 0;;
            'l4: while (i_4_8699 < 3) {
                self.f_band_888((((((i_4_8699 * 52) as f64) + (t_6196 * 0.9)) % 130.0) + 30.0), (8 + (i_4_8699 * 9)), 58, 4.0, &self.f_mix_615(&s2_6207, &(if ((i32i(i_4_8699) & i32i(1)) != 0) { s1_6206.clone() } else { s3_6208.clone() }), 0.6), (0.75 * w_6194.get(3)));
                i_4_8699 = i_4_8699 + 1;
            }
        }
        if (w_6194.get(5) > 0.02) {
            self.f_band_888((74.0 + ((t_6196 * 0.7) % 30.0)), 10, 60, 6.0, &self.f_mix_615(&s1_6206, &s2_6207, 0.3), (0.7 * w_6194.get(5)));
            self.f_band_888((66.0 - ((t_6196 * 0.5) % 20.0)), 21, 70, 4.0, &self.f_mix_615(&s1_6206, &s3_6208, 0.4), (0.6 * w_6194.get(5)));
        }
        if (w_6194.get(6) > 0.02) {
            x_6197 = 84;;
            'l5: while (x_6197 < 128) {
                self.f_vl_620_0(x_6197, 0, i64f(m::round(((15.0 + (2.4 * m::sin((((x_6197 as f64) * 0.11) + (t_6196 * 0.1))))) * self.f_smooth01_150(w_6194.get(6), 0.0, 1.0)))), &self.f_mix_615(&s1_6206, &Arr::of(vec![32.0, 48.0, 72.0]), 0.25), f64::NAN);
                x_6197 = x_6197 + 1;
            }
        }
        if (w_6194.get(7) > 0.02) {
            x_3_8719 = 84;;
            'l6: while (x_3_8719 < 128) {
                y_2_8672 = i64f(m::round((((8.0 + (((x_3_8719 - 84) as f64) * 0.33)) + (1.4 * m::sin(((x_3_8719 as f64) * 0.17)))) * self.f_smooth01_150(w_6194.get(7), 0.0, 1.0))));;
                self.f_vl_620_0(x_3_8719, 0, y_2_8672, &self.f_mix_615(&s1_6206, &Arr::of(vec![64.0, 80.0, 120.0]), 0.3), f64::NAN);
                self.f_vl_620_0(x_3_8719, (y_2_8672 - 3), 3, &self.f_mix_615(&s1_6206, &s3_6208, 0.3), f64::NAN);
                x_3_8719 = x_3_8719 + 1;
            }
        }
        if (w_6194.get(8) > 0.02) {
            x_4_8720 = 84;;
            'l7: while (x_4_8720 < 128) {
                self.f_vl_620_0(x_4_8720, 0, i64f(m::round(((12.0 * self.f_smooth01_150(w_6194.get(8), 0.0, 1.0)) + (1.5 * m::sin(((x_4_8720 as f64) * 0.08)))))), &self.f_mix_615(&s1_6206, &Arr::of(vec![80.0, 88.0, 104.0]), 0.22), f64::NAN);
                x_4_8720 = x_4_8720 + 1;
            }
            self.f_band_888((80.0 - ((t_6196 * 0.6) % 16.0)), 20, 66, 4.0, &self.f_mix_615(&s1_6206, &s3_6208, 0.35), (0.7 * w_6194.get(8)));
        }
        if tr(V_6192.sf_.r().on_.get()) {
            sm_6215 = Arr::<f64>::of(vec![]);
            i_5_8700 = 0;;
            'l8: while (i_5_8700 < 8192) {
                sm_6215.set(i_5_8700, ((if (((i_5_8700 % 128) >= 84) && (i_5_8700 < (44 * 128))) { 1 } else { 0 }) as f64));;
                i_5_8700 = i_5_8700 + 1;
            }
            if tr(V_6192.sf_.r().on_.get()) {
                self.f_draw_610(&V_6192.sf_.get(), &self.g_fb_5, 128.0, 64.0, V_6192.T3_.get(), &Arr::<Arr<f64>>::of(vec![s1_6206.clone(), s2_6207.clone(), s3_6208.clone()]), &<Arr<Arr<f64>>>::u(), &sm_6215);
            }
        }
        if (w_6194.get(11) > 0.02) {
            a_5_8688 = self.f_smooth01_150(w_6194.get(11), 0.0, 1.0);;
            c_6202 = self.f_mix_615(&s1_6206, &Arr::of(vec![16.0, 20.0, 40.0]), 0.3);;
            q_6203 = self.f_mix_615(&c_6202, &s2_6207, 0.55);;
            x_5_8721 = 84;;
            'l9: while (x_5_8721 < 128) {
                y_3_8673 = i64f(m::round((((((31.0 - (14.0 * m::pow((((x_5_8721 - 84) as f64) / 44.0), 1.7))) + (1.6 * m::sin(((x_5_8721 as f64) * 0.31)))) + m::sin(((x_5_8721 as f64) * 0.73))) + m::sin(((t_6196 * 0.3) + ((x_5_8721 as f64) * 0.1)))) * a_5_8688)));;
                self.f_vl_620_0(x_5_8721, 0, y_3_8673, &q_6203, f64::NAN);
                self.f_vl_620_0(x_5_8721, 0, i64f(m::round((((y_3_8673 as f64) * 0.62) + ((m::sin(((x_5_8721 as f64) * 0.2)) * 2.0) * a_5_8688)))), &c_6202, f64::NAN);
                x_5_8721 = x_5_8721 + 1;
            }
            if (V_6192.fl_.get() > 0.03) {
                self.f_pool_642(98, 12.0, 20, &Arr::of(vec![200.0, 212.0, 240.0]), ((0.45 * V_6192.fl_.get()) * a_5_8688));
            }
        }
        hz_6216 = self.f_mix_615(&s3_6208, &s2_6207, (0.5 * fo_6204));
        sn_6217 = L_6193.d[2].get();
        white_6218 = (T_6195.f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])), &(Arr::of(vec![200.0, 196.0, 240.0])), &(Arr::of(vec![168.0, 188.0, 240.0])));
        ln_6219 = self.f_mix_615(&self.f_mix_615(&V_6192.lawn_.get(), &white_6218, (sn_6217 * 0.95)), &(T_6195.f())(self, &(Arr::of(vec![184.0, 196.0, 204.0])), &(Arr::of(vec![136.0, 144.0, 160.0])), &(Arr::of(vec![108.0, 124.0, 148.0]))), (L_6193.d[3].get() * 0.55));
        hill_6220 = self.f_mix_615(&self.f_mix_615(&s3_6208, &V_6192.lawn_.get(), 0.5), &white_6218, (sn_6217 * 0.6));
        hill_2_8749 = self.f_mix_615(&hill_6220, &hz_6216, (fo_6204 * 0.92));;
        x_6_8722 = 84;;
        'l10: while (x_6_8722 < 128) {
            y_4_8674 = i64f(m::round((33.0 + (1.8 * m::sin((((x_6_8722 as f64) * 0.1) + 2.0))))));;
            self.f_vl_620_0(x_6_8722, y_4_8674, (38 - y_4_8674), &hill_2_8749, f64::NAN);
            x_6_8722 = x_6_8722 + 1;
        }
        ln_2_8748 = self.f_mix_615(&ln_6219, &hz_6216, (fo_6204 * 0.5));;
        self.f_rect_618_0(84, 36, 44, 8, &ln_2_8748, f64::NAN);
        self.f_rect_618_0(84, 36, 44, 1, &self.f_mix_615(&ln_2_8748, &V_6192.sun_.get(), (0.35 * (1.0 - V_6192.nF_.get()))), f64::NAN);
        if ((V_6192.orb_.get() > 0.1) && (V_6192.nd_.get() > 0.1)) {
            y_5_8675 = 36;;
            'l11: while (y_5_8675 < 42) {
                self.f_hl_619_0(((SX_6209 - 2) - (y_5_8675 - 36)), y_5_8675, (5 + ((y_5_8675 - 36) * 2)), &V_6192.sun_.get(), (((0.4 * V_6192.orb_.get()) * V_6192.nd_.get()) * (1.0 - (0.6 * V_6192.nF_.get()))));
                y_5_8675 = y_5_8675 + 1;
            }
        }
        if (w_6194.get(1) > 0.02) {
            x_7_8723 = ((78.0 + (((t_6196 * 1.5) + 34.0) % 84.0)) - 10.0);;
            y_6_8676 = 37;;
            'l12: while (y_6_8676 < 43) {
                self.f_hl_619_1(((x_7_8723 - 11.0) - ((if ((y_6_8676 - 37) < 3) { (y_6_8676 - 37) } else { (42 - y_6_8676) }) as f64)), y_6_8676, (22 + (2 * (if ((y_6_8676 - 37) < 3) { (y_6_8676 - 37) } else { (42 - y_6_8676) }))), &self.f_mix_615(&ln_2_8748, &(T_6195.f())(self, &(Arr::of(vec![60.0, 112.0, 136.0])), &(Arr::of(vec![56.0, 60.0, 96.0])), &(Arr::of(vec![16.0, 36.0, 76.0]))), 0.6), (w_6194.get(1) * 0.7));
                y_6_8676 = y_6_8676 + 1;
            }
        }
        if (L_6193.d[4].get() > 0.02) {
            self.f_ell_638_0(101, 40.5, (11.0 * L_6193.d[4].get()), (2.2 * L_6193.d[4].get()), &self.f_mix_615(&s3_6208, &s2_6207, 0.5), f64::NAN);
            self.f_hl_619_2(98, 40, (6.0 * L_6193.d[4].get()), &self.f_mix_615(&s3_6208, &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), f64::NAN);
            if (L_6193.d[5].get() > 0.1) {
                i_6_8701 = 0;;
                'l13: while (i_6_8701 < 3) {
                    a_6_8689 = (((t_6196 * 1.1) + ((i_6_8701 as f64) * 0.37)) % 1.0);;
                    self.f_hl_619_3((((94 + (i_6_8701 * 6)) as f64) - (a_6_8689 * 2.0)), (40 + (i32i(i_6_8701) & i32i(1))), (1.0 + (a_6_8689 * 4.0)), [255.0, 255.0, 255.0], (((1.0 - a_6_8689) * 0.7) * L_6193.d[5].get()));
                    i_6_8701 = i_6_8701 + 1;
                }
            }
        }
        fx_6221 = 90;
        sw_6222 = (L_6193.d[0].get() * (2.6 + (2.2 * m::sin((S_6191.g_.get() * 0.9)))));
        g1_6223 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![72.0, 168.0, 120.0]), &V_6192.am_.get()), &hz_6216, (fo_6204 * 0.72));
        g2_6224 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![44.0, 124.0, 104.0]), &V_6192.am_.get()), &hz_6216, (fo_6204 * 0.72));
        self.f_rect_618_0((fx_6221 - 1), 34, 2, 4, &self.f_mix_615(&self.f_mul_886(&Arr::of(vec![144.0, 96.0, 104.0]), &V_6192.am_.get()), &hz_6216, (fo_6204 * 0.7)), f64::NAN);
        y_7_8677 = 9;;
        'l14: while (y_7_8677 < 35) {
            j_6200 = ((y_7_8677 - 9) % 7);;
            i_7_8702 = (9 + ((y_7_8677 - 9) - j_6200));;
            a_7_8690 = ((1.0 + (((y_7_8677 - 9) as f64) * 0.16)) + ((j_6200 as f64) * 0.62));;
            q_3_8739 = i64f(m::round((sw_6222 * m::pow((((35 - y_7_8677) as f64) / 26.0), 1.6))));;
            x_8_8724 = (i64f(m::round(((fx_6221 as f64) - a_7_8690))) - q_3_8739);;
            self.f_span_616_1((x_8_8724 as f64), ((i64f(m::round(((fx_6221 as f64) + a_7_8690))) - q_3_8739) as f64), y_7_8677, &g2_6224, 1);
            self.f_span_616_1(((i64f(m::round(((fx_6221 as f64) + (a_7_8690 * 0.1)))) - q_3_8739) as f64), ((i64f(m::round(((fx_6221 as f64) + a_7_8690))) - q_3_8739) as f64), y_7_8677, &g1_6223, 1);
            if (V_6192.lo_.get() > 0.1) {
                self.f_span_616_0((((i64f(m::round(((fx_6221 as f64) + a_7_8690))) - q_3_8739) - 1) as f64), ((i64f(m::round(((fx_6221 as f64) + a_7_8690))) - q_3_8739) as f64), y_7_8677, &V_6192.sun_.get(), (0.7 * V_6192.lo_.get()));
            }
            if ((sn_6217 > 0.02) && (j_6200 > 3)) {
                self.f_span_616_0((x_8_8724 as f64), ((x_8_8724 + i64f(m::round((((a_7_8690 * 2.0) * sn_6217) * 0.75)))) as f64), y_7_8677, &white_6218, sn_6217);
            }
            y_7_8677 = y_7_8677 + 1;
        }
        if (sn_6217 > 0.03) {
            a_8_8691 = self.f_smooth01_150(sn_6217, 0.0, 0.5);;
            q_4_8740 = self.f_smooth01_150(sn_6217, 0.35, 0.75);;
            c_3_8735 = self.f_smooth01_150(sn_6217, 0.65, 1.0);;
            i_8_8703 = self.f_mix_615(&white_6218, &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);;
            j_3_8751 = self.f_mix_615(&white_6218, &(T_6195.f())(self, &(Arr::of(vec![120.0, 144.0, 200.0])), &(Arr::of(vec![108.0, 112.0, 184.0])), &(Arr::of(vec![76.0, 96.0, 176.0]))), 0.55);;
            self.f_ell_638_2(105.5, (42.0 - (3.0 * a_8_8691)), (3.6 * a_8_8691), (3.2 * a_8_8691), &j_3_8751, f64::NAN);
            self.f_ell_638_2(104.9, (41.6 - (3.0 * a_8_8691)), (2.9 * a_8_8691), (2.7 * a_8_8691), &i_8_8703, f64::NAN);
            if (q_4_8740 > 0.1) {
                self.f_ell_638_2(105.5, ((42.0 - (6.0 * a_8_8691)) - (2.0 * q_4_8740)), (2.8 * q_4_8740), (2.6 * q_4_8740), &j_3_8751, f64::NAN);
                self.f_ell_638_0(105, ((41.7 - (6.0 * a_8_8691)) - (2.0 * q_4_8740)), (2.1 * q_4_8740), (2.0 * q_4_8740), &i_8_8703, f64::NAN);
            }
            if (c_3_8735 > 0.1) {
                self.f_ell_638_2(105.5, (33.0 - (1.4 * c_3_8735)), (2.3 * c_3_8735), (2.1 * c_3_8735), &j_3_8751, f64::NAN);
                self.f_ell_638_0(105, (32.8 - (1.4 * c_3_8735)), (1.7 * c_3_8735), (1.7 * c_3_8735), &i_8_8703, f64::NAN);
                if (c_3_8735 > 0.35) {
                    j_4_8752 = i64f(m::round((3.0 * (1.0 - c_3_8735))));;
                    self.f_px_617_2(104, (31 + j_4_8752), [40.0, 40.0, 72.0], f64::NAN);
                    self.f_px_617_2(106, (31 + j_4_8752), [40.0, 40.0, 72.0], f64::NAN);
                    self.f_hl_619_4(103, (32 + j_4_8752), 2, [255.0, 128.0, 48.0], f64::NAN);
                    self.f_hl_619_4(103, (34 + j_4_8752), 5, [224.0, 64.0, 88.0], f64::NAN);
                    self.f_vl_620_2(107, (34 + j_4_8752), 3, [224.0, 64.0, 88.0], f64::NAN);
                    self.f_hl_619_4(103, (29 + j_4_8752), 5, [72.0, 64.0, 120.0], f64::NAN);
                    self.f_rect_618_4(104, (27 + j_4_8752), 3, 2, [72.0, 64.0, 120.0], f64::NAN);
                }
            }
        }
        if (S_6191.kt_.get() > 0.02) {
            a_9_8692 = self.f_smooth01_150(S_6191.kt_.get(), 0.0, 1.0);;
            q_5_8741 = i64f(m::round((sw_6222 * m::pow((((35 - 17) as f64) / 26.0), 1.6))));;
            x_9_8725 = i64f(m::round(self.f_lerp_3_1(134, (((95 - q_5_8741) as f64) + (0.8 * m::sin((S_6191.g_.get() * 4.3)))), a_9_8692)));;
            y_8_8678 = i64f(m::round(self.f_lerp_3_1(6, (17.0 + (0.6 * m::sin((S_6191.g_.get() * 5.7)))), a_9_8692)));;
            c_4_8736 = self.f_mul_886(&Arr::of(vec![240.0, 72.0, 96.0]), &V_6192.a2_.get());;
            q_6_8742 = self.f_mul_886(&Arr::of(vec![255.0, 216.0, 72.0]), &V_6192.a2_.get());;
            i_9_8704 = (-3);;
            'l15: while (i_9_8704 <= 3) {
                j_5_8753 = (3 - i_9_8704.abs());;
                self.f_hl_619_0((x_9_8725 - j_5_8753), (y_8_8678 + i_9_8704), ((j_5_8753 * 2) + 1), &(if (i_9_8704 < 0) { c_4_8736.clone() } else { q_6_8742.clone() }), f64::NAN);
                i_9_8704 = i_9_8704 + 1;
            }
            i_10_8705 = 1;;
            'l16: while (i_10_8705 < 5) {
                self.f_rect_618_0((x_9_8725 - (i_10_8705 * 2)), (((y_8_8678 + 3) + i_10_8705) + i64f(m::round((1.3 * m::sin(((S_6191.g_.get() * 6.0) - ((i_10_8705 as f64) * 1.4))))))), 1, 1, &(if ((i32i(i_10_8705) & i32i(1)) != 0) { c_4_8736.clone() } else { q_6_8742.clone() }), f64::NAN);
                i_10_8705 = i_10_8705 + 1;
            }
        }
        D_6225 = S_6191.D_.get();
        if (D_6225.x_.get() < 116.0) {
            c_5_8737 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![160.0, 120.0, 128.0]), &V_6192.am_.get()), &hz_6216, (0.28 + (0.3 * (0.5 + (0.5 * m::sin((t_6196 * 0.5)))))));;
            q_7_8743 = (m::sin((D_6225.s_.get() * 2.2)) > 0.0);;
            i_11_8706 = 0;;
            'l17: while (i_11_8706 < 7) {
                j_6_8754 = 0;;
                'l18: while (j_6_8754 < 7) {
                    if (self.st.char_at(self.g_DEER_5985.at((if tr(D_6225.p_.get()) { 2 } else { (if (tr(D_6225.go_.get()) && q_7_8743) { 1 } else { 0 }) })).get(i_11_8706), (j_6_8754 as f64)) == Sym(37)) {
                        self.f_px_617_1(((i64f(m::round(D_6225.x_.get())) - 3) + j_6_8754), (31 + i_11_8706), &c_5_8737, f64::NAN);
                    }
                    j_6_8754 = j_6_8754 + 1;
                }
                i_11_8706 = i_11_8706 + 1;
            }
        }
        hw_6226 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![255.0, 240.0, 220.0]), &V_6192.am_.get()), &hz_6216, (fo_6204 * 0.68));
        hr_6227 = self.f_mix_615(&self.f_mix_615(&self.f_mul_886(&Arr::of(vec![232.0, 104.0, 88.0]), &V_6192.am_.get()), &white_6218, (sn_6217 * 0.96)), &hz_6216, (fo_6204 * 0.68));
        hd_6228 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![120.0, 136.0, 192.0]), &V_6192.am_.get()), &hz_6216, (fo_6204 * 0.7));
        ex_6229 = ((L_6193.d[2].get() + L_6193.d[6].get()) + V_6192.nd_.get());
        self.f_rect_618_0(117, 17, 3, 7, &self.f_mix_615(&hr_6227, &Arr::of(vec![128.0, 48.0, 72.0]), 0.3), f64::NAN);
        if (ex_6229 > 0.3) {
            i_12_8707 = 0;;
            'l19: while (i_12_8707 < 3) {
                a_10_8693 = (((t_6196 * 0.13) + ((i_12_8707 as f64) / 3.0)) % 1.0);;
                self.f_ell_638_2((118.5 - ((a_10_8693 * 9.0) * (0.3 + L_6193.d[0].get()))), (15.0 - (a_10_8693 * 11.0)), (1.0 + (a_10_8693 * 2.0)), (1.0 + (a_10_8693 * 1.4)), &self.f_mix_615(&s2_6207, &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), (((1.0 - a_10_8693) * 0.6) * m::min(1.0, ex_6229)));
                i_12_8707 = i_12_8707 + 1;
            }
        }
        self.f_rect_618_0(107, 27, 15, 12, &hw_6226, f64::NAN);
        if (V_6192.lo_.get() > 0.1) {
            self.f_vl_620_0(107, 27, 12, &V_6192.sun_.get(), (0.8 * V_6192.lo_.get()));
        }
        i_13_8708 = 0;;
        'l20: while (i_13_8708 < 9) {
            self.f_hl_619_0((114 - i_13_8708), (19 + i_13_8708), (1 + (i_13_8708 * 2)), &hr_6227, f64::NAN);
            i_13_8708 = i_13_8708 + 1;
        }
        self.f_hl_619_0(105, 27, 19, &self.f_mix_615(&hr_6227, &Arr::of(vec![96.0, 40.0, 72.0]), (0.25 * (1.0 - sn_6217))), f64::NAN);
        self.f_rect_618_0(109, 30, 4, 4, &self.f_mix_615(&hd_6228, &Arr::of(vec![255.0, 216.0, 112.0]), V_6192.hl_.get()), f64::NAN);
        self.f_rect_618_0(116, 31, 4, 8, &self.f_mix_615(&self.f_mul_886(&Arr::of(vec![72.0, 160.0, 160.0]), &V_6192.am_.get()), &hz_6216, (fo_6204 * 0.68)), f64::NAN);
        if (V_6192.hl_.get() > 0.05) {
            self.f_pool_642(111, 32.0, 8, &Arr::of(vec![255.0, 184.0, 80.0]), (0.4 * V_6192.hl_.get()));
        }
        self.f_vl_620_0(111, 30, 4, &hw_6226, 0.6);
        if (L_6193.d[3].get() > 0.1) {
            i_14_8709 = 0;;
            'l21: while (i_14_8709 < 6) {
                self.f_vl_620_2((106 + (i_14_8709 * 3)), 28, (1 + i64f(m::round((((1 + ((i_14_8709 * 7) % 3)) as f64) * L_6193.d[3].get())))), [232.0, 244.0, 255.0], 0.9);
                i_14_8709 = i_14_8709 + 1;
            }
        }
        if (w_6194.get(4) > 0.02) {
            i_15_8710 = 0;;
            'l22: while (i_15_8710 < 2) {
                self.f_band_888(((((t_6196 * (1.0 + ((i_15_8710 as f64) * 0.5))) + ((i_15_8710 * 55) as f64)) % 120.0) + 34.0), (24 + (i_15_8710 * 9)), 54, 7.0, &self.f_mix_615(&s3_6208, &s2_6207, 0.3), (0.5 * fo_6204));
                i_15_8710 = i_15_8710 + 1;
            }
        }
        a_11_8694 = L_6193.d[5].get();;
        sl_6230 = (0.05 + (0.55 * w_6194.get(11)));
        if (a_11_8694 > 0.02) {
            i_16_8711 = 0;; n_6231 = (48.0 * a_11_8694);;
            'l23: while ((i_16_8711 as f64) < n_6231) {
                y_9_8679 = ((((self.f_hsh_622_0(((i_16_8711 as f64) * 3.7)) * 52.0) + (t_6196 * ((46 + ((i_16_8711 % 3) * 7)) as f64))) % 52.0) - 4.0);;
                x_10_8726 = (84.0 + ((((self.f_hsh_622_0(((i_16_8711 as f64) * 5.3)) * 46.0) - (y_9_8679 * sl_6230)) + 92.0) % 46.0));;
                self.f_line_623(x_10_8726, y_9_8679, (x_10_8726 - (4.0 * sl_6230)), ((y_9_8679 + 3.0) + (3.0 * w_6194.get(6))), &self.f_mix_615(&s3_6208, &Arr::of(vec![255.0, 255.0, 255.0]), 0.6), 0.75);
                i_16_8711 = i_16_8711 + 1;
            }
        }
        if (L_6193.d[7].get() > 0.02) {
            i_17_8712 = 0;;
            'l24: while ((i_17_8712 as f64) < (20.0 * L_6193.d[7].get())) {
                q_8_8744 = ((self.f_hsh_622_0(((i_17_8712 as f64) * 3.7)) + (t_6196 * (0.8 + (0.3 * self.f_hsh_622_1(i_17_8712))))) % 1.0);;
                x_11_8727 = (((84 + 2) as f64) + (self.f_hsh_622_0(((i_17_8712 as f64) * 5.3)) * 40.0));;
                y_10_8680 = (if (q_8_8744 < 0.7) { ((q_8_8744 / 0.7) * 40.0) } else { (40.0 - (6.0 * m::sin((((q_8_8744 - 0.7) / 0.3) * 3.141592653589793)))) });;
                if (q_8_8744 > 0.7) {
                    x_11_8727 = (x_11_8727 + (((q_8_8744 - 0.7) * 12.0) * ((if ((i32i(i_17_8712) & i32i(1)) != 0) { 1 } else { (-1) }) as f64)));;
                }
                self.f_rect_618_5(x_11_8727, y_10_8680, 2, 2, [255.0, 255.0, 255.0], f64::NAN);
                i_17_8712 = i_17_8712 + 1;
            }
        }
        if (L_6193.d[6].get() > 0.02) {
            i_18_8713 = 0;;
            'l25: while ((i_18_8713 as f64) < (26.0 * L_6193.d[6].get())) {
                y_11_8681 = ((((self.f_hsh_622_0(((i_18_8713 as f64) * 3.7)) * 50.0) + (t_6196 * ((20 + ((i_18_8713 % 4) * 4)) as f64))) % 50.0) - 3.0);;
                x_12_8728 = (84.0 + ((((self.f_hsh_622_0(((i_18_8713 as f64) * 5.3)) * 46.0) - (y_11_8681 * 0.22)) + 92.0) % 46.0));;
                if ((i_18_8713 % 3) != 0) {
                    self.f_vl_620_3(x_12_8728, y_11_8681, 3, [216.0, 228.0, 236.0], 0.7);
                } else {
                    self.f_rect_618_5(x_12_8728, y_11_8681, 2, 2, [255.0, 255.0, 255.0], 0.95);
                }
                i_18_8713 = i_18_8713 + 1;
            }
        }
        if (L_6193.d[8].get() > 0.02) {
            i_19_8714 = 0;;
            'l26: while ((i_19_8714 as f64) < (38.0 * L_6193.d[8].get())) {
                y_12_8682 = ((((self.f_hsh_622_0(((i_19_8714 as f64) * 3.7)) * 46.0) + (t_6196 * (4.0 + (3.0 * self.f_hsh_622_0(((i_19_8714 as f64) * 9.1)))))) % 46.0) - 2.0);;
                x_13_8729 = (84.0 + ((((self.f_hsh_622_0(((i_19_8714 as f64) * 5.3)) * 44.0) + (2.0 * m::sin(((t_6196 * 0.6) + (i_19_8714 as f64))))) + 88.0) % 44.0));;
                if ((i_19_8714 % 3) == 0) {
                    self.f_rect_618_6(x_13_8729, y_12_8682, 2, 2, &(T_6195.f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])), &(Arr::of(vec![255.0, 240.0, 248.0])), &(Arr::of(vec![220.0, 232.0, 255.0]))), f64::NAN);
                } else {
                    self.f_px_617_3(x_13_8729, y_12_8682, &(T_6195.f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])), &(Arr::of(vec![255.0, 240.0, 248.0])), &(Arr::of(vec![220.0, 232.0, 255.0]))), f64::NAN);
                }
                i_19_8714 = i_19_8714 + 1;
            }
        }
        if (w_6194.get(2) > 0.1) {
            i_20_8715 = 0;;
            'l27: while (i_20_8715 < 4) {
                q_9_8745 = (((t_6196 * 0.22) + ((i_20_8715 as f64) * 0.27)) % 1.0);;
                self.f_rect_618_6((130.0 - (q_9_8745 * 52.0)), (((12 + (i_20_8715 * 7)) as f64) + (4.0 * m::sin(((q_9_8745 * 9.0) + (i_20_8715 as f64))))), 2, 1, &self.f_mul_886(&(if ((i32i(i_20_8715) & i32i(1)) != 0) { Arr::of(vec![248.0, 184.0, 64.0]) } else { Arr::of(vec![120.0, 200.0, 88.0]) }), &V_6192.a2_.get()), w_6194.get(2));
                i_20_8715 = i_20_8715 + 1;
            }
        }
        a_12_8695 = L_6193.d[9].get();;
        if (a_12_8695 > 0.02) {
            i_21_8716 = 0;;
            'l28: while ((i_21_8716 as f64) < (9.0 * a_12_8695)) {
                q_10_8746 = ((((t_6196 * 0.06) * (0.6 + self.f_hsh_622_0(((i_21_8716 as f64) * 2.3)))) + self.f_hsh_622_0(((i_21_8716 as f64) * 7.7))) % 1.2);;
                x_14_8730 = ((84 + 2) + i64f(m::round((self.f_hsh_622_0(((i_21_8716 as f64) * 4.1)) * 40.0))));;
                y_13_8683 = (q_10_8746 * 44.0);;
                self.f_vl_620_4(x_14_8730, (y_13_8683 - 6.0), 6, &self.f_mix_615(&s3_6208, &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), 0.28);
                self.f_rect_618_8(x_14_8730, y_13_8683, 2, 2, [255.0, 255.0, 255.0], 0.85);
                i_21_8716 = i_21_8716 + 1;
            }
        }
        if (L_6193.d[3].get() > 0.02) {
            i_22_8717 = 0;;
            'l29: while (i_22_8717 < 5) {
                q_11_8747 = ((((t_6196 * 0.035) * (0.7 + self.f_hsh_622_1(i_22_8717))) + self.f_hsh_622_0(((i_22_8717 as f64) * 3.3))) % 1.1);;
                x_15_8731 = ((84 + 3) + (i_22_8717 * 9));;
                y_14_8684 = (q_11_8747 * 42.0);;
                self.f_ell_638_0(x_15_8731, y_14_8684, 2.6, (2.0 * L_6193.d[3].get()), &Arr::of(vec![228.0, 238.0, 244.0]), (L_6193.d[3].get() * 0.95));
                self.f_vl_620_5(x_15_8731, (y_14_8684 - 6.0), 5, [220.0, 232.0, 240.0], (0.35 * L_6193.d[3].get()));
                i_22_8717 = i_22_8717 + 1;
            }
        }
        x_16_8732 = 84;;
        'l30: while (x_16_8732 < 128) {
            a_13_8696 = (((L_6193.d[2].get() * (2.6 + (1.6 * m::sin(((((x_16_8732 - 84) as f64) * 0.14) + 0.6))))) + (L_6193.d[3].get() * ((1 + (if (self.f_hsh_622_1((i32i(x_16_8732) >> (1 & 31))) > 0.5) { 1 } else { 0 })) as f64))) + (L_6193.d[10].get() * (1.4 + (self.f_hsh_622_1((i32i(x_16_8732) >> (1 & 31))) * 1.6))));;
            if (a_13_8696 > 0.4) {
                self.f_vl_620_0(x_16_8732, (44 - i64f(m::round(a_13_8696))), i64f(m::round(a_13_8696)), &(if (L_6193.d[3].get() > 0.4) { self.f_mix_615(&Arr::of(vec![208.0, 220.0, 228.0]), &V_6192.am_.get(), 0.1) } else { self.f_mix_615(&white_6218, &s1_6206, (if (((i32i((i32i(x_16_8732) >> (1 & 31))) & i32i(1)) != 0) && (L_6193.d[10].get() > 0.3)) { 0.22 } else { 0.04 })) }), f64::NAN);
            }
            x_16_8732 = x_16_8732 + 1;
        }
        self.f_unbox_629(o_6205);
    }

    fn f_front_902(&self, S_6354: &R<S6>, V_6355: &R<S10>) {
        let mut m_6356: Arr<f64> = <Arr<f64>>::u();
        let mut fr_6357: Arr<f64> = <Arr<f64>>::u();
        let mut fd_6358: Arr<f64> = <Arr<f64>>::u();
        let mut x_6359: i64 = 0;
        let mut y_6360: i64 = 0;
        let mut c_6361: Arr<f64> = <Arr<f64>>::u();
        let mut d_6362: Arr<f64> = <Arr<f64>>::u();
        let mut h_6363: Arr<f64> = <Arr<f64>>::u();
        let mut wi_6364: f64 = f64::NAN;
        let mut b_6365: f64 = f64::NAN;
        let mut n_6366: f64 = f64::NAN;
        let mut e_6367: i64 = 0;
        m_6356 = V_6355.am_.get();
        fr_6357 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![255.0, 250.0, 240.0]), &m_6356), &V_6355.wal_.get(), 0.1);
        fd_6358 = self.f_mix_615(&fr_6357, &V_6355.s1_.get(), 0.3);
        c_6361 = self.f_mul_886(&Arr::of(vec![240.0, 128.0, 112.0]), &m_6356);
        d_6362 = self.f_mul_886(&Arr::of(vec![200.0, 88.0, 104.0]), &m_6356);
        h_6363 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![255.0, 176.0, 160.0]), &m_6356), &V_6355.sun_.get(), (0.4 * V_6355.lo_.get()));
        wi_6364 = S_6354.L_.r().d[0].get();
        y_6360 = 0;;
        'l1: while (y_6360 < (44 + 2)) {
            n_6366 = ((y_6360 as f64) / 44.0);;
            b_6365 = ((5.0 + ((wi_6364 * n_6366) * (5.5 + (4.0 * m::sin(((S_6354.g_.get() * 1.1) - (n_6366 * 3.2))))))) + (0.8 * m::sin((n_6366 * 5.0))));;
            x_6359 = i64f(m::round((128.0 - b_6365)));;
            self.f_span_616_1((x_6359 as f64), 128.0, y_6360, &c_6361, 1);
            self.f_span_616_1((x_6359 as f64), ((x_6359 + 1) as f64), y_6360, &h_6363, 1);
            e_6367 = i64f(m::round(((b_6365 * 0.42) + (m::sin(((S_6354.g_.get() * 1.1) - (n_6366 * 3.0))) * wi_6364))));;
            self.f_span_616_1(((128 - e_6367) as f64), (((128 - e_6367) + 1) as f64), y_6360, &d_6362, 1);
            y_6360 = y_6360 + 1;
        }
        self.f_rect_618_0((84 - 3), 0, 3, 44, &fr_6357, f64::NAN);
        self.f_vl_620_0((84 - 1), 0, 44, &(if (V_6355.lo_.get() > 0.05) { self.f_mix_615(&fd_6358, &V_6355.sun_.get(), (0.8 * V_6355.lo_.get())) } else { fd_6358.clone() }), f64::NAN);
        self.f_rect_618_0((84 - 4), 44, 128, 3, &fr_6357, f64::NAN);
        self.f_hl_619_0((84 - 4), 44, 128, &self.f_mix_615(&fr_6357, &V_6355.sun_.get(), 0.3), f64::NAN);
        self.f_hl_619_0((84 - 4), (44 + 2), 128, &fd_6358, f64::NAN);
    }

    fn f_waterBack_903(&self, S_6368: &R<S6>, V_6369: &R<S10>) {
        let mut y_6370: i64 = 0;
        let mut a_6371: f64 = f64::NAN;
        let mut i_6372: i64 = 0;
        let mut x_6373: f64 = f64::NAN;
        let mut sh_6374: f64 = f64::NAN;
        let mut c_6375: Arr<f64> = <Arr<f64>>::u();
        let mut t_6376: f64 = f64::NAN;
        let mut r_6377: f64 = f64::NAN;
        let mut py_6378: f64 = f64::NAN;
        let mut q_6379: f64 = f64::NAN;
        let mut w_6380: f64 = f64::NAN;
        let mut y_2_8809: i64 = 0;
        let mut y_3_8810: i64 = 0;
        let mut y_4_8811: i64 = 0;
        let mut a_3_8813: f64 = f64::NAN;
        let mut i_2_8814: i64 = 0;
        let mut x_3_8816: f64 = f64::NAN;
        c_6375 = V_6369.sun_.get();
        t_6376 = S_6368.t_.get();
        y_6370 = 7;;
        'l1: while (y_6370 < 57) {
            a_6371 = ((((i64f(m::floor((((y_6370 - 7) as f64) / 4.0))) * 4) + 2) as f64) / 44.0);;
            self.f_span_616_1(3.0, 78.0, y_6370, &(if (a_6371 < 0.5) { self.f_mix_615(&V_6369.wt_.get(), &V_6369.wm_.get(), (a_6371 * 2.0)) } else { self.f_mix_615(&V_6369.wm_.get(), &V_6369.wb_.get(), m::min(1.0, ((a_6371 * 2.0) - 1.0))) }), 1);
            y_6370 = y_6370 + 1;
        }
        a_3_8813 = 0.0;;
        i_6372 = 0;;
        'l2: while (i_6372 < 12) {
            if (S_6368.W_.r().get(i_6372) > 0.004) {
                y_2_8809 = 0;;
                'l3: while (y_2_8809 < 3) {
                    a_3_8813 = (a_3_8813 + ((S_6368.W_.r().get(i_6372) * vg(&V_6369.T3_.get(), y_2_8809)) * vg(&self.g_SHA_5959.at(i_6372), y_2_8809)));;
                    y_2_8809 = y_2_8809 + 1;
                }
            }
            i_6372 = i_6372 + 1;
        }
        r_6377 = S_6368.L_.r().d[11].get();;
        if (r_6377 > 0.02) {
            self.f_rect_618_0(3, 10, (78 - 3), 47, &V_6369.wb_.get(), (0.42 * r_6377));
        }
        sh_6374 = (a_3_8813 * (1.0 - r_6377));;
        if (sh_6374 > 0.01) {
            i_2_8814 = 0;;
            'l4: while (i_2_8814 < 3) {
                x_6373 = (((30 + (i_2_8814 * 23)) as f64) + (5.0 * m::sin(((t_6376 * 0.22) + ((i_2_8814 as f64) * 2.1)))));;
                py_6378 = (sh_6374 * (0.75 + (0.25 * m::sin(((t_6376 * 0.4) + ((i_2_8814 as f64) * 1.7))))));;
                y_3_8810 = 10;;
                'l5: while (y_3_8810 < 51) {
                    q_6379 = (((y_3_8810 - 10) as f64) * 0.42);
                    w_6380 = (((8 + (i_2_8814 * 2)) as f64) + (((y_3_8810 - 10) as f64) * 0.1));
                    self.f_span_616_0((3.max(i64f(m::round((x_6373 - q_6379)))) as f64), (78.min(i64f(m::round(((x_6373 - q_6379) + w_6380)))) as f64), y_3_8810, &c_6375, (py_6378 * (1.0 - (((y_3_8810 - 10) as f64) / 56.0))));
                    y_3_8810 = y_3_8810 + 1;
                }
                i_2_8814 = i_2_8814 + 1;
            }
        }
        if (r_6377 > 0.02) {
            y_4_8811 = 10;;
            'l6: while (y_4_8811 < 57) {
                x_3_8816 = (S_6368.px_.get() + (((30 - y_4_8811) as f64) * 0.45));;
                self.f_span_616_0((3.max(i64f(m::round((x_3_8816 - 12.0)))) as f64), (78.min(i64f(m::round((x_3_8816 + 12.0)))) as f64), y_4_8811, &self.f_mix_615(&V_6369.wt_.get(), &c_6375, 0.3), (0.72 * r_6377));
                self.f_span_616_0((3.max(i64f(m::round((x_3_8816 - 15.0)))) as f64), (78.min(i64f(m::round((x_3_8816 + 15.0)))) as f64), y_4_8811, &V_6369.wt_.get(), (0.25 * r_6377));
                y_4_8811 = y_4_8811 + 1;
            }
        }
    }

    fn f_rect_618_9(&self, x_4164: i64, y_4165: f64, w_4166: i64, h_4167: f64, c_4168: &Arr<f64>, a_4169: f64) {
        let mut c_4168 = c_4168.clone();
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_7810: i64 = 0;
        let mut y_2_7811: i64 = 0;
        let mut w_2_7812: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_7810 = ((i32i((x_4164 + 512)) | i32i(0)) - 512);;
        y_2_7811 = ((i32f((y_4165 + 512.0)) | i32i(0)) - 512);;
        w_2_7812 = w_4166;;
        j_4170 = 0;
        'l1: while ((j_4170 as f64) < h_4167) {
            self.f_span_616_0((x_2_7810 as f64), ((x_2_7810 + w_2_7812) as f64), (y_2_7811 + j_4170), &c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_vl_620_6(&self, x_4176: i64, y_4177: f64, h_4178: f64, c_4179: &Arr<f64>, a_4180: f64) {
        self.f_rect_618_9(x_4176, y_4177, 1, h_4178, &c_4179, a_4180);
    }

    fn f_px_617_4(&self, x_4160: i64, y_4161: f64, c_4162: &Arr<f64>, a_4163: f64) {
        let mut c_4162 = c_4162.clone();
        let mut a_4163 = a_4163;
        let mut x_2_7809: i64 = 0;
        if a_4163.is_nan() {
            a_4163 = 1.0;;
        }
        if !(a_4163 > 0.0) {
            return;
        }
        x_2_7809 = ((i32i((x_4160 + 512)) | i32i(0)) - 512);;
        if (((x_2_7809 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7809 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_7809 as f64), ((x_2_7809 + 1) as f64), ((i32f((y_4161 + 512.0)) | i32i(0)) - 512), &c_4162, a_4163);
    }

    fn f_gravel_894(&self, S_6276: &R<S6>, V_6277: &R<S10>) {
        let mut x_6278: i64 = 0;
        let mut i_6279: i64 = 0;
        let mut m_6280: Arr<f64> = <Arr<f64>>::u();
        let mut c_6281: Arr<f64> = <Arr<f64>>::u();
        let mut d_6282: Arr<f64> = <Arr<f64>>::u();
        let mut h_6283: Arr<f64> = <Arr<f64>>::u();
        let mut pc_6284: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_2_8774: f64 = f64::NAN;
        m_6280 = V_6277.am_.get();
        c_6281 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![255.0, 224.0, 192.0]), &m_6280), &V_6277.wt_.get(), 0.1);
        d_6282 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![255.0, 188.0, 176.0]), &m_6280), &V_6277.wm_.get(), 0.12);
        h_6283 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![255.0, 240.0, 208.0]), &m_6280), &V_6277.sun_.get(), 0.3);
        pc_6284 = Arr::<Arr<f64>>::of(vec![self.f_mul_886(&Arr::of(vec![255.0, 224.0, 176.0]), &m_6280), self.f_mul_886(&Arr::of(vec![255.0, 156.0, 152.0]), &m_6280), self.f_mul_886(&Arr::of(vec![152.0, 212.0, 240.0]), &m_6280)]);
        x_6278 = 3;;
        'l1: while (x_6278 < 78) {
            self.f_vl_620_6(x_6278, self.g_GRV_5977.get((x_6278 - 3)), (57.0 - self.g_GRV_5977.get((x_6278 - 3))), &c_6281, f64::NAN);
            self.f_px_617_4(x_6278, self.g_GRV_5977.get((x_6278 - 3)), &h_6283, f64::NAN);
            x_6278 = x_6278 + 1;
        }
        self.f_rect_618_0(3, 55, (78 - 3), 2, &d_6282, f64::NAN);
        i_6279 = 0;;
        'l2: while (i_6279 < 17) {
            x_2_8774 = (((3 + 2) as f64) + ((i_6279 as f64) * 4.4));;
            self.f_rect_618_1(x_2_8774, (53 + ((i_6279 * 5) % 3)), 2, 1, &pc_6284.get(((i_6279 * 7) % 3)), f64::NAN);
            i_6279 = i_6279 + 1;
        }
        if (V_6277.lo_.get() > 0.05) {
            self.f_rect_618_0(24, 52, 34, 3, &self.f_mix_615(&V_6277.wb_.get(), &Arr::of(vec![32.0, 24.0, 64.0]), 0.3), (0.4 * V_6277.lo_.get()));
            self.f_rect_618_0(60, 52, 18, 2, &V_6277.sun_.get(), (0.4 * V_6277.lo_.get()));
        }
    }

    fn f_H1_892(&self, c_6261: &Arr<f64>, d_6262: f64, m_6240: &Arr<f64>, V_6233: &R<S10>, L_6235: &R<S15>) -> Arr<f64> {
        return self.f_mix_615(&self.f_mul_886(&c_6261, &m_6240), &V_6233.wm_.get(), m::min(0.75, (d_6262 + (L_6235.d[1].get() * 0.62))));
    }

    fn f_blade_893(&self, x_6263: f64, n_6264: f64, w_6265: f64, c_6266: &Arr<f64>, c2_6267: &Arr<f64>, lean_6268: f64, ph_6269: f64) {
        let mut j_6270: i64 = 0;
        let mut f_6271: f64 = f64::NAN;
        let mut u_6272: f64 = f64::NAN;
        let mut xx_6273: f64 = f64::NAN;
        let mut a_6274: i64 = 0;
        let mut b_6275: i64 = 0;
        j_6270 = 0;
        'l1: while ((j_6270 as f64) < n_6264) {
            f_6271 = ((j_6270 as f64) / n_6264);
            u_6272 = ((w_6265 * m::sqrt((1.0 - f_6271))) * (1.0 + (0.5 * m::sin((3.141592653589793 * f_6271)))));
            xx_6273 = ((x_6263 + ((lean_6268 * f_6271) * f_6271)) + ((m::sin(((ph_6269 * 0.8) - ((j_6270 as f64) * 0.13))) * f_6271) * 1.2));
            a_6274 = i64f(m::round((xx_6273 - u_6272)));
            b_6275 = (a_6274 + 1).max(i64f(m::round((xx_6273 + u_6272))));
            self.f_span_616_1((a_6274 as f64), (b_6275 as f64), (51 - j_6270), &c_6266, 1);
            if ((b_6275 - a_6274) > 2) {
                self.f_span_616_0(((i32i((a_6274 + b_6275)) >> (1 & 31)) as f64), (((i32i((a_6274 + b_6275)) >> (1 & 31)) + 1) as f64), (51 - j_6270), &c2_6267, 0.55);
            }
            j_6270 = j_6270 + 1;
        }
    }

    fn f_lerp_3_2(&self, a_324: f64, b_325: f64, t_326: f64) -> f64 {
        return (a_324 + ((b_325 - a_324) * t_326));
    }

    fn f_decor_891(&self, S_6232: &R<S6>, V_6233: &R<S10>, part_6234: i64) {
        let mut L_6235: R<S15> = <R<S15>>::u();
        let mut i_6236: i64 = 0;
        let mut j_6237: i64 = 0;
        let mut x_6238: i64 = 0;
        let mut y_6239: i64 = 0;
        let mut m_6240: Arr<f64> = <Arr<f64>>::u();
        let mut wb_6241: Arr<f64> = <Arr<f64>>::u();
        let mut gg_6242: f64 = f64::NAN;
        let mut bend_6243: f64 = f64::NAN;
        let mut P0_6245: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut c1_6246: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6247: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6248: Arr<f64> = <Arr<f64>>::u();
        let mut c4_6249: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6250: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6251: Arr<f64> = <Arr<f64>>::u();
        let mut wn_6252: Arr<f64> = <Arr<f64>>::u();
        let mut LF_6253: Arr<R<S28>> = <Arr<R<S28>>>::u();
        let mut sx_6254: f64 = f64::NAN;
        let mut tx_6255: f64 = f64::NAN;
        let mut ty_6256: f64 = f64::NAN;
        let mut bx_6257: f64 = f64::NAN;
        let mut f_6258: f64 = f64::NAN;
        let mut g0_6259: Arr<f64> = <Arr<f64>>::u();
        let mut g3x_6260: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8756: i64 = 0;
        let mut i_3_8757: i64 = 0;
        let mut i_4_8758: i64 = 0;
        let mut j_3_8761: i64 = 0;
        L_6235 = S_6232.L_.get();
        m_6240 = V_6233.am_.get();
        wb_6241 = V_6233.wb_.get();
        gg_6242 = S_6232.g_.get();
        bend_6243 = (if (L_6235.d[0].get() > 0.3) { (((L_6235.d[0].get() - 0.3) * 1.43) * (1.0 - (0.65 * V_6233.w_.r().get(11)))) } else { 0.0 });
        if (part_6234 == 0) {
            P0_6245 = Arr::<[f64; 3]>::of(vec![[6.0, 25.0, 1.4], [16.0, 31.0, 1.6], [11.0, 35.0, 1.8]]);
            i_6236 = 0;;
            'l1: while (i_6236 < 3) {
                self.f_blade_893(P0_6245.at(i_6236)[0], P0_6245.at(i_6236)[1], P0_6245.at(i_6236)[2], &self.f_H1_892(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![44.0, 140.0, 116.0]), Arr::of(vec![52.0, 156.0, 120.0]), Arr::of(vec![72.0, 180.0, 128.0])])).get(i_6236), 0.16, &m_6240, &V_6233, &L_6235), &self.f_H1_892(&Arr::of(vec![128.0, 216.0, 144.0]), 0.2, &m_6240, &V_6233, &L_6235), ((m::sin(((gg_6242 * 0.8) + (i_6236 as f64))) * 1.1) - (bend_6243 * 11.0)), (gg_6242 + (i_6236 as f64)));
                i_6236 = i_6236 + 1;
            }
            self.f_rect_618_0((19 - 1), 23, 3, 19, &self.f_mix_615(&self.f_H1_892(&Arr::of(vec![216.0, 232.0, 240.0]), 0.1, &m_6240, &V_6233, &L_6235), &Arr::of(vec![255.0, 120.0, 64.0]), (0.75 * L_6235.d[12].get())), f64::NAN);
            self.f_vl_620_0(19, 26, 14, &self.f_mix_615(&self.f_H1_892(&Arr::of(vec![144.0, 168.0, 192.0]), 0.1, &m_6240, &V_6233, &L_6235), &Arr::of(vec![255.0, 224.0, 160.0]), L_6235.d[12].get()), f64::NAN);
            self.f_rect_618_0((19 - 1), 20, 3, 4, &self.f_H1_892(&Arr::of(vec![80.0, 96.0, 144.0]), 0.05, &m_6240, &V_6233, &L_6235), f64::NAN);
            self.f_px_617_1(19, 21, &(if (L_6235.d[12].get() > 0.05) { Arr::of(vec![255.0, 80.0, 48.0]) } else { self.f_H1_892(&Arr::of(vec![96.0, 208.0, 128.0]), 0.0, &m_6240, &V_6233, &L_6235) }), f64::NAN);
            self.f_hl_619_0((19 - 2), 38, 5, &self.f_H1_892(&Arr::of(vec![80.0, 96.0, 144.0]), 0.05, &m_6240, &V_6233, &L_6235), f64::NAN);
            self.f_rect_618_0(60, 41, 9, 11, &self.f_mix_615(&self.f_mul_886(&Arr::of(vec![64.0, 60.0, 128.0]), &m_6240), &V_6233.wb_.get(), 0.35), f64::NAN);
            if (V_6233.cg_.get() > 0.02) {
                self.f_rect_618_4(61, 44, 7, 8, [255.0, 184.0, 88.0], (V_6233.cg_.get() * 0.75));
            }
            return;
        }
        c1_6246 = self.f_H1_892(&Arr::of(vec![204.0, 184.0, 244.0]), 0.04, &m_6240, &V_6233, &L_6235);
        c2_6247 = self.f_H1_892(&Arr::of(vec![156.0, 136.0, 216.0]), 0.06, &m_6240, &V_6233, &L_6235);
        c3_6248 = self.f_H1_892(&Arr::of(vec![244.0, 120.0, 144.0]), 0.04, &m_6240, &V_6233, &L_6235);
        c4_6249 = self.f_H1_892(&Arr::of(vec![200.0, 80.0, 128.0]), 0.06, &m_6240, &V_6233, &L_6235);
        dk_6250 = self.f_H1_892(&Arr::of(vec![80.0, 72.0, 152.0]), 0.05, &m_6240, &V_6233, &L_6235);
        lt_6251 = self.f_mix_615(&c1_6246, &V_6233.sun_.get(), (0.75 * V_6233.lo_.get()));
        wn_6252 = self.f_mix_615(&dk_6250, &Arr::of(vec![255.0, 216.0, 112.0]), V_6233.cg_.get());
        self.f_rect_618_0(54, 31, 6, 21, &c2_6247, f64::NAN);
        self.f_rect_618_0(56, 31, 4, 21, &c1_6246, f64::NAN);
        x_6238 = 60;;
        'l2: while (x_6238 < 69) {
            y_6239 = 39;;
            j_6237 = (if ((x_6238 - 64).abs() < 4) { (42 + (if ((x_6238 - 64).abs() > 2) { 1 } else { 0 })) } else { 52 });;
            self.f_vl_620_0(x_6238, y_6239, (j_6237 - y_6239), &c1_6246, f64::NAN);
            if (j_6237 < 52) {
                self.f_px_617_1(x_6238, (j_6237 - 1), &c2_6247, f64::NAN);
            }
            x_6238 = x_6238 + 1;
        }
        i_2_8756 = 0;;
        'l3: while (i_2_8756 < 3) {
            self.f_rect_618_0((60 + (i_2_8756 * 3)), 37, 2, 2, &c1_6246, f64::NAN);
            i_2_8756 = i_2_8756 + 1;
        }
        self.f_rect_618_0(68, 26, 7, 26, &c2_6247, f64::NAN);
        self.f_rect_618_0(70, 26, 5, 26, &c1_6246, f64::NAN);
        if (V_6233.lo_.get() > 0.05) {
            self.f_vl_620_0(59, 31, 21, &lt_6251, f64::NAN);
            self.f_vl_620_0(74, 26, 26, &lt_6251, f64::NAN);
            self.f_vl_620_0(73, 26, 26, &lt_6251, f64::NAN);
        }
        i_3_8757 = 0;;
        'l4: while (i_3_8757 < 6) {
            self.f_hl_619_0((57 - i64f(m::round(((i_3_8757 as f64) * 0.7)))), (25 + i_3_8757), (1 + i64f(m::round(((i_3_8757 as f64) * 1.4)))), &c3_6248, f64::NAN);
            self.f_hl_619_0((57 - i64f(m::round(((i_3_8757 as f64) * 0.7)))), (25 + i_3_8757), i64f(m::round(((i_3_8757 as f64) * 0.6))), &c4_6249, f64::NAN);
            self.f_hl_619_0((71 - i64f(m::round(((i_3_8757 as f64) * 0.8)))), ((19 + i_3_8757) + 1), (1 + i64f(m::round(((i_3_8757 as f64) * 1.6)))), &c3_6248, f64::NAN);
            self.f_hl_619_0((71 - i64f(m::round(((i_3_8757 as f64) * 0.8)))), (20 + i_3_8757), i64f(m::round(((i_3_8757 as f64) * 0.7))), &c4_6249, f64::NAN);
            i_3_8757 = i_3_8757 + 1;
        }
        self.f_rect_618_0(56, 35, 2, 3, &wn_6252, f64::NAN);
        self.f_rect_618_0(71, 31, 2, 3, &wn_6252, f64::NAN);
        self.f_hl_619_0(60, 45, 1, &c2_6247, f64::NAN);
        self.f_hl_619_0(70, 42, 3, &c2_6247, f64::NAN);
        self.f_hl_619_0(56, 44, 3, &c2_6247, f64::NAN);
        self.f_rect_618_0(75, 13, 3, 6, &self.f_H1_892(&Arr::of(vec![124.0, 144.0, 184.0]), 0.1, &m_6240, &V_6233, &L_6235), f64::NAN);
        self.f_hl_619_0(74, 14, 2, &self.f_H1_892(&Arr::of(vec![80.0, 96.0, 144.0]), 0.1, &m_6240, &V_6233, &L_6235), f64::NAN);
        LF_6253 = Arr::<R<S28>>::of(vec![R::new(S28 { _0_: Cell::new(-12.0), _1_: Cell::new(-8.0), _2_: JC::new(Arr::of(vec![44.0, 148.0, 112.0])) }), R::new(S28 { _0_: Cell::new(11.0), _1_: Cell::new(-9.0), _2_: JC::new(Arr::of(vec![44.0, 148.0, 112.0])) }), R::new(S28 { _0_: Cell::new(-8.0), _1_: Cell::new(-18.0), _2_: JC::new(Arr::of(vec![72.0, 184.0, 120.0])) }), R::new(S28 { _0_: Cell::new(6.0), _1_: Cell::new(-19.0), _2_: JC::new(Arr::of(vec![72.0, 184.0, 120.0])) }), R::new(S28 { _0_: Cell::new(-1.0), _1_: Cell::new(-14.0), _2_: JC::new(Arr::of(vec![128.0, 220.0, 136.0])) })]);
        i_4_8758 = 0;;
        'l5: while (i_4_8758 < 5) {
            sx_6254 = ((m::sin(((gg_6242 * 0.8) + ((i_4_8758 as f64) * 0.9))) * 1.1) - (bend_6243 * ((5 + (i_4_8758 % 3)) as f64)));;
            bx_6257 = (28.0 + (LF_6253.at(i_4_8758)._0_.get() * 0.15));;
            tx_6255 = ((28.0 + LF_6253.at(i_4_8758)._0_.get()) + sx_6254);;
            ty_6256 = ((52.0 + LF_6253.at(i_4_8758)._1_.get()) + (bend_6243 * 3.0));;
            g0_6259 = self.f_H1_892(&LF_6253.at(i_4_8758)._2_.get(), (L_6235.d[1].get() * (-0.35)), &m_6240, &V_6233, &L_6235);
            g3x_6260 = self.f_H1_892(&Arr::of(vec![184.0, 240.0, 160.0]), (L_6235.d[1].get() * (-0.35)), &m_6240, &V_6233, &L_6235);
            self.f_line_623(bx_6257, 52.0, self.f_lerp_3_2(bx_6257, tx_6255, 0.4), self.f_lerp_3_1(52, ty_6256, 0.55), &self.f_H1_892(&Arr::of(vec![44.0, 128.0, 100.0]), 0.0, &m_6240, &V_6233, &L_6235), f64::NAN);
            j_3_8761 = 0;;
            'l6: while (j_3_8761 <= 7) {
                f_6258 = ((j_3_8761 as f64) / 7.0);;
                self.f_ell_638_2(self.f_lerp_3_2(self.f_lerp_3_2(bx_6257, tx_6255, 0.35), tx_6255, f_6258), self.f_lerp_3_2(self.f_lerp_3_1(52, ty_6256, 0.5), ty_6256, f_6258), (0.7 + (2.6 * m::sin((3.141592653589793 * (0.12 + (0.82 * f_6258)))))), (0.7 + (2.2 * m::sin((3.141592653589793 * (0.12 + (0.82 * f_6258)))))), &g0_6259, f64::NAN);
                j_3_8761 = j_3_8761 + 1;
            }
            self.f_line_623(self.f_lerp_3_2(bx_6257, tx_6255, 0.4), self.f_lerp_3_1(52, ty_6256, 0.55), tx_6255, (ty_6256 + 1.0), &(if ((V_6233.lo_.get() > 0.3) && (LF_6253.at(i_4_8758)._0_.get() > 0.0)) { self.f_mix_615(&g3x_6260, &V_6233.sun_.get(), 0.6) } else { g3x_6260.clone() }), 0.8);
            i_4_8758 = i_4_8758 + 1;
        }
    }

    fn f_pz_905(&self, p_6398: &R<S29>, z_6399: f64, hz_6389: &Arr<f64>) -> R<S29> {
        let mut o_6400: R<S29> = <R<S29>>::u();
        let mut q_6401: Sym = Sym(0);
        if (z_6399 < 0.03) {
            return p_6398.clone();
        }
        o_6400 = R::new(S29 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default(), ord: Ord_::of(vec![]) });
        let t0 = p_6398.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(118), Sym(116), Sym(121), Sym(109), Sym(103), Sym(120), Sym(102), Sym(110), Sym(111), Sym(113)]) {
            let on_ = match k_ { _ => t0.dg(k_).some() };
            if !on_ { continue; }
            q_6401 = k_;
                { let t1 = q_6401; let t2 = self.f_mix_615(&p_6398.dg(q_6401), &hz_6389, z_6399); o_6400.ds(t1, t2); };
        }
        return o_6400.clone();
    }

    fn f_body_884(&self, rows_6110: &Arr<Sym>, fr1_6111: &Arr<Sym>, p_6112: &R<S29>, cx_6113: f64, cy_6114: f64, h_6115: f64, tl_6116: f64, wag_6117: f64, rim_6118: &Arr<f64>, ra_6119: f64) {
        let mut s_6120: f64 = f64::NAN;
        let mut R_6121: Arr<Sym> = <Arr<Sym>>::u();
        let mut w_6122: i64 = 0;
        let mut H1_6123: i64 = 0;
        let mut tn_6124: f64 = f64::NAN;
        let mut t0_6125: f64 = f64::NAN;
        let mut w1_6126: f64 = f64::NAN;
        let mut q_6127: f64 = f64::NAN;
        let mut n_6128: i64 = 0;
        let mut full_6129: f64 = f64::NAN;
        let mut x0_6130: i64 = 0;
        let mut y0_6131: i64 = 0;
        let mut i_6132: i64 = 0;
        let mut j_6133: i64 = 0;
        let mut u_6134: f64 = f64::NAN;
        let mut c_6135: f64 = f64::NAN;
        let mut ch_6136: Arr<f64> = <Arr<f64>>::u();
        let mut last_6137: i64 = 0;
        let mut u_2_8644: f64 = f64::NAN;
        let mut u_3_8645: f64 = f64::NAN;
        s_6120 = m::abs(h_6115);
        R_6121 = (if ((s_6120 < 0.36) && fr1_6111.clone().some()) { fr1_6111.clone() } else { rows_6110.clone() });
        w_6122 = self.st.len(R_6121.get(0));
        H1_6123 = R_6121.len();
        tn_6124 = (if (R_6121.clone().same(&fr1_6111.clone())) { 0.0 } else { (tl_6116 * (1.0 - (0.38 * wag_6117))) });
        t0_6125 = (if (R_6121.clone().same(&fr1_6111.clone())) { 0.0 } else { tl_6116 });
        w1_6126 = (((w_6122 as f64) - t0_6125) + tn_6124);
        q_6127 = (if (R_6121.clone().same(&fr1_6111.clone())) { 1.0 } else { (0.5 + (0.5 * self.f_clamp_2_0(((s_6120 - 0.36) / 0.64), 0, 1))) });
        n_6128 = 2.max(i64f(m::round((w1_6126 * q_6127))));
        full_6129 = ((w_6122 as f64) * q_6127);
        x0_6130 = i64f(m::round(((cx_6113 - (full_6129 / 2.0)) + (if (h_6115 > 0.0) { (full_6129 - (n_6128 as f64)) } else { 0.0 }))));
        y0_6131 = i64f(m::round((cy_6114 - ((H1_6123 as f64) / 2.0))));
        j_6133 = 0;;
        'l1: while (j_6133 < H1_6123) {
            last_6137 = (-1);;
            c_6135 = f64::NAN;;
            i_6132 = 0;;
            'l2: while (i_6132 < n_6128) {
                u_6134 = (((if (h_6115 > 0.0) { i_6132 } else { ((n_6128 - 1) - i_6132) }) as f64) + 0.5);;
                u_2_8644 = ((u_6134 / (n_6128 as f64)) * w1_6126);;
                u_3_8645 = (if (u_2_8644 < tn_6124) { ((u_2_8644 / tn_6124) * t0_6125) } else { ((u_2_8644 - tn_6124) + t0_6125) });;
                ch_6136 = p_6112.dg(self.st.char_at(R_6121.get(j_6133), ((w_6122 - 1).min((i32f(u_3_8645) | i32i(0))) as f64)));;
                if ch_6136.clone().some() {
                    self.f_span_616_1(((x0_6130 + i_6132) as f64), (((x0_6130 + i_6132) + 1) as f64), (y0_6131 + j_6133), &ch_6136, 1);
                    last_6137 = i_6132;;
                }
                i_6132 = i_6132 + 1;
            }
            if ((last_6137 >= 0) && (ra_6119 > 0.03)) {
                self.f_span_616_0(((x0_6130 + last_6137) as f64), (((x0_6130 + last_6137) + 1) as f64), (y0_6131 + j_6133), &rim_6118, ra_6119);
            }
            j_6133 = j_6133 + 1;
        }
    }

    fn f_lit_885(&self, p_6138: &R<S30>, m_6139: &Arr<f64>) -> R<S29> {
        let mut o_6140: R<S29> = <R<S29>>::u();
        let mut q_6141: Sym = Sym(0);
        o_6140 = R::new(S29 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default(), ord: Ord_::of(vec![]) });
        let t0 = p_6138.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(100), Sym(102), Sym(117), Sym(121), Sym(109), Sym(112), Sym(111), Sym(110), Sym(120), Sym(101), Sym(113), Sym(123), Sym(118), Sym(103), Sym(116), Sym(106), Sym(114)]) {
            let on_ = match k_ { _ => t0.dg(k_).some() };
            if !on_ { continue; }
            q_6141 = k_;
                o_6140.ds(q_6141, Arr::<f64>::of(vec![m::min(255.0, (p_6138.dg(q_6141)[0] * m_6139.get(0))), m::min(255.0, (p_6138.dg(q_6141)[1] * m_6139.get(1))), m::min(255.0, (p_6138.dg(q_6141)[2] * m_6139.get(2)))]));;
        }
        return o_6140.clone();
    }

    fn f_put_883(&self, x_6107: i64, y_6108: i64, c_6109: &Arr<f64>) {
        let mut y_2_8640: i64 = 0;
        y_2_8640 = y_6108;;
        if ((y_2_8640 >= 0) && (y_2_8640 < 15)) {
            self.g_BG_5995.set(((y_2_8640 * 22) + x_6107), c_6109.clone());;
        }
    }

    fn f_betta_882(&self, p_6084: &R<S29>, cx_6085: f64, cy_6086: f64, h_6087: f64, ph_6088: f64, rim_6089: &Arr<f64>, ra_6090: f64) {
        let mut x_6091: i64 = 0;
        let mut y_6092: i64 = 0;
        let mut i_6093: i64 = 0;
        let mut j_6094: i64 = 0;
        let mut u_6095: f64 = f64::NAN;
        let mut q_6096: f64 = f64::NAN;
        let mut n_6097: i64 = 0;
        let mut x0_6098: i64 = 0;
        let mut y0_6099: i64 = 0;
        let mut c_6100: Arr<f64> = <Arr<f64>>::u();
        let mut last_6101: i64 = 0;
        let mut mid_6102: f64 = f64::NAN;
        let mut up_6103: f64 = f64::NAN;
        let mut r_6105: f64 = f64::NAN;
        let mut i_2_8618: i64 = 0;
        let mut i_3_8619: i64 = 0;
        let mut i_4_8620: i64 = 0;
        let mut x_2_8621: i64 = 0;
        let mut u_3_8623: f64 = f64::NAN;
        let mut u_4_8624: i64 = 0;
        let mut r_3_8626: f64 = f64::NAN;
        let mut y_3_8630: i64 = 0;
        let mut y_4_8631: i64 = 0;
        let mut q_3_8633: f64 = f64::NAN;
        let mut j_3_8635: i64 = 0;
        let mut j_4_8636: i64 = 0;
        let mut c_3_8638: Arr<f64> = <Arr<f64>>::u();
        i_6093 = 0;;
        'l1: while (i_6093 < (22 * 15)) {
            self.g_BG_5995.set(i_6093, <Arr<f64>>::u());;
            i_6093 = i_6093 + 1;
        }
        x_6091 = 0;;
        'l2: while (x_6091 < 11) {
            u_6095 = (((10 - x_6091) as f64) / 10.0);;
            r_6105 = (m::sin((ph_6088 - (u_6095 * 3.0))) * u_6095);;
            mid_6102 = ((7.0 + (u_6095 * 0.9)) + (r_6105 * 1.2));;
            up_6103 = (1.2 + (3.1 * m::pow(u_6095, 0.75)));;
            y_6092 = i64f(m::round((mid_6102 - up_6103)));;
            'l3: while (y_6092 <= i64f(m::round((mid_6102 + up_6103)))) {
                'c3: {
                    q_6096 = (((y_6092 as f64) - mid_6102) / up_6103);;
                    if ((x_6091 < 2) && (m::abs(q_6096) < (0.42 - ((x_6091 as f64) * 0.25)))) {
                        break 'c3;
                    }
                    self.f_put_883(x_6091, y_6092, &(if (u_6095 < 0.16) { p_6084.d[5].get() } else { (if (u_6095 < 0.36) { p_6084.d[6].get() } else { (if ((m::abs(q_6096) < 0.16) || (m::abs(q_6096) > 0.8)) { p_6084.d[7].get() } else { p_6084.d[8].get() }) }) }));
                }
                y_6092 = y_6092 + 1;
            }
            x_6091 = x_6091 + 1;
        }
        x_2_8621 = 10;;
        'l4: while (x_2_8621 < 17) {
            u_3_8623 = (((16 - x_2_8621) as f64) / 6.0);;
            r_3_8626 = ((m::sin(((ph_6088 + 1.0) - (u_3_8623 * 2.0))) * 0.5) * u_3_8623);;
            i_2_8618 = i64f(m::round(((4.0 - (2.7 * m::sqrt(u_3_8623))) + r_3_8626)));;
            y_3_8630 = i_2_8618;;
            'l5: while (y_3_8630 < 6) {
                self.f_put_883(x_2_8621, y_3_8630, &(if (y_3_8630 == i_2_8618) { p_6084.d[7].get() } else { p_6084.d[6].get() }));
                y_3_8630 = y_3_8630 + 1;
            }
            j_6094 = i64f(m::round(((10.0 + (2.3 * m::sqrt(u_3_8623))) + r_3_8626)));;
            y_4_8631 = 9;;
            'l6: while (y_4_8631 <= j_6094) {
                self.f_put_883(x_2_8621, y_4_8631, &(if (y_4_8631 == j_6094) { p_6084.d[7].get() } else { p_6084.d[6].get() }));
                y_4_8631 = y_4_8631 + 1;
            }
            x_2_8621 = x_2_8621 + 1;
        }
        j_3_8635 = 0;;
        'l7: while (j_3_8635 < 7) {
            i_3_8619 = 0;;
            'l8: while (i_3_8619 < 13) {
                c_6100 = p_6084.dg(self.st.char_at(self.g_BBOD_5992.get(j_3_8635), (i_3_8619 as f64)));;
                if c_6100.clone().some() {
                    self.f_put_883((9 + i_3_8619), (4 + j_3_8635), &c_6100);
                }
                i_3_8619 = i_3_8619 + 1;
            }
            j_3_8635 = j_3_8635 + 1;
        }
        q_3_8633 = (0.4 + (0.6 * self.f_clamp_2_0(((m::abs(h_6087) - 0.12) / 0.88), 0, 1)));;
        n_6097 = i64f(m::round((22.0 * q_3_8633)));;
        x0_6098 = i64f(m::round((cx_6085 - ((n_6097 as f64) / 2.0))));;
        y0_6099 = i64f(m::round((cy_6086 - (15.0 / 2.0))));;
        j_4_8636 = 0;;
        'l9: while (j_4_8636 < 15) {
            last_6101 = (-1);;
            i_4_8620 = 0;;
            'l10: while (i_4_8620 < n_6097) {
                u_4_8624 = (22 - 1).min(i64f(m::floor((((((if (h_6087 > 0.0) { i_4_8620 } else { ((n_6097 - 1) - i_4_8620) }) as f64) + 0.5) / (n_6097 as f64)) * 22.0))));;
                c_3_8638 = self.g_BG_5995.get(((j_4_8636 * 22) + u_4_8624));;
                if c_3_8638.clone().some() {
                    self.f_span_616_1(((x0_6098 + i_4_8620) as f64), (((x0_6098 + i_4_8620) + 1) as f64), (y0_6099 + j_4_8636), &c_3_8638, 1);
                    last_6101 = i_4_8620;;
                }
                i_4_8620 = i_4_8620 + 1;
            }
            if ((last_6101 >= 0) && (ra_6090 > 0.03)) {
                self.f_span_616_0(((x0_6098 + last_6101) as f64), (((x0_6098 + last_6101) + 1) as f64), (y0_6099 + j_4_8636), &rim_6089, ra_6090);
            }
            j_4_8636 = j_4_8636 + 1;
        }
    }

    fn f_fishes_904(&self, S_6381: &R<S6>, V_6382: &R<S10>, lay_6383: i64) {
        let mut i_6384: i64 = 0;
        let mut f_6385: R<S17> = <R<S17>>::u();
        let mut q_6387: R<S22> = <R<S22>>::u();
        let mut m2_6388: Arr<f64> = <Arr<f64>>::u();
        let mut hz_6389: Arr<f64> = <Arr<f64>>::u();
        let mut fo_6390: f64 = f64::NAN;
        let mut z_6391: f64 = f64::NAN;
        let mut tk_6395: Arr<f64> = <Arr<f64>>::u();
        let mut tr_6396: Arr<f64> = <Arr<f64>>::u();
        let mut tp_6397: R<S29> = <R<S29>>::u();
        let mut i_2_8820: i64 = 0;
        let mut f_3_8822: R<S17> = <R<S17>>::u();
        let mut z_3_8824: f64 = f64::NAN;
        m2_6388 = V_6382.lv_.get();
        hz_6389 = self.f_mix_615(&V_6382.wm_.get(), &V_6382.wt_.get(), 0.5);
        fo_6390 = S_6381.L_.r().d[1].get();
        tk_6395 = (V_6382.T_.get().f())(self, &(Arr::of(vec![40.0, 88.0, 216.0])), &(Arr::of(vec![80.0, 192.0, 255.0])), &(Arr::of(vec![88.0, 240.0, 255.0])));
        tr_6396 = (V_6382.T_.get().f())(self, &(Arr::of(vec![248.0, 56.0, 80.0])), &(Arr::of(vec![255.0, 80.0, 88.0])), &(Arr::of(vec![255.0, 88.0, 112.0])));
        tp_6397 = { let t0: Arr<f64> = tk_6395.clone(); let t1: Arr<f64> = tr_6396.clone(); let t2: Arr<f64> = self.f_mul_886(&Arr::of(vec![255.0, 255.0, 255.0]), &m2_6388); let t3: Arr<f64> = Arr::<f64>::of(vec![32.0, 16.0, 64.0]); let t4: Arr<f64> = self.f_mul_886(&Arr::of(vec![255.0, 255.0, 255.0]), &m2_6388); R::new(S29 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default(), ord: Ord_::of(vec![Sym(118), Sym(116), Sym(121), Sym(109), Sym(103)]) }) };
        i_6384 = 0;;
        'l1: while (i_6384 < 5) {
            'c1: {
                f_6385 = S_6381.T_.r().get(i_6384);;
                if (f_6385.lay_.get() != (lay_6383 as f64)) {
                    break 'c1;
                }
                z_6391 = ((f_6385.z_.get() * fo_6390) * 0.72);;
                self.f_body_884(&self.g_TET_5980.get(i_6384), &<Arr<Sym>>::u(), &self.f_pz_905(&tp_6397, z_6391, &hz_6389), f_6385.x_.get(), f_6385.y_.get(), (if (m::abs(f_6385.h_.get()) < 0.3) { (if (f_6385.d_.get() > 0.0) { 0.3 } else { (-0.3) }) } else { f_6385.h_.get() }), 2.0, (0.5 + (0.5 * m::sin((f_6385.w_.get() * 1.3)))), &V_6382.sun_.get(), (0.5 * V_6382.lo_.get()));
            }
            i_6384 = i_6384 + 1;
        }
        i_2_8820 = 3;;
        'l2: while (i_2_8820 >= 0) {
            'c2: {
                f_3_8822 = S_6381.F_.r().get(i_2_8820);;
                if (f_3_8822.lay_.get() != (lay_6383 as f64)) {
                    break 'c2;
                }
                q_6387 = self.g_FISH_5979.get(i_2_8820);;
                z_3_8824 = ((f_3_8822.z_.get() * fo_6390) * (if (i_2_8820 == 3) { 0.3 } else { 0.8 }));;
                if (i_2_8820 == 2) {
                    self.f_betta_882(&self.f_pz_905(&self.f_lit_885(&q_6387.p_.get(), &m2_6388), z_3_8824, &hz_6389), f_3_8822.x_.get(), (f_3_8822.y_.get() + (0.8 * m::sin(((S_6381.t_.get() * 0.9) + 4.0)))), f_3_8822.h_.get(), f_3_8822.w_.get(), &V_6382.sun_.get(), ((0.7 * V_6382.lo_.get()) + ((0.2 * V_6382.nF_.get()) * (1.0 - V_6382.la_.get()))));
                } else {
                    self.f_body_884(&q_6387.s_.get(), &q_6387.f_.get(), &self.f_pz_905(&self.f_lit_885(&q_6387.p_.get(), &m2_6388), z_3_8824, &hz_6389), f_3_8822.x_.get(), ((f_3_8822.y_.get() - ((if (i_2_8820 == 3) { 2 } else { 0 }) as f64)) + (if (i_2_8820 < 3) { (0.8 * m::sin(((S_6381.t_.get() * 0.9) + ((i_2_8820 * 2) as f64)))) } else { 0.0 })), f_3_8822.h_.get(), q_6387.tl_.get(), (0.5 + (0.5 * m::sin(f_3_8822.w_.get()))), &V_6382.sun_.get(), ((0.75 * V_6382.lo_.get()) + ((0.22 * V_6382.nF_.get()) * (1.0 - V_6382.la_.get()))));
                }
            }
            i_2_8820 = i_2_8820 - 1;
        }
    }

    fn f_chest_895(&self, S_6285: &R<S6>, V_6286: &R<S10>) {
        let mut m_6287: Arr<f64> = <Arr<f64>>::u();
        let mut a_6288: f64 = f64::NAN;
        let mut op_6289: f64 = f64::NAN;
        let mut c_6290: Arr<f64> = <Arr<f64>>::u();
        let mut d_6291: Arr<f64> = <Arr<f64>>::u();
        let mut g_6292: Arr<f64> = <Arr<f64>>::u();
        let mut y_6293: i64 = 0;
        let mut l_6294: i64 = 0;
        let mut op_2_8775: f64 = f64::NAN;
        m_6287 = V_6286.am_.get();
        a_6288 = S_6285.bub_.get();
        op_6289 = (self.f_smooth01_150(a_6288, 7.6, 8.4) + (if (a_6288 < 0.5) { 1.0 } else { (1.0 - self.f_smooth01_150(a_6288, 0.5, 1.6)) }));
        if ((a_6288 > 1.6) && (a_6288 < 7.6)) {
            op_6289 = 0.0;;
        }
        op_2_8775 = self.f_clamp_2_0(op_6289, 0, 1);;
        c_6290 = self.f_mul_886(&Arr::of(vec![216.0, 112.0, 88.0]), &m_6287);
        d_6291 = self.f_mul_886(&Arr::of(vec![168.0, 72.0, 96.0]), &m_6287);
        g_6292 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![255.0, 216.0, 80.0]), &m_6287), &V_6286.sun_.get(), (0.4 * V_6286.lo_.get()));
        y_6293 = 52;
        l_6294 = i64f(m::round((op_2_8775 * 2.0)));
        self.f_rect_618_0((45 - 5), (y_6293 - 4), 10, 4, &c_6290, f64::NAN);
        self.f_rect_618_0((45 - 5), (y_6293 - 4), 1, 4, &d_6291, f64::NAN);
        self.f_rect_618_0((45 - 3), (y_6293 - 4), 1, 4, &g_6292, f64::NAN);
        self.f_rect_618_0((45 + 2), (y_6293 - 4), 1, 4, &g_6292, f64::NAN);
        if (l_6294 != 0) {
            self.f_rect_618_0((45 - 4), ((y_6293 - 4) - l_6294), 8, l_6294, &self.f_mul_886(&Arr::of(vec![88.0, 48.0, 88.0]), &m_6287), f64::NAN);
            self.f_hl_619_0((45 - 3), (y_6293 - 5), 6, &g_6292, f64::NAN);
        }
        self.f_rect_618_0((45 - 5), ((y_6293 - 6) - l_6294), 10, 2, &c_6290, f64::NAN);
        self.f_hl_619_0((45 - 4), ((y_6293 - 7) - l_6294), 8, &self.f_mix_615(&c_6290, &Arr::of(vec![255.0, 255.0, 255.0]), 0.25), f64::NAN);
        self.f_rect_618_0((45 - 3), ((y_6293 - 7) - l_6294), 1, 3, &g_6292, f64::NAN);
        self.f_rect_618_0((45 + 2), ((y_6293 - 7) - l_6294), 1, 3, &g_6292, f64::NAN);
        if !(l_6294 != 0) {
            self.f_px_617_1(45, (y_6293 - 4), &g_6292, f64::NAN);
        }
    }

    fn f_bubbles_896(&self, S_6295: &R<S6>, V_6296: &R<S10>) {
        let mut L_6297: R<S15> = <R<S15>>::u();
        let mut t_6298: f64 = f64::NAN;
        let mut i_6299: i64 = 0;
        let mut u_6300: f64 = f64::NAN;
        let mut x_6301: f64 = f64::NAN;
        let mut y_6302: f64 = f64::NAN;
        let mut wh_6303: Arr<f64> = <Arr<f64>>::u();
        let mut bend_6304: f64 = f64::NAN;
        let mut a_6305: f64 = f64::NAN;
        let mut j_6306: i64 = 0;
        let mut xx_6307: f64 = f64::NAN;
        let mut i_2_8776: i64 = 0;
        let mut u_3_8778: f64 = f64::NAN;
        let mut u_4_8779: f64 = f64::NAN;
        let mut y_3_8781: f64 = f64::NAN;
        let mut y_4_8782: i64 = 0;
        let mut y_5_8783: f64 = f64::NAN;
        let mut x_3_8785: i64 = 0;
        let mut x_4_8786: f64 = f64::NAN;
        let mut a_3_8788: f64 = f64::NAN;
        L_6297 = S_6295.L_.get();
        t_6298 = S_6295.t_.get();
        wh_6303 = self.f_mix_615(&Arr::of(vec![244.0, 255.0, 255.0]), &V_6296.sun_.get(), 0.25);
        bend_6304 = (if (L_6297.d[0].get() > 0.3) { (((L_6297.d[0].get() - 0.3) * 1.4) * (1.0 - (0.7 * V_6296.w_.r().get(11)))) } else { 0.0 });
        i_6299 = 0;;
        'l1: while (i_6299 < 6) {
            u_6300 = (((S_6295.bb_.get() * 0.14) + ((i_6299 as f64) / 6.0)) % 1.0);;
            y_6302 = (44.0 - (u_6300 * 34.0));;
            x_6301 = ((((45 + 1) as f64) + (m::sin(((u_6300 * 8.0) + ((i_6299 * 2) as f64))) * 1.3)) - (((bend_6304 * u_6300) * u_6300) * 26.0));;
            self.f_px_617_3(x_6301, y_6302, &wh_6303, 0.85);
            if ((i_6299 % 2) != 0) {
                self.f_px_617_3((x_6301 + 1.0), y_6302, &wh_6303, 0.6);
            }
            i_6299 = i_6299 + 1;
        }
        u_3_8778 = (S_6295.bub_.get() / 5.6);;
        if (u_3_8778 < 1.0) {
            y_3_8781 = (44.0 - (u_3_8778 * 34.0));;
            x_3_8785 = i64f(m::round(((((45 + 2) as f64) + (m::sin((u_3_8778 * 9.0)) * 1.6)) - (((bend_6304 * u_3_8778) * u_3_8778) * 20.0))));;
            y_4_8782 = i64f(m::round(y_3_8781));;
            self.f_hl_619_0((x_3_8785 - 1), (y_4_8782 - 2), 3, &wh_6303, 0.95);
            self.f_hl_619_0((x_3_8785 - 1), (y_4_8782 + 2), 3, &wh_6303, 0.8);
            self.f_vl_620_0((x_3_8785 - 2), (y_4_8782 - 1), 3, &wh_6303, 0.95);
            self.f_vl_620_0((x_3_8785 + 2), (y_4_8782 - 1), 3, &wh_6303, 0.8);
            self.f_px_617_2((x_3_8785 - 1), (y_4_8782 - 1), [255.0, 255.0, 255.0], f64::NAN);
            self.f_rect_618_0(x_3_8785, (y_4_8782 - 1), 2, 3, &wh_6303, 0.2);
        } else {
            if (u_3_8778 < 1.25) {
                a_6305 = ((u_3_8778 - 1.0) * 4.0);;
                self.f_hl_619_1(((((45 + 2) - 2) as f64) - (a_6305 * 4.0)), 10, 2, &wh_6303, (1.0 - a_6305));
                self.f_hl_619_1(((((45 + 2) + 2) as f64) + (a_6305 * 4.0)), 10, 2, &wh_6303, (1.0 - a_6305));
            }
        }
        a_3_8788 = L_6297.d[13].get();;
        if (a_3_8788 > 0.02) {
            i_2_8776 = 0;;
            'l2: while (i_2_8776 < 17) {
                x_4_8786 = (23.0 + ((i_2_8776 as f64) * 2.7));;
                if (((i_2_8776 as f64) / 17.0) > (a_3_8788 * 1.3)) {
                    break 'l2;
                }
                self.f_rect_618_1(x_4_8786, 50, 2, 1, &self.f_mul_886(&Arr::of(vec![88.0, 112.0, 168.0]), &V_6296.am_.get()), f64::NAN);
                j_6306 = 0;
                'l3: while (j_6306 < 6) {
                    'c3: {
                        u_4_8779 = ((((t_6298 * (0.34 + (0.07 * self.f_hsh_622_0(((i_2_8776 as f64) * 3.1))))) + ((j_6306 as f64) / 6.0)) + self.f_hsh_622_0(((i_2_8776 as f64) * 7.7))) % 1.0);;
                        if (u_4_8779 > (a_3_8788 * 1.15)) {
                            break 'c3;
                        }
                        y_5_8783 = (49.0 - (u_4_8779 * 39.0));;
                        xx_6307 = (x_4_8786 + (m::sin(((u_4_8779 * 7.0) + (i_2_8776 as f64))) * 0.8));
                        if (((i_2_8776 + j_6306) % 3) == 0) {
                            self.f_rect_618_6(xx_6307, y_5_8783, 2, 2, &wh_6303, 0.9);
                        } else {
                            self.f_px_617_3(xx_6307, y_5_8783, &wh_6303, 0.85);
                            self.f_px_617_3(xx_6307, (y_5_8783 + 1.0), &wh_6303, 0.4);
                        }
                    }
                    j_6306 = j_6306 + 1;
                }
                i_2_8776 = i_2_8776 + 1;
            }
            self.f_hl_619_2(23, 10, (46.0 * a_3_8788), &wh_6303, (0.7 * a_3_8788));
        }
    }

    fn f_glowTank_889(&self, la_6171: f64, lc1_6172: [f64; 3], lo_6173: f64, sc_6174: &Arr<f64>, he_6175: f64) {
        let l_g_LMAP_5974 = self.g_LMAP_5974.sl();
        let l_g_SMAP_5975 = self.g_SMAP_5975.sl();
        let l_g_HMAP_5976 = self.g_HMAP_5976.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6176: i64 = 0;
        let mut y_6177: i64 = 0;
        let mut i_6178: i64 = 0;
        let mut p_6179: i64 = 0;
        let mut a_6180: f64 = f64::NAN;
        let mut b_6181: f64 = f64::NAN;
        let mut h_6182: f64 = f64::NAN;
        let mut r_6183: f64 = f64::NAN;
        let mut g_6184: f64 = f64::NAN;
        let mut bl_6185: f64 = f64::NAN;
        let mut r2_6186: f64 = f64::NAN;
        let mut g2_6187: f64 = f64::NAN;
        let mut b2_6188: f64 = f64::NAN;
        let mut v_6189: f64 = f64::NAN;
        let mut u_6190: i64 = 0;
        let mut u_2_8666: i64 = 0;
        let mut u_3_8667: i64 = 0;
        let mut v_2_8669: f64 = f64::NAN;
        let mut v_3_8670: f64 = f64::NAN;
        r_6183 = (lc1_6172[0] * la_6171);
        g_6184 = (lc1_6172[1] * la_6171);
        bl_6185 = (lc1_6172[2] * la_6171);
        r2_6186 = (sc_6174.get(0) * lo_6173);
        g2_6187 = (sc_6174.get(1) * lo_6173);
        b2_6188 = (sc_6174.get(2) * lo_6173);
        if (((la_6171 + lo_6173) + he_6175) < 0.01) {
            return;
        }
        y_6177 = 7;;
        'l1: while (y_6177 < 57) {
            x_6176 = 3;; p_6179 = ((y_6177 * 128) + x_6176);; i_6178 = (p_6179 * 3);;
            'l2: while (x_6176 < 78) {
                a_6180 = l_g_LMAP_5974.get(p_6179);;
                b_6181 = l_g_SMAP_5975.get(p_6179);;
                h_6182 = (l_g_HMAP_5976.get(p_6179) * he_6175);;
                u_6190 = l_g_fb_5.geti(i_6178);;
                v_6189 = ((u_6190 as f64) + ((((a_6180 * r_6183) + (b_6181 * r2_6186)) + (150.0 * h_6182)) * (1.12 - ((u_6190 as f64) / 290.0))));;
                l_g_fb_5.set(i_6178, (if (v_6189 > 255.0) { 255.0 } else { v_6189 }));;
                u_2_8666 = l_g_fb_5.geti((i_6178 + 1));;
                v_2_8669 = ((u_2_8666 as f64) + ((((a_6180 * g_6184) + (b_6181 * g2_6187)) + (52.0 * h_6182)) * (1.12 - ((u_2_8666 as f64) / 290.0))));;
                l_g_fb_5.set((i_6178 + 1), (if (v_2_8669 > 255.0) { 255.0 } else { v_2_8669 }));;
                u_3_8667 = l_g_fb_5.geti((i_6178 + 2));;
                v_3_8670 = ((u_3_8667 as f64) + ((((a_6180 * bl_6185) + (b_6181 * b2_6188)) + (20.0 * h_6182)) * (1.12 - ((u_3_8667 as f64) / 290.0))));;
                l_g_fb_5.set((i_6178 + 2), (if (v_3_8670 > 255.0) { 255.0 } else { v_3_8670 }));;
                x_6176 = x_6176 + 1; p_6179 = p_6179 + 1; i_6178 = (i_6178 + 3);;
            }
            y_6177 = y_6177 + 1;
        }
    }

    fn f_rect_618_10(&self, x_4164: f64, y_4165: i64, w_4166: i64, h_4167: i64, c_4168: [f64; 3], a_4169: f64) {
        let mut c_4168 = c_4168;
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_7810: i64 = 0;
        let mut y_2_7811: i64 = 0;
        let mut w_2_7812: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_7810 = ((i32f((x_4164 + 512.0)) | i32i(0)) - 512);;
        y_2_7811 = ((i32i((y_4165 + 512)) | i32i(0)) - 512);;
        w_2_7812 = w_4166;;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_2((x_2_7810 as f64), ((x_2_7810 + w_2_7812) as f64), (y_2_7811 + j_4170), c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_hl_619_5(&self, x_4171: f64, y_4172: i64, w_4173: i64, c_4174: [f64; 3], a_4175: f64) {
        self.f_rect_618_10(x_4171, y_4172, w_4173, 1, c_4174, a_4175);
    }

    fn f_tank_906(&self, S_6402: &R<S6>, V_6403: &R<S10>) {
        let mut o_6404: [f64; 4] = <[f64; 4]>::u();
        let mut i_6405: i64 = 0;
        let mut x_6406: i64 = 0;
        let mut a_6408: R<S20> = <R<S20>>::u();
        let mut f_6409: f64 = f64::NAN;
        let mut i_3_8828: i64 = 0;
        let mut i_4_8829: i64 = 0;
        let mut a_3_8831: f64 = f64::NAN;
        let mut x_3_8833: f64 = f64::NAN;
        o_6404 = self.f_box_628(3, 7, (78 - 3), 50);
        f_6409 = S_6402.L_.r().d[1].get();
        self.f_waterBack_903(&S_6402, &V_6403);
        self.f_gravel_894(&S_6402, &V_6403);
        self.f_decor_891(&S_6402, &V_6403, 0);
        self.f_fishes_904(&S_6402, &V_6403, 1);
        self.f_decor_891(&S_6402, &V_6403, 1);
        if (f_6409 > 0.02) {
            i_6405 = 0;;
            'l1: while (i_6405 < 3) {
                self.f_band_888((((((i_6405 * 47) as f64) + (S_6402.t_.get() * (1.6 + ((i_6405 as f64) * 0.7)))) % 130.0) - 45.0), (20 + (i_6405 * 12)), 64, 10.0, &self.f_mix_615(&V_6403.wt_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.15 * V_6403.T3_.get()[0])), (0.3 * f_6409));
                i_6405 = i_6405 + 1;
            }
        }
        self.f_chest_895(&S_6402, &V_6403);
        self.f_bubbles_896(&S_6402, &V_6403);
        self.f_fishes_904(&S_6402, &V_6403, 0);
        i_3_8828 = 0;;
        'l2: while (i_3_8828 < S_6402.P_.r().len()) {
            a_6408 = S_6402.P_.r().get(i_3_8828);;
            if (a_6408.y_.get() >= 10.0) {
                self.f_rect_618_5(a_6408.x_.get(), a_6408.y_.get(), (if (a_6408.s_.get() > 0.5) { 2 } else { 1 }), 1, (if (a_6408.s_.get() > 0.3) { [255.0, 120.0, 72.0] } else { [255.0, 208.0, 80.0] }), f64::NAN);
            }
            i_3_8828 = i_3_8828 + 1;
        }
        a_3_8831 = (if (S_6402.L_.r().d[0].get() > 0.3) { (((S_6402.L_.r().d[0].get() - 0.3) * 1.43) * (1.0 - (0.65 * V_6403.w_.r().get(11)))) } else { 0.0 });;
        self.f_blade_893(4.0, 21.0, 1.5, &self.f_mul_886(&Arr::of(vec![88.0, 200.0, 136.0]), &V_6403.am_.get()), &self.f_mul_886(&Arr::of(vec![160.0, 236.0, 160.0]), &V_6403.am_.get()), (m::sin(((S_6402.g_.get() * 0.8) + 4.0)) - (a_3_8831 * 3.0)), (S_6402.g_.get() + 4.0));
        self.f_blade_893(9.0, 15.0, 1.7, &self.f_mul_886(&Arr::of(vec![60.0, 172.0, 128.0]), &V_6403.am_.get()), &self.f_mul_886(&Arr::of(vec![144.0, 224.0, 152.0]), &V_6403.am_.get()), (m::sin(((S_6402.g_.get() * 0.8) + 2.0)) - (a_3_8831 * 5.0)), (S_6402.g_.get() + 2.0));
        self.f_glowTank_889((V_6403.la_.get() * 0.5), [255.0, 214.0, 130.0], (V_6403.lo_.get() * 0.62), &V_6403.sun_.get(), (S_6402.L_.r().d[12].get() * (0.75 + (0.12 * m::sin((S_6402.t_.get() * 0.8))))));
        if (V_6403.fl_.get() > 0.02) {
            x_6406 = 0;;
            'l3: while (x_6406 < 30) {
                self.f_vl_620_2(((78 - 1) - x_6406), 10, 47, [232.0, 220.0, 255.0], ((0.3 * V_6403.fl_.get()) * (1.0 - ((x_6406 as f64) / 30.0))));
                x_6406 = x_6406 + 1;
            }
        }
        self.f_rect_618_0(3, 7, (78 - 3), (10 - 7), &self.f_mix_615(&self.f_mix_615(&V_6403.wal_.get(), &V_6403.wt_.get(), 0.35), &Arr::of(vec![255.0, 240.0, 184.0]), (0.6 * V_6403.la_.get())), f64::NAN);
        self.f_hl_619_0(3, 10, (78 - 3), &self.f_mix_615(&self.f_mix_615(&V_6403.wt_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6), &V_6403.sun_.get(), 0.35), f64::NAN);
        self.f_hl_619_4(3, (10 + 1), (78 - 3), [255.0, 255.0, 255.0], 0.16);
        i_4_8829 = 0;;
        'l4: while (i_4_8829 < 3) {
            x_3_8833 = (3.0 + ((((i_4_8829 * 29) as f64) + (S_6402.g_.get() * 3.0)) % 75.0));;
            self.f_hl_619_5(x_3_8833, 10, 7, [255.0, 255.0, 255.0], 0.6);
            i_4_8829 = i_4_8829 + 1;
        }
        self.f_unbox_629(o_6404);
    }

    fn f_frame_907(&self, S_6410: &R<S6>, V_6411: &R<S10>) {
        let mut m_6412: Arr<f64> = <Arr<f64>>::u();
        let mut g_6413: Arr<f64> = <Arr<f64>>::u();
        let mut h_6414: Arr<f64> = <Arr<f64>>::u();
        let mut hl1_6415: Arr<f64> = <Arr<f64>>::u();
        let mut hd_6416: Arr<f64> = <Arr<f64>>::u();
        let mut i_6419: i64 = 0;
        let mut a_6420: R<S20> = <R<S20>>::u();
        let mut f_6421: i64 = 0;
        let mut a_3_8835: f64 = f64::NAN;
        m_6412 = V_6411.am_.get();
        g_6413 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![244.0, 255.0, 255.0]), &m_6412), &V_6411.wt_.get(), 0.2);
        h_6414 = self.f_mul_886(&Arr::of(vec![240.0, 104.0, 108.0]), &m_6412);
        hl1_6415 = self.f_mix_615(&self.f_mul_886(&Arr::of(vec![255.0, 164.0, 152.0]), &m_6412), &V_6411.sun_.get(), (0.3 * V_6411.lo_.get()));
        hd_6416 = self.f_mul_886(&Arr::of(vec![200.0, 76.0, 96.0]), &m_6412);
        self.f_vl_620_0((3 - 1), 5, 52, &g_6413, f64::NAN);
        self.f_vl_620_0(78, 5, 52, &(if (V_6411.lo_.get() > 0.05) { self.f_mix_615(&g_6413, &V_6411.sun_.get(), (0.8 * V_6411.lo_.get())) } else { g_6413.clone() }), f64::NAN);
        self.f_hl_619_0((3 - 1), 57, ((78 - 3) + 2), &g_6413, f64::NAN);
        self.f_vl_620_2((3 + 2), 14, 18, [255.0, 255.0, 255.0], 0.25);
        self.f_vl_620_2((78 - 2), 22, 9, [255.0, 255.0, 255.0], 0.3);
        f_6421 = ((78 - 3) + 4);;
        self.f_rect_618_0((3 - 2), 2, f_6421, 5, &h_6414, f64::NAN);
        self.f_hl_619_0((3 - 1), 1, (f_6421 - 2), &hl1_6415, f64::NAN);
        self.f_hl_619_0((3 - 2), 2, f_6421, &self.f_mix_615(&h_6414, &hl1_6415, 0.5), f64::NAN);
        self.f_hl_619_0((3 - 2), 6, f_6421, &hd_6416, f64::NAN);
        self.f_vl_620_0(65, 2, 5, &hd_6416, f64::NAN);
        self.f_rect_618_0((3 + 3), 7, ((78 - 3) - 6), 1, &self.f_mix_615(&self.f_mix_615(&hd_6416, &Arr::of(vec![255.0, 248.0, 224.0]), 0.3), &Arr::of(vec![255.0, 242.0, 176.0]), V_6411.la_.get()), f64::NAN);
        i_6419 = 0;;
        'l1: while (i_6419 < S_6410.P_.r().len()) {
            a_6420 = S_6410.P_.r().get(i_6419);;
            if (a_6420.y_.get() < 10.0) {
                self.f_rect_618_5(a_6420.x_.get(), a_6420.y_.get(), (if (a_6420.s_.get() > 0.5) { 2 } else { 1 }), 1, (if (a_6420.s_.get() > 0.3) { [255.0, 120.0, 72.0] } else { [255.0, 208.0, 80.0] }), f64::NAN);
            }
            i_6419 = i_6419 + 1;
        }
        a_3_8835 = self.f_smooth01_150(S_6410.hy_.get(), 0.0, 1.0);;
        self.f_rect_618_0(68, 1, 10, 5, &self.f_mul_886(&Arr::of(vec![88.0, 120.0, 216.0]), &m_6412), f64::NAN);
        self.f_hl_619_0(69, 0, 8, &self.f_mul_886(&Arr::of(vec![136.0, 168.0, 240.0]), &m_6412), f64::NAN);
        self.f_hl_619_0(68, 1, 10, &self.f_mul_886(&Arr::of(vec![184.0, 208.0, 248.0]), &m_6412), f64::NAN);
        self.f_vl_620_0(77, 2, 4, &self.f_mul_886(&Arr::of(vec![60.0, 84.0, 168.0]), &m_6412), f64::NAN);
        self.f_rect_618_0(70, 2, 5, 2, &self.f_mul_886(&Arr::of(vec![255.0, 244.0, 216.0]), &m_6412), f64::NAN);
        self.f_hl_619_0(70, 3, 5, &self.f_mul_886(&Arr::of(vec![255.0, 144.0, 72.0]), &m_6412), f64::NAN);
        if (a_3_8835 > 0.0) {
            self.f_hl_619_0(69, 6, 8, &self.f_mul_886(&Arr::of(vec![64.0, 40.0, 56.0]), &m_6412), f64::NAN);
        }
        self.f_line_623(68.0, (6.0 + a_3_8835), (68.0 + (8.0 * m::cos((a_3_8835 * 1.35)))), ((6.0 + a_3_8835) + (6.0 * m::sin((a_3_8835 * 1.35)))), &self.f_mul_886(&Arr::of(vec![136.0, 168.0, 240.0]), &m_6412), 1.0);
    }

    fn f_cat_908(&self, S_6422: &R<S6>, V_6423: &R<S10>) {
        let mut K_6424: R<S18> = <R<S18>>::u();
        let mut m_6425: Arr<f64> = <Arr<f64>>::u();
        let mut m2_6426: Arr<f64> = <Arr<f64>>::u();
        let mut p_6427: R<S29> = <R<S29>>::u();
        let mut s_6428: Arr<Sym> = <Arr<Sym>>::u();
        let mut fr1_6429: Arr<Sym> = <Arr<Sym>>::u();
        let mut pose_6430: Sym = Sym(0);
        let mut y_6431: f64 = f64::NAN;
        let mut h_6432: f64 = f64::NAN;
        let mut bl_6433: bool = false;
        let mut by_6434: i64 = 0;
        let mut t_6435: f64 = f64::NAN;
        let mut bk_6436: Arr<f64> = <Arr<f64>>::u();
        let mut b2_6437: Arr<f64> = <Arr<f64>>::u();
        let mut b3_6438: Arr<f64> = <Arr<f64>>::u();
        let mut x_6439: f64 = f64::NAN;
        let mut i_6440: i64 = 0;
        let mut by_2_8836: f64 = f64::NAN;
        let mut x_3_8838: f64 = f64::NAN;
        let mut i_2_8839: i64 = 0;
        K_6424 = S_6422.K_.get();
        m_6425 = V_6423.am_.get();
        m2_6426 = V_6423.lv_.get();
        p_6427 = self.f_lit_885(&self.g_CP_5984, &m2_6426);
        fr1_6429 = self.g_CAT_5983.d[1].get();
        pose_6430 = K_6424.pose_.get();
        y_6431 = K_6424.y_.get();
        h_6432 = K_6424.h_.get();
        bl_6433 = ((S_6422.t_.get() % 5.3) < 0.18);
        by_6434 = 0;
        t_6435 = S_6422.t_.get();
        bk_6436 = self.f_mul_886(&Arr::of(vec![112.0, 96.0, 192.0]), &m_6425);
        b2_6437 = self.f_mul_886(&Arr::of(vec![168.0, 152.0, 232.0]), &m_6425);
        b3_6438 = self.f_mul_886(&Arr::of(vec![88.0, 72.0, 160.0]), &m_6425);
        p_6427.d[4].set((if (V_6423.nF_.get() > 0.5) { Arr::<f64>::of(vec![190.0, 240.0, 120.0]) } else { p_6427.d[4].get() }));;
        if bl_6433 {
            p_6427.d[4].set(p_6427.d[7].get());;
        }
        self.f_rect_618_0(101, 51, 17, 3, &b2_6437, f64::NAN);
        self.f_rect_618_0(103, 50, 13, 1, &b2_6437, f64::NAN);
        self.f_rect_618_0(103, 52, 13, 2, &self.f_mul_886(&Arr::of(vec![255.0, 208.0, 192.0]), &m_6425), f64::NAN);
        self.f_hl_619_0(105, 51, 9, &self.f_mul_886(&Arr::of(vec![255.0, 232.0, 220.0]), &m_6425), f64::NAN);
        if (K_6424.j_.get() >= 0.0) {
            s_6428 = self.g_CAT_5983.d[6].get();;
        } else {
            if (K_6424.land_.get() > 0.0) {
                s_6428 = self.g_CAT_5983.d[2].get();;
            } else {
                if (K_6424.tr_.get() > 0.0) {
                    s_6428 = (if (pose_6430 == K_6424.to_.get()) { self.g_CAT_5983.dg((if (pose_6430 == Sym(164)) { Sym(171) } else { pose_6430 })) } else { (if (K_6424.tr_.get() > 0.36) { self.g_CAT_5983.dg((if (pose_6430 == Sym(164)) { Sym(171) } else { pose_6430 })) } else { (if ((K_6424.tr_.get() > 0.14) || (K_6424.to_.get() == Sym(164))) { self.g_CAT_5983.d[2].get() } else { self.g_CAT_5983.dg(K_6424.to_.get()) }) }) });;
                } else {
                    s_6428 = (if (pose_6430 == Sym(164)) { (if (m::sin((K_6424.st_.get() * 3.0)) > 0.0) { self.g_CAT_5983.d[4].get() } else { self.g_CAT_5983.d[5].get() }) } else { self.g_CAT_5983.dg(pose_6430) });;
                }
            }
        }
        if ((K_6424.x_.get() > 101.0) && tr(K_6424.lv_.get())) {
            y_6431 = (y_6431 - 2.0);;
        }
        self.f_body_884(&s_6428, &(if (s_6428.clone().same(&(self.g_CAT_5983.d[6].get()))) { <Arr<Sym>>::u() } else { fr1_6429.clone() }), &p_6427, K_6424.x_.get(), (y_6431 - ((((if ((m::abs(h_6432) < 0.36) && !(s_6428.clone().same(&(self.g_CAT_5983.d[6].get())))) { fr1_6429.clone() } else { s_6428.clone() })).len() as f64) / 2.0)), (if (m::abs(h_6432) < 0.15) { 0.15 } else { h_6432 }), 0.0, 0.0, &V_6423.sun_.get(), ((0.8 * V_6423.lo_.get()) + (0.25 * V_6423.nF_.get())));
        if ((V_6423.lo_.get() > 0.3) || (V_6423.nF_.get() > 0.3)) {
            p_6427.d[2].set(p_6427.d[2].get());;
        }
        if (((((pose_6430 == Sym(137)) && (K_6424.tr_.get() <= 0.0)) && (K_6424.j_.get() < 0.0)) && !tr(K_6424.lv_.get())) && (h_6432 > 0.9)) {
            x_6439 = S_6422.now_.get();;
            {  let t0 = self.f_clamp_2_0(({ let t1 = S_6422.pw_.get(); if tr(t1) { t1 } else { 0.0 } } + (((if (x_6439 == 5.0) { 1 } else { (-1) }) as f64) * 0.06)), 0, 1); S_6422.pw_.set(t0); };
            by_2_8836 = (self.f_smooth01_150(m::sin((t_6435 * 1.1)), 0.1, 0.8) * S_6422.pw_.get());;
            if (by_2_8836 > 0.05) {
                self.f_line_623((K_6424.x_.get() + 3.0), (y_6431 - 5.0), ((K_6424.x_.get() + 5.0) + (by_2_8836 * 3.0)), ((y_6431 - 5.0) - (by_2_8836 * 5.0)), &p_6427.d[9].get(), f64::NAN);
                self.f_rect_618_6(((K_6424.x_.get() + 5.0) + (by_2_8836 * 3.0)), ((y_6431 - 6.0) - (by_2_8836 * 5.0)), 2, 2, &p_6427.d[2].get(), f64::NAN);
            }
        }
        if ((((pose_6430 == Sym(137)) && (K_6424.tr_.get() <= 0.0)) && (K_6424.j_.get() < 0.0)) && (m::abs(h_6432) > 0.9)) {
            x_3_8838 = (K_6424.x_.get() - (h_6432 * 6.0));;
            self.f_hl_619_0((i64f(m::round(x_3_8838)) - (if (h_6432 > 0.0) { 1 } else { 1 })), ((i64f(m::round(y_6431)) - 1) - (if (m::sin((t_6435 * 1.3)) > 0.3) { 1 } else { 0 })), 2, &p_6427.d[0].get(), f64::NAN);
        }
        i_6440 = 0;;
        'l1: while (i_6440 < 5) {
            self.f_hl_619_0((100 + (if (i_6440 > 3) { 1 } else { 0 })), (54 + i_6440), (19 - (if (i_6440 > 3) { 2 } else { 0 })), &(if (i_6440 == 0) { self.f_mix_615(&b2_6437, &V_6423.sun_.get(), (0.3 * V_6423.lo_.get())) } else { bk_6436.clone() }), f64::NAN);
            i_6440 = i_6440 + 1;
        }
        i_2_8839 = 0;
        'l2: while (i_2_8839 < 6) {
            self.f_rect_618_0((102 + (i_2_8839 * 3)), (55 + (i32i(i_2_8839) & i32i(1))), 1, 2, &b3_6438, f64::NAN);
            i_2_8839 = i_2_8839 + 1;
        }
    }

    fn f_anon_897(&self, c_6308: &R<S7>, o_6309: &R<S0>) {
        let mut k_6310: R<S9> = <R<S9>>::u();
        let mut dt_6311: f64 = f64::NAN;
        let mut S_6312: R<S6> = <R<S6>>::u();
        let mut now_6313: i64 = 0;
        let mut ph_6314: i64 = 0;
        let mut i_6315: i64 = 0;
        let mut q_6318: Sym = Sym(0);
        let mut a_6319: Arr<f64> = <Arr<f64>>::u();
        let mut V_6321: R<S10> = <R<S10>>::u();
        let mut act_6322: Arr<f64> = <Arr<f64>>::u();
        let mut sum_6323: f64 = f64::NAN;
        let mut nd_6324: f64 = f64::NAN;
        let mut nF_6325: f64 = f64::NAN;
        let mut T3_6326: [f64; 3] = <[f64; 3]>::u();
        let mut sf_6329: R<S11> = <R<S11>>::u();
        let mut q_3_8792: f64 = f64::NAN;
        let mut i_2_8793: i64 = 0;
        let mut i_3_8794: i64 = 0;
        let mut i_5_8796: i64 = 0;
        let mut a_2_8797: f64 = f64::NAN;
        k_6310 = self.f_wk_88(&c_6308, &o_6309);
        dt_6311 = k_6310.dt_.get();
        S_6312 = c_6308.st_.r().aqua_.get();
        now_6313 = { let x_ = o_6309.page_.get(); self.g_PG_5947.index_by(|y| *y == x_) };
        ph_6314 = (if (o_6309.tod_.get() == Sym(134)) { 1 } else { (if (o_6309.tod_.get() == Sym(135)) { 2 } else { 0 }) });
        V_6321 = R::new(S10 { T_: JC::new(<FnV<dyn Fn(&W, &Arr<f64>, &Arr<f64>, &Arr<f64>) -> Arr<f64> + '_>>::u()), T3_: Cell::new(<[f64; 3]>::u()), w_: JC::new(<Arr<f64>>::u()), nd_: Cell::new(f64::NAN), nF_: Cell::new(f64::NAN), dkk_: Cell::new(f64::NAN), s1_: JC::new(<Arr<f64>>::u()), s2_: JC::new(<Arr<f64>>::u()), s3_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Arr<f64>>::u()), wm_: JC::new(<Arr<f64>>::u()), wb_: JC::new(<Arr<f64>>::u()), sun_: JC::new(<Arr<f64>>::u()), lawn_: JC::new(<Arr<f64>>::u()), wal_: JC::new(<Arr<f64>>::u()), orb_: Cell::new(f64::NAN), lo_: Cell::new(f64::NAN), la_: Cell::new(f64::NAN), am_: JC::new(<Arr<f64>>::u()), a2_: JC::new(<Arr<f64>>::u()), lv_: JC::new(<Arr<f64>>::u()), hl_: Cell::new(f64::NAN), cg_: Cell::new(f64::NAN), fl_: Cell::new(f64::NAN), sf_: JC::new(<R<S11>>::u()) });
        if (now_6313 < 0) {
            now_6313 = (if (o_6309.wx_.get() == Sym(130)) { 11 } else { (if (o_6309.wx_.get() == Sym(131)) { 9 } else { (if (o_6309.wx_.get() == Sym(132)) { 5 } else { (if (o_6309.wind_.get() >= 20.0) { 2 } else { (if (o_6309.wx_.get() == Sym(136)) { 3 } else { 0 }) }) }) }) });;
        }
        if !S_6312.clone().some() {
            S_6312 = { let t0 = c_6308.st_.get(); let t1 = R::new(S6 { now_: Cell::new((now_6313 as f64)), ph_: Cell::new((ph_6314 as f64)), W_: JC::new(Arr::<f64>::of(vec![])), W1_: JC::new(Arr::<f64>::of(vec![])), ev_: Cell::new((ph_6314 as f64)), ch_: Cell::new(99.0), t_: Cell::new({ let t2 = k_6310.t_.get(); if tr(t2) { t2 } else { 0.0 } }), dt_: Cell::new(0.05), g_: Cell::new(0.0), L_: JC::new(R::new(S15 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() })), px_: Cell::new(40.0), bub_: Cell::new(3.0), bb_: Cell::new(0.0), goal_: JC::new(R::new(S16 { x_: Cell::new(f64::NAN), y_: Cell::new(f64::NAN), sp_: Cell::new(f64::NAN), fc_: Cell::new(f64::NAN), lay_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN), push_: Cell::new(f64::NAN) })), F_: JC::new(Arr::<R<S17>>::of(vec![])), T_: JC::new(Arr::<R<S17>>::of(vec![])), K_: JC::new(R::new(S18 { x_: Cell::new(91.0), y_: Cell::new(44.0), lv_: Cell::new(0.0), h_: Cell::new(1.0), pose_: Cell::new(Sym(137)), tr_: Cell::new(0.0), j_: Cell::new(-1.0), land_: Cell::new(0.0), st_: Cell::new(0.0), to_: Cell::new(Sym(137)) })), kt_: Cell::new(((if ((now_6313 == 2) && (ph_6314 < 2)) { 1 } else { 0 }) as f64)), D_: JC::new(R::new(S19 { x_: Cell::new(116.0), w_: Cell::new(0.0), n_: Cell::new(0.0), s_: Cell::new(0.0), p_: Cell::new(0.0), go_: Cell::new(0.0) })), hy_: Cell::new(0.0), fa_: Cell::new(0.0), P_: JC::new(Arr::<R<S20>>::of(vec![])), fz_: Cell::new(3.0), hl_: Cell::new(((if (ph_6314 != 0) { 1 } else { 0 }) as f64)), la_: Cell::new(0.0), sfr_: JC::new(<R<S11>>::u()), pw_: Cell::new(f64::NAN) }); t0.aqua_.set(t1.clone()); t1 };;
            let t3 = self.g_LV_5963.clone();
            'l1: for k_ in t3.ord.keys(&[Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151)]) {
                let on_ = match k_ { _ => t3.dg(k_).some() };
                if !on_ { continue; }
                q_6318 = k_;
                    S_6312.L_.r().ds(q_6318, self.g_LV_5963.dg(q_6318).get(now_6313));;
            }
            i_6315 = 0;;
            'l2: while (i_6315 < 12) {
                { let t4 = S_6312.W_.get(); let t5 = i_6315; let t6 = { let t7 = S_6312.W1_.get(); let t8 = i_6315; let t9 = ((if (i_6315 == now_6313) { 1 } else { 0 }) as f64); t7.set(t8, t9); t9 }; t4.set(t5, t6); };
                i_6315 = i_6315 + 1;
            }
            i_2_8793 = 0;;
            'l3: while (i_2_8793 < 5) {
                let _ = S_6312.F_.r().push(R::new(S17 { x_: Cell::new(((20 + (i_2_8793 * 11)) as f64)), y_: Cell::new(vg(&([38.0, 24.0, 32.0, 50.0, 18.0]), i_2_8793)), sp_: Cell::new((if (i_2_8793 < 4) { self.g_FISH_5979.at(i_2_8793).sp_.get() } else { 9.0 })), h_: Cell::new(1.0), d_: Cell::new(1.0), vx_: Cell::new(0.0), vy_: Cell::new(0.0), w_: Cell::new((i_2_8793 as f64)), z_: Cell::new(0.0), lay_: Cell::new(0.0), wx_: Cell::new(30.0), wy_: Cell::new(vg(&([38.0, 24.0, 32.0, 50.0, 18.0]), i_2_8793)), wt_: Cell::new(0.0), wn_: Cell::new((i_2_8793 as f64)), act_: Cell::new(Sym(1)), aw_: Cell::new(0.0) }));
                let _ = S_6312.T_.r().push(R::new(S17 { x_: Cell::new(((40 + (i_2_8793 * 5)) as f64)), y_: Cell::new(((18 + i_2_8793) as f64)), sp_: Cell::new(f64::NAN), h_: Cell::new(1.0), d_: Cell::new(1.0), vx_: Cell::new(0.0), vy_: Cell::new(0.0), w_: Cell::new(((i_2_8793 as f64) * 1.3)), z_: Cell::new(0.0), lay_: Cell::new(0.0), wx_: Cell::new(f64::NAN), wy_: Cell::new(f64::NAN), wt_: Cell::new(f64::NAN), wn_: Cell::new(f64::NAN), act_: Cell::new(Sym(0)), aw_: Cell::new(f64::NAN) }));
                i_2_8793 = i_2_8793 + 1;
            }
            i_3_8794 = 0;;
            'l4: while (i_3_8794 < 480) {
                self.f_step_881(&S_6312, 0.05);
                i_3_8794 = i_3_8794 + 1;
            }
            S_6312.ch_.set(99.0);;
        }
        if ((now_6313 as f64) != S_6312.now_.get()) {
            S_6312.now_.set((now_6313 as f64));;
            S_6312.ch_.set(0.0);;
        }
        S_6312.ph_.set((ph_6314 as f64));;
        self.f_step_881(&S_6312, dt_6311);
        {  let t10 = S_6312.bb_.get(); let t11 = (t10 + (if (now_6313 == 10) { 0.0 } else { (dt_6311 * (0.8 + (S_6312.L_.r().d[0].get() * 0.5))) })); S_6312.bb_.set(t11);  };
        q_3_8792 = (1.0 - m::exp(((-dt_6311) * 0.45)));;
        act_6322 = Arr::<f64>::of(vec![]);
        sum_6323 = 0.0;
        i_5_8796 = 0;;
        'l5: while (i_5_8796 < 12) {
            { let t12 = S_6312.W1_.get(); let t13 = i_5_8796; let t14 = t12.get(t13); let t15 = (t14 + ((((if (i_5_8796 == now_6313) { 1 } else { 0 }) as f64) - S_6312.W1_.r().get(i_5_8796)) * q_3_8792)); t12.set(t13, t15);  };
            { let t16 = S_6312.W_.get(); let t17 = i_5_8796; let t18 = t16.get(t17); let t19 = (t18 + ((S_6312.W1_.r().get(i_5_8796) - S_6312.W_.r().get(i_5_8796)) * q_3_8792)); t16.set(t17, t19);  };
            if (S_6312.W_.r().get(i_5_8796) > 0.004) {
                let _ = act_6322.push((i_5_8796 as f64));
                sum_6323 = (sum_6323 + S_6312.W_.r().get(i_5_8796));;
            }
            i_5_8796 = i_5_8796 + 1;
        }
        S_6312.ev_.set((if (S_6312.ev_.get() < (ph_6314 as f64)) { m::min((ph_6314 as f64), (S_6312.ev_.get() + (dt_6311 / 10.0))) } else { m::max((ph_6314 as f64), (S_6312.ev_.get() - (dt_6311 / ((if (S_6312.ev_.get() > 1.0) { 7 } else { 8 }) as f64)))) }));;
        nd_6324 = self.f_smooth01_150(S_6312.ev_.get(), 0.0, 1.0);
        nF_6325 = self.f_smooth01_150(S_6312.ev_.get(), 1.0, 2.0);
        T3_6326 = [(1.0 - nd_6324), (nd_6324 * (1.0 - nF_6325)), nF_6325];
        {  let t20 = { let T3_6326 = T3_6326.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>, &Arr<f64>, &Arr<f64>) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>, a1_: &Arr<f64>, a2_: &Arr<f64>| -> Arr<f64> { { let mut d_6342: Arr<f64> = a0_.clone(); let mut u_6343: Arr<f64> = a1_.clone(); let mut n_6344: Arr<f64> = a2_.clone();         let mut d_2_8802: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_8803: Arr<f64> = <Arr<f64>>::u();
        let mut n_2_8804: Arr<f64> = <Arr<f64>>::u();
        d_2_8802 = w_.f_C_1(&d_6342);;
        u_2_8803 = w_.f_C_1(&u_6343);;
        n_2_8804 = w_.f_C_1(&n_6344);;
        return Arr::<f64>::of(vec![(((d_2_8802.get(0) * T3_6326[0]) + (u_2_8803.get(0) * T3_6326[1])) + (n_2_8804.get(0) * T3_6326[2])), (((d_2_8802.get(1) * T3_6326[0]) + (u_2_8803.get(1) * T3_6326[1])) + (n_2_8804.get(1) * T3_6326[2])), (((d_2_8802.get(2) * T3_6326[0]) + (u_2_8803.get(2) * T3_6326[1])) + (n_2_8804.get(2) * T3_6326[2]))]);
 } }); FnV::of(r_) }; V_6321.T_.set(t20); };
        V_6321.T3_.set(T3_6326);;
        V_6321.w_.set(S_6312.W_.get());;
        V_6321.nd_.set(nd_6324);;
        V_6321.nF_.set(nF_6325);;
        V_6321.dkk_.set(T3_6326[1]);;
        {  let t21 = self.f_P_898(&self.g_SK1_5952, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.s1_.set(t21); };
        {  let t22 = self.f_P_898(&self.g_SK2_5953, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.s2_.set(t22); };
        {  let t23 = self.f_P_898(&self.g_SK3_5954, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.s3_.set(t23); };
        {  let t24 = self.f_P_898(&self.g_WT_5949, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.wt_.set(t24); };
        {  let t25 = self.f_P_898(&self.g_WM_5950, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.wm_.set(t25); };
        {  let t26 = self.f_P_898(&self.g_WB_5951, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.wb_.set(t26); };
        {  let t27 = self.f_P_898(&self.g_SUN_5957, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.sun_.set(t27); };
        {  let t28 = self.f_P_898(&self.g_LAWN_5958, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.lawn_.set(t28); };
        {  let t29 = self.f_P_898(&self.g_WAL_5955, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.wal_.set(t29); };
        {  let t30 = self.f_Q_899(&self.g_ORB_5962, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.orb_.set(t30); };
        {  let t31 = self.f_Q_899(&self.g_LOW_5960, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.lo_.set(t31); };
        {  let t32 = self.f_Q_899(&self.g_LMP_5961, &act_6322, &S_6312, sum_6323, T3_6326); V_6321.la_.set(t32); };
        a_6319 = self.f_P_898(&self.g_AMB_5956, &act_6322, &S_6312, sum_6323, T3_6326);;
        V_6321.am_.set(Arr::<f64>::of(vec![(a_6319.get(0) / 255.0), (a_6319.get(1) / 255.0), (a_6319.get(2) / 255.0)]));;
        V_6321.a2_.set(Arr::<f64>::of(vec![m::min(1.0, (V_6321.am_.r().get(0) * 1.2)), m::min(1.0, (V_6321.am_.r().get(1) * 1.2)), m::min(1.0, (V_6321.am_.r().get(2) * 1.2))]));;
        a_2_8797 = (((V_6321.am_.r().get(0) + V_6321.am_.r().get(1)) + V_6321.am_.r().get(2)) / 3.0);;
        V_6321.lv_.set(Arr::<f64>::of(vec![m::min(1.1, ((((V_6321.am_.r().get(0) * 0.4) + (a_2_8797 * 0.6)) * 1.32) + 0.06)), m::min(1.1, ((((V_6321.am_.r().get(1) * 0.5) + (a_2_8797 * 0.5)) * 1.22) + 0.02)), m::min(1.1, ((((V_6321.am_.r().get(2) * 0.7) + (a_2_8797 * 0.3)) * 1.12) + 0.02))]));;
        {  let t33 = self.f_clamp_2_0((S_6312.hl_.get() + (if ((ph_6314 != 0) && (S_6312.ev_.get() > 0.5)) { (dt_6311 / 1.5) } else { (if (ph_6314 != 0) { 0.0 } else { ((-dt_6311) / 1.5) }) })), 0, 1); S_6312.hl_.set(t33); };
        {  let t34 = m::max((S_6312.hl_.get() * (1.0 - (0.35 * S_6312.L_.r().d[1].get()))), ((self.f_Q_899(&self.g_LMP_5961, &act_6322, &S_6312, sum_6323, T3_6326) * 0.6) * T3_6326[0])); V_6321.hl_.set(t34); };
        {  let t35 = self.f_clamp_2_0((((nF_6325 * 0.9) + (V_6321.la_.get() * 0.4)) + (T3_6326[1] * 0.25)), 0, 1); V_6321.cg_.set(t35); };
        {  let t36 = (if (S_6312.fz_.get() < 0.4) { self.f_smooth01_150(S_6312.fz_.get(), 0.0, 0.4) } else { m::exp(((-(S_6312.fz_.get() - 0.4)) * 1.4)) }); V_6321.fl_.set(t36); };
        {  let t37 = V_6321.fl_.get(); let t38 = (t37 * self.f_clamp_2_0((S_6312.W_.r().get(11) * 0.6), 0, 1)); V_6321.fl_.set(t38);  };
        sf_6329 = { let t39 = S_6312.sfr_.get(); if t39.some() { t39 } else { {  let t40 = self.f_make_595(&R::new(S25 { id_: Cell::new(Sym(166)), x0_: Cell::new(84.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(44.0), top_: Cell::new(2.0), base_: Cell::new(18.0), ground_: Cell::new(30.0), light_: Cell::new(-1.0), from_: Cell::new(1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(67)), free_: Cell::new([((84 + 2) as f64), 126.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(167)) })); S_6312.sfr_.set(t40.clone()); t40 } } };
        let _ = self.f_step_599(&sf_6329, S_6312.W_.r().get(10), S_6312.t_.get());
        V_6321.sf_.set(sf_6329.clone());;
        V_6321.fl_.set(m::max(V_6321.fl_.get(), sf_6329.flash_.get()));;
        if (V_6321.fl_.get() < 0.01) {
            V_6321.fl_.set(0.0);;
        }
        self.f_room_901(&S_6312, &V_6321);
        self.f_outside_890(&S_6312, &V_6321);
        self.f_front_902(&S_6312, &V_6321);
        self.f_tank_906(&S_6312, &V_6321);
        self.f_frame_907(&S_6312, &V_6321);
        self.f_cat_908(&S_6312, &V_6321);
    }

    fn f___frame_911(&self, op_6442: f64, t_6443: f64, dt_6444: f64, tod_6445: Sym, wx_6446: Sym, wind_6447: f64, page_6448: Sym, haze_6449: f64, lights_6450: bool, k_6451: f64, tt_6452: f64, p_6453: f64) {
        let mut o_6454: R<S0> = <R<S0>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_910();
        }
        if (op_6442 == 9.0) {
            self.f_anon_611();
            self.g___c_310.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), aqua_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_6454 = R::new(S0 { tod_: Cell::new(tod_6445), wx_: Cell::new(wx_6446), wind_: Cell::new(wind_6447), haze_: Cell::new(haze_6449), lights_: Cell::new(lights_6450), future_: Cell::new(wx_6446), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6448) });
        self.g___c_310.t_.set(t_6443);;
        self.g___c_310.dt_.set(dt_6444);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_897(&self.g___c_310, &o_6454);
        self.f_noClip_19();
    }

    fn f_anon_876(&self) {
        let l_g_LMAP_5974 = self.g_LMAP_5974.sl();
        let l_g_SMAP_5975 = self.g_SMAP_5975.sl();
        let l_g_HMAP_5976 = self.g_HMAP_5976.sl();
        let mut x_6019: i64 = 0;
        let mut y_6020: i64 = 0;
        let mut i_6021: i64 = 0;
        let mut d_6022: i64 = 0;
        let mut hw_6023: f64 = f64::NAN;
        let mut u_6024: f64 = f64::NAN;
        let mut f_6025: f64 = f64::NAN;
        let mut c_6026: f64 = f64::NAN;
        let mut w_6027: f64 = f64::NAN;
        let mut r_6028: f64 = f64::NAN;
        let mut x_3_8581: i64 = 0;
        y_6020 = 7;;
        'l1: while (y_6020 < 57) {
            x_6019 = 3;;
            'l2: while (x_6019 < 78) {
                i_6021 = ((y_6020 * 128) + x_6019);;
                d_6022 = (y_6020 - 7);
                hw_6023 = (27.0 + ((d_6022 as f64) * 0.3));
                u_6024 = (m::abs(((x_6019 as f64) - 40.5)) / hw_6023);
                l_g_LMAP_5974.set(i_6021, (m::max(0.0, (1.0 - m::pow(u_6024, 3.0))) * m::pow((1.0 - ((d_6022 as f64) / 62.0)), 1.6)));;
                f_6025 = (((x_6019 - 3) as f64) / ((78 - 3) as f64));
                c_6026 = (21.0 + ((1.0 - f_6025) * 17.0));
                w_6027 = (9.0 + ((1.0 - f_6025) * 7.0));
                l_g_SMAP_5975.set(i_6021, (((m::pow(f_6025, 1.1) * 0.55) * m::exp((-(m::sq((((y_6020 as f64) - c_6026) / (w_6027 * 1.7))))))) + ((0.62 * m::exp((-(m::pow((((y_6020 as f64) - c_6026) / w_6027), 4.0))))) * (0.35 + (0.65 * f_6025)))));;
                r_6028 = (m::sq((((x_6019 - 19) as f64) / 24.0)) + m::sq((((y_6020 - 33) as f64) / 19.0)));
                l_g_HMAP_5976.set(i_6021, (if (r_6028 < 1.0) { ((1.0 - r_6028) * (1.0 - r_6028)) } else { 0.0 }));;
                x_6019 = x_6019 + 1;
            }
            y_6020 = y_6020 + 1;
        }
        x_3_8581 = 3;;
        'l3: while (x_3_8581 < 78) {
            let _ = self.g_GRV_5977.push((i64f(m::round(((51.0 + (0.7 * m::sin((((x_3_8581 as f64) * 0.13) + 1.0)))) + (0.5 * m::sin(((x_3_8581 as f64) * 0.31)))))) as f64));
            x_3_8581 = x_3_8581 + 1;
        }
    }

    fn f_anon_875(&self) {
        self.f_anon_876();
    }

    fn call0(&self, f_: u16) {
        match f_ {
            875 => { self.f_anon_875(); },
            _ => undef_fn(f_),
        }
    }
}
