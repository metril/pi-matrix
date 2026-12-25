// Converted from the JS world "gardenscreen" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("gardenscreen.bin");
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
    gscr_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), gscr_: Ld::ld(r) } } }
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
    sfr_: JC<R<S17>>,
    q_: JC<NMap<Arr<f64>>>,
    cl_: JC<Arr<R<S19>>>,
    pr_: JC<Arr<R<S19>>>,
    lv_: JC<Arr<R<S19>>>,
    rl_: JC<Arr<R<S19>>>,
    hb_: JC<Arr<R<S19>>>,
    fo_: JC<R<S20>>,
    ld_: JC<R<S21>>,
    he_: JC<R<S22>>,
    pl_: JC<R<S23>>,
    pr2_: JC<R<S23>>,
    L_: JC<Arr<Ta<f64>>>,
    dr_: Cell<f64>,
    sd_: Cell<f64>,
    swp_: Cell<f64>,
    swy_: Cell<f64>,
    lan_: Cell<f64>,
    hl_: Cell<f64>,
    bd_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { sfr_: Ld::ld(r), q_: Ld::ld(r), cl_: Ld::ld(r), pr_: Ld::ld(r), lv_: Ld::ld(r), rl_: Ld::ld(r), hb_: Ld::ld(r), fo_: Ld::ld(r), ld_: Ld::ld(r), he_: Ld::ld(r), pl_: Ld::ld(r), pr2_: Ld::ld(r), L_: Ld::ld(r), dr_: Ld::ld(r), sd_: Ld::ld(r), swp_: Ld::ld(r), swy_: Ld::ld(r), lan_: Ld::ld(r), hl_: Ld::ld(r), bd_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S34>>,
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
    pg_: Cell<Sym>,
    tn_: Cell<f64>,
    g_: JC<Ta<f64>>,
    s0_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    hf_: JC<Arr<f64>>,
    hm_: JC<Arr<f64>>,
    gr_: JC<Arr<f64>>,
    lt_: JC<Arr<f64>>,
    lr_: JC<Arr<f64>>,
    bm_: JC<Arr<f64>>,
    ppc_: JC<Arr<f64>>,
    mA_: JC<NMap<Arr<f64>>>,
    mO_: JC<NMap<Arr<f64>>>,
    pn_: Cell<f64>,
    fg_: Cell<f64>,
    xl_: Cell<f64>,
    xr_: Cell<f64>,
    du_: Cell<f64>,
    ni_: Cell<f64>,
    warm_: Cell<f64>,
    pw_: Cell<f64>,
    pool_: Cell<f64>,
    fl_: Cell<f64>,
    gu_: Cell<f64>,
    gp_: Cell<f64>,
    sh_: Cell<f64>,
    shl_: Cell<f64>,
    shr_: Cell<f64>,
    sy_: Cell<f64>,
    sa_: Cell<f64>,
    my_: Cell<f64>,
    ma_: Cell<f64>,
    bo_: Cell<f64>,
    skA_: JC<Arr<f64>>,
    skB_: JC<Arr<f64>>,
    shc_: JC<Arr<f64>>,
    wdc_: JC<Arr<f64>>,
    wd1_: JC<Arr<f64>>,
    wd2_: JC<Arr<f64>>,
    wd3_: JC<Arr<f64>>,
    sA_: Cell<f64>,
    flut_: Cell<f64>,
    gls_: Cell<f64>,
    gly_: Cell<f64>,
    glc_: Cell<[f64; 3]>,
    pl_: JC<Ta<f32>>,
    pcs_: JC<Ta<f32>>,
    lf_: Cell<f64>,
    dif_: Cell<f64>,
    ps_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { page_: Ld::ld(r), pg_: Ld::ld(r), tn_: Ld::ld(r), g_: Ld::ld(r), s0_: Ld::ld(r), s1_: Ld::ld(r), hf_: Ld::ld(r), hm_: Ld::ld(r), gr_: Ld::ld(r), lt_: Ld::ld(r), lr_: Ld::ld(r), bm_: Ld::ld(r), ppc_: Ld::ld(r), mA_: Ld::ld(r), mO_: Ld::ld(r), pn_: Ld::ld(r), fg_: Ld::ld(r), xl_: Ld::ld(r), xr_: Ld::ld(r), du_: Ld::ld(r), ni_: Ld::ld(r), warm_: Ld::ld(r), pw_: Ld::ld(r), pool_: Ld::ld(r), fl_: Ld::ld(r), gu_: Ld::ld(r), gp_: Ld::ld(r), sh_: Ld::ld(r), shl_: Ld::ld(r), shr_: Ld::ld(r), sy_: Ld::ld(r), sa_: Ld::ld(r), my_: Ld::ld(r), ma_: Ld::ld(r), bo_: Ld::ld(r), skA_: Ld::ld(r), skB_: Ld::ld(r), shc_: Ld::ld(r), wdc_: Ld::ld(r), wd1_: Ld::ld(r), wd2_: Ld::ld(r), wd3_: Ld::ld(r), sA_: Ld::ld(r), flut_: Ld::ld(r), gls_: Ld::ld(r), gly_: Ld::ld(r), glc_: Ld::ld(r), pl_: Ld::ld(r), pcs_: Ld::ld(r), lf_: Ld::ld(r), dif_: Ld::ld(r), ps_: Ld::ld(r) } } }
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
static K_S12: [Sym; 3] = [Sym(206), Sym(140), Sym(139)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 206 => Some(0), 140 => Some(1), 139 => Some(2), _ => None } }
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
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<u8>>,
    d_: JC<Ta<u8>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S15 {
    /// low step small rag cold maple ceil
    d: [JC<R<S14>>; 7],
    x: Extra<R<S14>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 7] = [Sym(189), Sym(190), Sym(138), Sym(191), Sym(192), Sym(207), Sym(208)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 189 => Some(0), 190 => Some(1), 138 => Some(2), 191 => Some(3), 192 => Some(4), 207 => Some(5), 208 => Some(6), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> R<S14> { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S14>) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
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
    en_: JC<Arr<R<S29>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S19 {
    a_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    k_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<f64>,
    w_: Cell<f64>,
    on_: Cell<f64>,
    u_: Cell<f64>,
    h_: Cell<f64>,
    t_: Cell<f64>,
    n_: Cell<f64>,
    s_: Cell<f64>,
    d_: Cell<f64>,
    in__: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { a_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), w_: Ld::ld(r), on_: Ld::ld(r), u_: Ld::ld(r), h_: Ld::ld(r), t_: Ld::ld(r), n_: Ld::ld(r), s_: Ld::ld(r), d_: Ld::ld(r), in__: Ld::ld(r) } } }
pub struct S20 {
    f_: Cell<f64>,
    s_: Cell<f64>,
    q_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { f_: Ld::ld(r), s_: Ld::ld(r), q_: Ld::ld(r) } } }
pub struct S21 {
    t_: Cell<f64>,
    a_: Cell<f64>,
    x_: Cell<f64>,
    n_: Cell<f64>,
    on_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { t_: Ld::ld(r), a_: Ld::ld(r), x_: Ld::ld(r), n_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S22 {
    m_: Cell<f64>,
    x_: Cell<f64>,
    x0_: Cell<f64>,
    t_: Cell<f64>,
    t2_: Cell<f64>,
    n_: Cell<f64>,
    hx_: Cell<f64>,
    hy_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { m_: Ld::ld(r), x_: Ld::ld(r), x0_: Ld::ld(r), t_: Ld::ld(r), t2_: Ld::ld(r), n_: Ld::ld(r), hx_: Ld::ld(r), hy_: Ld::ld(r) } } }
pub struct S23 {
    x_: Cell<f64>,
    v_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), v_: Ld::ld(r) } } }
