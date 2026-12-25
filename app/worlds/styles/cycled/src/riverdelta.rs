// Converted from the JS world "riverdelta" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("riverdelta.bin");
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
    rdl_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), rdl_: Ld::ld(r) } } }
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
    wv_: Cell<f64>,
    tp_: Cell<f64>,
    bore_: Cell<f64>,
    br_: Cell<f64>,
    bs_: Cell<f64>,
    turn_: Cell<f64>,
    fld_: Cell<f64>,
    ba_: Cell<f64>,
    bob_: Cell<f64>,
    wp_: Cell<f64>,
    dd_: Cell<f64>,
    sunx_: Cell<f64>,
    lm_: Cell<f64>,
    sgp_: Cell<f64>,
    fl_: JC<R<S15>>,
    sfr_: JC<R<S16>>,
    dfa_: Cell<f64>,
    rn_: JC<Arr<R<S17>>>,
    rg_: JC<Arr<Arr<f64>>>,
    fk_: JC<Arr<R<S18>>>,
    hb_: JC<Arr<R<S19>>>,
    lf_: JC<Arr<R<S20>>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { wt_: Ld::ld(r), first_: Ld::ld(r), hw_: Ld::ld(r), bow_: Ld::ld(r), bi_: Ld::ld(r), g_: Ld::ld(r), sc_: Ld::ld(r), hr_: Ld::ld(r), ka_: Ld::ld(r), kh_: Ld::ld(r), gt_: Ld::ld(r), wv_: Ld::ld(r), tp_: Ld::ld(r), bore_: Ld::ld(r), br_: Ld::ld(r), bs_: Ld::ld(r), turn_: Ld::ld(r), fld_: Ld::ld(r), ba_: Ld::ld(r), bob_: Ld::ld(r), wp_: Ld::ld(r), dd_: Ld::ld(r), sunx_: Ld::ld(r), lm_: Ld::ld(r), sgp_: Ld::ld(r), fl_: Ld::ld(r), sfr_: Ld::ld(r), dfa_: Ld::ld(r), rn_: Ld::ld(r), rg_: Ld::ld(r), fk_: Ld::ld(r), hb_: Ld::ld(r), lf_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S36>>,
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
static K_S12: [Sym; 3] = [Sym(250), Sym(137), Sym(136)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 250 => Some(0), 137 => Some(1), 136 => Some(2), _ => None } }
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
    /// lightning partly windy cloudy rain sleet snow downpour hail clear
    d: [Cell<f64>; 10],
    x: Extra<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 10] = [Sym(172), Sym(140), Sym(135), Sym(134), Sym(132), Sym(142), Sym(131), Sym(138), Sym(141), Sym(133)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 172 => Some(0), 140 => Some(1), 135 => Some(2), 134 => Some(3), 132 => Some(4), 142 => Some(5), 131 => Some(6), 138 => Some(7), 141 => Some(8), 133 => Some(9), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> f64 { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    x_: Cell<f64>,
    on_: Cell<bool>,
    w_: Cell<f64>,
    n_: Cell<f64>,
    d_: Cell<f64>,
    v_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { x_: Ld::ld(r), on_: Ld::ld(r), w_: Ld::ld(r), n_: Ld::ld(r), d_: Ld::ld(r), v_: Ld::ld(r) } } }
pub struct S16 {
    m_: JC<R<S30>>,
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
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S17 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    on_: Cell<bool>,
    r_: Cell<f64>,
    d_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), on_: Ld::ld(r), r_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S18 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<bool>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S19 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    v_: Cell<f64>,
    b_: Cell<f64>,
    k_: Cell<f64>,
    on_: Cell<bool>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), k_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S20 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    on_: Cell<bool>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), y_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S21 {
    m_: JC<Ta<u8>>,
    sh_: JC<Ta<u8>>,
    z_: JC<Ta<f32>>,
    sn_: JC<Ta<f32>>,
    ha_: JC<Ta<f32>>,
    sl_: JC<Ta<f32>>,
    fl_: JC<Ta<f32>>,
    fb_: JC<Ta<f32>>,
    pd_: JC<Ta<f32>>,
    hi_: JC<Ta<f32>>,
    L_: JC<Arr<Ta<f32>>>,
    nb_: JC<Ta<f32>>,
    st_: JC<Ta<f32>>,
    wn_: JC<Ta<f32>>,
    tx_: JC<Ta<f32>>,
    ty_: JC<Ta<f32>>,
    lr_: JC<Ta<f32>>,
    da_: JC<Ta<f32>>,
    zo_: JC<Ta<f32>>,
    sea_: JC<Ta<f32>>,
    rv_: JC<Arr<f64>>,
    bed_: JC<Arr<f64>>,
    wm_: JC<Ta<u8>>,
    p1_: JC<Ta<f32>>,
    p2_: JC<Ta<f32>>,
    p3_: JC<Ta<f32>>,
    tips_: JC<Arr<R<S22>>>,
    blades_: JC<Arr<R<S22>>>,
    brk_: JC<Arr<[f64; 2]>>,
    tm_: JC<Ta<i8>>,
    fx_: JC<Ta<f32>>,
    cp_: JC<Ta<f32>>,
    ts_: JC<Ta<f32>>,
    roots_: JC<Arr<[f64; 3]>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { m_: Ld::ld(r), sh_: Ld::ld(r), z_: Ld::ld(r), sn_: Ld::ld(r), ha_: Ld::ld(r), sl_: Ld::ld(r), fl_: Ld::ld(r), fb_: Ld::ld(r), pd_: Ld::ld(r), hi_: Ld::ld(r), L_: Ld::ld(r), nb_: Ld::ld(r), st_: Ld::ld(r), wn_: Ld::ld(r), tx_: Ld::ld(r), ty_: Ld::ld(r), lr_: Ld::ld(r), da_: Ld::ld(r), zo_: Ld::ld(r), sea_: Ld::ld(r), rv_: Ld::ld(r), bed_: Ld::ld(r), wm_: Ld::ld(r), p1_: Ld::ld(r), p2_: Ld::ld(r), p3_: Ld::ld(r), tips_: Ld::ld(r), blades_: Ld::ld(r), brk_: Ld::ld(r), tm_: Ld::ld(r), fx_: Ld::ld(r), cp_: Ld::ld(r), ts_: Ld::ld(r), roots_: Ld::ld(r) } } }
pub struct S22 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    h_: Cell<f64>,
    b_: Cell<f64>,
    f_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { x_: Ld::ld(r), y_: Ld::ld(r), h_: Ld::ld(r), b_: Ld::ld(r), f_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S23 {
    p_: JC<Arr<[f64; 3]>>,
    j_: Cell<f64>,
    e_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { p_: Ld::ld(r), j_: Ld::ld(r), e_: Ld::ld(r) } } }
pub struct S24 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S25>>; 12],
    x: Extra<R<S25>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 12] = [Sym(133), Sym(140), Sym(135), Sym(134), Sym(139), Sym(132), Sym(138), Sym(141), Sym(142), Sym(131), Sym(172), Sym(130)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 140 => Some(1), 135 => Some(2), 134 => Some(3), 139 => Some(4), 132 => Some(5), 138 => Some(6), 141 => Some(7), 142 => Some(8), 131 => Some(9), 172 => Some(10), 130 => Some(11), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> R<S25> { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S25>) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// lv fo bl ms rn lu gr pd hz ld wt sg th dr su oc fk sn co ic st sl hl ha lc mu fg sh
    d: [Cell<f64>; 28],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 28] = [Sym(173), Sym(174), Sym(178), Sym(182), Sym(188), Sym(143), Sym(177), Sym(195), Sym(185), Sym(196), Sym(197), Sym(199), Sym(187), Sym(180), Sym(179), Sym(181), Sym(191), Sym(192), Sym(176), Sym(198), Sym(190), Sym(194), Sym(189), Sym(193), Sym(183), Sym(175), Sym(184), Sym(186)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 173 => Some(0), 174 => Some(1), 178 => Some(2), 182 => Some(3), 188 => Some(4), 143 => Some(5), 177 => Some(6), 195 => Some(7), 185 => Some(8), 196 => Some(9), 197 => Some(10), 199 => Some(11), 187 => Some(12), 180 => Some(13), 179 => Some(14), 181 => Some(15), 191 => Some(16), 192 => Some(17), 176 => Some(18), 198 => Some(19), 190 => Some(20), 194 => Some(21), 189 => Some(22), 193 => Some(23), 183 => Some(24), 175 => Some(25), 184 => Some(26), 186 => Some(27), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    /// lv fo mu co gr bl su lu dr oc ms lc fg hz sh th rn hl st fk sn ha sl pd ld wt ic sg ed cold dk
    d: [Cell<f64>; 31],
    x: Extra<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 31] = [Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(143), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197), Sym(198), Sym(199), Sym(251), Sym(252), Sym(253)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 173 => Some(0), 174 => Some(1), 175 => Some(2), 176 => Some(3), 177 => Some(4), 178 => Some(5), 179 => Some(6), 143 => Some(7), 180 => Some(8), 181 => Some(9), 182 => Some(10), 183 => Some(11), 184 => Some(12), 185 => Some(13), 186 => Some(14), 187 => Some(15), 188 => Some(16), 189 => Some(17), 190 => Some(18), 191 => Some(19), 192 => Some(20), 193 => Some(21), 194 => Some(22), 195 => Some(23), 196 => Some(24), 197 => Some(25), 198 => Some(26), 199 => Some(27), 251 => Some(28), 252 => Some(29), 253 => Some(30), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> f64 { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
    /// lv fo mu sn ha sl pd lu dr ic sg
    d: [Cell<f64>; 11],
    x: Extra<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 11] = [Sym(173), Sym(174), Sym(175), Sym(192), Sym(193), Sym(194), Sym(195), Sym(143), Sym(180), Sym(198), Sym(199)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 173 => Some(0), 174 => Some(1), 175 => Some(2), 192 => Some(3), 193 => Some(4), 194 => Some(5), 195 => Some(6), 143 => Some(7), 180 => Some(8), 198 => Some(9), 199 => Some(10), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> f64 { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Arr<[f64; 3]>>>; 12],
    x: Extra<Arr<Arr<[f64; 3]>>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 12] = [Sym(133), Sym(140), Sym(135), Sym(134), Sym(139), Sym(132), Sym(138), Sym(141), Sym(142), Sym(131), Sym(172), Sym(130)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 140 => Some(1), 135 => Some(2), 134 => Some(3), 139 => Some(4), 132 => Some(5), 138 => Some(6), 141 => Some(7), 142 => Some(8), 131 => Some(9), 172 => Some(10), 130 => Some(11), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> Arr<Arr<[f64; 3]>> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<[f64; 3]>>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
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
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S30 {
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
    en_: JC<Arr<R<S31>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S31 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S32 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<i8>>,
    e_: JC<Ta<f32>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r), e_: Ld::ld(r) } } }
pub struct S33 {
    d_: JC<Arr<[f64; 3]>>,
    l_: JC<Arr<[f64; 3]>>,
    y_: JC<Arr<[f64; 3]>>,
    c_: JC<Arr<[f64; 3]>>,
    m_: JC<Arr<[f64; 3]>>,
    g_: JC<Arr<[f64; 3]>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d_: Ld::ld(r), l_: Ld::ld(r), y_: Ld::ld(r), c_: Ld::ld(r), m_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S34 {
    ord: Ord_,
    /// p n h w k l
    d: [JC<Arr<f64>>; 6],
    x: Extra<Arr<f64>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 6] = [Sym(114), Sym(112), Sym(106), Sym(121), Sym(109), Sym(110)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 114 => Some(0), 112 => Some(1), 106 => Some(2), 121 => Some(3), 109 => Some(4), 110 => Some(5), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S35 {
    d_: JC<Arr<f64>>,
    y_: JC<Arr<f64>>,
    l_: JC<Arr<f64>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d_: Ld::ld(r), y_: Ld::ld(r), l_: Ld::ld(r) } } }
