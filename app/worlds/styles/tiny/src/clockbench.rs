// Converted from the JS world "clockbench" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("clockbench.bin");
static BLOBS: [&[u8]; 32] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/e45ca1f5f4.bin"), include_bytes!("blobs/8a3ec654e4.bin"), include_bytes!("blobs/21647ffaa5.bin"), include_bytes!("blobs/d3cb067bf7.bin"), include_bytes!("blobs/9ef8344963.bin"), include_bytes!("blobs/a981eb13a4.bin"), include_bytes!("blobs/0b608e8dd4.bin"), include_bytes!("blobs/4fcf6fbfa1.bin"), include_bytes!("blobs/77aa14bdd3.bin"), include_bytes!("blobs/ecc11f9ca5.bin"), include_bytes!("blobs/a1e1874954.bin"), include_bytes!("blobs/5bff21630f.bin"), include_bytes!("blobs/8ec58f1ab8.bin"), include_bytes!("blobs/7d3d8d30fc.bin"), include_bytes!("blobs/20e01aa672.bin"), include_bytes!("blobs/4ead833444.bin"), include_bytes!("blobs/bef0161c46.bin"), include_bytes!("blobs/8a5a38775e.bin"), include_bytes!("blobs/b8bd0e775f.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    clockbench_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), clockbench_: Ld::ld(r) } } }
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
    a_: JC<Ta<f64>>,
    ph_: Cell<f64>,
    t_: Cell<f64>,
    w_: JC<Ta<f64>>,
    h_: JC<Ta<f64>>,
    p_: JC<Ta<f64>>,
    cl_: Cell<f64>,
    cs_: Cell<f64>,
    bar_: Cell<f64>,
    lev_: Cell<f64>,
    op_: Cell<f64>,
    ice_: Cell<f64>,
    str_: Cell<f64>,
    ham_: Cell<f64>,
    ring_: Cell<f64>,
    lit_: Cell<f64>,
    run_: Cell<f64>,
    sea_: Cell<f64>,
    mil_: Cell<f64>,
    bal_: Cell<f64>,
    big_: Cell<f64>,
    lay_: Cell<f64>,
    slt_: Cell<f64>,
    px_: Cell<f64>,
    low_: Cell<f64>,
    hit_: Cell<f64>,
    zt_: Cell<f64>,
    zig_: Cell<f64>,
    bg_: JC<R<S13>>,
    sf_: JC<R<S15>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { a_: Ld::ld(r), ph_: Ld::ld(r), t_: Ld::ld(r), w_: Ld::ld(r), h_: Ld::ld(r), p_: Ld::ld(r), cl_: Ld::ld(r), cs_: Ld::ld(r), bar_: Ld::ld(r), lev_: Ld::ld(r), op_: Ld::ld(r), ice_: Ld::ld(r), str_: Ld::ld(r), ham_: Ld::ld(r), ring_: Ld::ld(r), lit_: Ld::ld(r), run_: Ld::ld(r), sea_: Ld::ld(r), mil_: Ld::ld(r), bal_: Ld::ld(r), big_: Ld::ld(r), lay_: Ld::ld(r), slt_: Ld::ld(r), px_: Ld::ld(r), low_: Ld::ld(r), hit_: Ld::ld(r), zt_: Ld::ld(r), zig_: Ld::ld(r), bg_: Ld::ld(r), sf_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S20>>,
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
static K_S11: [Sym; 3] = [Sym(186), Sym(136), Sym(135)];
#[inline] fn K_S11_(k: Sym) -> Option<usize> { match k.0 { 186 => Some(0), 136 => Some(1), 135 => Some(2), _ => None } }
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
    a_: Cell<f64>,
    b_: Cell<f64>,
    u_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { a_: Ld::ld(r), b_: Ld::ld(r), u_: Ld::ld(r) } } }
pub struct S14 {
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
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S15 {
    m_: JC<R<S16>>,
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
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S16 {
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
    en_: JC<Arr<R<S17>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S17 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S18 {
    n_: Cell<f64>,
    R_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    o_: Cell<f64>,
    s_: Cell<f64>,
    ri_: Cell<f64>,
    rh_: Cell<f64>,
    sp_: Cell<f64>,
    sw_: Cell<f64>,
    m_: Cell<f64>,
    k_: Cell<f64>,
    px_: JC<Ta<i16>>,
    py_: JC<Ta<i16>>,
    r_: JC<Ta<f32>>,
    u_: JC<Ta<f32>>,
    nx_: JC<Ta<f32>>,
    ny_: JC<Ta<f32>>,
    z_: JC<Ta<u8>>,
    c_: JC<Ta<f32>>,
    ex_: JC<Ta<f32>>,
    ey_: JC<Ta<f32>>,
    eg_: JC<Ta<f32>>,
    Ra_: Cell<f64>,
    Rr_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { n_: Ld::ld(r), R_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), o_: Ld::ld(r), s_: Ld::ld(r), ri_: Ld::ld(r), rh_: Ld::ld(r), sp_: Ld::ld(r), sw_: Ld::ld(r), m_: Ld::ld(r), k_: Ld::ld(r), px_: Ld::ld(r), py_: Ld::ld(r), r_: Ld::ld(r), u_: Ld::ld(r), nx_: Ld::ld(r), ny_: Ld::ld(r), z_: Ld::ld(r), c_: Ld::ld(r), ex_: Ld::ld(r), ey_: Ld::ld(r), eg_: Ld::ld(r), Ra_: Ld::ld(r), Rr_: Ld::ld(r) } } }
pub struct S19 {
    sun_: Cell<f64>,
    moon_: Cell<f64>,
    star_: Cell<f64>,
    hill_: Cell<f64>,
    white_: Cell<f64>,
    puff_: Cell<f64>,
    grey_: Cell<f64>,
    dark_: Cell<f64>,
    sea_: Cell<f64>,
    high_: Cell<f64>,
    wild_: Cell<f64>,
    ship_: Cell<f64>,
    ark_: Cell<f64>,
    vane_: Cell<f64>,
    glass_: Cell<f64>,
    lamp_: Cell<f64>,
    rods_: Cell<f64>,
    all_: Cell<f64>,
    mill_: Cell<f64>,
    hail_: Cell<f64>,
    flake_: Cell<f64>,
    bolt_: Cell<f64>,
    spark_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { sun_: Ld::ld(r), moon_: Ld::ld(r), star_: Ld::ld(r), hill_: Ld::ld(r), white_: Ld::ld(r), puff_: Ld::ld(r), grey_: Ld::ld(r), dark_: Ld::ld(r), sea_: Ld::ld(r), high_: Ld::ld(r), wild_: Ld::ld(r), ship_: Ld::ld(r), ark_: Ld::ld(r), vane_: Ld::ld(r), glass_: Ld::ld(r), lamp_: Ld::ld(r), rods_: Ld::ld(r), all_: Ld::ld(r), mill_: Ld::ld(r), hail_: Ld::ld(r), flake_: Ld::ld(r), bolt_: Ld::ld(r), spark_: Ld::ld(r) } } }