pub struct S24 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<Sym>; 12],
    x: Extra<Sym>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 12] = [Sym(133), Sym(209), Sym(210), Sym(211), Sym(212), Sym(132), Sym(213), Sym(214), Sym(215), Sym(131), Sym(216), Sym(130)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 209 => Some(1), 210 => Some(2), 211 => Some(3), 212 => Some(4), 132 => Some(5), 213 => Some(6), 214 => Some(7), 215 => Some(8), 131 => Some(9), 216 => Some(10), 130 => Some(11), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> Sym { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// C0 C1 C2 P0 P1 P2 W0 W1 W2 O0 O1 O2 F0 F1 F2 R0 R1 R2 D0 D1 D2 H0 H1 H2 E0 E1 E2 N0 N1 N2 G0 G1 G2 S0 S1 S2
    d: [JC<Arr<f64>>; 36],
    x: Extra<Arr<f64>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 36] = [Sym(217), Sym(164), Sym(166), Sym(218), Sym(219), Sym(220), Sym(221), Sym(222), Sym(223), Sym(224), Sym(225), Sym(226), Sym(227), Sym(228), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(170), Sym(172), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 217 => Some(0), 164 => Some(1), 166 => Some(2), 218 => Some(3), 219 => Some(4), 220 => Some(5), 221 => Some(6), 222 => Some(7), 223 => Some(8), 224 => Some(9), 225 => Some(10), 226 => Some(11), 227 => Some(12), 228 => Some(13), 229 => Some(14), 230 => Some(15), 231 => Some(16), 232 => Some(17), 233 => Some(18), 170 => Some(19), 172 => Some(20), 234 => Some(21), 235 => Some(22), 236 => Some(23), 237 => Some(24), 238 => Some(25), 239 => Some(26), 240 => Some(27), 241 => Some(28), 242 => Some(29), 243 => Some(30), 244 => Some(31), 245 => Some(32), 246 => Some(33), 247 => Some(34), 248 => Some(35), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    /// C P W O F R D H E N G S
    d: [JC<Arr<f64>>; 12],
    x: Extra<Arr<f64>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
    /// C1 P1 W1 O1 F1 R1 D1 H1 E1 N1 G1 S1 C2 P2 W2 O2 F2 R2 D2 H2 E2 N2 G2 S2 R0 D0 E0 F0 S0
    d: [Cell<f64>; 29],
    x: Extra<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 29] = [Sym(164), Sym(219), Sym(222), Sym(225), Sym(228), Sym(231), Sym(170), Sym(235), Sym(238), Sym(241), Sym(244), Sym(247), Sym(166), Sym(220), Sym(223), Sym(226), Sym(229), Sym(232), Sym(172), Sym(236), Sym(239), Sym(242), Sym(245), Sym(248), Sym(230), Sym(233), Sym(237), Sym(227), Sym(246)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 164 => Some(0), 219 => Some(1), 222 => Some(2), 225 => Some(3), 228 => Some(4), 231 => Some(5), 170 => Some(6), 235 => Some(7), 238 => Some(8), 241 => Some(9), 244 => Some(10), 247 => Some(11), 166 => Some(12), 220 => Some(13), 223 => Some(14), 226 => Some(15), 229 => Some(16), 232 => Some(17), 172 => Some(18), 236 => Some(19), 239 => Some(20), 242 => Some(21), 245 => Some(22), 248 => Some(23), 230 => Some(24), 233 => Some(25), 237 => Some(26), 227 => Some(27), 246 => Some(28), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> f64 { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
    /// C1 P1 W1 O1 F1 R1 D1 H1 E1 N1 C2 P2 W2 O2 F2 R2 D2 H2 E2 N2
    d: [Cell<f64>; 20],
    x: Extra<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 20] = [Sym(164), Sym(219), Sym(222), Sym(225), Sym(228), Sym(231), Sym(170), Sym(235), Sym(238), Sym(241), Sym(166), Sym(220), Sym(223), Sym(226), Sym(229), Sym(232), Sym(172), Sym(236), Sym(239), Sym(242)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 164 => Some(0), 219 => Some(1), 222 => Some(2), 225 => Some(3), 228 => Some(4), 231 => Some(5), 170 => Some(6), 235 => Some(7), 238 => Some(8), 241 => Some(9), 166 => Some(10), 220 => Some(11), 223 => Some(12), 226 => Some(13), 229 => Some(14), 232 => Some(15), 172 => Some(16), 236 => Some(17), 239 => Some(18), 242 => Some(19), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> f64 { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S30 {
    /// C P W O F R D H E N G S
    d: [Cell<[f64; 2]>; 12],
    x: Extra<[f64; 2]>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> [f64; 2] { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 2]) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    /// C0 C1 P2 O0 O1 F0 F2
    d: [Cell<f64>; 7],
    x: Extra<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 7] = [Sym(217), Sym(164), Sym(220), Sym(224), Sym(225), Sym(227), Sym(229)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 217 => Some(0), 164 => Some(1), 220 => Some(2), 224 => Some(3), 225 => Some(4), 227 => Some(5), 229 => Some(6), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> f64 { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    _0_: Cell<Sym>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S33 {
    /// h l i m d k n
    d: [JC<Arr<f64>>; 7],
    x: Extra<Arr<f64>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 7] = [Sym(106), Sym(110), Sym(107), Sym(111), Sym(102), Sym(109), Sym(112)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 106 => Some(0), 110 => Some(1), 107 => Some(2), 111 => Some(3), 102 => Some(4), 109 => Some(5), 112 => Some(6), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 {  } } }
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
    g_PAL_6276: R<S25>,
    g_GN_6278: Arr<Sym>,
    g_GR_6279: R<S26>,
    g_TT_6289: Cell<f64>,
    g_DT_6290: Cell<f64>,
    g_FIRST_6291: Cell<bool>,
    g_ST_6292: JC<R<S6>>,
    g_G0_6293: JC<R<S10>>,
    g_MK_6294: Cell<bool>,
    g_MW_6295: Cell<i64>,
    g_SM_6296: Ta<u8>,
    g_MS_6299: JC<R<S15>>,
    g_HF_6304: Arr<f64>,
    g_HM_6305: Arr<f64>,
    g_GV_6306: JC<Ta<u8>>,
    g_NZ_6307: JC<Ta<f32>>,
    g_TOP_6308: JC<Ta<u8>>,
    g_CLD_6313: Arr<R<S32>>,
    g_RIP_6333: Ta<i8>,
    g_LDX_6335: [f64; 4],
    g_HER_6344: R<S31>,
    g_HP_6346: Arr<[f64; 2]>,
    g_HT_6347: Arr<[f64; 2]>,
    g_ICL_6352: Arr<[f64; 2]>,
    g_MT_6365: JC<Ta<u8>>,
    g_MCC_6367: NMap<Arr<f64>>,
    g_GRY_6368: NMap<Arr<f64>>,
    g_KET_6375: Arr<Sym>,
    g_GO_6380: R<S30>,
    g_WARM_6383: R<S27>,
    g_LAN_6384: R<S28>,
}
impl Core for W {
    const ID: &'static str = "gardenscreen";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_hc_7: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_PAL_6276: Ld::ld(r), g_GN_6278: Ld::ld(r), g_GR_6279: Ld::ld(r), g_TT_6289: Ld::ld(r), g_DT_6290: Ld::ld(r), g_FIRST_6291: Ld::ld(r), g_ST_6292: Ld::ld(r), g_G0_6293: Ld::ld(r), g_MK_6294: Ld::ld(r), g_MW_6295: Ld::ld(r), g_SM_6296: Ld::ld(r), g_MS_6299: Ld::ld(r), g_HF_6304: Ld::ld(r), g_HM_6305: Ld::ld(r), g_GV_6306: Ld::ld(r), g_NZ_6307: Ld::ld(r), g_TOP_6308: Ld::ld(r), g_CLD_6313: Ld::ld(r), g_RIP_6333: Ld::ld(r), g_LDX_6335: Ld::ld(r), g_HER_6344: Ld::ld(r), g_HP_6346: Ld::ld(r), g_HT_6347: Ld::ld(r), g_ICL_6352: Ld::ld(r), g_MT_6365: Ld::ld(r), g_MCC_6367: Ld::ld(r), g_GRY_6368: Ld::ld(r), g_KET_6375: Ld::ld(r), g_GO_6380: Ld::ld(r), g_WARM_6383: Ld::ld(r), g_LAN_6384: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_992(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8350: i64 = 0;
        let mut k_3_8351: i64 = 0;
        let mut k_4_8352: i64 = 0;
        let mut i_2_8353: i64 = 0;
        let mut i_3_8354: i64 = 0;
        let mut i_4_8355: i64 = 0;
        let mut p_2_8360: i64 = 0;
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
        i_2_8353 = 0;;
        'l2: while (i_2_8353 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8353 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8353 = i_2_8353 + 1;
        }
        i_3_8354 = 0;;
        'l3: while (i_3_8354 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8354 = i_3_8354 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8355 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8355 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8355 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8355; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8355, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8355, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8350 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8355; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8350) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8351 = (H_3761.geti(i_4_8355) - p_3765);;
                    k_4_8352 = (if (k_3_8351 < (-1)) { 0 } else { (if (k_3_8351 < 0) { 1 } else { (if (k_3_8351 == 0) { 2 } else { (if (k_3_8351 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8360 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8355; let t6 = self.f_sym_594((4096 + (((p_2_8360 * 5) + k_4_8352) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7204: [f64; 3] = <[f64; 3]>::u();
        c_2_7204 = self.f_C_1_0(c_339);;
        r_340 = self.f_lin_9(c_2_7204[0]);
        g_341 = self.f_lin_9(c_2_7204[1]);
        b_342 = self.f_lin_9(c_2_7204[2]);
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
        let mut l_2_7205: f64 = f64::NAN;
        let mut m_2_7206: f64 = f64::NAN;
        let mut s_2_7207: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7205 = ((l_347 * l_347) * l_347);;
        m_2_7206 = ((m_348 * m_348) * m_348);;
        s_2_7207 = ((s_349 * s_349) * s_349);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_7205) - (3.3077115913 * m_2_7206)) + (0.2309699292 * s_2_7207))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7205) + (2.6097574011 * m_2_7206)) - (0.3413193965 * s_2_7207))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7205) - (0.7034186147 * m_2_7206)) + (1.707614701 * s_2_7207))) as f64)];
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

    fn f_ell_908(&self, cx_6452: f64, cy_6453: f64, rx_6454: f64, ry_6455: f64, fl_6456: f64) -> FnV<dyn Fn(&W, f64, f64) -> f64 + 'static> {
        return { let cx_6452 = cx_6452.clone(); let rx_6454 = rx_6454.clone(); let cy_6453 = cy_6453.clone(); let ry_6455 = ry_6455.clone(); let fl_6456 = fl_6456.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut u_6457: f64 = a0_; let mut v_6458: f64 = a1_;         let mut u_2_9564: f64 = f64::NAN;
        let mut v_2_9565: f64 = f64::NAN;
        u_2_9564 = ((u_6457 - cx_6452) / rx_6454);;
        v_2_9565 = ((v_6458 - cy_6453) / ry_6455);;
        if (v_2_9565 > 0.0) {
            v_2_9565 = (v_2_9565 * { let t0 = fl_6456; if tr(t0) { t0 } else { 1.0 } });;
        }
        return ((1.0 - (u_2_9564 * u_2_9564)) - (v_2_9565 * v_2_9565));
 } }); FnV::of(r_) };
    }

    fn f_any_910(&self, a_6459: &Arr<FnV<dyn Fn(&W, f64, f64) -> f64 + 'static>>) -> FnV<dyn Fn(&W, f64, f64) -> f64 + 'static> {
        return { let a_6459 = a_6459.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut u_6460: f64 = a0_; let mut v_6461: f64 = a1_;         let mut m_6462: f64 = f64::NAN;
        let mut i_6463: i64 = 0;
        m_6462 = -9.0;
        i_6463 = 0;;
        'l1: while (i_6463 < a_6459.len()) {
            m_6462 = m::max(m_6462, (a_6459.get(i_6463).f())(w_, u_6460, v_6461));;
            i_6463 = i_6463 + 1;
        }
        return m_6462;
 } }); FnV::of(r_) };
    }

    fn f_hsh_901_0(&self, n_6392: f64) -> f64 {
        let mut s_6393: f64 = f64::NAN;
        s_6393 = (m::sin(((n_6392 * 127.1) + 5.3)) * 43758.5453);
        return (s_6393 - (i64f(m::floor(s_6393)) as f64));
    }

    fn f_q_905(&self, i_6423: f64, j_6424: i64, p_6417: f64, s_6416: i64) -> f64 {
        let mut i_6423 = i_6423;
        if tr(p_6417) {
            i_6423 = (((i_6423 % p_6417) + p_6417) % p_6417);;
        }
        return self.f_hsh_901_0((((i_6423 * 3.17) + ((j_6424 as f64) * 57.3)) + ((s_6416 as f64) * 11.9)));
    }

    fn f_lerp_3_0(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_vn_904(&self, x_6414: f64, y_6415: f64, s_6416: i64, p_6417: f64) -> f64 {
        let mut a_6418: i64 = 0;
        let mut b_6419: i64 = 0;
        let mut u_6420: f64 = f64::NAN;
        let mut v_6421: f64 = f64::NAN;
        let mut u_2_9547: f64 = f64::NAN;
        let mut v_2_9548: f64 = f64::NAN;
        a_6418 = i64f(m::floor(x_6414));
        b_6419 = i64f(m::floor(y_6415));
        u_6420 = (x_6414 - (a_6418 as f64));
        v_6421 = (y_6415 - (b_6419 as f64));
        u_2_9547 = ((u_6420 * u_6420) * (3.0 - (2.0 * u_6420)));;
        v_2_9548 = ((v_6421 * v_6421) * (3.0 - (2.0 * v_6421)));;
        return self.f_lerp_3_0(self.f_lerp_3_0(self.f_q_905((a_6418 as f64), b_6419, p_6417, s_6416), self.f_q_905(((a_6418 + 1) as f64), b_6419, p_6417, s_6416), u_2_9547), self.f_lerp_3_0(self.f_q_905((a_6418 as f64), (b_6419 + 1), p_6417, s_6416), self.f_q_905(((a_6418 + 1) as f64), (b_6419 + 1), p_6417, s_6416), u_2_9547), v_2_9548);
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_mass_906(&self, w_6425: i64, h_6426: i64, sd_6427: i64, shape_6428: &FnV<dyn Fn(&W, f64, f64) -> f64 + '_>, sx_6429: f64, sy_6430: f64, light_6431: u16, rg_6432: f64) -> R<S14> {
        let mut A_6433: Ta<u8> = <Ta<u8>>::u();
        let mut D_6434: Ta<u8> = <Ta<u8>>::u();
        let mut x_6435: i64 = 0;
        let mut y_6436: i64 = 0;
        let mut d_6437: f64 = f64::NAN;
        let mut t_6438: i64 = 0;
        let mut k_6439: i64 = 0;
        let mut rg_2_9549: f64 = f64::NAN;
        let mut x_2_9550: i64 = 0;
        let mut t_3_9552: i64 = 0;
        let mut y_3_9554: i64 = 0;
        rg_2_9549 = { let t0 = rg_6432; if tr(t0) { t0 } else { 1.0 } };;
        A_6433 = Ta::<u8>::new(((w_6425 * h_6426) as f64));
        D_6434 = Ta::<u8>::new(((w_6425 * h_6426) as f64));
        x_6435 = 0;;
        'l1: while (x_6435 < w_6425) {
            t_6438 = (-1);;
            y_6436 = 0;;
            'l2: while (y_6436 < h_6426) {
                'c2: {
                    d_6437 = (((shape_6428.f())(self, (((x_6435 as f64) + 0.5) / (w_6425 as f64)), (((y_6436 as f64) + 0.5) / (h_6426 as f64))) + (((self.f_vn_904(((x_6435 as f64) / sx_6429), ((y_6436 as f64) / sy_6430), sd_6427, f64::NAN) - 0.5) * 0.9) * rg_2_9549)) + (((self.f_vn_904((((x_6435 as f64) / sx_6429) * 2.3), (((y_6436 as f64) / sy_6430) * 2.3), (sd_6427 + 5), f64::NAN) - 0.5) * 0.45) * rg_2_9549));;
                    if (d_6437 <= 0.0) {
                        break 'c2;
                    }
                    if (t_6438 < 0) {
                        t_6438 = y_6436;;
                    }
                    k_6439 = ((y_6436 * w_6425) + x_6435);;
                    { let t1 = k_6439; let t2 = self.call0(light_6431, (((x_6435 as f64) + 0.5) / (w_6425 as f64)), (((y_6436 as f64) + 0.5) / (h_6426 as f64)), ((y_6436 - t_6438) as f64), self.f_vn_904((((x_6435 as f64) / sx_6429) * 1.6), (((y_6436 as f64) / sy_6430) * 1.6), (sd_6427 + 9), f64::NAN), d_6437); A_6433.set(t1, t2); };
                    { let t3 = k_6439; let t4 = self.f_clamp_2_1(i64f(m::round((d_6437 * 190.0))), 1, 255); D_6434.seti(t3, t4); };
                }
                y_6436 = y_6436 + 1;
            }
            x_6435 = x_6435 + 1;
        }
        y_3_9554 = 0;;
        'l3: while (y_3_9554 < h_6426) {
            x_2_9550 = 0;;
            'l4: while (x_2_9550 < w_6425) {
                if (A_6433.geti(((y_3_9554 * w_6425) + x_2_9550)) != 0) {
                    t_3_9552 = 0;;
                    if ((x_2_9550 != 0) && (A_6433.geti((((y_3_9554 * w_6425) + x_2_9550) - 1)) != 0)) {
                        t_3_9552 = t_3_9552 + 1;
                    }
                    if ((x_2_9550 < (w_6425 - 1)) && (A_6433.geti((((y_3_9554 * w_6425) + x_2_9550) + 1)) != 0)) {
                        t_3_9552 = t_3_9552 + 1;
                    }
                    if ((y_3_9554 != 0) && (A_6433.geti((((y_3_9554 * w_6425) - w_6425) + x_2_9550)) != 0)) {
                        t_3_9552 = t_3_9552 + 1;
                    }
                    if ((y_3_9554 < (h_6426 - 1)) && (A_6433.geti((((y_3_9554 * w_6425) + w_6425) + x_2_9550)) != 0)) {
                        t_3_9552 = t_3_9552 + 1;
                    }
                    if (t_3_9552 < 2) {
                        A_6433.seti(((y_3_9554 * w_6425) + x_2_9550), 0);;
                    }
                }
                x_2_9550 = x_2_9550 + 1;
            }
            y_3_9554 = y_3_9554 + 1;
        }
        return R::new(S14 { w_: Cell::new((w_6425 as f64)), h_: Cell::new((h_6426 as f64)), a_: JC::new(A_6433.clone()), d_: JC::new(D_6434.clone()) });
    }

    fn f_hyp_902(&self, a_6394: f64, b_6395: f64) -> f64 {
        return m::sqrt(((a_6394 * a_6394) + (b_6395 * b_6395)));
    }

    fn f_build_915(&self) {
        let mut A_6489: Ta<u8> = <Ta<u8>>::u();
        let mut x_6490: i64 = 0;
        let mut y_6491: i64 = 0;
        let mut d_6492: f64 = f64::NAN;
        let mut n_6493: f64 = f64::NAN;
        let mut w_6494: f64 = f64::NAN;
        let mut u_6495: f64 = f64::NAN;
        let mut v_6496: f64 = f64::NAN;
        let mut t_6497: i64 = 0;
        let mut m_6498: R<S14> = <R<S14>>::u();
        let mut x_2_9570: i64 = 0;
        let mut x_3_9571: i64 = 0;
        let mut x_4_9572: i64 = 0;
        let mut d_3_9574: f64 = f64::NAN;
        let mut y_3_9576: i64 = 0;
        let mut y_4_9577: i64 = 0;
        self.g_MS_6299.set({ let t0: R<S14> = self.f_mass_906(46, 7, 13, &self.f_any_910(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_908(0.3, 0.7, 0.3, 0.6, 2.4), self.f_ell_908(0.66, 0.8, 0.34, 0.34, 2.0)])), 5.0, 2.4, 916, f64::NAN); let t1: R<S14> = self.f_mass_906(38, 11, 27, &self.f_any_910(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_908(0.62, 0.72, 0.28, 0.66, 2.6), self.f_ell_908(0.4, 0.82, 0.4, 0.3, 2.6)])), 4.2, 2.6, 916, f64::NAN); let t2: R<S14> = self.f_mass_906(20, 5, 31, &self.f_ell_908(0.5, 0.7, 0.45, 0.55, 2.0), 5.0, 2.0, 916, f64::NAN); let t3: R<S14> = self.f_mass_906(54, 9, 45, &{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64| -> f64 { { let mut u_6508: f64 = a0_; let mut v_6509: f64 = a1_;         let mut c_6510: f64 = f64::NAN;
        c_6510 = (0.3 + (u_6508 * 0.4));
        return ((0.85 - m::sq(((v_6509 - c_6510) / (0.36 - (0.2 * u_6508))))) - m::pow(((u_6508 - 0.45) / 0.5), 4.0));
 } }); FnV::of(r_) }, 9.0, 2.0, 916, f64::NAN); let t4: R<S14> = self.f_mass_906(50, 10, 57, &self.f_any_910(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_908(0.34, 0.5, 0.4, 0.5, 1.4), self.f_ell_908(0.7, 0.36, 0.3, 0.36, 1.4)])), 6.0, 2.6, 919, f64::NAN); let t5: R<S14> = self.f_mass_906(78, 25, 61, &self.f_any_910(&Arr::<FnV<dyn Fn(&W, f64, f64) -> f64 + '_>>::of(vec![self.f_ell_908(0.56, 0.15, 0.36, 0.2, 1.3), self.f_ell_908(0.36, 0.42, 0.2, 0.14, 1.5), self.f_ell_908(0.79, 0.42, 0.3, 0.17, 1.4), self.f_ell_908(0.42, 0.7, 0.17, 0.11, 1.6), self.f_ell_908(0.9, 0.8, 0.14, 0.11, 1.6)])), 3.4, 2.0, 917, 0.7); R::new(S15 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(<R<S14>>::u())], x: Default::default() }) });;
        A_6489 = Ta::<u8>::new(((160 * 22) as f64));
        m_6498 = self.g_MS_6299.r().d[5].get();
        x_6490 = 0;;
        'l1: while (x_6490 < 160) {
            d_6492 = ((9.0 + (8.0 * self.f_vn_904(((x_6490 as f64) / 20.0), 0.5, 4, 8.0))) + (4.0 * self.f_vn_904(((x_6490 as f64) / 5.0), 2.5, 6, 32.0)));;
            y_6491 = 0;;
            'l2: while (((y_6491 as f64) < d_6492) && (y_6491 < 22)) {
                n_6493 = (((self.f_vn_904(((x_6490 as f64) / 20.0), ((y_6491 as f64) / 5.0), 12, 8.0) * 0.75) + (self.f_vn_904(((x_6490 as f64) / 8.0), ((y_6491 as f64) / 3.0), 14, 20.0) * 0.25)) + (if ((d_6492 - (y_6491 as f64)) < 2.4) { 0.16 } else { 0.0 }));;
                A_6489.seti(((y_6491 * 160) + x_6490), (if (n_6493 < 0.36) { 1 } else { (if (n_6493 < 0.5) { 2 } else { (if (n_6493 < 0.66) { 3 } else { 4 }) }) }));;
                y_6491 = y_6491 + 1;
            }
            x_6490 = x_6490 + 1;
        }
        self.g_MS_6299.r().d[6].set(R::new(S14 { w_: Cell::new(160.0), h_: Cell::new(22.0), a_: JC::new(A_6489.clone()), d_: JC::new(<Ta<u8>>::u()) }));;
        self.g_TOP_6308.set(Ta::<u8>::new(((78 * 25) as f64)));;
        x_2_9570 = 0;;
        'l3: while (x_2_9570 < 78) {
            t_6497 = 9;;
            y_3_9576 = 0;;
            'l4: while (y_3_9576 < 25) {
                if (m_6498.a_.r().geti(((y_3_9576 * 78) + x_2_9570)) != 0) {
                    self.g_TOP_6308.r().seti(((y_3_9576 * 78) + x_2_9570), (t_6497 + 1).min(9));;
                    t_6497 = (if (t_6497 >= 9) { 9 } else { (t_6497 + 1) });;
                } else {
                    t_6497 = 0;;
                }
                y_3_9576 = y_3_9576 + 1;
            }
            x_2_9570 = x_2_9570 + 1;
        }
        x_3_9571 = 0;;
        'l5: while (x_3_9571 < 128) {
            self.g_HF_6304.set(x_3_9571, (i64f(m::round((((19.0 - (2.2 * m::exp((-(m::sq((((x_3_9571 - 34) as f64) / 15.0))))))) - (1.6 * m::exp((-(m::sq((((x_3_9571 - 84) as f64) / 20.0))))))) - (0.6 * m::sin(((x_3_9571 as f64) * 0.31)))))) as f64));;
            { let t6 = x_3_9571; let t7 = (i64f(m::round(((19.8 - (1.8 * self.f_vn_904(((x_3_9571 as f64) / 9.0), 1.0, 3, f64::NAN))) - (1.2 * self.f_vn_904(((x_3_9571 as f64) / 3.0), 4.0, 3, f64::NAN))))) as f64); self.g_HM_6305.set(t6, t7); };
            x_3_9571 = x_3_9571 + 1;
        }
        self.g_GV_6306.set(Ta::<u8>::new(((128 * 14) as f64)));;
        self.g_NZ_6307.set(Ta::<f32>::new(((128 * 14) as f64)));;
        y_4_9577 = 0;;
        'l6: while (y_4_9577 < 14) {
            x_4_9572 = 0;;
            'l7: while (x_4_9572 < 128) {
                d_3_9574 = self.f_hyp_902((((x_4_9572 - 94) as f64) / 2.3), (((y_4_9577 - 7) as f64) * 1.7));;
                u_6495 = self.f_hyp_902((((x_4_9572 - 57) as f64) / 2.1), (((y_4_9577 - 7) as f64) * 1.7));;
                w_6494 = (if (d_3_9574 < 14.5) { (d_3_9574 - 10.0) } else { (if (u_6495 < 7.0) { (u_6495 - 1.5) } else { -1.0 }) });;
                v_6496 = (Arr::<f64>::of(vec![1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0])).get(y_4_9577);;
                self.g_GV_6306.r().set(((y_4_9577 * 128) + x_4_9572), (if (w_6494 >= 0.0) { ((if ((i64f(m::floor((w_6494 * 0.8))) % 2) != 0) { 1 } else { 0 }) as f64) } else { v_6496 }));;
                { let t8 = self.g_NZ_6307.get(); let t9 = ((y_4_9577 * 128) + x_4_9572); let t10 = self.f_clamp_2_0(((self.f_vn_904(((x_4_9572 as f64) / 9.0), ((y_4_9577 as f64) / 2.4), 41, f64::NAN) * 0.7) + (self.f_vn_904(((x_4_9572 as f64) / 3.4), ((y_4_9577 as f64) / 1.4), 43, f64::NAN) * 0.3)), 0, 1); t8.set(t9, t10); };
                x_4_9572 = x_4_9572 + 1;
            }
            y_4_9577 = y_4_9577 + 1;
        }
    }

    fn f_mats_965(&self) {
        let mut y_6970: i64 = 0;
        let mut x_6971: i64 = 0;
        let mut u_6972: f64 = f64::NAN;
        let mut d_6973: f64 = f64::NAN;
        let mut bd_6974: bool = false;
        let mut v_6975: i64 = 0;
        self.g_MT_6365.set(Ta::<u8>::new(((128 * 17) as f64)));;
        y_6970 = 47;
        'l1: while (y_6970 < 64) {
            x_6971 = 0;
            'l2: while (x_6971 < 128) {
                u_6972 = ((((x_6971 - 64) as f64) / ((y_6970 - 21) as f64)) * 43.0);
                d_6973 = m::abs((m::abs(u_6972) - 36.0));
                bd_6974 = (d_6973 < (1.35 + (((y_6970 - 47) as f64) * 0.01)));
                v_6975 = (if (y_6970 == 47) { 5 } else { (if bd_6974 { 3 } else { (if (((y_6970 * 7) % 3) == 0) { 1 } else { 0 }) }) });
                if ((!bd_6974 && (m::abs(u_6972) < 34.0)) && (y_6970 == 59)) {
                    v_6975 = 4;;
                }
                self.g_MT_6365.r().seti((((y_6970 - 47) * 128) + x_6971), v_6975);;
                x_6971 = x_6971 + 1;
            }
            y_6970 = y_6970 + 1;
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
            let _ = a_4333.clone().push(self.call1(fn_4332, (i_4334 as f64)));
            i_4334 = i_4334 + 1;
        }
        return a_4333.clone();
    }

    fn f_newState_979(&self) -> R<S6> {
        return { let t0: R<S17> = self.f_make_595(&R::new(S16 { id_: Cell::new(Sym(134)), x0_: Cell::new(6.0), x1_: Cell::new(106.0), y0_: Cell::new(3.0), y1_: Cell::new(19.0), top_: Cell::new(2.0), base_: Cell::new(13.0), ground_: Cell::new(18.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(136)), free_: Cell::new([10.0, 64.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(135)) })); let t1: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t2: Arr<R<S19>> = self.f_grid_642(5, 980); let t3: Arr<R<S19>> = self.f_grid_642(96, 981); let t4: Arr<R<S19>> = self.f_grid_642(22, 982); let t5: Arr<R<S19>> = self.f_grid_642(9, 983); let t6: Arr<R<S19>> = self.f_grid_642(18, 984); let t7: R<S20> = R::new(S20 { f_: Cell::new(0.35), s_: Cell::new((-1.0 + 1e-9)), q_: Cell::new(1e-9) }); let t8: R<S21> = R::new(S21 { t_: Cell::new((9.0 + 1e-9)), a_: Cell::new(1e-9), x_: Cell::new(74.0), n_: Cell::new(0.0), on_: Cell::new(0.0) }); let t9: R<S22> = R::new(S22 { m_: Cell::new(0.0), x_: Cell::new(1e-9), x0_: Cell::new((-8.0 + 1e-9)), t_: Cell::new(1e-9), t2_: Cell::new(1e-9), n_: Cell::new(0.0), hx_: Cell::new((5.0 + 1e-9)), hy_: Cell::new((-18.0 + 1e-9)) }); let t10: R<S23> = R::new(S23 { x_: Cell::new(20.5), v_: Cell::new(1e-9) }); let t11: R<S23> = R::new(S23 { x_: Cell::new(100.5), v_: Cell::new(1e-9) }); let t12: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u(); let t13: f64 = 1e-9; let t14: f64 = 30.1; let t15: f64 = 1e-9; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 1e-9; R::new(S6 { sfr_: JC::new(t0), q_: JC::new(t1), cl_: JC::new(t2), pr_: JC::new(t3), lv_: JC::new(t4), rl_: JC::new(t5), hb_: JC::new(t6), fo_: JC::new(t7), ld_: JC::new(t8), he_: JC::new(t9), pl_: JC::new(t10), pr2_: JC::new(t11), L_: JC::new(t12), dr_: Cell::new(t13), sd_: Cell::new(t14), swp_: Cell::new(t15), swy_: Cell::new(t16), lan_: Cell::new(t17), hl_: Cell::new(t18), bd_: Cell::new(t19) }) };
    }

    fn f_es_978_0(&self, id_7085: Sym, v_7086: f64, r_7087: f64) -> f64 {
        let mut z_7088: Arr<f64> = <Arr<f64>>::u();
        let mut f_7089: f64 = f64::NAN;
        z_7088 = self.g_ST_6292.r().q_.r().get((id_7085.0 as f64));
        if !z_7088.clone().some() {
            z_7088 = { let t0 = (self.g_ST_6292.r().q_.get()); let t1 = id_7085; let t2 = Arr::<f64>::of(vec![(v_7086 + 1e-9), (v_7086 + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7089 = (1.0 - m::exp(((-self.g_DT_6290.get()) * { let t3 = r_7087; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7088.get(0); let t5 = (t4 + ((v_7086 - z_7088.get(0)) * f_7089)); z_7088.set(0, t5);  };
        {  let t6 = z_7088.get(1); let t7 = (t6 + ((z_7088.get(0) - z_7088.get(1)) * f_7089)); z_7088.set(1, t7);  };
        return z_7088.get(1);
    }

    fn f_pc_987(&self, j_7115: i64, Lg_7108: &Arr<Ta<f64>>) -> Arr<f64> {
        return Arr::<f64>::of(vec![Lg_7108.at(1).get((j_7115 * 3)), Lg_7108.at(1).get(((j_7115 * 3) + 1)), Lg_7108.at(1).get(((j_7115 * 3) + 2))]);
    }

    fn f_es_978_1(&self, id_7085: Sym, v_7086: i64, r_7087: f64) -> f64 {
        let mut z_7088: Arr<f64> = <Arr<f64>>::u();
        let mut f_7089: f64 = f64::NAN;
        z_7088 = self.g_ST_6292.r().q_.r().get((id_7085.0 as f64));
        if !z_7088.clone().some() {
            z_7088 = { let t0 = (self.g_ST_6292.r().q_.get()); let t1 = id_7085; let t2 = Arr::<f64>::of(vec![((v_7086 as f64) + 1e-9), ((v_7086 as f64) + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7089 = (1.0 - m::exp(((-self.g_DT_6290.get()) * { let t3 = r_7087; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7088.get(0); let t5 = (t4 + (((v_7086 as f64) - z_7088.get(0)) * f_7089)); z_7088.set(0, t5);  };
        {  let t6 = z_7088.get(1); let t7 = (t6 + ((z_7088.get(0) - z_7088.get(1)) * f_7089)); z_7088.set(1, t7);  };
        return z_7088.get(1);
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hsh_901_1(&self, n_6392: i64) -> f64 {
        let mut s_6393: f64 = f64::NAN;
        s_6393 = (m::sin((((n_6392 as f64) * 127.1) + 5.3)) * 43758.5453);
        return (s_6393 - (i64f(m::floor(s_6393)) as f64));
    }

    fn f_gust_985(&self, z_7094: f64) -> f64 {
        let mut n_7095: i64 = 0;
        let mut p_7096: f64 = f64::NAN;
        n_7095 = i64f(m::floor((z_7094 / 6.5)));
        p_7096 = ((z_7094 / 6.5) - (n_7095 as f64));
        return ((self.f_smooth01_150(p_7096, 0.08, 0.32) * (1.0 - self.f_smooth01_150(p_7096, 0.45, 0.92))) * (0.75 + (0.25 * self.f_hsh_901_1(n_7095))));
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
        let mut i_2_8363: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8363 = (K_3783 - 1);;
        'l2: while (i_2_8363 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8363) * ((i_2_8363 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8363);;
            o_3795.set(i_2_8363, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8363 = i_2_8363 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(148) } };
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
        let mut j_2_8347: i64 = 0;
        let mut f_2_8348: f64 = f64::NAN;
        let mut g_2_8349: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8348 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8349 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8347 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8348)) + (l_g_NZ_3703.get((a_3745 + j_2_8347)) * f_2_8348)) * (1.0 - g_2_8349)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8348)) + (l_g_NZ_3703.get((b_3746 + j_2_8347)) * f_2_8348)) * g_2_8349));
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
        let mut y_2_8366: i64 = 0;
        let mut y_3_8367: i64 = 0;
        let mut y_4_8368: i64 = 0;
        let mut y_5_8369: i64 = 0;
        let mut y_6_8370: i64 = 0;
        let mut x_3_8372: i64 = 0;
        let mut x_4_8373: i64 = 0;
        let mut x_5_8374: i64 = 0;
        let mut d_3_8376: f64 = f64::NAN;
        let mut c_3_8378: i64 = 0;
        let mut c_4_8379: i64 = 0;
        let mut c_5_8380: i64 = 0;
        let mut b_3_8382: f64 = f64::NAN;
        let mut a_3_8384: f64 = f64::NAN;
        let mut a_4_8385: f64 = f64::NAN;
        let mut i_3_8387: i64 = 0;
        let mut i_4_8388: i64 = 0;
        let mut i_5_8389: i64 = 0;
        let mut p_3_8391: i64 = 0;
        let mut p_4_8392: f64 = f64::NAN;
        let mut j_3_8394: i64 = 0;
        let mut j_4_8395: i64 = 0;
        let mut q_3_8397: i64 = 0;
        let mut q_4_8398: f64 = f64::NAN;
        let mut g_3_8400: i64 = 0;
        let mut g_4_8401: f64 = f64::NAN;
        let mut g_5_8402: f64 = f64::NAN;
        let mut g_6_8403: f64 = f64::NAN;
        let mut g_7_8404: f64 = f64::NAN;
        let mut g_8_8405: f64 = f64::NAN;
        let mut e_3_8407: f64 = f64::NAN;
        let mut e_4_8408: R<S29> = <R<S29>>::u();
        let mut hi_3_8411: f64 = f64::NAN;
        let mut lo_3_8413: f64 = f64::NAN;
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
                g_3_8400 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8400, (a_3813 / d_3816));;
                    H_3822.set(g_3_8400, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8400, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8407 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8407 > 1.01) {
            i_3_8387 = 0;;
            'l5: while (i_3_8387 < A_3821.len()) {
                { let t0 = i_3_8387; let t1 = self.f_cl_590_1((0.45 + ((H_3822.get(i_3_8387) - 0.45) * e_3_8407)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8387; let t3 = self.f_cl_590_1((0.4 + ((U_3823.get(i_3_8387) - 0.4) * e_3_8407)), 0, 1); U_3823.set(t2, t3); };
                i_3_8387 = i_3_8387 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S18 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S29>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8372 = 0;;
        'l6: while (x_3_8372 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8372; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8372; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8366 = 0;;
            'l7: while (y_2_8366 < h_3806) {
                if (A_3821.get(((((y_2_8366 + 1) * s_3807) + x_3_8372) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8372) < 0) {
                        m_3824.ty_.r().seti(x_3_8372, y_2_8366);;
                    }
                    m_3824.by_.r().seti(x_3_8372, y_2_8366);;
                }
                y_2_8366 = y_2_8366 + 1;
            }
            x_3_8372 = x_3_8372 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S29>>::of(vec![]));;
        i_4_8388 = 0;;
        'l8: while (i_4_8388 < 2) {
            c_3_8378 = 0;; y_3_8367 = 1;;
            'l9: while (y_3_8367 <= h_3806) {
                if (A_3821.get(((y_3_8367 * s_3807) + (if (i_4_8388 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8378 = c_3_8378 + 1;
                }
                y_3_8367 = y_3_8367 + 1;
            }
            q_3_8397 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8388; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8378 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_2((((c_3_8378 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8408 = R::new(S29 { p_: JC::new(Ta::<i32>::new(((q_3_8397 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8397 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8397 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8397 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8408.clone());
            d_3_8376 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8388 * 40) as f64));;
            x_4_8373 = 0;;
            'l10: while (x_4_8373 < q_3_8397) {
                u_3802 = (((x_4_8373 as f64) + 0.5) / (q_3_8397 as f64));;
                j_3_8394 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8373 as f64) * 1.35)))));;
                if (i_4_8388 != 0) {
                    j_3_8394 = ((w_3805 - 1) - j_3_8394);;
                }
                g_4_8401 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8384 = self.f_cl_590_2((m::pow(g_4_8401, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8373 as f64) * 0.17) / sx_3803) + d_3_8376), 3.0) * 2.0) + self.f_nz_591(((((x_4_8373 as f64) * 0.45) / sx_3803) + d_3_8376), 9.0))))), 0.05, 1);;
                a_4_8385 = (1.0 - ((1.0 - a_3_8384) * m::min(1.0, ((x_4_8373 as f64) / 3.0))));;
                b_3_8382 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8373 as f64) * 0.09) / sx_3803) + d_3_8376), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8368 = (h_3806 - 1);;
                'l11: while (y_4_8368 >= 0) {
                    if (A_3821.get(((((y_4_8368 + 1) * s_3807) + j_3_8394) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8368 as f64);;
                        }
                        lo_3826 = (y_4_8368 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8368 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8368 = y_4_8368 - 1;
                }
                if ((x_4_8373 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8373 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8408.m_.r().set(x_4_8373, (0.85 * m::min(1.0, (((x_4_8373 + 1) as f64) / 4.0))));;
                y_5_8369 = 0;;
                'l12: while (y_5_8369 < h_3806) {
                    'c12: {
                        g_5_8402 = (b_3_8382 + ((((y_5_8369 as f64) + 0.5) - b_3_8382) / (if ((y_5_8369 as f64) < b_3_8382) { a_4_8385 } else { (0.2 + (0.8 * a_4_8385)) })));;
                        p_3_8391 = i64f(m::floor(g_5_8402));;
                        if (((p_3_8391 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8391 > (-5))) {
                            p_3_8391 = 0;;
                        }
                        c_4_8379 = ((y_5_8369 * q_3_8397) + x_4_8373);;
                        if ((p_3_8391 < 0) || (p_3_8391 >= h_3806)) {
                            e_4_8408.k_.r().seti(c_4_8379, 0);;
                            break 'c12;
                        }
                        e_4_8408.p_.r().seti(c_4_8379, ((p_3_8391 * w_3805) + j_3_8394));;
                        g_6_8403 = ((0.5 + (self.f_nz_591((((((x_4_8373 as f64) * 0.1) / sx_3803) + ((y_5_8369 as f64) * 0.05)) + d_3_8376), ((((y_5_8369 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8373 as f64) * 0.31) / sx_3803) + d_3_8376), ((((y_5_8369 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8408.k_.get(); let t15 = c_4_8379; let t16 = self.f_cl_590_1((((g_6_8403 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8391 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8408.k_.get(); let t18 = c_4_8379; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_1((1.0 - ((x_4_8373 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8404 = self.f_cl_590_1((((p_3_8391 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8408.v_.get(); let t22 = c_4_8379; let t23 = (7.4 * self.f_cl_590_2((((0.86 - (0.72 * g_7_8404)) + (0.4 * self.f_nz_591(((((x_4_8373 as f64) * 0.13) / sx_3803) + d_3_8376), ((((y_5_8369 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8388 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8369 = y_5_8369 + 1;
                }
                x_4_8373 = x_4_8373 + 1;
            }
            i_4_8388 = i_4_8388 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8389 = 0;;
        'l13: while (i_5_8389 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8389)) {
                y_6_8370 = 0;;
                'l14: while (y_6_8370 < h_3806) {
                    'c14: {
                        x_5_8374 = 0;;
                        'l15: while ((x_5_8374 < w_3805) && (A_3821.get((((y_6_8370 + 1) * s_3807) + (if (i_5_8389 != 0) { (w_3805 - x_5_8374) } else { (x_5_8374 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8370 * w_3805) + (if (i_5_8389 != 0) { ((w_3805 - 1) - x_5_8374) } else { x_5_8374 })), 1);;
                            x_5_8374 = x_5_8374 + 1;
                        }
                        if (x_5_8374 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8395 = 0;;
                        'l16: while ((j_4_8395 < 26) && ((x_5_8374 + j_4_8395) < w_3805)) {
                            c_5_8380 = (if (i_5_8389 != 0) { (((w_3805 - 1) - x_5_8374) - j_4_8395) } else { (x_5_8374 + j_4_8395) });;
                            g_8_8405 = ((0.45 + (self.f_nz_591(((((c_5_8380 as f64) * 0.09) / sx_3803) + ((i_5_8389 * 40) as f64)), ((((y_6_8370 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8380 as f64) * 0.3) / sx_3803), ((((y_6_8370 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8370 * w_3805) + c_5_8380); let t26 = m::max(m_3824.F_.r().get(((y_6_8370 * w_3805) + c_5_8380)), (1.0 - self.f_cl_590_1((((j_4_8395 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_3(g_8_8405, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8370 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8380 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_1(((((y_6_8370 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8395 = j_4_8395 + 1;
                        }
                    }
                    y_6_8370 = y_6_8370 + 1;
                }
            }
            i_5_8389 = i_5_8389 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8392 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8398 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8392) + (((v3_3801 - 0.5) * q_4_8398) * 0.4)));;
        lo_3_8413 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8411 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8413 = { let a_ = f_3796.rest_.get(); hi_3_8411 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_0(f_3796.rest_.get(), lo_3_8413, hi_3_8411))) as f64); f_3796.rest_.set(t27); };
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
        let mut w_2_8414: f64 = f64::NAN;
        let mut p_2_8415: i64 = 0;
        let mut p_3_8416: f64 = f64::NAN;
        let mut p_4_8417: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8418: i64 = 0;
        let mut a_3_8419: f64 = f64::NAN;
        let mut u_2_8420: f64 = f64::NAN;
        let mut u_3_8421: f64 = f64::NAN;
        let mut u_4_8422: f64 = f64::NAN;
        let mut i_3_8424: i64 = 0;
        let mut k_3_8426: f64 = f64::NAN;
        let mut k_4_8427: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8414 = self.f_cl_590_0(w_3831, 0.0, 1.0);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8414 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8414) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8414);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8414);;
        u_3834 = self.f_cl_590_1(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8414 < 0.004)) {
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
        if ((w_2_8414 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8414 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8418 = 0;;
            'l1: while (a_2_8418 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8418 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8415 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8415 > 0) && ((p_2_8415 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8415) - m_3838.ty_.r().geti(p_2_8415)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8418 = a_2_8418 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8416 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8416) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8416) as f64)) + (((m_3838.by_.r().getif(p_3_8416) - m_3838.ty_.r().getif(p_3_8416)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8419 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8417 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8417 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8424 = 0;;
            'l2: while (i_3_8424 < p_4_8417.len()) {
                'c2: {
                    u_2_8420 = (f_3830.ub_.get() - p_4_8417.at(i_3_8424)[0]);;
                    if (u_2_8420 < 0.0) {
                        break 'c2;
                    }
                    u_3_8421 = ((if (u_2_8420 < 0.07) { (u_2_8420 / 0.07) } else { m::exp(((-(u_2_8420 - 0.07)) * 4.2)) }) * p_4_8417.at(i_3_8424)[1]);;
                    if (u_3_8421 >= a_3_8419) {
                        a_3_8419 = u_3_8421;;
                        {  let t16 = ((if (((i_3_8424 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8424) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8424 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8424 = i_3_8424 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8422 = ((f_3830.ub_.get() - p_4_8417.at(1)[0]) - 0.03);;
                k_3_8426 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8422 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8422 < k_3_8426) { 1.0 } else { m::exp(((-(u_4_8422 - k_3_8426)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8427 = (self.f_cl_590_1(((w_2_8414 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8419 < 0.02) { 1e-9 } else { (a_3_8419 * k_4_8427) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8427)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_pulse_912(&self, v_6464: f64) -> f64 {
        return (if (v_6464 < 0.0) { 0.0 } else { (if (v_6464 < 0.2) { (v_6464 / 0.2) } else { m::exp(((-(v_6464 - 0.2)) * 2.4)) }) });
    }

    fn f_lerp_3_1(&self, a_321: i64, b_322: i64, t_323: f64) -> f64 {
        return ((a_321 as f64) + (((b_322 - a_321) as f64) * t_323));
    }

    fn f_C_1_1(&self, h_315: &Arr<f64>) -> Arr<f64> {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315.clone();
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7200: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7201: Arr<f64> = <Arr<f64>>::u();
        a_2_7200 = self.f_C_1_1(&a_324);;
        b_2_7201 = self.f_C_1_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7200.get(0) + ((b_2_7201.get(0) - a_2_7200.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7200.get(1) + ((b_2_7201.get(1) - a_2_7200.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7200.get(2) + ((b_2_7201.get(2) - a_2_7200.get(2)) * t_326)))) as f64)]);
    }

    fn f_ease_986(&self, page_7097: Sym, tn_7098: i64) -> R<S10> {
        let mut st_7099: R<S6> = <R<S6>>::u();
        let mut dt_7100: f64 = f64::NAN;
        let mut t_7101: f64 = f64::NAN;
        let mut pg_7102: Sym = Sym(0);
        let mut i_7103: i64 = 0;
        let mut q_7104: i64 = 0;
        let mut w_7105: f64 = f64::NAN;
        let mut tp_7106: Arr<f64> = <Arr<f64>>::u();
        let mut f5_7107: f64 = f64::NAN;
        let mut Lg_7108: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u();
        let mut g_7109: Ta<f64> = <Ta<f64>>::u();
        let mut gr_7110: Arr<f64> = <Arr<f64>>::u();
        let mut G_7112: R<S10> = <R<S10>>::u();
        let mut fn_7113: i64 = 0;
        let mut fv_7114: f64 = f64::NAN;
        let mut i_2_9771: i64 = 0;
        let mut w_2_9772: f64 = f64::NAN;
        st_7099 = self.g_ST_6292.get();
        dt_7100 = self.g_DT_6290.get();
        t_7101 = self.g_TT_6289.get();
        pg_7102 = self.st.cat(page_7097, self.st.num((tn_7098 as f64)));
        tp_7106 = self.g_PAL_6276.dg(pg_7102);
        f5_7107 = (1.0 - m::exp(((-dt_7100) * 0.5)));
        Lg_7108 = { let t0 = st_7099.L_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<Ta<f64>>::of(vec![Ta::<f64>::from(&tp_7106), Ta::<f64>::from(&tp_7106)]); st_7099.L_.set(t1.clone()); t1 } } };
        g_7109 = Ta::<f64>::new(14.0);
        gr_7110 = self.g_GR_6279.dg(page_7097);
        i_7103 = 0;;
        'l1: while (i_7103 < 27) {
            { let t2 = Lg_7108.get(0); let t3 = i_7103; let t4 = t2.get(t3); let t5 = (t4 + ((tp_7106.get(i_7103) - Lg_7108.at(0).get(i_7103)) * f5_7107)); t2.set(t3, t5);  };
            { let t6 = Lg_7108.get(1); let t7 = i_7103; let t8 = t6.get(t7); let t9 = (t8 + ((Lg_7108.at(0).get(i_7103) - Lg_7108.at(1).get(i_7103)) * f5_7107)); t6.set(t7, t9);  };
            i_7103 = i_7103 + 1;
        }
        i_2_9771 = 0;;
        'l2: while (i_2_9771 < 14) {
            { let t10 = i_2_9771; let t11 = self.f_es_978_0(self.g_GN_6278.get(i_2_9771), gr_7110.get(i_2_9771), (if (((i_2_9771 == 4) || (i_2_9771 == 5)) || (i_2_9771 > 10)) { 0.3 } else { 0.45 })); g_7109.set(t10, t11); };
            i_2_9771 = i_2_9771 + 1;
        }
        G_7112 = { let a_ = { let t12: Sym = page_7097; let t13: Sym = pg_7102; let t14: f64 = (tn_7098 as f64); let t15: Ta<f64> = g_7109.clone(); let t16: Arr<f64> = self.f_pc_987(0, &Lg_7108); let t17: Arr<f64> = self.f_pc_987(1, &Lg_7108); let t18: Arr<f64> = self.f_pc_987(2, &Lg_7108); let t19: Arr<f64> = self.f_pc_987(3, &Lg_7108); let t20: Arr<f64> = self.f_pc_987(4, &Lg_7108); let t21: Arr<f64> = self.f_pc_987(5, &Lg_7108); let t22: Arr<f64> = self.f_pc_987(6, &Lg_7108); let t23: Arr<f64> = self.f_pc_987(7, &Lg_7108); let t24: Arr<f64> = self.f_pc_987(8, &Lg_7108); let t25: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t26: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t27: f64 = self.st.code_at(page_7097, 0.0); let t28: f64 = g_7109.get(6); let t29: f64 = 0.0; let t30: f64 = 0.0; let t31: f64 = 0.0; let t32: f64 = 0.0; let t33: f64 = 0.0; let t34: f64 = 0.0; let t35: f64 = 0.0; let t36: f64 = 1e-9; let t37: f64 = 0.0; let t38: f64 = 0.0; let t39: f64 = 0.0; let t40: f64 = 1e-9; let t41: f64 = 1e-9; let t42: f64 = 0.0; let t43: f64 = 0.0; let t44: f64 = 0.0; let t45: f64 = 0.0; let t46: f64 = 0.0; let t47: Arr<f64> = <Arr<f64>>::u(); let t48: Arr<f64> = <Arr<f64>>::u(); let t49: Arr<f64> = <Arr<f64>>::u(); let t50: Arr<f64> = <Arr<f64>>::u(); let t51: Arr<f64> = <Arr<f64>>::u(); let t52: Arr<f64> = <Arr<f64>>::u(); let t53: Arr<f64> = <Arr<f64>>::u(); let t54: f64 = 0.0; let t55: f64 = 0.0; let t56: f64 = 0.0; let t57: f64 = 0.0; let t58: [f64; 3] = <[f64; 3]>::u(); let t59: Ta<f32> = <Ta<f32>>::u(); let t60: Ta<f32> = <Ta<f32>>::u(); let t61: f64 = 0.0; let t62: f64 = 0.0; R::new(S10 { page_: Cell::new(t12), pg_: Cell::new(t13), tn_: Cell::new(t14), g_: JC::new(t15), s0_: JC::new(t16), s1_: JC::new(t17), hf_: JC::new(t18), hm_: JC::new(t19), gr_: JC::new(t20), lt_: JC::new(t21), lr_: JC::new(t22), bm_: JC::new(t23), ppc_: JC::new(t24), mA_: JC::new(t25), mO_: JC::new(t26), pn_: Cell::new(t27), fg_: Cell::new(t28), xl_: Cell::new(t29), xr_: Cell::new(t30), du_: Cell::new(t31), ni_: Cell::new(t32), warm_: Cell::new(t33), pw_: Cell::new(t34), pool_: Cell::new(t35), fl_: Cell::new(t36), gu_: Cell::new(t37), gp_: Cell::new(t38), sh_: Cell::new(t39), shl_: Cell::new(t40), shr_: Cell::new(t41), sy_: Cell::new(t42), sa_: Cell::new(t43), my_: Cell::new(t44), ma_: Cell::new(t45), bo_: Cell::new(t46), skA_: JC::new(t47), skB_: JC::new(t48), shc_: JC::new(t49), wdc_: JC::new(t50), wd1_: JC::new(t51), wd2_: JC::new(t52), wd3_: JC::new(t53), sA_: Cell::new(t54), flut_: Cell::new(t55), gls_: Cell::new(t56), gly_: Cell::new(t57), glc_: Cell::new(t58), pl_: JC::new(t59), pcs_: JC::new(t60), lf_: Cell::new(t61), dif_: Cell::new(t62), ps_: Cell::new(f64::NAN) }) }; self.g_G0_6293.set(a_.clone()); a_ };
        {  let t63 = self.f_es_978_1(Sym(141), (if (tn_7098 == 1) { 1 } else { 0 }), f64::NAN); G_7112.du_.set(t63); };
        {  let t64 = self.f_es_978_1(Sym(142), (if (tn_7098 == 2) { 1 } else { 0 }), f64::NAN); G_7112.ni_.set(t64); };
        {  let t65 = (self.f_es_978_0(Sym(143), { let t66 = self.g_WARM_6383.dg(pg_7102); if tr(t66) { t66 } else { 0.01 } }, 0.7) * (1.0 + (0.02 * m::sin((t_7101 * 1.9))))); G_7112.warm_.set(t65); };
        {  let t67 = self.f_es_978_1(Sym(144), (if (page_7097 == Sym(82)) { 1 } else { 0 }), f64::NAN); G_7112.pw_.set(t67); };
        {  let t68 = self.f_es_978_0(Sym(145), { let t69 = self.g_LAN_6384.dg(pg_7102); if tr(t69) { t69 } else { 0.0 } }, 0.4); st_7099.lan_.set(t68); };
        {  let t70 = st_7099.sd_.get(); let t71 = (t70 + (dt_7100 * 0.24)); st_7099.sd_.set(t71);  };
        G_7112.pool_.set((62.0 + (34.0 * m::sin(st_7099.sd_.get()))));;
        w_7105 = g_7109.get(10);;
        {  let t72 = (self.f_gust_985(t_7101) * self.f_clamp_2_0(((w_7105 * 1.4) - 0.2), 0, 1)); G_7112.gu_.set(t72); };
        {  let t73 = (self.f_gust_985((t_7101 - 0.5)) * self.f_clamp_2_0(((w_7105 * 1.4) - 0.2), 0, 1)); G_7112.gp_.set(t73); };
        {  let t74 = st_7099.dr_.get(); let t75 = (t74 + (dt_7100 * (1.0 + (w_7105 * 5.0)))); st_7099.dr_.set(t75);  };
        {  let t76 = st_7099.swp_.get(); let t77 = (t76 + (dt_7100 * (0.8 + (w_7105 * 1.9)))); st_7099.swp_.set(t77);  };
        {  let t78 = ((((-w_7105) * (1.2 + (2.6 * self.f_gust_985(t_7101)))) - ((w_7105 * m::sin((st_7099.swp_.get() * 1.9))) * 0.9)) + (m::sin(st_7099.swp_.get()) * 0.75)); st_7099.swy_.set(t78); };
        {  let t79 = self.f_es_978_1(Sym(146), (if (page_7097 == Sym(74)) { 1 } else { 0 }), 0.3); st_7099.hl_.set(t79); };
        {  let t80 = self.f_es_978_1(Sym(147), (if (re_test("[CPO]", &self.st.str(page_7097)) && (tn_7098 < 2)) { 1 } else { 0 }), 0.8); st_7099.bd_.set(t80); };
        fn_7113 = i64f(m::floor((t_7101 / 7.4)));
        fv_7114 = (((t_7101 - ((fn_7113 as f64) * 7.4)) - 1.0) - (self.f_hsh_901_1(fn_7113) * 1.2));
        let _ = self.f_step_599(&st_7099.sfr_.get(), g_7109.get(9), t_7101);
        {  let t81 = ((self.f_es_978_0(Sym(149), (if (page_7097 == Sym(85)) { 0.75 } else { 0.0 }), f64::NAN) * vg(&([1.0, 0.85, 1.0, 0.8, 0.95]), (fn_7113 % 5))) * self.f_pulse_912(fv_7114)); G_7112.fl_.set(t81); };
        G_7112.fl_.set(m::max(G_7112.fl_.get(), (if tr(st_7099.sfr_.r().on_.get()) { (st_7099.sfr_.r().flash_.get() * 0.6) } else { 0.0 })));;
        {  let t82 = (((self.f_clamp_2_0((g_7109.get(0) * 1.6), 0, 1) * (1.0 - g_7109.get(9))) * self.f_clamp_2_0((G_7112.du_.get() * 3.0), 0, 1)) * self.f_clamp_2_0((1.0 - (G_7112.ni_.get() * 1.6)), 0, 1)); G_7112.sa_.set(t82); };
        {  let t83 = (14.0 + ((1.0 - G_7112.du_.get()) * self.f_lerp_3_1((-16), 26, self.f_clamp_2_0((G_7112.ni_.get() * 4.0), 0, 1)))); G_7112.sy_.set(t83); };
        {  let t84 = ((self.f_clamp_2_0(((g_7109.get(0) * 3.0) - 0.3), 0, 1) * (1.0 - g_7109.get(9))) * self.f_clamp_2_0(((G_7112.ni_.get() * 2.0) - 1.0), 0, 1)); G_7112.ma_.set(t84); };
        G_7112.my_.set((10.0 + ((1.0 - G_7112.ni_.get()) * 34.0)));;
        q_7104 = 24;;
        w_2_9772 = ((t_7101 + 5.0) % (q_7104 as f64));;
        {  let t85 = (self.f_smooth01_150(w_2_9772, 15.0, 17.5) * (1.0 - self.f_smooth01_150(w_2_9772, 20.5, 22.5))); G_7112.bo_.set(t85); };
        {  let t86 = self.f_mix_4(&G_7112.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.22); G_7112.skA_.set(t86); };
        {  let t87 = self.f_mix_4(&G_7112.s0_.get(), &Arr::of(vec![44.0, 52.0, 88.0]), 0.14); G_7112.skB_.set(t87); };
        {  let t88 = self.f_es_978_1(Sym(150), (if ((page_7097 == Sym(85)) || (page_7097 == Sym(70))) { 1 } else { 0 }), 0.7); G_7112.sh_.set(t88); };
        {  let t89 = self.f_es_978_1(Sym(151), (if (page_7097 == Sym(85)) { 46 } else { (if (page_7097 == Sym(70)) { 38 } else { 42 }) }), f64::NAN); G_7112.shl_.set(t89); };
        G_7112.shr_.set(128.0);;
        return G_7112.clone();
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_glide_976(&self, p_7078: &R<S23>, to_7079: f64) {
        let mut d_7080: f64 = f64::NAN;
        let mut v_7081: f64 = f64::NAN;
        let mut a_7082: f64 = f64::NAN;
        d_7080 = (to_7079 - p_7078.x_.get());
        v_7081 = (((if (d_7080 < 0.0) { (-1) } else { 1 }) as f64) * m::min(13.0, m::sqrt((m::abs(d_7080) * 9.0))));
        a_7082 = (9.0 * self.g_DT_6290.get());
        if ((m::abs(d_7080) < 0.15) && (m::abs(p_7078.v_.get()) < 1.0)) {
            p_7078.v_.set(1e-9);;
            p_7078.x_.set((to_7079 + 1e-9));;
            return;
        }
        {  let t0 = p_7078.v_.get(); let t1 = (t0 + self.f_clamp_2_2((v_7081 - p_7078.v_.get()), (-a_7082), a_7082)); p_7078.v_.set(t1);  };
        {  let t2 = p_7078.x_.get(); let t3 = (t2 + (p_7078.v_.get() * self.g_DT_6290.get())); p_7078.x_.set(t3);  };
    }

    fn f_slide_977(&self, G_7083: &R<S10>) {
        let mut n_7084: [f64; 2] = <[f64; 2]>::u();
        n_7084 = self.g_GO_6380.dg(G_7083.page_.get());
        if self.g_FIRST_6291.get() {
            self.g_ST_6292.r().pl_.r().x_.set((n_7084[0] + 1e-9));;
            self.g_ST_6292.r().pr2_.r().x_.set((n_7084[1] + 1e-9));;
        }
        self.f_glide_976(&self.g_ST_6292.r().pl_.get(), n_7084[0]);
        self.f_glide_976(&self.g_ST_6292.r().pr2_.get(), n_7084[1]);
    }

    fn f_fountStep_937(&self, G_6693: &R<S10>) {
        let mut g_6694: Ta<f64> = <Ta<f64>>::u();
        let mut F_6695: R<S20> = <R<S20>>::u();
        g_6694 = G_6693.g_.get();
        F_6695 = self.g_ST_6292.r().fo_.get();
        if (F_6695.s_.get() < 0.0) {
            {  let t0 = F_6695.f_.get(); let t1 = (t0 + (self.g_DT_6290.get() * ((0.2 + (g_6694.get(1) * 0.42)) + (g_6694.get(8) * 0.2)))); F_6695.f_.set(t1);  };
            if (F_6695.f_.get() >= 1.0) {
                F_6695.s_.set(1e-9);;
                F_6695.f_.set((1.0 - 1e-9));;
            }
        } else {
            {  let t2 = F_6695.s_.get(); let t3 = (t2 + self.g_DT_6290.get()); F_6695.s_.set(t3);  };
            if (F_6695.s_.get() > 0.35) {
                F_6695.f_.set(m::max(1e-9, (F_6695.f_.get() - (self.g_DT_6290.get() * 1.7))));;
            }
            if (F_6695.s_.get() > 1.7) {
                F_6695.s_.set((-1.0 + 1e-9));;
                F_6695.f_.set(1e-9);;
            }
        }
        F_6695.q_.set((if (F_6695.s_.get() < 0.0) { 0.0 } else { (if (F_6695.s_.get() < 0.35) { ((F_6695.s_.get() * F_6695.s_.get()) / 0.1225) } else { (if (F_6695.s_.get() < 1.05) { 1.0 } else { (if (F_6695.s_.get() < 1.3) { (1.0 - ((F_6695.s_.get() - 1.05) / 0.25)) } else { ((-0.09) * m::sin(((F_6695.s_.get() - 1.3) * 7.85))) }) }) }) }));;
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_loadStep_943(&self, G_6766: &R<S10>) {
        let mut d_6767: R<S21> = <R<S21>>::u();
        let mut q_6768: f64 = f64::NAN;
        d_6767 = self.g_ST_6292.r().ld_.get();
        q_6768 = (G_6766.g_.r().get(4) + (G_6766.g_.r().get(5) * 0.7));
        {  let t0 = d_6767.t_.get(); let t1 = (t0 + self.g_DT_6290.get()); d_6767.t_.set(t1);  };
        if (d_6767.t_.get() > 13.0) {
            if (q_6768 > 0.6) {
                d_6767.n_.set(((d_6767.n_.get() + 1.0) % 4.0));;
                d_6767.x_.set(vgf(&self.g_LDX_6335, d_6767.n_.get()));;
                d_6767.t_.set(1e-9);;
                d_6767.on_.set(1.0);;
            } else {
                d_6767.t_.set((13.0 - 1e-9));;
            }
        }
        if tr(d_6767.on_.get()) {
            {  let t2 = (if (d_6767.t_.get() < 0.8) { (d_6767.t_.get() / 0.8) } else { self.f_clamp_2_3((1.0 - ((d_6767.t_.get() - 2.0) / 9.0)), 1e-9, 1) }); d_6767.a_.set(t2); };
            if (d_6767.t_.get() > 5.0) {
                d_6767.on_.set(0.0);;
            }
        } else {
            d_6767.a_.set(m::max(1e-9, (d_6767.a_.get() - (self.g_DT_6290.get() / 8.0))));;
        }
    }

    fn f_airStep_946(&self, G_6790: &R<S10>) {
        let mut P_6791: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut g_6792: Ta<f64> = <Ta<f64>>::u();
        let mut i_6793: i64 = 0;
        let mut p_6794: R<S19> = <R<S19>>::u();
        let mut r_6795: f64 = f64::NAN;
        let mut s_6796: f64 = f64::NAN;
        let mut h_6797: f64 = f64::NAN;
        let mut w_6798: f64 = f64::NAN;
        let mut big_6799: bool = false;
        let mut n_6800: f64 = f64::NAN;
        let mut q_6801: f64 = f64::NAN;
        let mut n_3_9659: i64 = 0;
        P_6791 = self.g_ST_6292.r().pr_.get();
        g_6792 = G_6790.g_.get();
        r_6795 = (g_6792.get(1) * 0.62);
        s_6796 = (g_6792.get(3) * 0.55);
        h_6797 = (g_6792.get(2) * 0.42);
        w_6798 = g_6792.get(10);
        big_6799 = (g_6792.get(1) > 0.7);
        i_6793 = 0;;
        'l1: while (i_6793 < 96) {
            p_6794 = P_6791.get(i_6793);;
            if tr(p_6794.k_.get()) {
                n_6800 = p_6794.k_.get();;
                {  let t0 = p_6794.y_.get(); let t1 = (t0 + (self.g_DT_6290.get() * (if (n_6800 == 1.0) { (62.0 + (p_6794.z_.get() * 26.0)) } else { (if (n_6800 == 2.0) { (7.0 + (p_6794.z_.get() * 5.0)) } else { (if (n_6800 == 3.0) { 58.0 } else { (20.0 + (p_6794.z_.get() * 8.0)) }) }) }))); p_6794.y_.set(t1);  };
                {  let t2 = p_6794.x_.get(); let t3 = (t2 + (self.g_DT_6290.get() * (((-w_6798) * ((if (n_6800 == 1.0) { 16 } else { 22 }) as f64)) + (if (n_6800 == 2.0) { (m::sin(((self.g_TT_6289.get() * 1.3) + (p_6794.z_.get() * 9.0))) * 2.4) } else { 0.0 })))); p_6794.x_.set(t3);  };
                if (p_6794.x_.get() < -4.0) {
                    {  let t4 = p_6794.x_.get(); let t5 = (t4 + 134.0); p_6794.x_.set(t5);  };
                }
                if (p_6794.y_.get() > (30.0 + (p_6794.z_.get() * 11.0))) {
                    if (((n_6800 == 3.0) && (p_6794.z_.get() > 0.3)) && (p_6794.b_.get() < 1.0)) {
                        p_6794.k_.set(5.0);;
                        p_6794.v_.set((-16.0 - (p_6794.z_.get() * 14.0)));;
                        p_6794.b_.set(1.0);;
                    } else {
                        p_6794.k_.set(0.0);;
                    }
                }
                if (n_6800 == 5.0) {
                    {  let t6 = p_6794.v_.get(); let t7 = (t6 + (self.g_DT_6290.get() * 90.0)); p_6794.v_.set(t7);  };
                    {  let t8 = p_6794.y_.get(); let t9 = (t8 + (self.g_DT_6290.get() * ((p_6794.v_.get() - 20.0) - (p_6794.z_.get() * 8.0)))); p_6794.y_.set(t9);  };
                    {  let t10 = p_6794.x_.get(); let t11 = (t10 + ((self.g_DT_6290.get() * (p_6794.z_.get() - 0.6)) * 24.0)); p_6794.x_.set(t11);  };
                    if ((p_6794.v_.get() > 0.0) && (p_6794.y_.get() > (31.0 + (p_6794.z_.get() * 11.0)))) {
                        p_6794.k_.set(0.0);;
                    } else {
                        if (p_6794.y_.get() <= (31.0 + (p_6794.z_.get() * 11.0))) {
                            p_6794.k_.set(5.0);;
                        }
                    }
                }
            }
            if !tr(p_6794.k_.get()) {
                {  let t12 = p_6794.w_.get(); let t13 = (t12 - self.g_DT_6290.get()); p_6794.w_.set(t13);  };
                if ((p_6794.w_.get() <= 0.0) || self.g_FIRST_6291.get()) {
                    {  let t14 = (0.15 + (self.f_hsh_901_0((((i_6793 as f64) * 1.3) + self.g_TT_6289.get())) * 0.5)); p_6794.w_.set(t14); };
                    q_6801 = self.f_hsh_901_0((((i_6793 as f64) * 5.7) + 1.0));;
                    n_3_9659 = (if (q_6801 < h_6797) { 3 } else { (if (q_6801 < (h_6797 + r_6795)) { 1 } else { (if (q_6801 < ((h_6797 + r_6795) + s_6796)) { (if (((g_6792.get(5) > 0.35) && (G_6790.page_.get() != Sym(80))) && ((i_6793 % 3) != 0)) { 4 } else { 2 }) } else { 0 }) }) });;
                    if (n_3_9659 != 0) {
                        p_6794.k_.set((n_3_9659 as f64));;
                        p_6794.b_.set(1e-9);;
                        {  let t15 = (self.f_hsh_901_0((((i_6793 as f64) * 9.1) + (self.g_TT_6289.get() * 3.3))) * 132.0); p_6794.x_.set(t15); };
                        {  let t16 = (if self.g_FIRST_6291.get() { (3.0 + (self.f_hsh_901_0(((i_6793 as f64) * 3.9)) * 30.0)) } else { (1.0 + 1e-9) }); p_6794.y_.set(t16); };
                    }
                }
            }
            i_6793 = i_6793 + 1;
        }
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_leafStep_949(&self, G_6821: &R<S10>) {
        let mut a_6822: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut g_6823: Ta<f64> = <Ta<f64>>::u();
        let mut i_6824: i64 = 0;
        let mut p_6825: R<S19> = <R<S19>>::u();
        let mut n_6826: f64 = f64::NAN;
        let mut dry_6827: f64 = f64::NAN;
        a_6822 = self.g_ST_6292.r().lv_.get();
        g_6823 = G_6821.g_.get();
        n_6826 = (if (g_6823.get(10) > 0.45) { 22.0 } else { (7.0 + (g_6823.get(12) * 8.0)) });
        dry_6827 = (1.0 - self.f_clamp_2_4((g_6823.get(1) + g_6823.get(4)), 0, 0.85));
        i_6824 = 0;;
        'l1: while (i_6824 < 22) {
            p_6825 = a_6822.get(i_6824);;
            if tr(p_6825.on_.get()) {
                {  let t0 = p_6825.u_.get(); let t1 = (t0 + (self.g_DT_6290.get() * p_6825.v_.get())); p_6825.u_.set(t1);  };
                if (p_6825.u_.get() >= 1.0) {
                    p_6825.on_.set(0.0);;
                    p_6825.t_.set((0.3 + 1e-9));;
                }
            } else {
                {  let t2 = p_6825.t_.get(); let t3 = (t2 - self.g_DT_6290.get()); p_6825.t_.set(t3);  };
                if (p_6825.t_.get() <= 0.0) {
                    {  let t4 = p_6825.n_.get(); let n_ = t4 + 1.0; p_6825.n_.set(n_);  };
                    p_6825.t_.set((1.0 + 1e-9));;
                    if (((i_6824 as f64) < n_6826) && (self.f_hsh_901_0((((i_6824 as f64) * 3.1) + (p_6825.n_.get() * 7.7))) < dry_6827)) {
                        p_6825.on_.set(1.0);;
                        {  let t5 = (if self.g_FIRST_6291.get() { self.f_hsh_901_0(((i_6824 as f64) * 2.2)) } else { 1e-9 }); p_6825.u_.set(t5); };
                        {  let t6 = ((62.0 + (self.f_hsh_901_0(((i_6824 as f64) + (p_6825.n_.get() * 1.9))) * 64.0)) + ((if (g_6823.get(10) > 0.45) { 14 } else { 0 }) as f64)); p_6825.x_.set(t6); };
                        {  let t7 = (9.0 + (self.f_hsh_901_0((((i_6824 as f64) * 1.7) + p_6825.n_.get())) * 13.0)); p_6825.y_.set(t7); };
                        {  let t8 = (self.f_hsh_901_0((((i_6824 as f64) * 4.4) + p_6825.n_.get())) * 9.0); p_6825.h_.set(t8); };
                        {  let t9 = (self.f_clamp_2_4((g_6823.get(10) * (0.6 + (0.5 * self.f_hsh_901_0(((i_6824 as f64) * 6.1))))), 0, 1.3) + 1e-9); p_6825.w_.set(t9); };
                        p_6825.v_.set(((0.17 + (0.16 * p_6825.w_.get())) + 1e-9));;
                    }
                }
            }
            i_6824 = i_6824 + 1;
        }
    }

    fn f_heronStep_950(&self, G_6828: &R<S10>) {
        let mut h_6829: R<S22> = <R<S22>>::u();
        let mut on_6830: f64 = f64::NAN;
        let mut i_6831: i64 = 0;
        let mut a_6832: f64 = f64::NAN;
        let mut q_6833: f64 = f64::NAN;
        h_6829 = self.g_ST_6292.r().he_.get();
        on_6830 = self.g_HER_6344.dg(G_6828.pg_.get());
        {  let t0 = h_6829.t_.get(); let t1 = (t0 + self.g_DT_6290.get()); h_6829.t_.set(t1);  };
        if (h_6829.m_.get() == 0.0) {
            if (tr(on_6830) && (h_6829.t_.get() > (if tr(h_6829.n_.get()) { 9.0 } else { (1.5 + (G_6828.pn_.get() % 4.0)) }))) {
                h_6829.m_.set(1.0);;
                {  let t2 = {  let t3 = (-8.0 + 1e-9); h_6829.x0_.set(t3); t3 }; h_6829.x_.set(t2); };
                {  let t4 = {  let t5 = 1e-9; h_6829.t2_.set(t5); t5 }; h_6829.t_.set(t4); };
                {  let t6 = h_6829.n_.get(); let n_ = t6 + 1.0; h_6829.n_.set(n_);  };
            }
        } else {
            if (h_6829.m_.get() == 1.0) {
                {  let t7 = h_6829.t2_.get(); let t8 = (t7 + self.g_DT_6290.get()); h_6829.t2_.set(t8);  };
                if (h_6829.t2_.get() > 0.95) {
                    h_6829.t2_.set(1e-9);;
                    h_6829.x0_.set(h_6829.x_.get());;
                }
                if (h_6829.t2_.get() < 0.62) {
                    {  let t9 = (h_6829.x0_.get() + (m::min(4.2, (78.0 - h_6829.x0_.get())) * self.f_smooth01_150(h_6829.t2_.get(), 0.0, 0.62))); h_6829.x_.set(t9); };
                }
                if ((h_6829.x_.get() > (78.0 - 0.05)) && (h_6829.t2_.get() > 0.62)) {
                    h_6829.m_.set(3.0);;
                    h_6829.t_.set(1e-9);;
                } else {
                    if !tr(on_6830) {
                        h_6829.m_.set(2.0);;
                        h_6829.t_.set(1e-9);;
                    }
                }
            } else {
                if (h_6829.m_.get() == 3.0) {
                    if ((h_6829.t_.get() > 23.0) || (!tr(on_6830) && (h_6829.t_.get() > 0.5))) {
                        h_6829.m_.set(2.0);;
                        h_6829.t_.set(1e-9);;
                    }
                } else {
                    {  let t10 = h_6829.x_.get(); let t11 = (t10 + (self.g_DT_6290.get() * (6.0 + (h_6829.t_.get() * 14.0)))); h_6829.x_.set(t11);  };
                    if (h_6829.t_.get() > 3.4) {
                        h_6829.m_.set(0.0);;
                        h_6829.t_.set(1e-9);;
                    }
                }
            }
        }
        a_6832 = 0.0;;
        if (h_6829.m_.get() == 3.0) {
            i_6831 = 0;;
            'l1: while (i_6831 < 8) {
                if (h_6829.t_.get() >= self.g_HT_6347.at(i_6831)[0]) {
                    a_6832 = self.g_HT_6347.at(i_6831)[1];;
                }
                i_6831 = i_6831 + 1;
            }
        }
        q_6833 = m::min(1.0, (self.g_DT_6290.get() * 4.0));;
        {  let t12 = h_6829.hx_.get(); let t13 = (t12 + ((self.g_HP_6346.atf(a_6832)[0] - h_6829.hx_.get()) * q_6833)); h_6829.hx_.set(t13);  };
        {  let t14 = h_6829.hy_.get(); let t15 = (t14 + ((self.g_HP_6346.atf(a_6832)[1] - h_6829.hy_.get()) * q_6833)); h_6829.hy_.set(t15);  };
    }

    fn f_A_921_0(&self, h_6523: [f64; 3], l_6524: f64) -> Arr<f64> {
        let mut z_6525: Sym = Sym(0);
        let mut m_6526: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut v_6527: Arr<f64> = <Arr<f64>>::u();
        let mut f_6528: f64 = f64::NAN;
        let mut r_6529: Arr<f64> = <Arr<f64>>::u();
        let mut l_2_9584: f64 = f64::NAN;
        let mut v_2_9585: [f64; 3] = <[f64; 3]>::u();
        l_2_9584 = (if l_6524.is_nan() { 0.3 } else { l_6524 });;
        z_6525 = self.st.cat(self.st.hex(&h_6523), self.st.num(l_2_9584));
        m_6526 = self.g_G0_6293.r().mA_.get();
        v_6527 = m_6526.get((z_6525.0 as f64));
        if v_6527.clone().some() {
            return v_6527.clone();
        }
        v_2_9585 = self.f_C_1_0(h_6523);;
        l_2_9584 = (l_2_9584 * self.g_G0_6293.r().warm_.get());;
        f_6528 = (self.g_G0_6293.r().fl_.get() * 0.16);
        r_6529 = self.g_G0_6293.r().lr_.get();
        return { let t0 = z_6525; let t1 = Arr::<f64>::of(vec![m::min(255.0, (v_2_9585[0] * (((r_6529.get(0) / 200.0) + l_2_9584) + f_6528))), m::min(255.0, (v_2_9585[1] * (((r_6529.get(1) / 200.0) + (l_2_9584 * 0.72)) + f_6528))), m::min(255.0, (v_2_9585[2] * (((r_6529.get(2) / 200.0) + (l_2_9584 * 0.36)) + f_6528)))]); m_6526.set((t0.0 as f64), t1.clone()); t1 };
    }

    fn f_lights_988(&self, G_7116: &R<S10>) {
        let mut g_7117: Ta<f64> = <Ta<f64>>::u();
        let mut i_7118: i64 = 0;
        let mut y_7119: i64 = 0;
        let mut c_7121: Arr<f64> = <Arr<f64>>::u();
        let mut fl_7122: f64 = f64::NAN;
        let mut pl_7123: Ta<f32> = <Ta<f32>>::u();
        let mut h_7124: f64 = f64::NAN;
        let mut c_2_9773: Arr<f64> = <Arr<f64>>::u();
        g_7117 = G_7116.g_.get();
        c_7121 = G_7116.ppc_.get();
        fl_7122 = G_7116.fl_.get();
        pl_7123 = Ta::<f32>::new(48.0);
        if (fl_7122 > 0.01) {
            c_2_9773 = {  let t0 = self.f_mix_4(&c_7121, &Arr::of(vec![255.0, 250.0, 255.0]), (fl_7122 * 0.85)); G_7116.ppc_.set(t0.clone()); t0 };;
        }
        {  let t1 = self.f_mix_4(&self.f_mix_4(&G_7116.s0_.get(), &Arr::of(vec![68.0, 60.0, 104.0]), (0.45 + (0.2 * G_7116.du_.get()))), &Arr::of(vec![48.0, 40.0, 88.0]), (fl_7122 * 0.6)); G_7116.shc_.set(t1); };
        {  let t2 = self.f_clamp_2_4((((((((0.2 + (0.46 * g_7117.get(0))) + (0.1 * G_7116.ni_.get())) + (0.08 * g_7117.get(1))) + (0.1 * g_7117.get(8))) + ((0.2 * G_7116.du_.get()) * g_7117.get(0))) - (0.05 * g_7117.get(6))) + (fl_7122 * 0.6)), 0, 0.88); G_7116.sA_.set(t2); };
        G_7116.flut_.set(((G_7116.gp_.get() * 0.05) + (g_7117.get(10) * 0.012)));;
        G_7116.gls_.set(((G_7116.sa_.get() * 1.5) + (G_7116.ma_.get() * 1.1)));;
        G_7116.gly_.set((if (G_7116.sa_.get() > G_7116.ma_.get()) { G_7116.sy_.get() } else { G_7116.my_.get() }));;
        G_7116.glc_.set((if (G_7116.sa_.get() > G_7116.ma_.get()) { [255.0, 210.0, 120.0] } else { [200.0, 220.0, 255.0] }));;
        y_7119 = 0;;
        'l1: while (y_7119 < 48) {
            pl_7123.set(y_7119, (1.03 - ((y_7119 as f64) * 0.0035)));;
            y_7119 = y_7119 + 1;
        }
        G_7116.pl_.set(pl_7123.clone());;
        h_7124 = self.f_clamp_2_0(((1.0 - (0.35 * G_7116.ni_.get())) - (0.12 * G_7116.du_.get())), 0, 1);;
        {  let t3 = self.f_mix_4(&self.f_A_921_0([212.0, 156.0, 132.0], 0.5), &G_7116.shc_.get(), (0.12 * h_7124)); G_7116.wdc_.set(t3); };
        {  let t4 = self.f_A_921_0([236.0, 184.0, 156.0], 0.5); G_7116.wd1_.set(t4); };
        {  let t5 = self.f_A_921_0([168.0, 116.0, 104.0], 0.5); G_7116.wd2_.set(t5); };
        {  let t6 = self.f_A_921_0([220.0, 168.0, 140.0], 0.5); G_7116.wd3_.set(t6); };
        if (G_7116.pw_.get() > 0.02) {
            G_7116.pcs_.set(Ta::<f32>::new(128.0));;
            i_7118 = 0;;
            'l2: while (i_7118 < 128) {
                { let t7 = G_7116.pcs_.get(); let t8 = i_7118; let t9 = (1.0 - ((G_7116.pw_.get() * 0.24) * self.f_clamp_2_0(((m::abs(((i_7118 as f64) - G_7116.pool_.get())) - 13.0) / 7.0), 0, 1))); t7.set(t8, t9); };
                i_7118 = i_7118 + 1;
            }
        }
        G_7116.lf_.set(((g_7117.get(0) * ((0.52 + (0.4 * G_7116.du_.get())) - (0.12 * G_7116.ni_.get()))) + (fl_7122 * 0.8)));;
        G_7116.dif_.set(((0.14 + (0.1 * g_7117.get(4))) + (0.06 * g_7117.get(7))));;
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
        let mut x_2_8536: i64 = 0;
        let mut y_2_8537: i64 = 0;
        let mut w_2_8538: i64 = 0;
        let mut h_2_8539: i64 = 0;
        x_2_8536 = self.f_fl__615(x_4087);;
        y_2_8537 = self.f_fl__615(y_4088);;
        w_2_8538 = i64f(m::ceil(w_4089));;
        h_2_8539 = i64f(m::ceil(h_4090));;
        xa_4093 = (if ((x_2_8536 as f64) < self.g_clip_6.x0_.get()) { self.g_clip_6.x0_.get() } else { (x_2_8536 as f64) });
        xb_4094 = (if (((x_2_8536 + w_2_8538) as f64) > self.g_clip_6.x1_.get()) { self.g_clip_6.x1_.get() } else { ((x_2_8536 + w_2_8538) as f64) });
        ya_4095 = (if ((y_2_8537 as f64) < self.g_clip_6.y0_.get()) { self.g_clip_6.y0_.get() } else { (y_2_8537 as f64) });
        yb_4096 = (if (((y_2_8537 + h_2_8539) as f64) > self.g_clip_6.y1_.get()) { self.g_clip_6.y1_.get() } else { ((y_2_8537 + h_2_8539) as f64) });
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

    fn f_hl_618_0(&self, x_4104: f64, y_4105: i64, w_4106: f64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, (y_4105 as f64), w_4106, 1.0, &c_4107, a_4108);
    }

    fn f_sky_922(&self, G_6530: &R<S10>) {
        let mut y_6531: i64 = 0;
        let mut q_6532: f64 = f64::NAN;
        let mut c_6533: Arr<f64> = <Arr<f64>>::u();
        let mut x0_6534: f64 = f64::NAN;
        let mut w_6535: f64 = f64::NAN;
        let mut q_2_9586: f64 = f64::NAN;
        x0_6534 = self.g_clip_6.x0_.get();
        w_6535 = (self.g_clip_6.x1_.get() - x0_6534);
        y_6531 = 3;;
        'l1: while (y_6531 < 22) {
            q_6532 = self.f_clamp_2_0((((y_6531 - 3) as f64) / 15.0), 0, 1);;
            q_2_9586 = ((i64f(m::round(((q_6532 * (0.5 + (0.5 * q_6532))) * 18.0))) as f64) / 18.0);;
            c_6533 = self.f_mix_4(&G_6530.s0_.get(), &G_6530.s1_.get(), q_2_9586);;
            if (G_6530.fl_.get() > 0.01) {
                c_6533 = self.f_mix_4(&c_6533, &Arr::of(vec![255.0, 240.0, 255.0]), (G_6530.fl_.get() * (0.2 + (0.5 * q_2_9586))));;
            }
            self.f_hl_618_0(x0_6534, y_6531, w_6535, &c_6533, f64::NAN);
            y_6531 = y_6531 + 1;
        }
    }

    fn f_gp_925_0(&self, x_6556: f64, y_6557: f64, w_6558: i64, h_6559: i64, c_6560: &Arr<f64>, a_6561: f64) {
        self.f_rect_617((i64f(m::round(x_6556)) as f64), (i64f(m::round(y_6557)) as f64), (w_6558 as f64), (h_6559 as f64), &c_6560, a_6561);
    }

    fn f_lite_903(&self, cx_6396: i64, cy_6397: f64, rx_6398: i64, ry_6399: i64, g_6400: f64, r1_6401: f64, g1_6402: f64, b1_6403: f64) {
        let mut ya_6404: f64 = f64::NAN;
        let mut yb_6405: f64 = f64::NAN;
        let mut xa_6406: f64 = f64::NAN;
        let mut xb_6407: f64 = f64::NAN;
        let mut x_6408: f64 = f64::NAN;
        let mut y_6409: f64 = f64::NAN;
        let mut d_6410: f64 = f64::NAN;
        let mut v_6411: f64 = f64::NAN;
        let mut i_6412: f64 = f64::NAN;
        let mut f_6413: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9545: f64 = f64::NAN;
        if (g_6400 < 0.02) {
            return;
        }
        ya_6404 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6397 - (ry_6399 as f64)))) as f64));
        yb_6405 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6397 + (ry_6399 as f64)))) as f64));
        xa_6406 = m::max(self.g_clip_6.x0_.get(), ((cx_6396 - rx_6398) as f64));
        xb_6407 = m::min((self.g_clip_6.x1_.get() - 1.0), ((cx_6396 + rx_6398) as f64));
        f_6413 = self.g_fb_5.clone();
        y_6409 = ya_6404;;
        'l1: while (y_6409 <= yb_6405) {
            v_6411 = ((y_6409 - cy_6397) / (ry_6399 as f64));;
            v_6411 = (v_6411 * v_6411);;
            x_6408 = xa_6406;; i_6412 = (((y_6409 * 128.0) + xa_6406) * 3.0);;
            'l2: while (x_6408 <= xb_6407) {
                'c2: {
                    d_6410 = ((x_6408 - (cx_6396 as f64)) / (rx_6398 as f64));;
                    d_2_9545 = ((1.0 - (d_6410 * d_6410)) - v_6411);;
                    if (d_2_9545 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9545 = (d_2_9545 * ((d_2_9545 * g_6400) * 255.0));;
                    f_6413.setf(i_6412, m::min(255.0, ((f_6413.getif(i_6412) as f64) + (d_2_9545 * r1_6401))));;
                    f_6413.setf((i_6412 + 1.0), m::min(255.0, ((f_6413.getif((i_6412 + 1.0)) as f64) + (d_2_9545 * g1_6402))));;
                    f_6413.setf((i_6412 + 2.0), m::min(255.0, ((f_6413.getif((i_6412 + 2.0)) as f64) + (d_2_9545 * b1_6403))));;
                }
                x_6408 = x_6408 + 1.0; i_6412 = (i_6412 + 3.0);;
            }
            y_6409 = y_6409 + 1.0;
        }
    }

    fn f_hl_618_1(&self, x_4104: i64, y_4105: i64, w_4106: i64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617((x_4104 as f64), (y_4105 as f64), (w_4106 as f64), 1.0, &c_4107, a_4108);
    }

    fn f_sunball_923(&self, x_6536: i64, y_6537: f64, c_6538: &Arr<f64>, a_6539: f64) {
        let mut i_6540: i64 = 0;
        let mut n_6541: i64 = 0;
        i_6540 = (-4);;
        'l1: while (i_6540 <= 4) {
            n_6541 = i64f(m::round(m::sqrt(((18 - (i_6540 * i_6540)) as f64))));;
            self.f_hl_618_1((x_6536 - n_6541), (i64f(m::round(y_6537)) + i_6540), ((n_6541 * 2) + 1), &c_6538, a_6539);
            i_6540 = i_6540 + 1;
        }
    }

    fn f_gp_925_1(&self, x_6556: i64, y_6557: f64, w_6558: i64, h_6559: i64, c_6560: &Arr<f64>, a_6561: f64) {
        self.f_rect_617((x_6556 as f64), (i64f(m::round(y_6557)) as f64), (w_6558 as f64), (h_6559 as f64), &c_6560, a_6561);
    }

    fn f_vl_619_0(&self, x_4109: f64, y_4110: i64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617(x_4109, (y_4110 as f64), 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_lay_907(&self, m_6440: &R<S14>, x0_6441: f64, y0_6442: f64, L_6443: &Arr<Arr<f64>>, amt_6444: f64) {
        let mut x_6445: f64 = f64::NAN;
        let mut y_6446: f64 = f64::NAN;
        let mut c_6447: i64 = 0;
        let mut i_6448: f64 = f64::NAN;
        let mut f_6449: Ta<u8> = <Ta<u8>>::u();
        let mut th_6450: f64 = f64::NAN;
        let mut k_6451: f64 = f64::NAN;
        let mut x0_2_9557: i64 = 0;
        let mut y0_2_9558: i64 = 0;
        let mut c_2_9561: Arr<f64> = <Arr<f64>>::u();
        f_6449 = self.g_fb_5.clone();
        th_6450 = (if (amt_6444 >= 1.0) { 0.0 } else { ((1.0 - amt_6444) * 256.0) });
        if (amt_6444 < 0.02) {
            return;
        }
        x0_2_9557 = i64f(m::round(x0_6441));;
        y0_2_9558 = i64f(m::round(y0_6442));;
        y_6446 = m::max(0.0, (self.g_clip_6.y0_.get() - (y0_2_9558 as f64)));;
        'l1: while ((y_6446 < m_6440.h_.get()) && ((y_6446 + (y0_2_9558 as f64)) < self.g_clip_6.y1_.get())) {
            x_6445 = m::max(0.0, (self.g_clip_6.x0_.get() - (x0_2_9557 as f64)));;
            'l2: while ((x_6445 < m_6440.w_.get()) && ((x_6445 + (x0_2_9557 as f64)) < self.g_clip_6.x1_.get())) {
                'c2: {
                    k_6451 = ((y_6446 * m_6440.w_.get()) + x_6445);;
                    c_6447 = m_6440.a_.r().getif(k_6451);;
                    if (!(c_6447 != 0) || ((m_6440.d_.r().getif(k_6451) as f64) < th_6450)) {
                        break 'c2;
                    }
                    c_2_9561 = L_6443.get(c_6447);;
                    i_6448 = (((((y_6446 + (y0_2_9558 as f64)) * 128.0) + x_6445) + (x0_2_9557 as f64)) * 3.0);;
                    f_6449.setf(i_6448, c_2_9561.get(0));;
                    f_6449.setf((i_6448 + 1.0), c_2_9561.get(1));;
                    f_6449.setf((i_6448 + 2.0), c_2_9561.get(2));;
                }
                x_6445 = x_6445 + 1.0;
            }
            y_6446 = y_6446 + 1.0;
        }
    }

    fn f_clouds_926(&self, G_6562: &R<S10>) {
        let mut w_6563: Arr<f64> = <Arr<f64>>::u();
        let mut m_6564: Arr<f64> = <Arr<f64>>::u();
        let mut d_6565: Arr<f64> = <Arr<f64>>::u();
        let mut P_6566: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut n_6567: i64 = 0;
        let mut z_6568: R<S32> = <R<S32>>::u();
        let mut c_6569: R<S19> = <R<S19>>::u();
        let mut on_6570: bool = false;
        w_6563 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &self.f_mix_4(&G_6562.s1_.get(), &Arr::of(vec![255.0, 244.0, 224.0]), 0.35), G_6562.du_.get()), &self.f_mix_4(&G_6562.s1_.get(), &Arr::of(vec![228.0, 236.0, 255.0]), 0.4), G_6562.ni_.get());
        m_6564 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![224.0, 236.0, 250.0]), &self.f_mix_4(&self.f_mix_4(&G_6562.s0_.get(), &G_6562.s1_.get(), 0.8), &Arr::of(vec![255.0, 156.0, 120.0]), 0.3), G_6562.du_.get()), &self.f_mix_4(&G_6562.s0_.get(), &G_6562.s1_.get(), 0.85), G_6562.ni_.get());
        d_6565 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![180.0, 202.0, 232.0]), &self.f_mix_4(&self.f_mix_4(&G_6562.s0_.get(), &G_6562.s1_.get(), 0.5), &Arr::of(vec![200.0, 112.0, 136.0]), 0.3), G_6562.du_.get()), &self.f_mix_4(&G_6562.s0_.get(), &G_6562.s1_.get(), 0.55), G_6562.ni_.get());
        P_6566 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), w_6563.clone(), m_6564.clone(), d_6565.clone(), self.f_mix_4(&d_6565, &G_6562.s0_.get(), 0.4)]);
        n_6567 = 0;;
        'l1: while (n_6567 < 5) {
            'c1: {
                z_6568 = self.g_CLD_6313.get(n_6567);;
                c_6569 = self.g_ST_6292.r().cl_.r().get(n_6567);;
                on_6570 = (G_6562.page_.get() == z_6568._1_.get());;
                if self.g_FIRST_6291.get() {
                    c_6569.a_.set((if on_6570 { 1.0 } else { 1e-9 }));;
                }
                if (on_6570 && (c_6569.a_.get() <= 0.001)) {
                    c_6569.x_.set((z_6568._2_.get() + 1e-9));;
                }
                {  let t0 = self.f_clamp_2_3((c_6569.a_.get() + (if on_6570 { (self.g_DT_6290.get() / 7.0) } else { ((-self.g_DT_6290.get()) / 6.0) })), 1e-9, 1); c_6569.a_.set(t0); };
                if (c_6569.a_.get() < 0.01) {
                    break 'c1;
                }
                {  let t1 = c_6569.x_.get(); let t2 = (t1 + (self.g_DT_6290.get() * z_6568._4_.get())); c_6569.x_.set(t2);  };
                if (c_6569.x_.get() > 128.0) {
                    c_6569.x_.set((8.0 - (self.g_MS_6299.r().dg(z_6568._0_.get())).w_.get()));;
                }
                self.f_lay_907(&self.g_MS_6299.r().dg(z_6568._0_.get()), c_6569.x_.get(), (z_6568._3_.get() + ((if (n_6567 != 0) { 0 } else { i64f(m::round((G_6562.ni_.get() * 10.0))) }) as f64)), &P_6566, c_6569.a_.get());
            }
            n_6567 = n_6567 + 1;
        }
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
        let mut u_2_8444: f64 = f64::NAN;
        let mut u_4_8446: f64 = f64::NAN;
        let mut n_2_8448: i64 = 0;
        let mut n_3_8449: i64 = 0;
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
                n_2_8448 = 0;;
                'l3: while (n_2_8448 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8448), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8448) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8448) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8448) * hw_3877[2])));;
                    n_2_8448 = n_2_8448 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8444 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8444)) + (self.f_lum_601(&b_3886) * u_2_8444)));;
                    n_3_8449 = 0;;
                    'l4: while (n_3_8449 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8449) * (1.0 - u_2_8444)) + (b_3886.get(n_3_8449) * u_2_8444)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8449); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8449))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8449 = n_3_8449 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8446 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8446)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8446)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8446)));;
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
        let mut q_2_8431: f64 = f64::NAN;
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
                    q_2_8431 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8431) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8431 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8431 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8431 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8431) * a_3862) + (H_3849.getf((q_2_8431 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8431 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8431 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8431) * a_3862) + (U_3850.getf((q_2_8431 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8431 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8431 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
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
        let mut lean_2_8467: f64 = f64::NAN;
        let mut run_2_8468: i64 = 0;
        let mut x_3_8470: i64 = 0;
        let mut k_3_8472: i64 = 0;
        let mut k_4_8473: f64 = f64::NAN;
        let mut k_5_8474: i64 = 0;
        let mut k_6_8475: i64 = 0;
        let mut k_7_8476: i64 = 0;
        let mut y0_3_8478: f64 = f64::NAN;
        let mut g_3_8480: f64 = f64::NAN;
        let mut n_3_8482: f64 = f64::NAN;
        let mut y_3_8485: f64 = f64::NAN;
        let mut y_4_8486: i64 = 0;
        let mut v_3_8488: f64 = f64::NAN;
        let mut v_4_8489: f64 = f64::NAN;
        let mut xx_2_8490: f64 = f64::NAN;
        let mut d_2_8491: i64 = 0;
        let mut i_3_8493: i64 = 0;
        let mut bn_3_8495: i64 = 0;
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
        x_3_8470 = best_3939;;
        k_3_8472 = (x_3_8470 - X_3915);;
        y0_3_8478 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8472) as f64));;
        g_3_8480 = self.f_gnd_603_0(&f_3914, x_3_8470);;
        f_3914.bx_.set((x_3_8470 as f64));;
        f_3914.by_.set(y0_3_8478);;
        n_3_8482 = (g_3_8480 - y0_3_8478);;
        lean_2_8467 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8488 = 0.0;;
        run_2_8468 = 0;;
        xx_3941 = (x_3_8470 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8485 = (y0_3_8478 - 3.0);;
        'l3: while (y_3_8485 < g_3_8480) {
            if ({ let o_ = run_2_8468; run_2_8468 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8470 as f64))) > (3.0 + (n_3_8482 * 0.2))) { (if (xx_3941 > (x_3_8470 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8473 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8488 = (((d_3928 as f64) * (if (k_4_8473 < 0.3) { 0.2 } else { (if (k_4_8473 < 0.65) { 0.5 } else { (if (k_4_8473 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8467);;
                run_2_8468 = (if ((v_3_8488 * v_3_8488) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_0((xx_3941 + v_3_8488), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8474 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8485, (if (y_3_8485 < y0_3_8478) { (0.35 + (0.2 * ((y_3_8485 - y0_3_8478) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8474 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8474 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8474) {
                    self.f_put_606(bn_3932, y_3_8485, (if (y_3_8485 < y0_3_8478) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8474 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8485, v_3_8488]);
            y_3_8485 = y_3_8485 + 1.0;
        }
        bn_3_8495 = (if (n_3_8482 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8493 = 0;;
        'l5: while (i_3_8493 < bn_3_8495) {
            'c5: {
                k_6_8475 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8493 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8495 as f64))) * n_3_8482))));;
                if (k_6_8475 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8475)[0];;
                by_3934 = S_3937.at(k_6_8475)[1];;
                d_2_8491 = (if ((i_3_8493 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8491 = (-d_2_8491);;
                }
                len_3935 = m::min(((g_3_8480 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8482)))) as f64));;
                v_4_8489 = ((d_2_8491 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8490 = (bx_3933 + (d_2_8491 as f64));;
                y_4_8486 = 1;;
                'l6: while ((y_4_8486 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8490)), (by_3934 + (y_4_8486 as f64)), (0.72 - ((0.5 * (y_4_8486 as f64)) / len_3935)), &f_3914);
                    k_7_8476 = i64f(m::round(xx_2_8490));;
                    xx_2_8490 = (xx_2_8490 + (v_4_8489 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8490)) - k_7_8476)).abs() > 1) && ((y_4_8486 as f64) < len_3935)) {
                        self.f_put_606((k_7_8476 + d_2_8491), (by_3934 + (y_4_8486 as f64)), (0.66 - ((0.5 * (y_4_8486 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8486 = y_4_8486 + 1;
                }
            }
            i_3_8493 = i_3_8493 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S17>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7166: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7166 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7166; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7166) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7166 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7166 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7166 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7166 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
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
        let mut q_2_8503: f64 = f64::NAN;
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
                    q_2_8503 = self.f_cl_590_1(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8503)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8503)), (hb_3965 + ((246.0 - hb_3965) * q_2_8503)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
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
        let mut E_4005: R<S29> = <R<S29>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8505: f64 = f64::NAN;
        let mut R_2_8506: f64 = f64::NAN;
        let mut x_3_8509: f64 = f64::NAN;
        let mut x_4_8510: f64 = f64::NAN;
        let mut v_3_8512: f64 = f64::NAN;
        let mut v_4_8513: f64 = f64::NAN;
        let mut v_5_8514: f64 = f64::NAN;
        let mut v_6_8515: f64 = f64::NAN;
        let mut v_7_8516: f64 = f64::NAN;
        let mut v_8_8517: f64 = f64::NAN;
        let mut y_3_8519: f64 = f64::NAN;
        let mut y_4_8520: f64 = f64::NAN;
        let mut E_2_8522: R<S29> = <R<S29>>::u();
        let mut q_2_8523: f64 = f64::NAN;
        let mut p_3_8525: f64 = f64::NAN;
        let mut j_3_8528: f64 = f64::NAN;
        let mut i_3_8532: f64 = f64::NAN;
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
            R_2_8506 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8512 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8506);;
                if (v_3_8512 > 0.0) {
                    v_3_8512 = (v_3_8512 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8512) * v_3_8512)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8519 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8519 < h_3985) && ((y_3_8519 + Y_3987) < f_3974.y1_.get())) && ((y_3_8519 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_1(((y_3_8519 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8509 = xa_4000;;
            'l4: while (x_3_8509 < xb_4001) {
                'c4: {
                    e_2_8505 = 0.0;;
                    if ((x_3_8509 < 0.0) || (x_3_8509 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8509 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8509 < 0.0) { (((y_3_8519 * L_4006) - 1.0) - x_3_8509) } else { (((y_3_8519 * M_4007) + x_3_8509) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8505 = E_4005.m_.r().getf((if (x_3_8509 < 0.0) { (-1.0 - x_3_8509) } else { (x_3_8509 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8519 * w_3984) + x_3_8509);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8509 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8509));;
                            } else {
                                if (x_3_8509 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8509 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8519 + Y_3987) * bw_3976) + x_3_8509) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8513 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8505 != 0.0) {
                        v_4_8513 = (v_4_8513 + ((E_4005.v_.r().getf(q_3997) - v_4_8513) * e_2_8505));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8509 + 50.0)) * m_3982.gy_.r().getf(y_3_8519));;
                        v_4_8513 = (v_4_8513 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8513))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8514 = ((((i64f(m::floor(((v_4_8513 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8514 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8514 = 7.99;;
                        }
                        k_3996 = (v_5_8514 - ((i32f(v_5_8514) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8514) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8513) | i32i(0));;
                        v_4_8513 = (v_4_8513 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8513 } else { (if (v_4_8513 > 0.68) { ((v_4_8513 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8515 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8515 = (v_6_8515 + ((hz_4010.get(0) - v_6_8515) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8515 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8516 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8516 = (v_7_8516 + ((hz_4010.get(1) - v_7_8516) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8516 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8517 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8517 = (v_8_8517 + ((hz_4010.get(2) - v_8_8517) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8517 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8509 = x_3_8509 + 1.0;
            }
            y_3_8519 = y_3_8519 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8520 = f_3974.y0_.get();;
            'l5: while (y_4_8520 < Y_3987) {
                x_4_8510 = f_3974.x0_.get();;
                'l6: while (x_4_8510 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8525 = (x_4_8510 - (X_3986 as f64));;
                        if ((p_3_8525 < (-L_4006)) || (p_3_8525 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8525 < 0.0) || (p_3_8525 >= w_3984)) {
                            E_2_8522 = m_3982.en_.r().get((if (p_3_8525 < 0.0) { 0 } else { 1 }));;
                            q_2_8523 = (if (p_3_8525 < 0.0) { (-1.0 - p_3_8525) } else { (p_3_8525 - w_3984) });;
                            if ((E_2_8522.k_.r().getf(q_2_8523) * m_3982.a_.r().get(E_2_8522.p_.r().getif(q_2_8523))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8525) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8528 = (((y_4_8520 * bw_3976) + x_4_8510) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8528 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8532 = (((Y_3987 * bw_3976) + x_4_8510) * 3.0);;
                        buf_3975.setif(j_3_8528, buf_3975.getif(i_3_8532));;
                        buf_3975.setif((j_3_8528 + 1.0), buf_3975.getif((i_3_8532 + 1.0)));;
                        buf_3975.setif((j_3_8528 + 2.0), buf_3975.getif((i_3_8532 + 2.0)));;
                    }
                    x_4_8510 = x_4_8510 + 1.0;
                }
                y_4_8520 = y_4_8520 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_px_616_0(&self, x_4082: f64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8534: i64 = 0;
        let mut y_2_8535: i64 = 0;
        x_2_8534 = self.f_fl__615(x_4082);;
        y_2_8535 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8534 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8534 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8535 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8535 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8535 * 128) + x_2_8534) * 3);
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

    fn f_lid_927(&self, G_6571: &R<S10>) {
        let mut g_6572: Ta<f64> = <Ta<f64>>::u();
        let mut c0_6573: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6574: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6575: i64 = 0;
        let mut q_6576: f64 = f64::NAN;
        let mut n_6577: i64 = 0;
        let mut x_6578: f64 = f64::NAN;
        let mut y_6579: i64 = 0;
        let mut u_6580: f64 = f64::NAN;
        let mut tl_6581: i64 = 0;
        let mut a_6582: i64 = 0;
        g_6572 = G_6571.g_.get();
        c0_6573 = self.f_mix_4(&G_6571.s0_.get(), &Arr::of(vec![16.0, 24.0, 40.0]), 0.2);
        sc_6574 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u()]);
        q_6576 = ((-(1.0 - g_6572.get(8))) * 26.0);
        n_6577 = i64f(m::floor((self.g_ST_6292.r().dr_.get() * 0.8)));
        i_6575 = 1;;
        'l1: while (i_6575 < 5) {
            { let t0 = i_6575; let t1 = self.f_mix_4(&self.f_mix_4(&c0_6573, &G_6571.s1_.get(), vg(&([0.0, 0.03, 0.15, 0.29, 0.46]), i_6575)), &Arr::of(vec![228.0, 220.0, 255.0]), (G_6571.fl_.get() * 0.5)); sc_6574.set(t0, t1); };
            i_6575 = i_6575 + 1;
        }
        x_6578 = self.g_clip_6.x0_.get();;
        'l2: while (x_6578 < self.g_clip_6.x1_.get()) {
            u_6580 = ((x_6578 + (n_6577 as f64)) % 160.0);;
            tl_6581 = i64f(m::round(((q_6576 + 1.0) - ((x_6578 - 40.0) * 0.03))));;
            if (tl_6581 > 0) {
                self.f_vl_619_0(x_6578, 3, tl_6581, &sc_6574.get(2), f64::NAN);
            }
            y_6579 = 0;;
            'l3: while (y_6579 < 17) {
                a_6582 = self.g_MS_6299.r().d[6].r().a_.r().getif((((y_6579 * 160) as f64) + u_6580));;
                if (((a_6582 != 0) && ((y_6579 + tl_6581) >= 0)) && (((y_6579 + 3) + tl_6581) < 20)) {
                    self.f_px_616_0(x_6578, ((y_6579 + 3) + tl_6581), &sc_6574.get(a_6582), f64::NAN);
                }
                y_6579 = y_6579 + 1;
            }
            x_6578 = x_6578 + 1.0;
        }
    }

    fn f_heavens_924(&self, G_6542: &R<S10>) {
        let mut g_6543: Ta<f64> = <Ta<f64>>::u();
        let mut x_6544: f64 = f64::NAN;
        let mut y_6545: f64 = f64::NAN;
        let mut i_6546: i64 = 0;
        let mut q_6547: f64 = f64::NAN;
        let mut S_6549: R<S15> = <R<S15>>::u();
        let mut clr_6550: f64 = f64::NAN;
        let mut X0_6551: f64 = f64::NAN;
        let mut X1_6552: f64 = f64::NAN;
        let mut i_3_9591: i64 = 0;
        let mut x_3_9593: f64 = f64::NAN;
        let mut q_3_9596: f64 = f64::NAN;
        g_6543 = G_6542.g_.get();
        S_6549 = self.g_MS_6299.get();
        clr_6550 = (G_6542.ni_.get() * self.f_clamp_2_0(((g_6543.get(0) * 1.5) - 0.4), 0, 1));
        X0_6551 = self.g_clip_6.x0_.get();
        X1_6552 = self.g_clip_6.x1_.get();
        if (clr_6550 > 0.02) {
            i_6546 = 0;;
            'l1: while (i_6546 < 26) {
                x_6544 = (13.0 + (self.f_hsh_901_0(((i_6546 as f64) * 3.1)) * 72.0));;
                y_6545 = (4.0 + (self.f_hsh_901_0(((i_6546 as f64) * 7.7)) * 10.0));;
                q_6547 = self.f_hsh_901_0(((i_6546 as f64) * 1.9));;
                self.f_gp_925_0(x_6544, y_6545, 1, 1, &(if (q_6547 > 0.6) { Arr::of(vec![255.0, 244.0, 208.0]) } else { Arr::of(vec![200.0, 216.0, 255.0]) }), (clr_6550 * (0.45 + (q_6547 * 0.5))));
                i_6546 = i_6546 + 1;
            }
        }
        if ((G_6542.sy_.get() < 26.0) && (G_6542.sa_.get() > 0.02)) {
            self.f_lite_903(62, G_6542.sy_.get(), 42, 15, (G_6542.sa_.get() * 0.34), (G_6542.s1_.r().get(0) / 255.0), (G_6542.s1_.r().get(1) / 290.0), (G_6542.s1_.r().get(2) / 330.0));
            self.f_sunball_923(62, G_6542.sy_.get(), &self.f_mix_4(&G_6542.bm_.get(), &Arr::of(vec![255.0, 252.0, 224.0]), 0.6), (G_6542.sa_.get() * (1.0 - g_6543.get(9))));
        }
        if ((G_6542.ma_.get() > 0.02) && (G_6542.my_.get() < 26.0)) {
            self.f_lite_903(62, G_6542.my_.get(), 19, 13, (G_6542.ma_.get() * 0.4), 0.6, 0.75, 1.0);
            self.f_sunball_923(62, G_6542.my_.get(), &Arr::of(vec![255.0, 248.0, 228.0]), G_6542.ma_.get());
            self.f_gp_925_1((62 - 2), (G_6542.my_.get() - 2.0), 2, 2, &Arr::of(vec![220.0, 216.0, 220.0]), G_6542.ma_.get());
            self.f_gp_925_1((62 + 1), (G_6542.my_.get() + 1.0), 2, 1, &Arr::of(vec![220.0, 216.0, 220.0]), G_6542.ma_.get());
        }
        if (g_6543.get(7) > 0.03) {
            i_3_9591 = 0;;
            'l2: while (i_3_9591 < 4) {
                x_3_9593 = X0_6551;;
                'l3: while (x_3_9593 < X1_6552) {
                    q_3_9596 = (m::sin(((((x_3_9593 + (self.g_ST_6292.r().dr_.get() * 0.8)) * 0.043) + ((i_3_9591 as f64) * 2.1)) + G_6542.pn_.get())) + (0.45 * m::sin((((x_3_9593 + (self.g_ST_6292.r().dr_.get() * 0.5)) * 0.09) - ((i_3_9591 as f64) * 1.7)))));;
                    if (q_3_9596 > 0.0) {
                        self.f_vl_619_0(x_3_9593, i64f(m::round(((5.0 + ((i_3_9591 as f64) * 3.6)) + (m::sin(((x_3_9593 * 0.05) + (i_3_9591 as f64))) * 0.8)))), (if (q_3_9596 > 0.8) { 2 } else { 1 }), &(if ((i_3_9591 % 2) != 0) { G_6542.skA_.get() } else { G_6542.skB_.get() }), ((g_6543.get(7) * 0.6) * m::min(1.0, (q_3_9596 * 2.2))));
                    }
                    x_3_9593 = x_3_9593 + 1.0;
                }
                i_3_9591 = i_3_9591 + 1;
            }
        }
        self.f_clouds_926(&G_6542);
        if tr(self.g_ST_6292.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_ST_6292.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.f_clamp_2_2(((1.0 - G_6542.du_.get()) - G_6542.ni_.get()), 0.0, 1.0), G_6542.du_.get(), G_6542.ni_.get()], &Arr::<Arr<f64>>::of(vec![G_6542.s0_.get(), self.f_mix_4(&G_6542.s0_.get(), &G_6542.s1_.get(), 0.4), G_6542.s1_.get()]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (g_6543.get(8) > 0.03) {
            self.f_lid_927(&G_6542);
        }
    }

    fn f_R_913_0(&self, x_6465: f64, y_6466: f64, w_6467: i64, h_6468: i64, c_6469: &Arr<f64>, a_6470: f64) {
        let l_g_SM_6296 = self.g_SM_6296.sl();
        let mut xa_6471: i64 = 0;
        let mut xb_6472: i64 = 0;
        let mut ya_6473: i64 = 0;
        let mut yb_6474: i64 = 0;
        let mut i_6475: i64 = 0;
        let mut j_6476: i64 = 0;
        let mut v_6477: f64 = f64::NAN;
        let mut k_6478: i64 = 0;
        let mut x_2_9566: i64 = 0;
        let mut y_2_9567: i64 = 0;
        x_2_9566 = i64f(m::round(x_6465));;
        y_2_9567 = i64f(m::round(y_6466));;
        if !self.g_MK_6294.get() {
            self.f_rect_617((x_2_9566 as f64), (y_2_9567 as f64), (w_6467 as f64), (h_6468 as f64), &c_6469, a_6470);
            return;
        }
        xa_6471 = (if (x_2_9566 < 0) { 0 } else { x_2_9566 });
        xb_6472 = (if ((x_2_9566 + w_6467) > 128) { 128 } else { (x_2_9566 + w_6467) });
        ya_6473 = (if (y_2_9567 < 3) { 3 } else { y_2_9567 });
        yb_6474 = (if ((y_2_9567 + h_6468) > 39) { 39 } else { (y_2_9567 + h_6468) });
        v_6477 = (if a_6470.is_nan() { (self.g_MW_6295.get() as f64) } else { ((self.g_MW_6295.get() as f64) * a_6470) });
        j_6476 = ya_6473;;
        'l1: while (j_6476 < yb_6474) {
            i_6475 = xa_6471;; k_6478 = ((j_6476 * 128) + xa_6471);;
            'l2: while (i_6475 < xb_6472) {
                if ((l_g_SM_6296.geti(k_6478) as f64) < v_6477) {
                    l_g_SM_6296.set(k_6478, v_6477);;
                }
                i_6475 = i_6475 + 1; k_6478 = k_6478 + 1;
            }
            j_6476 = j_6476 + 1;
        }
    }

    fn f_birds_952(&self, G_6851: &R<S10>) {
        let mut u_6852: f64 = f64::NAN;
        let mut i_6853: i64 = 0;
        let mut x_6854: f64 = f64::NAN;
        let mut y_6855: f64 = f64::NAN;
        let mut f_6856: bool = false;
        let mut c_6857: Arr<f64> = <Arr<f64>>::u();
        let mut a_6858: f64 = f64::NAN;
        u_6852 = ((self.g_TT_6289.get() + 6.0) % 23.0);
        a_6858 = self.g_ST_6292.r().bd_.get();
        if ((u_6852 > 7.0) || (a_6858 < 0.5)) {
            return;
        }
        c_6857 = self.f_mix_4(&G_6851.s0_.get(), &Arr::of(vec![48.0, 56.0, 92.0]), 0.6);;
        i_6853 = 0;;
        'l1: while (i_6853 < 3) {
            x_6854 = ((-4.0 + (u_6852 * 24.0)) - ((i_6853 * 14) as f64));;
            y_6855 = (((8 + ((i_6853 * 3) % 5)) as f64) + (m::sin(((u_6852 * 1.3) + (i_6853 as f64))) * 1.5));;
            f_6856 = (m::sin(((self.g_TT_6289.get() * 11.0) + ((i_6853 * 2) as f64))) > 0.0);;
            self.f_R_913_0(x_6854, y_6855, 2, 1, &c_6857, f64::NAN);
            if f_6856 {
                self.f_R_913_0((x_6854 - 2.0), (y_6855 - 1.0), 2, 1, &c_6857, f64::NAN);
                self.f_R_913_0((x_6854 + 2.0), (y_6855 - 1.0), 2, 1, &c_6857, f64::NAN);
            } else {
                self.f_R_913_0((x_6854 - 2.0), (y_6855 + 1.0), 2, 1, &c_6857, f64::NAN);
                self.f_R_913_0((x_6854 + 2.0), (y_6855 + 1.0), 2, 1, &c_6857, f64::NAN);
            }
            i_6853 = i_6853 + 1;
        }
    }

    fn f_O_920(&self, h_6515: [f64; 3], d_6516: f64) -> Arr<f64> {
        let mut z_6517: Sym = Sym(0);
        let mut m_6518: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut v_6519: Arr<f64> = <Arr<f64>>::u();
        let mut i_6520: i64 = 0;
        let mut r_6521: Arr<f64> = <Arr<f64>>::u();
        let mut k_6522: f64 = f64::NAN;
        let mut v_2_9583: [f64; 3] = <[f64; 3]>::u();
        z_6517 = self.st.cat(self.st.hex(&h_6515), self.st.num(d_6516));
        m_6518 = self.g_G0_6293.r().mO_.get();
        v_6519 = m_6518.get((z_6517.0 as f64));
        if v_6519.clone().some() {
            return v_6519.clone();
        }
        v_2_9583 = self.f_C_1_0(h_6515);;
        r_6521 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
        k_6522 = self.f_clamp_2_4(({ let t0 = d_6516; if tr(t0) { t0 } else { 0.0 } } * (0.1 + (self.g_G0_6293.r().g_.r().get(6) * 1.35))), 0, 0.95);;
        i_6520 = 0;;
        'l1: while (i_6520 < 3) {
            r_6521.set(i_6520, m::min(255.0, (((((vg(&v_2_9583, i_6520) * self.g_G0_6293.r().lt_.r().get(i_6520)) / 200.0) + (self.g_G0_6293.r().fl_.get() * 26.0)) * (1.0 - k_6522)) + (self.g_G0_6293.r().s1_.r().get(i_6520) * k_6522))));;
            i_6520 = i_6520 + 1;
        }
        return { let t1 = z_6517; let t2 = r_6521.clone(); m_6518.set((t1.0 as f64), t2.clone()); t2 };
    }

    fn f_vl_619_1(&self, x_4109: f64, y_4110: f64, h_4111: f64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617(x_4109, y_4110, 1.0, h_4111, &c_4112, a_4113);
    }

    fn f_px_616_1(&self, x_4082: f64, y_4083: f64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8534: i64 = 0;
        let mut y_2_8535: i64 = 0;
        x_2_8534 = self.f_fl__615(x_4082);;
        y_2_8535 = self.f_fl__615(y_4083);;
        if (((((x_2_8534 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8534 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8535 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8535 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8535 * 128) + x_2_8534) * 3);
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

    fn f_hills_928(&self, G_6583: &R<S10>) {
        let mut x_6584: f64 = f64::NAN;
        let mut g_6585: Ta<f64> = <Ta<f64>>::u();
        let mut y_6586: f64 = f64::NAN;
        let mut sn_6587: f64 = f64::NAN;
        let mut X0_6588: f64 = f64::NAN;
        let mut X1_6589: f64 = f64::NAN;
        let mut w_6590: f64 = f64::NAN;
        let mut c1_6591: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6592: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6593: Arr<f64> = <Arr<f64>>::u();
        let mut li_6594: Arr<f64> = <Arr<f64>>::u();
        let mut wc_6595: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6596: Arr<f64> = <Arr<f64>>::u();
        let mut tc_6597: Arr<f64> = <Arr<f64>>::u();
        let mut t2_6598: Arr<f64> = <Arr<f64>>::u();
        let mut ws_6599: Arr<f64> = <Arr<f64>>::u();
        let mut cv_6600: f64 = f64::NAN;
        let mut x_2_9604: f64 = f64::NAN;
        g_6585 = G_6583.g_.get();
        sn_6587 = g_6585.get(4);
        X0_6588 = self.g_clip_6.x0_.get();
        X1_6589 = self.g_clip_6.x1_.get();
        w_6590 = (X1_6589 - X0_6588);
        c1_6591 = self.f_mix_4(&G_6583.hf_.get(), &G_6583.s1_.get(), (g_6585.get(6) * 0.8));
        c2_6592 = self.f_mix_4(&self.f_mix_4(&G_6583.hm_.get(), &Arr::of(vec![232.0, 240.0, 255.0]), ((sn_6587 * 0.45) * (1.0 - (G_6583.ni_.get() * 0.6)))), &G_6583.s1_.get(), (g_6585.get(6) * 0.6));
        c3_6593 = self.f_mix_4(&c2_6592, &G_6583.s1_.get(), 0.16);
        li_6594 = self.f_mix_4(&c1_6591, &G_6583.bm_.get(), (0.3 * g_6585.get(0)));
        wc_6595 = self.f_O_920((if (sn_6587 > 0.5) { [228.0, 204.0, 196.0] } else { [240.0, 220.0, 200.0] }), 0.4);
        wd_6596 = self.f_O_920([212.0, 192.0, 184.0], 0.4);
        tc_6597 = self.f_O_920([108.0, 132.0, 168.0], 0.4);
        t2_6598 = self.f_O_920([144.0, 168.0, 200.0], 0.4);
        ws_6599 = self.f_O_920([255.0, 255.0, 255.0], 0.3);
        cv_6600 = self.f_clamp_2_0(((sn_6587 * 1.4) - 0.2), 0, 1);
        x_6584 = X0_6588;;
        'l1: while (x_6584 < X1_6589) {
            self.f_vl_619_1(x_6584, self.g_HF_6304.getf(x_6584), (22.0 - self.g_HF_6304.getf(x_6584)), &c1_6591, f64::NAN);
            self.f_px_616_1(x_6584, self.g_HF_6304.getf(x_6584), &li_6594, f64::NAN);
            y_6586 = self.g_HM_6305.getf(x_6584);;
            self.f_vl_619_1(x_6584, y_6586, (22.0 - y_6586), &c2_6592, f64::NAN);
            if (((x_6584 * 7.0) % 11.0) < 5.0) {
                self.f_px_616_1(x_6584, (y_6586 + 1.0), &c3_6593, f64::NAN);
            }
            x_6584 = x_6584 + 1.0;
        }
        self.f_rect_617(X0_6588, 20.0, w_6590, 2.0, &tc_6597, f64::NAN);
        self.f_hl_618_0(X0_6588, 22, w_6590, &wd_6596, f64::NAN);
        self.f_rect_617(X0_6588, 23.0, w_6590, 5.0, &wc_6595, f64::NAN);
        self.f_hl_618_0(X0_6588, 27, w_6590, &wd_6596, f64::NAN);
        x_2_9604 = X0_6588;;
        'l2: while (x_2_9604 < X1_6589) {
            if ((x_2_9604 % 4.0) == 0.0) {
                self.f_px_616_0(x_2_9604, 21, &t2_6598, f64::NAN);
            }
            if (self.f_hsh_901_0((x_2_9604 * 0.7)) < cv_6600) {
                self.f_px_616_0(x_2_9604, 20, &ws_6599, f64::NAN);
            }
            if (self.f_hsh_901_0((x_2_9604 * 1.9)) < (cv_6600 * 0.8)) {
                self.f_px_616_0(x_2_9604, 19, &ws_6599, f64::NAN);
            }
            if ((x_2_9604 % 26.0) == 8.0) {
                self.f_vl_619_0(x_2_9604, 22, 6, &wd_6596, f64::NAN);
            }
            x_2_9604 = x_2_9604 + 1.0;
        }
    }

    fn f_splashes_930(&self, G_6631: &R<S10>, wl_6632: &Arr<f64>, fd_6633: f64) {
        let mut n_6634: i64 = 0;
        let mut i_6635: i64 = 0;
        let mut q_6636: f64 = f64::NAN;
        let mut k_6637: i64 = 0;
        let mut x_6638: f64 = f64::NAN;
        let mut y_6639: f64 = f64::NAN;
        let mut r_6640: i64 = 0;
        n_6634 = i64f(m::round((4.0 + (12.0 * G_6631.g_.r().get(1)))));
        i_6635 = 0;;
        'l1: while (i_6635 < n_6634) {
            q_6636 = ((self.g_TT_6289.get() * 1.2) + self.f_hsh_901_0(((i_6635 as f64) * 7.1)));;
            k_6637 = i64f(m::floor(q_6636));;
            q_6636 = (q_6636 - (k_6637 as f64));;
            x_6638 = (14.0 + (self.f_hsh_901_0((((i_6635 as f64) * 3.3) + ((k_6637 as f64) * 1.7))) * 100.0));;
            y_6639 = (30.0 + (self.f_hsh_901_0((((i_6635 as f64) * 5.9) + ((k_6637 as f64) * 2.3))) * 11.0));;
            r_6640 = i64f(m::round((q_6636 * 3.4)));;
            if ((self.g_NZ_6307.r().get((((i64f(m::floor(y_6639)) - 28) * 128) + i64f(m::floor(x_6638)))) * 0.8) < (fd_6633 - 0.05)) {
                self.f_gp_925_0((x_6638 - (r_6640 as f64)), y_6639, 1, 1, &wl_6632, (1.0 - (q_6636 * 0.6)));
                self.f_gp_925_0((x_6638 + (r_6640 as f64)), y_6639, 1, 1, &wl_6632, (1.0 - (q_6636 * 0.6)));
                if (q_6636 > 0.15) {
                    self.f_gp_925_0(((x_6638 - (r_6640 as f64)) + 1.0), (y_6639 + 1.0), 1.max(((r_6640 * 2) - 1)), 1, &wl_6632, (0.7 - (q_6636 * 0.6)));
                }
            }
            if (q_6636 < 0.2) {
                self.f_gp_925_0(x_6638, (y_6639 - 1.0), 1, 2, &wl_6632, f64::NAN);
            }
            i_6635 = i_6635 + 1;
        }
    }

    fn f_gp_925_2(&self, x_6556: f64, y_6557: i64, w_6558: i64, h_6559: i64, c_6560: &Arr<f64>, a_6561: f64) {
        self.f_rect_617((i64f(m::round(x_6556)) as f64), (y_6557 as f64), (w_6558 as f64), (h_6559 as f64), &c_6560, a_6561);
    }

    fn f_gp_925_3(&self, x_6556: i64, y_6557: i64, w_6558: i64, h_6559: i64, c_6560: &Arr<f64>, a_6561: f64) {
        self.f_rect_617((x_6556 as f64), (y_6557 as f64), (w_6558 as f64), (h_6559 as f64), &c_6560, a_6561);
    }

    fn f_lying_931(&self, G_6641: &R<S10>, sn_6642: f64) {
        let mut g_6643: Ta<f64> = <Ta<f64>>::u();
        let mut i_6644: i64 = 0;
        let mut x_6645: f64 = f64::NAN;
        let mut y_6646: i64 = 0;
        let mut n_6647: f64 = f64::NAN;
        let mut lc_6648: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut da_6649: f64 = f64::NAN;
        let mut sh_6650: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9618: i64 = 0;
        let mut y_4_9620: f64 = f64::NAN;
        g_6643 = G_6641.g_.get();
        n_6647 = (((0.25 + g_6643.get(12)) * (1.0 - sn_6642)) * (1.0 - (g_6643.get(11) * 0.6)));
        lc_6648 = Arr::<Arr<f64>>::of(vec![self.f_O_920([232.0, 72.0, 56.0], 0.1), self.f_O_920([248.0, 140.0, 56.0], 0.1), self.f_O_920([200.0, 48.0, 72.0], 0.1)]);
        da_6649 = (g_6643.get(0) * ((0.13 + (G_6641.du_.get() * 0.3)) + (G_6641.ni_.get() * 0.1)));
        sh_6650 = self.f_mix_4(&G_6641.s0_.get(), &Arr::of(vec![80.0, 64.0, 108.0]), 0.5);
        if (da_6649 > 0.03) {
            y_6646 = 36;;
            'l1: while (y_6646 < 42) {
                self.f_gp_925_2((56.0 - (((y_6646 - 36) as f64) * 0.8)), y_6646, 6, 1, &sh_6650, da_6649);
                self.f_gp_925_3((88 + ((y_6646 - 36) * 2)), y_6646, 9, 1, &sh_6650, da_6649);
                self.f_gp_925_3((27 - ((y_6646 - 36) * 2)), y_6646, 14, 1, &sh_6650, (da_6649 * 0.7));
                y_6646 = y_6646 + 1;
            }
            y_2_9618 = 30;;
            'l2: while (y_2_9618 < 34) {
                self.f_gp_925_3((66 + ((i32i(y_2_9618) & i32i(1)) * 3)), y_2_9618, 60, 1, &sh_6650, (da_6649 * 0.6));
                y_2_9618 = y_2_9618 + 1;
            }
        }
        i_6644 = 0;;
        'l3: while (i_6644 < 50) {
            if (self.f_hsh_901_0(((i_6644 as f64) * 7.3)) < n_6647) {
                x_6645 = (13.0 + (self.f_hsh_901_0(((i_6644 as f64) * 3.7)) * 104.0));;
                y_4_9620 = (30.0 + (self.f_hsh_901_0(((i_6644 as f64) * 5.1)) * 12.0));;
                self.f_gp_925_0(x_6645, y_4_9620, 2, 1, &lc_6648.get((i_6644 % 3)), f64::NAN);
            }
            i_6644 = i_6644 + 1;
        }
    }

    fn f_ground_929(&self, G_6601: &R<S10>) {
        let mut g_6602: Ta<f64> = <Ta<f64>>::u();
        let mut f_6603: Ta<u8> = <Ta<u8>>::u();
        let mut x_6604: f64 = f64::NAN;
        let mut y_6605: i64 = 0;
        let mut i_6606: f64 = f64::NAN;
        let mut k_6607: f64 = f64::NAN;
        let mut n_6608: f64 = f64::NAN;
        let mut c_6609: Arr<f64> = <Arr<f64>>::u();
        let mut h_6610: f64 = f64::NAN;
        let mut b_6611: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6612: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6613: f64 = f64::NAN;
        let mut sl_6614: f64 = f64::NAN;
        let mut ha_6615: f64 = f64::NAN;
        let mut fd_6616: f64 = f64::NAN;
        let mut w1_6617: Arr<f64> = <Arr<f64>>::u();
        let mut wl_6618: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6619: Arr<f64> = <Arr<f64>>::u();
        let mut ws_6620: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6621: Arr<f64> = <Arr<f64>>::u();
        let mut s1_6622: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6623: Arr<f64> = <Arr<f64>>::u();
        let mut sg_6624: f64 = f64::NAN;
        let mut sb_6625: Arr<f64> = <Arr<f64>>::u();
        let mut q_6626: f64 = f64::NAN;
        let mut X0_6627: f64 = f64::NAN;
        let mut X1_6628: f64 = f64::NAN;
        let mut rf_6629: Arr<f64> = <Arr<f64>>::u();
        let mut dp_6630: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9606: f64 = f64::NAN;
        g_6602 = G_6601.g_.get();
        f_6603 = self.g_fb_5.clone();
        b_6611 = G_6601.gr_.get();
        dk_6612 = self.f_mix_4(&b_6611, &self.f_mix_4(&G_6601.s0_.get(), &Arr::of(vec![128.0, 120.0, 160.0]), 0.5), 0.24);
        sn_6613 = g_6602.get(4);
        sl_6614 = g_6602.get(5);
        ha_6615 = (self.g_ST_6292.r().hl_.get() * 0.42);
        fd_6616 = (g_6602.get(11) * 1.1);
        w1_6617 = self.f_mix_4(&self.f_mix_4(&G_6601.s0_.get(), &G_6601.s1_.get(), 0.62), &G_6601.gr_.get(), 0.12);
        wl_6618 = self.f_mix_4(&w1_6617, &Arr::of(vec![255.0, 255.0, 255.0]), 0.22);
        wd_6619 = self.f_mix_4(&w1_6617, &G_6601.s0_.get(), 0.35);
        ws_6620 = self.f_O_920([255.0, 255.0, 255.0], 0.1);
        wt_6621 = self.f_mix_4(&ws_6620, &self.f_mix_4(&G_6601.s0_.get(), &Arr::of(vec![140.0, 168.0, 224.0]), 0.5), 0.22);
        s1_6622 = self.f_mix_4(&ws_6620, &b_6611, 0.15);
        s2_6623 = self.f_mix_4(&ws_6620, &G_6601.s0_.get(), 0.45);
        sg_6624 = G_6601.fg_.get();
        sb_6625 = self.f_mix_4(&ws_6620, &self.f_mix_4(&G_6601.s0_.get(), &Arr::of(vec![140.0, 176.0, 232.0]), 0.5), 0.13);
        X0_6627 = self.g_clip_6.x0_.get();
        X1_6628 = self.g_clip_6.x1_.get();
        rf_6629 = self.f_mix_4(&w1_6617, &self.f_O_920([232.0, 72.0, 56.0], 0.1), 0.4);
        dp_6630 = Arr::<f64>::of(vec![]);
        x_6604 = X0_6627;;
        'l1: while (x_6604 < X1_6628) {
            dp_6630.setf(x_6604, m::sin(((x_6604 * 0.28) + (self.g_TT_6289.get() * 1.3))));;
            x_6604 = x_6604 + 1.0;
        }
        y_6605 = 0;;
        'l2: while (y_6605 < 14) {
            x_2_9606 = X0_6627;;
            'l3: while (x_2_9606 < X1_6628) {
                k_6607 = (((y_6605 * 128) as f64) + x_2_9606);;
                n_6608 = self.g_NZ_6307.r().getf(k_6607);;
                h_6610 = ((n_6608 * 0.8) + (((13 - y_6605) as f64) * 0.018));;
                if (n_6608 < (sn_6613 * 1.25)) {
                    c_6609 = (if (((n_6608 < ((sn_6613 * 1.25) - 0.55)) && (self.g_GV_6306.r().getif(k_6607) != 0)) && (((x_2_9606 + (y_6605 as f64)) % 5.0) < 2.0)) { wt_6621.clone() } else { sb_6625.clone() });;
                } else {
                    if (n_6608 < (sl_6614 * 0.7)) {
                        c_6609 = (if (n_6608 < ((sl_6614 * 0.7) - 0.1)) { s1_6622.clone() } else { s2_6623.clone() });;
                    } else {
                        if (h_6610 < fd_6616) {
                            c_6609 = (if ((h_6610 > (fd_6616 - 0.05)) && (fd_6616 < 0.95)) { dk_6612.clone() } else { (if ((dp_6630.getf(x_2_9606) * ((if ((i32i(y_6605) & i32i(1)) != 0) { 1 } else { (-1) }) as f64)) > 0.8) { wl_6618.clone() } else { (if ((((x_2_9606 > 70.0) && (x_2_9606 < 118.0)) && (y_6605 > 8)) && (((x_2_9606 + ((y_6605 * 3) as f64)) % 9.0) < 6.0)) { rf_6629.clone() } else { (if ((y_6605 > 9) && (dp_6630.getf(x_2_9606) > 0.2)) { wd_6619.clone() } else { w1_6617.clone() }) }) }) });;
                        } else {
                            if ((ha_6615 > 0.01) && (n_6608 < (ha_6615 * (if (self.g_GV_6306.r().getif(k_6607) != 0) { 1.5 } else { 1.05 })))) {
                                c_6609 = (if ((self.g_GV_6306.r().getif(k_6607) != 0) && (n_6608 > (ha_6615 * 1.2))) { wt_6621.clone() } else { ws_6620.clone() });;
                            } else {
                                c_6609 = (if (self.g_GV_6306.r().getif(k_6607) != 0) { dk_6612.clone() } else { b_6611.clone() });;
                            }
                        }
                    }
                }
                i_6606 = (((((y_6605 + 28) * 128) as f64) + x_2_9606) * 3.0);;
                if (sg_6624 > 0.02) {
                    q_6626 = (sg_6624 * (0.72 - ((y_6605 as f64) * 0.05)));;
                    f_6603.setf(i_6606, (c_6609.get(0) + ((G_6601.s1_.r().get(0) - c_6609.get(0)) * q_6626)));;
                    f_6603.setf((i_6606 + 1.0), (c_6609.get(1) + ((G_6601.s1_.r().get(1) - c_6609.get(1)) * q_6626)));;
                    f_6603.setf((i_6606 + 2.0), (c_6609.get(2) + ((G_6601.s1_.r().get(2) - c_6609.get(2)) * q_6626)));;
                } else {
                    f_6603.setf(i_6606, c_6609.get(0));;
                    f_6603.setf((i_6606 + 1.0), c_6609.get(1));;
                    f_6603.setf((i_6606 + 2.0), c_6609.get(2));;
                }
                x_2_9606 = x_2_9606 + 1.0;
            }
            y_6605 = y_6605 + 1;
        }
        if (g_6602.get(1) > 0.05) {
            self.f_splashes_930(&G_6601, &wl_6618, fd_6616);
        }
        self.f_lying_931(&G_6601, sn_6613);
    }

    fn f_mistLow_960(&self, G_6916: &R<S10>) {
        let mut x_6917: f64 = f64::NAN;
        let mut y_6918: i64 = 0;
        let mut q_6919: f64 = f64::NAN;
        y_6918 = 12;;
        'l1: while (y_6918 < 40) {
            x_6917 = self.g_clip_6.x0_.get();;
            'l2: while (x_6917 < self.g_clip_6.x1_.get()) {
                q_6919 = (G_6916.g_.r().get(6) * (0.16 + (0.24 * m::sin((((x_6917 * 0.07) + ((y_6918 as f64) * 0.35)) + (self.g_TT_6289.get() * 0.4))))));;
                if (q_6919 > 0.02) {
                    self.f_rect_617(x_6917, (y_6918 as f64), 3.0, 1.0, &G_6916.s1_.get(), q_6919);
                }
                x_6917 = (x_6917 + 3.0);;
            }
            y_6918 = y_6918 + 1;
        }
    }

    fn f_moss_933(&self, G_6659: &R<S10>) {
        let mut g_6660: Ta<f64> = <Ta<f64>>::u();
        let mut sn_6661: f64 = f64::NAN;
        let mut wh_6662: Arr<f64> = <Arr<f64>>::u();
        let mut m1_6663: Arr<f64> = <Arr<f64>>::u();
        let mut m2_6664: Arr<f64> = <Arr<f64>>::u();
        let mut m3_6665: Arr<f64> = <Arr<f64>>::u();
        let mut y_6666: i64 = 0;
        let mut w_6667: [f64; 7] = <[f64; 7]>::u();
        let mut i_6668: i64 = 0;
        g_6660 = G_6659.g_.get();
        sn_6661 = self.f_clamp_2_2(((g_6660.get(4) * 1.3) - 0.15), 0.0, 1.0);
        wh_6662 = self.f_O_920([255.0, 255.0, 255.0], 0.2);
        m1_6663 = self.f_mix_4(&self.f_O_920([92.0, 172.0, 108.0], 0.35), &wh_6662, sn_6661);
        m2_6664 = self.f_mix_4(&self.f_O_920([132.0, 200.0, 120.0], 0.35), &wh_6662, sn_6661);
        m3_6665 = self.f_mix_4(&self.f_O_920([68.0, 144.0, 112.0], 0.35), &self.f_mix_4(&wh_6662, &G_6659.s0_.get(), 0.2), sn_6661);
        w_6667 = [15.0, 21.0, 25.0, 26.0, 25.0, 21.0, 13.0];
        y_6666 = 0;;
        'l1: while (y_6666 < 7) {
            self.f_hl_618_0(((95.0 - vg(&w_6667, y_6666)) - ((i32i(y_6666) & i32i(1)) as f64)), (32 + y_6666), ((vg(&w_6667, y_6666) * 2.0) + 1.0), &(if (y_6666 < 5) { m1_6663.clone() } else { m3_6665.clone() }), f64::NAN);
            y_6666 = y_6666 + 1;
        }
        self.f_hl_618_1(82, 33, 9, &m2_6664, f64::NAN);
        self.f_hl_618_1(100, 33, 11, &m2_6664, f64::NAN);
        self.f_hl_618_1(107, 35, 8, &m2_6664, f64::NAN);
        if (g_6660.get(5) > 0.1) {
            i_6668 = 0;;
            'l2: while (i_6668 < 12) {
                self.f_gp_925_0((72.0 + (self.f_hsh_901_0(((i_6668 as f64) * 2.3)) * 44.0)), (33.0 + (self.f_hsh_901_0(((i_6668 as f64) * 4.1)) * 4.0)), 3, 1, &wh_6662, self.f_clamp_2_2(((g_6660.get(5) * 1.4) - self.f_hsh_901_1(i_6668)), 0.0, 1.0));
                i_6668 = i_6668 + 1;
            }
        }
    }

    fn f_R_913_1(&self, x_6465: i64, y_6466: i64, w_6467: i64, h_6468: i64, c_6469: &Arr<f64>, a_6470: f64) {
        let l_g_SM_6296 = self.g_SM_6296.sl();
        let mut xa_6471: i64 = 0;
        let mut xb_6472: i64 = 0;
        let mut ya_6473: i64 = 0;
        let mut yb_6474: i64 = 0;
        let mut i_6475: i64 = 0;
        let mut j_6476: i64 = 0;
        let mut v_6477: f64 = f64::NAN;
        let mut k_6478: i64 = 0;
        let mut x_2_9566: i64 = 0;
        let mut y_2_9567: i64 = 0;
        x_2_9566 = x_6465;;
        y_2_9567 = y_6466;;
        if !self.g_MK_6294.get() {
            self.f_rect_617((x_2_9566 as f64), (y_2_9567 as f64), (w_6467 as f64), (h_6468 as f64), &c_6469, a_6470);
            return;
        }
        xa_6471 = (if (x_2_9566 < 0) { 0 } else { x_2_9566 });
        xb_6472 = (if ((x_2_9566 + w_6467) > 128) { 128 } else { (x_2_9566 + w_6467) });
        ya_6473 = (if (y_2_9567 < 3) { 3 } else { y_2_9567 });
        yb_6474 = (if ((y_2_9567 + h_6468) > 39) { 39 } else { (y_2_9567 + h_6468) });
        v_6477 = (if a_6470.is_nan() { (self.g_MW_6295.get() as f64) } else { ((self.g_MW_6295.get() as f64) * a_6470) });
        j_6476 = ya_6473;;
        'l1: while (j_6476 < yb_6474) {
            i_6475 = xa_6471;; k_6478 = ((j_6476 * 128) + xa_6471);;
            'l2: while (i_6475 < xb_6472) {
                if ((l_g_SM_6296.geti(k_6478) as f64) < v_6477) {
                    l_g_SM_6296.set(k_6478, v_6477);;
                }
                i_6475 = i_6475 + 1; k_6478 = k_6478 + 1;
            }
            j_6476 = j_6476 + 1;
        }
    }

    fn f_clearM_936(&self, x_6686: i64, y_6687: i64, w_6688: i64, h_6689: i64, a_6690: f64) {
        let l_g_SM_6296 = self.g_SM_6296.sl();
        let mut j_6691: i64 = 0;
        let mut i_6692: i64 = 0;
        j_6691 = y_6687;
        'l1: while (j_6691 < (y_6687 + h_6689)) {
            i_6692 = x_6686;
            'l2: while (i_6692 < (x_6686 + w_6688)) {
                { let t0 = ((j_6691 * 128) + i_6692); let t1 = l_g_SM_6296.geti(t0); let t2 = ((t1 as f64) * (1.0 - a_6690)); l_g_SM_6296.set(t0, t2);  };
                i_6692 = i_6692 + 1;
            }
            j_6691 = j_6691 + 1;
        }
    }

    fn f_lantern_935(&self, G_6677: &R<S10>) {
        let mut g_6678: Ta<f64> = <Ta<f64>>::u();
        let mut x_6679: i64 = 0;
        let mut st_6680: Arr<f64> = <Arr<f64>>::u();
        let mut s1_6681: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6682: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6683: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6684: f64 = f64::NAN;
        let mut on_6685: f64 = f64::NAN;
        g_6678 = G_6677.g_.get();
        x_6679 = 57;
        st_6680 = self.f_O_920([132.0, 144.0, 172.0], 0.35);
        s1_6681 = self.f_O_920([180.0, 188.0, 208.0], 0.35);
        s2_6682 = self.f_O_920([100.0, 112.0, 144.0], 0.35);
        wh_6683 = self.f_O_920([255.0, 255.0, 255.0], 0.15);
        sn_6684 = self.f_clamp_2_0(((g_6678.get(4) * 1.3) - 0.15), 0, 1);
        on_6685 = self.g_ST_6292.r().lan_.get();
        self.f_R_913_1((x_6679 - 1), 17, 2, 2, &s1_6681, f64::NAN);
        self.f_R_913_1((x_6679 - 3), 19, 6, 1, &s1_6681, f64::NAN);
        self.f_R_913_1((x_6679 - 5), 20, 10, 1, &st_6680, f64::NAN);
        self.f_R_913_1((x_6679 - 7), 21, 14, 2, &st_6680, f64::NAN);
        self.f_R_913_1((x_6679 - 7), 22, 14, 1, &s2_6682, f64::NAN);
        self.f_R_913_1((x_6679 - 4), 23, 8, 6, &st_6680, f64::NAN);
        self.f_R_913_1((x_6679 - 4), 23, 1, 6, &s1_6681, f64::NAN);
        if self.g_MK_6294.get() {
            if (on_6685 > 0.05) {
                self.f_clearM_936((x_6679 - 2), 24, 4, 4, on_6685);
            }
        } else {
            self.f_rect_617(((x_6679 - 2) as f64), 24.0, 4.0, 4.0, &self.f_mix_4(&s2_6682, &Arr::of(vec![255.0, 228.0, 144.0]), on_6685), f64::NAN);
        }
        self.f_R_913_1((x_6679 - 5), 29, 10, 1, &s1_6681, f64::NAN);
        self.f_R_913_1((x_6679 - 4), 30, 8, 1, &s2_6682, f64::NAN);
        self.f_R_913_1((x_6679 - 2), 31, 4, 4, &st_6680, f64::NAN);
        self.f_R_913_1((x_6679 - 2), 31, 1, 4, &s1_6681, f64::NAN);
        self.f_R_913_1((x_6679 - 4), 35, 8, 1, &st_6680, f64::NAN);
        self.f_R_913_1((x_6679 - 5), 36, 10, 1, &s2_6682, f64::NAN);
        if ((sn_6684 > 0.05) && !self.g_MK_6294.get()) {
            self.f_R_913_1((x_6679 - 7), 20, 14, 1, &wh_6683, f64::NAN);
            self.f_R_913_1((x_6679 - 4), (19 - i64f(m::round(sn_6684))), 8, (1 + i64f(m::round(sn_6684))), &wh_6683, f64::NAN);
            self.f_R_913_1((x_6679 - 5), 28, 2, 1, &wh_6683, f64::NAN);
            self.f_R_913_1((x_6679 + 3), 28, 2, 1, &wh_6683, f64::NAN);
        }
        if ((on_6685 > 0.05) && !self.g_MK_6294.get()) {
            self.f_lite_903(x_6679, 26.0, 17, 13, ((on_6685 * (0.46 - (0.2 * g_6678.get(4)))) * (0.95 + (0.05 * m::sin((self.g_TT_6289.get() * 3.0))))), 1.0, 0.7, 0.3);
        }
    }

    fn f_rocks_934(&self, G_6669: &R<S10>) {
        let mut g_6670: Ta<f64> = <Ta<f64>>::u();
        let mut sn_6671: f64 = f64::NAN;
        let mut st_6672: Arr<f64> = <Arr<f64>>::u();
        let mut s1_6673: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6674: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6675: Arr<f64> = <Arr<f64>>::u();
        let mut wet_6676: bool = false;
        g_6670 = G_6669.g_.get();
        sn_6671 = self.f_clamp_2_0(((g_6670.get(4) * 1.3) - 0.15), 0, 1);
        st_6672 = self.f_O_920([132.0, 144.0, 172.0], 0.3);
        s1_6673 = self.f_O_920([180.0, 188.0, 208.0], 0.3);
        s2_6674 = self.f_O_920([100.0, 112.0, 144.0], 0.3);
        wh_6675 = self.f_O_920([255.0, 255.0, 255.0], 0.15);
        wet_6676 = (g_6670.get(1) > 0.25);
        self.f_R_913_1(114, 33, 7, 1, &s1_6673, f64::NAN);
        self.f_R_913_1(112, 34, 11, 2, &st_6672, f64::NAN);
        self.f_R_913_1(111, 36, 13, 2, &s2_6674, f64::NAN);
        self.f_R_913_1(112, 34, 4, 2, &s1_6673, f64::NAN);
        if ((sn_6671 > 0.05) && !self.g_MK_6294.get()) {
            self.f_R_913_1(113, (33 - i64f(m::round(sn_6671))), 9, (1 + i64f(m::round(sn_6671))), &wh_6675, f64::NAN);
        }
    }

    fn f_R_913_2(&self, x_6465: f64, y_6466: i64, w_6467: i64, h_6468: i64, c_6469: &Arr<f64>, a_6470: f64) {
        let l_g_SM_6296 = self.g_SM_6296.sl();
        let mut xa_6471: i64 = 0;
        let mut xb_6472: i64 = 0;
        let mut ya_6473: i64 = 0;
        let mut yb_6474: i64 = 0;
        let mut i_6475: i64 = 0;
        let mut j_6476: i64 = 0;
        let mut v_6477: f64 = f64::NAN;
        let mut k_6478: i64 = 0;
        let mut x_2_9566: i64 = 0;
        let mut y_2_9567: i64 = 0;
        x_2_9566 = i64f(m::round(x_6465));;
        y_2_9567 = y_6466;;
        if !self.g_MK_6294.get() {
            self.f_rect_617((x_2_9566 as f64), (y_2_9567 as f64), (w_6467 as f64), (h_6468 as f64), &c_6469, a_6470);
            return;
        }
        xa_6471 = (if (x_2_9566 < 0) { 0 } else { x_2_9566 });
        xb_6472 = (if ((x_2_9566 + w_6467) > 128) { 128 } else { (x_2_9566 + w_6467) });
        ya_6473 = (if (y_2_9567 < 3) { 3 } else { y_2_9567 });
        yb_6474 = (if ((y_2_9567 + h_6468) > 39) { 39 } else { (y_2_9567 + h_6468) });
        v_6477 = (if a_6470.is_nan() { (self.g_MW_6295.get() as f64) } else { ((self.g_MW_6295.get() as f64) * a_6470) });
        j_6476 = ya_6473;;
        'l1: while (j_6476 < yb_6474) {
            i_6475 = xa_6471;; k_6478 = ((j_6476 * 128) + xa_6471);;
            'l2: while (i_6475 < xb_6472) {
                if ((l_g_SM_6296.geti(k_6478) as f64) < v_6477) {
                    l_g_SM_6296.set(k_6478, v_6477);;
                }
                i_6475 = i_6475 + 1; k_6478 = k_6478 + 1;
            }
            j_6476 = j_6476 + 1;
        }
    }

    fn f_L_914_0(&self, x0_6479: f64, y0_6480: i64, x1_6481: f64, y1_6482: i64, c_6483: &Arr<f64>, wd_6484: i64) {
        let mut n_6485: i64 = 0;
        let mut z_6486: i64 = 0;
        n_6485 = 1.max(i64f(m::ceil(m::max(m::abs((x1_6481 - x0_6479)), ((y1_6482 - y0_6480).abs() as f64)))));
        z_6486 = 0;;
        'l1: while (z_6486 <= n_6485) {
            self.f_R_913_0((((x0_6479 + (((x1_6481 - x0_6479) * (z_6486 as f64)) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), ((((y0_6480 as f64) + ((((y1_6482 - y0_6480) * z_6486) as f64) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), wd_6484, wd_6484, &c_6483, f64::NAN);
            z_6486 = z_6486 + 1;
        }
    }

    fn f_L_914_1(&self, x0_6479: f64, y0_6480: i64, x1_6481: f64, y1_6482: f64, c_6483: &Arr<f64>, wd_6484: i64) {
        let mut n_6485: i64 = 0;
        let mut z_6486: i64 = 0;
        n_6485 = 1.max(i64f(m::ceil(m::max(m::abs((x1_6481 - x0_6479)), m::abs((y1_6482 - (y0_6480 as f64)))))));
        z_6486 = 0;;
        'l1: while (z_6486 <= n_6485) {
            self.f_R_913_0((((x0_6479 + (((x1_6481 - x0_6479) * (z_6486 as f64)) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), ((((y0_6480 as f64) + (((y1_6482 - (y0_6480 as f64)) * (z_6486 as f64)) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), wd_6484, wd_6484, &c_6483, f64::NAN);
            z_6486 = z_6486 + 1;
        }
    }

    fn f_trunk_941(&self, G_6732: &R<S10>) {
        let mut w_6733: f64 = f64::NAN;
        let mut tk_6734: Arr<f64> = <Arr<f64>>::u();
        let mut t1_6735: Arr<f64> = <Arr<f64>>::u();
        let mut t2_6736: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6737: Arr<f64> = <Arr<f64>>::u();
        let mut i_6738: i64 = 0;
        let mut x_6739: f64 = f64::NAN;
        let mut ww_6740: i64 = 0;
        let mut sn_6741: f64 = f64::NAN;
        let mut x_3_9637: f64 = f64::NAN;
        w_6733 = self.g_ST_6292.r().swy_.get();
        tk_6734 = self.f_O_920([116.0, 88.0, 112.0], 0.3);
        t1_6735 = self.f_O_920([160.0, 128.0, 152.0], 0.3);
        t2_6736 = self.f_O_920([88.0, 68.0, 96.0], 0.3);
        wh_6737 = self.f_O_920([255.0, 255.0, 255.0], 0.1);
        sn_6741 = self.f_clamp_2_0(((G_6732.g_.r().get(4) * 1.3) - 0.2), 0, 1);
        self.f_R_913_1(84, 35, 15, 1, &tk_6734, f64::NAN);
        self.f_R_913_1(86, 34, 10, 1, &tk_6734, f64::NAN);
        i_6738 = 0;;
        'l1: while (i_6738 < 17) {
            x_6739 = ((88.0 + (m::sin(((i_6738 as f64) * 0.2)) * 2.6)) + ((w_6733 * (i_6738 as f64)) * 0.014));;
            ww_6740 = (if (i_6738 < 2) { 8 } else { (if (i_6738 < 6) { 7 } else { (if (i_6738 < 11) { 6 } else { 5 }) }) });;
            self.f_R_913_2(x_6739, (34 - i_6738), ww_6740, 1, &tk_6734, f64::NAN);
            self.f_R_913_2(x_6739, (34 - i_6738), 2, 1, &t1_6735, f64::NAN);
            self.f_R_913_2(((x_6739 + (ww_6740 as f64)) - 1.0), (34 - i_6738), 1, 1, &t2_6736, f64::NAN);
            i_6738 = i_6738 + 1;
        }
        x_3_9637 = (92.0 + (w_6733 * 0.2));;
        self.f_L_914_0(x_3_9637, 19, (79.0 + (w_6733 * 0.4)), 12, &tk_6734, 3);
        self.f_L_914_0((79.0 + (w_6733 * 0.4)), 12, (71.0 + (w_6733 * 0.6)), 11, &tk_6734, 2);
        self.f_L_914_0((x_3_9637 + 2.0), 19, (108.0 + (w_6733 * 0.4)), 13, &tk_6734, 3);
        self.f_L_914_0((108.0 + (w_6733 * 0.4)), 13, (122.0 + (w_6733 * 0.6)), 12, &tk_6734, 2);
        self.f_L_914_0((x_3_9637 + 1.0), 18, (97.0 + (w_6733 * 0.6)), 5, &tk_6734, 3);
        self.f_L_914_0((90.0 + (w_6733 * 0.2)), 23, (80.0 + (w_6733 * 0.4)), 19, &tk_6734, 2);
        if !self.g_MK_6294.get() {
            self.f_L_914_0((x_3_9637 - 1.0), 18, (80.0 + (w_6733 * 0.4)), 11, &t1_6735, 1);
            if (sn_6741 > 0.3) {
                self.f_L_914_1((x_3_9637 - 2.0), 17, (79.0 + (w_6733 * 0.4)), 10.5, &wh_6737, 1);
                self.f_L_914_1((x_3_9637 + 4.0), 17, (108.0 + (w_6733 * 0.4)), 11.5, &wh_6737, 1);
            }
        }
    }

    fn f_crownLeaves_942(&self, G_6742: &R<S10>) {
        let l_g_RIP_6333 = self.g_RIP_6333.sl();
        let l_g_SM_6296 = self.g_SM_6296.sl();
        let mut g_6743: Ta<f64> = <Ta<f64>>::u();
        let mut m_6744: Ta<u8> = <Ta<u8>>::u();
        let mut w_6745: f64 = f64::NAN;
        let mut f_6746: Ta<u8> = <Ta<u8>>::u();
        let mut x_6747: i64 = 0;
        let mut y_6748: i64 = 0;
        let mut sx_6749: f64 = f64::NAN;
        let mut sy_6750: i64 = 0;
        let mut k_6751: f64 = f64::NAN;
        let mut c_6752: Arr<f64> = <Arr<f64>>::u();
        let mut i_6753: i64 = 0;
        let mut P_6754: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut ld_6755: R<S21> = <R<S21>>::u();
        let mut wh_6756: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6757: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6758: f64 = f64::NAN;
        let mut sl_6759: f64 = f64::NAN;
        let mut am_6760: f64 = f64::NAN;
        let mut sh_6761: i64 = 0;
        let mut xa_6762: f64 = f64::NAN;
        let mut xb_6763: f64 = f64::NAN;
        let mut da_6764: i64 = 0;
        let mut tw_6765: f64 = f64::NAN;
        let mut x_2_9639: f64 = f64::NAN;
        let mut c_3_9641: i64 = 0;
        let mut c_4_9642: Arr<f64> = <Arr<f64>>::u();
        let mut c_5_9643: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9645: f64 = f64::NAN;
        g_6743 = G_6742.g_.get();
        m_6744 = self.g_MS_6299.r().d[5].r().a_.get();
        w_6745 = self.g_ST_6292.r().swy_.get();
        f_6746 = self.g_fb_5.clone();
        ld_6755 = self.g_ST_6292.r().ld_.get();
        sn_6758 = self.f_clamp_2_0(((g_6743.get(4) * 1.35) - 0.15), 0, 1);
        sl_6759 = (g_6743.get(5) * 0.5);
        am_6760 = (0.62 + (g_6743.get(10) * 0.8));
        xa_6762 = (if self.g_MK_6294.get() { 0.0 } else { self.g_clip_6.x0_.get() });
        xb_6763 = (if self.g_MK_6294.get() { 128.0 } else { self.g_clip_6.x1_.get() });
        da_6764 = 0;
        x_6747 = 0;;
        'l1: while (x_6747 < 128) {
            l_g_RIP_6333.seti(x_6747, i64f(m::round(((m::sin((((x_6747 as f64) * 0.21) - (self.g_ST_6292.r().swp_.get() * 1.5))) * am_6760) + ((m::sin((((x_6747 as f64) * 0.083) + self.g_ST_6292.r().swp_.get())) * am_6760) * 0.6)))));;
            x_6747 = x_6747 + 1;
        }
        if !self.g_MK_6294.get() {
            wh_6756 = self.f_O_920([255.0, 255.0, 255.0], 0.1);;
            wd_6757 = self.f_mix_4(&wh_6756, &G_6742.s0_.get(), 0.25);;
            P_6754 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_O_920([255.0, 176.0, 60.0], 0.25), self.f_O_920([248.0, 124.0, 64.0], 0.25), self.f_O_920([228.0, 76.0, 68.0], 0.25), self.f_O_920([192.0, 60.0, 84.0], 0.25)]);;
            if (G_6742.ni_.get() > 0.02) {
                c_6752 = self.f_mix_4(&G_6742.s1_.get(), &Arr::of(vec![232.0, 120.0, 160.0]), 0.6);;
                i_6753 = 1;;
                'l2: while (i_6753 < 5) {
                    { let t0 = i_6753; let t1 = self.f_mix_4(&P_6754.get(i_6753), &c_6752, (G_6742.ni_.get() * vg(&([0.0, 0.62, 0.45, 0.28, 0.2]), i_6753))); P_6754.set(t0, t1); };
                    i_6753 = i_6753 + 1;
                }
            }
            if (g_6743.get(0) > 0.05) {
                {  let t2 = self.f_mix_4(&P_6754.get(1), &G_6742.bm_.get(), (0.25 * g_6743.get(0))); P_6754.set(1, t2); };
            }
        }
        y_6748 = 0;;
        'l3: while (y_6748 < 25) {
            'c3: {
                sh_6761 = i64f(m::round((w_6745 * (1.0 - ((y_6748 as f64) / 34.0)))));;
                if ((y_6748 + 2) < 3) {
                    break 'c3;
                }
                x_2_9639 = xa_6762;;
                'l4: while (x_2_9639 < xb_6763) {
                    'c4: {
                        sx_6749 = ((x_2_9639 - 53.0) - (sh_6761 as f64));;
                        if ((sx_6749 < 0.0) || (sx_6749 >= 78.0)) {
                            if (sx_6749 < 0.0) {
                                break 'c4;
                            }
                            sx_6749 = ((78 - 1) as f64);;
                        }
                        sy_6750 = (y_6748 - l_g_RIP_6333.getif(x_2_9639));;
                        if (sy_6750 < 0) {
                            sy_6750 = 0;;
                        }
                        if (sy_6750 >= 25) {
                            break 'c4;
                        }
                        k_6751 = (((sy_6750 * 78) as f64) + sx_6749);;
                        c_3_9641 = m_6744.getif(k_6751);;
                        if !(c_3_9641 != 0) {
                            break 'c4;
                        }
                        i_3_9645 = ((((y_6748 + 2) * 128) as f64) + x_2_9639);;
                        if self.g_MK_6294.get() {
                            if (l_g_SM_6296.getif(i_3_9645) < 225) {
                                l_g_SM_6296.setif(i_3_9645, (if (c_3_9641 == 1) { 170 } else { 225 }));;
                            }
                            break 'c4;
                        }
                        i_3_9645 = (i_3_9645 * 3.0);;
                        if ((sn_6758 > 0.02) || (sl_6759 > 0.02)) {
                            tw_6765 = (self.g_TOP_6308.r().getif(k_6751) as f64);;
                            if ((ld_6755.a_.get() > 0.01) && (m::abs((x_2_9639 - ld_6755.x_.get())) < 9.0)) {
                                tw_6765 = (tw_6765 + (ld_6755.a_.get() * 4.0));;
                            }
                            if ((tw_6765 < (sn_6758 * 2.8)) || ((tw_6765 < 2.0) && ((((sx_6749 * 13.0) + ((sy_6750 * 7) as f64)) % 10.0) < (sl_6759 * 10.0)))) {
                                c_4_9642 = (if (tw_6765 > 1.5) { wd_6757.clone() } else { wh_6756.clone() });;
                                f_6746.setf(i_3_9645, c_4_9642.get(0));;
                                f_6746.setf((i_3_9645 + 1.0), c_4_9642.get(1));;
                                f_6746.setf((i_3_9645 + 2.0), c_4_9642.get(2));;
                                break 'c4;
                            }
                        }
                        c_5_9643 = P_6754.get(c_3_9641);;
                        f_6746.setf(i_3_9645, c_5_9643.get(0));;
                        f_6746.setf((i_3_9645 + 1.0), c_5_9643.get(1));;
                        f_6746.setf((i_3_9645 + 2.0), c_5_9643.get(2));;
                    }
                    x_2_9639 = x_2_9639 + 1.0;
                }
            }
            y_6748 = y_6748 + 1;
        }
    }

    fn f_load_944(&self, G_6769: &R<S10>) {
        let mut d_6770: R<S21> = <R<S21>>::u();
        let mut wh_6771: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6772: Arr<f64> = <Arr<f64>>::u();
        let mut u_6773: f64 = f64::NAN;
        let mut y_6774: f64 = f64::NAN;
        let mut i_6775: i64 = 0;
        let mut r_6776: f64 = f64::NAN;
        let mut y_2_9651: f64 = f64::NAN;
        d_6770 = self.g_ST_6292.r().ld_.get();
        if (!tr(d_6770.on_.get()) || (d_6770.t_.get() > 2.6)) {
            return;
        }
        wh_6771 = self.f_O_920([255.0, 255.0, 255.0], 0.1);;
        wd_6772 = self.f_mix_4(&wh_6771, &G_6769.s0_.get(), 0.2);;
        u_6773 = d_6770.t_.get();;
        if (u_6773 < 0.35) {
            return;
        }
        u_6773 = (u_6773 - 0.35);;
        y_6774 = (15.0 + ((40.0 * u_6773) * u_6773));;
        if (y_6774 < 34.0) {
            self.f_R_913_0((d_6770.x_.get() - 4.0), y_6774, 8, 2, &wh_6771, f64::NAN);
            self.f_R_913_0((d_6770.x_.get() - 2.0), (y_6774 + 2.0), 6, 2, &wd_6772, f64::NAN);
            self.f_R_913_0((d_6770.x_.get() - 6.0), (y_6774 - 5.0), 3, 2, &wh_6771, f64::NAN);
            self.f_R_913_0((d_6770.x_.get() + 5.0), (y_6774 - 4.0), 2, 2, &wh_6771, f64::NAN);
            self.f_R_913_0(d_6770.x_.get(), (y_6774 - 8.0), 2, 1, &wh_6771, f64::NAN);
        } else {
            u_6773 = (u_6773 - 0.69);;
            i_6775 = 0;;
            'l1: while (i_6775 < 9) {
                r_6776 = (((i_6775 - 4) as f64) * (2.0 + (u_6773 * 5.0)));;
                y_2_9651 = (34.0 - (((4.0 - (((i_6775 - 4).abs() as f64) * 0.7)) * m::sin(m::min((u_6773 * 2.2), 3.141592653589793))) * 1.6));;
                if (u_6773 < 1.4) {
                    self.f_R_913_0((d_6770.x_.get() + r_6776), y_2_9651, (2 - (i32i(i_6775) & i32i(1))), (1 + (if ((i_6775 % 3) == 0) { 1 } else { 0 })), &wh_6771, self.f_clamp_2_2((1.6 - u_6773), 0.0, 1.0));
                }
                i_6775 = i_6775 + 1;
            }
            self.f_R_913_2((d_6770.x_.get() - 6.0), 34, 13, 1, &wh_6771, f64::NAN);
        }
    }

    fn f_hl_618_2(&self, x_4104: f64, y_4105: i64, w_4106: i64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, (y_4105 as f64), (w_4106 as f64), 1.0, &c_4107, a_4108);
    }

    fn f_px_616_2(&self, x_4082: f64, y_4083: i64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8534: i64 = 0;
        let mut y_2_8535: i64 = 0;
        x_2_8534 = self.f_fl__615(x_4082);;
        y_2_8535 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8534 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8534 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8535 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8535 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8535 * 128) + x_2_8534) * 3);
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

    fn f_basin_938(&self, F_6696: &R<S20>, wa_6697: &Arr<f64>, wd_6698: &Arr<f64>) {
        let mut u_6699: i64 = 0;
        let mut q_6700: f64 = f64::NAN;
        let mut r_6701: f64 = f64::NAN;
        let mut q_3_9629: f64 = f64::NAN;
        self.f_rect_617(18.0, 36.0, 13.0, 2.0, &wd_6698, f64::NAN);
        self.f_hl_618_1(18, 36, 13, &self.f_mix_4(&wa_6697, &wd_6698, 0.5), f64::NAN);
        u_6699 = 0;;
        'l1: while (u_6699 < 2) {
            'c1: {
                q_6700 = (if (F_6696.s_.get() >= 0.0) { (((F_6696.s_.get() - 0.35) - ((u_6699 as f64) * 0.35)) / 1.35) } else { (if (F_6696.f_.get() < 0.5) { (((1.35 + (F_6696.f_.get() * 5.0)) - ((u_6699 as f64) * 0.35)) / 1.35) } else { -1.0 }) });;
                if ((q_6700 < 0.0) || (q_6700 > 1.0)) {
                    break 'c1;
                }
                r_6701 = (1.0 + (q_6700 * 6.0));;
                self.f_hl_618_2((24.5 - r_6701), 36, 2, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                self.f_hl_618_2((if ((23.5 + r_6701) > 30.0) { 29.0 } else { (23.5 + r_6701) }), 36, 2, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                if (r_6701 > 2.0) {
                    self.f_hl_618_0((24.5 - (r_6701 * 0.6)), 37, (r_6701 * 1.2), &wa_6697, f64::NAN);
                }
            }
            u_6699 = u_6699 + 1;
        }
        if (F_6696.s_.get() < 0.0) {
            q_3_9629 = ((self.g_TT_6289.get() * 1.1) % 1.0);;
            self.f_px_616_0((27.0 - (q_3_9629 * 3.0)), 37, &wa_6697, f64::NAN);
            self.f_px_616_2((28.0 + (q_3_9629 * 2.0)), 36, [255.0, 255.0, 255.0], f64::NAN);
        }
    }

    fn f_px_616_3(&self, x_4082: i64, y_4083: f64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8534: i64 = 0;
        let mut y_2_8535: i64 = 0;
        x_2_8534 = self.f_fl__615((x_4082 as f64));;
        y_2_8535 = self.f_fl__615(y_4083);;
        if (((((x_2_8534 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8534 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8535 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8535 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8535 * 128) + x_2_8534) * 3);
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

    fn f_L_914_2(&self, x0_6479: f64, y0_6480: f64, x1_6481: f64, y1_6482: f64, c_6483: &Arr<f64>, wd_6484: i64) {
        let mut n_6485: i64 = 0;
        let mut z_6486: i64 = 0;
        n_6485 = 1.max(i64f(m::ceil(m::max(m::abs((x1_6481 - x0_6479)), m::abs((y1_6482 - y0_6480))))));
        z_6486 = 0;;
        'l1: while (z_6486 <= n_6485) {
            self.f_R_913_0((((x0_6479 + (((x1_6481 - x0_6479) * (z_6486 as f64)) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), (((y0_6480 + (((y1_6482 - y0_6480) * (z_6486 as f64)) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), wd_6484, wd_6484, &c_6483, f64::NAN);
            z_6486 = z_6486 + 1;
        }
    }

    fn f_splash_939(&self, F_6702: &R<S20>, wa_6703: &Arr<f64>) {
        let mut i_6704: i64 = 0;
        let mut u_6705: f64 = f64::NAN;
        let mut v_6706: f64 = f64::NAN;
        i_6704 = 0;;
        'l1: while (i_6704 < 7) {
            'c1: {
                u_6705 = (((F_6702.s_.get() - 0.32) - ((i_6704 as f64) * 0.05)) / 0.55);;
                if ((u_6705 < 0.0) || (u_6705 > 1.0)) {
                    break 'c1;
                }
                v_6706 = (((i_6704 as f64) - 3.2) * 2.6);;
                self.f_R_913_0((25.0 + (v_6706 * u_6705)), (35.0 - (m::sin((u_6705 * 3.141592653589793)) * ((4 + ((i_6704 * 5) % 7)) as f64))), (if ((i_6704 % 3) != 0) { 1 } else { 2 }), (if ((i_6704 % 3) != 0) { 2 } else { 1 }), &(if ((i32i(i_6704) & i32i(1)) != 0) { Arr::of(vec![255.0, 255.0, 255.0]) } else { wa_6703.clone() }), f64::NAN);
            }
            i_6704 = i_6704 + 1;
        }
    }

    fn f_vl_619_2(&self, x_4109: i64, y_4110: i64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617((x_4109 as f64), (y_4110 as f64), 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_fountain_940(&self, G_6707: &R<S10>) {
        let mut g_6708: Ta<f64> = <Ta<f64>>::u();
        let mut F_6709: R<S20> = <R<S20>>::u();
        let mut q_6710: f64 = f64::NAN;
        let mut bg_6711: Arr<f64> = <Arr<f64>>::u();
        let mut bh_6712: Arr<f64> = <Arr<f64>>::u();
        let mut bd_6713: Arr<f64> = <Arr<f64>>::u();
        let mut wa_6714: Arr<f64> = <Arr<f64>>::u();
        let mut ws_6715: Arr<f64> = <Arr<f64>>::u();
        let mut st_6716: Arr<f64> = <Arr<f64>>::u();
        let mut s1_6717: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6718: Arr<f64> = <Arr<f64>>::u();
        let mut an_6719: f64 = f64::NAN;
        let mut ca_6720: f64 = f64::NAN;
        let mut sa_6721: f64 = f64::NAN;
        let mut PX_6722: i64 = 0;
        let mut PY_6723: i64 = 0;
        let mut mx_6724: f64 = f64::NAN;
        let mut my_6725: f64 = f64::NAN;
        let mut tx_6726: f64 = f64::NAN;
        let mut ty_6727: f64 = f64::NAN;
        let mut yb_6729: i64 = 0;
        let mut i_6730: i64 = 0;
        let mut w_6731: i64 = 0;
        let mut q_2_9633: f64 = f64::NAN;
        g_6708 = G_6707.g_.get();
        F_6709 = self.g_ST_6292.r().fo_.get();
        q_6710 = F_6709.q_.get();
        bg_6711 = self.f_O_920([124.0, 188.0, 108.0], 0.2);
        bh_6712 = self.f_O_920([188.0, 228.0, 148.0], 0.2);
        bd_6713 = self.f_O_920([76.0, 140.0, 92.0], 0.2);
        wa_6714 = self.f_mix_4(&G_6707.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        ws_6715 = self.f_O_920([255.0, 255.0, 255.0], 0.1);
        st_6716 = self.f_O_920([120.0, 132.0, 164.0], 0.2);
        s1_6717 = self.f_O_920([168.0, 180.0, 204.0], 0.2);
        s2_6718 = self.f_O_920([92.0, 104.0, 136.0], 0.2);
        an_6719 = (self.f_lerp_3_0(0.52, (-0.46), q_6710) - (if (F_6709.s_.get() < 0.0) { (self.f_smooth01_150(F_6709.f_.get(), 0.8, 1.0) * 0.1) } else { 0.0 }));
        ca_6720 = m::cos(an_6719);
        sa_6721 = m::sin(an_6719);
        PX_6722 = 37;
        PY_6723 = 31;
        mx_6724 = ((PX_6722 as f64) - (ca_6720 * 11.0));
        my_6725 = ((PY_6723 as f64) - (sa_6721 * 11.0));
        tx_6726 = ((PX_6722 as f64) + (ca_6720 * 9.0));
        ty_6727 = ((PY_6723 as f64) + (sa_6721 * 9.0));
        self.f_R_913_1(17, 35, 15, 1, &s1_6717, f64::NAN);
        self.f_R_913_1(16, 36, 17, 3, &st_6716, f64::NAN);
        self.f_R_913_1(17, 39, 15, 2, &st_6716, f64::NAN);
        self.f_R_913_1(19, 41, 11, 1, &s2_6718, f64::NAN);
        self.f_R_913_1(27, 38, 5, 3, &s2_6718, f64::NAN);
        if !self.g_MK_6294.get() {
            self.f_basin_938(&F_6709, &wa_6714, &self.f_mix_4(&wa_6714, &G_6707.s0_.get(), 0.35));
        }
        self.f_R_913_1(43, 36, 6, 1, &s1_6717, f64::NAN);
        self.f_R_913_1(42, 37, 8, 3, &st_6716, f64::NAN);
        self.f_R_913_1(42, 40, 8, 1, &s2_6718, f64::NAN);
        self.f_R_913_1(20, 20, 3, 17, &bd_6713, f64::NAN);
        self.f_R_913_1(20, 20, 2, 17, &bg_6711, f64::NAN);
        self.f_R_913_1(20, 20, 1, 17, &bh_6712, f64::NAN);
        self.f_R_913_1(23, 23, 6, 2, &bg_6711, f64::NAN);
        self.f_R_913_1(23, 23, 6, 1, &bh_6712, f64::NAN);
        self.f_R_913_1(28, 23, 1, 2, &bd_6713, f64::NAN);
        yb_6729 = (if (q_6710 > 0.5) { 36 } else { 26.max((i64f(m::round(my_6725)) - 1)) });;
        self.f_R_913_1(28, 25, 1, (yb_6729 - 25), &wa_6714, f64::NAN);
        if (!self.g_MK_6294.get() && (((i32f((self.g_TT_6289.get() * 7.0)) | i32i(0)) % 3) != 0)) {
            self.f_px_616_3(28, (25.0 + (((i32f((self.g_TT_6289.get() * 14.0)) | i32i(0)) as f64) % (1.max((yb_6729 - 25)) as f64))), [255.0, 255.0, 255.0], f64::NAN);
        }
        self.f_L_914_2(mx_6724, my_6725, tx_6726, ty_6727, &bg_6711, 4);
        self.f_L_914_2((mx_6724 - (sa_6721 * (-1.5))), (my_6725 - (ca_6720 * 1.5)), (tx_6726 + (sa_6721 * 1.5)), (ty_6727 - (ca_6720 * 1.5)), &bh_6712, 1);
        self.f_L_914_2((mx_6724 - (sa_6721 * 1.5)), (my_6725 + (ca_6720 * 1.5)), (tx_6726 - (sa_6721 * 1.5)), (ty_6727 + (ca_6720 * 1.5)), &bd_6713, 1);
        self.f_R_913_0(((PX_6722 as f64) + (ca_6720 * 4.0)), (((PY_6723 as f64) + (sa_6721 * 4.0)) - 1.5), 1, 4, &bd_6713, f64::NAN);
        self.f_R_913_0((mx_6724 - 1.0), (my_6725 - 1.0), 2, 2, &(if ((F_6709.f_.get() > 0.7) && (F_6709.s_.get() < 0.0)) { wa_6714.clone() } else { bd_6713.clone() }), f64::NAN);
        self.f_R_913_1((PX_6722 - 1), 31, 3, 10, &bd_6713, f64::NAN);
        self.f_R_913_1((PX_6722 - 1), 31, 2, 10, &bg_6711, f64::NAN);
        self.f_R_913_1(PX_6722, 31, 1, 1, &bh_6712, f64::NAN);
        if (((F_6709.s_.get() > 0.3) && (F_6709.s_.get() < 1.15)) && (F_6709.f_.get() > 0.02)) {
            w_6731 = (if (F_6709.f_.get() > 0.5) { 3 } else { 2 });;
            self.f_R_913_0((mx_6724 - 2.0), my_6725, w_6731, 2, &wa_6714, f64::NAN);
            self.f_splash_939(&F_6709, &wa_6714);
        }
        if ((g_6708.get(11) > 0.6) && !self.g_MK_6294.get()) {
            i_6730 = 0;;
            'l1: while (i_6730 < 4) {
                if ((((self.g_TT_6289.get() * 3.0) + ((i_6730 as f64) * 1.3)) % 3.0) < 2.3) {
                    self.f_vl_619_2(((17 + (i_6730 * 4)) + (if (i_6730 > 2) { 1 } else { 0 })), 37, 4, &wa_6714, f64::NAN);
                }
                i_6730 = i_6730 + 1;
            }
        }
        q_2_9633 = self.f_clamp_2_0(((g_6708.get(4) * 1.4) - 0.3), 0, 1);;
        if ((q_2_9633 > 0.2) && !self.g_MK_6294.get()) {
            self.f_hl_618_1(20, 19, 3, &ws_6715, f64::NAN);
            self.f_hl_618_1(23, 22, 6, &ws_6715, f64::NAN);
            self.f_hl_618_1(16, 35, 17, &ws_6715, f64::NAN);
            self.f_hl_618_1(43, 35, 6, &ws_6715, f64::NAN);
        }
    }

    fn f_L_914_3(&self, x0_6479: i64, y0_6480: i64, x1_6481: f64, y1_6482: i64, c_6483: &Arr<f64>, wd_6484: i64) {
        let mut n_6485: i64 = 0;
        let mut z_6486: i64 = 0;
        n_6485 = 1.max(i64f(m::ceil(m::max(m::abs((x1_6481 - (x0_6479 as f64))), ((y1_6482 - y0_6480).abs() as f64)))));
        z_6486 = 0;;
        'l1: while (z_6486 <= n_6485) {
            self.f_R_913_0(((((x0_6479 as f64) + (((x1_6481 - (x0_6479 as f64)) * (z_6486 as f64)) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), ((((y0_6480 as f64) + ((((y1_6482 - y0_6480) * z_6486) as f64) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), wd_6484, wd_6484, &c_6483, f64::NAN);
            z_6486 = z_6486 + 1;
        }
    }

    fn f_L_914_4(&self, x0_6479: i64, y0_6480: i64, x1_6481: f64, y1_6482: f64, c_6483: &Arr<f64>, wd_6484: i64) {
        let mut n_6485: i64 = 0;
        let mut z_6486: i64 = 0;
        n_6485 = 1.max(i64f(m::ceil(m::max(m::abs((x1_6481 - (x0_6479 as f64))), m::abs((y1_6482 - (y0_6480 as f64)))))));
        z_6486 = 0;;
        'l1: while (z_6486 <= n_6485) {
            self.f_R_913_0(((((x0_6479 as f64) + (((x1_6481 - (x0_6479 as f64)) * (z_6486 as f64)) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), ((((y0_6480 as f64) + (((y1_6482 - (y0_6480 as f64)) * (z_6486 as f64)) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), wd_6484, wd_6484, &c_6483, f64::NAN);
            z_6486 = z_6486 + 1;
        }
    }

    fn f_L_914_5(&self, x0_6479: i64, y0_6480: i64, x1_6481: i64, y1_6482: f64, c_6483: &Arr<f64>, wd_6484: i64) {
        let mut n_6485: i64 = 0;
        let mut z_6486: i64 = 0;
        n_6485 = 1.max(i64f(m::ceil(m::max(((x1_6481 - x0_6479).abs() as f64), m::abs((y1_6482 - (y0_6480 as f64)))))));
        z_6486 = 0;;
        'l1: while (z_6486 <= n_6485) {
            self.f_R_913_0(((((x0_6479 as f64) + ((((x1_6481 - x0_6479) * z_6486) as f64) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), ((((y0_6480 as f64) + (((y1_6482 - (y0_6480 as f64)) * (z_6486 as f64)) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), wd_6484, wd_6484, &c_6483, f64::NAN);
            z_6486 = z_6486 + 1;
        }
    }

    fn f_L_914_6(&self, x0_6479: i64, y0_6480: f64, x1_6481: i64, y1_6482: i64, c_6483: &Arr<f64>, wd_6484: i64) {
        let mut n_6485: i64 = 0;
        let mut z_6486: i64 = 0;
        n_6485 = 1.max(i64f(m::ceil(m::max(((x1_6481 - x0_6479).abs() as f64), m::abs(((y1_6482 as f64) - y0_6480))))));
        z_6486 = 0;;
        'l1: while (z_6486 <= n_6485) {
            self.f_R_913_0(((((x0_6479 as f64) + ((((x1_6481 - x0_6479) * z_6486) as f64) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), (((y0_6480 + ((((y1_6482 as f64) - y0_6480) * (z_6486 as f64)) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), wd_6484, wd_6484, &c_6483, f64::NAN);
            z_6486 = z_6486 + 1;
        }
    }

    fn f_R_913_3(&self, x_6465: i64, y_6466: f64, w_6467: i64, h_6468: i64, c_6469: &Arr<f64>, a_6470: f64) {
        let l_g_SM_6296 = self.g_SM_6296.sl();
        let mut xa_6471: i64 = 0;
        let mut xb_6472: i64 = 0;
        let mut ya_6473: i64 = 0;
        let mut yb_6474: i64 = 0;
        let mut i_6475: i64 = 0;
        let mut j_6476: i64 = 0;
        let mut v_6477: f64 = f64::NAN;
        let mut k_6478: i64 = 0;
        let mut x_2_9566: i64 = 0;
        let mut y_2_9567: i64 = 0;
        x_2_9566 = x_6465;;
        y_2_9567 = i64f(m::round(y_6466));;
        if !self.g_MK_6294.get() {
            self.f_rect_617((x_2_9566 as f64), (y_2_9567 as f64), (w_6467 as f64), (h_6468 as f64), &c_6469, a_6470);
            return;
        }
        xa_6471 = (if (x_2_9566 < 0) { 0 } else { x_2_9566 });
        xb_6472 = (if ((x_2_9566 + w_6467) > 128) { 128 } else { (x_2_9566 + w_6467) });
        ya_6473 = (if (y_2_9567 < 3) { 3 } else { y_2_9567 });
        yb_6474 = (if ((y_2_9567 + h_6468) > 39) { 39 } else { (y_2_9567 + h_6468) });
        v_6477 = (if a_6470.is_nan() { (self.g_MW_6295.get() as f64) } else { ((self.g_MW_6295.get() as f64) * a_6470) });
        j_6476 = ya_6473;;
        'l1: while (j_6476 < yb_6474) {
            i_6475 = xa_6471;; k_6478 = ((j_6476 * 128) + xa_6471);;
            'l2: while (i_6475 < xb_6472) {
                if ((l_g_SM_6296.geti(k_6478) as f64) < v_6477) {
                    l_g_SM_6296.set(k_6478, v_6477);;
                }
                i_6475 = i_6475 + 1; k_6478 = k_6478 + 1;
            }
            j_6476 = j_6476 + 1;
        }
    }

    fn f_L_914_7(&self, x0_6479: i64, y0_6480: f64, x1_6481: i64, y1_6482: f64, c_6483: &Arr<f64>, wd_6484: i64) {
        let mut n_6485: i64 = 0;
        let mut z_6486: i64 = 0;
        n_6485 = 1.max(i64f(m::ceil(m::max(((x1_6481 - x0_6479).abs() as f64), m::abs((y1_6482 - y0_6480))))));
        z_6486 = 0;;
        'l1: while (z_6486 <= n_6485) {
            self.f_R_913_0(((((x0_6479 as f64) + ((((x1_6481 - x0_6479) * z_6486) as f64) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), (((y0_6480 + (((y1_6482 - y0_6480) * (z_6486 as f64)) / (n_6485 as f64))) - ((wd_6484 as f64) / 2.0)) + 0.5), wd_6484, wd_6484, &c_6483, f64::NAN);
            z_6486 = z_6486 + 1;
        }
    }

    fn f_heron_951(&self, G_6834: &R<S10>) {
        let mut h_6835: R<S22> = <R<S22>>::u();
        let mut X_6836: i64 = 0;
        let mut B_6837: i64 = 0;
        let mut c_6838: Arr<f64> = <Arr<f64>>::u();
        let mut d_6839: Arr<f64> = <Arr<f64>>::u();
        let mut k_6840: Arr<f64> = <Arr<f64>>::u();
        let mut bl_6841: Arr<f64> = <Arr<f64>>::u();
        let mut u_6842: f64 = f64::NAN;
        let mut s_6843: f64 = f64::NAN;
        let mut y_6844: f64 = f64::NAN;
        let mut wy_6845: i64 = 0;
        let mut hx_6846: i64 = 0;
        let mut hy_6847: i64 = 0;
        let mut kx_6848: f64 = f64::NAN;
        let mut ky_6849: f64 = f64::NAN;
        let mut bk_6850: bool = false;
        let mut u_2_9669: f64 = f64::NAN;
        h_6835 = self.g_ST_6292.r().he_.get();
        B_6837 = 41;
        if !tr(h_6835.m_.get()) {
            return;
        }
        X_6836 = i64f(m::round(h_6835.x_.get()));;
        c_6838 = self.f_mix_4(&self.f_O_920([248.0, 250.0, 255.0], 0.15), &Arr::of(vec![240.0, 244.0, 255.0]), (if (G_6834.g_.r().get(6) > 0.5) { 0.1 } else { 0.45 }));;
        d_6839 = self.f_mix_4(&self.f_O_920([176.0, 188.0, 216.0], 0.15), &Arr::of(vec![192.0, 204.0, 232.0]), 0.3);;
        k_6840 = self.f_O_920([76.0, 84.0, 120.0], 0.2);;
        bl_6841 = self.f_O_920([240.0, 168.0, 64.0], 0.15);;
        if (h_6835.m_.get() != 2.0) {
            u_6842 = (if ((h_6835.m_.get() == 1.0) && (h_6835.t2_.get() < 0.62)) { (h_6835.t2_.get() / 0.62) } else { 0.0 });;
            kx_6848 = (((X_6836 + 2) as f64) + (m::sin((u_6842 * 3.141592653589793)) * 2.0));;
            ky_6849 = (((B_6837 - 5) as f64) - (m::sin((u_6842 * 3.141592653589793)) * 1.6));;
            self.f_L_914_3((X_6836 - 1), (B_6837 - 9), (((X_6836 - 1) as f64) - (u_6842 * 2.0)), (B_6837 - 5), &k_6840, 1);
            self.f_L_914_0((((X_6836 - 1) as f64) - (u_6842 * 2.0)), (B_6837 - 5), (((X_6836 - 1) as f64) - (u_6842 * 3.0)), (B_6837 - 1), &k_6840, 1);
            self.f_L_914_4((X_6836 + 1), (B_6837 - 9), kx_6848, ky_6849, &k_6840, 1);
            self.f_L_914_2(kx_6848, ky_6849, (((X_6836 + 1) as f64) + (u_6842 * 2.0)), (((B_6837 - 1) as f64) - (m::sin((u_6842 * 3.141592653589793)) * 2.4)), &k_6840, 1);
            self.f_R_913_1((X_6836 - 4), (B_6837 - 13), 8, 4, &d_6839, f64::NAN);
            self.f_R_913_1((X_6836 - 3), (B_6837 - 14), 6, 1, &c_6838, f64::NAN);
            self.f_R_913_1((X_6836 - 6), (B_6837 - 12), 3, 2, &k_6840, f64::NAN);
            self.f_R_913_1((X_6836 - 2), (B_6837 - 10), 5, 1, &c_6838, f64::NAN);
            hx_6846 = i64f(m::round(((X_6836 as f64) + h_6835.hx_.get())));;
            hy_6847 = i64f(m::round(((B_6837 as f64) + h_6835.hy_.get())));;
            bk_6850 = (h_6835.hx_.get() < 1.0);;
            self.f_L_914_5((X_6836 + 3), (B_6837 - 13), ((X_6836 + 3) + (if (h_6835.hx_.get() > 5.0) { 2 } else { 1 })), ((((B_6837 - 13) + hy_6847) as f64) / 2.0), &c_6838, 2);
            self.f_L_914_6(((X_6836 + 3) + (if (h_6835.hx_.get() > 5.0) { 2 } else { 1 })), ((((B_6837 - 13) + hy_6847) as f64) / 2.0), hx_6846, (hy_6847 + 1), &c_6838, 2);
            self.f_R_913_1((hx_6846 - 1), hy_6847, 3, 2, &c_6838, f64::NAN);
            self.f_R_913_1((if bk_6850 { (hx_6846 + 1) } else { (hx_6846 - 2) }), hy_6847, 2, 1, &k_6840, f64::NAN);
            if bk_6850 {
                self.f_R_913_1((hx_6846 - 3), (hy_6847 + 1), 2, 1, &bl_6841, f64::NAN);
                self.f_R_913_1((hx_6846 - 4), (hy_6847 + 2), 2, 1, &bl_6841, f64::NAN);
            } else {
                if (h_6835.hy_.get() > -13.0) {
                    self.f_R_913_1((hx_6846 + 2), (hy_6847 + 1), 2, 1, &bl_6841, f64::NAN);
                    self.f_R_913_1((hx_6846 + 3), (hy_6847 + 2), 2, 2, &bl_6841, f64::NAN);
                } else {
                    self.f_R_913_1((hx_6846 + 2), (hy_6847 + 1), 4, 1, &bl_6841, f64::NAN);
                }
            }
        } else {
            u_2_9669 = h_6835.t_.get();;
            y_6844 = ((((B_6837 - 12) as f64) - ((u_2_9669 * u_2_9669) * 3.6)) - (u_2_9669 * 2.0));;
            s_6843 = m::sin((u_2_9669 * 8.5));;
            wy_6845 = i64f(m::round((s_6843 * 5.0)));;
            self.f_R_913_3((X_6836 - 4), y_6844, 8, 2, &d_6839, f64::NAN);
            self.f_R_913_3((X_6836 + 4), (y_6844 - 1.0), 3, 2, &c_6838, f64::NAN);
            self.f_R_913_3((X_6836 + 7), (y_6844 - 1.0), 3, 1, &bl_6841, f64::NAN);
            self.f_L_914_7((X_6836 - 4), (y_6844 + 1.0), (X_6836 - 9), (y_6844 + 2.0), &k_6840, 1);
            self.f_L_914_7((X_6836 - 1), y_6844, (X_6836 - 4), (y_6844 - (wy_6845 as f64)), &d_6839, 2);
            self.f_L_914_7((X_6836 - 4), (y_6844 - (wy_6845 as f64)), (X_6836 - 8), ((y_6844 - ((wy_6845 as f64) * 1.3)) + 1.0), &k_6840, 2);
            self.f_L_914_7((X_6836 + 2), y_6844, (X_6836 + 1), (y_6844 - (wy_6845 as f64)), &c_6838, 2);
        }
    }

    fn f_leafAir_948(&self, G_6811: &R<S10>) {
        let mut a_6812: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut i_6813: i64 = 0;
        let mut p_6814: R<S19> = <R<S19>>::u();
        let mut u_6815: f64 = f64::NAN;
        let mut x_6816: f64 = f64::NAN;
        let mut y_6817: f64 = f64::NAN;
        let mut n_6818: bool = false;
        let mut w_6819: f64 = f64::NAN;
        let mut c_6820: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        a_6812 = self.g_ST_6292.r().lv_.get();
        w_6819 = G_6811.g_.r().get(10);
        c_6820 = Arr::<Arr<f64>>::of(vec![self.f_O_920([240.0, 80.0, 64.0], 0.1), self.f_O_920([252.0, 156.0, 64.0], 0.1), self.f_O_920([208.0, 60.0, 76.0], 0.1)]);
        i_6813 = 0;;
        'l1: while (i_6813 < 22) {
            'c1: {
                p_6814 = a_6812.get(i_6813);;
                if !tr(p_6814.on_.get()) {
                    break 'c1;
                }
                u_6815 = p_6814.u_.get();;
                x_6816 = ((p_6814.x_.get() - (u_6815 * (6.0 + (p_6814.w_.get() * 74.0)))) + (m::sin(((u_6815 * 9.0) + (i_6813 as f64))) * 2.4));;
                y_6817 = ((p_6814.y_.get() + (u_6815 * ((31.0 - p_6814.y_.get()) + p_6814.h_.get()))) - ((m::sin((u_6815 * 3.141592653589793)) * p_6814.w_.get()) * 9.0));;
                n_6818 = ((((self.g_TT_6289.get() * 2.6) + (i_6813 as f64)) % 2.0) < 1.0);;
                self.f_R_913_0(x_6816, y_6817, (if n_6818 { 2 } else { 1 }), (if n_6818 { 1 } else { 2 }), &c_6820.get((i_6813 % 3)), f64::NAN);
            }
            i_6813 = i_6813 + 1;
        }
    }

    fn f_lerp_3_2(&self, a_321: i64, b_322: f64, t_323: f64) -> f64 {
        return ((a_321 as f64) + ((b_322 - (a_321 as f64)) * t_323));
    }

    fn f_cloudShade_932(&self, G_6651: &R<S10>) {
        let mut x_6652: f64 = f64::NAN;
        let mut y_6653: i64 = 0;
        let mut i_6654: f64 = f64::NAN;
        let mut q_6655: f64 = f64::NAN;
        let mut f_6656: Ta<u8> = <Ta<u8>>::u();
        let mut a_6657: f64 = f64::NAN;
        let mut z_6658: f64 = f64::NAN;
        f_6656 = self.g_fb_5.clone();
        a_6657 = (G_6651.pw_.get() * (0.32 - (0.1 * G_6651.ni_.get())));
        if (a_6657 < 0.02) {
            return;
        }
        y_6653 = 14;;
        'l1: while (y_6653 < 47) {
            x_6652 = self.g_clip_6.x0_.get();; i_6654 = ((((y_6653 * 128) as f64) + x_6652) * 3.0);;
            'l2: while (x_6652 < self.g_clip_6.x1_.get()) {
                'c2: {
                    if ((y_6653 as f64) < self.g_HF_6304.getf(x_6652)) {
                        break 'c2;
                    }
                    z_6658 = ((G_6651.pool_.get() + 8.0) - (((y_6653 - 30) as f64) * 0.6));;
                    q_6655 = (1.0 - (a_6657 * self.f_clamp_2_0(((m::abs((x_6652 - z_6658)) - 13.0) / 5.0), 0, 1)));;
                    { let t0 = i_6654; let t1 = f_6656.getif(t0); let t2 = ((t1 as f64) * q_6655); f_6656.setf(t0, t2);  };
                    { let t3 = (i_6654 + 1.0); let t4 = f_6656.getif(t3); let t5 = ((t4 as f64) * q_6655); f_6656.setf(t3, t5);  };
                    { let t6 = (i_6654 + 2.0); let t7 = f_6656.getif(t6); let t8 = ((t7 as f64) * self.f_lerp_3_2(1, q_6655, 0.75)); f_6656.setf(t6, t8);  };
                }
                x_6652 = x_6652 + 1.0; i_6654 = (i_6654 + 3.0);;
            }
            y_6653 = y_6653 + 1;
        }
    }

    fn f_chain_945(&self, G_6777: &R<S10>) {
        let mut g_6778: Ta<f64> = <Ta<f64>>::u();
        let mut x_6779: i64 = 0;
        let mut y_6780: i64 = 0;
        let mut wa_6781: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6782: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6783: Arr<f64> = <Arr<f64>>::u();
        let mut r_6784: f64 = f64::NAN;
        let mut q_6786: f64 = f64::NAN;
        let mut s_6787: f64 = f64::NAN;
        let mut xx_6788: i64 = 0;
        let mut big_6789: bool = false;
        let mut q_3_9656: f64 = f64::NAN;
        g_6778 = G_6777.g_.get();
        x_6779 = 70;
        wa_6781 = self.f_mix_4(&G_6777.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        c1_6782 = self.f_O_920([140.0, 136.0, 164.0], 0.3);
        c2_6783 = self.f_O_920([184.0, 184.0, 204.0], 0.3);
        r_6784 = self.f_clamp_2_2((g_6778.get(1) * 2.0), 0.0, 1.0);
        s_6787 = (self.g_ST_6292.r().swy_.get() * 0.5);
        big_6789 = ((g_6778.get(1) > 0.75) || (g_6778.get(8) > 0.6));
        y_6780 = 3;;
        'l1: while (y_6780 < 41) {
            xx_6788 = (x_6779 + i64f(m::round(((s_6787 * m::sin((((y_6780 as f64) / 41.0) * 3.141592653589793))) * (if (g_6778.get(10) > 0.4) { 1.0 } else { 0.4 })))));;
            self.f_R_913_1(xx_6788, y_6780, 1, 5, &c1_6782, f64::NAN);
            self.f_R_913_1((xx_6788 - 1), (y_6780 + 2), 3, 2, &c1_6782, f64::NAN);
            self.f_R_913_1((xx_6788 - 1), (y_6780 + 2), 1, 1, &c2_6783, f64::NAN);
            if ((r_6784 > 0.05) && !self.g_MK_6294.get()) {
                q_6786 = ((((y_6780 as f64) * 0.25) - (self.g_TT_6289.get() * 5.0)) % 3.0);;
                if (q_6786 < 0.0) {
                    q_6786 = (q_6786 + 3.0);;
                }
                if (q_6786 < (1.0 + r_6784)) {
                    self.f_R_913_1(xx_6788, y_6780, 1, 5, &wa_6781, r_6784);
                    if big_6789 {
                        self.f_R_913_1((xx_6788 + (i32i(y_6780) & i32i(1))), (y_6780 + 1), 1, 3, &wa_6781, r_6784);
                    }
                }
            }
            y_6780 = (y_6780 + 5);;
        }
        if !self.g_MK_6294.get() {
            self.f_hl_618_1((x_6779 - 4), 41, 9, &self.f_O_920([132.0, 144.0, 172.0], 0.1), f64::NAN);
            if (r_6784 > 0.1) {
                q_3_9656 = ((self.g_TT_6289.get() * 2.2) % 1.0);;
                self.f_R_913_0((((x_6779 - 1) as f64) - (q_3_9656 * 4.0)), (40.0 - (m::sin((q_3_9656 * 3.141592653589793)) * 2.5)), 1, 1, &wa_6781, f64::NAN);
                self.f_R_913_0((((x_6779 + 1) as f64) + (q_3_9656 * 4.0)), (40.0 - (m::sin((q_3_9656 * 3.141592653589793)) * 3.0)), 1, 1, &wa_6781, f64::NAN);
                self.f_hl_618_1((x_6779 - 2), 41, 5, &wa_6781, f64::NAN);
            }
        }
    }

    fn f_air_947(&self, G_6802: &R<S10>) {
        let mut P_6803: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut g_6804: Ta<f64> = <Ta<f64>>::u();
        let mut i_6805: i64 = 0;
        let mut p_6806: R<S19> = <R<S19>>::u();
        let mut wa_6807: Arr<f64> = <Arr<f64>>::u();
        let mut ws_6808: Arr<f64> = <Arr<f64>>::u();
        let mut len_6809: i64 = 0;
        let mut sl_6810: f64 = f64::NAN;
        P_6803 = self.g_ST_6292.r().pr_.get();
        g_6804 = G_6802.g_.get();
        wa_6807 = self.f_mix_4(&G_6802.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.62);
        ws_6808 = self.f_O_920([255.0, 255.0, 255.0], 0.0);
        len_6809 = (if (g_6804.get(1) > 0.75) { 6 } else { 3 });
        sl_6810 = ((-g_6804.get(10)) * 0.22);
        i_6805 = 0;;
        'l1: while (i_6805 < 96) {
            'c1: {
                p_6806 = P_6803.get(i_6805);;
                if (!tr(p_6806.k_.get()) || ((((p_6806.k_.get() > 1.0) && (p_6806.y_.get() > 32.0)) && (p_6806.x_.get() > 13.0)) && (p_6806.x_.get() < 51.0))) {
                    break 'c1;
                }
                if (p_6806.k_.get() == 1.0) {
                    self.f_R_913_0(p_6806.x_.get(), p_6806.y_.get(), 1, (len_6809 + (i32i(i_6805) & i32i(1))), &wa_6807, 0.75);
                    if (sl_6810 < (-0.12)) {
                        self.f_R_913_0((p_6806.x_.get() + 1.0), (p_6806.y_.get() - 2.0), 1, 2, &wa_6807, 0.75);
                    }
                } else {
                    if (p_6806.k_.get() == 2.0) {
                        self.f_R_913_0(p_6806.x_.get(), p_6806.y_.get(), (if (p_6806.z_.get() > 0.5) { 2 } else { 1 }), (if (p_6806.z_.get() > 0.5) { 2 } else { 1 }), &ws_6808, f64::NAN);
                    } else {
                        if (p_6806.k_.get() == 4.0) {
                            self.f_R_913_0(p_6806.x_.get(), p_6806.y_.get(), 1, 2, &ws_6808, 0.85);
                        } else {
                            self.f_R_913_0(p_6806.x_.get(), p_6806.y_.get(), (if (p_6806.z_.get() > 0.4) { 2 } else { 1 }), (if (p_6806.z_.get() > 0.4) { 2 } else { 1 }), &ws_6808, f64::NAN);
                        }
                    }
                }
            }
            i_6805 = i_6805 + 1;
        }
    }

    fn f_eaves_953(&self, G_6859: &R<S10>) {
        let mut g_6860: Ta<f64> = <Ta<f64>>::u();
        let mut r_6861: f64 = f64::NAN;
        let mut i_6862: i64 = 0;
        let mut x_6863: f64 = f64::NAN;
        let mut y_6864: i64 = 0;
        let mut q_6865: f64 = f64::NAN;
        let mut wa_6866: Arr<f64> = <Arr<f64>>::u();
        let mut big_6867: f64 = f64::NAN;
        let mut sl_6869: f64 = f64::NAN;
        let mut y_2_9682: f64 = f64::NAN;
        let mut q_3_9685: f64 = f64::NAN;
        g_6860 = G_6859.g_.get();
        r_6861 = self.f_clamp_2_0(((g_6860.get(1) * 1.5) + (g_6860.get(5) * 0.3)), 0, 1);
        wa_6866 = self.f_mix_4(&G_6859.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.66);
        big_6867 = self.f_clamp_2_0(((g_6860.get(1) - 0.55) * 3.0), 0, 1);
        sl_6869 = (-g_6860.get(10));
        if (r_6861 < 0.04) {
            return;
        }
        i_6862 = 0;;
        'l1: while (i_6862 < 17) {
            'c1: {
                x_6863 = ((4.0 + ((i_6862 as f64) * 7.4)) + (self.f_hsh_901_0(((i_6862 as f64) * 2.1)) * 4.0));;
                if (self.f_hsh_901_0(((i_6862 as f64) * 5.5)) > (r_6861 + 0.1)) {
                    break 'c1;
                }
                if ((big_6867 > 0.1) && (self.f_hsh_901_0(((i_6862 as f64) * 8.8)) < (big_6867 * 0.75))) {
                    y_6864 = 3;;
                    'l2: while (y_6864 < 42) {
                        q_6865 = (((((y_6864 as f64) * 0.16) - (self.g_TT_6289.get() * 2.4)) + (self.f_hsh_901_1(i_6862) * 9.0)) % 2.2);;
                        if (q_6865 < 0.0) {
                            q_6865 = (q_6865 + 2.2);;
                        }
                        if (q_6865 < 1.15) {
                            self.f_R_913_2((x_6863 + ((sl_6869 * (y_6864 as f64)) * 0.06)), y_6864, 1, 1, &wa_6866, 0.8);
                        }
                        y_6864 = y_6864 + 1;
                    }
                    self.f_R_913_2(((x_6863 - 2.0) + ((i32f((((self.g_TT_6289.get() * 5.0) + (i_6862 as f64)) % 2.0)) | i32i(0)) as f64)), 40, 2, 1, &wa_6866, f64::NAN);
                    self.f_R_913_2(((x_6863 + 2.0) - ((i32f((((self.g_TT_6289.get() * 4.0) + (i_6862 as f64)) % 2.0)) | i32i(0)) as f64)), 39, 1, 1, &wa_6866, f64::NAN);
                } else {
                    q_3_9685 = ((((self.g_TT_6289.get() * 0.9) * (0.7 + r_6861)) + (self.f_hsh_901_0(((i_6862 as f64) * 3.7)) * 5.0)) % 1.0);;
                    y_2_9682 = (3.0 + ((q_3_9685 * q_3_9685) * 39.0));;
                    self.f_R_913_0(x_6863, y_2_9682, 1, 2, &wa_6866, f64::NAN);
                }
            }
            i_6862 = i_6862 + 1;
        }
    }

    fn f_icicles_954(&self, G_6870: &R<S10>) {
        let mut a_6871: f64 = f64::NAN;
        let mut i_6872: i64 = 0;
        let mut n_6873: i64 = 0;
        let mut c_6874: Arr<f64> = <Arr<f64>>::u();
        a_6871 = self.f_clamp_2_0((((G_6870.g_.r().get(13) * 1.3) + (G_6870.g_.r().get(5) * 0.2)) - 0.1), 0, 1);
        if (a_6871 < 0.05) {
            return;
        }
        c_6874 = self.f_O_920([220.0, 236.0, 248.0], 0.1);;
        i_6872 = 0;;
        'l1: while (i_6872 < 4) {
            'c1: {
                n_6873 = i64f(m::round((a_6871 * self.g_ICL_6352.at(i_6872)[1])));;
                if (n_6873 < 1) {
                    break 'c1;
                }
                self.f_R_913_2(self.g_ICL_6352.at(i_6872)[0], 3, 1, n_6873, &c_6874, f64::NAN);
                if (n_6873 > 2) {
                    self.f_R_913_2((self.g_ICL_6352.at(i_6872)[0] + 1.0), 3, 1, (n_6873 - 2), &c_6874, f64::NAN);
                }
            }
            i_6872 = i_6872 + 1;
        }
    }

    fn f_veranda_955(&self, G_6875: &R<S10>) {
        let mut g_6876: Ta<f64> = <Ta<f64>>::u();
        let mut X0_6877: f64 = f64::NAN;
        let mut w_6878: f64 = f64::NAN;
        let mut i_6879: i64 = 0;
        let mut x_6880: f64 = f64::NAN;
        let mut q_6882: f64 = f64::NAN;
        let mut k_6883: i64 = 0;
        let mut wa_6884: Arr<f64> = <Arr<f64>>::u();
        let mut ws_6885: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6886: f64 = f64::NAN;
        let mut sl_6887: f64 = f64::NAN;
        let mut i_2_9687: i64 = 0;
        let mut i_3_9688: i64 = 0;
        let mut i_4_9689: i64 = 0;
        let mut x_3_9691: f64 = f64::NAN;
        let mut x_4_9692: f64 = f64::NAN;
        let mut q_3_9694: f64 = f64::NAN;
        g_6876 = G_6875.g_.get();
        X0_6877 = self.g_clip_6.x0_.get();
        w_6878 = (self.g_clip_6.x1_.get() - X0_6877);
        wa_6884 = self.f_mix_4(&G_6875.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        ws_6885 = self.f_A_921_0([255.0, 255.0, 255.0], 0.1);
        sn_6886 = self.f_clamp_2_0(((g_6876.get(4) * 1.4) - 0.3), 0, 1);
        sl_6887 = g_6876.get(5);
        self.f_rect_617(X0_6877, 42.0, w_6878, 5.0, &self.f_A_921_0([224.0, 180.0, 156.0], f64::NAN), f64::NAN);
        self.f_hl_618_0(X0_6877, 42, w_6878, &self.f_A_921_0([248.0, 216.0, 188.0], f64::NAN), f64::NAN);
        self.f_hl_618_0(X0_6877, 44, w_6878, &self.f_A_921_0([212.0, 166.0, 142.0], f64::NAN), f64::NAN);
        self.f_hl_618_0(X0_6877, 46, w_6878, &self.f_A_921_0([184.0, 136.0, 120.0], f64::NAN), f64::NAN);
        i_6879 = (-7);;
        'l1: while (i_6879 < 8) {
            self.f_L_914_3((64 + (i_6879 * 13)), 43, (64.0 + ((i_6879 as f64) * 14.6)), 45, &self.f_A_921_0([204.0, 156.0, 136.0], f64::NAN), 1);
            i_6879 = i_6879 + 1;
        }
        if (g_6876.get(1) > 0.05) {
            x_6880 = X0_6877;;
            'l2: while (x_6880 < self.g_clip_6.x1_.get()) {
                if (m::sin(((x_6880 * 0.5) + (m::sin((x_6880 * 0.17)) * 2.0))) > 0.3) {
                    self.f_px_616_0(x_6880, 43, &wa_6884, (g_6876.get(1) * 0.6));
                }
                if (tr((x_6880 % 3.0)) && (m::sin(((x_6880 * 0.31) + 1.0)) > 0.0)) {
                    self.f_px_616_0(x_6880, 42, &wa_6884, (g_6876.get(1) * 0.8));
                }
                x_6880 = x_6880 + 1.0;
            }
        }
        if (g_6876.get(1) > 0.3) {
            i_2_9687 = 0;;
            'l3: while (i_2_9687 < 9) {
                q_6882 = (((self.g_TT_6289.get() * 2.0) + self.f_hsh_901_1((i_2_9687 * 3))) % 1.0);;
                k_6883 = i64f(m::floor(((self.g_TT_6289.get() * 2.0) + self.f_hsh_901_1((i_2_9687 * 3)))));;
                x_3_9691 = (12.0 + (self.f_hsh_901_0((((i_2_9687 as f64) * 5.1) + (k_6883 as f64))) * 104.0));;
                self.f_R_913_0((x_3_9691 - (q_6882 * 2.0)), (41.0 - (m::sin((q_6882 * 3.141592653589793)) * 2.0)), 1, 1, &wa_6884, g_6876.get(1));
                self.f_R_913_0((x_3_9691 + (q_6882 * 2.0)), (41.0 - (m::sin((q_6882 * 3.141592653589793)) * 2.0)), 1, 1, &wa_6884, g_6876.get(1));
                i_2_9687 = i_2_9687 + 1;
            }
        }
        if ((sn_6886 > 0.02) || (sl_6887 > 0.1)) {
            x_4_9692 = X0_6877;;
            'l4: while (x_4_9692 < self.g_clip_6.x1_.get()) {
                q_3_9694 = self.f_vn_904((x_4_9692 / 7.0), 3.0, 71, f64::NAN);;
                if ((q_3_9694 < (sn_6886 * 1.4)) || (q_3_9694 < (sl_6887 * 0.6))) {
                    self.f_px_616_0(x_4_9692, 42, &ws_6885, f64::NAN);
                    if (q_3_9694 < ((sn_6886 * 1.4) - 0.5)) {
                        self.f_px_616_0(x_4_9692, 41, &ws_6885, f64::NAN);
                        self.f_px_616_0(x_4_9692, 43, &ws_6885, f64::NAN);
                    }
                }
                x_4_9692 = x_4_9692 + 1.0;
            }
        }
        if (self.g_ST_6292.r().hl_.get() > 0.02) {
            i_3_9688 = 0;;
            'l5: while (i_3_9688 < 26) {
                if (self.f_hsh_901_0(((i_3_9688 as f64) * 2.7)) < self.g_ST_6292.r().hl_.get()) {
                    self.f_R_913_0((10.0 + (self.f_hsh_901_0(((i_3_9688 as f64) * 9.3)) * 108.0)), (43.0 + (self.f_hsh_901_0(((i_3_9688 as f64) * 4.3)) * 3.0)), (if ((i_3_9688 % 3) != 0) { 1 } else { 2 }), 1, &ws_6885, f64::NAN);
                }
                i_3_9688 = i_3_9688 + 1;
            }
        }
        if (sl_6887 > 0.3) {
            i_4_9689 = 0;;
            'l6: while (i_4_9689 < 8) {
                self.f_R_913_2((((12 + (i_4_9689 * 13)) as f64) + (self.f_hsh_901_1(i_4_9689) * 7.0)), 43, 4, 1, &ws_6885, sl_6887);
                i_4_9689 = i_4_9689 + 1;
            }
        }
    }

    fn f_garden_959(&self, G_6914: &R<S10>) {
        let mut g_6915: Ta<f64> = <Ta<f64>>::u();
        g_6915 = G_6914.g_.get();
        self.f_sky_922(&G_6914);
        self.f_heavens_924(&G_6914);
        self.f_birds_952(&G_6914);
        self.f_hills_928(&G_6914);
        self.f_ground_929(&G_6914);
        if (g_6915.get(6) > 0.03) {
            self.f_mistLow_960(&G_6914);
        }
        self.f_moss_933(&G_6914);
        self.f_lantern_935(&G_6914);
        self.f_rocks_934(&G_6914);
        self.f_trunk_941(&G_6914);
        self.f_crownLeaves_942(&G_6914);
        self.f_load_944(&G_6914);
        self.f_fountain_940(&G_6914);
        self.f_heron_951(&G_6914);
        self.f_leafAir_948(&G_6914);
        self.f_cloudShade_932(&G_6914);
        self.f_chain_945(&G_6914);
        self.f_air_947(&G_6914);
        self.f_eaves_953(&G_6914);
        self.f_icicles_954(&G_6914);
        self.f_veranda_955(&G_6914);
    }

    fn f_shutters_958(&self, G_6902: &R<S10>) {
        let mut a_6903: f64 = f64::NAN;
        let mut w_6904: i64 = 0;
        let mut j_6905: i64 = 0;
        let mut x0_6906: i64 = 0;
        let mut x1_6907: i64 = 0;
        let mut i_6908: i64 = 0;
        let mut x_6909: i64 = 0;
        let mut c_6910: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6911: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6912: Arr<f64> = <Arr<f64>>::u();
        let mut cr_6913: Arr<f64> = <Arr<f64>>::u();
        a_6903 = G_6902.sh_.get();
        c_6910 = self.f_A_921_0([172.0, 164.0, 176.0], 0.5);
        c1_6911 = self.f_A_921_0([200.0, 188.0, 196.0], 0.5);
        c2_6912 = self.f_A_921_0([136.0, 124.0, 144.0], 0.5);
        cr_6913 = self.f_mix_4(&G_6902.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.3 + (0.6 * G_6902.fl_.get())));
        if (a_6903 < 0.02) {
            return;
        }
        w_6904 = 0;;
        'l1: while (w_6904 < 2) {
            j_6905 = i64f(m::round(((m::sin(((self.g_TT_6289.get() * 9.0) + ((w_6904 * 2) as f64))) * G_6902.gu_.get()) * 0.8)));;
            x1_6907 = (if (w_6904 != 0) { 128 } else { (i64f(m::round((a_6903 * G_6902.shl_.get()))) + j_6905) });;
            x0_6906 = (if (w_6904 != 0) { ((128 - i64f(m::round((a_6903 * (128.0 - G_6902.shr_.get()))))) + j_6905) } else { (x1_6907 - 60) });;
            x_6909 = x0_6906;;
            'l2: while (x_6909 < x1_6907) {
                i_6908 = (if (w_6904 != 0) { (x_6909 - x0_6906) } else { ((x1_6907 - 1) - x_6909) });;
                self.f_vl_619_2(x_6909, 3, 43, &(if (i_6908 < 2) { c1_6911.clone() } else { (if ((i_6908 % 9) == 8) { (if (G_6902.g_.r().get(8) > 0.5) { cr_6913.clone() } else { c2_6912.clone() }) } else { (if ((i_6908 % 9) == 0) { c1_6911.clone() } else { c_6910.clone() }) }) }), f64::NAN);
                if ((i_6908 % 9) == 8) {
                    self.f_vl_619_2(x_6909, 3, 43, &(if (G_6902.fl_.get() > 0.05) { cr_6913.clone() } else { c2_6912.clone() }), 0.8);
                }
                x_6909 = x_6909 + 1;
            }
            self.f_rect_617(((x0_6906 + (if (w_6904 != 0) { 2 } else { 0 })) as f64), 12.0, (((x1_6907 - x0_6906) - 2) as f64), 2.0, &c2_6912, f64::NAN);
            self.f_rect_617(((x0_6906 + (if (w_6904 != 0) { 2 } else { 0 })) as f64), 34.0, (((x1_6907 - x0_6906) - 2) as f64), 2.0, &c2_6912, f64::NAN);
            w_6904 = w_6904 + 1;
        }
    }

    fn f_shadowMap_961(&self, G_6920: &R<S10>) {
        let _ = self.g_SM_6296.fill(0.0, f64::NAN, f64::NAN);
        self.g_MK_6294.set(true);;
        self.g_MW_6295.set(235);;
        self.f_trunk_941(&G_6920);
        self.f_lantern_935(&G_6920);
        self.f_rocks_934(&G_6920);
        self.f_fountain_940(&G_6920);
        self.f_chain_945(&G_6920);
        self.f_crownLeaves_942(&G_6920);
        self.f_heron_951(&G_6920);
        self.f_load_944(&G_6920);
        self.g_MW_6295.set(200);;
        self.f_birds_952(&G_6920);
        self.f_leafAir_948(&G_6920);
        self.g_MW_6295.set(150);;
        self.f_air_947(&G_6920);
        if (G_6920.g_.r().get(1) > 0.05) {
            self.f_eaves_953(&G_6920);
        }
        self.g_MW_6295.set(200);;
        self.f_icicles_954(&G_6920);
        self.g_MK_6294.set(false);;
    }

    fn f_paperCol_963(&self, G_6929: &R<S10>, x_6930: i64, n_6931: f64, m_6932: f64, two_6933: bool) {
        let l_g_SM_6296 = self.g_SM_6296.sl();
        let mut d_6934: f64 = f64::NAN;
        let mut f_6935: Ta<u8> = <Ta<u8>>::u();
        let mut y_6936: i64 = 0;
        let mut i_6937: i64 = 0;
        let mut k_6938: i64 = 0;
        let mut c_6939: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6940: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6941: Arr<f64> = <Arr<f64>>::u();
        let mut a_6942: f64 = f64::NAN;
        let mut q_6943: Arr<f64> = <Arr<f64>>::u();
        let mut r_6944: f64 = f64::NAN;
        let mut g_6945: f64 = f64::NAN;
        let mut b_6946: f64 = f64::NAN;
        let mut fr_6947: bool = false;
        let mut ku_6948: bool = false;
        let mut sA_6949: f64 = f64::NAN;
        let mut bx_6950: i64 = 0;
        let mut fl_6951: f64 = f64::NAN;
        let mut dx_6953: i64 = 0;
        let mut dl_6954: i64 = 0;
        let mut l1_6955: Ta<f32> = <Ta<f32>>::u();
        let mut l2_6956: f64 = f64::NAN;
        let mut pc_6957: f64 = f64::NAN;
        let mut v_6958: f64 = f64::NAN;
        let mut lan_6959: f64 = f64::NAN;
        let mut e_6960: f64 = f64::NAN;
        let mut y_2_9706: i64 = 0;
        let mut q_3_9708: f64 = f64::NAN;
        let mut q_4_9709: Arr<f64> = <Arr<f64>>::u();
        let mut e_3_9715: f64 = f64::NAN;
        let mut v_3_9717: f64 = f64::NAN;
        let mut v_4_9718: f64 = f64::NAN;
        d_6934 = (if (n_6931 >= 0.0) { n_6931 } else { m_6932 });
        f_6935 = self.g_fb_5.clone();
        i_6937 = (((3 * 128) + x_6930) * 3);
        k_6938 = ((3 * 128) + x_6930);
        c_6939 = G_6929.ppc_.get();
        wd_6940 = G_6929.wdc_.get();
        sh_6941 = G_6929.shc_.get();
        fr_6947 = ((d_6934 < 2.0) || ((n_6931 >= 0.0) && (n_6931 >= ((46 - 2) as f64))));
        ku_6948 = (!fr_6947 && (((d_6934 - 1.0) % 11.0) == 0.0));
        sA_6949 = G_6929.sA_.get();
        bx_6950 = (i32f((d_6934 / 11.0)) | i32i(0));
        fl_6951 = G_6929.flut_.get();
        dx_6953 = (x_6930 - 62);
        dl_6954 = (x_6930 - 57);
        l1_6955 = G_6929.pl_.get();
        l2_6956 = G_6929.ps_.get();
        pc_6957 = (if G_6929.pcs_.get().some() { G_6929.pcs_.r().get(x_6930) } else { 1.0 });
        lan_6959 = ((self.g_ST_6292.r().lan_.get() * (1.0 - G_6929.g_.r().get(8))) * 0.9);
        if fr_6947 {
            y_6936 = 3;;
            'l1: while (y_6936 < 47) {
                q_6943 = (if (d_6934 == 0.0) { G_6929.wd1_.get() } else { wd_6940.clone() });;
                f_6935.set(i_6937, q_6943.get(0));;
                f_6935.set((i_6937 + 1), q_6943.get(1));;
                f_6935.set((i_6937 + 2), q_6943.get(2));;
                i_6937 = (i_6937 + (128 * 3));;
                y_6936 = y_6936 + 1;
            }
            return;
        }
        y_2_9706 = 3;;
        'l2: while (y_2_9706 < 39) {
            'c2: {
                if (y_2_9706 == 3) {
                    f_6935.set(i_6937, wd_6940.get(0));;
                    f_6935.set((i_6937 + 1), wd_6940.get(1));;
                    f_6935.set((i_6937 + 2), wd_6940.get(2));;
                    break 'c2;
                }
                a_6942 = (((((((l_g_SM_6296.geti(k_6938) * 2) + l_g_SM_6296.geti((k_6938 - 1))) + l_g_SM_6296.geti((k_6938 + 1))) + l_g_SM_6296.geti((k_6938 - 128))) + l_g_SM_6296.geti((k_6938 + 128))) as f64) / 1530.0);;
                q_3_9708 = (l1_6955.get(y_2_9706) * pc_6957);;
                if (fl_6951 > 0.02) {
                    q_3_9708 = (q_3_9708 * (1.0 + (fl_6951 * m::sin(((((self.g_TT_6289.get() * 8.0) - ((bx_6950 as f64) * 1.3)) + (((i32f(((y_2_9706 as f64) / 12.0)) | i32i(0)) as f64) * 1.9)) + ((x_6930 as f64) * 0.1))))));;
                }
                r_6944 = (c_6939.get(0) * q_3_9708);;
                g_6945 = (c_6939.get(1) * q_3_9708);;
                b_6946 = (c_6939.get(2) * (0.3 + (0.7 * q_3_9708)));;
                if (G_6929.gls_.get() > 0.02) {
                    e_6960 = (((dx_6953 * dx_6953) as f64) + ((((y_2_9706 as f64) - G_6929.gly_.get()) * ((y_2_9706 as f64) - G_6929.gly_.get())) * 1.6));;
                    v_6958 = (G_6929.gls_.get() * (if (e_6960 < 700.0) { ((1.0 - (e_6960 / 700.0)) * 0.24) } else { 0.0 }));;
                    if (e_6960 < 60.0) {
                        v_6958 = (v_6958 + ((G_6929.gls_.get() * self.f_clamp_2_0(((60.0 - e_6960) / 34.0), 0, 1)) * 0.5));;
                    }
                    r_6944 = (r_6944 + (v_6958 * G_6929.glc_.get()[0]));;
                    g_6945 = (g_6945 + (v_6958 * G_6929.glc_.get()[1]));;
                    b_6946 = (b_6946 + (v_6958 * G_6929.glc_.get()[2]));;
                }
                if (lan_6959 > 0.05) {
                    e_3_9715 = (((dl_6954 * dl_6954) as f64) + ((((y_2_9706 - 26) * (y_2_9706 - 26)) as f64) * 1.5));;
                    if (e_3_9715 < 520.0) {
                        v_3_9717 = (1.0 - (e_3_9715 / 520.0));;
                        v_3_9717 = (v_3_9717 * ((v_3_9717 * lan_6959) * 0.55));;
                        r_6944 = (r_6944 + (v_3_9717 * 255.0));;
                        g_6945 = (g_6945 + (v_3_9717 * 170.0));;
                        b_6946 = (b_6946 + (v_3_9717 * 70.0));;
                    }
                }
                a_6942 = (a_6942 * sA_6949);;
                r_6944 = (r_6944 + ((sh_6941.get(0) - r_6944) * a_6942));;
                g_6945 = (g_6945 + ((sh_6941.get(1) - g_6945) * a_6942));;
                b_6946 = (b_6946 + ((sh_6941.get(2) - b_6946) * a_6942));;
                if two_6933 {
                    r_6944 = (r_6944 * 0.9);;
                    g_6945 = (g_6945 * 0.9);;
                    b_6946 = (b_6946 * 0.92);;
                }
                if ((((ku_6948 || (y_2_9706 == 14)) || (y_2_9706 == 15)) || (y_2_9706 == 27)) || (y_2_9706 == 28)) {
                    v_4_9718 = (if ku_6948 { 0.42 } else { 0.2 });;
                    r_6944 = (r_6944 + ((wd_6940.get(0) - r_6944) * v_4_9718));;
                    g_6945 = (g_6945 + ((wd_6940.get(1) - g_6945) * v_4_9718));;
                    b_6946 = (b_6946 + ((wd_6940.get(2) - b_6946) * v_4_9718));;
                }
                f_6935.set(i_6937, (if (r_6944 > 255.0) { 255.0 } else { r_6944 }));;
                f_6935.set((i_6937 + 1), (if (g_6945 > 255.0) { 255.0 } else { g_6945 }));;
                f_6935.set((i_6937 + 2), (if (b_6946 > 255.0) { 255.0 } else { b_6946 }));;
            }
            y_2_9706 = y_2_9706 + 1; i_6937 = (i_6937 + (128 * 3));; k_6938 = (k_6938 + 128);;
        }
        'l3: while (y_2_9706 < 47) {
            q_4_9709 = (if (y_2_9706 == 39) { G_6929.wd1_.get() } else { (if (y_2_9706 == 46) { G_6929.wd2_.get() } else { (if (y_2_9706 == (39 + 1)) { wd_6940.clone() } else { G_6929.wd3_.get() }) }) });;
            f_6935.set(i_6937, q_4_9709.get(0));;
            f_6935.set((i_6937 + 1), q_4_9709.get(1));;
            f_6935.set((i_6937 + 2), q_4_9709.get(2));;
            y_2_9706 = y_2_9706 + 1; i_6937 = (i_6937 + (128 * 3));;
        }
    }

    fn f_leafs_962(&self, G_6921: &R<S10>, side_6922: i64) {
        let mut e_6923: f64 = f64::NAN;
        let mut i0_6924: f64 = f64::NAN;
        let mut e2_6925: f64 = f64::NAN;
        let mut x_6926: i64 = 0;
        let mut u_6927: i64 = 0;
        let mut two_6928: bool = false;
        e_6923 = (if (side_6922 != 0) { (128.0 - G_6921.xr_.get()) } else { G_6921.xl_.get() });
        i0_6924 = (e_6923 - 46.0);
        e2_6925 = m::min(e_6923, m::max(12.0, ((e_6923 - 46.0) + 3.0)));
        if (e_6923 < 1.0) {
            return;
        }
        u_6927 = 0;;
        'l1: while ((u_6927 as f64) < e_6923) {
            x_6926 = (if (side_6922 != 0) { (127 - u_6927) } else { u_6927 });;
            two_6928 = (((u_6927 as f64) >= i0_6924) && ((u_6927 as f64) < e2_6925));;
            self.f_paperCol_963(&G_6921, x_6926, (if ((u_6927 as f64) >= i0_6924) { ((e_6923 - 1.0) - (u_6927 as f64)) } else { -1.0 }), (if ((u_6927 as f64) < e2_6925) { ((e2_6925 - 1.0) - (u_6927 as f64)) } else { -1.0 }), two_6928);
            u_6927 = u_6927 + 1;
        }
    }

    fn f_clots_964(&self, G_6961: &R<S10>) {
        let mut s_6962: f64 = f64::NAN;
        let mut n_6963: f64 = f64::NAN;
        let mut i_6964: i64 = 0;
        let mut q_6965: f64 = f64::NAN;
        let mut x_6966: i64 = 0;
        let mut y_6967: f64 = f64::NAN;
        let mut c_6968: Arr<f64> = <Arr<f64>>::u();
        let mut k_6969: i64 = 0;
        let mut c_3_9720: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_9725: i64 = 0;
        let mut y_3_9727: i64 = 0;
        s_6962 = (G_6961.g_.r().get(5) * (1.0 - G_6961.g_.r().get(4)));
        n_6963 = self.f_clamp_2_0(((G_6961.g_.r().get(4) * 1.4) - 0.4), 0, 1);
        if (s_6962 > 0.1) {
            c_6968 = self.f_mix_4(&G_6961.ppc_.get(), &G_6961.shc_.get(), 0.42);;
            i_6964 = 0;;
            'l1: while (i_6964 < 16) {
                'c1: {
                    q_6965 = ((self.g_TT_6289.get() / (9.0 + (self.f_hsh_901_1(i_6964) * 6.0))) + self.f_hsh_901_0(((i_6964 as f64) * 3.1)));;
                    k_6969 = i64f(m::floor(q_6965));;
                    q_6965 = (q_6965 - (k_6969 as f64));;
                    if (self.f_hsh_901_1((i_6964 + k_6969)) > s_6962) {
                        break 'c1;
                    }
                    x_6966 = i64f(m::round((self.f_hsh_901_0((((i_6964 as f64) * 7.7) + ((k_6969 as f64) * 1.3))) * 126.0)));;
                    if (((x_6966 as f64) > (G_6961.xl_.get() - 5.0)) && ((x_6966 as f64) < (G_6961.xr_.get() + 3.0))) {
                        break 'c1;
                    }
                    y_6967 = (5.0 + (self.f_hsh_901_0((((i_6964 as f64) * 2.2) + (k_6969 as f64))) * 14.0));;
                    y_6967 = (y_6967 + (self.f_smooth01_150(q_6965, 0.1, 0.95) * (36.0 - y_6967)));;
                    if ((q_6965 < 0.03) || (y_6967 > 35.0)) {
                        break 'c1;
                    }
                    self.f_rect_617((x_6966 as f64), y_6967, 2.0, 3.0, &c_6968, 0.75);
                    self.f_rect_617(((x_6966 + (i32i(i_6964) & i32i(1))) as f64), (y_6967 - 4.0), 1.0, 4.0, &c_6968, 0.35);
                }
                i_6964 = i_6964 + 1;
            }
        }
        if (n_6963 > 0.02) {
            c_3_9720 = self.f_mix_4(&G_6961.ppc_.get(), &G_6961.shc_.get(), 0.4);;
            x_3_9725 = 0;;
            'l2: while (x_3_9725 < 128) {
                'c2: {
                    if (((x_3_9725 as f64) > (G_6961.xl_.get() - 3.0)) && ((x_3_9725 as f64) < (G_6961.xr_.get() + 2.0))) {
                        break 'c2;
                    }
                    y_3_9727 = i64f(m::round((n_6963 * (1.5 + (2.6 * self.f_vn_904(((x_3_9725 as f64) / 11.0), 2.0, 77, f64::NAN))))));;
                    self.f_vl_619_2(x_3_9725, (39 - y_3_9727), y_3_9727, &c_3_9720, 0.8);
                }
                x_3_9725 = x_3_9725 + 1;
            }
        }
    }

    fn f_frame_969(&self, G_7009: &R<S10>) {
        self.f_rect_617(0.0, 0.0, 128.0, 3.0, &self.f_A_921_0([212.0, 156.0, 128.0], f64::NAN), f64::NAN);
        self.f_hl_618_1(0, 0, 128, &self.f_A_921_0([192.0, 136.0, 112.0], f64::NAN), f64::NAN);
        self.f_hl_618_1(0, 2, 128, &self.f_A_921_0([168.0, 116.0, 100.0], f64::NAN), f64::NAN);
    }

    fn f_hexOf_967(&self, c_6978: &Arr<f64>) -> Sym {
        return self.st.cat(Sym(37), self.st.slice(self.st.sym(&format!("{:x}", i64f(((((i32i(i32i(1) << (24 & 31)) + i32i(i32f(c_6978.get(0)) << (16 & 31))) + i32i(i32f(c_6978.get(1)) << (8 & 31))) as f64) + c_6978.get(2))))), 1.0, f64::NAN));
    }

    fn f_MC_966(&self, i_6976: i64, t_6977: f64) -> Sym {
        return self.f_hexOf_967(&self.f_mix_4(&self.g_MCC_6367.get((i_6976 as f64)), &self.g_GRY_6368.get((i_6976 as f64)), ((i64f(m::round((t_6977 * 16.0))) as f64) / 16.0)));
    }

    fn f_C_1_2(&self, h_315: Sym) -> [f64; 3] {
        let mut c_316: [f64; 3] = <[f64; 3]>::u();
        let mut v_317: f64 = f64::NAN;
        c_316 = self.g_hc_7.get((h_315.0 as f64));
        if !c_316.some() {
            v_317 = self.st.parse_int(self.st.slice(h_315, 1.0, f64::NAN), 16 as u32);
            c_316 = { let t0 = h_315; let t1 = [((i32i((i32f(v_317) >> (16 & 31))) & i32i(255)) as f64), ((i32i((i32f(v_317) >> (8 & 31))) & i32i(255)) as f64), ((i32f(v_317) & i32i(255)) as f64)]; self.g_hc_7.set((t0.0 as f64), t1); t1 };;
        }
        return c_316;
    }

    fn f_A_921_1(&self, h_6523: Sym, l_6524: f64) -> Arr<f64> {
        let mut z_6525: Sym = Sym(0);
        let mut m_6526: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut v_6527: Arr<f64> = <Arr<f64>>::u();
        let mut f_6528: f64 = f64::NAN;
        let mut r_6529: Arr<f64> = <Arr<f64>>::u();
        let mut l_2_9584: f64 = f64::NAN;
        let mut v_2_9585: [f64; 3] = <[f64; 3]>::u();
        l_2_9584 = (if l_6524.is_nan() { 0.3 } else { l_6524 });;
        z_6525 = self.st.cat(h_6523, self.st.num(l_2_9584));
        m_6526 = self.g_G0_6293.r().mA_.get();
        v_6527 = m_6526.get((z_6525.0 as f64));
        if v_6527.clone().some() {
            return v_6527.clone();
        }
        v_2_9585 = self.f_C_1_2(h_6523);;
        l_2_9584 = (l_2_9584 * self.g_G0_6293.r().warm_.get());;
        f_6528 = (self.g_G0_6293.r().fl_.get() * 0.16);
        r_6529 = self.g_G0_6293.r().lr_.get();
        return { let t0 = z_6525; let t1 = Arr::<f64>::of(vec![m::min(255.0, (v_2_9585[0] * (((r_6529.get(0) / 200.0) + l_2_9584) + f_6528))), m::min(255.0, (v_2_9585[1] * (((r_6529.get(1) / 200.0) + (l_2_9584 * 0.72)) + f_6528))), m::min(255.0, (v_2_9585[2] * (((r_6529.get(2) / 200.0) + (l_2_9584 * 0.36)) + f_6528)))]); m_6526.set((t0.0 as f64), t1.clone()); t1 };
    }

    fn f_floorLight_968(&self, G_6979: &R<S10>) {
        let mut f_6980: Ta<u8> = <Ta<u8>>::u();
        let mut g_6981: Ta<f64> = <Ta<f64>>::u();
        let mut x_6982: i64 = 0;
        let mut y_6983: i64 = 0;
        let mut i_6984: i64 = 0;
        let mut c_6985: Arr<f64> = <Arr<f64>>::u();
        let mut d_6986: i64 = 0;
        let mut sx_6987: f64 = f64::NAN;
        let mut a_6988: f64 = f64::NAN;
        let mut q_6989: f64 = f64::NAN;
        let mut m_6990: Ta<u8> = <Ta<u8>>::u();
        let mut T_6991: f64 = f64::NAN;
        let mut P_6992: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut b_6993: Arr<f64> = <Arr<f64>>::u();
        let mut sun_6994: f64 = f64::NAN;
        let mut dif_6995: f64 = f64::NAN;
        let mut my_6997: i64 = 0;
        let mut w_6998: f64 = f64::NAN;
        let mut sk_6999: f64 = f64::NAN;
        let mut sq_7000: i64 = 0;
        let mut xl_7001: f64 = f64::NAN;
        let mut xr_7002: f64 = f64::NAN;
        let mut r0_7003: f64 = f64::NAN;
        let mut g0_7004: f64 = f64::NAN;
        let mut b0_7005: f64 = f64::NAN;
        let mut o_7006: f64 = f64::NAN;
        let mut dap_7008: f64 = f64::NAN;
        let mut a_2_9745: f64 = f64::NAN;
        f_6980 = self.g_fb_5.clone();
        g_6981 = G_6979.g_.get();
        m_6990 = self.g_MS_6299.r().d[5].r().a_.get();
        T_6991 = ((G_6979.ni_.get() * 0.55) + (G_6979.du_.get() * 0.3));
        P_6992 = Arr::<Arr<f64>>::of(vec![self.f_A_921_1(self.f_MC_966(0, T_6991), 0.2), self.f_A_921_1(self.f_MC_966(1, T_6991), 0.2), self.f_A_921_0([124.0, 160.0, 140.0], 0.2), self.f_A_921_0([132.0, 164.0, 144.0], 0.2), self.f_A_921_1(self.f_MC_966(4, T_6991), 0.2), self.f_A_921_0([188.0, 140.0, 120.0], 0.2)]);
        b_6993 = G_6979.bm_.get();
        sun_6994 = G_6979.lf_.get();
        dif_6995 = G_6979.dif_.get();
        w_6998 = self.g_ST_6292.r().swy_.get();
        sk_6999 = (((37.0 * (1.0 - G_6979.du_.get())) * (1.0 - G_6979.ni_.get())) + (9.0 * m::sin((self.g_TT_6289.get() * 0.17))));
        y_6983 = 47;;
        'l1: while (y_6983 < 64) {
            d_6986 = (y_6983 - 47);;
            q_6989 = (((y_6983 - 21) as f64) / 26.0);;
            xl_7001 = (64.0 + ((G_6979.xl_.get() - 64.0) * q_6989));;
            xr_7002 = (64.0 + ((G_6979.xr_.get() - 64.0) * q_6989));;
            my_6997 = i64f(m::round((22.0 - ((d_6986 as f64) * 1.15))));;
            x_6982 = 0;; i_6984 = ((y_6983 * 128) * 3);;
            'l2: while (x_6982 < 128) {
                c_6985 = P_6992.get(self.g_MT_6365.r().geti(((d_6986 * 128) + x_6982)));;
                o_7006 = self.f_clamp_2_0(((m::min(((x_6982 as f64) - xl_7001), (xr_7002 - (x_6982 as f64))) / (2.0 + ((d_6986 as f64) * 0.25))) + 0.5), 0, 1);;
                sx_6987 = (64.0 + (((x_6982 - 64) as f64) / q_6989));;
                dap_7008 = 1.0;;
                if ((my_6997 >= 0) && (my_6997 < 25)) {
                    sq_7000 = i64f(m::round(((((sx_6987 - 53.0) + sk_6999) - (w_6998 * 0.8)) + (m::sin((((y_6983 as f64) * 0.9) + (self.g_ST_6292.r().swp_.get() * 1.4))) * 0.8))));;
                    if (((sq_7000 >= 0) && (sq_7000 < 78)) && (m_6990.geti(((my_6997 * 78) + sq_7000)) != 0)) {
                        dap_7008 = 0.12;;
                    }
                }
                a_6988 = ((o_7006 * dap_7008) + ((((1.0 - o_7006) * 0.3) * (0.45 + (0.55 * dap_7008))) * (if (m::abs((((sx_6987 + 200.0) % 11.0) - 5.0)) > 4.2) { 0.4 } else { 1.0 })));;
                if G_6979.pcs_.get().some() {
                    a_6988 = (a_6988 * G_6979.pcs_.r().get(self.f_clamp_2_1(i64f(m::round(sx_6987)), 0, 127)));;
                }
                a_2_9745 = ((a_6988 * sun_6994) + (o_7006 * dif_6995));;
                if (y_6983 == 47) {
                    a_2_9745 = (a_2_9745 * 0.5);;
                }
                r0_7003 = c_6985.get(0);;
                g0_7004 = c_6985.get(1);;
                b0_7005 = c_6985.get(2);;
                f_6980.set(i_6984, m::min(255.0, ((r0_7003 * (0.94 + (a_2_9745 * 0.16))) + ((a_2_9745 * b_6993.get(0)) * 0.2))));;
                f_6980.set((i_6984 + 1), m::min(255.0, ((g0_7004 * (0.94 + (a_2_9745 * 0.16))) + ((a_2_9745 * b_6993.get(1)) * 0.2))));;
                f_6980.set((i_6984 + 2), m::min(255.0, ((b0_7005 * (0.95 + (a_2_9745 * 0.12))) + ((a_2_9745 * b_6993.get(2)) * 0.14))));;
                x_6982 = x_6982 + 1; i_6984 = (i_6984 + 3);;
            }
            y_6983 = y_6983 + 1;
        }
    }

    fn f_shade_970(&self, x_7010: i64, y_7011: i64, w_7012: i64, h_7013: i64, a_7014: f64) {
        let mut i_7015: i64 = 0;
        let mut j_7016: i64 = 0;
        let mut f_7017: Ta<u8> = <Ta<u8>>::u();
        let mut k_7018: i64 = 0;
        f_7017 = self.g_fb_5.clone();
        j_7016 = y_7011;;
        'l1: while (j_7016 < (y_7011 + h_7013)) {
            i_7015 = x_7010;; k_7018 = (((j_7016 * 128) + x_7010) * 3);;
            'l2: while (i_7015 < (x_7010 + w_7012)) {
                { let t0 = k_7018; let t1 = f_7017.geti(t0); let t2 = ((t1 as f64) * (1.0 - a_7014)); f_7017.set(t0, t2);  };
                { let t3 = (k_7018 + 1); let t4 = f_7017.geti(t3); let t5 = ((t4 as f64) * (1.0 - a_7014)); f_7017.set(t3, t5);  };
                { let t6 = (k_7018 + 2); let t7 = f_7017.geti(t6); let t8 = ((t7 as f64) * (1.0 - (a_7014 * 0.8))); f_7017.set(t6, t8);  };
                i_7015 = i_7015 + 1; k_7018 = (k_7018 + 3);;
            }
            j_7016 = j_7016 + 1;
        }
    }

    fn f_table_971(&self, G_7019: &R<S10>) {
        let mut r_7020: Arr<f64> = <Arr<f64>>::u();
        let mut r1_7021: Arr<f64> = <Arr<f64>>::u();
        let mut r2_7022: Arr<f64> = <Arr<f64>>::u();
        let mut r3_7023: Arr<f64> = <Arr<f64>>::u();
        let mut q_7024: f64 = f64::NAN;
        let mut c_7025: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7026: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7027: Arr<f64> = <Arr<f64>>::u();
        r_7020 = self.f_A_921_0([228.0, 96.0, 76.0], f64::NAN);
        r1_7021 = self.f_A_921_0([248.0, 144.0, 120.0], f64::NAN);
        r2_7022 = self.f_A_921_0([168.0, 68.0, 80.0], f64::NAN);
        r3_7023 = self.f_A_921_0([192.0, 76.0, 76.0], f64::NAN);
        q_7024 = (((G_7019.g_.r().get(0) * 0.4) + (G_7019.fl_.get() * 0.5)) + (G_7019.g_.r().get(7) * 0.2));
        self.f_shade_970(52, 59, 32, 2, 0.18);
        self.f_rect_617(55.0, 53.0, 3.0, 7.0, &r2_7022, f64::NAN);
        self.f_rect_617(78.0, 53.0, 3.0, 7.0, &r2_7022, f64::NAN);
        self.f_rect_617(55.0, 53.0, 1.0, 7.0, &r3_7023, f64::NAN);
        self.f_rect_617(78.0, 53.0, 1.0, 7.0, &r3_7023, f64::NAN);
        self.f_rect_617(53.0, 50.0, 30.0, 2.0, &r_7020, f64::NAN);
        self.f_hl_618_1(54, 49, 28, &r1_7021, f64::NAN);
        self.f_hl_618_1(53, 52, 30, &r3_7023, f64::NAN);
        self.f_hl_618_1(58, 53, 20, &r2_7022, f64::NAN);
        self.f_rect_617(60.0, 49.0, 14.0, 2.0, &self.f_mix_4(&r1_7021, &G_7019.bm_.get(), 0.5), (0.3 + q_7024));
        c_7025 = self.f_A_921_0([140.0, 208.0, 192.0], f64::NAN);
        c1_7026 = self.f_A_921_0([196.0, 240.0, 220.0], f64::NAN);
        c2_7027 = self.f_A_921_0([92.0, 160.0, 156.0], f64::NAN);
        self.f_rect_617(55.0, 44.0, 8.0, 3.0, &c_7025, f64::NAN);
        self.f_rect_617(55.0, 44.0, 2.0, 3.0, &c1_7026, f64::NAN);
        self.f_hl_618_1(56, 47, 6, &c2_7027, f64::NAN);
        self.f_hl_618_1(57, 48, 4, &c2_7027, f64::NAN);
        self.f_hl_618_1(55, 44, 8, &c1_7026, f64::NAN);
        self.f_hl_618_1(56, 44, 6, &self.f_A_921_0([184.0, 192.0, 104.0], f64::NAN), f64::NAN);
    }

    fn f_steam_973(&self, G_7042: &R<S10>, x0_7043: i64, y0_7044: i64, h_7045: f64, a_7046: f64, ph_7047: f64) {
        let mut j_7048: i64 = 0;
        let mut x_7049: f64 = f64::NAN;
        let mut w_7050: f64 = f64::NAN;
        let mut q_7051: f64 = f64::NAN;
        let mut y_7052: i64 = 0;
        let mut v_7053: f64 = f64::NAN;
        let mut k_7054: i64 = 0;
        let mut f_7055: Ta<u8> = <Ta<u8>>::u();
        let mut i_7056: i64 = 0;
        let mut ln_7057: f64 = f64::NAN;
        let mut t_7058: f64 = f64::NAN;
        let mut u_7059: f64 = f64::NAN;
        let mut c_7060: Arr<f64> = <Arr<f64>>::u();
        let mut lo_7061: bool = false;
        f_7055 = self.g_fb_5.clone();
        ln_7057 = ((-(G_7042.g_.r().get(10))) * (0.18 + (G_7042.gu_.get() * 0.34)));
        t_7058 = ((self.g_TT_6289.get() * 1.5) + ph_7047);
        c_7060 = G_7042.shc_.get();
        j_7048 = 0;;
        'l1: while ((j_7048 as f64) < h_7045) {
            'c1: {
                y_7052 = (y0_7044 - j_7048);;
                if (y_7052 < 3) {
                    break 'l1;
                }
                u_7059 = ((j_7048 as f64) / h_7045);;
                w_7050 = (1.6 + (u_7059 * 4.4));;
                x_7049 = (((x0_7043 as f64) + (m::sin((((j_7048 as f64) * 0.33) - t_7058)) * (0.4 + (u_7059 * 2.4)))) + (ln_7057 * (j_7048 as f64)));;
                q_7051 = ((a_7046 * (1.0 - u_7059)) * (0.52 + (0.34 * m::sin(((((j_7048 as f64) * 0.55) - (t_7058 * 2.1)) + (ph_7047 * 3.0))))));;
                if (q_7051 < 0.03) {
                    break 'c1;
                }
                i_7056 = i64f(m::round((x_7049 - (w_7050 / 2.0))));;
                'l2: while ((i_7056 as f64) <= (x_7049 + (w_7050 / 2.0))) {
                    'c2: {
                        if ((i_7056 < 0) || (i_7056 >= 128)) {
                            break 'c2;
                        }
                        k_7054 = (((y_7052 * 128) + i_7056) * 3);;
                        v_7053 = ((((f_7055.geti(k_7054) as f64) * 0.3) + ((f_7055.geti((k_7054 + 1)) as f64) * 0.6)) + ((f_7055.geti((k_7054 + 2)) as f64) * 0.1));;
                        lo_7061 = (v_7053 > 205.0);;
                        { let t0 = k_7054; let t1 = f_7055.geti(t0); let t2 = ((t1 as f64) + ((((if lo_7061 { c_7060.get(0) } else { 250.0 }) - (f_7055.geti(k_7054) as f64)) * q_7051) * (if lo_7061 { 0.42 } else { 0.8 }))); f_7055.set(t0, t2);  };
                        { let t3 = (k_7054 + 1); let t4 = f_7055.geti(t3); let t5 = ((t4 as f64) + ((((if lo_7061 { c_7060.get(1) } else { 250.0 }) - (f_7055.geti((k_7054 + 1)) as f64)) * q_7051) * (if lo_7061 { 0.42 } else { 0.8 }))); f_7055.set(t3, t5);  };
                        { let t6 = (k_7054 + 2); let t7 = f_7055.geti(t6); let t8 = ((t7 as f64) + ((((if lo_7061 { c_7060.get(2) } else { 255.0 }) - (f_7055.geti((k_7054 + 2)) as f64)) * q_7051) * (if lo_7061 { 0.42 } else { 0.8 }))); f_7055.set(t6, t8);  };
                    }
                    i_7056 = i_7056 + 1;
                }
            }
            j_7048 = j_7048 + 1;
        }
    }

    fn f_hop_957(&self, p_6894: &R<S19>, ws_6895: &Arr<f64>, G_6896: &R<S10>) {
        let mut u_6897: f64 = f64::NAN;
        let mut n_6898: i64 = 0;
        let mut q_6899: f64 = f64::NAN;
        let mut y_6900: f64 = f64::NAN;
        let mut b_6901: f64 = f64::NAN;
        u_6897 = (p_6894.t_.get() / 0.5);
        n_6898 = i64f(m::floor(u_6897));
        q_6899 = (u_6897 - (n_6898 as f64));
        b_6901 = (if tr(p_6894.in__.get()) { m::min(56.0, (43.0 + (p_6894.t_.get() * 9.0))) } else { 44.0 });
        if ((p_6894.x_.get() < (G_6896.xl_.get() + 1.0)) || (p_6894.x_.get() > (G_6896.xr_.get() - 2.0))) {
            return;
        }
        y_6900 = (b_6901 - (if (n_6898 > 3) { 0.0 } else { (((4.0 * q_6899) * (1.0 - q_6899)) * vg(&([9.0, 5.0, 2.4, 1.0]), n_6898)) }));;
        if (p_6894.t_.get() < 0.14) {
            y_6900 = ((b_6901 - 12.0) + (p_6894.t_.get() * 85.0));;
        }
        self.f_R_913_0((p_6894.x_.get() + (p_6894.v_.get() * m::min(p_6894.t_.get(), 1.7))), (y_6900 - 1.0), 2, 2, &ws_6895, f64::NAN);
    }

    fn f_hops_956(&self, G_6888: &R<S10>) {
        let mut a_6889: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut h_6890: f64 = f64::NAN;
        let mut i_6891: i64 = 0;
        let mut p_6892: R<S19> = <R<S19>>::u();
        let mut ws_6893: Arr<f64> = <Arr<f64>>::u();
        a_6889 = self.g_ST_6292.r().hb_.get();
        h_6890 = G_6888.g_.r().get(2);
        ws_6893 = self.f_A_921_0([255.0, 255.0, 255.0], 0.1);
        i_6891 = 0;;
        'l1: while (i_6891 < 18) {
            'c1: {
                p_6892 = a_6889.get(i_6891);;
                {  let t0 = p_6892.t_.get(); let t1 = (t0 + self.g_DT_6290.get()); p_6892.t_.set(t1);  };
                if (tr(p_6892.on_.get()) && (p_6892.t_.get() > p_6892.d_.get())) {
                    p_6892.on_.set(0.0);;
                }
                if !tr(p_6892.on_.get()) {
                    if (p_6892.t_.get() > (p_6892.d_.get() + 0.2)) {
                        {  let t2 = (if self.g_FIRST_6291.get() { (self.f_hsh_901_1(i_6891) * p_6892.d_.get()) } else { 1e-9 }); p_6892.t_.set(t2); };
                        {  let t3 = p_6892.n_.get(); let n_ = t3 + 1.0; p_6892.n_.set(n_);  };
                        if (self.f_hsh_901_0((((i_6891 as f64) * 1.9) + (p_6892.n_.get() * 3.3))) < ((h_6890 * 1.3) - 0.2)) {
                            p_6892.on_.set(1.0);;
                            {  let t4 = (10.0 + (self.f_hsh_901_0((((i_6891 as f64) * 7.9) + (p_6892.n_.get() * 1.1))) * 108.0)); p_6892.x_.set(t4); };
                            {  let t5 = ((self.f_hsh_901_0(((i_6891 as f64) + (p_6892.n_.get() * 2.7))) - 0.5) * 16.0); p_6892.v_.set(t5); };
                            p_6892.in__.set(((if ((i_6891 % 4) == 0) { 1 } else { 0 }) as f64));;
                            {  let t6 = (if tr(p_6892.in__.get()) { 2.2 } else { (1.3 + (self.f_hsh_901_0(((i_6891 as f64) + p_6892.n_.get())) * 0.5)) }); p_6892.d_.set(t6); };
                        }
                    }
                }
                if !tr(p_6892.on_.get()) {
                    break 'c1;
                }
                self.f_hop_957(&p_6892, &ws_6893, &G_6888);
            }
            i_6891 = i_6891 + 1;
        }
    }

    fn f_andon_974(&self, G_7062: &R<S10>) {
        let mut w_7063: f64 = f64::NAN;
        let mut p_7064: Arr<f64> = <Arr<f64>>::u();
        let mut p2_7065: Arr<f64> = <Arr<f64>>::u();
        let mut d_7066: Arr<f64> = <Arr<f64>>::u();
        w_7063 = self.f_clamp_2_2((G_7062.warm_.get() * 1.4), 0.0, 1.0);
        p_7064 = self.f_mix_4(&self.f_A_921_0([255.0, 244.0, 224.0], 0.2), &Arr::of(vec![255.0, 228.0, 156.0]), w_7063);
        p2_7065 = self.f_mix_4(&self.f_A_921_0([228.0, 212.0, 196.0], 0.2), &Arr::of(vec![255.0, 200.0, 112.0]), w_7063);
        d_7066 = self.f_A_921_0([140.0, 92.0, 92.0], 0.5);
        self.f_shade_970(114, 61, 14, 2, 0.2);
        self.f_rect_617(116.0, 41.0, 10.0, 17.0, &p_7064, f64::NAN);
        self.f_rect_617(116.0, 41.0, 2.0, 17.0, &p2_7065, f64::NAN);
        self.f_rect_617(124.0, 41.0, 2.0, 17.0, &p2_7065, f64::NAN);
        self.f_rect_617(116.0, 55.0, 10.0, 3.0, &p2_7065, f64::NAN);
        self.f_rect_617(120.0, 41.0, 1.0, 17.0, &p2_7065, f64::NAN);
        self.f_hl_618_1(115, 40, 12, &d_7066, f64::NAN);
        self.f_hl_618_1(116, 49, 10, &p2_7065, f64::NAN);
        self.f_hl_618_1(115, 58, 12, &d_7066, f64::NAN);
        self.f_vl_619_2(115, 40, 22, &d_7066, f64::NAN);
        self.f_vl_619_2(126, 40, 22, &d_7066, f64::NAN);
        if (w_7063 > 0.1) {
            self.f_lite_903(121, 50.0, 5, 9, (w_7063 * 0.3), 1.0, 0.9, 0.6);
        }
    }

    fn f_px_616_4(&self, x_4082: i64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8534: i64 = 0;
        let mut y_2_8535: i64 = 0;
        x_2_8534 = self.f_fl__615((x_4082 as f64));;
        y_2_8535 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8534 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8534 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8535 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8535 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8535 * 128) + x_2_8534) * 3);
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

    fn f_sprite_623(&self, rows_4136: &Arr<Sym>, pal_4137: &R<S33>, x_4138: i64, y_4139: i64, flip_4140: f64, a_4141: f64) {
        let mut j_4142: i64 = 0;
        let mut i_4143: i64 = 0;
        let mut w_4144: Sym = Sym(0);
        let mut n_4145: i64 = 0;
        let mut col_4146: Arr<f64> = <Arr<f64>>::u();
        j_4142 = 0;
        'l1: while (j_4142 < rows_4136.len()) {
            i_4143 = 0;
            w_4144 = rows_4136.get(j_4142);
            n_4145 = self.st.len(w_4144);
            'l2: while (i_4143 < n_4145) {
                col_4146 = pal_4137.dg(self.st.char_at(w_4144, ((if tr(flip_4140) { ((n_4145 - 1) - i_4143) } else { i_4143 }) as f64)));
                if col_4146.clone().some() {
                    self.f_px_616_4((x_4138 + i_4143), (y_4139 + j_4142), &col_4146, a_4141);
                }
                i_4143 = i_4143 + 1;
            }
            j_4142 = j_4142 + 1;
        }
    }

    fn f_kettle_972(&self, G_7028: &R<S10>) {
        let mut x_7029: i64 = 0;
        let mut y_7030: i64 = 0;
        let mut b_7031: f64 = f64::NAN;
        let mut hp_7032: i64 = 0;
        let mut e_7033: f64 = f64::NAN;
        let mut K_7034: R<S33> = <R<S33>>::u();
        let mut i_7035: i64 = 0;
        let mut q_7036: f64 = f64::NAN;
        let mut w_7037: Arr<f64> = <Arr<f64>>::u();
        let mut w1_7038: Arr<f64> = <Arr<f64>>::u();
        let mut w2_7039: Arr<f64> = <Arr<f64>>::u();
        let mut em_7040: Arr<f64> = <Arr<f64>>::u();
        let mut wa_7041: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9752: i64 = 0;
        let mut i_3_9753: i64 = 0;
        let mut i_4_9754: i64 = 0;
        let mut q_3_9756: f64 = f64::NAN;
        x_7029 = 93;
        y_7030 = 40;
        b_7031 = G_7028.bo_.get();
        hp_7032 = (if (b_7031 > 0.1) { i64f(m::round(((m::abs(m::sin((self.g_TT_6289.get() * 9.0))) * b_7031) * 1.6))) } else { 0 });
        e_7033 = ((0.72 + (0.2 * m::sin((self.g_TT_6289.get() * 1.7)))) + (0.08 * m::sin((self.g_TT_6289.get() * 4.1))));
        K_7034 = { let t0: Arr<f64> = self.f_A_921_0([108.0, 92.0, 120.0], 0.6); let t1: Arr<f64> = self.f_mix_4(&self.f_A_921_0([148.0, 160.0, 196.0], 0.6), &G_7028.bm_.get(), 0.25); let t2: Arr<f64> = self.f_A_921_0([96.0, 108.0, 148.0], 0.6); let t3: Arr<f64> = self.f_A_921_0([76.0, 84.0, 120.0], 0.6); let t4: Arr<f64> = self.f_A_921_0([68.0, 60.0, 92.0], 0.6); let t5: Arr<f64> = self.f_A_921_0([224.0, 156.0, 88.0], 0.6); let t6: Arr<f64> = self.f_A_921_0([112.0, 124.0, 164.0], 0.6); R::new(S33 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6)], x: Default::default() }) };
        w_7037 = self.f_A_921_0([236.0, 240.0, 248.0], f64::NAN);
        w1_7038 = self.f_A_921_0([192.0, 204.0, 220.0], f64::NAN);
        w2_7039 = self.f_A_921_0([92.0, 132.0, 192.0], f64::NAN);
        em_7040 = self.f_mix_4(&self.f_A_921_0([124.0, 64.0, 72.0], f64::NAN), &Arr::of(vec![255.0, 152.0, 56.0]), e_7033);
        wa_7041 = Arr::of(vec![244.0, 251.0, 255.0]);
        self.f_shade_970(91, 61, 22, 2, 0.2);
        i_7035 = 0;;
        'l1: while (i_7035 < 9) {
            q_7036 = (Arr::<f64>::of(vec![2.0, 1.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0])).get(i_7035);;
            self.f_rect_617((90.0 + q_7036), ((53 + i_7035) as f64), (23.0 - (q_7036 * 2.0)), 1.0, &(if (i_7035 < 7) { w_7037.clone() } else { w1_7038.clone() }), f64::NAN);
            self.f_rect_617((108.0 - q_7036), ((53 + i_7035) as f64), ((5 - 0) as f64), 1.0, &w1_7038, f64::NAN);
            i_7035 = i_7035 + 1;
        }
        self.f_rect_617(90.0, 53.0, 23.0, 1.0, &w_7037, f64::NAN);
        self.f_rect_617(93.0, 53.0, 17.0, 2.0, &self.f_A_921_0([92.0, 68.0, 80.0], f64::NAN), f64::NAN);
        i_2_9752 = 0;;
        'l2: while (i_2_9752 < 6) {
            self.f_rect_617((94.0 + ((i_2_9752 as f64) * 2.7)), ((53 + (i32i(i_2_9752) & i32i(1))) as f64), 2.0, 1.0, &self.f_mix_4(&self.f_A_921_0([160.0, 72.0, 64.0], f64::NAN), &Arr::of(vec![255.0, 176.0, 80.0]), self.f_clamp_2_2((e_7033 + (0.3 * m::sin(((self.g_TT_6289.get() * 1.3) + ((i_2_9752 as f64) * 2.1))))), 0.0, 1.0)), f64::NAN);
            i_2_9752 = i_2_9752 + 1;
        }
        self.f_hl_618_1(92, 57, 18, &w2_7039, f64::NAN);
        i_3_9753 = 0;;
        'l3: while (i_3_9753 < 6) {
            self.f_rect_617(((93 + (i_3_9753 * 3)) as f64), ((58 + (i32i(i_3_9753) & i32i(1))) as f64), 2.0, 1.0, &w2_7039, f64::NAN);
            i_3_9753 = i_3_9753 + 1;
        }
        self.f_sprite_623(&self.g_KET_6375, &K_7034, x_7029, (y_7030 - 0), f64::NAN, f64::NAN);
        if (hp_7032 != 0) {
            self.f_rect_617(((x_7029 + 5) as f64), ((y_7030 + 4) as f64), 7.0, 1.0, &K_7034.d[4].get(), f64::NAN);
            self.f_rect_617(((x_7029 + 5) as f64), (((y_7030 + 4) - hp_7032) as f64), 7.0, 1.0, &K_7034.d[1].get(), f64::NAN);
            self.f_rect_617(((x_7029 + 7) as f64), (((y_7030 + 3) - hp_7032) as f64), 3.0, 1.0, &K_7034.d[5].get(), f64::NAN);
        }
        self.f_hl_618_1(96, 52, 11, &em_7040, f64::NAN);
        if (b_7031 > 0.35) {
            i_4_9754 = 0;;
            'l4: while (i_4_9754 < 8) {
                q_3_9756 = ((((i_4_9754 as f64) * 0.21) - (self.g_TT_6289.get() * 2.2)) % 1.0);;
                if (q_3_9756 < 0.0) {
                    q_3_9756 = (q_3_9756 + 1.0);;
                }
                self.f_rect_617(((((x_7029 + 11) + (if (i_4_9754 > 1) { 1 } else { 0 })) + (if (i_4_9754 > 5) { (-1) } else { 0 })) as f64), (((y_7030 + 5) + i_4_9754) as f64), 1.0, 1.0, &wa_7041, (0.35 + (0.5 * q_3_9756)));
                i_4_9754 = i_4_9754 + 1;
            }
        }
        self.f_lite_903(101, 53.0, 13, 7, ((0.34 * e_7033) * (0.4 + (0.6 * self.f_clamp_2_0(((G_7028.ni_.get() + G_7028.du_.get()) + G_7028.warm_.get()), 0, 1)))), 1.0, 0.5, 0.15);
        self.f_steam_973(&G_7028, 93, 46, (26.0 + (b_7031 * 8.0)), (0.95 + (b_7031 * 0.4)), 0.3);
        if (b_7031 > 0.05) {
            self.f_steam_973(&G_7028, 100, 43, 26.0, (b_7031 * 1.1), 1.1);
            self.f_steam_973(&G_7028, 108, 52, 16.0, b_7031, 2.3);
        }
    }

    fn f_roomLeaves_975(&self, G_7068: &R<S10>) {
        let mut a_7069: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut i_7070: i64 = 0;
        let mut p_7071: R<S19> = <R<S19>>::u();
        let mut u_7072: f64 = f64::NAN;
        let mut x_7073: f64 = f64::NAN;
        let mut y_7074: f64 = f64::NAN;
        let mut c_7075: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut g_7076: f64 = f64::NAN;
        let mut n_7077: i64 = 0;
        a_7069 = self.g_ST_6292.r().rl_.get();
        c_7075 = Arr::<Arr<f64>>::of(vec![self.f_A_921_0([240.0, 88.0, 64.0], f64::NAN), self.f_A_921_0([252.0, 160.0, 72.0], f64::NAN), self.f_A_921_0([216.0, 68.0, 80.0], f64::NAN)]);
        g_7076 = self.f_clamp_2_0(((G_7068.g_.r().get(10) * 1.3) - 0.35), 0, 1);
        i_7070 = 0;;
        'l1: while (i_7070 < 9) {
            'c1: {
                p_7071 = a_7069.get(i_7070);;
                {  let t0 = p_7071.t_.get(); let t1 = (t0 + (self.g_DT_6290.get() * ((if tr(p_7071.on_.get()) { 1 } else { 2 }) as f64))); p_7071.t_.set(t1);  };
                if (p_7071.t_.get() > 11.0) {
                    p_7071.t_.set(1e-9);;
                    {  let t2 = p_7071.n_.get(); let n_ = t2 + 1.0; p_7071.n_.set(n_);  };
                    {  let t3 = ((if (self.f_hsh_901_0((((i_7070 as f64) * 2.9) + p_7071.n_.get())) < (g_7076 * 0.95)) { 1 } else { 0 }) as f64); p_7071.on_.set(t3); };
                    {  let t4 = (if (i_7070 < 6) { (14.0 + (self.f_hsh_901_0((((i_7070 as f64) * 4.7) + (p_7071.n_.get() * 1.1))) * 34.0)) } else { (56.0 + (self.f_hsh_901_0((((i_7070 as f64) * 4.7) + (p_7071.n_.get() * 1.1))) * 28.0)) }); p_7071.x_.set(t4); };
                    {  let t5 = (if (i_7070 < 6) { (50.0 + (self.f_hsh_901_0((((i_7070 as f64) * 6.1) + (p_7071.n_.get() * 2.3))) * 11.0)) } else { 61.5 }); p_7071.y_.set(t5); };
                    {  let t6 = self.f_clamp_2_2((((G_7068.xl_.get() + G_7068.xr_.get()) / 2.0) + ((self.f_hsh_901_0(((i_7070 as f64) + p_7071.n_.get())) - 0.5) * 30.0)), (G_7068.xl_.get() + 4.0), (G_7068.xr_.get() - 5.0)); p_7071.s_.set(t6); };
                }
                if !tr(p_7071.on_.get()) {
                    break 'c1;
                }
                u_7072 = (p_7071.t_.get() / 2.2);;
                if (u_7072 < 1.0) {
                    x_7073 = (self.f_lerp_3_0(p_7071.s_.get(), p_7071.x_.get(), u_7072) + ((m::sin(((u_7072 * 8.0) + (i_7070 as f64))) * 4.0) * (1.0 - u_7072)));;
                    y_7074 = (self.f_lerp_3_2(24, p_7071.y_.get(), (u_7072 * u_7072)) - (m::sin((u_7072 * 3.141592653589793)) * 7.0));;
                } else {
                    if (p_7071.t_.get() < 9.0) {
                        x_7073 = p_7071.x_.get();;
                        y_7074 = p_7071.y_.get();;
                    } else {
                        u_7072 = ((p_7071.t_.get() - 9.0) / 2.0);;
                        x_7073 = (p_7071.x_.get() - ((u_7072 * u_7072) * (p_7071.x_.get() + 8.0)));;
                        y_7074 = (p_7071.y_.get() - ((m::abs(m::sin((u_7072 * 9.0))) * 3.0) * (1.0 - (u_7072 * 0.5))));;
                    }
                }
                n_7077 = (if ((u_7072 < 1.0) || (p_7071.t_.get() > 9.0)) { (((((self.g_TT_6289.get() * 3.0) + (i_7070 as f64)) % 2.0) < 1.0) as i64) } else { 1 });;
                if (p_7071.t_.get() > 2.2) {
                    self.f_shade_970(self.f_clamp_2_1(i64f(m::round(x_7073)), 0, 124), self.f_clamp_2_1((i64f(m::round(y_7074)) + 1), 0, 62), 3, 1, 0.2);
                }
                self.f_gp_925_0(x_7073, y_7074, (if (n_7077 != 0) { 3 } else { 2 }), (if (n_7077 != 0) { 1 } else { 2 }), &c_7075.get((i_7070 % 3)), f64::NAN);
                self.f_gp_925_0((x_7073 + ((if (n_7077 != 0) { 1 } else { 0 }) as f64)), (y_7074 - ((if (n_7077 != 0) { 1 } else { 0 }) as f64)), 1, 1, &c_7075.get((i_7070 % 3)), f64::NAN);
            }
            i_7070 = i_7070 + 1;
        }
    }

    fn f_inside_990(&self, G_7134: &R<S10>) {
        self.f_table_971(&G_7134);
        self.f_steam_973(&G_7134, 59, 43, 13.0, 0.6, 4.0);
        if (G_7134.g_.r().get(2) > 0.02) {
            self.f_hops_956(&G_7134);
        }
        self.f_andon_974(&G_7134);
        self.f_kettle_972(&G_7134);
        self.f_roomLeaves_975(&G_7134);
        if (G_7134.warm_.get() > 0.05) {
            self.f_lite_903(121, 48.0, 40, 30, (G_7134.warm_.get() * 0.42), 1.0, 0.68, 0.28);
        }
    }

    fn f_anon_989(&self, c_7125: &R<S7>, o_7126: &R<S0>) {
        let mut k_7127: R<S9> = <R<S9>>::u();
        let mut st_7128: R<S6> = <R<S6>>::u();
        let mut first_7129: bool = false;
        let mut page_7130: Sym = Sym(0);
        let mut tn_7131: i64 = 0;
        let mut G_7132: R<S10> = <R<S10>>::u();
        let mut ji_7133: i64 = 0;
        k_7127 = self.f_wk_88(&c_7125, &o_7126);
        st_7128 = c_7125.st_.r().gscr_.get();
        first_7129 = !st_7128.clone().some();
        if !self.g_GV_6306.get().some() {
            self.f_build_915();
            self.f_mats_965();
        }
        if first_7129 {
            st_7128 = { let t0 = c_7125.st_.get(); let t1 = self.f_newState_979(); t0.gscr_.set(t1.clone()); t1 };;
        }
        self.g_ST_6292.set(st_7128.clone());;
        self.g_TT_6289.set(k_7127.t_.get());;
        self.g_DT_6290.set(k_7127.dt_.get());;
        self.g_FIRST_6291.set(first_7129);;
        page_7130 = { let t2 = ({ let t3: Sym = Sym(69); let t4: Sym = Sym(82); let t5: Sym = Sym(89); let t6: Sym = Sym(81); let t7: Sym = Sym(72); let t8: Sym = Sym(84); let t9: Sym = Sym(70); let t10: Sym = Sym(74); let t11: Sym = Sym(71); let t12: Sym = Sym(80); let t13: Sym = Sym(73); let t14: Sym = Sym(85); R::new(S24 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14)], x: Default::default() }) }).dg(o_7126.page_.get()); if t2.some() { t2 } else { (if k_7127.storm_.get() { Sym(85) } else { (if k_7127.snow_.get() { Sym(80) } else { (if k_7127.rain_.get() { Sym(84) } else { (if (o_7126.wind_.get() >= 19.0) { Sym(89) } else { (if k_7127.cloudy_.get() { Sym(81) } else { Sym(69) }) }) }) }) }) } };
        tn_7131 = (if (o_7126.tod_.get() == Sym(139)) { 2 } else { (if (o_7126.tod_.get() == Sym(140)) { 1 } else { 0 }) });
        G_7132 = self.f_ease_986(page_7130, tn_7131);
        self.f_slide_977(&G_7132);
        self.f_fountStep_937(&G_7132);
        self.f_loadStep_943(&G_7132);
        self.f_airStep_946(&G_7132);
        self.f_leafStep_949(&G_7132);
        self.f_heronStep_950(&G_7132);
        ji_7133 = (if (G_7132.g_.r().get(8) > 0.3) { i64f(m::round(((m::sin((self.g_TT_6289.get() * 8.5)) * G_7132.gp_.get()) * 0.7))) } else { 0 });
        G_7132.xl_.set(((i64f(m::round(st_7128.pl_.r().x_.get())) + ji_7133) as f64));;
        G_7132.xr_.set(((i64f(m::round(st_7128.pr2_.r().x_.get())) - ji_7133) as f64));;
        self.f_lights_988(&G_7132);
        self.g_clip_6.x0_.set(G_7132.xl_.get());;
        self.g_clip_6.x1_.set(G_7132.xr_.get());;
        self.g_clip_6.y0_.set(3.0);;
        self.g_clip_6.y1_.set(47.0);;
        if ((G_7132.g_.r().get(8) > 0.05) || (G_7132.sh_.get() > 0.02)) {
            self.f_garden_959(&G_7132);
            self.f_shutters_958(&G_7132);
        } else {
            self.f_garden_959(&G_7132);
        }
        self.f_noClip_19();
        self.f_shadowMap_961(&G_7132);
        self.f_leafs_962(&G_7132, 0);
        self.f_leafs_962(&G_7132, 1);
        self.f_clots_964(&G_7132);
        self.f_frame_969(&G_7132);
        self.f_floorLight_968(&G_7132);
        self.f_inside_990(&G_7132);
    }

    fn f___frame_992(&self, op_7136: f64, t_7137: f64, dt_7138: f64, tod_7139: Sym, wx_7140: Sym, wind_7141: f64, page_7142: Sym, haze_7143: f64, lights_7144: bool, k_7145: f64, tt_7146: f64, p_7147: f64) {
        let mut o_7148: R<S0> = <R<S0>>::u();
        if (op_7136 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), gscr_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7148 = R::new(S0 { tod_: Cell::new(tod_7139), wx_: Cell::new(wx_7140), wind_: Cell::new(wind_7141), haze_: Cell::new(haze_7143), lights_: Cell::new(lights_7144), future_: Cell::new(wx_7140), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7142) });
        self.g___c_308.t_.set(t_7137);;
        self.g___c_308.dt_.set(dt_7138);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_989(&self.g___c_308, &o_7148);
        self.f_noClip_19();
    }

    fn f_lt_916(&self, u_6499: f64, v_6500: f64, d_6501: f64, n_6502: f64) -> i64 {
        return (if (d_6501 < (2.0 + (n_6502 * 2.0))) { 1 } else { (if (d_6501 < (4.0 + (n_6502 * 4.0))) { 2 } else { 3 }) });
    }

    fn f_anon_919(&self, u_6511: f64, v_6512: f64, d_6513: f64, n_6514: f64) -> f64 {
        return ((if (d_6513 < (1.0 + (n_6514 * 2.0))) { 1 } else { (if (d_6513 < (3.0 + (n_6514 * 3.0))) { 2 } else { (if (d_6513 < 6.0) { 3 } else { 4 }) }) }) as f64);
    }

    fn f_leaf_917(&self, u_6503: f64, v_6504: f64, d_6505: f64, n_6506: f64) -> i64 {
        let mut p_6507: f64 = f64::NAN;
        p_6507 = ((((v_6504 * 25.0) + (5.0 * self.f_vn_904(((u_6503 * 78.0) / 9.0), 3.0, 88, f64::NAN))) + 20.0) % 6.2);
        return (if (d_6505 < (0.8 + (n_6506 * 2.4))) { 1 } else { (if ((p_6507 < 0.9) && (n_6506 > 0.4)) { 1 } else { (if (p_6507 < 2.0) { 2 } else { (if (p_6507 < 4.6) { 3 } else { 4 }) }) }) });
    }

    fn call0(&self, f_: u16, a0_: f64, a1_: f64, a2_: f64, a3_: f64, a4_: f64) -> f64 {
        match f_ {
            916 => (self.f_lt_916(a0_, a1_, a2_, a3_) as f64),
            919 => self.f_anon_919(a0_, a1_, a2_, a3_),
            917 => (self.f_leaf_917(a0_, a1_, a2_, a3_) as f64),
            _ => undef_fn(f_),
        }
    }

    fn f_anon_980(&self) -> R<S19> {
        return R::new(S19 { a_: Cell::new(1e-9), x_: Cell::new(1e-9), y_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN), k_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), b_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN), on_: Cell::new(f64::NAN), u_: Cell::new(f64::NAN), h_: Cell::new(f64::NAN), t_: Cell::new(f64::NAN), n_: Cell::new(f64::NAN), s_: Cell::new(f64::NAN), d_: Cell::new(f64::NAN), in__: Cell::new(f64::NAN) });
    }

    fn f_anon_981(&self, i_7090: f64) -> R<S19> {
        return R::new(S19 { a_: Cell::new(f64::NAN), x_: Cell::new(1e-9), y_: Cell::new(1e-9), z_: Cell::new(self.f_hsh_901_0((i_7090 * 1.7))), k_: Cell::new(0.0), v_: Cell::new(1e-9), b_: Cell::new(1e-9), w_: Cell::new(1e-9), on_: Cell::new(f64::NAN), u_: Cell::new(f64::NAN), h_: Cell::new(f64::NAN), t_: Cell::new(f64::NAN), n_: Cell::new(f64::NAN), s_: Cell::new(f64::NAN), d_: Cell::new(f64::NAN), in__: Cell::new(f64::NAN) });
    }

    fn f_anon_982(&self, i_7091: f64) -> R<S19> {
        return R::new(S19 { a_: Cell::new(f64::NAN), x_: Cell::new(1e-9), y_: Cell::new(1e-9), z_: Cell::new(f64::NAN), k_: Cell::new(f64::NAN), v_: Cell::new(1e-9), b_: Cell::new(f64::NAN), w_: Cell::new(1e-9), on_: Cell::new(0.0), u_: Cell::new(1e-9), h_: Cell::new(1e-9), t_: Cell::new(1e-9), n_: Cell::new(0.0), s_: Cell::new(f64::NAN), d_: Cell::new(f64::NAN), in__: Cell::new(f64::NAN) });
    }

    fn f_anon_983(&self, i_7092: f64) -> R<S19> {
        return R::new(S19 { a_: Cell::new(f64::NAN), x_: Cell::new(60.5), y_: Cell::new(55.5), z_: Cell::new(f64::NAN), k_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), b_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN), on_: Cell::new(0.0), u_: Cell::new(f64::NAN), h_: Cell::new(f64::NAN), t_: Cell::new((11.1 - (1.02 * i_7092))), n_: Cell::new(0.0), s_: Cell::new(60.5), d_: Cell::new(f64::NAN), in__: Cell::new(f64::NAN) });
    }

    fn f_anon_984(&self, i_7093: f64) -> R<S19> {
        return R::new(S19 { a_: Cell::new(f64::NAN), x_: Cell::new(1e-9), y_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN), k_: Cell::new(f64::NAN), v_: Cell::new(1e-9), b_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN), on_: Cell::new(0.0), u_: Cell::new(f64::NAN), h_: Cell::new(f64::NAN), t_: Cell::new(5.1), n_: Cell::new(0.0), s_: Cell::new(f64::NAN), d_: Cell::new((1.3 + 1e-9)), in__: Cell::new(0.0) });
    }

    fn call1(&self, f_: u16, a0_: f64) -> R<S19> {
        match f_ {
            980 => self.f_anon_980(),
            981 => self.f_anon_981(a0_),
            982 => self.f_anon_982(a0_),
            983 => self.f_anon_983(a0_),
            984 => self.f_anon_984(a0_),
            _ => undef_fn(f_),
        }
    }
}
