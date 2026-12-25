// Converted from the JS world "snowmeltriver" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("snowmeltriver.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/1881eff912.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    smr_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), smr_: Ld::ld(r) } } }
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
    dd_: Cell<f64>,
    sunx_: Cell<f64>,
    br_: Cell<f64>,
    brt_: Cell<f64>,
    surf_: Cell<f64>,
    sura_: Cell<f64>,
    sury_: Cell<f64>,
    wt2_: Cell<f64>,
    ph_: JC<Ta<f64>>,
    cl_: Cell<f64>,
    e_: JC<R<S15>>,
    sf_: JC<R<S16>>,
    mo_: Cell<f64>,
    hr__: JC<Arr<R<S17>>>,
    pl__: JC<Arr<R<S18>>>,
    dr_: JC<Arr<R<S19>>>,
    rn_: JC<Arr<R<S20>>>,
    rg_: JC<Arr<Arr<f64>>>,
    fk_: JC<Arr<R<S21>>>,
    hb_: JC<Arr<R<S22>>>,
    lf_: JC<Arr<R<S23>>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { wt_: Ld::ld(r), first_: Ld::ld(r), hw_: Ld::ld(r), bow_: Ld::ld(r), bi_: Ld::ld(r), g_: Ld::ld(r), sc_: Ld::ld(r), hr_: Ld::ld(r), ka_: Ld::ld(r), kh_: Ld::ld(r), gt_: Ld::ld(r), wp_: Ld::ld(r), dd_: Ld::ld(r), sunx_: Ld::ld(r), br_: Ld::ld(r), brt_: Ld::ld(r), surf_: Ld::ld(r), sura_: Ld::ld(r), sury_: Ld::ld(r), wt2_: Ld::ld(r), ph_: Ld::ld(r), cl_: Ld::ld(r), e_: Ld::ld(r), sf_: Ld::ld(r), mo_: Ld::ld(r), hr__: Ld::ld(r), pl__: Ld::ld(r), dr_: Ld::ld(r), rn_: Ld::ld(r), rg_: Ld::ld(r), fk_: Ld::ld(r), hb_: Ld::ld(r), lf_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S43>>,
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
    smr_: JC<R<S6>>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), smr_: Ld::ld(r) } } }
pub struct S10 {
    a_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { a_: Ld::ld(r) } } }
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
static K_S12: [Sym; 3] = [Sym(206), Sym(137), Sym(136)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 206 => Some(0), 137 => Some(1), 136 => Some(2), _ => None } }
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
    /// partly lightning rain sleet snow downpour hail windy clear storm fog
    d: [Cell<f64>; 11],
    x: Extra<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 11] = [Sym(138), Sym(177), Sym(132), Sym(176), Sym(131), Sym(139), Sym(175), Sym(135), Sym(133), Sym(130), Sym(174)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 177 => Some(1), 132 => Some(2), 176 => Some(3), 131 => Some(4), 139 => Some(5), 175 => Some(6), 135 => Some(7), 133 => Some(8), 130 => Some(9), 174 => Some(10), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> f64 { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    n_: Cell<Sym>,
    t_: Cell<f64>,
    w_: Cell<f64>,
    i_: Cell<f64>,
    sc_: Cell<Sym>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { n_: Ld::ld(r), t_: Ld::ld(r), w_: Ld::ld(r), i_: Ld::ld(r), sc_: Ld::ld(r) } } }
pub struct S16 {
    m_: JC<R<S36>>,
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
    ground_: JC<Arr<f64>>,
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
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S17 {
    y_: Cell<f64>,
    w_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { y_: Ld::ld(r), w_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S18 {
    y_: Cell<f64>,
    w_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { y_: Ld::ld(r), w_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S19 {
    y_: Cell<f64>,
    w_: Cell<f64>,
    z_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { y_: Ld::ld(r), w_: Ld::ld(r), z_: Ld::ld(r) } } }
pub struct S20 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    on_: Cell<bool>,
    r_: Cell<f64>,
    d_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), on_: Ld::ld(r), r_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S21 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<bool>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S22 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<f64>,
    k_: Cell<f64>,
    on_: Cell<bool>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), k_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S23 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S24 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    o_: JC<Arr<[f64; 2]>>,
    H_: Cell<f64>,
    r_: Cell<f64>,
    k_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), y_: Ld::ld(r), o_: Ld::ld(r), H_: Ld::ld(r), r_: Ld::ld(r), k_: Ld::ld(r) } } }
pub struct S25 {
    f_: Cell<f64>,
    a_: Cell<f64>,
    c_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { f_: Ld::ld(r), a_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S26 {
    b_: JC<R<S24>>,
    d_: Cell<f64>,
    u_: Cell<f64>,
    t_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { b_: Ld::ld(r), d_: Ld::ld(r), u_: Ld::ld(r), t_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S27 {
    m_: JC<Ta<u8>>,
    sh_: JC<Ta<u8>>,
    z_: JC<Ta<f32>>,
    sn_: JC<Ta<f32>>,
    ha_: JC<Ta<f32>>,
    sl_: JC<Ta<f32>>,
    fl_: JC<Ta<f32>>,
    pd_: JC<Ta<f32>>,
    L_: JC<Arr<Ta<f32>>>,
    nb_: JC<Ta<f32>>,
    st_: JC<Ta<f32>>,
    wn_: JC<Ta<f32>>,
    dry_: JC<Ta<u8>>,
    ln_: JC<Ta<u8>>,
    ty_: JC<Ta<f32>>,
    fo_: JC<Ta<f32>>,
    w0_: JC<Ta<f32>>,
    rv_: JC<Arr<f64>>,
    wm_: JC<Ta<u8>>,
    cv_: JC<Arr<[f64; 2]>>,
    gap_: JC<Arr<[f64; 3]>>,
    ed_: JC<Ta<u8>>,
    psi_: JC<Ta<f32>>,
    br_: JC<Ta<u8>>,
    wl_: JC<Arr<Ta<f32>>>,
    stn_: JC<Ta<i8>>,
    gx_: JC<Ta<f32>>,
    gy_: JC<Ta<f32>>,
    gl_: JC<Ta<f32>>,
    way_: JC<Arr<Arr<f64>>>,
    sp_: JC<Ta<f32>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { m_: Ld::ld(r), sh_: Ld::ld(r), z_: Ld::ld(r), sn_: Ld::ld(r), ha_: Ld::ld(r), sl_: Ld::ld(r), fl_: Ld::ld(r), pd_: Ld::ld(r), L_: Ld::ld(r), nb_: Ld::ld(r), st_: Ld::ld(r), wn_: Ld::ld(r), dry_: Ld::ld(r), ln_: Ld::ld(r), ty_: Ld::ld(r), fo_: Ld::ld(r), w0_: Ld::ld(r), rv_: Ld::ld(r), wm_: Ld::ld(r), cv_: Ld::ld(r), gap_: Ld::ld(r), ed_: Ld::ld(r), psi_: Ld::ld(r), br_: Ld::ld(r), wl_: Ld::ld(r), stn_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), gl_: Ld::ld(r), way_: Ld::ld(r), sp_: Ld::ld(r) } } }
pub struct S28 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S29>>; 12],
    x: Extra<R<S29>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 12] = [Sym(133), Sym(138), Sym(135), Sym(134), Sym(174), Sym(132), Sym(139), Sym(175), Sym(176), Sym(131), Sym(177), Sym(130)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 138 => Some(1), 135 => Some(2), 134 => Some(3), 174 => Some(4), 132 => Some(5), 139 => Some(6), 175 => Some(7), 176 => Some(8), 131 => Some(9), 177 => Some(10), 130 => Some(11), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> R<S29> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S29>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
    /// lv fo bl ms rn lu sn gr pd hz ld wt qt th dr su ic oc fk co st sl hl ha lc mu fg sh
    d: [Cell<f64>; 28],
    x: Extra<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 28] = [Sym(178), Sym(179), Sym(183), Sym(187), Sym(193), Sym(140), Sym(197), Sym(182), Sym(200), Sym(190), Sym(201), Sym(202), Sym(203), Sym(192), Sym(185), Sym(184), Sym(204), Sym(186), Sym(196), Sym(181), Sym(195), Sym(199), Sym(194), Sym(198), Sym(188), Sym(180), Sym(189), Sym(191)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 178 => Some(0), 179 => Some(1), 183 => Some(2), 187 => Some(3), 193 => Some(4), 140 => Some(5), 197 => Some(6), 182 => Some(7), 200 => Some(8), 190 => Some(9), 201 => Some(10), 202 => Some(11), 203 => Some(12), 192 => Some(13), 185 => Some(14), 184 => Some(15), 204 => Some(16), 186 => Some(17), 196 => Some(18), 181 => Some(19), 195 => Some(20), 199 => Some(21), 194 => Some(22), 198 => Some(23), 188 => Some(24), 180 => Some(25), 189 => Some(26), 191 => Some(27), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> f64 { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S30 {
    /// lv fo mu co gr bl su lu dr oc ms lc fg hz sh th rn hl st fk sn ha sl pd ld wt qt ic cl ed cold dk
    d: [Cell<f64>; 32],
    x: Extra<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 32] = [Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(140), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(207), Sym(208), Sym(209), Sym(210)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 178 => Some(0), 179 => Some(1), 180 => Some(2), 181 => Some(3), 182 => Some(4), 183 => Some(5), 184 => Some(6), 140 => Some(7), 185 => Some(8), 186 => Some(9), 187 => Some(10), 188 => Some(11), 189 => Some(12), 190 => Some(13), 191 => Some(14), 192 => Some(15), 193 => Some(16), 194 => Some(17), 195 => Some(18), 196 => Some(19), 197 => Some(20), 198 => Some(21), 199 => Some(22), 200 => Some(23), 201 => Some(24), 202 => Some(25), 203 => Some(26), 204 => Some(27), 207 => Some(28), 208 => Some(29), 209 => Some(30), 210 => Some(31), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> f64 { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    /// lv ic fo mu sn ha sl pd lu dr
    d: [Cell<f64>; 10],
    x: Extra<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 10] = [Sym(178), Sym(204), Sym(179), Sym(180), Sym(197), Sym(198), Sym(199), Sym(200), Sym(140), Sym(185)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 178 => Some(0), 204 => Some(1), 179 => Some(2), 180 => Some(3), 197 => Some(4), 198 => Some(5), 199 => Some(6), 200 => Some(7), 140 => Some(8), 185 => Some(9), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> f64 { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Arr<[f64; 3]>>>; 12],
    x: Extra<Arr<Arr<[f64; 3]>>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 12] = [Sym(133), Sym(138), Sym(135), Sym(134), Sym(174), Sym(132), Sym(139), Sym(175), Sym(176), Sym(131), Sym(177), Sym(130)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 138 => Some(1), 135 => Some(2), 134 => Some(3), 174 => Some(4), 132 => Some(5), 139 => Some(6), 175 => Some(7), 176 => Some(8), 131 => Some(9), 177 => Some(10), 130 => Some(11), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> Arr<Arr<[f64; 3]>> { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<[f64; 3]>>) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Sym>>; 12],
    x: Extra<Arr<Sym>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 12] = [Sym(133), Sym(138), Sym(135), Sym(134), Sym(174), Sym(132), Sym(139), Sym(175), Sym(176), Sym(131), Sym(177), Sym(130)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 138 => Some(1), 135 => Some(2), 134 => Some(3), 174 => Some(4), 132 => Some(5), 139 => Some(6), 175 => Some(7), 176 => Some(8), 131 => Some(9), 177 => Some(10), 130 => Some(11), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> Arr<Sym> { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Sym>) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    /// calve fall aval trunk slip mend
    d: [Cell<f64>; 6],
    x: Extra<f64>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 6] = [Sym(143), Sym(142), Sym(148), Sym(149), Sym(150), Sym(141)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 143 => Some(0), 142 => Some(1), 148 => Some(2), 149 => Some(3), 150 => Some(4), 141 => Some(5), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> f64 { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    id_: Cell<Sym>,
    x0_: Cell<f64>,
    x1_: Cell<f64>,
    y0_: Cell<f64>,
    y1_: Cell<f64>,
    top_: Cell<f64>,
    base_: Cell<f64>,
    ground_: JC<Arr<f64>>,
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
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S36 {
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
    en_: JC<Arr<R<S37>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S37 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S38 {
    a_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { a_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r) } } }
pub struct S39 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<i8>>,
    e_: JC<Ta<f32>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r), e_: Ld::ld(r) } } }
pub struct S40 {
    d_: JC<Arr<[f64; 3]>>,
    l_: JC<Arr<[f64; 3]>>,
    y_: JC<Arr<[f64; 3]>>,
    m_: JC<Arr<[f64; 3]>>,
    c_: JC<Arr<[f64; 3]>>,
    g_: JC<Arr<[f64; 3]>>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { d_: Ld::ld(r), l_: Ld::ld(r), y_: Ld::ld(r), m_: Ld::ld(r), c_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S41 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    h_: Cell<f64>,
    n_: Cell<f64>,
    r_: JC<Arr<[f64; 2]>>,
    z_: Cell<f64>,
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 { x_: Ld::ld(r), y_: Ld::ld(r), h_: Ld::ld(r), n_: Ld::ld(r), r_: Ld::ld(r), z_: Ld::ld(r) } } }
pub struct S42 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    k_: Cell<f64>,
    h_: Cell<f64>,
}
impl Ld for S42 { fn ld(r: &mut Rd) -> Self { let _ = &r; S42 { x_: Ld::ld(r), y_: Ld::ld(r), k_: Ld::ld(r), h_: Ld::ld(r) } } }
pub struct S43 {
}
impl Ld for S43 { fn ld(r: &mut Rd) -> Self { let _ = &r; S43 {  } } }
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
    g_RAMP_3706: Arr<Arr<[f64; 3]>>,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_WX_7127: Arr<Sym>,
    g_MT_7128: Arr<R<S40>>,
    g_NUM_7130: R<S28>,
    g_KEYS_7131: Arr<Sym>,
    g_LT_7132: R<S32>,
    g_G_7134: JC<R<S27>>,
    g_LB_7142: Arr<[f64; 2]>,
    g_RB_7143: Arr<[f64; 2]>,
    g_PK_7144: Arr<[f64; 5]>,
    g_ST_7145: Arr<R<S24>>,
    g_DEEP_7147: Arr<[f64; 2]>,
    g_LOW_7148: Arr<[f64; 4]>,
    g_POOL_7149: Arr<[f64; 4]>,
    g_P_7163: R<S30>,
    g_SK_7164: JC<Arr<Arr<Arr<f64>>>>,
    g_CUR_7165: JC<Arr<Arr<f64>>>,
    g_HWT_7166: JC<Ta<f64>>,
    g_UP_7167: R<S31>,
    g_HRS_7168: [f64; 3],
    g_UPS_7169: Arr<Sym>,
    g_NV_7170: Arr<Ta<f64>>,
    g_CU1_7186: R<S39>,
    g_CU2_7187: R<S39>,
    g_SFC_7190: R<S35>,
    g_PA_7199: Arr<Ta<f32>>,
    g_PB_7200: Arr<Ta<f32>>,
    g_NN_7201: Ta<u8>,
    g_DTEAL_7202: [f64; 3],
    g_GLT_7203: [f64; 5],
    g_CSH_7209: Ta<f32>,
    g_WV_7214: Arr<[f64; 4]>,
    g_TORN_7219: Arr<[f64; 2]>,
    g_STM_7222: Arr<[f64; 2]>,
    g_HEAP_7223: Arr<[f64; 4]>,
    g_SP_7227: Arr<[f64; 3]>,
    g_DRP_7234: Arr<[f64; 3]>,
    g_LAR_7237: Arr<R<S41>>,
    g_FLW_7239: Arr<R<S42>>,
    g_EVS_7245: R<S33>,
    g_LEN_7246: R<S34>,
    g_TRK_7255: Arr<[f64; 3]>,
}
impl Core for W {
    const ID: &'static str = "snowmeltriver";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_BAY_44: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_WX_7127: Ld::ld(r), g_MT_7128: Ld::ld(r), g_NUM_7130: Ld::ld(r), g_KEYS_7131: Ld::ld(r), g_LT_7132: Ld::ld(r), g_G_7134: Ld::ld(r), g_LB_7142: Ld::ld(r), g_RB_7143: Ld::ld(r), g_PK_7144: Ld::ld(r), g_ST_7145: Ld::ld(r), g_DEEP_7147: Ld::ld(r), g_LOW_7148: Ld::ld(r), g_POOL_7149: Ld::ld(r), g_P_7163: Ld::ld(r), g_SK_7164: Ld::ld(r), g_CUR_7165: Ld::ld(r), g_HWT_7166: Ld::ld(r), g_UP_7167: Ld::ld(r), g_HRS_7168: Ld::ld(r), g_UPS_7169: Ld::ld(r), g_NV_7170: Ld::ld(r), g_CU1_7186: Ld::ld(r), g_CU2_7187: Ld::ld(r), g_SFC_7190: Ld::ld(r), g_PA_7199: Ld::ld(r), g_PB_7200: Ld::ld(r), g_NN_7201: Ld::ld(r), g_DTEAL_7202: Ld::ld(r), g_GLT_7203: Ld::ld(r), g_CSH_7209: Ld::ld(r), g_WV_7214: Ld::ld(r), g_TORN_7219: Ld::ld(r), g_STM_7222: Ld::ld(r), g_HEAP_7223: Ld::ld(r), g_SP_7227: Ld::ld(r), g_DRP_7234: Ld::ld(r), g_LAR_7237: Ld::ld(r), g_FLW_7239: Ld::ld(r), g_EVS_7245: Ld::ld(r), g_LEN_7246: Ld::ld(r), g_TRK_7255: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1234(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_9394: i64 = 0;
        let mut k_3_9395: i64 = 0;
        let mut k_4_9396: i64 = 0;
        let mut i_2_9397: i64 = 0;
        let mut i_3_9398: i64 = 0;
        let mut i_4_9399: i64 = 0;
        let mut p_2_9404: i64 = 0;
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
        i_2_9397 = 0;;
        'l2: while (i_2_9397 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_9397 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_9397 = i_2_9397 + 1;
        }
        i_3_9398 = 0;;
        'l3: while (i_3_9398 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_9398 = i_3_9398 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_9399 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_9399 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_9399 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_9399; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_9399, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_9399, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_9394 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_9399; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_9394) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_9395 = (H_3761.geti(i_4_9399) - p_3765);;
                    k_4_9396 = (if (k_3_9395 < (-1)) { 0 } else { (if (k_3_9395 < 0) { 1 } else { (if (k_3_9395 == 0) { 2 } else { (if (k_3_9395 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_9404 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_9399; let t6 = self.f_sym_594((4096 + (((p_2_9404 * 5) + k_4_9396) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_8248: Arr<f64> = <Arr<f64>>::u();
        c_2_8248 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_8248.get(0));
        g_341 = self.f_lin_9(c_2_8248.get(1));
        b_342 = self.f_lin_9(c_2_8248.get(2));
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
        let mut l_2_8249: f64 = f64::NAN;
        let mut m_2_8250: f64 = f64::NAN;
        let mut s_2_8251: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_8249 = ((l_347 * l_347) * l_347);;
        m_2_8250 = ((m_348 * m_348) * m_348);;
        s_2_8251 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_8249) - (3.3077115913 * m_2_8250)) + (0.2309699292 * s_2_8251))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_8249) + (2.6097574011 * m_2_8250)) - (0.3413193965 * s_2_8251))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_8249) - (0.7034186147 * m_2_8250)) + (1.707614701 * s_2_8251))) as f64)]);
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), smr_: JC::new(<R<S6>>::u()) }) };
    }

    fn f_f_1122(&self) -> Ta<f32> {
        return Ta::<f32>::new(8192.0);
    }

    fn f_hsh_615_0(&self, n_4044: f64) -> f64 {
        let mut n_2_9578: f64 = f64::NAN;
        n_2_9578 = (m::sin(((n_4044 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9578 - (i64f(m::floor(n_2_9578)) as f64));
    }

    fn f_lat_1107(&self, x_7274: f64, y_7275: f64, a_7276: i64, b_7277: i64, sd_7278: i64) -> f64 {
        let mut xi_7279: f64 = f64::NAN;
        let mut yi_7280: f64 = f64::NAN;
        let mut u_7281: f64 = f64::NAN;
        let mut v_7282: f64 = f64::NAN;
        let mut x1_7283: f64 = f64::NAN;
        let mut y1_7284: f64 = f64::NAN;
        let mut p_7285: f64 = f64::NAN;
        let mut q_7286: f64 = f64::NAN;
        let mut r_7287: f64 = f64::NAN;
        let mut s_7288: f64 = f64::NAN;
        let mut u_2_10558: f64 = f64::NAN;
        let mut v_2_10559: f64 = f64::NAN;
        xi_7279 = (i64f(m::floor(x_7274)) as f64);
        yi_7280 = (i64f(m::floor(y_7275)) as f64);
        u_7281 = (x_7274 - xi_7279);
        v_7282 = (y_7275 - yi_7280);
        x1_7283 = ((xi_7279 + 1.0) % (a_7276 as f64));
        y1_7284 = ((yi_7280 + 1.0) % (b_7277 as f64));
        xi_7279 = (xi_7279 % (a_7276 as f64));;
        yi_7280 = (yi_7280 % (b_7277 as f64));;
        u_2_10558 = ((u_7281 * u_7281) * (3.0 - (2.0 * u_7281)));;
        v_2_10559 = ((v_7282 * v_7282) * (3.0 - (2.0 * v_7282)));;
        p_7285 = self.f_hsh_615_0(((xi_7279 + (yi_7280 * 57.0)) + (sd_7278 as f64)));
        q_7286 = self.f_hsh_615_0(((x1_7283 + (yi_7280 * 57.0)) + (sd_7278 as f64)));
        r_7287 = self.f_hsh_615_0(((xi_7279 + (y1_7284 * 57.0)) + (sd_7278 as f64)));
        s_7288 = self.f_hsh_615_0(((x1_7283 + (y1_7284 * 57.0)) + (sd_7278 as f64)));
        return (((p_7285 + ((q_7286 - p_7285) * u_2_10558)) + ((r_7287 - p_7285) * v_2_10559)) + (((((p_7285 - q_7286) - r_7287) + s_7288) * u_2_10558) * v_2_10559));
    }

    fn f_tile_1108(&self, a_7289: i64, b_7290: i64, sd_7291: i64, w_7292: [f64; 3]) -> Ta<f32> {
        let mut N_7293: Ta<f32> = <Ta<f32>>::u();
        let mut x_7294: i64 = 0;
        let mut y_7295: i64 = 0;
        N_7293 = Ta::<f32>::new(((256 * 64) as f64));
        y_7295 = 0;;
        'l1: while (y_7295 < 64) {
            x_7294 = 0;;
            'l2: while (x_7294 < 256) {
                { let t0 = ((y_7295 * 256) + x_7294); let t1 = (((self.f_lat_1107((((x_7294 as f64) / 256.0) * (a_7289 as f64)), (((y_7295 as f64) / 64.0) * (b_7290 as f64)), a_7289, b_7290, sd_7291) * w_7292[0]) + (self.f_lat_1107((((x_7294 as f64) / 128.0) * (a_7289 as f64)), (((y_7295 as f64) / 32.0) * (b_7290 as f64)), (a_7289 * 2), (b_7290 * 2), (sd_7291 + 9)) * w_7292[1])) + (self.f_lat_1107((((x_7294 as f64) / 64.0) * (a_7289 as f64)), (((y_7295 as f64) / 16.0) * (b_7290 as f64)), (a_7289 * 4), (b_7290 * 4), (sd_7291 + 23)) * w_7292[2])); N_7293.set(t0, t1); };
                x_7294 = x_7294 + 1;
            }
            y_7295 = y_7295 + 1;
        }
        return N_7293.clone();
    }

    fn f_hsh_615_1(&self, n_4044: i64) -> f64 {
        let mut n_2_9578: f64 = f64::NAN;
        n_2_9578 = (m::sin((((n_4044 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9578 - (i64f(m::floor(n_2_9578)) as f64));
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
        let mut xf_2_9579: f64 = f64::NAN;
        let mut yf_2_9580: i64 = 0;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = y_4046;
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - yi_4048);
        xf_2_9579 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9580 = ((yf_4050 * yf_4050) * (3 - (2 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9579)) + ((c_4053 - a_4051) * (yf_2_9580 as f64))) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9579) * (yf_2_9580 as f64)));
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_scale__1114_0(&self, y_7335: i64) -> f64 {
        return self.f_clamp_2_1((((y_7335 - 24) as f64) / 38.0), 0.2, 1.05);
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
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
        let mut xf_2_9579: f64 = f64::NAN;
        let mut yf_2_9580: f64 = f64::NAN;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9579 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9580 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9579)) + ((c_4053 - a_4051) * yf_2_9580)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9579) * yf_2_9580));
    }

    fn f_pl_1110_0(&self, P__7306: &Arr<[f64; 2]>, x_7307: i64) -> f64 {
        let mut i_7308: i64 = 0;
        let mut a_7309: [f64; 2] = <[f64; 2]>::u();
        let mut b_7310: [f64; 2] = <[f64; 2]>::u();
        i_7308 = 1;
        'l1: while (i_7308 < P__7306.len()) {
            if ((x_7307 as f64) <= P__7306.at(i_7308)[0]) {
                a_7309 = P__7306.get((i_7308 - 1));
                b_7310 = P__7306.get(i_7308);
                return (a_7309[1] + (((b_7310[1] - a_7309[1]) * ((x_7307 as f64) - a_7309[0])) / (b_7310[0] - a_7309[0])));
            }
            i_7308 = i_7308 + 1;
        }
        return P__7306.at((P__7306.len() - 1))[1];
    }

    fn f_wnoise_616_2(&self, x_4045: i64, y_4046: f64) -> f64 {
        let mut xi_4047: i64 = 0;
        let mut yi_4048: i64 = 0;
        let mut xf_4049: i64 = 0;
        let mut yf_4050: f64 = f64::NAN;
        let mut a_4051: f64 = f64::NAN;
        let mut b_4052: f64 = f64::NAN;
        let mut c_4053: f64 = f64::NAN;
        let mut d_4054: f64 = f64::NAN;
        let mut xf_2_9579: i64 = 0;
        let mut yf_2_9580: f64 = f64::NAN;
        xi_4047 = x_4045;
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - xi_4047);
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9579 = ((xf_4049 * xf_4049) * (3 - (2 * xf_4049)));;
        yf_2_9580 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * (xf_2_9579 as f64))) + ((c_4053 - a_4051) * yf_2_9580)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * (xf_2_9579 as f64)) * yf_2_9580));
    }

    fn f_bed_1112(&self, x_7317: i64, y_7318: i64, l_7319: f64, r_7320: f64) -> f64 {
        let mut c_7321: f64 = f64::NAN;
        let mut t_7322: f64 = f64::NAN;
        let mut v_7323: f64 = f64::NAN;
        let mut n_7324: i64 = 0;
        let mut q_7325: [f64; 4] = <[f64; 4]>::u();
        let mut a_7326: f64 = f64::NAN;
        let mut b_7327: f64 = f64::NAN;
        let mut t_2_10564: f64 = f64::NAN;
        let mut a_2_10566: f64 = f64::NAN;
        c_7321 = self.f_pl_1110_0(&self.g_DEEP_7147, y_7318);
        t_7322 = (if ((x_7317 as f64) < c_7321) { ((c_7321 - (x_7317 as f64)) / ((c_7321 - l_7319) + 0.1)) } else { (((x_7317 as f64) - c_7321) / ((r_7320 - c_7321) + 0.1)) });
        t_2_10564 = self.f_clamp_2_0(t_7322, 0, 1);;
        v_7323 = (((0.05 + (0.45 * m::pow(t_2_10564, 0.85))) + (((self.f_wnoise_616_1((((x_7317 as f64) * 0.16) + 3.0), ((y_7318 as f64) * 0.42)) - 0.5) * 0.34) * m::min(m::min(1.0, (t_2_10564 * 4.0)), ((1.0 - t_2_10564) * 5.0)))) + (m::min(1.0, (0.35 + (t_2_10564 * 5.0))) * ((0.17 * m::exp((-(m::sq(((((y_7318 - 57) as f64) - (1.2 * m::sin(((x_7317 as f64) * 0.4)))) / 1.3)))))) + (0.15 * m::exp((-(m::sq(((((y_7318 as f64) - 46.8) - m::sin(((x_7317 as f64) * 0.5))) / 1.2)))))))));;
        n_7324 = 0;;
        'l1: while (n_7324 < self.g_POOL_7149.len()) {
            q_7325 = self.g_POOL_7149.get(n_7324);;
            a_7326 = (((x_7317 as f64) - q_7325[0]) / q_7325[2]);;
            b_7327 = (((y_7318 as f64) - q_7325[1]) / q_7325[3]);;
            a_2_10566 = ((a_7326 * a_7326) + (b_7327 * b_7327));;
            if (a_2_10566 < 1.6) {
                v_7323 = m::min(v_7323, ((0.05 + (0.1 * a_2_10566)) + (0.3 * m::max(0.0, (a_2_10566 - 1.0)))));;
            }
            n_7324 = n_7324 + 1;
        }
        return self.f_clamp_2_1(v_7323, 0.02, 0.5);
    }

    fn f_smooth01_150_1(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_brookY_1120_0(&self, x_7345: i64) -> f64 {
        return (50.2 + (3.2 * self.f_smooth01_150_1(x_7345, 30, 47)));
    }

    fn f_iceTop_1116(&self, x_7337: i64) -> f64 {
        return (self.f_pl_1110_0(&Arr::<[f64; 2]>::of(vec![[53.0, 35.0], [55.0, 31.6], [58.0, 30.4], [60.0, 28.4], [65.0, 27.6], [67.0, 25.8], [73.0, 25.4], [75.0, 24.4], [88.0, 24.0], [90.0, 25.4], [95.0, 25.8], [97.0, 28.0], [102.0, 29.4], [104.0, 34.0]]), x_7337) + ((self.f_wnoise_616_0(((x_7337 as f64) * 0.5), 3) - 0.5) * 1.0));
    }

    fn f_cave_1117(&self, x_7338: i64, y_7339: i64) -> f64 {
        let mut a_7340: f64 = f64::NAN;
        let mut b_7341: f64 = f64::NAN;
        a_7340 = (((x_7338 - 80) as f64) / 9.2);
        b_7341 = ((36.6 - (y_7339 as f64)) / 9.4);
        return (if (b_7341 < (-0.05)) { 9.0 } else { (m::pow((m::pow(m::abs((a_7340 + (0.1 * b_7341))), (if (a_7340 > 0.0) { 2.0 } else { 2.8 })) + m::pow(m::max(0.0, b_7341), 2.1)), 0.45) + ((self.f_wnoise_616_1(((x_7338 as f64) * 0.4), (((y_7339 as f64) * 0.4) + 20.0)) - 0.5) * 0.3)) });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_low_1113(&self, x_7328: i64, y_7329: i64) -> R<S25> {
        let mut n_7330: i64 = 0;
        let mut b_7331: [f64; 4] = <[f64; 4]>::u();
        let mut a_7332: f64 = f64::NAN;
        let mut c_7333: f64 = f64::NAN;
        let mut d_7334: f64 = f64::NAN;
        n_7330 = 0;
        'l1: while (n_7330 < self.g_LOW_7148.len()) {
            b_7331 = self.g_LOW_7148.get(n_7330);
            a_7332 = (((x_7328 as f64) - b_7331[0]) / b_7331[2]);
            c_7333 = (((y_7329 as f64) - b_7331[1]) / (b_7331[2] * 0.62));
            d_7334 = (((a_7332 * a_7332) + (c_7333 * c_7333)) + ((self.f_hsh_615_1(((x_7328 * 3) + (y_7329 * 7))) - 0.5) * 0.16));
            if (d_7334 < 1.0) {
                return R::new(S25 { f_: Cell::new(((b_7331[3] - (0.07 * d_7334)) - (m::max(0.0, c_7333) * 0.05))), a_: Cell::new(a_7332), c_: Cell::new(c_7333) });
            }
            n_7330 = n_7330 + 1;
        }
        return <R<S25>>::u();
    }

    fn f_pl_1110_1(&self, P__7306: &Arr<[f64; 2]>, x_7307: f64) -> f64 {
        let mut i_7308: i64 = 0;
        let mut a_7309: [f64; 2] = <[f64; 2]>::u();
        let mut b_7310: [f64; 2] = <[f64; 2]>::u();
        i_7308 = 1;
        'l1: while (i_7308 < P__7306.len()) {
            if (x_7307 <= P__7306.at(i_7308)[0]) {
                a_7309 = P__7306.get((i_7308 - 1));
                b_7310 = P__7306.get(i_7308);
                return (a_7309[1] + (((b_7310[1] - a_7309[1]) * (x_7307 - a_7309[0])) / (b_7310[0] - a_7309[0])));
            }
            i_7308 = i_7308 + 1;
        }
        return P__7306.at((P__7306.len() - 1))[1];
    }

    fn f_stone_1111(&self, x_7311: i64, y_7312: i64) -> R<S26> {
        let mut n_7313: i64 = 0;
        let mut b_7314: R<S24> = <R<S24>>::u();
        let mut d_7315: f64 = f64::NAN;
        let mut t_7316: f64 = f64::NAN;
        n_7313 = (self.g_ST_7145.len() - 1);
        'l1: while (n_7313 >= 0) {
            'c1: {
                b_7314 = self.g_ST_7145.get(n_7313);
                d_7315 = ((x_7311 as f64) - b_7314.x_.get());
                if (((y_7312 as f64) > ((b_7314.y_.get() + 0.7) - (2.0 * m::pow((m::abs(d_7315) / b_7314.r_.get()), 3.0)))) || (m::abs(d_7315) > b_7314.r_.get())) {
                    break 'c1;
                }
                t_7316 = (self.f_pl_1110_1(&b_7314.o_.get(), d_7315) + ((self.f_wnoise_616_1((((x_7311 as f64) * 0.6) + ((n_7313 * 9) as f64)), ((y_7312 as f64) * 0.4)) - 0.5) * 0.9));;
                if ((b_7314.y_.get() - (y_7312 as f64)) <= t_7316) {
                    return R::new(S26 { b_: JC::new(b_7314.clone()), d_: Cell::new(d_7315), u_: Cell::new((b_7314.y_.get() - (y_7312 as f64))), t_: Cell::new(t_7316), n_: Cell::new((n_7313 as f64)) });
                }
            }
            n_7313 = n_7313 - 1;
        }
        return <R<S26>>::u();
    }

    fn f_deck_1118(&self, x_7342: i64) -> f64 {
        return ((((43.0 + (0.6 * m::sin(((x_7342 as f64) * 0.3)))) + ((self.f_wnoise_616_0(((x_7342 as f64) * 0.4), 2) - 0.5) * 1.2)) + (if (x_7342 > 40) { (((x_7342 - 40) as f64) * 0.75) } else { 0.0 })) + (if (x_7342 < 14) { (((14 - x_7342) as f64) * 0.5) } else { 0.0 }));
    }

    fn f_vault_1119(&self, x_7343: i64) -> f64 {
        let mut q_7344: f64 = f64::NAN;
        q_7344 = (((x_7343 as f64) - 30.5) / 9.4);
        return (if (m::abs(q_7344) >= 1.0) { 99.0 } else { ((51.0 - (5.4 * m::pow((1.0 - (q_7344 * q_7344)), 0.42))) + ((self.f_wnoise_616_0(((x_7343 as f64) * 0.7), 8) - 0.5) * 0.8)) });
    }

    fn f_bayer_32(&self, x_474: i64, y_475: i64) -> f64 {
        return ((self.g_BAY_44.get((i32i(i32i(i32i((i32i(y_475) & i32i(3))) << (2 & 31))) | i32i((i32i(x_474) & i32i(3))))) + 0.5) / 16.0);
    }

    fn f_clamp_2_3(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_wfbm_617(&self, x_4055: f64, y_4056: f64) -> f64 {
        return (((self.f_wnoise_616_1(x_4055, y_4056) * 0.55) + (self.f_wnoise_616_1(((x_4055 * 2.1) + 5.2), ((y_4056 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_616_1(((x_4055 * 4.3) + 9.1), ((y_4056 * 4.3) + 3.7)) * 0.15));
    }

    fn f_brookY_1120_1(&self, x_7345: f64) -> f64 {
        return (50.2 + (3.2 * self.f_smooth01_150_0(x_7345, 30, 47)));
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ledge_1115(&self, x_7336: f64) -> f64 {
        return ((45.4 + (0.9 * m::sin(((x_7336 * 0.21) + 1.0)))) + ((self.f_wnoise_616_0((x_7336 * 0.5), 7) - 0.5) * 1.2));
    }

    fn f_flow_1125(&self) {
        let mut psi_7380: Ta<f32> = <Ta<f32>>::u();
        let mut on_7381: Ta<u8> = <Ta<u8>>::u();
        let mut D_7382: Ta<f32> = <Ta<f32>>::u();
        let mut i_7383: i64 = 0;
        let mut x_7384: f64 = f64::NAN;
        let mut y_7385: i64 = 0;
        let mut n_7386: i64 = 0;
        let mut it_7387: i64 = 0;
        let mut a_7388: f64 = f64::NAN;
        let mut b_7389: i64 = 0;
        let mut c_7390: i64 = 0;
        let mut q_7391: f64 = f64::NAN;
        let mut R_7392: Arr<f64> = <Arr<f64>>::u();
        let mut sn_7393: Ta<f32> = <Ta<f32>>::u();
        let mut sk_7394: Ta<f32> = <Ta<f32>>::u();
        let mut nb_7395: [f64; 4] = <[f64; 4]>::u();
        let mut j_7396: i64 = 0;
        let mut p_7397: f64 = f64::NAN;
        let mut sc_7398: f64 = f64::NAN;
        let mut F_7399: f64 = f64::NAN;
        let mut W0_7400: f64 = f64::NAN;
        let mut l_7401: i64 = 0;
        let mut A_7402: Ta<f32> = <Ta<f32>>::u();
        let mut B_7403: Ta<f32> = <Ta<f32>>::u();
        let mut i_2_10639: i64 = 0;
        let mut i_3_10640: f64 = f64::NAN;
        let mut i_4_10641: i64 = 0;
        let mut i_5_10642: f64 = f64::NAN;
        let mut i_6_10643: f64 = f64::NAN;
        let mut i_7_10644: f64 = f64::NAN;
        let mut i_8_10645: f64 = f64::NAN;
        let mut i_9_10646: f64 = f64::NAN;
        let mut i_10_10647: f64 = f64::NAN;
        let mut x_3_10649: f64 = f64::NAN;
        let mut x_4_10650: f64 = f64::NAN;
        let mut x_5_10651: f64 = f64::NAN;
        let mut y_3_10653: i64 = 0;
        let mut y_4_10654: i64 = 0;
        let mut y_5_10655: i64 = 0;
        let mut it_2_10656: i64 = 0;
        let mut it_3_10657: i64 = 0;
        let mut n_2_10658: i64 = 0;
        let mut n_4_10660: i64 = 0;
        let mut n_5_10661: i64 = 0;
        let mut n_6_10662: i64 = 0;
        let mut n_7_10663: i64 = 0;
        let mut n_8_10664: i64 = 0;
        let mut n_9_10665: i64 = 0;
        let mut c_3_10667: f64 = f64::NAN;
        let mut c_4_10668: i64 = 0;
        let mut a_3_10670: i64 = 0;
        let mut a_4_10671: f64 = f64::NAN;
        let mut a_5_10672: f64 = f64::NAN;
        let mut a_6_10673: f64 = f64::NAN;
        let mut a_7_10674: f64 = f64::NAN;
        let mut a_8_10675: f64 = f64::NAN;
        let mut a_9_10676: f64 = f64::NAN;
        let mut a_10_10677: f64 = f64::NAN;
        let mut j_3_10679: i64 = 0;
        let mut j_4_10680: i64 = 0;
        let mut j_5_10681: i64 = 0;
        let mut q_3_10683: f64 = f64::NAN;
        let mut q_4_10684: R<S24> = <R<S24>>::u();
        let mut q_5_10685: f64 = f64::NAN;
        let mut q_6_10686: f64 = f64::NAN;
        let mut q_7_10687: R<S24> = <R<S24>>::u();
        let mut q_8_10688: f64 = f64::NAN;
        let mut l_3_10690: i64 = 0;
        let mut l_4_10691: i64 = 0;
        let mut l_5_10692: f64 = f64::NAN;
        let mut sc_3_10694: f64 = f64::NAN;
        let mut b_3_10696: f64 = f64::NAN;
        let mut b_4_10697: f64 = f64::NAN;
        let mut b_5_10698: f64 = f64::NAN;
        let mut b_6_10699: f64 = f64::NAN;
        let mut b_7_10700: f64 = f64::NAN;
        let mut b_8_10701: f64 = f64::NAN;
        let mut p_2_10704: f64 = f64::NAN;
        let mut p_4_10706: f64 = f64::NAN;
        psi_7380 = self.g_G_7134.r().psi_.get();
        on_7381 = Ta::<u8>::new(8192.0);
        D_7382 = (Ta::<f32>::new(8192.0)).fill(1000000.0, f64::NAN, f64::NAN);
        R_7392 = self.g_G_7134.r().rv_.get();
        sn_7393 = Ta::<f32>::new((self.g_ST_7145.len() as f64));
        sk_7394 = Ta::<f32>::new((self.g_ST_7145.len() as f64));
        nb_7395 = [1.0, -1.0, 128.0, -128.0];
        R_7392.clone().for_each(|b0_: f64, b1_: i64| { let mut i_7404: f64 = b0_;         if !(self.g_G_7134.r().br_.r().getif(i_7404) != 0) {
            on_7381.setif(i_7404, 1);;
        }
 });
        i_7383 = (34 * 128);;
        'l1: while (i_7383 < 8192) {
            if (self.g_G_7134.r().stn_.r().geti(i_7383) >= 0) {
                on_7381.seti(i_7383, 2);;
            }
            i_7383 = i_7383 + 1;
        }
        i_2_10639 = 0;;
        'l2: while (i_2_10639 < 8192) {
            x_7384 = ((i_2_10639 % 128) as f64);;
            y_7385 = (i32f(((i_2_10639 as f64) / 128.0)) | i32i(0));;
            psi_7380.set(i_2_10639, (if (on_7381.geti(i_2_10639) != 0) { (0.3 + ((x_7384 - 75.0) * 0.006)) } else { (if ((y_7385 < 42) && (x_7384 > 86.0)) { 0.74 } else { ((if (x_7384 > 90.0) { 1 } else { 0 }) as f64) }) }));;
            i_2_10639 = i_2_10639 + 1;
        }
        it_7387 = 0;;
        'l3: while (it_7387 < 420) {
            n_7386 = 0;;
            'l4: while (n_7386 < self.g_ST_7145.len()) {
                { let t2 = n_7386; let t3 = { let t0 = n_7386; let t1 = 0; sk_7394.seti(t0, t1); t1 }; sn_7393.seti(t2, t3); };
                n_7386 = n_7386 + 1;
            }
            n_2_10658 = 0;;
            'l5: while (n_2_10658 < R_7392.len()) {
                'c5: {
                    i_3_10640 = R_7392.get(n_2_10658);;
                    if (on_7381.getif(i_3_10640) != 1) {
                        break 'c5;
                    }
                    x_3_10649 = (i_3_10640 % 128.0);;
                    y_3_10653 = (i32f((i_3_10640 / 128.0)) | i32i(0));;
                    a_7388 = ({ let a_ = 0; c_7390 = a_; a_ } as f64);;
                    j_7396 = 0;;
                    'l6: while (j_7396 < 4) {
                        'c6: {
                            if (((((j_7396 == 0) && (x_3_10649 == 127.0)) || ((j_7396 == 1) && (x_3_10649 == 0.0))) || ((j_7396 == 2) && (y_3_10653 == 63))) || ((j_7396 == 3) && (y_3_10653 < 37))) {
                                break 'c6;
                            }
                            q_7391 = (i_3_10640 + vg(&nb_7395, j_7396));;
                            a_7388 = (a_7388 + psi_7380.getf(q_7391));;
                            c_7390 = c_7390 + 1;
                            if (on_7381.getif(q_7391) == 2) {
                                l_7401 = self.g_G_7134.r().stn_.r().getif(q_7391);;
                                { let t4 = l_7401; let t5 = sn_7393.get(t4); let t6 = (t5 + psi_7380.getf(i_3_10640)); sn_7393.set(t4, t6);  };
                                { let t7 = l_7401; let t8 = sk_7394.get(t7); let n_ = t8 + 1.0; sk_7394.set(t7, n_);  };
                            }
                        }
                        j_7396 = j_7396 + 1;
                    }
                    { let t9 = i_3_10640; let t10 = psi_7380.getf(t9); let t11 = (t10 + (((a_7388 / (c_7390 as f64)) - psi_7380.getf(i_3_10640)) * (if (it_7387 < 320) { 1.5 } else { 0.8 }))); psi_7380.setf(t9, t11);  };
                }
                n_2_10658 = n_2_10658 + 1;
            }
            i_4_10641 = (38 * 128);;
            'l7: while (i_4_10641 < 8192) {
                if (on_7381.geti(i_4_10641) == 2) {
                    l_3_10690 = self.g_G_7134.r().stn_.r().geti(i_4_10641);;
                    if tr(sk_7394.get(l_3_10690)) {
                        { let t12 = i_4_10641; let t13 = psi_7380.get(t12); let t14 = (t13 + (((sn_7393.get(l_3_10690) / sk_7394.get(l_3_10690)) - psi_7380.get(i_4_10641)) * 0.6)); psi_7380.set(t12, t14);  };
                    }
                }
                i_4_10641 = i_4_10641 + 1;
            }
            it_7387 = it_7387 + 1;
        }
        n_4_10660 = 0;;
        'l8: while (n_4_10660 < R_7392.len()) {
            i_5_10642 = R_7392.get(n_4_10660);;
            if ((on_7381.getif(i_5_10642) == 1) && (((i32f((i_5_10642 / 128.0)) | i32i(0)) == 36) || (((i_5_10642 % 128.0) == 127.0) && ((i32f((i_5_10642 / 128.0)) | i32i(0)) < 44)))) {
                D_7382.setif(i_5_10642, (if ((i_5_10642 % 128.0) == 127.0) { 12 } else { 0 }));;
            }
            n_4_10660 = n_4_10660 + 1;
        }
        it_2_10656 = 0;;
        'l9: while (it_2_10656 < 10) {
            l_4_10691 = 0;;
            'l10: while (l_4_10691 < R_7392.len()) {
                'c10: {
                    i_6_10643 = R_7392.get((if ((i32i(it_2_10656) & i32i(1)) != 0) { ((R_7392.len() - 1) - l_4_10691) } else { l_4_10691 }));;
                    if (on_7381.getif(i_6_10643) != 1) {
                        break 'c10;
                    }
                    x_4_10650 = (i_6_10643 % 128.0);;
                    y_4_10654 = (i32f((i_6_10643 / 128.0)) | i32i(0));;
                    sc_7398 = m::pow(self.f_scale__1114_0(y_4_10654), 0.9);;
                    a_3_10670 = (-1);;
                    'l11: while (a_3_10670 < 2) {
                        b_7389 = (-1);;
                        'l12: while (b_7389 < 2) {
                            'c12: {
                                if (((((!(a_3_10670 != 0) && !(b_7389 != 0)) || ((x_4_10650 + (a_3_10670 as f64)) < 0.0)) || ((x_4_10650 + (a_3_10670 as f64)) > 127.0)) || ((y_4_10654 + b_7389) < 36)) || ((y_4_10654 + b_7389) > 63)) {
                                    break 'c12;
                                }
                                q_3_10683 = ((i_6_10643 + ((b_7389 * 128) as f64)) + (a_3_10670 as f64));;
                                if (on_7381.getif(q_3_10683) == 1) {
                                    D_7382.setf(i_6_10643, m::min(D_7382.getf(i_6_10643), (D_7382.getf(q_3_10683) + (m::sqrt(((((a_3_10670 * a_3_10670) as f64) * 0.7) + (((b_7389 * b_7389) as f64) * 1.7))) / sc_7398))));;
                                }
                            }
                            b_7389 = b_7389 + 1;
                        }
                        a_3_10670 = a_3_10670 + 1;
                    }
                }
                l_4_10691 = l_4_10691 + 1;
            }
            it_2_10656 = it_2_10656 + 1;
        }
        n_5_10661 = 0;;
        'l13: while (n_5_10661 < R_7392.len()) {
            i_7_10644 = R_7392.get(n_5_10661);;
            x_5_10651 = (i_7_10644 % 128.0);;
            y_5_10655 = (i32f((i_7_10644 / 128.0)) | i32i(0));;
            sc_3_10694 = self.f_scale__1114_0(y_5_10655);;
            F_7399 = 0.0;;
            W0_7400 = 0.0;;
            if (self.g_G_7134.r().br_.r().getif(i_7_10644) != 0) {
                p_7397 = self.f_clamp_2_4(((((y_5_10655 as f64) - self.f_brookY_1120_1(x_5_10651)) + 3.0) / 6.0), 0, 0.99);;
                self.g_G_7134.r().ln_.r().setif(i_7_10644, (56 + i64f(m::floor((p_7397 * 6.0)))));;
                self.g_G_7134.r().ty_.r().setf(i_7_10644, ((x_5_10651 * 1.1) + (y_5_10655 as f64)));;
                F_7399 = (0.18 + (0.3 * m::exp((-(m::sq(((x_5_10651 - 40.0) / 3.0)))))));;
            } else {
                p_2_10704 = self.f_clamp_2_4(psi_7380.getf(i_7_10644), 0, 0.999);;
                self.g_G_7134.r().ln_.r().setif(i_7_10644, (if (y_5_10655 < 48) { i64f(m::floor((p_2_10704 * 16.0))) } else { (16 + i64f(m::floor((p_2_10704 * 40.0)))) }));;
                self.g_G_7134.r().ty_.r().setf(i_7_10644, (if (D_7382.getf(i_7_10644) > 100000.0) { ((x_5_10651 * 0.4) + ((y_5_10655 * 2) as f64)) } else { D_7382.getf(i_7_10644) }));;
                j_3_10679 = 0;;
                'l14: while (j_3_10679 < self.g_ST_7145.len()) {
                    q_4_10684 = self.g_ST_7145.get(j_3_10679);;
                    b_3_10696 = ((y_5_10655 as f64) - q_4_10684.y_.get());;
                    if ((b_3_10696 > ((-q_4_10684.r_.get()) * 0.5)) && (b_3_10696 < (q_4_10684.r_.get() * 1.9))) {
                        a_4_10671 = psi_7380.get((((i32i(63.min(i64f(m::round((q_4_10684.y_.get() - 1.0))))) | i32i(0)) * 128) + i64f(m::round(q_4_10684.x_.get()))));;
                        c_3_10667 = ((p_2_10704 - a_4_10671) * ((if (y_5_10655 < 48) { 16 } else { 40 }) as f64));;
                        if ((b_3_10696 > 0.4) && (m::abs((x_5_10651 - q_4_10684.x_.get())) < (q_4_10684.r_.get() * 1.7))) {
                            l_5_10692 = (m::abs((x_5_10651 - q_4_10684.x_.get())) - (q_4_10684.r_.get() * (0.95 - ((0.3 * b_3_10696) / q_4_10684.r_.get()))));;
                            F_7399 = m::max(F_7399, (((1.0 - (b_3_10696 / (q_4_10684.r_.get() * 1.9))) * 0.8) * m::exp((((-l_5_10692) * l_5_10692) / (0.8 + (q_4_10684.r_.get() * 0.08))))));;
                            if ((m::abs(c_3_10667) < 1.2) && (b_3_10696 < (q_4_10684.r_.get() * 0.9))) {
                                W0_7400 = (W0_7400 - 0.12);;
                            }
                        }
                        a_5_10672 = (m::abs((x_5_10651 - q_4_10684.x_.get())) - q_4_10684.r_.get());;
                        if (((b_3_10696 < 1.6) && (a_5_10672 < 1.8)) && (a_5_10672 > -1.0)) {
                            F_7399 = m::max(F_7399, 0.7);;
                        }
                        if (((b_3_10696 >= 0.0) && (b_3_10696 < 1.8)) && (a_5_10672 < 0.0)) {
                            F_7399 = m::max(F_7399, 0.66);;
                        }
                    }
                    j_3_10679 = j_3_10679 + 1;
                }
                a_6_10673 = ((y_5_10655 as f64) - self.f_ledge_1115(x_5_10651));;
                b_4_10697 = m::exp((-(m::sq(((x_5_10651 - 88.0) / 4.6)))));;
                if ((y_5_10655 > 42) && (x_5_10651 < 109.0)) {
                    if ((a_6_10673 > (-1.6)) && (a_6_10673 <= 0.0)) {
                        W0_7400 = (W0_7400 + 0.5);;
                        F_7399 = 0.0;;
                    } else {
                        if ((a_6_10673 > 0.0) && (a_6_10673 < 3.4)) {
                            F_7399 = (1.15 - (0.95 * b_4_10697));;
                            W0_7400 = (W0_7400 + (if (a_6_10673 < 1.2) { (0.16 - (0.5 * b_4_10697)) } else { ((-0.12) - (0.12 * b_4_10697)) }));;
                        } else {
                            if ((a_6_10673 >= 3.4) && (a_6_10673 < 4.8)) {
                                F_7399 = 1.3;;
                            } else {
                                if ((a_6_10673 >= 4.8) && (a_6_10673 < 8.0)) {
                                    F_7399 = m::max(F_7399, (0.55 - ((a_6_10673 - 4.8) * 0.16)));;
                                }
                            }
                        }
                    }
                }
                a_7_10674 = (((x_5_10651 - 85.0) - (((y_5_10655 - 54) as f64) * 0.05)) / 4.0);;
                b_5_10698 = (((y_5_10655 - 57) as f64) / 5.5);;
                q_5_10685 = ((a_7_10674 * a_7_10674) + (b_5_10698 * b_5_10698));;
                if (q_5_10685 < 1.0) {
                    W0_7400 = (W0_7400 - (0.2 * (1.0 - q_5_10685)));;
                    F_7399 = (F_7399 * (0.4 + (0.6 * q_5_10685)));;
                }
                if (y_5_10655 < 40) {
                    F_7399 = m::max(F_7399, (0.3 * (1.0 - (((y_5_10655 - 36) as f64) / 5.0))));;
                }
                a_8_10675 = ((x_5_10651 - 55.5) / 7.0);;
                b_6_10699 = (((y_5_10655 - 55) as f64) / 3.0);;
                q_6_10686 = ((a_8_10675 * a_8_10675) + (b_6_10699 * b_6_10699));;
                if (q_6_10686 < 1.0) {
                    self.g_G_7134.r().ln_.r().setif(i_7_10644, (62 + (if (q_6_10686 > 0.4) { 0 } else { 1 })));;
                    self.g_G_7134.r().ty_.r().setf(i_7_10644, (((m::atan2(b_6_10699, a_8_10675) / 6.283185307179586) * 34.9) + 100.0));;
                    W0_7400 = (W0_7400 - 0.1);;
                    F_7399 = 0.1;;
                }
            }
            if !(self.g_G_7134.r().br_.r().getif(i_7_10644) != 0) {
                j_4_10680 = 0;;
                'l15: while (j_4_10680 < self.g_ST_7145.len()) {
                    q_7_10687 = self.g_ST_7145.get(j_4_10680);;
                    b_7_10700 = ((y_5_10655 as f64) - q_7_10687.y_.get());;
                    a_9_10676 = ((x_5_10651 - q_7_10687.x_.get()) / q_7_10687.r_.get());;
                    if (self.g_G_7134.r().stn_.r().getif(i_7_10644) == j_4_10680) {
                        self.g_G_7134.r().ln_.r().setif(i_7_10644, (56 + (i32i(y_5_10655) & i32i(1))));;
                        self.g_G_7134.r().ty_.r().setf(i_7_10644, (((m::abs(a_9_10676) * q_7_10687.r_.get()) * 1.3) + ((y_5_10655 * 5) as f64)));;
                        F_7399 = 0.72;;
                        W0_7400 = 0.1;;
                    } else {
                        if (((b_7_10700 > 0.0) && (b_7_10700 < (q_7_10687.r_.get() * 0.75))) && (m::abs(a_9_10676) < (0.95 - (b_7_10700 / q_7_10687.r_.get())))) {
                            self.g_G_7134.r().ln_.r().setif(i_7_10644, (57 + (y_5_10655 % 5)));;
                            self.g_G_7134.r().ty_.r().setf(i_7_10644, (((m::abs(a_9_10676) * q_7_10687.r_.get()) * 0.8) + ((y_5_10655 * 9) as f64)));;
                            F_7399 = (if (b_7_10700 < 1.6) { 0.62 } else { 0.15 });;
                            W0_7400 = (-0.1);;
                        }
                    }
                    j_4_10680 = j_4_10680 + 1;
                }
            }
            self.g_G_7134.r().fo_.r().setf(i_7_10644, F_7399);;
            self.g_G_7134.r().w0_.r().setf(i_7_10644, W0_7400);;
            n_5_10661 = n_5_10661 + 1;
        }
        self.g_G_7134.r().gx_.set(Ta::<f32>::new(8192.0));;
        self.g_G_7134.r().gy_.set(Ta::<f32>::new(8192.0));;
        { let t15 = self.g_G_7134.get(); let t16 = self.f_tile_1108(16, 16, 91, [0.86, 0.14, 0.0]); t15.gl_.set(t16); };
        A_7402 = Ta::<f32>::new(8192.0);
        B_7403 = Ta::<f32>::new(8192.0);
        n_6_10662 = 0;;
        'l16: while (n_6_10662 < R_7392.len()) {
            i_8_10645 = R_7392.get(n_6_10662);;
            A_7402.setf(i_8_10645, (if (self.g_G_7134.r().br_.r().getif(i_8_10645) != 0) { ((i_8_10645 % 128.0) * 1.1) } else { (if (D_7382.getf(i_8_10645) > 100000.0) { -1.0 } else { D_7382.getf(i_8_10645) }) }));;
            { let t17 = i_8_10645; let t18 = (if (self.g_G_7134.r().br_.r().getif(i_8_10645) != 0) { (((((i32f((i_8_10645 / 128.0)) | i32i(0)) as f64) - self.f_brookY_1120_1((i_8_10645 % 128.0))) * 3.0) + 40.0) } else { (psi_7380.getf(i_8_10645) * 120.0) }); B_7403.setf(t17, t18); };
            n_6_10662 = n_6_10662 + 1;
        }
        it_3_10657 = 0;;
        'l17: while (it_3_10657 < 5) {
            n_7_10663 = 0;;
            'l18: while (n_7_10663 < R_7392.len()) {
                'c18: {
                    i_9_10646 = R_7392.get(n_7_10663);;
                    if ((it_3_10657 < 1) && (A_7402.getf(i_9_10646) < 0.0)) {
                        A_7402.setf(i_9_10646, (if (A_7402.getf((i_9_10646 - 128.0)) >= 0.0) { (A_7402.getf((i_9_10646 - 128.0)) + 1.0) } else { 40.0 }));;
                        break 'c18;
                    }
                    a_10_10677 = A_7402.getf(i_9_10646);;
                    b_8_10701 = B_7403.getf(i_9_10646);;
                    c_4_10668 = 1;;
                    j_5_10681 = 0;;
                    'l19: while (j_5_10681 < 4) {
                        q_8_10688 = (i_9_10646 + vg(&nb_7395, j_5_10681));;
                        if ((((q_8_10688 < 8192.0) && ((on_7381.getif(q_8_10688) != 0) || (self.g_G_7134.r().br_.r().getif(q_8_10688) != 0))) && (self.g_G_7134.r().br_.r().getif(q_8_10688) == self.g_G_7134.r().br_.r().getif(i_9_10646))) && (A_7402.getf(q_8_10688) > 0.0)) {
                            a_10_10677 = (a_10_10677 + A_7402.getf(q_8_10688));;
                            b_8_10701 = (b_8_10701 + B_7403.getf(q_8_10688));;
                            c_4_10668 = c_4_10668 + 1;
                        }
                        j_5_10681 = j_5_10681 + 1;
                    }
                    A_7402.setf(i_9_10646, (a_10_10677 / (c_4_10668 as f64)));;
                    B_7403.setf(i_9_10646, (b_8_10701 / (c_4_10668 as f64)));;
                }
                n_7_10663 = n_7_10663 + 1;
            }
            it_3_10657 = it_3_10657 + 1;
        }
        n_8_10664 = 0;;
        'l20: while (n_8_10664 < R_7392.len()) {
            i_10_10647 = R_7392.get(n_8_10664);;
            self.g_G_7134.r().gx_.r().setf(i_10_10647, (A_7402.getf(i_10_10647) * 1.15));;
            self.g_G_7134.r().gy_.r().setf(i_10_10647, (B_7403.getf(i_10_10647) + 128.0));;
            n_8_10664 = n_8_10664 + 1;
        }
        { let t19 = self.g_G_7134.get(); let t20 = Arr::of([0.24, 0.36, 0.46, 0.55, 0.64].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut v_7405: f64 = b0_;         let mut o_7406: Arr<f64> = <Arr<f64>>::u();
        let mut x_7407: i64 = 0;
        let mut y_7408: i64 = 0;
        let mut last_7409: i64 = 0;
        let mut yy_7410: i64 = 0;
        let mut g_7411: i64 = 0;
        let mut n_7412: i64 = 0;
        o_7406 = Arr::<f64>::of(vec![]);
        last_7409 = 80;
        y_7408 = 36;;
        'l21: while (y_7408 < 66) {
            yy_7410 = 63.min(y_7408);
            g_7411 = (-1);
            x_7407 = i64f(m::round(self.f_pl_1110_0(&self.g_LB_7142, yy_7410)));;
            'l22: while ((x_7407 as f64) < self.f_pl_1110_0(&self.g_RB_7143, yy_7410)) {
                if ((self.g_G_7134.r().psi_.r().get(((yy_7410 * 128) + x_7407)) >= v_7405) && (self.g_G_7134.r().stn_.r().geti(((yy_7410 * 128) + x_7407)) < 0)) {
                    g_7411 = x_7407;;
                    break 'l22;
                }
                x_7407 = x_7407 + 1;
            }
            last_7409 = (if (g_7411 < 0) { last_7409 } else { g_7411 });;
            let _ = o_7406.push(((last_7409 as f64) + 1e-7));
            y_7408 = y_7408 + 1;
        }
        n_7412 = 0;
        'l23: while (n_7412 < 3) {
            o_7406 = o_7406.clone().map(|b0_: f64, b1_: i64| -> f64 { let mut q_7413: f64 = b0_; let mut i_7414: i64 = b1_;         return (((o_7406.get(0.max((i_7414 - 1))) + (q_7413 * 2.0)) + o_7406.get(29.min((i_7414 + 1)))) / 4.0);
 });;
            n_7412 = n_7412 + 1;
        }
        return o_7406.clone();
 }); t19.way_.set(t20); };
        self.g_G_7134.r().sp_.set(Ta::<f32>::new(64.0));;
        n_9_10665 = 0;;
        'l24: while (n_9_10665 < 64) {
            p_4_10706 = (if (n_9_10665 < 16) { ((n_9_10665 as f64) / 16.0) } else { (((n_9_10665 - 16) as f64) / 40.0) });;
            { let t21 = (self.g_G_7134.r().sp_.get()); let t22 = n_9_10665; let t23 = (if (n_9_10665 > 61) { 0.16 } else { (if (n_9_10665 > 55) { 0.55 } else { ((0.34 + (0.66 * (1.0 - m::pow((m::abs((p_4_10706 - 0.42)) / 0.58), 2.4)))) * (0.88 + (0.24 * self.f_hsh_615_0(((n_9_10665 as f64) * 3.1))))) }) }); t21.set(t22, t23); };
            n_9_10665 = n_9_10665 + 1;
        }
    }

    fn f_build_1121(&self) {
        let mut x_7347: i64 = 0;
        let mut y_7348: i64 = 0;
        let mut i_7349: i64 = 0;
        let mut n_7350: i64 = 0;
        let mut m_7351: i64 = 0;
        let mut v_7352: f64 = f64::NAN;
        let mut z_7353: f64 = f64::NAN;
        let mut a_7354: f64 = f64::NAN;
        let mut b_7355: i64 = 0;
        let mut d_7356: f64 = f64::NAN;
        let mut L1_7357: f64 = f64::NAN;
        let mut L2_7358: f64 = f64::NAN;
        let mut sn_7359: f64 = f64::NAN;
        let mut fl_7360: f64 = f64::NAN;
        let mut j_7361: i64 = 0;
        let mut p_7362: [f64; 5] = <[f64; 5]>::u();
        let mut q_7363: f64 = f64::NAN;
        let mut t_7364: f64 = f64::NAN;
        let mut sc_7365: f64 = f64::NAN;
        let mut tops_7367: Arr<f64> = <Arr<f64>>::u();
        let mut rank_7368: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut h_7369: f64 = f64::NAN;
        let mut l_7370: f64 = f64::NAN;
        let mut r_7371: f64 = f64::NAN;
        let mut bk_7372: bool = false;
        let mut bd_7373: f64 = f64::NAN;
        let mut kx_7374: f64 = f64::NAN;
        let mut tl_7375: f64 = f64::NAN;
        let mut x_2_10573: i64 = 0;
        let mut x_3_10574: i64 = 0;
        let mut x_4_10575: f64 = f64::NAN;
        let mut n_2_10576: i64 = 0;
        let mut n_3_10577: i64 = 0;
        let mut y_2_10580: i64 = 0;
        let mut i_3_10582: i64 = 0;
        let mut m_3_10584: i64 = 0;
        let mut sn_3_10590: f64 = f64::NAN;
        let mut b_2_10593: f64 = f64::NAN;
        let mut b_3_10594: f64 = f64::NAN;
        let mut b_4_10595: f64 = f64::NAN;
        let mut b_5_10596: R<S24> = <R<S24>>::u();
        let mut b_6_10597: f64 = f64::NAN;
        let mut p_3_10600: [f64; 5] = <[f64; 5]>::u();
        let mut t_3_10602: bool = false;
        let mut t_4_10603: f64 = f64::NAN;
        let mut t_5_10604: f64 = f64::NAN;
        let mut t_6_10605: f64 = f64::NAN;
        let mut a_2_10606: bool = false;
        let mut a_4_10608: f64 = f64::NAN;
        let mut a_5_10609: f64 = f64::NAN;
        let mut a_6_10610: f64 = f64::NAN;
        let mut a_7_10611: f64 = f64::NAN;
        let mut a_8_10612: f64 = f64::NAN;
        let mut a_9_10613: f64 = f64::NAN;
        let mut a_10_10614: f64 = f64::NAN;
        let mut a_11_10615: f64 = f64::NAN;
        let mut a_12_10616: f64 = f64::NAN;
        let mut a_13_10617: f64 = f64::NAN;
        let mut a_14_10618: f64 = f64::NAN;
        let mut a_15_10619: f64 = f64::NAN;
        let mut a_16_10620: f64 = f64::NAN;
        let mut a_17_10621: f64 = f64::NAN;
        let mut q_2_10622: f64 = f64::NAN;
        let mut q_3_10623: f64 = f64::NAN;
        let mut q_5_10625: f64 = f64::NAN;
        let mut q_6_10626: f64 = f64::NAN;
        let mut q_7_10627: R<S25> = <R<S25>>::u();
        let mut q_8_10628: R<S26> = <R<S26>>::u();
        let mut d_3_10630: i64 = 0;
        let mut d_4_10631: f64 = f64::NAN;
        let mut d_5_10632: f64 = f64::NAN;
        self.g_G_7134.set({ let t0: Ta<u8> = Ta::<u8>::new(8192.0); let t1: Ta<u8> = Ta::<u8>::new(8192.0); let t2: Ta<f32> = self.f_f_1122(); let t3: Ta<f32> = self.f_f_1122(); let t4: Ta<f32> = self.f_f_1122(); let t5: Ta<f32> = self.f_f_1122(); let t6: Ta<f32> = self.f_f_1122(); let t7: Ta<f32> = self.f_f_1122(); let t8: Arr<Ta<f32>> = Arr::<Ta<f32>>::of(vec![self.f_f_1122(), self.f_f_1122(), self.f_f_1122()]); let t9: Ta<f32> = self.f_tile_1108(16, 8, 3, [0.55, 0.29, 0.16]); let t10: Ta<f32> = self.f_tile_1108(5, 12, 71, [0.55, 0.29, 0.16]); let t11: Ta<f32> = self.f_tile_1108(22, 64, 31, [0.7, 0.3, 0.0]); let t12: Ta<u8> = Ta::<u8>::new(8192.0); let t13: Ta<u8> = Ta::<u8>::new(8192.0); let t14: Ta<f32> = self.f_f_1122(); let t15: Ta<f32> = self.f_f_1122(); let t16: Ta<f32> = self.f_f_1122(); let t17: Arr<f64> = Arr::<f64>::of(vec![]); let t18: Ta<u8> = Ta::<u8>::new(8192.0); let t19: Arr<[f64; 2]> = Arr::<[f64; 2]>::of(vec![]); let t20: Arr<[f64; 3]> = Arr::<[f64; 3]>::of(vec![]); let t21: Ta<u8> = Ta::<u8>::new(8192.0); let t22: Ta<f32> = self.f_f_1122(); let t23: Ta<u8> = Ta::<u8>::new(8192.0); R::new(S27 { m_: JC::new(t0), sh_: JC::new(t1), z_: JC::new(t2), sn_: JC::new(t3), ha_: JC::new(t4), sl_: JC::new(t5), fl_: JC::new(t6), pd_: JC::new(t7), L_: JC::new(t8), nb_: JC::new(t9), st_: JC::new(t10), wn_: JC::new(t11), dry_: JC::new(t12), ln_: JC::new(t13), ty_: JC::new(t14), fo_: JC::new(t15), w0_: JC::new(t16), rv_: JC::new(t17), wm_: JC::new(t18), cv_: JC::new(t19), gap_: JC::new(t20), ed_: JC::new(t21), psi_: JC::new(t22), br_: JC::new(t23), wl_: JC::new(<Arr<Ta<f32>>>::u()), stn_: JC::new(<Ta<i8>>::u()), gx_: JC::new(<Ta<f32>>::u()), gy_: JC::new(<Ta<f32>>::u()), gl_: JC::new(<Ta<f32>>::u()), way_: JC::new(<Arr<Arr<f64>>>::u()), sp_: JC::new(<Ta<f32>>::u()) }) });;
        { let t24 = self.g_G_7134.get(); let t25 = Arr::<Ta<f32>>::of(vec![self.f_f_1122(), self.f_f_1122(), self.f_f_1122()]); t24.wl_.set(t25); };
        { let t26 = self.g_G_7134.get(); let t27 = (Ta::<i8>::new(8192.0)).fill(-1.0, f64::NAN, f64::NAN); t26.stn_.set(t27); };
        tops_7367 = Arr::<f64>::of(vec![]);
        rank_7368 = Arr::<[f64; 2]>::of(vec![]);
        x_7347 = 0;;
        'l1: while (x_7347 < 128) {
            let _ = tops_7367.clone().push((27.0 - (self.f_wnoise_616_0(((x_7347 as f64) * 0.12), 4) * 1.6)));
            x_7347 = x_7347 + 1;
        }
        x_2_10573 = 0;; n_7350 = 0;;
        'l2: while (x_2_10573 < 130) {
            h_7369 = (2.0 + (self.f_hsh_615_0(((n_7350 as f64) * 3.7)) * 3.2));
            j_7361 = (-2);;
            'l3: while (j_7361 < 3) {
                if (((x_2_10573 + j_7361) >= 0) && ((x_2_10573 + j_7361) < 128)) {
                    { let t28 = (x_2_10573 + j_7361); let t29 = m::min(tops_7367.get((x_2_10573 + j_7361)), ((27.4 - h_7369) + ((j_7361.abs() as f64) * (1.3 + self.f_hsh_615_1((n_7350 + 4)))))); tops_7367.set(t28, t29); };
                }
                j_7361 = j_7361 + 1;
            }
            x_2_10573 = (x_2_10573 + (2 + i64f(m::floor((self.f_hsh_615_0(((n_7350 as f64) * 7.1)) * 2.4)))));;
            n_7350 = n_7350 + 1;
        }
        y_7348 = 0;;
        'l4: while (y_7348 < 64) {
            x_3_10574 = 0;;
            'l5: while (x_3_10574 < 128) {
                i_7349 = ((y_7348 * 128) + x_3_10574);;
                m_7351 = 0;;
                v_7352 = 0.5;;
                z_7353 = 1.0;;
                L1_7357 = 0.1;;
                L2_7358 = 0.2;;
                sn_7359 = 9.0;;
                fl_7360 = 9.0;;
                self.g_G_7134.r().sl_.r().seti(i_7349, 9);;
                self.g_G_7134.r().pd_.r().seti(i_7349, 9);;
                sc_7365 = self.f_scale__1114_0(y_7348);;
                n_2_10576 = 0;; b_7355 = 99;;
                'l6: while (n_2_10576 < self.g_PK_7144.len()) {
                    p_7362 = self.g_PK_7144.get(n_2_10576);;
                    t_7364 = ((p_7362[1] + (if ((x_3_10574 as f64) < p_7362[0]) { ((p_7362[0] - (x_3_10574 as f64)) * p_7362[2]) } else { (((x_3_10574 as f64) - p_7362[0]) * p_7362[3]) })) + (((self.f_wnoise_616_0((((x_3_10574 as f64) * 0.33) + ((n_2_10576 * 9) as f64)), (n_2_10576 * 7)) - 0.5) * 3.0) * self.f_smooth01_150_0(m::abs(((x_3_10574 as f64) - p_7362[0])), 0, 6)));;
                    if ((y_7348 as f64) >= t_7364) {
                        b_7355 = n_2_10576;;
                        break 'l6;
                    }
                    n_2_10576 = n_2_10576 + 1;
                }
                if (b_7355 < 99) {
                    p_3_10600 = self.g_PK_7144.get(b_7355);;
                    a_7354 = (((x_3_10574 as f64) - p_3_10600[0]) / (((y_7348 as f64) - p_3_10600[1]) + 3.0));;
                    q_7363 = (((a_7354 * 2.6) + (p_3_10600[4] * 5.0)) + ((self.f_wnoise_616_1(((x_3_10574 as f64) * 0.18), (((y_7348 as f64) * 0.18) + ((b_7355 * 4) as f64))) - 0.5) * 0.9));;
                    d_7356 = (q_7363 - (i64f(m::floor(q_7363)) as f64));;
                    a_2_10606 = (a_7354 < (((self.f_wnoise_616_1(((y_7348 as f64) * 0.35), p_3_10600[4]) - 0.5) * 0.5) + 0.06));;
                    t_3_10602 = (d_7356 < 0.55);;
                    m_7351 = 1;;
                    v_7352 = (if a_2_10606 { (if t_3_10602 { 0.92 } else { 0.66 }) } else { (if t_3_10602 { 0.42 } else { 0.14 }) });;
                    q_2_10622 = self.f_wnoise_616_1((((x_3_10574 as f64) * 0.42) + p_3_10600[4]), ((y_7348 as f64) * 0.3));;
                    if ((((y_7348 as f64) - p_3_10600[1]) > 2.5) && (q_2_10622 > ((if a_2_10606 { 0.7 } else { 0.6 }) - m::min(0.16, (((y_7348 as f64) - p_3_10600[1]) * 0.012))))) {
                        m_7351 = 2;;
                        v_7352 = (if a_2_10606 { 0.7 } else { 0.25 });;
                    }
                    if ((b_7355 == 0) && !a_2_10606) {
                        q_3_10623 = m::abs(((((x_3_10574 - 101) as f64) - (((y_7348 - 6) as f64) * 0.72)) + (m::sin(((y_7348 as f64) * 0.4)) * 1.2)));;
                        if (q_3_10623 < (1.0 + (((y_7348 - 6) as f64) * 0.1))) {
                            m_7351 = 1;;
                            v_7352 = 0.62;;
                        } else {
                            if (q_3_10623 < (2.0 + (((y_7348 - 6) as f64) * 0.1))) {
                                m_7351 = 2;;
                                v_7352 = 0.2;;
                            }
                        }
                    }
                    z_7353 = (if (b_7355 == 0) { 0.84 } else { 0.93 });;
                    L1_7357 = (if a_2_10606 { (if t_3_10602 { 1.0 } else { 0.72 }) } else { 0.1 });;
                    L2_7358 = (if a_2_10606 { (if t_3_10602 { 0.85 } else { 0.6 }) } else { 0.2 });;
                    sn_7359 = (if (m_7351 == 2) { (0.5 + (0.7 * self.f_wnoise_616_1(((x_3_10574 as f64) * 0.4), ((y_7348 as f64) * 0.4)))) } else { 9.0 });;
                }
                if (((y_7348 as f64) >= tops_7367.get(x_3_10574)) && ((x_3_10574 < 62) || (x_3_10574 > 98))) {
                    m_7351 = 3;;
                    v_7352 = ((0.45 + (if (((y_7348 as f64) - tops_7367.get(x_3_10574)) < 1.0) { 0.3 } else { 0.0 })) - (((y_7348 - 24) as f64) * 0.04));;
                    z_7353 = 0.78;;
                    L1_7357 = (if (((y_7348 as f64) - tops_7367.get(x_3_10574)) < 1.0) { 0.4 } else { 0.06 });;
                    L2_7358 = (if (((y_7348 as f64) - tops_7367.get(x_3_10574)) < 1.0) { 0.6 } else { 0.2 });;
                    sn_7359 = ((0.5 + (((y_7348 as f64) - tops_7367.get(x_3_10574)) * 0.18)) + (self.f_hsh_615_1((x_3_10574 * 3)) * 0.3));;
                }
                if ((y_7348 >= 13) && (y_7348 < 28)) {
                    a_4_10608 = (self.f_pl_1110_0(&Arr::<[f64; 2]>::of(vec![[13.0, 91.0], [15.0, 86.0], [17.0, 80.0], [19.0, 76.0], [21.0, 72.5], [23.0, 69.0], [25.0, 63.0], [27.0, 57.0]]), y_7348) + ((self.f_wnoise_616_2(5, ((y_7348 as f64) * 0.6)) - 0.5) * 1.0));;
                    b_2_10593 = self.f_pl_1110_0(&Arr::<[f64; 2]>::of(vec![[13.0, 93.0], [15.0, 95.0], [18.0, 96.0], [21.0, 97.5], [24.0, 99.0], [27.0, 101.0]]), y_7348);;
                    if (((x_3_10574 as f64) >= a_4_10608) && ((x_3_10574 as f64) <= b_2_10593)) {
                        q_5_10625 = (((x_3_10574 as f64) - a_4_10608) / (b_2_10593 - a_4_10608));;
                        d_3_10630 = 9;;
                        n_3_10577 = 0;;
                        'l7: while (n_3_10577 < 3) {
                            t_4_10603 = (((17.0 + ((n_3_10577 as f64) * 3.4)) + (vg(&([3.0, 3.6, 3.0]), n_3_10577) * m::sin((q_5_10625 * 3.141592653589793)))) - (q_5_10625 * 2.0));;
                            if (((m::abs(((y_7348 as f64) - t_4_10603)) < 0.5) && (q_5_10625 > vg(&([0.42, 0.26, 0.34]), n_3_10577))) && (q_5_10625 < vg(&([0.86, 0.8, 0.9]), n_3_10577))) {
                                d_3_10630 = 0;;
                            }
                            n_3_10577 = n_3_10577 + 1;
                        }
                        m_7351 = 17;;
                        v_7352 = (if (d_3_10630 < 1) { (if (q_5_10625 > 0.72) { 0.1 } else { 0.3 }) } else { (if (q_5_10625 < 0.45) { 0.95 } else { (if (q_5_10625 < 0.74) { 0.7 } else { 0.5 }) }) });;
                        if (q_5_10625 > 0.93) {
                            m_7351 = 5;;
                            v_7352 = 0.35;;
                        }
                        z_7353 = 0.8;;
                        sn_7359 = (if (m_7351 == 17) { (if (v_7352 < 0.4) { 0.8 } else { (0.34 + (0.5 * self.f_wnoise_616_1(((x_3_10574 as f64) * 0.2), ((y_7348 as f64) * 0.5)))) }) } else { 0.7 });;
                        L1_7357 = ((0.75 * (1.0 - q_5_10625)) + 0.15);;
                        L2_7358 = (0.7 - (q_5_10625 * 0.3));;
                    }
                }
                if (y_7348 >= (26 + 1)) {
                    l_7370 = (self.f_pl_1110_0(&self.g_LB_7142, y_7348) + (((self.f_wnoise_616_2(3, ((y_7348 as f64) * 0.5)) - 0.5) * 3.0) * sc_7365));
                    r_7371 = (self.f_pl_1110_0(&self.g_RB_7143, y_7348) + (((self.f_wnoise_616_2(9, ((y_7348 as f64) * 0.45)) - 0.5) * 3.0) * sc_7365));
                    bk_7372 = false;
                    d_4_10631 = (if (y_7348 < 35) { -9.0 } else { m::min(((x_3_10574 as f64) - l_7370), (r_7371 - (x_3_10574 as f64))) });;
                    if (y_7348 >= 35) {
                        d_4_10631 = (d_4_10631 + (((self.f_wnoise_616_1(((x_3_10574 as f64) * 0.35), ((y_7348 as f64) * 0.55)) - 0.5) * 2.4) * sc_7365));;
                    }
                    if ((y_7348 >= 36) && (d_4_10631 > 0.0)) {
                        bd_7373 = self.f_bed_1112(x_3_10574, y_7348, l_7370, r_7371);
                    } else {
                        bd_7373 = 9.0;;
                    }
                    if (x_3_10574 > 95) {
                        a_5_10609 = ((41.4 - (((x_3_10574 - 104) as f64) * 0.045)) + (0.5 * m::sin(((x_3_10574 as f64) * 0.25))));;
                        a_6_10610 = ((1.25 - m::abs(((y_7348 as f64) - a_5_10609))) * 1.6);;
                        if (a_6_10610 > d_4_10631) {
                            d_4_10631 = a_6_10610;;
                        }
                    }
                    fl_7360 = (if (d_4_10631 > 0.0) { (if (bd_7373 < 9.0) { m::min(bd_7373, m::max((0.5 - ((d_4_10631 * 0.03) / sc_7365)), (if ((x_3_10574 > 95) && (y_7348 < 44)) { 0.02 } else { bd_7373 }))) } else { m::max(0.02, (0.5 - ((d_4_10631 * 0.052) / sc_7365))) }) } else { (0.5 - ((d_4_10631 * 0.07) / sc_7365)) });;
                    if ((x_3_10574 > 21) && (x_3_10574 < 52)) {
                        a_7_10611 = self.f_brookY_1120_0(x_3_10574);;
                        a_8_10612 = (0.3 + (((m::abs(((y_7348 as f64) - a_7_10611)) - 1.4) - (self.f_smooth01_150_1(x_3_10574, 30, 48) * 1.4)) * 0.2));;
                        if (a_8_10612 < fl_7360) {
                            fl_7360 = m::max(0.1, a_8_10612);;
                            bk_7372 = true;;
                        }
                    }
                    z_7353 = (0.72 - (((y_7348 - 26) as f64) * 0.018));;
                    if (((y_7348 > 28) || (x_3_10574 < 58)) || (x_3_10574 > 100)) {
                        if ((fl_7360 < 0.8) && (y_7348 > 34)) {
                            m_7351 = 5;;
                            v_7352 = (0.5 + (if (fl_7360 < 0.46) { (((self.f_wnoise_616_1(((x_3_10574 as f64) * 0.3), ((y_7348 as f64) * 0.7)) - 0.5) * 0.8) + (if (self.f_hsh_615_0((((x_3_10574 as f64) * 3.1) + ((y_7348 as f64) * 9.7))) > 0.9) { 0.22 } else { 0.0 })) } else { ((self.f_wnoise_616_1(((x_3_10574 as f64) * 0.8), ((y_7348 as f64) * 1.1)) - 0.5) * 0.9) }));;
                            L1_7357 = 0.2;;
                            L2_7358 = 0.45;;
                            sn_7359 = ((0.9 - ((fl_7360 - 0.5) * 0.7)) + ((self.f_wnoise_616_1(((x_3_10574 as f64) * 0.3), ((y_7348 as f64) * 0.5)) - 0.5) * 0.4));;
                        } else {
                            m_7351 = 4;;
                            a_9_10613 = (self.f_wnoise_616_1((((x_3_10574 as f64) * 0.07) + 5.0), ((y_7348 as f64) * 0.2)) - 0.5);;
                            v_7352 = (0.56 + (a_9_10613 * 0.8));;
                            L1_7357 = (0.16 + (0.4 * self.f_clamp_2_0((a_9_10613 + 0.3), 0, 1)));;
                            L2_7358 = (0.42 + (a_9_10613 * 0.5));;
                            sn_7359 = (if (((y_7348 > 57) && (x_3_10574 > 28)) && (x_3_10574 < 48)) { 0.5 } else { 5.0 });;
                            let _ = rank_7368.clone().push([(self.f_wnoise_616_1((((x_3_10574 as f64) * 0.062) + 2.0), (((y_7348 as f64) * 0.21) + 6.0)) + ((self.f_wnoise_616_1((((x_3_10574 as f64) * 0.23) + 4.0), ((y_7348 as f64) * 0.5)) - 0.5) * 0.34)), (i_7349 as f64)]);
                            if (fl_7360 < 0.92) {
                                v_7352 = (v_7352 - 0.12);;
                            }
                            a_10_10614 = (((x_3_10574 - 20) as f64) / 12.0);;
                            b_3_10594 = (((y_7348 as f64) - 58.6) / 1.9);;
                            if (((a_10_10614 * a_10_10614) + (b_3_10594 * b_3_10594)) < 1.2) {
                                self.g_G_7134.r().pd_.r().set(i_7349, (0.35 + (0.5 * ((a_10_10614 * a_10_10614) + (b_3_10594 * b_3_10594)))));;
                            }
                            a_11_10615 = (((x_3_10574 - 118) as f64) / 7.0);;
                            b_4_10595 = (((y_7348 - 48) as f64) / 1.0);;
                            if (((a_11_10615 * a_11_10615) + (b_4_10595 * b_4_10595)) < 1.2) {
                                self.g_G_7134.r().pd_.r().set(i_7349, (0.5 + (0.4 * ((a_11_10615 * a_11_10615) + (b_4_10595 * b_4_10595)))));;
                            }
                        }
                    }
                    t_5_10604 = self.f_iceTop_1116(x_3_10574);;
                    if ((((x_3_10574 > 52) && (x_3_10574 < 105)) && ((y_7348 as f64) >= t_5_10604)) && ((y_7348 as f64) < (36.6 + (if ((x_3_10574 - 80).abs() > 9) { (((self.f_wnoise_616_0(((x_3_10574 as f64) * 0.5), 9) - 0.5) * 1.6) - 0.6) } else { 0.0 })))) {
                        q_6_10626 = self.f_cave_1117(x_3_10574, y_7348);;
                        fl_7360 = 9.0;;
                        z_7353 = 0.6;;
                        a_12_10616 = self.f_wnoise_616_1((((x_3_10574 as f64) * 0.42) + (((y_7348 - 30) as f64) * 0.05)), (6.0 + ((y_7348 as f64) * 0.05)));;
                        sn_7359 = 9.0;;
                        m_7351 = 17;;
                        v_7352 = (if (a_12_10616 > 0.66) { 0.95 } else { (if (a_12_10616 > 0.5) { 0.7 } else { (if (a_12_10616 > 0.34) { 0.5 } else { 0.24 }) }) });;
                        L1_7357 = (if (v_7352 > 0.6) { 0.5 } else { 0.18 });;
                        L2_7358 = (if (v_7352 > 0.6) { 0.8 } else { 0.4 });;
                        if ((y_7348 as f64) < (t_5_10604 + 1.4)) {
                            v_7352 = 0.95;;
                            L1_7357 = 0.8;;
                            L2_7358 = 0.95;;
                            sn_7359 = 0.4;;
                        } else {
                            if (((y_7348 as f64) > (36.6 - 2.0)) && (a_12_10616 < 0.5)) {
                                m_7351 = 5;;
                                v_7352 = 0.3;;
                            }
                        }
                        self.g_G_7134.r().br_.r().seti(i_7349, 0);;
                        if (q_6_10626 < 1.12) {
                            v_7352 = 0.95;;
                            L1_7357 = 0.4;;
                            L2_7358 = 0.8;;
                            m_7351 = 17;;
                            sn_7359 = 9.0;;
                        }
                        if (q_6_10626 < 1.02) {
                            m_7351 = 18;;
                            if ((y_7348 as f64) > (36.6 - 1.2)) {
                                q_6_10626 = m::min(q_6_10626, 0.6);;
                            }
                            v_7352 = (if (q_6_10626 > 0.86) { 0.95 } else { (if (q_6_10626 > 0.7) { 0.72 } else { (if (q_6_10626 > 0.52) { 0.5 } else { (if (q_6_10626 > 0.34) { 0.3 } else { 0.1 }) }) }) });;
                            L1_7357 = 0.12;;
                            L2_7358 = 0.4;;
                            let _ = (self.g_G_7134.r().cv_.get()).push([(i_7349 as f64), self.f_clamp_2_2(q_6_10626, 0.2, 1)]);
                            sn_7359 = 9.0;;
                        }
                    }
                    if ((((y_7348 as f64) >= (36.6 - 0.6)) && (((x_3_10574 - 80).abs() as f64) < 7.6)) && (y_7348 < 38)) {
                        fl_7360 = m::min(fl_7360, (0.03 + (0.05 * ((x_3_10574 - 81).abs() as f64))));;
                    }
                    q_7_10627 = (if (((fl_7360 < 0.5) && (y_7348 > 37)) && !bk_7372) { self.f_low_1113(x_3_10574, y_7348) } else { <R<S25>>::u() });;
                    if (q_7_10627.clone().some() && (q_7_10627.f_.get() > fl_7360)) {
                        fl_7360 = q_7_10627.f_.get();;
                        m_7351 = 6;;
                        a_13_10617 = (((-q_7_10627.a_.get()) * 0.7) - q_7_10627.c_.get());;
                        v_7352 = (if (a_13_10617 > 0.5) { 0.9 } else { (if (a_13_10617 > (-0.1)) { 0.6 } else { (if (a_13_10617 > (-0.7)) { 0.35 } else { 0.15 }) }) });;
                        L1_7357 = (if (a_13_10617 > 0.0) { 0.6 } else { 0.2 });;
                        L2_7358 = (if (a_13_10617 > 0.0) { 0.85 } else { 0.25 });;
                        sn_7359 = (if (a_13_10617 > 0.1) { 0.45 } else { 0.9 });;
                    }
                    q_8_10628 = self.f_stone_1111(x_3_10574, y_7348);;
                    if q_8_10628.clone().some() {
                        b_5_10596 = q_8_10628.b_.get();;
                        m_7351 = 6;;
                        a_14_10618 = (q_8_10628.d_.get() / b_5_10596.r_.get());;
                        t_6_10605 = (q_8_10628.t_.get() - q_8_10628.u_.get());;
                        kx_7374 = (b_5_10596.k_.get() + ((q_8_10628.u_.get() - q_8_10628.t_.get()) * 0.3));
                        tl_7375 = (if (q_8_10628.t_.get() < 3.0) { 1.0 } else { (((q_8_10628.t_.get() * 0.28) * self.f_clamp_2_1((1.0 - ((q_8_10628.d_.get() / b_5_10596.r_.get()) * 0.7)), 0.3, 1.4)) + 0.6) });
                        if (t_6_10605 < tl_7375) {
                            v_7352 = (if (t_6_10605 < 1.0) { 0.9 } else { 0.75 });;
                            L1_7357 = 0.62;;
                            L2_7358 = 0.95;;
                        } else {
                            if (q_8_10628.d_.get() < kx_7374) {
                                v_7352 = 0.5;;
                                L1_7357 = 0.4;;
                                L2_7358 = 0.45;;
                            } else {
                                v_7352 = (if (q_8_10628.u_.get() < 1.2) { 0.15 } else { 0.3 });;
                                L1_7357 = 0.24;;
                                L2_7358 = 0.24;;
                            }
                        }
                        fl_7360 = (0.34 + (((q_8_10628.u_.get() / m::max(1.0, q_8_10628.t_.get())) * b_5_10596.H_.get()) * (q_8_10628.t_.get() / self.f_pl_1110_0(&b_5_10596.o_.get(), 0))));;
                        sn_7359 = (if (t_6_10605 < 1.4) { 0.42 } else { (if (t_6_10605 < 2.6) { 0.68 } else { (if (v_7352 > 0.7) { 0.8 } else { 9.0 }) }) });;
                        z_7353 = (0.62 - (((y_7348 - 26) as f64) * 0.016));;
                        self.g_G_7134.r().sl_.r().set(i_7349, (if (t_6_10605 < 1.4) { 0.3 } else { 9.0 }));;
                        self.g_G_7134.r().stn_.r().set(i_7349, q_8_10628.n_.get());;
                    }
                    if ((((x_3_10574 > 6) && (x_3_10574 < 50)) && (y_7348 > 40)) && (y_7348 < 53)) {
                        a_15_10619 = self.f_deck_1118(x_3_10574);;
                        b_6_10597 = self.f_vault_1119(x_3_10574);;
                        d_5_10632 = ((50.6 - ((if (x_3_10574 > 40) { 0 } else { 0 }) as f64)) - (if (x_3_10574 < 21) { (((21 - x_3_10574) as f64) * 0.22) } else { 0.0 }));;
                        if ((((y_7348 as f64) >= a_15_10619) && ((y_7348 as f64) < b_6_10597)) && ((y_7348 as f64) < d_5_10632)) {
                            m_7351 = 10;;
                            v_7352 = (if ((y_7348 as f64) < (a_15_10619 + 1.2)) { 0.95 } else { (if ((y_7348 as f64) > (m::min(b_6_10597, d_5_10632) - 1.3)) { 0.25 } else { (if ((y_7348 as f64) < (a_15_10619 + 3.4)) { 0.7 } else { 0.5 }) }) });;
                            if (m::abs(((((y_7348 as f64) - a_15_10619) - 3.8) - (m::sin(((x_3_10574 as f64) * 0.3)) * 0.8))) < 0.5) {
                                v_7352 = 0.3;;
                            }
                            L1_7357 = (if ((y_7348 as f64) < (a_15_10619 + 1.2)) { 0.5 } else { (if (x_3_10574 < 16) { 0.4 } else { 0.14 }) });;
                            L2_7358 = (if ((y_7348 as f64) < (a_15_10619 + 1.2)) { 0.95 } else { 0.45 });;
                            sn_7359 = 9.0;;
                            fl_7360 = 9.0;;
                            z_7353 = 0.4;;
                            self.g_G_7134.r().pd_.r().seti(i_7349, 9);;
                            if ((x_3_10574 > 22) && (x_3_10574 < 39)) {
                                let _ = (self.g_G_7134.r().gap_.get()).push([(i_7349 as f64), ((m::abs(((x_3_10574 as f64) - 30.5)) / 8.6) + ((self.f_wnoise_616_0(((y_7348 as f64) * 0.8), 3) - 0.5) * 0.35)), ((if ((y_7348 as f64) > 48.6) { 2 } else { (if ((y_7348 as f64) > (46.4 + (self.f_wnoise_616_0(((x_3_10574 as f64) * 0.5), 31) * 1.8))) { 1 } else { 0 }) }) as f64)]);
                            }
                        } else {
                            if (((b_6_10597 < 99.0) && ((y_7348 as f64) >= b_6_10597)) && ((y_7348 as f64) < 49.4)) {
                                m_7351 = 13;;
                                let _ = (self.g_G_7134.r().gap_.get()).push([(i_7349 as f64), (m::abs(((x_3_10574 as f64) - 30.5)) / 9.6), ((if ((y_7348 as f64) > (47.4 + (self.f_wnoise_616_0(((x_3_10574 as f64) * 0.4), 5) * 1.4))) { 2 } else { 1 }) as f64)]);
                                v_7352 = (0.2 + (((y_7348 as f64) - b_6_10597) * 0.12));;
                                L1_7357 = 0.1;;
                                L2_7358 = 0.25;;
                                sn_7359 = 9.0;;
                                z_7353 = 0.4;;
                                fl_7360 = 9.0;;
                            }
                        }
                    }
                    if ((bk_7372 && (m_7351 != 10)) && (m_7351 != 13)) {
                        self.g_G_7134.r().br_.r().seti(i_7349, 1);;
                    }
                }
                v_7352 = (v_7352 + ((self.f_bayer_32(x_3_10574, y_7348) - 0.5) * (if (m_7351 == 4) { 0.05 } else { 0.02 })));;
                self.g_G_7134.r().m_.r().seti(i_7349, m_7351);;
                { let t30 = (self.g_G_7134.r().sh_.get()); let t31 = i_7349; let t32 = self.f_clamp_2_3(i64f(m::floor((v_7352 * 5.0))), 0, 4); t30.seti(t31, t32); };
                self.g_G_7134.r().z_.r().set(i_7349, (if (m_7351 != 0) { z_7353 } else { 1.0 }));;
                self.g_G_7134.r().sn_.r().set(i_7349, sn_7359);;
                self.g_G_7134.r().fl_.r().set(i_7349, fl_7360);;
                self.g_G_7134.r().L_.r().at(0).set(i_7349, (if ((m_7351 == 18) || (m_7351 == 13)) { 0.75 } else { (if (m_7351 == 10) { (0.55 + (0.45 * v_7352)) } else { 0.92 }) }));;
                { let t33 = (self.g_G_7134.r().L_.r().get(1)); let t34 = i_7349; let t35 = self.f_clamp_2_0(L1_7357, 0, 1); t33.set(t34, t35); };
                { let t36 = (self.g_G_7134.r().L_.r().get(2)); let t37 = i_7349; let t38 = self.f_clamp_2_0(L2_7358, 0, 1); t36.set(t37, t38); };
                if ((m_7351 == 18) || (m_7351 == 13)) {
                    self.g_G_7134.r().dry_.r().seti(i_7349, 1);;
                }
                if (fl_7360 < 1.15) {
                    let _ = self.g_G_7134.r().rv_.r().push((i_7349 as f64));
                }
                x_3_10574 = x_3_10574 + 1;
            }
            y_7348 = y_7348 + 1;
        }
        let _ = rank_7368.clone().sort(|b0_: [f64; 2], b1_: [f64; 2]| -> f64 { let mut a_7376: [f64; 2] = b0_; let mut b_7377: [f64; 2] = b1_;         return (a_7376[0] - b_7377[0]);
 });
        rank_7368.clone().for_each(|b0_: [f64; 2], b1_: i64| { let mut q_7378: [f64; 2] = b0_; let mut n_7379: i64 = b1_;         if (self.g_G_7134.r().sn_.r().getf(q_7378[1]) == 5.0) {
            self.g_G_7134.r().sn_.r().setf(q_7378[1], (m::pow((((n_7379 + 1) as f64) / (rank_7368.len() as f64)), 1.5) * 0.99));;
        }
 });
        i_3_10582 = 0;;
        'l8: while (i_3_10582 < 8192) {
            x_4_10575 = ((i_3_10582 % 128) as f64);;
            y_2_10580 = (i32f(((i_3_10582 as f64) / 128.0)) | i32i(0));;
            m_3_10584 = self.g_G_7134.r().m_.r().geti(i_3_10582);;
            sn_3_10590 = self.g_G_7134.r().sn_.r().get(i_3_10582);;
            if ((((self.g_G_7134.r().sl_.r().get(i_3_10582) == 9.0) && (sn_3_10590 < 1.2)) && (m_3_10584 > 3)) && (m_3_10584 != 17)) {
                self.g_G_7134.r().sl_.r().set(i_3_10582, ((0.1 + (sn_3_10590 * 0.75)) + (if (m_3_10584 == 6) { 0.2 } else { 0.0 })));;
            }
            { let t39 = (self.g_G_7134.r().ha_.get()); let t40 = i_3_10582; let t41 = (if ((m_3_10584 > 2) && (sn_3_10590 < 1.1)) { ((0.12 + (m::max(0.0, (sn_3_10590 - 0.5)) * 0.4)) + (if ((m_3_10584 == 6) || (m_3_10584 == 3)) { (0.3 + (0.6 * self.f_hsh_615_0(((((i32f(x_4_10575) >> (1 & 31)) as f64) * 7.1) + (((i32i(y_2_10580) >> (1 & 31)) as f64) * 13.3))))) } else { ((0.95 * self.f_wfbm_617((x_4_10575 * 0.17), ((y_2_10580 as f64) * 0.5))) + (0.35 * self.f_hsh_615_0(((((i32f(x_4_10575) >> (1 & 31)) as f64) * 7.1) + (((i32i(y_2_10580) >> (1 & 31)) as f64) * 13.3))))) })) } else { 9.0 }); t39.set(t40, t41); };
            self.g_G_7134.r().wl_.r().at(0).set(i_3_10582, 0.9);;
            if (y_2_10580 >= 26) {
                a_16_10620 = (m::abs(((x_4_10575 - 84.0) + (((y_2_10580 - 40) as f64) * 0.3))) / (7.0 + (((y_2_10580 - 30) as f64) * 0.7)));;
                self.g_G_7134.r().wl_.r().at(1).set(i_3_10582, m::min(1.0, (0.1 + (0.85 * m::exp(((-a_16_10620) * a_16_10620))))));;
                a_17_10621 = (m::abs(((x_4_10575 - 83.0) + (((y_2_10580 - 40) as f64) * 0.12))) / (3.0 + (((y_2_10580 - 30) as f64) * 0.3)));;
                self.g_G_7134.r().wl_.r().at(2).set(i_3_10582, m::min(1.0, (0.36 + (0.55 * m::exp(((-a_17_10621) * a_17_10621))))));;
            }
            i_3_10582 = i_3_10582 + 1;
        }
        self.f_flow_1125();
    }

    fn f_setup_1135(&self, s_7432: &R<S6>, sc_7433: Sym, n_7434: i64) {
        let mut i_7435: i64 = 0;
        s_7432.first_.set(true);;
        s_7432.wt_.set(R::new(S14 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }));;
        self.g_WX_7127.clone().for_each(|b0_: Sym, b1_: i64| { let mut w_7436: Sym = b0_;         s_7432.wt_.r().ds(w_7436, 1e-12);;
 });
        s_7432.wt_.r().ds(sc_7433, 1.0);;
        s_7432.hw_.set(Ta::<f64>::new(3.0));;
        s_7432.hw_.r().seti(n_7434, 1);;
        s_7432.bow_.set(f64::NAN);;
        s_7432.bi_.set(1e-9);;
        s_7432.g_.set(<NMap<f64>>::of());;
        self.g_UPS_7169.clone().for_each(|b0_: Sym, b1_: i64| { let mut q_7437: Sym = b0_;         s_7432.g_.r().set((q_7437.0 as f64), ({ let t0 = self.g_NUM_7130.dg(sc_7433).dg(q_7437); if tr(t0) { t0 } else { 0.0 } } + 1e-9));;
 });
        s_7432.sc_.set(sc_7433);;
        s_7432.hr_.set((n_7434 as f64));;
        s_7432.ka_.set(99.001);;
        s_7432.kh_.set(99.001);;
        s_7432.gt_.set(0.3);;
        s_7432.wp_.set(1e-9);;
        s_7432.dd_.set(1e-9);;
        s_7432.sunx_.set(38.001);;
        s_7432.br_.set(1e-9);;
        s_7432.brt_.set(1e-9);;
        s_7432.surf_.set(1e-9);;
        s_7432.sura_.set(1e-9);;
        s_7432.sury_.set(1e-9);;
        s_7432.wt2_.set(1e-9);;
        s_7432.ph_.set(Ta::<f64>::new(64.0));;
        i_7435 = 0;
        'l1: while (i_7435 < 64) {
            { let t1 = s_7432.ph_.get(); let t2 = i_7435; let t3 = ((self.f_hsh_615_0(((i_7435 as f64) * 7.7)) * 200.0) + 1e-7); t1.set(t2, t3); };
            i_7435 = i_7435 + 1;
        }
    }

    fn f_turned_1138(&self, s_7438: &R<S6>, sc_7439: Sym) {
        if ((((sc_7439 == Sym(133)) || (sc_7439 == Sym(138))) && ((s_7438.sc_.get() == Sym(132)) || (s_7438.sc_.get() == Sym(139)))) && (s_7438.ka_.get() > 6.0)) {
            s_7438.bow_.set(0.0);;
        } else {
            if ((sc_7439 != Sym(133)) && (sc_7439 != Sym(138))) {
                s_7438.bow_.set(f64::NAN);;
            }
        }
        s_7438.sc_.set(sc_7439);;
        s_7438.ka_.set(1e-9);;
    }

    fn f_ease__1133_0(&self, w_7421: &R<S14>, L_7422: &Arr<Sym>, n_7423: Sym, dt_7424: f64, T_7425: i64) {
        let mut z_7426: i64 = 0;
        let mut t_7427: f64 = f64::NAN;
        let mut i_7428: f64 = f64::NAN;
        if (w_7421.dg(n_7423) >= 1.0) {
            return;
        }
        t_7427 = m::min(1.0, (w_7421.dg(n_7423) + (dt_7424 / (T_7425 as f64))));
        i_7428 = ((1.0 - t_7427) / (1.0 - w_7421.dg(n_7423)));
        z_7426 = 0;;
        'l1: while (z_7426 < L_7422.len()) {
            { let t0 = L_7422.get(z_7426); let t1 = w_7421.dg(t0); let t2 = (t1 * i_7428); w_7421.ds(t0, t2);  };
            z_7426 = z_7426 + 1;
        }
        w_7421.ds(n_7423, t_7427);;
    }

    fn f_ease__1133_1(&self, w_7421: &Ta<f64>, L_7422: [f64; 3], n_7423: i64, dt_7424: f64, T_7425: i64) {
        let mut z_7426: i64 = 0;
        let mut t_7427: f64 = f64::NAN;
        let mut i_7428: f64 = f64::NAN;
        if (w_7421.get(n_7423) >= 1.0) {
            return;
        }
        t_7427 = m::min(1.0, (w_7421.get(n_7423) + (dt_7424 / (T_7425 as f64))));
        i_7428 = ((1.0 - t_7427) / (1.0 - w_7421.get(n_7423)));
        z_7426 = 0;;
        'l1: while (z_7426 < 3) {
            { let t0 = vg(&L_7422, z_7426); let t1 = w_7421.getf(t0); let t2 = (t1 * i_7428); w_7421.setf(t0, t2);  };
            z_7426 = z_7426 + 1;
        }
        w_7421.set(n_7423, t_7427);;
    }

    fn f_sums_1139(&self, s_7440: &R<S6>) {
        let mut i_7441: i64 = 0;
        let mut j_7442: i64 = 0;
        let mut v_7443: f64 = f64::NAN;
        i_7441 = 0;;
        'l1: while (i_7441 < self.g_KEYS_7131.len()) {
            v_7443 = 1e-12;;
            j_7442 = 0;;
            'l2: while (j_7442 < 12) {
                v_7443 = (v_7443 + (self.g_NV_7170.at(j_7442).get(i_7441) * s_7440.wt_.r().dg(self.g_WX_7127.get(j_7442))));;
                j_7442 = j_7442 + 1;
            }
            self.g_P_7163.ds(self.g_KEYS_7131.get(i_7441), v_7443);;
            i_7441 = i_7441 + 1;
        }
    }

    fn f_ground_1140(&self, s_7444: &R<S6>, sc_7445: Sym, dt_7446: f64) {
        let mut i_7447: i64 = 0;
        let mut q_7448: Sym = Sym(0);
        let mut v_7449: f64 = f64::NAN;
        let mut t_7450: f64 = f64::NAN;
        i_7447 = 0;;
        'l1: while (i_7447 < self.g_UPS_7169.len()) {
            q_7448 = self.g_UPS_7169.get(i_7447);;
            v_7449 = s_7444.g_.r().get((q_7448.0 as f64));;
            t_7450 = { let t0 = self.g_NUM_7130.dg(sc_7445).dg(q_7448); if tr(t0) { t0 } else { 0.0 } };;
            if ((s_7444.ka_.get() > ((if (q_7448 == Sym(140)) { 2 } else { 4 }) as f64)) || ((v_7449 > t_7450) && (s_7444.ka_.get() > 2.0))) {
                v_7449 = (if (v_7449 < t_7450) { m::min(t_7450, (v_7449 + (dt_7446 / self.g_UP_7167.dg(q_7448)))) } else { m::max(t_7450, (v_7449 - (dt_7446 / self.g_UP_7167.dg(q_7448)))) });;
            }
            { let t1 = s_7444.g_.get(); let t2 = q_7448; let t3 = { let t4 = q_7448; let t5 = v_7449; self.g_P_7163.ds(t4, t5); t5 }; t1.set((t2.0 as f64), t3); };
            i_7447 = i_7447 + 1;
        }
    }

    fn f_sm__1109_0(&self, N_7296: &Ta<f32>, x_7297: f64, y_7298: f64) -> f64 {
        let mut xi_7299: i64 = 0;
        let mut yi_7300: i64 = 0;
        let mut u_7301: f64 = f64::NAN;
        let mut v_7302: f64 = f64::NAN;
        let mut a_7303: i64 = 0;
        let mut b_7304: i64 = 0;
        let mut z_7305: i64 = 0;
        xi_7299 = i64f(m::floor(x_7297));
        yi_7300 = i64f(m::floor(y_7298));
        u_7301 = (x_7297 - (xi_7299 as f64));
        v_7302 = (y_7298 - (yi_7300 as f64));
        a_7303 = i32i(i32i((i32i(yi_7300) & i32i(63))) << (8 & 31));
        b_7304 = i32i(i32i((i32i((yi_7300 + 1)) & i32i(63))) << (8 & 31));
        z_7305 = (i32i((xi_7299 + 1)) & i32i(255));
        xi_7299 = (i32i(xi_7299) & i32i(255));;
        return ((((N_7296.get((a_7303 + xi_7299)) * (1.0 - u_7301)) + (N_7296.get((a_7303 + z_7305)) * u_7301)) * (1.0 - v_7302)) + (((N_7296.get((b_7304 + xi_7299)) * (1.0 - u_7301)) + (N_7296.get((b_7304 + z_7305)) * u_7301)) * v_7302));
    }

    fn f_shadeAt_1170(&self, x_7624: i64, y_7625: i64, off_7626: f64) -> f64 {
        return self.f_clamp_2_0(((self.f_sm__1109_0(&self.g_G_7134.r().nb_.get(), ((((x_7624 as f64) * 0.45) - ((y_7625 as f64) * 0.35)) - off_7626), (((y_7625 as f64) * 0.4) + 9.0)) - 0.46) * 9.0), 0, 1);
    }

    fn f_hues_1141(&self, s_7451: &R<S6>) {
        let mut i_7452: i64 = 0;
        let mut j_7453: i64 = 0;
        let mut q_7454: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_7455: Arr<f64> = <Arr<f64>>::u();
        let mut b_7456: [f64; 3] = <[f64; 3]>::u();
        let mut t_7457: f64 = f64::NAN;
        let mut z_7458: i64 = 0;
        let mut m_7459: Arr<f64> = <Arr<f64>>::u();
        let mut j_2_10715: i64 = 0;
        let mut t_3_10720: i64 = 0;
        self.g_CUR_7165.set(Arr::<Arr<f64>>::of(vec![]));;
        j_7453 = 0;;
        'l1: while (j_7453 < 8) {
            let _ = self.g_CUR_7165.r().push(Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]));
            j_7453 = j_7453 + 1;
        }
        self.g_SK_7164.set(Arr::<Arr<Arr<f64>>>::of(vec![<Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u()]));;
        i_7452 = 0;;
        'l2: while (i_7452 < 3) {
            'c2: {
                if (s_7451.hw_.r().get(i_7452) < 0.001) {
                    break 'c2;
                }
                q_7454 = { let t0 = self.g_SK_7164.get(); let t1 = i_7452; let t2 = Arr::<Arr<f64>>::of(vec![]); t0.set(t1, t2.clone()); t2 };;
                j_2_10715 = 0;;
                'l3: while (j_2_10715 < 8) {
                    a_7455 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);;
                    let _ = q_7454.push(a_7455.clone());
                    z_7458 = 0;;
                    'l4: while (z_7458 < 12) {
                        t_7457 = s_7451.wt_.r().dg(self.g_WX_7127.get(z_7458));;
                        if (t_7457 > 0.001) {
                            b_7456 = (self.g_LT_7132.dg(self.g_WX_7127.get(z_7458))).at(i_7452).get(j_2_10715);;
                            {  let t3 = a_7455.get(0); let t4 = (t3 + (b_7456[0] * t_7457)); a_7455.set(0, t4);  };
                            {  let t5 = a_7455.get(1); let t6 = (t5 + (b_7456[1] * t_7457)); a_7455.set(1, t6);  };
                            {  let t7 = a_7455.get(2); let t8 = (t7 + (b_7456[2] * t_7457)); a_7455.set(2, t8);  };
                        }
                        z_7458 = z_7458 + 1;
                    }
                    m_7459 = self.g_CUR_7165.r().get(j_2_10715);;
                    t_3_10720 = 0;;
                    'l5: while (t_3_10720 < 3) {
                        { let t9 = t_3_10720; let t10 = m_7459.get(t9); let t11 = (t10 + (a_7455.get(t_3_10720) * s_7451.hw_.r().get(i_7452))); m_7459.set(t9, t11);  };
                        t_3_10720 = t_3_10720 + 1;
                    }
                    j_2_10715 = j_2_10715 + 1;
                }
            }
            i_7452 = i_7452 + 1;
        }
    }

    fn f_state_1142(&self, k_7460: &R<S9>, s_7461: &R<S6>, o_7462: &R<S0>) -> Sym {
        let mut sc_7463: Sym = Sym(0);
        let mut n_7464: i64 = 0;
        let mut dt_7465: f64 = f64::NAN;
        let mut v_7466: f64 = f64::NAN;
        let mut i_7467: i64 = 0;
        let mut v_2_10723: f64 = f64::NAN;
        let mut v_3_10724: f64 = f64::NAN;
        sc_7463 = (if (o_7462.page_.get().some() && (self.g_NUM_7130.dg(o_7462.page_.get())).some()) { o_7462.page_.get() } else { (if (o_7462.wx_.get() == Sym(134)) { Sym(134) } else { (if (o_7462.wx_.get() == Sym(132)) { Sym(132) } else { (if (o_7462.wx_.get() == Sym(131)) { Sym(131) } else { (if (o_7462.wx_.get() == Sym(130)) { Sym(130) } else { (if (o_7462.wind_.get() > 22.0) { Sym(135) } else { Sym(133) }) }) }) }) }) });
        n_7464 = (if (o_7462.tod_.get() == Sym(136)) { 2 } else { (if (o_7462.tod_.get() == Sym(137)) { 1 } else { 0 }) });
        dt_7465 = k_7460.dt_.get();
        v_7466 = 1e-9;
        if !s_7461.wt_.get().some() {
            self.f_setup_1135(&s_7461, sc_7463, n_7464);
        }
        if (s_7461.sc_.get() != sc_7463) {
            self.f_turned_1138(&s_7461, sc_7463);
        }
        if (s_7461.hr_.get() != (n_7464 as f64)) {
            s_7461.hr_.set((n_7464 as f64));;
            s_7461.kh_.set(1e-9);;
        }
        {  let t0 = s_7461.ka_.get(); let t1 = (t0 + dt_7465); s_7461.ka_.set(t1);  };
        {  let t2 = s_7461.kh_.get(); let t3 = (t2 + dt_7465); s_7461.kh_.set(t3);  };
        self.f_ease__1133_0(&s_7461.wt_.get(), &self.g_WX_7127, sc_7463, dt_7465, 10);
        self.f_ease__1133_1(&s_7461.hw_.get(), self.g_HRS_7168, n_7464, dt_7465, 12);
        self.g_HWT_7166.set(s_7461.hw_.get());;
        self.f_sums_1139(&s_7461);
        self.f_ground_1140(&s_7461, sc_7463, dt_7465);
        v_2_10723 = ((self.f_shadeAt_1170(84, 52, (s_7461.dd_.get() * 0.5)) * 0.6) + (self.f_shadeAt_1170(70, 56, (s_7461.dd_.get() * 0.5)) * 0.4));;
        if s_7461.first_.get() {
            s_7461.cl_.set((v_2_10723 + 1e-9));;
        }
        {  let t4 = s_7461.cl_.get(); let t5 = (t4 + ((v_2_10723 - s_7461.cl_.get()) * m::min(1.0, (dt_7465 / 2.0)))); s_7461.cl_.set(t5);  };
        self.g_P_7163.d[28].set((s_7461.cl_.get() * s_7461.wt_.r().d[0].get()));;
        {  let t6 = self.g_P_7163.d[0].get(); let t7 = (t6 - (0.24 * self.g_P_7163.d[28].get())); self.g_P_7163.d[0].set(t7);  };
        {  let t8 = self.g_P_7163.d[1].get(); let t9 = (t8 - (0.35 * self.g_P_7163.d[28].get())); self.g_P_7163.d[1].set(t9);  };
        {  let t10 = s_7461.gt_.get(); let t11 = (t10 + (dt_7465 / (6.5 - (2.0 * m::min(1.0, self.g_P_7163.d[5].get()))))); s_7461.gt_.set(t11);  };
        if ((s_7461.wp_.get() * 1.15) > 256.0) {
            {  let t12 = s_7461.wp_.get(); let t13 = (t12 - (256.0 / 1.15)); s_7461.wp_.set(t13);  };
        }
        v_3_10724 = (((dt_7465 * m::max(5.0, (((8.0 + (30.0 * self.g_P_7163.d[0].get())) - (9.0 * m::max(self.f_clamp_2_0(((self.g_P_7163.d[20].get() - 0.4) * 1.7), 0, 1), (self.g_P_7163.d[22].get() * 0.7)))) + (14.0 * s_7461.sura_.get())))) * (1.0 - (0.6 * self.g_P_7163.d[26].get()))) * (1.0 - (0.3 * self.g_P_7163.d[28].get())));;
        i_7467 = 0;
        'l1: while (i_7467 < 64) {
            { let t14 = s_7461.ph_.get(); let t15 = i_7467; let t16 = t14.get(t15); let t17 = (t16 + ((v_3_10724 * 0.55) * self.g_G_7134.r().sp_.r().get((if ((i_7467 >= 16) && (i_7467 < 56)) { (i32i(i_7467) & i32i(62)) } else { (if (i_7467 < 16) { (i32i(i_7467) & i32i(62)) } else { i_7467 }) })))); t14.set(t15, t17);  };
            if (s_7461.ph_.r().get(i_7467) > 256.0) {
                { let t18 = s_7461.ph_.get(); let t19 = i_7467; let t20 = t18.get(t19); let t21 = (t20 - 256.0); t18.set(t19, t21);  };
            }
            i_7467 = i_7467 + 1;
        }
        {  let t22 = s_7461.wt2_.get(); let t23 = (t22 + (dt_7465 * 9.0)); s_7461.wt2_.set(t23);  };
        {  let t24 = s_7461.wp_.get(); let t25 = (t24 + (v_3_10724 * 0.85)); s_7461.wp_.set(t25);  };
        {  let t26 = s_7461.dd_.get(); let t27 = (t26 + (dt_7465 * (1.2 + (8.0 * self.g_P_7163.d[5].get())))); s_7461.dd_.set(t27);  };
        s_7461.sunx_.set((38.0 + (10.0 * m::sin(((k_7460.t_.get() * 0.17) + 1.2)))));;
        self.f_hues_1141(&s_7461);
        self.g_P_7163.d[31].set((1.0 - s_7461.hw_.r().get(0)));;
        {  let t28 = m::max(self.f_clamp_2_0(((self.g_P_7163.d[20].get() - 0.4) * 1.7), 0, 1), (self.g_P_7163.d[22].get() * 0.7)); self.g_P_7163.d[30].set(t28); };
        return sc_7463;
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_events_1211(&self, k_8001: &R<S9>, s_8002: &R<S6>) {
        let mut e_8003: R<S15> = <R<S15>>::u();
        let mut L_8004: Arr<Sym> = <Arr<Sym>>::u();
        let mut dt_8005: f64 = f64::NAN;
        e_8003 = { let t0 = s_8002.e_.get(); if t0.some() { t0 } else { {  let t1 = R::new(S15 { n_: Cell::new(Sym(1)), t_: Cell::new(1e-9), w_: Cell::new(2.501), i_: Cell::new(0.0), sc_: Cell::new(Sym(0)) }); s_8002.e_.set(t1.clone()); t1 } } };
        L_8004 = self.g_EVS_7245.dg(s_8002.sc_.get());
        dt_8005 = k_8001.dt_.get();
        if (e_8003.sc_.get() != s_8002.sc_.get()) {
            e_8003.sc_.set(s_8002.sc_.get());;
            e_8003.i_.set(0.0);;
        }
        if e_8003.n_.get().some() {
            {  let t2 = e_8003.t_.get(); let t3 = (t2 + dt_8005); e_8003.t_.set(t3);  };
            if (e_8003.t_.get() > self.g_LEN_7246.dg(e_8003.n_.get())) {
                e_8003.n_.set(Sym(1));;
                e_8003.w_.set(4.001);;
            }
        } else {
            {  let t4 = e_8003.w_.get(); let t5 = (t4 - dt_8005); e_8003.w_.set(t5);  };
            if (e_8003.w_.get() < 0.0) {
                if ((s_8002.br_.get() > 0.9) && (s_8002.brt_.get() > 16.0)) {
                    e_8003.n_.set(Sym(141));;
                } else {
                    e_8003.n_.set(L_8004.getf((e_8003.i_.get() % (L_8004.len() as f64))));;
                    {  let t6 = e_8003.i_.get(); let n_ = t6 + 1.0; e_8003.i_.set(n_);  };
                    if ((e_8003.n_.get() == Sym(142)) && (s_8002.br_.get() > 0.1)) {
                        e_8003.n_.set(Sym(143));;
                    }
                }
                e_8003.t_.set(1e-9);;
            }
        }
        s_8002.sura_.set(1e-9);;
        s_8002.sury_.set(0.0);;
        if ((e_8003.n_.get() == Sym(143)) && (e_8003.t_.get() > 1.05)) {
            s_8002.surf_.set((((e_8003.t_.get() - 1.05) * (11.0 + (5.0 * self.g_P_7163.d[0].get()))) - 1.0));;
            {  let t7 = (self.f_smooth01_150_2(e_8003.t_.get(), 1.05, 1.5) * (1.0 - self.f_smooth01_150_2(e_8003.t_.get(), 8.5, 10.8))); s_8002.sura_.set(t7); };
            {  let t8 = (37.0 + (27.0 * self.f_clamp_2_0(((e_8003.t_.get() - 1.05) / 6.0), 0, 1))); s_8002.sury_.set(t8); };
        }
        if (e_8003.n_.get() == Sym(142)) {
            {  let t9 = self.f_smooth01_150_2(e_8003.t_.get(), 0.6, 1.2); s_8002.br_.set(t9); };
            s_8002.brt_.set(1e-9);;
        } else {
            if (e_8003.n_.get() == Sym(141)) {
                {  let t10 = (1.0 - self.f_smooth01_150_2(e_8003.t_.get(), 2.4, 5.5)); s_8002.br_.set(t10); };
            } else {
                if (s_8002.br_.get() > 0.5) {
                    {  let t11 = s_8002.brt_.get(); let t12 = (t11 + dt_8005); s_8002.brt_.set(t12);  };
                }
            }
        }
    }

    fn f_skyline_1158(&self) -> Arr<f64> {
        let mut o_7545: Arr<f64> = <Arr<f64>>::u();
        let mut x_7546: i64 = 0;
        let mut y_7547: i64 = 0;
        o_7545 = Arr::<f64>::of(vec![]);
        x_7546 = 0;;
        'l1: while (x_7546 < 128) {
            y_7547 = 4;;
            'l2: while ((y_7547 < 40) && !(self.g_G_7134.r().m_.r().geti(((y_7547 * 128) + x_7546)) != 0)) {
                y_7547 = y_7547 + 1;
            }
            let _ = o_7545.push(((y_7547 + 1) as f64));
            x_7546 = x_7546 + 1;
        }
        return o_7545.clone();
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

    fn f_make_595(&self, c_3777: &R<S35>) -> R<S16> {
        let mut f_3778: R<S16> = <R<S16>>::u();
        f_3778 = R::new(S16 { m_: JC::new(<R<S36>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t8 = c_3777.levels_.get(); if tr(t8) { t8 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: JC::new(c_3777.ground_.get()), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t11 = c_3777.storm_.get(); if tr(t11) { t11 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t10 = c_3777.free_.get(); if t10.some() { t10 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t9 = c_3777.designs_.get(); if t9.some() { t9 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t6 = c_3777.light_.get(); if tr(t6) { t6 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t7 = c_3777.from_.get(); if tr(t7) { t7 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(144)) { 1.0 } else { (if (c_3777.size_.get() == Sym(145)) { 0.66 } else { (if (c_3777.size_.get() == Sym(146)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_9407: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_9407 = (K_3783 - 1);;
        'l2: while (i_2_9407 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_9407) * ((i_2_9407 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_9407);;
            o_3795.set(i_2_9407, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_9407 = i_2_9407 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(147) } };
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
        let mut j_2_9391: i64 = 0;
        let mut f_2_9392: f64 = f64::NAN;
        let mut g_2_9393: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_9392 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_9393 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9391 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_9392)) + (l_g_NZ_3703.get((a_3745 + j_2_9391)) * f_2_9392)) * (1.0 - g_2_9393)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_9392)) + (l_g_NZ_3703.get((b_3746 + j_2_9391)) * f_2_9392)) * g_2_9393));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S16>) {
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
        let mut m_3824: R<S36> = <R<S36>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_9410: i64 = 0;
        let mut y_3_9411: i64 = 0;
        let mut y_4_9412: i64 = 0;
        let mut y_5_9413: i64 = 0;
        let mut y_6_9414: i64 = 0;
        let mut x_3_9416: i64 = 0;
        let mut x_4_9417: i64 = 0;
        let mut x_5_9418: i64 = 0;
        let mut d_3_9420: f64 = f64::NAN;
        let mut c_3_9422: i64 = 0;
        let mut c_4_9423: i64 = 0;
        let mut c_5_9424: i64 = 0;
        let mut b_3_9426: f64 = f64::NAN;
        let mut a_3_9428: f64 = f64::NAN;
        let mut a_4_9429: f64 = f64::NAN;
        let mut i_3_9431: i64 = 0;
        let mut i_4_9432: i64 = 0;
        let mut i_5_9433: i64 = 0;
        let mut p_3_9435: i64 = 0;
        let mut p_4_9436: f64 = f64::NAN;
        let mut j_3_9438: i64 = 0;
        let mut j_4_9439: i64 = 0;
        let mut q_3_9441: i64 = 0;
        let mut q_4_9442: f64 = f64::NAN;
        let mut g_3_9444: i64 = 0;
        let mut g_4_9445: f64 = f64::NAN;
        let mut g_5_9446: f64 = f64::NAN;
        let mut g_6_9447: f64 = f64::NAN;
        let mut g_7_9448: f64 = f64::NAN;
        let mut g_8_9449: f64 = f64::NAN;
        let mut e_3_9451: f64 = f64::NAN;
        let mut e_4_9452: R<S37> = <R<S37>>::u();
        let mut hi_3_9455: f64 = f64::NAN;
        let mut lo_3_9457: f64 = f64::NAN;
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
                g_3_9444 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_9444, (a_3813 / d_3816));;
                    H_3822.set(g_3_9444, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_9444, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_9451 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_9451 > 1.01) {
            i_3_9431 = 0;;
            'l5: while (i_3_9431 < A_3821.len()) {
                { let t0 = i_3_9431; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_9431) - 0.45) * e_3_9451)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_9431; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_9431) - 0.4) * e_3_9451)), 0, 1); U_3823.set(t2, t3); };
                i_3_9431 = i_3_9431 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S36 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S37>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_9416 = 0;;
        'l6: while (x_3_9416 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_9416; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_9416; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_9410 = 0;;
            'l7: while (y_2_9410 < h_3806) {
                if (A_3821.get(((((y_2_9410 + 1) * s_3807) + x_3_9416) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_9416) < 0) {
                        m_3824.ty_.r().seti(x_3_9416, y_2_9410);;
                    }
                    m_3824.by_.r().seti(x_3_9416, y_2_9410);;
                }
                y_2_9410 = y_2_9410 + 1;
            }
            x_3_9416 = x_3_9416 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S37>>::of(vec![]));;
        i_4_9432 = 0;;
        'l8: while (i_4_9432 < 2) {
            c_3_9422 = 0;; y_3_9411 = 1;;
            'l9: while (y_3_9411 <= h_3806) {
                if (A_3821.get(((y_3_9411 * s_3807) + (if (i_4_9432 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_9422 = c_3_9422 + 1;
                }
                y_3_9411 = y_3_9411 + 1;
            }
            q_3_9441 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_9432; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_9422 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_9422 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_9452 = R::new(S37 { p_: JC::new(Ta::<i32>::new(((q_3_9441 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_9441 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_9441 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_9441 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_9452.clone());
            d_3_9420 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_9432 * 40) as f64));;
            x_4_9417 = 0;;
            'l10: while (x_4_9417 < q_3_9441) {
                u_3802 = (((x_4_9417 as f64) + 0.5) / (q_3_9441 as f64));;
                j_3_9438 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_9417 as f64) * 1.35)))));;
                if (i_4_9432 != 0) {
                    j_3_9438 = ((w_3805 - 1) - j_3_9438);;
                }
                g_4_9445 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_9428 = self.f_cl_590_1((m::pow(g_4_9445, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_9417 as f64) * 0.17) / sx_3803) + d_3_9420), 3.0) * 2.0) + self.f_nz_591(((((x_4_9417 as f64) * 0.45) / sx_3803) + d_3_9420), 9.0))))), 0.05, 1);;
                a_4_9429 = (1.0 - ((1.0 - a_3_9428) * m::min(1.0, ((x_4_9417 as f64) / 3.0))));;
                b_3_9426 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_9417 as f64) * 0.09) / sx_3803) + d_3_9420), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_9412 = (h_3806 - 1);;
                'l11: while (y_4_9412 >= 0) {
                    if (A_3821.get(((((y_4_9412 + 1) * s_3807) + j_3_9438) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_9412 as f64);;
                        }
                        lo_3826 = (y_4_9412 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_9412 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_9412 = y_4_9412 - 1;
                }
                if ((x_4_9417 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_9417 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_9452.m_.r().set(x_4_9417, (0.85 * m::min(1.0, (((x_4_9417 + 1) as f64) / 4.0))));;
                y_5_9413 = 0;;
                'l12: while (y_5_9413 < h_3806) {
                    'c12: {
                        g_5_9446 = (b_3_9426 + ((((y_5_9413 as f64) + 0.5) - b_3_9426) / (if ((y_5_9413 as f64) < b_3_9426) { a_4_9429 } else { (0.2 + (0.8 * a_4_9429)) })));;
                        p_3_9435 = i64f(m::floor(g_5_9446));;
                        if (((p_3_9435 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_9435 > (-5))) {
                            p_3_9435 = 0;;
                        }
                        c_4_9423 = ((y_5_9413 * q_3_9441) + x_4_9417);;
                        if ((p_3_9435 < 0) || (p_3_9435 >= h_3806)) {
                            e_4_9452.k_.r().seti(c_4_9423, 0);;
                            break 'c12;
                        }
                        e_4_9452.p_.r().seti(c_4_9423, ((p_3_9435 * w_3805) + j_3_9438));;
                        g_6_9447 = ((0.5 + (self.f_nz_591((((((x_4_9417 as f64) * 0.1) / sx_3803) + ((y_5_9413 as f64) * 0.05)) + d_3_9420), ((((y_5_9413 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_9417 as f64) * 0.31) / sx_3803) + d_3_9420), ((((y_5_9413 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_9452.k_.get(); let t15 = c_4_9423; let t16 = self.f_cl_590_0((((g_6_9447 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_9435 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_9452.k_.get(); let t18 = c_4_9423; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_9417 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_9448 = self.f_cl_590_0((((p_3_9435 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_9452.v_.get(); let t22 = c_4_9423; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_9448)) + (0.4 * self.f_nz_591(((((x_4_9417 as f64) * 0.13) / sx_3803) + d_3_9420), ((((y_5_9413 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_9432 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_9413 = y_5_9413 + 1;
                }
                x_4_9417 = x_4_9417 + 1;
            }
            i_4_9432 = i_4_9432 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_9433 = 0;;
        'l13: while (i_5_9433 < 2) {
            if !tr(m_3824.L_.r().get(i_5_9433)) {
                y_6_9414 = 0;;
                'l14: while (y_6_9414 < h_3806) {
                    'c14: {
                        x_5_9418 = 0;;
                        'l15: while ((x_5_9418 < w_3805) && (A_3821.get((((y_6_9414 + 1) * s_3807) + (if (i_5_9433 != 0) { (w_3805 - x_5_9418) } else { (x_5_9418 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_9414 * w_3805) + (if (i_5_9433 != 0) { ((w_3805 - 1) - x_5_9418) } else { x_5_9418 })), 1);;
                            x_5_9418 = x_5_9418 + 1;
                        }
                        if (x_5_9418 >= w_3805) {
                            break 'c14;
                        }
                        j_4_9439 = 0;;
                        'l16: while ((j_4_9439 < 26) && ((x_5_9418 + j_4_9439) < w_3805)) {
                            c_5_9424 = (if (i_5_9433 != 0) { (((w_3805 - 1) - x_5_9418) - j_4_9439) } else { (x_5_9418 + j_4_9439) });;
                            g_8_9449 = ((0.45 + (self.f_nz_591(((((c_5_9424 as f64) * 0.09) / sx_3803) + ((i_5_9433 * 40) as f64)), ((((y_6_9414 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_9424 as f64) * 0.3) / sx_3803), ((((y_6_9414 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_9414 * w_3805) + c_5_9424); let t26 = m::max(m_3824.F_.r().get(((y_6_9414 * w_3805) + c_5_9424)), (1.0 - self.f_cl_590_0((((j_4_9439 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_9449, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_9414 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_9424 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_9414 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_9439 = j_4_9439 + 1;
                        }
                    }
                    y_6_9414 = y_6_9414 + 1;
                }
            }
            i_5_9433 = i_5_9433 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_9436 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_9442 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_9436) + (((v3_3801 - 0.5) * q_4_9442) * 0.4)));;
        lo_3_9457 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_9455 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_9457 = { let a_ = f_3796.rest_.get(); hi_3_9455 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_9457, hi_3_9455))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S16>, w_3831: f64, t_3832: f64) -> R<S16> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S36> = <R<S36>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_9458: f64 = f64::NAN;
        let mut p_2_9459: i64 = 0;
        let mut p_3_9460: f64 = f64::NAN;
        let mut p_4_9461: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_9462: i64 = 0;
        let mut a_3_9463: f64 = f64::NAN;
        let mut u_2_9464: f64 = f64::NAN;
        let mut u_3_9465: f64 = f64::NAN;
        let mut u_4_9466: f64 = f64::NAN;
        let mut i_3_9468: i64 = 0;
        let mut k_3_9470: f64 = f64::NAN;
        let mut k_4_9471: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_9458 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_9458 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_9458) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_9458);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_9458);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_9458 < 0.004)) {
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
        if ((w_2_9458 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_9458 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_9462 = 0;;
            'l1: while (a_2_9462 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_9462 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_9459 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_9459 > 0) && ((p_2_9459 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_9459) - m_3838.ty_.r().geti(p_2_9459)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_9462 = a_2_9462 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_9460 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_9460) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_9460) as f64)) + (((m_3838.by_.r().getif(p_3_9460) - m_3838.ty_.r().getif(p_3_9460)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_9463 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_9461 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_9461 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_9468 = 0;;
            'l2: while (i_3_9468 < p_4_9461.len()) {
                'c2: {
                    u_2_9464 = (f_3830.ub_.get() - p_4_9461.at(i_3_9468)[0]);;
                    if (u_2_9464 < 0.0) {
                        break 'c2;
                    }
                    u_3_9465 = ((if (u_2_9464 < 0.07) { (u_2_9464 / 0.07) } else { m::exp(((-(u_2_9464 - 0.07)) * 4.2)) }) * p_4_9461.at(i_3_9468)[1]);;
                    if (u_3_9465 >= a_3_9463) {
                        a_3_9463 = u_3_9465;;
                        {  let t16 = ((if (((i_3_9468 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_9468) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_9468 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_9468 = i_3_9468 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_9466 = ((f_3830.ub_.get() - p_4_9461.at(1)[0]) - 0.03);;
                k_3_9470 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_9466 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_9466 < k_3_9470) { 1.0 } else { m::exp(((-(u_4_9466 - k_3_9470)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_9471 = (self.f_cl_590_0(((w_2_9458 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_9463 < 0.02) { 1e-9 } else { (a_3_9463 * k_4_9471) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_9471)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__1159(&self, k_7548: &R<S9>, s_7549: &R<S6>) {
        if !s_7549.sf_.get().some() {
            {  let t0 = { let t1 = self.g_SFC_7190.ground_.get(); if t1.some() { t1 } else { self.f_skyline_1158() } }; self.g_SFC_7190.ground_.set(t0); };
            {  let t2 = self.f_make_595(&self.g_SFC_7190); s_7549.sf_.set(t2); };
            s_7549.mo_.set((if (s_7549.wt_.r().d[1].get() > 0.5) { 1e-9 } else { 1.0 }));;
        }
        let _ = self.f_step_599(&s_7549.sf_.get(), s_7549.wt_.r().d[1].get(), k_7548.t_.get());
        {  let t3 = self.f_clamp_2_0((s_7549.mo_.get() + ((if tr(s_7549.sf_.r().on_.get()) { (-k_7548.dt_.get()) } else { k_7548.dt_.get() }) / 9.0)), 0, 1); s_7549.mo_.set(t3); };
    }

    fn f_skyRows_1146(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_7486: i64 = 0;
        let mut x_7487: i64 = 0;
        let mut i_7488: i64 = 0;
        let mut f_7489: f64 = f64::NAN;
        let mut A_7490: Arr<f64> = <Arr<f64>>::u();
        let mut B_7491: Arr<f64> = <Arr<f64>>::u();
        let mut r_7492: f64 = f64::NAN;
        let mut g_7493: f64 = f64::NAN;
        let mut b_7494: f64 = f64::NAN;
        i_7488 = 0;
        y_7486 = 0;;
        'l1: while (y_7486 < 28) {
            f_7489 = (m::min(2.0, (((i64f(m::floor((((y_7486.min(23) as f64) / 24.0) * 10.0))) as f64) / 9.0) * 2.0)) + 1e-9);;
            if (f_7489 < 1.0) {
                A_7490 = self.g_CUR_7165.r().get(0);;
                B_7491 = self.g_CUR_7165.r().get(1);;
            } else {
                A_7490 = self.g_CUR_7165.r().get(1);;
                B_7491 = self.g_CUR_7165.r().get(2);;
                f_7489 = (f_7489 - 1.0);;
            }
            r_7492 = (A_7490.get(0) + ((B_7491.get(0) - A_7490.get(0)) * f_7489));;
            g_7493 = (A_7490.get(1) + ((B_7491.get(1) - A_7490.get(1)) * f_7489));;
            b_7494 = (A_7490.get(2) + ((B_7491.get(2) - A_7490.get(2)) * f_7489));;
            x_7487 = 0;;
            'l2: while (x_7487 < 128) {
                l_g_fb_5.set(i_7488, r_7492);;
                l_g_fb_5.set((i_7488 + 1), g_7493);;
                l_g_fb_5.set((i_7488 + 2), b_7494);;
                x_7487 = x_7487 + 1; i_7488 = (i_7488 + 3);;
            }
            y_7486 = y_7486 + 1;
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
        let mut x_2_8253: i64 = 0;
        let mut y_2_8254: i64 = 0;
        let mut c_2_8255: Arr<f64> = <Arr<f64>>::u();
        x_2_8253 = x_367;;
        y_2_8254 = y_368;;
        if (((((x_2_8253 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8253 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8254 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8254 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8255 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8254 * 128) + x_2_8253) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8255.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8255.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8255.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8255.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8255.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8255.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_starry_1147(&self, sa_7495: f64) {
        let mut i_7496: i64 = 0;
        let mut x_7497: i64 = 0;
        let mut y_7498: i64 = 0;
        i_7496 = 0;;
        'l1: while (i_7496 < 44) {
            x_7497 = i64f(m::floor((self.f_hsh_615_0((((i_7496 as f64) * 3.3) + 2.0)) * 128.0)));;
            y_7498 = i64f(m::floor((self.f_hsh_615_0((((i_7496 as f64) * 8.1) + 4.0)) * 17.0)));;
            self.f_px_20_0(x_7497, y_7498, &(if ((i_7496 % 5) != 0) { Arr::of(vec![208.0, 224.0, 255.0]) } else { Arr::of(vec![255.0, 232.0, 208.0]) }), ((sa_7495 * (0.4 + (0.5 * self.f_hsh_615_0(((i_7496 as f64) * 1.9))))) * (if (x_7497 < 62) { 0.6 } else { 1.0 })));
            i_7496 = i_7496 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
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

    fn f_puff_659(&self, cx_4311: i64, cy_4312: f64, r_4313: i64, col_4314: &Arr<f64>, a_4315: f64) {
        let mut x_4316: i64 = 0;
        let mut y_4317: i64 = 0;
        let mut d_4318: f64 = f64::NAN;
        let mut x0_4319: i64 = 0;
        let mut x1_4320: i64 = 0;
        let mut y1_4321: f64 = f64::NAN;
        let mut q_4322: f64 = f64::NAN;
        let mut col_2_9677: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9677 = self.f_C_1(&col_4314);;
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
                    self.f_bl3_618_0((((y_4317 * 128) + x_4316) * 3), &col_2_9677, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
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

    fn f_heaven_1148(&self, k_7499: &R<S9>, s_7500: &R<S6>) {
        let mut a_7501: f64 = f64::NAN;
        let mut w_7502: Ta<f64> = <Ta<f64>>::u();
        let mut open_7503: f64 = f64::NAN;
        let mut sa_7504: f64 = f64::NAN;
        let mut sy_7505: f64 = f64::NAN;
        let mut my_7506: f64 = f64::NAN;
        let mut su_7507: f64 = f64::NAN;
        let mut a_3_10741: f64 = f64::NAN;
        w_7502 = s_7500.hw_.get();
        self.f_skyRows_1146();
        open_7503 = (s_7500.mo_.get() * self.f_clamp_2_0(((((1.0 - (self.g_P_7163.d[9].get() * 1.3)) - self.g_P_7163.d[10].get()) - self.g_P_7163.d[12].get()) - self.g_P_7163.d[11].get()), 0, 1));
        sa_7504 = (open_7503 * self.f_smooth01_150_3(w_7502.get(2), 0.5, 1));
        if (sa_7504 > 0.02) {
            self.f_starry_1147(sa_7504);
        }
        sy_7505 = (((-14.0 * w_7502.get(0)) + (20.0 * w_7502.get(1))) + (40.0 * w_7502.get(2)));
        my_7506 = (8.0 + (24.0 * (1.0 - self.f_smooth01_150_4(w_7502.get(2), 0, 0.9))));
        su_7507 = (self.g_P_7163.d[6].get() * s_7500.mo_.get());
        if (w_7502.get(1) > 0.02) {
            self.f_puff_659(67, 22.0, 38, &self.g_SK_7164.r().at(1).get(4), ((0.6 * w_7502.get(1)) * (0.15 + (0.85 * su_7507))));
            if (su_7507 > 0.4) {
                a_7501 = (m::min(1.0, (w_7502.get(1) * 12.0)) * self.f_smooth01_150_2(su_7507, 0.4, 0.8));;
                self.f_puff_659(67, sy_7505, 12, &Arr::of(vec![255.0, 244.0, 200.0]), (0.7 * a_7501));
                self.f_disc_27(67, i64f(m::round(sy_7505)), 4, &Arr::of(vec![255.0, 248.0, 220.0]), a_7501);
            }
        }
        if ((w_7502.get(2) > 0.02) && (su_7507 > 0.4)) {
            a_3_10741 = (self.f_smooth01_150_2(su_7507, 0.4, 0.8) * self.f_smooth01_150_2(w_7502.get(2), 0.1, 0.5));;
            self.f_puff_659(75, my_7506, 14, &self.g_SK_7164.r().at(2).get(4), (0.45 * a_3_10741));
            self.f_disc_27(75, i64f(m::round(my_7506)), 3, &Arr::of(vec![244.0, 246.0, 234.0]), a_3_10741);
            self.f_px_20_0((75 - 1), (i64f(m::round(my_7506)) - 1), &Arr::of(vec![208.0, 214.0, 220.0]), a_3_10741);
            self.f_px_20_0((75 + 1), (i64f(m::round(my_7506)) + 1), &Arr::of(vec![216.0, 220.0, 228.0]), a_3_10741);
        }
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_8244: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_8245: Arr<f64> = <Arr<f64>>::u();
        a_2_8244 = self.f_C_1(&a_324);;
        b_2_8245 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_8244.get(0) + ((b_2_8245.get(0) - a_2_8244.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_8244.get(1) + ((b_2_8245.get(1) - a_2_8244.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_8244.get(2) + ((b_2_8245.get(2) - a_2_8244.get(2)) * t_326)))) as f64)]);
    }

    fn f_tones_1157(&self, n_7540: i64, a_7541: f64, b_7542: f64) -> Arr<Arr<f64>> {
        let mut o_7543: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7544: i64 = 0;
        o_7543 = Arr::<Arr<f64>>::of(vec![]);
        i_7544 = 0;
        'l1: while (i_7544 < n_7540) {
            let _ = o_7543.clone().push(self.f_mix_4(&self.g_CUR_7165.r().get(6), &self.g_CUR_7165.r().get(7), (a_7541 + (((b_7542 - a_7541) * (i_7544 as f64)) / ((n_7540 - 1) as f64)))));
            i_7544 = i_7544 + 1;
        }
        return o_7543.clone();
    }

    fn f_m1_619(&self, v_4060: f64, n_4061: i64) -> f64 {
        let mut v_2_9581: f64 = f64::NAN;
        v_2_9581 = (v_4060 % (n_4061 as f64));;
        return (if (v_2_9581 < 0.0) { (v_2_9581 + (n_4061 as f64)) } else { v_2_9581 });
    }

    fn f_show_1156(&self, S_7526: &R<S39>, X_7527: f64, Y_7528: i64, cs_7529: &Arr<Arr<f64>>, w_7530: f64, F_7531: &R<S38>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7532: i64 = 0;
        let mut y_7533: i64 = 0;
        let mut q_7534: f64 = f64::NAN;
        let mut i_7535: i64 = 0;
        let mut a_7536: f64 = f64::NAN;
        let mut c_7537: Arr<f64> = <Arr<f64>>::u();
        let mut d_7538: f64 = f64::NAN;
        let mut th_7539: f64 = f64::NAN;
        let mut X_2_10745: i64 = 0;
        let mut Y_2_10746: i64 = 0;
        th_7539 = ((1.0 - w_7530) * 11.0);
        if (w_7530 < 0.01) {
            return;
        }
        X_2_10745 = i64f(m::round(X_7527));;
        Y_2_10746 = Y_7528;;
        y_7533 = 0;;
        'l1: while ((y_7533 as f64) < S_7526.h_.get()) {
            x_7532 = 0;;
            'l2: while ((x_7532 as f64) < S_7526.w_.get()) {
                'c2: {
                    q_7534 = (((y_7533 as f64) * S_7526.w_.get()) + (x_7532 as f64));;
                    if ((((S_7526.a_.r().getif(q_7534) < 0) || ((X_2_10745 + x_7532) < 0)) || ((X_2_10745 + x_7532) >= 128)) || ((Y_2_10746 + y_7533) < 0)) {
                        break 'c2;
                    }
                    a_7536 = self.f_clamp_2_0((S_7526.e_.r().getf(q_7534) - th_7539), 0, 1);;
                    if (a_7536 <= 0.0) {
                        break 'c2;
                    }
                    c_7537 = cs_7529.get(S_7526.a_.r().getif(q_7534));;
                    i_7535 = (((((Y_2_10746 + y_7533) * 128) + X_2_10745) + x_7532) * 3);;
                    d_7538 = 0.0;;
                    if (F_7531.clone().some() && (F_7531.a_.get() > 0.01)) {
                        d_7538 = ((F_7531.a_.get() * m::exp(((-(((((x_7532 as f64) - F_7531.x_.get()) * ((x_7532 as f64) - F_7531.x_.get())) + ((((y_7533 as f64) - F_7531.y_.get()) * ((y_7533 as f64) - F_7531.y_.get())) * 1.8)))) / 120.0))) * (0.5 + (0.12 * (S_7526.a_.r().getif(q_7534) as f64))));;
                    }
                    { let t0 = i_7535; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c_7537.get(0) + ((255.0 - c_7537.get(0)) * d_7538)) - (l_g_fb_5.geti(i_7535) as f64)) * a_7536)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_7535 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c_7537.get(1) + ((246.0 - c_7537.get(1)) * d_7538)) - (l_g_fb_5.geti((i_7535 + 1)) as f64)) * a_7536)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_7535 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c_7537.get(2) + ((255.0 - c_7537.get(2)) * d_7538)) - (l_g_fb_5.geti((i_7535 + 2)) as f64)) * a_7536)); l_g_fb_5.set(t6, t8);  };
                }
                x_7532 = x_7532 + 1;
            }
            y_7533 = y_7533 + 1;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S16>, hw_3877: &Ta<f64>, sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_9488: f64 = f64::NAN;
        let mut u_4_9490: f64 = f64::NAN;
        let mut n_2_9492: i64 = 0;
        let mut n_3_9493: i64 = 0;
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
                n_2_9492 = 0;;
                'l3: while (n_2_9492 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_9492), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_9492) * hw_3877.get(0)) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_9492) * hw_3877.get(1))) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_9492) * hw_3877.get(2))));;
                    n_2_9492 = n_2_9492 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_9488 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_9488)) + (self.f_lum_601(&b_3886) * u_2_9488)));;
                    n_3_9493 = 0;;
                    'l4: while (n_3_9493 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_9493) * (1.0 - u_2_9488)) + (b_3886.get(n_3_9493) * u_2_9488)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_9493); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_9493))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_9493 = n_3_9493 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_9490 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_9490)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_9490)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877.get(2))) - c_3880.get(23)) * u_4_9490)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S16>, hw_3843: &Ta<f64>) {
        let mut m_3844: R<S36> = <R<S36>>::u();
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
        let mut q_2_9475: f64 = f64::NAN;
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
                    q_2_9475 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_9475) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_9475 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_9475 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_9475 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_9475) * a_3862) + (H_3849.getf((q_2_9475 + 1.0)) * b_3863)) + (H_3849.getf((q_2_9475 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_9475 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_9475) * a_3862) + (U_3850.getf((q_2_9475 + 1.0)) * b_3863)) + (U_3850.getf((q_2_9475 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_9475 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_cl_590_5(&self, v_3736: i64, a_3737: i64, b_3738: i64) -> i64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_gnd_603_0(&self, f_3889: &R<S16>, x_3890: i64) -> f64 {
        return f_3889.ground_.get().get(self.f_cl_590_5(x_3890, 0, (f_3889.ground_.r().len() - 1)));
    }

    fn f_rain_604(&self, f_3891: &R<S16>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S36> = <R<S36>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S16>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S16>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S36> = <R<S36>>::u();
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
        let mut lean_2_9511: f64 = f64::NAN;
        let mut run_2_9512: i64 = 0;
        let mut x_3_9514: i64 = 0;
        let mut k_3_9516: i64 = 0;
        let mut k_4_9517: f64 = f64::NAN;
        let mut k_5_9518: i64 = 0;
        let mut k_6_9519: i64 = 0;
        let mut k_7_9520: i64 = 0;
        let mut y0_3_9522: f64 = f64::NAN;
        let mut g_3_9524: f64 = f64::NAN;
        let mut n_3_9526: f64 = f64::NAN;
        let mut y_3_9529: f64 = f64::NAN;
        let mut y_4_9530: i64 = 0;
        let mut v_3_9532: f64 = f64::NAN;
        let mut v_4_9533: f64 = f64::NAN;
        let mut xx_2_9534: f64 = f64::NAN;
        let mut d_2_9535: i64 = 0;
        let mut i_3_9537: i64 = 0;
        let mut bn_3_9539: i64 = 0;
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
        x_3_9514 = best_3939;;
        k_3_9516 = (x_3_9514 - X_3915);;
        y0_3_9522 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_9516) as f64));;
        g_3_9524 = self.f_gnd_603_0(&f_3914, x_3_9514);;
        f_3914.bx_.set((x_3_9514 as f64));;
        f_3914.by_.set(y0_3_9522);;
        n_3_9526 = (g_3_9524 - y0_3_9522);;
        lean_2_9511 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_9532 = 0.0;;
        run_2_9512 = 0;;
        xx_3941 = (x_3_9514 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_9529 = (y0_3_9522 - 3.0);;
        'l3: while (y_3_9529 < g_3_9524) {
            if ({ let o_ = run_2_9512; run_2_9512 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_9514 as f64))) > (3.0 + (n_3_9526 * 0.2))) { (if (xx_3941 > (x_3_9514 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_9517 = self.f_R_607(sd_3920, &r_3931);;
                v_3_9532 = (((d_3928 as f64) * (if (k_4_9517 < 0.3) { 0.2 } else { (if (k_4_9517 < 0.65) { 0.5 } else { (if (k_4_9517 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_9511);;
                run_2_9512 = (if ((v_3_9532 * v_3_9532) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_9532), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_9518 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_9529, (if (y_3_9529 < y0_3_9522) { (0.35 + (0.2 * ((y_3_9529 - y0_3_9522) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_9518 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_9518 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_9518) {
                    self.f_put_606(bn_3932, y_3_9529, (if (y_3_9529 < y0_3_9522) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_9518 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_9529, v_3_9532]);
            y_3_9529 = y_3_9529 + 1.0;
        }
        bn_3_9539 = (if (n_3_9526 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_9537 = 0;;
        'l5: while (i_3_9537 < bn_3_9539) {
            'c5: {
                k_6_9519 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_9537 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_9539 as f64))) * n_3_9526))));;
                if (k_6_9519 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_9519)[0];;
                by_3934 = S_3937.at(k_6_9519)[1];;
                d_2_9535 = (if ((i_3_9537 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_9535 = (-d_2_9535);;
                }
                len_3935 = m::min(((g_3_9524 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_9526)))) as f64));;
                v_4_9533 = ((d_2_9535 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_9534 = (bx_3933 + (d_2_9535 as f64));;
                y_4_9530 = 1;;
                'l6: while ((y_4_9530 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_9534)), (by_3934 + (y_4_9530 as f64)), (0.72 - ((0.5 * (y_4_9530 as f64)) / len_3935)), &f_3914);
                    k_7_9520 = i64f(m::round(xx_2_9534));;
                    xx_2_9534 = (xx_2_9534 + (v_4_9533 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_9534)) - k_7_9520)).abs() > 1) && ((y_4_9530 as f64) < len_3935)) {
                        self.f_put_606((k_7_9520 + d_2_9535), (by_3934 + (y_4_9530 as f64)), (0.66 - ((0.5 * (y_4_9530 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_9530 = y_4_9530 + 1;
                }
            }
            i_3_9537 = i_3_9537 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S16>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_8228: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_8228 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_8228; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_8228) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_8228 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_8228 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_8228 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_8228 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S16>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: &Ta<f64>, mask_3954: &Arr<f64>) {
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
        let mut q_2_9547: f64 = f64::NAN;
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
                    q_2_9547 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_9547)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_9547)), (hb_3965 + ((246.0 - hb_3965) * q_2_9547)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S16>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: &Ta<f64>, sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S36> = <R<S36>>::u();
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
        let mut E_4005: R<S37> = <R<S37>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_9549: f64 = f64::NAN;
        let mut R_2_9550: f64 = f64::NAN;
        let mut x_3_9553: f64 = f64::NAN;
        let mut x_4_9554: f64 = f64::NAN;
        let mut v_3_9556: f64 = f64::NAN;
        let mut v_4_9557: f64 = f64::NAN;
        let mut v_5_9558: f64 = f64::NAN;
        let mut v_6_9559: f64 = f64::NAN;
        let mut v_7_9560: f64 = f64::NAN;
        let mut v_8_9561: f64 = f64::NAN;
        let mut y_3_9563: f64 = f64::NAN;
        let mut y_4_9564: f64 = f64::NAN;
        let mut E_2_9566: R<S37> = <R<S37>>::u();
        let mut q_2_9567: f64 = f64::NAN;
        let mut p_3_9569: f64 = f64::NAN;
        let mut j_3_9572: f64 = f64::NAN;
        let mut i_3_9576: f64 = f64::NAN;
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
            R_2_9550 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_9556 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_9550);;
                if (v_3_9556 > 0.0) {
                    v_3_9556 = (v_3_9556 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_9556) * v_3_9556)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_9563 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_9563 < h_3985) && ((y_3_9563 + Y_3987) < f_3974.y1_.get())) && ((y_3_9563 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_9563 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_9553 = xa_4000;;
            'l4: while (x_3_9553 < xb_4001) {
                'c4: {
                    e_2_9549 = 0.0;;
                    if ((x_3_9553 < 0.0) || (x_3_9553 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_9553 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_9553 < 0.0) { (((y_3_9563 * L_4006) - 1.0) - x_3_9553) } else { (((y_3_9563 * M_4007) + x_3_9553) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_9549 = E_4005.m_.r().getf((if (x_3_9553 < 0.0) { (-1.0 - x_3_9553) } else { (x_3_9553 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_9563 * w_3984) + x_3_9553);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_9553 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_9553));;
                            } else {
                                if (x_3_9553 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_9553 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_9563 + Y_3987) * bw_3976) + x_3_9553) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_9557 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_9549 != 0.0) {
                        v_4_9557 = (v_4_9557 + ((E_4005.v_.r().getf(q_3997) - v_4_9557) * e_2_9549));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_9553 + 50.0)) * m_3982.gy_.r().getf(y_3_9563));;
                        v_4_9557 = (v_4_9557 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_9557))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_9558 = ((((i64f(m::floor(((v_4_9557 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_9558 > 7.99) && (F_4002 == 0.0)) {
                            v_5_9558 = 7.99;;
                        }
                        k_3996 = (v_5_9558 - ((i32f(v_5_9558) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_9558) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_9557) | i32i(0));;
                        v_4_9557 = (v_4_9557 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_9557 } else { (if (v_4_9557 > 0.68) { ((v_4_9557 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_9559 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_9559 = (v_6_9559 + ((hz_4010.get(0) - v_6_9559) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_9559 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_9560 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_9560 = (v_7_9560 + ((hz_4010.get(1) - v_7_9560) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_9560 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_9561 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_9561 = (v_8_9561 + ((hz_4010.get(2) - v_8_9561) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_9561 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_9553 = x_3_9553 + 1.0;
            }
            y_3_9563 = y_3_9563 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_9564 = f_3974.y0_.get();;
            'l5: while (y_4_9564 < Y_3987) {
                x_4_9554 = f_3974.x0_.get();;
                'l6: while (x_4_9554 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_9569 = (x_4_9554 - (X_3986 as f64));;
                        if ((p_3_9569 < (-L_4006)) || (p_3_9569 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_9569 < 0.0) || (p_3_9569 >= w_3984)) {
                            E_2_9566 = m_3982.en_.r().get((if (p_3_9569 < 0.0) { 0 } else { 1 }));;
                            q_2_9567 = (if (p_3_9569 < 0.0) { (-1.0 - p_3_9569) } else { (p_3_9569 - w_3984) });;
                            if ((E_2_9566.k_.r().getf(q_2_9567) * m_3982.a_.r().get(E_2_9566.p_.r().getif(q_2_9567))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_9569) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_9572 = (((y_4_9564 * bw_3976) + x_4_9554) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_9572 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_9576 = (((Y_3987 * bw_3976) + x_4_9554) * 3.0);;
                        buf_3975.setif(j_3_9572, buf_3975.getif(i_3_9576));;
                        buf_3975.setif((j_3_9572 + 1.0), buf_3975.getif((i_3_9576 + 1.0)));;
                        buf_3975.setif((j_3_9572 + 2.0), buf_3975.getif((i_3_9576 + 2.0)));;
                    }
                    x_4_9554 = x_4_9554 + 1.0;
                }
                y_4_9564 = y_4_9564 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, &hw_3978, &mask_3981);
        }
    }

    fn f_overcast__1160(&self, k_7550: &R<S9>, s_7551: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_7552: R<S14> = <R<S14>>::u();
        let mut x_7553: i64 = 0;
        let mut y_7554: i64 = 0;
        let mut i_7555: i64 = 0;
        let mut v_7556: f64 = f64::NAN;
        let mut a_7557: f64 = f64::NAN;
        let mut f_7558: f64 = f64::NAN;
        let mut cov_7559: f64 = f64::NAN;
        let mut d_7560: f64 = f64::NAN;
        let mut c0_7561: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7562: Arr<f64> = <Arr<f64>>::u();
        let mut q_7563: f64 = f64::NAN;
        let mut o1_7564: f64 = f64::NAN;
        let mut g_7565: f64 = f64::NAN;
        let mut f_2_10756: f64 = f64::NAN;
        w_7552 = s_7551.wt_.get();
        v_7556 = 1e-9;
        d_7560 = s_7551.dd_.get();
        c0_7561 = self.g_CUR_7165.r().get(6);
        c1_7562 = self.g_CUR_7165.r().get(7);
        g_7565 = 0.5;
        q_7563 = (((((23.0 * w_7552.d[2].get()) + (41.0 * w_7552.d[3].get())) + (9.0 * w_7552.d[4].get())) + (52.0 * w_7552.d[5].get())) + (30.0 * w_7552.d[6].get()));;
        o1_7564 = ((-d_7560) * 0.5);;
        y_7554 = 0;; i_7555 = 0;;
        'l1: while (y_7554 < 25) {
            x_7553 = 0;;
            'l2: while (x_7553 < 128) {
                if !((i32i(x_7553) & i32i(1)) != 0) {
                    v_7556 = self.f_sm__1109_0(&self.g_G_7134.r().st_.get(), ((x_7553 as f64) + o1_7564), ((((y_7554 as f64) * 0.8) + 30.0) + q_7563));;
                    g_7565 = (if ((v_7556 > (0.5 - (self.g_P_7163.d[9].get() * 0.1))) || (self.g_P_7163.d[9].get() > 0.5)) { self.f_sm__1109_0(&self.g_G_7134.r().st_.get(), (((x_7553 as f64) + o1_7564) + 30.0), ((((y_7554 as f64) * 0.8) + 32.0) + q_7563)) } else { 0.5 });;
                }
                a_7557 = (self.f_clamp_2_0((((v_7556 - 0.78) + (self.g_P_7163.d[9].get() * 0.55)) * 4.0), 0, 1) * (1.0 - ((y_7554 as f64) / 33.0)));;
                if (a_7557 > 0.0) {
                    f_7558 = self.f_clamp_2_0((((g_7565 - 0.3) * 2.6) + ((y_7554 as f64) * 0.012)), 0, 1);;
                    f_2_10756 = ((i64f(m::floor((f_7558 * 5.0))) as f64) / 5.0);;
                    cov_7559 = (a_7557 * 0.88);;
                    { let t0 = i_7555; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c0_7561.get(0) + ((c1_7562.get(0) - c0_7561.get(0)) * f_2_10756)) - (l_g_fb_5.geti(i_7555) as f64)) * cov_7559)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_7555 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c0_7561.get(1) + ((c1_7562.get(1) - c0_7561.get(1)) * f_2_10756)) - (l_g_fb_5.geti((i_7555 + 1)) as f64)) * cov_7559)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_7555 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c0_7561.get(2) + ((c1_7562.get(2) - c0_7561.get(2)) * f_2_10756)) - (l_g_fb_5.geti((i_7555 + 2)) as f64)) * cov_7559)); l_g_fb_5.set(t6, t8);  };
                }
                x_7553 = x_7553 + 1; i_7555 = (i_7555 + 3);;
            }
            y_7554 = y_7554 + 1;
        }
    }

    fn f_sm__1109_1(&self, N_7296: &Ta<f32>, x_7297: f64, y_7298: i64) -> f64 {
        let mut xi_7299: i64 = 0;
        let mut yi_7300: i64 = 0;
        let mut u_7301: f64 = f64::NAN;
        let mut v_7302: i64 = 0;
        let mut a_7303: i64 = 0;
        let mut b_7304: i64 = 0;
        let mut z_7305: i64 = 0;
        xi_7299 = i64f(m::floor(x_7297));
        yi_7300 = y_7298;
        u_7301 = (x_7297 - (xi_7299 as f64));
        v_7302 = (y_7298 - yi_7300);
        a_7303 = i32i(i32i((i32i(yi_7300) & i32i(63))) << (8 & 31));
        b_7304 = i32i(i32i((i32i((yi_7300 + 1)) & i32i(63))) << (8 & 31));
        z_7305 = (i32i((xi_7299 + 1)) & i32i(255));
        xi_7299 = (i32i(xi_7299) & i32i(255));;
        return ((((N_7296.get((a_7303 + xi_7299)) * (1.0 - u_7301)) + (N_7296.get((a_7303 + z_7305)) * u_7301)) * ((1 - v_7302) as f64)) + (((N_7296.get((b_7304 + xi_7299)) * (1.0 - u_7301)) + (N_7296.get((b_7304 + z_7305)) * u_7301)) * (v_7302 as f64)));
    }

    fn f_streamers_1161(&self, k_7566: &R<S9>, s_7567: &R<S6>) {
        let mut w_7568: R<S14> = <R<S14>>::u();
        let mut x_7569: i64 = 0;
        let mut y_7570: i64 = 0;
        let mut i_7571: i64 = 0;
        let mut v_7572: f64 = f64::NAN;
        let mut d_7573: f64 = f64::NAN;
        let mut c1_7574: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7575: Arr<f64> = <Arr<f64>>::u();
        w_7568 = s_7567.wt_.get();
        i_7571 = 0;
        d_7573 = s_7567.dd_.get();
        c1_7574 = self.g_CUR_7165.r().get(7);
        c2_7575 = self.f_mix_4(&self.g_CUR_7165.r().get(6), &c1_7574, 0.6);
        y_7570 = 0;;
        'l1: while (y_7570 < 14) {
            x_7569 = 0;;
            'l2: while (x_7569 < 128) {
                v_7572 = ((((self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), ((((x_7569 as f64) * 0.8) - (d_7573 * 0.55)) + ((y_7570 as f64) * 2.6)), ((y_7570 * 3) + 14)) - 0.55) - ((1.0 - w_7568.d[7].get()) * 0.3)) - (((y_7570 - 6).abs() as f64) * 0.012)) - ((self.g_HWT_7166.r().get(2) * 0.3) * m::exp((((-((((x_7569 - 75) * (x_7569 - 75)) + (((y_7570 - 8) * (y_7570 - 8)) * 2)))) as f64) / 50.0))));;
                if (v_7572 > 0.0) {
                    self.f_bl3_618_0(i_7571, &(if (v_7572 > 0.07) { c1_7574.clone() } else { c2_7575.clone() }), m::min(0.85, (v_7572 * 14.0)));
                }
                x_7569 = x_7569 + 1; i_7571 = (i_7571 + 3);;
            }
            y_7570 = y_7570 + 1;
        }
    }

    fn f_stormMass_1162(&self, k_7576: &R<S9>, s_7577: &R<S6>) {
        let mut x_7578: i64 = 0;
        let mut y_7579: i64 = 0;
        let mut v_7580: f64 = f64::NAN;
        let mut a_7581: f64 = f64::NAN;
        let mut f_7582: f64 = f64::NAN;
        let mut d_7583: f64 = f64::NAN;
        let mut q_7584: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        d_7583 = s_7577.dd_.get();
        q_7584 = self.f_tones_1157(6, 0.0, 1.0);
        x_7578 = 0;;
        'l1: while (x_7578 < 128) {
            f_7582 = (((((24.0 - (9.0 * self.f_smooth01_150_1(x_7578, 50, 74))) + (8.0 * self.f_smooth01_150_1(x_7578, 92, 124))) + ((self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), (((x_7578 as f64) * 2.3) - (d_7583 * 0.6)), 20) - 0.5) * 8.0)) + ((self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), (((x_7578 * 6) as f64) - (d_7583 * 0.8)), 40) - 0.5) * 3.4)) - ((1.0 - self.g_P_7163.d[10].get()) * 34.0));;
            y_7579 = 0;;
            'l2: while ((y_7579 as f64) < m::min(27.0, f_7582)) {
                v_7580 = self.f_clamp_2_0(((f_7582 - (y_7579 as f64)) / 1.8), 0, 1);;
                a_7581 = self.f_clamp_2_0((((0.62 + ((self.f_sm__1109_0(&self.g_G_7134.r().nb_.get(), ((((x_7578 as f64) * 1.5) - ((y_7579 as f64) * 1.7)) - (d_7583 * 0.7)), ((((y_7579 as f64) * 3.1) + 5.0) + ((x_7578 as f64) * 0.6))) - 0.5) * 2.8)) - ((f_7582 - (y_7579 as f64)) * 0.012)) + (if ((f_7582 - (y_7579 as f64)) < 2.0) { 0.2 } else { 0.0 })), 0, 1);;
                self.f_bl3_618_0((((y_7579 * 128) + x_7578) * 3), &q_7584.get(i64f(m::floor((a_7581 * 5.0)))), (v_7580 * 0.97));
                y_7579 = y_7579 + 1;
            }
            x_7578 = x_7578 + 1;
        }
    }

    fn f_lowCloud_1163(&self, k_7585: &R<S9>, s_7586: &R<S6>) {
        let mut x_7587: i64 = 0;
        let mut y_7588: i64 = 0;
        let mut v_7589: f64 = f64::NAN;
        let mut f_7590: f64 = f64::NAN;
        let mut d_7591: f64 = f64::NAN;
        let mut q_7592: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut g_7593: f64 = f64::NAN;
        d_7591 = s_7586.dd_.get();
        q_7592 = self.f_tones_1157(4, 0.15, 1.05);
        y_7588 = 0;;
        'l1: while (y_7588 < 26) {
            x_7587 = 0;;
            'l2: while (x_7587 < 128) {
                'c2: {
                    f_7590 = (((22.0 - (5.0 * self.f_smooth01_150_1(x_7587, 60, 78))) + (4.0 * self.f_smooth01_150_1(x_7587, 88, 112))) - ((1.0 - self.g_P_7163.d[11].get()) * 34.0));;
                    if (((f_7590 - (y_7588 as f64)) + 8.0) <= 0.0) {
                        break 'c2;
                    }
                    g_7593 = (self.f_sm__1109_0(&self.g_G_7134.r().nb_.get(), ((((x_7587 as f64) * 1.5) + ((y_7588 as f64) * 1.2)) - (d_7591 * 1.2)), ((((y_7588 as f64) * 2.4) - ((x_7587 as f64) * 0.5)) + 27.0)) - 0.5);;
                    v_7589 = ((f_7590 - (y_7588 as f64)) + (g_7593 * 13.0));;
                    if (v_7589 <= 0.0) {
                        break 'c2;
                    }
                    self.f_bl3_618_0((((y_7588 * 128) + x_7587) * 3), &q_7592.clone().get(self.f_clamp_2_3(i64f(m::floor((((0.42 + (g_7593 * 2.1)) + (if (v_7589 < 3.0) { 0.25 } else { 0.0 })) * 4.0))), 0, 3)), m::min(0.94, (v_7589 * 0.3)));
                }
                x_7587 = x_7587 + 1;
            }
            y_7588 = y_7588 + 1;
        }
    }

    fn f_clouds_1164(&self, k_7594: &R<S9>, s_7595: &R<S6>) {
        let mut w_7596: R<S14> = <R<S14>>::u();
        let mut d_7597: f64 = f64::NAN;
        let mut q_7598: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        w_7596 = s_7595.wt_.get();
        d_7597 = s_7595.dd_.get();
        if (w_7596.d[0].get() > 0.01) {
            q_7598 = self.f_tones_1157(5, 0.1, 1.0);;
            self.f_show_1156(&self.g_CU1_7186, (self.f_m1_619((62.0 + (d_7597 * 0.8)), 200) - 50.0), 3, &q_7598, self.f_smooth01_150_0(w_7596.d[0].get(), 0, 1), &<R<S38>>::u());
            self.f_show_1156(&self.g_CU2_7187, (self.f_m1_619((150.0 + (d_7597 * 0.8)), 200) - 50.0), 7, &q_7598, self.f_smooth01_150_0(w_7596.d[0].get(), 0, 1), &<R<S38>>::u());
        }
        if tr(s_7595.sf_.r().on_.get()) {
            self.f_draw_610(&s_7595.sf_.get(), &self.g_fb_5, 128.0, 64.0, &s_7595.hw_.get(), &Arr::<Arr<f64>>::of(vec![self.g_CUR_7165.r().get(0), self.g_CUR_7165.r().get(1), self.g_CUR_7165.r().get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (self.g_P_7163.d[9].get() > 0.02) {
            self.f_overcast__1160(&k_7594, &s_7595);
        }
        if (w_7596.d[7].get() > 0.01) {
            self.f_streamers_1161(&k_7594, &s_7595);
        }
        if (self.g_P_7163.d[10].get() > 0.02) {
            self.f_stormMass_1162(&k_7594, &s_7595);
        }
        if (self.g_P_7163.d[11].get() > 0.02) {
            self.f_lowCloud_1163(&k_7594, &s_7595);
        }
    }

    fn f_to_1169(&self, b_7621: [f64; 3], u_7622: f64, c_7614: &Arr<f64>) {
        let mut z_7623: i64 = 0;
        z_7623 = 0;
        'l1: while (z_7623 < 3) {
            { let t0 = z_7623; let t1 = c_7614.get(t0); let t2 = (t1 + ((vg(&b_7621, z_7623) - c_7614.get(z_7623)) * u_7622)); c_7614.set(t0, t2);  };
            z_7623 = z_7623 + 1;
        }
    }

    fn f_pals_1168(&self) {
        let mut l__7608: f64 = f64::NAN;
        let mut m_7609: i64 = 0;
        let mut j_7610: i64 = 0;
        let mut h_7611: i64 = 0;
        let mut t_7612: i64 = 0;
        let mut n_7613: i64 = 0;
        let mut c_7614: Arr<f64> = <Arr<f64>>::u();
        let mut l_7615: f64 = f64::NAN;
        let mut q_7616: f64 = f64::NAN;
        let mut u_7617: f64 = f64::NAN;
        let mut a_7618: R<S40> = <R<S40>>::u();
        let mut wet_7619: bool = false;
        let mut l__2_10772: f64 = f64::NAN;
        let mut a_2_10774: f64 = f64::NAN;
        l__7608 = 1e-9;
        m_7609 = 1;;
        'l1: while (m_7609 < 19) {
            j_7610 = 0;;
            'l2: while (j_7610 < 5) {
                'c2: {
                    a_7618 = self.g_MT_7128.get(m_7609);;
                    if !a_7618.clone().some() {
                        break 'c2;
                    }
                    c_7614 = Arr::of(a_7618.d_.r().get(j_7610).to_vec());;
                    if a_7618.l_.get().some() {
                        self.f_to_1169(a_7618.l_.r().get(j_7610), self.g_P_7163.d[7].get(), &c_7614);
                    }
                    if a_7618.y_.get().some() {
                        self.f_to_1169(a_7618.y_.r().get(j_7610), self.g_P_7163.d[8].get(), &c_7614);
                    }
                    if a_7618.c_.get().some() {
                        self.f_to_1169(a_7618.c_.r().get(j_7610), self.g_P_7163.d[3].get(), &c_7614);
                    }
                    if a_7618.g_.get().some() {
                        self.f_to_1169(a_7618.g_.r().get(j_7610), self.g_P_7163.d[4].get(), &c_7614);
                    }
                    if a_7618.m_.get().some() {
                        self.f_to_1169(a_7618.m_.r().get(j_7610), self.g_P_7163.d[2].get(), &c_7614);
                        if (m_7609 < 16) {
                            self.f_to_1169([((148 + (j_7610 * 20)) as f64), ((178 + (j_7610 * 16)) as f64), ((140 + (j_7610 * 20)) as f64)], ((2.2 * self.g_P_7163.d[2].get()) * (1.0 - self.g_P_7163.d[2].get())), &c_7614);
                        }
                    }
                    l_7615 = (((c_7614.get(0) * 0.3) + (c_7614.get(1) * 0.55)) + (c_7614.get(2) * 0.15));;
                    n_7613 = (((m_7609 * 5) + j_7610) * 3);;
                    wet_7619 = ((m_7609 > 13) && (m_7609 < 17));;
                    h_7611 = 0;;
                    'l3: while (h_7611 < 3) {
                        if (self.g_SK_7164.r().get(h_7611)).some() {
                            q_7616 = (if ((h_7611 == 1) && wet_7619) { (0.24 + (0.4 * self.g_P_7163.d[2].get())) } else { (if (h_7611 != 0) { 0.72 } else { 0.97 }) });;
                            t_7612 = 0;;
                            'l4: while (t_7612 < 3) {
                                u_7617 = ((c_7614.get(t_7612) * q_7616) + (l_7615 * (1.0 - q_7616)));;
                                self.g_PA_7199.at(h_7611).set((n_7613 + t_7612), ((u_7617 * self.g_SK_7164.r().at(h_7611).at(3).get(t_7612)) / 255.0));;
                                self.g_PB_7200.at(h_7611).set((n_7613 + t_7612), ((u_7617 * self.g_SK_7164.r().at(h_7611).at(4).get(t_7612)) / 255.0));;
                                if (wet_7619 && !(h_7611 != 0)) {
                                    { let t0 = self.g_PA_7199.get(0); let t1 = (n_7613 + t_7612); let t2 = t0.get(t1); let t3 = (t2 + ((((u_7617 * 0.84) - self.g_PA_7199.at(0).get((n_7613 + t_7612))) * 0.8) * self.g_P_7163.d[2].get())); t0.set(t1, t3);  };
                                    { let t4 = self.g_PB_7200.get(0); let t5 = (n_7613 + t_7612); let t6 = t4.get(t5); let t7 = (t6 + ((((u_7617 * 0.98) - self.g_PB_7200.at(0).get((n_7613 + t_7612))) * 0.8) * self.g_P_7163.d[2].get())); t4.set(t5, t7);  };
                                }
                                if (wet_7619 && (h_7611 != 0)) {
                                    self.g_PA_7199.at(h_7611).set((n_7613 + t_7612), ((self.g_PA_7199.at(h_7611).get((n_7613 + t_7612)) * 0.8) + (u_7617 * (0.1 + (if (h_7611 == 1) { (0.14 * self.g_P_7163.d[10].get()) } else { 0.0 })))));;
                                    if (h_7611 == 1) {
                                        a_2_10774 = ((vg(&self.g_DTEAL_7202, t_7612) * 0.6) + (self.g_SK_7164.r().at(1).at(3).get(t_7612) * 0.3));;
                                        a_2_10774 = (a_2_10774 * (if (m_7609 == 16) { 1.25 } else { (0.86 + (0.09 * (j_7610 as f64))) }));;
                                        if (m_7609 == 16) {
                                            a_2_10774 = (a_2_10774 + ((self.g_SK_7164.r().at(1).at(5).get(t_7612) - a_2_10774) * (0.16 + (0.06 * (j_7610 as f64)))));;
                                        }
                                        { let t8 = self.g_PA_7199.get(1); let t9 = (n_7613 + t_7612); let t10 = t8.get(t9); let t11 = (t10 + ((a_2_10774 - self.g_PA_7199.at(1).get((n_7613 + t_7612))) * (1.0 - (0.75 * self.g_P_7163.d[2].get())))); t8.set(t9, t11);  };
                                        l__2_10772 = (if (m_7609 == 16) { (0.5 + (0.08 * (j_7610 as f64))) } else { vg(&self.g_GLT_7203, j_7610) });;
                                        { let t12 = self.g_PB_7200.get(1); let t13 = (n_7613 + t_7612); let t14 = t12.get(t13); let t15 = (t14 + ((((a_2_10774 * (1.0 - l__2_10772)) + (self.g_SK_7164.r().at(1).at(4).get(t_7612) * l__2_10772)) - self.g_PB_7200.at(1).get((n_7613 + t_7612))) * (1.0 - (0.75 * self.g_P_7163.d[2].get())))); t12.set(t13, t15);  };
                                    }
                                    self.g_PB_7200.at(h_7611).set((n_7613 + t_7612), m::min(255.0, ((self.g_PB_7200.at(h_7611).get((n_7613 + t_7612)) * (if (h_7611 == 1) { (0.5 + (0.5 * (1.0 - self.g_P_7163.d[2].get()))) } else { 0.72 })) + (self.g_SK_7164.r().at(h_7611).at(4).get(t_7612) * ((if (h_7611 == 1) { ((0.34 - (0.07 * self.g_P_7163.d[10].get())) * self.g_P_7163.d[2].get()) } else { 0.16 }) + (((if (h_7611 == 1) { self.g_P_7163.d[2].get() } else { 1.0 }) * (j_7610 as f64)) * 0.05))))));;
                                }
                                t_7612 = t_7612 + 1;
                            }
                        }
                        h_7611 = h_7611 + 1;
                    }
                }
                j_7610 = j_7610 + 1;
            }
            m_7609 = m_7609 + 1;
        }
    }

    fn f_wear_1171(&self) {
        let l_g_NN_7201 = self.g_NN_7201.sl();
        let mut M_7627: Ta<u8> = <Ta<u8>>::u();
        let mut SH_7628: Ta<u8> = <Ta<u8>>::u();
        let mut PD_7629: Ta<f32> = <Ta<f32>>::u();
        let mut SN_7630: Ta<f32> = <Ta<f32>>::u();
        let mut SL_7631: Ta<f32> = <Ta<f32>>::u();
        let mut HA_7632: Ta<f32> = <Ta<f32>>::u();
        let mut pd_7633: f64 = f64::NAN;
        let mut sn_7634: f64 = f64::NAN;
        let mut sl_7635: f64 = f64::NAN;
        let mut ha_7636: f64 = f64::NAN;
        let mut icy_7637: bool = false;
        let mut x_7638: i64 = 0;
        let mut y_7639: i64 = 0;
        let mut i_7640: i64 = 0;
        let mut m_7641: i64 = 0;
        let mut n_7642: i64 = 0;
        M_7627 = self.g_G_7134.r().m_.get();
        SH_7628 = self.g_G_7134.r().sh_.get();
        PD_7629 = self.g_G_7134.r().pd_.get();
        SN_7630 = self.g_G_7134.r().sn_.get();
        SL_7631 = self.g_G_7134.r().sl_.get();
        HA_7632 = self.g_G_7134.r().ha_.get();
        pd_7633 = self.g_P_7163.d[23].get();
        sn_7634 = self.g_P_7163.d[20].get();
        sl_7635 = (self.g_P_7163.d[22].get() * 0.62);
        ha_7636 = (self.g_P_7163.d[21].get() * 0.92);
        icy_7637 = (self.g_P_7163.d[22].get() > 0.3);
        i_7640 = (4 * 128);
        y_7639 = 4;;
        'l1: while (y_7639 < 64) {
            x_7638 = 0;;
            'l2: while (x_7638 < 128) {
                'c2: {
                    m_7641 = M_7627.geti(i_7640);;
                    if (m_7641 == 0) {
                        l_g_NN_7201.seti(i_7640, 0);;
                        break 'c2;
                    }
                    if (PD_7629.get(i_7640) < pd_7633) {
                        n_7642 = (60 + (if (icy_7637 && (PD_7629.get(i_7640) > (pd_7633 - 0.14))) { 4 } else { 1 }));;
                    } else {
                        if (SN_7630.get(i_7640) < sn_7634) {
                            n_7642 = (50 + (if ((((m_7641 == 4) && (y_7639 < 63)) && (SN_7630.get((i_7640 + 128)) >= sn_7634)) && (SN_7630.get((i_7640 + 128)) < 2.0)) { 1 } else { (if (SH_7628.geti(i_7640) > 2) { 4 } else { (2 + (i32i((SH_7628.geti(i_7640) + 1)) >> (1 & 31))) }) }));;
                        } else {
                            if (SL_7631.get(i_7640) < sl_7635) {
                                n_7642 = (55 + (if (SH_7628.geti(i_7640) > 3) { 4 } else { (1 + SH_7628.geti(i_7640)) }));;
                            } else {
                                if (HA_7632.get(i_7640) < ha_7636) {
                                    n_7642 = (53 + (if (SH_7628.geti(i_7640) > 2) { 1 } else { 0 }));;
                                } else {
                                    n_7642 = ((m_7641 * 5) + SH_7628.geti(i_7640));;
                                }
                            }
                        }
                    }
                    l_g_NN_7201.seti(i_7640, n_7642);;
                }
                x_7638 = x_7638 + 1; i_7640 = i_7640 + 1;
            }
            y_7639 = y_7639 + 1;
        }
    }

    fn f_gapped_1212(&self, s_8006: &R<S6>) {
        let l_g_NN_7201 = self.g_NN_7201.sl();
        let mut i_8007: i64 = 0;
        let mut q_8008: [f64; 3] = <[f64; 3]>::u();
        let mut h_8009: f64 = f64::NAN;
        let mut mend_8010: bool = false;
        h_8009 = ((s_8006.br_.get() * 1.35) - 0.12);
        mend_8010 = (s_8006.e_.r().n_.get() == Sym(141));
        if (s_8006.br_.get() < 0.01) {
            return;
        }
        i_8007 = 0;;
        'l1: while (i_8007 < self.g_G_7134.r().gap_.r().len()) {
            'c1: {
                q_8008 = self.g_G_7134.r().gap_.r().get(i_8007);;
                if (((if mend_8010 { (1.15 - q_8008[1]) } else { q_8008[1] }) > h_8009) && !((mend_8010 && (q_8008[1] < 1.0)) && (s_8006.br_.get() > 0.98))) {
                    break 'c1;
                }
                if (if mend_8010 { ((((s_8006.br_.get() * 1.2) - 0.1) < (1.0 - q_8008[1])) && (s_8006.br_.get() < 0.98)) } else { false }) {
                    break 'c1;
                }
                if (q_8008[1] > 1.0) {
                    break 'c1;
                }
                l_g_NN_7201.setif(q_8008[0], (if (q_8008[2] == 2.0) { 71 } else { (if (q_8008[2] == 1.0) { (if (self.g_P_7163.d[20].get() > 0.8) { 52 } else { (25 + (if (((q_8008[0] * 7.0) % 5.0) > 2.0) { 1 } else { 2 })) }) } else { (if (self.g_P_7163.d[20].get() > 0.6) { 53 } else { (if (self.g_P_7163.d[22].get() > 0.5) { 58 } else { 22 }) }) }) }));;
            }
            i_8007 = i_8007 + 1;
        }
    }

    fn f_sm__1109_2(&self, N_7296: &Ta<f32>, x_7297: i64, y_7298: i64) -> f64 {
        let mut xi_7299: i64 = 0;
        let mut yi_7300: i64 = 0;
        let mut u_7301: i64 = 0;
        let mut v_7302: i64 = 0;
        let mut a_7303: i64 = 0;
        let mut b_7304: i64 = 0;
        let mut z_7305: i64 = 0;
        xi_7299 = x_7297;
        yi_7300 = y_7298;
        u_7301 = (x_7297 - xi_7299);
        v_7302 = (y_7298 - yi_7300);
        a_7303 = i32i(i32i((i32i(yi_7300) & i32i(63))) << (8 & 31));
        b_7304 = i32i(i32i((i32i((yi_7300 + 1)) & i32i(63))) << (8 & 31));
        z_7305 = (i32i((xi_7299 + 1)) & i32i(255));
        xi_7299 = (i32i(xi_7299) & i32i(255));;
        return ((((N_7296.get((a_7303 + xi_7299)) * ((1 - u_7301) as f64)) + (N_7296.get((a_7303 + z_7305)) * (u_7301 as f64))) * ((1 - v_7302) as f64)) + (((N_7296.get((b_7304 + xi_7299)) * ((1 - u_7301) as f64)) + (N_7296.get((b_7304 + z_7305)) * (u_7301 as f64))) * (v_7302 as f64)));
    }

    fn f_river_1172(&self, s_7643: &R<S6>) {
        let l_g_NN_7201 = self.g_NN_7201.sl();
        let mut R_7644: Arr<f64> = <Arr<f64>>::u();
        let mut FL_7645: Ta<f32> = <Ta<f32>>::u();
        let mut LN_7646: Ta<u8> = <Ta<u8>>::u();
        let mut TY__7647: Ta<f32> = <Ta<f32>>::u();
        let mut FO_7648: Ta<f32> = <Ta<f32>>::u();
        let mut W0_7649: Ta<f32> = <Ta<f32>>::u();
        let mut N_7650: Ta<f32> = <Ta<f32>>::u();
        let mut WM_7651: Ta<u8> = <Ta<u8>>::u();
        let mut PH_7652: Ta<f64> = <Ta<f64>>::u();
        let mut lv_7653: f64 = f64::NAN;
        let mut fo_7654: f64 = f64::NAN;
        let mut ice_7655: f64 = f64::NAN;
        let mut qt_7656: f64 = f64::NAN;
        let mut slu_7657: f64 = f64::NAN;
        let mut rough_7658: f64 = f64::NAN;
        let mut mud_7659: bool = false;
        let mut up_7660: f64 = f64::NAN;
        let mut deep_7661: f64 = f64::NAN;
        let mut hd_7662: f64 = f64::NAN;
        let mut ha_7663: f64 = f64::NAN;
        let mut q_7664: i64 = 0;
        let mut i_7665: f64 = f64::NAN;
        let mut d_7666: f64 = f64::NAN;
        let mut n_7667: f64 = f64::NAN;
        let mut e_7668: f64 = f64::NAN;
        let mut a_7669: i64 = 0;
        let mut v_7670: f64 = f64::NAN;
        let mut u_7671: f64 = f64::NAN;
        let mut l_7672: i64 = 0;
        let mut g_7673: f64 = f64::NAN;
        let mut f_7674: f64 = f64::NAN;
        let mut L_7675: i64 = 0;
        let mut z_7676: f64 = f64::NAN;
        let mut ut_7677: f64 = f64::NAN;
        let mut sm_7678: f64 = f64::NAN;
        let mut lim_7679: f64 = f64::NAN;
        let mut own_7680: f64 = f64::NAN;
        let mut GX_7681: Ta<f32> = <Ta<f32>>::u();
        let mut GY_7682: Ta<f32> = <Ta<f32>>::u();
        let mut GL_7683: Ta<f32> = <Ta<f32>>::u();
        let mut gp_7684: f64 = f64::NAN;
        let mut w_7685: f64 = f64::NAN;
        let mut z_3_10790: i64 = 0;
        let mut z_4_10791: i64 = 0;
        let mut z_5_10792: f64 = f64::NAN;
        let mut z_6_10793: f64 = f64::NAN;
        let mut l_2_10795: i64 = 0;
        let mut l_3_10796: i64 = 0;
        let mut n_2_10800: f64 = f64::NAN;
        let mut n_4_10802: i64 = 0;
        let mut v_3_10804: f64 = f64::NAN;
        R_7644 = self.g_G_7134.r().rv_.get();
        FL_7645 = self.g_G_7134.r().fl_.get();
        LN_7646 = self.g_G_7134.r().ln_.get();
        TY__7647 = self.g_G_7134.r().ty_.get();
        FO_7648 = self.g_G_7134.r().fo_.get();
        W0_7649 = self.g_G_7134.r().w0_.get();
        N_7650 = self.g_G_7134.r().wn_.get();
        WM_7651 = self.g_G_7134.r().wm_.get();
        PH_7652 = s_7643.ph_.get();
        lv_7653 = self.g_P_7163.d[0].get();
        fo_7654 = (0.3 + (self.g_P_7163.d[1].get() * 0.62));
        ice_7655 = ((self.g_P_7163.d[30].get() * 0.05) + (self.g_P_7163.d[27].get() * 0.2));
        qt_7656 = self.g_P_7163.d[26].get();
        slu_7657 = (1.1 - (self.g_P_7163.d[22].get() * 0.5));
        rough_7658 = (1.0 + (self.g_P_7163.d[1].get() * 0.55));
        mud_7659 = (self.g_P_7163.d[2].get() > 0.5);
        up_7660 = self.g_P_7163.d[10].get();
        deep_7661 = (if (lv_7653 > 0.62) { ((lv_7653 - 0.62) * 0.2) } else { 0.0 });
        hd_7662 = s_7643.surf_.get();
        ha_7663 = (s_7643.sura_.get() * (0.1 + (0.3 * m::min(0.66, self.g_P_7163.d[0].get()))));
        L_7675 = R_7644.len();
        ut_7677 = s_7643.wt2_.get();
        sm_7678 = self.f_clamp_2_0((((self.g_HWT_7166.r().get(1) + (self.g_HWT_7166.r().get(2) * self.f_clamp_2_0(((((self.g_P_7163.d[9].get() + self.g_P_7163.d[11].get()) + self.g_P_7163.d[12].get()) + self.g_P_7163.d[10].get()) + s_7643.wt_.r().d[1].get()), 0, 1))) + self.g_P_7163.d[10].get()) + qt_7656), 0, 1);
        lim_7679 = 1.14;
        own_7680 = 0.5;
        GX_7681 = self.g_G_7134.r().gx_.get();
        GY_7682 = self.g_G_7134.r().gy_.get();
        GL_7683 = self.g_G_7134.r().gl_.get();
        gp_7684 = (s_7643.wp_.get() * 1.15);
        q_7664 = 0;;
        'l1: while (q_7664 < L_7675) {
            'c1: {
                i_7665 = R_7644.get(q_7664);;
                e_7668 = TY__7647.getf(i_7665);;
                g_7673 = 0.0;;
                if (ha_7663 > 0.004) {
                    z_7676 = (e_7668 - hd_7662);;
                    if ((z_7676 < 3.0) && (z_7676 > -22.0)) {
                        g_7673 = (if (z_7676 > 0.0) { (1.0 - (z_7676 / 3.0)) } else { m::exp((z_7676 * 0.17)) });;
                    }
                    if (LN_7646.getif(i_7665) > 55) {
                        g_7673 = (g_7673 * 0.4);;
                    }
                }
                d_7666 = ((lv_7653 + (g_7673 * ha_7663)) - FL_7645.getf(i_7665));;
                if (d_7666 <= 0.0) {
                    WM_7651.setif(i_7665, 0);;
                    if ((((d_7666 > (-0.05)) && (l_g_NN_7201.getif(i_7665) >= 25)) && (l_g_NN_7201.getif(i_7665) < 35)) && ((l_g_NN_7201.getif(i_7665) % 5) > 0)) {
                        { let t0 = i_7665; let t1 = (l_g_NN_7201.getif(t0) as f64); let n_ = t1 - 1.0; l_g_NN_7201.setf(t0, n_);  };
                    }
                    break 'c1;
                }
                WM_7651.setif(i_7665, 1);;
                l_7672 = LN_7646.getif(i_7665);;
                u_7671 = (((e_7668 * 0.55) + 512.0) - PH_7652.get(l_7672));;
                a_7669 = i64f(m::floor(u_7671));;
                u_7671 = (u_7671 - (a_7669 as f64));;
                z_3_10790 = (if (l_7672 < 56) { (i32i(l_7672) >> (1 & 31)) } else { l_7672 });;
                l_2_10795 = (i32i((l_7672 * 11)) & i32i(63));;
                z_4_10791 = (i32i(((z_3_10790 * 7) + 5)) & i32i(63));;
                n_7667 = (((N_7650.get((i32i(i32i(l_2_10795) << (8 & 31)) + (i32i(a_7669) & i32i(255)))) * (1.0 - u_7671)) + (N_7650.get((i32i(i32i(l_2_10795) << (8 & 31)) + (i32i((a_7669 + 1)) & i32i(255)))) * u_7671)) * own_7680);;
                a_7669 = (a_7669 + 40);;
                n_7667 = (n_7667 + (((N_7650.get((i32i(i32i(z_4_10791) << (8 & 31)) + (i32i(a_7669) & i32i(255)))) * (1.0 - u_7671)) + (N_7650.get((i32i(i32i(z_4_10791) << (8 & 31)) + (i32i((a_7669 + 1)) & i32i(255)))) * u_7671)) * (1.0 - own_7680)));;
                n_2_10800 = (0.5 + ((n_7667 - 0.5) * 1.3));;
                l_3_10796 = (i32i(((z_4_10791 * 3) + 17)) & i32i(63));;
                v_7670 = ((N_7650.get((i32i(i32i(l_3_10796) << (8 & 31)) + (i32i((a_7669 * 2)) & i32i(255)))) * (1.0 - u_7671)) + (N_7650.get((i32i(i32i(l_3_10796) << (8 & 31)) + (i32i(((a_7669 * 2) + 2)) & i32i(255)))) * u_7671));;
                if ((d_7666 < ice_7655) && (self.g_G_7134.r().stn_.r().getif(i_7665) < 0)) {
                    WM_7651.setif(i_7665, 0);;
                    z_5_10792 = ((d_7666 / ice_7655) + ((self.f_sm__1109_2(&self.g_G_7134.r().nb_.get(), ((i32f(i_7665) & i32i(127)) * 5), ((i32f(i_7665) >> (7 & 31)) * 9)) - 0.5) * 0.5));;
                    l_g_NN_7201.setif(i_7665, (if (z_5_10792 < (0.6 * self.g_P_7163.d[27].get())) { 53 } else { (if (z_5_10792 < 0.82) { 64 } else { 62 }) }));;
                    break 'c1;
                }
                f_7674 = (((((v_7670 * 0.62) + (n_2_10800 * 0.62)) + ((FO_7648.getf(i_7665) * fo_7654) * 0.7)) + (if (d_7666 < 0.03) { 0.14 } else { 0.0 })) - deep_7661);;
                if (sm_7678 > 0.01) {
                    w_7685 = self.f_sm__1109_0(&GL_7683, ((GX_7681.getf(i_7665) + 512.0) - gp_7684), GY_7682.getf(i_7665));;
                    f_7674 = (f_7674 + ((((0.5 + ((w_7685 - 0.5) * 1.05)) + ((FO_7648.getf(i_7665) * m::min(0.66, (0.08 + (fo_7654 * 0.62)))) * (if (i_7665 < 6016.0) { 0.4 } else { (if ((self.g_G_7134.r().stn_.r().getif(i_7665) >= 0) && (d_7666 > 0.06)) { 0.35 } else { 1.0 }) }))) - f_7674) * sm_7678));;
                }
                f_7674 = (f_7674 - (qt_7656 * 0.3));;
                if (g_7673 > 0.02) {
                    f_7674 = (f_7674 + ((g_7673 * ha_7663) * (0.45 - (0.45 * sm_7678))));;
                    if ((z_4_10791 as f64) > (-1.4)) {
                        f_7674 = (f_7674 + (ha_7663 * (1.4 - (0.4 * sm_7678))));;
                    } else {
                        if ((z_4_10791 < (-3)) && (z_4_10791 > (-6))) {
                            f_7674 = (f_7674 - (ha_7663 * 0.7));;
                        }
                    }
                }
                if (up_7660 > 0.05) {
                    z_6_10793 = (((e_7668 + ut_7677) / 13.0) + (n_2_10800 * 0.3));;
                    z_6_10793 = (z_6_10793 - (i64f(m::floor(z_6_10793)) as f64));;
                    f_7674 = (f_7674 - (up_7660 * (if (z_6_10793 < 0.5) { 0.3 } else { 0.16 })));;
                }
                if (f_7674 > lim_7679) {
                    l_g_NN_7201.setif(i_7665, (80 + (if (f_7674 > (lim_7679 + 0.12)) { 4 } else { (if (f_7674 > (lim_7679 + 0.05)) { 3 } else { 2 }) })));;
                    break 'c1;
                }
                if (v_7670 > slu_7657) {
                    l_g_NN_7201.setif(i_7665, (if (v_7670 > (slu_7657 + 0.06)) { 58 } else { 57 }));;
                    break 'c1;
                }
                v_3_10804 = ((((0.44 + (((n_2_10800 - 0.5) * rough_7658) * 1.25)) + W0_7649.getf(i_7665)) + (FO_7648.getf(i_7665) * 0.12)) + ((v_7670 - 0.5) * 0.25));;
                if (sm_7678 > 0.01) {
                    v_3_10804 = (v_3_10804 + ((((0.3 + ((w_7685 - 0.5) * (1.25 - (0.5 * qt_7656)))) + (W0_7649.getf(i_7665) * 0.4)) - v_3_10804) * sm_7678));;
                }
                if (qt_7656 > 0.7) {
                    v_3_10804 = (v_3_10804 + ((((0.4 + ((self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), ((((i32f(i_7665) & i32i(127)) * 5) as f64) + (ut_7677 * 0.12)), ((i32f(i_7665) >> (7 & 31)) * 11)) - 0.5) * 1.3)) - v_3_10804) * (qt_7656 - 0.7)) * 3.3));;
                }
                n_4_10802 = (if (v_3_10804 < 0.0) { 0 } else { (if (v_3_10804 > 0.99) { 4 } else { i64f(m::floor((v_3_10804 * 5.0))) }) });;
                l_g_NN_7201.setif(i_7665, ((if ((d_7666 < 0.07) && !mud_7659) { 75 } else { 70 }) + n_4_10802));;
            }
            q_7664 = q_7664 + 1;
        }
    }

    fn f_gust_1134(&self, k_7429: &R<S9>, x_7430: f64) -> f64 {
        let mut p_7431: f64 = f64::NAN;
        p_7431 = self.f_m1_619((k_7429.smr_.r().gt_.get() - (x_7430 / 260.0)), 1);
        return (self.f_smooth01_150_4(p_7431, 0, 0.22) * (1.0 - self.f_smooth01_150_2(p_7431, 0.45, 0.85)));
    }

    fn f_grass__1175(&self, k_7709: &R<S9>, a_7710: f64) {
        let l_g_NN_7201 = self.g_NN_7201.sl();
        let mut x_7711: i64 = 0;
        let mut y_7712: i64 = 0;
        let mut i_7713: i64 = 0;
        let mut n_7714: i64 = 0;
        let mut q_7715: f64 = f64::NAN;
        y_7712 = 26;;
        'l1: while (y_7712 < 64) {
            x_7711 = 0;;
            'l2: while (x_7711 < 128) {
                'c2: {
                    i_7713 = ((y_7712 * 128) + x_7711);;
                    n_7714 = l_g_NN_7201.geti(i_7713);;
                    if ((n_7714 < 20) || (n_7714 > 24)) {
                        break 'c2;
                    }
                    q_7715 = self.f_gust_1134(&k_7709, (((x_7711 as f64) * 1.6) + (y_7712 as f64)));;
                    { let t0 = i_7713; let t1 = (20 + self.f_clamp_2_3(((n_7714 - 20) + i64f(m::floor((((q_7715 * a_7710) * 2.4) - 0.2)))), 0, 4)); l_g_NN_7201.seti(t0, t1); };
                }
                x_7711 = x_7711 + 1;
            }
            y_7712 = y_7712 + 1;
        }
    }

    fn f_cloudShade_1174(&self, s_7700: &R<S6>) {
        let l_g_CSH_7209 = self.g_CSH_7209.sl();
        let mut x_7701: i64 = 0;
        let mut y_7702: i64 = 0;
        let mut i_7703: i64 = 0;
        let mut q_7704: f64 = f64::NAN;
        let mut L_7705: f64 = f64::NAN;
        let mut g_7706: f64 = f64::NAN;
        let mut off_7707: f64 = f64::NAN;
        let mut sh_7708: f64 = f64::NAN;
        let mut g_2_10811: f64 = f64::NAN;
        i_7703 = (4 * 128);
        q_7704 = 0.0;
        off_7707 = (s_7700.dd_.get() * 0.5);
        sh_7708 = self.g_P_7163.d[14].get();
        y_7702 = 4;;
        'l1: while (y_7702 < 64) {
            x_7701 = 0;;
            'l2: while (x_7701 < 128) {
                if !((i32i(x_7701) & i32i(1)) != 0) {
                    q_7704 = self.f_shadeAt_1170(x_7701, y_7702, off_7707);;
                }
                L_7705 = ((((x_7701 as f64) - s_7700.sunx_.get()) - (((y_7702 - 48) as f64) * 0.2)) / 16.0);;
                g_7706 = (((y_7702 - 50) as f64) / 10.0);;
                g_2_10811 = ((L_7705 * L_7705) + (g_7706 * g_7706));;
                { let t0 = i_7703; let t1 = (1.0 - (((sh_7708 * m::min(0.95, q_7704)) * (if (g_2_10811 > 1.2) { 1.0 } else { self.f_smooth01_150_2(g_2_10811, 0.7, 1.2) })) * 0.8)); l_g_CSH_7209.set(t0, t1); };
                x_7701 = x_7701 + 1; i_7703 = i_7703 + 1;
            }
            y_7702 = y_7702 + 1;
        }
    }

    fn f_relight_1173(&self, A_7686: &Ta<f32>, B_7687: &Ta<f32>, L__7688: &Ta<f32>, WL_7689: &Ta<f32>, q_7690: f64, dim_7691: f64, CS_7692: &Ta<f32>, first_7693: bool, wd_7694: f64) {
        let l_g_NN_7201 = self.g_NN_7201.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7695: i64 = 0;
        let mut n_7696: i64 = 0;
        let mut j_7697: i64 = 0;
        let mut L_7698: f64 = f64::NAN;
        let mut K_7699: f64 = f64::NAN;
        j_7697 = ((4 * 128) * 3);
        i_7695 = (4 * 128);;
        'l1: while (i_7695 < 8192) {
            'c1: {
                n_7696 = l_g_NN_7201.geti(i_7695);;
                if (n_7696 == 0) {
                    break 'c1;
                }
                L_7698 = ((if ((n_7696 > 69) && (n_7696 < 85)) { (WL_7689.get(i_7695) * wd_7694) } else { L__7688.get(i_7695) }) * dim_7691);;
                n_7696 = (n_7696 * 3);;
                if CS_7692.clone().some() {
                    L_7698 = (L_7698 * CS_7692.get(i_7695));;
                }
                K_7699 = ((1.0 - L_7698) * q_7690);;
                L_7698 = (L_7698 * q_7690);;
                if first_7693 {
                    l_g_fb_5.set(j_7697, ((A_7686.get(n_7696) * K_7699) + (B_7687.get(n_7696) * L_7698)));;
                    l_g_fb_5.set((j_7697 + 1), ((A_7686.get((n_7696 + 1)) * K_7699) + (B_7687.get((n_7696 + 1)) * L_7698)));;
                    l_g_fb_5.set((j_7697 + 2), ((A_7686.get((n_7696 + 2)) * K_7699) + (B_7687.get((n_7696 + 2)) * L_7698)));;
                } else {
                    { let t0 = j_7697; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((A_7686.get(n_7696) * K_7699) + (B_7687.get(n_7696) * L_7698))); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7697 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((A_7686.get((n_7696 + 1)) * K_7699) + (B_7687.get((n_7696 + 1)) * L_7698))); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7697 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((A_7686.get((n_7696 + 2)) * K_7699) + (B_7687.get((n_7696 + 2)) * L_7698))); l_g_fb_5.set(t6, t8);  };
                }
            }
            i_7695 = i_7695 + 1; j_7697 = (j_7697 + 3);;
        }
    }

    fn f_land_1176(&self, k_7716: &R<S9>, s_7717: &R<S6>) {
        let mut h_7718: i64 = 0;
        let mut one_7719: bool = false;
        let mut a_7720: f64 = f64::NAN;
        let mut cs_7721: Ta<f32> = <Ta<f32>>::u();
        one_7719 = true;
        a_7720 = (self.g_P_7163.d[5].get() * (1.0 - self.g_P_7163.d[30].get()));
        cs_7721 = (if (self.g_P_7163.d[14].get() > 0.01) { self.g_CSH_7209.clone() } else { <Ta<f32>>::u() });
        self.f_pals_1168();
        self.f_wear_1171();
        self.f_gapped_1212(&s_7717);
        self.f_river_1172(&s_7717);
        if (a_7720 > 0.1) {
            self.f_grass__1175(&k_7716, a_7720);
        }
        if cs_7721.clone().some() {
            self.f_cloudShade_1174(&s_7717);
        }
        h_7718 = 0;;
        'l1: while (h_7718 < 3) {
            if (s_7717.hw_.r().get(h_7718) > 0.001) {
                self.f_relight_1173(&self.g_PA_7199.get(h_7718), &self.g_PB_7200.get(h_7718), &self.g_G_7134.r().L_.r().get(h_7718), &self.g_G_7134.r().wl_.r().get(h_7718), s_7717.hw_.r().get(h_7718), (if (h_7718 != 0) { 1.0 } else { (1.0 - self.g_P_7163.d[24].get()) }), &cs_7721, one_7719, ((if (h_7718 != 0) { ((0.6 + (0.42 * self.g_P_7163.d[6].get())) + (0.4 * self.g_P_7163.d[2].get())) } else { (0.8 + (0.27 * self.g_P_7163.d[6].get())) }) * (1.0 - (0.3 * self.g_P_7163.d[28].get()))));
                one_7719 = false;;
            }
            h_7718 = h_7718 + 1;
        }
    }

    fn f_caveglow_1197(&self, k_7914: &R<S9>, f_7915: f64) {
        let l_g_NN_7201 = self.g_NN_7201.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7916: i64 = 0;
        let mut q_7917: [f64; 2] = <[f64; 2]>::u();
        let mut a_7918: f64 = f64::NAN;
        let mut v_7919: f64 = f64::NAN;
        let mut j_7920: f64 = f64::NAN;
        let mut c_7921: [f64; 3] = <[f64; 3]>::u();
        a_7918 = (((((0.16 * self.g_HWT_7166.r().get(0)) * self.g_P_7163.d[6].get()) + (0.2 * self.g_HWT_7166.r().get(1))) + ((0.32 + (0.05 * m::sin((k_7914.t_.get() * 0.8)))) * self.g_HWT_7166.r().get(2))) + (f_7915 * 0.8));
        c_7921 = [70.0, 170.0, 255.0];
        if (self.g_P_7163.d[12].get() > 0.0) {
            a_7918 = (a_7918 * (1.0 - (0.5 * self.g_P_7163.d[12].get())));;
        }
        i_7916 = 0;;
        'l1: while (i_7916 < self.g_G_7134.r().cv_.r().len()) {
            q_7917 = self.g_G_7134.r().cv_.r().get(i_7916);;
            v_7919 = m::min(0.72, (a_7918 * (0.3 + (0.7 * q_7917[1]))));;
            j_7920 = (q_7917[0] * 3.0);;
            if ((l_g_NN_7201.getif(q_7917[0]) > 69) && (l_g_NN_7201.getif(q_7917[0]) < 85)) {
                v_7919 = (v_7919 * 0.5);;
            }
            { let t0 = j_7920; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_7921[0] - (l_g_fb_5.getif(j_7920) as f64)) * v_7919)); l_g_fb_5.setf(t0, t2);  };
            { let t3 = (j_7920 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_7921[1] - (l_g_fb_5.getif((j_7920 + 1.0)) as f64)) * v_7919)); l_g_fb_5.setf(t3, t5);  };
            { let t6 = (j_7920 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_7921[2] - (l_g_fb_5.getif((j_7920 + 2.0)) as f64)) * v_7919)); l_g_fb_5.setf(t6, t8);  };
            i_7916 = i_7916 + 1;
        }
    }

    fn f_lit_1143_0(&self, c_7468: &Arr<f64>, L_7469: [f64; 3], bo_7470: f64) -> [f64; 3] {
        let mut r_7471: [f64; 3] = <[f64; 3]>::u();
        let mut i_7472: i64 = 0;
        let mut j_7473: i64 = 0;
        let mut m_7474: f64 = f64::NAN;
        let mut w_7475: f64 = f64::NAN;
        let mut l_7476: f64 = f64::NAN;
        let mut u_7477: f64 = f64::NAN;
        let mut q_7478: f64 = f64::NAN;
        let mut j_3_10729: i64 = 0;
        r_7471 = [1e-7, 1e-7, 1e-7];
        m_7474 = (((c_7468.get(0) * 0.3) + (c_7468.get(1) * 0.55)) + (c_7468.get(2) * 0.15));
        i_7472 = 0;;
        'l1: while (i_7472 < 3) {
            'c1: {
                w_7475 = self.g_HWT_7166.r().get(i_7472);;
                if (w_7475 < 0.001) {
                    break 'c1;
                }
                l_7476 = vg(&L_7469, i_7472);;
                q_7478 = (if (i_7472 != 0) { 0.74 } else { 0.97 });;
                j_7473 = 0;;
                'l2: while (j_7473 < 3) {
                    u_7477 = ((c_7468.get(j_7473) * q_7478) + (m_7474 * (1.0 - q_7478)));;
                    { let t0 = j_7473; let t1 = vg(&r_7471, t0); let t2 = (t1 + (((w_7475 * u_7477) * (((self.g_SK_7164.r().at(i_7472).at(3).get(j_7473) * (1.0 - l_7476)) * (if (i_7472 != 0) { { let t3 = bo_7470; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7164.r().at(i_7472).at(4).get(j_7473) * l_7476))) / 255.0)); r_7471[t0 as usize] = t2;  };
                    j_7473 = j_7473 + 1;
                }
            }
            i_7472 = i_7472 + 1;
        }
        j_3_10729 = 0;;
        'l3: while (j_3_10729 < 3) {
            r_7471[j_3_10729 as usize] = m::min(255.0, vg(&r_7471, j_3_10729));;
            j_3_10729 = j_3_10729 + 1;
        }
        return r_7471;
    }

    fn f_lit_1143_1(&self, c_7468: &Arr<f64>, L_7469: [f64; 3], bo_7470: f64) -> Arr<f64> {
        let mut r_7471: Arr<f64> = <Arr<f64>>::u();
        let mut i_7472: i64 = 0;
        let mut j_7473: i64 = 0;
        let mut m_7474: f64 = f64::NAN;
        let mut w_7475: f64 = f64::NAN;
        let mut l_7476: f64 = f64::NAN;
        let mut u_7477: f64 = f64::NAN;
        let mut q_7478: f64 = f64::NAN;
        let mut j_3_10729: i64 = 0;
        r_7471 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7474 = (((c_7468.get(0) * 0.3) + (c_7468.get(1) * 0.55)) + (c_7468.get(2) * 0.15));
        i_7472 = 0;;
        'l1: while (i_7472 < 3) {
            'c1: {
                w_7475 = self.g_HWT_7166.r().get(i_7472);;
                if (w_7475 < 0.001) {
                    break 'c1;
                }
                l_7476 = vg(&L_7469, i_7472);;
                q_7478 = (if (i_7472 != 0) { 0.74 } else { 0.97 });;
                j_7473 = 0;;
                'l2: while (j_7473 < 3) {
                    u_7477 = ((c_7468.get(j_7473) * q_7478) + (m_7474 * (1.0 - q_7478)));;
                    { let t0 = j_7473; let t1 = r_7471.get(t0); let t2 = (t1 + (((w_7475 * u_7477) * (((self.g_SK_7164.r().at(i_7472).at(3).get(j_7473) * (1.0 - l_7476)) * (if (i_7472 != 0) { { let t3 = bo_7470; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7164.r().at(i_7472).at(4).get(j_7473) * l_7476))) / 255.0)); r_7471.set(t0, t2);  };
                    j_7473 = j_7473 + 1;
                }
            }
            i_7472 = i_7472 + 1;
        }
        j_3_10729 = 0;;
        'l3: while (j_3_10729 < 3) {
            r_7471.set(j_3_10729, m::min(255.0, r_7471.get(j_3_10729)));;
            j_3_10729 = j_3_10729 + 1;
        }
        return r_7471.clone();
    }

    fn f_powder_1217(&self, k_8046: &R<S9>, cx_8047: f64, cy_8048: f64, rx_8049: f64, ry_8050: f64, w_8051: f64, sd_8052: i64, y1_8053: i64) {
        let mut x_8054: i64 = 0;
        let mut y_8055: i64 = 0;
        let mut a_8056: f64 = f64::NAN;
        let mut b_8057: f64 = f64::NAN;
        let mut d_8058: f64 = f64::NAN;
        let mut g_8059: f64 = f64::NAN;
        let mut c_8060: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut f_8061: f64 = f64::NAN;
        let mut t_8062: f64 = f64::NAN;
        let mut g_2_10989: f64 = f64::NAN;
        c_8060 = Arr::<Arr<f64>>::of(vec![self.f_lit_1143_1(&self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])), [1.0, 1.0, 1.0], f64::NAN), self.f_lit_1143_1(&self.f_C_1(&Arr::of(vec![234.0, 242.0, 255.0])), [0.97, 0.7, 0.75], f64::NAN), self.f_lit_1143_1(&self.f_C_1(&Arr::of(vec![192.0, 212.0, 244.0])), [0.95, 0.3, 0.45], f64::NAN)]);
        f_8061 = (self.g_P_7163.d[12].get() * 1.1);
        t_8062 = k_8046.t_.get();
        if (f_8061 > 0.02) {
            c_8060 = c_8060.clone().map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut q_8063: Arr<f64> = b0_;         return self.f_mix_4(&q_8063, &self.g_CUR_7165.r().get(5), m::min(0.9, f_8061));
 });;
        }
        y_8055 = 4.max(i64f(m::floor((cy_8048 - (ry_8050 * 1.4)))));;
        'l1: while ((y_8055 as f64) <= m::min((y1_8053 as f64), (cy_8048 + ry_8050))) {
            x_8054 = 0.max(i64f(m::floor((cx_8047 - (rx_8049 * 1.4)))));;
            'l2: while ((x_8054 as f64) <= m::min(127.0, (cx_8047 + (rx_8049 * 1.4)))) {
                'c2: {
                    a_8056 = (((x_8054 as f64) - cx_8047) / rx_8049);;
                    b_8057 = (((y_8055 as f64) - cy_8048) / ry_8050);;
                    g_8059 = self.f_sm__1109_0(&self.g_G_7134.r().nb_.get(), ((((x_8054 * 3) + sd_8052) as f64) - (t_8062 * 4.0)), (((y_8055 * 4) as f64) + (t_8062 * 6.0)));;
                    d_8058 = (((a_8056 * a_8056) + (b_8057 * b_8057)) + ((g_8059 - 0.5) * 1.7));;
                    if (d_8058 > w_8051) {
                        break 'c2;
                    }
                    g_2_10989 = ((((-b_8057) * 0.9) - (a_8056 * 0.6)) + ((g_8059 - 0.5) * 1.0));;
                    self.f_px_20_0(x_8054, y_8055, &c_8060.get((if (g_2_10989 > 0.25) { 0 } else { (if (g_2_10989 > (-0.35)) { 1 } else { 2 }) })), (if (d_8058 > (w_8051 - 0.18)) { 0.6 } else { 0.95 }));
                }
                x_8054 = x_8054 + 1;
            }
            y_8055 = y_8055 + 1;
        }
    }

    fn f_avalanche_1219(&self, k_8064: &R<S9>, s_8065: &R<S6>, t_8066: f64) {
        let mut u_8067: f64 = f64::NAN;
        let mut y_8068: f64 = f64::NAN;
        let mut x_8069: f64 = f64::NAN;
        let mut w_8070: f64 = f64::NAN;
        let mut c_8072: [f64; 3] = <[f64; 3]>::u();
        u_8067 = self.f_smooth01_150_4(t_8066, 0, 4.2);
        y_8068 = (11.0 + ((14.0 * u_8067) * u_8067));
        x_8069 = (104.6 + ((y_8068 - 11.0) * 0.76));
        w_8070 = (self.f_smooth01_150_4(t_8066, 0, 0.8) * (1.0 - (self.f_smooth01_150_0(t_8066, 8, 15) * 1.6)));
        c_8072 = self.f_lit_1143_0(&self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])), [1.0, 0.9, 0.9], f64::NAN);
        if (w_8070 > 0.0) {
            self.f_powder_1217(&k_8064, x_8069, y_8068, (3.0 + (11.0 * u_8067)), (2.6 + (4.0 * u_8067)), w_8070, 0, 29);
            if (t_8066 > 1.0) {
                self.f_powder_1217(&k_8064, (x_8069 - (5.0 * u_8067)), (y_8068 - (5.0 * u_8067)), (2.0 + (5.0 * u_8067)), (2.0 + (2.0 * u_8067)), ((w_8070 * 0.8) * (1.0 - self.f_smooth01_150_0(t_8066, 5, 9))), 60, 28);
            }
        }
    }

    fn f_px_20_1(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8253: i64 = 0;
        let mut y_2_8254: i64 = 0;
        let mut c_2_8255: Arr<f64> = <Arr<f64>>::u();
        x_2_8253 = i64f(m::floor(x_367));;
        y_2_8254 = i64f(m::floor(y_368));;
        if (((((x_2_8253 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8253 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8254 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8254 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8255 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8254 * 128) + x_2_8253) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8255.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8255.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8255.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8255.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8255.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8255.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_plumes_1224(&self, k_8111: &R<S9>, s_8112: &R<S6>) {
        let mut x_8113: i64 = 0;
        let mut y_8114: i64 = 0;
        let mut g_8115: f64 = f64::NAN;
        let mut w_8116: f64 = f64::NAN;
        let mut c_8117: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut n_8118: i64 = 0;
        let mut q_8119: [f64; 3] = <[f64; 3]>::u();
        let mut L_8120: f64 = f64::NAN;
        let mut a_8121: f64 = f64::NAN;
        let mut g_2_11009: f64 = f64::NAN;
        w_8116 = (self.f_clamp_2_0(((self.g_P_7163.d[5].get() * 1.1) - 0.25), 0, 1) * (1.0 - self.g_P_7163.d[12].get()));
        if (w_8116 < 0.02) {
            return;
        }
        c_8117 = Arr::<Arr<f64>>::of(vec![self.f_lit_1143_1(&self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])), [1.0, 1.0, 1.0], f64::NAN), self.f_lit_1143_1(&self.f_C_1(&Arr::of(vec![220.0, 232.0, 252.0])), [0.95, 0.6, 0.7], f64::NAN)]);;
        n_8118 = 0;;
        'l1: while (n_8118 < 3) {
            q_8119 = (Arr::<[f64; 3]>::of(vec![[102.0, 6.0, 24.0], [122.0, 13.5, 9.0], [47.0, 19.0, 12.0]])).get(n_8118);;
            L_8120 = (q_8119[2] * w_8116);;
            x_8113 = 0;;
            'l2: while ((x_8113 as f64) < L_8120) {
                a_8121 = (0.6 + ((x_8113 as f64) * 0.09));;
                y_8114 = (-(i64f(m::ceil(a_8121))));;
                'l3: while ((y_8114 as f64) <= a_8121) {
                    g_8115 = self.f_sm__1109_0(&self.g_G_7134.r().nb_.get(), ((((x_8113 as f64) * 2.4) - (k_8111.t_.get() * 34.0)) + ((n_8118 * 40) as f64)), ((((y_8114 * 7) + 20) as f64) + ((x_8113 as f64) * 0.4)));;
                    g_2_11009 = ((((g_8115 - 0.36) - (((x_8113 as f64) / L_8120) * 0.3)) - (((y_8114.abs() as f64) / a_8121) * 0.1)) * 7.0);;
                    if (g_2_11009 > 0.0) {
                        self.f_px_20_1((q_8119[0] + (x_8113 as f64)), ((q_8119[1] + (y_8114 as f64)) + ((x_8113 as f64) * 0.05)), &c_8117.get((if (y_8114 < 0) { 0 } else { 1 })), (m::min(0.8, g_2_11009) * (1.0 - (((x_8113 as f64) / L_8120) * 0.6))));
                    }
                    y_8114 = y_8114 + 1;
                }
                x_8113 = x_8113 + 1;
            }
            n_8118 = n_8118 + 1;
        }
    }

    fn f_bl3_618_1(&self, j_4057: i64, c_4058: [f64; 3], a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_4058[0] - (l_g_fb_5.geti(j_4057) as f64)) * a_4059)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_4057 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_4058[1] - (l_g_fb_5.geti((j_4057 + 1)) as f64)) * a_4059)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_4057 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_4058[2] - (l_g_fb_5.geti((j_4057 + 2)) as f64)) * a_4059)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_bow__1165(&self, cx_7599: i64, cy_7600: i64, R_7601: i64, w_7602: i64, a_7603: f64) {
        let mut x_7604: i64 = 0;
        let mut y_7605: i64 = 0;
        let mut d_7606: f64 = f64::NAN;
        let mut cl_7607: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        cl_7607 = Arr::<[f64; 3]>::of(vec![[255.0, 96.0, 96.0], [255.0, 176.0, 80.0], [255.0, 238.0, 112.0], [112.0, 224.0, 128.0], [96.0, 184.0, 255.0], [160.0, 128.0, 240.0]]);
        if (a_7603 < 0.01) {
            return;
        }
        y_7605 = 2;;
        'l1: while (y_7605 < 40) {
            x_7604 = 40;;
            'l2: while (x_7604 < 128) {
                'c2: {
                    d_7606 = ((R_7601 as f64) - m::sqrt(((((x_7604 - cx_7599) * (x_7604 - cx_7599)) + ((y_7605 - cy_7600) * (y_7605 - cy_7600))) as f64)));;
                    if (((d_7606 < 0.0) || (d_7606 >= (w_7602 as f64))) || (self.g_G_7134.r().m_.r().geti(((y_7605 * 128) + x_7604)) > 4)) {
                        break 'c2;
                    }
                    self.f_bl3_618_1((((y_7605 * 128) + x_7604) * 3), cl_7607.get(i64f(m::floor(((d_7606 / (w_7602 as f64)) * 6.0)))), (a_7603 * (if (self.g_G_7134.r().m_.r().geti(((y_7605 * 128) + x_7604)) != 0) { (1.0 - self.f_smooth01_150_1(y_7605, 22, 34)) } else { 1.0 })));
                }
                x_7604 = x_7604 + 1;
            }
            y_7605 = y_7605 + 1;
        }
    }

    fn f_bl3_618_2(&self, j_4057: f64, c_4058: [f64; 3], a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_4058[0] - (l_g_fb_5.getif(j_4057) as f64)) * a_4059)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (j_4057 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_4058[1] - (l_g_fb_5.getif((j_4057 + 1.0)) as f64)) * a_4059)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (j_4057 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_4058[2] - (l_g_fb_5.getif((j_4057 + 2.0)) as f64)) * a_4059)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_mirrored_1189(&self, k_7853: &R<S9>, s_7854: &R<S6>, f_7855: f64) {
        let mut i_7856: f64 = f64::NAN;
        let mut n_7857: i64 = 0;
        let mut R_7858: Arr<f64> = <Arr<f64>>::u();
        let mut x_7859: i64 = 0;
        let mut a_7860: f64 = f64::NAN;
        let mut c_7861: [f64; 3] = <[f64; 3]>::u();
        let mut g_7862: f64 = f64::NAN;
        R_7858 = self.g_G_7134.r().rv_.get();
        c_7861 = [244.0, 232.0, 255.0];
        g_7862 = (f_7855 * (0.12 + ((0.73 * self.g_P_7163.d[26].get()) * (1.0 - self.f_smooth01_150_2(self.g_P_7163.d[0].get(), 0.2, 0.42)))));
        if (g_7862 < 0.02) {
            return;
        }
        n_7857 = 0;;
        'l1: while (n_7857 < R_7858.len()) {
            'c1: {
                i_7856 = R_7858.get(n_7857);;
                if !(self.g_G_7134.r().wm_.r().getif(i_7856) != 0) {
                    break 'c1;
                }
                x_7859 = (i32f(i_7856) & i32i(127));;
                a_7860 = m::exp((-(m::sq(((((x_7859 - 40) as f64) - (s_7854.sf_.r().fx_.get() * 0.5)) / 26.0)))));;
                self.f_bl3_618_2((i_7856 * 3.0), c_7861, ((g_7862 * (0.35 + (0.65 * a_7860))) * (0.55 + (0.6 * self.f_sm__1109_2(&self.g_G_7134.r().nb_.get(), (x_7859 * 5), ((i32f(i_7856) >> (7 & 31)) * 11))))));
            }
            n_7857 = n_7857 + 1;
        }
    }

    fn f_wcol_1177(&self, j_7722: i64, x_7723: f64, y_7724: f64) -> Arr<f64> {
        let mut i_7725: i64 = 0;
        let mut n_7726: i64 = 0;
        let mut h_7727: i64 = 0;
        let mut r_7728: Arr<f64> = <Arr<f64>>::u();
        let mut t_7729: i64 = 0;
        let mut l_7730: f64 = f64::NAN;
        i_7725 = ((self.f_clamp_2_3(i64f(m::round(y_7724)), 26, 63) * 128) + self.f_clamp_2_3(i64f(m::round(x_7723)), 0, 127));
        n_7726 = ((if (j_7722 == 4) { 84 } else { (if (j_7722 == 3) { 82 } else { (if (j_7722 == 5) { 74 } else { (70 + j_7722) }) }) }) * 3);
        r_7728 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        h_7727 = 0;;
        'l1: while (h_7727 < 3) {
            if (self.g_HWT_7166.r().get(h_7727) > 0.001) {
                l_7730 = (self.g_G_7134.r().wl_.r().at(h_7727).get(i_7725) * (if (h_7727 != 0) { 1.0 } else { (1.0 - self.g_P_7163.d[24].get()) }));;
                t_7729 = 0;;
                'l2: while (t_7729 < 3) {
                    { let t0 = t_7729; let t1 = r_7728.get(t0); let t2 = (t1 + (self.g_HWT_7166.r().get(h_7727) * ((self.g_PA_7199.at(h_7727).get((n_7726 + t_7729)) * (1.0 - l_7730)) + (self.g_PB_7200.at(h_7727).get((n_7726 + t_7729)) * l_7730)))); r_7728.set(t0, t2);  };
                    t_7729 = t_7729 + 1;
                }
            }
            h_7727 = h_7727 + 1;
        }
        return r_7728.clone();
    }

    fn f_bl3_618_3(&self, j_4057: f64, c_4058: &Arr<f64>, a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_4058.get(0) - (l_g_fb_5.getif(j_4057) as f64)) * a_4059)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (j_4057 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_4058.get(1) - (l_g_fb_5.getif((j_4057 + 1.0)) as f64)) * a_4059)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (j_4057 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_4058.get(2) - (l_g_fb_5.getif((j_4057 + 2.0)) as f64)) * a_4059)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_sparkle_1181(&self, k_7775: &R<S9>, s_7776: &R<S6>) {
        let mut a_7777: f64 = f64::NAN;
        let mut n_7778: i64 = 0;
        let mut u_7779: f64 = f64::NAN;
        let mut c_7780: i64 = 0;
        let mut i_7781: f64 = f64::NAN;
        let mut h_7782: f64 = f64::NAN;
        let mut R_7783: Arr<f64> = <Arr<f64>>::u();
        let mut b_7784: Arr<f64> = <Arr<f64>>::u();
        let mut N_7785: i64 = 0;
        let mut h_2_10856: f64 = f64::NAN;
        let mut u_3_10859: f64 = f64::NAN;
        a_7777 = (((s_7776.wt_.r().d[8].get() + ((s_7776.wt_.r().d[0].get() * (1.0 - s_7776.cl_.get())) * 0.9)) + (s_7776.wt_.r().d[7].get() * 0.5)) * self.g_P_7163.d[6].get());
        R_7783 = self.g_G_7134.r().rv_.get();
        N_7785 = 60;
        if (a_7777 < 0.05) {
            return;
        }
        b_7784 = self.f_mix_4(&self.f_wcol_1177(4, 84.0, 54.0), &Arr::of(vec![255.0, 255.0, 255.0]), (0.75 - (0.25 * self.g_HWT_7166.r().get(1))));;
        n_7778 = 0;;
        'l1: while (n_7778 < N_7785) {
            'c1: {
                h_7782 = self.f_hsh_615_0(((n_7778 as f64) * 3.7));;
                if (h_7782 > a_7777) {
                    break 'c1;
                }
                u_7779 = ((k_7775.t_.get() * (0.9 + (0.5 * h_7782))) + (h_7782 * 17.0));;
                c_7780 = i64f(m::floor(u_7779));;
                u_7779 = (u_7779 - (c_7780 as f64));;
                i_7781 = R_7783.clone().get(i64f(m::floor((self.f_hsh_615_0((((n_7778 as f64) * 5.3) + (((c_7780 % 97) as f64) * 1.9))) * (R_7783.len() as f64)))));;
                if (!(self.g_G_7134.r().wm_.r().getif(i_7781) != 0) || (self.g_G_7134.r().br_.r().getif(i_7781) != 0)) {
                    break 'c1;
                }
                h_2_10856 = (self.g_HWT_7166.r().get(0) + ((1.0 - self.g_HWT_7166.r().get(0)) * self.f_clamp_2_0((((((self.g_HWT_7166.r().get(1) * self.g_G_7134.r().wl_.r().at(1).getf(i_7781)) + (self.g_HWT_7166.r().get(2) * self.g_G_7134.r().wl_.r().at(2).getf(i_7781))) / ((1.0 - self.g_HWT_7166.r().get(0)) + 1e-9)) * 2.2) - 0.7), 0, 1)));;
                u_3_10859 = ((m::sin((u_7779 * 3.141592653589793)) * h_2_10856) * 1.3);;
                if (u_3_10859 < 0.15) {
                    break 'c1;
                }
                self.f_bl3_618_3((i_7781 * 3.0), &b_7784, m::min(1.0, u_3_10859));
                if ((u_3_10859 > 0.9) && ((i32f(i_7781) & i32i(127)) < 127)) {
                    self.f_bl3_618_3(((i_7781 * 3.0) + 3.0), &b_7784, 0.7);
                }
            }
            n_7778 = n_7778 + 1;
        }
    }

    fn f_sm__1109_3(&self, N_7296: &Ta<f32>, x_7297: i64, y_7298: f64) -> f64 {
        let mut xi_7299: i64 = 0;
        let mut yi_7300: i64 = 0;
        let mut u_7301: i64 = 0;
        let mut v_7302: f64 = f64::NAN;
        let mut a_7303: i64 = 0;
        let mut b_7304: i64 = 0;
        let mut z_7305: i64 = 0;
        xi_7299 = x_7297;
        yi_7300 = i64f(m::floor(y_7298));
        u_7301 = (x_7297 - xi_7299);
        v_7302 = (y_7298 - (yi_7300 as f64));
        a_7303 = i32i(i32i((i32i(yi_7300) & i32i(63))) << (8 & 31));
        b_7304 = i32i(i32i((i32i((yi_7300 + 1)) & i32i(63))) << (8 & 31));
        z_7305 = (i32i((xi_7299 + 1)) & i32i(255));
        xi_7299 = (i32i(xi_7299) & i32i(255));;
        return ((((N_7296.get((a_7303 + xi_7299)) * ((1 - u_7301) as f64)) + (N_7296.get((a_7303 + z_7305)) * (u_7301 as f64))) * (1.0 - v_7302)) + (((N_7296.get((b_7304 + xi_7299)) * ((1 - u_7301) as f64)) + (N_7296.get((b_7304 + z_7305)) * (u_7301 as f64))) * v_7302));
    }

    fn f_px_20_2(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8253: i64 = 0;
        let mut y_2_8254: i64 = 0;
        let mut c_2_8255: Arr<f64> = <Arr<f64>>::u();
        x_2_8253 = x_367;;
        y_2_8254 = i64f(m::floor(y_368));;
        if (((((x_2_8253 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8253 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8254 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8254 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8255 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8254 * 128) + x_2_8253) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8255.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8255.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8255.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8255.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8255.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8255.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_waves_1178(&self, k_7731: &R<S9>, s_7732: &R<S6>) {
        let mut n_7733: i64 = 0;
        let mut q_7734: [f64; 4] = <[f64; 4]>::u();
        let mut i_7735: i64 = 0;
        let mut w_7736: f64 = f64::NAN;
        let mut A_7737: f64 = f64::NAN;
        let mut h_7738: f64 = f64::NAN;
        let mut y0_7739: f64 = f64::NAN;
        let mut j_7740: i64 = 0;
        let mut x_7741: i64 = 0;
        let mut t_7742: f64 = f64::NAN;
        let mut v_7743: f64 = f64::NAN;
        let mut c0_7744: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7745: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7746: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7747: Arr<f64> = <Arr<f64>>::u();
        let mut a_7748: f64 = f64::NAN;
        let mut b_7749: f64 = f64::NAN;
        let mut sl_7750: f64 = f64::NAN;
        let mut g_7751: i64 = 0;
        t_7742 = k_7731.t_.get();
        sl_7750 = (1.0 + (0.5 * self.g_P_7163.d[5].get()));
        n_7733 = 0;;
        'l1: while (n_7733 < self.g_WV_7214.len()) {
            'c1: {
                q_7734 = self.g_WV_7214.get(n_7733);;
                A_7737 = (((q_7734[3] * self.f_clamp_2_4((((self.g_P_7163.d[0].get() - 0.3) * 3.2) + (self.g_P_7163.d[5].get() * 0.4)), 0, 2.1)) * (1.0 - (0.8 * self.g_P_7163.d[26].get()))) * (1.0 - self.f_clamp_2_0(((self.g_HWT_7166.r().get(1) + (self.g_HWT_7166.r().get(2) * self.f_clamp_2_0(((self.g_P_7163.d[9].get() + self.g_P_7163.d[11].get()) + self.g_P_7163.d[12].get()), 0, 1))) + self.g_P_7163.d[10].get()), 0, 1)));;
                if (A_7737 < 0.35) {
                    break 'c1;
                }
                c0_7744 = self.f_wcol_1177(0, q_7734[0], q_7734[1]);;
                c1_7745 = self.f_wcol_1177(1, q_7734[0], q_7734[1]);;
                c2_7746 = self.f_wcol_1177(5, q_7734[0], q_7734[1]);;
                c3_7747 = self.f_wcol_1177(4, q_7734[0], q_7734[1]);;
                A_7737 = (A_7737 * (0.86 + (0.14 * m::sin(((t_7742 * 2.3) + ((n_7733 as f64) * 1.9))))));;
                w_7736 = (q_7734[2] * (0.8 + (0.3 * self.g_P_7163.d[0].get())));;
                i_7735 = (-(i64f(m::ceil(w_7736))));;
                'l2: while ((i_7735 as f64) <= w_7736) {
                    'c2: {
                        b_7749 = ((i_7735 as f64) / w_7736);;
                        a_7748 = (1.0 - (b_7749 * b_7749));;
                        if (a_7748 <= 0.0) {
                            break 'c2;
                        }
                        x_7741 = i64f(m::round((q_7734[0] + (i_7735 as f64))));;
                        v_7743 = self.f_sm__1109_3(&self.g_G_7134.r().nb_.get(), ((i_7735 * 15) + (n_7733 * 50)), (t_7742 * 7.0));;
                        h_7738 = (((A_7737 * (if (b_7749 < (-0.25)) { ((b_7749 + 1.0) / 0.75) } else { ((1.0 - b_7749) / 1.25) })) * (0.95 + (v_7743 * 0.45))) * 1.35);;
                        y0_7739 = (q_7734[1] + (i64f(m::round((b_7749 * (if ((i32i(n_7733) & i32i(1)) != 0) { 0.9 } else { (-0.9) })))) as f64));;
                        if (((x_7741 < 0) || (x_7741 >= 128)) || (y0_7739 > 64.0)) {
                            break 'c2;
                        }
                        j_7740 = i64f(m::round(h_7738));;
                        if (j_7740 < 1) {
                            break 'c2;
                        }
                        if (!(self.g_G_7134.r().wm_.r().geti((((i32f(m::min(63.0, y0_7739)) | i32i(0)) * 128) + x_7741)) != 0) || ((self.g_G_7134.r().m_.r().geti((((i32f(m::min(63.0, (y0_7739 - (j_7740 as f64)))) | i32i(0)) * 128) + x_7741)) == 6) && !(self.g_G_7134.r().wm_.r().geti((((i32f(m::min(63.0, (y0_7739 - (j_7740 as f64)))) | i32i(0)) * 128) + x_7741)) != 0))) {
                            break 'c2;
                        }
                        self.f_px_20_2(x_7741, (y0_7739 + 1.0), &c0_7744, (0.8 * m::min(1.0, h_7738)));
                        g_7751 = 0;
                        'l3: while (g_7751 < j_7740) {
                            self.f_px_20_2(x_7741, (y0_7739 - (g_7751 as f64)), &(if (g_7751 > (j_7740 - 2)) { (if ((v_7743 > 0.3) || (j_7740 > 2)) { c3_7747.clone() } else { c2_7746.clone() }) } else { (if (g_7751 > (j_7740 - 3)) { c2_7746.clone() } else { (if (g_7751 > 0) { c1_7745.clone() } else { c0_7744.clone() }) }) }), 0.95);
                            g_7751 = g_7751 + 1;
                        }
                        if ((j_7740 > 2) && (v_7743 > 0.56)) {
                            self.f_px_20_2((x_7741 + 1), (y0_7739 - (j_7740 as f64)), &c3_7747, 0.9);
                        }
                    }
                    i_7735 = i_7735 + 1;
                }
            }
            n_7733 = n_7733 + 1;
        }
    }

    fn f_scale__1114_1(&self, y_7335: f64) -> f64 {
        return self.f_clamp_2_1(((y_7335 - 24.0) / 38.0), 0.2, 1.05);
    }

    fn f_way_1207_0(&self, w_7968: i64, y_7969: f64) -> f64 {
        let mut o_7970: Arr<f64> = <Arr<f64>>::u();
        let mut a_7971: f64 = f64::NAN;
        let mut i_7972: i64 = 0;
        let mut i_2_10951: f64 = f64::NAN;
        o_7970 = self.g_G_7134.r().way_.r().get(w_7968);
        a_7971 = self.f_clamp_2_4((y_7969 - 36.0), 0, 28.99);
        i_7972 = i64f(m::floor(a_7971));
        i_2_10951 = (o_7970.get(i_7972) + ((o_7970.get((i_7972 + 1)) - o_7970.get(i_7972)) * (a_7971 - (i_7972 as f64))));;
        return (i_2_10951 + (((self.f_pl_1110_1(&self.g_DEEP_7147, self.f_clamp_2_0(y_7969, 34, 64)) - i_2_10951) * (1.0 - self.f_smooth01_150_2((self.g_P_7163.d[0].get() - (self.g_P_7163.d[27].get() * 0.22)), 0.12, 0.5))) * 0.85));
    }

    fn f_rollers_1179(&self, k_7752: &R<S9>) {
        let mut n_7753: i64 = 0;
        let mut u_7754: f64 = f64::NAN;
        let mut y_7755: f64 = f64::NAN;
        let mut sc_7756: f64 = f64::NAN;
        let mut w_7757: f64 = f64::NAN;
        let mut h_7758: f64 = f64::NAN;
        let mut i_7759: i64 = 0;
        let mut b_7760: f64 = f64::NAN;
        let mut x_7761: i64 = 0;
        let mut v_7762: f64 = f64::NAN;
        let mut g_7763: f64 = f64::NAN;
        let mut j_7764: i64 = 0;
        let mut y0_7765: i64 = 0;
        let mut c0_7766: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7767: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7768: Arr<f64> = <Arr<f64>>::u();
        let mut c3_7769: Arr<f64> = <Arr<f64>>::u();
        let mut p_7770: i64 = 0;
        let mut cx_7771: f64 = f64::NAN;
        let mut q_7772: i64 = 0;
        if (self.g_P_7163.d[10].get() < 0.05) {
            return;
        }
        n_7753 = 0;;
        'l1: while (n_7753 < 2) {
            'c1: {
                u_7754 = self.f_m1_619(((k_7752.t_.get() * 0.13) + ((n_7753 as f64) / 2.0)), 1);;
                y_7755 = (66.0 - (13.0 * u_7754));;
                sc_7756 = self.f_scale__1114_1(m::min(63.0, y_7755));;
                cx_7771 = (self.f_way_1207_0((if (n_7753 != 0) { 2 } else { 1 }), m::min(63.0, y_7755)) - (3.0 * sc_7756));;
                w_7757 = (((if (n_7753 != 0) { 11 } else { 14 }) as f64) * sc_7756);;
                h_7758 = (((7.6 * sc_7756) * m::min(m::min(1.0, (u_7754 * 6.0)), ((1.0 - u_7754) * 4.0))) * self.g_P_7163.d[10].get());;
                if (h_7758 < 0.8) {
                    break 'c1;
                }
                c0_7766 = self.f_wcol_1177(0, cx_7771, y_7755);;
                c1_7767 = self.f_wcol_1177(1, cx_7771, y_7755);;
                c2_7768 = self.f_wcol_1177(3, cx_7771, y_7755);;
                c3_7769 = self.f_mix_4(&self.f_wcol_1177(4, cx_7771, y_7755), &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 - (0.2 * self.g_P_7163.d[31].get())));;
                i_7759 = (-(i64f(m::ceil(w_7757))));;
                'l2: while ((i_7759 as f64) <= w_7757) {
                    'c2: {
                        b_7760 = ((i_7759 as f64) / w_7757);;
                        v_7762 = self.f_sm__1109_3(&self.g_G_7134.r().nb_.get(), ((i_7759 * 3) + (n_7753 * 60)), (k_7752.t_.get() * 2.5));;
                        g_7763 = ((h_7758 * (if (b_7760 < (-0.55)) { m::max(0.0, ((b_7760 + 1.0) / 0.45)) } else { m::pow(((1.0 - b_7760) / 1.55), 1.7) })) * (0.85 + (v_7762 * 0.3)));;
                        j_7764 = i64f(m::round(g_7763));;
                        if (j_7764 < 1) {
                            break 'c2;
                        }
                        x_7761 = i64f(m::round((cx_7771 + (i_7759 as f64))));;
                        y0_7765 = i64f(m::round((y_7755 - ((b_7760 * 3.4) * sc_7756))));;
                        if (((x_7761 < 0) || (x_7761 >= 128)) || (y0_7765 > 66)) {
                            break 'c2;
                        }
                        p_7770 = ((63.min(y0_7765) * 128) + x_7761);;
                        if (!(self.g_G_7134.r().wm_.r().geti(p_7770) != 0) || (self.g_G_7134.r().stn_.r().geti(p_7770) >= 0)) {
                            break 'c2;
                        }
                        q_7772 = 0;
                        'l3: while (q_7772 < j_7764) {
                            self.f_px_20_0(x_7761, (y0_7765 - q_7772), &(if (q_7772 >= (j_7764 - 2)) { c3_7769.clone() } else { (if (q_7772 == (j_7764 - 3)) { c2_7768.clone() } else { c1_7767.clone() }) }), f64::NAN);
                            q_7772 = q_7772 + 1;
                        }
                        if (((b_7760 < (-0.2)) && (v_7762 > 0.5)) && ((i32i(i_7759) & i32i(3)) < 2)) {
                            self.f_px_20_0((x_7761 + 2), ((y0_7765 - j_7764) - 1), &c3_7769, 0.85);
                        }
                    }
                    i_7759 = i_7759 + 1;
                }
            }
            n_7753 = n_7753 + 1;
        }
    }

    fn f_lit_1143_2(&self, c_7468: [f64; 3], L_7469: [f64; 3], bo_7470: f64) -> [f64; 3] {
        let mut r_7471: [f64; 3] = <[f64; 3]>::u();
        let mut i_7472: i64 = 0;
        let mut j_7473: i64 = 0;
        let mut m_7474: f64 = f64::NAN;
        let mut w_7475: f64 = f64::NAN;
        let mut l_7476: f64 = f64::NAN;
        let mut u_7477: f64 = f64::NAN;
        let mut q_7478: f64 = f64::NAN;
        let mut j_3_10729: i64 = 0;
        r_7471 = [1e-7, 1e-7, 1e-7];
        m_7474 = (((c_7468[0] * 0.3) + (c_7468[1] * 0.55)) + (c_7468[2] * 0.15));
        i_7472 = 0;;
        'l1: while (i_7472 < 3) {
            'c1: {
                w_7475 = self.g_HWT_7166.r().get(i_7472);;
                if (w_7475 < 0.001) {
                    break 'c1;
                }
                l_7476 = vg(&L_7469, i_7472);;
                q_7478 = (if (i_7472 != 0) { 0.74 } else { 0.97 });;
                j_7473 = 0;;
                'l2: while (j_7473 < 3) {
                    u_7477 = ((vg(&c_7468, j_7473) * q_7478) + (m_7474 * (1.0 - q_7478)));;
                    { let t0 = j_7473; let t1 = vg(&r_7471, t0); let t2 = (t1 + (((w_7475 * u_7477) * (((self.g_SK_7164.r().at(i_7472).at(3).get(j_7473) * (1.0 - l_7476)) * (if (i_7472 != 0) { { let t3 = bo_7470; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7164.r().at(i_7472).at(4).get(j_7473) * l_7476))) / 255.0)); r_7471[t0 as usize] = t2;  };
                    j_7473 = j_7473 + 1;
                }
            }
            i_7472 = i_7472 + 1;
        }
        j_3_10729 = 0;;
        'l3: while (j_3_10729 < 3) {
            r_7471[j_3_10729 as usize] = m::min(255.0, vg(&r_7471, j_3_10729));;
            j_3_10729 = j_3_10729 + 1;
        }
        return r_7471;
    }

    fn f_white_1144_0(&self, L_7479: [f64; 3], lean_7480: f64) -> Arr<f64> {
        let mut c_7481: [f64; 3] = <[f64; 3]>::u();
        let mut m_7482: f64 = f64::NAN;
        let mut l_7483: f64 = f64::NAN;
        c_7481 = self.f_lit_1143_2([255.0, 255.0, 255.0], L_7479, f64::NAN);
        m_7482 = m::max(m::max(c_7481[0], c_7481[1]), c_7481[2]);
        l_7483 = (if lean_7480.is_nan() { 0.6 } else { lean_7480 });
        return Arr::<f64>::of(vec![(m_7482 + ((c_7481[0] - m_7482) * l_7483)), (m_7482 + ((c_7481[1] - m_7482) * l_7483)), (m_7482 + ((c_7481[2] - m_7482) * l_7483))]);
    }

    fn f_wet_1180_0(&self, x_7773: i64, y_7774: i64) -> i64 {
        let mut x_2_10854: i64 = 0;
        let mut y_2_10855: i64 = 0;
        x_2_10854 = x_7773;;
        y_2_10855 = y_7774;;
        return (if (((((x_2_10854 >= 0) && (x_2_10854 < 128)) && (y_2_10855 > 35)) && (y_2_10855 < 64)) && (self.g_G_7134.r().wm_.r().geti(((y_2_10855 * 128) + x_2_10854)) != 0)) { 1 } else { 0 });
    }

    fn f_way_1207_1(&self, w_7968: f64, y_7969: f64) -> f64 {
        let mut o_7970: Arr<f64> = <Arr<f64>>::u();
        let mut a_7971: f64 = f64::NAN;
        let mut i_7972: i64 = 0;
        let mut i_2_10951: f64 = f64::NAN;
        o_7970 = self.g_G_7134.r().way_.r().getf(w_7968);
        a_7971 = self.f_clamp_2_4((y_7969 - 36.0), 0, 28.99);
        i_7972 = i64f(m::floor(a_7971));
        i_2_10951 = (o_7970.get(i_7972) + ((o_7970.get((i_7972 + 1)) - o_7970.get(i_7972)) * (a_7971 - (i_7972 as f64))));;
        return (i_2_10951 + (((self.f_pl_1110_1(&self.g_DEEP_7147, self.f_clamp_2_0(y_7969, 34, 64)) - i_2_10951) * (1.0 - self.f_smooth01_150_2((self.g_P_7163.d[0].get() - (self.g_P_7163.d[27].get() * 0.22)), 0.12, 0.5))) * 0.85));
    }

    fn f_wet_1180_1(&self, x_7773: f64, y_7774: f64) -> i64 {
        let mut x_2_10854: i64 = 0;
        let mut y_2_10855: i64 = 0;
        x_2_10854 = i64f(m::floor(x_7773));;
        y_2_10855 = i64f(m::floor(y_7774));;
        return (if (((((x_2_10854 >= 0) && (x_2_10854 < 128)) && (y_2_10855 > 35)) && (y_2_10855 < 64)) && (self.g_G_7134.r().wm_.r().geti(((y_2_10855 * 128) + x_2_10854)) != 0)) { 1 } else { 0 });
    }

    fn f_hailraft_1184(&self, k_7813: &R<S9>, s_7814: &R<S6>) {
        let mut a_7815: f64 = f64::NAN;
        let mut n_7816: i64 = 0;
        let mut i_7817: i64 = 0;
        let mut j_7818: i64 = 0;
        let mut q_7819: [f64; 4] = <[f64; 4]>::u();
        let mut x_7820: i64 = 0;
        let mut y_7821: i64 = 0;
        let mut h_7822: f64 = f64::NAN;
        let mut c_7823: Arr<f64> = <Arr<f64>>::u();
        let mut d_7824: Arr<f64> = <Arr<f64>>::u();
        let mut D_7825: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut sc_7826: f64 = f64::NAN;
        let mut w_7827: f64 = f64::NAN;
        let mut u_7828: f64 = f64::NAN;
        let mut v_7829: f64 = f64::NAN;
        let mut n_2_10879: i64 = 0;
        let mut q_3_10881: R<S17> = <R<S17>>::u();
        let mut j_3_10883: i64 = 0;
        let mut i_3_10885: i64 = 0;
        let mut x_3_10887: f64 = f64::NAN;
        let mut y_3_10889: f64 = f64::NAN;
        let mut h_3_10891: f64 = f64::NAN;
        a_7815 = (self.g_P_7163.d[21].get() * self.f_clamp_2_0((1.3 - self.g_P_7163.d[2].get()), 0, 1));
        if (a_7815 < 0.04) {
            return;
        }
        c_7823 = self.f_mix_4(&self.f_white_1144_0([1.0, 0.8, 1.0], 0.35), &Arr::of(vec![255.0, 255.0, 255.0]), 0.25);;
        d_7824 = self.f_mix_4(&c_7823, &self.f_wcol_1177(1, 82.0, 54.0), 0.4);;
        n_7816 = 0;;
        'l1: while (n_7816 < self.g_HEAP_7223.len()) {
            q_7819 = self.g_HEAP_7223.get(n_7816);;
            j_7818 = (-3);;
            'l2: while (j_7818 <= 3) {
                i_7817 = (-10);;
                'l3: while (i_7817 <= 10) {
                    x_7820 = i64f(m::round((q_7819[0] + (i_7817 as f64))));;
                    y_7821 = i64f(m::round((q_7819[1] + (j_7818 as f64))));;
                    h_7822 = (((((i_7817 * i_7817) as f64) / (q_7819[2] * q_7819[2])) + (((j_7818 * j_7818) as f64) / (q_7819[3] * q_7819[3]))) + ((self.f_hsh_615_0((((x_7820 as f64) * 7.1) + ((y_7821 as f64) * 13.7))) - 0.5) * 0.9));;
                    if ((h_7822 < (a_7815 * 1.05)) && (self.f_wet_1180_0(x_7820, y_7821) != 0)) {
                        self.f_px_20_0(x_7820, y_7821, &(if (self.f_hsh_615_0((((x_7820 as f64) * 3.3) + ((y_7821 as f64) * 5.9))) > 0.32) { c_7823.clone() } else { d_7824.clone() }), f64::NAN);
                    }
                    i_7817 = i_7817 + 1;
                }
                j_7818 = j_7818 + 1;
            }
            n_7816 = n_7816 + 1;
        }
        D_7825 = { let t0 = s_7814.hr__.get(); if t0.some() { t0 } else { {  let t1 = Arr::of([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0].to_vec()).map(|b0_: f64, b1_: i64| -> R<S17> { let mut i_7830: f64 = b0_;         return R::new(S17 { y_: Cell::new((38.001 + (i_7830 * 3.6))), w_: Cell::new(((i_7830 * 2.0) % 5.0)), n_: Cell::new(i_7830) });
 }); s_7814.hr__.set(t1.clone()); t1 } } };;
        n_2_10879 = 0;;
        'l4: while (n_2_10879 < 8) {
            'c4: {
                q_3_10881 = D_7825.get(n_2_10879);;
                sc_7826 = self.f_scale__1114_1(q_3_10881.y_.get());;
                {  let t2 = q_3_10881.y_.get(); let t3 = (t2 + ((k_7813.dt_.get() * (3.0 + (9.0 * self.g_P_7163.d[0].get()))) * sc_7826)); q_3_10881.y_.set(t3);  };
                if (q_3_10881.y_.get() > 68.0) {
                    q_3_10881.y_.set(37.0);;
                    q_3_10881.w_.set(((q_3_10881.w_.get() + 1.0) % 5.0));;
                }
                if (((n_2_10879 as f64) / 8.0) > a_7815) {
                    break 'c4;
                }
                w_7827 = self.f_way_1207_1(q_3_10881.w_.get(), m::min(64.0, q_3_10881.y_.get()));;
                j_3_10883 = (-3);;
                'l5: while (j_3_10883 <= 3) {
                    i_3_10885 = (-8);;
                    'l6: while (i_3_10885 <= 8) {
                        'c6: {
                            h_3_10891 = self.f_hsh_615_0(((((i_3_10885 as f64) * 3.7) + ((j_3_10883 as f64) * 9.1)) + ((n_2_10879 * 11) as f64)));;
                            u_7828 = ((i_3_10885 as f64) / (7.5 * sc_7826));;
                            v_7829 = (((j_3_10883 as f64) / (2.6 * sc_7826)) + (m::sin(((((i_3_10885 as f64) * 0.5) + (n_2_10879 as f64)) + (k_7813.t_.get() * 0.5))) * 0.25));;
                            if ((((u_7828 * u_7828) + (v_7829 * v_7829)) + (h_3_10891 * 0.7)) > 1.15) {
                                break 'c6;
                            }
                            x_3_10887 = ((w_7827 + (i_3_10885 as f64)) + (((((n_2_10879 % 3) - 1) * 3) as f64) * sc_7826));;
                            y_3_10889 = (q_3_10881.y_.get() + (j_3_10883 as f64));;
                            if (self.f_wet_1180_1(x_3_10887, y_3_10889) != 0) {
                                self.f_px_20_1(x_3_10887, y_3_10889, &(if (h_3_10891 > 0.42) { d_7824.clone() } else { c_7823.clone() }), f64::NAN);
                            }
                        }
                        i_3_10885 = i_3_10885 + 1;
                    }
                    j_3_10883 = j_3_10883 + 1;
                }
            }
            n_2_10879 = n_2_10879 + 1;
        }
    }

    fn f_plates_1186(&self, k_7831: &R<S9>, s_7832: &R<S6>) {
        let mut a_7833: f64 = f64::NAN;
        let mut n_7834: i64 = 0;
        let mut q_7835: R<S18> = <R<S18>>::u();
        let mut D_7836: Arr<R<S18>> = <Arr<R<S18>>>::u();
        let mut sc_7837: f64 = f64::NAN;
        let mut x_7838: f64 = f64::NAN;
        let mut y_7839: f64 = f64::NAN;
        let mut i_7840: i64 = 0;
        let mut j_7841: i64 = 0;
        let mut r_7842: f64 = f64::NAN;
        let mut c_7843: Arr<f64> = <Arr<f64>>::u();
        let mut d_7844: Arr<f64> = <Arr<f64>>::u();
        let mut e_7845: Arr<f64> = <Arr<f64>>::u();
        let mut g_7846: f64 = f64::NAN;
        let mut u_7847: f64 = f64::NAN;
        let mut v_7848: f64 = f64::NAN;
        let mut an_7849: f64 = f64::NAN;
        a_7833 = self.g_P_7163.d[22].get();
        if (a_7833 < 0.05) {
            return;
        }
        c_7843 = self.f_lit_1143_1(&self.f_C_1(&Arr::of(vec![212.0, 236.0, 244.0])), [0.95, 0.6, 0.85], f64::NAN);;
        d_7844 = self.f_lit_1143_1(&self.f_C_1(&Arr::of(vec![255.0, 255.0, 255.0])), [1.0, 0.9, 1.0], f64::NAN);;
        e_7845 = self.f_lit_1143_1(&self.f_C_1(&Arr::of(vec![124.0, 172.0, 200.0])), [0.8, 0.3, 0.45], f64::NAN);;
        D_7836 = { let t0 = s_7832.pl__.get(); if t0.some() { t0 } else { {  let t1 = Arr::of([0.0, 1.0, 2.0, 3.0, 4.0, 5.0].to_vec()).map(|b0_: f64, b1_: i64| -> R<S18> { let mut i_7850: f64 = b0_;         return R::new(S18 { y_: Cell::new((40.001 + (i_7850 * 4.9))), w_: Cell::new((((i_7850 * 3.0) + 1.0) % 5.0)), n_: Cell::new(i_7850) });
 }); s_7832.pl__.set(t1.clone()); t1 } } };;
        let _ = D_7836.clone().sort(|b0_: R<S18>, b1_: R<S18>| -> f64 { let mut a_7851: R<S18> = b0_; let mut b_7852: R<S18> = b1_;         return (a_7851.y_.get() - b_7852.y_.get());
 });
        n_7834 = 0;;
        'l1: while (n_7834 < 6) {
            'c1: {
                q_7835 = D_7836.get(n_7834);;
                sc_7837 = self.f_scale__1114_1(q_7835.y_.get());;
                {  let t2 = q_7835.y_.get(); let t3 = (t2 + ((k_7831.dt_.get() * (2.4 + (8.0 * self.g_P_7163.d[0].get()))) * sc_7837)); q_7835.y_.set(t3);  };
                if (q_7835.y_.get() > 69.0) {
                    q_7835.y_.set(37.0);;
                    q_7835.w_.set(((q_7835.w_.get() + 2.0) % 5.0));;
                }
                if ((q_7835.n_.get() / 6.0) > (a_7833 * 1.1)) {
                    break 'c1;
                }
                x_7838 = (self.f_way_1207_1(q_7835.w_.get(), m::min(64.0, q_7835.y_.get())) + (vgf(&([-13.0, 5.0, -4.0, 9.0, -18.0, 1.0]), q_7835.n_.get()) * sc_7837));;
                y_7839 = q_7835.y_.get();;
                r_7842 = ((4.4 + (1.8 * self.f_hsh_615_0((q_7835.n_.get() * 3.0)))) * sc_7837);;
                an_7849 = ((k_7831.t_.get() * (if ((i32f(q_7835.n_.get()) & i32i(1)) != 0) { 0.4 } else { (-0.32) })) + q_7835.n_.get());;
                j_7841 = (-(i64f(m::ceil(r_7842))));;
                'l2: while (j_7841 <= i64f(m::ceil(r_7842))) {
                    i_7840 = (-(i64f(m::ceil((r_7842 * 1.2)))));;
                    'l3: while (i_7840 <= i64f(m::ceil((r_7842 * 1.2)))) {
                        u_7847 = ((((i_7840 as f64) * m::cos(an_7849)) + (((j_7841 as f64) * 1.9) * m::sin(an_7849))) / r_7842);;
                        v_7848 = (((((-i_7840) as f64) * m::sin(an_7849)) + (((j_7841 as f64) * 1.9) * m::cos(an_7849))) / r_7842);;
                        g_7846 = m::max(m::max(m::abs(u_7847), m::abs(((u_7847 * 0.5) + (v_7848 * 0.95)))), m::abs(((u_7847 * 0.5) - (v_7848 * 0.7))));;
                        if ((g_7846 < 1.0) && (self.f_wet_1180_1((x_7838 + (i_7840 as f64)), (y_7839 + (j_7841 as f64))) != 0)) {
                            self.f_px_20_1((x_7838 + (i_7840 as f64)), (y_7839 + (j_7841 as f64)), &(if (g_7846 > 0.72) { d_7844.clone() } else { c_7843.clone() }), f64::NAN);
                            if (((j_7841 > 0) && (g_7846 > 0.6)) && (self.f_wet_1180_1((x_7838 + (i_7840 as f64)), ((y_7839 + (j_7841 as f64)) + 1.0)) != 0)) {
                                self.f_px_20_1((x_7838 + (i_7840 as f64)), ((y_7839 + (j_7841 as f64)) + 1.0), &e_7845, 0.9);
                            }
                        }
                        i_7840 = i_7840 + 1;
                    }
                    j_7841 = j_7841 + 1;
                }
            }
            n_7834 = n_7834 + 1;
        }
    }

    fn f_sc__1206(&self, y_7967: f64) -> f64 {
        return self.f_scale__1114_1(y_7967);
    }

    fn f_floeAt_1208(&self, x_7973: f64, y_7974: f64, w_7975: i64, h_7976: i64, tilt_7977: f64, n_7978: i64, dirt_7979: bool, calm_7980: bool) {
        let mut a_7981: i64 = 0;
        let mut i_7982: i64 = 0;
        let mut c_7983: Arr<f64> = <Arr<f64>>::u();
        let mut d_7984: Arr<f64> = <Arr<f64>>::u();
        let mut e_7985: Arr<f64> = <Arr<f64>>::u();
        let mut t_7986: i64 = 0;
        let mut g_7987: i64 = 0;
        let mut x_2_10952: i64 = 0;
        let mut y_2_10953: i64 = 0;
        c_7983 = self.f_lit_1143_1(&self.f_C_1(&(if dirt_7979 { Arr::of(vec![212.0, 200.0, 192.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) })), [0.97, 0.75, 0.9], f64::NAN);
        d_7984 = self.f_lit_1143_1(&self.f_C_1(&(if dirt_7979 { Arr::of(vec![160.0, 148.0, 152.0]) } else { Arr::of(vec![140.0, 200.0, 236.0]) })), [0.95, 0.35, 0.55], f64::NAN);
        e_7985 = self.f_wcol_1177(4, x_7973, y_7974);
        x_2_10952 = i64f(m::round(x_7973));;
        y_2_10953 = i64f(m::round(y_7974));;
        i_7982 = (-w_7975);;
        'l1: while (i_7982 <= w_7975) {
            t_7986 = ((h_7976 - (if (i_7982.abs() > (w_7975 - 1)) { 1 } else { 0 })) - (if ((self.f_hsh_615_1(((n_7978 * 3) + i_7982)) > 0.7) && (w_7975 > 1)) { 1 } else { 0 }));;
            a_7981 = i64f(m::round(((i_7982 as f64) * tilt_7977)));;
            g_7987 = 0;
            'l2: while (g_7987 < t_7986) {
                self.f_px_20_0((x_2_10952 + i_7982), ((y_2_10953 - g_7987) + a_7981), &(if ((g_7987 == (t_7986 - 1)) || ((i_7982 as f64) < (((-w_7975) as f64) * 0.3))) { c_7983.clone() } else { d_7984.clone() }), f64::NAN);
                g_7987 = g_7987 + 1;
            }
            if (t_7986 < 1) {
                self.f_px_20_0((x_2_10952 + i_7982), (y_2_10953 + a_7981), &c_7983, f64::NAN);
            }
            i_7982 = i_7982 + 1;
        }
        if calm_7980 {
            return;
        }
        self.f_px_20_0(((x_2_10952 - w_7975) - 1), (y_2_10953 + 1), &e_7985, 0.8);
        self.f_px_20_0(((x_2_10952 + w_7975) + 1), (y_2_10953 + 1), &e_7985, 0.8);
        if (w_7975 > 1) {
            self.f_px_20_0(x_2_10952, (y_2_10953 + 1), &e_7985, 0.6);
        }
    }

    fn f_drift_1209(&self, k_7988: &R<S9>, s_7989: &R<S6>) {
        let mut D_7990: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut i_7991: i64 = 0;
        let mut q_7992: R<S19> = <R<S19>>::u();
        let mut x_7993: f64 = f64::NAN;
        let mut sc_7994: f64 = f64::NAN;
        let mut j_7995: f64 = f64::NAN;
        let mut w_7996: i64 = 0;
        let mut v_7997: f64 = f64::NAN;
        let mut a_7998: f64 = f64::NAN;
        let mut up_7999: f64 = f64::NAN;
        let mut i_2_10957: i64 = 0;
        let mut x_3_10962: f64 = f64::NAN;
        let mut j_3_10964: f64 = f64::NAN;
        D_7990 = { let t0 = s_7989.dr_.get(); if t0.some() { t0 } else { {  let t1 = Arr::of([0.0, 1.0, 2.0, 3.0, 4.0, 5.0].to_vec()).map(|b0_: f64, b1_: i64| -> R<S19> { let mut i_8000: f64 = b0_;         return R::new(S19 { y_: Cell::new((38.001 + (i_8000 * 4.7))), w_: Cell::new(((i_8000 * 3.0) % 5.0)), z_: Cell::new((0.8 + (self.f_hsh_615_0((i_8000 * 7.0)) * 0.5))) });
 }); s_7989.dr_.set(t1.clone()); t1 } } };
        up_7999 = m::min(1.0, ((self.g_P_7163.d[0].get() * 0.8) + 0.2));
        i_7991 = 0;;
        'l1: while (i_7991 < 6) {
            'c1: {
                q_7992 = D_7990.get(i_7991);;
                sc_7994 = self.f_sc__1206(q_7992.y_.get());;
                v_7997 = ((((7.0 + (12.0 * self.g_P_7163.d[0].get())) - (5.0 * self.g_P_7163.d[30].get())) * m::pow(sc_7994, 1.25)) * (if ((q_7992.w_.get() == 0.0) || (q_7992.w_.get() == 4.0)) { 0.75 } else { 1.0 }));;
                if (m::abs((q_7992.y_.get() - 47.5)) < 2.0) {
                    v_7997 = (v_7997 * 1.8);;
                }
                if ((s_7989.sura_.get() > 0.1) && (m::abs((q_7992.y_.get() - s_7989.sury_.get())) < 4.0)) {
                    v_7997 = (v_7997 * 1.5);;
                }
                {  let t2 = q_7992.y_.get(); let t3 = (t2 + (k_7988.dt_.get() * v_7997)); q_7992.y_.set(t3);  };
                if (q_7992.y_.get() > 68.0) {
                    q_7992.y_.set(36.5);;
                    q_7992.w_.set((((q_7992.w_.get() + 2.0) + ((i32i(i_7991) & i32i(1)) as f64)) % 5.0));;
                    {  let t4 = (0.75 + (self.f_hsh_615_1(((i_7991 * 3) + i64f(m::floor(k_7988.t_.get())))) * 0.55)); q_7992.z_.set(t4); };
                }
                x_7993 = self.f_way_1207_1(q_7992.w_.get(), m::min(64.0, q_7992.y_.get()));;
                if (((self.g_P_7163.d[26].get() > 0.2) && !(self.f_wet_1180_1(x_7993, m::min(63.0, q_7992.y_.get())) != 0)) || (((i_7991 as f64) / 6.0) >= ((1.3 - (1.4 * self.g_P_7163.d[26].get())) - (0.6 * self.g_P_7163.d[22].get())))) {
                    break 'c1;
                }
                j_7995 = (q_7992.y_.get() + ((m::sin(((k_7988.t_.get() * 3.0) + ((i_7991 as f64) * 1.7))) * 0.8) * sc_7994));;
                if (m::abs((q_7992.y_.get() - 48.0)) < 1.5) {
                    j_7995 = (j_7995 + 0.6);;
                }
                w_7996 = i64f(m::round(((3.0 * sc_7994) * q_7992.z_.get())));;
                self.f_floeAt_1208(x_7993, j_7995, w_7996, (if (w_7996 > 1) { 2 } else { 1 }), (m::sin(((k_7988.t_.get() * 1.8) + (i_7991 as f64))) * 0.22), (i_7991 * 5), (self.g_P_7163.d[2].get() > 0.5), false);
            }
            i_7991 = i_7991 + 1;
        }
        i_2_10957 = 0;;
        'l2: while (i_2_10957 < 3) {
            'c2: {
                a_7998 = ((k_7988.t_.get() * 0.32) + ((i_2_10957 as f64) * 2.2));;
                x_3_10962 = (55.5 + (m::cos(a_7998) * (5.4 - ((i_2_10957 as f64) * 0.7))));;
                j_3_10964 = (55.4 + (m::sin(a_7998) * (2.0 - ((i_2_10957 as f64) * 0.3))));;
                if !(self.g_G_7134.r().wm_.r().geti(((i64f(m::round(j_3_10964)) * 128) + i64f(m::round(x_3_10962)))) != 0) {
                    break 'c2;
                }
                self.f_floeAt_1208(x_3_10962, j_3_10964, (if (i_2_10957 == 1) { 2 } else { 1 }), (if (i_2_10957 == 1) { 2 } else { 1 }), 0.0, (40 + i_2_10957), (self.g_P_7163.d[2].get() > 0.5), true);
            }
            i_2_10957 = i_2_10957 + 1;
        }
    }

    fn f_lit_1143_3(&self, c_7468: [f64; 3], L_7469: [f64; 3], bo_7470: f64) -> Arr<f64> {
        let mut r_7471: Arr<f64> = <Arr<f64>>::u();
        let mut i_7472: i64 = 0;
        let mut j_7473: i64 = 0;
        let mut m_7474: f64 = f64::NAN;
        let mut w_7475: f64 = f64::NAN;
        let mut l_7476: f64 = f64::NAN;
        let mut u_7477: f64 = f64::NAN;
        let mut q_7478: f64 = f64::NAN;
        let mut j_3_10729: i64 = 0;
        r_7471 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7474 = (((c_7468[0] * 0.3) + (c_7468[1] * 0.55)) + (c_7468[2] * 0.15));
        i_7472 = 0;;
        'l1: while (i_7472 < 3) {
            'c1: {
                w_7475 = self.g_HWT_7166.r().get(i_7472);;
                if (w_7475 < 0.001) {
                    break 'c1;
                }
                l_7476 = vg(&L_7469, i_7472);;
                q_7478 = (if (i_7472 != 0) { 0.74 } else { 0.97 });;
                j_7473 = 0;;
                'l2: while (j_7473 < 3) {
                    u_7477 = ((vg(&c_7468, j_7473) * q_7478) + (m_7474 * (1.0 - q_7478)));;
                    { let t0 = j_7473; let t1 = r_7471.get(t0); let t2 = (t1 + (((w_7475 * u_7477) * (((self.g_SK_7164.r().at(i_7472).at(3).get(j_7473) * (1.0 - l_7476)) * (if (i_7472 != 0) { { let t3 = bo_7470; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7164.r().at(i_7472).at(4).get(j_7473) * l_7476))) / 255.0)); r_7471.set(t0, t2);  };
                    j_7473 = j_7473 + 1;
                }
            }
            i_7472 = i_7472 + 1;
        }
        j_3_10729 = 0;;
        'l3: while (j_3_10729 < 3) {
            r_7471.set(j_3_10729, m::min(255.0, r_7471.get(j_3_10729)));;
            j_3_10729 = j_3_10729 + 1;
        }
        return r_7471.clone();
    }

    fn f_block_1213(&self, x_8011: f64, y_8012: f64, w_8013: i64, h_8014: i64, n_8015: i64) {
        let mut c_8016: Arr<f64> = <Arr<f64>>::u();
        let mut d_8017: Arr<f64> = <Arr<f64>>::u();
        let mut i_8018: i64 = 0;
        let mut j_8019: i64 = 0;
        c_8016 = self.f_lit_1143_3(self.g_MT_7128.at(10).d_.r().get(4), [0.97, 0.6, 0.92], f64::NAN);
        d_8017 = self.f_lit_1143_1(&self.f_C_1(&Arr::of(vec![140.0, 184.0, 232.0])), [0.95, 0.3, 0.5], f64::NAN);
        j_8019 = 0;;
        'l1: while (j_8019 < h_8014) {
            i_8018 = 0;;
            'l2: while (i_8018 < w_8013) {
                'c2: {
                    if ((((j_8019 == 0) || (j_8019 == (h_8014 - 1))) && ((i_8018 == 0) || (i_8018 == (w_8013 - 1)))) && (self.f_hsh_615_1(((n_8015 + i_8018) + (j_8019 * 3))) > 0.35)) {
                        break 'c2;
                    }
                    self.f_px_20_1((x_8011 + (i_8018 as f64)), (y_8012 - (j_8019 as f64)), &(if ((j_8019 > (h_8014 - 2)) || ((i_8018 as f64) < ((w_8013 as f64) * 0.35))) { c_8016.clone() } else { d_8017.clone() }), f64::NAN);
                }
                i_8018 = i_8018 + 1;
            }
            j_8019 = j_8019 + 1;
        }
    }

    fn f_splash_1214(&self, x_8020: i64, y_8021: i64, u_8022: f64, R_8023: i64, n_8024: i64) {
        let mut j_8025: i64 = 0;
        let mut a_8026: f64 = f64::NAN;
        let mut c_8027: Arr<f64> = <Arr<f64>>::u();
        let mut X_8028: f64 = f64::NAN;
        let mut Y_8029: f64 = f64::NAN;
        let mut h_8030: f64 = f64::NAN;
        if ((u_8022 <= 0.0) || (u_8022 >= 1.0)) {
            return;
        }
        c_8027 = self.f_wcol_1177(4, (x_8020 as f64), (y_8021 as f64));;
        j_8025 = 0;;
        'l1: while (j_8025 < n_8024) {
            'c1: {
                h_8030 = self.f_hsh_615_0((((j_8025 as f64) * 5.3) + (x_8020 as f64)));;
                a_8026 = ((((j_8025 as f64) / ((n_8024 - 1) as f64)) * 2.0) - 1.0);;
                X_8028 = (((x_8020 as f64) + ((a_8026 * (R_8023 as f64)) * (0.35 + u_8022))) + ((h_8030 - 0.5) * 2.0));;
                Y_8029 = ((y_8021 as f64) - (((((((R_8023 as f64) * (1.5 - (m::abs(a_8026) * 0.7))) * (0.6 + (0.6 * h_8030))) * 4.0) * u_8022) * (1.0 - u_8022)) * 0.9));;
                if (u_8022 > (0.55 + (0.4 * h_8030))) {
                    break 'c1;
                }
                self.f_px_20_1(X_8028, Y_8029, &c_8027, f64::NAN);
                self.f_px_20_1(X_8028, (Y_8029 + 1.0), &c_8027, 0.9);
                if (h_8030 > 0.4) {
                    self.f_px_20_1((X_8028 + 1.0), (Y_8029 + 1.0), &c_8027, 0.8);
                }
                if (u_8022 < 0.5) {
                    self.f_px_20_1(X_8028, (Y_8029 + 2.0), &c_8027, 0.7);
                }
            }
            j_8025 = j_8025 + 1;
        }
    }

    fn f_calve_1215(&self, k_8031: &R<S9>, s_8032: &R<S6>, t_8033: f64) {
        let mut u_8034: f64 = f64::NAN;
        let mut y_8035: f64 = f64::NAN;
        let mut i_8036: i64 = 0;
        let mut q_8037: f64 = f64::NAN;
        let mut c_8038: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_10973: i64 = 0;
        let mut i_2_10974: i64 = 0;
        let mut y_3_10976: f64 = f64::NAN;
        let mut y_4_10977: f64 = f64::NAN;
        let mut u_3_10979: f64 = f64::NAN;
        let mut u_4_10980: f64 = f64::NAN;
        c_8038 = self.f_lit_1143_1(&self.f_C_1(&Arr::of(vec![64.0, 156.0, 224.0])), [0.95, 0.2, 0.4], f64::NAN);;
        q_8037 = (1.0 - self.f_smooth01_150_0(t_8033, 7, 11));;
        i_8036 = 0;;
        'l1: while (i_8036 < 8) {
            y_8035 = vg(&([28.0, 26.0, 25.0, 25.0, 26.0, 26.0, 27.0, 29.0]), i_8036);;
            self.f_px_20_2((81 + i_8036), y_8035, &c_8038, (q_8037 * self.f_smooth01_150_2(t_8033, 0.05, 0.4)));
            u_8034 = (y_8035 + 1.0);;
            'l2: while ((u_8034 < 31.0) && !(self.g_G_7134.r().m_.r().getif((((u_8034 * 128.0) + 81.0) + (i_8036 as f64))) == 18)) {
                self.f_px_20_2((81 + i_8036), u_8034, &c_8038, (q_8037 * self.f_smooth01_150_2(t_8033, 0.5, 0.7)));
                u_8034 = u_8034 + 1.0;
            }
            i_8036 = i_8036 + 1;
        }
        if (t_8033 < 1.15) {
            u_3_10979 = m::max(0.0, (t_8033 - 0.45));;
            y_3_10976 = (29.0 + ((u_3_10979 * u_3_10979) * 17.0));;
            if (y_3_10976 < 38.0) {
                self.f_block_1213(82.0, y_3_10976, 6, 4, 3);
            }
        }
        self.f_splash_1214(85, 37, ((t_8033 - 1.05) / 1.1), 6, 13);
        self.f_splash_1214(82, 38, ((t_8033 - 1.3) / 1.2), 4, 9);
        if (t_8033 > 1.6) {
            i_2_10974 = 0;;
            'l3: while (i_2_10974 < 3) {
                'c3: {
                    u_4_10980 = ((t_8033 - 1.6) - ((i_2_10974 as f64) * 0.5));;
                    if (u_4_10980 < 0.0) {
                        break 'c3;
                    }
                    y_4_10977 = ((37.0 + (2.2 * u_4_10980)) + ((0.42 * u_4_10980) * u_4_10980));;
                    if (y_4_10977 > 68.0) {
                        break 'c3;
                    }
                    q_2_10973 = 1.max(i64f(m::round((((if (i_2_10974 != 0) { 3 } else { 5 }) as f64) * self.f_sc__1206(y_4_10977)))));;
                    self.f_floeAt_1208(self.f_way_1207_1(vg(&([2.0, 1.0, 3.0]), i_2_10974), m::min(64.0, y_4_10977)), (((y_4_10977 + (m::sin(((t_8033 * 4.0) + (i_2_10974 as f64))) * 0.6)) + 1.0) - self.f_smooth01_150_4(u_4_10980, 0, 0.6)), q_2_10973, (if (q_2_10973 > 3) { 4 } else { (if (q_2_10973 > 1) { 3 } else { 2 }) }), (m::sin(((t_8033 * 2.2) + ((i_2_10974 * 2) as f64))) * 0.24), (20 + i_2_10974), (self.g_P_7163.d[2].get() > 0.5), false);
                }
                i_2_10974 = i_2_10974 + 1;
            }
        }
    }

    fn f_bridgefall_1216(&self, k_8039: &R<S9>, s_8040: &R<S6>, t_8041: f64) {
        let mut i_8042: i64 = 0;
        let mut u_8043: f64 = f64::NAN;
        let mut y_8044: f64 = f64::NAN;
        let mut x_8045: f64 = f64::NAN;
        let mut u_2_10981: f64 = f64::NAN;
        let mut y_2_10984: f64 = f64::NAN;
        if (t_8041 < 0.6) {
            return;
        }
        i_8042 = 0;;
        'l1: while (i_8042 < 4) {
            'c1: {
                u_8043 = ((t_8041 - 0.6) - ((i_8042 as f64) * 0.09));;
                x_8045 = (23.0 + ((i_8042 as f64) * 4.4));;
                y_8044 = (((47 + (i_8042 % 2)) as f64) + ((u_8043 * u_8043) * 16.0));;
                if (y_8044 < 51.5) {
                    self.f_block_1213(x_8045, y_8044, (5 - (i32i(i_8042) & i32i(1))), 4, (i_8042 * 7));
                    break 'c1;
                }
                u_2_10981 = ((t_8041 - 1.25) - ((i_8042 as f64) * 0.55));;
                if (u_2_10981 < 0.0) {
                    u_2_10981 = 0.0;;
                }
                x_8045 = (x_8045 + (u_2_10981 * 7.0));;
                if (x_8045 > 60.0) {
                    break 'c1;
                }
                y_2_10984 = m::min((((self.f_brookY_1120_1(x_8045) + 1.0) + (m::sin(((t_8041 * 3.0) + (i_8042 as f64))) * 0.4)) + (if (x_8045 > 47.0) { ((x_8045 - 47.0) * 0.25) } else { 0.0 })), 56.0);;
                self.f_block_1213(x_8045, y_2_10984, (if (x_8045 > 48.0) { 3 } else { 4 }), (if (x_8045 > 52.0) { 1 } else { (if (x_8045 > 44.0) { 2 } else { 3 }) }), (i_8042 * 7));
            }
            i_8042 = i_8042 + 1;
        }
        self.f_splash_1214(30, 50, ((t_8041 - 1.05) / 1.0), 5, 13);
        self.f_splash_1214(37, 51, ((t_8041 - 1.3) / 0.9), 3, 7);
    }

    fn f_tint_1145(&self, c_7484: &Arr<f64>, l_7485: [f64; 3]) -> Arr<f64> {
        return self.f_lit_1143_1(&self.f_C_1(&c_7484), { let t0 = l_7485; if t0.some() { t0 } else { [0.9, 0.35, 0.55] } }, 1.4);
    }

    fn f_trunk_1220(&self, k_8073: &R<S9>, s_8074: &R<S6>, t_8075: f64) {
        let mut i_8076: i64 = 0;
        let mut a_8077: [f64; 3] = <[f64; 3]>::u();
        let mut b_8078: [f64; 3] = <[f64; 3]>::u();
        let mut u_8079: f64 = f64::NAN;
        let mut x_8080: f64 = f64::NAN;
        let mut y_8081: f64 = f64::NAN;
        let mut an_8082: f64 = f64::NAN;
        let mut L_8083: f64 = f64::NAN;
        let mut c_8084: Arr<f64> = <Arr<f64>>::u();
        let mut d_8085: Arr<f64> = <Arr<f64>>::u();
        let mut e_8086: Arr<f64> = <Arr<f64>>::u();
        let mut X_8087: f64 = f64::NAN;
        let mut Y_8088: f64 = f64::NAN;
        let mut n_8089: i64 = 0;
        let mut sc_8090: f64 = f64::NAN;
        let mut i_2_10992: i64 = 0;
        let mut i_3_10993: i64 = 0;
        let mut a_2_10994: i64 = 0;
        let mut X_3_10996: f64 = f64::NAN;
        let mut Y_3_10998: f64 = f64::NAN;
        c_8084 = self.f_tint_1145(&Arr::of(vec![216.0, 160.0, 136.0]), [0.97, 0.22, 0.6]);
        d_8085 = self.f_tint_1145(&Arr::of(vec![108.0, 72.0, 80.0]), [0.9, 0.05, 0.2]);
        i_8076 = 1;;
        'l1: while ((i_8076 < (self.g_TRK_7255.len() - 1)) && (t_8075 > self.g_TRK_7255.at(i_8076)[0])) {
            i_8076 = i_8076 + 1;
        }
        a_8077 = self.g_TRK_7255.get((i_8076 - 1));;
        b_8078 = self.g_TRK_7255.get(i_8076);;
        u_8079 = self.f_clamp_2_0(((t_8075 - a_8077[0]) / (b_8078[0] - a_8077[0])), 0, 1);;
        x_8080 = (a_8077[1] + ((b_8078[1] - a_8077[1]) * u_8079));;
        y_8081 = (a_8077[2] + ((b_8078[2] - a_8077[2]) * u_8079));;
        sc_8090 = self.f_sc__1206(m::min(y_8081, 64.0));;
        L_8083 = ((11.0 * sc_8090) + 1.5);;
        e_8086 = self.f_wcol_1177(4, self.f_clamp_2_0(x_8080, 0, 127), m::min(y_8081, 63.0));;
        an_8082 = self.f_pl_1110_1(&Arr::<[f64; 2]>::of(vec![[0.0, 0.04], [3.0, 0.1], [4.3, 0.5], [5.0, 1.15], [5.8, 0.75], [6.8, 0.35], [8.0, 0.15], [11.0, (-0.1)]]), t_8075);;
        if (t_8075 > 5.2) {
            y_8081 = (y_8081 + ((m::sin(((t_8075 - 5.2) * 3.0)) * 1.4) * (1.0 - self.f_smooth01_150_0(t_8075, 6, 8))));;
        }
        n_8089 = i64f(m::ceil((L_8083 * 2.0)));;
        i_2_10992 = (-n_8089);;
        'l2: while (i_2_10992 <= n_8089) {
            X_8087 = (x_8080 - ((((i_2_10992 as f64) / (n_8089 as f64)) * L_8083) * m::cos(an_8082)));;
            Y_8088 = (y_8081 + ((((i_2_10992 as f64) / (n_8089 as f64)) * L_8083) * m::sin(an_8082)));;
            a_2_10994 = 0;;
            'l3: while (a_2_10994 < 2.max(i64f(m::round((sc_8090 * 3.4))))) {
                self.f_px_20_1(X_8087, (Y_8088 - (a_2_10994 as f64)), &(if (a_2_10994 >= (2.max(i64f(m::round((sc_8090 * 3.4)))) - 1)) { c_8084.clone() } else { d_8085.clone() }), f64::NAN);
                a_2_10994 = a_2_10994 + 1;
            }
            if ((i_2_10992 % 5) == 0) {
                self.f_px_20_1(X_8087, (Y_8088 + 1.0), &e_8086, 0.9);
            }
            i_2_10992 = i_2_10992 + 1;
        }
        X_3_10996 = (x_8080 + (L_8083 * m::cos(an_8082)));;
        Y_3_10998 = (y_8081 - (L_8083 * m::sin(an_8082)));;
        i_3_10993 = (-2);;
        'l4: while (i_3_10993 <= 2) {
            self.f_px_20_1((X_3_10996 + ((i32i(i_3_10993) & i32i(1)) as f64)), ((Y_3_10998 + (((i_3_10993 as f64) * sc_8090) * 1.2)) - 1.0), &d_8085, f64::NAN);
            i_3_10993 = i_3_10993 + 1;
        }
        self.f_px_20_1((X_3_10996 + (1.6 * sc_8090)), (Y_3_10998 - (2.0 * sc_8090)), &d_8085, f64::NAN);
        self.f_px_20_1((x_8080 - (2.0 * sc_8090)), (y_8081 - (3.0 * sc_8090)), &d_8085, f64::NAN);
        self.f_px_20_1((x_8080 - (3.0 * sc_8090)), (y_8081 - (4.0 * sc_8090)), &self.f_tint_1145(&Arr::of(vec![108.0, 176.0, 104.0]), <[f64; 3]>::u()), f64::NAN);
        if (t_8075 > 4.9) {
            self.f_splash_1214(88, 50, ((t_8075 - 4.9) / 1.2), 6, 13);
        }
    }

    fn f_mend_1222(&self, k_8102: &R<S9>, s_8103: &R<S6>, t_8104: f64) {
        let mut u_8105: f64 = f64::NAN;
        let mut w_8106: f64 = f64::NAN;
        u_8105 = self.f_smooth01_150_2(t_8104, 0.3, 2.6);
        w_8106 = (self.f_smooth01_150_4(t_8104, 0, 0.7) * (1.0 - (self.f_smooth01_150_2(t_8104, 3.4, 6.6) * 1.5)));
        if (w_8106 > 0.0) {
            self.f_powder_1217(&k_8102, (22.0 + (9.0 * u_8105)), (35.0 + (11.0 * u_8105)), (5.0 + (6.0 * u_8105)), (2.6 + (2.6 * u_8105)), w_8106, 90, 51);
        }
    }

    fn f_happen_1223(&self, k_8107: &R<S9>, s_8108: &R<S6>) {
        let mut e_8109: R<S15> = <R<S15>>::u();
        let mut t_8110: f64 = f64::NAN;
        e_8109 = s_8108.e_.get();
        t_8110 = e_8109.t_.get();
        if (e_8109.n_.get() == Sym(143)) {
            self.f_calve_1215(&k_8107, &s_8108, t_8110);
        } else {
            if (e_8109.n_.get() == Sym(142)) {
                self.f_bridgefall_1216(&k_8107, &s_8108, t_8110);
            } else {
                if (e_8109.n_.get() == Sym(149)) {
                    self.f_trunk_1220(&k_8107, &s_8108, t_8110);
                } else {
                    if (e_8109.n_.get() == Sym(141)) {
                        self.f_mend_1222(&k_8107, &s_8108, t_8110);
                    }
                }
            }
        }
    }

    fn f_spray_1190(&self, k_7863: &R<S9>, s_7864: &R<S6>) {
        let mut a_7865: f64 = f64::NAN;
        let mut n_7866: i64 = 0;
        let mut j_7867: i64 = 0;
        let mut u_7868: f64 = f64::NAN;
        let mut q_7869: [f64; 3] = <[f64; 3]>::u();
        let mut x_7870: f64 = f64::NAN;
        let mut y_7871: f64 = f64::NAN;
        let mut c_7872: Arr<f64> = <Arr<f64>>::u();
        let mut h_7873: f64 = f64::NAN;
        let mut w_7874: f64 = f64::NAN;
        a_7865 = ((self.f_clamp_2_0(((self.g_P_7163.d[0].get() - 0.52) * 2.4), 0, 1) * (1.0 - self.g_P_7163.d[26].get())) + (self.g_P_7163.d[5].get() * 0.55));
        if (a_7865 < 0.1) {
            return;
        }
        c_7872 = self.f_mix_4(&self.f_wcol_1177(4, 82.0, 50.0), &self.f_wcol_1177(5, 82.0, 50.0), (0.7 * self.g_HWT_7166.r().get(1)));;
        n_7866 = 0;;
        'l1: while (n_7866 < self.g_SP_7227.len()) {
            j_7867 = 0;;
            'l2: while (j_7867 < 5) {
                'c2: {
                    h_7873 = self.f_hsh_615_0((((n_7866 as f64) * 7.3) + ((j_7867 as f64) * 3.1)));;
                    if (h_7873 > a_7865) {
                        break 'c2;
                    }
                    u_7868 = self.f_m1_619((((k_7863.t_.get() * (0.75 + (0.3 * h_7873))) + (h_7873 * 9.0)) + ((j_7867 as f64) * 0.21)), 1);;
                    q_7869 = self.g_SP_7227.get(n_7866);;
                    w_7874 = (4.0 + (5.0 * self.f_hsh_615_0(((n_7866 as f64) + ((j_7867 as f64) * 5.7)))));;
                    x_7870 = ((q_7869[0] + (((q_7869[2] * 3.0) + (((j_7867 - 2) as f64) * 1.5)) * u_7868)) + (((self.g_P_7163.d[5].get() * 13.0) * u_7868) * u_7868));;
                    y_7871 = (q_7869[1] - ((((4.0 * w_7874) * u_7868) * (1.0 - u_7868)) * (0.5 + (0.35 * a_7865))));;
                    self.f_px_20_1(x_7870, y_7871, &c_7872, (0.95 * (1.0 - (u_7868 * 0.6))));
                    if (u_7868 < 0.6) {
                        self.f_px_20_1((x_7870 - (q_7869[2] * 0.7)), (y_7871 + 1.0), &c_7872, 0.7);
                    }
                }
                j_7867 = j_7867 + 1;
            }
            n_7866 = n_7866 + 1;
        }
    }

    fn f_torn_1182(&self, k_7786: &R<S9>, s_7787: &R<S6>) {
        let mut a_7788: f64 = f64::NAN;
        let mut n_7789: i64 = 0;
        let mut j_7790: i64 = 0;
        let mut i_7791: f64 = f64::NAN;
        let mut u_7792: f64 = f64::NAN;
        let mut q_7793: [f64; 2] = <[f64; 2]>::u();
        let mut g_7794: f64 = f64::NAN;
        let mut x_7795: f64 = f64::NAN;
        let mut y_7796: f64 = f64::NAN;
        let mut c_7797: Arr<f64> = <Arr<f64>>::u();
        let mut d_7798: f64 = f64::NAN;
        a_7788 = self.f_clamp_2_0((s_7787.wt_.r().d[7].get() + (s_7787.wt_.r().d[9].get() * 0.3)), 0, 1);
        if (a_7788 < 0.05) {
            return;
        }
        c_7797 = self.f_mix_4(&self.f_mix_4(&self.f_wcol_1177(4, 82.0, 50.0), &Arr::of(vec![255.0, 255.0, 255.0]), (0.45 * (1.0 - self.g_HWT_7166.r().get(1)))), &self.g_CUR_7165.r().get(5), (0.45 * self.g_HWT_7166.r().get(1)));;
        n_7789 = 0;;
        'l1: while (n_7789 < self.g_TORN_7219.len()) {
            'c1: {
                q_7793 = self.g_TORN_7219.get(n_7789);;
                if !(self.f_wet_1180_1(q_7793[0], q_7793[1]) != 0) {
                    break 'c1;
                }
                g_7794 = (a_7788 * (0.45 + (0.55 * self.f_gust_1134(&k_7786, q_7793[0]))));;
                if (g_7794 < 0.15) {
                    break 'c1;
                }
                d_7798 = (11.0 + (12.0 * self.f_hsh_615_0(((n_7789 as f64) * 5.1))));;
                y_7796 = (q_7793[1] - 1.0);;
                j_7790 = 0;;
                'l2: while ((j_7790 as f64) < (d_7798 * g_7794)) {
                    'c2: {
                        u_7792 = ((j_7790 as f64) / d_7798);;
                        x_7795 = ((self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), ((((j_7790 * 5) as f64) - (k_7786.t_.get() * 62.0)) + ((n_7789 * 37) as f64)), (n_7789 * 9)) - 0.3) - (u_7792 * 0.34));;
                        if (x_7795 < 0.0) {
                            break 'c2;
                        }
                        i_7791 = ((y_7796 - (((1.2 + (1.3 * self.f_hsh_615_1(n_7789))) * self.f_scale__1114_1(y_7796)) * m::sin(((m::min(1.0, (u_7792 * 1.7)) * 3.141592653589793) / 2.0)))) + ((self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), (((j_7790 * 4) as f64) - (k_7786.t_.get() * 50.0)), (n_7789 * 5)) - 0.5) * 1.2));;
                        self.f_px_20_1((q_7793[0] + (j_7790 as f64)), i_7791, &c_7797, m::min((0.95 - (0.3 * self.g_HWT_7166.r().get(1))), (x_7795 * 8.0)));
                        if ((x_7795 > 0.2) && (u_7792 < 0.4)) {
                            self.f_px_20_1((q_7793[0] + (j_7790 as f64)), (i_7791 + 1.0), &c_7797, 0.7);
                        }
                    }
                    j_7790 = j_7790 + 1;
                }
            }
            n_7789 = n_7789 + 1;
        }
    }

    fn f_drips_1196(&self, k_7903: &R<S9>, s_7904: &R<S6>) {
        let mut i_7905: i64 = 0;
        let mut q_7906: [f64; 3] = <[f64; 3]>::u();
        let mut u_7907: f64 = f64::NAN;
        let mut y_7908: i64 = 0;
        let mut c_7909: Arr<f64> = <Arr<f64>>::u();
        let mut w_7910: f64 = f64::NAN;
        let mut d_7911: Arr<f64> = <Arr<f64>>::u();
        let mut n_7912: i64 = 0;
        let mut r_7913: f64 = f64::NAN;
        let mut y_2_10922: f64 = f64::NAN;
        let mut u_2_10924: f64 = f64::NAN;
        c_7909 = self.f_white_1144_0([0.95, 0.6, 0.85], f64::NAN);
        w_7910 = self.f_clamp_2_0((1.0 - (self.g_P_7163.d[30].get() * 1.2)), 0, 1);
        d_7911 = self.f_lit_1143_3(self.g_MT_7128.at(12).d_.r().get(2), [0.95, 0.4, 0.8], f64::NAN);
        r_7913 = ((0.45 + ((0.5 * self.g_P_7163.d[6].get()) * self.g_HWT_7166.r().get(0))) + (0.4 * self.g_P_7163.d[16].get()));
        i_7905 = 0;;
        'l1: while (i_7905 < self.g_DRP_7234.len()) {
            q_7906 = self.g_DRP_7234.get(i_7905);;
            n_7912 = i64f(m::round((self.g_P_7163.d[30].get() * (2.0 + (2.4 * self.f_hsh_615_1((i_7905 * 3)))))));;
            y_7908 = 0;;
            'l2: while (y_7908 < n_7912) {
                self.f_px_20_1(q_7906[0], (q_7906[1] + (y_7908 as f64)), &(if (y_7908 < (n_7912 - 1)) { c_7909.clone() } else { d_7911.clone() }), f64::NAN);
                y_7908 = y_7908 + 1;
            }
            if ((i_7905 == 3) && (w_7910 > 0.2)) {
                u_7907 = self.f_m1_619((((k_7903.t_.get() * r_7913) * (0.8 + (0.4 * self.f_hsh_615_1(i_7905)))) + self.f_hsh_615_1((i_7905 * 5))), 1);;
                if (u_7907 > 0.35) {
                    u_2_10924 = ((u_7907 - 0.35) / 0.65);;
                    y_2_10922 = (q_7906[1] + ((u_2_10924 * u_2_10924) * q_7906[2]));;
                    self.f_px_20_1(q_7906[0], y_2_10922, &c_7909, w_7910);
                    self.f_px_20_1(q_7906[0], (y_2_10922 - 1.0), &c_7909, (0.8 * w_7910));
                    if (u_2_10924 > 0.4) {
                        self.f_px_20_1(q_7906[0], (y_2_10922 - 2.0), &c_7909, (0.5 * w_7910));
                    }
                } else {
                    self.f_px_20_1(q_7906[0], q_7906[1], &c_7909, ((w_7910 * u_7907) * 2.0));
                }
            }
            i_7905 = i_7905 + 1;
        }
    }

    fn f_puffs__1191(&self, i_7875: i64, j_7876: i64, a_7877: f64, c_7878: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_7876; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7878.get(0) - (l_g_fb_5.geti(j_7876) as f64)) * a_7877)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_7876 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7878.get(1) - (l_g_fb_5.geti((j_7876 + 1)) as f64)) * a_7877)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_7876 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7878.get(2) - (l_g_fb_5.geti((j_7876 + 2)) as f64)) * a_7877)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_fogs_1193(&self, c_7884: &Arr<f64>, t_7885: f64) {
        let mut i_7886: i64 = 0;
        let mut j_7887: i64 = 0;
        let mut x_7888: i64 = 0;
        let mut y_7889: i64 = 0;
        let mut a_7890: f64 = f64::NAN;
        let mut nz_7891: f64 = f64::NAN;
        let mut zz_7892: f64 = f64::NAN;
        let mut f_7893: f64 = f64::NAN;
        let mut z_7894: Ta<f32> = <Ta<f32>>::u();
        let mut nb_7895: Ta<f32> = <Ta<f32>>::u();
        let mut st_7896: Ta<f32> = <Ta<f32>>::u();
        let mut wm_7897: Ta<u8> = <Ta<u8>>::u();
        i_7886 = 0;
        j_7887 = 0;
        nz_7891 = 1e-9;
        zz_7892 = ((self.g_P_7163.d[12].get() * 1.42) + (self.g_P_7163.d[13].get() * 0.75));
        f_7893 = self.g_P_7163.d[12].get();
        z_7894 = self.g_G_7134.r().z_.get();
        nb_7895 = self.g_G_7134.r().nb_.get();
        st_7896 = self.g_G_7134.r().st_.get();
        wm_7897 = self.g_G_7134.r().wm_.get();
        y_7889 = 0;;
        'l1: while (y_7889 < 64) {
            x_7888 = 0;;
            'l2: while (x_7888 < 128) {
                'c2: {
                    if !tr(z_7894.get(i_7886)) {
                        break 'c2;
                    }
                    if !((i32i(x_7888) & i32i(1)) != 0) {
                        nz_7891 = (f_7893 * (((((-0.1) - (0.17 * self.g_HWT_7166.r().get(2))) - (0.12 * self.g_HWT_7166.r().get(1))) + (0.62 * (self.f_sm__1109_0(&nb_7895, ((x_7888 as f64) - (t_7885 * 1.3)), (((y_7889 as f64) * 0.6) + 20.0)) - 0.5))) + (0.34 * (self.f_sm__1109_0(&st_7896, ((x_7888 as f64) - (t_7885 * 2.0)), ((y_7889 as f64) * 1.3)) - 0.5))));;
                    }
                    a_7890 = ((i64f(m::floor((m::min(0.93, (((z_7894.get(i_7886) * zz_7892) + nz_7891) + (if ((wm_7897.geti(i_7886) != 0) && (y_7889 > 34)) { (f_7893 * 0.07) } else { 0.0 }))) * 16.0))) as f64) / 16.0);;
                    if (a_7890 > 0.02) {
                        self.f_puffs__1191(i_7886, j_7887, a_7890, &c_7884);
                    }
                }
                x_7888 = x_7888 + 1; i_7886 = i_7886 + 1; j_7887 = (j_7887 + 3);;
            }
            y_7889 = y_7889 + 1;
        }
    }

    fn f_haze_1192(&self, c_7879: &Arr<f64>) {
        let mut i_7880: i64 = 0;
        let mut j_7881: i64 = 0;
        let mut a_7882: f64 = f64::NAN;
        let mut h_7883: f64 = f64::NAN;
        h_7883 = (self.g_P_7163.d[13].get() * 0.75);
        i_7880 = 0;; j_7881 = 0;;
        'l1: while (i_7880 < 8192) {
            a_7882 = ((i64f(m::floor(((h_7883 * self.g_G_7134.r().z_.r().get(i_7880)) * 16.0))) as f64) / 16.0);;
            if (a_7882 > 0.02) {
                self.f_puffs__1191(i_7880, j_7881, a_7882, &c_7879);
            }
            i_7880 = i_7880 + 1; j_7881 = (j_7881 + 3);;
        }
    }

    fn f_mist_1195(&self, k_7902: &R<S9>) {
        if (self.g_P_7163.d[12].get() > 0.01) {
            self.f_fogs_1193(&self.g_CUR_7165.r().get(5), k_7902.t_.get());
        } else {
            if (self.g_P_7163.d[13].get() > 0.01) {
                self.f_haze_1192(&self.g_CUR_7165.r().get(5));
            }
        }
    }

    fn f_steam_1183(&self, k_7799: &R<S9>, s_7800: &R<S6>) {
        let mut a_7801: f64 = f64::NAN;
        let mut n_7802: i64 = 0;
        let mut u_7803: f64 = f64::NAN;
        let mut q_7804: [f64; 2] = <[f64; 2]>::u();
        let mut x_7805: f64 = f64::NAN;
        let mut y_7806: f64 = f64::NAN;
        let mut i_7807: i64 = 0;
        let mut j_7808: i64 = 0;
        let mut c_7809: Arr<f64> = <Arr<f64>>::u();
        let mut r_7810: f64 = f64::NAN;
        let mut d_7811: f64 = f64::NAN;
        let mut h_7812: f64 = f64::NAN;
        a_7801 = s_7800.wt_.r().d[10].get();
        if (a_7801 < 0.03) {
            return;
        }
        c_7809 = self.f_mix_4(&self.g_CUR_7165.r().get(5), &Arr::of(vec![255.0, 255.0, 255.0]), (0.55 - (0.3 * self.g_P_7163.d[31].get())));;
        n_7802 = 0;;
        'l1: while (n_7802 < self.g_STM_7222.len()) {
            'c1: {
                u_7803 = self.f_m1_619(((k_7799.t_.get() * 0.075) + ((n_7802 as f64) * 0.382)), 1);;
                q_7804 = self.g_STM_7222.get(n_7802);;
                if !(self.f_wet_1180_1(q_7804[0], q_7804[1]) != 0) {
                    break 'c1;
                }
                r_7810 = ((5.0 + (9.0 * u_7803)) * (0.45 + (self.f_scale__1114_1(q_7804[1]) * 0.6)));;
                y_7806 = ((q_7804[1] - 2.0) - (12.0 * u_7803));;
                x_7805 = (q_7804[0] + (7.0 * u_7803));;
                d_7811 = (((a_7801 * m::min(1.0, (u_7803 * 4.0))) * (1.0 - u_7803)) * 1.1);;
                j_7808 = (-4);;
                'l2: while (j_7808 <= 4) {
                    i_7807 = (-(i64f(m::ceil(r_7810))));;
                    'l3: while ((i_7807 as f64) <= r_7810) {
                        h_7812 = (((1.0 - (((i_7807 * i_7807) as f64) / (r_7810 * r_7810))) - (m::abs((((j_7808 as f64) + ((i_7807 as f64) * 0.22)) + (m::sin(((((i_7807 as f64) * 0.5) + ((n_7802 * 2) as f64)) + (k_7799.t_.get() * 0.5))) * 0.9))) / (1.4 + (1.6 * u_7803)))) + ((self.f_sm__1109_0(&self.g_G_7134.r().nb_.get(), (((x_7805 + (i_7807 as f64)) * 4.0) + ((n_7802 * 30) as f64)), (((y_7806 + (j_7808 as f64)) * 6.0) - (k_7799.t_.get() * 3.0))) - 0.5) * 1.1));;
                        if (h_7812 > 0.0) {
                            self.f_px_20_1((x_7805 + (i_7807 as f64)), (y_7806 + (j_7808 as f64)), &c_7809, (d_7811 * m::min(1.0, (h_7812 * 1.5))));
                        }
                        i_7807 = i_7807 + 1;
                    }
                    j_7808 = j_7808 + 1;
                }
            }
            n_7802 = n_7802 + 1;
        }
    }

    fn f_larches_1199(&self, k_7928: &R<S9>) {
        let mut c_7929: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut f_7930: f64 = f64::NAN;
        let mut i_7931: f64 = f64::NAN;
        let mut j_7932: i64 = 0;
        let mut b_7933: f64 = f64::NAN;
        let mut u_7934: f64 = f64::NAN;
        let mut dx_7935: i64 = 0;
        let mut e_7936: [f64; 2] = <[f64; 2]>::u();
        let mut L_7937: i64 = 0;
        let mut x_7938: f64 = f64::NAN;
        let mut y_7939: f64 = f64::NAN;
        let mut base_7940: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut snowy_7941: f64 = f64::NAN;
        base_7940 = Arr::of([0.0, 1.0, 2.0, 3.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut i_7942: f64 = b0_;         return self.f_mix_4(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![76.0, 156.0, 96.0]), Arr::of(vec![116.0, 184.0, 92.0]), Arr::of(vec![152.0, 208.0, 96.0]), Arr::of(vec![196.0, 232.0, 132.0])])).getf(i_7942), &(Arr::<Arr<f64>>::of(vec![Arr::of(vec![168.0, 152.0, 88.0]), Arr::of(vec![188.0, 172.0, 96.0]), Arr::of(vec![208.0, 192.0, 112.0]), Arr::of(vec![228.0, 216.0, 144.0])])).getf(i_7942), (self.g_P_7163.d[8].get() * 0.35));
 });
        snowy_7941 = m::max(m::max(self.f_clamp_2_0(((self.g_P_7163.d[20].get() - 0.4) * 1.7), 0, 1), (self.g_P_7163.d[22].get() * 0.45)), (self.g_P_7163.d[21].get() * 0.3));
        self.g_LAR_7237.clone().for_each(|b0_: R<S41>, b1_: i64| { let mut T_7943: R<S41> = b0_;         f_7930 = ((self.g_P_7163.d[12].get() * ((T_7943.z_.get() * 1.35) - 0.05)) + (self.g_P_7163.d[13].get() * 0.4));;
        c_7929 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&self.f_lit_1143_1(&base_7940.get(0), [0.7, 0.05, 0.12], f64::NAN), &self.g_CUR_7165.r().get(5), f_7930), self.f_mix_4(&self.f_lit_1143_1(&base_7940.get(1), [0.85, 0.1, 0.2], f64::NAN), &self.g_CUR_7165.r().get(5), f_7930), self.f_mix_4(&self.f_lit_1143_1(&base_7940.get(2), [0.9, 0.25, 0.45], f64::NAN), &self.g_CUR_7165.r().get(5), f_7930), self.f_mix_4(&self.f_lit_1143_1(&base_7940.get(3), [1.0, 0.85, 0.85], f64::NAN), &self.g_CUR_7165.r().get(5), f_7930), self.f_mix_4(&self.f_lit_1143_3(self.g_MT_7128.at(10).d_.r().get(4), [0.9, 0.5, 0.75], f64::NAN), &self.g_CUR_7165.r().get(5), f_7930), self.f_mix_4(&self.f_lit_1143_1(&self.f_C_1(&Arr::of(vec![148.0, 112.0, 124.0])), [0.7, 0.25, 0.35], f64::NAN), &self.g_CUR_7165.r().get(5), f_7930)]);;
        b_7933 = (((self.g_P_7163.d[5].get() * (0.25 + (0.75 * self.f_gust_1134(&k_7928, T_7943.x_.get())))) * 5.0) + (m::sin(((k_7928.t_.get() * (1.0 + (self.g_P_7163.d[5].get() * 1.4))) + T_7943.n_.get())) * (0.22 + (self.g_P_7163.d[5].get() * 0.6))));;
        j_7932 = 0;;
        'l1: while ((j_7932 as f64) < T_7943.h_.get()) {
            'c1: {
                u_7934 = ((j_7932 as f64) / T_7943.h_.get());;
                dx_7935 = i64f(m::round((b_7933 * m::pow(u_7934, 1.7))));;
                e_7936 = T_7943.r_.r().get(j_7932);;
                if ((j_7932 < 3) || (((i32i(j_7932) & i32i(3)) == 1) && (u_7934 < 0.6))) {
                    self.f_px_20_1((T_7943.x_.get() + (dx_7935 as f64)), (T_7943.y_.get() - (j_7932 as f64)), &c_7929.get(5), f64::NAN);
                }
                if (j_7932 < 3) {
                    break 'c1;
                }
                i_7931 = (-(e_7936[0]));;
                'l2: while (i_7931 <= e_7936[1]) {
                    'c2: {
                        if (((i_7931 == 0.0) && ((i32i(j_7932) & i32i(3)) == 1)) && (u_7934 < 0.6)) {
                            break 'c2;
                        }
                        x_7938 = ((T_7943.x_.get() + i_7931) + (dx_7935 as f64));;
                        y_7939 = ((T_7943.y_.get() - (j_7932 as f64)) + ((if ((m::abs(i_7931) > 1.0) && ((i_7931 == (-(e_7936[0]))) || same(i_7931, e_7936[1]))) { 1 } else { 0 }) as f64));;
                        L_7937 = (if (i_7931 == (if (T_7943.x_.get() < 67.0) { e_7936[1] } else { (-(e_7936[0])) })) { 3 } else { (if (i_7931 < 0.0) { 2 } else { (if (i_7931 > (e_7936[1] * 0.4)) { 0 } else { 1 }) }) });;
                        if (((i32i(j_7932) & i32i(1)) == 0) && (L_7937 > 0)) {
                            L_7937 = L_7937 - 1;
                        }
                        if ((snowy_7941 > 0.05) && ((((i_7931 == (-(e_7936[0]))) || same(i_7931, e_7936[1])) && (self.f_hsh_615_0((((i_7931 * 5.1) + (T_7943.n_.get() * 31.0)) + ((j_7932 as f64) * 7.7))) > (1.02 - (snowy_7941 * 0.75)))) || ((snowy_7941 > 0.6) && ((j_7932 as f64) == (T_7943.h_.get() - 1.0))))) {
                            L_7937 = 4;;
                        }
                        self.f_px_20_1(x_7938, y_7939, &c_7929.get(L_7937), f64::NAN);
                    }
                    i_7931 = i_7931 + 1.0;
                }
            }
            j_7932 = j_7932 + 1;
        }
 });
    }

    fn f_slip_1221(&self, k_8091: &R<S9>, s_8092: &R<S6>, t_8093: f64) {
        let mut i_8094: i64 = 0;
        let mut u_8095: f64 = f64::NAN;
        let mut x_8096: f64 = f64::NAN;
        let mut y_8097: f64 = f64::NAN;
        let mut n_8098: i64 = 0;
        let mut q_8099: R<S41> = <R<S41>>::u();
        let mut c_8100: Arr<f64> = <Arr<f64>>::u();
        let mut d_8101: Arr<f64> = <Arr<f64>>::u();
        c_8100 = self.f_lit_1143_3(self.g_MT_7128.at(10).d_.r().get(4), [0.97, 0.6, 0.85], f64::NAN);
        d_8101 = self.f_lit_1143_3(self.g_MT_7128.at(10).d_.r().get(2), [0.95, 0.4, 0.6], f64::NAN);
        n_8098 = 0;;
        'l1: while (n_8098 < 3) {
            'c1: {
                u_8095 = ((t_8093 - ((n_8098 as f64) * 1.7)) / 2.1);;
                if ((u_8095 <= 0.0) || (u_8095 >= 1.0)) {
                    break 'c1;
                }
                q_8099 = self.g_LAR_7237.getf(vg(&([1.0, 3.0, 6.0]), n_8098));;
                i_8094 = 0;;
                'l2: while (i_8094 < 26) {
                    'c2: {
                        x_8096 = (q_8099.x_.get() + ((self.f_hsh_615_0((((i_8094 as f64) * 3.3) + (n_8098 as f64))) - 0.5) * (6.0 + (5.0 * u_8095))));;
                        y_8097 = ((q_8099.y_.get() - (q_8099.h_.get() * (0.85 - (0.5 * self.f_hsh_615_0(((i_8094 as f64) * 7.1)))))) + (((u_8095 * u_8095) * q_8099.h_.get()) * (0.9 + (0.4 * self.f_hsh_615_1(i_8094)))));;
                        if (y_8097 > (q_8099.y_.get() + 1.0)) {
                            break 'c2;
                        }
                        self.f_px_20_1(x_8096, y_8097, &c_8100, f64::NAN);
                        self.f_px_20_1((x_8096 + 1.0), y_8097, &(if ((i32i(i_8094) & i32i(1)) != 0) { c_8100.clone() } else { d_8101.clone() }), f64::NAN);
                        self.f_px_20_1(x_8096, (y_8097 + 1.0), &d_8101, f64::NAN);
                    }
                    i_8094 = i_8094 + 1;
                }
            }
            n_8098 = n_8098 + 1;
        }
    }

    fn f_flowers_1205(&self, k_7954: &R<S9>, s_7955: &R<S6>) {
        let mut op_7956: f64 = f64::NAN;
        let mut c_7957: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut d_7958: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut g_7959: Arr<f64> = <Arr<f64>>::u();
        let mut i_7960: i64 = 0;
        let mut f_7961: R<S42> = <R<S42>>::u();
        let mut n_7962: f64 = f64::NAN;
        let mut b_7963: i64 = 0;
        let mut x_7964: f64 = f64::NAN;
        let mut y_7965: f64 = f64::NAN;
        let mut up_7966: i64 = 0;
        op_7956 = self.f_clamp_2_0(((((((1.1 - (self.g_P_7163.d[16].get() * 1.4)) - (self.g_P_7163.d[30].get() * 1.5)) - self.g_P_7163.d[21].get()) - (s_7955.hw_.r().get(2) * 1.2)) - (self.g_P_7163.d[12].get() * 0.4)) - (self.g_P_7163.d[9].get() * 0.3)), 0, 1);
        c_7957 = Arr::<Arr<f64>>::of(vec![self.f_tint_1145(&Arr::of(vec![164.0, 112.0, 240.0]), <[f64; 3]>::u()), self.f_tint_1145(&Arr::of(vec![60.0, 100.0, 240.0]), <[f64; 3]>::u()), self.f_tint_1145(&Arr::of(vec![255.0, 244.0, 255.0]), <[f64; 3]>::u())]);
        d_7958 = Arr::<Arr<f64>>::of(vec![self.f_tint_1145(&Arr::of(vec![124.0, 76.0, 200.0]), <[f64; 3]>::u()), self.f_tint_1145(&Arr::of(vec![40.0, 68.0, 184.0]), <[f64; 3]>::u()), self.f_tint_1145(&Arr::of(vec![200.0, 168.0, 236.0]), <[f64; 3]>::u())]);
        g_7959 = self.f_tint_1145(&Arr::of(vec![76.0, 156.0, 88.0]), <[f64; 3]>::u());
        i_7960 = 0;;
        'l1: while (i_7960 < self.g_FLW_7239.len()) {
            'c1: {
                f_7961 = self.g_FLW_7239.get(i_7960);;
                n_7962 = ((f_7961.y_.get() * 128.0) + f_7961.x_.get());;
                if ((self.g_G_7134.r().m_.r().getif(n_7962) != 4) || (self.g_G_7134.r().fl_.r().getf(n_7962) < (self.g_P_7163.d[0].get() + 0.12))) {
                    break 'c1;
                }
                up_7966 = (3 - i64f(m::floor(self.f_clamp_2_0(((m::max((self.g_P_7163.d[20].get() - 0.35), (self.g_P_7163.d[22].get() * 0.35)) - (f_7961.h_.get() * 0.2)) * 5.0), 0, 3))));;
                if ((up_7966 < 1) || (self.g_G_7134.r().sn_.r().getf(n_7962) < (self.g_P_7163.d[20].get() + 0.02))) {
                    break 'c1;
                }
                b_7963 = i64f(m::round(((self.g_P_7163.d[5].get() * self.f_gust_1134(&k_7954, f_7961.x_.get())) * 1.4)));;
                x_7964 = f_7961.x_.get();;
                y_7965 = ((f_7961.y_.get() + 3.0) - (up_7966 as f64));;
                if ((((f_7961.x_.get() < 46.0) && (f_7961.y_.get() < 57.0)) && (f_7961.y_.get() > 52.0)) && (f_7961.h_.get() > 0.6)) {
                    break 'c1;
                }
                self.f_px_20_1(x_7964, y_7965, &g_7959, f64::NAN);
                if (up_7966 > 1) {
                    self.f_px_20_1((x_7964 + ((i32i(b_7963) >> (1 & 31)) as f64)), (y_7965 - 1.0), &d_7958.getf(f_7961.k_.get()), f64::NAN);
                }
                if (up_7966 > 2) {
                    if (op_7956 > ((f_7961.h_.get() * 0.6) + 0.1)) {
                        self.f_px_20_1(((x_7964 - 1.0) + (b_7963 as f64)), (y_7965 - 2.0), &c_7957.getf(f_7961.k_.get()), f64::NAN);
                        self.f_px_20_1((x_7964 + (b_7963 as f64)), (y_7965 - 1.0), &d_7958.getf(f_7961.k_.get()), f64::NAN);
                        self.f_px_20_1(((x_7964 + 1.0) + (b_7963 as f64)), (y_7965 - 2.0), &c_7957.getf(f_7961.k_.get()), f64::NAN);
                        if (f_7961.k_.get() != 1.0) {
                            self.f_px_20_1((x_7964 + (b_7963 as f64)), (y_7965 - 2.0), &self.f_tint_1145(&Arr::of(vec![255.0, 184.0, 64.0]), <[f64; 3]>::u()), f64::NAN);
                        }
                    } else {
                        self.f_px_20_1((x_7964 + (b_7963 as f64)), (y_7965 - 2.0), &c_7957.getf(f_7961.k_.get()), f64::NAN);
                    }
                }
            }
            i_7960 = i_7960 + 1;
        }
    }

    fn f_lit_1143_4(&self, c_7468: [f64; 3], L_7469: f64, bo_7470: f64) -> [f64; 3] {
        let mut r_7471: [f64; 3] = <[f64; 3]>::u();
        let mut i_7472: i64 = 0;
        let mut j_7473: i64 = 0;
        let mut m_7474: f64 = f64::NAN;
        let mut w_7475: f64 = f64::NAN;
        let mut l_7476: f64 = f64::NAN;
        let mut u_7477: f64 = f64::NAN;
        let mut q_7478: f64 = f64::NAN;
        let mut j_3_10729: i64 = 0;
        r_7471 = [1e-7, 1e-7, 1e-7];
        m_7474 = (((c_7468[0] * 0.3) + (c_7468[1] * 0.55)) + (c_7468[2] * 0.15));
        i_7472 = 0;;
        'l1: while (i_7472 < 3) {
            'c1: {
                w_7475 = self.g_HWT_7166.r().get(i_7472);;
                if (w_7475 < 0.001) {
                    break 'c1;
                }
                l_7476 = L_7469;;
                q_7478 = (if (i_7472 != 0) { 0.74 } else { 0.97 });;
                j_7473 = 0;;
                'l2: while (j_7473 < 3) {
                    u_7477 = ((vg(&c_7468, j_7473) * q_7478) + (m_7474 * (1.0 - q_7478)));;
                    { let t0 = j_7473; let t1 = vg(&r_7471, t0); let t2 = (t1 + (((w_7475 * u_7477) * (((self.g_SK_7164.r().at(i_7472).at(3).get(j_7473) * (1.0 - l_7476)) * (if (i_7472 != 0) { { let t3 = bo_7470; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7164.r().at(i_7472).at(4).get(j_7473) * l_7476))) / 255.0)); r_7471[t0 as usize] = t2;  };
                    j_7473 = j_7473 + 1;
                }
            }
            i_7472 = i_7472 + 1;
        }
        j_3_10729 = 0;;
        'l3: while (j_3_10729 < 3) {
            r_7471[j_3_10729 as usize] = m::min(255.0, vg(&r_7471, j_3_10729));;
            j_3_10729 = j_3_10729 + 1;
        }
        return r_7471;
    }

    fn f_white_1144_1(&self, L_7479: f64, lean_7480: f64) -> Arr<f64> {
        let mut c_7481: [f64; 3] = <[f64; 3]>::u();
        let mut m_7482: f64 = f64::NAN;
        let mut l_7483: f64 = f64::NAN;
        c_7481 = self.f_lit_1143_4([255.0, 255.0, 255.0], L_7479, f64::NAN);
        m_7482 = m::max(m::max(c_7481[0], c_7481[1]), c_7481[2]);
        l_7483 = (if lean_7480.is_nan() { 0.6 } else { lean_7480 });
        return Arr::<f64>::of(vec![(m_7482 + ((c_7481[0] - m_7482) * l_7483)), (m_7482 + ((c_7481[1] - m_7482) * l_7483)), (m_7482 + ((c_7481[2] - m_7482) * l_7483))]);
    }

    fn f_rain__1227(&self, k_8126: &R<S9>, s_8127: &R<S6>) {
        let mut i_8128: i64 = 0;
        let mut q_8129: R<S20> = <R<S20>>::u();
        let mut j_8130: i64 = 0;
        let mut a_8131: f64 = f64::NAN;
        let mut dt_8132: f64 = f64::NAN;
        let mut R_8133: Arr<R<S20>> = <Arr<R<S20>>>::u();
        let mut c_8134: Arr<f64> = <Arr<f64>>::u();
        let mut n_8135: f64 = f64::NAN;
        let mut sl_8136: f64 = f64::NAN;
        let mut Lh_8137: i64 = 0;
        let mut x_8138: i64 = 0;
        let mut y_8139: i64 = 0;
        let mut g_8140: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut X_8141: f64 = f64::NAN;
        let mut Y_8142: f64 = f64::NAN;
        let mut rn_8143: f64 = f64::NAN;
        let mut i_3_11012: i64 = 0;
        let mut i_4_11013: i64 = 0;
        let mut q_3_11015: Arr<f64> = <Arr<f64>>::u();
        let mut a_3_11017: i64 = 0;
        let mut j_3_11020: i64 = 0;
        dt_8132 = k_8126.dt_.get();
        R_8133 = { let t0 = s_8127.rn_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S20>>::of(vec![]); s_8127.rn_.set(t1.clone()); t1 } } };
        c_8134 = self.f_mix_4(&self.f_white_1144_1(0.95, f64::NAN), &Arr::of(vec![220.0, 232.0, 255.0]), 0.35);
        rn_8143 = self.f_clamp_2_0(((self.g_P_7163.d[16].get() - 0.1) * 1.12), 0, 1);
        if !(R_8133.len() != 0) {
            i_8128 = 0;;
            'l1: while (i_8128 < 130) {
                let _ = R_8133.clone().push({ let t2: f64 = ((self.f_hsh_615_0(((i_8128 as f64) * 3.3)) * 150.0) - 20.0); let t3: f64 = (self.f_hsh_615_0(((i_8128 as f64) * 5.1)) * 70.0); let t4: f64 = (30.0 + (self.f_hsh_615_0(((i_8128 as f64) * 9.7)) * 34.0)); let t5: bool = (s_8127.first_.get() && (self.f_hsh_615_0(((i_8128 as f64) * 1.9)) < rn_8143)); let t6: f64 = self.f_hsh_615_0(((i_8128 as f64) * 1.9)); let t7: f64 = ((i_8128 % 3) as f64); R::new(S20 { x_: Cell::new(t2), y_: Cell::new(t3), g_: Cell::new(t4), on_: Cell::new(t5), r_: Cell::new(t6), d_: Cell::new(t7) }) });
                i_8128 = i_8128 + 1;
            }
        }
        g_8140 = { let t8 = s_8127.rg_.get(); if t8.some() { t8 } else { {  let t9 = Arr::<Arr<f64>>::of(vec![]); s_8127.rg_.set(t9.clone()); t9 } } };;
        sl_8136 = (m::min(0.85, (self.g_P_7163.d[5].get() * 0.62)) + 0.04);;
        i_3_11012 = 0;;
        'l2: while (i_3_11012 < 130) {
            'c2: {
                q_8129 = R_8133.get(i_3_11012);;
                a_8131 = (((if tr(q_8129.d_.get()) { 58 } else { 44 }) as f64) * (0.9 + (q_8129.r_.get() * 0.2)));;
                {  let t10 = q_8129.y_.get(); let t11 = (t10 + (a_8131 * dt_8132)); q_8129.y_.set(t11);  };
                {  let t12 = q_8129.x_.get(); let t13 = (t12 + ((a_8131 * sl_8136) * dt_8132)); q_8129.x_.set(t13);  };
                if (q_8129.y_.get() > q_8129.g_.get()) {
                    if ((q_8129.on_.get() && (q_8129.x_.get() > 0.0)) && (q_8129.x_.get() < 128.0)) {
                        let _ = g_8140.push(Arr::<f64>::of(vec![(i64f(m::floor(q_8129.x_.get())) as f64), (i64f(m::floor(q_8129.g_.get())) as f64), 0.0]));
                    }
                    q_8129.y_.set((-4.0 - (self.rng.next() * 14.0)));;
                    q_8129.x_.set(((self.rng.next() * (128.0 + ((34.0 * sl_8136) * 2.0))) - (60.0 * sl_8136)));;
                    q_8129.g_.set((29.0 + (self.rng.next() * 35.0)));;
                    q_8129.on_.set((self.rng.next() < rn_8143));;
                }
                if !q_8129.on_.get() {
                    break 'c2;
                }
                Lh_8137 = i64f(m::round((((if tr(q_8129.d_.get()) { 4 } else { 2 }) as f64) + (self.g_P_7163.d[11].get() * 4.0))));;
                j_8130 = 0;;
                'l3: while (j_8130 < Lh_8137) {
                    x_8138 = i64f(m::floor((q_8129.x_.get() - ((j_8130 as f64) * sl_8136))));;
                    y_8139 = i64f(m::floor((q_8129.y_.get() - (j_8130 as f64))));;
                    if (((((x_8138 >= 0) && (x_8138 < 128)) && (y_8139 >= 0)) && (y_8139 < 64)) && !(self.g_G_7134.r().dry_.r().geti(((y_8139 * 128) + x_8138)) != 0)) {
                        self.f_bl3_618_0((((y_8139 * 128) + x_8138) * 3), &c_8134, ((if tr(q_8129.d_.get()) { 0.6 } else { 0.34 }) * (1.0 - (((j_8130 as f64) / (Lh_8137 as f64)) * 0.6))));
                    }
                    j_8130 = j_8130 + 1;
                }
            }
            i_3_11012 = i_3_11012 + 1;
        }
        if (g_8140.len() > 40) {
            let _ = g_8140.splice(0.0, ((g_8140.len() - 40) as f64), vec![]);
        }
        i_4_11013 = (g_8140.len() - 1);;
        'l4: while (i_4_11013 >= 0) {
            'c4: {
                q_3_11015 = g_8140.get(i_4_11013);;
                {  let t14 = q_3_11015.get(2); let t15 = (t14 + (dt_8132 * 1.6)); q_3_11015.set(2, t15);  };
                if (q_3_11015.get(2) >= 1.0) {
                    let _ = g_8140.splice((i_4_11013 as f64), 1.0, vec![]);
                    break 'c4;
                }
                n_8135 = ((q_3_11015.get(1) * 128.0) + q_3_11015.get(0));;
                if (self.g_G_7134.r().dry_.r().getif(n_8135) != 0) {
                    break 'c4;
                }
                if (self.g_G_7134.r().wm_.r().getif(n_8135) != 0) {
                    a_3_11017 = (1 + i64f(m::floor((q_3_11015.get(2) * 2.4))));;
                    Y_8142 = (0.75 * (1.0 - q_3_11015.get(2)));;
                    if (q_3_11015.get(2) < 0.25) {
                        self.f_px_20_1(q_3_11015.get(0), q_3_11015.get(1), &c_8134, 0.95);
                        self.f_px_20_1(q_3_11015.get(0), (q_3_11015.get(1) - 1.0), &c_8134, 0.7);
                    }
                    j_3_11020 = (-1);;
                    'l5: while (j_3_11020 < 2) {
                        X_8141 = (q_3_11015.get(0) + ((j_3_11020 * a_3_11017) as f64));;
                        if (((X_8141 >= 0.0) && (X_8141 < 128.0)) && (self.g_G_7134.r().wm_.r().getif(((q_3_11015.get(1) * 128.0) + X_8141)) != 0)) {
                            self.f_px_20_1(X_8141, q_3_11015.get(1), &c_8134, Y_8142);
                        }
                        j_3_11020 = (j_3_11020 + 2);;
                    }
                } else {
                    if (((q_3_11015.get(2) < 0.45) && (q_3_11015.get(1) > 40.0)) && ((q_3_11015.get(0) > 52.0) || ((i32f(q_3_11015.get(0)) & i32i(1)) != 0))) {
                        self.f_px_20_1((q_3_11015.get(0) - 1.0), (q_3_11015.get(1) - 1.0), &c_8134, 0.6);
                        self.f_px_20_1((q_3_11015.get(0) + 1.0), (q_3_11015.get(1) - 1.0), &c_8134, 0.6);
                    }
                }
            }
            i_4_11013 = i_4_11013 - 1;
        }
    }

    fn f_inn_1225(&self, x_8122: i64, y_8123: i64) -> i64 {
        return { let t0 = ({ let t1 = { let t2 = { let t3 = (x_8122 >= 0); if t3 { (x_8122 < 128) } else { t3 } }; if t2 { (y_8123 >= 0) } else { t2 } }; if t1 { (y_8123 < 64) } else { t1 } } as i64); if (t0 != 0) { self.g_G_7134.r().dry_.r().geti(((y_8123 * 128) + x_8122)) } else { t0 } };
    }

    fn f_flakes_1228(&self, k_8144: &R<S9>, s_8145: &R<S6>) {
        let mut i_8146: i64 = 0;
        let mut q_8147: R<S21> = <R<S21>>::u();
        let mut dt_8148: f64 = f64::NAN;
        let mut t_8149: f64 = f64::NAN;
        let mut n_8150: f64 = f64::NAN;
        let mut x_8151: i64 = 0;
        let mut y_8152: i64 = 0;
        let mut st_8153: f64 = f64::NAN;
        let mut fk_8154: f64 = f64::NAN;
        let mut F_8155: Arr<R<S21>> = <Arr<R<S21>>>::u();
        let mut wc_8156: Arr<f64> = <Arr<f64>>::u();
        let mut sc__8157: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_11027: i64 = 0;
        let mut x_2_11029: f64 = f64::NAN;
        let mut y_2_11031: f64 = f64::NAN;
        dt_8148 = k_8144.dt_.get();
        t_8149 = k_8144.t_.get();
        st_8153 = self.f_clamp_2_0(((self.g_P_7163.d[18].get() - 0.25) * 1.35), 0, 1);
        fk_8154 = self.f_clamp_2_0(((self.g_P_7163.d[19].get() - 0.25) * 1.35), 0, 1);
        F_8155 = { let t0 = s_8145.fk_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S21>>::of(vec![]); s_8145.fk_.set(t1.clone()); t1 } } };
        wc_8156 = self.f_mix_4(&self.f_white_1144_1(0.95, f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        sc__8157 = self.f_mix_4(&wc_8156, &self.g_CUR_7165.r().get(5), 0.15);
        if !(F_8155.len() != 0) {
            i_8146 = 0;;
            'l1: while (i_8146 < 90) {
                let _ = F_8155.clone().push({ let t2: f64 = (self.f_hsh_615_0(((i_8146 as f64) * 4.1)) * 128.0); let t3: f64 = (self.f_hsh_615_0(((i_8146 as f64) * 6.3)) * 64.0); let t4: f64 = ((if !s_8145.first_.get() { 0 } else { (if (self.f_hsh_615_0(((i_8146 as f64) * 2.3)) < fk_8154) { 1 } else { (if ((i_8146 < 64) && (self.f_hsh_615_0(((i_8146 as f64) * 2.3)) < st_8153)) { 2 } else { 0 }) }) }) as f64); let t5: f64 = (6.0 + (self.f_hsh_615_1(i_8146) * 5.0)); let t6: bool = ((i_8146 % 3) == 0); R::new(S21 { x_: Cell::new(t2), y_: Cell::new(t3), on_: Cell::new(t4), v_: Cell::new(t5), b_: Cell::new(t6) }) });
                i_8146 = i_8146 + 1;
            }
        }
        i_3_11027 = 0;;
        'l2: while (i_3_11027 < 90) {
            'c2: {
                q_8147 = F_8155.get(i_3_11027);;
                {  let t7 = q_8147.y_.get(); let t8 = (t7 + (dt_8148 * (if (q_8147.on_.get() == 2.0) { 30.0 } else { q_8147.v_.get() }))); q_8147.y_.set(t8);  };
                {  let t9 = q_8147.x_.get(); let t10 = (t9 + ((dt_8148 * (1.0 + (self.g_P_7163.d[5].get() * 26.0))) * ((if (q_8147.on_.get() == 2.0) { 3 } else { 1 }) as f64))); q_8147.x_.set(t10);  };
                x_8151 = i64f(m::floor(self.f_clamp_2_0(q_8147.x_.get(), 0, 127)));;
                y_8152 = i64f(m::floor(self.f_clamp_2_0(q_8147.y_.get(), 0, 63)));;
                if ((q_8147.y_.get() > (if q_8147.b_.get() { 63.0 } else { (50.0 + (13.0 * self.f_hsh_615_1((i_3_11027 * 8)))) })) || ((((q_8147.y_.get() > 0.0) && (self.g_G_7134.r().wm_.r().geti(((y_8152 * 128) + x_8151)) != 0)) && (q_8147.on_.get() == 1.0)) && (self.f_hsh_615_1(((i_3_11027 * 3) + i64f(m::floor(q_8147.y_.get())))) > 0.8))) {
                    q_8147.y_.set((-2.0 - (self.rng.next() * 8.0)));;
                    q_8147.x_.set(((self.rng.next() * 134.0) - 5.0));;
                    n_8150 = self.rng.next();;
                    q_8147.on_.set(((if (n_8150 < fk_8154) { 1 } else { (if ((i_3_11027 < 64) && (self.rng.next() < st_8153)) { 2 } else { 0 }) }) as f64));;
                }
                if !tr(q_8147.on_.get()) {
                    break 'c2;
                }
                x_2_11029 = (q_8147.x_.get() + (if (q_8147.on_.get() == 1.0) { (m::sin(((t_8149 * 0.8) + (i_3_11027 as f64))) * 2.0) } else { 0.0 }));;
                y_2_11031 = q_8147.y_.get();;
                if (self.f_inn_1225(i64f(m::floor(x_2_11029)), i64f(m::floor(y_2_11031))) != 0) {
                    break 'c2;
                }
                if (q_8147.on_.get() == 2.0) {
                    self.f_px_20_1(x_2_11029, y_2_11031, &sc__8157, 0.9);
                    self.f_px_20_1(x_2_11029, (y_2_11031 - 1.0), &sc__8157, 0.6);
                    if q_8147.b_.get() {
                        self.f_px_20_1((x_2_11029 + 1.0), y_2_11031, &sc__8157, 0.8);
                        self.f_px_20_1(x_2_11029, (y_2_11031 - 2.0), &sc__8157, 0.35);
                    }
                } else {
                    self.f_px_20_1(x_2_11029, y_2_11031, &wc_8156, 0.95);
                    if q_8147.b_.get() {
                        self.f_px_20_1((x_2_11029 + 1.0), y_2_11031, &wc_8156, 0.8);
                        self.f_px_20_1(x_2_11029, (y_2_11031 + 1.0), &wc_8156, 0.8);
                        self.f_px_20_1((x_2_11029 + 1.0), (y_2_11031 + 1.0), &wc_8156, 0.6);
                    }
                }
            }
            i_3_11027 = i_3_11027 + 1;
        }
    }

    fn f_px_20_3(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8253: i64 = 0;
        let mut y_2_8254: i64 = 0;
        let mut c_2_8255: Arr<f64> = <Arr<f64>>::u();
        x_2_8253 = i64f(m::floor(x_367));;
        y_2_8254 = i64f(m::floor(y_368));;
        if (((((x_2_8253 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8253 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8254 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8254 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8255 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8254 * 128) + x_2_8253) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_8255.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8255.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8255.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8255.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8255.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8255.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_rings_1230(&self, k_8170: &R<S9>, g_8171: &Arr<Arr<f64>>, c_8172: &Arr<f64>) {
        let mut i_8173: i64 = 0;
        let mut q_8174: Arr<f64> = <Arr<f64>>::u();
        let mut a_8175: i64 = 0;
        let mut j_8176: i64 = 0;
        let mut X_8177: f64 = f64::NAN;
        let mut Y_8178: f64 = f64::NAN;
        if (g_8171.len() > 40) {
            let _ = g_8171.splice(0.0, ((g_8171.len() - 40) as f64), vec![]);
        }
        i_8173 = (g_8171.len() - 1);;
        'l1: while (i_8173 >= 0) {
            'c1: {
                q_8174 = g_8171.get(i_8173);;
                {  let t0 = q_8174.get(2); let t1 = (t0 + (k_8170.dt_.get() * 1.6)); q_8174.set(2, t1);  };
                if (q_8174.get(2) >= 1.0) {
                    let _ = g_8171.splice((i_8173 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_8175 = (1 + i64f(m::floor((q_8174.get(2) * 2.4))));;
                Y_8178 = (0.8 * (1.0 - q_8174.get(2)));;
                if (q_8174.get(2) < 0.3) {
                    self.f_px_20_1(q_8174.get(0), (q_8174.get(1) - 1.0), &c_8172, 0.95);
                    self.f_px_20_1(q_8174.get(0), (q_8174.get(1) - 2.0), &c_8172, 0.7);
                }
                j_8176 = (-1);;
                'l2: while (j_8176 < 2) {
                    X_8177 = (q_8174.get(0) + ((j_8176 * a_8175) as f64));;
                    if (((X_8177 >= 0.0) && (X_8177 < 128.0)) && (self.g_G_7134.r().wm_.r().getif(((q_8174.get(1) * 128.0) + X_8177)) != 0)) {
                        self.f_px_20_1(X_8177, q_8174.get(1), &c_8172, Y_8178);
                    }
                    j_8176 = (j_8176 + 2);;
                }
            }
            i_8173 = i_8173 - 1;
        }
    }

    fn f_hail__1229(&self, k_8158: &R<S9>, s_8159: &R<S6>) {
        let mut i_8160: i64 = 0;
        let mut q_8161: R<S22> = <R<S22>>::u();
        let mut dt_8162: f64 = f64::NAN;
        let mut n_8163: i64 = 0;
        let mut x_8164: i64 = 0;
        let mut g_8165: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wc_8166: Arr<f64> = <Arr<f64>>::u();
        let mut wd_8167: Arr<f64> = <Arr<f64>>::u();
        let mut hl_8168: f64 = f64::NAN;
        let mut Q_8169: Arr<R<S22>> = <Arr<R<S22>>>::u();
        let mut i_3_11035: i64 = 0;
        dt_8162 = k_8158.dt_.get();
        g_8165 = { let t0 = s_8159.rg_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<Arr<f64>>::of(vec![]); s_8159.rg_.set(t1.clone()); t1 } } };
        wc_8166 = self.f_mix_4(&self.f_white_1144_1(0.95, f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        wd_8167 = self.f_mix_4(&wc_8166, &Arr::of(vec![144.0, 176.0, 208.0]), 0.4);
        hl_8168 = self.f_clamp_2_0(((self.g_P_7163.d[17].get() - 0.25) * 1.35), 0, 1);
        Q_8169 = { let t2 = s_8159.hb_.get(); if t2.some() { t2 } else { {  let t3 = Arr::<R<S22>>::of(vec![]); s_8159.hb_.set(t3.clone()); t3 } } };
        if !(Q_8169.len() != 0) {
            i_8160 = 0;;
            'l1: while (i_8160 < 42) {
                let _ = Q_8169.clone().push({ let t4: f64 = (self.f_hsh_615_0(((i_8160 as f64) * 4.7)) * 128.0); let t5: f64 = ((self.f_hsh_615_0(((i_8160 as f64) * 5.9)) * 60.0) - 4.0); let t6: f64 = 0.0; let t7: f64 = 58.0; let t8: f64 = 0.0; let t9: f64 = 1e-9; let t10: bool = (s_8159.first_.get() && (self.f_hsh_615_0(((i_8160 as f64) * 3.9)) < hl_8168)); R::new(S22 { x_: Cell::new(t4), y_: Cell::new(t5), g_: Cell::new(t6), v_: Cell::new(t7), b_: Cell::new(t8), k_: Cell::new(t9), on_: Cell::new(t10) }) });
                i_8160 = i_8160 + 1;
            }
        }
        i_3_11035 = 0;;
        'l2: while (i_3_11035 < 42) {
            'c2: {
                q_8161 = Q_8169.get(i_3_11035);;
                if !tr(q_8161.g_.get()) {
                    {  let t11 = (if ((q_8161.x_.get() < 28.0) && ((i_3_11035 % 2) != 0)) { (25.0 + (self.f_hsh_615_1(i_3_11035) * 4.0)) } else { (32.0 + (self.f_hsh_615_0((((i_3_11035 as f64) * 8.1) + q_8161.x_.get())) * 29.0)) }); q_8161.g_.set(t11); };
                    if ((q_8161.x_.get() < 29.0) && (q_8161.g_.get() > 29.0)) {
                        q_8161.g_.set(m::max(52.0, q_8161.g_.get()));;
                    }
                }
                {  let t12 = q_8161.v_.get(); let t13 = (t12 + ((130.0 * dt_8162) * ((if tr(q_8161.b_.get()) { 1 } else { 0 }) as f64))); q_8161.v_.set(t13);  };
                {  let t14 = q_8161.y_.get(); let t15 = (t14 + (q_8161.v_.get() * dt_8162)); q_8161.y_.set(t15);  };
                {  let t16 = q_8161.x_.get(); let t17 = (t16 + (dt_8162 * (if tr(q_8161.b_.get()) { q_8161.k_.get() } else { 7.0 }))); q_8161.x_.set(t17);  };
                if ((q_8161.y_.get() >= q_8161.g_.get()) && (q_8161.v_.get() > 0.0)) {
                    x_8164 = self.f_clamp_2_3(i64f(m::floor(q_8161.x_.get())), 0, 127);;
                    n_8163 = ((i64f(m::floor(self.f_clamp_2_0(q_8161.g_.get(), 0, 63))) * 128) + x_8164);;
                    if ((q_8161.b_.get() < 2.0) && !(self.g_G_7134.r().wm_.r().geti(n_8163) != 0)) {
                        q_8161.y_.set(q_8161.g_.get());;
                        {  let t18 = q_8161.b_.get(); let n_ = t18 + 1.0; q_8161.b_.set(n_);  };
                        q_8161.v_.set(((if (q_8161.b_.get() == 1.0) { (-34) } else { (-18) }) as f64));;
                        q_8161.k_.set((((self.rng.next() - 0.5) * 26.0) + ((if (q_8161.g_.get() < 30.0) { 14 } else { 0 }) as f64)));;
                    } else {
                        if (q_8161.on_.get() && (self.g_G_7134.r().wm_.r().geti(n_8163) != 0)) {
                            let _ = g_8165.push(Arr::<f64>::of(vec![(x_8164 as f64), (i64f(m::floor(q_8161.g_.get())) as f64), 0.0]));
                        }
                        q_8161.y_.set((-3.0 - (self.rng.next() * 30.0)));;
                        q_8161.x_.set((self.rng.next() * 128.0));;
                        q_8161.g_.set(0.0);;
                        q_8161.v_.set(58.0);;
                        q_8161.b_.set(0.0);;
                        q_8161.on_.set((self.rng.next() < hl_8168));;
                    }
                }
                if (!q_8161.on_.get() || (self.f_inn_1225(i64f(m::floor(q_8161.x_.get())), i64f(m::floor(q_8161.y_.get()))) != 0)) {
                    break 'c2;
                }
                self.f_px_20_3(q_8161.x_.get(), q_8161.y_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 1);
                self.f_px_20_3((q_8161.x_.get() + 1.0), q_8161.y_.get(), &wc_8166, 1);
                self.f_px_20_3(q_8161.x_.get(), (q_8161.y_.get() + 1.0), &wc_8166, 1);
                self.f_px_20_3((q_8161.x_.get() + 1.0), (q_8161.y_.get() + 1.0), &wd_8167, 1);
            }
            i_3_11035 = i_3_11035 + 1;
        }
        if (self.g_P_7163.d[16].get() < 0.02) {
            self.f_rings_1230(&k_8158, &g_8165, &wc_8166);
        }
    }

    fn f_lit_1143_5(&self, c_7468: &Arr<f64>, L_7469: f64, bo_7470: f64) -> Arr<f64> {
        let mut r_7471: Arr<f64> = <Arr<f64>>::u();
        let mut i_7472: i64 = 0;
        let mut j_7473: i64 = 0;
        let mut m_7474: f64 = f64::NAN;
        let mut w_7475: f64 = f64::NAN;
        let mut l_7476: f64 = f64::NAN;
        let mut u_7477: f64 = f64::NAN;
        let mut q_7478: f64 = f64::NAN;
        let mut j_3_10729: i64 = 0;
        r_7471 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7474 = (((c_7468.get(0) * 0.3) + (c_7468.get(1) * 0.55)) + (c_7468.get(2) * 0.15));
        i_7472 = 0;;
        'l1: while (i_7472 < 3) {
            'c1: {
                w_7475 = self.g_HWT_7166.r().get(i_7472);;
                if (w_7475 < 0.001) {
                    break 'c1;
                }
                l_7476 = L_7469;;
                q_7478 = (if (i_7472 != 0) { 0.74 } else { 0.97 });;
                j_7473 = 0;;
                'l2: while (j_7473 < 3) {
                    u_7477 = ((c_7468.get(j_7473) * q_7478) + (m_7474 * (1.0 - q_7478)));;
                    { let t0 = j_7473; let t1 = r_7471.get(t0); let t2 = (t1 + (((w_7475 * u_7477) * (((self.g_SK_7164.r().at(i_7472).at(3).get(j_7473) * (1.0 - l_7476)) * (if (i_7472 != 0) { { let t3 = bo_7470; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7164.r().at(i_7472).at(4).get(j_7473) * l_7476))) / 255.0)); r_7471.set(t0, t2);  };
                    j_7473 = j_7473 + 1;
                }
            }
            i_7472 = i_7472 + 1;
        }
        j_3_10729 = 0;;
        'l3: while (j_3_10729 < 3) {
            r_7471.set(j_3_10729, m::min(255.0, r_7471.get(j_3_10729)));;
            j_3_10729 = j_3_10729 + 1;
        }
        return r_7471.clone();
    }

    fn f_seeds_1231(&self, k_8179: &R<S9>, s_8180: &R<S6>) {
        let mut i_8181: i64 = 0;
        let mut q_8182: R<S23> = <R<S23>>::u();
        let mut dt_8183: f64 = f64::NAN;
        let mut t_8184: f64 = f64::NAN;
        let mut a_8185: f64 = f64::NAN;
        let mut c_8186: Arr<f64> = <Arr<f64>>::u();
        let mut j_8187: i64 = 0;
        let mut Z_8188: Arr<R<S23>> = <Arr<R<S23>>>::u();
        let mut lc_8189: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_3_11045: i64 = 0;
        dt_8183 = k_8179.dt_.get();
        t_8184 = k_8179.t_.get();
        Z_8188 = { let t0 = s_8180.lf_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S23>>::of(vec![]); s_8180.lf_.set(t1.clone()); t1 } } };
        if !(Z_8188.len() != 0) {
            i_8181 = 0;;
            'l1: while (i_8181 < 12) {
                let _ = Z_8188.clone().push({ let t2: f64 = (self.f_hsh_615_0(((i_8181 as f64) * 3.1)) * 150.0); let t3: f64 = (22.0 + (self.f_hsh_615_0(((i_8181 as f64) * 7.9)) * 32.0)); let t4: bool = (s_8180.first_.get() && (self.f_hsh_615_0(((i_8181 as f64) * 5.5)) < self.g_P_7163.d[5].get())); R::new(S23 { x_: Cell::new(t2), y_: Cell::new(t3), on_: Cell::new(t4) }) });
                i_8181 = i_8181 + 1;
            }
        }
        lc_8189 = Arr::<Arr<f64>>::of(vec![self.f_lit_1143_5(&self.f_C_1(&Arr::of(vec![216.0, 240.0, 128.0])), 0.8, f64::NAN), self.f_lit_1143_5(&self.f_C_1(&Arr::of(vec![184.0, 144.0, 244.0])), 0.8, f64::NAN), self.f_lit_1143_5(&self.f_C_1(&Arr::of(vec![255.0, 240.0, 176.0])), 0.8, f64::NAN)]);
        i_3_11045 = 0;;
        'l2: while (i_3_11045 < 12) {
            'c2: {
                q_8182 = Z_8188.get(i_3_11045);;
                a_8185 = (16.0 + (34.0 * self.f_gust_1134(&k_8179, q_8182.x_.get())));;
                {  let t5 = q_8182.x_.get(); let t6 = (t5 + ((a_8185 * dt_8183) * (0.8 + (0.4 * self.f_hsh_615_1(i_3_11045))))); q_8182.x_.set(t6);  };
                {  let t7 = q_8182.y_.get(); let t8 = (t7 + (((m::sin(((t_8184 * 1.6) + ((i_3_11045 * 2) as f64))) * 7.0) + 1.0) * dt_8183)); q_8182.y_.set(t8);  };
                if (q_8182.x_.get() > 132.0) {
                    q_8182.x_.set((-4.0 - (self.rng.next() * 30.0)));;
                    q_8182.y_.set((20.0 + (self.rng.next() * 34.0)));;
                    q_8182.on_.set((self.rng.next() < ((self.g_P_7163.d[5].get() - 0.3) * 1.5)));;
                }
                if (!q_8182.on_.get() || (self.f_inn_1225(i64f(m::floor(q_8182.x_.get())), i64f(m::floor(q_8182.y_.get()))) != 0)) {
                    break 'c2;
                }
                c_8186 = lc_8189.get((i_3_11045 % 3));;
                j_8187 = (i64f(m::floor(((t_8184 * 4.0) + (i_3_11045 as f64)))) % 3);;
                self.f_px_20_1(q_8182.x_.get(), q_8182.y_.get(), &c_8186, f64::NAN);
                self.f_px_20_1((q_8182.x_.get() + 1.0), (q_8182.y_.get() + ((if (j_8187 == 1) { 1 } else { 0 }) as f64)), &c_8186, f64::NAN);
                if (j_8187 == 2) {
                    self.f_px_20_1(q_8182.x_.get(), (q_8182.y_.get() + 1.0), &c_8186, f64::NAN);
                }
            }
            i_3_11045 = i_3_11045 + 1;
        }
    }

    fn f_falling_1226(&self, k_8124: &R<S9>, s_8125: &R<S6>) {
        if ((self.g_P_7163.d[16].get() > 0.02) || s_8125.rn_.get().some()) {
            self.f_rain__1227(&k_8124, &s_8125);
        }
        if (((self.g_P_7163.d[18].get() > 0.02) || (self.g_P_7163.d[19].get() > 0.02)) || s_8125.fk_.get().some()) {
            self.f_flakes_1228(&k_8124, &s_8125);
        }
        if ((self.g_P_7163.d[17].get() > 0.02) || s_8125.hb_.get().some()) {
            self.f_hail__1229(&k_8124, &s_8125);
        }
        if ((self.g_P_7163.d[5].get() > 0.2) || s_8125.lf_.get().some()) {
            self.f_seeds_1231(&k_8124, &s_8125);
        }
    }

    fn f_anon_1232(&self, c_8190: &R<S7>, o_8191: &R<S0>) {
        let l_g_NN_7201 = self.g_NN_7201.sl();
        let mut k_8192: R<S9> = <R<S9>>::u();
        let mut s_8193: R<S6> = <R<S6>>::u();
        let mut sc_8194: Sym = Sym(0);
        let mut f_8195: R<S10> = <R<S10>>::u();
        let mut i_8196: i64 = 0;
        k_8192 = self.f_wk_88(&c_8190, &o_8191);
        s_8193 = { let t0 = c_8190.st_.r().smr_.get(); if t0.some() { t0 } else { { let t1 = c_8190.st_.get(); let t2 = R::new(S6 { wt_: JC::new(<R<S14>>::u()), first_: Cell::new(false), hw_: JC::new(<Ta<f64>>::u()), bow_: Cell::new(f64::NAN), bi_: Cell::new(f64::NAN), g_: JC::new(<NMap<f64>>::u()), sc_: Cell::new(Sym(0)), hr_: Cell::new(f64::NAN), ka_: Cell::new(f64::NAN), kh_: Cell::new(f64::NAN), gt_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), dd_: Cell::new(f64::NAN), sunx_: Cell::new(f64::NAN), br_: Cell::new(f64::NAN), brt_: Cell::new(f64::NAN), surf_: Cell::new(f64::NAN), sura_: Cell::new(f64::NAN), sury_: Cell::new(f64::NAN), wt2_: Cell::new(f64::NAN), ph_: JC::new(<Ta<f64>>::u()), cl_: Cell::new(f64::NAN), e_: JC::new(<R<S15>>::u()), sf_: JC::new(<R<S16>>::u()), mo_: Cell::new(f64::NAN), hr__: JC::new(<Arr<R<S17>>>::u()), pl__: JC::new(<Arr<R<S18>>>::u()), dr_: JC::new(<Arr<R<S19>>>::u()), rn_: JC::new(<Arr<R<S20>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), fk_: JC::new(<Arr<R<S21>>>::u()), hb_: JC::new(<Arr<R<S22>>>::u()), lf_: JC::new(<Arr<R<S23>>>::u()) }); t1.smr_.set(t2.clone()); t2 } } };
        if !self.g_G_7134.get().some() {
            self.f_build_1121();
        }
        k_8192.smr_.set(s_8193.clone());;
        sc_8194 = self.f_state_1142(&k_8192, &s_8193, &o_8191);;
        self.f_events_1211(&k_8192, &s_8193);
        self.f_storm__1159(&k_8192, &s_8193);
        f_8195 = R::new(S10 { a_: Cell::new((if tr(s_8193.sf_.r().on_.get()) { s_8193.sf_.r().flash_.get() } else { 0.0 })) });;
        self.g_P_7163.d[29].set((f_8195.a_.get() * 0.9));;
        self.f_heaven_1148(&k_8192, &s_8193);
        self.f_clouds_1164(&k_8192, &s_8193);
        self.f_land_1176(&k_8192, &s_8193);
        self.f_caveglow_1197(&k_8192, f_8195.a_.get());
        if (s_8193.e_.r().n_.get() == Sym(148)) {
            self.f_avalanche_1219(&k_8192, &s_8193, s_8193.e_.r().t_.get());
        }
        self.f_plumes_1224(&k_8192, &s_8193);
        if !(s_8193.bow_.get().is_nan()) {
            {  let t3 = s_8193.bow_.get(); let t4 = (t3 + k_8192.dt_.get()); s_8193.bow_.set(t4);  };
            if (s_8193.bow_.get() > 80.0) {
                s_8193.bow_.set(f64::NAN);;
            }
        }
        {  let t5 = self.f_clamp_2_0((s_8193.bi_.get() + (if ((s_8193.bow_.get() > 5.0) && (s_8193.hr_.get() == 0.0)) { (k_8192.dt_.get() / 7.0) } else { ((-k_8192.dt_.get()) / 11.0) })), 0, 1); s_8193.bi_.set(t5); };
        self.f_bow__1165(72, 44, 40, 6, ((self.f_smooth01_150_0(s_8193.bi_.get(), 0, 1) * 0.6) * s_8193.hw_.r().get(0)));
        if (f_8195.a_.get() > 0.01) {
            self.f_mirrored_1189(&k_8192, &s_8193, f_8195.a_.get());
        }
        self.f_sparkle_1181(&k_8192, &s_8193);
        self.f_waves_1178(&k_8192, &s_8193);
        self.f_rollers_1179(&k_8192);
        self.f_hailraft_1184(&k_8192, &s_8193);
        self.f_plates_1186(&k_8192, &s_8193);
        self.f_drift_1209(&k_8192, &s_8193);
        self.f_happen_1223(&k_8192, &s_8193);
        self.f_spray_1190(&k_8192, &s_8193);
        self.f_torn_1182(&k_8192, &s_8193);
        self.f_drips_1196(&k_8192, &s_8193);
        self.f_mist_1195(&k_8192);
        self.f_steam_1183(&k_8192, &s_8193);
        self.f_larches_1199(&k_8192);
        if (s_8193.e_.r().n_.get() == Sym(150)) {
            self.f_slip_1221(&k_8192, &s_8193, s_8193.e_.r().t_.get());
        }
        self.f_flowers_1205(&k_8192, &s_8193);
        if (f_8195.a_.get() > 0.01) {
            i_8196 = (14 * 128);;
            'l1: while (i_8196 < 8192) {
                if (((l_g_NN_7201.geti(i_8196) != 0) && (l_g_NN_7201.geti(i_8196) < 70)) && (self.g_G_7134.r().sh_.r().geti(i_8196) > 3)) {
                    self.f_bl3_618_1((i_8196 * 3), [240.0, 226.0, 255.0], (f_8195.a_.get() * 0.42));
                }
                i_8196 = i_8196 + 1;
            }
        }
        self.f_falling_1226(&k_8192, &s_8193);
        s_8193.first_.set(false);;
    }

    fn f___frame_1234(&self, op_8198: f64, t_8199: f64, dt_8200: f64, tod_8201: Sym, wx_8202: Sym, wind_8203: f64, page_8204: Sym, haze_8205: f64, lights_8206: bool, k_8207: f64, tt_8208: f64, p_8209: f64) {
        let mut o_8210: R<S0> = <R<S0>>::u();
        if (op_8198 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), smr_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_8210 = R::new(S0 { tod_: Cell::new(tod_8201), wx_: Cell::new(wx_8202), wind_: Cell::new(wind_8203), haze_: Cell::new(haze_8205), lights_: Cell::new(lights_8206), future_: Cell::new(wx_8202), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_8204) });
        self.g___c_308.t_.set(t_8199);;
        self.g___c_308.dt_.set(dt_8200);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1232(&self.g___c_308, &o_8210);
        self.f_noClip_19();
    }
}