pub struct S36 {
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 {  } } }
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
    g_MT_7128: Arr<R<S33>>,
    g_NUM_7130: R<S24>,
    g_KEYS_7131: Arr<Sym>,
    g_LT_7132: R<S28>,
    g_G_7134: JC<R<S21>>,
    g_CHN_7142: Arr<R<S23>>,
    g_BARS_7143: Arr<[f64; 5]>,
    g_BR9_7145: Ta<f64>,
    g_TRE_7147: Arr<Arr<Sym>>,
    g_TRP_7148: Arr<[f64; 3]>,
    g_P_7154: R<S26>,
    g_SK_7155: JC<Arr<Arr<Arr<f64>>>>,
    g_CUR_7156: JC<Arr<Arr<f64>>>,
    g_HWT_7157: JC<Ta<f64>>,
    g_UP_7158: R<S27>,
    g_HRS_7159: [f64; 3],
    g_UPS_7160: Arr<Sym>,
    g_NV_7161: Arr<Ta<f64>>,
    g_SR_7175: Ta<f32>,
    g_CU1_7181: R<S32>,
    g_CU2_7182: R<S32>,
    g_SCU_7183: Arr<R<S32>>,
    g_PA_7192: Arr<Ta<f32>>,
    g_PB_7193: Arr<Ta<f32>>,
    g_BW_7194: Ta<f32>,
    g_NN_7195: Ta<u8>,
    g_MJ_7196: Ta<f32>,
    g_PJ_7197: Ta<f32>,
    g_WL0_7198: [f64; 3],
    g_BA_7205: Arr<f64>,
    g_SZ_7206: Arr<f64>,
    g_YF_7207: Ta<f32>,
    g_ZN_7208: [f64; 4],
    g_CSH_7216: Ta<f32>,
    g_s1_7220: Cell<f64>,
    g_s2_7221: Cell<f64>,
    g_RB_7227: Arr<R<S35>>,
    g_PLU_7228: [f64; 3],
    g_FIG_7233: Arr<Arr<Arr<f64>>>,
    g_FIY_7234: Arr<Arr<f64>>,
    g_BP_7237: [f64; 2],
    g_FLB_7241: Arr<Arr<Sym>>,
    g_FLT_7242: [f64; 4],
    g_FOF_7243: Arr<[f64; 2]>,
    g_DRP_7255: Arr<[f64; 2]>,
}
impl Core for W {
    const ID: &'static str = "riverdelta";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_BAY_44: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_WX_7127: Ld::ld(r), g_MT_7128: Ld::ld(r), g_NUM_7130: Ld::ld(r), g_KEYS_7131: Ld::ld(r), g_LT_7132: Ld::ld(r), g_G_7134: Ld::ld(r), g_CHN_7142: Ld::ld(r), g_BARS_7143: Ld::ld(r), g_BR9_7145: Ld::ld(r), g_TRE_7147: Ld::ld(r), g_TRP_7148: Ld::ld(r), g_P_7154: Ld::ld(r), g_SK_7155: Ld::ld(r), g_CUR_7156: Ld::ld(r), g_HWT_7157: Ld::ld(r), g_UP_7158: Ld::ld(r), g_HRS_7159: Ld::ld(r), g_UPS_7160: Ld::ld(r), g_NV_7161: Ld::ld(r), g_SR_7175: Ld::ld(r), g_CU1_7181: Ld::ld(r), g_CU2_7182: Ld::ld(r), g_SCU_7183: Ld::ld(r), g_PA_7192: Ld::ld(r), g_PB_7193: Ld::ld(r), g_BW_7194: Ld::ld(r), g_NN_7195: Ld::ld(r), g_MJ_7196: Ld::ld(r), g_PJ_7197: Ld::ld(r), g_WL0_7198: Ld::ld(r), g_BA_7205: Ld::ld(r), g_SZ_7206: Ld::ld(r), g_YF_7207: Ld::ld(r), g_ZN_7208: Ld::ld(r), g_CSH_7216: Ld::ld(r), g_s1_7220: Ld::ld(r), g_s2_7221: Ld::ld(r), g_RB_7227: Ld::ld(r), g_PLU_7228: Ld::ld(r), g_FIG_7233: Ld::ld(r), g_FIY_7234: Ld::ld(r), g_BP_7237: Ld::ld(r), g_FLB_7241: Ld::ld(r), g_FLT_7242: Ld::ld(r), g_FOF_7243: Ld::ld(r), g_DRP_7255: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1208(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_9260: i64 = 0;
        let mut k_3_9261: i64 = 0;
        let mut k_4_9262: i64 = 0;
        let mut i_2_9263: i64 = 0;
        let mut i_3_9264: i64 = 0;
        let mut i_4_9265: i64 = 0;
        let mut p_2_9270: i64 = 0;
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
        i_2_9263 = 0;;
        'l2: while (i_2_9263 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_9263 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_9263 = i_2_9263 + 1;
        }
        i_3_9264 = 0;;
        'l3: while (i_3_9264 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_9264 = i_3_9264 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_9265 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_9265 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_9265 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_9265; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_9265, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_9265, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_9260 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_9265; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_9260) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_9261 = (H_3761.geti(i_4_9265) - p_3765);;
                    k_4_9262 = (if (k_3_9261 < (-1)) { 0 } else { (if (k_3_9261 < 0) { 1 } else { (if (k_3_9261 == 0) { 2 } else { (if (k_3_9261 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_9270 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_9265; let t6 = self.f_sym_594((4096 + (((p_2_9270 * 5) + k_4_9262) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_8114: Arr<f64> = <Arr<f64>>::u();
        c_2_8114 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_8114.get(0));
        g_341 = self.f_lin_9(c_2_8114.get(1));
        b_342 = self.f_lin_9(c_2_8114.get(2));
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
        let mut l_2_8115: f64 = f64::NAN;
        let mut m_2_8116: f64 = f64::NAN;
        let mut s_2_8117: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_8115 = ((l_347 * l_347) * l_347);;
        m_2_8116 = ((m_348 * m_348) * m_348);;
        s_2_8117 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_8115) - (3.3077115913 * m_2_8116)) + (0.2309699292 * s_2_8117))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_8115) + (2.6097574011 * m_2_8116)) - (0.3413193965 * s_2_8117))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_8115) - (0.7034186147 * m_2_8116)) + (1.707614701 * s_2_8117))) as f64)]);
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_f_1114(&self, v_7340: f64) -> Ta<f32> {
        let mut a_7341: Ta<f32> = <Ta<f32>>::u();
        a_7341 = Ta::<f32>::new(8192.0);
        if !v_7340.is_nan() {
            let _ = a_7341.fill(v_7340, f64::NAN, f64::NAN);
        }
        return a_7341.clone();
    }

    fn f_hsh_615_0(&self, n_4044: f64) -> f64 {
        let mut n_2_9444: f64 = f64::NAN;
        n_2_9444 = (m::sin(((n_4044 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9444 - (i64f(m::floor(n_2_9444)) as f64));
    }

    fn f_lat_1107(&self, x_7263: f64, y_7264: f64, a_7265: i64, b_7266: i64, sd_7267: i64) -> f64 {
        let mut xi_7268: f64 = f64::NAN;
        let mut yi_7269: f64 = f64::NAN;
        let mut u_7270: f64 = f64::NAN;
        let mut v_7271: f64 = f64::NAN;
        let mut x1_7272: f64 = f64::NAN;
        let mut y1_7273: f64 = f64::NAN;
        let mut p_7274: f64 = f64::NAN;
        let mut q_7275: f64 = f64::NAN;
        let mut r_7276: f64 = f64::NAN;
        let mut s_7277: f64 = f64::NAN;
        let mut u_2_10424: f64 = f64::NAN;
        let mut v_2_10425: f64 = f64::NAN;
        xi_7268 = (i64f(m::floor(x_7263)) as f64);
        yi_7269 = (i64f(m::floor(y_7264)) as f64);
        u_7270 = (x_7263 - xi_7268);
        v_7271 = (y_7264 - yi_7269);
        x1_7272 = ((xi_7268 + 1.0) % (a_7265 as f64));
        y1_7273 = ((yi_7269 + 1.0) % (b_7266 as f64));
        xi_7268 = (xi_7268 % (a_7265 as f64));;
        yi_7269 = (yi_7269 % (b_7266 as f64));;
        u_2_10424 = ((u_7270 * u_7270) * (3.0 - (2.0 * u_7270)));;
        v_2_10425 = ((v_7271 * v_7271) * (3.0 - (2.0 * v_7271)));;
        p_7274 = self.f_hsh_615_0(((xi_7268 + (yi_7269 * 57.0)) + (sd_7267 as f64)));
        q_7275 = self.f_hsh_615_0(((x1_7272 + (yi_7269 * 57.0)) + (sd_7267 as f64)));
        r_7276 = self.f_hsh_615_0(((xi_7268 + (y1_7273 * 57.0)) + (sd_7267 as f64)));
        s_7277 = self.f_hsh_615_0(((x1_7272 + (y1_7273 * 57.0)) + (sd_7267 as f64)));
        return (((p_7274 + ((q_7275 - p_7274) * u_2_10424)) + ((r_7276 - p_7274) * v_2_10425)) + (((((p_7274 - q_7275) - r_7276) + s_7277) * u_2_10424) * v_2_10425));
    }

    fn f_tile_1108(&self, a_7278: i64, b_7279: i64, sd_7280: i64, w_7281: [f64; 3]) -> Ta<f32> {
        let mut N_7282: Ta<f32> = <Ta<f32>>::u();
        let mut x_7283: i64 = 0;
        let mut y_7284: i64 = 0;
        N_7282 = Ta::<f32>::new(((256 * 64) as f64));
        y_7284 = 0;;
        'l1: while (y_7284 < 64) {
            x_7283 = 0;;
            'l2: while (x_7283 < 256) {
                { let t0 = ((y_7284 * 256) + x_7283); let t1 = (((self.f_lat_1107((((x_7283 as f64) / 256.0) * (a_7278 as f64)), (((y_7284 as f64) / 64.0) * (b_7279 as f64)), a_7278, b_7279, sd_7280) * w_7281[0]) + (self.f_lat_1107((((x_7283 as f64) / 128.0) * (a_7278 as f64)), (((y_7284 as f64) / 32.0) * (b_7279 as f64)), (a_7278 * 2), (b_7279 * 2), (sd_7280 + 9)) * w_7281[1])) + (self.f_lat_1107((((x_7283 as f64) / 64.0) * (a_7278 as f64)), (((y_7284 as f64) / 16.0) * (b_7279 as f64)), (a_7278 * 4), (b_7279 * 4), (sd_7280 + 23)) * w_7281[2])); N_7282.set(t0, t1); };
                x_7283 = x_7283 + 1;
            }
            y_7284 = y_7284 + 1;
        }
        return N_7282.clone();
    }

    fn f_hsh_615_1(&self, n_4044: i64) -> f64 {
        let mut n_2_9444: f64 = f64::NAN;
        n_2_9444 = (m::sin((((n_4044 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9444 - (i64f(m::floor(n_2_9444)) as f64));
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
        let mut xf_2_9445: f64 = f64::NAN;
        let mut yf_2_9446: f64 = f64::NAN;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9445 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9446 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_1((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_1(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_1((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_1(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9445)) + ((c_4053 - a_4051) * yf_2_9446)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9445) * yf_2_9446));
    }

    fn f_smooth01_150_0(&self, p_1385: i64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 as f64) - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_1(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_clamp_2_3(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_brink9_1110(&self, x_7295: f64) -> f64 {
        return (if (x_7295 < 91.0) { 99.0 } else { (((64.6 - (14.5 * m::pow(((x_7295 - 91.0) / 37.0), 0.62))) + (0.7 * m::sin((x_7295 * 0.42)))) + (0.5 * m::sin(((x_7295 * 0.9) + 1.0)))) });
    }

    fn f_brink_1112_0(&self, x_7297: i64) -> f64 {
        let l_g_BR9_7145 = self.g_BR9_7145.sl();
        return (if (((x_7297 >= 0) && (x_7297 < 160)) && (x_7297 == x_7297)) { l_g_BR9_7145.get(x_7297) } else { self.f_brink9_1110((x_7297 as f64)) });
    }

    fn f_bayer_32(&self, x_474: i64, y_475: i64) -> f64 {
        return ((self.g_BAY_44.get((i32i(i32i(i32i((i32i(y_475) & i32i(3))) << (2 & 31))) | i32i((i32i(x_474) & i32i(3))))) + 0.5) / 16.0);
    }

    fn f_wfbm_617(&self, x_4055: f64, y_4056: f64) -> f64 {
        return (((self.f_wnoise_616(x_4055, y_4056) * 0.55) + (self.f_wnoise_616(((x_4055 * 2.1) + 5.2), ((y_4056 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_616(((x_4055 * 4.3) + 9.1), ((y_4056 * 4.3) + 3.7)) * 0.15));
    }

    fn f_limb_1123(&self, P_7389: &Arr<[f64; 3]>, M_7384: &Ta<i8>) {
        let mut i_7390: i64 = 0;
        let mut u_7391: f64 = f64::NAN;
        let mut A_7392: [f64; 3] = <[f64; 3]>::u();
        let mut B_7393: [f64; 3] = <[f64; 3]>::u();
        let mut X_7394: f64 = f64::NAN;
        let mut Y_7395: f64 = f64::NAN;
        let mut r_7396: f64 = f64::NAN;
        let mut x_7397: i64 = 0;
        let mut y_7398: i64 = 0;
        let mut d_7399: f64 = f64::NAN;
        i_7390 = 0;;
        'l1: while (i_7390 < (P_7389.len() - 1)) {
            A_7392 = P_7389.get(i_7390);;
            B_7393 = P_7389.get((i_7390 + 1));;
            u_7391 = 0.0;;
            'l2: while (u_7391 <= 1.0) {
                X_7394 = (A_7392[0] + ((B_7393[0] - A_7392[0]) * u_7391));;
                Y_7395 = (A_7392[1] + ((B_7393[1] - A_7392[1]) * u_7391));;
                r_7396 = (A_7392[2] + ((B_7393[2] - A_7392[2]) * u_7391));;
                y_7398 = i64f(m::floor((Y_7395 - r_7396)));;
                'l3: while ((y_7398 as f64) <= (Y_7395 + r_7396)) {
                    x_7397 = i64f(m::floor(((X_7394 - r_7396) - 1.0)));;
                    'l4: while ((x_7397 as f64) <= ((X_7394 + r_7396) + 1.0)) {
                        'c4: {
                            if ((((y_7398 < 0) || (y_7398 >= 62)) || (x_7397 < 68)) || (x_7397 >= 128)) {
                                break 'c4;
                            }
                            d_7399 = (((x_7397 as f64) - X_7394) / m::max(0.5, r_7396));;
                            if ((m::abs(d_7399) > 1.0) || (m::abs(((y_7398 as f64) - Y_7395)) > m::max(0.5, (r_7396 * 0.6)))) {
                                break 'c4;
                            }
                            { let t0 = (((y_7398 * 60) + x_7397) - 68); let t1 = (8 + self.f_clamp_2_3(i64f(m::floor(((2.5 - (d_7399 * 1.9)) + ((self.f_wnoise_616((((x_7397 as f64) * 0.55) + 3.0), ((y_7398 as f64) * 0.16)) - 0.5) * 2.4)))), 0, 4)); M_7384.seti(t0, t1); };
                        }
                        x_7397 = x_7397 + 1;
                    }
                    y_7398 = y_7398 + 1;
                }
                u_7391 = (u_7391 + 0.04);;
            }
            i_7390 = i_7390 + 1;
        }
    }

    fn f_tree__1122(&self) {
        let mut x_7373: i64 = 0;
        let mut y_7374: i64 = 0;
        let mut i_7375: i64 = 0;
        let mut L_7376: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut a_7377: f64 = f64::NAN;
        let mut b_7378: f64 = f64::NAN;
        let mut d_7379: f64 = f64::NAN;
        let mut q_7380: i64 = 0;
        let mut n_7381: f64 = f64::NAN;
        let mut v_7382: f64 = f64::NAN;
        let mut t_7383: f64 = f64::NAN;
        let mut M_7384: Ta<i8> = <Ta<i8>>::u();
        let mut F_7385: Ta<f32> = <Ta<f32>>::u();
        let mut C__7386: Ta<f32> = <Ta<f32>>::u();
        let mut T_7387: Ta<f32> = <Ta<f32>>::u();
        let mut y_2_10519: i64 = 0;
        let mut x_3_10521: i64 = 0;
        let mut i_3_10523: i64 = 0;
        let mut n_3_10527: i64 = 0;
        let mut a_3_10530: i64 = 0;
        let mut b_3_10532: bool = false;
        M_7384 = { let t0 = self.g_G_7134.get(); let t1 = (Ta::<i8>::new(((60 * 62) as f64))).fill(-1.0, f64::NAN, f64::NAN); t0.tm_.set(t1.clone()); t1 };
        F_7385 = { let t2 = self.g_G_7134.get(); let t3 = Ta::<f32>::new(((60 * 62) as f64)); t2.fx_.set(t3.clone()); t3 };
        C__7386 = { let t4 = self.g_G_7134.get(); let t5 = Ta::<f32>::new(((60 * 62) as f64)); t4.cp_.set(t5.clone()); t5 };
        T_7387 = { let t6 = self.g_G_7134.get(); let t7 = (Ta::<f32>::new(((60 * 62) as f64))).fill(9.0, f64::NAN, f64::NAN); t6.ts_.set(t7.clone()); t7 };
        self.f_limb_1123(&Arr::<[f64; 3]>::of(vec![[122.0, 58.0, 9.0], [119.0, 53.0, 6.5], [116.0, 45.0, 5.2], [112.0, 36.0, 5.0], [107.0, 28.0, 4.6], [103.0, 22.0, 3.6]]), &M_7384);
        self.f_limb_1123(&Arr::<[f64; 3]>::of(vec![[104.0, 24.0, 3.4], [97.0, 17.0, 2.6], [90.0, 13.0, 1.7], [81.0, 11.0, 1.0]]), &M_7384);
        self.f_limb_1123(&Arr::<[f64; 3]>::of(vec![[106.0, 26.0, 3.2], [108.0, 16.0, 2.4], [112.0, 8.0, 1.6]]), &M_7384);
        self.f_limb_1123(&Arr::<[f64; 3]>::of(vec![[113.0, 38.0, 3.0], [120.0, 28.0, 2.4], [127.0, 22.0, 2.0]]), &M_7384);
        self.f_limb_1123(&Arr::<[f64; 3]>::of(vec![[98.0, 18.0, 1.6], [92.0, 21.0, 1.1], [86.0, 21.0, 0.7]]), &M_7384);
        self.f_limb_1123(&Arr::<[f64; 3]>::of(vec![[114.0, 57.0, 2.4], [108.0, 59.4, 1.4], [103.0, 60.0, 0.8]]), &M_7384);
        L_7376 = Arr::<[f64; 4]>::of(vec![[90.0, 6.0, 13.0, 5.0], [81.0, 12.0, 7.5, 3.0], [106.0, 5.0, 14.0, 7.0], [121.0, 9.0, 12.0, 8.0], [86.0, 20.0, 6.0, 2.4], [122.0, 21.0, 9.0, 4.5], [100.0, 13.0, 7.0, 3.0]]);;
        y_7374 = 0;;
        'l1: while (y_7374 < 62) {
            x_7373 = 68;;
            'l2: while (x_7373 < 128) {
                i_7375 = (((y_7374 * 60) + x_7373) - 68);;
                v_7382 = -9.0;;
                t_7383 = 0.0;;
                n_7381 = (((self.f_wnoise_616(((x_7373 as f64) * 0.34), (((y_7374 as f64) * 0.5) + 40.0)) - 0.5) * 1.1) + ((self.f_wnoise_616((((x_7373 as f64) * 0.8) + 9.0), ((y_7374 as f64) * 1.1)) - 0.5) * 0.5));;
                q_7380 = 0;;
                'l3: while (q_7380 < L_7376.len()) {
                    a_7377 = (((x_7373 as f64) - L_7376.at(q_7380)[0]) / L_7376.at(q_7380)[2]);;
                    b_7378 = (((y_7374 as f64) - L_7376.at(q_7380)[1]) / L_7376.at(q_7380)[3]);;
                    d_7379 = ((1.0 - ((a_7377 * a_7377) + (b_7378 * b_7378))) + n_7381);;
                    if (d_7379 > v_7382) {
                        v_7382 = d_7379;;
                        t_7383 = (((-b_7378) * 0.34) - (a_7377 * 0.22));;
                    }
                    q_7380 = q_7380 + 1;
                }
                if (v_7382 > 0.12) {
                    { let t8 = i_7375; let t9 = self.f_clamp_2_3(i64f(m::floor(((((0.44 + t_7383) + (n_7381 * 0.42)) + (if (v_7382 < 0.4) { 0.06 } else { 0.0 })) * 5.0))), 0, 4); M_7384.seti(t8, t9); };
                }
                { let t10 = i_7375; let t11 = self.f_clamp_2_1(((((if (y_7374 < 34) { 1 } else { 0 }) as f64) * ((((x_7373 - 106).abs() as f64) + ((0.max((24 - y_7374)) as f64) * 0.7)) - 6.0)) / 24.0), 0, 1.15); F_7385.set(t10, t11); };
                { let t12 = i_7375; let t13 = (self.f_wnoise_616(((x_7373 as f64) * 0.22), (((y_7374 as f64) * 0.3) + 11.0)) * 6.28); C__7386.set(t12, t13); };
                x_7373 = x_7373 + 1;
            }
            y_7374 = y_7374 + 1;
        }
        y_2_10519 = 0;;
        'l4: while (y_2_10519 < 62) {
            x_3_10521 = 0;;
            'l5: while (x_3_10521 < 60) {
                'c5: {
                    i_3_10523 = ((y_2_10519 * 60) + x_3_10521);;
                    if (M_7384.geti(i_3_10523) < 0) {
                        break 'c5;
                    }
                    n_3_10527 = 0;;
                    a_3_10530 = 1;;
                    'l6: while (a_3_10530 < 5) {
                        if ((((y_2_10519 - a_3_10530) < 0) && ((x_3_10521 + 68) > 96)) || (((y_2_10519 - a_3_10530) >= 0) && (M_7384.geti((i_3_10523 - (a_3_10530 * 60))) >= 0))) {
                            n_3_10527 = n_3_10527 + 1;
                        } else {
                            break 'l6;
                        }
                        a_3_10530 = a_3_10530 + 1;
                    }
                    b_3_10532 = (if (x_3_10521 != 0) { (M_7384.geti((i_3_10523 - 1)) < 0) } else { false });;
                    if (M_7384.geti(i_3_10523) < 5) {
                        { let t14 = i_3_10523; let t15 = ((0.2 + ((n_3_10527 as f64) * 0.24)) + (0.5 * self.f_wnoise_616(((x_3_10521 as f64) * 0.3), (((y_2_10519 as f64) * 0.4) + 60.0)))); T_7387.set(t14, t15); };
                        if (b_3_10532 || (((x_3_10521 != 0) && (M_7384.geti((i_3_10523 + 60)) < 0)) && ((x_3_10521 + 68) < 100))) {
                            { let t16 = i_3_10523; let t17 = M_7384.geti(t16); let t18 = (t17 + 16); M_7384.seti(t16, t18);  };
                        }
                    } else {
                        T_7387.set(i_3_10523, (if (n_3_10527 < 1) { 0.35 } else { (if b_3_10532 { 0.6 } else { 9.0 }) }));;
                        if b_3_10532 {
                            { let t19 = i_3_10523; let t20 = M_7384.geti(t19); let t21 = (t20 + 16); M_7384.seti(t19, t21);  };
                        }
                    }
                }
                x_3_10521 = x_3_10521 + 1;
            }
            y_2_10519 = y_2_10519 + 1;
        }
        self.g_G_7134.r().roots_.set(Arr::<[f64; 3]>::of(vec![[101.0, 24.0, 17.0], [97.0, 20.0, 13.0], [93.0, 17.0, 9.0], [104.0, 28.0, 9.0], [121.0, 30.0, 12.0]]));;
    }

    fn f_build_1113(&self) {
        let mut x_7299: i64 = 0;
        let mut y_7300: i64 = 0;
        let mut i_7301: i64 = 0;
        let mut n_7302: i64 = 0;
        let mut m_7303: i64 = 0;
        let mut v_7304: f64 = f64::NAN;
        let mut z_7305: f64 = f64::NAN;
        let mut a_7306: f64 = f64::NAN;
        let mut b_7307: f64 = f64::NAN;
        let mut d_7308: f64 = f64::NAN;
        let mut j_7309: i64 = 0;
        let mut q_7310: Arr<f64> = <Arr<f64>>::u();
        let mut c_7311: i64 = 0;
        let mut w_7312: f64 = f64::NAN;
        let mut p_7313: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut best_7314: f64 = f64::NAN;
        let mut bw_7315: f64 = f64::NAN;
        let mut sc_7316: f64 = f64::NAN;
        let mut asp_7317: f64 = f64::NAN;
        let mut nz_7318: f64 = f64::NAN;
        let mut n2_7319: f64 = f64::NAN;
        let mut SMP_7320: Arr<Arr<Arr<f64>>> = <Arr<Arr<Arr<f64>>>>::u();
        let mut HX_7321: i64 = 0;
        let mut gfl_7322: Ta<f32> = <Ta<f32>>::u();
        let mut gvh_7323: Ta<f32> = <Ta<f32>>::u();
        let mut gsf_7324: Ta<f32> = <Ta<f32>>::u();
        let mut gst_7325: Ta<f32> = <Ta<f32>>::u();
        let mut L0_7326: f64 = f64::NAN;
        let mut L1_7327: f64 = f64::NAN;
        let mut L2_7328: f64 = f64::NAN;
        let mut sn_7329: f64 = f64::NAN;
        let mut fl_7330: f64 = f64::NAN;
        let mut hi_7331: f64 = f64::NAN;
        let mut sm_7332: f64 = f64::NAN;
        let mut sf_7333: f64 = f64::NAN;
        let mut st_7334: f64 = f64::NAN;
        let mut bd_7335: f64 = f64::NAN;
        let mut bi_7336: Arr<f64> = <Arr<f64>>::u();
        let mut bt_7337: i64 = 0;
        let mut beam_7338: f64 = f64::NAN;
        let mut mb_7339: f64 = f64::NAN;
        let mut y_2_10427: i64 = 0;
        let mut y_3_10428: i64 = 0;
        let mut y_4_10429: i64 = 0;
        let mut x_3_10431: i64 = 0;
        let mut x_4_10432: i64 = 0;
        let mut x_5_10433: i64 = 0;
        let mut x_6_10434: i64 = 0;
        let mut i_3_10436: i64 = 0;
        let mut i_4_10437: i64 = 0;
        let mut i_5_10438: i64 = 0;
        let mut sc_3_10440: f64 = f64::NAN;
        let mut n_2_10447: i64 = 0;
        let mut n_4_10449: i64 = 0;
        let mut n_5_10450: i64 = 0;
        let mut n_6_10451: i64 = 0;
        let mut j_3_10457: i64 = 0;
        let mut q_3_10459: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_10460: [f64; 5] = <[f64; 5]>::u();
        let mut q_5_10461: f64 = f64::NAN;
        let mut a_3_10463: f64 = f64::NAN;
        let mut a_4_10464: f64 = f64::NAN;
        let mut a_5_10465: f64 = f64::NAN;
        let mut a_6_10466: f64 = f64::NAN;
        let mut a_7_10467: f64 = f64::NAN;
        let mut a_8_10468: f64 = f64::NAN;
        let mut a_9_10469: f64 = f64::NAN;
        let mut a_10_10470: f64 = f64::NAN;
        let mut a_11_10471: f64 = f64::NAN;
        let mut a_12_10472: f64 = f64::NAN;
        let mut a_13_10473: f64 = f64::NAN;
        let mut a_14_10474: f64 = f64::NAN;
        let mut a_15_10475: f64 = f64::NAN;
        let mut a_16_10476: f64 = f64::NAN;
        let mut b_3_10478: Arr<f64> = <Arr<f64>>::u();
        let mut b_4_10479: f64 = f64::NAN;
        let mut b_5_10480: f64 = f64::NAN;
        let mut b_6_10481: f64 = f64::NAN;
        let mut b_7_10482: f64 = f64::NAN;
        let mut b_8_10483: f64 = f64::NAN;
        let mut b_9_10484: f64 = f64::NAN;
        let mut d_3_10486: f64 = f64::NAN;
        let mut d_4_10487: f64 = f64::NAN;
        let mut d_5_10488: i64 = 0;
        let mut d_6_10489: f64 = f64::NAN;
        let mut d_7_10490: f64 = f64::NAN;
        let mut d_8_10491: f64 = f64::NAN;
        let mut d_9_10492: f64 = f64::NAN;
        let mut c_3_10494: bool = false;
        let mut nz_3_10497: f64 = f64::NAN;
        let mut n2_3_10499: f64 = f64::NAN;
        let mut fl_2_10500: f64 = f64::NAN;
        let mut fl_4_10502: f64 = f64::NAN;
        let mut m_3_10504: i64 = 0;
        SMP_7320 = Arr::<Arr<Arr<f64>>>::of(vec![]);
        HX_7321 = 78;
        self.g_G_7134.set({ let t0: Ta<u8> = Ta::<u8>::new(8192.0); let t1: Ta<u8> = Ta::<u8>::new(8192.0); let t2: Ta<f32> = self.f_f_1114(1.0); let t3: Ta<f32> = self.f_f_1114(9.0); let t4: Ta<f32> = self.f_f_1114(9.0); let t5: Ta<f32> = self.f_f_1114(9.0); let t6: Ta<f32> = self.f_f_1114(9.0); let t7: Ta<f32> = <Ta<f32>>::u(); let t8: Ta<f32> = self.f_f_1114(9.0); let t9: Ta<f32> = self.f_f_1114(f64::NAN); let t10: Arr<Ta<f32>> = Arr::<Ta<f32>>::of(vec![self.f_f_1114(f64::NAN), self.f_f_1114(f64::NAN), self.f_f_1114(f64::NAN)]); let t11: Ta<f32> = self.f_tile_1108(16, 8, 3, [0.55, 0.29, 0.16]); let t12: Ta<f32> = self.f_tile_1108(5, 12, 71, [0.55, 0.29, 0.16]); let t13: Ta<f32> = self.f_tile_1108(32, 16, 31, [0.7, 0.3, 0.0]); let t14: Ta<f32> = self.f_f_1114(f64::NAN); let t15: Ta<f32> = self.f_f_1114(f64::NAN); let t16: Ta<f32> = self.f_f_1114(f64::NAN); let t17: Ta<f32> = self.f_f_1114(1.0); let t18: Ta<f32> = self.f_f_1114(f64::NAN); let t19: Ta<f32> = self.f_f_1114(f64::NAN); let t20: Arr<f64> = Arr::<f64>::of(vec![]); let t21: Arr<f64> = Arr::<f64>::of(vec![]); let t22: Ta<u8> = Ta::<u8>::new(8192.0); let t23: Ta<f32> = self.f_f_1114(f64::NAN); let t24: Ta<f32> = self.f_f_1114(f64::NAN); let t25: Ta<f32> = self.f_f_1114(f64::NAN); let t26: Arr<R<S22>> = Arr::<R<S22>>::of(vec![]); let t27: Arr<R<S22>> = Arr::<R<S22>>::of(vec![]); let t28: Arr<[f64; 2]> = Arr::<[f64; 2]>::of(vec![]); R::new(S21 { m_: JC::new(t0), sh_: JC::new(t1), z_: JC::new(t2), sn_: JC::new(t3), ha_: JC::new(t4), sl_: JC::new(t5), fl_: JC::new(t6), fb_: JC::new(t7), pd_: JC::new(t8), hi_: JC::new(t9), L_: JC::new(t10), nb_: JC::new(t11), st_: JC::new(t12), wn_: JC::new(t13), tx_: JC::new(t14), ty_: JC::new(t15), lr_: JC::new(t16), da_: JC::new(t17), zo_: JC::new(t18), sea_: JC::new(t19), rv_: JC::new(t20), bed_: JC::new(t21), wm_: JC::new(t22), p1_: JC::new(t23), p2_: JC::new(t24), p3_: JC::new(t25), tips_: JC::new(t26), blades_: JC::new(t27), brk_: JC::new(t28), tm_: JC::new(<Ta<i8>>::u()), fx_: JC::new(<Ta<f32>>::u()), cp_: JC::new(<Ta<f32>>::u()), ts_: JC::new(<Ta<f32>>::u()), roots_: JC::new(<Arr<[f64; 3]>>::u()) }) });;
        self.g_CHN_7142.clone().for_each(|b0_: R<S23>, b1_: i64| { let mut c_7342: R<S23> = b0_;         let mut s_7343: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut L_7344: f64 = f64::NAN;
        let mut x0_7345: f64 = f64::NAN;
        let mut y0_7346: f64 = f64::NAN;
        let mut u_7347: f64 = f64::NAN;
        let mut i_7348: i64 = 0;
        let mut a_7349: f64 = f64::NAN;
        let mut b_7350: f64 = f64::NAN;
        let mut o_7351: Arr<f64> = <Arr<f64>>::u();
        let mut d_7352: f64 = f64::NAN;
        let mut off_7353: f64 = f64::NAN;
        let mut A_7354: [f64; 3] = <[f64; 3]>::u();
        let mut B_7355: [f64; 3] = <[f64; 3]>::u();
        let mut D_7356: [f64; 3] = <[f64; 3]>::u();
        let mut E_7357: [f64; 3] = <[f64; 3]>::u();
        s_7343 = Arr::<Arr<f64>>::of(vec![]);
        L_7344 = 0.0;
        off_7353 = 0.0;
        i_7348 = 0;;
        'l1: while (i_7348 < (c_7342.p_.r().len() - 1)) {
            A_7354 = c_7342.p_.r().get(0.max((i_7348 - 1)));
            B_7355 = c_7342.p_.r().get(i_7348);
            D_7356 = c_7342.p_.r().get((i_7348 + 1));
            E_7357 = c_7342.p_.r().get((c_7342.p_.r().len() - 1).min((i_7348 + 2)));
            u_7347 = 0.0;;
            'l2: while (u_7347 < 1.0) {
                o_7351 = Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> f64 { let mut h_7358: f64 = b0_;         return (0.5 * ((((2.0 * vgf(&B_7355, h_7358)) + ((vgf(&D_7356, h_7358) - vgf(&A_7354, h_7358)) * u_7347)) + ((((((2.0 * vgf(&A_7354, h_7358)) - (5.0 * vgf(&B_7355, h_7358))) + (4.0 * vgf(&D_7356, h_7358))) - vgf(&E_7357, h_7358)) * u_7347) * u_7347)) + (((((((3.0 * vgf(&B_7355, h_7358)) - vgf(&A_7354, h_7358)) - (3.0 * vgf(&D_7356, h_7358))) + vgf(&E_7357, h_7358)) * u_7347) * u_7347) * u_7347)));
 });;
                if (s_7343.len() != 0) {
                    d_7352 = m::max(0.0, ((o_7351.get(1) - 20.0) / 38.0));;
                    L_7344 = (L_7344 + (m::sqrt((((o_7351.get(0) - x0_7345) * (o_7351.get(0) - x0_7345)) + (((o_7351.get(1) - y0_7346) * (o_7351.get(1) - y0_7346)) * 4.0))) / (0.35 + (0.65 * d_7352))));;
                }
                x0_7345 = o_7351.get(0);;
                y0_7346 = o_7351.get(1);;
                let _ = s_7343.push(Arr::<f64>::of(vec![x0_7345, y0_7346, m::max(1.0, o_7351.get(2)), L_7344]));
                u_7347 = (u_7347 + 0.04);;
            }
            i_7348 = i_7348 + 1;
        }
        if !(c_7342.j_.get().is_nan()) {
            d_7352 = 1000000000.0;;
            (SMP_7320.getf(c_7342.j_.get())).for_each(|b0_: Arr<f64>, b1_: i64| { let mut q_7359: Arr<f64> = b0_;         a_7349 = (q_7359.get(0) - s_7343.at(0).get(0));;
        b_7350 = ((q_7359.get(1) - s_7343.at(0).get(1)) * 2.0);;
        if (((a_7349 * a_7349) + (b_7350 * b_7350)) < d_7352) {
            d_7352 = ((a_7349 * a_7349) + (b_7350 * b_7350));;
            off_7353 = q_7359.get(3);;
        }
 });
            s_7343.clone().for_each(|b0_: Arr<f64>, b1_: i64| { let mut q_7360: Arr<f64> = b0_;         {  let t29 = q_7360.get(3); let t30 = (t29 + off_7353); q_7360.set(3, t30);  };
 });
        }
        if !(c_7342.e_.get().is_nan()) {
            d_7352 = 1000000000.0;;
            o_7351 = s_7343.get((s_7343.len() - 1));;
            (SMP_7320.getf(c_7342.e_.get())).for_each(|b0_: Arr<f64>, b1_: i64| { let mut q_7361: Arr<f64> = b0_;         a_7349 = (q_7361.get(0) - o_7351.get(0));;
        b_7350 = ((q_7361.get(1) - o_7351.get(1)) * 2.0);;
        if (((a_7349 * a_7349) + (b_7350 * b_7350)) < d_7352) {
            d_7352 = ((a_7349 * a_7349) + (b_7350 * b_7350));;
            off_7353 = q_7361.get(3);;
        }
 });
            L_7344 = o_7351.get(3);;
            s_7343.clone().for_each(|b0_: Arr<f64>, b1_: i64| { let mut q_7362: Arr<f64> = b0_;         {  let t31 = q_7362.get(3); let t32 = (t31 + (off_7353 - L_7344)); q_7362.set(3, t32);  };
 });
        }
        let _ = SMP_7320.push(s_7343.clone());
 });
        gfl_7322 = Ta::<f32>::new(((128 * HX_7321) as f64));;
        gvh_7323 = Ta::<f32>::new(((128 * HX_7321) as f64));;
        gsf_7324 = Ta::<f32>::new(((128 * HX_7321) as f64));;
        gst_7325 = Ta::<f32>::new(((128 * HX_7321) as f64));;
        y_7300 = 22;;
        'l3: while (y_7300 < HX_7321) {
            x_7299 = 0;;
            'l4: while (x_7299 < 128) {
                i_7301 = ((y_7300 * 128) + x_7299);;
                sc_7316 = m::max(0.1, (((y_7300 - 20) as f64) / 38.0));;
                asp_7317 = (1.0 / (0.36 + (0.64 * sc_7316)));;
                sm_7332 = 1e-9;
                sf_7333 = 0.0;
                st_7334 = 0.0;
                best_7314 = 99.0;;
                bw_7315 = 1.0;;
                n_7302 = 0;;
                'l5: while (n_7302 < SMP_7320.len()) {
                    bd_7335 = 1000000000.0;
                    bi_7336 = <Arr<f64>>::u();
                    bt_7337 = 0;
                    p_7313 = SMP_7320.get(n_7302);;
                    j_7309 = 0;;
                    'l6: while (j_7309 < p_7313.len()) {
                        q_7310 = p_7313.get(j_7309);;
                        a_7306 = ((x_7299 as f64) - q_7310.get(0));;
                        b_7307 = (((y_7300 as f64) - q_7310.get(1)) * asp_7317);;
                        d_7308 = (((a_7306 * a_7306) + (b_7307 * b_7307)) / (q_7310.get(2) * q_7310.get(2)));;
                        if (d_7308 < bd_7335) {
                            bd_7335 = d_7308;;
                            bi_7336 = q_7310.clone();;
                            bt_7337 = j_7309;;
                        }
                        j_7309 = j_7309 + 1;
                    }
                    d_3_10486 = m::sqrt(bd_7335);;
                    q_3_10459 = p_7313.get((p_7313.len() - 1).min((bt_7337 + 1)));;
                    b_3_10478 = p_7313.get(0.max((bt_7337 - 1)));;
                    c_7311 = (if (((((q_3_10459.get(0) - b_3_10478.get(0)) * ((y_7300 as f64) - bi_7336.get(1))) * asp_7317) - (((q_3_10459.get(1) - b_3_10478.get(1)) * asp_7317) * ((x_7299 as f64) - bi_7336.get(0)))) > 0.0) { 1 } else { (-1) });;
                    w_7312 = m::exp(((-d_3_10486) * 5.0));;
                    sm_7332 = (sm_7332 + w_7312);;
                    sf_7333 = (sf_7333 + (w_7312 * bi_7336.get(3)));;
                    st_7334 = (st_7334 + ((((w_7312 * (c_7311 as f64)) * d_3_10486) * bi_7336.get(2)) / m::pow(sc_7316, 0.35)));;
                    if (d_3_10486 < best_7314) {
                        best_7314 = d_3_10486;;
                        bw_7315 = bi_7336.get(2);;
                    }
                    n_7302 = n_7302 + 1;
                }
                sf_7333 = (sf_7333 / sm_7332);;
                st_7334 = (st_7334 / sm_7332);;
                nz_7318 = (self.f_wnoise_616(((((x_7299 as f64) * 0.13) / (0.4 + (0.6 * sc_7316))) + 3.0), ((y_7300 as f64) * 0.42)) - 0.5);;
                n2_7319 = (self.f_wnoise_616(((x_7299 as f64) * 0.4), (((y_7300 as f64) * 0.8) + 7.0)) - 0.5);;
                best_7314 = (best_7314 + (nz_7318 * 0.13));;
                fl_7330 = (if (best_7314 < 1.0) { (0.06 + (0.44 * m::pow(m::max(0.0, best_7314), 2.2))) } else { ((0.5 + ((((best_7314 - 1.0) * bw_7315) * 0.085) / (0.25 + (0.75 * sc_7316)))) + (nz_7318 * 0.12)) });;
                n_2_10447 = 0;;
                'l7: while (n_2_10447 < self.g_BARS_7143.len()) {
                    q_4_10460 = self.g_BARS_7143.get(n_2_10447);;
                    a_3_10463 = (((x_7299 as f64) - q_4_10460[0]) / q_4_10460[2]);;
                    b_4_10479 = ((((y_7300 as f64) - q_4_10460[1]) + (if (n_2_10447 != 0) { 0.0 } else { (((x_7299 - 60) as f64) * 0.06) })) / q_4_10460[3]);;
                    d_4_10487 = ((1.0 - ((a_3_10463 * a_3_10463) + (b_4_10479 * b_4_10479))) + (nz_7318 * 0.5));;
                    if (d_4_10487 > 0.0) {
                        fl_7330 = m::max(fl_7330, m::min(q_4_10460[4], (0.24 + (d_4_10487 * 1.0))));;
                    }
                    n_2_10447 = n_2_10447 + 1;
                }
                a_4_10464 = (if (y_7300 < 28) { 1.0 } else { self.f_clamp_2_0((((29.6 + (nz_7318 * 2.0)) - (y_7300 as f64)) / 1.6), 0, 1) });;
                if (y_7300 < (22 + 6)) {
                    fl_2_10500 = 0.1;;
                } else {
                    fl_2_10500 = ((fl_7330 * (1.0 - a_4_10464)) + (0.1 * a_4_10464));;
                }
                fl_2_10500 = (fl_2_10500 - ((0.7 * self.f_smooth01_150_0(y_7300, 54.5, 59)) * (1.0 - self.f_smooth01_150_1(x_7299, 78, 90))));;
                if ((fl_2_10500 < 0.12) && (best_7314 < 9.0)) {
                    fl_2_10500 = m::max(fl_2_10500, 0.1);;
                }
                gfl_7322.set(i_7301, m::min(1.5, fl_2_10500));;
                gsf_7324.set(i_7301, sf_7333);;
                gst_7325.set(i_7301, st_7334);;
                if ((fl_2_10500 > 0.72) && (a_4_10464 < 0.3)) {
                    { let t33 = i_7301; let t34 = ((((0.7 + (6.6 * m::pow(self.f_clamp_2_0((sc_7316 - 0.1), 0, 1), 1.25))) * self.f_clamp_2_1((0.22 + ((fl_2_10500 - 0.72) * 1.7)), 0, 1.12)) * (0.72 + (0.5 * self.f_wnoise_616((((x_7299 as f64) * 0.16) + 2.0), ((y_7300 as f64) * 0.2))))) * (0.92 + (0.16 * self.f_hsh_615_0((((x_7299 as f64) * 3.7) + ((i32i(y_7300) >> (2 & 31)) as f64)))))); gvh_7323.set(t33, t34); };
                }
                x_7299 = x_7299 + 1;
            }
            y_7300 = y_7300 + 1;
        }
        y_2_10427 = 13;;
        'l8: while (y_2_10427 < 64) {
            x_3_10431 = 0;;
            'l9: while (x_3_10431 < 128) {
                i_3_10436 = ((y_2_10427 * 128) + x_3_10431);;
                m_7303 = 0;;
                v_7304 = 0.5;;
                z_7305 = 1.0;;
                L0_7326 = 0.92;;
                L1_7327 = 0.2;;
                L2_7328 = 0.4;;
                sn_7329 = 9.0;;
                fl_4_10502 = 9.0;;
                hi_7331 = 0.0;;
                sc_3_10440 = m::max(0.05, (((y_2_10427 - 20) as f64) / 38.0));;
                beam_7338 = m::exp((((-((x_3_10431 - 44).abs())) as f64) / 26.0));
                mb_7339 = m::exp((((-((x_3_10431 - 72).abs())) as f64) / 30.0));
                a_5_10465 = (((21.1 - (1.5 * m::exp((-(m::sq((((x_3_10431 - 14) as f64) / 12.0))))))) - (0.8 * self.f_wnoise_616(((x_3_10431 as f64) * 0.2), 3.0))) + (if (x_3_10431 > 26) { (((x_3_10431 - 26) as f64) * 0.2) } else { 0.0 }));;
                if (((y_2_10427 as f64) >= a_5_10465) && (y_2_10427 < 22)) {
                    m_7303 = 1;;
                    v_7304 = (if ((y_2_10427 as f64) < (a_5_10465 + 1.0)) { 0.75 } else { 0.4 });;
                    z_7305 = 0.9;;
                    L1_7327 = 0.3;;
                    L2_7328 = 0.3;;
                    sn_7329 = 0.5;;
                }
                if (y_2_10427 >= 22) {
                    fl_4_10502 = gfl_7322.get(i_3_10436);;
                    z_7305 = (0.74 - (((y_2_10427 - 22) as f64) * 0.021));;
                    nz_3_10497 = (self.f_wnoise_616((((x_3_10431 as f64) * 0.09) + 5.0), ((y_2_10427 as f64) * 0.24)) - 0.5);;
                    n2_3_10499 = (self.f_wnoise_616(((x_3_10431 as f64) * 0.4), (((y_2_10427 as f64) * 0.8) + 7.0)) - 0.5);;
                    self.g_G_7134.r().ty_.r().set(i_3_10436, (gsf_7324.get(i_3_10436) * 0.3));;
                    self.g_G_7134.r().tx_.r().set(i_3_10436, ((gst_7325.get(i_3_10436) * 2.2) + 512.0));;
                    a_6_10466 = (gst_7325.get(i_3_10436) * 0.05);;
                    self.g_G_7134.r().lr_.r().set(i_3_10436, ((gsf_7324.get(i_3_10436) + m::min(9.0, ((a_6_10466 * a_6_10466) * 5.0))) + (2.4 * nz_3_10497)));;
                    { let t35 = (self.g_G_7134.r().sea_.get()); let t36 = i_3_10436; let t37 = (if (y_2_10427 < 28) { 1.0 } else { self.f_clamp_2_2(((29.6 - (y_2_10427 as f64)) / 1.6), 0.0, 1.0) }); t35.set(t36, t37); };
                    a_7_10467 = (m::exp((-(m::sq(((((x_3_10431 - 92) as f64) + (((62 - y_2_10427) as f64) * 1.9)) / 15.0))))) * self.f_smooth01_150_1(y_2_10427, 47, 57));;
                    { let t38 = (self.g_G_7134.r().zo_.get()); let t39 = i_3_10436; let t40 = (((self.f_clamp_2_1(((((58 - y_2_10427) as f64) / 27.0) * 2.5), 0, 2.5) + 1.5) - (((0.95 * self.f_clamp_2_0(((fl_4_10502 - 0.16) / 0.3), 0, 1)) * self.f_smooth01_150_2(((x_3_10431 as f64) + (((y_2_10427 - 50) as f64) * 0.5)), 66, 88)) * self.f_smooth01_150_1(y_2_10427, 45, 54))) + ((self.f_wnoise_616((((x_3_10431 as f64) * 0.09) + 4.0), ((y_2_10427 as f64) * 0.2)) - 0.5) * 0.5)); t38.set(t39, t40); };
                    m_7303 = (if (fl_4_10502 < 0.6) { 4 } else { 3 });;
                    v_7304 = ((0.5 + (n2_3_10499 * 0.7)) + ((fl_4_10502 - 0.6) * 0.9));;
                    L1_7327 = (0.05 + (0.34 * beam_7338));;
                    L2_7328 = (0.2 + (0.3 * mb_7339));;
                    sn_7329 = ((0.62 - ((fl_4_10502 - 0.5) * 0.7)) + (n2_3_10499 * 0.2));;
                    n_4_10449 = (HX_7321 - 1).min((y_2_10427 + 9));;
                    'l10: while (n_4_10449 >= y_2_10427) {
                        a_8_10468 = gvh_7323.get(((n_4_10449 * 128) + x_3_10431));;
                        if ((a_8_10468 > 0.4) && (((n_4_10449 as f64) - a_8_10468) < ((y_2_10427 as f64) - 0.35))) {
                            d_5_10488 = (n_4_10449 - y_2_10427);;
                            b_5_10480 = (if (a_8_10468 <= 1.0) { 1.0 } else { ((d_5_10488 as f64) / a_8_10468) });;
                            c_3_10494 = ((((n_4_10449 + 1) < HX_7321) && (gvh_7323.get((((n_4_10449 + 1) * 128) + x_3_10431)) > 0.4)) && !(((n_4_10449 - 1) >= y_2_10427) && false));;
                            q_5_10461 = gfl_7322.get(((n_4_10449 * 128) + x_3_10431));;
                            fl_4_10502 = m::max(gfl_7322.get(i_3_10436), ((q_5_10461 + 0.05) + (0.2 * b_5_10480)));;
                            hi_7331 = (0.25 + (0.5 * b_5_10480));;
                            if ((c_3_10494 && ((d_5_10488 as f64) < 1.2)) || (a_8_10468 <= 1.2)) {
                                m_7303 = 5;;
                                v_7304 = (((0.58 + (nz_3_10497 * 0.55)) + ((self.f_hsh_615_0((((x_3_10431 as f64) * 2.9) + (((i32i(y_2_10427) >> (2 & 31)) * 5) as f64))) - 0.5) * 0.3)) + (0.12 * ((1 - self.f_clamp_2_3(d_5_10488, 0, 1)) as f64)));;
                                L1_7327 = (0.24 + (0.34 * beam_7338));;
                                L2_7328 = (0.46 + (0.3 * mb_7339));;
                                sn_7329 = (0.27 + (0.52 * self.f_wnoise_616(((x_3_10431 as f64) * 0.3), ((y_2_10427 as f64) * 0.9))));;
                            } else {
                                m_7303 = 7;;
                                v_7304 = ((0.06 + (b_5_10480 * 0.7)) + ((self.f_hsh_615_0(((x_3_10431 as f64) * 5.1)) - 0.5) * 0.36));;
                                L1_7327 = ((0.03 + ((0.22 * b_5_10480) * b_5_10480)) + (if (b_5_10480 > 0.8) { (0.4 * beam_7338) } else { 0.0 }));;
                                L2_7328 = (0.1 + (0.4 * b_5_10480));;
                                sn_7329 = ((1.4 - (0.62 * b_5_10480)) + (n2_3_10499 * 0.2));;
                            }
                            break 'l10;
                        }
                        n_4_10449 = n_4_10449 - 1;
                    }
                    a_9_10469 = ((y_2_10427 as f64) - self.f_brink_1112_0(x_3_10431));;
                    if (a_9_10469 >= 0.0) {
                        fl_4_10502 = 9.0;;
                        hi_7331 = 0.9;;
                        z_7305 = 0.04;;
                        m_7303 = 6;;
                        v_7304 = ((((0.5 + (nz_3_10497 * 0.8)) + (n2_3_10499 * 0.4)) + (if (a_9_10469 < 1.0) { 0.35 } else { (if (a_9_10469 < 2.0) { 0.12 } else { 0.0 }) })) - (if (x_3_10431 > 104) { 0.16 } else { 0.0 }));;
                        L1_7327 = (if (a_9_10469 < 1.0) { 0.85 } else { (0.14 + (0.24 * self.f_smooth01_150_1((112 - x_3_10431), 0, 22))) });;
                        L2_7328 = (if (a_9_10469 < 1.0) { 0.85 } else { 0.36 });;
                        sn_7329 = (0.24 + (0.4 * self.f_wnoise_616(((x_3_10431 as f64) * 0.25), ((y_2_10427 as f64) * 0.4))));;
                        b_6_10481 = (((x_3_10431 - 107) as f64) / 6.0);;
                        d_6_10489 = (((y_2_10427 as f64) - 61.6) / 1.4);;
                        d_7_10490 = ((b_6_10481 * b_6_10481) + (d_6_10489 * d_6_10489));;
                        if (d_7_10490 < 1.2) {
                            self.g_G_7134.r().pd_.r().set(i_3_10436, (0.45 + (0.4 * d_7_10490)));;
                        }
                        b_7_10482 = (((x_3_10431 - 122) as f64) / 5.0);;
                        d_8_10491 = (((y_2_10427 - 57) as f64) / 1.0);;
                        d_9_10492 = ((b_7_10482 * b_7_10482) + (d_8_10491 * d_8_10491));;
                        if (d_9_10492 < 1.0) {
                            self.g_G_7134.r().pd_.r().set(i_3_10436, (0.62 + (0.3 * d_9_10492)));;
                        }
                    }
                }
                v_7304 = (v_7304 + ((self.f_bayer_32(x_3_10431, y_2_10427) - 0.5) * 0.02));;
                self.g_G_7134.r().m_.r().seti(i_3_10436, m_7303);;
                { let t41 = (self.g_G_7134.r().sh_.get()); let t42 = i_3_10436; let t43 = self.f_clamp_2_3(i64f(m::floor((v_7304 * 5.0))), 0, 4); t41.seti(t42, t43); };
                self.g_G_7134.r().z_.r().set(i_3_10436, (if (m_7303 != 0) { z_7305 } else { 1.0 }));;
                self.g_G_7134.r().sn_.r().set(i_3_10436, sn_7329);;
                self.g_G_7134.r().fl_.r().set(i_3_10436, fl_4_10502);;
                self.g_G_7134.r().hi_.r().set(i_3_10436, hi_7331);;
                { let t44 = (self.g_G_7134.r().L_.r().get(0)); let t45 = i_3_10436; let t46 = self.f_clamp_2_2(L0_7326, 0.0, 1.0); t44.set(t45, t46); };
                { let t47 = (self.g_G_7134.r().L_.r().get(1)); let t48 = i_3_10436; let t49 = self.f_clamp_2_2(L1_7327, 0.0, 1.0); t47.set(t48, t49); };
                { let t50 = (self.g_G_7134.r().L_.r().get(2)); let t51 = i_3_10436; let t52 = self.f_clamp_2_2(L2_7328, 0.0, 1.0); t50.set(t51, t52); };
                if (y_2_10427 >= 22) {
                    a_10_10470 = (m::abs((((x_3_10431 - 44) as f64) + (((y_2_10427 - 22) as f64) * 0.1))) / (5.0 + (((y_2_10427 - 22) as f64) * 0.36)));;
                    self.g_G_7134.r().p1_.r().set(i_3_10436, ((0.7 * m::exp(((-a_10_10470) * a_10_10470))) + (0.5 * m::exp((((-((x_3_10431 - 44).abs())) as f64) / 60.0)))));;
                    a_11_10471 = (m::abs((((x_3_10431 - 72) as f64) + (((y_2_10427 - 22) as f64) * 0.2))) / (4.0 + (((y_2_10427 - 22) as f64) * 0.34)));;
                    self.g_G_7134.r().p2_.r().set(i_3_10436, ((0.8 * m::exp(((-a_11_10471) * a_11_10471))) + (0.34 * m::exp((((-((x_3_10431 - 72).abs())) as f64) / 46.0)))));;
                    a_12_10472 = (((x_3_10431 - 72).abs() as f64) / 30.0);;
                    self.g_G_7134.r().p3_.r().set(i_3_10436, (0.25 + (0.75 * m::exp(((-a_12_10472) * a_12_10472)))));;
                }
                x_3_10431 = x_3_10431 + 1;
            }
            y_2_10427 = y_2_10427 + 1;
        }
        self.g_TRP_7148.clone().for_each(|b0_: [f64; 3], b1_: i64| { let mut q_7363: [f64; 3] = b0_; let mut k_7364: i64 = b1_;         let mut R_7365: Arr<Sym> = <Arr<Sym>>::u();
        let mut h_7366: i64 = 0;
        let mut r_7367: i64 = 0;
        let mut c_7368: i64 = 0;
        let mut ch_7369: Sym = Sym(0);
        let mut X_7370: f64 = f64::NAN;
        let mut Y_7371: i64 = 0;
        let mut i_7372: f64 = f64::NAN;
        R_7365 = self.g_TRE_7147.getf(q_7363[0]);
        h_7366 = R_7365.len();
        r_7367 = 0;;
        'l11: while (r_7367 < h_7366) {
            c_7368 = 0;;
            'l12: while (c_7368 < self.st.len(R_7365.get(r_7367))) {
                'c12: {
                    ch_7369 = self.st.char_at(R_7365.get(r_7367), (c_7368 as f64));;
                    if (ch_7369 == Sym(48)) {
                        break 'c12;
                    }
                    X_7370 = (q_7363[1] + (c_7368 as f64));;
                    Y_7371 = (((i64f(m::round(q_7363[2])) - h_7366) + 1) + r_7367);;
                    if (((X_7370 < 0.0) || (X_7370 >= 128.0)) || (Y_7371 < 13)) {
                        break 'c12;
                    }
                    i_7372 = (((Y_7371 * 128) as f64) + X_7370);;
                    if (self.g_G_7134.r().m_.r().getif(i_7372) == 6) {
                        break 'c12;
                    }
                    self.g_G_7134.r().m_.r().setif(i_7372, 8);;
                    self.g_G_7134.r().fl_.r().setif(i_7372, 9);;
                    self.g_G_7134.r().sh_.r().setf(i_7372, (if (ch_7369 == Sym(118)) { 0.0 } else { self.st.to_num(ch_7369) }));;
                    self.g_G_7134.r().hi_.r().setf(i_7372, (0.62 + ((0.5 * ((h_7366 - r_7367) as f64)) / (h_7366 as f64))));;
                    self.g_G_7134.r().z_.r().setf(i_7372, (0.7 - ((q_7363[2] - 22.0) * 0.021)));;
                    self.g_G_7134.r().sn_.r().setf(i_7372, (if (ch_7369 == Sym(118)) { 9.0 } else { (1.12 - (0.16 * self.st.to_num(ch_7369))) }));;
                    self.g_G_7134.r().L_.r().at(0).setf(i_7372, 0.9);;
                    self.g_G_7134.r().L_.r().at(1).setf(i_7372, (if (ch_7369 == Sym(54)) { 0.8 } else { (if (ch_7369 == Sym(53)) { 0.35 } else { 0.04 }) }));;
                    self.g_G_7134.r().L_.r().at(2).setf(i_7372, (if (ch_7369 == Sym(54)) { 0.9 } else { (if (ch_7369 == Sym(53)) { 0.5 } else { 0.1 }) }));;
                }
                c_7368 = c_7368 + 1;
            }
            r_7367 = r_7367 + 1;
        }
 });
        { let t53 = self.g_G_7134.get(); let t54 = Ta::<f32>::conv(&self.g_G_7134.r().fl_.r()); t53.fb_.set(t54); };
        y_3_10428 = 13;;
        'l13: while (y_3_10428 < 64) {
            x_4_10432 = 0;;
            'l14: while (x_4_10432 < 128) {
                'c14: {
                    i_4_10437 = ((y_3_10428 * 128) + x_4_10432);;
                    m_3_10504 = self.g_G_7134.r().m_.r().geti(i_4_10437);;
                    if (m_3_10504 == 0) {
                        break 'c14;
                    }
                    if ((y_3_10428 >= 22) && (self.g_G_7134.r().fl_.r().get(i_4_10437) < 1.2)) {
                        let _ = self.g_G_7134.r().rv_.r().push((i_4_10437 as f64));
                    }
                    if (((m_3_10504 == 5) || (m_3_10504 == 6)) || (m_3_10504 == 7)) {
                        let _ = self.g_G_7134.r().bed_.r().push((i_4_10437 as f64));
                    }
                    if ((self.g_G_7134.r().sn_.r().get(i_4_10437) < 1.2) && (m_3_10504 > 2)) {
                        self.g_G_7134.r().sl_.r().set(i_4_10437, (0.1 + (self.g_G_7134.r().sn_.r().get(i_4_10437) * 0.8)));;
                        { let t55 = (self.g_G_7134.r().ha_.get()); let t56 = i_4_10437; let t57 = (((0.14 + (0.9 * self.f_wfbm_617(((x_4_10432 as f64) * 0.17), ((y_3_10428 as f64) * 0.5)))) + (0.3 * self.f_hsh_615_0(((((i32i(x_4_10432) >> (1 & 31)) as f64) * 7.1) + (((i32i(y_3_10428) >> (1 & 31)) as f64) * 13.3))))) + (if (m_3_10504 == 7) { 0.3 } else { 0.0 })); t55.set(t56, t57); };
                    }
                    if ((((((m_3_10504 == 5) || (m_3_10504 == 7)) && (y_3_10428 > 38)) && (self.g_G_7134.r().m_.r().geti((i_4_10437 - 128)) != 5)) && (self.g_G_7134.r().m_.r().geti((i_4_10437 - 128)) != 7)) && (self.g_G_7134.r().m_.r().geti((i_4_10437 - 128)) != 8)) {
                        a_13_10473 = self.f_hsh_615_0((((x_4_10432 as f64) * 3.3) + (y_3_10428 as f64)));;
                        if (a_13_10473 > 0.45) {
                            let _ = (self.g_G_7134.r().tips_.get()).push(R::new(S22 { x_: Cell::new((x_4_10432 as f64)), y_: Cell::new((y_3_10428 as f64)), h_: Cell::new((((1.6 + (2.6 * a_13_10473)) * ((y_3_10428 - 26) as f64)) / 30.0)), b_: Cell::new(self.f_hsh_615_0((((x_4_10432 as f64) * 7.7) + (y_3_10428 as f64)))), f_: Cell::new(self.g_G_7134.r().fl_.r().get(i_4_10437)), n_: Cell::new(f64::NAN) }));
                        }
                    } else {
                        if (((((m_3_10504 == 5) && (y_3_10428 > 37)) && ((y_3_10428 % 3) == 0)) && (((x_4_10432 + ((i32f(((y_3_10428 as f64) / 3.0)) & i32i(1)) * 2)) % 4) == 0)) && (self.g_G_7134.r().m_.r().geti((i_4_10437 - 128)) == 5)) {
                            a_14_10474 = self.f_hsh_615_0((((x_4_10432 as f64) * 4.1) + ((y_3_10428 * 3) as f64)));;
                            if (a_14_10474 > 0.5) {
                                let _ = (self.g_G_7134.r().tips_.get()).push(R::new(S22 { x_: Cell::new((x_4_10432 as f64)), y_: Cell::new(((y_3_10428 + 1) as f64)), h_: Cell::new((((1.4 + (2.0 * a_14_10474)) * ((y_3_10428 - 22) as f64)) / 30.0)), b_: Cell::new((self.f_hsh_615_0((((x_4_10432 as f64) * 7.7) + (y_3_10428 as f64))) * 0.9)), f_: Cell::new(self.g_G_7134.r().fl_.r().get(i_4_10437)), n_: Cell::new(f64::NAN) }));
                            }
                        }
                    }
                    if (((self.g_G_7134.r().fl_.r().get(i_4_10437) < 0.7) && (y_3_10428 > 49)) && (y_3_10428 < 58)) {
                        a_15_10475 = ((m::abs((((x_4_10432 - 61) as f64) + (((y_3_10428 as f64) - 53.6) * 1.6))) / 6.0) + (0.25 * self.f_wnoise_616(((x_4_10432 as f64) * 0.5), ((y_3_10428 as f64) * 0.7))));;
                        if (a_15_10475 < 1.1) {
                            let _ = self.g_G_7134.r().brk_.r().push([(i_4_10437 as f64), a_15_10475]);
                        }
                    }
                }
                x_4_10432 = x_4_10432 + 1;
            }
            y_3_10428 = y_3_10428 + 1;
        }
        x_5_10433 = 92;;
        'l15: while (x_5_10433 < 128) {
            n_5_10450 = 0;;
            'l16: while (n_5_10450 < 2) {
                'c16: {
                    b_8_10483 = self.f_hsh_615_0((((x_5_10433 as f64) * 5.3) + ((n_5_10450 * 9) as f64)));;
                    if (b_8_10483 < 0.3) {
                        break 'c16;
                    }
                    let _ = (self.g_G_7134.r().blades_.get()).push({ let t58: f64 = (x_5_10433 as f64); let t59: f64 = ((if (n_5_10450 != 0) { 65 } else { (i64f(m::round(self.f_brink_1112_0(x_5_10433))) + 1) }) as f64); let t60: f64 = (if (n_5_10450 != 0) { (3.0 + (4.0 * b_8_10483)) } else { (1.4 + (2.4 * b_8_10483)) }); let t61: f64 = self.f_hsh_615_0((((x_5_10433 as f64) * 2.9) + ((n_5_10450 * 3) as f64))); let t62: f64 = (n_5_10450 as f64); R::new(S22 { x_: Cell::new(t58), y_: Cell::new(t59), h_: Cell::new(t60), b_: Cell::new(t61), f_: Cell::new(f64::NAN), n_: Cell::new(t62) }) });
                }
                n_5_10450 = n_5_10450 + 1;
            }
            x_5_10433 = x_5_10433 + 1;
        }
        y_4_10429 = (22 + 6);;
        'l17: while (y_4_10429 < 64) {
            x_6_10434 = 0;;
            'l18: while (x_6_10434 < 128) {
                i_5_10438 = ((y_4_10429 * 128) + x_6_10434);;
                j_3_10457 = (if (x_6_10434 < 127) { 1 } else { (-1) });;
                n_6_10451 = (if (y_4_10429 < 63) { 128 } else { (-128) });;
                a_16_10476 = m::max(m::abs((self.g_G_7134.r().tx_.r().get((i_5_10438 + j_3_10457)) - self.g_G_7134.r().tx_.r().get(i_5_10438))), m::abs((self.g_G_7134.r().tx_.r().get((i_5_10438 + n_6_10451)) - self.g_G_7134.r().tx_.r().get(i_5_10438))));;
                b_9_10484 = m::max(m::abs((self.g_G_7134.r().ty_.r().get((i_5_10438 + j_3_10457)) - self.g_G_7134.r().ty_.r().get(i_5_10438))), m::abs((self.g_G_7134.r().ty_.r().get((i_5_10438 + n_6_10451)) - self.g_G_7134.r().ty_.r().get(i_5_10438))));;
                { let t63 = (self.g_G_7134.r().da_.get()); let t64 = i_5_10438; let t65 = self.f_clamp_2_2((1.25 - m::max((a_16_10476 / 9.0), (b_9_10484 / 4.5))), 0.12, 1.0); t63.set(t64, t65); };
                x_6_10434 = x_6_10434 + 1;
            }
            y_4_10429 = y_4_10429 + 1;
        }
        self.f_tree__1122();
    }

    fn f_lampOn_1133_0(&self, sc_7422: Sym, n_7423: i64) -> i64 {
        return { let t0 = { let t1 = { let t2 = n_7423; if (t2 != 0) { t2 } else { ((sc_7422 == Sym(130)) as i64) } }; if (t1 != 0) { t1 } else { ((sc_7422 == Sym(138)) as i64) } }; if (t0 != 0) { t0 } else { ((sc_7422 == Sym(139)) as i64) } };
    }

    fn f_setup_1130(&self, s_7417: &R<S6>, sc_7418: Sym, n_7419: i64) {
        s_7417.first_.set(true);;
        s_7417.wt_.set(R::new(S14 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }));;
        self.g_WX_7127.clone().for_each(|b0_: Sym, b1_: i64| { let mut w_7420: Sym = b0_;         s_7417.wt_.r().ds(w_7420, 1e-12);;
 });
        s_7417.wt_.r().ds(sc_7418, 1.0);;
        s_7417.hw_.set(Ta::<f64>::new(3.0));;
        s_7417.hw_.r().seti(n_7419, 1);;
        s_7417.bow_.set(f64::NAN);;
        s_7417.bi_.set(1e-9);;
        s_7417.g_.set(<NMap<f64>>::of());;
        self.g_UPS_7160.clone().for_each(|b0_: Sym, b1_: i64| { let mut q_7421: Sym = b0_;         s_7417.g_.r().set((q_7421.0 as f64), ({ let t0 = self.g_NUM_7130.dg(sc_7418).dg(q_7421); if tr(t0) { t0 } else { 0.0 } } + 1e-9));;
 });
        s_7417.sc_.set(sc_7418);;
        s_7417.hr_.set((n_7419 as f64));;
        s_7417.ka_.set(99.001);;
        s_7417.kh_.set(99.001);;
        s_7417.gt_.set(0.3);;
        s_7417.wv_.set(1e-9);;
        s_7417.tp_.set(0.5);;
        s_7417.bore_.set(1.001);;
        s_7417.br_.set(1e-9);;
        s_7417.bs_.set(1e-9);;
        s_7417.turn_.set((((if (sc_7418 == Sym(130)) { 1 } else { 0 }) as f64) + 1e-9));;
        s_7417.fld_.set(1e-9);;
        s_7417.ba_.set((0.5 + 1e-9));;
        s_7417.bob_.set(1e-9);;
        s_7417.wp_.set(1e-9);;
        s_7417.dd_.set(1e-9);;
        s_7417.sunx_.set(38.001);;
        {  let t1 = (((if (self.f_lampOn_1133_0(sc_7418, n_7419) != 0) { 1 } else { 0 }) as f64) + 1e-9); s_7417.lm_.set(t1); };
        s_7417.sgp_.set(1e-9);;
    }

    fn f_turned_1134(&self, s_7424: &R<S6>, sc_7425: Sym) {
        if ((((sc_7425 == Sym(133)) || (sc_7425 == Sym(140))) && ((((s_7424.sc_.get() == Sym(132)) || (s_7424.sc_.get() == Sym(138))) || (s_7424.sc_.get() == Sym(141))) || (s_7424.sc_.get() == Sym(142)))) && (s_7424.ka_.get() > 6.0)) {
            s_7424.bow_.set(0.0);;
        } else {
            if ((sc_7425 != Sym(133)) && (sc_7425 != Sym(140))) {
                s_7424.bow_.set(f64::NAN);;
            }
        }
        s_7424.sc_.set(sc_7425);;
        s_7424.ka_.set(1e-9);;
    }

    fn f_ease__1128_0(&self, w_7406: &R<S14>, L_7407: &Arr<Sym>, n_7408: Sym, dt_7409: f64, T_7410: i64) {
        let mut z_7411: i64 = 0;
        let mut t_7412: f64 = f64::NAN;
        let mut i_7413: f64 = f64::NAN;
        if (w_7406.dg(n_7408) >= 1.0) {
            return;
        }
        t_7412 = m::min(1.0, (w_7406.dg(n_7408) + (dt_7409 / (T_7410 as f64))));
        i_7413 = ((1.0 - t_7412) / (1.0 - w_7406.dg(n_7408)));
        z_7411 = 0;;
        'l1: while (z_7411 < L_7407.len()) {
            { let t0 = L_7407.get(z_7411); let t1 = w_7406.dg(t0); let t2 = (t1 * i_7413); w_7406.ds(t0, t2);  };
            z_7411 = z_7411 + 1;
        }
        w_7406.ds(n_7408, t_7412);;
    }

    fn f_ease__1128_1(&self, w_7406: &Ta<f64>, L_7407: [f64; 3], n_7408: i64, dt_7409: f64, T_7410: i64) {
        let mut z_7411: i64 = 0;
        let mut t_7412: f64 = f64::NAN;
        let mut i_7413: f64 = f64::NAN;
        if (w_7406.get(n_7408) >= 1.0) {
            return;
        }
        t_7412 = m::min(1.0, (w_7406.get(n_7408) + (dt_7409 / (T_7410 as f64))));
        i_7413 = ((1.0 - t_7412) / (1.0 - w_7406.get(n_7408)));
        z_7411 = 0;;
        'l1: while (z_7411 < 3) {
            { let t0 = vg(&L_7407, z_7411); let t1 = w_7406.getf(t0); let t2 = (t1 * i_7413); w_7406.setf(t0, t2);  };
            z_7411 = z_7411 + 1;
        }
        w_7406.set(n_7408, t_7412);;
    }

    fn f_sums_1135(&self, s_7426: &R<S6>) {
        let mut i_7427: i64 = 0;
        let mut j_7428: i64 = 0;
        let mut v_7429: f64 = f64::NAN;
        i_7427 = 0;;
        'l1: while (i_7427 < self.g_KEYS_7131.len()) {
            v_7429 = 1e-12;;
            j_7428 = 0;;
            'l2: while (j_7428 < 12) {
                v_7429 = (v_7429 + (self.g_NV_7161.at(j_7428).get(i_7427) * s_7426.wt_.r().dg(self.g_WX_7127.get(j_7428))));;
                j_7428 = j_7428 + 1;
            }
            self.g_P_7154.ds(self.g_KEYS_7131.get(i_7427), v_7429);;
            i_7427 = i_7427 + 1;
        }
    }

    fn f_ground_1136(&self, s_7430: &R<S6>, sc_7431: Sym, dt_7432: f64) {
        let mut i_7433: i64 = 0;
        let mut q_7434: Sym = Sym(0);
        let mut v_7435: f64 = f64::NAN;
        let mut t_7436: f64 = f64::NAN;
        i_7433 = 0;;
        'l1: while (i_7433 < self.g_UPS_7160.len()) {
            q_7434 = self.g_UPS_7160.get(i_7433);;
            v_7435 = s_7430.g_.r().get((q_7434.0 as f64));;
            t_7436 = { let t0 = self.g_NUM_7130.dg(sc_7431).dg(q_7434); if tr(t0) { t0 } else { 0.0 } };;
            if ((s_7430.ka_.get() > ((if (q_7434 == Sym(143)) { 2 } else { 4 }) as f64)) || ((v_7435 > t_7436) && (s_7430.ka_.get() > 2.0))) {
                v_7435 = (if (v_7435 < t_7436) { m::min(t_7436, (v_7435 + (dt_7432 / self.g_UP_7158.dg(q_7434)))) } else { m::max(t_7436, (v_7435 - (dt_7432 / self.g_UP_7158.dg(q_7434)))) });;
            }
            { let t1 = s_7430.g_.get(); let t2 = q_7434; let t3 = { let t4 = q_7434; let t5 = v_7435; self.g_P_7154.ds(t4, t5); t5 }; t1.set((t2.0 as f64), t3); };
            i_7433 = i_7433 + 1;
        }
    }

    fn f_hues_1137(&self, s_7437: &R<S6>) {
        let mut i_7438: i64 = 0;
        let mut j_7439: i64 = 0;
        let mut q_7440: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_7441: Arr<f64> = <Arr<f64>>::u();
        let mut b_7442: [f64; 3] = <[f64; 3]>::u();
        let mut t_7443: f64 = f64::NAN;
        let mut z_7444: i64 = 0;
        let mut m_7445: Arr<f64> = <Arr<f64>>::u();
        let mut j_2_10548: i64 = 0;
        let mut t_3_10553: i64 = 0;
        self.g_CUR_7156.set(Arr::<Arr<f64>>::of(vec![]));;
        j_7439 = 0;;
        'l1: while (j_7439 < 8) {
            let _ = self.g_CUR_7156.r().push(Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]));
            j_7439 = j_7439 + 1;
        }
        self.g_SK_7155.set(Arr::<Arr<Arr<f64>>>::of(vec![<Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u()]));;
        i_7438 = 0;;
        'l2: while (i_7438 < 3) {
            'c2: {
                if (s_7437.hw_.r().get(i_7438) < 0.001) {
                    break 'c2;
                }
                q_7440 = { let t0 = self.g_SK_7155.get(); let t1 = i_7438; let t2 = Arr::<Arr<f64>>::of(vec![]); t0.set(t1, t2.clone()); t2 };;
                j_2_10548 = 0;;
                'l3: while (j_2_10548 < 8) {
                    a_7441 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);;
                    let _ = q_7440.push(a_7441.clone());
                    z_7444 = 0;;
                    'l4: while (z_7444 < 12) {
                        t_7443 = s_7437.wt_.r().dg(self.g_WX_7127.get(z_7444));;
                        if (t_7443 > 0.001) {
                            b_7442 = (self.g_LT_7132.dg(self.g_WX_7127.get(z_7444))).at(i_7438).get(j_2_10548);;
                            {  let t3 = a_7441.get(0); let t4 = (t3 + (b_7442[0] * t_7443)); a_7441.set(0, t4);  };
                            {  let t5 = a_7441.get(1); let t6 = (t5 + (b_7442[1] * t_7443)); a_7441.set(1, t6);  };
                            {  let t7 = a_7441.get(2); let t8 = (t7 + (b_7442[2] * t_7443)); a_7441.set(2, t8);  };
                        }
                        z_7444 = z_7444 + 1;
                    }
                    m_7445 = self.g_CUR_7156.r().get(j_2_10548);;
                    t_3_10553 = 0;;
                    'l5: while (t_3_10553 < 3) {
                        { let t9 = t_3_10553; let t10 = m_7445.get(t9); let t11 = (t10 + (a_7441.get(t_3_10553) * s_7437.hw_.r().get(i_7438))); m_7445.set(t9, t11);  };
                        t_3_10553 = t_3_10553 + 1;
                    }
                    j_2_10548 = j_2_10548 + 1;
                }
            }
            i_7438 = i_7438 + 1;
        }
    }

    fn f_lampOn_1133_1(&self, sc_7422: Sym, n_7423: f64) -> f64 {
        return { let t0 = { let t1 = { let t2 = n_7423; if tr(t2) { t2 } else { ((sc_7422 == Sym(130)) as i64 as f64) } }; if tr(t1) { t1 } else { ((sc_7422 == Sym(138)) as i64 as f64) } }; if tr(t0) { t0 } else { ((sc_7422 == Sym(139)) as i64 as f64) } };
    }

    fn f_state_1139(&self, k_7451: &R<S9>, s_7452: &R<S6>, o_7453: &R<S0>) -> Sym {
        let mut sc_7454: Sym = Sym(0);
        let mut n_7455: i64 = 0;
        let mut dt_7456: f64 = f64::NAN;
        let mut v_7457: f64 = f64::NAN;
        sc_7454 = (if (o_7453.page_.get().some() && (self.g_NUM_7130.dg(o_7453.page_.get())).some()) { o_7453.page_.get() } else { (if (o_7453.wx_.get() == Sym(134)) { Sym(134) } else { (if (o_7453.wx_.get() == Sym(132)) { Sym(132) } else { (if (o_7453.wx_.get() == Sym(131)) { Sym(131) } else { (if (o_7453.wx_.get() == Sym(130)) { Sym(130) } else { (if (o_7453.wind_.get() > 22.0) { Sym(135) } else { Sym(133) }) }) }) }) }) });
        n_7455 = (if (o_7453.tod_.get() == Sym(136)) { 2 } else { (if (o_7453.tod_.get() == Sym(137)) { 1 } else { 0 }) });
        dt_7456 = k_7451.dt_.get();
        if !s_7452.wt_.get().some() {
            self.f_setup_1130(&s_7452, sc_7454, n_7455);
        }
        if (s_7452.sc_.get() != sc_7454) {
            self.f_turned_1134(&s_7452, sc_7454);
        }
        if (s_7452.hr_.get() != (n_7455 as f64)) {
            s_7452.hr_.set((n_7455 as f64));;
            s_7452.kh_.set(1e-9);;
        }
        {  let t0 = s_7452.ka_.get(); let t1 = (t0 + dt_7456); s_7452.ka_.set(t1);  };
        {  let t2 = s_7452.kh_.get(); let t3 = (t2 + dt_7456); s_7452.kh_.set(t3);  };
        self.f_ease__1128_0(&s_7452.wt_.get(), &self.g_WX_7127, sc_7454, dt_7456, 10);
        self.f_ease__1128_1(&s_7452.hw_.get(), self.g_HRS_7159, n_7455, dt_7456, 12);
        self.g_HWT_7157.set(s_7452.hw_.get());;
        self.f_sums_1135(&s_7452);
        self.f_ground_1136(&s_7452, sc_7454, dt_7456);
        {  let t4 = s_7452.gt_.get(); let t5 = (t4 + (dt_7456 / (5.6 - (1.4 * m::min(1.0, self.g_P_7154.d[5].get()))))); s_7452.gt_.set(t5);  };
        {  let t6 = s_7452.wp_.get(); let t7 = (t6 + (dt_7456 * ((((((2.6 + (4.6 * self.g_P_7154.d[2].get())) + (1.4 * self.g_P_7154.d[25].get())) - (2.2 * self.g_P_7154.d[26].get())) - (1.2 * self.g_P_7154.d[12].get())) - (5.5 * self.g_P_7154.d[27].get())) - ((3.6 * m::min(1.0, self.g_P_7154.d[5].get())) * (1.0 - self.g_P_7154.d[27].get()))))); s_7452.wp_.set(t7);  };
        {  let t8 = s_7452.dd_.get(); let t9 = (t8 + (dt_7456 * (1.2 + (7.0 * self.g_P_7154.d[5].get())))); s_7452.dd_.set(t9);  };
        {  let t10 = s_7452.sgp_.get(); let t11 = (t10 + (dt_7456 * 0.15)); s_7452.sgp_.set(t11);  };
        s_7452.sunx_.set((40.0 + (20.0 * m::sin(((k_7451.t_.get() * 0.17) + 1.2)))));;
        self.f_hues_1137(&s_7452);
        self.g_P_7154.d[30].set((1.0 - s_7452.hw_.r().get(0)));;
        {  let t12 = m::max(self.f_clamp_2_0(((self.g_P_7154.d[20].get() - 0.4) * 1.7), 0, 1), (self.g_P_7154.d[22].get() * 0.7)); self.g_P_7154.d[29].set(t12); };
        v_7457 = self.f_lampOn_1133_1(sc_7454, s_7452.hr_.get());;
        if (((s_7452.kh_.get() > 3.0) || (s_7452.ka_.get() < s_7452.kh_.get())) && (!tr(v_7457) || (s_7452.ka_.get() > 1.5))) {
            {  let t13 = self.f_clamp_2_0((s_7452.lm_.get() + ((if tr(v_7457) { dt_7456 } else { (-dt_7456) }) / 1.6)), 0, 1); s_7452.lm_.set(t13); };
        }
        return sc_7454;
    }

    fn f_m1_619(&self, v_4060: f64, n_4061: i64) -> f64 {
        let mut v_2_9447: f64 = f64::NAN;
        v_2_9447 = (v_4060 % (n_4061 as f64));;
        return (if (v_2_9447 < 0.0) { (v_2_9447 + (n_4061 as f64)) } else { v_2_9447 });
    }

    fn f_tides_1138(&self, k_7446: &R<S9>, s_7447: &R<S6>) {
        let mut dt_7448: f64 = f64::NAN;
        let mut p_7449: f64 = f64::NAN;
        let mut q_7450: f64 = f64::NAN;
        let mut q_2_10556: i64 = 0;
        dt_7448 = k_7446.dt_.get();
        p_7449 = s_7447.tp_.get();
        {  let t0 = { let a_ = self.f_m1_619((p_7449 + (dt_7448 / 104.0)), 1); q_7450 = a_; a_ }; s_7447.tp_.set(t0); };
        {  let t1 = self.g_P_7154.d[0].get(); let t2 = (t1 + (((0.15 * self.f_clamp_2_0(((self.g_P_7154.d[0].get() - 0.12) / 0.38), 0, 1)) * m::sin((q_7450 * 6.283185307179586))) * (((1.0 - (0.7 * self.g_P_7154.d[2].get())) - (0.5 * self.g_P_7154.d[27].get())) - (0.6 * self.g_P_7154.d[26].get())))); self.g_P_7154.d[0].set(t2);  };
        if ((p_7449 > 0.9) && (q_7450 < 0.1)) {
            s_7447.bore_.set(1e-9);;
        }
        if (s_7447.bore_.get() < 1.0) {
            s_7447.bore_.set(m::min(1.001, (s_7447.bore_.get() + (dt_7448 / 24.0))));;
        }
        q_2_10556 = (if (((s_7447.tp_.get() > 0.6) && (s_7447.tp_.get() < 0.985)) && (self.g_P_7154.d[26].get() < 0.6)) { 1 } else { 0 });;
        s_7447.br_.set((if (q_2_10556 != 0) { m::min(1.0, (s_7447.br_.get() + (dt_7448 / 15.0))) } else { (if ((s_7447.tp_.get() > 0.22) && (s_7447.tp_.get() < 0.6)) { m::max(0.0, (s_7447.br_.get() - (dt_7448 / 12.0))) } else { s_7447.br_.get() }) }));;
        {  let t3 = self.f_clamp_2_0((s_7447.bs_.get() + (if ((q_2_10556 != 0) && (s_7447.tp_.get() < 0.86)) { (dt_7448 / 3.0) } else { ((-dt_7448) / 6.0) })), 0, 1); s_7447.bs_.set(t3); };
        {  let t4 = s_7447.wv_.get(); let t5 = (t4 + (dt_7448 * ((1.0 + (1.1 * self.g_P_7154.d[27].get())) + (0.5 * m::min(1.0, self.g_P_7154.d[5].get()))))); s_7447.wv_.set(t5);  };
    }

    fn f_boatmove_1189(&self, k_7896: &R<S9>, s_7897: &R<S6>) {
        let mut want_7898: f64 = f64::NAN;
        let mut f_7899: i64 = 0;
        let mut u_7900: f64 = f64::NAN;
        let mut d_7901: f64 = f64::NAN;
        want_7898 = ((0.52 + (0.1 * m::sin((k_7896.t_.get() * 0.5)))) + (0.05 * m::sin((k_7896.t_.get() * 1.3))));
        f_7899 = 0;
        u_7900 = s_7897.bore_.get();
        if (((self.g_P_7154.d[27].get() < 0.4) && (u_7900 > 0.93)) && (u_7900 < 1.0)) {
            f_7899 = 1;;
        }
        if (s_7897.fld_.get() > 0.0) {
            {  let t0 = s_7897.fld_.get(); let t1 = (t0 - k_7896.dt_.get()); s_7897.fld_.set(t1);  };
            f_7899 = 1;;
        }
        if ((f_7899 != 0) && (u_7900 < 1.0)) {
            s_7897.fld_.set(16.0);;
        }
        if (self.g_P_7154.d[27].get() > 0.4) {
            f_7899 = 1;;
        }
        {  let t2 = self.f_clamp_2_0((s_7897.turn_.get() + (if (f_7899 != 0) { (k_7896.dt_.get() / 7.0) } else { ((-k_7896.dt_.get()) / 9.0) })), 0, 1); s_7897.turn_.set(t2); };
        d_7901 = (self.f_smooth01_150_2(s_7897.turn_.get(), 0, 1) * 3.0);;
        s_7897.ba_.set(((want_7898 - d_7901) + ((((self.g_P_7154.d[27].get() + (self.g_P_7154.d[2].get() * 0.4)) + (self.g_P_7154.d[5].get() * 0.3)) * 0.14) * m::sin((k_7896.t_.get() * 1.7)))));;
        s_7897.bob_.set((m::sin((k_7896.t_.get() * ((1.1 + (self.g_P_7154.d[5].get() * 0.9)) + (self.g_P_7154.d[27].get() * 0.8)))) * (((0.25 + (0.4 * self.g_P_7154.d[5].get())) + (0.9 * self.g_P_7154.d[27].get())) + (0.3 * self.g_P_7154.d[2].get()))));;
        if ((u_7900 > 0.92) && (u_7900 < 0.98)) {
            {  let t3 = s_7897.bob_.get(); let t4 = (t3 - ((m::sin((((u_7900 - 0.92) / 0.06) * 3.141592653589793)) * 2.0) * (1.0 - self.g_P_7154.d[26].get()))); s_7897.bob_.set(t4);  };
        }
    }

    fn f_flies_1194(&self, s_7950: &R<S6>) -> bool {
        let mut q_7951: Sym = Sym(0);
        q_7951 = s_7950.sc_.get();
        return ((((((q_7951 == Sym(133)) || (q_7951 == Sym(140))) || (q_7951 == Sym(135))) || (q_7951 == Sym(134))) || (q_7951 == Sym(139))) || (q_7951 == Sym(132)));
    }

    fn f_flockmove_1195(&self, k_7952: &R<S9>, s_7953: &R<S6>) {
        let mut f_7954: R<S15> = <R<S15>>::u();
        let mut dt_7955: f64 = f64::NAN;
        f_7954 = s_7953.fl_.get();
        dt_7955 = k_7952.dt_.get();
        if !f_7954.clone().some() {
            f_7954 = {  let t0 = R::new(S15 { x_: Cell::new(1e-9), on_: Cell::new(false), w_: Cell::new(1.501), n_: Cell::new(0.0), d_: Cell::new(1.0), v_: Cell::new(13.001) }); s_7953.fl_.set(t0.clone()); t0 };;
        }
        if f_7954.on_.get() {
            {  let t1 = f_7954.v_.get(); let t2 = (t1 + ((((if self.f_flies_1194(&s_7953) { 13 } else { 24 }) as f64) - f_7954.v_.get()) * m::min(1.0, dt_7955))); f_7954.v_.set(t2);  };
            {  let t3 = f_7954.x_.get(); let t4 = (t3 + (f_7954.v_.get() * dt_7955)); f_7954.x_.set(t4);  };
            if (f_7954.x_.get() > ((if (f_7954.d_.get() > 0.0) { 162 } else { 206 }) as f64)) {
                f_7954.on_.set(false);;
                {  let t5 = (9.0 + (8.0 * self.f_hsh_615_0(({  let t6 = f_7954.n_.get(); let n_ = t6 + 1.0; f_7954.n_.set(n_); n_ } * 3.7)))); f_7954.w_.set(t5); };
            }
            return;
        }
        if (!self.f_flies_1194(&s_7953) || (s_7953.ka_.get() < 5.0)) {
            return;
        }
        {  let t7 = f_7954.w_.get(); let t8 = (t7 - dt_7955); f_7954.w_.set(t8);  };
        if (f_7954.w_.get() < 0.0) {
            f_7954.on_.set(true);;
            f_7954.d_.set(((if tr((f_7954.n_.get() % 2.0)) { (-1) } else { 1 }) as f64));;
            f_7954.x_.set(((if (f_7954.d_.get() > 0.0) { (-16) } else { 10 }) as f64));;
        }
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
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

    fn f_make_595(&self, c_3777: &R<S29>) -> R<S16> {
        let mut f_3778: R<S16> = <R<S16>>::u();
        f_3778 = R::new(S16 { m_: JC::new(<R<S30>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(145)) { 1.0 } else { (if (c_3777.size_.get() == Sym(146)) { 0.66 } else { (if (c_3777.size_.get() == Sym(147)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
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
        let mut i_2_9273: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_9273 = (K_3783 - 1);;
        'l2: while (i_2_9273 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_9273) * ((i_2_9273 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_9273);;
            o_3795.set(i_2_9273, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_9273 = i_2_9273 - 1;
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
        let mut j_2_9257: i64 = 0;
        let mut f_2_9258: f64 = f64::NAN;
        let mut g_2_9259: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_9258 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_9259 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9257 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_9258)) + (l_g_NZ_3703.get((a_3745 + j_2_9257)) * f_2_9258)) * (1.0 - g_2_9259)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_9258)) + (l_g_NZ_3703.get((b_3746 + j_2_9257)) * f_2_9258)) * g_2_9259));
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
        let mut m_3824: R<S30> = <R<S30>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_9276: i64 = 0;
        let mut y_3_9277: i64 = 0;
        let mut y_4_9278: i64 = 0;
        let mut y_5_9279: i64 = 0;
        let mut y_6_9280: i64 = 0;
        let mut x_3_9282: i64 = 0;
        let mut x_4_9283: i64 = 0;
        let mut x_5_9284: i64 = 0;
        let mut d_3_9286: f64 = f64::NAN;
        let mut c_3_9288: i64 = 0;
        let mut c_4_9289: i64 = 0;
        let mut c_5_9290: i64 = 0;
        let mut b_3_9292: f64 = f64::NAN;
        let mut a_3_9294: f64 = f64::NAN;
        let mut a_4_9295: f64 = f64::NAN;
        let mut i_3_9297: i64 = 0;
        let mut i_4_9298: i64 = 0;
        let mut i_5_9299: i64 = 0;
        let mut p_3_9301: i64 = 0;
        let mut p_4_9302: f64 = f64::NAN;
        let mut j_3_9304: i64 = 0;
        let mut j_4_9305: i64 = 0;
        let mut q_3_9307: i64 = 0;
        let mut q_4_9308: f64 = f64::NAN;
        let mut g_3_9310: i64 = 0;
        let mut g_4_9311: f64 = f64::NAN;
        let mut g_5_9312: f64 = f64::NAN;
        let mut g_6_9313: f64 = f64::NAN;
        let mut g_7_9314: f64 = f64::NAN;
        let mut g_8_9315: f64 = f64::NAN;
        let mut e_3_9317: f64 = f64::NAN;
        let mut e_4_9318: R<S31> = <R<S31>>::u();
        let mut hi_3_9321: f64 = f64::NAN;
        let mut lo_3_9323: f64 = f64::NAN;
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
                g_3_9310 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_9310, (a_3813 / d_3816));;
                    H_3822.set(g_3_9310, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_9310, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_9317 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_9317 > 1.01) {
            i_3_9297 = 0;;
            'l5: while (i_3_9297 < A_3821.len()) {
                { let t0 = i_3_9297; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_9297) - 0.45) * e_3_9317)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_9297; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_9297) - 0.4) * e_3_9317)), 0, 1); U_3823.set(t2, t3); };
                i_3_9297 = i_3_9297 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S30 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S31>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_9282 = 0;;
        'l6: while (x_3_9282 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_9282; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_9282; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_9276 = 0;;
            'l7: while (y_2_9276 < h_3806) {
                if (A_3821.get(((((y_2_9276 + 1) * s_3807) + x_3_9282) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_9282) < 0) {
                        m_3824.ty_.r().seti(x_3_9282, y_2_9276);;
                    }
                    m_3824.by_.r().seti(x_3_9282, y_2_9276);;
                }
                y_2_9276 = y_2_9276 + 1;
            }
            x_3_9282 = x_3_9282 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S31>>::of(vec![]));;
        i_4_9298 = 0;;
        'l8: while (i_4_9298 < 2) {
            c_3_9288 = 0;; y_3_9277 = 1;;
            'l9: while (y_3_9277 <= h_3806) {
                if (A_3821.get(((y_3_9277 * s_3807) + (if (i_4_9298 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_9288 = c_3_9288 + 1;
                }
                y_3_9277 = y_3_9277 + 1;
            }
            q_3_9307 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_9298; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_9288 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_9288 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_9318 = R::new(S31 { p_: JC::new(Ta::<i32>::new(((q_3_9307 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_9307 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_9307 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_9307 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_9318.clone());
            d_3_9286 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_9298 * 40) as f64));;
            x_4_9283 = 0;;
            'l10: while (x_4_9283 < q_3_9307) {
                u_3802 = (((x_4_9283 as f64) + 0.5) / (q_3_9307 as f64));;
                j_3_9304 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_9283 as f64) * 1.35)))));;
                if (i_4_9298 != 0) {
                    j_3_9304 = ((w_3805 - 1) - j_3_9304);;
                }
                g_4_9311 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_9294 = self.f_cl_590_1((m::pow(g_4_9311, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_9283 as f64) * 0.17) / sx_3803) + d_3_9286), 3.0) * 2.0) + self.f_nz_591(((((x_4_9283 as f64) * 0.45) / sx_3803) + d_3_9286), 9.0))))), 0.05, 1);;
                a_4_9295 = (1.0 - ((1.0 - a_3_9294) * m::min(1.0, ((x_4_9283 as f64) / 3.0))));;
                b_3_9292 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_9283 as f64) * 0.09) / sx_3803) + d_3_9286), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_9278 = (h_3806 - 1);;
                'l11: while (y_4_9278 >= 0) {
                    if (A_3821.get(((((y_4_9278 + 1) * s_3807) + j_3_9304) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_9278 as f64);;
                        }
                        lo_3826 = (y_4_9278 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_9278 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_9278 = y_4_9278 - 1;
                }
                if ((x_4_9283 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_9283 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_9318.m_.r().set(x_4_9283, (0.85 * m::min(1.0, (((x_4_9283 + 1) as f64) / 4.0))));;
                y_5_9279 = 0;;
                'l12: while (y_5_9279 < h_3806) {
                    'c12: {
                        g_5_9312 = (b_3_9292 + ((((y_5_9279 as f64) + 0.5) - b_3_9292) / (if ((y_5_9279 as f64) < b_3_9292) { a_4_9295 } else { (0.2 + (0.8 * a_4_9295)) })));;
                        p_3_9301 = i64f(m::floor(g_5_9312));;
                        if (((p_3_9301 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_9301 > (-5))) {
                            p_3_9301 = 0;;
                        }
                        c_4_9289 = ((y_5_9279 * q_3_9307) + x_4_9283);;
                        if ((p_3_9301 < 0) || (p_3_9301 >= h_3806)) {
                            e_4_9318.k_.r().seti(c_4_9289, 0);;
                            break 'c12;
                        }
                        e_4_9318.p_.r().seti(c_4_9289, ((p_3_9301 * w_3805) + j_3_9304));;
                        g_6_9313 = ((0.5 + (self.f_nz_591((((((x_4_9283 as f64) * 0.1) / sx_3803) + ((y_5_9279 as f64) * 0.05)) + d_3_9286), ((((y_5_9279 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_9283 as f64) * 0.31) / sx_3803) + d_3_9286), ((((y_5_9279 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_9318.k_.get(); let t15 = c_4_9289; let t16 = self.f_cl_590_0((((g_6_9313 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_9301 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_9318.k_.get(); let t18 = c_4_9289; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_9283 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_9314 = self.f_cl_590_0((((p_3_9301 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_9318.v_.get(); let t22 = c_4_9289; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_9314)) + (0.4 * self.f_nz_591(((((x_4_9283 as f64) * 0.13) / sx_3803) + d_3_9286), ((((y_5_9279 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_9298 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_9279 = y_5_9279 + 1;
                }
                x_4_9283 = x_4_9283 + 1;
            }
            i_4_9298 = i_4_9298 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_9299 = 0;;
        'l13: while (i_5_9299 < 2) {
            if !tr(m_3824.L_.r().get(i_5_9299)) {
                y_6_9280 = 0;;
                'l14: while (y_6_9280 < h_3806) {
                    'c14: {
                        x_5_9284 = 0;;
                        'l15: while ((x_5_9284 < w_3805) && (A_3821.get((((y_6_9280 + 1) * s_3807) + (if (i_5_9299 != 0) { (w_3805 - x_5_9284) } else { (x_5_9284 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_9280 * w_3805) + (if (i_5_9299 != 0) { ((w_3805 - 1) - x_5_9284) } else { x_5_9284 })), 1);;
                            x_5_9284 = x_5_9284 + 1;
                        }
                        if (x_5_9284 >= w_3805) {
                            break 'c14;
                        }
                        j_4_9305 = 0;;
                        'l16: while ((j_4_9305 < 26) && ((x_5_9284 + j_4_9305) < w_3805)) {
                            c_5_9290 = (if (i_5_9299 != 0) { (((w_3805 - 1) - x_5_9284) - j_4_9305) } else { (x_5_9284 + j_4_9305) });;
                            g_8_9315 = ((0.45 + (self.f_nz_591(((((c_5_9290 as f64) * 0.09) / sx_3803) + ((i_5_9299 * 40) as f64)), ((((y_6_9280 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_9290 as f64) * 0.3) / sx_3803), ((((y_6_9280 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_9280 * w_3805) + c_5_9290); let t26 = m::max(m_3824.F_.r().get(((y_6_9280 * w_3805) + c_5_9290)), (1.0 - self.f_cl_590_0((((j_4_9305 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_9315, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_9280 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_9290 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_9280 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_9305 = j_4_9305 + 1;
                        }
                    }
                    y_6_9280 = y_6_9280 + 1;
                }
            }
            i_5_9299 = i_5_9299 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_9302 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_9308 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_9302) + (((v3_3801 - 0.5) * q_4_9308) * 0.4)));;
        lo_3_9323 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_9321 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_9323 = { let a_ = f_3796.rest_.get(); hi_3_9321 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_9323, hi_3_9321))) as f64); f_3796.rest_.set(t27); };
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
        let mut m_3838: R<S30> = <R<S30>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_9324: f64 = f64::NAN;
        let mut p_2_9325: i64 = 0;
        let mut p_3_9326: f64 = f64::NAN;
        let mut p_4_9327: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_9328: i64 = 0;
        let mut a_3_9329: f64 = f64::NAN;
        let mut u_2_9330: f64 = f64::NAN;
        let mut u_3_9331: f64 = f64::NAN;
        let mut u_4_9332: f64 = f64::NAN;
        let mut i_3_9334: i64 = 0;
        let mut k_3_9336: f64 = f64::NAN;
        let mut k_4_9337: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_9324 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_9324 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_9324) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_9324);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_9324);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_9324 < 0.004)) {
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
        if ((w_2_9324 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_9324 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_9328 = 0;;
            'l1: while (a_2_9328 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_9328 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_9325 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_9325 > 0) && ((p_2_9325 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_9325) - m_3838.ty_.r().geti(p_2_9325)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_9328 = a_2_9328 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_9326 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_9326) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_9326) as f64)) + (((m_3838.by_.r().getif(p_3_9326) - m_3838.ty_.r().getif(p_3_9326)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_9329 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_9327 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_9327 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_9334 = 0;;
            'l2: while (i_3_9334 < p_4_9327.len()) {
                'c2: {
                    u_2_9330 = (f_3830.ub_.get() - p_4_9327.at(i_3_9334)[0]);;
                    if (u_2_9330 < 0.0) {
                        break 'c2;
                    }
                    u_3_9331 = ((if (u_2_9330 < 0.07) { (u_2_9330 / 0.07) } else { m::exp(((-(u_2_9330 - 0.07)) * 4.2)) }) * p_4_9327.at(i_3_9334)[1]);;
                    if (u_3_9331 >= a_3_9329) {
                        a_3_9329 = u_3_9331;;
                        {  let t16 = ((if (((i_3_9334 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_9334) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_9334 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_9334 = i_3_9334 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_9332 = ((f_3830.ub_.get() - p_4_9327.at(1)[0]) - 0.03);;
                k_3_9336 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_9332 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_9332 < k_3_9336) { 1.0 } else { m::exp(((-(u_4_9332 - k_3_9336)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_9337 = (self.f_cl_590_0(((w_2_9324 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_9329 < 0.02) { 1e-9 } else { (a_3_9329 * k_4_9337) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_9337)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__1145(&self, k_7489: &R<S9>, s_7490: &R<S6>) {
        let mut f_7491: R<S16> = <R<S16>>::u();
        f_7491 = { let t0 = s_7490.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S29 { id_: Cell::new(Sym(144)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(28.0), top_: Cell::new(0.0), base_: Cell::new(15.0), ground_: Cell::new(21.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([16.0, 80.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(145)) })); s_7490.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_7491, self.f_smooth01_150_4(s_7490.wt_.r().d[0].get(), 0, 0.45), k_7489.t_.get());
        {  let t2 = (if (s_7490.dfa_.get().is_nan()) { ((if tr(f_7491.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((s_7490.dfa_.get() + ((if tr(f_7491.on_.get()) { (-k_7489.dt_.get()) } else { k_7489.dt_.get() }) / 1.5)), 0, 1) }); s_7490.dfa_.set(t2); };
    }

    fn f_flash_1153(&self, k_7532: &R<S9>, s_7533: &R<S6>) -> R<S10> {
        let mut f_7534: R<S16> = <R<S16>>::u();
        f_7534 = s_7533.sfr_.get();
        return R::new(S10 { a_: Cell::new((if tr(f_7534.on_.get()) { f_7534.flash_.get() } else { 0.0 })), n_: Cell::new(((i32f(f_7534.nb_.get()) | i32i(0)) as f64)), x_: Cell::new({ let t0 = f_7534.fx_.get(); if tr(t0) { t0 } else { 64.0 } }), y_: Cell::new({ let t1 = f_7534.fy_.get(); if tr(t1) { t1 } else { 10.0 } }) });
    }

    fn f_skyRows_1143(&self) {
        let l_g_SR_7175 = self.g_SR_7175.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_7476: i64 = 0;
        let mut x_7477: i64 = 0;
        let mut i_7478: i64 = 0;
        let mut f_7479: f64 = f64::NAN;
        let mut A_7480: Arr<f64> = <Arr<f64>>::u();
        let mut B_7481: Arr<f64> = <Arr<f64>>::u();
        let mut r_7482: f64 = f64::NAN;
        let mut g_7483: f64 = f64::NAN;
        let mut b_7484: f64 = f64::NAN;
        i_7478 = 0;
        y_7476 = 0;;
        'l1: while (y_7476 < 28) {
            f_7479 = (m::min(2.0, (((i64f(m::floor((((y_7476.min(21) as f64) / 22.0) * 12.0))) as f64) / 11.0) * 2.0)) + 1e-9);;
            if (f_7479 < 1.0) {
                A_7480 = self.g_CUR_7156.r().get(0);;
                B_7481 = self.g_CUR_7156.r().get(1);;
            } else {
                A_7480 = self.g_CUR_7156.r().get(1);;
                B_7481 = self.g_CUR_7156.r().get(2);;
                f_7479 = (f_7479 - 1.0);;
            }
            r_7482 = { let t0 = (y_7476 * 3); let t1 = (A_7480.get(0) + ((B_7481.get(0) - A_7480.get(0)) * f_7479)); l_g_SR_7175.set(t0, t1); t1 };;
            g_7483 = { let t2 = ((y_7476 * 3) + 1); let t3 = (A_7480.get(1) + ((B_7481.get(1) - A_7480.get(1)) * f_7479)); l_g_SR_7175.set(t2, t3); t3 };;
            b_7484 = { let t4 = ((y_7476 * 3) + 2); let t5 = (A_7480.get(2) + ((B_7481.get(2) - A_7480.get(2)) * f_7479)); l_g_SR_7175.set(t4, t5); t5 };;
            x_7477 = 0;;
            'l2: while (x_7477 < 128) {
                l_g_fb_5.set(i_7478, r_7482);;
                l_g_fb_5.set((i_7478 + 1), g_7483);;
                l_g_fb_5.set((i_7478 + 2), b_7484);;
                x_7477 = x_7477 + 1; i_7478 = (i_7478 + 3);;
            }
            y_7476 = y_7476 + 1;
        }
    }

    fn f_smooth01_150_5(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        let mut c_2_8121: Arr<f64> = <Arr<f64>>::u();
        x_2_8119 = x_367;;
        y_2_8120 = y_368;;
        if (((((x_2_8119 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8119 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8120 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8120 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8121 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8120 * 128) + x_2_8119) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8121.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8121.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8121.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8121.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8121.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8121.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_starry_1144(&self, sa_7485: f64) {
        let mut i_7486: i64 = 0;
        let mut x_7487: i64 = 0;
        let mut y_7488: i64 = 0;
        i_7486 = 0;;
        'l1: while (i_7486 < 46) {
            'c1: {
                x_7487 = i64f(m::floor((self.f_hsh_615_0((((i_7486 as f64) * 4.7) + 1.0)) * 128.0)));;
                y_7488 = i64f(m::floor((self.f_hsh_615_0((((i_7486 as f64) * 6.9) + 3.0)) * 18.0)));;
                if ((((x_7487 - 72).abs() < 6) && (y_7488 < 14)) || (x_7487 > 84)) {
                    break 'c1;
                }
                self.f_px_20_0(x_7487, y_7488, &(if ((i_7486 % 5) != 0) { Arr::of(vec![208.0, 224.0, 255.0]) } else { Arr::of(vec![255.0, 232.0, 208.0]) }), ((sa_7485 * (0.4 + (0.5 * self.f_hsh_615_0(((i_7486 as f64) * 1.9))))) * (if (x_7487 < 62) { 0.6 } else { 1.0 })));
            }
            i_7486 = i_7486 + 1;
        }
    }

    fn f_bl3_618(&self, j_4057: i64, c_4058: &Arr<f64>, a_4059: f64) {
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
        let mut col_2_9543: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9543 = self.f_C_1(&col_4314);;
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
                    self.f_bl3_618((((y_4317 * 128) + x_4316) * 3), &col_2_9543, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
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
        let mut col_2_9543: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9543 = self.f_C_1(&col_4314);;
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
                    self.f_bl3_618((((y_4317 * 128) + x_4316) * 3), &col_2_9543, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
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

    fn f_heaven_1146(&self, k_7492: &R<S9>, s_7493: &R<S6>) {
        let mut a_7494: f64 = f64::NAN;
        let mut w_7495: Ta<f64> = <Ta<f64>>::u();
        let mut open_7496: f64 = f64::NAN;
        let mut sa_7497: f64 = f64::NAN;
        let mut sy_7498: f64 = f64::NAN;
        let mut my_7499: f64 = f64::NAN;
        let mut su_7500: f64 = f64::NAN;
        let mut a_3_10573: f64 = f64::NAN;
        w_7495 = s_7493.hw_.get();
        self.f_skyRows_1143();
        open_7496 = self.f_clamp_2_0((((((1.0 - (self.g_P_7154.d[9].get() * 1.3)) - self.g_P_7154.d[10].get()) - self.g_P_7154.d[12].get()) - self.g_P_7154.d[11].get()) - (self.g_P_7154.d[15].get() * 0.4)), 0, 1);
        sa_7497 = (open_7496 * self.f_smooth01_150_5(w_7495.get(2), 0.5, 1));
        if (sa_7497 > 0.02) {
            self.f_starry_1144(sa_7497);
        }
        sy_7498 = (((-14.0 * w_7495.get(0)) + (18.6 * w_7495.get(1))) + (40.0 * w_7495.get(2)));
        my_7499 = (8.0 + (24.0 * (1.0 - self.f_smooth01_150_4(w_7495.get(2), 0, 0.9))));
        su_7500 = self.g_P_7154.d[6].get();
        if (w_7495.get(1) > 0.02) {
            self.f_puff_659_0(44, 20, 40, &self.g_SK_7155.r().at(1).get(4), ((0.6 * w_7495.get(1)) * (0.15 + (0.85 * su_7500))));
            if (su_7500 > 0.4) {
                a_7494 = ((m::min(1.0, (w_7495.get(1) * 12.0)) * self.f_smooth01_150_3(su_7500, 0.4, 0.8)) * s_7493.dfa_.get());;
                self.f_puff_659_1(44, sy_7498, 13, &Arr::of(vec![255.0, 244.0, 200.0]), (0.6 * a_7494));
                self.f_disc_27(44, i64f(m::round(sy_7498)), 4, &Arr::of(vec![255.0, 248.0, 220.0]), a_7494);
            }
        }
        if ((w_7495.get(2) > 0.02) && (su_7500 > 0.4)) {
            a_3_10573 = ((self.f_smooth01_150_3(su_7500, 0.4, 0.8) * self.f_smooth01_150_3(w_7495.get(2), 0.1, 0.5)) * s_7493.dfa_.get());;
            self.f_puff_659_1(72, my_7499, 15, &self.g_SK_7155.r().at(2).get(4), (0.45 * a_3_10573));
            self.f_disc_27(72, i64f(m::round(my_7499)), 3, &Arr::of(vec![244.0, 246.0, 234.0]), a_3_10573);
            self.f_px_20_0((72 - 1), (i64f(m::round(my_7499)) - 1), &Arr::of(vec![208.0, 214.0, 220.0]), a_3_10573);
            self.f_px_20_0((72 + 1), (i64f(m::round(my_7499)) + 1), &Arr::of(vec![216.0, 220.0, 228.0]), a_3_10573);
        }
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_8110: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_8111: Arr<f64> = <Arr<f64>>::u();
        a_2_8110 = self.f_C_1(&a_324);;
        b_2_8111 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_8110.get(0) + ((b_2_8111.get(0) - a_2_8110.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_8110.get(1) + ((b_2_8111.get(1) - a_2_8110.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_8110.get(2) + ((b_2_8111.get(2) - a_2_8110.get(2)) * t_326)))) as f64)]);
    }

    fn f_tones_1152(&self, n_7527: i64, a_7528: f64, b_7529: f64) -> Arr<Arr<f64>> {
        let mut o_7530: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7531: i64 = 0;
        o_7530 = Arr::<Arr<f64>>::of(vec![]);
        i_7531 = 0;
        'l1: while (i_7531 < n_7527) {
            let _ = o_7530.clone().push(self.f_mix_4(&self.g_CUR_7156.r().get(6), &self.g_CUR_7156.r().get(7), (a_7528 + (((b_7529 - a_7528) * (i_7531 as f64)) / ((n_7527 - 1) as f64)))));
            i_7531 = i_7531 + 1;
        }
        return o_7530.clone();
    }

    fn f_show_1151(&self, S_7515: &R<S32>, X_7516: f64, Y_7517: f64, cs_7518: &Arr<Arr<f64>>, w_7519: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7520: i64 = 0;
        let mut y_7521: i64 = 0;
        let mut q_7522: f64 = f64::NAN;
        let mut i_7523: i64 = 0;
        let mut a_7524: f64 = f64::NAN;
        let mut c_7525: Arr<f64> = <Arr<f64>>::u();
        let mut th_7526: f64 = f64::NAN;
        let mut X_2_10576: i64 = 0;
        let mut Y_2_10577: i64 = 0;
        th_7526 = ((1.0 - w_7519) * 11.0);
        if (w_7519 < 0.01) {
            return;
        }
        X_2_10576 = i64f(m::round(X_7516));;
        Y_2_10577 = i64f(m::round(Y_7517));;
        y_7521 = 0;;
        'l1: while ((y_7521 as f64) < S_7515.h_.get()) {
            x_7520 = 0;;
            'l2: while ((x_7520 as f64) < S_7515.w_.get()) {
                'c2: {
                    q_7522 = (((y_7521 as f64) * S_7515.w_.get()) + (x_7520 as f64));;
                    if ((((S_7515.a_.r().getif(q_7522) < 0) || ((X_2_10576 + x_7520) < 0)) || ((X_2_10576 + x_7520) >= 128)) || ((Y_2_10577 + y_7521) < 0)) {
                        break 'c2;
                    }
                    a_7524 = self.f_clamp_2_0((S_7515.e_.r().getf(q_7522) - th_7526), 0, 1);;
                    if (a_7524 <= 0.0) {
                        break 'c2;
                    }
                    c_7525 = cs_7518.get(S_7515.a_.r().getif(q_7522));;
                    i_7523 = (((((Y_2_10577 + y_7521) * 128) + X_2_10576) + x_7520) * 3);;
                    { let t0 = i_7523; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7525.get(0) - (l_g_fb_5.geti(i_7523) as f64)) * a_7524)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_7523 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7525.get(1) - (l_g_fb_5.geti((i_7523 + 1)) as f64)) * a_7524)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_7523 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7525.get(2) - (l_g_fb_5.geti((i_7523 + 2)) as f64)) * a_7524)); l_g_fb_5.set(t6, t8);  };
                }
                x_7520 = x_7520 + 1;
            }
            y_7521 = y_7521 + 1;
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
        let mut u_2_9354: f64 = f64::NAN;
        let mut u_4_9356: f64 = f64::NAN;
        let mut n_2_9358: i64 = 0;
        let mut n_3_9359: i64 = 0;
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
                n_2_9358 = 0;;
                'l3: while (n_2_9358 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_9358), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_9358) * hw_3877.get(0)) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_9358) * hw_3877.get(1))) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_9358) * hw_3877.get(2))));;
                    n_2_9358 = n_2_9358 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_9354 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_9354)) + (self.f_lum_601(&b_3886) * u_2_9354)));;
                    n_3_9359 = 0;;
                    'l4: while (n_3_9359 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_9359) * (1.0 - u_2_9354)) + (b_3886.get(n_3_9359) * u_2_9354)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_9359); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_9359))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_9359 = n_3_9359 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_9356 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_9356)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_9356)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877.get(2))) - c_3880.get(23)) * u_4_9356)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S16>, hw_3843: &Ta<f64>) {
        let mut m_3844: R<S30> = <R<S30>>::u();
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
        let mut q_2_9341: f64 = f64::NAN;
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
                    q_2_9341 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_9341) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_9341 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_9341 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_9341 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_9341) * a_3862) + (H_3849.getf((q_2_9341 + 1.0)) * b_3863)) + (H_3849.getf((q_2_9341 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_9341 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_9341) * a_3862) + (U_3850.getf((q_2_9341 + 1.0)) * b_3863)) + (U_3850.getf((q_2_9341 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_9341 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3889: &R<S16>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S16>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S30> = <R<S30>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S16>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S16>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S30> = <R<S30>>::u();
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
        let mut lean_2_9377: f64 = f64::NAN;
        let mut run_2_9378: i64 = 0;
        let mut x_3_9380: i64 = 0;
        let mut k_3_9382: i64 = 0;
        let mut k_4_9383: f64 = f64::NAN;
        let mut k_5_9384: i64 = 0;
        let mut k_6_9385: i64 = 0;
        let mut k_7_9386: i64 = 0;
        let mut y0_3_9388: f64 = f64::NAN;
        let mut g_3_9390: f64 = f64::NAN;
        let mut n_3_9392: f64 = f64::NAN;
        let mut y_3_9395: f64 = f64::NAN;
        let mut y_4_9396: i64 = 0;
        let mut v_3_9398: f64 = f64::NAN;
        let mut v_4_9399: f64 = f64::NAN;
        let mut xx_2_9400: f64 = f64::NAN;
        let mut d_2_9401: i64 = 0;
        let mut i_3_9403: i64 = 0;
        let mut bn_3_9405: i64 = 0;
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
        x_3_9380 = best_3939;;
        k_3_9382 = (x_3_9380 - X_3915);;
        y0_3_9388 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_9382) as f64));;
        g_3_9390 = self.f_gnd_603(&f_3914, x_3_9380);;
        f_3914.bx_.set((x_3_9380 as f64));;
        f_3914.by_.set(y0_3_9388);;
        n_3_9392 = (g_3_9390 - y0_3_9388);;
        lean_2_9377 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_9398 = 0.0;;
        run_2_9378 = 0;;
        xx_3941 = (x_3_9380 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_9395 = (y0_3_9388 - 3.0);;
        'l3: while (y_3_9395 < g_3_9390) {
            if ({ let o_ = run_2_9378; run_2_9378 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_9380 as f64))) > (3.0 + (n_3_9392 * 0.2))) { (if (xx_3941 > (x_3_9380 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_9383 = self.f_R_607(sd_3920, &r_3931);;
                v_3_9398 = (((d_3928 as f64) * (if (k_4_9383 < 0.3) { 0.2 } else { (if (k_4_9383 < 0.65) { 0.5 } else { (if (k_4_9383 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_9377);;
                run_2_9378 = (if ((v_3_9398 * v_3_9398) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_9398), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_9384 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_9395, (if (y_3_9395 < y0_3_9388) { (0.35 + (0.2 * ((y_3_9395 - y0_3_9388) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_9384 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_9384 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_9384) {
                    self.f_put_606(bn_3932, y_3_9395, (if (y_3_9395 < y0_3_9388) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_9384 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_9395, v_3_9398]);
            y_3_9395 = y_3_9395 + 1.0;
        }
        bn_3_9405 = (if (n_3_9392 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_9403 = 0;;
        'l5: while (i_3_9403 < bn_3_9405) {
            'c5: {
                k_6_9385 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_9403 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_9405 as f64))) * n_3_9392))));;
                if (k_6_9385 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_9385)[0];;
                by_3934 = S_3937.at(k_6_9385)[1];;
                d_2_9401 = (if ((i_3_9403 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_9401 = (-d_2_9401);;
                }
                len_3935 = m::min(((g_3_9390 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_9392)))) as f64));;
                v_4_9399 = ((d_2_9401 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_9400 = (bx_3933 + (d_2_9401 as f64));;
                y_4_9396 = 1;;
                'l6: while ((y_4_9396 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_9400)), (by_3934 + (y_4_9396 as f64)), (0.72 - ((0.5 * (y_4_9396 as f64)) / len_3935)), &f_3914);
                    k_7_9386 = i64f(m::round(xx_2_9400));;
                    xx_2_9400 = (xx_2_9400 + (v_4_9399 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_9400)) - k_7_9386)).abs() > 1) && ((y_4_9396 as f64) < len_3935)) {
                        self.f_put_606((k_7_9386 + d_2_9401), (by_3934 + (y_4_9396 as f64)), (0.66 - ((0.5 * (y_4_9396 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_9396 = y_4_9396 + 1;
                }
            }
            i_3_9403 = i_3_9403 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S16>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_8094: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_8094 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_8094; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_8094) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_8094 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_8094 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_8094 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_8094 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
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
        let mut q_2_9413: f64 = f64::NAN;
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
                    q_2_9413 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_9413)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_9413)), (hb_3965 + ((246.0 - hb_3965) * q_2_9413)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S16>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: &Ta<f64>, sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S30> = <R<S30>>::u();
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
        let mut E_4005: R<S31> = <R<S31>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_9415: f64 = f64::NAN;
        let mut R_2_9416: f64 = f64::NAN;
        let mut x_3_9419: f64 = f64::NAN;
        let mut x_4_9420: f64 = f64::NAN;
        let mut v_3_9422: f64 = f64::NAN;
        let mut v_4_9423: f64 = f64::NAN;
        let mut v_5_9424: f64 = f64::NAN;
        let mut v_6_9425: f64 = f64::NAN;
        let mut v_7_9426: f64 = f64::NAN;
        let mut v_8_9427: f64 = f64::NAN;
        let mut y_3_9429: f64 = f64::NAN;
        let mut y_4_9430: f64 = f64::NAN;
        let mut E_2_9432: R<S31> = <R<S31>>::u();
        let mut q_2_9433: f64 = f64::NAN;
        let mut p_3_9435: f64 = f64::NAN;
        let mut j_3_9438: f64 = f64::NAN;
        let mut i_3_9442: f64 = f64::NAN;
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
            R_2_9416 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_9422 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_9416);;
                if (v_3_9422 > 0.0) {
                    v_3_9422 = (v_3_9422 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_9422) * v_3_9422)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_9429 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_9429 < h_3985) && ((y_3_9429 + Y_3987) < f_3974.y1_.get())) && ((y_3_9429 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_9429 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_9419 = xa_4000;;
            'l4: while (x_3_9419 < xb_4001) {
                'c4: {
                    e_2_9415 = 0.0;;
                    if ((x_3_9419 < 0.0) || (x_3_9419 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_9419 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_9419 < 0.0) { (((y_3_9429 * L_4006) - 1.0) - x_3_9419) } else { (((y_3_9429 * M_4007) + x_3_9419) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_9415 = E_4005.m_.r().getf((if (x_3_9419 < 0.0) { (-1.0 - x_3_9419) } else { (x_3_9419 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_9429 * w_3984) + x_3_9419);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_9419 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_9419));;
                            } else {
                                if (x_3_9419 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_9419 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_9429 + Y_3987) * bw_3976) + x_3_9419) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_9423 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_9415 != 0.0) {
                        v_4_9423 = (v_4_9423 + ((E_4005.v_.r().getf(q_3997) - v_4_9423) * e_2_9415));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_9419 + 50.0)) * m_3982.gy_.r().getf(y_3_9429));;
                        v_4_9423 = (v_4_9423 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_9423))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_9424 = ((((i64f(m::floor(((v_4_9423 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_9424 > 7.99) && (F_4002 == 0.0)) {
                            v_5_9424 = 7.99;;
                        }
                        k_3996 = (v_5_9424 - ((i32f(v_5_9424) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_9424) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_9423) | i32i(0));;
                        v_4_9423 = (v_4_9423 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_9423 } else { (if (v_4_9423 > 0.68) { ((v_4_9423 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_9425 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_9425 = (v_6_9425 + ((hz_4010.get(0) - v_6_9425) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_9425 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_9426 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_9426 = (v_7_9426 + ((hz_4010.get(1) - v_7_9426) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_9426 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_9427 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_9427 = (v_8_9427 + ((hz_4010.get(2) - v_8_9427) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_9427 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_9419 = x_3_9419 + 1.0;
            }
            y_3_9429 = y_3_9429 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_9430 = f_3974.y0_.get();;
            'l5: while (y_4_9430 < Y_3987) {
                x_4_9420 = f_3974.x0_.get();;
                'l6: while (x_4_9420 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_9435 = (x_4_9420 - (X_3986 as f64));;
                        if ((p_3_9435 < (-L_4006)) || (p_3_9435 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_9435 < 0.0) || (p_3_9435 >= w_3984)) {
                            E_2_9432 = m_3982.en_.r().get((if (p_3_9435 < 0.0) { 0 } else { 1 }));;
                            q_2_9433 = (if (p_3_9435 < 0.0) { (-1.0 - p_3_9435) } else { (p_3_9435 - w_3984) });;
                            if ((E_2_9432.k_.r().getf(q_2_9433) * m_3982.a_.r().get(E_2_9432.p_.r().getif(q_2_9433))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_9435) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_9438 = (((y_4_9430 * bw_3976) + x_4_9420) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_9438 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_9442 = (((Y_3987 * bw_3976) + x_4_9420) * 3.0);;
                        buf_3975.setif(j_3_9438, buf_3975.getif(i_3_9442));;
                        buf_3975.setif((j_3_9438 + 1.0), buf_3975.getif((i_3_9442 + 1.0)));;
                        buf_3975.setif((j_3_9438 + 2.0), buf_3975.getif((i_3_9442 + 2.0)));;
                    }
                    x_4_9420 = x_4_9420 + 1.0;
                }
                y_4_9430 = y_4_9430 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, &hw_3978, &mask_3981);
        }
    }

    fn f_sm__1109_0(&self, N_7285: &Ta<f32>, x_7286: f64, y_7287: f64) -> f64 {
        let mut xi_7288: i64 = 0;
        let mut yi_7289: i64 = 0;
        let mut u_7290: f64 = f64::NAN;
        let mut v_7291: f64 = f64::NAN;
        let mut a_7292: i64 = 0;
        let mut b_7293: i64 = 0;
        let mut z_7294: i64 = 0;
        xi_7288 = i64f(m::floor(x_7286));
        yi_7289 = i64f(m::floor(y_7287));
        u_7290 = (x_7286 - (xi_7288 as f64));
        v_7291 = (y_7287 - (yi_7289 as f64));
        a_7292 = i32i(i32i((i32i(yi_7289) & i32i(63))) << (8 & 31));
        b_7293 = i32i(i32i((i32i((yi_7289 + 1)) & i32i(63))) << (8 & 31));
        z_7294 = (i32i((xi_7288 + 1)) & i32i(255));
        xi_7288 = (i32i(xi_7288) & i32i(255));;
        return ((((N_7285.get((a_7292 + xi_7288)) * (1.0 - u_7290)) + (N_7285.get((a_7292 + z_7294)) * u_7290)) * (1.0 - v_7291)) + (((N_7285.get((b_7293 + xi_7288)) * (1.0 - u_7290)) + (N_7285.get((b_7293 + z_7294)) * u_7290)) * v_7291));
    }

    fn f_overcast__1154(&self, k_7535: &R<S9>, s_7536: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut w_7537: R<S14> = <R<S14>>::u();
        let mut x_7538: i64 = 0;
        let mut y_7539: i64 = 0;
        let mut i_7540: i64 = 0;
        let mut v_7541: f64 = f64::NAN;
        let mut a_7542: f64 = f64::NAN;
        let mut f_7543: f64 = f64::NAN;
        let mut cov_7544: f64 = f64::NAN;
        let mut d_7545: f64 = f64::NAN;
        let mut c0_7546: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7547: Arr<f64> = <Arr<f64>>::u();
        let mut q_7548: f64 = f64::NAN;
        let mut o1_7549: f64 = f64::NAN;
        let mut g_7550: f64 = f64::NAN;
        let mut f_2_10585: f64 = f64::NAN;
        w_7537 = s_7536.wt_.get();
        v_7541 = 1e-9;
        d_7545 = s_7536.dd_.get();
        c0_7546 = self.g_CUR_7156.r().get(6);
        c1_7547 = self.g_CUR_7156.r().get(7);
        g_7550 = 0.5;
        q_7548 = ((((((11.0 * w_7537.d[3].get()) + (23.0 * w_7537.d[4].get())) + (47.0 * w_7537.d[5].get())) + (5.0 * w_7537.d[6].get())) + (58.0 * w_7537.d[7].get())) + (34.0 * w_7537.d[8].get()));;
        o1_7549 = (90.0 - (d_7545 * 0.5));;
        y_7539 = 0;; i_7540 = 0;;
        'l1: while (y_7539 < 23) {
            x_7538 = 0;;
            'l2: while (x_7538 < 128) {
                if !((i32i(x_7538) & i32i(1)) != 0) {
                    v_7541 = self.f_sm__1109_0(&self.g_G_7134.r().st_.get(), ((x_7538 as f64) + o1_7549), ((((y_7539 as f64) * 0.8) + 30.0) + q_7548));;
                    g_7550 = (if ((v_7541 > (0.5 - (self.g_P_7154.d[9].get() * 0.1))) || (self.g_P_7154.d[9].get() > 0.5)) { self.f_sm__1109_0(&self.g_G_7134.r().st_.get(), (((x_7538 as f64) + o1_7549) + 30.0), ((((y_7539 as f64) * 0.8) + 32.0) + q_7548)) } else { 0.5 });;
                }
                a_7542 = (self.f_clamp_2_0((((v_7541 - 0.78) + (self.g_P_7154.d[9].get() * 0.55)) * 4.0), 0, 1) * (1.0 - ((y_7539 as f64) / 30.0)));;
                if (a_7542 > 0.0) {
                    f_7543 = self.f_clamp_2_0((((g_7550 - 0.3) * 2.6) + ((y_7539 as f64) * 0.012)), 0, 1);;
                    f_2_10585 = ((i64f(m::floor((f_7543 * 5.0))) as f64) / 5.0);;
                    cov_7544 = (a_7542 * 0.88);;
                    { let t0 = i_7540; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c0_7546.get(0) + ((c1_7547.get(0) - c0_7546.get(0)) * f_2_10585)) - (l_g_fb_5.geti(i_7540) as f64)) * cov_7544)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_7540 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c0_7546.get(1) + ((c1_7547.get(1) - c0_7546.get(1)) * f_2_10585)) - (l_g_fb_5.geti((i_7540 + 1)) as f64)) * cov_7544)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_7540 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c0_7546.get(2) + ((c1_7547.get(2) - c0_7546.get(2)) * f_2_10585)) - (l_g_fb_5.geti((i_7540 + 2)) as f64)) * cov_7544)); l_g_fb_5.set(t6, t8);  };
                }
                x_7538 = x_7538 + 1; i_7540 = (i_7540 + 3);;
            }
            y_7539 = y_7539 + 1;
        }
    }

    fn f_sm__1109_1(&self, N_7285: &Ta<f32>, x_7286: f64, y_7287: i64) -> f64 {
        let mut xi_7288: i64 = 0;
        let mut yi_7289: i64 = 0;
        let mut u_7290: f64 = f64::NAN;
        let mut v_7291: i64 = 0;
        let mut a_7292: i64 = 0;
        let mut b_7293: i64 = 0;
        let mut z_7294: i64 = 0;
        xi_7288 = i64f(m::floor(x_7286));
        yi_7289 = y_7287;
        u_7290 = (x_7286 - (xi_7288 as f64));
        v_7291 = (y_7287 - yi_7289);
        a_7292 = i32i(i32i((i32i(yi_7289) & i32i(63))) << (8 & 31));
        b_7293 = i32i(i32i((i32i((yi_7289 + 1)) & i32i(63))) << (8 & 31));
        z_7294 = (i32i((xi_7288 + 1)) & i32i(255));
        xi_7288 = (i32i(xi_7288) & i32i(255));;
        return ((((N_7285.get((a_7292 + xi_7288)) * (1.0 - u_7290)) + (N_7285.get((a_7292 + z_7294)) * u_7290)) * ((1 - v_7291) as f64)) + (((N_7285.get((b_7293 + xi_7288)) * (1.0 - u_7290)) + (N_7285.get((b_7293 + z_7294)) * u_7290)) * (v_7291 as f64)));
    }

    fn f_stormMass_1155(&self, k_7551: &R<S9>, s_7552: &R<S6>) {
        let mut x_7553: i64 = 0;
        let mut y_7554: i64 = 0;
        let mut v_7555: f64 = f64::NAN;
        let mut a_7556: f64 = f64::NAN;
        let mut f_7557: f64 = f64::NAN;
        let mut d_7558: f64 = f64::NAN;
        let mut q_7559: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        d_7558 = s_7552.dd_.get();
        q_7559 = self.f_tones_1152(6, 0.0, 1.0);
        x_7553 = 0;;
        'l1: while (x_7553 < 128) {
            f_7557 = (((((20.5 - (5.5 * self.f_smooth01_150_1(x_7553, 14, 34))) + (7.0 * self.f_smooth01_150_1(x_7553, 58, 92))) + ((self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), (((x_7553 as f64) * 2.3) - (d_7558 * 0.6)), 20) - 0.5) * 7.0)) + ((self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), (((x_7553 * 6) as f64) - (d_7558 * 0.8)), 40) - 0.5) * 3.0)) - ((1.0 - self.g_P_7154.d[10].get()) * 34.0));;
            y_7554 = 0;;
            'l2: while ((y_7554 as f64) < m::min(24.0, f_7557)) {
                v_7555 = self.f_clamp_2_0(((f_7557 - (y_7554 as f64)) / 1.8), 0, 1);;
                a_7556 = self.f_clamp_2_0((((0.6 + ((self.f_sm__1109_0(&self.g_G_7134.r().nb_.get(), ((((x_7553 as f64) * 1.5) + ((y_7554 as f64) * 1.7)) - (d_7558 * 0.7)), (((((y_7554 as f64) * 3.1) + 5.0) - ((x_7553 as f64) * 0.4)) + 64.0)) - 0.5) * 2.8)) - ((f_7557 - (y_7554 as f64)) * 0.012)) + (if ((f_7557 - (y_7554 as f64)) < 2.0) { 0.2 } else { 0.0 })), 0, 1);;
                self.f_bl3_618((((y_7554 * 128) + x_7553) * 3), &q_7559.get(i64f(m::floor((a_7556 * 5.0)))), (v_7555 * 0.97));
                y_7554 = y_7554 + 1;
            }
            x_7553 = x_7553 + 1;
        }
    }

    fn f_lowCloud_1156(&self, k_7560: &R<S9>, s_7561: &R<S6>) {
        let mut x_7562: i64 = 0;
        let mut y_7563: i64 = 0;
        let mut v_7564: f64 = f64::NAN;
        let mut f_7565: f64 = f64::NAN;
        let mut d_7566: f64 = f64::NAN;
        let mut q_7567: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut g_7568: f64 = f64::NAN;
        d_7566 = s_7561.dd_.get();
        q_7567 = self.f_tones_1152(4, 0.1, 1.05);
        y_7563 = 0;;
        'l1: while (y_7563 < 23) {
            x_7562 = 0;;
            'l2: while (x_7562 < 128) {
                'c2: {
                    f_7565 = ((19.0 + (4.0 * self.f_smooth01_150_1(x_7562, 50, 100))) - ((1.0 - self.g_P_7154.d[11].get()) * 34.0));;
                    if (((f_7565 - (y_7563 as f64)) + 8.0) <= 0.0) {
                        break 'c2;
                    }
                    g_7568 = (self.f_sm__1109_1(&self.g_G_7134.r().nb_.get(), ((((x_7562 as f64) * 1.1) - ((y_7563 as f64) * 1.4)) - (d_7566 * 1.2)), ((y_7563 * 2) + 27)) - 0.5);;
                    v_7564 = ((f_7565 - (y_7563 as f64)) + (g_7568 * 12.0));;
                    if (v_7564 <= 0.0) {
                        break 'c2;
                    }
                    self.f_bl3_618((((y_7563 * 128) + x_7562) * 3), &q_7567.clone().get(self.f_clamp_2_3(i64f(m::floor((((0.42 + (g_7568 * 2.1)) + (if (v_7564 < 3.0) { 0.25 } else { 0.0 })) * 4.0))), 0, 3)), m::min(0.94, (v_7564 * 0.3)));
                }
                x_7562 = x_7562 + 1;
            }
            y_7563 = y_7563 + 1;
        }
    }

    fn f_clouds_1157(&self, k_7569: &R<S9>, s_7570: &R<S6>, F_7571: &R<S10>) {
        let mut w_7572: R<S14> = <R<S14>>::u();
        let mut d_7573: f64 = f64::NAN;
        let mut q_7574: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7575: i64 = 0;
        let mut q_3_10597: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        w_7572 = s_7570.wt_.get();
        d_7573 = s_7570.dd_.get();
        if (w_7572.d[1].get() > 0.01) {
            q_7574 = self.f_tones_1152(5, 0.1, 1.0);;
            self.f_show_1151(&self.g_CU1_7181, (self.f_m1_619((68.0 + (d_7573 * 0.8)), 200) - 50.0), 2.0, &q_7574, self.f_smooth01_150_2(w_7572.d[1].get(), 0, 1));
            self.f_show_1151(&self.g_CU2_7182, (self.f_m1_619((8.0 + (d_7573 * 0.8)), 200) - 50.0), 8.0, &q_7574, self.f_smooth01_150_2(w_7572.d[1].get(), 0, 1));
            self.f_show_1151(&self.g_CU2_7182, (self.f_m1_619((136.0 + (d_7573 * 0.8)), 200) - 50.0), 10.0, &q_7574, self.f_smooth01_150_2(w_7572.d[1].get(), 0, 1));
        }
        if (w_7572.d[2].get() > 0.01) {
            q_3_10597 = self.f_tones_1152(5, 0.2, 1.0);;
            i_7575 = 0;;
            'l1: while (i_7575 < 3) {
                self.f_show_1151(&self.g_SCU_7183.get(i_7575), (self.f_m1_619((vg(&([88.0, 146.0, 30.0]), i_7575) + (d_7573 * 0.9)), 190) - 40.0), vg(&([12.0, 4.0, 1.0]), i_7575), &q_3_10597, self.f_smooth01_150_2(w_7572.d[2].get(), 0, 1));
                i_7575 = i_7575 + 1;
            }
        }
        if tr(s_7570.sfr_.r().on_.get()) {
            self.f_draw_610(&s_7570.sfr_.get(), &self.g_fb_5, 128.0, 64.0, &s_7570.hw_.get(), &Arr::<Arr<f64>>::of(vec![self.g_CUR_7156.r().get(0), self.g_CUR_7156.r().get(1), self.g_CUR_7156.r().get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (self.g_P_7154.d[9].get() > 0.02) {
            self.f_overcast__1154(&k_7569, &s_7570);
        }
        if (self.g_P_7154.d[10].get() > 0.02) {
            self.f_stormMass_1155(&k_7569, &s_7570);
        }
        if (self.g_P_7154.d[11].get() > 0.02) {
            self.f_lowCloud_1156(&k_7569, &s_7570);
        }
    }

    fn f_to_1163(&self, b_7603: [f64; 3], u_7604: f64, c_7597: &Arr<f64>) {
        let mut z_7605: i64 = 0;
        z_7605 = 0;
        'l1: while (z_7605 < 3) {
            { let t0 = z_7605; let t1 = c_7597.get(t0); let t2 = (t1 + ((vg(&b_7603, z_7605) - c_7597.get(z_7605)) * u_7604)); c_7597.set(t0, t2);  };
            z_7605 = z_7605 + 1;
        }
    }

    fn f_verd_1161_0(&self, c_7586: &Ta<f32>, n_7587: i64, h_7588: i64, w_7589: i64) {
        let mut l_7590: f64 = f64::NAN;
        let mut a_7591: f64 = f64::NAN;
        l_7590 = (((c_7586.get(n_7587) * 0.3) + (c_7586.get((n_7587 + 1)) * 0.55)) + (c_7586.get((n_7587 + 2)) * 0.15));
        a_7591 = ((if (h_7588 > 1) { 0.62 } else { (if (h_7588 != 0) { ((0.12 + (0.4 * self.g_P_7154.d[9].get())) + (0.42 * self.g_P_7154.d[15].get())) } else { 0.0 }) }) * (w_7589 as f64));
        { let t0 = n_7587; let t1 = c_7586.get(t0); let t2 = (t1 + (((l_7590 * 0.58) - c_7586.get(n_7587)) * a_7591)); c_7586.set(t0, t2);  };
        { let t3 = (n_7587 + 1); let t4 = c_7586.get(t3); let t5 = (t4 + (((l_7590 * 1.16) - c_7586.get((n_7587 + 1))) * a_7591)); c_7586.set(t3, t5);  };
        { let t6 = (n_7587 + 2); let t7 = c_7586.get(t6); let t8 = (t7 + (((l_7590 * (if (h_7588 > 1) { 1.12 } else { 0.92 })) - c_7586.get((n_7587 + 2))) * a_7591)); c_7586.set(t6, t8);  };
    }

    fn f_verd_1161_1(&self, c_7586: &Ta<f32>, n_7587: i64, h_7588: i64, w_7589: f64) {
        let mut l_7590: f64 = f64::NAN;
        let mut a_7591: f64 = f64::NAN;
        l_7590 = (((c_7586.get(n_7587) * 0.3) + (c_7586.get((n_7587 + 1)) * 0.55)) + (c_7586.get((n_7587 + 2)) * 0.15));
        a_7591 = ((if (h_7588 > 1) { 0.62 } else { (if (h_7588 != 0) { ((0.12 + (0.4 * self.g_P_7154.d[9].get())) + (0.42 * self.g_P_7154.d[15].get())) } else { 0.0 }) }) * w_7589);
        { let t0 = n_7587; let t1 = c_7586.get(t0); let t2 = (t1 + (((l_7590 * 0.58) - c_7586.get(n_7587)) * a_7591)); c_7586.set(t0, t2);  };
        { let t3 = (n_7587 + 1); let t4 = c_7586.get(t3); let t5 = (t4 + (((l_7590 * 1.16) - c_7586.get((n_7587 + 1))) * a_7591)); c_7586.set(t3, t5);  };
        { let t6 = (n_7587 + 2); let t7 = c_7586.get(t6); let t8 = (t7 + (((l_7590 * (if (h_7588 > 1) { 1.12 } else { 0.92 })) - c_7586.get((n_7587 + 2))) * a_7591)); c_7586.set(t6, t8);  };
    }

    fn f_pals_1162(&self) {
        let l_g_BW_7194 = self.g_BW_7194.sl();
        let l_g_MJ_7196 = self.g_MJ_7196.sl();
        let l_g_PJ_7197 = self.g_PJ_7197.sl();
        let mut m_7592: i64 = 0;
        let mut j_7593: i64 = 0;
        let mut h_7594: i64 = 0;
        let mut t_7595: i64 = 0;
        let mut n_7596: i64 = 0;
        let mut c_7597: Arr<f64> = <Arr<f64>>::u();
        let mut l_7598: f64 = f64::NAN;
        let mut q_7599: f64 = f64::NAN;
        let mut u_7600: f64 = f64::NAN;
        let mut a_7601: R<S33> = <R<S33>>::u();
        let mut a_2_10603: f64 = f64::NAN;
        let mut h_2_10607: i64 = 0;
        let mut t_3_10611: f64 = f64::NAN;
        let _ = self.g_BW_7194.fill(0.0, f64::NAN, f64::NAN);
        m_7592 = 1;;
        'l1: while (m_7592 < 21) {
            j_7593 = 0;;
            'l2: while (j_7593 < 5) {
                a_7601 = self.g_MT_7128.get(m_7592);;
                c_7597 = Arr::of(a_7601.d_.r().get(j_7593).to_vec());;
                if a_7601.l_.get().some() {
                    self.f_to_1163(a_7601.l_.r().get(j_7593), self.g_P_7154.d[7].get(), &c_7597);
                }
                if a_7601.y_.get().some() {
                    self.f_to_1163(a_7601.y_.r().get(j_7593), self.g_P_7154.d[8].get(), &c_7597);
                }
                if a_7601.c_.get().some() {
                    self.f_to_1163(a_7601.c_.r().get(j_7593), self.g_P_7154.d[3].get(), &c_7597);
                }
                if a_7601.g_.get().some() {
                    self.f_to_1163(a_7601.g_.r().get(j_7593), self.g_P_7154.d[4].get(), &c_7597);
                }
                if a_7601.m_.get().some() {
                    self.f_to_1163(a_7601.m_.r().get(j_7593), (self.g_P_7154.d[2].get() * (if (m_7592 == 17) { 0.7 } else { 1.0 })), &c_7597);
                }
                l_7598 = (((c_7597.get(0) * 0.3) + (c_7597.get(1) * 0.55)) + (c_7597.get(2) * 0.15));;
                n_7596 = (((m_7592 * 5) + j_7593) * 3);;
                h_7594 = 0;;
                'l3: while (h_7594 < 3) {
                    if (self.g_SK_7155.r().get(h_7594)).some() {
                        q_7599 = (if (h_7594 != 0) { 0.72 } else { 0.97 });;
                        t_7595 = 0;;
                        'l4: while (t_7595 < 3) {
                            u_7600 = ((c_7597.get(t_7595) * q_7599) + (l_7598 * (1.0 - q_7599)));;
                            self.g_PA_7192.at(h_7594).set((n_7596 + t_7595), ((u_7600 * self.g_SK_7155.r().at(h_7594).at(3).get(t_7595)) / 255.0));;
                            self.g_PB_7193.at(h_7594).set((n_7596 + t_7595), ((u_7600 * self.g_SK_7155.r().at(h_7594).at(4).get(t_7595)) / 255.0));;
                            if (m_7592 > 13) {
                                a_2_10603 = ((self.g_PA_7192.at(h_7594).get((n_7596 + t_7595)) * (1.0 - vg(&self.g_WL0_7198, h_7594))) + (self.g_PB_7193.at(h_7594).get((n_7596 + t_7595)) * vg(&self.g_WL0_7198, h_7594)));;
                                if !(h_7594 != 0) {
                                    a_2_10603 = (a_2_10603 + ((((u_7600 * 0.96) - a_2_10603) * 0.6) * self.g_P_7154.d[2].get()));;
                                }
                                { let t0 = (n_7596 + t_7595); let t1 = l_g_BW_7194.get(t0); let t2 = (t1 + ((self.g_HWT_7157.r().get(h_7594) * a_2_10603) * (if (h_7594 != 0) { 1.0 } else { (1.0 - self.g_P_7154.d[24].get()) }))); l_g_BW_7194.set(t0, t2);  };
                            }
                            t_7595 = t_7595 + 1;
                        }
                    }
                    h_7594 = h_7594 + 1;
                }
                if ((m_7592 > 4) && (m_7592 < 9)) {
                    h_2_10607 = 1;;
                    'l5: while (h_2_10607 < 3) {
                        if (self.g_SK_7155.r().get(h_2_10607)).some() {
                            self.f_verd_1161_0(&self.g_PA_7192.get(h_2_10607), n_7596, h_2_10607, 1);
                            self.f_verd_1161_1(&self.g_PB_7193.get(h_2_10607), n_7596, h_2_10607, 0.85);
                        }
                        h_2_10607 = h_2_10607 + 1;
                    }
                }
                if (m_7592 > 13) {
                    t_3_10611 = (if (m_7592 == 18) { 0.12 } else { (if (m_7592 == 16) { 0.6 } else { (if (m_7592 == 15) { 0.85 } else { (if (m_7592 == 20) { 0.6 } else { 1.0 }) }) }) });;
                    l_g_MJ_7196.set(((m_7592 * 5) + j_7593), ((t_3_10611 * (((self.g_HWT_7157.r().get(0) * (0.16 + (0.05 * (j_7593 as f64)))) + (self.g_HWT_7157.r().get(1) * (0.7 + (0.04 * (j_7593 as f64))))) + (self.g_HWT_7157.r().get(2) * (0.5 + (0.03 * (j_7593 as f64)))))) * (1.0 - (0.35 * self.g_P_7154.d[2].get()))));;
                    l_g_PJ_7197.set(((m_7592 * 5) + j_7593), ((0.32 + (0.17 * (j_7593 as f64))) * (if (m_7592 == 18) { 0.6 } else { 1.0 })));;
                }
                j_7593 = j_7593 + 1;
            }
            m_7592 = m_7592 + 1;
        }
    }

    fn f_wear_1165(&self) {
        let l_g_NN_7195 = self.g_NN_7195.sl();
        let mut M_7609: Ta<u8> = <Ta<u8>>::u();
        let mut SH_7610: Ta<u8> = <Ta<u8>>::u();
        let mut PD_7611: Ta<f32> = <Ta<f32>>::u();
        let mut SN_7612: Ta<f32> = <Ta<f32>>::u();
        let mut SL_7613: Ta<f32> = <Ta<f32>>::u();
        let mut HA_7614: Ta<f32> = <Ta<f32>>::u();
        let mut pd_7615: f64 = f64::NAN;
        let mut sn_7616: f64 = f64::NAN;
        let mut sl_7617: f64 = f64::NAN;
        let mut ha_7618: f64 = f64::NAN;
        let mut icy_7619: bool = false;
        let mut x_7620: i64 = 0;
        let mut y_7621: i64 = 0;
        let mut i_7622: i64 = 0;
        let mut m_7623: i64 = 0;
        let mut n_7624: i64 = 0;
        M_7609 = self.g_G_7134.r().m_.get();
        SH_7610 = self.g_G_7134.r().sh_.get();
        PD_7611 = self.g_G_7134.r().pd_.get();
        SN_7612 = self.g_G_7134.r().sn_.get();
        SL_7613 = self.g_G_7134.r().sl_.get();
        HA_7614 = self.g_G_7134.r().ha_.get();
        pd_7615 = self.g_P_7154.d[23].get();
        sn_7616 = self.g_P_7154.d[20].get();
        sl_7617 = (self.g_P_7154.d[22].get() * 0.62);
        ha_7618 = (self.g_P_7154.d[21].get() * 0.92);
        icy_7619 = (self.g_P_7154.d[22].get() > 0.3);
        i_7622 = (13 * 128);
        y_7621 = 13;;
        'l1: while (y_7621 < 64) {
            x_7620 = 0;;
            'l2: while (x_7620 < 128) {
                'c2: {
                    m_7623 = M_7609.geti(i_7622);;
                    if (m_7623 == 0) {
                        l_g_NN_7195.seti(i_7622, 0);;
                        break 'c2;
                    }
                    if (PD_7611.get(i_7622) < pd_7615) {
                        n_7624 = (60 + (if (icy_7619 && (PD_7611.get(i_7622) > (pd_7615 - 0.14))) { 4 } else { 1 }));;
                    } else {
                        if (SN_7612.get(i_7622) < sn_7616) {
                            n_7624 = (50 + (if (m_7623 == 7) { (1 + (i32i(SH_7610.geti(i_7622)) >> (1 & 31))) } else { (if (SH_7610.geti(i_7622) > 2) { 4 } else { (2 + (i32i((SH_7610.geti(i_7622) + 1)) >> (1 & 31))) }) }));;
                        } else {
                            if (SL_7613.get(i_7622) < sl_7617) {
                                n_7624 = (55 + (if (SH_7610.geti(i_7622) > 3) { 4 } else { (1 + SH_7610.geti(i_7622)) }));;
                            } else {
                                if (HA_7614.get(i_7622) < ha_7618) {
                                    n_7624 = (53 + (if (SH_7610.geti(i_7622) > 2) { 1 } else { 0 }));;
                                } else {
                                    n_7624 = ((m_7623 * 5) + SH_7610.geti(i_7622));;
                                }
                            }
                        }
                    }
                    l_g_NN_7195.seti(i_7622, n_7624);;
                }
                x_7620 = x_7620 + 1; i_7622 = i_7622 + 1;
            }
            y_7621 = y_7621 + 1;
        }
    }

    fn f_front_1167(&self, h_7642: i64, u_7643: f64, a_7644: f64, sd_7645: f64) {
        let l_g_YF_7207 = self.g_YF_7207.sl();
        let mut x_7646: i64 = 0;
        let mut y_7647: f64 = f64::NAN;
        let mut sc_7648: f64 = f64::NAN;
        y_7647 = (20.0 + (44.0 / (5.4 - (4.6 * u_7643))));
        sc_7648 = ((y_7647 - 20.0) / 38.0);
        self.g_BA_7205.set(h_7642, a_7644);;
        self.g_SZ_7206.set(h_7642, m::max(0.85, (0.35 + ((1.25 * sc_7648) * (0.6 + (0.4 * a_7644))))));;
        x_7646 = 0;;
        'l1: while (x_7646 < 128) {
            l_g_YF_7207.set(((h_7642 * 128) + x_7646), (y_7647 + (sc_7648 * (((((x_7646 - 58) as f64) * 0.06) + (2.6 * m::sin((((x_7646 as f64) * 0.043) + sd_7645)))) + (0.9 * m::sin((((x_7646 as f64) * 0.13) + (sd_7645 * 3.0))))))));;
            x_7646 = x_7646 + 1;
        }
    }

    fn f_fronts_1168(&self, k_7649: &R<S9>, s_7650: &R<S6>) {
        let mut i_7651: i64 = 0;
        let mut u_7652: f64 = f64::NAN;
        {  let t0 = {  let t1 = {  let t2 = {  let t3 = 0.0; self.g_BA_7205.set(3, t3); t3 }; self.g_BA_7205.set(2, t2); t2 }; self.g_BA_7205.set(1, t1); t1 }; self.g_BA_7205.set(0, t0); };
        if (self.g_P_7154.d[27].get() > 0.01) {
            i_7651 = 0;;
            'l1: while (i_7651 < 3) {
                u_7652 = self.f_m1_619(((s_7650.sgp_.get() * 0.5) + ((i_7651 as f64) / 3.0)), 1);;
                self.f_front_1167(i_7651, u_7652, ((self.g_P_7154.d[27].get() * self.f_smooth01_150_4(u_7652, 0, 0.1)) * 1.2), (((i_7651 as f64) * 1.9) + ((i64f(m::floor(((s_7650.sgp_.get() * 0.5) + ((i_7651 as f64) / 3.0)))) as f64) * 2.3)));
                i_7651 = i_7651 + 1;
            }
        }
        if (s_7650.bore_.get() < 1.0) {
            self.f_front_1167(3, s_7650.bore_.get(), ((((1.0 - self.g_P_7154.d[27].get()) * (1.0 - (0.6 * self.g_P_7154.d[26].get()))) * (1.0 - (0.4 * self.g_P_7154.d[2].get()))) * self.f_smooth01_150_4(s_7650.bore_.get(), 0, 0.06)), 0.6);
        }
    }

    fn f_breach_1170(&self, k_7693: &R<S9>, s_7694: &R<S6>) {
        let mut B_7695: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut i_7696: i64 = 0;
        let mut q_7697: [f64; 2] = <[f64; 2]>::u();
        let mut w_7698: f64 = f64::NAN;
        let mut F_7701: Ta<f32> = <Ta<f32>>::u();
        let mut O_7702: Ta<f32> = <Ta<f32>>::u();
        B_7695 = self.g_G_7134.r().brk_.get();
        w_7698 = s_7694.br_.get();
        F_7701 = self.g_G_7134.r().fl_.get();
        O_7702 = self.g_G_7134.r().fb_.get();
        i_7696 = 0;;
        'l1: while (i_7696 < B_7695.len()) {
            q_7697 = B_7695.get(i_7696);;
            { let t0 = q_7697[0]; let t1 = (O_7702.getf(q_7697[0]) - (0.5 * self.f_clamp_2_0((((w_7698 * 1.25) - q_7697[1]) * 4.0), 0, 1))); F_7701.setf(t0, t1); };
            i_7696 = i_7696 + 1;
        }
    }

    fn f_river_1169(&self, ph_7653: f64, t_7654: f64) {
        let l_g_NN_7195 = self.g_NN_7195.sl();
        let l_g_YF_7207 = self.g_YF_7207.sl();
        let mut R_7655: Arr<f64> = <Arr<f64>>::u();
        let mut FL_7656: Ta<f32> = <Ta<f32>>::u();
        let mut TX__7657: Ta<f32> = <Ta<f32>>::u();
        let mut TY__7658: Ta<f32> = <Ta<f32>>::u();
        let mut SEA_7659: Ta<f32> = <Ta<f32>>::u();
        let mut Z_7660: Ta<f32> = <Ta<f32>>::u();
        let mut DA_7661: Ta<f32> = <Ta<f32>>::u();
        let mut N_7662: Ta<f32> = <Ta<f32>>::u();
        let mut WM_7663: Ta<u8> = <Ta<u8>>::u();
        let mut M_7664: Ta<u8> = <Ta<u8>>::u();
        let mut lv_7665: f64 = f64::NAN;
        let mut ice_7666: f64 = f64::NAN;
        let mut slu_7667: f64 = f64::NAN;
        let mut chop_7668: f64 = f64::NAN;
        let mut rough_7669: f64 = f64::NAN;
        let mut mud_7670: f64 = f64::NAN;
        let mut foam_7671: f64 = f64::NAN;
        let mut sp_7672: f64 = f64::NAN;
        let mut still_7673: f64 = f64::NAN;
        let mut q_7674: i64 = 0;
        let mut i_7675: f64 = f64::NAN;
        let mut d_7676: f64 = f64::NAN;
        let mut n_7677: f64 = f64::NAN;
        let mut e_7678: f64 = f64::NAN;
        let mut f_7679: f64 = f64::NAN;
        let mut g_7680: i64 = 0;
        let mut a_7681: i64 = 0;
        let mut b_7682: i64 = 0;
        let mut v_7683: f64 = f64::NAN;
        let mut u_7684: f64 = f64::NAN;
        let mut L_7685: i64 = 0;
        let mut x_7686: i64 = 0;
        let mut y_7687: i64 = 0;
        let mut m_7688: f64 = f64::NAN;
        let mut z_7689: f64 = f64::NAN;
        let mut h_7690: i64 = 0;
        let mut W1_7691: i64 = 0;
        let mut roll_7692: f64 = f64::NAN;
        let mut n_3_10636: f64 = f64::NAN;
        let mut v_3_10638: f64 = f64::NAN;
        let mut v_4_10639: f64 = f64::NAN;
        let mut u_3_10641: f64 = f64::NAN;
        let mut e_2_10642: i64 = 0;
        let mut a_2_10644: i64 = 0;
        let mut a_3_10645: f64 = f64::NAN;
        let mut a_5_10647: f64 = f64::NAN;
        let mut g_2_10649: i64 = 0;
        let mut z_2_10652: i64 = 0;
        R_7655 = self.g_G_7134.r().rv_.get();
        FL_7656 = self.g_G_7134.r().fl_.get();
        TX__7657 = self.g_G_7134.r().tx_.get();
        TY__7658 = self.g_G_7134.r().ty_.get();
        SEA_7659 = self.g_G_7134.r().sea_.get();
        Z_7660 = self.g_G_7134.r().zo_.get();
        DA_7661 = self.g_G_7134.r().da_.get();
        N_7662 = self.g_G_7134.r().wn_.get();
        WM_7663 = self.g_G_7134.r().wm_.get();
        M_7664 = self.g_G_7134.r().m_.get();
        lv_7665 = self.g_P_7154.d[0].get();
        ice_7666 = (self.g_P_7154.d[26].get() * 0.1);
        slu_7667 = (1.1 - (self.g_P_7154.d[22].get() * 0.36));
        chop_7668 = (self.g_P_7154.d[5].get() * 0.2);
        rough_7669 = (1.35 + (self.g_P_7154.d[1].get() * 0.4));
        mud_7670 = self.g_P_7154.d[2].get();
        foam_7671 = (1.17 - (self.g_P_7154.d[1].get() * 0.2));
        sp_7672 = (t_7654 * (2.0 + (5.0 * self.g_P_7154.d[5].get())));
        still_7673 = ((1.0 - (0.5 * self.g_P_7154.d[12].get())) - (0.3 * self.g_P_7154.d[15].get()));
        L_7685 = R_7655.len();
        W1_7691 = 0;
        roll_7692 = ((self.g_P_7154.d[27].get() * 0.8) + (self.g_P_7154.d[5].get() * 0.3));
        q_7674 = 0;;
        'l1: while (q_7674 < L_7685) {
            'c1: {
                i_7675 = R_7655.get(q_7674);;
                d_7676 = (lv_7665 - FL_7656.getf(i_7675));;
                if (d_7676 <= 0.0) {
                    WM_7663.setif(i_7675, 0);;
                    if (((((d_7676 > (-0.07)) && (M_7664.getif(i_7675) < 5)) && (l_g_NN_7195.getif(i_7675) >= 15)) && (l_g_NN_7195.getif(i_7675) < 25)) && ((l_g_NN_7195.getif(i_7675) % 5) > 0)) {
                        { let t0 = i_7675; let t1 = l_g_NN_7195.getif(t0); let t2 = (t1 - 1); l_g_NN_7195.setif(t0, t2);  };
                    }
                    break 'c1;
                }
                WM_7663.setif(i_7675, 1);;
                y_7687 = (i32f(i_7675) >> (7 & 31));;
                x_7686 = (i32f(i_7675) & i32i(127));;
                if (SEA_7659.getf(i_7675) > 0.5) {
                    n_7677 = self.f_sm__1109_0(&N_7662, ((((x_7686 as f64) * 0.62) + (if ((i32i(y_7687) & i32i(1)) != 0) { sp_7672 } else { ((-sp_7672) * 0.6) })) + ((y_7687 * 37) as f64)), (((y_7687 * 9) as f64) + (t_7654 * 0.5)));;
                    v_7683 = ((0.44 + (((n_7677 - 0.5) * 1.2) * still_7673)) - (((y_7687 - 23) as f64) * 0.02));;
                    if (n_7677 > (((0.9 - (self.g_P_7154.d[1].get() * 0.2)) - (if (y_7687 > 25) { 0.04 } else { 0.0 })) + ((if (still_7673 < 0.6) { 1 } else { 0 }) as f64))) {
                        l_g_NN_7195.setif(i_7675, 93);;
                        break 'c1;
                    }
                    l_g_NN_7195.setif(i_7675, (85 + (if (v_7683 < 0.0) { 0 } else { (if (v_7683 > 0.79) { 3 } else { i64f(m::floor((v_7683 * 5.0))) }) })));;
                    break 'c1;
                }
                u_7684 = (TY__7658.getf(i_7675) - ph_7653);;
                e_7678 = TX__7657.getf(i_7675);;
                a_7681 = i64f(m::floor(u_7684));;
                u_7684 = (u_7684 - (a_7681 as f64));;
                a_2_10644 = i32i(i32i((i32i(a_7681) & i32i(63))) << (8 & 31));;
                b_7682 = (i32i((a_2_10644 + 256)) & i32i(16128));;
                g_7680 = i64f(m::floor(e_7678));;
                f_7679 = (e_7678 - (g_7680 as f64));;
                g_7680 = (i32i(g_7680) & i32i(255));;
                e_2_10642 = (i32i((g_7680 + 1)) & i32i(255));;
                n_3_10636 = ((((N_7662.get((a_2_10644 + g_7680)) * (1.0 - f_7679)) + (N_7662.get((a_2_10644 + e_2_10642)) * f_7679)) * (1.0 - u_7684)) + (((N_7662.get((b_7682 + g_7680)) * (1.0 - f_7679)) + (N_7662.get((b_7682 + e_2_10642)) * f_7679)) * u_7684));;
                g_2_10649 = (i32i(((g_7680 * 3) + 71)) & i32i(255));;
                v_3_10638 = ((N_7662.get(((i32i((a_2_10644 + 5632)) & i32i(16128)) + g_2_10649)) * (1.0 - u_7684)) + (N_7662.get(((i32i((b_7682 + 5632)) & i32i(16128)) + g_2_10649)) * u_7684));;
                a_3_10645 = DA_7661.getf(i_7675);;
                if (a_3_10645 < 1.0) {
                    n_3_10636 = (0.5 + ((n_3_10636 - 0.5) * a_3_10645));;
                    v_3_10638 = (0.5 + ((v_3_10638 - 0.5) * a_3_10645));;
                }
                if (d_7676 < (ice_7666 + (((v_3_10638 - 0.5) * ice_7666) * 1.6))) {
                    l_g_NN_7195.setif(i_7675, (if (d_7676 < (ice_7666 * 0.45)) { 64 } else { 63 }));;
                    break 'c1;
                }
                if (v_3_10638 > slu_7667) {
                    l_g_NN_7195.setif(i_7675, 57);;
                    break 'c1;
                }
                z_7689 = (Z_7660.getf(i_7675) + ((n_3_10636 - 0.5) * 0.9));;
                z_2_10652 = (if (z_7689 < 0.0) { 0 } else { (if (z_7689 > 3.9) { 3 } else { i64f(m::floor(z_7689)) }) });;
                m_7688 = (if ((d_7676 < 0.07) && (mud_7670 < 0.5)) { 80.0 } else { vg(&self.g_ZN_7208, z_2_10652) });;
                h_7690 = 0;;
                'l2: while (h_7690 < 4) {
                    'c2: {
                        a_5_10647 = self.g_BA_7205.get(h_7690);;
                        if (a_5_10647 < 0.02) {
                            break 'c2;
                        }
                        u_3_10641 = ((l_g_YF_7207.get(((h_7690 * 128) + x_7686)) - (y_7687 as f64)) / self.g_SZ_7206.get(h_7690));;
                        if ((u_3_10641 < (-1.7)) || (u_3_10641 > 9.0)) {
                            break 'c2;
                        }
                        W1_7691 = (if (u_3_10641 < 0.0) { (if ((v_3_10638 > 0.7) && (y_7687 > 38)) { 3 } else { 1 }) } else { (if (u_3_10641 < 1.2) { 2 } else { (if (u_3_10641 < 2.6) { 3 } else { (if (u_3_10641 < 4.8) { 0 } else { (if (u_3_10641 < 5.8) { 4 } else { (if (u_3_10641 < 8.0) { 0 } else { 4 }) }) }) }) }) });;
                        if ((y_7687 < 38) && (W1_7691 > 2)) {
                            W1_7691 = 0;;
                        }
                        if ((W1_7691 == 2) && (v_3_10638 < (0.32 - (a_5_10647 * 0.14)))) {
                            W1_7691 = 3;;
                        }
                        if ((a_5_10647 < 0.6) && (v_3_10638 > (0.14 + (a_5_10647 * 1.25)))) {
                            W1_7691 = 0;;
                        }
                        if (W1_7691 != 0) {
                            break 'l2;
                        }
                    }
                    h_7690 = h_7690 + 1;
                }
                if ((h_7690 < 4) && (W1_7691 != 0)) {
                    l_g_NN_7195.setf(i_7675, (if (W1_7691 == 1) { (m_7688 + ((if (v_3_10638 > 0.52) { 1 } else { 0 }) as f64)) } else { (if (W1_7691 == 2) { ((93 + (if (n_3_10636 > 0.45) { 1 } else { 0 })) as f64) } else { (if (W1_7691 == 3) { (if (v_3_10638 > 0.56) { 92.0 } else { (m_7688 + 4.0) }) } else { (m_7688 + 3.0) }) }) }));;
                    W1_7691 = 0;;
                    break 'c1;
                }
                if (((((v_3_10638 * 0.6) + (n_3_10636 * 0.5)) + (if (d_7676 < 0.025) { 0.1 } else { 0.0 })) + (chop_7668 * (if (n_3_10636 > 0.62) { 0.9 } else { (-0.3) }))) > foam_7671) {
                    l_g_NN_7195.setif(i_7675, (90 + (if (v_3_10638 > 0.6) { 4 } else { 2 })));;
                    break 'c1;
                }
                v_4_10639 = (((0.44 + ((((n_3_10636 - 0.5) * rough_7669) + ((v_3_10638 - 0.5) * 0.3)) * still_7673)) + (chop_7668 * (v_3_10638 - 0.5))) - (d_7676 * 0.12));;
                l_g_NN_7195.setf(i_7675, (m_7688 + ((if (v_4_10639 < 0.0) { 0 } else { (if (v_4_10639 > 0.99) { 4 } else { i64f(m::floor((v_4_10639 * 5.0))) }) }) as f64)));;
            }
            q_7674 = q_7674 + 1;
        }
    }

    fn f_gust_1129_0(&self, s_7414: &R<S6>, x_7415: i64) -> f64 {
        let mut p_7416: f64 = f64::NAN;
        p_7416 = self.f_m1_619((s_7414.gt_.get() - ((x_7415 as f64) / 210.0)), 1);
        return (self.f_smooth01_150_4(p_7416, 0, 0.24) * (1.0 - self.f_smooth01_150_3(p_7416, 0.45, 0.9)));
    }

    fn f_sm__1109_2(&self, N_7285: &Ta<f32>, x_7286: i64, y_7287: i64) -> f64 {
        let mut xi_7288: i64 = 0;
        let mut yi_7289: i64 = 0;
        let mut u_7290: i64 = 0;
        let mut v_7291: i64 = 0;
        let mut a_7292: i64 = 0;
        let mut b_7293: i64 = 0;
        let mut z_7294: i64 = 0;
        xi_7288 = x_7286;
        yi_7289 = y_7287;
        u_7290 = (x_7286 - xi_7288);
        v_7291 = (y_7287 - yi_7289);
        a_7292 = i32i(i32i((i32i(yi_7289) & i32i(63))) << (8 & 31));
        b_7293 = i32i(i32i((i32i((yi_7289 + 1)) & i32i(63))) << (8 & 31));
        z_7294 = (i32i((xi_7288 + 1)) & i32i(255));
        xi_7288 = (i32i(xi_7288) & i32i(255));;
        return ((((N_7285.get((a_7292 + xi_7288)) * ((1 - u_7290) as f64)) + (N_7285.get((a_7292 + z_7294)) * (u_7290 as f64))) * ((1 - v_7291) as f64)) + (((N_7285.get((b_7293 + xi_7288)) * ((1 - u_7290) as f64)) + (N_7285.get((b_7293 + z_7294)) * (u_7290 as f64))) * (v_7291 as f64)));
    }

    fn f_combed_1166(&self, s_7625: &R<S6>, t_7626: f64) {
        let l_g_NN_7195 = self.g_NN_7195.sl();
        let mut B_7627: Arr<f64> = <Arr<f64>>::u();
        let mut L_7628: i64 = 0;
        let mut q_7629: i64 = 0;
        let mut i_7630: f64 = f64::NAN;
        let mut x_7631: i64 = 0;
        let mut y_7632: i64 = 0;
        let mut n_7633: i64 = 0;
        let mut m_7634: i64 = 0;
        let mut a_7635: f64 = f64::NAN;
        let mut g_7636: f64 = f64::NAN;
        let mut base_7637: f64 = f64::NAN;
        let mut v_7638: f64 = f64::NAN;
        let mut hx_7639: Ta<f32> = <Ta<f32>>::u();
        let mut j_7640: i64 = 0;
        let mut u_7641: f64 = f64::NAN;
        let mut j_2_10616: i64 = 0;
        let mut j_3_10617: i64 = 0;
        let mut g_2_10624: i64 = 0;
        let mut g_3_10625: i64 = 0;
        let mut v_2_10627: i64 = 0;
        B_7627 = self.g_G_7134.r().bed_.get();
        L_7628 = B_7627.len();
        a_7635 = ((self.g_P_7154.d[5].get() * (1.0 - (0.6 * self.g_P_7154.d[29].get()))) * 0.8);
        base_7637 = ((0.62 * (1.0 - (0.7 * self.g_P_7154.d[12].get()))) * (1.0 - self.g_P_7154.d[29].get()));
        hx_7639 = Ta::<f32>::new(150.0);
        j_7640 = 0;;
        'l1: while (j_7640 < 150) {
            { let t0 = j_7640; let t1 = self.f_gust_1129_0(&s_7625, j_7640); hx_7639.set(t0, t1); };
            j_7640 = j_7640 + 1;
        }
        q_7629 = 0;;
        'l2: while (q_7629 < L_7628) {
            'c2: {
                i_7630 = B_7627.get(q_7629);;
                n_7633 = l_g_NN_7195.getif(i_7630);;
                m_7634 = self.g_G_7134.r().m_.r().getif(i_7630);;
                if ((n_7633 < (m_7634 * 5)) || (n_7633 > ((m_7634 * 5) + 4))) {
                    break 'c2;
                }
                y_7632 = (i32f(i_7630) >> (7 & 31));;
                x_7631 = (i32f(i_7630) & i32i(127));;
                u_7641 = self.f_sm__1109_2(&self.g_G_7134.r().nb_.get(), x_7631, (y_7632 * 2));;
                j_2_10616 = i64f(m::floor((((x_7631 as f64) + (((y_7632 - 20) as f64) * 0.5)) + (14.0 * u_7641))));;
                g_7636 = hx_7639.get((if (j_2_10616 < 0) { 0 } else { (if (j_2_10616 > 149) { 149 } else { j_2_10616 }) }));;
                v_7638 = (m::sin((((t_7626 * 0.8) - (((x_7631 as f64) * 0.085) / (0.35 + (((y_7632 - 20) as f64) * 0.02)))) + ((y_7632 as f64) * 0.33))) * base_7637);;
                v_2_10627 = (if (v_7638 > 0.3) { 1 } else { 0 });;
                g_2_10624 = (v_2_10627 + i64f(m::floor((g_7636 * ((m::min(1.2, a_7635) * 2.5) + ((u_7641 - 0.5) * 1.6))))));;
                if ((m_7634 == 7) && (self.g_G_7134.r().sh_.r().getif(i_7630) < 2)) {
                    g_2_10624 = (if (g_2_10624 > 1) { 1 } else { 0 });;
                }
                g_3_10625 = (n_7633 + g_2_10624);;
                j_3_10617 = ((m_7634 * 5) + (if (self.g_G_7134.r().sh_.r().getif(i_7630) > 2) { 4 } else { (if (self.g_G_7134.r().sh_.r().getif(i_7630) > 1) { 3 } else { 2 }) }));;
                l_g_NN_7195.setif(i_7630, (if (g_3_10625 > j_3_10617) { n_7633.max(j_3_10617) } else { g_3_10625 }));;
            }
            q_7629 = q_7629 + 1;
        }
    }

    fn f_shadeAt_1164(&self, x_7606: i64, y_7607: i64, off_7608: f64) -> f64 {
        return self.f_clamp_2_0(((self.f_sm__1109_0(&self.g_G_7134.r().nb_.get(), ((((x_7606 as f64) * 0.45) - ((y_7607 as f64) * 0.35)) - off_7608), (((y_7607 as f64) * 0.5) + 9.0)) - 0.46) * 9.0), 0, 1);
    }

    fn f_cloudShade_1174(&self, s_7753: &R<S6>) {
        let l_g_CSH_7216 = self.g_CSH_7216.sl();
        let mut x_7754: i64 = 0;
        let mut y_7755: i64 = 0;
        let mut i_7756: i64 = 0;
        let mut q_7757: f64 = f64::NAN;
        let mut L_7758: f64 = f64::NAN;
        let mut g_7759: f64 = f64::NAN;
        let mut off_7760: f64 = f64::NAN;
        let mut sh_7761: f64 = f64::NAN;
        let mut g_2_10686: f64 = f64::NAN;
        i_7756 = (13 * 128);
        q_7757 = 0.0;
        off_7760 = (s_7753.dd_.get() * 0.5);
        sh_7761 = self.g_P_7154.d[14].get();
        y_7755 = 13;;
        'l1: while (y_7755 < 64) {
            x_7754 = 0;;
            'l2: while (x_7754 < 128) {
                if !((i32i(x_7754) & i32i(1)) != 0) {
                    q_7757 = self.f_shadeAt_1164(x_7754, y_7755, off_7760);;
                }
                L_7758 = ((((x_7754 as f64) - s_7753.sunx_.get()) - (((y_7755 - 42) as f64) * 0.2)) / 19.0);;
                g_7759 = (((y_7755 - 42) as f64) / 9.0);;
                g_2_10686 = ((L_7758 * L_7758) + (g_7759 * g_7759));;
                { let t0 = i_7756; let t1 = (1.0 - (((sh_7761 * m::min(0.95, q_7757)) * (if (g_2_10686 > 1.2) { 1.0 } else { self.f_smooth01_150_3(g_2_10686, 0.7, 1.2) })) * 0.66)); l_g_CSH_7216.set(t0, t1); };
                x_7754 = x_7754 + 1; i_7756 = i_7756 + 1;
            }
            y_7755 = y_7755 + 1;
        }
    }

    fn f_relight_1172(&self, A_7715: &Ta<f32>, B_7716: &Ta<f32>, L__7717: &Ta<f32>, q_7718: f64, dim_7719: f64, CS_7720: &Ta<f32>, first_7721: bool) {
        let l_g_NN_7195 = self.g_NN_7195.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7722: i64 = 0;
        let mut n_7723: i64 = 0;
        let mut j_7724: i64 = 0;
        let mut L_7725: f64 = f64::NAN;
        let mut K_7726: f64 = f64::NAN;
        j_7724 = ((13 * 128) * 3);
        i_7722 = (13 * 128);;
        'l1: while (i_7722 < 8192) {
            'c1: {
                n_7723 = l_g_NN_7195.geti(i_7722);;
                if ((n_7723 == 0) || (n_7723 > 69)) {
                    break 'c1;
                }
                L_7725 = (L__7717.get(i_7722) * dim_7719);;
                n_7723 = (n_7723 * 3);;
                if CS_7720.clone().some() {
                    L_7725 = (L_7725 * CS_7720.get(i_7722));;
                }
                K_7726 = ((1.0 - L_7725) * q_7718);;
                L_7725 = (L_7725 * q_7718);;
                if first_7721 {
                    l_g_fb_5.set(j_7724, ((A_7715.get(n_7723) * K_7726) + (B_7716.get(n_7723) * L_7725)));;
                    l_g_fb_5.set((j_7724 + 1), ((A_7715.get((n_7723 + 1)) * K_7726) + (B_7716.get((n_7723 + 1)) * L_7725)));;
                    l_g_fb_5.set((j_7724 + 2), ((A_7715.get((n_7723 + 2)) * K_7726) + (B_7716.get((n_7723 + 2)) * L_7725)));;
                } else {
                    { let t0 = j_7724; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((A_7715.get(n_7723) * K_7726) + (B_7716.get(n_7723) * L_7725))); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7724 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((A_7715.get((n_7723 + 1)) * K_7726) + (B_7716.get((n_7723 + 1)) * L_7725))); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7724 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((A_7715.get((n_7723 + 2)) * K_7726) + (B_7716.get((n_7723 + 2)) * L_7725))); l_g_fb_5.set(t6, t8);  };
                }
            }
            i_7722 = i_7722 + 1; j_7724 = (j_7724 + 3);;
        }
    }

    fn f_mirror_1173(&self, s_7727: &R<S6>, F_7728: &R<S10>, CS_7729: &Ta<f32>) {
        let l_g_SR_7175 = self.g_SR_7175.sl();
        let l_g_NN_7195 = self.g_NN_7195.sl();
        let l_g_MJ_7196 = self.g_MJ_7196.sl();
        let l_g_PJ_7197 = self.g_PJ_7197.sl();
        let l_g_BW_7194 = self.g_BW_7194.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut R_7730: Arr<f64> = <Arr<f64>>::u();
        let mut q_7731: i64 = 0;
        let mut i_7732: f64 = f64::NAN;
        let mut j_7733: i64 = 0;
        let mut n_7734: i64 = 0;
        let mut m_7735: f64 = f64::NAN;
        let mut h_7736: f64 = f64::NAN;
        let mut y_7737: i64 = 0;
        let mut L_7738: i64 = 0;
        let mut su_7739: f64 = f64::NAN;
        let mut w1_7740: f64 = f64::NAN;
        let mut w2_7741: f64 = f64::NAN;
        let mut w3_7742: f64 = f64::NAN;
        let mut A_7743: Arr<f64> = <Arr<f64>>::u();
        let mut B_7744: Arr<f64> = <Arr<f64>>::u();
        let mut D_7745: [f64; 3] = <[f64; 3]>::u();
        let mut p_7746: f64 = f64::NAN;
        let mut r_7747: Ta<f32> = <Ta<f32>>::u();
        let mut a_7748: f64 = f64::NAN;
        let mut c0_7749: f64 = f64::NAN;
        let mut c1_7750: f64 = f64::NAN;
        let mut c2_7751: f64 = f64::NAN;
        let mut z_7752: i64 = 0;
        let mut w1_2_10665: f64 = f64::NAN;
        let mut c0_2_10666: f64 = f64::NAN;
        let mut c1_2_10667: f64 = f64::NAN;
        let mut c2_2_10668: f64 = f64::NAN;
        let mut y_2_10669: i64 = 0;
        let mut a_3_10671: f64 = f64::NAN;
        let mut a_4_10672: f64 = f64::NAN;
        let mut a_5_10673: f64 = f64::NAN;
        let mut a_6_10674: f64 = f64::NAN;
        let mut j_3_10676: i64 = 0;
        let mut j_4_10677: f64 = f64::NAN;
        R_7730 = self.g_G_7134.r().rv_.get();
        L_7738 = R_7730.len();
        su_7739 = self.f_smooth01_150_3(self.g_P_7154.d[6].get(), 0.3, 0.85);
        w1_7740 = (s_7727.hw_.r().get(1) * (0.12 + (0.75 * su_7739)));
        w2_7741 = (s_7727.hw_.r().get(2) * (0.14 + (0.62 * su_7739)));
        w3_7742 = ((self.g_P_7154.d[15].get() * (0.12 + (0.12 * self.g_P_7154.d[30].get()))) + (F_7728.a_.get() * 0.5));
        A_7743 = (if (self.g_SK_7155.r().get(1)).some() { self.g_SK_7155.r().at(1).get(4) } else { Arr::<f64>::of(vec![0.0, 0.0, 0.0]) });
        B_7744 = (if (self.g_SK_7155.r().get(2)).some() { self.g_SK_7155.r().at(2).get(4) } else { Arr::<f64>::of(vec![0.0, 0.0, 0.0]) });
        D_7745 = [250.0, 222.0, 236.0];
        r_7747 = Ta::<f32>::new(((64 * 3) as f64));
        c0_7749 = 1e-7;
        c1_7750 = 1e-7;
        c2_7751 = 1e-7;
        w1_2_10665 = m::min(0.9, w1_7740);;
        y_7737 = 22;;
        'l1: while (y_7737 < 64) {
            a_7748 = ((22.0 - 2.5) - (((y_7737 - 22) as f64) * 0.44));;
            j_7733 = i64f(m::floor(a_7748));;
            a_7748 = (a_7748 - (j_7733 as f64));;
            z_7752 = 0;;
            'l2: while (z_7752 < 3) {
                r_7747.set(((y_7737 * 3) + z_7752), ((l_g_SR_7175.get(((j_7733 * 3) + z_7752)) * (1.0 - a_7748)) + (l_g_SR_7175.get((((j_7733 * 3) + 3) + z_7752)) * a_7748)));;
                z_7752 = z_7752 + 1;
            }
            y_7737 = y_7737 + 1;
        }
        q_7731 = 0;;
        'l3: while (q_7731 < L_7738) {
            'c3: {
                i_7732 = R_7730.get(q_7731);;
                n_7734 = l_g_NN_7195.getif(i_7732);;
                if (n_7734 < 70) {
                    break 'c3;
                }
                y_2_10669 = (i32f(i_7732) >> (7 & 31));;
                m_7735 = l_g_MJ_7196.get(n_7734);;
                h_7736 = (1.0 - m_7735);;
                p_7746 = l_g_PJ_7197.get(n_7734);;
                j_3_10676 = (n_7734 * 3);;
                y_2_10669 = (y_2_10669 * 3);;
                a_3_10671 = (0.9 + (p_7746 * 0.22));;
                if CS_7729.clone().some() {
                    h_7736 = (h_7736 * (1.0 - ((1.0 - CS_7729.getf(i_7732)) * 0.55)));;
                }
                c0_2_10666 = ((l_g_BW_7194.get(j_3_10676) * h_7736) + ((r_7747.get(y_2_10669) * m_7735) * a_3_10671));;
                c1_2_10667 = ((l_g_BW_7194.get((j_3_10676 + 1)) * h_7736) + ((r_7747.get((y_2_10669 + 1)) * m_7735) * a_3_10671));;
                c2_2_10668 = ((l_g_BW_7194.get((j_3_10676 + 2)) * h_7736) + ((r_7747.get((y_2_10669 + 2)) * m_7735) * a_3_10671));;
                if (w1_2_10665 > 0.003) {
                    a_4_10672 = m::min(0.92, (((w1_2_10665 * self.g_G_7134.r().p1_.r().getf(i_7732)) * p_7746) * 1.5));;
                    c0_2_10666 = (c0_2_10666 + ((A_7743.get(0) - c0_2_10666) * a_4_10672));;
                    c1_2_10667 = (c1_2_10667 + ((A_7743.get(1) - c1_2_10667) * a_4_10672));;
                    c2_2_10668 = (c2_2_10668 + ((A_7743.get(2) - c2_2_10668) * a_4_10672));;
                }
                if (w2_7741 > 0.003) {
                    a_5_10673 = m::min(0.92, (((w2_7741 * self.g_G_7134.r().p2_.r().getf(i_7732)) * p_7746) * 1.6));;
                    c0_2_10666 = (c0_2_10666 + ((B_7744.get(0) - c0_2_10666) * a_5_10673));;
                    c1_2_10667 = (c1_2_10667 + ((B_7744.get(1) - c1_2_10667) * a_5_10673));;
                    c2_2_10668 = (c2_2_10668 + ((B_7744.get(2) - c2_2_10668) * a_5_10673));;
                }
                if (w3_7742 > 0.003) {
                    a_6_10674 = m::min(0.8, (((w3_7742 * self.g_G_7134.r().p3_.r().getf(i_7732)) * p_7746) * 1.5));;
                    c0_2_10666 = (c0_2_10666 + ((D_7745[0] - c0_2_10666) * a_6_10674));;
                    c1_2_10667 = (c1_2_10667 + ((D_7745[1] - c1_2_10667) * a_6_10674));;
                    c2_2_10668 = (c2_2_10668 + ((D_7745[2] - c2_2_10668) * a_6_10674));;
                }
                j_4_10677 = (i_7732 * 3.0);;
                l_g_fb_5.setf(j_4_10677, c0_2_10666);;
                l_g_fb_5.setf((j_4_10677 + 1.0), c1_2_10667);;
                l_g_fb_5.setf((j_4_10677 + 2.0), c2_2_10668);;
            }
            q_7731 = q_7731 + 1;
        }
    }

    fn f_land_1175(&self, k_7762: &R<S9>, s_7763: &R<S6>, F_7764: &R<S10>) {
        let mut h_7765: i64 = 0;
        let mut one_7766: bool = false;
        let mut cs_7767: Ta<f32> = <Ta<f32>>::u();
        one_7766 = true;
        cs_7767 = (if (self.g_P_7154.d[14].get() > 0.01) { self.g_CSH_7216.clone() } else { <Ta<f32>>::u() });
        self.f_pals_1162();
        self.f_wear_1165();
        self.f_fronts_1168(&k_7762, &s_7763);
        self.f_breach_1170(&k_7762, &s_7763);
        self.f_river_1169(s_7763.wp_.get(), k_7762.t_.get());
        self.f_combed_1166(&s_7763, k_7762.t_.get());
        if cs_7767.clone().some() {
            self.f_cloudShade_1174(&s_7763);
        }
        h_7765 = 0;;
        'l1: while (h_7765 < 3) {
            if (s_7763.hw_.r().get(h_7765) > 0.001) {
                self.f_relight_1172(&self.g_PA_7192.get(h_7765), &self.g_PB_7193.get(h_7765), &self.g_G_7134.r().L_.r().get(h_7765), s_7763.hw_.r().get(h_7765), (if (h_7765 != 0) { 1.0 } else { (1.0 - self.g_P_7154.d[24].get()) }), &cs_7767, one_7766);
                one_7766 = false;;
            }
            h_7765 = h_7765 + 1;
        }
        self.f_mirror_1173(&s_7763, &F_7764, &cs_7767);
    }

    fn f_lit_1140_0(&self, c_7458: [f64; 3], L_7459: [f64; 3], bo_7460: f64) -> Arr<f64> {
        let mut r_7461: Arr<f64> = <Arr<f64>>::u();
        let mut i_7462: i64 = 0;
        let mut j_7463: i64 = 0;
        let mut m_7464: f64 = f64::NAN;
        let mut w_7465: f64 = f64::NAN;
        let mut l_7466: f64 = f64::NAN;
        let mut u_7467: f64 = f64::NAN;
        let mut q_7468: f64 = f64::NAN;
        let mut j_3_10561: i64 = 0;
        r_7461 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7464 = (((c_7458[0] * 0.3) + (c_7458[1] * 0.55)) + (c_7458[2] * 0.15));
        i_7462 = 0;;
        'l1: while (i_7462 < 3) {
            'c1: {
                w_7465 = self.g_HWT_7157.r().get(i_7462);;
                if (w_7465 < 0.001) {
                    break 'c1;
                }
                l_7466 = vg(&L_7459, i_7462);;
                q_7468 = (if (i_7462 != 0) { 0.74 } else { 0.97 });;
                j_7463 = 0;;
                'l2: while (j_7463 < 3) {
                    u_7467 = ((vg(&c_7458, j_7463) * q_7468) + (m_7464 * (1.0 - q_7468)));;
                    { let t0 = j_7463; let t1 = r_7461.get(t0); let t2 = (t1 + (((w_7465 * u_7467) * (((self.g_SK_7155.r().at(i_7462).at(3).get(j_7463) * (1.0 - l_7466)) * (if (i_7462 != 0) { { let t3 = bo_7460; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7155.r().at(i_7462).at(4).get(j_7463) * l_7466))) / 255.0)); r_7461.set(t0, t2);  };
                    j_7463 = j_7463 + 1;
                }
            }
            i_7462 = i_7462 + 1;
        }
        j_3_10561 = 0;;
        'l3: while (j_3_10561 < 3) {
            r_7461.set(j_3_10561, m::min(255.0, r_7461.get(j_3_10561)));;
            j_3_10561 = j_3_10561 + 1;
        }
        return r_7461.clone();
    }

    fn f_lit_1140_1(&self, c_7458: &Arr<f64>, L_7459: [f64; 3], bo_7460: f64) -> Arr<f64> {
        let mut r_7461: Arr<f64> = <Arr<f64>>::u();
        let mut i_7462: i64 = 0;
        let mut j_7463: i64 = 0;
        let mut m_7464: f64 = f64::NAN;
        let mut w_7465: f64 = f64::NAN;
        let mut l_7466: f64 = f64::NAN;
        let mut u_7467: f64 = f64::NAN;
        let mut q_7468: f64 = f64::NAN;
        let mut j_3_10561: i64 = 0;
        r_7461 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7464 = (((c_7458.get(0) * 0.3) + (c_7458.get(1) * 0.55)) + (c_7458.get(2) * 0.15));
        i_7462 = 0;;
        'l1: while (i_7462 < 3) {
            'c1: {
                w_7465 = self.g_HWT_7157.r().get(i_7462);;
                if (w_7465 < 0.001) {
                    break 'c1;
                }
                l_7466 = vg(&L_7459, i_7462);;
                q_7468 = (if (i_7462 != 0) { 0.74 } else { 0.97 });;
                j_7463 = 0;;
                'l2: while (j_7463 < 3) {
                    u_7467 = ((c_7458.get(j_7463) * q_7468) + (m_7464 * (1.0 - q_7468)));;
                    { let t0 = j_7463; let t1 = r_7461.get(t0); let t2 = (t1 + (((w_7465 * u_7467) * (((self.g_SK_7155.r().at(i_7462).at(3).get(j_7463) * (1.0 - l_7466)) * (if (i_7462 != 0) { { let t3 = bo_7460; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7155.r().at(i_7462).at(4).get(j_7463) * l_7466))) / 255.0)); r_7461.set(t0, t2);  };
                    j_7463 = j_7463 + 1;
                }
            }
            i_7462 = i_7462 + 1;
        }
        j_3_10561 = 0;;
        'l3: while (j_3_10561 < 3) {
            r_7461.set(j_3_10561, m::min(255.0, r_7461.get(j_3_10561)));;
            j_3_10561 = j_3_10561 + 1;
        }
        return r_7461.clone();
    }

    fn f_tint_1142(&self, c_7474: &Arr<f64>, l_7475: [f64; 3]) -> Arr<f64> {
        return self.f_lit_1140_1(&self.f_C_1(&c_7474), { let t0 = l_7475; if t0.some() { t0 } else { [0.9, 0.35, 0.55] } }, 1.4);
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_8112: Arr<f64> = <Arr<f64>>::u();
        c_2_8112 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_3(i64f(m::round((c_2_8112.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_3(i64f(m::round((c_2_8112.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_3(i64f(m::round((c_2_8112.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_puff_659_2(&self, cx_4311: f64, cy_4312: i64, r_4313: f64, col_4314: &Arr<f64>, a_4315: f64) {
        let mut x_4316: i64 = 0;
        let mut y_4317: i64 = 0;
        let mut d_4318: f64 = f64::NAN;
        let mut x0_4319: i64 = 0;
        let mut x1_4320: f64 = f64::NAN;
        let mut y1_4321: f64 = f64::NAN;
        let mut q_4322: f64 = f64::NAN;
        let mut col_2_9543: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9543 = self.f_C_1(&col_4314);;
        x0_4319 = 0.max(i64f(m::floor((cx_4311 - r_4313))));
        x1_4320 = m::min(((128 - 1) as f64), (cx_4311 + r_4313));
        y1_4321 = m::min(((64 - 1) as f64), ((cy_4312 as f64) + r_4313));
        q_4322 = ((1.0 / r_4313) / r_4313);
        y_4317 = 0.max(i64f(m::floor(((cy_4312 as f64) - r_4313))));;
        'l1: while ((y_4317 as f64) <= y1_4321) {
            x_4316 = x0_4319;;
            'l2: while ((x_4316 as f64) <= x1_4320) {
                d_4318 = (((((x_4316 as f64) - cx_4311) * ((x_4316 as f64) - cx_4311)) + (((y_4317 - cy_4312) * (y_4317 - cy_4312)) as f64)) * q_4322);;
                if (d_4318 < 1.0) {
                    self.f_bl3_618((((y_4317 * 128) + x_4316) * 3), &col_2_9543, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
                }
                x_4316 = x_4316 + 1;
            }
            y_4317 = y_4317 + 1;
        }
    }

    fn f_beacon_1197(&self, k_7972: &R<S9>, s_7973: &R<S6>) {
        let mut c_7974: Arr<f64> = <Arr<f64>>::u();
        let mut r_7975: Arr<f64> = <Arr<f64>>::u();
        let mut z_7976: f64 = f64::NAN;
        let mut a_7977: f64 = f64::NAN;
        let mut j_7978: i64 = 0;
        let mut c_2_10776: Arr<f64> = <Arr<f64>>::u();
        let mut r_2_10777: Arr<f64> = <Arr<f64>>::u();
        let mut j_2_10778: i64 = 0;
        c_7974 = self.f_lit_1140_0(self.g_MT_7128.at(2).d_.r().get(1), [1.0, 0.5, 0.65], 1.3);
        r_7975 = self.f_tint_1142(&Arr::of(vec![232.0, 92.0, 92.0]), [0.95, 0.4, 0.5]);
        z_7976 = self.f_clamp_2_1(((self.g_P_7154.d[12].get() * 0.75) + (self.g_P_7154.d[13].get() * 0.55)), 0, 0.85);
        a_7977 = (s_7973.lm_.get() * m::sq((0.5 + (0.5 * m::sin((k_7972.t_.get() * 0.8))))));
        c_2_10776 = self.f_mix_4(&c_7974, &self.g_CUR_7156.r().get(5), z_7976);;
        r_2_10777 = self.f_mix_4(&r_7975, &self.g_CUR_7156.r().get(5), z_7976);;
        j_7978 = 0;;
        'l1: while (j_7978 < 6) {
            self.f_px_20_0(13, (14 + j_7978), &(if ((j_7978 == 2) || (j_7978 == 3)) { r_2_10777.clone() } else { c_2_10776.clone() }), f64::NAN);
            self.f_px_20_0(14, (14 + j_7978), &self.f_scl_5(&(if ((j_7978 == 2) || (j_7978 == 3)) { r_2_10777.clone() } else { c_2_10776.clone() }), 0.86), f64::NAN);
            j_7978 = j_7978 + 1;
        }
        self.f_px_20_0(13, 13, &r_2_10777, f64::NAN);
        self.f_px_20_0(14, 13, &r_2_10777, f64::NAN);
        if (s_7973.lm_.get() > 0.02) {
            self.f_px_20_0(13, 14, &Arr::of(vec![255.0, 232.0, 160.0]), s_7973.lm_.get());
            self.f_px_20_0(14, 14, &Arr::of(vec![255.0, 232.0, 160.0]), s_7973.lm_.get());
            self.f_puff_659_2(13.5, 14, (7.0 + (3.0 * self.g_P_7154.d[12].get())), &Arr::of(vec![255.0, 216.0, 144.0]), (a_7977 * 0.6));
            j_2_10778 = 23;;
            'l2: while (j_2_10778 < 29) {
                self.f_px_20_0((13 + (j_2_10778 % 2)), j_2_10778, &Arr::of(vec![255.0, 224.0, 160.0]), ((a_7977 * 0.55) * (1.0 - (((j_2_10778 - 23) as f64) / 7.0))));
                j_2_10778 = j_2_10778 + 1;
            }
        }
    }

    fn f_bow__1158(&self, cx_7576: i64, cy_7577: i64, R_7578: i64, w_7579: i64, a_7580: f64) {
        let mut x_7581: i64 = 0;
        let mut y_7582: i64 = 0;
        let mut d_7583: f64 = f64::NAN;
        let mut m_7584: i64 = 0;
        let mut cl_7585: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        cl_7585 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![255.0, 96.0, 96.0]), Arr::<f64>::of(vec![255.0, 176.0, 80.0]), Arr::<f64>::of(vec![255.0, 238.0, 112.0]), Arr::<f64>::of(vec![112.0, 224.0, 128.0]), Arr::<f64>::of(vec![96.0, 184.0, 255.0]), Arr::<f64>::of(vec![160.0, 128.0, 240.0])]);
        if (a_7580 < 0.01) {
            return;
        }
        y_7582 = 2;;
        'l1: while (y_7582 < 34) {
            x_7581 = 16;;
            'l2: while (x_7581 < 110) {
                'c2: {
                    d_7583 = ((R_7578 as f64) - m::sqrt(((((x_7581 - cx_7576) * (x_7581 - cx_7576)) + ((y_7582 - cy_7577) * (y_7582 - cy_7577))) as f64)));;
                    m_7584 = self.g_G_7134.r().m_.r().geti(((y_7582 * 128) + x_7581));;
                    if (((d_7583 < 0.0) || (d_7583 >= (w_7579 as f64))) || ((m_7584 > 6) && (m_7584 < 14))) {
                        break 'c2;
                    }
                    self.f_bl3_618((((y_7582 * 128) + x_7581) * 3), &cl_7585.get(i64f(m::floor(((d_7583 / (w_7579 as f64)) * 6.0)))), (a_7580 * (if (y_7582 < 22) { 1.0 } else { (1.0 - self.f_smooth01_150_1(y_7582, 22, 31)) })));
                }
                x_7581 = x_7581 + 1;
            }
            y_7582 = y_7582 + 1;
        }
    }

    fn f_wcol_1176(&self, j_7768: i64, x_7769: f64, y_7770: f64) -> Arr<f64> {
        let l_g_MJ_7196 = self.g_MJ_7196.sl();
        let l_g_PJ_7197 = self.g_PJ_7197.sl();
        let l_g_BW_7194 = self.g_BW_7194.sl();
        let l_g_SR_7175 = self.g_SR_7175.sl();
        let mut i_7771: i64 = 0;
        let mut n_7772: i64 = 0;
        let mut r_7773: Arr<f64> = <Arr<f64>>::u();
        let mut t_7774: i64 = 0;
        let mut m_7775: f64 = f64::NAN;
        let mut a_7776: f64 = f64::NAN;
        let mut b_7777: f64 = f64::NAN;
        let mut sr_7778: i64 = 0;
        i_7771 = ((self.f_clamp_2_3(i64f(m::round(y_7770)), 22, 63) * 128) + self.f_clamp_2_3(i64f(m::round(x_7769)), 0, 127));
        n_7772 = (if (j_7768 == 5) { 94 } else { (70 + j_7768) });
        r_7773 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7775 = l_g_MJ_7196.get(n_7772);
        a_7776 = m::min(0.9, ((self.g_s1_7220.get() * self.g_G_7134.r().p1_.r().get(i_7771)) * l_g_PJ_7197.get(n_7772)));
        b_7777 = m::min(0.9, ((self.g_s2_7221.get() * self.g_G_7134.r().p2_.r().get(i_7771)) * l_g_PJ_7197.get(n_7772)));
        sr_7778 = (self.f_clamp_2_3(i64f(m::floor(((22.0 - 2.5) - ((y_7770 - 22.0) * 0.44)))), 0, 21) * 3);
        t_7774 = 0;;
        'l1: while (t_7774 < 3) {
            r_7773.set(t_7774, ((l_g_BW_7194.get(((n_7772 * 3) + t_7774)) * (1.0 - m_7775)) + (l_g_SR_7175.get((sr_7778 + t_7774)) * m_7775)));;
            if (a_7776 > 0.01) {
                { let t0 = t_7774; let t1 = r_7773.get(t0); let t2 = (t1 + ((self.g_SK_7155.r().at(1).at(4).get(t_7774) - r_7773.get(t_7774)) * a_7776)); r_7773.set(t0, t2);  };
            }
            if (b_7777 > 0.01) {
                { let t3 = t_7774; let t4 = r_7773.get(t3); let t5 = (t4 + ((self.g_SK_7155.r().at(2).at(4).get(t_7774) - r_7773.get(t_7774)) * b_7777)); r_7773.set(t3, t5);  };
            }
            t_7774 = t_7774 + 1;
        }
        return r_7773.clone();
    }

    fn f_surf_1177(&self, k_7779: &R<S9>, s_7780: &R<S6>) {
        let mut x_7781: i64 = 0;
        let mut n_7782: i64 = 0;
        let mut u_7783: f64 = f64::NAN;
        let mut y_7784: i64 = 0;
        let mut v_7785: f64 = f64::NAN;
        let mut a_7786: f64 = f64::NAN;
        let mut c_7787: Arr<f64> = <Arr<f64>>::u();
        let mut g_7788: Arr<f64> = <Arr<f64>>::u();
        let mut d_7789: Arr<f64> = <Arr<f64>>::u();
        let mut t_7790: f64 = f64::NAN;
        let mut N_7791: i64 = 0;
        let mut amp_7792: f64 = f64::NAN;
        let mut Y_7793: f64 = f64::NAN;
        let mut big_7795: f64 = f64::NAN;
        c_7787 = self.f_wcol_1176(5, 60.0, 28.0);
        g_7788 = self.f_mix_4(&c_7787, &Arr::of(vec![200.0, 255.0, 244.0]), (0.35 * self.g_HWT_7157.r().get(2)));
        d_7789 = self.f_wcol_1176(0, 50.0, 25.0);
        t_7790 = k_7779.t_.get();
        N_7791 = 3;
        amp_7792 = self.f_clamp_2_2((((self.g_P_7154.d[1].get() * 0.9) + 0.35) - (self.g_P_7154.d[12].get() * 0.35)), 0.15, 1.3);
        big_7795 = ((self.g_P_7154.d[27].get() * 1.3) + (self.g_P_7154.d[5].get() * 0.4));
        n_7782 = 0;;
        'l1: while (n_7782 < N_7791) {
            u_7783 = self.f_m1_619(((s_7780.wv_.get() / 9.0) + ((n_7782 as f64) / (N_7791 as f64))), 1);;
            x_7781 = 0;;
            'l2: while (x_7781 < 128) {
                'c2: {
                    v_7785 = self.f_sm__1109_0(&self.g_G_7134.r().nb_.get(), ((((x_7781 as f64) * 0.8) + ((n_7782 * 71) as f64)) + ((i64f(m::floor(((s_7780.wv_.get() / 9.0) + ((n_7782 as f64) / (N_7791 as f64))))) * 37) as f64)), (((7 + (n_7782 * 9)) as f64) + (u_7783 * 3.0)));;
                    a_7786 = (self.f_clamp_2_0(((((v_7785 - 0.56) + (0.22 * amp_7792)) + (0.16 * m::sin((u_7783 * 3.141592653589793)))) * 6.0), 0, 1) * m::min(m::min(1.0, (u_7783 * 5.0)), ((1.0 - u_7783) * 6.0)));;
                    if (a_7786 < 0.12) {
                        break 'c2;
                    }
                    Y_7793 = ((23.6 + ((5.6 * u_7783) * (0.9 + (0.1 * u_7783)))) + ((0.7 * m::sin((((x_7781 as f64) * 0.07) + (n_7782 as f64)))) * u_7783));;
                    y_7784 = i64f(m::round(Y_7793));;
                    if ((y_7784 > 31) || !(self.g_G_7134.r().wm_.r().geti(((y_7784 * 128) + x_7781)) != 0)) {
                        break 'c2;
                    }
                    self.f_px_20_0(x_7781, y_7784, &g_7788, (a_7786 * (0.55 + (0.4 * u_7783))));
                    if (((big_7795 > 0.2) && (v_7785 > 0.52)) && (y_7784 > 23)) {
                        self.f_px_20_0(x_7781, (y_7784 - 1), &g_7788, ((a_7786 * big_7795) * 0.8));
                        if (self.g_G_7134.r().wm_.r().geti((((y_7784 * 128) + 128) + x_7781)) != 0) {
                            self.f_px_20_0(x_7781, (y_7784 + 1), &d_7789, (a_7786 * m::min(0.8, big_7795)));
                        }
                    }
                }
                x_7781 = x_7781 + 1;
            }
            n_7782 = n_7782 + 1;
        }
    }

    fn f_plume_1171(&self, k_7704: &R<S9>, s_7705: &R<S6>) {
        let mut i_7706: i64 = 0;
        let mut q_7707: Arr<f64> = <Arr<f64>>::u();
        let mut u_7708: f64 = f64::NAN;
        let mut x_7709: i64 = 0;
        let mut y_7710: i64 = 0;
        let mut a_7711: f64 = f64::NAN;
        let mut c_7712: Arr<f64> = <Arr<f64>>::u();
        let mut j_7713: i64 = 0;
        let mut n_7714: i64 = 0;
        a_7711 = (m::min(1.0, (s_7705.br_.get() * 3.0)) * s_7705.bs_.get());
        if (a_7711 < 0.03) {
            return;
        }
        c_7712 = self.f_wcol_1176(4, 62.0, 52.0);;
        q_7707 = self.f_mix_4(&c_7712, &self.f_lit_1140_0(self.g_MT_7128.at(3).d_.r().get(2), [0.95, 0.5, 0.6], 1.2), 0.55);;
        i_7706 = 0;;
        'l1: while (i_7706 < 26) {
            u_7708 = self.f_m1_619(((k_7704.t_.get() * 0.11) + self.f_hsh_615_0(((i_7706 as f64) * 3.1))), 1);;
            x_7709 = i64f(m::round(((60.0 + (25.0 * u_7708)) + (((self.f_hsh_615_0(((i_7706 as f64) * 5.7)) - 0.5) * 13.0) * u_7708))));;
            y_7710 = i64f(m::round(((53.0 - ((5.4 * u_7708) * (0.7 + (0.6 * self.f_hsh_615_0(((i_7706 as f64) * 2.3)))))) + ((self.f_hsh_615_0(((i_7706 as f64) * 9.1)) - 0.5) * 3.0))));;
            n_7714 = (2 + i64f(m::floor(((3.0 * (1.0 - u_7708)) * (0.5 + self.f_hsh_615_1(i_7706))))));;
            j_7713 = 0;;
            'l2: while (j_7713 < n_7714) {
                if (((x_7709 + j_7713) < 128) && (self.g_G_7134.r().wm_.r().geti((((y_7710 * 128) + x_7709) + j_7713)) != 0)) {
                    self.f_px_20_0((x_7709 + j_7713), y_7710, &(if ((i_7706 % 4) != 0) { q_7707.clone() } else { c_7712.clone() }), ((a_7711 * 0.85) * (1.0 - u_7708)));
                }
                j_7713 = j_7713 + 1;
            }
            i_7706 = i_7706 + 1;
        }
    }

    fn f_lit_1140_2(&self, c_7458: [f64; 3], L_7459: [f64; 3], bo_7460: f64) -> [f64; 3] {
        let mut r_7461: [f64; 3] = <[f64; 3]>::u();
        let mut i_7462: i64 = 0;
        let mut j_7463: i64 = 0;
        let mut m_7464: f64 = f64::NAN;
        let mut w_7465: f64 = f64::NAN;
        let mut l_7466: f64 = f64::NAN;
        let mut u_7467: f64 = f64::NAN;
        let mut q_7468: f64 = f64::NAN;
        let mut j_3_10561: i64 = 0;
        r_7461 = [1e-7, 1e-7, 1e-7];
        m_7464 = (((c_7458[0] * 0.3) + (c_7458[1] * 0.55)) + (c_7458[2] * 0.15));
        i_7462 = 0;;
        'l1: while (i_7462 < 3) {
            'c1: {
                w_7465 = self.g_HWT_7157.r().get(i_7462);;
                if (w_7465 < 0.001) {
                    break 'c1;
                }
                l_7466 = vg(&L_7459, i_7462);;
                q_7468 = (if (i_7462 != 0) { 0.74 } else { 0.97 });;
                j_7463 = 0;;
                'l2: while (j_7463 < 3) {
                    u_7467 = ((vg(&c_7458, j_7463) * q_7468) + (m_7464 * (1.0 - q_7468)));;
                    { let t0 = j_7463; let t1 = vg(&r_7461, t0); let t2 = (t1 + (((w_7465 * u_7467) * (((self.g_SK_7155.r().at(i_7462).at(3).get(j_7463) * (1.0 - l_7466)) * (if (i_7462 != 0) { { let t3 = bo_7460; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7155.r().at(i_7462).at(4).get(j_7463) * l_7466))) / 255.0)); r_7461[t0 as usize] = t2;  };
                    j_7463 = j_7463 + 1;
                }
            }
            i_7462 = i_7462 + 1;
        }
        j_3_10561 = 0;;
        'l3: while (j_3_10561 < 3) {
            r_7461[j_3_10561 as usize] = m::min(255.0, vg(&r_7461, j_3_10561));;
            j_3_10561 = j_3_10561 + 1;
        }
        return r_7461;
    }

    fn f_white_1141_0(&self, L_7469: [f64; 3], lean_7470: f64) -> Arr<f64> {
        let mut c_7471: [f64; 3] = <[f64; 3]>::u();
        let mut m_7472: f64 = f64::NAN;
        let mut l_7473: f64 = f64::NAN;
        c_7471 = self.f_lit_1140_2([255.0, 255.0, 255.0], L_7469, f64::NAN);
        m_7472 = m::max(m::max(c_7471[0], c_7471[1]), c_7471[2]);
        l_7473 = (if lean_7470.is_nan() { 0.6 } else { lean_7470 });
        return Arr::<f64>::of(vec![(m_7472 + ((c_7471[0] - m_7472) * l_7473)), (m_7472 + ((c_7471[1] - m_7472) * l_7473)), (m_7472 + ((c_7471[2] - m_7472) * l_7473))]);
    }

    fn f_sm__1109_3(&self, N_7285: &Ta<f32>, x_7286: i64, y_7287: f64) -> f64 {
        let mut xi_7288: i64 = 0;
        let mut yi_7289: i64 = 0;
        let mut u_7290: i64 = 0;
        let mut v_7291: f64 = f64::NAN;
        let mut a_7292: i64 = 0;
        let mut b_7293: i64 = 0;
        let mut z_7294: i64 = 0;
        xi_7288 = x_7286;
        yi_7289 = i64f(m::floor(y_7287));
        u_7290 = (x_7286 - xi_7288);
        v_7291 = (y_7287 - (yi_7289 as f64));
        a_7292 = i32i(i32i((i32i(yi_7289) & i32i(63))) << (8 & 31));
        b_7293 = i32i(i32i((i32i((yi_7289 + 1)) & i32i(63))) << (8 & 31));
        z_7294 = (i32i((xi_7288 + 1)) & i32i(255));
        xi_7288 = (i32i(xi_7288) & i32i(255));;
        return ((((N_7285.get((a_7292 + xi_7288)) * ((1 - u_7290) as f64)) + (N_7285.get((a_7292 + z_7294)) * (u_7290 as f64))) * (1.0 - v_7291)) + (((N_7285.get((b_7293 + xi_7288)) * ((1 - u_7290) as f64)) + (N_7285.get((b_7293 + z_7294)) * (u_7290 as f64))) * v_7291));
    }

    fn f_crests_1193(&self, k_7936: &R<S9>, s_7937: &R<S6>) {
        let l_g_YF_7207 = self.g_YF_7207.sl();
        let mut h_7938: i64 = 0;
        let mut x_7939: i64 = 0;
        let mut y_7940: f64 = f64::NAN;
        let mut v_7941: f64 = f64::NAN;
        let mut a_7942: f64 = f64::NAN;
        let mut c_7943: Arr<f64> = <Arr<f64>>::u();
        let mut d_7944: Arr<f64> = <Arr<f64>>::u();
        let mut S__7945: f64 = f64::NAN;
        let mut e_7946: i64 = 0;
        let mut nb_7947: Ta<f32> = <Ta<f32>>::u();
        let mut wm_7948: Ta<u8> = <Ta<u8>>::u();
        let mut t_7949: f64 = f64::NAN;
        let mut y_2_10760: i64 = 0;
        nb_7947 = self.g_G_7134.r().nb_.get();
        wm_7948 = self.g_G_7134.r().wm_.get();
        t_7949 = k_7936.t_.get();
        h_7938 = 0;;
        'l1: while (h_7938 < 4) {
            'c1: {
                a_7942 = m::min(1.0, self.g_BA_7205.get(h_7938));;
                S__7945 = self.g_SZ_7206.get(h_7938);;
                if ((a_7942 < 0.05) || (S__7945 < 0.9)) {
                    break 'c1;
                }
                y_7940 = self.f_clamp_2_0(l_g_YF_7207.get(((h_7938 * 128) + 50)), 22, 63);;
                c_7943 = self.f_mix_4(&self.f_wcol_1176(5, 50.0, y_7940), &self.f_white_1141_0([1.0, 0.7, 0.85], f64::NAN), 0.6);;
                d_7944 = self.f_scl_5(&self.f_wcol_1176(0, 50.0, y_7940), 0.8);;
                x_7939 = 0;;
                'l2: while (x_7939 < 128) {
                    'c2: {
                        y_2_10760 = i64f(m::round(l_g_YF_7207.get(((h_7938 * 128) + x_7939))));;
                        if (((y_2_10760 < 36) || (y_2_10760 > 64)) || ((y_2_10760 < 64) && !(wm_7948.geti(((y_2_10760 * 128) + x_7939)) != 0))) {
                            break 'c2;
                        }
                        v_7941 = self.f_sm__1109_3(&nb_7947, ((x_7939 * 5) + (h_7938 * 50)), ((t_7949 * 4.0) + ((h_7938 * 9) as f64)));;
                        e_7946 = i64f(m::round((S__7945 * 1.5)));;
                        if (((y_2_10760 + 1) < 64) && (wm_7948.geti((((y_2_10760 + 1) * 128) + x_7939)) != 0)) {
                            self.f_px_20_0(x_7939, (y_2_10760 + 1), &d_7944, (0.75 * a_7942));
                            if ((e_7946 > 1) && ((y_2_10760 + 2) < 64)) {
                                self.f_px_20_0(x_7939, (y_2_10760 + 2), &d_7944, (0.45 * a_7942));
                            }
                        }
                        self.f_px_20_0(x_7939, y_2_10760, &c_7943, (0.9 * a_7942));
                        if ((v_7941 > 0.42) && (wm_7948.geti((((y_2_10760 - 1) * 128) + x_7939)) != 0)) {
                            self.f_px_20_0(x_7939, (y_2_10760 - 1), &c_7943, (0.85 * a_7942));
                        }
                        if ((v_7941 > 0.66) && (S__7945 > 1.1)) {
                            self.f_px_20_0(x_7939, (y_2_10760 - 2), &c_7943, (0.8 * a_7942));
                            if (v_7941 > 0.76) {
                                self.f_px_20_0((x_7939 + 1), (y_2_10760 - 3), &c_7943, (0.7 * a_7942));
                            }
                        }
                        if ((v_7941 < 0.34) && ((y_2_10760 + 1) < 64)) {
                            self.f_px_20_0(x_7939, (y_2_10760 + 1), &c_7943, (0.8 * a_7942));
                        }
                    }
                    x_7939 = x_7939 + 1;
                }
            }
            h_7938 = h_7938 + 1;
        }
    }

    fn f_puffs__1178(&self, j_7796: i64, a_7797: f64, c_7798: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_7796; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7798.get(0) - (l_g_fb_5.geti(j_7796) as f64)) * a_7797)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_7796 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7798.get(1) - (l_g_fb_5.geti((j_7796 + 1)) as f64)) * a_7797)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_7796 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7798.get(2) - (l_g_fb_5.geti((j_7796 + 2)) as f64)) * a_7797)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_fogs_1180(&self, c_7804: &Arr<f64>, t_7805: f64, mi_7806: f64, fr_7807: f64) {
        let mut i_7808: i64 = 0;
        let mut j_7809: i64 = 0;
        let mut x_7810: i64 = 0;
        let mut y_7811: i64 = 0;
        let mut a_7812: f64 = f64::NAN;
        let mut nz_7813: f64 = f64::NAN;
        let mut f_7814: f64 = f64::NAN;
        let mut hz_7815: f64 = f64::NAN;
        let mut zz_7816: f64 = f64::NAN;
        let mut z_7817: Ta<f32> = <Ta<f32>>::u();
        let mut nb_7818: Ta<f32> = <Ta<f32>>::u();
        let mut st_7819: Ta<f32> = <Ta<f32>>::u();
        let mut hi_7820: Ta<f32> = <Ta<f32>>::u();
        let mut LR_7821: Ta<f32> = <Ta<f32>>::u();
        let mut b_7822: f64 = f64::NAN;
        let mut n2_7823: f64 = f64::NAN;
        let mut low_7824: f64 = f64::NAN;
        let mut a_2_10697: f64 = f64::NAN;
        let mut b_2_10699: f64 = f64::NAN;
        i_7808 = (13 * 128);
        j_7809 = (i_7808 * 3);
        nz_7813 = 1e-9;
        f_7814 = self.g_P_7154.d[12].get();
        hz_7815 = (self.g_P_7154.d[13].get() * 0.75);
        zz_7816 = (f_7814 * 0.95);
        z_7817 = self.g_G_7134.r().z_.get();
        nb_7818 = self.g_G_7134.r().nb_.get();
        st_7819 = self.g_G_7134.r().st_.get();
        hi_7820 = self.g_G_7134.r().hi_.get();
        LR_7821 = self.g_G_7134.r().lr_.get();
        n2_7823 = 1e-9;
        y_7811 = 13;;
        'l1: while (y_7811 < 64) {
            x_7810 = 0;;
            'l2: while (x_7810 < 128) {
                'c2: {
                    if !tr(z_7817.get(i_7808)) {
                        break 'c2;
                    }
                    if !((i32i(x_7810) & i32i(1)) != 0) {
                        nz_7813 = (self.f_sm__1109_0(&nb_7818, ((x_7810 as f64) - (t_7805 * 1.3)), (((y_7811 as f64) * 0.6) + 20.0)) - 0.5);;
                        n2_7823 = (self.f_sm__1109_0(&st_7819, ((x_7810 as f64) - (t_7805 * 2.0)), ((y_7811 as f64) * 1.3)) - 0.5);;
                    }
                    low_7824 = (1.0 - hi_7820.get(i_7808));;
                    if (low_7824 < 0.0) {
                        low_7824 = 0.0;;
                    }
                    a_7812 = (z_7817.get(i_7808) * hz_7815);;
                    if ((f_7814 > 0.01) && (hi_7820.get(i_7808) != 0.9)) {
                        a_7812 = (a_7812 + ((zz_7816 * (0.04 + (0.5 * z_7817.get(i_7808)))) + ((f_7814 * ((((0.7 * nz_7813) + (0.34 * n2_7823)) + (0.52 * low_7824)) - 0.05)) * (if (y_7811 < 48) { 1.0 } else { (1.0 - (((y_7811 - 48) as f64) * 0.034)) }))));;
                    }
                    if (y_7811 < 22) {
                        a_7812 = (a_7812 * (((y_7811 - 12) as f64) * 0.1));;
                    }
                    if ((mi_7806 > 0.01) && (y_7811 > 24)) {
                        b_7822 = ((LR_7821.get(i_7808) - fr_7807) / 26.0);;
                        b_2_10699 = (if (b_7822 < 0.0) { 0.0 } else { (if (b_7822 > 1.0) { 1.0 } else { b_7822 }) });;
                        a_7812 = (a_7812 + (((mi_7806 * b_2_10699) * (low_7824 - 0.25)) * self.f_clamp_2_0(((0.62 + (nz_7813 * 2.2)) + n2_7823), 0, 1)));;
                    }
                    if (a_7812 > 0.93) {
                        a_7812 = 0.93;;
                    }
                    a_2_10697 = ((i64f(m::floor((a_7812 * 16.0))) as f64) / 16.0);;
                    if (a_2_10697 > 0.02) {
                        self.f_puffs__1178(j_7809, a_2_10697, &c_7804);
                    }
                }
                x_7810 = x_7810 + 1; i_7808 = i_7808 + 1; j_7809 = (j_7809 + 3);;
            }
            y_7811 = y_7811 + 1;
        }
    }

    fn f_haze_1179(&self, c_7799: &Arr<f64>) {
        let mut i_7800: i64 = 0;
        let mut j_7801: i64 = 0;
        let mut a_7802: f64 = f64::NAN;
        let mut h_7803: f64 = f64::NAN;
        h_7803 = (self.g_P_7154.d[13].get() * 0.75);
        i_7800 = 0;; j_7801 = 0;;
        'l1: while (i_7800 < 8192) {
            a_7802 = ((i64f(m::floor(((h_7803 * self.g_G_7134.r().z_.r().get(i_7800)) * 16.0))) as f64) / 16.0);;
            if (a_7802 > 0.02) {
                self.f_puffs__1178(j_7801, a_7802, &c_7799);
            }
            i_7800 = i_7800 + 1; j_7801 = (j_7801 + 3);;
        }
    }

    fn f_mist_1181(&self, k_7825: &R<S9>, s_7826: &R<S6>) {
        let mut u_7827: f64 = f64::NAN;
        let mut mi_7828: f64 = f64::NAN;
        let mut fr_7829: f64 = f64::NAN;
        u_7827 = self.f_m1_619(((k_7825.t_.get() / 74.0) + 0.3), 1);
        mi_7828 = (((s_7826.hw_.r().get(1) * 0.75) + (s_7826.hw_.r().get(2) * 0.5)) * (((s_7826.wt_.r().d[9].get() + (s_7826.wt_.r().d[3].get() * 0.8)) + (s_7826.wt_.r().d[0].get() * 0.6)) + (s_7826.wt_.r().d[1].get() * 0.7)));
        mi_7828 = (mi_7828 * (self.f_smooth01_150_4(u_7827, 0, 0.2) * (1.0 - self.f_smooth01_150_3(u_7827, 0.7, 0.97))));;
        fr_7829 = (250.0 - (200.0 * self.f_smooth01_150_4(u_7827, 0, 0.55)));;
        if ((self.g_P_7154.d[12].get() > 0.01) || (mi_7828 > 0.01)) {
            self.f_fogs_1180(&self.g_CUR_7156.r().get(5), k_7825.t_.get(), mi_7828, fr_7829);
        } else {
            if (self.g_P_7154.d[13].get() > 0.01) {
                self.f_haze_1179(&self.g_CUR_7156.r().get(5));
            }
        }
    }

    fn f_px_20_1(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        let mut c_2_8121: Arr<f64> = <Arr<f64>>::u();
        x_2_8119 = x_367;;
        y_2_8120 = i64f(m::floor(y_368));;
        if (((((x_2_8119 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8119 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8120 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8120 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8121 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8120 * 128) + x_2_8119) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8121.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8121.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8121.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8121.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8121.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8121.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_flock_1196(&self, k_7956: &R<S9>, s_7957: &R<S6>) {
        let mut f_7958: R<S15> = <R<S15>>::u();
        let mut i_7959: i64 = 0;
        let mut r_7960: i64 = 0;
        let mut c_7961: Sym = Sym(0);
        let mut R_7962: Arr<Sym> = <Arr<Sym>>::u();
        let mut x_7963: i64 = 0;
        let mut y_7964: f64 = f64::NAN;
        let mut q_7965: Sym = Sym(0);
        let mut z_7966: f64 = f64::NAN;
        let mut C5_7967: Arr<f64> = <Arr<f64>>::u();
        let mut pal_7968: R<S34> = <R<S34>>::u();
        let mut X_7969: i64 = 0;
        let mut h_7970: i64 = 0;
        let mut t_7971: f64 = f64::NAN;
        let mut c_3_10768: i64 = 0;
        f_7958 = s_7957.fl_.get();
        t_7971 = k_7956.t_.get();
        if !f_7958.on_.get() {
            return;
        }
        z_7966 = self.f_clamp_2_1(((self.g_P_7154.d[12].get() * 0.34) + (self.g_P_7154.d[13].get() * 0.3)), 0, 0.8);;
        C5_7967 = self.g_CUR_7156.r().get(5);;
        pal_7968 = { let t0: Arr<f64> = self.f_tint_1142(&Arr::of(vec![255.0, 180.0, 192.0]), [1.0, 0.75, 0.95]); let t1: Arr<f64> = self.f_tint_1142(&Arr::of(vec![255.0, 144.0, 168.0]), [1.0, 0.7, 0.9]); let t2: Arr<f64> = self.f_tint_1142(&Arr::of(vec![255.0, 180.0, 192.0]), [1.0, 0.8, 1.0]); let t3: Arr<f64> = self.f_tint_1142(&Arr::of(vec![240.0, 88.0, 124.0]), [1.0, 0.6, 0.75]); let t4: Arr<f64> = self.f_tint_1142(&Arr::of(vec![80.0, 56.0, 80.0]), [0.8, 0.2, 0.3]); let t5: Arr<f64> = self.f_tint_1142(&Arr::of(vec![232.0, 124.0, 144.0]), [1.0, 0.5, 0.7]); R::new(S34 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5)], x: Default::default(), ord: Ord_::of(vec![Sym(114), Sym(112), Sym(106), Sym(121), Sym(109), Sym(110)]) }) };;
        if (z_7966 > 0.02) {
            let t6 = pal_7968.clone();
            'l1: for k_ in t6.ord.keys(&[Sym(114), Sym(112), Sym(106), Sym(121), Sym(109), Sym(110)]) {
                let on_ = match k_ { _ => t6.dg(k_).some() };
                if !on_ { continue; }
                c_7961 = k_;
                    { let t7 = c_7961; let t8 = self.f_mix_4(&pal_7968.dg(c_7961), &C5_7967, z_7966); pal_7968.ds(t7, t8); };
            }
        }
        i_7959 = 0;;
        'l2: while (i_7959 < 4) {
            'c2: {
                x_7963 = i64f(m::round((f_7958.x_.get() + self.g_FOF_7243.at(i_7959)[0])));;
                if ((x_7963 < (-16)) || (x_7963 > 140)) {
                    break 'c2;
                }
                h_7970 = i64f(m::floor((self.f_m1_619(((t_7971 * (1.75 + (0.13 * (i_7959 as f64)))) + ((i_7959 as f64) * 0.37)), 1) * 4.0)));;
                R_7962 = self.g_FLB_7241.get(h_7970);;
                y_7964 = ((i64f(m::round((((20.0 + self.g_FOF_7243.at(i_7959)[1]) - (5.0 * m::sin(((((f_7958.x_.get() + self.g_FOF_7243.at(i_7959)[0]) / 128.0) * 2.4) + 0.3)))) + (0.8 * m::sin(((t_7971 * 0.9) + ((i_7959 * 2) as f64))))))) as f64) - vg(&self.g_FLT_7242, h_7970));;
                r_7960 = 0;;
                'l3: while (r_7960 < R_7962.len()) {
                    c_3_10768 = 0;;
                    'l4: while (c_3_10768 < 15) {
                        'c4: {
                            q_7965 = self.st.char_at(R_7962.get(r_7960), (c_3_10768 as f64));;
                            if (q_7965 == Sym(48)) {
                                break 'c4;
                            }
                            X_7969 = (if (f_7958.d_.get() > 0.0) { (x_7963 + c_3_10768) } else { ((127 - x_7963) - c_3_10768) });;
                            if (X_7969 < 102) {
                                self.f_px_20_1(X_7969, (y_7964 + (r_7960 as f64)), &pal_7968.dg(q_7965), f64::NAN);
                            }
                        }
                        c_3_10768 = c_3_10768 + 1;
                    }
                    r_7960 = r_7960 + 1;
                }
            }
            i_7959 = i_7959 + 1;
        }
    }

    fn f_verd_1161_2(&self, c_7586: &Arr<f64>, n_7587: i64, h_7588: i64, w_7589: f64) {
        let mut l_7590: f64 = f64::NAN;
        let mut a_7591: f64 = f64::NAN;
        l_7590 = (((c_7586.get(n_7587) * 0.3) + (c_7586.get((n_7587 + 1)) * 0.55)) + (c_7586.get((n_7587 + 2)) * 0.15));
        a_7591 = ((if (h_7588 > 1) { 0.62 } else { (if (h_7588 != 0) { ((0.12 + (0.4 * self.g_P_7154.d[9].get())) + (0.42 * self.g_P_7154.d[15].get())) } else { 0.0 }) }) * w_7589);
        { let t0 = n_7587; let t1 = c_7586.get(t0); let t2 = (t1 + (((l_7590 * 0.58) - c_7586.get(n_7587)) * a_7591)); c_7586.set(t0, t2);  };
        { let t3 = (n_7587 + 1); let t4 = c_7586.get(t3); let t5 = (t4 + (((l_7590 * 1.16) - c_7586.get((n_7587 + 1))) * a_7591)); c_7586.set(t3, t5);  };
        { let t6 = (n_7587 + 2); let t7 = c_7586.get(t6); let t8 = (t7 + (((l_7590 * (if (h_7588 > 1) { 1.12 } else { 0.92 })) - c_7586.get((n_7587 + 2))) * a_7591)); c_7586.set(t6, t8);  };
    }

    fn f_reedcols_1183(&self, z_7831: f64, near_7832: bool) -> Arr<Arr<f64>> {
        let mut o_7833: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_7834: i64 = 0;
        let mut f_7835: f64 = f64::NAN;
        let mut b_7836: R<S35> = <R<S35>>::u();
        let mut c_7837: Arr<f64> = <Arr<f64>>::u();
        let mut L_7838: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut c_2_10702: Arr<f64> = <Arr<f64>>::u();
        o_7833 = Arr::<Arr<f64>>::of(vec![]);
        f_7835 = self.f_clamp_2_1(((self.g_P_7154.d[12].get() * ((z_7831 * 0.6) - 0.04)) + ((self.g_P_7154.d[13].get() * z_7831) * 0.7)), 0, 0.9);
        L_7838 = (if near_7832 { Arr::<[f64; 3]>::of(vec![[0.75, 0.12, 0.2], [0.9, 0.2, 0.35], [0.96, 0.5, 0.6], [1.0, 0.85, 0.9]]) } else { Arr::<[f64; 3]>::of(vec![[0.72, 0.05, 0.14], [0.85, 0.14, 0.26], [0.95, 0.34, 0.5], [1.0, 0.8, 0.85]]) });
        i_7834 = 0;;
        'l1: while (i_7834 < 4) {
            b_7836 = self.g_RB_7227.get(i_7834);;
            c_7837 = self.f_mix_4(&self.f_mix_4(&b_7836.d_.get(), &b_7836.l_.get(), (self.g_P_7154.d[7].get() * 0.8)), &b_7836.y_.get(), (self.g_P_7154.d[8].get() * 0.75));;
            if (self.g_P_7154.d[29].get() > 0.02) {
                c_7837 = self.f_mix_4(&c_7837, &(Arr::<Arr<f64>>::of(vec![Arr::of(vec![92.0, 124.0, 132.0]), Arr::of(vec![132.0, 160.0, 152.0]), Arr::of(vec![176.0, 188.0, 160.0]), Arr::of(vec![220.0, 216.0, 184.0])])).get(i_7834), (self.g_P_7154.d[29].get() * 0.55));;
            }
            c_2_10702 = self.f_lit_1140_1(&c_7837, L_7838.get(i_7834), 1.35);;
            if (self.g_P_7154.d[30].get() > 0.02) {
                self.f_verd_1161_2(&c_2_10702, 0, 1, (self.g_HWT_7157.r().get(1) * (1.0 - self.g_P_7154.d[29].get())));
                self.f_verd_1161_2(&c_2_10702, 0, 2, (self.g_HWT_7157.r().get(2) * (1.0 - self.g_P_7154.d[29].get())));
            }
            let _ = o_7833.clone().push(self.f_mix_4(&c_2_10702, &self.g_CUR_7156.r().get(5), self.f_clamp_2_1((f_7835 * (1.25 - ((i_7834 as f64) * 0.22))), 0, 0.93)));
            i_7834 = i_7834 + 1;
        }
        let _ = o_7833.clone().push(self.f_mix_4(&self.f_lit_1140_0(self.g_PLU_7228, L_7838.get(3), 1.3), &self.g_CUR_7156.r().get(5), (f_7835 * 0.6)));
        let _ = o_7833.clone().push(self.f_mix_4(&self.f_white_1141_0([1.0, 0.75, 0.85], f64::NAN), &self.g_CUR_7156.r().get(5), (f_7835 * 0.6)));
        return o_7833.clone();
    }

    fn f_gust_1129_1(&self, s_7414: &R<S6>, x_7415: f64) -> f64 {
        let mut p_7416: f64 = f64::NAN;
        p_7416 = self.f_m1_619((s_7414.gt_.get() - (x_7415 / 210.0)), 1);
        return (self.f_smooth01_150_4(p_7416, 0, 0.24) * (1.0 - self.f_smooth01_150_3(p_7416, 0.45, 0.9)));
    }

    fn f_bend_1185(&self, s_7849: &R<S6>, k_7850: &R<S9>, x_7851: f64, y_7852: f64) -> f64 {
        return ((self.g_P_7154.d[5].get() * (0.18 + (0.95 * self.f_gust_1129_1(&s_7849, (x_7851 + ((y_7852 - 40.0) * 0.8)))))) + (0.12 * m::sin((((k_7850.t_.get() * 1.1) + (x_7851 * 0.21)) + y_7852))));
    }

    fn f_stalk_1184(&self, r_7839: &R<S22>, cs_7840: &Arr<Arr<f64>>, b_7841: f64, sn_7842: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut h_7843: i64 = 0;
        let mut j_7844: i64 = 0;
        let mut u_7845: f64 = f64::NAN;
        let mut x_7846: i64 = 0;
        let mut c_7847: Arr<f64> = <Arr<f64>>::u();
        let mut y_7848: i64 = 0;
        let mut u_2_10704: i64 = 0;
        h_7843 = 1.max(i64f(m::round(r_7839.h_.get())));
        y_7848 = (i64f(m::round(r_7839.y_.get())) - 1);
        j_7844 = 0;;
        'l1: while (j_7844 < h_7843) {
            'c1: {
                u_7845 = (((j_7844 + 1) as f64) / (h_7843 as f64));;
                x_7846 = i64f(m::round((r_7839.x_.get() + ((b_7841 * u_7845) * u_7845))));;
                if (((x_7846 < 0) || (x_7846 >= 128)) || ((y_7848 - j_7844) >= 64)) {
                    break 'c1;
                }
                c_7847 = (if (j_7844 >= (h_7843 - 1)) { (if (sn_7842 > r_7839.b_.get()) { cs_7840.get(5) } else { (if (r_7839.b_.get() > 0.8) { cs_7840.get(4) } else { cs_7840.get(3) }) }) } else { (if (u_7845 > 0.5) { cs_7840.get(2) } else { cs_7840.get(1) }) });;
                u_2_10704 = ((((y_7848 - j_7844) * 128) + x_7846) * 3);;
                l_g_fb_5.set(u_2_10704, c_7847.get(0));;
                l_g_fb_5.set((u_2_10704 + 1), c_7847.get(1));;
                l_g_fb_5.set((u_2_10704 + 2), c_7847.get(2));;
            }
            j_7844 = j_7844 + 1;
        }
    }

    fn f_stalks_1186(&self, k_7853: &R<S9>, s_7854: &R<S6>, R_7855: &Arr<R<S22>>, near_7856: bool) {
        let mut i_7857: i64 = 0;
        let mut r_7858: R<S22> = <R<S22>>::u();
        let mut cs_7859: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut last_7860: f64 = f64::NAN;
        let mut sn_7861: f64 = f64::NAN;
        let mut z_7862: f64 = f64::NAN;
        cs_7859 = <Arr<Arr<f64>>>::u();
        last_7860 = -99.0;
        sn_7861 = (((self.f_clamp_2_0(((self.g_P_7154.d[20].get() - 0.3) * 1.3), 0, 1) * 0.85) + (self.g_P_7154.d[22].get() * 0.3)) + (self.g_P_7154.d[21].get() * 0.25));
        i_7857 = 0;;
        'l1: while (i_7857 < R_7855.len()) {
            'c1: {
                r_7858 = R_7855.get(i_7857);;
                if (!near_7856 && (self.g_P_7154.d[0].get() > (r_7858.f_.get() + 0.02))) {
                    break 'c1;
                }
                z_7862 = (if near_7856 { 0.03 } else { (0.72 - ((r_7858.y_.get() - 22.0) * 0.021)) });;
                if (m::abs((r_7858.y_.get() - last_7860)) > 3.0) {
                    last_7860 = r_7858.y_.get();;
                    cs_7859 = self.f_reedcols_1183(z_7862, near_7856);;
                }
                self.f_stalk_1184(&r_7858, &cs_7859, ((self.f_bend_1185(&s_7854, &k_7853, r_7858.x_.get(), r_7858.y_.get()) * r_7858.h_.get()) * 0.9), sn_7861);
            }
            i_7857 = i_7857 + 1;
        }
    }

    fn f_hw_1191(&self, u_7927: f64) -> f64 {
        return (if ((u_7927 < -1.0) || (u_7927 > 1.0)) { -1.0 } else { (2.7 * m::pow((1.0 - m::pow(m::abs(u_7927), (if (u_7927 < 0.0) { 2.1 } else { 3.4 }))), 0.7)) });
    }

    fn f_px_20_2(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        let mut c_2_8121: Arr<f64> = <Arr<f64>>::u();
        x_2_8119 = i64f(m::floor(x_367));;
        y_2_8120 = i64f(m::floor(y_368));;
        if (((((x_2_8119 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8119 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8120 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8120 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8121 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8120 * 128) + x_2_8119) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8121.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8121.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8121.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8121.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8121.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8121.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_line__1192(&self, x0_7928: f64, y0_7929: f64, x1_7930: f64, y1_7931: f64, c_7932: &Arr<f64>, a_7933: f64) {
        let mut n_7934: i64 = 0;
        let mut i_7935: i64 = 0;
        n_7934 = 1.max(i64f(m::round(m::max(m::abs((x1_7930 - x0_7928)), m::abs((y1_7931 - y0_7929))))));
        i_7935 = 0;;
        'l1: while (i_7935 <= n_7934) {
            self.f_px_20_2((x0_7928 + (((x1_7930 - x0_7928) * (i_7935 as f64)) / (n_7934 as f64))), (y0_7929 + (((y1_7931 - y0_7929) * (i_7935 as f64)) / (n_7934 as f64))), &c_7932, a_7933);
            i_7935 = i_7935 + 1;
        }
    }

    fn f_boat_1190(&self, k_7902: &R<S9>, s_7903: &R<S6>) {
        let mut a_7904: f64 = f64::NAN;
        let mut ca_7905: f64 = f64::NAN;
        let mut sa_7906: f64 = f64::NAN;
        let mut R_7907: f64 = f64::NAN;
        let mut cx_7908: f64 = f64::NAN;
        let mut cy_7909: f64 = f64::NAN;
        let mut x_7910: i64 = 0;
        let mut y_7911: i64 = 0;
        let mut u_7912: f64 = f64::NAN;
        let mut v_7913: f64 = f64::NAN;
        let mut w_7914: f64 = f64::NAN;
        let mut j_7915: i64 = 0;
        let mut c_7916: Arr<f64> = <Arr<f64>>::u();
        let mut hull_7917: Arr<f64> = <Arr<f64>>::u();
        let mut hul2_7918: Arr<f64> = <Arr<f64>>::u();
        let mut rim_7919: Arr<f64> = <Arr<f64>>::u();
        let mut ins_7920: Arr<f64> = <Arr<f64>>::u();
        let mut th_7921: Arr<f64> = <Arr<f64>>::u();
        let mut sh_7922: Arr<f64> = <Arr<f64>>::u();
        let mut sn_7923: Arr<f64> = <Arr<f64>>::u();
        let mut post_7924: Arr<f64> = <Arr<f64>>::u();
        let mut rp_7925: Arr<f64> = <Arr<f64>>::u();
        let mut j_2_10737: i64 = 0;
        let mut y_3_10739: i64 = 0;
        let mut y_4_10740: i64 = 0;
        let mut x_3_10742: i64 = 0;
        let mut x_4_10743: f64 = f64::NAN;
        let mut u_2_10744: f64 = f64::NAN;
        let mut u_4_10746: f64 = f64::NAN;
        let mut u_5_10747: f64 = f64::NAN;
        let mut u_6_10748: f64 = f64::NAN;
        let mut v_2_10749: f64 = f64::NAN;
        let mut v_4_10751: f64 = f64::NAN;
        let mut v_5_10752: f64 = f64::NAN;
        let mut v_6_10753: f64 = f64::NAN;
        let mut w_2_10754: f64 = f64::NAN;
        let mut w_4_10756: f64 = f64::NAN;
        a_7904 = s_7903.ba_.get();
        ca_7905 = m::cos(a_7904);
        sa_7906 = m::sin(a_7904);
        R_7907 = 8.4;
        cx_7908 = (self.g_BP_7237[0] + (ca_7905 * R_7907));
        cy_7909 = (((self.g_BP_7237[1] - ((sa_7906 * R_7907) * 0.42)) + (s_7903.bob_.get() * 0.5)) + ((0.55 - self.g_P_7154.d[0].get()) * 2.5));
        hull_7917 = self.f_tint_1142(&Arr::of(vec![252.0, 200.0, 64.0]), [0.95, 0.5, 0.65]);
        hul2_7918 = self.f_tint_1142(&Arr::of(vec![56.0, 88.0, 176.0]), [0.7, 0.2, 0.4]);
        rim_7919 = self.f_tint_1142(&Arr::of(vec![255.0, 244.0, 216.0]), [1.0, 0.95, 0.95]);
        ins_7920 = self.f_tint_1142(&Arr::of(vec![176.0, 132.0, 116.0]), [0.7, 0.16, 0.3]);
        th_7921 = self.f_tint_1142(&Arr::of(vec![232.0, 196.0, 156.0]), [0.95, 0.6, 0.7]);
        sh_7922 = self.f_wcol_1176(0, cx_7908, cy_7909);
        sn_7923 = (if (self.g_P_7154.d[20].get() > 0.3) { self.f_white_1141_0([0.95, 0.5, 0.7], f64::NAN) } else { <Arr<f64>>::u() });
        post_7924 = self.f_tint_1142(&Arr::of(vec![168.0, 136.0, 128.0]), [0.8, 0.2, 0.35]);
        rp_7925 = self.f_tint_1142(&Arr::of(vec![244.0, 228.0, 196.0]), [0.9, 0.6, 0.7]);
        j_7915 = 3;;
        'l1: while (j_7915 >= 0) {
            y_7911 = i64f(m::floor((cy_7909 - 6.0)));;
            'l2: while ((y_7911 as f64) < (cy_7909 + 7.0)) {
                x_7910 = i64f(m::floor((cx_7908 - 9.0)));;
                'l3: while ((x_7910 as f64) < (cx_7908 + 10.0)) {
                    'c3: {
                        u_7912 = ((x_7910 as f64) - cx_7908);;
                        v_7913 = ((((((y_7911 + (j_7915 * 0)) - (if (j_7915 == 3) { 2 } else { (if (j_7915 == 2) { 1 } else { 0 }) })) as f64) - cy_7909) + 0.0) / 0.46);;
                        w_7914 = ((u_7912 * ca_7905) - (v_7913 * sa_7906));;
                        v_2_10749 = ((u_7912 * sa_7906) + (v_7913 * ca_7905));;
                        w_2_10754 = (w_7914 / 7.2);;
                        if (m::abs(v_2_10749) > 2.7) {
                            break 'c3;
                        }
                        u_2_10744 = self.f_hw_1191(w_2_10754);;
                        if ((u_2_10744 < 0.0) || (m::abs(v_2_10749) > u_2_10744)) {
                            break 'c3;
                        }
                        if (j_7915 == 0) {
                            break 'c3;
                        }
                        if (j_7915 == 3) {
                            self.f_px_20_0(x_7910, y_7911, &sh_7922, 0.6);
                        } else {
                            if (j_7915 == 2) {
                                self.f_px_20_0(x_7910, y_7911, &hul2_7918, f64::NAN);
                            } else {
                                self.f_px_20_0(x_7910, y_7911, &hull_7917, f64::NAN);
                            }
                        }
                    }
                    x_7910 = x_7910 + 1;
                }
                y_7911 = y_7911 + 1;
            }
            j_7915 = j_7915 - 1;
        }
        y_3_10739 = i64f(m::floor((cy_7909 - 7.0)));;
        'l4: while ((y_3_10739 as f64) < (cy_7909 + 6.0)) {
            x_3_10742 = i64f(m::floor((cx_7908 - 9.0)));;
            'l5: while ((x_3_10742 as f64) < (cx_7908 + 10.0)) {
                'c5: {
                    u_4_10746 = ((x_3_10742 as f64) - cx_7908);;
                    v_4_10751 = ((((y_3_10739 as f64) + 1.2) - cy_7909) / 0.46);;
                    w_4_10756 = (((u_4_10746 * ca_7905) - (v_4_10751 * sa_7906)) / 7.2);;
                    v_5_10752 = ((u_4_10746 * sa_7906) + (v_4_10751 * ca_7905));;
                    if (m::abs(v_5_10752) > 2.7) {
                        break 'c5;
                    }
                    u_5_10747 = self.f_hw_1191(w_4_10756);;
                    if ((u_5_10747 < 0.0) || (m::abs(v_5_10752) > u_5_10747)) {
                        break 'c5;
                    }
                    c_7916 = (if ((m::abs(v_5_10752) > (u_5_10747 - 0.95)) || (m::abs(w_4_10756) > 0.86)) { rim_7919.clone() } else { (if ((m::abs((w_4_10756 + 0.34)) < 0.1) || (m::abs((w_4_10756 - 0.36)) < 0.1)) { th_7921.clone() } else { ins_7920.clone() }) });;
                    if (sn_7923.clone().some() && !(c_7916.clone().same(&ins_7920.clone()))) {
                        c_7916 = sn_7923.clone();;
                    } else {
                        if (sn_7923.clone().some() && ((i32i((x_3_10742 + y_3_10739)) & i32i(1)) != 0)) {
                            c_7916 = sn_7923.clone();;
                        }
                    }
                    self.f_px_20_0(x_3_10742, y_3_10739, &c_7916, f64::NAN);
                }
                x_3_10742 = x_3_10742 + 1;
            }
            y_3_10739 = y_3_10739 + 1;
        }
        x_4_10743 = self.g_BP_7237[0];;
        y_4_10740 = i64f(m::round((self.g_BP_7237[1] - ((self.g_P_7154.d[0].get() - 0.55) * 1.5))));;
        j_2_10737 = 0;;
        'l6: while (j_2_10737 < 7) {
            self.f_px_20_2(x_4_10743, ((self.g_BP_7237[1] + 1.0) - (j_2_10737 as f64)), &(if (j_2_10737 == 6) { { let t0 = sn_7923.clone(); if t0.some() { t0 } else { rp_7925.clone() } } } else { post_7924.clone() }), f64::NAN);
            self.f_px_20_2((x_4_10743 + 1.0), ((self.g_BP_7237[1] + 1.0) - (j_2_10737 as f64)), &self.f_scl_5(&post_7924, 0.78), f64::NAN);
            j_2_10737 = j_2_10737 + 1;
        }
        self.f_px_20_2((x_4_10743 - 1.0), (self.g_BP_7237[1] + 2.0), &sh_7922, 0.7);
        self.f_px_20_2((x_4_10743 + 2.0), (self.g_BP_7237[1] + 2.0), &sh_7922, 0.7);
        u_6_10748 = (self.g_BP_7237[0] + (ca_7905 * 1.6));;
        v_6_10753 = ((cy_7909 + ((sa_7906 * 6.6) * 0.46)) - 1.6);;
        self.f_line__1192(x_4_10743, (self.g_BP_7237[1] - 3.0), u_6_10748, v_6_10753, &rp_7925, 0.9);
    }

    fn f_fig_1188(&self, k_7864: &R<S9>, s_7865: &R<S6>, F_7866: &R<S10>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut M_7867: Ta<i8> = <Ta<i8>>::u();
        let mut FX_7868: Ta<f32> = <Ta<f32>>::u();
        let mut CP_7869: Ta<f32> = <Ta<f32>>::u();
        let mut TS_7870: Ta<f32> = <Ta<f32>>::u();
        let mut x_7871: i64 = 0;
        let mut y_7872: i64 = 0;
        let mut i_7873: i64 = 0;
        let mut j_7874: i64 = 0;
        let mut m_7875: i64 = 0;
        let mut c_7876: Arr<f64> = <Arr<f64>>::u();
        let mut f_7877: f64 = f64::NAN;
        let mut g_7878: f64 = f64::NAN;
        let mut dx_7879: i64 = 0;
        let mut dy_7880: i64 = 0;
        let mut a_7881: f64 = f64::NAN;
        let mut t_7882: f64 = f64::NAN;
        let mut cs_7883: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut n_7884: i64 = 0;
        let mut w_7885: bool = false;
        let mut l_7886: i64 = 0;
        let mut bl_7887: f64 = f64::NAN;
        let mut SN_7888: f64 = f64::NAN;
        let mut SL_7889: f64 = f64::NAN;
        let mut HA_7890: f64 = f64::NAN;
        let mut wh_7891: Arr<f64> = <Arr<f64>>::u();
        let mut wd_7892: Arr<f64> = <Arr<f64>>::u();
        let mut fg_7893: f64 = f64::NAN;
        let mut su_7894: f64 = f64::NAN;
        let mut q_7895: f64 = f64::NAN;
        let mut n_2_10710: i64 = 0;
        let mut i_3_10712: i64 = 0;
        let mut i_4_10713: i64 = 0;
        let mut i_5_10714: i64 = 0;
        let mut c_2_10716: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_10717: Arr<f64> = <Arr<f64>>::u();
        let mut c_5_10719: Arr<f64> = <Arr<f64>>::u();
        let mut c_6_10720: Arr<f64> = <Arr<f64>>::u();
        let mut w_3_10722: bool = false;
        let mut w_4_10723: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_10728: [f64; 3] = <[f64; 3]>::u();
        let mut m_2_10731: i64 = 0;
        let mut j_3_10734: i64 = 0;
        let mut a_3_10736: f64 = f64::NAN;
        M_7867 = self.g_G_7134.r().tm_.get();
        FX_7868 = self.g_G_7134.r().fx_.get();
        CP_7869 = self.g_G_7134.r().cp_.get();
        TS_7870 = self.g_G_7134.r().ts_.get();
        t_7882 = k_7864.t_.get();
        cs_7883 = Arr::<Arr<f64>>::of(vec![]);
        bl_7887 = self.g_P_7154.d[5].get();
        SN_7888 = (if (self.g_P_7154.d[20].get() > 0.02) { (self.g_P_7154.d[20].get() * 1.15) } else { 0.0 });
        SL_7889 = (self.g_P_7154.d[22].get() * 0.75);
        HA_7890 = (self.g_P_7154.d[21].get() * 0.6);
        wh_7891 = self.f_white_1141_0([0.95, 0.4, 0.6], f64::NAN);
        wd_7892 = self.f_mix_4(&wh_7891, &Arr::of(vec![120.0, 152.0, 200.0]), 0.3);
        fg_7893 = ((self.g_P_7154.d[12].get() * 0.1) + (self.g_P_7154.d[13].get() * 0.05));
        su_7894 = (0.4 + (0.6 * self.g_P_7154.d[6].get()));
        n_7884 = 0;;
        'l1: while (n_7884 < 2) {
            i_7873 = 0;;
            'l2: while (i_7873 < 10) {
                l_7886 = (i_7873 % 5);;
                c_7876 = self.g_FIG_7233.at(n_7884).get(l_7886);;
                if !(n_7884 != 0) {
                    c_2_10716 = self.f_mix_4(&self.f_mix_4(&c_7876, &self.g_FIY_7234.get(l_7886), (self.g_P_7154.d[8].get() * 0.3)), &self.f_scl_5(&c_7876, 0.86), (self.g_P_7154.d[7].get() * 0.7));;
                } else {
                    c_2_10716 = self.f_scl_5(&c_7876, (1.0 - (0.16 * self.g_P_7154.d[7].get())));;
                }
                w_7885 = (i_7873 > 4);;
                c_3_10717 = self.f_lit_1140_1(&c_2_10716, (if w_7885 { [1.0, (0.95 * su_7894), (0.95 * su_7894)] } else { [(0.6 + (0.1 * (l_7886 as f64))), (0.03 + (((0.05 * (l_7886 as f64)) * (l_7886 as f64)) * 0.5)), (0.1 + (0.07 * (l_7886 as f64)))] }), 1.2);;
                if ((self.g_P_7154.d[30].get() > 0.02) && !(n_7884 != 0)) {
                    self.f_verd_1161_2(&c_3_10717, 0, 1, (self.g_HWT_7157.r().get(1) * (if w_7885 { 0.2 } else { 1.0 })));
                    self.f_verd_1161_2(&c_3_10717, 0, 2, (self.g_HWT_7157.r().get(2) * (if w_7885 { 0.5 } else { 1.0 })));
                }
                if (w_7885 && (F_7866.a_.get() > 0.01)) {
                    c_3_10717 = self.f_mix_4(&c_3_10717, &Arr::<f64>::of(vec![246.0, 232.0, 255.0]), (F_7866.a_.get() * 0.5));;
                }
                let _ = cs_7883.clone().push(self.f_mix_4(&c_3_10717, &self.g_CUR_7156.r().get(5), fg_7893));
                i_7873 = i_7873 + 1;
            }
            n_7884 = n_7884 + 1;
        }
        x_7871 = (68 - 3);;
        'l3: while (x_7871 < 128) {
            g_7878 = (bl_7887 * (0.7 + (2.3 * self.f_gust_1129_0(&s_7865, x_7871))));;
            y_7872 = 0;;
            'l4: while (y_7872 < 62) {
                'c4: {
                    i_3_10712 = ((y_7872 * 60) + 0.max((x_7871 - 68)));;
                    f_7877 = FX_7868.get(i_3_10712);;
                    if (f_7877 > 0.0) {
                        q_7895 = CP_7869.get(i_3_10712);;
                        dx_7879 = i64f(m::round((f_7877 * (g_7878 + ((0.55 + (bl_7887 * 0.5)) * m::sin(((t_7882 * (0.9 + (bl_7887 * 1.6))) + q_7895)))))));;
                        dy_7880 = i64f(m::round((f_7877 * ((((0.5 + (0.5 * bl_7887)) * m::sin((((t_7882 * (0.7 + (bl_7887 * 1.3))) + (q_7895 * 1.7)) + 1.0))) - (g_7878 * 0.2)) + (((self.g_P_7154.d[20].get() + (self.g_P_7154.d[22].get() * 0.6)) + (self.g_P_7154.d[11].get() * 0.6)) * 0.9)))));;
                    } else {
                        dx_7879 = { let a_ = 0; dy_7880 = a_; a_ };;
                    }
                    m_7875 = ((x_7871 - dx_7879) - 68);;
                    if ((m_7875 < 0) || (m_7875 >= 60)) {
                        break 'c4;
                    }
                    n_2_10710 = (y_7872 - dy_7880);;
                    if (n_2_10710 < 0) {
                        n_2_10710 = 0;;
                    }
                    if (n_2_10710 >= 62) {
                        break 'c4;
                    }
                    j_7874 = ((n_2_10710 * 60) + m_7875);;
                    m_2_10731 = M_7867.geti(j_7874);;
                    if (m_2_10731 < 0) {
                        break 'c4;
                    }
                    w_3_10722 = (m_2_10731 > 15);;
                    if w_3_10722 {
                        m_2_10731 = (m_2_10731 - 16);;
                    }
                    if (((y_7872 as f64) > (self.f_brink_1112_0(x_7871) + 1.0)) && (x_7871 > 100)) {
                        break 'c4;
                    }
                    a_7881 = TS_7870.get(j_7874);;
                    if (a_7881 < SN_7888) {
                        c_5_10719 = (if ((m_2_10731 < 5) && ((i32i(j_7874) & i32i(3)) == 0)) { wd_7892.clone() } else { wh_7891.clone() });;
                    } else {
                        if ((a_7881 < SL_7889) && ((i32i((j_7874 * 7)) & i32i(3)) != 0)) {
                            c_5_10719 = wd_7892.clone();;
                        } else {
                            if ((a_7881 < HA_7890) && ((i32i((j_7874 * 5)) & i32i(3)) == 1)) {
                                c_5_10719 = wh_7891.clone();;
                            } else {
                                c_5_10719 = cs_7883.get((if (m_2_10731 < 5) { (if w_3_10722 { (5 + m_2_10731) } else { m_2_10731 }) } else { (((if w_3_10722 { 15 } else { 10 }) + m_2_10731) - 8) }));;
                            }
                        }
                    }
                    i_4_10713 = (((y_7872 * 128) + x_7871) * 3);;
                    l_g_fb_5.set(i_4_10713, c_5_10719.get(0));;
                    l_g_fb_5.set((i_4_10713 + 1), c_5_10719.get(1));;
                    l_g_fb_5.set((i_4_10713 + 2), c_5_10719.get(2));;
                }
                y_7872 = y_7872 + 1;
            }
            x_7871 = x_7871 + 1;
        }
        c_6_10720 = cs_7883.get(11);;
        w_4_10723 = cs_7883.get(17);;
        i_5_10714 = 0;;
        'l5: while (i_5_10714 < self.g_G_7134.r().roots_.r().len()) {
            q_3_10728 = self.g_G_7134.r().roots_.r().get(i_5_10714);;
            j_3_10734 = 0;;
            'l6: while ((j_3_10734 as f64) < q_3_10728[2]) {
                a_3_10736 = ((j_3_10734 as f64) / q_3_10728[2]);;
                self.f_px_20_2((q_3_10728[0] + ((a_3_10736 * a_3_10736) * ((bl_7887 * (1.0 + (4.0 * self.f_gust_1129_1(&s_7865, q_3_10728[0])))) + (m::sin(((t_7882 * 1.1) + ((i_5_10714 * 2) as f64))) * 1.1)))), (q_3_10728[1] + (j_3_10734 as f64)), &(if ((j_3_10734 as f64) > (q_3_10728[2] - 3.0)) { w_4_10723.clone() } else { c_6_10720.clone() }), 0.95);
                j_3_10734 = j_3_10734 + 1;
            }
            i_5_10714 = i_5_10714 + 1;
        }
    }

    fn f_lit_1140_3(&self, c_7458: [f64; 3], L_7459: f64, bo_7460: f64) -> [f64; 3] {
        let mut r_7461: [f64; 3] = <[f64; 3]>::u();
        let mut i_7462: i64 = 0;
        let mut j_7463: i64 = 0;
        let mut m_7464: f64 = f64::NAN;
        let mut w_7465: f64 = f64::NAN;
        let mut l_7466: f64 = f64::NAN;
        let mut u_7467: f64 = f64::NAN;
        let mut q_7468: f64 = f64::NAN;
        let mut j_3_10561: i64 = 0;
        r_7461 = [1e-7, 1e-7, 1e-7];
        m_7464 = (((c_7458[0] * 0.3) + (c_7458[1] * 0.55)) + (c_7458[2] * 0.15));
        i_7462 = 0;;
        'l1: while (i_7462 < 3) {
            'c1: {
                w_7465 = self.g_HWT_7157.r().get(i_7462);;
                if (w_7465 < 0.001) {
                    break 'c1;
                }
                l_7466 = L_7459;;
                q_7468 = (if (i_7462 != 0) { 0.74 } else { 0.97 });;
                j_7463 = 0;;
                'l2: while (j_7463 < 3) {
                    u_7467 = ((vg(&c_7458, j_7463) * q_7468) + (m_7464 * (1.0 - q_7468)));;
                    { let t0 = j_7463; let t1 = vg(&r_7461, t0); let t2 = (t1 + (((w_7465 * u_7467) * (((self.g_SK_7155.r().at(i_7462).at(3).get(j_7463) * (1.0 - l_7466)) * (if (i_7462 != 0) { { let t3 = bo_7460; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7155.r().at(i_7462).at(4).get(j_7463) * l_7466))) / 255.0)); r_7461[t0 as usize] = t2;  };
                    j_7463 = j_7463 + 1;
                }
            }
            i_7462 = i_7462 + 1;
        }
        j_3_10561 = 0;;
        'l3: while (j_3_10561 < 3) {
            r_7461[j_3_10561 as usize] = m::min(255.0, vg(&r_7461, j_3_10561));;
            j_3_10561 = j_3_10561 + 1;
        }
        return r_7461;
    }

    fn f_white_1141_1(&self, L_7469: f64, lean_7470: f64) -> Arr<f64> {
        let mut c_7471: [f64; 3] = <[f64; 3]>::u();
        let mut m_7472: f64 = f64::NAN;
        let mut l_7473: f64 = f64::NAN;
        c_7471 = self.f_lit_1140_3([255.0, 255.0, 255.0], L_7469, f64::NAN);
        m_7472 = m::max(m::max(c_7471[0], c_7471[1]), c_7471[2]);
        l_7473 = (if lean_7470.is_nan() { 0.6 } else { lean_7470 });
        return Arr::<f64>::of(vec![(m_7472 + ((c_7471[0] - m_7472) * l_7473)), (m_7472 + ((c_7471[1] - m_7472) * l_7473)), (m_7472 + ((c_7471[2] - m_7472) * l_7473))]);
    }

    fn f_brink_1112_1(&self, x_7297: f64) -> f64 {
        let l_g_BR9_7145 = self.g_BR9_7145.sl();
        return (if (((x_7297 >= 0.0) && (x_7297 < 160.0)) && (x_7297 == (i64f(m::floor(x_7297)) as f64))) { l_g_BR9_7145.getf(x_7297) } else { self.f_brink9_1110(x_7297) });
    }

    fn f_px_20_3(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        let mut c_2_8121: Arr<f64> = <Arr<f64>>::u();
        x_2_8119 = i64f(m::floor(x_367));;
        y_2_8120 = y_368;;
        if (((((x_2_8119 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8119 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8120 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8120 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8121 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8120 * 128) + x_2_8119) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_8121.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8121.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8121.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8121.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8121.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8121.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_drips_1205(&self, k_8047: &R<S9>, s_8048: &R<S6>) {
        let mut i_8049: i64 = 0;
        let mut q_8050: [f64; 2] = <[f64; 2]>::u();
        let mut y_8051: f64 = f64::NAN;
        let mut v_8052: f64 = f64::NAN;
        let mut w_8053: f64 = f64::NAN;
        let mut c_8054: Arr<f64> = <Arr<f64>>::u();
        let mut e_8055: f64 = f64::NAN;
        let mut n_8056: f64 = f64::NAN;
        let mut c_3_10821: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_10823: i64 = 0;
        let mut e_3_10826: i64 = 0;
        let mut y_3_10828: i64 = 0;
        w_8053 = self.f_clamp_2_0(((self.g_P_7154.d[25].get() * 1.5) - 0.6), 0, 1);
        if (w_8053 > 0.03) {
            c_8054 = self.f_mix_4(&self.f_white_1141_1(0.9, f64::NAN), &Arr::of(vec![200.0, 224.0, 255.0]), 0.4);;
            i_8049 = 0;;
            'l1: while (i_8049 < self.g_DRP_7255.len()) {
                q_8050 = self.g_DRP_7255.get(i_8049);;
                e_8055 = m::min(63.0, (if (q_8050[0] > 100.0) { self.f_brink_1112_1(q_8050[0]) } else { ((46 + (i_8049 * 5)) as f64) }));;
                y_8051 = q_8050[1];;
                'l2: while (y_8051 < e_8055) {
                    v_8052 = self.f_sm__1109_3(&self.g_G_7134.r().nb_.get(), (9 + (i_8049 * 40)), ((y_8051 * 3.2) - (k_8047.t_.get() * ((40 + (i_8049 * 3)) as f64))));;
                    if (v_8052 > ((0.74 - (w_8053 * 0.12)) - (self.g_P_7154.d[11].get() * 0.06))) {
                        self.f_px_20_2((q_8050[0] + (i64f(m::round(((self.g_P_7154.d[5].get() * (y_8051 - q_8050[1])) * 0.12))) as f64)), y_8051, &c_8054, 0.75);
                    }
                    y_8051 = y_8051 + 1.0;
                }
                i_8049 = i_8049 + 1;
            }
        }
        if (self.g_P_7154.d[22].get() > 0.05) {
            c_3_10821 = self.f_mix_4(&self.f_white_1141_1(0.95, f64::NAN), &Arr::of(vec![200.0, 232.0, 255.0]), 0.35);;
            i_3_10823 = 0;;
            'l3: while (i_3_10823 < 9) {
                n_8056 = self.f_hsh_615_0(((i_3_10823 as f64) * 3.7));;
                y_3_10828 = i64f(m::floor(((n_8056 * 4.0) * self.g_P_7154.d[22].get())));;
                e_3_10826 = 0;;
                'l4: while (e_3_10826 < y_3_10828) {
                    self.f_px_20_3((85.0 + ((i_3_10823 as f64) * 4.6)), ((23 - (if ((i_3_10823 > 2) && (i_3_10823 < 6)) { 2 } else { 0 })) + e_3_10826), &c_3_10821, 0.9);
                    e_3_10826 = e_3_10826 + 1;
                }
                i_3_10823 = i_3_10823 + 1;
            }
        }
    }

    fn f_rain__1200(&self, k_7983: &R<S9>, s_7984: &R<S6>) {
        let mut i_7985: i64 = 0;
        let mut q_7986: R<S17> = <R<S17>>::u();
        let mut j_7987: i64 = 0;
        let mut a_7988: f64 = f64::NAN;
        let mut dt_7989: f64 = f64::NAN;
        let mut R_7990: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut c_7991: Arr<f64> = <Arr<f64>>::u();
        let mut n_7992: f64 = f64::NAN;
        let mut sl_7993: f64 = f64::NAN;
        let mut Lh_7994: i64 = 0;
        let mut x_7995: i64 = 0;
        let mut y_7996: i64 = 0;
        let mut g_7997: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut X_7998: f64 = f64::NAN;
        let mut Y_7999: f64 = f64::NAN;
        let mut rn_8000: f64 = f64::NAN;
        let mut i_3_10780: i64 = 0;
        let mut i_4_10781: i64 = 0;
        let mut q_3_10783: Arr<f64> = <Arr<f64>>::u();
        let mut a_3_10785: i64 = 0;
        let mut j_3_10788: i64 = 0;
        dt_7989 = k_7983.dt_.get();
        R_7990 = { let t0 = s_7984.rn_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S17>>::of(vec![]); s_7984.rn_.set(t1.clone()); t1 } } };
        c_7991 = self.f_mix_4(&self.f_white_1141_1(0.95, f64::NAN), &Arr::of(vec![220.0, 232.0, 255.0]), 0.35);
        rn_8000 = self.f_clamp_2_0(((self.g_P_7154.d[16].get() - 0.1) * 1.12), 0, 1);
        if !(R_7990.len() != 0) {
            i_7985 = 0;;
            'l1: while (i_7985 < 130) {
                let _ = R_7990.clone().push({ let t2: f64 = ((self.f_hsh_615_0(((i_7985 as f64) * 3.3)) * 150.0) - 20.0); let t3: f64 = (self.f_hsh_615_0(((i_7985 as f64) * 5.1)) * 70.0); let t4: f64 = (30.0 + (self.f_hsh_615_0(((i_7985 as f64) * 9.7)) * 34.0)); let t5: bool = (s_7984.first_.get() && (self.f_hsh_615_0(((i_7985 as f64) * 1.9)) < rn_8000)); let t6: f64 = self.f_hsh_615_0(((i_7985 as f64) * 1.9)); let t7: f64 = ((i_7985 % 3) as f64); R::new(S17 { x_: Cell::new(t2), y_: Cell::new(t3), g_: Cell::new(t4), on_: Cell::new(t5), r_: Cell::new(t6), d_: Cell::new(t7) }) });
                i_7985 = i_7985 + 1;
            }
        }
        g_7997 = { let t8 = s_7984.rg_.get(); if t8.some() { t8 } else { {  let t9 = Arr::<Arr<f64>>::of(vec![]); s_7984.rg_.set(t9.clone()); t9 } } };;
        sl_7993 = (m::min(0.85, (self.g_P_7154.d[5].get() * 0.62)) + 0.04);;
        i_3_10780 = 0;;
        'l2: while (i_3_10780 < 130) {
            'c2: {
                q_7986 = R_7990.get(i_3_10780);;
                a_7988 = (((if tr(q_7986.d_.get()) { 58 } else { 44 }) as f64) * (0.9 + (q_7986.r_.get() * 0.2)));;
                {  let t10 = q_7986.y_.get(); let t11 = (t10 + (a_7988 * dt_7989)); q_7986.y_.set(t11);  };
                {  let t12 = q_7986.x_.get(); let t13 = (t12 + ((a_7988 * sl_7993) * dt_7989)); q_7986.x_.set(t13);  };
                if (q_7986.y_.get() > q_7986.g_.get()) {
                    if ((q_7986.on_.get() && (q_7986.x_.get() > 0.0)) && (q_7986.x_.get() < 128.0)) {
                        let _ = g_7997.push(Arr::<f64>::of(vec![(i64f(m::floor(q_7986.x_.get())) as f64), (i64f(m::floor(q_7986.g_.get())) as f64), 0.0]));
                    }
                    q_7986.y_.set((-4.0 - (self.rng.next() * 14.0)));;
                    q_7986.x_.set(((self.rng.next() * (128.0 + ((34.0 * sl_7993) * 2.0))) - (60.0 * sl_7993)));;
                    q_7986.g_.set((29.0 + (self.rng.next() * 35.0)));;
                    q_7986.on_.set((self.rng.next() < rn_8000));;
                }
                if !q_7986.on_.get() {
                    break 'c2;
                }
                Lh_7994 = i64f(m::round((((if tr(q_7986.d_.get()) { 4 } else { 2 }) as f64) + (self.g_P_7154.d[11].get() * 4.0))));;
                j_7987 = 0;;
                'l3: while (j_7987 < Lh_7994) {
                    x_7995 = i64f(m::floor((q_7986.x_.get() - ((j_7987 as f64) * sl_7993))));;
                    y_7996 = i64f(m::floor((q_7986.y_.get() - (j_7987 as f64))));;
                    if (((((x_7995 >= 0) && (x_7995 < 128)) && (y_7996 >= 0)) && (y_7996 < 64)) && true) {
                        self.f_bl3_618((((y_7996 * 128) + x_7995) * 3), &c_7991, (((if tr(q_7986.d_.get()) { 0.6 } else { 0.34 }) * (1.0 - (((j_7987 as f64) / (Lh_7994 as f64)) * 0.6))) * (if ((y_7996 > 21) && (y_7996 < 31)) { 0.5 } else { 1.0 })));
                    }
                    j_7987 = j_7987 + 1;
                }
            }
            i_3_10780 = i_3_10780 + 1;
        }
        if (g_7997.len() > 40) {
            let _ = g_7997.splice(0.0, ((g_7997.len() - 40) as f64), vec![]);
        }
        i_4_10781 = (g_7997.len() - 1);;
        'l4: while (i_4_10781 >= 0) {
            'c4: {
                q_3_10783 = g_7997.get(i_4_10781);;
                {  let t14 = q_3_10783.get(2); let t15 = (t14 + (dt_7989 * 1.6)); q_3_10783.set(2, t15);  };
                if (q_3_10783.get(2) >= 1.0) {
                    let _ = g_7997.splice((i_4_10781 as f64), 1.0, vec![]);
                    break 'c4;
                }
                n_7992 = ((q_3_10783.get(1) * 128.0) + q_3_10783.get(0));;
                if (self.g_G_7134.r().wm_.r().getif(n_7992) != 0) {
                    a_3_10785 = (1 + i64f(m::floor((q_3_10783.get(2) * 2.4))));;
                    Y_7999 = (0.75 * (1.0 - q_3_10783.get(2)));;
                    if (q_3_10783.get(2) < 0.25) {
                        self.f_px_20_2(q_3_10783.get(0), q_3_10783.get(1), &c_7991, 0.95);
                        self.f_px_20_2(q_3_10783.get(0), (q_3_10783.get(1) - 1.0), &c_7991, 0.7);
                    }
                    j_3_10788 = (-1);;
                    'l5: while (j_3_10788 < 2) {
                        X_7998 = (q_3_10783.get(0) + ((j_3_10788 * a_3_10785) as f64));;
                        if (((X_7998 >= 0.0) && (X_7998 < 128.0)) && (self.g_G_7134.r().wm_.r().getif(((q_3_10783.get(1) * 128.0) + X_7998)) != 0)) {
                            self.f_px_20_2(X_7998, q_3_10783.get(1), &c_7991, Y_7999);
                        }
                        j_3_10788 = (j_3_10788 + 2);;
                    }
                } else {
                    if ((q_3_10783.get(2) < 0.45) && (q_3_10783.get(1) > 40.0)) {
                        self.f_px_20_2((q_3_10783.get(0) - 1.0), (q_3_10783.get(1) - 1.0), &c_7991, 0.6);
                        self.f_px_20_2((q_3_10783.get(0) + 1.0), (q_3_10783.get(1) - 1.0), &c_7991, 0.6);
                    }
                }
            }
            i_4_10781 = i_4_10781 - 1;
        }
    }

    fn f_inn_1198(&self, x_7979: i64, y_7980: i64) -> bool {
        return false;
    }

    fn f_flakes_1201(&self, k_8001: &R<S9>, s_8002: &R<S6>) {
        let mut i_8003: i64 = 0;
        let mut q_8004: R<S18> = <R<S18>>::u();
        let mut dt_8005: f64 = f64::NAN;
        let mut t_8006: f64 = f64::NAN;
        let mut n_8007: f64 = f64::NAN;
        let mut x_8008: i64 = 0;
        let mut y_8009: i64 = 0;
        let mut st_8010: f64 = f64::NAN;
        let mut fk_8011: f64 = f64::NAN;
        let mut F_8012: Arr<R<S18>> = <Arr<R<S18>>>::u();
        let mut wc_8013: Arr<f64> = <Arr<f64>>::u();
        let mut sc__8014: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_10795: i64 = 0;
        let mut x_2_10797: f64 = f64::NAN;
        let mut y_2_10799: f64 = f64::NAN;
        dt_8005 = k_8001.dt_.get();
        t_8006 = k_8001.t_.get();
        st_8010 = self.f_clamp_2_0(((self.g_P_7154.d[18].get() - 0.25) * 1.35), 0, 1);
        fk_8011 = self.f_clamp_2_0(((self.g_P_7154.d[19].get() - 0.25) * 1.35), 0, 1);
        F_8012 = { let t0 = s_8002.fk_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S18>>::of(vec![]); s_8002.fk_.set(t1.clone()); t1 } } };
        wc_8013 = self.f_mix_4(&self.f_white_1141_1(0.95, f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        sc__8014 = self.f_mix_4(&wc_8013, &self.g_CUR_7156.r().get(5), 0.15);
        if !(F_8012.len() != 0) {
            i_8003 = 0;;
            'l1: while (i_8003 < 90) {
                let _ = F_8012.clone().push({ let t2: f64 = (self.f_hsh_615_0(((i_8003 as f64) * 4.1)) * 128.0); let t3: f64 = (self.f_hsh_615_0(((i_8003 as f64) * 6.3)) * 64.0); let t4: f64 = ((if !s_8002.first_.get() { 0 } else { (if (self.f_hsh_615_0(((i_8003 as f64) * 2.3)) < fk_8011) { 1 } else { (if ((i_8003 < 64) && (self.f_hsh_615_0(((i_8003 as f64) * 2.3)) < st_8010)) { 2 } else { 0 }) }) }) as f64); let t5: f64 = (6.0 + (self.f_hsh_615_1(i_8003) * 5.0)); let t6: bool = ((i_8003 % 3) == 0); R::new(S18 { x_: Cell::new(t2), y_: Cell::new(t3), on_: Cell::new(t4), v_: Cell::new(t5), b_: Cell::new(t6) }) });
                i_8003 = i_8003 + 1;
            }
        }
        i_3_10795 = 0;;
        'l2: while (i_3_10795 < 90) {
            'c2: {
                q_8004 = F_8012.get(i_3_10795);;
                {  let t7 = q_8004.y_.get(); let t8 = (t7 + (dt_8005 * (if (q_8004.on_.get() == 2.0) { 30.0 } else { q_8004.v_.get() }))); q_8004.y_.set(t8);  };
                {  let t9 = q_8004.x_.get(); let t10 = (t9 + ((dt_8005 * (1.0 + (self.g_P_7154.d[5].get() * 26.0))) * ((if (q_8004.on_.get() == 2.0) { 3 } else { 1 }) as f64))); q_8004.x_.set(t10);  };
                x_8008 = i64f(m::floor(self.f_clamp_2_0(q_8004.x_.get(), 0, 127)));;
                y_8009 = i64f(m::floor(self.f_clamp_2_0(q_8004.y_.get(), 0, 63)));;
                if ((q_8004.y_.get() > (if q_8004.b_.get() { 63.0 } else { (50.0 + (13.0 * self.f_hsh_615_1((i_3_10795 * 8)))) })) || ((((q_8004.y_.get() > 0.0) && (self.g_G_7134.r().wm_.r().geti(((y_8009 * 128) + x_8008)) != 0)) && (q_8004.on_.get() == 1.0)) && (self.f_hsh_615_1(((i_3_10795 * 3) + i64f(m::floor(q_8004.y_.get())))) > 0.8))) {
                    q_8004.y_.set((-2.0 - (self.rng.next() * 8.0)));;
                    q_8004.x_.set(((self.rng.next() * 134.0) - 5.0));;
                    n_8007 = self.rng.next();;
                    q_8004.on_.set(((if (n_8007 < fk_8011) { 1 } else { (if ((i_3_10795 < 64) && (self.rng.next() < st_8010)) { 2 } else { 0 }) }) as f64));;
                }
                if !tr(q_8004.on_.get()) {
                    break 'c2;
                }
                x_2_10797 = (q_8004.x_.get() + (if (q_8004.on_.get() == 1.0) { (m::sin(((t_8006 * 0.8) + (i_3_10795 as f64))) * 2.0) } else { 0.0 }));;
                y_2_10799 = q_8004.y_.get();;
                if self.f_inn_1198(i64f(m::floor(x_2_10797)), i64f(m::floor(y_2_10799))) {
                    break 'c2;
                }
                if (q_8004.on_.get() == 2.0) {
                    self.f_px_20_2(x_2_10797, y_2_10799, &sc__8014, 0.9);
                    self.f_px_20_2(x_2_10797, (y_2_10799 - 1.0), &sc__8014, 0.6);
                    if q_8004.b_.get() {
                        self.f_px_20_2((x_2_10797 + 1.0), y_2_10799, &sc__8014, 0.8);
                        self.f_px_20_2(x_2_10797, (y_2_10799 - 2.0), &sc__8014, 0.35);
                    }
                } else {
                    self.f_px_20_2(x_2_10797, y_2_10799, &wc_8013, 0.95);
                    if q_8004.b_.get() {
                        self.f_px_20_2((x_2_10797 + 1.0), y_2_10799, &wc_8013, 0.8);
                        self.f_px_20_2(x_2_10797, (y_2_10799 + 1.0), &wc_8013, 0.8);
                        self.f_px_20_2((x_2_10797 + 1.0), (y_2_10799 + 1.0), &wc_8013, 0.6);
                    }
                }
            }
            i_3_10795 = i_3_10795 + 1;
        }
    }

    fn f_px_20_4(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_8119: i64 = 0;
        let mut y_2_8120: i64 = 0;
        let mut c_2_8121: Arr<f64> = <Arr<f64>>::u();
        x_2_8119 = i64f(m::floor(x_367));;
        y_2_8120 = i64f(m::floor(y_368));;
        if (((((x_2_8119 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8119 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8120 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8120 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_8121 = self.f_C_1(&c_369);;
        i_371 = (((y_2_8120 * 128) + x_2_8119) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_8121.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_8121.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_8121.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_8121.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_8121.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_8121.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_rings_1203(&self, k_8027: &R<S9>, g_8028: &Arr<Arr<f64>>, c_8029: &Arr<f64>) {
        let mut i_8030: i64 = 0;
        let mut q_8031: Arr<f64> = <Arr<f64>>::u();
        let mut a_8032: i64 = 0;
        let mut j_8033: i64 = 0;
        let mut X_8034: f64 = f64::NAN;
        let mut Y_8035: f64 = f64::NAN;
        if (g_8028.len() > 40) {
            let _ = g_8028.splice(0.0, ((g_8028.len() - 40) as f64), vec![]);
        }
        i_8030 = (g_8028.len() - 1);;
        'l1: while (i_8030 >= 0) {
            'c1: {
                q_8031 = g_8028.get(i_8030);;
                {  let t0 = q_8031.get(2); let t1 = (t0 + (k_8027.dt_.get() * 1.6)); q_8031.set(2, t1);  };
                if (q_8031.get(2) >= 1.0) {
                    let _ = g_8028.splice((i_8030 as f64), 1.0, vec![]);
                    break 'c1;
                }
                a_8032 = (1 + i64f(m::floor((q_8031.get(2) * 2.4))));;
                Y_8035 = (0.8 * (1.0 - q_8031.get(2)));;
                if (q_8031.get(2) < 0.3) {
                    self.f_px_20_2(q_8031.get(0), (q_8031.get(1) - 1.0), &c_8029, 0.95);
                    self.f_px_20_2(q_8031.get(0), (q_8031.get(1) - 2.0), &c_8029, 0.7);
                }
                j_8033 = (-1);;
                'l2: while (j_8033 < 2) {
                    X_8034 = (q_8031.get(0) + ((j_8033 * a_8032) as f64));;
                    if (((X_8034 >= 0.0) && (X_8034 < 128.0)) && (self.g_G_7134.r().wm_.r().getif(((q_8031.get(1) * 128.0) + X_8034)) != 0)) {
                        self.f_px_20_2(X_8034, q_8031.get(1), &c_8029, Y_8035);
                    }
                    j_8033 = (j_8033 + 2);;
                }
            }
            i_8030 = i_8030 - 1;
        }
    }

    fn f_hail__1202(&self, k_8015: &R<S9>, s_8016: &R<S6>) {
        let mut i_8017: i64 = 0;
        let mut q_8018: R<S19> = <R<S19>>::u();
        let mut dt_8019: f64 = f64::NAN;
        let mut n_8020: i64 = 0;
        let mut x_8021: i64 = 0;
        let mut g_8022: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut wc_8023: Arr<f64> = <Arr<f64>>::u();
        let mut wd_8024: Arr<f64> = <Arr<f64>>::u();
        let mut hl_8025: f64 = f64::NAN;
        let mut Q_8026: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut i_3_10803: i64 = 0;
        let mut x_3_10806: i64 = 0;
        let mut n_3_10808: i64 = 0;
        dt_8019 = k_8015.dt_.get();
        g_8022 = { let t0 = s_8016.rg_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<Arr<f64>>::of(vec![]); s_8016.rg_.set(t1.clone()); t1 } } };
        wc_8023 = self.f_mix_4(&self.f_white_1141_1(0.95, f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        wd_8024 = self.f_mix_4(&wc_8023, &Arr::of(vec![144.0, 176.0, 208.0]), 0.4);
        hl_8025 = self.f_clamp_2_0(((self.g_P_7154.d[17].get() - 0.25) * 1.35), 0, 1);
        Q_8026 = { let t2 = s_8016.hb_.get(); if t2.some() { t2 } else { {  let t3 = Arr::<R<S19>>::of(vec![]); s_8016.hb_.set(t3.clone()); t3 } } };
        if !(Q_8026.len() != 0) {
            i_8017 = 0;;
            'l1: while (i_8017 < 42) {
                let _ = Q_8026.clone().push({ let t4: f64 = (self.f_hsh_615_0(((i_8017 as f64) * 4.7)) * 128.0); let t5: f64 = ((self.f_hsh_615_0(((i_8017 as f64) * 5.9)) * 60.0) - 4.0); let t6: f64 = 0.0; let t7: f64 = 58.0; let t8: f64 = 0.0; let t9: f64 = 1e-9; let t10: bool = (s_8016.first_.get() && (self.f_hsh_615_0(((i_8017 as f64) * 3.9)) < hl_8025)); R::new(S19 { x_: Cell::new(t4), y_: Cell::new(t5), g_: Cell::new(t6), v_: Cell::new(t7), b_: Cell::new(t8), k_: Cell::new(t9), on_: Cell::new(t10) }) });
                i_8017 = i_8017 + 1;
            }
        }
        i_3_10803 = 0;;
        'l2: while (i_3_10803 < 42) {
            'c2: {
                q_8018 = Q_8026.get(i_3_10803);;
                if !tr(q_8018.g_.get()) {
                    {  let t11 = (if (q_8018.x_.get() > 100.0) { m::max((self.f_brink_1112_1(q_8018.x_.get()) + 1.0), (63.0 - (self.f_hsh_615_0((((i_3_10803 as f64) * 8.1) + q_8018.x_.get())) * 12.0))) } else { (32.0 + (self.f_hsh_615_0((((i_3_10803 as f64) * 8.1) + q_8018.x_.get())) * 30.0)) }); q_8018.g_.set(t11); };
                }
                {  let t12 = q_8018.v_.get(); let t13 = (t12 + ((130.0 * dt_8019) * ((if tr(q_8018.b_.get()) { 1 } else { 0 }) as f64))); q_8018.v_.set(t13);  };
                {  let t14 = q_8018.y_.get(); let t15 = (t14 + (q_8018.v_.get() * dt_8019)); q_8018.y_.set(t15);  };
                {  let t16 = q_8018.x_.get(); let t17 = (t16 + (dt_8019 * (if tr(q_8018.b_.get()) { q_8018.k_.get() } else { 7.0 }))); q_8018.x_.set(t17);  };
                if ((q_8018.y_.get() >= q_8018.g_.get()) && (q_8018.v_.get() > 0.0)) {
                    x_8021 = self.f_clamp_2_3(i64f(m::floor(q_8018.x_.get())), 0, 127);;
                    n_8020 = ((i64f(m::floor(self.f_clamp_2_0(q_8018.g_.get(), 0, 63))) * 128) + x_8021);;
                    if ((q_8018.b_.get() < 2.0) && !(self.g_G_7134.r().wm_.r().geti(n_8020) != 0)) {
                        q_8018.y_.set(q_8018.g_.get());;
                        {  let t18 = q_8018.b_.get(); let n_ = t18 + 1.0; q_8018.b_.set(n_);  };
                        q_8018.v_.set(((if (q_8018.b_.get() == 1.0) { (-34) } else { (-18) }) as f64));;
                        q_8018.k_.set((((self.rng.next() - 0.5) * 26.0) + ((if (q_8018.g_.get() < 34.0) { (-14) } else { 0 }) as f64)));;
                    } else {
                        if (q_8018.on_.get() && (self.g_G_7134.r().wm_.r().geti(n_8020) != 0)) {
                            let _ = g_8022.push(Arr::<f64>::of(vec![(x_8021 as f64), (i64f(m::floor(q_8018.g_.get())) as f64), 0.0]));
                        }
                        q_8018.y_.set((-3.0 - (self.rng.next() * 30.0)));;
                        q_8018.x_.set((self.rng.next() * 128.0));;
                        q_8018.g_.set(0.0);;
                        q_8018.v_.set(58.0);;
                        q_8018.b_.set(0.0);;
                        q_8018.on_.set((self.rng.next() < hl_8025));;
                    }
                }
                x_3_10806 = i64f(m::floor(q_8018.x_.get()));;
                n_3_10808 = i64f(m::floor(q_8018.y_.get()));;
                if ((((!q_8018.on_.get() || self.f_inn_1198(x_3_10806, n_3_10808)) || self.f_inn_1198((x_3_10806 + 1), n_3_10808)) || self.f_inn_1198(x_3_10806, (n_3_10808 + 1))) || self.f_inn_1198((x_3_10806 + 1), (n_3_10808 + 1))) {
                    break 'c2;
                }
                self.f_px_20_4(q_8018.x_.get(), q_8018.y_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 1);
                self.f_px_20_4((q_8018.x_.get() + 1.0), q_8018.y_.get(), &wc_8023, 1);
                self.f_px_20_4(q_8018.x_.get(), (q_8018.y_.get() + 1.0), &wc_8023, 1);
                self.f_px_20_4((q_8018.x_.get() + 1.0), (q_8018.y_.get() + 1.0), &wd_8024, 1);
            }
            i_3_10803 = i_3_10803 + 1;
        }
        if (self.g_P_7154.d[16].get() < 0.02) {
            self.f_rings_1203(&k_8015, &g_8022, &wc_8023);
        }
    }

    fn f_lit_1140_4(&self, c_7458: &Arr<f64>, L_7459: f64, bo_7460: f64) -> Arr<f64> {
        let mut r_7461: Arr<f64> = <Arr<f64>>::u();
        let mut i_7462: i64 = 0;
        let mut j_7463: i64 = 0;
        let mut m_7464: f64 = f64::NAN;
        let mut w_7465: f64 = f64::NAN;
        let mut l_7466: f64 = f64::NAN;
        let mut u_7467: f64 = f64::NAN;
        let mut q_7468: f64 = f64::NAN;
        let mut j_3_10561: i64 = 0;
        r_7461 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7464 = (((c_7458.get(0) * 0.3) + (c_7458.get(1) * 0.55)) + (c_7458.get(2) * 0.15));
        i_7462 = 0;;
        'l1: while (i_7462 < 3) {
            'c1: {
                w_7465 = self.g_HWT_7157.r().get(i_7462);;
                if (w_7465 < 0.001) {
                    break 'c1;
                }
                l_7466 = L_7459;;
                q_7468 = (if (i_7462 != 0) { 0.74 } else { 0.97 });;
                j_7463 = 0;;
                'l2: while (j_7463 < 3) {
                    u_7467 = ((c_7458.get(j_7463) * q_7468) + (m_7464 * (1.0 - q_7468)));;
                    { let t0 = j_7463; let t1 = r_7461.get(t0); let t2 = (t1 + (((w_7465 * u_7467) * (((self.g_SK_7155.r().at(i_7462).at(3).get(j_7463) * (1.0 - l_7466)) * (if (i_7462 != 0) { { let t3 = bo_7460; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7155.r().at(i_7462).at(4).get(j_7463) * l_7466))) / 255.0)); r_7461.set(t0, t2);  };
                    j_7463 = j_7463 + 1;
                }
            }
            i_7462 = i_7462 + 1;
        }
        j_3_10561 = 0;;
        'l3: while (j_3_10561 < 3) {
            r_7461.set(j_3_10561, m::min(255.0, r_7461.get(j_3_10561)));;
            j_3_10561 = j_3_10561 + 1;
        }
        return r_7461.clone();
    }

    fn f_seeds_1204(&self, k_8036: &R<S9>, s_8037: &R<S6>) {
        let mut i_8038: i64 = 0;
        let mut q_8039: R<S20> = <R<S20>>::u();
        let mut dt_8040: f64 = f64::NAN;
        let mut t_8041: f64 = f64::NAN;
        let mut a_8042: f64 = f64::NAN;
        let mut c_8043: Arr<f64> = <Arr<f64>>::u();
        let mut j_8044: i64 = 0;
        let mut Z_8045: Arr<R<S20>> = <Arr<R<S20>>>::u();
        let mut lc_8046: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_3_10815: i64 = 0;
        dt_8040 = k_8036.dt_.get();
        t_8041 = k_8036.t_.get();
        Z_8045 = { let t0 = s_8037.lf_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S20>>::of(vec![]); s_8037.lf_.set(t1.clone()); t1 } } };
        if !(Z_8045.len() != 0) {
            i_8038 = 0;;
            'l1: while (i_8038 < 12) {
                let _ = Z_8045.clone().push({ let t2: f64 = (self.f_hsh_615_0(((i_8038 as f64) * 3.1)) * 150.0); let t3: f64 = (24.0 + (self.f_hsh_615_0(((i_8038 as f64) * 7.9)) * 30.0)); let t4: bool = (s_8037.first_.get() && (self.f_hsh_615_0(((i_8038 as f64) * 5.5)) < self.g_P_7154.d[5].get())); R::new(S20 { x_: Cell::new(t2), y_: Cell::new(t3), on_: Cell::new(t4) }) });
                i_8038 = i_8038 + 1;
            }
        }
        lc_8046 = Arr::<Arr<f64>>::of(vec![self.f_lit_1140_4(&self.f_C_1(&Arr::of(vec![255.0, 240.0, 216.0])), 0.8, f64::NAN), self.f_lit_1140_4(&self.f_C_1(&Arr::of(vec![244.0, 216.0, 144.0])), 0.8, f64::NAN), self.f_lit_1140_4(&self.f_C_1(&Arr::of(vec![255.0, 228.0, 224.0])), 0.8, f64::NAN)]);
        i_3_10815 = 0;;
        'l2: while (i_3_10815 < 12) {
            'c2: {
                q_8039 = Z_8045.get(i_3_10815);;
                a_8042 = (16.0 + (34.0 * self.f_gust_1129_1(&s_8037, q_8039.x_.get())));;
                {  let t5 = q_8039.x_.get(); let t6 = (t5 + ((a_8042 * dt_8040) * (0.8 + (0.4 * self.f_hsh_615_1(i_3_10815))))); q_8039.x_.set(t6);  };
                {  let t7 = q_8039.y_.get(); let t8 = (t7 + (((m::sin(((t_8041 * 1.6) + ((i_3_10815 * 2) as f64))) * 7.0) + 1.0) * dt_8040)); q_8039.y_.set(t8);  };
                if (q_8039.x_.get() > 132.0) {
                    q_8039.x_.set((-4.0 - (self.rng.next() * 30.0)));;
                    q_8039.y_.set((22.0 + (self.rng.next() * 32.0)));;
                    q_8039.on_.set((self.rng.next() < ((self.g_P_7154.d[5].get() - 0.3) * 1.5)));;
                }
                if (!q_8039.on_.get() || self.f_inn_1198(i64f(m::floor(q_8039.x_.get())), i64f(m::floor(q_8039.y_.get())))) {
                    break 'c2;
                }
                c_8043 = lc_8046.get((i_3_10815 % 3));;
                j_8044 = (i64f(m::floor(((t_8041 * 4.0) + (i_3_10815 as f64)))) % 3);;
                self.f_px_20_2(q_8039.x_.get(), q_8039.y_.get(), &c_8043, f64::NAN);
                self.f_px_20_2((q_8039.x_.get() + 1.0), (q_8039.y_.get() + ((if (j_8044 == 1) { 1 } else { 0 }) as f64)), &c_8043, f64::NAN);
                if (j_8044 == 2) {
                    self.f_px_20_2(q_8039.x_.get(), (q_8039.y_.get() + 1.0), &c_8043, f64::NAN);
                }
            }
            i_3_10815 = i_3_10815 + 1;
        }
    }

    fn f_falling_1199(&self, k_7981: &R<S9>, s_7982: &R<S6>) {
        if ((self.g_P_7154.d[16].get() > 0.02) || s_7982.rn_.get().some()) {
            self.f_rain__1200(&k_7981, &s_7982);
        }
        if (((self.g_P_7154.d[18].get() > 0.02) || (self.g_P_7154.d[19].get() > 0.02)) || s_7982.fk_.get().some()) {
            self.f_flakes_1201(&k_7981, &s_7982);
        }
        if ((self.g_P_7154.d[17].get() > 0.02) || s_7982.hb_.get().some()) {
            self.f_hail__1202(&k_7981, &s_7982);
        }
        if ((self.g_P_7154.d[5].get() > 0.2) || s_7982.lf_.get().some()) {
            self.f_seeds_1204(&k_7981, &s_7982);
        }
    }

    fn f_anon_1206(&self, c_8057: &R<S7>, o_8058: &R<S0>) {
        let l_g_NN_7195 = self.g_NN_7195.sl();
        let mut k_8059: R<S9> = <R<S9>>::u();
        let mut s_8060: R<S6> = <R<S6>>::u();
        let mut f_8061: R<S10> = <R<S10>>::u();
        let mut i_8062: i64 = 0;
        k_8059 = self.f_wk_88(&c_8057, &o_8058);
        s_8060 = { let t0 = c_8057.st_.r().rdl_.get(); if t0.some() { t0 } else { { let t1 = c_8057.st_.get(); let t2 = R::new(S6 { wt_: JC::new(<R<S14>>::u()), first_: Cell::new(false), hw_: JC::new(<Ta<f64>>::u()), bow_: Cell::new(f64::NAN), bi_: Cell::new(f64::NAN), g_: JC::new(<NMap<f64>>::u()), sc_: Cell::new(Sym(0)), hr_: Cell::new(f64::NAN), ka_: Cell::new(f64::NAN), kh_: Cell::new(f64::NAN), gt_: Cell::new(f64::NAN), wv_: Cell::new(f64::NAN), tp_: Cell::new(f64::NAN), bore_: Cell::new(f64::NAN), br_: Cell::new(f64::NAN), bs_: Cell::new(f64::NAN), turn_: Cell::new(f64::NAN), fld_: Cell::new(f64::NAN), ba_: Cell::new(f64::NAN), bob_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), dd_: Cell::new(f64::NAN), sunx_: Cell::new(f64::NAN), lm_: Cell::new(f64::NAN), sgp_: Cell::new(f64::NAN), fl_: JC::new(<R<S15>>::u()), sfr_: JC::new(<R<S16>>::u()), dfa_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S17>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), fk_: JC::new(<Arr<R<S18>>>::u()), hb_: JC::new(<Arr<R<S19>>>::u()), lf_: JC::new(<Arr<R<S20>>>::u()) }); t1.rdl_.set(t2.clone()); t2 } } };
        if !self.g_G_7134.get().some() {
            self.f_build_1113();
        }
        let _ = self.f_state_1139(&k_8059, &s_8060, &o_8058);
        self.f_tides_1138(&k_8059, &s_8060);
        self.f_boatmove_1189(&k_8059, &s_8060);
        self.f_flockmove_1195(&k_8059, &s_8060);
        self.g_s1_7220.set(((s_8060.hw_.r().get(1) * self.f_smooth01_150_3(self.g_P_7154.d[6].get(), 0.3, 0.85)) * 0.9));;
        self.g_s2_7221.set(((s_8060.hw_.r().get(2) * self.f_smooth01_150_3(self.g_P_7154.d[6].get(), 0.3, 0.85)) * 0.8));;
        self.f_storm__1145(&k_8059, &s_8060);
        f_8061 = self.f_flash_1153(&k_8059, &s_8060);;
        self.g_P_7154.d[28].set((f_8061.a_.get() * 0.9));;
        self.f_heaven_1146(&k_8059, &s_8060);
        self.f_clouds_1157(&k_8059, &s_8060, &f_8061);
        self.f_land_1175(&k_8059, &s_8060, &f_8061);
        self.f_beacon_1197(&k_8059, &s_8060);
        if !(s_8060.bow_.get().is_nan()) {
            {  let t3 = s_8060.bow_.get(); let t4 = (t3 + k_8059.dt_.get()); s_8060.bow_.set(t4);  };
            if (s_8060.bow_.get() > 80.0) {
                s_8060.bow_.set(f64::NAN);;
            }
        }
        {  let t5 = self.f_clamp_2_0((s_8060.bi_.get() + (if ((s_8060.bow_.get() > 5.0) && (s_8060.hr_.get() == 0.0)) { (k_8059.dt_.get() / 7.0) } else { ((-k_8059.dt_.get()) / 11.0) })), 0, 1); s_8060.bi_.set(t5); };
        self.f_bow__1158(62, 46, 42, 6, ((self.f_smooth01_150_2(s_8060.bi_.get(), 0, 1) * 0.6) * s_8060.hw_.r().get(0)));
        self.f_surf_1177(&k_8059, &s_8060);
        self.f_plume_1171(&k_8059, &s_8060);
        self.f_crests_1193(&k_8059, &s_8060);
        self.f_mist_1181(&k_8059, &s_8060);
        self.f_flock_1196(&k_8059, &s_8060);
        self.f_stalks_1186(&k_8059, &s_8060, &self.g_G_7134.r().tips_.get(), false);
        if (f_8061.a_.get() > 0.01) {
            i_8062 = (13 * 128);;
            'l1: while (i_8062 < 8192) {
                if (((l_g_NN_7195.geti(i_8062) != 0) && (l_g_NN_7195.geti(i_8062) < 70)) && (self.g_G_7134.r().sh_.r().geti(i_8062) > 3)) {
                    self.f_bl3_618((i_8062 * 3), &Arr::<f64>::of(vec![240.0, 226.0, 255.0]), (f_8061.a_.get() * 0.42));
                }
                i_8062 = i_8062 + 1;
            }
        }
        self.f_boat_1190(&k_8059, &s_8060);
        self.f_stalks_1186(&k_8059, &s_8060, &self.g_G_7134.r().blades_.get(), true);
        self.f_fig_1188(&k_8059, &s_8060, &f_8061);
        self.f_drips_1205(&k_8059, &s_8060);
        self.f_falling_1199(&k_8059, &s_8060);
        s_8060.first_.set(false);;
    }

    fn f___frame_1208(&self, op_8064: f64, t_8065: f64, dt_8066: f64, tod_8067: Sym, wx_8068: Sym, wind_8069: f64, page_8070: Sym, haze_8071: f64, lights_8072: bool, k_8073: f64, tt_8074: f64, p_8075: f64) {
        let mut o_8076: R<S0> = <R<S0>>::u();
        if (op_8064 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), rdl_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_8076 = R::new(S0 { tod_: Cell::new(tod_8067), wx_: Cell::new(wx_8068), wind_: Cell::new(wind_8069), haze_: Cell::new(haze_8071), lights_: Cell::new(lights_8072), future_: Cell::new(wx_8068), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_8070) });
        self.g___c_308.t_.set(t_8065);;
        self.g___c_308.dt_.set(dt_8066);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_1206(&self.g___c_308, &o_8076);
        self.f_noClip_19();
    }
}
