// Converted from the JS world "cafepane" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("cafepane.bin");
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
    cafepane2_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), cafepane2_: Ld::ld(r) } } }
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
    sf_: JC<R<S17>>,
    lv_: JC<Arr<R<S19>>>,
    q_: JC<NMap<Arr<f64>>>,
    L_: JC<Arr<Ta<f64>>>,
    cl_: JC<Arr<R<S20>>>,
    dr_: Cell<f64>,
    tr_: JC<R<S21>>,
    la_: Cell<f64>,
    swy_: Cell<f64>,
    lh_: Cell<f64>,
    m_: JC<Ta<f32>>,
    pr_: Cell<f64>,
    rel_: Cell<f64>,
    pt_: Cell<f64>,
    fresh_: Cell<f64>,
    fall_: JC<Arr<R<S19>>>,
    snow_: JC<Arr<R<S19>>>,
    bd_: JC<Arr<R<S19>>>,
    sl_: JC<Arr<R<S19>>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { sf_: Ld::ld(r), lv_: Ld::ld(r), q_: Ld::ld(r), L_: Ld::ld(r), cl_: Ld::ld(r), dr_: Ld::ld(r), tr_: Ld::ld(r), la_: Ld::ld(r), swy_: Ld::ld(r), lh_: Ld::ld(r), m_: Ld::ld(r), pr_: Ld::ld(r), rel_: Ld::ld(r), pt_: Ld::ld(r), fresh_: Ld::ld(r), fall_: Ld::ld(r), snow_: Ld::ld(r), bd_: Ld::ld(r), sl_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S28>>,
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
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S10 {
    page_: Cell<Sym>,
    tn_: Cell<f64>,
    g_: JC<Ta<f64>>,
    lt_: JC<Ta<f64>>,
    s0_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    am_: JC<Arr<f64>>,
    ky_: JC<Arr<f64>>,
    rm_: JC<Arr<f64>>,
    fc_: JC<Arr<f64>>,
    du_: Cell<f64>,
    ni_: Cell<f64>,
    fg_: Cell<f64>,
    gu_: Cell<f64>,
    fl_: Cell<f64>,
    shw_: Cell<f64>,
    tx_: Cell<f64>,
    rum_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { page_: Ld::ld(r), tn_: Ld::ld(r), g_: Ld::ld(r), lt_: Ld::ld(r), s0_: Ld::ld(r), s1_: Ld::ld(r), am_: Ld::ld(r), ky_: Ld::ld(r), rm_: Ld::ld(r), fc_: Ld::ld(r), du_: Ld::ld(r), ni_: Ld::ld(r), fg_: Ld::ld(r), gu_: Ld::ld(r), fl_: Ld::ld(r), shw_: Ld::ld(r), tx_: Ld::ld(r), rum_: Ld::ld(r) } } }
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
static K_S12: [Sym; 3] = [Sym(252), Sym(140), Sym(139)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 252 => Some(0), 140 => Some(1), 139 => Some(2), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> R<S11> { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S11>) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S14 {
    c_: JC<Ta<f32>>,
    z_: JC<Ta<f32>>,
    d_: JC<Ta<f32>>,
    u_: JC<Ta<f32>>,
    n_: JC<Ta<f32>>,
    s_: JC<Ta<f32>>,
    w_: JC<Ta<u8>>,
    pos_: JC<Arr<f64>>,
    b_: JC<Arr<f64>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { c_: Ld::ld(r), z_: Ld::ld(r), d_: Ld::ld(r), u_: Ld::ld(r), n_: Ld::ld(r), s_: Ld::ld(r), w_: Ld::ld(r), pos_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S15 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<u8>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S16 {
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
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S17 {
    m_: JC<R<S18>>,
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
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S18 {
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
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S19 {
    on_: Cell<bool>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    a_: Cell<f64>,
    z_: Cell<f64>,
    b_: Cell<f64>,
    h_: Cell<f64>,
    sx_: Cell<f64>,
    r_: Cell<f64>,
    v_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { on_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), a_: Ld::ld(r), z_: Ld::ld(r), b_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), r_: Ld::ld(r), v_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S20 {
    x_: Cell<f64>,
    go_: Cell<bool>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), go_: Ld::ld(r) } } }
pub struct S21 {
    x_: Cell<f64>,
    d_: Cell<f64>,
    v_: Cell<f64>,
    w_: Cell<f64>,
    h_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { x_: Ld::ld(r), d_: Ld::ld(r), v_: Ld::ld(r), w_: Ld::ld(r), h_: Ld::ld(r) } } }
pub struct S22 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<Sym>; 12],
    x: Extra<Sym>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 12] = [Sym(133), Sym(253), Sym(254), Sym(255), Sym(256), Sym(132), Sym(257), Sym(258), Sym(259), Sym(131), Sym(260), Sym(130)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 253 => Some(1), 254 => Some(2), 255 => Some(3), 256 => Some(4), 132 => Some(5), 257 => Some(6), 258 => Some(7), 259 => Some(8), 131 => Some(9), 260 => Some(10), 130 => Some(11), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> Sym { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// C0 C1 C2 P0 P1 P2 W0 W1 W2 O0 O1 O2 F0 F1 F2 R0 R1 R2 D0 D1 D2 H0 H1 H2 E0 E1 E2 N0 N1 N2 G0 G1 G2 S0 S1 S2
    d: [Cell<Sym>; 36],
    x: Extra<Sym>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 36] = [Sym(261), Sym(158), Sym(160), Sym(262), Sym(263), Sym(264), Sym(265), Sym(266), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(275), Sym(276), Sym(277), Sym(164), Sym(166), Sym(278), Sym(279), Sym(280), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286), Sym(287), Sym(288), Sym(289), Sym(290), Sym(291), Sym(292)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 261 => Some(0), 158 => Some(1), 160 => Some(2), 262 => Some(3), 263 => Some(4), 264 => Some(5), 265 => Some(6), 266 => Some(7), 267 => Some(8), 268 => Some(9), 269 => Some(10), 270 => Some(11), 271 => Some(12), 272 => Some(13), 273 => Some(14), 274 => Some(15), 275 => Some(16), 276 => Some(17), 277 => Some(18), 164 => Some(19), 166 => Some(20), 278 => Some(21), 279 => Some(22), 280 => Some(23), 281 => Some(24), 282 => Some(25), 283 => Some(26), 284 => Some(27), 285 => Some(28), 286 => Some(29), 287 => Some(30), 288 => Some(31), 289 => Some(32), 290 => Some(33), 291 => Some(34), 292 => Some(35), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> Sym { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    /// C P W O F R D H E N G S
    d: [JC<Arr<f64>>; 12],
    x: Extra<Arr<f64>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// C0 P0 W0 H0 G0 N0 O0 F0 R0 D0 E0 S0 C1 P1 W1 O1 F1 R1 D1 H1 E1 N1 G1 S1 C2 P2 W2 O2 F2 R2 D2 H2 E2 N2 G2 S2
    d: [Cell<[f64; 6]>; 36],
    x: Extra<[f64; 6]>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 36] = [Sym(261), Sym(262), Sym(265), Sym(278), Sym(287), Sym(284), Sym(268), Sym(271), Sym(274), Sym(277), Sym(281), Sym(290), Sym(158), Sym(263), Sym(266), Sym(269), Sym(272), Sym(275), Sym(164), Sym(279), Sym(282), Sym(285), Sym(288), Sym(291), Sym(160), Sym(264), Sym(267), Sym(270), Sym(273), Sym(276), Sym(166), Sym(280), Sym(283), Sym(286), Sym(289), Sym(292)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 261 => Some(0), 262 => Some(1), 265 => Some(2), 278 => Some(3), 287 => Some(4), 284 => Some(5), 268 => Some(6), 271 => Some(7), 274 => Some(8), 277 => Some(9), 281 => Some(10), 290 => Some(11), 158 => Some(12), 263 => Some(13), 266 => Some(14), 269 => Some(15), 272 => Some(16), 275 => Some(17), 164 => Some(18), 279 => Some(19), 282 => Some(20), 285 => Some(21), 288 => Some(22), 291 => Some(23), 160 => Some(24), 264 => Some(25), 267 => Some(26), 270 => Some(27), 273 => Some(28), 276 => Some(29), 166 => Some(30), 280 => Some(31), 283 => Some(32), 286 => Some(33), 289 => Some(34), 292 => Some(35), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> [f64; 6] { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 6]) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S27 {
    p_: JC<Arr<f64>>,
    c_: JC<Arr<f64>>,
    w_: JC<Arr<f64>>,
    a_: JC<Arr<f64>>,
    b_: JC<Arr<f64>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { p_: Ld::ld(r), c_: Ld::ld(r), w_: Ld::ld(r), a_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S28 {
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_hc_7: NMap<[f64; 3]>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S12>,
    g_SKY_KEYS_85: Arr<R<S13>>,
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
    g_TT_6274: Cell<f64>,
    g_DT_6275: Cell<f64>,
    g_ST_6276: JC<R<S6>>,
    g_G0_6277: JC<R<S10>>,
    g_PAL_6285: R<S23>,
    g_PN_6287: NMap<Arr<f64>>,
    g_GR_6290: R<S24>,
    g_GN_6291: Arr<Sym>,
    g_LIT_6292: R<S25>,
    g_Q_6293: JC<R<S14>>,
    g_A7_6294: Arr<f64>,
    g_WINL_6300: Ta<f64>,
    g_CSH_6303: Ta<f64>,
    g_CA_6305: Arr<Sym>,
    g_CB_6306: Arr<Sym>,
    g_NT_6312: JC<Ta<f32>>,
    g_CR_6315: JC<Arr<R<S15>>>,
    g_V_6334: Ta<u8>,
    g_CO_6335: Ta<f64>,
    g_FR_6336: JC<Ta<f32>>,
    g_F2_6337: JC<Ta<f32>>,
    g_EDGE_6341: JC<Ta<f32>>,
    g_LV1_6348: Arr<Arr<Sym>>,
    g_ROOM_6355: JC<R<S27>>,
    g_OVER_6356: JC<R<S27>>,
    g_BR_6359: Arr<Arr<f64>>,
}
impl Core for W {
    const ID: &'static str = "cafepane";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_hc_7: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_TT_6274: Ld::ld(r), g_DT_6275: Ld::ld(r), g_ST_6276: Ld::ld(r), g_G0_6277: Ld::ld(r), g_PAL_6285: Ld::ld(r), g_PN_6287: Ld::ld(r), g_GR_6290: Ld::ld(r), g_GN_6291: Ld::ld(r), g_LIT_6292: Ld::ld(r), g_Q_6293: Ld::ld(r), g_A7_6294: Ld::ld(r), g_WINL_6300: Ld::ld(r), g_CSH_6303: Ld::ld(r), g_CA_6305: Ld::ld(r), g_CB_6306: Ld::ld(r), g_NT_6312: Ld::ld(r), g_CR_6315: Ld::ld(r), g_V_6334: Ld::ld(r), g_CO_6335: Ld::ld(r), g_FR_6336: Ld::ld(r), g_F2_6337: Ld::ld(r), g_EDGE_6341: Ld::ld(r), g_LV1_6348: Ld::ld(r), g_ROOM_6355: Ld::ld(r), g_OVER_6356: Ld::ld(r), g_BR_6359: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_986(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8289: i64 = 0;
        let mut k_3_8290: i64 = 0;
        let mut k_4_8291: i64 = 0;
        let mut i_2_8292: i64 = 0;
        let mut i_3_8293: i64 = 0;
        let mut i_4_8294: i64 = 0;
        let mut p_2_8299: i64 = 0;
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
        i_2_8292 = 0;;
        'l2: while (i_2_8292 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8292 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8292 = i_2_8292 + 1;
        }
        i_3_8293 = 0;;
        'l3: while (i_3_8293 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8293 = i_3_8293 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8294 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8294 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8294 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8294; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8294, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8294, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8289 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8294; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8289) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8290 = (H_3761.geti(i_4_8294) - p_3765);;
                    k_4_8291 = (if (k_3_8290 < (-1)) { 0 } else { (if (k_3_8290 < 0) { 1 } else { (if (k_3_8290 == 0) { 2 } else { (if (k_3_8290 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8299 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8294; let t6 = self.f_sym_594((4096 + (((p_2_8299 * 5) + k_4_8291) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_C_1_0(&self, h_315: [f64; 3]) -> [f64; 3] {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315;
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

    fn f_toLab_11(&self, c_339: [f64; 3]) -> [f64; 3] {
        let mut r_340: f64 = f64::NAN;
        let mut g_341: f64 = f64::NAN;
        let mut b_342: f64 = f64::NAN;
        let mut l_343: f64 = f64::NAN;
        let mut m_344: f64 = f64::NAN;
        let mut s_345: f64 = f64::NAN;
        let mut c_2_7143: [f64; 3] = <[f64; 3]>::u();
        c_2_7143 = self.f_C_1_0(c_339);;
        r_340 = self.f_lin_9(c_2_7143[0]);
        g_341 = self.f_lin_9(c_2_7143[1]);
        b_342 = self.f_lin_9(c_2_7143[2]);
        l_343 = m::cbrt((((0.4122214708 * r_340) + (0.5363325363 * g_341)) + (0.0514459929 * b_342)));
        m_344 = m::cbrt((((0.2119034982 * r_340) + (0.6806995451 * g_341)) + (0.1073969566 * b_342)));
        s_345 = m::cbrt((((0.0883024619 * r_340) + (0.2817188376 * g_341)) + (0.6299787005 * b_342)));
        return [(((0.2104542553 * l_343) + (0.793617785 * m_344)) - (0.0040720468 * s_345)), (((1.9779984951 * l_343) - (2.428592205 * m_344)) + (0.4505937099 * s_345)), (((0.0259040371 * l_343) + (0.7827717662 * m_344)) - (0.808675766 * s_345))];
    }

    fn f_labOf_13(&self, h_350: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_350);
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

    fn f_fromLab_12(&self, L_346: [f64; 3]) -> [f64; 3] {
        let mut l_347: f64 = f64::NAN;
        let mut m_348: f64 = f64::NAN;
        let mut s_349: f64 = f64::NAN;
        let mut l_2_7144: f64 = f64::NAN;
        let mut m_2_7145: f64 = f64::NAN;
        let mut s_2_7146: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7144 = ((l_347 * l_347) * l_347);;
        m_2_7145 = ((m_348 * m_348) * m_348);;
        s_2_7146 = ((s_349 * s_349) * s_349);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_7144) - (3.3077115913 * m_2_7145)) + (0.2309699292 * s_2_7146))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7144) + (2.6097574011 * m_2_7145)) - (0.3413193965 * s_2_7146))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7144) - (0.7034186147 * m_2_7145)) + (1.707614701 * s_2_7146))) as f64)];
    }

    fn f_mixLab_14(&self, a_351: [f64; 3], b_352: [f64; 3], t_353: f64) -> [f64; 3] {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(a_351);
        B_355 = self.f_labOf_13(b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<[f64; 3]> {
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
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_719: f64 = b0_;         return self.f_mixLab_14(k_716.at((i_717 - 1)).c_.r().getf(n_719), k_716.at(i_717).c_.r().getf(n_719), t_718);
 });
            }
            i_717 = i_717 + 1;
        }
        <Arr<[f64; 3]>>::u()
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_hsh_900_0(&self, n_6382: f64) -> f64 {
        let mut s_6383: f64 = f64::NAN;
        s_6383 = (m::sin(((n_6382 * 127.1) + 5.3)) * 43758.5453);
        return (s_6383 - (i64f(m::floor(s_6383)) as f64));
    }

    fn f_q_922(&self, i_6562: i64, j_6563: i64, px__6554: i64, py__6555: i64, s_6556: i64) -> f64 {
        return self.f_hsh_900_0((((((i_6562 as f64) % (px__6554 as f64)) * 3.17) + (((j_6563 as f64) % (py__6555 as f64)) * 57.3)) + (s_6556 as f64)));
    }

    fn f_lerp_3(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_v_921(&self, x_6552: f64, y_6553: f64, px__6554: i64, py__6555: i64, s_6556: i64) -> f64 {
        let mut a_6557: i64 = 0;
        let mut b_6558: i64 = 0;
        let mut u_6559: f64 = f64::NAN;
        let mut w_6560: f64 = f64::NAN;
        let mut u_2_9553: f64 = f64::NAN;
        let mut w_2_9554: f64 = f64::NAN;
        a_6557 = i64f(m::floor(x_6552));
        b_6558 = i64f(m::floor(y_6553));
        u_6559 = (x_6552 - (a_6557 as f64));
        w_6560 = (y_6553 - (b_6558 as f64));
        u_2_9553 = ((u_6559 * u_6559) * (3.0 - (2.0 * u_6559)));;
        w_2_9554 = ((w_6560 * w_6560) * (3.0 - (2.0 * w_6560)));;
        return self.f_lerp_3(self.f_lerp_3(self.f_q_922(a_6557, b_6558, px__6554, py__6555, s_6556), self.f_q_922((a_6557 + 1), b_6558, px__6554, py__6555, s_6556), u_2_9553), self.f_lerp_3(self.f_q_922(a_6557, (b_6558 + 1), px__6554, py__6555, s_6556), self.f_q_922((a_6557 + 1), (b_6558 + 1), px__6554, py__6555, s_6556), u_2_9553), w_2_9554);
    }

    fn f_buildNoise_920(&self) {
        let mut x_6548: i64 = 0;
        let mut y_6549: i64 = 0;
        let mut n_6550: i64 = 0;
        n_6550 = 0;
        self.g_NT_6312.set(Ta::<f32>::new(8192.0));;
        y_6549 = 0;;
        'l1: while (y_6549 < 64) {
            x_6548 = 0;;
            'l2: while (x_6548 < 128) {
                { let t0 = self.g_NT_6312.get(); let t1 = { let o_ = n_6550; n_6550 = o_ + 1; o_ }; let t2 = (((self.f_v_921(((x_6548 as f64) / 8.0), ((y_6549 as f64) / 8.0), 16, 8, 3) * 0.62) + (self.f_v_921(((x_6548 as f64) / 4.0), ((y_6549 as f64) / 4.0), 32, 16, 9) * 0.28)) + (self.f_v_921(((x_6548 as f64) / 2.0), ((y_6549 as f64) / 2.0), 64, 32, 17) * 0.1)); t0.set(t1, t2); };
                x_6548 = x_6548 + 1;
            }
            y_6549 = y_6549 + 1;
        }
    }

    fn f_at_908(&self, z_6422: f64, d_6423: f64, u_6424: f64, n_6425: f64) {
        self.g_A7_6294.set(0, z_6422);;
        self.g_A7_6294.set(1, d_6423);;
        self.g_A7_6294.set(2, u_6424);;
        self.g_A7_6294.set(3, n_6425);;
    }

    fn f_B_909_0(&self, x_6426: i64, y_6427: i64, w_6428: i64, h_6429: i64, c_6430: [f64; 3]) {
        let mut i_6431: i64 = 0;
        let mut j_6432: i64 = 0;
        let mut k_6433: i64 = 0;
        let mut c_2_9489: [f64; 3] = <[f64; 3]>::u();
        c_2_9489 = self.f_C_1_0(c_6430);;
        j_6432 = y_6427;;
        'l1: while (j_6432 < (y_6427 + h_6429)) {
            i_6431 = x_6426;;
            'l2: while (i_6431 < (x_6426 + w_6428)) {
                'c2: {
                    if ((((i_6431 < 4) || (i_6431 >= 97)) || (j_6432 < 2)) || (j_6432 >= 48)) {
                        break 'c2;
                    }
                    k_6433 = ((j_6432 * 128) + i_6431);;
                    self.g_Q_6293.r().c_.r().set((k_6433 * 3), c_2_9489[0]);;
                    self.g_Q_6293.r().c_.r().set(((k_6433 * 3) + 1), c_2_9489[1]);;
                    self.g_Q_6293.r().c_.r().set(((k_6433 * 3) + 2), c_2_9489[2]);;
                    self.g_Q_6293.r().z_.r().set(k_6433, self.g_A7_6294.get(0));;
                    self.g_Q_6293.r().d_.r().set(k_6433, self.g_A7_6294.get(1));;
                    self.g_Q_6293.r().u_.r().set(k_6433, self.g_A7_6294.get(2));;
                    self.g_Q_6293.r().n_.r().set(k_6433, self.g_A7_6294.get(3));;
                    self.g_Q_6293.r().s_.r().seti(k_6433, 9);;
                    self.g_Q_6293.r().w_.r().seti(k_6433, 0);;
                }
                i_6431 = i_6431 + 1;
            }
            j_6432 = j_6432 + 1;
        }
    }

    fn f_snowAt_910(&self, x_6434: i64, y_6435: i64, w_6436: i64, h_6437: i64, v_6438: f64) {
        let mut i_6439: i64 = 0;
        let mut j_6440: i64 = 0;
        j_6440 = y_6435;;
        'l1: while (j_6440 < (y_6435 + h_6437)) {
            i_6439 = x_6434;;
            'l2: while (i_6439 < (x_6434 + w_6436)) {
                if (((i_6439 >= 4) && (i_6439 < 97)) && (j_6440 < 48)) {
                    { let t0 = (self.g_Q_6293.r().s_.get()); let t1 = ((j_6440 * 128) + i_6439); let t2 = (v_6438 + (self.f_hsh_900_0((((i_6439 as f64) * 3.3) + (j_6440 as f64))) * 0.2)); t0.set(t1, t2); };
                }
                i_6439 = i_6439 + 1;
            }
            j_6440 = j_6440 + 1;
        }
    }

    fn f_windowAt_911_0(&self, x_6441: i64, y_6442: i64, w_6443: i64, h_6444: i64, id_6445: i64, sh_6446: [f64; 3]) {
        let mut i_6447: i64 = 0;
        let mut j_6448: i64 = 0;
        let mut sv_6449: [f64; 4] = <[f64; 4]>::u();
        sv_6449 = { let s_ = self.g_A7_6294.slice(f64::NAN, f64::NAN); [s_.get(0), s_.get(1), s_.get(2), s_.get(3)] };
        if sh_6446.some() {
            self.f_B_909_0((x_6441 - 1), y_6442, 1, h_6444, sh_6446);
            self.f_B_909_0((x_6441 + w_6443), y_6442, 1, h_6444, sh_6446);
        }
        self.f_at_908(sv_6449[0], (sv_6449[1] * 0.35), (sv_6449[2] * 0.6), (sv_6449[3] * 1.5));
        self.f_B_909_0(x_6441, y_6442, w_6443, h_6444, [128.0, 152.0, 196.0]);
        self.f_B_909_0(x_6441, y_6442, w_6443, 1, [168.0, 192.0, 224.0]);
        j_6448 = y_6442;;
        'l1: while (j_6448 < (y_6442 + h_6444)) {
            i_6447 = x_6441;;
            'l2: while (i_6447 < (x_6441 + w_6443)) {
                if ((i_6447 >= 4) && (i_6447 < 97)) {
                    self.g_Q_6293.r().w_.r().seti(((j_6448 * 128) + i_6447), id_6445);;
                }
                i_6447 = i_6447 + 1;
            }
            j_6448 = j_6448 + 1;
        }
        self.f_at_908(sv_6449[0], sv_6449[1], sv_6449[2], sv_6449[3]);
        self.f_B_909_0((x_6441 - 1), (y_6442 + h_6444), (w_6443 + 2), 1, [255.0, 244.0, 228.0]);
        self.f_snowAt_910((x_6441 - 1), (y_6442 + h_6444), (w_6443 + 2), 1, 0.35);
    }

    fn f_B_909_1(&self, x_6426: f64, y_6427: i64, w_6428: f64, h_6429: i64, c_6430: [f64; 3]) {
        let mut i_6431: f64 = f64::NAN;
        let mut j_6432: i64 = 0;
        let mut k_6433: f64 = f64::NAN;
        let mut c_2_9489: [f64; 3] = <[f64; 3]>::u();
        c_2_9489 = self.f_C_1_0(c_6430);;
        j_6432 = y_6427;;
        'l1: while (j_6432 < (y_6427 + h_6429)) {
            i_6431 = x_6426;;
            'l2: while (i_6431 < (x_6426 + w_6428)) {
                'c2: {
                    if ((((i_6431 < 4.0) || (i_6431 >= 97.0)) || (j_6432 < 2)) || (j_6432 >= 48)) {
                        break 'c2;
                    }
                    k_6433 = (((j_6432 * 128) as f64) + i_6431);;
                    self.g_Q_6293.r().c_.r().setf((k_6433 * 3.0), c_2_9489[0]);;
                    self.g_Q_6293.r().c_.r().setf(((k_6433 * 3.0) + 1.0), c_2_9489[1]);;
                    self.g_Q_6293.r().c_.r().setf(((k_6433 * 3.0) + 2.0), c_2_9489[2]);;
                    self.g_Q_6293.r().z_.r().setf(k_6433, self.g_A7_6294.get(0));;
                    self.g_Q_6293.r().d_.r().setf(k_6433, self.g_A7_6294.get(1));;
                    self.g_Q_6293.r().u_.r().setf(k_6433, self.g_A7_6294.get(2));;
                    self.g_Q_6293.r().n_.r().setf(k_6433, self.g_A7_6294.get(3));;
                    self.g_Q_6293.r().s_.r().setif(k_6433, 9);;
                    self.g_Q_6293.r().w_.r().setif(k_6433, 0);;
                }
                i_6431 = i_6431 + 1.0;
            }
            j_6432 = j_6432 + 1;
        }
    }

    fn f_B_909_2(&self, x_6426: i64, y_6427: i64, w_6428: f64, h_6429: i64, c_6430: [f64; 3]) {
        let mut i_6431: i64 = 0;
        let mut j_6432: i64 = 0;
        let mut k_6433: i64 = 0;
        let mut c_2_9489: [f64; 3] = <[f64; 3]>::u();
        c_2_9489 = self.f_C_1_0(c_6430);;
        j_6432 = y_6427;;
        'l1: while (j_6432 < (y_6427 + h_6429)) {
            i_6431 = x_6426;;
            'l2: while ((i_6431 as f64) < ((x_6426 as f64) + w_6428)) {
                'c2: {
                    if ((((i_6431 < 4) || (i_6431 >= 97)) || (j_6432 < 2)) || (j_6432 >= 48)) {
                        break 'c2;
                    }
                    k_6433 = ((j_6432 * 128) + i_6431);;
                    self.g_Q_6293.r().c_.r().set((k_6433 * 3), c_2_9489[0]);;
                    self.g_Q_6293.r().c_.r().set(((k_6433 * 3) + 1), c_2_9489[1]);;
                    self.g_Q_6293.r().c_.r().set(((k_6433 * 3) + 2), c_2_9489[2]);;
                    self.g_Q_6293.r().z_.r().set(k_6433, self.g_A7_6294.get(0));;
                    self.g_Q_6293.r().d_.r().set(k_6433, self.g_A7_6294.get(1));;
                    self.g_Q_6293.r().u_.r().set(k_6433, self.g_A7_6294.get(2));;
                    self.g_Q_6293.r().n_.r().set(k_6433, self.g_A7_6294.get(3));;
                    self.g_Q_6293.r().s_.r().seti(k_6433, 9);;
                    self.g_Q_6293.r().w_.r().seti(k_6433, 0);;
                }
                i_6431 = i_6431 + 1;
            }
            j_6432 = j_6432 + 1;
        }
    }

    fn f_B_909_3(&self, x_6426: f64, y_6427: i64, w_6428: i64, h_6429: i64, c_6430: [f64; 3]) {
        let mut i_6431: f64 = f64::NAN;
        let mut j_6432: i64 = 0;
        let mut k_6433: f64 = f64::NAN;
        let mut c_2_9489: [f64; 3] = <[f64; 3]>::u();
        c_2_9489 = self.f_C_1_0(c_6430);;
        j_6432 = y_6427;;
        'l1: while (j_6432 < (y_6427 + h_6429)) {
            i_6431 = x_6426;;
            'l2: while (i_6431 < (x_6426 + (w_6428 as f64))) {
                'c2: {
                    if ((((i_6431 < 4.0) || (i_6431 >= 97.0)) || (j_6432 < 2)) || (j_6432 >= 48)) {
                        break 'c2;
                    }
                    k_6433 = (((j_6432 * 128) as f64) + i_6431);;
                    self.g_Q_6293.r().c_.r().setf((k_6433 * 3.0), c_2_9489[0]);;
                    self.g_Q_6293.r().c_.r().setf(((k_6433 * 3.0) + 1.0), c_2_9489[1]);;
                    self.g_Q_6293.r().c_.r().setf(((k_6433 * 3.0) + 2.0), c_2_9489[2]);;
                    self.g_Q_6293.r().z_.r().setf(k_6433, self.g_A7_6294.get(0));;
                    self.g_Q_6293.r().d_.r().setf(k_6433, self.g_A7_6294.get(1));;
                    self.g_Q_6293.r().u_.r().setf(k_6433, self.g_A7_6294.get(2));;
                    self.g_Q_6293.r().n_.r().setf(k_6433, self.g_A7_6294.get(3));;
                    self.g_Q_6293.r().s_.r().setif(k_6433, 9);;
                    self.g_Q_6293.r().w_.r().setif(k_6433, 0);;
                }
                i_6431 = i_6431 + 1.0;
            }
            j_6432 = j_6432 + 1;
        }
    }

    fn f_hsh_900_1(&self, n_6382: i64) -> f64 {
        let mut s_6383: f64 = f64::NAN;
        s_6383 = (m::sin((((n_6382 as f64) * 127.1) + 5.3)) * 43758.5453);
        return (s_6383 - (i64f(m::floor(s_6383)) as f64));
    }

    fn f_buildSquare_912(&self) {
        let mut x_6450: i64 = 0;
        let mut y_6451: i64 = 0;
        let mut i_6452: f64 = f64::NAN;
        let mut q_6453: f64 = f64::NAN;
        let mut z_6454: f64 = f64::NAN;
        let mut k_6455: f64 = f64::NAN;
        let mut y_2_9494: i64 = 0;
        let mut y_3_9495: i64 = 0;
        let mut y_4_9496: i64 = 0;
        let mut y_5_9497: i64 = 0;
        let mut y_6_9498: i64 = 0;
        let mut y_7_9499: i64 = 0;
        let mut y_8_9500: i64 = 0;
        let mut x_3_9502: i64 = 0;
        let mut x_4_9503: i64 = 0;
        let mut x_5_9504: i64 = 0;
        let mut x_6_9505: i64 = 0;
        let mut x_7_9506: i64 = 0;
        let mut x_8_9507: i64 = 0;
        let mut x_9_9508: i64 = 0;
        let mut q_3_9510: f64 = f64::NAN;
        let mut q_4_9511: f64 = f64::NAN;
        let mut z_3_9513: bool = false;
        let mut i_3_9515: f64 = f64::NAN;
        let mut k_3_9517: bool = false;
        let mut k_4_9518: i64 = 0;
        self.g_Q_6293.set({ let t0: Ta<f32> = Ta::<f32>::new((((128 * 64) * 3) as f64)); let t1: Ta<f32> = (Ta::<f32>::new(((128 * 64) as f64))).fill(-1.0, f64::NAN, f64::NAN); let t2: Ta<f32> = Ta::<f32>::new(((128 * 64) as f64)); let t3: Ta<f32> = Ta::<f32>::new(((128 * 64) as f64)); let t4: Ta<f32> = Ta::<f32>::new(((128 * 64) as f64)); let t5: Ta<f32> = (Ta::<f32>::new(((128 * 64) as f64))).fill(9.0, f64::NAN, f64::NAN); let t6: Ta<u8> = Ta::<u8>::new(((128 * 64) as f64)); R::new(S14 { c_: JC::new(t0), z_: JC::new(t1), d_: JC::new(t2), u_: JC::new(t3), n_: JC::new(t4), s_: JC::new(t5), w_: JC::new(t6), pos_: JC::new(<Arr<f64>>::u()), b_: JC::new(<Arr<f64>>::u()) }) });;
        self.f_at_908(1.0, 0.6, 0.35, 0.3);
        self.f_B_909_0(57, 24, 8, 12, [184.0, 196.0, 224.0]);
        self.f_B_909_0(63, 27, 6, 9, [200.0, 200.0, 220.0]);
        self.f_B_909_0(69, 23, 9, 13, [192.0, 192.0, 220.0]);
        self.f_B_909_0(57, 23, 7, 1, [216.0, 168.0, 160.0]);
        self.f_B_909_0(70, 22, 7, 1, [208.0, 164.0, 164.0]);
        self.f_B_909_0(63, 26, 6, 1, [220.0, 176.0, 164.0]);
        self.f_snowAt_910(57, 22, 20, 2, 0.2);
        self.f_at_908(0.72, 0.8, 0.1, 0.25);
        self.f_B_909_0(4, 16, 18, 20, [240.0, 172.0, 160.0]);
        y_6451 = 0;;
        'l1: while (y_6451 < 2) {
            x_6450 = 0;;
            'l2: while (x_6450 < 3) {
                self.f_windowAt_911_0((6 + (x_6450 * 6)), (19 + (y_6451 * 8)), 2, 4, ((1 + x_6450) + (y_6451 * 3)), [92.0, 168.0, 144.0]);
                x_6450 = x_6450 + 1;
            }
            y_6451 = y_6451 + 1;
        }
        self.f_B_909_0(22, 18, 18, 18, [248.0, 220.0, 152.0]);
        y_2_9494 = 0;;
        'l3: while (y_2_9494 < 2) {
            x_3_9502 = 0;;
            'l4: while (x_3_9502 < 3) {
                self.f_windowAt_911_0((23 + (x_3_9502 * 5)), (20 + (y_2_9494 * 7)), 2, 4, ((8 + x_3_9502) + (y_2_9494 * 3)), [116.0, 164.0, 200.0]);
                x_3_9502 = x_3_9502 + 1;
            }
            y_2_9494 = y_2_9494 + 1;
        }
        self.f_B_909_0(40, 15, 17, 21, [180.0, 192.0, 236.0]);
        x_4_9503 = 0;;
        'l5: while (x_4_9503 < 3) {
            self.f_windowAt_911_0((43 + (x_4_9503 * 5)), 18, 2, 4, (15 + x_4_9503), [240.0, 240.0, 252.0]);
            x_4_9503 = x_4_9503 + 1;
        }
        self.f_B_909_0(40, 24, 17, 1, [232.0, 236.0, 252.0]);
        self.f_snowAt_910(40, 24, 17, 1, 0.4);
        self.f_at_908(0.72, 0.3, 0.1, 0.4);
        self.f_B_909_0(43, 28, 8, 7, [108.0, 128.0, 176.0]);
        self.f_B_909_0(52, 28, 3, 8, [224.0, 124.0, 104.0]);
        y_3_9495 = 28;;
        'l6: while (y_3_9495 < 35) {
            x_5_9504 = 43;;
            'l7: while (x_5_9504 < 51) {
                self.g_Q_6293.r().w_.r().seti(((y_3_9495 * 128) + x_5_9504), (if ((y_3_9495 == 34) || (x_5_9504 == 47)) { 24 } else { 20 }));;
                x_5_9504 = x_5_9504 + 1;
            }
            y_3_9495 = y_3_9495 + 1;
        }
        self.f_at_908(0.76, 0.3, 1.0, 0.6);
        self.f_B_909_0(57, 17, 3, 19, [164.0, 176.0, 220.0]);
        self.f_B_909_0(60, 19, 1, 17, [152.0, 164.0, 208.0]);
        self.f_at_908(0.72, 1.0, 0.45, 0.8);
        y_4_9496 = 0;;
        'l8: while (y_4_9496 < 4) {
            self.f_B_909_0(4, (12 + y_4_9496), (16 + (i32i(y_4_9496) >> (1 & 31))), 1, (if (y_4_9496 != 0) { [224.0, 140.0, 120.0] } else { [240.0, 168.0, 144.0] }));
            self.f_B_909_0((23 - (i32i(y_4_9496) >> (1 & 31))), (14 + y_4_9496), (16 + (i32i(y_4_9496) >> (1 & 31))), 1, (if (y_4_9496 != 0) { [140.0, 156.0, 204.0] } else { [168.0, 184.0, 220.0] }));
            self.f_B_909_0((42 - (i32i(y_4_9496) >> (1 & 31))), (11 + y_4_9496), (14 + (i32i(y_4_9496) >> (1 & 31))), 1, (if (y_4_9496 != 0) { [220.0, 132.0, 116.0] } else { [236.0, 164.0, 140.0] }));
            y_4_9496 = y_4_9496 + 1;
        }
        self.f_B_909_0(57, 14, 2, 3, [220.0, 132.0, 116.0]);
        self.f_B_909_0(26, 11, 3, 4, [224.0, 160.0, 140.0]);
        self.f_B_909_0(47, 8, 3, 4, [224.0, 168.0, 144.0]);
        self.f_snowAt_910(4, 12, 18, 3, 0.12);
        self.f_snowAt_910(22, 14, 18, 3, 0.12);
        self.f_snowAt_910(41, 11, 18, 3, 0.12);
        self.f_snowAt_910(26, 11, 3, 1, 0.1);
        self.f_snowAt_910(47, 8, 3, 1, 0.1);
        self.f_at_908(0.72, 0.15, 0.1, 0.1);
        self.f_B_909_0(4, 16, 18, 1, [200.0, 140.0, 140.0]);
        self.f_B_909_0(22, 18, 18, 1, [208.0, 180.0, 136.0]);
        self.f_B_909_0(40, 15, 17, 1, [148.0, 160.0, 204.0]);
        self.f_at_908(0.74, 0.8, 0.1, 0.25);
        self.f_B_909_0(90, 19, 7, 17, [176.0, 224.0, 196.0]);
        self.f_windowAt_911_0(92, 21, 2, 4, 21, [232.0, 156.0, 136.0]);
        self.f_windowAt_911_0(92, 28, 2, 4, 22, [232.0, 156.0, 136.0]);
        self.f_at_908(0.72, 0.95, 0.3, 0.7);
        self.f_B_909_0(85, 25, 12, 4, [220.0, 140.0, 128.0]);
        self.f_snowAt_910(85, 25, 12, 3, 0.12);
        self.f_at_908(0.72, 0.75, 0.1, 0.25);
        self.f_B_909_0(86, 29, 11, 7, [236.0, 216.0, 196.0]);
        self.f_B_909_0(75, 12, 11, 24, [244.0, 224.0, 200.0]);
        self.f_at_908(0.72, 0.4, 0.05, 0.1);
        self.f_B_909_0(83, 12, 3, 24, [224.0, 200.0, 188.0]);
        self.f_at_908(0.72, 0.4, 1.0, 0.8);
        self.f_B_909_0(75, 12, 1, 24, [244.0, 224.0, 200.0]);
        self.f_at_908(0.72, 0.9, 0.4, 0.6);
        self.f_B_909_0(74, 11, 13, 1, [255.0, 240.0, 220.0]);
        self.f_B_909_0(74, 22, 13, 1, [255.0, 240.0, 220.0]);
        self.f_snowAt_910(74, 11, 13, 1, 0.2);
        self.f_snowAt_910(74, 22, 13, 1, 0.3);
        self.f_at_908(0.72, 0.2, 0.2, 0.2);
        self.f_B_909_0(78, 25, 5, 5, [184.0, 164.0, 184.0]);
        self.f_B_909_0(79, 24, 3, 1, [184.0, 164.0, 184.0]);
        y_5_9497 = 0;;
        'l9: while (y_5_9497 < 8) {
            q_6453 = vg(&([0.0, 1.0, 1.0, 2.0, 3.0, 3.0, 4.0, 5.0]), y_5_9497);;
            self.f_at_908(0.72, 0.9, 0.35, 0.8);
            self.f_B_909_1((80.0 - q_6453), (3 + y_5_9497), ((q_6453 * 2.0) + 1.0), 1, [116.0, 200.0, 172.0]);
            self.f_at_908(0.72, 0.3, 0.1, 0.2);
            if tr(q_6453) {
                self.f_B_909_2(81, (3 + y_5_9497), q_6453, 1, [88.0, 168.0, 152.0]);
            }
            self.f_at_908(0.72, 1.0, 1.0, 0.9);
            self.f_B_909_3((80.0 - q_6453), (3 + y_5_9497), 1, 1, [156.0, 224.0, 196.0]);
            y_5_9497 = y_5_9497 + 1;
        }
        self.f_snowAt_910(75, 4, 6, 7, 0.45);
        self.f_at_908(0.72, 0.8, 0.2, 0.3);
        self.f_B_909_0(78, 13, 5, 7, [255.0, 250.0, 240.0]);
        self.f_B_909_0(77, 14, 7, 5, [255.0, 250.0, 240.0]);
        y_6_9498 = 13;;
        'l10: while (y_6_9498 < 20) {
            x_6_9505 = 77;;
            'l11: while (x_6_9505 < 84) {
                if (((y_6_9498 > 13) && (y_6_9498 < 19)) || ((x_6_9505 > 77) && (x_6_9505 < 83))) {
                    self.g_Q_6293.r().w_.r().seti(((y_6_9498 * 128) + x_6_9505), 30);;
                }
                x_6_9505 = x_6_9505 + 1;
            }
            y_6_9498 = y_6_9498 + 1;
        }
        self.f_at_908(0.72, 0.2, 0.1, 0.1);
        self.f_B_909_0(80, 14, 1, 3, [92.0, 84.0, 132.0]);
        self.f_B_909_0(81, 16, 2, 1, [92.0, 84.0, 132.0]);
        y_7_9499 = 36;;
        'l12: while (y_7_9499 < 48) {
            x_7_9506 = 4;;
            'l13: while (x_7_9506 < 97) {
                z_6454 = (((y_7_9499 - 34) as f64) / 12.0);;
                i_6452 = (((x_7_9506 - 67) as f64) / 27.0);;
                q_3_9510 = (((y_7_9499 - 42) as f64) / 6.4);;
                k_6455 = ((i_6452 * i_6452) + (q_3_9510 * q_3_9510));;
                self.f_at_908((0.6 - (((y_7_9499 - 36) as f64) * 0.045)), 0.85, m::exp((-(m::sq((((x_7_9506 - 67) as f64) / (4.0 + (((y_7_9499 - 36) as f64) * 1.9))))))), m::exp((-(m::sq(((((x_7_9506 - 67) - 3) as f64) / (6.0 + (((y_7_9499 - 36) as f64) * 2.4))))))));
                if (((((x_7_9506 > 40) && (x_7_9506 < 97)) && (y_7_9499 > 37)) && (m::abs((((x_7_9506 - 67) as f64) - (((y_7_9499 - 38) as f64) * 1.1))) < 14.0)) && (y_7_9499 > 45)) {
                    self.g_A7_6294.set(1, 0.35);;
                }
                self.f_B_909_0(x_7_9506, y_7_9499, 1, 1, (if (k_6455 < 1.0) { (if (k_6455 > 0.8) { [200.0, 184.0, 180.0] } else { [232.0, 216.0, 196.0] }) } else { (if (((y_7_9499 - 36) % 4) == 3) { [204.0, 184.0, 176.0] } else { [216.0, 200.0, 186.0] }) }));
                { let t7 = (self.g_Q_6293.r().s_.get()); let t8 = ((y_7_9499 * 128) + x_7_9506); let t9 = ((0.1 + (self.f_hsh_900_0((((x_7_9506 as f64) * 1.7) + ((y_7_9499 as f64) * 9.1))) * 0.35)) + (if (y_7_9499 < 39) { 0.12 } else { 0.0 })); t7.set(t8, t9); };
                x_7_9506 = x_7_9506 + 1;
            }
            y_7_9499 = y_7_9499 + 1;
        }
        self.f_at_908(0.6, 0.6, 0.8, 0.6);
        self.f_B_909_0(4, 36, 93, 1, [184.0, 168.0, 176.0]);
        self.f_B_909_0(4, 38, 93, 1, [168.0, 152.0, 168.0]);
        x_8_9507 = 4;;
        'l14: while (x_8_9507 < 97) {
            self.g_Q_6293.r().s_.r().set(((36 * 128) + x_8_9507), 0.7);;
            self.g_Q_6293.r().s_.r().set(((38 * 128) + x_8_9507), 0.75);;
            if ((x_8_9507 > 56) && (x_8_9507 < 78)) {
                self.g_Q_6293.r().u_.r().seti(((36 * 128) + x_8_9507), 1);;
            }
            x_8_9507 = x_8_9507 + 1;
        }
        y_8_9500 = (-4);;
        'l15: while (y_8_9500 <= 8) {
            x_9_9508 = (-17);;
            'l16: while (x_9_9508 <= 17) {
                'c16: {
                    i_3_9515 = ((x_9_9508 as f64) / 16.6);;
                    q_4_9511 = ((y_8_9500 as f64) / 4.0);;
                    k_3_9517 = (((i_3_9515 * i_3_9515) + (q_4_9511 * q_4_9511)) < 1.0);;
                    z_3_9513 = ((((i_3_9515 * i_3_9515) + ((((y_8_9500 - 4) * (y_8_9500 - 4)) as f64) / 16.0)) < 1.0) || (((x_9_9508.abs() <= 16) && (y_8_9500 >= 0)) && (y_8_9500 <= 4)));;
                    if (!k_3_9517 && !z_3_9513) {
                        break 'c16;
                    }
                    self.f_at_908(0.3, (if (x_9_9508 < 4) { 0.8 } else { 0.35 }), (0.12 + (if (x_9_9508.abs() > 14) { 0.7 } else { 0.0 })), 0.4);
                    if k_3_9517 {
                        self.f_at_908(0.3, 1.0, 0.75, 0.9);
                        self.f_B_909_0((67 + x_9_9508), (39 + y_8_9500), 1, 1, [244.0, 232.0, 224.0]);
                        { let t10 = (self.g_Q_6293.r().s_.get()); let t11 = ((((39 + y_8_9500) * 128) + 67) + x_9_9508); let t12 = (0.1 + (self.f_hsh_900_1((x_9_9508 + (y_8_9500 * 7))) * 0.2)); t10.set(t11, t12); };
                    } else {
                        self.f_B_909_0((67 + x_9_9508), (39 + y_8_9500), 1, 1, (if (y_8_9500 > 6) { [176.0, 160.0, 172.0] } else { [212.0, 196.0, 196.0] }));
                    }
                }
                x_9_9508 = x_9_9508 + 1;
            }
            y_8_9500 = y_8_9500 + 1;
        }
        self.g_Q_6293.r().pos_.set(Arr::<f64>::of(vec![]));;
        k_4_9518 = 0;;
        'l17: while (k_4_9518 < (128 * 64)) {
            if (self.g_Q_6293.r().z_.r().get(k_4_9518) >= 0.0) {
                let _ = self.g_Q_6293.r().pos_.r().push((k_4_9518 as f64));
            }
            k_4_9518 = k_4_9518 + 1;
        }
        self.g_Q_6293.r().pos_.set(self.g_Q_6293.r().pos_.r().conv::<i32>());;
    }

    fn f_q_903(&self, i_6398: i64, j_6399: i64, s_6392: i64) -> f64 {
        return self.f_hsh_900_0(((((i_6398 as f64) * 3.17) + ((j_6399 as f64) * 57.3)) + ((s_6392 as f64) * 11.9)));
    }

    fn f_vn_902(&self, x_6390: f64, y_6391: f64, s_6392: i64) -> f64 {
        let mut a_6393: i64 = 0;
        let mut b_6394: i64 = 0;
        let mut u_6395: f64 = f64::NAN;
        let mut v_6396: f64 = f64::NAN;
        let mut u_2_9481: f64 = f64::NAN;
        let mut v_2_9482: f64 = f64::NAN;
        a_6393 = i64f(m::floor(x_6390));
        b_6394 = i64f(m::floor(y_6391));
        u_6395 = (x_6390 - (a_6393 as f64));
        v_6396 = (y_6391 - (b_6394 as f64));
        u_2_9481 = ((u_6395 * u_6395) * (3.0 - (2.0 * u_6395)));;
        v_2_9482 = ((v_6396 * v_6396) * (3.0 - (2.0 * v_6396)));;
        return self.f_lerp_3(self.f_lerp_3(self.f_q_903(a_6393, b_6394, s_6392), self.f_q_903((a_6393 + 1), b_6394, s_6392), u_2_9481), self.f_lerp_3(self.f_q_903(a_6393, (b_6394 + 1), s_6392), self.f_q_903((a_6393 + 1), (b_6394 + 1), s_6392), u_2_9481), v_2_9482);
    }

    fn f_put_939(&self, x_6734: f64, y_6735: f64, v_6736: f64) {
        let mut x_2_9673: i64 = 0;
        let mut y_2_9674: i64 = 0;
        x_2_9673 = i64f(m::round(x_6734));;
        y_2_9674 = i64f(m::round(y_6735));;
        if ((((x_2_9673 < 0) || (y_2_9674 < 0)) || (x_2_9673 >= 93)) || (y_2_9674 >= 46)) {
            return;
        }
        self.g_FR_6336.r().set(((y_2_9674 * 93) + x_2_9673), m::min(v_6736, self.g_FR_6336.r().get(((y_2_9674 * 93) + x_2_9673))));;
    }

    fn f_fern_940(&self, x_6737: f64, y_6738: f64, a_6739: f64, len_6740: i64, curl_6741: f64, t0_6742: f64) {
        let mut x_6737 = x_6737;
        let mut y_6738 = y_6738;
        let mut a_6739 = a_6739;
        let mut i_6743: i64 = 0;
        let mut k_6744: i64 = 0;
        let mut n_6745: i64 = 0;
        let mut v_6746: f64 = f64::NAN;
        let mut b_6747: f64 = f64::NAN;
        let mut sd_6748: i64 = 0;
        sd_6748 = 1;
        i_6743 = 0;;
        'l1: while (i_6743 < len_6740) {
            v_6746 = (t0_6742 + (((i_6743 as f64) / (len_6740 as f64)) * (0.94 - t0_6742)));;
            self.f_put_939(x_6737, y_6738, v_6746);
            if (((i_6743 % 2) == 1) && (i_6743 < (len_6740 - 2))) {
                n_6745 = (i64f(m::round((((1.0 - ((i_6743 as f64) / (len_6740 as f64))) * (len_6740 as f64)) * 0.32))) + 1);;
                b_6747 = (a_6739 + ((sd_6748 as f64) * 0.9));;
                k_6744 = 1;;
                'l2: while (k_6744 <= n_6745) {
                    self.f_put_939((x_6737 + (m::cos(b_6747) * (k_6744 as f64))), (y_6738 + (m::sin(b_6747) * (k_6744 as f64))), m::min(0.97, (v_6746 + ((k_6744 as f64) * 0.02))));
                    k_6744 = k_6744 + 1;
                }
                sd_6748 = (-sd_6748);;
            }
            a_6739 = (a_6739 + curl_6741);;
            x_6737 = (x_6737 + m::cos(a_6739));;
            y_6738 = (y_6738 + m::sin(a_6739));;
            i_6743 = i_6743 + 1;
        }
    }

    fn f_ferns_938(&self) {
        let mut x_6727: i64 = 0;
        let mut y_6728: i64 = 0;
        let mut i_6729: i64 = 0;
        let mut d_6730: f64 = f64::NAN;
        let mut q_6731: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        self.g_FR_6336.set((Ta::<f32>::new(((93 * 46) as f64))).fill(9.0, f64::NAN, f64::NAN));;
        self.g_F2_6337.set((Ta::<f32>::new(((93 * 46) as f64))).fill(9.0, f64::NAN, f64::NAN));;
        q_6731 = Arr::<[f64; 4]>::of(vec![[95.0, 34.0, 10.0, 0.0], [93.0, 0.0, 14.0, 0.1], [0.0, 46.0, 13.0, 0.05], [0.0, 22.0, 5.0, 0.2], [94.0, 20.0, 7.0, 0.2], [62.0, 48.0, 6.0, 0.3]]);;
        y_6728 = 0;;
        'l1: while (y_6728 < 46) {
            x_6727 = 0;;
            'l2: while (x_6727 < 93) {
                i_6729 = 0;;
                'l3: while (i_6729 < 6) {
                    d_6730 = ((m::sqrt((m::sq((((x_6727 as f64) - q_6731.at(i_6729)[0]) / 1.25)) + m::sq(((y_6728 as f64) - q_6731.at(i_6729)[1])))) / q_6731.at(i_6729)[2]) + ((self.f_vn_902(((x_6727 as f64) / 4.0), ((y_6728 as f64) / 4.0), 8) - 0.5) * 0.5));;
                    if (d_6730 < 1.0) {
                        self.g_F2_6337.r().set(((y_6728 * 93) + x_6727), m::min(self.g_F2_6337.r().get(((y_6728 * 93) + x_6727)), (q_6731.at(i_6729)[3] + (d_6730 * (0.72 - q_6731.at(i_6729)[3])))));;
                    }
                    i_6729 = i_6729 + 1;
                }
                x_6727 = x_6727 + 1;
            }
            y_6728 = y_6728 + 1;
        }
        self.f_fern_940(90.0, 27.0, (-2.75), 15, 0.05, 0.3);
        self.f_fern_940(91.0, 20.0, 2.7, 13, 0.06, 0.4);
        self.f_fern_940(80.0, 7.0, 2.75, 16, (-0.05), 0.35);
        self.f_fern_940(60.0, 45.0, (-2.2), 13, (-0.05), 0.4);
        self.f_fern_940(12.0, 38.0, (-0.95), 13, 0.05, 0.35);
        self.f_fern_940(3.0, 32.0, (-1.2), 12, 0.05, 0.45);
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_edges_943(&self) {
        let mut x_6770: i64 = 0;
        let mut y_6771: i64 = 0;
        let mut u_6772: f64 = f64::NAN;
        let mut v_6773: f64 = f64::NAN;
        let mut i_6774: i64 = 0;
        i_6774 = 0;
        self.g_EDGE_6341.set(Ta::<f32>::new(((93 * 46) as f64)));;
        y_6771 = 0;;
        'l1: while (y_6771 < 46) {
            x_6770 = 0;;
            'l2: while (x_6770 < 93) {
                u_6772 = (m::abs((((x_6770 as f64) / 93.0) - 0.5)) * 2.0);;
                v_6773 = ((y_6771 as f64) / 46.0);;
                { let t0 = self.g_EDGE_6341.get(); let t1 = { let o_ = i_6774; i_6774 = o_ + 1; o_ }; let t2 = self.f_clamp_2_1((((0.35 + ((u_6772 * u_6772) * 0.8)) + (m::pow((m::abs((v_6773 - 0.5)) * 2.0), 3.0) * 0.6)) - ((1.0 - u_6772) * 0.25)), 0, 1.25); t0.set(t1, t2); };
                x_6770 = x_6770 + 1;
            }
            y_6771 = y_6771 + 1;
        }
    }

    fn f_crown_924(&self, w_6566: i64, h_6567: i64, sd_6568: i64, bl_6569: &Arr<[f64; 4]>) -> R<S15> {
        let mut A_6570: Ta<u8> = <Ta<u8>>::u();
        let mut x_6571: i64 = 0;
        let mut y_6572: i64 = 0;
        let mut i_6573: i64 = 0;
        let mut d_6574: f64 = f64::NAN;
        let mut m_6575: f64 = f64::NAN;
        let mut u_6576: f64 = f64::NAN;
        let mut v_6577: f64 = f64::NAN;
        let mut k_6578: f64 = f64::NAN;
        let mut e_6579: f64 = f64::NAN;
        let mut best_6580: f64 = f64::NAN;
        A_6570 = Ta::<u8>::new(((w_6566 * h_6567) as f64));
        y_6572 = 0;;
        'l1: while (y_6572 < h_6567) {
            x_6571 = 0;;
            'l2: while (x_6571 < w_6566) {
                'c2: {
                    m_6575 = -9.0;;
                    best_6580 = 0.0;;
                    i_6573 = 0;;
                    'l3: while (i_6573 < bl_6569.len()) {
                        u_6576 = ((((x_6571 as f64) + 0.5) - bl_6569.at(i_6573)[0]) / bl_6569.at(i_6573)[2]);;
                        v_6577 = ((((y_6572 as f64) + 0.5) - bl_6569.at(i_6573)[1]) / bl_6569.at(i_6573)[3]);;
                        d_6574 = ((1.0 - (u_6576 * u_6576)) - (v_6577 * v_6577));;
                        if (d_6574 > m_6575) {
                            m_6575 = d_6574;;
                            best_6580 = (((-v_6577) * 0.8) - (u_6576 * 0.45));;
                        }
                        i_6573 = i_6573 + 1;
                    }
                    e_6579 = (m_6575 + ((self.f_vn_902(((x_6571 as f64) / 2.4), ((y_6572 as f64) / 2.0), sd_6568) - 0.5) * 1.1));;
                    if (e_6579 <= 0.0) {
                        break 'c2;
                    }
                    k_6578 = (best_6580 + ((self.f_vn_902(((x_6571 as f64) / 2.6), ((y_6572 as f64) / 1.8), (sd_6568 + 4)) - 0.5) * 1.5));;
                    A_6570.seti(((y_6572 * w_6566) + x_6571), (if (k_6578 > 0.5) { 1 } else { (if (k_6578 > 0.0) { 2 } else { (if (k_6578 > (-0.5)) { 3 } else { 4 }) }) }));;
                }
                x_6571 = x_6571 + 1;
            }
            y_6572 = y_6572 + 1;
        }
        return R::new(S15 { w_: Cell::new((w_6566 as f64)), h_: Cell::new((h_6567 as f64)), a_: JC::new(A_6570.clone()) });
    }

    fn f_trees_925(&self) {
        self.g_CR_6315.set(Arr::<R<S15>>::of(vec![self.f_crown_924(32, 21, 12, &Arr::<[f64; 4]>::of(vec![[14.0, 7.0, 11.0, 6.0], [7.0, 13.0, 8.0, 6.0], [22.0, 13.0, 9.0, 6.0], [13.0, 15.0, 9.0, 4.0]])), self.f_crown_924(24, 15, 31, &Arr::<[f64; 4]>::of(vec![[13.0, 5.0, 8.0, 5.0], [6.0, 9.0, 6.0, 4.0], [17.0, 10.0, 7.0, 4.0]]))]));;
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

    fn f_make_595(&self, c_3777: &R<S16>) -> R<S17> {
        let mut f_3778: R<S17> = <R<S17>>::u();
        f_3778 = R::new(S17 { m_: JC::new(<R<S18>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(137)) { 1.0 } else { (if (c_3777.size_.get() == Sym(135)) { 0.66 } else { (if (c_3777.size_.get() == Sym(138)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_grid_642(&self, n_4331: i64, fn_4332: u16) -> Arr<R<S19>> {
        let mut a_4333: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut i_4334: i64 = 0;
        a_4333 = Arr::<R<S19>>::of(vec![]);
        i_4334 = 0;
        'l1: while (i_4334 < n_4331) {
            let _ = a_4333.clone().push(self.call0(fn_4332, (i_4334 as f64)));
            i_4334 = i_4334 + 1;
        }
        return a_4333.clone();
    }

    fn f_newState_971(&self) -> R<S6> {
        return { let t0: R<S17> = self.f_make_595(&R::new(S16 { id_: Cell::new(Sym(134)), x0_: Cell::new(4.0), x1_: Cell::new(97.0), y0_: Cell::new(2.0), y1_: Cell::new(24.0), top_: Cell::new(2.0), base_: Cell::new(17.0), ground_: Cell::new(24.0), light_: Cell::new(1.0), from_: Cell::new(1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(136)), free_: Cell::new([57.0, 76.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(135)) })); let t1: Arr<R<S19>> = self.f_grid_642(6, 972); let t2: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t3: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u(); let t4: Arr<R<S20>> = Arr::<R<S20>>::of(vec![R::new(S20 { x_: Cell::new(f64::NAN), go_: Cell::new(false) }), R::new(S20 { x_: Cell::new(f64::NAN), go_: Cell::new(false) }), R::new(S20 { x_: Cell::new(f64::NAN), go_: Cell::new(false) })]); let t5: f64 = 1e-9; let t6: R<S21> = R::new(S21 { x_: Cell::new((60.0 + 1e-9)), d_: Cell::new(-1.0), v_: Cell::new((20.0 + 1e-9)), w_: Cell::new((4.0 + 1e-9)), h_: Cell::new(3.6) }); let t7: f64 = 1e-9; let t8: f64 = 1e-9; let t9: f64 = 1e-9; let t10: Ta<f32> = Ta::<f32>::new(((93 * 46) as f64)); let t11: f64 = (0.45 + 1e-9); let t12: f64 = 1e-9; let t13: f64 = 1e-9; let t14: f64 = 0.0; let t15: Arr<R<S19>> = self.f_grid_642(70, 973); let t16: Arr<R<S19>> = self.f_grid_642(64, 974); let t17: Arr<R<S19>> = self.f_grid_642(44, 975); let t18: Arr<R<S19>> = self.f_grid_642(13, 976); R::new(S6 { sf_: JC::new(t0), lv_: JC::new(t1), q_: JC::new(t2), L_: JC::new(t3), cl_: JC::new(t4), dr_: Cell::new(t5), tr_: JC::new(t6), la_: Cell::new(t7), swy_: Cell::new(t8), lh_: Cell::new(t9), m_: JC::new(t10), pr_: Cell::new(t11), rel_: Cell::new(t12), pt_: Cell::new(t13), fresh_: Cell::new(t14), fall_: JC::new(t15), snow_: JC::new(t16), bd_: JC::new(t17), sl_: JC::new(t18) }) };
    }

    fn f_C_1_1(&self, h_315: Sym) -> [f64; 3] {
        let mut c_316: [f64; 3] = <[f64; 3]>::u();
        let mut v_317: f64 = f64::NAN;
        c_316 = self.g_hc_7.get((h_315.0 as f64));
        if !c_316.some() {
            v_317 = self.st.parse_int(self.st.slice(h_315, 1.0, f64::NAN), 16 as u32);
            c_316 = { let t0 = h_315; let t1 = [((i32i((i32f(v_317) >> (16 & 31))) & i32i(255)) as f64), ((i32i((i32f(v_317) >> (8 & 31))) & i32i(255)) as f64), ((i32f(v_317) & i32i(255)) as f64)]; self.g_hc_7.set((t0.0 as f64), t1); t1 };;
        }
        return c_316;
    }

    fn f_PALN_905(&self, p_6418: Sym) -> Arr<f64> {
        let mut a_6419: Arr<f64> = <Arr<f64>>::u();
        if (self.g_PN_6287.get((p_6418.0 as f64))).some() {
            return self.g_PN_6287.get((p_6418.0 as f64));
        }
        a_6419 = Arr::<f64>::of(vec![]);
        (self.st.split(self.g_PAL_6285.dg(p_6418), Sym(34))).for_each(|b0_: Sym, b1_: i64| { let mut h_6420: Sym = b0_;         let mut h_2_9488: [f64; 3] = <[f64; 3]>::u();
        h_2_9488 = self.f_C_1_1(self.st.cat(Sym(37), h_6420));;
        let _ = { let t0 = a_6419.clone(); t0.push(h_2_9488[0]); t0.push(h_2_9488[1]); t0.push(h_2_9488[2]); t0.len() };
 });
        return { let t1 = p_6418; let t2 = a_6419.clone(); self.g_PN_6287.set((t1.0 as f64), t2.clone()); t2 };
    }

    fn f_es_970_0(&self, id_7026: Sym, v_7027: f64, r_7028: f64) -> f64 {
        let mut z_7029: Arr<f64> = <Arr<f64>>::u();
        let mut f_7030: f64 = f64::NAN;
        z_7029 = self.g_ST_6276.r().q_.r().get((id_7026.0 as f64));
        if !z_7029.clone().some() {
            z_7029 = { let t0 = (self.g_ST_6276.r().q_.get()); let t1 = id_7026; let t2 = Arr::<f64>::of(vec![(v_7027 + 1e-9), (v_7027 + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7030 = (1.0 - m::exp(((-self.g_DT_6275.get()) * { let t3 = r_7028; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7029.get(0); let t5 = (t4 + ((v_7027 - z_7029.get(0)) * f_7030)); z_7029.set(0, t5);  };
        {  let t6 = z_7029.get(1); let t7 = (t6 + ((z_7029.get(0) - z_7029.get(1)) * f_7030)); z_7029.set(1, t7);  };
        return z_7029.get(1);
    }

    fn f_pc_979(&self, n_7054: i64, Lg_7046: &Arr<Ta<f64>>) -> Arr<f64> {
        return Arr::<f64>::of(vec![Lg_7046.at(1).get((n_7054 * 3)), Lg_7046.at(1).get(((n_7054 * 3) + 1)), Lg_7046.at(1).get(((n_7054 * 3) + 2))]);
    }

    fn f_es_970_1(&self, id_7026: Sym, v_7027: i64, r_7028: f64) -> f64 {
        let mut z_7029: Arr<f64> = <Arr<f64>>::u();
        let mut f_7030: f64 = f64::NAN;
        z_7029 = self.g_ST_6276.r().q_.r().get((id_7026.0 as f64));
        if !z_7029.clone().some() {
            z_7029 = { let t0 = (self.g_ST_6276.r().q_.get()); let t1 = id_7026; let t2 = Arr::<f64>::of(vec![((v_7027 as f64) + 1e-9), ((v_7027 as f64) + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7030 = (1.0 - m::exp(((-self.g_DT_6275.get()) * { let t3 = r_7028; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7029.get(0); let t5 = (t4 + (((v_7027 as f64) - z_7029.get(0)) * f_7030)); z_7029.set(0, t5);  };
        {  let t6 = z_7029.get(1); let t7 = (t6 + ((z_7029.get(0) - z_7029.get(1)) * f_7030)); z_7029.set(1, t7);  };
        return z_7029.get(1);
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_gust_977(&self, z_7035: f64) -> f64 {
        let mut n_7036: i64 = 0;
        let mut p_7037: f64 = f64::NAN;
        n_7036 = i64f(m::floor((z_7035 / 7.0)));
        p_7037 = ((z_7035 / 7.0) - (n_7036 as f64));
        return ((self.f_smooth01_150(p_7037, 0.06, 0.3) * (1.0 - self.f_smooth01_150(p_7037, 0.5, 0.95))) * (0.75 + (0.25 * self.f_hsh_900_1(n_7036))));
    }

    fn f_es_970_2(&self, id_7026: Sym, v_7027: f64, r_7028: i64) -> f64 {
        let mut z_7029: Arr<f64> = <Arr<f64>>::u();
        let mut f_7030: f64 = f64::NAN;
        z_7029 = self.g_ST_6276.r().q_.r().get((id_7026.0 as f64));
        if !z_7029.clone().some() {
            z_7029 = { let t0 = (self.g_ST_6276.r().q_.get()); let t1 = id_7026; let t2 = Arr::<f64>::of(vec![(v_7027 + 1e-9), (v_7027 + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7030 = (1.0 - m::exp(((-self.g_DT_6275.get()) * { let t3 = (r_7028 as f64); if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7029.get(0); let t5 = (t4 + ((v_7027 - z_7029.get(0)) * f_7030)); z_7029.set(0, t5);  };
        {  let t6 = z_7029.get(1); let t7 = (t6 + ((z_7029.get(0) - z_7029.get(1)) * f_7030)); z_7029.set(1, t7);  };
        return z_7029.get(1);
    }

    fn f_ease_978(&self, page_7038: Sym, tn_7039: i64, first_7040: bool) -> R<S10> {
        let l_g_CSH_6303 = self.g_CSH_6303.sl();
        let l_g_WINL_6300 = self.g_WINL_6300.sl();
        let mut st_7041: R<S6> = <R<S6>>::u();
        let mut pg_7042: Sym = Sym(0);
        let mut i_7043: i64 = 0;
        let mut j_7044: f64 = f64::NAN;
        let mut tp_7045: Arr<f64> = <Arr<f64>>::u();
        let mut Lg_7046: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u();
        let mut f5_7047: f64 = f64::NAN;
        let mut g_7048: Ta<f64> = <Ta<f64>>::u();
        let mut gr_7049: Arr<f64> = <Arr<f64>>::u();
        let mut lt_7050: Ta<f64> = <Ta<f64>>::u();
        let mut t_7051: f64 = f64::NAN;
        let mut G_7053: R<S10> = <R<S10>>::u();
        let mut i_2_9829: i64 = 0;
        let mut i_3_9830: i64 = 0;
        let mut i_4_9831: i64 = 0;
        let mut i_5_9832: i64 = 0;
        let mut i_6_9833: i64 = 0;
        let mut j_3_9835: i64 = 0;
        st_7041 = self.g_ST_6276.get();
        pg_7042 = self.st.cat(page_7038, self.st.num((tn_7039 as f64)));
        tp_7045 = self.f_PALN_905(pg_7042);
        Lg_7046 = { let t0 = st_7041.L_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<Ta<f64>>::of(vec![Ta::<f64>::from(&tp_7045), Ta::<f64>::from(&tp_7045)]); st_7041.L_.set(t1.clone()); t1 } } };
        f5_7047 = (1.0 - m::exp(((-self.g_DT_6275.get()) * 0.5)));
        g_7048 = Ta::<f64>::new(20.0);
        gr_7049 = self.g_GR_6290.dg(page_7038);
        lt_7050 = Ta::<f64>::new(6.0);
        t_7051 = self.g_TT_6274.get();
        i_7043 = 0;;
        'l1: while (i_7043 < 18) {
            { let t2 = Lg_7046.get(0); let t3 = i_7043; let t4 = t2.get(t3); let t5 = (t4 + ((tp_7045.get(i_7043) - Lg_7046.at(0).get(i_7043)) * f5_7047)); t2.set(t3, t5);  };
            { let t6 = Lg_7046.get(1); let t7 = i_7043; let t8 = t6.get(t7); let t9 = (t8 + ((Lg_7046.at(0).get(i_7043) - Lg_7046.at(1).get(i_7043)) * f5_7047)); t6.set(t7, t9);  };
            i_7043 = i_7043 + 1;
        }
        i_2_9829 = 0;;
        'l2: while (i_2_9829 < 20) {
            { let t10 = i_2_9829; let t11 = self.f_es_970_0(self.g_GN_6291.get(i_2_9829), gr_7049.get(i_2_9829), (if ((((i_2_9829 == 6) || (i_2_9829 == 11)) || (i_2_9829 == 12)) || (i_2_9829 == 17)) { 0.3 } else { (if (i_2_9829 == 15) { 0.22 } else { 0.45 }) })); g_7048.set(t10, t11); };
            i_2_9829 = i_2_9829 + 1;
        }
        i_3_9830 = 0;;
        'l3: while (i_3_9830 < 6) {
            { let t12 = i_3_9830; let t13 = self.f_es_970_0(self.st.cat(Sym(110), self.st.num((i_3_9830 as f64))), vg(&self.g_LIT_6292.dg(pg_7042), i_3_9830), 0.6); lt_7050.set(t12, t13); };
            i_3_9830 = i_3_9830 + 1;
        }
        G_7053 = { let a_ = { let t14: Sym = page_7038; let t15: f64 = (tn_7039 as f64); let t16: Ta<f64> = g_7048.clone(); let t17: Ta<f64> = lt_7050.clone(); let t18: Arr<f64> = self.f_pc_979(0, &Lg_7046); let t19: Arr<f64> = self.f_pc_979(1, &Lg_7046); let t20: Arr<f64> = self.f_pc_979(2, &Lg_7046); let t21: Arr<f64> = self.f_pc_979(3, &Lg_7046); let t22: Arr<f64> = self.f_pc_979(4, &Lg_7046); let t23: Arr<f64> = self.f_pc_979(5, &Lg_7046); let t24: f64 = self.f_es_970_1(Sym(141), (if (tn_7039 == 1) { 1 } else { 0 }), f64::NAN); let t25: f64 = self.f_es_970_1(Sym(142), (if (tn_7039 == 2) { 1 } else { 0 }), f64::NAN); let t26: f64 = g_7048.get(7); let t27: f64 = self.f_gust_977(t_7051); let t28: f64 = 1e-9; let t29: f64 = 0.0; let t30: f64 = -99.0; let t31: f64 = 0.0; R::new(S10 { page_: Cell::new(t14), tn_: Cell::new(t15), g_: JC::new(t16), lt_: JC::new(t17), s0_: JC::new(t18), s1_: JC::new(t19), am_: JC::new(t20), ky_: JC::new(t21), rm_: JC::new(t22), fc_: JC::new(t23), du_: Cell::new(t24), ni_: Cell::new(t25), fg_: Cell::new(t26), gu_: Cell::new(t27), fl_: Cell::new(t28), shw_: Cell::new(t29), tx_: Cell::new(t30), rum_: Cell::new(t31) }) }; self.g_G0_6277.set(a_.clone()); a_ };
        G_7053.shw_.set((g_7048.get(19) * (1.0 - (0.35 * G_7053.ni_.get()))));;
        {  let t32 = st_7041.dr_.get(); let t33 = (t32 + (self.g_DT_6275.get() * (1.0 + (g_7048.get(8) * 6.0)))); st_7041.dr_.set(t33);  };
        if (G_7053.shw_.get() > 0.02) {
            j_7044 = (140.0 - ((t_7051 * 9.0) % 200.0));;
            i_4_9831 = 0;;
            'l4: while (i_4_9831 < 128) {
                { let t34 = i_4_9831; let t35 = self.f_clamp_2_0(((26.0 - m::abs(((i_4_9831 as f64) - j_7044))) / 9.0), 0, 1); l_g_CSH_6303.set(t34, t35); };
                i_4_9831 = i_4_9831 + 1;
            }
            i_5_9832 = 0;;
            'l5: while (i_5_9832 < 3) {
                { let t36 = G_7053.rm_.get(); let t37 = i_5_9832; let t38 = t36.get(t37); let t39 = (t38 * (1.0 - ((0.12 * G_7053.shw_.get()) * l_g_CSH_6303.get(60)))); t36.set(t37, t39);  };
                i_5_9832 = i_5_9832 + 1;
            }
        }
        G_7053.fl_.set((if tr(st_7041.sf_.r().on_.get()) { (({ let t40 = st_7041.sf_.r().flash_.get(); if tr(t40) { t40 } else { 0.0 } } * 0.8) * g_7048.get(10)) } else { 1e-9 }));;
        {  let t41 = st_7041.swy_.get(); let t42 = (t41 + (self.g_DT_6275.get() * (2.0 + (g_7048.get(8) * 5.0)))); st_7041.swy_.set(t42);  };
        {  let t43 = st_7041.la_.get(); let t44 = (t43 + (self.g_DT_6275.get() * (0.12 + ((g_7048.get(8) * G_7053.gu_.get()) * 3.2)))); st_7041.la_.set(t44);  };
        {  let t45 = st_7041.lh_.get(); let t46 = (t45 + ((G_7053.gu_.get() - st_7041.lh_.get()) * m::min(1.0, (self.g_DT_6275.get() * 2.0)))); st_7041.lh_.set(t46);  };
        i_6_9833 = 1;;
        'l6: while (i_6_9833 < 23) {
            j_3_9835 = i64f(m::floor(((t_7051 / 23.0) + self.f_hsh_900_1((i_6_9833 * 3)))));;
            { let t47 = i_6_9833; let t48 = (self.f_es_970_0(self.st.cat(Sym(121), self.st.num((i_6_9833 as f64))), (if (self.f_hsh_900_0((((i_6_9833 as f64) * 7.3) + ((j_3_9835 as f64) * 0.61))) < (lt_7050.get(3) * 0.85)) { 0.95 } else { 0.0 }), 1.5) * m::min(1.0, (lt_7050.get(3) * 2.4))); l_g_WINL_6300.set(t47, t48); };
            i_6_9833 = i_6_9833 + 1;
        }
        {  let t49 = (self.f_es_970_2(Sym(143), (if (lt_7050.get(3) > 0.18) { 0.92 } else { 0.0 }), 1) * (1.0 - (0.8 * g_7048.get(2)))); l_g_WINL_6300.set(20, t49); };
        l_g_WINL_6300.set(24, (l_g_WINL_6300.get(20) * 0.42));;
        l_g_WINL_6300.set(30, (lt_7050.get(5) * 0.85));;
        if (st_7041.rel_.get() > 0.0) {
            {  let t50 = st_7041.rel_.get(); let t51 = (t50 - self.g_DT_6275.get()); st_7041.rel_.set(t51);  };
            {  let t52 = st_7041.pr_.get(); let t53 = (t52 + ((0.12 - st_7041.pr_.get()) * m::min(1.0, (self.g_DT_6275.get() * 0.9)))); st_7041.pr_.set(t53);  };
        } else {
            {  let t54 = st_7041.pr_.get(); let t55 = (t54 + (self.g_DT_6275.get() / 17.0)); st_7041.pr_.set(t55);  };
            if (st_7041.pr_.get() >= 1.0) {
                st_7041.rel_.set((4.0 + 1e-9));;
                st_7041.pt_.set(0.000001);;
            }
        }
        if (st_7041.pt_.get() > 0.0) {
            {  let t56 = st_7041.pt_.get(); let t57 = (t56 + self.g_DT_6275.get()); st_7041.pt_.set(t57);  };
            if (st_7041.pt_.get() > 9.0) {
                st_7041.pt_.set(0.0);;
            }
        }
        return G_7053.clone();
    }

    fn f_warmStart_980(&self, G_7055: &R<S10>) {
        let mut i_7056: i64 = 0;
        let mut a_7057: f64 = f64::NAN;
        let mut x_7058: i64 = 0;
        let mut y_7059: i64 = 0;
        let mut u_7060: f64 = f64::NAN;
        let mut v_7061: f64 = f64::NAN;
        let mut i_2_9836: i64 = 0;
        let mut i_3_9837: i64 = 0;
        let mut i_4_9838: i64 = 0;
        let mut i_5_9839: i64 = 0;
        self.g_ST_6276.r().tr_.r().w_.set((3.0 + ((((self.st.index_of(Sym(144), G_7055.page_.get()) * 7) % 12) as f64) * 1.9)));;
        self.g_ST_6276.r().pr_.set((0.1 + ((0.85 * (((self.st.index_of(Sym(144), G_7055.page_.get()) * 5) % 12) as f64)) / 12.0)));;
        a_7057 = self.f_clamp_2_0(((G_7055.g_.r().get(1) * 0.85) + (G_7055.g_.r().get(4) * 0.45)), 0, 1);
        i_7056 = 0;;
        'l1: while (i_7056 < 70) {
            self.g_ST_6276.r().fall_.r().at(i_7056).on_.set(((((i_7056 as f64) + 0.5) / 70.0) < (G_7055.g_.r().get(1) * (0.5 + (0.5 * G_7055.g_.r().get(2))))));;
            i_7056 = i_7056 + 1;
        }
        i_2_9836 = 0;;
        'l2: while (i_2_9836 < 64) {
            self.g_ST_6276.r().snow_.r().at(i_2_9836).on_.set(((((i_2_9836 as f64) + 0.5) / 64.0) < m::max(G_7055.g_.r().get(5), (G_7055.g_.r().get(4) * 0.8))));;
            i_2_9836 = i_2_9836 + 1;
        }
        i_3_9837 = 0;;
        'l3: while (i_3_9837 < 44) {
            self.g_ST_6276.r().bd_.r().at(i_3_9837).on_.set(((((i_3_9837 as f64) + 0.5) / 44.0) < a_7057));;
            i_3_9837 = i_3_9837 + 1;
        }
        i_4_9838 = 0;;
        'l4: while (i_4_9838 < 13) {
            self.g_ST_6276.r().sl_.r().at(i_4_9838).on_.set(((((i_4_9838 as f64) + 0.5) / 13.0) < G_7055.g_.r().get(4)));;
            i_4_9838 = i_4_9838 + 1;
        }
        y_7059 = 0;; i_5_9839 = 0;;
        'l5: while (y_7059 < 46) {
            x_7058 = 0;;
            'l6: while (x_7058 < 93) {
                u_7060 = self.f_clamp_2_0((((x_7058 - 40) as f64) / 40.0), 0, 1);;
                v_7061 = self.f_clamp_2_0((((44 - y_7059) as f64) / 14.0), 0, 1);;
                self.g_ST_6276.r().m_.r().set(i_5_9839, m::max((G_7055.g_.r().get(14) * self.g_EDGE_6341.r().get(i_5_9839)), (if (G_7055.g_.r().get(13) > 0.3) { (((G_7055.g_.r().get(13) * u_7060) * v_7061) * 0.75) } else { 0.0 })));;
                x_7058 = x_7058 + 1; i_5_9839 = i_5_9839 + 1;
            }
            y_7059 = y_7059 + 1;
        }
    }

    fn f_C_1_2(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7139: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7140: Arr<f64> = <Arr<f64>>::u();
        a_2_7139 = self.f_C_1_2(&a_324);;
        b_2_7140 = self.f_C_1_2(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7139.get(0) + ((b_2_7140.get(0) - a_2_7139.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7139.get(1) + ((b_2_7140.get(1) - a_2_7139.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7139.get(2) + ((b_2_7140.get(2) - a_2_7139.get(2)) * t_326)))) as f64)]);
    }

    fn f_fl__615(&self, v_4080: f64) -> i64 {
        let mut n_4081: i64 = 0;
        n_4081 = (i32f(v_4080) | i32i(0));
        return (if (v_4080 < (n_4081 as f64)) { (n_4081 - 1) } else { n_4081 });
    }

    fn f_rect_617(&self, x_4087: f64, y_4088: f64, w_4089: f64, h_4090: f64, c_4091: &Arr<f64>, a_4092: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4091 = c_4091.clone();
        let mut xa_4093: f64 = f64::NAN;
        let mut xb_4094: f64 = f64::NAN;
        let mut ya_4095: f64 = f64::NAN;
        let mut yb_4096: f64 = f64::NAN;
        let mut i_4097: f64 = f64::NAN;
        let mut j_4098: f64 = f64::NAN;
        let mut n_4099: f64 = f64::NAN;
        let mut r_4100: f64 = f64::NAN;
        let mut g_4101: f64 = f64::NAN;
        let mut b_4102: f64 = f64::NAN;
        let mut f_4103: bool = false;
        let mut x_2_8475: i64 = 0;
        let mut y_2_8476: i64 = 0;
        let mut w_2_8477: i64 = 0;
        let mut h_2_8478: i64 = 0;
        x_2_8475 = self.f_fl__615(x_4087);;
        y_2_8476 = self.f_fl__615(y_4088);;
        w_2_8477 = i64f(m::ceil(w_4089));;
        h_2_8478 = i64f(m::ceil(h_4090));;
        xa_4093 = (if ((x_2_8475 as f64) < self.g_clip_6.x0_.get()) { self.g_clip_6.x0_.get() } else { (x_2_8475 as f64) });
        xb_4094 = (if (((x_2_8475 + w_2_8477) as f64) > self.g_clip_6.x1_.get()) { self.g_clip_6.x1_.get() } else { ((x_2_8475 + w_2_8477) as f64) });
        ya_4095 = (if ((y_2_8476 as f64) < self.g_clip_6.y0_.get()) { self.g_clip_6.y0_.get() } else { (y_2_8476 as f64) });
        yb_4096 = (if (((y_2_8476 + h_2_8478) as f64) > self.g_clip_6.y1_.get()) { self.g_clip_6.y1_.get() } else { ((y_2_8476 + h_2_8478) as f64) });
        r_4100 = c_4091.get(0);
        g_4101 = c_4091.get(1);
        b_4102 = c_4091.get(2);
        f_4103 = (a_4092.is_nan() || (a_4092 >= 1.0));
        if (!f_4103 && !(a_4092 > 0.0)) {
            return;
        }
        j_4098 = ya_4095;;
        'l1: while (j_4098 < yb_4096) {
            n_4099 = xa_4093;; i_4097 = (((j_4098 * 128.0) + xa_4093) * 3.0);;
            'l2: while (n_4099 < xb_4094) {
                if f_4103 {
                    l_g_fb_5.setf(i_4097, r_4100);;
                    l_g_fb_5.setf((i_4097 + 1.0), g_4101);;
                    l_g_fb_5.setf((i_4097 + 2.0), b_4102);;
                } else {
                    l_g_fb_5.setif(i_4097, (i32f((((l_g_fb_5.getif(i_4097) as f64) + ((r_4100 - (l_g_fb_5.getif(i_4097) as f64)) * a_4092)) + 0.5)) | i32i(0)));;
                    l_g_fb_5.setif((i_4097 + 1.0), (i32f((((l_g_fb_5.getif((i_4097 + 1.0)) as f64) + ((g_4101 - (l_g_fb_5.getif((i_4097 + 1.0)) as f64)) * a_4092)) + 0.5)) | i32i(0)));;
                    l_g_fb_5.setif((i_4097 + 2.0), (i32f((((l_g_fb_5.getif((i_4097 + 2.0)) as f64) + ((b_4102 - (l_g_fb_5.getif((i_4097 + 2.0)) as f64)) * a_4092)) + 0.5)) | i32i(0)));;
                }
                n_4099 = n_4099 + 1.0; i_4097 = (i_4097 + 3.0);;
            }
            j_4098 = j_4098 + 1.0;
        }
    }

    fn f_hl_618_0(&self, x_4104: i64, y_4105: i64, w_4106: i64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617((x_4104 as f64), (y_4105 as f64), (w_4106 as f64), 1.0, &c_4107, a_4108);
    }

    fn f_gp_901_0(&self, x_6384: f64, y_6385: f64, w_6386: i64, h_6387: i64, c_6388: &Arr<f64>, a_6389: f64) {
        self.f_rect_617((i64f(m::round(x_6384)) as f64), (i64f(m::round(y_6385)) as f64), (w_6386 as f64), (h_6387 as f64), &c_6388, a_6389);
    }

    fn f_lite_904_0(&self, cx_6400: i64, cy_6401: i64, rx_6402: i64, ry_6403: i64, g_6404: f64, r1_6405: i64, g1_6406: f64, b1_6407: f64) {
        let mut ya_6408: f64 = f64::NAN;
        let mut yb_6409: f64 = f64::NAN;
        let mut xa_6410: f64 = f64::NAN;
        let mut xb_6411: f64 = f64::NAN;
        let mut x_6412: f64 = f64::NAN;
        let mut y_6413: f64 = f64::NAN;
        let mut d_6414: f64 = f64::NAN;
        let mut v_6415: f64 = f64::NAN;
        let mut i_6416: f64 = f64::NAN;
        let mut f_6417: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9486: f64 = f64::NAN;
        if (g_6404 < 0.02) {
            return;
        }
        ya_6408 = m::max(self.g_clip_6.y0_.get(), ((cy_6401 - ry_6403) as f64));
        yb_6409 = m::min((self.g_clip_6.y1_.get() - 1.0), ((cy_6401 + ry_6403) as f64));
        xa_6410 = m::max(self.g_clip_6.x0_.get(), ((cx_6400 - rx_6402) as f64));
        xb_6411 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6400 + rx_6402) as f64));
        f_6417 = self.g_fb_5.clone();
        y_6413 = ya_6408;;
        'l1: while (y_6413 <= yb_6409) {
            v_6415 = ((y_6413 - (cy_6401 as f64)) / (ry_6403 as f64));;
            v_6415 = (v_6415 * v_6415);;
            x_6412 = xa_6410;; i_6416 = (((y_6413 * 128.0) + xa_6410) * 3.0);;
            'l2: while (x_6412 <= xb_6411) {
                'c2: {
                    d_6414 = ((x_6412 - (cx_6400 as f64)) / (rx_6402 as f64));;
                    d_2_9486 = ((1.0 - (d_6414 * d_6414)) - v_6415);;
                    if (d_2_9486 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9486 = (d_2_9486 * ((d_2_9486 * g_6404) * 255.0));;
                    f_6417.setf(i_6416, m::min(255.0, ((f_6417.getif(i_6416) as f64) + (d_2_9486 * (r1_6405 as f64)))));;
                    f_6417.setf((i_6416 + 1.0), m::min(255.0, ((f_6417.getif((i_6416 + 1.0)) as f64) + (d_2_9486 * g1_6406))));;
                    f_6417.setf((i_6416 + 2.0), m::min(255.0, ((f_6417.getif((i_6416 + 2.0)) as f64) + (d_2_9486 * b1_6407))));;
                }
                x_6412 = x_6412 + 1.0; i_6416 = (i_6416 + 3.0);;
            }
            y_6413 = y_6413 + 1.0;
        }
    }

    fn f_disk_917(&self, cx_6523: i64, cy_6524: f64, r_6525: i64, c_6526: &Arr<f64>, a_6527: f64) {
        let mut i_6528: i64 = 0;
        let mut n_6529: i64 = 0;
        i_6528 = (-r_6525);;
        'l1: while (i_6528 <= r_6525) {
            n_6529 = i64f(m::round(m::sqrt(((((r_6525 * r_6525) as f64) + 1.5) - ((i_6528 * i_6528) as f64)))));;
            self.f_hl_618_0((cx_6523 - n_6529), (i64f(m::round(cy_6524)) + i_6528), ((n_6529 * 2) + 1), &c_6526, a_6527);
            i_6528 = i_6528 + 1;
        }
    }

    fn f_lite_904_1(&self, cx_6400: i64, cy_6401: f64, rx_6402: i64, ry_6403: i64, g_6404: f64, r1_6405: f64, g1_6406: f64, b1_6407: i64) {
        let mut ya_6408: f64 = f64::NAN;
        let mut yb_6409: f64 = f64::NAN;
        let mut xa_6410: f64 = f64::NAN;
        let mut xb_6411: f64 = f64::NAN;
        let mut x_6412: f64 = f64::NAN;
        let mut y_6413: f64 = f64::NAN;
        let mut d_6414: f64 = f64::NAN;
        let mut v_6415: f64 = f64::NAN;
        let mut i_6416: f64 = f64::NAN;
        let mut f_6417: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9486: f64 = f64::NAN;
        if (g_6404 < 0.02) {
            return;
        }
        ya_6408 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6401 - (ry_6403 as f64)))) as f64));
        yb_6409 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6401 + (ry_6403 as f64)))) as f64));
        xa_6410 = m::max(self.g_clip_6.x0_.get(), ((cx_6400 - rx_6402) as f64));
        xb_6411 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6400 + rx_6402) as f64));
        f_6417 = self.g_fb_5.clone();
        y_6413 = ya_6408;;
        'l1: while (y_6413 <= yb_6409) {
            v_6415 = ((y_6413 - cy_6401) / (ry_6403 as f64));;
            v_6415 = (v_6415 * v_6415);;
            x_6412 = xa_6410;; i_6416 = (((y_6413 * 128.0) + xa_6410) * 3.0);;
            'l2: while (x_6412 <= xb_6411) {
                'c2: {
                    d_6414 = ((x_6412 - (cx_6400 as f64)) / (rx_6402 as f64));;
                    d_2_9486 = ((1.0 - (d_6414 * d_6414)) - v_6415);;
                    if (d_2_9486 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9486 = (d_2_9486 * ((d_2_9486 * g_6404) * 255.0));;
                    f_6417.setf(i_6416, m::min(255.0, ((f_6417.getif(i_6416) as f64) + (d_2_9486 * r1_6405))));;
                    f_6417.setf((i_6416 + 1.0), m::min(255.0, ((f_6417.getif((i_6416 + 1.0)) as f64) + (d_2_9486 * g1_6406))));;
                    f_6417.setf((i_6416 + 2.0), m::min(255.0, ((f_6417.getif((i_6416 + 2.0)) as f64) + (d_2_9486 * (b1_6407 as f64)))));;
                }
                x_6412 = x_6412 + 1.0; i_6416 = (i_6416 + 3.0);;
            }
            y_6413 = y_6413 + 1.0;
        }
    }

    fn f_gp_901_1(&self, x_6384: i64, y_6385: f64, w_6386: i64, h_6387: i64, c_6388: &Arr<f64>, a_6389: f64) {
        self.f_rect_617((x_6384 as f64), (i64f(m::round(y_6385)) as f64), (w_6386 as f64), (h_6387 as f64), &c_6388, a_6389);
    }

    fn f_hl_618_1(&self, x_4104: f64, y_4105: i64, w_4106: f64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, (y_4105 as f64), w_4106, 1.0, &c_4107, a_4108);
    }

    fn f_px_616_0(&self, x_4082: i64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8473: i64 = 0;
        let mut y_2_8474: i64 = 0;
        x_2_8473 = self.f_fl__615((x_4082 as f64));;
        y_2_8474 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8473 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8473 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8474 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8474 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8474 * 128) + x_2_8473) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084.get(0));;
            l_g_fb_5.set((i_4086 + 1), c_4084.get(1));;
            l_g_fb_5.set((i_4086 + 2), c_4084.get(2));;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084.get(0) - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084.get(1) - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084.get(2) - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_cloud_915(&self, R_6505: &Arr<Sym>, x_6506: f64, y_6507: i64, L_6508: &Arr<Arr<f64>>) {
        let mut i_6509: i64 = 0;
        let mut j_6510: i64 = 0;
        let mut c_6511: f64 = f64::NAN;
        let mut w_6512: Sym = Sym(0);
        let mut x_2_9530: i64 = 0;
        x_2_9530 = i64f(m::round(x_6506));;
        j_6510 = 0;;
        'l1: while (j_6510 < R_6505.len()) {
            w_6512 = R_6505.get(j_6510);;
            i_6509 = 0;;
            'l2: while (i_6509 < self.st.len(w_6512)) {
                c_6511 = (self.st.code_at(w_6512, (i_6509 as f64)) - 48.0);;
                if (c_6511 > 0.0) {
                    self.f_px_616_0((x_2_9530 + i_6509), (y_6507 + j_6510), &L_6508.getf(c_6511), f64::NAN);
                }
                i_6509 = i_6509 + 1;
            }
            j_6510 = j_6510 + 1;
        }
    }

    fn f_cloudRun_918(&self, i_6530: i64, on_6531: f64, x0_6532: i64, y_6533: i64, R_6534: &Arr<Sym>, L_6535: &Arr<Arr<f64>>, v_6536: f64) {
        let mut s_6537: R<S20> = <R<S20>>::u();
        s_6537 = self.g_ST_6276.r().cl_.r().get(i_6530);
        if (s_6537.x_.get().is_nan()) {
            s_6537.x_.set((if (on_6531 > 0.5) { ((x0_6532 as f64) + 1e-9) } else { 140.0 }));;
            s_6537.go_.set((on_6531 > 0.5));;
        }
        if s_6537.go_.get() {
            {  let t0 = s_6537.x_.get(); let t1 = (t0 - ((self.g_DT_6275.get() * v_6536) * ((if (on_6531 > 0.5) { 1 } else { 9 }) as f64))); s_6537.x_.set(t1);  };
            if (s_6537.x_.get() < -44.0) {
                if (on_6531 > 0.5) {
                    s_6537.x_.set(99.0);;
                } else {
                    s_6537.go_.set(false);;
                    s_6537.x_.set(140.0);;
                }
            }
        } else {
            if (on_6531 > 0.5) {
                s_6537.go_.set(true);;
                s_6537.x_.set(99.0);;
            }
        }
        if s_6537.go_.get() {
            self.f_cloud_915(&R_6534, s_6537.x_.get(), y_6533, &L_6535);
        }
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
        let mut i_2_8302: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8302 = (K_3783 - 1);;
        'l2: while (i_2_8302 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8302) * ((i_2_8302 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8302);;
            o_3795.set(i_2_8302, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8302 = i_2_8302 - 1;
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
        let mut j_2_8286: i64 = 0;
        let mut f_2_8287: f64 = f64::NAN;
        let mut g_2_8288: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8287 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8288 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8286 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8287)) + (l_g_NZ_3703.get((a_3745 + j_2_8286)) * f_2_8287)) * (1.0 - g_2_8288)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8287)) + (l_g_NZ_3703.get((b_3746 + j_2_8286)) * f_2_8287)) * g_2_8288));
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S17>) {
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
        let mut m_3824: R<S18> = <R<S18>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8305: i64 = 0;
        let mut y_3_8306: i64 = 0;
        let mut y_4_8307: i64 = 0;
        let mut y_5_8308: i64 = 0;
        let mut y_6_8309: i64 = 0;
        let mut x_3_8311: i64 = 0;
        let mut x_4_8312: i64 = 0;
        let mut x_5_8313: i64 = 0;
        let mut d_3_8315: f64 = f64::NAN;
        let mut c_3_8317: i64 = 0;
        let mut c_4_8318: i64 = 0;
        let mut c_5_8319: i64 = 0;
        let mut b_3_8321: f64 = f64::NAN;
        let mut a_3_8323: f64 = f64::NAN;
        let mut a_4_8324: f64 = f64::NAN;
        let mut i_3_8326: i64 = 0;
        let mut i_4_8327: i64 = 0;
        let mut i_5_8328: i64 = 0;
        let mut p_3_8330: i64 = 0;
        let mut p_4_8331: f64 = f64::NAN;
        let mut j_3_8333: i64 = 0;
        let mut j_4_8334: i64 = 0;
        let mut q_3_8336: i64 = 0;
        let mut q_4_8337: f64 = f64::NAN;
        let mut g_3_8339: i64 = 0;
        let mut g_4_8340: f64 = f64::NAN;
        let mut g_5_8341: f64 = f64::NAN;
        let mut g_6_8342: f64 = f64::NAN;
        let mut g_7_8343: f64 = f64::NAN;
        let mut g_8_8344: f64 = f64::NAN;
        let mut e_3_8346: f64 = f64::NAN;
        let mut e_4_8347: R<S26> = <R<S26>>::u();
        let mut hi_3_8350: f64 = f64::NAN;
        let mut lo_3_8352: f64 = f64::NAN;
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
                g_3_8339 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8339, (a_3813 / d_3816));;
                    H_3822.set(g_3_8339, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8339, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8346 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8346 > 1.01) {
            i_3_8326 = 0;;
            'l5: while (i_3_8326 < A_3821.len()) {
                { let t0 = i_3_8326; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8326) - 0.45) * e_3_8346)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8326; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8326) - 0.4) * e_3_8346)), 0, 1); U_3823.set(t2, t3); };
                i_3_8326 = i_3_8326 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S18 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S26>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8311 = 0;;
        'l6: while (x_3_8311 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8311; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8311; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8305 = 0;;
            'l7: while (y_2_8305 < h_3806) {
                if (A_3821.get(((((y_2_8305 + 1) * s_3807) + x_3_8311) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8311) < 0) {
                        m_3824.ty_.r().seti(x_3_8311, y_2_8305);;
                    }
                    m_3824.by_.r().seti(x_3_8311, y_2_8305);;
                }
                y_2_8305 = y_2_8305 + 1;
            }
            x_3_8311 = x_3_8311 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S26>>::of(vec![]));;
        i_4_8327 = 0;;
        'l8: while (i_4_8327 < 2) {
            c_3_8317 = 0;; y_3_8306 = 1;;
            'l9: while (y_3_8306 <= h_3806) {
                if (A_3821.get(((y_3_8306 * s_3807) + (if (i_4_8327 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8317 = c_3_8317 + 1;
                }
                y_3_8306 = y_3_8306 + 1;
            }
            q_3_8336 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8327; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8317 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8317 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8347 = R::new(S26 { p_: JC::new(Ta::<i32>::new(((q_3_8336 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8336 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8336 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8336 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8347.clone());
            d_3_8315 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8327 * 40) as f64));;
            x_4_8312 = 0;;
            'l10: while (x_4_8312 < q_3_8336) {
                u_3802 = (((x_4_8312 as f64) + 0.5) / (q_3_8336 as f64));;
                j_3_8333 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8312 as f64) * 1.35)))));;
                if (i_4_8327 != 0) {
                    j_3_8333 = ((w_3805 - 1) - j_3_8333);;
                }
                g_4_8340 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8323 = self.f_cl_590_2((m::pow(g_4_8340, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8312 as f64) * 0.17) / sx_3803) + d_3_8315), 3.0) * 2.0) + self.f_nz_591(((((x_4_8312 as f64) * 0.45) / sx_3803) + d_3_8315), 9.0))))), 0.05, 1);;
                a_4_8324 = (1.0 - ((1.0 - a_3_8323) * m::min(1.0, ((x_4_8312 as f64) / 3.0))));;
                b_3_8321 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8312 as f64) * 0.09) / sx_3803) + d_3_8315), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8307 = (h_3806 - 1);;
                'l11: while (y_4_8307 >= 0) {
                    if (A_3821.get(((((y_4_8307 + 1) * s_3807) + j_3_8333) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8307 as f64);;
                        }
                        lo_3826 = (y_4_8307 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8307 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8307 = y_4_8307 - 1;
                }
                if ((x_4_8312 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8312 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8347.m_.r().set(x_4_8312, (0.85 * m::min(1.0, (((x_4_8312 + 1) as f64) / 4.0))));;
                y_5_8308 = 0;;
                'l12: while (y_5_8308 < h_3806) {
                    'c12: {
                        g_5_8341 = (b_3_8321 + ((((y_5_8308 as f64) + 0.5) - b_3_8321) / (if ((y_5_8308 as f64) < b_3_8321) { a_4_8324 } else { (0.2 + (0.8 * a_4_8324)) })));;
                        p_3_8330 = i64f(m::floor(g_5_8341));;
                        if (((p_3_8330 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8330 > (-5))) {
                            p_3_8330 = 0;;
                        }
                        c_4_8318 = ((y_5_8308 * q_3_8336) + x_4_8312);;
                        if ((p_3_8330 < 0) || (p_3_8330 >= h_3806)) {
                            e_4_8347.k_.r().seti(c_4_8318, 0);;
                            break 'c12;
                        }
                        e_4_8347.p_.r().seti(c_4_8318, ((p_3_8330 * w_3805) + j_3_8333));;
                        g_6_8342 = ((0.5 + (self.f_nz_591((((((x_4_8312 as f64) * 0.1) / sx_3803) + ((y_5_8308 as f64) * 0.05)) + d_3_8315), ((((y_5_8308 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8312 as f64) * 0.31) / sx_3803) + d_3_8315), ((((y_5_8308 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8347.k_.get(); let t15 = c_4_8318; let t16 = self.f_cl_590_1((((g_6_8342 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8330 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8347.k_.get(); let t18 = c_4_8318; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8312 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8343 = self.f_cl_590_1((((p_3_8330 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8347.v_.get(); let t22 = c_4_8318; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8343)) + (0.4 * self.f_nz_591(((((x_4_8312 as f64) * 0.13) / sx_3803) + d_3_8315), ((((y_5_8308 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8327 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8308 = y_5_8308 + 1;
                }
                x_4_8312 = x_4_8312 + 1;
            }
            i_4_8327 = i_4_8327 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8328 = 0;;
        'l13: while (i_5_8328 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8328)) {
                y_6_8309 = 0;;
                'l14: while (y_6_8309 < h_3806) {
                    'c14: {
                        x_5_8313 = 0;;
                        'l15: while ((x_5_8313 < w_3805) && (A_3821.get((((y_6_8309 + 1) * s_3807) + (if (i_5_8328 != 0) { (w_3805 - x_5_8313) } else { (x_5_8313 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8309 * w_3805) + (if (i_5_8328 != 0) { ((w_3805 - 1) - x_5_8313) } else { x_5_8313 })), 1);;
                            x_5_8313 = x_5_8313 + 1;
                        }
                        if (x_5_8313 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8334 = 0;;
                        'l16: while ((j_4_8334 < 26) && ((x_5_8313 + j_4_8334) < w_3805)) {
                            c_5_8319 = (if (i_5_8328 != 0) { (((w_3805 - 1) - x_5_8313) - j_4_8334) } else { (x_5_8313 + j_4_8334) });;
                            g_8_8344 = ((0.45 + (self.f_nz_591(((((c_5_8319 as f64) * 0.09) / sx_3803) + ((i_5_8328 * 40) as f64)), ((((y_6_8309 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8319 as f64) * 0.3) / sx_3803), ((((y_6_8309 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8309 * w_3805) + c_5_8319); let t26 = m::max(m_3824.F_.r().get(((y_6_8309 * w_3805) + c_5_8319)), (1.0 - self.f_cl_590_1((((j_4_8334 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8344, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8309 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8319 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8309 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8334 = j_4_8334 + 1;
                        }
                    }
                    y_6_8309 = y_6_8309 + 1;
                }
            }
            i_5_8328 = i_5_8328 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8331 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8337 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8331) + (((v3_3801 - 0.5) * q_4_8337) * 0.4)));;
        lo_3_8352 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8350 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8352 = { let a_ = f_3796.rest_.get(); hi_3_8350 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8352, hi_3_8350))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S17>, w_3831: f64, t_3832: f64) -> R<S17> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S18> = <R<S18>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8353: f64 = f64::NAN;
        let mut p_2_8354: i64 = 0;
        let mut p_3_8355: f64 = f64::NAN;
        let mut p_4_8356: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8357: i64 = 0;
        let mut a_3_8358: f64 = f64::NAN;
        let mut u_2_8359: f64 = f64::NAN;
        let mut u_3_8360: f64 = f64::NAN;
        let mut u_4_8361: f64 = f64::NAN;
        let mut i_3_8363: i64 = 0;
        let mut k_3_8365: f64 = f64::NAN;
        let mut k_4_8366: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8353 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8353 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8353) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8353);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8353);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8353 < 0.004)) {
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
        if ((w_2_8353 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8353 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8357 = 0;;
            'l1: while (a_2_8357 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8357 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8354 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8354 > 0) && ((p_2_8354 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8354) - m_3838.ty_.r().geti(p_2_8354)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8357 = a_2_8357 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8355 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8355) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8355) as f64)) + (((m_3838.by_.r().getif(p_3_8355) - m_3838.ty_.r().getif(p_3_8355)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8358 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8356 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8356 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8363 = 0;;
            'l2: while (i_3_8363 < p_4_8356.len()) {
                'c2: {
                    u_2_8359 = (f_3830.ub_.get() - p_4_8356.at(i_3_8363)[0]);;
                    if (u_2_8359 < 0.0) {
                        break 'c2;
                    }
                    u_3_8360 = ((if (u_2_8359 < 0.07) { (u_2_8359 / 0.07) } else { m::exp(((-(u_2_8359 - 0.07)) * 4.2)) }) * p_4_8356.at(i_3_8363)[1]);;
                    if (u_3_8360 >= a_3_8358) {
                        a_3_8358 = u_3_8360;;
                        {  let t16 = ((if (((i_3_8363 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8363) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8363 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8363 = i_3_8363 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8361 = ((f_3830.ub_.get() - p_4_8356.at(1)[0]) - 0.03);;
                k_3_8365 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8361 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8361 < k_3_8365) { 1.0 } else { m::exp(((-(u_4_8361 - k_3_8365)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8366 = (self.f_cl_590_1(((w_2_8353 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8358 < 0.02) { 1e-9 } else { (a_3_8358 * k_4_8366) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8366)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S17>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8383: f64 = f64::NAN;
        let mut u_4_8385: f64 = f64::NAN;
        let mut n_2_8387: i64 = 0;
        let mut n_3_8388: i64 = 0;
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
                n_2_8387 = 0;;
                'l3: while (n_2_8387 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8387), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8387) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8387) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8387) * hw_3877[2])));;
                    n_2_8387 = n_2_8387 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8383 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8383)) + (self.f_lum_601(&b_3886) * u_2_8383)));;
                    n_3_8388 = 0;;
                    'l4: while (n_3_8388 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8388) * (1.0 - u_2_8383)) + (b_3886.get(n_3_8388) * u_2_8383)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8388); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8388))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8388 = n_3_8388 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8385 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8385)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8385)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8385)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S17>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S18> = <R<S18>>::u();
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
        let mut q_2_8370: f64 = f64::NAN;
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
                    q_2_8370 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8370) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8370 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8370 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8370 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8370) * a_3862) + (H_3849.getf((q_2_8370 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8370 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8370 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8370) * a_3862) + (U_3850.getf((q_2_8370 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8370 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8370 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S17>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S17>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S18> = <R<S18>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S17>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S17>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S18> = <R<S18>>::u();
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
        let mut lean_2_8406: f64 = f64::NAN;
        let mut run_2_8407: i64 = 0;
        let mut x_3_8409: i64 = 0;
        let mut k_3_8411: i64 = 0;
        let mut k_4_8412: f64 = f64::NAN;
        let mut k_5_8413: i64 = 0;
        let mut k_6_8414: i64 = 0;
        let mut k_7_8415: i64 = 0;
        let mut y0_3_8417: f64 = f64::NAN;
        let mut g_3_8419: f64 = f64::NAN;
        let mut n_3_8421: f64 = f64::NAN;
        let mut y_3_8424: f64 = f64::NAN;
        let mut y_4_8425: i64 = 0;
        let mut v_3_8427: f64 = f64::NAN;
        let mut v_4_8428: f64 = f64::NAN;
        let mut xx_2_8429: f64 = f64::NAN;
        let mut d_2_8430: i64 = 0;
        let mut i_3_8432: i64 = 0;
        let mut bn_3_8434: i64 = 0;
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
        x_3_8409 = best_3939;;
        k_3_8411 = (x_3_8409 - X_3915);;
        y0_3_8417 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8411) as f64));;
        g_3_8419 = self.f_gnd_603_0(&f_3914, x_3_8409);;
        f_3914.bx_.set((x_3_8409 as f64));;
        f_3914.by_.set(y0_3_8417);;
        n_3_8421 = (g_3_8419 - y0_3_8417);;
        lean_2_8406 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8427 = 0.0;;
        run_2_8407 = 0;;
        xx_3941 = (x_3_8409 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8424 = (y0_3_8417 - 3.0);;
        'l3: while (y_3_8424 < g_3_8419) {
            if ({ let o_ = run_2_8407; run_2_8407 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8409 as f64))) > (3.0 + (n_3_8421 * 0.2))) { (if (xx_3941 > (x_3_8409 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8412 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8427 = (((d_3928 as f64) * (if (k_4_8412 < 0.3) { 0.2 } else { (if (k_4_8412 < 0.65) { 0.5 } else { (if (k_4_8412 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8406);;
                run_2_8407 = (if ((v_3_8427 * v_3_8427) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8427), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8413 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8424, (if (y_3_8424 < y0_3_8417) { (0.35 + (0.2 * ((y_3_8424 - y0_3_8417) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8413 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8413 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8413) {
                    self.f_put_606(bn_3932, y_3_8424, (if (y_3_8424 < y0_3_8417) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8413 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8424, v_3_8427]);
            y_3_8424 = y_3_8424 + 1.0;
        }
        bn_3_8434 = (if (n_3_8421 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8432 = 0;;
        'l5: while (i_3_8432 < bn_3_8434) {
            'c5: {
                k_6_8414 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8432 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8434 as f64))) * n_3_8421))));;
                if (k_6_8414 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8414)[0];;
                by_3934 = S_3937.at(k_6_8414)[1];;
                d_2_8430 = (if ((i_3_8432 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8430 = (-d_2_8430);;
                }
                len_3935 = m::min(((g_3_8419 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8421)))) as f64));;
                v_4_8428 = ((d_2_8430 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8429 = (bx_3933 + (d_2_8430 as f64));;
                y_4_8425 = 1;;
                'l6: while ((y_4_8425 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8429)), (by_3934 + (y_4_8425 as f64)), (0.72 - ((0.5 * (y_4_8425 as f64)) / len_3935)), &f_3914);
                    k_7_8415 = i64f(m::round(xx_2_8429));;
                    xx_2_8429 = (xx_2_8429 + (v_4_8428 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8429)) - k_7_8415)).abs() > 1) && ((y_4_8425 as f64) < len_3935)) {
                        self.f_put_606((k_7_8415 + d_2_8430), (by_3934 + (y_4_8425 as f64)), (0.66 - ((0.5 * (y_4_8425 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8425 = y_4_8425 + 1;
                }
            }
            i_3_8432 = i_3_8432 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S17>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7105: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7105 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7105; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7105) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7105 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7105 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7105 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7105 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S17>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8442: f64 = f64::NAN;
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
                    q_2_8442 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8442)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8442)), (hb_3965 + ((246.0 - hb_3965) * q_2_8442)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S17>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S18> = <R<S18>>::u();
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
        let mut e_2_8444: f64 = f64::NAN;
        let mut R_2_8445: f64 = f64::NAN;
        let mut x_3_8448: f64 = f64::NAN;
        let mut x_4_8449: f64 = f64::NAN;
        let mut v_3_8451: f64 = f64::NAN;
        let mut v_4_8452: f64 = f64::NAN;
        let mut v_5_8453: f64 = f64::NAN;
        let mut v_6_8454: f64 = f64::NAN;
        let mut v_7_8455: f64 = f64::NAN;
        let mut v_8_8456: f64 = f64::NAN;
        let mut y_3_8458: f64 = f64::NAN;
        let mut y_4_8459: f64 = f64::NAN;
        let mut E_2_8461: R<S26> = <R<S26>>::u();
        let mut q_2_8462: f64 = f64::NAN;
        let mut p_3_8464: f64 = f64::NAN;
        let mut j_3_8467: f64 = f64::NAN;
        let mut i_3_8471: f64 = f64::NAN;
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
            R_2_8445 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8451 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8445);;
                if (v_3_8451 > 0.0) {
                    v_3_8451 = (v_3_8451 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8451) * v_3_8451)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8458 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8458 < h_3985) && ((y_3_8458 + Y_3987) < f_3974.y1_.get())) && ((y_3_8458 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8458 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8448 = xa_4000;;
            'l4: while (x_3_8448 < xb_4001) {
                'c4: {
                    e_2_8444 = 0.0;;
                    if ((x_3_8448 < 0.0) || (x_3_8448 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8448 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8448 < 0.0) { (((y_3_8458 * L_4006) - 1.0) - x_3_8448) } else { (((y_3_8458 * M_4007) + x_3_8448) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8444 = E_4005.m_.r().getf((if (x_3_8448 < 0.0) { (-1.0 - x_3_8448) } else { (x_3_8448 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8458 * w_3984) + x_3_8448);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8448 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8448));;
                            } else {
                                if (x_3_8448 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8448 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8458 + Y_3987) * bw_3976) + x_3_8448) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8452 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8444 != 0.0) {
                        v_4_8452 = (v_4_8452 + ((E_4005.v_.r().getf(q_3997) - v_4_8452) * e_2_8444));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8448 + 50.0)) * m_3982.gy_.r().getf(y_3_8458));;
                        v_4_8452 = (v_4_8452 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8452))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8453 = ((((i64f(m::floor(((v_4_8452 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8453 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8453 = 7.99;;
                        }
                        k_3996 = (v_5_8453 - ((i32f(v_5_8453) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8453) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8452) | i32i(0));;
                        v_4_8452 = (v_4_8452 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8452 } else { (if (v_4_8452 > 0.68) { ((v_4_8452 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8454 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8454 = (v_6_8454 + ((hz_4010.get(0) - v_6_8454) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8454 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8455 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8455 = (v_7_8455 + ((hz_4010.get(1) - v_7_8455) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8455 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8456 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8456 = (v_8_8456 + ((hz_4010.get(2) - v_8_8456) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8456 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8448 = x_3_8448 + 1.0;
            }
            y_3_8458 = y_3_8458 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8459 = f_3974.y0_.get();;
            'l5: while (y_4_8459 < Y_3987) {
                x_4_8449 = f_3974.x0_.get();;
                'l6: while (x_4_8449 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8464 = (x_4_8449 - (X_3986 as f64));;
                        if ((p_3_8464 < (-L_4006)) || (p_3_8464 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8464 < 0.0) || (p_3_8464 >= w_3984)) {
                            E_2_8461 = m_3982.en_.r().get((if (p_3_8464 < 0.0) { 0 } else { 1 }));;
                            q_2_8462 = (if (p_3_8464 < 0.0) { (-1.0 - p_3_8464) } else { (p_3_8464 - w_3984) });;
                            if ((E_2_8461.k_.r().getf(q_2_8462) * m_3982.a_.r().get(E_2_8461.p_.r().getif(q_2_8462))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8464) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8467 = (((y_4_8459 * bw_3976) + x_4_8449) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8467 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8471 = (((Y_3987 * bw_3976) + x_4_8449) * 3.0);;
                        buf_3975.setif(j_3_8467, buf_3975.getif(i_3_8471));;
                        buf_3975.setif((j_3_8467 + 1.0), buf_3975.getif((i_3_8471 + 1.0)));;
                        buf_3975.setif((j_3_8467 + 2.0), buf_3975.getif((i_3_8471 + 2.0)));;
                    }
                    x_4_8449 = x_4_8449 + 1.0;
                }
                y_4_8459 = y_4_8459 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_TX2_923_0(&self, x_6564: f64, y_6565: i64) -> f64 {
        return self.g_NT_6312.r().get((i32i(i32i(i32i((i32i(y_6565) & i32i(63))) << (7 & 31))) | i32i((i32i(i64f(m::floor(x_6564))) & i32i(127)))));
    }

    fn f_vl_619_0(&self, x_4109: i64, y_4110: i64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617((x_4109 as f64), (y_4110 as f64), 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_lid_919(&self, G_6538: &R<S10>) {
        let mut x_6539: i64 = 0;
        let mut h_6541: i64 = 0;
        let mut c1_6542: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6543: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6544: Arr<f64> = <Arr<f64>>::u();
        let mut c0_6545: Arr<f64> = <Arr<f64>>::u();
        let mut q_6546: f64 = f64::NAN;
        let mut u_6547: f64 = f64::NAN;
        let mut u_2_9549: i64 = 0;
        c1_6542 = self.f_mix_4(&G_6538.s0_.get(), &Arr::of(vec![12.0, 20.0, 32.0]), 0.3);
        c2_6543 = self.f_mix_4(&G_6538.s0_.get(), &G_6538.s1_.get(), 0.12);
        c3_6544 = self.f_mix_4(&G_6538.s0_.get(), &G_6538.s1_.get(), 0.4);
        c0_6545 = self.f_mix_4(&G_6538.s1_.get(), &Arr::of(vec![255.0, 248.0, 208.0]), (0.2 * (1.0 - G_6538.ni_.get())));
        q_6546 = ((1.0 - G_6538.g_.r().get(9)) * 26.0);
        x_6539 = 4;;
        'l1: while (x_6539 < 97) {
            u_6547 = ((x_6539 as f64) + (self.g_ST_6276.r().dr_.get() * 0.9));;
            h_6541 = i64f(m::round(((((1.0 + (self.f_TX2_923_0((u_6547 * 0.5), 10) * 9.0)) - (((x_6539 - 50) as f64) * 0.05)) + (self.f_TX2_923_0((u_6547 * 1.6), 30) * 3.0)) - q_6546)));;
            self.f_vl_619_0(x_6539, (2 + 0.max(h_6541)), (24 - 0.max(h_6541)), &c0_6545, G_6538.g_.r().get(9));
            if (h_6541 > 0) {
                self.f_vl_619_0(x_6539, 2, h_6541, &c2_6543, f64::NAN);
            }
            if (h_6541 > 1) {
                self.f_vl_619_0(x_6539, ((2 + h_6541) - 2), 2, &c3_6544, f64::NAN);
            }
            u_2_9549 = i64f(m::round(((((h_6541 as f64) * 0.55) + (self.f_TX2_923_0(((u_6547 * 0.7) + 40.0), 50) * 4.0)) - 2.0)));;
            if (u_2_9549 > 0) {
                self.f_vl_619_0(x_6539, 2, u_2_9549, &c1_6542, f64::NAN);
            }
            x_6539 = x_6539 + 1;
        }
    }

    fn f_sky_916(&self, G_6513: &R<S10>) {
        let mut y_6514: i64 = 0;
        let mut x_6515: f64 = f64::NAN;
        let mut q_6516: f64 = f64::NAN;
        let mut c_6517: Arr<f64> = <Arr<f64>>::u();
        let mut g_6518: Ta<f64> = <Ta<f64>>::u();
        let mut i_6519: i64 = 0;
        let mut a_6520: f64 = f64::NAN;
        let mut L_6521: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut n_6522: f64 = f64::NAN;
        let mut y_2_9534: f64 = f64::NAN;
        let mut y_3_9535: f64 = f64::NAN;
        let mut y_4_9536: i64 = 0;
        let mut q_2_9537: f64 = f64::NAN;
        let mut c_3_9540: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9541: f64 = f64::NAN;
        let mut a_3_9542: f64 = f64::NAN;
        let mut i_3_9544: i64 = 0;
        let mut x_3_9546: f64 = f64::NAN;
        g_6518 = G_6513.g_.get();
        y_6514 = 2;;
        'l1: while (y_6514 < 36) {
            q_6516 = self.f_clamp_2_0((((y_6514 - 2) as f64) / 27.0), 0, 1);;
            q_2_9537 = ((i64f(m::round((q_6516 * 16.0))) as f64) / 16.0);;
            c_6517 = self.f_mix_4(&G_6513.s0_.get(), &G_6513.s1_.get(), q_2_9537);;
            if (G_6513.fl_.get() > 0.01) {
                c_6517 = self.f_mix_4(&c_6517, &Arr::of(vec![248.0, 240.0, 255.0]), (G_6513.fl_.get() * (0.12 + (0.3 * q_2_9537))));;
            }
            self.f_hl_618_0(4, y_6514, (97 - 4), &c_6517, f64::NAN);
            y_6514 = y_6514 + 1;
        }
        a_6520 = (G_6513.ni_.get() * self.f_clamp_2_0(((g_6518.get(0) * 2.0) - 1.0), 0, 1));;
        if (a_6520 > 0.02) {
            i_6519 = 0;;
            'l2: while (i_6519 < 22) {
                x_6515 = (6.0 + (self.f_hsh_900_0(((i_6519 as f64) * 3.1)) * 90.0));;
                y_2_9534 = (3.0 + (self.f_hsh_900_0(((i_6519 as f64) * 7.7)) * 15.0));;
                self.f_gp_901_0(x_6515, y_2_9534, 1, 1, &(if (self.f_hsh_900_1(i_6519) > 0.6) { Arr::of(vec![255.0, 244.0, 216.0]) } else { Arr::of(vec![200.0, 216.0, 255.0]) }), ((a_6520 * (0.35 + (0.4 * self.f_hsh_900_1((i_6519 * 5))))) * (0.85 + (0.15 * m::sin(((self.g_TT_6274.get() * 1.3) + (i_6519 as f64)))))));
                i_6519 = i_6519 + 1;
            }
        }
        a_2_9541 = (G_6513.du_.get() * self.f_clamp_2_0(((g_6518.get(0) * 1.5) - 0.35), 0, 1));;
        if (a_2_9541 > 0.02) {
            self.f_lite_904_0((67 - 1), 29, 34, 24, (a_2_9541 * 0.42), 1, 0.62, 0.22);
            self.f_disk_917((67 - 1), (28.0 + ((1.0 - G_6513.du_.get()) * 14.0)), 4, &self.f_mix_4(&G_6513.s1_.get(), &Arr::of(vec![255.0, 248.0, 208.0]), 0.9), m::min(1.0, (a_2_9541 * 3.0)));
        }
        a_3_9542 = (G_6513.ni_.get() * self.f_clamp_2_0(((g_6518.get(0) * 1.5) - 0.5), 0, 1));;
        if (a_3_9542 > 0.02) {
            y_3_9535 = (9.0 + ((1.0 - G_6513.ni_.get()) * 28.0));;
            self.f_lite_904_1(67, y_3_9535, 16, 13, (a_3_9542 * 0.3), 0.6, 0.75, 1);
            self.f_disk_917(67, y_3_9535, 4, &Arr::of(vec![255.0, 248.0, 224.0]), m::min(1.0, (a_3_9542 * 3.0)));
            self.f_gp_901_1(68, (y_3_9535 - 2.0), 2, 2, &Arr::of(vec![228.0, 220.0, 208.0]), (a_3_9542 * 0.7));
            self.f_gp_901_1(65, (y_3_9535 + 1.0), 2, 1, &Arr::of(vec![232.0, 224.0, 212.0]), (a_3_9542 * 0.7));
        }
        if (g_6518.get(18) > 0.02) {
            i_3_9544 = 0;;
            'l3: while (i_3_9544 < 4) {
                n_6522 = (26.0 + (self.f_hsh_900_1((i_3_9544 * 9)) * 34.0));;
                x_3_9546 = ((((self.f_hsh_900_1((i_3_9544 * 3)) * 150.0) + (self.g_ST_6276.r().dr_.get() * (0.5 + ((i_3_9544 as f64) * 0.12)))) % 170.0) - 50.0);;
                y_4_9536 = (3 + (i_3_9544 * 3));;
                c_3_9540 = self.f_mix_4(&G_6513.s0_.get(), &(if ((i_3_9544 % 2) != 0) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![64.0, 72.0, 104.0]) }), 0.16);;
                self.f_hl_618_1(x_3_9546, y_4_9536, n_6522, &c_3_9540, g_6518.get(18));
                self.f_hl_618_1((x_3_9546 + 6.0), (y_4_9536 + 1), (n_6522 * 0.6), &c_3_9540, (g_6518.get(18) * 0.8));
                i_3_9544 = i_3_9544 + 1;
            }
        }
        L_6521 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_mix_4(&self.f_mix_4(&G_6513.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.8 - (0.55 * G_6513.ni_.get()))), &G_6513.ky_.get(), (G_6513.du_.get() * 0.25)), self.f_mix_4(&G_6513.s1_.get(), &G_6513.s0_.get(), 0.12), self.f_mix_4(&self.f_mix_4(&G_6513.s1_.get(), &G_6513.s0_.get(), 0.35), &G_6513.am_.get(), 0.35)]);;
        self.f_cloudRun_918(0, g_6518.get(19), 52, 2, &self.g_CA_6305, &L_6521, 2.1);
        self.f_cloudRun_918(1, m::max(g_6518.get(19), 0.0), 104, 6, &self.g_CB_6306, &L_6521, 1.6);
        self.f_cloudRun_918(2, m::min(1.0, ((((self.f_clamp_2_0((g_6518.get(0) * 2.0), 0, 1) * (1.0 - g_6518.get(19))) * (1.0 - g_6518.get(10))) * (1.0 - G_6513.ni_.get())) * (1.0 - (g_6518.get(8) * 0.4)))), 60, 5, &self.g_CB_6306, &L_6521, (0.7 + (g_6518.get(8) * 5.0)));
        let _ = self.f_step_599(&self.g_ST_6276.r().sf_.get(), g_6518.get(10), self.g_TT_6274.get());
        if tr(self.g_ST_6276.r().sf_.r().on_.get()) {
            self.f_draw_610(&self.g_ST_6276.r().sf_.get(), &self.g_fb_5, 128.0, 64.0, [((1.0 - G_6513.du_.get()) - G_6513.ni_.get()), G_6513.du_.get(), G_6513.ni_.get()], &Arr::<Arr<f64>>::of(vec![G_6513.s0_.get(), self.f_mix_4(&G_6513.s0_.get(), &G_6513.s1_.get(), 0.5), G_6513.s1_.get()]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (g_6518.get(9) > 0.02) {
            self.f_lid_919(&G_6513);
        }
    }

    fn f_square_913(&self, G_6456: &R<S10>) {
        let l_g_CSH_6303 = self.g_CSH_6303.sl();
        let mut P_6457: Arr<f64> = <Arr<f64>>::u();
        let mut n_6458: i64 = 0;
        let mut c_6459: Ta<f32> = <Ta<f32>>::u();
        let mut f_6460: Ta<u8> = <Ta<u8>>::u();
        let mut i_6461: i64 = 0;
        let mut k_6462: f64 = f64::NAN;
        let mut j_6463: f64 = f64::NAN;
        let mut r_6464: f64 = f64::NAN;
        let mut q_6465: f64 = f64::NAN;
        let mut z_6466: f64 = f64::NAN;
        let mut a0_6467: f64 = f64::NAN;
        let mut a1_6468: f64 = f64::NAN;
        let mut a2_6469: f64 = f64::NAN;
        let mut sd_6470: f64 = f64::NAN;
        let mut day_6471: f64 = f64::NAN;
        let mut wd_6472: f64 = f64::NAN;
        let mut wu_6473: f64 = f64::NAN;
        let mut wn_6474: f64 = f64::NAN;
        let mut k0_6475: f64 = f64::NAN;
        let mut k1_6476: f64 = f64::NAN;
        let mut k2_6477: f64 = f64::NAN;
        let mut sn_6478: f64 = f64::NAN;
        let mut s0_6479: f64 = f64::NAN;
        let mut s1_6480: f64 = f64::NAN;
        let mut s2_6481: f64 = f64::NAN;
        let mut F0_6482: f64 = f64::NAN;
        let mut F1_6483: f64 = f64::NAN;
        let mut F2_6484: f64 = f64::NAN;
        let mut w_6485: i64 = 0;
        let mut w1_6486: f64 = f64::NAN;
        let mut R_6487: f64 = f64::NAN;
        let mut V_6488: f64 = f64::NAN;
        let mut U_6489: f64 = f64::NAN;
        let mut fl_6490: f64 = f64::NAN;
        let mut L_6491: Ta<f64> = <Ta<f64>>::u();
        let mut hz_6492: f64 = f64::NAN;
        let mut q_2_9525: f64 = f64::NAN;
        P_6457 = self.g_Q_6293.r().pos_.get();
        n_6458 = P_6457.len();
        c_6459 = self.g_Q_6293.r().c_.get();
        f_6460 = self.g_fb_5.clone();
        a0_6467 = (G_6456.am_.r().get(0) / 236.0);
        a1_6468 = (G_6456.am_.r().get(1) / 236.0);
        a2_6469 = (G_6456.am_.r().get(2) / 236.0);
        sd_6470 = G_6456.g_.r().get(0);
        day_6471 = ((1.0 - G_6456.du_.get()) - G_6456.ni_.get());
        wd_6472 = (day_6471 * sd_6470);
        wu_6473 = (G_6456.du_.get() * sd_6470);
        wn_6474 = (G_6456.ni_.get() * sd_6470);
        k0_6475 = (G_6456.ky_.r().get(0) / 235.0);
        k1_6476 = (G_6456.ky_.r().get(1) / 235.0);
        k2_6477 = (G_6456.ky_.r().get(2) / 235.0);
        sn_6478 = m::max(G_6456.g_.r().get(6), (G_6456.g_.r().get(3) * 0.2));
        s0_6479 = m::min(255.0, ((G_6456.am_.r().get(0) * 1.1) + 18.0));
        s1_6480 = m::min(255.0, ((G_6456.am_.r().get(1) * 1.1) + 18.0));
        s2_6481 = m::min(255.0, ((G_6456.am_.r().get(2) * 1.08) + 24.0));
        F0_6482 = G_6456.fc_.r().get(0);
        F1_6483 = G_6456.fc_.r().get(1);
        F2_6484 = G_6456.fc_.r().get(2);
        fl_6490 = (G_6456.fl_.get() * 0.35);
        L_6491 = self.g_WINL_6300.clone();
        hz_6492 = ((0.05 + (0.02 * G_6456.g_.r().get(1))) + (0.08 * G_6456.g_.r().get(2)));
        i_6461 = 0;;
        'l1: while (i_6461 < n_6458) {
            k_6462 = P_6457.get(i_6461);;
            j_6463 = (k_6462 * 3.0);;
            r_6464 = ((((self.g_Q_6293.r().d_.r().getf(k_6462) * wd_6472) + (self.g_Q_6293.r().u_.r().getf(k_6462) * wu_6473)) + (self.g_Q_6293.r().n_.r().getf(k_6462) * wn_6474)) + fl_6490);;
            if (G_6456.shw_.get() > 0.02) {
                r_6464 = (r_6464 - (((G_6456.shw_.get() * l_g_CSH_6303.getf((k_6462 % 128.0))) * 0.75) * r_6464));;
            }
            R_6487 = (c_6459.getf(j_6463) * (a0_6467 + (k0_6475 * r_6464)));;
            V_6488 = (c_6459.getf((j_6463 + 1.0)) * (a1_6468 + (k1_6476 * r_6464)));;
            U_6489 = (c_6459.getf((j_6463 + 2.0)) * (a2_6469 + (k2_6477 * r_6464)));;
            q_6465 = (((sn_6478 * 1.2) - self.g_Q_6293.r().s_.r().getf(k_6462)) * 5.0);;
            if (q_6465 > 0.0) {
                if (q_6465 > 1.0) {
                    q_6465 = 1.0;;
                }
                R_6487 = (R_6487 + (((s0_6479 + ((k0_6475 * r_6464) * 60.0)) - R_6487) * q_6465));;
                V_6488 = (V_6488 + (((s1_6480 + ((k1_6476 * r_6464) * 60.0)) - V_6488) * q_6465));;
                U_6489 = (U_6489 + (((s2_6481 + ((k2_6477 * r_6464) * 60.0)) - U_6489) * q_6465));;
            }
            z_6466 = self.g_Q_6293.r().z_.r().getf(k_6462);;
            w_6485 = self.g_Q_6293.r().w_.r().getif(k_6462);;
            q_2_9525 = (((G_6456.fg_.get() * z_6466) * 1.25) + (hz_6492 * z_6466));;
            if (q_2_9525 > 0.97) {
                q_2_9525 = 0.97;;
            }
            w1_6486 = (if (w_6485 != 0) { L_6491.get(w_6485) } else { 0.0 });;
            if (w1_6486 > 0.01) {
                R_6487 = (R_6487 + ((255.0 - R_6487) * w1_6486));;
                V_6488 = (V_6488 + ((208.0 - V_6488) * w1_6486));;
                U_6489 = (U_6489 + ((112.0 - U_6489) * w1_6486));;
                q_2_9525 = (q_2_9525 * (1.0 - (0.3 * w1_6486)));;
            }
            f_6460.setf(j_6463, m::min(255.0, (R_6487 + ((F0_6482 - R_6487) * q_2_9525))));;
            f_6460.setf((j_6463 + 1.0), m::min(255.0, (V_6488 + ((F1_6483 - V_6488) * q_2_9525))));;
            f_6460.setf((j_6463 + 2.0), m::min(255.0, (U_6489 + ((F2_6484 - U_6489) * q_2_9525))));;
            i_6461 = i_6461 + 1;
        }
    }

    fn f_T_914(&self, h_6493: [f64; 3], z_6494: f64, d_6495: f64, u_6496: f64, n_6497: f64) -> Arr<f64> {
        let mut v_6498: [f64; 3] = <[f64; 3]>::u();
        let mut G_6499: R<S10> = <R<S10>>::u();
        let mut s_6500: f64 = f64::NAN;
        let mut r_6501: f64 = f64::NAN;
        let mut q_6502: f64 = f64::NAN;
        let mut i_6503: i64 = 0;
        let mut o_6504: Arr<f64> = <Arr<f64>>::u();
        v_6498 = self.f_C_1_0(h_6493);
        G_6499 = self.g_G0_6277.get();
        s_6500 = G_6499.g_.r().get(0);
        r_6501 = ((((((if d_6495.is_nan() { 0.7 } else { d_6495 }) * ((1.0 - G_6499.du_.get()) - G_6499.ni_.get())) * s_6500) + (({ let t0 = u_6496; if tr(t0) { t0 } else { 0.0 } } * G_6499.du_.get()) * s_6500)) + (((if n_6497.is_nan() { 0.3 } else { n_6497 }) * G_6499.ni_.get()) * s_6500)) + (G_6499.fl_.get() * 0.3));
        q_6502 = m::min(0.97, (((G_6499.fg_.get() * z_6494) * 1.25) + (0.05 * z_6494)));
        o_6504 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        i_6503 = 0;;
        'l1: while (i_6503 < 3) {
            r_6501 = (if (r_6501 < 0.0) { 0.0 } else { r_6501 });;
            o_6504.set(i_6503, (vg(&v_6498, i_6503) * ((G_6499.am_.r().get(i_6503) / 236.0) + ((G_6499.ky_.r().get(i_6503) / 235.0) * r_6501))));;
            o_6504.set(i_6503, ((i32f(m::min(255.0, (o_6504.get(i_6503) + ((G_6499.fc_.r().get(i_6503) - o_6504.get(i_6503)) * q_6502)))) | i32i(0)) as f64));;
            i_6503 = i_6503 + 1;
        }
        return o_6504.clone();
    }

    fn f_px_616_1(&self, x_4082: i64, y_4083: f64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8473: i64 = 0;
        let mut y_2_8474: i64 = 0;
        x_2_8473 = self.f_fl__615((x_4082 as f64));;
        y_2_8474 = self.f_fl__615(y_4083);;
        if (((((x_2_8473 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8473 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8474 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8474 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8474 * 128) + x_2_8473) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084[0]);;
            l_g_fb_5.set((i_4086 + 1), c_4084[1]);;
            l_g_fb_5.set((i_4086 + 2), c_4084[2]);;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084[0] - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084[1] - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084[2] - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_awning_929(&self, G_6628: &R<S10>) {
        let mut x_6629: i64 = 0;
        let mut h_6630: i64 = 0;
        let mut w_6631: f64 = f64::NAN;
        let mut c_6632: Arr<f64> = <Arr<f64>>::u();
        let mut y_6633: i64 = 0;
        let mut u_6634: f64 = f64::NAN;
        let mut r_6635: Arr<f64> = <Arr<f64>>::u();
        let mut l_6636: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6637: f64 = f64::NAN;
        let mut s_6638: Arr<f64> = <Arr<f64>>::u();
        let mut c_2_9586: f64 = f64::NAN;
        w_6631 = G_6628.g_.r().get(8);
        r_6635 = self.f_T_914([240.0, 112.0, 96.0], 0.7, 0.9, 0.1, 0.4);
        l_6636 = self.f_T_914([255.0, 248.0, 236.0], 0.7, 1.0, 0.2, 0.5);
        sn_6637 = G_6628.g_.r().get(6);
        s_6638 = self.f_T_914([255.0, 255.0, 255.0], 0.7, 0.6, 0.3, 0.5);
        x_6629 = 0;;
        'l1: while (x_6629 < 11) {
            u_6634 = ((m::sin(((self.g_TT_6274.get() * (2.2 + (w_6631 * 5.0))) - ((x_6629 as f64) * 0.75))) * w_6631) * (0.4 + G_6628.gu_.get()));;
            h_6630 = (3 + (if (u_6634 > 0.25) { (-1) } else { (if (u_6634 < (-0.75)) { 1 } else { 0 }) }));;
            c_6632 = (if (((i32i((x_6629 + 1)) >> (1 & 31)) % 2) != 0) { r_6635.clone() } else { l_6636.clone() });;
            y_6633 = 25;;
            self.f_vl_619_0((42 + x_6629), y_6633, h_6630, &c_6632, f64::NAN);
            self.f_px_616_0((42 + x_6629), ((y_6633 + h_6630) - 1), &self.f_mix_4(&c_6632, &Arr::of(vec![96.0, 72.0, 112.0]), 0.18), f64::NAN);
            if (sn_6637 > (0.2 + (self.f_hsh_900_1(x_6629) * 0.3))) {
                self.f_px_616_0((42 + x_6629), y_6633, &s_6638, f64::NAN);
            }
            if (G_6628.g_.r().get(1) > 0.3) {
                c_2_9586 = (((self.g_TT_6274.get() * 1.5) + self.f_hsh_900_1((x_6629 * 3))) % 1.0);;
                if ((x_6629 % 3) == 0) {
                    self.f_px_616_1((42 + x_6629), (((y_6633 + h_6630) as f64) + (c_2_9586 * 6.0)), [224.0, 240.0, 255.0], (0.7 * G_6628.g_.r().get(1)));
                }
            }
            x_6629 = x_6629 + 1;
        }
    }

    fn f_px_616_2(&self, x_4082: i64, y_4083: f64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8473: i64 = 0;
        let mut y_2_8474: i64 = 0;
        x_2_8473 = self.f_fl__615((x_4082 as f64));;
        y_2_8474 = self.f_fl__615(y_4083);;
        if (((((x_2_8473 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8473 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8474 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8474 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8474 * 128) + x_2_8473) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084.get(0));;
            l_g_fb_5.set((i_4086 + 1), c_4084.get(1));;
            l_g_fb_5.set((i_4086 + 2), c_4084.get(2));;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084.get(0) - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084.get(1) - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084.get(2) - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_tree_926(&self, G_6581: &R<S10>, m_6582: &R<S15>, x0_6583: i64, y0_6584: i64, tx_6585: i64, by_6586: i64, tw_6587: i64, z_6588: f64, sd_6589: i64) {
        let mut x_6590: i64 = 0;
        let mut y_6591: f64 = f64::NAN;
        let mut c_6592: i64 = 0;
        let mut i_6593: i64 = 0;
        let mut f_6594: Ta<u8> = <Ta<u8>>::u();
        let mut w_6595: f64 = f64::NAN;
        let mut sn_6596: f64 = f64::NAN;
        let mut g_6597: f64 = f64::NAN;
        let mut L_6598: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut S1_6599: Arr<f64> = <Arr<f64>>::u();
        let mut S2_6600: Arr<f64> = <Arr<f64>>::u();
        let mut o_6601: i64 = 0;
        let mut r_6602: f64 = f64::NAN;
        let mut b_6603: Arr<f64> = <Arr<f64>>::u();
        let mut b2_6604: Arr<f64> = <Arr<f64>>::u();
        let mut q_6605: f64 = f64::NAN;
        let mut y_2_9564: i64 = 0;
        let mut q_3_9566: f64 = f64::NAN;
        let mut o_3_9568: i64 = 0;
        let mut c_2_9571: Arr<f64> = <Arr<f64>>::u();
        f_6594 = self.g_fb_5.clone();
        w_6595 = G_6581.g_.r().get(8);
        sn_6596 = G_6581.g_.r().get(6);
        g_6597 = (G_6581.gu_.get() * w_6595);
        L_6598 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_T_914([196.0, 228.0, 124.0], z_6588, 1.0, 0.5, 0.9), self.f_T_914([144.0, 204.0, 112.0], z_6588, 0.75, 0.2, 0.5), self.f_T_914([100.0, 172.0, 112.0], z_6588, 0.45, 0.1, 0.25), self.f_T_914([76.0, 144.0, 112.0], z_6588, 0.2, 0.05, 0.1)]);
        S1_6599 = self.f_T_914([248.0, 252.0, 255.0], z_6588, 0.5, 0.4, 0.5);
        S2_6600 = self.f_T_914([212.0, 224.0, 244.0], z_6588, 0.4, 0.2, 0.4);
        b_6603 = self.f_T_914([200.0, 180.0, 164.0], z_6588, 0.7, 0.4, 0.5);
        b2_6604 = self.f_T_914([148.0, 132.0, 140.0], z_6588, 0.4, 0.1, 0.2);
        y_6591 = (((y0_6584 as f64) + m_6582.h_.get()) - 5.0);;
        'l1: while (y_6591 < (by_6586 as f64)) {
            q_6605 = self.f_clamp_2_0((((by_6586 as f64) - y_6591) / 22.0), 0, 1);;
            o_6601 = i64f(m::round((((g_6597 * 1.6) * q_6605) * q_6605)));;
            self.f_rect_617((((tx_6585 + o_6601) - (if (y_6591 > ((by_6586 - 2) as f64)) { 1 } else { 0 })) as f64), y_6591, ((tw_6587 + (if (y_6591 > ((by_6586 - 2) as f64)) { 2 } else { 0 })) as f64), 1.0, &b_6603, f64::NAN);
            self.f_rect_617(((((tx_6585 + tw_6587) - 1) + o_6601) as f64), y_6591, 1.0, 1.0, &b2_6604, f64::NAN);
            if ((((y_6591 * 7.0) + (sd_6589 as f64)) % 5.0) < 2.0) {
                self.f_px_616_2(((tx_6585 + o_6601) + (i32f(y_6591) & i32i(1))), y_6591, &b2_6604, f64::NAN);
            }
            y_6591 = y_6591 + 1.0;
        }
        y_2_9564 = 0;;
        'l2: while ((y_2_9564 as f64) < m_6582.h_.get()) {
            q_3_9566 = ((m_6582.h_.get() - (y_2_9564 as f64)) / m_6582.h_.get());;
            r_6602 = (((0.25 + (w_6595 * 0.8)) * m::sin((((self.g_TT_6274.get() * (1.1 + (w_6595 * 1.3))) + ((y_2_9564 as f64) * 0.5)) + (sd_6589 as f64)))) * 0.8);;
            o_3_9568 = i64f(m::round((((g_6597 * 5.0) * q_3_9566) + r_6602)));;
            x_6590 = 0;;
            'l3: while ((x_6590 as f64) < m_6582.w_.get()) {
                'c3: {
                    c_6592 = m_6582.a_.r().getif((((y_2_9564 as f64) * m_6582.w_.get()) + (x_6590 as f64)));;
                    if !(c_6592 != 0) {
                        break 'c3;
                    }
                    i_6593 = c_6592;;
                    if (((w_6595 > 0.12) && (c_6592 < 4)) && (self.f_TX2_923_0(((x_6590 as f64) + self.g_ST_6276.r().swy_.get()), ((y_2_9564 * 2) + (sd_6589 * 5))) > 0.66)) {
                        i_6593 = (if (c_6592 == 1) { 2 } else { (c_6592 - 1) });;
                    }
                    c_2_9571 = L_6598.get(i_6593);;
                    if (((sn_6596 > 0.05) && (i_6593 < 3)) && (((self.f_hsh_900_0((((x_6590 as f64) * 0.31) + (sd_6589 as f64))) * 0.5) + (((i_6593 - 1) as f64) * 0.35)) < (sn_6596 * 0.95))) {
                        c_2_9571 = (if (i_6593 == 1) { S1_6599.clone() } else { S2_6600.clone() });;
                    }
                    self.f_px_616_0(((x0_6583 + x_6590) + o_3_9568), (y0_6584 + y_2_9564), &c_2_9571, f64::NAN);
                }
                x_6590 = x_6590 + 1;
            }
            y_2_9564 = y_2_9564 + 1;
        }
    }

    fn f_wire_927(&self, G_6606: &R<S10>) {
        self.f_hl_618_0(4, 21, (97 - 4), &self.f_T_914([120.0, 132.0, 168.0], 0.6, 0.0, 0.0, 0.0), 0.3);
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_px_616_3(&self, x_4082: f64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8473: i64 = 0;
        let mut y_2_8474: i64 = 0;
        x_2_8473 = self.f_fl__615(x_4082);;
        y_2_8474 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8473 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8473 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8474 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8474 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8474 * 128) + x_2_8473) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084.get(0));;
            l_g_fb_5.set((i_4086 + 1), c_4084.get(1));;
            l_g_fb_5.set((i_4086 + 2), c_4084.get(2));;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084.get(0) - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084.get(1) - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084.get(2) - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_hl_618_2(&self, x_4104: f64, y_4105: i64, w_4106: i64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, (y_4105 as f64), (w_4106 as f64), 1.0, &c_4107, a_4108);
    }

    fn f_px_616_4(&self, x_4082: f64, y_4083: f64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8473: i64 = 0;
        let mut y_2_8474: i64 = 0;
        x_2_8473 = self.f_fl__615(x_4082);;
        y_2_8474 = self.f_fl__615(y_4083);;
        if (((((x_2_8473 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8473 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8474 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8474 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8474 * 128) + x_2_8473) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084.get(0));;
            l_g_fb_5.set((i_4086 + 1), c_4084.get(1));;
            l_g_fb_5.set((i_4086 + 2), c_4084.get(2));;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084.get(0) - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084.get(1) - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084.get(2) - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_line_624(&self, x0_4147: i64, y0_4148: i64, x1_4149: f64, y1_4150: i64, c_4151: &Arr<f64>, a_4152: f64) {
        let mut c_4151 = c_4151.clone();
        let mut dx_4153: f64 = f64::NAN;
        let mut dy_4154: i64 = 0;
        let mut n_4155: i64 = 0;
        let mut i_4156: i64 = 0;
        dx_4153 = (x1_4149 - (x0_4147 as f64));
        dy_4154 = (y1_4150 - y0_4148);
        n_4155 = 1.max(i64f(m::round(m::max(m::abs(dx_4153), (dy_4154.abs() as f64)))));
        i_4156 = 0;;
        'l1: while (i_4156 <= n_4155) {
            self.f_px_616_4((((x0_4147 as f64) + ((dx_4153 * (i_4156 as f64)) / (n_4155 as f64))) + 0.5), (((y0_4148 as f64) + (((dy_4154 * i_4156) as f64) / (n_4155 as f64))) + 0.5), &c_4151, a_4152);
            i_4156 = i_4156 + 1;
        }
    }

    fn f_px_616_5(&self, x_4082: i64, y_4083: i64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8473: i64 = 0;
        let mut y_2_8474: i64 = 0;
        x_2_8473 = self.f_fl__615((x_4082 as f64));;
        y_2_8474 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8473 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8473 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8474 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8474 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8474 * 128) + x_2_8473) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084[0]);;
            l_g_fb_5.set((i_4086 + 1), c_4084[1]);;
            l_g_fb_5.set((i_4086 + 2), c_4084[2]);;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084[0] - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084[1] - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084[2] - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_px_616_6(&self, x_4082: f64, y_4083: f64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8473: i64 = 0;
        let mut y_2_8474: i64 = 0;
        x_2_8473 = self.f_fl__615(x_4082);;
        y_2_8474 = self.f_fl__615(y_4083);;
        if (((((x_2_8473 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8473 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8474 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8474 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8474 * 128) + x_2_8473) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084[0]);;
            l_g_fb_5.set((i_4086 + 1), c_4084[1]);;
            l_g_fb_5.set((i_4086 + 2), c_4084[2]);;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084[0] - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084[1] - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084[2] - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_tram_928(&self, G_6607: &R<S10>) {
        let mut s_6608: R<S21> = <R<S21>>::u();
        let mut g_6609: Ta<f64> = <Ta<f64>>::u();
        let mut v_6610: f64 = f64::NAN;
        let mut x_6611: i64 = 0;
        let mut d_6612: f64 = f64::NAN;
        let mut i_6613: i64 = 0;
        let mut c_6614: i64 = 0;
        let mut y_6615: i64 = 0;
        let mut on_6616: f64 = f64::NAN;
        let mut sn_6617: f64 = f64::NAN;
        let mut z_6618: f64 = f64::NAN;
        let mut q_6619: f64 = f64::NAN;
        let mut red_6620: Arr<f64> = <Arr<f64>>::u();
        let mut red2_6621: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6622: Arr<f64> = <Arr<f64>>::u();
        let mut cr_6623: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6624: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6625: Arr<f64> = <Arr<f64>>::u();
        let mut gl2_6626: Arr<f64> = <Arr<f64>>::u();
        let mut top_6627: i64 = 0;
        let mut q_3_9575: f64 = f64::NAN;
        let mut q_4_9576: f64 = f64::NAN;
        let mut q_5_9577: f64 = f64::NAN;
        let mut i_2_9579: i64 = 0;
        let mut i_3_9580: i64 = 0;
        let mut i_4_9581: i64 = 0;
        let mut c_3_9583: f64 = f64::NAN;
        s_6608 = self.g_ST_6276.r().tr_.get();
        g_6609 = G_6607.g_.get();
        y_6615 = 25;
        on_6616 = self.f_clamp_2_0((((G_6607.lt_.r().get(3) * 1.8) + G_6607.du_.get()) + G_6607.ni_.get()), 0, 1);
        sn_6617 = g_6609.get(6);
        z_6618 = 0.52;
        top_6627 = (if (((g_6609.get(5) + g_6609.get(7)) + g_6609.get(4)) > 0.6) { 14 } else { 21 });
        if (s_6608.w_.get() > 0.0) {
            {  let t0 = s_6608.w_.get(); let t1 = (t0 - self.g_DT_6275.get()); s_6608.w_.set(t1);  };
            G_6607.tx_.set(-99.0);;
            if (s_6608.w_.get() > 0.0) {
                return;
            }
            s_6608.d_.set((-s_6608.d_.get()));;
            s_6608.x_.set(((if (s_6608.d_.get() > 0.0) { ((-43) - 4) } else { 104 }) as f64));;
            s_6608.v_.set((top_6627 as f64));;
            s_6608.h_.set(3.6);;
        }
        d_6612 = s_6608.d_.get();;
        if (s_6608.h_.get() > 0.0) {
            q_6619 = ((11.0 - s_6608.x_.get()) * d_6612);;
            v_6610 = m::min((top_6627 as f64), m::sqrt((m::max(0.0, q_6619) * 16.0)));;
            {  let t2 = s_6608.v_.get(); let t3 = (t2 + self.f_clamp_2_2((v_6610 - s_6608.v_.get()), ((-self.g_DT_6275.get()) * 22.0), (self.g_DT_6275.get() * 9.0))); s_6608.v_.set(t3);  };
            if (q_6619 < 0.4) {
                s_6608.v_.set(0.0);;
                {  let t4 = s_6608.h_.get(); let t5 = (t4 - self.g_DT_6275.get()); s_6608.h_.set(t5);  };
            }
        } else {
            {  let t6 = s_6608.v_.get(); let t7 = (t6 + self.f_clamp_2_2(((top_6627 as f64) - s_6608.v_.get()), ((-self.g_DT_6275.get()) * 9.0), (self.g_DT_6275.get() * 9.0))); s_6608.v_.set(t7);  };
        }
        {  let t8 = s_6608.x_.get(); let t9 = (t8 + ((d_6612 * s_6608.v_.get()) * self.g_DT_6275.get())); s_6608.x_.set(t9);  };
        if ((s_6608.x_.get() > 105.0) || (s_6608.x_.get() < (((-43) - 5) as f64))) {
            s_6608.w_.set((20.0 + 1e-9));;
            G_6607.tx_.set(-99.0);;
            return;
        }
        x_6611 = i64f(m::round(s_6608.x_.get()));;
        G_6607.tx_.set(((x_6611 + 21) as f64));;
        red_6620 = self.f_T_914([228.0, 80.0, 76.0], z_6618, 0.8, 0.12, 0.4);;
        red2_6621 = self.f_T_914([168.0, 60.0, 80.0], z_6618, 0.5, 0.05, 0.25);;
        lt_6622 = self.f_T_914([248.0, 136.0, 112.0], z_6618, 1.0, 0.25, 0.5);;
        cr_6623 = self.f_T_914([255.0, 240.0, 212.0], z_6618, 0.95, 0.45, 0.7);;
        dk_6624 = self.f_T_914([64.0, 56.0, 88.0], z_6618, 0.15, 0.0, 0.1);;
        gl_6625 = self.f_mix_4(&self.f_T_914([168.0, 208.0, 236.0], z_6618, 0.7, 0.3, 0.5), &Arr::of(vec![255.0, 224.0, 140.0]), (on_6616 * 0.92));;
        gl2_6626 = self.f_mix_4(&self.f_T_914([134.0, 180.0, 220.0], z_6618, 0.6, 0.25, 0.4), &Arr::of(vec![248.0, 196.0, 104.0]), (on_6616 * 0.92));;
        self.f_hl_618_0((x_6611 + 1), (y_6615 + 13), (43 - 2), &dk_6624, 0.4);
        self.f_hl_618_0((x_6611 + 1), (y_6615 + 11), (43 - 2), &dk_6624, 0.75);
        self.f_hl_618_0((x_6611 + 1), (y_6615 + 12), (43 - 2), &dk_6624, 0.4);
        i_6613 = 0;;
        'l1: while (i_6613 < 4) {
            q_3_9575 = ((x_6611 as f64) + vg(&([5.0, 10.0, 29.0, 34.0]), i_6613));;
            self.f_rect_617(q_3_9575, ((y_6615 + 11) as f64), 4.0, 2.0, &self.f_T_914([30.0, 26.0, 52.0], z_6618, 0.1, 0.0, 0.05), f64::NAN);
            self.f_px_616_3(((q_3_9575 + 1.0) + ((i32i(i64f(m::floor(((s_6608.x_.get() * d_6612) * 0.6)))) & i32i(1)) as f64)), (y_6615 + 12), &self.f_T_914([184.0, 180.0, 204.0], z_6618, 0.6, 0.2, 0.4), f64::NAN);
            i_6613 = i_6613 + 1;
        }
        self.f_rect_617((x_6611 as f64), ((y_6615 + 2) as f64), 43.0, 9.0, &red_6620, f64::NAN);
        self.f_vl_619_0(x_6611, (y_6615 + 2), 9, &red2_6621, f64::NAN);
        self.f_vl_619_0(((x_6611 + 43) - 1), (y_6615 + 2), 9, &red2_6621, f64::NAN);
        self.f_rect_617((x_6611 as f64), ((y_6615 + 1) as f64), 43.0, 1.0, &cr_6623, f64::NAN);
        self.f_hl_618_0((x_6611 + 1), y_6615, (43 - 2), &self.f_T_914([200.0, 192.0, 204.0], z_6618, 0.9, 0.3, 0.6), f64::NAN);
        self.f_hl_618_0(x_6611, (y_6615 + 7), 43, &cr_6623, f64::NAN);
        self.f_hl_618_0(x_6611, (y_6615 + 10), 43, &red2_6621, f64::NAN);
        self.f_hl_618_0((x_6611 + 1), (y_6615 + 8), (43 - 2), &lt_6622, f64::NAN);
        i_2_9579 = 0;;
        'l2: while (i_2_9579 < 7) {
            q_4_9576 = ((x_6611 as f64) + vg(&([1.0, 6.0, 12.0, 18.0, 25.0, 31.0, 38.0]), i_2_9579));;
            c_6614 = (if (i_2_9579 == 3) { 6 } else { (if ((i_2_9579 == 0) || (i_2_9579 == 6)) { 4 } else { 5 }) });;
            self.f_rect_617(q_4_9576, ((y_6615 + 3) as f64), (c_6614 as f64), 4.0, &gl_6625, f64::NAN);
            if (i_2_9579 != 3) {
                self.f_px_616_3(q_4_9576, (y_6615 + 6), &gl2_6626, f64::NAN);
                self.f_hl_618_2(q_4_9576, (y_6615 + 3), c_6614, &gl2_6626, f64::NAN);
            }
            i_2_9579 = i_2_9579 + 1;
        }
        self.f_rect_617(((x_6611 + 18) as f64), ((y_6615 + 7) as f64), 6.0, 3.0, &gl2_6626, f64::NAN);
        self.f_vl_619_0((x_6611 + 17), (y_6615 + 3), 7, &cr_6623, f64::NAN);
        self.f_vl_619_0((x_6611 + 24), (y_6615 + 3), 7, &cr_6623, f64::NAN);
        self.f_vl_619_0((x_6611 + 20), (y_6615 + 3), 7, &red2_6621, f64::NAN);
        self.f_vl_619_0((x_6611 + 21), (y_6615 + 3), 7, &red2_6621, f64::NAN);
        self.f_hl_618_0((x_6611 + 18), (y_6615 + 10), 6, &dk_6624, f64::NAN);
        self.f_rect_617(((x_6611 + 20) as f64), ((y_6615 - 1) as f64), 4.0, 1.0, &dk_6624, f64::NAN);
        self.f_line_624((x_6611 + 21), (y_6615 - 2), (((x_6611 + 21) as f64) - (d_6612 * 4.0)), 22, &dk_6624, f64::NAN);
        self.f_hl_618_2((((x_6611 + 20) as f64) - (d_6612 * 4.0)), 21, 3, &dk_6624, f64::NAN);
        if (sn_6617 > 0.1) {
            self.f_hl_618_0((x_6611 + 1), (y_6615 - 1), (43 - 2), &self.f_T_914([255.0, 255.0, 255.0], z_6618, 0.6, 0.4, 0.5), self.f_clamp_2_2((sn_6617 * 2.0), 0.0, 1.0));
        }
        if (sn_6617 > 0.6) {
            self.f_hl_618_0((x_6611 + 3), (y_6615 - 2), 14, &self.f_T_914([255.0, 255.0, 255.0], z_6618, 0.6, 0.4, 0.5), f64::NAN);
        }
        i_3_9580 = (if (d_6612 > 0.0) { ((x_6611 + 43) - 3) } else { (x_6611 + 1) });;
        self.f_rect_617((i_3_9580 as f64), ((y_6615 + 8) as f64), 2.0, 2.0, &self.f_mix_4(&self.f_T_914([232.0, 228.0, 216.0], z_6618, f64::NAN, f64::NAN, f64::NAN), &Arr::of(vec![255.0, 251.0, 224.0]), m::max(on_6616, G_6607.fg_.get())), f64::NAN);
        self.f_px_616_5((if (d_6612 > 0.0) { (x_6611 + 1) } else { ((x_6611 + 43) - 2) }), (y_6615 + 9), [255.0, 96.0, 72.0], f64::NAN);
        q_5_9577 = m::max((on_6616 * (1.0 - (G_6607.fg_.get() * 0.5))), (G_6607.fg_.get() * 0.5));;
        if (q_5_9577 > 0.1) {
            self.f_lite_904_0((if (d_6612 > 0.0) { ((x_6611 + 43) + 3) } else { (x_6611 - 4) }), (y_6615 + 11), 11, 4, (q_5_9577 * 0.42), 1, 0.82, 0.46);
        }
        if (on_6616 > 0.1) {
            self.f_lite_904_0((x_6611 + 21), (y_6615 + 5), 30, 9, (on_6616 * 0.2), 1, 0.7, 0.3);
        }
        if ((g_6609.get(11) > 0.3) && (s_6608.v_.get() > 5.0)) {
            i_4_9581 = 0;;
            'l3: while (i_4_9581 < 6) {
                c_3_9583 = (((self.g_TT_6274.get() * 2.4) + ((i_4_9581 as f64) * 0.37)) % 1.0);;
                self.f_px_616_6(((((x_6611 + (if (d_6612 > 0.0) { 6 } else { 36 })) as f64) - ((d_6612 * c_3_9583) * 7.0)) + ((((i_4_9581 % 2) * 24) as f64) * d_6612)), (((y_6615 + 13) as f64) - (m::sin((c_3_9583 * 3.141592653589793)) * 3.0)), [232.0, 244.0, 255.0], ((0.7 * g_6609.get(11)) * (1.0 - (c_3_9583 * 0.5))));
                i_4_9581 = i_4_9581 + 1;
            }
        }
    }

    fn f_clamp_2_3(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_wetGround_936(&self, G_6708: &R<S10>) {
        let mut g_6709: Ta<f64> = <Ta<f64>>::u();
        let mut a_6710: f64 = f64::NAN;
        let mut x_6711: i64 = 0;
        let mut y_6712: i64 = 0;
        let mut i_6713: i64 = 0;
        let mut j_6714: i64 = 0;
        let mut f_6715: Ta<u8> = <Ta<u8>>::u();
        let mut q_6716: f64 = f64::NAN;
        let mut o_6717: i64 = 0;
        let mut k_6719: f64 = f64::NAN;
        let mut o_2_9664: i64 = 0;
        g_6709 = G_6708.g_.get();
        a_6710 = self.f_clamp_2_2(g_6709.get(11), 0.0, 1.0);
        f_6715 = self.g_fb_5.clone();
        k_6719 = (0.5 + (0.12 * G_6708.ni_.get()));;
        if (a_6710 < 0.02) {
            return;
        }
        y_6712 = 47;;
        'l1: while (y_6712 > 38) {
            x_6711 = 4;;
            'l2: while (x_6711 < 97) {
                'c2: {
                    if (m::abs((self.g_Q_6293.r().z_.r().get(((y_6712 * 128) + x_6711)) - 0.3)) < 0.001) {
                        break 'c2;
                    }
                    j_6714 = (38 - i64f(m::round((((y_6712 - 38) as f64) * 1.9))));;
                    o_6717 = i64f(m::round((m::sin(((((y_6712 as f64) * 1.9) + (self.g_TT_6274.get() * 2.0)) + ((x_6711 as f64) * 0.12))) * 0.9)));;
                    i_6713 = (((y_6712 * 128) + x_6711) * 3);;
                    o_2_9664 = (((j_6714 * 128) + self.f_clamp_2_3((x_6711 + o_6717), 4, (97 - 1))) * 3);;
                    q_6716 = (a_6710 * k_6719);;
                    { let t0 = i_6713; let t1 = f_6715.geti(t0); let t2 = ((t1 as f64) + ((((f_6715.geti(o_2_9664) as f64) * 1.02) - (f_6715.geti(i_6713) as f64)) * q_6716)); f_6715.set(t0, t2);  };
                    { let t3 = (i_6713 + 1); let t4 = f_6715.geti(t3); let t5 = ((t4 as f64) + ((((f_6715.geti((o_2_9664 + 1)) as f64) * 1.02) - (f_6715.geti((i_6713 + 1)) as f64)) * q_6716)); f_6715.set(t3, t5);  };
                    { let t6 = (i_6713 + 2); let t7 = f_6715.geti(t6); let t8 = ((t7 as f64) + ((m::min(250.0, ((f_6715.geti((o_2_9664 + 2)) as f64) * 1.08)) - (f_6715.geti((i_6713 + 2)) as f64)) * q_6716)); f_6715.set(t6, t8);  };
                }
                x_6711 = x_6711 + 1;
            }
            y_6712 = y_6712 - 1;
        }
    }

    fn f_lightPath_937(&self, G_6720: &R<S10>) {
        let mut s_6721: f64 = f64::NAN;
        let mut a_6722: f64 = f64::NAN;
        let mut y_6723: i64 = 0;
        let mut w_6724: f64 = f64::NAN;
        let mut i_6725: f64 = f64::NAN;
        let mut c_6726: Arr<f64> = <Arr<f64>>::u();
        s_6721 = G_6720.g_.r().get(0);
        a_6722 = (((G_6720.du_.get() * 0.8) + (G_6720.ni_.get() * 0.42)) * self.f_clamp_2_0(((s_6721 * 1.5) - 0.4), 0, 1));
        if (a_6722 < 0.02) {
            return;
        }
        c_6726 = self.f_mix_4(&Arr::of(vec![255.0, 232.0, 160.0]), &Arr::of(vec![200.0, 220.0, 255.0]), G_6720.ni_.get());;
        y_6723 = 39;;
        'l1: while (y_6723 < 48) {
            w_6724 = (3.0 + (((y_6723 - 36) as f64) * 1.1));;
            i_6725 = (m::sin((((y_6723 as f64) * 2.1) + (self.g_TT_6274.get() * 0.7))) * 1.2);;
            self.f_hl_618_1(((67.0 - w_6724) + i_6725), y_6723, ((w_6724 * 2.0) + 1.0), &c_6726, (a_6722 * (if ((y_6723 % 2) != 0) { 0.34 } else { 0.2 })));
            y_6723 = y_6723 + 1;
        }
    }

    fn f_basin_982(&self, G_7064: &R<S10>) {
        let mut a_7065: Arr<f64> = <Arr<f64>>::u();
        if !(self.g_Q_6293.r().b_.get()).some() {
            { let t0 = self.g_Q_6293.get(); let t1 = (self.g_Q_6293.r().pos_.get()).filter(|b0_: f64, b1_: i64| -> bool { let mut k_7066: f64 = b0_;         return (m::abs((self.g_Q_6293.r().z_.r().getf(k_7066) - 0.3)) < 0.001);
 }); t0.b_.set(t1); };
        }
        a_7065 = self.g_Q_6293.r().pos_.get();
        self.g_Q_6293.r().pos_.set(self.g_Q_6293.r().b_.get());;
        self.f_square_913(&G_7064);
        self.g_Q_6293.r().pos_.set(a_7065.clone());;
    }

    fn f_lampposts_930(&self, G_6639: &R<S10>) {
        let mut i_6640: i64 = 0;
        let mut x_6641: i64 = 0;
        let mut y_6642: i64 = 0;
        let mut c_6643: Arr<f64> = <Arr<f64>>::u();
        let mut on_6644: f64 = f64::NAN;
        let mut g_6645: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6646: f64 = f64::NAN;
        c_6643 = self.f_T_914([76.0, 116.0, 128.0], 0.5, 0.4, 0.2, 0.3);
        on_6644 = G_6639.lt_.r().get(2);
        sn_6646 = G_6639.g_.r().get(6);
        i_6640 = 0;;
        'l1: while (i_6640 < 2) {
            x_6641 = (if (i_6640 != 0) { 87 } else { 39 });;
            y_6642 = 21;;
            self.f_vl_619_0(x_6641, (y_6642 + 3), 16, &c_6643, f64::NAN);
            self.f_hl_618_0((x_6641 - 1), 39, 3, &c_6643, f64::NAN);
            g_6645 = self.f_mix_4(&self.f_T_914([232.0, 240.0, 244.0], 0.5, 0.8, 0.3, 0.5), &Arr::of(vec![255.0, 242.0, 184.0]), m::min(1.0, on_6644));;
            self.f_rect_617(((x_6641 - 1) as f64), (y_6642 as f64), 3.0, 3.0, &g_6645, f64::NAN);
            self.f_hl_618_0((x_6641 - 1), (y_6642 - 1), 3, &c_6643, f64::NAN);
            self.f_hl_618_0((x_6641 - 1), (y_6642 + 3), 3, &c_6643, f64::NAN);
            if (sn_6646 > 0.3) {
                self.f_hl_618_0((x_6641 - 1), (y_6642 - 2), 3, &Arr::of(vec![244.0, 248.0, 255.0]), (self.f_clamp_2_0(((sn_6646 * 2.0) - 0.5), 0, 1) * (1.0 - (G_6639.ni_.get() * 0.3))));
            }
            i_6640 = i_6640 + 1;
        }
    }

    fn f_leaves_934(&self, G_6680: &R<S10>, front_6681: bool) {
        let mut i_6682: i64 = 0;
        let mut a_6683: f64 = f64::NAN;
        let mut q_6684: f64 = f64::NAN;
        let mut r_6685: f64 = f64::NAN;
        let mut x_6686: f64 = f64::NAN;
        let mut y_6687: f64 = f64::NAN;
        let mut w_6688: f64 = f64::NAN;
        let mut n_6689: i64 = 0;
        let mut am_6690: f64 = f64::NAN;
        let mut h_6691: f64 = f64::NAN;
        let mut c_6692: Arr<f64> = <Arr<f64>>::u();
        w_6688 = G_6680.g_.r().get(8);
        n_6689 = 24;
        am_6690 = self.f_clamp_2_0(((0.2 + (w_6688 * 1.1)) - (G_6680.g_.r().get(6) * 0.5)), 0, 1);
        i_6682 = 0;;
        'l1: while (i_6682 < n_6689) {
            'c1: {
                q_6684 = self.f_clamp_2_0((((am_6690 * 1.25) - ((i_6682 as f64) / (n_6689 as f64))) * 4.0), 0, 1);;
                if (q_6684 <= 0.0) {
                    break 'c1;
                }
                a_6683 = ((self.g_ST_6276.r().la_.get() * (0.8 + (self.f_hsh_900_1(i_6682) * 0.4))) + ((i_6682 as f64) * 2.4));;
                if ((m::sin(a_6683) > 0.0) != front_6681) {
                    break 'c1;
                }
                r_6685 = (1.0 + ((1.0 - q_6684) * 4.0));;
                h_6691 = ((self.g_ST_6276.r().lh_.get() * (0.3 + (self.f_hsh_900_1((i_6682 * 5)) * 0.9))) * w_6688);;
                x_6686 = (67.0 + ((m::cos(a_6683) * (19.0 + (self.f_hsh_900_1((i_6682 * 3)) * 9.0))) * r_6685));;
                y_6687 = ((42.0 + (m::sin(a_6683) * 4.6)) - ((h_6691 * 15.0) * (0.6 + (0.4 * m::sin(((a_6683 * 1.7) + (i_6682 as f64)))))));;
                if (((y_6687 > 46.4) || (x_6686 < 4.0)) || (x_6686 > ((97 - 2) as f64))) {
                    break 'c1;
                }
                c_6692 = self.f_T_914((Arr::<[f64; 3]>::of(vec![[252.0, 212.0, 88.0], [240.0, 168.0, 72.0], [200.0, 220.0, 100.0]])).get((i_6682 % 3)), 0.3, 0.9, 0.5, 0.7);;
                if (h_6691 > 0.15) {
                    if (m::sin(((self.g_TT_6274.get() * 5.0) + (i_6682 as f64))) > 0.0) {
                        self.f_gp_901_0(x_6686, y_6687, 2, 1, &c_6692, f64::NAN);
                    } else {
                        self.f_gp_901_0(x_6686, y_6687, 1, 2, &c_6692, f64::NAN);
                    }
                } else {
                    self.f_gp_901_0(x_6686, y_6687, 2, 1, &c_6692, f64::NAN);
                }
            }
            i_6682 = i_6682 + 1;
        }
    }

    fn f_lite_904_2(&self, cx_6400: i64, cy_6401: i64, rx_6402: f64, ry_6403: f64, g_6404: f64, r1_6405: i64, g1_6406: f64, b1_6407: f64) {
        let mut ya_6408: f64 = f64::NAN;
        let mut yb_6409: f64 = f64::NAN;
        let mut xa_6410: f64 = f64::NAN;
        let mut xb_6411: f64 = f64::NAN;
        let mut x_6412: f64 = f64::NAN;
        let mut y_6413: f64 = f64::NAN;
        let mut d_6414: f64 = f64::NAN;
        let mut v_6415: f64 = f64::NAN;
        let mut i_6416: f64 = f64::NAN;
        let mut f_6417: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9486: f64 = f64::NAN;
        if (g_6404 < 0.02) {
            return;
        }
        ya_6408 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil(((cy_6401 as f64) - ry_6403))) as f64));
        yb_6409 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor(((cy_6401 as f64) + ry_6403))) as f64));
        xa_6410 = m::max(self.g_clip_6.x0_.get(), (i64f(m::ceil(((cx_6400 as f64) - rx_6402))) as f64));
        xb_6411 = m::min((self.g_clip_6.x1_.get() - 1.0), (i64f(m::floor(((cx_6400 as f64) + rx_6402))) as f64));
        f_6417 = self.g_fb_5.clone();
        y_6413 = ya_6408;;
        'l1: while (y_6413 <= yb_6409) {
            v_6415 = ((y_6413 - (cy_6401 as f64)) / ry_6403);;
            v_6415 = (v_6415 * v_6415);;
            x_6412 = xa_6410;; i_6416 = (((y_6413 * 128.0) + xa_6410) * 3.0);;
            'l2: while (x_6412 <= xb_6411) {
                'c2: {
                    d_6414 = ((x_6412 - (cx_6400 as f64)) / rx_6402);;
                    d_2_9486 = ((1.0 - (d_6414 * d_6414)) - v_6415);;
                    if (d_2_9486 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9486 = (d_2_9486 * ((d_2_9486 * g_6404) * 255.0));;
                    f_6417.setf(i_6416, m::min(255.0, ((f_6417.getif(i_6416) as f64) + (d_2_9486 * (r1_6405 as f64)))));;
                    f_6417.setf((i_6416 + 1.0), m::min(255.0, ((f_6417.getif((i_6416 + 1.0)) as f64) + (d_2_9486 * g1_6406))));;
                    f_6417.setf((i_6416 + 2.0), m::min(255.0, ((f_6417.getif((i_6416 + 2.0)) as f64) + (d_2_9486 * b1_6407))));;
                }
                x_6412 = x_6412 + 1.0; i_6416 = (i_6416 + 3.0);;
            }
            y_6413 = y_6413 + 1.0;
        }
    }

    fn f_lampglow_931(&self, G_6647: &R<S10>) {
        let mut i_6648: i64 = 0;
        let mut x_6649: i64 = 0;
        let mut on_6650: f64 = f64::NAN;
        let mut f_6651: f64 = f64::NAN;
        on_6650 = G_6647.lt_.r().get(2);
        f_6651 = G_6647.fg_.get();
        if (on_6650 < 0.03) {
            return;
        }
        i_6648 = 0;;
        'l1: while (i_6648 < 2) {
            x_6649 = (if (i_6648 != 0) { 87 } else { 39 });;
            self.f_lite_904_2(x_6649, 22, (9.0 + (f_6651 * 9.0)), (8.0 + (f_6651 * 7.0)), (on_6650 * (0.55 - (f_6651 * (0.38 - (0.2 * G_6647.ni_.get()))))), 1, 0.76, 0.36);
            self.f_lite_904_0(x_6649, 42, 20, 5, ((on_6650 * 0.3) * ((0.3 + (0.7 * G_6647.ni_.get())) + (0.4 * G_6647.du_.get()))), 1, 0.7, 0.3);
            i_6648 = i_6648 + 1;
        }
    }

    fn f_lite_904_3(&self, cx_6400: i64, cy_6401: i64, rx_6402: i64, ry_6403: i64, g_6404: f64, r1_6405: f64, g1_6406: f64, b1_6407: f64) {
        let mut ya_6408: f64 = f64::NAN;
        let mut yb_6409: f64 = f64::NAN;
        let mut xa_6410: f64 = f64::NAN;
        let mut xb_6411: f64 = f64::NAN;
        let mut x_6412: f64 = f64::NAN;
        let mut y_6413: f64 = f64::NAN;
        let mut d_6414: f64 = f64::NAN;
        let mut v_6415: f64 = f64::NAN;
        let mut i_6416: f64 = f64::NAN;
        let mut f_6417: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9486: f64 = f64::NAN;
        if (g_6404 < 0.02) {
            return;
        }
        ya_6408 = m::max(self.g_clip_6.y0_.get(), ((cy_6401 - ry_6403) as f64));
        yb_6409 = m::min((self.g_clip_6.y1_.get() - 1.0), ((cy_6401 + ry_6403) as f64));
        xa_6410 = m::max(self.g_clip_6.x0_.get(), ((cx_6400 - rx_6402) as f64));
        xb_6411 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6400 + rx_6402) as f64));
        f_6417 = self.g_fb_5.clone();
        y_6413 = ya_6408;;
        'l1: while (y_6413 <= yb_6409) {
            v_6415 = ((y_6413 - (cy_6401 as f64)) / (ry_6403 as f64));;
            v_6415 = (v_6415 * v_6415);;
            x_6412 = xa_6410;; i_6416 = (((y_6413 * 128.0) + xa_6410) * 3.0);;
            'l2: while (x_6412 <= xb_6411) {
                'c2: {
                    d_6414 = ((x_6412 - (cx_6400 as f64)) / (rx_6402 as f64));;
                    d_2_9486 = ((1.0 - (d_6414 * d_6414)) - v_6415);;
                    if (d_2_9486 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9486 = (d_2_9486 * ((d_2_9486 * g_6404) * 255.0));;
                    f_6417.setf(i_6416, m::min(255.0, ((f_6417.getif(i_6416) as f64) + (d_2_9486 * r1_6405))));;
                    f_6417.setf((i_6416 + 1.0), m::min(255.0, ((f_6417.getif((i_6416 + 1.0)) as f64) + (d_2_9486 * g1_6406))));;
                    f_6417.setf((i_6416 + 2.0), m::min(255.0, ((f_6417.getif((i_6416 + 2.0)) as f64) + (d_2_9486 * b1_6407))));;
                }
                x_6412 = x_6412 + 1.0; i_6416 = (i_6416 + 3.0);;
            }
            y_6413 = y_6413 + 1.0;
        }
    }

    fn f_TX2_923_1(&self, x_6564: i64, y_6565: f64) -> f64 {
        return self.g_NT_6312.r().get((i32i(i32i(i32i((i32i(i64f(m::floor(y_6565))) & i32i(63))) << (7 & 31))) | i32i((i32i(x_6564) & i32i(127)))));
    }

    fn f_vl_619_1(&self, x_4109: f64, y_4110: i64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617(x_4109, (y_4110 as f64), 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_vl_619_2(&self, x_4109: i64, y_4110: f64, h_4111: f64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617((x_4109 as f64), y_4110, 1.0, h_4111, &c_4112, a_4113);
    }

    fn f_fountain_932(&self, G_6652: &R<S10>) {
        let mut g_6653: Ta<f64> = <Ta<f64>>::u();
        let mut ice_6654: f64 = f64::NAN;
        let mut i_6655: i64 = 0;
        let mut j_6656: i64 = 0;
        let mut x_6657: f64 = f64::NAN;
        let mut y_6658: i64 = 0;
        let mut q_6659: f64 = f64::NAN;
        let mut t_6660: f64 = f64::NAN;
        let mut w_6661: f64 = f64::NAN;
        let mut wc_6662: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6663: Arr<f64> = <Arr<f64>>::u();
        let mut st_6664: Arr<f64> = <Arr<f64>>::u();
        let mut a_6665: f64 = f64::NAN;
        let mut jh_6666: f64 = f64::NAN;
        let mut bend_6667: f64 = f64::NAN;
        let mut z_6668: f64 = f64::NAN;
        let mut sn_6669: f64 = f64::NAN;
        let mut n_6670: i64 = 0;
        let mut ml_6671: Arr<f64> = <Arr<f64>>::u();
        let mut wc_2_9593: Arr<f64> = <Arr<f64>>::u();
        let mut wc_3_9594: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9595: i64 = 0;
        let mut y_3_9596: f64 = f64::NAN;
        let mut y_4_9597: i64 = 0;
        let mut n_3_9599: i64 = 0;
        let mut n_4_9600: i64 = 0;
        let mut n_5_9601: i64 = 0;
        let mut n_6_9602: i64 = 0;
        let mut i_3_9604: i64 = 0;
        let mut i_4_9605: i64 = 0;
        let mut i_5_9606: i64 = 0;
        let mut i_6_9607: i64 = 0;
        let mut i_7_9608: i64 = 0;
        let mut q_3_9610: f64 = f64::NAN;
        let mut q_4_9611: f64 = f64::NAN;
        let mut q_5_9612: Arr<f64> = <Arr<f64>>::u();
        let mut q_6_9613: f64 = f64::NAN;
        let mut q_7_9614: f64 = f64::NAN;
        let mut x_3_9616: f64 = f64::NAN;
        let mut x_4_9617: f64 = f64::NAN;
        let mut x_5_9618: i64 = 0;
        let mut x_6_9619: i64 = 0;
        let mut a_3_9621: f64 = f64::NAN;
        let mut a_4_9622: f64 = f64::NAN;
        let mut a_5_9623: f64 = f64::NAN;
        let mut j_3_9625: i64 = 0;
        let mut j_4_9626: i64 = 0;
        let mut j_5_9627: i64 = 0;
        g_6653 = G_6652.g_.get();
        ice_6654 = g_6653.get(17);
        t_6660 = self.g_TT_6274.get();
        jh_6666 = g_6653.get(16);
        bend_6667 = ((m::max(0.0, (g_6653.get(8) - 0.35)) * 1.5) * (0.35 + (G_6652.gu_.get() * 1.1)));
        z_6668 = 0.3;
        sn_6669 = g_6653.get(6);
        wc_6662 = self.f_mix_4(&self.f_T_914([112.0, 188.0, 224.0], z_6668, 0.5, 0.5, 0.4), &G_6652.s1_.get(), 0.28);;
        wc_2_9593 = self.f_mix_4(&wc_6662, &G_6652.s1_.get(), ((0.5 * g_6653.get(10)) + (G_6652.fl_.get() * 0.4)));;
        wc_3_9594 = self.f_mix_4(&wc_2_9593, &self.f_T_914([220.0, 236.0, 248.0], z_6668, 0.4, 0.3, 0.4), (ice_6654 * 0.85));;
        hi_6663 = self.f_mix_4(&self.f_T_914([224.0, 246.0, 255.0], z_6668, 0.9, 1.0, 0.9), &wc_3_9594, (ice_6654 * 0.6));;
        st_6664 = self.f_T_914([240.0, 228.0, 220.0], z_6668, 0.9, 0.2, 0.4);;
        y_6658 = (-2);;
        'l1: while (y_6658 <= 2) {
            n_6670 = i64f(m::round((14.0 * m::sqrt((1.0 - (((y_6658 * y_6658) as f64) / 8.0))))));;
            self.f_hl_618_0((67 - n_6670), (39 + y_6658), ((n_6670 * 2) + 1), &(if (y_6658 < 0) { self.f_mix_4(&wc_3_9594, &Arr::of(vec![88.0, 120.0, 168.0]), 0.12) } else { wc_3_9594.clone() }), f64::NAN);
            y_6658 = y_6658 + 1;
        }
        if (ice_6654 < 0.8) {
            i_6655 = 0;;
            'l2: while (i_6655 < 5) {
                q_6659 = (((t_6660 * 0.35) + ((i_6655 as f64) / 5.0)) % 1.0);;
                x_6657 = (3.0 + (q_6659 * 11.0));;
                a_6665 = (((1.0 - q_6659) * (1.0 - ice_6654)) * (0.35 + (jh_6666 * 0.5)));;
                y_2_9595 = i64f(m::round((q_6659 * 2.0)));;
                self.f_hl_618_2((67.0 - x_6657), ((39 - 1) + (i32i(i_6655) & i32i(1))), 3, &hi_6663, a_6665);
                self.f_hl_618_2(((67.0 + x_6657) - 3.0), (39 + (i32i(i_6655) & i32i(1))), 3, &hi_6663, a_6665);
                self.f_hl_618_1((67.0 - (x_6657 * 0.5)), (39 + y_2_9595), x_6657, &hi_6663, (a_6665 * 0.8));
                i_6655 = i_6655 + 1;
            }
        }
        if (sn_6669 > 0.3) {
            i_3_9604 = 0;;
            'l3: while (i_3_9604 < 7) {
                self.f_hl_618_0(((67 - 12) + (i_3_9604 * 4)), ((39 - 1) + (i_3_9604 % 3)), (2 + (i_3_9604 % 2)), &Arr::of(vec![255.0, 255.0, 255.0]), ((sn_6669 - 0.3) * (0.8 - (0.4 * G_6652.ni_.get()))));
                i_3_9604 = i_3_9604 + 1;
            }
        }
        if (G_6652.lt_.r().get(4) > 0.03) {
            self.f_lite_904_3(67, (39 - 1), 19, 12, (G_6652.lt_.r().get(4) * 0.45), 0.4, 0.95, 0.85);
        }
        if (g_6653.get(3) > 0.05) {
            i_4_9605 = 0;;
            'l4: while (i_4_9605 < 9) {
                q_3_9610 = ((t_6660 * 2.4) + self.f_hsh_900_1((i_4_9605 * 3)));;
                n_3_9599 = i64f(m::floor(q_3_9610));;
                q_3_9610 = (q_3_9610 - (n_3_9599 as f64));;
                if (self.f_hsh_900_0(((i_4_9605 as f64) + ((n_3_9599 as f64) * 0.7))) < g_6653.get(3)) {
                    self.f_gp_901_0((((67 - 11) as f64) + (self.f_hsh_900_1(((i_4_9605 * 5) + n_3_9599)) * 22.0)), (39.0 - (m::sin((q_3_9610 * 3.141592653589793)) * 4.0)), 1, 2, &Arr::of(vec![255.0, 255.0, 255.0]), 0.9);
                }
                i_4_9605 = i_4_9605 + 1;
            }
        }
        self.f_rect_617(((67 - 1) as f64), 31.0, 3.0, 9.0, &st_6664, f64::NAN);
        self.f_vl_619_0((67 + 1), 31, 9, &self.f_T_914([184.0, 164.0, 180.0], z_6668, 0.4, 0.1, 0.2), f64::NAN);
        self.f_hl_618_0((67 - 2), 40, 5, &st_6664, f64::NAN);
        self.f_hl_618_0((67 - 7), 30, 15, &st_6664, f64::NAN);
        self.f_hl_618_0((67 - 5), 31, 11, &self.f_T_914([208.0, 192.0, 196.0], z_6668, 0.6, 0.1, 0.25), f64::NAN);
        self.f_hl_618_0((67 - 3), 32, 7, &self.f_T_914([184.0, 164.0, 180.0], z_6668, 0.4, 0.05, 0.2), f64::NAN);
        self.f_hl_618_0((67 - 6), 29, 13, &hi_6663, f64::NAN);
        self.f_rect_617(((67 - 1) as f64), 27.0, 3.0, 2.0, &st_6664, f64::NAN);
        if (sn_6669 > 0.1) {
            n_4_9600 = i64f(m::round((self.f_clamp_2_0((sn_6669 * 1.6), 0, 1) * 6.0)));;
            self.f_hl_618_0((67 - n_4_9600), 29, ((n_4_9600 * 2) + 1), &self.f_T_914([255.0, 255.0, 255.0], z_6668, 0.7, 0.5, 0.6), f64::NAN);
            if (sn_6669 > 0.55) {
                self.f_hl_618_0((67 - 4), 28, 9, &self.f_T_914([255.0, 255.0, 255.0], z_6668, 0.7, 0.5, 0.6), f64::NAN);
                self.f_hl_618_0((67 - 1), 26, 3, &self.f_T_914([255.0, 255.0, 255.0], z_6668, 0.7, 0.5, 0.6), f64::NAN);
            }
        }
        i_5_9606 = 0;;
        'l5: while (i_5_9606 < 8) {
            x_3_9616 = vg(&([-7.0, -6.0, -4.0, -3.0, 3.0, 4.0, 6.0, 7.0]), i_5_9606);;
            a_3_9621 = ((1.0 - ice_6654) * self.f_clamp_2_0((jh_6666 * 2.2), 0, 1));;
            if (a_3_9621 > 0.05) {
                j_6656 = 0;;
                'l6: while (j_6656 < 8) {
                    q_4_9611 = self.f_TX2_923_1(((i_5_9606 * 9) + 3), (((j_6656 as f64) * 2.2) - (t_6660 * 13.0)));;
                    if (q_4_9611 > 0.44) {
                        self.f_px_616_3((((67.0 + x_3_9616) + ((if (m::abs(x_3_9616) > 5.0) { ((if (x_3_9616 > 0.0) { 1 } else { (-1) }) * 1.min((i32i(j_6656) >> (1 & 31)))) } else { 0 }) as f64)) + (((bend_6667 * (j_6656 as f64)) * (j_6656 as f64)) * 0.05)), (31 + j_6656), &hi_6663, (a_3_9621 * (if (q_4_9611 > 0.55) { 0.95 } else { 0.55 })));
                    }
                    j_6656 = j_6656 + 1;
                }
            }
            if (ice_6654 > 0.05) {
                n_5_9601 = i64f(m::round((ice_6654 * vg(&([7.0, 4.0, 6.0, 3.0, 5.0, 6.0, 3.0, 7.0]), i_5_9606))));;
                q_5_9612 = self.f_T_914([224.0, 240.0, 255.0], z_6668, 0.9, 0.9, 0.8);;
                self.f_vl_619_1((67.0 + x_3_9616), 31, n_5_9601, &q_5_9612, f64::NAN);
                if (n_5_9601 > 4) {
                    self.f_px_616_3(((67.0 + x_3_9616) + ((if (x_3_9616 > 0.0) { (-1) } else { 1 }) as f64)), 32, &self.f_T_914([168.0, 200.0, 236.0], z_6668, 0.7, 0.6, 0.6), f64::NAN);
                }
            }
            i_5_9606 = i_5_9606 + 1;
        }
        if (jh_6666 > 0.03) {
            ml_6671 = self.f_mix_4(&hi_6663, &wc_3_9594, 0.5);
            w_6661 = (jh_6666 * 10.0);;
            a_4_9622 = self.f_clamp_2_0(((bend_6667 * 1.6) - 0.35), 0, 1);;
            i_6_9607 = 0;;
            'l7: while (i_6_9607 < 7) {
                j_3_9625 = 0;;
                'l8: while (j_3_9625 < 9) {
                    'c8: {
                        q_6_9613 = (((t_6660 * 0.95) + (((j_3_9625 as f64) + (0.8 * self.f_hsh_900_1(((i_6_9607 * 7) + (j_3_9625 * 3))))) / 9.0)) % 1.0);;
                        x_4_9617 = ((((((i_6_9607 - 3) as f64) * 1.9) * q_6_9613) * (1.0 - (a_4_9622 * 0.75))) + (((bend_6667 * 13.0) * q_6_9613) * q_6_9613));;
                        y_3_9596 = (27.0 - ((((4.0 * w_6661) * q_6_9613) * (1.0 - q_6_9613)) * (1.0 - (((i_6_9607 - 3).abs() as f64) * (0.1 + (a_4_9622 * 0.06))))));;
                        if ((q_6_9613 > 0.85) && (y_3_9596 > 28.0)) {
                            break 'c8;
                        }
                        if (a_4_9622 > 0.3) {
                            self.f_gp_901_0((67.0 + x_4_9617), y_3_9596, 2, 1, &hi_6663, (m::min(1.0, (jh_6666 * 3.0)) * (0.95 - (q_6_9613 * 0.45))));
                        } else {
                            self.f_gp_901_0((67.0 + x_4_9617), y_3_9596, 1, (if ((i_6_9607 == 3) || ((j_3_9625 % 3) == 0)) { 2 } else { 1 }), &hi_6663, (m::min(1.0, (jh_6666 * 3.0)) * (if (q_6_9613 < 0.5) { 0.95 } else { 0.7 })));
                        }
                    }
                    j_3_9625 = j_3_9625 + 1;
                }
                i_6_9607 = i_6_9607 + 1;
            }
            if (a_4_9622 < 0.6) {
                self.f_vl_619_2(67, (27.0 - (w_6661 * 0.75)), (w_6661 * 0.75), &hi_6663, (0.9 * (1.0 - a_4_9622)));
            }
            if ((a_4_9622 < 0.6) && (w_6661 > 3.0)) {
                j_4_9626 = 0;;
                'l9: while ((j_4_9626 as f64) < (w_6661 * 0.62)) {
                    n_6_9602 = (j_4_9626.min(2) + (if ((j_4_9626 > 2) && (m::sin(((t_6660 * 2.3) + (j_4_9626 as f64))) > 0.3)) { 1 } else { 0 }));;
                    x_5_9618 = (-n_6_9602);;
                    'l10: while (x_5_9618 <= n_6_9602) {
                        self.f_px_616_0((67 + x_5_9618), ((27 - i64f(m::round((w_6661 * 0.95)))) + j_4_9626), &(if ((x_5_9618.abs() > 0) && (self.f_TX2_923_1(((x_5_9618 * 9) + 40), ((((j_4_9626 + x_5_9618.abs()) as f64) * 2.2) - (t_6660 * 9.0))) > 0.5)) { ml_6671.clone() } else { hi_6663.clone() }), (1.0 - a_4_9622));
                        x_5_9618 = x_5_9618 + 1;
                    }
                    j_4_9626 = j_4_9626 + 1;
                }
            }
            if (bend_6667 > 0.4) {
                i_7_9608 = 0;;
                'l11: while (i_7_9608 < 9) {
                    q_7_9614 = (((t_6660 * 1.1) + ((i_7_9608 as f64) / 9.0)) % 1.0);;
                    self.f_px_616_4((((67 + 5) as f64) + ((q_7_9614 * 20.0) * bend_6667)), ((24.0 + ((q_7_9614 * q_7_9614) * 15.0)) + (self.f_hsh_900_1(i_7_9608) * 4.0)), &hi_6663, ((((1.0 - q_7_9614) * 0.8) * m::min(1.0, (jh_6666 * 2.0))) * self.f_clamp_2_0((bend_6667 - 0.4), 0, 1)));
                    i_7_9608 = i_7_9608 + 1;
                }
            }
        }
        a_5_9623 = self.f_clamp_2_0((((g_6653.get(2) * 1.4) - 0.2) + (g_6653.get(9) * 0.5)), 0, 1);;
        if (a_5_9623 > 0.03) {
            x_6_9619 = (-15);;
            'l12: while (x_6_9619 <= 15) {
                'c12: {
                    if (self.f_hsh_900_0(((x_6_9619 as f64) * 3.3)) > (0.6 * a_5_9623)) {
                        break 'c12;
                    }
                    y_4_9597 = (39 + i64f(m::round((4.0 * m::sqrt((1.0 - (((x_6_9619 * x_6_9619) as f64) / 275.0)))))));;
                    j_5_9627 = 0;;
                    'l13: while (j_5_9627 < 5) {
                        if (self.f_TX2_923_1((x_6_9619 * 7), (((j_5_9627 * 2) as f64) - (t_6660 * 12.0))) > 0.42) {
                            self.f_px_616_0((67 + x_6_9619), (y_4_9597 + j_5_9627), &hi_6663, (0.8 * a_5_9623));
                        }
                        j_5_9627 = j_5_9627 + 1;
                    }
                }
                x_6_9619 = x_6_9619 + 1;
            }
        }
    }

    fn f_terrace_933(&self, G_6672: &R<S10>) {
        let mut c_6673: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6674: Arr<f64> = <Arr<f64>>::u();
        let mut m_6675: Arr<f64> = <Arr<f64>>::u();
        let mut d_6676: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6677: f64 = f64::NAN;
        let mut s_6678: Arr<f64> = <Arr<f64>>::u();
        let mut n_6679: f64 = f64::NAN;
        c_6673 = self.f_T_914([244.0, 104.0, 92.0], 0.08, 0.9, 0.35, 0.6);
        c2_6674 = self.f_T_914([192.0, 76.0, 92.0], 0.08, 0.5, 0.15, 0.35);
        m_6675 = self.f_T_914([248.0, 244.0, 240.0], 0.08, 1.0, 0.8, 0.9);
        d_6676 = self.f_T_914([108.0, 120.0, 152.0], 0.08, 0.5, 0.2, 0.3);
        sn_6677 = G_6672.g_.r().get(6);
        s_6678 = self.f_T_914([255.0, 255.0, 255.0], 0.08, 0.7, 0.6, 0.6);
        self.f_vl_619_0(91, 43, 5, &d_6676, f64::NAN);
        self.f_hl_618_0(88, 47, 7, &d_6676, f64::NAN);
        self.f_hl_618_0(86, 41, 11, &m_6675, f64::NAN);
        self.f_hl_618_0(85, 42, 12, &m_6675, f64::NAN);
        self.f_hl_618_0(86, 43, 10, &self.f_T_914([192.0, 180.0, 196.0], 0.08, 0.5, 0.2, 0.3), f64::NAN);
        self.f_hl_618_0(80, 34, 5, &c_6673, f64::NAN);
        self.f_rect_617(79.0, 35.0, 7.0, 6.0, &c_6673, f64::NAN);
        self.f_rect_617(80.0, 36.0, 5.0, 4.0, &c2_6674, f64::NAN);
        self.f_hl_618_0(80, 37, 5, &c_6673, f64::NAN);
        self.f_hl_618_0(80, 39, 5, &c_6673, f64::NAN);
        self.f_hl_618_0(79, 42, 9, &c_6673, f64::NAN);
        self.f_hl_618_0(79, 43, 9, &c2_6674, f64::NAN);
        self.f_vl_619_0(79, 41, 7, &c_6673, f64::NAN);
        self.f_vl_619_0(87, 44, 4, &c_6673, f64::NAN);
        self.f_vl_619_0(85, 41, 6, &c2_6674, f64::NAN);
        if (sn_6677 > 0.25) {
            n_6679 = self.f_clamp_2_0(((sn_6677 * 1.8) - 0.4), 0, 1);;
            self.f_hl_618_0(86, 40, i64f(m::round((11.0 * n_6679))), &s_6678, f64::NAN);
            if (sn_6677 > 0.6) {
                self.f_hl_618_0(87, 39, 8, &s_6678, f64::NAN);
                self.f_hl_618_0(89, 38, 5, &s_6678, f64::NAN);
            }
            self.f_hl_618_0(80, 41, i64f(m::round((7.0 * n_6679))), &s_6678, f64::NAN);
            if (sn_6677 > 0.6) {
                self.f_hl_618_0(80, 33, 5, &s_6678, f64::NAN);
            }
        }
        if (G_6672.g_.r().get(12) > 0.4) {
            self.f_hl_618_0(86, 41, 4, &self.f_T_914([216.0, 220.0, 232.0], 0.08, f64::NAN, f64::NAN, f64::NAN), G_6672.g_.r().get(12));
            self.f_hl_618_0(92, 42, 4, &self.f_T_914([216.0, 220.0, 232.0], 0.08, f64::NAN, f64::NAN, f64::NAN), G_6672.g_.r().get(12));
        }
    }

    fn f_falling_935(&self, G_6693: &R<S10>) {
        let mut g_6694: Ta<f64> = <Ta<f64>>::u();
        let mut s_6695: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut i_6696: i64 = 0;
        let mut p_6697: R<S19> = <R<S19>>::u();
        let mut q_6698: i64 = 0;
        let mut x_6699: f64 = f64::NAN;
        let mut y_6700: f64 = f64::NAN;
        let mut c_6701: Arr<f64> = <Arr<f64>>::u();
        let mut a_6702: f64 = f64::NAN;
        let mut sl_6703: f64 = f64::NAN;
        let mut n_6704: i64 = 0;
        let mut k_6705: i64 = 0;
        let mut amt_6706: f64 = f64::NAN;
        let mut L_6707: Arr<f64> = <Arr<f64>>::u();
        let mut c_2_9638: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9639: i64 = 0;
        let mut i_3_9640: i64 = 0;
        let mut i_4_9641: i64 = 0;
        let mut p_3_9643: R<S19> = <R<S19>>::u();
        let mut q_3_9645: f64 = f64::NAN;
        let mut q_4_9646: f64 = f64::NAN;
        let mut q_5_9647: f64 = f64::NAN;
        let mut a_3_9649: i64 = 0;
        let mut a_4_9650: f64 = f64::NAN;
        let mut k_3_9652: i64 = 0;
        let mut n_3_9654: i64 = 0;
        let mut x_3_9656: f64 = f64::NAN;
        let mut x_4_9657: f64 = f64::NAN;
        let mut y_3_9659: f64 = f64::NAN;
        g_6694 = G_6693.g_.get();
        s_6695 = self.g_ST_6276.r().fall_.get();
        sl_6703 = ((g_6694.get(8) * (0.5 + (0.5 * G_6693.gu_.get()))) + (g_6694.get(9) * 0.2));
        c_6701 = self.f_mix_4(&G_6693.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);;
        i_6696 = 0;;
        'l1: while (i_6696 < 70) {
            'c1: {
                p_6697 = s_6695.get(i_6696);;
                {  let t0 = p_6697.y_.get(); let t1 = (t0 + (self.g_DT_6275.get() * (72.0 + (p_6697.z_.get() * 36.0)))); p_6697.y_.set(t1);  };
                if (p_6697.y_.get() > p_6697.b_.get()) {
                    if ((g_6694.get(2) < 0.5) || ((i_6696 % 2) != 0)) {
                        p_6697.h_.set(((if (p_6697.y_.get() < 90.0) { 1 } else { 0 }) as f64));;
                    }
                    p_6697.sx_.set(p_6697.x_.get());;
                    p_6697.b_.set((36.0 + (p_6697.z_.get() * 13.0)));;
                    {  let t2 = (-4.0 - (self.f_hsh_900_0(((p_6697.z_.get() * 99.0) + self.g_TT_6274.get())) * 22.0)); p_6697.y_.set(t2); };
                    {  let t3 = (((4 - 12) as f64) + (self.f_hsh_900_0(((p_6697.z_.get() * 57.0) + (self.g_TT_6274.get() * 1.3))) * 108.0)); p_6697.x_.set(t3); };
                    p_6697.on_.set(((((i_6696 as f64) + 0.5) / 70.0) < (g_6694.get(1) * (0.5 + (0.5 * g_6694.get(2))))));;
                }
                if !p_6697.on_.get() {
                    break 'c1;
                }
                q_6698 = (if (p_6697.z_.get() > 0.6) { 5 } else { 3 });;
                a_6702 = (0.38 + (p_6697.z_.get() * 0.35));;
                k_6705 = 0;;
                'l2: while (k_6705 < q_6698) {
                    self.f_px_616_4((p_6697.x_.get() + (((p_6697.y_.get() - (k_6705 as f64)) * sl_6703) * 0.55)), (p_6697.y_.get() - (k_6705 as f64)), &c_6701, a_6702);
                    k_6705 = k_6705 + 1;
                }
            }
            i_6696 = i_6696 + 1;
        }
        if (g_6694.get(1) > 0.05) {
            i_2_9639 = 0;;
            'l3: while (i_2_9639 < 20) {
                'c3: {
                    q_3_9645 = ((self.g_TT_6274.get() * 2.6) + self.f_hsh_900_1((i_2_9639 * 7)));;
                    n_6704 = i64f(m::floor(q_3_9645));;
                    q_3_9645 = (q_3_9645 - (n_6704 as f64));;
                    if ((((i_2_9639 as f64) + 0.5) / 20.0) > (g_6694.get(1) * (0.5 + (0.5 * g_6694.get(2))))) {
                        break 'c3;
                    }
                    x_6699 = (4.0 + (self.f_hsh_900_0((((i_2_9639 as f64) * 3.3) + ((n_6704 as f64) * 1.7))) * 91.0));;
                    y_6700 = (37.0 + (self.f_hsh_900_0((((i_2_9639 as f64) * 5.1) + ((n_6704 as f64) * 2.3))) * 10.0));;
                    if (q_3_9645 < 0.5) {
                        self.f_px_616_4(x_6699, (y_6700 - 1.0), &c_6701, 0.6);
                    } else {
                        self.f_px_616_4((x_6699 - 1.0), (y_6700 - ((if (g_6694.get(2) > 0.4) { 1 } else { 0 }) as f64)), &c_6701, 0.45);
                        self.f_px_616_4((x_6699 + 1.0), (y_6700 - ((if (g_6694.get(2) > 0.4) { 1 } else { 0 }) as f64)), &c_6701, 0.45);
                    }
                }
                i_2_9639 = i_2_9639 + 1;
            }
        }
        c_2_9638 = self.f_T_914([255.0, 255.0, 255.0], 0.1, 0.8, 0.8, 0.8);;
        i_3_9640 = 0;;
        'l4: while (i_3_9640 < 64) {
            'c4: {
                p_3_9643 = self.g_ST_6276.r().snow_.r().get(i_3_9640);;
                amt_6706 = m::max(g_6694.get(5), (g_6694.get(4) * 0.8));;
                a_3_9649 = (if (g_6694.get(4) > g_6694.get(5)) { 1 } else { 0 });;
                {  let t4 = p_3_9643.y_.get(); let t5 = (t4 + ((self.g_DT_6275.get() * (7.0 + (p_3_9643.z_.get() * 8.0))) * (1.0 + (g_6694.get(4) * 3.2)))); p_3_9643.y_.set(t5);  };
                if (p_3_9643.y_.get() > (38.0 + (p_3_9643.z_.get() * 10.0))) {
                    p_3_9643.y_.set((-1.0 - (p_3_9643.z_.get() * 3.0)));;
                    {  let t6 = ((self.f_hsh_900_0(((p_3_9643.z_.get() * 31.0) + self.g_TT_6274.get())) * 128.0) - 14.0); p_3_9643.x_.set(t6); };
                    p_3_9643.on_.set(((((i_3_9640 as f64) + 0.5) / 64.0) < amt_6706));;
                }
                if !p_3_9643.on_.get() {
                    break 'c4;
                }
                x_3_9656 = ((p_3_9643.x_.get() + ((m::sin(((self.g_TT_6274.get() * 0.9) + (i_3_9640 as f64))) * (1.5 + p_3_9643.z_.get())) * (1.0 - g_6694.get(4)))) + ((p_3_9643.y_.get() * g_6694.get(4)) * 0.45));;
                if ((g_6694.get(4) > 0.4) && ((i_3_9640 % 2) != 0)) {
                    self.f_gp_901_0(x_3_9656, p_3_9643.y_.get(), 1, 2, &c_2_9638, 0.6);
                } else {
                    self.f_gp_901_0(x_3_9656, p_3_9643.y_.get(), (if (p_3_9643.z_.get() > 0.72) { 2 } else { 1 }), (if (p_3_9643.z_.get() > 0.72) { 2 } else { 1 }), &c_2_9638, (0.6 + (p_3_9643.z_.get() * 0.4)));
                }
            }
            i_3_9640 = i_3_9640 + 1;
        }
        if (g_6694.get(3) > 0.02) {
            L_6707 = self.f_T_914([255.0, 255.0, 255.0], 0.05, 0.9, 0.9, 1.0);;
            i_4_9641 = 0;;
            'l5: while (i_4_9641 < 46) {
                'c5: {
                    q_4_9646 = ((self.g_TT_6274.get() * (0.75 + (self.f_hsh_900_1((i_4_9641 * 3)) * 0.2))) + self.f_hsh_900_0(((i_4_9641 as f64) * 7.7)));;
                    n_3_9654 = i64f(m::floor(q_4_9646));;
                    q_5_9647 = ((q_4_9646 - (n_3_9654 as f64)) / 0.8);;
                    if (self.f_hsh_900_0(((i_4_9641 as f64) + ((n_3_9654 as f64) * 0.37))) > (g_6694.get(3) * 1.1)) {
                        break 'c5;
                    }
                    x_4_9657 = (4.0 + (self.f_hsh_900_0((((i_4_9641 as f64) * 1.9) + ((n_3_9654 as f64) * 3.1))) * 92.0));;
                    y_3_9659 = (if ((i_4_9641 % 5) == 0) { 46.0 } else { (37.0 + (self.f_hsh_900_0((((i_4_9641 as f64) * 2.7) + (n_3_9654 as f64))) * 9.0)) });;
                    k_3_9652 = (if ((i_4_9641 % 3) == 0) { 2 } else { 1 });;
                    if ((x_4_9657 > 84.0) && ((i_4_9641 % 2) != 0)) {
                        y_3_9659 = 40.0;;
                    }
                    if (q_5_9647 < 0.3) {
                        y_3_9659 = (((y_3_9659 * q_5_9647) / 0.3) - ((1.0 - (q_5_9647 / 0.3)) * 4.0));;
                        self.f_px_616_4(x_4_9657, (y_3_9659 - 2.0), &L_6707, 0.4);
                    } else {
                        a_4_9650 = (if (q_5_9647 < 0.65) { ((q_5_9647 - 0.3) / 0.35) } else { (if (q_5_9647 < 0.9) { ((q_5_9647 - 0.65) / 0.25) } else { 1.0 }) });;
                        y_3_9659 = (y_3_9659 - (m::sin((a_4_9650 * 3.141592653589793)) * ((if (q_5_9647 < 0.65) { 8 } else { 3 }) as f64)));;
                        x_4_9657 = (x_4_9657 + (((q_5_9647 - 0.3) * (self.f_hsh_900_1(((i_4_9641 * 9) + n_3_9654)) - 0.5)) * 12.0));;
                    }
                    self.f_gp_901_0(x_4_9657, y_3_9659, k_3_9652, k_3_9652, &L_6707, f64::NAN);
                }
                i_4_9641 = i_4_9641 + 1;
            }
        }
    }

    fn f_outside_981(&self, G_7062: &R<S10>) {
        let mut g_7063: Ta<f64> = <Ta<f64>>::u();
        g_7063 = G_7062.g_.get();
        self.g_clip_6.x0_.set(4.0);;
        self.g_clip_6.x1_.set(97.0);;
        self.g_clip_6.y0_.set(2.0);;
        self.g_clip_6.y1_.set(48.0);;
        self.f_sky_916(&G_7062);
        self.f_square_913(&G_7062);
        self.f_awning_929(&G_7062);
        self.f_tree_926(&G_7062, &self.g_CR_6315.r().get(1), 84, 13, 95, 38, 2, 0.55, 3);
        self.f_wire_927(&G_7062);
        self.f_tram_928(&G_7062);
        self.f_wetGround_936(&G_7062);
        self.f_lightPath_937(&G_7062);
        self.f_basin_982(&G_7062);
        self.f_lampposts_930(&G_7062);
        self.f_leaves_934(&G_7062, false);
        self.f_lampglow_931(&G_7062);
        self.f_fountain_932(&G_7062);
        self.f_leaves_934(&G_7062, true);
        self.f_tree_926(&G_7062, &self.g_CR_6315.r().get(0), (-4), 11, 10, 41, 3, 0.35, 0);
        self.f_terrace_933(&G_7062);
        self.f_falling_935(&G_7062);
    }

    fn f_mistStep_942(&self, G_6760: &R<S10>) {
        let mut m_6761: Ta<f32> = <Ta<f32>>::u();
        let mut x_6762: i64 = 0;
        let mut y_6763: i64 = 0;
        let mut i_6764: i64 = 0;
        let mut a_6765: f64 = f64::NAN;
        let mut k_6766: f64 = f64::NAN;
        let mut e_6767: f64 = f64::NAN;
        let mut b_6768: f64 = f64::NAN;
        let mut r_6769: f64 = f64::NAN;
        m_6761 = self.g_ST_6276.r().m_.get();
        i_6764 = 0;
        a_6765 = G_6760.g_.r().get(14);
        r_6769 = (self.g_DT_6275.get() * 0.085);
        y_6763 = 0;;
        'l1: while (y_6763 < 46) {
            b_6768 = (r_6769 * (0.55 + (2.0 * m::pow(((y_6763 as f64) / 46.0), 1.4))));;
            x_6762 = 0;;
            'l2: while (x_6762 < 93) {
                e_6767 = (a_6765 * self.g_EDGE_6341.r().get(i_6764));;
                k_6766 = m_6761.get(i_6764);;
                if (k_6766 > e_6767) {
                    k_6766 = (k_6766 - b_6768);;
                    if (k_6766 < e_6767) {
                        k_6766 = e_6767;;
                    }
                } else {
                    k_6766 = (k_6766 + (((e_6767 - k_6766) * self.g_DT_6275.get()) * 0.09));;
                }
                m_6761.set(i_6764, k_6766);;
                x_6762 = x_6762 + 1; i_6764 = i_6764 + 1;
            }
            y_6763 = y_6763 + 1;
        }
    }

    fn f_coarse_941(&self) {
        let l_g_V_6334 = self.g_V_6334.sl();
        let l_g_CO_6335 = self.g_CO_6335.sl();
        let mut x_6749: i64 = 0;
        let mut y_6750: i64 = 0;
        let mut i_6751: i64 = 0;
        let mut j_6752: i64 = 0;
        let mut n_6753: i64 = 0;
        let mut r_6754: i64 = 0;
        let mut g_6755: i64 = 0;
        let mut b_6756: i64 = 0;
        let mut k_6757: i64 = 0;
        let mut X_6758: i64 = 0;
        let mut YY_6759: i64 = 0;
        let mut n_2_9680: i64 = 0;
        let mut k_3_9690: i64 = 0;
        y_6750 = 0;;
        'l1: while (y_6750 < 13) {
            x_6749 = 0;;
            'l2: while (x_6749 < 25) {
                r_6754 = { let a_ = { let a_ = { let a_ = 0; n_6753 = a_; a_ }; b_6756 = a_; a_ }; g_6755 = a_; a_ };;
                j_6752 = 0;;
                'l3: while (j_6752 < 4) {
                    'c3: {
                        YY_6759 = (((y_6750 * 4) + j_6752) - 2);;
                        if ((YY_6759 < 0) || (YY_6759 >= 46)) {
                            break 'c3;
                        }
                        i_6751 = 0;;
                        'l4: while (i_6751 < 4) {
                            'c4: {
                                X_6758 = (((x_6749 * 4) + i_6751) - 2);;
                                if ((X_6758 < 0) || (X_6758 >= 93)) {
                                    break 'c4;
                                }
                                k_6757 = (((YY_6759 * 93) + X_6758) * 3);;
                                r_6754 = (r_6754 + l_g_V_6334.geti(k_6757));;
                                g_6755 = (g_6755 + l_g_V_6334.geti((k_6757 + 1)));;
                                b_6756 = (b_6756 + l_g_V_6334.geti((k_6757 + 2)));;
                                n_6753 = n_6753 + 1;
                            }
                            i_6751 = i_6751 + 1;
                        }
                    }
                    j_6752 = j_6752 + 1;
                }
                k_3_9690 = (((y_6750 * 26) + x_6749) * 3);;
                n_2_9680 = { let t0 = n_6753; if (t0 != 0) { t0 } else { 1 } };;
                l_g_CO_6335.set(k_3_9690, ((r_6754 as f64) / (n_2_9680 as f64)));;
                l_g_CO_6335.set((k_3_9690 + 1), ((g_6755 as f64) / (n_2_9680 as f64)));;
                l_g_CO_6335.set((k_3_9690 + 2), ((b_6756 as f64) / (n_2_9680 as f64)));;
                x_6749 = x_6749 + 1;
            }
            y_6750 = y_6750 + 1;
        }
    }

    fn f_TX2_923_2(&self, x_6564: f64, y_6565: f64) -> f64 {
        return self.g_NT_6312.r().get((i32i(i32i(i32i((i32i(i64f(m::floor(y_6565))) & i32i(63))) << (7 & 31))) | i32i((i32i(i64f(m::floor(x_6564))) & i32i(127)))));
    }

    fn f_pane_945(&self, G_6781: &R<S10>) {
        let l_g_V_6334 = self.g_V_6334.sl();
        let l_g_CO_6335 = self.g_CO_6335.sl();
        let mut g_6782: Ta<f64> = <Ta<f64>>::u();
        let mut x_6783: i64 = 0;
        let mut y_6784: i64 = 0;
        let mut i_6785: i64 = 0;
        let mut k_6786: i64 = 0;
        let mut j_6787: i64 = 0;
        let mut a_6788: f64 = f64::NAN;
        let mut q_6789: f64 = f64::NAN;
        let mut f_6790: Ta<u8> = <Ta<u8>>::u();
        let mut m_6791: Ta<f32> = <Ta<f32>>::u();
        let mut dn_6792: f64 = f64::NAN;
        let mut sl_6793: f64 = f64::NAN;
        let mut riv_6794: f64 = f64::NAN;
        let mut mc_6795: Arr<f64> = <Arr<f64>>::u();
        let mut M0_6796: f64 = f64::NAN;
        let mut M1_6797: f64 = f64::NAN;
        let mut M2_6798: f64 = f64::NAN;
        let mut X_6799: i64 = 0;
        let mut Y__6800: i64 = 0;
        let mut u_6801: f64 = f64::NAN;
        let mut v_6802: f64 = f64::NAN;
        let mut c00_6803: f64 = f64::NAN;
        let mut c1_6804: f64 = f64::NAN;
        let mut c2_6805: f64 = f64::NAN;
        let mut cy_6806: f64 = f64::NAN;
        let mut cx_6807: f64 = f64::NAN;
        let mut n_6808: i64 = 0;
        let mut t_6809: f64 = f64::NAN;
        let mut bl_6810: f64 = f64::NAN;
        let mut n_2_9701: i64 = 0;
        let mut y_2_9702: i64 = 0;
        let mut k_3_9704: i64 = 0;
        let mut k_4_9705: i64 = 0;
        let mut x_3_9707: i64 = 0;
        let mut a_2_9711: f64 = f64::NAN;
        let mut a_3_9712: f64 = f64::NAN;
        let mut a_4_9713: f64 = f64::NAN;
        let mut q_2_9721: f64 = f64::NAN;
        let mut q_4_9723: f64 = f64::NAN;
        let mut X_2_9724: i64 = 0;
        let mut X_3_9725: i64 = 0;
        let mut Y__2_9727: i64 = 0;
        g_6782 = G_6781.g_.get();
        f_6790 = self.g_fb_5.clone();
        m_6791 = self.g_ST_6276.r().m_.get();
        dn_6792 = g_6782.get(2);
        sl_6793 = g_6782.get(9);
        riv_6794 = m::max(dn_6792, (g_6782.get(1) * 0.0));
        mc_6795 = self.f_mix_4(&self.f_mix_4(&G_6781.fc_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.25 * (1.0 - G_6781.ni_.get()))), &Arr::of(vec![255.0, 200.0, 136.0]), ((G_6781.lt_.r().get(0) * 0.16) * (0.4 + (0.6 * G_6781.ni_.get()))));
        M0_6796 = mc_6795.get(0);
        M1_6797 = mc_6795.get(1);
        M2_6798 = mc_6795.get(2);
        n_6808 = 0;
        t_6809 = self.g_TT_6274.get();
        bl_6810 = m::max((riv_6794 * 0.72), (sl_6793 * 0.5));
        y_6784 = 0;;
        'l1: while (y_6784 < 46) {
            k_6786 = ((((y_6784 + 2) * 128) + 4) * 3);;
            x_6783 = 0;;
            'l2: while (x_6783 < (93 * 3)) {
                l_g_V_6334.seti({ let o_ = n_6808; n_6808 = o_ + 1; o_ }, f_6790.geti((k_6786 + x_6783)));;
                x_6783 = x_6783 + 1;
            }
            y_6784 = y_6784 + 1;
        }
        self.f_coarse_941();
        y_2_9702 = 0;; n_2_9701 = 0;;
        'l3: while (y_2_9702 < 46) {
            cy_6806 = (((y_2_9702 as f64) / 4.0) + 0.0);;
            j_6787 = (i32f(cy_6806) | i32i(0));;
            v_6802 = (cy_6806 - (j_6787 as f64));;
            x_3_9707 = 0;;
            'l4: while (x_3_9707 < 93) {
                'c4: {
                    a_6788 = m_6791.get(n_2_9701);;
                    if (a_6788 > 0.02) {
                        a_2_9711 = ((a_6788 - (self.g_NT_6312.r().get((i32i(i32i(i32i(y_2_9702) << (7 & 31))) | i32i(x_3_9707))) * 0.34)) * 1.7);;
                        a_3_9712 = (if (a_2_9711 < 0.0) { 0.0 } else { (if (a_2_9711 > 0.92) { 0.92 } else { ((i64f(m::round((a_2_9711 * 10.0))) as f64) / 10.0) }) });;
                    } else {
                        a_3_9712 = 0.0;;
                    }
                    if ((a_3_9712 <= 0.0) && (riv_6794 < 0.02)) {
                        break 'c4;
                    }
                    i_6785 = (((((y_2_9702 + 2) * 128) + 4) + x_3_9707) * 3);;
                    cx_6807 = ((x_3_9707 as f64) / 4.0);;
                    k_3_9704 = (i32f(cx_6807) | i32i(0));;
                    u_6801 = (cx_6807 - (k_3_9704 as f64));;
                    k_4_9705 = (((j_6787 * 26) + k_3_9704) * 3);;
                    c00_6803 = ((((l_g_CO_6335.get(k_4_9705) * (1.0 - u_6801)) + (l_g_CO_6335.get((k_4_9705 + 3)) * u_6801)) * (1.0 - v_6802)) + (((l_g_CO_6335.get((k_4_9705 + 78)) * (1.0 - u_6801)) + (l_g_CO_6335.get((k_4_9705 + 81)) * u_6801)) * v_6802));;
                    c1_6804 = ((((l_g_CO_6335.get((k_4_9705 + 1)) * (1.0 - u_6801)) + (l_g_CO_6335.get((k_4_9705 + 4)) * u_6801)) * (1.0 - v_6802)) + (((l_g_CO_6335.get((k_4_9705 + 79)) * (1.0 - u_6801)) + (l_g_CO_6335.get((k_4_9705 + 82)) * u_6801)) * v_6802));;
                    c2_6805 = ((((l_g_CO_6335.get((k_4_9705 + 2)) * (1.0 - u_6801)) + (l_g_CO_6335.get((k_4_9705 + 5)) * u_6801)) * (1.0 - v_6802)) + (((l_g_CO_6335.get((k_4_9705 + 80)) * (1.0 - u_6801)) + (l_g_CO_6335.get((k_4_9705 + 83)) * u_6801)) * v_6802));;
                    if (riv_6794 > 0.02) {
                        q_6789 = ((self.f_TX2_923_2(((((x_3_9707 as f64) * 1.6) + (((y_2_9702 as f64) * sl_6793) * 1.1)) + 40.0), (((y_2_9702 as f64) * 0.13) - (t_6809 * (3.0 + (sl_6793 * 2.0))))) * 0.75) + (self.f_TX2_923_2((((x_3_9707 as f64) * 2.3) + (((y_2_9702 as f64) * sl_6793) * 1.6)), (((y_2_9702 as f64) * 0.4) - (t_6809 * 11.0))) * 0.25));;
                        X_6799 = (x_3_9707 + i64f(m::round((((q_6789 - 0.5) * 16.0) * riv_6794))));;
                        X_2_9724 = (if (X_6799 < 0) { 0 } else { (if (X_6799 >= 93) { (93 - 1) } else { X_6799 }) });;
                        Y__6800 = (y_2_9702 + i64f(m::round((((q_6789 - 0.4) * 10.0) * riv_6794))));;
                        Y__2_9727 = (if (Y__6800 < 0) { 0 } else { (if (Y__6800 >= 46) { (46 - 1) } else { Y__6800 }) });;
                        X_3_9725 = (((Y__2_9727 * 93) + X_2_9724) * 3);;
                        f_6790.set(i_6785, ((l_g_V_6334.geti(X_3_9725) as f64) + ((c00_6803 - (l_g_V_6334.geti(X_3_9725) as f64)) * bl_6810)));;
                        f_6790.set((i_6785 + 1), ((l_g_V_6334.geti((X_3_9725 + 1)) as f64) + ((c1_6804 - (l_g_V_6334.geti((X_3_9725 + 1)) as f64)) * bl_6810)));;
                        f_6790.set((i_6785 + 2), ((l_g_V_6334.geti((X_3_9725 + 2)) as f64) + ((c2_6805 - (l_g_V_6334.geti((X_3_9725 + 2)) as f64)) * bl_6810)));;
                        if (q_6789 > 0.57) {
                            q_2_9721 = (if (q_6789 > 0.66) { (0.62 * riv_6794) } else { (if (q_6789 > 0.61) { (0.36 * riv_6794) } else { (0.16 * riv_6794) }) });;
                            { let t0 = i_6785; let t1 = f_6790.geti(t0); let t2 = ((t1 as f64) + ((M0_6796 - (f_6790.geti(i_6785) as f64)) * q_2_9721)); f_6790.set(t0, t2);  };
                            { let t3 = (i_6785 + 1); let t4 = f_6790.geti(t3); let t5 = ((t4 as f64) + ((M1_6797 - (f_6790.geti((i_6785 + 1)) as f64)) * q_2_9721)); f_6790.set(t3, t5);  };
                            { let t6 = (i_6785 + 2); let t7 = f_6790.geti(t6); let t8 = ((t7 as f64) + ((M2_6798 - (f_6790.geti((i_6785 + 2)) as f64)) * q_2_9721)); f_6790.set(t6, t8);  };
                        }
                    }
                    if (a_3_9712 > 0.0) {
                        q_4_9723 = (a_3_9712 * 0.42);;
                        c00_6803 = (c00_6803 + ((M0_6796 - c00_6803) * 0.5));;
                        c1_6804 = (c1_6804 + ((M1_6797 - c1_6804) * 0.5));;
                        c2_6805 = (c2_6805 + ((M2_6798 - c2_6805) * 0.5));;
                        a_4_9713 = m::min(1.0, (a_3_9712 + 0.12));;
                        { let t9 = i_6785; let t10 = f_6790.geti(t9); let t11 = ((t10 as f64) + ((c00_6803 - (f_6790.geti(i_6785) as f64)) * a_4_9713)); f_6790.set(t9, t11);  };
                        { let t12 = (i_6785 + 1); let t13 = f_6790.geti(t12); let t14 = ((t13 as f64) + ((c1_6804 - (f_6790.geti((i_6785 + 1)) as f64)) * a_4_9713)); f_6790.set(t12, t14);  };
                        { let t15 = (i_6785 + 2); let t16 = f_6790.geti(t15); let t17 = ((t16 as f64) + ((c2_6805 - (f_6790.geti((i_6785 + 2)) as f64)) * a_4_9713)); f_6790.set(t15, t17);  };
                    }
                }
                x_3_9707 = x_3_9707 + 1; n_2_9701 = n_2_9701 + 1;
            }
            y_2_9702 = y_2_9702 + 1;
        }
    }

    fn f_lash_950(&self, G_6846: &R<S10>) {
        let mut a_6847: f64 = f64::NAN;
        let mut x_6848: i64 = 0;
        let mut y_6849: i64 = 0;
        let mut i_6850: i64 = 0;
        let mut q_6851: f64 = f64::NAN;
        let mut f_6852: Ta<u8> = <Ta<u8>>::u();
        let mut c_6853: Arr<f64> = <Arr<f64>>::u();
        let mut t_6854: f64 = f64::NAN;
        let mut q_2_9754: f64 = f64::NAN;
        a_6847 = (G_6846.g_.r().get(9) * (0.5 + (0.6 * G_6846.gu_.get())));
        f_6852 = self.g_fb_5.clone();
        c_6853 = self.f_mix_4(&G_6846.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45);
        t_6854 = (self.g_TT_6274.get() * 34.0);
        y_6849 = 2;;
        'l1: while (y_6849 < 48) {
            x_6848 = 4;;
            'l2: while (x_6848 < 97) {
                'c2: {
                    q_6851 = self.f_TX2_923_2(((((x_6848 * 1) as f64) - ((y_6849 as f64) * 1.9)) - (t_6854 * 1.1)), ((((y_6849 as f64) * 0.22) + ((x_6848 as f64) * 0.05)) + 9.0));;
                    if (q_6851 < 0.61) {
                        break 'c2;
                    }
                    q_2_9754 = (a_6847 * (if (q_6851 > 0.7) { 0.5 } else { (if (q_6851 > 0.65) { 0.32 } else { 0.16 }) }));;
                    i_6850 = (((y_6849 * 128) + x_6848) * 3);;
                    { let t0 = i_6850; let t1 = f_6852.geti(t0); let t2 = ((t1 as f64) + ((c_6853.get(0) - (f_6852.geti(i_6850) as f64)) * q_2_9754)); f_6852.set(t0, t2);  };
                    { let t3 = (i_6850 + 1); let t4 = f_6852.geti(t3); let t5 = ((t4 as f64) + ((c_6853.get(1) - (f_6852.geti((i_6850 + 1)) as f64)) * q_2_9754)); f_6852.set(t3, t5);  };
                    { let t6 = (i_6850 + 2); let t7 = f_6852.geti(t6); let t8 = ((t7 as f64) + ((c_6853.get(2) - (f_6852.geti((i_6850 + 2)) as f64)) * q_2_9754)); f_6852.set(t6, t8);  };
                }
                x_6848 = x_6848 + 1;
            }
            y_6849 = y_6849 + 1;
        }
    }

    fn f_sheen_946(&self, G_6811: &R<S10>) {
        let l_g_CSH_6303 = self.g_CSH_6303.sl();
        let mut a_6812: f64 = f64::NAN;
        let mut x_6813: i64 = 0;
        let mut y_6814: i64 = 0;
        let mut u_6815: f64 = f64::NAN;
        let mut i_6816: i64 = 0;
        let mut f_6817: Ta<u8> = <Ta<u8>>::u();
        let mut o_6818: f64 = f64::NAN;
        let mut q_6819: f64 = f64::NAN;
        a_6812 = (((self.f_clamp_2_0(((G_6811.g_.r().get(0) * 1.4) - 0.4), 0, 1) * (1.0 - (G_6811.g_.r().get(8) * 0.6))) * (0.15 - (0.07 * G_6811.ni_.get()))) + (G_6811.fl_.get() * 0.16));
        f_6817 = self.g_fb_5.clone();
        o_6818 = (14.0 * m::sin((self.g_TT_6274.get() * 0.13)));
        if (G_6811.shw_.get() > 0.02) {
            a_6812 = (a_6812 * (1.0 - ((0.8 * G_6811.shw_.get()) * l_g_CSH_6303.get(50))));;
        }
        if (a_6812 < 0.012) {
            return;
        }
        y_6814 = 2;;
        'l1: while (y_6814 < 48) {
            x_6813 = 4;;
            'l2: while (x_6813 < 97) {
                'c2: {
                    u_6815 = (((x_6813 as f64) + ((y_6814 as f64) * 0.8)) - o_6818);;
                    q_6819 = (if ((((u_6815 > 40.0) && (u_6815 < 51.0)) || ((u_6815 > 54.0) && (u_6815 < 57.0))) || ((u_6815 > 100.0) && (u_6815 < 114.0))) { a_6812 } else { 0.0 });;
                    if !tr(q_6819) {
                        break 'c2;
                    }
                    i_6816 = (((y_6814 * 128) + x_6813) * 3);;
                    { let t0 = i_6816; let t1 = f_6817.geti(t0); let t2 = ((t1 as f64) + (((255 - f_6817.geti(i_6816)) as f64) * q_6819)); f_6817.set(t0, t2);  };
                    { let t3 = (i_6816 + 1); let t4 = f_6817.geti(t3); let t5 = ((t4 as f64) + (((252 - f_6817.geti((i_6816 + 1))) as f64) * q_6819)); f_6817.set(t3, t5);  };
                    { let t6 = (i_6816 + 2); let t7 = f_6817.geti(t6); let t8 = ((t7 as f64) + (((238 - f_6817.geti((i_6816 + 2))) as f64) * q_6819)); f_6817.set(t6, t8);  };
                }
                x_6813 = x_6813 + 1;
            }
            y_6814 = y_6814 + 1;
        }
    }

    fn f_lite_904_4(&self, cx_6400: f64, cy_6401: f64, rx_6402: f64, ry_6403: f64, g_6404: f64, r1_6405: i64, g1_6406: f64, b1_6407: f64) {
        let mut ya_6408: f64 = f64::NAN;
        let mut yb_6409: f64 = f64::NAN;
        let mut xa_6410: f64 = f64::NAN;
        let mut xb_6411: f64 = f64::NAN;
        let mut x_6412: f64 = f64::NAN;
        let mut y_6413: f64 = f64::NAN;
        let mut d_6414: f64 = f64::NAN;
        let mut v_6415: f64 = f64::NAN;
        let mut i_6416: f64 = f64::NAN;
        let mut f_6417: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9486: f64 = f64::NAN;
        if (g_6404 < 0.02) {
            return;
        }
        ya_6408 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6401 - ry_6403))) as f64));
        yb_6409 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6401 + ry_6403))) as f64));
        xa_6410 = m::max(self.g_clip_6.x0_.get(), (i64f(m::ceil((cx_6400 - rx_6402))) as f64));
        xb_6411 = m::min((self.g_clip_6.x1_.get() - 1.0), (i64f(m::floor((cx_6400 + rx_6402))) as f64));
        f_6417 = self.g_fb_5.clone();
        y_6413 = ya_6408;;
        'l1: while (y_6413 <= yb_6409) {
            v_6415 = ((y_6413 - cy_6401) / ry_6403);;
            v_6415 = (v_6415 * v_6415);;
            x_6412 = xa_6410;; i_6416 = (((y_6413 * 128.0) + xa_6410) * 3.0);;
            'l2: while (x_6412 <= xb_6411) {
                'c2: {
                    d_6414 = ((x_6412 - cx_6400) / rx_6402);;
                    d_2_9486 = ((1.0 - (d_6414 * d_6414)) - v_6415);;
                    if (d_2_9486 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9486 = (d_2_9486 * ((d_2_9486 * g_6404) * 255.0));;
                    f_6417.setf(i_6416, m::min(255.0, ((f_6417.getif(i_6416) as f64) + (d_2_9486 * (r1_6405 as f64)))));;
                    f_6417.setf((i_6416 + 1.0), m::min(255.0, ((f_6417.getif((i_6416 + 1.0)) as f64) + (d_2_9486 * g1_6406))));;
                    f_6417.setf((i_6416 + 2.0), m::min(255.0, ((f_6417.getif((i_6416 + 2.0)) as f64) + (d_2_9486 * b1_6407))));;
                }
                x_6412 = x_6412 + 1.0; i_6416 = (i_6416 + 3.0);;
            }
            y_6413 = y_6413 + 1.0;
        }
    }

    fn f_reflect_951(&self, G_6855: &R<S10>) {
        let mut a_6856: f64 = f64::NAN;
        let mut i_6857: i64 = 0;
        let mut x_6858: f64 = f64::NAN;
        let mut y_6859: f64 = f64::NAN;
        let mut r_6860: f64 = f64::NAN;
        let mut sh_6861: f64 = f64::NAN;
        a_6856 = G_6855.lt_.r().get(1);
        sh_6861 = ((G_6855.rum_.get() * m::sin((self.g_TT_6274.get() * 9.0))) + ((G_6855.g_.r().get(9) * m::sin((self.g_TT_6274.get() * 7.0))) * 0.6));
        if (a_6856 < 0.03) {
            return;
        }
        i_6857 = 0;;
        'l1: while (i_6857 < 3) {
            x_6858 = (vg(&([58.0, 45.0, 35.0]), i_6857) + (m::sin(((self.g_TT_6274.get() * 0.4) + (i_6857 as f64))) * 0.6));;
            y_6859 = (vg(&([21.0, 25.0, 28.0]), i_6857) + (sh_6861 * 0.6));;
            r_6860 = vg(&([4.0, 3.0, 2.0]), i_6857);;
            self.f_lite_904_4(x_6858, y_6859, (r_6860 * 2.6), (r_6860 * 2.1), (a_6856 * 0.36), 1, 0.68, 0.3);
            self.f_hl_618_1((((i64f(m::round(x_6858)) as f64) - r_6860) + 1.0), i64f(m::round(y_6859)), ((r_6860 * 2.0) - 1.0), &Arr::of(vec![255.0, 232.0, 176.0]), (a_6856 * 0.6));
            if (r_6860 > 2.0) {
                self.f_hl_618_1((((i64f(m::round(x_6858)) as f64) - r_6860) + 2.0), (i64f(m::round(y_6859)) - 1), ((r_6860 * 2.0) - 3.0), &Arr::of(vec![255.0, 216.0, 144.0]), (a_6856 * 0.45));
            }
            i_6857 = i_6857 + 1;
        }
    }

    fn f_wipe_944_0(&self, x_6775: i64, y_6776: f64, w_6777: i64, h_6778: i64) {
        let mut i_6779: i64 = 0;
        let mut j_6780: i64 = 0;
        let mut x_2_9698: i64 = 0;
        let mut y_2_9699: i64 = 0;
        x_2_9698 = (x_6775 - 4);;
        y_2_9699 = (i64f(m::round(y_6776)) - 2);;
        j_6780 = 0.max(y_2_9699);;
        'l1: while ((j_6780 < (y_2_9699 + h_6778)) && (j_6780 < 46)) {
            i_6779 = 0.max(x_2_9698);;
            'l2: while ((i_6779 < (x_2_9698 + w_6777)) && (i_6779 < 93)) {
                self.g_ST_6276.r().m_.r().set(((j_6780 * 93) + i_6779), (-0.12));;
                i_6779 = i_6779 + 1;
            }
            j_6780 = j_6780 + 1;
        }
    }

    fn f_dew_947(&self, G_6820: &R<S10>) {
        let mut a_6821: f64 = f64::NAN;
        let mut x_6822: i64 = 0;
        let mut y_6823: i64 = 0;
        let mut h_6824: f64 = f64::NAN;
        let mut n_6825: i64 = 0;
        let mut c_6826: Arr<f64> = <Arr<f64>>::u();
        let mut d_6827: Arr<f64> = <Arr<f64>>::u();
        let mut n_2_9733: i64 = 0;
        let mut n_3_9734: i64 = 0;
        let mut n_4_9735: i64 = 0;
        let mut y_2_9736: f64 = f64::NAN;
        let mut x_3_9738: i64 = 0;
        let mut h_3_9740: f64 = f64::NAN;
        let mut h_4_9741: f64 = f64::NAN;
        a_6821 = G_6820.g_.r().get(7);
        n_6825 = 0;
        c_6826 = self.f_mix_4(&G_6820.fc_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        d_6827 = self.f_mix_4(&G_6820.fc_.get(), &Arr::of(vec![80.0, 96.0, 128.0]), 0.5);
        if (a_6821 < 0.25) {
            return;
        }
        y_6823 = 0;;
        'l1: while (y_6823 < 23) {
            x_6822 = 0;;
            'l2: while (x_6822 < 46) {
                'c2: {
                    h_6824 = self.f_hsh_900_0((((x_6822 as f64) * 1.37) + ((y_6823 as f64) * 7.91)));;
                    if (h_6824 > ((a_6821 - 0.2) * 0.13)) {
                        break 'c2;
                    }
                    n_2_9733 = (if (h_6824 < 0.03) { 2 } else { 1 });;
                    self.f_px_616_0(((4 + (x_6822 * 2)) + (i32i(y_6823) & i32i(1))), (2 + (y_6823 * 2)), &d_6827, 0.45);
                    self.f_hl_618_0(((4 + (x_6822 * 2)) + (i32i(y_6823) & i32i(1))), ((2 + (y_6823 * 2)) + 1), n_2_9733, &c_6826, 0.5);
                }
                x_6822 = x_6822 + 1;
            }
            y_6823 = y_6823 + 1;
        }
        x_3_9738 = 0;;
        'l3: while (x_3_9738 < 3) {
            'c3: {
                h_3_9740 = ((self.g_TT_6274.get() / 6.0) + ((x_3_9738 as f64) * 0.33));;
                n_3_9734 = i64f(m::floor(h_3_9740));;
                h_4_9741 = ((h_3_9740 - (n_3_9734 as f64)) * 1.5);;
                if (h_4_9741 > 1.0) {
                    break 'c3;
                }
                y_2_9736 = (2.0 + (h_4_9741 * 46.0));;
                n_4_9735 = ((4 + 8) + i64f(m::round((self.f_hsh_900_1(((n_3_9734 * 3) + (x_3_9738 * 7))) * 76.0))));;
                self.f_wipe_944_0(n_4_9735, (y_2_9736 - 1.0), 1, 3);
                self.f_vl_619_2(n_4_9735, m::max(2.0, (y_2_9736 - 9.0)), m::min(9.0, (y_2_9736 - 2.0)), &d_6827, (0.35 * a_6821));
                self.f_gp_901_1(n_4_9735, y_2_9736, 1, 2, &c_6826, a_6821);
            }
            x_3_9738 = x_3_9738 + 1;
        }
    }

    fn f_hailHeap_948(&self, G_6828: &R<S10>) {
        let mut h_6829: f64 = f64::NAN;
        let mut x_6830: i64 = 0;
        let mut k_6831: i64 = 0;
        let mut y_6832: i64 = 0;
        let mut c_6833: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6834: Arr<f64> = <Arr<f64>>::u();
        h_6829 = G_6828.g_.r().get(3);
        c_6833 = self.f_T_914([255.0, 255.0, 255.0], 0.0, 0.8, 0.6, 0.8);
        c2_6834 = self.f_T_914([184.0, 200.0, 228.0], 0.0, 0.6, 0.4, 0.6);
        if (h_6829 < 0.1) {
            return;
        }
        x_6830 = 4;;
        'l1: while (x_6830 < 97) {
            k_6831 = i64f(m::round((h_6829 * ((0.6 + (3.0 * self.g_NT_6312.r().get((i32i((x_6830 * 5)) & i32i(127))))) + ((if (self.f_hsh_900_1((i32i(x_6830) >> (1 & 31))) > 0.6) { 1 } else { 0 }) as f64)))));;
            y_6832 = 0;;
            'l2: while (y_6832 < k_6831) {
                self.f_px_616_0(x_6830, ((48 - 1) - y_6832), &(if (self.f_hsh_900_0((((x_6830 as f64) * 2.7) + ((y_6832 as f64) * 5.1))) > 0.35) { c_6833.clone() } else { c2_6834.clone() }), f64::NAN);
                y_6832 = y_6832 + 1;
            }
            x_6830 = x_6830 + 1;
        }
    }

    fn f_pressed_949(&self, G_6835: &R<S10>) {
        let mut i_6836: i64 = 0;
        let mut l_6837: R<S19> = <R<S19>>::u();
        let mut k_6838: i64 = 0;
        let mut j_6839: i64 = 0;
        let mut R_6840: Arr<Sym> = <Arr<Sym>>::u();
        let mut C3_6841: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut tx_6842: i64 = 0;
        let mut ty_6843: i64 = 0;
        let mut w_6844: f64 = f64::NAN;
        let mut cc_6845: i64 = 0;
        let mut tx_2_9745: f64 = f64::NAN;
        w_6844 = self.f_clamp_2_0(((G_6835.g_.r().get(8) * 1.6) - 0.6), 0, 1);
        i_6836 = 0;;
        'l1: while (i_6836 < 6) {
            'c1: {
                l_6837 = self.g_ST_6276.r().lv_.r().get(i_6836);;
                tx_6842 = ((4 + 20) + ((i_6836 * 37) % 68));;
                ty_6843 = ((2 + 7) + ((i_6836 * 17) % 26));;
                if !l_6837.on_.get() {
                    {  let t0 = l_6837.a_.get(); let t1 = (t0 - self.g_DT_6275.get()); l_6837.a_.set(t1);  };
                    if ((w_6844 > (((i_6836 as f64) + 0.5) / 7.0)) && (l_6837.a_.get() < 0.0)) {
                        l_6837.on_.set(true);;
                        l_6837.s_.set(0.0);;
                        l_6837.x_.set(((4 - 5) as f64));;
                        l_6837.y_.set(((ty_6843 - 8) as f64));;
                        {  let t2 = (4.0 + (self.f_hsh_900_0(((i_6836 as f64) + self.g_TT_6274.get())) * 6.0)); l_6837.a_.set(t2); };
                    }
                    break 'c1;
                }
                if (l_6837.s_.get() == 0.0) {
                    {  let t3 = l_6837.x_.get(); let t4 = (t3 + (self.g_DT_6275.get() * 70.0)); l_6837.x_.set(t4);  };
                    {  let t5 = l_6837.y_.get(); let t6 = (t5 + (((ty_6843 as f64) - l_6837.y_.get()) * m::min(1.0, (self.g_DT_6275.get() * 4.0)))); l_6837.y_.set(t6);  };
                    if (l_6837.x_.get() >= (tx_6842 as f64)) {
                        l_6837.x_.set((tx_6842 as f64));;
                        l_6837.s_.set(1.0);;
                    }
                } else {
                    if (l_6837.s_.get() == 1.0) {
                        {  let t7 = l_6837.y_.get(); let t8 = (t7 + (self.g_DT_6275.get() * 1.2)); l_6837.y_.set(t8);  };
                        {  let t9 = l_6837.a_.get(); let t10 = (t9 - self.g_DT_6275.get()); l_6837.a_.set(t10);  };
                        if ((l_6837.a_.get() < 0.0) || (w_6844 < 0.1)) {
                            l_6837.s_.set(2.0);;
                        }
                    } else {
                        {  let t11 = l_6837.x_.get(); let t12 = (t11 + (self.g_DT_6275.get() * 60.0)); l_6837.x_.set(t12);  };
                        {  let t13 = l_6837.y_.get(); let t14 = (t13 - (self.g_DT_6275.get() * 12.0)); l_6837.y_.set(t14);  };
                        if ((l_6837.x_.get() > 97.0) || (l_6837.y_.get() < ((2 - 5) as f64))) {
                            l_6837.on_.set(false);;
                            {  let t15 = (1.0 + (self.f_hsh_900_0((((i_6836 * 3) as f64) + self.g_TT_6274.get())) * 3.0)); l_6837.a_.set(t15); };
                            break 'c1;
                        }
                    }
                }
                R_6840 = self.g_LV1_6348.get((i_6836 % 3));;
                cc_6845 = (i_6836 % 2);;
                C3_6841 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_T_914((if (cc_6845 != 0) { [252.0, 216.0, 96.0] } else { [212.0, 228.0, 104.0] }), 0.0, 0.8, 0.5, 0.8), self.f_T_914((if (cc_6845 != 0) { [240.0, 168.0, 72.0] } else { [160.0, 196.0, 84.0] }), 0.0, 0.7, 0.4, 0.7), self.f_T_914([176.0, 120.0, 80.0], 0.0, 0.5, 0.3, 0.5)]);;
                j_6839 = 0;;
                'l2: while (j_6839 < R_6840.len()) {
                    k_6838 = 0;;
                    'l3: while (k_6838 < self.st.len(R_6840.get(j_6839))) {
                        tx_2_9745 = self.st.to_num(self.st.char_at(R_6840.get(j_6839), (k_6838 as f64)));;
                        if tr(tx_2_9745) {
                            self.f_px_616_0(((i64f(m::round(l_6837.x_.get())) + k_6838) + (if (((l_6837.s_.get() == 1.0) && (j_6839 < 2)) && (m::sin(((self.g_TT_6274.get() * 6.0) + (i_6836 as f64))) > 0.6)) { 1 } else { 0 })), (i64f(m::round(l_6837.y_.get())) + j_6839), &C3_6841.getf(tx_2_9745), f64::NAN);
                        }
                        k_6838 = k_6838 + 1;
                    }
                    j_6839 = j_6839 + 1;
                }
            }
            i_6836 = i_6836 + 1;
        }
    }

    fn f_wipe_944_1(&self, x_6775: f64, y_6776: f64, w_6777: i64, h_6778: i64) {
        let mut i_6779: i64 = 0;
        let mut j_6780: i64 = 0;
        let mut x_2_9698: i64 = 0;
        let mut y_2_9699: i64 = 0;
        x_2_9698 = (i64f(m::round(x_6775)) - 4);;
        y_2_9699 = (i64f(m::round(y_6776)) - 2);;
        j_6780 = 0.max(y_2_9699);;
        'l1: while ((j_6780 < (y_2_9699 + h_6778)) && (j_6780 < 46)) {
            i_6779 = 0.max(x_2_9698);;
            'l2: while ((i_6779 < (x_2_9698 + w_6777)) && (i_6779 < 93)) {
                self.g_ST_6276.r().m_.r().set(((j_6780 * 93) + i_6779), (-0.12));;
                i_6779 = i_6779 + 1;
            }
            j_6780 = j_6780 + 1;
        }
    }

    fn f_beads_952(&self, G_6862: &R<S10>) {
        let mut g_6863: Ta<f64> = <Ta<f64>>::u();
        let mut amt_6864: f64 = f64::NAN;
        let mut i_6865: i64 = 0;
        let mut k_6866: i64 = 0;
        let mut b_6867: R<S19> = <R<S19>>::u();
        let mut d_6868: f64 = f64::NAN;
        let mut x_6869: i64 = 0;
        let mut y_6870: i64 = 0;
        let mut L_6871: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut n_6872: i64 = 0;
        let mut hi_6873: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6874: Arr<f64> = <Arr<f64>>::u();
        let mut md_6875: Arr<f64> = <Arr<f64>>::u();
        let mut w_6876: f64 = f64::NAN;
        let mut k_3_9763: i64 = 0;
        g_6863 = G_6862.g_.get();
        amt_6864 = self.f_clamp_2_0(((g_6863.get(1) * 0.85) + (g_6863.get(4) * 0.45)), 0, 1);
        L_6871 = self.g_ST_6276.r().bd_.get();
        n_6872 = L_6871.len();
        hi_6873 = self.f_mix_4(&G_6862.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
        lo_6874 = self.f_mix_4(&G_6862.s0_.get(), &Arr::of(vec![40.0, 52.0, 88.0]), 0.35);
        md_6875 = self.f_mix_4(&G_6862.s0_.get(), &G_6862.s1_.get(), 0.5);
        w_6876 = g_6863.get(9);
        i_6865 = 0;;
        'l1: while (i_6865 < n_6872) {
            'c1: {
                b_6867 = L_6871.get(i_6865);;
                if !b_6867.on_.get() {
                    if (((((i_6865 as f64) + 0.5) / (n_6872 as f64)) < amt_6864) && ({  let t0 = b_6867.w_.get(); let t1 = (t0 - self.g_DT_6275.get()); b_6867.w_.set(t1); t1 } < 0.0)) {
                        b_6867.on_.set(true);;
                        {  let t2 = (((4 + 2) as f64) + (self.f_hsh_900_0((((i_6865 as f64) * 3.1) + self.g_TT_6274.get())) * 88.0)); b_6867.x_.set(t2); };
                        {  let t3 = (((2 + 1) as f64) + (self.f_hsh_900_0((((i_6865 as f64) * 5.3) + self.g_TT_6274.get())) * 30.0)); b_6867.y_.set(t3); };
                        {  let t4 = (0.4 + (self.f_hsh_900_0(((i_6865 as f64) + self.g_TT_6274.get())) * 0.6)); b_6867.r_.set(t4); };
                        b_6867.v_.set(0.0);;
                    }
                    break 'c1;
                }
                if ((((i_6865 as f64) + 0.5) / (n_6872 as f64)) < amt_6864) {
                    {  let t5 = b_6867.r_.get(); let t6 = (t5 + ((self.g_DT_6275.get() * ((0.1 + (0.2 * g_6863.get(1))) + (0.3 * g_6863.get(2)))) * (0.4 + self.f_hsh_900_1((i_6865 * 9))))); b_6867.r_.set(t6);  };
                } else {
                    {  let t7 = b_6867.r_.get(); let t8 = (t7 - (self.g_DT_6275.get() * 0.12)); b_6867.r_.set(t8);  };
                }
                if (b_6867.r_.get() < 0.3) {
                    b_6867.on_.set(false);;
                    b_6867.w_.set(1.0);;
                    break 'c1;
                }
                if ((b_6867.r_.get() > 2.2) || (b_6867.v_.get() > 0.0)) {
                    d_6868 = (9.0 + (b_6867.r_.get() * 9.0));;
                    {  let t9 = b_6867.v_.get(); let t10 = (t9 + (((d_6868 - b_6867.v_.get()) * m::min(1.0, (self.g_DT_6275.get() * 2.5))) * (if (self.f_TX2_923_2((b_6867.x_.get() * 3.0), (b_6867.y_.get() * 1.5)) > 0.36) { 1.0 } else { (-0.6) }))); b_6867.v_.set(t10);  };
                    if (b_6867.v_.get() < 2.0) {
                        b_6867.v_.set(2.0);;
                    }
                    {  let t11 = b_6867.y_.get(); let t12 = (t11 + (b_6867.v_.get() * self.g_DT_6275.get())); b_6867.y_.set(t12);  };
                    {  let t13 = b_6867.x_.get(); let t14 = (t13 + (((m::sin(((b_6867.y_.get() * 0.35) + (i_6865 as f64))) * 3.0) + (w_6876 * 9.0)) * self.g_DT_6275.get())); b_6867.x_.set(t14);  };
                    {  let t15 = b_6867.r_.get(); let t16 = (t15 - (self.g_DT_6275.get() * 0.16)); b_6867.r_.set(t16);  };
                    self.f_wipe_944_1((b_6867.x_.get() - 0.5), (b_6867.y_.get() - 1.0), (if (b_6867.r_.get() > 1.6) { 2 } else { 1 }), 2);
                    k_6866 = 0;;
                    'l2: while (k_6866 < n_6872) {
                        if (((((k_6866 != i_6865) && L_6871.at(k_6866).on_.get()) && (m::abs((L_6871.at(k_6866).x_.get() - b_6867.x_.get())) < 2.0)) && (L_6871.at(k_6866).y_.get() > b_6867.y_.get())) && ((L_6871.at(k_6866).y_.get() - b_6867.y_.get()) < 2.5)) {
                            b_6867.r_.set(m::min(3.2, (b_6867.r_.get() + (L_6871.at(k_6866).r_.get() * 0.45))));;
                            L_6871.at(k_6866).on_.set(false);;
                            { let t17 = L_6871.get(k_6866); let t18 = (0.6 + (self.f_hsh_900_1(k_6866) * 2.0)); t17.w_.set(t18); };
                        }
                        k_6866 = k_6866 + 1;
                    }
                    if (b_6867.r_.get() < 1.0) {
                        b_6867.v_.set(0.0);;
                    }
                    if ((b_6867.y_.get() > ((48 + 2) as f64)) || (b_6867.x_.get() > 97.0)) {
                        b_6867.on_.set(false);;
                        {  let t19 = (0.4 + (self.f_hsh_900_1(i_6865) * 2.0)); b_6867.w_.set(t19); };
                        break 'c1;
                    }
                }
                x_6869 = i64f(m::round(b_6867.x_.get()));;
                y_6870 = i64f(m::round(b_6867.y_.get()));;
                if (b_6867.v_.get() > 5.0) {
                    k_3_9763 = 2;;
                    'l3: while (k_3_9763 < 12) {
                        self.f_px_616_0(x_6869, ((y_6870 - k_3_9763) - 1), &hi_6873, (0.42 * (1.0 - ((k_3_9763 as f64) / 13.0))));
                        if (b_6867.r_.get() > 1.6) {
                            self.f_px_616_0((x_6869 + 1), ((y_6870 - k_3_9763) - 1), &lo_6874, (0.25 * (1.0 - ((k_3_9763 as f64) / 13.0))));
                        }
                        k_3_9763 = k_3_9763 + 1;
                    }
                }
                if (b_6867.r_.get() < 0.8) {
                    self.f_px_616_0(x_6869, y_6870, &hi_6873, 0.65);
                } else {
                    if (b_6867.r_.get() < 1.3) {
                        self.f_px_616_0(x_6869, (y_6870 - 1), &lo_6874, 0.6);
                        self.f_px_616_0(x_6869, y_6870, &hi_6873, 0.95);
                    } else {
                        if (b_6867.r_.get() < 2.0) {
                            self.f_hl_618_0(x_6869, (y_6870 - 1), 2, &lo_6874, 0.45);
                            self.f_hl_618_0(x_6869, y_6870, 2, &hi_6873, 0.85);
                        } else {
                            self.f_hl_618_0(x_6869, (y_6870 - 3), 2, &lo_6874, 0.5);
                            self.f_hl_618_0(x_6869, (y_6870 - 2), 2, &lo_6874, 0.75);
                            self.f_hl_618_0(x_6869, (y_6870 - 1), 2, &md_6875, 0.9);
                            self.f_hl_618_0(x_6869, y_6870, 2, &hi_6873, f64::NAN);
                            if (b_6867.r_.get() > 2.5) {
                                self.f_vl_619_0((x_6869 - 1), (y_6870 - 1), 2, &hi_6873, 0.8);
                                self.f_px_616_0((x_6869 - 1), (y_6870 - 2), &lo_6874, 0.6);
                            }
                        }
                    }
                }
            }
            i_6865 = i_6865 + 1;
        }
    }

    fn f_wipe_944_2(&self, x_6775: i64, y_6776: i64, w_6777: i64, h_6778: i64) {
        let mut i_6779: i64 = 0;
        let mut j_6780: i64 = 0;
        let mut x_2_9698: i64 = 0;
        let mut y_2_9699: i64 = 0;
        x_2_9698 = (x_6775 - 4);;
        y_2_9699 = (y_6776 - 2);;
        j_6780 = 0.max(y_2_9699);;
        'l1: while ((j_6780 < (y_2_9699 + h_6778)) && (j_6780 < 46)) {
            i_6779 = 0.max(x_2_9698);;
            'l2: while ((i_6779 < (x_2_9698 + w_6777)) && (i_6779 < 93)) {
                self.g_ST_6276.r().m_.r().set(((j_6780 * 93) + i_6779), (-0.12));;
                i_6779 = i_6779 + 1;
            }
            j_6780 = j_6780 + 1;
        }
    }

    fn f_slush_953(&self, G_6877: &R<S10>) {
        let mut i_6878: i64 = 0;
        let mut s_6879: R<S19> = <R<S19>>::u();
        let mut x_6880: i64 = 0;
        let mut y_6881: i64 = 0;
        let mut j_6882: i64 = 0;
        let mut k_6883: i64 = 0;
        let mut n_6884: i64 = 0;
        let mut w_6885: i64 = 0;
        let mut q_6886: f64 = f64::NAN;
        let mut a_6887: f64 = f64::NAN;
        let mut L_6888: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wet_6889: Arr<f64> = <Arr<f64>>::u();
        let mut h_6890: f64 = f64::NAN;
        let mut k_3_9770: i64 = 0;
        let mut j_3_9772: i64 = 0;
        let mut x_3_9774: i64 = 0;
        let mut q_2_9775: i64 = 0;
        a_6887 = G_6877.g_.r().get(4);
        L_6888 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_mix_4(&G_6877.am_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.6 - (0.3 * G_6877.ni_.get()))), self.f_mix_4(&G_6877.am_.get(), &Arr::of(vec![244.0, 248.0, 255.0]), (0.36 - (0.12 * G_6877.ni_.get()))), self.f_mix_4(&G_6877.am_.get(), &Arr::of(vec![220.0, 232.0, 255.0]), 0.12)]);
        wet_6889 = self.f_mix_4(&G_6877.s0_.get(), &Arr::of(vec![40.0, 52.0, 88.0]), 0.3);
        i_6878 = 0;;
        'l1: while (i_6878 < 13) {
            'c1: {
                s_6879 = self.g_ST_6276.r().sl_.r().get(i_6878);;
                if !s_6879.on_.get() {
                    if (((((i_6878 as f64) + 0.5) / 13.0) < a_6887) && ({  let t0 = s_6879.w_.get(); let t1 = (t0 - self.g_DT_6275.get()); s_6879.w_.set(t1); t1 } < 0.0)) {
                        s_6879.on_.set(true);;
                        {  let t2 = (((4 + 3) as f64) + (((((((i_6878 * 7) + 3) as f64) + (5.0 * self.f_hsh_900_1((i_6878 + i64f(m::floor(self.g_TT_6274.get())))))) % 13.0) / 13.0) * 88.0)); s_6879.x_.set(t2); };
                        s_6879.y_.set(-1.0);;
                    }
                    break 'c1;
                }
                {  let t3 = s_6879.y_.get(); let t4 = (t3 + (self.g_DT_6275.get() * (((2.0 + (self.f_hsh_900_1((i_6878 * 3)) * 3.0)) + (9.0 * m::max(0.0, m::sin(((self.g_TT_6274.get() * 0.7) + ((i_6878 * 2) as f64)))))) + ((if (a_6887 < 0.2) { 8 } else { 0 }) as f64)))); s_6879.y_.set(t4);  };
                if ((s_6879.x_.get() > 39.0) && (s_6879.x_.get() < 54.0)) {
                    s_6879.x_.set(((if (s_6879.x_.get() < 47.0) { 38 } else { 55 }) as f64));;
                }
                n_6884 = (7 + i64f(m::floor((self.f_hsh_900_0(((i_6878 as f64) * 5.3)) * 11.0))));;
                if (s_6879.y_.get() > ((48 + n_6884) as f64)) {
                    s_6879.on_.set(false);;
                    {  let t5 = (self.f_hsh_900_0(((i_6878 as f64) + self.g_TT_6274.get())) * 2.0); s_6879.w_.set(t5); };
                    break 'c1;
                }
                y_6881 = i64f(m::round(s_6879.y_.get()));;
                k_6883 = (-1);;
                'l2: while (k_6883 < (n_6884 + 15)) {
                    'c2: {
                        j_6882 = (y_6881 - k_6883);;
                        if ((j_6882 < 2) || (j_6882 >= 48)) {
                            break 'c2;
                        }
                        x_6880 = i64f(m::round(((s_6879.x_.get() + (m::sin((((j_6882 as f64) * 0.21) + ((i_6878 as f64) * 1.7))) * 1.5)) + (m::sin((((j_6882 as f64) * 0.53) + (i_6878 as f64))) * 0.7))));;
                        if (k_6883 >= n_6884) {
                            self.f_px_616_0(x_6880, j_6882, &wet_6889, (0.34 * (1.0 - (((k_6883 - n_6884) as f64) / 15.0))));
                            self.f_px_616_0((x_6880 + 1), j_6882, &L_6888.get(1), (0.2 * (1.0 - (((k_6883 - n_6884) as f64) / 15.0))));
                            if (k_6883 < (n_6884 + 2)) {
                                self.f_wipe_944_2(x_6880, j_6882, 2, 1);
                            }
                            break 'c2;
                        }
                        q_6886 = self.f_TX2_923_1(((i_6878 * 23) + 7), (((k_6883 as f64) * 1.7) + ((i_6878 * 11) as f64)));;
                        w_6885 = (if (k_6883 < 0) { 1 } else { (if (q_6886 > 0.62) { 3 } else { (if (q_6886 > 0.42) { 2 } else { 1 }) }) });;
                        if (k_6883 > (n_6884 - 3)) {
                            w_6885 = 1;;
                        }
                        x_6880 = (x_6880 - (if (w_6885 > 2) { 1 } else { 0 }));;
                        q_2_9775 = 0;;
                        'l3: while (q_2_9775 < w_6885) {
                            self.f_px_616_0((x_6880 + q_2_9775), j_6882, &L_6888.get((if (k_6883 < 1) { 3 } else { (if ((q_2_9775 == (w_6885 - 1)) && (w_6885 > 1)) { 2 } else { 1 }) })), (if (k_6883 > (n_6884 - 3)) { 0.6 } else { 0.88 }));
                            q_2_9775 = q_2_9775 + 1;
                        }
                    }
                    k_6883 = k_6883 + 1;
                }
            }
            i_6878 = i_6878 + 1;
        }
        h_6890 = m::max((G_6877.g_.r().get(12) * 0.8), 0.0);;
        if (h_6890 > 0.05) {
            x_3_9774 = 4;;
            'l4: while (x_3_9774 < 97) {
                k_3_9770 = i64f(m::round((h_6890 * (1.0 + (3.0 * self.f_vn_902(((x_3_9774 as f64) / 6.0), 3.0, 2))))));;
                j_3_9772 = 0;;
                'l5: while (j_3_9772 < k_3_9770) {
                    self.f_px_616_0(x_3_9774, ((48 - 1) - j_3_9772), &L_6888.get((if (j_3_9772 == (k_3_9770 - 1)) { 1 } else { (if (j_3_9772 != 0) { 2 } else { 3 }) })), f64::NAN);
                    j_3_9772 = j_3_9772 + 1;
                }
                x_3_9774 = x_3_9774 + 1;
            }
        }
    }

    fn f_winter_954(&self, G_6891: &R<S10>) {
        let mut g_6892: Ta<f64> = <Ta<f64>>::u();
        let mut x_6893: i64 = 0;
        let mut y_6894: i64 = 0;
        let mut i_6895: i64 = 0;
        let mut k_6896: i64 = 0;
        let mut a_6898: f64 = f64::NAN;
        let mut c_6899: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6900: Arr<f64> = <Arr<f64>>::u();
        let mut fr_6901: f64 = f64::NAN;
        let mut x_3_9779: i64 = 0;
        let mut y_3_9782: i64 = 0;
        let mut a_2_9784: f64 = f64::NAN;
        g_6892 = G_6891.g_.get();
        c_6899 = self.f_T_914([255.0, 255.0, 255.0], 0.0, 0.6, 0.5, 0.7);
        c2_6900 = self.f_T_914([200.0, 216.0, 244.0], 0.0, 0.5, 0.3, 0.5);
        fr_6901 = (g_6892.get(15) * (0.94 + (0.06 * m::sin((self.g_TT_6274.get() * 0.4)))));
        if (g_6892.get(6) > 0.05) {
            x_6893 = 4;;
            'l1: while (x_6893 < 97) {
                k_6896 = i64f(m::round((g_6892.get(6) * ((1.5 + (3.4 * self.f_vn_902(((x_6893 as f64) / 11.0), 1.0, 5))) + (if (x_6893 > 88) { (((x_6893 - 88) as f64) * 0.3) } else { 0.0 })))));;
                y_6894 = 0;;
                'l2: while (y_6894 < k_6896) {
                    self.f_px_616_0(x_6893, ((48 - 1) - y_6894), &(if (y_6894 == (k_6896 - 1)) { c_6899.clone() } else { (if (y_6894 > 1) { c_6899.clone() } else { c2_6900.clone() }) }), f64::NAN);
                    y_6894 = y_6894 + 1;
                }
                x_6893 = x_6893 + 1;
            }
        }
        if (fr_6901 > 0.03) {
            y_3_9782 = 0;; i_6895 = 0;;
            'l3: while (y_3_9782 < 46) {
                x_3_9779 = 0;;
                'l4: while (x_3_9779 < 93) {
                    'c4: {
                        a_6898 = ((fr_6901 - self.g_FR_6336.r().get(i_6895)) * 9.0);;
                        if (a_6898 > 0.0) {
                            self.f_px_616_0((x_3_9779 + 4), (y_3_9782 + 2), &c_6899, m::min(a_6898, 0.95));
                            break 'c4;
                        }
                        a_2_9784 = ((fr_6901 - self.g_F2_6337.r().get(i_6895)) * 5.0);;
                        if (a_2_9784 > 0.0) {
                            self.f_px_616_0((x_3_9779 + 4), (y_3_9782 + 2), &(if (a_2_9784 > 2.2) { c_6899.clone() } else { c2_6900.clone() }), m::min(a_2_9784, 0.66));
                        }
                    }
                    x_3_9779 = x_3_9779 + 1; i_6895 = i_6895 + 1;
                }
                y_3_9782 = y_3_9782 + 1;
            }
        }
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_lights_959_0(&self, x_6921: f64, y_6922: i64) -> [f64; 3] {
        let mut q_6923: f64 = f64::NAN;
        let mut a_6924: f64 = f64::NAN;
        q_6923 = self.f_clamp_2_4((1.05 - (m::sqrt(((((x_6921 - 52.0) * (x_6921 - 52.0)) * 0.35) + (((y_6922 - 46) * (y_6922 - 46)) as f64))) / 90.0)), 0.62, 1);
        a_6924 = m::pow(self.f_clamp_2_0((1.1 - (m::sqrt((((((x_6921 - 91.0) - 5.0) * ((x_6921 - 91.0) - 5.0)) * 0.55) + ((((y_6922 - 16) * (y_6922 - 16)) as f64) * 0.8))) / 50.0)), 0, 1), 1.25);
        return [q_6923, a_6924, (0.35 + (0.4 * self.f_clamp_2_0((((y_6922 - 20) as f64) / 40.0), 0, 1)))];
    }

    fn f_capture_960(&self, fn_6925: u16) -> R<S27> {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut sv_6926: Ta<u8> = <Ta<u8>>::u();
        let mut R_6927: R<S27> = <R<S27>>::u();
        let mut i_6928: i64 = 0;
        let mut j_6929: i64 = 0;
        let mut l_6930: [f64; 3] = <[f64; 3]>::u();
        let mut i_2_9796: i64 = 0;
        sv_6926 = self.g_fb_5.slice(f64::NAN, f64::NAN);
        R_6927 = R::new(S27 { p_: JC::new(Arr::<f64>::of(vec![])), c_: JC::new(Arr::<f64>::of(vec![])), w_: JC::new(Arr::<f64>::of(vec![])), a_: JC::new(Arr::<f64>::of(vec![])), b_: JC::new(Arr::<f64>::of(vec![])) });
        self.f_noClip_19();
        i_6928 = 0;;
        'l1: while (i_6928 < ((128 * 64) * 3)) {
            l_g_fb_5.seti(i_6928, 1);;
            l_g_fb_5.seti((i_6928 + 1), 2);;
            l_g_fb_5.seti((i_6928 + 2), 3);;
            i_6928 = (i_6928 + 3);;
        }
        self.call1(fn_6925);
        i_2_9796 = 0;;
        'l2: while (i_2_9796 < (128 * 64)) {
            'c2: {
                j_6929 = (i_2_9796 * 3);;
                if (((l_g_fb_5.geti(j_6929) == 1) && (l_g_fb_5.geti((j_6929 + 1)) == 2)) && (l_g_fb_5.geti((j_6929 + 2)) == 3)) {
                    break 'c2;
                }
                l_6930 = self.f_lights_959_0(((i_2_9796 % 128) as f64), (i32f(((i_2_9796 as f64) / 128.0)) | i32i(0)));;
                let _ = R_6927.p_.r().push((j_6929 as f64));
                let _ = { let t0 = R_6927.c_.get(); t0.push((l_g_fb_5.geti(j_6929) as f64)); t0.push((l_g_fb_5.geti((j_6929 + 1)) as f64)); t0.push((l_g_fb_5.geti((j_6929 + 2)) as f64)); t0.len() };
                let _ = R_6927.w_.r().push(l_6930[0]);
                let _ = R_6927.a_.r().push(l_6930[1]);
                let _ = R_6927.b_.r().push(l_6930[2]);
            }
            i_2_9796 = i_2_9796 + 1;
        }
        self.g_fb_5.put(&sv_6926, f64::NAN);
        R_6927.p_.set(R_6927.p_.r().conv::<i32>());;
        R_6927.c_.set(R_6927.c_.r().conv::<f32>());;
        R_6927.w_.set(R_6927.w_.r().conv::<f32>());;
        R_6927.a_.set(R_6927.a_.r().conv::<f32>());;
        R_6927.b_.set(R_6927.b_.r().conv::<f32>());;
        return R_6927.clone();
    }

    fn f_toneBlit_961(&self, R_6931: &R<S27>, G_6932: &R<S10>) {
        let mut f_6933: Ta<u8> = <Ta<u8>>::u();
        let mut n_6934: i64 = 0;
        let mut i_6935: i64 = 0;
        let mut j_6936: f64 = f64::NAN;
        let mut k_6937: i64 = 0;
        let mut l_6938: f64 = f64::NAN;
        let mut q_6939: f64 = f64::NAN;
        let mut u_6940: f64 = f64::NAN;
        let mut r_6941: f64 = f64::NAN;
        let mut g_6942: f64 = f64::NAN;
        let mut b_6943: f64 = f64::NAN;
        let mut P_6944: Arr<f64> = <Arr<f64>>::u();
        let mut Q1_6945: Arr<f64> = <Arr<f64>>::u();
        let mut A_6946: Arr<f64> = <Arr<f64>>::u();
        let mut B1_6947: Arr<f64> = <Arr<f64>>::u();
        let mut D_6948: Arr<f64> = <Arr<f64>>::u();
        let mut w1_6949: f64 = f64::NAN;
        let mut w2_6950: f64 = f64::NAN;
        f_6933 = self.g_fb_5.clone();
        n_6934 = R_6931.p_.r().len();
        r_6941 = ((G_6932.rm_.r().get(0) / 205.0) + (G_6932.fl_.get() * 0.16));
        g_6942 = ((G_6932.rm_.r().get(1) / 205.0) + (G_6932.fl_.get() * 0.15));
        b_6943 = ((G_6932.rm_.r().get(2) / 205.0) + (G_6932.fl_.get() * 0.2));
        P_6944 = R_6931.p_.get();
        Q1_6945 = R_6931.c_.get();
        A_6946 = R_6931.w_.get();
        B1_6947 = R_6931.a_.get();
        D_6948 = R_6931.b_.get();
        w1_6949 = G_6932.lt_.r().get(0);
        w2_6950 = G_6932.lt_.r().get(1);
        i_6935 = 0;; k_6937 = 0;;
        'l1: while (i_6935 < n_6934) {
            j_6936 = P_6944.get(i_6935);;
            l_6938 = (0.45 + (0.6 * A_6946.get(i_6935)));;
            q_6939 = ((B1_6947.get(i_6935) * w1_6949) * 0.85);;
            u_6940 = ((D_6948.get(i_6935) * w2_6950) * 0.42);;
            f_6933.setf(j_6936, m::min(255.0, (Q1_6945.get(k_6937) * (((r_6941 * l_6938) + q_6939) + u_6940))));;
            f_6933.setf((j_6936 + 1.0), m::min(255.0, (Q1_6945.get((k_6937 + 1)) * (((g_6942 * l_6938) + (0.74 * q_6939)) + (0.72 * u_6940)))));;
            f_6933.setf((j_6936 + 2.0), m::min(255.0, (Q1_6945.get((k_6937 + 2)) * (((b_6943 * l_6938) + (0.4 * q_6939)) + (0.42 * u_6940)))));;
            i_6935 = i_6935 + 1; k_6937 = (k_6937 + 3);;
        }
    }

    fn f_inTable_964(&self, x_6975: i64, y_6976: i64) -> bool {
        let mut u_6977: f64 = f64::NAN;
        let mut v_6978: f64 = f64::NAN;
        u_6977 = (((x_6975 - 46) as f64) / 51.0);
        v_6978 = (((y_6976 - 65) as f64) / 15.5);
        return (((u_6977 * u_6977) + (v_6978 * v_6978)) < 1.0);
    }

    fn f_tableLight_963(&self, G_6960: &R<S10>) {
        let l_g_CSH_6303 = self.g_CSH_6303.sl();
        let mut s_6961: f64 = f64::NAN;
        let mut a_6962: f64 = f64::NAN;
        let mut x_6963: i64 = 0;
        let mut y_6964: i64 = 0;
        let mut i_6965: i64 = 0;
        let mut u_6966: f64 = f64::NAN;
        let mut sl_6967: f64 = f64::NAN;
        let mut f_6968: Ta<u8> = <Ta<u8>>::u();
        let mut c0_6969: f64 = f64::NAN;
        let mut c1_6970: f64 = f64::NAN;
        let mut c2_6971: f64 = f64::NAN;
        let mut dn_6972: f64 = f64::NAN;
        let mut sw_6973: f64 = f64::NAN;
        let mut k_6974: f64 = f64::NAN;
        s_6961 = (self.f_clamp_2_0(((G_6960.g_.r().get(0) * 1.3) - 0.3), 0, 1) * (if (G_6960.g_.r().get(10) > 0.5) { 0.4 } else { 1.0 }));
        a_6962 = (s_6961 * self.f_lerp_3(self.f_lerp_3(0.17, 0.6, G_6960.du_.get()), 0.34, G_6960.ni_.get()));
        f_6968 = self.g_fb_5.clone();
        c0_6969 = ((G_6960.ky_.r().get(0) / 190.0) + 0.4);
        c1_6970 = ((G_6960.ky_.r().get(1) / 190.0) + 0.4);
        c2_6971 = ((G_6960.ky_.r().get(2) / 190.0) + 0.35);
        dn_6972 = m::max(G_6960.du_.get(), G_6960.ni_.get());
        sw_6973 = (5.0 * m::sin((self.g_ST_6276.r().dr_.get() * 0.05)));
        if (a_6962 < 0.02) {
            return;
        }
        y_6964 = 50;;
        'l1: while (y_6964 < 64) {
            sl_6967 = ((((y_6964 - 52) as f64) * self.f_lerp_3(2.2, 0.0, dn_6972)) + (sw_6973 * (1.0 - dn_6972)));;
            x_6963 = 2;;
            'l2: while (x_6963 < 96) {
                'c2: {
                    if !self.f_inTable_964(x_6963, y_6964) {
                        break 'c2;
                    }
                    u_6966 = ((x_6963 as f64) - sl_6967);;
                    k_6974 = (if (dn_6972 > 0.5) { self.f_clamp_2_0((((30.0 + (((y_6964 - 50) as f64) * 1.6)) - ((x_6963 - 60).abs() as f64)) / 6.0), 0, 1) } else { ((if (((u_6966 > 24.0) && (u_6966 < 74.0)) && !((u_6966 > 47.0) && (u_6966 < 50.0))) { 1 } else { 0 }) as f64) });;
                    if ((y_6964 > 55) && ((m::abs(((((x_6963 - 44) as f64) - (((((if ((x_6963 - 60) > 0) { 1 } else { (-1) }) * (y_6964 - 55)) as f64) * 0.5) * dn_6972)) - ((((y_6964 - 55) as f64) * 2.4) * (1.0 - dn_6972)))) < 6.0) || ((m::abs(((((x_6963 - 19) as f64) + ((((y_6964 - 55) as f64) * 0.9) * dn_6972)) - ((((y_6964 - 55) as f64) * 2.4) * (1.0 - dn_6972)))) < 9.0) && (((x_6963 + y_6964) % 5) != 0)))) {
                        k_6974 = (k_6974 * 0.12);;
                    }
                    if (G_6960.shw_.get() > 0.02) {
                        k_6974 = (k_6974 * (1.0 - ((G_6960.shw_.get() * l_g_CSH_6303.get(x_6963)) * 0.9)));;
                    }
                    k_6974 = (k_6974 * a_6962);;
                    i_6965 = (((y_6964 * 128) + x_6963) * 3);;
                    f_6968.set(i_6965, m::min(255.0, ((f_6968.geti(i_6965) as f64) * (1.0 + (k_6974 * c0_6969)))));;
                    f_6968.set((i_6965 + 1), m::min(255.0, ((f_6968.geti((i_6965 + 1)) as f64) * (1.0 + (k_6974 * c1_6970)))));;
                    f_6968.set((i_6965 + 2), m::min(255.0, ((f_6968.geti((i_6965 + 2)) as f64) * (1.0 + (k_6974 * c2_6971)))));;
                }
                x_6963 = x_6963 + 1;
            }
            y_6964 = y_6964 + 1;
        }
    }

    fn f_lite_904_5(&self, cx_6400: f64, cy_6401: i64, rx_6402: i64, ry_6403: i64, g_6404: f64, r1_6405: i64, g1_6406: f64, b1_6407: f64) {
        let mut ya_6408: f64 = f64::NAN;
        let mut yb_6409: f64 = f64::NAN;
        let mut xa_6410: f64 = f64::NAN;
        let mut xb_6411: f64 = f64::NAN;
        let mut x_6412: f64 = f64::NAN;
        let mut y_6413: f64 = f64::NAN;
        let mut d_6414: f64 = f64::NAN;
        let mut v_6415: f64 = f64::NAN;
        let mut i_6416: f64 = f64::NAN;
        let mut f_6417: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9486: f64 = f64::NAN;
        if (g_6404 < 0.02) {
            return;
        }
        ya_6408 = m::max(self.g_clip_6.y0_.get(), ((cy_6401 - ry_6403) as f64));
        yb_6409 = m::min((self.g_clip_6.y1_.get() - 1.0), ((cy_6401 + ry_6403) as f64));
        xa_6410 = m::max(self.g_clip_6.x0_.get(), (i64f(m::ceil((cx_6400 - (rx_6402 as f64)))) as f64));
        xb_6411 = m::min((self.g_clip_6.x1_.get() - 1.0), (i64f(m::floor((cx_6400 + (rx_6402 as f64)))) as f64));
        f_6417 = self.g_fb_5.clone();
        y_6413 = ya_6408;;
        'l1: while (y_6413 <= yb_6409) {
            v_6415 = ((y_6413 - (cy_6401 as f64)) / (ry_6403 as f64));;
            v_6415 = (v_6415 * v_6415);;
            x_6412 = xa_6410;; i_6416 = (((y_6413 * 128.0) + xa_6410) * 3.0);;
            'l2: while (x_6412 <= xb_6411) {
                'c2: {
                    d_6414 = ((x_6412 - cx_6400) / (rx_6402 as f64));;
                    d_2_9486 = ((1.0 - (d_6414 * d_6414)) - v_6415);;
                    if (d_2_9486 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9486 = (d_2_9486 * ((d_2_9486 * g_6404) * 255.0));;
                    f_6417.setf(i_6416, m::min(255.0, ((f_6417.getif(i_6416) as f64) + (d_2_9486 * (r1_6405 as f64)))));;
                    f_6417.setf((i_6416 + 1.0), m::min(255.0, ((f_6417.getif((i_6416 + 1.0)) as f64) + (d_2_9486 * g1_6406))));;
                    f_6417.setf((i_6416 + 2.0), m::min(255.0, ((f_6417.getif((i_6416 + 2.0)) as f64) + (d_2_9486 * b1_6407))));;
                }
                x_6412 = x_6412 + 1.0; i_6416 = (i_6416 + 3.0);;
            }
            y_6413 = y_6413 + 1.0;
        }
    }

    fn f_tramLight_965(&self, G_6979: &R<S10>) {
        let mut a_6980: f64 = f64::NAN;
        let mut x_6981: f64 = f64::NAN;
        a_6980 = (((((G_6979.du_.get() * 0.5) + (G_6979.ni_.get() * 0.8)) + (G_6979.fg_.get() * 0.3)) + (G_6979.g_.r().get(9) * 0.4)) * self.f_clamp_2_0((G_6979.lt_.r().get(3) * 2.0), 0, 1));
        x_6981 = G_6979.tx_.get();
        if ((a_6980 < 0.05) || (x_6981 < -40.0)) {
            return;
        }
        self.g_clip_6.y0_.set(49.0);;
        self.f_lite_904_5(((x_6981 * 0.9) + 4.0), 57, 24, 12, (a_6980 * 0.4), 1, 0.72, 0.36);
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x0_.set(98.0);;
        self.f_lite_904_5((150.0 - (x_6981 * 0.6)), 38, 14, 30, (a_6980 * 0.3), 1, 0.7, 0.36);
        self.g_clip_6.x0_.set(0.0);;
    }

    fn f_lights_959_1(&self, x_6921: i64, y_6922: i64) -> [f64; 3] {
        let mut q_6923: f64 = f64::NAN;
        let mut a_6924: f64 = f64::NAN;
        q_6923 = self.f_clamp_2_4((1.05 - (m::sqrt((((((x_6921 - 52) * (x_6921 - 52)) as f64) * 0.35) + (((y_6922 - 46) * (y_6922 - 46)) as f64))) / 90.0)), 0.62, 1);
        a_6924 = m::pow(self.f_clamp_2_0((1.1 - (m::sqrt(((((((x_6921 - 91) - 5) * ((x_6921 - 91) - 5)) as f64) * 0.55) + ((((y_6922 - 16) * (y_6922 - 16)) as f64) * 0.8))) / 50.0)), 0, 1), 1.25);
        return [q_6923, a_6924, (0.35 + (0.4 * self.f_clamp_2_0((((y_6922 - 20) as f64) / 40.0), 0, 1)))];
    }

    fn f_A_962_0(&self, h_6951: [f64; 3], x_6952: i64, y_6953: i64) -> Arr<f64> {
        let mut v_6954: [f64; 3] = <[f64; 3]>::u();
        let mut l_6955: [f64; 3] = <[f64; 3]>::u();
        let mut G_6956: R<S10> = <R<S10>>::u();
        let mut d_6957: f64 = f64::NAN;
        let mut q_6958: f64 = f64::NAN;
        let mut u_6959: f64 = f64::NAN;
        v_6954 = self.f_C_1_0(h_6951);
        l_6955 = self.f_lights_959_1(x_6952, y_6953);
        G_6956 = self.g_G0_6277.get();
        d_6957 = (0.45 + (0.6 * l_6955[0]));
        q_6958 = ((l_6955[1] * G_6956.lt_.r().get(0)) * 0.85);
        u_6959 = ((l_6955[2] * G_6956.lt_.r().get(1)) * 0.42);
        return Arr::<f64>::of(vec![((i32f(m::min(255.0, (v_6954[0] * ((((G_6956.rm_.r().get(0) / 205.0) * d_6957) + q_6958) + u_6959)))) | i32i(0)) as f64), ((i32f(m::min(255.0, (v_6954[1] * ((((G_6956.rm_.r().get(1) / 205.0) * d_6957) + (0.74 * q_6958)) + (0.72 * u_6959))))) | i32i(0)) as f64), ((i32f(m::min(255.0, (v_6954[2] * ((((G_6956.rm_.r().get(2) / 205.0) * d_6957) + (0.4 * q_6958)) + (0.42 * u_6959))))) | i32i(0)) as f64)]);
    }

    fn f_px_616_7(&self, x_4082: f64, y_4083: i64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8473: i64 = 0;
        let mut y_2_8474: i64 = 0;
        x_2_8473 = self.f_fl__615(x_4082);;
        y_2_8474 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8473 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8473 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8474 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8474 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8474 * 128) + x_2_8473) * 3);
        if (a_4085.is_nan() || (a_4085 >= 1.0)) {
            l_g_fb_5.set(i_4086, c_4084[0]);;
            l_g_fb_5.set((i_4086 + 1), c_4084[1]);;
            l_g_fb_5.set((i_4086 + 2), c_4084[2]);;
        } else {
            if (a_4085 > 0.0) {
                l_g_fb_5.seti(i_4086, (i32f((((l_g_fb_5.geti(i_4086) as f64) + ((c_4084[0] - (l_g_fb_5.geti(i_4086) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 1), (i32f((((l_g_fb_5.geti((i_4086 + 1)) as f64) + ((c_4084[1] - (l_g_fb_5.geti((i_4086 + 1)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_4086 + 2), (i32f((((l_g_fb_5.geti((i_4086 + 2)) as f64) + ((c_4084[2] - (l_g_fb_5.geti((i_4086 + 2)) as f64)) * a_4085)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_gp_901_2(&self, x_6384: i64, y_6385: i64, w_6386: i64, h_6387: i64, c_6388: &Arr<f64>, a_6389: f64) {
        self.f_rect_617((x_6384 as f64), (y_6385 as f64), (w_6386 as f64), (h_6387 as f64), &c_6388, a_6389);
    }

    fn f_gp_901_3(&self, x_6384: f64, y_6385: i64, w_6386: i64, h_6387: i64, c_6388: &Arr<f64>, a_6389: f64) {
        self.f_rect_617((i64f(m::round(x_6384)) as f64), (y_6385 as f64), (w_6386 as f64), (h_6387 as f64), &c_6388, a_6389);
    }

    fn f_props_966(&self, G_6982: &R<S10>) {
        let mut i_6983: i64 = 0;
        let mut x_6984: f64 = f64::NAN;
        let mut y_6985: i64 = 0;
        let mut a_6986: f64 = f64::NAN;
        let mut h_6987: f64 = f64::NAN;
        let mut n_6988: f64 = f64::NAN;
        let mut e_6989: Arr<f64> = <Arr<f64>>::u();
        let mut e2_6990: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9808: i64 = 0;
        let mut n_3_9810: i64 = 0;
        self.f_toneBlit_961(&self.g_OVER_6356.get(), &G_6982);
        e_6989 = self.f_mix_4(&self.f_A_962_0([240.0, 252.0, 255.0], 19, 40), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        e2_6990 = self.f_A_962_0([180.0, 212.0, 220.0], 19, 40);
        y_6985 = 0;;
        'l1: while (y_6985 < 20) {
            n_6988 = (Arr::<f64>::of(vec![3.0, 5.0, 7.0, 8.0, 9.0, 9.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0, 10.0])).get(y_6985);;
            self.f_hl_618_1((19.0 - n_6988), (34 + y_6985), ((n_6988 * 2.0) + 1.0), &e_6989, 0.13);
            self.f_px_616_3((19.0 - n_6988), (34 + y_6985), &e_6989, 0.85);
            self.f_px_616_3((19.0 + n_6988), (34 + y_6985), &e2_6990, 0.85);
            if ((y_6985 > 2) && (y_6985 < 17)) {
                self.f_px_616_7(((19.0 - n_6988) + 2.0), (34 + y_6985), [255.0, 255.0, 255.0], (0.55 - (0.2 * G_6982.ni_.get())));
            }
            if ((y_6985 > 4) && (y_6985 < 9)) {
                self.f_px_616_7(((19.0 - n_6988) + 3.0), (34 + y_6985), [255.0, 255.0, 255.0], (0.4 - (0.15 * G_6982.ni_.get())));
            }
            y_6985 = y_6985 + 1;
        }
        self.f_hl_618_0((19 - 3), 33, 7, &e_6989, 0.85);
        self.f_gp_901_2((19 - 1), 30, 3, 2, &e_6989, f64::NAN);
        self.f_hl_618_0(19, 32, 1, &e2_6990, f64::NAN);
        self.f_hl_618_0((19 - 10), 53, 21, &e_6989, 0.5);
        if (G_6982.lt_.r().get(0) > 0.1) {
            self.f_gp_901_2((19 + 7), 38, 1, 4, &Arr::of(vec![255.0, 216.0, 144.0]), (G_6982.lt_.r().get(0) * 0.7));
        }
        i_6983 = 0;;
        'l2: while (i_6983 < 2) {
            n_3_9810 = (if (i_6983 != 0) { 9 } else { 19 });;
            y_2_9808 = 0;;
            'l3: while (y_2_9808 < n_3_9810) {
                h_6987 = ((y_2_9808 as f64) / (n_3_9810 as f64));;
                a_6986 = (((((1.0 - (0.45 * G_6982.g_.r().get(2))) * (1.0 - h_6987)) * m::min(1.0, (((y_2_9808 as f64) / 3.0) + 0.35))) * (0.5 + (0.25 * self.f_clamp_2_2(G_6982.g_.r().get(13), 0.0, 1.0)))) * (0.8 + (0.2 * m::sin((((y_2_9808 as f64) * 0.5) - (self.g_TT_6274.get() * 2.0))))));;
                x_6984 = (((((44 - 2) + (i_6983 * 5)) as f64) + (m::sin((((self.g_TT_6274.get() * 0.9) - ((y_2_9808 as f64) * 0.27)) + ((i_6983 as f64) * 0.5))) * (0.5 + (h_6987 * 3.0)))) - (h_6987 * 3.0));;
                self.f_gp_901_3(x_6984, (41 - y_2_9808), (if (((i_6983 != 0) || (y_2_9808 < 2)) || (y_2_9808 > 13)) { 1 } else { 2 }), 1, &Arr::of(vec![255.0, 255.0, 255.0]), (a_6986 * (if (i_6983 != 0) { 0.7 } else { 1.0 })));
                y_2_9808 = y_2_9808 + 1;
            }
            i_6983 = i_6983 + 1;
        }
    }

    fn f_plume_968(&self, G_6999: &R<S10>) {
        let mut p_7000: f64 = f64::NAN;
        let mut cold_7001: f64 = f64::NAN;
        let mut rch_7002: f64 = f64::NAN;
        let mut fade_7003: f64 = f64::NAN;
        let mut x_7004: i64 = 0;
        let mut y_7005: i64 = 0;
        let mut i_7006: i64 = 0;
        let mut u_7007: f64 = f64::NAN;
        let mut hw_7008: f64 = f64::NAN;
        let mut yc_7009: f64 = f64::NAN;
        let mut d_7010: f64 = f64::NAN;
        let mut a_7011: f64 = f64::NAN;
        let mut f_7012: Ta<u8> = <Ta<u8>>::u();
        let mut m_7013: Ta<f32> = <Ta<f32>>::u();
        let mut c_7014: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7015: Arr<f64> = <Arr<f64>>::u();
        let mut k_7016: i64 = 0;
        let mut v_7017: f64 = f64::NAN;
        let mut grow_7018: f64 = f64::NAN;
        let mut q_7019: Arr<f64> = <Arr<f64>>::u();
        let mut sh_7020: f64 = f64::NAN;
        p_7000 = self.g_ST_6276.r().pt_.get();
        cold_7001 = G_6999.g_.r().get(13);
        rch_7002 = ((12.0 + (44.0 * cold_7001)) * m::min(1.0, ((p_7000 / 2.2) + 0.12)));
        fade_7003 = self.f_smooth01_150(p_7000, 4.2, 8.5);
        f_7012 = self.g_fb_5.clone();
        m_7013 = self.g_ST_6276.r().m_.get();
        c_7014 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &G_6999.rm_.get(), (0.3 + (0.15 * G_6999.ni_.get()))), &Arr::of(vec![255.0, 216.0, 160.0]), (G_6999.lt_.r().get(0) * 0.25));
        c2_7015 = self.f_mix_4(&c_7014, &G_6999.rm_.get(), 0.28);
        grow_7018 = (if (p_7000 < 4.6) { ((self.g_DT_6275.get() * 0.62) * cold_7001) } else { 0.0 });
        sh_7020 = (self.g_TT_6274.get() * 7.0);
        x_7004 = 4.max(i64f(m::floor((103.0 - (rch_7002 * 1.25)))));;
        'l1: while (x_7004 < 104) {
            u_7007 = (((103 - x_7004) as f64) / rch_7002);;
            hw_7008 = (1.8 + (((6.0 + (13.0 * cold_7001)) * m::pow(m::min(u_7007, 1.2), 0.7)) * m::min(1.0, ((p_7000 / 3.0) + 0.25))));;
            yc_7009 = ((22.0 - (u_7007 * 3.0)) - ((p_7000 * 0.5) * u_7007));;
            y_7005 = 1.max(i64f(m::floor((yc_7009 - (hw_7008 * 1.3)))));;
            'l2: while ((y_7005 as f64) < m::min(47.0, (yc_7009 + (hw_7008 * 1.3)))) {
                'c2: {
                    v_7017 = (((y_7005 as f64) - yc_7009) / hw_7008);;
                    d_7010 = ((((1.0 - (v_7017 * v_7017)) - (m::max(0.0, (u_7007 - 0.7)) * 2.6)) + ((self.f_TX2_923_2((((x_7004 as f64) * 1.4) + sh_7020), (((y_7005 as f64) * 1.7) + (p_7000 * 2.0))) - 0.5) * 1.5)) - (fade_7003 * 2.1));;
                    if (d_7010 <= 0.08) {
                        break 'c2;
                    }
                    if (((x_7004 < 97) && (y_7005 >= 2)) && (grow_7018 > 0.0)) {
                        k_7016 = ((((y_7005 - 2) * 93) + x_7004) - 4);;
                        if (m_7013.get(k_7016) < 1.05) {
                            { let t0 = k_7016; let t1 = m_7013.get(t0); let t2 = (t1 + (grow_7018 * m::min(1.0, (d_7010 * 1.6)))); m_7013.set(t0, t2);  };
                        }
                    }
                    a_7011 = (if (d_7010 > 0.75) { 0.86 } else { (if (d_7010 > 0.4) { 0.62 } else { 0.34 }) });;
                    a_7011 = (a_7011 * (0.95 - (0.25 * u_7007)));;
                    q_7019 = (if ((v_7017 > 0.25) && (d_7010 < 0.9)) { c2_7015.clone() } else { c_7014.clone() });;
                    i_7006 = (((y_7005 * 128) + x_7004) * 3);;
                    { let t3 = i_7006; let t4 = f_7012.geti(t3); let t5 = ((t4 as f64) + ((q_7019.get(0) - (f_7012.geti(i_7006) as f64)) * a_7011)); f_7012.set(t3, t5);  };
                    { let t6 = (i_7006 + 1); let t7 = f_7012.geti(t6); let t8 = ((t7 as f64) + ((q_7019.get(1) - (f_7012.geti((i_7006 + 1)) as f64)) * a_7011)); f_7012.set(t6, t8);  };
                    { let t9 = (i_7006 + 2); let t10 = f_7012.geti(t9); let t11 = ((t10 as f64) + ((q_7019.get(2) - (f_7012.geti((i_7006 + 2)) as f64)) * a_7011)); f_7012.set(t9, t11);  };
                }
                y_7005 = y_7005 + 1;
            }
            x_7004 = x_7004 + 1;
        }
    }

    fn f_works_967(&self, G_6991: &R<S10>) {
        let mut x_6992: i64 = 0;
        let mut y_6993: i64 = 0;
        let mut a_6994: f64 = f64::NAN;
        let mut i_6995: i64 = 0;
        let mut p_6996: f64 = f64::NAN;
        let mut on_6997: bool = false;
        let mut c_6998: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9814: i64 = 0;
        let mut y_2_9815: i64 = 0;
        let mut a_2_9816: f64 = f64::NAN;
        let mut c_2_9817: f64 = f64::NAN;
        let mut i_2_9818: i64 = 0;
        x_6992 = 110;
        y_6993 = 31;
        p_6996 = self.g_ST_6276.r().pr_.get();
        on_6997 = (self.g_ST_6276.r().rel_.get() <= 0.0);
        a_6994 = (self.f_lerp_3((-2.7), (-0.35), p_6996) + (m::sin((self.g_TT_6274.get() * 5.0)) * 0.03));;
        c_6998 = self.f_A_962_0([92.0, 60.0, 92.0], x_6992, y_6993);;
        i_6995 = 0;;
        'l1: while (i_6995 < 4) {
            self.f_gp_901_0(((x_6992 as f64) + (m::cos(a_6994) * (i_6995 as f64))), ((y_6993 as f64) + (m::sin(a_6994) * (i_6995 as f64))), 1, 1, &c_6998, f64::NAN);
            i_6995 = i_6995 + 1;
        }
        x_2_9814 = 119;;
        y_2_9815 = 30;;
        c_2_9817 = (if on_6997 { (0.75 + (0.25 * m::sin((self.g_TT_6274.get() * 2.4)))) } else { 0.12 });;
        self.f_rect_617(((x_2_9814 - 1) as f64), ((y_2_9815 - 1) as f64), 5.0, 5.0, &self.f_A_962_0([176.0, 108.0, 80.0], x_2_9814, y_2_9815), f64::NAN);
        self.f_rect_617((x_2_9814 as f64), (y_2_9815 as f64), 3.0, 3.0, &self.f_mix_4(&Arr::of(vec![160.0, 56.0, 72.0]), &Arr::of(vec![255.0, 88.0, 72.0]), c_2_9817), f64::NAN);
        self.f_px_616_5(x_2_9814, y_2_9815, [255.0, 176.0, 160.0], (0.4 + (c_2_9817 * 0.5)));
        self.f_lite_904_0((x_2_9814 + 1), (y_2_9815 + 1), 10, 8, (c_2_9817 * ((0.14 + (0.34 * G_6991.ni_.get())) + (0.2 * G_6991.du_.get()))), 1, 0.25, 0.16);
        i_2_9818 = 0;;
        'l2: while (i_2_9818 < 9) {
            a_2_9816 = ((1.0 - ((i_2_9818 as f64) / 9.0)) * 0.5);;
            self.f_gp_901_3(((101.0 - ((i_2_9818 as f64) * 0.5)) + (m::sin(((self.g_TT_6274.get() * 1.7) - ((i_2_9818 as f64) * 0.6))) * ((i_2_9818 as f64) * 0.16))), (21 - i_2_9818), 1, 1, &Arr::of(vec![255.0, 255.0, 255.0]), a_2_9816);
            i_2_9818 = i_2_9818 + 1;
        }
        if (self.g_ST_6276.r().pt_.get() > 0.0) {
            self.f_plume_968(&G_6991);
        }
    }

    fn f_pendant_969(&self, G_7021: &R<S10>) {
        let mut on_7022: f64 = f64::NAN;
        let mut x_7023: i64 = 0;
        let mut c_7024: Arr<f64> = <Arr<f64>>::u();
        let mut l_7025: Arr<f64> = <Arr<f64>>::u();
        on_7022 = G_7021.lt_.r().get(0);
        x_7023 = 91;
        c_7024 = self.f_A_962_0([232.0, 168.0, 80.0], x_7023, 10);
        l_7025 = self.f_A_962_0([252.0, 220.0, 132.0], x_7023, 10);
        self.f_vl_619_0(x_7023, 0, 5, &self.f_A_962_0([84.0, 96.0, 124.0], x_7023, 4), f64::NAN);
        self.f_hl_618_0((x_7023 - 1), 4, 3, &l_7025, f64::NAN);
        self.f_hl_618_0((x_7023 - 2), 5, 5, &c_7024, f64::NAN);
        self.f_hl_618_0((x_7023 - 3), 6, 7, &c_7024, f64::NAN);
        self.f_hl_618_0((x_7023 - 4), 7, 9, &c_7024, f64::NAN);
        self.f_hl_618_0((x_7023 - 4), 8, 9, &c_7024, f64::NAN);
        self.f_hl_618_0((x_7023 - 2), 5, 2, &l_7025, f64::NAN);
        self.f_hl_618_0((x_7023 - 3), 6, 2, &l_7025, f64::NAN);
        self.f_hl_618_0((x_7023 - 4), 7, 2, &l_7025, f64::NAN);
        self.f_hl_618_0((x_7023 - 4), 8, 2, &l_7025, f64::NAN);
        self.f_hl_618_0((x_7023 - 2), 9, 5, &self.f_mix_4(&self.f_A_962_0([255.0, 244.0, 220.0], x_7023, 10), &Arr::of(vec![255.0, 244.0, 192.0]), m::min(1.0, (on_7022 * 1.4))), f64::NAN);
        if (on_7022 > 0.03) {
            self.f_lite_904_0(x_7023, 12, 20, 13, (on_7022 * 0.28), 1, 0.75, 0.38);
        }
    }

    fn f_anon_984(&self, c_7067: &R<S7>, o_7068: &R<S0>) {
        let mut k_7069: R<S9> = <R<S9>>::u();
        let mut st_7070: R<S6> = <R<S6>>::u();
        let mut first_7071: bool = false;
        let mut G_7072: R<S10> = <R<S10>>::u();
        let mut page_7073: Sym = Sym(0);
        k_7069 = self.f_wk_88(&c_7067, &o_7068);
        st_7070 = c_7067.st_.r().cafepane2_.get();
        first_7071 = !st_7070.clone().some();
        if !self.g_Q_6293.get().some() {
            self.f_buildNoise_920();
            self.f_buildSquare_912();
            self.f_ferns_938();
            self.f_edges_943();
            self.f_trees_925();
        }
        if first_7071 {
            st_7070 = { let t0 = c_7067.st_.get(); let t1 = self.f_newState_971(); t0.cafepane2_.set(t1.clone()); t1 };;
        }
        self.g_ST_6276.set(st_7070.clone());;
        self.g_TT_6274.set(k_7069.t_.get());;
        self.g_DT_6275.set(k_7069.dt_.get());;
        page_7073 = { let t2 = ({ let t3: Sym = Sym(69); let t4: Sym = Sym(82); let t5: Sym = Sym(89); let t6: Sym = Sym(81); let t7: Sym = Sym(72); let t8: Sym = Sym(84); let t9: Sym = Sym(70); let t10: Sym = Sym(74); let t11: Sym = Sym(71); let t12: Sym = Sym(80); let t13: Sym = Sym(73); let t14: Sym = Sym(85); R::new(S22 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14)], x: Default::default() }) }).dg(o_7068.page_.get()); if t2.some() { t2 } else { (if k_7069.storm_.get() { Sym(85) } else { (if k_7069.snow_.get() { Sym(80) } else { (if k_7069.rain_.get() { Sym(84) } else { (if (o_7068.wind_.get() >= 19.0) { Sym(89) } else { (if k_7069.cloudy_.get() { Sym(81) } else { Sym(69) }) }) }) }) }) } };
        G_7072 = self.f_ease_978(page_7073, (if (o_7068.tod_.get() == Sym(139)) { 2 } else { (if (o_7068.tod_.get() == Sym(140)) { 1 } else { 0 }) }), first_7071);;
        if first_7071 {
            self.f_warmStart_980(&G_7072);
        }
        self.f_outside_981(&G_7072);
        G_7072.rum_.set((if (G_7072.tx_.get() > -40.0) { (0.03 * self.g_ST_6276.r().tr_.r().v_.get()) } else { 0.0 }));;
        self.f_mistStep_942(&G_7072);
        self.f_pane_945(&G_7072);
        if (G_7072.g_.r().get(9) > 0.02) {
            self.f_lash_950(&G_7072);
        }
        self.f_sheen_946(&G_7072);
        self.f_reflect_951(&G_7072);
        self.f_dew_947(&G_7072);
        self.f_hailHeap_948(&G_7072);
        self.f_pressed_949(&G_7072);
        self.f_beads_952(&G_7072);
        if ((G_7072.g_.r().get(12) > 0.02) || (G_7072.g_.r().get(4) > 0.02)) {
            self.f_slush_953(&G_7072);
        }
        if ((G_7072.g_.r().get(6) > 0.02) || (G_7072.g_.r().get(15) > 0.02)) {
            self.f_winter_954(&G_7072);
        }
        self.f_noClip_19();
        if !self.g_ROOM_6355.get().some() {
            self.g_ROOM_6355.set(self.f_capture_960(956));;
            self.g_OVER_6356.set(self.f_capture_960(958));;
        }
        self.f_toneBlit_961(&self.g_ROOM_6355.get(), &G_7072);
        self.f_tableLight_963(&G_7072);
        self.f_tramLight_965(&G_7072);
        self.f_props_966(&G_7072);
        self.f_works_967(&G_7072);
        self.f_pendant_969(&G_7072);
    }

    fn f___frame_986(&self, op_7075: f64, t_7076: f64, dt_7077: f64, tod_7078: Sym, wx_7079: Sym, wind_7080: f64, page_7081: Sym, haze_7082: f64, lights_7083: bool, k_7084: f64, tt_7085: f64, p_7086: f64) {
        let mut o_7087: R<S0> = <R<S0>>::u();
        if (op_7075 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), cafepane2_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7087 = R::new(S0 { tod_: Cell::new(tod_7078), wx_: Cell::new(wx_7079), wind_: Cell::new(wind_7080), haze_: Cell::new(haze_7082), lights_: Cell::new(lights_7083), future_: Cell::new(wx_7079), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7081) });
        self.g___c_308.t_.set(t_7076);;
        self.g___c_308.dt_.set(dt_7077);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_984(&self.g___c_308, &o_7087);
        self.f_noClip_19();
    }

    fn f_anon_972(&self) -> R<S19> {
        return R::new(S19 { on_: Cell::new(false), x_: Cell::new(1e-9), y_: Cell::new(1e-9), s_: Cell::new(0.0), a_: Cell::new(1e-9), z_: Cell::new(f64::NAN), b_: Cell::new(f64::NAN), h_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), r_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN) });
    }

    fn f_anon_973(&self, i_7031: f64) -> R<S19> {
        return { let t0: f64 = (4.0 + (self.f_hsh_900_0((i_7031 * 3.7)) * 93.0)); let t1: f64 = (self.f_hsh_900_0((i_7031 * 9.1)) * 40.0); let t2: f64 = self.f_hsh_900_0((i_7031 * 1.7)); let t3: f64 = 40.0; let t4: bool = false; let t5: f64 = 0.0; let t6: f64 = 0.0; R::new(S19 { on_: Cell::new(t4), x_: Cell::new(t0), y_: Cell::new(t1), s_: Cell::new(f64::NAN), a_: Cell::new(f64::NAN), z_: Cell::new(t2), b_: Cell::new(t3), h_: Cell::new(t5), sx_: Cell::new(t6), r_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN) }) };
    }

    fn f_anon_974(&self, i_7032: f64) -> R<S19> {
        return { let t0: f64 = ((self.f_hsh_900_0((i_7032 * 4.1)) * 114.0) - 6.0); let t1: f64 = (self.f_hsh_900_0((i_7032 * 8.3)) * 42.0); let t2: f64 = self.f_hsh_900_0((i_7032 * 2.3)); let t3: bool = false; R::new(S19 { on_: Cell::new(t3), x_: Cell::new(t0), y_: Cell::new(t1), s_: Cell::new(f64::NAN), a_: Cell::new(f64::NAN), z_: Cell::new(t2), b_: Cell::new(f64::NAN), h_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), r_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN) }) };
    }

    fn f_anon_975(&self, i_7033: f64) -> R<S19> {
        return { let t0: f64 = ((((4 + 2) as f64) + (self.f_hsh_900_0((i_7033 * 3.1)) * 88.0)) + 1e-9); let t1: f64 = ((((2 + 2) as f64) + (self.f_hsh_900_0((i_7033 * 5.3)) * 38.0)) + 1e-9); let t2: f64 = (0.5 + (self.f_hsh_900_0((i_7033 * 7.7)) * 1.4)); let t3: f64 = 1e-9; let t4: bool = false; let t5: f64 = ((self.f_hsh_900_0((i_7033 * 2.1)) * 3.0) + 1e-9); R::new(S19 { on_: Cell::new(t4), x_: Cell::new(t0), y_: Cell::new(t1), s_: Cell::new(f64::NAN), a_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN), b_: Cell::new(f64::NAN), h_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), r_: Cell::new(t2), v_: Cell::new(t3), w_: Cell::new(t5) }) };
    }

    fn f_anon_976(&self, i_7034: f64) -> R<S19> {
        return { let t0: f64 = (((4 + 3) as f64) + (((((i_7034 * 7.0) + 3.0) % 13.0) / 13.0) * 88.0)); let t1: f64 = (1e-9 + (self.f_hsh_900_0((i_7034 * 6.1)) * 40.0)); let t2: bool = false; let t3: f64 = ((self.f_hsh_900_0((i_7034 * 3.3)) * 4.0) + 1e-9); R::new(S19 { on_: Cell::new(t2), x_: Cell::new(t0), y_: Cell::new(t1), s_: Cell::new(f64::NAN), a_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN), b_: Cell::new(f64::NAN), h_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), r_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), w_: Cell::new(t3) }) };
    }

    fn call0(&self, f_: u16, a0_: f64) -> R<S19> {
        match f_ {
            972 => self.f_anon_972(),
            973 => self.f_anon_973(a0_),
            974 => self.f_anon_974(a0_),
            975 => self.f_anon_975(a0_),
            976 => self.f_anon_976(a0_),
            _ => undef_fn(f_),
        }
    }

    fn f_hl_618_3(&self, x_4104: i64, y_4105: i64, w_4106: f64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617((x_4104 as f64), (y_4105 as f64), w_4106, 1.0, &c_4107, a_4108);
    }

    fn f_ellipse_955_0(&self, cx_6902: i64, cy_6903: i64, rx_6904: i64, ry_6905: i64, c_6906: &Arr<f64>) {
        let mut y_6907: i64 = 0;
        let mut n_6908: i64 = 0;
        y_6907 = (-ry_6905);;
        'l1: while (y_6907 <= ry_6905) {
            n_6908 = i64f(m::round(((rx_6904 as f64) * m::sqrt(m::max(0.0, (1.0 - (((y_6907 * y_6907) as f64) / (((ry_6905 as f64) + 0.4) * ((ry_6905 as f64) + 0.4)))))))));;
            self.f_hl_618_0((cx_6902 - n_6908), (cy_6903 + y_6907), ((n_6908 * 2) + 1), &c_6906, f64::NAN);
            y_6907 = y_6907 + 1;
        }
    }

    fn f_machine_957(&self) {
        let mut i_6915: i64 = 0;
        let mut x_6916: i64 = 0;
        let mut y_6917: i64 = 0;
        let mut n_6918: f64 = f64::NAN;
        let mut i_2_9791: i64 = 0;
        let mut x_3_9793: i64 = 0;
        i_6915 = 0;;
        'l1: while (i_6915 < 3) {
            x_6916 = (105 + (i_6915 * 8));;
            self.f_hl_618_0((x_6916 + 1), 19, 4, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
            self.f_hl_618_0(x_6916, 20, 6, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
            self.f_hl_618_0(x_6916, 21, 6, &(if (i_6915 == 1) { Arr::of(vec![60.0, 164.0, 156.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }), f64::NAN);
            self.f_hl_618_0(x_6916, 22, 6, &Arr::of(vec![244.0, 236.0, 244.0]), f64::NAN);
            self.f_vl_619_0((x_6916 + 5), 20, 3, &Arr::of(vec![212.0, 200.0, 220.0]), f64::NAN);
            self.f_vl_619_0((x_6916 + 4), 19, 1, &Arr::of(vec![212.0, 200.0, 220.0]), f64::NAN);
            i_6915 = i_6915 + 1;
        }
        self.f_hl_618_0(103, 23, 25, &Arr::of(vec![252.0, 220.0, 132.0]), f64::NAN);
        self.f_hl_618_0(103, 24, 25, &Arr::of(vec![192.0, 124.0, 80.0]), f64::NAN);
        y_6917 = 0;;
        'l2: while (y_6917 < 13) {
            n_6918 = (Arr::<f64>::of(vec![3.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 3.0])).get(y_6917);;
            self.f_hl_618_1((100.0 + n_6918), (25 + y_6917), (28.0 - n_6918), &self.g_BR_6359.get(10.min(i64f(m::floor((((y_6917 * 11) as f64) / 13.0))))), f64::NAN);
            y_6917 = y_6917 + 1;
        }
        self.f_vl_619_0(103, 26, 11, &Arr::of(vec![192.0, 124.0, 80.0]), f64::NAN);
        self.f_vl_619_0(104, 26, 11, &Arr::of(vec![252.0, 220.0, 132.0]), f64::NAN);
        self.f_rect_617(107.0, 27.0, 7.0, 9.0, &Arr::of(vec![176.0, 108.0, 80.0]), f64::NAN);
        self.f_rect_617(106.0, 28.0, 9.0, 7.0, &Arr::of(vec![176.0, 108.0, 80.0]), f64::NAN);
        self.f_rect_617(107.0, 28.0, 7.0, 7.0, &Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN);
        self.f_px_616_5(107, 28, [240.0, 216.0, 176.0], f64::NAN);
        self.f_px_616_5(113, 28, [240.0, 216.0, 176.0], f64::NAN);
        self.f_px_616_5(107, 34, [240.0, 216.0, 176.0], f64::NAN);
        self.f_px_616_5(113, 34, [240.0, 216.0, 176.0], f64::NAN);
        self.f_px_616_5(112, 29, [240.0, 112.0, 96.0], f64::NAN);
        self.f_px_616_5(113, 30, [240.0, 112.0, 96.0], f64::NAN);
        self.f_px_616_5(113, 31, [240.0, 112.0, 96.0], f64::NAN);
        self.f_rect_617(103.0, 38.0, 25.0, 14.0, &Arr::of(vec![124.0, 132.0, 168.0]), f64::NAN);
        self.f_hl_618_0(103, 38, 25, &Arr::of(vec![92.0, 100.0, 144.0]), f64::NAN);
        i_2_9791 = 0;;
        'l3: while (i_2_9791 < 2) {
            x_3_9793 = (107 + (i_2_9791 * 12));;
            self.f_rect_617((x_3_9793 as f64), 38.0, 7.0, 3.0, &Arr::of(vec![240.0, 240.0, 252.0]), f64::NAN);
            self.f_vl_619_0((x_3_9793 + 6), 38, 3, &Arr::of(vec![168.0, 168.0, 200.0]), f64::NAN);
            self.f_rect_617(((x_3_9793 - 1) as f64), 41.0, 9.0, 2.0, &Arr::of(vec![208.0, 208.0, 228.0]), f64::NAN);
            self.f_hl_618_0((x_3_9793 - 1), 42, 9, &Arr::of(vec![156.0, 156.0, 192.0]), f64::NAN);
            self.f_rect_617(((x_3_9793 + 2) as f64), 43.0, 3.0, 2.0, &Arr::of(vec![92.0, 68.0, 112.0]), f64::NAN);
            self.f_hl_618_0((x_3_9793 + 1), 45, 5, &Arr::of(vec![92.0, 68.0, 112.0]), f64::NAN);
            self.f_rect_617(((x_3_9793 + 2) as f64), 43.0, 1.0, 3.0, &Arr::of(vec![128.0, 100.0, 152.0]), f64::NAN);
            i_2_9791 = i_2_9791 + 1;
        }
        self.f_rect_617(108.0, 48.0, 5.0, 4.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        self.f_hl_618_0(108, 48, 5, &Arr::of(vec![224.0, 212.0, 228.0]), f64::NAN);
        self.f_vl_619_0(113, 49, 2, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        self.f_vl_619_0(112, 49, 3, &Arr::of(vec![212.0, 200.0, 220.0]), f64::NAN);
        self.f_hl_618_0(101, 52, 27, &Arr::of(vec![240.0, 240.0, 252.0]), f64::NAN);
        self.f_hl_618_0(101, 53, 27, &Arr::of(vec![168.0, 168.0, 200.0]), f64::NAN);
        self.f_rect_617(101.0, 54.0, 27.0, 2.0, &Arr::of(vec![232.0, 168.0, 80.0]), f64::NAN);
        self.f_hl_618_0(101, 54, 27, &Arr::of(vec![252.0, 220.0, 132.0]), f64::NAN);
        self.f_hl_618_0(102, 56, 26, &Arr::of(vec![160.0, 96.0, 80.0]), f64::NAN);
        self.f_vl_619_0(100, 38, 9, &Arr::of(vec![232.0, 232.0, 248.0]), f64::NAN);
        self.f_vl_619_0(101, 38, 8, &Arr::of(vec![168.0, 168.0, 200.0]), f64::NAN);
        self.f_px_616_5(100, 47, [168.0, 168.0, 200.0], f64::NAN);
        self.f_rect_617(99.0, 40.0, 3.0, 3.0, &Arr::of(vec![92.0, 68.0, 112.0]), f64::NAN);
        self.f_rect_617(101.0, 22.0, 2.0, 4.0, &Arr::of(vec![208.0, 140.0, 76.0]), f64::NAN);
        self.f_hl_618_0(100, 22, 3, &Arr::of(vec![252.0, 220.0, 132.0]), f64::NAN);
    }

    fn f_paintRoom_956(&self) {
        let mut x_6909: i64 = 0;
        let mut y_6910: i64 = 0;
        let mut n_6911: f64 = f64::NAN;
        let mut w_6912: Arr<f64> = <Arr<f64>>::u();
        let mut l_6913: Arr<f64> = <Arr<f64>>::u();
        let mut d_6914: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9787: i64 = 0;
        let mut y_3_9788: i64 = 0;
        w_6912 = Arr::of(vec![76.0, 156.0, 164.0]);
        l_6913 = Arr::of(vec![120.0, 192.0, 188.0]);
        d_6914 = Arr::of(vec![56.0, 128.0, 144.0]);
        self.f_rect_617(97.0, 0.0, 31.0, 64.0, &w_6912, f64::NAN);
        self.f_rect_617(0.0, 0.0, 97.0, 2.0, &w_6912, f64::NAN);
        self.f_rect_617(0.0, 0.0, 4.0, 64.0, &w_6912, f64::NAN);
        self.f_rect_617(0.0, 48.0, 97.0, 16.0, &w_6912, f64::NAN);
        self.f_hl_618_0(0, 0, (97 + 1), &l_6913, f64::NAN);
        self.f_vl_619_0((4 - 1), 2, 46, &d_6914, f64::NAN);
        self.f_hl_618_0(4, (2 - 1), (97 - 4), &d_6914, f64::NAN);
        self.f_vl_619_0(97, (2 - 1), 48, &l_6913, f64::NAN);
        self.f_vl_619_0((97 + 1), (2 - 1), 48, &w_6912, f64::NAN);
        self.f_vl_619_0((97 + 2), 0, 50, &d_6914, f64::NAN);
        y_6910 = 0;;
        'l1: while (y_6910 < 5) {
            n_6911 = vg(&([5.0, 3.0, 2.0, 1.0, 1.0]), y_6910);;
            self.f_hl_618_3(4, (2 + y_6910), n_6911, &w_6912, f64::NAN);
            self.f_hl_618_1((97.0 - n_6911), (2 + y_6910), n_6911, &w_6912, f64::NAN);
            self.f_px_616_3((4.0 + n_6911), (2 + y_6910), &d_6914, f64::NAN);
            self.f_px_616_3(((97.0 - n_6911) - 1.0), (2 + y_6910), &d_6914, f64::NAN);
            y_6910 = y_6910 + 1;
        }
        self.f_hl_618_0(0, 48, (97 + 2), &Arr::of(vec![156.0, 220.0, 200.0]), f64::NAN);
        self.f_hl_618_0(0, (48 + 1), (97 + 2), &l_6913, f64::NAN);
        self.f_hl_618_0(0, (48 + 2), (97 + 2), &d_6914, f64::NAN);
        self.f_rect_617(100.0, 12.0, 28.0, 45.0, &Arr::of(vec![244.0, 220.0, 208.0]), f64::NAN);
        self.f_hl_618_0(100, 11, 28, &Arr::of(vec![156.0, 220.0, 200.0]), f64::NAN);
        self.f_hl_618_0(100, 12, 28, &Arr::of(vec![228.0, 188.0, 180.0]), f64::NAN);
        y_2_9787 = 17;;
        'l2: while (y_2_9787 < 57) {
            self.f_hl_618_0(100, y_2_9787, 28, &Arr::of(vec![232.0, 200.0, 192.0]), f64::NAN);
            y_2_9787 = (y_2_9787 + 5);;
        }
        y_3_9788 = 13;;
        'l3: while (y_3_9788 < 57) {
            x_6909 = (100 + (if ((y_3_9788 % 10) == 3) { 3 } else { 7 }));;
            'l4: while (x_6909 < 128) {
                self.f_vl_619_0(x_6909, y_3_9788, 4, &Arr::of(vec![232.0, 200.0, 192.0]), f64::NAN);
                x_6909 = (x_6909 + 8);;
            }
            y_3_9788 = (y_3_9788 + 5);;
        }
        self.f_rect_617(98.0, 57.0, 30.0, 2.0, &Arr::of(vec![252.0, 244.0, 240.0]), f64::NAN);
        self.f_hl_618_0(98, 59, 30, &Arr::of(vec![200.0, 180.0, 188.0]), f64::NAN);
        self.f_rect_617(98.0, 60.0, 30.0, 4.0, &Arr::of(vec![72.0, 148.0, 156.0]), f64::NAN);
        self.f_hl_618_0(98, 60, 30, &Arr::of(vec![56.0, 116.0, 124.0]), f64::NAN);
        self.f_ellipse_955_0(46, 66, 52, 17, &Arr::of(vec![200.0, 148.0, 88.0]));
        self.f_ellipse_955_0(46, 65, 52, 16, &Arr::of(vec![244.0, 236.0, 236.0]));
        self.f_ellipse_955_0(46, 66, 50, 15, &Arr::of(vec![208.0, 200.0, 212.0]));
        self.f_line_624(6, 60, 26.0, 57, &Arr::of(vec![184.0, 172.0, 192.0]), f64::NAN);
        self.f_line_624(26, 57, 38.0, 60, &Arr::of(vec![184.0, 172.0, 192.0]), f64::NAN);
        self.f_line_624(56, 63, 74.0, 56, &Arr::of(vec![184.0, 172.0, 192.0]), f64::NAN);
        self.f_line_624(74, 56, 84.0, 57, &Arr::of(vec![188.0, 176.0, 196.0]), f64::NAN);
        self.f_line_624(62, 61, 70.0, 62, &Arr::of(vec![188.0, 176.0, 196.0]), f64::NAN);
        self.f_machine_957();
    }

    fn f_paintProps_958(&self) {
        let mut y_6919: i64 = 0;
        let mut i_6920: f64 = f64::NAN;
        self.f_ellipse_955_0(44, 55, 12, 2, &Arr::of(vec![200.0, 188.0, 200.0]));
        self.f_ellipse_955_0(44, 54, 12, 2, &Arr::of(vec![255.0, 255.0, 255.0]));
        self.f_ellipse_955_0(44, 54, 8, 1, &Arr::of(vec![220.0, 212.0, 224.0]));
        y_6919 = 0;;
        'l1: while (y_6919 < 10) {
            i_6920 = (Arr::<f64>::of(vec![8.0, 8.0, 8.0, 8.0, 8.0, 7.0, 7.0, 6.0, 5.0, 4.0])).get(y_6919);;
            self.f_hl_618_1((44.0 - i_6920), (44 + y_6919), ((i_6920 * 2.0) + 1.0), &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
            self.f_hl_618_2(((44.0 + i_6920) - 3.0), (44 + y_6919), 4, &Arr::of(vec![220.0, 212.0, 228.0]), f64::NAN);
            self.f_hl_618_2((44.0 - i_6920), (44 + y_6919), 2, &Arr::of(vec![240.0, 236.0, 244.0]), f64::NAN);
            if ((y_6919 == 3) || (y_6919 == 4)) {
                self.f_hl_618_1((44.0 - i_6920), (44 + y_6919), ((i_6920 * 2.0) + 1.0), &Arr::of(vec![60.0, 164.0, 156.0]), f64::NAN);
                self.f_hl_618_2(((44.0 + i_6920) - 3.0), (44 + y_6919), 4, &Arr::of(vec![48.0, 132.0, 144.0]), f64::NAN);
            }
            y_6919 = y_6919 + 1;
        }
        self.f_ellipse_955_0(44, 43, 8, 1, &Arr::of(vec![255.0, 255.0, 255.0]));
        self.f_hl_618_0((44 - 6), 43, 13, &Arr::of(vec![152.0, 76.0, 76.0]), f64::NAN);
        self.f_hl_618_0((44 - 5), 42, 11, &Arr::of(vec![240.0, 236.0, 244.0]), f64::NAN);
        self.f_hl_618_0((44 - 5), 43, 5, &Arr::of(vec![196.0, 120.0, 88.0]), f64::NAN);
        self.f_hl_618_0((44 + 8), 45, 4, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        self.f_vl_619_0((44 + 12), 46, 3, &Arr::of(vec![232.0, 224.0, 236.0]), f64::NAN);
        self.f_hl_618_0((44 + 8), 49, 4, &Arr::of(vec![220.0, 212.0, 228.0]), f64::NAN);
        self.f_vl_619_0((44 + 11), 46, 1, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        self.f_hl_618_0(((44 + 14) - 4), 53, 1, &Arr::of(vec![220.0, 212.0, 228.0]), f64::NAN);
        self.f_ellipse_955_0(19, 55, 12, 2, &Arr::of(vec![208.0, 164.0, 96.0]));
        self.f_ellipse_955_0(19, 54, 12, 2, &Arr::of(vec![255.0, 244.0, 236.0]));
        self.f_hl_618_0((19 - 6), 54, 13, &Arr::of(vec![220.0, 204.0, 204.0]), f64::NAN);
        self.f_rect_617(((19 - 5) as f64), 45.0, 11.0, 9.0, &Arr::of(vec![252.0, 216.0, 136.0]), f64::NAN);
        self.f_hl_618_0((19 - 5), 47, 11, &Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN);
        self.f_hl_618_0((19 - 5), 50, 11, &Arr::of(vec![240.0, 128.0, 152.0]), f64::NAN);
        self.f_hl_618_0((19 - 5), 51, 11, &Arr::of(vec![255.0, 250.0, 240.0]), f64::NAN);
        self.f_rect_617(((19 - 5) as f64), 43.0, 11.0, 2.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        self.f_hl_618_0((19 - 4), 42, 9, &Arr::of(vec![255.0, 244.0, 244.0]), f64::NAN);
        self.f_vl_619_0((19 + 5), 43, 11, &Arr::of(vec![232.0, 200.0, 144.0]), f64::NAN);
        self.f_vl_619_0((19 - 5), 45, 2, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        self.f_px_616_5((19 - 2), 45, [255.0, 255.0, 255.0], f64::NAN);
        self.f_px_616_5((19 + 2), 45, [255.0, 255.0, 255.0], f64::NAN);
        self.f_rect_617(((19 - 1) as f64), 39.0, 4.0, 3.0, &Arr::of(vec![240.0, 80.0, 96.0]), f64::NAN);
        self.f_rect_617(19.0, 41.0, 2.0, 1.0, &Arr::of(vec![240.0, 80.0, 96.0]), f64::NAN);
        self.f_px_616_5((19 - 1), 39, [252.0, 140.0, 136.0], f64::NAN);
        self.f_hl_618_0((19 - 1), 38, 4, &Arr::of(vec![108.0, 188.0, 116.0]), f64::NAN);
    }

    fn call1(&self, f_: u16) {
        match f_ {
            956 => { self.f_paintRoom_956(); },
            958 => { self.f_paintProps_958(); },
            _ => undef_fn(f_),
        }
    }
}
