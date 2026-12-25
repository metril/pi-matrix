// Converted from the JS world "modelrailway" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("modelrailway.bin");
static BLOBS: [&[u8]; 15] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/989c7a40f1.bin"), include_bytes!("blobs/94fedd84da.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    modelrailway_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), modelrailway_: Ld::ld(r) } } }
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
    last_: Cell<f64>,
    q_: Cell<f64>,
    sp_: Cell<f64>,
    hold_: Cell<f64>,
    lap_: Cell<f64>,
    gt_: Cell<f64>,
    tt_: Cell<f64>,
    ta_: Cell<f64>,
    tx_: Cell<f64>,
    cr_: Cell<f64>,
    sn_: Cell<f64>,
    sl_: Cell<f64>,
    hh_: Cell<f64>,
    wi_: Cell<f64>,
    wp_: Cell<f64>,
    wl_: Cell<f64>,
    gu_: Cell<f64>,
    fl_: Cell<f64>,
    ft_: Cell<f64>,
    fq_: Cell<f64>,
    fn__: Cell<f64>,
    fx_: Cell<f64>,
    wh_: Cell<f64>,
    slp_: Cell<f64>,
    run_: Cell<f64>,
    pu_: JC<Arr<R<S15>>>,
    pa_: Cell<f64>,
    le_: JC<Arr<R<S16>>>,
    ba_: JC<Arr<R<S17>>>,
    fk_: JC<Arr<R<S18>>>,
    win_: JC<Ta<f64>>,
    lamp_: JC<Ta<f64>>,
    sm_: Cell<f64>,
    sf_: JC<R<S20>>,
    kit_: JC<Arr<Arr<f64>>>,
    ap_: Cell<f64>,
    pk_: Cell<f64>,
    fy_: Cell<f64>,
    go_: Cell<bool>,
    cu_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { w_: Ld::ld(r), h_: Ld::ld(r), t_: Ld::ld(r), last_: Ld::ld(r), q_: Ld::ld(r), sp_: Ld::ld(r), hold_: Ld::ld(r), lap_: Ld::ld(r), gt_: Ld::ld(r), tt_: Ld::ld(r), ta_: Ld::ld(r), tx_: Ld::ld(r), cr_: Ld::ld(r), sn_: Ld::ld(r), sl_: Ld::ld(r), hh_: Ld::ld(r), wi_: Ld::ld(r), wp_: Ld::ld(r), wl_: Ld::ld(r), gu_: Ld::ld(r), fl_: Ld::ld(r), ft_: Ld::ld(r), fq_: Ld::ld(r), fn__: Ld::ld(r), fx_: Ld::ld(r), wh_: Ld::ld(r), slp_: Ld::ld(r), run_: Ld::ld(r), pu_: Ld::ld(r), pa_: Ld::ld(r), le_: Ld::ld(r), ba_: Ld::ld(r), fk_: Ld::ld(r), win_: Ld::ld(r), lamp_: Ld::ld(r), sm_: Ld::ld(r), sf_: Ld::ld(r), kit_: Ld::ld(r), ap_: Ld::ld(r), pk_: Ld::ld(r), fy_: Ld::ld(r), go_: Ld::ld(r), cu_: Ld::ld(r) } } }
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
static K_S11: [Sym; 3] = [Sym(173), Sym(136), Sym(135)];
#[inline] fn K_S11_(k: Sym) -> Option<usize> { match k.0 { 173 => Some(0), 136 => Some(1), 135 => Some(2), _ => None } }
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
    x0_: Cell<f64>,
    x1_: Cell<f64>,
    y0_: Cell<f64>,
    y1_: Cell<f64>,
    z0_: Cell<f64>,
    z1_: Cell<f64>,
    c_: JC<Arr<f64>>,
    k_: Cell<f64>,
    t_: Cell<f64>,
    s_: Cell<f64>,
    id_: Cell<f64>,
    w_: Cell<[f64; 2]>,
    c2_: JC<Arr<f64>>,
    a_: JC<Arr<f64>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), z0_: Ld::ld(r), z1_: Ld::ld(r), c_: Ld::ld(r), k_: Ld::ld(r), t_: Ld::ld(r), s_: Ld::ld(r), id_: Ld::ld(r), w_: Ld::ld(r), c2_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S14 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: Cell<[f64; 3]>,
    _6_: Cell<[f64; 4]>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r) } } }
pub struct S15 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    a_: Cell<f64>,
    r_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), a_: Ld::ld(r), r_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S16 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    a_: Cell<f64>,
    st_: Cell<f64>,
    n_: Cell<f64>,
    k_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    r_: Cell<f64>,
    g_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), a_: Ld::ld(r), st_: Ld::ld(r), n_: Ld::ld(r), k_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), r_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S17 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    vz_: Cell<f64>,
    a_: Cell<f64>,
    st_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), vz_: Ld::ld(r), a_: Ld::ld(r), st_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S18 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    v_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), v_: Ld::ld(r), n_: Ld::ld(r) } } }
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
    m_: JC<R<S21>>,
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
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { t_: Ld::ld(r), on_: Ld::ld(r), flash_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), storm_: Ld::ld(r), kind_: Ld::ld(r), id_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), nb_: Ld::ld(r), tb_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), x1_: Ld::ld(r), x0_: Ld::ld(r), m_: Ld::ld(r), free_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), row_: Ld::ld(r), fresh_: Ld::ld(r), sl_: Ld::ld(r), from_: Ld::ld(r), X_: Ld::ld(r), bs_: Ld::ld(r), last_: Ld::ld(r), px_: Ld::ld(r), py_: Ld::ld(r), fx_: Ld::ld(r), pn_: Ld::ld(r), bx_: Ld::ld(r), fy_: Ld::ld(r), gain_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), ground_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), rain_: Ld::ld(r), by_: Ld::ld(r), pt_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), c_: Ld::ld(r), q_: Ld::ld(r) } } }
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
    A_: JC<Arr<f64>>,
    B_: JC<Arr<f64>>,
    sk_: Cell<f64>,
    wt_: Cell<f64>,
    ht_: Cell<f64>,
    s0_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    s2_: JC<Arr<f64>>,
    dy_: Cell<f64>,
    du_: Cell<f64>,
    ni_: Cell<f64>,
    lm_: Cell<f64>,
    L_: Cell<[f64; 3]>,
    wn_: JC<Arr<f64>>,
    fc_: JC<Arr<f64>>,
    fg_: Cell<f64>,
    clr_: Cell<f64>,
    lt_: Cell<f64>,
    wl_: Cell<f64>,
    c3_: JC<Arr<f64>>,
    c2_: JC<Arr<f64>>,
    c1_: JC<Arr<f64>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { A_: Ld::ld(r), B_: Ld::ld(r), sk_: Ld::ld(r), wt_: Ld::ld(r), ht_: Ld::ld(r), s0_: Ld::ld(r), s1_: Ld::ld(r), s2_: Ld::ld(r), dy_: Ld::ld(r), du_: Ld::ld(r), ni_: Ld::ld(r), lm_: Ld::ld(r), L_: Ld::ld(r), wn_: Ld::ld(r), fc_: Ld::ld(r), fg_: Ld::ld(r), clr_: Ld::ld(r), lt_: Ld::ld(r), wl_: Ld::ld(r), c3_: Ld::ld(r), c2_: Ld::ld(r), c1_: Ld::ld(r) } } }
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
    g___c_308: R<S7>,
    g_DATA_3697: Arr<R<S2>>,
    g_MAPS_3702: Arr<R<S1>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_PG_5944: Arr<Sym>,
    g_HT_5965: Ta<f32>,
    g_RL_5978: Ta<f32>,
    g_RPX_5984: Cell<f64>,
    g_RPY_5985: Cell<f64>,
    g_RPZ_5986: Cell<f64>,
    g_HG_5994: JC<Ta<f32>>,
    g_BX_5996: Arr<R<S13>>,
    g_hT_6003: Cell<f64>,
    g_hF_6004: Cell<i64>,
    g_hX_6005: Cell<f64>,
    g_hY_6006: Cell<f64>,
    g_hZ_6007: Cell<f64>,
    g_TR_6011: Arr<R<S14>>,
    g_LDIR_6012: Arr<[f64; 3]>,
    g_RDY_6013: Cell<bool>,
    g_REG_6014: JC<Ta<u8>>,
    g_ALB_6015: JC<Ta<f32>>,
    g_SHD_6016: JC<Ta<f32>>,
    g_SKY__6017: JC<Ta<f32>>,
    g_DEP_6018: JC<Ta<f32>>,
    g_SNW_6019: JC<Ta<f32>>,
    g_WID_6021: JC<Ta<i8>>,
    g_WIW_6022: JC<Ta<f32>>,
    g_WXM_6023: JC<Ta<f32>>,
    g_WYM_6024: JC<Ta<f32>>,
    g_WZM_6025: JC<Ta<f32>>,
    g_LID_6026: JC<Ta<i8>>,
    g_LVA_6027: JC<Ta<f32>>,
    g_RFW_6028: JC<Ta<f32>>,
    g_RFI_6029: JC<Ta<i8>>,
    g_RVM_6030: JC<Ta<f32>>,
    g_SNR_6031: JC<Ta<f32>>,
    g_LAMPS_6032: Arr<[f64; 4]>,
    g_gR_6033: Cell<f64>,
    g_gG_6034: Cell<f64>,
    g_gB_6035: Cell<f64>,
    g_gx_6036: Cell<f64>,
    g_gy_6037: Cell<f64>,
    g_gz_6038: Cell<f64>,
    g_gS_6039: Cell<f64>,
    g_gW_6040: Cell<f64>,
    g_gM_6041: Cell<i64>,
    g_K_GRA_6043: Arr<Arr<f64>>,
    g_K_ROC_6044: Arr<Arr<f64>>,
    g_K_BAL_6045: Arr<f64>,
    g_K_SLE_6046: Arr<f64>,
    g_K_RAI_6047: Arr<f64>,
    g_K_ROA_6048: Arr<f64>,
    g_K_RIV_6049: Arr<f64>,
    g_K_SAN_6050: Arr<f64>,
    g_K_PIT_6051: Arr<f64>,
    g_K_WHI_6053: Arr<f64>,
    g_K_WIN_6054: Arr<f64>,
    g_K_DAR_6055: Arr<f64>,
    g_EDF_6057: Arr<Arr<f64>>,
    g_CST_6062: JC<Arr<R<S13>>>,
    g_D4_6066: JC<Ta<f32>>,
    g_ZB_6067: Ta<f32>,
    g_CR__6068: Ta<f32>,
    g_CG__6069: Ta<f32>,
    g_CB__6070: Ta<f32>,
    g_DX0_6071: Cell<i64>,
    g_DX1_6072: Cell<i64>,
    g_DY0_6073: Cell<i64>,
    g_DY1_6074: Cell<i64>,
    g_PZ_6075: Ta<f32>,
    g_Opx_6076: Cell<f64>,
    g_Opy_6077: Cell<f64>,
    g_Opz_6078: Cell<f64>,
    g_Oux_6079: Cell<f64>,
    g_Ouz_6080: Cell<f64>,
    g_Osl_6081: Cell<f64>,
    g_Osn_6082: Cell<f64>,
    g_Ofg_6083: Cell<f64>,
    g_Olm_6084: Cell<f64>,
    g_La_6085: Ta<f64>,
    g_Lb_6086: Ta<f64>,
    g_Ld_6087: Ta<f64>,
    g_Lh_6088: Ta<f64>,
    g_Lw_6089: Ta<f64>,
    g_RR_6091: Cell<f64>,
    g_RG_6092: Cell<f64>,
    g_RB_6093: Cell<f64>,
    g_OSF_6094: Cell<f64>,
    g_bX0_6097: Cell<i64>,
    g_bX1_6098: Cell<i64>,
    g_bY0_6099: Cell<i64>,
    g_bY1_6100: Cell<i64>,
    g_F0_6102: Ta<f64>,
    g_F1_6103: Ta<f64>,
    g_F2_6104: Ta<f64>,
    g_TXA_6106: Arr<f64>,
    g_TXB_6107: Arr<f64>,
    g_TB0_6111: Ta<f64>,
    g_TB1_6112: Ta<f64>,
    g_TB2_6113: Ta<f64>,
    g_RED_6115: Arr<f64>,
    g_REL_6116: Arr<f64>,
    g_CRE_6117: Arr<f64>,
    g_GOL_6118: Arr<f64>,
    g_NAV_6119: Arr<f64>,
    g_TEA_6120: Arr<f64>,
    g_BLU_6121: Arr<f64>,
    g_BLL_6122: Arr<f64>,
    g_YEL_6123: Arr<f64>,
    g_GRE_6124: Arr<f64>,
    g_ORA_6125: Arr<f64>,
    g_COA_6126: Arr<f64>,
    g_WOO_6127: Arr<f64>,
    g_WLT_6129: Arr<f64>,
    g_TAR_6130: Arr<f64>,
    g_LIL_6131: Arr<f64>,
    g_SIV_6132: Arr<f64>,
    g_WNC_6137: Ta<f64>,
    g_STR_6139: [f64; 3],
    g_CBX_6141: Cell<f64>,
    g_W1_6146: Arr<f64>,
    g_W2_6147: Arr<f64>,
    g_W3__6148: Arr<f64>,
    g_W4_6149: Arr<f64>,
    g_W5_6150: Arr<f64>,
    g_HST_6154: Arr<f64>,
    g_HSD_6155: Arr<f64>,
    g_FRD_6156: Arr<f64>,
    g_FRL_6157: Arr<f64>,
    g_SHT_6158: Arr<f64>,
    g_SHL_6159: Arr<f64>,
    g_TOFF_6167: Arr<Arr<f64>>,
    g_LMP_6175: Arr<Arr<f64>>,
    g_SPD_6176: Arr<f64>,
    g_WND_6178: Arr<f64>,
    g_KIT_6180: Arr<Arr<Arr<f64>>>,
    g_WORK_6181: Arr<f64>,
    g_a__6190: Cell<f64>,
    g_LG_6197: Arr<Arr<Arr<[f64; 3]>>>,
    g_SK3_6198: Arr<Arr<Arr<[f64; 3]>>>,
    g_V_6199: R<S23>,
    g_CTX_6201: JC<Ta<f32>>,
    g_FARH_6202: Ta<u8>,
    g_FAR2_6203: Ta<u8>,
    g_CLD_6205: Arr<Arr<f64>>,
    g_STAR_6211: Arr<[f64; 3]>,
    g_SUNC_6214: [f64; 3],
    g_SUNG_6215: [f64; 3],
    g_MOOC_6216: [f64; 3],
    g_MOOG_6217: [f64; 3],
    g_MOOD_6218: [f64; 3],
    g_FAC_6219: Arr<f64>,
    g_FRC_6221: [f64; 3],
    g_ROFC_6222: Arr<f64>,
    g_TON_6227: Arr<f64>,
    g_SLU_6228: Arr<Arr<f64>>,
    g_CLT_6231: Ta<f32>,
    g_FLOWM_6233: JC<Ta<f32>>,
    g_SWB_6234: Ta<i16>,
    g_HLM_6235: JC<Ta<f32>>,
    g_RIVP_6236: JC<Ta<i16>>,
    g_RAILS_6237: JC<Ta<f32>>,
    g_FOGM_6243: JC<Ta<f32>>,
    g_GTC_6244: Arr<Arr<f64>>,
    g_LRD_6245: Arr<f64>,
    g_LGN_6246: Arr<f64>,
    g_FIR_6253: Arr<[f64; 3]>,
    g_LEA_6254: Arr<[f64; 3]>,
    g_CRB_6266: Arr<f64>,
    g_SG1_6267: [f64; 3],
    g_SG2_6268: [f64; 3],
    g_LF_6271: Arr<Arr<f64>>,
    g_LFC_6272: Arr<Arr<f64>>,
    g_EDC_6278: Arr<[f64; 3]>,
    g_TBC_6279: Arr<[f64; 3]>,
    g_LVT_6280: Ta<f32>,
    g_MUG_6282: Arr<[f64; 3]>,
    g_CRK_6283: [f64; 3],
    g_PNK_6284: [f64; 3],
}
impl Core for W {
    const ID: &'static str = "modelrailway";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_PG_5944: Ld::ld(r), g_HT_5965: Ld::ld(r), g_RL_5978: Ld::ld(r), g_RPX_5984: Ld::ld(r), g_RPY_5985: Ld::ld(r), g_RPZ_5986: Ld::ld(r), g_HG_5994: Ld::ld(r), g_BX_5996: Ld::ld(r), g_hT_6003: Ld::ld(r), g_hF_6004: Ld::ld(r), g_hX_6005: Ld::ld(r), g_hY_6006: Ld::ld(r), g_hZ_6007: Ld::ld(r), g_TR_6011: Ld::ld(r), g_LDIR_6012: Ld::ld(r), g_RDY_6013: Ld::ld(r), g_REG_6014: Ld::ld(r), g_ALB_6015: Ld::ld(r), g_SHD_6016: Ld::ld(r), g_SKY__6017: Ld::ld(r), g_DEP_6018: Ld::ld(r), g_SNW_6019: Ld::ld(r), g_WID_6021: Ld::ld(r), g_WIW_6022: Ld::ld(r), g_WXM_6023: Ld::ld(r), g_WYM_6024: Ld::ld(r), g_WZM_6025: Ld::ld(r), g_LID_6026: Ld::ld(r), g_LVA_6027: Ld::ld(r), g_RFW_6028: Ld::ld(r), g_RFI_6029: Ld::ld(r), g_RVM_6030: Ld::ld(r), g_SNR_6031: Ld::ld(r), g_LAMPS_6032: Ld::ld(r), g_gR_6033: Ld::ld(r), g_gG_6034: Ld::ld(r), g_gB_6035: Ld::ld(r), g_gx_6036: Ld::ld(r), g_gy_6037: Ld::ld(r), g_gz_6038: Ld::ld(r), g_gS_6039: Ld::ld(r), g_gW_6040: Ld::ld(r), g_gM_6041: Ld::ld(r), g_K_GRA_6043: Ld::ld(r), g_K_ROC_6044: Ld::ld(r), g_K_BAL_6045: Ld::ld(r), g_K_SLE_6046: Ld::ld(r), g_K_RAI_6047: Ld::ld(r), g_K_ROA_6048: Ld::ld(r), g_K_RIV_6049: Ld::ld(r), g_K_SAN_6050: Ld::ld(r), g_K_PIT_6051: Ld::ld(r), g_K_WHI_6053: Ld::ld(r), g_K_WIN_6054: Ld::ld(r), g_K_DAR_6055: Ld::ld(r), g_EDF_6057: Ld::ld(r), g_CST_6062: Ld::ld(r), g_D4_6066: Ld::ld(r), g_ZB_6067: Ld::ld(r), g_CR__6068: Ld::ld(r), g_CG__6069: Ld::ld(r), g_CB__6070: Ld::ld(r), g_DX0_6071: Ld::ld(r), g_DX1_6072: Ld::ld(r), g_DY0_6073: Ld::ld(r), g_DY1_6074: Ld::ld(r), g_PZ_6075: Ld::ld(r), g_Opx_6076: Ld::ld(r), g_Opy_6077: Ld::ld(r), g_Opz_6078: Ld::ld(r), g_Oux_6079: Ld::ld(r), g_Ouz_6080: Ld::ld(r), g_Osl_6081: Ld::ld(r), g_Osn_6082: Ld::ld(r), g_Ofg_6083: Ld::ld(r), g_Olm_6084: Ld::ld(r), g_La_6085: Ld::ld(r), g_Lb_6086: Ld::ld(r), g_Ld_6087: Ld::ld(r), g_Lh_6088: Ld::ld(r), g_Lw_6089: Ld::ld(r), g_RR_6091: Ld::ld(r), g_RG_6092: Ld::ld(r), g_RB_6093: Ld::ld(r), g_OSF_6094: Ld::ld(r), g_bX0_6097: Ld::ld(r), g_bX1_6098: Ld::ld(r), g_bY0_6099: Ld::ld(r), g_bY1_6100: Ld::ld(r), g_F0_6102: Ld::ld(r), g_F1_6103: Ld::ld(r), g_F2_6104: Ld::ld(r), g_TXA_6106: Ld::ld(r), g_TXB_6107: Ld::ld(r), g_TB0_6111: Ld::ld(r), g_TB1_6112: Ld::ld(r), g_TB2_6113: Ld::ld(r), g_RED_6115: Ld::ld(r), g_REL_6116: Ld::ld(r), g_CRE_6117: Ld::ld(r), g_GOL_6118: Ld::ld(r), g_NAV_6119: Ld::ld(r), g_TEA_6120: Ld::ld(r), g_BLU_6121: Ld::ld(r), g_BLL_6122: Ld::ld(r), g_YEL_6123: Ld::ld(r), g_GRE_6124: Ld::ld(r), g_ORA_6125: Ld::ld(r), g_COA_6126: Ld::ld(r), g_WOO_6127: Ld::ld(r), g_WLT_6129: Ld::ld(r), g_TAR_6130: Ld::ld(r), g_LIL_6131: Ld::ld(r), g_SIV_6132: Ld::ld(r), g_WNC_6137: Ld::ld(r), g_STR_6139: Ld::ld(r), g_CBX_6141: Ld::ld(r), g_W1_6146: Ld::ld(r), g_W2_6147: Ld::ld(r), g_W3__6148: Ld::ld(r), g_W4_6149: Ld::ld(r), g_W5_6150: Ld::ld(r), g_HST_6154: Ld::ld(r), g_HSD_6155: Ld::ld(r), g_FRD_6156: Ld::ld(r), g_FRL_6157: Ld::ld(r), g_SHT_6158: Ld::ld(r), g_SHL_6159: Ld::ld(r), g_TOFF_6167: Ld::ld(r), g_LMP_6175: Ld::ld(r), g_SPD_6176: Ld::ld(r), g_WND_6178: Ld::ld(r), g_KIT_6180: Ld::ld(r), g_WORK_6181: Ld::ld(r), g_a__6190: Ld::ld(r), g_LG_6197: Ld::ld(r), g_SK3_6198: Ld::ld(r), g_V_6199: Ld::ld(r), g_CTX_6201: Ld::ld(r), g_FARH_6202: Ld::ld(r), g_FAR2_6203: Ld::ld(r), g_CLD_6205: Ld::ld(r), g_STAR_6211: Ld::ld(r), g_SUNC_6214: Ld::ld(r), g_SUNG_6215: Ld::ld(r), g_MOOC_6216: Ld::ld(r), g_MOOG_6217: Ld::ld(r), g_MOOD_6218: Ld::ld(r), g_FAC_6219: Ld::ld(r), g_FRC_6221: Ld::ld(r), g_ROFC_6222: Ld::ld(r), g_TON_6227: Ld::ld(r), g_SLU_6228: Ld::ld(r), g_CLT_6231: Ld::ld(r), g_FLOWM_6233: Ld::ld(r), g_SWB_6234: Ld::ld(r), g_HLM_6235: Ld::ld(r), g_RIVP_6236: Ld::ld(r), g_RAILS_6237: Ld::ld(r), g_FOGM_6243: Ld::ld(r), g_GTC_6244: Ld::ld(r), g_LRD_6245: Ld::ld(r), g_LGN_6246: Ld::ld(r), g_FIR_6253: Ld::ld(r), g_LEA_6254: Ld::ld(r), g_CRB_6266: Ld::ld(r), g_SG1_6267: Ld::ld(r), g_SG2_6268: Ld::ld(r), g_LF_6271: Ld::ld(r), g_LFC_6272: Ld::ld(r), g_EDC_6278: Ld::ld(r), g_TBC_6279: Ld::ld(r), g_LVT_6280: Ld::ld(r), g_MUG_6282: Ld::ld(r), g_CRK_6283: Ld::ld(r), g_PNK_6284: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1001(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8432: i64 = 0;
        let mut k_3_8433: i64 = 0;
        let mut k_4_8434: i64 = 0;
        let mut i_2_8435: i64 = 0;
        let mut i_3_8436: i64 = 0;
        let mut i_4_8437: i64 = 0;
        let mut p_2_8442: i64 = 0;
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
        i_2_8435 = 0;;
        'l2: while (i_2_8435 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8435 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8435 = i_2_8435 + 1;
        }
        i_3_8436 = 0;;
        'l3: while (i_3_8436 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8436 = i_3_8436 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8437 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8437 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8437 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8437; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8437, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8437, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8432 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8437; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8432) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8433 = (H_3761.geti(i_4_8437) - p_3765);;
                    k_4_8434 = (if (k_3_8433 < (-1)) { 0 } else { (if (k_3_8433 < 0) { 1 } else { (if (k_3_8433 == 0) { 2 } else { (if (k_3_8433 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8442 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8437; let t6 = self.f_sym_594((4096 + (((p_2_8442 * 5) + k_4_8434) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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

    fn f_clamp_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_C_1(&self, h_315: [f64; 3]) -> [f64; 3] {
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
        let mut c_2_7286: [f64; 3] = <[f64; 3]>::u();
        c_2_7286 = self.f_C_1(c_339);;
        r_340 = self.f_lin_9(c_2_7286[0]);
        g_341 = self.f_lin_9(c_2_7286[1]);
        b_342 = self.f_lin_9(c_2_7286[2]);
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
        let mut l_2_7287: f64 = f64::NAN;
        let mut m_2_7288: f64 = f64::NAN;
        let mut s_2_7289: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7287 = ((l_347 * l_347) * l_347);;
        m_2_7288 = ((m_348 * m_348) * m_348);;
        s_2_7289 = ((s_349 * s_349) * s_349);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_7287) - (3.3077115913 * m_2_7288)) + (0.2309699292 * s_2_7289))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7287) + (2.6097574011 * m_2_7288)) - (0.3413193965 * s_2_7289))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7287) - (0.7034186147 * m_2_7288)) + (1.707614701 * s_2_7289))) as f64)];
    }

    fn f_mixLab_14(&self, a_351: [f64; 3], b_352: [f64; 3], t_353: f64) -> [f64; 3] {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(a_351);
        B_355 = self.f_labOf_13(b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<[f64; 3]> {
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
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_719: f64 = b0_;         return self.f_mixLab_14(k_716.at((i_717 - 1)).c_.r().getf(n_719), k_716.at(i_717).c_.r().getf(n_719), t_718);
 });
            }
            i_717 = i_717 + 1;
        }
        <Arr<[f64; 3]>>::u()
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
        {  let t16 = self.f_clamp_2((s_815.sa_.get() + (dt_817 * (if (o_814.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_814.wx_.get() == Sym(132)) || storm_819) { (-0.08) } else { (-0.015) }) }))), 0.0, 1.0); s_815.sa_.set(t16); };
        el_822 = s_815.el_.get();
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2(((el_822 + 0.12) / 0.15), 0.0, 1.0); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_822 / 0.5), 0.0, 1.0); let t26: f64 = self.f_clamp_2(((-el_822) / 0.25), 0.0, 1.0); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0.0, 1.0); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_h2_878_0(&self, X_6299: i64, Y_6300: i64) -> f64 {
        let l_g_HT_5965 = self.g_HT_5965.sl();
        return l_g_HT_5965.get((i32i((((X_6299 * 73) + (Y_6300 * 151)) + 90000)) & i32i(4095)));
    }

    fn f_nz_879_0(&self, x_6301: f64, y_6302: f64) -> f64 {
        let mut X_6303: i64 = 0;
        let mut Y_6304: i64 = 0;
        let mut u_6305: f64 = f64::NAN;
        let mut v_6306: f64 = f64::NAN;
        let mut a_6307: f64 = f64::NAN;
        let mut b_6308: f64 = f64::NAN;
        let mut c_6309: f64 = f64::NAN;
        let mut d_6310: f64 = f64::NAN;
        let mut u_2_9387: f64 = f64::NAN;
        let mut v_2_9388: f64 = f64::NAN;
        X_6303 = i64f(m::floor(x_6301));
        Y_6304 = i64f(m::floor(y_6302));
        u_6305 = (x_6301 - (X_6303 as f64));
        v_6306 = (y_6302 - (Y_6304 as f64));
        u_2_9387 = ((u_6305 * u_6305) * (3.0 - (2.0 * u_6305)));;
        v_2_9388 = ((v_6306 * v_6306) * (3.0 - (2.0 * v_6306)));;
        a_6307 = self.f_h2_878_0(X_6303, Y_6304);
        b_6308 = self.f_h2_878_0((X_6303 + 1), Y_6304);
        c_6309 = self.f_h2_878_0(X_6303, (Y_6304 + 1));
        d_6310 = self.f_h2_878_0((X_6303 + 1), (Y_6304 + 1));
        return (((a_6307 + ((b_6308 - a_6307) * u_2_9387)) + ((c_6309 - a_6307) * v_2_9388)) + (((((a_6307 - b_6308) - c_6309) + d_6310) * u_2_9387) * v_2_9388));
    }

    fn f_sm_875(&self, a_6292: f64) -> f64 {
        return (if (a_6292 <= 0.0) { 0.0 } else { (if (a_6292 >= 1.0) { 1.0 } else { ((a_6292 * a_6292) * (3.0 - (2.0 * a_6292))) }) });
    }

    fn f_nz_879_1(&self, x_6301: f64, y_6302: i64) -> f64 {
        let mut X_6303: i64 = 0;
        let mut Y_6304: i64 = 0;
        let mut u_6305: f64 = f64::NAN;
        let mut v_6306: i64 = 0;
        let mut a_6307: f64 = f64::NAN;
        let mut b_6308: f64 = f64::NAN;
        let mut c_6309: f64 = f64::NAN;
        let mut d_6310: f64 = f64::NAN;
        let mut u_2_9387: f64 = f64::NAN;
        let mut v_2_9388: i64 = 0;
        X_6303 = i64f(m::floor(x_6301));
        Y_6304 = y_6302;
        u_6305 = (x_6301 - (X_6303 as f64));
        v_6306 = (y_6302 - Y_6304);
        u_2_9387 = ((u_6305 * u_6305) * (3.0 - (2.0 * u_6305)));;
        v_2_9388 = ((v_6306 * v_6306) * (3 - (2 * v_6306)));;
        a_6307 = self.f_h2_878_0(X_6303, Y_6304);
        b_6308 = self.f_h2_878_0((X_6303 + 1), Y_6304);
        c_6309 = self.f_h2_878_0(X_6303, (Y_6304 + 1));
        d_6310 = self.f_h2_878_0((X_6303 + 1), (Y_6304 + 1));
        return (((a_6307 + ((b_6308 - a_6307) * u_2_9387)) + ((c_6309 - a_6307) * (v_2_9388 as f64))) + (((((a_6307 - b_6308) - c_6309) + d_6310) * u_2_9387) * (v_2_9388 as f64)));
    }

    fn f_buildSky_948(&self) {
        let l_g_FARH_6202 = self.g_FARH_6202.sl();
        let l_g_FAR2_6203 = self.g_FAR2_6203.sl();
        let mut x_6820: i64 = 0;
        let mut y_6821: i64 = 0;
        let mut a_6822: f64 = f64::NAN;
        let mut b_6823: f64 = f64::NAN;
        let mut x_3_9630: i64 = 0;
        self.g_CTX_6201.set(Ta::<f32>::new(((256 * 26) as f64)));;
        y_6821 = 0;;
        'l1: while (y_6821 < 26) {
            x_6820 = 0;;
            'l2: while (x_6820 < 256) {
                a_6822 = ((self.f_nz_879_0(((((x_6820 as f64) * 0.03) + 40.0) + ((y_6821 as f64) * 0.06)), (((y_6821 as f64) * 0.2) + 3.0)) * 0.72) + (self.f_nz_879_0(((x_6820 as f64) * 0.09), (((y_6821 as f64) * 0.42) + 21.0)) * 0.28));;
                b_6823 = ((self.f_nz_879_0((((((x_6820 - 256) as f64) * 0.03) + 40.0) + ((y_6821 as f64) * 0.06)), (((y_6821 as f64) * 0.2) + 3.0)) * 0.72) + (self.f_nz_879_0((((x_6820 - 256) as f64) * 0.09), (((y_6821 as f64) * 0.42) + 21.0)) * 0.28));;
                { let t0 = self.g_CTX_6201.get(); let t1 = ((y_6821 * 256) + x_6820); let t2 = (a_6822 + ((b_6823 - a_6822) * self.f_sm_875((((x_6820 - 180) as f64) / 76.0)))); t0.set(t1, t2); };
                x_6820 = x_6820 + 1;
            }
            y_6821 = y_6821 + 1;
        }
        x_3_9630 = 0;;
        'l3: while (x_3_9630 < 128) {
            { let t3 = x_3_9630; let t4 = i64f(m::round((((12.6 - (2.4 * m::exp((-(m::sq((((x_3_9630 - 30) as f64) / 15.0))))))) - (1.6 * m::exp((-(m::sq((((x_3_9630 - 64) as f64) / 9.0))))))) - self.f_nz_879_1(((x_3_9630 as f64) * 0.2), 3)))); l_g_FARH_6202.seti(t3, t4); };
            { let t5 = x_3_9630; let t6 = i64f(m::round(((15.2 - (1.6 * m::exp((-(m::sq((((x_3_9630 - 8) as f64) / 12.0))))))) - (1.4 * self.f_nz_879_1(((x_3_9630 as f64) * 0.3), 8))))); l_g_FAR2_6203.seti(t5, t6); };
            x_3_9630 = x_3_9630 + 1;
        }
    }

    fn f_nearRail_884_0(&self, x_6338: i64, z_6339: i64, hi_6340: bool) -> f64 {
        let mut b_6341: i64 = 0;
        let mut dx_6343: i64 = 0;
        let mut dz_6344: i64 = 0;
        b_6341 = 99;
        if hi_6340 {
            return ((z_6339 - 50).abs() as f64);
        }
        if (x_6338 <= 27) {
            return ((z_6339 - 10).abs() as f64);
        }
        if (z_6339 > 36) {
            return ((x_6338 - 53).abs() as f64);
        }
        dx_6343 = (x_6338 - 27);;
        dz_6344 = (z_6339 - 36);;
        return m::abs((m::sqrt((((dx_6343 * dx_6343) + (dz_6344 * dz_6344)) as f64)) - 26.0));
    }

    fn f_rivX_885_0(&self, z_6346: i64) -> f64 {
        return ((-9.0 + (5.0 * m::sin((((z_6346 as f64) * 0.075) + 0.6)))) - ((z_6346 as f64) * 0.06));
    }

    fn f_rivW_886_0(&self, z_6347: i64) -> f64 {
        return (6.2 - ((z_6347 as f64) * 0.02));
    }

    fn f_land_887(&self, x_6348: i64, z_6349: i64) -> f64 {
        let mut h_6350: f64 = f64::NAN;
        let mut d_6351: f64 = f64::NAN;
        let mut r_6352: f64 = f64::NAN;
        let mut e_6353: f64 = f64::NAN;
        let mut k_6354: f64 = f64::NAN;
        let mut d_2_9391: f64 = f64::NAN;
        let mut d_3_9392: f64 = f64::NAN;
        let mut e_2_9393: f64 = f64::NAN;
        let mut r_2_9394: f64 = f64::NAN;
        let mut h_2_9395: f64 = f64::NAN;
        let mut k_2_9396: i64 = 0;
        let mut k_3_9397: f64 = f64::NAN;
        d_6351 = (((x_6348 - 50) as f64) / 33.0);;
        e_6353 = (((z_6349 - 61) as f64) / 23.0);;
        r_6352 = ((d_6351 * d_6351) + (e_6353 * e_6353));;
        h_6350 = ((29.0 * m::exp(((-(m::pow(r_6352, 1.35))) * 1.25))) * (1.0 + (0.1 * m::sin(((((x_6348 as f64) * 0.19) + 1.0) + ((z_6349 as f64) * 0.1))))));;
        if (h_6350 < 1.0) {
            h_6350 = (h_6350 * h_6350);;
        }
        d_2_9391 = (((x_6348 + 34) as f64) / 30.0);;
        e_2_9393 = (((z_6349 - 74) as f64) / 11.0);;
        h_2_9395 = m::max(h_6350, (4.0 * m::exp((-((d_2_9391 * d_2_9391) + (e_2_9393 * e_2_9393))))));;
        k_6354 = self.f_nearRail_884_0(x_6348, z_6349, false);;
        if ((x_6348 > 10) && (z_6349 < 40)) {
            h_2_9395 = m::min(h_2_9395, ((1.0 + (((4 - 1) as f64) * self.f_sm_875((m::atan2(((x_6348 - 27) as f64), ((36 - z_6349) as f64)) / 1.5)))) + (m::max(0.0, (k_6354 - 4.5)) * 1.5)));;
        }
        if ((z_6349 < 40) && (x_6348 < 50)) {
            h_2_9395 = m::min(h_2_9395, (1.0 + ((0.max((z_6349 - 36)) as f64) * 1.2)));;
        }
        d_3_9392 = m::abs(((x_6348 as f64) - self.f_rivX_885_0(z_6349)));;
        r_2_9394 = self.f_rivW_886_0(z_6349);;
        if (d_3_9392 < (r_2_9394 + 3.0)) {
            h_2_9395 = m::min(h_2_9395, (if (d_3_9392 < r_2_9394) { (-1.6) } else { ((-1.6) + ((d_3_9392 - r_2_9394) * 0.9)) }));;
        }
        k_2_9396 = (z_6349 - 50).abs();;
        if ((x_6348 > 6) && (x_6348 < 30)) {
            if ((k_2_9396 as f64) < 3.6) {
                h_2_9395 = 14.0;;
            } else {
                if (z_6349 < 50) {
                    h_2_9395 = m::min(h_2_9395, (14.0 - (((k_2_9396 as f64) - 3.6) * 1.7)));;
                } else {
                    h_2_9395 = m::min(m::max(h_2_9395, (14.0 - (((k_2_9396 as f64) - 3.6) * 2.0))), (14.0 + (if (x_6348 < 28) { 0.0 } else { (((k_2_9396 as f64) - 3.6) * 1.8) })));;
                }
            }
            if ((z_6349 < 50) && ((k_2_9396 as f64) >= 3.6)) {
                h_2_9395 = m::max(h_2_9395, (14.0 - (((k_2_9396 as f64) - 3.6) * 1.7)));;
            }
        }
        if (((x_6348 >= 28) && (x_6348 < 40)) && ((z_6349 as f64) > 53.6)) {
            h_2_9395 = m::min(h_2_9395, (14.0 + (((x_6348 - 28) as f64) * 1.7)));;
        }
        if ((x_6348 >= 28) && (x_6348 < 48)) {
            h_2_9395 = m::max(h_2_9395, ((((24.5 * self.f_sm_875((((x_6348 as f64) - 27.6) / 3.0))) - ((0.max((z_6349 - 52)) * 9) as f64)) - (m::max(0.0, (45.2 - (z_6349 as f64))) * (if ((z_6349 as f64) < 41.6) { 9.0 } else { 1.5 }))) - ((0.max((x_6348 - 40)) as f64) * 1.2)));;
        }
        if ((x_6348 <= 6) && (x_6348 > (-12))) {
            h_2_9395 = m::min(h_2_9395, ((1.0 + ((0.max(x_6348) as f64) * 0.3)) + ((0.max((z_6349 - 60)) as f64) * 0.5)));;
        }
        k_3_9397 = self.f_nearRail_884_0(x_6348, z_6349, false);;
        if (((k_3_9397 < 3.2) && (d_3_9392 > (r_2_9394 + 2.4))) && (h_2_9395 < 6.0)) {
            h_2_9395 = m::max(h_2_9395, (if (x_6348 > 27) { h_2_9395 } else { 1.0 }));;
        }
        return m::max(h_2_9395, (if (d_3_9392 < (r_2_9394 + 3.0)) { (-1.6) } else { (0.2 + (0.5 * self.f_nz_879_0(((x_6348 as f64) * 0.1), ((z_6349 as f64) * 0.1)))) }));
    }

    fn f_hAt_888(&self, x_6355: f64, z_6356: f64) -> f64 {
        let mut x_6355 = x_6355;
        let mut X_6357: i64 = 0;
        let mut Z_6358: i64 = 0;
        let mut u_6359: f64 = f64::NAN;
        let mut v_6360: f64 = f64::NAN;
        let mut i_6361: i64 = 0;
        let mut a_6362: f64 = f64::NAN;
        let mut b_6363: f64 = f64::NAN;
        let mut c_6364: f64 = f64::NAN;
        let mut d_6365: f64 = f64::NAN;
        x_6355 = (x_6355 + 88.0);;
        if ((((x_6355 < 0.0) || (x_6355 > ((176 - 2) as f64))) || (z_6356 < 0.0)) || (z_6356 > ((100 - 2) as f64))) {
            return -50.0;
        }
        X_6357 = (i32f(x_6355) | i32i(0));
        Z_6358 = (i32f(z_6356) | i32i(0));
        u_6359 = (x_6355 - (X_6357 as f64));
        v_6360 = (z_6356 - (Z_6358 as f64));
        i_6361 = ((Z_6358 * 176) + X_6357);
        a_6362 = self.g_HG_5994.r().get(i_6361);
        b_6363 = self.g_HG_5994.r().get((i_6361 + 1));
        c_6364 = self.g_HG_5994.r().get((i_6361 + 176));
        d_6365 = self.g_HG_5994.r().get(((i_6361 + 176) + 1));
        return (((a_6362 + ((b_6363 - a_6362) * u_6359)) + ((c_6364 - a_6362) * v_6360)) + (((((a_6362 - b_6363) - c_6364) + d_6365) * u_6359) * v_6360));
    }

    fn f_prj_880(&self, x_6311: f64, y_6312: f64, z_6313: f64) -> [f64; 4] {
        let mut dy_6314: f64 = f64::NAN;
        let mut dz_6315: f64 = f64::NAN;
        let mut d_6316: f64 = f64::NAN;
        let mut k_6317: f64 = f64::NAN;
        dy_6314 = (y_6312 - 99.60795744400255);
        dz_6315 = (z_6313 - (-171.5664027004991));
        d_6316 = (((-0.45399049973954675) * dy_6314) + (0.8910065241883679 * dz_6315));
        k_6317 = (205.0 / d_6316);
        return [(64.0 + (x_6311 * k_6317)), (40.5 - (((0.8910065241883679 * dy_6314) + (0.45399049973954675 * dz_6315)) * k_6317)), d_6316, k_6317];
    }

    fn f_roof_895(&self, b_6404: &R<S13>, ox_6405: f64, oy_6406: f64, oz_6407: f64, dx_6408: f64, dy_6409: f64, dz_6410: f64, t0_6411: f64, t1_6412: f64, f_6413: i64) -> bool {
        let mut i_6414: i64 = 0;
        let mut t_6415: f64 = f64::NAN;
        let mut p_6416: f64 = f64::NAN;
        let mut u_6417: f64 = f64::NAN;
        let mut w_6419: f64 = f64::NAN;
        let mut d_6420: f64 = f64::NAN;
        let mut mx_6421: f64 = f64::NAN;
        let mut mz_6422: f64 = f64::NAN;
        let mut h_6423: f64 = f64::NAN;
        let mut a_6424: f64 = f64::NAN;
        let mut c_6425: f64 = f64::NAN;
        w_6419 = ((b_6404.x1_.get() - b_6404.x0_.get()) / 2.0);
        d_6420 = ((b_6404.z1_.get() - b_6404.z0_.get()) / 2.0);
        mx_6421 = (b_6404.x0_.get() + w_6419);
        mz_6422 = (b_6404.z0_.get() + d_6420);
        h_6423 = (b_6404.y1_.get() - b_6404.y0_.get());
        i_6414 = 0;;
        'l1: while (i_6414 <= 14) {
            t_6415 = (t0_6411 + (((t1_6412 - t0_6411) * (i_6414 as f64)) / 14.0));;
            p_6416 = ((oy_6406 + (dy_6409 * t_6415)) - b_6404.y0_.get());;
            a_6424 = (m::abs(((oz_6407 + (dz_6410 * t_6415)) - mz_6422)) / d_6420);;
            c_6425 = (m::abs(((ox_6405 + (dx_6408 * t_6415)) - mx_6421)) / w_6419);;
            u_6417 = (if (b_6404.k_.get() == 1.0) { a_6424 } else { (if (b_6404.k_.get() == 2.0) { c_6425 } else { m::max(a_6424, c_6425) }) });;
            if (p_6416 <= ((h_6423 * (1.0 - u_6417)) + 0.05)) {
                self.g_hT_6003.set(t_6415);;
                if ((i_6414 == 0) && (if (b_6404.k_.get() == 1.0) { (f_6413 < 3) } else { (if (b_6404.k_.get() == 2.0) { ((f_6413 == 3) || (f_6413 == 4)) } else { false }) })) {
                    self.g_hF_6004.set((f_6413 + 20));;
                } else {
                    if ((b_6404.k_.get() == 1.0) || ((b_6404.k_.get() == 3.0) && (a_6424 >= c_6425))) {
                        self.g_hF_6004.set((if ((oz_6407 + (dz_6410 * t_6415)) < mz_6422) { 13 } else { 14 }));;
                    } else {
                        self.g_hF_6004.set((if ((ox_6405 + (dx_6408 * t_6415)) < mx_6421) { 11 } else { 12 }));;
                    }
                }
                return true;
            }
            i_6414 = i_6414 + 1;
        }
        return false;
    }

    fn f_hit_894(&self, b_6391: &R<S13>, ox_6392: f64, oy_6393: f64, oz_6394: f64, dx_6395: f64, dy_6396: f64, dz_6397: f64, tm_6398: f64) -> bool {
        let mut t0_6399: f64 = f64::NAN;
        let mut t1_6400: f64 = f64::NAN;
        let mut a_6401: f64 = f64::NAN;
        let mut c_6402: f64 = f64::NAN;
        let mut f_6403: i64 = 0;
        let mut t0_2_9402: f64 = f64::NAN;
        let mut a_2_9403: f64 = f64::NAN;
        let mut a_3_9404: f64 = f64::NAN;
        let mut a_4_9405: f64 = f64::NAN;
        let mut a_5_9406: f64 = f64::NAN;
        let mut a_6_9407: f64 = f64::NAN;
        let mut a_7_9408: f64 = f64::NAN;
        let mut a_8_9409: f64 = f64::NAN;
        let mut c_2_9410: f64 = f64::NAN;
        let mut c_3_9411: f64 = f64::NAN;
        let mut c_4_9412: f64 = f64::NAN;
        let mut c_5_9413: f64 = f64::NAN;
        t0_6399 = -1000000000.0;
        t1_6400 = tm_6398;
        f_6403 = 0;
        a_6401 = ((b_6391.x0_.get() - ox_6392) / dx_6395);;
        c_6402 = ((b_6391.x1_.get() - ox_6392) / dx_6395);;
        if (a_6401 > c_6402) {
            a_6401 = (a_6401 + c_6402);;
            c_6402 = (a_6401 - c_6402);;
            a_6401 = (a_6401 - c_6402);;
        }
        if (a_6401 > t0_6399) {
            t0_6399 = a_6401;;
            f_6403 = (if (dx_6395 > 0.0) { 1 } else { 2 });;
        }
        if (c_6402 < t1_6400) {
            t1_6400 = c_6402;;
        }
        a_2_9403 = ((b_6391.z0_.get() - oz_6394) / dz_6397);;
        c_2_9410 = ((b_6391.z1_.get() - oz_6394) / dz_6397);;
        if (a_2_9403 > c_2_9410) {
            a_2_9403 = (a_2_9403 + c_2_9410);;
            c_2_9410 = (a_2_9403 - c_2_9410);;
            a_2_9403 = (a_2_9403 - c_2_9410);;
        }
        if (a_2_9403 > t0_6399) {
            t0_6399 = a_2_9403;;
            f_6403 = (if (dz_6397 > 0.0) { 3 } else { 4 });;
        }
        if (c_2_9410 < t1_6400) {
            t1_6400 = c_2_9410;;
        }
        a_3_9404 = ((b_6391.y0_.get() - oy_6393) / dy_6396);;
        c_3_9411 = ((b_6391.y1_.get() - oy_6393) / dy_6396);;
        if (a_3_9404 > c_3_9411) {
            a_3_9404 = (a_3_9404 + c_3_9411);;
            c_3_9411 = (a_3_9404 - c_3_9411);;
            a_3_9404 = (a_3_9404 - c_3_9411);;
        }
        if (a_3_9404 > t0_6399) {
            t0_6399 = a_3_9404;;
            f_6403 = (if (dy_6396 < 0.0) { 5 } else { 6 });;
        }
        if (c_3_9411 < t1_6400) {
            t1_6400 = c_3_9411;;
        }
        if ((t0_6399 >= t1_6400) || (t1_6400 < 0.001)) {
            return false;
        }
        if (((b_6391.k_.get() == 1.0) || (b_6391.k_.get() == 2.0)) || (b_6391.k_.get() == 3.0)) {
            return self.f_roof_895(&b_6391, ox_6392, oy_6393, oz_6394, dx_6395, dy_6396, dz_6397, m::max(t0_6399, 0.001), t1_6400, f_6403);
        }
        if (t0_6399 < 0.001) {
            return false;
        }
        self.g_hT_6003.set(t0_6399);;
        self.g_hF_6004.set(f_6403);;
        if (b_6391.k_.get() == 5.0) {
            a_4_9405 = (ox_6392 + (dx_6395 * t0_6399));;
            c_4_9412 = (oy_6393 + (dy_6396 * t0_6399));;
            a_5_9406 = (a_4_9405 + 86.0);;
            a_6_9407 = ((a_5_9406 - ((i64f(m::floor((a_5_9406 / 10.0))) * 10) as f64)) - 5.0);;
            if ((c_4_9412 < (7.0 + m::sqrt(m::max(0.0, (12.2 - (a_6_9407 * a_6_9407)))))) && (m::abs(a_6_9407) < 3.5)) {
                t0_2_9402 = (((b_6391.z1_.get() - 0.01) - oz_6394) / dz_6397);;
                if (t0_2_9402 < t1_6400) {
                    a_7_9408 = ((ox_6392 + (dx_6395 * t0_2_9402)) + 86.0);;
                    a_8_9409 = ((a_7_9408 - ((i64f(m::floor((a_7_9408 / 10.0))) * 10) as f64)) - 5.0);;
                    c_5_9413 = (oy_6393 + (dy_6396 * t0_2_9402));;
                    if ((c_5_9413 > (7.0 + m::sqrt(m::max(0.0, (12.2 - (a_8_9409 * a_8_9409)))))) || (m::abs(a_8_9409) > 3.5)) {
                        self.g_hT_6003.set((t0_2_9402 - 1.0));;
                        self.g_hF_6004.set(7);;
                        return true;
                    }
                }
                return false;
            }
        }
        return true;
    }

    fn f_trace_896(&self, ox_6426: f64, oy_6427: f64, oz_6428: f64, dx_6429: f64, dy_6430: f64, dz_6431: f64, tm_6432: i64, any_6433: bool, list_6434: &Arr<R<S13>>) -> f64 {
        let mut dx_6429 = dx_6429;
        let mut dy_6430 = dy_6430;
        let mut dz_6431 = dz_6431;
        let mut best_6435: f64 = f64::NAN;
        let mut bt_6436: f64 = f64::NAN;
        let mut bf_6437: i64 = 0;
        let mut i_6438: i64 = 0;
        let mut L_6439: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut t_6440: f64 = f64::NAN;
        let mut a_6441: f64 = f64::NAN;
        let mut b_6442: f64 = f64::NAN;
        let mut y_6443: f64 = f64::NAN;
        let mut st_6444: f64 = f64::NAN;
        let mut k_6445: i64 = 0;
        let mut lo_6446: f64 = f64::NAN;
        let mut i_2_9419: i64 = 0;
        let mut t_3_9422: f64 = f64::NAN;
        best_6435 = -1.0;
        bt_6436 = (tm_6432 as f64);
        bf_6437 = 0;
        L_6439 = { let t0 = list_6434.clone(); if t0.some() { t0 } else { self.g_BX_5996.clone() } };
        dx_6429 = (dx_6429 + 0.000001);;
        dy_6430 = (dy_6430 + 0.000001);;
        dz_6431 = (dz_6431 + 0.000001);;
        i_6438 = 0;;
        'l1: while (i_6438 < L_6439.len()) {
            if self.f_hit_894(&L_6439.get(i_6438), ox_6426, oy_6427, oz_6428, dx_6429, dy_6430, dz_6431, bt_6436) {
                if any_6433 {
                    return 1.0;
                }
                bt_6436 = self.g_hT_6003.get();;
                best_6435 = L_6439.at(i_6438).id_.get();;
                bf_6437 = self.g_hF_6004.get();;
            }
            i_6438 = i_6438 + 1;
        }
        st_6444 = (if any_6433 { 1.3 } else { 1.5 });;
        a_6441 = (if any_6433 { 0.6 } else { m::max(m::max(0.0, ((40.0 - oy_6427) / dy_6430)), ((0.0 - oz_6428) / dz_6431)) });;
        lo_6446 = a_6441;;
        k_6445 = 0;;
        'l2: while (k_6445 < 90) {
            if (a_6441 > bt_6436) {
                break 'l2;
            }
            y_6443 = (oy_6427 + (dy_6430 * a_6441));;
            t_6440 = (oz_6428 + (dz_6431 * a_6441));;
            if ((((dy_6430 > 0.0) && (y_6443 > 40.0)) || (t_6440 > 75.0)) || ((dy_6430 < 0.0) && (y_6443 < -4.0))) {
                break 'l2;
            }
            if (y_6443 < self.f_hAt_888((ox_6426 + (dx_6429 * a_6441)), t_6440)) {
                if any_6433 {
                    return 1.0;
                }
                b_6442 = a_6441;;
                i_2_9419 = 0;;
                'l3: while (i_2_9419 < 6) {
                    t_3_9422 = ((lo_6446 + b_6442) / 2.0);;
                    if ((oy_6427 + (dy_6430 * t_3_9422)) < self.f_hAt_888((ox_6426 + (dx_6429 * t_3_9422)), (oz_6428 + (dz_6431 * t_3_9422)))) {
                        b_6442 = t_3_9422;;
                    } else {
                        lo_6446 = t_3_9422;;
                    }
                    i_2_9419 = i_2_9419 + 1;
                }
                if (b_6442 < bt_6436) {
                    bt_6436 = b_6442;;
                    best_6435 = -2.0;;
                }
                break 'l2;
            }
            lo_6446 = a_6441;;
            a_6441 = (a_6441 + st_6444);;
            k_6445 = k_6445 + 1;
        }
        if any_6433 {
            return 0.0;
        }
        self.g_hT_6003.set(bt_6436);;
        self.g_hF_6004.set(bf_6437);;
        self.g_hX_6005.set((ox_6426 + (dx_6429 * bt_6436)));;
        self.g_hY_6006.set((oy_6427 + (dy_6430 * bt_6436)));;
        self.g_hZ_6007.set((oz_6428 + (dz_6431 * bt_6436)));;
        return best_6435;
    }

    fn f_col3_898(&self, c_6449: &Arr<f64>, k_6450: f64) {
        self.g_gR_6033.set((c_6449.get(0) * k_6450));;
        self.g_gG_6034.set((c_6449.get(1) * k_6450));;
        self.g_gB_6035.set((c_6449.get(2) * k_6450));;
    }

    fn f_rivX_885_1(&self, z_6346: f64) -> f64 {
        return ((-9.0 + (5.0 * m::sin(((z_6346 * 0.075) + 0.6)))) - (z_6346 * 0.06));
    }

    fn f_rivW_886_1(&self, z_6347: f64) -> f64 {
        return (6.2 - (z_6347 * 0.02));
    }

    fn f_nearRail_884_1(&self, x_6338: f64, z_6339: f64, hi_6340: bool) -> f64 {
        let mut b_6341: i64 = 0;
        let mut dx_6343: f64 = f64::NAN;
        let mut dz_6344: f64 = f64::NAN;
        b_6341 = 99;
        if hi_6340 {
            return m::abs((z_6339 - 50.0));
        }
        if (x_6338 <= 27.0) {
            return m::abs((z_6339 - 10.0));
        }
        if (z_6339 > 36.0) {
            return m::abs((x_6338 - 53.0));
        }
        dx_6343 = (x_6338 - 27.0);;
        dz_6344 = (z_6339 - 36.0);;
        return m::abs((m::sqrt(((dx_6343 * dx_6343) + (dz_6344 * dz_6344))) - 26.0));
    }

    fn f_mx3_876(&self, a_6293: &Arr<f64>, b_6294: &Arr<f64>, t_6295: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![((a_6293.get(0) + ((b_6294.get(0) - a_6293.get(0)) * t_6295)) + 1.1e-7), ((a_6293.get(1) + ((b_6294.get(1) - a_6293.get(1)) * t_6295)) + 1.1e-7), ((a_6293.get(2) + ((b_6294.get(2) - a_6293.get(2)) * t_6295)) + 1.1e-7)]);
    }

    fn f_landSurf_899(&self, x_6451: f64, y_6452: f64, z_6453: f64) {
        let mut e_6454: f64 = f64::NAN;
        let mut hx1_6455: f64 = f64::NAN;
        let mut hz1_6456: f64 = f64::NAN;
        let mut l_6457: f64 = f64::NAN;
        let mut d_6458: f64 = f64::NAN;
        let mut n_6459: f64 = f64::NAN;
        let mut k_6460: f64 = f64::NAN;
        let mut a_6461: f64 = f64::NAN;
        let mut r_6462: f64 = f64::NAN;
        let mut d_2_9424: f64 = f64::NAN;
        let mut k_2_9425: i64 = 0;
        let mut k_3_9426: f64 = f64::NAN;
        let mut a_2_9427: f64 = f64::NAN;
        let mut a_3_9428: f64 = f64::NAN;
        let mut a_4_9429: f64 = f64::NAN;
        let mut a_5_9430: f64 = f64::NAN;
        let mut a_6_9431: f64 = f64::NAN;
        let mut a_7_9432: f64 = f64::NAN;
        e_6454 = 0.7;
        hx1_6455 = (self.f_hAt_888((x_6451 + e_6454), z_6453) - self.f_hAt_888((x_6451 - e_6454), z_6453));
        hz1_6456 = (self.f_hAt_888(x_6451, (z_6453 + e_6454)) - self.f_hAt_888(x_6451, (z_6453 - e_6454)));
        l_6457 = m::sqrt((((hx1_6455 * hx1_6455) + (hz1_6456 * hz1_6456)) + ((4.0 * e_6454) * e_6454)));
        self.g_gx_6036.set(((-hx1_6455) / l_6457));;
        self.g_gy_6037.set(((2.0 * e_6454) / l_6457));;
        self.g_gz_6038.set(((-hz1_6456) / l_6457));;
        self.g_gS_6039.set(1.0);;
        self.g_gM_6041.set(1);;
        if (z_6453 < 0.5) {
            self.f_col3_898(&(if (y_6452 > (-0.6)) { self.g_EDF_6057.get(1) } else { self.g_EDF_6057.get(0) }), 1.0);
            self.g_gx_6036.set(0.0);;
            self.g_gy_6037.set(0.0);;
            self.g_gz_6038.set(-1.0);;
            self.g_gS_6039.set(0.0);;
            return;
        }
        d_6458 = m::abs((x_6451 - self.f_rivX_885_1(z_6453)));;
        r_6462 = self.f_rivW_886_1(z_6453);;
        if ((d_6458 < (r_6462 + 0.6)) && (y_6452 < 0.0)) {
            self.f_col3_898(&self.g_K_RIV_6049, 1.0);
            self.g_gM_6041.set(2);;
            self.g_gx_6036.set({ let a_ = 0.0; self.g_gz_6038.set(a_); a_ });;
            self.g_gy_6037.set(1.0);;
            self.g_gS_6039.set(0.0);;
            return;
        }
        if ((d_6458 < (r_6462 + 1.6)) && (y_6452 < 0.4)) {
            self.f_col3_898(&self.g_K_SAN_6050, 1.0);
            return;
        }
        k_6460 = self.f_nearRail_884_1(x_6451, z_6453, false);;
        if ((k_6460 < 3.6) && ((z_6453 < 41.0) && ((x_6451 < 28.0) || (k_6460 < 3.6)))) {
            if ((x_6451 > 27.0) && (z_6453 < 9.0)) {
                k_2_9425 = 9;;
            } else {
                self.g_gS_6039.set((if (k_6460 < 2.8) { 0.22 } else { 0.8 }));;
                a_6461 = (if (x_6451 <= 27.0) { x_6451 } else { (if (z_6453 > 36.0) { z_6453 } else { (26.0 * m::atan2((x_6451 - 27.0), (36.0 - z_6453))) }) });;
                if (m::abs((k_6460 - 1.7)) < 0.42) {
                    self.f_col3_898(&self.g_K_RAI_6047, 1.0);
                    self.g_gS_6039.set(0.25);;
                } else {
                    if ((k_6460 < 2.7) && ((a_6461 - ((i64f(m::floor((a_6461 / 2.4))) as f64) * 2.4)) < 1.05)) {
                        self.f_col3_898(&self.g_K_SLE_6046, 1.14);
                    } else {
                        self.f_col3_898(&self.g_K_BAL_6045, 1.0);
                    }
                }
                return;
            }
        }
        k_3_9426 = self.f_nearRail_884_1(x_6451, z_6453, true);;
        if ((((k_3_9426 < 3.0) && (x_6451 > 5.0)) && (x_6451 < 34.0)) && (y_6452 < 15.0)) {
            self.f_col3_898(&(if ((k_3_9426 > 1.3) && (k_3_9426 < 2.1)) { self.g_K_RAI_6047.clone() } else { self.g_K_BAL_6045.clone() }), 1.0);
            self.g_gS_6039.set(0.25);;
            return;
        }
        d_2_9424 = m::sqrt((((x_6451 - 29.0) * (x_6451 - 29.0)) + ((z_6453 - 24.0) * (z_6453 - 24.0))));;
        if ((d_2_9424 < 9.6) && (y_6452 < 2.0)) {
            self.f_col3_898(&(if (d_2_9424 > 8.6) { self.g_K_BAL_6045.clone() } else { self.g_K_PIT_6051.clone() }), (if (d_2_9424 > 8.6) { 1.14 } else { 1.0 }));
            return;
        }
        if (((((y_6452 < 1.6) && (x_6451 > 14.0)) && (x_6451 < 44.0)) && (z_6453 > 26.0)) && (z_6453 < 35.0)) {
            a_2_9427 = (x_6451 - 17.0);;
            a_3_9428 = ((a_2_9427 - ((i64f(m::floor((a_2_9427 / 8.0))) * 8) as f64)) - 4.0);;
            a_4_9429 = m::abs(a_3_9428);;
            if (m::abs((a_4_9429 - 1.6)) < 0.4) {
                self.f_col3_898(&self.g_K_RAI_6047, 1.0);
            } else {
                self.f_col3_898(&self.g_K_BAL_6045, (if (a_4_9429 < 2.4) { 0.92 } else { 1.0 }));
            }
            return;
        }
        if (((((y_6452 < 1.6) && (x_6451 > 3.0)) && (x_6451 < 48.0)) && (z_6453 > 14.5)) && (z_6453 < 36.0)) {
            self.f_col3_898(&self.g_K_BAL_6045, 1.0);
            return;
        }
        a_5_9430 = (-23.0 + (0.0 * z_6453));;
        if ((((y_6452 < 1.6) && (z_6453 > 0.0)) && (z_6453 < 34.0)) && (m::abs((x_6451 + 20.8)) < 2.1)) {
            self.f_col3_898(&self.g_K_ROA_6048, (if ((m::abs((x_6451 + 20.8)) < 0.3) && ((z_6453 - ((i64f(m::floor((z_6453 / 3.0))) * 3) as f64)) < 1.6)) { 1.15 } else { 1.0 }));
            self.g_gM_6041.set(3);;
            return;
        }
        if ((((y_6452 < 1.6) && (z_6453 > 29.5)) && (z_6453 < 33.5)) && (x_6451 < (-18.7))) {
            self.f_col3_898(&self.g_K_ROA_6048, 1.0);
            self.g_gM_6041.set(3);;
            return;
        }
        if ((((((y_6452 < 1.6) && (z_6453 > 2.0)) && (z_6453 < 6.0)) && (x_6451 > -19.0)) && (x_6451 < 3.0)) && (0 != 0)) {
            return;
        }
        n_6459 = ((self.f_nz_879_0((x_6451 * 0.13), (z_6453 * 0.16)) * 0.7) + (self.f_nz_879_0((x_6451 * 0.4), (z_6453 * 0.5)) * 0.3));;
        if ((self.g_gy_6037.get() < 0.5) && (y_6452 > 3.0)) {
            a_6_9431 = (((y_6452 + (n_6459 * 3.0)) + (x_6451 * 0.12)) / 3.1);;
            a_7_9432 = (a_6_9431 - (i64f(m::floor(a_6_9431)) as f64));;
            self.f_col3_898(&self.g_K_ROC_6044.get((if (a_7_9432 < 0.3) { 1 } else { (if (a_7_9432 < 0.42) { 2 } else { 0 }) })), 1.0);
            self.g_gS_6039.set(0.3);;
            return;
        }
        if ((z_6453 < 46.0) && (x_6451 < 48.0)) {
            self.f_col3_898(&self.f_mx3_876(&self.g_K_GRA_6043.get(0), &self.g_K_GRA_6043.get(1), (if (n_6459 > 0.55) { 0.85 } else { 0.5 })), 1.0);
            return;
        }
        self.f_col3_898(&self.g_K_GRA_6043.get((if (n_6459 > 0.62) { 2 } else { (if (n_6459 > 0.42) { 1 } else { (if (n_6459 > 0.27) { 0 } else { 3 }) }) })), 1.0);
    }

    fn f_shedArch_893(&self, u_6388: f64, y_6389: f64) -> bool {
        let mut c_6390: f64 = f64::NAN;
        c_6390 = ((u_6388 - ((i64f(m::floor((u_6388 / 8.0))) * 8) as f64)) - 4.0);
        return ((m::abs(c_6390) < 2.7) && (y_6389 < (4.0 + m::sqrt(m::max(0.0, (7.3 - (c_6390 * c_6390)))))));
    }

    fn f_boxSurf_900(&self, b_6463: &R<S13>, f_6464: i64, x_6465: f64, y_6466: f64, z_6467: f64) {
        let mut f_6464 = f_6464;
        let mut u_6468: f64 = f64::NAN;
        let mut v_6469: f64 = f64::NAN;
        let mut n_6470: i64 = 0;
        let mut w_6471: f64 = f64::NAN;
        let mut a_6472: f64 = f64::NAN;
        let mut c_6473: i64 = 0;
        let mut r2_6474: f64 = f64::NAN;
        let mut cc_6475: Arr<f64> = <Arr<f64>>::u();
        let mut k_6476: f64 = f64::NAN;
        let mut nx_6477: f64 = f64::NAN;
        let mut ny_6478: f64 = f64::NAN;
        let mut nz1_6479: f64 = f64::NAN;
        let mut k_2_9433: f64 = f64::NAN;
        let mut r2_3_9435: i64 = 0;
        let mut v_3_9437: f64 = f64::NAN;
        let mut v_4_9438: f64 = f64::NAN;
        let mut u_2_9439: f64 = f64::NAN;
        let mut u_3_9440: f64 = f64::NAN;
        let mut u_4_9441: f64 = f64::NAN;
        let mut u_5_9442: f64 = f64::NAN;
        let mut u_6_9443: f64 = f64::NAN;
        let mut u_7_9444: f64 = f64::NAN;
        let mut u_8_9445: f64 = f64::NAN;
        let mut u_9_9446: f64 = f64::NAN;
        let mut a_2_9450: f64 = f64::NAN;
        let mut a_3_9451: f64 = f64::NAN;
        let mut a_4_9452: f64 = f64::NAN;
        let mut a_5_9453: f64 = f64::NAN;
        let mut a_6_9454: f64 = f64::NAN;
        cc_6475 = b_6463.c_.get();
        k_6476 = 1.0;
        nx_6477 = 0.0;
        ny_6478 = 0.0;
        nz1_6479 = 0.0;
        self.g_gS_6039.set(0.0);;
        self.g_gW_6040.set(-1.0);;
        self.g_gM_6041.set(1);;
        if (f_6464 > 20) {
            f_6464 = (f_6464 - 20);;
            cc_6475 = { let t0 = b_6463.c2_.get(); if t0.some() { t0 } else { cc_6475.clone() } };;
        }
        if (f_6464 == 1) {
            nx_6477 = -1.0;;
        } else {
            if (f_6464 == 2) {
                nx_6477 = 1.0;;
            } else {
                if (f_6464 == 3) {
                    nz1_6479 = -1.0;;
                } else {
                    if (f_6464 == 4) {
                        nz1_6479 = 1.0;;
                    } else {
                        if (f_6464 == 5) {
                            ny_6478 = 1.0;;
                            self.g_gS_6039.set(1.0);;
                        } else {
                            if (f_6464 == 7) {
                                ny_6478 = (-0.4);;
                                nz1_6479 = (-0.4);;
                                k_6476 = 0.55;;
                            } else {
                                if (f_6464 > 10) {
                                    r2_6474 = (if (b_6463.k_.get() == 3.0) { 1.9 } else { 1.2 });;
                                    ny_6478 = 0.72;;
                                    if (f_6464 == 11) {
                                        nx_6477 = (-0.69);;
                                    } else {
                                        if (f_6464 == 12) {
                                            nx_6477 = 0.69;;
                                        } else {
                                            if (f_6464 == 13) {
                                                nz1_6479 = (-0.69);;
                                            } else {
                                                nz1_6479 = 0.69;;
                                            }
                                        }
                                    }
                                    self.g_gS_6039.set((if (b_6463.k_.get() == 3.0) { 0.35 } else { 0.92 }));;
                                    v_6469 = (y_6466 - b_6463.y0_.get());;
                                    if (b_6463.k_.get() != 3.0) {
                                        k_6476 = (if (((v_6469 / 1.3) - (i64f(m::floor((v_6469 / 1.3))) as f64)) < 0.3) { 0.9 } else { 1.03 });;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        self.f_col3_898(&cc_6475, k_6476);
        self.g_gx_6036.set(nx_6477);;
        self.g_gy_6037.set(ny_6478);;
        self.g_gz_6038.set(nz1_6479);;
        if ((b_6463.t_.get() == 1.0) && (f_6464 < 5)) {
            u_6468 = (if (f_6464 < 3) { (z_6467 - b_6463.z0_.get()) } else { (x_6465 - b_6463.x0_.get()) });;
            w_6471 = (if (f_6464 < 3) { (b_6463.z1_.get() - b_6463.z0_.get()) } else { (b_6463.x1_.get() - b_6463.x0_.get()) });;
            n_6470 = 1.max(i64f(m::round((w_6471 / 3.4))));;
            a_6472 = ((u_6468 / w_6471) * (n_6470 as f64));;
            c_6473 = i64f(m::floor(a_6472));;
            a_2_9450 = ((((a_6472 - (c_6473 as f64)) - 0.5) * w_6471) / (n_6470 as f64));;
            v_3_9437 = (y_6466 - b_6463.y0_.get());;
            r2_3_9435 = (if (v_3_9437 > 3.9) { 1 } else { 0 });;
            if ((((f_6464 == 3) && (c_6473 == (i32i(n_6470) >> (1 & 31)))) && (r2_3_9435 == 0)) && (v_3_9437 < 3.0)) {
                if (m::abs(a_2_9450) < 0.85) {
                    self.f_col3_898(&self.g_K_DAR_6055, 1.2);
                }
            } else {
                if ((m::abs(a_2_9450) < 0.95) && (if (r2_3_9435 != 0) { ((v_3_9437 > 4.2) && (v_3_9437 < 5.9)) } else { ((v_3_9437 > 1.4) && (v_3_9437 < 3.1)) })) {
                    self.f_col3_898(&self.g_K_WIN_6054, 1.0);
                    self.g_gW_6040.set(((((b_6463.id_.get() * 3.0) + ((c_6473 * 2) as f64)) + (r2_3_9435 as f64)) % 24.0));;
                } else {
                    if (v_3_9437 > ((b_6463.y1_.get() - b_6463.y0_.get()) - 0.5)) {
                        self.f_col3_898(&cc_6475, 1.1);
                    }
                }
            }
        } else {
            if ((b_6463.t_.get() == 2.0) && (f_6464 < 5)) {
                v_4_9438 = (y_6466 - b_6463.y0_.get());;
                u_2_9439 = (if (f_6464 < 3) { (z_6467 - 39.5) } else { (x_6465 + 43.0) });;
                if (((v_4_9438 > 8.4) && (v_4_9438 < 11.6)) && (m::abs(u_2_9439) < 1.5)) {
                    self.f_col3_898(&self.g_K_WHI_6053, 1.0);
                    self.g_gW_6040.set(24.0);;
                } else {
                    if (((v_4_9438 > 3.0) && (v_4_9438 < 6.6)) && (m::abs(u_2_9439) < 0.9)) {
                        self.f_col3_898(&self.g_K_WIN_6054, 1.0);
                        self.g_gW_6040.set(25.0);;
                    }
                }
            } else {
                if ((b_6463.t_.get() == 3.0) && (f_6464 == 5)) {
                    if (z_6467 < 14.4) {
                        self.f_col3_898(&self.g_K_WHI_6053, 1.0);
                    }
                } else {
                    if ((b_6463.t_.get() == 4.0) && (f_6464 == 3)) {
                        u_3_9440 = ((x_6465 - b_6463.x0_.get()) / 2.8);;
                        a_3_9451 = (u_3_9440 - (i64f(m::floor(u_3_9440)) as f64));;
                        if ((((a_3_9451 > 0.22) && (a_3_9451 < 0.8)) && (y_6466 > 3.4)) && (y_6466 < 6.2)) {
                            self.f_col3_898(&self.g_K_WIN_6054, 1.0);
                            self.g_gW_6040.set(((26 + (i32i(i64f(m::floor(u_3_9440))) & i32i(1))) as f64));;
                        }
                    } else {
                        if ((b_6463.k_.get() == 5.0) && (f_6464 == 3)) {
                            u_4_9441 = (x_6465 + 86.0);;
                            u_5_9442 = ((u_4_9441 - ((i64f(m::floor((u_4_9441 / 10.0))) * 10) as f64)) - 5.0);;
                            a_4_9452 = m::sqrt(((u_5_9442 * u_5_9442) + ((y_6466 - 7.0) * (y_6466 - 7.0))));;
                            if (((y_6466 > 7.0) && (a_4_9452 > 3.4)) && (a_4_9452 < 4.5)) {
                                self.f_col3_898(&cc_6475, 1.12);
                            } else {
                                if ((i32i((i64f(m::floor((y_6466 / 1.6))) + i64f(m::floor((x_6465 / 3.0))))) & i32i(3)) == 0) {
                                    self.f_col3_898(&cc_6475, 0.94);
                                }
                            }
                        } else {
                            if ((b_6463.t_.get() == 5.0) && (f_6464 == 3)) {
                                if (y_6466 < 12.8) {
                                    self.f_col3_898(&cc_6475, 0.86);
                                }
                            } else {
                                if ((b_6463.t_.get() == 5.0) && (f_6464 == 5)) {
                                    k_2_9433 = m::abs((z_6467 - 50.0));;
                                    a_5_9453 = (x_6465 - ((i64f(m::floor((x_6465 / 2.2))) as f64) * 2.2));;
                                    if (m::abs((k_2_9433 - 1.6)) < 0.5) {
                                        self.f_col3_898(&self.g_K_RAI_6047, 1.0);
                                        self.g_gS_6039.set(0.15);;
                                    } else {
                                        self.g_gS_6039.set(0.25);;
                                        self.f_col3_898(&(if ((a_5_9453 < 1.0) && (k_2_9433 < 2.6)) { self.g_K_SLE_6046.clone() } else { self.g_K_BAL_6045.clone() }), 1.0);
                                    }
                                } else {
                                    if ((b_6463.t_.get() == 7.0) && (f_6464 == 3)) {
                                        u_6_9443 = (x_6465 - ((i64f(m::floor((x_6465 / 5.0))) * 5) as f64));;
                                        a_6_9454 = m::abs((m::abs((u_6_9443 - 2.5)) - ((y_6466 - 1.1) * 1.6)));;
                                        if ((y_6466 < 2.1) && (a_6_9454 > 0.7)) {
                                            self.f_col3_898(&self.g_K_DAR_6055, 1.4);
                                        }
                                    } else {
                                        if ((b_6463.k_.get() == 6.0) && (f_6464 == 3)) {
                                            u_7_9444 = (x_6465 - 53.0);;
                                            if ((m::abs(u_7_9444) < 3.4) && (y_6466 < (9.0 + m::sqrt(m::max(0.0, (11.6 - (u_7_9444 * u_7_9444))))))) {
                                                self.f_col3_898(&self.g_K_DAR_6055, 0.8);
                                                self.g_gW_6040.set(30.0);;
                                            } else {
                                                if (m::sqrt(((u_7_9444 * u_7_9444) + (if (y_6466 > 9.0) { ((y_6466 - 9.0) * (y_6466 - 9.0)) } else { 0.0 }))) < 4.4) {
                                                    self.f_col3_898(&self.g_K_WHI_6053, 0.97);
                                                }
                                            }
                                        } else {
                                            if ((b_6463.t_.get() == 9.0) && (f_6464 == 3)) {
                                                u_8_9445 = ((x_6465 - b_6463.x0_.get()) / 1.7);;
                                                if (((y_6466 > 2.0) && (y_6466 < 3.0)) && ((u_8_9445 - (i64f(m::floor(u_8_9445)) as f64)) > 0.25)) {
                                                    self.f_col3_898(&self.g_K_WIN_6054, 0.9);
                                                }
                                            } else {
                                                if ((b_6463.t_.get() == 8.0) && (f_6464 == 3)) {
                                                    u_9_9446 = (x_6465 - 17.0);;
                                                    if self.f_shedArch_893(u_9_9446, (y_6466 - 0.3)) {
                                                        self.f_col3_898(&self.g_K_DAR_6055, 1.0);
                                                        self.g_gW_6040.set(28.0);;
                                                    } else {
                                                        if (y_6466 > 7.0) {
                                                            self.f_col3_898(&cc_6475, 1.1);
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn f_sunAt_901(&self, x_6480: f64, y_6481: f64, z_6482: f64, d_6483: [f64; 3]) -> i64 {
        let mut i_6484: i64 = 0;
        let mut t_6485: f64 = f64::NAN;
        let mut a_6486: f64 = f64::NAN;
        let mut b_6487: f64 = f64::NAN;
        let mut r_6488: f64 = f64::NAN;
        let mut q_6490: f64 = f64::NAN;
        let mut T_6491: R<S14> = <R<S14>>::u();
        if tr(self.f_trace_896(x_6480, y_6481, z_6482, d_6483[0], d_6483[1], d_6483[2], 90, true, &self.g_CST_6062.get())) {
            return 0;
        }
        i_6484 = 0;;
        'l1: while (i_6484 < self.g_TR_6011.len()) {
            'c1: {
                T_6491 = self.g_TR_6011.get(i_6484);;
                a_6486 = (T_6491._0_.get() - x_6480);;
                b_6487 = (T_6491._1_.get() - z_6482);;
                t_6485 = (((a_6486 * d_6483[0]) + (b_6487 * d_6483[2])) / ((d_6483[0] * d_6483[0]) + (d_6483[2] * d_6483[2])));;
                if (t_6485 < 0.5) {
                    break 'c1;
                }
                q_6490 = ((y_6481 + (d_6483[1] * t_6485)) - T_6491._4_.get());;
                if ((q_6490 < 1.0) || (q_6490 > T_6491._2_.get())) {
                    break 'c1;
                }
                r_6488 = (((1.05 - (q_6490 / T_6491._2_.get())) * T_6491._2_.get()) * 0.3);;
                a_6486 = (a_6486 - (d_6483[0] * t_6485));;
                b_6487 = (b_6487 - (d_6483[2] * t_6485));;
                if (((a_6486 * a_6486) + (b_6487 * b_6487)) < (r_6488 * r_6488)) {
                    return 0;
                }
            }
            i_6484 = i_6484 + 1;
        }
        return 1;
    }

    fn f_hsh_622_0(&self, n_4184: f64) -> f64 {
        let mut n_2_8624: f64 = f64::NAN;
        n_2_8624 = (m::sin(((n_4184 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8624 - (i64f(m::floor(n_2_8624)) as f64));
    }

    fn f_rail_883_0(&self, s_6334: i64) {
        let l_g_RL_5978 = self.g_RL_5978.sl();
        let mut i_6335: i64 = 0;
        let mut f_6336: f64 = f64::NAN;
        let mut j_6337: i64 = 0;
        let mut s_2_9389: f64 = f64::NAN;
        let mut s_3_9390: f64 = f64::NAN;
        s_2_9389 = ((s_6334 as f64) / 367.5);;
        s_3_9390 = ((s_2_9389 - (i64f(m::floor(s_2_9389)) as f64)) * 735.0);;
        i_6335 = i64f(m::floor(s_3_9390));
        f_6336 = (s_3_9390 - (i_6335 as f64));
        if (i_6335 >= 735) {
            i_6335 = 0;;
        }
        j_6337 = (if ((i_6335 + 1) >= 735) { 0 } else { (i_6335 + 1) });;
        i_6335 = (i_6335 * 3);;
        j_6337 = (j_6337 * 3);;
        self.g_RPX_5984.set((l_g_RL_5978.get(i_6335) + ((l_g_RL_5978.get(j_6337) - l_g_RL_5978.get(i_6335)) * f_6336)));;
        self.g_RPY_5985.set((l_g_RL_5978.get((i_6335 + 1)) + ((l_g_RL_5978.get((j_6337 + 1)) - l_g_RL_5978.get((i_6335 + 1))) * f_6336)));;
        self.g_RPZ_5986.set((l_g_RL_5978.get((i_6335 + 2)) + ((l_g_RL_5978.get((j_6337 + 2)) - l_g_RL_5978.get((i_6335 + 2))) * f_6336)));;
    }

    fn f_buildMore_963(&self) {
        let mut x_6983: i64 = 0;
        let mut y_6984: i64 = 0;
        let mut p_6985: i64 = 0;
        let mut a_6986: f64 = f64::NAN;
        let mut b_6987: f64 = f64::NAN;
        let mut L_6988: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9745: i64 = 0;
        let mut y_3_9746: i64 = 0;
        let mut x_3_9748: i64 = 0;
        let mut a_2_9749: f64 = f64::NAN;
        let mut a_3_9750: f64 = f64::NAN;
        let mut b_2_9752: f64 = f64::NAN;
        L_6988 = Arr::<f64>::of(vec![]);
        self.g_FLOWM_6233.set(Ta::<f32>::new(((128 * 128) as f64)));;
        y_6984 = 0;;
        'l1: while (y_6984 < 128) {
            x_6983 = 0;;
            'l2: while (x_6983 < 128) {
                a_6986 = self.f_nz_879_0(((x_6983 as f64) * 0.25), (((y_6984 as f64) / 128.0) * 6.0));;
                b_6987 = self.f_nz_879_0((((x_6983 as f64) * 0.25) - 32.0), (((y_6984 as f64) / 128.0) * 6.0));;
                a_2_9749 = (a_6986 + ((b_6987 - a_6986) * self.f_sm_875((((x_6983 - 90) as f64) / 38.0))));;
                b_2_9752 = (self.f_nz_879_0(((x_6983 as f64) * 0.25), ((((y_6984 - 128) as f64) / 128.0) * 6.0)) * 1.0);;
                a_3_9750 = (if (y_6984 > 96) { (a_2_9749 + ((b_2_9752 - a_2_9749) * self.f_sm_875((((y_6984 - 96) as f64) / 32.0)))) } else { a_2_9749 });;
                self.g_FLOWM_6233.r().set(((y_6984 * 128) + x_6983), (if (a_3_9750 > 0.64) { 1.0 } else { (if (a_3_9750 > 0.52) { 0.72 } else { (if (a_3_9750 > 0.38) { 0.42 } else { 0.1 }) }) }));;
                x_6983 = x_6983 + 1;
            }
            y_6984 = y_6984 + 1;
        }
        self.g_SNR_6031.set(Ta::<f32>::new(8192.0));;
        self.g_HLM_6235.set(Ta::<f32>::new(8192.0));;
        p_6985 = 0;;
        'l3: while (p_6985 < 8192) {
            if (self.g_REG_6014.r().geti(p_6985) == 1) {
                { let t0 = self.g_SNR_6031.get(); let t1 = p_6985; let t2 = ((0.1 + (0.75 * self.f_nz_879_0((self.g_WXM_6023.r().get(p_6985) * 0.2), (self.g_WZM_6025.r().get(p_6985) * 0.27)))) + (0.12 * self.f_hsh_622_0(((p_6985 as f64) * 0.37)))); t0.set(t1, t2); };
                y_2_9745 = (i32i(p_6985) >> (7 & 31));;
                { let t3 = self.g_HLM_6235.get(); let t4 = p_6985; let t5 = (if ((i32i(y_2_9745) & i32i(1)) != 0) { 1.0 } else { (self.f_hsh_622_0(((((i32i(((i32i(p_6985) & i32i(127)) + ((i32i(y_2_9745) >> (1 & 31)) % 3))) >> (1 & 31)) as f64) * 1.91) + ((y_2_9745 as f64) * 7.7))) * (1.5 - self.f_nz_879_0((self.g_WXM_6023.r().get(p_6985) * 0.3), ((self.g_WZM_6025.r().get(p_6985) * 0.3) + 9.0)))) }); t3.set(t4, t5); };
                if (self.g_RVM_6030.r().get(p_6985) > 0.0) {
                    let _ = L_6988.push((p_6985 as f64));
                }
            }
            p_6985 = p_6985 + 1;
        }
        self.g_RIVP_6236.set(Ta::<i16>::from(&L_6988));;
        self.g_RAILS_6237.set(Ta::<f32>::new(((i32f((((735 * 3) as f64) / 4.0)) | i32i(0)) as f64)));;
        x_3_9748 = 0;;
        'l4: while ((x_3_9748 as f64) < ((self.g_RAILS_6237.r().len() as f64) / 3.0)) {
            self.f_rail_883_0((x_3_9748 * 2));
            y_3_9746 = 0;;
            'l5: while (y_3_9746 < 3) {
                { let t6 = self.g_RAILS_6237.get(); let t7 = ((x_3_9748 * 3) + y_3_9746); let t8 = (((self.f_sunAt_901(self.g_RPX_5984.get(), (self.g_RPY_5985.get() + 5.0), self.g_RPZ_5986.get(), self.g_LDIR_6012.get(y_3_9746)) as f64) * 0.6) + ((self.f_sunAt_901(self.g_RPX_5984.get(), (self.g_RPY_5985.get() + 2.0), (self.g_RPZ_5986.get() - 1.0), self.g_LDIR_6012.get(y_3_9746)) as f64) * 0.4)); t6.set(t7, t8); };
                y_3_9746 = y_3_9746 + 1;
            }
            x_3_9748 = x_3_9748 + 1;
        }
    }

    fn f_fogAt_966(&self, x_7010: f64, y_7011: f64, z_7012: f64) -> f64 {
        return self.f_clamp_2(((0.1 + (0.62 * self.f_sm_875(((z_7012 - 8.0) / 60.0)))) + ((0.34 * self.f_sm_875(((z_7012 - 16.0) / 20.0))) * self.f_clamp_2((1.0 - (y_7011 / 13.0)), 0.0, 1.0))), 0.0, 0.94);
    }

    fn f_build_902(&self) {
        let mut x_6492: i64 = 0;
        let mut y_6493: i64 = 0;
        let mut p_6494: i64 = 0;
        let mut i_6495: i64 = 0;
        let mut j_6496: i64 = 0;
        let mut s_6497: i64 = 0;
        let mut P_6498: [f64; 3] = <[f64; 3]>::u();
        let mut L_6499: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut id_6500: f64 = f64::NAN;
        let mut d_6501: f64 = f64::NAN;
        let mut cx_6502: f64 = f64::NAN;
        let mut cy_6503: f64 = f64::NAN;
        let mut dx_6504: f64 = f64::NAN;
        let mut dy_6505: f64 = f64::NAN;
        let mut dz_6506: f64 = f64::NAN;
        let mut o_6507: f64 = f64::NAN;
        let mut n_6509: i64 = 0;
        let mut a_6510: f64 = f64::NAN;
        let mut b_6511: R<S13> = <R<S13>>::u();
        let mut e_6512: f64 = f64::NAN;
        let mut q_6513: [f64; 4] = <[f64; 4]>::u();
        let mut r_6514: f64 = f64::NAN;
        let mut l_6515: f64 = f64::NAN;
        let mut T_6516: [f64; 3] = <[f64; 3]>::u();
        let mut y_2_9463: i64 = 0;
        let mut x_3_9465: i64 = 0;
        let mut i_2_9466: i64 = 0;
        let mut i_3_9467: i64 = 0;
        let mut i_4_9468: i64 = 0;
        let mut i_5_9469: i64 = 0;
        let mut i_6_9470: i64 = 0;
        let mut b_3_9472: Arr<f64> = <Arr<f64>>::u();
        let mut b_4_9473: f64 = f64::NAN;
        let mut q_3_9476: f64 = f64::NAN;
        let mut p_3_9478: i64 = 0;
        let mut s_2_9481: i64 = 0;
        let mut T_3_9493: [f64; 4] = <[f64; 4]>::u();
        let mut a_3_9495: f64 = f64::NAN;
        let mut a_4_9496: f64 = f64::NAN;
        o_6507 = (-171.5664027004991);
        self.g_RDY_6013.set(true);;
        self.f_buildSky_948();
        self.g_HG_5994.set(Ta::<f32>::new(((176 * 100) as f64)));;
        y_6493 = 0;;
        'l1: while (y_6493 < 100) {
            x_6492 = 0;;
            'l2: while (x_6492 < 176) {
                { let t0 = self.g_HG_5994.get(); let t1 = ((y_6493 * 176) + x_6492); let t2 = self.f_land_887((x_6492 - 88), y_6493); t0.set(t1, t2); };
                x_6492 = x_6492 + 1;
            }
            y_6493 = y_6493 + 1;
        }
        i_6495 = 0;;
        'l3: while (i_6495 < self.g_TR_6011.len()) {
            { let t3 = self.g_TR_6011.get(i_6495); let t4 = self.f_hAt_888(self.g_TR_6011.at(i_6495)._0_.get(), self.g_TR_6011.at(i_6495)._1_.get()); t3._4_.set(t4); };
            i_6495 = i_6495 + 1;
        }
        self.g_REG_6014.set(Ta::<u8>::new(8192.0));;
        self.g_D4_6066.set(Ta::<f32>::new(((256 * 128) as f64)));;
        self.g_ALB_6015.set(Ta::<f32>::new(((8192 * 3) as f64)));;
        self.g_SHD_6016.set(Ta::<f32>::new(((8192 * 3) as f64)));;
        self.g_SKY__6017.set(Ta::<f32>::new(8192.0));;
        self.g_DEP_6018.set(Ta::<f32>::new(8192.0));;
        self.g_SNW_6019.set(Ta::<f32>::new(8192.0));;
        self.g_WID_6021.set((Ta::<i8>::new(8192.0)).fill(-1.0, f64::NAN, f64::NAN));;
        self.g_WIW_6022.set(Ta::<f32>::new(8192.0));;
        self.g_WXM_6023.set(Ta::<f32>::new(8192.0));;
        self.g_WYM_6024.set(Ta::<f32>::new(8192.0));;
        self.g_WZM_6025.set(Ta::<f32>::new(8192.0));;
        self.g_LID_6026.set((Ta::<i8>::new(8192.0)).fill(-1.0, f64::NAN, f64::NAN));;
        self.g_LVA_6027.set(Ta::<f32>::new(8192.0));;
        self.g_RVM_6030.set(Ta::<f32>::new(8192.0));;
        self.g_RFW_6028.set(Ta::<f32>::new(8192.0));;
        self.g_RFI_6029.set((Ta::<i8>::new(8192.0)).fill(-1.0, f64::NAN, f64::NAN));;
        i_2_9466 = 0;;
        'l4: while (i_2_9466 < self.g_BX_5996.len()) {
            b_6511 = self.g_BX_5996.get(i_2_9466);;
            b_6511.a_.set(Arr::<f64>::of(vec![1000000000.0, 1000000000.0, -1000000000.0, -1000000000.0]));;
            j_6496 = 0;;
            'l5: while (j_6496 < 8) {
                q_6513 = self.f_prj_880((if ((i32i(j_6496) & i32i(1)) != 0) { b_6511.x1_.get() } else { b_6511.x0_.get() }), (if ((i32i(j_6496) & i32i(2)) != 0) { b_6511.y1_.get() } else { b_6511.y0_.get() }), (if ((i32i(j_6496) & i32i(4)) != 0) { b_6511.z1_.get() } else { b_6511.z0_.get() }));;
                b_6511.a_.r().set(0, m::min(b_6511.a_.r().get(0), (q_6513[0] - 1.0)));;
                b_6511.a_.r().set(2, m::max(b_6511.a_.r().get(2), (q_6513[0] + 1.0)));;
                b_6511.a_.r().set(1, m::min(b_6511.a_.r().get(1), (q_6513[1] - 1.0)));;
                b_6511.a_.r().set(3, m::max(b_6511.a_.r().get(3), (q_6513[1] + 1.0)));;
                j_6496 = j_6496 + 1;
            }
            i_2_9466 = i_2_9466 + 1;
        }
        self.g_CST_6062.set(self.g_BX_5996.clone().filter(|b0_: R<S13>, b1_: i64| -> bool { let mut b_6517: R<S13> = b0_;         return ((b_6517.t_.get() != 5.0) || (b_6517.k_.get() != 0.0));
 }));;
        y_2_9463 = 0;;
        'l6: while (y_2_9463 < 64) {
            x_3_9465 = 0;;
            'l7: while (x_3_9465 < 128) {
                p_6494 = ((y_2_9463 * 128) + x_3_9465);;
                L_6499 = Arr::<R<S13>>::of(vec![]);;
                i_3_9467 = 0;;
                'l8: while (i_3_9467 < self.g_BX_5996.len()) {
                    b_3_9472 = self.g_BX_5996.at(i_3_9467).a_.get();;
                    if ((((((x_3_9465 + 1) as f64) >= b_3_9472.get(0)) && ((x_3_9465 as f64) <= b_3_9472.get(2))) && (((y_2_9463 + 1) as f64) >= b_3_9472.get(1))) && ((y_2_9463 as f64) <= b_3_9472.get(3))) {
                        let _ = L_6499.push(self.g_BX_5996.get(i_3_9467));
                    }
                    i_3_9467 = i_3_9467 + 1;
                }
                n_6509 = 0;;
                s_6497 = 0;;
                'l9: while (s_6497 < 4) {
                    self.g_D4_6066.r().seti((((((y_2_9463 * 2) + (i32i(s_6497) >> (1 & 31))) * 256) + (x_3_9465 * 2)) + (i32i(s_6497) & i32i(1))), 10000);;
                    s_6497 = s_6497 + 1;
                }
                s_2_9481 = 0;;
                'l10: while (s_2_9481 < 4) {
                    'c10: {
                        cx_6502 = (((x_3_9465 as f64) + (if ((i32i(s_2_9481) & i32i(1)) != 0) { 0.75 } else { 0.25 })) - 64.0);;
                        cy_6503 = ((40.5 - (y_2_9463 as f64)) - (if ((i32i(s_2_9481) & i32i(2)) != 0) { 0.75 } else { 0.25 }));;
                        dx_6504 = (cx_6502 / 205.0);;
                        dy_6505 = ((-0.45399049973954675) + ((0.8910065241883679 * cy_6503) / 205.0));;
                        dz_6506 = (0.8910065241883679 + ((0.45399049973954675 * cy_6503) / 205.0));;
                        l_6515 = m::sqrt((((dx_6504 * dx_6504) + (dy_6505 * dy_6505)) + (dz_6506 * dz_6506)));;
                        dx_6504 = (dx_6504 / l_6515);;
                        dy_6505 = (dy_6505 / l_6515);;
                        dz_6506 = (dz_6506 / l_6515);;
                        self.g_gW_6040.set(-1.0);;
                        id_6500 = self.f_trace_896(0.0, 99.60795744400255, (-171.5664027004991), dx_6504, dy_6505, dz_6506, 1000, false, &L_6499);;
                        if (id_6500 == -1.0) {
                            break 'c10;
                        }
                        if ((id_6500 == -2.0) && (self.g_hZ_6007.get() < 0.0)) {
                            break 'c10;
                        }
                        n_6509 = n_6509 + 1;
                        P_6498 = [self.g_hX_6005.get(), self.g_hY_6006.get(), self.g_hZ_6007.get()];;
                        d_6501 = (self.g_hT_6003.get() / l_6515);;
                        self.g_D4_6066.r().set((((((y_2_9463 * 2) + (if ((i32i(s_2_9481) & i32i(2)) != 0) { 1 } else { 0 })) * 256) + (x_3_9465 * 2)) + (i32i(s_2_9481) & i32i(1))), d_6501);;
                        if (id_6500 == -2.0) {
                            self.f_landSurf_899(self.g_hX_6005.get(), self.g_hY_6006.get(), self.g_hZ_6007.get());
                        } else {
                            self.f_boxSurf_900(&self.g_BX_5996.getf(id_6500), self.g_hF_6004.get(), self.g_hX_6005.get(), self.g_hY_6006.get(), self.g_hZ_6007.get());
                        }
                        { let t5 = self.g_ALB_6015.get(); let t6 = (p_6494 * 3); let t7 = t5.get(t6); let t8 = (t7 + self.g_gR_6033.get()); t5.set(t6, t8);  };
                        { let t9 = self.g_ALB_6015.get(); let t10 = ((p_6494 * 3) + 1); let t11 = t9.get(t10); let t12 = (t11 + self.g_gG_6034.get()); t9.set(t10, t12);  };
                        { let t13 = self.g_ALB_6015.get(); let t14 = ((p_6494 * 3) + 2); let t15 = t13.get(t14); let t16 = (t15 + self.g_gB_6035.get()); t13.set(t14, t16);  };
                        { let t17 = self.g_DEP_6018.get(); let t18 = p_6494; let t19 = t17.get(t18); let t20 = (t19 + d_6501); t17.set(t18, t20);  };
                        { let t21 = self.g_SNW_6019.get(); let t22 = p_6494; let t23 = t21.get(t22); let t24 = (t23 + (self.g_gS_6039.get() * (if (self.g_gy_6037.get() > 0.5) { 1.0 } else { 0.3 }))); t21.set(t22, t24);  };
                        if (self.g_gW_6040.get() >= 0.0) {
                            self.g_WID_6021.r().set(p_6494, self.g_gW_6040.get());;
                            { let t25 = self.g_WIW_6022.get(); let t26 = p_6494; let t27 = t25.get(t26); let t28 = (t27 + 0.25); t25.set(t26, t28);  };
                        }
                        if (self.g_gM_6041.get() == 2) {
                            { let t29 = self.g_RVM_6030.get(); let t30 = p_6494; let t31 = t29.get(t30); let t32 = (t31 + 0.25); t29.set(t30, t32);  };
                        }
                        if (self.g_gM_6041.get() == 3) {
                            { let t33 = self.g_RFW_6028.get(); let t34 = p_6494; let t35 = t33.get(t34); let t36 = (t35 + 0.25); t33.set(t34, t36);  };
                        }
                        { let t37 = self.g_WXM_6023.get(); let t38 = p_6494; let t39 = t37.get(t38); let t40 = (t39 + P_6498[0]); t37.set(t38, t40);  };
                        { let t41 = self.g_WYM_6024.get(); let t42 = p_6494; let t43 = t41.get(t42); let t44 = (t43 + P_6498[1]); t41.set(t42, t44);  };
                        { let t45 = self.g_WZM_6025.get(); let t46 = p_6494; let t47 = t45.get(t46); let t48 = (t47 + P_6498[2]); t45.set(t46, t48);  };
                        { let t49 = self.g_SKY__6017.get(); let t50 = p_6494; let t51 = t49.get(t50); let t52 = (t51 + ((0.72 + (0.28 * self.g_gy_6037.get())) - (0.1 * self.g_gz_6038.get()))); t49.set(t50, t52);  };
                        if ((s_2_9481 == 0) || (s_2_9481 == 3)) {
                            i_4_9468 = 0;;
                            'l11: while (i_4_9468 < 3) {
                                T_6516 = self.g_LDIR_6012.get(i_4_9468);;
                                a_6510 = (((self.g_gx_6036.get() * T_6516[0]) + (self.g_gy_6037.get() * T_6516[1])) + (self.g_gz_6038.get() * T_6516[2]));;
                                if (a_6510 > 0.02) {
                                    { let t53 = self.g_SHD_6016.get(); let t54 = ((p_6494 * 3) + i_4_9468); let t55 = t53.get(t54); let t56 = (t55 + ((2.0 * m::min(1.0, ((a_6510 * 1.25) + 0.1))) * (self.f_sunAt_901((P_6498[0] + (self.g_gx_6036.get() * 0.25)), ((P_6498[1] + (self.g_gy_6037.get() * 0.25)) + 0.1), (P_6498[2] + (self.g_gz_6038.get() * 0.25)), T_6516) as f64))); t53.set(t54, t56);  };
                                }
                                i_4_9468 = i_4_9468 + 1;
                            }
                        }
                        if (s_2_9481 == 0) {
                            i_5_9469 = 0;;
                            'l12: while (i_5_9469 < self.g_LAMPS_6032.len()) {
                                T_3_9493 = self.g_LAMPS_6032.get(i_5_9469);;
                                a_3_9495 = (T_3_9493[0] - P_6498[0]);;
                                b_4_9473 = (T_3_9493[1] - P_6498[1]);;
                                e_6512 = (T_3_9493[2] - P_6498[2]);;
                                r_6514 = m::sqrt((((a_3_9495 * a_3_9495) + (b_4_9473 * b_4_9473)) + (e_6512 * e_6512)));;
                                q_3_9476 = (1.0 - (r_6514 / T_3_9493[3]));;
                                if (q_3_9476 > 0.0) {
                                    a_4_9496 = (((q_3_9476 * q_3_9476) * (0.35 + (0.65 * m::max(0.0, ((((a_3_9495 * self.g_gx_6036.get()) + (b_4_9473 * self.g_gy_6037.get())) + (e_6512 * self.g_gz_6038.get())) / r_6514))))) * 1.5);;
                                    if (a_4_9496 > self.g_LVA_6027.r().get(p_6494)) {
                                        self.g_LVA_6027.r().set(p_6494, a_4_9496);;
                                        self.g_LID_6026.r().seti(p_6494, i_5_9469);;
                                    }
                                }
                                i_5_9469 = i_5_9469 + 1;
                            }
                        }
                    }
                    s_2_9481 = s_2_9481 + 1;
                }
                if (n_6509 >= 2) {
                    self.g_REG_6014.r().seti(p_6494, 1);;
                    i_6_9470 = 0;;
                    'l13: while (i_6_9470 < 3) {
                        { let t57 = self.g_ALB_6015.get(); let t58 = ((p_6494 * 3) + i_6_9470); let t59 = t57.get(t58); let t60 = (t59 / (n_6509 as f64)); t57.set(t58, t60);  };
                        { let t61 = self.g_SHD_6016.get(); let t62 = ((p_6494 * 3) + i_6_9470); let t63 = t61.get(t62); let t64 = (t63 / (n_6509 as f64)); t61.set(t62, t64);  };
                        i_6_9470 = i_6_9470 + 1;
                    }
                    { let t65 = self.g_DEP_6018.get(); let t66 = p_6494; let t67 = t65.get(t66); let t68 = (t67 / (n_6509 as f64)); t65.set(t66, t68);  };
                    { let t69 = self.g_SNW_6019.get(); let t70 = p_6494; let t71 = t69.get(t70); let t72 = (t71 / (n_6509 as f64)); t69.set(t70, t72);  };
                    { let t73 = self.g_WXM_6023.get(); let t74 = p_6494; let t75 = t73.get(t74); let t76 = (t75 / (n_6509 as f64)); t73.set(t74, t76);  };
                    { let t77 = self.g_WYM_6024.get(); let t78 = p_6494; let t79 = t77.get(t78); let t80 = (t79 / (n_6509 as f64)); t77.set(t78, t80);  };
                    { let t81 = self.g_WZM_6025.get(); let t82 = p_6494; let t83 = t81.get(t82); let t84 = (t83 / (n_6509 as f64)); t81.set(t82, t84);  };
                    { let t85 = self.g_SKY__6017.get(); let t86 = p_6494; let t87 = t85.get(t86); let t88 = (t87 / (n_6509 as f64)); t85.set(t86, t88);  };
                } else {
                    self.g_DEP_6018.r().seti(p_6494, 10000);;
                    self.g_WID_6021.r().seti(p_6494, (-1));;
                }
                x_3_9465 = x_3_9465 + 1;
            }
            y_2_9463 = y_2_9463 + 1;
        }
        self.f_buildMore_963();
        self.g_FOGM_6243.set(Ta::<f32>::new(8192.0));;
        p_3_9478 = 0;;
        'l14: while (p_3_9478 < 8192) {
            if (self.g_REG_6014.r().geti(p_3_9478) == 1) {
                { let t89 = self.g_FOGM_6243.get(); let t90 = p_3_9478; let t91 = self.f_fogAt_966(self.g_WXM_6023.r().get(p_3_9478), self.g_WYM_6024.r().get(p_3_9478), self.g_WZM_6025.r().get(p_3_9478)); t89.set(t90, t91); };
            }
            p_3_9478 = p_3_9478 + 1;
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

    fn f_make_595(&self, c_3777: &R<S19>) -> R<S20> {
        let mut f_3778: R<S20> = <R<S20>>::u();
        f_3778 = R::new(S20 { t_: Cell::new((-(1e-9))), on_: Cell::new(0.0), flash_: Cell::new(1e-9), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), kind_: Cell::new(-1.0), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), nb_: Cell::new(0.0), tb_: Cell::new(2.6), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), m_: JC::new(<R<S21>>::u()), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), row_: Cell::new(0.0), fresh_: Cell::new(1.0), sl_: Cell::new(1e-9), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), X_: Cell::new(1e-9), bs_: Cell::new(0.0), last_: Cell::new(0.5), px_: Cell::new(64.01), py_: Cell::new(12.01), fx_: Cell::new(64.01), pn_: Cell::new(0.0), bx_: Cell::new(64.0), fy_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), by_: Cell::new(30.0), pt_: Cell::new(0.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), c_: JC::new(Ta::<f64>::new(33.0)), q_: Cell::new([0.0, 0.0, 0.0]) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(140)) { 1.0 } else { (if (c_3777.size_.get() == Sym(138)) { 0.66 } else { (if (c_3777.size_.get() == Sym(141)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_hsh_622_1(&self, n_4184: i64) -> f64 {
        let mut n_2_8624: f64 = f64::NAN;
        n_2_8624 = (m::sin((((n_4184 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8624 - (i64f(m::floor(n_2_8624)) as f64));
    }

    fn f_lampOn_935(&self, l_6756: f64, i_6757: i64) -> i64 {
        return (if (l_6756 > (0.12 + (0.62 * self.f_hsh_622_0((((i_6757 as f64) * 2.7) + 1.0))))) { 1 } else { 0 });
    }

    fn f_mk_934(&self, now_6752: i64, ph_6753: i64) -> R<S6> {
        let mut i_6754: i64 = 0;
        let mut S_6755: R<S6> = <R<S6>>::u();
        let mut i_2_9588: i64 = 0;
        let mut i_3_9589: i64 = 0;
        let mut i_4_9590: i64 = 0;
        let mut i_5_9591: i64 = 0;
        let mut i_6_9592: i64 = 0;
        let mut i_7_9593: i64 = 0;
        let mut i_8_9594: i64 = 0;
        S_6755 = R::new(S6 { w_: JC::new(Ta::<f64>::new(12.0)), h_: JC::new(Ta::<f64>::new(3.0)), t_: Cell::new(1.1e-7), last_: Cell::new((now_6752 as f64)), q_: Cell::new((188.0 + 1.1e-7)), sp_: Cell::new((self.g_SPD_6176.get(now_6752) + 1.1e-7)), hold_: Cell::new(1.1e-7), lap_: Cell::new(0.0), gt_: Cell::new(1.1e-7), tt_: Cell::new((14.0 + 1.1e-7)), ta_: Cell::new(1.1e-7), tx_: Cell::new(1.1e-7), cr_: Cell::new(1.1e-7), sn_: Cell::new(1.1e-7), sl_: Cell::new(1.1e-7), hh_: Cell::new(1.1e-7), wi_: Cell::new((self.g_WND_6178.get(now_6752) + 1.1e-7)), wp_: Cell::new(1.1e-7), wl_: Cell::new(1.1e-7), gu_: Cell::new(1.1e-7), fl_: Cell::new(1.1e-7), ft_: Cell::new((4.0 + 1.1e-7)), fq_: Cell::new(1.1e-7), fn__: Cell::new(0.0), fx_: Cell::new(78.0), wh_: Cell::new(1.1e-7), slp_: Cell::new(1.1e-7), run_: Cell::new(1.1e-7), pu_: JC::new(Arr::<R<S15>>::of(vec![])), pa_: Cell::new(1.1e-7), le_: JC::new(Arr::<R<S16>>::of(vec![])), ba_: JC::new(Arr::<R<S17>>::of(vec![])), fk_: JC::new(Arr::<R<S18>>::of(vec![])), win_: JC::new(Ta::<f64>::new(32.0)), lamp_: JC::new(Ta::<f64>::new(8.0)), sm_: Cell::new(1.1e-7), sf_: JC::new(self.f_make_595(&R::new(S19 { id_: Cell::new(Sym(137)), x0_: Cell::new(2.0), x1_: Cell::new(100.0), y0_: Cell::new(0.0), y1_: Cell::new(16.0), top_: Cell::new(0.0), base_: Cell::new(9.0), ground_: Cell::new(14.0), light_: Cell::new(f64::NAN), from_: Cell::new(f64::NAN), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(139)), free_: Cell::new(<[f64; 2]>::u()), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(138)) }))), kit_: JC::new(Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![1.0, 1.0, 1.0, 1.0]), Arr::<f64>::of(vec![1.0, 1.0, 1.0, 1.0, 1.0])])), ap_: Cell::new(f64::NAN), pk_: Cell::new(f64::NAN), fy_: Cell::new(f64::NAN), go_: Cell::new(false), cu_: Cell::new(f64::NAN) });
        S_6755.w_.r().seti(now_6752, 1);;
        S_6755.h_.r().seti(ph_6753, 1);;
        i_6754 = 0;;
        'l1: while (i_6754 < 34) {
            let _ = S_6755.pu_.r().push(R::new(S15 { x_: Cell::new(1.1e-7), y_: Cell::new(1.1e-7), z_: Cell::new(1.1e-7), a_: Cell::new((9.0 + 1.1e-7)), r_: Cell::new(1.1e-7), n_: Cell::new(((i_6754 * 13) as f64)) }));
            i_6754 = i_6754 + 1;
        }
        i_2_9588 = 0;;
        'l2: while (i_2_9588 < 9) {
            let _ = S_6755.le_.r().push(R::new(S16 { x_: Cell::new(1.1e-7), y_: Cell::new(1.1e-7), z_: Cell::new(1.1e-7), a_: Cell::new(((-1.0 - ((i_2_9588 as f64) * 0.9)) + 1.1e-7)), st_: Cell::new(0.0), n_: Cell::new((((i_2_9588 * 11) + 1) as f64)), k_: Cell::new((i_2_9588 as f64)), vx_: Cell::new(1.1e-7), vy_: Cell::new(1.1e-7), r_: Cell::new(1.1e-7), g_: Cell::new(f64::NAN) }));
            i_2_9588 = i_2_9588 + 1;
        }
        i_3_9589 = 0;;
        'l3: while (i_3_9589 < 16) {
            let _ = S_6755.ba_.r().push(R::new(S17 { x_: Cell::new(1.1e-7), y_: Cell::new(1.1e-7), z_: Cell::new(1.1e-7), vx_: Cell::new(1.1e-7), vy_: Cell::new(1.1e-7), vz_: Cell::new(1.1e-7), a_: Cell::new((((-0.1) - ((i_3_9589 as f64) * 0.33)) + 1.1e-7)), st_: Cell::new(0.0), n_: Cell::new(((i_3_9589 * 7) as f64)) }));
            i_3_9589 = i_3_9589 + 1;
        }
        i_4_9590 = 0;;
        'l4: while (i_4_9590 < 46) {
            let _ = S_6755.fk_.get().push({ let t0: f64 = ((self.f_hsh_622_1(i_4_9590) * 170.0) - 85.0); let t1: f64 = (self.f_hsh_622_0(((i_4_9590 as f64) + 0.3)) * 44.0); let t2: f64 = (self.f_hsh_622_0(((i_4_9590 as f64) + 0.7)) * 80.0); let t3: f64 = (3.0 + (3.0 * self.f_hsh_622_0(((i_4_9590 as f64) * 3.1)))); let t4: f64 = ((i_4_9590 * 3) as f64); R::new(S18 { x_: Cell::new(t0), y_: Cell::new(t1), z_: Cell::new(t2), v_: Cell::new(t3), n_: Cell::new(t4) }) });
            i_4_9590 = i_4_9590 + 1;
        }
        if (now_6752 == 10) {
            S_6755.q_.set((238.0 + 1.1e-7));;
            S_6755.sp_.set(1.1e-7);;
            S_6755.hold_.set((3.0 + 1.1e-7));;
            S_6755.tt_.set((8.0 + 1.1e-7));;
        }
        if (now_6752 == 9) {
            S_6755.sn_.set(1.0);;
        }
        if (now_6752 == 8) {
            S_6755.sl_.set(1.0);;
        }
        if (now_6752 == 7) {
            S_6755.hh_.set(0.7);;
        }
        if (now_6752 == 4) {
            S_6755.sm_.set(1.0);;
        }
        if (now_6752 == 6) {
            S_6755.wl_.set(1.0);;
        }
        i_5_9591 = 0;;
        'l5: while (i_5_9591 < 4) {
            S_6755.kit_.r().at(0).set(i_5_9591, self.g_KIT_6180.at(now_6752).at(0).get(i_5_9591));;
            i_5_9591 = i_5_9591 + 1;
        }
        i_6_9592 = 0;;
        'l6: while (i_6_9592 < 5) {
            S_6755.kit_.r().at(1).set(i_6_9592, self.g_KIT_6180.at(now_6752).at(1).get(i_6_9592));;
            i_6_9592 = i_6_9592 + 1;
        }
        if (!tr(self.g_WORK_6181.get(now_6752)) || (now_6752 == 10)) {
            S_6755.cr_.set(1.1e-7);;
        }
        if !tr(self.g_WORK_6181.get(now_6752)) {
            S_6755.tt_.set(1.1e-7);;
            S_6755.cr_.set(1.1e-7);;
        }
        i_7_9593 = 0;;
        'l7: while (i_7_9593 < 32) {
            { let t5 = S_6755.win_.get(); let t6 = i_7_9593; let t7 = self.f_lampOn_935(self.g_LMP_6175.at(ph_6753).get(now_6752), i_7_9593); t5.seti(t6, t7); };
            i_7_9593 = i_7_9593 + 1;
        }
        i_8_9594 = 0;;
        'l8: while (i_8_9594 < 8) {
            { let t8 = S_6755.lamp_.get(); let t9 = i_8_9594; let t10 = self.f_lampOn_935(self.g_LMP_6175.at(ph_6753).get(now_6752), (i_8_9594 + 40)); t8.seti(t9, t10); };
            i_8_9594 = i_8_9594 + 1;
        }
        return S_6755.clone();
    }

    fn f_tow_877_0(&self, v_6296: f64, g_6297: i64, r_6298: f64) -> f64 {
        return (if (v_6296 < (g_6297 as f64)) { m::min((g_6297 as f64), (v_6296 + r_6298)) } else { m::max((g_6297 as f64), (v_6296 - r_6298)) });
    }

    fn f_tow_877_1(&self, v_6296: f64, g_6297: f64, r_6298: f64) -> f64 {
        return (if (v_6296 < g_6297) { m::min(g_6297, (v_6296 + r_6298)) } else { m::max(g_6297, (v_6296 - r_6298)) });
    }

    fn f_near_937(&self, s_6770: f64) -> bool {
        let mut s_6770 = s_6770;
        s_6770 = (s_6770 - ((i64f(m::floor((s_6770 / 367.5))) as f64) * 367.5));;
        return (((s_6770 > 34.0) && (s_6770 < 116.0)) && !(((s_6770 < (238.0 + 1.5)) && (s_6770 > ((238 - 3) as f64))) && (0 != 0)));
    }

    fn f_cloudAt_938(&self, S_6771: &R<S6>, x_6772: f64, z_6773: f64) -> f64 {
        let mut a_6774: f64 = f64::NAN;
        let mut a_2_9604: f64 = f64::NAN;
        let mut a_3_9605: f64 = f64::NAN;
        a_6774 = (((x_6772 * 0.9) + (z_6773 * 0.55)) - (S_6771.t_.get() * 7.5));
        a_2_9604 = (a_6774 / 118.0);;
        a_3_9605 = ((a_2_9604 - (i64f(m::floor(a_2_9604)) as f64)) * 118.0);;
        return (if (a_3_9605 < 59.0) { (self.f_sm_875(((a_3_9605 - 0.0) / 9.0)) * self.f_sm_875(((59.0 - a_3_9605) / 9.0))) } else { 0.0 });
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
        let mut i_2_8445: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8445 = (K_3783 - 1);;
        'l2: while (i_2_8445 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8445) * ((i_2_8445 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8445);;
            o_3795.set(i_2_8445, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8445 = i_2_8445 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(142) } };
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
        let mut j_2_8429: i64 = 0;
        let mut f_2_8430: f64 = f64::NAN;
        let mut g_2_8431: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8430 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8431 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8429 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8430)) + (l_g_NZ_3703.get((a_3745 + j_2_8429)) * f_2_8430)) * (1.0 - g_2_8431)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8430)) + (l_g_NZ_3703.get((b_3746 + j_2_8429)) * f_2_8430)) * g_2_8431));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S20>) {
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
        let mut m_3824: R<S21> = <R<S21>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8448: i64 = 0;
        let mut y_3_8449: i64 = 0;
        let mut y_4_8450: i64 = 0;
        let mut y_5_8451: i64 = 0;
        let mut y_6_8452: i64 = 0;
        let mut x_3_8454: i64 = 0;
        let mut x_4_8455: i64 = 0;
        let mut x_5_8456: i64 = 0;
        let mut d_3_8458: f64 = f64::NAN;
        let mut c_3_8460: i64 = 0;
        let mut c_4_8461: i64 = 0;
        let mut c_5_8462: i64 = 0;
        let mut b_3_8464: f64 = f64::NAN;
        let mut a_3_8466: f64 = f64::NAN;
        let mut a_4_8467: f64 = f64::NAN;
        let mut i_3_8469: i64 = 0;
        let mut i_4_8470: i64 = 0;
        let mut i_5_8471: i64 = 0;
        let mut p_3_8473: i64 = 0;
        let mut p_4_8474: f64 = f64::NAN;
        let mut j_3_8476: i64 = 0;
        let mut j_4_8477: i64 = 0;
        let mut q_3_8479: i64 = 0;
        let mut q_4_8480: f64 = f64::NAN;
        let mut g_3_8482: i64 = 0;
        let mut g_4_8483: f64 = f64::NAN;
        let mut g_5_8484: f64 = f64::NAN;
        let mut g_6_8485: f64 = f64::NAN;
        let mut g_7_8486: f64 = f64::NAN;
        let mut g_8_8487: f64 = f64::NAN;
        let mut e_3_8489: f64 = f64::NAN;
        let mut e_4_8490: R<S22> = <R<S22>>::u();
        let mut hi_3_8493: f64 = f64::NAN;
        let mut lo_3_8495: f64 = f64::NAN;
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
                g_3_8482 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8482, (a_3813 / d_3816));;
                    H_3822.set(g_3_8482, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8482, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8489 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8489 > 1.01) {
            i_3_8469 = 0;;
            'l5: while (i_3_8469 < A_3821.len()) {
                { let t0 = i_3_8469; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8469) - 0.45) * e_3_8489)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8469; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8469) - 0.4) * e_3_8489)), 0, 1); U_3823.set(t2, t3); };
                i_3_8469 = i_3_8469 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S21 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S22>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8454 = 0;;
        'l6: while (x_3_8454 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8454; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8454; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8448 = 0;;
            'l7: while (y_2_8448 < h_3806) {
                if (A_3821.get(((((y_2_8448 + 1) * s_3807) + x_3_8454) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8454) < 0) {
                        m_3824.ty_.r().seti(x_3_8454, y_2_8448);;
                    }
                    m_3824.by_.r().seti(x_3_8454, y_2_8448);;
                }
                y_2_8448 = y_2_8448 + 1;
            }
            x_3_8454 = x_3_8454 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S22>>::of(vec![]));;
        i_4_8470 = 0;;
        'l8: while (i_4_8470 < 2) {
            c_3_8460 = 0;; y_3_8449 = 1;;
            'l9: while (y_3_8449 <= h_3806) {
                if (A_3821.get(((y_3_8449 * s_3807) + (if (i_4_8470 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8460 = c_3_8460 + 1;
                }
                y_3_8449 = y_3_8449 + 1;
            }
            q_3_8479 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8470; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8460 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8460 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8490 = R::new(S22 { p_: JC::new(Ta::<i32>::new(((q_3_8479 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8479 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8479 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8479 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8490.clone());
            d_3_8458 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8470 * 40) as f64));;
            x_4_8455 = 0;;
            'l10: while (x_4_8455 < q_3_8479) {
                u_3802 = (((x_4_8455 as f64) + 0.5) / (q_3_8479 as f64));;
                j_3_8476 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8455 as f64) * 1.35)))));;
                if (i_4_8470 != 0) {
                    j_3_8476 = ((w_3805 - 1) - j_3_8476);;
                }
                g_4_8483 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8466 = self.f_cl_590_1((m::pow(g_4_8483, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8455 as f64) * 0.17) / sx_3803) + d_3_8458), 3.0) * 2.0) + self.f_nz_591(((((x_4_8455 as f64) * 0.45) / sx_3803) + d_3_8458), 9.0))))), 0.05, 1);;
                a_4_8467 = (1.0 - ((1.0 - a_3_8466) * m::min(1.0, ((x_4_8455 as f64) / 3.0))));;
                b_3_8464 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8455 as f64) * 0.09) / sx_3803) + d_3_8458), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8450 = (h_3806 - 1);;
                'l11: while (y_4_8450 >= 0) {
                    if (A_3821.get(((((y_4_8450 + 1) * s_3807) + j_3_8476) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8450 as f64);;
                        }
                        lo_3826 = (y_4_8450 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8450 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8450 = y_4_8450 - 1;
                }
                if ((x_4_8455 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8455 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8490.m_.r().set(x_4_8455, (0.85 * m::min(1.0, (((x_4_8455 + 1) as f64) / 4.0))));;
                y_5_8451 = 0;;
                'l12: while (y_5_8451 < h_3806) {
                    'c12: {
                        g_5_8484 = (b_3_8464 + ((((y_5_8451 as f64) + 0.5) - b_3_8464) / (if ((y_5_8451 as f64) < b_3_8464) { a_4_8467 } else { (0.2 + (0.8 * a_4_8467)) })));;
                        p_3_8473 = i64f(m::floor(g_5_8484));;
                        if (((p_3_8473 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8473 > (-5))) {
                            p_3_8473 = 0;;
                        }
                        c_4_8461 = ((y_5_8451 * q_3_8479) + x_4_8455);;
                        if ((p_3_8473 < 0) || (p_3_8473 >= h_3806)) {
                            e_4_8490.k_.r().seti(c_4_8461, 0);;
                            break 'c12;
                        }
                        e_4_8490.p_.r().seti(c_4_8461, ((p_3_8473 * w_3805) + j_3_8476));;
                        g_6_8485 = ((0.5 + (self.f_nz_591((((((x_4_8455 as f64) * 0.1) / sx_3803) + ((y_5_8451 as f64) * 0.05)) + d_3_8458), ((((y_5_8451 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8455 as f64) * 0.31) / sx_3803) + d_3_8458), ((((y_5_8451 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8490.k_.get(); let t15 = c_4_8461; let t16 = self.f_cl_590_0((((g_6_8485 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8473 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8490.k_.get(); let t18 = c_4_8461; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8455 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8486 = self.f_cl_590_0((((p_3_8473 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8490.v_.get(); let t22 = c_4_8461; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8486)) + (0.4 * self.f_nz_591(((((x_4_8455 as f64) * 0.13) / sx_3803) + d_3_8458), ((((y_5_8451 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8470 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8451 = y_5_8451 + 1;
                }
                x_4_8455 = x_4_8455 + 1;
            }
            i_4_8470 = i_4_8470 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8471 = 0;;
        'l13: while (i_5_8471 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8471)) {
                y_6_8452 = 0;;
                'l14: while (y_6_8452 < h_3806) {
                    'c14: {
                        x_5_8456 = 0;;
                        'l15: while ((x_5_8456 < w_3805) && (A_3821.get((((y_6_8452 + 1) * s_3807) + (if (i_5_8471 != 0) { (w_3805 - x_5_8456) } else { (x_5_8456 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8452 * w_3805) + (if (i_5_8471 != 0) { ((w_3805 - 1) - x_5_8456) } else { x_5_8456 })), 1);;
                            x_5_8456 = x_5_8456 + 1;
                        }
                        if (x_5_8456 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8477 = 0;;
                        'l16: while ((j_4_8477 < 26) && ((x_5_8456 + j_4_8477) < w_3805)) {
                            c_5_8462 = (if (i_5_8471 != 0) { (((w_3805 - 1) - x_5_8456) - j_4_8477) } else { (x_5_8456 + j_4_8477) });;
                            g_8_8487 = ((0.45 + (self.f_nz_591(((((c_5_8462 as f64) * 0.09) / sx_3803) + ((i_5_8471 * 40) as f64)), ((((y_6_8452 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8462 as f64) * 0.3) / sx_3803), ((((y_6_8452 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8452 * w_3805) + c_5_8462); let t26 = m::max(m_3824.F_.r().get(((y_6_8452 * w_3805) + c_5_8462)), (1.0 - self.f_cl_590_0((((j_4_8477 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8487, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8452 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8462 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8452 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8477 = j_4_8477 + 1;
                        }
                    }
                    y_6_8452 = y_6_8452 + 1;
                }
            }
            i_5_8471 = i_5_8471 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8474 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8480 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8474) + (((v3_3801 - 0.5) * q_4_8480) * 0.4)));;
        lo_3_8495 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8493 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8495 = { let a_ = f_3796.rest_.get(); hi_3_8493 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8495, hi_3_8493))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S20>, w_3831: f64, t_3832: f64) -> R<S20> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S21> = <R<S21>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8496: f64 = f64::NAN;
        let mut p_2_8497: i64 = 0;
        let mut p_3_8498: f64 = f64::NAN;
        let mut p_4_8499: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8500: i64 = 0;
        let mut a_3_8501: f64 = f64::NAN;
        let mut u_2_8502: f64 = f64::NAN;
        let mut u_3_8503: f64 = f64::NAN;
        let mut u_4_8504: f64 = f64::NAN;
        let mut i_3_8506: i64 = 0;
        let mut k_3_8508: f64 = f64::NAN;
        let mut k_4_8509: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8496 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8496 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8496) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8496);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8496);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8496 < 0.004)) {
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
        if ((w_2_8496 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8496 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8500 = 0;;
            'l1: while (a_2_8500 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8500 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8497 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8497 > 0) && ((p_2_8497 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8497) - m_3838.ty_.r().geti(p_2_8497)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8500 = a_2_8500 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8498 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8498) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8498) as f64)) + (((m_3838.by_.r().getif(p_3_8498) - m_3838.ty_.r().getif(p_3_8498)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8501 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8499 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8499 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8506 = 0;;
            'l2: while (i_3_8506 < p_4_8499.len()) {
                'c2: {
                    u_2_8502 = (f_3830.ub_.get() - p_4_8499.at(i_3_8506)[0]);;
                    if (u_2_8502 < 0.0) {
                        break 'c2;
                    }
                    u_3_8503 = ((if (u_2_8502 < 0.07) { (u_2_8502 / 0.07) } else { m::exp(((-(u_2_8502 - 0.07)) * 4.2)) }) * p_4_8499.at(i_3_8506)[1]);;
                    if (u_3_8503 >= a_3_8501) {
                        a_3_8501 = u_3_8503;;
                        {  let t16 = ((if (((i_3_8506 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8506) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8506 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8506 = i_3_8506 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8504 = ((f_3830.ub_.get() - p_4_8499.at(1)[0]) - 0.03);;
                k_3_8508 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8504 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8504 < k_3_8508) { 1.0 } else { m::exp(((-(u_4_8504 - k_3_8508)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8509 = (self.f_cl_590_0(((w_2_8496 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8501 < 0.02) { 1e-9 } else { (a_3_8501 * k_4_8509) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8509)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_rail_883_1(&self, s_6334: f64) {
        let l_g_RL_5978 = self.g_RL_5978.sl();
        let mut i_6335: i64 = 0;
        let mut f_6336: f64 = f64::NAN;
        let mut j_6337: i64 = 0;
        let mut s_2_9389: f64 = f64::NAN;
        let mut s_3_9390: f64 = f64::NAN;
        s_2_9389 = (s_6334 / 367.5);;
        s_3_9390 = ((s_2_9389 - (i64f(m::floor(s_2_9389)) as f64)) * 735.0);;
        i_6335 = i64f(m::floor(s_3_9390));
        f_6336 = (s_3_9390 - (i_6335 as f64));
        if (i_6335 >= 735) {
            i_6335 = 0;;
        }
        j_6337 = (if ((i_6335 + 1) >= 735) { 0 } else { (i_6335 + 1) });;
        i_6335 = (i_6335 * 3);;
        j_6337 = (j_6337 * 3);;
        self.g_RPX_5984.set((l_g_RL_5978.get(i_6335) + ((l_g_RL_5978.get(j_6337) - l_g_RL_5978.get(i_6335)) * f_6336)));;
        self.g_RPY_5985.set((l_g_RL_5978.get((i_6335 + 1)) + ((l_g_RL_5978.get((j_6337 + 1)) - l_g_RL_5978.get((i_6335 + 1))) * f_6336)));;
        self.g_RPZ_5986.set((l_g_RL_5978.get((i_6335 + 2)) + ((l_g_RL_5978.get((j_6337 + 2)) - l_g_RL_5978.get((i_6335 + 2))) * f_6336)));;
    }

    fn f_obj_904_0(&self, x_6518: f64, y_6519: f64, z_6520: f64, ux_6521: f64, uz_6522: f64, sl_6523: f64) {
        self.g_Opx_6076.set(x_6518);;
        self.g_Opy_6077.set(y_6519);;
        self.g_Opz_6078.set(z_6520);;
        self.g_Oux_6079.set(ux_6521);;
        self.g_Ouz_6080.set(uz_6522);;
        self.g_Osl_6081.set(sl_6523);;
    }

    fn f_carAt_930(&self, s_6726: f64, ax_6727: f64) {
        let mut x_6728: f64 = f64::NAN;
        let mut y_6729: f64 = f64::NAN;
        let mut z_6730: f64 = f64::NAN;
        let mut d_6731: f64 = f64::NAN;
        self.f_rail_883_1((s_6726 + ax_6727));
        x_6728 = self.g_RPX_5984.get();
        y_6729 = self.g_RPY_5985.get();
        z_6730 = self.g_RPZ_5986.get();
        self.f_rail_883_1((s_6726 - ax_6727));
        d_6731 = (m::sqrt((((x_6728 - self.g_RPX_5984.get()) * (x_6728 - self.g_RPX_5984.get())) + ((z_6730 - self.g_RPZ_5986.get()) * (z_6730 - self.g_RPZ_5986.get())))) + 1.1e-7);;
        self.f_obj_904_0(((x_6728 + self.g_RPX_5984.get()) / 2.0), ((y_6729 + self.g_RPY_5985.get()) / 2.0), ((z_6730 + self.g_RPZ_5986.get()) / 2.0), ((x_6728 - self.g_RPX_5984.get()) / d_6731), ((z_6730 - self.g_RPZ_5986.get()) / d_6731), ((y_6729 - self.g_RPY_5985.get()) / d_6731));
    }

    fn f_gone_931(&self) -> bool {
        return ((((self.g_Opx_6076.get() < -84.0) || (self.g_Opz_6078.get() > 66.0)) || (((self.g_Opz_6078.get() > 44.0) && (self.g_Opx_6076.get() > 31.0)) && (self.g_Opy_6077.get() > 5.0))) || ((self.g_Opx_6076.get() > 47.0) && (self.g_Opz_6078.get() > 47.0)));
    }

    fn f_puffs_939(&self, S_6775: &R<S6>, now_6776: i64, dt_6777: f64) {
        let mut i_6778: i64 = 0;
        let mut z_6779: R<S15> = <R<S15>>::u();
        let mut k_6780: i64 = 0;
        let mut s_6781: f64 = f64::NAN;
        let mut z_3_9609: R<S15> = <R<S15>>::u();
        let mut i_3_9611: i64 = 0;
        {  let t0 = S_6775.pa_.get(); let t1 = (t0 - (dt_6777 * (if (S_6775.sp_.get() > 0.5) { 1.0 } else { 0.5 }))); S_6775.pa_.set(t1);  };
        if (S_6775.pa_.get() <= 0.0) {
            S_6775.pa_.set(0.27);;
            S_6775.pk_.set(({ let t2 = S_6775.pk_.get(); if tr(t2) { t2 } else { 0.0 } } + 1.0));;
            k_6780 = (i32f(S_6775.pk_.get()) & i32i(1));;
            s_6781 = (S_6775.q_.get() + ((if (k_6780 != 0) { 248 } else { 0 }) as f64));;
            self.f_carAt_930(((s_6781 - 12.0) - ((if (k_6780 != 0) { (-5) } else { 0 }) as f64)), 3.0);
            if !self.f_gone_931() {
                z_6779 = <R<S15>>::u();;
                i_6778 = 0;;
                'l1: while (i_6778 < S_6775.pu_.r().len()) {
                    if (S_6775.pu_.r().at(i_6778).a_.get() > 3.6) {
                        z_6779 = S_6775.pu_.r().get(i_6778);;
                        break 'l1;
                    }
                    i_6778 = i_6778 + 1;
                }
                if z_6779.clone().some() {
                    self.g_a__6190.set((if (k_6780 != 0) { 5.0 } else { 10.2 }));;
                    z_6779.x_.set((self.g_Opx_6076.get() + (self.g_Oux_6079.get() * self.g_a__6190.get())));;
                    z_6779.z_.set((self.g_Opz_6078.get() + (self.g_Ouz_6080.get() * self.g_a__6190.get())));;
                    z_6779.y_.set((self.g_Opy_6077.get() + (if (k_6780 != 0) { 8.8 } else { 10.0 })));;
                    z_6779.a_.set(1.1e-7);;
                    z_6779.r_.set((1.1 + 1.1e-7));;
                }
            }
        }
        i_3_9611 = 0;;
        'l2: while (i_3_9611 < S_6775.pu_.r().len()) {
            'c2: {
                z_3_9609 = S_6775.pu_.r().get(i_3_9611);;
                if (z_3_9609.a_.get() > 3.6) {
                    break 'c2;
                }
                {  let t3 = z_3_9609.a_.get(); let t4 = (t3 + dt_6777); z_3_9609.a_.set(t4);  };
                {  let t5 = z_3_9609.y_.get(); let t6 = (t5 + ((dt_6777 * (5.0 - (z_3_9609.a_.get() * 0.9))) * (1.0 - (0.45 * m::min(1.0, S_6775.wi_.get()))))); z_3_9609.y_.set(t6);  };
                {  let t7 = z_3_9609.x_.get(); let t8 = (t7 + ((((dt_6777 * S_6775.gu_.get()) * 20.0) * m::min(1.0, (z_3_9609.a_.get() * 1.2))) + ((dt_6777 * m::sin((z_3_9609.n_.get() + (z_3_9609.a_.get() * 2.0)))) * 0.6))); z_3_9609.x_.set(t8);  };
                z_3_9609.r_.set((1.0 + (z_3_9609.a_.get() * 0.85)));;
            }
            i_3_9611 = i_3_9611 + 1;
        }
    }

    fn f_topAt_941(&self, x_6791: f64, z_6792: f64) -> f64 {
        return m::max(m::max(m::max(0.0, self.f_hAt_888(x_6791, z_6792)), ((if (((z_6792 > 45.0) && (z_6792 < 55.0)) && (x_6791 < 8.0)) { 15 } else { 0 }) as f64)), ((if ((((x_6791 > -60.0) && (x_6791 < -20.0)) && (z_6792 > 12.0)) && (z_6792 < 42.0)) { 10 } else { 0 }) as f64));
    }

    fn f_leaves_940(&self, S_6782: &R<S6>, now_6783: i64, dt_6784: f64) {
        let mut i_6785: i64 = 0;
        let mut z_6786: R<S16> = <R<S16>>::u();
        let mut on_6788: bool = false;
        let mut h_6790: f64 = f64::NAN;
        on_6788 = ((now_6783 == 2) || (now_6783 == 11));
        i_6785 = 0;;
        'l1: while (i_6785 < S_6782.le_.r().len()) {
            'c1: {
                z_6786 = S_6782.le_.r().get(i_6785);;
                if (z_6786.st_.get() == 0.0) {
                    if (!on_6788 && (z_6786.a_.get() > (-0.1))) {
                        z_6786.a_.set(((-0.1) - ((i_6785 as f64) * 0.8)));;
                    } else {
                        {  let t0 = z_6786.a_.get(); let t1 = (t0 + dt_6784); z_6786.a_.set(t1);  };
                    }
                    if ((!on_6788 || (z_6786.a_.get() < 0.0)) || ((now_6783 == 2) && (i_6785 > 5))) {
                        break 'c1;
                    }
                    z_6786.st_.set(1.0);;
                    z_6786.a_.set(1.1e-7);;
                    {  let t2 = (6.0 + (14.0 * self.f_hsh_622_0(z_6786.n_.get()))); z_6786.x_.set(t2); };
                    z_6786.z_.set(84.0);;
                    {  let t3 = (34.0 + (8.0 * self.f_hsh_622_0((z_6786.n_.get() + S_6782.t_.get())))); z_6786.y_.set(t3); };
                    {  let t4 = ((self.f_hsh_622_0(((z_6786.n_.get() * 1.3) + (i64f(m::floor(S_6782.t_.get())) as f64))) - 0.62) * 34.0); z_6786.vx_.set(t4); };
                    z_6786.vy_.set(1.1e-7);;
                    {  let t5 = z_6786.n_.get(); let t6 = (t5 + 17.0); z_6786.n_.set(t6);  };
                    z_6786.g_.set(((if ((i_6785 % 3) != 0) { 0 } else { 1 }) as f64));;
                }
                {  let t7 = z_6786.a_.get(); let t8 = (t7 + dt_6784); z_6786.a_.set(t8);  };
                if (z_6786.st_.get() == 1.0) {
                    {  let t9 = z_6786.r_.get(); let t10 = (t9 + (dt_6784 * (3.4 + ((i_6785 as f64) * 0.2)))); z_6786.r_.set(t10);  };
                    {  let t11 = z_6786.z_.get(); let t12 = (t11 - (dt_6784 * (17.0 + (9.0 * S_6782.wi_.get())))); z_6786.z_.set(t12);  };
                    {  let t13 = z_6786.x_.get(); let t14 = (t13 + (dt_6784 * (z_6786.vx_.get() + (9.0 * m::sin(((z_6786.a_.get() * 1.7) + (i_6785 as f64))))))); z_6786.x_.set(t14);  };
                    {  let t15 = z_6786.y_.get(); let t16 = (t15 + (dt_6784 * ((-4.5) + (9.0 * m::sin(((z_6786.a_.get() * 2.1) + ((i_6785 * 2) as f64))))))); z_6786.y_.set(t16);  };
                    h_6790 = self.f_topAt_941(z_6786.x_.get(), z_6786.z_.get());;
                    if (z_6786.y_.get() < (h_6790 + 0.6)) {
                        if ((tr(z_6786.g_.get()) && (z_6786.z_.get() < 62.0)) && (z_6786.z_.get() > 4.0)) {
                            z_6786.y_.set((h_6790 + 0.6));;
                            z_6786.st_.set(2.0);;
                            z_6786.a_.set(1.1e-7);;
                        } else {
                            z_6786.y_.set((h_6790 + 0.6));;
                        }
                    }
                    if (((z_6786.z_.get() < -30.0) || (z_6786.x_.get() < -100.0)) || (z_6786.x_.get() > 100.0)) {
                        z_6786.st_.set(0.0);;
                        {  let t17 = ((-0.4) - (2.0 * self.f_hsh_622_0(z_6786.n_.get()))); z_6786.a_.set(t17); };
                    }
                } else {
                    if (z_6786.st_.get() == 2.0) {
                        if (z_6786.a_.get() > (3.5 + (3.0 * self.f_hsh_622_0(z_6786.n_.get())))) {
                            z_6786.st_.set(1.0);;
                            z_6786.g_.set(0.0);;
                            {  let t18 = (-12.0 - (14.0 * self.f_hsh_622_0(z_6786.n_.get()))); z_6786.vx_.set(t18); };
                            {  let t19 = z_6786.y_.get(); let t20 = (t19 + 1.5); z_6786.y_.set(t20);  };
                            z_6786.a_.set(0.4);;
                        }
                    }
                }
            }
            i_6785 = i_6785 + 1;
        }
    }

    fn f_stones_942(&self, S_6793: &R<S6>, now_6794: i64, dt_6795: f64) {
        let mut i_6796: i64 = 0;
        let mut z_6797: R<S17> = <R<S17>>::u();
        let mut h_6798: f64 = f64::NAN;
        let mut hx1_6799: f64 = f64::NAN;
        let mut hz1_6800: f64 = f64::NAN;
        let mut on_6801: bool = false;
        on_6801 = (now_6794 == 7);
        i_6796 = 0;;
        'l1: while (i_6796 < S_6793.ba_.r().len()) {
            'c1: {
                z_6797 = S_6793.ba_.r().get(i_6796);;
                if (z_6797.st_.get() == 0.0) {
                    if (!on_6801 && (z_6797.a_.get() > (-0.1))) {
                        z_6797.a_.set(((-0.1) - ((i_6796 as f64) * 0.2)));;
                    } else {
                        {  let t0 = z_6797.a_.get(); let t1 = (t0 + dt_6795); z_6797.a_.set(t1);  };
                    }
                    if (!on_6801 || (z_6797.a_.get() < 0.0)) {
                        break 'c1;
                    }
                    z_6797.st_.set(1.0);;
                    z_6797.a_.set(1.1e-7);;
                    {  let t2 = z_6797.n_.get(); let t3 = (t2 + 5.0); z_6797.n_.set(t3);  };
                    {  let t4 = (2.0 + (34.0 * self.f_hsh_622_0((z_6797.n_.get() * 1.7)))); z_6797.x_.set(t4); };
                    {  let t5 = (40.0 + (5.0 * self.f_hsh_622_0(z_6797.n_.get()))); z_6797.y_.set(t5); };
                    z_6797.z_.set(78.0);;
                    {  let t6 = ((self.f_hsh_622_0((z_6797.n_.get() * 2.3)) - 0.5) * 44.0); z_6797.vx_.set(t6); };
                    {  let t7 = (-14.0 - (34.0 * self.f_hsh_622_0((z_6797.n_.get() * 3.1)))); z_6797.vz_.set(t7); };
                    z_6797.vy_.set((4.0 + 1.1e-7));;
                }
                {  let t8 = z_6797.a_.get(); let t9 = (t8 + dt_6795); z_6797.a_.set(t9);  };
                if (z_6797.a_.get() > 5.5) {
                    z_6797.st_.set(0.0);;
                    {  let t10 = ((-0.1) - (0.8 * self.f_hsh_622_0(z_6797.n_.get()))); z_6797.a_.set(t10); };
                    break 'c1;
                }
                {  let t11 = z_6797.vy_.get(); let t12 = (t11 - (62.0 * dt_6795)); z_6797.vy_.set(t12);  };
                {  let t13 = z_6797.x_.get(); let t14 = (t13 + (z_6797.vx_.get() * dt_6795)); z_6797.x_.set(t14);  };
                {  let t15 = z_6797.z_.get(); let t16 = (t15 + (z_6797.vz_.get() * dt_6795)); z_6797.z_.set(t16);  };
                {  let t17 = z_6797.y_.get(); let t18 = (t17 + (z_6797.vy_.get() * dt_6795)); z_6797.y_.set(t18);  };
                if (z_6797.z_.get() < -1.0) {
                    if (z_6797.y_.get() < -26.0) {
                        z_6797.st_.set(0.0);;
                        z_6797.a_.set((-0.3));;
                    }
                    break 'c1;
                }
                h_6798 = (self.f_topAt_941(z_6797.x_.get(), z_6797.z_.get()) + 0.7);;
                if (z_6797.y_.get() < h_6798) {
                    hx1_6799 = (self.f_hAt_888((z_6797.x_.get() + 1.0), z_6797.z_.get()) - self.f_hAt_888((z_6797.x_.get() - 1.0), z_6797.z_.get()));;
                    hz1_6800 = (self.f_hAt_888(z_6797.x_.get(), (z_6797.z_.get() + 1.0)) - self.f_hAt_888(z_6797.x_.get(), (z_6797.z_.get() - 1.0)));;
                    z_6797.y_.set(h_6798);;
                    z_6797.vy_.set((if (z_6797.vy_.get() < -9.0) { ((-z_6797.vy_.get()) * 0.46) } else { 1.1e-7 }));;
                    z_6797.vx_.set(((z_6797.vx_.get() * (if tr(z_6797.vy_.get()) { 0.72 } else { (1.0 - (1.3 * dt_6795)) })) - ((hx1_6799 * 26.0) * dt_6795)));;
                    z_6797.vz_.set(((z_6797.vz_.get() * (if tr(z_6797.vy_.get()) { 0.72 } else { (1.0 - (1.3 * dt_6795)) })) - ((hz1_6800 * 26.0) * dt_6795)));;
                }
            }
            i_6796 = i_6796 + 1;
        }
    }

    fn f_step_936(&self, S_6758: &R<S6>, now_6759: i64, ph_6760: i64, dt_6761: f64) {
        let mut i_6762: i64 = 0;
        let mut g_6763: f64 = f64::NAN;
        let mut k_6764: f64 = f64::NAN;
        let mut a_6765: f64 = f64::NAN;
        let mut b_6766: f64 = f64::NAN;
        let mut t_6767: f64 = f64::NAN;
        let mut sp_6769: f64 = f64::NAN;
        let mut i_2_9595: i64 = 0;
        let mut i_3_9596: i64 = 0;
        let mut i_4_9597: f64 = f64::NAN;
        let mut i_5_9598: i64 = 0;
        let mut i_6_9599: i64 = 0;
        let mut g_3_9601: f64 = f64::NAN;
        let mut g_4_9602: i64 = 0;
        {  let t0 = S_6758.t_.get(); let t1 = (t0 + dt_6761); S_6758.t_.set(t1);  };
        S_6758.last_.set((now_6759 as f64));;
        i_6762 = 0;;
        'l1: while (i_6762 < 12) {
            { let t2 = S_6758.w_.get(); let t3 = i_6762; let t4 = self.f_tow_877_0(S_6758.w_.r().get(i_6762), (if (i_6762 == now_6759) { 1 } else { 0 }), (dt_6761 / 10.0)); t2.set(t3, t4); };
            i_6762 = i_6762 + 1;
        }
        i_2_9595 = 0;;
        'l2: while (i_2_9595 < 3) {
            { let t5 = S_6758.h_.get(); let t6 = i_2_9595; let t7 = self.f_tow_877_0(S_6758.h_.r().get(i_2_9595), (if (i_2_9595 == ph_6760) { 1 } else { 0 }), (dt_6761 / 11.0)); t5.set(t6, t7); };
            i_2_9595 = i_2_9595 + 1;
        }
        {  let t8 = S_6758.wi_.get(); let t9 = (t8 + ((self.g_WND_6178.get(now_6759) - S_6758.wi_.get()) * (1.0 - m::exp(((-dt_6761) * 0.35))))); S_6758.wi_.set(t9);  };
        S_6758.gu_.set((S_6758.wi_.get() * (1.0 + ((0.45 * m::sin((S_6758.t_.get() * 0.9))) * m::sin(((S_6758.t_.get() * 0.37) + 1.0))))));;
        {  let t10 = S_6758.wp_.get(); let t11 = (t10 + (dt_6761 * (1.5 + (5.5 * m::min(1.2, S_6758.wi_.get()))))); S_6758.wp_.set(t11);  };
        {  let t12 = S_6758.run_.get(); let t13 = (t12 + (dt_6761 * (0.6 + (2.2 * S_6758.wi_.get())))); S_6758.run_.set(t13);  };
        {  let t14 = self.f_tow_877_0(S_6758.sn_.get(), (if (now_6759 == 9) { 1 } else { 0 }), (dt_6761 / ((if (now_6759 == 9) { 14 } else { 11 }) as f64))); S_6758.sn_.set(t14); };
        {  let t15 = self.f_tow_877_0(S_6758.sl_.get(), (if (now_6759 == 8) { 1 } else { 0 }), (dt_6761 / 10.0)); S_6758.sl_.set(t15); };
        {  let t16 = self.f_tow_877_1(S_6758.hh_.get(), (if (now_6759 == 7) { 0.7 } else { 0.0 }), (dt_6761 / ((if (now_6759 == 7) { 16 } else { 9 }) as f64))); S_6758.hh_.set(t16); };
        {  let t17 = self.f_tow_877_0(S_6758.sm_.get(), (if (now_6759 == 4) { 1 } else { 0 }), (dt_6761 / 11.0)); S_6758.sm_.set(t17); };
        {  let t18 = self.f_tow_877_1(S_6758.wl_.get(), (if (now_6759 == 6) { 1.0 } else { (if (now_6759 == 5) { 0.55 } else { (if (now_6759 == 11) { 0.7 } else { (if (now_6759 == 8) { 0.3 } else { (if (now_6759 == 7) { 0.1 } else { 0.0 }) }) }) }) }), (dt_6761 / 10.0)); S_6758.wl_.set(t18); };
        k_6764 = ((S_6758.q_.get() - 238.0) - ((i64f(m::floor(((S_6758.q_.get() - 238.0) / 367.5))) as f64) * 367.5));;
        b_6766 = (367.5 - k_6764);;
        if (now_6759 == 11) {
            g_6763 = (118.5 - S_6758.q_.get());;
            if (g_6763 < 0.0) {
                g_6763 = (g_6763 + 367.5);;
            }
            if (g_6763 < b_6766) {
                b_6766 = g_6763;;
            }
        }
        sp_6769 = (self.g_SPD_6176.get(now_6759) * (if (now_6759 == 8) { (0.62 + (0.55 * m::sin((S_6758.t_.get() * 1.05)))) } else { (if (now_6759 == 11) { (0.8 + (0.3 * m::sin((S_6758.t_.get() * 0.7)))) } else { 1.0 }) }));;
        i_3_9596 = { let t19 = ({ let t20 = (now_6759 == 10); if t20 { t20 } else { { let t21 = { let t22 = { let t23 = { let t24 = { let t25 = (now_6759 == 3); if t25 { t25 } else { (now_6759 == 5) } }; if t24 { t24 } else { (now_6759 == 9) } }; if t23 { t23 } else { (now_6759 == 4) } }; if t22 { t22 } else { (now_6759 == 11) } }; if t21 { t21 } else { (ph_6760 > 0) } } } } as i64); if (t19 != 0) { t19 } else { (i32f(S_6758.lap_.get()) & i32i(1)) } };;
        if (S_6758.hold_.get() > 0.0) {
            {  let t26 = S_6758.hold_.get(); let t27 = (t26 - (if (now_6759 == 10) { 0.0 } else { dt_6761 })); S_6758.hold_.set(t27);  };
            sp_6769 = 0.0;;
            if (S_6758.hold_.get() <= 0.0) {
                {  let t28 = S_6758.lap_.get(); let n_ = t28 + 1.0; S_6758.lap_.set(n_);  };
            }
        } else {
            if (((i_3_9596 != 0) && (b_6766 < 17.0)) && (b_6766 > 0.05)) {
                g_3_9601 = (m::sqrt(((2.0 * 4.2) * b_6766)) + 0.25);;
                if (g_3_9601 < sp_6769) {
                    sp_6769 = g_3_9601;;
                }
                if (b_6766 < 0.25) {
                    S_6758.hold_.set(((if (now_6759 == 10) { 3 } else { (if (now_6759 == 11) { 7 } else { (if ((now_6759 == 5) || (now_6759 == 3)) { 5 } else { 4 }) }) }) as f64));;
                    {  let t29 = S_6758.q_.get(); let t30 = (t29 + (b_6766 + 0.001)); S_6758.q_.set(t30);  };
                    sp_6769 = 0.0;;
                    S_6758.sp_.set(0.0);;
                }
            }
        }
        S_6758.ap_.set(((if (((((now_6759 == 10) || (now_6759 == 11)) && (S_6758.hold_.get() <= 0.0)) && (b_6766 < 22.0)) && (b_6766 > 0.05)) { 1 } else { 0 }) as f64));;
        {  let t31 = S_6758.sp_.get(); let t32 = (t31 + self.f_clamp_2((sp_6769 - S_6758.sp_.get()), ((-dt_6761) * 5.2), (dt_6761 * (if (now_6759 == 8) { 1.4 } else { 2.6 })))); S_6758.sp_.set(t32);  };
        if (S_6758.sp_.get() < 0.0) {
            S_6758.sp_.set(0.0);;
        }
        {  let t33 = S_6758.q_.get(); let t34 = (t33 + (S_6758.sp_.get() * dt_6761)); S_6758.q_.set(t34);  };
        if (S_6758.q_.get() > 367.5) {
            {  let t35 = S_6758.q_.get(); let t36 = (t35 - 367.5); S_6758.q_.set(t36);  };
        }
        {  let t37 = self.f_tow_877_0(S_6758.slp_.get(), (if ((((now_6759 == 8) && (S_6758.sp_.get() < (self.g_SPD_6176.get(now_6759) - 0.5))) && (S_6758.hold_.get() <= 0.0)) && (S_6758.sp_.get() > 0.1)) { 1 } else { 0 }), (dt_6761 * 2.0)); S_6758.slp_.set(t37); };
        {  let t38 = S_6758.wh_.get(); let t39 = (t38 + (dt_6761 * (S_6758.sp_.get() + (9.0 * S_6758.slp_.get())))); S_6758.wh_.set(t39);  };
        g_4_9602 = (if (self.f_near_937(S_6758.q_.get()) || self.f_near_937((S_6758.q_.get() + 248.0))) { 1 } else { 0 });;
        {  let t40 = self.f_tow_877_0(S_6758.gt_.get(), g_4_9602, (dt_6761 / 2.2)); S_6758.gt_.set(t40); };
        i_4_9597 = self.g_WORK_6181.get(now_6759);;
        if (tr(i_4_9597) || (S_6758.tt_.get() > 0.2)) {
            {  let t41 = S_6758.tt_.get(); let t42 = (t41 + (dt_6761 * (if (i_4_9597 == 3.0) { 0.7 } else { 1.0 }))); S_6758.tt_.set(t42);  };
        }
        if (S_6758.tt_.get() > 46.0) {
            S_6758.tt_.set((if tr(i_4_9597) { (S_6758.tt_.get() - 46.0) } else { 1.1e-7 }));;
        }
        t_6767 = S_6758.tt_.get();;
        {  let t43 = (15.0 * ((1.0 - self.f_sm_875(((t_6767 - 3.0) / 7.0))) + self.f_sm_875(((t_6767 - 32.0) / 7.0)))); S_6758.tx_.set(t43); };
        {  let t44 = self.f_sm_875(((t_6767 - 12.0) / 17.0)); S_6758.ta_.set(t44); };
        if (((tr(self.g_WORK_6181.get(now_6759)) && (now_6759 != 10)) && (ph_6760 < 2)) || (S_6758.cr_.get() > 0.1)) {
            {  let t45 = S_6758.cr_.get(); let t46 = (t45 + (dt_6761 * (if (now_6759 == 3) { 1.25 } else { 1.0 }))); S_6758.cr_.set(t46);  };
        }
        if (S_6758.cr_.get() > 16.0) {
            S_6758.cr_.set((if ((tr(self.g_WORK_6181.get(now_6759)) && (now_6759 != 10)) && (ph_6760 < 2)) { (S_6758.cr_.get() - 16.0) } else { 1.1e-7 }));;
        }
        i_5_9598 = 0;;
        'l3: while (i_5_9598 < 32) {
            { let t47 = S_6758.win_.get(); let t48 = i_5_9598; let t49 = self.f_tow_877_0(S_6758.win_.r().get(i_5_9598), self.f_lampOn_935(self.g_LMP_6175.at(ph_6760).get(now_6759), i_5_9598), (dt_6761 * 0.8)); t47.set(t48, t49); };
            i_5_9598 = i_5_9598 + 1;
        }
        i_6_9599 = 0;;
        'l4: while (i_6_9599 < 8) {
            a_6765 = self.g_LMP_6175.at(ph_6760).get(now_6759);;
            if (((now_6759 == 1) && (ph_6760 == 0)) && (self.f_cloudAt_938(&S_6758, self.g_LAMPS_6032.at(i_6_9599)[0], self.g_LAMPS_6032.at(i_6_9599)[2]) < 0.5)) {
                a_6765 = 0.9;;
            }
            { let t50 = S_6758.lamp_.get(); let t51 = i_6_9599; let t52 = self.f_tow_877_0(S_6758.lamp_.r().get(i_6_9599), self.f_lampOn_935(a_6765, (i_6_9599 + 40)), (dt_6761 * 1.1)); t50.set(t51, t52); };
            i_6_9599 = i_6_9599 + 1;
        }
        let _ = self.f_step_599(&S_6758.sf_.get(), S_6758.w_.r().get(10), S_6758.t_.get());
        {  let t53 = S_6758.fl_.get(); let t54 = (t53 + ((({ let t55 = S_6758.sf_.r().flash_.get(); if tr(t55) { t55 } else { 0.0 } } * ((if (S_6758.w_.r().get(10) > 0.02) { 1 } else { 0 }) as f64)) - S_6758.fl_.get()) * (1.0 - m::exp(((-dt_6761) * 8.0))))); S_6758.fl_.set(t54);  };
        if (S_6758.fl_.get() < 0.002) {
            S_6758.fl_.set(1.1e-7);;
        }
        S_6758.fx_.set({ let t56 = S_6758.sf_.r().fx_.get(); if tr(t56) { t56 } else { 50.0 } });;
        self.f_puffs_939(&S_6758, now_6759, dt_6761);
        self.f_leaves_940(&S_6758, now_6759, dt_6761);
        self.f_stones_942(&S_6758, now_6759, dt_6761);
    }

    fn f_mixT_943(&self, T_6802: &Arr<Arr<[f64; 3]>>, S_6803: &R<S6>) -> Arr<f64> {
        let mut o_6804: Arr<f64> = <Arr<f64>>::u();
        let mut i_6805: i64 = 0;
        let mut j_6806: i64 = 0;
        let mut k_6807: f64 = f64::NAN;
        let mut c_6808: [f64; 3] = <[f64; 3]>::u();
        o_6804 = Arr::<f64>::of(vec![1.1e-7, 1.1e-7, 1.1e-7]);
        i_6805 = 0;;
        'l1: while (i_6805 < 12) {
            if (S_6803.w_.r().get(i_6805) > 0.0) {
                j_6806 = 0;;
                'l2: while (j_6806 < 3) {
                    'c2: {
                        k_6807 = (S_6803.w_.r().get(i_6805) * S_6803.h_.r().get(j_6806));;
                        if (k_6807 <= 0.0) {
                            break 'c2;
                        }
                        c_6808 = T_6802.at(i_6805).get(j_6806);;
                        {  let t0 = o_6804.get(0); let t1 = (t0 + (c_6808[0] * k_6807)); o_6804.set(0, t1);  };
                        {  let t2 = o_6804.get(1); let t3 = (t2 + (c_6808[1] * k_6807)); o_6804.set(1, t3);  };
                        {  let t4 = o_6804.get(2); let t5 = (t4 + (c_6808[2] * k_6807)); o_6804.set(2, t5);  };
                    }
                    j_6806 = j_6806 + 1;
                }
            }
            i_6805 = i_6805 + 1;
        }
        return o_6804.clone();
    }

    fn f_frame_947(&self, S_6813: &R<S6>) {
        let l_g_La_6085 = self.g_La_6085.sl();
        let l_g_Lb_6086 = self.g_Lb_6086.sl();
        let l_g_Lh_6088 = self.g_Lh_6088.sl();
        let l_g_Ld_6087 = self.g_Ld_6087.sl();
        let mut i_6814: i64 = 0;
        let mut s_6815: f64 = f64::NAN;
        let mut h_6816: Ta<f64> = <Ta<f64>>::u();
        let mut w_6817: Ta<f64> = <Ta<f64>>::u();
        let mut k_6818: f64 = f64::NAN;
        let mut n_6819: f64 = f64::NAN;
        let mut s_2_9621: f64 = f64::NAN;
        let mut s_3_9622: f64 = f64::NAN;
        let mut i_2_9623: i64 = 0;
        let mut i_3_9624: i64 = 0;
        let mut i_4_9625: i64 = 0;
        let mut i_5_9626: i64 = 0;
        let mut i_6_9627: i64 = 0;
        let mut i_7_9628: i64 = 0;
        s_6815 = 1.1e-7;
        h_6816 = S_6813.h_.get();
        w_6817 = S_6813.w_.get();
        i_6814 = 0;;
        'l1: while (i_6814 < 12) {
            s_6815 = (s_6815 + w_6817.get(i_6814));;
            i_6814 = i_6814 + 1;
        }
        i_2_9623 = 0;;
        'l2: while (i_2_9623 < 12) {
            { let t0 = i_2_9623; let t1 = w_6817.get(t0); let t2 = (t1 / s_6815); w_6817.set(t0, t2);  };
            i_2_9623 = i_2_9623 + 1;
        }
        s_2_9621 = ((h_6816.get(0) + h_6816.get(1)) + h_6816.get(2));;
        i_3_9624 = 0;;
        'l3: while (i_3_9624 < 3) {
            { let t3 = i_3_9624; let t4 = h_6816.get(t3); let t5 = (t4 / s_2_9621); h_6816.set(t3, t5);  };
            i_3_9624 = i_3_9624 + 1;
        }
        {  let t6 = self.f_mixT_943(&self.g_LG_6197.get(0), &S_6813); self.g_V_6199.A_.set(t6); };
        {  let t7 = self.f_mixT_943(&self.g_LG_6197.get(1), &S_6813); self.g_V_6199.B_.set(t7); };
        i_4_9625 = 0;;
        'l4: while (i_4_9625 < 3) {
            { let t8 = self.g_V_6199.A_.get(); let t9 = i_4_9625; let t10 = t8.get(t9); let t11 = (t10 * (((0.84 * h_6816.get(0)) + (1.04 * h_6816.get(1))) + (0.8 * h_6816.get(2)))); t8.set(t9, t11);  };
            { let t12 = self.g_V_6199.B_.get(); let t13 = i_4_9625; let t14 = t12.get(t13); let t15 = (t14 * (((0.86 * h_6816.get(0)) + (0.95 * h_6816.get(1))) + h_6816.get(2))); t12.set(t13, t15);  };
            i_4_9625 = i_4_9625 + 1;
        }
        {  let t16 = self.f_mixT_943(&self.g_SK3_6198.get(0), &S_6813); self.g_V_6199.s0_.set(t16); };
        {  let t17 = self.f_mixT_943(&self.g_SK3_6198.get(1), &S_6813); self.g_V_6199.s1_.set(t17); };
        {  let t18 = self.f_mixT_943(&self.g_SK3_6198.get(2), &S_6813); self.g_V_6199.s2_.set(t18); };
        self.g_V_6199.dy_.set(h_6816.get(0));;
        self.g_V_6199.du_.set(h_6816.get(1));;
        self.g_V_6199.ni_.set(h_6816.get(2));;
        k_6818 = (S_6813.fl_.get() * 60.0);;
        i_5_9626 = 0;;
        'l5: while (i_5_9626 < 3) {
            { let t19 = self.g_V_6199.A_.get(); let t20 = i_5_9626; let t21 = t19.get(t20); let t22 = (t21 + (k_6818 * (if (i_5_9626 == 2) { 1.1 } else { 0.9 }))); t19.set(t20, t22);  };
            i_5_9626 = i_5_9626 + 1;
        }
        {  let t23 = (1.0 + (if (w_6817.get(11) > 0.01) { (((-0.35) * w_6817.get(11)) * self.f_sm_875((((m::sin((S_6813.t_.get() * 1.9)) * m::sin((S_6813.t_.get() * 0.83))) * 2.0) - 0.5))) } else { 0.0 })); self.g_V_6199.lm_.set(t23); };
        n_6819 = (((self.g_V_6199.du_.get() * 0.85) + (self.g_V_6199.ni_.get() * 1.0)) + (self.g_V_6199.dy_.get() * 0.5));;
        self.g_V_6199.L_.set([((255.0 * n_6819) * self.g_V_6199.lm_.get()), ((186.0 * n_6819) * self.g_V_6199.lm_.get()), ((92.0 * n_6819) * self.g_V_6199.lm_.get())]);;
        {  let t24 = self.f_mx3_876(&Arr::<f64>::of(vec![150.0, 196.0, 236.0]), &Arr::<f64>::of(vec![66.0, 84.0, 140.0]), (self.g_V_6199.ni_.get() + (self.g_V_6199.du_.get() * 0.5))); self.g_V_6199.wn_.set(t24); };
        {  let t25 = self.f_mx3_876(&self.g_V_6199.s2_.get(), &self.g_V_6199.s1_.get(), 0.35); self.g_V_6199.fc_.set(t25); };
        self.g_V_6199.fg_.set(S_6813.sm_.get());;
        self.g_V_6199.clr_.set((((((w_6817.get(0) + w_6817.get(1)) + w_6817.get(2)) + (w_6817.get(7) * 0.8)) + (w_6817.get(9) * 0.15)) + (w_6817.get(10) * 0.7)));;
        i_6_9627 = 0;;
        'l6: while (i_6_9627 < 3) {
            l_g_La_6085.set(i_6_9627, self.g_V_6199.A_.r().get(i_6_9627));;
            l_g_Lb_6086.set(i_6_9627, (self.g_V_6199.B_.r().get(i_6_9627) * 1.1));;
            l_g_Lh_6088.set(i_6_9627, self.g_V_6199.fc_.r().get(i_6_9627));;
            l_g_Ld_6087.set(i_6_9627, (((vg(&self.g_LDIR_6012.at(0), i_6_9627) * h_6816.get(0)) + (vg(&self.g_LDIR_6012.at(1), i_6_9627) * h_6816.get(1))) + (vg(&self.g_LDIR_6012.at(2), i_6_9627) * h_6816.get(2))));;
            i_6_9627 = i_6_9627 + 1;
        }
        s_3_9622 = m::sqrt((((l_g_Ld_6087.get(0) * l_g_Ld_6087.get(0)) + (l_g_Ld_6087.get(1) * l_g_Ld_6087.get(1))) + (l_g_Ld_6087.get(2) * l_g_Ld_6087.get(2))));;
        i_7_9628 = 0;;
        'l7: while (i_7_9628 < 3) {
            { let t26 = i_7_9628; let t27 = l_g_Ld_6087.get(t26); let t28 = (t27 / s_3_9622); l_g_Ld_6087.set(t26, t28);  };
            i_7_9628 = i_7_9628 + 1;
        }
    }

    fn f_winSet_981(&self, l_7118: f64) {
        let l_g_WNC_6137 = self.g_WNC_6137.sl();
        l_g_WNC_6137.set(0, ((((self.g_V_6199.wn_.r().get(0) * (1.0 - l_7118)) * self.g_V_6199.A_.r().get(0)) / 200.0) + (255.0 * l_7118)));;
        l_g_WNC_6137.set(1, ((((self.g_V_6199.wn_.r().get(1) * (1.0 - l_7118)) * self.g_V_6199.A_.r().get(1)) / 200.0) + (214.0 * l_7118)));;
        l_g_WNC_6137.set(2, ((((self.g_V_6199.wn_.r().get(2) * (1.0 - l_7118)) * self.g_V_6199.A_.r().get(2)) / 200.0) + (124.0 * l_7118)));;
    }

    fn f_prep_998(&self, S_7242: &R<S6>) {
        let l_g_SWB_6234 = self.g_SWB_6234.sl();
        let mut i_7243: i64 = 0;
        let mut l_7244: f64 = f64::NAN;
        let mut w_7245: Ta<f64> = <Ta<f64>>::u();
        let mut k_7246: f64 = f64::NAN;
        let mut l_2_9876: f64 = f64::NAN;
        let mut i_2_9877: i64 = 0;
        l_7244 = 0.0;
        w_7245 = S_7242.w_.get();
        k_7246 = (self.g_V_6199.du_.get() * 0.5);
        i_7243 = 0;;
        'l1: while (i_7243 < 12) {
            l_7244 = (l_7244 + (w_7245.get(i_7243) * (((self.g_LMP_6175.at(0).get(i_7243) * self.g_V_6199.dy_.get()) + (self.g_LMP_6175.at(1).get(i_7243) * self.g_V_6199.du_.get())) + (self.g_LMP_6175.at(2).get(i_7243) * self.g_V_6199.ni_.get()))));;
            i_7243 = i_7243 + 1;
        }
        {  let t0 = (self.f_clamp_2((l_7244 * 1.2), 0.0, 1.0) * self.g_V_6199.lm_.get()); self.g_V_6199.lt_.set(t0); };
        l_2_9876 = (self.f_clamp_2(((l_7244 * 1.25) - 0.1), 0.0, 1.0) * self.g_V_6199.lm_.get());;
        self.g_V_6199.wl_.set(l_2_9876);;
        self.f_winSet_981(l_2_9876);
        S_7242.fy_.set((i64f(m::floor((S_7242.t_.get() * ((3.0 + (12.0 * w_7245.get(6))) + (5.0 * w_7245.get(11)))))) as f64));;
        i_2_9877 = 0;;
        'l2: while (i_2_9877 < 64) {
            l_g_SWB_6234.seti(i_2_9877, i64f(m::round(((2.2 * m::sin((((i_2_9877 as f64) * 0.16) + (S_7242.t_.get() * 0.5)))) + (((w_7245.get(11) + (w_7245.get(6) * 0.3)) * (i_2_9877 as f64)) * 0.5)))));;
            i_2_9877 = i_2_9877 + 1;
        }
        S_7242.go_.set((((S_7242.hold_.get() <= 0.8) && !tr(S_7242.ap_.get())) && ((S_7242.sp_.get() > 0.5) || (S_7242.last_.get() != 10.0))));;
        self.g_V_6199.c3_.set(Arr::<f64>::of(vec![m::min(255.0, (((self.g_V_6199.A_.r().get(0) * 0.75) + (self.g_V_6199.B_.r().get(0) * 0.95)) + 40.0)), m::min(255.0, (((self.g_V_6199.A_.r().get(1) * 0.75) + (self.g_V_6199.B_.r().get(1) * 0.9)) + 40.0)), m::min(255.0, (((self.g_V_6199.A_.r().get(2) * 0.75) + (self.g_V_6199.B_.r().get(2) * 0.85)) + 40.0))]));;
        {  let t1 = self.f_mx3_876(&self.g_V_6199.c3_.get(), &self.g_V_6199.s1_.get(), 0.4); self.g_V_6199.c2_.set(t1); };
        {  let t2 = self.f_mx3_876(&self.g_V_6199.c3_.get(), &self.g_V_6199.s0_.get(), 0.62); self.g_V_6199.c1_.set(t2); };
    }

    fn f_sky_954(&self, S_6847: &R<S6>) {
        let mut x_6848: i64 = 0;
        let mut y_6849: i64 = 0;
        let mut p_6850: i64 = 0;
        let mut c_6851: Arr<f64> = <Arr<f64>>::u();
        let mut F_6852: Ta<u8> = <Ta<u8>>::u();
        let mut a_6853: f64 = f64::NAN;
        let mut w_6854: Ta<f64> = <Ta<f64>>::u();
        let mut ov_6855: f64 = f64::NAN;
        let mut amp_6856: f64 = f64::NAN;
        let mut sh_6857: i64 = 0;
        let mut n_6858: f64 = f64::NAN;
        let mut st_6859: f64 = f64::NAN;
        let mut b0_6860: f64 = f64::NAN;
        let mut b1_6861: f64 = f64::NAN;
        let mut b2_6862: f64 = f64::NAN;
        let mut lo_6863: Arr<f64> = <Arr<f64>>::u();
        let mut mi_6864: Arr<f64> = <Arr<f64>>::u();
        let mut hz_6865: Arr<f64> = <Arr<f64>>::u();
        let mut fl_6866: f64 = f64::NAN;
        let mut a_2_9635: f64 = f64::NAN;
        let mut a_3_9636: f64 = f64::NAN;
        F_6852 = self.g_fb_5.clone();
        w_6854 = S_6847.w_.get();
        ov_6855 = ((((((w_6854.get(3) + w_6854.get(5)) + w_6854.get(6)) + w_6854.get(8)) + (w_6854.get(9) * 0.8)) + (w_6854.get(4) * 0.2)) + w_6854.get(11));
        amp_6856 = (((((((w_6854.get(3) * 0.5) + (w_6854.get(5) * 0.55)) + (w_6854.get(6) * 0.6)) + (w_6854.get(8) * 0.5)) + (w_6854.get(9) * 0.35)) + (w_6854.get(11) * 1.15)) + (w_6854.get(4) * 0.12));
        sh_6857 = i64f(m::floor((S_6847.t_.get() * ((1.2 + (7.0 * w_6854.get(11))) + (2.0 * w_6854.get(6))))));
        st_6859 = w_6854.get(11);
        lo_6863 = self.g_V_6199.s0_.get();
        mi_6864 = self.g_V_6199.s1_.get();
        hz_6865 = self.g_V_6199.s2_.get();
        fl_6866 = S_6847.fl_.get();
        y_6849 = 0;;
        'l1: while (y_6849 < 25) {
            a_6853 = m::min(1.0, ((y_6849 as f64) / 14.0));;
            c_6851 = (if (a_6853 < 0.5) { self.f_mx3_876(&lo_6863, &mi_6864, (a_6853 * 2.0)) } else { self.f_mx3_876(&mi_6864, &hz_6865, ((a_6853 * 2.0) - 1.0)) });;
            b0_6860 = c_6851.get(0);;
            b1_6861 = c_6851.get(1);;
            b2_6862 = c_6851.get(2);;
            x_6848 = 0;;
            'l2: while (x_6848 < 128) {
                'c2: {
                    p_6850 = ((y_6849 * 128) + x_6848);;
                    if (self.g_REG_6014.r().geti(p_6850) == 1) {
                        break 'c2;
                    }
                    n_6858 = 1e-7;;
                    if (amp_6856 > 0.02) {
                        a_2_9635 = self.g_CTX_6201.r().get(((y_6849 * 256) + (i32i((x_6848 + sh_6857)) & i32i(255))));;
                        n_6858 = (if (a_2_9635 > 0.62) { 0.2 } else { (if (a_2_9635 > 0.52) { 0.07 } else { (if (a_2_9635 > 0.42) { (-0.05) } else { (-0.16) }) }) });;
                        n_6858 = (n_6858 * amp_6856);;
                        if ((st_6859 > 0.02) && ((y_6849 as f64) > (11.5 + ((2.6 * (self.g_CTX_6201.r().get((i32i((x_6848 + (sh_6857 * 2))) & i32i(255))) - 0.5)) * 2.0)))) {
                            n_6858 = ((n_6858 * (1.0 - st_6859)) + (0.12 * st_6859));;
                        } else {
                            n_6858 = (n_6858 - (st_6859 * 0.16));;
                        }
                    }
                    a_3_9636 = ((1.0 + n_6858) + ((fl_6866 * 0.35) * m::max(0.0, (1.0 - (m::abs(((x_6848 as f64) - S_6847.fx_.get())) / 60.0)))));;
                    p_6850 = (p_6850 * 3);;
                    F_6852.set(p_6850, m::min(255.0, (b0_6860 * a_3_9636)));;
                    F_6852.set((p_6850 + 1), m::min(255.0, (b1_6861 * a_3_9636)));;
                    F_6852.set((p_6850 + 2), m::min(255.0, (b2_6862 * a_3_9636)));;
                }
                x_6848 = x_6848 + 1;
            }
            y_6849 = y_6849 + 1;
        }
    }

    fn f_dot_951_0(&self, x_6830: f64, y_6831: f64, c_6832: &Arr<f64>, a_6833: f64) {
        let mut x_6830 = x_6830;
        let mut y_6831 = y_6831;
        let mut q_6834: f64 = f64::NAN;
        let mut F_6835: Ta<u8> = <Ta<u8>>::u();
        let mut v_6836: f64 = f64::NAN;
        let mut v_2_9633: f64 = f64::NAN;
        let mut v_3_9634: f64 = f64::NAN;
        x_6830 = ((i32f(x_6830) | i32i(0)) as f64);;
        y_6831 = ((i32f(y_6831) | i32i(0)) as f64);;
        if ((((x_6830 < 0.0) || (x_6830 > 127.0)) || (y_6831 < 0.0)) || (y_6831 > 63.0)) {
            return;
        }
        q_6834 = (((y_6831 * 128.0) + x_6830) * 3.0);
        F_6835 = self.g_fb_5.clone();
        v_6836 = ((F_6835.getif(q_6834) as f64) + ((c_6832.get(0) - (F_6835.getif(q_6834) as f64)) * a_6833));;
        F_6835.setf(q_6834, (if (v_6836 > 255.0) { 255.0 } else { v_6836 }));;
        v_2_9633 = ((F_6835.getif((q_6834 + 1.0)) as f64) + ((c_6832.get(1) - (F_6835.getif((q_6834 + 1.0)) as f64)) * a_6833));;
        F_6835.setf((q_6834 + 1.0), (if (v_2_9633 > 255.0) { 255.0 } else { v_2_9633 }));;
        v_3_9634 = ((F_6835.getif((q_6834 + 2.0)) as f64) + ((c_6832.get(2) - (F_6835.getif((q_6834 + 2.0)) as f64)) * a_6833));;
        F_6835.setf((q_6834 + 2.0), (if (v_3_9634 > 255.0) { 255.0 } else { v_3_9634 }));;
    }

    fn f_out_953_0(&self, x_6843: f64, y_6844: f64, c_6845: &Arr<f64>, a_6846: f64) {
        if ((((x_6843 < 0.0) || (x_6843 > 127.0)) || (y_6844 < 0.0)) || (y_6844 > 25.0)) {
            return;
        }
        if (self.g_REG_6014.r().geti((((i32f(y_6844) | i32i(0)) * 128) + (i32f(x_6843) | i32i(0)))) == 0) {
            self.f_dot_951_0(x_6843, y_6844, &c_6845, a_6846);
        }
    }

    fn f_dot_951_1(&self, x_6830: i64, y_6831: f64, c_6832: [f64; 3], a_6833: f64) {
        let mut x_6830 = x_6830;
        let mut y_6831 = y_6831;
        let mut q_6834: f64 = f64::NAN;
        let mut F_6835: Ta<u8> = <Ta<u8>>::u();
        let mut v_6836: f64 = f64::NAN;
        let mut v_2_9633: f64 = f64::NAN;
        let mut v_3_9634: f64 = f64::NAN;
        x_6830 = (i32i(x_6830) | i32i(0));;
        y_6831 = ((i32f(y_6831) | i32i(0)) as f64);;
        if ((((x_6830 < 0) || (x_6830 > 127)) || (y_6831 < 0.0)) || (y_6831 > 63.0)) {
            return;
        }
        q_6834 = (((y_6831 * 128.0) + (x_6830 as f64)) * 3.0);
        F_6835 = self.g_fb_5.clone();
        v_6836 = ((F_6835.getif(q_6834) as f64) + ((c_6832[0] - (F_6835.getif(q_6834) as f64)) * a_6833));;
        F_6835.setf(q_6834, (if (v_6836 > 255.0) { 255.0 } else { v_6836 }));;
        v_2_9633 = ((F_6835.getif((q_6834 + 1.0)) as f64) + ((c_6832[1] - (F_6835.getif((q_6834 + 1.0)) as f64)) * a_6833));;
        F_6835.setf((q_6834 + 1.0), (if (v_2_9633 > 255.0) { 255.0 } else { v_2_9633 }));;
        v_3_9634 = ((F_6835.getif((q_6834 + 2.0)) as f64) + ((c_6832[2] - (F_6835.getif((q_6834 + 2.0)) as f64)) * a_6833));;
        F_6835.setf((q_6834 + 2.0), (if (v_3_9634 > 255.0) { 255.0 } else { v_3_9634 }));;
    }

    fn f_out_953_1(&self, x_6843: i64, y_6844: f64, c_6845: [f64; 3], a_6846: f64) {
        if ((((x_6843 < 0) || (x_6843 > 127)) || (y_6844 < 0.0)) || (y_6844 > 25.0)) {
            return;
        }
        if (self.g_REG_6014.r().geti((((i32f(y_6844) | i32i(0)) * 128) + (i32i(x_6843) | i32i(0)))) == 0) {
            self.f_dot_951_1(x_6843, y_6844, c_6845, a_6846);
        }
    }

    fn f_orb_955(&self, cx_6867: i64, cy_6868: f64, r_6869: i64, c_6870: [f64; 3], a_6871: f64) {
        let mut y_6872: i64 = 0;
        let mut x_6873: i64 = 0;
        let mut d_6874: f64 = f64::NAN;
        y_6872 = ((-r_6869) - 1);
        'l1: while (y_6872 <= (r_6869 + 1)) {
            x_6873 = ((-r_6869) - 1);
            'l2: while (x_6873 <= (r_6869 + 1)) {
                d_6874 = (((r_6869 as f64) + 0.4) - m::sqrt((((x_6873 * x_6873) + (y_6872 * y_6872)) as f64)));
                if (d_6874 > 0.0) {
                    self.f_out_953_1((cx_6867 + x_6873), (cy_6868 + (y_6872 as f64)), c_6870, (a_6871 * m::min(1.0, d_6874)));
                }
                x_6873 = x_6873 + 1;
            }
            y_6872 = y_6872 + 1;
        }
    }

    fn f_dot_951_2(&self, x_6830: i64, y_6831: i64, c_6832: [f64; 3], a_6833: f64) {
        let mut x_6830 = x_6830;
        let mut y_6831 = y_6831;
        let mut q_6834: i64 = 0;
        let mut F_6835: Ta<u8> = <Ta<u8>>::u();
        let mut v_6836: f64 = f64::NAN;
        let mut v_2_9633: f64 = f64::NAN;
        let mut v_3_9634: f64 = f64::NAN;
        x_6830 = (i32i(x_6830) | i32i(0));;
        y_6831 = (i32i(y_6831) | i32i(0));;
        if ((((x_6830 < 0) || (x_6830 > 127)) || (y_6831 < 0)) || (y_6831 > 63)) {
            return;
        }
        q_6834 = (((y_6831 * 128) + x_6830) * 3);
        F_6835 = self.g_fb_5.clone();
        v_6836 = ((F_6835.geti(q_6834) as f64) + ((c_6832[0] - (F_6835.geti(q_6834) as f64)) * a_6833));;
        F_6835.set(q_6834, (if (v_6836 > 255.0) { 255.0 } else { v_6836 }));;
        v_2_9633 = ((F_6835.geti((q_6834 + 1)) as f64) + ((c_6832[1] - (F_6835.geti((q_6834 + 1)) as f64)) * a_6833));;
        F_6835.set((q_6834 + 1), (if (v_2_9633 > 255.0) { 255.0 } else { v_2_9633 }));;
        v_3_9634 = ((F_6835.geti((q_6834 + 2)) as f64) + ((c_6832[2] - (F_6835.geti((q_6834 + 2)) as f64)) * a_6833));;
        F_6835.set((q_6834 + 2), (if (v_3_9634 > 255.0) { 255.0 } else { v_3_9634 }));;
    }

    fn f_out_953_2(&self, x_6843: i64, y_6844: i64, c_6845: [f64; 3], a_6846: f64) {
        if ((((x_6843 < 0) || (x_6843 > 127)) || (y_6844 < 0)) || (y_6844 > 25)) {
            return;
        }
        if (self.g_REG_6014.r().geti((((i32i(y_6844) | i32i(0)) * 128) + (i32i(x_6843) | i32i(0)))) == 0) {
            self.f_dot_951_2(x_6843, y_6844, c_6845, a_6846);
        }
    }

    fn f_dot_951_3(&self, x_6830: f64, y_6831: f64, c_6832: &Arr<f64>, a_6833: i64) {
        let mut x_6830 = x_6830;
        let mut y_6831 = y_6831;
        let mut q_6834: f64 = f64::NAN;
        let mut F_6835: Ta<u8> = <Ta<u8>>::u();
        let mut v_6836: f64 = f64::NAN;
        let mut v_2_9633: f64 = f64::NAN;
        let mut v_3_9634: f64 = f64::NAN;
        x_6830 = ((i32f(x_6830) | i32i(0)) as f64);;
        y_6831 = ((i32f(y_6831) | i32i(0)) as f64);;
        if ((((x_6830 < 0.0) || (x_6830 > 127.0)) || (y_6831 < 0.0)) || (y_6831 > 63.0)) {
            return;
        }
        q_6834 = (((y_6831 * 128.0) + x_6830) * 3.0);
        F_6835 = self.g_fb_5.clone();
        v_6836 = ((F_6835.getif(q_6834) as f64) + ((c_6832.get(0) - (F_6835.getif(q_6834) as f64)) * (a_6833 as f64)));;
        F_6835.setf(q_6834, (if (v_6836 > 255.0) { 255.0 } else { v_6836 }));;
        v_2_9633 = ((F_6835.getif((q_6834 + 1.0)) as f64) + ((c_6832.get(1) - (F_6835.getif((q_6834 + 1.0)) as f64)) * (a_6833 as f64)));;
        F_6835.setf((q_6834 + 1.0), (if (v_2_9633 > 255.0) { 255.0 } else { v_2_9633 }));;
        v_3_9634 = ((F_6835.getif((q_6834 + 2.0)) as f64) + ((c_6832.get(2) - (F_6835.getif((q_6834 + 2.0)) as f64)) * (a_6833 as f64)));;
        F_6835.setf((q_6834 + 2.0), (if (v_3_9634 > 255.0) { 255.0 } else { v_3_9634 }));;
    }

    fn f_out_953_3(&self, x_6843: f64, y_6844: f64, c_6845: &Arr<f64>, a_6846: i64) {
        if ((((x_6843 < 0.0) || (x_6843 > 127.0)) || (y_6844 < 0.0)) || (y_6844 > 25.0)) {
            return;
        }
        if (self.g_REG_6014.r().geti((((i32f(y_6844) | i32i(0)) * 128) + (i32f(x_6843) | i32i(0)))) == 0) {
            self.f_dot_951_3(x_6843, y_6844, &c_6845, a_6846);
        }
    }

    fn f_heavens_956(&self, S_6875: &R<S6>) {
        let mut i_6876: i64 = 0;
        let mut j_6877: i64 = 0;
        let mut k_6878: f64 = f64::NAN;
        let mut w_6879: Ta<f64> = <Ta<f64>>::u();
        let mut a_6880: f64 = f64::NAN;
        let mut c_6881: f64 = f64::NAN;
        let mut x_6882: f64 = f64::NAN;
        let mut y_6883: f64 = f64::NAN;
        let mut z_6885: Arr<f64> = <Arr<f64>>::u();
        let mut k_2_9647: f64 = f64::NAN;
        let mut k_3_9648: f64 = f64::NAN;
        let mut k_4_9649: f64 = f64::NAN;
        let mut k_5_9650: f64 = f64::NAN;
        let mut i_3_9652: i64 = 0;
        let mut i_4_9653: i64 = 0;
        let mut i_5_9654: i64 = 0;
        let mut i_6_9655: i64 = 0;
        let mut y_3_9657: f64 = f64::NAN;
        let mut y_4_9658: f64 = f64::NAN;
        let mut j_3_9660: i64 = 0;
        let mut j_4_9661: i64 = 0;
        let mut j_5_9662: i64 = 0;
        let mut a_3_9664: f64 = f64::NAN;
        let mut x_3_9666: f64 = f64::NAN;
        let mut z_3_9668: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_9670: f64 = f64::NAN;
        w_6879 = S_6875.w_.get();
        k_6878 = (self.g_V_6199.ni_.get() * ((((w_6879.get(0) + (w_6879.get(2) * 0.9)) + (w_6879.get(1) * 0.6)) + (w_6879.get(10) * 0.3)) + (w_6879.get(7) * 0.3)));;
        if (k_6878 > 0.03) {
            i_6876 = 0;;
            'l1: while (i_6876 < self.g_STAR_6211.len()) {
                self.f_out_953_0(self.g_STAR_6211.at(i_6876)[0], self.g_STAR_6211.at(i_6876)[1], &self.g_K_WHI_6053, ((k_6878 * (0.35 + (0.5 * self.g_STAR_6211.at(i_6876)[2]))) * (0.8 + (0.2 * m::sin((S_6875.t_.get() + (i_6876 as f64)))))));
                i_6876 = i_6876 + 1;
            }
        }
        k_2_9647 = ((self.g_V_6199.du_.get() * (((w_6879.get(0) + (w_6879.get(1) * 0.9)) + w_6879.get(2)) + (w_6879.get(7) * 0.7))) * self.f_sm_875(((self.g_V_6199.du_.get() * 1.4) - 0.2)));;
        if (k_2_9647 > 0.02) {
            y_6883 = (11.0 - (6.0 * (1.0 - self.g_V_6199.du_.get())));;
            j_6877 = (-13);;
            'l2: while (j_6877 <= 13) {
                i_3_9652 = (-16);;
                'l3: while (i_3_9652 <= 16) {
                    a_6880 = (1.0 - (m::sqrt((((i_3_9652 * i_3_9652) as f64) + (((j_6877 * j_6877) as f64) * 1.4))) / 16.0));;
                    if (a_6880 > 0.0) {
                        self.f_out_953_1((50 + i_3_9652), (y_6883 + (j_6877 as f64)), self.g_SUNG_6215, (((k_2_9647 * a_6880) * a_6880) * 0.5));
                    }
                    i_3_9652 = i_3_9652 + 1;
                }
                j_6877 = j_6877 + 1;
            }
            self.f_orb_955(50, y_6883, 4, self.g_SUNC_6214, k_2_9647);
        }
        k_3_9648 = ((self.g_V_6199.ni_.get() * ((((w_6879.get(0) + (w_6879.get(1) * 0.9)) + w_6879.get(2)) + (w_6879.get(7) * 0.7)) + (w_6879.get(9) * 0.0))) * self.f_sm_875(((self.g_V_6199.ni_.get() * 1.6) - 0.4)));;
        if (k_3_9648 > 0.02) {
            j_3_9660 = (-9);;
            'l4: while (j_3_9660 <= 9) {
                i_4_9653 = (-9);;
                'l5: while (i_4_9653 <= 9) {
                    a_3_9664 = (1.0 - (m::sqrt((((i_4_9653 * i_4_9653) + (j_3_9660 * j_3_9660)) as f64)) / 10.0));;
                    if (a_3_9664 > 0.0) {
                        self.f_out_953_2((73 + i_4_9653), (5 + j_3_9660), self.g_MOOG_6217, ((k_3_9648 * a_3_9664) * 0.4));
                    }
                    i_4_9653 = i_4_9653 + 1;
                }
                j_3_9660 = j_3_9660 + 1;
            }
            self.f_orb_955(73, 5.0, 3, self.g_MOOC_6216, k_3_9648);
            if (k_3_9648 > 0.5) {
                self.f_out_953_2(72, 4, self.g_MOOD_6218, 0.8);
                self.f_out_953_2(73, 4, self.g_MOOD_6218, 0.8);
                self.f_out_953_2(74, 6, self.g_MOOD_6218, 0.7);
            }
        }
        k_4_9649 = w_6879.get(1);;
        if (k_4_9649 > 0.01) {
            i_5_9654 = 0;;
            'l6: while (i_5_9654 < 3) {
                x_6882 = (((((S_6875.t_.get() * 1.5) + ((i_5_9654 * 47) as f64)) + 20.0) % 150.0) - 22.0);;
                y_3_9657 = vg(&([3.0, 8.0, 1.0]), i_5_9654);;
                y_3_9657 = (y_3_9657 - (i64f(m::round((14.0 * (1.0 - self.f_sm_875(k_4_9649))))) as f64));;
                z_6885 = self.g_CLD_6205.get((i32i(i_5_9654) & i32i(1)));;
                j_4_9661 = 0;;
                'l7: while (j_4_9661 < z_6885.len()) {
                    c_6881 = z_6885.get((j_4_9661 + 2));;
                    self.f_out_953_3(((i64f(m::floor(x_6882)) as f64) + z_6885.get(j_4_9661)), (y_3_9657 + z_6885.get((j_4_9661 + 1))), &(if (c_6881 == 3.0) { self.g_V_6199.c3_.get() } else { (if (c_6881 == 2.0) { self.g_V_6199.c2_.get() } else { self.g_V_6199.c1_.get() }) }), 1);
                    j_4_9661 = (j_4_9661 + 3);;
                }
                i_5_9654 = i_5_9654 + 1;
            }
        }
        if ((w_6879.get(7) + w_6879.get(2)) > 0.02) {
            k_5_9650 = (w_6879.get(7) + w_6879.get(2));;
            i_6_9655 = 0;;
            'l8: while (i_6_9655 < 2) {
                x_3_9666 = (((((S_6875.t_.get() * (1.2 + (3.0 * w_6879.get(2)))) + ((i_6_9655 * 71) as f64)) + 34.0) % 146.0) - 20.0);;
                y_4_9658 = (vg(&([2.0, 9.0]), i_6_9655) - (i64f(m::round((12.0 * (1.0 - self.f_sm_875(k_5_9650))))) as f64));;
                z_3_9668 = self.g_CLD_6205.get((1 - i_6_9655));;
                j_5_9662 = 0;;
                'l9: while (j_5_9662 < z_3_9668.len()) {
                    c_3_9670 = z_3_9668.get((j_5_9662 + 2));;
                    self.f_out_953_3(((i64f(m::floor(x_3_9666)) as f64) + z_3_9668.get(j_5_9662)), (y_4_9658 + z_3_9668.get((j_5_9662 + 1))), &(if (c_3_9670 == 3.0) { self.g_V_6199.c3_.get() } else { self.g_V_6199.c2_.get() }), 1);
                    j_5_9662 = (j_5_9662 + 3);;
                }
                i_6_9655 = i_6_9655 + 1;
            }
        }
    }

    fn f_lt3_958(&self, c_6901: &Arr<f64>, a_6902: [f64; 3]) -> Arr<f64> {
        return Arr::<f64>::of(vec![m::min(255.0, ((c_6901.get(0) * a_6902[0]) / 255.0)), m::min(255.0, ((c_6901.get(1) * a_6902[1]) / 255.0)), m::min(255.0, ((c_6901.get(2) * a_6902[2]) / 255.0))]);
    }

    fn f_dot_951_4(&self, x_6830: i64, y_6831: i64, c_6832: &Arr<f64>, a_6833: f64) {
        let mut x_6830 = x_6830;
        let mut y_6831 = y_6831;
        let mut q_6834: i64 = 0;
        let mut F_6835: Ta<u8> = <Ta<u8>>::u();
        let mut v_6836: f64 = f64::NAN;
        let mut v_2_9633: f64 = f64::NAN;
        let mut v_3_9634: f64 = f64::NAN;
        x_6830 = (i32i(x_6830) | i32i(0));;
        y_6831 = (i32i(y_6831) | i32i(0));;
        if ((((x_6830 < 0) || (x_6830 > 127)) || (y_6831 < 0)) || (y_6831 > 63)) {
            return;
        }
        q_6834 = (((y_6831 * 128) + x_6830) * 3);
        F_6835 = self.g_fb_5.clone();
        v_6836 = ((F_6835.geti(q_6834) as f64) + ((c_6832.get(0) - (F_6835.geti(q_6834) as f64)) * a_6833));;
        F_6835.set(q_6834, (if (v_6836 > 255.0) { 255.0 } else { v_6836 }));;
        v_2_9633 = ((F_6835.geti((q_6834 + 1)) as f64) + ((c_6832.get(1) - (F_6835.geti((q_6834 + 1)) as f64)) * a_6833));;
        F_6835.set((q_6834 + 1), (if (v_2_9633 > 255.0) { 255.0 } else { v_2_9633 }));;
        v_3_9634 = ((F_6835.geti((q_6834 + 2)) as f64) + ((c_6832.get(2) - (F_6835.geti((q_6834 + 2)) as f64)) * a_6833));;
        F_6835.set((q_6834 + 2), (if (v_3_9634 > 255.0) { 255.0 } else { v_3_9634 }));;
    }

    fn f_out_953_4(&self, x_6843: i64, y_6844: i64, c_6845: &Arr<f64>, a_6846: f64) {
        if ((((x_6843 < 0) || (x_6843 > 127)) || (y_6844 < 0)) || (y_6844 > 25)) {
            return;
        }
        if (self.g_REG_6014.r().geti((((i32i(y_6844) | i32i(0)) * 128) + (i32i(x_6843) | i32i(0)))) == 0) {
            self.f_dot_951_4(x_6843, y_6844, &c_6845, a_6846);
        }
    }

    fn f_dot_951_5(&self, x_6830: f64, y_6831: i64, c_6832: &Arr<f64>, a_6833: f64) {
        let mut x_6830 = x_6830;
        let mut y_6831 = y_6831;
        let mut q_6834: f64 = f64::NAN;
        let mut F_6835: Ta<u8> = <Ta<u8>>::u();
        let mut v_6836: f64 = f64::NAN;
        let mut v_2_9633: f64 = f64::NAN;
        let mut v_3_9634: f64 = f64::NAN;
        x_6830 = ((i32f(x_6830) | i32i(0)) as f64);;
        y_6831 = (i32i(y_6831) | i32i(0));;
        if ((((x_6830 < 0.0) || (x_6830 > 127.0)) || (y_6831 < 0)) || (y_6831 > 63)) {
            return;
        }
        q_6834 = ((((y_6831 * 128) as f64) + x_6830) * 3.0);
        F_6835 = self.g_fb_5.clone();
        v_6836 = ((F_6835.getif(q_6834) as f64) + ((c_6832.get(0) - (F_6835.getif(q_6834) as f64)) * a_6833));;
        F_6835.setf(q_6834, (if (v_6836 > 255.0) { 255.0 } else { v_6836 }));;
        v_2_9633 = ((F_6835.getif((q_6834 + 1.0)) as f64) + ((c_6832.get(1) - (F_6835.getif((q_6834 + 1.0)) as f64)) * a_6833));;
        F_6835.setf((q_6834 + 1.0), (if (v_2_9633 > 255.0) { 255.0 } else { v_2_9633 }));;
        v_3_9634 = ((F_6835.getif((q_6834 + 2.0)) as f64) + ((c_6832.get(2) - (F_6835.getif((q_6834 + 2.0)) as f64)) * a_6833));;
        F_6835.setf((q_6834 + 2.0), (if (v_3_9634 > 255.0) { 255.0 } else { v_3_9634 }));;
    }

    fn f_out_953_5(&self, x_6843: f64, y_6844: i64, c_6845: &Arr<f64>, a_6846: f64) {
        if ((((x_6843 < 0.0) || (x_6843 > 127.0)) || (y_6844 < 0)) || (y_6844 > 25)) {
            return;
        }
        if (self.g_REG_6014.r().geti((((i32i(y_6844) | i32i(0)) * 128) + (i32f(x_6843) | i32i(0)))) == 0) {
            self.f_dot_951_5(x_6843, y_6844, &c_6845, a_6846);
        }
    }

    fn f_garden_957(&self, S_6888: &R<S6>) {
        let l_g_FARH_6202 = self.g_FARH_6202.sl();
        let l_g_FAR2_6203 = self.g_FAR2_6203.sl();
        let mut x_6889: i64 = 0;
        let mut y_6890: i64 = 0;
        let mut i_6891: i64 = 0;
        let mut w_6892: Ta<f64> = <Ta<f64>>::u();
        let mut wh_6893: f64 = f64::NAN;
        let mut am_6894: [f64; 3] = <[f64; 3]>::u();
        let mut hz_6895: f64 = f64::NAN;
        let mut c1_6896: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6897: Arr<f64> = <Arr<f64>>::u();
        let mut t_6898: Arr<f64> = <Arr<f64>>::u();
        let mut sx_6899: i64 = 0;
        let mut wn_6900: f64 = f64::NAN;
        let mut hz_2_9671: f64 = f64::NAN;
        let mut t_2_9672: Arr<f64> = <Arr<f64>>::u();
        let mut c1_2_9673: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9674: f64 = f64::NAN;
        let mut y_2_9675: i64 = 0;
        let mut y_4_9677: i64 = 0;
        let mut sx_2_9678: i64 = 0;
        w_6892 = S_6888.w_.get();
        wh_6893 = self.f_sm_875((S_6888.sn_.get() * 1.4));
        am_6894 = [((self.g_V_6199.A_.r().get(0) * 0.9) + (self.g_V_6199.B_.r().get(0) * 0.5)), ((self.g_V_6199.A_.r().get(1) * 0.9) + (self.g_V_6199.B_.r().get(1) * 0.5)), ((self.g_V_6199.A_.r().get(2) * 0.9) + (self.g_V_6199.B_.r().get(2) * 0.5))];
        hz_6895 = ((((((0.45 + (0.4 * w_6892.get(5))) + (0.5 * w_6892.get(6))) + (0.5 * w_6892.get(8))) + (0.3 * w_6892.get(9))) + (0.25 * w_6892.get(3))) + (0.5 * w_6892.get(4)));
        wn_6900 = self.g_V_6199.fg_.get();
        hz_2_9671 = m::min(0.93, hz_6895);;
        t_6898 = self.f_mx3_876(&self.g_V_6199.s2_.get(), &self.g_V_6199.s0_.get(), (self.g_V_6199.du_.get() * 0.55));;
        c1_6896 = self.f_lt3_958(&self.f_mx3_876(&self.g_FAC_6219, &self.g_K_WHI_6053, (wh_6893 * 0.8)), am_6894);;
        c2_6897 = self.f_mx3_876(&c1_6896, &t_6898, m::min(0.97, (hz_2_9671 + 0.2)));;
        c1_2_9673 = self.f_mx3_876(&c1_6896, &t_6898, m::min(0.95, (hz_2_9671 - 0.15)));;
        x_6889 = 0;;
        'l1: while (x_6889 < 120) {
            y_6890 = l_g_FARH_6202.geti(x_6889);;
            'l2: while (y_6890 < 23) {
                self.f_out_953_4(x_6889, y_6890, &c2_6897, (1.0 - (0.8 * wn_6900)));
                y_6890 = y_6890 + 1;
            }
            y_2_9675 = l_g_FAR2_6203.geti(x_6889);;
            'l3: while (y_2_9675 < 24) {
                self.f_out_953_4(x_6889, y_2_9675, &c1_2_9673, (1.0 - (0.7 * wn_6900)));
                y_2_9675 = y_2_9675 + 1;
            }
            x_6889 = x_6889 + 1;
        }
        i_6891 = 0;;
        'l4: while (i_6891 < 4) {
            x_2_9674 = vg(&([5.0, 21.0, 38.0, 57.0]), i_6891);;
            y_4_9677 = (l_g_FAR2_6203.getif((x_2_9674 + 2.0)) - 1);;
            t_2_9672 = self.f_mx3_876(&self.f_mx3_876(&self.f_lt3_958(&(if (wh_6893 > 0.5) { self.g_K_WHI_6053.clone() } else { self.g_ROFC_6222.clone() }), am_6894), &self.g_V_6199.s2_.get(), m::min(0.9, (hz_2_9671 + 0.1))), &c1_2_9673, (0.45 + (0.4 * self.g_V_6199.du_.get())));;
            sx_6899 = 0;;
            'l5: while (sx_6899 < 5) {
                self.f_out_953_5((x_2_9674 + (sx_6899 as f64)), y_4_9677, &t_2_9672, (1.0 - (wn_6900 * 0.8)));
                sx_6899 = sx_6899 + 1;
            }
            sx_2_9678 = 1;;
            'l6: while (sx_2_9678 < 4) {
                self.f_out_953_5((x_2_9674 + (sx_2_9678 as f64)), (y_4_9677 - 1), &t_2_9672, (1.0 - (wn_6900 * 0.8)));
                sx_2_9678 = sx_2_9678 + 1;
            }
            if ((self.g_V_6199.ni_.get() + (self.g_V_6199.du_.get() * 0.7)) > 0.4) {
                self.f_out_953_5(((x_2_9674 + 1.0) + ((i32i(i_6891) & i32i(1)) as f64)), (y_4_9677 + 1), &self.g_WLT_6129, (((self.g_V_6199.ni_.get() + (self.g_V_6199.du_.get() * 0.6)) * 0.9) * (1.0 - (wn_6900 * 0.5))));
            }
            i_6891 = i_6891 + 1;
        }
    }

    fn f_dot_951_6(&self, x_6830: i64, y_6831: i64, c_6832: &Arr<f64>, a_6833: i64) {
        let mut x_6830 = x_6830;
        let mut y_6831 = y_6831;
        let mut q_6834: i64 = 0;
        let mut F_6835: Ta<u8> = <Ta<u8>>::u();
        let mut v_6836: f64 = f64::NAN;
        let mut v_2_9633: f64 = f64::NAN;
        let mut v_3_9634: f64 = f64::NAN;
        x_6830 = (i32i(x_6830) | i32i(0));;
        y_6831 = (i32i(y_6831) | i32i(0));;
        if ((((x_6830 < 0) || (x_6830 > 127)) || (y_6831 < 0)) || (y_6831 > 63)) {
            return;
        }
        q_6834 = (((y_6831 * 128) + x_6830) * 3);
        F_6835 = self.g_fb_5.clone();
        v_6836 = ((F_6835.geti(q_6834) as f64) + ((c_6832.get(0) - (F_6835.geti(q_6834) as f64)) * (a_6833 as f64)));;
        F_6835.set(q_6834, (if (v_6836 > 255.0) { 255.0 } else { v_6836 }));;
        v_2_9633 = ((F_6835.geti((q_6834 + 1)) as f64) + ((c_6832.get(1) - (F_6835.geti((q_6834 + 1)) as f64)) * (a_6833 as f64)));;
        F_6835.set((q_6834 + 1), (if (v_2_9633 > 255.0) { 255.0 } else { v_2_9633 }));;
        v_3_9634 = ((F_6835.geti((q_6834 + 2)) as f64) + ((c_6832.get(2) - (F_6835.geti((q_6834 + 2)) as f64)) * (a_6833 as f64)));;
        F_6835.set((q_6834 + 2), (if (v_3_9634 > 255.0) { 255.0 } else { v_3_9634 }));;
    }

    fn f_out_953_6(&self, x_6843: i64, y_6844: i64, c_6845: &Arr<f64>, a_6846: i64) {
        if ((((x_6843 < 0) || (x_6843 > 127)) || (y_6844 < 0)) || (y_6844 > 25)) {
            return;
        }
        if (self.g_REG_6014.r().geti((((i32i(y_6844) | i32i(0)) * 128) + (i32i(x_6843) | i32i(0)))) == 0) {
            self.f_dot_951_6(x_6843, y_6844, &c_6845, a_6846);
        }
    }

    fn f_slush_960(&self, S_6915: &R<S6>) {
        let mut x_6916: i64 = 0;
        let mut y_6917: i64 = 0;
        let mut k_6918: f64 = f64::NAN;
        let mut u_6919: f64 = f64::NAN;
        let mut l_6920: f64 = f64::NAN;
        let mut c0_6921: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6922: Arr<f64> = <Arr<f64>>::u();
        let mut i_6923: i64 = 0;
        let mut l_2_9706: f64 = f64::NAN;
        k_6918 = S_6915.w_.r().get(8);
        c0_6921 = self.f_mx3_876(&self.g_V_6199.s1_.get(), &self.g_K_WHI_6053, (0.42 - (0.14 * self.g_V_6199.ni_.get())));
        c1_6922 = self.f_mx3_876(&self.g_V_6199.s2_.get(), &self.g_K_WHI_6053, 0.2);
        x_6916 = 2;;
        'l1: while (x_6916 < 100) {
            i_6923 = 0;;
            'l2: while (self.g_TON_6227.get((i_6923 + 1)) <= (x_6916 as f64)) {
                i_6923 = i_6923 + 1;
            }
            u_6919 = ((S_6915.t_.get() * (0.028 + (0.02 * self.f_hsh_622_0(((i_6923 as f64) * 2.7))))) + self.f_hsh_622_0(((i_6923 as f64) * 4.4)));;
            u_6919 = (u_6919 - (i64f(m::floor(u_6919)) as f64));;
            l_6920 = ((((x_6916 as f64) - self.g_TON_6227.get(i_6923)) + 0.5) / (self.g_TON_6227.get((i_6923 + 1)) - self.g_TON_6227.get(i_6923)));;
            l_2_9706 = (k_6918 * ((2.0 + (2.0 * self.f_nz_879_1(((x_6916 as f64) * 0.3), 9))) + ((((if (u_6919 < 0.8) { (u_6919 * 1.25) } else { ((1.0 - u_6919) * 5.0) }) * (5.0 + (7.0 * self.f_hsh_622_0(((i_6923 as f64) * 3.9))))) * m::sqrt(((4.0 * l_6920) * (1.0 - l_6920)))) * (0.75 + (0.25 * self.f_nz_879_1(((x_6916 as f64) * 0.5), 2))))));;
            y_6917 = 0;;
            'l3: while ((y_6917 as f64) < l_2_9706) {
                self.f_out_953_4(x_6916, y_6917, &(if ((y_6917 as f64) > (l_2_9706 - 1.0)) { c1_6922.clone() } else { c0_6921.clone() }), (if ((y_6917 as f64) > (l_2_9706 - 1.0)) { 0.55 } else { 0.92 }));
                y_6917 = y_6917 + 1;
            }
            x_6916 = x_6916 + 1;
        }
    }

    fn f_falling_959(&self, S_6903: &R<S6>) {
        let mut i_6904: i64 = 0;
        let mut x_6905: f64 = f64::NAN;
        let mut y_6906: f64 = f64::NAN;
        let mut u_6907: f64 = f64::NAN;
        let mut w_6908: Ta<f64> = <Ta<f64>>::u();
        let mut n_6909: f64 = f64::NAN;
        let mut a_6910: f64 = f64::NAN;
        let mut c_6911: Arr<f64> = <Arr<f64>>::u();
        let mut l_6912: f64 = f64::NAN;
        let mut j_6913: i64 = 0;
        let mut q_6914: i64 = 0;
        let mut c_2_9680: Arr<f64> = <Arr<f64>>::u();
        let mut n_2_9681: f64 = f64::NAN;
        let mut n_3_9682: f64 = f64::NAN;
        let mut n_4_9683: f64 = f64::NAN;
        let mut i_2_9684: i64 = 0;
        let mut i_3_9685: i64 = 0;
        let mut i_4_9686: i64 = 0;
        let mut u_3_9688: f64 = f64::NAN;
        let mut u_4_9689: f64 = f64::NAN;
        let mut u_5_9690: f64 = f64::NAN;
        let mut u_6_9691: f64 = f64::NAN;
        let mut y_3_9694: f64 = f64::NAN;
        let mut y_4_9695: f64 = f64::NAN;
        let mut y_5_9696: f64 = f64::NAN;
        let mut x_3_9698: f64 = f64::NAN;
        let mut x_4_9699: f64 = f64::NAN;
        let mut x_5_9700: f64 = f64::NAN;
        w_6908 = S_6903.w_.get();
        c_6911 = self.f_mx3_876(&self.g_V_6199.s2_.get(), &self.g_K_WHI_6053, 0.5);
        n_6909 = ((((w_6908.get(5) * 26.0) + (w_6908.get(6) * 60.0)) + (w_6908.get(11) * 34.0)) + (w_6908.get(8) * 14.0));;
        i_6904 = 0;;
        'l1: while ((i_6904 as f64) < n_6909) {
            u_6907 = (((S_6903.t_.get() * (1.9 + (0.5 * self.f_hsh_622_1(i_6904)))) * (1.0 + (0.4 * w_6908.get(6)))) + self.f_hsh_622_0(((i_6904 as f64) * 3.7)));;
            u_6907 = (u_6907 - (i64f(m::floor(u_6907)) as f64));;
            a_6910 = (if ((i_6904 as f64) > (n_6909 - 1.0)) { (n_6909 - (i_6904 as f64)) } else { 1.0 });;
            y_6906 = ((u_6907 * 30.0) - 5.0);;
            x_6905 = (((self.f_hsh_622_0(((i_6904 as f64) * 1.9)) * 104.0) - ((w_6908.get(11) * 16.0) * u_6907)) + (w_6908.get(11) * 12.0));;
            l_6912 = (3.0 + (3.0 * w_6908.get(6)));;
            j_6913 = 0;
            'l2: while ((j_6913 as f64) < l_6912) {
                self.f_out_953_4(i64f(m::floor((x_6905 - (((j_6913 as f64) * (-0.45)) * w_6908.get(11))))), i64f(m::floor((y_6906 - (j_6913 as f64)))), &c_6911, (a_6910 * 0.38));
                j_6913 = j_6913 + 1;
            }
            i_6904 = i_6904 + 1;
        }
        n_2_9681 = ((w_6908.get(9) * 40.0) + (w_6908.get(8) * 16.0));;
        i_2_9684 = 0;;
        'l3: while ((i_2_9684 as f64) < n_2_9681) {
            u_3_9688 = (((S_6903.t_.get() * (0.16 + (0.1 * self.f_hsh_622_0(((i_2_9684 as f64) * 2.2))))) * (1.0 + w_6908.get(8))) + self.f_hsh_622_0(((i_2_9684 as f64) * 5.3)));;
            u_3_9688 = (u_3_9688 - (i64f(m::floor(u_3_9688)) as f64));;
            x_3_9698 = ((self.f_hsh_622_0(((i_2_9684 as f64) * 7.9)) * 104.0) + (3.0 * m::sin(((S_6903.t_.get() * 0.7) + (i_2_9684 as f64)))));;
            y_3_9694 = (u_3_9688 * 25.0);;
            self.f_out_953_4(i64f(m::floor(x_3_9698)), i64f(m::floor(y_3_9694)), &self.g_K_WHI_6053, 0.95);
            if ((i_2_9684 % 3) == 0) {
                self.f_out_953_4((i64f(m::floor(x_3_9698)) + 1), i64f(m::floor(y_3_9694)), &self.g_K_WHI_6053, 0.8);
            }
            i_2_9684 = i_2_9684 + 1;
        }
        n_3_9682 = (w_6908.get(7) * 26.0);;
        i_3_9685 = 0;;
        'l4: while ((i_3_9685 as f64) < n_3_9682) {
            u_4_9689 = ((S_6903.t_.get() * (1.5 + (0.4 * self.f_hsh_622_1(i_3_9685)))) + self.f_hsh_622_0(((i_3_9685 as f64) * 3.1)));;
            u_4_9689 = (u_4_9689 - (i64f(m::floor(u_4_9689)) as f64));;
            x_4_9699 = (self.f_hsh_622_0(((i_3_9685 as f64) * 4.7)) * 104.0);;
            y_4_9695 = ((u_4_9689 * 27.0) - 2.0);;
            self.f_out_953_6(i64f(m::floor(x_4_9699)), i64f(m::floor(y_4_9695)), &self.g_K_WHI_6053, 1);
            self.f_out_953_4(i64f(m::floor(x_4_9699)), (i64f(m::floor(y_4_9695)) - 1), &self.g_K_WHI_6053, 0.5);
            i_3_9685 = i_3_9685 + 1;
        }
        n_4_9683 = (((w_6908.get(5) * 13.0) + (w_6908.get(6) * 22.0)) + (w_6908.get(11) * 12.0));;
        c_2_9680 = self.f_mx3_876(&self.g_V_6199.s2_.get(), &self.g_K_WHI_6053, 0.75);;
        i_4_9686 = 0;;
        'l5: while ((i_4_9686 as f64) < n_4_9683) {
            u_5_9690 = (((S_6903.t_.get() * (0.1 + (0.12 * self.f_hsh_622_1((i_4_9686 * 2))))) * (1.0 + w_6908.get(6))) + self.f_hsh_622_0(((i_4_9686 as f64) * 9.1)));;
            u_5_9690 = (u_5_9690 - (i64f(m::floor(u_5_9690)) as f64));;
            u_6_9691 = (if (u_5_9690 < 0.3) { (u_5_9690 * 0.3) } else { (0.09 + ((u_5_9690 - 0.3) * 1.35)) });;
            x_5_9700 = ((3.0 + (self.f_hsh_622_0(((i_4_9686 as f64) * 6.1)) * 90.0)) + m::sin(((u_6_9691 * 11.0) + (i_4_9686 as f64))));;
            y_5_9696 = (u_6_9691 * 23.0);;
            q_6914 = 0;
            'l6: while (q_6914 < 5) {
                self.f_out_953_4(i64f(m::floor(x_5_9700)), (i64f(m::floor(y_5_9696)) - q_6914), &c_2_9680, (if (q_6914 != 0) { (0.4 - ((q_6914 as f64) * 0.07)) } else { 0.9 }));
                q_6914 = q_6914 + 1;
            }
            i_4_9686 = i_4_9686 + 1;
        }
        if (w_6908.get(8) > 0.02) {
            self.f_slush_960(&S_6903);
        }
    }

    fn f_nz_879_2(&self, x_6301: i64, y_6302: f64) -> f64 {
        let mut X_6303: i64 = 0;
        let mut Y_6304: i64 = 0;
        let mut u_6305: i64 = 0;
        let mut v_6306: f64 = f64::NAN;
        let mut a_6307: f64 = f64::NAN;
        let mut b_6308: f64 = f64::NAN;
        let mut c_6309: f64 = f64::NAN;
        let mut d_6310: f64 = f64::NAN;
        let mut u_2_9387: i64 = 0;
        let mut v_2_9388: f64 = f64::NAN;
        X_6303 = x_6301;
        Y_6304 = i64f(m::floor(y_6302));
        u_6305 = (x_6301 - X_6303);
        v_6306 = (y_6302 - (Y_6304 as f64));
        u_2_9387 = ((u_6305 * u_6305) * (3 - (2 * u_6305)));;
        v_2_9388 = ((v_6306 * v_6306) * (3.0 - (2.0 * v_6306)));;
        a_6307 = self.f_h2_878_0(X_6303, Y_6304);
        b_6308 = self.f_h2_878_0((X_6303 + 1), Y_6304);
        c_6309 = self.f_h2_878_0(X_6303, (Y_6304 + 1));
        d_6310 = self.f_h2_878_0((X_6303 + 1), (Y_6304 + 1));
        return (((a_6307 + ((b_6308 - a_6307) * (u_2_9387 as f64))) + ((c_6309 - a_6307) * v_2_9388)) + (((((a_6307 - b_6308) - c_6309) + d_6310) * (u_2_9387 as f64)) * v_2_9388));
    }

    fn f_windowFrame_961(&self, S_6924: &R<S6>) {
        let mut x_6925: i64 = 0;
        let mut y_6926: i64 = 0;
        let mut k_6927: f64 = f64::NAN;
        let mut c_6928: Arr<f64> = <Arr<f64>>::u();
        let mut d_6929: Arr<f64> = <Arr<f64>>::u();
        let mut s_6930: f64 = f64::NAN;
        let mut i_6931: i64 = 0;
        let mut w_6932: Ta<f64> = <Ta<f64>>::u();
        let mut e_6933: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9709: i64 = 0;
        let mut d_2_9710: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9711: i64 = 0;
        let mut y_3_9712: i64 = 0;
        let mut y_4_9713: i64 = 0;
        let mut x_3_9715: i64 = 0;
        let mut x_4_9716: i64 = 0;
        let mut x_5_9717: i64 = 0;
        let mut x_6_9718: i64 = 0;
        let mut k_2_9719: f64 = f64::NAN;
        let mut s_3_9721: f64 = f64::NAN;
        w_6932 = S_6924.w_.get();
        c_6928 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
        i_6931 = 0;;
        'l1: while (i_6931 < 3) {
            c_6928.set(i_6931, m::min(255.0, ((vg(&self.g_FRC_6221, i_6931) * (((self.g_V_6199.A_.r().get(i_6931) * 1.42) + (vg(&self.g_V_6199.L_.get(), i_6931) * 0.07)) + (self.g_V_6199.B_.r().get(i_6931) * 0.3))) / 255.0)));;
            i_6931 = i_6931 + 1;
        }
        d_6929 = self.f_mx3_876(&c_6928, &self.g_NAV_6119, 0.3);;
        e_6933 = self.f_mx3_876(&c_6928, &self.g_NAV_6119, 0.55);;
        y_6926 = 0;;
        'l2: while (y_6926 < 25) {
            self.f_out_953_6(0, y_6926, &c_6928, 1);
            self.f_out_953_6(1, y_6926, &c_6928, 1);
            self.f_out_953_6(2, y_6926, &d_6929, 1);
            self.f_out_953_6(64, y_6926, &d_6929, 1);
            self.f_out_953_6(65, y_6926, &c_6928, 1);
            self.f_out_953_6(66, y_6926, &c_6928, 1);
            self.f_out_953_6(67, y_6926, &c_6928, 1);
            self.f_out_953_6(68, y_6926, &d_6929, 1);
            self.f_out_953_6(119, y_6926, &d_6929, 1);
            self.f_out_953_6(120, y_6926, &c_6928, 1);
            self.f_out_953_6(121, y_6926, &c_6928, 1);
            x_6925 = 122;;
            'l3: while (x_6925 < 128) {
                self.f_out_953_6(x_6925, y_6926, &d_6929, 1);
                x_6925 = x_6925 + 1;
            }
            y_6926 = y_6926 + 1;
        }
        x_3_9715 = 0;;
        'l4: while (x_3_9715 < 122) {
            self.f_out_953_6(x_3_9715, 0, &c_6928, 1);
            self.f_out_953_6(x_3_9715, 1, &d_6929, 1);
            x_3_9715 = x_3_9715 + 1;
        }
        k_6927 = w_6932.get(6);;
        if (k_6927 > 0.02) {
            x_4_9716 = 0;;
            'l5: while (x_4_9716 < 3) {
                y_2_9711 = 0;;
                'l6: while (y_2_9711 < 16) {
                    s_6930 = self.f_nz_879_2(((x_4_9716 * 9) + 2), (((y_2_9711 as f64) * 0.32) - (S_6924.t_.get() * 9.0)));;
                    i_2_9709 = (if (x_4_9716 == 0) { 58 } else { (if (x_4_9716 == 1) { 76 } else { 30 }) });;
                    if (s_6930 > 0.3) {
                        self.f_out_953_4(i_2_9709, y_2_9711, &self.g_K_WHI_6053, (k_6927 * 0.55));
                    }
                    if (s_6930 > 0.45) {
                        self.f_out_953_4((i_2_9709 + 1), y_2_9711, &self.g_K_WHI_6053, (k_6927 * 0.38));
                    }
                    y_2_9711 = y_2_9711 + 1;
                }
                x_4_9716 = x_4_9716 + 1;
            }
        }
        d_2_9710 = self.f_mx3_876(&c_6928, &self.g_NAV_6119, 0.3);;
        s_3_9721 = self.f_sm_875(((S_6924.sn_.get() * 1.2) - 0.1));;
        x_5_9717 = 3;;
        'l7: while (x_5_9717 < 118) {
            'c7: {
                if ((x_5_9717 > 63) && (x_5_9717 < 69)) {
                    break 'c7;
                }
                k_2_9719 = (((s_3_9721 * ((3.2 + (2.0 * self.f_nz_879_1(((x_5_9717 as f64) * 0.13), 5))) + (if (x_5_9717 < 14) { (((14 - x_5_9717) as f64) * 0.2) } else { 0.0 }))) + (self.f_sm_875((S_6924.hh_.get() * 1.4)) * 1.3)) + (S_6924.sl_.get() * 1.6));;
                y_3_9712 = 0;;
                'l8: while (((y_3_9712 as f64) + (self.f_h2_878_0(x_5_9717, 3) * 0.95)) < k_2_9719) {
                    self.f_out_953_6(x_5_9717, (14 - y_3_9712), &(if ((y_3_9712 as f64) > (k_2_9719 - 1.3)) { self.g_K_WHI_6053.clone() } else { self.f_mx3_876(&self.g_SLU_6228.get(1), &self.g_V_6199.s1_.get(), 0.2) }), 1);
                    y_3_9712 = y_3_9712 + 1;
                }
            }
            x_5_9717 = x_5_9717 + 1;
        }
        x_6_9718 = 0;;
        'l9: while (x_6_9718 < 122) {
            self.f_out_953_6(x_6_9718, 15, &d_2_9710, 1);
            self.f_out_953_6(x_6_9718, 16, &c_6928, 1);
            self.f_out_953_6(x_6_9718, 17, &c_6928, 1);
            self.f_out_953_6(x_6_9718, 18, &c_6928, 1);
            y_4_9713 = 19;;
            'l10: while (y_4_9713 < 25) {
                self.f_out_953_6(x_6_9718, y_4_9713, &(if (y_4_9713 == 19) { e_6933.clone() } else { d_2_9710.clone() }), 1);
                y_4_9713 = y_4_9713 + 1;
            }
            x_6_9718 = x_6_9718 + 1;
        }
    }

    fn f_groundLight_962(&self, S_6934: &R<S6>) {
        let l_g_CLT_6231 = self.g_CLT_6231.sl();
        let l_g_SWB_6234 = self.g_SWB_6234.sl();
        let mut p_6935: i64 = 0;
        let mut q_6936: i64 = 0;
        let mut F_6937: Ta<u8> = <Ta<u8>>::u();
        let mut a_6938: f64 = f64::NAN;
        let mut s_6939: f64 = f64::NAN;
        let mut l_6940: f64 = f64::NAN;
        let mut r_6941: f64 = f64::NAN;
        let mut g_6942: f64 = f64::NAN;
        let mut b_6943: f64 = f64::NAN;
        let mut k_6944: f64 = f64::NAN;
        let mut n_6945: f64 = f64::NAN;
        let mut A_6946: Arr<f64> = <Arr<f64>>::u();
        let mut B_6947: Arr<f64> = <Arr<f64>>::u();
        let mut L_6948: [f64; 3] = <[f64; 3]>::u();
        let mut d_6949: f64 = f64::NAN;
        let mut e_6950: f64 = f64::NAN;
        let mut m_6951: f64 = f64::NAN;
        let mut ar_6952: f64 = f64::NAN;
        let mut ag_6953: f64 = f64::NAN;
        let mut ab_6954: f64 = f64::NAN;
        let mut br_6955: f64 = f64::NAN;
        let mut bg_6956: f64 = f64::NAN;
        let mut bb_6957: f64 = f64::NAN;
        let mut lr_6958: f64 = f64::NAN;
        let mut lg_6959: f64 = f64::NAN;
        let mut lb_6960: f64 = f64::NAN;
        let mut w_6961: Ta<f64> = <Ta<f64>>::u();
        let mut par_6962: f64 = f64::NAN;
        let mut wl_6963: f64 = f64::NAN;
        let mut sn_6964: f64 = f64::NAN;
        let mut sl_6965: f64 = f64::NAN;
        let mut hh_6966: f64 = f64::NAN;
        let mut cov_6967: f64 = f64::NAN;
        let mut i_6968: i64 = 0;
        let mut wr_6969: f64 = f64::NAN;
        let mut wg_6970: f64 = f64::NAN;
        let mut wb_6971: f64 = f64::NAN;
        let mut x_6972: i64 = 0;
        let mut y_6973: i64 = 0;
        let mut wv_6975: f64 = f64::NAN;
        let mut ho_6976: f64 = f64::NAN;
        let mut dwn_6977: f64 = f64::NAN;
        let mut rnn_6978: f64 = f64::NAN;
        let mut sr_6979: f64 = f64::NAN;
        let mut sg_6980: f64 = f64::NAN;
        let mut sb_6981: f64 = f64::NAN;
        let mut gl_6982: f64 = f64::NAN;
        let mut i_3_9723: i64 = 0;
        let mut i_4_9724: f64 = f64::NAN;
        let mut k_3_9729: f64 = f64::NAN;
        let mut k_4_9730: f64 = f64::NAN;
        let mut k_5_9731: f64 = f64::NAN;
        let mut k_6_9732: f64 = f64::NAN;
        let mut k_7_9733: f64 = f64::NAN;
        let mut k_8_9734: f64 = f64::NAN;
        let mut k_9_9735: f64 = f64::NAN;
        F_6937 = self.g_fb_5.clone();
        A_6946 = self.g_V_6199.A_.get();
        B_6947 = self.g_V_6199.B_.get();
        L_6948 = self.g_V_6199.L_.get();
        d_6949 = self.g_V_6199.dy_.get();
        e_6950 = self.g_V_6199.du_.get();
        m_6951 = self.g_V_6199.ni_.get();
        ar_6952 = (A_6946.get(0) / 255.0);
        ag_6953 = (A_6946.get(1) / 255.0);
        ab_6954 = (A_6946.get(2) / 255.0);
        br_6955 = (B_6947.get(0) / 255.0);
        bg_6956 = (B_6947.get(1) / 255.0);
        bb_6957 = (B_6947.get(2) / 255.0);
        lr_6958 = (L_6948[0] / 255.0);
        lg_6959 = (L_6948[1] / 255.0);
        lb_6960 = (L_6948[2] / 255.0);
        w_6961 = S_6934.w_.get();
        par_6962 = w_6961.get(1);
        wl_6963 = (S_6934.wl_.get() * ((self.g_V_6199.dy_.get() + (0.7 * self.g_V_6199.du_.get())) + (0.55 * self.g_V_6199.ni_.get())));
        sn_6964 = S_6934.sn_.get();
        sl_6965 = S_6934.sl_.get();
        hh_6966 = S_6934.hh_.get();
        wr_6969 = self.g_V_6199.wn_.r().get(0);
        wg_6970 = self.g_V_6199.wn_.r().get(1);
        wb_6971 = self.g_V_6199.wn_.r().get(2);
        ho_6976 = self.g_V_6199.lm_.get();
        dwn_6977 = (wl_6963 * (w_6961.get(6) + (w_6961.get(11) * 0.6)));
        rnn_6978 = ((wl_6963 * 1.8) * (((w_6961.get(5) + (w_6961.get(8) * 0.8)) + (w_6961.get(11) * 0.3)) + w_6961.get(7)));
        sr_6979 = (self.g_V_6199.s1_.r().get(0) * 0.2);
        sg_6980 = (self.g_V_6199.s1_.r().get(1) * 0.2);
        sb_6981 = (self.g_V_6199.s1_.r().get(2) * 0.2);
        gl_6982 = (0.8 * wl_6963);
        if (par_6962 > 0.01) {
            i_6968 = 0;;
            'l1: while (i_6968 < 256) {
                { let t0 = i_6968; let t1 = (1.0 - ((par_6962 * 0.85) * (1.0 - self.f_cloudAt_938(&S_6934, (((i_6968 - 100) as f64) / 0.9), 0.0)))); l_g_CLT_6231.set(t0, t1); };
                i_6968 = i_6968 + 1;
            }
        }
        p_6935 = 0;;
        'l2: while (p_6935 < 8192) {
            'c2: {
                if (self.g_REG_6014.r().geti(p_6935) != 1) {
                    break 'c2;
                }
                q_6936 = (p_6935 * 3);;
                s_6939 = (((self.g_SHD_6016.r().get(q_6936) * d_6949) + (self.g_SHD_6016.r().get((q_6936 + 1)) * e_6950)) + (self.g_SHD_6016.r().get((q_6936 + 2)) * m_6951));;
                a_6938 = self.g_SKY__6017.r().get(p_6935);;
                if (par_6962 > 0.01) {
                    i_3_9723 = (i32i((i64f(m::floor(((self.g_WXM_6023.r().get(p_6935) * 0.9) + (self.g_WZM_6025.r().get(p_6935) * 0.55)))) + 100)) & i32i(255));;
                    k_6944 = l_g_CLT_6231.get(i_3_9723);;
                    s_6939 = (s_6939 * k_6944);;
                    a_6938 = (a_6938 * (0.9 + (0.1 * k_6944)));;
                }
                if (wl_6963 > 0.01) {
                    x_6972 = (i32i(p_6935) & i32i(127));;
                    y_6973 = (i32i(p_6935) >> (7 & 31));;
                    wv_6975 = self.g_FLOWM_6233.r().get((i32i(i32i((i32f(((y_6973 as f64) - S_6934.fy_.get())) & i32i(127))) << (7 & 31)) + (i32i((x_6972 + l_g_SWB_6234.geti(y_6973))) & i32i(127))));;
                    k_3_9729 = ((1.0 + ((dwn_6977 * (wv_6975 - 0.42)) * 0.52)) + (rnn_6978 * (if (wv_6975 > 0.9) { 0.3 } else { (if (wv_6975 > 0.7) { 0.13 } else { (-0.06) }) })));;
                    a_6938 = (a_6938 * k_3_9729);;
                    s_6939 = (s_6939 * k_3_9729);;
                }
                l_6940 = (if (self.g_LVA_6027.r().get(p_6935) > 0.0) { (self.g_LVA_6027.r().get(p_6935) * S_6934.lamp_.r().get(self.g_LID_6026.r().geti(p_6935))) } else { 0.0 });;
                r_6941 = self.g_ALB_6015.r().get(q_6936);;
                g_6942 = self.g_ALB_6015.r().get((q_6936 + 1));;
                b_6943 = self.g_ALB_6015.r().get((q_6936 + 2));;
                if (((e_6950 > 0.0) && (g_6942 > r_6941)) && (g_6942 > b_6943)) {
                    k_4_9730 = (m::min(1.0, ((g_6942 - m::max(r_6941, b_6943)) / 40.0)) * e_6950);;
                    b_6943 = (b_6943 + (62.0 * k_4_9730));;
                    r_6941 = (r_6941 - (22.0 * k_4_9730));;
                }
                cov_6967 = self.g_SNW_6019.r().get(p_6935);;
                if ((cov_6967 > 0.15) && (((sn_6964 > 0.01) || (sl_6965 > 0.01)) || (hh_6966 > 0.01))) {
                    n_6945 = self.g_SNR_6031.r().get(p_6935);;
                    k_5_9731 = (((sn_6964 * 1.35) - n_6945) * 4.0);;
                    k_6_9732 = (if (k_5_9731 < 0.0) { 0.0 } else { (if (k_5_9731 > 1.0) { 1.0 } else { k_5_9731 }) });;
                    i_4_9724 = (((sl_6965 * 0.85) - n_6945) * 5.0);;
                    if (i_4_9724 > 0.75) {
                        i_4_9724 = 0.75;;
                    }
                    if (i_4_9724 > k_6_9732) {
                        k_7_9733 = i_4_9724;;
                        r_6941 = (r_6941 + (((212.0 - r_6941) * k_7_9733) * cov_6967));;
                        g_6942 = (g_6942 + (((220.0 - g_6942) * k_7_9733) * cov_6967));;
                        b_6943 = (b_6943 + (((232.0 - b_6943) * k_7_9733) * cov_6967));;
                    } else {
                        k_6_9732 = (k_6_9732 * cov_6967);;
                        r_6941 = (r_6941 + ((246.0 - r_6941) * k_6_9732));;
                        g_6942 = (g_6942 + ((250.0 - g_6942) * k_6_9732));;
                        b_6943 = (b_6943 + ((255.0 - b_6943) * k_6_9732));;
                    }
                    if ((hh_6966 > 0.01) && (self.g_HLM_6235.r().get(p_6935) < (hh_6966 * 0.2))) {
                        r_6941 = 250.0;;
                        g_6942 = 252.0;;
                        b_6943 = 255.0;;
                    }
                }
                if (self.g_WIW_6022.r().get(p_6935) > 0.0) {
                    k_8_9734 = (S_6934.win_.r().get(self.g_WID_6021.r().geti(p_6935)) * self.g_WIW_6022.r().get(p_6935));;
                    if (k_8_9734 > 0.0) {
                        F_6937.set(q_6936, m::min(255.0, (((r_6941 * ((ar_6952 * a_6938) + (br_6955 * s_6939))) * (1.0 - k_8_9734)) + ((255.0 * k_8_9734) * ho_6976))));;
                        F_6937.set((q_6936 + 1), m::min(255.0, (((g_6942 * ((ag_6953 * a_6938) + (bg_6956 * s_6939))) * (1.0 - k_8_9734)) + ((206.0 * k_8_9734) * ho_6976))));;
                        F_6937.set((q_6936 + 2), m::min(255.0, (((b_6943 * ((ab_6954 * a_6938) + (bb_6957 * s_6939))) * (1.0 - k_8_9734)) + ((110.0 * k_8_9734) * ho_6976))));;
                        break 'c2;
                    }
                }
                r_6941 = (r_6941 * (((ar_6952 * a_6938) + (br_6955 * s_6939)) + (lr_6958 * l_6940)));;
                g_6942 = (g_6942 * (((ag_6953 * a_6938) + (bg_6956 * s_6939)) + (lg_6959 * l_6940)));;
                b_6943 = (b_6943 * (((ab_6954 * a_6938) + (bb_6957 * s_6939)) + (lb_6960 * l_6940)));;
                k_9_9735 = (self.g_RFW_6028.r().get(p_6935) * gl_6982);;
                if (k_9_9735 > 0.0) {
                    r_6941 = (r_6941 + (((k_9_9735 * sr_6979) * 2.0) + (((k_9_9735 * lr_6958) * l_6940) * 90.0)));;
                    g_6942 = (g_6942 + (((k_9_9735 * sg_6980) * 2.0) + (((k_9_9735 * lg_6959) * l_6940) * 80.0)));;
                    b_6943 = (b_6943 + (((k_9_9735 * sb_6981) * 2.0) + (((k_9_9735 * lb_6960) * l_6940) * 50.0)));;
                }
                F_6937.set(q_6936, (if (r_6941 > 255.0) { 255.0 } else { r_6941 }));;
                F_6937.set((q_6936 + 1), (if (g_6942 > 255.0) { 255.0 } else { g_6942 }));;
                F_6937.set((q_6936 + 2), (if (b_6943 > 255.0) { 255.0 } else { b_6943 }));;
            }
            p_6935 = p_6935 + 1;
        }
    }

    fn f_river_965(&self, S_6994: &R<S6>) {
        let mut i_6995: i64 = 0;
        let mut p_6996: i64 = 0;
        let mut q_6997: i64 = 0;
        let mut F_6998: Ta<u8> = <Ta<u8>>::u();
        let mut x_6999: f64 = f64::NAN;
        let mut z_7000: f64 = f64::NAN;
        let mut a_7001: f64 = f64::NAN;
        let mut k_7002: f64 = f64::NAN;
        let mut wi_7003: f64 = f64::NAN;
        let mut c_7004: Arr<f64> = <Arr<f64>>::u();
        let mut d_7005: Arr<f64> = <Arr<f64>>::u();
        let mut sp_7006: f64 = f64::NAN;
        let mut gl_7007: f64 = f64::NAN;
        let mut l_7008: f64 = f64::NAN;
        let mut cl_7009: f64 = f64::NAN;
        let mut k_2_9760: f64 = f64::NAN;
        F_6998 = self.g_fb_5.clone();
        wi_7003 = m::min(1.3, S_6994.wi_.get());
        c_7004 = self.g_V_6199.s2_.get();
        d_7005 = self.g_V_6199.s0_.get();
        sp_7006 = S_6994.run_.get();
        gl_7007 = (0.35 + (0.4 * m::min(1.0, wi_7003)));
        l_7008 = (((self.g_V_6199.du_.get() * 1.1) + (self.g_V_6199.ni_.get() * 0.8)) + (self.g_V_6199.dy_.get() * 0.7));
        cl_7009 = self.g_V_6199.clr_.get();
        i_6995 = 0;;
        'l1: while (i_6995 < self.g_RIVP_6236.r().len()) {
            p_6996 = self.g_RIVP_6236.r().geti(i_6995);;
            q_6997 = (p_6996 * 3);;
            x_6999 = self.g_WXM_6023.r().get(p_6996);;
            z_7000 = self.g_WZM_6025.r().get(p_6996);;
            a_7001 = self.f_nz_879_0((((x_6999 * 0.2) + (z_7000 * 0.1)) + ((sp_7006 * 0.3) * wi_7003)), ((z_7000 * (0.42 + (0.25 * wi_7003))) + (sp_7006 * 0.8)));;
            k_7002 = (if (a_7001 > 0.66) { 0.85 } else { (if (a_7001 > 0.55) { 0.4 } else { (if (a_7001 < 0.3) { (-0.22) } else { 0.0 }) }) });;
            k_7002 = (k_7002 * self.g_RVM_6030.r().get(p_6996));;
            if (k_7002 > 0.0) {
                k_7002 = (k_7002 * gl_7007);;
                { let t0 = q_6997; let t1 = F_6998.geti(t0); let t2 = ((t1 as f64) + ((c_7004.get(0) - (F_6998.geti(q_6997) as f64)) * k_7002)); F_6998.set(t0, t2);  };
                { let t3 = (q_6997 + 1); let t4 = F_6998.geti(t3); let t5 = ((t4 as f64) + ((c_7004.get(1) - (F_6998.geti((q_6997 + 1)) as f64)) * k_7002)); F_6998.set(t3, t5);  };
                { let t6 = (q_6997 + 2); let t7 = F_6998.geti(t6); let t8 = ((t7 as f64) + ((c_7004.get(2) - (F_6998.geti((q_6997 + 2)) as f64)) * k_7002)); F_6998.set(t6, t8);  };
                if ((a_7001 > 0.7) && (cl_7009 > 0.3)) {
                    k_2_9760 = (((self.g_RVM_6030.r().get(p_6996) * l_7008) * cl_7009) * 0.55);;
                    F_6998.set(q_6997, m::min(255.0, ((F_6998.geti(q_6997) as f64) + (self.g_V_6199.B_.r().get(0) * k_2_9760))));;
                    F_6998.set((q_6997 + 1), m::min(255.0, ((F_6998.geti((q_6997 + 1)) as f64) + (self.g_V_6199.B_.r().get(1) * k_2_9760))));;
                    F_6998.set((q_6997 + 2), m::min(255.0, ((F_6998.geti((q_6997 + 2)) as f64) + (self.g_V_6199.B_.r().get(2) * k_2_9760))));;
                }
            } else {
                if (k_7002 < 0.0) {
                    { let t9 = q_6997; let t10 = F_6998.geti(t9); let t11 = ((t10 as f64) * (1.0 + k_7002)); F_6998.set(t9, t11);  };
                    { let t12 = (q_6997 + 1); let t13 = F_6998.geti(t12); let t14 = ((t13 as f64) * (1.0 + k_7002)); F_6998.set(t12, t14);  };
                    { let t15 = (q_6997 + 2); let t16 = F_6998.geti(t15); let t17 = ((t16 as f64) * (1.0 + (k_7002 * 0.6))); F_6998.set(t15, t17);  };
                }
            }
            i_6995 = i_6995 + 1;
        }
    }

    fn f_mist_967(&self, S_7013: &R<S6>) {
        let mut p_7014: i64 = 0;
        let mut q_7015: i64 = 0;
        let mut F_7016: Ta<u8> = <Ta<u8>>::u();
        let mut k_7017: f64 = f64::NAN;
        let mut a_7018: f64 = f64::NAN;
        let mut c_7019: Arr<f64> = <Arr<f64>>::u();
        let mut t_7020: f64 = f64::NAN;
        let mut a_2_9763: f64 = f64::NAN;
        F_7016 = self.g_fb_5.clone();
        k_7017 = self.g_V_6199.fg_.get();
        c_7019 = self.g_V_6199.fc_.get();
        t_7020 = S_7013.t_.get();
        if (k_7017 < 0.01) {
            return;
        }
        p_7014 = 0;;
        'l1: while (p_7014 < 8192) {
            'c1: {
                q_7015 = (p_7014 * 3);;
                if (self.g_REG_6014.r().geti(p_7014) != 1) {
                    break 'c1;
                }
                a_7018 = self.g_CTX_6201.r().get((((i32i(((i32i(p_7014) >> (7 & 31)) * 26)) >> (6 & 31)) * 256) + (i32i(((i32i(p_7014) & i32i(127)) + (i32f((t_7020 * 2.4)) | i32i(0)))) & i32i(255))));;
                a_2_9763 = (self.g_FOGM_6243.r().get(p_7014) * (1.05 + (if (a_7018 > 0.6) { 0.28 } else { (if (a_7018 > 0.5) { 0.1 } else { (if (a_7018 > 0.4) { (-0.08) } else { (-0.3) }) }) })));;
                if (a_2_9763 > 0.96) {
                    a_2_9763 = 0.96;;
                }
                a_2_9763 = (a_2_9763 * k_7017);;
                { let t0 = q_7015; let t1 = F_7016.geti(t0); let t2 = ((t1 as f64) + ((c_7019.get(0) - (F_7016.geti(q_7015) as f64)) * a_2_9763)); F_7016.set(t0, t2);  };
                { let t3 = (q_7015 + 1); let t4 = F_7016.geti(t3); let t5 = ((t4 as f64) + ((c_7019.get(1) - (F_7016.geti((q_7015 + 1)) as f64)) * a_2_9763)); F_7016.set(t3, t5);  };
                { let t6 = (q_7015 + 2); let t7 = F_7016.geti(t6); let t8 = ((t7 as f64) + ((c_7019.get(2) - (F_7016.geti((q_7015 + 2)) as f64)) * a_2_9763)); F_7016.set(t6, t8);  };
            }
            p_7014 = p_7014 + 1;
        }
    }

    fn f_dot_951_7(&self, x_6830: i64, y_6831: i64, c_6832: [f64; 3], a_6833: i64) {
        let mut x_6830 = x_6830;
        let mut y_6831 = y_6831;
        let mut q_6834: i64 = 0;
        let mut F_6835: Ta<u8> = <Ta<u8>>::u();
        let mut v_6836: f64 = f64::NAN;
        let mut v_2_9633: f64 = f64::NAN;
        let mut v_3_9634: f64 = f64::NAN;
        x_6830 = (i32i(x_6830) | i32i(0));;
        y_6831 = (i32i(y_6831) | i32i(0));;
        if ((((x_6830 < 0) || (x_6830 > 127)) || (y_6831 < 0)) || (y_6831 > 63)) {
            return;
        }
        q_6834 = (((y_6831 * 128) + x_6830) * 3);
        F_6835 = self.g_fb_5.clone();
        v_6836 = ((F_6835.geti(q_6834) as f64) + ((c_6832[0] - (F_6835.geti(q_6834) as f64)) * (a_6833 as f64)));;
        F_6835.set(q_6834, (if (v_6836 > 255.0) { 255.0 } else { v_6836 }));;
        v_2_9633 = ((F_6835.geti((q_6834 + 1)) as f64) + ((c_6832[1] - (F_6835.geti((q_6834 + 1)) as f64)) * (a_6833 as f64)));;
        F_6835.set((q_6834 + 1), (if (v_2_9633 > 255.0) { 255.0 } else { v_2_9633 }));;
        v_3_9634 = ((F_6835.geti((q_6834 + 2)) as f64) + ((c_6832[2] - (F_6835.geti((q_6834 + 2)) as f64)) * (a_6833 as f64)));;
        F_6835.set((q_6834 + 2), (if (v_3_9634 > 255.0) { 255.0 } else { v_3_9634 }));;
    }

    fn f_spx_994_0(&self, x_7220: i64, y_7221: i64, c_7222: &Arr<f64>, k_7223: f64) {
        self.f_dot_951_7(x_7220, y_7221, [m::min(255.0, ((((c_7222.get(0) * ((self.g_V_6199.A_.r().get(0) * 0.85) + (self.g_V_6199.B_.r().get(0) * 0.55))) * k_7223) / 255.0) + (self.g_V_6199.L_.get()[0] * 0.06))), m::min(255.0, ((((c_7222.get(1) * ((self.g_V_6199.A_.r().get(1) * 0.85) + (self.g_V_6199.B_.r().get(1) * 0.55))) * k_7223) / 255.0) + (self.g_V_6199.L_.get()[1] * 0.06))), m::min(255.0, ((((c_7222.get(2) * ((self.g_V_6199.A_.r().get(2) * 0.85) + (self.g_V_6199.B_.r().get(2) * 0.55))) * k_7223) / 255.0) + (self.g_V_6199.L_.get()[2] * 0.04)))], 1);
    }

    fn f_spx_994_1(&self, x_7220: i64, y_7221: i64, c_7222: &Arr<f64>, k_7223: i64) {
        self.f_dot_951_7(x_7220, y_7221, [m::min(255.0, ((((c_7222.get(0) * ((self.g_V_6199.A_.r().get(0) * 0.85) + (self.g_V_6199.B_.r().get(0) * 0.55))) * (k_7223 as f64)) / 255.0) + (self.g_V_6199.L_.get()[0] * 0.06))), m::min(255.0, ((((c_7222.get(1) * ((self.g_V_6199.A_.r().get(1) * 0.85) + (self.g_V_6199.B_.r().get(1) * 0.55))) * (k_7223 as f64)) / 255.0) + (self.g_V_6199.L_.get()[1] * 0.06))), m::min(255.0, ((((c_7222.get(2) * ((self.g_V_6199.A_.r().get(2) * 0.85) + (self.g_V_6199.B_.r().get(2) * 0.55))) * (k_7223 as f64)) / 255.0) + (self.g_V_6199.L_.get()[2] * 0.04)))], 1);
    }

    fn f_spx_994_2(&self, x_7220: i64, y_7221: i64, c_7222: [f64; 3], k_7223: i64) {
        self.f_dot_951_7(x_7220, y_7221, [m::min(255.0, ((((c_7222[0] * ((self.g_V_6199.A_.r().get(0) * 0.85) + (self.g_V_6199.B_.r().get(0) * 0.55))) * (k_7223 as f64)) / 255.0) + (self.g_V_6199.L_.get()[0] * 0.06))), m::min(255.0, ((((c_7222[1] * ((self.g_V_6199.A_.r().get(1) * 0.85) + (self.g_V_6199.B_.r().get(1) * 0.55))) * (k_7223 as f64)) / 255.0) + (self.g_V_6199.L_.get()[1] * 0.06))), m::min(255.0, ((((c_7222[2] * ((self.g_V_6199.A_.r().get(2) * 0.85) + (self.g_V_6199.B_.r().get(2) * 0.55))) * (k_7223 as f64)) / 255.0) + (self.g_V_6199.L_.get()[2] * 0.04)))], 1);
    }

    fn f_spx_994_3(&self, x_7220: i64, y_7221: i64, c_7222: [f64; 3], k_7223: f64) {
        self.f_dot_951_7(x_7220, y_7221, [m::min(255.0, ((((c_7222[0] * ((self.g_V_6199.A_.r().get(0) * 0.85) + (self.g_V_6199.B_.r().get(0) * 0.55))) * k_7223) / 255.0) + (self.g_V_6199.L_.get()[0] * 0.06))), m::min(255.0, ((((c_7222[1] * ((self.g_V_6199.A_.r().get(1) * 0.85) + (self.g_V_6199.B_.r().get(1) * 0.55))) * k_7223) / 255.0) + (self.g_V_6199.L_.get()[1] * 0.06))), m::min(255.0, ((((c_7222[2] * ((self.g_V_6199.A_.r().get(2) * 0.85) + (self.g_V_6199.B_.r().get(2) * 0.55))) * k_7223) / 255.0) + (self.g_V_6199.L_.get()[2] * 0.04)))], 1);
    }

    fn f_dot_951_8(&self, x_6830: f64, y_6831: f64, c_6832: [f64; 3], a_6833: i64) {
        let mut x_6830 = x_6830;
        let mut y_6831 = y_6831;
        let mut q_6834: f64 = f64::NAN;
        let mut F_6835: Ta<u8> = <Ta<u8>>::u();
        let mut v_6836: f64 = f64::NAN;
        let mut v_2_9633: f64 = f64::NAN;
        let mut v_3_9634: f64 = f64::NAN;
        x_6830 = ((i32f(x_6830) | i32i(0)) as f64);;
        y_6831 = ((i32f(y_6831) | i32i(0)) as f64);;
        if ((((x_6830 < 0.0) || (x_6830 > 127.0)) || (y_6831 < 0.0)) || (y_6831 > 63.0)) {
            return;
        }
        q_6834 = (((y_6831 * 128.0) + x_6830) * 3.0);
        F_6835 = self.g_fb_5.clone();
        v_6836 = ((F_6835.getif(q_6834) as f64) + ((c_6832[0] - (F_6835.getif(q_6834) as f64)) * (a_6833 as f64)));;
        F_6835.setf(q_6834, (if (v_6836 > 255.0) { 255.0 } else { v_6836 }));;
        v_2_9633 = ((F_6835.getif((q_6834 + 1.0)) as f64) + ((c_6832[1] - (F_6835.getif((q_6834 + 1.0)) as f64)) * (a_6833 as f64)));;
        F_6835.setf((q_6834 + 1.0), (if (v_2_9633 > 255.0) { 255.0 } else { v_2_9633 }));;
        v_3_9634 = ((F_6835.getif((q_6834 + 2.0)) as f64) + ((c_6832[2] - (F_6835.getif((q_6834 + 2.0)) as f64)) * (a_6833 as f64)));;
        F_6835.setf((q_6834 + 2.0), (if (v_3_9634 > 255.0) { 255.0 } else { v_3_9634 }));;
    }

    fn f_spx_994_4(&self, x_7220: f64, y_7221: f64, c_7222: [f64; 3], k_7223: f64) {
        self.f_dot_951_8(x_7220, y_7221, [m::min(255.0, ((((c_7222[0] * ((self.g_V_6199.A_.r().get(0) * 0.85) + (self.g_V_6199.B_.r().get(0) * 0.55))) * k_7223) / 255.0) + (self.g_V_6199.L_.get()[0] * 0.06))), m::min(255.0, ((((c_7222[1] * ((self.g_V_6199.A_.r().get(1) * 0.85) + (self.g_V_6199.B_.r().get(1) * 0.55))) * k_7223) / 255.0) + (self.g_V_6199.L_.get()[1] * 0.06))), m::min(255.0, ((((c_7222[2] * ((self.g_V_6199.A_.r().get(2) * 0.85) + (self.g_V_6199.B_.r().get(2) * 0.55))) * k_7223) / 255.0) + (self.g_V_6199.L_.get()[2] * 0.04)))], 1);
    }

    fn f_props_995(&self, S_7224: &R<S6>) {
        let mut x_7225: i64 = 0;
        let mut y_7226: i64 = 0;
        let mut u_7228: f64 = f64::NAN;
        let mut k_7230: f64 = f64::NAN;
        let mut x_2_9867: i64 = 0;
        let mut x_3_9868: i64 = 0;
        let mut x_4_9869: i64 = 0;
        let mut x_5_9870: i64 = 0;
        let mut y_2_9871: i64 = 0;
        let mut y_3_9872: i64 = 0;
        x_7225 = 62;;
        'l1: while (x_7225 < 88) {
            self.f_spx_994_0(x_7225, 61, &(if (x_7225 < 65) { self.g_CRE_6117.clone() } else { self.g_YEL_6123.clone() }), (if (x_7225 == 62) { 0.5 } else { 1.1 }));
            self.f_spx_994_0(x_7225, 62, &(if (x_7225 < 65) { self.g_CRE_6117.clone() } else { self.g_YEL_6123.clone() }), (if (x_7225 < 64) { 0.5 } else { 0.84 }));
            self.f_dot_951_4((x_7225 + 1), 63, &self.g_NAV_6119, 0.28);
            x_7225 = x_7225 + 1;
        }
        y_7226 = 61;;
        'l2: while (y_7226 < 63) {
            self.f_spx_994_1(86, y_7226, &self.g_SIV_6132, 1);
            self.f_spx_994_1(87, y_7226, &self.g_SIV_6132, 1);
            self.f_spx_994_2(88, y_7226, self.g_PNK_6284, 1);
            self.f_spx_994_2(89, y_7226, self.g_PNK_6284, 1);
            y_7226 = y_7226 + 1;
        }
        y_2_9871 = 0;;
        'l3: while (y_2_9871 < 3) {
            x_2_9867 = 0;;
            'l4: while (x_2_9867 < 5) {
                self.f_spx_994_3((96 + x_2_9867), (60 + y_2_9871), self.g_CRK_6283, ((if (y_2_9871 == 0) { 1.12 } else { (if (y_2_9871 == 1) { 0.98 } else { 0.82 }) }) * (if (x_2_9867 == 4) { 0.85 } else { 1.0 })));
                x_2_9867 = x_2_9867 + 1;
            }
            y_2_9871 = y_2_9871 + 1;
        }
        self.f_dot_951_4(98, 61, &self.g_NAV_6119, 0.12);
        x_3_9868 = 0;;
        'l5: while (x_3_9868 < 6) {
            self.f_dot_951_4((97 + x_3_9868), 63, &self.g_NAV_6119, 0.28);
            x_3_9868 = x_3_9868 + 1;
        }
        y_3_9872 = 0;;
        'l6: while (y_3_9872 < 13) {
            x_4_9869 = 0;;
            'l7: while (x_4_9869 < 11) {
                'c7: {
                    u_7228 = (((x_4_9869 - 5) as f64) / 5.4);;
                    if ((y_3_9872 > 11) && ((x_4_9869 < 1) || (x_4_9869 > 9))) {
                        break 'c7;
                    }
                    k_7230 = (if (u_7228 < (-0.55)) { 0.98 } else { (if (u_7228 < 0.2) { 1.12 } else { (if (u_7228 < 0.65) { 0.92 } else { 0.76 }) }) });;
                    self.f_spx_994_3((111 + x_4_9869), (49 + y_3_9872), (if ((y_3_9872 > 4) && (y_3_9872 < 8)) { self.g_MUG_6282.get(1) } else { self.g_MUG_6282.get(0) }), k_7230);
                }
                x_4_9869 = x_4_9869 + 1;
            }
            y_3_9872 = y_3_9872 + 1;
        }
        x_5_9870 = 1;;
        'l8: while (x_5_9870 < 10) {
            self.f_spx_994_3((111 + x_5_9870), 48, self.g_MUG_6282.get(0), 1.2);
            self.f_spx_994_3((111 + x_5_9870), 49, (if ((x_5_9870 == 1) || (x_5_9870 == 9)) { self.g_MUG_6282.get(0) } else { self.g_MUG_6282.get(2) }), (if (x_5_9870 < 4) { 0.85 } else { 1.05 }));
            x_5_9870 = x_5_9870 + 1;
        }
        (Arr::<[f64; 2]>::of(vec![[122.0, 52.0], [122.0, 53.0], [123.0, 52.0], [124.0, 53.0], [124.0, 54.0], [124.0, 55.0], [124.0, 56.0], [123.0, 57.0], [122.0, 57.0], [122.0, 58.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut e_7233: [f64; 2] = b0_;         self.f_spx_994_4(e_7233[0], e_7233[1], self.g_MUG_6282.get(0), (if (e_7233[1] > 55.0) { 0.75 } else { 0.95 }));
 });
    }

    fn f_table_993(&self, S_7204: &R<S6>) {
        let l_g_LVT_6280 = self.g_LVT_6280.sl();
        let mut x_7205: i64 = 0;
        let mut y_7206: i64 = 0;
        let mut p_7207: i64 = 0;
        let mut q_7208: i64 = 0;
        let mut F_7209: Ta<u8> = <Ta<u8>>::u();
        let mut A_7210: Arr<f64> = <Arr<f64>>::u();
        let mut B_7211: Arr<f64> = <Arr<f64>>::u();
        let mut c_7212: [f64; 3] = <[f64; 3]>::u();
        let mut k_7213: f64 = f64::NAN;
        let mut a_7215: f64 = f64::NAN;
        let mut s_7216: f64 = f64::NAN;
        let mut t0_7217: [f64; 3] = <[f64; 3]>::u();
        let mut t1_7218: [f64; 3] = <[f64; 3]>::u();
        F_7209 = self.g_fb_5.clone();
        A_7210 = self.g_V_6199.A_.get();
        B_7211 = self.g_V_6199.B_.get();
        t0_7217 = self.g_TBC_6279.get(0);
        t1_7218 = self.g_TBC_6279.get(1);
        y_7206 = 48;;
        'l1: while (y_7206 < 64) {
            x_7205 = 0;;
            'l2: while (x_7205 < 128) {
                'c2: {
                    p_7207 = ((y_7206 * 128) + x_7205);;
                    if (self.g_REG_6014.r().geti(p_7207) == 1) {
                        break 'c2;
                    }
                    q_7208 = (p_7207 * 3);;
                    if (y_7206 < 56) {
                        c_7212 = (if (y_7206 == (56 - 5)) { self.g_EDC_6278.get(1) } else { self.g_EDC_6278.get(0) });;
                        k_7213 = 0.92;;
                        s_7216 = 0.0;;
                    } else {
                        c_7212 = (if (y_7206 < 60) { t0_7217 } else { t1_7218 });;
                        k_7213 = (if (y_7206 == 56) { 0.6 } else { (if (y_7206 == (56 + 1)) { 0.82 } else { 1.0 }) });;
                        s_7216 = (((self.g_V_6199.dy_.get() * 0.8) + (self.g_V_6199.du_.get() * 0.3)) + (self.g_V_6199.ni_.get() * 0.35));;
                    }
                    a_7215 = (l_g_LVT_6280.get(x_7205) * (if (y_7206 < 56) { 0.14 } else { 0.12 }));;
                    F_7209.set(q_7208, m::min(255.0, ((c_7212[0] * (((A_7210.get(0) * k_7213) + (B_7211.get(0) * s_7216)) + (self.g_V_6199.L_.get()[0] * a_7215))) / 255.0)));;
                    F_7209.set((q_7208 + 1), m::min(255.0, ((c_7212[1] * (((A_7210.get(1) * k_7213) + (B_7211.get(1) * s_7216)) + (self.g_V_6199.L_.get()[1] * a_7215))) / 255.0)));;
                    F_7209.set((q_7208 + 2), m::min(255.0, ((c_7212[2] * (((A_7210.get(2) * k_7213) + (B_7211.get(2) * s_7216)) + (self.g_V_6199.L_.get()[2] * a_7215))) / 255.0)));;
                }
                x_7205 = x_7205 + 1;
            }
            y_7206 = y_7206 + 1;
        }
        self.f_props_995(&S_7204);
    }

    fn f_eachCar_977(&self, S_7093: &R<S6>, fn_7094: u16) {
        let mut t_7095: i64 = 0;
        let mut i_7096: i64 = 0;
        let mut s_7097: f64 = f64::NAN;
        let mut L_7098: Arr<f64> = <Arr<f64>>::u();
        t_7095 = 0;;
        'l1: while (t_7095 < 2) {
            s_7097 = (S_7093.q_.get() + ((t_7095 * 248) as f64));;
            L_7098 = self.g_TOFF_6167.get(t_7095);;
            i_7096 = 0;;
            'l2: while (i_7096 < L_7098.len()) {
                self.f_carAt_930(((s_7097 - (if (t_7095 != 0) { 7.2 } else { 12.4 })) - L_7098.get(i_7096)), (if (i_7096 != 0) { (if (t_7095 != 0) { 3.0 } else { 4.2 }) } else { ((if (t_7095 != 0) { 4 } else { 6 }) as f64) }));
                if self.f_gone_931() {
                    S_7093.kit_.r().at(t_7095).set(i_7096, self.g_KIT_6180.atf(S_7093.last_.get()).at(t_7095).get(i_7096));;
                } else {
                    if tr(S_7093.kit_.r().at(t_7095).get(i_7096)) {
                        self.call0(fn_7094, &S_7093.clone(), (t_7095 as f64), (i_7096 as f64), ((s_7097 - (if (t_7095 != 0) { 7.2 } else { 12.4 })) - L_7098.get(i_7096)));
                    }
                }
                i_7096 = i_7096 + 1;
            }
            t_7095 = t_7095 + 1;
        }
    }

    fn f_glow_952_0(&self, x_6837: f64, y_6838: f64, c_6839: &Arr<f64>, a_6840: f64) {
        let mut x_6837 = x_6837;
        let mut y_6838 = y_6838;
        let mut q_6841: f64 = f64::NAN;
        let mut F_6842: Ta<u8> = <Ta<u8>>::u();
        x_6837 = ((i32f(x_6837) | i32i(0)) as f64);;
        y_6838 = ((i32f(y_6838) | i32i(0)) as f64);;
        if ((((x_6837 < 0.0) || (x_6837 > 127.0)) || (y_6838 < 0.0)) || (y_6838 > 63.0)) {
            return;
        }
        q_6841 = (((y_6838 * 128.0) + x_6837) * 3.0);
        F_6842 = self.g_fb_5.clone();
        F_6842.setf(q_6841, m::min(255.0, ((F_6842.getif(q_6841) as f64) + (c_6839.get(0) * a_6840))));;
        F_6842.setf((q_6841 + 1.0), m::min(255.0, ((F_6842.getif((q_6841 + 1.0)) as f64) + (c_6839.get(1) * a_6840))));;
        F_6842.setf((q_6841 + 2.0), m::min(255.0, ((F_6842.getif((q_6841 + 2.0)) as f64) + (c_6839.get(2) * a_6840))));;
    }

    fn f_beams_983(&self, S_7121: &R<S6>) {
        let mut t_7122: i64 = 0;
        let mut s_7123: f64 = f64::NAN;
        let mut i_7124: i64 = 0;
        let mut q_7125: [f64; 4] = <[f64; 4]>::u();
        let mut k_7126: f64 = f64::NAN;
        let mut f_7127: f64 = f64::NAN;
        let mut r_7128: i64 = 0;
        let mut a_7129: f64 = f64::NAN;
        let mut y_7130: i64 = 0;
        let mut x_7131: i64 = 0;
        k_7126 = ((self.g_V_6199.lt_.get() * (((0.5 * self.g_V_6199.dy_.get()) + (0.8 * self.g_V_6199.du_.get())) + self.g_V_6199.ni_.get())) * (1.0 + (0.8 * self.g_V_6199.fg_.get())));
        if (k_7126 < 0.02) {
            return;
        }
        t_7122 = 0;;
        'l1: while (t_7122 < 2) {
            s_7123 = (S_7121.q_.get() + ((t_7122 * 248) as f64));;
            i_7124 = 0;;
            'l2: while (i_7124 < 11) {
                'c2: {
                    self.f_rail_883_1(((s_7123 + 2.0) + ((i_7124 as f64) * 2.6)));
                    self.g_Opx_6076.set(self.g_RPX_5984.get());;
                    self.g_Opz_6078.set(self.g_RPZ_5986.get());;
                    self.g_Opy_6077.set(self.g_RPY_5985.get());;
                    if self.f_gone_931() {
                        break 'c2;
                    }
                    q_7125 = self.f_prj_880(self.g_RPX_5984.get(), (self.g_RPY_5985.get() + 0.6), self.g_RPZ_5986.get());;
                    f_7127 = (1.0 - ((i_7124 as f64) / 11.0));;
                    r_7128 = (2 + (i32i(i_7124) >> (2 & 31)));;
                    a_7129 = ((k_7126 * 0.16) * f_7127);;
                    y_7130 = (-r_7128);
                    'l3: while (y_7130 <= r_7128) {
                        x_7131 = ((-r_7128) - 1);
                        'l4: while (x_7131 <= (r_7128 + 1)) {
                            if (((((x_7131 * x_7131) as f64) * 0.7) + (((y_7130 * y_7130) as f64) * 1.6)) <= ((r_7128 * r_7128) as f64)) {
                                self.f_glow_952_0((q_7125[0] + (x_7131 as f64)), (q_7125[1] + (y_7130 as f64)), &self.g_WLT_6129, (a_7129 * (1.0 - (0.35 * self.g_V_6199.fg_.get()))));
                            }
                            x_7131 = x_7131 + 1;
                        }
                        y_7130 = y_7130 + 1;
                    }
                }
                i_7124 = i_7124 + 1;
            }
            t_7122 = t_7122 + 1;
        }
    }

    fn f_tunnel_986(&self, S_7144: &R<S6>) {
        let mut s_7145: f64 = f64::NAN;
        let mut d_7147: f64 = f64::NAN;
        let mut x_7148: i64 = 0;
        let mut y_7149: i64 = 0;
        let mut q_7150: [f64; 4] = <[f64; 4]>::u();
        let mut k_7151: f64 = f64::NAN;
        let mut t_7152: i64 = 0;
        let mut s_2_9820: f64 = f64::NAN;
        s_7145 = S_7144.q_.get();
        t_7152 = 0;;
        'l1: while (t_7152 < 2) {
            s_2_9820 = (S_7144.q_.get() + ((t_7152 * 248) as f64));;
            s_2_9820 = (s_2_9820 - ((i64f(m::floor((s_2_9820 / 367.5))) as f64) * 367.5));;
            d_7147 = (146.0 - s_2_9820);;
            if ((d_7147 < 8.0) && (d_7147 > -40.0)) {
                k_7151 = (if (d_7147 > 0.0) { (1.0 - (d_7147 / 8.0)) } else { (if (d_7147 > -4.0) { 1.0 } else { self.f_clamp_2((1.0 + ((d_7147 + 4.0) / 34.0)), 0.0, 1.0) }) });;
                q_7150 = self.f_prj_880(53.0, 5.0, 40.0);;
                y_7149 = (-4);;
                'l2: while (y_7149 <= 4) {
                    x_7148 = (-3);;
                    'l3: while (x_7148 <= 3) {
                        if ((self.g_WIW_6022.r().get(((i64f(m::floor((q_7150[1] + (y_7149 as f64)))) * 128) + i64f(m::floor((q_7150[0] + (x_7148 as f64)))))) > 0.3) && (self.g_WID_6021.r().geti(((i64f(m::floor((q_7150[1] + (y_7149 as f64)))) * 128) + i64f(m::floor((q_7150[0] + (x_7148 as f64)))))) == 30)) {
                            self.f_glow_952_0((q_7150[0] + (x_7148 as f64)), (q_7150[1] + (y_7149 as f64)), &self.g_WLT_6129, ((k_7151 * 0.55) * (1.0 - ((((y_7149 - 2).abs() + x_7148.abs()) as f64) / 11.0))));
                        }
                        x_7148 = x_7148 + 1;
                    }
                    y_7149 = y_7149 + 1;
                }
            }
            t_7152 = t_7152 + 1;
        }
    }

    fn f_begin_928(&self) {
        self.g_ZB_6067.put(&self.g_D4_6066.r(), f64::NAN);
        self.g_DX0_6071.set(256);;
        self.g_DX1_6072.set(0);;
        self.g_DY0_6073.set(128);;
        self.g_DY1_6074.set(0);;
        let _ = self.g_CR__6068.fill(-1.0, f64::NAN, f64::NAN);
        self.g_PZ_6075.put(&self.g_DEP_6018.r(), f64::NAN);
    }

    fn f_shade_905_0(&self, c_6524: [f64; 3], nx_6525: i64, ny_6526: f64, nz1_6527: f64, k_6528: i64, em_6529: i64) {
        let l_g_Ld_6087 = self.g_Ld_6087.sl();
        let l_g_La_6085 = self.g_La_6085.sl();
        let l_g_Lb_6086 = self.g_Lb_6086.sl();
        let l_g_Lw_6089 = self.g_Lw_6089.sl();
        let l_g_Lh_6088 = self.g_Lh_6088.sl();
        let mut X_6530: f64 = f64::NAN;
        let mut Z_6531: f64 = f64::NAN;
        let mut d_6532: f64 = f64::NAN;
        let mut a_6533: f64 = f64::NAN;
        let mut s_6534: f64 = f64::NAN;
        let mut w_6535: f64 = f64::NAN;
        let mut s_2_9499: f64 = f64::NAN;
        X_6530 = (((nx_6525 as f64) * self.g_Oux_6079.get()) - (nz1_6527 * self.g_Ouz_6080.get()));
        Z_6531 = (((nx_6525 as f64) * self.g_Ouz_6080.get()) + (nz1_6527 * self.g_Oux_6079.get()));
        d_6532 = (((X_6530 * l_g_Ld_6087.get(0)) + (ny_6526 * l_g_Ld_6087.get(1))) + (Z_6531 * l_g_Ld_6087.get(2)));
        a_6533 = ((0.8 + (0.24 * ny_6526)) - (0.12 * Z_6531));
        s_6534 = (if (d_6532 > 0.0) { (d_6532 * self.g_OSF_6094.get()) } else { 0.0 });
        w_6535 = (self.g_Olm_6084.get() * ((0.75 + (0.25 * ny_6526)) - (0.15 * Z_6531)));
        s_2_9499 = (if (s_6534 > 0.0) { ((s_6534 * 1.1) + 0.06) } else { 0.0 });;
        a_6533 = (a_6533 * (k_6528 as f64));;
        s_2_9499 = (s_2_9499 * (k_6528 as f64));;
        w_6535 = (w_6535 * (k_6528 as f64));;
        self.g_RR_6091.set(((c_6524[0] * (((((l_g_La_6085.get(0) * a_6533) + (l_g_Lb_6086.get(0) * s_2_9499)) + (l_g_Lw_6089.get(0) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RG_6092.set(((c_6524[1] * (((((l_g_La_6085.get(1) * a_6533) + (l_g_Lb_6086.get(1) * s_2_9499)) + (l_g_Lw_6089.get(1) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RB_6093.set(((c_6524[2] * (((((l_g_La_6085.get(2) * a_6533) + (l_g_Lb_6086.get(2) * s_2_9499)) + (l_g_Lw_6089.get(2) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        if ((self.g_Ofg_6083.get() > 0.01) && ((em_6529 as f64) < 0.5)) {
            self.g_RR_6091.set((self.g_RR_6091.get() + ((l_g_Lh_6088.get(0) - self.g_RR_6091.get()) * self.g_Ofg_6083.get())));;
            self.g_RG_6092.set((self.g_RG_6092.get() + ((l_g_Lh_6088.get(1) - self.g_RG_6092.get()) * self.g_Ofg_6083.get())));;
            self.g_RB_6093.set((self.g_RB_6093.get() + ((l_g_Lh_6088.get(2) - self.g_RB_6093.get()) * self.g_Ofg_6083.get())));;
        }
    }

    fn f_shade_905_1(&self, c_6524: [f64; 3], nx_6525: f64, ny_6526: f64, nz1_6527: f64, k_6528: f64, em_6529: i64) {
        let l_g_Ld_6087 = self.g_Ld_6087.sl();
        let l_g_La_6085 = self.g_La_6085.sl();
        let l_g_Lb_6086 = self.g_Lb_6086.sl();
        let l_g_Lw_6089 = self.g_Lw_6089.sl();
        let l_g_Lh_6088 = self.g_Lh_6088.sl();
        let mut X_6530: f64 = f64::NAN;
        let mut Z_6531: f64 = f64::NAN;
        let mut d_6532: f64 = f64::NAN;
        let mut a_6533: f64 = f64::NAN;
        let mut s_6534: f64 = f64::NAN;
        let mut w_6535: f64 = f64::NAN;
        let mut s_2_9499: f64 = f64::NAN;
        X_6530 = ((nx_6525 * self.g_Oux_6079.get()) - (nz1_6527 * self.g_Ouz_6080.get()));
        Z_6531 = ((nx_6525 * self.g_Ouz_6080.get()) + (nz1_6527 * self.g_Oux_6079.get()));
        d_6532 = (((X_6530 * l_g_Ld_6087.get(0)) + (ny_6526 * l_g_Ld_6087.get(1))) + (Z_6531 * l_g_Ld_6087.get(2)));
        a_6533 = ((0.8 + (0.24 * ny_6526)) - (0.12 * Z_6531));
        s_6534 = (if (d_6532 > 0.0) { (d_6532 * self.g_OSF_6094.get()) } else { 0.0 });
        w_6535 = (self.g_Olm_6084.get() * ((0.75 + (0.25 * ny_6526)) - (0.15 * Z_6531)));
        s_2_9499 = (if (s_6534 > 0.0) { ((s_6534 * 1.1) + 0.06) } else { 0.0 });;
        a_6533 = (a_6533 * k_6528);;
        s_2_9499 = (s_2_9499 * k_6528);;
        w_6535 = (w_6535 * k_6528);;
        self.g_RR_6091.set(((c_6524[0] * (((((l_g_La_6085.get(0) * a_6533) + (l_g_Lb_6086.get(0) * s_2_9499)) + (l_g_Lw_6089.get(0) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RG_6092.set(((c_6524[1] * (((((l_g_La_6085.get(1) * a_6533) + (l_g_Lb_6086.get(1) * s_2_9499)) + (l_g_Lw_6089.get(1) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RB_6093.set(((c_6524[2] * (((((l_g_La_6085.get(2) * a_6533) + (l_g_Lb_6086.get(2) * s_2_9499)) + (l_g_Lw_6089.get(2) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        if ((self.g_Ofg_6083.get() > 0.01) && ((em_6529 as f64) < 0.5)) {
            self.g_RR_6091.set((self.g_RR_6091.get() + ((l_g_Lh_6088.get(0) - self.g_RR_6091.get()) * self.g_Ofg_6083.get())));;
            self.g_RG_6092.set((self.g_RG_6092.get() + ((l_g_Lh_6088.get(1) - self.g_RG_6092.get()) * self.g_Ofg_6083.get())));;
            self.g_RB_6093.set((self.g_RB_6093.get() + ((l_g_Lh_6088.get(2) - self.g_RB_6093.get()) * self.g_Ofg_6083.get())));;
        }
    }

    fn f_shade_905_2(&self, c_6524: &Arr<f64>, nx_6525: f64, ny_6526: f64, nz1_6527: f64, k_6528: i64, em_6529: i64) {
        let l_g_Ld_6087 = self.g_Ld_6087.sl();
        let l_g_La_6085 = self.g_La_6085.sl();
        let l_g_Lb_6086 = self.g_Lb_6086.sl();
        let l_g_Lw_6089 = self.g_Lw_6089.sl();
        let l_g_Lh_6088 = self.g_Lh_6088.sl();
        let mut X_6530: f64 = f64::NAN;
        let mut Z_6531: f64 = f64::NAN;
        let mut d_6532: f64 = f64::NAN;
        let mut a_6533: f64 = f64::NAN;
        let mut s_6534: f64 = f64::NAN;
        let mut w_6535: f64 = f64::NAN;
        let mut s_2_9499: f64 = f64::NAN;
        X_6530 = ((nx_6525 * self.g_Oux_6079.get()) - (nz1_6527 * self.g_Ouz_6080.get()));
        Z_6531 = ((nx_6525 * self.g_Ouz_6080.get()) + (nz1_6527 * self.g_Oux_6079.get()));
        d_6532 = (((X_6530 * l_g_Ld_6087.get(0)) + (ny_6526 * l_g_Ld_6087.get(1))) + (Z_6531 * l_g_Ld_6087.get(2)));
        a_6533 = ((0.8 + (0.24 * ny_6526)) - (0.12 * Z_6531));
        s_6534 = (if (d_6532 > 0.0) { (d_6532 * self.g_OSF_6094.get()) } else { 0.0 });
        w_6535 = (self.g_Olm_6084.get() * ((0.75 + (0.25 * ny_6526)) - (0.15 * Z_6531)));
        s_2_9499 = (if (s_6534 > 0.0) { ((s_6534 * 1.1) + 0.06) } else { 0.0 });;
        a_6533 = (a_6533 * (k_6528 as f64));;
        s_2_9499 = (s_2_9499 * (k_6528 as f64));;
        w_6535 = (w_6535 * (k_6528 as f64));;
        self.g_RR_6091.set(((c_6524.get(0) * (((((l_g_La_6085.get(0) * a_6533) + (l_g_Lb_6086.get(0) * s_2_9499)) + (l_g_Lw_6089.get(0) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RG_6092.set(((c_6524.get(1) * (((((l_g_La_6085.get(1) * a_6533) + (l_g_Lb_6086.get(1) * s_2_9499)) + (l_g_Lw_6089.get(1) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RB_6093.set(((c_6524.get(2) * (((((l_g_La_6085.get(2) * a_6533) + (l_g_Lb_6086.get(2) * s_2_9499)) + (l_g_Lw_6089.get(2) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        if ((self.g_Ofg_6083.get() > 0.01) && ((em_6529 as f64) < 0.5)) {
            self.g_RR_6091.set((self.g_RR_6091.get() + ((l_g_Lh_6088.get(0) - self.g_RR_6091.get()) * self.g_Ofg_6083.get())));;
            self.g_RG_6092.set((self.g_RG_6092.get() + ((l_g_Lh_6088.get(1) - self.g_RG_6092.get()) * self.g_Ofg_6083.get())));;
            self.g_RB_6093.set((self.g_RB_6093.get() + ((l_g_Lh_6088.get(2) - self.g_RB_6093.get()) * self.g_Ofg_6083.get())));;
        }
    }

    fn f_shade_905_3(&self, c_6524: &Arr<f64>, nx_6525: i64, ny_6526: i64, nz1_6527: i64, k_6528: i64, em_6529: i64) {
        let l_g_Ld_6087 = self.g_Ld_6087.sl();
        let l_g_La_6085 = self.g_La_6085.sl();
        let l_g_Lb_6086 = self.g_Lb_6086.sl();
        let l_g_Lw_6089 = self.g_Lw_6089.sl();
        let l_g_Lh_6088 = self.g_Lh_6088.sl();
        let mut X_6530: f64 = f64::NAN;
        let mut Z_6531: f64 = f64::NAN;
        let mut d_6532: f64 = f64::NAN;
        let mut a_6533: f64 = f64::NAN;
        let mut s_6534: f64 = f64::NAN;
        let mut w_6535: f64 = f64::NAN;
        let mut s_2_9499: f64 = f64::NAN;
        X_6530 = (((nx_6525 as f64) * self.g_Oux_6079.get()) - ((nz1_6527 as f64) * self.g_Ouz_6080.get()));
        Z_6531 = (((nx_6525 as f64) * self.g_Ouz_6080.get()) + ((nz1_6527 as f64) * self.g_Oux_6079.get()));
        d_6532 = (((X_6530 * l_g_Ld_6087.get(0)) + ((ny_6526 as f64) * l_g_Ld_6087.get(1))) + (Z_6531 * l_g_Ld_6087.get(2)));
        a_6533 = ((0.8 + (0.24 * (ny_6526 as f64))) - (0.12 * Z_6531));
        s_6534 = (if (d_6532 > 0.0) { (d_6532 * self.g_OSF_6094.get()) } else { 0.0 });
        w_6535 = (self.g_Olm_6084.get() * ((0.75 + (0.25 * (ny_6526 as f64))) - (0.15 * Z_6531)));
        s_2_9499 = (if (s_6534 > 0.0) { ((s_6534 * 1.1) + 0.06) } else { 0.0 });;
        a_6533 = (a_6533 * (k_6528 as f64));;
        s_2_9499 = (s_2_9499 * (k_6528 as f64));;
        w_6535 = (w_6535 * (k_6528 as f64));;
        self.g_RR_6091.set(((c_6524.get(0) * (((((l_g_La_6085.get(0) * a_6533) + (l_g_Lb_6086.get(0) * s_2_9499)) + (l_g_Lw_6089.get(0) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RG_6092.set(((c_6524.get(1) * (((((l_g_La_6085.get(1) * a_6533) + (l_g_Lb_6086.get(1) * s_2_9499)) + (l_g_Lw_6089.get(1) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RB_6093.set(((c_6524.get(2) * (((((l_g_La_6085.get(2) * a_6533) + (l_g_Lb_6086.get(2) * s_2_9499)) + (l_g_Lw_6089.get(2) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        if ((self.g_Ofg_6083.get() > 0.01) && ((em_6529 as f64) < 0.5)) {
            self.g_RR_6091.set((self.g_RR_6091.get() + ((l_g_Lh_6088.get(0) - self.g_RR_6091.get()) * self.g_Ofg_6083.get())));;
            self.g_RG_6092.set((self.g_RG_6092.get() + ((l_g_Lh_6088.get(1) - self.g_RG_6092.get()) * self.g_Ofg_6083.get())));;
            self.g_RB_6093.set((self.g_RB_6093.get() + ((l_g_Lh_6088.get(2) - self.g_RB_6093.get()) * self.g_Ofg_6083.get())));;
        }
    }

    fn f_put_906(&self, i_6536: i64, d_6537: f64) {
        let l_g_ZB_6067 = self.g_ZB_6067.sl();
        let l_g_CR__6068 = self.g_CR__6068.sl();
        let l_g_CG__6069 = self.g_CG__6069.sl();
        let l_g_CB__6070 = self.g_CB__6070.sl();
        l_g_ZB_6067.set(i_6536, d_6537);;
        l_g_CR__6068.set(i_6536, self.g_RR_6091.get());;
        l_g_CG__6069.set(i_6536, self.g_RG_6092.get());;
        l_g_CB__6070.set(i_6536, self.g_RB_6093.get());;
    }

    fn f_trees_974(&self, S_7061: &R<S6>) {
        let l_g_ZB_6067 = self.g_ZB_6067.sl();
        let mut i_7062: i64 = 0;
        let mut T_7063: R<S14> = <R<S14>>::u();
        let mut q_7064: [f64; 4] = <[f64; 4]>::u();
        let mut k_7065: f64 = f64::NAN;
        let mut h_7066: f64 = f64::NAN;
        let mut bw_7067: f64 = f64::NAN;
        let mut y0_7068: f64 = f64::NAN;
        let mut x0_7069: f64 = f64::NAN;
        let mut sw_7070: f64 = f64::NAN;
        let mut j_7071: i64 = 0;
        let mut r_7072: [f64; 3] = <[f64; 3]>::u();
        let mut s_7073: i64 = 0;
        let mut n_7074: f64 = f64::NAN;
        let mut d_7075: f64 = f64::NAN;
        let mut x_7076: f64 = f64::NAN;
        let mut xa_7077: i64 = 0;
        let mut xb_7078: i64 = 0;
        let mut p_7079: i64 = 0;
        let mut sh_7080: [f64; 3] = <[f64; 3]>::u();
        let mut c_7081: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut wn_7082: f64 = f64::NAN;
        let mut col_7083: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut sun_7084: f64 = f64::NAN;
        let mut m_7085: f64 = f64::NAN;
        let mut g_7086: f64 = f64::NAN;
        let mut v_7087: f64 = f64::NAN;
        let mut q_3_9772: [f64; 4] = <[f64; 4]>::u();
        let mut y0_2_9776: i64 = 0;
        let mut v_2_9788: f64 = f64::NAN;
        let mut v_4_9790: [f64; 3] = <[f64; 3]>::u();
        let mut d_3_9792: f64 = f64::NAN;
        let mut d_4_9793: f64 = f64::NAN;
        wn_7082 = S_7061.sn_.get();
        col_7083 = Arr::<[f64; 3]>::of(vec![<[f64; 3]>::u(); 3 as usize]);
        g_7086 = S_7061.gu_.get();
        self.g_Oux_6079.set(1.0);;
        self.g_Ouz_6080.set(0.0);;
        i_7062 = 0;;
        'l1: while (i_7062 < self.g_TR_6011.len()) {
            T_7063 = self.g_TR_6011.get(i_7062);;
            if (!T_7063._5_.get().some()) {
                {  let t0 = Arr::of([0.0, 1.0, 2.0].to_vec()).mapv::<f64, 3>(|b0_: f64, b1_: i64| -> f64 { let mut j_7088: f64 = b0_;         return (self.f_sunAt_901(T_7063._0_.get(), (T_7063._4_.get() + (T_7063._2_.get() * 0.6)), (T_7063._1_.get() - 0.1), self.g_LDIR_6012.getf(j_7088)) as f64);
 }); T_7063._5_.set(t0); };
                q_7064 = self.f_prj_880(T_7063._0_.get(), T_7063._4_.get(), T_7063._1_.get());;
                T_7063._6_.set(q_7064);;
            }
            q_3_9772 = T_7063._6_.get();;
            k_7065 = q_3_9772[3];;
            h_7066 = (((T_7063._2_.get() * k_7065) * 0.8910065241883679) * 2.0);;
            x0_7069 = (q_3_9772[0] * 2.0);;
            y0_7068 = (q_3_9772[1] * 2.0);;
            sun_7084 = (((T_7063._5_.get()[0] * self.g_V_6199.dy_.get()) + (T_7063._5_.get()[1] * self.g_V_6199.du_.get())) + (T_7063._5_.get()[2] * self.g_V_6199.ni_.get()));;
            self.g_Olm_6084.set(1.1e-7);;
            self.g_Ofg_6083.set((self.g_V_6199.fg_.get() * self.f_fogAt_966(T_7063._0_.get(), (T_7063._4_.get() + 4.0), T_7063._1_.get())));;
            c_7081 = (if tr(T_7063._3_.get()) { self.g_LEA_6254.clone() } else { self.g_FIR_6253.clone() });;
            self.g_OSF_6094.set(sun_7084);;
            if (S_7061.w_.r().get(1) > 0.01) {
                self.g_OSF_6094.set((self.g_OSF_6094.get() * (1.0 - ((S_7061.w_.r().get(1) * 0.85) * (1.0 - self.f_cloudAt_938(&S_7061, T_7063._0_.get(), T_7063._1_.get()))))));;
            }
            self.f_shade_905_0(c_7081.get(0), 0, 0.35, (-0.5), 1, 0);
            col_7083.set(0, [self.g_RR_6091.get(), self.g_RG_6092.get(), self.g_RB_6093.get()]);;
            self.f_shade_905_1(c_7081.get(1), (-0.55), 0.75, (-0.2), 1.06, 0);
            col_7083.set(1, [self.g_RR_6091.get(), self.g_RG_6092.get(), self.g_RB_6093.get()]);;
            self.f_shade_905_1(c_7081.get(2), 0.7, 0.1, (-0.3), 0.96, 0);
            col_7083.set(2, [self.g_RR_6091.get(), self.g_RG_6092.get(), self.g_RB_6093.get()]);;
            self.f_shade_905_2(&self.g_K_WHI_6053, (-0.2), 0.95, (-0.1), 1, 0);
            sh_7080 = [self.g_RR_6091.get(), self.g_RG_6092.get(), self.g_RB_6093.get()];;
            self.f_shade_905_3(&self.g_K_SLE_6046, 0, 0, (-1), 1, 0);
            r_7072 = [self.g_RR_6091.get(), self.g_RG_6092.get(), self.g_RB_6093.get()];;
            sw_7070 = (((((g_7086 * (2.6 + (1.6 * S_7061.w_.r().get(11)))) * (0.55 + (0.45 * m::sin((((S_7061.wp_.get() * 0.62) + (T_7063._0_.get() * 0.07)) + (i_7062 as f64)))))) + (0.25 * m::sin(((S_7061.t_.get() * 1.1) + (i_7062 as f64))))) * h_7066) / 18.0);;
            j_7071 = 0;;
            'l2: while ((j_7071 as f64) <= h_7066) {
                'c2: {
                    n_7074 = ((j_7071 as f64) / h_7066);;
                    y0_2_9776 = i64f(m::round(((q_3_9772[1] * 2.0) - (j_7071 as f64))));;
                    if ((y0_2_9776 < 0) || (y0_2_9776 >= 128)) {
                        break 'c2;
                    }
                    x_7076 = (x0_7069 + (sw_7070 * m::pow(n_7074, 1.6)));;
                    if (n_7074 < 0.16) {
                        bw_7067 = 1.1;;
                        m_7085 = 9.0;;
                    } else {
                        if tr(T_7063._3_.get()) {
                            v_7087 = ((n_7074 - 0.16) / 0.84);;
                            bw_7067 = (((h_7066 * 0.3) * m::sqrt(m::max(0.0, (1.0 - m::sq(((v_7087 * 1.9) - 0.85)))))) * (0.86 + (0.3 * self.f_h2_878_0((i_7062 * 5), (i32i(j_7071) >> (1 & 31))))));;
                            m_7085 = 0.0;;
                        } else {
                            v_2_9788 = ((n_7074 - 0.16) / 0.84);;
                            d_7075 = ((v_2_9788 * 4.0) - (i64f(m::floor((v_2_9788 * 4.0))) as f64));;
                            bw_7067 = (((h_7066 * 0.32) * (1.0 - (v_2_9788 * 0.9))) * (1.12 - (0.42 * d_7075)));;
                            m_7085 = d_7075;;
                        }
                    }
                    xa_7077 = 0.max(i64f(m::round((x_7076 - bw_7067))));;
                    xb_7078 = (256 - 1).min(i64f(m::round(((x_7076 + bw_7067) - 0.01))));;
                    if (xa_7077 > xb_7078) {
                        break 'c2;
                    }
                    if (xa_7077 < self.g_DX0_6071.get()) {
                        self.g_DX0_6071.set(xa_7077);;
                    }
                    if (xb_7078 > self.g_DX1_6072.get()) {
                        self.g_DX1_6072.set(xb_7078);;
                    }
                    if (y0_2_9776 < self.g_DY0_6073.get()) {
                        self.g_DY0_6073.set(y0_2_9776);;
                    }
                    if (y0_2_9776 > self.g_DY1_6074.get()) {
                        self.g_DY1_6074.set(y0_2_9776);;
                    }
                    s_7073 = xa_7077;;
                    'l3: while (s_7073 <= xb_7078) {
                        'c3: {
                            p_7079 = ((y0_2_9776 * 256) + s_7073);;
                            d_3_9792 = (q_3_9772[2] - 1.2);;
                            if (d_3_9792 >= l_g_ZB_6067.get(p_7079)) {
                                break 'c3;
                            }
                            if (n_7074 < 0.16) {
                                v_4_9790 = r_7072;;
                            } else {
                                d_4_9793 = ((((s_7073 as f64) + 0.5) - x_7076) / (bw_7067 + 0.5));;
                                v_4_9790 = (if tr(T_7063._3_.get()) { (if (((d_4_9793 + ((1.0 - n_7074) * 0.8)) + ((self.f_h2_878_0((i32i(s_7073) >> (1 & 31)), ((i32i(j_7071) >> (1 & 31)) + (i_7062 * 7))) - 0.5) * 0.7)) < 0.1) { col_7083.get(1) } else { (if ((d_4_9793 > 0.35) || (n_7074 < 0.36)) { col_7083.get(2) } else { col_7083.get(0) }) }) } else { (if ((d_4_9793 < (-0.2)) && (m_7085 > 0.1)) { col_7083.get(1) } else { (if ((d_4_9793 > 0.3) || (m_7085 < 0.16)) { col_7083.get(2) } else { col_7083.get(0) }) }) });;
                                if ((wn_7082 > 0.02) && (if tr(T_7063._3_.get()) { (n_7074 > (((0.55 + (0.3 * (1.0 - wn_7082))) + (0.12 * self.f_h2_878_0((i32i(s_7073) >> (1 & 31)), i_7062))) - (0.1 * (1.0 - m::abs(d_4_9793))))) } else { ((m_7085 > ((0.3 + (0.7 * (1.0 - wn_7082))) - 0.0)) && (d_4_9793 < 0.55)) })) {
                                    v_4_9790 = sh_7080;;
                                }
                            }
                            self.g_RR_6091.set(v_4_9790[0]);;
                            self.g_RG_6092.set(v_4_9790[1]);;
                            self.g_RB_6093.set(v_4_9790[2]);;
                            self.f_put_906(p_7079, (q_3_9772[2] - 1.2));
                        }
                        s_7073 = s_7073 + 1;
                    }
                }
                j_7071 = j_7071 + 1;
            }
            i_7062 = i_7062 + 1;
        }
    }

    fn f_obj_904_1(&self, x_6518: i64, y_6519: f64, z_6520: i64, ux_6521: f64, uz_6522: f64, sl_6523: i64) {
        self.g_Opx_6076.set((x_6518 as f64));;
        self.g_Opy_6077.set(y_6519);;
        self.g_Opz_6078.set((z_6520 as f64));;
        self.g_Oux_6079.set(ux_6521);;
        self.g_Ouz_6080.set(uz_6522);;
        self.g_Osl_6081.set((sl_6523 as f64));;
    }

    fn f_bounds_907(&self, x0_6538: f64, x1_6539: f64, y0_6540: f64, y1_6541: f64, z0_6542: f64, z1_6543: f64) -> bool {
        let mut i_6544: i64 = 0;
        let mut lx_6545: f64 = f64::NAN;
        let mut ly_6546: f64 = f64::NAN;
        let mut lz_6547: f64 = f64::NAN;
        let mut X_6548: f64 = f64::NAN;
        let mut Y_6549: f64 = f64::NAN;
        let mut Z_6550: f64 = f64::NAN;
        let mut a0_6551: f64 = f64::NAN;
        let mut a1_6552: f64 = f64::NAN;
        let mut b0_6553: f64 = f64::NAN;
        let mut b1_6554: f64 = f64::NAN;
        let mut d_6555: f64 = f64::NAN;
        let mut k_6556: f64 = f64::NAN;
        let mut sx_6557: f64 = f64::NAN;
        let mut sy_6558: f64 = f64::NAN;
        a0_6551 = 1000000000.0;
        a1_6552 = -1000000000.0;
        b0_6553 = 1000000000.0;
        b1_6554 = -1000000000.0;
        i_6544 = 0;;
        'l1: while (i_6544 < 8) {
            lx_6545 = (if ((i32i(i_6544) & i32i(1)) != 0) { x1_6539 } else { x0_6538 });;
            ly_6546 = (if ((i32i(i_6544) & i32i(2)) != 0) { y1_6541 } else { y0_6540 });;
            lz_6547 = (if ((i32i(i_6544) & i32i(4)) != 0) { z1_6543 } else { z0_6542 });;
            X_6548 = ((self.g_Opx_6076.get() + (lx_6545 * self.g_Oux_6079.get())) - (lz_6547 * self.g_Ouz_6080.get()));;
            Z_6550 = (((self.g_Opz_6078.get() + (lx_6545 * self.g_Ouz_6080.get())) + (lz_6547 * self.g_Oux_6079.get())) - (-171.5664027004991));;
            Y_6549 = (((self.g_Opy_6077.get() + ly_6546) + (self.g_Osl_6081.get() * lx_6545)) - 99.60795744400255);;
            d_6555 = (((-0.45399049973954675) * Y_6549) + (0.8910065241883679 * Z_6550));;
            k_6556 = (205.0 / d_6555);;
            sx_6557 = (64.0 + (X_6548 * k_6556));;
            sy_6558 = (40.5 - (((0.8910065241883679 * Y_6549) + (0.45399049973954675 * Z_6550)) * k_6556));;
            if (sx_6557 < a0_6551) {
                a0_6551 = sx_6557;;
            }
            if (sx_6557 > a1_6552) {
                a1_6552 = sx_6557;;
            }
            if (sy_6558 < b0_6553) {
                b0_6553 = sy_6558;;
            }
            if (sy_6558 > b1_6554) {
                b1_6554 = sy_6558;;
            }
            i_6544 = i_6544 + 1;
        }
        self.g_bX0_6097.set(0.max(i64f(m::floor((a0_6551 * 2.0)))));;
        self.g_bX1_6098.set((256 - 1).min(i64f(m::ceil((a1_6552 * 2.0)))));;
        self.g_bY0_6099.set(0.max(i64f(m::floor((b0_6553 * 2.0)))));;
        self.g_bY1_6100.set((128 - 1).min(i64f(m::ceil((b1_6554 * 2.0)))));;
        if ((self.g_bX0_6097.get() > self.g_bX1_6098.get()) || (self.g_bY0_6099.get() > self.g_bY1_6100.get())) {
            return false;
        }
        if (self.g_bX0_6097.get() < self.g_DX0_6071.get()) {
            self.g_DX0_6071.set(self.g_bX0_6097.get());;
        }
        if (self.g_bX1_6098.get() > self.g_DX1_6072.get()) {
            self.g_DX1_6072.set(self.g_bX1_6098.get());;
        }
        if (self.g_bY0_6099.get() < self.g_DY0_6073.get()) {
            self.g_DY0_6073.set(self.g_bY0_6099.get());;
        }
        if (self.g_bY1_6100.get() > self.g_DY1_6074.get()) {
            self.g_DY1_6074.set(self.g_bY1_6100.get());;
        }
        return true;
    }

    fn f_shade_905_4(&self, c_6524: &Arr<f64>, nx_6525: i64, ny_6526: i64, nz1_6527: i64, k_6528: i64, em_6529: f64) {
        let l_g_Ld_6087 = self.g_Ld_6087.sl();
        let l_g_La_6085 = self.g_La_6085.sl();
        let l_g_Lb_6086 = self.g_Lb_6086.sl();
        let l_g_Lw_6089 = self.g_Lw_6089.sl();
        let l_g_Lh_6088 = self.g_Lh_6088.sl();
        let mut X_6530: f64 = f64::NAN;
        let mut Z_6531: f64 = f64::NAN;
        let mut d_6532: f64 = f64::NAN;
        let mut a_6533: f64 = f64::NAN;
        let mut s_6534: f64 = f64::NAN;
        let mut w_6535: f64 = f64::NAN;
        let mut s_2_9499: f64 = f64::NAN;
        X_6530 = (((nx_6525 as f64) * self.g_Oux_6079.get()) - ((nz1_6527 as f64) * self.g_Ouz_6080.get()));
        Z_6531 = (((nx_6525 as f64) * self.g_Ouz_6080.get()) + ((nz1_6527 as f64) * self.g_Oux_6079.get()));
        d_6532 = (((X_6530 * l_g_Ld_6087.get(0)) + ((ny_6526 as f64) * l_g_Ld_6087.get(1))) + (Z_6531 * l_g_Ld_6087.get(2)));
        a_6533 = ((0.8 + (0.24 * (ny_6526 as f64))) - (0.12 * Z_6531));
        s_6534 = (if (d_6532 > 0.0) { (d_6532 * self.g_OSF_6094.get()) } else { 0.0 });
        w_6535 = (self.g_Olm_6084.get() * ((0.75 + (0.25 * (ny_6526 as f64))) - (0.15 * Z_6531)));
        s_2_9499 = (if (s_6534 > 0.0) { ((s_6534 * 1.1) + 0.06) } else { 0.0 });;
        a_6533 = (a_6533 * (k_6528 as f64));;
        s_2_9499 = (s_2_9499 * (k_6528 as f64));;
        w_6535 = (w_6535 * (k_6528 as f64));;
        self.g_RR_6091.set(((c_6524.get(0) * (((((l_g_La_6085.get(0) * a_6533) + (l_g_Lb_6086.get(0) * s_2_9499)) + (l_g_Lw_6089.get(0) * w_6535)) * (1.0 - em_6529)) + (255.0 * em_6529))) / 255.0));;
        self.g_RG_6092.set(((c_6524.get(1) * (((((l_g_La_6085.get(1) * a_6533) + (l_g_Lb_6086.get(1) * s_2_9499)) + (l_g_Lw_6089.get(1) * w_6535)) * (1.0 - em_6529)) + (255.0 * em_6529))) / 255.0));;
        self.g_RB_6093.set(((c_6524.get(2) * (((((l_g_La_6085.get(2) * a_6533) + (l_g_Lb_6086.get(2) * s_2_9499)) + (l_g_Lw_6089.get(2) * w_6535)) * (1.0 - em_6529)) + (255.0 * em_6529))) / 255.0));;
        if ((self.g_Ofg_6083.get() > 0.01) && (em_6529 < 0.5)) {
            self.g_RR_6091.set((self.g_RR_6091.get() + ((l_g_Lh_6088.get(0) - self.g_RR_6091.get()) * self.g_Ofg_6083.get())));;
            self.g_RG_6092.set((self.g_RG_6092.get() + ((l_g_Lh_6088.get(1) - self.g_RG_6092.get()) * self.g_Ofg_6083.get())));;
            self.g_RB_6093.set((self.g_RB_6093.get() + ((l_g_Lh_6088.get(2) - self.g_RB_6093.get()) * self.g_Ofg_6083.get())));;
        }
    }

    fn f_shade_905_5(&self, c_6524: &Arr<f64>, nx_6525: i64, ny_6526: i64, nz1_6527: i64, k_6528: f64, em_6529: f64) {
        let l_g_Ld_6087 = self.g_Ld_6087.sl();
        let l_g_La_6085 = self.g_La_6085.sl();
        let l_g_Lb_6086 = self.g_Lb_6086.sl();
        let l_g_Lw_6089 = self.g_Lw_6089.sl();
        let l_g_Lh_6088 = self.g_Lh_6088.sl();
        let mut X_6530: f64 = f64::NAN;
        let mut Z_6531: f64 = f64::NAN;
        let mut d_6532: f64 = f64::NAN;
        let mut a_6533: f64 = f64::NAN;
        let mut s_6534: f64 = f64::NAN;
        let mut w_6535: f64 = f64::NAN;
        let mut s_2_9499: f64 = f64::NAN;
        X_6530 = (((nx_6525 as f64) * self.g_Oux_6079.get()) - ((nz1_6527 as f64) * self.g_Ouz_6080.get()));
        Z_6531 = (((nx_6525 as f64) * self.g_Ouz_6080.get()) + ((nz1_6527 as f64) * self.g_Oux_6079.get()));
        d_6532 = (((X_6530 * l_g_Ld_6087.get(0)) + ((ny_6526 as f64) * l_g_Ld_6087.get(1))) + (Z_6531 * l_g_Ld_6087.get(2)));
        a_6533 = ((0.8 + (0.24 * (ny_6526 as f64))) - (0.12 * Z_6531));
        s_6534 = (if (d_6532 > 0.0) { (d_6532 * self.g_OSF_6094.get()) } else { 0.0 });
        w_6535 = (self.g_Olm_6084.get() * ((0.75 + (0.25 * (ny_6526 as f64))) - (0.15 * Z_6531)));
        s_2_9499 = (if (s_6534 > 0.0) { ((s_6534 * 1.1) + 0.06) } else { 0.0 });;
        a_6533 = (a_6533 * k_6528);;
        s_2_9499 = (s_2_9499 * k_6528);;
        w_6535 = (w_6535 * k_6528);;
        self.g_RR_6091.set(((c_6524.get(0) * (((((l_g_La_6085.get(0) * a_6533) + (l_g_Lb_6086.get(0) * s_2_9499)) + (l_g_Lw_6089.get(0) * w_6535)) * (1.0 - em_6529)) + (255.0 * em_6529))) / 255.0));;
        self.g_RG_6092.set(((c_6524.get(1) * (((((l_g_La_6085.get(1) * a_6533) + (l_g_Lb_6086.get(1) * s_2_9499)) + (l_g_Lw_6089.get(1) * w_6535)) * (1.0 - em_6529)) + (255.0 * em_6529))) / 255.0));;
        self.g_RB_6093.set(((c_6524.get(2) * (((((l_g_La_6085.get(2) * a_6533) + (l_g_Lb_6086.get(2) * s_2_9499)) + (l_g_Lw_6089.get(2) * w_6535)) * (1.0 - em_6529)) + (255.0 * em_6529))) / 255.0));;
        if ((self.g_Ofg_6083.get() > 0.01) && (em_6529 < 0.5)) {
            self.g_RR_6091.set((self.g_RR_6091.get() + ((l_g_Lh_6088.get(0) - self.g_RR_6091.get()) * self.g_Ofg_6083.get())));;
            self.g_RG_6092.set((self.g_RG_6092.get() + ((l_g_Lh_6088.get(1) - self.g_RG_6092.get()) * self.g_Ofg_6083.get())));;
            self.g_RB_6093.set((self.g_RB_6093.get() + ((l_g_Lh_6088.get(2) - self.g_RB_6093.get()) * self.g_Ofg_6083.get())));;
        }
    }

    fn f_faces_908(&self, c_6559: &Arr<f64>, ct_6560: &Arr<f64>, em_6561: f64) {
        let l_g_F0_6102 = self.g_F0_6102.sl();
        let l_g_F1_6103 = self.g_F1_6103.sl();
        let l_g_F2_6104 = self.g_F2_6104.sl();
        self.f_shade_905_4(&c_6559, (-1), 0, 0, 1, em_6561);
        l_g_F0_6102.set(1, self.g_RR_6091.get());;
        l_g_F1_6103.set(1, self.g_RG_6092.get());;
        l_g_F2_6104.set(1, self.g_RB_6093.get());;
        self.f_shade_905_4(&c_6559, 1, 0, 0, 1, em_6561);
        l_g_F0_6102.set(2, self.g_RR_6091.get());;
        l_g_F1_6103.set(2, self.g_RG_6092.get());;
        l_g_F2_6104.set(2, self.g_RB_6093.get());;
        self.f_shade_905_4(&c_6559, 0, 0, (-1), 1, em_6561);
        l_g_F0_6102.set(3, self.g_RR_6091.get());;
        l_g_F1_6103.set(3, self.g_RG_6092.get());;
        l_g_F2_6104.set(3, self.g_RB_6093.get());;
        self.f_shade_905_4(&c_6559, 0, 0, 1, 1, em_6561);
        l_g_F0_6102.set(4, self.g_RR_6091.get());;
        l_g_F1_6103.set(4, self.g_RG_6092.get());;
        l_g_F2_6104.set(4, self.g_RB_6093.get());;
        self.f_shade_905_4(&(if ((self.g_Osn_6082.get() > 0.02) && !tr(em_6561)) { self.f_mx3_876(&ct_6560, &self.g_K_WHI_6053, self.g_Osn_6082.get()) } else { ct_6560.clone() }), 0, 1, 0, 1, em_6561);
        l_g_F0_6102.set(5, self.g_RR_6091.get());;
        l_g_F1_6103.set(5, self.g_RG_6092.get());;
        l_g_F2_6104.set(5, self.g_RB_6093.get());;
        self.f_shade_905_5(&c_6559, 0, (-1), 0, 0.7, em_6561);
        l_g_F0_6102.set(6, self.g_RR_6091.get());;
        l_g_F1_6103.set(6, self.g_RG_6092.get());;
        l_g_F2_6104.set(6, self.g_RB_6093.get());;
    }

    fn f_pbox_909(&self, x0_6562: f64, x1_6563: f64, y0_6564: f64, y1_6565: f64, z0_6566: f64, z1_6567: f64, c_6568: &Arr<f64>, ct_6569: &Arr<f64>, em_6570: f64, tex_6571: u16) {
        let l_g_ZB_6067 = self.g_ZB_6067.sl();
        let l_g_F0_6102 = self.g_F0_6102.sl();
        let l_g_F1_6103 = self.g_F1_6103.sl();
        let l_g_F2_6104 = self.g_F2_6104.sl();
        let mut ax_6572: f64 = f64::NAN;
        let mut az_6573: f64 = f64::NAN;
        let mut ox_6574: f64 = f64::NAN;
        let mut oz_6575: f64 = f64::NAN;
        let mut oy_6576: f64 = f64::NAN;
        let mut i_6577: i64 = 0;
        let mut j_6578: i64 = 0;
        let mut cy_6580: f64 = f64::NAN;
        let mut wx_6581: f64 = f64::NAN;
        let mut wy_6582: f64 = f64::NAN;
        let mut wz_6583: f64 = f64::NAN;
        let mut dx_6584: f64 = f64::NAN;
        let mut dy_6585: f64 = f64::NAN;
        let mut dz_6586: f64 = f64::NAN;
        let mut t0_6587: f64 = f64::NAN;
        let mut t1_6588: f64 = f64::NAN;
        let mut a_6589: f64 = f64::NAN;
        let mut b_6590: f64 = f64::NAN;
        let mut f_6591: i64 = 0;
        let mut p_6592: i64 = 0;
        let mut u_6593: f64 = f64::NAN;
        let mut v_6594: f64 = f64::NAN;
        let mut a_2_9518: f64 = f64::NAN;
        let mut a_3_9519: f64 = f64::NAN;
        let mut b_2_9521: f64 = f64::NAN;
        let mut b_3_9522: f64 = f64::NAN;
        if !self.f_bounds_907(x0_6562, x1_6563, y0_6564, y1_6565, z0_6566, z1_6567) {
            return;
        }
        self.f_faces_908(&c_6568, &{ let t0 = ct_6569.clone(); if t0.some() { t0 } else { c_6568.clone() } }, { let t1 = em_6570; if tr(t1) { t1 } else { 0.0 } });
        ax_6572 = (-self.g_Opx_6076.get());
        az_6573 = ((-171.5664027004991) - self.g_Opz_6078.get());
        ox_6574 = ((ax_6572 * self.g_Oux_6079.get()) + (az_6573 * self.g_Ouz_6080.get()));
        oz_6575 = (((-ax_6572) * self.g_Ouz_6080.get()) + (az_6573 * self.g_Oux_6079.get()));
        oy_6576 = ((99.60795744400255 - self.g_Opy_6077.get()) - (self.g_Osl_6081.get() * ox_6574));
        j_6578 = self.g_bY0_6099.get();;
        'l1: while (j_6578 <= self.g_bY1_6100.get()) {
            cy_6580 = ((40.5 - (((j_6578 as f64) + 0.5) * 0.5)) / 205.0);;
            wy_6582 = ((-0.45399049973954675) + (0.8910065241883679 * cy_6580));;
            wz_6583 = (0.8910065241883679 + (0.45399049973954675 * cy_6580));;
            i_6577 = self.g_bX0_6097.get();;
            'l2: while (i_6577 <= self.g_bX1_6098.get()) {
                'c2: {
                    wx_6581 = (((((i_6577 as f64) + 0.5) * 0.5) - 64.0) / 205.0);;
                    dx_6584 = (((wx_6581 * self.g_Oux_6079.get()) + (wz_6583 * self.g_Ouz_6080.get())) + 1e-7);;
                    dz_6586 = ((((-wx_6581) * self.g_Ouz_6080.get()) + (wz_6583 * self.g_Oux_6079.get())) + 1e-7);;
                    dy_6585 = (wy_6582 - (self.g_Osl_6081.get() * dx_6584));;
                    a_6589 = ((x0_6562 - ox_6574) / dx_6584);;
                    b_6590 = ((x1_6563 - ox_6574) / dx_6584);;
                    f_6591 = 1;;
                    if (a_6589 > b_6590) {
                        t0_6587 = b_6590;;
                        t1_6588 = a_6589;;
                        f_6591 = 2;;
                    } else {
                        t0_6587 = a_6589;;
                        t1_6588 = b_6590;;
                    }
                    a_2_9518 = ((z0_6566 - oz_6575) / dz_6586);;
                    b_2_9521 = ((z1_6567 - oz_6575) / dz_6586);;
                    if (a_2_9518 > b_2_9521) {
                        if (b_2_9521 > t0_6587) {
                            t0_6587 = b_2_9521;;
                            f_6591 = 4;;
                        }
                        if (a_2_9518 < t1_6588) {
                            t1_6588 = a_2_9518;;
                        }
                    } else {
                        if (a_2_9518 > t0_6587) {
                            t0_6587 = a_2_9518;;
                            f_6591 = 3;;
                        }
                        if (b_2_9521 < t1_6588) {
                            t1_6588 = b_2_9521;;
                        }
                    }
                    if (t0_6587 >= t1_6588) {
                        break 'c2;
                    }
                    a_3_9519 = ((y0_6564 - oy_6576) / dy_6585);;
                    b_3_9522 = ((y1_6565 - oy_6576) / dy_6585);;
                    if (a_3_9519 > b_3_9522) {
                        if (b_3_9522 > t0_6587) {
                            t0_6587 = b_3_9522;;
                            f_6591 = 5;;
                        }
                        if (a_3_9519 < t1_6588) {
                            t1_6588 = a_3_9519;;
                        }
                    } else {
                        if (a_3_9519 > t0_6587) {
                            t0_6587 = a_3_9519;;
                            f_6591 = 6;;
                        }
                        if (b_3_9522 < t1_6588) {
                            t1_6588 = b_3_9522;;
                        }
                    }
                    if (t0_6587 >= t1_6588) {
                        break 'c2;
                    }
                    p_6592 = ((j_6578 * 256) + i_6577);;
                    if (t0_6587 >= l_g_ZB_6067.get(p_6592)) {
                        break 'c2;
                    }
                    self.g_RR_6091.set(l_g_F0_6102.get(f_6591));;
                    self.g_RG_6092.set(l_g_F1_6103.get(f_6591));;
                    self.g_RB_6093.set(l_g_F2_6104.get(f_6591));;
                    if (tex_6571.some() && (f_6591 < 5)) {
                        u_6593 = (if (f_6591 < 3) { (oz_6575 + (dz_6586 * t0_6587)) } else { (ox_6574 + (dx_6584 * t0_6587)) });;
                        v_6594 = (oy_6576 + (dy_6585 * t0_6587));;
                        self.call1(tex_6571, (f_6591 as f64), u_6593, v_6594);
                    }
                    self.f_put_906(p_6592, t0_6587);
                }
                i_6577 = i_6577 + 1;
            }
            j_6578 = j_6578 + 1;
        }
    }

    fn f_obj_904_2(&self, x_6518: i64, y_6519: f64, z_6520: f64, ux_6521: i64, uz_6522: i64, sl_6523: i64) {
        self.g_Opx_6076.set((x_6518 as f64));;
        self.g_Opy_6077.set(y_6519);;
        self.g_Opz_6078.set(z_6520);;
        self.g_Oux_6079.set((ux_6521 as f64));;
        self.g_Ouz_6080.set((uz_6522 as f64));;
        self.g_Osl_6081.set((sl_6523 as f64));;
    }

    fn f_shade_905_6(&self, c_6524: &Arr<f64>, nx_6525: i64, ny_6526: f64, nz1_6527: i64, k_6528: f64, em_6529: i64) {
        let l_g_Ld_6087 = self.g_Ld_6087.sl();
        let l_g_La_6085 = self.g_La_6085.sl();
        let l_g_Lb_6086 = self.g_Lb_6086.sl();
        let l_g_Lw_6089 = self.g_Lw_6089.sl();
        let l_g_Lh_6088 = self.g_Lh_6088.sl();
        let mut X_6530: f64 = f64::NAN;
        let mut Z_6531: f64 = f64::NAN;
        let mut d_6532: f64 = f64::NAN;
        let mut a_6533: f64 = f64::NAN;
        let mut s_6534: f64 = f64::NAN;
        let mut w_6535: f64 = f64::NAN;
        let mut s_2_9499: f64 = f64::NAN;
        X_6530 = (((nx_6525 as f64) * self.g_Oux_6079.get()) - ((nz1_6527 as f64) * self.g_Ouz_6080.get()));
        Z_6531 = (((nx_6525 as f64) * self.g_Ouz_6080.get()) + ((nz1_6527 as f64) * self.g_Oux_6079.get()));
        d_6532 = (((X_6530 * l_g_Ld_6087.get(0)) + (ny_6526 * l_g_Ld_6087.get(1))) + (Z_6531 * l_g_Ld_6087.get(2)));
        a_6533 = ((0.8 + (0.24 * ny_6526)) - (0.12 * Z_6531));
        s_6534 = (if (d_6532 > 0.0) { (d_6532 * self.g_OSF_6094.get()) } else { 0.0 });
        w_6535 = (self.g_Olm_6084.get() * ((0.75 + (0.25 * ny_6526)) - (0.15 * Z_6531)));
        s_2_9499 = (if (s_6534 > 0.0) { ((s_6534 * 1.1) + 0.06) } else { 0.0 });;
        a_6533 = (a_6533 * k_6528);;
        s_2_9499 = (s_2_9499 * k_6528);;
        w_6535 = (w_6535 * k_6528);;
        self.g_RR_6091.set(((c_6524.get(0) * (((((l_g_La_6085.get(0) * a_6533) + (l_g_Lb_6086.get(0) * s_2_9499)) + (l_g_Lw_6089.get(0) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RG_6092.set(((c_6524.get(1) * (((((l_g_La_6085.get(1) * a_6533) + (l_g_Lb_6086.get(1) * s_2_9499)) + (l_g_Lw_6089.get(1) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RB_6093.set(((c_6524.get(2) * (((((l_g_La_6085.get(2) * a_6533) + (l_g_Lb_6086.get(2) * s_2_9499)) + (l_g_Lw_6089.get(2) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        if ((self.g_Ofg_6083.get() > 0.01) && ((em_6529 as f64) < 0.5)) {
            self.g_RR_6091.set((self.g_RR_6091.get() + ((l_g_Lh_6088.get(0) - self.g_RR_6091.get()) * self.g_Ofg_6083.get())));;
            self.g_RG_6092.set((self.g_RG_6092.get() + ((l_g_Lh_6088.get(1) - self.g_RG_6092.get()) * self.g_Ofg_6083.get())));;
            self.g_RB_6093.set((self.g_RB_6093.get() + ((l_g_Lh_6088.get(2) - self.g_RB_6093.get()) * self.g_Ofg_6083.get())));;
        }
    }

    fn f_pwheel_911(&self, xc_6630: f64, yc_6631: f64, r_6632: f64, zs_6633: f64, ph_6634: f64, rim_6635: &Arr<f64>, face_6636: &Arr<f64>) {
        let l_g_ZB_6067 = self.g_ZB_6067.sl();
        let mut ax_6637: f64 = f64::NAN;
        let mut az_6638: f64 = f64::NAN;
        let mut ox_6639: f64 = f64::NAN;
        let mut oz_6640: f64 = f64::NAN;
        let mut oy_6641: f64 = f64::NAN;
        let mut s_6642: f64 = f64::NAN;
        let mut i_6643: i64 = 0;
        let mut j_6644: i64 = 0;
        let mut cy_6645: f64 = f64::NAN;
        let mut wx_6646: f64 = f64::NAN;
        let mut wy_6647: f64 = f64::NAN;
        let mut wz_6648: f64 = f64::NAN;
        let mut dx_6649: f64 = f64::NAN;
        let mut dy_6650: f64 = f64::NAN;
        let mut dz_6651: f64 = f64::NAN;
        let mut t_6652: f64 = f64::NAN;
        let mut x_6653: f64 = f64::NAN;
        let mut y_6654: f64 = f64::NAN;
        let mut p_6655: i64 = 0;
        let mut d_6656: f64 = f64::NAN;
        let mut a_6657: f64 = f64::NAN;
        let mut cs_6658: f64 = f64::NAN;
        let mut sn_6659: f64 = f64::NAN;
        ax_6637 = (-self.g_Opx_6076.get());
        az_6638 = ((-171.5664027004991) - self.g_Opz_6078.get());
        ox_6639 = ((ax_6637 * self.g_Oux_6079.get()) + (az_6638 * self.g_Ouz_6080.get()));
        oz_6640 = (((-ax_6637) * self.g_Ouz_6080.get()) + (az_6638 * self.g_Oux_6079.get()));
        oy_6641 = ((99.60795744400255 - self.g_Opy_6077.get()) - (self.g_Osl_6081.get() * ox_6639));
        s_6642 = (if (oz_6640 < 0.0) { (-zs_6633) } else { zs_6633 });
        if !self.f_bounds_907((xc_6630 - r_6632), (xc_6630 + r_6632), (yc_6631 - r_6632), (yc_6631 + r_6632), s_6642, (s_6642 + 0.01)) {
            return;
        }
        self.f_shade_905_6(&rim_6635, 0, 0.3, (if (oz_6640 < 0.0) { (-1) } else { 1 }), 1.05, 0);
        self.g_TXA_6106.set(0, self.g_RR_6091.get());;
        self.g_TXA_6106.set(1, self.g_RG_6092.get());;
        self.g_TXA_6106.set(2, self.g_RB_6093.get());;
        self.f_shade_905_3(&face_6636, 0, 0, (if (oz_6640 < 0.0) { (-1) } else { 1 }), 1, 0);
        self.g_TXB_6107.set(0, self.g_RR_6091.get());;
        self.g_TXB_6107.set(1, self.g_RG_6092.get());;
        self.g_TXB_6107.set(2, self.g_RB_6093.get());;
        cs_6658 = m::cos(ph_6634);
        sn_6659 = m::sin(ph_6634);
        j_6644 = self.g_bY0_6099.get();;
        'l1: while (j_6644 <= self.g_bY1_6100.get()) {
            cy_6645 = ((40.5 - (((j_6644 as f64) + 0.5) * 0.5)) / 205.0);;
            wy_6647 = ((-0.45399049973954675) + (0.8910065241883679 * cy_6645));;
            wz_6648 = (0.8910065241883679 + (0.45399049973954675 * cy_6645));;
            i_6643 = self.g_bX0_6097.get();;
            'l2: while (i_6643 <= self.g_bX1_6098.get()) {
                'c2: {
                    wx_6646 = (((((i_6643 as f64) + 0.5) * 0.5) - 64.0) / 205.0);;
                    dx_6649 = (((wx_6646 * self.g_Oux_6079.get()) + (wz_6648 * self.g_Ouz_6080.get())) + 1e-7);;
                    dz_6651 = ((((-wx_6646) * self.g_Ouz_6080.get()) + (wz_6648 * self.g_Oux_6079.get())) + 1e-7);;
                    dy_6650 = (wy_6647 - (self.g_Osl_6081.get() * dx_6649));;
                    t_6652 = ((s_6642 - oz_6640) / dz_6651);;
                    if (t_6652 < 0.0) {
                        break 'c2;
                    }
                    x_6653 = ((ox_6639 + (dx_6649 * t_6652)) - xc_6630);;
                    y_6654 = ((oy_6641 + (dy_6650 * t_6652)) - yc_6631);;
                    d_6656 = ((x_6653 * x_6653) + (y_6654 * y_6654));;
                    if (d_6656 > (r_6632 * r_6632)) {
                        break 'c2;
                    }
                    p_6655 = ((j_6644 * 256) + i_6643);;
                    if ((t_6652 - 0.15) >= l_g_ZB_6067.get(p_6655)) {
                        break 'c2;
                    }
                    a_6657 = ((x_6653 * cs_6658) - (y_6654 * sn_6659));;
                    if ((d_6656 > ((r_6632 * r_6632) * 0.62)) || (a_6657 > (r_6632 * 0.25))) {
                        self.g_RR_6091.set(self.g_TXA_6106.get(0));;
                        self.g_RG_6092.set(self.g_TXA_6106.get(1));;
                        self.g_RB_6093.set(self.g_TXA_6106.get(2));;
                    } else {
                        self.g_RR_6091.set(self.g_TXB_6107.get(0));;
                        self.g_RG_6092.set(self.g_TXB_6107.get(1));;
                        self.g_RB_6093.set(self.g_TXB_6107.get(2));;
                    }
                    self.f_put_906(p_6655, (t_6652 - 0.15));
                }
                i_6643 = i_6643 + 1;
            }
            j_6644 = j_6644 + 1;
        }
    }

    fn f_wheels_917(&self, L_6677: &Arr<f64>, r_6678: f64, z_6679: f64, ph_6680: f64, rim_6681: &Arr<f64>, face_6682: &Arr<f64>) {
        let mut i_6683: i64 = 0;
        i_6683 = 0;
        'l1: while (i_6683 < L_6677.len()) {
            self.f_pwheel_911(L_6677.get(i_6683), (r_6678 + 0.3), r_6678, z_6679, ((ph_6680 / r_6678) + ((i_6683 as f64) * 0.9)), &rim_6681, &face_6682);
            i_6683 = i_6683 + 1;
        }
    }

    fn f_shunter_927(&self, ph_6707: f64) {
        self.f_wheels_917(&self.g_W5_6150, 1.2, 1.8, ph_6707, &self.g_GOL_6118, &self.g_GRE_6124);
        self.f_pbox_909(-5.0, 5.0, 1.8, 2.8, -2.0, 2.0, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.f_pbox_909(-1.0, 4.6, 2.8, 5.2, (-1.5), 1.5, &self.g_GRE_6124, &self.g_GRE_6124, f64::NAN, <u16>::u());
        self.f_pbox_909(3.0, 4.0, 5.2, 6.6, (-0.5), 0.5, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.g_CBX_6141.set((-3.6));;
        self.f_pbox_909((-4.4), (-0.8), 2.8, 7.0, (-2.1), 2.1, &self.g_GRE_6124, &self.g_GRE_6124, 0.0, 915);
        self.f_pbox_909((-4.8), (-0.4), 7.0, 7.7, (-2.3), 2.3, &self.g_YEL_6123, &self.g_YEL_6123, f64::NAN, <u16>::u());
    }

    fn f_obj_904_3(&self, x_6518: i64, y_6519: i64, z_6520: i64, ux_6521: i64, uz_6522: i64, sl_6523: i64) {
        self.g_Opx_6076.set((x_6518 as f64));;
        self.g_Opy_6077.set((y_6519 as f64));;
        self.g_Opz_6078.set((z_6520 as f64));;
        self.g_Oux_6079.set((ux_6521 as f64));;
        self.g_Ouz_6080.set((uz_6522 as f64));;
        self.g_Osl_6081.set((sl_6523 as f64));;
    }

    fn f_obj_904_4(&self, x_6518: f64, y_6519: f64, z_6520: f64, ux_6521: i64, uz_6522: i64, sl_6523: i64) {
        self.g_Opx_6076.set(x_6518);;
        self.g_Opy_6077.set(y_6519);;
        self.g_Opz_6078.set(z_6520);;
        self.g_Oux_6079.set((ux_6521 as f64));;
        self.g_Ouz_6080.set((uz_6522 as f64));;
        self.g_Osl_6081.set((sl_6523 as f64));;
    }

    fn f_yard_973(&self, S_7056: &R<S6>) {
        let mut a_7057: f64 = f64::NAN;
        let mut ux_7058: f64 = f64::NAN;
        let mut uz_7059: f64 = f64::NAN;
        let mut d_7060: f64 = f64::NAN;
        a_7057 = ((S_7056.ta_.get() * std::f64::consts::PI) + (std::f64::consts::PI / 2.0));
        ux_7058 = m::cos(a_7057);
        uz_7059 = m::sin(a_7057);
        self.f_obj_904_1(29, 0.6, 24, ux_7058, uz_7059, 0);
        self.f_pbox_909((-8.4), 8.4, 0.0, 0.9, (-2.4), 2.4, &self.g_NAV_6119, &self.g_TAR_6130, f64::NAN, <u16>::u());
        self.f_pbox_909((-8.4), 8.4, 0.9, 1.4, 1.2, 1.7, &self.g_K_WHI_6053, &self.g_K_WHI_6053, f64::NAN, <u16>::u());
        self.f_pbox_909((-8.4), 8.4, 0.9, 1.4, (-1.7), (-1.2), &self.g_K_WHI_6053, &self.g_K_WHI_6053, f64::NAN, <u16>::u());
        d_7060 = S_7056.tx_.get();;
        if (d_7060 < 14.6) {
            if (d_7060 > 0.01) {
                self.f_obj_904_2(29, 0.9, (24.0 + d_7060), 0, (if (S_7056.tt_.get() < 20.0) { (-1) } else { 1 }), 0);
                if (S_7056.tt_.get() >= 20.0) {
                    self.f_obj_904_2(29, 0.9, (24.0 + d_7060), 0, 1, 0);
                }
            } else {
                self.f_obj_904_1(29, 0.9, 24, (((-ux_7058) * -1.0) * ((0 - 1) as f64)), (((-uz_7059) * -1.0) * ((0 - 1) as f64)), 0);
            }
            if (self.g_Opz_6078.get() < 34.0) {
                self.f_shunter_927(((15.0 - d_7060) * ((if (S_7056.tt_.get() < 20.0) { 1 } else { (-1) }) as f64)));
            }
        }
        self.f_obj_904_3(14, 1, 19, 1, 0, 0);
        self.f_pbox_909((-4.5), 4.5, 1.0, 4.4, (-2.2), 2.2, &self.g_CRB_6266, &self.g_TAR_6130, f64::NAN, <u16>::u());
        self.f_pbox_909(-4.0, 4.0, 4.3, 5.0, (-1.8), 1.8, &self.g_COA_6126, &self.g_COA_6126, f64::NAN, <u16>::u());
        self.f_obj_904_4(3.5, 0.8, 22.5, 1, 0, 0);
        self.f_pbox_909(-3.0, 3.0, 0.0, 1.3, (-2.4), 2.4, &self.g_COA_6126, &self.g_COA_6126, f64::NAN, <u16>::u());
        self.f_pbox_909((-1.9), 1.7, 1.3, 2.5, (-1.4), 1.4, &self.g_COA_6126, &self.g_COA_6126, f64::NAN, <u16>::u());
        self.f_pbox_909((-0.8), 0.7, 2.5, 3.2, (-0.7), 0.7, &self.g_COA_6126, &self.g_COA_6126, f64::NAN, <u16>::u());
    }

    fn f_obj_904_5(&self, x_6518: i64, y_6519: i64, z_6520: f64, ux_6521: f64, uz_6522: f64, sl_6523: i64) {
        self.g_Opx_6076.set((x_6518 as f64));;
        self.g_Opy_6077.set((y_6519 as f64));;
        self.g_Opz_6078.set(z_6520);;
        self.g_Oux_6079.set(ux_6521);;
        self.g_Ouz_6080.set(uz_6522);;
        self.g_Osl_6081.set((sl_6523 as f64));;
    }

    fn f_crane_971(&self, S_7041: &R<S6>) {
        let mut u_7042: f64 = f64::NAN;
        let mut a_7043: f64 = f64::NAN;
        let mut d_7044: f64 = f64::NAN;
        let mut g_7045: f64 = f64::NAN;
        let mut x_7046: i64 = 0;
        let mut z_7047: f64 = f64::NAN;
        let mut L_7048: f64 = f64::NAN;
        let mut ux_7049: f64 = f64::NAN;
        let mut uz_7050: f64 = f64::NAN;
        let mut hy_7051: f64 = f64::NAN;
        let mut f_7052: bool = false;
        let mut d_2_9769: f64 = f64::NAN;
        u_7042 = ((S_7041.cr_.get() % 16.0) / 16.0);
        x_7046 = 9;
        z_7047 = 28.5;
        L_7048 = 8.6;
        hy_7051 = 11.5;
        a_7043 = (if (u_7042 < 0.1) { 0.0 } else { (if (u_7042 < 0.4) { self.f_sm_875(((u_7042 - 0.1) / 0.3)) } else { (if (u_7042 < 0.56) { 1.0 } else { (if (u_7042 < 0.9) { (1.0 - self.f_sm_875(((u_7042 - 0.56) / 0.34))) } else { 0.0 }) }) }) });;
        d_7044 = (if (u_7042 < 0.1) { (1.0 - self.f_sm_875((u_7042 / 0.1))) } else { (if (u_7042 < 0.4) { 0.0 } else { (if (u_7042 < 0.56) { (self.f_sm_875(m::min(((u_7042 - 0.4) / 0.06), ((0.56 - u_7042) / 0.06))) * 0.55) } else { (if (u_7042 > 0.9) { self.f_sm_875(((u_7042 - 0.9) / 0.1)) } else { 0.0 }) }) }) });;
        f_7052 = ((u_7042 > 0.02) && (u_7042 < 0.47));;
        g_7045 = ((-2.5) + (2.0 * a_7043));;
        ux_7049 = m::cos(g_7045);;
        uz_7050 = m::sin(g_7045);;
        self.f_obj_904_5(x_7046, 1, z_7047, ux_7049, uz_7050, 0);
        self.f_pbox_909((-1.8), 1.8, 0.0, 1.2, (-1.8), 1.8, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.f_pbox_909((-1.1), 1.1, 1.2, 7.0, (-1.1), 1.1, &self.g_CRB_6266, &self.g_CRB_6266, f64::NAN, <u16>::u());
        self.f_pbox_909(-3.0, 1.6, 7.0, 10.0, (-1.6), 1.6, &self.g_CRB_6266, &self.g_SIV_6132, 0.0, 972);
        self.f_pbox_909(1.0, (L_7048 + 0.4), 10.0, 11.0, (-0.45), 0.45, &self.g_ORA_6125, &self.g_ORA_6125, f64::NAN, <u16>::u());
        self.f_pbox_909((-3.4), -2.0, 7.2, 9.4, (-1.2), 1.2, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        d_2_9769 = (8.6 - (d_7044 * 6.4));;
        self.f_pbox_909((L_7048 - 0.25), (L_7048 + 0.25), (d_2_9769 + 1.4), 10.2, (-0.25), 0.25, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.f_pbox_909((L_7048 - 1.2), (L_7048 + 1.2), d_2_9769, (d_2_9769 + 1.6), -1.0, 1.0, &(if f_7052 { self.g_COA_6126.clone() } else { self.g_SIV_6132.clone() }), &self.g_SIV_6132, f64::NAN, <u16>::u());
        S_7041.cu_.set(u_7042);;
    }

    fn f_obj_904_6(&self, x_6518: f64, y_6519: i64, z_6520: i64, ux_6521: i64, uz_6522: i64, sl_6523: i64) {
        self.g_Opx_6076.set(x_6518);;
        self.g_Opy_6077.set((y_6519 as f64));;
        self.g_Opz_6078.set((z_6520 as f64));;
        self.g_Oux_6079.set((ux_6521 as f64));;
        self.g_Ouz_6080.set((uz_6522 as f64));;
        self.g_Osl_6081.set((sl_6523 as f64));;
    }

    fn f_gates_969(&self, S_7029: &R<S6>) {
        let mut i_7030: i64 = 0;
        let mut z_7031: i64 = 0;
        let mut a_7032: f64 = f64::NAN;
        let mut c_7033: f64 = f64::NAN;
        let mut s_7034: f64 = f64::NAN;
        let mut k_7035: i64 = 0;
        let mut bl_7036: bool = false;
        a_7032 = (1.45 * (1.0 - self.f_sm_875(S_7029.gt_.get())));
        c_7033 = m::cos(a_7032);
        s_7034 = m::sin(a_7032);
        bl_7036 = ((S_7029.gt_.get() > 0.05) && ((S_7029.t_.get() % 1.1) < 0.55));
        i_7030 = 0;;
        'l1: while (i_7030 < 2) {
            z_7031 = (if (i_7030 != 0) { 15 } else { 5 });;
            self.f_obj_904_6((-24.4), 1, z_7031, 1, 0, 0);
            self.f_pbox_909((-0.6), 0.6, 0.0, 5.4, (-0.5), 0.5, &self.g_K_WHI_6053, &self.g_K_WHI_6053, f64::NAN, <u16>::u());
            self.f_pbox_909((-0.75), 0.75, 4.2, 5.8, (-0.8), 0.4, &(if ((bl_7036 == !(i_7030 != 0)) && (S_7029.gt_.get() > 0.05)) { self.g_LRD_6245.clone() } else { self.g_NAV_6119.clone() }), &self.g_NAV_6119, (if ((bl_7036 == !(i_7030 != 0)) && (S_7029.gt_.get() > 0.05)) { 0.95 } else { 0.0 }), <u16>::u());
            k_7035 = 0;;
            'l2: while (k_7035 < 4) {
                self.f_pbox_909((0.4 + (((k_7035 as f64) * 1.75) * c_7033)), ((0.5 + ((((k_7035 + 1) as f64) * 1.75) * c_7033)) + 0.25), (2.6 + (((k_7035 as f64) * 1.75) * s_7034)), (3.4 + ((((k_7035 + 1) as f64) * 1.75) * s_7034)), (-0.35), 0.35, &self.g_GTC_6244.get((i32i(k_7035) & i32i(1))), &self.g_GTC_6244.get((i32i(k_7035) & i32i(1))), 0.1, <u16>::u());
                k_7035 = k_7035 + 1;
            }
            i_7030 = i_7030 + 1;
        }
    }

    fn f_signal_970(&self, x_7037: f64, y_7038: f64, z_7039: f64, go_7040: bool) {
        self.f_obj_904_4(x_7037, y_7038, z_7039, 1, 0, 0);
        self.f_pbox_909((-0.5), 0.5, 0.0, 8.0, (-0.4), 0.4, &self.g_K_WHI_6053, &self.g_K_WHI_6053, f64::NAN, <u16>::u());
        self.f_pbox_909((-2.5), 2.5, 6.0, 14.0, (-0.6), 0.5, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.f_pbox_909((-1.8), 1.8, 9.8, 13.4, (-0.8), (-0.5), &(if go_7040 { self.g_NAV_6119.clone() } else { self.g_LRD_6245.clone() }), &self.g_NAV_6119, ((if go_7040 { 0 } else { 1 }) as f64), <u16>::u());
        self.f_pbox_909(-1.0, 1.0, 7.0, 8.9, (-0.8), (-0.5), &(if go_7040 { self.g_LGN_6246.clone() } else { self.g_NAV_6119.clone() }), &self.g_NAV_6119, ((if go_7040 { 1 } else { 0 }) as f64), <u16>::u());
    }

    fn f_lampHeads_984(&self, S_7132: &R<S6>) {
        let mut i_7133: i64 = 0;
        let mut L_7134: [f64; 4] = <[f64; 4]>::u();
        let mut q_7135: [f64; 4] = <[f64; 4]>::u();
        let mut n_7137: f64 = f64::NAN;
        n_7137 = (((self.g_V_6199.dy_.get() * 0.5) + (self.g_V_6199.du_.get() * 0.8)) + self.g_V_6199.ni_.get());
        i_7133 = 0;;
        'l1: while (i_7133 < 5) {
            'c1: {
                L_7134 = self.g_LAMPS_6032.get(i_7133);;
                if (i_7133 == 3) {
                    break 'c1;
                }
                q_7135 = self.f_prj_880(L_7134[0], L_7134[1], L_7134[2]);;
                if (i_7133 != 6) {
                    self.f_obj_904_4(L_7134[0], 0.5, L_7134[2], 1, 0, 0);
                    self.g_OSF_6094.set(0.6);;
                    self.g_Olm_6084.set(0.4);;
                    self.g_Ofg_6083.set((self.g_V_6199.fg_.get() * self.f_fogAt_966(L_7134[0], 5.0, L_7134[2])));;
                    self.f_pbox_909((-0.3), 0.3, 0.0, (L_7134[1] - 0.6), (-0.3), 0.3, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
                    self.f_pbox_909((-0.9), 0.9, (L_7134[1] - 0.8), (L_7134[1] + 0.5), (-0.7), 0.7, &self.g_WLT_6129, &self.g_NAV_6119, (S_7132.lamp_.r().get(i_7133) * self.g_V_6199.lm_.get()), <u16>::u());
                }
            }
            i_7133 = i_7133 + 1;
        }
    }

    fn f_still_999(&self, S_7247: &R<S6>) {
        self.g_Osn_6082.set((S_7247.sn_.get() * 0.9));;
        self.g_Olm_6084.set((0.4 * S_7247.lamp_.r().get(3)));;
        self.g_OSF_6094.set(1.0);;
        self.g_Ofg_6083.set((self.g_V_6199.fg_.get() * 0.42));;
        self.f_yard_973(&S_7247);
        self.f_crane_971(&S_7247);
        self.g_Olm_6084.set((0.4 * S_7247.lamp_.r().get(2)));;
        self.f_gates_969(&S_7247);
        self.g_Ofg_6083.set((self.g_V_6199.fg_.get() * 0.3));;
        self.f_signal_970(self.g_SG1_6267[0], self.g_SG1_6267[1], self.g_SG1_6267[2], S_7247.go_.get());
        self.g_Ofg_6083.set((self.g_V_6199.fg_.get() * 0.6));;
        self.f_signal_970(self.g_SG2_6268[0], self.g_SG2_6268[1], self.g_SG2_6268[2], S_7247.go_.get());
        self.g_Ofg_6083.set(1.1e-7);;
        self.f_lampHeads_984(&S_7247);
    }

    fn f_resolve_929(&self) {
        let l_g_CR__6068 = self.g_CR__6068.sl();
        let l_g_CG__6069 = self.g_CG__6069.sl();
        let l_g_CB__6070 = self.g_CB__6070.sl();
        let l_g_ZB_6067 = self.g_ZB_6067.sl();
        let l_g_PZ_6075 = self.g_PZ_6075.sl();
        let mut x_6708: i64 = 0;
        let mut y_6709: i64 = 0;
        let mut x0_6710: i64 = 0;
        let mut x1_6711: i64 = 0;
        let mut y0_6712: i64 = 0;
        let mut y1_6713: i64 = 0;
        let mut a_6714: i64 = 0;
        let mut b_6715: i64 = 0;
        let mut c_6716: i64 = 0;
        let mut d_6717: i64 = 0;
        let mut n_6718: i64 = 0;
        let mut r_6719: f64 = f64::NAN;
        let mut g_6720: f64 = f64::NAN;
        let mut e_6721: f64 = f64::NAN;
        let mut F_6722: Ta<u8> = <Ta<u8>>::u();
        let mut q_6723: i64 = 0;
        let mut k_6724: f64 = f64::NAN;
        let mut z_6725: f64 = f64::NAN;
        x0_6710 = (i32i(self.g_DX0_6071.get()) >> (1 & 31));
        x1_6711 = 127.min((i32i(self.g_DX1_6072.get()) >> (1 & 31)));
        y0_6712 = (i32i(self.g_DY0_6073.get()) >> (1 & 31));
        y1_6713 = 63.min((i32i(self.g_DY1_6074.get()) >> (1 & 31)));
        F_6722 = self.g_fb_5.clone();
        y_6709 = y0_6712;;
        'l1: while (y_6709 <= y1_6713) {
            x_6708 = x0_6710;;
            'l2: while (x_6708 <= x1_6711) {
                'c2: {
                    a_6714 = (((y_6709 * 2) * 256) + (x_6708 * 2));;
                    b_6715 = (a_6714 + 1);;
                    c_6716 = (a_6714 + 256);;
                    d_6717 = (c_6716 + 1);;
                    n_6718 = 0;;
                    r_6719 = { let a_ = { let a_ = 1e-7; e_6721 = a_; a_ }; g_6720 = a_; a_ };;
                    z_6725 = 10000.0;;
                    if (l_g_CR__6068.get(a_6714) >= 0.0) {
                        n_6718 = n_6718 + 1;
                        r_6719 = (r_6719 + l_g_CR__6068.get(a_6714));;
                        g_6720 = (g_6720 + l_g_CG__6069.get(a_6714));;
                        e_6721 = (e_6721 + l_g_CB__6070.get(a_6714));;
                        z_6725 = l_g_ZB_6067.get(a_6714);;
                    }
                    if (l_g_CR__6068.get(b_6715) >= 0.0) {
                        n_6718 = n_6718 + 1;
                        r_6719 = (r_6719 + l_g_CR__6068.get(b_6715));;
                        g_6720 = (g_6720 + l_g_CG__6069.get(b_6715));;
                        e_6721 = (e_6721 + l_g_CB__6070.get(b_6715));;
                        z_6725 = m::min(z_6725, l_g_ZB_6067.get(b_6715));;
                    }
                    if (l_g_CR__6068.get(c_6716) >= 0.0) {
                        n_6718 = n_6718 + 1;
                        r_6719 = (r_6719 + l_g_CR__6068.get(c_6716));;
                        g_6720 = (g_6720 + l_g_CG__6069.get(c_6716));;
                        e_6721 = (e_6721 + l_g_CB__6070.get(c_6716));;
                        z_6725 = m::min(z_6725, l_g_ZB_6067.get(c_6716));;
                    }
                    if (l_g_CR__6068.get(d_6717) >= 0.0) {
                        n_6718 = n_6718 + 1;
                        r_6719 = (r_6719 + l_g_CR__6068.get(d_6717));;
                        g_6720 = (g_6720 + l_g_CG__6069.get(d_6717));;
                        e_6721 = (e_6721 + l_g_CB__6070.get(d_6717));;
                        z_6725 = m::min(z_6725, l_g_ZB_6067.get(d_6717));;
                    }
                    if !(n_6718 != 0) {
                        break 'c2;
                    }
                    q_6723 = (((y_6709 * 128) + x_6708) * 3);;
                    k_6724 = (1.0 - ((n_6718 as f64) / 4.0));;
                    F_6722.set(q_6723, m::min(255.0, (((F_6722.geti(q_6723) as f64) * k_6724) + (r_6719 / 4.0))));;
                    F_6722.set((q_6723 + 1), m::min(255.0, (((F_6722.geti((q_6723 + 1)) as f64) * k_6724) + (g_6720 / 4.0))));;
                    F_6722.set((q_6723 + 2), m::min(255.0, (((F_6722.geti((q_6723 + 2)) as f64) * k_6724) + (e_6721 / 4.0))));;
                    if (n_6718 > 1) {
                        l_g_PZ_6075.set(((y_6709 * 128) + x_6708), z_6725);;
                    }
                }
                x_6708 = x_6708 + 1;
            }
            y_6709 = y_6709 + 1;
        }
    }

    fn f_h2_878_1(&self, X_6299: f64, Y_6300: f64) -> f64 {
        let l_g_HT_5965 = self.g_HT_5965.sl();
        return l_g_HT_5965.get((i32f((((X_6299 * 73.0) + (Y_6300 * 151.0)) + 90000.0)) & i32i(4095)));
    }

    fn f_steam_987(&self, S_7153: &R<S6>) {
        let l_g_PZ_6075 = self.g_PZ_6075.sl();
        let mut i_7154: i64 = 0;
        let mut z_7155: R<S15> = <R<S15>>::u();
        let mut q_7156: [f64; 4] = <[f64; 4]>::u();
        let mut r_7157: f64 = f64::NAN;
        let mut x_7158: i64 = 0;
        let mut y_7159: i64 = 0;
        let mut a_7160: f64 = f64::NAN;
        let mut c1_7161: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7162: Arr<f64> = <Arr<f64>>::u();
        let mut n_7163: f64 = f64::NAN;
        let mut X_7165: i64 = 0;
        let mut Y_7166: i64 = 0;
        let mut e_7167: f64 = f64::NAN;
        let mut a_2_9832: f64 = f64::NAN;
        c1_7161 = Arr::<f64>::of(vec![m::min(255.0, (((self.g_V_6199.A_.r().get(0) * 1.05) + (self.g_V_6199.B_.r().get(0) * 0.5)) + 22.0)), m::min(255.0, (((self.g_V_6199.A_.r().get(1) * 1.05) + (self.g_V_6199.B_.r().get(1) * 0.5)) + 22.0)), m::min(255.0, (((self.g_V_6199.A_.r().get(2) * 1.05) + (self.g_V_6199.B_.r().get(2) * 0.5)) + 22.0))]);;
        c2_7162 = self.f_mx3_876(&c1_7161, &self.g_V_6199.A_.get(), 0.45);;
        i_7154 = 0;;
        'l1: while (i_7154 < S_7153.pu_.r().len()) {
            'c1: {
                z_7155 = S_7153.pu_.r().get(i_7154);;
                if (z_7155.a_.get() > 3.6) {
                    break 'c1;
                }
                q_7156 = self.f_prj_880(z_7155.x_.get(), z_7155.y_.get(), z_7155.z_.get());;
                r_7157 = (z_7155.r_.get() * q_7156[3]);;
                e_7167 = (self.f_sm_875(((3.6 - z_7155.a_.get()) / 2.2)) * 0.85);;
                y_7159 = i64f(m::floor(((-r_7157) - 1.0)));;
                'l2: while ((y_7159 as f64) <= (r_7157 + 1.0)) {
                    x_7158 = i64f(m::floor((((-r_7157) * 1.5) - 1.0)));;
                    'l3: while ((x_7158 as f64) <= ((r_7157 * 1.5) + 1.0)) {
                        'c3: {
                            a_7160 = ((x_7158 as f64) / (r_7157 * 1.45));;
                            n_7163 = (self.f_h2_878_1((((x_7158 as f64) + z_7155.n_.get()) + 40.0), (((i32i(y_7159) >> (1 & 31)) as f64) + z_7155.n_.get())) * 0.55);;
                            a_2_9832 = (((a_7160 * a_7160) + (((y_7159 * y_7159) as f64) / (r_7157 * r_7157))) + n_7163);;
                            if (a_2_9832 > 1.12) {
                                break 'c3;
                            }
                            X_7165 = (i64f(m::floor(q_7156[0])) + x_7158);;
                            Y_7166 = (i64f(m::floor(q_7156[1])) + y_7159);;
                            if (((((X_7165 < 0) || (X_7165 > 127)) || (Y_7166 < 0)) || (Y_7166 > 63)) || (l_g_PZ_6075.get(((Y_7166 * 128) + X_7165)) < (q_7156[2] - 1.0))) {
                                break 'c3;
                            }
                            self.f_dot_951_4(X_7165, Y_7166, &(if ((y_7159 as f64) > (r_7157 * 0.3)) { c2_7162.clone() } else { c1_7161.clone() }), ((e_7167 * (if (a_2_9832 > 0.85) { 0.45 } else { 0.9 })) * (1.0 - (self.g_V_6199.fg_.get() * 0.5))));
                        }
                        x_7158 = x_7158 + 1;
                    }
                    y_7159 = y_7159 + 1;
                }
            }
            i_7154 = i_7154 + 1;
        }
    }

    fn f_halo2_968(&self, x_7021: f64, y_7022: f64, c_7023: &Arr<f64>, r_7024: i64, a_7025: f64) {
        let mut j_7026: i64 = 0;
        let mut i_7027: i64 = 0;
        let mut d_7028: f64 = f64::NAN;
        j_7026 = (-r_7024);
        'l1: while (j_7026 <= r_7024) {
            i_7027 = (-r_7024);
            'l2: while (i_7027 <= r_7024) {
                d_7028 = (1.0 - (m::sqrt((((i_7027 * i_7027) + (j_7026 * j_7026)) as f64)) / ((r_7024 as f64) + 0.5)));
                if (d_7028 > 0.0) {
                    self.f_glow_952_0((x_7021 + (i_7027 as f64)), (y_7022 + (j_7026 as f64)), &c_7023, ((a_7025 * d_7028) * d_7028));
                }
                i_7027 = i_7027 + 1;
            }
            j_7026 = j_7026 + 1;
        }
    }

    fn f_haloes_985(&self, S_7138: &R<S6>) {
        let mut i_7139: i64 = 0;
        let mut L_7140: [f64; 4] = <[f64; 4]>::u();
        let mut q_7141: [f64; 4] = <[f64; 4]>::u();
        let mut n_7142: f64 = f64::NAN;
        let mut n_2_9814: f64 = f64::NAN;
        let mut i_2_9815: i64 = 0;
        let mut q_3_9818: [f64; 4] = <[f64; 4]>::u();
        let mut q_4_9819: [f64; 4] = <[f64; 4]>::u();
        n_7142 = ((((self.g_V_6199.dy_.get() * 0.3) + (self.g_V_6199.du_.get() * 0.6)) + (self.g_V_6199.ni_.get() * 0.8)) * self.g_V_6199.lm_.get());
        i_7139 = 0;;
        'l1: while (i_7139 < 5) {
            'c1: {
                if (i_7139 == 3) {
                    break 'c1;
                }
                L_7140 = self.g_LAMPS_6032.get(i_7139);;
                q_7141 = self.f_prj_880(L_7140[0], L_7140[1], L_7140[2]);;
                if (S_7138.lamp_.r().get(i_7139) > 0.02) {
                    self.f_halo2_968(q_7141[0], q_7141[1], &self.g_WLT_6129, (4 + (if (self.g_V_6199.fg_.get() > 0.4) { 3 } else { 0 })), ((n_7142 * 0.5) * S_7138.lamp_.r().get(i_7139)));
                }
            }
            i_7139 = i_7139 + 1;
        }
        n_2_9814 = (((0.25 * self.g_V_6199.dy_.get()) + (0.5 * self.g_V_6199.du_.get())) + (0.7 * self.g_V_6199.ni_.get()));;
        q_3_9818 = self.f_prj_880(self.g_SG1_6267[0], (self.g_SG1_6267[1] + (if S_7138.go_.get() { 8.0 } else { 11.6 })), (self.g_SG1_6267[2] - 1.0));;
        self.f_halo2_968(q_3_9818[0], q_3_9818[1], &(if S_7138.go_.get() { self.g_LGN_6246.clone() } else { self.g_LRD_6245.clone() }), ((if S_7138.go_.get() { 3 } else { 5 }) + (if (self.g_V_6199.fg_.get() > 0.4) { 3 } else { 0 })), (n_2_9814 * (if S_7138.go_.get() { (0.8 - (0.4 * self.g_V_6199.fg_.get())) } else { (1.0 - (0.5 * self.g_V_6199.fg_.get())) })));
        if !S_7138.go_.get() {
            i_2_9815 = 0;;
            'l2: while (i_2_9815 < 9) {
                self.f_dot_951_4(((i64f(m::floor(q_3_9818[0])) + (i_2_9815 % 3)) - 1), ((i64f(m::floor(q_3_9818[1])) + (i32f(((i_2_9815 as f64) / 3.0)) | i32i(0))) - 1), &self.g_LRD_6245, (0.75 - (0.35 * self.g_V_6199.fg_.get())));
                i_2_9815 = i_2_9815 + 1;
            }
        }
        q_4_9819 = self.f_prj_880(self.g_SG2_6268[0], (self.g_SG2_6268[1] + (if S_7138.go_.get() { 8.0 } else { 11.6 })), (self.g_SG2_6268[2] - 1.0));;
        self.f_halo2_968(q_4_9819[0], q_4_9819[1], &(if S_7138.go_.get() { self.g_LGN_6246.clone() } else { self.g_LRD_6245.clone() }), (if S_7138.go_.get() { 3 } else { 5 }), (n_2_9814 * (if S_7138.go_.get() { 0.8 } else { 1.0 })));
    }

    fn f_foliage_990(&self, S_7173: &R<S6>) {
        let l_g_PZ_6075 = self.g_PZ_6075.sl();
        let mut i_7174: i64 = 0;
        let mut z_7175: R<S16> = <R<S16>>::u();
        let mut q_7176: [f64; 4] = <[f64; 4]>::u();
        let mut k_7177: i64 = 0;
        let mut j_7178: i64 = 0;
        let mut c_7179: Arr<f64> = <Arr<f64>>::u();
        let mut d_7180: Arr<f64> = <Arr<f64>>::u();
        let mut f_7181: Arr<f64> = <Arr<f64>>::u();
        let mut g_7182: f64 = f64::NAN;
        let mut X_7183: i64 = 0;
        let mut Y_7184: i64 = 0;
        let mut s_7185: i64 = 0;
        let mut am_7186: [f64; 3] = <[f64; 3]>::u();
        let mut q_3_9840: [f64; 4] = <[f64; 4]>::u();
        let mut j_3_9842: i64 = 0;
        let mut X_3_9844: f64 = f64::NAN;
        let mut Y_3_9846: f64 = f64::NAN;
        am_7186 = [m::min(255.0, (self.g_V_6199.A_.r().get(0) + (self.g_V_6199.B_.r().get(0) * 0.7))), m::min(255.0, (self.g_V_6199.A_.r().get(1) + (self.g_V_6199.B_.r().get(1) * 0.7))), m::min(255.0, (self.g_V_6199.A_.r().get(2) + (self.g_V_6199.B_.r().get(2) * 0.7)))];
        i_7174 = 0;;
        'l1: while (i_7174 < S_7173.le_.r().len()) {
            'c1: {
                z_7175 = S_7173.le_.r().get(i_7174);;
                if (z_7175.st_.get() == 0.0) {
                    break 'c1;
                }
                g_7182 = self.f_topAt_941(z_7175.x_.get(), z_7175.z_.get());;
                if (z_7175.z_.get() > 0.0) {
                    q_7176 = self.f_prj_880(z_7175.x_.get(), g_7182, z_7175.z_.get());;
                    if ((z_7175.y_.get() - g_7182) < 22.0) {
                        j_7178 = (-3);;
                        'l2: while (j_7178 <= 3) {
                            X_7183 = (i64f(m::floor(q_7176[0])) + j_7178);;
                            Y_7184 = i64f(m::floor(q_7176[1]));;
                            if (((((X_7183 >= 0) && (X_7183 < 128)) && (Y_7184 < 64)) && (Y_7184 >= 0)) && (self.g_REG_6014.r().geti(((Y_7184 * 128) + X_7183)) != 0)) {
                                self.f_dot_951_4(X_7183, Y_7184, &self.g_NAV_6119, 0.3);
                            }
                            j_7178 = j_7178 + 1;
                        }
                    }
                }
                q_3_9840 = self.f_prj_880(z_7175.x_.get(), z_7175.y_.get(), z_7175.z_.get());;
                k_7177 = (if (z_7175.st_.get() == 2.0) { 3 } else { i64f(m::floor((((z_7175.r_.get() % 4.0) + 4.0) % 4.0))) });;
                f_7181 = self.g_LF_6271.get(k_7177);;
                c_7179 = self.f_lt3_958(&self.g_LFC_6272.get((i_7174 % 3)), am_7186);;
                d_7180 = self.f_mx3_876(&c_7179, &self.g_RED_6115, 0.35);;
                s_7185 = (if (z_7175.st_.get() == 2.0) { 1 } else { (if ((i32i(i_7174) & i32i(1)) != 0) { 1 } else { (-1) }) });;
                j_3_9842 = 0;;
                'l3: while (j_3_9842 < f_7181.len()) {
                    'c3: {
                        X_3_9844 = ((i64f(m::floor(q_3_9840[0])) as f64) + (f_7181.get(j_3_9842) * (s_7185 as f64)));;
                        Y_3_9846 = ((i64f(m::floor(q_3_9840[1])) as f64) + f_7181.get((j_3_9842 + 1)));;
                        if (((((X_3_9844 < 0.0) || (X_3_9844 > 127.0)) || (Y_3_9846 < 0.0)) || (Y_3_9846 > 63.0)) || (l_g_PZ_6075.getf(((Y_3_9846 * 128.0) + X_3_9844)) < (q_3_9840[2] - 4.0))) {
                            break 'c3;
                        }
                        self.f_dot_951_3(X_3_9844, Y_3_9846, &(if (f_7181.get((j_3_9842 + 2)) == 2.0) { c_7179.clone() } else { d_7180.clone() }), 1);
                    }
                    j_3_9842 = (j_3_9842 + 3);;
                }
            }
            i_7174 = i_7174 + 1;
        }
    }

    fn f_hail_991(&self, S_7187: &R<S6>) {
        let l_g_PZ_6075 = self.g_PZ_6075.sl();
        let mut i_7188: i64 = 0;
        let mut z_7189: R<S17> = <R<S17>>::u();
        let mut q_7190: [f64; 4] = <[f64; 4]>::u();
        let mut X_7191: i64 = 0;
        let mut Y_7192: i64 = 0;
        let mut c_7193: Arr<f64> = <Arr<f64>>::u();
        let mut d_7194: Arr<f64> = <Arr<f64>>::u();
        c_7193 = Arr::<f64>::of(vec![m::min(255.0, (((self.g_V_6199.A_.r().get(0) * 1.1) + (self.g_V_6199.B_.r().get(0) * 0.5)) + 30.0)), m::min(255.0, (((self.g_V_6199.A_.r().get(1) * 1.1) + (self.g_V_6199.B_.r().get(1) * 0.5)) + 30.0)), m::min(255.0, (((self.g_V_6199.A_.r().get(2) * 1.1) + (self.g_V_6199.B_.r().get(2) * 0.5)) + 30.0))]);
        d_7194 = self.f_mx3_876(&c_7193, &self.g_V_6199.A_.get(), 0.6);
        i_7188 = 0;;
        'l1: while (i_7188 < S_7187.ba_.r().len()) {
            'c1: {
                z_7189 = S_7187.ba_.r().get(i_7188);;
                if (z_7189.st_.get() == 0.0) {
                    break 'c1;
                }
                q_7190 = self.f_prj_880(z_7189.x_.get(), z_7189.y_.get(), z_7189.z_.get());;
                X_7191 = i64f(m::floor(q_7190[0]));;
                Y_7192 = i64f(m::floor(q_7190[1]));;
                if (((((X_7191 < 0) || (X_7191 > 126)) || (Y_7192 < 1)) || (Y_7192 > 63)) || (l_g_PZ_6075.get(((Y_7192 * 128) + X_7191)) < (q_7190[2] - 3.0))) {
                    break 'c1;
                }
                self.f_dot_951_6(X_7191, Y_7192, &c_7193, 1);
                if (z_7189.a_.get() < 5.0) {
                    self.f_dot_951_6(X_7191, (Y_7192 - 1), &c_7193, 1);
                    self.f_dot_951_6((X_7191 + 1), (Y_7192 - 1), &c_7193, 1);
                    self.f_dot_951_6((X_7191 + 1), Y_7192, &d_7194, 1);
                }
            }
            i_7188 = i_7188 + 1;
        }
    }

    fn f_powder_992(&self, S_7195: &R<S6>, dt_7196: f64) {
        let l_g_PZ_6075 = self.g_PZ_6075.sl();
        let mut i_7197: i64 = 0;
        let mut z_7198: R<S18> = <R<S18>>::u();
        let mut q_7199: [f64; 4] = <[f64; 4]>::u();
        let mut n_7200: f64 = f64::NAN;
        let mut c_7201: [f64; 3] = <[f64; 3]>::u();
        let mut X_7202: i64 = 0;
        let mut Y_7203: i64 = 0;
        n_7200 = ((S_7195.w_.r().get(9) * (S_7195.fk_.r().len() as f64)) + (S_7195.w_.r().get(8) * 14.0));
        c_7201 = [m::min(255.0, ((self.g_V_6199.A_.r().get(0) + self.g_V_6199.B_.r().get(0)) + 40.0)), m::min(255.0, ((self.g_V_6199.A_.r().get(1) + self.g_V_6199.B_.r().get(1)) + 40.0)), m::min(255.0, ((self.g_V_6199.A_.r().get(2) + self.g_V_6199.B_.r().get(2)) + 40.0))];
        if (n_7200 < 0.5) {
            return;
        }
        i_7197 = 0;;
        'l1: while ((i_7197 as f64) < n_7200) {
            'c1: {
                z_7198 = S_7195.fk_.r().get(i_7197);;
                {  let t0 = z_7198.y_.get(); let t1 = (t0 - ((dt_7196 * z_7198.v_.get()) * (1.0 + S_7195.w_.r().get(8)))); z_7198.y_.set(t1);  };
                {  let t2 = z_7198.x_.get(); let t3 = (t2 + (dt_7196 * ((1.5 * m::sin(((S_7195.t_.get() * 0.8) + z_7198.n_.get()))) - 1.0))); z_7198.x_.set(t3);  };
                {  let t4 = z_7198.z_.get(); let t5 = (t4 - (dt_7196 * 1.6)); z_7198.z_.set(t5);  };
                if ((z_7198.y_.get() < self.f_topAt_941(z_7198.x_.get(), z_7198.z_.get())) || (z_7198.z_.get() < -4.0)) {
                    {  let t6 = z_7198.n_.get(); let t7 = (t6 + 7.0); z_7198.n_.set(t7);  };
                    {  let t8 = (34.0 + (9.0 * self.f_hsh_622_0(z_7198.n_.get()))); z_7198.y_.set(t8); };
                    {  let t9 = ((self.f_hsh_622_0((z_7198.n_.get() * 1.7)) * 170.0) - 85.0); z_7198.x_.set(t9); };
                    {  let t10 = (10.0 + (self.f_hsh_622_0((z_7198.n_.get() * 2.9)) * 74.0)); z_7198.z_.set(t10); };
                }
                q_7199 = self.f_prj_880(z_7198.x_.get(), z_7198.y_.get(), z_7198.z_.get());;
                X_7202 = i64f(m::floor(q_7199[0]));;
                Y_7203 = i64f(m::floor(q_7199[1]));;
                if (((((X_7202 < 0) || (X_7202 > 127)) || (Y_7203 < 0)) || (Y_7203 > 63)) || (l_g_PZ_6075.get(((Y_7203 * 128) + X_7202)) < (q_7199[2] - 1.0))) {
                    break 'c1;
                }
                self.f_dot_951_2(X_7202, Y_7203, c_7201, (if ((i_7197 as f64) > (n_7200 - 1.0)) { (n_7200 - (i_7197 as f64)) } else { 1.0 }));
            }
            i_7197 = i_7197 + 1;
        }
    }

    fn f_anon_997(&self, c_7234: &R<S7>, o_7235: &R<S0>) {
        let l_g_Lw_6089 = self.g_Lw_6089.sl();
        let mut S_7236: R<S6> = <R<S6>>::u();
        let mut now_7237: i64 = 0;
        let mut ph_7238: i64 = 0;
        let mut dt_7239: f64 = f64::NAN;
        let mut i_7240: i64 = 0;
        let mut g_7241: [f64; 3] = <[f64; 3]>::u();
        let _ = self.f_wk_88(&c_7234, &o_7235);
        if !self.g_RDY_6013.get() {
            self.f_build_902();
        }
        S_7236 = c_7234.st_.r().modelrailway_.get();
        now_7237 = (if o_7235.page_.get().some() { { let x_ = o_7235.page_.get(); self.g_PG_5944.index_by(|y| *y == x_) } } else { (if (o_7235.wx_.get() == Sym(132)) { 5 } else { (if (o_7235.wx_.get() == Sym(131)) { 9 } else { (if (o_7235.wx_.get() == Sym(130)) { 11 } else { (if (o_7235.wx_.get() == Sym(134)) { 3 } else { (if (o_7235.wind_.get() > 20.0) { 2 } else { 0 }) }) }) }) }) });
        ph_7238 = (if (o_7235.tod_.get() == Sym(135)) { 2 } else { (if (o_7235.tod_.get() == Sym(136)) { 1 } else { 0 }) });
        dt_7239 = m::min(0.1, { let t0 = c_7234.dt_.get(); if tr(t0) { t0 } else { 0.0 } });
        if (now_7237 < 0) {
            now_7237 = 0;;
        }
        if !S_7236.clone().some() {
            S_7236 = { let t1 = c_7234.st_.get(); let t2 = self.f_mk_934(now_7237, ph_7238); t1.modelrailway_.set(t2.clone()); t2 };;
            i_7240 = 0;
            'l1: while (i_7240 < 90) {
                self.f_step_936(&S_7236, now_7237, ph_7238, 0.05);
                i_7240 = i_7240 + 1;
            }
        }
        self.f_step_936(&S_7236, now_7237, ph_7238, dt_7239);
        self.f_frame_947(&S_7236);
        self.f_prep_998(&S_7236);
        self.f_sky_954(&S_7236);
        self.f_heavens_956(&S_7236);
        self.f_garden_957(&S_7236);
        self.f_falling_959(&S_7236);
        self.f_windowFrame_961(&S_7236);
        self.f_groundLight_962(&S_7236);
        self.f_river_965(&S_7236);
        self.f_mist_967(&S_7236);
        self.f_table_993(&S_7236);
        self.f_eachCar_977(&S_7236, 978);
        self.f_beams_983(&S_7236);
        self.f_tunnel_986(&S_7236);
        self.f_begin_928();
        g_7241 = self.g_V_6199.L_.get();
        l_g_Lw_6089.set(0, g_7241[0]);;
        l_g_Lw_6089.set(1, g_7241[1]);;
        l_g_Lw_6089.set(2, g_7241[2]);;
        self.f_trees_974(&S_7236);
        self.f_eachCar_977(&S_7236, 980);
        self.f_still_999(&S_7236);
        self.f_resolve_929();
        self.f_steam_987(&S_7236);
        self.f_haloes_985(&S_7236);
        self.f_foliage_990(&S_7236);
        self.f_hail_991(&S_7236);
        self.f_powder_992(&S_7236, dt_7239);
        self.f_props_995(&S_7236);
    }

    fn f___frame_1001(&self, op_7249: f64, t_7250: f64, dt_7251: f64, tod_7252: Sym, wx_7253: Sym, wind_7254: f64, page_7255: Sym, haze_7256: f64, lights_7257: bool, k_7258: f64, tt_7259: f64, p_7260: f64) {
        let mut o_7261: R<S0> = <R<S0>>::u();
        if (op_7249 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), modelrailway_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7261 = R::new(S0 { tod_: Cell::new(tod_7252), wx_: Cell::new(wx_7253), wind_: Cell::new(wind_7254), haze_: Cell::new(haze_7256), lights_: Cell::new(lights_7257), future_: Cell::new(wx_7253), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7255) });
        self.g___c_308.t_.set(t_7250);;
        self.g___c_308.dt_.set(dt_7251);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_997(&self.g___c_308, &o_7261);
        self.f_noClip_19();
    }

    fn f_trainShadow_932(&self, L_6732: f64) {
        let l_g_Ld_6087 = self.g_Ld_6087.sl();
        let mut x_6733: i64 = 0;
        let mut y_6734: i64 = 0;
        let mut p_6735: i64 = 0;
        let mut q_6736: i64 = 0;
        let mut F_6737: Ta<u8> = <Ta<u8>>::u();
        let mut ex_6738: f64 = f64::NAN;
        let mut ez_6739: f64 = f64::NAN;
        let mut a_6740: f64 = f64::NAN;
        let mut b_6741: f64 = f64::NAN;
        let mut dx_6742: f64 = f64::NAN;
        let mut dz_6743: f64 = f64::NAN;
        let mut u_6744: f64 = f64::NAN;
        let mut v_6745: f64 = f64::NAN;
        let mut k_6746: i64 = 0;
        let mut i_6747: i64 = 0;
        let mut m_6748: i64 = 0;
        F_6737 = self.g_fb_5.clone();
        ex_6738 = (((-l_g_Ld_6087.get(0)) / l_g_Ld_6087.get(1)) * 3.0);
        ez_6739 = (((-l_g_Ld_6087.get(2)) / l_g_Ld_6087.get(1)) * 3.0);
        m_6748 = 1.max(i64f(m::ceil((m::sqrt(((ex_6738 * ex_6738) + (ez_6739 * ez_6739))) / 2.0))));
        if (m_6748 > 5) {
            m_6748 = 5;;
        }
        if !self.f_bounds_907(((-L_6732) + m::min(0.0, ex_6738)), (L_6732 + m::max(0.0, ex_6738)), 0.0, 0.4, (-3.0 + m::min(0.0, ez_6739)), (3.0 + m::max(0.0, ez_6739))) {
            return;
        }
        y_6734 = (i32i(self.g_bY0_6099.get()) >> (1 & 31));;
        'l1: while (y_6734 <= (i32i(self.g_bY1_6100.get()) >> (1 & 31))) {
            x_6733 = (i32i(self.g_bX0_6097.get()) >> (1 & 31));;
            'l2: while (x_6733 <= (i32i(self.g_bX1_6098.get()) >> (1 & 31))) {
                'c2: {
                    p_6735 = ((y_6734 * 128) + x_6733);;
                    if ((self.g_REG_6014.r().geti(p_6735) != 1) || (m::abs((self.g_WYM_6024.r().get(p_6735) - self.g_Opy_6077.get())) > 2.4)) {
                        break 'c2;
                    }
                    dx_6742 = (self.g_WXM_6023.r().get(p_6735) - self.g_Opx_6076.get());;
                    dz_6743 = (self.g_WZM_6025.r().get(p_6735) - self.g_Opz_6078.get());;
                    k_6746 = 0;;
                    i_6747 = 0;;
                    'l3: while (i_6747 <= m_6748) {
                        a_6740 = (dx_6742 - ((ex_6738 * (i_6747 as f64)) / (m_6748 as f64)));;
                        b_6741 = (dz_6743 - ((ez_6739 * (i_6747 as f64)) / (m_6748 as f64)));;
                        u_6744 = ((a_6740 * self.g_Oux_6079.get()) + (b_6741 * self.g_Ouz_6080.get()));;
                        v_6745 = (((-a_6740) * self.g_Ouz_6080.get()) + (b_6741 * self.g_Oux_6079.get()));;
                        if ((m::abs(u_6744) < L_6732) && (m::abs(v_6745) < 2.3)) {
                            k_6746 = 1;;
                            break 'l3;
                        }
                        i_6747 = i_6747 + 1;
                    }
                    if !(k_6746 != 0) {
                        break 'c2;
                    }
                    q_6736 = (p_6735 * 3);;
                    { let t0 = q_6736; let t1 = F_6737.geti(t0); let t2 = ((t1 as f64) * 0.66); F_6737.set(t0, t2);  };
                    { let t3 = (q_6736 + 1); let t4 = F_6737.geti(t3); let t5 = ((t4 as f64) * 0.66); F_6737.set(t3, t5);  };
                    { let t6 = (q_6736 + 2); let t7 = F_6737.geti(t6); let t8 = ((t7 as f64) * 0.74); F_6737.set(t6, t8);  };
                }
                x_6733 = x_6733 + 1;
            }
            y_6734 = y_6734 + 1;
        }
    }

    fn f_spill_979(&self, S_7103: &R<S6>, t_7104: f64, i_7105: f64) {
        let mut j_7106: i64 = 0;
        let mut q_7107: [f64; 4] = <[f64; 4]>::u();
        let mut u_7108: i64 = 0;
        let mut a_7109: f64 = f64::NAN;
        if (tr(t_7104) || !tr(i_7105)) {
            return;
        }
        a_7109 = (self.g_V_6199.lt_.get() * ((0.16 * self.g_V_6199.ni_.get()) + (0.1 * self.g_V_6199.du_.get())));
        if (a_7109 < 0.02) {
            return;
        }
        j_7106 = (-2);;
        'l1: while (j_7106 <= 2) {
            q_7107 = self.f_prj_880((self.g_Opx_6076.get() + ((self.g_Oux_6079.get() * (j_7106 as f64)) * 2.64)), self.g_Opy_6077.get(), ((self.g_Opz_6078.get() + ((self.g_Ouz_6080.get() * (j_7106 as f64)) * 2.64)) - 5.0));;
            u_7108 = 0;;
            'l2: while (u_7108 < 3) {
                self.f_glow_952_0(q_7107[0], (q_7107[1] + (u_7108 as f64)), &self.g_WLT_6129, (a_7109 * (1.0 - ((u_7108 as f64) * 0.28))));
                self.f_glow_952_0((q_7107[0] + 1.0), (q_7107[1] + (u_7108 as f64)), &self.g_WLT_6129, (a_7109 * (1.0 - ((u_7108 as f64) * 0.28))));
                u_7108 = u_7108 + 1;
            }
            j_7106 = j_7106 + 1;
        }
    }

    fn f_doShadow_978(&self, S_7099: &R<S6>, t_7100: f64, i_7101: f64, s_7102: f64) {
        self.f_trainShadow_932((if tr(i_7101) { (if tr(t_7100) { 4.6 } else { 7.0 }) } else { (if tr(t_7100) { 6.6 } else { 11.8 }) }));
        if (((S_7099.lamp_.r().get(1) + self.g_V_6199.lt_.get()) > 0.3) && (((self.g_V_6199.du_.get() + self.g_V_6199.ni_.get()) + (self.g_V_6199.dy_.get() * 0.5)) > 0.3)) {
            self.f_spill_979(&S_7099, t_7100, i_7101);
        }
    }

    fn f_sunOnLine_964(&self, s_6989: f64) -> f64 {
        let mut s_6989 = s_6989;
        let mut n_6990: f64 = f64::NAN;
        let mut i_6991: f64 = f64::NAN;
        let mut f_6992: f64 = f64::NAN;
        let mut j_6993: f64 = f64::NAN;
        let mut i_2_9754: f64 = f64::NAN;
        s_6989 = (s_6989 - ((i64f(m::floor((s_6989 / 367.5))) as f64) * 367.5));;
        n_6990 = ((self.g_RAILS_6237.r().len() as f64) / 3.0);
        i_6991 = (s_6989 / 2.0);
        f_6992 = (i_6991 - (i64f(m::floor(i_6991)) as f64));
        i_2_9754 = ((i64f(m::floor(i_6991)) as f64) % n_6990);;
        j_6993 = ((i_2_9754 + 1.0) % n_6990);;
        return (((((self.g_RAILS_6237.r().getf((i_2_9754 * 3.0)) * (1.0 - f_6992)) + (self.g_RAILS_6237.r().getf((j_6993 * 3.0)) * f_6992)) * self.g_V_6199.dy_.get()) + (((self.g_RAILS_6237.r().getf(((i_2_9754 * 3.0) + 1.0)) * (1.0 - f_6992)) + (self.g_RAILS_6237.r().getf(((j_6993 * 3.0) + 1.0)) * f_6992)) * self.g_V_6199.du_.get())) + (((self.g_RAILS_6237.r().getf(((i_2_9754 * 3.0) + 2.0)) * (1.0 - f_6992)) + (self.g_RAILS_6237.r().getf(((j_6993 * 3.0) + 2.0)) * f_6992)) * self.g_V_6199.ni_.get()));
    }

    fn f_trainsLight_976(&self, S_7089: &R<S6>, s_7090: f64, x_7091: f64, z_7092: f64) {
        self.g_OSF_6094.set(self.f_sunOnLine_964(s_7090));;
        if (S_7089.w_.r().get(1) > 0.01) {
            self.g_OSF_6094.set((self.g_OSF_6094.get() * (1.0 - ((S_7089.w_.r().get(1) * 0.85) * (1.0 - self.f_cloudAt_938(&S_7089, x_7091, z_7092))))));;
        }
        self.g_Ofg_6083.set(((self.g_V_6199.fg_.get() * self.f_fogAt_966(x_7091, (self.g_Opy_6077.get() + 3.0), z_7092)) * 0.5));;
        self.g_Osn_6082.set((S_7089.sn_.get() * 0.92));;
        self.g_Olm_6084.set((((((0.25 + (0.34 * S_7089.w_.r().get(6))) + (0.3 * S_7089.w_.r().get(11))) + (0.12 * S_7089.w_.r().get(5))) + ((0.5 * S_7089.lamp_.r().get(0)) * ((if ((x_7091 < -20.0) && (z_7092 < 20.0)) { 1 } else { 0 }) as f64))) + (0.3 * (S_7089.lamp_.r().get(3) * ((if ((x_7091 > 20.0) && (z_7092 < 45.0)) { 1 } else { 0 }) as f64)))));;
    }

    fn f_shade_905_7(&self, c_6524: &Arr<f64>, nx_6525: i64, ny_6526: f64, nz1_6527: f64, k_6528: f64, em_6529: i64) {
        let l_g_Ld_6087 = self.g_Ld_6087.sl();
        let l_g_La_6085 = self.g_La_6085.sl();
        let l_g_Lb_6086 = self.g_Lb_6086.sl();
        let l_g_Lw_6089 = self.g_Lw_6089.sl();
        let l_g_Lh_6088 = self.g_Lh_6088.sl();
        let mut X_6530: f64 = f64::NAN;
        let mut Z_6531: f64 = f64::NAN;
        let mut d_6532: f64 = f64::NAN;
        let mut a_6533: f64 = f64::NAN;
        let mut s_6534: f64 = f64::NAN;
        let mut w_6535: f64 = f64::NAN;
        let mut s_2_9499: f64 = f64::NAN;
        X_6530 = (((nx_6525 as f64) * self.g_Oux_6079.get()) - (nz1_6527 * self.g_Ouz_6080.get()));
        Z_6531 = (((nx_6525 as f64) * self.g_Ouz_6080.get()) + (nz1_6527 * self.g_Oux_6079.get()));
        d_6532 = (((X_6530 * l_g_Ld_6087.get(0)) + (ny_6526 * l_g_Ld_6087.get(1))) + (Z_6531 * l_g_Ld_6087.get(2)));
        a_6533 = ((0.8 + (0.24 * ny_6526)) - (0.12 * Z_6531));
        s_6534 = (if (d_6532 > 0.0) { (d_6532 * self.g_OSF_6094.get()) } else { 0.0 });
        w_6535 = (self.g_Olm_6084.get() * ((0.75 + (0.25 * ny_6526)) - (0.15 * Z_6531)));
        s_2_9499 = (if (s_6534 > 0.0) { ((s_6534 * 1.1) + 0.06) } else { 0.0 });;
        a_6533 = (a_6533 * k_6528);;
        s_2_9499 = (s_2_9499 * k_6528);;
        w_6535 = (w_6535 * k_6528);;
        self.g_RR_6091.set(((c_6524.get(0) * (((((l_g_La_6085.get(0) * a_6533) + (l_g_Lb_6086.get(0) * s_2_9499)) + (l_g_Lw_6089.get(0) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RG_6092.set(((c_6524.get(1) * (((((l_g_La_6085.get(1) * a_6533) + (l_g_Lb_6086.get(1) * s_2_9499)) + (l_g_Lw_6089.get(1) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        self.g_RB_6093.set(((c_6524.get(2) * (((((l_g_La_6085.get(2) * a_6533) + (l_g_Lb_6086.get(2) * s_2_9499)) + (l_g_Lw_6089.get(2) * w_6535)) * ((1 - em_6529) as f64)) + ((255 * em_6529) as f64))) / 255.0));;
        if ((self.g_Ofg_6083.get() > 0.01) && ((em_6529 as f64) < 0.5)) {
            self.g_RR_6091.set((self.g_RR_6091.get() + ((l_g_Lh_6088.get(0) - self.g_RR_6091.get()) * self.g_Ofg_6083.get())));;
            self.g_RG_6092.set((self.g_RG_6092.get() + ((l_g_Lh_6088.get(1) - self.g_RG_6092.get()) * self.g_Ofg_6083.get())));;
            self.g_RB_6093.set((self.g_RB_6093.get() + ((l_g_Lh_6088.get(2) - self.g_RB_6093.get()) * self.g_Ofg_6083.get())));;
        }
    }

    fn f_pcyl_910(&self, x0_6595: f64, x1_6596: f64, yc_6597: f64, r_6598: f64, c_6599: &Arr<f64>, cf_6600: &Arr<f64>, em_6601: i64, bands_6602: f64) {
        let l_g_TB0_6111 = self.g_TB0_6111.sl();
        let l_g_TB1_6112 = self.g_TB1_6112.sl();
        let l_g_TB2_6113 = self.g_TB2_6113.sl();
        let l_g_ZB_6067 = self.g_ZB_6067.sl();
        let mut ax_6603: f64 = f64::NAN;
        let mut az_6604: f64 = f64::NAN;
        let mut ox_6605: f64 = f64::NAN;
        let mut oz_6606: f64 = f64::NAN;
        let mut oy_6607: f64 = f64::NAN;
        let mut i_6608: i64 = 0;
        let mut j_6609: i64 = 0;
        let mut cy_6611: f64 = f64::NAN;
        let mut wx_6612: f64 = f64::NAN;
        let mut wy_6613: f64 = f64::NAN;
        let mut wz_6614: f64 = f64::NAN;
        let mut dx_6615: f64 = f64::NAN;
        let mut dy_6616: f64 = f64::NAN;
        let mut dz_6617: f64 = f64::NAN;
        let mut A_6618: f64 = f64::NAN;
        let mut Bb_6619: f64 = f64::NAN;
        let mut Cc_6620: f64 = f64::NAN;
        let mut D_6621: f64 = f64::NAN;
        let mut t_6622: f64 = f64::NAN;
        let mut x_6623: f64 = f64::NAN;
        let mut p_6624: i64 = 0;
        let mut n_6625: f64 = f64::NAN;
        let mut y_6626: f64 = f64::NAN;
        let mut z_6627: f64 = f64::NAN;
        let mut q_6628: f64 = f64::NAN;
        let mut k_6629: i64 = 0;
        let mut k_2_9530: i64 = 0;
        let mut k_3_9531: i64 = 0;
        let mut y_3_9547: f64 = f64::NAN;
        if !self.f_bounds_907(x0_6595, x1_6596, (yc_6597 - r_6598), (yc_6597 + r_6598), (-r_6598), r_6598) {
            return;
        }
        ax_6603 = (-self.g_Opx_6076.get());
        az_6604 = ((-171.5664027004991) - self.g_Opz_6078.get());
        ox_6605 = ((ax_6603 * self.g_Oux_6079.get()) + (az_6604 * self.g_Ouz_6080.get()));
        oz_6606 = (((-ax_6603) * self.g_Ouz_6080.get()) + (az_6604 * self.g_Oux_6079.get()));
        oy_6607 = (((99.60795744400255 - self.g_Opy_6077.get()) - (self.g_Osl_6081.get() * ox_6605)) - yc_6597);
        Cc_6620 = (((oy_6607 * oy_6607) + (oz_6606 * oz_6606)) - (r_6598 * r_6598));;
        k_6629 = 0;;
        'l1: while (k_6629 < 7) {
            n_6625 = ((((k_6629 - 3) as f64) / 3.0) * 1.45);;
            self.f_shade_905_7(&(if ((self.g_Osn_6082.get() > 0.02) && (k_6629 > 4)) { self.f_mx3_876(&c_6599, &self.g_K_WHI_6053, self.g_Osn_6082.get()) } else { c_6599.clone() }), 0, m::sin(n_6625), (((if (oz_6606 < 0.0) { (-1) } else { 1 }) as f64) * m::cos(n_6625)), (1.0 + (if (k_6629 == 5) { 0.16 } else { 0.0 })), { let t0 = em_6601; if (t0 != 0) { t0 } else { 0 } });
            l_g_TB0_6111.set(k_6629, self.g_RR_6091.get());;
            l_g_TB1_6112.set(k_6629, self.g_RG_6092.get());;
            l_g_TB2_6113.set(k_6629, self.g_RB_6093.get());;
            k_6629 = k_6629 + 1;
        }
        self.f_shade_905_3(&cf_6600, (if (ox_6605 < 0.0) { (-1) } else { 1 }), 0, 0, 1, { let t1 = em_6601; if (t1 != 0) { t1 } else { 0 } });
        l_g_TB0_6111.set(7, self.g_RR_6091.get());;
        l_g_TB1_6112.set(7, self.g_RG_6092.get());;
        l_g_TB2_6113.set(7, self.g_RB_6093.get());;
        j_6609 = self.g_bY0_6099.get();;
        'l2: while (j_6609 <= self.g_bY1_6100.get()) {
            cy_6611 = ((40.5 - (((j_6609 as f64) + 0.5) * 0.5)) / 205.0);;
            wy_6613 = ((-0.45399049973954675) + (0.8910065241883679 * cy_6611));;
            wz_6614 = (0.8910065241883679 + (0.45399049973954675 * cy_6611));;
            i_6608 = self.g_bX0_6097.get();;
            'l3: while (i_6608 <= self.g_bX1_6098.get()) {
                'c3: {
                    wx_6612 = (((((i_6608 as f64) + 0.5) * 0.5) - 64.0) / 205.0);;
                    dx_6615 = (((wx_6612 * self.g_Oux_6079.get()) + (wz_6614 * self.g_Ouz_6080.get())) + 1e-7);;
                    dz_6617 = ((((-wx_6612) * self.g_Ouz_6080.get()) + (wz_6614 * self.g_Oux_6079.get())) + 1e-7);;
                    dy_6616 = (wy_6613 - (self.g_Osl_6081.get() * dx_6615));;
                    A_6618 = ((dy_6616 * dy_6616) + (dz_6617 * dz_6617));;
                    Bb_6619 = ((oy_6607 * dy_6616) + (oz_6606 * dz_6617));;
                    D_6621 = ((Bb_6619 * Bb_6619) - (A_6618 * Cc_6620));;
                    if (D_6621 <= 0.0) {
                        break 'c3;
                    }
                    t_6622 = (((-Bb_6619) - m::sqrt(D_6621)) / A_6618);;
                    x_6623 = (ox_6605 + (dx_6615 * t_6622));;
                    k_2_9530 = (-1);;
                    if ((x_6623 < x0_6595) || (x_6623 > x1_6596)) {
                        t_6622 = (((if (ox_6605 < x0_6595) { x0_6595 } else { x1_6596 }) - ox_6605) / dx_6615);;
                        if ((t_6622 < 0.0) || ((ox_6605 > x0_6595) && (ox_6605 < x1_6596))) {
                            break 'c3;
                        }
                        y_6626 = (oy_6607 + (dy_6616 * t_6622));;
                        z_6627 = (oz_6606 + (dz_6617 * t_6622));;
                        if (((y_6626 * y_6626) + (z_6627 * z_6627)) > (r_6598 * r_6598)) {
                            break 'c3;
                        }
                        k_3_9531 = 7;;
                    } else {
                        y_3_9547 = ((oy_6607 + (dy_6616 * t_6622)) / r_6598);;
                        k_3_9531 = (if (y_3_9547 > 0.85) { 6 } else { (if (y_3_9547 > 0.6) { 5 } else { (if (y_3_9547 > 0.25) { 4 } else { (if (y_3_9547 > (-0.2)) { 3 } else { (if (y_3_9547 > (-0.6)) { 2 } else { 1 }) }) }) }) });;
                    }
                    p_6624 = ((j_6609 * 256) + i_6608);;
                    if (t_6622 >= l_g_ZB_6067.get(p_6624)) {
                        break 'c3;
                    }
                    q_6628 = (if ((tr(bands_6602) && (k_3_9531 < 7)) && (m::abs((x_6623 - bands_6602)) < 0.4)) { 1.3 } else { 1.0 });;
                    self.g_RR_6091.set((l_g_TB0_6111.get(k_3_9531) * q_6628));;
                    self.g_RG_6092.set((l_g_TB1_6112.get(k_3_9531) * q_6628));;
                    self.g_RB_6093.set((l_g_TB2_6113.get(k_3_9531) * q_6628));;
                    self.f_put_906(p_6624, t_6622);
                }
                i_6608 = i_6608 + 1;
            }
            j_6609 = j_6609 + 1;
        }
    }

    fn f_wagon_923(&self, k_6698: f64, ph_6699: f64) {
        let mut j_6700: i64 = 0;
        let mut c_6701: Arr<f64> = <Arr<f64>>::u();
        if (k_6698 == 7.0) {
            self.f_shunter_927(ph_6699);
            return;
        }
        self.f_wheels_917(&self.g_W5_6150, 1.05, 1.7, ph_6699, &self.g_SIV_6132, &self.g_NAV_6119);
        self.f_pbox_909((-4.5), 4.5, 1.6, 2.3, (-1.9), 1.9, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        if (k_6698 == 2.0) {
            self.f_pcyl_910((-4.2), 4.2, 4.1, 1.95, &self.g_SIV_6132, &self.g_SIV_6132, 0, 0.01);
            self.f_pbox_909((-0.7), 0.7, 5.7, 6.7, (-0.7), 0.7, &self.g_RED_6115, &self.g_REL_6116, f64::NAN, <u16>::u());
            return;
        }
        if (k_6698 == 3.0) {
            self.f_pbox_909((-4.4), 4.4, 2.3, 5.9, (-2.2), 2.2, &self.g_LIL_6131, &self.g_LIL_6131, 0.0, 916);
            self.f_pbox_909((-4.7), 4.7, 5.9, 6.6, (-2.4), 2.4, &self.g_NAV_6119, &self.g_TAR_6130, f64::NAN, <u16>::u());
            self.f_pbox_909((-4.7), (-4.4), 3.0, 3.8, (-0.6), 0.6, &self.g_REL_6116, &self.g_REL_6116, 0.9, <u16>::u());
            return;
        }
        if (k_6698 == 8.0) {
            self.f_pbox_909((-4.5), 4.5, 2.3, 3.0, (-2.1), 2.1, &self.g_ORA_6125, &self.g_WOO_6127, f64::NAN, <u16>::u());
            return;
        }
        if (k_6698 == 6.0) {
            self.f_pbox_909((-4.5), 4.5, 2.3, 3.6, (-2.1), 2.1, &self.g_RED_6115, &self.g_REL_6116, 0.0, 916);
            j_6700 = (-1);
            'l1: while (j_6700 < 2) {
                self.f_pbox_909((((j_6700 as f64) * 2.9) - 1.35), (((j_6700 as f64) * 2.9) + 1.35), 3.5, 5.0, (-1.7), 1.7, &self.g_FRD_6156, &self.g_FRL_6157, f64::NAN, <u16>::u());
                self.f_pbox_909((((j_6700 as f64) * 2.9) - 0.95), (((j_6700 as f64) * 2.9) + 0.95), 5.0, 6.6, (-1.2), 1.2, &self.g_FRD_6156, &self.g_FRL_6157, f64::NAN, <u16>::u());
                self.f_pbox_909((((j_6700 as f64) * 2.9) - 0.45), (((j_6700 as f64) * 2.9) + 0.45), 6.6, 8.2, (-0.5), 0.5, &self.g_FRD_6156, &self.g_FRL_6157, f64::NAN, <u16>::u());
                j_6700 = j_6700 + 1;
            }
            return;
        }
        c_6701 = (if ((k_6698 == 0.0) || (k_6698 == 5.0)) { self.g_YEL_6123.clone() } else { self.g_GRE_6124.clone() });
        self.f_pbox_909((-4.5), 4.5, 2.3, 4.7, (-2.2), 2.2, &c_6701, &c_6701, 0.0, 916);
        if (k_6698 == 0.0) {
            self.f_pbox_909(-4.0, 4.0, 4.5, 5.2, (-1.8), 1.8, &self.g_COA_6126, &self.g_COA_6126, f64::NAN, <u16>::u());
            self.f_pbox_909((-2.6), 2.2, 5.1, 5.9, (-1.2), 1.2, &self.g_COA_6126, &self.g_COA_6126, f64::NAN, <u16>::u());
        } else {
            if (k_6698 == 5.0) {
                self.f_pbox_909((-4.1), 4.1, 4.5, 5.7, (-1.9), 1.9, &self.g_HSD_6155, &self.g_HST_6154, 0.0, 924);
                self.f_pbox_909((-2.9), 2.6, 5.6, 6.9, (-1.3), 1.3, &self.g_HSD_6155, &self.g_HST_6154, 0.0, 924);
                self.f_pbox_909(-1.0, 1.4, 6.8, 7.8, (-0.7), 0.7, &self.g_HSD_6155, &self.g_HST_6154, f64::NAN, <u16>::u());
            } else {
                if (k_6698 == 4.0) {
                    self.f_pbox_909((-4.7), 4.7, 3.4, 5.0, (-2.4), 2.4, &self.g_SHT_6158, &self.g_SHL_6159, f64::NAN, <u16>::u());
                    self.f_pbox_909((-4.6), 4.6, 5.0, 6.0, (-1.7), 1.7, &self.g_SHT_6158, &self.g_SHL_6159, f64::NAN, <u16>::u());
                    self.f_pbox_909((-4.4), 4.4, 6.0, 6.7, (-0.8), 0.8, &self.g_SHT_6158, &self.g_SHL_6159, f64::NAN, <u16>::u());
                } else {
                    self.f_pbox_909((-4.2), 4.2, 4.5, 5.6, (-1.7), 1.7, &self.g_WOO_6127, &self.g_WOO_6127, 0.0, 916);
                    self.f_pbox_909((-3.6), 3.6, 5.6, 6.5, (-0.9), 0.9, &self.g_WOO_6127, &self.g_WOO_6127, f64::NAN, <u16>::u());
                }
            }
        }
    }

    fn f_seen_919(&self) -> i64 {
        return (if (((self.g_Opx_6076.get() * self.g_Ouz_6080.get()) + (((-171.5664027004991) - self.g_Opz_6078.get()) * self.g_Oux_6079.get())) < 0.0) { (-1) } else { 1 });
    }

    fn f_rod2_918(&self, xa_6684: f64, xb_6685: f64, r_6686: f64, z_6687: f64, ph_6688: f64) {
        let mut y_6689: f64 = f64::NAN;
        let mut x_6690: f64 = f64::NAN;
        let mut s_6691: f64 = f64::NAN;
        y_6689 = ((r_6686 + 0.3) - ((r_6686 * 0.55) * m::sin((ph_6688 / r_6686))));
        x_6690 = ((r_6686 * 0.55) * m::cos((ph_6688 / r_6686)));
        s_6691 = ((self.f_seen_919() as f64) * z_6687);
        self.f_pbox_909((xa_6684 + x_6690), (xb_6685 + x_6690), (y_6689 - 0.28), (y_6689 + 0.28), m::min(s_6691, (s_6691 + ((self.f_seen_919() as f64) * 0.3))), m::max(s_6691, (s_6691 + ((self.f_seen_919() as f64) * 0.3))), &self.g_SIV_6132, &self.g_SIV_6132, 0.15, <u16>::u());
    }

    fn f_blueLoco_922(&self, ph_6696: f64, lt_6697: f64) {
        self.f_pbox_909((-6.6), 6.6, 1.6, 2.7, (-1.9), 1.9, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.f_wheels_917(&self.g_W4_6149, 1.55, 1.95, ph_6696, &self.g_GOL_6118, &self.g_BLU_6121);
        self.f_rod2_918((-4.2), 4.2, 1.55, 2.15, ph_6696);
        self.f_pbox_909(6.4, 7.0, 1.5, 2.9, (-2.2), 2.2, &self.g_RED_6115, &self.g_REL_6116, f64::NAN, <u16>::u());
        self.f_pcyl_910(-1.0, 6.2, 4.5, 1.9, &self.g_BLU_6121, &self.g_NAV_6119, 0, 0.0);
        self.f_pbox_909((-0.6), 3.6, 2.7, 5.5, (-2.4), 2.4, &self.g_BLU_6121, &self.g_BLL_6122, f64::NAN, <u16>::u());
        self.f_pbox_909(4.4, 5.6, 6.0, 8.2, (-0.6), 0.6, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.f_pbox_909(4.2, 5.8, 8.0, 8.6, (-0.8), 0.8, &self.g_GOL_6118, &self.g_GOL_6118, f64::NAN, <u16>::u());
        self.f_pbox_909(1.0, 2.4, 5.6, 7.0, (-0.6), 0.6, &self.g_GOL_6118, &self.g_GOL_6118, f64::NAN, <u16>::u());
        self.g_CBX_6141.set(-5.0);;
        self.f_pbox_909((-6.4), (-1.4), 2.6, 7.2, (-2.4), 2.4, &self.g_BLU_6121, &self.g_BLU_6121, 0.0, 915);
        self.f_pbox_909((-6.9), (-0.9), 7.2, 7.9, (-2.7), 2.7, &self.g_NAV_6119, &self.g_TAR_6130, f64::NAN, <u16>::u());
        self.f_pbox_909(6.2, 6.7, 5.6, 6.7, (-0.55), 0.55, &self.g_WLT_6129, &self.g_WLT_6129, lt_6697, <u16>::u());
    }

    fn f_coach_921(&self, ph_6694: f64, i_6695: i64) {
        self.f_wheels_917(&self.g_W3__6148, 1.0, 1.7, ph_6694, &self.g_SIV_6132, &self.g_NAV_6119);
        self.f_pbox_909((-6.8), 6.8, 1.5, 2.1, (-1.9), 1.9, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.f_pbox_909((-6.8), 6.8, 2.1, 6.3, (-2.4), 2.4, &self.g_CRE_6117, &self.g_CRE_6117, 0.0, 914);
        self.f_pbox_909((-6.8), 6.8, 6.3, 7.2, (-2.1), 2.1, &self.g_TEA_6120, &self.g_TEA_6120, f64::NAN, <u16>::u());
        if (i_6695 == 2) {
            self.f_pbox_909((-7.1), (-6.7), 2.6, 3.4, (-1.9), (-1.1), &self.g_REL_6116, &self.g_REL_6116, 0.9, <u16>::u());
        }
    }

    fn f_hopper_925(&self, ph_6705: f64) {
        self.f_wheels_917(&self.g_W3__6148, 1.0, 1.7, ph_6705, &self.g_SIV_6132, &self.g_NAV_6119);
        self.f_pbox_909((-6.7), 6.7, 1.6, 2.4, (-1.9), 1.9, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.f_pbox_909((-6.6), 6.6, 2.4, 5.4, (-2.3), 2.3, &self.g_TAR_6130, &self.g_TAR_6130, 0.0, 916);
        self.f_pbox_909((-6.1), 6.1, 5.2, 5.9, (-1.9), 1.9, &self.g_COA_6126, &self.g_COA_6126, f64::NAN, <u16>::u());
        self.f_pbox_909((-4.8), (-0.6), 5.8, 6.9, (-1.3), 1.3, &self.g_COA_6126, &self.g_COA_6126, f64::NAN, <u16>::u());
        self.f_pbox_909(0.8, 4.8, 5.8, 6.7, (-1.3), 1.3, &self.g_COA_6126, &self.g_COA_6126, f64::NAN, <u16>::u());
    }

    fn f_breakdown_926(&self, ph_6706: f64) {
        self.f_wheels_917(&self.g_W3__6148, 1.0, 1.7, ph_6706, &self.g_SIV_6132, &self.g_NAV_6119);
        self.f_pbox_909((-6.7), 6.7, 1.6, 2.6, (-2.1), 2.1, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.f_pbox_909((-5.6), (-0.6), 2.6, 6.6, (-2.2), 2.2, &self.g_YEL_6123, &self.g_YEL_6123, 0.0, 915);
        self.f_pbox_909((-5.9), (-0.3), 6.6, 7.2, (-2.4), 2.4, &self.g_NAV_6119, &self.g_TAR_6130, f64::NAN, <u16>::u());
        self.f_pbox_909(-1.0, 1.0, 4.0, 5.4, (-0.7), 0.7, &self.g_ORA_6125, &self.g_ORA_6125, f64::NAN, <u16>::u());
        self.f_pbox_909(0.8, 3.0, 5.0, 6.4, (-0.6), 0.6, &self.g_ORA_6125, &self.g_ORA_6125, f64::NAN, <u16>::u());
        self.f_pbox_909(2.8, 5.0, 6.0, 7.4, (-0.6), 0.6, &self.g_ORA_6125, &self.g_ORA_6125, f64::NAN, <u16>::u());
        self.f_pbox_909(4.8, 7.4, 7.0, 8.4, (-0.6), 0.6, &self.g_ORA_6125, &self.g_ORA_6125, f64::NAN, <u16>::u());
        self.f_pbox_909(6.7, 7.1, 3.6, 7.0, (-0.2), 0.2, &self.g_SIV_6132, &self.g_SIV_6132, f64::NAN, <u16>::u());
    }

    fn f_redLoco_920(&self, ph_6692: f64, lt_6693: f64) {
        self.f_pbox_909((-0.5), 11.6, 1.7, 2.9, (-1.7), 1.7, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.f_wheels_917(&self.g_W1_6146, 1.75, 1.9, ph_6692, &self.g_CRE_6117, &self.g_RED_6115);
        self.f_rod2_918(1.2, 8.8, 1.75, 2.1, ph_6692);
        self.f_pbox_909(11.3, 12.2, 1.5, 3.0, (-2.3), 2.3, &self.g_RED_6115, &self.g_REL_6116, f64::NAN, <u16>::u());
        self.f_pcyl_910(0.0, 10.0, 5.0, 2.15, &self.g_RED_6115, &self.g_NAV_6119, 0, 3.2);
        self.f_pcyl_910(9.2, 11.4, 5.0, 2.2, &self.g_NAV_6119, &self.g_NAV_6119, 0, 0.0);
        self.f_pbox_909(9.6, 10.9, 6.8, 9.4, (-0.65), 0.65, &self.g_NAV_6119, &self.g_NAV_6119, f64::NAN, <u16>::u());
        self.f_pbox_909(9.4, 11.1, 9.3, 9.9, (-0.85), 0.85, &self.g_GOL_6118, &self.g_GOL_6118, f64::NAN, <u16>::u());
        self.f_pbox_909(5.2, 6.8, 6.8, 8.1, (-0.7), 0.7, &self.g_GOL_6118, &self.g_GOL_6118, f64::NAN, <u16>::u());
        self.g_CBX_6141.set((-2.7));;
        self.f_pbox_909((-3.6), 0.6, 2.4, 7.9, (-2.5), 2.5, &self.g_RED_6115, &self.g_RED_6115, 0.0, 915);
        self.f_pbox_909((-4.2), 1.0, 7.9, 8.7, (-2.8), 2.8, &self.g_NAV_6119, &self.g_TAR_6130, f64::NAN, <u16>::u());
        self.f_pbox_909(11.4, 11.9, 6.2, 7.4, (-0.6), 0.6, &self.g_WLT_6129, &self.g_WLT_6129, lt_6693, <u16>::u());
        self.f_wheels_917(&self.g_W2_6147, 1.2, 1.8, ph_6692, &self.g_CRE_6117, &self.g_NAV_6119);
        self.f_pbox_909((-12.2), (-4.6), 2.3, 5.8, (-2.3), 2.3, &self.g_RED_6115, &self.g_RED_6115, f64::NAN, <u16>::u());
        self.f_pbox_909((-12.3), (-4.5), 5.2, 5.9, (-2.4), 2.4, &self.g_GOL_6118, &self.g_GOL_6118, f64::NAN, <u16>::u());
        self.f_pbox_909((-11.6), (-5.2), 5.6, 6.5, (-1.7), 1.7, &self.g_COA_6126, &self.g_COA_6126, f64::NAN, <u16>::u());
    }

    fn f_leafOn_982(&self, S_7119: &R<S6>) {
        let mut w_7120: f64 = f64::NAN;
        w_7120 = ((0.5 * m::sin((S_7119.t_.get() * 5.0))) * S_7119.wi_.get());
        self.f_pbox_909(12.3, 12.8, 1.2, (7.4 + w_7120), (-3.6), 3.0, &self.g_LFC_6272.get(0), &self.g_LFC_6272.get(2), f64::NAN, <u16>::u());
        self.f_pbox_909(12.3, 14.8, 0.8, 1.5, -3.0, 2.4, &self.g_LFC_6272.get(0), &self.g_LFC_6272.get(2), f64::NAN, <u16>::u());
        self.f_pbox_909(11.4, 12.3, 5.8, (7.2 + w_7120), ((-4.4) + w_7120), (-2.4), &self.g_LFC_6272.get(1), &self.g_LFC_6272.get(0), f64::NAN, <u16>::u());
        self.f_pbox_909(12.2, 12.9, (7.2 + w_7120), (9.0 + w_7120), (-1.4), 0.6, &self.g_LFC_6272.get(0), &self.g_LFC_6272.get(2), f64::NAN, <u16>::u());
    }

    fn f_doCar_980(&self, S_7110: &R<S6>, t_7111: f64, i_7112: f64, s_7113: f64) {
        let mut ph_7114: f64 = f64::NAN;
        let mut lt_7115: f64 = f64::NAN;
        let mut k_7116: f64 = f64::NAN;
        let mut l_7117: f64 = f64::NAN;
        ph_7114 = S_7110.wh_.get();
        lt_7115 = self.g_V_6199.lt_.get();
        self.f_trainsLight_976(&S_7110, s_7113, self.g_Opx_6076.get(), self.g_Opz_6078.get());
        k_7116 = S_7110.kit_.r().atf(t_7111).getf(i_7112);
        if ((S_7110.w_.r().get(1) > 0.01) && (self.g_V_6199.ni_.get() < 0.5)) {
            l_7117 = self.f_clamp_2((self.g_V_6199.wl_.get() + ((S_7110.w_.r().get(1) * self.g_V_6199.dy_.get()) * (1.0 - self.f_cloudAt_938(&S_7110, self.g_Opx_6076.get(), self.g_Opz_6078.get())))), 0.0, 1.0);;
            self.f_winSet_981(l_7117);
        }
        if tr(t_7111) {
            if tr(i_7112) {
                self.f_wagon_923((k_7116 - 4.0), ph_7114);
            } else {
                self.f_blueLoco_922(ph_7114, lt_7115);
            }
        } else {
            if tr(i_7112) {
                if (k_7116 == 1.0) {
                    self.f_coach_921(ph_7114, (if ((i_7112 < 3.0) && tr(S_7110.kit_.r().at(0).getf((i_7112 + 1.0)))) { 0 } else { 2 }));
                } else {
                    if (k_7116 == 2.0) {
                        self.f_hopper_925(ph_7114);
                    } else {
                        self.f_breakdown_926(ph_7114);
                    }
                }
            } else {
                self.f_redLoco_920(ph_7114, lt_7115);
                if (k_7116 == 2.0) {
                    self.f_leafOn_982(&S_7110);
                }
            }
        }
        if (S_7110.w_.r().get(1) > 0.01) {
            self.f_winSet_981(self.g_V_6199.wl_.get());
        }
    }

    fn call0(&self, f_: u16, a0_: &R<S6>, a1_: f64, a2_: f64, a3_: f64) {
        match f_ {
            978 => { self.f_doShadow_978(a0_, a1_, a2_, a3_); },
            980 => { self.f_doCar_980(a0_, a1_, a2_, a3_); },
            _ => undef_fn(f_),
        }
    }

    fn f_winCol_913(&self, f_6663: f64) {
        let l_g_WNC_6137 = self.g_WNC_6137.sl();
        let mut k_6664: f64 = f64::NAN;
        k_6664 = (if ((f_6663 == 3.0) || (f_6663 == 4.0)) { 1.0 } else { 0.8 });
        self.g_RR_6091.set((l_g_WNC_6137.get(0) * k_6664));;
        self.g_RG_6092.set((l_g_WNC_6137.get(1) * k_6664));;
        self.g_RB_6093.set((l_g_WNC_6137.get(2) * k_6664));;
    }

    fn f_texCab_915(&self, f_6670: f64, u_6671: f64, v_6672: f64) {
        if (f_6670 < 3.0) {
            if ((((v_6672 > 5.2) && (v_6672 < 7.0)) && (m::abs(u_6671) < 1.9)) && (m::abs(u_6671) > 0.5)) {
                self.f_winCol_913(f_6670);
            }
            return;
        }
        if ((((v_6672 > 5.0) && (v_6672 < 7.1)) && (u_6671 > self.g_CBX_6141.get())) && (u_6671 < (self.g_CBX_6141.get() + 2.1))) {
            self.f_winCol_913(f_6670);
        }
    }

    fn f_texPlank_916(&self, f_6673: f64, u_6674: f64, v_6675: f64) {
        let mut a_6676: f64 = f64::NAN;
        a_6676 = (u_6674 / 2.2);
        if ((a_6676 - (i64f(m::floor(a_6676)) as f64)) < 0.2) {
            self.g_RR_6091.set((self.g_RR_6091.get() * 0.8));;
            self.g_RG_6092.set((self.g_RG_6092.get() * 0.8));;
            self.g_RB_6093.set((self.g_RB_6093.get() * 0.8));;
        }
    }

    fn f_texBall_924(&self, f_6702: f64, u_6703: f64, v_6704: f64) {
        if ((i32i((i64f(m::floor((u_6703 / 1.1))) + i64f(m::floor((v_6704 / 1.1))))) & i32i(1)) != 0) {
            self.g_RR_6091.set((self.g_RR_6091.get() * 0.9));;
            self.g_RG_6092.set((self.g_RG_6092.get() * 0.92));;
            self.g_RB_6093.set((self.g_RB_6093.get() * 0.97));;
        }
    }

    fn f_texCoach_914(&self, f_6665: f64, u_6666: f64, v_6667: f64) {
        let mut a_6668: f64 = f64::NAN;
        let mut c_6669: f64 = f64::NAN;
        if (f_6665 < 3.0) {
            if ((((v_6667 > 3.6) && (v_6667 < 5.6)) && (m::abs(u_6666) < 1.5)) && (m::abs(u_6666) > 0.3)) {
                self.f_winCol_913(f_6665);
            }
            return;
        }
        a_6668 = ((u_6666 + 6.6) / 2.64);
        c_6669 = (a_6668 - (i64f(m::floor(a_6668)) as f64));
        if ((((v_6667 > 3.7) && (v_6667 < 5.7)) && (c_6669 > 0.2)) && (c_6669 < 0.82)) {
            self.f_winCol_913(f_6665);
        } else {
            if (v_6667 < 3.0) {
                self.g_RR_6091.set((self.g_RR_6091.get() * self.g_STR_6139[0]));;
                self.g_RG_6092.set((self.g_RG_6092.get() * self.g_STR_6139[1]));;
                self.g_RB_6093.set((self.g_RB_6093.get() * self.g_STR_6139[2]));;
            }
        }
    }

    fn f_texCab2_972(&self, f_7053: f64, u_7054: f64, v_7055: f64) {
        if (((v_7055 > 8.0) && (v_7055 < 9.4)) && (m::abs((u_7054 - 0.2)) < 1.0)) {
            self.f_winCol_913(f_7053);
        }
    }

    fn call1(&self, f_: u16, a0_: f64, a1_: f64, a2_: f64) {
        match f_ {
            915 => { self.f_texCab_915(a0_, a1_, a2_); },
            916 => { self.f_texPlank_916(a0_, a1_, a2_); },
            924 => { self.f_texBall_924(a0_, a1_, a2_); },
            914 => { self.f_texCoach_914(a0_, a1_, a2_); },
            972 => { self.f_texCab2_972(a0_, a1_, a2_); },
            _ => undef_fn(f_),
        }
    }
}
