// Converted from the JS world "orrery" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("orrery.bin");
static BLOBS: [&[u8]; 18] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/e9c4bc7445.bin"), include_bytes!("blobs/be90b0021d.bin"), include_bytes!("blobs/f756879cab.bin"), include_bytes!("blobs/44642e905c.bin"), include_bytes!("blobs/e4e4dd7e0f.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    orrery_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), orrery_: Ld::ld(r) } } }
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
    w_: JC<Ta<f64>>,
    h_: JC<Ta<f64>>,
    t_: Cell<f64>,
    ph_: Cell<f64>,
    tk_: Cell<f64>,
    gv_: Cell<f64>,
    gu_: Cell<f64>,
    cx_: Cell<f64>,
    rr_: Cell<f64>,
    sf_: Cell<f64>,
    wi_: Cell<f64>,
    ca_: Cell<f64>,
    sn_: Cell<f64>,
    hh_: Cell<f64>,
    fr_: Cell<f64>,
    wl_: Cell<f64>,
    sl_: Cell<f64>,
    fg_: Cell<f64>,
    fl_: Cell<f64>,
    fq_: Cell<f64>,
    fn__: Cell<f64>,
    ft_: Cell<f64>,
    pc_: Cell<f64>,
    sh_: JC<Arr<R<S14>>>,
    ba_: JC<Arr<R<S15>>>,
    dr_: JC<Arr<R<S16>>>,
    P_: JC<Arr<R<S17>>>,
    last_: Cell<f64>,
    sfr_: JC<R<S18>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { w_: Ld::ld(r), h_: Ld::ld(r), t_: Ld::ld(r), ph_: Ld::ld(r), tk_: Ld::ld(r), gv_: Ld::ld(r), gu_: Ld::ld(r), cx_: Ld::ld(r), rr_: Ld::ld(r), sf_: Ld::ld(r), wi_: Ld::ld(r), ca_: Ld::ld(r), sn_: Ld::ld(r), hh_: Ld::ld(r), fr_: Ld::ld(r), wl_: Ld::ld(r), sl_: Ld::ld(r), fg_: Ld::ld(r), fl_: Ld::ld(r), fq_: Ld::ld(r), fn__: Ld::ld(r), ft_: Ld::ld(r), pc_: Ld::ld(r), sh_: Ld::ld(r), ba_: Ld::ld(r), dr_: Ld::ld(r), P_: Ld::ld(r), last_: Ld::ld(r), sfr_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S25>>,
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
    S_: JC<R<S6>>,
    w_: JC<Ta<f64>>,
    h_: JC<Ta<f64>>,
    W0_: JC<Arr<f64>>,
    W1_: JC<Arr<f64>>,
    T0_: JC<Arr<f64>>,
    T1_: JC<Arr<f64>>,
    A_: JC<Arr<f64>>,
    B_: JC<Arr<f64>>,
    s0_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    s2_: JC<Arr<f64>>,
    lp_: Cell<f64>,
    bm_: Cell<f64>,
    st_: Cell<f64>,
    dy_: Cell<f64>,
    du_: Cell<f64>,
    ni_: Cell<f64>,
    dk_: Cell<f64>,
    pl_: Cell<f64>,
    f_: Cell<f64>,
    chi_: Cell<f64>,
    pr_: JC<R<S22>>,
    wet_: Cell<f64>,
    hz_: Cell<f64>,
    lc_: Cell<[f64; 3]>,
    hc_: JC<Arr<f64>>,
    cold_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { S_: Ld::ld(r), w_: Ld::ld(r), h_: Ld::ld(r), W0_: Ld::ld(r), W1_: Ld::ld(r), T0_: Ld::ld(r), T1_: Ld::ld(r), A_: Ld::ld(r), B_: Ld::ld(r), s0_: Ld::ld(r), s1_: Ld::ld(r), s2_: Ld::ld(r), lp_: Ld::ld(r), bm_: Ld::ld(r), st_: Ld::ld(r), dy_: Ld::ld(r), du_: Ld::ld(r), ni_: Ld::ld(r), dk_: Ld::ld(r), pl_: Ld::ld(r), f_: Ld::ld(r), chi_: Ld::ld(r), pr_: Ld::ld(r), wet_: Ld::ld(r), hz_: Ld::ld(r), lc_: Ld::ld(r), hc_: Ld::ld(r), cold_: Ld::ld(r) } } }
pub struct S10 {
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
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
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
static K_S12: [Sym; 3] = [Sym(172), Sym(136), Sym(135)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 172 => Some(0), 136 => Some(1), 135 => Some(2), _ => None } }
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
    u_: Cell<f64>,
    k_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { u_: Ld::ld(r), k_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S15 {
    u_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { u_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S16 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    q_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), q_: Ld::ld(r) } } }
pub struct S17 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    p_: Cell<f64>,
    r_: Cell<f64>,
    X_: Cell<f64>,
    th_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), p_: Ld::ld(r), r_: Ld::ld(r), X_: Ld::ld(r), th_: Ld::ld(r) } } }
pub struct S18 {
    m_: JC<R<S20>>,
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
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S19 {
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
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S20 {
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
    en_: JC<Arr<R<S21>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S21 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S22 {
    r_: Cell<f64>,
    d_: Cell<f64>,
    h_: Cell<f64>,
    l_: Cell<f64>,
    s_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { r_: Ld::ld(r), d_: Ld::ld(r), h_: Ld::ld(r), l_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S23 {
    d_: JC<Arr<f64>>,
    m_: JC<Arr<f64>>,
    l_: JC<Arr<f64>>,
    h_: JC<Arr<f64>>,
    w_: Cell<[f64; 3]>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d_: Ld::ld(r), m_: Ld::ld(r), l_: Ld::ld(r), h_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S24 {
    R_: Cell<f64>,
    n_: Cell<f64>,
    sp_: Cell<f64>,
    hub_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    a_: JC<Ta<f32>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { R_: Ld::ld(r), n_: Ld::ld(r), sp_: Ld::ld(r), hub_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S25 {
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S12>,
    g_SKY_KEYS_85: Arr<R<S13>>,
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
    g_WAL_5979: Arr<Arr<Arr<[f64; 3]>>>,
    g_TBL_5980: Arr<Arr<Arr<[f64; 3]>>>,
    g_LGT_5981: Arr<Arr<Arr<[f64; 3]>>>,
    g_SKY_5982: Arr<Arr<Arr<[f64; 3]>>>,
    g_LMP_5983: Arr<Arr<f64>>,
    g_BMI_5984: Arr<Arr<f64>>,
    g_PACE_5985: Arr<f64>,
    g_STR_5986: Arr<f64>,
    g_REG_5991: Ta<u8>,
    g_LM_5992: Ta<f32>,
    g_TLM_5993: Ta<f32>,
    g_DPM_5994: Ta<f32>,
    g_SNL_5995: Ta<f32>,
    g_CHA_5996: Ta<f32>,
    g_FRO_5997: Ta<f32>,
    g_SPK_5998: Ta<f32>,
    g_ANG_5999: Ta<f32>,
    g_DST_6000: Ta<f32>,
    g_STK_6001: Ta<f32>,
    g_HILL_6002: Ta<u8>,
    g_HIL2_6003: Ta<u8>,
    g_LB_6004: Ta<f32>,
    g_SHL_6005: Ta<f32>,
    g_SHW_6006: Ta<f32>,
    g_CON_6007: Arr<Arr<[f64; 2]>>,
    g_BR_6015: R<S23>,
    g_G_6017: Arr<R<S24>>,
    g_PLA_6019: Arr<[f64; 4]>,
    g_ENA_6022: Arr<Arr<Arr<f64>>>,
    g_COM_6023: Ta<f32>,
    g_TREE_6024: Ta<i16>,
    g_PCL_6026: Arr<Ta<i16>>,
    g_CTO_6027: Arr<Arr<Arr<Arr<f64>>>>,
    g_AX_6037: Cell<f64>,
    g_AY_6038: Cell<f64>,
    g_AP_6039: Cell<f64>,
    g_K_2c9ca4_6043: [f64; 3],
    g_K_38489c_6044: [f64; 3],
    g_K_3c78c0_6045: [f64; 3],
    g_K_3c7c84_6046: Arr<f64>,
    g_K_4860b8_6047: [f64; 3],
    g_K_48a890_6048: [f64; 3],
    g_K_48c0bc_6049: [f64; 3],
    g_K_4c4870_6050: Arr<f64>,
    g_K_58a0f0_6051: Arr<f64>,
    g_K_58bc84_6052: Arr<f64>,
    g_K_5c80b8_6053: Arr<f64>,
    g_K_6c9468_6054: Arr<f64>,
    g_K_70a8e8_6055: [f64; 3],
    g_K_7c6078_6056: Arr<f64>,
    g_K_84e0d0_6057: [f64; 3],
    g_K_88dcc0_6058: [f64; 3],
    g_K_8c98d8_6059: [f64; 3],
    g_K_8ca4e8_6060: [f64; 3],
    g_K_8cc4d8_6061: Arr<f64>,
    g_K_90d8ff_6062: Arr<f64>,
    g_K_a8a0cc_6063: [f64; 3],
    g_K_b8ccff_6064: [f64; 3],
    g_K_c8b4dc_6065: [f64; 3],
    g_K_d0c4e0_6066: [f64; 3],
    g_K_d88c98_6067: Arr<f64>,
    g_K_e05c70_6068: [f64; 3],
    g_K_e87868_6069: Arr<f64>,
    g_K_e8fcff_6070: Arr<f64>,
    g_K_f06070_6071: Arr<f64>,
    g_K_f06858_6072: [f64; 3],
    g_K_f4dcd0_6073: Arr<f64>,
    g_K_f6fafc_6074: Arr<f64>,
    g_K_ff7080_6075: Arr<f64>,
    g_K_ff94a0_6076: [f64; 3],
    g_K_ffa040_6077: [f64; 3],
    g_K_ffd850_6078: [f64; 3],
    g_K_fff0d8_6079: Arr<f64>,
    g_K_fff2f4_6080: [f64; 3],
    g_K_fff8ec_6081: Arr<f64>,
    g_K_fffaf0_6082: [f64; 3],
    g_K_ffffff_6083: Arr<f64>,
    g_c1x_6087: JC<Arr<f64>>,
    g_QUI_6096: Ta<i16>,
    g_hx8_6098: Arr<f64>,
    g_PAN_6100: Arr<f64>,
    g_PAN2_6101: Arr<f64>,
    g_PAN3_6102: Arr<f64>,
    g_GOLD_6104: Arr<Arr<f64>>,
    g_COP_6105: Arr<Arr<f64>>,
    g_SIL_6106: Arr<Arr<f64>>,
    g_KNOB_6111: Arr<f64>,
    g_RAY_6118: Ta<i8>,
    g_MOC_6121: Arr<f64>,
    g_WH3_6122: Arr<f64>,
    g_RN0_6123: [f64; 3],
    g_RN1_6124: [f64; 3],
    g_CON2_6128: Ta<f32>,
}
impl Core for W {
    const ID: &'static str = "orrery";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___c_310: Ld::ld(r), g_DATA_3700: Ld::ld(r), g_MAPS_3705: Ld::ld(r), g_NZ_3706: Ld::ld(r), g_C64_3707: Ld::ld(r), g_RAMP_3709: Ld::ld(r), g_GAP_3710: Ld::ld(r), g_BLT_3711: Ld::ld(r), g_PUL_3712: Ld::ld(r), g_PG_5947: Ld::ld(r), g_WAL_5979: Ld::ld(r), g_TBL_5980: Ld::ld(r), g_LGT_5981: Ld::ld(r), g_SKY_5982: Ld::ld(r), g_LMP_5983: Ld::ld(r), g_BMI_5984: Ld::ld(r), g_PACE_5985: Ld::ld(r), g_STR_5986: Ld::ld(r), g_REG_5991: Ld::ld(r), g_LM_5992: Ld::ld(r), g_TLM_5993: Ld::ld(r), g_DPM_5994: Ld::ld(r), g_SNL_5995: Ld::ld(r), g_CHA_5996: Ld::ld(r), g_FRO_5997: Ld::ld(r), g_SPK_5998: Ld::ld(r), g_ANG_5999: Ld::ld(r), g_DST_6000: Ld::ld(r), g_STK_6001: Ld::ld(r), g_HILL_6002: Ld::ld(r), g_HIL2_6003: Ld::ld(r), g_LB_6004: Ld::ld(r), g_SHL_6005: Ld::ld(r), g_SHW_6006: Ld::ld(r), g_CON_6007: Ld::ld(r), g_BR_6015: Ld::ld(r), g_G_6017: Ld::ld(r), g_PLA_6019: Ld::ld(r), g_ENA_6022: Ld::ld(r), g_COM_6023: Ld::ld(r), g_TREE_6024: Ld::ld(r), g_PCL_6026: Ld::ld(r), g_CTO_6027: Ld::ld(r), g_AX_6037: Ld::ld(r), g_AY_6038: Ld::ld(r), g_AP_6039: Ld::ld(r), g_K_2c9ca4_6043: Ld::ld(r), g_K_38489c_6044: Ld::ld(r), g_K_3c78c0_6045: Ld::ld(r), g_K_3c7c84_6046: Ld::ld(r), g_K_4860b8_6047: Ld::ld(r), g_K_48a890_6048: Ld::ld(r), g_K_48c0bc_6049: Ld::ld(r), g_K_4c4870_6050: Ld::ld(r), g_K_58a0f0_6051: Ld::ld(r), g_K_58bc84_6052: Ld::ld(r), g_K_5c80b8_6053: Ld::ld(r), g_K_6c9468_6054: Ld::ld(r), g_K_70a8e8_6055: Ld::ld(r), g_K_7c6078_6056: Ld::ld(r), g_K_84e0d0_6057: Ld::ld(r), g_K_88dcc0_6058: Ld::ld(r), g_K_8c98d8_6059: Ld::ld(r), g_K_8ca4e8_6060: Ld::ld(r), g_K_8cc4d8_6061: Ld::ld(r), g_K_90d8ff_6062: Ld::ld(r), g_K_a8a0cc_6063: Ld::ld(r), g_K_b8ccff_6064: Ld::ld(r), g_K_c8b4dc_6065: Ld::ld(r), g_K_d0c4e0_6066: Ld::ld(r), g_K_d88c98_6067: Ld::ld(r), g_K_e05c70_6068: Ld::ld(r), g_K_e87868_6069: Ld::ld(r), g_K_e8fcff_6070: Ld::ld(r), g_K_f06070_6071: Ld::ld(r), g_K_f06858_6072: Ld::ld(r), g_K_f4dcd0_6073: Ld::ld(r), g_K_f6fafc_6074: Ld::ld(r), g_K_ff7080_6075: Ld::ld(r), g_K_ff94a0_6076: Ld::ld(r), g_K_ffa040_6077: Ld::ld(r), g_K_ffd850_6078: Ld::ld(r), g_K_fff0d8_6079: Ld::ld(r), g_K_fff2f4_6080: Ld::ld(r), g_K_fff8ec_6081: Ld::ld(r), g_K_fffaf0_6082: Ld::ld(r), g_K_ffffff_6083: Ld::ld(r), g_c1x_6087: Ld::ld(r), g_QUI_6096: Ld::ld(r), g_hx8_6098: Ld::ld(r), g_PAN_6100: Ld::ld(r), g_PAN2_6101: Ld::ld(r), g_PAN3_6102: Ld::ld(r), g_GOLD_6104: Ld::ld(r), g_COP_6105: Ld::ld(r), g_SIL_6106: Ld::ld(r), g_KNOB_6111: Ld::ld(r), g_RAY_6118: Ld::ld(r), g_MOC_6121: Ld::ld(r), g_WH3_6122: Ld::ld(r), g_RN0_6123: Ld::ld(r), g_RN1_6124: Ld::ld(r), g_CON2_6128: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_948(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_947(&self) {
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
        let mut k_2_8006: i64 = 0;
        let mut k_3_8007: i64 = 0;
        let mut k_4_8008: i64 = 0;
        let mut i_2_8009: i64 = 0;
        let mut i_3_8010: i64 = 0;
        let mut i_4_8011: i64 = 0;
        let mut p_2_8016: i64 = 0;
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
        i_2_8009 = 0;;
        'l2: while (i_2_8009 < self.st.len(s_3751)) {
            v_3757 = (i32i(i32i(i32i(v_3757) << (6 & 31))) | i32f(L_3752.get((self.st.char_at(s_3751, (i_2_8009 as f64)).0 as f64))));;
            k_3758 = (k_3758 + 6);;
            if (k_3758 >= 8) {
                k_3758 = (k_3758 - 8);;
                let _ = B_3756.push(((i32i((i32i(v_3757) >> (k_3758 & 31))) & i32i(255)) as f64));
                v_3757 = (i32i(v_3757) & i32i((i32i(i32i(1) << (k_3758 & 31)) - 1)));;
            }
            i_2_8009 = i_2_8009 + 1;
        }
        i_3_8010 = 0;;
        'l3: while (i_3_8010 < 4) {
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8010 = i_3_8010 + 1;
        }
        y_3755 = 0;;
        'l4: while (y_3755 < 40) {
            x_3754 = 0;;
            'l5: while (x_3754 < 148) {
                'c5: {
                    i_4_8011 = ((y_3755 * 148) + x_3754);;
                    l_3766 = (if (x_3754 != 0) { (i_4_8011 - 1) } else { (-1) });;
                    u_3767 = (if (y_3755 != 0) { (i_4_8011 - 148) } else { (-1) });;
                    a_3769 = { let t1 = i_4_8011; let t2 = self.f_sym_594((((((if (l_3766 < 0) { 0 } else { A_3763.geti(l_3766) }) * 16) + ((if (u_3767 < 0) { 0 } else { A_3763.geti(u_3767) }) * 4)) + (if ((u_3767 < 0) || (x_3754 == (148 - 1))) { 0 } else { A_3763.geti((u_3767 + 1)) })) * 4), 2, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); A_3763.seti(t1, t2); t2 };;
                    if !(a_3769 != 0) {
                        if (l_3766 >= 0) {
                            H_3764.seti(i_4_8011, H_3764.geti(l_3766));;
                            U_3765.seti(i_4_8011, U_3765.geti(l_3766));;
                        }
                        break 'c5;
                    }
                    p_3768 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { H_3764.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { H_3764.geti(l_3766) } else { (i32i(((H_3764.geti(l_3766) + H_3764.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    k_2_8006 = (if ((l_3766 < 0) || (u_3767 < 0)) { 0 } else { 3.min((H_3764.geti(l_3766) - H_3764.geti(u_3767)).abs()) });;
                    { let t3 = i_4_8011; let t4 = self.f_sym_594((1024 + (((p_3768 * 4) + k_2_8006) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); H_3764.seti(t3, t4); };
                    k_3_8007 = (H_3764.geti(i_4_8011) - p_3768);;
                    k_4_8008 = (if (k_3_8007 < (-1)) { 0 } else { (if (k_3_8007 < 0) { 1 } else { (if (k_3_8007 == 0) { 2 } else { (if (k_3_8007 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8016 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { U_3765.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { U_3765.geti(l_3766) } else { (i32i(((U_3765.geti(l_3766) + U_3765.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8011; let t6 = self.f_sym_594((4096 + (((p_2_8016 * 5) + k_4_8008) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); U_3765.seti(t5, t6); };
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
        let mut c_2_6860: [f64; 3] = <[f64; 3]>::u();
        c_2_6860 = self.f_C_1(c_342);;
        r_343 = self.f_lin_9(c_2_6860[0]);
        g_344 = self.f_lin_9(c_2_6860[1]);
        b_345 = self.f_lin_9(c_2_6860[2]);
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
        let mut l_2_6861: f64 = f64::NAN;
        let mut m_2_6862: f64 = f64::NAN;
        let mut s_2_6863: f64 = f64::NAN;
        l_350 = ((L_349[0] + (0.3963377774 * L_349[1])) + (0.2158037573 * L_349[2]));
        m_351 = ((L_349[0] - (0.1055613458 * L_349[1])) - (0.0638541728 * L_349[2]));
        s_352 = ((L_349[0] - (0.0894841775 * L_349[1])) - (1.291485548 * L_349[2]));
        l_2_6861 = ((l_350 * l_350) * l_350);;
        m_2_6862 = ((m_351 * m_351) * m_351);;
        s_2_6863 = ((s_352 * s_352) * s_352);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6861) - (3.3077115913 * m_2_6862)) + (0.2309699292 * s_2_6863))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6861) + (2.6097574011 * m_2_6862)) - (0.3413193965 * s_2_6863))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6861) - (0.7034186147 * m_2_6862)) + (1.707614701 * s_2_6863))) as f64)];
    }

    fn f_mixLab_14(&self, a_354: [f64; 3], b_355: [f64; 3], t_356: f64) -> [f64; 3] {
        let mut A_357: [f64; 3] = <[f64; 3]>::u();
        let mut B_358: [f64; 3] = <[f64; 3]>::u();
        A_357 = self.f_labOf_13(a_354);
        B_358 = self.f_labOf_13(b_355);
        return self.f_fromLab_12([(A_357[0] + ((B_358[0] - A_357[0]) * t_356)), (A_357[1] + ((B_358[1] - A_357[1]) * t_356)), (A_357[2] + ((B_358[2] - A_357[2]) * t_356))]);
    }

    fn f_skyAt_75(&self, el_718: f64) -> Arr<[f64; 3]> {
        let mut k_719: Arr<R<S13>> = <Arr<R<S13>>>::u();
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

    fn f_wk_88(&self, c_816: &R<S7>, o_817: &R<S0>) -> R<S10> {
        let mut s_818: R<S5> = <R<S5>>::u();
        let mut T_819: R<S11> = <R<S11>>::u();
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
        return { let t17: f64 = t_821; let t18: f64 = dt_820; let t19: R<S5> = s_818.clone(); let t20: f64 = el_825; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_825); let t22: f64 = self.f_clamp_2_0(((el_825 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_818.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_818.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_825 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_825) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_825 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_818.wind_.get(); let t29: f64 = wf_824; let t30: f64 = s_818.dr_.get(); let t31: f64 = s_818.sw_.get(); let t32: f64 = s_818.fl_.get(); let t33: Sym = o_817.wx_.get(); let t34: bool = ((o_817.wx_.get() == Sym(132)) || storm_822); let t35: bool = (o_817.wx_.get() == Sym(131)); let t36: bool = storm_822; let t37: bool = (o_817.wx_.get() != Sym(133)); let t38: bool = o_817.lights_.get(); let t39: f64 = o_817.haze_.get(); let t40: Sym = o_817.future_.get(); let t41: f64 = s_818.sa_.get(); R::new(S10 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_opn_899(&self, n_6274: i64) -> f64 {
        return (if (n_6274 == 2) { 1.0 } else { (if (n_6274 == 11) { 0.85 } else { (if (n_6274 == 7) { 0.55 } else { (if (n_6274 == 4) { 0.6 } else { 0.0 }) }) }) });
    }

    fn f_wnd_900(&self, n_6275: i64) -> f64 {
        return (if (n_6275 == 2) { 1.0 } else { (if (n_6275 == 11) { 1.25 } else { (if (n_6275 == 1) { 0.25 } else { (if (n_6275 == 6) { 0.2 } else { 0.12 }) }) }) });
    }

    fn f_mk_898(&self, now_6270: i64, ph_6271: i64) -> R<S6> {
        let mut S_6272: R<S6> = <R<S6>>::u();
        let mut i_6273: i64 = 0;
        let mut i_2_9000: i64 = 0;
        let mut i_3_9001: i64 = 0;
        let mut i_4_9002: i64 = 0;
        let mut i_5_9003: i64 = 0;
        let mut i_6_9004: i64 = 0;
        S_6272 = R::new(S6 { w_: JC::new(Ta::<f64>::new(12.0)), h_: JC::new(Ta::<f64>::new(3.0)), t_: Cell::new(1.1e-7), ph_: Cell::new((0.2 + 1.1e-7)), tk_: Cell::new(1.1e-7), gv_: Cell::new(1.1e-7), gu_: Cell::new(1.1e-7), cx_: Cell::new((40.0 + 1.1e-7)), rr_: Cell::new(1.1e-7), sf_: Cell::new(1.1e-7), wi_: Cell::new(1.1e-7), ca_: Cell::new(1.1e-7), sn_: Cell::new(1.1e-7), hh_: Cell::new(1.1e-7), fr_: Cell::new(1.1e-7), wl_: Cell::new(1.1e-7), sl_: Cell::new(1.1e-7), fg_: Cell::new(1.1e-7), fl_: Cell::new(1.1e-7), fq_: Cell::new(1.1e-7), fn__: Cell::new(0.0), ft_: Cell::new((3.0 + 1.1e-7)), pc_: Cell::new((1.0 + 1.1e-7)), sh_: JC::new(Arr::<R<S14>>::of(vec![])), ba_: JC::new(Arr::<R<S15>>::of(vec![])), dr_: JC::new(Arr::<R<S16>>::of(vec![])), P_: JC::new(Arr::<R<S17>>::of(vec![])), last_: Cell::new((now_6270 as f64)), sfr_: JC::new(<R<S18>>::u()) });
        S_6272.w_.r().seti(now_6270, 1);;
        S_6272.h_.r().seti(ph_6271, 1);;
        i_6273 = 0;;
        'l1: while (i_6273 < 9) {
            let _ = S_6272.sh_.r().push(R::new(S14 { u_: Cell::new(((-1.0 - ((i_6273 as f64) * 0.13)) + 1.1e-7)), k_: Cell::new((i_6273 as f64)), n_: Cell::new(((i_6273 * 7) as f64)) }));
            i_6273 = i_6273 + 1;
        }
        i_2_9000 = 0;;
        'l2: while (i_2_9000 < 12) {
            let _ = S_6272.ba_.r().push(R::new(S15 { u_: Cell::new((((-0.2) - ((i_2_9000 as f64) * 0.31)) + 1.1e-7)), n_: Cell::new(((i_2_9000 * 5) as f64)) }));
            i_2_9000 = i_2_9000 + 1;
        }
        i_3_9001 = 0;;
        'l3: while (i_3_9001 < 10) {
            let _ = S_6272.dr_.r().push(R::new(S16 { x_: Cell::new(1.1e-7), y_: Cell::new((99.0 + 1.1e-7)), v_: Cell::new(1.1e-7), q_: Cell::new((((i_3_9001 as f64) * 0.23) + 1.1e-7)) }));
            i_3_9001 = i_3_9001 + 1;
        }
        i_4_9002 = 0;;
        'l4: while (i_4_9002 < 5) {
            let _ = S_6272.P_.r().push(R::new(S17 { x_: Cell::new(1.1e-7), y_: Cell::new(1.1e-7), z_: Cell::new(1.1e-7), p_: Cell::new((1.0 + 1.1e-7)), r_: Cell::new((1.0 + 1.1e-7)), X_: Cell::new(1.1e-7), th_: Cell::new(1.1e-7) }));
            i_4_9002 = i_4_9002 + 1;
        }
        if ((now_6270 == 2) || (now_6270 == 11)) {
            i_5_9003 = 0;;
            'l5: while (i_5_9003 < 9) {
                S_6272.sh_.r().at(i_5_9003).u_.set((0.97 - ((((i_5_9003 * 4) % 9) as f64) * 0.2)));;
                i_5_9003 = i_5_9003 + 1;
            }
        }
        if (now_6270 == 7) {
            i_6_9004 = 0;;
            'l6: while (i_6_9004 < 12) {
                S_6272.ba_.r().at(i_6_9004).u_.set((0.9 - ((i_6_9004 as f64) * 0.17)));;
                i_6_9004 = i_6_9004 + 1;
            }
        }
        S_6272.sn_.set(((if (now_6270 == 9) { 1 } else { 0 }) as f64));;
        S_6272.hh_.set((if (now_6270 == 7) { 0.7 } else { 0.0 }));;
        S_6272.fr_.set(((if (now_6270 == 9) { 1 } else { 0 }) as f64));;
        S_6272.wl_.set(((if (now_6270 == 6) { 1 } else { 0 }) as f64));;
        S_6272.sl_.set(((if (now_6270 == 8) { 1 } else { 0 }) as f64));;
        S_6272.fg_.set(((if (now_6270 == 4) { 1 } else { 0 }) as f64));;
        {  let t0 = self.f_opn_899(now_6270); S_6272.ca_.set(t0); };
        {  let t1 = self.f_wnd_900(now_6270); S_6272.wi_.set(t1); };
        S_6272.pc_.set(self.g_PACE_5985.get(now_6270));;
        return S_6272.clone();
    }

    fn f_tow_901(&self, v_6276: f64, g_6277: i64, r_6278: f64) -> f64 {
        return (if (v_6276 < (g_6277 as f64)) { m::min((g_6277 as f64), (v_6276 + r_6278)) } else { m::max((g_6277 as f64), (v_6276 - r_6278)) });
    }

    fn f_hsh_622_0(&self, n_4187: f64) -> f64 {
        let mut n_2_8198: f64 = f64::NAN;
        n_2_8198 = (m::sin(((n_4187 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8198 - (i64f(m::floor(n_2_8198)) as f64));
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

    fn f_make_595(&self, c_3780: &R<S19>) -> R<S18> {
        let mut f_3781: R<S18> = <R<S18>>::u();
        f_3781 = R::new(S18 { m_: JC::new(<R<S20>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3780.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3780.tint_.get().is_nan()) { 0.45 } else { c_3780.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3780.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3780.rain_.get().is_nan()) { 1.0 } else { c_3780.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3780.ground_.get(); if tr(t7) { t7 } else { c_3780.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3780.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3780.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3780.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3780.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3780.haze_.get().is_nan()) { 0.2 } else { c_3780.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3780.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3780.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3780.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3780.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3780.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3780.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3780.flash_.get().is_nan()) { 1.0 } else { c_3780.flash_.get() })), top_: Cell::new((if (c_3780.top_.get().is_nan()) { 1.0 } else { c_3780.top_.get() })), pt_: Cell::new(0.0) });
        f_3781.sy_.set(((f_3781.base_.get() - f_3781.top_.get()) / 29.0));;
        f_3781.sa_.set(m::min((f_3781.sy_.get() * 1.08), 1.0));;
        if !f_3781.free_.get().some() {
            f_3781.free_.set([f_3781.x0_.get(), f_3781.x1_.get()]);;
        }
        f_3781.sx_.set((if (c_3780.size_.get() == Sym(139)) { 1.0 } else { (if (c_3780.size_.get() == Sym(140)) { 0.66 } else { (if (c_3780.size_.get() == Sym(138)) { 0.42 } else { ((c_3780.size_.get().some() || tr(m::min(1.0, (f_3781.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8019: i64 = 0;
        o_3798 = Arr::<f64>::of(vec![]);
        i_3795 = 0;;
        'l1: while (i_3795 < K_3786) {
            let _ = o_3798.push((i_3795 as f64));
            i_3795 = i_3795 + 1;
        }
        i_2_8019 = (K_3786 - 1);;
        'l2: while (i_2_8019 > 0) {
            j_3796 = i64f(m::floor((self.f_hs_588_0((id_3782 + ((b_3794 * 17) as f64)), i_2_8019) * ((i_2_8019 + 1) as f64))));;
            v_3797 = o_3798.get(i_2_8019);;
            o_3798.set(i_2_8019, o_3798.get(j_3796));;
            o_3798.set(j_3796, v_3797);;
            i_2_8019 = i_2_8019 - 1;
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
        L_3785 = { let t0 = only_3784; if t0.some() { t0 } else { Sym(141) } };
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
        let mut j_2_8003: i64 = 0;
        let mut f_2_8004: f64 = f64::NAN;
        let mut g_2_8005: f64 = f64::NAN;
        i_3744 = i64f(m::floor(x_3742));
        j_3745 = i64f(m::floor(y_3743));
        f_3746 = (x_3742 - (i_3744 as f64));
        g_3747 = (y_3743 - (j_3745 as f64));
        f_2_8004 = ((f_3746 * f_3746) * (3.0 - (2.0 * f_3746)));;
        g_2_8005 = ((g_3747 * g_3747) * (3.0 - (2.0 * g_3747)));;
        a_3748 = i32i(i32i((i32i(j_3745) & i32i(63))) << (6 & 31));;
        b_3749 = i32i(i32i((i32i((j_3745 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8003 = (i32i((i_3744 + 1)) & i32i(63));;
        i_3744 = (i32i(i_3744) & i32i(63));;
        return ((((l_g_NZ_3706.get((a_3748 + i_3744)) * (1.0 - f_2_8004)) + (l_g_NZ_3706.get((a_3748 + j_2_8003)) * f_2_8004)) * (1.0 - g_2_8005)) + (((l_g_NZ_3706.get((b_3749 + i_3744)) * (1.0 - f_2_8004)) + (l_g_NZ_3706.get((b_3749 + j_2_8003)) * f_2_8004)) * g_2_8005));
    }

    fn f_cl_590_2(&self, v_3739: f64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_cl_590_3(&self, v_3739: f64, a_3740: f64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_fit_598(&self, f_3799: &R<S18>) {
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
        let mut m_3827: R<S20> = <R<S20>>::u();
        let mut cw_3828: f64 = f64::NAN;
        let mut lo_3829: f64 = f64::NAN;
        let mut hi_3830: f64 = f64::NAN;
        let mut ma_3831: f64 = f64::NAN;
        let mut mb_3832: f64 = f64::NAN;
        let mut y_2_8022: i64 = 0;
        let mut y_3_8023: i64 = 0;
        let mut y_4_8024: i64 = 0;
        let mut y_5_8025: i64 = 0;
        let mut y_6_8026: i64 = 0;
        let mut x_3_8028: i64 = 0;
        let mut x_4_8029: i64 = 0;
        let mut x_5_8030: i64 = 0;
        let mut d_3_8032: f64 = f64::NAN;
        let mut c_3_8034: i64 = 0;
        let mut c_4_8035: i64 = 0;
        let mut c_5_8036: i64 = 0;
        let mut b_3_8038: f64 = f64::NAN;
        let mut a_3_8040: f64 = f64::NAN;
        let mut a_4_8041: f64 = f64::NAN;
        let mut i_3_8043: i64 = 0;
        let mut i_4_8044: i64 = 0;
        let mut i_5_8045: i64 = 0;
        let mut p_3_8047: i64 = 0;
        let mut p_4_8048: f64 = f64::NAN;
        let mut j_3_8050: i64 = 0;
        let mut j_4_8051: i64 = 0;
        let mut q_3_8053: i64 = 0;
        let mut q_4_8054: f64 = f64::NAN;
        let mut g_3_8056: i64 = 0;
        let mut g_4_8057: f64 = f64::NAN;
        let mut g_5_8058: f64 = f64::NAN;
        let mut g_6_8059: f64 = f64::NAN;
        let mut g_7_8060: f64 = f64::NAN;
        let mut g_8_8061: f64 = f64::NAN;
        let mut e_3_8063: f64 = f64::NAN;
        let mut e_4_8064: R<S21> = <R<S21>>::u();
        let mut hi_3_8067: f64 = f64::NAN;
        let mut lo_3_8069: f64 = f64::NAN;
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
                g_3_8056 = ((((y_3813 + 1) * s_3810) + x_3812) + 1);;
                if (a_3816 > 0.0) {
                    A_3824.set(g_3_8056, (a_3816 / d_3819));;
                    H_3825.set(g_3_8056, ((b_3817 / a_3816) / 15.0));;
                    U_3826.set(g_3_8056, ((c_3818 / a_3816) / 15.0));;
                }
                x_3812 = x_3812 + 1;
            }
            y_3813 = y_3813 + 1;
        }
        e_3_8063 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3806))));;
        if (e_3_8063 > 1.01) {
            i_3_8043 = 0;;
            'l5: while (i_3_8043 < A_3824.len()) {
                { let t0 = i_3_8043; let t1 = self.f_cl_590_0((0.45 + ((H_3825.get(i_3_8043) - 0.45) * e_3_8063)), 0, 1); H_3825.set(t0, t1); };
                { let t2 = i_3_8043; let t3 = self.f_cl_590_0((0.4 + ((U_3826.get(i_3_8043) - 0.4) * e_3_8063)), 0, 1); U_3826.set(t2, t3); };
                i_3_8043 = i_3_8043 + 1;
            }
        }
        m_3827 = {  let t4 = R::new(S20 { w_: Cell::new((w_3808 as f64)), h_: Cell::new((h_3809 as f64)), sx_: Cell::new(sx_3806), sy_: Cell::new(sy_3807), A_: JC::new(A_3824.clone()), H_: JC::new(H_3825.clone()), U_: JC::new(U_3826.clone()), a_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), t_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), by_: JC::new(Ta::<i16>::new((w_3808 as f64))), ty_: JC::new(Ta::<i16>::new((w_3808 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3808 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3809 as f64))), rn_: JC::new(k_3800.r_.get()), fl_: Cell::new(fl_3811), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S21>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3799.m_.set(t4.clone()); t4 };;
        x_3_8028 = 0;;
        'l6: while (x_3_8028 < w_3808) {
            { let t8 = m_3827.by_.get(); let t9 = x_3_8028; let t10 = { let t5 = m_3827.ty_.get(); let t6 = x_3_8028; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8022 = 0;;
            'l7: while (y_2_8022 < h_3809) {
                if (A_3824.get(((((y_2_8022 + 1) * s_3810) + x_3_8028) + 1)) > 0.6) {
                    if (m_3827.ty_.r().geti(x_3_8028) < 0) {
                        m_3827.ty_.r().seti(x_3_8028, y_2_8022);;
                    }
                    m_3827.by_.r().seti(x_3_8028, y_2_8022);;
                }
                y_2_8022 = y_2_8022 + 1;
            }
            x_3_8028 = x_3_8028 + 1;
        }
        ma_3831 = 0.0;
        mb_3832 = 0.0;
        m_3827.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3827.en_.set(Arr::<R<S21>>::of(vec![]));;
        i_4_8044 = 0;;
        'l8: while (i_4_8044 < 2) {
            c_3_8034 = 0;; y_3_8023 = 1;;
            'l9: while (y_3_8023 <= h_3809) {
                if (A_3824.get(((y_3_8023 * s_3810) + (if (i_4_8044 != 0) { (w_3808 - 1) } else { 2 }))) > 0.5) {
                    c_3_8034 = c_3_8034 + 1;
                }
                y_3_8023 = y_3_8023 + 1;
            }
            q_3_8053 = i64f({ let t11 = m_3827.L_.get(); let t12 = i_4_8044; let t13 = ((if (tr(k_3800.c_.get()) && ((c_3_8034 as f64) > (3.0 * sy_3807))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3806 * 1.1))) * self.f_cl_590_1((((c_3_8034 as f64) / 17.0) / sy_3807), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8064 = R::new(S21 { p_: JC::new(Ta::<i32>::new(((q_3_8053 * h_3809) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8053 * h_3809) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8053 * h_3809) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8053 as f64))) });;
            let _ = m_3827.en_.r().push(e_4_8064.clone());
            d_3_8032 = (((f_3799.storm_.get() * 5.0) + (f_3799.id_.get() % 97.0)) + ((i_4_8044 * 40) as f64));;
            x_4_8029 = 0;;
            'l10: while (x_4_8029 < q_3_8053) {
                u_3805 = (((x_4_8029 as f64) + 0.5) / (q_3_8053 as f64));;
                j_3_8050 = (w_3808 - 1).min((3 + i64f(m::round(((x_4_8029 as f64) * 1.35)))));;
                if (i_4_8044 != 0) {
                    j_3_8050 = ((w_3808 - 1) - j_3_8050);;
                }
                g_4_8057 = m::max(0.0, (1.0 - (1.12 * u_3805)));;
                a_3_8040 = self.f_cl_590_1((m::pow(g_4_8057, 0.95) * (1.0 + ((0.55 * u_3805) * ((self.f_nz_591(((((x_4_8029 as f64) * 0.17) / sx_3806) + d_3_8032), 3.0) * 2.0) + self.f_nz_591(((((x_4_8029 as f64) * 0.45) / sx_3806) + d_3_8032), 9.0))))), 0.05, 1);;
                a_4_8041 = (1.0 - ((1.0 - a_3_8040) * m::min(1.0, ((x_4_8029 as f64) / 3.0))));;
                b_3_8038 = (((25.5 - (4.0 * u_3805)) + (3.0 * self.f_nz_591(((((x_4_8029 as f64) * 0.09) / sx_3806) + d_3_8032), 20.0))) * sy_3807);;
                lo_3829 = { let a_ = -1.0; hi_3830 = a_; a_ };;
                y_4_8024 = (h_3809 - 1);;
                'l11: while (y_4_8024 >= 0) {
                    if (A_3824.get(((((y_4_8024 + 1) * s_3810) + j_3_8050) + 1)) > 0.5) {
                        if (hi_3830 < 0.0) {
                            hi_3830 = (y_4_8024 as f64);;
                        }
                        lo_3829 = (y_4_8024 as f64);;
                    } else {
                        if ((hi_3830 >= 0.0) && ((lo_3829 - (y_4_8024 as f64)) > (1.5 * sy_3807))) {
                            break 'l11;
                        }
                    }
                    y_4_8024 = y_4_8024 - 1;
                }
                if ((x_4_8029 != 0) && (hi_3830 >= 0.0)) {
                    lo_3829 = (ma_3831 + ((lo_3829 - ma_3831) * 0.25));;
                    hi_3830 = (mb_3832 + ((hi_3830 - mb_3832) * 0.25));;
                } else {
                    if (x_4_8029 != 0) {
                        lo_3829 = ma_3831;;
                        hi_3830 = mb_3832;;
                    }
                }
                ma_3831 = lo_3829;;
                mb_3832 = hi_3830;;
                e_4_8064.m_.r().set(x_4_8029, (0.85 * m::min(1.0, (((x_4_8029 + 1) as f64) / 4.0))));;
                y_5_8025 = 0;;
                'l12: while (y_5_8025 < h_3809) {
                    'c12: {
                        g_5_8058 = (b_3_8038 + ((((y_5_8025 as f64) + 0.5) - b_3_8038) / (if ((y_5_8025 as f64) < b_3_8038) { a_4_8041 } else { (0.2 + (0.8 * a_4_8041)) })));;
                        p_3_8047 = i64f(m::floor(g_5_8058));;
                        if (((p_3_8047 < 0) && (k_3800.c_.get() == 2.0)) && (p_3_8047 > (-5))) {
                            p_3_8047 = 0;;
                        }
                        c_4_8035 = ((y_5_8025 * q_3_8053) + x_4_8029);;
                        if ((p_3_8047 < 0) || (p_3_8047 >= h_3809)) {
                            e_4_8064.k_.r().seti(c_4_8035, 0);;
                            break 'c12;
                        }
                        e_4_8064.p_.r().seti(c_4_8035, ((p_3_8047 * w_3808) + j_3_8050));;
                        g_6_8059 = ((0.5 + (self.f_nz_591((((((x_4_8029 as f64) * 0.1) / sx_3806) + ((y_5_8025 as f64) * 0.05)) + d_3_8032), ((((y_5_8025 as f64) * 0.62) / sy_3807) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8029 as f64) * 0.31) / sx_3806) + d_3_8032), ((((y_5_8025 as f64) * 0.9) / sy_3807) + 31.0)) * 0.45));;
                        { let t14 = e_4_8064.k_.get(); let t15 = c_4_8035; let t16 = self.f_cl_590_0((((g_6_8059 + 0.62) - ((1.25 * u_3805) * m::sqrt(u_3805))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8047 as f64) < (lo_3829 - 1.0)) {
                            { let t17 = e_4_8064.k_.get(); let t18 = c_4_8035; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8029 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8060 = self.f_cl_590_0((((p_3_8047 as f64) - lo_3829) / m::max(1.0, (hi_3830 - lo_3829))), 0, 1);;
                        { let t21 = e_4_8064.v_.get(); let t22 = c_4_8035; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8060)) + (0.4 * self.f_nz_591(((((x_4_8029 as f64) * 0.13) / sx_3806) + d_3_8032), ((((y_5_8025 as f64) * 0.3) / sy_3807) + 50.0)))) + ((if ((((if (i_4_8044 != 0) { 1 } else { (-1) }) as f64) * f_3799.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3805 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8025 = y_5_8025 + 1;
                }
                x_4_8029 = x_4_8029 + 1;
            }
            i_4_8044 = i_4_8044 + 1;
        }
        m_3827.F_.set(Ta::<f32>::new(((w_3808 * h_3809) as f64)));;
        i_5_8045 = 0;;
        'l13: while (i_5_8045 < 2) {
            if !tr(m_3827.L_.r().get(i_5_8045)) {
                y_6_8026 = 0;;
                'l14: while (y_6_8026 < h_3809) {
                    'c14: {
                        x_5_8030 = 0;;
                        'l15: while ((x_5_8030 < w_3808) && (A_3824.get((((y_6_8026 + 1) * s_3810) + (if (i_5_8045 != 0) { (w_3808 - x_5_8030) } else { (x_5_8030 + 1) }))) < 0.3)) {
                            m_3827.F_.r().seti(((y_6_8026 * w_3808) + (if (i_5_8045 != 0) { ((w_3808 - 1) - x_5_8030) } else { x_5_8030 })), 1);;
                            x_5_8030 = x_5_8030 + 1;
                        }
                        if (x_5_8030 >= w_3808) {
                            break 'c14;
                        }
                        j_4_8051 = 0;;
                        'l16: while ((j_4_8051 < 26) && ((x_5_8030 + j_4_8051) < w_3808)) {
                            c_5_8036 = (if (i_5_8045 != 0) { (((w_3808 - 1) - x_5_8030) - j_4_8051) } else { (x_5_8030 + j_4_8051) });;
                            g_8_8061 = ((0.45 + (self.f_nz_591(((((c_5_8036 as f64) * 0.09) / sx_3806) + ((i_5_8045 * 40) as f64)), ((((y_6_8026 as f64) * 0.34) / sy_3807) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8036 as f64) * 0.3) / sx_3806), ((((y_6_8026 as f64) * 0.8) / sy_3807) + 90.0)) * 0.35));;
                            { let t24 = m_3827.F_.get(); let t25 = ((y_6_8026 * w_3808) + c_5_8036); let t26 = m::max(m_3827.F_.r().get(((y_6_8026 * w_3808) + c_5_8036)), (1.0 - self.f_cl_590_0((((j_4_8051 as f64) - (sx_3806 * ((6.5 * self.f_cl_590_2(g_8_8061, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8026 as f64) / sy_3807) - 25.5) - (2.0 * self.f_nz_591((((c_5_8036 as f64) * 0.1) / sx_3806), 7.0)))))) * self.f_cl_590_0(((((y_6_8026 as f64) / sy_3807) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8051 = j_4_8051 + 1;
                        }
                    }
                    y_6_8026 = y_6_8026 + 1;
                }
            }
            i_5_8045 = i_5_8045 + 1;
        }
        m_3827.c_.set(k_3800.c_.get());;
        p_4_8048 = ((if fl_3811 { (148.0 - (k_3800.f_.get() + 10.0)) } else { (k_3800.f_.get() + 10.0) }) * sx_3806);;
        q_4_8054 = (f_3799.free_.get()[1] - f_3799.free_.get()[0]);;
        f_3799.rest_.set(((((f_3799.free_.get()[0] + f_3799.free_.get()[1]) / 2.0) - p_4_8048) + (((v3_3804 - 0.5) * q_4_8054) * 0.4)));;
        lo_3_8069 = ((f_3799.x1_.get() - (w_3808 as f64)) + 4.0);;
        hi_3_8067 = (f_3799.x0_.get() - 4.0);;
        if !tr(k_3800.c_.get()) {
            lo_3_8069 = { let a_ = f_3799.rest_.get(); hi_3_8067 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3799.rest_.get(), lo_3_8069, hi_3_8067))) as f64); f_3799.rest_.set(t27); };
        m_3827.Y_.set((i64f(m::round(((f_3799.base_.get() - (30.0 * sy_3807)) + ((v2_3803 - 0.5) * 1.6)))) as f64));;
        f_3799.row_.set(0.0);;
        f_3799.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3739: i64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { (a_3740 as f64) } else { (if ((v_3739 as f64) > b_3741) { b_3741 } else { (v_3739 as f64) }) });
    }

    fn f_step_599(&self, f_3833: &R<S18>, w_3834: f64, t_3835: f64) -> R<S18> {
        let mut dt_3836: f64 = f64::NAN;
        let mut u_3837: f64 = f64::NAN;
        let mut i_3838: f64 = f64::NAN;
        let mut p_3839: f64 = f64::NAN;
        let mut a_3840: f64 = f64::NAN;
        let mut m_3841: R<S20> = <R<S20>>::u();
        let mut k_3842: f64 = f64::NAN;
        let mut x_3843: f64 = f64::NAN;
        let mut n_3844: f64 = f64::NAN;
        let mut w_2_8070: f64 = f64::NAN;
        let mut p_2_8071: i64 = 0;
        let mut p_3_8072: f64 = f64::NAN;
        let mut p_4_8073: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8074: i64 = 0;
        let mut a_3_8075: f64 = f64::NAN;
        let mut u_2_8076: f64 = f64::NAN;
        let mut u_3_8077: f64 = f64::NAN;
        let mut u_4_8078: f64 = f64::NAN;
        let mut i_3_8080: i64 = 0;
        let mut k_3_8082: f64 = f64::NAN;
        let mut k_4_8083: f64 = f64::NAN;
        dt_3836 = (t_3835 - f_3833.t_.get());
        f_3833.t_.set(t_3835);;
        if !((dt_3836 > 0.0) && (dt_3836 < 0.3)) {
            dt_3836 = (if (dt_3836 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8070 = self.f_cl_590_0(w_3834, 0, 1);;
        if !tr(f_3833.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3833.w_.set(t2); t2 }; f_3833.bolt_.set(t1); t1 }; f_3833.flash_.set(t0); };
            if (w_2_8070 < 0.004) {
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
            f_3833.u_.set((if tr(f_3833.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8070) + 1e-9) }));;
            self.f_fit_598(&f_3833);
        }
        m_3841 = f_3833.m_.get();;
        f_3833.born_.set(1.0);;
        p_3839 = (1.0 - w_2_8070);;
        a_3840 = (dt_3836 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3839 - f_3833.u_.get()))))), ((0.03 + (0.7 * (if (f_3833.side_.get() > 0.0) { (1.03 - f_3833.u_.get()) } else { (f_3833.u_.get() + 0.02) }))) + (if (f_3833.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3833.u_.set((if (p_3839 > f_3833.u_.get()) { m::min(p_3839, (f_3833.u_.get() + a_3840)) } else { m::max(p_3839, (f_3833.u_.get() - a_3840)) }));;
        f_3833.w_.set(w_2_8070);;
        u_3837 = self.f_cl_590_0(((f_3833.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3837 >= 0.999) && (w_2_8070 < 0.004)) {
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
        if ((w_2_8070 > 0.8) && (u_3837 < 0.2)) {
            {  let t8 = f_3833.clk_.get(); let t9 = (t8 + dt_3836); f_3833.clk_.set(t9);  };
        }
        {  let t10 = f_3833.ub_.get(); let t11 = (t10 + dt_3836); f_3833.ub_.set(t11);  };
        if (((f_3833.clk_.get() >= f_3833.tb_.get()) && (w_2_8070 > 0.8)) && (u_3837 < 0.2)) {
            i_3838 = ((f_3833.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3833.id_.get() + 5.0), f_3833.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3833.tb_.get(); let t13 = (t12 + self.g_GAP_3710.getf(i_3838)); f_3833.tb_.set(t13);  };
            f_3833.bs_.set(i_3838);;
            f_3833.ub_.set(0.0);;
            k_3842 = f_3833.last_.get();;
            a_2_8074 = 0;;
            'l1: while (a_2_8074 < 6) {
                x_3843 = (0.08 + (0.84 * self.f_hs_588_1(((f_3833.id_.get() + (f_3833.storm_.get() * 7.0)) + ((a_2_8074 * 3) as f64)), f_3833.nb_.get())));;
                if (m::abs((x_3843 - k_3842)) > 0.2) {
                    p_2_8071 = i64f(m::round(((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))) - f_3833.X_.get())));;
                    if (((p_2_8071 > 0) && ((p_2_8071 as f64) < m_3841.w_.get())) && (((m_3841.by_.r().geti(p_2_8071) - m_3841.ty_.r().geti(p_2_8071)) as f64) > (5.0 * m_3841.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8074 = a_2_8074 + 1;
            }
            f_3833.last_.set(x_3843);;
            f_3833.px_.set((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))));;
            p_3_8072 = self.f_cl_590_4(i64f(m::round((f_3833.px_.get() - f_3833.X_.get()))), 0, (m_3841.w_.get() - 1.0));;
            {  let t14 = (if (m_3841.by_.r().getif(p_3_8072) < 0) { (f_3833.base_.get() - (8.0 * m_3841.sy_.get())) } else { ((m_3841.Y_.get() + (m_3841.ty_.r().getif(p_3_8072) as f64)) + (((m_3841.by_.r().getif(p_3_8072) - m_3841.ty_.r().getif(p_3_8072)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3833.nb_.get(), f_3833.id_.get()))))) }); f_3833.py_.set(t14); };
            {  let t15 = f_3833.nb_.get(); let n_ = t15 + 1.0; f_3833.nb_.set(n_);  };
        }
        a_3_8075 = 0.0;;
        f_3833.bolt_.set(1e-9);;
        if (f_3833.ub_.get() < 2.4) {
            p_4_8073 = self.g_PUL_3712.getf(((((f_3833.nb_.get() * 2.0) + f_3833.id_.get()) + f_3833.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                p_4_8073 = self.g_PUL_3712.get(((i32f(f_3833.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8080 = 0;;
            'l2: while (i_3_8080 < p_4_8073.len()) {
                'c2: {
                    u_2_8076 = (f_3833.ub_.get() - p_4_8073.at(i_3_8080)[0]);;
                    if (u_2_8076 < 0.0) {
                        break 'c2;
                    }
                    u_3_8077 = ((if (u_2_8076 < 0.07) { (u_2_8076 / 0.07) } else { m::exp(((-(u_2_8076 - 0.07)) * 4.2)) }) * p_4_8073.at(i_3_8080)[1]);;
                    if (u_3_8077 >= a_3_8075) {
                        a_3_8075 = u_3_8077;;
                        {  let t16 = ((if (((i_3_8080 != 0) && same(f_3833.bid_.get(), f_3833.nb_.get())) && tr(f_3833.pn_.get())) { f_3833.bx_.get() } else { f_3833.px_.get() }) + (((self.f_hs_588_0(f_3833.nb_.get(), i_3_8080) - 0.5) * 17.0) * m_3841.sx_.get())); f_3833.fx_.set(t16); };
                        {  let t17 = (f_3833.py_.get() + (((self.f_hs_588_0(f_3833.nb_.get(), (i_3_8080 + 5)) - 0.5) * 6.0) * m_3841.sy_.get())); f_3833.fy_.set(t17); };
                    }
                }
                i_3_8080 = i_3_8080 + 1;
            }
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                u_4_8078 = ((f_3833.ub_.get() - p_4_8073.at(1)[0]) - 0.03);;
                k_3_8082 = (0.11 + (0.09 * self.f_hs_588_0(f_3833.nb_.get(), 9)));;
                if (u_4_8078 >= 0.0) {
                    f_3833.bolt_.set((if (u_4_8078 < k_3_8082) { 1.0 } else { m::exp(((-(u_4_8078 - k_3_8082)) * 6.0)) }));;
                }
                if (f_3833.bolt_.get() < 0.03) {
                    f_3833.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8083 = (self.f_cl_590_0(((w_2_8070 - 0.7) * 5.0), 0, 1) * f_3833.gain_.get());;
        f_3833.flash_.set((if (a_3_8075 < 0.02) { 1e-9 } else { (a_3_8075 * k_4_8083) }));;
        {  let t18 = f_3833.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8083)); f_3833.bolt_.set(t19);  };
        return f_3833.clone();
    }

    fn f_hsh_622_1(&self, n_4187: i64) -> f64 {
        let mut n_2_8198: f64 = f64::NAN;
        n_2_8198 = (m::sin((((n_4187 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8198 - (i64f(m::floor(n_2_8198)) as f64));
    }

    fn f_step_902(&self, S_6279: &R<S6>, now_6280: i64, ph_6281: i64, dt_6282: f64) {
        let mut i_6283: i64 = 0;
        let mut a_6284: i64 = 0;
        let mut z_6285: R<S14> = <R<S14>>::u();
        let mut q_6286: R<S17> = <R<S17>>::u();
        let mut sf_6287: R<S18> = <R<S18>>::u();
        let mut a_2_9005: bool = false;
        let mut a_3_9006: bool = false;
        let mut a_4_9007: bool = false;
        let mut i_2_9008: i64 = 0;
        let mut i_3_9009: i64 = 0;
        let mut i_4_9010: i64 = 0;
        let mut i_5_9011: i64 = 0;
        let mut z_3_9013: R<S15> = <R<S15>>::u();
        let mut z_4_9014: R<S16> = <R<S16>>::u();
        a_6284 = 0;
        i_6283 = 0;;
        'l1: while (i_6283 < 12) {
            { let t0 = S_6279.w_.get(); let t1 = i_6283; let t2 = self.f_tow_901(S_6279.w_.r().get(i_6283), (if (i_6283 == now_6280) { 1 } else { 0 }), (dt_6282 / 10.0)); t0.set(t1, t2); };
            i_6283 = i_6283 + 1;
        }
        i_2_9008 = 0;;
        'l2: while (i_2_9008 < 3) {
            { let t3 = S_6279.h_.get(); let t4 = i_2_9008; let t5 = self.f_tow_901(S_6279.h_.r().get(i_2_9008), (if (i_2_9008 == ph_6281) { 1 } else { 0 }), (dt_6282 / 9.0)); t3.set(t4, t5); };
            i_2_9008 = i_2_9008 + 1;
        }
        {  let t6 = S_6279.t_.get(); let t7 = (t6 + dt_6282); S_6279.t_.set(t7);  };
        {  let t8 = S_6279.wi_.get(); let t9 = (t8 + ((self.f_wnd_900(now_6280) - S_6279.wi_.get()) * (1.0 - m::exp(((-dt_6282) / 3.0))))); S_6279.wi_.set(t9);  };
        {  let t10 = S_6279.pc_.get(); let t11 = (t10 + ((self.g_PACE_5985.get(now_6280) - S_6279.pc_.get()) * (1.0 - m::exp(((-dt_6282) / 3.0))))); S_6279.pc_.set(t11);  };
        {  let t12 = S_6279.ph_.get(); let t13 = (t12 + ((dt_6282 * S_6279.pc_.get()) / 48.0)); S_6279.ph_.set(t13);  };
        if (S_6279.ph_.get() > 40.0) {
            {  let t14 = S_6279.ph_.get(); let t15 = (t14 - 40.0); S_6279.ph_.set(t15);  };
        }
        {  let t16 = S_6279.tk_.get(); let t17 = (t16 + (dt_6282 * (0.65 + (0.35 * S_6279.pc_.get())))); S_6279.tk_.set(t17);  };
        {  let t18 = S_6279.gv_.get(); let t19 = (t18 + (dt_6282 * (0.35 + (0.5 * S_6279.pc_.get())))); S_6279.gv_.set(t19);  };
        {  let t20 = S_6279.gu_.get(); let t21 = (t20 + (dt_6282 * (0.5 + S_6279.wi_.get()))); S_6279.gu_.set(t21);  };
        {  let t22 = S_6279.cx_.get(); let t23 = (t22 + (dt_6282 * (0.5 + (S_6279.wi_.get() * 5.0)))); S_6279.cx_.set(t23);  };
        {  let t24 = S_6279.rr_.get(); let t25 = (t24 + (dt_6282 * (1.0 + (S_6279.wi_.get() * 0.3)))); S_6279.rr_.set(t25);  };
        {  let t26 = S_6279.sf_.get(); let t27 = (t26 + dt_6282); S_6279.sf_.set(t27);  };
        {  let t28 = S_6279.ca_.get(); let t29 = (t28 + ((self.f_opn_899(now_6280) - S_6279.ca_.get()) * (1.0 - m::exp(((-dt_6282) / 1.6))))); S_6279.ca_.set(t29);  };
        {  let t30 = self.f_tow_901(S_6279.sn_.get(), (if (now_6280 == 9) { 1 } else { 0 }), (dt_6282 / 13.0)); S_6279.sn_.set(t30); };
        {  let t31 = self.f_tow_901(S_6279.hh_.get(), (if (now_6280 == 7) { 1 } else { 0 }), (dt_6282 / ((if (now_6280 == 7) { 26 } else { 12 }) as f64))); S_6279.hh_.set(t31); };
        {  let t32 = self.f_tow_901(S_6279.fr_.get(), (if (now_6280 == 9) { 1 } else { 0 }), (dt_6282 / 14.0)); S_6279.fr_.set(t32); };
        {  let t33 = self.f_tow_901(S_6279.wl_.get(), (if (now_6280 == 6) { 1 } else { 0 }), (dt_6282 / 14.0)); S_6279.wl_.set(t33); };
        {  let t34 = self.f_tow_901(S_6279.sl_.get(), (if (now_6280 == 8) { 1 } else { 0 }), (dt_6282 / 12.0)); S_6279.sl_.set(t34); };
        {  let t35 = self.f_tow_901(S_6279.fg_.get(), (if (now_6280 == 4) { 1 } else { 0 }), (dt_6282 / 11.0)); S_6279.fg_.set(t35); };
        a_2_9005 = (((S_6279.w_.r().get(2) > 0.5) && (now_6280 == 2)) || ((S_6279.w_.r().get(11) > 0.5) && (now_6280 == 11)));;
        i_3_9009 = 0;;
        'l3: while (i_3_9009 < S_6279.sh_.r().len()) {
            z_6285 = S_6279.sh_.r().get(i_3_9009);;
            if (z_6285.u_.get() > 0.0) {
                {  let t36 = z_6285.u_.get(); let t37 = (t36 + (dt_6282 * (0.13 + (0.1 * S_6279.wi_.get())))); z_6285.u_.set(t37);  };
                if (z_6285.u_.get() > 1.0) {
                    {  let t38 = ((-0.15) - (1.1 * self.f_hsh_622_0((z_6285.n_.get() * 3.1)))); z_6285.u_.set(t38); };
                    {  let t39 = z_6285.n_.get(); let t40 = (t39 + 11.0); z_6285.n_.set(t40);  };
                }
            } else {
                if a_2_9005 {
                    {  let t41 = z_6285.u_.get(); let t42 = (t41 + (dt_6282 * 0.22)); z_6285.u_.set(t42);  };
                } else {
                    z_6285.u_.set(m::min(z_6285.u_.get(), ((-0.1) - ((i_3_9009 as f64) * 0.11))));;
                }
            }
            i_3_9009 = i_3_9009 + 1;
        }
        a_3_9006 = ((S_6279.w_.r().get(7) > 0.45) && (now_6280 == 7));;
        i_4_9010 = 0;;
        'l4: while (i_4_9010 < S_6279.ba_.r().len()) {
            z_3_9013 = S_6279.ba_.r().get(i_4_9010);;
            if (z_3_9013.u_.get() > 0.0) {
                {  let t43 = z_3_9013.u_.get(); let t44 = (t43 + (dt_6282 / 2.6)); z_3_9013.u_.set(t44);  };
                if (z_3_9013.u_.get() > 1.0) {
                    {  let t45 = ((-0.1) - (0.8 * self.f_hsh_622_0((z_3_9013.n_.get() * 1.7)))); z_3_9013.u_.set(t45); };
                    {  let t46 = z_3_9013.n_.get(); let t47 = (t46 + 9.0); z_3_9013.n_.set(t47);  };
                }
            } else {
                if a_3_9006 {
                    {  let t48 = z_3_9013.u_.get(); let t49 = (t48 + (dt_6282 * 0.5)); z_3_9013.u_.set(t49);  };
                } else {
                    z_3_9013.u_.set(m::min(z_3_9013.u_.get(), ((-0.2) - ((i_4_9010 as f64) * 0.2))));;
                }
            }
            i_4_9010 = i_4_9010 + 1;
        }
        S_6279.fl_.set(m::max(0.0, (S_6279.fl_.get() - (dt_6282 * (if (S_6279.fl_.get() > 0.6) { 1.1 } else { 0.7 })))));;
        if (S_6279.fq_.get() > 0.0) {
            {  let t50 = S_6279.fq_.get(); let t51 = (t50 - dt_6282); S_6279.fq_.set(t51);  };
            S_6279.fl_.set(m::min(1.0, (S_6279.fl_.get() + (dt_6282 * 9.0))));;
        }
        if ((S_6279.w_.r().get(11) > 0.9) && (now_6280 == 11)) {
            {  let t52 = S_6279.ft_.get(); let t53 = (t52 - dt_6282); S_6279.ft_.set(t53);  };
            if (S_6279.ft_.get() < 0.0) {
                S_6279.ft_.set(11.0);;
                S_6279.fq_.set(0.13);;
                {  let t54 = S_6279.fn__.get(); let n_ = t54 + 1.0; S_6279.fn__.set(n_);  };
            }
        }
        sf_6287 = { let t55 = S_6279.sfr_.get(); if t55.some() { t55 } else { {  let t56 = self.f_make_595(&R::new(S19 { id_: Cell::new(Sym(137)), x0_: Cell::new(4.0), x1_: Cell::new(52.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(41.0), top_: Cell::new(3.0), base_: Cell::new(20.0), ground_: Cell::new(30.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(67)), free_: Cell::new([((4 + 1) as f64), ((38 - 1) as f64)]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(138)) })); S_6279.sfr_.set(t56.clone()); t56 } } };
        let _ = self.f_step_599(&sf_6287, S_6279.w_.r().get(10), S_6279.t_.get());
        if (S_6279.w_.r().get(10) > 0.02) {
            S_6279.fl_.set(m::max(sf_6287.flash_.get(), (if (S_6279.w_.r().get(11) > 0.02) { S_6279.fl_.get() } else { 0.0 })));;
        }
        a_4_9007 = ((S_6279.w_.r().get(8) > 0.5) && (now_6280 == 8));;
        i_5_9011 = 0;;
        'l5: while (i_5_9011 < S_6279.dr_.r().len()) {
            z_4_9014 = S_6279.dr_.r().get(i_5_9011);;
            if (z_4_9014.y_.get() < 70.0) {
                {  let t57 = z_4_9014.v_.get(); let t58 = (t57 + (dt_6282 * 60.0)); z_4_9014.v_.set(t58);  };
                {  let t59 = z_4_9014.y_.get(); let t60 = (t59 + (z_4_9014.v_.get() * dt_6282)); z_4_9014.y_.set(t60);  };
                if (z_4_9014.y_.get() > ((57 + ((i_5_9011 % 3) * 2)) as f64)) {
                    z_4_9014.y_.set(99.0);;
                }
            } else {
                {  let t61 = z_4_9014.q_.get(); let t62 = (t61 - dt_6282); z_4_9014.q_.set(t62);  };
                if ((z_4_9014.q_.get() < 0.0) && a_4_9007) {
                    q_6286 = S_6279.P_.r().get((i_5_9011 % 4));;
                    z_4_9014.x_.set((q_6286.x_.get() + (((((i_5_9011 % 3) - 1) as f64) * q_6286.r_.get()) * 0.3)));;
                    z_4_9014.y_.set((q_6286.y_.get() + q_6286.r_.get()));;
                    z_4_9014.v_.set(0.0);;
                    {  let t63 = (0.5 + (1.3 * self.f_hsh_622_1(((i_5_9011 * 3) + i64f(m::floor(S_6279.t_.get())))))); z_4_9014.q_.set(t63); };
                }
            }
            i_5_9011 = i_5_9011 + 1;
        }
    }

    fn f_sm_876(&self, a_6138: f64) -> f64 {
        return (if (a_6138 <= 0.0) { 0.0 } else { (if (a_6138 >= 1.0) { 1.0 } else { ((a_6138 * a_6138) * (3.0 - (2.0 * a_6138))) }) });
    }

    fn f_mixt_904(&self, T_6295: &Arr<Arr<Arr<[f64; 3]>>>, n_6296: i64, V_6289: &R<S9>) -> Arr<f64> {
        let mut o_6297: Arr<f64> = <Arr<f64>>::u();
        let mut i_6298: i64 = 0;
        let mut j_6299: i64 = 0;
        let mut u_6300: f64 = f64::NAN;
        let mut c_6301: [f64; 3] = <[f64; 3]>::u();
        o_6297 = Arr::<f64>::of(vec![1.1e-7, 1.1e-7, 1.1e-7]);
        i_6298 = 0;;
        'l1: while (i_6298 < 12) {
            if (V_6289.w_.r().get(i_6298) > 0.001) {
                j_6299 = 0;;
                'l2: while (j_6299 < 3) {
                    'c2: {
                        u_6300 = (V_6289.w_.r().get(i_6298) * V_6289.h_.r().get(j_6299));;
                        if (u_6300 < 0.001) {
                            break 'c2;
                        }
                        c_6301 = T_6295.at(i_6298).at(j_6299).get(n_6296);;
                        {  let t0 = o_6297.get(0); let t1 = (t0 + (c_6301[0] * u_6300)); o_6297.set(0, t1);  };
                        {  let t2 = o_6297.get(1); let t3 = (t2 + (c_6301[1] * u_6300)); o_6297.set(1, t3);  };
                        {  let t4 = o_6297.get(2); let t5 = (t4 + (c_6301[2] * u_6300)); o_6297.set(2, t5);  };
                    }
                    j_6299 = j_6299 + 1;
                }
            }
            i_6298 = i_6298 + 1;
        }
        return o_6297.clone();
    }

    fn f_num_905(&self, T_6302: &Arr<Arr<f64>>, V_6289: &R<S9>) -> f64 {
        let mut o_6303: f64 = f64::NAN;
        let mut i_6304: i64 = 0;
        let mut j_6305: i64 = 0;
        o_6303 = 1.1e-7;
        i_6304 = 0;;
        'l1: while (i_6304 < 12) {
            j_6305 = 0;;
            'l2: while (j_6305 < 3) {
                o_6303 = (o_6303 + ((T_6302.at(j_6305).get(i_6304) * V_6289.w_.r().get(i_6304)) * V_6289.h_.r().get(j_6305)));;
                j_6305 = j_6305 + 1;
            }
            i_6304 = i_6304 + 1;
        }
        return o_6303;
    }

    fn f_ss_877(&self, v_6139: f64, a_6140: f64, b_6141: f64) -> f64 {
        return self.f_sm_876(((v_6139 - a_6140) / (b_6141 - a_6140)));
    }

    fn f_mx3_878(&self, a_6142: &Arr<f64>, b_6143: &Arr<f64>, t_6144: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![((a_6142.get(0) + ((b_6143.get(0) - a_6142.get(0)) * t_6144)) + 1.1e-7), ((a_6142.get(1) + ((b_6143.get(1) - a_6142.get(1)) * t_6144)) + 1.1e-7), ((a_6142.get(2) + ((b_6143.get(2) - a_6142.get(2)) * t_6144)) + 1.1e-7)]);
    }

    fn f_frame_903(&self, S_6288: &R<S6>) -> R<S9> {
        let mut V_6289: R<S9> = <R<S9>>::u();
        let mut i_6290: i64 = 0;
        let mut j_6291: f64 = f64::NAN;
        let mut z_6292: f64 = f64::NAN;
        let mut z_2_9016: f64 = f64::NAN;
        let mut z_3_9017: f64 = f64::NAN;
        let mut i_2_9018: i64 = 0;
        let mut i_3_9019: i64 = 0;
        let mut i_4_9020: i64 = 0;
        let mut i_5_9021: i64 = 0;
        let mut i_6_9022: i64 = 0;
        V_6289 = R::new(S9 { S_: JC::new(S_6288.clone()), w_: JC::new(Ta::<f64>::new(12.0)), h_: JC::new(Ta::<f64>::new(3.0)), W0_: JC::new(<Arr<f64>>::u()), W1_: JC::new(<Arr<f64>>::u()), T0_: JC::new(<Arr<f64>>::u()), T1_: JC::new(<Arr<f64>>::u()), A_: JC::new(<Arr<f64>>::u()), B_: JC::new(<Arr<f64>>::u()), s0_: JC::new(<Arr<f64>>::u()), s1_: JC::new(<Arr<f64>>::u()), s2_: JC::new(<Arr<f64>>::u()), lp_: Cell::new(f64::NAN), bm_: Cell::new(f64::NAN), st_: Cell::new(f64::NAN), dy_: Cell::new(f64::NAN), du_: Cell::new(f64::NAN), ni_: Cell::new(f64::NAN), dk_: Cell::new(f64::NAN), pl_: Cell::new(f64::NAN), f_: Cell::new(f64::NAN), chi_: Cell::new(f64::NAN), pr_: JC::new(<R<S22>>::u()), wet_: Cell::new(f64::NAN), hz_: Cell::new(f64::NAN), lc_: Cell::new(<[f64; 3]>::u()), hc_: JC::new(<Arr<f64>>::u()), cold_: Cell::new(f64::NAN) });
        z_6292 = 0.0;
        i_6290 = 0;;
        'l1: while (i_6290 < 12) {
            z_6292 = (z_6292 + { let t0 = V_6289.w_.get(); let t1 = i_6290; let t2 = (self.f_sm_876(S_6288.w_.r().get(i_6290)) + 1.1e-7); t0.set(t1, t2); t2 });;
            i_6290 = i_6290 + 1;
        }
        i_2_9018 = 0;;
        'l2: while (i_2_9018 < 12) {
            { let t3 = V_6289.w_.get(); let t4 = i_2_9018; let t5 = t3.get(t4); let t6 = (t5 / z_6292); t3.set(t4, t6);  };
            i_2_9018 = i_2_9018 + 1;
        }
        i_3_9019 = i64f({ let a_ = 0.0; z_2_9016 = a_; a_ });;
        'l3: while (i_3_9019 < 3) {
            z_2_9016 = (z_2_9016 + { let t7 = V_6289.h_.get(); let t8 = i_3_9019; let t9 = (self.f_sm_876(S_6288.h_.r().get(i_3_9019)) + 1.1e-7); t7.set(t8, t9); t9 });;
            i_3_9019 = i_3_9019 + 1;
        }
        i_4_9020 = 0;;
        'l4: while (i_4_9020 < 3) {
            { let t10 = V_6289.h_.get(); let t11 = i_4_9020; let t12 = t10.get(t11); let t13 = (t12 / z_2_9016); t10.set(t11, t13);  };
            i_4_9020 = i_4_9020 + 1;
        }
        {  let t14 = self.f_mixt_904(&self.g_WAL_5979, 0, &V_6289); V_6289.W0_.set(t14); };
        {  let t15 = self.f_mixt_904(&self.g_WAL_5979, 1, &V_6289); V_6289.W1_.set(t15); };
        {  let t16 = self.f_mixt_904(&self.g_TBL_5980, 0, &V_6289); V_6289.T0_.set(t16); };
        {  let t17 = self.f_mixt_904(&self.g_TBL_5980, 1, &V_6289); V_6289.T1_.set(t17); };
        {  let t18 = self.f_mixt_904(&self.g_LGT_5981, 0, &V_6289); V_6289.A_.set(t18); };
        {  let t19 = self.f_mixt_904(&self.g_LGT_5981, 1, &V_6289); V_6289.B_.set(t19); };
        {  let t20 = self.f_mixt_904(&self.g_SKY_5982, 0, &V_6289); V_6289.s0_.set(t20); };
        {  let t21 = self.f_mixt_904(&self.g_SKY_5982, 1, &V_6289); V_6289.s1_.set(t21); };
        {  let t22 = self.f_mixt_904(&self.g_SKY_5982, 2, &V_6289); V_6289.s2_.set(t22); };
        {  let t23 = self.f_num_905(&self.g_LMP_5983, &V_6289); V_6289.lp_.set(t23); };
        {  let t24 = self.f_num_905(&self.g_BMI_5984, &V_6289); V_6289.bm_.set(t24); };
        V_6289.st_.set(1.1e-7);;
        i_5_9021 = 0;;
        'l5: while (i_5_9021 < 12) {
            {  let t25 = V_6289.st_.get(); let t26 = (t25 + (self.g_STR_5986.get(i_5_9021) * V_6289.w_.r().get(i_5_9021))); V_6289.st_.set(t26);  };
            i_5_9021 = i_5_9021 + 1;
        }
        V_6289.dy_.set(V_6289.h_.r().get(0));;
        V_6289.du_.set(V_6289.h_.r().get(1));;
        V_6289.ni_.set(V_6289.h_.r().get(2));;
        V_6289.dk_.set(((V_6289.du_.get() * 0.55) + V_6289.ni_.get()));;
        if (V_6289.w_.r().get(11) > 0.02) {
            {  let t27 = V_6289.lp_.get(); let t28 = (t27 * (1.0 - (V_6289.w_.r().get(11) * ((0.16 + (0.2 * self.f_sm_876(((m::sin((S_6288.t_.get() * 5.1)) * m::sin((S_6288.t_.get() * 1.7))) * 1.6)))) + (0.12 * m::sin((S_6288.t_.get() * 2.3))))))); V_6289.lp_.set(t28);  };
        }
        if (V_6289.w_.r().get(1) > 0.02) {
            {  let t29 = self.f_sm_876((0.5 + (0.8 * m::sin(((S_6288.t_.get() * 0.52) + 0.6))))); V_6289.pl_.set(t29); };
            {  let t30 = V_6289.bm_.get(); let t31 = (t30 * (1.0 - ((V_6289.w_.r().get(1) * 0.85) * (1.0 - V_6289.pl_.get())))); V_6289.bm_.set(t31);  };
        } else {
            V_6289.pl_.set((1.0 - 1.1e-7));;
        }
        z_3_9017 = (S_6288.ph_.get() - (i64f(m::floor(S_6288.ph_.get())) as f64));;
        V_6289.f_.set(z_3_9017);;
        V_6289.chi_.set(1.1e-7);;
        i_6_9022 = 0;;
        'l6: while (i_6_9022 < 3) {
            j_6291 = (((z_3_9017 - ((i_6_9022 as f64) * 0.022)) + 1.0) % 1.0);;
            if (j_6291 < 0.08) {
                V_6289.chi_.set(m::max(V_6289.chi_.get(), (1.0 - (j_6291 / 0.08))));;
            }
            i_6_9022 = i_6_9022 + 1;
        }
        {  let t32 = V_6289.lp_.get(); let t33 = (t32 * (1.0 + (0.16 * V_6289.chi_.get()))); V_6289.lp_.set(t33);  };
        {  let t34 = { let t35: f64 = (self.f_ss_877((V_6289.w_.r().get(5) + (V_6289.w_.r().get(11) * 0.9)), 0.3, 1.0) + 1.1e-7); let t36: f64 = (self.f_ss_877(V_6289.w_.r().get(6), 0.3, 1.0) + 1.1e-7); let t37: f64 = (self.f_ss_877(V_6289.w_.r().get(7), 0.3, 1.0) + 1.1e-7); let t38: f64 = (self.f_ss_877(V_6289.w_.r().get(8), 0.3, 1.0) + 1.1e-7); let t39: f64 = (self.f_ss_877(V_6289.w_.r().get(9), 0.3, 1.0) + 1.1e-7); R::new(S22 { r_: Cell::new(t35), d_: Cell::new(t36), h_: Cell::new(t37), l_: Cell::new(t38), s_: Cell::new(t39) }) }; V_6289.pr_.set(t34); };
        V_6289.wet_.set(m::min(0.9999, (V_6289.pr_.r().r_.get() + V_6289.pr_.r().d_.get())));;
        {  let t40 = (self.f_sm_876(S_6288.fg_.get()) + 1.1e-7); V_6289.hz_.set(t40); };
        V_6289.lc_.set([(255.0 + 1.1e-7), (206.0 + 1.1e-7), (124.0 + 1.1e-7)]);;
        {  let t41 = self.f_mx3_878(&V_6289.W1_.get(), &V_6289.s2_.get(), 0.4); V_6289.hc_.set(t41); };
        {  let t42 = (self.f_sm_876(S_6288.fr_.get()) + 1.1e-7); V_6289.cold_.set(t42); };
        return V_6289.clone();
    }

    fn f_place_906(&self, S_6306: &R<S6>, V_6307: &R<S9>) {
        let mut i_6308: i64 = 0;
        let mut q_6309: [f64; 4] = <[f64; 4]>::u();
        let mut P_6310: R<S17> = <R<S17>>::u();
        let mut th_6311: f64 = f64::NAN;
        let mut X_6312: f64 = f64::NAN;
        let mut Z_6313: f64 = f64::NAN;
        let mut p_6314: f64 = f64::NAN;
        let mut tr_6315: f64 = f64::NAN;
        let mut a_6316: f64 = f64::NAN;
        let mut q_3_9029: R<S17> = <R<S17>>::u();
        let mut P_3_9031: R<S17> = <R<S17>>::u();
        let mut th_3_9033: f64 = f64::NAN;
        let mut X_3_9035: f64 = f64::NAN;
        let mut Z_3_9037: f64 = f64::NAN;
        let mut p_3_9040: f64 = f64::NAN;
        tr_6315 = (0.12 * ((V_6307.w_.r().get(2) * 0.5) + V_6307.w_.r().get(11)));
        i_6308 = 0;;
        'l1: while (i_6308 < 4) {
            q_6309 = self.g_PLA_6019.get(i_6308);;
            P_6310 = S_6306.P_.r().get(i_6308);;
            th_6311 = (((-0.06) + (S_6306.ph_.get() * q_6309[2])) * 6.283185307179586);;
            X_6312 = (q_6309[0] * m::cos(th_6311));;
            Z_6313 = (q_6309[0] * m::sin(th_6311));;
            a_6316 = (((tr_6315 * (m::sin(((S_6306.t_.get() * (5.0 - ((i_6308 as f64) * 0.6))) + ((i_6308 * 2) as f64))) + (0.5 * m::sin(((S_6306.t_.get() * 3.1) + (i_6308 as f64)))))) * 0.8) * (0.5 + (0.5 * m::sin(((S_6306.gu_.get() * 1.1) + (i_6308 as f64))))));;
            p_6314 = (1.0 / (1.0 - (Z_6313 / 180.0)));;
            P_6310.th_.set(th_6311);;
            P_6310.X_.set(X_6312);;
            P_6310.z_.set(Z_6313);;
            P_6310.p_.set(p_6314);;
            P_6310.r_.set((q_6309[1] * p_6314));;
            P_6310.x_.set((71.0 + ((X_6312 + (a_6316 * 5.0)) * p_6314)));;
            P_6310.y_.set((25.0 + (((Z_6313 * 0.25) + (a_6316 * 9.0)) * p_6314)));;
            i_6308 = i_6308 + 1;
        }
        P_3_9031 = S_6306.P_.r().get(4);;
        q_3_9029 = S_6306.P_.r().get(2);;
        th_3_9033 = (((S_6306.ph_.get() * 13.0) * 6.283185307179586) + 1.0);;
        X_3_9035 = (q_3_9029.X_.get() + (9.4 * m::cos(th_3_9033)));;
        Z_3_9037 = (q_3_9029.z_.get() + (9.4 * m::sin(th_3_9033)));;
        p_3_9040 = (1.0 / (1.0 - (Z_3_9037 / 180.0)));;
        P_3_9031.X_.set(X_3_9035);;
        P_3_9031.z_.set(Z_3_9037);;
        P_3_9031.p_.set(p_3_9040);;
        P_3_9031.r_.set((1.75 * p_3_9040));;
        P_3_9031.x_.set((71.0 + (X_3_9035 * p_3_9040)));;
        P_3_9031.y_.set(((q_3_9029.y_.get() + (((Z_3_9037 - q_3_9029.z_.get()) * 0.16) * p_3_9040)) - 1.0));;
        P_3_9031.th_.set(th_3_9033);;
    }

    fn f_blot_907_0(&self, B_6317: &Ta<f32>, cx_6318: f64, cy_6319: i64, rx_6320: f64, ry_6321: f64, soft_6322: f64, a_6323: f64, wall_6324: i64) {
        let mut x_6325: i64 = 0;
        let mut y_6326: i64 = 0;
        let mut d_6327: f64 = f64::NAN;
        let mut p_6328: i64 = 0;
        let mut v_6329: f64 = f64::NAN;
        let mut y1_6330: i64 = 0;
        let mut y0_6331: i64 = 0;
        let mut rx_2_9041: f64 = f64::NAN;
        let mut ry_2_9042: f64 = f64::NAN;
        let mut v_2_9045: f64 = f64::NAN;
        y1_6330 = (if (wall_6324 != 0) { (46 - 1) } else { 63 });
        y0_6331 = (if (wall_6324 != 0) { 0 } else { 46 });
        rx_2_9041 = m::max(1.0, rx_6320);;
        ry_2_9042 = m::max(0.6, ry_6321);;
        y_6326 = y0_6331.max(i64f(m::floor((((cy_6319 as f64) - ry_2_9042) - soft_6322))));;
        'l1: while ((y_6326 as f64) <= m::min((y1_6330 as f64), (((cy_6319 as f64) + ry_2_9042) + soft_6322))) {
            x_6325 = 0.max(i64f(m::floor(((cx_6318 - rx_2_9041) - soft_6322))));;
            'l2: while ((x_6325 as f64) <= m::min(127.0, ((cx_6318 + rx_2_9041) + soft_6322))) {
                'c2: {
                    d_6327 = m::sqrt(((((((x_6325 as f64) + 0.5) - cx_6318) * (((x_6325 as f64) + 0.5) - cx_6318)) / (rx_2_9041 * rx_2_9041)) + (((((y_6326 as f64) + 0.5) - (cy_6319 as f64)) * (((y_6326 as f64) + 0.5) - (cy_6319 as f64))) / (ry_2_9042 * ry_2_9042))));;
                    v_6329 = ((((1.0 - d_6327) * m::min(rx_2_9041, ry_2_9042)) / soft_6322) + 0.5);;
                    if (v_6329 <= 0.0) {
                        break 'c2;
                    }
                    p_6328 = ((y_6326 * 128) + x_6325);;
                    v_2_9045 = ((if (v_6329 > 1.0) { 1.0 } else { v_6329 }) * a_6323);;
                    if (v_2_9045 > B_6317.get(p_6328)) {
                        B_6317.set(p_6328, v_2_9045);;
                    }
                }
                x_6325 = x_6325 + 1;
            }
            y_6326 = y_6326 + 1;
        }
    }

    fn f_blot_907_1(&self, B_6317: &Ta<f32>, cx_6318: f64, cy_6319: i64, rx_6320: f64, ry_6321: i64, soft_6322: f64, a_6323: f64, wall_6324: i64) {
        let mut x_6325: i64 = 0;
        let mut y_6326: i64 = 0;
        let mut d_6327: f64 = f64::NAN;
        let mut p_6328: i64 = 0;
        let mut v_6329: f64 = f64::NAN;
        let mut y1_6330: i64 = 0;
        let mut y0_6331: i64 = 0;
        let mut rx_2_9041: f64 = f64::NAN;
        let mut ry_2_9042: f64 = f64::NAN;
        let mut v_2_9045: f64 = f64::NAN;
        y1_6330 = (if (wall_6324 != 0) { (46 - 1) } else { 63 });
        y0_6331 = (if (wall_6324 != 0) { 0 } else { 46 });
        rx_2_9041 = m::max(1.0, rx_6320);;
        ry_2_9042 = m::max(0.6, (ry_6321 as f64));;
        y_6326 = y0_6331.max(i64f(m::floor((((cy_6319 as f64) - ry_2_9042) - soft_6322))));;
        'l1: while ((y_6326 as f64) <= m::min((y1_6330 as f64), (((cy_6319 as f64) + ry_2_9042) + soft_6322))) {
            x_6325 = 0.max(i64f(m::floor(((cx_6318 - rx_2_9041) - soft_6322))));;
            'l2: while ((x_6325 as f64) <= m::min(127.0, ((cx_6318 + rx_2_9041) + soft_6322))) {
                'c2: {
                    d_6327 = m::sqrt(((((((x_6325 as f64) + 0.5) - cx_6318) * (((x_6325 as f64) + 0.5) - cx_6318)) / (rx_2_9041 * rx_2_9041)) + (((((y_6326 as f64) + 0.5) - (cy_6319 as f64)) * (((y_6326 as f64) + 0.5) - (cy_6319 as f64))) / (ry_2_9042 * ry_2_9042))));;
                    v_6329 = ((((1.0 - d_6327) * m::min(rx_2_9041, ry_2_9042)) / soft_6322) + 0.5);;
                    if (v_6329 <= 0.0) {
                        break 'c2;
                    }
                    p_6328 = ((y_6326 * 128) + x_6325);;
                    v_2_9045 = ((if (v_6329 > 1.0) { 1.0 } else { v_6329 }) * a_6323);;
                    if (v_2_9045 > B_6317.get(p_6328)) {
                        B_6317.set(p_6328, v_2_9045);;
                    }
                }
                x_6325 = x_6325 + 1;
            }
            y_6326 = y_6326 + 1;
        }
    }

    fn f_blot_907_2(&self, B_6317: &Ta<f32>, cx_6318: f64, cy_6319: f64, rx_6320: f64, ry_6321: f64, soft_6322: f64, a_6323: f64, wall_6324: i64) {
        let mut x_6325: i64 = 0;
        let mut y_6326: i64 = 0;
        let mut d_6327: f64 = f64::NAN;
        let mut p_6328: i64 = 0;
        let mut v_6329: f64 = f64::NAN;
        let mut y1_6330: i64 = 0;
        let mut y0_6331: i64 = 0;
        let mut rx_2_9041: f64 = f64::NAN;
        let mut ry_2_9042: f64 = f64::NAN;
        let mut v_2_9045: f64 = f64::NAN;
        y1_6330 = (if (wall_6324 != 0) { (46 - 1) } else { 63 });
        y0_6331 = (if (wall_6324 != 0) { 0 } else { 46 });
        rx_2_9041 = m::max(1.0, rx_6320);;
        ry_2_9042 = m::max(0.6, ry_6321);;
        y_6326 = y0_6331.max(i64f(m::floor(((cy_6319 - ry_2_9042) - soft_6322))));;
        'l1: while ((y_6326 as f64) <= m::min((y1_6330 as f64), ((cy_6319 + ry_2_9042) + soft_6322))) {
            x_6325 = 0.max(i64f(m::floor(((cx_6318 - rx_2_9041) - soft_6322))));;
            'l2: while ((x_6325 as f64) <= m::min(127.0, ((cx_6318 + rx_2_9041) + soft_6322))) {
                'c2: {
                    d_6327 = m::sqrt(((((((x_6325 as f64) + 0.5) - cx_6318) * (((x_6325 as f64) + 0.5) - cx_6318)) / (rx_2_9041 * rx_2_9041)) + (((((y_6326 as f64) + 0.5) - cy_6319) * (((y_6326 as f64) + 0.5) - cy_6319)) / (ry_2_9042 * ry_2_9042))));;
                    v_6329 = ((((1.0 - d_6327) * m::min(rx_2_9041, ry_2_9042)) / soft_6322) + 0.5);;
                    if (v_6329 <= 0.0) {
                        break 'c2;
                    }
                    p_6328 = ((y_6326 * 128) + x_6325);;
                    v_2_9045 = ((if (v_6329 > 1.0) { 1.0 } else { v_6329 }) * a_6323);;
                    if (v_2_9045 > B_6317.get(p_6328)) {
                        B_6317.set(p_6328, v_2_9045);;
                    }
                }
                x_6325 = x_6325 + 1;
            }
            y_6326 = y_6326 + 1;
        }
    }

    fn f_blot_907_3(&self, B_6317: &Ta<f32>, cx_6318: i64, cy_6319: i64, rx_6320: i64, ry_6321: i64, soft_6322: i64, a_6323: f64, wall_6324: i64) {
        let mut x_6325: i64 = 0;
        let mut y_6326: i64 = 0;
        let mut d_6327: f64 = f64::NAN;
        let mut p_6328: i64 = 0;
        let mut v_6329: f64 = f64::NAN;
        let mut y1_6330: i64 = 0;
        let mut y0_6331: i64 = 0;
        let mut rx_2_9041: i64 = 0;
        let mut ry_2_9042: f64 = f64::NAN;
        let mut v_2_9045: f64 = f64::NAN;
        y1_6330 = (if (wall_6324 != 0) { (46 - 1) } else { 63 });
        y0_6331 = (if (wall_6324 != 0) { 0 } else { 46 });
        rx_2_9041 = 1.max(rx_6320);;
        ry_2_9042 = m::max(0.6, (ry_6321 as f64));;
        y_6326 = y0_6331.max(i64f(m::floor((((cy_6319 as f64) - ry_2_9042) - (soft_6322 as f64)))));;
        'l1: while ((y_6326 as f64) <= m::min((y1_6330 as f64), (((cy_6319 as f64) + ry_2_9042) + (soft_6322 as f64)))) {
            x_6325 = 0.max(((cx_6318 - rx_2_9041) - soft_6322));;
            'l2: while (x_6325 <= 127.min(((cx_6318 + rx_2_9041) + soft_6322))) {
                'c2: {
                    d_6327 = m::sqrt(((((((x_6325 as f64) + 0.5) - (cx_6318 as f64)) * (((x_6325 as f64) + 0.5) - (cx_6318 as f64))) / ((rx_2_9041 * rx_2_9041) as f64)) + (((((y_6326 as f64) + 0.5) - (cy_6319 as f64)) * (((y_6326 as f64) + 0.5) - (cy_6319 as f64))) / (ry_2_9042 * ry_2_9042))));;
                    v_6329 = ((((1.0 - d_6327) * m::min((rx_2_9041 as f64), ry_2_9042)) / (soft_6322 as f64)) + 0.5);;
                    if (v_6329 <= 0.0) {
                        break 'c2;
                    }
                    p_6328 = ((y_6326 * 128) + x_6325);;
                    v_2_9045 = ((if (v_6329 > 1.0) { 1.0 } else { v_6329 }) * a_6323);;
                    if (v_2_9045 > B_6317.get(p_6328)) {
                        B_6317.set(p_6328, v_2_9045);;
                    }
                }
                x_6325 = x_6325 + 1;
            }
            y_6326 = y_6326 + 1;
        }
    }

    fn f_armAt_909_0(&self, S_6343: &R<S6>, i_6344: i64, u_6345: f64) {
        let mut P_6346: R<S17> = <R<S17>>::u();
        let mut q_6347: [f64; 4] = <[f64; 4]>::u();
        let mut v_6348: f64 = f64::NAN;
        let mut h1_6349: f64 = f64::NAN;
        let mut h2_6350: f64 = f64::NAN;
        let mut e_6351: f64 = f64::NAN;
        let mut f_6352: f64 = f64::NAN;
        let mut Y_6353: f64 = f64::NAN;
        let mut X_6354: f64 = f64::NAN;
        let mut Z_6355: f64 = f64::NAN;
        P_6346 = S_6343.P_.r().get(i_6344);
        q_6347 = self.g_PLA_6019.get(i_6344);
        v_6348 = (1.0 - u_6345);
        h1_6349 = q_6347[3];
        h2_6350 = m::max((h1_6349 + 1.0), (q_6347[1] + 6.0));
        e_6351 = (q_6347[1] * 0.9);
        f_6352 = ((((((3.0 * v_6348) * v_6348) * u_6345) * 0.55) + ((((3.0 * v_6348) * u_6345) * u_6345) * 1.02)) + ((u_6345 * u_6345) * u_6345));
        Y_6353 = ((((((v_6348 * v_6348) * v_6348) * h1_6349) + ((((3.0 * v_6348) * v_6348) * u_6345) * h2_6350)) + ((((3.0 * v_6348) * u_6345) * u_6345) * h2_6350)) + (((u_6345 * u_6345) * u_6345) * e_6351));
        X_6354 = (P_6346.X_.get() * f_6352);
        Z_6355 = (P_6346.z_.get() * f_6352);
        self.g_AP_6039.set((1.0 / (1.0 - (Z_6355 / 180.0))));;
        self.g_AX_6037.set(((71.0 + (X_6354 * self.g_AP_6039.get())) + (((P_6346.x_.get() - 71.0) - (P_6346.X_.get() * P_6346.p_.get())) * u_6345)));;
        self.g_AY_6038.set(((25.0 + ((Y_6353 + (Z_6355 * 0.25)) * self.g_AP_6039.get())) + (((P_6346.y_.get() - 25.0) - ((P_6346.z_.get() * 0.25) * P_6346.p_.get())) * u_6345)));;
    }

    fn f_shadows_908(&self, S_6332: &R<S6>, V_6333: &R<S9>) {
        let l_g_SHW_6006 = self.g_SHW_6006.sl();
        let mut i_6334: i64 = 0;
        let mut P_6335: R<S17> = <R<S17>>::u();
        let mut k_6336: f64 = f64::NAN;
        let mut a_6337: f64 = f64::NAN;
        let mut j_6338: f64 = f64::NAN;
        let mut x_6339: f64 = f64::NAN;
        let mut y_6340: i64 = 0;
        let mut low_6341: f64 = f64::NAN;
        let mut hi_6342: f64 = f64::NAN;
        let mut i_2_9048: i64 = 0;
        let mut P_3_9050: R<S17> = <R<S17>>::u();
        let mut k_3_9052: f64 = f64::NAN;
        let mut j_3_9055: i64 = 0;
        let mut y_3_9057: f64 = f64::NAN;
        let mut y_4_9058: i64 = 0;
        let mut x_3_9060: i64 = 0;
        low_6341 = ((V_6333.du_.get() * V_6333.bm_.get()) + S_6332.fl_.get());
        hi_6342 = ((V_6333.dy_.get() + V_6333.ni_.get()) * V_6333.bm_.get());
        let _ = self.g_SHL_6005.fill(0.0, f64::NAN, f64::NAN);
        let _ = self.g_SHW_6006.fill(0.0, f64::NAN, f64::NAN);
        i_6334 = 0;;
        'l1: while (i_6334 < 5) {
            P_6335 = S_6332.P_.r().get(i_6334);;
            if (P_6335.z_.get() < -3.0) {
                k_6336 = (60.0 / (-P_6335.z_.get()));;
                if (k_6336 < 7.0) {
                    a_6337 = self.f_clamp_2_0(((7.0 - k_6336) / 3.5), 0, 1);;
                    j_6338 = (71.0 + ((P_6335.X_.get() * k_6336) * 0.74));;
                    y_6340 = (15 + ((i_6334 % 2) * 3));;
                    self.f_blot_907_0(&self.g_SHL_6005, j_6338, y_6340, (((P_6335.r_.get() / P_6335.p_.get()) * m::min(k_6336, 4.5)) * 0.74), (((P_6335.r_.get() / P_6335.p_.get()) * m::min(k_6336, 4.5)) * 0.74), (1.0 + (k_6336 * 0.35)), a_6337, 1);
                    if (i_6334 == 3) {
                        self.f_blot_907_0(&self.g_SHL_6005, j_6338, y_6340, (((P_6335.r_.get() / P_6335.p_.get()) * m::min(k_6336, 4.5)) * 1.35), 1.6, 1.2, a_6337, 1);
                    }
                    if (i_6334 < 4) {
                        self.f_blot_907_1(&self.g_SHL_6005, j_6338, (y_6340 + 26), (0.7 + (k_6336 * 0.3)), 24, (0.8 + (k_6336 * 0.2)), (a_6337 * 0.8), 1);
                    }
                }
            }
            k_3_9052 = 1.24;;
            y_3_9057 = (53.0 + (((P_6335.z_.get() * k_3_9052) * 0.25) / (1.0 - ((P_6335.z_.get() * k_3_9052) / 180.0))));;
            x_6339 = (71.0 + ((P_6335.X_.get() * k_3_9052) / (1.0 - ((P_6335.z_.get() * k_3_9052) / 180.0))));;
            if (y_3_9057 < 72.0) {
                self.f_blot_907_2(&self.g_SHL_6005, x_6339, y_3_9057, (P_6335.r_.get() * 1.25), (P_6335.r_.get() * 0.42), 1.6, 0.85, 0);
            }
            if ((hi_6342 > 0.05) && (y_3_9057 < 70.0)) {
                self.f_blot_907_2(&self.g_SHW_6006, (x_6339 + 9.0), (y_3_9057 + 2.0), (P_6335.r_.get() * 1.15), (P_6335.r_.get() * 0.45), 1.2, 0.8, 0);
            }
            if (low_6341 > 0.03) {
                self.f_blot_907_2(&self.g_SHW_6006, ((P_6335.x_.get() + 25.0) + (P_6335.z_.get() * 0.2)), (P_6335.y_.get() - 3.0), (P_6335.r_.get() * 1.05), (P_6335.r_.get() * 1.05), 1.1, 0.9, 1);
            }
            i_6334 = i_6334 + 1;
        }
        if (low_6341 > 0.03) {
            self.f_blot_907_3(&self.g_SHW_6006, (71 + 25), (20 - 2), 8, 8, 1, 0.9, 1);
            y_4_9058 = 26;;
            'l2: while (y_4_9058 < 46) {
                x_3_9060 = (71 + 23);;
                'l3: while (x_3_9060 < (71 + 27)) {
                    l_g_SHW_6006.set(((y_4_9058 * 128) + x_3_9060), 0.9);;
                    x_3_9060 = x_3_9060 + 1;
                }
                y_4_9058 = y_4_9058 + 1;
            }
            i_2_9048 = 0;;
            'l4: while (i_2_9048 < 4) {
                P_3_9050 = S_6332.P_.r().get(i_2_9048);;
                j_3_9055 = 1;;
                'l5: while (j_3_9055 < 14) {
                    self.f_armAt_909_0(&S_6332, i_2_9048, ((j_3_9055 as f64) / 14.0));
                    self.f_blot_907_2(&self.g_SHW_6006, ((self.g_AX_6037.get() + 25.0) + (((P_3_9050.z_.get() * 0.2) * (j_3_9055 as f64)) / 14.0)), (self.g_AY_6038.get() - 3.0), 0.8, 0.8, 0.9, 0.75, 1);
                    j_3_9055 = j_3_9055 + 1;
                }
                i_2_9048 = i_2_9048 + 1;
            }
        }
    }

    fn f_room_910(&self, S_6356: &R<S6>, V_6357: &R<S9>) {
        let l_g_SHL_6005 = self.g_SHL_6005.sl();
        let l_g_SHW_6006 = self.g_SHW_6006.sl();
        let l_g_TLM_5993 = self.g_TLM_5993.sl();
        let l_g_STK_6001 = self.g_STK_6001.sl();
        let l_g_DPM_5994 = self.g_DPM_5994.sl();
        let l_g_SNL_5995 = self.g_SNL_5995.sl();
        let l_g_LM_5992 = self.g_LM_5992.sl();
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut x_6358: i64 = 0;
        let mut y_6359: i64 = 0;
        let mut p_6360: i64 = 0;
        let mut q_6361: i64 = 0;
        let mut F_6362: Ta<u8> = <Ta<u8>>::u();
        let mut t_6363: f64 = f64::NAN;
        let mut lk_6364: f64 = f64::NAN;
        let mut sd_6365: f64 = f64::NAN;
        let mut la_6366: f64 = f64::NAN;
        let mut sl_6367: f64 = f64::NAN;
        let mut sw_6368: f64 = f64::NAN;
        let mut v_6369: f64 = f64::NAN;
        let mut r_6370: f64 = f64::NAN;
        let mut g_6371: f64 = f64::NAN;
        let mut bt_6373: f64 = f64::NAN;
        let mut bl_6374: f64 = f64::NAN;
        let mut e_6375: i64 = 0;
        let mut slx_6376: f64 = f64::NAN;
        let mut sh_6377: i64 = 0;
        let mut sf_6378: f64 = f64::NAN;
        let mut hi_6379: f64 = f64::NAN;
        let mut lo_6380: f64 = f64::NAN;
        let mut rip_6381: f64 = f64::NAN;
        let mut a_6382: f64 = f64::NAN;
        let mut fl_6383: f64 = f64::NAN;
        let mut fs_6384: f64 = f64::NAN;
        let mut snl_6385: f64 = f64::NAN;
        let mut pw_6386: f64 = f64::NAN;
        let mut cs_6387: f64 = f64::NAN;
        let mut mm_6388: f64 = f64::NAN;
        let mut Lr_6389: f64 = f64::NAN;
        let mut Lg_6390: f64 = f64::NAN;
        let mut Lb_6391: f64 = f64::NAN;
        let mut W0_6392: Arr<f64> = <Arr<f64>>::u();
        let mut W1_6393: Arr<f64> = <Arr<f64>>::u();
        let mut T0_6394: Arr<f64> = <Arr<f64>>::u();
        let mut T1_6395: Arr<f64> = <Arr<f64>>::u();
        let mut A_6396: Arr<f64> = <Arr<f64>>::u();
        let mut B_6397: Arr<f64> = <Arr<f64>>::u();
        let mut c0_6398: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6399: Arr<f64> = <Arr<f64>>::u();
        let mut rk_6400: i64 = 0;
        let mut br_6401: f64 = f64::NAN;
        let mut bg_6402: f64 = f64::NAN;
        let mut bb_6403: f64 = f64::NAN;
        let mut e_2_9072: f64 = f64::NAN;
        let mut a_2_9075: f64 = f64::NAN;
        let mut r_3_9081: f64 = f64::NAN;
        F_6362 = self.g_fb_5.clone();
        t_6363 = S_6356.t_.get();
        lk_6364 = (V_6357.lp_.get() * (((0.2 * V_6357.dy_.get()) + (0.52 * V_6357.du_.get())) + (0.72 * V_6357.ni_.get())));
        sd_6365 = (V_6357.lp_.get() * (((0.24 * V_6357.dy_.get()) + (0.3 * V_6357.du_.get())) + (0.37 * V_6357.ni_.get())));
        la_6366 = (V_6357.lp_.get() * (((0.42 * V_6357.dy_.get()) + (0.8 * V_6357.du_.get())) + (1.05 * V_6357.ni_.get())));
        slx_6376 = (5.0 * m::sin(((t_6363 * 0.13) + 0.5)));
        sh_6377 = i64f(m::floor(slx_6376));
        sf_6378 = (slx_6376 - (sh_6377 as f64));
        hi_6379 = ((((V_6357.dy_.get() * 0.62) + (V_6357.ni_.get() * 0.9)) * V_6357.bm_.get()) * 0.5);
        lo_6380 = ((V_6357.du_.get() * V_6357.bm_.get()) * 0.4);
        rip_6381 = ((V_6357.wet_.get() * 0.75) + (V_6357.pr_.r().l_.get() * 0.4));
        fl_6383 = (S_6356.fl_.get() * ((V_6357.w_.r().get(10) * (((0.13 * V_6357.dy_.get()) + (0.24 * V_6357.du_.get())) + (0.3 * V_6357.ni_.get()))) + (V_6357.w_.r().get(11) * 0.16)));
        fs_6384 = (S_6356.fl_.get() * 0.3);
        snl_6385 = (self.f_sm_876(S_6356.sn_.get()) * (((0.7 * V_6357.dy_.get()) + (0.3 * V_6357.du_.get())) + (0.3 * V_6357.ni_.get())));
        pw_6386 = V_6357.w_.r().get(1);
        Lr_6389 = V_6357.lc_.get()[0];
        Lg_6390 = V_6357.lc_.get()[1];
        Lb_6391 = V_6357.lc_.get()[2];
        W0_6392 = V_6357.W0_.get();
        W1_6393 = V_6357.W1_.get();
        T0_6394 = V_6357.T0_.get();
        T1_6395 = V_6357.T1_.get();
        A_6396 = V_6357.A_.get();
        B_6397 = V_6357.B_.get();
        rk_6400 = i64f(m::floor((S_6356.rr_.get() * 34.0)));
        y_6359 = 0;;
        'l1: while (y_6359 < 64) {
            v_6369 = (if (y_6359 < 46) { ((y_6359 as f64) / 46.0) } else { (((y_6359 - 46) as f64) / ((64 - 46) as f64)) });;
            c0_6398 = (if (y_6359 < 46) { W0_6392.clone() } else { T0_6394.clone() });;
            c1_6399 = (if (y_6359 < 46) { W1_6393.clone() } else { T1_6395.clone() });;
            br_6401 = (c0_6398.get(0) + ((c1_6399.get(0) - c0_6398.get(0)) * v_6369));
            bg_6402 = (c0_6398.get(1) + ((c1_6399.get(1) - c0_6398.get(1)) * v_6369));
            bb_6403 = (c0_6398.get(2) + ((c1_6399.get(2) - c0_6398.get(2)) * v_6369));
            if (y_6359 == 46) {
                br_6401 = (br_6401 * 1.12);;
                bg_6402 = (bg_6402 * 1.12);;
                bb_6403 = (bb_6403 * 1.12);;
            }
            x_6358 = 0;; p_6360 = (y_6359 * 128);; q_6361 = (p_6360 * 3);;
            'l2: while (x_6358 < 128) {
                sl_6367 = l_g_SHL_6005.get(p_6360);;
                sw_6368 = l_g_SHW_6006.get(p_6360);;
                e_6375 = (x_6358 - sh_6377);;
                bt_6373 = (if (((y_6359 >= (46 - 3)) && (e_6375 >= 1)) && (e_6375 < 128)) { ((l_g_TLM_5993.get((p_6360 - sh_6377)) * (1.0 - sf_6378)) + (l_g_TLM_5993.get(((p_6360 - sh_6377) - 1)) * sf_6378)) } else { 0.0 });;
                a_6382 = 1.0;;
                if (rip_6381 > 0.02) {
                    a_2_9075 = l_g_STK_6001.get(((i32i(((y_6359 * 5) - rk_6400)) & i32i(255)) + (i64f(m::floor(((((x_6358 as f64) * 0.62) + ((y_6359 as f64) * 0.2)) % 40.0))) * 256)));;
                    a_6382 = (1.0 - (rip_6381 * self.f_clamp_2_0((0.5 + (a_2_9075 * 4.0)), 0, 1)));;
                }
                mm_6388 = (((l_g_DPM_5994.get(p_6360) * lo_6380) * a_6382) * (1.0 - (sw_6368 * 0.85)));;
                bl_6374 = (((if (y_6359 >= (46 - 3)) { (bt_6373 * hi_6379) } else { 0.0 }) * a_6382) + (mm_6388 * 0.5));;
                bl_6374 = (bl_6374 * (1.0 - (sw_6368 * 0.5)));;
                bl_6374 = (bl_6374 + (l_g_SNL_5995.get(p_6360) * snl_6385));;
                cs_6387 = 1.0;;
                if (pw_6386 > 0.02) {
                    cs_6387 = (1.0 - (((pw_6386 * 0.22) * V_6357.dy_.get()) * self.f_clamp_2_0((0.5 + (1.6 * m::sin(((((x_6358 as f64) * 0.035) - (t_6363 * 0.52)) + 1.0)))), 0, 1)));;
                }
                if (rip_6381 > 0.02) {
                    cs_6387 = (cs_6387 * (1.0 - ((1.0 - a_6382) * ((V_6357.pr_.r().d_.get() * 0.16) + (V_6357.pr_.r().r_.get() * 0.1)))));;
                }
                e_2_9072 = (l_g_LM_5992.get(p_6360) * (1.0 - (sl_6367 * 0.8)));;
                if (l_g_REG_5991.geti(p_6360) != 1) {
                    r_6370 = (((1.0 - (sd_6365 * sl_6367)) * cs_6387) * (1.0 - (fs_6384 * sw_6368)));;
                    F_6362.set(q_6361, m::min(255.0, ((((br_6401 * r_6370) + ((Lr_6389 * e_2_9072) * lk_6364)) + (B_6397.get(0) * bl_6374)) + ((190.0 * fl_6383) * (1.0 - sw_6368)))));;
                    F_6362.set((q_6361 + 1), m::min(255.0, ((((bg_6402 * r_6370) + (((Lg_6390 * e_2_9072) * lk_6364) * 0.86)) + (B_6397.get(1) * bl_6374)) + ((186.0 * fl_6383) * (1.0 - sw_6368)))));;
                    F_6362.set((q_6361 + 2), m::min(255.0, ((((bb_6403 * r_6370) + (((Lb_6391 * e_2_9072) * lk_6364) * 0.62)) + (B_6397.get(2) * bl_6374)) + ((236.0 * fl_6383) * (1.0 - sw_6368)))));;
                    if (mm_6388 > 0.01) {
                        g_6371 = (mm_6388 * 1.5);;
                        { let t0 = q_6361; let t1 = F_6362.geti(t0); let t2 = ((t1 as f64) + ((B_6397.get(0) - (F_6362.geti(q_6361) as f64)) * g_6371)); F_6362.set(t0, t2);  };
                        { let t3 = (q_6361 + 1); let t4 = F_6362.geti(t3); let t5 = ((t4 as f64) + ((B_6397.get(1) - (F_6362.geti((q_6361 + 1)) as f64)) * g_6371)); F_6362.set(t3, t5);  };
                        { let t6 = (q_6361 + 2); let t7 = F_6362.geti(t6); let t8 = ((t7 as f64) + ((B_6397.get(2) - (F_6362.geti((q_6361 + 2)) as f64)) * g_6371)); F_6362.set(t6, t8);  };
                    }
                }
                r_3_9081 = (cs_6387 * (1.0 - ((0.25 * sl_6367) * V_6357.lp_.get())));;
                l_g_LB_6004.set(q_6361, (((((A_6396.get(0) * r_3_9081) + ((Lr_6389 * e_2_9072) * la_6366)) + ((B_6397.get(0) * bl_6374) * 1.1)) + (150.0 * fl_6383)) / 255.0));;
                l_g_LB_6004.set((q_6361 + 1), (((((A_6396.get(1) * r_3_9081) + ((Lg_6390 * e_2_9072) * la_6366)) + ((B_6397.get(1) * bl_6374) * 1.1)) + (150.0 * fl_6383)) / 255.0));;
                l_g_LB_6004.set((q_6361 + 2), (((((A_6396.get(2) * r_3_9081) + (((Lb_6391 * e_2_9072) * la_6366) * 0.9)) + ((B_6397.get(2) * bl_6374) * 1.1)) + (190.0 * fl_6383)) / 255.0));;
                x_6358 = x_6358 + 1; p_6360 = p_6360 + 1; q_6361 = (q_6361 + 3);;
            }
            y_6359 = y_6359 + 1;
        }
    }

    fn f_hx_880(&self, s_6147: [f64; 3]) -> Arr<f64> {
        let mut c_6148: [f64; 3] = <[f64; 3]>::u();
        c_6148 = self.f_C_1(s_6147);
        return Arr::<f64>::of(vec![(c_6148[0] + 1.1e-7), (c_6148[1] + 1.1e-7), (c_6148[2] + 1.1e-7)]);
    }

    fn f_mul3_879(&self, a_6145: &Arr<f64>, b_6146: &Arr<f64>) -> Arr<f64> {
        return Arr::<f64>::of(vec![(((a_6145.get(0) * b_6146.get(0)) / 255.0) + 1.1e-7), (((a_6145.get(1) * b_6146.get(1)) / 255.0) + 1.1e-7), (((a_6145.get(2) * b_6146.get(2)) / 255.0) + 1.1e-7)]);
    }

    fn f_pt_885(&self, p_6173: i64, r_6174: f64, g_6175: f64, b_6176: f64, a_6177: f64) {
        let mut p_6173 = p_6173;
        let mut F_6178: Ta<u8> = <Ta<u8>>::u();
        let mut v_6179: f64 = f64::NAN;
        let mut v_2_8979: f64 = f64::NAN;
        let mut v_3_8980: f64 = f64::NAN;
        F_6178 = self.g_fb_5.clone();
        p_6173 = (p_6173 * 3);;
        v_6179 = ((F_6178.geti(p_6173) as f64) + ((r_6174 - (F_6178.geti(p_6173) as f64)) * a_6177));;
        F_6178.set(p_6173, (if (v_6179 > 255.0) { 255.0 } else { v_6179 }));;
        v_2_8979 = ((F_6178.geti((p_6173 + 1)) as f64) + ((g_6175 - (F_6178.geti((p_6173 + 1)) as f64)) * a_6177));;
        F_6178.set((p_6173 + 1), (if (v_2_8979 > 255.0) { 255.0 } else { v_2_8979 }));;
        v_3_8980 = ((F_6178.geti((p_6173 + 2)) as f64) + ((b_6176 - (F_6178.geti((p_6173 + 2)) as f64)) * a_6177));;
        F_6178.set((p_6173 + 2), (if (v_3_8980 > 255.0) { 255.0 } else { v_3_8980 }));;
    }

    fn f_raw_887_0(&self, x_6187: f64, y_6188: f64, c_6189: &Arr<f64>, a_6190: f64) {
        let mut x_2_8983: i64 = 0;
        let mut y_2_8984: i64 = 0;
        x_2_8983 = i64f(m::floor(x_6187));;
        y_2_8984 = i64f(m::floor(y_6188));;
        if ((((x_2_8983 < 0) || (x_2_8983 > 127)) || (y_2_8984 < 0)) || (y_2_8984 > 63)) {
            return;
        }
        self.f_pt_885(((y_2_8984 * 128) + x_2_8983), c_6189.get(0), c_6189.get(1), c_6189.get(2), a_6190);
    }

    fn f_add_888(&self, x_6191: f64, y_6192: f64, c_6193: [f64; 3], a_6194: f64) {
        let mut q_6195: i64 = 0;
        let mut F_6196: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_8985: i64 = 0;
        let mut y_2_8986: i64 = 0;
        x_2_8985 = i64f(m::floor(x_6191));;
        y_2_8986 = i64f(m::floor(y_6192));;
        if ((((x_2_8985 < 0) || (x_2_8985 > 127)) || (y_2_8986 < 0)) || (y_2_8986 > 63)) {
            return;
        }
        q_6195 = (((y_2_8986 * 128) + x_2_8985) * 3);
        F_6196 = self.g_fb_5.clone();
        F_6196.set(q_6195, m::min(255.0, ((F_6196.geti(q_6195) as f64) + (c_6193[0] * a_6194))));;
        F_6196.set((q_6195 + 1), m::min(255.0, ((F_6196.geti((q_6195 + 1)) as f64) + (c_6193[1] * a_6194))));;
        F_6196.set((q_6195 + 2), m::min(255.0, ((F_6196.geti((q_6195 + 2)) as f64) + (c_6193[2] * a_6194))));;
    }

    fn f_chart_911(&self, S_6404: &R<S6>, V_6405: &R<S9>) {
        let l_g_CHA_5996 = self.g_CHA_5996.sl();
        let l_g_SHL_6005 = self.g_SHL_6005.sl();
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut p_6408: i64 = 0;
        let mut c_6409: Arr<f64> = <Arr<f64>>::u();
        let mut i_6410: i64 = 0;
        let mut j_6411: i64 = 0;
        let mut k_6412: i64 = 0;
        let mut a_6413: f64 = f64::NAN;
        let mut u_6414: [f64; 2] = <[f64; 2]>::u();
        let mut d_6415: [f64; 2] = <[f64; 2]>::u();
        let mut X_6416: f64 = f64::NAN;
        let mut Y_6417: f64 = f64::NAN;
        let mut c_2_9083: [f64; 3] = <[f64; 3]>::u();
        let mut a_2_9084: f64 = f64::NAN;
        let mut p_2_9085: i64 = 0;
        let mut i_2_9086: i64 = 0;
        let mut u_3_9089: f64 = f64::NAN;
        let mut d_3_9091: f64 = f64::NAN;
        let mut k_3_9093: f64 = f64::NAN;
        c_6409 = self.f_mx3_878(&self.f_mul3_879(&self.f_hx_880([255.0, 240.0, 184.0]), &V_6405.A_.get()), &Arr::<f64>::of(vec![254.0001, 226.0001, 150.0001]), (0.3 + (0.3 * V_6405.dk_.get())));
        a_6413 = (0.5 + (0.5 * V_6405.chi_.get()));
        if (V_6405.hz_.get() > 0.0) {
            a_6413 = (a_6413 * (1.0 - (V_6405.hz_.get() * 0.7)));;
        }
        p_6408 = ((128 * 46) - 1);;
        'l1: while (p_6408 >= 0) {
            if (l_g_CHA_5996.get(p_6408) > 0.0) {
                self.f_pt_885(p_6408, c_6409.get(0), c_6409.get(1), c_6409.get(2), ((l_g_CHA_5996.get(p_6408) * a_6413) * (1.0 - (0.5 * l_g_SHL_6005.get(p_6408)))));
            }
            p_6408 = p_6408 - 1;
        }
        i_6410 = 0;;
        'l2: while (i_6410 < self.g_CON_6007.len()) {
            j_6411 = 0;;
            'l3: while (j_6411 < self.g_CON_6007.at(i_6410).len()) {
                u_6414 = self.g_CON_6007.at(i_6410).get(j_6411);;
                if (j_6411 != 0) {
                    d_6415 = self.g_CON_6007.at(i_6410).get((j_6411 - 1));;
                    k_6412 = 1;;
                    'l4: while (k_6412 < 8) {
                        self.f_raw_887_0(((d_6415[0] + (((u_6414[0] - d_6415[0]) * (k_6412 as f64)) / 8.0)) + 0.5), ((d_6415[1] + (((u_6414[1] - d_6415[1]) * (k_6412 as f64)) / 8.0)) + 0.5), &c_6409, (0.3 * a_6413));
                        k_6412 = k_6412 + 1;
                    }
                }
                self.f_raw_887_0(u_6414[0], u_6414[1], &c_6409, ((1.0 * a_6413) + 0.1));
                if ((j_6411 % 2) != 0) {
                    self.f_raw_887_0((u_6414[0] + 1.0), u_6414[1], &c_6409, (0.8 * a_6413));
                    self.f_raw_887_0(u_6414[0], (u_6414[1] + 1.0), &c_6409, (0.8 * a_6413));
                    self.f_raw_887_0((u_6414[0] + 1.0), (u_6414[1] + 1.0), &c_6409, (0.8 * a_6413));
                }
                j_6411 = j_6411 + 1;
            }
            i_6410 = i_6410 + 1;
        }
        a_2_9084 = (V_6405.ni_.get() * ((0.75 * ((V_6405.w_.r().get(0) + V_6405.w_.r().get(1)) + V_6405.w_.r().get(2))) + (0.45 * (V_6405.w_.r().get(3) + V_6405.w_.r().get(10)))));;
        if (a_2_9084 < 0.03) {
            return;
        }
        a_2_9084 = (a_2_9084 * 1.25);;
        c_2_9083 = [254.0001, 206.0001, 112.0001];;
        i_2_9086 = 0;;
        'l5: while (i_2_9086 < 150) {
            'c5: {
                d_3_9091 = (15.0 + (60.0 * m::sqrt(((((i_2_9086 as f64) + 0.3) + (0.5 * self.f_hsh_622_0(((i_2_9086 as f64) * 3.7)))) / 150.0))));;
                u_3_9089 = ((((i_2_9086 as f64) * 2.4) + (0.3 * self.f_hsh_622_0(((i_2_9086 as f64) * 9.1)))) + (S_6404.t_.get() * 0.035));;
                X_6416 = (71.0 + ((d_3_9091 * m::cos(u_3_9089)) * 1.15));;
                Y_6417 = (20.0 + ((d_3_9091 * m::sin(u_3_9089)) * 0.95));;
                if ((((X_6416 < 0.0) || (X_6416 > 126.0)) || (Y_6417 < 0.0)) || (Y_6417 > ((46 - 2) as f64))) {
                    break 'c5;
                }
                p_2_9085 = ((i64f(m::floor(Y_6417)) * 128) + i64f(m::floor(X_6416)));;
                if ((l_g_REG_5991.geti(p_2_9085) == 1) || (l_g_REG_5991.geti(p_2_9085) == 2)) {
                    break 'c5;
                }
                k_3_9093 = ((a_2_9084 * (1.0 - (0.9 * l_g_SHL_6005.get(p_2_9085)))) * (0.45 + (0.5 * self.f_hsh_622_1((i_2_9086 * 5)))));;
                self.f_add_888(X_6416, Y_6417, c_2_9083, k_3_9093);
                if ((i_2_9086 % 3) == 0) {
                    self.f_add_888((X_6416 + 1.0), Y_6417, c_2_9083, (k_3_9093 * 0.7));
                }
            }
            i_2_9086 = i_2_9086 + 1;
        }
    }

    fn f_tones_913(&self, n_6423: i64, V_6424: &R<S9>) -> Arr<Arr<f64>> {
        let mut o_6425: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6426: i64 = 0;
        o_6425 = Arr::<Arr<f64>>::of(vec![]);
        i_6426 = 0;
        'l1: while (i_6426 < 5) {
            let _ = o_6425.clone().push(self.f_mx3_878(&self.f_mx3_878(&self.g_CTO_6027.at((n_6423 * 1)).at(0).get(i_6426), &self.g_CTO_6027.at(n_6423).at(1).get(i_6426), (V_6424.du_.get() / ((V_6424.dy_.get() + V_6424.du_.get()) + 1.1e-7))), &self.g_CTO_6027.at(n_6423).at(2).get(i_6426), V_6424.ni_.get()));
            i_6426 = i_6426 + 1;
        }
        return o_6425.clone();
    }

    fn f_nt1_882(&self, x_6159: f64, s_6160: i64) -> f64 {
        let mut X_6161: i64 = 0;
        let mut u_6162: f64 = f64::NAN;
        let mut a_6163: f64 = f64::NAN;
        let mut b_6164: f64 = f64::NAN;
        let mut u_2_8963: f64 = f64::NAN;
        X_6161 = i64f(m::floor(x_6159));
        u_6162 = (x_6159 - (X_6161 as f64));
        u_2_8963 = ((u_6162 * u_6162) * (3.0 - (2.0 * u_6162)));;
        a_6163 = self.f_hsh_622_1((X_6161 + (s_6160 * 31)));
        b_6164 = self.f_hsh_622_1(((X_6161 + 1) + (s_6160 * 31)));
        return (a_6163 + ((b_6164 - a_6163) * u_2_8963));
    }

    fn f_skyfill_914(&self, S_6427: &R<S6>, V_6428: &R<S9>) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let l_g_STK_6001 = self.g_STK_6001.sl();
        let mut x_6429: i64 = 0;
        let mut y_6430: i64 = 0;
        let mut p_6431: i64 = 0;
        let mut F_6432: Ta<u8> = <Ta<u8>>::u();
        let mut v_6433: f64 = f64::NAN;
        let mut c_6434: Arr<f64> = <Arr<f64>>::u();
        let mut d_6435: Arr<f64> = <Arr<f64>>::u();
        let mut r_6436: f64 = f64::NAN;
        let mut g_6437: f64 = f64::NAN;
        let mut b_6438: f64 = f64::NAN;
        let mut n_6439: f64 = f64::NAN;
        let mut st_6440: f64 = f64::NAN;
        let mut cx_6441: i64 = 0;
        let mut so_6442: f64 = f64::NAN;
        let mut dw_6443: f64 = f64::NAN;
        let mut sw_6444: f64 = f64::NAN;
        let mut T_6445: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut h_6446: f64 = f64::NAN;
        let mut fl_6447: f64 = f64::NAN;
        let mut v_2_9098: f64 = f64::NAN;
        let mut n_2_9107: f64 = f64::NAN;
        let mut n_3_9108: f64 = f64::NAN;
        let mut n_4_9109: Arr<f64> = <Arr<f64>>::u();
        let mut n_5_9110: f64 = f64::NAN;
        let mut h_3_9113: f64 = f64::NAN;
        F_6432 = self.g_fb_5.clone();
        st_6440 = V_6428.st_.get();
        cx_6441 = i64f(m::floor(S_6427.cx_.get()));
        so_6442 = self.f_ss_877(V_6428.w_.r().get(11), 0.1, 0.9);
        dw_6443 = self.f_ss_877(V_6428.w_.r().get(6), 0.1, 0.9);
        sw_6444 = self.f_ss_877(V_6428.w_.r().get(2), 0.1, 0.9);
        T_6445 = (if (so_6442 > 0.01) { self.f_tones_913(2, &V_6428) } else { (if (dw_6443 > 0.01) { self.f_tones_913(3, &V_6428) } else { <Arr<Arr<f64>>>::u() }) });
        fl_6447 = (S_6427.fl_.get() * ((V_6428.w_.r().get(10) * 0.22) + (V_6428.w_.r().get(11) * 0.35)));
        y_6430 = 0;;
        'l1: while (y_6430 < 41) {
            v_6433 = ((y_6430 as f64) / 36.0);;
            if (v_6433 > 1.0) {
                v_6433 = 1.0;;
            }
            c_6434 = (if (v_6433 < 0.5) { V_6428.s0_.get() } else { V_6428.s1_.get() });;
            d_6435 = (if (v_6433 < 0.5) { V_6428.s1_.get() } else { V_6428.s2_.get() });;
            v_2_9098 = (if (v_6433 < 0.5) { (v_6433 * 2.0) } else { ((v_6433 * 2.0) - 1.0) });;
            r_6436 = (c_6434.get(0) + ((d_6435.get(0) - c_6434.get(0)) * v_2_9098));;
            g_6437 = (c_6434.get(1) + ((d_6435.get(1) - c_6434.get(1)) * v_2_9098));;
            b_6438 = (c_6434.get(2) + ((d_6435.get(2) - c_6434.get(2)) * v_2_9098));;
            x_6429 = 4;;
            'l2: while (x_6429 < 52) {
                'c2: {
                    p_6431 = ((y_6430 * 128) + x_6429);;
                    if (l_g_REG_5991.geti(p_6431) != 1) {
                        break 'c2;
                    }
                    n_6439 = (1.0 + ((st_6440 * l_g_STK_6001.get((((if (y_6430 < 40) { y_6430 } else { 39 }) * 256) + (i32i((x_6429 + cx_6441)) & i32i(255))))) * 1.1));;
                    { let t0 = (p_6431 * 3); let t1 = self.f_clamp_2_0(((r_6436 * n_6439) + (210.0 * fl_6447)), 0, 255); F_6432.set(t0, t1); };
                    { let t2 = ((p_6431 * 3) + 1); let t3 = self.f_clamp_2_0(((g_6437 * n_6439) + (200.0 * fl_6447)), 0, 255); F_6432.set(t2, t3); };
                    { let t4 = ((p_6431 * 3) + 2); let t5 = self.f_clamp_2_0(((b_6438 * n_6439) + (240.0 * fl_6447)), 0, 255); F_6432.set(t4, t5); };
                    if (sw_6444 > 0.01) {
                        n_2_9107 = l_g_STK_6001.get(((((i32f((((y_6430 as f64) * 1.3) + 7.0)) | i32i(0)) % 40) * 256) + (i32i((i64f(m::floor(((x_6429 as f64) * 0.7))) + i64f(m::floor((S_6427.cx_.get() * 0.8))))) & i32i(255))));;
                        if (n_2_9107 > 0.13) {
                            self.f_pt_885(p_6431, (255.0 * (1.0 - (0.5 * V_6428.ni_.get()))), (250.0 * ((1.0 - (0.4 * V_6428.ni_.get())) - (0.2 * V_6428.du_.get()))), (250.0 * ((1.0 - (0.15 * V_6428.ni_.get())) - (0.4 * V_6428.du_.get()))), (sw_6444 * (if (n_2_9107 > 0.2) { 0.8 } else { 0.45 })));
                        }
                    }
                    if (so_6442 > 0.01) {
                        h_6446 = ((((27.0 + (5.0 * m::sin((((x_6429 as f64) * 0.09) + (S_6427.t_.get() * 0.05))))) - (((x_6429 - 4) as f64) * 0.16)) + (3.0 * (self.f_nt1_882((((x_6429 + cx_6441) as f64) * 0.28), 3) - 0.5))) - ((1.0 - so_6442) * 34.0));;
                        if ((y_6430 as f64) < h_6446) {
                            n_3_9108 = ((((l_g_STK_6001.get((((i64f(m::floor((((y_6430 as f64) * 0.8) + ((x_6429 as f64) * 0.3)))) % 40) * 256) + (i32i((i64f(m::floor(((x_6429 as f64) * 0.8))) + cx_6441)) & i32i(255)))) * 1.3) + 0.42) - (if ((h_6446 - (y_6430 as f64)) < 4.0) { 0.3 } else { 0.0 })) + (if (y_6430 < 7) { (-0.1) } else { 0.0 }));;
                            n_4_9109 = (if (n_3_9108 < 0.15) { T_6445.get(0) } else { (if (n_3_9108 > 0.75) { T_6445.get(3) } else { (if (n_3_9108 > 0.45) { self.f_mx3_878(&T_6445.get(1), &T_6445.get(3), ((n_3_9108 - 0.45) * 3.3)) } else { self.f_mx3_878(&T_6445.get(0), &T_6445.get(1), ((n_3_9108 - 0.15) * 3.3)) }) }) });;
                            self.f_pt_885(p_6431, m::min(255.0, (n_4_9109.get(0) + (150.0 * fl_6447))), m::min(255.0, (n_4_9109.get(1) + (150.0 * fl_6447))), m::min(255.0, (n_4_9109.get(2) + (160.0 * fl_6447))), 1.0);
                        }
                    }
                    if (((dw_6443 > 0.01) && T_6445.clone().some()) && (so_6442 < 0.01)) {
                        h_3_9113 = self.f_nt1_882((((x_6429 as f64) + (S_6427.cx_.get() * 0.3)) * 0.33), 5);;
                        n_5_9110 = ((20.0 + (20.0 * h_3_9113)) - ((1.0 - dw_6443) * 44.0));;
                        if ((y_6430 as f64) < n_5_9110) {
                            self.g_c1x_6087.set(T_6445.get((if (h_3_9113 > 0.55) { 0 } else { 1 })));;
                            self.f_pt_885(p_6431, self.g_c1x_6087.r().get(0), self.g_c1x_6087.r().get(1), self.g_c1x_6087.r().get(2), (0.55 * (1.0 - ((y_6430 as f64) / (n_5_9110 + 8.0)))));
                        }
                    }
                }
                x_6429 = x_6429 + 1;
            }
            y_6430 = y_6430 + 1;
        }
    }

    fn f_wp_912_0(&self, x_6418: i64, y_6419: i64, c_6420: [f64; 3], a_6421: f64) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut p_6422: i64 = 0;
        let mut x_2_9096: i64 = 0;
        let mut y_2_9097: i64 = 0;
        x_2_9096 = x_6418;;
        y_2_9097 = y_6419;;
        if ((((x_2_9096 < 4) || (x_2_9096 >= 52)) || (y_2_9097 < 0)) || (y_2_9097 >= 41)) {
            return;
        }
        p_6422 = ((y_2_9097 * 128) + x_2_9096);
        if (l_g_REG_5991.geti(p_6422) == 1) {
            self.f_pt_885(p_6422, c_6420[0], c_6420[1], c_6420[2], a_6421);
        }
    }

    fn f_wp_912_1(&self, x_6418: f64, y_6419: f64, c_6420: [f64; 3], a_6421: f64) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut p_6422: i64 = 0;
        let mut x_2_9096: i64 = 0;
        let mut y_2_9097: i64 = 0;
        x_2_9096 = i64f(m::floor(x_6418));;
        y_2_9097 = i64f(m::floor(y_6419));;
        if ((((x_2_9096 < 4) || (x_2_9096 >= 52)) || (y_2_9097 < 0)) || (y_2_9097 >= 41)) {
            return;
        }
        p_6422 = ((y_2_9097 * 128) + x_2_9096);
        if (l_g_REG_5991.geti(p_6422) == 1) {
            self.f_pt_885(p_6422, c_6420[0], c_6420[1], c_6420[2], a_6421);
        }
    }

    fn f_bodies_915(&self, S_6449: &R<S6>, V_6450: &R<S9>) {
        let mut open_6451: f64 = f64::NAN;
        let mut x_6452: i64 = 0;
        let mut y_6453: i64 = 0;
        let mut d_6454: f64 = f64::NAN;
        let mut a_6455: f64 = f64::NAN;
        let mut my_6456: f64 = f64::NAN;
        let mut y_3_9116: i64 = 0;
        let mut x_3_9118: i64 = 0;
        let mut x_4_9119: i64 = 0;
        let mut d_3_9121: f64 = f64::NAN;
        open_6451 = (((V_6450.w_.r().get(0) + V_6450.w_.r().get(2)) + (V_6450.w_.r().get(1) * 0.9)) + (V_6450.w_.r().get(7) * 0.7));
        if ((V_6450.du_.get() > 0.02) && (open_6451 > 0.1)) {
            my_6456 = ((30.0 + (12.0 * (1.0 - self.f_sm_876((open_6451 * 1.3))))) + (12.0 * (1.0 - V_6450.du_.get())));;
            y_6453 = 18;;
            'l1: while (y_6453 < 40) {
                x_6452 = 4;;
                'l2: while (x_6452 < 34) {
                    d_6454 = m::sqrt((((((x_6452 as f64) + 0.5) - 14.0) * (((x_6452 as f64) + 0.5) - 14.0)) + ((((y_6453 as f64) + 0.5) - my_6456) * (((y_6453 as f64) + 0.5) - my_6456))));;
                    if (d_6454 < 4.6) {
                        self.f_wp_912_0(x_6452, y_6453, [254.0001, 244.0001, 190.0001], self.f_clamp_2_0((5.0 - d_6454), 0, 1));
                    } else {
                        self.f_wp_912_0(x_6452, y_6453, [254.0001, 206.0001, 120.0001], ((0.5 * m::exp(((-(d_6454 - 4.0)) / 5.0))) * V_6450.du_.get()));
                    }
                    x_6452 = x_6452 + 1;
                }
                y_6453 = y_6453 + 1;
            }
        }
        a_6455 = (V_6450.ni_.get() * ((((V_6450.w_.r().get(0) + (V_6450.w_.r().get(2) * 0.9)) + (V_6450.w_.r().get(1) * 0.8)) + (V_6450.w_.r().get(7) * 0.5)) + (V_6450.w_.r().get(9) * 0.25)));;
        if (a_6455 > 0.02) {
            y_3_9116 = 14;;
            'l3: while (y_3_9116 < 32) {
                x_3_9118 = 20;;
                'l4: while (x_3_9118 < 38) {
                    d_3_9121 = m::sqrt((((((x_3_9118 as f64) + 0.5) - 30.0) * (((x_3_9118 as f64) + 0.5) - 30.0)) + ((((y_3_9116 as f64) + 0.5) - 23.0) * (((y_3_9116 as f64) + 0.5) - 23.0))));;
                    if ((d_3_9121 < 4.2) && (m::sqrt((((((x_3_9118 as f64) + 0.5) - 32.4) * (((x_3_9118 as f64) + 0.5) - 32.4)) + ((((y_3_9116 as f64) + 0.5) - 21.6) * (((y_3_9116 as f64) + 0.5) - 21.6)))) > 3.4)) {
                        self.f_wp_912_0(x_3_9118, y_3_9116, [246.0001, 240.0001, 214.0001], (a_6455 * self.f_clamp_2_0((4.6 - d_3_9121), 0, 1)));
                    } else {
                        self.f_wp_912_0(x_3_9118, y_3_9116, [150.0001, 170.0001, 240.0001], ((0.22 * a_6455) * m::exp(((-d_3_9121) / 5.0))));
                    }
                    x_3_9118 = x_3_9118 + 1;
                }
                y_3_9116 = y_3_9116 + 1;
            }
        }
        if (a_6455 > 0.02) {
            x_4_9119 = 0;;
            'l5: while (x_4_9119 < 22) {
                self.f_wp_912_1((5.0 + (self.f_hsh_622_0(((x_4_9119 as f64) * 3.3)) * 46.0)), (self.f_hsh_622_0(((x_4_9119 as f64) * 7.1)) * 27.0), [230.0001, 234.0001, 254.0001], (a_6455 * (0.35 + (0.5 * self.f_hsh_622_1(x_4_9119)))));
                x_4_9119 = x_4_9119 + 1;
            }
        }
    }

    fn f_wp_912_2(&self, x_6418: i64, y_6419: i64, c_6420: &Arr<f64>, a_6421: i64) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut p_6422: i64 = 0;
        let mut x_2_9096: i64 = 0;
        let mut y_2_9097: i64 = 0;
        x_2_9096 = x_6418;;
        y_2_9097 = y_6419;;
        if ((((x_2_9096 < 4) || (x_2_9096 >= 52)) || (y_2_9097 < 0)) || (y_2_9097 >= 41)) {
            return;
        }
        p_6422 = ((y_2_9097 * 128) + x_2_9096);
        if (l_g_REG_5991.geti(p_6422) == 1) {
            self.f_pt_885(p_6422, c_6420.get(0), c_6420.get(1), c_6420.get(2), (a_6421 as f64));
        }
    }

    fn f_clouds_916(&self, S_6457: &R<S6>, V_6458: &R<S9>) {
        let mut a_6459: f64 = f64::NAN;
        let mut i_6460: i64 = 0;
        let mut j_6461: i64 = 0;
        let mut L_6462: Ta<i16> = <Ta<i16>>::u();
        let mut T_6463: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut X_6464: i64 = 0;
        let mut Y_6465: i64 = 0;
        a_6459 = self.f_ss_877(V_6458.w_.r().get(1), 0.05, 0.8);
        if (a_6459 > 0.01) {
            T_6463 = self.f_tones_913(0, &V_6458);;
            i_6460 = 0;;
            'l1: while (i_6460 < 2) {
                L_6462 = self.g_PCL_6026.get(i_6460);;
                X_6464 = ((i64f(m::floor((((S_6457.cx_.get() * 0.7) + ((i_6460 * 38) as f64)) % 74.0))) - 22) - i64f(m::floor(((1.0 - a_6459) * 74.0))));;
                Y_6465 = (if (i_6460 != 0) { 19 } else { 9 });;
                j_6461 = 0;;
                'l2: while (j_6461 < L_6462.len()) {
                    self.f_wp_912_2((X_6464 + L_6462.geti(j_6461)), (Y_6465 + L_6462.geti((j_6461 + 1))), &T_6463.get(L_6462.geti((j_6461 + 2))), 1);
                    j_6461 = (j_6461 + 3);;
                }
                i_6460 = i_6460 + 1;
            }
        }
    }

    fn f_lum_601(&self, c_3878: &Arr<f64>) -> f64 {
        return ((((c_3878.get(0) * 0.3) + (c_3878.get(1) * 0.59)) + (c_3878.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3879: &R<S18>, hw_3880: [f64; 3], sky_3881: &Arr<Arr<f64>>, tones_3882: &Arr<Arr<f64>>) {
        let mut c_3883: Ta<f64> = <Ta<f64>>::u();
        let mut i_3884: i64 = 0;
        let mut n_3885: i64 = 0;
        let mut u_3886: f64 = f64::NAN;
        let mut k_3887: i64 = 0;
        let mut a_3888: Arr<f64> = <Arr<f64>>::u();
        let mut b_3889: Arr<f64> = <Arr<f64>>::u();
        let mut s_3890: f64 = f64::NAN;
        let mut g_3891: f64 = f64::NAN;
        let mut u_2_8100: f64 = f64::NAN;
        let mut u_4_8102: f64 = f64::NAN;
        let mut n_2_8104: i64 = 0;
        let mut n_3_8105: i64 = 0;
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
                n_2_8104 = 0;;
                'l3: while (n_2_8104 < 3) {
                    c_3883.set(((i_3884 * 3) + n_2_8104), (((vg(&self.g_RAMP_3709.at(0).at(i_3884), n_2_8104) * hw_3880[0]) + (vg(&self.g_RAMP_3709.at(1).at(i_3884), n_2_8104) * hw_3880[1])) + (vg(&self.g_RAMP_3709.at(2).at(i_3884), n_2_8104) * hw_3880[2])));;
                    n_2_8104 = n_2_8104 + 1;
                }
                if sky_3881.clone().some() {
                    a_3888 = sky_3881.get(0);;
                    b_3889 = sky_3881.get((sky_3881.len() - 1));;
                    f_3879.q_.r().set(0, c_3883.get((i_3884 * 3)));;
                    f_3879.q_.r().set(1, c_3883.get(((i_3884 * 3) + 1)));;
                    f_3879.q_.r().set(2, c_3883.get(((i_3884 * 3) + 2)));;
                    u_2_8100 = ((i_3884 as f64) / 7.0);;
                    g_3891 = (self.f_lum_601(&f_3879.q_.get()) / ((self.f_lum_601(&a_3888) * (1.0 - u_2_8100)) + (self.f_lum_601(&b_3889) * u_2_8100)));;
                    n_3_8105 = 0;;
                    'l4: while (n_3_8105 < 3) {
                        s_3890 = m::min(255.0, (((a_3888.get(n_3_8105) * (1.0 - u_2_8100)) + (b_3889.get(n_3_8105) * u_2_8100)) * g_3891));;
                        { let t0 = ((i_3884 * 3) + n_3_8105); let t1 = c_3883.get(t0); let t2 = (t1 + ((s_3890 - c_3883.get(((i_3884 * 3) + n_3_8105))) * f_3879.tint_.get())); c_3883.set(t0, t2);  };
                        n_3_8105 = n_3_8105 + 1;
                    }
                }
            }
            i_3884 = i_3884 + 1;
        }
        'l5: while (i_3884 < 11) {
            u_4_8102 = vg(&([0.5, 0.85, 1.0]), (i_3884 - 8));;
            c_3883.set((i_3884 * 3), (c_3883.get(21) + ((255.0 - c_3883.get(21)) * u_4_8102)));;
            c_3883.set(((i_3884 * 3) + 1), (c_3883.get(22) + ((251.0 - c_3883.get(22)) * u_4_8102)));;
            c_3883.set(((i_3884 * 3) + 2), (c_3883.get(23) + (((240.0 + (14.0 * hw_3880[2])) - c_3883.get(23)) * u_4_8102)));;
            i_3884 = i_3884 + 1;
        }
    }

    fn f_boil_600(&self, f_3845: &R<S18>, hw_3846: [f64; 3]) {
        let mut m_3847: R<S20> = <R<S20>>::u();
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
        let mut q_2_8087: f64 = f64::NAN;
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
                    q_2_8087 = (((j_3862 as f64) * s_3850) + (i_3861 as f64));;
                    a_3865 = ((A_3851.getf(q_2_8087) * (1.0 - u_3863)) * (1.0 - v_3864));;
                    b_3866 = ((A_3851.getf((q_2_8087 + 1.0)) * u_3863) * (1.0 - v_3864));;
                    c_3867 = ((A_3851.getf((q_2_8087 + s_3850)) * (1.0 - u_3863)) * v_3864);;
                    d_3868 = ((A_3851.getf(((q_2_8087 + s_3850) + 1.0)) * u_3863) * v_3864);;
                    e_3869 = (((a_3865 + b_3866) + c_3867) + d_3868);;
                    if (e_3869 < 0.05) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    m_3847.a_.r().setf(p_3857, (if (e_3869 > 0.72) { 1.0 } else { ((e_3869 - 0.05) * 1.49) }));;
                    m_3847.t_.r().setf(p_3857, (((((((H_3852.getf(q_2_8087) * a_3865) + (H_3852.getf((q_2_8087 + 1.0)) * b_3866)) + (H_3852.getf((q_2_8087 + s_3850)) * c_3867)) + (H_3852.getf(((q_2_8087 + s_3850) + 1.0)) * d_3868)) * hd_3876) + (((((U_3853.getf(q_2_8087) * a_3865) + (U_3853.getf((q_2_8087 + 1.0)) * b_3866)) + (U_3853.getf((q_2_8087 + s_3850)) * c_3867)) + (U_3853.getf(((q_2_8087 + s_3850) + 1.0)) * d_3868)) * hu_3875)) / e_3869));;
                }
                x_3855 = x_3855 + 1;
            }
            y_3856 = (y_3856 + ((if tr(f_3845.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3845.row_.set(((r_3854 + 1.0) % 3.0));;
        f_3845.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3892: &R<S18>, x_3893: i64) -> f64 {
        return f_3892.ground_.get();
    }

    fn f_rain_604(&self, f_3894: &R<S18>, buf_3895: &Ta<u8>, bw_3896: f64, bh_3897: f64, X_3898: i64, mask_3899: &Arr<f64>) {
        let mut m_3900: R<S20> = <R<S20>>::u();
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
                    n_3914 = m::min((r_3905[2] * m_3900.sy_.get()), ((self.f_gnd_603(&f_3894, (x_3903 + X_3898)) - y_3904) + 1.0));;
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

    fn f_put_606(&self, x_3948: i64, y_3949: f64, a_3950: f64, f_3917: &R<S18>) {
        if (f_3917.pn_.get() < 200.0) {
            f_3917.pp_.r().setif((f_3917.pn_.get() * 2.0), x_3948);;
            f_3917.pp_.r().setf(((f_3917.pn_.get() * 2.0) + 1.0), y_3949);;
            { let t0 = f_3917.pa_.get(); let t2 = {  let t1 = f_3917.pn_.get(); let n_ = t1 + 1.0; f_3917.pn_.set(n_); t1 }; let t3 = a_3950; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3917: &R<S18>, X_3918: i64, bw_3919: f64, bh_3920: f64, mask_3921: &Arr<f64>) {
        let mut m_3922: R<S20> = <R<S20>>::u();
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
        let mut lean_2_8123: f64 = f64::NAN;
        let mut run_2_8124: i64 = 0;
        let mut x_3_8126: i64 = 0;
        let mut k_3_8128: i64 = 0;
        let mut k_4_8129: f64 = f64::NAN;
        let mut k_5_8130: i64 = 0;
        let mut k_6_8131: i64 = 0;
        let mut k_7_8132: i64 = 0;
        let mut y0_3_8134: f64 = f64::NAN;
        let mut g_3_8136: f64 = f64::NAN;
        let mut n_3_8138: f64 = f64::NAN;
        let mut y_3_8141: f64 = f64::NAN;
        let mut y_4_8142: i64 = 0;
        let mut v_3_8144: f64 = f64::NAN;
        let mut v_4_8145: f64 = f64::NAN;
        let mut xx_2_8146: f64 = f64::NAN;
        let mut d_2_8147: i64 = 0;
        let mut i_3_8149: i64 = 0;
        let mut bn_3_8151: i64 = 0;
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
                g_3929 = self.f_gnd_603(&f_3917, x_3926);;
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
        x_3_8126 = best_3942;;
        k_3_8128 = (x_3_8126 - X_3918);;
        y0_3_8134 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3_8128) as f64));;
        g_3_8136 = self.f_gnd_603(&f_3917, x_3_8126);;
        f_3917.bx_.set((x_3_8126 as f64));;
        f_3917.by_.set(y0_3_8134);;
        n_3_8138 = (g_3_8136 - y0_3_8134);;
        lean_2_8123 = ((self.f_R_607(sd_3923, &r_3934) - 0.5) * 0.7);;
        v_3_8144 = 0.0;;
        run_2_8124 = 0;;
        xx_3944 = (x_3_8126 as f64);;
        d_3931 = (if (self.f_R_607(sd_3923, &r_3934) < 0.5) { (-1) } else { 1 });;
        y_3_8141 = (y0_3_8134 - 3.0);;
        'l3: while (y_3_8141 < g_3_8136) {
            if ({ let o_ = run_2_8124; run_2_8124 = o_ - 1; o_ } <= 0) {
                d_3931 = (if (m::abs((xx_3944 - (x_3_8126 as f64))) > (3.0 + (n_3_8138 * 0.2))) { (if (xx_3944 > (x_3_8126 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3923, &r_3934) < 0.72) { (-d_3931) } else { d_3931 }) });;
                k_4_8129 = self.f_R_607(sd_3923, &r_3934);;
                v_3_8144 = (((d_3931 as f64) * (if (k_4_8129 < 0.3) { 0.2 } else { (if (k_4_8129 < 0.65) { 0.5 } else { (if (k_4_8129 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8123);;
                run_2_8124 = (if ((v_3_8144 * v_3_8144) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 3.6)))) });;
            }
            i_3924 = i64f(m::round(xx_3944));;
            xx_3944 = self.f_cl_590_3((xx_3944 + v_3_8144), (f_3917.x0_.get() + 1.0), (f_3917.x1_.get() - 2.0));;
            k_5_8130 = i64f(m::round(xx_3944));;
            self.f_put_606(i_3924, y_3_8141, (if (y_3_8141 < y0_3_8134) { (0.35 + (0.2 * ((y_3_8141 - y0_3_8134) + 3.0))) } else { 1.0 }), &f_3917);
            if ((k_5_8130 - i_3924).abs() > 1) {
                bn_3935 = (i_3924 + (if (k_5_8130 > i_3924) { 1 } else { (-1) }));;
                'l4: while (bn_3935 != k_5_8130) {
                    self.f_put_606(bn_3935, y_3_8141, (if (y_3_8141 < y0_3_8134) { 0.4 } else { 1.0 }), &f_3917);
                    bn_3935 = (bn_3935 + (if (k_5_8130 > i_3924) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3940.push([(i_3924 as f64), y_3_8141, v_3_8144]);
            y_3_8141 = y_3_8141 + 1.0;
        }
        bn_3_8151 = (if (n_3_8138 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 2.99)))) });;
        i_3_8149 = 0;;
        'l5: while (i_3_8149 < bn_3_8151) {
            'c5: {
                k_6_8131 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8149 as f64) + (self.f_R_607(sd_3923, &r_3934) * 0.8))) / (bn_3_8151 as f64))) * n_3_8138))));;
                if (k_6_8131 >= (S_3940.len() - 2)) {
                    break 'c5;
                }
                bx_3936 = S_3940.at(k_6_8131)[0];;
                by_3937 = S_3940.at(k_6_8131)[1];;
                d_2_8147 = (if ((i_3_8149 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3923, 3) < 0.5) {
                    d_2_8147 = (-d_2_8147);;
                }
                len_3938 = m::min(((g_3_8136 - 1.0) - by_3937), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3923, &r_3934))) * n_3_8138)))) as f64));;
                v_4_8145 = ((d_2_8147 as f64) * (0.8 + (self.f_R_607(sd_3923, &r_3934) * 0.7)));;
                xx_2_8146 = (bx_3936 + (d_2_8147 as f64));;
                y_4_8142 = 1;;
                'l6: while ((y_4_8142 as f64) <= len_3938) {
                    self.f_put_606(i64f(m::round(xx_2_8146)), (by_3937 + (y_4_8142 as f64)), (0.72 - ((0.5 * (y_4_8142 as f64)) / len_3938)), &f_3917);
                    k_7_8132 = i64f(m::round(xx_2_8146));;
                    xx_2_8146 = (xx_2_8146 + (v_4_8145 * (0.45 + (1.0 * self.f_R_607(sd_3923, &r_3934)))));;
                    if ((((i64f(m::round(xx_2_8146)) - k_7_8132)).abs() > 1) && ((y_4_8142 as f64) < len_3938)) {
                        self.f_put_606((k_7_8132 + d_2_8147), (by_3937 + (y_4_8142 as f64)), (0.66 - ((0.5 * (y_4_8142 as f64)) / len_3938)), &f_3917);
                    }
                    y_4_8142 = y_4_8142 + 1;
                }
            }
            i_3_8149 = i_3_8149 + 1;
        }
    }

    fn f_dot_609(&self, x_3971: i64, y_3972: i64, r_3973: f64, g_3974: f64, bl_3975: f64, a_3976: f64, f_3951: &R<S18>, bh_3954: f64, mask_3957: &Arr<f64>, bw_3953: f64, buf_3952: &Ta<u8>) {
        let mut j_6853: f64 = f64::NAN;
        if ((((((x_3971 as f64) < f_3951.x0_.get()) || ((x_3971 as f64) >= f_3951.x1_.get())) || ((y_3972 as f64) < f_3951.y0_.get())) || ((y_3972 as f64) >= bh_3954)) || (mask_3957.clone().some() && !tr(mask_3957.getf((((y_3972 as f64) * bw_3953) + (x_3971 as f64)))))) {
            return;
        }
        j_6853 = ((((y_3972 as f64) * bw_3953) + (x_3971 as f64)) * 3.0);;
        { let t0 = j_6853; let t1 = buf_3952.getif(t0); let t2 = ((t1 as f64) + ((r_3973 - (buf_3952.getif(j_6853) as f64)) * a_3976)); buf_3952.setf(t0, t2);  };
        { let t3 = (j_6853 + 1.0); let t4 = buf_3952.getif(t3); let t5 = ((t4 as f64) + ((g_3974 - (buf_3952.getif((j_6853 + 1.0)) as f64)) * a_3976)); buf_3952.setf(t3, t5);  };
        { let t6 = (j_6853 + 2.0); let t7 = buf_3952.getif(t6); let t8 = ((t7 as f64) + ((bl_3975 - (buf_3952.getif((j_6853 + 2.0)) as f64)) * a_3976)); buf_3952.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3951: &R<S18>, buf_3952: &Ta<u8>, bw_3953: f64, bh_3954: f64, X_3955: i64, hw_3956: [f64; 3], mask_3957: &Arr<f64>) {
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
        let mut q_2_8159: f64 = f64::NAN;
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
                    q_2_8159 = self.f_cl_590_0(((b_3964 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3959, y_3960, (hr_3966 + ((255.0 - hr_3966) * q_2_8159)), ((hg_3967 as f64) + (((254 - hg_3967) as f64) * q_2_8159)), (hb_3968 + ((246.0 - hb_3968) * q_2_8159)), (core_3965 * a_3961), &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                }
                i_3958 = i_3958 + 1;
            }
            k_3963 = k_3963 + 1;
        }
    }

    fn f_draw_610(&self, f_3977: &R<S18>, buf_3978: &Ta<u8>, bw_3979: f64, bh_3980: f64, hw_3981: [f64; 3], sky_3982: &Arr<Arr<f64>>, tones_3983: &Arr<Arr<f64>>, mask_3984: &Arr<f64>) {
        let mut m_3985: R<S20> = <R<S20>>::u();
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
        let mut E_4008: R<S21> = <R<S21>>::u();
        let mut L_4009: f64 = f64::NAN;
        let mut M_4010: f64 = f64::NAN;
        let mut R_4011: f64 = f64::NAN;
        let mut lv_4012: f64 = f64::NAN;
        let mut hz_4013: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8161: f64 = f64::NAN;
        let mut R_2_8162: f64 = f64::NAN;
        let mut x_3_8165: f64 = f64::NAN;
        let mut x_4_8166: f64 = f64::NAN;
        let mut v_3_8168: f64 = f64::NAN;
        let mut v_4_8169: f64 = f64::NAN;
        let mut v_5_8170: f64 = f64::NAN;
        let mut v_6_8171: f64 = f64::NAN;
        let mut v_7_8172: f64 = f64::NAN;
        let mut v_8_8173: f64 = f64::NAN;
        let mut y_3_8175: f64 = f64::NAN;
        let mut y_4_8176: f64 = f64::NAN;
        let mut E_2_8178: R<S21> = <R<S21>>::u();
        let mut q_2_8179: f64 = f64::NAN;
        let mut p_3_8181: f64 = f64::NAN;
        let mut j_3_8184: f64 = f64::NAN;
        let mut i_3_8188: f64 = f64::NAN;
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
            R_2_8162 = ((10.0 * m_3985.sy_.get()) + 1.5);;
            y_3992 = 0;;
            'l2: while ((y_3992 as f64) < h_3988) {
                v_3_8168 = ((((y_3992 as f64) + Y_3990) - f_3977.fy_.get()) / R_2_8162);;
                if (v_3_8168 > 0.0) {
                    v_3_8168 = (v_3_8168 * 1.15);;
                }
                m_3985.gy_.r().set(y_3992, m::exp(((-v_3_8168) * v_3_8168)));;
                y_3992 = y_3992 + 1;
            }
        } else {
            F_4005 = 0.0;;
        }
        xa_4003 = m::max((-L_4009), (f_3977.x0_.get() - (X_3989 as f64)));;
        xb_4004 = m::min((w_3987 + M_4010), (f_3977.x1_.get() - (X_3989 as f64)));;
        y_3_8175 = m::max(0.0, (f_3977.y0_.get() - Y_3990));;
        'l3: while (((y_3_8175 < h_3988) && ((y_3_8175 + Y_3990) < f_3977.y1_.get())) && ((y_3_8175 + Y_3990) < bh_3980)) {
            H_4002 = (if hz_4013.clone().some() { (f_3977.haze_.get() * self.f_cl_590_0(((y_3_8175 - (20.0 * m_3985.sy_.get())) / (14.0 * m_3985.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8165 = xa_4003;;
            'l4: while (x_3_8165 < xb_4004) {
                'c4: {
                    e_2_8161 = 0.0;;
                    if ((x_3_8165 < 0.0) || (x_3_8165 >= w_3987)) {
                        E_4008 = m_3985.en_.r().get((if (x_3_8165 < 0.0) { 0 } else { 1 }));;
                        q_4000 = (if (x_3_8165 < 0.0) { (((y_3_8175 * L_4009) - 1.0) - x_3_8165) } else { (((y_3_8175 * M_4010) + x_3_8165) - w_3987) });;
                        if (E_4008.k_.r().getf(q_4000) == 0.0) {
                            break 'c4;
                        }
                        p_3993 = (E_4008.p_.r().getif(q_4000) as f64);;
                        a_3994 = (m_3985.a_.r().getf(p_3993) * E_4008.k_.r().getf(q_4000));;
                        e_2_8161 = E_4008.m_.r().getf((if (x_3_8165 < 0.0) { (-1.0 - x_3_8165) } else { (x_3_8165 - w_3987) }));;
                    } else {
                        p_3993 = ((y_3_8175 * w_3987) + x_3_8165);;
                        a_3994 = m_3985.a_.r().getf(p_3993);;
                        if (Z_4007 > 0.0) {
                            a_3994 = (a_3994 * (1.0 - (Z_4007 * m_3985.F_.r().getf(p_3993))));;
                            if (x_3_8165 < 3.0) {
                                p_3993 = (p_3993 + (3.0 - x_3_8165));;
                            } else {
                                if (x_3_8165 > (w_3987 - 4.0)) {
                                    p_3993 = (p_3993 - ((x_3_8165 - w_3987) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3994 == 0.0) {
                        break 'c4;
                    }
                    j_3998 = ((((y_3_8175 + Y_3990) * bw_3979) + x_3_8165) + (X_3989 as f64));;
                    if (mask_3984.clone().some() && !tr(mask_3984.getf(j_3998))) {
                        break 'c4;
                    }
                    v_4_8169 = (m_3985.t_.r().getf(p_3993) * 7.4);;
                    if (e_2_8161 != 0.0) {
                        v_4_8169 = (v_4_8169 + ((E_4008.v_.r().getf(q_4000) - v_4_8169) * e_2_8161));;
                    }
                    g_3996 = 0.0;;
                    if (F_4005 > 0.0) {
                        g_3996 = (m_3985.gx_.r().getf((x_3_8165 + 50.0)) * m_3985.gy_.r().getf(y_3_8175));;
                        v_4_8169 = (v_4_8169 + ((F_4005 * ((g_3996 * (2.1 + (0.5 * v_4_8169))) + 0.45)) * (if tr(lv_4012) { 0.55 } else { 1.0 })));;
                        g_3996 = (g_3996 * (F_4005 * 0.35));;
                    }
                    if tr(lv_4012) {
                        if (a_3994 < 0.5) {
                            break 'c4;
                        }
                        a_3994 = 1.0;;
                        v_5_8170 = ((((i64f(m::floor(((v_4_8169 / 8.0) * lv_4012))) as f64) + 0.5) / lv_4012) * 7.99);;
                        if ((v_5_8170 > 7.99) && (F_4005 == 0.0)) {
                            v_5_8170 = 7.99;;
                        }
                        k_3999 = (v_5_8170 - ((i32f(v_5_8170) | i32i(0)) as f64));;
                        i_3997 = (i32f(v_5_8170) | i32i(0));;
                    } else {
                        i_3997 = (i32f(v_4_8169) | i32i(0));;
                        v_4_8169 = (v_4_8169 - (i_3997 as f64));;
                        k_3999 = (if (i_3997 > 6) { v_4_8169 } else { (if (v_4_8169 > 0.68) { ((v_4_8169 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8171 = (c_3986.getf(q_4000) + ((c_3986.getf((q_4000 + 3.0)) - c_3986.getf(q_4000)) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_6_8171 = (v_6_8171 + ((hz_4013.get(0) - v_6_8171) * n_4001));;
                    }
                    { let t0 = j_3998; let t1 = buf_3978.getif(t0); let t2 = ((t1 as f64) + ((v_6_8171 - (buf_3978.getif(j_3998) as f64)) * a_3994)); buf_3978.setf(t0, t2);  };
                    v_7_8172 = (c_3986.getf((q_4000 + 1.0)) + ((c_3986.getf((q_4000 + 4.0)) - c_3986.getf((q_4000 + 1.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_7_8172 = (v_7_8172 + ((hz_4013.get(1) - v_7_8172) * n_4001));;
                    }
                    { let t3 = (j_3998 + 1.0); let t4 = buf_3978.getif(t3); let t5 = ((t4 as f64) + ((v_7_8172 - (buf_3978.getif((j_3998 + 1.0)) as f64)) * a_3994)); buf_3978.setf(t3, t5);  };
                    v_8_8173 = (c_3986.getf((q_4000 + 2.0)) + ((c_3986.getf((q_4000 + 5.0)) - c_3986.getf((q_4000 + 2.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_8_8173 = (v_8_8173 + ((hz_4013.get(2) - v_8_8173) * n_4001));;
                    }
                    { let t6 = (j_3998 + 2.0); let t7 = buf_3978.getif(t6); let t8 = ((t7 as f64) + ((v_8_8173 - (buf_3978.getif((j_3998 + 2.0)) as f64)) * a_3994)); buf_3978.setf(t6, t8);  };
                }
                x_3_8165 = x_3_8165 + 1.0;
            }
            y_3_8175 = y_3_8175 + 1.0;
        }
        if ((m_3985.c_.get() == 2.0) && (Y_3990 > f_3977.y0_.get())) {
            y_4_8176 = f_3977.y0_.get();;
            'l5: while (y_4_8176 < Y_3990) {
                x_4_8166 = f_3977.x0_.get();;
                'l6: while (x_4_8166 < f_3977.x1_.get()) {
                    'c6: {
                        p_3_8181 = (x_4_8166 - (X_3989 as f64));;
                        if ((p_3_8181 < (-L_4009)) || (p_3_8181 >= (w_3987 + M_4010))) {
                            break 'c6;
                        }
                        if ((p_3_8181 < 0.0) || (p_3_8181 >= w_3987)) {
                            E_2_8178 = m_3985.en_.r().get((if (p_3_8181 < 0.0) { 0 } else { 1 }));;
                            q_2_8179 = (if (p_3_8181 < 0.0) { (-1.0 - p_3_8181) } else { (p_3_8181 - w_3987) });;
                            if ((E_2_8178.k_.r().getf(q_2_8179) * m_3985.a_.r().get(E_2_8178.p_.r().getif(q_2_8179))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3985.a_.r().getf(p_3_8181) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8184 = (((y_4_8176 * bw_3979) + x_4_8166) * 3.0);;
                        if (mask_3984.clone().some() && !tr(mask_3984.getf((j_3_8184 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8188 = (((Y_3990 * bw_3979) + x_4_8166) * 3.0);;
                        buf_3978.setif(j_3_8184, buf_3978.getif(i_3_8188));;
                        buf_3978.setif((j_3_8184 + 1.0), buf_3978.getif((i_3_8188 + 1.0)));;
                        buf_3978.setif((j_3_8184 + 2.0), buf_3978.getif((i_3_8188 + 2.0)));;
                    }
                    x_4_8166 = x_4_8166 + 1.0;
                }
                y_4_8176 = y_4_8176 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3711.getf(f_3977.bs_.get())) && (f_3977.ub_.get() < 0.3)) && !same(f_3977.bid_.get(), f_3977.nb_.get())) {
            self.f_forge_605(&f_3977, X_3989, bw_3979, bh_3980, &mask_3984);
        }
        if (f_3977.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, hw_3981, &mask_3984);
        }
    }

    fn f_land_917(&self, S_6466: &R<S6>, V_6467: &R<S9>) {
        let l_g_HIL2_6003 = self.g_HIL2_6003.sl();
        let l_g_HILL_6002 = self.g_HILL_6002.sl();
        let l_g_STK_6001 = self.g_STK_6001.sl();
        let mut x_6468: i64 = 0;
        let mut y_6469: i64 = 0;
        let mut m_6470: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6471: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6472: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6473: Arr<f64> = <Arr<f64>>::u();
        let mut s_6474: f64 = f64::NAN;
        let mut gs_6475: f64 = f64::NAN;
        let mut wl_6476: i64 = 0;
        let mut wc_6477: Arr<f64> = <Arr<f64>>::u();
        let mut rim_6478: Arr<f64> = <Arr<f64>>::u();
        let mut hz_6479: f64 = f64::NAN;
        let mut k_6480: f64 = f64::NAN;
        let mut c1_2_9128: Arr<f64> = <Arr<f64>>::u();
        let mut c2_2_9129: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9130: i64 = 0;
        let mut y_3_9132: i64 = 0;
        let mut m_3_9134: Arr<f64> = <Arr<f64>>::u();
        let mut m_4_9135: Arr<f64> = <Arr<f64>>::u();
        let mut m_5_9136: Arr<f64> = <Arr<f64>>::u();
        let mut k_3_9138: i64 = 0;
        c1_6471 = self.f_mul3_879(&self.f_mx3_878(&self.f_mx3_878(&self.g_K_8cc4d8_6061, &self.g_K_d88c98_6067, V_6467.du_.get()), &self.g_K_5c80b8_6053, V_6467.ni_.get()), &V_6467.A_.get());
        c2_6472 = self.f_mul3_879(&self.f_mx3_878(&self.f_mx3_878(&self.g_K_58bc84_6052, &self.g_K_6c9468_6054, V_6467.du_.get()), &self.g_K_3c7c84_6046, V_6467.ni_.get()), &V_6467.A_.get());
        sn_6473 = self.f_mx3_878(&self.f_mul3_879(&self.g_K_ffffff_6083, &V_6467.A_.get()), &V_6467.s2_.get(), 0.3);
        s_6474 = self.f_sm_876(S_6466.sn_.get());
        gs_6475 = ((S_6466.sl_.get() * 0.4) + (S_6466.hh_.get() * 0.25));
        wl_6476 = i64f(m::floor((self.f_sm_876(S_6466.wl_.get()) * 5.4)));
        wc_6477 = self.f_mx3_878(&V_6467.s1_.get(), &V_6467.s2_.get(), 0.4);
        rim_6478 = self.f_mx3_878(&c2_6472, &V_6467.B_.get(), 0.5);
        hz_6479 = (V_6467.hz_.get() * 0.8);
        c1_2_9128 = self.f_mx3_878(&self.f_mx3_878(&c1_6471, &V_6467.s2_.get(), 0.3), &sn_6473, m::max(s_6474, gs_6475));;
        c2_2_9129 = self.f_mx3_878(&c2_6472, &sn_6473, m::max(s_6474, gs_6475));;
        x_6468 = 4;;
        'l1: while (x_6468 < 52) {
            y_6469 = 29;;
            'l2: while (y_6469 < 41) {
                'c2: {
                    if (y_6469 >= l_g_HIL2_6003.geti(x_6468)) {
                        m_6470 = (if (y_6469 == l_g_HIL2_6003.geti(x_6468)) { self.f_mx3_878(&c2_2_9129, &rim_6478, (0.4 * V_6467.bm_.get())) } else { c2_2_9129.clone() });;
                        k_6480 = (hz_6479 * 0.72);;
                    } else {
                        if (y_6469 >= l_g_HILL_6002.geti(x_6468)) {
                            m_6470 = c1_2_9128.clone();;
                            k_6480 = hz_6479;;
                        } else {
                            break 'c2;
                        }
                    }
                    if (y_6469 >= (41 - wl_6476)) {
                        m_6470 = (if (l_g_STK_6001.get(((((y_6469 * 9) % 40) * 256) + (i32i(((x_6468 * 2) + i64f(m::floor((S_6466.t_.get() * 7.0))))) & i32i(255)))) > 0.06) { self.f_mx3_878(&wc_6477, &Arr::<f64>::of(vec![254.0001, 254.0001, 254.0001]), 0.35) } else { wc_6477.clone() });;
                    } else {
                        if (((s_6474 > 0.02) && (y_6469 > (l_g_HIL2_6003.geti(x_6468) + 1))) && (((x_6468 + (y_6469 * 3)) % 9) == 0)) {
                            m_6470 = self.f_mx3_878(&m_6470, &V_6467.s1_.get(), 0.25);;
                        }
                    }
                    self.f_wp_912_2(x_6468, y_6469, &(if (k_6480 > 0.01) { self.f_mx3_878(&m_6470, &V_6467.s2_.get(), k_6480) } else { m_6470.clone() }), 1);
                }
                y_6469 = y_6469 + 1;
            }
            x_6468 = x_6468 + 1;
        }
        k_3_9138 = 0;;
        'l3: while (k_3_9138 < 2) {
            x_2_9130 = (if (k_3_9138 != 0) { 28 } else { 13 });;
            y_3_9132 = (l_g_HIL2_6003.geti(x_2_9130) - 1);;
            m_3_9134 = self.f_mx3_878(&self.f_mul3_879(&(if (k_3_9138 != 0) { self.g_K_f4dcd0_6073.clone() } else { self.g_K_fff0d8_6079.clone() }), &V_6467.A_.get()), &V_6467.s2_.get(), (0.25 + (hz_6479 * 0.7)));;
            self.f_wp_912_2(x_2_9130, y_3_9132, &m_3_9134, 1);
            self.f_wp_912_2((x_2_9130 + 1), y_3_9132, &m_3_9134, 1);
            self.f_wp_912_2((x_2_9130 + 2), y_3_9132, &m_3_9134, 1);
            m_4_9135 = self.f_mx3_878(&self.f_mul3_879(&self.g_K_e87868_6069, &V_6467.A_.get()), &sn_6473, m::max(s_6474, gs_6475));;
            m_5_9136 = self.f_mx3_878(&m_4_9135, &V_6467.s2_.get(), (0.15 + (hz_6479 * 0.7)));;
            self.f_wp_912_2(x_2_9130, (y_3_9132 - 1), &m_5_9136, 1);
            self.f_wp_912_2((x_2_9130 + 1), (y_3_9132 - 1), &m_5_9136, 1);
            self.f_wp_912_2((x_2_9130 + 2), (y_3_9132 - 1), &m_5_9136, 1);
            if (V_6467.dk_.get() > 0.2) {
                self.f_wp_912_0((x_2_9130 + 1), y_3_9132, [254.0001, 220.0001, 120.0001], (V_6467.dk_.get() * (1.0 - (hz_6479 * 0.5))));
            }
            k_3_9138 = k_3_9138 + 1;
        }
    }

    fn f_wp_912_3(&self, x_6418: f64, y_6419: i64, c_6420: &Arr<f64>, a_6421: i64) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut p_6422: i64 = 0;
        let mut x_2_9096: i64 = 0;
        let mut y_2_9097: i64 = 0;
        x_2_9096 = i64f(m::floor(x_6418));;
        y_2_9097 = y_6419;;
        if ((((x_2_9096 < 4) || (x_2_9096 >= 52)) || (y_2_9097 < 0)) || (y_2_9097 >= 41)) {
            return;
        }
        p_6422 = ((y_2_9097 * 128) + x_2_9096);
        if (l_g_REG_5991.geti(p_6422) == 1) {
            self.f_pt_885(p_6422, c_6420.get(0), c_6420.get(1), c_6420.get(2), (a_6421 as f64));
        }
    }

    fn f_tree_918(&self, S_6481: &R<S6>, V_6482: &R<S9>) {
        let l_g_TREE_6024 = self.g_TREE_6024.sl();
        let l_g_SPK_5998 = self.g_SPK_5998.sl();
        let mut i_6483: i64 = 0;
        let mut y_6484: i64 = 0;
        let mut x_6485: f64 = f64::NAN;
        let mut u_6486: i64 = 0;
        let mut c_6487: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut s_6488: f64 = f64::NAN;
        let mut gs_6489: f64 = f64::NAN;
        let mut w_6490: f64 = f64::NAN;
        let mut bn_6491: f64 = f64::NAN;
        let mut au_6492: f64 = f64::NAN;
        let mut D_6493: Arr<Arr<[f64; 3]>> = <Arr<Arr<[f64; 3]>>>::u();
        let mut tr_6494: Arr<f64> = <Arr<f64>>::u();
        let mut fg_6495: f64 = f64::NAN;
        let mut X_6496: f64 = f64::NAN;
        let mut i_2_9139: i64 = 0;
        let mut y_2_9140: i64 = 0;
        let mut x_3_9142: i64 = 0;
        c_6487 = Arr::<Arr<f64>>::of(vec![]);
        s_6488 = self.f_sm_876(S_6481.sn_.get());
        gs_6489 = ((S_6481.sl_.get() * 0.3) + (S_6481.hh_.get() * 0.2));
        w_6490 = S_6481.wi_.get();
        bn_6491 = ((w_6490 * (3.2 + (2.0 * m::sin((S_6481.gu_.get() * 1.5))))) + (0.4 * m::sin((S_6481.t_.get() * 0.8))));
        au_6492 = V_6482.w_.r().get(2);
        D_6493 = Arr::<Arr<[f64; 3]>>::of(vec![Arr::<[f64; 3]>::of(vec![[44.0, 132.0, 104.0], [76.0, 172.0, 116.0], [148.0, 216.0, 128.0]]), Arr::<[f64; 3]>::of(vec![[60.0, 80.0, 88.0], [92.0, 120.0, 96.0], [232.0, 168.0, 96.0]]), Arr::<[f64; 3]>::of(vec![[28.0, 76.0, 96.0], [44.0, 108.0, 116.0], [84.0, 140.0, 148.0]])]);
        tr_6494 = self.f_mul3_879(&self.f_mx3_878(&self.g_K_7c6078_6056, &self.g_K_4c4870_6050, V_6482.ni_.get()), &V_6482.A_.get());
        fg_6495 = (V_6482.hz_.get() * 0.62);
        i_6483 = 0;;
        'l1: while (i_6483 < 3) {
            let _ = c_6487.clone().push(self.f_mul3_879(&self.f_mx3_878(&self.f_mx3_878(&self.f_hx_880(D_6493.at(0).get(i_6483)), &self.f_hx_880(D_6493.at(1).get(i_6483)), (V_6482.du_.get() * 0.85)), &self.f_hx_880(D_6493.at(2).get(i_6483)), V_6482.ni_.get()), &self.f_mx3_878(&V_6482.A_.get(), &Arr::<f64>::of(vec![254.0001, 254.0001, 254.0001]), 0.3)));
            if (au_6492 > 0.01) {
                { let t0 = i_6483; let t1 = self.f_mx3_878(&c_6487.get(i_6483), &self.f_mul3_879(&self.f_hx_880((Arr::<[f64; 3]>::of(vec![[224.0, 120.0, 76.0], [255.0, 168.0, 80.0], [255.0, 220.0, 120.0]])).get(i_6483)), &V_6482.A_.get()), m::min(1.0, (au_6492 * 1.05))); c_6487.set(t0, t1); };
            }
            if (fg_6495 > 0.01) {
                { let t2 = i_6483; let t3 = self.f_mx3_878(&c_6487.get(i_6483), &V_6482.s2_.get(), fg_6495); c_6487.set(t2, t3); };
            }
            i_6483 = i_6483 + 1;
        }
        if (fg_6495 > 0.01) {
            tr_6494 = self.f_mx3_878(&tr_6494, &V_6482.s2_.get(), fg_6495);;
        }
        let _ = c_6487.clone().push(self.f_mx3_878(&self.f_mul3_879(&Arr::<f64>::of(vec![254.0001, 254.0001, 254.0001]), &V_6482.A_.get()), &V_6482.s2_.get(), (0.15 + (fg_6495 * 0.6))));
        y_6484 = 26;;
        'l2: while (y_6484 < 41) {
            x_6485 = (((bn_6491 * ((41 - y_6484) as f64)) * ((41 - y_6484) as f64)) / 420.0);;
            self.f_wp_912_3((47.0 + x_6485), y_6484, &tr_6494, 1);
            self.f_wp_912_3((48.0 + x_6485), y_6484, &tr_6494, 1);
            y_6484 = y_6484 + 1;
        }
        i_2_9139 = 0;;
        'l3: while (i_2_9139 < self.g_TREE_6024.len()) {
            x_3_9142 = l_g_TREE_6024.geti(i_2_9139);;
            y_2_9140 = l_g_TREE_6024.geti((i_2_9139 + 1));;
            u_6486 = (41 - y_2_9140);;
            X_6496 = ((((bn_6491 * (u_6486 as f64)) * (u_6486 as f64)) / 420.0) + (if (w_6490 > 0.3) { (((0.8 * w_6490) * m::sin((((S_6481.gu_.get() * 2.6) + ((x_3_9142 as f64) * 0.35)) + ((y_2_9140 as f64) * 0.3)))) * 0.8) } else { 0.0 }));;
            if ((((s_6488 > 0.02) || (gs_6489 > 0.02)) && (l_g_TREE_6024.geti((i_2_9139 + 2)) == 2)) && (l_g_SPK_5998.get(((y_2_9140 * 128) + x_3_9142)) < ((s_6488 * 1.2) + (gs_6489 * 0.5)))) {
                self.f_wp_912_3(((x_3_9142 as f64) + X_6496), y_2_9140, &c_6487.get(3), 1);
            } else {
                self.f_wp_912_3(((x_3_9142 as f64) + X_6496), y_2_9140, &c_6487.get(l_g_TREE_6024.geti((i_2_9139 + 2))), 1);
            }
            i_2_9139 = (i_2_9139 + 3);;
        }
    }

    fn f_wp_912_4(&self, x_6418: f64, y_6419: f64, c_6420: &Arr<f64>, a_6421: f64) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut p_6422: i64 = 0;
        let mut x_2_9096: i64 = 0;
        let mut y_2_9097: i64 = 0;
        x_2_9096 = i64f(m::floor(x_6418));;
        y_2_9097 = i64f(m::floor(y_6419));;
        if ((((x_2_9096 < 4) || (x_2_9096 >= 52)) || (y_2_9097 < 0)) || (y_2_9097 >= 41)) {
            return;
        }
        p_6422 = ((y_2_9097 * 128) + x_2_9096);
        if (l_g_REG_5991.geti(p_6422) == 1) {
            self.f_pt_885(p_6422, c_6420.get(0), c_6420.get(1), c_6420.get(2), a_6421);
        }
    }

    fn f_wp_912_5(&self, x_6418: f64, y_6419: f64, c_6420: [f64; 3], a_6421: i64) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut p_6422: i64 = 0;
        let mut x_2_9096: i64 = 0;
        let mut y_2_9097: i64 = 0;
        x_2_9096 = i64f(m::floor(x_6418));;
        y_2_9097 = i64f(m::floor(y_6419));;
        if ((((x_2_9096 < 4) || (x_2_9096 >= 52)) || (y_2_9097 < 0)) || (y_2_9097 >= 41)) {
            return;
        }
        p_6422 = ((y_2_9097 * 128) + x_2_9096);
        if (l_g_REG_5991.geti(p_6422) == 1) {
            self.f_pt_885(p_6422, c_6420[0], c_6420[1], c_6420[2], (a_6421 as f64));
        }
    }

    fn f_falling_919(&self, S_6497: &R<S6>, V_6498: &R<S9>) {
        let l_g_STK_6001 = self.g_STK_6001.sl();
        let mut i_6499: i64 = 0;
        let mut n_6500: i64 = 0;
        let mut x_6501: f64 = f64::NAN;
        let mut y_6502: f64 = f64::NAN;
        let mut u_6503: f64 = f64::NAN;
        let mut j_6504: i64 = 0;
        let mut c_6505: Arr<f64> = <Arr<f64>>::u();
        let mut P_6506: R<S22> = <R<S22>>::u();
        let mut sl_6507: f64 = f64::NAN;
        let mut L_6508: i64 = 0;
        let mut n_2_9145: i64 = 0;
        let mut n_3_9146: i64 = 0;
        let mut n_4_9147: i64 = 0;
        let mut n_5_9148: i64 = 0;
        let mut i_2_9149: i64 = 0;
        let mut i_3_9150: i64 = 0;
        let mut i_4_9151: i64 = 0;
        let mut i_5_9152: i64 = 0;
        let mut i_6_9153: i64 = 0;
        let mut u_3_9155: f64 = f64::NAN;
        let mut u_4_9156: f64 = f64::NAN;
        let mut u_5_9157: f64 = f64::NAN;
        let mut u_6_9158: f64 = f64::NAN;
        let mut u_7_9159: f64 = f64::NAN;
        let mut u_8_9160: f64 = f64::NAN;
        let mut y_3_9162: f64 = f64::NAN;
        let mut y_4_9163: i64 = 0;
        let mut y_5_9164: f64 = f64::NAN;
        let mut y_6_9165: f64 = f64::NAN;
        let mut y_7_9166: f64 = f64::NAN;
        let mut x_3_9168: f64 = f64::NAN;
        let mut x_4_9169: i64 = 0;
        let mut x_5_9170: f64 = f64::NAN;
        let mut x_6_9171: f64 = f64::NAN;
        let mut x_7_9172: f64 = f64::NAN;
        let mut j_3_9174: i64 = 0;
        let mut j_4_9175: i64 = 0;
        c_6505 = self.f_mx3_878(&V_6498.s2_.get(), &Arr::<f64>::of(vec![254.0001, 254.0001, 254.0001]), 0.6);
        P_6506 = V_6498.pr_.get();
        sl_6507 = (0.12 + (S_6497.wi_.get() * 0.5));
        n_6500 = i64f(m::floor((P_6506.r_.get() * (42.0 - (12.0 * V_6498.w_.r().get(11))))));;
        L_6508 = 6;;
        i_6499 = 0;;
        'l1: while (i_6499 < n_6500) {
            u_6503 = (((S_6497.rr_.get() * (1.3 + (0.3 * self.f_hsh_622_1(i_6499)))) + self.f_hsh_622_0(((i_6499 as f64) * 3.1))) % 1.0);;
            y_6502 = ((u_6503 * 50.0) - 6.0);;
            x_6501 = (((4.0 + ((((i_6499 as f64) * 45.73) + (5.3 * (i64f(m::floor(((S_6497.rr_.get() * (1.3 + (0.3 * self.f_hsh_622_1(i_6499)))) + self.f_hsh_622_0(((i_6499 as f64) * 3.1))))) as f64))) % 74.0)) - 24.0) + (y_6502 * sl_6507));;
            j_6504 = 0;;
            'l2: while (j_6504 < L_6508) {
                self.f_wp_912_4((x_6501 - ((j_6504 as f64) * sl_6507)), (y_6502 - (j_6504 as f64)), &c_6505, (0.62 - ((j_6504 as f64) * 0.06)));
                j_6504 = j_6504 + 1;
            }
            i_6499 = i_6499 + 1;
        }
        n_2_9145 = i64f(m::floor((P_6506.d_.get() * 44.0)));;
        i_2_9149 = 0;;
        'l3: while (i_2_9149 < n_2_9145) {
            u_3_9155 = (((S_6497.rr_.get() * (1.7 + (0.3 * self.f_hsh_622_1(i_2_9149)))) + self.f_hsh_622_0(((i_2_9149 as f64) * 3.1))) % 1.0);;
            y_3_9162 = ((u_3_9155 * 56.0) - 9.0);;
            x_3_9168 = (4.0 + (self.f_hsh_622_0(((i_2_9149 as f64) * 5.7)) * 49.0));;
            j_3_9174 = 0;;
            'l4: while (j_3_9174 < 8) {
                self.f_wp_912_4(x_3_9168, (y_3_9162 - (j_3_9174 as f64)), &c_6505, 0.42);
                j_3_9174 = j_3_9174 + 1;
            }
            i_2_9149 = i_2_9149 + 1;
        }
        if (P_6506.d_.get() > 0.02) {
            i_3_9150 = 0;;
            'l5: while (i_3_9150 < 2) {
                y_4_9163 = 0;;
                'l6: while (y_4_9163 < 41) {
                    u_4_9156 = l_g_STK_6001.get(((i32i(((y_4_9163 * 4) - i64f(m::floor((S_6497.t_.get() * 90.0))))) & i32i(255)) + (((i_3_9150 * 9) + 3) * 256)));;
                    if ((u_4_9156 > (-0.12)) && ((y_4_9163 as f64) < ((41.0 * P_6506.d_.get()) * 1.4))) {
                        x_4_9169 = ((if (i_3_9150 != 0) { 34 } else { 7 }) + i64f(m::round((0.7 * m::sin((((y_4_9163 as f64) * 0.3) + (S_6497.t_.get() * 3.0)))))));;
                        self.f_wp_912_0(x_4_9169, y_4_9163, [226.0001, 232.0001, 254.0001], 0.8);
                        if (u_4_9156 > 0.02) {
                            self.f_wp_912_0((x_4_9169 + 1), y_4_9163, [190.0001, 200.0001, 244.0001], 0.8);
                        }
                    }
                    y_4_9163 = y_4_9163 + 1;
                }
                i_3_9150 = i_3_9150 + 1;
            }
        }
        n_3_9146 = i64f(m::floor((P_6506.h_.get() * 24.0)));;
        i_4_9151 = 0;;
        'l7: while (i_4_9151 < n_3_9146) {
            u_5_9157 = (((S_6497.t_.get() * (1.05 + (0.3 * self.f_hsh_622_1(i_4_9151)))) + self.f_hsh_622_0(((i_4_9151 as f64) * 3.1))) % 1.0);;
            x_5_9170 = (4.0 + (self.f_hsh_622_0(((i_4_9151 as f64) * 5.7)) * 47.0));;
            if (u_5_9157 < 0.62) {
                y_5_9164 = (((u_5_9157 / 0.62) * 42.0) - 3.0);;
            } else {
                u_6_9158 = ((u_5_9157 - 0.62) / 0.38);;
                y_5_9164 = (39.0 - ((((7.0 + (5.0 * self.f_hsh_622_1((i_4_9151 * 9)))) * 4.0) * u_6_9158) * (1.0 - u_6_9158)));;
                x_5_9170 = (x_5_9170 + (((self.f_hsh_622_1((i_4_9151 * 4)) - 0.5) * 12.0) * u_6_9158));;
            }
            self.f_wp_912_5(x_5_9170, y_5_9164, [254.0001, 254.0001, 254.0001], 1);
            self.f_wp_912_5((x_5_9170 + 1.0), y_5_9164, [236.0001, 246.0001, 254.0001], 1);
            self.f_wp_912_5(x_5_9170, (y_5_9164 + 1.0), [200.0001, 222.0001, 244.0001], 1);
            self.f_wp_912_5((x_5_9170 + 1.0), (y_5_9164 + 1.0), [170.0001, 200.0001, 232.0001], 1);
            i_4_9151 = i_4_9151 + 1;
        }
        n_4_9147 = i64f(m::floor((P_6506.s_.get() * 34.0)));;
        i_5_9152 = 0;;
        'l8: while (i_5_9152 < n_4_9147) {
            u_7_9159 = (((S_6497.sf_.get() * (0.1 + (0.06 * self.f_hsh_622_1(i_5_9152)))) + self.f_hsh_622_0(((i_5_9152 as f64) * 3.1))) % 1.0);;
            y_6_9165 = ((u_7_9159 * 46.0) - 3.0);;
            x_6_9171 = (4.0 + ((((self.f_hsh_622_0(((i_5_9152 as f64) * 5.7)) * 50.0) + (S_6497.sf_.get() * 0.6)) + (2.0 * m::sin(((S_6497.sf_.get() * 0.7) + (i_5_9152 as f64))))) % 50.0));;
            self.f_wp_912_1(x_6_9171, y_6_9165, [254.0001, 254.0001, 254.0001], 0.95);
            if ((i_5_9152 % 3) == 0) {
                self.f_wp_912_1((x_6_9171 + 1.0), y_6_9165, [254.0001, 254.0001, 254.0001], 0.95);
                self.f_wp_912_1(x_6_9171, (y_6_9165 + 1.0), [236.0001, 242.0001, 254.0001], 0.95);
                self.f_wp_912_1((x_6_9171 + 1.0), (y_6_9165 + 1.0), [226.0001, 236.0001, 254.0001], 0.95);
            }
            i_5_9152 = i_5_9152 + 1;
        }
        n_5_9148 = i64f(m::floor((P_6506.l_.get() * 24.0)));;
        i_6_9153 = 0;;
        'l9: while (i_6_9153 < n_5_9148) {
            u_8_9160 = (((S_6497.sf_.get() * (0.5 + (0.2 * self.f_hsh_622_1(i_6_9153)))) + self.f_hsh_622_0(((i_6_9153 as f64) * 3.1))) % 1.0);;
            y_7_9166 = ((u_8_9160 * 48.0) - 4.0);;
            x_7_9172 = (4.0 + (((self.f_hsh_622_0(((i_6_9153 as f64) * 5.7)) * 58.0) - 6.0) + (y_7_9166 * 0.22)));;
            if ((i_6_9153 % 2) != 0) {
                j_4_9175 = 0;;
                'l10: while (j_4_9175 < 3) {
                    self.f_wp_912_4((x_7_9172 - ((j_4_9175 as f64) * 0.3)), (y_7_9166 - (j_4_9175 as f64)), &c_6505, 0.5);
                    j_4_9175 = j_4_9175 + 1;
                }
            } else {
                self.f_wp_912_1(x_7_9172, y_7_9166, [240.0001, 240.0001, 248.0001], 0.9);
                self.f_wp_912_1((x_7_9172 + 1.0), y_7_9166, [240.0001, 240.0001, 248.0001], 0.9);
            }
            i_6_9153 = i_6_9153 + 1;
        }
    }

    fn f_clamp_2_1(&self, v_321: f64, a_322: i64, b_323: f64) -> f64 {
        return (if (v_321 < (a_322 as f64)) { (a_322 as f64) } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_wp_912_6(&self, x_6418: i64, y_6419: i64, c_6420: &Arr<f64>, a_6421: f64) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut p_6422: i64 = 0;
        let mut x_2_9096: i64 = 0;
        let mut y_2_9097: i64 = 0;
        x_2_9096 = x_6418;;
        y_2_9097 = y_6419;;
        if ((((x_2_9096 < 4) || (x_2_9096 >= 52)) || (y_2_9097 < 0)) || (y_2_9097 >= 41)) {
            return;
        }
        p_6422 = ((y_2_9097 * 128) + x_2_9096);
        if (l_g_REG_5991.geti(p_6422) == 1) {
            self.f_pt_885(p_6422, c_6420.get(0), c_6420.get(1), c_6420.get(2), a_6421);
        }
    }

    fn f_wp_912_7(&self, x_6418: i64, y_6419: f64, c_6420: &Arr<f64>, a_6421: i64) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut p_6422: i64 = 0;
        let mut x_2_9096: i64 = 0;
        let mut y_2_9097: i64 = 0;
        x_2_9096 = x_6418;;
        y_2_9097 = i64f(m::floor(y_6419));;
        if ((((x_2_9096 < 4) || (x_2_9096 >= 52)) || (y_2_9097 < 0)) || (y_2_9097 >= 41)) {
            return;
        }
        p_6422 = ((y_2_9097 * 128) + x_2_9096);
        if (l_g_REG_5991.geti(p_6422) == 1) {
            self.f_pt_885(p_6422, c_6420.get(0), c_6420.get(1), c_6420.get(2), (a_6421 as f64));
        }
    }

    fn f_wp_912_8(&self, x_6418: i64, y_6419: f64, c_6420: &Arr<f64>, a_6421: f64) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut p_6422: i64 = 0;
        let mut x_2_9096: i64 = 0;
        let mut y_2_9097: i64 = 0;
        x_2_9096 = x_6418;;
        y_2_9097 = i64f(m::floor(y_6419));;
        if ((((x_2_9096 < 4) || (x_2_9096 >= 52)) || (y_2_9097 < 0)) || (y_2_9097 >= 41)) {
            return;
        }
        p_6422 = ((y_2_9097 * 128) + x_2_9096);
        if (l_g_REG_5991.geti(p_6422) == 1) {
            self.f_pt_885(p_6422, c_6420.get(0), c_6420.get(1), c_6420.get(2), a_6421);
        }
    }

    fn f_clamp_2_2(&self, v_321: f64, a_322: f64, b_323: f64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_wp_912_9(&self, x_6418: f64, y_6419: i64, c_6420: [f64; 3], a_6421: f64) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut p_6422: i64 = 0;
        let mut x_2_9096: i64 = 0;
        let mut y_2_9097: i64 = 0;
        x_2_9096 = i64f(m::floor(x_6418));;
        y_2_9097 = y_6419;;
        if ((((x_2_9096 < 4) || (x_2_9096 >= 52)) || (y_2_9097 < 0)) || (y_2_9097 >= 41)) {
            return;
        }
        p_6422 = ((y_2_9097 * 128) + x_2_9096);
        if (l_g_REG_5991.geti(p_6422) == 1) {
            self.f_pt_885(p_6422, c_6420[0], c_6420[1], c_6420[2], a_6421);
        }
    }

    fn f_panes_920(&self, S_6509: &R<S6>, V_6510: &R<S9>) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let l_g_FRO_5997 = self.g_FRO_5997.sl();
        let l_g_STK_6001 = self.g_STK_6001.sl();
        let mut i_6511: i64 = 0;
        let mut x_6512: i64 = 0;
        let mut y_6513: i64 = 0;
        let mut u_6514: f64 = f64::NAN;
        let mut a_6515: f64 = f64::NAN;
        let mut h_6516: i64 = 0;
        let mut p_6517: i64 = 0;
        let mut c_6518: Arr<f64> = <Arr<f64>>::u();
        let mut F_6519: Ta<u8> = <Ta<u8>>::u();
        let mut n_6520: i64 = 0;
        let mut wa_6521: f64 = f64::NAN;
        let mut big_6522: i64 = 0;
        let mut c_3_9177: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_9178: Arr<f64> = <Arr<f64>>::u();
        let mut c_5_9179: Arr<f64> = <Arr<f64>>::u();
        let mut y_3_9181: i64 = 0;
        let mut y_4_9182: f64 = f64::NAN;
        let mut y_5_9183: i64 = 0;
        let mut y_6_9184: f64 = f64::NAN;
        let mut y_7_9185: i64 = 0;
        let mut y_8_9186: i64 = 0;
        let mut y_9_9187: i64 = 0;
        let mut x_3_9189: i64 = 0;
        let mut x_4_9190: f64 = f64::NAN;
        let mut x_5_9191: i64 = 0;
        let mut x_6_9192: i64 = 0;
        let mut x_7_9193: i64 = 0;
        let mut x_8_9194: i64 = 0;
        let mut p_3_9196: i64 = 0;
        let mut a_3_9198: f64 = f64::NAN;
        let mut a_4_9199: i64 = 0;
        let mut a_5_9200: i64 = 0;
        let mut a_6_9201: f64 = f64::NAN;
        let mut a_7_9202: f64 = f64::NAN;
        let mut a_8_9203: f64 = f64::NAN;
        let mut n_2_9204: i64 = 0;
        let mut i_2_9205: i64 = 0;
        let mut i_3_9206: i64 = 0;
        let mut u_3_9208: f64 = f64::NAN;
        let mut h_3_9210: f64 = f64::NAN;
        let mut h_4_9211: i64 = 0;
        let mut h_5_9212: f64 = f64::NAN;
        let mut h_6_9213: f64 = f64::NAN;
        F_6519 = self.g_fb_5.clone();
        wa_6521 = V_6510.wet_.get();
        if (V_6510.hz_.get() > 0.01) {
            c_6518 = self.f_mx3_878(&V_6510.s2_.get(), &Arr::<f64>::of(vec![254.0001, 254.0001, 254.0001]), (0.25 * (1.0 - V_6510.ni_.get())));;
            y_6513 = 0;;
            'l1: while (y_6513 < 41) {
                x_6512 = 4;;
                'l2: while (x_6512 < 52) {
                    'c2: {
                        p_6517 = ((y_6513 * 128) + x_6512);;
                        if ((l_g_REG_5991.geti(p_6517) != 1) || ((x_6512 > 38) && (S_6509.ca_.get() > 0.3))) {
                            break 'c2;
                        }
                        a_6515 = ((0.62 - (0.42 * self.f_ss_877(l_g_FRO_5997.get(p_6517), 3.0, 11.0))) + (0.5 * l_g_STK_6001.get((((if (y_6513 < 40) { y_6513 } else { 39 }) * 256) + (i32i((x_6512 + i64f(m::floor((S_6509.t_.get() * 1.2))))) & i32i(255))))));;
                        self.f_pt_885(p_6517, c_6518.get(0), c_6518.get(1), c_6518.get(2), (self.f_clamp_2_1(a_6515, 0, 0.85) * V_6510.hz_.get()));
                    }
                    x_6512 = x_6512 + 1;
                }
                y_6513 = y_6513 + 1;
            }
        }
        if (V_6510.pr_.r().d_.get() > 0.02) {
            c_3_9177 = self.f_mx3_878(&V_6510.s2_.get(), &Arr::<f64>::of(vec![254.0001, 254.0001, 254.0001]), 0.3);;
            y_3_9181 = 0;;
            'l3: while (y_3_9181 < 41) {
                x_3_9189 = 4;;
                'l4: while (x_3_9189 < 52) {
                    a_3_9198 = l_g_STK_6001.get(((i32i(((y_3_9181 * 3) - i64f(m::floor((S_6509.t_.get() * 46.0))))) & i32i(255)) + (((i32f(((x_3_9189 as f64) * 1.4)) | i32i(0)) % 40) * 256)));;
                    if (a_3_9198 > 0.07) {
                        self.f_wp_912_6(x_3_9189, y_3_9181, &c_3_9177, (V_6510.pr_.r().d_.get() * (if (a_3_9198 > 0.16) { 0.45 } else { 0.22 })));
                    }
                    x_3_9189 = x_3_9189 + 1;
                }
                y_3_9181 = y_3_9181 + 1;
            }
        }
        n_6520 = i64f(m::floor(((wa_6521 * 13.0) * (1.0 - V_6510.w_.r().get(11)))));;
        i_6511 = 0;;
        'l5: while (i_6511 < n_6520) {
            u_6514 = (((S_6509.t_.get() * (0.1 + (0.11 * self.f_hsh_622_0(((i_6511 as f64) * 2.3))))) + self.f_hsh_622_0(((i_6511 as f64) * 7.7))) % 1.0);;
            x_4_9190 = (((4 + 1) as f64) + (self.f_hsh_622_0((((i_6511 as f64) * 4.1) + ((i64f(m::floor(((S_6509.t_.get() * (0.1 + (0.11 * self.f_hsh_622_0(((i_6511 as f64) * 2.3))))) + self.f_hsh_622_0(((i_6511 as f64) * 7.7))))) as f64) * 0.61))) * 45.0));;
            y_4_9182 = ((u_6514 * 50.0) - 4.0);;
            a_4_9199 = i64f(m::round(m::sin(((u_6514 * 9.0) + (i_6511 as f64)))));;
            h_6516 = 1;;
            'l6: while (h_6516 < 8) {
                self.f_wp_912_1((x_4_9190 + (a_4_9199 as f64)), (y_4_9182 - (h_6516 as f64)), [236.0001, 244.0001, 254.0001], (0.3 - ((h_6516 as f64) * 0.03)));
                h_6516 = h_6516 + 1;
            }
            self.f_wp_912_1((x_4_9190 + (a_4_9199 as f64)), y_4_9182, [254.0001, 254.0001, 254.0001], 0.85);
            self.f_wp_912_1((x_4_9190 + (a_4_9199 as f64)), (y_4_9182 + 1.0), [220.0001, 234.0001, 254.0001], 0.7);
            self.f_wp_912_1(((x_4_9190 + (a_4_9199 as f64)) + 1.0), y_4_9182, [220.0001, 234.0001, 254.0001], 0.55);
            i_6511 = i_6511 + 1;
        }
        if (S_6509.sl_.get() > 0.02) {
            c_4_9178 = self.f_mx3_878(&self.f_mul3_879(&self.g_K_f6fafc_6074, &self.f_mx3_878(&V_6510.A_.get(), &Arr::<f64>::of(vec![254.0001, 254.0001, 254.0001]), 0.35)), &V_6510.s2_.get(), 0.12);;
            x_5_9191 = 4;;
            'l7: while (x_5_9191 < 52) {
                h_3_9210 = (self.f_sm_876(S_6509.sl_.get()) * ((5.0 + (5.0 * self.f_nt1_882(((x_5_9191 as f64) * 0.3), 7))) + (2.0 * self.f_nt1_882((((x_5_9191 as f64) * 0.9) + 3.0), 2))));;
                y_5_9183 = (41 - 1);;
                'l8: while ((y_5_9183 as f64) > (((41 - 1) as f64) - h_3_9210)) {
                    self.f_wp_912_6(x_5_9191, y_5_9183, &c_4_9178, (if ((y_5_9183 as f64) < ((41.0 - h_3_9210) + 1.0)) { 1.0 } else { 0.86 }));
                    y_5_9183 = y_5_9183 - 1;
                }
                x_5_9191 = x_5_9191 + 1;
            }
            n_2_9204 = i64f(m::floor((self.f_sm_876(S_6509.sl_.get()) * 6.0)));;
            i_2_9205 = 0;;
            'l9: while (i_2_9205 < n_2_9204) {
                u_3_9208 = (((S_6509.t_.get() * (0.05 + (0.03 * self.f_hsh_622_1(i_2_9205)))) + self.f_hsh_622_0(((i_2_9205 as f64) * 3.7))) % 1.0);;
                x_6_9192 = ((4 + 1) + i64f(m::floor((self.f_hsh_622_0(((i_2_9205 as f64) * 5.1)) * 42.0))));;
                y_6_9184 = ((u_3_9208 * 44.0) - 6.0);;
                big_6522 = (2 + (i_2_9205 % 3));;
                h_4_9211 = 0;;
                'l10: while (h_4_9211 < 4) {
                    a_5_9200 = 0;;
                    'l11: while (a_5_9200 < ((big_6522 + (if (h_4_9211 > 1) { 1 } else { 0 })) - (if (h_4_9211 == 0) { 1 } else { 0 }))) {
                        self.f_wp_912_7((x_6_9192 + a_5_9200), (y_6_9184 + (h_4_9211 as f64)), &c_4_9178, 1);
                        a_5_9200 = a_5_9200 + 1;
                    }
                    h_4_9211 = h_4_9211 + 1;
                }
                self.f_wp_912_8((x_6_9192 + 1), (y_6_9184 - 1.0), &c_4_9178, 0.6);
                self.f_wp_912_8((x_6_9192 + 1), (y_6_9184 - 2.0), &c_4_9178, 0.4);
                i_2_9205 = i_2_9205 + 1;
            }
        }
        if (S_6509.fr_.get() > 0.02) {
            h_5_9212 = ((self.f_sm_876(S_6509.fr_.get()) * 7.6) - 1.0);;
            y_7_9185 = 0;;
            'l12: while (y_7_9185 < 41) {
                x_7_9193 = 4;;
                'l13: while (x_7_9193 < 52) {
                    'c13: {
                        p_3_9196 = ((y_7_9185 * 128) + x_7_9193);;
                        if (l_g_REG_5991.geti(p_3_9196) != 1) {
                            break 'c13;
                        }
                        a_6_9201 = (h_5_9212 - l_g_FRO_5997.get(p_3_9196));;
                        if (a_6_9201 > 0.0) {
                            self.f_pt_885(p_3_9196, 240.0, 247.0, 255.0, (self.f_clamp_2_2((a_6_9201 * 0.5), 0.2, 0.85) * (0.95 - (0.35 * V_6510.ni_.get()))));
                        }
                    }
                    x_7_9193 = x_7_9193 + 1;
                }
                y_7_9185 = y_7_9185 + 1;
            }
        }
        c_5_9179 = self.f_mul3_879(&Arr::<f64>::of(vec![254.0001, 254.0001, 254.0001]), &self.f_mx3_878(&V_6510.A_.get(), &Arr::<f64>::of(vec![254.0001, 254.0001, 254.0001]), 0.25));;
        h_6_9213 = m::max((self.f_sm_876(S_6509.sn_.get()) * 5.0), (self.f_sm_876(S_6509.hh_.get()) * 4.2));;
        if (h_6_9213 > 0.3) {
            x_8_9194 = 4;;
            'l14: while (x_8_9194 < 52) {
                a_7_9202 = (h_6_9213 * (0.65 + (0.55 * self.f_nt1_882(((x_8_9194 as f64) * 0.22), 11))));;
                y_8_9186 = 0;;
                'l15: while ((y_8_9186 as f64) < a_7_9202) {
                    self.f_wp_912_2(x_8_9194, ((41 - 1) - y_8_9186), &(if ((y_8_9186 as f64) > (a_7_9202 - 2.0)) { c_5_9179.clone() } else { self.f_mx3_878(&c_5_9179, &V_6510.s1_.get(), (if ((S_6509.hh_.get() > S_6509.sn_.get()) && ((((x_8_9194 * 3) + (y_8_9186 * 5)) % 13) < 1)) { 0.35 } else { 0.06 })) }), 1);
                    y_8_9186 = y_8_9186 + 1;
                }
                x_8_9194 = x_8_9194 + 1;
            }
        }
        if ((V_6510.dy_.get() + V_6510.ni_.get()) > 0.1) {
            a_8_9203 = ((0.1 * (((V_6510.w_.r().get(0) + V_6510.w_.r().get(2)) + V_6510.w_.r().get(7)) + V_6510.w_.r().get(1))) * (1.0 - (0.4 * V_6510.ni_.get())));;
            if (a_8_9203 > 0.01) {
                y_9_9187 = 20;;
                'l16: while (y_9_9187 < 41) {
                    i_3_9206 = 0;;
                    'l17: while (i_3_9206 < 5) {
                        if (i_3_9206 != 3) {
                            self.f_wp_912_9(((36.0 - (((y_9_9187 - 20) as f64) * 0.7)) - (i_3_9206 as f64)), y_9_9187, [254.0001, 254.0001, 254.0001], a_8_9203);
                        }
                        i_3_9206 = i_3_9206 + 1;
                    }
                    y_9_9187 = y_9_9187 + 1;
                }
            }
        }
    }

    fn f_lit_886_0(&self, x_6180: i64, y_6181: i64, c_6182: [f64; 3], k_6183: f64, a_6184: i64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = x_6180;;
        y_2_8982 = y_6181;;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182[0] * l_g_LB_6004.get(q_6186)) * k_6183)), m::min(255.0, ((c_6182[1] * l_g_LB_6004.get((q_6186 + 1))) * k_6183)), m::min(255.0, ((c_6182[2] * l_g_LB_6004.get((q_6186 + 2))) * k_6183)), (a_6184 as f64));
    }

    fn f_lit_886_1(&self, x_6180: i64, y_6181: i64, c_6182: [f64; 3], k_6183: i64, a_6184: i64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = x_6180;;
        y_2_8982 = y_6181;;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182[0] * l_g_LB_6004.get(q_6186)) * (k_6183 as f64))), m::min(255.0, ((c_6182[1] * l_g_LB_6004.get((q_6186 + 1))) * (k_6183 as f64))), m::min(255.0, ((c_6182[2] * l_g_LB_6004.get((q_6186 + 2))) * (k_6183 as f64))), (a_6184 as f64));
    }

    fn f_bx_889_0(&self, x_6197: f64, y_6198: i64, w_6199: i64, h_6200: i64, c_6201: [f64; 3], k_6202: i64) {
        let mut j_6203: i64 = 0;
        let mut i_6204: i64 = 0;
        let mut x_2_8987: i64 = 0;
        let mut y_2_8988: i64 = 0;
        x_2_8987 = i64f(m::round(x_6197));;
        y_2_8988 = y_6198;;
        j_6203 = 0;
        'l1: while (j_6203 < h_6200) {
            i_6204 = 0;
            'l2: while (i_6204 < w_6199) {
                self.f_lit_886_1((x_2_8987 + i_6204), (y_2_8988 + j_6203), c_6201, (if false { 1 } else { k_6202 }), 1);
                i_6204 = i_6204 + 1;
            }
            j_6203 = j_6203 + 1;
        }
    }

    fn f_bx_889_1(&self, x_6197: f64, y_6198: i64, w_6199: i64, h_6200: i64, c_6201: [f64; 3], k_6202: f64) {
        let mut j_6203: i64 = 0;
        let mut i_6204: i64 = 0;
        let mut x_2_8987: i64 = 0;
        let mut y_2_8988: i64 = 0;
        x_2_8987 = i64f(m::round(x_6197));;
        y_2_8988 = y_6198;;
        j_6203 = 0;
        'l1: while (j_6203 < h_6200) {
            i_6204 = 0;
            'l2: while (i_6204 < w_6199) {
                self.f_lit_886_0((x_2_8987 + i_6204), (y_2_8988 + j_6203), c_6201, (if k_6202.is_nan() { 1.0 } else { k_6202 }), 1);
                i_6204 = i_6204 + 1;
            }
            j_6203 = j_6203 + 1;
        }
    }

    fn f_bx_889_2(&self, x_6197: i64, y_6198: f64, w_6199: i64, h_6200: i64, c_6201: [f64; 3], k_6202: f64) {
        let mut j_6203: i64 = 0;
        let mut i_6204: i64 = 0;
        let mut x_2_8987: i64 = 0;
        let mut y_2_8988: i64 = 0;
        x_2_8987 = x_6197;;
        y_2_8988 = i64f(m::round(y_6198));;
        j_6203 = 0;
        'l1: while (j_6203 < h_6200) {
            i_6204 = 0;
            'l2: while (i_6204 < w_6199) {
                self.f_lit_886_0((x_2_8987 + i_6204), (y_2_8988 + j_6203), c_6201, (if k_6202.is_nan() { 1.0 } else { k_6202 }), 1);
                i_6204 = i_6204 + 1;
            }
            j_6203 = j_6203 + 1;
        }
    }

    fn f_raw_887_1(&self, x_6187: i64, y_6188: i64, c_6189: [f64; 3], a_6190: f64) {
        let mut x_2_8983: i64 = 0;
        let mut y_2_8984: i64 = 0;
        x_2_8983 = x_6187;;
        y_2_8984 = y_6188;;
        if ((((x_2_8983 < 0) || (x_2_8983 > 127)) || (y_2_8984 < 0)) || (y_2_8984 > 63)) {
            return;
        }
        self.f_pt_885(((y_2_8984 * 128) + x_2_8983), c_6189[0], c_6189[1], c_6189[2], a_6190);
    }

    fn f_frameAndSill_921(&self, S_6523: &R<S6>, V_6524: &R<S9>) {
        let mut x_6525: i64 = 0;
        let mut y_6526: i64 = 0;
        let mut f_6527: [f64; 3] = <[f64; 3]>::u();
        let mut f2_6528: [f64; 3] = <[f64; 3]>::u();
        let mut a_6529: f64 = f64::NAN;
        let mut xf_6530: f64 = f64::NAN;
        let mut dy_6531: f64 = f64::NAN;
        let mut u_6532: f64 = f64::NAN;
        let mut y_2_9215: i64 = 0;
        let mut y_3_9216: i64 = 0;
        let mut x_2_9217: i64 = 0;
        let mut u_3_9219: f64 = f64::NAN;
        f_6527 = self.g_K_fff2f4_6080;
        f2_6528 = self.g_K_c8b4dc_6065;
        a_6529 = ((S_6523.ca_.get() * 1.15) + (if (S_6523.ca_.get() > 0.05) { (((V_6524.w_.r().get(11) * 0.16) * m::sin((S_6523.t_.get() * 2.6))) + ((V_6524.w_.r().get(2) * 0.12) * m::sin((S_6523.gu_.get() * 1.4)))) } else { 0.0 }));
        if (a_6529 < 0.0) {
            a_6529 = 0.0;;
        }
        y_6526 = 0;;
        'l1: while (y_6526 < (41 + 2)) {
            self.f_lit_886_0(1, y_6526, f2_6528, 0.92, 1);
            self.f_lit_886_1(2, y_6526, f_6527, 1, 1);
            self.f_lit_886_0(3, y_6526, f2_6528, 0.9, 1);
            self.f_lit_886_1(52, y_6526, f_6527, 1, 1);
            self.f_lit_886_0(53, y_6526, f2_6528, 0.9, 1);
            if (y_6526 < 41) {
                self.f_lit_886_1(38, y_6526, f_6527, 1, 1);
                self.f_lit_886_0((38 + 1), y_6526, f2_6528, 0.92, 1);
            }
            y_6526 = y_6526 + 1;
        }
        x_6525 = 1;;
        'l2: while (x_6525 < 56) {
            self.f_lit_886_0(x_6525, 41, f_6527, 1.02, 1);
            self.f_lit_886_0(x_6525, (41 + 1), f_6527, 0.95, 1);
            self.f_lit_886_0(x_6525, (41 + 2), f2_6528, 0.9, 1);
            self.f_lit_886_0(x_6525, (41 + 3), f2_6528, 0.72, 1);
            x_6525 = x_6525 + 1;
        }
        self.f_lit_886_0(0, (41 + 1), f_6527, 0.95, 1);
        self.f_lit_886_0(0, (41 + 2), f2_6528, 0.9, 1);
        xf_6530 = (51.5 - (11.5 * m::cos(a_6529)));;
        dy_6531 = (4.5 * m::sin(a_6529));;
        y_2_9215 = 0;;
        'l3: while ((y_2_9215 as f64) < (41.0 + dy_6531)) {
            u_6532 = xf_6530;;
            self.f_bx_889_0(u_6532, y_2_9215, 1, 1, f_6527, 1);
            if (a_6529 > 0.1) {
                self.f_bx_889_1((u_6532 + 1.0), y_2_9215, 1, 1, f2_6528, 0.9);
            }
            y_2_9215 = y_2_9215 + 1;
        }
        x_2_9217 = i64f(m::round(xf_6530));;
        'l4: while (x_2_9217 < 52) {
            u_3_9219 = (((52 - x_2_9217) as f64) / ((52.0 - xf_6530) + 1.1e-7));;
            self.f_bx_889_2(x_2_9217, (((41 - 1) as f64) + (dy_6531 * u_3_9219)), 1, 1, f_6527, 0.98);
            if (a_6529 > 0.1) {
                y_3_9216 = 0;;
                'l5: while ((y_3_9216 as f64) < (((41 - 2) as f64) + (dy_6531 * u_3_9219))) {
                    self.f_raw_887_1(x_2_9217, y_3_9216, [254.0001, 254.0001, 254.0001], 0.14);
                    y_3_9216 = y_3_9216 + 1;
                }
            }
            x_2_9217 = x_2_9217 + 1;
        }
    }

    fn f_lit_886_2(&self, x_6180: i64, y_6181: i64, c_6182: &Arr<f64>, k_6183: i64, a_6184: i64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = x_6180;;
        y_2_8982 = y_6181;;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182.get(0) * l_g_LB_6004.get(q_6186)) * (k_6183 as f64))), m::min(255.0, ((c_6182.get(1) * l_g_LB_6004.get((q_6186 + 1))) * (k_6183 as f64))), m::min(255.0, ((c_6182.get(2) * l_g_LB_6004.get((q_6186 + 2))) * (k_6183 as f64))), (a_6184 as f64));
    }

    fn f_curtain_922(&self, S_6533: &R<S6>, V_6534: &R<S9>) {
        let mut y_6535: i64 = 0;
        let mut x_6536: i64 = 0;
        let mut w_6537: f64 = f64::NAN;
        let mut c_6538: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut xl_6539: f64 = f64::NAN;
        let mut xr_6540: f64 = f64::NAN;
        let mut u_6541: f64 = f64::NAN;
        let mut n_6542: f64 = f64::NAN;
        let mut b_6543: f64 = f64::NAN;
        let mut x_2_9223: i64 = 0;
        w_6537 = m::min(1.15, (S_6533.ca_.get() * (if (S_6533.wi_.get() > 0.4) { 1.0 } else { 0.12 })));
        c_6538 = Arr::<[f64; 3]>::of(vec![self.g_K_2c9ca4_6043, self.g_K_48c0bc_6049, self.g_K_84e0d0_6057]);
        y_6535 = 0;;
        'l1: while (y_6535 < 46) {
            b_6543 = ((((w_6537 * ((y_6535 as f64) / 44.0)) * ((y_6535 as f64) / 44.0)) * (4.5 + (3.0 * m::sin(((S_6533.gu_.get() * 1.5) - ((y_6535 as f64) * 0.09)))))) + (0.4 * m::sin(((S_6533.t_.get() * 0.7) + ((y_6535 as f64) * 0.1)))));;
            xl_6539 = (53.5 + (b_6543 * 0.35));;
            xr_6540 = ((59.5 + b_6543) - (((if ((y_6535 > 26) && (y_6535 < 31)) { 1 } else { 0 }) as f64) * (1.0 - m::min(1.0, w_6537))));;
            x_6536 = i64f(m::floor(xl_6539));;
            'l2: while ((x_6536 as f64) <= xr_6540) {
                'c2: {
                    u_6541 = ((((x_6536 as f64) + 0.5) - xl_6539) / (xr_6540 - xl_6539));;
                    if ((u_6541 < 0.0) || (u_6541 > 1.0)) {
                        break 'c2;
                    }
                    n_6542 = m::sin(((u_6541 * 13.0) + ((w_6537 * m::sin(((S_6533.gu_.get() * 1.5) - ((y_6535 as f64) * 0.1)))) * 1.2)));;
                    self.f_lit_886_1(x_6536, y_6535, c_6538.get((if (n_6542 > 0.45) { 2 } else { (if (n_6542 > (-0.45)) { 1 } else { 0 }) })), 1, 1);
                }
                x_6536 = x_6536 + 1;
            }
            if (((y_6535 > 27) && (y_6535 < 30)) && (w_6537 < 0.3)) {
                x_2_9223 = 54;;
                'l3: while (x_2_9223 < 59) {
                    self.f_lit_886_2(x_2_9223, y_6535, &self.g_BR_6015.l_.get(), 1, 1);
                    x_2_9223 = x_2_9223 + 1;
                }
            }
            y_6535 = y_6535 + 1;
        }
    }

    fn f_bx_889_3(&self, x_6197: i64, y_6198: i64, w_6199: i64, h_6200: i64, c_6201: [f64; 3], k_6202: f64) {
        let mut j_6203: i64 = 0;
        let mut i_6204: i64 = 0;
        let mut x_2_8987: i64 = 0;
        let mut y_2_8988: i64 = 0;
        x_2_8987 = x_6197;;
        y_2_8988 = y_6198;;
        j_6203 = 0;
        'l1: while (j_6203 < h_6200) {
            i_6204 = 0;
            'l2: while (i_6204 < w_6199) {
                self.f_lit_886_0((x_2_8987 + i_6204), (y_2_8988 + j_6203), c_6201, (if k_6202.is_nan() { 1.0 } else { k_6202 }), 1);
                i_6204 = i_6204 + 1;
            }
            j_6203 = j_6203 + 1;
        }
    }

    fn f_lit_886_3(&self, x_6180: i64, y_6181: i64, c_6182: &Arr<f64>, k_6183: f64, a_6184: i64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = x_6180;;
        y_2_8982 = y_6181;;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182.get(0) * l_g_LB_6004.get(q_6186)) * k_6183)), m::min(255.0, ((c_6182.get(1) * l_g_LB_6004.get((q_6186 + 1))) * k_6183)), m::min(255.0, ((c_6182.get(2) * l_g_LB_6004.get((q_6186 + 2))) * k_6183)), (a_6184 as f64));
    }

    fn f_bx_889_4(&self, x_6197: i64, y_6198: i64, w_6199: i64, h_6200: i64, c_6201: &Arr<f64>, k_6202: f64) {
        let mut j_6203: i64 = 0;
        let mut i_6204: i64 = 0;
        let mut x_2_8987: i64 = 0;
        let mut y_2_8988: i64 = 0;
        x_2_8987 = x_6197;;
        y_2_8988 = y_6198;;
        j_6203 = 0;
        'l1: while (j_6203 < h_6200) {
            i_6204 = 0;
            'l2: while (i_6204 < w_6199) {
                self.f_lit_886_3((x_2_8987 + i_6204), (y_2_8988 + j_6203), &c_6201, (if k_6202.is_nan() { 1.0 } else { k_6202 }), 1);
                i_6204 = i_6204 + 1;
            }
            j_6203 = j_6203 + 1;
        }
    }

    fn f_lit_886_4(&self, x_6180: f64, y_6181: i64, c_6182: &Arr<f64>, k_6183: i64, a_6184: i64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = i64f(m::floor(x_6180));;
        y_2_8982 = y_6181;;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182.get(0) * l_g_LB_6004.get(q_6186)) * (k_6183 as f64))), m::min(255.0, ((c_6182.get(1) * l_g_LB_6004.get((q_6186 + 1))) * (k_6183 as f64))), m::min(255.0, ((c_6182.get(2) * l_g_LB_6004.get((q_6186 + 2))) * (k_6183 as f64))), (a_6184 as f64));
    }

    fn f_lit_886_5(&self, x_6180: i64, y_6181: i64, c_6182: &Arr<f64>, k_6183: i64, a_6184: f64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = x_6180;;
        y_2_8982 = y_6181;;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182.get(0) * l_g_LB_6004.get(q_6186)) * (k_6183 as f64))), m::min(255.0, ((c_6182.get(1) * l_g_LB_6004.get((q_6186 + 1))) * (k_6183 as f64))), m::min(255.0, ((c_6182.get(2) * l_g_LB_6004.get((q_6186 + 2))) * (k_6183 as f64))), a_6184);
    }

    fn f_lit_886_6(&self, x_6180: i64, y_6181: i64, c_6182: &Arr<f64>, k_6183: f64, a_6184: f64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = x_6180;;
        y_2_8982 = y_6181;;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182.get(0) * l_g_LB_6004.get(q_6186)) * k_6183)), m::min(255.0, ((c_6182.get(1) * l_g_LB_6004.get((q_6186 + 1))) * k_6183)), m::min(255.0, ((c_6182.get(2) * l_g_LB_6004.get((q_6186 + 2))) * k_6183)), a_6184);
    }

    fn f_lit_886_7(&self, x_6180: i64, y_6181: f64, c_6182: &Arr<f64>, k_6183: f64, a_6184: f64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = x_6180;;
        y_2_8982 = i64f(m::floor(y_6181));;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182.get(0) * l_g_LB_6004.get(q_6186)) * k_6183)), m::min(255.0, ((c_6182.get(1) * l_g_LB_6004.get((q_6186 + 1))) * k_6183)), m::min(255.0, ((c_6182.get(2) * l_g_LB_6004.get((q_6186 + 2))) * k_6183)), a_6184);
    }

    fn f_things_923(&self, S_6544: &R<S6>, V_6545: &R<S9>) {
        let l_g_QUI_6096 = self.g_QUI_6096.sl();
        let mut i_6546: i64 = 0;
        let mut j_6547: i64 = 0;
        let mut c_6548: Arr<f64> = <Arr<f64>>::u();
        let mut w_6549: f64 = f64::NAN;
        let mut q_6550: f64 = f64::NAN;
        let mut m_6551: f64 = f64::NAN;
        let mut x_6552: i64 = 0;
        let mut y_6553: i64 = 0;
        let mut d_6554: f64 = f64::NAN;
        let mut f_6555: f64 = f64::NAN;
        let mut wh_6556: Arr<f64> = <Arr<f64>>::u();
        let mut ed_6557: [f64; 3] = <[f64; 3]>::u();
        let mut snw_6558: f64 = f64::NAN;
        let mut i_2_9227: i64 = 0;
        let mut x_3_9229: i64 = 0;
        let mut x_4_9230: i64 = 0;
        w_6549 = ((V_6545.w_.r().get(2) * 0.5) + (V_6545.w_.r().get(11) * 0.7));
        f_6555 = V_6545.f_.get();
        wh_6556 = self.g_K_fff8ec_6081.clone();
        ed_6557 = self.g_K_d0c4e0_6066;
        snw_6558 = V_6545.cold_.get();
        self.f_bx_889_3(5, 50, 17, 4, self.g_K_3c78c0_6045, f64::NAN);
        self.f_bx_889_3(5, 50, 17, 1, self.g_K_70a8e8_6055, f64::NAN);
        self.f_bx_889_4(20, 51, 2, 2, &wh_6556, f64::NAN);
        self.f_bx_889_4(8, 50, 2, 4, &self.g_BR_6015.l_.get(), f64::NAN);
        self.f_bx_889_3(7, 46, 14, 4, self.g_K_e05c70_6068, f64::NAN);
        self.f_bx_889_3(7, 46, 14, 1, self.g_K_ff94a0_6076, f64::NAN);
        self.f_bx_889_4(7, 47, 1, 2, &wh_6556, f64::NAN);
        self.f_bx_889_4(16, 46, 1, 4, &self.g_BR_6015.h_.get(), f64::NAN);
        self.f_bx_889_3(9, 43, 11, 3, self.g_K_48a890_6048, f64::NAN);
        self.f_bx_889_3(9, 43, 11, 1, self.g_K_88dcc0_6058, f64::NAN);
        self.f_bx_889_4(18, 44, 2, 1, &wh_6556, f64::NAN);
        i_6546 = 0;;
        'l1: while (i_6546 < self.g_QUI_6096.len()) {
            self.f_lit_886_4((((28 + l_g_QUI_6096.geti(i_6546)) as f64) + (if (l_g_QUI_6096.geti((i_6546 + 1)) < 5) { ((w_6549 * 1.2) * m::sin((S_6544.gu_.get() * 2.2))) } else { 0.0 })), (38 + l_g_QUI_6096.geti((i_6546 + 1))), &(if (l_g_QUI_6096.geti((i_6546 + 2)) == 3) { self.g_COP_6105.get(2) } else { self.g_COP_6105.get(0) }), 1, 1);
            i_6546 = (i_6546 + 3);;
        }
        self.f_bx_889_3(27, 48, 5, 1, self.g_K_8ca4e8_6060, f64::NAN);
        self.f_bx_889_3(26, 49, 7, 4, self.g_K_4860b8_6047, f64::NAN);
        self.f_bx_889_3(27, 50, 1, 2, self.g_K_b8ccff_6064, f64::NAN);
        self.f_bx_889_3(26, 53, 7, 1, self.g_K_38489c_6044, f64::NAN);
        self.f_bx_889_3(35, 51, 13, 3, ed_6557, f64::NAN);
        self.f_bx_889_4(36, 50, 12, 2, &wh_6556, f64::NAN);
        self.f_bx_889_3(38, 51, 6, 1, self.g_K_a8a0cc_6063, f64::NAN);
        j_6547 = i64f(m::round((w_6549 * (2.2 + (2.0 * m::sin((S_6544.gu_.get() * 1.9)))))));;
        i_2_9227 = 0;;
        'l2: while (i_2_9227 < j_6547) {
            self.f_bx_889_4((44 + i_2_9227), ((50 - i_2_9227) - 1), (3 - (i32i(i_2_9227) >> (1 & 31))), 1, &wh_6556, f64::NAN);
            i_2_9227 = i_2_9227 + 1;
        }
        if (j_6547 > 0) {
            self.f_bx_889_3(44, 50, 4, 1, ed_6557, f64::NAN);
        }
        m_6551 = ((((f_6555 * 2.0) % 1.0) * 17.0) - 8.5);;
        y_6553 = (-8);;
        'l3: while (y_6553 <= 8) {
            x_6552 = (-8);;
            'l4: while (x_6552 <= 8) {
                'c4: {
                    d_6554 = m::sqrt((((x_6552 * x_6552) + (y_6553 * y_6553)) as f64));;
                    if (d_6554 > 8.4) {
                        break 'c4;
                    }
                    if (d_6554 > 6.4) {
                        c_6548 = (if ((x_6552 + y_6553) < (-3)) { self.g_BR_6015.h_.get() } else { (if ((x_6552 + y_6553) > 5) { self.g_BR_6015.d_.get() } else { self.g_BR_6015.l_.get() }) });;
                    } else {
                        q_6550 = m::sqrt(((((x_6552 as f64) - m_6551) * ((x_6552 as f64) - m_6551)) + ((((y_6553 as f64) + 2.6) - ((m_6551 * m_6551) * 0.06)) * (((y_6553 as f64) + 2.6) - ((m_6551 * m_6551) * 0.06)))));;
                        c_6548 = (if (y_6553 > (if (x_6552 < (-2)) { 4 } else { (if (x_6552 < 3) { 3 } else { 2 }) })) { (if (y_6553 > 4) { self.g_BR_6015.m_.get() } else { self.g_BR_6015.l_.get() }) } else { (if (q_6550 < 2.9) { wh_6556.clone() } else { (if (((((x_6552 == (-4)) && (y_6553 == (-1))) || ((x_6552 == 2) && (y_6553 == (-4)))) || ((x_6552 == 4) && (y_6553 == 0))) || ((x_6552 == (-1)) && (y_6553 == 1))) { self.g_BR_6015.h_.get() } else { self.g_hx8_6098.clone() }) }) });;
                    }
                    self.f_lit_886_5((113 + x_6552), (20 + y_6553), &c_6548, 1, (if (d_6554 > 7.9) { 0.6 } else { 1.0 }));
                }
                x_6552 = x_6552 + 1;
            }
            y_6553 = y_6553 + 1;
        }
        if (snw_6558 > 0.02) {
            x_3_9229 = 9;;
            'l5: while (x_3_9229 < 20) {
                if (self.f_hsh_622_1((x_3_9229 * 3)) < snw_6558) {
                    self.f_lit_886_6(x_3_9229, 43, &wh_6556, 1.1, 0.9);
                }
                x_3_9229 = x_3_9229 + 1;
            }
            x_4_9230 = 107;;
            'l6: while (x_4_9230 < 120) {
                if (self.f_hsh_622_1((x_4_9230 * 5)) < snw_6558) {
                    self.f_lit_886_7(x_4_9230, ((20.0 - m::sqrt((0.max((71 - ((x_4_9230 - 113) * (x_4_9230 - 113)))) as f64))) + 0.5), &wh_6556, 1.15, 0.9);
                }
                x_4_9230 = x_4_9230 + 1;
            }
        }
    }

    fn f_mesh_893(&self, a_6246: &R<S24>, ra_6247: f64, b_6248: &R<S24>) -> f64 {
        let mut th_6249: f64 = f64::NAN;
        let mut u_6250: f64 = f64::NAN;
        th_6249 = (m::atan2((b_6248.y_.get() - a_6246.y_.get()), (b_6248.x_.get() - a_6246.x_.get())) / 6.283185307179586);
        u_6250 = ((th_6249 - ra_6247) * a_6246.n_.get());
        return ((th_6249 + 0.5) - ((0.5 - u_6250) / b_6248.n_.get()));
    }

    fn f_panel_925(&self) {
        let mut x_6575: i64 = 0;
        let mut y_6576: i64 = 0;
        let mut c_6577: Arr<f64> = <Arr<f64>>::u();
        y_6576 = 43;;
        'l1: while (y_6576 < 64) {
            x_6575 = 50;;
            'l2: while (x_6575 < 123) {
                'c2: {
                    if (((y_6576 == 43) || (y_6576 == 63)) && ((x_6575 < 51) || (x_6575 > 121))) {
                        break 'c2;
                    }
                    c_6577 = (if (y_6576 == 43) { self.g_BR_6015.h_.get() } else { (if (y_6576 == (43 + 1)) { self.g_BR_6015.l_.get() } else { (if (y_6576 == (43 + 2)) { self.g_BR_6015.d_.get() } else { (if (y_6576 > 61) { (if (y_6576 == 62) { self.g_BR_6015.l_.get() } else { self.g_BR_6015.d_.get() }) } else { (if (x_6575 < 52) { (if (x_6575 == 50) { self.g_BR_6015.h_.get() } else { self.g_BR_6015.m_.get() }) } else { (if (x_6575 > 120) { (if (x_6575 == 121) { self.g_BR_6015.m_.get() } else { self.g_BR_6015.d_.get() }) } else { (if (y_6576 == (43 + 3)) { self.g_PAN2_6101.clone() } else { (if (y_6576 > 58) { self.g_PAN2_6101.clone() } else { (if (((x_6575 + (y_6576 * 2)) % 23) < 2) { self.g_PAN3_6102.clone() } else { self.g_PAN_6100.clone() }) }) }) }) }) }) }) }) });;
                    self.f_lit_886_2(x_6575, y_6576, &c_6577, 1, 1);
                }
                x_6575 = x_6575 + 1;
            }
            y_6576 = y_6576 + 1;
        }
    }

    fn f_under_926(&self, g_6578: &R<S24>) {
        let mut x_6579: i64 = 0;
        let mut y_6580: i64 = 0;
        let mut d_6581: f64 = f64::NAN;
        let mut gx_6582: f64 = f64::NAN;
        let mut gy_6583: f64 = f64::NAN;
        gx_6582 = (g_6578.x_.get() + 1.0);
        gy_6583 = (g_6578.y_.get() + 1.0);
        y_6580 = i64f(m::floor((g_6578.y_.get() - g_6578.R_.get())));;
        'l1: while ((y_6580 as f64) < ((g_6578.y_.get() + g_6578.R_.get()) + 2.0)) {
            x_6579 = i64f(m::floor((g_6578.x_.get() - g_6578.R_.get())));;
            'l2: while ((x_6579 as f64) < ((g_6578.x_.get() + g_6578.R_.get()) + 3.0)) {
                d_6581 = m::sqrt(((((x_6579 as f64) - gx_6582) * ((x_6579 as f64) - gx_6582)) + (((y_6580 as f64) - gy_6583) * ((y_6580 as f64) - gy_6583))));;
                if ((((y_6580 < 62) && (y_6580 > (43 + 2))) && (d_6581 < (g_6578.R_.get() + 0.8))) && (d_6581 > (g_6578.R_.get() - 3.0))) {
                    self.f_lit_886_6(x_6579, y_6580, &self.g_PAN2_6101, 0.74, 0.8);
                }
                x_6579 = x_6579 + 1;
            }
            y_6580 = y_6580 + 1;
        }
    }

    fn f_lit_886_8(&self, x_6180: f64, y_6181: f64, c_6182: &Arr<f64>, k_6183: i64, a_6184: f64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = i64f(m::floor(x_6180));;
        y_2_8982 = i64f(m::floor(y_6181));;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182.get(0) * l_g_LB_6004.get(q_6186)) * (k_6183 as f64))), m::min(255.0, ((c_6182.get(1) * l_g_LB_6004.get((q_6186 + 1))) * (k_6183 as f64))), m::min(255.0, ((c_6182.get(2) * l_g_LB_6004.get((q_6186 + 2))) * (k_6183 as f64))), a_6184);
    }

    fn f_drawWheel_924(&self, g_6559: &R<S24>, rot_6560: f64, c_6561: &Arr<Arr<f64>>, V_6562: &R<S9>) {
        let mut a_6563: Ta<f32> = <Ta<f32>>::u();
        let mut i_6564: i64 = 0;
        let mut d_6565: f64 = f64::NAN;
        let mut u_6566: f64 = f64::NAN;
        let mut t_6567: f64 = f64::NAN;
        let mut k_6568: i64 = 0;
        let mut n_6569: f64 = f64::NAN;
        let mut R_6570: f64 = f64::NAN;
        let mut p_6571: f64 = f64::NAN;
        let mut x_6572: f64 = f64::NAN;
        let mut q_6573: f64 = f64::NAN;
        let mut al_6574: f64 = f64::NAN;
        let mut u_2_9238: f64 = f64::NAN;
        let mut q_2_9240: f64 = f64::NAN;
        a_6563 = g_6559.a_.get();
        n_6569 = g_6559.n_.get();
        R_6570 = g_6559.R_.get();
        i_6564 = 0;;
        'l1: while (i_6564 < a_6563.len()) {
            'c1: {
                p_6571 = a_6563.get(i_6564);;
                d_6565 = a_6563.get((i_6564 + 1));;
                t_6567 = a_6563.get((i_6564 + 3));;
                al_6574 = 1.0;;
                if (d_6565 > (R_6570 - 0.9)) {
                    u_6566 = ((a_6563.get((i_6564 + 2)) - rot_6560) * n_6569);;
                    u_6566 = (u_6566 - (i64f(m::floor(u_6566)) as f64));;
                    q_6573 = ((((((0.3 - m::abs((u_6566 - 0.5))) * 6.283185307179586) * R_6570) / n_6569) + 0.5) - ((d_6565 - R_6570) * 0.25));;
                    if (q_6573 <= 0.0) {
                        break 'c1;
                    }
                    al_6574 = (m::min(1.0, q_6573) * m::min(1.0, ((R_6570 + 1.9) - d_6565)));;
                    if (al_6574 <= 0.0) {
                        break 'c1;
                    }
                    k_6568 = (if (t_6567 > 0.3) { 3 } else { (if (t_6567 < (-0.4)) { 0 } else { 1 }) });;
                } else {
                    if (d_6565 > (R_6570 - 3.0)) {
                        k_6568 = (if (t_6567 > 0.15) { 3 } else { (if (t_6567 < (-0.4)) { 1 } else { 2 }) });;
                    } else {
                        if (d_6565 < g_6559.hub_.get()) {
                            k_6568 = 0;;
                        } else {
                            if tr(g_6559.sp_.get()) {
                                u_2_9238 = ((a_6563.get((i_6564 + 2)) - rot_6560) * g_6559.sp_.get());;
                                u_2_9238 = (u_2_9238 - (i64f(m::floor(u_2_9238)) as f64));;
                                q_2_9240 = (((m::abs((u_2_9238 - 0.5)) / g_6559.sp_.get()) * 6.283185307179586) * d_6565);;
                                if (q_2_9240 > 1.6) {
                                    break 'c1;
                                }
                                al_6574 = m::min(1.0, ((1.6 - q_2_9240) + 0.2));;
                                k_6568 = 2;;
                            } else {
                                k_6568 = 1;;
                            }
                        }
                    }
                }
                x_6572 = (p_6571 % 128.0);;
                self.f_lit_886_8(x_6572, ((p_6571 - x_6572) / 128.0), &c_6561.get(k_6568), 1, al_6574);
            }
            i_6564 = (i_6564 + 4);;
        }
    }

    fn f_lit_886_9(&self, x_6180: f64, y_6181: f64, c_6182: &Arr<f64>, k_6183: f64, a_6184: i64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = i64f(m::floor(x_6180));;
        y_2_8982 = i64f(m::floor(y_6181));;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182.get(0) * l_g_LB_6004.get(q_6186)) * k_6183)), m::min(255.0, ((c_6182.get(1) * l_g_LB_6004.get((q_6186 + 1))) * k_6183)), m::min(255.0, ((c_6182.get(2) * l_g_LB_6004.get((q_6186 + 2))) * k_6183)), (a_6184 as f64));
    }

    fn f_bx_889_5(&self, x_6197: f64, y_6198: f64, w_6199: i64, h_6200: i64, c_6201: &Arr<f64>, k_6202: f64) {
        let mut j_6203: i64 = 0;
        let mut i_6204: i64 = 0;
        let mut x_2_8987: i64 = 0;
        let mut y_2_8988: i64 = 0;
        x_2_8987 = i64f(m::round(x_6197));;
        y_2_8988 = i64f(m::round(y_6198));;
        j_6203 = 0;
        'l1: while (j_6203 < h_6200) {
            i_6204 = 0;
            'l2: while (i_6204 < w_6199) {
                self.f_lit_886_3((x_2_8987 + i_6204), (y_2_8988 + j_6203), &c_6201, (if k_6202.is_nan() { 1.0 } else { k_6202 }), 1);
                i_6204 = i_6204 + 1;
            }
            j_6203 = j_6203 + 1;
        }
    }

    fn f_spring_927(&self, g_6584: &R<S24>, rot_6585: f64, f_6586: f64) {
        let mut x_6587: i64 = 0;
        let mut y_6588: i64 = 0;
        let mut d_6589: f64 = f64::NAN;
        let mut u_6590: f64 = f64::NAN;
        let mut q_6592: f64 = f64::NAN;
        let mut sp_6594: f64 = f64::NAN;
        let mut r0_6595: f64 = f64::NAN;
        let mut r1_6596: f64 = f64::NAN;
        let mut q_2_9251: f64 = f64::NAN;
        sp_6594 = (if (f_6586 < 0.6) { (0.45 + ((f_6586 / 0.6) * 0.55)) } else { (if (f_6586 < 0.68) { (1.0 - self.f_sm_876(((f_6586 - 0.6) / 0.08))) } else { (((f_6586 - 0.68) / 0.32) * 0.45) }) });
        r0_6595 = (1.4 + (2.0 * sp_6594));
        r1_6596 = (3.9 + (1.7 * sp_6594));
        y_6588 = (-6);;
        'l1: while (y_6588 <= 6) {
            x_6587 = (-6);;
            'l2: while (x_6587 <= 6) {
                'c2: {
                    d_6589 = m::sqrt((((x_6587 * x_6587) + (y_6588 * y_6588)) as f64));;
                    if ((d_6589 > 5.6) || (d_6589 < 1.4)) {
                        break 'c2;
                    }
                    u_6590 = ((m::atan2((y_6588 as f64), (x_6587 as f64)) / 6.283185307179586) + rot_6585);;
                    q_6592 = ((d_6589 / 2.8) - u_6590);;
                    q_6592 = (q_6592 - (i64f(m::floor(q_6592)) as f64));;
                    self.f_lit_886_9((g_6584.x_.get() + (x_6587 as f64)), (g_6584.y_.get() + (y_6588 as f64)), &self.g_PAN2_6101, 0.86, 1);
                    q_2_9251 = ((self.f_clamp_2_0((1.2 - (m::abs((q_6592 - 0.5)) * 2.8)), 0, 1) * self.f_clamp_2_0(((d_6589 - r0_6595) + 0.5), 0, 1)) * self.f_clamp_2_0(((r1_6596 - d_6589) + 0.5), 0, 1));;
                    if (q_2_9251 > 0.0) {
                        self.f_lit_886_8((g_6584.x_.get() + (x_6587 as f64)), (g_6584.y_.get() + (y_6588 as f64)), &self.g_SIL_6106.get(3), 1, q_2_9251);
                    }
                }
                x_6587 = x_6587 + 1;
            }
            y_6588 = y_6588 + 1;
        }
        self.f_bx_889_5((g_6584.x_.get() - 1.0), (g_6584.y_.get() - 1.0), 2, 2, &self.g_BR_6015.h_.get(), f64::NAN);
    }

    fn f_rod_890_0(&self, x0_6205: f64, y0_6206: f64, x1_6207: f64, y1_6208: f64, w0_6209: f64, w1_6210: f64, c_6211: &Arr<f64>, k_6212: f64) {
        let mut dx_6213: f64 = f64::NAN;
        let mut dy_6214: f64 = f64::NAN;
        let mut L2_6215: f64 = f64::NAN;
        let mut h_6216: f64 = f64::NAN;
        let mut xa_6217: i64 = 0;
        let mut xb_6218: i64 = 0;
        let mut ya_6219: i64 = 0;
        let mut yb_6220: i64 = 0;
        let mut x_6221: i64 = 0;
        let mut y_6222: i64 = 0;
        let mut qx_6223: f64 = f64::NAN;
        let mut qy_6224: f64 = f64::NAN;
        let mut t_6225: f64 = f64::NAN;
        let mut d_6226: f64 = f64::NAN;
        dx_6213 = (x1_6207 - x0_6205);
        dy_6214 = (y1_6208 - y0_6206);
        L2_6215 = (((dx_6213 * dx_6213) + (dy_6214 * dy_6214)) + 1.1e-7);
        h_6216 = (m::max(w0_6209, w1_6210) / 2.0);
        xa_6217 = i64f(m::floor(((m::min(x0_6205, x1_6207) - h_6216) - 0.5)));
        xb_6218 = i64f(m::ceil(((m::max(x0_6205, x1_6207) + h_6216) + 0.5)));
        ya_6219 = i64f(m::floor(((m::min(y0_6206, y1_6208) - h_6216) - 0.5)));
        yb_6220 = i64f(m::ceil(((m::max(y0_6206, y1_6208) + h_6216) + 0.5)));
        y_6222 = ya_6219;;
        'l1: while (y_6222 <= yb_6220) {
            x_6221 = xa_6217;;
            'l2: while (x_6221 <= xb_6218) {
                qx_6223 = (((x_6221 as f64) + 0.5) - x0_6205);;
                qy_6224 = (((y_6222 as f64) + 0.5) - y0_6206);;
                t_6225 = self.f_clamp_2_0((((qx_6223 * dx_6213) + (qy_6224 * dy_6214)) / L2_6215), 0, 1);;
                qx_6223 = (qx_6223 - (dx_6213 * t_6225));;
                qy_6224 = (qy_6224 - (dy_6214 * t_6225));;
                d_6226 = ((((w0_6209 + ((w1_6210 - w0_6209) * t_6225)) / 2.0) + 0.5) - m::sqrt(((qx_6223 * qx_6223) + (qy_6224 * qy_6224))));;
                if (d_6226 > 0.0) {
                    self.f_lit_886_6(x_6221, y_6222, &c_6211, k_6212, (if (d_6226 > 1.0) { 1.0 } else { d_6226 }));
                }
                x_6221 = x_6221 + 1;
            }
            y_6222 = y_6222 + 1;
        }
    }

    fn f_disc3_891(&self, x0_6227: f64, y0_6228: f64, r_6229: f64, c_6230: &Arr<f64>, k_6231: f64) {
        let mut x_6232: i64 = 0;
        let mut y_6233: i64 = 0;
        let mut d_6234: f64 = f64::NAN;
        y_6233 = i64f(m::floor(((y0_6228 - r_6229) - 0.5)));;
        'l1: while ((y_6233 as f64) <= ((y0_6228 + r_6229) + 0.5)) {
            x_6232 = i64f(m::floor(((x0_6227 - r_6229) - 0.5)));;
            'l2: while ((x_6232 as f64) <= ((x0_6227 + r_6229) + 0.5)) {
                d_6234 = ((r_6229 + 0.5) - m::sqrt((((((x_6232 as f64) + 0.5) - x0_6227) * (((x_6232 as f64) + 0.5) - x0_6227)) + ((((y_6233 as f64) + 0.5) - y0_6228) * (((y_6233 as f64) + 0.5) - y0_6228)))));;
                if (d_6234 > 0.0) {
                    self.f_lit_886_6(x_6232, y_6233, &c_6230, (k_6231 * (1.12 - ((0.22 * ((((y_6233 as f64) + 0.5) - y0_6228) + ((((x_6232 as f64) + 0.5) - x0_6227) * 0.6))) / r_6229))), (if (d_6234 > 1.0) { 1.0 } else { d_6234 }));
                }
                x_6232 = x_6232 + 1;
            }
            y_6233 = y_6233 + 1;
        }
    }

    fn f_crank_928(&self, g_6597: &R<S24>, rot_6598: f64) {
        let mut u_6599: f64 = f64::NAN;
        let mut x_6600: f64 = f64::NAN;
        let mut y_6601: f64 = f64::NAN;
        u_6599 = (rot_6598 * 6.283185307179586);
        x_6600 = (g_6597.x_.get() + (5.6 * m::cos(u_6599)));
        y_6601 = (g_6597.y_.get() + (5.6 * m::sin(u_6599)));
        self.f_rod_890_0(g_6597.x_.get(), g_6597.y_.get(), x_6600, y_6601, 2.1, 1.7, &self.g_BR_6015.l_.get(), 1.05);
        self.f_disc3_891(g_6597.x_.get(), g_6597.y_.get(), 1.4, &self.g_BR_6015.h_.get(), 1.0);
        self.f_disc3_891(x_6600, y_6601, 1.9, &self.g_KNOB_6111, 1.05);
    }

    fn f_rod_890_1(&self, x0_6205: f64, y0_6206: f64, x1_6207: f64, y1_6208: f64, w0_6209: f64, w1_6210: f64, c_6211: &Arr<f64>, k_6212: i64) {
        let mut dx_6213: f64 = f64::NAN;
        let mut dy_6214: f64 = f64::NAN;
        let mut L2_6215: f64 = f64::NAN;
        let mut h_6216: f64 = f64::NAN;
        let mut xa_6217: i64 = 0;
        let mut xb_6218: i64 = 0;
        let mut ya_6219: i64 = 0;
        let mut yb_6220: i64 = 0;
        let mut x_6221: i64 = 0;
        let mut y_6222: i64 = 0;
        let mut qx_6223: f64 = f64::NAN;
        let mut qy_6224: f64 = f64::NAN;
        let mut t_6225: f64 = f64::NAN;
        let mut d_6226: f64 = f64::NAN;
        dx_6213 = (x1_6207 - x0_6205);
        dy_6214 = (y1_6208 - y0_6206);
        L2_6215 = (((dx_6213 * dx_6213) + (dy_6214 * dy_6214)) + 1.1e-7);
        h_6216 = (m::max(w0_6209, w1_6210) / 2.0);
        xa_6217 = i64f(m::floor(((m::min(x0_6205, x1_6207) - h_6216) - 0.5)));
        xb_6218 = i64f(m::ceil(((m::max(x0_6205, x1_6207) + h_6216) + 0.5)));
        ya_6219 = i64f(m::floor(((m::min(y0_6206, y1_6208) - h_6216) - 0.5)));
        yb_6220 = i64f(m::ceil(((m::max(y0_6206, y1_6208) + h_6216) + 0.5)));
        y_6222 = ya_6219;;
        'l1: while (y_6222 <= yb_6220) {
            x_6221 = xa_6217;;
            'l2: while (x_6221 <= xb_6218) {
                qx_6223 = (((x_6221 as f64) + 0.5) - x0_6205);;
                qy_6224 = (((y_6222 as f64) + 0.5) - y0_6206);;
                t_6225 = self.f_clamp_2_0((((qx_6223 * dx_6213) + (qy_6224 * dy_6214)) / L2_6215), 0, 1);;
                qx_6223 = (qx_6223 - (dx_6213 * t_6225));;
                qy_6224 = (qy_6224 - (dy_6214 * t_6225));;
                d_6226 = ((((w0_6209 + ((w1_6210 - w0_6209) * t_6225)) / 2.0) + 0.5) - m::sqrt(((qx_6223 * qx_6223) + (qy_6224 * qy_6224))));;
                if (d_6226 > 0.0) {
                    self.f_lit_886_5(x_6221, y_6222, &c_6211, k_6212, (if (d_6226 > 1.0) { 1.0 } else { d_6226 }));
                }
                x_6221 = x_6221 + 1;
            }
            y_6222 = y_6222 + 1;
        }
    }

    fn f_escape_929(&self, S_6602: &R<S6>) {
        let mut x_6603: i64 = 0;
        let mut y_6604: i64 = 0;
        let mut i_6605: i64 = 0;
        let mut d_6606: f64 = f64::NAN;
        let mut a_6607: f64 = f64::NAN;
        let mut c_6608: Arr<f64> = <Arr<f64>>::u();
        let mut tk_6609: f64 = f64::NAN;
        let mut an_6610: f64 = f64::NAN;
        let mut u_6611: f64 = f64::NAN;
        let mut a_3_9256: f64 = f64::NAN;
        tk_6609 = (S_6602.tk_.get() - (i64f(m::floor(S_6602.tk_.get())) as f64));
        an_6610 = ((((if ((i64f(m::floor(S_6602.tk_.get())) % 2) != 0) { 1 } else { (-1) }) as f64) * (1.0 - (2.0 * self.f_sm_876((tk_6609 * 4.0))))) * 0.26);
        u_6611 = (((i64f(m::floor(S_6602.tk_.get())) as f64) + self.f_sm_876((tk_6609 * 4.0))) / 24.0);
        y_6604 = (-7);;
        'l1: while (y_6604 <= 7) {
            x_6603 = (-7);;
            'l2: while (x_6603 <= 7) {
                'c2: {
                    d_6606 = m::sqrt((((x_6603 * x_6603) + (y_6604 * y_6604)) as f64));;
                    if (d_6606 > 5.6) {
                        break 'c2;
                    }
                    a_6607 = (((m::atan2((y_6604 as f64), (x_6603 as f64)) / 6.283185307179586) - u_6611) * 12.0);;
                    a_6607 = (a_6607 - (i64f(m::floor(a_6607)) as f64));;
                    if (d_6606 > 3.7) {
                        if (a_6607 > ((5.7 - d_6606) * 0.42)) {
                            break 'c2;
                        }
                        c_6608 = self.g_COP_6105.get(3);;
                    } else {
                        c_6608 = (if (d_6606 > 2.5) { self.g_COP_6105.get(2) } else { (if (d_6606 < 1.3) { self.g_BR_6015.h_.get() } else { self.g_COP_6105.get(1) }) });;
                    }
                    self.f_lit_886_2((114 + x_6603), (55 + y_6604), &c_6608, 1, 1);
                }
                x_6603 = x_6603 + 1;
            }
            y_6604 = y_6604 + 1;
        }
        i_6605 = (-1);;
        'l3: while (i_6605 < 2) {
            a_3_9256 = (an_6610 + ((i_6605 as f64) * 0.95));;
            self.f_rod_890_0(114.6, 47.2, (114.6 + (5.8 * m::sin(a_3_9256))), (47.8 + (3.9 * m::cos(a_3_9256))), 1.8, 1.4, &self.g_SIL_6106.get(2), 1.05);
            self.f_rod_890_1((114.6 + (5.8 * m::sin(a_3_9256))), (47.8 + (3.9 * m::cos(a_3_9256))), (114.6 + (5.2 * m::sin(a_3_9256))), (47.8 + (6.0 * m::cos(a_3_9256))), 1.4, 1.2, &self.g_SIL_6106.get(3), 1);
            i_6605 = (i_6605 + 2);;
        }
        self.f_disc3_891(114.6, 47.2, 1.5, &self.g_BR_6015.h_.get(), 1.05);
    }

    fn f_rime_930(&self, co_6612: f64) {
        let mut x_6613: i64 = 0;
        let mut n_6614: f64 = f64::NAN;
        x_6613 = 51;
        'l1: while (x_6613 < 122) {
            n_6614 = self.f_nt1_882(((x_6613 as f64) * 0.5), 3);
            if (n_6614 < (co_6612 * 1.1)) {
                self.f_lit_886_6(x_6613, 43, &self.g_WH3_6122, 1.15, 0.95);
            }
            if (n_6614 < (co_6612 * 0.55)) {
                self.f_lit_886_6(x_6613, (43 + 1), &self.g_WH3_6122, 1.05, 0.8);
            }
            if (self.f_hsh_622_1((x_6613 * 7)) < (co_6612 * 0.4)) {
                self.f_lit_886_5(x_6613, 62, &self.g_WH3_6122, 1, 0.8);
            }
            x_6613 = x_6613 + 1;
        }
    }

    fn f_kase_931(&self, S_6615: &R<S6>, V_6616: &R<S9>) {
        let mut i_6617: i64 = 0;
        let mut r0_6618: f64 = f64::NAN;
        let mut r1_6619: f64 = f64::NAN;
        let mut r2_6620: f64 = f64::NAN;
        let mut r3_6621: f64 = f64::NAN;
        r0_6618 = (S_6615.ph_.get() * 4.8);
        r1_6619 = self.f_mesh_893(&self.g_G_6017.get(0), r0_6618, &self.g_G_6017.get(1));
        r2_6620 = self.f_mesh_893(&self.g_G_6017.get(1), r1_6619, &self.g_G_6017.get(2));
        r3_6621 = self.f_mesh_893(&self.g_G_6017.get(0), r0_6618, &self.g_G_6017.get(3));
        self.f_panel_925();
        i_6617 = 0;;
        'l1: while (i_6617 < 4) {
            self.f_under_926(&self.g_G_6017.get(i_6617));
            i_6617 = i_6617 + 1;
        }
        self.f_drawWheel_924(&self.g_G_6017.get(1), r1_6619, &self.g_COP_6105, &V_6616);
        self.f_drawWheel_924(&self.g_G_6017.get(2), r2_6620, &self.g_GOLD_6104, &V_6616);
        self.f_drawWheel_924(&self.g_G_6017.get(0), r0_6618, &self.g_GOLD_6104, &V_6616);
        self.f_drawWheel_924(&self.g_G_6017.get(3), r3_6621, &self.g_SIL_6106, &V_6616);
        self.f_spring_927(&self.g_G_6017.get(2), r2_6620, V_6616.f_.get());
        self.f_crank_928(&self.g_G_6017.get(3), r3_6621);
        self.f_escape_929(&S_6615);
        if (V_6616.cold_.get() > 0.02) {
            self.f_rime_930(V_6616.cold_.get());
        }
    }

    fn f_lit_886_10(&self, x_6180: f64, y_6181: i64, c_6182: &Arr<f64>, k_6183: f64, a_6184: i64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = i64f(m::floor(x_6180));;
        y_2_8982 = y_6181;;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182.get(0) * l_g_LB_6004.get(q_6186)) * k_6183)), m::min(255.0, ((c_6182.get(1) * l_g_LB_6004.get((q_6186 + 1))) * k_6183)), m::min(255.0, ((c_6182.get(2) * l_g_LB_6004.get((q_6186 + 2))) * k_6183)), (a_6184 as f64));
    }

    fn f_rod_890_2(&self, x0_6205: i64, y0_6206: i64, x1_6207: f64, y1_6208: f64, w0_6209: f64, w1_6210: f64, c_6211: &Arr<f64>, k_6212: i64) {
        let mut dx_6213: f64 = f64::NAN;
        let mut dy_6214: f64 = f64::NAN;
        let mut L2_6215: f64 = f64::NAN;
        let mut h_6216: f64 = f64::NAN;
        let mut xa_6217: i64 = 0;
        let mut xb_6218: i64 = 0;
        let mut ya_6219: i64 = 0;
        let mut yb_6220: i64 = 0;
        let mut x_6221: i64 = 0;
        let mut y_6222: i64 = 0;
        let mut qx_6223: f64 = f64::NAN;
        let mut qy_6224: f64 = f64::NAN;
        let mut t_6225: f64 = f64::NAN;
        let mut d_6226: f64 = f64::NAN;
        dx_6213 = (x1_6207 - (x0_6205 as f64));
        dy_6214 = (y1_6208 - (y0_6206 as f64));
        L2_6215 = (((dx_6213 * dx_6213) + (dy_6214 * dy_6214)) + 1.1e-7);
        h_6216 = (m::max(w0_6209, w1_6210) / 2.0);
        xa_6217 = i64f(m::floor(((m::min((x0_6205 as f64), x1_6207) - h_6216) - 0.5)));
        xb_6218 = i64f(m::ceil(((m::max((x0_6205 as f64), x1_6207) + h_6216) + 0.5)));
        ya_6219 = i64f(m::floor(((m::min((y0_6206 as f64), y1_6208) - h_6216) - 0.5)));
        yb_6220 = i64f(m::ceil(((m::max((y0_6206 as f64), y1_6208) + h_6216) + 0.5)));
        y_6222 = ya_6219;;
        'l1: while (y_6222 <= yb_6220) {
            x_6221 = xa_6217;;
            'l2: while (x_6221 <= xb_6218) {
                qx_6223 = (((x_6221 as f64) + 0.5) - (x0_6205 as f64));;
                qy_6224 = (((y_6222 as f64) + 0.5) - (y0_6206 as f64));;
                t_6225 = self.f_clamp_2_0((((qx_6223 * dx_6213) + (qy_6224 * dy_6214)) / L2_6215), 0, 1);;
                qx_6223 = (qx_6223 - (dx_6213 * t_6225));;
                qy_6224 = (qy_6224 - (dy_6214 * t_6225));;
                d_6226 = ((((w0_6209 + ((w1_6210 - w0_6209) * t_6225)) / 2.0) + 0.5) - m::sqrt(((qx_6223 * qx_6223) + (qy_6224 * qy_6224))));;
                if (d_6226 > 0.0) {
                    self.f_lit_886_5(x_6221, y_6222, &c_6211, k_6212, (if (d_6226 > 1.0) { 1.0 } else { d_6226 }));
                }
                x_6221 = x_6221 + 1;
            }
            y_6222 = y_6222 + 1;
        }
    }

    fn f_topside_932(&self, S_6622: &R<S6>, V_6623: &R<S9>) {
        let mut x_6624: i64 = 0;
        let mut y_6625: i64 = 0;
        let mut i_6626: i64 = 0;
        let mut d_6627: f64 = f64::NAN;
        let mut u_6628: f64 = f64::NAN;
        let mut a_6630: f64 = f64::NAN;
        let mut r_6631: f64 = f64::NAN;
        let mut k_6632: f64 = f64::NAN;
        let mut an_6633: f64 = f64::NAN;
        let mut wt_6634: [f64; 3] = <[f64; 3]>::u();
        let mut x_2_9259: i64 = 0;
        let mut d_3_9262: f64 = f64::NAN;
        let mut y_2_9263: i64 = 0;
        let mut y_4_9265: i64 = 0;
        let mut a_2_9267: f64 = f64::NAN;
        wt_6634 = [254.0001, 254.0001, 254.0001];
        x_6624 = (-12);;
        'l1: while (x_6624 <= 12) {
            u_6628 = m::sqrt((1.0 - (((x_6624 * x_6624) as f64) / 156.0)));;
            d_6627 = (((m::asin(((x_6624 as f64) / 12.6)) / 6.283185307179586) * 40.0) - (S_6622.ph_.get() * 24.0));;
            d_6627 = (d_6627 - (i64f(m::floor(d_6627)) as f64));;
            y_6625 = i64f(m::round((-2.0 * u_6628)));;
            'l2: while (y_6625 <= i64f(m::round((1.4 * u_6628)))) {
                self.f_lit_886_2((71 + x_6624), (40 + y_6625), &(if (y_6625 < 0) { self.g_BR_6015.m_.get() } else { self.g_BR_6015.l_.get() }), 1, 1);
                y_6625 = y_6625 + 1;
            }
            y_2_9263 = (i64f(m::round((1.4 * u_6628))) + 1);;
            self.f_lit_886_2((71 + x_6624), (40 + y_2_9263), &(if (d_6627 < 0.5) { self.g_BR_6015.h_.get() } else { self.g_BR_6015.d_.get() }), 1, 1);
            self.f_lit_886_3((71 + x_6624), ((40 + y_2_9263) + 1), &(if (d_6627 < 0.5) { self.g_BR_6015.m_.get() } else { self.g_BR_6015.d_.get() }), (if (d_6627 < 0.5) { 1.0 } else { 0.8 }), 1);
            x_6624 = x_6624 + 1;
        }
        an_6633 = V_6623.chi_.get();;
        k_6632 = (if (an_6633 > 0.0) { ((m::sin((S_6622.t_.get() * 15.0)) * 0.5) * an_6633) } else { 0.0 });;
        y_4_9265 = 0;;
        'l3: while (y_4_9265 < 6) {
            r_6631 = vg(&([1.6, 2.6, 3.2, 3.5, 3.8, 4.8]), y_4_9265);;
            x_2_9259 = (-5);;
            'l4: while (x_2_9259 < 5) {
                if (m::abs(((x_2_9259 as f64) + 0.5)) < r_6631) {
                    self.f_lit_886_10((((59 + x_2_9259) as f64) + k_6632), (36 + y_4_9265), &(if (x_2_9259 < (-1)) { self.g_COP_6105.get(3) } else { (if (x_2_9259 < 2) { self.g_COP_6105.get(2) } else { self.g_COP_6105.get(1) }) }), (if (y_4_9265 == 5) { 0.9 } else { 1.05 }), 1);
                }
                x_2_9259 = x_2_9259 + 1;
            }
            y_4_9265 = y_4_9265 + 1;
        }
        self.f_lit_886_2(58, 35, &self.g_BR_6015.h_.get(), 1, 1);
        self.f_lit_886_2(59, 35, &self.g_BR_6015.m_.get(), 1, 1);
        self.f_lit_886_2(58, 42, &self.g_BR_6015.d_.get(), 1, 1);
        self.f_lit_886_2(59, 42, &self.g_BR_6015.d_.get(), 1, 1);
        a_6630 = 0.0;;
        i_6626 = 0;;
        'l5: while (i_6626 < 3) {
            d_3_9262 = (((V_6623.f_.get() - ((i_6626 as f64) * 0.022)) + 1.012) % 1.0);;
            if (d_3_9262 < 0.024) {
                a_6630 = m::max(a_6630, (if (d_3_9262 < 0.012) { self.f_sm_876((d_3_9262 / 0.012)) } else { (1.0 - self.f_sm_876(((d_3_9262 - 0.012) / 0.012))) }));;
            }
            i_6626 = i_6626 + 1;
        }
        a_2_9267 = (0.75 - (a_6630 * 1.0));;
        self.f_rod_890_2(67, 43, ((67.0 + (7.5 * m::sin(a_2_9267))) - 1.0), (43.0 - (7.5 * m::cos(a_2_9267))), 1.3, 1.3, &self.g_BR_6015.l_.get(), 1);
        self.f_disc3_891(((67.0 + (7.5 * m::sin(a_2_9267))) - 1.0), (43.0 - (7.5 * m::cos(a_2_9267))), 1.7, &self.g_BR_6015.h_.get(), 1.0);
    }

    fn f_bx_889_6(&self, x_6197: f64, y_6198: i64, w_6199: i64, h_6200: i64, c_6201: &Arr<f64>, k_6202: f64) {
        let mut j_6203: i64 = 0;
        let mut i_6204: i64 = 0;
        let mut x_2_8987: i64 = 0;
        let mut y_2_8988: i64 = 0;
        x_2_8987 = i64f(m::round(x_6197));;
        y_2_8988 = y_6198;;
        j_6203 = 0;
        'l1: while (j_6203 < h_6200) {
            i_6204 = 0;
            'l2: while (i_6204 < w_6199) {
                self.f_lit_886_3((x_2_8987 + i_6204), (y_2_8988 + j_6203), &c_6201, (if k_6202.is_nan() { 1.0 } else { k_6202 }), 1);
                i_6204 = i_6204 + 1;
            }
            j_6203 = j_6203 + 1;
        }
    }

    fn f_rod_890_3(&self, x0_6205: f64, y0_6206: i64, x1_6207: f64, y1_6208: f64, w0_6209: i64, w1_6210: i64, c_6211: &Arr<f64>, k_6212: f64) {
        let mut dx_6213: f64 = f64::NAN;
        let mut dy_6214: f64 = f64::NAN;
        let mut L2_6215: f64 = f64::NAN;
        let mut h_6216: f64 = f64::NAN;
        let mut xa_6217: i64 = 0;
        let mut xb_6218: i64 = 0;
        let mut ya_6219: i64 = 0;
        let mut yb_6220: i64 = 0;
        let mut x_6221: i64 = 0;
        let mut y_6222: i64 = 0;
        let mut qx_6223: f64 = f64::NAN;
        let mut qy_6224: f64 = f64::NAN;
        let mut t_6225: f64 = f64::NAN;
        let mut d_6226: f64 = f64::NAN;
        dx_6213 = (x1_6207 - x0_6205);
        dy_6214 = (y1_6208 - (y0_6206 as f64));
        L2_6215 = (((dx_6213 * dx_6213) + (dy_6214 * dy_6214)) + 1.1e-7);
        h_6216 = ((w0_6209.max(w1_6210) as f64) / 2.0);
        xa_6217 = i64f(m::floor(((m::min(x0_6205, x1_6207) - h_6216) - 0.5)));
        xb_6218 = i64f(m::ceil(((m::max(x0_6205, x1_6207) + h_6216) + 0.5)));
        ya_6219 = i64f(m::floor(((m::min((y0_6206 as f64), y1_6208) - h_6216) - 0.5)));
        yb_6220 = i64f(m::ceil(((m::max((y0_6206 as f64), y1_6208) + h_6216) + 0.5)));
        y_6222 = ya_6219;;
        'l1: while (y_6222 <= yb_6220) {
            x_6221 = xa_6217;;
            'l2: while (x_6221 <= xb_6218) {
                qx_6223 = (((x_6221 as f64) + 0.5) - x0_6205);;
                qy_6224 = (((y_6222 as f64) + 0.5) - (y0_6206 as f64));;
                t_6225 = self.f_clamp_2_0((((qx_6223 * dx_6213) + (qy_6224 * dy_6214)) / L2_6215), 0, 1);;
                qx_6223 = (qx_6223 - (dx_6213 * t_6225));;
                qy_6224 = (qy_6224 - (dy_6214 * t_6225));;
                d_6226 = (((((w0_6209 as f64) + (((w1_6210 - w0_6209) as f64) * t_6225)) / 2.0) + 0.5) - m::sqrt(((qx_6223 * qx_6223) + (qy_6224 * qy_6224))));;
                if (d_6226 > 0.0) {
                    self.f_lit_886_6(x_6221, y_6222, &c_6211, k_6212, (if (d_6226 > 1.0) { 1.0 } else { d_6226 }));
                }
                x_6221 = x_6221 + 1;
            }
            y_6222 = y_6222 + 1;
        }
    }

    fn f_rod_890_4(&self, x0_6205: f64, y0_6206: i64, x1_6207: f64, y1_6208: f64, w0_6209: f64, w1_6210: f64, c_6211: &Arr<f64>, k_6212: i64) {
        let mut dx_6213: f64 = f64::NAN;
        let mut dy_6214: f64 = f64::NAN;
        let mut L2_6215: f64 = f64::NAN;
        let mut h_6216: f64 = f64::NAN;
        let mut xa_6217: i64 = 0;
        let mut xb_6218: i64 = 0;
        let mut ya_6219: i64 = 0;
        let mut yb_6220: i64 = 0;
        let mut x_6221: i64 = 0;
        let mut y_6222: i64 = 0;
        let mut qx_6223: f64 = f64::NAN;
        let mut qy_6224: f64 = f64::NAN;
        let mut t_6225: f64 = f64::NAN;
        let mut d_6226: f64 = f64::NAN;
        dx_6213 = (x1_6207 - x0_6205);
        dy_6214 = (y1_6208 - (y0_6206 as f64));
        L2_6215 = (((dx_6213 * dx_6213) + (dy_6214 * dy_6214)) + 1.1e-7);
        h_6216 = (m::max(w0_6209, w1_6210) / 2.0);
        xa_6217 = i64f(m::floor(((m::min(x0_6205, x1_6207) - h_6216) - 0.5)));
        xb_6218 = i64f(m::ceil(((m::max(x0_6205, x1_6207) + h_6216) + 0.5)));
        ya_6219 = i64f(m::floor(((m::min((y0_6206 as f64), y1_6208) - h_6216) - 0.5)));
        yb_6220 = i64f(m::ceil(((m::max((y0_6206 as f64), y1_6208) + h_6216) + 0.5)));
        y_6222 = ya_6219;;
        'l1: while (y_6222 <= yb_6220) {
            x_6221 = xa_6217;;
            'l2: while (x_6221 <= xb_6218) {
                qx_6223 = (((x_6221 as f64) + 0.5) - x0_6205);;
                qy_6224 = (((y_6222 as f64) + 0.5) - (y0_6206 as f64));;
                t_6225 = self.f_clamp_2_0((((qx_6223 * dx_6213) + (qy_6224 * dy_6214)) / L2_6215), 0, 1);;
                qx_6223 = (qx_6223 - (dx_6213 * t_6225));;
                qy_6224 = (qy_6224 - (dy_6214 * t_6225));;
                d_6226 = ((((w0_6209 + ((w1_6210 - w0_6209) * t_6225)) / 2.0) + 0.5) - m::sqrt(((qx_6223 * qx_6223) + (qy_6224 * qy_6224))));;
                if (d_6226 > 0.0) {
                    self.f_lit_886_5(x_6221, y_6222, &c_6211, k_6212, (if (d_6226 > 1.0) { 1.0 } else { d_6226 }));
                }
                x_6221 = x_6221 + 1;
            }
            y_6222 = y_6222 + 1;
        }
    }

    fn f_governor_933(&self, S_6635: &R<S6>, V_6636: &R<S9>) {
        let mut X_6637: f64 = f64::NAN;
        let mut a_6638: f64 = f64::NAN;
        let mut i_6639: i64 = 0;
        let mut u_6640: f64 = f64::NAN;
        let mut x_6641: f64 = f64::NAN;
        let mut z_6642: f64 = f64::NAN;
        let mut y_6643: f64 = f64::NAN;
        let mut sl_6644: f64 = f64::NAN;
        let mut hy_6645: i64 = 0;
        let mut i_2_9268: i64 = 0;
        let mut u_3_9270: f64 = f64::NAN;
        let mut z_3_9272: f64 = f64::NAN;
        let mut x_3_9274: f64 = f64::NAN;
        let mut y_3_9276: f64 = f64::NAN;
        X_6637 = 99.5;
        a_6638 = (0.42 + ((0.42 * S_6635.pc_.get()) * (1.0 + (0.12 * m::sin(S_6635.gu_.get())))));
        hy_6645 = 29;
        if (a_6638 > 1.2) {
            a_6638 = 1.2;;
        }
        if (a_6638 < 0.5) {
            a_6638 = 0.5;;
        }
        sl_6644 = ((hy_6645 as f64) + (14.5 * m::cos(a_6638)));;
        self.f_bx_889_6((X_6637 - 3.5), 42, 7, 1, &self.g_BR_6015.m_.get(), f64::NAN);
        self.f_bx_889_6((X_6637 - 2.5), 41, 5, 1, &self.g_BR_6015.l_.get(), f64::NAN);
        i_6639 = 0;;
        'l1: while (i_6639 < 2) {
            'c1: {
                u_6640 = (((S_6635.gv_.get() * 6.283185307179586) * 0.5) + ((i_6639 as f64) * std::f64::consts::PI));;
                z_6642 = m::sin(u_6640);;
                if (z_6642 > 0.0) {
                    break 'c1;
                }
                x_6641 = ((10.5 * m::sin(a_6638)) * m::cos(u_6640));;
                y_6643 = (((hy_6645 as f64) + (10.5 * m::cos(a_6638))) + (z_6642 * 1.2));;
                self.f_rod_890_3(X_6637, hy_6645, (X_6637 + x_6641), y_6643, 1, 1, &self.g_BR_6015.m_.get(), 0.95);
                self.f_rod_890_0((X_6637 + (x_6641 * 0.7)), (y_6643 - ((y_6643 - (hy_6645 as f64)) * 0.3)), X_6637, sl_6644, 0.8, 0.8, &self.g_BR_6015.m_.get(), 0.9);
                self.f_disc3_891((X_6637 + x_6641), y_6643, 2.1, &self.g_K_f06070_6071, 0.88);
            }
            i_6639 = i_6639 + 1;
        }
        self.f_bx_889_6((X_6637 - 1.0), (hy_6645 - 2), 2, 14, &self.g_BR_6015.l_.get(), f64::NAN);
        self.f_bx_889_6((X_6637 - 2.0), (hy_6645 - 1), 4, 2, &self.g_BR_6015.h_.get(), f64::NAN);
        self.f_bx_889_5((X_6637 - 2.0), (sl_6644 - 1.0), 4, 2, &self.g_BR_6015.h_.get(), f64::NAN);
        self.f_bx_889_6((X_6637 - 0.5), (hy_6645 - 4), 1, 2, &self.g_BR_6015.h_.get(), f64::NAN);
        i_2_9268 = 0;;
        'l2: while (i_2_9268 < 2) {
            'c2: {
                u_3_9270 = (((S_6635.gv_.get() * 6.283185307179586) * 0.5) + ((i_2_9268 as f64) * std::f64::consts::PI));;
                z_3_9272 = m::sin(u_3_9270);;
                if (z_3_9272 <= 0.0) {
                    break 'c2;
                }
                x_3_9274 = ((10.5 * m::sin(a_6638)) * m::cos(u_3_9270));;
                y_3_9276 = (((hy_6645 as f64) + (10.5 * m::cos(a_6638))) + (z_3_9272 * 1.2));;
                self.f_rod_890_4(X_6637, hy_6645, (X_6637 + x_3_9274), y_3_9276, 1.1, 1.1, &self.g_BR_6015.h_.get(), 1);
                self.f_rod_890_1((X_6637 + (x_3_9274 * 0.7)), (y_3_9276 - ((y_3_9276 - (hy_6645 as f64)) * 0.3)), X_6637, sl_6644, 0.9, 0.9, &self.g_BR_6015.l_.get(), 1);
                self.f_disc3_891((X_6637 + x_3_9274), y_3_9276, 2.5, &self.g_K_ff7080_6075, 1.08);
            }
            i_2_9268 = i_2_9268 + 1;
        }
    }

    fn f_comet_940(&self, S_6754: &R<S6>, V_6755: &R<S9>, back_6756: bool) {
        let l_g_COM_6023 = self.g_COM_6023.sl();
        let mut u_6757: f64 = f64::NAN;
        let mut i_6758: i64 = 0;
        let mut X_6759: f64 = f64::NAN;
        let mut Z_6760: f64 = f64::NAN;
        let mut p_6761: f64 = f64::NAN;
        let mut x_6762: f64 = f64::NAN;
        let mut y_6763: f64 = f64::NAN;
        let mut a_6764: f64 = f64::NAN;
        let mut dx_6765: f64 = f64::NAN;
        let mut dy_6766: f64 = f64::NAN;
        let mut d_6767: f64 = f64::NAN;
        let mut k_6768: f64 = f64::NAN;
        let mut j_6769: i64 = 0;
        let mut c_6770: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut w_6771: f64 = f64::NAN;
        let mut tx_6772: f64 = f64::NAN;
        let mut ty_6773: f64 = f64::NAN;
        let mut l_6774: f64 = f64::NAN;
        let mut i_2_9334: i64 = 0;
        let mut a_2_9335: f64 = f64::NAN;
        let mut X_2_9336: f64 = f64::NAN;
        let mut j_2_9337: i64 = 0;
        let mut dx_2_9338: f64 = f64::NAN;
        let mut dy_2_9339: f64 = f64::NAN;
        let mut w_3_9341: f64 = f64::NAN;
        let mut tx_3_9343: f64 = f64::NAN;
        let mut ty_3_9345: f64 = f64::NAN;
        u_6757 = ((V_6755.f_.get() - 0.3) / 0.22);
        c_6770 = Arr::<Arr<f64>>::of(vec![self.g_K_e8fcff_6070.clone(), self.g_K_90d8ff_6062.clone(), self.g_K_58a0f0_6051.clone()]);
        if ((u_6757 <= 0.0) || (u_6757 >= 1.0)) {
            return;
        }
        i_6758 = i64f(m::floor((u_6757 * 199.0)));;
        a_6764 = ((u_6757 * 199.0) - (i_6758 as f64));;
        X_6759 = (l_g_COM_6023.get((i_6758 * 2)) + ((l_g_COM_6023.get(((i_6758 * 2) + 2)) - l_g_COM_6023.get((i_6758 * 2))) * a_6764));;
        Z_6760 = (l_g_COM_6023.get(((i_6758 * 2) + 1)) + ((l_g_COM_6023.get(((i_6758 * 2) + 3)) - l_g_COM_6023.get(((i_6758 * 2) + 1))) * a_6764));;
        if ((Z_6760 < 0.0) != back_6756) {
            return;
        }
        X_2_9336 = ((-X_6759) * -1.0);;
        p_6761 = (1.0 / (1.0 - (self.f_clamp_2_0(Z_6760, (-90), 70) / 180.0)));;
        x_6762 = (71.0 + (X_2_9336 * p_6761));;
        y_6763 = ((15.0 - (X_2_9336 * 0.17)) + ((Z_6760 * 0.2) * p_6761));;
        if (x_6762 > 150.0) {
            return;
        }
        j_6769 = 0;; dx_6765 = 71.0;; dy_6766 = 7.0;;
        'l1: while (j_6769 < 12) {
            w_6771 = (((j_6769 + 1) as f64) / 12.0);;
            tx_6772 = (71.0 + ((x_6762 - 71.0) * w_6771));;
            ty_6773 = ((7.0 + ((y_6763 - 7.0) * w_6771)) - ((9.0 * w_6771) * (1.0 - w_6771)));;
            self.f_rod_890_0(dx_6765, dy_6766, tx_6772, ty_6773, 0.75, 0.75, &self.g_BR_6015.l_.get(), 1.1);
            dx_6765 = tx_6772;;
            dy_6766 = ty_6773;;
            j_6769 = j_6769 + 1;
        }
        dx_2_9338 = (x_6762 - 71.0);;
        dy_2_9339 = (y_6763 - 20.0);;
        d_6767 = (m::sqrt(((dx_2_9338 * dx_2_9338) + (dy_2_9339 * dy_2_9339))) + 1.1e-7);;
        dx_2_9338 = (dx_2_9338 / d_6767);;
        dy_2_9339 = (dy_2_9339 / d_6767);;
        l_6774 = (self.f_clamp_2_0((300.0 / d_6767), 8, 13) * p_6761);;
        j_2_9337 = (-1);;
        'l2: while (j_2_9337 < 2) {
            w_3_9341 = (l_6774 * (if (j_2_9337 != 0) { 0.72 } else { 1.0 }));;
            i_2_9334 = 0;;
            'l3: while (i_2_9334 < 6) {
                a_2_9335 = ((i_2_9334 as f64) / 6.0);;
                k_6768 = (((i_2_9334 + 1) as f64) / 6.0);;
                tx_3_9343 = ((j_2_9337 as f64) * (0.8 + (1.7 * a_2_9335)));;
                ty_3_9345 = ((j_2_9337 as f64) * (0.8 + (1.7 * k_6768)));;
                self.f_rod_890_0(((x_6762 + ((dx_2_9338 * w_3_9341) * a_2_9335)) - (dy_2_9339 * tx_3_9343)), ((y_6763 + ((dy_2_9339 * w_3_9341) * a_2_9335)) + (dx_2_9338 * tx_3_9343)), ((x_6762 + ((dx_2_9338 * w_3_9341) * k_6768)) - (dy_2_9339 * ty_3_9345)), ((y_6763 + ((dy_2_9339 * w_3_9341) * k_6768)) + (dx_2_9338 * ty_3_9345)), ((2.2 * (1.0 - a_2_9335)) + 0.5), ((2.2 * (1.0 - k_6768)) + 0.5), &(if (a_2_9335 < 0.4) { c_6770.get(1) } else { (if (j_2_9337 != 0) { c_6770.get(2) } else { self.g_BR_6015.h_.get() }) }), 1.15);
                i_2_9334 = i_2_9334 + 1;
            }
            j_2_9337 = j_2_9337 + 1;
        }
        self.f_disc3_891(x_6762, y_6763, (2.6 * p_6761), &c_6770.get(0), 1.15);
    }

    fn f_armAt_909_1(&self, S_6343: &R<S6>, i_6344: f64, u_6345: i64) {
        let mut P_6346: R<S17> = <R<S17>>::u();
        let mut q_6347: [f64; 4] = <[f64; 4]>::u();
        let mut v_6348: i64 = 0;
        let mut h1_6349: f64 = f64::NAN;
        let mut h2_6350: f64 = f64::NAN;
        let mut e_6351: f64 = f64::NAN;
        let mut f_6352: f64 = f64::NAN;
        let mut Y_6353: f64 = f64::NAN;
        let mut X_6354: f64 = f64::NAN;
        let mut Z_6355: f64 = f64::NAN;
        P_6346 = S_6343.P_.r().getf(i_6344);
        q_6347 = self.g_PLA_6019.getf(i_6344);
        v_6348 = (1 - u_6345);
        h1_6349 = q_6347[3];
        h2_6350 = m::max((h1_6349 + 1.0), (q_6347[1] + 6.0));
        e_6351 = (q_6347[1] * 0.9);
        f_6352 = (((((((3 * v_6348) * v_6348) * u_6345) as f64) * 0.55) + (((((3 * v_6348) * u_6345) * u_6345) as f64) * 1.02)) + (((u_6345 * u_6345) * u_6345) as f64));
        Y_6353 = (((((((v_6348 * v_6348) * v_6348) as f64) * h1_6349) + (((((3 * v_6348) * v_6348) * u_6345) as f64) * h2_6350)) + (((((3 * v_6348) * u_6345) * u_6345) as f64) * h2_6350)) + ((((u_6345 * u_6345) * u_6345) as f64) * e_6351));
        X_6354 = (P_6346.X_.get() * f_6352);
        Z_6355 = (P_6346.z_.get() * f_6352);
        self.g_AP_6039.set((1.0 / (1.0 - (Z_6355 / 180.0))));;
        self.g_AX_6037.set(((71.0 + (X_6354 * self.g_AP_6039.get())) + (((P_6346.x_.get() - 71.0) - (P_6346.X_.get() * P_6346.p_.get())) * (u_6345 as f64))));;
        self.g_AY_6038.set(((25.0 + ((Y_6353 + (Z_6355 * 0.25)) * self.g_AP_6039.get())) + (((P_6346.y_.get() - 25.0) - ((P_6346.z_.get() * 0.25) * P_6346.p_.get())) * (u_6345 as f64))));;
    }

    fn f_armAt_909_2(&self, S_6343: &R<S6>, i_6344: f64, u_6345: f64) {
        let mut P_6346: R<S17> = <R<S17>>::u();
        let mut q_6347: [f64; 4] = <[f64; 4]>::u();
        let mut v_6348: f64 = f64::NAN;
        let mut h1_6349: f64 = f64::NAN;
        let mut h2_6350: f64 = f64::NAN;
        let mut e_6351: f64 = f64::NAN;
        let mut f_6352: f64 = f64::NAN;
        let mut Y_6353: f64 = f64::NAN;
        let mut X_6354: f64 = f64::NAN;
        let mut Z_6355: f64 = f64::NAN;
        P_6346 = S_6343.P_.r().getf(i_6344);
        q_6347 = self.g_PLA_6019.getf(i_6344);
        v_6348 = (1.0 - u_6345);
        h1_6349 = q_6347[3];
        h2_6350 = m::max((h1_6349 + 1.0), (q_6347[1] + 6.0));
        e_6351 = (q_6347[1] * 0.9);
        f_6352 = ((((((3.0 * v_6348) * v_6348) * u_6345) * 0.55) + ((((3.0 * v_6348) * u_6345) * u_6345) * 1.02)) + ((u_6345 * u_6345) * u_6345));
        Y_6353 = ((((((v_6348 * v_6348) * v_6348) * h1_6349) + ((((3.0 * v_6348) * v_6348) * u_6345) * h2_6350)) + ((((3.0 * v_6348) * u_6345) * u_6345) * h2_6350)) + (((u_6345 * u_6345) * u_6345) * e_6351));
        X_6354 = (P_6346.X_.get() * f_6352);
        Z_6355 = (P_6346.z_.get() * f_6352);
        self.g_AP_6039.set((1.0 / (1.0 - (Z_6355 / 180.0))));;
        self.g_AX_6037.set(((71.0 + (X_6354 * self.g_AP_6039.get())) + (((P_6346.x_.get() - 71.0) - (P_6346.X_.get() * P_6346.p_.get())) * u_6345)));;
        self.g_AY_6038.set(((25.0 + ((Y_6353 + (Z_6355 * 0.25)) * self.g_AP_6039.get())) + (((P_6346.y_.get() - 25.0) - ((P_6346.z_.get() * 0.25) * P_6346.p_.get())) * u_6345)));;
    }

    fn f_lit_886_11(&self, x_6180: f64, y_6181: f64, c_6182: &Arr<f64>, k_6183: i64, a_6184: i64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = i64f(m::floor(x_6180));;
        y_2_8982 = i64f(m::floor(y_6181));;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182.get(0) * l_g_LB_6004.get(q_6186)) * (k_6183 as f64))), m::min(255.0, ((c_6182.get(1) * l_g_LB_6004.get((q_6186 + 1))) * (k_6183 as f64))), m::min(255.0, ((c_6182.get(2) * l_g_LB_6004.get((q_6186 + 2))) * (k_6183 as f64))), (a_6184 as f64));
    }

    fn f_rod_890_5(&self, x0_6205: f64, y0_6206: f64, x1_6207: f64, y1_6208: f64, w0_6209: i64, w1_6210: i64, c_6211: &Arr<f64>, k_6212: i64) {
        let mut dx_6213: f64 = f64::NAN;
        let mut dy_6214: f64 = f64::NAN;
        let mut L2_6215: f64 = f64::NAN;
        let mut h_6216: f64 = f64::NAN;
        let mut xa_6217: i64 = 0;
        let mut xb_6218: i64 = 0;
        let mut ya_6219: i64 = 0;
        let mut yb_6220: i64 = 0;
        let mut x_6221: i64 = 0;
        let mut y_6222: i64 = 0;
        let mut qx_6223: f64 = f64::NAN;
        let mut qy_6224: f64 = f64::NAN;
        let mut t_6225: f64 = f64::NAN;
        let mut d_6226: f64 = f64::NAN;
        dx_6213 = (x1_6207 - x0_6205);
        dy_6214 = (y1_6208 - y0_6206);
        L2_6215 = (((dx_6213 * dx_6213) + (dy_6214 * dy_6214)) + 1.1e-7);
        h_6216 = ((w0_6209.max(w1_6210) as f64) / 2.0);
        xa_6217 = i64f(m::floor(((m::min(x0_6205, x1_6207) - h_6216) - 0.5)));
        xb_6218 = i64f(m::ceil(((m::max(x0_6205, x1_6207) + h_6216) + 0.5)));
        ya_6219 = i64f(m::floor(((m::min(y0_6206, y1_6208) - h_6216) - 0.5)));
        yb_6220 = i64f(m::ceil(((m::max(y0_6206, y1_6208) + h_6216) + 0.5)));
        y_6222 = ya_6219;;
        'l1: while (y_6222 <= yb_6220) {
            x_6221 = xa_6217;;
            'l2: while (x_6221 <= xb_6218) {
                qx_6223 = (((x_6221 as f64) + 0.5) - x0_6205);;
                qy_6224 = (((y_6222 as f64) + 0.5) - y0_6206);;
                t_6225 = self.f_clamp_2_0((((qx_6223 * dx_6213) + (qy_6224 * dy_6214)) / L2_6215), 0, 1);;
                qx_6223 = (qx_6223 - (dx_6213 * t_6225));;
                qy_6224 = (qy_6224 - (dy_6214 * t_6225));;
                d_6226 = (((((w0_6209 as f64) + (((w1_6210 - w0_6209) as f64) * t_6225)) / 2.0) + 0.5) - m::sqrt(((qx_6223 * qx_6223) + (qy_6224 * qy_6224))));;
                if (d_6226 > 0.0) {
                    self.f_lit_886_5(x_6221, y_6222, &c_6211, k_6212, (if (d_6226 > 1.0) { 1.0 } else { d_6226 }));
                }
                x_6221 = x_6221 + 1;
            }
            y_6222 = y_6222 + 1;
        }
    }

    fn f_arm_939(&self, i_6741: f64, S_6742: &R<S6>, V_6743: &R<S9>) {
        let mut P_6744: R<S17> = <R<S17>>::u();
        let mut j_6745: i64 = 0;
        let mut x0_6746: f64 = f64::NAN;
        let mut y0_6747: f64 = f64::NAN;
        let mut p0_6748: f64 = f64::NAN;
        let mut n_6749: i64 = 0;
        let mut hz_6750: f64 = f64::NAN;
        let mut q_6752: f64 = f64::NAN;
        let mut c_6753: Arr<f64> = <Arr<f64>>::u();
        let mut P_2_9327: R<S17> = <R<S17>>::u();
        let mut x0_2_9328: f64 = f64::NAN;
        let mut x0_3_9329: f64 = f64::NAN;
        let mut y0_2_9330: f64 = f64::NAN;
        let mut j_2_9331: i64 = 0;
        P_6744 = S_6742.P_.r().getf(i_6741);
        n_6749 = 12;
        q_6752 = P_6744.r_.get();
        self.f_armAt_909_1(&S_6742, i_6741, 0);
        x0_6746 = self.g_AX_6037.get();;
        y0_6747 = self.g_AY_6038.get();;
        p0_6748 = self.g_AP_6039.get();;
        j_6745 = 1;;
        'l1: while (j_6745 <= n_6749) {
            self.f_armAt_909_2(&S_6742, i_6741, ((j_6745 as f64) / (n_6749 as f64)));
            hz_6750 = (V_6743.hz_.get() * self.f_clamp_2_1((0.35 - (((P_6744.z_.get() * (j_6745 as f64)) / (n_6749 as f64)) / 90.0)), 0, 0.8));;
            c_6753 = (if (hz_6750 > 0.02) { self.f_mx3_878(&self.g_BR_6015.m_.get(), &self.g_WH3_6122, (hz_6750 * 0.7)) } else { self.g_BR_6015.m_.get() });;
            self.f_rod_890_0(x0_6746, y0_6747, self.g_AX_6037.get(), self.g_AY_6038.get(), (2.1 * p0_6748), (2.1 * self.g_AP_6039.get()), &c_6753, 0.98);
            if (P_6744.z_.get() > -20.0) {
                self.f_rod_890_0(x0_6746, (y0_6747 - 0.5), self.g_AX_6037.get(), (self.g_AY_6038.get() - 0.5), (0.9 * p0_6748), (0.9 * self.g_AP_6039.get()), &self.g_BR_6015.h_.get(), 1.08);
            }
            x0_6746 = self.g_AX_6037.get();;
            y0_6747 = self.g_AY_6038.get();;
            p0_6748 = self.g_AP_6039.get();;
            j_6745 = j_6745 + 1;
        }
        if (i_6741 == 2.0) {
            y0_2_9330 = ((P_6744.y_.get() + q_6752) + 0.9);;
            j_2_9331 = (-5);;
            'l2: while (j_2_9331 <= 5) {
                x0_2_9328 = (m::sqrt((1.0 - (((j_2_9331 * j_2_9331) as f64) / 30.0))) * 1.3);;
                self.f_lit_886_11((P_6744.x_.get() + (j_2_9331 as f64)), (y0_2_9330 - (x0_2_9328 * 0.5)), &self.g_BR_6015.l_.get(), 1, 1);
                self.f_lit_886_11((P_6744.x_.get() + (j_2_9331 as f64)), (y0_2_9330 + (x0_2_9328 * 0.5)), &(if ((i32i((j_2_9331 + i64f(m::floor((S_6742.ph_.get() * 90.0))))) & i32i(1)) != 0) { self.g_BR_6015.h_.get() } else { self.g_BR_6015.d_.get() }), 1, 1);
                j_2_9331 = j_2_9331 + 1;
            }
            P_2_9327 = S_6742.P_.r().get(4);;
            x0_3_9329 = S_6742.P_.r().at(2).x_.get();;
            self.f_rod_890_5((x0_3_9329 + ((P_2_9327.x_.get() - x0_3_9329) * 0.5)), (y0_2_9330 + ((P_2_9327.z_.get() - S_6742.P_.r().at(2).z_.get()) * 0.05)), P_2_9327.x_.get(), (y0_2_9330 + ((P_2_9327.z_.get() - S_6742.P_.r().at(2).z_.get()) * 0.12)), 1, 1, &self.g_BR_6015.l_.get(), 1);
            self.f_rod_890_1(P_2_9327.x_.get(), (y0_2_9330 + ((P_2_9327.z_.get() - S_6742.P_.r().at(2).z_.get()) * 0.12)), P_2_9327.x_.get(), (P_2_9327.y_.get() + 1.0), 0.9, 0.9, &self.g_BR_6015.l_.get(), 1);
        }
    }

    fn f_raw_887_2(&self, x_6187: i64, y_6188: i64, c_6189: &Arr<f64>, a_6190: f64) {
        let mut x_2_8983: i64 = 0;
        let mut y_2_8984: i64 = 0;
        x_2_8983 = x_6187;;
        y_2_8984 = y_6188;;
        if ((((x_2_8983 < 0) || (x_2_8983 > 127)) || (y_2_8984 < 0)) || (y_2_8984 > 63)) {
            return;
        }
        self.f_pt_885(((y_2_8984 * 128) + x_2_8983), c_6189.get(0), c_6189.get(1), c_6189.get(2), a_6190);
    }

    fn f_ring_938(&self, P_6720: &R<S17>, r_6721: f64, R_6722: f64, V_6723: &R<S9>, front_6724: i64, k_6725: f64, hz_6726: f64) {
        let mut k_6725 = k_6725;
        let mut x_6727: i64 = 0;
        let mut y_6728: i64 = 0;
        let mut u_6729: f64 = f64::NAN;
        let mut v_6730: f64 = f64::NAN;
        let mut d_6731: f64 = f64::NAN;
        let mut c_6732: [f64; 3] = <[f64; 3]>::u();
        let mut j_6733: Arr<f64> = <Arr<f64>>::u();
        let mut w_6734: f64 = f64::NAN;
        let mut x0_6735: f64 = f64::NAN;
        let mut y0_6736: f64 = f64::NAN;
        let mut tl_6737: f64 = f64::NAN;
        let mut b_6738: Arr<f64> = <Arr<f64>>::u();
        let mut f_6739: f64 = f64::NAN;
        let mut e_6740: f64 = f64::NAN;
        w_6734 = (R_6722 * 0.3);
        x0_6735 = P_6720.x_.get();
        y0_6736 = P_6720.y_.get();
        tl_6737 = 0.22;
        k_6725 = (k_6725 * 0.42);;
        y_6728 = i64f(m::floor((((y0_6736 - w_6734) - (R_6722 * tl_6737)) - 1.0)));;
        'l1: while ((y_6728 as f64) <= (((y0_6736 + w_6734) + (R_6722 * tl_6737)) + 1.0)) {
            x_6727 = i64f(m::floor(((x0_6735 - R_6722) - 1.0)));;
            'l2: while ((x_6727 as f64) <= ((x0_6735 + R_6722) + 1.0)) {
                'c2: {
                    u_6729 = (((x_6727 as f64) + 0.5) - x0_6735);;
                    v_6730 = ((((y_6728 as f64) + 0.5) - y0_6736) + (u_6729 * tl_6737));;
                    if (if (front_6724 != 0) { (v_6730 < 0.0) } else { (v_6730 >= 0.0) }) {
                        break 'c2;
                    }
                    d_6731 = m::sqrt(((u_6729 * u_6729) + ((v_6730 * v_6730) / 0.09)));;
                    if ((d_6731 > (R_6722 + 0.6)) || (d_6731 < (r_6721 * 1.2))) {
                        break 'c2;
                    }
                    e_6740 = self.f_clamp_2_0((((R_6722 - d_6731) * 0.8) + 0.8), 0, 1);;
                    f_6739 = ((d_6731 - (r_6721 * 1.2)) / (R_6722 - (r_6721 * 1.2)));;
                    c_6732 = (if (f_6739 < 0.34) { self.g_RN1_6124 } else { (if (f_6739 < 0.46) { <[f64; 3]>::u() } else { self.g_RN0_6123 }) });;
                    if !c_6732.some() {
                        break 'c2;
                    }
                    b_6738 = V_6723.A_.get();;
                    j_6733 = Arr::<f64>::of(vec![m::min(254.9999, ((((b_6738.get(0) + (k_6725 * 255.0)) + (V_6723.S_.r().fl_.get() * 36.0)) * c_6732[0]) / 255.0)), m::min(254.9999, ((((b_6738.get(1) + (k_6725 * 206.0)) + (V_6723.S_.r().fl_.get() * 36.0)) * c_6732[1]) / 255.0)), m::min(254.9999, ((((b_6738.get(2) + (k_6725 * 130.0)) + (V_6723.S_.r().fl_.get() * 36.0)) * c_6732[2]) / 255.0))]);;
                    if (hz_6726 > 0.01) {
                        j_6733 = self.f_mx3_878(&j_6733, &V_6723.hc_.get(), hz_6726);;
                    }
                    self.f_raw_887_2(x_6727, y_6728, &j_6733, e_6740);
                }
                x_6727 = x_6727 + 1;
            }
            y_6728 = y_6728 + 1;
        }
    }

    fn f_nz_881(&self, x_6149: f64, y_6150: f64) -> f64 {
        let mut X_6151: i64 = 0;
        let mut Y_6152: i64 = 0;
        let mut u_6153: f64 = f64::NAN;
        let mut v_6154: f64 = f64::NAN;
        let mut a_6155: f64 = f64::NAN;
        let mut b_6156: f64 = f64::NAN;
        let mut c_6157: f64 = f64::NAN;
        let mut d_6158: f64 = f64::NAN;
        let mut u_2_8961: f64 = f64::NAN;
        let mut v_2_8962: f64 = f64::NAN;
        X_6151 = i64f(m::floor(x_6149));
        Y_6152 = i64f(m::floor(y_6150));
        u_6153 = (x_6149 - (X_6151 as f64));
        v_6154 = (y_6150 - (Y_6152 as f64));
        u_2_8961 = ((u_6153 * u_6153) * (3.0 - (2.0 * u_6153)));;
        v_2_8962 = ((v_6154 * v_6154) * (3.0 - (2.0 * v_6154)));;
        a_6155 = self.f_hsh_622_1((X_6151 + (Y_6152 * 57)));
        b_6156 = self.f_hsh_622_1(((X_6151 + 1) + (Y_6152 * 57)));
        c_6157 = self.f_hsh_622_1(((X_6151 + (Y_6152 * 57)) + 57));
        d_6158 = self.f_hsh_622_1(((X_6151 + 58) + (Y_6152 * 57)));
        return (((a_6155 + ((b_6156 - a_6155) * u_2_8961)) + ((c_6157 - a_6155) * v_2_8962)) + (((((a_6155 - b_6156) - c_6157) + d_6158) * u_2_8961) * v_2_8962));
    }

    fn f_clamp_2_3(&self, v_321: f64, a_322: f64, b_323: i64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_lit_886_12(&self, x_6180: f64, y_6181: f64, c_6182: &Arr<f64>, k_6183: f64, a_6184: f64) {
        let l_g_LB_6004 = self.g_LB_6004.sl();
        let mut p_6185: i64 = 0;
        let mut q_6186: i64 = 0;
        let mut x_2_8981: i64 = 0;
        let mut y_2_8982: i64 = 0;
        x_2_8981 = i64f(m::floor(x_6180));;
        y_2_8982 = i64f(m::floor(y_6181));;
        if ((((x_2_8981 < 0) || (x_2_8981 > 127)) || (y_2_8982 < 0)) || (y_2_8982 > 63)) {
            return;
        }
        p_6185 = ((y_2_8982 * 128) + x_2_8981);
        q_6186 = (p_6185 * 3);
        self.f_pt_885(p_6185, m::min(255.0, ((c_6182.get(0) * l_g_LB_6004.get(q_6186)) * k_6183)), m::min(255.0, ((c_6182.get(1) * l_g_LB_6004.get((q_6186 + 1))) * k_6183)), m::min(255.0, ((c_6182.get(2) * l_g_LB_6004.get((q_6186 + 2))) * k_6183)), a_6184);
    }

    fn f_planet_937(&self, i_6676: f64, S_6677: &R<S6>, V_6678: &R<S9>) {
        let l_g_LM_5992 = self.g_LM_5992.sl();
        let mut P_6679: R<S17> = <R<S17>>::u();
        let mut r_6680: f64 = f64::NAN;
        let mut x_6681: i64 = 0;
        let mut y_6682: i64 = 0;
        let mut nx_6683: f64 = f64::NAN;
        let mut ny_6684: f64 = f64::NAN;
        let mut n_6685: f64 = f64::NAN;
        let mut e_6686: f64 = f64::NAN;
        let mut d_6687: f64 = f64::NAN;
        let mut dl_6688: f64 = f64::NAN;
        let mut dw_6689: f64 = f64::NAN;
        let mut k_6690: f64 = f64::NAN;
        let mut Lx_6691: f64 = f64::NAN;
        let mut Ly_6692: f64 = f64::NAN;
        let mut Lz_6693: f64 = f64::NAN;
        let mut l_6694: f64 = f64::NAN;
        let mut A_6695: Arr<f64> = <Arr<f64>>::u();
        let mut Lc_6696: [f64; 3] = <[f64; 3]>::u();
        let mut B_6697: Arr<f64> = <Arr<f64>>::u();
        let mut wb_6698: f64 = f64::NAN;
        let mut am_6699: f64 = f64::NAN;
        let mut c_6700: Arr<f64> = <Arr<f64>>::u();
        let mut u_6701: f64 = f64::NAN;
        let mut v_6702: f64 = f64::NAN;
        let mut E_6703: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut r9_6704: f64 = f64::NAN;
        let mut g9_6705: f64 = f64::NAN;
        let mut b9_6706: f64 = f64::NAN;
        let mut hz_6707: f64 = f64::NAN;
        let mut sp_6708: f64 = f64::NAN;
        let mut mx_6709: f64 = f64::NAN;
        let mut my_6710: f64 = f64::NAN;
        let mut mz_6711: f64 = f64::NAN;
        let mut Q_6712: R<S17> = <R<S17>>::u();
        let mut ecl_6713: bool = false;
        let mut t_6714: f64 = f64::NAN;
        let mut h_6715: f64 = f64::NAN;
        let mut rot_6716: f64 = f64::NAN;
        let mut co_6717: f64 = f64::NAN;
        let mut fl_6718: f64 = f64::NAN;
        let mut rg_6719: f64 = f64::NAN;
        let mut dl_2_9297: f64 = f64::NAN;
        let mut v_2_9300: f64 = f64::NAN;
        let mut v_3_9301: f64 = f64::NAN;
        let mut u_2_9303: f64 = f64::NAN;
        let mut u_3_9304: f64 = f64::NAN;
        let mut u_4_9305: f64 = f64::NAN;
        let mut u_5_9306: f64 = f64::NAN;
        let mut t_2_9310: f64 = f64::NAN;
        let mut t_4_9312: f64 = f64::NAN;
        P_6679 = S_6677.P_.r().getf(i_6676);
        r_6680 = P_6679.r_.get();
        k_6690 = (V_6678.lp_.get() * (((0.62 * V_6678.dy_.get()) + (0.95 * V_6678.du_.get())) + (1.12 * V_6678.ni_.get())));
        Lx_6691 = (-P_6679.X_.get());
        Ly_6692 = ((if (i_6676 > 3.0) { 0 } else { (-5) }) as f64);
        Lz_6693 = (-P_6679.z_.get());
        l_6694 = m::sqrt((((Lx_6691 * Lx_6691) + (Ly_6692 * Ly_6692)) + (Lz_6693 * Lz_6693)));
        A_6695 = V_6678.A_.get();
        Lc_6696 = V_6678.lc_.get();
        B_6697 = V_6678.B_.get();
        wb_6698 = (V_6678.bm_.get() * (((0.5 * V_6678.dy_.get()) + (0.5 * V_6678.du_.get())) + (0.3 * V_6678.ni_.get())));
        E_6703 = (if (i_6676 < 4.0) { self.g_ENA_6022.getf(i_6676) } else { <Arr<Arr<f64>>>::u() });
        mx_6709 = 0.0;
        my_6710 = 0.0;
        mz_6711 = 0.0;
        ecl_6713 = (i_6676 == 2.0);
        rot_6716 = (S_6677.ph_.get() * vgf(&([14.0, 11.0, 9.0, 6.0, 3.0]), i_6676));
        co_6717 = V_6678.cold_.get();
        fl_6718 = (S_6677.fl_.get() * 40.0);
        rg_6719 = (if (i_6676 == 3.0) { (r_6680 * 1.68) } else { 0.0 });
        Lx_6691 = (Lx_6691 / l_6694);;
        Ly_6692 = (Ly_6692 / l_6694);;
        Lz_6693 = (Lz_6693 / l_6694);;
        if ecl_6713 {
            Q_6712 = S_6677.P_.r().get(4);;
            mx_6709 = (Q_6712.X_.get() - P_6679.X_.get());;
            my_6710 = (((Q_6712.z_.get() - P_6679.z_.get()) * (-0.1)) - 1.0);;
            mz_6711 = (Q_6712.z_.get() - P_6679.z_.get());;
            ecl_6713 = ((((mx_6709 * Lx_6691) + (my_6710 * Ly_6692)) + (mz_6711 * Lz_6693)) > 0.0);;
        }
        hz_6707 = (V_6678.hz_.get() * self.f_clamp_2_1((0.42 - (P_6679.z_.get() / 90.0)), 0, 0.86));;
        if tr(rg_6719) {
            self.f_ring_938(&P_6679, r_6680, rg_6719, &V_6678, 0, k_6690, hz_6707);
        }
        y_6682 = i64f(m::floor(((P_6679.y_.get() - r_6680) - 0.5)));;
        'l1: while ((y_6682 as f64) <= ((P_6679.y_.get() + r_6680) + 0.5)) {
            x_6681 = i64f(m::floor(((P_6679.x_.get() - r_6680) - 0.5)));;
            'l2: while ((x_6681 as f64) <= ((P_6679.x_.get() + r_6680) + 0.5)) {
                'c2: {
                    nx_6683 = ((((x_6681 as f64) + 0.5) - P_6679.x_.get()) / r_6680);;
                    ny_6684 = ((((y_6682 as f64) + 0.5) - P_6679.y_.get()) / r_6680);;
                    d_6687 = m::sqrt(((nx_6683 * nx_6683) + (ny_6684 * ny_6684)));;
                    e_6686 = (((1.0 - d_6687) * r_6680) + 0.5);;
                    if (e_6686 <= 0.0) {
                        break 'c2;
                    }
                    if (d_6687 > 0.99) {
                        nx_6683 = (nx_6683 * (0.99 / d_6687));;
                        ny_6684 = (ny_6684 * (0.99 / d_6687));;
                        d_6687 = 0.99;;
                    }
                    n_6685 = m::sqrt((1.0 - (d_6687 * d_6687)));;
                    dl_6688 = self.f_clamp_2_0((((((nx_6683 * Lx_6691) + (ny_6684 * Ly_6692)) + (n_6685 * Lz_6693)) * 1.5) + 0.16), 0, 1);;
                    dl_2_9297 = (dl_6688 * (1.4 - (0.4 * dl_6688)));;
                    dw_6689 = self.f_clamp_2_0((((0.45 - (nx_6683 * 0.5)) - (ny_6684 * 0.45)) + (n_6685 * 0.2)), 0, 1);;
                    if (i_6676 == 3.0) {
                        v_6702 = (ny_6684 + (nx_6683 * 0.22));;
                        u_6701 = (v_6702 + (0.05 * m::sin(((m::atan2(nx_6683, n_6685) * 3.0) + (rot_6716 * 6.283185307179586)))));;
                        c_6700 = (if (u_6701 < (-0.62)) { E_6703.get(2) } else { (if (u_6701 < (-0.3)) { E_6703.get(0) } else { (if (u_6701 < (-0.08)) { E_6703.get(1) } else { (if (u_6701 < 0.2) { E_6703.get(2) } else { (if (u_6701 < 0.42) { E_6703.get(0) } else { (if (u_6701 < 0.68) { E_6703.get(1) } else { E_6703.get(0) }) }) }) }) }) });;
                        if ((v_6702 > 0.02) && (v_6702 < 0.2)) {
                            dl_2_9297 = (dl_2_9297 * 0.55);;
                        }
                    } else {
                        if (i_6676 == 2.0) {
                            u_2_9303 = ((m::atan2(nx_6683, n_6685) / 6.283185307179586) + rot_6716);;
                            u_2_9303 = (u_2_9303 - (i64f(m::floor(u_2_9303)) as f64));;
                            v_2_9300 = ny_6684;;
                            c_6700 = (if (m::abs(v_2_9300) > 0.84) { E_6703.get(2) } else { (if (self.f_nz_881(((u_2_9303 * 7.0) + ((if (u_2_9303 > 0.93) { 0 } else { 0 }) as f64)), ((v_2_9300 * 2.2) + 11.0)) > 0.54) { E_6703.get(1) } else { E_6703.get(0) }) });;
                            if ecl_6713 {
                                u_3_9304 = (((nx_6683 * r_6680) / P_6679.p_.get()) - mx_6709);;
                                v_3_9301 = (((ny_6684 * r_6680) / P_6679.p_.get()) - my_6710);;
                                h_6715 = (((n_6685 * r_6680) / P_6679.p_.get()) - mz_6711);;
                                t_6714 = (-((((u_3_9304 * Lx_6691) + (v_3_9301 * Ly_6692)) + (h_6715 * Lz_6693))));;
                                u_3_9304 = (u_3_9304 + (Lx_6691 * t_6714));;
                                v_3_9301 = (v_3_9301 + (Ly_6692 * t_6714));;
                                h_6715 = (h_6715 + (Lz_6693 * t_6714));;
                                t_2_9310 = m::sqrt((((u_3_9304 * u_3_9304) + (v_3_9301 * v_3_9301)) + (h_6715 * h_6715)));;
                                if (t_2_9310 < 2.5) {
                                    dl_2_9297 = (dl_2_9297 * self.f_clamp_2_3((t_2_9310 - 1.5), 0.08, 1));;
                                }
                            }
                        } else {
                            if (i_6676 == 1.0) {
                                u_4_9305 = ((ny_6684 * 2.6) + (m::sin(((m::atan2(nx_6683, n_6685) * 2.0) + (rot_6716 * 6.283185307179586))) * 0.7));;
                                c_6700 = (if (u_4_9305 > 0.7) { E_6703.get(1) } else { (if (u_4_9305 > (-0.25)) { E_6703.get(0) } else { (if (u_4_9305 > (-1.1)) { E_6703.get(2) } else { E_6703.get(0) }) }) });;
                            } else {
                                if (i_6676 == 0.0) {
                                    u_5_9306 = (m::sin(((m::atan2(nx_6683, n_6685) * 2.0) + (rot_6716 * 6.283185307179586))) + (ny_6684 * 1.3));;
                                    c_6700 = (if (ny_6684 < (-0.6)) { E_6703.get(2) } else { (if (u_5_9306 > 0.5) { E_6703.get(1) } else { E_6703.get(0) }) });;
                                } else {
                                    c_6700 = self.g_MOC_6121.clone();;
                                }
                            }
                        }
                    }
                    if ((co_6717 > 0.02) && (ny_6684 < (((-0.42) + (0.22 * m::sin(((nx_6683 * 7.0) + i_6676)))) - ((1.0 - co_6717) * 0.7)))) {
                        c_6700 = self.g_WH3_6122.clone();;
                    }
                    am_6699 = (0.66 + (0.3 * dw_6689));;
                    t_4_9312 = ((l_g_LM_5992.get((((if (y_6682 < 0) { 0 } else { (if (y_6682 > 45) { 45 } else { y_6682 }) }) * 128) + (if (x_6681 < 0) { 0 } else { (if (x_6681 > 127) { 127 } else { x_6681 }) }))) * 0.12) * k_6690);;
                    r9_6704 = ((((((A_6695.get(0) * am_6699) + (((B_6697.get(0) * dw_6689) * wb_6698) * 0.42)) + (Lc_6696[0] * ((dl_2_9297 * k_6690) + t_4_9312))) + fl_6718) / 255.0) * c_6700.get(0));;
                    g9_6705 = ((((((A_6695.get(1) * am_6699) + (((B_6697.get(1) * dw_6689) * wb_6698) * 0.42)) + (Lc_6696[1] * ((dl_2_9297 * k_6690) + t_4_9312))) + fl_6718) / 255.0) * c_6700.get(1));;
                    b9_6706 = ((((((A_6695.get(2) * am_6699) + (((B_6697.get(2) * dw_6689) * wb_6698) * 0.42)) + ((Lc_6696[2] * 1.15) * ((dl_2_9297 * k_6690) + t_4_9312))) + fl_6718) / 255.0) * c_6700.get(2));;
                    sp_6708 = (if (r_6680 > 2.4) { ((self.f_clamp_2_0((1.5 - ((m::sqrt((((nx_6683 + 0.4) * (nx_6683 + 0.4)) + ((ny_6684 + 0.46) * (ny_6684 + 0.46)))) * r_6680) * 0.85)), 0, 1) * (0.3 + (0.7 * m::min(1.0, V_6678.bm_.get())))) * (((0.7 * V_6678.dy_.get()) + (0.4 * V_6678.du_.get())) + (0.22 * V_6678.ni_.get()))) } else { 0.0 });;
                    r9_6704 = (r9_6704 + ((255.0 - r9_6704) * sp_6708));;
                    g9_6705 = (g9_6705 + ((255.0 - g9_6705) * sp_6708));;
                    b9_6706 = (b9_6706 + ((255.0 - b9_6706) * sp_6708));;
                    if (hz_6707 > 0.01) {
                        r9_6704 = (r9_6704 + ((V_6678.hc_.r().get(0) - r9_6704) * hz_6707));;
                        g9_6705 = (g9_6705 + ((V_6678.hc_.r().get(1) - g9_6705) * hz_6707));;
                        b9_6706 = (b9_6706 + ((V_6678.hc_.r().get(2) - b9_6706) * hz_6707));;
                    }
                    self.f_raw_887_1(x_6681, y_6682, [m::min(254.9999, r9_6704), m::min(254.9999, g9_6705), m::min(254.9999, b9_6706)], (if (e_6686 > 1.0) { 1.0 } else { e_6686 }));
                }
                x_6681 = x_6681 + 1;
            }
            y_6682 = y_6682 + 1;
        }
        if tr(rg_6719) {
            self.f_ring_938(&P_6679, r_6680, rg_6719, &V_6678, 1, k_6690, hz_6707);
        }
        if ((i_6676 < 4.0) && (i_6676 != 3.0)) {
            self.f_lit_886_12(P_6679.x_.get(), ((P_6679.y_.get() - r_6680) - 0.8), &self.g_BR_6015.h_.get(), 1.1, (1.0 - hz_6707));
        }
    }

    fn f_column_934(&self, S_6646: &R<S6>, V_6647: &R<S9>) {
        let mut i_6648: i64 = 0;
        let mut y_6649: i64 = 0;
        let mut h_6650: i64 = 0;
        y_6649 = 28;;
        'l1: while (y_6649 < 40) {
            self.f_lit_886_2((71 - 1), y_6649, &self.g_BR_6015.h_.get(), 1, 1);
            self.f_lit_886_2(71, y_6649, &self.g_BR_6015.l_.get(), 1, 1);
            self.f_lit_886_3((71 + 1), y_6649, &self.g_BR_6015.d_.get(), 1.1, 1);
            y_6649 = y_6649 + 1;
        }
        i_6648 = 0;;
        'l2: while (i_6648 < 4) {
            h_6650 = (i64f(m::round((25.0 + self.g_PLA_6019.at(i_6648)[3]))) - 1);;
            self.f_bx_889_4(((71 - 2) - (if (i_6648 > 1) { 1 } else { 0 })), h_6650, (5 + (if (i_6648 > 1) { 2 } else { 0 })), 2, &(if ((i_6648 % 2) != 0) { self.g_COP_6105.get(2) } else { self.g_BR_6015.h_.get() }), f64::NAN);
            i_6648 = i_6648 + 1;
        }
    }

    fn f_lamp_936(&self, S_6658: &R<S6>, V_6659: &R<S9>) {
        let l_g_RAY_6118 = self.g_RAY_6118.sl();
        let l_g_DST_6000 = self.g_DST_6000.sl();
        let mut i_6660: i64 = 0;
        let mut x_6661: i64 = 0;
        let mut y_6662: i64 = 0;
        let mut d_6663: f64 = f64::NAN;
        let mut k_6664: f64 = f64::NAN;
        let mut c_6665: Arr<f64> = <Arr<f64>>::u();
        let mut F_6666: Ta<u8> = <Ta<u8>>::u();
        let mut p_6667: i64 = 0;
        let mut q_6668: i64 = 0;
        let mut g_6669: f64 = f64::NAN;
        let mut r_6670: i64 = 0;
        let mut e_6671: f64 = f64::NAN;
        let mut l_6672: f64 = f64::NAN;
        let mut c0_6673: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6674: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6675: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9278: i64 = 0;
        let mut x_3_9280: i64 = 0;
        let mut d_3_9282: f64 = f64::NAN;
        let mut e_3_9284: f64 = f64::NAN;
        let mut e_4_9285: f64 = f64::NAN;
        k_6664 = (V_6659.lp_.get() * (((0.4 * V_6659.dy_.get()) + (0.85 * V_6659.du_.get())) + (1.0 * V_6659.ni_.get())));
        F_6666 = self.g_fb_5.clone();
        r_6670 = 27;
        l_6672 = self.f_clamp_2_1(V_6659.lp_.get(), 0, 1.2);
        c0_6673 = self.f_mx3_878(&Arr::<f64>::of(vec![254.0001, 196.0001, 80.0001]), &Arr::<f64>::of(vec![254.0001, 226.0001, 130.0001]), l_6672);
        c1_6674 = self.f_mx3_878(&Arr::<f64>::of(vec![240.0001, 150.0001, 60.0001]), &Arr::<f64>::of(vec![254.0001, 176.0001, 70.0001]), l_6672);
        c2_6675 = Arr::<f64>::of(vec![254.0001, 250.0001, 220.0001]);
        i_6660 = 0;;
        'l1: while (i_6660 < self.g_RAY_6118.len()) {
            self.f_lit_886_2((71 + l_g_RAY_6118.geti(i_6660)), (20 + l_g_RAY_6118.geti((i_6660 + 1))), &(if (l_g_RAY_6118.geti((i_6660 + 2)) != 0) { self.g_BR_6015.h_.get() } else { self.g_BR_6015.m_.get() }), 1, 1);
            i_6660 = (i_6660 + 3);;
        }
        y_6662 = (-8);;
        'l2: while (y_6662 <= 8) {
            x_6661 = (-8);;
            'l3: while (x_6661 <= 8) {
                'c3: {
                    d_6663 = m::sqrt((((x_6661 * x_6661) + (y_6662 * y_6662)) as f64));;
                    e_6671 = (7.9 - d_6663);;
                    if (e_6671 <= 0.0) {
                        break 'c3;
                    }
                    g_6669 = m::sqrt(((((x_6661 as f64) + 1.5) * ((x_6661 as f64) + 1.5)) + (((y_6662 as f64) + 1.5) * ((y_6662 as f64) + 1.5))));;
                    c_6665 = (if (g_6669 < 3.4) { c2_6675.clone() } else { (if (g_6669 < 5.6) { c0_6673.clone() } else { self.f_mx3_878(&c0_6673, &c1_6674, self.f_clamp_2_0(((g_6669 - 5.6) / 2.0), 0, 1)) }) });;
                    self.f_raw_887_2((71 + x_6661), (20 + y_6662), &c_6665, (if (e_6671 > 1.0) { 1.0 } else { e_6671 }));
                }
                x_6661 = x_6661 + 1;
            }
            y_6662 = y_6662 + 1;
        }
        self.f_bx_889_4((71 - 2), 28, 5, 1, &self.g_BR_6015.l_.get(), f64::NAN);
        self.f_bx_889_4((71 - 1), 6, 3, 1, &self.g_BR_6015.h_.get(), f64::NAN);
        y_2_9278 = 0.max((20 - r_6670));;
        'l4: while (y_2_9278 < (20 + r_6670)) {
            x_3_9280 = (71 - r_6670);;
            'l5: while (x_3_9280 <= (71 + r_6670)) {
                'c5: {
                    p_6667 = ((y_2_9278 * 128) + x_3_9280);;
                    d_3_9282 = l_g_DST_6000.get(p_6667);;
                    if (d_3_9282 > (r_6670 as f64)) {
                        break 'c5;
                    }
                    e_3_9284 = (1.0 - (d_3_9282 / (r_6670 as f64)));;
                    e_4_9285 = (((e_3_9284 * e_3_9284) * k_6664) * 0.42);;
                    q_6668 = (p_6667 * 3);;
                    F_6666.set(q_6668, m::min(255.0, ((F_6666.geti(q_6668) as f64) + (255.0 * e_4_9285))));;
                    F_6666.set((q_6668 + 1), m::min(255.0, ((F_6666.geti((q_6668 + 1)) as f64) + (190.0 * e_4_9285))));;
                    F_6666.set((q_6668 + 2), m::min(255.0, ((F_6666.geti((q_6668 + 2)) as f64) + (96.0 * e_4_9285))));;
                }
                x_3_9280 = x_3_9280 + 1;
            }
            y_2_9278 = y_2_9278 + 1;
        }
    }

    fn f_machine_943(&self, S_6806: &R<S6>, V_6807: &R<S9>) {
        let mut o_6808: Arr<f64> = <Arr<f64>>::u();
        let mut i_6809: i64 = 0;
        let mut j_6810: f64 = f64::NAN;
        let mut j_3_9385: f64 = f64::NAN;
        o_6808 = Arr::<f64>::of(vec![0.0, 1.0, 2.0, 3.0, 4.0]);
        self.f_kase_931(&S_6806, &V_6807);
        self.f_topside_932(&S_6806, &V_6807);
        if ((S_6806.P_.r().at(3).z_.get() < 0.0) || (1 != 0)) {
            self.f_governor_933(&S_6806, &V_6807);
        }
        let _ = o_6808.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut a_6811: f64 = b0_; let mut b_6812: f64 = b1_;         return (S_6806.P_.r().atf(a_6811).z_.get() - S_6806.P_.r().atf(b_6812).z_.get());
 });
        self.f_comet_940(&S_6806, &V_6807, true);
        i_6809 = 0;;
        'l1: while (i_6809 < 5) {
            j_6810 = o_6808.get(i_6809);;
            if (S_6806.P_.r().atf(j_6810).z_.get() >= 0.0) {
                break 'l1;
            }
            if (j_6810 < 4.0) {
                self.f_arm_939(j_6810, &S_6806, &V_6807);
            }
            self.f_planet_937(j_6810, &S_6806, &V_6807);
            i_6809 = i_6809 + 1;
        }
        self.f_column_934(&S_6806, &V_6807);
        self.f_lamp_936(&S_6806, &V_6807);
        'l2: while (i_6809 < 5) {
            j_3_9385 = o_6808.get(i_6809);;
            if (j_3_9385 < 4.0) {
                self.f_arm_939(j_3_9385, &S_6806, &V_6807);
            }
            self.f_planet_937(j_3_9385, &S_6806, &V_6807);
            i_6809 = i_6809 + 1;
        }
        self.f_comet_940(&S_6806, &V_6807, false);
    }

    fn f_mist_941(&self, S_6775: &R<S6>, V_6776: &R<S9>) {
        let l_g_CON2_6128 = self.g_CON2_6128.sl();
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let l_g_STK_6001 = self.g_STK_6001.sl();
        let l_g_DST_6000 = self.g_DST_6000.sl();
        let l_g_ANG_5999 = self.g_ANG_5999.sl();
        let mut x_6777: i64 = 0;
        let mut y_6778: i64 = 0;
        let mut p_6779: i64 = 0;
        let mut q_6780: i64 = 0;
        let mut a_6781: f64 = f64::NAN;
        let mut i_6782: i64 = 0;
        let mut P_6783: R<S17> = <R<S17>>::u();
        let mut d_6784: f64 = f64::NAN;
        let mut w_6785: f64 = f64::NAN;
        let mut k_6786: f64 = f64::NAN;
        let mut c_6787: Arr<f64> = <Arr<f64>>::u();
        let mut L_6788: f64 = f64::NAN;
        let mut F_6789: Ta<u8> = <Ta<u8>>::u();
        let mut n_6790: f64 = f64::NAN;
        let mut t_6791: f64 = f64::NAN;
        let mut dd_6792: f64 = f64::NAN;
        let mut a_3_9350: f64 = f64::NAN;
        let mut a_4_9351: f64 = f64::NAN;
        let mut x_3_9354: i64 = 0;
        k_6786 = V_6776.hz_.get();
        F_6789 = self.g_fb_5.clone();
        t_6791 = S_6775.t_.get();
        if (k_6786 < 0.01) {
            return;
        }
        let _ = self.g_CON2_6128.fill(1.0, f64::NAN, f64::NAN);
        i_6782 = 0;;
        'l1: while (i_6782 < 4) {
            'c1: {
                P_6783 = S_6775.P_.r().get(i_6782);;
                if (P_6783.z_.get() > 25.0) {
                    break 'c1;
                }
                dd_6792 = m::sqrt((((P_6783.x_.get() - 71.0) * (P_6783.x_.get() - 71.0)) + ((P_6783.y_.get() - 20.0) * (P_6783.y_.get() - 20.0))));;
                a_6781 = ((m::atan2((P_6783.y_.get() - 20.0), (P_6783.x_.get() - 71.0)) / 6.283185307179586) * 256.0);;
                w_6785 = m::min(26.0, ((m::asin(m::min(0.95, (P_6783.r_.get() / dd_6792))) / 6.283185307179586) * 256.0));;
                x_6777 = i64f(m::floor(((a_6781 - w_6785) - 2.0)));;
                'l2: while ((x_6777 as f64) <= ((a_6781 + w_6785) + 2.0)) {
                    { let t0 = (i32i(x_6777) & i32i(255)); let t1 = m::min(l_g_CON2_6128.get((i32i(x_6777) & i32i(255))), (1.0 - (0.75 * self.f_clamp_2_0((((w_6785 + 1.0) - m::abs(((x_6777 as f64) - a_6781))) * 0.6), 0, 1)))); l_g_CON2_6128.set(t0, t1); };
                    x_6777 = x_6777 + 1;
                }
            }
            i_6782 = i_6782 + 1;
        }
        c_6787 = V_6776.hc_.get();;
        L_6788 = (V_6776.lp_.get() * (((0.3 * V_6776.dy_.get()) + (0.5 * V_6776.du_.get())) + (0.62 * V_6776.ni_.get())));;
        y_6778 = 0;;
        'l3: while (y_6778 < 64) {
            x_3_9354 = 0;;
            'l4: while (x_3_9354 < 128) {
                'c4: {
                    p_6779 = ((y_6778 * 128) + x_3_9354);;
                    if (l_g_REG_5991.geti(p_6779) == 1) {
                        break 'c4;
                    }
                    q_6780 = (p_6779 * 3);;
                    n_6790 = l_g_STK_6001.get((((y_6778 % 40) * 256) + (i32i((x_3_9354 + i64f(m::floor((t_6791 * 2.2))))) & i32i(255))));;
                    a_3_9350 = (k_6786 * self.f_clamp_2_1((((if (y_6778 < 46) { (0.1 + (0.3 * self.f_sm_876((((y_6778 - 14) as f64) / 32.0)))) } else { (0.5 - ((0.12 * ((y_6778 - 46) as f64)) / 18.0)) }) + (n_6790 * 1.1)) - (if (((x_3_9354 > 50) && (y_6778 > (43 + 2))) && (x_3_9354 < 122)) { 0.2 } else { 0.0 })), 0, 0.7));;
                    { let t2 = q_6780; let t3 = F_6789.geti(t2); let t4 = ((t3 as f64) + ((c_6787.get(0) - (F_6789.geti(q_6780) as f64)) * a_3_9350)); F_6789.set(t2, t4);  };
                    { let t5 = (q_6780 + 1); let t6 = F_6789.geti(t5); let t7 = ((t6 as f64) + ((c_6787.get(1) - (F_6789.geti((q_6780 + 1)) as f64)) * a_3_9350)); F_6789.set(t5, t7);  };
                    { let t8 = (q_6780 + 2); let t9 = F_6789.geti(t8); let t10 = ((t9 as f64) + ((c_6787.get(2) - (F_6789.geti((q_6780 + 2)) as f64)) * a_3_9350)); F_6789.set(t8, t10);  };
                    d_6784 = l_g_DST_6000.get(p_6779);;
                    if ((d_6784 > 9.0) && (d_6784 < 66.0)) {
                        a_4_9351 = ((((k_6786 * L_6788) * m::exp(((-(d_6784 - 9.0)) / 21.0))) * (0.25 + (0.75 * l_g_CON2_6128.get((i32i(i64f(m::floor(((l_g_ANG_5999.get(p_6779) / 6.283185307179586) * 256.0)))) & i32i(255)))))) * 0.8);;
                        F_6789.set(q_6780, m::min(255.0, ((F_6789.geti(q_6780) as f64) + (200.0 * a_4_9351))));;
                        F_6789.set((q_6780 + 1), m::min(255.0, ((F_6789.geti((q_6780 + 1)) as f64) + (150.0 * a_4_9351))));;
                        F_6789.set((q_6780 + 2), m::min(255.0, ((F_6789.geti((q_6780 + 2)) as f64) + (84.0 * a_4_9351))));;
                    }
                }
                x_3_9354 = x_3_9354 + 1;
            }
            y_6778 = y_6778 + 1;
        }
    }

    fn f_bx_889_7(&self, x_6197: f64, y_6198: f64, w_6199: i64, h_6200: i64, c_6201: [f64; 3], k_6202: f64) {
        let mut j_6203: i64 = 0;
        let mut i_6204: i64 = 0;
        let mut x_2_8987: i64 = 0;
        let mut y_2_8988: i64 = 0;
        x_2_8987 = i64f(m::round(x_6197));;
        y_2_8988 = i64f(m::round(y_6198));;
        j_6203 = 0;
        'l1: while (j_6203 < h_6200) {
            i_6204 = 0;
            'l2: while (i_6204 < w_6199) {
                self.f_lit_886_0((x_2_8987 + i_6204), (y_2_8988 + j_6203), c_6201, (if k_6202.is_nan() { 1.0 } else { k_6202 }), 1);
                i_6204 = i_6204 + 1;
            }
            j_6203 = j_6203 + 1;
        }
    }

    fn f_bx_889_8(&self, x_6197: i64, y_6198: i64, w_6199: i64, h_6200: i64, c_6201: &Arr<f64>, k_6202: i64) {
        let mut j_6203: i64 = 0;
        let mut i_6204: i64 = 0;
        let mut x_2_8987: i64 = 0;
        let mut y_2_8988: i64 = 0;
        x_2_8987 = x_6197;;
        y_2_8988 = y_6198;;
        j_6203 = 0;
        'l1: while (j_6203 < h_6200) {
            i_6204 = 0;
            'l2: while (i_6204 < w_6199) {
                self.f_lit_886_2((x_2_8987 + i_6204), (y_2_8988 + j_6203), &c_6201, (if false { 1 } else { k_6202 }), 1);
                i_6204 = i_6204 + 1;
            }
            j_6203 = j_6203 + 1;
        }
    }

    fn f_loose_942(&self, S_6793: &R<S6>, V_6794: &R<S9>) {
        let mut i_6795: i64 = 0;
        let mut z_6796: R<S14> = <R<S14>>::u();
        let mut u_6797: f64 = f64::NAN;
        let mut x_6798: f64 = f64::NAN;
        let mut y_6799: f64 = f64::NAN;
        let mut q_6800: f64 = f64::NAN;
        let mut c_6801: [f64; 3] = <[f64; 3]>::u();
        let mut c2_6802: [f64; 3] = <[f64; 3]>::u();
        let mut lf_6803: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut n_6804: f64 = f64::NAN;
        let mut h_6805: f64 = f64::NAN;
        let mut i_2_9359: i64 = 0;
        let mut i_3_9360: i64 = 0;
        let mut i_4_9361: i64 = 0;
        let mut z_3_9363: R<S15> = <R<S15>>::u();
        let mut z_4_9364: R<S16> = <R<S16>>::u();
        let mut u_3_9366: f64 = f64::NAN;
        let mut n_3_9368: f64 = f64::NAN;
        let mut n_4_9369: f64 = f64::NAN;
        let mut q_3_9371: f64 = f64::NAN;
        let mut q_4_9372: f64 = f64::NAN;
        let mut q_5_9373: f64 = f64::NAN;
        let mut x_2_9374: f64 = f64::NAN;
        let mut x_4_9376: i64 = 0;
        let mut x_5_9377: f64 = f64::NAN;
        let mut h_3_9379: f64 = f64::NAN;
        let mut y_2_9380: f64 = f64::NAN;
        let mut y_4_9382: i64 = 0;
        let mut y_5_9383: f64 = f64::NAN;
        c_6801 = self.g_K_fffaf0_6082;
        c2_6802 = self.g_K_8c98d8_6059;
        lf_6803 = Arr::<[f64; 3]>::of(vec![self.g_K_ffa040_6077, self.g_K_ffd850_6078, self.g_K_f06858_6072]);
        i_6795 = 0;;
        'l1: while (i_6795 < S_6793.sh_.r().len()) {
            'c1: {
                z_6796 = S_6793.sh_.r().get(i_6795);;
                if (z_6796.u_.get() <= 0.0) {
                    break 'c1;
                }
                u_6797 = z_6796.u_.get();;
                n_6804 = z_6796.n_.get();;
                q_6800 = m::sin(((u_6797 * 21.0) + n_6804));;
                if ((i_6795 % 3) == 0) {
                    x_6798 = (38.0 + (u_6797 * 98.0));;
                    h_6805 = (16.0 + (22.0 * self.f_hsh_622_0((n_6804 * 1.3))));;
                    y_6799 = ((49.0 - (h_6805 * self.f_sm_876((u_6797 * 2.6)))) + ((5.0 * m::sin(((u_6797 * 8.0) + n_6804))) * self.f_sm_876((u_6797 * 3.0))));;
                    if (q_6800 > 0.35) {
                        self.f_bx_889_7(x_6798, y_6799, 6, 4, c_6801, f64::NAN);
                        self.f_bx_889_7((x_6798 + 1.0), (y_6799 + 1.0), 4, 1, c2_6802, f64::NAN);
                        self.f_bx_889_7(x_6798, (y_6799 + 4.0), 5, 1, c2_6802, f64::NAN);
                    } else {
                        if (q_6800 > (-0.35)) {
                            self.f_bx_889_7(x_6798, (y_6799 + 1.0), 6, 2, c_6801, f64::NAN);
                            self.f_bx_889_7((x_6798 + 1.0), (y_6799 + 3.0), 5, 1, c2_6802, f64::NAN);
                        } else {
                            self.f_bx_889_7((x_6798 + 1.0), y_6799, 4, 4, c2_6802, f64::NAN);
                            self.f_bx_889_7((x_6798 + 2.0), (y_6799 - 1.0), 4, 2, c_6801, f64::NAN);
                        }
                    }
                } else {
                    x_2_9374 = (45.0 + (u_6797 * 90.0));;
                    y_2_9380 = (((14.0 + (16.0 * self.f_hsh_622_0((n_6804 * 2.1)))) + (5.0 * m::sin(((u_6797 * 9.0) + n_6804)))) + ((u_6797 * 8.0) * (self.f_hsh_622_0(n_6804) - 0.3)));;
                    if (q_6800 > 0.0) {
                        self.f_bx_889_7(x_2_9374, y_2_9380, 3, 1, lf_6803.get((i_6795 % 3)), f64::NAN);
                        self.f_bx_889_7((x_2_9374 + 1.0), (y_2_9380 + 1.0), 2, 1, lf_6803.get((i_6795 % 3)), 0.85);
                    } else {
                        self.f_bx_889_7(x_2_9374, y_2_9380, 2, 2, lf_6803.get((i_6795 % 3)), f64::NAN);
                        self.f_bx_889_7((x_2_9374 + 1.0), (y_2_9380 + 2.0), 1, 1, lf_6803.get((i_6795 % 3)), 0.8);
                    }
                }
            }
            i_6795 = i_6795 + 1;
        }
        n_3_9368 = self.f_sm_876(S_6793.hh_.get());;
        if (n_3_9368 > 0.02) {
            i_2_9359 = 0;;
            'l2: while (i_2_9359 < 9) {
                if ((i_2_9359 as f64) < (n_3_9368 * 9.0)) {
                    x_4_9376 = (6 + ((i_2_9359 * 17) % 42));;
                    y_4_9382 = (54 + ((i_2_9359 * 5) % 8));;
                    self.f_bx_889_4(x_4_9376, y_4_9382, 2, 1, &self.g_WH3_6122, 1.2);
                    self.f_bx_889_8(x_4_9376, (y_4_9382 + 1), 2, 1, &self.g_SIL_6106.get(2), 1);
                }
                i_2_9359 = i_2_9359 + 1;
            }
        }
        i_3_9360 = 0;;
        'l3: while (i_3_9360 < S_6793.ba_.r().len()) {
            'c3: {
                z_3_9363 = S_6793.ba_.r().get(i_3_9360);;
                if (z_3_9363.u_.get() <= 0.0) {
                    break 'c3;
                }
                u_3_9366 = z_3_9363.u_.get();;
                n_4_9369 = z_3_9363.n_.get();;
                h_3_9379 = (50.0 + (5.0 * self.f_hsh_622_0((n_4_9369 * 2.3))));;
                x_5_9377 = (46.0 - (u_3_9366 * (6.0 + (26.0 * self.f_hsh_622_0((n_4_9369 * 1.9))))));;
                if (u_3_9366 < 0.22) {
                    y_5_9383 = (24.0 + ((((h_3_9379 - 24.0) * u_3_9366) * u_3_9366) / 0.0484));;
                } else {
                    if (u_3_9366 < 0.5) {
                        q_3_9371 = ((u_3_9366 - 0.22) / 0.28);;
                        y_5_9383 = ((h_3_9379 - ((((13 * 4) as f64) * q_3_9371) * (1.0 - q_3_9371))) + q_3_9371);;
                    } else {
                        if (u_3_9366 < 0.7) {
                            q_4_9372 = ((u_3_9366 - 0.5) / 0.2);;
                            y_5_9383 = (((h_3_9379 + 1.0) - ((((5 * 4) as f64) * q_4_9372) * (1.0 - q_4_9372))) + (q_4_9372 * 2.0));;
                        } else {
                            q_5_9373 = ((u_3_9366 - 0.7) / 0.3);;
                            y_5_9383 = ((h_3_9379 + 3.0) + (q_5_9373 * 12.0));;
                        }
                    }
                }
                self.f_bx_889_5(x_5_9377, y_5_9383, 2, 2, &self.g_WH3_6122, 1.15);
                self.f_lit_886_9((x_5_9377 + 1.0), (y_5_9383 + 1.0), &self.g_SIL_6106.get(1), 1.1, 1);
            }
            i_3_9360 = i_3_9360 + 1;
        }
        i_4_9361 = 0;;
        'l4: while (i_4_9361 < S_6793.dr_.r().len()) {
            'c4: {
                z_4_9364 = S_6793.dr_.r().get(i_4_9361);;
                if (z_4_9364.y_.get() > 70.0) {
                    break 'c4;
                }
                self.f_lit_886_9(z_4_9364.x_.get(), z_4_9364.y_.get(), &self.g_WH3_6122, 1.2, 1);
                self.f_lit_886_12(z_4_9364.x_.get(), (z_4_9364.y_.get() - 1.0), &self.g_SIL_6106.get(2), 1.1, 0.8);
                if (z_4_9364.y_.get() > 55.0) {
                    self.f_lit_886_8((z_4_9364.x_.get() - 2.0), (z_4_9364.y_.get() - 1.0), &self.g_WH3_6122, 1, 0.7);
                    self.f_lit_886_8((z_4_9364.x_.get() + 2.0), (z_4_9364.y_.get() - 1.0), &self.g_WH3_6122, 1, 0.7);
                }
            }
            i_4_9361 = i_4_9361 + 1;
        }
    }

    fn f_anon_945(&self, c_6813: &R<S7>, o_6814: &R<S0>) {
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let mut S_6815: R<S6> = <R<S6>>::u();
        let mut V_6816: R<S9> = <R<S9>>::u();
        let mut now_6817: i64 = 0;
        let mut ph_6818: i64 = 0;
        let mut dt_6819: f64 = f64::NAN;
        let mut msk_6820: Arr<f64> = <Arr<f64>>::u();
        let mut i9_6821: i64 = 0;
        let _ = self.f_wk_88(&c_6813, &o_6814);
        S_6815 = c_6813.st_.r().orrery_.get();
        now_6817 = (if o_6814.page_.get().some() { { let x_ = o_6814.page_.get(); self.g_PG_5947.index_by(|y| *y == x_) } } else { (if (o_6814.wx_.get() == Sym(132)) { 5 } else { (if (o_6814.wx_.get() == Sym(131)) { 9 } else { (if (o_6814.wx_.get() == Sym(130)) { 11 } else { (if (o_6814.wx_.get() == Sym(134)) { 3 } else { (if (o_6814.wind_.get() > 20.0) { 2 } else { 0 }) }) }) }) }) });
        ph_6818 = (if (o_6814.tod_.get() == Sym(135)) { 2 } else { (if (o_6814.tod_.get() == Sym(136)) { 1 } else { 0 }) });
        dt_6819 = m::min(0.1, { let t0 = c_6813.dt_.get(); if tr(t0) { t0 } else { 0.0 } });
        if (now_6817 < 0) {
            now_6817 = 0;;
        }
        if !S_6815.clone().some() {
            S_6815 = { let t1 = c_6813.st_.get(); let t2 = self.f_mk_898(now_6817, ph_6818); t1.orrery_.set(t2.clone()); t2 };;
        }
        self.f_step_902(&S_6815, now_6817, ph_6818, dt_6819);
        V_6816 = self.f_frame_903(&S_6815);;
        self.f_place_906(&S_6815, &V_6816);
        self.f_shadows_908(&S_6815, &V_6816);
        self.f_room_910(&S_6815, &V_6816);
        self.f_chart_911(&S_6815, &V_6816);
        self.f_skyfill_914(&S_6815, &V_6816);
        self.f_bodies_915(&S_6815, &V_6816);
        self.f_clouds_916(&S_6815, &V_6816);
        if tr(S_6815.sfr_.r().on_.get()) {
            msk_6820 = Arr::<f64>::of(vec![]);
            i9_6821 = 0;
            'l1: while (i9_6821 < 8192) {
                msk_6820.set(i9_6821, ((if (l_g_REG_5991.geti(i9_6821) == 1) { 1 } else { 0 }) as f64));;
                i9_6821 = i9_6821 + 1;
            }
            if tr(S_6815.sfr_.r().on_.get()) {
                self.f_draw_610(&S_6815.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [V_6816.dy_.get(), V_6816.du_.get(), V_6816.ni_.get()], &Arr::<Arr<f64>>::of(vec![V_6816.s0_.get(), V_6816.s1_.get(), V_6816.s2_.get()]), &<Arr<Arr<f64>>>::u(), &msk_6820);
            }
        }
        self.f_land_917(&S_6815, &V_6816);
        self.f_tree_918(&S_6815, &V_6816);
        self.f_falling_919(&S_6815, &V_6816);
        self.f_panes_920(&S_6815, &V_6816);
        self.f_frameAndSill_921(&S_6815, &V_6816);
        self.f_curtain_922(&S_6815, &V_6816);
        self.f_things_923(&S_6815, &V_6816);
        self.f_machine_943(&S_6815, &V_6816);
        self.f_mist_941(&S_6815, &V_6816);
        self.f_loose_942(&S_6815, &V_6816);
    }

    fn f___frame_948(&self, op_6823: f64, t_6824: f64, dt_6825: f64, tod_6826: Sym, wx_6827: Sym, wind_6828: f64, page_6829: Sym, haze_6830: f64, lights_6831: bool, k_6832: f64, tt_6833: f64, p_6834: f64) {
        let mut o_6835: R<S0> = <R<S0>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_947();
        }
        if (op_6823 == 9.0) {
            self.f_anon_611();
            self.g___c_310.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), orrery_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_6835 = R::new(S0 { tod_: Cell::new(tod_6826), wx_: Cell::new(wx_6827), wind_: Cell::new(wind_6828), haze_: Cell::new(haze_6830), lights_: Cell::new(lights_6831), future_: Cell::new(wx_6827), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6829) });
        self.g___c_310.t_.set(t_6824);;
        self.g___c_310.dt_.set(dt_6825);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_945(&self.g___c_310, &o_6835);
        self.f_noClip_19();
    }

    fn f_smooth01_150(&self, p_1388: i64, a_1389: i64, b_1390: i64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0((((p_1388 - a_1389) as f64) / ((b_1390 - a_1389) as f64)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_anon_884(&self) {
        let l_g_SPK_5998 = self.g_SPK_5998.sl();
        let l_g_REG_5991 = self.g_REG_5991.sl();
        let l_g_DST_6000 = self.g_DST_6000.sl();
        let l_g_ANG_5999 = self.g_ANG_5999.sl();
        let l_g_LM_5992 = self.g_LM_5992.sl();
        let l_g_TLM_5993 = self.g_TLM_5993.sl();
        let l_g_DPM_5994 = self.g_DPM_5994.sl();
        let l_g_SNL_5995 = self.g_SNL_5995.sl();
        let l_g_CHA_5996 = self.g_CHA_5996.sl();
        let l_g_FRO_5997 = self.g_FRO_5997.sl();
        let l_g_HILL_6002 = self.g_HILL_6002.sl();
        let l_g_HIL2_6003 = self.g_HIL2_6003.sl();
        let l_g_STK_6001 = self.g_STK_6001.sl();
        let mut x_6165: i64 = 0;
        let mut y_6166: i64 = 0;
        let mut p_6167: i64 = 0;
        let mut d_6168: f64 = f64::NAN;
        let mut dx_6169: f64 = f64::NAN;
        let mut dy_6170: f64 = f64::NAN;
        let mut a_6171: f64 = f64::NAN;
        let mut b_6172: i64 = 0;
        let mut y_2_8964: i64 = 0;
        let mut x_3_8966: i64 = 0;
        let mut x_4_8967: i64 = 0;
        let mut d_2_8971: f64 = f64::NAN;
        let mut a_2_8973: f64 = f64::NAN;
        let mut a_3_8974: i64 = 0;
        let mut a_5_8976: f64 = f64::NAN;
        let mut b_3_8978: f64 = f64::NAN;
        y_6166 = 0;;
        'l1: while (y_6166 < 64) {
            x_6165 = 0;;
            'l2: while (x_6165 < 128) {
                p_6167 = ((y_6166 * 128) + x_6165);;
                { let t0 = p_6167; let t1 = self.f_hsh_622_0((((x_6165 as f64) * 1.7) + ((y_6166 as f64) * 131.3))); l_g_SPK_5998.set(t0, t1); };
                l_g_REG_5991.seti(p_6167, (if (y_6166 >= 46) { 3 } else { (if (((x_6165 >= 4) && (x_6165 < 52)) && (y_6166 < 41)) { (if ((x_6165 == 38) || (x_6165 == (38 + 1))) { 2 } else { 1 }) } else { (if ((((x_6165 >= (4 - 3)) && (x_6165 < (52 + 2))) && (y_6166 < (41 + 2))) || (((x_6165 < (52 + 4)) && (y_6166 >= (41 + 1))) && (y_6166 < (41 + 4)))) { 2 } else { 0 }) }) }));;
                dx_6169 = (((x_6165 as f64) + 0.5) - 71.0);;
                dy_6170 = (((y_6166 as f64) + 0.5) - 20.0);;
                d_6168 = m::sqrt(((dx_6169 * dx_6169) + (dy_6170 * dy_6170)));;
                l_g_DST_6000.set(p_6167, d_6168);;
                l_g_ANG_5999.set(p_6167, m::atan2(dy_6170, dx_6169));;
                l_g_LM_5992.set(p_6167, (if (y_6166 >= 46) { (0.75 * m::exp((-(m::pow((m::sqrt(((dx_6169 * dx_6169) + ((((y_6166 - 52) * (y_6166 - 52)) * 5) as f64))) / 44.0), 1.6))))) } else { ((0.95 * m::exp(((-d_6168) / 21.0))) + (0.3 * m::exp(((-d_6168) / 60.0)))) }));;
                a_6171 = ((x_6165 as f64) - (((y_6166 - 40) as f64) * 1.7));;
                { let t2 = p_6167; let t3 = (if (y_6166 >= 43) { ((self.f_sm_876(((a_6171 - 7.0) / 3.0)) * self.f_sm_876(((37.0 - a_6171) / 3.0))) * (1.0 - (0.86 * self.f_sm_876((1.7 - m::abs((a_6171 - 26.5))))))) } else { 0.0 }); l_g_TLM_5993.set(t2, t3); };
                a_2_8973 = ((x_6165 as f64) - (((y_6166 - 20) as f64) * 0.16));;
                { let t4 = p_6167; let t5 = (if (y_6166 < 46) { ((((self.f_sm_876((((y_6166 as f64) - 6.2) / 1.6)) * self.f_sm_876(((40.5 - (y_6166 as f64)) / 1.6))) * self.f_sm_876(((a_2_8973 - 82.0) / 1.6))) * self.f_sm_876(((123.0 - a_2_8973) / 1.6))) * (1.0 - (0.8 * self.f_sm_876((1.9 - m::abs((a_2_8973 - 111.0))))))) } else { ((0.3 * self.f_sm_876((((x_6165 - 60) as f64) / 30.0))) * self.f_sm_876((((y_6166 - 46) as f64) / 9.0))) }); l_g_DPM_5994.set(t4, t5); };
                l_g_SNL_5995.set(p_6167, (if (y_6166 < 46) { (m::exp((((-y_6166) as f64) / 15.0)) * (0.5 + (0.5 * m::exp((((-((x_6165 - 40).abs())) as f64) / 50.0))))) } else { (0.35 * m::exp((((-((x_6165 - 40).abs())) as f64) / 30.0))) }));;
                d_2_8971 = m::sqrt(((dx_6169 * dx_6169) + (dy_6170 * dy_6170)));;
                if ((x_6165 > (52 + 1)) && (y_6166 < 46)) {
                    l_g_CHA_5996.set(p_6167, (m::max(m::max(0.0, (1.0 - (m::abs((d_2_8971 - 27.0)) / 0.8))), (1.0 - (m::abs((d_2_8971 - 41.0)) / 0.8))) * 0.8));;
                }
                if (l_g_REG_5991.geti(p_6167) == 1) {
                    a_3_8974 = (((x_6165 - 4).min((if (x_6165 < 38) { ((38 - 1) - x_6165) } else { 40 }))).min(((52 - 1) - x_6165))).min((if (x_6165 > (38 + 1)) { ((x_6165 - 38) - 2) } else { 40 }));;
                    b_6172 = ((41 - 1) - y_6166);;
                    { let t6 = p_6167; let t7 = ((m::min((((a_3_8974 as f64) * 0.9) + ((b_6172 as f64) * 0.32)), (((b_6172 as f64) * 0.8) + ((a_3_8974 as f64) * 0.22))) + (5.0 * self.f_nz_881((((x_6165 as f64) * 0.55) + ((y_6166 as f64) * 0.3)), (((y_6166 as f64) * 0.5) - ((x_6165 as f64) * 0.2))))) - 1.5); l_g_FRO_5997.set(t6, t7); };
                }
                x_6165 = x_6165 + 1;
            }
            y_6166 = y_6166 + 1;
        }
        x_3_8966 = 0;;
        'l3: while (x_3_8966 < 128) {
            { let t8 = x_3_8966; let t9 = i64f(m::round((((35.5 - (3.2 * m::exp((-(m::sq((((x_3_8966 - 31) as f64) / 11.0))))))) - (1.4 * m::exp((-(m::sq((((x_3_8966 - 8) as f64) / 7.0))))))) - (self.f_nt1_882(((x_3_8966 as f64) * 0.3), 4) * 1.3)))); l_g_HILL_6002.seti(t8, t9); };
            { let t10 = x_3_8966; let t11 = i64f(m::round((((39.0 - (3.0 * m::exp((-(m::sq((((x_3_8966 - 47) as f64) / 9.0))))))) - (1.5 * m::exp((-(m::sq((((x_3_8966 - 4) as f64) / 12.0))))))) - self.f_nt1_882(((x_3_8966 as f64) * 0.24), 9)))); l_g_HIL2_6003.seti(t10, t11); };
            x_3_8966 = x_3_8966 + 1;
        }
        y_2_8964 = 0;;
        'l4: while (y_2_8964 < 40) {
            x_4_8967 = 0;;
            'l5: while (x_4_8967 < 256) {
                a_5_8976 = ((self.f_nz_881((((x_4_8967 as f64) * 0.035) + ((y_2_8964 as f64) * 0.05)), (((y_2_8964 as f64) * 0.2) + 7.0)) * 0.75) + (self.f_nz_881(((x_4_8967 as f64) * 0.1), (((y_2_8964 as f64) * 0.45) + 30.0)) * 0.25));;
                b_3_8978 = ((self.f_nz_881(((((x_4_8967 - 256) as f64) * 0.035) + ((y_2_8964 as f64) * 0.05)), (((y_2_8964 as f64) * 0.2) + 7.0)) * 0.75) + (self.f_nz_881((((x_4_8967 - 256) as f64) * 0.1), (((y_2_8964 as f64) * 0.45) + 30.0)) * 0.25));;
                { let t12 = ((y_2_8964 * 256) + x_4_8967); let t13 = ((a_5_8976 + ((b_3_8978 - a_5_8976) * self.f_smooth01_150(x_4_8967, 180, 256))) - 0.5); l_g_STK_6001.set(t12, t13); };
                x_4_8967 = x_4_8967 + 1;
            }
            y_2_8964 = y_2_8964 + 1;
        }
    }

    fn f_anon_883(&self) {
        self.f_anon_884();
    }

    fn call0(&self, f_: u16) {
        match f_ {
            883 => { self.f_anon_883(); },
            _ => undef_fn(f_),
        }
    }
}