pub struct S20 {
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 {  } } }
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
    g_PG_5948: Arr<Sym>,
    g_TB_5950: Arr<Arr<Ta<f64>>>,
    g_RAMP_5952: Arr<Arr<[f64; 3]>>,
    g_LUTS_5960: Ta<f32>,
    g_SINT_5972: Ta<f32>,
    g_g1_5977: R<S18>,
    g_g2_5978: R<S18>,
    g_A_5980: JC<Ta<f64>>,
    g_w_5981: JC<Ta<f64>>,
    g_LX_5985: Cell<f64>,
    g_LY_5986: Cell<f64>,
    g_SEE_5987: Cell<f64>,
    g_KEY_5988: Cell<f64>,
    g_LAMP_5989: Cell<f64>,
    g_LMP_5990: Cell<f64>,
    g_BEAM_5991: Cell<f64>,
    g_HAZE_5992: Cell<i64>,
    g_FL_5993: Cell<f64>,
    g_NI_5994: Cell<f64>,
    g_TIM_5996: Cell<f64>,
    g_D0_5997: Cell<f64>,
    g_D1_5998: Cell<f64>,
    g_MASK_5999: Ta<f32>,
    g_LF_6000: Ta<f32>,
    g_CO_6001: Arr<f64>,
    g_MLAMP_6002: Ta<f32>,
    g_MBEAM_6003: Ta<f32>,
    g_MGLOW_6004: Ta<f32>,
    g_MCONE_6005: Ta<f32>,
    g_DIAG_6006: Ta<i16>,
    g_DX_6007: Ta<f32>,
    g_DY_6008: Ta<f32>,
    g_KLX_6009: Cell<f64>,
    g_KLY_6010: Cell<f64>,
    g_KLN_6011: Cell<f64>,
    g_SAMP_6013: Ta<i16>,
    g_SFA_6014: Ta<f32>,
    g_BARL_6015: Ta<f32>,
    g_FRN_6022: Ta<f32>,
    g_STUD_6024: [f64; 4],
    g_FLOW_6029: Arr<f64>,
    g_WAVE_6030: Arr<f64>,
    g_OPEN_6031: Arr<f64>,
    g_ROA_6036: Ta<i8>,
    g_ROB_6037: Ta<i8>,
    g_CLA_6039: Arr<Sym>,
    g_CLB_6040: Arr<Sym>,
    g_H1_6044: Ta<f32>,
    g_ROWB_6046: Ta<u8>,
    g_FNW_6048: Arr<f64>,
    g_LEV_6058: Arr<f64>,
    g_STM_6069: Ta<u8>,
    g_STP_6070: Arr<f64>,
    g_STA_6071: Arr<f64>,
    g_STV_6072: Arr<f64>,
    g_TI_6073: Arr<f64>,
    g_CLP_6074: Cell<bool>,
    g_BGC_6075: Arr<Arr<Arr<[f64; 3]>>>,
    g_PT_6078: R<S19>,
    g_WANT_6080: Arr<Arr<f64>>,
    g_WTMP_6082: Ta<f64>,
    g_PLA_6087: Arr<Arr<f64>>,
    g_C1_6089: [f64; 3],
    g_C2_6090: [f64; 3],
    g_C3_6091: [f64; 3],
    g_C4_6092: [f64; 3],
    g_C5_6093: [f64; 3],
    g_C6_6094: [f64; 3],
    g_C7_6095: [f64; 3],
    g_C8_6096: [f64; 3],
    g_SEAC_6103: Arr<[f64; 3]>,
    g_RC_6108: Arr<[f64; 3]>,
    g_ZIG_6114: Arr<[f64; 2]>,
    g_BZ_6119: Arr<f64>,
    g_SHD_6120: Arr<f64>,
}
impl Core for W {
    const ID: &'static str = "clockbench";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___c_310: Ld::ld(r), g_DATA_3700: Ld::ld(r), g_MAPS_3705: Ld::ld(r), g_NZ_3706: Ld::ld(r), g_C64_3707: Ld::ld(r), g_RAMP_3709: Ld::ld(r), g_GAP_3710: Ld::ld(r), g_BLT_3711: Ld::ld(r), g_PUL_3712: Ld::ld(r), g_PG_5948: Ld::ld(r), g_TB_5950: Ld::ld(r), g_RAMP_5952: Ld::ld(r), g_LUTS_5960: Ld::ld(r), g_SINT_5972: Ld::ld(r), g_g1_5977: Ld::ld(r), g_g2_5978: Ld::ld(r), g_A_5980: Ld::ld(r), g_w_5981: Ld::ld(r), g_LX_5985: Ld::ld(r), g_LY_5986: Ld::ld(r), g_SEE_5987: Ld::ld(r), g_KEY_5988: Ld::ld(r), g_LAMP_5989: Ld::ld(r), g_LMP_5990: Ld::ld(r), g_BEAM_5991: Ld::ld(r), g_HAZE_5992: Ld::ld(r), g_FL_5993: Ld::ld(r), g_NI_5994: Ld::ld(r), g_TIM_5996: Ld::ld(r), g_D0_5997: Ld::ld(r), g_D1_5998: Ld::ld(r), g_MASK_5999: Ld::ld(r), g_LF_6000: Ld::ld(r), g_CO_6001: Ld::ld(r), g_MLAMP_6002: Ld::ld(r), g_MBEAM_6003: Ld::ld(r), g_MGLOW_6004: Ld::ld(r), g_MCONE_6005: Ld::ld(r), g_DIAG_6006: Ld::ld(r), g_DX_6007: Ld::ld(r), g_DY_6008: Ld::ld(r), g_KLX_6009: Ld::ld(r), g_KLY_6010: Ld::ld(r), g_KLN_6011: Ld::ld(r), g_SAMP_6013: Ld::ld(r), g_SFA_6014: Ld::ld(r), g_BARL_6015: Ld::ld(r), g_FRN_6022: Ld::ld(r), g_STUD_6024: Ld::ld(r), g_FLOW_6029: Ld::ld(r), g_WAVE_6030: Ld::ld(r), g_OPEN_6031: Ld::ld(r), g_ROA_6036: Ld::ld(r), g_ROB_6037: Ld::ld(r), g_CLA_6039: Ld::ld(r), g_CLB_6040: Ld::ld(r), g_H1_6044: Ld::ld(r), g_ROWB_6046: Ld::ld(r), g_FNW_6048: Ld::ld(r), g_LEV_6058: Ld::ld(r), g_STM_6069: Ld::ld(r), g_STP_6070: Ld::ld(r), g_STA_6071: Ld::ld(r), g_STV_6072: Ld::ld(r), g_TI_6073: Ld::ld(r), g_CLP_6074: Ld::ld(r), g_BGC_6075: Ld::ld(r), g_PT_6078: Ld::ld(r), g_WANT_6080: Ld::ld(r), g_WTMP_6082: Ld::ld(r), g_PLA_6087: Ld::ld(r), g_C1_6089: Ld::ld(r), g_C2_6090: Ld::ld(r), g_C3_6091: Ld::ld(r), g_C4_6092: Ld::ld(r), g_C5_6093: Ld::ld(r), g_C6_6094: Ld::ld(r), g_C7_6095: Ld::ld(r), g_C8_6096: Ld::ld(r), g_SEAC_6103: Ld::ld(r), g_RC_6108: Ld::ld(r), g_ZIG_6114: Ld::ld(r), g_BZ_6119: Ld::ld(r), g_SHD_6120: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_971(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_970(&self) {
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
        let mut k_2_7980: i64 = 0;
        let mut k_3_7981: i64 = 0;
        let mut k_4_7982: i64 = 0;
        let mut i_2_7983: i64 = 0;
        let mut i_3_7984: i64 = 0;
        let mut i_4_7985: i64 = 0;
        let mut p_2_7990: i64 = 0;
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
        i_2_7983 = 0;;
        'l2: while (i_2_7983 < self.st.len(s_3751)) {
            v_3757 = (i32i(i32i(i32i(v_3757) << (6 & 31))) | i32f(L_3752.get((self.st.char_at(s_3751, (i_2_7983 as f64)).0 as f64))));;
            k_3758 = (k_3758 + 6);;
            if (k_3758 >= 8) {
                k_3758 = (k_3758 - 8);;
                let _ = B_3756.push(((i32i((i32i(v_3757) >> (k_3758 & 31))) & i32i(255)) as f64));
                v_3757 = (i32i(v_3757) & i32i((i32i(i32i(1) << (k_3758 & 31)) - 1)));;
            }
            i_2_7983 = i_2_7983 + 1;
        }
        i_3_7984 = 0;;
        'l3: while (i_3_7984 < 4) {
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7984 = i_3_7984 + 1;
        }
        y_3755 = 0;;
        'l4: while (y_3755 < 40) {
            x_3754 = 0;;
            'l5: while (x_3754 < 148) {
                'c5: {
                    i_4_7985 = ((y_3755 * 148) + x_3754);;
                    l_3766 = (if (x_3754 != 0) { (i_4_7985 - 1) } else { (-1) });;
                    u_3767 = (if (y_3755 != 0) { (i_4_7985 - 148) } else { (-1) });;
                    a_3769 = { let t1 = i_4_7985; let t2 = self.f_sym_594((((((if (l_3766 < 0) { 0 } else { A_3763.geti(l_3766) }) * 16) + ((if (u_3767 < 0) { 0 } else { A_3763.geti(u_3767) }) * 4)) + (if ((u_3767 < 0) || (x_3754 == (148 - 1))) { 0 } else { A_3763.geti((u_3767 + 1)) })) * 4), 2, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); A_3763.seti(t1, t2); t2 };;
                    if !(a_3769 != 0) {
                        if (l_3766 >= 0) {
                            H_3764.seti(i_4_7985, H_3764.geti(l_3766));;
                            U_3765.seti(i_4_7985, U_3765.geti(l_3766));;
                        }
                        break 'c5;
                    }
                    p_3768 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { H_3764.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { H_3764.geti(l_3766) } else { (i32i(((H_3764.geti(l_3766) + H_3764.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    k_2_7980 = (if ((l_3766 < 0) || (u_3767 < 0)) { 0 } else { 3.min((H_3764.geti(l_3766) - H_3764.geti(u_3767)).abs()) });;
                    { let t3 = i_4_7985; let t4 = self.f_sym_594((1024 + (((p_3768 * 4) + k_2_7980) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); H_3764.seti(t3, t4); };
                    k_3_7981 = (H_3764.geti(i_4_7985) - p_3768);;
                    k_4_7982 = (if (k_3_7981 < (-1)) { 0 } else { (if (k_3_7981 < 0) { 1 } else { (if (k_3_7981 == 0) { 2 } else { (if (k_3_7981 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7990 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { U_3765.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { U_3765.geti(l_3766) } else { (i32i(((U_3765.geti(l_3766) + U_3765.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7985; let t6 = self.f_sym_594((4096 + (((p_2_7990 * 5) + k_4_7982) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); U_3765.seti(t5, t6); };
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

    fn f_clamp_2(&self, v_321: f64, a_322: i64, b_323: i64) -> f64 {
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
        let mut c_2_6834: [f64; 3] = <[f64; 3]>::u();
        c_2_6834 = self.f_C_1(c_342);;
        r_343 = self.f_lin_9(c_2_6834[0]);
        g_344 = self.f_lin_9(c_2_6834[1]);
        b_345 = self.f_lin_9(c_2_6834[2]);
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
        let mut l_2_6835: f64 = f64::NAN;
        let mut m_2_6836: f64 = f64::NAN;
        let mut s_2_6837: f64 = f64::NAN;
        l_350 = ((L_349[0] + (0.3963377774 * L_349[1])) + (0.2158037573 * L_349[2]));
        m_351 = ((L_349[0] - (0.1055613458 * L_349[1])) - (0.0638541728 * L_349[2]));
        s_352 = ((L_349[0] - (0.0894841775 * L_349[1])) - (1.291485548 * L_349[2]));
        l_2_6835 = ((l_350 * l_350) * l_350);;
        m_2_6836 = ((m_351 * m_351) * m_351);;
        s_2_6837 = ((s_352 * s_352) * s_352);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6835) - (3.3077115913 * m_2_6836)) + (0.2309699292 * s_2_6837))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6835) + (2.6097574011 * m_2_6836)) - (0.3413193965 * s_2_6837))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6835) - (0.7034186147 * m_2_6836)) + (1.707614701 * s_2_6837))) as f64)];
    }

    fn f_mixLab_14(&self, a_354: [f64; 3], b_355: [f64; 3], t_356: f64) -> [f64; 3] {
        let mut A_357: [f64; 3] = <[f64; 3]>::u();
        let mut B_358: [f64; 3] = <[f64; 3]>::u();
        A_357 = self.f_labOf_13(a_354);
        B_358 = self.f_labOf_13(b_355);
        return self.f_fromLab_12([(A_357[0] + ((B_358[0] - A_357[0]) * t_356)), (A_357[1] + ((B_358[1] - A_357[1]) * t_356)), (A_357[2] + ((B_358[2] - A_357[2]) * t_356))]);
    }

    fn f_skyAt_75(&self, el_718: f64) -> Arr<[f64; 3]> {
        let mut k_719: Arr<R<S12>> = <Arr<R<S12>>>::u();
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

    fn f_wk_88(&self, c_816: &R<S7>, o_817: &R<S0>) -> R<S9> {
        let mut s_818: R<S5> = <R<S5>>::u();
        let mut T_819: R<S10> = <R<S10>>::u();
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
        {  let t16 = self.f_clamp_2((s_818.sa_.get() + (dt_820 * (if (o_817.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_817.wx_.get() == Sym(132)) || storm_822) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_818.sa_.set(t16); };
        el_825 = s_818.el_.get();
        return { let t17: f64 = t_821; let t18: f64 = dt_820; let t19: R<S5> = s_818.clone(); let t20: f64 = el_825; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_825); let t22: f64 = self.f_clamp_2(((el_825 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_818.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_818.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_825 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2(((-el_825) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_825 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_818.wind_.get(); let t29: f64 = wf_824; let t30: f64 = s_818.dr_.get(); let t31: f64 = s_818.sw_.get(); let t32: f64 = s_818.fl_.get(); let t33: Sym = o_817.wx_.get(); let t34: bool = ((o_817.wx_.get() == Sym(132)) || storm_822); let t35: bool = (o_817.wx_.get() == Sym(131)); let t36: bool = storm_822; let t37: bool = (o_817.wx_.get() != Sym(133)); let t38: bool = o_817.lights_.get(); let t39: f64 = o_817.haze_.get(); let t40: Sym = o_817.future_.get(); let t41: f64 = s_818.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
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

    fn f_make_595(&self, c_3780: &R<S14>) -> R<S15> {
        let mut f_3781: R<S15> = <R<S15>>::u();
        f_3781 = R::new(S15 { m_: JC::new(<R<S16>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3780.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3780.tint_.get().is_nan()) { 0.45 } else { c_3780.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3780.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3780.rain_.get().is_nan()) { 1.0 } else { c_3780.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3780.ground_.get(); if tr(t7) { t7 } else { c_3780.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3780.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3780.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3780.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3780.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3780.haze_.get().is_nan()) { 0.2 } else { c_3780.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3780.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3780.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3780.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3780.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3780.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3780.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3780.flash_.get().is_nan()) { 1.0 } else { c_3780.flash_.get() })), top_: Cell::new((if (c_3780.top_.get().is_nan()) { 1.0 } else { c_3780.top_.get() })), pt_: Cell::new(0.0) });
        f_3781.sy_.set(((f_3781.base_.get() - f_3781.top_.get()) / 29.0));;
        f_3781.sa_.set(m::min((f_3781.sy_.get() * 1.08), 1.0));;
        if !f_3781.free_.get().some() {
            f_3781.free_.set([f_3781.x0_.get(), f_3781.x1_.get()]);;
        }
        f_3781.sx_.set((if (c_3780.size_.get() == Sym(140)) { 1.0 } else { (if (c_3780.size_.get() == Sym(141)) { 0.66 } else { (if (c_3780.size_.get() == Sym(138)) { 0.42 } else { ((c_3780.size_.get().some() || tr(m::min(1.0, (f_3781.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3781.sx_.set(m::max(f_3781.sx_.get(), (((f_3781.x1_.get() - f_3781.x0_.get()) + 12.0) / 148.0)));;
        return f_3781.clone();
    }

    fn f_wants_939(&self, p_6577: i64, h_6578: i64, out_6579: &Ta<f64>) -> Ta<f64> {
        let mut i_6580: i64 = 0;
        let _ = out_6579.fill(0.0, f64::NAN, f64::NAN);
        i_6580 = 0;;
        'l1: while (i_6580 < self.g_WANT_6080.at(p_6577).len()) {
            out_6579.setif(self.g_WANT_6080.at(p_6577).get(i_6580), 1);;
            i_6580 = i_6580 + 1;
        }
        if (p_6577 < 2) {
            if (h_6578 < 2) {
                out_6579.seti(0, 1);;
            } else {
                {  let t1 = {  let t0 = 1; out_6579.seti(2, t0); t0 }; out_6579.seti(1, t1); };
            }
        }
        if ((((p_6577 == 7) || (p_6577 == 2)) || (p_6577 == 9)) && (h_6578 == 2)) {
            out_6579.seti(2, 1);;
        }
        if (p_6577 == 8) {
            out_6579.set(19, 0.3);;
        }
        return out_6579.clone();
    }

    fn f_mk_902(&self, p_6333: i64, h_6334: i64) -> R<S6> {
        let l_g_WTMP_6082 = self.g_WTMP_6082.sl();
        let mut i_6335: i64 = 0;
        let mut s_6336: R<S6> = <R<S6>>::u();
        s_6336 = { let t0: Ta<f64> = self.g_TB_5950.at(p_6333).at(h_6334).slice(f64::NAN, f64::NAN); let t1: f64 = 1e-9; let t2: f64 = 1e-9; let t3: Ta<f64> = Ta::<f64>::new(12.0); let t4: Ta<f64> = Ta::<f64>::new(3.0); let t5: Ta<f64> = Ta::<f64>::new(23.0); let t6: f64 = 1e-9; let t7: f64 = 1e-9; let t8: f64 = 1e-9; let t9: f64 = (self.g_LEV_6058.get(p_6333) + 1e-9); let t10: f64 = self.g_OPEN_6031.get(p_6333); let t11: f64 = ((if (p_6333 == 9) { 1 } else { 0 }) as f64); let t12: f64 = 1e-9; let t13: f64 = 1e-9; let t14: f64 = 1e-9; let t15: f64 = 1e-9; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 1e-9; let t20: f64 = ((if (p_6333 == 7) { 1 } else { 0 }) as f64); let t21: f64 = ((if (p_6333 == 3) { 1 } else { 0 }) as f64); let t22: f64 = ((if (p_6333 == 8) { 1 } else { 0 }) as f64); let t23: f64 = ((if (p_6333 == 1) { 1 } else { 0 }) as f64); let t24: f64 = ((if (h_6334 == 1) { 1 } else { 0 }) as f64); let t25: f64 = 1e-9; let t26: f64 = 3.0; let t27: f64 = 1e-9; let t28: R<S13> = R::new(S13 { a_: Cell::new((((p_6333 * 3) + h_6334) as f64)), b_: Cell::new((((p_6333 * 3) + h_6334) as f64)), u_: Cell::new(1.0) }); let t29: R<S15> = self.f_make_595(&R::new(S14 { id_: Cell::new(Sym(137)), x0_: Cell::new(2.0), x1_: Cell::new(27.0), y0_: Cell::new(0.0), y1_: Cell::new(33.0), top_: Cell::new(2.0), base_: Cell::new(25.0), ground_: Cell::new(33.0), light_: Cell::new(-1.0), from_: Cell::new(1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(139)), free_: Cell::new([11.0, 27.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(138)) })); R::new(S6 { a_: JC::new(t0), ph_: Cell::new(t1), t_: Cell::new(t2), w_: JC::new(t3), h_: JC::new(t4), p_: JC::new(t5), cl_: Cell::new(t6), cs_: Cell::new(t7), bar_: Cell::new(t8), lev_: Cell::new(t9), op_: Cell::new(t10), ice_: Cell::new(t11), str_: Cell::new(t12), ham_: Cell::new(t13), ring_: Cell::new(t14), lit_: Cell::new(t15), run_: Cell::new(t16), sea_: Cell::new(t17), mil_: Cell::new(t18), bal_: Cell::new(t19), big_: Cell::new(t20), lay_: Cell::new(t21), slt_: Cell::new(t22), px_: Cell::new(t23), low_: Cell::new(t24), hit_: Cell::new(t25), zt_: Cell::new(t26), zig_: Cell::new(t27), bg_: JC::new(t28), sf_: JC::new(t29) }) };
        s_6336.w_.r().seti(p_6333, 1);;
        s_6336.h_.r().seti(h_6334, 1);;
        let _ = self.f_wants_939(p_6333, h_6334, &self.g_WTMP_6082);
        i_6335 = 0;;
        'l1: while (i_6335 < 23) {
            s_6336.p_.r().set(i_6335, l_g_WTMP_6082.get(i_6335));;
            i_6335 = i_6335 + 1;
        }
        return s_6336.clone();
    }

    fn f_to_903_0(&self, a_6337: f64, b_6338: f64, r_6339: f64) -> f64 {
        let mut a_6337 = a_6337;
        a_6337 = (a_6337 + ((b_6338 - a_6337) * r_6339));;
        return (if (m::abs((b_6338 - a_6337)) < 0.001) { b_6338 } else { a_6337 });
    }

    fn f_to_903_1(&self, a_6337: f64, b_6338: i64, r_6339: f64) -> f64 {
        let mut a_6337 = a_6337;
        a_6337 = (a_6337 + (((b_6338 as f64) - a_6337) * r_6339));;
        return (if (m::abs(((b_6338 as f64) - a_6337)) < 0.001) { (b_6338 as f64) } else { a_6337 });
    }

    fn f_go_904_0(&self, a_6340: f64, b_6341: i64, d_6342: f64) -> f64 {
        return (if (a_6340 < (b_6341 as f64)) { m::min((b_6341 as f64), (a_6340 + d_6342)) } else { m::max((b_6341 as f64), (a_6340 - d_6342)) });
    }

    fn f_go_904_1(&self, a_6340: f64, b_6341: f64, d_6342: f64) -> f64 {
        return (if (a_6340 < b_6341) { m::min(b_6341, (a_6340 + d_6342)) } else { m::max(b_6341, (a_6340 - d_6342)) });
    }

    fn f_cl_878(&self, v_6132: f64) -> f64 {
        return (if (v_6132 < 0.0) { 0.0 } else { (if (v_6132 > 1.0) { 1.0 } else { v_6132 }) });
    }

    fn f_sm_879(&self, v_6133: f64) -> f64 {
        let mut v_2_8936: f64 = f64::NAN;
        v_2_8936 = self.f_cl_878(v_6133);;
        return ((v_2_8936 * v_2_8936) * (3.0 - (2.0 * v_2_8936)));
    }

    fn f_mixn_880(&self, a_6134: f64, b_6135: f64, t_6136: f64) -> f64 {
        return (a_6134 + ((b_6135 - a_6134) * t_6136));
    }

    fn f_step_905(&self, S_6343: &R<S6>, p_6344: i64, h_6345: i64, dt_6346: f64) {
        let l_g_WTMP_6082 = self.g_WTMP_6082.sl();
        let mut i_6347: i64 = 0;
        let mut q_6348: f64 = f64::NAN;
        let mut tg_6349: Ta<f64> = <Ta<f64>>::u();
        let mut rt_6350: i64 = 0;
        let mut fl_6351: f64 = f64::NAN;
        let mut wv_6352: f64 = f64::NAN;
        let mut z_6353: f64 = f64::NAN;
        let mut f_6354: f64 = f64::NAN;
        let mut b_6355: R<S13> = <R<S13>>::u();
        let mut k_6356: i64 = 0;
        let mut rt_2_9051: f64 = f64::NAN;
        let mut i_2_9052: i64 = 0;
        let mut i_3_9053: i64 = 0;
        let mut i_4_9054: i64 = 0;
        let mut i_5_9055: i64 = 0;
        let mut f_2_9056: f64 = f64::NAN;
        let mut f_3_9057: f64 = f64::NAN;
        let mut z_2_9058: f64 = f64::NAN;
        let mut z_3_9059: f64 = f64::NAN;
        q_6348 = (1.0 - m::exp(((-dt_6346) * 0.38)));
        tg_6349 = self.g_TB_5950.at(p_6344).get(h_6345);
        rt_6350 = 0;
        fl_6351 = 0.0;
        wv_6352 = 0.0;
        b_6355 = S_6343.bg_.get();
        k_6356 = ((p_6344 * 3) + h_6345);
        i_6347 = 0;;
        'l1: while (i_6347 < 32) {
            { let t0 = S_6343.a_.get(); let t1 = i_6347; let t2 = self.f_to_903_0(S_6343.a_.r().get(i_6347), tg_6349.get(i_6347), q_6348); t0.set(t1, t2); };
            i_6347 = i_6347 + 1;
        }
        i_2_9052 = 0;;
        'l2: while (i_2_9052 < 12) {
            { let t3 = S_6343.w_.get(); let t4 = i_2_9052; let t5 = self.f_to_903_1(S_6343.w_.r().get(i_2_9052), (if (i_2_9052 == p_6344) { 1 } else { 0 }), q_6348); t3.set(t4, t5); };
            fl_6351 = (fl_6351 + (S_6343.w_.r().get(i_2_9052) * self.g_FLOW_6029.get(i_2_9052)));;
            wv_6352 = (wv_6352 + (S_6343.w_.r().get(i_2_9052) * self.g_WAVE_6030.get(i_2_9052)));;
            i_2_9052 = i_2_9052 + 1;
        }
        i_3_9053 = 0;;
        'l3: while (i_3_9053 < 3) {
            { let t6 = S_6343.h_.get(); let t7 = i_3_9053; let t8 = self.f_to_903_1(S_6343.h_.r().get(i_3_9053), (if (i_3_9053 == h_6345) { 1 } else { 0 }), q_6348); t6.set(t7, t8); };
            i_3_9053 = i_3_9053 + 1;
        }
        rt_2_9051 = (0.8 + ((S_6343.lev_.get() - 12.0) * 0.036));;
        {  let t9 = S_6343.ph_.get(); let t10 = (t9 + (dt_6346 * rt_2_9051)); S_6343.ph_.set(t10);  };
        {  let t11 = self.f_go_904_0(S_6343.slt_.get(), (if (p_6344 == 8) { 1 } else { 0 }), (dt_6346 / 4.5)); S_6343.slt_.set(t11); };
        {  let t12 = S_6343.t_.get(); let t13 = (t12 + dt_6346); S_6343.t_.set(t13);  };
        {  let t14 = S_6343.cl_.get(); let t15 = (t14 + (dt_6346 * (((0.35 + (0.5 * S_6343.w_.r().get(1))) + (3.0 * S_6343.w_.r().get(2))) + (2.0 * S_6343.w_.r().get(11))))); S_6343.cl_.set(t15);  };
        {  let t16 = S_6343.cs_.get(); let t17 = (t16 + (dt_6346 * 0.62)); S_6343.cs_.set(t17);  };
        S_6343.bar_.set(((S_6343.bar_.get() + (dt_6346 / (9.6 - (4.8 * S_6343.w_.r().get(2))))) % 1.0));;
        {  let t18 = S_6343.run_.get(); let t19 = (t18 + (dt_6346 * fl_6351)); S_6343.run_.set(t19);  };
        {  let t20 = S_6343.sea_.get(); let t21 = (t20 + (dt_6346 * wv_6352)); S_6343.sea_.set(t21);  };
        {  let t22 = self.f_to_903_0(S_6343.op_.get(), self.g_OPEN_6031.get(p_6344), (1.0 - m::exp(((-dt_6346) * 0.5)))); S_6343.op_.set(t22); };
        {  let t23 = self.f_to_903_1(S_6343.ice_.get(), (if (p_6344 == 9) { 1 } else { 0 }), (1.0 - m::exp(((-dt_6346) * 0.2)))); S_6343.ice_.set(t23); };
        {  let t24 = self.f_go_904_1(S_6343.lev_.get(), self.g_LEV_6058.get(p_6344), (dt_6346 * 5.0)); S_6343.lev_.set(t24); };
        let _ = self.f_wants_939(p_6344, h_6345, &self.g_WTMP_6082);
        i_4_9054 = 0;;
        'l4: while (i_4_9054 < 23) {
            { let t25 = S_6343.p_.get(); let t26 = i_4_9054; let t27 = self.f_go_904_1(S_6343.p_.r().get(i_4_9054), l_g_WTMP_6082.get(i_4_9054), (dt_6346 / (if (l_g_WTMP_6082.get(i_4_9054) > S_6343.p_.r().get(i_4_9054)) { 5.0 } else { 3.6 }))); t25.set(t26, t27); };
            i_4_9054 = i_4_9054 + 1;
        }
        {  let t28 = self.f_go_904_0(S_6343.big_.get(), (if (p_6344 == 7) { 1 } else { 0 }), (dt_6346 / 4.5)); S_6343.big_.set(t28); };
        {  let t29 = self.f_go_904_0(S_6343.lay_.get(), (if (p_6344 == 3) { 1 } else { 0 }), (dt_6346 / 4.5)); S_6343.lay_.set(t29); };
        {  let t30 = self.f_go_904_0(S_6343.px_.get(), (if (p_6344 == 1) { 1 } else { 0 }), (dt_6346 / 4.0)); S_6343.px_.set(t30); };
        {  let t31 = self.f_go_904_0(S_6343.low_.get(), (if (h_6345 == 1) { 1 } else { 0 }), (dt_6346 / 6.0)); S_6343.low_.set(t31); };
        if ((b_6355.u_.get() >= 1.0) && (b_6355.b_.get() != (k_6356 as f64))) {
            b_6355.a_.set(b_6355.b_.get());;
            b_6355.b_.set((k_6356 as f64));;
            b_6355.u_.set(0.0);;
        }
        if (b_6355.u_.get() < 1.0) {
            b_6355.u_.set(m::min(1.0, (b_6355.u_.get() + (dt_6346 / 4.5))));;
        }
        f_6354 = (S_6343.t_.get() % 1.5);;
        {  let t32 = S_6343.mil_.get(); let t33 = (t32 + (dt_6346 * (if (S_6343.w_.r().get(8) > 0.5) { (if (f_6354 < 0.28) { 2.8 } else { 0.0 }) } else { 2.1 }))); S_6343.mil_.set(t33);  };
        z_6353 = S_6343.bal_.get();;
        S_6343.bal_.set(((S_6343.bal_.get() + (dt_6346 * (0.13 + (0.02 * S_6343.w_.r().get(7))))) % 1.0));;
        i_5_9055 = (if (S_6343.big_.get() > 0.5) { 8 } else { 3 });;
        if ((S_6343.big_.get() > 0.9) && (i64f(m::floor((((S_6343.bal_.get() - 0.64) + 1.0) * (i_5_9055 as f64)))) != i64f(m::floor((((z_6353 - 0.64) + 1.0) * (i_5_9055 as f64)))))) {
            S_6343.hit_.set(1.0);;
        }
        {  let t34 = S_6343.hit_.get(); let t35 = (t34 * m::exp(((-dt_6346) * 6.0))); S_6343.hit_.set(t35);  };
        S_6343.zt_.set(((S_6343.zt_.get() + dt_6346) % 5.6));;
        f_2_9056 = S_6343.zt_.get();;
        {  let t36 = (if (f_2_9056 < 0.35) { (f_2_9056 / 0.35) } else { (if (f_2_9056 < 2.4) { 1.0 } else { (if (f_2_9056 < 4.0) { (1.0 - self.f_sm_879(((f_2_9056 - 2.4) / 1.6))) } else { 0.0 }) }) }); S_6343.zig_.set(t36); };
        {  let t37 = S_6343.str_.get(); let t38 = (t37 + dt_6346); S_6343.str_.set(t38);  };
        {  let t39 = self.f_go_904_1(S_6343.ham_.get(), 0.16, (dt_6346 * 2.0)); S_6343.ham_.set(t39); };
        if (S_6343.w_.r().get(10) > 0.5) {
            z_2_9058 = (if (f_2_9056 > 4.2) { (0.16 + (0.84 * self.f_sm_879(((f_2_9056 - 4.2) / 1.2)))) } else { (if (f_2_9056 < 0.3) { (1.0 - (f_2_9056 / 0.3)) } else { 0.16 }) });;
            S_6343.ham_.set(z_2_9058);;
            if ((f_2_9056 >= 0.3) && ((f_2_9056 - dt_6346) < 0.3)) {
                S_6343.ring_.set(1.0);;
            }
        } else {
            f_3_9057 = (if (S_6343.w_.r().get(11) > 0.5) { (S_6343.str_.get() % 1.9) } else { (((S_6343.str_.get() + 14.0) % 30.0) - 24.0) });;
            if ((f_3_9057 > 0.0) && (f_3_9057 < (if (S_6343.w_.r().get(11) > 0.5) { 1.9 } else { 5.7 }))) {
                z_3_9059 = (f_3_9057 % 1.9);;
                {  let t40 = (if (z_3_9059 < 1.3) { self.f_mixn_880(0.16, 1.0, self.f_sm_879((z_3_9059 / 1.3))) } else { (if (z_3_9059 < 1.46) { (1.0 - ((z_3_9059 - 1.3) / 0.16)) } else { (0.16 * self.f_sm_879(((z_3_9059 - 1.46) / 0.3))) }) }); S_6343.ham_.set(t40); };
                if ((z_3_9059 >= 1.46) && ((z_3_9059 - dt_6346) < 1.46)) {
                    S_6343.ring_.set(1.0);;
                }
            }
        }
        {  let t41 = S_6343.ring_.get(); let t42 = (t41 * m::exp(((-dt_6346) * 1.3))); S_6343.ring_.set(t42);  };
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
        let mut i_2_7993: i64 = 0;
        o_3798 = Arr::<f64>::of(vec![]);
        i_3795 = 0;;
        'l1: while (i_3795 < K_3786) {
            let _ = o_3798.push((i_3795 as f64));
            i_3795 = i_3795 + 1;
        }
        i_2_7993 = (K_3786 - 1);;
        'l2: while (i_2_7993 > 0) {
            j_3796 = i64f(m::floor((self.f_hs_588_0((id_3782 + ((b_3794 * 17) as f64)), i_2_7993) * ((i_2_7993 + 1) as f64))));;
            v_3797 = o_3798.get(i_2_7993);;
            o_3798.set(i_2_7993, o_3798.get(j_3796));;
            o_3798.set(j_3796, v_3797);;
            i_2_7993 = i_2_7993 - 1;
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
        L_3785 = { let t0 = only_3784; if t0.some() { t0 } else { Sym(142) } };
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
        let mut j_2_7977: i64 = 0;
        let mut f_2_7978: f64 = f64::NAN;
        let mut g_2_7979: f64 = f64::NAN;
        i_3744 = i64f(m::floor(x_3742));
        j_3745 = i64f(m::floor(y_3743));
        f_3746 = (x_3742 - (i_3744 as f64));
        g_3747 = (y_3743 - (j_3745 as f64));
        f_2_7978 = ((f_3746 * f_3746) * (3.0 - (2.0 * f_3746)));;
        g_2_7979 = ((g_3747 * g_3747) * (3.0 - (2.0 * g_3747)));;
        a_3748 = i32i(i32i((i32i(j_3745) & i32i(63))) << (6 & 31));;
        b_3749 = i32i(i32i((i32i((j_3745 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7977 = (i32i((i_3744 + 1)) & i32i(63));;
        i_3744 = (i32i(i_3744) & i32i(63));;
        return ((((l_g_NZ_3706.get((a_3748 + i_3744)) * (1.0 - f_2_7978)) + (l_g_NZ_3706.get((a_3748 + j_2_7977)) * f_2_7978)) * (1.0 - g_2_7979)) + (((l_g_NZ_3706.get((b_3749 + i_3744)) * (1.0 - f_2_7978)) + (l_g_NZ_3706.get((b_3749 + j_2_7977)) * f_2_7978)) * g_2_7979));
    }

    fn f_cl_590_2(&self, v_3739: f64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_cl_590_3(&self, v_3739: f64, a_3740: f64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_fit_598(&self, f_3799: &R<S15>) {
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
        let mut m_3827: R<S16> = <R<S16>>::u();
        let mut cw_3828: f64 = f64::NAN;
        let mut lo_3829: f64 = f64::NAN;
        let mut hi_3830: f64 = f64::NAN;
        let mut ma_3831: f64 = f64::NAN;
        let mut mb_3832: f64 = f64::NAN;
        let mut y_2_7996: i64 = 0;
        let mut y_3_7997: i64 = 0;
        let mut y_4_7998: i64 = 0;
        let mut y_5_7999: i64 = 0;
        let mut y_6_8000: i64 = 0;
        let mut x_3_8002: i64 = 0;
        let mut x_4_8003: i64 = 0;
        let mut x_5_8004: i64 = 0;
        let mut d_3_8006: f64 = f64::NAN;
        let mut c_3_8008: i64 = 0;
        let mut c_4_8009: i64 = 0;
        let mut c_5_8010: i64 = 0;
        let mut b_3_8012: f64 = f64::NAN;
        let mut a_3_8014: f64 = f64::NAN;
        let mut a_4_8015: f64 = f64::NAN;
        let mut i_3_8017: i64 = 0;
        let mut i_4_8018: i64 = 0;
        let mut i_5_8019: i64 = 0;
        let mut p_3_8021: i64 = 0;
        let mut p_4_8022: f64 = f64::NAN;
        let mut j_3_8024: i64 = 0;
        let mut j_4_8025: i64 = 0;
        let mut q_3_8027: i64 = 0;
        let mut q_4_8028: f64 = f64::NAN;
        let mut g_3_8030: i64 = 0;
        let mut g_4_8031: f64 = f64::NAN;
        let mut g_5_8032: f64 = f64::NAN;
        let mut g_6_8033: f64 = f64::NAN;
        let mut g_7_8034: f64 = f64::NAN;
        let mut g_8_8035: f64 = f64::NAN;
        let mut e_3_8037: f64 = f64::NAN;
        let mut e_4_8038: R<S17> = <R<S17>>::u();
        let mut hi_3_8041: f64 = f64::NAN;
        let mut lo_3_8043: f64 = f64::NAN;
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
                g_3_8030 = ((((y_3813 + 1) * s_3810) + x_3812) + 1);;
                if (a_3816 > 0.0) {
                    A_3824.set(g_3_8030, (a_3816 / d_3819));;
                    H_3825.set(g_3_8030, ((b_3817 / a_3816) / 15.0));;
                    U_3826.set(g_3_8030, ((c_3818 / a_3816) / 15.0));;
                }
                x_3812 = x_3812 + 1;
            }
            y_3813 = y_3813 + 1;
        }
        e_3_8037 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3806))));;
        if (e_3_8037 > 1.01) {
            i_3_8017 = 0;;
            'l5: while (i_3_8017 < A_3824.len()) {
                { let t0 = i_3_8017; let t1 = self.f_cl_590_0((0.45 + ((H_3825.get(i_3_8017) - 0.45) * e_3_8037)), 0, 1); H_3825.set(t0, t1); };
                { let t2 = i_3_8017; let t3 = self.f_cl_590_0((0.4 + ((U_3826.get(i_3_8017) - 0.4) * e_3_8037)), 0, 1); U_3826.set(t2, t3); };
                i_3_8017 = i_3_8017 + 1;
            }
        }
        m_3827 = {  let t4 = R::new(S16 { w_: Cell::new((w_3808 as f64)), h_: Cell::new((h_3809 as f64)), sx_: Cell::new(sx_3806), sy_: Cell::new(sy_3807), A_: JC::new(A_3824.clone()), H_: JC::new(H_3825.clone()), U_: JC::new(U_3826.clone()), a_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), t_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), by_: JC::new(Ta::<i16>::new((w_3808 as f64))), ty_: JC::new(Ta::<i16>::new((w_3808 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3808 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3809 as f64))), rn_: JC::new(k_3800.r_.get()), fl_: Cell::new(fl_3811), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S17>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3799.m_.set(t4.clone()); t4 };;
        x_3_8002 = 0;;
        'l6: while (x_3_8002 < w_3808) {
            { let t8 = m_3827.by_.get(); let t9 = x_3_8002; let t10 = { let t5 = m_3827.ty_.get(); let t6 = x_3_8002; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7996 = 0;;
            'l7: while (y_2_7996 < h_3809) {
                if (A_3824.get(((((y_2_7996 + 1) * s_3810) + x_3_8002) + 1)) > 0.6) {
                    if (m_3827.ty_.r().geti(x_3_8002) < 0) {
                        m_3827.ty_.r().seti(x_3_8002, y_2_7996);;
                    }
                    m_3827.by_.r().seti(x_3_8002, y_2_7996);;
                }
                y_2_7996 = y_2_7996 + 1;
            }
            x_3_8002 = x_3_8002 + 1;
        }
        ma_3831 = 0.0;
        mb_3832 = 0.0;
        m_3827.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3827.en_.set(Arr::<R<S17>>::of(vec![]));;
        i_4_8018 = 0;;
        'l8: while (i_4_8018 < 2) {
            c_3_8008 = 0;; y_3_7997 = 1;;
            'l9: while (y_3_7997 <= h_3809) {
                if (A_3824.get(((y_3_7997 * s_3810) + (if (i_4_8018 != 0) { (w_3808 - 1) } else { 2 }))) > 0.5) {
                    c_3_8008 = c_3_8008 + 1;
                }
                y_3_7997 = y_3_7997 + 1;
            }
            q_3_8027 = i64f({ let t11 = m_3827.L_.get(); let t12 = i_4_8018; let t13 = ((if (tr(k_3800.c_.get()) && ((c_3_8008 as f64) > (3.0 * sy_3807))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3806 * 1.1))) * self.f_cl_590_1((((c_3_8008 as f64) / 17.0) / sy_3807), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8038 = R::new(S17 { p_: JC::new(Ta::<i32>::new(((q_3_8027 * h_3809) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8027 * h_3809) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8027 * h_3809) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8027 as f64))) });;
            let _ = m_3827.en_.r().push(e_4_8038.clone());
            d_3_8006 = (((f_3799.storm_.get() * 5.0) + (f_3799.id_.get() % 97.0)) + ((i_4_8018 * 40) as f64));;
            x_4_8003 = 0;;
            'l10: while (x_4_8003 < q_3_8027) {
                u_3805 = (((x_4_8003 as f64) + 0.5) / (q_3_8027 as f64));;
                j_3_8024 = (w_3808 - 1).min((3 + i64f(m::round(((x_4_8003 as f64) * 1.35)))));;
                if (i_4_8018 != 0) {
                    j_3_8024 = ((w_3808 - 1) - j_3_8024);;
                }
                g_4_8031 = m::max(0.0, (1.0 - (1.12 * u_3805)));;
                a_3_8014 = self.f_cl_590_1((m::pow(g_4_8031, 0.95) * (1.0 + ((0.55 * u_3805) * ((self.f_nz_591(((((x_4_8003 as f64) * 0.17) / sx_3806) + d_3_8006), 3.0) * 2.0) + self.f_nz_591(((((x_4_8003 as f64) * 0.45) / sx_3806) + d_3_8006), 9.0))))), 0.05, 1);;
                a_4_8015 = (1.0 - ((1.0 - a_3_8014) * m::min(1.0, ((x_4_8003 as f64) / 3.0))));;
                b_3_8012 = (((25.5 - (4.0 * u_3805)) + (3.0 * self.f_nz_591(((((x_4_8003 as f64) * 0.09) / sx_3806) + d_3_8006), 20.0))) * sy_3807);;
                lo_3829 = { let a_ = -1.0; hi_3830 = a_; a_ };;
                y_4_7998 = (h_3809 - 1);;
                'l11: while (y_4_7998 >= 0) {
                    if (A_3824.get(((((y_4_7998 + 1) * s_3810) + j_3_8024) + 1)) > 0.5) {
                        if (hi_3830 < 0.0) {
                            hi_3830 = (y_4_7998 as f64);;
                        }
                        lo_3829 = (y_4_7998 as f64);;
                    } else {
                        if ((hi_3830 >= 0.0) && ((lo_3829 - (y_4_7998 as f64)) > (1.5 * sy_3807))) {
                            break 'l11;
                        }
                    }
                    y_4_7998 = y_4_7998 - 1;
                }
                if ((x_4_8003 != 0) && (hi_3830 >= 0.0)) {
                    lo_3829 = (ma_3831 + ((lo_3829 - ma_3831) * 0.25));;
                    hi_3830 = (mb_3832 + ((hi_3830 - mb_3832) * 0.25));;
                } else {
                    if (x_4_8003 != 0) {
                        lo_3829 = ma_3831;;
                        hi_3830 = mb_3832;;
                    }
                }
                ma_3831 = lo_3829;;
                mb_3832 = hi_3830;;
                e_4_8038.m_.r().set(x_4_8003, (0.85 * m::min(1.0, (((x_4_8003 + 1) as f64) / 4.0))));;
                y_5_7999 = 0;;
                'l12: while (y_5_7999 < h_3809) {
                    'c12: {
                        g_5_8032 = (b_3_8012 + ((((y_5_7999 as f64) + 0.5) - b_3_8012) / (if ((y_5_7999 as f64) < b_3_8012) { a_4_8015 } else { (0.2 + (0.8 * a_4_8015)) })));;
                        p_3_8021 = i64f(m::floor(g_5_8032));;
                        if (((p_3_8021 < 0) && (k_3800.c_.get() == 2.0)) && (p_3_8021 > (-5))) {
                            p_3_8021 = 0;;
                        }
                        c_4_8009 = ((y_5_7999 * q_3_8027) + x_4_8003);;
                        if ((p_3_8021 < 0) || (p_3_8021 >= h_3809)) {
                            e_4_8038.k_.r().seti(c_4_8009, 0);;
                            break 'c12;
                        }
                        e_4_8038.p_.r().seti(c_4_8009, ((p_3_8021 * w_3808) + j_3_8024));;
                        g_6_8033 = ((0.5 + (self.f_nz_591((((((x_4_8003 as f64) * 0.1) / sx_3806) + ((y_5_7999 as f64) * 0.05)) + d_3_8006), ((((y_5_7999 as f64) * 0.62) / sy_3807) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8003 as f64) * 0.31) / sx_3806) + d_3_8006), ((((y_5_7999 as f64) * 0.9) / sy_3807) + 31.0)) * 0.45));;
                        { let t14 = e_4_8038.k_.get(); let t15 = c_4_8009; let t16 = self.f_cl_590_0((((g_6_8033 + 0.62) - ((1.25 * u_3805) * m::sqrt(u_3805))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8021 as f64) < (lo_3829 - 1.0)) {
                            { let t17 = e_4_8038.k_.get(); let t18 = c_4_8009; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8003 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8034 = self.f_cl_590_0((((p_3_8021 as f64) - lo_3829) / m::max(1.0, (hi_3830 - lo_3829))), 0, 1);;
                        { let t21 = e_4_8038.v_.get(); let t22 = c_4_8009; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8034)) + (0.4 * self.f_nz_591(((((x_4_8003 as f64) * 0.13) / sx_3806) + d_3_8006), ((((y_5_7999 as f64) * 0.3) / sy_3807) + 50.0)))) + ((if ((((if (i_4_8018 != 0) { 1 } else { (-1) }) as f64) * f_3799.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3805 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7999 = y_5_7999 + 1;
                }
                x_4_8003 = x_4_8003 + 1;
            }
            i_4_8018 = i_4_8018 + 1;
        }
        m_3827.F_.set(Ta::<f32>::new(((w_3808 * h_3809) as f64)));;
        i_5_8019 = 0;;
        'l13: while (i_5_8019 < 2) {
            if !tr(m_3827.L_.r().get(i_5_8019)) {
                y_6_8000 = 0;;
                'l14: while (y_6_8000 < h_3809) {
                    'c14: {
                        x_5_8004 = 0;;
                        'l15: while ((x_5_8004 < w_3808) && (A_3824.get((((y_6_8000 + 1) * s_3810) + (if (i_5_8019 != 0) { (w_3808 - x_5_8004) } else { (x_5_8004 + 1) }))) < 0.3)) {
                            m_3827.F_.r().seti(((y_6_8000 * w_3808) + (if (i_5_8019 != 0) { ((w_3808 - 1) - x_5_8004) } else { x_5_8004 })), 1);;
                            x_5_8004 = x_5_8004 + 1;
                        }
                        if (x_5_8004 >= w_3808) {
                            break 'c14;
                        }
                        j_4_8025 = 0;;
                        'l16: while ((j_4_8025 < 26) && ((x_5_8004 + j_4_8025) < w_3808)) {
                            c_5_8010 = (if (i_5_8019 != 0) { (((w_3808 - 1) - x_5_8004) - j_4_8025) } else { (x_5_8004 + j_4_8025) });;
                            g_8_8035 = ((0.45 + (self.f_nz_591(((((c_5_8010 as f64) * 0.09) / sx_3806) + ((i_5_8019 * 40) as f64)), ((((y_6_8000 as f64) * 0.34) / sy_3807) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8010 as f64) * 0.3) / sx_3806), ((((y_6_8000 as f64) * 0.8) / sy_3807) + 90.0)) * 0.35));;
                            { let t24 = m_3827.F_.get(); let t25 = ((y_6_8000 * w_3808) + c_5_8010); let t26 = m::max(m_3827.F_.r().get(((y_6_8000 * w_3808) + c_5_8010)), (1.0 - self.f_cl_590_0((((j_4_8025 as f64) - (sx_3806 * ((6.5 * self.f_cl_590_2(g_8_8035, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8000 as f64) / sy_3807) - 25.5) - (2.0 * self.f_nz_591((((c_5_8010 as f64) * 0.1) / sx_3806), 7.0)))))) * self.f_cl_590_0(((((y_6_8000 as f64) / sy_3807) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8025 = j_4_8025 + 1;
                        }
                    }
                    y_6_8000 = y_6_8000 + 1;
                }
            }
            i_5_8019 = i_5_8019 + 1;
        }
        m_3827.c_.set(k_3800.c_.get());;
        p_4_8022 = ((if fl_3811 { (148.0 - (k_3800.f_.get() + 10.0)) } else { (k_3800.f_.get() + 10.0) }) * sx_3806);;
        q_4_8028 = (f_3799.free_.get()[1] - f_3799.free_.get()[0]);;
        f_3799.rest_.set(((((f_3799.free_.get()[0] + f_3799.free_.get()[1]) / 2.0) - p_4_8022) + (((v3_3804 - 0.5) * q_4_8028) * 0.4)));;
        lo_3_8043 = ((f_3799.x1_.get() - (w_3808 as f64)) + 4.0);;
        hi_3_8041 = (f_3799.x0_.get() - 4.0);;
        if !tr(k_3800.c_.get()) {
            lo_3_8043 = { let a_ = f_3799.rest_.get(); hi_3_8041 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3799.rest_.get(), lo_3_8043, hi_3_8041))) as f64); f_3799.rest_.set(t27); };
        m_3827.Y_.set((i64f(m::round(((f_3799.base_.get() - (30.0 * sy_3807)) + ((v2_3803 - 0.5) * 1.6)))) as f64));;
        f_3799.row_.set(0.0);;
        f_3799.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3739: i64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { (a_3740 as f64) } else { (if ((v_3739 as f64) > b_3741) { b_3741 } else { (v_3739 as f64) }) });
    }

    fn f_step_599(&self, f_3833: &R<S15>, w_3834: f64, t_3835: f64) -> R<S15> {
        let mut dt_3836: f64 = f64::NAN;
        let mut u_3837: f64 = f64::NAN;
        let mut i_3838: f64 = f64::NAN;
        let mut p_3839: f64 = f64::NAN;
        let mut a_3840: f64 = f64::NAN;
        let mut m_3841: R<S16> = <R<S16>>::u();
        let mut k_3842: f64 = f64::NAN;
        let mut x_3843: f64 = f64::NAN;
        let mut n_3844: f64 = f64::NAN;
        let mut w_2_8044: f64 = f64::NAN;
        let mut p_2_8045: i64 = 0;
        let mut p_3_8046: f64 = f64::NAN;
        let mut p_4_8047: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8048: i64 = 0;
        let mut a_3_8049: f64 = f64::NAN;
        let mut u_2_8050: f64 = f64::NAN;
        let mut u_3_8051: f64 = f64::NAN;
        let mut u_4_8052: f64 = f64::NAN;
        let mut i_3_8054: i64 = 0;
        let mut k_3_8056: f64 = f64::NAN;
        let mut k_4_8057: f64 = f64::NAN;
        dt_3836 = (t_3835 - f_3833.t_.get());
        f_3833.t_.set(t_3835);;
        if !((dt_3836 > 0.0) && (dt_3836 < 0.3)) {
            dt_3836 = (if (dt_3836 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8044 = self.f_cl_590_0(w_3834, 0, 1);;
        if !tr(f_3833.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3833.w_.set(t2); t2 }; f_3833.bolt_.set(t1); t1 }; f_3833.flash_.set(t0); };
            if (w_2_8044 < 0.004) {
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
            f_3833.u_.set((if tr(f_3833.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8044) + 1e-9) }));;
            self.f_fit_598(&f_3833);
        }
        m_3841 = f_3833.m_.get();;
        f_3833.born_.set(1.0);;
        p_3839 = (1.0 - w_2_8044);;
        a_3840 = (dt_3836 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3839 - f_3833.u_.get()))))), ((0.03 + (0.7 * (if (f_3833.side_.get() > 0.0) { (1.03 - f_3833.u_.get()) } else { (f_3833.u_.get() + 0.02) }))) + (if (f_3833.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3833.u_.set((if (p_3839 > f_3833.u_.get()) { m::min(p_3839, (f_3833.u_.get() + a_3840)) } else { m::max(p_3839, (f_3833.u_.get() - a_3840)) }));;
        f_3833.w_.set(w_2_8044);;
        u_3837 = self.f_cl_590_0(((f_3833.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3837 >= 0.999) && (w_2_8044 < 0.004)) {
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
        if ((w_2_8044 > 0.8) && (u_3837 < 0.2)) {
            {  let t8 = f_3833.clk_.get(); let t9 = (t8 + dt_3836); f_3833.clk_.set(t9);  };
        }
        {  let t10 = f_3833.ub_.get(); let t11 = (t10 + dt_3836); f_3833.ub_.set(t11);  };
        if (((f_3833.clk_.get() >= f_3833.tb_.get()) && (w_2_8044 > 0.8)) && (u_3837 < 0.2)) {
            i_3838 = ((f_3833.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3833.id_.get() + 5.0), f_3833.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3833.tb_.get(); let t13 = (t12 + self.g_GAP_3710.getf(i_3838)); f_3833.tb_.set(t13);  };
            f_3833.bs_.set(i_3838);;
            f_3833.ub_.set(0.0);;
            k_3842 = f_3833.last_.get();;
            a_2_8048 = 0;;
            'l1: while (a_2_8048 < 6) {
                x_3843 = (0.08 + (0.84 * self.f_hs_588_1(((f_3833.id_.get() + (f_3833.storm_.get() * 7.0)) + ((a_2_8048 * 3) as f64)), f_3833.nb_.get())));;
                if (m::abs((x_3843 - k_3842)) > 0.2) {
                    p_2_8045 = i64f(m::round(((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))) - f_3833.X_.get())));;
                    if (((p_2_8045 > 0) && ((p_2_8045 as f64) < m_3841.w_.get())) && (((m_3841.by_.r().geti(p_2_8045) - m_3841.ty_.r().geti(p_2_8045)) as f64) > (5.0 * m_3841.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8048 = a_2_8048 + 1;
            }
            f_3833.last_.set(x_3843);;
            f_3833.px_.set((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))));;
            p_3_8046 = self.f_cl_590_4(i64f(m::round((f_3833.px_.get() - f_3833.X_.get()))), 0, (m_3841.w_.get() - 1.0));;
            {  let t14 = (if (m_3841.by_.r().getif(p_3_8046) < 0) { (f_3833.base_.get() - (8.0 * m_3841.sy_.get())) } else { ((m_3841.Y_.get() + (m_3841.ty_.r().getif(p_3_8046) as f64)) + (((m_3841.by_.r().getif(p_3_8046) - m_3841.ty_.r().getif(p_3_8046)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3833.nb_.get(), f_3833.id_.get()))))) }); f_3833.py_.set(t14); };
            {  let t15 = f_3833.nb_.get(); let n_ = t15 + 1.0; f_3833.nb_.set(n_);  };
        }
        a_3_8049 = 0.0;;
        f_3833.bolt_.set(1e-9);;
        if (f_3833.ub_.get() < 2.4) {
            p_4_8047 = self.g_PUL_3712.getf(((((f_3833.nb_.get() * 2.0) + f_3833.id_.get()) + f_3833.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                p_4_8047 = self.g_PUL_3712.get(((i32f(f_3833.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8054 = 0;;
            'l2: while (i_3_8054 < p_4_8047.len()) {
                'c2: {
                    u_2_8050 = (f_3833.ub_.get() - p_4_8047.at(i_3_8054)[0]);;
                    if (u_2_8050 < 0.0) {
                        break 'c2;
                    }
                    u_3_8051 = ((if (u_2_8050 < 0.07) { (u_2_8050 / 0.07) } else { m::exp(((-(u_2_8050 - 0.07)) * 4.2)) }) * p_4_8047.at(i_3_8054)[1]);;
                    if (u_3_8051 >= a_3_8049) {
                        a_3_8049 = u_3_8051;;
                        {  let t16 = ((if (((i_3_8054 != 0) && same(f_3833.bid_.get(), f_3833.nb_.get())) && tr(f_3833.pn_.get())) { f_3833.bx_.get() } else { f_3833.px_.get() }) + (((self.f_hs_588_0(f_3833.nb_.get(), i_3_8054) - 0.5) * 17.0) * m_3841.sx_.get())); f_3833.fx_.set(t16); };
                        {  let t17 = (f_3833.py_.get() + (((self.f_hs_588_0(f_3833.nb_.get(), (i_3_8054 + 5)) - 0.5) * 6.0) * m_3841.sy_.get())); f_3833.fy_.set(t17); };
                    }
                }
                i_3_8054 = i_3_8054 + 1;
            }
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                u_4_8052 = ((f_3833.ub_.get() - p_4_8047.at(1)[0]) - 0.03);;
                k_3_8056 = (0.11 + (0.09 * self.f_hs_588_0(f_3833.nb_.get(), 9)));;
                if (u_4_8052 >= 0.0) {
                    f_3833.bolt_.set((if (u_4_8052 < k_3_8056) { 1.0 } else { m::exp(((-(u_4_8052 - k_3_8056)) * 6.0)) }));;
                }
                if (f_3833.bolt_.get() < 0.03) {
                    f_3833.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8057 = (self.f_cl_590_0(((w_2_8044 - 0.7) * 5.0), 0, 1) * f_3833.gain_.get());;
        f_3833.flash_.set((if (a_3_8049 < 0.02) { 1e-9 } else { (a_3_8049 * k_4_8057) }));;
        {  let t18 = f_3833.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8057)); f_3833.bolt_.set(t19);  };
        return f_3833.clone();
    }

    fn f_sn_882(&self, x_6138: f64) -> f64 {
        let l_g_SINT_5972 = self.g_SINT_5972.sl();
        return l_g_SINT_5972.get((i32f(((x_6138 * 162.9747) + 1048576.0)) & i32i(1023)));
    }

    fn f_luts_892(&self) {
        let l_g_LUTS_5960 = self.g_LUTS_5960.sl();
        let mut m_6218: i64 = 0;
        let mut i_6219: i64 = 0;
        let mut c_6220: i64 = 0;
        let mut v_6221: f64 = f64::NAN;
        let mut f_6222: f64 = f64::NAN;
        let mut l_6223: f64 = f64::NAN;
        let mut q_6224: i64 = 0;
        let mut a_6225: [f64; 3] = <[f64; 3]>::u();
        let mut b_6226: [f64; 3] = <[f64; 3]>::u();
        let mut k_6227: i64 = 0;
        let mut s_6228: f64 = f64::NAN;
        let mut t_6229: f64 = f64::NAN;
        let mut f_2_8992: f64 = f64::NAN;
        let mut t_2_8998: f64 = f64::NAN;
        k_6227 = 0;
        m_6218 = 0;;
        'l1: while (m_6218 < 7) {
            i_6219 = 0;;
            'l2: while (i_6219 < 65) {
                v_6221 = (((i_6219 as f64) / 64.0) * 6.0);;
                q_6224 = i64f(m::floor(v_6221));;
                f_6222 = (v_6221 - (q_6224 as f64));;
                if (q_6224 > 5) {
                    q_6224 = 5;;
                    f_6222 = 1.0;;
                }
                f_2_8992 = (if (f_6222 < 0.3) { 0.0 } else { (if (f_6222 > 0.7) { 1.0 } else { ((f_6222 - 0.3) * 2.5) }) });;
                a_6225 = self.g_RAMP_5952.at(m_6218).get(q_6224);;
                b_6226 = self.g_RAMP_5952.at(m_6218).get((q_6224 + 1));;
                l_6223 = self.f_cl_878((v_6221 / 4.2));;
                c_6220 = 0;;
                'l3: while (c_6220 < 3) {
                    t_6229 = (vg(&a_6225, c_6220) + ((vg(&b_6226, c_6220) - vg(&a_6225, c_6220)) * f_2_8992));;
                    s_6228 = (self.g_A_5980.r().get((21 + c_6220)) + ((self.g_A_5980.r().get((24 + c_6220)) - self.g_A_5980.r().get((21 + c_6220))) * l_6223));;
                    t_2_8998 = (((t_6229 * s_6228) / 255.0) * (0.72 + (0.28 * self.g_KEY_5988.get())));;
                    if ((self.g_HAZE_5992.get() as f64) > 0.01) {
                        t_2_8998 = (t_2_8998 + (((self.g_A_5980.r().get((3 + c_6220)) * 0.82) - t_2_8998) * (self.g_HAZE_5992.get() as f64)));;
                    }
                    t_2_8998 = (t_2_8998 + (self.g_FL_5993.get() * ((if (v_6221 > 3.0) { 80 } else { 8 }) as f64)));;
                    l_g_LUTS_5960.set({ let o_ = k_6227; k_6227 = o_ + 1; o_ }, (if (t_2_8998 > 255.0) { 255.0 } else { (if (t_2_8998 < 0.0) { 0.0 } else { t_2_8998 }) }));;
                    c_6220 = c_6220 + 1;
                }
                i_6219 = i_6219 + 1;
            }
            m_6218 = m_6218 + 1;
        }
    }

    fn f_aim_890(&self, len_6189: f64) {
        let l_g_SFA_6014 = self.g_SFA_6014.sl();
        let l_g_DX_6007 = self.g_DX_6007.sl();
        let l_g_DY_6008 = self.g_DY_6008.sl();
        let l_g_SAMP_6013 = self.g_SAMP_6013.sl();
        let mut x_6190: i64 = 0;
        let mut y_6191: i64 = 0;
        let mut p_6192: i64 = 0;
        let mut lx_6193: f64 = f64::NAN;
        let mut ly_6194: f64 = f64::NAN;
        let mut l_6195: f64 = f64::NAN;
        let mut i_6196: i64 = 0;
        let mut mx_6197: i64 = 0;
        let mut my_6198: i64 = 0;
        let mut q_6199: i64 = 0;
        let mut i_2_8970: i64 = 0;
        if (((m::abs((self.g_LX_5985.get() - self.g_KLX_6009.get())) + m::abs((self.g_LY_5986.get() - self.g_KLY_6010.get()))) < 0.3) && (m::abs((len_6189 - self.g_KLN_6011.get())) < 0.05)) {
            return;
        }
        self.g_KLX_6009.set(self.g_LX_5985.get());;
        self.g_KLY_6010.set(self.g_LY_5986.get());;
        self.g_KLN_6011.set(len_6189);;
        i_6196 = 0;;
        'l1: while (i_6196 < 7) {
            l_g_SFA_6014.set(i_6196, (1.05 - ((0.5 * ((i_6196 + 1) as f64)) / 7.0)));;
            i_6196 = i_6196 + 1;
        }
        y_6191 = 0;;
        'l2: while (y_6191 < 64) {
            x_6190 = 36;;
            'l3: while (x_6190 < 128) {
                'c3: {
                    p_6192 = ((y_6191 * 128) + x_6190);;
                    lx_6193 = (self.g_LX_5985.get() - (x_6190 as f64));;
                    ly_6194 = (self.g_LY_5986.get() - (y_6191 as f64));;
                    l_6195 = (m::sqrt(((lx_6193 * lx_6193) + (ly_6194 * ly_6194))) + 0.01);;
                    lx_6193 = (lx_6193 / l_6195);;
                    ly_6194 = (ly_6194 / l_6195);;
                    l_g_DX_6007.set(p_6192, lx_6193);;
                    l_g_DY_6008.set(p_6192, ly_6194);;
                    if ((((y_6191 < 2) || (y_6191 > 59)) || (x_6190 < 38)) || (x_6190 > 125)) {
                        break 'c3;
                    }
                    lx_6193 = (lx_6193 * (len_6189 / 7.0));;
                    ly_6194 = (ly_6194 * (len_6189 / 7.0));;
                    q_6199 = (p_6192 * 7);;
                    i_2_8970 = 1;;
                    'l4: while (i_2_8970 <= 7) {
                        mx_6197 = i64f(m::floor((((x_6190 as f64) + (lx_6193 * (i_2_8970 as f64))) + 0.5)));;
                        my_6198 = i64f(m::floor((((y_6191 as f64) + (ly_6194 * (i_2_8970 as f64))) + 0.5)));;
                        l_g_SAMP_6013.seti(((q_6199 + i_2_8970) - 1), (if ((((mx_6197 < 38) || (mx_6197 > 125)) || (my_6198 < 2)) || (my_6198 > 59)) { 0 } else { ((my_6198 * 128) + mx_6197) }));;
                        i_2_8970 = i_2_8970 + 1;
                    }
                }
                x_6190 = x_6190 + 1;
            }
            y_6191 = y_6191 + 1;
        }
    }

    fn f_lightField_891(&self, S_6200: &R<S6>) {
        let l_g_BARL_6015 = self.g_BARL_6015.sl();
        let l_g_MLAMP_6002 = self.g_MLAMP_6002.sl();
        let l_g_MBEAM_6003 = self.g_MBEAM_6003.sl();
        let l_g_DIAG_6006 = self.g_DIAG_6006.sl();
        let l_g_LF_6000 = self.g_LF_6000.sl();
        let mut i_6201: i64 = 0;
        let mut d_6202: f64 = f64::NAN;
        let mut v_6203: f64 = f64::NAN;
        let mut p_6204: i64 = 0;
        let mut x_6205: i64 = 0;
        let mut y_6206: i64 = 0;
        let mut a_6207: f64 = f64::NAN;
        let mut b_6208: f64 = f64::NAN;
        let mut bar_6209: f64 = f64::NAN;
        let mut bp_6210: f64 = f64::NAN;
        let mut cs_6211: f64 = f64::NAN;
        let mut rp_6212: i64 = 0;
        let mut r1_6213: f64 = f64::NAN;
        let mut r2_6214: f64 = f64::NAN;
        let mut t_6216: f64 = f64::NAN;
        let mut v_3_8980: f64 = f64::NAN;
        let mut d_2_8981: f64 = f64::NAN;
        let mut d_4_8983: f64 = f64::NAN;
        let mut d_5_8984: f64 = f64::NAN;
        a_6207 = (self.g_LMP_5990.get() * (0.5 + (0.5 * self.g_NI_5994.get())));
        b_6208 = self.g_BEAM_5991.get();
        bar_6209 = (self.g_D0_5997.get() * (((self.g_w_5981.r().get(0) + (self.g_w_5981.r().get(2) * 0.9)) + (self.g_w_5981.r().get(7) * 0.7)) + (self.g_w_5981.r().get(9) * 0.35)));
        bp_6210 = (30.0 + (S_6200.bar_.get() * 150.0));
        cs_6211 = ((self.g_w_5981.r().get(1) * 0.5) * (1.0 - (0.55 * self.g_NI_5994.get())));
        rp_6212 = 0;
        t_6216 = S_6200.t_.get();
        i_6201 = 0;;
        'l1: while (i_6201 < 1600) {
            v_6203 = 0.0;;
            if (bar_6209 > 0.01) {
                d_6202 = ((((i_6201 as f64) * 0.1) - bp_6210) / 6.0);;
                if ((d_6202 > (-2.4)) && (d_6202 < 2.4)) {
                    v_6203 = (v_6203 + ((bar_6209 * 0.3) * m::exp(((-d_6202) * d_6202))));;
                }
                d_2_8981 = (((((i_6201 as f64) * 0.1) - bp_6210) - 14.0) / 2.4);;
                if ((d_2_8981 > -2.0) && (d_2_8981 < 2.0)) {
                    v_6203 = (v_6203 + ((bar_6209 * 0.16) * m::exp(((-d_2_8981) * d_2_8981))));;
                }
            }
            if (cs_6211 > 0.01) {
                d_4_8983 = (self.f_sn_882((((i_6201 as f64) * 0.0042) - S_6200.cs_.get())) + (0.3 * self.f_sn_882(((((i_6201 as f64) * 0.0105) - (S_6200.cs_.get() * 1.3)) + 1.0))));;
                v_6203 = (v_6203 + (cs_6211 * (0.13 - (0.37 * self.f_sm_879(((d_4_8983 * 2.0) + 0.3))))));;
            }
            l_g_BARL_6015.set(i_6201, v_6203);;
            i_6201 = i_6201 + 1;
        }
        y_6206 = 0;;
        'l2: while (y_6206 < 62) {
            r1_6213 = (1.7 * self.f_sn_882((((y_6206 as f64) * 0.22) + (t_6216 * 0.9))));;
            r2_6214 = (((y_6206 as f64) * 0.16) - (t_6216 * 1.9));;
            x_6205 = 36;;
            'l3: while (x_6205 < 128) {
                p_6204 = ((y_6206 * 128) + x_6205);;
                v_3_8980 = (((l_g_MLAMP_6002.get(p_6204) * a_6207) + (l_g_MBEAM_6003.get(p_6204) * b_6208)) + l_g_BARL_6015.get(l_g_DIAG_6006.geti(p_6204)));;
                if ((rp_6212 as f64) > 0.01) {
                    d_5_8984 = (self.f_sn_882((((x_6205 as f64) * 0.55) + r1_6213)) * self.f_sn_882((r2_6214 + ((x_6205 as f64) * 0.9))));;
                    if (d_5_8984 > 0.45) {
                        v_3_8980 = (v_3_8980 + (((rp_6212 as f64) * 0.36) * (d_5_8984 - 0.45)));;
                    }
                }
                l_g_LF_6000.set(p_6204, v_3_8980);;
                x_6205 = x_6205 + 1;
            }
            y_6206 = y_6206 + 1;
        }
    }

    fn f_turn_887(&self, g_6164: &R<S18>, T_6165: f64) {
        let mut i_6166: i64 = 0;
        let mut n_6167: f64 = f64::NAN;
        let mut f_6168: f64 = f64::NAN;
        let mut ff_6169: f64 = f64::NAN;
        let mut r_6170: f64 = f64::NAN;
        let mut p_6171: f64 = f64::NAN;
        let mut tw_6172: f64 = f64::NAN;
        let mut q_6173: f64 = f64::NAN;
        let mut c_6174: f64 = f64::NAN;
        let mut a_6175: f64 = f64::NAN;
        let mut z_6176: i64 = 0;
        let mut sT_6177: f64 = f64::NAN;
        let mut nt_6178: f64 = f64::NAN;
        let mut Ra_6179: f64 = f64::NAN;
        let mut Rr_6180: f64 = f64::NAN;
        let mut R_6181: f64 = f64::NAN;
        let mut ks_6182: f64 = f64::NAN;
        let mut tp_6183: f64 = f64::NAN;
        let mut ff_2_8945: f64 = f64::NAN;
        let mut p_2_8947: f64 = f64::NAN;
        let mut a_2_8949: f64 = f64::NAN;
        let mut a_3_8950: i64 = 0;
        let mut a_4_8951: f64 = f64::NAN;
        let mut a_5_8952: f64 = f64::NAN;
        let mut a_6_8953: f64 = f64::NAN;
        let mut a_7_8954: f64 = f64::NAN;
        let mut q_2_8957: f64 = f64::NAN;
        let mut q_3_8958: f64 = f64::NAN;
        let mut q_4_8959: f64 = f64::NAN;
        let mut c_2_8961: f64 = f64::NAN;
        let mut c_3_8962: f64 = f64::NAN;
        n_6167 = g_6164.k_.get();
        sT_6177 = (g_6164.s_.get() * T_6165);
        nt_6178 = g_6164.n_.get();
        Ra_6179 = g_6164.Ra_.get();
        Rr_6180 = g_6164.Rr_.get();
        R_6181 = g_6164.R_.get();
        ks_6182 = (g_6164.sp_.get() / nt_6178);
        tp_6183 = (6.283185307179586 / nt_6178);
        i_6166 = 0;;
        'l1: while ((i_6166 as f64) < n_6167) {
            'c1: {
                z_6176 = g_6164.z_.r().geti(i_6166);;
                if (z_6176 == 0) {
                    break 'c1;
                }
                r_6170 = g_6164.r_.r().get(i_6166);;
                f_6168 = (g_6164.u_.r().get(i_6166) + sT_6177);;
                if (z_6176 == 1) {
                    ff_6169 = (f_6168 - (i64f(m::floor((f_6168 + 0.5))) as f64));;
                    p_6171 = (tp_6183 * r_6170);;
                    a_6175 = (if (ff_6169 < 0.0) { (-ff_6169) } else { ff_6169 });;
                    tw_6172 = (((p_6171 * (0.235 - ((0.062 * (r_6170 - R_6181)) / 1.7))) - (a_6175 * p_6171)) + 0.5);;
                    q_6173 = ((Ra_6179 - r_6170) + 0.5);;
                    c_6174 = (if (tw_6172 < q_6173) { tw_6172 } else { q_6173 });;
                    a_2_8949 = ((Rr_6180 - r_6170) + 0.5);;
                    if (a_2_8949 > c_6174) {
                        c_6174 = a_2_8949;;
                    }
                    g_6164.c_.r().set(i_6166, (if (c_6174 < 0.0) { 0.0 } else { (if (c_6174 > 1.0) { 1.0 } else { c_6174 }) }));;
                    if (r_6170 > Rr_6180) {
                        if ((tw_6172 < 1.35) && (q_6173 > 1.0)) {
                            a_3_8950 = (if (ff_6169 > 0.0) { 1 } else { (-1) });;
                            g_6164.ex_.r().set(i_6166, ((-(g_6164.ny_.r().get(i_6166))) * (a_3_8950 as f64)));;
                            g_6164.ey_.r().set(i_6166, (g_6164.nx_.r().get(i_6166) * (a_3_8950 as f64)));;
                        } else {
                            g_6164.ex_.r().set(i_6166, g_6164.nx_.r().get(i_6166));;
                            g_6164.ey_.r().set(i_6166, g_6164.ny_.r().get(i_6166));;
                        }
                        g_6164.eg_.r().set(i_6166, (if (q_6173 < 1.6) { 1.0 } else { 0.55 }));;
                    }
                } else {
                    if (z_6176 == 2) {
                        a_4_8951 = (f_6168 * ks_6182);;
                        a_5_8952 = (((a_4_8951 - (i64f(m::floor((a_4_8951 + 0.5))) as f64)) * 6.283185307179586) / g_6164.sp_.get());;
                        c_2_8961 = ((g_6164.sw_.get() - (m::abs(self.f_sn_882(a_5_8952)) * r_6170)) + 0.5);;
                        q_2_8957 = ((g_6164.rh_.get() - r_6170) + 0.5);;
                        if (q_2_8957 > c_2_8961) {
                            c_2_8961 = q_2_8957;;
                        }
                        q_3_8958 = ((r_6170 - g_6164.ri_.get()) + 0.5);;
                        if (q_3_8958 > c_2_8961) {
                            c_2_8961 = q_3_8958;;
                        }
                        g_6164.c_.r().set(i_6166, (if (c_2_8961 < 0.0) { 0.0 } else { (if (c_2_8961 > 1.0) { 1.0 } else { c_2_8961 }) }));;
                    } else {
                        ff_2_8945 = (f_6168 - (i64f(m::floor(f_6168)) as f64));;
                        p_2_8947 = (tp_6183 * r_6170);;
                        q_4_8959 = ((Rr_6180 + ((Ra_6179 - Rr_6180) * (if (ff_2_8945 < 0.82) { (1.0 - (ff_2_8945 / 0.82)) } else { 0.0 }))) - r_6170);;
                        c_3_8962 = ((q_4_8959 * 0.8) + 0.5);;
                        a_6_8953 = ((ff_2_8945 * p_2_8947) + 0.5);;
                        if ((r_6170 > (Rr_6180 + 0.5)) && (a_6_8953 < c_3_8962)) {
                            c_3_8962 = a_6_8953;;
                        }
                        a_7_8954 = ((Rr_6180 - r_6170) + 0.5);;
                        if (a_7_8954 > c_3_8962) {
                            c_3_8962 = a_7_8954;;
                        }
                        g_6164.c_.r().set(i_6166, (if (c_3_8962 < 0.0) { 0.0 } else { (if (c_3_8962 > 1.0) { 1.0 } else { c_3_8962 }) }));;
                        if ((ff_2_8945 * p_2_8947) < 1.3) {
                            g_6164.ex_.r().set(i_6166, g_6164.ny_.r().get(i_6166));;
                            g_6164.ey_.r().set(i_6166, (-(g_6164.nx_.r().get(i_6166))));;
                            g_6164.eg_.r().set(i_6166, 0.9);;
                        } else {
                            g_6164.ex_.r().set(i_6166, g_6164.nx_.r().get(i_6166));;
                            g_6164.ey_.r().set(i_6166, g_6164.ny_.r().get(i_6166));;
                            g_6164.eg_.r().set(i_6166, (if (q_4_8959 < 1.5) { 0.9 } else { 0.2 }));;
                        }
                    }
                }
            }
            i_6166 = i_6166 + 1;
        }
    }

    fn f_sash_917(&self, S_6450: &R<S6>) -> i64 {
        return i64f(m::floor((((2.0 + ((((27 - 2) - 4) as f64) * self.f_sm_879((S_6450.op_.get() * 1.05)))) + (if (S_6450.op_.get() > 0.3) { ((1.2 * self.f_sn_882((S_6450.t_.get() * 2.1))) * S_6450.op_.get()) } else { 0.0 })) + 0.001)));
    }

    fn f_put_894_0(&self, x_6233: i64, y_6234: i64, r_6235: i64, g_6236: i64, b_6237: i64, a_6238: f64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: i64 = 0;
        let mut g_2_9003: i64 = 0;
        let mut b_2_9004: i64 = 0;
        if (((((x_6233 < 0) || (y_6234 < 0)) || (x_6233 >= 128)) || (y_6234 >= 64)) || !(a_6238 > 0.0)) {
            return;
        }
        i_6239 = (((i32i(y_6234) | i32i(0)) * 128) + (i32i(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1.0) {
            a_6238 = 1.0;;
        }
        r_2_9002 = (if (r_6235 > 255) { 255 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255) { 255 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255) { 255 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((r_2_9002 - l_g_fb_5.geti(i_6239)) as f64) * a_6238)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((g_2_9003 - l_g_fb_5.geti((i_6239 + 1))) as f64) * a_6238)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((b_2_9004 - l_g_fb_5.geti((i_6239 + 2))) as f64) * a_6238)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_put_894_1(&self, x_6233: f64, y_6234: f64, r_6235: i64, g_6236: i64, b_6237: i64, a_6238: f64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: i64 = 0;
        let mut g_2_9003: i64 = 0;
        let mut b_2_9004: i64 = 0;
        if (((((x_6233 < 0.0) || (y_6234 < 0.0)) || (x_6233 >= 128.0)) || (y_6234 >= 64.0)) || !(a_6238 > 0.0)) {
            return;
        }
        i_6239 = (((i32f(y_6234) | i32i(0)) * 128) + (i32f(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1.0) {
            a_6238 = 1.0;;
        }
        r_2_9002 = (if (r_6235 > 255) { 255 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255) { 255 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255) { 255 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((r_2_9002 - l_g_fb_5.geti(i_6239)) as f64) * a_6238)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((g_2_9003 - l_g_fb_5.geti((i_6239 + 1))) as f64) * a_6238)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((b_2_9004 - l_g_fb_5.geti((i_6239 + 2))) as f64) * a_6238)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_put_894_2(&self, x_6233: i64, y_6234: i64, r_6235: f64, g_6236: f64, b_6237: f64, a_6238: f64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: f64 = f64::NAN;
        let mut g_2_9003: f64 = f64::NAN;
        let mut b_2_9004: f64 = f64::NAN;
        if (((((x_6233 < 0) || (y_6234 < 0)) || (x_6233 >= 128)) || (y_6234 >= 64)) || !(a_6238 > 0.0)) {
            return;
        }
        i_6239 = (((i32i(y_6234) | i32i(0)) * 128) + (i32i(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1.0) {
            a_6238 = 1.0;;
        }
        r_2_9002 = (if (r_6235 > 255.0) { 255.0 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255.0) { 255.0 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255.0) { 255.0 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_2_9002 - (l_g_fb_5.geti(i_6239) as f64)) * a_6238)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_2_9003 - (l_g_fb_5.geti((i_6239 + 1)) as f64)) * a_6238)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_2_9004 - (l_g_fb_5.geti((i_6239 + 2)) as f64)) * a_6238)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_sky_907(&self, S_6358: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6359: i64 = 0;
        let mut y_6360: i64 = 0;
        let mut u_6361: f64 = f64::NAN;
        let mut a_6362: Ta<f64> = <Ta<f64>>::u();
        let mut h_6363: Ta<f64> = <Ta<f64>>::u();
        let mut d_6364: f64 = f64::NAN;
        let mut k_6365: f64 = f64::NAN;
        let mut i_6366: i64 = 0;
        let mut f_6367: f64 = f64::NAN;
        let mut r_6368: f64 = f64::NAN;
        let mut g_6369: f64 = f64::NAN;
        let mut b_6370: f64 = f64::NAN;
        let mut v_6371: f64 = f64::NAN;
        let mut q_6372: i64 = 0;
        let mut y_2_9060: i64 = 0;
        let mut y_3_9061: i64 = 0;
        let mut x_3_9068: i64 = 0;
        let mut x_4_9069: i64 = 0;
        let mut k_2_9070: f64 = f64::NAN;
        let mut d_3_9072: f64 = f64::NAN;
        a_6362 = self.g_A_5980.get();
        h_6363 = S_6358.h_.get();
        f_6367 = (1.0 - self.f_cl_878((((((((self.g_w_5981.r().get(3) + self.g_w_5981.r().get(4)) + self.g_w_5981.r().get(5)) + self.g_w_5981.r().get(6)) + self.g_w_5981.r().get(8)) + self.g_w_5981.r().get(11)) + (self.g_w_5981.r().get(10) * 0.9)) + (self.g_w_5981.r().get(7) * 0.5))));
        y_6360 = 0;;
        'l1: while (y_6360 < 42) {
            u_6361 = ((i64f(m::floor((self.f_cl_878(((y_6360 as f64) / 36.0)) * 9.0))) as f64) / 9.0);;
            r_6368 = (a_6362.get(0) + ((a_6362.get(3) - a_6362.get(0)) * u_6361));;
            g_6369 = (a_6362.get(1) + ((a_6362.get(4) - a_6362.get(1)) * u_6361));;
            b_6370 = (a_6362.get(2) + ((a_6362.get(5) - a_6362.get(2)) * u_6361));;
            q_6372 = (((y_6360 * 128) + 2) * 3);;
            x_6359 = 2;;
            'l2: while (x_6359 < 27) {
                l_g_fb_5.set({ let o_ = q_6372; q_6372 = o_ + 1; o_ }, r_6368);;
                l_g_fb_5.set({ let o_ = q_6372; q_6372 = o_ + 1; o_ }, g_6369);;
                l_g_fb_5.set({ let o_ = q_6372; q_6372 = o_ + 1; o_ }, b_6370);;
                x_6359 = x_6359 + 1;
            }
            y_6360 = y_6360 + 1;
        }
        k_6365 = (h_6363.get(1) * f_6367);;
        if (k_6365 > 0.02) {
            y_2_9060 = 19;;
            'l3: while (y_2_9060 < 38) {
                x_3_9068 = 2;;
                'l4: while (x_3_9068 < 27) {
                    d_6364 = m::sqrt(((((x_3_9068 as f64) - 14.5) * ((x_3_9068 as f64) - 14.5)) + (((y_2_9060 as f64) - 28.5) * ((y_2_9060 as f64) - 28.5))));;
                    if (d_6364 < 13.0) {
                        self.f_put_894_0(x_3_9068, y_2_9060, 255, 244, 190, (k_6365 * (if (d_6364 < 4.0) { 1.0 } else { (0.5 * (1.0 - ((d_6364 - 4.0) / 9.0))) })));
                    }
                    x_3_9068 = x_3_9068 + 1;
                }
                y_2_9060 = y_2_9060 + 1;
            }
        }
        k_2_9070 = (h_6363.get(2) * self.f_cl_878((f_6367 + (self.g_w_5981.r().get(4) * 0.25))));;
        if (k_2_9070 > 0.02) {
            i_6366 = 0;;
            'l5: while (i_6366 < 6) {
                self.f_put_894_1(vg(&([4.0, 8.0, 25.0, 23.0, 12.0, 5.0]), i_6366), vg(&([5.0, 14.0, 4.0, 26.0, 25.0, 24.0]), i_6366), 230, 238, 255, ((h_6363.get(2) * f_6367) * (0.55 + (0.3 * self.f_sn_882(((S_6358.t_.get() * 0.9) + ((i_6366 * 2) as f64)))))));
                i_6366 = i_6366 + 1;
            }
            y_3_9061 = 0;;
            'l6: while (y_3_9061 < 21) {
                x_4_9069 = 2;;
                'l7: while (x_4_9069 < 27) {
                    d_3_9072 = m::sqrt(((((x_4_9069 as f64) - 17.5) * ((x_4_9069 as f64) - 17.5)) + (((y_3_9061 as f64) - 11.5) * ((y_3_9061 as f64) - 11.5))));;
                    if (d_3_9072 < 4.6) {
                        v_6371 = (if (((((x_4_9069 as f64) - 17.5) - (0.25 * ((y_3_9061 as f64) - 11.5))) > 2.6) && (self.g_w_5981.r().get(4) < 0.5)) { 0.6 } else { 1.0 });;
                        self.f_put_894_2(x_4_9069, y_3_9061, (255.0 * v_6371), (250.0 * v_6371), (224.0 * (if (v_6371 < 1.0) { 0.8 } else { 1.0 })), k_2_9070);
                    } else {
                        if (d_3_9072 < 11.6) {
                            self.f_put_894_0(x_4_9069, y_3_9061, 190, 210, 255, ((k_2_9070 * 0.24) * (1.0 - ((d_3_9072 - 4.6) / 7.0))));
                        }
                    }
                    x_4_9069 = x_4_9069 + 1;
                }
                y_3_9061 = y_3_9061 + 1;
            }
        }
    }

    fn f_cloud_908(&self, m_6373: &Arr<Sym>, cx_6374: f64, cy_6375: i64, k_6376: f64, h_6377: &Ta<f64>) {
        let mut x_6378: i64 = 0;
        let mut y_6379: i64 = 0;
        let mut s_6380: Sym = Sym(0);
        let mut c_6381: f64 = f64::NAN;
        let mut r_6382: i64 = 0;
        let mut i_6383: i64 = 0;
        let mut n_6384: f64 = f64::NAN;
        i_6383 = i64f(m::floor(cx_6374));
        y_6379 = 0;;
        'l1: while (y_6379 < m_6373.len()) {
            s_6380 = m_6373.get(y_6379);;
            x_6378 = 0;;
            'l2: while (x_6378 < self.st.len(s_6380)) {
                'c2: {
                    c_6381 = (self.st.code_at(s_6380, (x_6378 as f64)) - 48.0);;
                    r_6382 = (i_6383 + x_6378);;
                    if (((c_6381 < 1.0) || (r_6382 < 2)) || (r_6382 >= 27)) {
                        break 'c2;
                    }
                    n_6384 = (c_6381 - 1.0);;
                    self.f_put_894_2(r_6382, (cy_6375 + y_6379), (((vgf(&([255.0, 228.0, 196.0]), n_6384) * h_6377.get(0)) + (vgf(&([255.0, 240.0, 176.0]), n_6384) * h_6377.get(1))) + (vgf(&([168.0, 116.0, 72.0]), n_6384) * h_6377.get(2))), (((vgf(&([255.0, 236.0, 212.0]), n_6384) * h_6377.get(0)) + (vgf(&([214.0, 156.0, 104.0]), n_6384) * h_6377.get(1))) + (vgf(&([184.0, 134.0, 92.0]), n_6384) * h_6377.get(2))), (((vgf(&([255.0, 248.0, 236.0]), n_6384) * h_6377.get(0)) + (vgf(&([170.0, 140.0, 140.0]), n_6384) * h_6377.get(1))) + (vgf(&([226.0, 184.0, 146.0]), n_6384) * h_6377.get(2))), k_6376);
                }
                x_6378 = x_6378 + 1;
            }
            y_6379 = y_6379 + 1;
        }
    }

    fn f_clouds_909(&self, S_6385: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_6386: f64 = f64::NAN;
        let mut h_6387: Ta<f64> = <Ta<f64>>::u();
        let mut x_6388: i64 = 0;
        let mut y_6389: i64 = 0;
        let mut d_6390: f64 = f64::NAN;
        let mut v_6391: f64 = f64::NAN;
        let mut i_6392: i64 = 0;
        let mut n_6393: f64 = f64::NAN;
        let mut k_2_9080: f64 = f64::NAN;
        let mut k_3_9081: f64 = f64::NAN;
        let mut y_3_9083: i64 = 0;
        let mut y_4_9084: i64 = 0;
        let mut x_3_9086: i64 = 0;
        let mut x_4_9087: i64 = 0;
        let mut d_3_9089: f64 = f64::NAN;
        k_6386 = ((self.g_w_5981.r().get(0) + self.g_w_5981.r().get(2)) + (self.g_w_5981.r().get(7) * 0.8));
        h_6387 = S_6385.h_.get();
        if (k_6386 > 0.02) {
            self.f_cloud_908(&self.g_CLA_6039, (((S_6385.cl_.get() + 14.0) % 46.0) - 14.0), 7, (k_6386 * (1.0 - h_6387.get(2))), &h_6387);
            self.f_cloud_908(&self.g_CLA_6039, ((((S_6385.cl_.get() * 1.3) + 38.0) % 52.0) - 14.0), 24, k_6386, &h_6387);
        }
        if (self.g_w_5981.r().get(1) > 0.02) {
            self.f_cloud_908(&self.g_CLB_6040, ((((S_6385.cl_.get() * 1.4) + 26.0) % 62.0) - 30.0), 4, self.g_w_5981.r().get(1), &h_6387);
            self.f_cloud_908(&self.g_CLA_6039, (((S_6385.cl_.get() + 3.0) % 48.0) - 14.0), 25, self.g_w_5981.r().get(1), &h_6387);
        }
        k_2_9080 = self.g_w_5981.r().get(3);;
        if (k_2_9080 > 0.02) {
            y_6389 = 3;;
            'l1: while (y_6389 < 30) {
                x_6388 = 2;;
                'l2: while (x_6388 < 27) {
                    d_6390 = (self.f_sn_882((((y_6389 as f64) * 0.62) + (self.f_sn_882((((x_6388 as f64) - (S_6385.cl_.get() * 2.0)) * 0.07)) * 1.1))) + (0.5 * self.f_sn_882(((((y_6389 as f64) * 0.27) + ((x_6388 as f64) * 0.03)) + 2.0))));;
                    if (d_6390 > 0.55) {
                        self.f_put_894_2(x_6388, y_6389, (((255.0 * h_6387.get(0)) + (236.0 * h_6387.get(1))) + (104.0 * h_6387.get(2))), (((255.0 * h_6387.get(0)) + (184.0 * h_6387.get(1))) + (116.0 * h_6387.get(2))), (((255.0 * h_6387.get(0)) + (180.0 * h_6387.get(1))) + (152.0 * h_6387.get(2))), (k_2_9080 * 0.5));
                    } else {
                        if (d_6390 < (-0.75)) {
                            self.f_put_894_2(x_6388, y_6389, (self.g_A_5980.r().get(0) * 0.85), (self.g_A_5980.r().get(1) * 0.87), (self.g_A_5980.r().get(2) * 0.9), (k_2_9080 * 0.8));
                        }
                    }
                    x_6388 = x_6388 + 1;
                }
                y_6389 = y_6389 + 1;
            }
        }
        k_3_9081 = (((((self.g_w_5981.r().get(5) * 0.8) + self.g_w_5981.r().get(6)) + (self.g_w_5981.r().get(11) * 1.2)) + self.g_w_5981.r().get(8)) + (self.g_w_5981.r().get(9) * 0.5));;
        if (k_3_9081 > 0.02) {
            x_3_9086 = 2;;
            'l3: while (x_3_9086 < 27) {
                d_3_9089 = ((13.0 + (4.0 * self.f_sn_882((((x_3_9086 as f64) - S_6385.cl_.get()) * 0.16)))) + (1.5 * self.f_sn_882((((x_3_9086 as f64) - S_6385.cl_.get()) * 0.43))));;
                v_6391 = (22.0 + (3.0 * self.f_sn_882(((((x_3_9086 as f64) - (S_6385.cl_.get() * 1.4)) * 0.13) + 2.0))));;
                y_3_9083 = 0;;
                'l4: while ((y_3_9083 as f64) < v_6391) {
                    n_6393 = (1.0 - ((if ((y_3_9083 as f64) < d_3_9089) { 0.26 } else { 0.13 }) * k_3_9081));;
                    i_6392 = (((y_3_9083 * 128) + x_3_9086) * 3);;
                    { let t0 = i_6392; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * n_6393); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_6392 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * n_6393); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_6392 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * n_6393); l_g_fb_5.set(t6, t8);  };
                    y_3_9083 = y_3_9083 + 1;
                }
                x_3_9086 = x_3_9086 + 1;
            }
        }
        if (self.g_w_5981.r().get(11) > 0.02) {
            y_4_9084 = 26;;
            'l5: while (y_4_9084 < 36) {
                x_4_9087 = 2;;
                'l6: while (x_4_9087 < 27) {
                    if ((y_4_9084 as f64) > ((29.5 + (1.1 * self.f_sn_882((((x_4_9087 as f64) * 0.9) + 1.0)))) + (0.8 * self.f_sn_882(((x_4_9087 as f64) * 0.37))))) {
                        self.f_put_894_2(x_4_9087, y_4_9084, (((226.0 * h_6387.get(0)) + (255.0 * h_6387.get(1))) + (70.0 * h_6387.get(2))), (((214.0 * h_6387.get(0)) + (140.0 * h_6387.get(1))) + (100.0 * h_6387.get(2))), (((150.0 * h_6387.get(0)) + (80.0 * h_6387.get(1))) + (150.0 * h_6387.get(2))), (self.g_w_5981.r().get(11) * 0.6));
                    }
                    x_4_9087 = x_4_9087 + 1;
                }
                y_4_9084 = y_4_9084 + 1;
            }
        }
    }

    fn f_lum_601(&self, c_3878: &Arr<f64>) -> f64 {
        return ((((c_3878.get(0) * 0.3) + (c_3878.get(1) * 0.59)) + (c_3878.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3879: &R<S15>, hw_3880: [f64; 3], sky_3881: &Arr<Arr<f64>>, tones_3882: &Arr<Arr<f64>>) {
        let mut c_3883: Ta<f64> = <Ta<f64>>::u();
        let mut i_3884: i64 = 0;
        let mut n_3885: i64 = 0;
        let mut u_3886: f64 = f64::NAN;
        let mut k_3887: i64 = 0;
        let mut a_3888: Arr<f64> = <Arr<f64>>::u();
        let mut b_3889: Arr<f64> = <Arr<f64>>::u();
        let mut s_3890: f64 = f64::NAN;
        let mut g_3891: f64 = f64::NAN;
        let mut u_2_8074: f64 = f64::NAN;
        let mut u_4_8076: f64 = f64::NAN;
        let mut n_2_8078: i64 = 0;
        let mut n_3_8079: i64 = 0;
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
                n_2_8078 = 0;;
                'l3: while (n_2_8078 < 3) {
                    c_3883.set(((i_3884 * 3) + n_2_8078), (((vg(&self.g_RAMP_3709.at(0).at(i_3884), n_2_8078) * hw_3880[0]) + (vg(&self.g_RAMP_3709.at(1).at(i_3884), n_2_8078) * hw_3880[1])) + (vg(&self.g_RAMP_3709.at(2).at(i_3884), n_2_8078) * hw_3880[2])));;
                    n_2_8078 = n_2_8078 + 1;
                }
                if sky_3881.clone().some() {
                    a_3888 = sky_3881.get(0);;
                    b_3889 = sky_3881.get((sky_3881.len() - 1));;
                    f_3879.q_.r().set(0, c_3883.get((i_3884 * 3)));;
                    f_3879.q_.r().set(1, c_3883.get(((i_3884 * 3) + 1)));;
                    f_3879.q_.r().set(2, c_3883.get(((i_3884 * 3) + 2)));;
                    u_2_8074 = ((i_3884 as f64) / 7.0);;
                    g_3891 = (self.f_lum_601(&f_3879.q_.get()) / ((self.f_lum_601(&a_3888) * (1.0 - u_2_8074)) + (self.f_lum_601(&b_3889) * u_2_8074)));;
                    n_3_8079 = 0;;
                    'l4: while (n_3_8079 < 3) {
                        s_3890 = m::min(255.0, (((a_3888.get(n_3_8079) * (1.0 - u_2_8074)) + (b_3889.get(n_3_8079) * u_2_8074)) * g_3891));;
                        { let t0 = ((i_3884 * 3) + n_3_8079); let t1 = c_3883.get(t0); let t2 = (t1 + ((s_3890 - c_3883.get(((i_3884 * 3) + n_3_8079))) * f_3879.tint_.get())); c_3883.set(t0, t2);  };
                        n_3_8079 = n_3_8079 + 1;
                    }
                }
            }
            i_3884 = i_3884 + 1;
        }
        'l5: while (i_3884 < 11) {
            u_4_8076 = vg(&([0.5, 0.85, 1.0]), (i_3884 - 8));;
            c_3883.set((i_3884 * 3), (c_3883.get(21) + ((255.0 - c_3883.get(21)) * u_4_8076)));;
            c_3883.set(((i_3884 * 3) + 1), (c_3883.get(22) + ((251.0 - c_3883.get(22)) * u_4_8076)));;
            c_3883.set(((i_3884 * 3) + 2), (c_3883.get(23) + (((240.0 + (14.0 * hw_3880[2])) - c_3883.get(23)) * u_4_8076)));;
            i_3884 = i_3884 + 1;
        }
    }

    fn f_boil_600(&self, f_3845: &R<S15>, hw_3846: [f64; 3]) {
        let mut m_3847: R<S16> = <R<S16>>::u();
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
        let mut q_2_8061: f64 = f64::NAN;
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
                    q_2_8061 = (((j_3862 as f64) * s_3850) + (i_3861 as f64));;
                    a_3865 = ((A_3851.getf(q_2_8061) * (1.0 - u_3863)) * (1.0 - v_3864));;
                    b_3866 = ((A_3851.getf((q_2_8061 + 1.0)) * u_3863) * (1.0 - v_3864));;
                    c_3867 = ((A_3851.getf((q_2_8061 + s_3850)) * (1.0 - u_3863)) * v_3864);;
                    d_3868 = ((A_3851.getf(((q_2_8061 + s_3850) + 1.0)) * u_3863) * v_3864);;
                    e_3869 = (((a_3865 + b_3866) + c_3867) + d_3868);;
                    if (e_3869 < 0.05) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    m_3847.a_.r().setf(p_3857, (if (e_3869 > 0.72) { 1.0 } else { ((e_3869 - 0.05) * 1.49) }));;
                    m_3847.t_.r().setf(p_3857, (((((((H_3852.getf(q_2_8061) * a_3865) + (H_3852.getf((q_2_8061 + 1.0)) * b_3866)) + (H_3852.getf((q_2_8061 + s_3850)) * c_3867)) + (H_3852.getf(((q_2_8061 + s_3850) + 1.0)) * d_3868)) * hd_3876) + (((((U_3853.getf(q_2_8061) * a_3865) + (U_3853.getf((q_2_8061 + 1.0)) * b_3866)) + (U_3853.getf((q_2_8061 + s_3850)) * c_3867)) + (U_3853.getf(((q_2_8061 + s_3850) + 1.0)) * d_3868)) * hu_3875)) / e_3869));;
                }
                x_3855 = x_3855 + 1;
            }
            y_3856 = (y_3856 + ((if tr(f_3845.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3845.row_.set(((r_3854 + 1.0) % 3.0));;
        f_3845.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3892: &R<S15>, x_3893: i64) -> f64 {
        return f_3892.ground_.get();
    }

    fn f_rain_604(&self, f_3894: &R<S15>, buf_3895: &Ta<u8>, bw_3896: f64, bh_3897: f64, X_3898: i64, mask_3899: &Arr<f64>) {
        let mut m_3900: R<S16> = <R<S16>>::u();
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

    fn f_put_606(&self, x_3948: i64, y_3949: f64, a_3950: f64, f_3917: &R<S15>) {
        if (f_3917.pn_.get() < 200.0) {
            f_3917.pp_.r().setif((f_3917.pn_.get() * 2.0), x_3948);;
            f_3917.pp_.r().setf(((f_3917.pn_.get() * 2.0) + 1.0), y_3949);;
            { let t0 = f_3917.pa_.get(); let t2 = {  let t1 = f_3917.pn_.get(); let n_ = t1 + 1.0; f_3917.pn_.set(n_); t1 }; let t3 = a_3950; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3917: &R<S15>, X_3918: i64, bw_3919: f64, bh_3920: f64, mask_3921: &Arr<f64>) {
        let mut m_3922: R<S16> = <R<S16>>::u();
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
        let mut lean_2_8097: f64 = f64::NAN;
        let mut run_2_8098: i64 = 0;
        let mut x_3_8100: i64 = 0;
        let mut k_3_8102: i64 = 0;
        let mut k_4_8103: f64 = f64::NAN;
        let mut k_5_8104: i64 = 0;
        let mut k_6_8105: i64 = 0;
        let mut k_7_8106: i64 = 0;
        let mut y0_3_8108: f64 = f64::NAN;
        let mut g_3_8110: f64 = f64::NAN;
        let mut n_3_8112: f64 = f64::NAN;
        let mut y_3_8115: f64 = f64::NAN;
        let mut y_4_8116: i64 = 0;
        let mut v_3_8118: f64 = f64::NAN;
        let mut v_4_8119: f64 = f64::NAN;
        let mut xx_2_8120: f64 = f64::NAN;
        let mut d_2_8121: i64 = 0;
        let mut i_3_8123: i64 = 0;
        let mut bn_3_8125: i64 = 0;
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
        x_3_8100 = best_3942;;
        k_3_8102 = (x_3_8100 - X_3918);;
        y0_3_8108 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3_8102) as f64));;
        g_3_8110 = self.f_gnd_603(&f_3917, x_3_8100);;
        f_3917.bx_.set((x_3_8100 as f64));;
        f_3917.by_.set(y0_3_8108);;
        n_3_8112 = (g_3_8110 - y0_3_8108);;
        lean_2_8097 = ((self.f_R_607(sd_3923, &r_3934) - 0.5) * 0.7);;
        v_3_8118 = 0.0;;
        run_2_8098 = 0;;
        xx_3944 = (x_3_8100 as f64);;
        d_3931 = (if (self.f_R_607(sd_3923, &r_3934) < 0.5) { (-1) } else { 1 });;
        y_3_8115 = (y0_3_8108 - 3.0);;
        'l3: while (y_3_8115 < g_3_8110) {
            if ({ let o_ = run_2_8098; run_2_8098 = o_ - 1; o_ } <= 0) {
                d_3931 = (if (m::abs((xx_3944 - (x_3_8100 as f64))) > (3.0 + (n_3_8112 * 0.2))) { (if (xx_3944 > (x_3_8100 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3923, &r_3934) < 0.72) { (-d_3931) } else { d_3931 }) });;
                k_4_8103 = self.f_R_607(sd_3923, &r_3934);;
                v_3_8118 = (((d_3931 as f64) * (if (k_4_8103 < 0.3) { 0.2 } else { (if (k_4_8103 < 0.65) { 0.5 } else { (if (k_4_8103 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8097);;
                run_2_8098 = (if ((v_3_8118 * v_3_8118) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 3.6)))) });;
            }
            i_3924 = i64f(m::round(xx_3944));;
            xx_3944 = self.f_cl_590_3((xx_3944 + v_3_8118), (f_3917.x0_.get() + 1.0), (f_3917.x1_.get() - 2.0));;
            k_5_8104 = i64f(m::round(xx_3944));;
            self.f_put_606(i_3924, y_3_8115, (if (y_3_8115 < y0_3_8108) { (0.35 + (0.2 * ((y_3_8115 - y0_3_8108) + 3.0))) } else { 1.0 }), &f_3917);
            if ((k_5_8104 - i_3924).abs() > 1) {
                bn_3935 = (i_3924 + (if (k_5_8104 > i_3924) { 1 } else { (-1) }));;
                'l4: while (bn_3935 != k_5_8104) {
                    self.f_put_606(bn_3935, y_3_8115, (if (y_3_8115 < y0_3_8108) { 0.4 } else { 1.0 }), &f_3917);
                    bn_3935 = (bn_3935 + (if (k_5_8104 > i_3924) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3940.push([(i_3924 as f64), y_3_8115, v_3_8118]);
            y_3_8115 = y_3_8115 + 1.0;
        }
        bn_3_8125 = (if (n_3_8112 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 2.99)))) });;
        i_3_8123 = 0;;
        'l5: while (i_3_8123 < bn_3_8125) {
            'c5: {
                k_6_8105 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8123 as f64) + (self.f_R_607(sd_3923, &r_3934) * 0.8))) / (bn_3_8125 as f64))) * n_3_8112))));;
                if (k_6_8105 >= (S_3940.len() - 2)) {
                    break 'c5;
                }
                bx_3936 = S_3940.at(k_6_8105)[0];;
                by_3937 = S_3940.at(k_6_8105)[1];;
                d_2_8121 = (if ((i_3_8123 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3923, 3) < 0.5) {
                    d_2_8121 = (-d_2_8121);;
                }
                len_3938 = m::min(((g_3_8110 - 1.0) - by_3937), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3923, &r_3934))) * n_3_8112)))) as f64));;
                v_4_8119 = ((d_2_8121 as f64) * (0.8 + (self.f_R_607(sd_3923, &r_3934) * 0.7)));;
                xx_2_8120 = (bx_3936 + (d_2_8121 as f64));;
                y_4_8116 = 1;;
                'l6: while ((y_4_8116 as f64) <= len_3938) {
                    self.f_put_606(i64f(m::round(xx_2_8120)), (by_3937 + (y_4_8116 as f64)), (0.72 - ((0.5 * (y_4_8116 as f64)) / len_3938)), &f_3917);
                    k_7_8106 = i64f(m::round(xx_2_8120));;
                    xx_2_8120 = (xx_2_8120 + (v_4_8119 * (0.45 + (1.0 * self.f_R_607(sd_3923, &r_3934)))));;
                    if ((((i64f(m::round(xx_2_8120)) - k_7_8106)).abs() > 1) && ((y_4_8116 as f64) < len_3938)) {
                        self.f_put_606((k_7_8106 + d_2_8121), (by_3937 + (y_4_8116 as f64)), (0.66 - ((0.5 * (y_4_8116 as f64)) / len_3938)), &f_3917);
                    }
                    y_4_8116 = y_4_8116 + 1;
                }
            }
            i_3_8123 = i_3_8123 + 1;
        }
    }

    fn f_dot_609(&self, x_3971: i64, y_3972: i64, r_3973: f64, g_3974: f64, bl_3975: f64, a_3976: f64, f_3951: &R<S15>, bh_3954: f64, mask_3957: &Arr<f64>, bw_3953: f64, buf_3952: &Ta<u8>) {
        let mut j_6827: f64 = f64::NAN;
        if ((((((x_3971 as f64) < f_3951.x0_.get()) || ((x_3971 as f64) >= f_3951.x1_.get())) || ((y_3972 as f64) < f_3951.y0_.get())) || ((y_3972 as f64) >= bh_3954)) || (mask_3957.clone().some() && !tr(mask_3957.getf((((y_3972 as f64) * bw_3953) + (x_3971 as f64)))))) {
            return;
        }
        j_6827 = ((((y_3972 as f64) * bw_3953) + (x_3971 as f64)) * 3.0);;
        { let t0 = j_6827; let t1 = buf_3952.getif(t0); let t2 = ((t1 as f64) + ((r_3973 - (buf_3952.getif(j_6827) as f64)) * a_3976)); buf_3952.setf(t0, t2);  };
        { let t3 = (j_6827 + 1.0); let t4 = buf_3952.getif(t3); let t5 = ((t4 as f64) + ((g_3974 - (buf_3952.getif((j_6827 + 1.0)) as f64)) * a_3976)); buf_3952.setf(t3, t5);  };
        { let t6 = (j_6827 + 2.0); let t7 = buf_3952.getif(t6); let t8 = ((t7 as f64) + ((bl_3975 - (buf_3952.getif((j_6827 + 2.0)) as f64)) * a_3976)); buf_3952.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3951: &R<S15>, buf_3952: &Ta<u8>, bw_3953: f64, bh_3954: f64, X_3955: i64, hw_3956: [f64; 3], mask_3957: &Arr<f64>) {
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
        let mut q_2_8133: f64 = f64::NAN;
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
                    q_2_8133 = self.f_cl_590_0(((b_3964 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3959, y_3960, (hr_3966 + ((255.0 - hr_3966) * q_2_8133)), ((hg_3967 as f64) + (((254 - hg_3967) as f64) * q_2_8133)), (hb_3968 + ((246.0 - hb_3968) * q_2_8133)), (core_3965 * a_3961), &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                }
                i_3958 = i_3958 + 1;
            }
            k_3963 = k_3963 + 1;
        }
    }

    fn f_draw_610(&self, f_3977: &R<S15>, buf_3978: &Ta<u8>, bw_3979: f64, bh_3980: f64, hw_3981: [f64; 3], sky_3982: &Arr<Arr<f64>>, tones_3983: &Arr<Arr<f64>>, mask_3984: &Arr<f64>) {
        let mut m_3985: R<S16> = <R<S16>>::u();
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
        let mut E_4008: R<S17> = <R<S17>>::u();
        let mut L_4009: f64 = f64::NAN;
        let mut M_4010: f64 = f64::NAN;
        let mut R_4011: f64 = f64::NAN;
        let mut lv_4012: f64 = f64::NAN;
        let mut hz_4013: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8135: f64 = f64::NAN;
        let mut R_2_8136: f64 = f64::NAN;
        let mut x_3_8139: f64 = f64::NAN;
        let mut x_4_8140: f64 = f64::NAN;
        let mut v_3_8142: f64 = f64::NAN;
        let mut v_4_8143: f64 = f64::NAN;
        let mut v_5_8144: f64 = f64::NAN;
        let mut v_6_8145: f64 = f64::NAN;
        let mut v_7_8146: f64 = f64::NAN;
        let mut v_8_8147: f64 = f64::NAN;
        let mut y_3_8149: f64 = f64::NAN;
        let mut y_4_8150: f64 = f64::NAN;
        let mut E_2_8152: R<S17> = <R<S17>>::u();
        let mut q_2_8153: f64 = f64::NAN;
        let mut p_3_8155: f64 = f64::NAN;
        let mut j_3_8158: f64 = f64::NAN;
        let mut i_3_8162: f64 = f64::NAN;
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
            R_2_8136 = ((10.0 * m_3985.sy_.get()) + 1.5);;
            y_3992 = 0;;
            'l2: while ((y_3992 as f64) < h_3988) {
                v_3_8142 = ((((y_3992 as f64) + Y_3990) - f_3977.fy_.get()) / R_2_8136);;
                if (v_3_8142 > 0.0) {
                    v_3_8142 = (v_3_8142 * 1.15);;
                }
                m_3985.gy_.r().set(y_3992, m::exp(((-v_3_8142) * v_3_8142)));;
                y_3992 = y_3992 + 1;
            }
        } else {
            F_4005 = 0.0;;
        }
        xa_4003 = m::max((-L_4009), (f_3977.x0_.get() - (X_3989 as f64)));;
        xb_4004 = m::min((w_3987 + M_4010), (f_3977.x1_.get() - (X_3989 as f64)));;
        y_3_8149 = m::max(0.0, (f_3977.y0_.get() - Y_3990));;
        'l3: while (((y_3_8149 < h_3988) && ((y_3_8149 + Y_3990) < f_3977.y1_.get())) && ((y_3_8149 + Y_3990) < bh_3980)) {
            H_4002 = (if hz_4013.clone().some() { (f_3977.haze_.get() * self.f_cl_590_0(((y_3_8149 - (20.0 * m_3985.sy_.get())) / (14.0 * m_3985.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8139 = xa_4003;;
            'l4: while (x_3_8139 < xb_4004) {
                'c4: {
                    e_2_8135 = 0.0;;
                    if ((x_3_8139 < 0.0) || (x_3_8139 >= w_3987)) {
                        E_4008 = m_3985.en_.r().get((if (x_3_8139 < 0.0) { 0 } else { 1 }));;
                        q_4000 = (if (x_3_8139 < 0.0) { (((y_3_8149 * L_4009) - 1.0) - x_3_8139) } else { (((y_3_8149 * M_4010) + x_3_8139) - w_3987) });;
                        if (E_4008.k_.r().getf(q_4000) == 0.0) {
                            break 'c4;
                        }
                        p_3993 = (E_4008.p_.r().getif(q_4000) as f64);;
                        a_3994 = (m_3985.a_.r().getf(p_3993) * E_4008.k_.r().getf(q_4000));;
                        e_2_8135 = E_4008.m_.r().getf((if (x_3_8139 < 0.0) { (-1.0 - x_3_8139) } else { (x_3_8139 - w_3987) }));;
                    } else {
                        p_3993 = ((y_3_8149 * w_3987) + x_3_8139);;
                        a_3994 = m_3985.a_.r().getf(p_3993);;
                        if (Z_4007 > 0.0) {
                            a_3994 = (a_3994 * (1.0 - (Z_4007 * m_3985.F_.r().getf(p_3993))));;
                            if (x_3_8139 < 3.0) {
                                p_3993 = (p_3993 + (3.0 - x_3_8139));;
                            } else {
                                if (x_3_8139 > (w_3987 - 4.0)) {
                                    p_3993 = (p_3993 - ((x_3_8139 - w_3987) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3994 == 0.0) {
                        break 'c4;
                    }
                    j_3998 = ((((y_3_8149 + Y_3990) * bw_3979) + x_3_8139) + (X_3989 as f64));;
                    if (mask_3984.clone().some() && !tr(mask_3984.getf(j_3998))) {
                        break 'c4;
                    }
                    v_4_8143 = (m_3985.t_.r().getf(p_3993) * 7.4);;
                    if (e_2_8135 != 0.0) {
                        v_4_8143 = (v_4_8143 + ((E_4008.v_.r().getf(q_4000) - v_4_8143) * e_2_8135));;
                    }
                    g_3996 = 0.0;;
                    if (F_4005 > 0.0) {
                        g_3996 = (m_3985.gx_.r().getf((x_3_8139 + 50.0)) * m_3985.gy_.r().getf(y_3_8149));;
                        v_4_8143 = (v_4_8143 + ((F_4005 * ((g_3996 * (2.1 + (0.5 * v_4_8143))) + 0.45)) * (if tr(lv_4012) { 0.55 } else { 1.0 })));;
                        g_3996 = (g_3996 * (F_4005 * 0.35));;
                    }
                    if tr(lv_4012) {
                        if (a_3994 < 0.5) {
                            break 'c4;
                        }
                        a_3994 = 1.0;;
                        v_5_8144 = ((((i64f(m::floor(((v_4_8143 / 8.0) * lv_4012))) as f64) + 0.5) / lv_4012) * 7.99);;
                        if ((v_5_8144 > 7.99) && (F_4005 == 0.0)) {
                            v_5_8144 = 7.99;;
                        }
                        k_3999 = (v_5_8144 - ((i32f(v_5_8144) | i32i(0)) as f64));;
                        i_3997 = (i32f(v_5_8144) | i32i(0));;
                    } else {
                        i_3997 = (i32f(v_4_8143) | i32i(0));;
                        v_4_8143 = (v_4_8143 - (i_3997 as f64));;
                        k_3999 = (if (i_3997 > 6) { v_4_8143 } else { (if (v_4_8143 > 0.68) { ((v_4_8143 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8145 = (c_3986.getf(q_4000) + ((c_3986.getf((q_4000 + 3.0)) - c_3986.getf(q_4000)) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_6_8145 = (v_6_8145 + ((hz_4013.get(0) - v_6_8145) * n_4001));;
                    }
                    { let t0 = j_3998; let t1 = buf_3978.getif(t0); let t2 = ((t1 as f64) + ((v_6_8145 - (buf_3978.getif(j_3998) as f64)) * a_3994)); buf_3978.setf(t0, t2);  };
                    v_7_8146 = (c_3986.getf((q_4000 + 1.0)) + ((c_3986.getf((q_4000 + 4.0)) - c_3986.getf((q_4000 + 1.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_7_8146 = (v_7_8146 + ((hz_4013.get(1) - v_7_8146) * n_4001));;
                    }
                    { let t3 = (j_3998 + 1.0); let t4 = buf_3978.getif(t3); let t5 = ((t4 as f64) + ((v_7_8146 - (buf_3978.getif((j_3998 + 1.0)) as f64)) * a_3994)); buf_3978.setf(t3, t5);  };
                    v_8_8147 = (c_3986.getf((q_4000 + 2.0)) + ((c_3986.getf((q_4000 + 5.0)) - c_3986.getf((q_4000 + 2.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_8_8147 = (v_8_8147 + ((hz_4013.get(2) - v_8_8147) * n_4001));;
                    }
                    { let t6 = (j_3998 + 2.0); let t7 = buf_3978.getif(t6); let t8 = ((t7 as f64) + ((v_8_8147 - (buf_3978.getif((j_3998 + 2.0)) as f64)) * a_3994)); buf_3978.setf(t6, t8);  };
                }
                x_3_8139 = x_3_8139 + 1.0;
            }
            y_3_8149 = y_3_8149 + 1.0;
        }
        if ((m_3985.c_.get() == 2.0) && (Y_3990 > f_3977.y0_.get())) {
            y_4_8150 = f_3977.y0_.get();;
            'l5: while (y_4_8150 < Y_3990) {
                x_4_8140 = f_3977.x0_.get();;
                'l6: while (x_4_8140 < f_3977.x1_.get()) {
                    'c6: {
                        p_3_8155 = (x_4_8140 - (X_3989 as f64));;
                        if ((p_3_8155 < (-L_4009)) || (p_3_8155 >= (w_3987 + M_4010))) {
                            break 'c6;
                        }
                        if ((p_3_8155 < 0.0) || (p_3_8155 >= w_3987)) {
                            E_2_8152 = m_3985.en_.r().get((if (p_3_8155 < 0.0) { 0 } else { 1 }));;
                            q_2_8153 = (if (p_3_8155 < 0.0) { (-1.0 - p_3_8155) } else { (p_3_8155 - w_3987) });;
                            if ((E_2_8152.k_.r().getf(q_2_8153) * m_3985.a_.r().get(E_2_8152.p_.r().getif(q_2_8153))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3985.a_.r().getf(p_3_8155) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8158 = (((y_4_8150 * bw_3979) + x_4_8140) * 3.0);;
                        if (mask_3984.clone().some() && !tr(mask_3984.getf((j_3_8158 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8162 = (((Y_3990 * bw_3979) + x_4_8140) * 3.0);;
                        buf_3978.setif(j_3_8158, buf_3978.getif(i_3_8162));;
                        buf_3978.setif((j_3_8158 + 1.0), buf_3978.getif((i_3_8162 + 1.0)));;
                        buf_3978.setif((j_3_8158 + 2.0), buf_3978.getif((i_3_8162 + 2.0)));;
                    }
                    x_4_8140 = x_4_8140 + 1.0;
                }
                y_4_8150 = y_4_8150 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3711.getf(f_3977.bs_.get())) && (f_3977.ub_.get() < 0.3)) && !same(f_3977.bid_.get(), f_3977.nb_.get())) {
            self.f_forge_605(&f_3977, X_3989, bw_3979, bh_3980, &mask_3984);
        }
        if (f_3977.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, hw_3981, &mask_3984);
        }
    }

    fn f_put_894_3(&self, x_6233: i64, y_6234: i64, r_6235: f64, g_6236: f64, b_6237: f64, a_6238: i64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: f64 = f64::NAN;
        let mut g_2_9003: f64 = f64::NAN;
        let mut b_2_9004: f64 = f64::NAN;
        if (((((x_6233 < 0) || (y_6234 < 0)) || (x_6233 >= 128)) || (y_6234 >= 64)) || !(a_6238 > 0)) {
            return;
        }
        i_6239 = (((i32i(y_6234) | i32i(0)) * 128) + (i32i(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1) {
            a_6238 = 1;;
        }
        r_2_9002 = (if (r_6235 > 255.0) { 255.0 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255.0) { 255.0 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255.0) { 255.0 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_2_9002 - (l_g_fb_5.geti(i_6239) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_2_9003 - (l_g_fb_5.geti((i_6239 + 1)) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_2_9004 - (l_g_fb_5.geti((i_6239 + 2)) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_town_910(&self, S_6395: &R<S6>) {
        let l_g_ROA_6036 = self.g_ROA_6036.sl();
        let l_g_ROB_6037 = self.g_ROB_6037.sl();
        let mut x_6396: i64 = 0;
        let mut y_6397: i64 = 0;
        let mut k_6398: f64 = f64::NAN;
        let mut n_6399: f64 = f64::NAN;
        let mut a_6401: Ta<f64> = <Ta<f64>>::u();
        let mut sno_6402: f64 = f64::NAN;
        let mut h_6403: Ta<f64> = <Ta<f64>>::u();
        let mut v_6404: i64 = 0;
        let mut m_6405: f64 = f64::NAN;
        let mut x_2_9093: i64 = 0;
        let mut x_3_9094: i64 = 0;
        let mut x_4_9095: i64 = 0;
        let mut y_3_9097: i64 = 0;
        let mut y_4_9098: i64 = 0;
        let mut y_5_9099: i64 = 0;
        let mut k_3_9102: f64 = f64::NAN;
        let mut k_4_9103: f64 = f64::NAN;
        a_6401 = self.g_A_5980.get();
        sno_6402 = (self.g_w_5981.r().get(9) + (self.g_w_5981.r().get(8) * 0.3));
        h_6403 = S_6395.h_.get();
        x_6396 = 2;;
        'l1: while (x_6396 < 27) {
            y_6397 = l_g_ROA_6036.geti(x_6396);;
            'l2: while (y_6397 < 42) {
                self.f_put_894_3(x_6396, y_6397, a_6401.get(6), a_6401.get(7), a_6401.get(8), 1);
                y_6397 = y_6397 + 1;
            }
            x_6396 = x_6396 + 1;
        }
        y_3_9097 = 21;;
        'l3: while (y_3_9097 < 40) {
            n_6399 = (if (y_3_9097 < 28) { (((y_3_9097 - 20) as f64) * 0.36) } else { 3.0 });;
            x_2_9093 = (-4);;
            'l4: while (x_2_9093 < 4) {
                if (m::abs(((x_2_9093 as f64) + 0.5)) < (n_6399 + 0.3)) {
                    k_6398 = (if (x_2_9093 < 0) { 1.08 } else { 0.86 });;
                    if (((y_3_9097 > 29) && (y_3_9097 < 33)) && (m::abs(((x_2_9093 as f64) + 0.5)) < 1.2)) {
                        k_6398 = 0.62;;
                    }
                    k_6398 = (k_6398 + (self.g_FL_5993.get() * 0.4));;
                    self.f_put_894_3((8 + x_2_9093), y_3_9097, (a_6401.get(6) * k_6398), (a_6401.get(7) * k_6398), (a_6401.get(8) * k_6398), 1);
                }
                x_2_9093 = x_2_9093 + 1;
            }
            y_3_9097 = y_3_9097 + 1;
        }
        x_3_9094 = 2;;
        'l5: while (x_3_9094 < 27) {
            v_6404 = l_g_ROB_6037.geti(x_3_9094);;
            y_4_9098 = v_6404;;
            'l6: while (y_4_9098 < 42) {
                k_3_9102 = (if (y_4_9098 == v_6404) { (1.16 + (self.g_FL_5993.get() * 0.5)) } else { (if (x_3_9094 > 20) { 0.84 } else { 1.0 }) });;
                self.f_put_894_3(x_3_9094, y_4_9098, (a_6401.get(9) * k_3_9102), (a_6401.get(10) * k_3_9102), (a_6401.get(11) * k_3_9102), 1);
                y_4_9098 = y_4_9098 + 1;
            }
            if (sno_6402 > 0.02) {
                m_6405 = ((h_6403.get(0) + (h_6403.get(1) * 0.85)) + (h_6403.get(2) * 0.7));;
                self.f_put_894_2(x_3_9094, v_6404, (250.0 * m_6405), (252.0 * m_6405), (255.0 * m_6405), sno_6402);
                self.f_put_894_2(x_3_9094, (v_6404 + 1), (250.0 * m_6405), (252.0 * m_6405), (255.0 * m_6405), ((sno_6402 * 1.6) - 0.7));
                self.f_put_894_2(x_3_9094, l_g_ROA_6036.geti(x_3_9094), (244.0 * m_6405), (248.0 * m_6405), (255.0 * m_6405), (sno_6402 * 0.7));
            }
            x_3_9094 = x_3_9094 + 1;
        }
        k_4_9103 = m::max((h_6403.get(1) * 0.8), h_6403.get(2));;
        if (k_4_9103 > 0.02) {
            self.f_put_894_0(5, 40, 255, 205, 110, k_4_9103);
            self.f_put_894_0(17, 39, 255, 205, 110, k_4_9103);
            self.f_put_894_0(17, 40, 255, 190, 90, k_4_9103);
            self.f_put_894_0(24, 40, 255, 205, 110, (k_4_9103 * 0.8));
        }
        if (self.g_w_5981.r().get(4) > 0.02) {
            y_5_9099 = 12;;
            'l7: while (y_5_9099 < 42) {
                x_4_9095 = 2;;
                'l8: while (x_4_9095 < 27) {
                    self.f_put_894_2(x_4_9095, y_5_9099, a_6401.get(3), a_6401.get(4), a_6401.get(5), (self.g_w_5981.r().get(4) * self.f_cl_878(((0.5 + (0.25 * self.f_sn_882((((y_5_9099 as f64) * 0.5) + self.f_sn_882((((x_4_9095 as f64) * 0.16) + (S_6395.t_.get() * 0.3))))))) + (((y_5_9099 - 30) as f64) * 0.012)))));
                    x_4_9095 = x_4_9095 + 1;
                }
                y_5_9099 = y_5_9099 + 1;
            }
        }
    }

    fn f_put_894_4(&self, x_6233: i64, y_6234: f64, r_6235: i64, g_6236: i64, b_6237: i64, a_6238: f64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: i64 = 0;
        let mut g_2_9003: i64 = 0;
        let mut b_2_9004: i64 = 0;
        if (((((x_6233 < 0) || (y_6234 < 0.0)) || (x_6233 >= 128)) || (y_6234 >= 64.0)) || !(a_6238 > 0.0)) {
            return;
        }
        i_6239 = (((i32f(y_6234) | i32i(0)) * 128) + (i32i(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1.0) {
            a_6238 = 1.0;;
        }
        r_2_9002 = (if (r_6235 > 255) { 255 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255) { 255 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255) { 255 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((r_2_9002 - l_g_fb_5.geti(i_6239)) as f64) * a_6238)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((g_2_9003 - l_g_fb_5.geti((i_6239 + 1))) as f64) * a_6238)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((b_2_9004 - l_g_fb_5.geti((i_6239 + 2))) as f64) * a_6238)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_put_894_5(&self, x_6233: f64, y_6234: f64, r_6235: i64, g_6236: i64, b_6237: i64, a_6238: i64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: i64 = 0;
        let mut g_2_9003: i64 = 0;
        let mut b_2_9004: i64 = 0;
        if (((((x_6233 < 0.0) || (y_6234 < 0.0)) || (x_6233 >= 128.0)) || (y_6234 >= 64.0)) || !(a_6238 > 0)) {
            return;
        }
        i_6239 = (((i32f(y_6234) | i32i(0)) * 128) + (i32f(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1) {
            a_6238 = 1;;
        }
        r_2_9002 = (if (r_6235 > 255) { 255 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255) { 255 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255) { 255 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = (t1 + ((r_2_9002 - l_g_fb_5.geti(i_6239)) * a_6238)); l_g_fb_5.seti(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = (t4 + ((g_2_9003 - l_g_fb_5.geti((i_6239 + 1))) * a_6238)); l_g_fb_5.seti(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = (t7 + ((b_2_9004 - l_g_fb_5.geti((i_6239 + 2))) * a_6238)); l_g_fb_5.seti(t6, t8);  };
    }

    fn f_falling_912(&self, S_6407: &R<S6>) {
        let l_g_H1_6044 = self.g_H1_6044.sl();
        let mut t_6408: f64 = f64::NAN;
        let mut i_6409: i64 = 0;
        let mut u_6410: f64 = f64::NAN;
        let mut n_6411: i64 = 0;
        let mut ly_6412: f64 = f64::NAN;
        let mut lx_6413: f64 = f64::NAN;
        let mut r_6414: f64 = f64::NAN;
        let mut y_6415: i64 = 0;
        let mut v_6417: i64 = 0;
        let mut c_6418: f64 = f64::NAN;
        let mut k_6419: f64 = f64::NAN;
        let mut c_2_9106: f64 = f64::NAN;
        let mut c_3_9107: f64 = f64::NAN;
        let mut i_2_9108: i64 = 0;
        let mut i_3_9109: i64 = 0;
        let mut ly_3_9113: f64 = f64::NAN;
        let mut ly_4_9114: f64 = f64::NAN;
        let mut lx_3_9117: f64 = f64::NAN;
        let mut lx_4_9118: f64 = f64::NAN;
        t_6408 = S_6407.t_.get();
        c_6418 = (((self.g_w_5981.r().get(5) * 16.0) + (self.g_w_5981.r().get(6) * 44.0)) + (self.g_w_5981.r().get(11) * 34.0));;
        i_6409 = 0;;
        'l1: while (i_6409 < 48) {
            if ((i_6409 as f64) >= c_6418) {
                break 'l1;
            }
            u_6410 = ((t_6408 * (((1.6 + (l_g_H1_6044.get(i_6409) * 0.4)) + (0.6 * self.g_w_5981.r().get(11))) + (0.5 * self.g_w_5981.r().get(6)))) + l_g_H1_6044.get((i_6409 + 50)));;
            n_6411 = i64f(m::floor(u_6410));;
            ly_6412 = (((u_6410 - (n_6411 as f64)) * 58.0) - 12.0);;
            r_6414 = (0.06 + (0.6 * self.g_w_5981.r().get(11)));;
            lx_6413 = (((l_g_H1_6044.get((i32i(((i_6409 * 7) + (n_6411 * 13))) & i32i(511))) * (26.0 + (44.0 * r_6414))) + 2.0) - ((ly_6412 + 10.0) * r_6414));;
            k_6419 = (0.32 + (0.26 * l_g_H1_6044.get((i_6409 + 9))));;
            y_6415 = 0;;
            'l2: while (y_6415 < 8) {
                v_6417 = i64f(m::floor((lx_6413 - ((y_6415 as f64) * r_6414))));;
                if (((v_6417 >= 2) && (v_6417 < 27)) && ((ly_6412 + (y_6415 as f64)) < 42.0)) {
                    self.f_put_894_4(v_6417, (ly_6412 + (y_6415 as f64)), 216, 232, 255, k_6419);
                }
                y_6415 = y_6415 + 1;
            }
            i_6409 = i_6409 + 1;
        }
        c_2_9106 = ((self.g_w_5981.r().get(9) * 22.0) + (self.g_w_5981.r().get(8) * 16.0));;
        i_2_9108 = 0;;
        'l3: while (i_2_9108 < 24) {
            if ((i_2_9108 as f64) >= c_2_9106) {
                break 'l3;
            }
            ly_3_9113 = ((((t_6408 * ((4.0 + (3.0 * l_g_H1_6044.get(i_2_9108))) + (13.0 * self.g_w_5981.r().get(8)))) + (l_g_H1_6044.get((i_2_9108 + 30)) * 46.0)) % 46.0) - 2.0);;
            lx_3_9117 = (2.0 + ((((l_g_H1_6044.get((i_2_9108 + 60)) * 25.0) + (2.5 * self.f_sn_882(((t_6408 * 0.8) + (i_2_9108 as f64))))) + 25.0) % 25.0));;
            if (ly_3_9113 < 42.0) {
                self.f_put_894_1(lx_3_9117, ly_3_9113, 255, 255, 255, 0.95);
                if (self.g_w_5981.r().get(8) > 0.5) {
                    self.f_put_894_1(lx_3_9117, (ly_3_9113 - 1.0), 224, 236, 244, 0.5);
                }
            }
            i_2_9108 = i_2_9108 + 1;
        }
        c_3_9107 = (self.g_w_5981.r().get(7) * 22.0);;
        i_3_9109 = 0;;
        'l4: while (i_3_9109 < 22) {
            if ((i_3_9109 as f64) >= c_3_9107) {
                break 'l4;
            }
            ly_4_9114 = ((((t_6408 * (52.0 + (20.0 * l_g_H1_6044.get(i_3_9109)))) + (l_g_H1_6044.get((i_3_9109 + 30)) * 60.0)) % 60.0) - 6.0);;
            lx_4_9118 = (2.0 + (l_g_H1_6044.get((i32i(((i_3_9109 + 60) + (i64f(m::floor((((t_6408 * (52.0 + (20.0 * l_g_H1_6044.get(i_3_9109)))) + (l_g_H1_6044.get((i_3_9109 + 30)) * 60.0)) / 60.0))) * 5))) & i32i(511))) * 24.0));;
            if (ly_4_9114 < 42.0) {
                self.f_put_894_5(lx_4_9118, ly_4_9114, 255, 255, 255, 1);
                self.f_put_894_1(lx_4_9118, (ly_4_9114 - 1.0), 240, 248, 255, 0.6);
            }
            i_3_9109 = i_3_9109 + 1;
        }
    }

    fn f_put_894_6(&self, x_6233: i64, y_6234: f64, r_6235: f64, g_6236: f64, b_6237: f64, a_6238: f64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: f64 = f64::NAN;
        let mut g_2_9003: f64 = f64::NAN;
        let mut b_2_9004: f64 = f64::NAN;
        if (((((x_6233 < 0) || (y_6234 < 0.0)) || (x_6233 >= 128)) || (y_6234 >= 64.0)) || !(a_6238 > 0.0)) {
            return;
        }
        i_6239 = (((i32f(y_6234) | i32i(0)) * 128) + (i32i(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1.0) {
            a_6238 = 1.0;;
        }
        r_2_9002 = (if (r_6235 > 255.0) { 255.0 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255.0) { 255.0 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255.0) { 255.0 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_2_9002 - (l_g_fb_5.geti(i_6239) as f64)) * a_6238)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_2_9003 - (l_g_fb_5.geti((i_6239 + 1)) as f64)) * a_6238)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_2_9004 - (l_g_fb_5.geti((i_6239 + 2)) as f64)) * a_6238)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_onGlass_913(&self, S_6420: &R<S6>, e_6421: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_ROWB_6046 = self.g_ROWB_6046.sl();
        let l_g_H1_6044 = self.g_H1_6044.sl();
        let mut i_6422: i64 = 0;
        let mut y_6423: i64 = 0;
        let mut x_6424: i64 = 0;
        let mut u_6425: f64 = f64::NAN;
        let mut lx_6426: i64 = 0;
        let mut ly_6427: f64 = f64::NAN;
        let mut k_6428: f64 = f64::NAN;
        let mut t_6429: f64 = f64::NAN;
        let mut s_6430: i64 = 0;
        let mut q_6431: i64 = 0;
        let mut m_6432: f64 = f64::NAN;
        let mut y_3_9123: i64 = 0;
        let mut y_4_9124: i64 = 0;
        let mut y_5_9125: i64 = 0;
        let mut y_6_9126: i64 = 0;
        let mut q_3_9129: f64 = f64::NAN;
        let mut x_2_9130: i64 = 0;
        let mut x_4_9132: i64 = 0;
        let mut x_5_9133: i64 = 0;
        let mut x_6_9134: i64 = 0;
        let mut i_2_9135: i64 = 0;
        let mut i_4_9137: i64 = 0;
        let mut i_5_9138: i64 = 0;
        let mut i_6_9139: i64 = 0;
        let mut i_7_9140: i64 = 0;
        let mut u_3_9142: f64 = f64::NAN;
        let mut ly_3_9145: f64 = f64::NAN;
        k_6428 = ((self.g_w_5981.r().get(5) + self.g_w_5981.r().get(6)) + (self.g_w_5981.r().get(11) * 0.5));
        t_6429 = S_6420.t_.get();
        m_6432 = (if (self.g_NI_5994.get() > 0.5) { 0.8 } else { 1.0 });
        if (self.g_w_5981.r().get(6) > 0.3) {
            y_6423 = 0;;
            'l1: while (y_6423 < 42) {
                'c1: {
                    s_6430 = i64f(m::floor((((1.5 * self.f_sn_882((((y_6423 as f64) * 0.55) - (t_6429 * 5.0)))) * self.g_w_5981.r().get(6)) + 0.5)));;
                    if !(s_6430 != 0) {
                        break 'c1;
                    }
                    q_6431 = (((y_6423 * 128) + 2) * 3);;
                    x_6424 = 0;;
                    'l2: while (x_6424 < 75) {
                        l_g_ROWB_6046.seti(x_6424, l_g_fb_5.geti((q_6431 + x_6424)));;
                        x_6424 = x_6424 + 1;
                    }
                    x_2_9130 = 0;;
                    'l3: while (x_2_9130 < 25) {
                        i_6422 = (x_2_9130 + s_6430);;
                        i_2_9135 = (if (i_6422 < 0) { 0 } else { (if (i_6422 > 24) { 24 } else { i_6422 }) });;
                        l_g_fb_5.seti((q_6431 + (x_2_9130 * 3)), l_g_ROWB_6046.geti((i_2_9135 * 3)));;
                        l_g_fb_5.seti(((q_6431 + (x_2_9130 * 3)) + 1), l_g_ROWB_6046.geti(((i_2_9135 * 3) + 1)));;
                        l_g_fb_5.seti(((q_6431 + (x_2_9130 * 3)) + 2), l_g_ROWB_6046.geti(((i_2_9135 * 3) + 2)));;
                        x_2_9130 = x_2_9130 + 1;
                    }
                }
                y_6423 = y_6423 + 1;
            }
        }
        if (self.g_w_5981.r().get(6) > 0.3) {
            i_4_9137 = 0;;
            'l4: while (i_4_9137 < 5) {
                y_3_9123 = 0;;
                'l5: while (y_3_9123 < 42) {
                    x_4_9132 = ((5 + (i_4_9137 * 5)) + i64f(m::floor((self.f_sn_882(((((y_3_9123 as f64) * 0.2) + ((i_4_9137 * 2) as f64)) - (t_6429 * 0.5))) + 0.5))));;
                    if ((x_4_9132 >= (e_6421 + 2)) && (x_4_9132 < 27)) {
                        self.f_put_894_0(x_4_9132, y_3_9123, 226, 244, 250, ((0.14 + (0.22 * self.f_sm_879(((self.f_sn_882(((((y_3_9123 as f64) * 0.5) - (t_6429 * 9.0)) + (i_4_9137 as f64))) * 0.8) + 0.3)))) * self.f_cl_878(((self.g_w_5981.r().get(6) * 1.5) - 0.4))));
                    }
                    y_3_9123 = y_3_9123 + 1;
                }
                i_4_9137 = i_4_9137 + 1;
            }
        }
        if (k_6428 > 0.02) {
            i_5_9138 = 0;;
            'l6: while (i_5_9138 < 5) {
                'c6: {
                    if ((i_5_9138 as f64) >= (k_6428 * 5.2)) {
                        break 'l6;
                    }
                    u_6425 = (((t_6429 * (0.05 + (0.05 * l_g_H1_6044.get((i_5_9138 + 7))))) + l_g_H1_6044.get((i_5_9138 + 90))) % 1.0);;
                    lx_6426 = (4 + (i_5_9138 * 5));;
                    ly_6427 = (u_6425 * 44.0);;
                    if (lx_6426 < (e_6421 + 2)) {
                        break 'c6;
                    }
                    y_4_9124 = 0;;
                    'l7: while (y_4_9124 < 7) {
                        if (((ly_6427 - (y_4_9124 as f64)) >= 0.0) && ((ly_6427 - (y_4_9124 as f64)) < 42.0)) {
                            self.f_put_894_4(lx_6426, (ly_6427 - (y_4_9124 as f64)), 240, 248, 255, (if (y_4_9124 != 0) { 0.3 } else { 0.85 }));
                        }
                        y_4_9124 = y_4_9124 + 1;
                    }
                }
                i_5_9138 = i_5_9138 + 1;
            }
        }
        if (self.g_w_5981.r().get(8) > 0.02) {
            i_6_9139 = 0;;
            'l8: while (i_6_9139 < 6) {
                if ((i_6_9139 as f64) >= (self.g_w_5981.r().get(8) * 6.2)) {
                    break 'l8;
                }
                u_3_9142 = (((t_6429 * (0.035 + (0.02 * l_g_H1_6044.get((i_6_9139 + 7))))) + l_g_H1_6044.get((i_6_9139 + 90))) % 1.0);;
                ly_3_9145 = (u_3_9142 * 46.0);;
                x_5_9133 = 0;;
                'l9: while (x_5_9133 < (4 + (i32i(i_6_9139) & i32i(1)))) {
                    y_5_9125 = 0;;
                    'l10: while (y_5_9125 < (3 - (if ((x_5_9133 == 0) || (x_5_9133 > 2)) { 1 } else { 0 }))) {
                        if (((ly_3_9145 - (y_5_9125 as f64)) >= 0.0) && ((ly_3_9145 - (y_5_9125 as f64)) < 42.0)) {
                            self.f_put_894_6(((3 + (i_6_9139 * 4)) + x_5_9133), (ly_3_9145 - (y_5_9125 as f64)), (236.0 * m_6432), (244.0 * m_6432), (248.0 * m_6432), 0.9);
                        }
                        y_5_9125 = y_5_9125 + 1;
                    }
                    x_5_9133 = x_5_9133 + 1;
                }
                if (ly_3_9145 > 5.0) {
                    self.f_put_894_4((4 + (i_6_9139 * 4)), (ly_3_9145 - 5.0), 226, 238, 246, 0.4);
                }
                i_6_9139 = i_6_9139 + 1;
            }
            x_6_9134 = 2;;
            'l11: while (x_6_9134 < 27) {
                y_6_9126 = 0;;
                'l12: while ((y_6_9126 as f64) < (self.g_w_5981.r().get(8) * ((2.4 + (1.3 * self.f_sn_882(((x_6_9134 as f64) * 0.5)))) + self.f_sn_882(((x_6_9134 as f64) * 1.3))))) {
                    self.f_put_894_3(x_6_9134, ((42 - 1) - y_6_9126), (226.0 * m_6432), (236.0 * m_6432), (242.0 * m_6432), 1);
                    y_6_9126 = y_6_9126 + 1;
                }
                x_6_9134 = x_6_9134 + 1;
            }
        }
        if (S_6420.ice_.get() > 0.05) {
            i_7_9140 = 0;;
            'l13: while (i_7_9140 < self.g_FNW_6048.len()) {
                if (self.g_FNW_6048.get((i_7_9140 + 1)) < S_6420.ice_.get()) {
                    q_3_9129 = self.g_FNW_6048.get(i_7_9140);;
                    self.f_put_894_1((q_3_9129 % 128.0), (q_3_9129 / 128.0), 240, 250, 255, 0.9);
                }
                i_7_9140 = (i_7_9140 + 2);;
            }
        }
    }

    fn f_room_919(&self, S_6462: &R<S6>) {
        let l_g_MGLOW_6004 = self.g_MGLOW_6004.sl();
        let mut x_6463: i64 = 0;
        let mut y_6464: i64 = 0;
        let mut k_6465: f64 = f64::NAN;
        let mut v_6466: f64 = f64::NAN;
        let mut q_6467: i64 = 0;
        let mut a_6468: Ta<f64> = <Ta<f64>>::u();
        let mut p_6469: i64 = 0;
        let mut gl_6470: f64 = f64::NAN;
        let mut g0_6471: f64 = f64::NAN;
        let mut wl_6473: f64 = f64::NAN;
        let mut y_2_9158: i64 = 0;
        let mut x_3_9160: i64 = 0;
        let mut v_3_9163: f64 = f64::NAN;
        let mut k_2_9165: f64 = f64::NAN;
        a_6468 = self.g_A_5980.get();
        gl_6470 = (self.g_LMP_5990.get() * 0.55);
        g0_6471 = (1.0 - ((self.g_LMP_5990.get() * 0.06) * self.g_NI_5994.get()));
        wl_6473 = (((((1.0 - self.g_NI_5994.get()) * 0.3) * self.g_KEY_5988.get()) * (if (self.g_SEE_5987.get() > 0.5) { 1.0 } else { 0.25 })) * (1.0 - ((self.g_w_5981.r().get(1) * 0.5) * (1.0 + self.f_sn_882(S_6462.cs_.get())))));
        y_6464 = 0;;
        'l1: while (y_6464 < 64) {
            x_6463 = 0;;
            'l2: while ((x_6463 < 38) || ((y_6464 > 59) && (x_6463 < 128))) {
                'c2: {
                    if (((x_6463 < 27) && (y_6464 < 42)) && (x_6463 > 1)) {
                        break 'c2;
                    }
                    p_6469 = ((y_6464 * 128) + x_6463);;
                    v_6466 = ((g0_6471 + (gl_6470 * l_g_MGLOW_6004.get(p_6469))) + (self.g_FL_5993.get() * 0.22));;
                    q_6467 = (p_6469 * 3);;
                    if (y_6464 < 49) {
                        k_6465 = ((if (x_6463 > 34) { 0.86 } else { 1.0 }) * v_6466);;
                        self.f_put_894_3(x_6463, y_6464, (a_6468.get(12) * k_6465), (a_6468.get(13) * k_6465), (a_6468.get(14) * ((k_6465 * 0.5) + (0.5 * (if (x_6463 > 34) { 0.86 } else { 1.0 })))), 1);
                    } else {
                        k_2_9165 = (if (y_6464 == 49) { 1.05 } else { (if (y_6464 > 61) { 0.72 } else { (if (y_6464 == 61) { 1.1 } else { (if (((y_6464 - 49) == 5) && (((x_6463 + 9) % 47) < 30)) { 0.93 } else { 1.0 }) }) }) });;
                        self.f_put_894_3(x_6463, y_6464, ((a_6468.get(15) * k_2_9165) * v_6466), ((a_6468.get(16) * k_2_9165) * v_6466), ((a_6468.get(17) * k_2_9165) * (0.5 + (v_6466 * 0.5))), 1);
                    }
                }
                x_6463 = x_6463 + 1;
            }
            y_6464 = y_6464 + 1;
        }
        if (wl_6473 > 0.01) {
            y_2_9158 = 50;;
            'l3: while (y_2_9158 < 61) {
                x_3_9160 = 0;;
                'l4: while (x_3_9160 < 36) {
                    v_3_9163 = ((x_3_9160 as f64) - (((y_2_9158 - 50) as f64) * 0.9));;
                    if (((v_3_9163 > 2.0) && (v_3_9163 < 24.0)) && (m::abs((v_3_9163 - 13.0)) > 1.0)) {
                        self.f_put_894_2(x_3_9160, y_2_9158, a_6468.get(24), a_6468.get(25), a_6468.get(26), wl_6473);
                    }
                    x_3_9160 = x_3_9160 + 1;
                }
                y_2_9158 = y_2_9158 + 1;
            }
        }
    }

    fn f_put_894_7(&self, x_6233: i64, y_6234: i64, r_6235: i64, g_6236: i64, b_6237: i64, a_6238: i64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: i64 = 0;
        let mut g_2_9003: i64 = 0;
        let mut b_2_9004: i64 = 0;
        if (((((x_6233 < 0) || (y_6234 < 0)) || (x_6233 >= 128)) || (y_6234 >= 64)) || !(a_6238 > 0)) {
            return;
        }
        i_6239 = (((i32i(y_6234) | i32i(0)) * 128) + (i32i(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1) {
            a_6238 = 1;;
        }
        r_2_9002 = (if (r_6235 > 255) { 255 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255) { 255 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255) { 255 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = (t1 + ((r_2_9002 - l_g_fb_5.geti(i_6239)) * a_6238)); l_g_fb_5.seti(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = (t4 + ((g_2_9003 - l_g_fb_5.geti((i_6239 + 1))) * a_6238)); l_g_fb_5.seti(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = (t7 + ((b_2_9004 - l_g_fb_5.geti((i_6239 + 2))) * a_6238)); l_g_fb_5.seti(t6, t8);  };
    }

    fn f_frame_918(&self, S_6451: &R<S6>, e_6452: i64) {
        let mut x_6453: i64 = 0;
        let mut y_6454: i64 = 0;
        let mut i_6455: i64 = 0;
        let mut k_6456: f64 = f64::NAN;
        let mut f_6457: f64 = f64::NAN;
        let mut r_6458: f64 = f64::NAN;
        let mut g_6459: f64 = f64::NAN;
        let mut b_6460: f64 = f64::NAN;
        let mut m_6461: f64 = f64::NAN;
        let mut y_2_9150: i64 = 0;
        let mut y_3_9151: i64 = 0;
        let mut x_3_9153: i64 = 0;
        let mut x_4_9154: i64 = 0;
        let mut k_3_9156: f64 = f64::NAN;
        f_6457 = (if (self.g_NI_5994.get() > 0.5) { 0.9 } else { 1.0 });
        r_6458 = (self.f_mixn_880(self.g_A_5980.r().get(12), 255.0, 0.45) * f_6457);
        g_6459 = (self.f_mixn_880(self.g_A_5980.r().get(13), 250.0, 0.45) * f_6457);
        b_6460 = (self.f_mixn_880(self.g_A_5980.r().get(14), 244.0, 0.45) * f_6457);
        y_6454 = 0;;
        'l1: while (y_6454 <= (42 + 4)) {
            x_6453 = 0;;
            'l2: while (x_6453 < 31) {
                'c2: {
                    if (((y_6454 < 42) && (x_6453 >= 2)) && (x_6453 < 27)) {
                        break 'c2;
                    }
                    if (y_6454 >= 42) {
                        k_6456 = (if (y_6454 == 42) { 1.06 } else { (if (y_6454 == (42 + 1)) { 1.0 } else { (if (y_6454 == (42 + 2)) { 0.86 } else { 0.6 }) }) });;
                        if ((y_6454 > (42 + 2)) && (x_6453 > 29)) {
                            break 'c2;
                        }
                    } else {
                        if (x_6453 > 28) {
                            break 'c2;
                        }
                        k_6456 = (if (x_6453 == 27) { 0.84 } else { 1.0 });;
                    }
                    k_6456 = (k_6456 + (self.g_FL_5993.get() * 0.2));;
                    self.f_put_894_2(x_6453, y_6454, (r_6458 * k_6456), (g_6459 * k_6456), (b_6460 * k_6456), (if (y_6454 == (42 + 4)) { 0.4 } else { 1.0 }));
                }
                x_6453 = x_6453 + 1;
            }
            y_6454 = y_6454 + 1;
        }
        y_2_9150 = 0;;
        'l3: while (y_2_9150 < 42) {
            i_6455 = 0;;
            'l4: while (i_6455 < 2) {
                k_3_9156 = (0.95 - ((i_6455 as f64) * 0.16));;
                self.f_put_894_3((e_6452 + i_6455), y_2_9150, (r_6458 * k_3_9156), (g_6459 * k_3_9156), (b_6460 * (k_3_9156 + ((i_6455 as f64) * 0.04))), 1);
                i_6455 = i_6455 + 1;
            }
            y_2_9150 = y_2_9150 + 1;
        }
        x_3_9153 = (e_6452 + 2);;
        'l5: while (x_3_9153 < 27) {
            self.f_put_894_3(x_3_9153, 21, (r_6458 * 0.95), (g_6459 * 0.95), (b_6460 * 0.95), 1);
            self.f_put_894_3(x_3_9153, 22, (r_6458 * 0.72), (g_6459 * 0.72), (b_6460 * 0.78), 1);
            if (self.g_w_5981.r().get(8) < 0.5) {
                self.f_put_894_3(x_3_9153, (42 - 1), (r_6458 * 0.9), (g_6459 * 0.9), (b_6460 * 0.9), (if (self.g_w_5981.r().get(9) > 0.5) { 0 } else { 1 }));
            }
            if (S_6451.op_.get() > 0.05) {
                y_3_9151 = 0;;
                'l6: while (y_3_9151 < (42 - 1)) {
                    if ((y_3_9151 != 21) && (y_3_9151 != 22)) {
                        self.f_put_894_0(x_3_9153, y_3_9151, 235, 250, 255, ((0.3 * m::min(1.0, (S_6451.op_.get() * 2.0))) * (1.0 - (0.5 * self.g_NI_5994.get()))));
                    }
                    y_3_9151 = y_3_9151 + 1;
                }
            }
            x_3_9153 = x_3_9153 + 1;
        }
        self.f_put_894_7((e_6452 + 1), 30, 255, 214, 110, 1);
        self.f_put_894_7((e_6452 + 1), 31, 200, 140, 60, 1);
        self.f_put_894_7((e_6452 + 1), 32, 255, 214, 110, 1);
        m_6461 = (if (self.g_NI_5994.get() > 0.5) { 0.78 } else { 1.0 });;
        if (self.g_w_5981.r().get(9) > 0.02) {
            x_4_9154 = 1;;
            'l7: while (x_4_9154 < 28) {
                if (((x_4_9154 % 9) as f64) < (self.g_w_5981.r().get(9) * 9.0)) {
                    self.f_put_894_3(x_4_9154, (42 - (if ((x_4_9154 % 9) < 6) { 1 } else { 0 })), (248.0 * m_6461), (252.0 * m_6461), (255.0 * m_6461), 1);
                }
                x_4_9154 = x_4_9154 + 1;
            }
        }
    }

    fn f_stamp_928(&self, g_6538: &R<S18>) {
        let l_g_MASK_5999 = self.g_MASK_5999.sl();
        let mut i_6539: i64 = 0;
        let mut n_6540: f64 = f64::NAN;
        let mut x_6541: i64 = 0;
        let mut y_6542: i64 = 0;
        let mut p_6543: i64 = 0;
        n_6540 = g_6538.k_.get();
        i_6539 = 0;;
        'l1: while ((i_6539 as f64) < n_6540) {
            'c1: {
                x_6541 = g_6538.px_.r().geti(i_6539);;
                y_6542 = g_6538.py_.r().geti(i_6539);;
                if ((((x_6541 < 38) || (x_6541 > 125)) || (y_6542 < 2)) || (y_6542 > 59)) {
                    break 'c1;
                }
                p_6543 = ((y_6542 * 128) + x_6541);;
                if (g_6538.c_.r().get(i_6539) > l_g_MASK_5999.get(p_6543)) {
                    l_g_MASK_5999.set(p_6543, g_6538.c_.r().get(i_6539));;
                }
            }
            i_6539 = i_6539 + 1;
        }
    }

    fn f_mask_929(&self) {
        let l_g_MASK_5999 = self.g_MASK_5999.sl();
        let _ = self.g_MASK_5999.fill(0.0, f64::NAN, f64::NAN);
        self.f_stamp_928(&self.g_g1_5977);
        self.f_stamp_928(&self.g_g2_5978);
        l_g_MASK_5999.seti(0, 0);;
    }

    fn f_plate_924(&self) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_MASK_5999 = self.g_MASK_5999.sl();
        let l_g_SFA_6014 = self.g_SFA_6014.sl();
        let l_g_LF_6000 = self.g_LF_6000.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6504: i64 = 0;
        let mut y_6505: i64 = 0;
        let mut p_6506: i64 = 0;
        let mut i_6507: i64 = 0;
        let mut q_6508: i64 = 0;
        let mut s_6509: f64 = f64::NAN;
        let mut v_6510: f64 = f64::NAN;
        let mut b_6511: f64 = f64::NAN;
        let mut j_6512: f64 = f64::NAN;
        let mut st_6513: Ta<i16> = <Ta<i16>>::u();
        let mut ds_6514: f64 = f64::NAN;
        let mut pr_6515: f64 = f64::NAN;
        let mut pg_6516: f64 = f64::NAN;
        let mut pb_6517: f64 = f64::NAN;
        let mut hr_6518: f64 = f64::NAN;
        let mut hg_6519: f64 = f64::NAN;
        let mut hb_6520: f64 = f64::NAN;
        let mut fl_6521: f64 = f64::NAN;
        let mut r1_6522: f64 = f64::NAN;
        let mut g1c_6523: f64 = f64::NAN;
        let mut b1_6524: f64 = f64::NAN;
        let mut v_3_9190: f64 = f64::NAN;
        let mut v_4_9191: f64 = f64::NAN;
        st_6513 = self.g_SAMP_6013.clone();
        ds_6514 = ((0.42 + (0.1 * self.g_D1_5998.get())) + (self.g_FL_5993.get() * 0.4));
        pr_6515 = self.g_A_5980.r().get(18);
        pg_6516 = self.g_A_5980.r().get(19);
        pb_6517 = self.g_A_5980.r().get(20);
        hr_6518 = (self.g_A_5980.r().get(24) * 0.8);
        hg_6519 = (self.g_A_5980.r().get(25) * 0.75);
        hb_6520 = (self.g_A_5980.r().get(26) * 0.7);
        fl_6521 = (self.g_FL_5993.get() * 34.0);
        y_6505 = 2;;
        'l1: while (y_6505 <= 59) {
            x_6504 = 38;;
            'l2: while (x_6504 <= 125) {
                'c2: {
                    p_6506 = ((y_6505 * 128) + x_6504);;
                    if (l_g_STM_6069.geti(p_6506) != 0) {
                        break 'c2;
                    }
                    q_6508 = (p_6506 * 7);;
                    s_6509 = 0.0;;
                    i_6507 = 0;;
                    'l3: while (i_6507 < 7) {
                        v_6510 = l_g_MASK_5999.get(st_6513.geti((q_6508 + i_6507)));;
                        if (v_6510 > 0.0) {
                            v_6510 = (v_6510 * l_g_SFA_6014.get(i_6507));;
                            if (v_6510 > s_6509) {
                                s_6509 = v_6510;;
                            }
                        }
                        i_6507 = i_6507 + 1;
                    }
                    b_6511 = l_g_LF_6000.get(p_6506);;
                    v_3_9190 = ((1.0 + (b_6511 * 1.7)) * (1.0 - (s_6509 * ds_6514)));;
                    if ((x_6504 < (38 + 1)) || (y_6505 < (2 + 1))) {
                        v_3_9190 = (v_3_9190 * 0.7);;
                    }
                    j_6512 = (if (b_6511 > 0.0) { ((b_6511 * 1.3) * (1.0 - s_6509)) } else { 0.0 });;
                    r1_6522 = ((pr_6515 * v_3_9190) + ((hr_6518 - pr_6515) * j_6512));;
                    g1c_6523 = ((pg_6516 * v_3_9190) + ((hg_6519 - pg_6516) * j_6512));;
                    b1_6524 = ((pb_6517 * v_3_9190) + (((hb_6520 - pb_6517) * j_6512) * 0.7));;
                    if (fl_6521 > 0.3) {
                        v_4_9191 = (fl_6521 * (1.0 - s_6509));;
                        r1_6522 = (r1_6522 + v_4_9191);;
                        g1c_6523 = (g1c_6523 + (v_4_9191 * 1.1));;
                        b1_6524 = (b1_6524 + (v_4_9191 * 1.4));;
                    }
                    p_6506 = (p_6506 * 3);;
                    l_g_fb_5.set(p_6506, (if (r1_6522 < 0.0) { 0.0 } else { (if (r1_6522 > 255.0) { 255.0 } else { r1_6522 }) }));;
                    l_g_fb_5.set((p_6506 + 1), (if (g1c_6523 < 0.0) { 0.0 } else { (if (g1c_6523 > 255.0) { 255.0 } else { g1c_6523 }) }));;
                    l_g_fb_5.set((p_6506 + 2), (if (b1_6524 < 0.0) { 0.0 } else { (if (b1_6524 > 255.0) { 255.0 } else { b1_6524 }) }));;
                }
                x_6504 = x_6504 + 1;
            }
            y_6505 = y_6505 + 1;
        }
    }

    fn f_lit_895(&self, x_6240: i64, y_6241: i64) -> f64 {
        let l_g_LF_6000 = self.g_LF_6000.sl();
        return (if ((((x_6240 < 36) || (x_6240 >= 128)) || (y_6241 < 0)) || (y_6241 >= 62)) { 0.0 } else { l_g_LF_6000.get((((i32i(y_6241) | i32i(0)) * 128) + (i32i(x_6240) | i32i(0)))) });
    }

    fn f_metal_893(&self, m_6230: i64, v_6231: f64) {
        let l_g_LUTS_5960 = self.g_LUTS_5960.sl();
        let mut i_6232: i64 = 0;
        let mut i_2_9001: i64 = 0;
        i_6232 = (if (v_6231 <= 0.0) { 0 } else { (if (v_6231 >= 1.0) { 64 } else { (i32f(((v_6231 * 64.0) + 0.5)) | i32i(0)) }) });
        i_2_9001 = (((m_6230 * 65) + i_6232) * 3);;
        self.g_CO_6001.set(0, l_g_LUTS_5960.get(i_2_9001));;
        self.g_CO_6001.set(1, l_g_LUTS_5960.get((i_2_9001 + 1)));;
        self.g_CO_6001.set(2, l_g_LUTS_5960.get((i_2_9001 + 2)));;
    }

    fn f_bar_901(&self, x0_6309: f64, y0_6310: f64, x1_6311: f64, y1_6312: f64, w0_6313: f64, w1_6314: f64, m_6315: i64, v_6316: f64, a_6317: f64) {
        let mut dx_6318: f64 = f64::NAN;
        let mut dy_6319: f64 = f64::NAN;
        let mut L2_6320: f64 = f64::NAN;
        let mut i_6321: i64 = 0;
        let mut j_6322: i64 = 0;
        let mut u_6323: f64 = f64::NAN;
        let mut wd_6324: f64 = f64::NAN;
        let mut px_6325: f64 = f64::NAN;
        let mut py_6326: f64 = f64::NAN;
        let mut d_6327: f64 = f64::NAN;
        let mut c_6328: f64 = f64::NAN;
        let mut W2_6329: f64 = f64::NAN;
        let mut xa_6330: f64 = f64::NAN;
        let mut xb_6331: f64 = f64::NAN;
        let mut s0_6332: f64 = f64::NAN;
        dx_6318 = (x1_6311 - x0_6309);
        dy_6319 = (y1_6312 - y0_6310);
        L2_6320 = ((dx_6318 * dx_6318) + (dy_6319 * dy_6319));
        W2_6329 = ((m::max(w0_6313, w1_6314) / 2.0) + 1.0);
        j_6322 = i64f(m::floor((m::min(y0_6310, y1_6312) - W2_6329)));;
        'l1: while ((j_6322 as f64) <= (m::max(y0_6310, y1_6312) + W2_6329)) {
            xa_6330 = (m::min(x0_6309, x1_6311) - W2_6329);;
            xb_6331 = (m::max(x0_6309, x1_6311) + W2_6329);;
            if (m::abs(dy_6319) > 12.0) {
                s0_6332 = (x0_6309 + ((dx_6318 * (((j_6322 as f64) + 0.5) - y0_6310)) / dy_6319));;
                xa_6330 = m::max(xa_6330, ((s0_6332 - W2_6329) - 2.0));;
                xb_6331 = m::min(xb_6331, ((s0_6332 + W2_6329) + 2.0));;
            }
            i_6321 = i64f(m::floor(xa_6330));;
            'l2: while ((i_6321 as f64) <= xb_6331) {
                'c2: {
                    px_6325 = (((i_6321 as f64) + 0.5) - x0_6309);;
                    py_6326 = (((j_6322 as f64) + 0.5) - y0_6310);;
                    u_6323 = self.f_cl_878((((px_6325 * dx_6318) + (py_6326 * dy_6319)) / L2_6320));;
                    px_6325 = (px_6325 - (dx_6318 * u_6323));;
                    py_6326 = (py_6326 - (dy_6319 * u_6323));;
                    wd_6324 = ((w0_6313 + ((w1_6314 - w0_6313) * u_6323)) / 2.0);;
                    d_6327 = m::sqrt(((px_6325 * px_6325) + (py_6326 * py_6326)));;
                    c_6328 = ((wd_6324 - d_6327) + 0.5);;
                    if (c_6328 <= 0.0) {
                        break 'c2;
                    }
                    if (m_6315 >= 0) {
                        self.f_metal_893(m_6315, ((v_6316 - (((px_6325 + py_6326) / (wd_6324 + 0.5)) * 0.16)) + self.f_lit_895(i_6321, j_6322)));
                        self.f_put_894_2(i_6321, j_6322, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), c_6328);
                    } else {
                        self.f_put_894_2(i_6321, j_6322, (self.g_A_5980.r().get(21) * 0.1), (self.g_A_5980.r().get(22) * 0.13), (self.g_A_5980.r().get(23) * 0.26), (m::min(1.0, c_6328) * a_6317));
                    }
                }
                i_6321 = i_6321 + 1;
            }
            j_6322 = j_6322 + 1;
        }
    }

    fn f_disc_900_0(&self, x_6293: i64, y_6294: i64, r_6295: f64, m_6296: i64, v_6297: f64, rim_6298: f64) {
        let mut i_6299: i64 = 0;
        let mut j_6300: i64 = 0;
        let mut dx_6301: f64 = f64::NAN;
        let mut dy_6302: f64 = f64::NAN;
        let mut c_6303: f64 = f64::NAN;
        let mut d_6304: f64 = f64::NAN;
        let mut k_6305: f64 = f64::NAN;
        let mut l_6306: f64 = f64::NAN;
        let mut lx_6307: f64 = f64::NAN;
        let mut ly_6308: f64 = f64::NAN;
        l_6306 = (m::sqrt((((self.g_LX_5985.get() - (x_6293 as f64)) * (self.g_LX_5985.get() - (x_6293 as f64))) + ((self.g_LY_5986.get() - (y_6294 as f64)) * (self.g_LY_5986.get() - (y_6294 as f64))))) + 0.01);
        lx_6307 = ((self.g_LX_5985.get() - (x_6293 as f64)) / l_6306);
        ly_6308 = ((self.g_LY_5986.get() - (y_6294 as f64)) / l_6306);
        j_6300 = i64f(m::floor((((y_6294 as f64) - r_6295) - 1.0)));;
        'l1: while ((j_6300 as f64) <= (((y_6294 as f64) + r_6295) + 1.0)) {
            i_6299 = i64f(m::floor((((x_6293 as f64) - r_6295) - 1.0)));;
            'l2: while ((i_6299 as f64) <= (((x_6293 as f64) + r_6295) + 1.0)) {
                'c2: {
                    dx_6301 = (((i_6299 as f64) + 0.5) - (x_6293 as f64));;
                    dy_6302 = (((j_6300 as f64) + 0.5) - (y_6294 as f64));;
                    d_6304 = m::sqrt(((dx_6301 * dx_6301) + (dy_6302 * dy_6302)));;
                    c_6303 = ((r_6295 - d_6304) + 0.5);;
                    if (c_6303 <= 0.0) {
                        break 'c2;
                    }
                    k_6305 = (((dx_6301 * lx_6307) + (dy_6302 * ly_6308)) / r_6295);;
                    self.f_metal_893(m_6296, ((v_6297 + (k_6305 * rim_6298)) + self.f_lit_895(i_6299, j_6300)));
                    self.f_put_894_2(i_6299, j_6300, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), c_6303);
                }
                i_6299 = i_6299 + 1;
            }
            j_6300 = j_6300 + 1;
        }
    }

    fn f_disc_900_1(&self, x_6293: i64, y_6294: i64, r_6295: i64, m_6296: i64, v_6297: f64, rim_6298: f64) {
        let mut i_6299: i64 = 0;
        let mut j_6300: i64 = 0;
        let mut dx_6301: f64 = f64::NAN;
        let mut dy_6302: f64 = f64::NAN;
        let mut c_6303: f64 = f64::NAN;
        let mut d_6304: f64 = f64::NAN;
        let mut k_6305: f64 = f64::NAN;
        let mut l_6306: f64 = f64::NAN;
        let mut lx_6307: f64 = f64::NAN;
        let mut ly_6308: f64 = f64::NAN;
        l_6306 = (m::sqrt((((self.g_LX_5985.get() - (x_6293 as f64)) * (self.g_LX_5985.get() - (x_6293 as f64))) + ((self.g_LY_5986.get() - (y_6294 as f64)) * (self.g_LY_5986.get() - (y_6294 as f64))))) + 0.01);
        lx_6307 = ((self.g_LX_5985.get() - (x_6293 as f64)) / l_6306);
        ly_6308 = ((self.g_LY_5986.get() - (y_6294 as f64)) / l_6306);
        j_6300 = ((y_6294 - r_6295) - 1);;
        'l1: while (j_6300 <= ((y_6294 + r_6295) + 1)) {
            i_6299 = ((x_6293 - r_6295) - 1);;
            'l2: while (i_6299 <= ((x_6293 + r_6295) + 1)) {
                'c2: {
                    dx_6301 = (((i_6299 as f64) + 0.5) - (x_6293 as f64));;
                    dy_6302 = (((j_6300 as f64) + 0.5) - (y_6294 as f64));;
                    d_6304 = m::sqrt(((dx_6301 * dx_6301) + (dy_6302 * dy_6302)));;
                    c_6303 = (((r_6295 as f64) - d_6304) + 0.5);;
                    if (c_6303 <= 0.0) {
                        break 'c2;
                    }
                    k_6305 = (((dx_6301 * lx_6307) + (dy_6302 * ly_6308)) / (r_6295 as f64));;
                    self.f_metal_893(m_6296, ((v_6297 + (k_6305 * rim_6298)) + self.f_lit_895(i_6299, j_6300)));
                    self.f_put_894_2(i_6299, j_6300, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), c_6303);
                }
                i_6299 = i_6299 + 1;
            }
            j_6300 = j_6300 + 1;
        }
    }

    fn f_glassTube_925(&self, S_6525: &R<S6>) {
        let mut x_6526: i64 = 0;
        let mut y_6527: i64 = 0;
        let mut v_6528: f64 = f64::NAN;
        let mut L_6529: f64 = f64::NAN;
        let mut y_2_9197: i64 = 0;
        L_6529 = S_6525.lev_.get();
        self.f_bar_901(42.0, 6.0, 42.0, 54.0, 7.4, 7.4, 5, 0.5, f64::NAN);
        self.f_disc_900_0(42, 53, 4.6, 0, 0.5, 0.3);
        y_6527 = 6;;
        'l1: while (y_6527 < 52) {
            x_6526 = 40;;
            'l2: while (x_6526 < 45) {
                v_6528 = (if (x_6526 == 40) { 1.15 } else { (if (x_6526 == 41) { 1.3 } else { (if (x_6526 == 44) { 0.7 } else { 0.95 }) }) });;
                if ((y_6527 as f64) >= L_6529) {
                    self.f_put_894_3(x_6526, y_6527, ((232.0 * v_6528) * self.g_TI_6073.get(0)), ((48.0 * v_6528) * self.g_TI_6073.get(1)), ((72.0 * v_6528) * self.g_TI_6073.get(2)), 1);
                } else {
                    self.f_put_894_3(x_6526, y_6527, ((196.0 * v_6528) * self.g_TI_6073.get(0)), ((222.0 * v_6528) * self.g_TI_6073.get(1)), ((232.0 * v_6528) * self.g_TI_6073.get(2)), 1);
                }
                x_6526 = x_6526 + 1;
            }
            y_6527 = y_6527 + 1;
        }
        self.f_disc_900_1(42, 53, 3, 6, 0.5, 0.4);
        self.f_bar_901(39.0, 5.5, 45.0, 5.5, 2.4, 2.4, 0, 0.6, f64::NAN);
        y_2_9197 = 12;;
        'l3: while (y_2_9197 < 52) {
            self.f_metal_893(0, 0.8);
            self.f_put_894_3(38, y_2_9197, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), 1);
            self.f_put_894_3(39, y_2_9197, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), 1);
            y_2_9197 = (y_2_9197 + 9);;
        }
    }

    fn f_drawWheel_897(&self, g_6243: &R<S18>, T_6244: f64, sx_6245: i64, sy_6246: i64, ice_6247: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_DX_6007 = self.g_DX_6007.sl();
        let l_g_DY_6008 = self.g_DY_6008.sl();
        let l_g_LF_6000 = self.g_LF_6000.sl();
        let l_g_LUTS_5960 = self.g_LUTS_5960.sl();
        let l_g_FRN_6022 = self.g_FRN_6022.sl();
        let mut i_6248: i64 = 0;
        let mut n_6249: f64 = f64::NAN;
        let mut c_6250: f64 = f64::NAN;
        let mut x_6251: i64 = 0;
        let mut y_6252: i64 = 0;
        let mut p_6253: i64 = 0;
        let mut q_6254: i64 = 0;
        let mut v_6255: f64 = f64::NAN;
        let mut s_6256: f64 = f64::NAN;
        let mut m0_6257: f64 = f64::NAN;
        let mut m_6258: f64 = f64::NAN;
        let mut sT_6259: f64 = f64::NAN;
        let mut u_6260: f64 = f64::NAN;
        let mut h_6261: f64 = f64::NAN;
        let mut fz_6262: f64 = f64::NAN;
        let mut r0_6263: f64 = f64::NAN;
        let mut g0_6264: f64 = f64::NAN;
        let mut b0_6265: f64 = f64::NAN;
        let mut e_6266: f64 = f64::NAN;
        let mut kb_6267: f64 = f64::NAN;
        let mut R_6268: f64 = f64::NAN;
        let mut il_6269: [f64; 3] = <[f64; 3]>::u();
        let mut cr_6270: f64 = f64::NAN;
        let mut cg_6271: f64 = f64::NAN;
        let mut cb_6272: f64 = f64::NAN;
        let mut big_6273: bool = false;
        let mut saw_6274: bool = false;
        let mut i_2_9005: i64 = 0;
        let mut c_3_9007: f64 = f64::NAN;
        let mut x_3_9009: i64 = 0;
        let mut y_3_9011: i64 = 0;
        let mut q_3_9013: i64 = 0;
        let mut q_4_9014: f64 = f64::NAN;
        let mut q_5_9015: i64 = 0;
        let mut s_2_9018: f64 = f64::NAN;
        n_6249 = g_6243.k_.get();
        m0_6257 = (g_6243.m_.get() * 65.0);
        m_6258 = m0_6257;
        sT_6259 = (g_6243.s_.get() * T_6244);
        h_6261 = (g_6243.n_.get() / 2.0);
        r0_6263 = (self.g_A_5980.r().get(21) * 0.1);
        g0_6264 = (self.g_A_5980.r().get(22) * 0.13);
        b0_6265 = (self.g_A_5980.r().get(23) * 0.26);
        kb_6267 = ((((self.g_KEY_5988.get() - 1.0) * 0.4) + 0.5) - (self.g_SEE_5987.get() * 0.05));
        R_6268 = g_6243.Ra_.get();
        il_6269 = [((232.0 * self.g_A_5980.r().get(24)) / 255.0), ((246.0 * self.g_A_5980.r().get(25)) / 255.0), self.g_A_5980.r().get(26)];
        big_6273 = false;
        saw_6274 = false;
        i_6248 = 0;;
        'l1: while ((i_6248 as f64) < n_6249) {
            'c1: {
                c_6250 = (g_6243.c_.r().get(i_6248) * 0.5);;
                if ((c_6250 < 0.02) || (g_6243.r_.r().get(i_6248) < (R_6268 * 0.45))) {
                    break 'c1;
                }
                x_6251 = ((g_6243.px_.r().geti(i_6248) + 0) + sx_6245);;
                y_6252 = ((g_6243.py_.r().geti(i_6248) + 0) + sy_6246);;
                if ((((x_6251 < 38) || (x_6251 > 125)) || (y_6252 > 59)) || (y_6252 < 2)) {
                    break 'c1;
                }
                q_6254 = (((y_6252 * 128) + x_6251) * 3);;
                { let t0 = q_6254; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r0_6263 - (l_g_fb_5.geti(q_6254) as f64)) * c_6250)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (q_6254 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g0_6264 - (l_g_fb_5.geti((q_6254 + 1)) as f64)) * c_6250)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (q_6254 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b0_6265 - (l_g_fb_5.geti((q_6254 + 2)) as f64)) * c_6250)); l_g_fb_5.set(t6, t8);  };
            }
            i_6248 = i_6248 + 1;
        }
        i_2_9005 = 0;;
        'l2: while ((i_2_9005 as f64) < n_6249) {
            'c2: {
                c_3_9007 = g_6243.c_.r().get(i_2_9005);;
                if (c_3_9007 < 0.03) {
                    break 'c2;
                }
                x_3_9009 = (g_6243.px_.r().geti(i_2_9005) + 0);;
                y_3_9011 = (g_6243.py_.r().geti(i_2_9005) + 0);;
                if ((((x_3_9009 < 38) || (x_3_9009 > 125)) || (y_3_9011 > 59)) || (y_3_9011 < 2)) {
                    break 'c2;
                }
                p_6253 = ((y_3_9011 * 128) + x_3_9009);;
                e_6266 = (((g_6243.ex_.r().get(i_2_9005) * l_g_DX_6007.get(p_6253)) + (g_6243.ey_.r().get(i_2_9005) * l_g_DY_6008.get(p_6253))) * g_6243.eg_.r().get(i_2_9005));;
                s_6256 = ((g_6243.nx_.r().get(i_2_9005) * l_g_DX_6007.get(p_6253)) + (g_6243.ny_.r().get(i_2_9005) * l_g_DY_6008.get(p_6253)));;
                s_6256 = (s_6256 * s_6256);;
                s_6256 = (s_6256 * s_6256);;
                v_6255 = (((kb_6267 + (e_6266 * (0.34 + (self.g_FL_5993.get() * 0.3)))) + (((self.g_SEE_5987.get() * 0.3) * s_6256) * s_6256)) + l_g_LF_6000.get(p_6253));;
                if big_6273 {
                    if ((g_6243.r_.r().get(i_2_9005) > 15.6) && (g_6243.r_.r().get(i_2_9005) < 16.6)) {
                        v_6255 = (v_6255 - 0.1);;
                    }
                } else {
                    if saw_6274 {
                        v_6255 = (v_6255 + (if (g_6243.r_.r().get(i_2_9005) < 7.9) { (-0.16) } else { 0.1 }));;
                    }
                }
                if (g_6243.clone().same(&self.g_g2_5978.clone())) {
                    u_6260 = ((g_6243.u_.r().get(i_2_9005) + sT_6259) + h_6261);;
                    u_6260 = (u_6260 - (((i64f(m::floor((u_6260 / g_6243.n_.get()))) as f64) * g_6243.n_.get()) + h_6261));;
                    m_6258 = (if (if (g_6243.z_.r().geti(i_2_9005) == 2) { (((g_6243.r_.r().get(i_2_9005) > g_6243.rh_.get()) && (u_6260 > (-1.2))) && (u_6260 < 1.2)) } else { ((u_6260 > (-0.5)) && (u_6260 < 0.5)) }) { 65.0 } else { m0_6257 });;
                    if (m_6258 != m0_6257) {
                        v_6255 = (0.8 + (v_6255 * 0.25));;
                    }
                }
                q_3_9013 = (if (v_6255 <= 0.0) { 0 } else { (if (v_6255 >= 1.0) { 64 } else { (i32f(((v_6255 * 64.0) + 0.5)) | i32i(0)) }) });;
                q_4_9014 = ((m_6258 + (q_3_9013 as f64)) * 3.0);;
                cr_6270 = l_g_LUTS_5960.getf(q_4_9014);;
                cg_6271 = l_g_LUTS_5960.getf((q_4_9014 + 1.0));;
                cb_6272 = l_g_LUTS_5960.getf((q_4_9014 + 2.0));;
                if (((ice_6247 as f64) > 0.02) && (g_6243.eg_.r().get(i_2_9005) > 0.0)) {
                    fz_6262 = (((l_g_FRN_6022.get((i32i(i64f(m::floor(((g_6243.u_.r().get(i_2_9005) + sT_6259) * 2.0)))) & i32i(63))) - (((g_6243.ny_.r().get(i_2_9005) * g_6243.r_.r().get(i_2_9005)) / R_6268) * 0.5)) + 0.42) - (((1 - ice_6247) as f64) * 0.9));;
                    if (fz_6262 > 0.0) {
                        fz_6262 = (fz_6262 * 1.8);;
                        if (fz_6262 > 0.85) {
                            fz_6262 = 0.85;;
                        }
                        s_2_9018 = (if (v_6255 < 0.0) { 0.5 } else { (if (v_6255 > 1.0) { 1.0 } else { (0.5 + (v_6255 * 0.5)) }) });;
                        cr_6270 = (cr_6270 + (((il_6269[0] * s_2_9018) - cr_6270) * fz_6262));;
                        cg_6271 = (cg_6271 + (((il_6269[1] * s_2_9018) - cg_6271) * fz_6262));;
                        cb_6272 = (cb_6272 + (((il_6269[2] * s_2_9018) - cb_6272) * fz_6262));;
                    }
                }
                q_5_9015 = (p_6253 * 3);;
                { let t9 = q_5_9015; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((cr_6270 - (l_g_fb_5.geti(q_5_9015) as f64)) * c_3_9007)); l_g_fb_5.set(t9, t11);  };
                { let t12 = (q_5_9015 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((cg_6271 - (l_g_fb_5.geti((q_5_9015 + 1)) as f64)) * c_3_9007)); l_g_fb_5.set(t12, t14);  };
                { let t15 = (q_5_9015 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((cb_6272 - (l_g_fb_5.geti((q_5_9015 + 2)) as f64)) * c_3_9007)); l_g_fb_5.set(t15, t17);  };
            }
            i_2_9005 = i_2_9005 + 1;
        }
    }

    fn f_disc_900_2(&self, x_6293: f64, y_6294: f64, r_6295: f64, m_6296: i64, v_6297: f64, rim_6298: f64) {
        let mut i_6299: i64 = 0;
        let mut j_6300: i64 = 0;
        let mut dx_6301: f64 = f64::NAN;
        let mut dy_6302: f64 = f64::NAN;
        let mut c_6303: f64 = f64::NAN;
        let mut d_6304: f64 = f64::NAN;
        let mut k_6305: f64 = f64::NAN;
        let mut l_6306: f64 = f64::NAN;
        let mut lx_6307: f64 = f64::NAN;
        let mut ly_6308: f64 = f64::NAN;
        l_6306 = (m::sqrt((((self.g_LX_5985.get() - x_6293) * (self.g_LX_5985.get() - x_6293)) + ((self.g_LY_5986.get() - y_6294) * (self.g_LY_5986.get() - y_6294)))) + 0.01);
        lx_6307 = ((self.g_LX_5985.get() - x_6293) / l_6306);
        ly_6308 = ((self.g_LY_5986.get() - y_6294) / l_6306);
        j_6300 = i64f(m::floor(((y_6294 - r_6295) - 1.0)));;
        'l1: while ((j_6300 as f64) <= ((y_6294 + r_6295) + 1.0)) {
            i_6299 = i64f(m::floor(((x_6293 - r_6295) - 1.0)));;
            'l2: while ((i_6299 as f64) <= ((x_6293 + r_6295) + 1.0)) {
                'c2: {
                    dx_6301 = (((i_6299 as f64) + 0.5) - x_6293);;
                    dy_6302 = (((j_6300 as f64) + 0.5) - y_6294);;
                    d_6304 = m::sqrt(((dx_6301 * dx_6301) + (dy_6302 * dy_6302)));;
                    c_6303 = ((r_6295 - d_6304) + 0.5);;
                    if (c_6303 <= 0.0) {
                        break 'c2;
                    }
                    k_6305 = (((dx_6301 * lx_6307) + (dy_6302 * ly_6308)) / r_6295);;
                    self.f_metal_893(m_6296, ((v_6297 + (k_6305 * rim_6298)) + self.f_lit_895(i_6299, j_6300)));
                    self.f_put_894_2(i_6299, j_6300, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), c_6303);
                }
                i_6299 = i_6299 + 1;
            }
            j_6300 = j_6300 + 1;
        }
    }

    fn f_jewel_931(&self, g_6550: &R<S18>, R_6551: f64) {
        self.f_disc_900_2(g_6550.x_.get(), g_6550.y_.get(), (R_6551 + 1.0), 0, 0.7, 0.24);
        self.f_disc_900_2(g_6550.x_.get(), g_6550.y_.get(), R_6551, 6, 0.5, 0.45);
    }

    fn f_dot_898(&self, x_6275: f64, y_6276: f64, r_6277: f64, a_6278: f64, b_6279: f64, c_6280: f64) {
        let mut i_6281: i64 = 0;
        let mut j_6282: i64 = 0;
        let mut dx_6283: f64 = f64::NAN;
        let mut dy_6284: f64 = f64::NAN;
        let mut k_6285: f64 = f64::NAN;
        j_6282 = i64f(m::floor(((y_6276 - r_6277) - 1.0)));;
        'l1: while ((j_6282 as f64) <= ((y_6276 + r_6277) + 1.0)) {
            i_6281 = i64f(m::floor(((x_6275 - r_6277) - 1.0)));;
            'l2: while ((i_6281 as f64) <= ((x_6275 + r_6277) + 1.0)) {
                dx_6283 = (((i_6281 as f64) + 0.5) - x_6275);;
                dy_6284 = (((j_6282 as f64) + 0.5) - y_6276);;
                k_6285 = ((r_6277 + 0.5) - m::sqrt(((dx_6283 * dx_6283) + (dy_6284 * dy_6284))));;
                if (k_6285 > 0.0) {
                    self.f_put_894_2(i_6281, j_6282, (a_6278 * self.g_TI_6073.get(0)), (b_6279 * self.g_TI_6073.get(1)), (c_6280 * self.g_TI_6073.get(2)), k_6285);
                }
                i_6281 = i_6281 + 1;
            }
            j_6282 = j_6282 + 1;
        }
    }

    fn f_studs_899(&self, T_6286: f64) {
        let mut i_6287: i64 = 0;
        let mut t_6288: f64 = f64::NAN;
        let mut x_6289: f64 = f64::NAN;
        let mut y_6290: f64 = f64::NAN;
        let mut c_6291: f64 = f64::NAN;
        let mut s_6292: f64 = f64::NAN;
        i_6287 = 3;;
        'l1: while (i_6287 >= 0) {
            t_6288 = ((((vg(&self.g_STUD_6024, i_6287) - self.g_g1_5977.o_.get()) - (self.g_g1_5977.s_.get() * T_6286)) * 6.283185307179586) / self.g_g1_5977.n_.get());;
            c_6291 = m::cos(t_6288);;
            s_6292 = m::sin(t_6288);;
            x_6289 = (self.g_g1_5977.x_.get() + (c_6291 * 25.0));;
            y_6290 = (self.g_g1_5977.y_.get() + (s_6292 * 25.0));;
            if (i_6287 != 0) {
                self.f_dot_898(x_6289, y_6290, 1.6, 48.0, 112.0, 250.0);
            } else {
                self.f_dot_898(x_6289, y_6290, 3.0, 10.0, 66.0, 104.0);
                self.f_dot_898(x_6289, y_6290, 2.1, (110.0 + (30.0 * self.g_D1_5998.get())), (255.0 + (40.0 * self.g_D1_5998.get())), (240.0 + (80.0 * self.g_D1_5998.get())));
            }
            i_6287 = i_6287 - 1;
        }
    }

    fn f_disc_900_3(&self, x_6293: f64, y_6294: f64, r_6295: f64, m_6296: i64, v_6297: f64, rim_6298: i64) {
        let mut i_6299: i64 = 0;
        let mut j_6300: i64 = 0;
        let mut dx_6301: f64 = f64::NAN;
        let mut dy_6302: f64 = f64::NAN;
        let mut c_6303: f64 = f64::NAN;
        let mut d_6304: f64 = f64::NAN;
        let mut k_6305: f64 = f64::NAN;
        let mut l_6306: f64 = f64::NAN;
        let mut lx_6307: f64 = f64::NAN;
        let mut ly_6308: f64 = f64::NAN;
        l_6306 = (m::sqrt((((self.g_LX_5985.get() - x_6293) * (self.g_LX_5985.get() - x_6293)) + ((self.g_LY_5986.get() - y_6294) * (self.g_LY_5986.get() - y_6294)))) + 0.01);
        lx_6307 = ((self.g_LX_5985.get() - x_6293) / l_6306);
        ly_6308 = ((self.g_LY_5986.get() - y_6294) / l_6306);
        j_6300 = i64f(m::floor(((y_6294 - r_6295) - 1.0)));;
        'l1: while ((j_6300 as f64) <= ((y_6294 + r_6295) + 1.0)) {
            i_6299 = i64f(m::floor(((x_6293 - r_6295) - 1.0)));;
            'l2: while ((i_6299 as f64) <= ((x_6293 + r_6295) + 1.0)) {
                'c2: {
                    dx_6301 = (((i_6299 as f64) + 0.5) - x_6293);;
                    dy_6302 = (((j_6300 as f64) + 0.5) - y_6294);;
                    d_6304 = m::sqrt(((dx_6301 * dx_6301) + (dy_6302 * dy_6302)));;
                    c_6303 = ((r_6295 - d_6304) + 0.5);;
                    if (c_6303 <= 0.0) {
                        break 'c2;
                    }
                    k_6305 = (((dx_6301 * lx_6307) + (dy_6302 * ly_6308)) / r_6295);;
                    self.f_metal_893(m_6296, ((v_6297 + (k_6305 * (rim_6298 as f64))) + self.f_lit_895(i_6299, j_6300)));
                    self.f_put_894_2(i_6299, j_6300, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), c_6303);
                }
                i_6299 = i_6299 + 1;
            }
            j_6300 = j_6300 + 1;
        }
    }

    fn f_ticker_930(&self, S_6544: &R<S6>) {
        let mut a_6545: f64 = f64::NAN;
        let mut X_6546: i64 = 0;
        let mut Y_6547: i64 = 0;
        let mut px_6548: f64 = f64::NAN;
        let mut py_6549: f64 = f64::NAN;
        a_6545 = (0.17 * self.f_sn_882((S_6544.ph_.get() * std::f64::consts::PI)));
        X_6546 = 112;
        Y_6547 = 9;
        px_6548 = ((X_6546 as f64) + (m::sin(a_6545) * 38.0));
        py_6549 = ((Y_6547 as f64) + (m::cos(a_6545) * 38.0));
        self.f_bar_901(((X_6546 as f64) + 1.5), ((Y_6547 as f64) + 1.5), (px_6548 + 1.5), (py_6549 + 1.5), 1.4, 1.4, (-1), 0.0, 0.35);
        self.f_bar_901((X_6546 as f64), (Y_6547 as f64), px_6548, py_6549, 2.0, 2.0, 4, 0.8, f64::NAN);
        self.f_disc_900_3((px_6548 + 1.2), (py_6549 + 1.6), 5.6, 5, (-0.1), 0);
        self.f_disc_900_2(px_6548, py_6549, 5.6, 0, 0.72, 0.32);
        self.f_bar_901(((X_6546 - 5) as f64), 6.6, ((X_6546 + 5) as f64), 6.6, 4.0, 4.0, 0, 0.6, f64::NAN);
        self.f_disc_900_0(X_6546, Y_6547, 1.8, 4, 0.7, 0.25);
    }

    fn f_ground_935(&self, S_6558: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut b_6559: R<S13> = <R<S13>>::u();
        let mut a_6560: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut c_6561: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut i_6562: i64 = 0;
        let mut n_6563: i64 = 0;
        let mut p_6564: f64 = f64::NAN;
        let mut m_6565: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut v_6566: f64 = f64::NAN;
        let mut u_6567: f64 = f64::NAN;
        let mut e_6568: f64 = f64::NAN;
        b_6559 = S_6558.bg_.get();
        a_6560 = self.g_BGC_6075.at((i32f((b_6559.a_.get() / 3.0)) | i32i(0))).getf((b_6559.a_.get() % 3.0));
        c_6561 = self.g_BGC_6075.at((i32f((b_6559.b_.get() / 3.0)) | i32i(0))).getf((b_6559.b_.get() % 3.0));
        n_6563 = self.g_STP_6070.len();
        u_6567 = self.f_sm_879(b_6559.u_.get());
        i_6562 = 0;;
        'l1: while (i_6562 < n_6563) {
            'c1: {
                e_6568 = (self.g_STA_6071.get(i_6562) - u_6567);;
                m_6565 = (if ((u_6567 >= 1.0) || (e_6568 < 0.0)) { c_6561.clone() } else { a_6560.clone() });;
                p_6564 = (self.g_STP_6070.get(i_6562) * 3.0);;
                v_6566 = self.g_STV_6072.get(i_6562);;
                if ((((u_6567 > 0.0) && (u_6567 < 1.0)) && (e_6568 > (-0.008))) && (e_6568 < 0.008)) {
                    l_g_fb_5.setf(p_6564, (255.0 * self.g_TI_6073.get(0)));;
                    l_g_fb_5.setf((p_6564 + 1.0), (208.0 * self.g_TI_6073.get(1)));;
                    l_g_fb_5.setf((p_6564 + 2.0), (110.0 * self.g_TI_6073.get(2)));;
                    break 'c1;
                }
                l_g_fb_5.setf(p_6564, (m_6565.at(0)[0] + ((m_6565.at(1)[0] - m_6565.at(0)[0]) * v_6566)));;
                l_g_fb_5.setf((p_6564 + 1.0), (m_6565.at(0)[1] + ((m_6565.at(1)[1] - m_6565.at(0)[1]) * v_6566)));;
                l_g_fb_5.setf((p_6564 + 2.0), (m_6565.at(0)[2] + ((m_6565.at(1)[2] - m_6565.at(0)[2]) * v_6566)));;
            }
            i_6562 = i_6562 + 1;
        }
    }

    fn f_put_894_8(&self, x_6233: f64, y_6234: f64, r_6235: f64, g_6236: f64, b_6237: f64, a_6238: i64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: f64 = f64::NAN;
        let mut g_2_9003: f64 = f64::NAN;
        let mut b_2_9004: f64 = f64::NAN;
        if (((((x_6233 < 0.0) || (y_6234 < 0.0)) || (x_6233 >= 128.0)) || (y_6234 >= 64.0)) || !(a_6238 > 0)) {
            return;
        }
        i_6239 = (((i32f(y_6234) | i32i(0)) * 128) + (i32f(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1) {
            a_6238 = 1;;
        }
        r_2_9002 = (if (r_6235 > 255.0) { 255.0 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255.0) { 255.0 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255.0) { 255.0 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_2_9002 - (l_g_fb_5.geti(i_6239) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_2_9003 - (l_g_fb_5.geti((i_6239 + 1)) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_2_9004 - (l_g_fb_5.geti((i_6239 + 2)) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_ep_936_0(&self, x_6569: f64, y_6570: f64, r_6571: i64, g_6572: i64, b_6573: i64, a_6574: i64) {
        self.f_put_894_8(x_6569, y_6570, ((r_6571 as f64) * self.g_TI_6073.get(0)), ((g_6572 as f64) * self.g_TI_6073.get(1)), ((b_6573 as f64) * self.g_TI_6073.get(2)), a_6574);
    }

    fn f_star5_940(&self, x_6581: f64, y_6582: f64, k_6583: i64) {
        self.f_ep_936_0(x_6581, y_6582, 255, 236, 160, k_6583);
        self.f_ep_936_0((x_6581 - 1.0), y_6582, 255, 206, 104, k_6583);
        self.f_ep_936_0((x_6581 + 1.0), y_6582, 255, 206, 104, k_6583);
        self.f_ep_936_0(x_6581, (y_6582 - 1.0), 255, 206, 104, k_6583);
        self.f_ep_936_0(x_6581, (y_6582 + 1.0), 255, 206, 104, k_6583);
    }

    fn f_sunMoon_941(&self, S_6584: &R<S6>) {
        let mut P_6585: Ta<f64> = <Ta<f64>>::u();
        let mut a_6586: f64 = f64::NAN;
        let mut m_6587: f64 = f64::NAN;
        let mut y_6589: f64 = f64::NAN;
        let mut x_6590: i64 = 0;
        let mut i_6591: i64 = 0;
        let mut j_6592: i64 = 0;
        let mut dx_6593: f64 = f64::NAN;
        let mut dy_6594: f64 = f64::NAN;
        let mut r_6595: f64 = f64::NAN;
        let mut t_6596: f64 = f64::NAN;
        let mut f_6597: f64 = f64::NAN;
        let mut c_6598: f64 = f64::NAN;
        let mut X_6599: f64 = f64::NAN;
        let mut wd_6600: f64 = f64::NAN;
        let mut sd_6601: f64 = f64::NAN;
        let mut i_3_9211: i64 = 0;
        let mut i_4_9212: i64 = 0;
        let mut t_3_9214: f64 = f64::NAN;
        let mut r_3_9216: f64 = f64::NAN;
        let mut r_4_9217: f64 = f64::NAN;
        let mut X_3_9219: f64 = f64::NAN;
        let mut y_3_9221: f64 = f64::NAN;
        let mut j_3_9223: i64 = 0;
        let mut dx_3_9225: f64 = f64::NAN;
        let mut dy_3_9227: f64 = f64::NAN;
        let mut c_3_9229: f64 = f64::NAN;
        let mut c_4_9230: f64 = f64::NAN;
        let mut f_2_9231: f64 = f64::NAN;
        P_6585 = S_6584.p_.get();
        a_6586 = self.f_sm_879(P_6585.getf(self.g_PT_6078.sun_.get()));
        m_6587 = self.f_sm_879(P_6585.getf(self.g_PT_6078.moon_.get()));
        wd_6600 = S_6584.w_.r().get(2);
        sd_6601 = self.f_sm_879(P_6585.getf(self.g_PT_6078.star_.get()));
        if (sd_6601 > 0.01) {
            i_6591 = 0;;
            'l1: while (i_6591 < 9) {
                t_6596 = ((((i_6591 as f64) * 6.283185307179586) / 9.0) + (S_6584.t_.get() * 0.1));;
                r_6595 = (18.5 - (((i_6591 % 3) as f64) * 2.6));;
                self.f_star5_940((77.0 + (r_6595 * self.f_sn_882(t_6596))), ((30.5 + ((1.0 - sd_6601) * 46.0)) + (r_6595 * self.f_sn_882((t_6596 + (6.283185307179586 / 4.0))))), 1);
                i_6591 = i_6591 + 1;
            }
        }
        if (a_6586 > 0.005) {
            X_6599 = (77.0 - (6.0 * S_6584.px_.get()));;
            y_6589 = ((72.0 - (45.0 * a_6586)) + ((15.0 * S_6584.low_.get()) * a_6586));;
            self.f_bar_901(X_6599, y_6589, X_6599, 62.0, 2.0, 2.0, 0, 0.5, f64::NAN);
            j_6592 = i64f(m::floor((y_6589 - 18.0)));;
            'l2: while ((j_6592 as f64) <= (y_6589 + 18.0)) {
                i_3_9211 = i64f(m::floor((X_6599 - 18.0)));;
                'l3: while ((i_3_9211 as f64) <= (X_6599 + 18.0)) {
                    'c3: {
                        if ((((i_3_9211 < 54) || (i_3_9211 > 99)) || (j_6592 < 8)) || (j_6592 > 53)) {
                            break 'c3;
                        }
                        dx_6593 = (((i_3_9211 as f64) + 0.5) - X_6599);;
                        dy_6594 = (((j_6592 as f64) + 0.5) - y_6589);;
                        r_3_9216 = m::sqrt(((dx_6593 * dx_6593) + (dy_6594 * dy_6594)));;
                        if (r_3_9216 > 17.4) {
                            break 'c3;
                        }
                        if (r_3_9216 < 9.4) {
                            c_6598 = ((-(dx_6593 + dy_6594)) / 9.0);;
                            if (r_3_9216 > 7.6) {
                                self.f_metal_893(0, (0.44 + (c_6598 * 0.16)));
                            } else {
                                self.f_metal_893(0, ((0.74 + (c_6598 * 0.14)) + (if ((r_3_9216 < 7.6) && (r_3_9216 > 6.6)) { (-0.12) } else { 0.0 })));
                            }
                            self.f_put_894_2(i_3_9211, j_6592, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), self.f_cl_878(((9.4 - r_3_9216) + 0.4)));
                            break 'c3;
                        }
                        f_6597 = (((m::atan2(dy_6594, dx_6593) + (S_6584.t_.get() * 0.32)) / 6.283185307179586) * 12.0);;
                        x_6590 = i64f(m::floor((f_6597 + 0.5)));;
                        f_2_9231 = (((m::abs((f_6597 - (x_6590 as f64))) / 12.0) * 6.283185307179586) * r_3_9216);;
                        t_3_9214 = (if ((i32i(x_6590) & i32i(1)) != 0) { 14.0 } else { 17.4 });;
                        c_3_9229 = (((((t_3_9214 - r_3_9216) / (t_3_9214 - 9.4)) * 2.7) - f_2_9231) + 0.5);;
                        if ((c_3_9229 > 0.0) && (r_3_9216 > 10.0)) {
                            self.f_metal_893((if ((i32i(x_6590) & i32i(1)) != 0) { 2 } else { 0 }), (if ((i32i(x_6590) & i32i(1)) != 0) { 0.72 } else { 0.68 }));
                            self.f_put_894_2(i_3_9211, j_6592, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), self.f_cl_878(c_3_9229));
                        }
                    }
                    i_3_9211 = i_3_9211 + 1;
                }
                j_6592 = j_6592 + 1;
            }
        }
        if (m_6587 > 0.005) {
            X_3_9219 = (77.0 - (5.0 * S_6584.px_.get()));;
            y_3_9221 = (70.0 - (48.5 * m_6587));;
            self.f_disc_900_2(X_3_9219, y_3_9221, 9.6, 0, 0.5, 0.2);
            j_3_9223 = i64f(m::floor((y_3_9221 - 9.0)));;
            'l4: while ((j_3_9223 as f64) <= (y_3_9221 + 9.0)) {
                i_4_9212 = i64f(m::floor((X_3_9219 - 9.0)));;
                'l5: while ((i_4_9212 as f64) <= (X_3_9219 + 9.0)) {
                    dx_3_9225 = (((i_4_9212 as f64) + 0.5) - X_3_9219);;
                    dy_3_9227 = (((j_3_9223 as f64) + 0.5) - y_3_9221);;
                    r_4_9217 = m::sqrt(((dx_3_9225 * dx_3_9225) + (dy_3_9227 * dy_3_9227)));;
                    if (r_4_9217 < 8.6) {
                        c_4_9230 = (if (dx_3_9225 > (2.5 + (dy_3_9227 * 0.4))) { 0.84 } else { 1.0 });;
                        self.f_put_894_2(i_4_9212, j_3_9223, (250.0 * c_4_9230), (246.0 * c_4_9230), (224.0 * c_4_9230), self.f_cl_878((8.8 - r_4_9217)));
                    }
                    i_4_9212 = i_4_9212 + 1;
                }
                j_3_9223 = j_3_9223 + 1;
            }
        }
    }

    fn f_ep_936_1(&self, x_6569: i64, y_6570: i64, r_6571: f64, g_6572: f64, b_6573: f64, a_6574: i64) {
        self.f_put_894_3(x_6569, y_6570, (r_6571 * self.g_TI_6073.get(0)), (g_6572 * self.g_TI_6073.get(1)), (b_6573 * self.g_TI_6073.get(2)), a_6574);
    }

    fn f_strip_942(&self, x_6602: i64, y_6603: f64, r_6604: f64, g_6605: f64, b_6606: f64, k_6607: f64) {
        let mut j_6608: i64 = 0;
        let mut y0_6609: i64 = 0;
        y0_6609 = i64f(m::floor(y_6603));
        if (y0_6609 > 53) {
            return;
        }
        self.f_ep_936_1(x_6602, y0_6609, (255.0 * k_6607), (214.0 * k_6607), (120.0 * k_6607), 1);
        j_6608 = (y0_6609 + 1);;
        'l1: while (j_6608 < 54) {
            self.f_ep_936_1(x_6602, j_6608, r_6604, g_6605, b_6606, 1);
            j_6608 = j_6608 + 1;
        }
    }

    fn f_hills_943(&self, S_6610: &R<S6>) {
        let mut x_6611: i64 = 0;
        let mut a_6612: f64 = f64::NAN;
        let mut b_6613: f64 = f64::NAN;
        let mut x_2_9234: i64 = 0;
        let mut x_4_9236: i64 = 0;
        let mut x_5_9237: i64 = 0;
        a_6612 = self.f_sm_879(S_6610.p_.r().getf(self.g_PT_6078.hill_.get()));
        b_6613 = self.f_sm_879(S_6610.p_.r().getf(self.g_PT_6078.white_.get()));
        if (a_6612 > 0.005) {
            x_6611 = 54;;
            'l1: while (x_6611 < 100) {
                self.f_strip_942(x_6611, ((45.0 - (4.5 * self.f_sn_882((((x_6611 - 60) as f64) * 0.12)))) + ((1.0 - a_6612) * 22.0)), 60.0, 148.0, 108.0, 0.8);
                x_6611 = x_6611 + 1;
            }
            x_2_9234 = 54;;
            'l2: while (x_2_9234 < 100) {
                self.f_strip_942(x_2_9234, ((48.0 + (3.0 * self.f_sn_882(((((x_2_9234 - 60) as f64) * 0.15) + 1.2)))) + ((1.0 - a_6612) * 22.0)), 120.0, 196.0, 96.0, 0.95);
                x_2_9234 = x_2_9234 + 1;
            }
        }
        if (b_6613 > 0.005) {
            x_4_9236 = 54;;
            'l3: while (x_4_9236 < 100) {
                self.f_strip_942(x_4_9236, ((40.0 - (4.0 * self.f_sn_882(((((x_4_9236 - 60) as f64) * 0.13) + 0.6)))) + ((1.0 - b_6613) * 24.0)), 172.0, 196.0, 232.0, 0.85);
                x_4_9236 = x_4_9236 + 1;
            }
            x_5_9237 = 54;;
            'l4: while (x_5_9237 < 100) {
                self.f_strip_942(x_5_9237, ((45.0 + (3.0 * self.f_sn_882(((((x_5_9237 - 60) as f64) * 0.16) + 2.4)))) + ((1.0 - b_6613) * 24.0)), 244.0, 250.0, 255.0, 0.95);
                x_5_9237 = x_5_9237 + 1;
            }
        }
    }

    fn f_disc_900_4(&self, x_6293: i64, y_6294: f64, r_6295: f64, m_6296: i64, v_6297: f64, rim_6298: f64) {
        let mut i_6299: i64 = 0;
        let mut j_6300: i64 = 0;
        let mut dx_6301: f64 = f64::NAN;
        let mut dy_6302: f64 = f64::NAN;
        let mut c_6303: f64 = f64::NAN;
        let mut d_6304: f64 = f64::NAN;
        let mut k_6305: f64 = f64::NAN;
        let mut l_6306: f64 = f64::NAN;
        let mut lx_6307: f64 = f64::NAN;
        let mut ly_6308: f64 = f64::NAN;
        l_6306 = (m::sqrt((((self.g_LX_5985.get() - (x_6293 as f64)) * (self.g_LX_5985.get() - (x_6293 as f64))) + ((self.g_LY_5986.get() - y_6294) * (self.g_LY_5986.get() - y_6294)))) + 0.01);
        lx_6307 = ((self.g_LX_5985.get() - (x_6293 as f64)) / l_6306);
        ly_6308 = ((self.g_LY_5986.get() - y_6294) / l_6306);
        j_6300 = i64f(m::floor(((y_6294 - r_6295) - 1.0)));;
        'l1: while ((j_6300 as f64) <= ((y_6294 + r_6295) + 1.0)) {
            i_6299 = i64f(m::floor((((x_6293 as f64) - r_6295) - 1.0)));;
            'l2: while ((i_6299 as f64) <= (((x_6293 as f64) + r_6295) + 1.0)) {
                'c2: {
                    dx_6301 = (((i_6299 as f64) + 0.5) - (x_6293 as f64));;
                    dy_6302 = (((j_6300 as f64) + 0.5) - y_6294);;
                    d_6304 = m::sqrt(((dx_6301 * dx_6301) + (dy_6302 * dy_6302)));;
                    c_6303 = ((r_6295 - d_6304) + 0.5);;
                    if (c_6303 <= 0.0) {
                        break 'c2;
                    }
                    k_6305 = (((dx_6301 * lx_6307) + (dy_6302 * ly_6308)) / r_6295);;
                    self.f_metal_893(m_6296, ((v_6297 + (k_6305 * rim_6298)) + self.f_lit_895(i_6299, j_6300)));
                    self.f_put_894_2(i_6299, j_6300, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), c_6303);
                }
                i_6299 = i_6299 + 1;
            }
            j_6300 = j_6300 + 1;
        }
    }

    fn f_vane_953(&self, S_6672: &R<S6>) {
        let mut a_6673: f64 = f64::NAN;
        let mut x_6674: i64 = 0;
        let mut y_6675: f64 = f64::NAN;
        let mut i_6676: i64 = 0;
        let mut j_6677: i64 = 0;
        let mut L_6678: f64 = f64::NAN;
        let mut i_2_9260: i64 = 0;
        let mut j_3_9262: i64 = 0;
        a_6673 = self.f_sm_879(S_6672.p_.r().getf(self.g_PT_6078.vane_.get()));
        x_6674 = 63;
        y_6675 = (20.0 + ((1.0 - a_6673) * 40.0));
        L_6678 = ((5.6 + (1.5 * self.f_sn_882((S_6672.sea_.get() * 0.8)))) + (0.6 * self.f_sn_882((S_6672.sea_.get() * 2.1))));
        if (a_6673 < 0.005) {
            return;
        }
        self.f_bar_901((x_6674 as f64), y_6675, (x_6674 as f64), 62.0, 2.0, 2.0, 0, 0.4, f64::NAN);
        self.f_bar_901(((x_6674 as f64) - L_6678), y_6675, ((x_6674 as f64) + L_6678), y_6675, 2.0, 2.0, 0, 0.8, f64::NAN);
        i_6676 = 0;;
        'l1: while (i_6676 < 4) {
            j_6677 = (-i_6676);;
            'l2: while (j_6677 <= i_6676) {
                self.f_metal_893(0, (if (j_6677 < 0) { 0.95 } else { 0.74 }));
                self.f_put_894_8(((((x_6674 as f64) + L_6678) + 3.0) - (i_6676 as f64)), (y_6675 + (j_6677 as f64)), self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), 1);
                j_6677 = j_6677 + 1;
            }
            i_6676 = i_6676 + 1;
        }
        i_2_9260 = 0;;
        'l3: while (i_2_9260 < 4) {
            j_3_9262 = (-3);;
            'l4: while (j_3_9262 <= 3) {
                if ((j_3_9262.abs() as f64) < (1.0 + ((i_2_9260 as f64) * 0.7))) {
                    self.f_metal_893(2, (if (j_3_9262 < 0) { 0.8 } else { 0.6 }));
                    self.f_put_894_8(((((x_6674 as f64) - L_6678) - (i_2_9260 as f64)) + 1.0), (y_6675 + (j_3_9262 as f64)), self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), 1);
                }
                j_3_9262 = j_3_9262 + 1;
            }
            i_2_9260 = i_2_9260 + 1;
        }
        self.f_disc_900_4(x_6674, y_6675, 1.6, 0, 0.5, 0.3);
    }

    fn f_rail_945(&self, y_6625: i64, a_6626: f64) {
        self.f_bar_901(((77 - 24) as f64), (y_6625 as f64), (((77 - 24) as f64) + (48.0 * a_6626)), (y_6625 as f64), 1.2, 1.2, 0, 0.45, f64::NAN);
    }

    fn f_ep_936_2(&self, x_6569: i64, y_6570: i64, r_6571: i64, g_6572: i64, b_6573: i64, a_6574: i64) {
        self.f_put_894_3(x_6569, y_6570, ((r_6571 as f64) * self.g_TI_6073.get(0)), ((g_6572 as f64) * self.g_TI_6073.get(1)), ((b_6573 as f64) * self.g_TI_6073.get(2)), a_6574);
    }

    fn f_cloudPlate_944(&self, n_6614: i64, cx_6615: f64, base_6616: i64, c1_6617: [f64; 3], c2_6618: [f64; 3]) {
        let mut s_6619: Arr<f64> = <Arr<f64>>::u();
        let mut i_6620: i64 = 0;
        let mut j_6621: i64 = 0;
        let mut h_6622: f64 = f64::NAN;
        let mut x_6623: i64 = 0;
        let mut l_6624: f64 = f64::NAN;
        let mut cx_2_9238: i64 = 0;
        let mut base_2_9239: i64 = 0;
        s_6619 = self.g_PLA_6087.get(n_6614);
        cx_2_9238 = i64f(m::floor((cx_6615 - ((s_6619.len() as f64) / 2.0))));;
        base_2_9239 = base_6616;;
        i_6620 = 0;;
        'l1: while (i_6620 < s_6619.len()) {
            x_6623 = (cx_2_9238 + i_6620);;
            h_6622 = s_6619.get(i_6620);;
            l_6624 = (if (i_6620 != 0) { s_6619.get((i_6620 - 1)) } else { 0.0 });;
            j_6621 = 0;;
            'l2: while ((j_6621 as f64) < h_6622) {
                if ((((((j_6621 as f64) == (h_6622 - 1.0)) || (((j_6621 as f64) < l_6624) && (0 != 0))) || (i_6620 == 0)) || (i_6620 == (s_6619.len() - 1))) || (j_6621 == 0)) {
                    self.f_ep_936_2(x_6623, (base_2_9239 - j_6621), 255, 214, 124, 1);
                } else {
                    if ((j_6621 as f64) < (h_6622 * 0.38)) {
                        self.f_ep_936_1(x_6623, (base_2_9239 - j_6621), c2_6618[0], c2_6618[1], c2_6618[2], 1);
                    } else {
                        self.f_ep_936_1(x_6623, (base_2_9239 - j_6621), c1_6617[0], c1_6617[1], c1_6617[2], 1);
                    }
                }
                j_6621 = j_6621 + 1;
            }
            i_6620 = i_6620 + 1;
        }
    }

    fn f_puffs_946(&self, S_6627: &R<S6>) {
        let mut a_6628: f64 = f64::NAN;
        let mut t_6629: f64 = f64::NAN;
        a_6628 = self.f_sm_879(S_6627.p_.r().getf(self.g_PT_6078.puff_.get()));
        t_6629 = S_6627.t_.get();
        if (a_6628 < 0.005) {
            return;
        }
        self.f_rail_945(34, a_6628);
        self.f_cloudPlate_944(2, ((((77 + 5) as f64) + (5.0 * self.f_sn_882((t_6629 * 0.42)))) + ((1.0 - a_6628) * 44.0)), 35, self.g_C1_6089, self.g_C2_6090);
        self.f_cloudPlate_944(1, ((((77 - 13) as f64) + (4.0 * self.f_sn_882(((t_6629 * 0.3) + 2.0)))) - ((1.0 - a_6628) * 36.0)), 43, self.g_C1_6089, self.g_C2_6090);
    }

    fn f_ep_936_3(&self, x_6569: i64, y_6570: i64, r_6571: f64, g_6572: f64, b_6573: f64, a_6574: f64) {
        self.f_put_894_2(x_6569, y_6570, (r_6571 * self.g_TI_6073.get(0)), (g_6572 * self.g_TI_6073.get(1)), (b_6573 * self.g_TI_6073.get(2)), a_6574);
    }

    fn f_put_894_9(&self, x_6233: i64, y_6234: f64, r_6235: f64, g_6236: f64, b_6237: f64, a_6238: i64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: f64 = f64::NAN;
        let mut g_2_9003: f64 = f64::NAN;
        let mut b_2_9004: f64 = f64::NAN;
        if (((((x_6233 < 0) || (y_6234 < 0.0)) || (x_6233 >= 128)) || (y_6234 >= 64.0)) || !(a_6238 > 0)) {
            return;
        }
        i_6239 = (((i32f(y_6234) | i32i(0)) * 128) + (i32i(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1) {
            a_6238 = 1;;
        }
        r_2_9002 = (if (r_6235 > 255.0) { 255.0 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255.0) { 255.0 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255.0) { 255.0 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_2_9002 - (l_g_fb_5.geti(i_6239) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_2_9003 - (l_g_fb_5.geti((i_6239 + 1)) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_2_9004 - (l_g_fb_5.geti((i_6239 + 2)) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_ep_936_4(&self, x_6569: i64, y_6570: f64, r_6571: i64, g_6572: i64, b_6573: i64, a_6574: i64) {
        self.f_put_894_9(x_6569, y_6570, ((r_6571 as f64) * self.g_TI_6073.get(0)), ((g_6572 as f64) * self.g_TI_6073.get(1)), ((b_6573 as f64) * self.g_TI_6073.get(2)), a_6574);
    }

    fn f_rods_954(&self, S_6679: &R<S6>) {
        let mut n_6680: f64 = f64::NAN;
        let mut al_6681: f64 = f64::NAN;
        let mut sl_6682: f64 = f64::NAN;
        let mut i_6683: i64 = 0;
        let mut x_6684: i64 = 0;
        let mut y_6685: i64 = 0;
        let mut y1_6686: f64 = f64::NAN;
        let mut q_6687: i64 = 0;
        let mut v_6688: f64 = f64::NAN;
        let mut w3_6689: i64 = 0;
        let mut k_6690: f64 = f64::NAN;
        let mut c_6691: [f64; 3] = <[f64; 3]>::u();
        let mut q_3_9268: i64 = 0;
        n_6680 = S_6679.p_.r().getf(self.g_PT_6078.rods_.get());
        al_6681 = self.f_sm_879(S_6679.p_.r().getf(self.g_PT_6078.all_.get()));
        sl_6682 = S_6679.slt_.get();
        w3_6689 = (if (al_6681 > 0.5) { 3 } else { 2 });
        if (n_6680 < 0.005) {
            return;
        }
        i_6683 = 0;;
        'l1: while (i_6683 < 9) {
            'c1: {
                k_6690 = (if ((i_6683 > 1) && (i_6683 < 7)) { (1.0 - al_6681) } else { 1.0 });;
                if (((i32i(i_6683) & i32i(1)) != 0) || (i_6683 > 5)) {
                    k_6690 = (k_6690 * (1.0 - sl_6682));;
                }
                if (k_6690 < 0.01) {
                    break 'c1;
                }
                x_6684 = (56 + (i_6683 * 5));;
                y1_6686 = (8.0 + ((48.0 * self.f_sm_879(self.f_cl_878(((n_6680 * 1.2) - (0.025 * (i_6683 as f64)))))) * k_6690));;
                y_6685 = 8;;
                'l2: while ((y_6685 as f64) < y1_6686) {
                    q_6687 = 0;;
                    'l3: while (q_6687 < (w3_6689 + (if (sl_6682 > 0.5) { 1 } else { 0 }))) {
                        v_6688 = self.f_sn_882((((((y_6685 as f64) - S_6679.run_.get()) * 0.62) + ((q_6687 as f64) * 1.1)) + ((i_6683 as f64) * 1.7)));;
                        c_6691 = (if (v_6688 > 0.35) { self.g_RC_6108.get(0) } else { (if (v_6688 > (-0.4)) { self.g_RC_6108.get(1) } else { self.g_RC_6108.get(2) }) });;
                        self.f_ep_936_3((x_6684 + q_6687), y_6685, (c_6691[0] + (((228.0 - c_6691[0]) * sl_6682) * 0.62)), (c_6691[1] + (((236.0 - c_6691[1]) * sl_6682) * 0.62)), (c_6691[2] + (((240.0 - c_6691[2]) * sl_6682) * 0.62)), 0.95);
                        q_6687 = q_6687 + 1;
                    }
                    y_6685 = y_6685 + 1;
                }
                if (y1_6686 < 54.0) {
                    q_3_9268 = 0;;
                    'l4: while (q_3_9268 < w3_6689) {
                        self.f_ep_936_4((x_6684 + q_3_9268), y1_6686, 255, 214, 124, 1);
                        q_3_9268 = q_3_9268 + 1;
                    }
                }
            }
            i_6683 = i_6683 + 1;
        }
    }

    fn f_darks_948(&self, S_6635: &R<S6>) {
        let mut a_6636: f64 = f64::NAN;
        let mut t_6637: f64 = f64::NAN;
        let mut k_6638: f64 = f64::NAN;
        a_6636 = self.f_sm_879(S_6635.p_.r().getf(self.g_PT_6078.dark_.get()));
        t_6637 = S_6635.t_.get();
        k_6638 = (3.0 + (5.0 * S_6635.w_.r().get(11)));
        if (a_6636 < 0.005) {
            return;
        }
        self.f_cloudPlate_944(0, ((((77 + 13) as f64) + (k_6638 * self.f_sn_882((t_6637 * (0.4 + S_6635.w_.r().get(11)))))) + ((1.0 - a_6636) * 44.0)), 18, self.g_C5_6093, self.g_C6_6094);
        self.f_cloudPlate_944(2, ((((77 - 8) as f64) + (k_6638 * self.f_sn_882(((t_6637 * (0.33 + (S_6635.w_.r().get(11) * 0.8))) + 1.0)))) - ((1.0 - a_6636) * 44.0)), 21, self.g_C5_6093, self.g_C6_6094);
    }

    fn f_greys_947(&self, S_6630: &R<S6>) {
        let mut a_6631: f64 = f64::NAN;
        let mut t_6632: f64 = f64::NAN;
        let mut f_6633: f64 = f64::NAN;
        let mut dn_6634: f64 = f64::NAN;
        let mut dn_2_9244: f64 = f64::NAN;
        a_6631 = self.f_sm_879(S_6630.p_.r().getf(self.g_PT_6078.grey_.get()));
        t_6632 = S_6630.t_.get();
        f_6633 = S_6630.w_.r().get(3);
        if (a_6631 < 0.005) {
            return;
        }
        dn_6634 = f_6633;
        self.f_cloudPlate_944(0, ((((77 + 12) as f64) + (3.0 * self.f_sn_882((t_6632 * 0.3)))) + ((1.0 - a_6631) * 44.0)), 19, self.g_C3_6091, self.g_C4_6092);
        self.f_cloudPlate_944(2, ((((77 - 9) as f64) + (4.0 * self.f_sn_882(((t_6632 * 0.24) + 1.0)))) - ((1.0 - a_6631) * 44.0)), 21, self.g_C7_6095, self.g_C8_6096);
        dn_2_9244 = self.f_sm_879(S_6630.lay_.get());;
        if (dn_2_9244 > 0.01) {
            self.f_cloudPlate_944(2, ((((77 + 10) as f64) + (5.0 * self.f_sn_882(((t_6632 * 0.21) + 3.0)))) + ((1.0 - dn_2_9244) * 44.0)), 32, self.g_C1_6089, self.g_C2_6090);
            self.f_cloudPlate_944(0, ((((77 - 11) as f64) + (4.0 * self.f_sn_882(((t_6632 * 0.27) + 5.0)))) - ((1.0 - dn_2_9244) * 44.0)), 41, self.g_C3_6091, self.g_C4_6092);
        }
    }

    fn f_bolt_960(&self, S_6733: &R<S6>) {
        let mut a_6734: f64 = f64::NAN;
        let mut i_6735: i64 = 0;
        let mut y_6736: f64 = f64::NAN;
        let mut i_2_9309: i64 = 0;
        a_6734 = self.f_sm_879(S_6733.p_.r().getf(self.g_PT_6078.bolt_.get()));
        y_6736 = ((19.0 - (34.0 * (1.0 - S_6733.zig_.get()))) - ((1.0 - a_6734) * 40.0));
        if (a_6734 < 0.005) {
            return;
        }
        self.f_bar_901(((77 + 3) as f64), y_6736, ((77 + 3) as f64), -4.0, 1.6, 1.6, 0, 0.5, f64::NAN);
        i_6735 = 0;;
        'l1: while (i_6735 < 3) {
            self.f_bar_901(((77.0 + self.g_ZIG_6114.at(i_6735)[0]) + 1.0), ((y_6736 + self.g_ZIG_6114.at(i_6735)[1]) + 1.0), ((77.0 + self.g_ZIG_6114.at((i_6735 + 1))[0]) + 1.0), ((y_6736 + self.g_ZIG_6114.at((i_6735 + 1))[1]) + 1.0), (if (i_6735 == 1) { 3.0 } else { 4.6 }), (if (i_6735 == 2) { 1.4 } else { 4.2 }), 2, 0.3, f64::NAN);
            i_6735 = i_6735 + 1;
        }
        i_2_9309 = 0;;
        'l2: while (i_2_9309 < 3) {
            self.f_bar_901((77.0 + self.g_ZIG_6114.at(i_2_9309)[0]), (y_6736 + self.g_ZIG_6114.at(i_2_9309)[1]), (77.0 + self.g_ZIG_6114.at((i_2_9309 + 1))[0]), (y_6736 + self.g_ZIG_6114.at((i_2_9309 + 1))[1]), (if (i_2_9309 == 1) { 2.6 } else { 4.2 }), (if (i_2_9309 == 2) { 1.0 } else { 3.8 }), 0, 0.86, f64::NAN);
            i_2_9309 = i_2_9309 + 1;
        }
    }

    fn f_disc_900_5(&self, x_6293: i64, y_6294: f64, r_6295: i64, m_6296: i64, v_6297: f64, rim_6298: f64) {
        let mut i_6299: i64 = 0;
        let mut j_6300: i64 = 0;
        let mut dx_6301: f64 = f64::NAN;
        let mut dy_6302: f64 = f64::NAN;
        let mut c_6303: f64 = f64::NAN;
        let mut d_6304: f64 = f64::NAN;
        let mut k_6305: f64 = f64::NAN;
        let mut l_6306: f64 = f64::NAN;
        let mut lx_6307: f64 = f64::NAN;
        let mut ly_6308: f64 = f64::NAN;
        l_6306 = (m::sqrt((((self.g_LX_5985.get() - (x_6293 as f64)) * (self.g_LX_5985.get() - (x_6293 as f64))) + ((self.g_LY_5986.get() - y_6294) * (self.g_LY_5986.get() - y_6294)))) + 0.01);
        lx_6307 = ((self.g_LX_5985.get() - (x_6293 as f64)) / l_6306);
        ly_6308 = ((self.g_LY_5986.get() - y_6294) / l_6306);
        j_6300 = i64f(m::floor(((y_6294 - (r_6295 as f64)) - 1.0)));;
        'l1: while ((j_6300 as f64) <= ((y_6294 + (r_6295 as f64)) + 1.0)) {
            i_6299 = ((x_6293 - r_6295) - 1);;
            'l2: while (i_6299 <= ((x_6293 + r_6295) + 1)) {
                'c2: {
                    dx_6301 = (((i_6299 as f64) + 0.5) - (x_6293 as f64));;
                    dy_6302 = (((j_6300 as f64) + 0.5) - y_6294);;
                    d_6304 = m::sqrt(((dx_6301 * dx_6301) + (dy_6302 * dy_6302)));;
                    c_6303 = (((r_6295 as f64) - d_6304) + 0.5);;
                    if (c_6303 <= 0.0) {
                        break 'c2;
                    }
                    k_6305 = (((dx_6301 * lx_6307) + (dy_6302 * ly_6308)) / (r_6295 as f64));;
                    self.f_metal_893(m_6296, ((v_6297 + (k_6305 * rim_6298)) + self.f_lit_895(i_6299, j_6300)));
                    self.f_put_894_2(i_6299, j_6300, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), c_6303);
                }
                i_6299 = i_6299 + 1;
            }
            j_6300 = j_6300 + 1;
        }
    }

    fn f_disc_900_6(&self, x_6293: f64, y_6294: f64, r_6295: i64, m_6296: i64, v_6297: f64, rim_6298: i64) {
        let mut i_6299: i64 = 0;
        let mut j_6300: i64 = 0;
        let mut dx_6301: f64 = f64::NAN;
        let mut dy_6302: f64 = f64::NAN;
        let mut c_6303: f64 = f64::NAN;
        let mut d_6304: f64 = f64::NAN;
        let mut k_6305: f64 = f64::NAN;
        let mut l_6306: f64 = f64::NAN;
        let mut lx_6307: f64 = f64::NAN;
        let mut ly_6308: f64 = f64::NAN;
        l_6306 = (m::sqrt((((self.g_LX_5985.get() - x_6293) * (self.g_LX_5985.get() - x_6293)) + ((self.g_LY_5986.get() - y_6294) * (self.g_LY_5986.get() - y_6294)))) + 0.01);
        lx_6307 = ((self.g_LX_5985.get() - x_6293) / l_6306);
        ly_6308 = ((self.g_LY_5986.get() - y_6294) / l_6306);
        j_6300 = i64f(m::floor(((y_6294 - (r_6295 as f64)) - 1.0)));;
        'l1: while ((j_6300 as f64) <= ((y_6294 + (r_6295 as f64)) + 1.0)) {
            i_6299 = i64f(m::floor(((x_6293 - (r_6295 as f64)) - 1.0)));;
            'l2: while ((i_6299 as f64) <= ((x_6293 + (r_6295 as f64)) + 1.0)) {
                'c2: {
                    dx_6301 = (((i_6299 as f64) + 0.5) - x_6293);;
                    dy_6302 = (((j_6300 as f64) + 0.5) - y_6294);;
                    d_6304 = m::sqrt(((dx_6301 * dx_6301) + (dy_6302 * dy_6302)));;
                    c_6303 = (((r_6295 as f64) - d_6304) + 0.5);;
                    if (c_6303 <= 0.0) {
                        break 'c2;
                    }
                    k_6305 = (((dx_6301 * lx_6307) + (dy_6302 * ly_6308)) / (r_6295 as f64));;
                    self.f_metal_893(m_6296, ((v_6297 + (k_6305 * (rim_6298 as f64))) + self.f_lit_895(i_6299, j_6300)));
                    self.f_put_894_2(i_6299, j_6300, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), c_6303);
                }
                i_6299 = i_6299 + 1;
            }
            j_6300 = j_6300 + 1;
        }
    }

    fn f_put_894_10(&self, x_6233: f64, y_6234: f64, r_6235: i64, g_6236: f64, b_6237: f64, a_6238: i64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: i64 = 0;
        let mut g_2_9003: f64 = f64::NAN;
        let mut b_2_9004: f64 = f64::NAN;
        if (((((x_6233 < 0.0) || (y_6234 < 0.0)) || (x_6233 >= 128.0)) || (y_6234 >= 64.0)) || !(a_6238 > 0)) {
            return;
        }
        i_6239 = (((i32f(y_6234) | i32i(0)) * 128) + (i32f(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1) {
            a_6238 = 1;;
        }
        r_2_9002 = (if (r_6235 > 255) { 255 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255.0) { 255.0 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255.0) { 255.0 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = (t1 + ((r_2_9002 - l_g_fb_5.geti(i_6239)) * a_6238)); l_g_fb_5.seti(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_2_9003 - (l_g_fb_5.geti((i_6239 + 1)) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_2_9004 - (l_g_fb_5.geti((i_6239 + 2)) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_put_894_11(&self, x_6233: f64, y_6234: f64, r_6235: i64, g_6236: f64, b_6237: i64, a_6238: f64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: i64 = 0;
        let mut g_2_9003: f64 = f64::NAN;
        let mut b_2_9004: i64 = 0;
        if (((((x_6233 < 0.0) || (y_6234 < 0.0)) || (x_6233 >= 128.0)) || (y_6234 >= 64.0)) || !(a_6238 > 0.0)) {
            return;
        }
        i_6239 = (((i32f(y_6234) | i32i(0)) * 128) + (i32f(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1.0) {
            a_6238 = 1.0;;
        }
        r_2_9002 = (if (r_6235 > 255) { 255 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255.0) { 255.0 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255) { 255 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((r_2_9002 - l_g_fb_5.geti(i_6239)) as f64) * a_6238)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_2_9003 - (l_g_fb_5.geti((i_6239 + 1)) as f64)) * a_6238)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((b_2_9004 - l_g_fb_5.geti((i_6239 + 2))) as f64) * a_6238)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_spark_961(&self, S_6737: &R<S6>) {
        let l_g_H1_6044 = self.g_H1_6044.sl();
        let mut a_6738: f64 = f64::NAN;
        let mut x_6739: i64 = 0;
        let mut y_6740: f64 = f64::NAN;
        let mut i_6741: i64 = 0;
        let mut u_6742: f64 = f64::NAN;
        let mut t_6743: f64 = f64::NAN;
        let mut r_6744: f64 = f64::NAN;
        let mut i_2_9310: i64 = 0;
        let mut t_3_9312: f64 = f64::NAN;
        a_6738 = self.f_sm_879(S_6737.p_.r().getf(self.g_PT_6078.spark_.get()));
        x_6739 = 90;
        y_6740 = (45.0 + ((1.0 - a_6738) * 20.0));
        if (a_6738 < 0.005) {
            return;
        }
        self.f_disc_900_5(x_6739, y_6740, 6, 4, 0.5, 0.3);
        i_6741 = 0;;
        'l1: while (i_6741 < 6) {
            t_6743 = ((((i_6741 as f64) * 6.283185307179586) / 6.0) + (S_6737.t_.get() * 3.0));;
            self.f_disc_900_6(((x_6739 as f64) + (3.6 * m::cos(t_6743))), (y_6740 + (3.6 * m::sin(t_6743))), 1, 3, 0.3, 0);
            i_6741 = i_6741 + 1;
        }
        self.f_disc_900_4(x_6739, y_6740, 1.6, 0, 0.8, 0.2);
        self.f_bar_901(((x_6739 - 9) as f64), (y_6740 + 7.0), ((x_6739 - 5) as f64), (y_6740 + 3.0), 2.6, 2.6, 2, 0.5, f64::NAN);
        if (a_6738 > 0.8) {
            i_2_9310 = 0;;
            'l2: while (i_2_9310 < 7) {
                u_6742 = (((S_6737.t_.get() * 1.7) + l_g_H1_6044.get((i_2_9310 + 20))) % 1.0);;
                r_6744 = (3.0 + (u_6742 * 15.0));;
                t_3_9312 = (2.75 + (l_g_H1_6044.get((i_2_9310 + 60)) * 0.8));;
                self.f_put_894_10((((x_6739 - 6) as f64) + (r_6744 * m::cos(t_3_9312))), (((y_6740 + 3.0) - ((r_6744 * m::sin(t_3_9312)) * 0.8)) + ((u_6742 * u_6742) * 9.0)), 255, (230.0 - (u_6742 * 110.0)), (130.0 - (u_6742 * 100.0)), 1);
                self.f_put_894_11((((x_6739 - 5) as f64) + (r_6744 * m::cos(t_3_9312))), (((y_6740 + 3.0) - ((r_6744 * m::sin(t_3_9312)) * 0.8)) + ((u_6742 * u_6742) * 9.0)), 255, (190.0 - (u_6742 * 90.0)), 90, (1.0 - (u_6742 * 0.6)));
                i_2_9310 = i_2_9310 + 1;
            }
        }
    }

    fn f_crest_949(&self, s_6639: f64) -> f64 {
        let mut s_2_9245: f64 = f64::NAN;
        s_2_9245 = m::abs(self.f_sn_882(s_6639));;
        return (1.0 - ((2.0 * m::sqrt(s_2_9245)) * (1.25 - (0.25 * s_2_9245))));
    }

    fn f_seaY_950_0(&self, S_6640: &R<S6>, i_6641: i64, x_6642: i64) -> f64 {
        let mut P_6643: Ta<f64> = <Ta<f64>>::u();
        let mut hi_6644: f64 = f64::NAN;
        let mut wi_6645: f64 = f64::NAN;
        let mut am_6646: f64 = f64::NAN;
        P_6643 = S_6640.p_.get();
        hi_6644 = self.f_sm_879(P_6643.getf(self.g_PT_6078.high_.get()));
        wi_6645 = self.f_sm_879(P_6643.getf(self.g_PT_6078.wild_.get()));
        am_6646 = ((2.3 + (1.2 * hi_6644)) + (1.9 * wi_6645));
        return ((((41.0 + ((i_6641 as f64) * 4.2)) - (5.0 * hi_6644)) + ((1.0 - self.f_sm_879(P_6643.getf(self.g_PT_6078.sea_.get()))) * 26.0)) - ((am_6646 * (if (i_6641 == 1) { 0.9 } else { 1.0 })) * self.f_crest_949(((((x_6642 as f64) * (0.135 - (0.02 * wi_6645))) + (S_6640.sea_.get() * (if ((i32i(i_6641) & i32i(1)) != 0) { (-0.5) } else { 0.62 }))) + ((i_6641 as f64) * 1.9)))));
    }

    fn f_sea_951(&self, S_6647: &R<S6>, i_6648: i64) {
        let mut x_6649: i64 = 0;
        let mut c_6650: [f64; 3] = <[f64; 3]>::u();
        let mut w0_6651: f64 = f64::NAN;
        c_6650 = self.g_SEAC_6103.get(i_6648);
        w0_6651 = (1.0 - (0.28 * S_6647.p_.r().getf(self.g_PT_6078.wild_.get())));
        if (S_6647.p_.r().getf(self.g_PT_6078.sea_.get()) < 0.005) {
            return;
        }
        x_6649 = 54;;
        'l1: while (x_6649 < 100) {
            self.f_strip_942(x_6649, self.f_seaY_950_0(&S_6647, i_6648, x_6649), (c_6650[0] * w0_6651), (c_6650[1] * w0_6651), (c_6650[2] * w0_6651), 1.0);
            x_6649 = x_6649 + 1;
        }
    }

    fn f_seaY_950_1(&self, S_6640: &R<S6>, i_6641: i64, x_6642: f64) -> f64 {
        let mut P_6643: Ta<f64> = <Ta<f64>>::u();
        let mut hi_6644: f64 = f64::NAN;
        let mut wi_6645: f64 = f64::NAN;
        let mut am_6646: f64 = f64::NAN;
        P_6643 = S_6640.p_.get();
        hi_6644 = self.f_sm_879(P_6643.getf(self.g_PT_6078.high_.get()));
        wi_6645 = self.f_sm_879(P_6643.getf(self.g_PT_6078.wild_.get()));
        am_6646 = ((2.3 + (1.2 * hi_6644)) + (1.9 * wi_6645));
        return ((((41.0 + ((i_6641 as f64) * 4.2)) - (5.0 * hi_6644)) + ((1.0 - self.f_sm_879(P_6643.getf(self.g_PT_6078.sea_.get()))) * 26.0)) - ((am_6646 * (if (i_6641 == 1) { 0.9 } else { 1.0 })) * self.f_crest_949((((x_6642 * (0.135 - (0.02 * wi_6645))) + (S_6640.sea_.get() * (if ((i32i(i_6641) & i32i(1)) != 0) { (-0.5) } else { 0.62 }))) + ((i_6641 as f64) * 1.9)))));
    }

    fn f_vessel_952(&self, S_6652: &R<S6>, ark_6653: bool) {
        let mut a_6654: f64 = f64::NAN;
        let mut wi_6655: f64 = f64::NAN;
        let mut t_6656: f64 = f64::NAN;
        let mut X_6657: f64 = f64::NAN;
        let mut Y_6658: f64 = f64::NAN;
        let mut an_6659: f64 = f64::NAN;
        let mut c_6660: f64 = f64::NAN;
        let mut s_6661: f64 = f64::NAN;
        let mut i_6662: i64 = 0;
        let mut j_6663: i64 = 0;
        let mut u_6664: f64 = f64::NAN;
        let mut v_6665: f64 = f64::NAN;
        let mut r_6666: f64 = f64::NAN;
        let mut g_6667: f64 = f64::NAN;
        let mut b_6668: f64 = f64::NAN;
        let mut q_6669: f64 = f64::NAN;
        let mut k_6670: f64 = f64::NAN;
        let mut rf_6671: f64 = f64::NAN;
        let mut Y_2_9246: f64 = f64::NAN;
        let mut i_2_9247: i64 = 0;
        let mut u_2_9248: f64 = f64::NAN;
        let mut v_2_9250: f64 = f64::NAN;
        let mut q_2_9252: i64 = 0;
        let mut q_3_9253: f64 = f64::NAN;
        let mut q_4_9254: i64 = 0;
        let mut q_5_9255: f64 = f64::NAN;
        let mut q_6_9256: f64 = f64::NAN;
        a_6654 = self.f_sm_879(S_6652.p_.r().getf((if ark_6653 { self.g_PT_6078.ark_.get() } else { self.g_PT_6078.ship_.get() })));
        wi_6655 = self.f_sm_879(S_6652.p_.r().getf(self.g_PT_6078.wild_.get()));
        t_6656 = S_6652.sea_.get();
        X_6657 = ((77.0 + (if ark_6653 { 0.0 } else { (4.0 * (1.0 - wi_6655)) })) + ((1.0 - a_6654) * ((if ark_6653 { 46 } else { (-46) }) as f64)));
        if (a_6654 < 0.005) {
            return;
        }
        Y_6658 = 0.0;;
        i_6662 = (-10);;
        'l1: while (i_6662 <= 10) {
            Y_6658 = (Y_6658 + ((self.f_seaY_950_1(&S_6652, 0, (X_6657 + (i_6662 as f64))) + self.f_seaY_950_1(&S_6652, 1, (X_6657 + (i_6662 as f64)))) / 12.0));;
            i_6662 = (i_6662 + 4);;
        }
        Y_2_9246 = ((((40.0 - (5.0 * self.f_sm_879(S_6652.p_.r().getf(self.g_PT_6078.high_.get())))) + (1.2 * wi_6655)) + (((Y_6658 - 43.1) + (5.0 * self.f_sm_879(S_6652.p_.r().getf(self.g_PT_6078.high_.get())))) * (1.0 + (0.5 * wi_6655)))) + ((if ark_6653 { 1.4 } else { (0.9 + (1.8 * wi_6655)) }) * self.f_sn_882((t_6656 * 1.1))));;
        an_6659 = (if ark_6653 { (0.13 * self.f_sn_882(((t_6656 * 0.9) + 1.0))) } else { ((0.17 + (0.07 * self.f_sn_882(((t_6656 * 1.1) + 1.2)))) + (wi_6655 * ((-0.17) + (0.4 * self.f_sn_882(((t_6656 * 1.1) + 1.2)))))) });;
        c_6660 = m::cos(an_6659);;
        s_6661 = m::sin(an_6659);;
        rf_6671 = (wi_6655 * 3.0);;
        self.f_bar_901(X_6657, (Y_2_9246 + 2.0), X_6657, 60.0, 2.0, 2.0, 0, 0.4, f64::NAN);
        j_6663 = i64f(m::floor((Y_2_9246 - 27.0)));;
        'l2: while (((j_6663 as f64) < (Y_2_9246 + 11.0)) && (j_6663 < 54)) {
            i_2_9247 = i64f(m::floor((X_6657 - 21.0)));;
            'l3: while ((i_2_9247 as f64) < (X_6657 + 21.0)) {
                'c3: {
                    if (((i_2_9247 < 54) || (i_2_9247 > 99)) || (j_6663 < 8)) {
                        break 'c3;
                    }
                    u_6664 = (((i_2_9247 as f64) + 0.5) - X_6657);;
                    v_6665 = (((j_6663 as f64) + 0.5) - Y_2_9246);;
                    q_6669 = ((u_6664 * c_6660) + (v_6665 * s_6661));;
                    v_2_9250 = ((v_6665 * c_6660) - (u_6664 * s_6661));;
                    u_2_9248 = q_6669;;
                    r_6666 = -1.0;;
                    k_6670 = m::abs(u_2_9248);;
                    if ark_6653 {
                        if (((v_2_9250 > ((-3.4) - (if (k_6670 > 12.0) { ((k_6670 - 12.0) * 0.7) } else { 0.0 }))) && (v_2_9250 < 6.0)) && (k_6670 < (17.0 - (if (v_2_9250 > 1.0) { ((v_2_9250 - 1.0) * 1.7) } else { 0.0 })))) {
                            q_2_9252 = (if (v_2_9250 < -2.0) { 0 } else { (if (v_2_9250 < 1.4) { 1 } else { (if (v_2_9250 < 2.4) { 3 } else { 2 }) }) });;
                            r_6666 = (vg(&([255.0, 255.0, 236.0, 150.0]), q_2_9252) * self.g_TI_6073.get(0));;
                            g_6667 = (vg(&([232.0, 186.0, 140.0, 74.0]), q_2_9252) * self.g_TI_6073.get(1));;
                            b_6668 = (vg(&([150.0, 84.0, 72.0, 52.0]), q_2_9252) * self.g_TI_6073.get(2));;
                        } else {
                            if (((v_2_9250 >= -11.0) && (v_2_9250 <= -3.0)) && (k_6670 < 9.0)) {
                                q_3_9253 = (if (u_2_9248 > 5.0) { 0.84 } else { 1.0 });;
                                r_6666 = ((255.0 * q_3_9253) * self.g_TI_6073.get(0));;
                                g_6667 = ((238.0 * q_3_9253) * self.g_TI_6073.get(1));;
                                b_6668 = ((206.0 * q_3_9253) * self.g_TI_6073.get(2));;
                            } else {
                                if (((v_2_9250 < -10.0) && (v_2_9250 > (-18.5))) && (k_6670 < (13.0 - ((-10.0 - v_2_9250) * 1.5)))) {
                                    q_4_9254 = (if (v_2_9250 > (-11.6)) { 2 } else { (if (u_2_9248 > ((v_2_9250 + 18.5) * 0.5)) { 0 } else { 1 }) });;
                                    r_6666 = (((if (q_4_9254 == 2) { 255 } else { (if (q_4_9254 != 0) { 240 } else { 206 }) }) as f64) * self.g_TI_6073.get(0));;
                                    g_6667 = (((if (q_4_9254 == 2) { 214 } else { (if (q_4_9254 != 0) { 104 } else { 74 }) }) as f64) * self.g_TI_6073.get(1));;
                                    b_6668 = (((if (q_4_9254 == 2) { 124 } else { (if (q_4_9254 != 0) { 80 } else { 66 }) }) as f64) * self.g_TI_6073.get(2));;
                                }
                            }
                        }
                    } else {
                        if (((v_2_9250 > ((-2.5) - (if (k_6670 > 9.0) { ((k_6670 - 9.0) * 0.5) } else { 0.0 }))) && (v_2_9250 < 5.0)) && (k_6670 < (14.0 - (if (v_2_9250 > 0.0) { (v_2_9250 * 1.1) } else { 0.0 })))) {
                            q_5_9255 = (if (v_2_9250 < (-0.9)) { 0.84 } else { (if (v_2_9250 > 2.0) { 0.4 } else { 0.6 }) });;
                            self.f_metal_893((if (v_2_9250 < (-0.9)) { 0 } else { 2 }), q_5_9255);
                            r_6666 = self.g_CO_6001.get(0);;
                            g_6667 = self.g_CO_6001.get(1);;
                            b_6668 = self.g_CO_6001.get(2);;
                        } else {
                            if (((k_6670 < 0.9) && (v_2_9250 < 0.0)) && (v_2_9250 > -24.0)) {
                                self.f_metal_893(0, 0.5);
                                r_6666 = self.g_CO_6001.get(0);;
                                g_6667 = self.g_CO_6001.get(1);;
                                b_6668 = self.g_CO_6001.get(2);;
                            } else {
                                if ((((v_2_9250 > (-22.0 + (rf_6671 * 2.0))) && (v_2_9250 < -4.0)) && (u_2_9248 > 1.2)) && (u_2_9248 < (2.2 + (((v_2_9250 + 23.0) - (rf_6671 * 2.0)) * 0.56)))) {
                                    q_6_9256 = (if (u_2_9248 > (1.2 + (((v_2_9250 + 22.0) - (rf_6671 * 2.0)) * 0.4))) { 1.0 } else { 0.88 });;
                                    r_6666 = ((255.0 * q_6_9256) * self.g_TI_6073.get(0));;
                                    g_6667 = ((246.0 * q_6_9256) * self.g_TI_6073.get(1));;
                                    b_6668 = ((222.0 * q_6_9256) * self.g_TI_6073.get(2));;
                                } else {
                                    if ((((v_2_9250 > (-20.0 + (rf_6671 * 2.0))) && (v_2_9250 < -4.0)) && (u_2_9248 < (-1.2))) && (u_2_9248 > ((-1.6) - (((v_2_9250 + 20.0) - (rf_6671 * 2.0)) * 0.62)))) {
                                        r_6666 = (236.0 * self.g_TI_6073.get(0));;
                                        g_6667 = (92.0 * self.g_TI_6073.get(1));;
                                        b_6668 = (84.0 * self.g_TI_6073.get(2));;
                                        if (u_2_9248 < ((-1.2) - (((v_2_9250 + 20.0) - (rf_6671 * 2.0)) * 0.4))) {
                                            r_6666 = (r_6666 * 0.84);;
                                            g_6667 = (g_6667 * 0.84);;
                                            b_6668 = (b_6668 * 0.84);;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if (r_6666 >= 0.0) {
                        self.f_put_894_3(i_2_9247, j_6663, r_6666, g_6667, b_6668, 1);
                    }
                }
                i_2_9247 = i_2_9247 + 1;
            }
            j_6663 = j_6663 + 1;
        }
    }

    fn f_mill_955(&self, S_6692: &R<S6>) {
        let mut a_6693: f64 = f64::NAN;
        let mut x_6694: f64 = f64::NAN;
        let mut y_6695: f64 = f64::NAN;
        let mut i_6696: i64 = 0;
        let mut t_6697: f64 = f64::NAN;
        let mut c_6698: f64 = f64::NAN;
        let mut s_6699: f64 = f64::NAN;
        let mut i_2_9271: i64 = 0;
        let mut t_3_9273: f64 = f64::NAN;
        a_6693 = self.f_sm_879(S_6692.p_.r().getf(self.g_PT_6078.mill_.get()));
        x_6694 = (77.0 - (7.0 * S_6692.slt_.get()));
        y_6695 = ((42.0 - (2.0 * S_6692.slt_.get())) + ((1.0 - a_6693) * 24.0));
        if (a_6693 < 0.005) {
            return;
        }
        self.f_bar_901((x_6694 - 24.0), y_6695, (x_6694 + 24.0), y_6695, 1.8, 1.8, 0, 0.45, f64::NAN);
        i_6696 = 0;;
        'l1: while (i_6696 < 8) {
            t_6697 = ((((i_6696 as f64) * 6.283185307179586) / 8.0) + S_6692.mil_.get());;
            c_6698 = m::cos(t_6697);;
            s_6699 = m::sin(t_6697);;
            self.f_bar_901(x_6694, y_6695, (x_6694 + (9.0 * c_6698)), (y_6695 + (9.0 * s_6699)), 1.8, 1.8, 0, 0.8, f64::NAN);
            self.f_bar_901(((x_6694 + (8.6 * c_6698)) + (1.8 * s_6699)), ((y_6695 + (8.6 * s_6699)) - (1.8 * c_6698)), ((x_6694 + (8.6 * c_6698)) - (1.8 * s_6699)), ((y_6695 + (8.6 * s_6699)) + (1.8 * c_6698)), 3.0, 3.0, 0, 0.66, f64::NAN);
            i_6696 = i_6696 + 1;
        }
        self.f_disc_900_2(x_6694, y_6695, 3.4, 0, 0.68, 0.2);
        self.f_disc_900_2(x_6694, y_6695, 1.5, 6, 0.5, 0.4);
        if (S_6692.slt_.get() > 0.5) {
            i_2_9271 = 0;;
            'l2: while (i_2_9271 < 3) {
                t_3_9273 = (((vg(&([0.0, 2.0, 5.0]), i_2_9271) * 6.283185307179586) / 8.0) + S_6692.mil_.get());;
                self.f_disc_900_2((x_6694 + (8.6 * m::cos(t_3_9273))), (y_6695 + (8.6 * m::sin(t_3_9273))), 2.4, 4, 0.58, 0.3);
                i_2_9271 = i_2_9271 + 1;
            }
        }
    }

    fn f_slush_956(&self, S_6700: &R<S6>) {
        let mut x_6701: i64 = 0;
        let mut a_6702: f64 = f64::NAN;
        let mut y_6703: f64 = f64::NAN;
        a_6702 = self.f_sm_879(S_6700.slt_.get());
        if (a_6702 < 0.005) {
            return;
        }
        x_6701 = 54;;
        'l1: while (x_6701 < 100) {
            y_6703 = (((47.0 - (2.2 * self.f_sn_882((((x_6701 as f64) * 0.21) + 1.0)))) - (1.3 * self.f_sn_882(((x_6701 as f64) * 0.53)))) + ((1.0 - a_6702) * 16.0));;
            self.f_strip_942(x_6701, y_6703, 206.0, 220.0, 226.0, 0.86);
            if (((x_6701 * 7) % 5) < 2) {
                self.f_ep_936_4(x_6701, (y_6703 + 2.0), 246, 250, 252, 1);
            }
            x_6701 = x_6701 + 1;
        }
    }

    fn f_put_894_12(&self, x_6233: f64, y_6234: i64, r_6235: f64, g_6236: f64, b_6237: f64, a_6238: i64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: f64 = f64::NAN;
        let mut g_2_9003: f64 = f64::NAN;
        let mut b_2_9004: f64 = f64::NAN;
        if (((((x_6233 < 0.0) || (y_6234 < 0)) || (x_6233 >= 128.0)) || (y_6234 >= 64)) || !(a_6238 > 0)) {
            return;
        }
        i_6239 = (((i32i(y_6234) | i32i(0)) * 128) + (i32f(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1) {
            a_6238 = 1;;
        }
        r_2_9002 = (if (r_6235 > 255.0) { 255.0 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255.0) { 255.0 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255.0) { 255.0 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_2_9002 - (l_g_fb_5.geti(i_6239) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_2_9003 - (l_g_fb_5.geti((i_6239 + 1)) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_2_9004 - (l_g_fb_5.geti((i_6239 + 2)) as f64)) * (a_6238 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_ep_936_5(&self, x_6569: i64, y_6570: f64, r_6571: i64, g_6572: i64, b_6573: i64, a_6574: f64) {
        self.f_put_894_6(x_6569, y_6570, ((r_6571 as f64) * self.g_TI_6073.get(0)), ((g_6572 as f64) * self.g_TI_6073.get(1)), ((b_6573 as f64) * self.g_TI_6073.get(2)), a_6574);
    }

    fn f_hailWorks_957(&self, S_6704: &R<S6>) {
        let mut a_6705: f64 = f64::NAN;
        let mut f_6706: i64 = 0;
        let mut x_6707: i64 = 0;
        let mut y_6708: i64 = 0;
        let mut i_6709: i64 = 0;
        let mut u_6710: f64 = f64::NAN;
        let mut q_6711: f64 = f64::NAN;
        let mut X_6712: f64 = f64::NAN;
        let mut Y_6713: f64 = f64::NAN;
        let mut n_6714: i64 = 0;
        let mut o_6715: f64 = f64::NAN;
        let mut e_6716: f64 = f64::NAN;
        let mut o_2_9277: f64 = f64::NAN;
        let mut X_3_9279: f64 = f64::NAN;
        let mut y_2_9280: f64 = f64::NAN;
        let mut x_3_9283: i64 = 0;
        let mut x_4_9284: f64 = f64::NAN;
        let mut u_3_9286: f64 = f64::NAN;
        let mut i_2_9287: i64 = 0;
        let mut i_4_9289: i64 = 0;
        let mut q_3_9291: f64 = f64::NAN;
        let mut q_4_9292: f64 = f64::NAN;
        let mut q_5_9293: f64 = f64::NAN;
        let mut q_6_9294: f64 = f64::NAN;
        let mut q_7_9295: f64 = f64::NAN;
        a_6705 = self.f_sm_879(S_6704.p_.r().getf(self.g_PT_6078.hail_.get()));
        f_6706 = (if ((S_6704.p_.r().getf(self.g_PT_6078.hail_.get()) > 0.34) || (S_6704.w_.r().get(7) > 0.3)) { 1 } else { 0 });
        o_6715 = ((1.0 - a_6705) * 0.0);
        if (a_6705 < 0.005) {
            return;
        }
        e_6716 = self.f_cl_878(self.f_sm_879(S_6704.big_.get()));;
        if (e_6716 > 0.005) {
            o_2_9277 = ((1.0 - e_6716) * 46.0);;
            X_6712 = (92.0 + (o_2_9277 * 0.5));;
            y_6708 = 14;;
            'l1: while (y_6708 < 52) {
                x_6707 = 0;;
                'l2: while (x_6707 < 6) {
                    u_6710 = self.f_sn_882(((((y_6708 as f64) + (S_6704.run_.get() * 0.5)) * 0.9) + ((x_6707 as f64) * 0.75)));;
                    self.f_metal_893(0, (if (u_6710 > 0.3) { 0.82 } else { (if (u_6710 > (-0.3)) { 0.52 } else { 0.3 }) }));
                    self.f_put_894_12((X_6712 + (x_6707 as f64)), y_6708, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), 1);
                    x_6707 = x_6707 + 1;
                }
                y_6708 = y_6708 + 1;
            }
            self.f_bar_901((71.0 + o_2_9277), 16.5, (93.0 + o_2_9277), 13.5, 1.8, 1.8, 0, 0.7, f64::NAN);
            y_2_9280 = (42.0 + (o_2_9277 * 0.5));;
            i_6709 = (-12);;
            'l3: while (i_6709 <= 12) {
                q_6711 = m::sqrt((1.0 - (((i_6709 * i_6709) as f64) / 150.0)));;
                x_3_9283 = 0;;
                'l4: while ((x_3_9283 as f64) < (8.0 + (2.0 * q_6711))) {
                    self.f_ep_936_4((71 + i_6709), (y_2_9280 + (x_3_9283 as f64)), (if ((x_3_9283 == 0) || ((x_3_9283 as f64) > (6.4 + (2.0 * q_6711)))) { 255 } else { 222 }), (if ((x_3_9283 == 0) || ((x_3_9283 as f64) > (6.4 + (2.0 * q_6711)))) { 214 } else { 66 }), (if ((x_3_9283 == 0) || ((x_3_9283 as f64) > (6.4 + (2.0 * q_6711)))) { 124 } else { 72 }), 1);
                    x_3_9283 = x_3_9283 + 1;
                }
                x_4_9284 = ((-2.4) * q_6711);;
                'l5: while (x_4_9284 < (2.4 * q_6711)) {
                    self.f_ep_936_4((71 + i_6709), (y_2_9280 + x_4_9284), 255, 248, 228, 1);
                    x_4_9284 = x_4_9284 + 1.0;
                }
                i_6709 = i_6709 + 1;
            }
            if (S_6704.hit_.get() > 0.05) {
                i_2_9287 = (-9);;
                'l6: while (i_2_9287 < 10) {
                    self.f_ep_936_5((71 + i_2_9287), (y_2_9280 - 1.0), 255, 220, 150, S_6704.hit_.get());
                    i_2_9287 = i_2_9287 + 1;
                }
            }
        }
        n_6714 = (if (e_6716 > 0.5) { 8 } else { 5 });;
        i_4_9289 = 0;;
        'l7: while (i_4_9289 < n_6714) {
            'c7: {
                u_3_9286 = ((S_6704.bal_.get() + ((i_4_9289 as f64) / (n_6714 as f64))) % 1.0);;
                if (e_6716 <= 0.5) {
                    X_3_9279 = vg(&([84.0, 95.0, 88.0, 92.0, 80.0]), i_4_9289);;
                    q_3_9291 = (u_3_9286 * 1.05);;
                    if (q_3_9291 > 1.0) {
                        break 'c7;
                    }
                    Y_6713 = (4.0 + ((52.0 * q_3_9291) * q_3_9291));;
                } else {
                    if (u_3_9286 < 0.3) {
                        X_3_9279 = 91.0;;
                        Y_6713 = (50.0 - ((u_3_9286 / 0.3) * 39.0));;
                    } else {
                        if (u_3_9286 < 0.5) {
                            q_4_9292 = ((u_3_9286 - 0.3) / 0.2);;
                            X_3_9279 = (91.0 - (q_4_9292 * 20.0));;
                            Y_6713 = (10.5 + (q_4_9292 * 3.0));;
                        } else {
                            if (u_3_9286 < 0.64) {
                                q_5_9293 = ((u_3_9286 - 0.5) / 0.14);;
                                X_3_9279 = (71.0 - q_5_9293);;
                                Y_6713 = (13.5 + ((26.0 * q_5_9293) * q_5_9293));;
                            } else {
                                if (u_3_9286 < 0.82) {
                                    q_6_9294 = ((u_3_9286 - 0.64) / 0.18);;
                                    X_3_9279 = (70.0 + (q_6_9294 * 8.0));;
                                    Y_6713 = (39.5 - ((60.0 * q_6_9294) * (1.0 - q_6_9294)));;
                                } else {
                                    q_7_9295 = ((u_3_9286 - 0.82) / 0.18);;
                                    X_3_9279 = (78.0 + (q_7_9295 * 13.0));;
                                    Y_6713 = ((39.5 + (11.0 * q_7_9295)) - ((26.0 * q_7_9295) * (1.0 - q_7_9295)));;
                                }
                            }
                        }
                    }
                }
                self.f_disc_900_2(X_3_9279, Y_6713, 2.5, 4, 0.74, 0.3);
            }
            i_4_9289 = i_4_9289 + 1;
        }
    }

    fn f_flakeArm_959(&self, x_6727: f64, y_6728: f64, u_6729: f64, v_6730: f64) {
        let mut i_6731: i64 = 0;
        let mut q_6732: f64 = f64::NAN;
        i_6731 = (-10);;
        'l1: while (i_6731 <= 10) {
            q_6732 = ((i_6731 as f64) / 10.0);;
            self.f_ep_936_0((x_6727 + (u_6729 * q_6732)), (y_6728 + (v_6730 * q_6732)), 255, 255, 255, 1);
            self.f_ep_936_0(((x_6727 + (u_6729 * q_6732)) + 0.5), (y_6728 + (v_6730 * q_6732)), 255, 255, 255, 1);
            i_6731 = i_6731 + 1;
        }
    }

    fn f_flakes_958(&self, S_6717: &R<S6>) {
        let mut a_6718: f64 = f64::NAN;
        let mut i_6719: i64 = 0;
        let mut t_6720: f64 = f64::NAN;
        let mut x_6721: f64 = f64::NAN;
        let mut y_6722: f64 = f64::NAN;
        let mut k_6723: i64 = 0;
        let mut j_6724: i64 = 0;
        let mut y0_6725: f64 = f64::NAN;
        let mut c_6726: f64 = f64::NAN;
        let mut i_2_9297: i64 = 0;
        let mut t_3_9299: f64 = f64::NAN;
        let mut k_3_9301: i64 = 0;
        let mut x_3_9303: f64 = f64::NAN;
        let mut y_3_9305: f64 = f64::NAN;
        a_6718 = self.f_sm_879(S_6717.p_.r().getf(self.g_PT_6078.flake_.get()));
        y0_6725 = (25.0 - ((1.0 - a_6718) * 48.0));
        if (a_6718 < 0.005) {
            return;
        }
        self.f_bar_901(77.0, y0_6725, 77.0, 0.0, 1.4, 1.4, 4, 0.55, f64::NAN);
        i_6719 = 0;;
        'l1: while (i_6719 < 5) {
            t_6720 = ((((i_6719 as f64) * 6.283185307179586) / 5.0) + (S_6717.t_.get() * 0.22));;
            k_6723 = (if ((i32i(i_6719) & i32i(1)) != 0) { 10 } else { 14 });;
            x_6721 = (77.0 + ((k_6723 as f64) * m::cos(t_6720)));;
            y_6722 = (y0_6725 + (((k_6723 as f64) * m::sin(t_6720)) * 0.92));;
            self.f_bar_901(77.0, y0_6725, x_6721, y_6722, 1.0, 1.0, 4, 0.6, f64::NAN);
            i_6719 = i_6719 + 1;
        }
        i_2_9297 = 0;;
        'l2: while (i_2_9297 < 5) {
            t_3_9299 = ((((i_2_9297 as f64) * 6.283185307179586) / 5.0) + (S_6717.t_.get() * 0.22));;
            k_3_9301 = (if ((i32i(i_2_9297) & i32i(1)) != 0) { 10 } else { 14 });;
            x_3_9303 = (77.0 + ((k_3_9301 as f64) * m::cos(t_3_9299)));;
            y_3_9305 = (y0_6725 + (((k_3_9301 as f64) * m::sin(t_3_9299)) * 0.92));;
            j_6724 = 0;;
            'l3: while (j_6724 < 3) {
                c_6726 = (((((j_6724 as f64) * std::f64::consts::PI) / 3.0) - (S_6717.t_.get() * 0.3)) + (i_2_9297 as f64));;
                self.f_flakeArm_959(x_3_9303, y_3_9305, (m::cos(c_6726) * 5.0), (m::sin(c_6726) * 5.0));
                j_6724 = j_6724 + 1;
            }
            self.f_ep_936_0(x_3_9303, y_3_9305, 150, 196, 240, 1);
            i_2_9297 = i_2_9297 + 1;
        }
        self.f_disc_900_4(77, y0_6725, 2.4, 0, 0.72, 0.2);
    }

    fn f_disc_900_7(&self, x_6293: f64, y_6294: f64, r_6295: i64, m_6296: i64, v_6297: f64, rim_6298: f64) {
        let mut i_6299: i64 = 0;
        let mut j_6300: i64 = 0;
        let mut dx_6301: f64 = f64::NAN;
        let mut dy_6302: f64 = f64::NAN;
        let mut c_6303: f64 = f64::NAN;
        let mut d_6304: f64 = f64::NAN;
        let mut k_6305: f64 = f64::NAN;
        let mut l_6306: f64 = f64::NAN;
        let mut lx_6307: f64 = f64::NAN;
        let mut ly_6308: f64 = f64::NAN;
        l_6306 = (m::sqrt((((self.g_LX_5985.get() - x_6293) * (self.g_LX_5985.get() - x_6293)) + ((self.g_LY_5986.get() - y_6294) * (self.g_LY_5986.get() - y_6294)))) + 0.01);
        lx_6307 = ((self.g_LX_5985.get() - x_6293) / l_6306);
        ly_6308 = ((self.g_LY_5986.get() - y_6294) / l_6306);
        j_6300 = i64f(m::floor(((y_6294 - (r_6295 as f64)) - 1.0)));;
        'l1: while ((j_6300 as f64) <= ((y_6294 + (r_6295 as f64)) + 1.0)) {
            i_6299 = i64f(m::floor(((x_6293 - (r_6295 as f64)) - 1.0)));;
            'l2: while ((i_6299 as f64) <= ((x_6293 + (r_6295 as f64)) + 1.0)) {
                'c2: {
                    dx_6301 = (((i_6299 as f64) + 0.5) - x_6293);;
                    dy_6302 = (((j_6300 as f64) + 0.5) - y_6294);;
                    d_6304 = m::sqrt(((dx_6301 * dx_6301) + (dy_6302 * dy_6302)));;
                    c_6303 = (((r_6295 as f64) - d_6304) + 0.5);;
                    if (c_6303 <= 0.0) {
                        break 'c2;
                    }
                    k_6305 = (((dx_6301 * lx_6307) + (dy_6302 * ly_6308)) / (r_6295 as f64));;
                    self.f_metal_893(m_6296, ((v_6297 + (k_6305 * rim_6298)) + self.f_lit_895(i_6299, j_6300)));
                    self.f_put_894_2(i_6299, j_6300, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), c_6303);
                }
                i_6299 = i_6299 + 1;
            }
            j_6300 = j_6300 + 1;
        }
    }

    fn f_put_894_13(&self, x_6233: f64, y_6234: i64, r_6235: f64, g_6236: f64, b_6237: f64, a_6238: f64) {
        let l_g_STM_6069 = self.g_STM_6069.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6238 = a_6238;
        let mut i_6239: i64 = 0;
        let mut r_2_9002: f64 = f64::NAN;
        let mut g_2_9003: f64 = f64::NAN;
        let mut b_2_9004: f64 = f64::NAN;
        if (((((x_6233 < 0.0) || (y_6234 < 0)) || (x_6233 >= 128.0)) || (y_6234 >= 64)) || !(a_6238 > 0.0)) {
            return;
        }
        i_6239 = (((i32i(y_6234) | i32i(0)) * 128) + (i32f(x_6233) | i32i(0)));
        if (self.g_CLP_6074.get() && !(l_g_STM_6069.geti(i_6239) != 0)) {
            return;
        }
        i_6239 = (i_6239 * 3);;
        if (a_6238 > 1.0) {
            a_6238 = 1.0;;
        }
        r_2_9002 = (if (r_6235 > 255.0) { 255.0 } else { r_6235 });;
        g_2_9003 = (if (g_6236 > 255.0) { 255.0 } else { g_6236 });;
        b_2_9004 = (if (b_6237 > 255.0) { 255.0 } else { b_6237 });;
        { let t0 = i_6239; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_2_9002 - (l_g_fb_5.geti(i_6239) as f64)) * a_6238)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6239 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_2_9003 - (l_g_fb_5.geti((i_6239 + 1)) as f64)) * a_6238)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6239 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_2_9004 - (l_g_fb_5.geti((i_6239 + 2)) as f64)) * a_6238)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_pane_962(&self, S_6745: &R<S6>) {
        let mut a_6746: f64 = f64::NAN;
        let mut l_6747: f64 = f64::NAN;
        let mut i_6748: i64 = 0;
        let mut p_6749: f64 = f64::NAN;
        let mut x_6750: f64 = f64::NAN;
        let mut y_6751: f64 = f64::NAN;
        let mut X_6752: f64 = f64::NAN;
        let mut d_6753: f64 = f64::NAN;
        let mut g_6754: f64 = f64::NAN;
        let mut k_6755: f64 = f64::NAN;
        let mut m_6756: [f64; 3] = <[f64; 3]>::u();
        let mut bob_6757: f64 = f64::NAN;
        let mut sw_6758: f64 = f64::NAN;
        let mut y_3_9316: i64 = 0;
        let mut g_2_9320: f64 = f64::NAN;
        a_6746 = self.f_sm_879(S_6745.p_.r().getf(self.g_PT_6078.glass_.get()));
        l_6747 = self.f_sm_879(S_6745.p_.r().getf(self.g_PT_6078.lamp_.get()));
        X_6752 = (100.0 - (41.0 * a_6746));
        m_6756 = [(208.0 * self.g_TI_6073.get(0)), (216.0 * self.g_TI_6073.get(1)), (220.0 * self.g_TI_6073.get(2))];
        bob_6757 = (2.5 * self.f_sn_882((S_6745.t_.get() * 0.5)));
        sw_6758 = (5.0 * self.f_sn_882((S_6745.t_.get() * 0.37)));
        if (l_6747 > 0.01) {
            y_6751 = ((60.0 - (28.0 * l_6747)) + bob_6757);;
            self.f_bar_901((80.0 + sw_6758), y_6751, (80.0 + sw_6758), 62.0, 2.0, 2.0, 0, 0.4, f64::NAN);
            self.f_disc_900_7((80.0 + sw_6758), y_6751, 5, 0, 0.95, 0.1);
        }
        if (a_6746 < 0.005) {
            return;
        }
        i_6748 = 0;;
        'l1: while (i_6748 < self.g_STP_6070.len()) {
            'c1: {
                p_6749 = self.g_STP_6070.get(i_6748);;
                x_6750 = (p_6749 % 128.0);;
                y_3_9316 = (i32f((p_6749 / 128.0)) | i32i(0));;
                if (x_6750 < X_6752) {
                    break 'c1;
                }
                if (x_6750 < (X_6752 + 2.0)) {
                    self.f_metal_893(0, 0.7);
                    self.f_put_894_12(x_6750, y_3_9316, self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), 1);
                    break 'c1;
                }
                d_6753 = m::sqrt(((((x_6750 - 80.0) - sw_6758) * ((x_6750 - 80.0) - sw_6758)) + ((((y_3_9316 - 32) as f64) - bob_6757) * (((y_3_9316 - 32) as f64) - bob_6757))));;
                g_6754 = (l_6747 * self.f_cl_878((1.0 - (d_6753 / 17.0))));;
                g_2_9320 = ((g_6754 * g_6754) * (3.0 - (2.0 * g_6754)));;
                k_6755 = ((if ((x_6750 % 5.0) == 0.0) { 0.9 } else { (if ((x_6750 % 5.0) == 1.0) { 1.06 } else { 1.0 }) }) * (0.93 + (0.1 * self.f_sn_882(((((y_3_9316 as f64) * 0.16) + (x_6750 * 0.05)) + (S_6745.t_.get() * 0.4))))));;
                self.f_put_894_13(x_6750, y_3_9316, ((m_6756[0] * k_6755) + ((255.0 - (m_6756[0] * k_6755)) * g_2_9320)), ((m_6756[1] * k_6755) + ((222.0 - (m_6756[1] * k_6755)) * g_2_9320)), ((m_6756[2] * k_6755) + ((130.0 - (m_6756[2] * k_6755)) * g_2_9320)), 0.93);
            }
            i_6748 = i_6748 + 1;
        }
    }

    fn f_shine_965(&self) {
        let l_g_MBEAM_6003 = self.g_MBEAM_6003.sl();
        let l_g_MLAMP_6002 = self.g_MLAMP_6002.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6772: i64 = 0;
        let mut p_6773: f64 = f64::NAN;
        let mut q_6774: f64 = f64::NAN;
        let mut v_6775: f64 = f64::NAN;
        let mut b_6776: f64 = f64::NAN;
        let mut l_6777: f64 = f64::NAN;
        let mut v_2_9333: f64 = f64::NAN;
        b_6776 = ((self.g_BEAM_5991.get() * self.g_D1_5998.get()) * 1.5);
        l_6777 = (self.g_LMP_5990.get() * ((0.9 * self.g_D1_5998.get()) + (1.1 * self.g_NI_5994.get())));
        if ((b_6776 + l_6777) < 0.02) {
            return;
        }
        i_6772 = 0;;
        'l1: while (i_6772 < self.g_STP_6070.len()) {
            p_6773 = self.g_STP_6070.get(i_6772);;
            v_6775 = ((l_g_MBEAM_6003.getf(p_6773) * b_6776) + ((l_g_MLAMP_6002.getf(p_6773) - 0.02) * l_6777));;
            q_6774 = (p_6773 * 3.0);;
            v_2_9333 = (if (v_6775 > 0.3) { 0.3 } else { v_6775 });;
            l_g_fb_5.setf(q_6774, m::min(255.0, ((l_g_fb_5.getif(q_6774) as f64) * (1.0 + (v_2_9333 * 1.25)))));;
            l_g_fb_5.setf((q_6774 + 1.0), m::min(255.0, ((l_g_fb_5.getif((q_6774 + 1.0)) as f64) * (1.0 + v_2_9333))));;
            l_g_fb_5.setf((q_6774 + 2.0), m::min(255.0, ((l_g_fb_5.getif((q_6774 + 2.0)) as f64) * (1.0 + (v_2_9333 * 0.5)))));;
            i_6772 = i_6772 + 1;
        }
    }

    fn f_bezel_963(&self) {
        let l_g_DX_6007 = self.g_DX_6007.sl();
        let l_g_DY_6008 = self.g_DY_6008.sl();
        let l_g_LF_6000 = self.g_LF_6000.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6759: i64 = 0;
        let mut p_6760: f64 = f64::NAN;
        let mut r_6761: f64 = f64::NAN;
        let mut dx_6762: f64 = f64::NAN;
        let mut dy_6763: f64 = f64::NAN;
        let mut s_6764: f64 = f64::NAN;
        let mut v_6765: f64 = f64::NAN;
        let mut i_2_9323: i64 = 0;
        let mut p_3_9325: f64 = f64::NAN;
        let mut v_3_9331: f64 = f64::NAN;
        i_6759 = 0;;
        'l1: while (i_6759 < self.g_BZ_6119.len()) {
            p_6760 = self.g_BZ_6119.get(i_6759);;
            r_6761 = self.g_BZ_6119.get((i_6759 + 1));;
            dx_6762 = self.g_BZ_6119.get((i_6759 + 2));;
            dy_6763 = self.g_BZ_6119.get((i_6759 + 3));;
            s_6764 = ((dx_6762 * l_g_DX_6007.getf(p_6760)) + (dy_6763 * l_g_DY_6008.getf(p_6760)));;
            v_6765 = (if (r_6761 < 22.4) { (0.42 - (s_6764 * 0.3)) } else { (0.56 + (s_6764 * 0.28)) });;
            self.f_metal_893(4, ((v_6765 + (l_g_LF_6000.getf(p_6760) * 0.8)) + (((((self.g_SEE_5987.get() * 0.22) * s_6764) * s_6764) * s_6764) * s_6764)));
            self.f_put_894_12((p_6760 % 128.0), (i32f((p_6760 / 128.0)) | i32i(0)), self.g_CO_6001.get(0), self.g_CO_6001.get(1), self.g_CO_6001.get(2), 1);
            i_6759 = (i_6759 + 4);;
        }
        i_2_9323 = 0;;
        'l2: while (i_2_9323 < self.g_SHD_6120.len()) {
            p_3_9325 = (self.g_SHD_6120.get(i_2_9323) * 3.0);;
            v_3_9331 = (1.0 - (self.g_SHD_6120.get((i_2_9323 + 1)) * 0.45));;
            { let t0 = p_3_9325; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) * v_3_9331); l_g_fb_5.setf(t0, t2);  };
            { let t3 = (p_3_9325 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) * v_3_9331); l_g_fb_5.setf(t3, t5);  };
            { let t6 = (p_3_9325 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) * v_3_9331); l_g_fb_5.setf(t6, t8);  };
            i_2_9323 = (i_2_9323 + 2);;
        }
    }

    fn f_stage_966(&self, S_6778: &R<S6>) {
        self.g_CLP_6074.set(true);;
        self.f_ground_935(&S_6778);
        self.f_sunMoon_941(&S_6778);
        self.f_hills_943(&S_6778);
        self.f_vane_953(&S_6778);
        self.f_puffs_946(&S_6778);
        self.f_rods_954(&S_6778);
        self.f_darks_948(&S_6778);
        self.f_greys_947(&S_6778);
        self.f_bolt_960(&S_6778);
        self.f_spark_961(&S_6778);
        self.f_sea_951(&S_6778, 0);
        self.f_vessel_952(&S_6778, false);
        self.f_vessel_952(&S_6778, true);
        self.f_sea_951(&S_6778, 1);
        self.f_sea_951(&S_6778, 2);
        self.f_mill_955(&S_6778);
        self.f_slush_956(&S_6778);
        self.f_hailWorks_957(&S_6778);
        self.f_flakes_958(&S_6778);
        self.f_pane_962(&S_6778);
        self.g_CLP_6074.set(false);;
        self.f_shine_965();
        self.f_bezel_963();
    }

    fn f_rod_926(&self, S_6530: &R<S6>) {
        let mut L_6531: f64 = f64::NAN;
        let mut dy_6532: f64 = f64::NAN;
        let mut px_6533: f64 = f64::NAN;
        let mut py_6534: f64 = f64::NAN;
        L_6531 = S_6530.lev_.get();
        dy_6532 = ((L_6531 - 31.0) * 0.56);
        px_6533 = (77.0 - m::sqrt(((21.9 * 21.9) - (dy_6532 * dy_6532))));
        py_6534 = (30.5 + dy_6532);
        self.f_bar_901(43.0, (L_6531 + 1.0), (px_6533 + 1.0), (py_6534 + 1.0), 2.0, 2.0, (-1), 0.0, 0.4);
        self.f_bar_901(39.0, L_6531, 45.5, L_6531, 3.0, 3.0, 0, 0.74, f64::NAN);
        self.f_bar_901(43.0, L_6531, px_6533, py_6534, 2.2, 2.2, 4, 0.72, f64::NAN);
        self.f_disc_900_2(px_6533, py_6534, 2.4, 4, 0.66, 0.2);
        self.f_disc_900_2(px_6533, py_6534, 1.3, 6, 0.55, 0.4);
    }

    fn f_caseF_927(&self) {
        let l_g_LF_6000 = self.g_LF_6000.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6535: i64 = 0;
        let mut y_6536: i64 = 0;
        let mut v_6537: f64 = f64::NAN;
        let mut v_2_9201: i64 = 0;
        y_6536 = 0;;
        'l1: while (y_6536 < 63) {
            x_6535 = (if (y_6536 < 60) { 36 } else { 35 });;
            'l2: while (x_6535 < 128) {
                if (((y_6536 >= 2) && (y_6536 <= 59)) && (x_6535 == 38)) {
                    x_6535 = (125 + 1);;
                }
                if (y_6536 >= 60) {
                    v_6537 = (if (y_6536 == 60) { 0.72 } else { (if (y_6536 == 62) { 0.22 } else { 0.5 }) });;
                } else {
                    if (y_6536 < 2) {
                        v_6537 = (if (y_6536 != 0) { 0.4 } else { 0.62 });;
                    } else {
                        v_6537 = (if ((x_6535 == 36) || (x_6535 == 126)) { 0.68 } else { 0.36 });;
                    }
                }
                self.f_metal_893(5, (v_6537 + (if (y_6536 < 62) { (l_g_LF_6000.get(((y_6536 * 128) + x_6535)) * 0.8) } else { 0.0 })));
                v_2_9201 = (((y_6536 * 128) + x_6535) * 3);;
                l_g_fb_5.set(v_2_9201, self.g_CO_6001.get(0));;
                l_g_fb_5.set((v_2_9201 + 1), self.g_CO_6001.get(1));;
                l_g_fb_5.set((v_2_9201 + 2), self.g_CO_6001.get(2));;
                x_6535 = x_6535 + 1;
            }
            y_6536 = y_6536 + 1;
        }
    }

    fn f_tl_921(&self, r_6483: i64, g_6484: i64, b_6485: i64) -> [f64; 3] {
        let mut k_6486: f64 = f64::NAN;
        let mut z_6487: f64 = f64::NAN;
        let mut r_2_9169: f64 = f64::NAN;
        let mut g_2_9170: f64 = f64::NAN;
        let mut b_2_9171: f64 = f64::NAN;
        k_6486 = ((0.52 + (0.48 * self.g_KEY_5988.get())) + (self.g_FL_5993.get() * 0.2));
        z_6487 = ((self.g_HAZE_5992.get() as f64) * 0.6);
        r_2_9169 = ((((r_6483 as f64) * self.f_mixn_880(self.g_A_5980.r().get(21), self.g_A_5980.r().get(24), 0.72)) / 255.0) * k_6486);;
        g_2_9170 = ((((g_6484 as f64) * self.f_mixn_880(self.g_A_5980.r().get(22), self.g_A_5980.r().get(25), 0.72)) / 255.0) * k_6486);;
        b_2_9171 = ((((b_6485 as f64) * self.f_mixn_880(self.g_A_5980.r().get(23), self.g_A_5980.r().get(26), 0.72)) / 255.0) * k_6486);;
        return [(r_2_9169 + ((self.g_A_5980.r().get(3) - r_2_9169) * z_6487)), (g_2_9170 + ((self.g_A_5980.r().get(4) - g_2_9170) * z_6487)), (b_2_9171 + ((self.g_A_5980.r().get(5) - b_2_9171) * z_6487))];
    }

    fn f_plan_967(&self, S_6779: &R<S6>) {
        let mut k_6780: f64 = f64::NAN;
        let mut i_6781: i64 = 0;
        let mut j_6782: i64 = 0;
        let mut c_6783: [f64; 3] = <[f64; 3]>::u();
        let mut l_6784: f64 = f64::NAN;
        let mut v_6785: f64 = f64::NAN;
        k_6780 = (self.g_w_5981.r().get(2) * self.f_cl_878(((S_6779.op_.get() * 2.0) - 0.6)));
        c_6783 = self.f_tl_921(255, 250, 236);
        i_6781 = 0;;
        'l1: while (i_6781 < 13) {
            l_6784 = (if (i_6781 > 5) { ((((i_6781 - 5) as f64) * k_6780) * (0.62 + (0.3 * self.f_sn_882(((S_6779.t_.get() * 6.0) - ((i_6781 as f64) * 0.5)))))) } else { 0.0 });;
            j_6782 = 0;;
            'l2: while (j_6782 < 4) {
                v_6785 = (if (j_6782 == 3) { 0.8 } else { (if ((i_6781 > 5) && (l_6784 > 1.0)) { 0.94 } else { 1.0 }) });;
                self.f_put_894_9(((3 + i_6781) + (i32i(j_6782) >> (1 & 31))), (((55 + j_6782) as f64) - l_6784), (c_6783[0] * v_6785), (c_6783[1] * v_6785), (c_6783[2] * v_6785), 1);
                j_6782 = j_6782 + 1;
            }
            i_6781 = i_6781 + 1;
        }
    }

    fn f_shade_920(&self, x_6474: i64, y_6475: i64, wd_6476: i64, h_6477: i64, c_6478: [f64; 3], k_6479: f64) {
        let mut i_6480: i64 = 0;
        let mut j_6481: i64 = 0;
        let mut v_6482: f64 = f64::NAN;
        j_6481 = 0;;
        'l1: while (j_6481 < h_6477) {
            i_6480 = 0;;
            'l2: while (i_6480 < wd_6476) {
                v_6482 = ((if (wd_6476 < 2) { 1.0 } else { (if ((i_6480 as f64) < ((wd_6476 as f64) * 0.3)) { 1.12 } else { (if ((i_6480 as f64) >= ((wd_6476 as f64) * 0.72)) { 0.74 } else { 0.95 }) }) }) * { let t0 = k_6479; if tr(t0) { t0 } else { 1.0 } });;
                self.f_put_894_3((x_6474 + i_6480), (y_6475 + j_6481), (c_6478[0] * v_6482), (c_6478[1] * v_6482), (c_6478[2] * v_6482), 1);
                i_6480 = i_6480 + 1;
            }
            j_6481 = j_6481 + 1;
        }
    }

    fn f_tools_922(&self, S_6488: &R<S6>) {
        let mut i_6489: i64 = 0;
        let mut y_6490: i64 = 0;
        let mut x_6491: i64 = 0;
        let mut c_6492: [f64; 3] = <[f64; 3]>::u();
        let mut q_6493: i64 = 0;
        let mut t_6495: f64 = f64::NAN;
        let mut k_6496: f64 = f64::NAN;
        let mut v_6497: f64 = f64::NAN;
        let mut a_6498: f64 = f64::NAN;
        let mut b_6499: f64 = f64::NAN;
        let mut d_6500: f64 = f64::NAN;
        let mut i_2_9172: i64 = 0;
        let mut i_3_9173: i64 = 0;
        let mut c_2_9174: [f64; 3] = <[f64; 3]>::u();
        let mut c_3_9175: [f64; 3] = <[f64; 3]>::u();
        let mut c_4_9176: [f64; 3] = <[f64; 3]>::u();
        let mut c_5_9177: [f64; 3] = <[f64; 3]>::u();
        let mut x_3_9180: i64 = 0;
        let mut x_4_9181: i64 = 0;
        t_6495 = S_6488.t_.get();
        a_6498 = (self.g_A_5980.r().get(15) * 0.62);
        b_6499 = (self.g_A_5980.r().get(16) * 0.6);
        d_6500 = (self.g_A_5980.r().get(17) * 0.74);
        i_6489 = 0;;
        'l1: while (i_6489 < 8) {
            self.f_put_894_2((6 + i_6489), 57, a_6498, b_6499, d_6500, 0.7);
            self.f_put_894_2((18 + i_6489), 58, a_6498, b_6499, d_6500, 0.7);
            i_6489 = i_6489 + 1;
        }
        i_2_9172 = 0;;
        'l2: while (i_2_9172 < 13) {
            self.f_put_894_2((28 + i_2_9172), 58, a_6498, b_6499, d_6500, 0.7);
            i_2_9172 = i_2_9172 + 1;
        }
        c_6492 = self.f_tl_921(96, 200, 160);;
        self.f_shade_920(5, 49, 6, 8, c_6492, f64::NAN);
        self.f_shade_920(5, 52, 6, 4, self.f_tl_921(236, 180, 60), f64::NAN);
        self.f_shade_920(6, 47, 4, 2, c_6492, 1.08);
        self.f_shade_920(7, 44, 2, 3, self.f_tl_921(224, 150, 104), f64::NAN);
        self.f_put_894_0(6, 50, 240, 255, 248, 0.8);
        self.f_put_894_0(6, 51, 240, 255, 248, 0.6);
        self.f_bar_901(20.5, 51.0, 23.6, 42.5, 1.2, 1.2, 4, 0.6, f64::NAN);
        self.f_bar_901(22.4, 45.6, 24.0, 41.0, 2.6, 2.2, 6, 0.45, f64::NAN);
        self.f_shade_920(16, 50, 8, 8, self.f_tl_921(232, 240, 250), f64::NAN);
        c_2_9174 = self.f_tl_921(60, 110, 200);;
        i_3_9173 = 0;;
        'l3: while (i_3_9173 < 8) {
            self.f_put_894_3((16 + i_3_9173), 50, c_2_9174[0], c_2_9174[1], c_2_9174[2], 1);
            i_3_9173 = i_3_9173 + 1;
        }
        c_3_9175 = self.f_tl_921(200, 212, 232);;
        self.f_put_894_3(24, 52, c_3_9175[0], c_3_9175[1], c_3_9175[2], 1);
        self.f_put_894_3(25, 53, c_3_9175[0], c_3_9175[1], c_3_9175[2], 1);
        self.f_put_894_3(25, 54, c_3_9175[0], c_3_9175[1], c_3_9175[2], 1);
        self.f_put_894_3(24, 55, c_3_9175[0], c_3_9175[1], c_3_9175[2], 1);
        c_4_9176 = self.f_tl_921(214, 150, 62);;
        self.f_shade_920(29, 56, 8, 2, c_4_9176, f64::NAN);
        self.f_shade_920(31, 55, 4, 1, c_4_9176, 1.2);
        self.f_bar_901(32.5, 55.0, 31.5, 34.0, 1.6, 1.6, 0, 0.55, f64::NAN);
        c_5_9177 = self.f_tl_921(40, 160, 128);;
        y_6490 = 0;;
        'l4: while (y_6490 < 8) {
            q_6493 = (4 + ((i32i(y_6490) >> (1 & 31)) * 2));; x_6491 = 0;;
            'l5: while (x_6491 < q_6493) {
                v_6497 = (if ((x_6491 as f64) < ((q_6493 as f64) * 0.3)) { 1.2 } else { (if ((x_6491 as f64) > ((q_6493 as f64) * 0.7)) { 0.74 } else { 1.0 }) });;
                self.f_put_894_12(((33.0 - ((q_6493 as f64) / 2.0)) + (x_6491 as f64)), (27 + y_6490), (c_5_9177[0] * v_6497), (c_5_9177[1] * v_6497), (c_5_9177[2] * v_6497), 1);
                x_6491 = x_6491 + 1;
            }
            y_6490 = y_6490 + 1;
        }
        k_6496 = self.f_cl_878(self.g_LMP_5990.get());;
        x_3_9180 = 0;;
        'l6: while (x_3_9180 < 12) {
            self.f_put_894_3((27 + x_3_9180), 35, self.f_mixn_880(120.0, 255.0, k_6496), self.f_mixn_880(130.0, 240.0, k_6496), self.f_mixn_880(110.0, 176.0, k_6496), 1);
            x_3_9180 = x_3_9180 + 1;
        }
        x_4_9181 = 1;;
        'l7: while (x_4_9181 < 9) {
            self.f_put_894_0((28 + x_4_9181), 36, 255, 226, 140, (k_6496 * 0.7));
            x_4_9181 = x_4_9181 + 1;
        }
    }

    fn f_glow_923(&self) {
        let l_g_MCONE_6005 = self.g_MCONE_6005.sl();
        let mut y_6501: i64 = 0;
        let mut x_6502: i64 = 0;
        let mut k_6503: f64 = f64::NAN;
        k_6503 = (self.g_LMP_5990.get() * ((0.6 + (0.4 * self.g_NI_5994.get())) + (self.g_w_5981.r().get(4) * 0.8)));
        if (self.g_LMP_5990.get() < 0.02) {
            return;
        }
        y_6501 = 34;;
        'l1: while (y_6501 < 62) {
            x_6502 = 14;;
            'l2: while (x_6502 < 60) {
                self.f_put_894_0(x_6502, y_6501, 255, 206, 120, (k_6503 * l_g_MCONE_6005.get(((y_6501 * 128) + x_6502))));
                x_6502 = x_6502 + 1;
            }
            y_6501 = y_6501 + 1;
        }
    }

    fn f_anon_968(&self, c_6786: &R<S7>, o_6787: &R<S0>) {
        let mut S_6788: R<S6> = <R<S6>>::u();
        let mut p_6789: i64 = 0;
        let mut h_6790: i64 = 0;
        let mut dt_6791: f64 = f64::NAN;
        let mut q_6792: f64 = f64::NAN;
        let mut n_6793: i64 = 0;
        let mut T_6794: f64 = f64::NAN;
        let mut e_6795: i64 = 0;
        let mut q_2_9339: f64 = f64::NAN;
        let _ = self.f_wk_88(&c_6786, &o_6787);
        S_6788 = c_6786.st_.r().clockbench_.get();
        p_6789 = (if o_6787.page_.get().some() { { let x_ = o_6787.page_.get(); self.g_PG_5948.index_by(|y| *y == x_) } } else { (if (o_6787.wx_.get() == Sym(130)) { 11 } else { (if (o_6787.wx_.get() == Sym(132)) { 5 } else { (if (o_6787.wx_.get() == Sym(131)) { 9 } else { (if (o_6787.wx_.get() == Sym(134)) { 3 } else { (if (o_6787.wind_.get() > 20.0) { 2 } else { 0 }) }) }) }) }) });
        h_6790 = (if (o_6787.tod_.get() == Sym(135)) { 2 } else { (if (o_6787.tod_.get() == Sym(136)) { 1 } else { 0 }) });
        dt_6791 = m::min(0.1, { let t0 = c_6786.dt_.get(); if tr(t0) { t0 } else { 0.0 } });
        if (p_6789 < 0) {
            p_6789 = 0;;
        }
        if !S_6788.clone().some() {
            S_6788 = { let t1 = c_6786.st_.get(); let t2 = self.f_mk_902(p_6789, h_6790); t1.clockbench_.set(t2.clone()); t2 };;
        }
        self.f_step_905(&S_6788, p_6789, h_6790, dt_6791);
        self.g_A_5980.set(S_6788.a_.get());;
        self.g_w_5981.set(S_6788.w_.get());;
        let _ = self.f_step_599(&S_6788.sf_.get(), self.g_w_5981.r().get(10), S_6788.t_.get());
        self.g_SEE_5987.set(self.g_A_5980.r().get(27));;
        self.g_KEY_5988.set(self.g_A_5980.r().get(28));;
        self.g_LAMP_5989.set(self.g_A_5980.r().get(29));;
        self.g_BEAM_5991.set(self.g_A_5980.r().get(30));;
        self.g_HAZE_5992.set(0);;
        self.g_D0_5997.set(S_6788.h_.r().get(0));;
        self.g_D1_5998.set(S_6788.h_.r().get(1));;
        self.g_NI_5994.set(S_6788.h_.r().get(2));;
        self.g_TIM_5996.set(S_6788.t_.get());;
        q_6792 = (if tr(S_6788.sf_.r().on_.get()) { (m::max(S_6788.sf_.r().flash_.get(), { let t3 = S_6788.sf_.r().bolt_.get(); if tr(t3) { t3 } else { 0.0 } }) * 0.8) } else { 0.0 });;
        {  let t4 = S_6788.lit_.get(); let t5 = (t4 + m::max(((-dt_6791) * 5.0), m::min((dt_6791 * 5.0), (q_6792 - S_6788.lit_.get())))); S_6788.lit_.set(t5);  };
        self.g_FL_5993.set((if (S_6788.lit_.get() < 0.002) { 0.0 } else { S_6788.lit_.get() }));;
        self.g_LMP_5990.set((self.g_LAMP_5989.get() * (1.0 - ((self.g_w_5981.r().get(11) * 0.28) * self.f_sm_879((((self.f_sn_882((S_6788.t_.get() * 3.1)) * self.f_sn_882((S_6788.t_.get() * 1.3))) * 2.0) - 0.3))))));;
        self.g_LX_5985.set((((-50.0 * self.g_D0_5997.get()) - (90.0 * self.g_D1_5998.get())) + (34.0 * self.g_NI_5994.get())));;
        self.g_LY_5986.set((((-46.0 * self.g_D0_5997.get()) + (16.0 * self.g_D1_5998.get())) + (30.0 * self.g_NI_5994.get())));;
        self.g_TI_6073.set(0, (((1.0 * self.g_D0_5997.get()) + (1.0 * self.g_D1_5998.get())) + (0.86 * self.g_NI_5994.get())));;
        self.g_TI_6073.set(1, ((self.g_D0_5997.get() + ((0.84 + (0.08 * self.g_LMP_5990.get())) * self.g_D1_5998.get())) + (0.85 * self.g_NI_5994.get())));;
        self.g_TI_6073.set(2, ((self.g_D0_5997.get() + ((0.74 + (0.16 * (1.0 - self.g_BEAM_5991.get()))) * self.g_D1_5998.get())) + (0.9 * self.g_NI_5994.get())));;
        q_2_9339 = (S_6788.ph_.get() + 0.5);;
        n_6793 = i64f(m::floor(q_2_9339));;
        q_2_9339 = (q_2_9339 - (n_6793 as f64));;
        T_6794 = (((n_6793 as f64) + self.f_sm_879(((q_2_9339 - 0.14) / 0.7))) + (if (q_2_9339 > 0.72) { (0.07 * m::sin((((q_2_9339 - 0.72) / 0.28) * std::f64::consts::PI))) } else { 0.0 }));;
        self.f_luts_892();
        self.f_aim_890(((2.0 + (3.0 * self.g_D1_5998.get())) + (2.0 * self.g_NI_5994.get())));
        self.f_lightField_891(&S_6788);
        self.f_turn_887(&self.g_g1_5977, T_6794);
        self.f_turn_887(&self.g_g2_5978, T_6794);
        e_6795 = self.f_sash_917(&S_6788);;
        self.f_sky_907(&S_6788);
        self.f_clouds_909(&S_6788);
        if tr(S_6788.sf_.r().on_.get()) {
            self.f_draw_610(&S_6788.sf_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_D0_5997.get(), self.g_D1_5998.get(), self.g_NI_5994.get()], &Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![self.g_A_5980.r().get(0), self.g_A_5980.r().get(1), self.g_A_5980.r().get(2)]), Arr::<f64>::of(vec![((self.g_A_5980.r().get(0) + self.g_A_5980.r().get(3)) / 2.0), ((self.g_A_5980.r().get(1) + self.g_A_5980.r().get(4)) / 2.0), ((self.g_A_5980.r().get(2) + self.g_A_5980.r().get(5)) / 2.0)]), Arr::<f64>::of(vec![self.g_A_5980.r().get(3), self.g_A_5980.r().get(4), self.g_A_5980.r().get(5)])]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        self.f_town_910(&S_6788);
        self.f_falling_912(&S_6788);
        self.f_onGlass_913(&S_6788, e_6795);
        self.f_room_919(&S_6788);
        self.f_frame_918(&S_6788, e_6795);
        self.f_mask_929();
        self.f_plate_924();
        self.f_glassTube_925(&S_6788);
        self.f_drawWheel_897(&self.g_g2_5978, T_6794, 1, 2, 0);
        self.f_jewel_931(&self.g_g2_5978, 1.8);
        self.f_drawWheel_897(&self.g_g1_5977, T_6794, 1, 1, 0);
        self.f_studs_899(T_6794);
        self.f_ticker_930(&S_6788);
        self.f_stage_966(&S_6788);
        self.f_rod_926(&S_6788);
        self.f_caseF_927();
        self.f_plan_967(&S_6788);
        self.f_tools_922(&S_6788);
        self.f_glow_923();
    }

    fn f___frame_971(&self, op_6797: f64, t_6798: f64, dt_6799: f64, tod_6800: Sym, wx_6801: Sym, wind_6802: f64, page_6803: Sym, haze_6804: f64, lights_6805: bool, k_6806: f64, tt_6807: f64, p_6808: f64) {
        let mut o_6809: R<S0> = <R<S0>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_970();
        }
        if (op_6797 == 9.0) {
            self.f_anon_611();
            self.g___c_310.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), clockbench_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_6809 = R::new(S0 { tod_: Cell::new(tod_6800), wx_: Cell::new(wx_6801), wind_: Cell::new(wind_6802), haze_: Cell::new(haze_6804), lights_: Cell::new(lights_6805), future_: Cell::new(wx_6801), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6803) });
        self.g___c_310.t_.set(t_6798);;
        self.g___c_310.dt_.set(dt_6799);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_968(&self.g___c_310, &o_6809);
        self.f_noClip_19();
    }

    fn f_anon_889(&self) {
        let l_g_MLAMP_6002 = self.g_MLAMP_6002.sl();
        let l_g_MBEAM_6003 = self.g_MBEAM_6003.sl();
        let l_g_MGLOW_6004 = self.g_MGLOW_6004.sl();
        let l_g_MCONE_6005 = self.g_MCONE_6005.sl();
        let l_g_DIAG_6006 = self.g_DIAG_6006.sl();
        let mut x_6184: i64 = 0;
        let mut y_6185: i64 = 0;
        let mut p_6186: i64 = 0;
        let mut d_6187: f64 = f64::NAN;
        let mut b_6188: f64 = f64::NAN;
        let mut d_2_8966: f64 = f64::NAN;
        let mut d_3_8967: f64 = f64::NAN;
        y_6185 = 0;;
        'l1: while (y_6185 < 64) {
            x_6184 = 0;;
            'l2: while (x_6184 < 128) {
                p_6186 = ((y_6185 * 128) + x_6184);;
                d_6187 = (((((x_6184 - 38) * (x_6184 - 38)) + ((y_6185 - 33) * (y_6185 - 33))) as f64) / 3000.0);;
                l_g_MLAMP_6002.set(p_6186, ((0.34 / (1.0 + d_6187)) - 0.17));;
                d_2_8966 = ((y_6185 as f64) - (((x_6184 - 28) as f64) * 0.13));;
                b_6188 = ((self.f_cl_878(((d_2_8966 - 6.0) * 0.3)) * self.f_cl_878(((41.0 - d_2_8966) * 0.3))) * (1.0 - (0.55 * self.f_cl_878((1.6 - m::abs((d_2_8966 - 22.0)))))));;
                l_g_MBEAM_6003.set(p_6186, ((b_6188 * 0.3) - 0.17));;
                l_g_MGLOW_6004.set(p_6186, m::exp((((-((((x_6184 - 33) * (x_6184 - 33)) + ((y_6185 - 40) * (y_6185 - 40))))) as f64) / 420.0)));;
                d_3_8967 = (((x_6184 - 34).abs() as f64) / (4.0 + (((y_6185 - 34) as f64) * 0.8)));;
                l_g_MCONE_6005.set(p_6186, (if (((y_6185 >= 34) && (y_6185 < 62)) && (d_3_8967 < 1.0)) { ((0.16 * (1.0 - (d_3_8967 * d_3_8967))) * (1.0 - (((y_6185 - 34) as f64) / 34.0))) } else { 0.0 }));;
                l_g_DIAG_6006.seti(p_6186, ((x_6184 * 9) + (y_6185 * 5)));;
                x_6184 = x_6184 + 1;
            }
            y_6185 = y_6185 + 1;
        }
    }

    fn f_anon_888(&self) {
        self.f_anon_889();
    }

    fn call0(&self, f_: u16) {
        match f_ {
            888 => { self.f_anon_888(); },
            _ => undef_fn(f_),
        }
    }
}
