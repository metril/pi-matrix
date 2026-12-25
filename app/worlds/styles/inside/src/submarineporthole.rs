// Converted from the JS world "submarineporthole" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("submarineporthole.bin");
static BLOBS: [&[u8]; 15] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/618b8bf5a1.bin"), include_bytes!("blobs/56ba741079.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    subm2_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), subm2_: Ld::ld(r) } } }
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
    q_: JC<NMap<Arr<f64>>>,
    pg_: Cell<Sym>,
    age_: Cell<f64>,
    bow_: Cell<f64>,
    L_: JC<Arr<Ta<f64>>>,
    p1_: Cell<f64>,
    p2_: Cell<f64>,
    p3_: Cell<f64>,
    dr_: Cell<f64>,
    sd_: Cell<f64>,
    kp_: Cell<f64>,
    sp_: Cell<f64>,
    cl_: JC<Arr<R<S14>>>,
    dp_: JC<Arr<R<S16>>>,
    hl_: JC<Arr<R<S17>>>,
    film_: JC<Ta<f64>>,
    wh_: JC<R<S18>>,
    gu_: JC<R<S19>>,
    sh_: JC<R<S20>>,
    lk_: Cell<f64>,
    pn_: Cell<f64>,
    la_: Cell<f64>,
    slp_: Cell<f64>,
    sk_: Cell<f64>,
    sa_: Cell<f64>,
    sfr_: JC<R<S21>>,
    stw_: Cell<f64>,
    dfa_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { q_: Ld::ld(r), pg_: Ld::ld(r), age_: Ld::ld(r), bow_: Ld::ld(r), L_: Ld::ld(r), p1_: Ld::ld(r), p2_: Ld::ld(r), p3_: Ld::ld(r), dr_: Ld::ld(r), sd_: Ld::ld(r), kp_: Ld::ld(r), sp_: Ld::ld(r), cl_: Ld::ld(r), dp_: Ld::ld(r), hl_: Ld::ld(r), film_: Ld::ld(r), wh_: Ld::ld(r), gu_: Ld::ld(r), sh_: Ld::ld(r), lk_: Ld::ld(r), pn_: Ld::ld(r), la_: Ld::ld(r), slp_: Ld::ld(r), sk_: Ld::ld(r), sa_: Ld::ld(r), sfr_: Ld::ld(r), stw_: Ld::ld(r), dfa_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S40>>,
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
    page_: Cell<Sym>,
    pg_: Cell<Sym>,
    tn_: Cell<f64>,
    g_: JC<Ta<f64>>,
    Z_: JC<R<S26>>,
    pn_: Cell<f64>,
    s0_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    fa_: JC<Arr<f64>>,
    w0_: JC<Arr<f64>>,
    w1_: JC<Arr<f64>>,
    shc_: JC<Arr<f64>>,
    lt_: JC<Arr<f64>>,
    lr_: JC<Arr<f64>>,
    fl_: Cell<f64>,
    fn__: Cell<f64>,
    fx_: Cell<f64>,
    hz_: Cell<f64>,
    U_: JC<FnV<dyn Fn(&W, &Arr<f64>, f64) -> Arr<f64> + 'static>>,
    T_: JC<FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + 'static>>,
    mc_: JC<Arr<Arr<f64>>>,
    R1_: JC<FnV<dyn Fn(&W, &Arr<f64>, f64) -> Arr<f64> + 'static>>,
    lean_: Cell<f64>,
    cal_: Cell<f64>,
    pool_: Cell<f64>,
    pw_: Cell<f64>,
    gl_: Cell<f64>,
    bow_: Cell<f64>,
    au_: Cell<f64>,
    be_: Cell<f64>,
    warm_: Cell<f64>,
    du_: Cell<f64>,
    ni_: Cell<f64>,
    dy_: Cell<f64>,
    foam_: JC<Arr<f64>>,
    bub_: JC<Arr<f64>>,
    skin_: JC<Arr<f64>>,
    wc_: JC<Arr<f64>>,
    drop_: JC<Arr<f64>>,
    flk_: JC<Arr<f64>>,
    skA_: JC<Arr<f64>>,
    skB_: JC<Arr<f64>>,
    cw_: JC<Arr<f64>>,
    cs_: JC<Arr<f64>>,
    cd_: JC<Arr<f64>>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { page_: Ld::ld(r), pg_: Ld::ld(r), tn_: Ld::ld(r), g_: Ld::ld(r), Z_: Ld::ld(r), pn_: Ld::ld(r), s0_: Ld::ld(r), s1_: Ld::ld(r), fa_: Ld::ld(r), w0_: Ld::ld(r), w1_: Ld::ld(r), shc_: Ld::ld(r), lt_: Ld::ld(r), lr_: Ld::ld(r), fl_: Ld::ld(r), fn__: Ld::ld(r), fx_: Ld::ld(r), hz_: Ld::ld(r), U_: Ld::ld(r), T_: Ld::ld(r), mc_: Ld::ld(r), R1_: Ld::ld(r), lean_: Ld::ld(r), cal_: Ld::ld(r), pool_: Ld::ld(r), pw_: Ld::ld(r), gl_: Ld::ld(r), bow_: Ld::ld(r), au_: Ld::ld(r), be_: Ld::ld(r), warm_: Ld::ld(r), du_: Ld::ld(r), ni_: Ld::ld(r), dy_: Ld::ld(r), foam_: Ld::ld(r), bub_: Ld::ld(r), skin_: Ld::ld(r), wc_: Ld::ld(r), drop_: Ld::ld(r), flk_: Ld::ld(r), skA_: Ld::ld(r), skB_: Ld::ld(r), cw_: Ld::ld(r), cs_: Ld::ld(r), cd_: Ld::ld(r) } } }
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
static K_S12: [Sym; 3] = [Sym(217), Sym(135), Sym(134)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 217 => Some(0), 135 => Some(1), 134 => Some(2), _ => None } }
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
    on_: Cell<f64>,
    x_: Cell<f64>,
    v_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { on_: Ld::ld(r), x_: Ld::ld(r), v_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S15 {
    _0_: Cell<Sym>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S16 {
    p_: Cell<f64>,
    x_: Cell<f64>,
    z_: Cell<f64>,
    on_: Cell<f64>,
    h_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { p_: Ld::ld(r), x_: Ld::ld(r), z_: Ld::ld(r), on_: Ld::ld(r), h_: Ld::ld(r) } } }
pub struct S17 {
    p_: Cell<f64>,
    x_: Cell<f64>,
    z_: Cell<f64>,
    on_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { p_: Ld::ld(r), x_: Ld::ld(r), z_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S18 {
    p_: Cell<f64>,
    n_: Cell<f64>,
    d_: Cell<f64>,
    big_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { p_: Ld::ld(r), n_: Ld::ld(r), d_: Ld::ld(r), big_: Ld::ld(r) } } }
pub struct S19 {
    p_: Cell<f64>,
    k_: Cell<Sym>,
    d_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { p_: Ld::ld(r), k_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S20 {
    p_: Cell<f64>,
    on_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { p_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S21 {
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
    m_: JC<R<S31>>,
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
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { t_: Ld::ld(r), on_: Ld::ld(r), flash_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), storm_: Ld::ld(r), kind_: Ld::ld(r), id_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), nb_: Ld::ld(r), tb_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), x1_: Ld::ld(r), x0_: Ld::ld(r), m_: Ld::ld(r), free_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), row_: Ld::ld(r), fresh_: Ld::ld(r), sl_: Ld::ld(r), from_: Ld::ld(r), X_: Ld::ld(r), bs_: Ld::ld(r), last_: Ld::ld(r), px_: Ld::ld(r), py_: Ld::ld(r), fx_: Ld::ld(r), pn_: Ld::ld(r), bx_: Ld::ld(r), fy_: Ld::ld(r), gain_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), ground_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), rain_: Ld::ld(r), by_: Ld::ld(r), pt_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), c_: Ld::ld(r), q_: Ld::ld(r) } } }
pub struct S22 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<Sym>; 12],
    x: Extra<Sym>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 12] = [Sym(133), Sym(218), Sym(219), Sym(220), Sym(221), Sym(132), Sym(222), Sym(223), Sym(224), Sym(131), Sym(225), Sym(130)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 218 => Some(1), 219 => Some(2), 220 => Some(3), 221 => Some(4), 132 => Some(5), 222 => Some(6), 223 => Some(7), 224 => Some(8), 131 => Some(9), 225 => Some(10), 130 => Some(11), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> Sym { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// C P W O F R D H E N G S
    d: [JC<Arr<f64>>; 12],
    x: Extra<Arr<f64>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    /// C0 C1 C2 P0 P1 P2 W0 W1 W2 O0 O1 O2 F0 F1 F2 R0 R1 R2 D0 D1 D2 H0 H1 H2 E0 E1 E2 N0 N1 N2 G0 G1 G2 S0 S1 S2
    d: [JC<Arr<f64>>; 36],
    x: Extra<Arr<f64>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 36] = [Sym(226), Sym(136), Sym(183), Sym(227), Sym(228), Sym(137), Sym(229), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(187), Sym(189), Sym(242), Sym(243), Sym(244), Sym(245), Sym(246), Sym(247), Sym(248), Sym(249), Sym(138), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 226 => Some(0), 136 => Some(1), 183 => Some(2), 227 => Some(3), 228 => Some(4), 137 => Some(5), 229 => Some(6), 230 => Some(7), 231 => Some(8), 232 => Some(9), 233 => Some(10), 234 => Some(11), 235 => Some(12), 236 => Some(13), 237 => Some(14), 238 => Some(15), 239 => Some(16), 240 => Some(17), 241 => Some(18), 187 => Some(19), 189 => Some(20), 242 => Some(21), 243 => Some(22), 244 => Some(23), 245 => Some(24), 246 => Some(25), 247 => Some(26), 248 => Some(27), 249 => Some(28), 138 => Some(29), 250 => Some(30), 251 => Some(31), 252 => Some(32), 253 => Some(33), 254 => Some(34), 255 => Some(35), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// P0 C1 R1 P2 D1
    d: [Cell<Sym>; 5],
    x: Extra<Sym>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 5] = [Sym(227), Sym(136), Sym(239), Sym(137), Sym(187)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 227 => Some(0), 136 => Some(1), 239 => Some(2), 137 => Some(3), 187 => Some(4), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> Sym { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    whale_: JC<R<S36>>,
    turtle_: JC<R<S36>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { whale_: Ld::ld(r), turtle_: Ld::ld(r) } } }
pub struct S27 {
    /// C0 P0 W0 O0 F0 R0 D0 H0 E0 N0 G0 S0 C1 P1 W1 O1 F1 R1 D1 H1 E1 N1 G1 S1
    d: [Cell<f64>; 24],
    x: Extra<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 24] = [Sym(226), Sym(227), Sym(229), Sym(232), Sym(235), Sym(238), Sym(241), Sym(242), Sym(245), Sym(248), Sym(250), Sym(253), Sym(136), Sym(228), Sym(230), Sym(233), Sym(236), Sym(239), Sym(187), Sym(243), Sym(246), Sym(249), Sym(251), Sym(254)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 226 => Some(0), 227 => Some(1), 229 => Some(2), 232 => Some(3), 235 => Some(4), 238 => Some(5), 241 => Some(6), 242 => Some(7), 245 => Some(8), 248 => Some(9), 250 => Some(10), 253 => Some(11), 136 => Some(12), 228 => Some(13), 230 => Some(14), 233 => Some(15), 236 => Some(16), 239 => Some(17), 187 => Some(18), 243 => Some(19), 246 => Some(20), 249 => Some(21), 251 => Some(22), 254 => Some(23), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> f64 { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
    /// O2 F2 D2 E2 S0 S1 S2 R2 H2
    d: [Cell<f64>; 9],
    x: Extra<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 9] = [Sym(234), Sym(237), Sym(189), Sym(247), Sym(253), Sym(254), Sym(255), Sym(240), Sym(244)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 234 => Some(0), 237 => Some(1), 189 => Some(2), 247 => Some(3), 253 => Some(4), 254 => Some(5), 255 => Some(6), 240 => Some(7), 244 => Some(8), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> f64 { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
    /// C W S F N
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 5] = [Sym(69), Sym(89), Sym(85), Sym(72), Sym(80)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 89 => Some(1), 85 => Some(2), 72 => Some(3), 80 => Some(4), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> f64 { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S30 {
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
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S31 {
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
    en_: JC<Arr<R<S32>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S32 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S33 {
    _0_: JC<Arr<f64>>,
    _1_: Cell<f64>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S34 {
    /// C P W O F R D H E N G S
    d: [Cell<[f64; 2]>; 12],
    x: Extra<[f64; 2]>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> [f64; 2] { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 2]) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    /// fair big small gust cold
    d: [JC<Arr<f64>>; 5],
    x: Extra<Arr<f64>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 5] = [Sym(213), Sym(214), Sym(149), Sym(215), Sym(216)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 213 => Some(0), 214 => Some(1), 149 => Some(2), 215 => Some(3), 216 => Some(4), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    L_: Cell<f64>,
    H_: Cell<f64>,
    a_: JC<Ta<u8>>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { w_: Ld::ld(r), h_: Ld::ld(r), L_: Ld::ld(r), H_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S37 {
    b_: JC<Arr<[f64; 2]>>,
    f_: JC<Arr<Arr<[f64; 2]>>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { b_: Ld::ld(r), f_: Ld::ld(r) } } }
pub struct S38 {
    /// C P W O F R D H E N G S
    d: [Cell<[f64; 5]>; 12],
    x: Extra<[f64; 5]>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S38: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S38_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S38 {
    fn dg(&self, k: Sym) -> [f64; 5] { match K_S38_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 5]) { match K_S38_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S39 {
    p_: JC<Arr<f64>>,
    c_: JC<Arr<f64>>,
    lv_: JC<Arr<f64>>,
    wv_: JC<Arr<f64>>,
    n_: JC<Arr<f64>>,
    m_: JC<Arr<f64>>,
    ca_: JC<Arr<f64>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { p_: Ld::ld(r), c_: Ld::ld(r), lv_: Ld::ld(r), wv_: Ld::ld(r), n_: Ld::ld(r), m_: Ld::ld(r), ca_: Ld::ld(r) } } }
pub struct S40 {
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 {  } } }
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
    g___c_308: R<S7>,
    g_DATA_3697: Arr<R<S2>>,
    g_MAPS_3702: Arr<R<S1>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_PAL_6275: R<S24>,
    g_GN_6277: Arr<Sym>,
    g_GRW_6279: R<S23>,
    g_SCH_6280: R<S38>,
    g_WARM_6281: R<S27>,
    g_BEAM_6282: R<S28>,
    g_SF_6288: Ta<f32>,
    g_RL_6289: Cell<f64>,
    g_HY_6290: Cell<f64>,
    g_WL_6291: Cell<f64>,
    g_SPA_6292: Arr<f64>,
    g_SPB_6293: Arr<f64>,
    g_TT_6294: Cell<f64>,
    g_DT_6295: Cell<f64>,
    g_FIRST_6296: Cell<bool>,
    g_ST_6297: JC<R<S6>>,
    g_SN_6298: Ta<f32>,
    g_ROOM_6299: JC<R<S39>>,
    g_MATS_6303: Arr<R<S33>>,
    g_UND_6305: JC<Ta<u8>>,
    g_LUT_6306: Ta<f32>,
    g_HZ_6307: Ta<f64>,
    g_KEL_6312: Arr<[f64; 5]>,
    g_ZOO_6315: R<S26>,
    g_GUEST_6323: R<S25>,
    g_FOF_6326: Arr<[f64; 4]>,
    g_CLO_6337: R<S35>,
    g_CLD_6339: Arr<R<S15>>,
    g_LID_6341: JC<Ta<u8>>,
    g_FLO_6346: JC<R<S37>>,
    g_RIM_6363: JC<Ta<f32>>,
    g_PGS_6373: R<S22>,
    g_SLP_6374: R<S34>,
}
impl Core for W {
    const ID: &'static str = "submarineporthole";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_PAL_6275: Ld::ld(r), g_GN_6277: Ld::ld(r), g_GRW_6279: Ld::ld(r), g_SCH_6280: Ld::ld(r), g_WARM_6281: Ld::ld(r), g_BEAM_6282: Ld::ld(r), g_SF_6288: Ld::ld(r), g_RL_6289: Ld::ld(r), g_HY_6290: Ld::ld(r), g_WL_6291: Ld::ld(r), g_SPA_6292: Ld::ld(r), g_SPB_6293: Ld::ld(r), g_TT_6294: Ld::ld(r), g_DT_6295: Ld::ld(r), g_FIRST_6296: Ld::ld(r), g_ST_6297: Ld::ld(r), g_SN_6298: Ld::ld(r), g_ROOM_6299: Ld::ld(r), g_MATS_6303: Ld::ld(r), g_UND_6305: Ld::ld(r), g_LUT_6306: Ld::ld(r), g_HZ_6307: Ld::ld(r), g_KEL_6312: Ld::ld(r), g_ZOO_6315: Ld::ld(r), g_GUEST_6323: Ld::ld(r), g_FOF_6326: Ld::ld(r), g_CLO_6337: Ld::ld(r), g_CLD_6339: Ld::ld(r), g_LID_6341: Ld::ld(r), g_FLO_6346: Ld::ld(r), g_RIM_6363: Ld::ld(r), g_PGS_6373: Ld::ld(r), g_SLP_6374: Ld::ld(r) }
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
        let mut k_2_8349: i64 = 0;
        let mut k_3_8350: i64 = 0;
        let mut k_4_8351: i64 = 0;
        let mut i_2_8352: i64 = 0;
        let mut i_3_8353: i64 = 0;
        let mut i_4_8354: i64 = 0;
        let mut p_2_8359: i64 = 0;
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
        i_2_8352 = 0;;
        'l2: while (i_2_8352 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8352 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8352 = i_2_8352 + 1;
        }
        i_3_8353 = 0;;
        'l3: while (i_3_8353 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8353 = i_3_8353 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8354 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8354 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8354 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8354; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8354, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8354, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8349 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8354; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8349) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8350 = (H_3761.geti(i_4_8354) - p_3765);;
                    k_4_8351 = (if (k_3_8350 < (-1)) { 0 } else { (if (k_3_8350 < 0) { 1 } else { (if (k_3_8350 == 0) { 2 } else { (if (k_3_8350 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8359 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8354; let t6 = self.f_sym_594((4096 + (((p_2_8359 * 5) + k_4_8351) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7203: Arr<f64> = <Arr<f64>>::u();
        c_2_7203 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7203.get(0));
        g_341 = self.f_lin_9(c_2_7203.get(1));
        b_342 = self.f_lin_9(c_2_7203.get(2));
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
        let mut l_2_7204: f64 = f64::NAN;
        let mut m_2_7205: f64 = f64::NAN;
        let mut s_2_7206: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7204 = ((l_347 * l_347) * l_347);;
        m_2_7205 = ((m_348 * m_348) * m_348);;
        s_2_7206 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7204) - (3.3077115913 * m_2_7205)) + (0.2309699292 * s_2_7206))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7204) + (2.6097574011 * m_2_7205)) - (0.3413193965 * s_2_7206))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7204) - (0.7034186147 * m_2_7205)) + (1.707614701 * s_2_7206))) as f64)]);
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

    fn f_hsh_902_0(&self, n_6386: f64) -> f64 {
        let mut s_6387: f64 = f64::NAN;
        s_6387 = (m::sin(((n_6386 * 127.1) + 3.7)) * 43758.5453);
        return (s_6387 - (i64f(m::floor(s_6387)) as f64));
    }

    fn f_newDrops_971(&self) -> Arr<R<S16>> {
        let mut L_6898: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut i_6899: i64 = 0;
        L_6898 = Arr::<R<S16>>::of(vec![]);
        i_6899 = 0;
        'l1: while (i_6899 < 74) {
            let _ = L_6898.clone().push({ let t0: f64 = self.f_hsh_902_0(((i_6899 as f64) * 2.6)); let t1: f64 = (41.0 + (self.f_hsh_902_0(((i_6899 as f64) * 5.1)) * 66.0)); let t2: f64 = self.f_hsh_902_0(((i_6899 as f64) * 1.3)); let t3: f64 = 0.0; let t4: f64 = self.f_hsh_902_0(((i_6899 as f64) * 9.7)); R::new(S16 { p_: Cell::new(t0), x_: Cell::new(t1), z_: Cell::new(t2), on_: Cell::new(t3), h_: Cell::new(t4) }) });
            i_6899 = i_6899 + 1;
        }
        return L_6898.clone();
    }

    fn f_newHail_973(&self) -> Arr<R<S17>> {
        let mut L_6915: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut i_6916: i64 = 0;
        L_6915 = Arr::<R<S17>>::of(vec![]);
        i_6916 = 0;
        'l1: while (i_6916 < 26) {
            let _ = L_6915.clone().push({ let t0: f64 = self.f_hsh_902_0(((i_6916 as f64) * 3.7)); let t1: f64 = (42.0 + (self.f_hsh_902_0(((i_6916 as f64) * 6.1)) * 64.0)); let t2: f64 = self.f_hsh_902_0(((i_6916 as f64) * 2.9)); let t3: f64 = 0.0; R::new(S17 { p_: Cell::new(t0), x_: Cell::new(t1), z_: Cell::new(t2), on_: Cell::new(t3) }) });
            i_6916 = i_6916 + 1;
        }
        return L_6915.clone();
    }

    fn f_newState_986(&self) -> R<S6> {
        let mut c_7033: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut i_7034: i64 = 0;
        c_7033 = Arr::<R<S14>>::of(vec![]);
        i_7034 = 0;;
        'l1: while (i_7034 < self.g_CLD_6339.len()) {
            let _ = c_7033.push(R::new(S14 { on_: Cell::new(0.0), x_: Cell::new(1e-9), v_: Cell::new((self.g_CLD_6339.at(i_7034)._4_.get() + 1e-9)), w_: Cell::new(1e-9) }));
            i_7034 = i_7034 + 1;
        }
        return { let t0: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t1: Sym = Sym(0); let t2: f64 = 60.0; let t3: f64 = 0.0; let t4: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u(); let t5: f64 = 1e-9; let t6: f64 = 1e-9; let t7: f64 = 1e-9; let t8: f64 = (60.0 + 1e-9); let t9: f64 = 1e-9; let t10: f64 = 1e-9; let t11: f64 = 0.9; let t12: Arr<R<S14>> = c_7033.clone(); let t13: Arr<R<S16>> = self.f_newDrops_971(); let t14: Arr<R<S17>> = self.f_newHail_973(); let t15: Ta<f64> = Ta::<f64>::new(128.0); let t16: R<S18> = R::new(S18 { p_: Cell::new((5.0 + 1e-9)), n_: Cell::new(38.0), d_: Cell::new(1.0), big_: Cell::new(0.0) }); let t17: R<S19> = R::new(S19 { p_: Cell::new((19.0 + 1e-9)), k_: Cell::new(Sym(1)), d_: Cell::new(-1.0) }); let t18: R<S20> = R::new(S20 { p_: Cell::new((9.0 + 1e-9)), on_: Cell::new(1.0) }); let t19: f64 = 1e-9; let t20: f64 = 1e-9; let t21: f64 = 1e-9; let t22: f64 = 1e-9; let t23: f64 = 1e-9; let t24: f64 = 1e-9; R::new(S6 { q_: JC::new(t0), pg_: Cell::new(t1), age_: Cell::new(t2), bow_: Cell::new(t3), L_: JC::new(t4), p1_: Cell::new(t5), p2_: Cell::new(t6), p3_: Cell::new(t7), dr_: Cell::new(t8), sd_: Cell::new(t9), kp_: Cell::new(t10), sp_: Cell::new(t11), cl_: JC::new(t12), dp_: JC::new(t13), hl_: JC::new(t14), film_: JC::new(t15), wh_: JC::new(t16), gu_: JC::new(t17), sh_: JC::new(t18), lk_: Cell::new(t19), pn_: Cell::new(t20), la_: Cell::new(t21), slp_: Cell::new(t22), sk_: Cell::new(t23), sa_: Cell::new(t24), sfr_: JC::new(<R<S21>>::u()), stw_: Cell::new(f64::NAN), dfa_: Cell::new(f64::NAN) }) };
    }

    fn f_es_985_0(&self, id_7028: Sym, v_7029: f64, r_7030: f64) -> f64 {
        let mut z_7031: Arr<f64> = <Arr<f64>>::u();
        let mut f_7032: f64 = f64::NAN;
        z_7031 = self.g_ST_6297.r().q_.r().get((id_7028.0 as f64));
        if !z_7031.clone().some() {
            z_7031 = { let t0 = (self.g_ST_6297.r().q_.get()); let t1 = id_7028; let t2 = Arr::<f64>::of(vec![(v_7029 + 1e-9), (v_7029 + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7032 = (1.0 - m::exp(((-self.g_DT_6295.get()) * { let t3 = r_7030; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7031.get(0); let t5 = (t4 + ((v_7029 - z_7031.get(0)) * f_7032)); z_7031.set(0, t5);  };
        {  let t6 = z_7031.get(1); let t7 = (t6 + ((z_7031.get(0) - z_7031.get(1)) * f_7032)); z_7031.set(1, t7);  };
        return z_7031.get(1);
    }

    fn f_zoo_934(&self) -> R<S26> {
        return self.g_ZOO_6315.clone();
    }

    fn f_pc_993(&self, j_7096: i64, Lg_7089: &Arr<Ta<f64>>) -> Arr<f64> {
        return Arr::<f64>::of(vec![Lg_7089.at(1).get((j_7096 * 3)), Lg_7089.at(1).get(((j_7096 * 3) + 1)), Lg_7089.at(1).get(((j_7096 * 3) + 2))]);
    }

    fn f_es_985_1(&self, id_7028: Sym, v_7029: i64, r_7030: f64) -> f64 {
        let mut z_7031: Arr<f64> = <Arr<f64>>::u();
        let mut f_7032: f64 = f64::NAN;
        z_7031 = self.g_ST_6297.r().q_.r().get((id_7028.0 as f64));
        if !z_7031.clone().some() {
            z_7031 = { let t0 = (self.g_ST_6297.r().q_.get()); let t1 = id_7028; let t2 = Arr::<f64>::of(vec![((v_7029 as f64) + 1e-9), ((v_7029 as f64) + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7032 = (1.0 - m::exp(((-self.g_DT_6295.get()) * { let t3 = r_7030; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7031.get(0); let t5 = (t4 + (((v_7029 as f64) - z_7031.get(0)) * f_7032)); z_7031.set(0, t5);  };
        {  let t6 = z_7031.get(1); let t7 = (t6 + ((z_7031.get(0) - z_7031.get(1)) * f_7032)); z_7031.set(1, t7);  };
        return z_7031.get(1);
    }

    fn f_hsh_902_1(&self, n_6386: i64) -> f64 {
        let mut s_6387: f64 = f64::NAN;
        s_6387 = (m::sin((((n_6386 as f64) * 127.1) + 3.7)) * 43758.5453);
        return (s_6387 - (i64f(m::floor(s_6387)) as f64));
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

    fn f_make_595(&self, c_3777: &R<S30>) -> R<S21> {
        let mut f_3778: R<S21> = <R<S21>>::u();
        f_3778 = R::new(S21 { t_: Cell::new((-(1e-9))), on_: Cell::new(0.0), flash_: Cell::new(1e-9), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), kind_: Cell::new(-1.0), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), nb_: Cell::new(0.0), tb_: Cell::new(2.6), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), m_: JC::new(<R<S31>>::u()), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), row_: Cell::new(0.0), fresh_: Cell::new(1.0), sl_: Cell::new(1e-9), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), X_: Cell::new(1e-9), bs_: Cell::new(0.0), last_: Cell::new(0.5), px_: Cell::new(64.01), py_: Cell::new(12.01), fx_: Cell::new(64.01), pn_: Cell::new(0.0), bx_: Cell::new(64.0), fy_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), by_: Cell::new(30.0), pt_: Cell::new(0.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), c_: JC::new(Ta::<f64>::new(33.0)), q_: Cell::new([0.0, 0.0, 0.0]) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(150)) { 1.0 } else { (if (c_3777.size_.get() == Sym(151)) { 0.66 } else { (if (c_3777.size_.get() == Sym(149)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8362: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8362 = (K_3783 - 1);;
        'l2: while (i_2_8362 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8362) * ((i_2_8362 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8362);;
            o_3795.set(i_2_8362, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8362 = i_2_8362 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(152) } };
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
        let mut j_2_8346: i64 = 0;
        let mut f_2_8347: f64 = f64::NAN;
        let mut g_2_8348: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8347 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8348 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8346 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8347)) + (l_g_NZ_3703.get((a_3745 + j_2_8346)) * f_2_8347)) * (1.0 - g_2_8348)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8347)) + (l_g_NZ_3703.get((b_3746 + j_2_8346)) * f_2_8347)) * g_2_8348));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S21>) {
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
        let mut m_3824: R<S31> = <R<S31>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8365: i64 = 0;
        let mut y_3_8366: i64 = 0;
        let mut y_4_8367: i64 = 0;
        let mut y_5_8368: i64 = 0;
        let mut y_6_8369: i64 = 0;
        let mut x_3_8371: i64 = 0;
        let mut x_4_8372: i64 = 0;
        let mut x_5_8373: i64 = 0;
        let mut d_3_8375: f64 = f64::NAN;
        let mut c_3_8377: i64 = 0;
        let mut c_4_8378: i64 = 0;
        let mut c_5_8379: i64 = 0;
        let mut b_3_8381: f64 = f64::NAN;
        let mut a_3_8383: f64 = f64::NAN;
        let mut a_4_8384: f64 = f64::NAN;
        let mut i_3_8386: i64 = 0;
        let mut i_4_8387: i64 = 0;
        let mut i_5_8388: i64 = 0;
        let mut p_3_8390: i64 = 0;
        let mut p_4_8391: f64 = f64::NAN;
        let mut j_3_8393: i64 = 0;
        let mut j_4_8394: i64 = 0;
        let mut q_3_8396: i64 = 0;
        let mut q_4_8397: f64 = f64::NAN;
        let mut g_3_8399: i64 = 0;
        let mut g_4_8400: f64 = f64::NAN;
        let mut g_5_8401: f64 = f64::NAN;
        let mut g_6_8402: f64 = f64::NAN;
        let mut g_7_8403: f64 = f64::NAN;
        let mut g_8_8404: f64 = f64::NAN;
        let mut e_3_8406: f64 = f64::NAN;
        let mut e_4_8407: R<S32> = <R<S32>>::u();
        let mut hi_3_8410: f64 = f64::NAN;
        let mut lo_3_8412: f64 = f64::NAN;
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
                g_3_8399 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8399, (a_3813 / d_3816));;
                    H_3822.set(g_3_8399, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8399, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8406 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8406 > 1.01) {
            i_3_8386 = 0;;
            'l5: while (i_3_8386 < A_3821.len()) {
                { let t0 = i_3_8386; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8386) - 0.45) * e_3_8406)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8386; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8386) - 0.4) * e_3_8406)), 0, 1); U_3823.set(t2, t3); };
                i_3_8386 = i_3_8386 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S31 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S32>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8371 = 0;;
        'l6: while (x_3_8371 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8371; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8371; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8365 = 0;;
            'l7: while (y_2_8365 < h_3806) {
                if (A_3821.get(((((y_2_8365 + 1) * s_3807) + x_3_8371) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8371) < 0) {
                        m_3824.ty_.r().seti(x_3_8371, y_2_8365);;
                    }
                    m_3824.by_.r().seti(x_3_8371, y_2_8365);;
                }
                y_2_8365 = y_2_8365 + 1;
            }
            x_3_8371 = x_3_8371 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S32>>::of(vec![]));;
        i_4_8387 = 0;;
        'l8: while (i_4_8387 < 2) {
            c_3_8377 = 0;; y_3_8366 = 1;;
            'l9: while (y_3_8366 <= h_3806) {
                if (A_3821.get(((y_3_8366 * s_3807) + (if (i_4_8387 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8377 = c_3_8377 + 1;
                }
                y_3_8366 = y_3_8366 + 1;
            }
            q_3_8396 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8387; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8377 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8377 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8407 = R::new(S32 { p_: JC::new(Ta::<i32>::new(((q_3_8396 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8396 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8396 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8396 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8407.clone());
            d_3_8375 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8387 * 40) as f64));;
            x_4_8372 = 0;;
            'l10: while (x_4_8372 < q_3_8396) {
                u_3802 = (((x_4_8372 as f64) + 0.5) / (q_3_8396 as f64));;
                j_3_8393 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8372 as f64) * 1.35)))));;
                if (i_4_8387 != 0) {
                    j_3_8393 = ((w_3805 - 1) - j_3_8393);;
                }
                g_4_8400 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8383 = self.f_cl_590_1((m::pow(g_4_8400, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8372 as f64) * 0.17) / sx_3803) + d_3_8375), 3.0) * 2.0) + self.f_nz_591(((((x_4_8372 as f64) * 0.45) / sx_3803) + d_3_8375), 9.0))))), 0.05, 1);;
                a_4_8384 = (1.0 - ((1.0 - a_3_8383) * m::min(1.0, ((x_4_8372 as f64) / 3.0))));;
                b_3_8381 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8372 as f64) * 0.09) / sx_3803) + d_3_8375), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8367 = (h_3806 - 1);;
                'l11: while (y_4_8367 >= 0) {
                    if (A_3821.get(((((y_4_8367 + 1) * s_3807) + j_3_8393) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8367 as f64);;
                        }
                        lo_3826 = (y_4_8367 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8367 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8367 = y_4_8367 - 1;
                }
                if ((x_4_8372 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8372 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8407.m_.r().set(x_4_8372, (0.85 * m::min(1.0, (((x_4_8372 + 1) as f64) / 4.0))));;
                y_5_8368 = 0;;
                'l12: while (y_5_8368 < h_3806) {
                    'c12: {
                        g_5_8401 = (b_3_8381 + ((((y_5_8368 as f64) + 0.5) - b_3_8381) / (if ((y_5_8368 as f64) < b_3_8381) { a_4_8384 } else { (0.2 + (0.8 * a_4_8384)) })));;
                        p_3_8390 = i64f(m::floor(g_5_8401));;
                        if (((p_3_8390 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8390 > (-5))) {
                            p_3_8390 = 0;;
                        }
                        c_4_8378 = ((y_5_8368 * q_3_8396) + x_4_8372);;
                        if ((p_3_8390 < 0) || (p_3_8390 >= h_3806)) {
                            e_4_8407.k_.r().seti(c_4_8378, 0);;
                            break 'c12;
                        }
                        e_4_8407.p_.r().seti(c_4_8378, ((p_3_8390 * w_3805) + j_3_8393));;
                        g_6_8402 = ((0.5 + (self.f_nz_591((((((x_4_8372 as f64) * 0.1) / sx_3803) + ((y_5_8368 as f64) * 0.05)) + d_3_8375), ((((y_5_8368 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8372 as f64) * 0.31) / sx_3803) + d_3_8375), ((((y_5_8368 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8407.k_.get(); let t15 = c_4_8378; let t16 = self.f_cl_590_0((((g_6_8402 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8390 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8407.k_.get(); let t18 = c_4_8378; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8372 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8403 = self.f_cl_590_0((((p_3_8390 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8407.v_.get(); let t22 = c_4_8378; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8403)) + (0.4 * self.f_nz_591(((((x_4_8372 as f64) * 0.13) / sx_3803) + d_3_8375), ((((y_5_8368 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8387 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8368 = y_5_8368 + 1;
                }
                x_4_8372 = x_4_8372 + 1;
            }
            i_4_8387 = i_4_8387 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8388 = 0;;
        'l13: while (i_5_8388 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8388)) {
                y_6_8369 = 0;;
                'l14: while (y_6_8369 < h_3806) {
                    'c14: {
                        x_5_8373 = 0;;
                        'l15: while ((x_5_8373 < w_3805) && (A_3821.get((((y_6_8369 + 1) * s_3807) + (if (i_5_8388 != 0) { (w_3805 - x_5_8373) } else { (x_5_8373 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8369 * w_3805) + (if (i_5_8388 != 0) { ((w_3805 - 1) - x_5_8373) } else { x_5_8373 })), 1);;
                            x_5_8373 = x_5_8373 + 1;
                        }
                        if (x_5_8373 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8394 = 0;;
                        'l16: while ((j_4_8394 < 26) && ((x_5_8373 + j_4_8394) < w_3805)) {
                            c_5_8379 = (if (i_5_8388 != 0) { (((w_3805 - 1) - x_5_8373) - j_4_8394) } else { (x_5_8373 + j_4_8394) });;
                            g_8_8404 = ((0.45 + (self.f_nz_591(((((c_5_8379 as f64) * 0.09) / sx_3803) + ((i_5_8388 * 40) as f64)), ((((y_6_8369 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8379 as f64) * 0.3) / sx_3803), ((((y_6_8369 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8369 * w_3805) + c_5_8379); let t26 = m::max(m_3824.F_.r().get(((y_6_8369 * w_3805) + c_5_8379)), (1.0 - self.f_cl_590_0((((j_4_8394 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8404, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8369 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8379 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8369 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8394 = j_4_8394 + 1;
                        }
                    }
                    y_6_8369 = y_6_8369 + 1;
                }
            }
            i_5_8388 = i_5_8388 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8391 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8397 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8391) + (((v3_3801 - 0.5) * q_4_8397) * 0.4)));;
        lo_3_8412 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8410 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8412 = { let a_ = f_3796.rest_.get(); hi_3_8410 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8412, hi_3_8410))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S21>, w_3831: f64, t_3832: f64) -> R<S21> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S31> = <R<S31>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8413: f64 = f64::NAN;
        let mut p_2_8414: i64 = 0;
        let mut p_3_8415: f64 = f64::NAN;
        let mut p_4_8416: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8417: i64 = 0;
        let mut a_3_8418: f64 = f64::NAN;
        let mut u_2_8419: f64 = f64::NAN;
        let mut u_3_8420: f64 = f64::NAN;
        let mut u_4_8421: f64 = f64::NAN;
        let mut i_3_8423: i64 = 0;
        let mut k_3_8425: f64 = f64::NAN;
        let mut k_4_8426: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8413 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8413 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8413) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8413);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8413);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8413 < 0.004)) {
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
        if ((w_2_8413 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8413 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8417 = 0;;
            'l1: while (a_2_8417 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8417 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8414 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8414 > 0) && ((p_2_8414 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8414) - m_3838.ty_.r().geti(p_2_8414)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8417 = a_2_8417 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8415 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8415) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8415) as f64)) + (((m_3838.by_.r().getif(p_3_8415) - m_3838.ty_.r().getif(p_3_8415)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8418 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8416 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8416 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8423 = 0;;
            'l2: while (i_3_8423 < p_4_8416.len()) {
                'c2: {
                    u_2_8419 = (f_3830.ub_.get() - p_4_8416.at(i_3_8423)[0]);;
                    if (u_2_8419 < 0.0) {
                        break 'c2;
                    }
                    u_3_8420 = ((if (u_2_8419 < 0.07) { (u_2_8419 / 0.07) } else { m::exp(((-(u_2_8419 - 0.07)) * 4.2)) }) * p_4_8416.at(i_3_8423)[1]);;
                    if (u_3_8420 >= a_3_8418) {
                        a_3_8418 = u_3_8420;;
                        {  let t16 = ((if (((i_3_8423 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8423) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8423 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8423 = i_3_8423 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8421 = ((f_3830.ub_.get() - p_4_8416.at(1)[0]) - 0.03);;
                k_3_8425 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8421 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8421 < k_3_8425) { 1.0 } else { m::exp(((-(u_4_8421 - k_3_8425)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8426 = (self.f_cl_590_0(((w_2_8413 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8418 < 0.02) { 1e-9 } else { (a_3_8418 * k_4_8426) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8426)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__953(&self, st_6771: &R<S6>, on_6772: bool, dt_6773: f64, t_6774: f64) -> R<S21> {
        let mut f_6775: R<S21> = <R<S21>>::u();
        f_6775 = { let t0 = st_6771.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S30 { id_: Cell::new(Sym(148)), x0_: Cell::new(39.0), x1_: Cell::new(109.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(24.0), top_: Cell::new(2.0), base_: Cell::new(12.0), ground_: Cell::new(20.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([50.0, 100.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(149)) })); st_6771.sfr_.set(t1.clone()); t1 } } };
        {  let t2 = (if (st_6771.stw_.get().is_nan()) { ((if on_6772 { 1 } else { 0 }) as f64) } else { self.f_clamp_2_0((st_6771.stw_.get() + (if on_6772 { (dt_6773 / 4.0) } else { ((-dt_6773) / 6.0) })), 0, 1) }); st_6771.stw_.set(t2); };
        let _ = self.f_step_599(&f_6775, ((st_6771.stw_.get() * st_6771.stw_.get()) * (3.0 - (2.0 * st_6771.stw_.get()))), t_6774);
        {  let t3 = (if (st_6771.dfa_.get().is_nan()) { ((if tr(f_6775.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((st_6771.dfa_.get() + ((if tr(f_6775.on_.get()) { (-dt_6773) } else { dt_6773 }) / 1.5)), 0, 1) }); st_6771.dfa_.set(t3); };
        return f_6775.clone();
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7199: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7200: Arr<f64> = <Arr<f64>>::u();
        a_2_7199 = self.f_C_1(&a_324);;
        b_2_7200 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7199.get(0) + ((b_2_7200.get(0) - a_2_7199.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7199.get(1) + ((b_2_7200.get(1) - a_2_7199.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7199.get(2) + ((b_2_7200.get(2) - a_2_7199.get(2)) * t_326)))) as f64)]);
    }

    fn f_tones_987(&self, G_7035: &R<S10>) {
        let l_g_HZ_6307 = self.g_HZ_6307.sl();
        let mut A_7036: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut B_7037: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut lt_7038: Arr<f64> = <Arr<f64>>::u();
        let mut wm_7039: Arr<f64> = <Arr<f64>>::u();
        let mut li_7040: f64 = f64::NAN;
        let mut m_7042: i64 = 0;
        let mut s1_7043: Arr<f64> = <Arr<f64>>::u();
        A_7036 = <NMap<Arr<f64>>>::of();
        B_7037 = <NMap<Arr<f64>>>::of();
        lt_7038 = G_7035.lt_.get();
        wm_7039 = self.f_mix_4(&G_7035.w0_.get(), &G_7035.w1_.get(), 0.45);
        li_7040 = (G_7035.be_.get() * 0.3);
        {  let t0 = { let A_7036 = A_7036.clone(); let lt_7038 = lt_7038.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>| -> Arr<f64> { { let mut h_7044: Arr<f64> = a0_.clone();         let mut v_7045: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9890: Arr<f64> = <Arr<f64>>::u();
        v_7045 = A_7036.get(ckey(&h_7044.clone().slice(f64::NAN, f64::NAN).arr3()));
        if v_7045.clone().some() {
            return v_7045.clone();
        }
        v_2_9890 = w_.f_C_1(&h_7044);;
        return { let t1 = h_7044.clone(); let t2 = Arr::<f64>::of(vec![((i32f(m::min(255.0, ((v_2_9890.get(0) * lt_7038.get(0)) / 200.0))) | i32i(0)) as f64), ((i32f(m::min(255.0, ((v_2_9890.get(1) * lt_7038.get(1)) / 200.0))) | i32i(0)) as f64), ((i32f(m::min(255.0, ((v_2_9890.get(2) * lt_7038.get(2)) / 200.0))) | i32i(0)) as f64)]); A_7036.set(ckey(&t1.slice(f64::NAN, f64::NAN).arr3()), t2.clone()); t2 };
 } }); FnV::of(r_) }; G_7035.T_.set(t0); };
        {  let t3 = { let B_7037 = B_7037.clone(); let G_7035 = G_7035.clone(); let lt_7038 = lt_7038.clone(); let li_7040 = li_7040.clone(); let wm_7039 = wm_7039.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>, a1_: f64| -> Arr<f64> { { let mut h_7046: Arr<f64> = a0_.clone(); let mut d_7047: f64 = a1_;         let mut ch_7048: Arr<f64> = <Arr<f64>>::u();
        let mut z_7049: Sym = Sym(0);
        let mut v_7050: Arr<f64> = <Arr<f64>>::u();
        let mut i_7051: i64 = 0;
        let mut r_7052: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9891: f64 = f64::NAN;
        let mut v_2_9892: Arr<f64> = <Arr<f64>>::u();
        ch_7048 = w_.f_C_1(&h_7046);
        z_7049 = w_.st.cat(w_.st.cat(w_.st.cat(w_.st.cat(w_.st.cat(w_.st.cat(w_.st.num(ch_7048.get(0)), Sym(46)), w_.st.num(ch_7048.get(1))), Sym(46)), w_.st.num(ch_7048.get(2))), Sym(46)), w_.st.num(d_7047));
        v_7050 = B_7037.get((z_7049.0 as f64));
        if v_7050.clone().some() {
            return v_7050.clone();
        }
        v_2_9892 = ch_7048.clone();;
        d_2_9891 = m::min(0.92, (d_7047 + (G_7035.hz_.get() * (0.5 + d_7047))));;
        r_7052 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
        i_7051 = 0;;
        'l1: while (i_7051 < 3) {
            r_7052.set(i_7051, ((i32f(m::min(255.0, ((((v_2_9892.get(i_7051) * (((lt_7038.get(i_7051) / 200.0) * (0.72 + ((0.28 * v_2_9892.get(i_7051)) / 255.0))) + li_7040)) * (1.0 - d_2_9891)) + (wm_7039.get(i_7051) * d_2_9891)) + ((G_7035.fl_.get() * 30.0) * (1.0 - d_2_9891))))) | i32i(0)) as f64));;
            i_7051 = i_7051 + 1;
        }
        return { let t4 = z_7049; let t5 = r_7052.clone(); B_7037.set((t4.0 as f64), t5.clone()); t5 };
 } }); FnV::of(r_) }; G_7035.U_.set(t3); };
        G_7035.mc_.set(Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u()]));;
        m_7042 = 1;;
        'l2: while (m_7042 < 12) {
            let _ = G_7035.mc_.get().push((G_7035.U_.get().f())(self, &(self.g_MATS_6303.at(m_7042)._0_.get()), 0.0));
            l_g_HZ_6307.set(m_7042, m::min(0.95, (self.g_MATS_6303.at(m_7042)._1_.get() + ((G_7035.hz_.get() * 0.9) * (0.35 + self.g_MATS_6303.at(m_7042)._1_.get())))));;
            m_7042 = m_7042 + 1;
        }
        s1_7043 = G_7035.s1_.get();
        {  let t6 = self.f_mix_4(&s1_7043, &Arr::of(vec![255.0, 255.0, 255.0]), (0.55 + (0.3 * G_7035.dy_.get()))); G_7035.foam_.set(t6); };
        {  let t7 = self.f_mix_4(&G_7035.w0_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.6 + (0.2 * G_7035.dy_.get()))); G_7035.bub_.set(t7); };
        {  let t8 = self.f_mix_4(&s1_7043, &Arr::of(vec![255.0, 255.0, 255.0]), 0.5); G_7035.skin_.set(t8); };
        {  let t9 = self.f_mix_4(&G_7035.w0_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.62); G_7035.wc_.set(t9); };
        {  let t10 = self.f_mix_4(&s1_7043, &Arr::of(vec![255.0, 255.0, 255.0]), 0.6); G_7035.drop_.set(t10); };
        {  let t11 = self.f_mix_4(&s1_7043, &Arr::of(vec![255.0, 255.0, 255.0]), (0.85 - (0.25 * G_7035.ni_.get()))); G_7035.flk_.set(t11); };
        {  let t12 = self.f_mix_4(&s1_7043, &Arr::of(vec![255.0, 255.0, 255.0]), 0.25); G_7035.skA_.set(t12); };
        {  let t13 = self.f_mix_4(&G_7035.s0_.get(), &Arr::of(vec![44.0, 52.0, 88.0]), 0.18); G_7035.skB_.set(t13); };
        {  let t14 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &self.f_mix_4(&s1_7043, &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), G_7035.du_.get()), &self.f_mix_4(&s1_7043, &Arr::of(vec![224.0, 232.0, 255.0]), 0.3), G_7035.ni_.get()); G_7035.cw_.set(t14); };
        {  let t15 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![204.0, 224.0, 248.0]), &self.f_mix_4(&G_7035.s0_.get(), &s1_7043, 0.6), G_7035.du_.get()), &self.f_mix_4(&G_7035.s0_.get(), &s1_7043, 0.6), G_7035.ni_.get()); G_7035.cs_.set(t15); };
        {  let t16 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![160.0, 184.0, 220.0]), &self.f_mix_4(&G_7035.s0_.get(), &s1_7043, 0.25), G_7035.du_.get()), &self.f_mix_4(&G_7035.s0_.get(), &s1_7043, 0.2), G_7035.ni_.get()); G_7035.cd_.set(t16); };
    }

    fn f_light_992(&self, page_7078: Sym, tn_7079: i64, dt_7080: f64, t_7081: f64) -> R<S10> {
        let mut st_7082: R<S6> = <R<S6>>::u();
        let mut pg_7083: Sym = Sym(0);
        let mut i_7084: f64 = f64::NAN;
        let mut gr_7085: Arr<f64> = <Arr<f64>>::u();
        let mut g_7086: Ta<f64> = <Ta<f64>>::u();
        let mut tp_7087: Arr<f64> = <Arr<f64>>::u();
        let mut f5_7088: f64 = f64::NAN;
        let mut Lg_7089: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u();
        let mut q_7090: f64 = f64::NAN;
        let mut G_7092: R<S10> = <R<S10>>::u();
        let mut fn_7093: i64 = 0;
        let mut fv_7094: f64 = f64::NAN;
        let mut sf_7095: R<S21> = <R<S21>>::u();
        let mut i_3_9896: i64 = 0;
        let mut i_4_9897: i64 = 0;
        st_7082 = self.g_ST_6297.get();
        pg_7083 = self.st.cat(page_7078, self.st.num((tn_7079 as f64)));
        gr_7085 = self.g_GRW_6279.dg(page_7078);
        g_7086 = Ta::<f64>::new(21.0);
        tp_7087 = self.g_PAL_6275.dg(pg_7083);
        f5_7088 = (1.0 - m::exp(((-dt_7080) * 0.5)));
        if (st_7082.pg_.get() != page_7078) {
            if st_7082.pg_.get().some() {
                st_7082.bow_.set(((if ((re_test("[RDHE]", &self.st.str(st_7082.pg_.get())) && re_test("[CP]", &self.st.str(page_7078))) && (tn_7079 == 0)) { 1 } else { 0 }) as f64));;
                st_7082.age_.set(0.0);;
            }
            st_7082.pg_.set(page_7078);;
        }
        {  let t0 = st_7082.age_.get(); let t1 = (t0 + dt_7080); st_7082.age_.set(t1);  };
        if (tn_7079 != 0) {
            st_7082.bow_.set(0.0);;
        }
        if (self.g_FIRST_6296.get() && (page_7078 == Sym(72))) {
            st_7082.wh_.r().big_.set(1.0);;
            st_7082.wh_.r().p_.set(6.0);;
            st_7082.wh_.r().n_.set(30.0);;
        }
        if self.g_FIRST_6296.get() {
            i_7084 = self.f_hsh_902_0((self.st.code_at(pg_7083, 0.0) + ((tn_7079 as f64) * 3.3)));;
            st_7082.gu_.r().k_.set({ let t2 = self.g_GUEST_6323.dg(pg_7083); if t2.some() { t2 } else { Sym(1) } });;
            st_7082.gu_.r().p_.set((i_7084 * 12.0));;
            st_7082.gu_.r().d_.set(((if (i_7084 > 0.5) { 1 } else { (-1) }) as f64));;
            st_7082.sh_.r().on_.set(((if ((re_test("[OFN]", &self.st.str(page_7078)) || (pg_7083 == Sym(136))) || (pg_7083 == Sym(137))) { 1 } else { 0 }) as f64));;
            st_7082.sh_.r().p_.set((4.0 + (i_7084 * 14.0)));;
            if (page_7078 != Sym(72)) {
                { let t3 = st_7082.wh_.get(); let t4 = (2.0 + (self.f_hsh_902_0((i_7084 * 9.0)) * 9.0)); t3.p_.set(t4); };
                st_7082.wh_.r().d_.set(((if (i_7084 > 0.4) { 1 } else { (-1) }) as f64));;
            }
        }
        Lg_7089 = { let t5 = st_7082.L_.get(); if t5.some() { t5 } else { {  let t6 = Arr::<Ta<f64>>::of(vec![Ta::<f64>::from(&tp_7087), Ta::<f64>::from(&tp_7087)]); st_7082.L_.set(t6.clone()); t6 } } };;
        i_3_9896 = 0;;
        'l1: while (i_3_9896 < 24) {
            { let t7 = Lg_7089.get(0); let t8 = i_3_9896; let t9 = t7.get(t8); let t10 = (t9 + ((tp_7087.get(i_3_9896) - Lg_7089.at(0).get(i_3_9896)) * f5_7088)); t7.set(t8, t10);  };
            { let t11 = Lg_7089.get(1); let t12 = i_3_9896; let t13 = t11.get(t12); let t14 = (t13 + ((Lg_7089.at(0).get(i_3_9896) - Lg_7089.at(1).get(i_3_9896)) * f5_7088)); t11.set(t12, t14);  };
            i_3_9896 = i_3_9896 + 1;
        }
        i_4_9897 = 0;;
        'l2: while (i_4_9897 < 21) {
            { let t15 = i_4_9897; let t16 = self.f_es_985_0(self.g_GN_6277.get(i_4_9897), (if ((pg_7083 == Sym(138)) && (i_4_9897 == 5)) { 0.0 } else { (if (((page_7078 == Sym(80)) && (tn_7079 != 0)) && (i_4_9897 == 9)) { 0.5 } else { gr_7085.get(i_4_9897) }) }), (if (i_4_9897 < 2) { 0.42 } else { (if (i_4_9897 == 15) { 0.25 } else { (if (i_4_9897 < 5) { 0.5 } else { 0.44 }) }) })); g_7086.set(t15, t16); };
            i_4_9897 = i_4_9897 + 1;
        }
        G_7092 = { let t17: Sym = page_7078; let t18: Sym = pg_7083; let t19: f64 = (tn_7079 as f64); let t20: Ta<f64> = g_7086.clone(); let t21: R<S26> = self.f_zoo_934(); let t22: f64 = self.st.code_at(page_7078, 0.0); let t23: Arr<f64> = self.f_pc_993(0, &Lg_7089); let t24: Arr<f64> = self.f_pc_993(1, &Lg_7089); let t25: Arr<f64> = self.f_pc_993(2, &Lg_7089); let t26: Arr<f64> = self.f_pc_993(3, &Lg_7089); let t27: Arr<f64> = self.f_pc_993(4, &Lg_7089); let t28: Arr<f64> = self.f_pc_993(5, &Lg_7089); let t29: Arr<f64> = self.f_pc_993(6, &Lg_7089); let t30: Arr<f64> = self.f_pc_993(7, &Lg_7089); let t31: f64 = 1e-9; let t32: f64 = 0.0; let t33: f64 = 1e-9; let t34: f64 = 0.0; let t35: FnV<dyn Fn(&W, &Arr<f64>, f64) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>, f64) -> Arr<f64> + '_>>::u(); let t36: FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>) -> Arr<f64> + '_>>::u(); let t37: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u(); let t38: FnV<dyn Fn(&W, &Arr<f64>, f64) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>, f64) -> Arr<f64> + '_>>::u(); let t39: f64 = 0.0; let t40: f64 = 0.0; let t41: f64 = 0.0; let t42: f64 = 0.0; let t43: f64 = 0.0; let t44: f64 = 0.0; let t45: f64 = 0.0; let t46: f64 = 0.0; let t47: f64 = 0.0; let t48: f64 = 0.0; let t49: f64 = 0.0; let t50: f64 = 0.0; R::new(S10 { page_: Cell::new(t17), pg_: Cell::new(t18), tn_: Cell::new(t19), g_: JC::new(t20), Z_: JC::new(t21), pn_: Cell::new(t22), s0_: JC::new(t23), s1_: JC::new(t24), fa_: JC::new(t25), w0_: JC::new(t26), w1_: JC::new(t27), shc_: JC::new(t28), lt_: JC::new(t29), lr_: JC::new(t30), fl_: Cell::new(t31), fn__: Cell::new(t32), fx_: Cell::new(t33), hz_: Cell::new(t34), U_: JC::new(t35), T_: JC::new(t36), mc_: JC::new(t37), R1_: JC::new(t38), lean_: Cell::new(t39), cal_: Cell::new(t40), pool_: Cell::new(t41), pw_: Cell::new(t42), gl_: Cell::new(t43), bow_: Cell::new(t44), au_: Cell::new(t45), be_: Cell::new(t46), warm_: Cell::new(t47), du_: Cell::new(t48), ni_: Cell::new(t49), dy_: Cell::new(t50), foam_: JC::new(<Arr<f64>>::u()), bub_: JC::new(<Arr<f64>>::u()), skin_: JC::new(<Arr<f64>>::u()), wc_: JC::new(<Arr<f64>>::u()), drop_: JC::new(<Arr<f64>>::u()), flk_: JC::new(<Arr<f64>>::u()), skA_: JC::new(<Arr<f64>>::u()), skB_: JC::new(<Arr<f64>>::u()), cw_: JC::new(<Arr<f64>>::u()), cs_: JC::new(<Arr<f64>>::u()), cd_: JC::new(<Arr<f64>>::u()) }) };
        {  let t51 = self.f_es_985_1(Sym(139), (if (tn_7079 == 1) { 1 } else { 0 }), f64::NAN); G_7092.du_.set(t51); };
        {  let t52 = self.f_es_985_1(Sym(140), (if (tn_7079 == 2) { 1 } else { 0 }), f64::NAN); G_7092.ni_.set(t52); };
        {  let t53 = self.f_clamp_2_0(((1.0 - G_7092.du_.get()) - G_7092.ni_.get()), 0, 1); G_7092.dy_.set(t53); };
        {  let t54 = (self.f_es_985_0(Sym(141), (if (tn_7079 == 2) { (if (page_7078 == Sym(73)) { 0.45 } else { 0.66 }) } else { self.g_WARM_6281.dg(pg_7083) }), 0.7) * (1.0 + (0.02 * m::sin((t_7081 * 1.9))))); G_7092.warm_.set(t54); };
        {  let t55 = self.f_es_985_0(Sym(142), { let t56 = self.g_BEAM_6282.dg(pg_7083); if tr(t56) { t56 } else { 0.0 } }, 0.8); G_7092.be_.set(t55); };
        {  let t57 = self.f_es_985_1(Sym(143), (if (pg_7083 == Sym(138)) { 1 } else { 0 }), 0.5); G_7092.au_.set(t57); };
        {  let t58 = self.f_es_985_0(Sym(144), (if (tn_7079 == 2) { { let t59 = ({ let t60: f64 = 1.0; let t61: f64 = 1.0; let t62: f64 = 0.7; let t63: f64 = 0.6; let t64: f64 = 0.6; R::new(S29 { d: [Cell::new(t60), Cell::new(t61), Cell::new(t62), Cell::new(t63), Cell::new(t64)], x: Default::default() }) }).dg(page_7078); if tr(t59) { t59 } else { 0.85 } } } else { 0.0 }), 0.6); G_7092.gl_.set(t58); };
        {  let t65 = self.f_es_985_1(Sym(145), (if ((tr(st_7082.bow_.get()) && (st_7082.age_.get() > 5.0)) && (st_7082.age_.get() < 80.0)) { 1 } else { 0 }), 0.6); G_7092.bow_.set(t65); };
        {  let t66 = self.f_es_985_1(Sym(146), (if (page_7078 == Sym(82)) { 1 } else { 0 }), f64::NAN); G_7092.pw_.set(t66); };
        G_7092.hz_.set((((g_7086.get(12) * 0.42) + (g_7086.get(14) * 0.1)) + ((if (page_7078 == Sym(70)) { 0 } else { 0 }) as f64)));;
        {  let t67 = st_7082.sd_.get(); let t68 = (t67 + (dt_7080 * 0.3)); st_7082.sd_.set(t68);  };
        G_7092.pool_.set((74.0 + (24.0 * m::sin((st_7082.sd_.get() + 0.5)))));;
        fn_7093 = i64f(m::floor((t_7081 / 7.2)));
        fv_7094 = (((t_7081 - ((fn_7093 as f64) * 7.2)) - 1.0) - (self.f_hsh_902_1(fn_7093) * 1.2));
        {  let t69 = (self.f_es_985_0(Sym(147), (if (page_7078 == Sym(73)) { 1.0 } else { (if (page_7078 == Sym(85)) { 0.45 } else { 0.0 }) }), f64::NAN) * (if (fv_7094 < 0.0) { 0.0 } else { (if (fv_7094 < 0.25) { (fv_7094 / 0.25) } else { m::exp(((-(fv_7094 - 0.25)) * 1.9)) }) })); G_7092.fl_.set(t69); };
        G_7092.fn__.set((fn_7093 as f64));;
        {  let t70 = (58.0 + (self.f_hsh_902_0(((fn_7093 as f64) * 3.1)) * 34.0)); G_7092.fx_.set(t70); };
        sf_7095 = self.f_storm__953(&st_7082, (page_7078 == Sym(73)), dt_7080, t_7081);
        if (tr(sf_7095.on_.get()) && (page_7078 != Sym(85))) {
            G_7092.fl_.set(sf_7095.flash_.get());;
            G_7092.fx_.set({ let t71 = sf_7095.fx_.get(); if tr(t71) { t71 } else { 74.0 } });;
        }
        q_7090 = g_7086.get(20);;
        {  let t72 = ((self.f_es_985_0(Sym(153), (if (page_7078 == Sym(85)) { 0.5 } else { (0.75 * q_7090) }), 0.6) * (0.75 + (0.35 * m::sin((st_7082.p3_.get() * 1.2))))) + (0.12 * m::sin((t_7081 * 0.3)))); G_7092.lean_.set(t72); };
        self.f_tones_987(&G_7092);
        G_7092.cal_.set(((g_7086.get(6) * 0.75) * (1.0 - (G_7092.ni_.get() * 0.5))));;
        return G_7092.clone();
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_q_905(&self, i_6398: i64, j_6399: i64, s_6392: i64) -> f64 {
        return self.f_hsh_902_0(((((i_6398 as f64) * 3.17) + ((j_6399 as f64) * 57.3)) + ((s_6392 as f64) * 11.9)));
    }

    fn f_lerp_3_0(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_vn_904(&self, x_6390: f64, y_6391: f64, s_6392: i64) -> f64 {
        let mut a_6393: i64 = 0;
        let mut b_6394: i64 = 0;
        let mut u_6395: f64 = f64::NAN;
        let mut v_6396: f64 = f64::NAN;
        let mut u_2_9541: f64 = f64::NAN;
        let mut v_2_9542: f64 = f64::NAN;
        a_6393 = i64f(m::floor(x_6390));
        b_6394 = i64f(m::floor(y_6391));
        u_6395 = (x_6390 - (a_6393 as f64));
        v_6396 = (y_6391 - (b_6394 as f64));
        u_2_9541 = ((u_6395 * u_6395) * (3.0 - (2.0 * u_6395)));;
        v_2_9542 = ((v_6396 * v_6396) * (3.0 - (2.0 * v_6396)));;
        return self.f_lerp_3_0(self.f_lerp_3_0(self.f_q_905(a_6393, b_6394, s_6392), self.f_q_905((a_6393 + 1), b_6394, s_6392), u_2_9541), self.f_lerp_3_0(self.f_q_905(a_6393, (b_6394 + 1), s_6392), self.f_q_905((a_6393 + 1), (b_6394 + 1), s_6392), u_2_9541), v_2_9542);
    }

    fn f_filmStep_977(&self, first_6955: bool) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut F_6956: Ta<f64> = <Ta<f64>>::u();
        let mut x_6957: i64 = 0;
        let mut v_6958: f64 = f64::NAN;
        F_6956 = self.g_ST_6297.r().film_.get();
        x_6957 = 40;;
        'l1: while (x_6957 < 109) {
            v_6958 = (3.4 + (7.0 * self.f_vn_904(((x_6957 as f64) / 2.1), 3.0, 6)));;
            if first_6955 {
                F_6956.set(x_6957, l_g_SF_6288.get(x_6957));;
            }
            F_6956.set(x_6957, m::min(l_g_SF_6288.get(x_6957), (F_6956.get(x_6957) + (v_6958 * self.g_DT_6295.get()))));;
            x_6957 = x_6957 + 1;
        }
    }

    fn f_sea_990(&self, G_7053: &R<S10>, first_7054: bool) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut st_7055: R<S6> = <R<S6>>::u();
        let mut g_7056: Ta<f64> = <Ta<f64>>::u();
        let mut w_7057: f64 = f64::NAN;
        let mut x_7058: i64 = 0;
        let mut S_7059: [f64; 2] = <[f64; 2]>::u();
        let mut sm_7060: f64 = f64::NAN;
        let mut q_7061: f64 = f64::NAN;
        let mut u_7062: f64 = f64::NAN;
        let mut a_7063: f64 = f64::NAN;
        let mut cx_7064: f64 = f64::NAN;
        let mut dt_7065: f64 = f64::NAN;
        let mut q_2_9893: f64 = f64::NAN;
        st_7055 = self.g_ST_6297.get();
        g_7056 = G_7053.g_.get();
        w_7057 = g_7056.get(20);
        S_7059 = self.g_SLP_6374.dg(G_7053.page_.get());
        sm_7060 = g_7056.get(14);
        dt_7065 = self.g_DT_6295.get();
        {  let t0 = st_7055.p1_.get(); let t1 = (t0 + (dt_7065 * (0.8 + (w_7057 * 0.9)))); st_7055.p1_.set(t1);  };
        {  let t2 = st_7055.p2_.get(); let t3 = (t2 + (dt_7065 * (1.3 + (w_7057 * 1.2)))); st_7055.p2_.set(t3);  };
        {  let t4 = st_7055.p3_.get(); let t5 = (t4 + (dt_7065 * (0.7 + (w_7057 * 0.2)))); st_7055.p3_.set(t5);  };
        {  let t6 = st_7055.dr_.get(); let t7 = (t6 + (dt_7065 * (1.0 + (w_7057 * 5.0)))); st_7055.dr_.set(t7);  };
        {  let t8 = st_7055.kp_.get(); let t9 = (t8 + (dt_7065 * (0.8 + (w_7057 * 1.1)))); st_7055.kp_.set(t9);  };
        self.g_RL_6289.set(((g_7056.get(4) * 0.045) * m::sin(st_7055.p3_.get())));;
        q_7061 = m::sin(((st_7055.p3_.get() * 0.93) + 1.0));;
        self.g_WL_6291.set((g_7056.get(0) + ((g_7056.get(2) * q_7061) * (if (q_7061 > 0.0) { 0.95 } else { 1.05 }))));;
        self.g_HY_6290.set(((self.g_WL_6291.get() - g_7056.get(1)) - ((sm_7060 * 1.5) * q_7061)));;
        if first_7054 {
            st_7055.slp_.set((S_7059[1] * 0.45));;
        }
        {  let t10 = st_7055.slp_.get(); let t11 = (t10 - dt_7065); st_7055.slp_.set(t11);  };
        if (st_7055.slp_.get() < 0.0) {
            {  let t12 = (S_7059[1] * (0.85 + (0.3 * self.f_hsh_902_1(i64f(m::floor(st_7055.dr_.get())))))); st_7055.slp_.set(t12); };
            st_7055.sk_.set(0.0);;
            st_7055.sa_.set(S_7059[0]);;
        }
        {  let t13 = st_7055.sk_.get(); let t14 = (t13 + dt_7065); st_7055.sk_.set(t14);  };
        cx_7064 = (24.0 + (st_7055.sk_.get() * (26.0 + (9.0 * w_7057))));;
        a_7063 = st_7055.sa_.get();;
        x_7058 = 0;;
        'l1: while (x_7058 < 128) {
            u_7062 = ((x_7058 as f64) - cx_7064);;
            q_2_9893 = (if ((u_7062 > 9.0) || (u_7062 < -34.0)) { 0.0 } else { (if (u_7062 > 0.0) { ((1.0 - (u_7062 / 9.0)) * (1.0 - (u_7062 / 9.0))) } else { (m::exp((u_7062 / 8.5)) * self.f_smooth01_150_0(u_7062, (-34), (-20))) }) });;
            l_g_SF_6288.set(x_7058, ((((self.g_WL_6291.get() + (self.g_RL_6289.get() * ((x_7058 - 74) as f64))) - (a_7063 * q_2_9893)) + ((m::min(3.2, g_7056.get(2)) * m::sin((((x_7058 as f64) * 0.08) - st_7055.p1_.get()))) * 0.75)) + (g_7056.get(3) * ((0.9 * m::sin((((x_7058 as f64) * 0.27) - (st_7055.p2_.get() * 1.3)))) + (0.4 * m::sin((((x_7058 as f64) * 0.43) + st_7055.p2_.get())))))));;
            x_7058 = x_7058 + 1;
        }
        self.f_filmStep_977(first_7054);
    }

    fn f_fl__615(&self, v_4080: f64) -> i64 {
        let mut n_4081: i64 = 0;
        n_4081 = (i32f(v_4080) | i32i(0));
        return (if (v_4080 < (n_4081 as f64)) { (n_4081 - 1) } else { n_4081 });
    }

    fn f_rect_617(&self, x_4087: i64, y_4088: f64, w_4089: i64, h_4090: f64, c_4091: &Arr<f64>, a_4092: f64) {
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
        let mut x_2_8535: i64 = 0;
        let mut y_2_8536: i64 = 0;
        let mut w_2_8537: i64 = 0;
        let mut h_2_8538: i64 = 0;
        x_2_8535 = self.f_fl__615((x_4087 as f64));;
        y_2_8536 = self.f_fl__615(y_4088);;
        w_2_8537 = w_4089;;
        h_2_8538 = i64f(m::ceil(h_4090));;
        xa_4093 = (if ((x_2_8535 as f64) < self.g_clip_6.x0_.get()) { self.g_clip_6.x0_.get() } else { (x_2_8535 as f64) });
        xb_4094 = (if (((x_2_8535 + w_2_8537) as f64) > self.g_clip_6.x1_.get()) { self.g_clip_6.x1_.get() } else { ((x_2_8535 + w_2_8537) as f64) });
        ya_4095 = (if ((y_2_8536 as f64) < self.g_clip_6.y0_.get()) { self.g_clip_6.y0_.get() } else { (y_2_8536 as f64) });
        yb_4096 = (if (((y_2_8536 + h_2_8538) as f64) > self.g_clip_6.y1_.get()) { self.g_clip_6.y1_.get() } else { ((y_2_8536 + h_2_8538) as f64) });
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
        self.f_rect_617(x_4104, (y_4105 as f64), w_4106, 1.0, &c_4107, a_4108);
    }

    fn f_skyRows_954(&self, G_6776: &R<S10>) {
        let mut y_6777: i64 = 0;
        let mut q_6778: f64 = f64::NAN;
        let mut c_6779: Arr<f64> = <Arr<f64>>::u();
        let mut n_6780: i64 = 0;
        let mut q_2_9687: f64 = f64::NAN;
        n_6780 = 40.min((i64f(m::ceil(self.g_HY_6290.get())) + 6));
        y_6777 = 0;;
        'l1: while (y_6777 < n_6780) {
            q_6778 = self.f_clamp_2_0((1.0 - ((self.g_HY_6290.get() - (y_6777 as f64)) / 22.0)), 0, 1);;
            q_2_9687 = ((i64f(m::round((((q_6778 * q_6778) * (0.4 + (0.6 * q_6778))) * 24.0))) as f64) / 24.0);;
            c_6779 = self.f_mix_4(&G_6776.s0_.get(), &G_6776.s1_.get(), q_2_9687);;
            if (G_6776.fl_.get() > 0.01) {
                c_6779 = self.f_mix_4(&c_6779, &Arr::of(vec![240.0, 228.0, 255.0]), (G_6776.fl_.get() * (if (G_6776.page_.get() == Sym(73)) { (0.2 - (0.08 * G_6776.dy_.get())) } else { 0.32 })));;
            }
            self.f_hl_618_0(39, y_6777, 71, &c_6779, f64::NAN);
            y_6777 = y_6777 + 1;
        }
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_hyp_903_0(&self, a_6388: f64, b_6389: f64) -> f64 {
        return m::sqrt(((a_6388 * a_6388) + (b_6389 * b_6389)));
    }

    fn f_gp_906_0(&self, x_6400: f64, y_6401: f64, w_6402: i64, h_6403: i64, c_6404: &Arr<f64>, a_6405: f64) {
        self.f_rect_617(i64f(m::round(x_6400)), (i64f(m::round(y_6401)) as f64), w_6402, (h_6403 as f64), &c_6404, a_6405);
    }

    fn f_lite_913_0(&self, cx_6466: i64, cy_6467: i64, rx_6468: i64, ry_6469: i64, g_6470: f64, r1_6471: i64, g1_6472: f64, b1_6473: f64) {
        let mut ya_6474: i64 = 0;
        let mut yb_6475: i64 = 0;
        let mut xa_6476: i64 = 0;
        let mut xb_6477: i64 = 0;
        let mut x_6478: i64 = 0;
        let mut y_6479: i64 = 0;
        let mut d_6480: f64 = f64::NAN;
        let mut v_6481: f64 = f64::NAN;
        let mut i_6482: i64 = 0;
        let mut f_6483: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9572: f64 = f64::NAN;
        if (g_6470 < 0.02) {
            return;
        }
        ya_6474 = 0.max((cy_6467 - ry_6469));
        yb_6475 = (64 - 1).min((cy_6467 + ry_6469));
        xa_6476 = 0.max((cx_6466 - rx_6468));
        xb_6477 = (128 - 1).min((cx_6466 + rx_6468));
        f_6483 = self.g_fb_5.clone();
        y_6479 = ya_6474;;
        'l1: while (y_6479 <= yb_6475) {
            v_6481 = (((y_6479 - cy_6467) as f64) / (ry_6469 as f64));;
            v_6481 = (v_6481 * v_6481);;
            x_6478 = xa_6476;; i_6482 = (((y_6479 * 128) + xa_6476) * 3);;
            'l2: while (x_6478 <= xb_6477) {
                'c2: {
                    d_6480 = (((x_6478 - cx_6466) as f64) / (rx_6468 as f64));;
                    d_2_9572 = ((1.0 - (d_6480 * d_6480)) - v_6481);;
                    if (d_2_9572 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9572 = (d_2_9572 * ((d_2_9572 * g_6470) * 255.0));;
                    f_6483.set(i_6482, m::min(255.0, ((f_6483.geti(i_6482) as f64) + (d_2_9572 * (r1_6471 as f64)))));;
                    f_6483.set((i_6482 + 1), m::min(255.0, ((f_6483.geti((i_6482 + 1)) as f64) + (d_2_9572 * g1_6472))));;
                    f_6483.set((i_6482 + 2), m::min(255.0, ((f_6483.geti((i_6482 + 2)) as f64) + (d_2_9572 * b1_6473))));;
                }
                x_6478 = x_6478 + 1; i_6482 = (i_6482 + 3);;
            }
            y_6479 = y_6479 + 1;
        }
    }

    fn f_lite_913_1(&self, cx_6466: i64, cy_6467: f64, rx_6468: i64, ry_6469: i64, g_6470: f64, r1_6471: f64, g1_6472: f64, b1_6473: f64) {
        let mut ya_6474: i64 = 0;
        let mut yb_6475: i64 = 0;
        let mut xa_6476: i64 = 0;
        let mut xb_6477: i64 = 0;
        let mut x_6478: i64 = 0;
        let mut y_6479: i64 = 0;
        let mut d_6480: f64 = f64::NAN;
        let mut v_6481: f64 = f64::NAN;
        let mut i_6482: i64 = 0;
        let mut f_6483: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9572: f64 = f64::NAN;
        if (g_6470 < 0.02) {
            return;
        }
        ya_6474 = 0.max(i64f(m::ceil((cy_6467 - (ry_6469 as f64)))));
        yb_6475 = (64 - 1).min(i64f(m::floor((cy_6467 + (ry_6469 as f64)))));
        xa_6476 = 0.max((cx_6466 - rx_6468));
        xb_6477 = (128 - 1).min((cx_6466 + rx_6468));
        f_6483 = self.g_fb_5.clone();
        y_6479 = ya_6474;;
        'l1: while (y_6479 <= yb_6475) {
            v_6481 = (((y_6479 as f64) - cy_6467) / (ry_6469 as f64));;
            v_6481 = (v_6481 * v_6481);;
            x_6478 = xa_6476;; i_6482 = (((y_6479 * 128) + xa_6476) * 3);;
            'l2: while (x_6478 <= xb_6477) {
                'c2: {
                    d_6480 = (((x_6478 - cx_6466) as f64) / (rx_6468 as f64));;
                    d_2_9572 = ((1.0 - (d_6480 * d_6480)) - v_6481);;
                    if (d_2_9572 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9572 = (d_2_9572 * ((d_2_9572 * g_6470) * 255.0));;
                    f_6483.set(i_6482, m::min(255.0, ((f_6483.geti(i_6482) as f64) + (d_2_9572 * r1_6471))));;
                    f_6483.set((i_6482 + 1), m::min(255.0, ((f_6483.geti((i_6482 + 1)) as f64) + (d_2_9572 * g1_6472))));;
                    f_6483.set((i_6482 + 2), m::min(255.0, ((f_6483.geti((i_6482 + 2)) as f64) + (d_2_9572 * b1_6473))));;
                }
                x_6478 = x_6478 + 1; i_6482 = (i_6482 + 3);;
            }
            y_6479 = y_6479 + 1;
        }
    }

    fn f_lite_913_2(&self, cx_6466: i64, cy_6467: f64, rx_6468: i64, ry_6469: i64, g_6470: f64, r1_6471: f64, g1_6472: f64, b1_6473: i64) {
        let mut ya_6474: i64 = 0;
        let mut yb_6475: i64 = 0;
        let mut xa_6476: i64 = 0;
        let mut xb_6477: i64 = 0;
        let mut x_6478: i64 = 0;
        let mut y_6479: i64 = 0;
        let mut d_6480: f64 = f64::NAN;
        let mut v_6481: f64 = f64::NAN;
        let mut i_6482: i64 = 0;
        let mut f_6483: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9572: f64 = f64::NAN;
        if (g_6470 < 0.02) {
            return;
        }
        ya_6474 = 0.max(i64f(m::ceil((cy_6467 - (ry_6469 as f64)))));
        yb_6475 = (64 - 1).min(i64f(m::floor((cy_6467 + (ry_6469 as f64)))));
        xa_6476 = 0.max((cx_6466 - rx_6468));
        xb_6477 = (128 - 1).min((cx_6466 + rx_6468));
        f_6483 = self.g_fb_5.clone();
        y_6479 = ya_6474;;
        'l1: while (y_6479 <= yb_6475) {
            v_6481 = (((y_6479 as f64) - cy_6467) / (ry_6469 as f64));;
            v_6481 = (v_6481 * v_6481);;
            x_6478 = xa_6476;; i_6482 = (((y_6479 * 128) + xa_6476) * 3);;
            'l2: while (x_6478 <= xb_6477) {
                'c2: {
                    d_6480 = (((x_6478 - cx_6466) as f64) / (rx_6468 as f64));;
                    d_2_9572 = ((1.0 - (d_6480 * d_6480)) - v_6481);;
                    if (d_2_9572 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9572 = (d_2_9572 * ((d_2_9572 * g_6470) * 255.0));;
                    f_6483.set(i_6482, m::min(255.0, ((f_6483.geti(i_6482) as f64) + (d_2_9572 * r1_6471))));;
                    f_6483.set((i_6482 + 1), m::min(255.0, ((f_6483.geti((i_6482 + 1)) as f64) + (d_2_9572 * g1_6472))));;
                    f_6483.set((i_6482 + 2), m::min(255.0, ((f_6483.geti((i_6482 + 2)) as f64) + (d_2_9572 * (b1_6473 as f64)))));;
                }
                x_6478 = x_6478 + 1; i_6482 = (i_6482 + 3);;
            }
            y_6479 = y_6479 + 1;
        }
    }

    fn f_gp_906_1(&self, x_6400: i64, y_6401: f64, w_6402: i64, h_6403: i64, c_6404: &Arr<f64>, a_6405: f64) {
        self.f_rect_617(x_6400, (i64f(m::round(y_6401)) as f64), w_6402, (h_6403 as f64), &c_6404, a_6405);
    }

    fn f_px_616_0(&self, x_4082: i64, y_4083: f64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8533: i64 = 0;
        let mut y_2_8534: i64 = 0;
        x_2_8533 = self.f_fl__615((x_4082 as f64));;
        y_2_8534 = self.f_fl__615(y_4083);;
        if (((((x_2_8533 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8533 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8534 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8534 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8534 * 128) + x_2_8533) * 3);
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

    fn f_vl_619_0(&self, x_4109: i64, y_4110: i64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617(x_4109, (y_4110 as f64), 1, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_px_616_1(&self, x_4082: f64, y_4083: f64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8533: i64 = 0;
        let mut y_2_8534: i64 = 0;
        x_2_8533 = self.f_fl__615(x_4082);;
        y_2_8534 = self.f_fl__615(y_4083);;
        if (((((x_2_8533 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8533 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8534 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8534 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8534 * 128) + x_2_8533) * 3);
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

    fn f_cloud_957(&self, P_6788: &Arr<f64>, x0_6789: f64, y0_6790: f64, L_6791: &Arr<Arr<f64>>) {
        let mut n_6792: i64 = 0;
        let mut i_6793: i64 = 0;
        let mut c_6794: Arr<f64> = <Arr<f64>>::u();
        let mut x0_2_9691: i64 = 0;
        let mut y0_2_9692: i64 = 0;
        n_6792 = P_6788.len();
        x0_2_9691 = i64f(m::round(x0_6789));;
        y0_2_9692 = i64f(m::round(y0_6790));;
        i_6793 = 0;;
        'l1: while (i_6793 < n_6792) {
            c_6794 = L_6791.getf(P_6788.get((i_6793 + 2)));;
            if c_6794.clone().some() {
                self.f_px_616_1(((x0_2_9691 as f64) + P_6788.get(i_6793)), ((y0_2_9692 as f64) + P_6788.get((i_6793 + 1))), &c_6794, f64::NAN);
            }
            i_6793 = (i_6793 + 3);;
        }
    }

    fn f_clouds_958(&self, G_6795: &R<S10>) {
        let mut L_6796: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6797: i64 = 0;
        let mut z_6798: R<S15> = <R<S15>>::u();
        let mut s_6799: R<S14> = <R<S14>>::u();
        let mut want_6800: bool = false;
        L_6796 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), G_6795.cd_.get(), G_6795.cs_.get(), G_6795.cw_.get()]);
        i_6797 = 0;;
        'l1: while (i_6797 < self.g_CLD_6339.len()) {
            'c1: {
                z_6798 = self.g_CLD_6339.get(i_6797);;
                s_6799 = self.g_ST_6297.r().cl_.r().get(i_6797);;
                want_6800 = ((G_6795.page_.get() == z_6798._1_.get()) && !((z_6798._1_.get() == Sym(69)) && (G_6795.tn_.get() == 2.0)));;
                if (self.g_FIRST_6296.get() && want_6800) {
                    s_6799.on_.set(1.0);;
                    s_6799.x_.set(z_6798._2_.get());;
                }
                if !tr(s_6799.on_.get()) {
                    if !want_6800 {
                        break 'c1;
                    }
                    {  let t0 = s_6799.w_.get(); let t1 = (t0 + self.g_DT_6295.get()); s_6799.w_.set(t1);  };
                    if (s_6799.w_.get() < ((1 + (i_6797 % 3)) as f64)) {
                        break 'c1;
                    }
                    s_6799.on_.set(1.0);;
                    s_6799.w_.set(0.0);;
                    s_6799.x_.set(-8.0);;
                }
                {  let t2 = s_6799.v_.get(); let t3 = (t2 + (((if want_6800 { z_6798._4_.get() } else { 13.0 }) - s_6799.v_.get()) * m::min(1.0, self.g_DT_6295.get()))); s_6799.v_.set(t3);  };
                {  let t4 = s_6799.x_.get(); let t5 = (t4 + (self.g_DT_6295.get() * s_6799.v_.get())); s_6799.x_.set(t5);  };
                if (s_6799.x_.get() > 112.0) {
                    s_6799.on_.set(0.0);;
                    s_6799.w_.set(0.0);;
                    break 'c1;
                }
                self.f_cloud_957(&self.g_CLO_6337.dg(z_6798._0_.get()), s_6799.x_.get(), ((self.g_HY_6290.get() - z_6798._3_.get()) - (5.0 * G_6795.ni_.get())), &L_6796);
            }
            i_6797 = i_6797 + 1;
        }
    }

    fn f_lite_913_3(&self, cx_6466: f64, cy_6467: f64, rx_6468: i64, ry_6469: i64, g_6470: f64, r1_6471: f64, g1_6472: f64, b1_6473: i64) {
        let mut ya_6474: i64 = 0;
        let mut yb_6475: i64 = 0;
        let mut xa_6476: i64 = 0;
        let mut xb_6477: i64 = 0;
        let mut x_6478: i64 = 0;
        let mut y_6479: i64 = 0;
        let mut d_6480: f64 = f64::NAN;
        let mut v_6481: f64 = f64::NAN;
        let mut i_6482: i64 = 0;
        let mut f_6483: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9572: f64 = f64::NAN;
        if (g_6470 < 0.02) {
            return;
        }
        ya_6474 = 0.max(i64f(m::ceil((cy_6467 - (ry_6469 as f64)))));
        yb_6475 = (64 - 1).min(i64f(m::floor((cy_6467 + (ry_6469 as f64)))));
        xa_6476 = 0.max(i64f(m::ceil((cx_6466 - (rx_6468 as f64)))));
        xb_6477 = (128 - 1).min(i64f(m::floor((cx_6466 + (rx_6468 as f64)))));
        f_6483 = self.g_fb_5.clone();
        y_6479 = ya_6474;;
        'l1: while (y_6479 <= yb_6475) {
            v_6481 = (((y_6479 as f64) - cy_6467) / (ry_6469 as f64));;
            v_6481 = (v_6481 * v_6481);;
            x_6478 = xa_6476;; i_6482 = (((y_6479 * 128) + xa_6476) * 3);;
            'l2: while (x_6478 <= xb_6477) {
                'c2: {
                    d_6480 = (((x_6478 as f64) - cx_6466) / (rx_6468 as f64));;
                    d_2_9572 = ((1.0 - (d_6480 * d_6480)) - v_6481);;
                    if (d_2_9572 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9572 = (d_2_9572 * ((d_2_9572 * g_6470) * 255.0));;
                    f_6483.set(i_6482, m::min(255.0, ((f_6483.geti(i_6482) as f64) + (d_2_9572 * r1_6471))));;
                    f_6483.set((i_6482 + 1), m::min(255.0, ((f_6483.geti((i_6482 + 1)) as f64) + (d_2_9572 * g1_6472))));;
                    f_6483.set((i_6482 + 2), m::min(255.0, ((f_6483.geti((i_6482 + 2)) as f64) + (d_2_9572 * (b1_6473 as f64)))));;
                }
                x_6478 = x_6478 + 1; i_6482 = (i_6482 + 3);;
            }
            y_6479 = y_6479 + 1;
        }
    }

    fn f_lidMap_959(&self) -> Ta<u8> {
        let mut A_6801: Ta<u8> = <Ta<u8>>::u();
        let mut x_6802: i64 = 0;
        let mut y_6803: i64 = 0;
        let mut n_6804: f64 = f64::NAN;
        let mut d_6805: f64 = f64::NAN;
        if self.g_LID_6341.get().some() {
            return self.g_LID_6341.get();
        }
        A_6801 = Ta::<u8>::new(((180 * 24) as f64));
        x_6802 = 0;;
        'l1: while (x_6802 < 180) {
            n_6804 = ((8.0 + (9.0 * self.f_vn_904(((x_6802 as f64) / 17.0), 0.5, 14))) + (4.0 * self.f_vn_904(((x_6802 as f64) / 5.0), 2.5, 16)));;
            y_6803 = 0;;
            'l2: while (((y_6803 as f64) < n_6804) && (y_6803 < 24)) {
                d_6805 = (((self.f_vn_904(((x_6802 as f64) / 19.0), ((y_6803 as f64) / 5.0), 42) * 0.75) + (self.f_vn_904(((x_6802 as f64) / 8.0), ((y_6803 as f64) / 3.0), 44) * 0.25)) + (if ((n_6804 - (y_6803 as f64)) < 2.4) { 0.16 } else { 0.0 }));;
                A_6801.seti(((y_6803 * 180) + x_6802), (if (d_6805 < 0.36) { 1 } else { (if (d_6805 < 0.5) { 2 } else { (if (d_6805 < 0.64) { 3 } else { 4 }) }) }));;
                y_6803 = y_6803 + 1;
            }
            x_6802 = x_6802 + 1;
        }
        return { let a_ = A_6801.clone(); self.g_LID_6341.set(a_.clone()); a_ };
    }

    fn f_px_616_2(&self, x_4082: i64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8533: i64 = 0;
        let mut y_2_8534: i64 = 0;
        x_2_8533 = self.f_fl__615((x_4082 as f64));;
        y_2_8534 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8533 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8533 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8534 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8534 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8534 * 128) + x_2_8533) * 3);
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

    fn f_lid_960(&self, G_6806: &R<S10>) {
        let mut v_6807: f64 = f64::NAN;
        let mut A_6808: Ta<u8> = <Ta<u8>>::u();
        let mut L_6809: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_6810: i64 = 0;
        let mut y_6811: i64 = 0;
        let mut c_6812: i64 = 0;
        let mut o_6813: i64 = 0;
        let mut up_6814: i64 = 0;
        let mut i_6815: i64 = 0;
        let mut X_6816: i64 = 0;
        v_6807 = G_6806.g_.r().get(14);
        if (v_6807 < 0.03) {
            return;
        }
        A_6808 = self.f_lidMap_959();
        L_6809 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_mix_4(&G_6806.s0_.get(), &Arr::of(vec![16.0, 24.0, 48.0]), 0.2), G_6806.s0_.get(), self.f_mix_4(&G_6806.s0_.get(), &G_6806.s1_.get(), 0.12), self.f_mix_4(&G_6806.s0_.get(), &G_6806.s1_.get(), 0.28)]);
        o_6813 = i64f(m::floor((self.g_ST_6297.r().dr_.get() * 1.3)));
        up_6814 = i64f(m::round(((1.0 - v_6807) * 24.0)));
        if (G_6806.fl_.get() > 0.02) {
            i_6815 = 1;;
            'l1: while (i_6815 < 5) {
                { let t0 = i_6815; let t1 = self.f_mix_4(&L_6809.get(i_6815), &Arr::of(vec![224.0, 216.0, 255.0]), (G_6806.fl_.get() * 0.45)); L_6809.set(t0, t1); };
                i_6815 = i_6815 + 1;
            }
        }
        x_6810 = 40;;
        'l2: while (x_6810 < 109) {
            X_6816 = ((x_6810 + o_6813) % 360);;
            if (X_6816 >= 180) {
                X_6816 = (359 - X_6816);;
            }
            y_6811 = up_6814;;
            'l3: while (y_6811 < 24) {
                c_6812 = A_6808.geti(((y_6811 * 180) + X_6816));;
                if (c_6812 != 0) {
                    self.f_px_616_2(x_6810, (y_6811 - up_6814), &L_6809.get(c_6812), f64::NAN);
                }
                y_6811 = y_6811 + 1;
            }
            x_6810 = x_6810 + 1;
        }
    }

    fn f_hyp_903_1(&self, a_6388: i64, b_6389: f64) -> f64 {
        return m::sqrt((((a_6388 * a_6388) as f64) + (b_6389 * b_6389)));
    }

    fn f_px_616_3(&self, x_4082: i64, y_4083: i64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8533: i64 = 0;
        let mut y_2_8534: i64 = 0;
        x_2_8533 = self.f_fl__615((x_4082 as f64));;
        y_2_8534 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8533 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8533 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8534 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8534 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8534 * 128) + x_2_8533) * 3);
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

    fn f_heavens_961(&self, G_6817: &R<S10>) {
        let mut g_6818: Ta<f64> = <Ta<f64>>::u();
        let mut x_6819: f64 = f64::NAN;
        let mut y_6820: f64 = f64::NAN;
        let mut i_6821: i64 = 0;
        let mut q_6822: f64 = f64::NAN;
        let mut n_6823: i64 = 0;
        let mut t_6824: f64 = f64::NAN;
        let mut clr_6825: f64 = f64::NAN;
        let mut k_6826: f64 = f64::NAN;
        let mut a_6827: f64 = f64::NAN;
        let mut sx_6828: i64 = 0;
        let mut sy_6829: f64 = f64::NAN;
        let mut i_3_9705: i64 = 0;
        let mut i_4_9706: i64 = 0;
        let mut i_5_9707: i64 = 0;
        let mut i_6_9708: i64 = 0;
        let mut i_7_9709: f64 = f64::NAN;
        let mut x_3_9711: i64 = 0;
        let mut x_4_9712: i64 = 0;
        let mut x_5_9713: i64 = 0;
        let mut y_3_9715: f64 = f64::NAN;
        let mut y_4_9716: i64 = 0;
        let mut q_3_9718: f64 = f64::NAN;
        let mut q_4_9719: f64 = f64::NAN;
        let mut q_5_9720: f64 = f64::NAN;
        let mut sy_3_9722: f64 = f64::NAN;
        let mut n_3_9724: i64 = 0;
        let mut n_4_9725: i64 = 0;
        g_6818 = G_6817.g_.get();
        t_6824 = self.g_TT_6294.get();
        clr_6825 = (G_6817.ni_.get() * self.f_clamp_2_0((((g_6818.get(5) * 1.4) - 0.3) + (if (G_6817.page_.get() == Sym(80)) { 0.3 } else { 0.0 })), 0, 1));
        k_6826 = G_6817.du_.get();
        a_6827 = self.f_clamp_2_1((g_6818.get(5) * 1.5), 0.0, 1.0);
        if (clr_6825 > 0.02) {
            i_6821 = 0;;
            'l1: while (i_6821 < 40) {
                x_6819 = (42.0 + (self.f_hsh_902_0(((i_6821 as f64) * 3.1)) * 64.0));;
                y_6820 = ((self.g_HY_6290.get() - 3.0) - (self.f_hsh_902_0(((i_6821 as f64) * 7.7)) * 24.0));;
                q_6822 = self.f_hsh_902_0(((i_6821 as f64) * 1.9));;
                if ((y_6820 > 0.0) && (self.f_hyp_903_0((x_6819 - 80.0), ((y_6820 - self.g_HY_6290.get()) + 13.0)) > 7.5)) {
                    self.f_gp_906_0(x_6819, y_6820, (if (q_6822 > 0.93) { 2 } else { 1 }), (if (q_6822 > 0.93) { 2 } else { 1 }), &(if (q_6822 > 0.6) { Arr::of(vec![255.0, 244.0, 208.0]) } else { Arr::of(vec![200.0, 216.0, 255.0]) }), (clr_6825 * ((0.5 + (q_6822 * 0.4)) + (0.1 * m::sin((t_6824 + (i_6821 as f64)))))));
                }
                i_6821 = i_6821 + 1;
            }
        }
        if ((a_6827 > 0.02) && (G_6817.dy_.get() > 0.03)) {
            self.f_lite_913_0(96, (-4), 30, 20, (((a_6827 * 0.5) * G_6817.dy_.get()) * (1.0 - G_6817.bow_.get())), 1, 0.9, 0.6);
        }
        if ((a_6827 > 0.02) && (k_6826 > 0.03)) {
            sy_6829 = ((self.g_HY_6290.get() - 2.0) + ((1.0 - k_6826) * 12.0));;
            self.f_lite_913_1(64, sy_6829, 30, 17, ((a_6827 * 0.42) * k_6826), (G_6817.s1_.r().get(0) / 255.0), (G_6817.s1_.r().get(1) / 290.0), (G_6817.s1_.r().get(2) / 330.0));
            i_3_9705 = (-5);;
            'l2: while (i_3_9705 <= 5) {
                n_6823 = i64f(m::round(m::sqrt(((28 - (i_3_9705 * i_3_9705)) as f64))));;
                self.f_hl_618_0((64 - n_6823), (i64f(m::round(sy_6829)) + i_3_9705), ((n_6823 * 2) + 1), &Arr::of(vec![255.0, 240.0, 168.0]), a_6827);
                i_3_9705 = i_3_9705 + 1;
            }
        }
        if ((a_6827 > 0.02) && (G_6817.ni_.get() > 0.03)) {
            sx_6828 = 80;;
            sy_3_9722 = (m::max((self.g_HY_6290.get() - 13.0), 7.0) + ((1.0 - G_6817.ni_.get()) * 24.0));;
            self.f_lite_913_2(sx_6828, sy_3_9722, 20, 14, ((a_6827 * 0.4) * G_6817.ni_.get()), 0.6, 0.75, 1);
            i_4_9706 = (-4);;
            'l3: while (i_4_9706 <= 4) {
                n_3_9724 = i64f(m::round(m::sqrt(((20 - (i_4_9706 * i_4_9706)) as f64))));;
                self.f_hl_618_0((sx_6828 - n_3_9724), (i64f(m::round(sy_3_9722)) + i_4_9706), ((n_3_9724 * 2) + 1), &Arr::of(vec![255.0, 248.0, 228.0]), a_6827);
                i_4_9706 = i_4_9706 + 1;
            }
            self.f_gp_906_1((sx_6828 - 2), (sy_3_9722 - 2.0), 2, 2, &Arr::of(vec![220.0, 216.0, 220.0]), a_6827);
            self.f_gp_906_1((sx_6828 + 1), (sy_3_9722 + 1.0), 2, 1, &Arr::of(vec![220.0, 216.0, 220.0]), a_6827);
        }
        if (G_6817.au_.get() > 0.02) {
            x_3_9711 = 40;;
            'l4: while (x_3_9711 < 109) {
                i_5_9707 = 0;;
                'l5: while (i_5_9707 < 2) {
                    y_3_9715 = (((self.g_HY_6290.get() - ((if (i_5_9707 != 0) { 5 } else { 11 }) as f64)) + (2.4 * m::sin(((((x_3_9711 as f64) * 0.1) + (t_6824 * 0.32)) + ((i_5_9707 * 2) as f64))))) + (1.2 * m::sin((((x_3_9711 as f64) * 0.23) - (t_6824 * 0.2)))));;
                    q_3_9718 = ((G_6817.au_.get() * (0.5 + (0.35 * m::sin(((((x_3_9711 as f64) * 0.17) - (t_6824 * 0.5)) + ((i_5_9707 * 3) as f64)))))) * (if (i_5_9707 != 0) { 0.75 } else { 1.0 }));;
                    n_4_9725 = 0;;
                    'l6: while (n_4_9725 < 11) {
                        self.f_px_616_0(x_3_9711, (y_3_9715 - (n_4_9725 as f64)), (if (n_4_9725 < 5) { [108.0, 255.0, 176.0] } else { (if (n_4_9725 < 8) { [88.0, 216.0, 208.0] } else { [160.0, 136.0, 240.0] }) }), ((q_3_9718 * (1.0 - ((n_4_9725 as f64) / 11.0))) * m::min(1.0, (((n_4_9725 + 1) as f64) / 2.0))));
                        n_4_9725 = n_4_9725 + 1;
                    }
                    i_5_9707 = i_5_9707 + 1;
                }
                x_3_9711 = x_3_9711 + 1;
            }
        }
        if (g_6818.get(13) > 0.03) {
            i_6_9708 = 0;;
            'l7: while (i_6_9708 < 4) {
                x_4_9712 = 40;;
                'l8: while (x_4_9712 < 109) {
                    q_4_9719 = (m::sin((((((x_4_9712 as f64) + (self.g_ST_6297.r().dr_.get() * 0.9)) * 0.052) + ((i_6_9708 as f64) * 2.3)) + G_6817.pn_.get())) + (0.4 * m::sin(((((x_4_9712 as f64) + (self.g_ST_6297.r().dr_.get() * 0.5)) * 0.031) - (i_6_9708 as f64)))));;
                    if (q_4_9719 > 0.0) {
                        self.f_vl_619_0(x_4_9712, i64f(m::round((((self.g_HY_6290.get() - 4.0) - ((i_6_9708 * 4) as f64)) + (m::sin((((x_4_9712 as f64) * 0.05) + (i_6_9708 as f64))) * 0.8)))), (1 + (if (q_4_9719 > 0.7) { 1 } else { 0 })), &(if ((i_6_9708 % 2) != 0) { G_6817.skA_.get() } else { G_6817.skB_.get() }), ((g_6818.get(13) * 0.65) * m::min(1.0, (q_4_9719 * 2.4))));
                    }
                    x_4_9712 = x_4_9712 + 1;
                }
                i_6_9708 = i_6_9708 + 1;
            }
        }
        self.f_clouds_958(&G_6817);
        if (G_6817.fl_.get() > 0.01) {
            self.f_lite_913_3(G_6817.fx_.get(), (self.g_HY_6290.get() - 7.0), 34, 18, (G_6817.fl_.get() * (if (G_6817.page_.get() == Sym(73)) { (0.2 - (0.12 * G_6817.dy_.get())) } else { 0.4 })), 0.8, 0.7, 1);
        }
        self.f_lid_960(&G_6817);
        q_5_9720 = G_6817.bow_.get();;
        if (q_5_9720 > 0.02) {
            y_4_9716 = 0;;
            'l9: while ((y_4_9716 as f64) < self.g_HY_6290.get()) {
                x_5_9713 = 40;;
                'l10: while (x_5_9713 < 80) {
                    i_7_9709 = (self.f_hyp_903_1((x_5_9713 - 72), (((y_4_9716 as f64) - self.g_HY_6290.get()) - 9.0)) - 25.0);;
                    if ((i_7_9709 >= 0.0) && (i_7_9709 < 6.0)) {
                        self.f_px_616_3(x_5_9713, y_4_9716, (Arr::<[f64; 3]>::of(vec![[168.0, 120.0, 240.0], [88.0, 160.0, 248.0], [96.0, 216.0, 144.0], [255.0, 240.0, 128.0], [255.0, 176.0, 88.0], [255.0, 112.0, 112.0]])).get((i32f(i_7_9709) | i32i(0))), (q_5_9720 * 0.6));
                    }
                    x_5_9713 = x_5_9713 + 1;
                }
                y_4_9716 = y_4_9716 + 1;
            }
        }
    }

    fn f_hz_963(&self, h_6843: &Arr<f64>, a_6844: f64, G_6830: &R<S10>) -> Arr<f64> {
        return self.f_mix_4(&(G_6830.T_.get().f())(self, &h_6843.clone()), &self.f_mix_4(&G_6830.s1_.get(), &G_6830.fa_.get(), 0.3), a_6844);
    }

    fn f_smooth01_150_1(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_lite_913_4(&self, cx_6466: i64, cy_6467: i64, rx_6468: f64, ry_6469: f64, g_6470: f64, r1_6471: i64, g1_6472: f64, b1_6473: f64) {
        let mut ya_6474: i64 = 0;
        let mut yb_6475: i64 = 0;
        let mut xa_6476: i64 = 0;
        let mut xb_6477: i64 = 0;
        let mut x_6478: i64 = 0;
        let mut y_6479: i64 = 0;
        let mut d_6480: f64 = f64::NAN;
        let mut v_6481: f64 = f64::NAN;
        let mut i_6482: i64 = 0;
        let mut f_6483: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9572: f64 = f64::NAN;
        if (g_6470 < 0.02) {
            return;
        }
        ya_6474 = 0.max(i64f(m::ceil(((cy_6467 as f64) - ry_6469))));
        yb_6475 = (64 - 1).min(i64f(m::floor(((cy_6467 as f64) + ry_6469))));
        xa_6476 = 0.max(i64f(m::ceil(((cx_6466 as f64) - rx_6468))));
        xb_6477 = (128 - 1).min(i64f(m::floor(((cx_6466 as f64) + rx_6468))));
        f_6483 = self.g_fb_5.clone();
        y_6479 = ya_6474;;
        'l1: while (y_6479 <= yb_6475) {
            v_6481 = (((y_6479 - cy_6467) as f64) / ry_6469);;
            v_6481 = (v_6481 * v_6481);;
            x_6478 = xa_6476;; i_6482 = (((y_6479 * 128) + xa_6476) * 3);;
            'l2: while (x_6478 <= xb_6477) {
                'c2: {
                    d_6480 = (((x_6478 - cx_6466) as f64) / rx_6468);;
                    d_2_9572 = ((1.0 - (d_6480 * d_6480)) - v_6481);;
                    if (d_2_9572 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9572 = (d_2_9572 * ((d_2_9572 * g_6470) * 255.0));;
                    f_6483.set(i_6482, m::min(255.0, ((f_6483.geti(i_6482) as f64) + (d_2_9572 * (r1_6471 as f64)))));;
                    f_6483.set((i_6482 + 1), m::min(255.0, ((f_6483.geti((i_6482 + 1)) as f64) + (d_2_9572 * g1_6472))));;
                    f_6483.set((i_6482 + 2), m::min(255.0, ((f_6483.geti((i_6482 + 2)) as f64) + (d_2_9572 * b1_6473))));;
                }
                x_6478 = x_6478 + 1; i_6482 = (i_6482 + 3);;
            }
            y_6479 = y_6479 + 1;
        }
    }

    fn f_shore_962(&self, G_6830: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut f_6831: f64 = f64::NAN;
        let mut x_6832: i64 = 0;
        let mut h_6833: f64 = f64::NAN;
        let mut X_6835: i64 = 0;
        let mut Y_6836: f64 = f64::NAN;
        let mut on_6837: f64 = f64::NAN;
        let mut c_6838: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6839: Arr<f64> = <Arr<f64>>::u();
        let mut q_6840: f64 = f64::NAN;
        let mut i_6841: i64 = 0;
        let mut a_6842: f64 = f64::NAN;
        let mut X_2_9727: i64 = 0;
        let mut Y_2_9728: i64 = 0;
        let mut Y_3_9729: i64 = 0;
        let mut Y_4_9730: i64 = 0;
        let mut c_2_9731: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_9732: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9733: i64 = 0;
        let mut h_2_9734: i64 = 0;
        let mut h_4_9736: f64 = f64::NAN;
        let mut a_2_9737: f64 = f64::NAN;
        let mut a_4_9739: i64 = 0;
        let mut q_3_9741: R<S20> = <R<S20>>::u();
        let mut q_4_9742: f64 = f64::NAN;
        let mut i_3_9744: i64 = 0;
        f_6831 = G_6830.g_.r().get(12);
        X_6835 = 97;
        Y_6836 = self.g_HY_6290.get();
        on_6837 = self.f_es_985_1(Sym(154), (if ((tr(G_6830.tn_.get()) || (G_6830.page_.get() == Sym(72))) || (G_6830.page_.get() == Sym(85))) { 1 } else { 0 }), 0.6);
        c_6838 = self.f_hz_963(&Arr::of(vec![120.0, 180.0, 144.0]), (0.3 + (f_6831 * 0.5)), &G_6830);
        c2_6839 = self.f_hz_963(&Arr::of(vec![92.0, 148.0, 160.0]), (0.36 + (f_6831 * 0.5)), &G_6830);
        x_6832 = 80;;
        'l1: while (x_6832 < 109) {
            h_6833 = ((6.5 * self.f_smooth01_150_1(x_6832, 80, 97)) + ((1.4 * m::sin(((x_6832 as f64) * 0.5))) * self.f_smooth01_150_1(x_6832, 82, 90)));;
            h_2_9734 = i64f(m::round(h_6833));;
            if (h_2_9734 > 0) {
                self.f_vl_619_0(x_6832, i64f(m::round((Y_6836 - (h_2_9734 as f64)))), (h_2_9734 + 1), &(if ((x_6832 % 7) < 3) { c_6838.clone() } else { c2_6839.clone() }), f64::NAN);
            }
            x_6832 = x_6832 + 1;
        }
        Y_2_9728 = i64f(m::round((Y_6836 - 13.0)));;
        self.f_rect_617(X_6835, (Y_2_9728 as f64), 3, 8.0, &self.f_hz_963(&Arr::of(vec![255.0, 244.0, 236.0]), (0.1 + (f_6831 * 0.6)), &G_6830), f64::NAN);
        self.f_rect_617(X_6835, ((Y_2_9728 + 2) as f64), 3, 2.0, &self.f_hz_963(&Arr::of(vec![232.0, 92.0, 92.0]), (0.12 + (f_6831 * 0.6)), &G_6830), f64::NAN);
        self.f_rect_617(X_6835, ((Y_2_9728 + 6) as f64), 3, 1.0, &self.f_hz_963(&Arr::of(vec![232.0, 92.0, 92.0]), (0.12 + (f_6831 * 0.6)), &G_6830), f64::NAN);
        self.f_hl_618_0((X_6835 - 1), Y_2_9728, 5, &self.f_hz_963(&Arr::of(vec![80.0, 92.0, 132.0]), (0.2 + (f_6831 * 0.6)), &G_6830), f64::NAN);
        self.f_rect_617(X_6835, ((Y_2_9728 - 2) as f64), 3, 2.0, &self.f_mix_4(&self.f_hz_963(&Arr::of(vec![136.0, 148.0, 176.0]), 0.2, &G_6830), &Arr::of(vec![255.0, 244.0, 176.0]), on_6837), f64::NAN);
        self.f_hl_618_0(X_6835, (Y_2_9728 - 3), 3, &self.f_hz_963(&Arr::of(vec![232.0, 92.0, 92.0]), (0.1 + (f_6831 * 0.6)), &G_6830), f64::NAN);
        if (on_6837 > 0.03) {
            a_6842 = m::sin((self.g_TT_6294.get() * 0.9));;
            q_6840 = (on_6837 * (0.25 + ((0.75 * m::max(0.0, a_6842)) * m::max(0.0, a_6842))));;
            self.f_lite_913_4((X_6835 + 1), (Y_2_9728 - 1), (13.0 + (f_6831 * 12.0)), (9.0 + (f_6831 * 8.0)), (q_6840 * (0.5 + (f_6831 * 0.2))), 1, 0.92, 0.6);
            if ((G_6830.ni_.get() + f_6831) > 0.1) {
                a_2_9737 = m::cos((self.g_TT_6294.get() * 0.9));;
                i_6841 = 3;;
                'l2: while (i_6841 < 46) {
                    h_4_9736 = ((i_6841 as f64) * 0.09);;
                    self.f_gp_906_0((((X_6835 + 1) as f64) + ((((if (a_2_9737 > 0.0) { 1 } else { (-1) }) * i_6841) as f64) * m::abs(a_2_9737))), (((Y_2_9728 - 1) as f64) - h_4_9736), 1, (1 + i64f(m::round((h_4_9736 * 2.0)))), &Arr::of(vec![255.0, 244.0, 192.0]), ((((on_6837 * 0.34) * (1.0 - ((i_6841 as f64) / 46.0))) * m::max(G_6830.ni_.get(), (f_6831 * 0.8))) * m::abs(a_2_9737)));
                    i_6841 = i_6841 + 1;
                }
            }
        }
        q_3_9741 = self.g_ST_6297.r().sh_.get();;
        {  let t0 = q_3_9741.p_.get(); let t1 = (t0 + self.g_DT_6295.get()); q_3_9741.p_.set(t1);  };
        if (q_3_9741.p_.get() > 58.0) {
            q_3_9741.p_.set(0.0);;
            q_3_9741.on_.set(((if re_test("[CPOFHN]", &self.st.str(G_6830.page_.get())) { 1 } else { 0 }) as f64));;
        }
        if (tr(q_3_9741.on_.get()) && (q_3_9741.p_.get() < 48.0)) {
            x_2_9733 = i64f(m::round((110.0 - (q_3_9741.p_.get() * 1.9))));;
            Y_3_9729 = i64f(m::round((self.g_HY_6290.get() + 1.0)));;
            c_2_9731 = self.f_hz_963(&Arr::of(vec![80.0, 96.0, 140.0]), (0.25 + (f_6831 * 0.45)), &G_6830);;
            self.f_hl_618_0(x_2_9733, (Y_3_9729 - 2), 15, &c_2_9731, f64::NAN);
            self.f_hl_618_0((x_2_9733 + 1), (Y_3_9729 - 1), 13, &self.f_hz_963(&Arr::of(vec![200.0, 96.0, 92.0]), (0.25 + (f_6831 * 0.45)), &G_6830), f64::NAN);
            self.f_rect_617((x_2_9733 + 4), ((Y_3_9729 - 4) as f64), 6, 2.0, &self.f_hz_963(&Arr::of(vec![244.0, 240.0, 240.0]), (0.2 + (f_6831 * 0.5)), &G_6830), f64::NAN);
            self.f_rect_617((x_2_9733 + 6), ((Y_3_9729 - 7) as f64), 2, 3.0, &self.f_hz_963(&Arr::of(vec![224.0, 120.0, 88.0]), (0.2 + (f_6831 * 0.5)), &G_6830), f64::NAN);
            self.f_vl_619_0((x_2_9733 + 12), (Y_3_9729 - 6), 4, &c_2_9731, f64::NAN);
            if ((G_6830.du_.get() + G_6830.ni_.get()) > 0.3) {
                self.f_px_616_3((x_2_9733 + 5), (Y_3_9729 - 3), [255.0, 232.0, 144.0], f64::NAN);
                self.f_px_616_3((x_2_9733 + 8), (Y_3_9729 - 3), [255.0, 232.0, 144.0], f64::NAN);
                self.f_px_616_3((x_2_9733 + 12), (Y_3_9729 - 7), [255.0, 176.0, 96.0], f64::NAN);
            }
            i_3_9744 = 0;;
            'l3: while (i_3_9744 < 9) {
                self.f_gp_906_0(((((x_2_9733 + 7) as f64) + ((i_3_9744 as f64) * 1.7)) + (G_6830.g_.r().get(20) * (i_3_9744 as f64))), ((((Y_3_9729 - 8) as f64) - ((i_3_9744 as f64) * 0.55)) - ((if ((i_3_9744 % 3) == 1) { 1 } else { 0 }) as f64)), (3 - (i32i(i_3_9744) & i32i(1))), (if (i_3_9744 < 6) { 2 } else { 1 }), &self.f_mix_4(&G_6830.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), (0.5 - ((i_3_9744 as f64) * 0.05)));
                i_3_9744 = i_3_9744 + 1;
            }
        }
        X_2_9727 = 51;;
        Y_4_9730 = i64f(m::round(((self.g_HY_6290.get() + (G_6830.g_.r().get(1) * 0.55)) + (m::sin((self.g_TT_6294.get() * 1.1)) * (0.4 + (G_6830.g_.r().get(20) * 0.8))))));;
        a_4_9739 = i64f(m::round((m::sin(((self.g_TT_6294.get() * 1.1) + 0.8)) * (0.4 + (G_6830.g_.r().get(20) * 0.8)))));;
        if ((Y_4_9730 as f64) > (l_g_SF_6288.get(X_2_9727) + 1.0)) {
            Y_4_9730 = (i64f(m::round(l_g_SF_6288.get(X_2_9727))) + 1);;
        }
        c_3_9732 = self.f_hz_963(&Arr::of(vec![236.0, 84.0, 80.0]), (f_6831 * 0.6), &G_6830);;
        self.f_rect_617((X_2_9727 - 2), ((Y_4_9730 - 1) as f64), 6, 2.0, &c_3_9732, f64::NAN);
        self.f_rect_617((X_2_9727 - 1), ((Y_4_9730 - 3) as f64), 4, 2.0, &c_3_9732, f64::NAN);
        self.f_hl_618_0(((X_2_9727 - 1) + (if (a_4_9739 > 0) { 1 } else { 0 })), (Y_4_9730 - 4), (if (a_4_9739 != 0) { 3 } else { 4 }), &self.f_hz_963(&Arr::of(vec![255.0, 244.0, 236.0]), (f_6831 * 0.6), &G_6830), f64::NAN);
        self.f_rect_617((X_2_9727 + a_4_9739), ((Y_4_9730 - 6) as f64), 2, 2.0, &c_3_9732, f64::NAN);
        q_4_9742 = (self.f_es_985_1(Sym(155), (if (tr(G_6830.tn_.get()) || re_test("[FRDES]", &self.st.str(G_6830.page_.get()))) { 1 } else { 0 }), f64::NAN) * m::sq(m::max(0.0, m::sin((self.g_TT_6294.get() * 1.4)))));;
        self.f_rect_617((X_2_9727 + a_4_9739), ((Y_4_9730 - 7) as f64), 2, 1.0, &self.f_mix_4(&self.f_hz_963(&Arr::of(vec![160.0, 72.0, 88.0]), (f_6831 * 0.6), &G_6830), &Arr::of(vec![255.0, 240.0, 160.0]), q_4_9742), f64::NAN);
        self.f_lite_913_0(((X_2_9727 + a_4_9739) + 1), (Y_4_9730 - 7), 8, 6, (q_4_9742 * 0.5), 1, 0.7, 0.35);
    }

    fn f_P_915(&self, x_6497: f64, y_6498: f64, m_6499: i64, A_6484: &Ta<u8>) {
        if ((((x_6497 >= 0.0) && (x_6497 < 128.0)) && (y_6498 >= 0.0)) && (y_6498 < 64.0)) {
            A_6484.setif(((y_6498 * 128.0) + x_6497), m_6499);;
        }
    }

    fn f_B_916(&self, x_6500: f64, y_6501: f64, w_6502: f64, h_6503: i64, m_6504: i64, A_6484: &Ta<u8>) {
        let mut j_6505: i64 = 0;
        let mut i_6506: i64 = 0;
        j_6505 = 0;
        'l1: while (j_6505 < h_6503) {
            i_6506 = 0;
            'l2: while ((i_6506 as f64) < w_6502) {
                self.f_P_915((x_6500 + (i_6506 as f64)), (y_6501 + (j_6505 as f64)), m_6504, &A_6484);
                i_6506 = i_6506 + 1;
            }
            j_6505 = j_6505 + 1;
        }
    }

    fn f_hyp_903_2(&self, a_6388: i64, b_6389: i64) -> f64 {
        return m::sqrt((((a_6388 * a_6388) + (b_6389 * b_6389)) as f64));
    }

    fn f_under_914(&self) -> Ta<u8> {
        let mut A_6484: Ta<u8> = <Ta<u8>>::u();
        let mut x_6485: i64 = 0;
        let mut y_6486: i64 = 0;
        let mut h_6487: i64 = 0;
        let mut i_6488: i64 = 0;
        let mut q_6489: f64 = f64::NAN;
        let mut dx_6492: i64 = 0;
        let mut dy_6493: i64 = 0;
        let mut d_6494: f64 = f64::NAN;
        let mut rw_6495: i64 = 0;
        let mut m_6496: i64 = 0;
        let mut x_2_9574: i64 = 0;
        let mut x_3_9575: i64 = 0;
        let mut h_3_9577: i64 = 0;
        let mut y_3_9579: i64 = 0;
        let mut y_4_9580: i64 = 0;
        if self.g_UND_6305.get().some() {
            return self.g_UND_6305.get();
        }
        A_6484 = Ta::<u8>::new(((128 * 64) as f64));
        x_6485 = 38;;
        'l1: while (x_6485 < 110) {
            h_6487 = i64f(m::round((((46.0 - (5.0 * m::exp((-(m::sq((((x_6485 - 60) as f64) / 9.0))))))) - (3.0 * self.f_vn_904(((x_6485 as f64) / 6.0), 1.0, 4))) + ((if (x_6485 > 72) { 2 } else { 0 }) as f64))));;
            y_6486 = h_6487;;
            'l2: while (y_6486 < 64) {
                self.f_P_915((x_6485 as f64), (y_6486 as f64), 1, &A_6484);
                y_6486 = y_6486 + 1;
            }
            x_6485 = x_6485 + 1;
        }
        (Arr::<[f64; 3]>::of(vec![[45.0, 41.0, 2.0], [50.0, 39.0, 2.0], [56.0, 37.0, 3.0], [62.0, 43.0, 3.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut z_6507: [f64; 3] = b0_; let mut k_6508: i64 = b1_;         self.f_B_916(z_6507[0], z_6507[1], z_6507[2], 20, 2, &A_6484);
        if (k_6508 < 3) {
            self.f_B_916((z_6507[0] - 1.0), (z_6507[1] - 1.0), (z_6507[2] + 2.0), 2, 2, &A_6484);
        }
 });
        self.f_B_916(49.0, 37.0, 11.0, 1, 2, &A_6484);
        y_3_9579 = 35;;
        'l3: while (y_3_9579 < 60) {
            x_2_9574 = (83 - 15);;
            'l4: while (x_2_9574 <= (83 + 15)) {
                'c4: {
                    dx_6492 = (x_2_9574 - 83);
                    dy_6493 = (y_3_9579 - 47);
                    d_6494 = (if (dy_6493 < 0) { self.f_hyp_903_2(dx_6492, dy_6493) } else { (dx_6492.abs() as f64) });
                    rw_6495 = (i32i((y_3_9579 - 35)) >> (2 & 31));
                    if (d_6494 < 8.6) {
                        break 'c4;
                    }
                    if (d_6494 < 11.6) {
                        q_6489 = (if (dy_6493 < 0) { ((m::atan2(((-dy_6493) as f64), (dx_6492 as f64)) * 10.2) / 4.0) } else { ((((y_3_9579 - 47) as f64) / 4.0) + 9.0) });;
                        m_6496 = (if (d_6494 < 9.6) { 8 } else { (if ((q_6489 - (i64f(m::floor(q_6489)) as f64)) < 0.24) { 8 } else { (if (dx_6492 < 0) { 6 } else { 7 }) }) });;
                    } else {
                        m_6496 = (if ((((y_3_9579 - 35) % 4) == 3) || ((((x_2_9574 + (rw_6495 * 3)) + 60) % 7) == 0)) { 8 } else { (if (((y_3_9579 - 35) % 4) == 0) { 6 } else { (if (self.f_hsh_902_1((i64f(m::floor(((((x_2_9574 + (rw_6495 * 3)) + 60) as f64) / 7.0))) + (rw_6495 * 9))) > 0.6) { 6 } else { 7 }) }) });;
                        if (dx_6492 > 11) {
                            m_6496 = (if (m_6496 == 6) { 7 } else { 8 });;
                        }
                    }
                    if ((dx_6492 > 13) && (y_3_9579 < 41)) {
                        break 'c4;
                    }
                    self.f_P_915((x_2_9574 as f64), (y_3_9579 as f64), m_6496, &A_6484);
                }
                x_2_9574 = x_2_9574 + 1;
            }
            y_3_9579 = y_3_9579 + 1;
        }
        self.f_B_916(((83 - 17) as f64), 32.0, 30.0, 1, 6, &A_6484);
        self.f_B_916(((83 - 17) as f64), 33.0, 29.0, 1, 7, &A_6484);
        self.f_B_916(((83 - 16) as f64), 34.0, 27.0, 1, 8, &A_6484);
        self.f_B_916(((83 - 12) as f64), 30.0, 15.0, 2, 7, &A_6484);
        self.f_B_916(((83 - 12) as f64), 30.0, 14.0, 1, 6, &A_6484);
        self.f_B_916(((83 - 8) as f64), 28.0, 8.0, 2, 7, &A_6484);
        self.f_B_916(((83 - 8) as f64), 28.0, 7.0, 1, 6, &A_6484);
        self.f_P_915(((83 + 13) as f64), 38.0, 6, &A_6484);
        self.f_P_915(((83 + 2) as f64), 31.0, 8, &A_6484);
        (Arr::<[f64; 3]>::of(vec![[-15.0, 35.0, 4.0], [-14.0, 35.0, 6.0], [-6.0, 35.0, 3.0], [4.0, 35.0, 3.0], [5.0, 35.0, 5.0], [9.0, 35.0, 3.0], [-3.0, 30.0, 2.0], [12.0, 42.0, 4.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut z_6509: [f64; 3] = b0_;         i_6488 = 0;;
        'l5: while ((i_6488 as f64) < z_6509[2]) {
            self.f_P_915((83.0 + z_6509[0]), (z_6509[1] + (i_6488 as f64)), 10, &A_6484);
            i_6488 = i_6488 + 1;
        }
 });
        x_3_9575 = 38;;
        'l6: while (x_3_9575 < 110) {
            h_3_9577 = i64f(m::round(((56.4 + (1.3 * m::sin((((x_3_9575 as f64) * 0.1) + 1.2)))) + (0.7 * m::sin(((x_3_9575 as f64) * 0.23))))));;
            y_4_9580 = h_3_9577;;
            'l7: while (y_4_9580 < 64) {
                self.f_P_915((x_3_9575 as f64), (y_4_9580 as f64), (if (y_4_9580 == h_3_9577) { 3 } else { (if ((((y_4_9580 - h_3_9577) + i64f(m::round((m::sin(((x_3_9575 as f64) * 0.3)) * 0.8)))) % 3) == 2) { 5 } else { 4 }) }), &A_6484);
                y_4_9580 = y_4_9580 + 1;
            }
            x_3_9575 = x_3_9575 + 1;
        }
        self.f_B_916(62.0, 54.0, 6.0, 4, 7, &A_6484);
        self.f_B_916(62.0, 54.0, 6.0, 1, 6, &A_6484);
        self.f_B_916(62.0, 57.0, 6.0, 1, 8, &A_6484);
        self.f_B_916(66.0, 55.0, 2.0, 3, 8, &A_6484);
        self.f_B_916(98.0, 52.0, 6.0, 4, 7, &A_6484);
        self.f_B_916(98.0, 52.0, 5.0, 1, 6, &A_6484);
        self.f_B_916(102.0, 53.0, 2.0, 4, 8, &A_6484);
        return { let a_ = A_6484.clone(); self.g_UND_6305.set(a_.clone()); a_ };
    }

    fn f_seaFill_919(&self, G_6510: &R<S10>) {
        let l_g_HZ_6307 = self.g_HZ_6307.sl();
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let l_g_SN_6298 = self.g_SN_6298.sl();
        let mut U_6511: Ta<u8> = <Ta<u8>>::u();
        let mut f_6512: Ta<u8> = <Ta<u8>>::u();
        let mut L_6513: Ta<f32> = <Ta<f32>>::u();
        let mut y_6514: i64 = 0;
        let mut x_6515: f64 = f64::NAN;
        let mut i_6516: i64 = 0;
        let mut q_6517: Arr<f64> = <Arr<f64>>::u();
        let mut d_6518: f64 = f64::NAN;
        let mut m_6519: i64 = 0;
        let mut k_6520: f64 = f64::NAN;
        let mut W0_6521: Arr<f64> = <Arr<f64>>::u();
        let mut W1_6522: Arr<f64> = <Arr<f64>>::u();
        let mut FA_6523: Arr<f64> = <Arr<f64>>::u();
        let mut S1_6524: Arr<f64> = <Arr<f64>>::u();
        let mut fogA_6525: f64 = f64::NAN;
        let mut cal_6526: f64 = f64::NAN;
        let mut ta_6527: i64 = 0;
        let mut up_6528: f64 = f64::NAN;
        let mut c0_6529: f64 = f64::NAN;
        let mut c1_6530: f64 = f64::NAN;
        let mut c2_6531: f64 = f64::NAN;
        let mut fl_6532: f64 = f64::NAN;
        let mut y_2_9589: i64 = 0;
        let mut y_3_9590: i64 = 0;
        let mut d_2_9591: f64 = f64::NAN;
        let mut d_3_9592: f64 = f64::NAN;
        let mut d_5_9594: f64 = f64::NAN;
        let mut d_6_9595: f64 = f64::NAN;
        let mut d_7_9596: f64 = f64::NAN;
        let mut d_8_9597: f64 = f64::NAN;
        let mut i_3_9599: i64 = 0;
        let mut i_4_9600: f64 = f64::NAN;
        let mut m_2_9601: i64 = 0;
        let mut q_3_9603: i64 = 0;
        let mut q_4_9604: f64 = f64::NAN;
        let mut q_5_9605: i64 = 0;
        let mut q_6_9606: f64 = f64::NAN;
        let mut q_7_9607: f64 = f64::NAN;
        let mut q_8_9608: f64 = f64::NAN;
        let mut q_9_9609: f64 = f64::NAN;
        U_6511 = self.f_under_914();
        f_6512 = self.g_fb_5.clone();
        L_6513 = self.g_LUT_6306.clone();
        W0_6521 = G_6510.w0_.get();
        W1_6522 = G_6510.w1_.get();
        FA_6523 = G_6510.fa_.get();
        S1_6524 = G_6510.s1_.get();
        fogA_6525 = G_6510.g_.r().get(12);
        cal_6526 = G_6510.cal_.get();
        ta_6527 = (i32f((self.g_TT_6294.get() * 9.0)) | i32i(0));
        up_6528 = ((0.32 * (1.0 - (fogA_6525 * 0.5))) + (G_6510.ni_.get() * 0.1));
        c0_6529 = G_6510.skin_.r().get(0);
        c1_6530 = G_6510.skin_.r().get(1);
        c2_6531 = G_6510.skin_.r().get(2);
        fl_6532 = (G_6510.fl_.get() * 60.0);
        y_6514 = 0;;
        'l1: while (y_6514 < 64) {
            d_6518 = self.f_clamp_2_0((((y_6514 - 1) as f64) / 40.0), 0, 1);;
            d_2_9591 = (1.0 - ((1.0 - d_6518) * (1.0 - d_6518)));;
            d_3_9592 = ((i64f(m::floor((d_2_9591 * 16.0))) as f64) / 16.0);;
            i_6516 = 0;;
            'l2: while (i_6516 < 3) {
                L_6513.set(((y_6514 * 3) + i_6516), m::min(255.0, ((W0_6521.get(i_6516) + ((W1_6522.get(i_6516) - W0_6521.get(i_6516)) * d_3_9592)) + ((fl_6532 * (if (i_6516 == 2) { 1.0 } else { 0.7 })) * (1.0 - ((y_6514 as f64) / 90.0))))));;
                i_6516 = i_6516 + 1;
            }
            y_6514 = y_6514 + 1;
        }
        m_6519 = 1;;
        'l3: while (m_6519 < 12) {
            q_6517 = G_6510.mc_.r().get(m_6519);;
            y_2_9589 = 0;;
            'l4: while (y_2_9589 < 64) {
                d_5_9594 = self.f_clamp_2_0(((((y_2_9589 as f64) - self.g_WL_6291.get()) - 2.0) / 40.0), 0, 1);;
                d_6_9595 = (1.0 - ((1.0 - d_5_9594) * (1.0 - d_5_9594)));;
                d_7_9596 = ((i64f(m::floor((d_6_9595 * 16.0))) as f64) / 16.0);;
                k_6520 = l_g_HZ_6307.get(m_6519);;
                i_3_9599 = 0;;
                'l5: while (i_3_9599 < 3) {
                    L_6513.set(((((m_6519 * 64) + y_2_9589) * 3) + i_3_9599), m::min(255.0, ((q_6517.get(i_3_9599) * (1.0 - k_6520)) + (((W0_6521.get(i_3_9599) + ((W1_6522.get(i_3_9599) - W0_6521.get(i_3_9599)) * d_7_9596)) + (fl_6532 * 0.8)) * k_6520))));;
                    i_3_9599 = i_3_9599 + 1;
                }
                y_2_9589 = y_2_9589 + 1;
            }
            m_6519 = m_6519 + 1;
        }
        y_3_9590 = 0;;
        'l6: while (y_3_9590 < 62) {
            x_6515 = self.g_SPA_6292.get(y_3_9590);; i_4_9600 = ((((y_3_9590 * 128) as f64) + x_6515) * 3.0);;
            'l7: while (x_6515 < self.g_SPB_6293.get(y_3_9590)) {
                'c7: {
                    d_8_9597 = ((y_3_9590 as f64) - l_g_SF_6288.getf(x_6515));;
                    if (d_8_9597 >= 0.0) {
                        m_2_9601 = U_6511.getif((((y_3_9590 * 128) as f64) + x_6515));;
                        if (m_2_9601 != 0) {
                            q_3_9603 = (((m_2_9601 * 64) + y_3_9590) * 3);;
                            f_6512.setf(i_4_9600, L_6513.get(q_3_9603));;
                            f_6512.setf((i_4_9600 + 1.0), L_6513.get((q_3_9603 + 1)));;
                            f_6512.setf((i_4_9600 + 2.0), L_6513.get((q_3_9603 + 2)));;
                            if ((cal_6526 > 0.03) && ((((m_2_9601 == 3) || (m_2_9601 == 4)) || (m_2_9601 == 6)) || (m_2_9601 == 7))) {
                                q_4_9604 = (l_g_SN_6298.get((i32f((((x_6515 * 5.0) + ((y_3_9590 * 3) as f64)) + (ta_6527 as f64))) & i32i(63))) + l_g_SN_6298.get((i32f(((((x_6515 * 3.0) - ((y_3_9590 * 7) as f64)) - (ta_6527 as f64)) + 640.0)) & i32i(63))));;
                                if ((q_4_9604 > (-0.35)) && (q_4_9604 < 0.35)) {
                                    f_6512.setf(i_4_9600, m::min(255.0, ((f_6512.getif(i_4_9600) as f64) + (70.0 * cal_6526))));;
                                    f_6512.setf((i_4_9600 + 1.0), m::min(255.0, ((f_6512.getif((i_4_9600 + 1.0)) as f64) + (70.0 * cal_6526))));;
                                    f_6512.setf((i_4_9600 + 2.0), m::min(255.0, ((f_6512.getif((i_4_9600 + 2.0)) as f64) + (50.0 * cal_6526))));;
                                }
                            }
                        } else {
                            q_5_9605 = ((i32f(d_8_9597) | i32i(0)) * 3);;
                            f_6512.setf(i_4_9600, L_6513.get(q_5_9605));;
                            f_6512.setf((i_4_9600 + 1.0), L_6513.get((q_5_9605 + 1)));;
                            f_6512.setf((i_4_9600 + 2.0), L_6513.get((q_5_9605 + 2)));;
                        }
                        if (d_8_9597 < 8.0) {
                            q_6_9606 = (l_g_SN_6298.get((i32f((((x_6515 * 3.0) + (((i32f(d_8_9597) | i32i(0)) * 23) as f64)) + ((i32i(ta_6527) >> (1 & 31)) as f64))) & i32i(63))) + (l_g_SN_6298.get((i32f(((((x_6515 * 7.0) - (((i32f(d_8_9597) | i32i(0)) * 11) as f64)) - (ta_6527 as f64)) + 6400.0)) & i32i(63))) * 0.7));;
                            q_7_9607 = (((if (d_8_9597 < 2.0) { 0.5 } else { (if (q_6_9606 > 0.45) { 0.9 } else { 0.0 }) }) * up_6528) * (1.0 - (d_8_9597 / 9.0)));;
                            if (q_7_9607 > 0.01) {
                                { let t0 = i_4_9600; let t1 = f_6512.getif(t0); let t2 = ((t1 as f64) + ((c0_6529 - (f_6512.getif(i_4_9600) as f64)) * q_7_9607)); f_6512.setf(t0, t2);  };
                                { let t3 = (i_4_9600 + 1.0); let t4 = f_6512.getif(t3); let t5 = ((t4 as f64) + ((c1_6530 - (f_6512.getif((i_4_9600 + 1.0)) as f64)) * q_7_9607)); f_6512.setf(t3, t5);  };
                                { let t6 = (i_4_9600 + 2.0); let t7 = f_6512.getif(t6); let t8 = ((t7 as f64) + ((c2_6531 - (f_6512.getif((i_4_9600 + 2.0)) as f64)) * q_7_9607)); f_6512.setf(t6, t8);  };
                            }
                        }
                        break 'c7;
                    }
                    q_8_9608 = (((y_3_9590 as f64) - self.g_HY_6290.get()) - (self.g_RL_6289.get() * (x_6515 - 74.0)));;
                    if (q_8_9608 >= 0.0) {
                        q_9_9609 = ((0.4 * self.f_clamp_2_0((1.0 - (q_8_9608 / 3.0)), 0, 1)) + (fogA_6525 * 0.45));;
                        f_6512.setf(i_4_9600, (FA_6523.get(0) + ((S1_6524.get(0) - FA_6523.get(0)) * q_9_9609)));;
                        f_6512.setf((i_4_9600 + 1.0), (FA_6523.get(1) + ((S1_6524.get(1) - FA_6523.get(1)) * q_9_9609)));;
                        f_6512.setf((i_4_9600 + 2.0), (FA_6523.get(2) + ((S1_6524.get(2) - FA_6523.get(2)) * q_9_9609)));;
                    }
                }
                x_6515 = x_6515 + 1.0; i_4_9600 = (i_4_9600 + 3.0);;
            }
            y_3_9590 = y_3_9590 + 1;
        }
    }

    fn f_lerp_3_1(&self, a_321: i64, b_322: i64, t_323: f64) -> f64 {
        return ((a_321 as f64) + (((b_322 - a_321) as f64) * t_323));
    }

    fn f_sunPath_994(&self, G_7097: &R<S10>) {
        let mut q_7098: f64 = f64::NAN;
        let mut y_7099: i64 = 0;
        let mut i_7100: i64 = 0;
        let mut w_7101: f64 = f64::NAN;
        let mut x_7102: f64 = f64::NAN;
        let mut c_7103: Arr<f64> = <Arr<f64>>::u();
        q_7098 = (G_7097.g_.r().get(5) * (G_7097.du_.get() + (0.7 * G_7097.ni_.get())));
        if (q_7098 < 0.05) {
            return;
        }
        x_7102 = self.f_lerp_3_1(80, 64, G_7097.du_.get());;
        c_7103 = self.f_mix_4(&Arr::of(vec![255.0, 244.0, 192.0]), &Arr::of(vec![220.0, 232.0, 255.0]), G_7097.ni_.get());
        y_7099 = (i64f(m::round(self.g_HY_6290.get())) + 1);;
        'l1: while ((y_7099 as f64) < (self.g_WL_6291.get() + 1.0)) {
            i_7100 = 0;;
            'l2: while (i_7100 < 4) {
                w_7101 = ((2.0 + (((y_7099 as f64) - self.g_HY_6290.get()) * 1.1)) + (m::sin((((self.g_TT_6294.get() * 1.7) + ((y_7099 * 2) as f64)) + (i_7100 as f64))) * 1.5));;
                self.f_hl_618_0(i64f(m::round((((x_7102 + (((i_7100 as f64) - 1.5) * (2.0 + (((y_7099 as f64) - self.g_HY_6290.get()) * 1.3)))) + (m::sin(((((y_7099 as f64) * 2.9) + (self.g_TT_6294.get() * 1.1)) + ((i_7100 * 2) as f64))) * 2.0)) - (w_7101 / 2.0)))), y_7099, 1.max(i64f(m::round(w_7101))), &c_7103, (q_7098 * (0.5 - (0.1 * m::abs(((i_7100 as f64) - 1.5))))));
                i_7100 = i_7100 + 1;
            }
            y_7099 = y_7099 + 1;
        }
    }

    fn f_mist_995(&self, G_7104: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut g_7105: f64 = f64::NAN;
        let mut x_7106: i64 = 0;
        let mut y_7107: i64 = 0;
        let mut q_7108: f64 = f64::NAN;
        g_7105 = G_7104.g_.r().get(12);
        if (g_7105 < 0.03) {
            return;
        }
        y_7107 = 0.max(i64f(m::round((self.g_HY_6290.get() - 14.0))));;
        'l1: while ((y_7107 as f64) < (self.g_WL_6291.get() + 2.0)) {
            x_7106 = 40;;
            'l2: while (x_7106 < 109) {
                q_7108 = (g_7105 * ((0.36 + (0.34 * m::sin(((((x_7106 as f64) * 0.07) + ((y_7107 as f64) * 0.35)) + (self.g_TT_6294.get() * 0.3))))) - (0.028 * m::abs(((y_7107 as f64) - self.g_HY_6290.get())))));;
                if ((q_7108 > 0.02) && ((y_7107 as f64) < l_g_SF_6288.get(x_7106))) {
                    self.f_rect_617(x_7106, (y_7107 as f64), 3, 1.0, &G_7104.s1_.get(), q_7108);
                }
                x_7106 = (x_7106 + 3);;
            }
            y_7107 = y_7107 + 1;
        }
    }

    fn f_pals_946(&self, G_6700: &R<S10>, a_6701: &Arr<f64>, b_6702: &Arr<f64>, m_6703: &Arr<f64>, e_6704: &Arr<f64>, d_6705: &Arr<f64>, far_6706: f64) -> Arr<Arr<f64>> {
        return Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), (G_6700.U_.get().f())(self, &a_6701.clone(), far_6706), (G_6700.U_.get().f())(self, &b_6702.clone(), far_6706), (G_6700.U_.get().f())(self, &m_6703.clone(), far_6706), (G_6700.U_.get().f())(self, &e_6704.clone(), far_6706), (G_6700.U_.get().f())(self, &d_6705.clone(), far_6706)]);
    }

    fn f_swim_942(&self, D_6639: &R<S36>, X_6640: f64, Y_6641: f64, an_6642: f64, f_6643: f64, ph_6644: f64, am_6645: i64, pa_6646: &Arr<Arr<f64>>, pw_6647: &Arr<Arr<f64>>, sz_6648: f64) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut ff_6649: f64 = f64::NAN;
        let mut sg_6650: i64 = 0;
        let mut ca_6651: f64 = f64::NAN;
        let mut sa_6652: f64 = f64::NAN;
        let mut hx_6653: f64 = f64::NAN;
        let mut hy_6654: f64 = f64::NAN;
        let mut xa_6655: i64 = 0;
        let mut xb_6656: i64 = 0;
        let mut ya_6657: i64 = 0;
        let mut yb_6658: i64 = 0;
        let mut x_6659: i64 = 0;
        let mut y_6660: i64 = 0;
        let mut dx_6661: f64 = f64::NAN;
        let mut dy_6662: f64 = f64::NAN;
        let mut u_6663: f64 = f64::NAN;
        let mut v_6664: f64 = f64::NAN;
        let mut i_6665: i64 = 0;
        let mut q_6666: f64 = f64::NAN;
        let mut c_6667: i64 = 0;
        let mut F_6668: Ta<u8> = <Ta<u8>>::u();
        let mut bn_6669: f64 = f64::NAN;
        let mut L_6670: f64 = f64::NAN;
        let mut w_6671: f64 = f64::NAN;
        let mut h_6672: f64 = f64::NAN;
        let mut A_6673: Ta<u8> = <Ta<u8>>::u();
        let mut H2_6674: f64 = f64::NAN;
        let mut sz_2_9645: f64 = f64::NAN;
        let mut u_2_9650: i64 = 0;
        let mut v_2_9652: i64 = 0;
        let mut c_3_9656: Arr<f64> = <Arr<f64>>::u();
        sz_2_9645 = { let t0 = sz_6648; if tr(t0) { t0 } else { 1.0 } };;
        ff_6649 = (m::max(0.34, m::abs(f_6643)) * sz_2_9645);
        sg_6650 = (if (f_6643 < 0.0) { (-1) } else { 1 });
        ca_6651 = m::cos(an_6642);
        sa_6652 = m::sin(an_6642);
        hx_6653 = ((m::abs((D_6639.L_.get() * ca_6651)) + m::abs((D_6639.H_.get() * sa_6652))) * sz_2_9645);
        hy_6654 = (((m::abs((D_6639.L_.get() * sa_6652)) + m::abs((D_6639.H_.get() * ca_6651))) * sz_2_9645) + ((am_6645.abs() as f64) * 1.2));
        xa_6655 = 39.max(i64f(m::floor((X_6640 - hx_6653))));
        xb_6656 = 108.min(i64f(m::ceil((X_6640 + hx_6653))));
        ya_6657 = 0.max(i64f(m::floor((Y_6641 - hy_6654))));
        yb_6658 = 61.min(i64f(m::ceil((Y_6641 + hy_6654))));
        F_6668 = self.g_fb_5.clone();
        bn_6669 = ((am_6645 as f64) * m::sin(ph_6644));
        L_6670 = D_6639.L_.get();
        w_6671 = D_6639.w_.get();
        h_6672 = D_6639.h_.get();
        A_6673 = D_6639.a_.get();
        H2_6674 = D_6639.H_.get();
        y_6660 = ya_6657;;
        'l1: while (y_6660 <= yb_6658) {
            x_6659 = xa_6655;; i_6665 = (((y_6660 * 128) + xa_6655) * 3);;
            'l2: while (x_6659 <= xb_6656) {
                'c2: {
                    dx_6661 = (((((x_6659 as f64) + 0.5) - X_6640) * (sg_6650 as f64)) / ff_6649);;
                    dy_6662 = ((((y_6660 as f64) + 0.5) - Y_6641) / sz_2_9645);;
                    u_6663 = ((dx_6661 * ca_6651) - (dy_6662 * sa_6652));;
                    v_6664 = ((dx_6661 * sa_6652) + (dy_6662 * ca_6651));;
                    if (u_6663 < 2.0) {
                        q_6666 = ((2.0 - u_6663) / L_6670);;
                        v_6664 = (v_6664 - ((bn_6669 * q_6666) * q_6666));;
                    }
                    u_2_9650 = (i32f(((u_6663 + L_6670) * 2.0)) | i32i(0));;
                    v_2_9652 = (i32f(((v_6664 + H2_6674) * 2.0)) | i32i(0));;
                    if ((((u_2_9650 < 0) || (v_2_9652 < 0)) || ((u_2_9650 as f64) >= w_6671)) || ((v_2_9652 as f64) >= h_6672)) {
                        break 'c2;
                    }
                    c_6667 = A_6673.getif((((v_2_9652 as f64) * w_6671) + (u_2_9650 as f64)));;
                    if !(c_6667 != 0) {
                        break 'c2;
                    }
                    c_3_9656 = ((if ((y_6660 as f64) < l_g_SF_6288.get(x_6659)) { pa_6646.clone() } else { pw_6647.clone() })).get(c_6667);;
                    F_6668.set(i_6665, c_3_9656.get(0));;
                    F_6668.set((i_6665 + 1), c_3_9656.get(1));;
                    F_6668.set((i_6665 + 2), c_3_9656.get(2));;
                }
                x_6659 = x_6659 + 1; i_6665 = (i_6665 + 3);;
            }
            y_6660 = y_6660 + 1;
        }
    }

    fn f_whale_947(&self, G_6707: &R<S10>) {
        let mut s_6708: R<S18> = <R<S18>>::u();
        let mut P_6709: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_6710: f64 = f64::NAN;
        let mut q_2_9657: f64 = f64::NAN;
        s_6708 = self.g_ST_6297.r().wh_.get();
        {  let t0 = s_6708.p_.get(); let t1 = (t0 + self.g_DT_6295.get()); s_6708.p_.set(t1);  };
        if (s_6708.p_.get() > s_6708.n_.get()) {
            s_6708.p_.set(0.0);;
            s_6708.d_.set((-s_6708.d_.get()));;
            s_6708.big_.set(((if (G_6707.page_.get() == Sym(72)) { 1 } else { 0 }) as f64));;
            s_6708.n_.set(((if tr(s_6708.big_.get()) { 30 } else { 38 }) as f64));;
        }
        q_6710 = (s_6708.p_.get() / ((if tr(s_6708.big_.get()) { 27 } else { 25 }) as f64));;
        if (q_6710 >= 1.0) {
            return;
        }
        q_2_9657 = ((q_6710 - 0.5) * ((if tr(s_6708.big_.get()) { 150 } else { 100 }) as f64));;
        P_6709 = (if tr(s_6708.big_.get()) { self.f_pals_946(&G_6707, &Arr::of(vec![44.0, 104.0, 136.0]), &Arr::of(vec![108.0, 164.0, 180.0]), &Arr::of(vec![60.0, 120.0, 144.0]), &Arr::of(vec![44.0, 104.0, 136.0]), &Arr::of(vec![36.0, 92.0, 124.0]), 0.3) } else { self.f_pals_946(&G_6707, &Arr::of(vec![60.0, 104.0, 176.0]), &Arr::of(vec![216.0, 236.0, 248.0]), &Arr::of(vec![140.0, 176.0, 216.0]), &Arr::of(vec![44.0, 72.0, 136.0]), &Arr::of(vec![52.0, 96.0, 164.0]), 0.24) });;
        self.f_swim_942(&G_6707.Z_.r().whale_.get(), (74.0 + (q_2_9657 * s_6708.d_.get())), (((if tr(s_6708.big_.get()) { 42 } else { 43 }) as f64) + (1.5 * m::sin((self.g_TT_6294.get() * 0.4)))), (0.05 * m::sin(((self.g_TT_6294.get() * 0.5) + 1.0))), s_6708.d_.get(), (self.g_TT_6294.get() * 1.2), 5, &P_6709, &P_6709, (if tr(s_6708.big_.get()) { 0.95 } else { 0.4 }));
    }

    fn f_gateOver_999(&self, G_7124: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut s_7125: R<S18> = <R<S18>>::u();
        let mut U_7126: Ta<u8> = <Ta<u8>>::u();
        let mut f_7127: Ta<u8> = <Ta<u8>>::u();
        let mut L_7128: Ta<f32> = <Ta<f32>>::u();
        let mut x_7129: f64 = f64::NAN;
        let mut y_7130: i64 = 0;
        let mut m_7131: i64 = 0;
        let mut q_7132: i64 = 0;
        let mut i_7133: f64 = f64::NAN;
        s_7125 = self.g_ST_6297.r().wh_.get();
        U_7126 = self.g_UND_6305.get();
        f_7127 = self.g_fb_5.clone();
        L_7128 = self.g_LUT_6306.clone();
        if ((s_7125.p_.get() > ((if tr(s_7125.big_.get()) { 27 } else { 25 }) as f64)) && (G_7124.g_.r().get(11) < 0.01)) {
            return;
        }
        y_7130 = 28;;
        'l1: while (y_7130 < 62) {
            x_7129 = self.g_SPA_6292.get(y_7130);;
            'l2: while (x_7129 < self.g_SPB_6293.get(y_7130)) {
                'c2: {
                    m_7131 = U_7126.getif((((y_7130 * 128) as f64) + x_7129));;
                    if ((m_7131 < 3) || ((y_7130 as f64) < l_g_SF_6288.getf(x_7129))) {
                        break 'c2;
                    }
                    i_7133 = ((((y_7130 * 128) as f64) + x_7129) * 3.0);;
                    q_7132 = (((m_7131 * 64) + y_7130) * 3);;
                    f_7127.setf(i_7133, L_7128.get(q_7132));;
                    f_7127.setf((i_7133 + 1.0), L_7128.get((q_7132 + 1)));;
                    f_7127.setf((i_7133 + 2.0), L_7128.get((q_7132 + 2)));;
                }
                x_7129 = x_7129 + 1.0;
            }
            y_7130 = y_7130 + 1;
        }
    }

    fn f_lerp_3_2(&self, a_321: i64, b_322: f64, t_323: f64) -> f64 {
        return ((a_321 as f64) + ((b_322 - (a_321 as f64)) * t_323));
    }

    fn f_shafts_920(&self, G_6533: &R<S10>, L_6534: &Arr<[f64; 3]>, a_6535: f64, col_6536: &Arr<f64>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut f_6537: Ta<u8> = <Ta<u8>>::u();
        let mut i_6538: i64 = 0;
        let mut y_6539: i64 = 0;
        let mut x_6540: f64 = f64::NAN;
        let mut xa_6541: i64 = 0;
        let mut xb_6542: f64 = f64::NAN;
        let mut q_6543: f64 = f64::NAN;
        let mut w_6544: f64 = f64::NAN;
        let mut s_6545: [f64; 3] = <[f64; 3]>::u();
        let mut n_6546: i64 = 0;
        let mut q_2_9614: f64 = f64::NAN;
        let mut w_3_9617: f64 = f64::NAN;
        let mut xa_2_9618: f64 = f64::NAN;
        f_6537 = self.g_fb_5.clone();
        n_6546 = L_6534.len();
        i_6538 = 0;;
        'l1: while (i_6538 < n_6546) {
            'c1: {
                s_6545 = L_6534.get(i_6538);;
                if (s_6545[2] < 0.01) {
                    break 'c1;
                }
                y_6539 = 1;;
                'l2: while (y_6539 < 62) {
                    'c2: {
                        q_6543 = ((y_6539 as f64) - self.g_WL_6291.get());;
                        if (q_6543 < -12.0) {
                            break 'c2;
                        }
                        w_6544 = (s_6545[1] + (m::max(0.0, q_6543) * 0.15));;
                        xa_6541 = i64f(m::round((s_6545[0] + (q_6543 * a_6535))));;
                        xb_6542 = m::min(self.g_SPB_6293.get(y_6539), ((xa_6541 + i64f(m::round(w_6544))) as f64));;
                        xa_2_9618 = m::max(self.g_SPA_6292.get(y_6539), (xa_6541 as f64));;
                        q_2_9614 = (s_6545[2] * (1.0 - (m::max(0.0, q_6543) / 42.0)));;
                        if (q_2_9614 <= 0.0) {
                            break 'c2;
                        }
                        x_6540 = xa_2_9618;;
                        'l3: while (x_6540 < xb_6542) {
                            'c3: {
                                if ((y_6539 as f64) < (l_g_SF_6288.getf(x_6540) + 1.0)) {
                                    break 'c3;
                                }
                                w_3_9617 = ((((y_6539 * 128) as f64) + x_6540) * 3.0);;
                                { let t0 = w_3_9617; let t1 = f_6537.getif(t0); let t2 = ((t1 as f64) + ((col_6536.get(0) - (f_6537.getif(w_3_9617) as f64)) * q_2_9614)); f_6537.setf(t0, t2);  };
                                { let t3 = (w_3_9617 + 1.0); let t4 = f_6537.getif(t3); let t5 = ((t4 as f64) + ((col_6536.get(1) - (f_6537.getif((w_3_9617 + 1.0)) as f64)) * q_2_9614)); f_6537.setf(t3, t5);  };
                                { let t6 = (w_3_9617 + 2.0); let t7 = f_6537.getif(t6); let t8 = ((t7 as f64) + ((col_6536.get(2) - (f_6537.getif((w_3_9617 + 2.0)) as f64)) * q_2_9614)); f_6537.setf(t6, t8);  };
                            }
                            x_6540 = x_6540 + 1.0;
                        }
                    }
                    y_6539 = y_6539 + 1;
                }
            }
            i_6538 = i_6538 + 1;
        }
    }

    fn f_rays_996(&self, G_7109: &R<S10>) {
        let mut L_7110: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut i_7111: i64 = 0;
        let mut q_7112: f64 = f64::NAN;
        let mut sa_7113: f64 = f64::NAN;
        let mut ln_7114: f64 = f64::NAN;
        L_7110 = Arr::<[f64; 3]>::of(vec![]);
        ln_7114 = (self.f_lerp_3_0((-0.4), 0.62, G_7109.du_.get()) - (0.1 * G_7109.ni_.get()));
        i_7111 = 0;;
        'l1: while (i_7111 < 5) {
            q_7112 = (self.f_lerp_3_1((60 + (i_7111 * 13)), (40 + (i_7111 * 13)), G_7109.du_.get()) + (2.5 * m::sin(((self.g_TT_6294.get() * 0.23) + ((i_7111 as f64) * 1.7)))));;
            sa_7113 = ((G_7109.g_.r().get(6) * (0.27 + (0.12 * m::sin(((self.g_TT_6294.get() * 0.5) + ((i_7111 * 2) as f64)))))) * (if ((G_7109.ni_.get() > 0.5) && (i_7111 != 2)) { 0.55 } else { 1.0 }));;
            if (G_7109.pw_.get() > 0.02) {
                sa_7113 = (sa_7113 * self.f_lerp_3_2(1, 0.2, G_7109.pw_.get()));;
            }
            let _ = L_7110.push([q_7112, ((4 + ((i_7111 % 2) * 4)) as f64), sa_7113]);
            i_7111 = i_7111 + 1;
        }
        if (G_7109.pw_.get() > 0.02) {
            let _ = L_7110.push([(G_7109.pool_.get() + 6.0), 14.0, ((0.4 * G_7109.pw_.get()) * G_7109.g_.r().get(6))]);
        }
        self.f_shafts_920(&G_7109, &L_7110, ln_7114, &G_7109.shc_.get());
    }

    fn f_beam_921(&self, a_6547: f64, sw_6548: f64) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut f_6549: Ta<u8> = <Ta<u8>>::u();
        let mut x_6550: i64 = 0;
        let mut y_6551: i64 = 0;
        let mut u_6552: i64 = 0;
        let mut hw_6553: f64 = f64::NAN;
        let mut cy_6554: f64 = f64::NAN;
        let mut q_6555: f64 = f64::NAN;
        let mut i_6556: i64 = 0;
        if (a_6547 < 0.02) {
            return;
        }
        f_6549 = self.g_fb_5.clone();
        x_6550 = 39;;
        'l1: while (x_6550 < 109) {
            u_6552 = (110 - x_6550);;
            hw_6553 = (2.0 + ((u_6552 as f64) * 0.24));;
            cy_6554 = (47.0 - ((u_6552 as f64) * (0.12 + sw_6548)));;
            y_6551 = 0.max(i64f(m::round((cy_6554 - hw_6553))));;
            'l2: while ((y_6551 as f64) < m::min(62.0, (cy_6554 + hw_6553))) {
                'c2: {
                    if ((y_6551 as f64) < (l_g_SF_6288.get(x_6550) + 1.0)) {
                        break 'c2;
                    }
                    q_6555 = ((a_6547 * (1.0 - ((u_6552 as f64) / 86.0))) * m::min(1.0, (((hw_6553 - m::abs(((y_6551 as f64) - cy_6554))) * 0.4) + 0.15)));;
                    i_6556 = (((y_6551 * 128) + x_6550) * 3);;
                    f_6549.set(i_6556, m::min(255.0, ((f_6549.geti(i_6556) as f64) + (240.0 * q_6555))));;
                    f_6549.set((i_6556 + 1), m::min(255.0, ((f_6549.geti((i_6556 + 1)) as f64) + (220.0 * q_6555))));;
                    f_6549.set((i_6556 + 2), m::min(255.0, ((f_6549.geti((i_6556 + 2)) as f64) + (150.0 * q_6555))));;
                }
                y_6551 = y_6551 + 1;
            }
            x_6550 = x_6550 + 1;
        }
    }

    fn f_bergMap_965(&self) -> Arr<[f64; 2]> {
        let mut R_6854: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6855: i64 = 0;
        let mut u_6856: f64 = f64::NAN;
        let mut a_6857: f64 = f64::NAN;
        let mut b_6858: f64 = f64::NAN;
        R_6854 = Arr::<[f64; 2]>::of(vec![]);
        x_6855 = 0;;
        'l1: while (x_6855 < 38) {
            u_6856 = ((x_6855 as f64) / 37.0);;
            a_6857 = (if (u_6856 < 0.2) { (u_6856 * 22.0) } else { (if (u_6856 < 0.42) { (5.0 + ((u_6856 - 0.2) * 36.0)) } else { (if (u_6856 < 0.55) { (12.0 - ((u_6856 - 0.42) * 30.0)) } else { (if (u_6856 < 0.8) { (8.0 - ((u_6856 - 0.55) * 10.0)) } else { ((1.0 - u_6856) * 26.0) }) }) }) });;
            b_6858 = ((21.0 * m::pow(m::sin((3.141592653589793 * m::min(1.0, ((u_6856 * 0.92) + 0.05)))), 0.8)) * (0.75 + (0.45 * self.f_vn_904(((x_6855 as f64) / 5.0), 3.0, 21))));;
            let _ = R_6854.clone().push([(1.max(i64f(m::round((a_6857 + (self.f_vn_904(((x_6855 as f64) / 2.5), 5.0, 2) * 1.6))))) as f64), (1.max(i64f(m::round(b_6858))) as f64)]);
            x_6855 = x_6855 + 1;
        }
        return R_6854.clone();
    }

    fn f_floeMap_964(&self, w_6845: i64, up_6846: i64, dn_6847: i64, sd_6848: i64) -> Arr<[f64; 2]> {
        let mut R_6849: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6850: i64 = 0;
        let mut u_6851: f64 = f64::NAN;
        let mut a_6852: f64 = f64::NAN;
        let mut b_6853: f64 = f64::NAN;
        let mut a_2_9746: f64 = f64::NAN;
        R_6849 = Arr::<[f64; 2]>::of(vec![]);
        x_6850 = 0;;
        'l1: while (x_6850 < w_6845) {
            u_6851 = (((x_6850 as f64) + 0.5) / (w_6845 as f64));;
            a_6852 = m::min(1.0, (m::min(u_6851, (1.0 - u_6851)) * 5.0));;
            a_2_9746 = (((up_6846 as f64) * a_6852) * (0.7 + (0.5 * self.f_vn_904(((x_6850 as f64) / 4.0), 1.0, sd_6848))));;
            b_6853 = (((dn_6847 as f64) * m::pow(m::sin((3.141592653589793 * m::min(1.0, ((u_6851 * 0.94) + 0.03)))), 0.6)) * (0.55 + (0.75 * self.f_vn_904(((x_6850 as f64) / 3.4), 2.0, (sd_6848 + 3)))));;
            let _ = R_6849.push([(1.max(i64f(m::round(a_2_9746))) as f64), (1.max(i64f(m::round(b_6853))) as f64)]);
            x_6850 = x_6850 + 1;
        }
        return R_6849.clone();
    }

    fn f_iceBlock_966(&self, G_6859: &R<S10>, R_6860: &Arr<[f64; 2]>, x0_6861: f64, y0_6862: f64, far_6863: f64, tilt_6864: f64) {
        let mut w_6865: i64 = 0;
        let mut x_6866: i64 = 0;
        let mut X_6867: i64 = 0;
        let mut Y_6868: i64 = 0;
        let mut y_6869: i64 = 0;
        let mut a_6870: f64 = f64::NAN;
        let mut b_6871: f64 = f64::NAN;
        let mut sn_6872: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6873: Arr<f64> = <Arr<f64>>::u();
        let mut i1_6874: Arr<f64> = <Arr<f64>>::u();
        let mut i2_6875: Arr<f64> = <Arr<f64>>::u();
        let mut i3_6876: Arr<f64> = <Arr<f64>>::u();
        let mut x0_2_9752: i64 = 0;
        w_6865 = R_6860.len();
        sn_6872 = self.f_mix_4(&(G_6859.T_.get().f())(self, &(Arr::of(vec![255.0, 255.0, 255.0]))), &G_6859.s1_.get(), (far_6863 * 0.5));
        sh_6873 = self.f_mix_4(&(G_6859.T_.get().f())(self, &(Arr::of(vec![176.0, 204.0, 236.0]))), &G_6859.s1_.get(), (far_6863 * 0.4));
        i1_6874 = (G_6859.U_.get().f())(self, &(Arr::of(vec![216.0, 252.0, 255.0])), (0.12 + far_6863));
        i2_6875 = (G_6859.U_.get().f())(self, &(Arr::of(vec![152.0, 228.0, 240.0])), (0.18 + far_6863));
        i3_6876 = (G_6859.U_.get().f())(self, &(Arr::of(vec![100.0, 188.0, 220.0])), (0.24 + far_6863));
        x0_2_9752 = i64f(m::round(x0_6861));;
        x_6866 = 0;;
        'l1: while (x_6866 < w_6865) {
            'c1: {
                X_6867 = (x0_2_9752 + x_6866);;
                if ((X_6867 < 39) || (X_6867 > 108)) {
                    break 'c1;
                }
                Y_6868 = i64f(m::round((y0_6862 + (tilt_6864 * ((x_6866 as f64) - ((w_6865 as f64) / 2.0))))));;
                a_6870 = R_6860.at(x_6866)[0];;
                b_6871 = R_6860.at(x_6866)[1];;
                self.f_rect_617(X_6867, ((Y_6868 as f64) - a_6870), 1, a_6870, &(if (((x_6866 as f64) > ((w_6865 as f64) * 0.6)) && (a_6870 > 3.0)) { sh_6873.clone() } else { sn_6872.clone() }), f64::NAN);
                if (((a_6870 > 3.0) && (x_6866 < (w_6865 - 1))) && (R_6860.at((x_6866 + 1))[0] < (a_6870 - 1.0))) {
                    self.f_rect_617(X_6867, (((Y_6868 as f64) - a_6870) + 2.0), 1, (a_6870 - 2.0), &sh_6873, f64::NAN);
                }
                y_6869 = 1.max(i64f(m::round((b_6871 * 0.28))));;
                self.f_rect_617(X_6867, (Y_6868 as f64), 1, (y_6869 as f64), &i1_6874, f64::NAN);
                self.f_rect_617(X_6867, ((Y_6868 + y_6869) as f64), 1, (1.max(i64f(m::round((b_6871 * 0.42)))) as f64), &(if (((x_6866 + (i32i(y_6869) & i32i(1))) % 11) < 2) { i1_6874.clone() } else { i2_6875.clone() }), f64::NAN);
                self.f_rect_617(X_6867, (((Y_6868 + y_6869) + i64f(m::round((b_6871 * 0.42)))) as f64), 1, m::max(1.0, ((b_6871 - (y_6869 as f64)) - (i64f(m::round((b_6871 * 0.42))) as f64))), &i3_6876, f64::NAN);
            }
            x_6866 = x_6866 + 1;
        }
    }

    fn f_berg_967(&self, G_6877: &R<S10>) {
        let mut v_6878: f64 = f64::NAN;
        v_6878 = G_6877.g_.r().get(11);
        if (v_6878 < 0.01) {
            return;
        }
        if !self.g_FLO_6346.get().some() {
            self.g_FLO_6346.set({ let t0: Arr<[f64; 2]> = self.f_bergMap_965(); let t1: Arr<Arr<[f64; 2]>> = Arr::<Arr<[f64; 2]>>::of(vec![self.f_floeMap_964(24, 3, 7, 1), self.f_floeMap_964(17, 2, 5, 5), self.f_floeMap_964(29, 3, 8, 9)]); R::new(S37 { b_: JC::new(t0), f_: JC::new(t1) }) });;
        }
        self.f_iceBlock_966(&G_6877, &self.g_FLO_6346.r().b_.get(), self.f_lerp_3_2((-4), (47.0 + (7.0 * m::sin(((self.g_TT_6294.get() * 0.05) + 0.4)))), v_6878), ((self.g_WL_6291.get() - 1.0) + (0.6 * m::sin((self.g_TT_6294.get() * 0.4)))), 0.12, 0.0);
    }

    fn f_clamp_2_2(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_kelp_922(&self, G_6557: &R<S10>, z_6558: [f64; 5]) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut X_6559: f64 = f64::NAN;
        let mut Y_6560: f64 = f64::NAN;
        let mut n_6561: f64 = f64::NAN;
        let mut sd_6562: f64 = f64::NAN;
        let mut t_6563: f64 = f64::NAN;
        let mut i_6564: i64 = 0;
        let mut j_6565: i64 = 0;
        let mut w_6566: f64 = f64::NAN;
        let mut Xr_6567: i64 = 0;
        let mut Yr_6568: i64 = 0;
        let mut k_6569: f64 = f64::NAN;
        let mut c1_6570: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6571: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6572: Arr<f64> = <Arr<f64>>::u();
        let mut c4_6573: Arr<f64> = <Arr<f64>>::u();
        let mut l_6574: f64 = f64::NAN;
        let mut bx_6575: i64 = 0;
        let mut by_6576: f64 = f64::NAN;
        let mut L_6577: i64 = 0;
        let mut dr_6578: f64 = f64::NAN;
        let mut w_2_9629: i64 = 0;
        X_6559 = z_6558[0];
        Y_6560 = z_6558[1];
        n_6561 = z_6558[2];
        sd_6562 = z_6558[3];
        t_6563 = self.g_ST_6297.r().kp_.get();
        c1_6570 = (G_6557.U_.get().f())(self, &(Arr::of(vec![44.0, 144.0, 128.0])), (0.04 + z_6558[4]));
        c2_6571 = (G_6557.U_.get().f())(self, &(Arr::of(vec![80.0, 188.0, 128.0])), (0.02 + z_6558[4]));
        c3_6572 = (G_6557.U_.get().f())(self, &(Arr::of(vec![168.0, 224.0, 136.0])), (0.03 + z_6558[4]));
        c4_6573 = (G_6557.U_.get().f())(self, &(Arr::of(vec![56.0, 160.0, 128.0])), (0.05 + z_6558[4]));
        l_6574 = G_6557.lean_.get();
        i_6564 = 0;;
        'l1: while ((i_6564 as f64) < n_6561) {
            'c1: {
                k_6569 = ((i_6564 as f64) / n_6561);;
                w_6566 = ((l_6574 * m::min(1.0, (k_6569 * 1.8))) + ((m::sin((((t_6563 * 0.9) - ((i_6564 as f64) * 0.17)) + sd_6562)) * (0.24 + (m::abs(l_6574) * 0.12))) * m::min(1.0, (k_6569 * 2.5))));;
                X_6559 = (X_6559 + m::sin(w_6566));;
                Y_6560 = (Y_6560 - m::cos(w_6566));;
                Xr_6567 = i64f(m::round(X_6559));;
                Yr_6568 = i64f(m::round(Y_6560));;
                if ((Yr_6568 as f64) < (l_g_SF_6288.get(self.f_clamp_2_2(Xr_6567, 0, 127)) + 2.0)) {
                    break 'l1;
                }
                self.f_rect_617(Xr_6567, (Yr_6568 as f64), 1, 2.0, &c1_6570, f64::NAN);
                if ((((i_6564 % 8) != 2) && ((i_6564 % 8) != 5)) || (i_6564 < 3)) {
                    break 'c1;
                }
                w_2_9629 = (if ((i_6564 % 8) < 4) { 1 } else { (-1) });;
                if (l_6574 > 0.45) {
                    w_2_9629 = 1;;
                }
                if (l_6574 < (-0.45)) {
                    w_2_9629 = (-1);;
                }
                dr_6578 = ((0.95 + (0.4 * m::sin(((((t_6563 * 0.9) - ((i_6564 as f64) * 0.17)) + sd_6562) - 0.9)))) - (m::abs(l_6574) * 0.5));;
                L_6577 = (if (k_6569 < 0.15) { 4 } else { (if (k_6569 > 0.85) { 4 } else { (if ((i_6564 % 8) < 4) { 7 } else { 5 }) }) });;
                bx_6575 = Xr_6567;;
                by_6576 = (Yr_6568 as f64);;
                j_6565 = 1;;
                'l2: while (j_6565 <= L_6577) {
                    bx_6575 = (bx_6575 + w_2_9629);;
                    by_6576 = (by_6576 - (dr_6578 * (1.0 - ((j_6565 as f64) * 0.17))));;
                    self.f_rect_617(bx_6575, (i64f(m::round(by_6576)) as f64), 1, ((if ((j_6565 < 2) || (j_6565 == L_6577)) { 1 } else { 2 }) as f64), &(if (w_2_9629 > 0) { c2_6571.clone() } else { c4_6573.clone() }), f64::NAN);
                    if ((j_6565 > 1) && (j_6565 < 5)) {
                        self.f_px_616_2(bx_6575, i64f(m::round(by_6576)), &(if (w_2_9629 > 0) { c3_6572.clone() } else { c2_6571.clone() }), f64::NAN);
                    }
                    j_6565 = j_6565 + 1;
                }
            }
            i_6564 = i_6564 + 1;
        }
    }

    fn f_glowBands_951(&self, g_6751: f64) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut x_6752: i64 = 0;
        let mut y_6753: i64 = 0;
        let mut i_6754: i64 = 0;
        let mut b_6755: i64 = 0;
        let mut h_6756: f64 = f64::NAN;
        let mut q_6757: f64 = f64::NAN;
        let mut f_6758: Ta<u8> = <Ta<u8>>::u();
        let mut j_6759: f64 = f64::NAN;
        let mut g_2_9676: f64 = f64::NAN;
        let mut j_3_9682: f64 = f64::NAN;
        g_2_9676 = self.f_es_985_0(Sym(156), g_6751, 0.5);;
        if (g_2_9676 < 0.03) {
            return;
        }
        f_6758 = self.g_fb_5.clone();
        b_6755 = 0;;
        'l1: while (b_6755 < 2) {
            x_6752 = 39;;
            'l2: while (x_6752 < 109) {
                h_6756 = ((((if (b_6755 != 0) { 47 } else { 34 }) as f64) + (5.0 * m::sin(((((x_6752 as f64) * 0.07) + (self.g_TT_6294.get() * 0.22)) + ((b_6755 as f64) * 2.4))))) + (2.0 * m::sin(((((x_6752 as f64) * 0.17) - (self.g_TT_6294.get() * 0.35)) + (b_6755 as f64)))));;
                q_6757 = (g_2_9676 * (0.4 + (0.22 * m::sin(((((x_6752 as f64) * 0.13) - (self.g_TT_6294.get() * 0.6)) + ((b_6755 * 2) as f64))))));;
                y_6753 = (i64f(m::round(h_6756)) - 5);;
                'l3: while ((y_6753 as f64) < (h_6756 + 6.0)) {
                    'c3: {
                        if (((y_6753 as f64) < (l_g_SF_6288.get(x_6752) + 2.0)) || (y_6753 > 61)) {
                            break 'c3;
                        }
                        j_6759 = (1.0 - (m::abs(((y_6753 as f64) - h_6756)) / 6.0));;
                        if (j_6759 <= 0.0) {
                            break 'c3;
                        }
                        j_3_9682 = (((if ((i32i(y_6753) & i32i(1)) != 0) { 1.0 } else { 0.8 }) * q_6757) * j_6759);;
                        i_6754 = (((y_6753 * 128) + x_6752) * 3);;
                        { let t0 = i_6754; let t1 = f_6758.geti(t0); let t2 = ((t1 as f64) + (((70 - f_6758.geti(i_6754)) as f64) * j_3_9682)); f_6758.set(t0, t2);  };
                        { let t3 = (i_6754 + 1); let t4 = f_6758.geti(t3); let t5 = ((t4 as f64) + (((250 - f_6758.geti((i_6754 + 1))) as f64) * j_3_9682)); f_6758.set(t3, t5);  };
                        { let t6 = (i_6754 + 2); let t7 = f_6758.geti(t6); let t8 = ((t7 as f64) + (((240 - f_6758.geti((i_6754 + 2))) as f64) * j_3_9682)); f_6758.set(t6, t8);  };
                    }
                    y_6753 = y_6753 + 1;
                }
                x_6752 = x_6752 + 1;
            }
            b_6755 = b_6755 + 1;
        }
    }

    fn f_plankton_950(&self, G_6743: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut g_6744: f64 = f64::NAN;
        let mut i_6745: i64 = 0;
        let mut x_6746: f64 = f64::NAN;
        let mut y_6747: f64 = f64::NAN;
        let mut q_6748: f64 = f64::NAN;
        let mut a_6749: f64 = f64::NAN;
        let mut b_6750: f64 = f64::NAN;
        let mut q_2_9674: f64 = f64::NAN;
        g_6744 = G_6743.gl_.get();
        if (g_6744 < 0.03) {
            return;
        }
        self.f_glowBands_951((g_6744 * (if (G_6743.page_.get() == Sym(69)) { 1.0 } else { (if (((G_6743.page_.get() == Sym(89)) || (G_6743.page_.get() == Sym(82))) || (G_6743.page_.get() == Sym(73))) { 0.7 } else { 0.35 }) })));
        i_6745 = 0;;
        'l1: while (i_6745 < 80) {
            'c1: {
                a_6749 = self.f_hsh_902_0(((i_6745 as f64) * 1.7));;
                b_6750 = self.f_hsh_902_0(((i_6745 as f64) * 4.1));;
                x_6746 = (39.0 + ((((a_6749 * 73.0) + ((self.g_TT_6294.get() * (0.6 + (b_6750 * 0.8))) * (1.0 + (G_6743.g_.r().get(20) * 4.0)))) + (3.0 * m::sin(((self.g_TT_6294.get() * 0.3) + (i_6745 as f64))))) % 73.0));;
                y_6747 = (((self.g_WL_6291.get() + 4.0) + ((b_6750 * b_6750) * (58.0 - self.g_WL_6291.get()))) + (2.5 * m::sin(((self.g_TT_6294.get() * 0.4) + (a_6749 * 9.0)))));;
                if (y_6747 < (l_g_SF_6288.get(i64f(m::floor(x_6746))) + 2.0)) {
                    break 'c1;
                }
                q_6748 = (0.5 + (0.5 * m::sin(((self.g_TT_6294.get() * (0.6 + a_6749)) + ((i_6745 as f64) * 2.1)))));;
                q_2_9674 = (g_6744 * (0.18 + ((0.82 * q_6748) * q_6748)));;
                self.f_gp_906_0(x_6746, y_6747, 1, 1, &(if (a_6749 > 0.7) { Arr::of(vec![192.0, 255.0, 224.0]) } else { Arr::of(vec![88.0, 240.0, 240.0]) }), q_2_9674);
                if (b_6750 > 0.6) {
                    self.f_gp_906_0((x_6746 + 1.0), y_6747, 1, 1, &Arr::of(vec![88.0, 240.0, 240.0]), (q_2_9674 * 0.8));
                    self.f_gp_906_0(x_6746, (y_6747 + 1.0), 2, 1, &Arr::of(vec![88.0, 240.0, 240.0]), (q_2_9674 * 0.6));
                }
            }
            i_6745 = i_6745 + 1;
        }
    }

    fn f_lerp_3_3(&self, a_321: f64, b_322: i64, t_323: f64) -> f64 {
        return (a_321 + (((b_322 as f64) - a_321) * t_323));
    }

    fn f_gp_906_2(&self, x_6400: i64, y_6401: i64, w_6402: i64, h_6403: i64, c_6404: &Arr<f64>, a_6405: f64) {
        self.f_rect_617(x_6400, (y_6401 as f64), w_6402, (h_6403 as f64), &c_6404, a_6405);
    }

    fn f_school_949(&self, G_6720: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut S_6721: [f64; 5] = <[f64; 5]>::u();
        let mut cx_6722: f64 = f64::NAN;
        let mut cy_6723: f64 = f64::NAN;
        let mut ax_6724: f64 = f64::NAN;
        let mut ay_6725: f64 = f64::NAN;
        let mut v_6726: f64 = f64::NAN;
        let mut i_6727: i64 = 0;
        let mut o_6728: [f64; 4] = <[f64; 4]>::u();
        let mut p_6729: f64 = f64::NAN;
        let mut x_6730: f64 = f64::NAN;
        let mut y_6731: f64 = f64::NAN;
        let mut h_6732: f64 = f64::NAN;
        let mut c_6733: i64 = 0;
        let mut tight_6734: f64 = f64::NAN;
        let mut top_6735: f64 = f64::NAN;
        let mut bk_6736: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut be_6737: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut fl_6738: Arr<f64> = <Arr<f64>>::u();
        let mut d_6739: i64 = 0;
        let mut a_6740: f64 = f64::NAN;
        let mut gl_6741: f64 = f64::NAN;
        let mut j_6742: i64 = 0;
        let mut x_2_9660: i64 = 0;
        let mut y_2_9662: i64 = 0;
        S_6721 = self.g_SCH_6280.dg(G_6720.page_.get());
        cx_6722 = self.f_es_985_0(Sym(157), S_6721[0], 0.4);
        cy_6723 = self.f_es_985_0(Sym(158), S_6721[1], 0.4);
        ax_6724 = self.f_es_985_0(Sym(159), S_6721[2], 0.4);
        ay_6725 = self.f_es_985_0(Sym(160), S_6721[3], 0.4);
        v_6726 = self.f_es_985_0(Sym(161), S_6721[4], 0.5);
        tight_6734 = self.f_es_985_0(Sym(162), (if ((G_6720.page_.get() == Sym(70)) || (G_6720.page_.get() == Sym(85))) { 0.55 } else { 1.0 }), 0.4);
        gl_6741 = G_6720.gl_.get();
        { let t0 = self.g_ST_6297.get(); let t1 = t0.sp_.get(); let t2 = (t1 + (self.g_DT_6295.get() * v_6726)); t0.sp_.set(t2);  };
        if (G_6720.pw_.get() > 0.01) {
            cx_6722 = self.f_lerp_3_0(cx_6722, self.f_clamp_2_0(G_6720.pool_.get(), 56, 92), (G_6720.pw_.get() * 0.7));; ax_6724 = self.f_lerp_3_3(ax_6724, 7, (G_6720.pw_.get() * 0.8));;
        }
        bk_6736 = Arr::<Arr<f64>>::of(vec![(G_6720.U_.get().f())(self, &(Arr::of(vec![92.0, 148.0, 200.0])), 0.06), (G_6720.U_.get().f())(self, &(Arr::of(vec![108.0, 164.0, 204.0])), 0.22)]);;
        be_6737 = Arr::<Arr<f64>>::of(vec![(G_6720.U_.get().f())(self, &(Arr::of(vec![240.0, 248.0, 255.0])), 0.04), (G_6720.U_.get().f())(self, &(Arr::of(vec![212.0, 232.0, 244.0])), 0.2)]);;
        if (gl_6741 > 0.02) {
            {  let t3 = self.f_mix_4(&be_6737.get(0), &Arr::of(vec![168.0, 248.0, 255.0]), (0.5 * gl_6741)); be_6737.set(0, t3); };
            {  let t4 = self.f_mix_4(&be_6737.get(1), &Arr::of(vec![128.0, 224.0, 248.0]), (0.4 * gl_6741)); be_6737.set(1, t4); };
        }
        fl_6738 = self.f_mix_4(&be_6737.get(0), &Arr::of(vec![255.0, 255.0, 255.0]), (0.4 + (0.4 * G_6720.dy_.get())));;
        i_6727 = 0;;
        'l1: while (i_6727 < 32) {
            'c1: {
                o_6728 = self.g_FOF_6326.get(i_6727);;
                p_6729 = (self.g_ST_6297.r().sp_.get() - (o_6728[2] * 1.6));;
                x_6730 = ((cx_6722 + (ax_6724 * m::sin(p_6729))) + ((o_6728[0] * tight_6734) * (1.0 + (0.12 * m::sin(((self.g_TT_6294.get() * 0.7) + (i_6727 as f64)))))));;
                y_6731 = ((cy_6723 + (ay_6725 * m::sin(((p_6729 * 1.7) + 1.0)))) + ((o_6728[1] * tight_6734) * (1.0 + (0.2 * m::sin(((self.g_TT_6294.get() * 0.5) + ((i_6727 * 2) as f64)))))));;
                h_6732 = m::cos(p_6729);;
                top_6735 = (l_g_SF_6288.get(self.f_clamp_2_2(i64f(m::round(x_6730)), 0, 127)) + 5.0);;
                if (y_6731 < top_6735) {
                    y_6731 = (top_6735 + ((top_6735 - y_6731) * 0.2));;
                }
                x_2_9660 = i64f(m::round(x_6730));;
                y_2_9662 = i64f(m::round(y_6731));;
                c_6733 = (if (o_6728[3] > 0.55) { 1 } else { 0 });;
                d_6739 = (if (h_6732 < 0.0) { (-1) } else { 1 });;
                a_6740 = m::abs(h_6732);;
                if (gl_6741 > 0.05) {
                    j_6742 = 1;
                    'l2: while (j_6742 < 4) {
                        self.f_gp_906_2((x_2_9660 - (d_6739 * (2 + (j_6742 * 2)))), (y_2_9662 + i64f(m::round((m::sin((((self.g_TT_6294.get() * 3.0) + (i_6727 as f64)) + (j_6742 as f64))) * 0.6)))), 1, 1, &Arr::of(vec![124.0, 248.0, 240.0]), ((gl_6741 * (0.6 - ((j_6742 as f64) * 0.15))) * a_6740));
                        j_6742 = j_6742 + 1;
                    }
                }
                if (a_6740 < 0.2) {
                    self.f_rect_617(x_2_9660, (y_2_9662 as f64), 1, 2.0, &fl_6738, f64::NAN);
                    self.f_px_616_2((x_2_9660 + 1), (y_2_9662 + 1), &be_6737.get(c_6733), f64::NAN);
                    break 'c1;
                }
                if (a_6740 < 0.5) {
                    self.f_rect_617((x_2_9660 - 1), (y_2_9662 as f64), 3, 1.0, &bk_6736.get(c_6733), f64::NAN);
                    self.f_rect_617((x_2_9660 - 1), ((y_2_9662 + 1) as f64), 3, 1.0, &fl_6738, f64::NAN);
                    break 'c1;
                }
                self.f_rect_617((x_2_9660 - 1), (y_2_9662 as f64), 3, 1.0, &bk_6736.get(c_6733), f64::NAN);
                self.f_rect_617((x_2_9660 - 1), ((y_2_9662 + 1) as f64), 3, 1.0, &be_6737.get(c_6733), f64::NAN);
                self.f_px_616_2((x_2_9660 + (2 * d_6739)), (y_2_9662 + 1), &bk_6736.get(c_6733), f64::NAN);
                self.f_px_616_2((x_2_9660 - (2 * d_6739)), (y_2_9662 + (if (m::sin(((self.g_TT_6294.get() * 7.0) + ((i_6727 * 2) as f64))) > 0.0) { 0 } else { 1 })), &bk_6736.get(c_6733), f64::NAN);
                if (o_6728[3] > 0.3) {
                    self.f_px_616_2((x_2_9660 - (3 * d_6739)), y_2_9662, &bk_6736.get(c_6733), f64::NAN);
                }
            }
            i_6727 = i_6727 + 1;
        }
    }

    fn f_spot_943(&self, X_6675: f64, Y_6676: f64, an_6677: f64, f_6678: f64, sz_6679: f64, u_6680: f64, v_6681: f64) -> [f64; 2] {
        let mut ca_6682: f64 = f64::NAN;
        let mut sa_6683: f64 = f64::NAN;
        ca_6682 = m::cos(an_6677);
        sa_6683 = m::sin(an_6677);
        return [(X_6675 + (((((u_6680 * ca_6682) + (v_6681 * sa_6683)) * ((if (f_6678 < 0.0) { (-1) } else { 1 }) as f64)) * m::max(0.34, m::abs(f_6678))) * sz_6679)), (Y_6676 + ((((-u_6680) * sa_6683) + (v_6681 * ca_6682)) * sz_6679))];
    }

    fn f_poly_652(&self, pts_4455: &Arr<[f64; 2]>, col_4456: &Arr<f64>, a_4457: f64) {
        let mut y_4458: i64 = 0;
        let mut i_4459: i64 = 0;
        let mut j_4460: i64 = 0;
        let mut xs_4461: Arr<f64> = <Arr<f64>>::u();
        let mut n_4462: i64 = 0;
        let mut f_4463: bool = false;
        let mut p_4464: [f64; 2] = <[f64; 2]>::u();
        let mut q_4465: [f64; 2] = <[f64; 2]>::u();
        let mut i_2_8665: i64 = 0;
        let mut j_2_8667: i64 = 0;
        n_4462 = pts_4455.len();
        f_4463 = ((if col_4456.clone().some() { Sym(163) } else { Sym(164) }) == Sym(165));
        y_4458 = 0;;
        'l1: while (y_4458 < 64) {
            xs_4461 = Arr::<f64>::of(vec![]);;
            i_4459 = 0;; j_4460 = (n_4462 - 1);;
            'l2: while (i_4459 < n_4462) {
                p_4464 = pts_4455.get(i_4459);
                q_4465 = pts_4455.get(j_4460);
                if ((p_4464[1] <= ((y_4458 as f64) + 0.5)) != (q_4465[1] <= ((y_4458 as f64) + 0.5))) {
                    let _ = xs_4461.push((p_4464[0] + (((((y_4458 as f64) + 0.5) - p_4464[1]) / (q_4465[1] - p_4464[1])) * (q_4465[0] - p_4464[0]))));
                }
                j_4460 = { let o_ = i_4459; i_4459 = o_ + 1; o_ };;
            }
            let _ = xs_4461.clone().sort(|b0_: f64, b1_: f64| -> f64 { let mut m_4466: f64 = b0_; let mut w_4467: f64 = b1_;         return (m_4466 - w_4467);
 });
            i_2_8665 = 0;;
            'l3: while ((i_2_8665 + 1) < xs_4461.len()) {
                j_2_8667 = i64f(m::round(xs_4461.get(i_2_8665)));;
                'l4: while (j_2_8667 < i64f(m::round(xs_4461.get((i_2_8665 + 1))))) {
                    self.f_px_616_2(j_2_8667, y_4458, &col_4456, a_4457);
                    j_2_8667 = j_2_8667 + 1;
                }
                i_2_8665 = (i_2_8665 + 2);;
            }
            y_4458 = y_4458 + 1;
        }
    }

    fn f_flip_944(&self, X_6684: f64, Y_6685: f64, an_6686: f64, f_6687: f64, sz_6688: f64, u_6689: f64, v_6690: f64, L_6691: f64, wd_6692: f64, a_6693: f64, col_6694: &Arr<f64>) {
        let mut P_6695: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut b_6696: f64 = f64::NAN;
        P_6695 = Arr::<[f64; 2]>::of(vec![]);
        b_6696 = a_6693;
        (Arr::<[f64; 2]>::of(vec![[0.0, ((-wd_6692) / 2.0)], [(L_6691 * 0.5), ((-wd_6692) * 0.55)], [L_6691, 0.0], [(L_6691 * 0.5), (wd_6692 * 0.5)], [0.0, (wd_6692 / 2.0)]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut z_6697: [f64; 2] = b0_;         let mut c_6698: f64 = f64::NAN;
        let mut s_6699: f64 = f64::NAN;
        c_6698 = m::cos(b_6696);
        s_6699 = m::sin(b_6696);
        let _ = P_6695.clone().push(self.f_spot_943(X_6684, Y_6685, an_6686, f_6687, sz_6688, ((u_6689 + (z_6697[0] * c_6698)) - (z_6697[1] * s_6699)), ((v_6690 + (z_6697[0] * s_6699)) + (z_6697[1] * c_6698))));
 });
        self.f_poly_652(&P_6695, &col_6694, f64::NAN);
    }

    fn f_guest_948(&self, G_6711: &R<S10>) {
        let mut s_6712: R<S19> = <R<S19>>::u();
        let mut q_6713: f64 = f64::NAN;
        let mut P_6714: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_6715: f64 = f64::NAN;
        let mut y_6716: f64 = f64::NAN;
        let mut a_6717: f64 = f64::NAN;
        let mut d_6718: f64 = f64::NAN;
        let mut b_6719: f64 = f64::NAN;
        s_6712 = self.g_ST_6297.r().gu_.get();
        {  let t0 = s_6712.p_.get(); let t1 = (t0 + self.g_DT_6295.get()); s_6712.p_.set(t1);  };
        if (s_6712.p_.get() > 27.0) {
            s_6712.p_.set(0.0);;
            s_6712.k_.set({ let t2 = self.g_GUEST_6323.dg(G_6711.pg_.get()); if t2.some() { t2 } else { Sym(1) } });;
            s_6712.d_.set((-s_6712.d_.get()));;
        }
        if (!s_6712.k_.get().some() || (s_6712.p_.get() > 17.0)) {
            return;
        }
        q_6713 = (((s_6712.p_.get() / 17.0) - 0.5) * 104.0);;
        d_6718 = s_6712.d_.get();;
        x_6715 = (74.0 + (q_6713 * d_6718));;
        y_6716 = (m::max((self.g_WL_6291.get() + 12.0), 40.0) + (2.5 * m::sin((s_6712.p_.get() * 0.5))));;
        a_6717 = ((-0.12) * m::cos((s_6712.p_.get() * 0.5)));;
        b_6719 = m::sin((s_6712.p_.get() * 2.1));;
        P_6714 = self.f_pals_946(&G_6711, &Arr::of(vec![76.0, 168.0, 128.0]), &Arr::of(vec![255.0, 232.0, 168.0]), &Arr::of(vec![148.0, 220.0, 152.0]), &Arr::of(vec![32.0, 40.0, 72.0]), &Arr::of(vec![255.0, 224.0, 160.0]), 0.08);;
        self.f_flip_944(x_6715, y_6716, a_6717, d_6718, 0.9, 4.0, 1.5, 9.0, 3.4, ((-2.2) + (b_6719 * 0.5)), &(G_6711.U_.get().f())(self, &(Arr::of(vec![200.0, 208.0, 136.0])), 0.16));
        self.f_swim_942(&G_6711.Z_.r().turtle_.get(), x_6715, y_6716, a_6717, d_6718, 0.0, 0, &P_6714, &P_6714, 0.9);
        self.f_flip_944(x_6715, y_6716, a_6717, d_6718, 0.9, 4.4, 2.6, 8.5, 2.8, (2.2 + (b_6719 * 0.75)), &P_6714.get(2));
    }

    fn f_bubs_952(&self, G_6760: &R<S10>, x_6761: i64, y_6762: f64, n_6763: i64, rise_6764: i64, sd_6765: f64, w_6766: f64) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut i_6767: i64 = 0;
        let mut q_6768: f64 = f64::NAN;
        let mut Y_6769: f64 = f64::NAN;
        let mut X_6770: f64 = f64::NAN;
        i_6767 = 0;
        'l1: while (i_6767 < n_6763) {
            'c1: {
                q_6768 = ((((self.g_TT_6294.get() * 0.5) + ((i_6767 as f64) / (n_6763 as f64))) + sd_6765) % 1.0);
                Y_6769 = (y_6762 - (q_6768 * (rise_6764 as f64)));
                X_6770 = ((((x_6761 as f64) + (m::sin((((q_6768 * 7.0) + ((i_6767 * 2) as f64)) + sd_6765)) * w_6766)) + ((i_6767 % 3) as f64)) - 1.0);
                if (Y_6769 < (l_g_SF_6288.get(self.f_clamp_2_2(i64f(m::round(X_6770)), 0, 127)) + 2.0)) {
                    break 'c1;
                }
                self.f_gp_906_0(X_6770, Y_6769, (if ((i_6767 % 2) != 0) { 1 } else { 2 }), (if ((i_6767 % 2) != 0) { 1 } else { 2 }), &G_6760.bub_.get(), (0.85 - (q_6768 * 0.3)));
            }
            i_6767 = i_6767 + 1;
        }
    }

    fn f_rainIn_972(&self, G_6900: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut v_6901: f64 = f64::NAN;
        let mut L_6902: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut i_6903: i64 = 0;
        let mut s_6904: R<S16> = <R<S16>>::u();
        let mut q_6905: f64 = f64::NAN;
        let mut y_6906: f64 = f64::NAN;
        let mut w_6907: f64 = f64::NAN;
        let mut x_6908: f64 = f64::NAN;
        let mut big_6909: f64 = f64::NAN;
        let mut hc_6910: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6911: f64 = f64::NAN;
        let mut T_6912: f64 = f64::NAN;
        let mut n_6913: i64 = 0;
        let mut nn_6914: f64 = f64::NAN;
        let mut T_2_9771: f64 = f64::NAN;
        let mut T_3_9772: f64 = f64::NAN;
        let mut T_4_9773: f64 = f64::NAN;
        let mut q_3_9776: f64 = f64::NAN;
        let mut y_3_9779: i64 = 0;
        let mut y_4_9780: f64 = f64::NAN;
        let mut w_3_9782: i64 = 0;
        let mut w_4_9783: i64 = 0;
        let mut w_5_9784: f64 = f64::NAN;
        let mut w_6_9785: f64 = f64::NAN;
        v_6901 = G_6900.g_.r().get(7);
        L_6902 = self.g_ST_6297.r().dp_.get();
        big_6909 = self.f_clamp_2_0(((v_6901 * 2.0) - 1.0), 0, 1);
        hc_6910 = (if (G_6900.gl_.get() > 0.05) { self.f_mix_4(&G_6900.bub_.get(), &Arr::of(vec![124.0, 248.0, 240.0]), (0.75 * G_6900.gl_.get())) } else { G_6900.bub_.get() });
        sl_6911 = (G_6900.g_.r().get(20) * 5.0);
        i_6903 = 0;;
        'l1: while (i_6903 < 74) {
            'c1: {
                s_6904 = L_6902.get(i_6903);;
                if self.g_FIRST_6296.get() {
                    s_6904.on_.set(((if (s_6904.h_.get() < v_6901) { 1 } else { 0 }) as f64));;
                }
                T_6912 = ((1.5 - (0.4 * big_6909)) + (s_6904.z_.get() * 0.8));;
                {  let t0 = s_6904.p_.get(); let t1 = (t0 + (self.g_DT_6295.get() / T_6912)); s_6904.p_.set(t1);  };
                if (s_6904.p_.get() >= 1.0) {
                    {  let t2 = s_6904.p_.get(); let t3 = (t2 - 1.0); s_6904.p_.set(t3);  };
                    s_6904.on_.set(((if ((s_6904.h_.get() < (v_6901 * 1.02)) && (v_6901 > 0.02)) { 1 } else { 0 }) as f64));;
                    s_6904.x_.set((41.0 + ((((s_6904.x_.get() - 41.0) * 7.13) + 11.7) % 66.0)));;
                }
                if !tr(s_6904.on_.get()) {
                    break 'c1;
                }
                q_6905 = s_6904.p_.get();;
                x_6908 = s_6904.x_.get();;
                y_6906 = l_g_SF_6288.get(i64f(m::floor(x_6908)));;
                if (q_6905 < 0.22) {
                    w_6907 = (-6.0 + (((y_6906 + 3.0) * q_6905) / 0.22));;
                    self.f_rect_617(i64f(m::round((x_6908 - ((1.0 - (q_6905 / 0.22)) * sl_6911)))), ((i64f(m::round(w_6907)) - 2) as f64), 1, ((3 + (if (big_6909 > 0.5) { 1 } else { 0 })) as f64), &G_6900.drop_.get(), 0.85);
                    break 'c1;
                }
                q_3_9776 = ((q_6905 - 0.22) / 0.78);;
                w_3_9782 = i64f(m::round((2.0 + (q_3_9776 * (7.0 + (s_6904.z_.get() * 4.0))))));;
                y_3_9779 = i64f(m::round(((y_6906 + 2.0) + (s_6904.z_.get() * 5.0))));;
                T_2_9771 = ((1.0 - q_3_9776) * 0.95);;
                if (w_3_9782 < 4) {
                    self.f_rect_617((i64f(m::round(x_6908)) - 1), (y_3_9779 as f64), w_3_9782, 1.0, &hc_6910, T_2_9771);
                } else {
                    w_4_9783 = (i32i(w_3_9782) >> (1 & 31));;
                    self.f_hl_618_0(((i64f(m::round(x_6908)) - w_4_9783) + 1), (y_3_9779 - 1), ((w_4_9783 * 2) - 1), &hc_6910, (T_2_9771 * 0.9));
                    self.f_hl_618_0(((i64f(m::round(x_6908)) - w_4_9783) + 1), (y_3_9779 + 1), ((w_4_9783 * 2) - 1), &hc_6910, (T_2_9771 * 0.55));
                    self.f_px_616_2((i64f(m::round(x_6908)) - w_4_9783), y_3_9779, &hc_6910, T_2_9771);
                    self.f_px_616_2((i64f(m::round(x_6908)) + w_4_9783), y_3_9779, &hc_6910, T_2_9771);
                }
                if ((big_6909 > 0.02) && (s_6904.z_.get() > 0.25)) {
                    T_3_9772 = ((4.0 + (s_6904.z_.get() * 15.0)) * big_6909);;
                    w_5_9784 = (if (q_3_9776 < 0.35) { (q_3_9776 / 0.35) } else { 1.0 });;
                    w_6_9785 = ((y_3_9779 as f64) + (T_3_9772 * (1.0 - ((1.0 - w_5_9784) * (1.0 - w_5_9784)))));;
                    y_4_9780 = (if (q_3_9776 < 0.35) { (y_3_9779 as f64) } else { ((y_3_9779 as f64) + (((w_6_9785 - (y_3_9779 as f64)) * (q_3_9776 - 0.35)) * 0.8)) });;
                    T_4_9773 = (1.0 - (m::max(0.0, (q_3_9776 - 0.4)) / 0.6));;
                    n_6913 = 0;
                    'l2: while ((n_6913 as f64) < (w_6_9785 - y_4_9780)) {
                        nn_6914 = (w_6_9785 - (n_6913 as f64));
                        self.f_gp_906_0((x_6908 + (m::sin(((nn_6914 * 0.7) + (i_6903 as f64))) * (0.6 + (q_3_9776 * 1.6)))), nn_6914, (if (n_6913 < 3) { 2 } else { 1 }), (if (n_6913 < 3) { 2 } else { 1 }), &hc_6910, (T_4_9773 * (0.95 - (((n_6913 as f64) / ((w_6_9785 - y_4_9780) + 1.0)) * 0.6))));
                        n_6913 = (n_6913 + 2);;
                    }
                }
            }
            i_6903 = i_6903 + 1;
        }
    }

    fn f_hail_974(&self, G_6917: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut v_6918: f64 = f64::NAN;
        let mut L_6919: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut i_6920: i64 = 0;
        let mut s_6921: R<S17> = <R<S17>>::u();
        let mut q_6922: f64 = f64::NAN;
        let mut y_6923: f64 = f64::NAN;
        let mut x_6924: f64 = f64::NAN;
        let mut S_6925: f64 = f64::NAN;
        let mut j_6926: i64 = 0;
        let mut c_6927: Arr<f64> = <Arr<f64>>::u();
        let mut cw_6928: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6929: Arr<f64> = <Arr<f64>>::u();
        let mut b_6930: Arr<f64> = <Arr<f64>>::u();
        let mut D_6931: f64 = f64::NAN;
        let mut n_6932: i64 = 0;
        let mut qq_6933: f64 = f64::NAN;
        let mut yy_6934: f64 = f64::NAN;
        let mut q_3_9790: f64 = f64::NAN;
        let mut x_3_9792: i64 = 0;
        let mut y_3_9796: f64 = f64::NAN;
        let mut y_4_9797: f64 = f64::NAN;
        let mut y_5_9798: f64 = f64::NAN;
        let mut y_6_9799: i64 = 0;
        v_6918 = G_6917.g_.r().get(8);
        L_6919 = self.g_ST_6297.r().hl_.get();
        c_6927 = (G_6917.T_.get().f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])));
        cw_6928 = (G_6917.U_.get().f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])), 0.05);
        sh_6929 = (G_6917.U_.get().f())(self, &(Arr::of(vec![168.0, 196.0, 228.0])), 0.1);
        b_6930 = (if (G_6917.gl_.get() > 0.05) { self.f_mix_4(&G_6917.bub_.get(), &Arr::of(vec![124.0, 248.0, 240.0]), (0.7 * G_6917.gl_.get())) } else { G_6917.bub_.get() });
        i_6920 = 0;;
        'l1: while (i_6920 < 26) {
            'c1: {
                s_6921 = L_6919.get(i_6920);;
                if self.g_FIRST_6296.get() {
                    s_6921.on_.set(((if (v_6918 > 0.5) { 1 } else { 0 }) as f64));;
                }
                {  let t0 = s_6921.p_.get(); let t1 = (t0 + (self.g_DT_6295.get() / (6.0 + (s_6921.z_.get() * 3.0)))); s_6921.p_.set(t1);  };
                if (s_6921.p_.get() >= 1.0) {
                    {  let t2 = s_6921.p_.get(); let t3 = (t2 - 1.0); s_6921.p_.set(t3);  };
                    {  let t4 = ((if (self.f_hsh_902_0(((i_6920 as f64) * 7.3)) < v_6918) { 1 } else { 0 }) as f64); s_6921.on_.set(t4); };
                    s_6921.x_.set((42.0 + ((((s_6921.x_.get() - 42.0) * 5.31) + 17.3) % 64.0)));;
                }
                if !tr(s_6921.on_.get()) {
                    break 'c1;
                }
                q_6922 = s_6921.p_.get();;
                x_6924 = s_6921.x_.get();;
                S_6925 = l_g_SF_6288.get(i64f(m::floor(x_6924)));;
                j_6926 = (if (s_6921.z_.get() > 0.5) { 3 } else { 2 });;
                if (q_6922 < 0.06) {
                    self.f_gp_906_0(x_6924, (-4.0 + (((S_6925 + 4.0) * q_6922) / 0.06)), j_6926, j_6926, &c_6927, f64::NAN);
                    break 'c1;
                }
                q_3_9790 = ((q_6922 - 0.06) / 0.94);;
                if (q_3_9790 < 0.06) {
                    y_6923 = (q_3_9790 / 0.06);;
                    self.f_gp_906_0(((x_6924 - 2.0) - (y_6923 * 3.0)), (S_6925 - (((5.0 * y_6923) * (1.0 - y_6923)) * 4.0)), 1, 2, &G_6917.foam_.get(), f64::NAN);
                    self.f_gp_906_0(((x_6924 + 3.0) + (y_6923 * 2.0)), (S_6925 - (((4.0 * y_6923) * (1.0 - y_6923)) * 4.0)), 1, 2, &G_6917.foam_.get(), f64::NAN);
                }
                D_6931 = (10.0 + (s_6921.z_.get() * 20.0));
                if (q_3_9790 < 0.5) {
                    y_3_9796 = (q_3_9790 / 0.5);;
                    y_4_9797 = (D_6931 * m::sin((3.141592653589793 * m::pow(y_3_9796, 0.55))));;
                    if (q_3_9790 < 0.3) {
                        n_6932 = 1;
                        'l2: while (n_6932 < 6) {
                            qq_6933 = m::max(0.0, (q_3_9790 - ((n_6932 as f64) * 0.018)));
                            yy_6934 = (D_6931 * m::sin((3.141592653589793 * m::pow((qq_6933 / 0.5), 0.55))));
                            if (qq_6933 > 0.004) {
                                self.f_gp_906_0(((x_6924 + ((if ((i32i(n_6932) & i32i(1)) != 0) { 1 } else { 0 }) as f64)) + (m::sin((((n_6932 * 2) + i_6920) as f64)) * 1.2)), ((S_6925 + yy_6934) - ((n_6932 as f64) * 0.8)), (if (n_6932 < 3) { 2 } else { 1 }), (if (n_6932 < 3) { 2 } else { 1 }), &b_6930, (0.85 - ((n_6932 as f64) * 0.12)));
                            }
                            n_6932 = n_6932 + 1;
                        }
                    }
                    y_5_9798 = (S_6925 + m::max(0.0, y_4_9797));;
                } else {
                    y_5_9798 = ((S_6925 - 1.0) + (0.6 * m::sin(((self.g_TT_6294.get() * 2.0) + (i_6920 as f64)))));;
                }
                if (q_3_9790 > 0.86) {
                    j_6926 = (if (q_3_9790 > 0.95) { 1 } else { 2 });;
                }
                x_3_9792 = i64f(m::round(x_6924));;
                y_6_9799 = i64f(m::round(y_5_9798));;
                self.f_rect_617(x_3_9792, (y_6_9799 as f64), j_6926, (j_6926 as f64), &(if ((y_6_9799 as f64) > S_6925) { cw_6928.clone() } else { c_6927.clone() }), f64::NAN);
                if (j_6926 > 2) {
                    self.f_hl_618_0(x_3_9792, (y_6_9799 + 2), 3, &sh_6929, f64::NAN);
                }
            }
            i_6920 = i_6920 + 1;
        }
    }

    fn f_flakes_975(&self, G_6935: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut v_6936: f64 = f64::NAN;
        let mut i_6937: i64 = 0;
        let mut x_6938: f64 = f64::NAN;
        let mut y_6939: f64 = f64::NAN;
        let mut q_6940: f64 = f64::NAN;
        let mut wd_6941: f64 = f64::NAN;
        v_6936 = G_6935.g_.r().get(9);
        wd_6941 = G_6935.g_.r().get(20);
        if (v_6936 < 0.02) {
            return;
        }
        i_6937 = 0;;
        'l1: while (i_6937 < 42) {
            'c1: {
                if (self.f_hsh_902_0(((i_6937 as f64) * 5.7)) > v_6936) {
                    break 'c1;
                }
                q_6940 = (5.0 + (self.f_hsh_902_0(((i_6937 as f64) * 2.2)) * 4.0));;
                y_6939 = ((((self.f_hsh_902_1(i_6937) * 40.0) + (self.g_TT_6294.get() * q_6940)) % 40.0) - 3.0);;
                x_6938 = (38.0 + ((((self.f_hsh_902_0(((i_6937 as f64) * 3.9)) * 74.0) + (m::sin(((self.g_TT_6294.get() * 0.8) + (i_6937 as f64))) * 2.0)) + ((self.g_TT_6294.get() * wd_6941) * 6.0)) % 74.0));;
                if (y_6939 > (l_g_SF_6288.get(i64f(m::floor(m::min(127.0, x_6938)))) - 1.0)) {
                    break 'c1;
                }
                self.f_gp_906_0(x_6938, y_6939, (if (self.f_hsh_902_0(((i_6937 as f64) * 8.1)) > 0.6) { 2 } else { 1 }), (if (self.f_hsh_902_0(((i_6937 as f64) * 8.1)) > 0.6) { 2 } else { 1 }), &G_6935.flk_.get(), 0.95);
            }
            i_6937 = i_6937 + 1;
        }
    }

    fn f_skin_976(&self, G_6942: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut x_6943: i64 = 0;
        let mut y_6944: i64 = 0;
        let mut fo_6945: f64 = f64::NAN;
        let mut c1_6946: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6947: f64 = f64::NAN;
        let mut h_6948: f64 = f64::NAN;
        let mut gw_6950: f64 = f64::NAN;
        let mut wf_6951: Arr<f64> = <Arr<f64>>::u();
        let mut i_6952: i64 = 0;
        let mut q_6953: f64 = f64::NAN;
        let mut b_6954: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9807: f64 = f64::NAN;
        let mut y_3_9809: f64 = f64::NAN;
        let mut h_2_9811: i64 = 0;
        fo_6945 = G_6942.g_.r().get(18);
        c1_6946 = G_6942.skin_.get();
        gw_6950 = self.f_es_985_1(Sym(166), (if ((G_6942.tn_.get() == 2.0) && ((G_6942.page_.get() == Sym(89)) || (G_6942.page_.get() == Sym(85)))) { 1 } else { 0 }), f64::NAN);
        wf_6951 = self.f_mix_4(&G_6942.foam_.get(), &Arr::of(vec![140.0, 255.0, 240.0]), (gw_6950 * 0.8));
        b_6954 = self.f_mix_4(&G_6942.bub_.get(), &Arr::of(vec![124.0, 248.0, 240.0]), (gw_6950 * 0.7));
        x_6943 = 40;;
        'l1: while (x_6943 < 109) {
            y_6944 = i64f(m::round(l_g_SF_6288.get(x_6943)));;
            self.f_vl_619_0(x_6943, y_6944, 1, &c1_6946, f64::NAN);
            sl_6947 = (l_g_SF_6288.get((if ((x_6943 + 1) > 127) { 127 } else { (x_6943 + 1) })) - l_g_SF_6288.get((x_6943 - 1)));;
            h_6948 = (fo_6945 * ((0.7 + (1.5 * self.f_vn_904((((x_6943 as f64) / 3.2) - (self.g_ST_6297.r().dr_.get() * 0.35)), 1.0, 5))) + (if (sl_6947 > 0.25) { 1.4 } else { 0.0 })));;
            if (h_6948 > 0.8) {
                h_2_9811 = i64f(m::round(h_6948));;
                self.f_vl_619_0(x_6943, (y_6944 - (i32i(h_2_9811) >> (1 & 31))), (h_2_9811 + 1), &wf_6951, f64::NAN);
                if (h_2_9811 > 2) {
                    self.f_px_616_2(x_6943, (y_6944 + 2), &wf_6951, 0.5);
                }
            }
            x_6943 = x_6943 + 1;
        }
        if (fo_6945 > 0.1) {
            i_6952 = 0;;
            'l2: while (i_6952 < 46) {
                q_6953 = (((self.g_TT_6294.get() * (0.35 + (self.f_hsh_902_1(i_6952) * 0.3))) + self.f_hsh_902_1((i_6952 * 3))) % 1.0);;
                x_2_9807 = (40.0 + (((self.f_hsh_902_1((i_6952 * 7)) * 70.0) + ((self.g_TT_6294.get() * 5.0) * G_6942.g_.r().get(20))) % 69.0));;
                y_3_9809 = ((l_g_SF_6288.get(i64f(m::floor(x_2_9807))) + 2.0) + ((self.f_hsh_902_1((i_6952 * 5)) * (6.0 + (12.0 * G_6942.g_.r().get(14)))) * (1.0 - (q_6953 * 0.7))));;
                self.f_gp_906_0(x_2_9807, y_3_9809, (if (self.f_hsh_902_1((i_6952 * 9)) > 0.5) { 2 } else { 1 }), (1 + (i32i(i_6952) & i32i(1))), &b_6954, ((fo_6945 * 0.8) * (1.0 - (m::abs(((q_6953 * 2.0) - 1.0)) * 0.7))));
                i_6952 = i_6952 + 1;
            }
        }
    }

    fn f_floes_968(&self, G_6879: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut v_6880: f64 = f64::NAN;
        v_6880 = G_6879.g_.r().get(11);
        if (v_6880 < 0.01) {
            return;
        }
        (Arr::<[f64; 3]>::of(vec![[82.0, 1.0, 0.0], [36.0, -1.0, 1.0], [92.0, 1.0, 2.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut z_6881: [f64; 3] = b0_; let mut i_6882: i64 = b1_;         let mut x_6883: f64 = f64::NAN;
        let mut w_6884: i64 = 0;
        let mut y_6885: f64 = f64::NAN;
        if (i_6882 == 2) {
            return;
        }
        x_6883 = ((z_6881[0] + (((1.0 - v_6880) * z_6881[1]) * 48.0)) + (2.5 * m::sin(((self.g_TT_6294.get() * 0.13) + ((i_6882 * 2) as f64)))));
        w_6884 = self.g_FLO_6346.r().f_.r().at(i_6882).len();
        y_6885 = l_g_SF_6288.get(self.f_clamp_2_2(i64f(m::round((x_6883 + ((w_6884 as f64) / 2.0)))), 40, 108));
        self.f_iceBlock_966(&G_6879, &self.g_FLO_6346.r().f_.r().get(i_6882), x_6883, y_6885, 0.0, (0.02 * m::sin(((self.g_TT_6294.get() * 0.6) + (i_6882 as f64)))));
 });
    }

    fn f_slush_970(&self, G_6886: &R<S10>) {
        let l_g_SN_6298 = self.g_SN_6298.sl();
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut v_6887: f64 = f64::NAN;
        let mut x_6888: i64 = 0;
        let mut a_6889: f64 = f64::NAN;
        let mut b_6890: f64 = f64::NAN;
        let mut c1_6891: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6892: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6893: Arr<f64> = <Arr<f64>>::u();
        let mut i_6894: i64 = 0;
        let mut p_6895: f64 = f64::NAN;
        let mut q_6896: f64 = f64::NAN;
        let mut y_6897: i64 = 0;
        let mut x_2_9758: f64 = f64::NAN;
        let mut q_3_9760: f64 = f64::NAN;
        let mut a_2_9761: i64 = 0;
        let mut a_4_9763: i64 = 0;
        let mut a_5_9764: f64 = f64::NAN;
        let mut b_2_9765: i64 = 0;
        let mut y_3_9768: f64 = f64::NAN;
        v_6887 = G_6886.g_.r().get(10);
        if (v_6887 < 0.03) {
            return;
        }
        c1_6891 = (G_6886.T_.get().f())(self, &(Arr::of(vec![240.0, 244.0, 248.0])));;
        c2_6892 = (G_6886.T_.get().f())(self, &(Arr::of(vec![196.0, 208.0, 220.0])));;
        c3_6893 = (G_6886.U_.get().f())(self, &(Arr::of(vec![168.0, 192.0, 204.0])), 0.2);;
        x_6888 = 40;;
        'l1: while (x_6888 < 109) {
            q_6896 = (((x_6888 as f64) * 0.16) - (self.g_ST_6297.r().dr_.get() * 0.12));;
            a_6889 = (1.0 + (v_6887 * ((0.6 + ((1.6 * l_g_SN_6298.get((i32i((((x_6888 * 4) - (i32f((self.g_ST_6297.r().dr_.get() * 1.5)) | i32i(0))) + 6400)) & i32i(63)))) * 0.5)) + 1.0)));;
            b_6890 = (v_6887 * ((3.4 + (1.8 * m::sin((q_6896 * 1.3)))) + (1.3 * m::sin(((q_6896 * 2.9) + 1.0)))));;
            y_6897 = i64f(m::round((l_g_SF_6288.get(x_6888) - (a_6889 * v_6887))));;
            a_2_9761 = i64f(m::round((a_6889 * v_6887)));;
            b_2_9765 = 1.max(i64f(m::round(b_6890)));;
            self.f_rect_617(x_6888, (y_6897 as f64), 1, (a_2_9761 as f64), &c1_6891, f64::NAN);
            self.f_rect_617(x_6888, ((y_6897 + a_2_9761) as f64), 1, (1.max((i32i(b_2_9765) >> (1 & 31))) as f64), &c2_6892, f64::NAN);
            self.f_rect_617(x_6888, (((y_6897 + a_2_9761) + 1.max((i32i(b_2_9765) >> (1 & 31)))) as f64), 1, (1.max((b_2_9765 - (i32i(b_2_9765) >> (1 & 31)))) as f64), &c3_6893, f64::NAN);
            x_6888 = x_6888 + 1;
        }
        i_6894 = 0;;
        'l2: while (i_6894 < 9) {
            'c2: {
                p_6895 = (5.0 + (self.f_hsh_902_1(i_6894) * 4.0));;
                q_3_9760 = (((self.g_TT_6294.get() / p_6895) + self.f_hsh_902_1((i_6894 * 3))) % 1.0);;
                a_4_9763 = i64f(m::floor(((self.g_TT_6294.get() / p_6895) + self.f_hsh_902_1((i_6894 * 3)))));;
                x_2_9758 = (44.0 + (self.f_hsh_902_0((((a_4_9763 as f64) * 1.3) + ((i_6894 * 7) as f64))) * 60.0));;
                y_3_9768 = ((l_g_SF_6288.get(i64f(m::floor(x_2_9758))) + 3.0) + (q_3_9760 * 26.0));;
                a_5_9764 = (v_6887 * (1.0 - q_3_9760));;
                if (a_5_9764 < 0.1) {
                    break 'c2;
                }
                self.f_gp_906_0((x_2_9758 + (m::sin(((q_3_9760 * 6.0) + (i_6894 as f64))) * 1.5)), y_3_9768, (if (a_5_9764 > 0.55) { 3 } else { 2 }), (if (a_5_9764 > 0.35) { 2 } else { 1 }), &c2_6892, 1.0);
            }
            i_6894 = i_6894 + 1;
        }
    }

    fn f_film_978(&self, G_6959: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut F_6960: Ta<f64> = <Ta<f64>>::u();
        let mut x_6961: i64 = 0;
        let mut y_6962: i64 = 0;
        let mut a_6963: i64 = 0;
        let mut b_6964: i64 = 0;
        let mut f_6965: Ta<u8> = <Ta<u8>>::u();
        let mut i_6966: i64 = 0;
        let mut c_6967: Arr<f64> = <Arr<f64>>::u();
        let mut e_6968: Arr<f64> = <Arr<f64>>::u();
        let mut q_6969: f64 = f64::NAN;
        F_6960 = self.g_ST_6297.r().film_.get();
        f_6965 = self.g_fb_5.clone();
        c_6967 = self.f_mix_4(&G_6959.w0_.get(), &G_6959.skin_.get(), 0.3);
        e_6968 = G_6959.foam_.get();
        x_6961 = 40;;
        'l1: while (x_6961 < 109) {
            'c1: {
                a_6963 = 0.max(i64f(m::round(F_6960.get(x_6961))));;
                b_6964 = i64f(m::round(l_g_SF_6288.get(x_6961)));;
                if ((b_6964 - a_6963) < 2) {
                    break 'c1;
                }
                y_6962 = a_6963;;
                'l2: while (y_6962 < b_6964) {
                    'c2: {
                        if (((x_6961 as f64) < self.g_SPA_6292.get(y_6962)) || ((x_6961 as f64) >= self.g_SPB_6293.get(y_6962))) {
                            break 'c2;
                        }
                        i_6966 = (((y_6962 * 128) + x_6961) * 3);;
                        q_6969 = (if (y_6962 == a_6963) { 0.62 } else { (if (((x_6961 * 7) % 5) == 0) { 0.55 } else { 0.36 }) });;
                        if (y_6962 == a_6963) {
                            { let t0 = i_6966; let t1 = f_6965.geti(t0); let t2 = ((t1 as f64) + ((e_6968.get(0) - (f_6965.geti(i_6966) as f64)) * q_6969)); f_6965.set(t0, t2);  };
                            { let t3 = (i_6966 + 1); let t4 = f_6965.geti(t3); let t5 = ((t4 as f64) + ((e_6968.get(1) - (f_6965.geti((i_6966 + 1)) as f64)) * q_6969)); f_6965.set(t3, t5);  };
                            { let t6 = (i_6966 + 2); let t7 = f_6965.geti(t6); let t8 = ((t7 as f64) + ((e_6968.get(2) - (f_6965.geti((i_6966 + 2)) as f64)) * q_6969)); f_6965.set(t6, t8);  };
                        } else {
                            { let t9 = i_6966; let t10 = f_6965.geti(t9); let t11 = ((t10 as f64) + ((c_6967.get(0) - (f_6965.geti(i_6966) as f64)) * q_6969)); f_6965.set(t9, t11);  };
                            { let t12 = (i_6966 + 1); let t13 = f_6965.geti(t12); let t14 = ((t13 as f64) + ((c_6967.get(1) - (f_6965.geti((i_6966 + 1)) as f64)) * q_6969)); f_6965.set(t12, t14);  };
                            { let t15 = (i_6966 + 2); let t16 = f_6965.geti(t15); let t17 = ((t16 as f64) + ((c_6967.get(2) - (f_6965.geti((i_6966 + 2)) as f64)) * q_6969)); f_6965.set(t15, t17);  };
                        }
                    }
                    y_6962 = y_6962 + 1;
                }
            }
            x_6961 = x_6961 + 1;
        }
    }

    fn f_rimMap_979(&self) -> Ta<f32> {
        let mut L_6970: Arr<f64> = <Arr<f64>>::u();
        let mut x_6971: f64 = f64::NAN;
        let mut y_6972: i64 = 0;
        let mut d_6973: f64 = f64::NAN;
        let mut a_6974: f64 = f64::NAN;
        if self.g_RIM_6363.get().some() {
            return self.g_RIM_6363.get();
        }
        L_6970 = Arr::<f64>::of(vec![]);
        y_6972 = 0;;
        'l1: while (y_6972 < 62) {
            x_6971 = self.g_SPA_6292.get(y_6972);;
            'l2: while (x_6971 < self.g_SPB_6293.get(y_6972)) {
                'c2: {
                    d_6973 = (34.0 - self.f_hyp_903_0(((x_6971 + 0.5) - 74.0), (((y_6972 as f64) + 0.5) - 27.0)));;
                    if (d_6973 > 13.0) {
                        break 'c2;
                    }
                    a_6974 = (m::atan2(((y_6972 - 27) as f64), (x_6971 - 74.0)) * 11.0);;
                    let _ = { let t0 = L_6970.clone(); t0.push(((((y_6972 * 128) as f64) + x_6971) * 3.0)); t0.push(d_6973); t0.push(((1.8 + (4.4 * m::sq(self.f_vn_904(a_6974, 0.0, 7)))) + (3.4 * m::pow(self.f_vn_904((a_6974 * 2.7), 0.0, 9), 3.0)))); t0.push((1.0 - (d_6973 / 13.0))); t0.len() };
                }
                x_6971 = x_6971 + 1.0;
            }
            y_6972 = y_6972 + 1;
        }
        return { let a_ = Ta::<f32>::from(&L_6970); self.g_RIM_6363.set(a_.clone()); a_ };
    }

    fn f_beads_980(&self, G_6975: &R<S10>, v_6976: f64) {
        let mut i_6977: i64 = 0;
        let mut a_6978: f64 = f64::NAN;
        let mut d_6979: f64 = f64::NAN;
        let mut x_6980: i64 = 0;
        let mut y_6981: i64 = 0;
        let mut q_6982: f64 = f64::NAN;
        let mut k_6983: i64 = 0;
        let mut n_6984: i64 = 0;
        let mut c_6985: Arr<f64> = <Arr<f64>>::u();
        let mut e_6986: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9825: f64 = f64::NAN;
        let mut q_4_9826: f64 = f64::NAN;
        let mut a_3_9828: f64 = f64::NAN;
        let mut x_3_9831: i64 = 0;
        let mut y_3_9833: f64 = f64::NAN;
        let mut k_3_9835: f64 = f64::NAN;
        let mut k_4_9836: f64 = f64::NAN;
        if (v_6976 < 0.03) {
            return;
        }
        c_6985 = self.f_mix_4(&G_6975.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.75);
        e_6986 = self.f_mix_4(&G_6975.s0_.get(), &G_6975.w1_.get(), 0.3);
        i_6977 = 0;;
        'l1: while (i_6977 < 46) {
            'c1: {
                q_6982 = self.f_clamp_2_0(((v_6976 - (self.f_hsh_902_0(((i_6977 as f64) * 4.3)) * 0.85)) * 6.0), 0, 1);;
                if (q_6982 <= 0.0) {
                    break 'c1;
                }
                a_6978 = (((i_6977 as f64) * 2.4) + self.f_hsh_902_0(((i_6977 as f64) * 1.3)));;
                d_6979 = (32.4 - ((13.0 * self.f_hsh_902_0(((i_6977 as f64) * 2.9))) * self.f_hsh_902_0(((i_6977 as f64) * 6.7))));;
                x_6980 = i64f(m::round((74.0 + (m::cos(a_6978) * d_6979))));;
                y_6981 = i64f(m::round((27.0 + (m::sin(a_6978) * d_6979))));;
                if ((y_6981 < 1) || (y_6981 > 58)) {
                    break 'c1;
                }
                k_6983 = (if (self.f_hsh_902_0(((i_6977 as f64) * 8.3)) > 0.55) { 2 } else { 1 });;
                self.f_rect_617(x_6980, (y_6981 as f64), k_6983, 1.0, &c_6985, ((0.8 - (0.35 * G_6975.ni_.get())) * q_6982));
                self.f_rect_617(x_6980, ((y_6981 + 1) as f64), k_6983, 1.0, &e_6986, (0.3 * q_6982));
            }
            i_6977 = i_6977 + 1;
        }
        q_3_9825 = ((self.g_TT_6294.get() / 17.0) + 0.55);;
        n_6984 = i64f(m::floor(q_3_9825));;
        q_4_9826 = ((q_3_9825 - (n_6984 as f64)) * 17.0);;
        if (q_4_9826 > 9.0) {
            return;
        }
        x_3_9831 = i64f(m::round((50.0 + (self.f_hsh_902_0(((n_6984 as f64) * 3.1)) * 46.0))));;
        k_3_9835 = m::min(1.0, (q_4_9826 / 6.5));;
        k_4_9836 = ((k_3_9835 * k_3_9835) * (3.0 - (2.0 * k_3_9835)));;
        y_3_9833 = (6.0 + (k_4_9836 * 15.0));;
        a_3_9828 = (v_6976 * m::min(m::min(1.0, q_4_9826), ((9.0 - q_4_9826) / 2.5)));;
        self.f_vl_619_0(x_3_9831, 6, 0.max((i64f(m::round(y_3_9833)) - 6)), &c_6985, (0.2 * a_3_9828));
        self.f_rect_617(x_3_9831, (i64f(m::round(y_3_9833)) as f64), 2, 2.0, &c_6985, (0.85 * a_3_9828));
        self.f_hl_618_0(x_3_9831, (i64f(m::round(y_3_9833)) + 2), 2, &e_6986, (0.3 * a_3_9828));
    }

    fn f_pane_981(&self, G_6987: &R<S10>) {
        let l_g_SF_6288 = self.g_SF_6288.sl();
        let mut g_6988: Ta<f64> = <Ta<f64>>::u();
        let mut R_6989: Ta<f32> = <Ta<f32>>::u();
        let mut i_6990: i64 = 0;
        let mut n_6991: i64 = 0;
        let mut j_6992: f64 = f64::NAN;
        let mut d_6993: f64 = f64::NAN;
        let mut q_6994: f64 = f64::NAN;
        let mut f_6995: Ta<u8> = <Ta<u8>>::u();
        let mut fr_6996: f64 = f64::NAN;
        let mut co_6997: f64 = f64::NAN;
        let mut c_6998: Arr<f64> = <Arr<f64>>::u();
        let mut x_6999: f64 = f64::NAN;
        let mut y_7000: f64 = f64::NAN;
        let mut v_7001: f64 = f64::NAN;
        let mut s_7002: f64 = f64::NAN;
        let mut m_7003: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9842: i64 = 0;
        let mut j_3_9844: i64 = 0;
        let mut q_2_9846: f64 = f64::NAN;
        let mut q_4_9848: f64 = f64::NAN;
        let mut x_3_9851: f64 = f64::NAN;
        let mut y_2_9852: f64 = f64::NAN;
        let mut y_4_9854: i64 = 0;
        g_6988 = G_6987.g_.get();
        f_6995 = self.g_fb_5.clone();
        fr_6996 = self.f_es_985_0(Sym(167), g_6988.get(16), 0.3);
        co_6997 = g_6988.get(17);
        if ((fr_6996 > 0.02) || (co_6997 > 0.02)) {
            R_6989 = self.f_rimMap_979();;
            n_6991 = R_6989.len();;
            c_6998 = self.f_mix_4(&(G_6987.T_.get().f())(self, &(Arr::of(vec![244.0, 252.0, 255.0]))), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);;
            m_7003 = self.f_mix_4(&G_6987.s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);
            i_6990 = 0;;
            'l1: while (i_6990 < n_6991) {
                j_6992 = R_6989.get(i_6990);;
                d_6993 = R_6989.get((i_6990 + 1));;
                q_6994 = (((co_6997 * 0.5) * R_6989.get((i_6990 + 3))) * R_6989.get((i_6990 + 3)));;
                if (q_6994 > 0.02) {
                    { let t0 = j_6992; let t1 = f_6995.getif(t0); let t2 = ((t1 as f64) + ((m_7003.get(0) - (f_6995.getif(j_6992) as f64)) * q_6994)); f_6995.setf(t0, t2);  };
                    { let t3 = (j_6992 + 1.0); let t4 = f_6995.getif(t3); let t5 = ((t4 as f64) + ((m_7003.get(1) - (f_6995.getif((j_6992 + 1.0)) as f64)) * q_6994)); f_6995.setf(t3, t5);  };
                    { let t6 = (j_6992 + 2.0); let t7 = f_6995.getif(t6); let t8 = ((t7 as f64) + ((m_7003.get(2) - (f_6995.getif((j_6992 + 2.0)) as f64)) * q_6994)); f_6995.setf(t6, t8);  };
                }
                if ((fr_6996 > 0.02) && (d_6993 < (R_6989.get((i_6990 + 2)) * fr_6996))) {
                    q_2_9846 = (if (d_6993 < ((R_6989.get((i_6990 + 2)) * fr_6996) - 1.4)) { 0.8 } else { 0.55 });;
                    { let t9 = j_6992; let t10 = f_6995.getif(t9); let t11 = ((t10 as f64) + ((c_6998.get(0) - (f_6995.getif(j_6992) as f64)) * q_2_9846)); f_6995.setf(t9, t11);  };
                    { let t12 = (j_6992 + 1.0); let t13 = f_6995.getif(t12); let t14 = ((t13 as f64) + ((c_6998.get(1) - (f_6995.getif((j_6992 + 1.0)) as f64)) * q_2_9846)); f_6995.setf(t12, t14);  };
                    { let t15 = (j_6992 + 2.0); let t16 = f_6995.getif(t15); let t17 = ((t16 as f64) + ((c_6998.get(2) - (f_6995.getif((j_6992 + 2.0)) as f64)) * q_2_9846)); f_6995.setf(t15, t17);  };
                }
                i_6990 = (i_6990 + 4);;
            }
        }
        self.f_beads_980(&G_6987, self.f_clamp_2_0(((co_6997 * 2.0) - 1.0), 0, 1));
        v_7001 = m::max(g_6988.get(7), (g_6988.get(10) * 0.5));;
        if (v_7001 > 0.04) {
            i_3_9842 = 0;;
            'l2: while (i_3_9842 < 22) {
                'c2: {
                    if (self.f_hsh_902_0(((i_3_9842 as f64) * 4.3)) > v_7001) {
                        break 'c2;
                    }
                    s_7002 = ((2.2 + (self.f_hsh_902_0(((i_3_9842 as f64) * 2.7)) * 3.0)) - g_6988.get(7));;
                    q_4_9848 = (((self.g_TT_6294.get() / s_7002) + self.f_hsh_902_0(((i_3_9842 as f64) * 1.9))) % 1.0);;
                    j_3_9844 = i64f(m::floor(((self.g_TT_6294.get() / s_7002) + self.f_hsh_902_0(((i_3_9842 as f64) * 1.9)))));;
                    x_6999 = (44.0 + (self.f_hsh_902_0((((j_3_9844 as f64) * 2.1) + ((i_3_9842 as f64) * 5.7))) * 60.0));;
                    y_7000 = (if (q_4_9848 < 0.4) { 0.0 } else { ((q_4_9848 - 0.4) / 0.6) });;
                    y_2_9852 = ((2.0 + (self.f_hsh_902_0((((j_3_9844 as f64) * 1.1) + (i_3_9842 as f64))) * 12.0)) + ((y_7000 * y_7000) * 26.0));;
                    if (y_2_9852 > (l_g_SF_6288.get(i64f(m::floor(x_6999))) - 1.0)) {
                        break 'c2;
                    }
                    self.f_gp_906_0(x_6999, y_2_9852, 1, 2, &G_6987.drop_.get(), 0.9);
                    if (q_4_9848 > 0.45) {
                        self.f_vl_619_0(i64f(m::round(x_6999)), (i64f(m::round(y_2_9852)) - 5), 5, &G_6987.drop_.get(), 0.3);
                    }
                }
                i_3_9842 = i_3_9842 + 1;
            }
        }
        y_4_9854 = 6;;
        'l3: while (y_4_9854 < 22) {
            x_3_9851 = (74.0 - m::sqrt((((31 * 31) - ((y_4_9854 - 27) * (y_4_9854 - 27))) as f64)));;
            self.f_rect_617(i64f(m::round(x_3_9851)), (y_4_9854 as f64), (if (y_4_9854 < 12) { 2 } else { 1 }), 1.0, &Arr::of(vec![255.0, 255.0, 255.0]), 0.2);
            y_4_9854 = y_4_9854 + 1;
        }
    }

    fn f_hl_618_1(&self, x_4104: i64, y_4105: f64, w_4106: i64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, y_4105, w_4106, 1.0, &c_4107, a_4108);
    }

    fn f_dial_911(&self, cx_6429: f64, cy_6430: f64, r_6431: f64, a_6432: f64, b_6433: f64) {
        let mut y_6434: i64 = 0;
        let mut x_6435: i64 = 0;
        let mut d_6436: f64 = f64::NAN;
        let mut an_6437: f64 = f64::NAN;
        y_6434 = i64f(m::floor(((cy_6430 - r_6431) - 1.0)));
        'l1: while ((y_6434 as f64) < ((cy_6430 + r_6431) + 1.0)) {
            x_6435 = i64f(m::floor(((cx_6429 - r_6431) - 1.0)));
            'l2: while ((x_6435 as f64) < ((cx_6429 + r_6431) + 1.0)) {
                'c2: {
                    d_6436 = self.f_hyp_903_0((((x_6435 as f64) + 0.5) - cx_6429), (((y_6434 as f64) + 0.5) - cy_6430));
                    if (d_6436 >= r_6431) {
                        break 'c2;
                    }
                    self.f_px_616_3(x_6435, y_6434, (if (d_6436 > (r_6431 - 1.7)) { (if (((x_6435 + y_6434) as f64) < (cx_6429 + cy_6430)) { [255.0, 220.0, 144.0] } else { [204.0, 140.0, 80.0] }) } else { [255.0, 248.0, 232.0] }), f64::NAN);
                    an_6437 = m::atan2((((y_6434 as f64) + 0.5) - cy_6430), (((x_6435 as f64) + 0.5) - cx_6429));;
                    if (((d_6436 < (r_6431 - 1.7)) && (d_6436 > (r_6431 - 3.1))) && (r_6431 > 6.0)) {
                        if ((an_6437 > (-0.9)) && (an_6437 < 0.3)) {
                            self.f_px_616_3(x_6435, y_6434, [240.0, 112.0, 104.0], f64::NAN);
                        } else {
                            if ((an_6437 < (-2.2)) || (an_6437 > 2.8)) {
                                self.f_px_616_3(x_6435, y_6434, [96.0, 196.0, 160.0], f64::NAN);
                            }
                        }
                    }
                }
                x_6435 = x_6435 + 1;
            }
            y_6434 = y_6434 + 1;
        }
    }

    fn f_hyp_903_3(&self, a_6388: f64, b_6389: i64) -> f64 {
        return m::sqrt(((a_6388 * a_6388) + ((b_6389 * b_6389) as f64)));
    }

    fn f_cabin_909(&self) -> R<S39> {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut sv_6417: Ta<u8> = <Ta<u8>>::u();
        let mut x_6418: i64 = 0;
        let mut y_6419: i64 = 0;
        let mut i_6420: i64 = 0;
        let mut j_6421: i64 = 0;
        let mut d_6422: f64 = f64::NAN;
        let mut an_6423: f64 = f64::NAN;
        let mut sc_6424: [f64; 4] = <[f64; 4]>::u();
        let mut R_6425: R<S39> = <R<S39>>::u();
        let mut lt_6427: f64 = f64::NAN;
        let mut i_2_9543: i64 = 0;
        let mut i_3_9544: i64 = 0;
        let mut i_4_9545: i64 = 0;
        let mut y_2_9546: i64 = 0;
        let mut y_3_9547: i64 = 0;
        let mut x_3_9549: i64 = 0;
        let mut x_4_9550: f64 = f64::NAN;
        let mut d_3_9552: f64 = f64::NAN;
        let mut d_4_9553: f64 = f64::NAN;
        if self.g_ROOM_6299.get().some() {
            return self.g_ROOM_6299.get();
        }
        sv_6417 = self.g_fb_5.slice(f64::NAN, f64::NAN);
        sc_6424 = [self.g_clip_6.x0_.get(), self.g_clip_6.y0_.get(), self.g_clip_6.x1_.get(), self.g_clip_6.y1_.get()];
        R_6425 = R::new(S39 { p_: JC::new(Arr::<f64>::of(vec![])), c_: JC::new(Arr::<f64>::of(vec![])), lv_: JC::new(Arr::<f64>::of(vec![])), wv_: JC::new(Arr::<f64>::of(vec![])), n_: JC::new(Arr::<f64>::of(vec![])), m_: JC::new(Arr::<f64>::of(vec![])), ca_: JC::new(Arr::<f64>::of(vec![])) });
        self.f_noClip_19();
        self.f_rect_617(0, 0.0, 128, 64.0, &Arr::of(vec![124.0, 192.0, 196.0]), f64::NAN);
        self.f_rect_617(0, 0.0, 128, 3.0, &Arr::of(vec![108.0, 176.0, 184.0]), f64::NAN);
        self.f_hl_618_0(0, 3, 128, &Arr::of(vec![152.0, 212.0, 212.0]), f64::NAN);
        self.f_vl_619_0(20, 4, 44, &Arr::of(vec![108.0, 176.0, 184.0]), f64::NAN);
        self.f_vl_619_0(21, 4, 44, &Arr::of(vec![144.0, 204.0, 208.0]), f64::NAN);
        i_6420 = 0;;
        'l1: while (i_6420 < 4) {
            self.f_px_616_3(23, (8 + (i_6420 * 11)), [168.0, 224.0, 220.0], f64::NAN);
            i_6420 = i_6420 + 1;
        }
        self.f_rect_617(0, 40.0, 128, 24.0, &Arr::of(vec![104.0, 176.0, 188.0]), f64::NAN);
        self.f_hl_618_0(0, 39, 128, &Arr::of(vec![160.0, 220.0, 216.0]), f64::NAN);
        self.f_hl_618_0(0, 40, 128, &Arr::of(vec![88.0, 152.0, 168.0]), f64::NAN);
        self.f_rect_617(3, 0.0, 5, 48.0, &Arr::of(vec![232.0, 140.0, 104.0]), f64::NAN);
        self.f_vl_619_0(3, 0, 48, &Arr::of(vec![255.0, 184.0, 144.0]), f64::NAN);
        self.f_vl_619_0(4, 0, 48, &Arr::of(vec![248.0, 164.0, 124.0]), f64::NAN);
        self.f_vl_619_0(7, 0, 48, &Arr::of(vec![192.0, 108.0, 84.0]), f64::NAN);
        (Arr::<[f64; 2]>::of(vec![[13.0, 3.0], [36.0, 3.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut z_6428: [f64; 2] = b0_;         self.f_rect_617(2, z_6428[0], 7, z_6428[1], &Arr::of(vec![244.0, 196.0, 104.0]), f64::NAN);
        self.f_hl_618_1(2, z_6428[0], 7, &Arr::of(vec![255.0, 228.0, 160.0]), f64::NAN);
        self.f_hl_618_1(2, ((z_6428[0] + z_6428[1]) - 1.0), 7, &Arr::of(vec![192.0, 140.0, 76.0]), f64::NAN);
 });
        self.f_rect_617(8, 26.0, 4, 3.0, &Arr::of(vec![244.0, 196.0, 104.0]), f64::NAN);
        self.f_rect_617(9, 36.0, 3, 2.0, &Arr::of(vec![244.0, 196.0, 104.0]), f64::NAN);
        self.f_px_616_3(11, 35, [255.0, 228.0, 160.0], f64::NAN);
        self.f_rect_617(0, 48.0, 45, 2.0, &Arr::of(vec![255.0, 212.0, 132.0]), f64::NAN);
        self.f_hl_618_0(0, 48, 45, &Arr::of(vec![255.0, 240.0, 184.0]), f64::NAN);
        self.f_hl_618_0(0, 50, 45, &Arr::of(vec![192.0, 140.0, 80.0]), f64::NAN);
        self.f_rect_617(0, 51.0, 60, 13.0, &Arr::of(vec![76.0, 148.0, 172.0]), f64::NAN);
        self.f_hl_618_0(0, 51, 60, &Arr::of(vec![60.0, 124.0, 152.0]), f64::NAN);
        self.f_vl_619_0(22, 51, 13, &Arr::of(vec![60.0, 124.0, 152.0]), f64::NAN);
        self.f_vl_619_0(23, 51, 13, &Arr::of(vec![104.0, 176.0, 192.0]), f64::NAN);
        self.f_hl_618_0(0, 57, 22, &Arr::of(vec![64.0, 128.0, 152.0]), f64::NAN);
        self.f_rect_617(8, 54.0, 5, 1.0, &Arr::of(vec![236.0, 196.0, 120.0]), f64::NAN);
        self.f_rect_617(8, 60.0, 5, 1.0, &Arr::of(vec![236.0, 196.0, 120.0]), f64::NAN);
        self.f_rect_617(27, 56.0, 1, 4.0, &Arr::of(vec![236.0, 196.0, 120.0]), f64::NAN);
        self.f_rect_617(13, 46.0, 15, 2.0, &Arr::of(vec![255.0, 244.0, 216.0]), f64::NAN);
        self.f_hl_618_0(14, 45, 13, &Arr::of(vec![244.0, 228.0, 192.0]), f64::NAN);
        self.f_rect_617(11, 44.0, 3, 4.0, &Arr::of(vec![255.0, 250.0, 236.0]), f64::NAN);
        self.f_vl_619_0(13, 44, 4, &Arr::of(vec![216.0, 196.0, 168.0]), f64::NAN);
        self.f_rect_617(26, 44.0, 3, 4.0, &Arr::of(vec![255.0, 250.0, 236.0]), f64::NAN);
        self.f_vl_619_0(26, 44, 4, &Arr::of(vec![216.0, 196.0, 168.0]), f64::NAN);
        self.f_hl_618_0(15, 46, 4, &Arr::of(vec![120.0, 188.0, 200.0]), f64::NAN);
        self.f_hl_618_0(20, 46, 5, &Arr::of(vec![120.0, 188.0, 200.0]), f64::NAN);
        self.f_hl_618_0(17, 47, 5, &Arr::of(vec![232.0, 140.0, 120.0]), f64::NAN);
        self.f_rect_617(86, 51.0, 42, 13.0, &Arr::of(vec![76.0, 148.0, 172.0]), f64::NAN);
        self.f_rect_617(94, 50.0, 34, 1.0, &Arr::of(vec![255.0, 212.0, 132.0]), f64::NAN);
        self.f_hl_618_0(86, 51, 42, &Arr::of(vec![60.0, 124.0, 152.0]), f64::NAN);
        self.f_vl_619_0(116, 52, 12, &Arr::of(vec![64.0, 128.0, 152.0]), f64::NAN);
        i_2_9543 = 0;;
        'l2: while (i_2_9543 < 4) {
            self.f_hl_618_0(118, (54 + (i_2_9543 * 2)), 8, &(if ((i_2_9543 % 2) != 0) { Arr::of(vec![60.0, 124.0, 152.0]) } else { Arr::of(vec![60.0, 124.0, 152.0]) }), f64::NAN);
            i_2_9543 = i_2_9543 + 1;
        }
        self.f_rect_617(105, 59.0, 3, 3.0, &Arr::of(vec![255.0, 212.0, 132.0]), f64::NAN);
        self.f_px_616_3(107, 61, [192.0, 140.0, 80.0], f64::NAN);
        self.f_rect_617(110, 59.0, 3, 3.0, &Arr::of(vec![255.0, 212.0, 132.0]), f64::NAN);
        self.f_px_616_3(112, 61, [192.0, 140.0, 80.0], f64::NAN);
        self.f_rect_617(119, 0.0, 3, 52.0, &Arr::of(vec![232.0, 140.0, 104.0]), f64::NAN);
        self.f_vl_619_0(119, 0, 52, &Arr::of(vec![255.0, 184.0, 144.0]), f64::NAN);
        self.f_vl_619_0(121, 0, 52, &Arr::of(vec![192.0, 108.0, 84.0]), f64::NAN);
        self.f_rect_617(118, 25.0, 5, 2.0, &Arr::of(vec![244.0, 196.0, 104.0]), f64::NAN);
        self.f_rect_617(118, 40.0, 5, 2.0, &Arr::of(vec![244.0, 196.0, 104.0]), f64::NAN);
        self.f_dial_911(120.5, 17.5, 7.5, f64::NAN, f64::NAN);
        self.f_dial_911(121.0, 33.0, 5.6, f64::NAN, f64::NAN);
        y_6419 = 0;;
        'l3: while (y_6419 < 64) {
            x_6418 = 30;;
            'l4: while (x_6418 < 118) {
                d_6422 = self.f_hyp_903_0((((x_6418 as f64) + 0.5) - 74.0), (((y_6419 as f64) + 0.5) - 27.0));;
                if (d_6422 < 34.0) {
                    self.f_px_616_3(x_6418, y_6419, [1.0, 2.0, 3.0], f64::NAN);
                } else {
                    if (d_6422 < ((34 + 1) as f64)) {
                        self.f_px_616_3(x_6418, y_6419, [160.0, 92.0, 76.0], f64::NAN);
                    } else {
                        if (d_6422 < 39.0) {
                            lt_6427 = (((((x_6418 as f64) + 0.5) - 74.0) + (((y_6419 as f64) + 0.5) - 27.0)) / d_6422);
                            self.f_px_616_2(x_6418, y_6419, &self.f_mix_4(&(if (d_6422 < ((34 + 2) as f64)) { Arr::of(vec![200.0, 136.0, 80.0]) } else { Arr::of(vec![236.0, 172.0, 92.0]) }), &(if (lt_6427 < 0.0) { Arr::of(vec![255.0, 224.0, 152.0]) } else { Arr::of(vec![184.0, 116.0, 68.0]) }), m::min(1.0, (m::abs(lt_6427) * 0.6))), f64::NAN);
                        } else {
                            if (d_6422 < ((39 + 1) as f64)) {
                                self.f_px_616_3(x_6418, y_6419, (if (y_6419 > 47) { [60.0, 124.0, 152.0] } else { [88.0, 152.0, 168.0] }), f64::NAN);
                            }
                        }
                    }
                }
                x_6418 = x_6418 + 1;
            }
            y_6419 = y_6419 + 1;
        }
        i_3_9544 = 0;;
        'l5: while (i_3_9544 < 16) {
            an_6423 = ((((i_3_9544 as f64) + 0.5) / 16.0) * 6.283185307179586);;
            x_3_9549 = i64f(m::round((74.0 + (m::cos(an_6423) * 36.9))));;
            y_2_9546 = i64f(m::round((27.0 + (m::sin(an_6423) * 36.9))));;
            self.f_rect_617((x_3_9549 - 1), ((y_2_9546 - 1) as f64), 2, 2.0, &Arr::of(vec![255.0, 244.0, 204.0]), f64::NAN);
            self.f_px_616_3(x_3_9549, y_2_9546, [200.0, 136.0, 80.0], f64::NAN);
            i_3_9544 = i_3_9544 + 1;
        }
        i_4_9545 = 0;;
        'l6: while (i_4_9545 < (128 * 64)) {
            'c6: {
                j_6421 = (i_4_9545 * 3);;
                if (((l_g_fb_5.geti(j_6421) == 1) && (l_g_fb_5.geti((j_6421 + 1)) == 2)) && (l_g_fb_5.geti((j_6421 + 2)) == 3)) {
                    break 'c6;
                }
                x_4_9550 = ((i_4_9545 % 128) as f64);;
                y_3_9547 = (i32f(((i_4_9545 as f64) / 128.0)) | i32i(0));;
                let _ = R_6425.p_.r().push((j_6421 as f64));
                let _ = { let t0 = R_6425.c_.get(); t0.push((l_g_fb_5.geti(j_6421) as f64)); t0.push((l_g_fb_5.geti((j_6421 + 1)) as f64)); t0.push((l_g_fb_5.geti((j_6421 + 2)) as f64)); t0.len() };
                d_3_9552 = self.f_hyp_903_0((x_4_9550 - 25.0), (((y_3_9547 - 40) as f64) * 1.1));;
                let _ = R_6425.lv_.get().push(m::max(self.f_clamp_2_0((1.1 - (d_3_9552 / 46.0)), 0, 1), (0.5 * self.f_clamp_2_0((1.0 - (self.f_hyp_903_3((x_4_9550 - 120.0), (y_3_9547 - 44)) / 34.0)), 0, 1))));
                d_4_9553 = self.f_hyp_903_0(((x_4_9550 + 0.5) - 74.0), (((y_3_9547 as f64) + 0.5) - 27.0));;
                let _ = R_6425.wv_.get().push((if (d_4_9553 < 39.0) { 0.5 } else { (0.36 * self.f_clamp_2_0((1.0 - ((d_4_9553 - 39.0) / 40.0)), 0, 1)) }));
                let _ = R_6425.n_.get().push((i64f(m::round(((((x_4_9550 * 0.21) + ((y_3_9547 as f64) * 0.52)) + (1.4 * self.f_vn_904((x_4_9550 / 9.0), ((y_3_9547 as f64) / 7.0), 3))) * 10.2))) as f64));
                let _ = R_6425.m_.get().push((i64f(m::round((((((x_4_9550 * 0.4) - ((y_3_9547 as f64) * 0.27)) + (1.8 * self.f_vn_904((x_4_9550 / 7.0), ((y_3_9547 as f64) / 9.0), 8))) * 10.2) + 640.0))) as f64));
                let _ = R_6425.ca_.r().push((if (d_4_9553 < ((39 + 1) as f64)) { 0.6 } else { (if ((y_3_9547 < 18) && (x_4_9550 < 62.0)) { 0.3 } else { 0.55 }) }));
            }
            i_4_9545 = i_4_9545 + 1;
        }
        self.g_fb_5.put(&sv_6417, f64::NAN);
        self.g_clip_6.x0_.set(sc_6424[0]);;
        self.g_clip_6.y0_.set(sc_6424[1]);;
        self.g_clip_6.x1_.set(sc_6424[2]);;
        self.g_clip_6.y1_.set(sc_6424[3]);;
        R_6425.p_.set(R_6425.p_.r().conv::<i32>());;
        R_6425.n_.set(R_6425.n_.r().conv::<i32>());;
        R_6425.m_.set(R_6425.m_.r().conv::<i32>());;
        R_6425.c_.set(R_6425.c_.r().conv::<f32>());;
        R_6425.lv_.set(R_6425.lv_.r().conv::<f32>());;
        R_6425.wv_.set(R_6425.wv_.r().conv::<f32>());;
        R_6425.ca_.set(R_6425.ca_.r().conv::<f32>());;
        return { let a_ = R_6425.clone(); self.g_ROOM_6299.set(a_.clone()); a_ };
    }

    fn f_roomBlit_912(&self, R_6438: &R<S39>, r_6439: [f64; 3], w_6440: [f64; 3], b_6441: [f64; 3], q_6442: f64, t_6443: f64) {
        let l_g_SN_6298 = self.g_SN_6298.sl();
        let mut f_6444: Ta<u8> = <Ta<u8>>::u();
        let mut n_6445: i64 = 0;
        let mut i_6446: i64 = 0;
        let mut j_6447: f64 = f64::NAN;
        let mut k_6448: i64 = 0;
        let mut l_6449: f64 = f64::NAN;
        let mut g_6450: f64 = f64::NAN;
        let mut s_6451: f64 = f64::NAN;
        let mut r0_6452: f64 = f64::NAN;
        let mut r1_6453: f64 = f64::NAN;
        let mut r2_6454: f64 = f64::NAN;
        let mut w0_6455: f64 = f64::NAN;
        let mut w1_6456: f64 = f64::NAN;
        let mut w2_6457: f64 = f64::NAN;
        let mut b0_6458: f64 = f64::NAN;
        let mut b1_6459: f64 = f64::NAN;
        let mut b2_6460: f64 = f64::NAN;
        let mut ta_6461: i64 = 0;
        let mut tb_6462: i64 = 0;
        let mut fa_6463: f64 = f64::NAN;
        let mut fb1_6464: f64 = f64::NAN;
        let mut u_6465: f64 = f64::NAN;
        let mut u_2_9563: f64 = f64::NAN;
        let mut u_3_9564: f64 = f64::NAN;
        let mut s_2_9566: f64 = f64::NAN;
        let mut s_3_9567: f64 = f64::NAN;
        f_6444 = self.g_fb_5.clone();
        n_6445 = R_6438.p_.r().len();
        r0_6452 = r_6439[0];
        r1_6453 = r_6439[1];
        r2_6454 = r_6439[2];
        w0_6455 = w_6440[0];
        w1_6456 = w_6440[1];
        w2_6457 = w_6440[2];
        b0_6458 = b_6441[0];
        b1_6459 = b_6441[1];
        b2_6460 = b_6441[2];
        ta_6461 = (i32f((t_6443 * 7.0)) | i32i(0));
        tb_6462 = (i32f((t_6443 * 5.0)) | i32i(0));
        fa_6463 = ((t_6443 * 7.0) - (ta_6461 as f64));
        fb1_6464 = ((t_6443 * 5.0) - (tb_6462 as f64));
        i_6446 = 0;; k_6448 = 0;;
        'l1: while (i_6446 < n_6445) {
            j_6447 = R_6438.p_.r().get(i_6446);;
            l_6449 = R_6438.lv_.r().get(i_6446);;
            g_6450 = R_6438.wv_.r().get(i_6446);;
            if (g_6450 > 0.01) {
                u_6465 = (R_6438.n_.r().get(i_6446) + (ta_6461 as f64));;
                s_6451 = l_g_SN_6298.get((i32f(u_6465) & i32i(63)));;
                s_6451 = (s_6451 + ((l_g_SN_6298.get((i32f((u_6465 + 1.0)) & i32i(63))) - s_6451) * fa_6463));;
                u_2_9563 = (R_6438.m_.r().get(i_6446) - (tb_6462 as f64));;
                u_3_9564 = (l_g_SN_6298.get((i32f(u_2_9563) & i32i(63))) + ((l_g_SN_6298.get((i32f((u_2_9563 - 1.0)) & i32i(63))) - l_g_SN_6298.get((i32f(u_2_9563) & i32i(63)))) * fb1_6464));;
                s_6451 = (s_6451 + u_3_9564);;
                s_2_9566 = (if (s_6451 < 0.0) { (-s_6451) } else { s_6451 });;
                s_3_9567 = (if (s_2_9566 < 0.55) { (((0.55 - s_2_9566) * 2.6) * R_6438.ca_.r().get(i_6446)) } else { 0.0 });;
                g_6450 = (g_6450 * (0.75 + (q_6442 * s_3_9567)));;
            }
            f_6444.setf(j_6447, m::min(255.0, (R_6438.c_.r().get(k_6448) * ((r0_6452 + (w0_6455 * l_6449)) + (b0_6458 * g_6450)))));;
            f_6444.setf((j_6447 + 1.0), m::min(255.0, (R_6438.c_.r().get((k_6448 + 1)) * ((r1_6453 + (w1_6456 * l_6449)) + (b1_6459 * g_6450)))));;
            f_6444.setf((j_6447 + 2.0), m::min(255.0, (R_6438.c_.r().get((k_6448 + 2)) * ((r2_6454 + (w2_6457 * l_6449)) + (b2_6460 * g_6450)))));;
            i_6446 = i_6446 + 1; k_6448 = (k_6448 + 3);;
        }
    }

    fn f_limb2_907(&self, x0_6406: f64, y0_6407: f64, x1_6408: f64, y1_6409: f64, c_6410: &Arr<f64>, wd_6411: i64) {
        let mut n_6412: i64 = 0;
        let mut z_6413: i64 = 0;
        n_6412 = 1.max(i64f(m::round(m::max(m::abs((x1_6408 - x0_6406)), m::abs((y1_6409 - y0_6407))))));
        z_6413 = 0;;
        'l1: while (z_6413 <= n_6412) {
            self.f_rect_617(i64f(m::round((x0_6406 + (((x1_6408 - x0_6406) * (z_6413 as f64)) / (n_6412 as f64))))), (i64f(m::round((y0_6407 + (((y1_6409 - y0_6407) * (z_6413 as f64)) / (n_6412 as f64))))) as f64), wd_6411, (wd_6411 as f64), &c_6410, f64::NAN);
            z_6413 = z_6413 + 1;
        }
    }

    fn f_puff_983(&self, x_7009: i64, y_7010: i64, q_7011: f64, c_7012: &Arr<f64>, sd_7013: i64, w_7014: i64) {
        let mut i_7015: i64 = 0;
        let mut u_7016: f64 = f64::NAN;
        i_7015 = 0;;
        'l1: while (i_7015 < 6) {
            'c1: {
                u_7016 = (q_7011 - ((i_7015 as f64) * 0.09));
                if ((u_7016 <= 0.0) || (u_7016 >= 1.0)) {
                    break 'c1;
                }
                self.f_gp_906_0((((x_7009 as f64) + (u_7016 * (w_7014 as f64))) + (m::sin((((u_7016 * 6.0) + ((i_7015 * 2) as f64)) + (sd_7013 as f64))) * (0.4 + (u_7016 * 1.6)))), (((y_7010 as f64) - (u_7016 * 13.0)) - ((i32i(i_7015) & i32i(1)) as f64)), (if (u_7016 < 0.25) { 1 } else { (2 + (i32i((i_7015 + sd_7013)) & i32i(1))) }), (if (u_7016 < 0.25) { 1 } else { 2 }), &c_7012, ((0.55 * (1.0 - u_7016)) * m::min(1.0, (u_7016 * 6.0))));
            }
            i_7015 = i_7015 + 1;
        }
    }

    fn f_gp_906_3(&self, x_6400: f64, y_6401: i64, w_6402: i64, h_6403: i64, c_6404: &Arr<f64>, a_6405: f64) {
        self.f_rect_617(i64f(m::round(x_6400)), (y_6401 as f64), w_6402, (h_6403 as f64), &c_6404, a_6405);
    }

    fn f_needle_982(&self, cx_7004: f64, cy_7005: f64, a_7006: f64, l_7007: f64, c_7008: &Arr<f64>) {
        self.f_limb2_907(cx_7004, cy_7005, (cx_7004 + (m::cos(a_7006) * l_7007)), (cy_7005 + (m::sin(a_7006) * l_7007)), &c_7008, 1);
    }

    fn f_lite_913_5(&self, cx_6466: i64, cy_6467: i64, rx_6468: i64, ry_6469: i64, g_6470: f64, r1_6471: f64, g1_6472: f64, b1_6473: f64) {
        let mut ya_6474: i64 = 0;
        let mut yb_6475: i64 = 0;
        let mut xa_6476: i64 = 0;
        let mut xb_6477: i64 = 0;
        let mut x_6478: i64 = 0;
        let mut y_6479: i64 = 0;
        let mut d_6480: f64 = f64::NAN;
        let mut v_6481: f64 = f64::NAN;
        let mut i_6482: i64 = 0;
        let mut f_6483: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9572: f64 = f64::NAN;
        if (g_6470 < 0.02) {
            return;
        }
        ya_6474 = 0.max((cy_6467 - ry_6469));
        yb_6475 = (64 - 1).min((cy_6467 + ry_6469));
        xa_6476 = 0.max((cx_6466 - rx_6468));
        xb_6477 = (128 - 1).min((cx_6466 + rx_6468));
        f_6483 = self.g_fb_5.clone();
        y_6479 = ya_6474;;
        'l1: while (y_6479 <= yb_6475) {
            v_6481 = (((y_6479 - cy_6467) as f64) / (ry_6469 as f64));;
            v_6481 = (v_6481 * v_6481);;
            x_6478 = xa_6476;; i_6482 = (((y_6479 * 128) + xa_6476) * 3);;
            'l2: while (x_6478 <= xb_6477) {
                'c2: {
                    d_6480 = (((x_6478 - cx_6466) as f64) / (rx_6468 as f64));;
                    d_2_9572 = ((1.0 - (d_6480 * d_6480)) - v_6481);;
                    if (d_2_9572 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9572 = (d_2_9572 * ((d_2_9572 * g_6470) * 255.0));;
                    f_6483.set(i_6482, m::min(255.0, ((f_6483.geti(i_6482) as f64) + (d_2_9572 * r1_6471))));;
                    f_6483.set((i_6482 + 1), m::min(255.0, ((f_6483.geti((i_6482 + 1)) as f64) + (d_2_9572 * g1_6472))));;
                    f_6483.set((i_6482 + 2), m::min(255.0, ((f_6483.geti((i_6482 + 2)) as f64) + (d_2_9572 * b1_6473))));;
                }
                x_6478 = x_6478 + 1; i_6482 = (i_6482 + 3);;
            }
            y_6479 = y_6479 + 1;
        }
    }

    fn f_es_985_2(&self, id_7028: Sym, v_7029: i64, r_7030: i64) -> f64 {
        let mut z_7031: Arr<f64> = <Arr<f64>>::u();
        let mut f_7032: f64 = f64::NAN;
        z_7031 = self.g_ST_6297.r().q_.r().get((id_7028.0 as f64));
        if !z_7031.clone().some() {
            z_7031 = { let t0 = (self.g_ST_6297.r().q_.get()); let t1 = id_7028; let t2 = Arr::<f64>::of(vec![((v_7029 as f64) + 1e-9), ((v_7029 as f64) + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_7032 = (1.0 - m::exp(((-self.g_DT_6295.get()) * { let t3 = (r_7030 as f64); if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_7031.get(0); let t5 = (t4 + (((v_7029 as f64) - z_7031.get(0)) * f_7032)); z_7031.set(0, t5);  };
        {  let t6 = z_7031.get(1); let t7 = (t6 + ((z_7031.get(0) - z_7031.get(1)) * f_7032)); z_7031.set(1, t7);  };
        return z_7031.get(1);
    }

    fn f_lite_913_6(&self, cx_6466: f64, cy_6467: i64, rx_6468: i64, ry_6469: i64, g_6470: f64, r1_6471: i64, g1_6472: f64, b1_6473: f64) {
        let mut ya_6474: i64 = 0;
        let mut yb_6475: i64 = 0;
        let mut xa_6476: i64 = 0;
        let mut xb_6477: i64 = 0;
        let mut x_6478: i64 = 0;
        let mut y_6479: i64 = 0;
        let mut d_6480: f64 = f64::NAN;
        let mut v_6481: f64 = f64::NAN;
        let mut i_6482: i64 = 0;
        let mut f_6483: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9572: f64 = f64::NAN;
        if (g_6470 < 0.02) {
            return;
        }
        ya_6474 = 0.max((cy_6467 - ry_6469));
        yb_6475 = (64 - 1).min((cy_6467 + ry_6469));
        xa_6476 = 0.max(i64f(m::ceil((cx_6466 - (rx_6468 as f64)))));
        xb_6477 = (128 - 1).min(i64f(m::floor((cx_6466 + (rx_6468 as f64)))));
        f_6483 = self.g_fb_5.clone();
        y_6479 = ya_6474;;
        'l1: while (y_6479 <= yb_6475) {
            v_6481 = (((y_6479 - cy_6467) as f64) / (ry_6469 as f64));;
            v_6481 = (v_6481 * v_6481);;
            x_6478 = xa_6476;; i_6482 = (((y_6479 * 128) + xa_6476) * 3);;
            'l2: while (x_6478 <= xb_6477) {
                'c2: {
                    d_6480 = (((x_6478 as f64) - cx_6466) / (rx_6468 as f64));;
                    d_2_9572 = ((1.0 - (d_6480 * d_6480)) - v_6481);;
                    if (d_2_9572 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9572 = (d_2_9572 * ((d_2_9572 * g_6470) * 255.0));;
                    f_6483.set(i_6482, m::min(255.0, ((f_6483.geti(i_6482) as f64) + (d_2_9572 * (r1_6471 as f64)))));;
                    f_6483.set((i_6482 + 1), m::min(255.0, ((f_6483.geti((i_6482 + 1)) as f64) + (d_2_9572 * g1_6472))));;
                    f_6483.set((i_6482 + 2), m::min(255.0, ((f_6483.geti((i_6482 + 2)) as f64) + (d_2_9572 * b1_6473))));;
                }
                x_6478 = x_6478 + 1; i_6482 = (i_6482 + 3);;
            }
            y_6479 = y_6479 + 1;
        }
    }

    fn f_parts_984(&self, G_7017: &R<S10>) {
        let mut t_7018: f64 = f64::NAN;
        let mut R1_7019: FnV<dyn Fn(&W, &Arr<f64>, f64) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>, f64) -> Arr<f64> + '_>>::u();
        let mut g_7020: Ta<f64> = <Ta<f64>>::u();
        let mut i_7021: i64 = 0;
        let mut x_7022: i64 = 0;
        let mut y_7023: i64 = 0;
        let mut q_7024: Arr<f64> = <Arr<f64>>::u();
        let mut a_7025: f64 = f64::NAN;
        let mut c_7026: Arr<f64> = <Arr<f64>>::u();
        let mut on_7027: f64 = f64::NAN;
        let mut c_2_9856: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_9857: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_9858: Arr<f64> = <Arr<f64>>::u();
        let mut c_5_9859: Arr<f64> = <Arr<f64>>::u();
        let mut c_6_9860: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9861: f64 = f64::NAN;
        let mut q_3_9862: f64 = f64::NAN;
        let mut q_4_9863: f64 = f64::NAN;
        let mut q_5_9864: f64 = f64::NAN;
        let mut q_6_9865: i64 = 0;
        let mut q_7_9866: f64 = f64::NAN;
        let mut y_2_9867: i64 = 0;
        let mut y_3_9868: f64 = f64::NAN;
        let mut y_4_9869: i64 = 0;
        let mut x_3_9871: i64 = 0;
        let mut x_4_9872: i64 = 0;
        let mut x_5_9873: f64 = f64::NAN;
        let mut x_6_9874: i64 = 0;
        let mut x_7_9875: f64 = f64::NAN;
        let mut a_3_9877: f64 = f64::NAN;
        let mut a_4_9878: f64 = f64::NAN;
        let mut a_5_9879: f64 = f64::NAN;
        let mut a_6_9880: f64 = f64::NAN;
        let mut a_7_9881: f64 = f64::NAN;
        let mut a_8_9882: f64 = f64::NAN;
        let mut a_9_9883: f64 = f64::NAN;
        let mut a_10_9884: f64 = f64::NAN;
        let mut i_2_9885: f64 = f64::NAN;
        let mut i_3_9886: i64 = 0;
        let mut i_4_9887: i64 = 0;
        let mut i_5_9888: i64 = 0;
        let mut i_6_9889: i64 = 0;
        t_7018 = self.g_TT_6294.get();
        R1_7019 = G_7017.R1_.get();
        g_7020 = G_7017.g_.get();
        c_7026 = (R1_7019.f())(self, &(Arr::of(vec![240.0, 92.0, 92.0])), 0.6);;
        q_7024 = (R1_7019.f())(self, &(Arr::of(vec![255.0, 156.0, 144.0])), 0.6);;
        y_7023 = (-7);;
        'l1: while (y_7023 <= 7) {
            x_7022 = (-7);;
            'l2: while (x_7022 <= 7) {
                a_7025 = self.f_hyp_903_2(x_7022, y_7023);;
                if ((a_7025 < 7.3) && (a_7025 > 5.3)) {
                    self.f_px_616_2((12 + x_7022), (27 + y_7023), &(if ((x_7022 + y_7023) < (-3)) { q_7024.clone() } else { c_7026.clone() }), f64::NAN);
                }
                x_7022 = x_7022 + 1;
            }
            y_7023 = y_7023 + 1;
        }
        i_7021 = 0;;
        'l3: while (i_7021 < 3) {
            a_3_9877 = ((((i_7021 as f64) * 3.141592653589793) / 3.0) + (3.141592653589793 / 6.0));;
            self.f_limb2_907((12.0 - (m::cos(a_3_9877) * 5.0)), (27.0 - (m::sin(a_3_9877) * 5.0)), (12.0 + (m::cos(a_3_9877) * 5.0)), (27.0 + (m::sin(a_3_9877) * 5.0)), &c_7026, 1);
            i_7021 = i_7021 + 1;
        }
        self.f_rect_617(11, 26.0, 3, 3.0, &(R1_7019.f())(self, &(Arr::of(vec![255.0, 208.0, 112.0])), 0.6), f64::NAN);
        self.f_px_616_2(11, 26, &(R1_7019.f())(self, &(Arr::of(vec![255.0, 240.0, 192.0])), 0.6), f64::NAN);
        q_2_9861 = ((t_7018 % (7.0 - (g_7020.get(16) * 3.0))) / 3.2);;
        c_2_9856 = self.f_mix_4(&(R1_7019.f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])), 0.4), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);;
        if (q_2_9861 < 1.5) {
            self.f_puff_983(12, 35, q_2_9861, &c_2_9856, 1, 5);
            self.f_puff_983(12, 35, (q_2_9861 - 0.25), &c_2_9856, 4, 6);
        }
        self.f_rect_617(4, 43.0, 5, 5.0, &(R1_7019.f())(self, &(Arr::of(vec![216.0, 228.0, 240.0])), 0.6), f64::NAN);
        self.f_hl_618_0(3, 43, 7, &(R1_7019.f())(self, &(Arr::of(vec![248.0, 252.0, 255.0])), 0.6), f64::NAN);
        self.f_vl_619_0(8, 44, 4, &(R1_7019.f())(self, &(Arr::of(vec![160.0, 176.0, 204.0])), 0.5), f64::NAN);
        self.f_hl_618_0(4, 45, 5, &(R1_7019.f())(self, &(Arr::of(vec![88.0, 144.0, 216.0])), 0.5), f64::NAN);
        a_4_9878 = g_7020.get(15);;
        if (a_4_9878 > 0.1) {
            i_2_9885 = (2.4 - (1.7 * m::min(1.0, a_4_9878)));;
            self.g_ST_6297.r().lk_.set(((self.g_ST_6297.r().lk_.get() + (self.g_DT_6295.get() / i_2_9885)) % 1.0));;
            q_3_9862 = self.g_ST_6297.r().lk_.get();;
            if (q_3_9862 < 0.4) {
                self.f_rect_617(6, 39.0, 1, ((1 + (if (q_3_9862 > 0.2) { 1 } else { 0 })) as f64), &G_7017.wc_.get(), f64::NAN);
            } else {
                if (q_3_9862 < 0.6) {
                    self.f_rect_617(6, ((39 + i64f(m::round(((q_3_9862 - 0.4) * 20.0)))) as f64), 1, 2.0, &G_7017.wc_.get(), f64::NAN);
                } else {
                    if (q_3_9862 < 0.9) {
                        q_4_9863 = ((q_3_9862 - 0.6) / 0.3);;
                        self.f_gp_906_0((5.0 - (q_4_9863 * 3.0)), (42.0 - ((10.0 * q_4_9863) * (1.0 - q_4_9863))), 1, 1, &G_7017.wc_.get(), f64::NAN);
                        self.f_gp_906_0((7.0 + (q_4_9863 * 3.0)), (42.0 - ((12.0 * q_4_9863) * (1.0 - q_4_9863))), 1, 1, &G_7017.wc_.get(), f64::NAN);
                    }
                }
            }
        }
        self.f_rect_617(33, 43.0, 4, 5.0, &(R1_7019.f())(self, &(Arr::of(vec![255.0, 136.0, 120.0])), 0.7), f64::NAN);
        self.f_hl_618_0(33, 43, 4, &(R1_7019.f())(self, &(Arr::of(vec![255.0, 244.0, 228.0])), 0.7), f64::NAN);
        self.f_vl_619_0(36, 44, 4, &(R1_7019.f())(self, &(Arr::of(vec![208.0, 92.0, 96.0])), 0.6), f64::NAN);
        self.f_px_616_2(32, 44, &(R1_7019.f())(self, &(Arr::of(vec![255.0, 136.0, 120.0])), 0.7), f64::NAN);
        self.f_px_616_2(31, 45, &(R1_7019.f())(self, &(Arr::of(vec![255.0, 136.0, 120.0])), 0.7), f64::NAN);
        self.f_px_616_2(32, 46, &(R1_7019.f())(self, &(Arr::of(vec![255.0, 136.0, 120.0])), 0.7), f64::NAN);
        i_3_9886 = 0;;
        'l4: while (i_3_9886 < 6) {
            self.f_gp_906_3((34.5 + (m::sin(((t_7018 * 1.3) + ((i_3_9886 as f64) * 0.9))) * (0.4 + ((i_3_9886 as f64) * 0.15)))), (41 - i_3_9886), 1, 1, &Arr::of(vec![255.0, 255.0, 255.0]), (0.5 - ((i_3_9886 as f64) * 0.07)));
            i_3_9886 = i_3_9886 + 1;
        }
        { let t0 = self.g_ST_6297.get(); let t1 = t0.pn_.get(); let t2 = (t1 + ((self.f_clamp_2_0((self.g_RL_6289.get() * 160.0), (-6), 6) - self.g_ST_6297.r().pn_.get()) * m::min(1.0, (self.g_DT_6295.get() * 1.6)))); t0.pn_.set(t2);  };
        x_3_9871 = i64f(m::round((17.0 + (self.g_ST_6297.r().pn_.get() * 0.6))));;
        self.f_rect_617(x_3_9871, 44.0, 6, 1.0, &(R1_7019.f())(self, &(Arr::of(vec![255.0, 200.0, 80.0])), 0.8), f64::NAN);
        self.f_px_616_2((x_3_9871 + 6), 44, &(R1_7019.f())(self, &(Arr::of(vec![255.0, 240.0, 216.0])), 0.8), f64::NAN);
        self.f_px_616_2((x_3_9871 - 1), 44, &(R1_7019.f())(self, &(Arr::of(vec![240.0, 112.0, 128.0])), 0.8), f64::NAN);
        c_3_9857 = (R1_7019.f())(self, &(Arr::of(vec![76.0, 72.0, 112.0])), 0.5);;
        a_5_9879 = ((((-2.7) + (self.f_clamp_2_0(((30.0 - self.g_WL_6291.get()) / 26.0), 0, 1) * 2.7)) + ((0.07 * m::sin((t_7018 * 7.3))) * (0.5 + (0.5 * m::sin((t_7018 * 0.7)))))) + (0.05 * m::sin((t_7018 * 1.1))));;
        self.f_needle_982(120.0, 17.0, a_5_9879, 4.6, &c_3_9857);
        self.f_rect_617(120, 17.0, 1, 1.0, &(R1_7019.f())(self, &(Arr::of(vec![240.0, 92.0, 92.0])), 0.5), f64::NAN);
        a_6_9880 = ((((-1.9) + (0.5 * m::sin((t_7018 * 0.43)))) + ((0.1 * m::sin((t_7018 * 9.0))) * m::max(0.0, m::sin((t_7018 * 0.9))))) + (g_7020.get(14) * 0.8));;
        self.f_needle_982(120.5, 32.5, a_6_9880, 3.0, &(R1_7019.f())(self, &(Arr::of(vec![216.0, 92.0, 92.0])), 0.5));
        q_5_9864 = self.f_es_985_0(Sym(168), self.f_clamp_2_0(((20.0 - self.g_WL_6291.get()) / 6.0), 0, 1), 1.2);;
        a_7_9881 = (0.55 + (0.45 * m::sin((t_7018 * 1.5))));;
        c_4_9858 = self.f_mix_4(&Arr::of(vec![88.0, 240.0, 168.0]), &Arr::of(vec![255.0, 176.0, 64.0]), q_5_9864);;
        y_2_9867 = (-4);;
        'l5: while (y_2_9867 <= 4) {
            x_4_9872 = (-4);;
            'l6: while (x_4_9872 <= 4) {
                i_4_9887 = ((x_4_9872 * x_4_9872) + (y_2_9867 * y_2_9867));;
                if (i_4_9887 < 19) {
                    self.f_px_616_2((120 + x_4_9872), (44 + y_2_9867), &(if (i_4_9887 > 10) { (R1_7019.f())(self, &((if ((x_4_9872 + y_2_9867) < 0) { Arr::of(vec![255.0, 220.0, 144.0]) } else { Arr::of(vec![192.0, 136.0, 80.0]) })), 0.4) } else { self.f_mix_4(&(R1_7019.f())(self, &(Arr::of(vec![96.0, 168.0, 144.0])), 0.4), &(if ((i_4_9887 < 3) || ((x_4_9872 + y_2_9867) < (-2))) { self.f_mix_4(&c_4_9858, &Arr::of(vec![255.0, 255.0, 255.0]), 0.45) } else { c_4_9858.clone() }), (0.45 + (a_7_9881 * 0.5))) }), f64::NAN);
                }
                x_4_9872 = x_4_9872 + 1;
            }
            y_2_9867 = y_2_9867 + 1;
        }
        self.f_lite_913_5(120, 44, 10, 9, (a_7_9881 * (0.12 + (0.24 * (G_7017.ni_.get() + (G_7017.du_.get() * 0.6))))), (c_4_9858.get(0) / 255.0), (c_4_9858.get(1) / 255.0), (c_4_9858.get(2) / 255.0));
        i_5_9888 = 0;;
        'l7: while (i_5_9888 < 3) {
            q_6_9865 = (if (m::sin(((t_7018 * (0.7 + ((i_5_9888 as f64) * 0.23))) + ((i_5_9888 * 2) as f64))) > 0.2) { 1 } else { 0 });;
            self.f_rect_617((101 + (i_5_9888 * 4)), 56.0, 2, 2.0, &self.f_mix_4(&(R1_7019.f())(self, &((Arr::<Arr<f64>>::of(vec![Arr::of(vec![96.0, 176.0, 144.0]), Arr::of(vec![208.0, 152.0, 88.0]), Arr::of(vec![200.0, 104.0, 112.0])])).get(i_5_9888)), 0.4), &(Arr::<Arr<f64>>::of(vec![Arr::of(vec![112.0, 255.0, 176.0]), Arr::of(vec![255.0, 208.0, 112.0]), Arr::of(vec![255.0, 128.0, 120.0])])).get(i_5_9888), (self.f_es_985_2(self.st.cat(Sym(114), self.st.num((i_5_9888 as f64))), q_6_9865, 5) * 0.8)), f64::NAN);
            i_5_9888 = i_5_9888 + 1;
        }
        on_7027 = self.f_clamp_2_0((G_7017.warm_.get() * 1.8), 0, 1);;
        a_8_9882 = (self.f_clamp_2_1((self.g_RL_6289.get() * 7.0), (-0.42), 0.42) + (0.04 * m::sin((t_7018 * 1.3))));;
        { let t3 = self.g_ST_6297.get(); let t4 = t3.la_.get(); let t5 = (t4 + ((a_8_9882 - self.g_ST_6297.r().la_.get()) * m::min(1.0, (self.g_DT_6295.get() * 3.0)))); t3.la_.set(t5);  };
        a_9_9883 = self.g_ST_6297.r().la_.get();;
        x_5_9873 = (25.0 + (m::sin(a_9_9883) * 24.0));;
        y_3_9868 = (m::cos(a_9_9883) * 24.0);;
        c_5_9859 = (R1_7019.f())(self, &(Arr::of(vec![80.0, 120.0, 156.0])), 0.2);;
        self.f_limb2_907(25.0, 0.0, x_5_9873, y_3_9868, &c_5_9859, 1);
        x_6_9874 = i64f(m::round(x_5_9873));;
        y_4_9869 = i64f(m::round(y_3_9868));;
        if (on_7027 > 0.04) {
            self.f_lite_913_6(((x_6_9874 as f64) + (((x_6_9874 - 25) as f64) * 0.9)), 44, 23, 14, ((on_7027 * 0.42) * (0.4 + (0.6 * (G_7017.ni_.get() + (G_7017.du_.get() * 0.7))))), 1, 0.72, 0.32);
            self.f_lite_913_0(x_6_9874, (y_4_9869 + 5), 11, 7, (on_7027 * 0.35), 1, 0.75, 0.35);
        }
        self.f_hl_618_0((x_6_9874 - 1), y_4_9869, 3, &(R1_7019.f())(self, &(Arr::of(vec![255.0, 212.0, 132.0])), 0.5), f64::NAN);
        self.f_hl_618_0((x_6_9874 - 2), (y_4_9869 + 1), 5, &(R1_7019.f())(self, &(Arr::of(vec![60.0, 156.0, 176.0])), 0.5), f64::NAN);
        self.f_hl_618_0((x_6_9874 - 3), (y_4_9869 + 2), 7, &(R1_7019.f())(self, &(Arr::of(vec![76.0, 176.0, 192.0])), 0.5), f64::NAN);
        self.f_hl_618_0((x_6_9874 - 4), (y_4_9869 + 3), 9, &(R1_7019.f())(self, &(Arr::of(vec![60.0, 156.0, 176.0])), 0.5), f64::NAN);
        self.f_hl_618_0((x_6_9874 - 2), (y_4_9869 + 4), 5, &self.f_mix_4(&(R1_7019.f())(self, &(Arr::of(vec![255.0, 244.0, 216.0])), 0.5), &Arr::of(vec![255.0, 240.0, 168.0]), on_7027), f64::NAN);
        self.f_hl_618_0((x_6_9874 - 1), (y_4_9869 + 5), 3, &self.f_mix_4(&(R1_7019.f())(self, &(Arr::of(vec![244.0, 228.0, 200.0])), 0.5), &Arr::of(vec![255.0, 248.0, 208.0]), on_7027), f64::NAN);
        q_7_9866 = self.f_es_985_1(Sym(169), (if (g_7020.get(16) > 0.6) { 1 } else { 0 }), 0.3);;
        if (q_7_9866 > 0.03) {
            c_6_9860 = self.f_mix_4(&(R1_7019.f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])), 0.3), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3);;
            i_6_9889 = 0;;
            'l8: while (i_6_9889 < 150) {
                'c8: {
                    a_10_9884 = (((-2.4) + (self.f_hsh_902_0(((i_6_9889 as f64) * 1.7)) * 4.8)) - (3.141592653589793 / 2.0));;
                    x_7_9875 = (35.0 + ((self.f_hsh_902_0(((i_6_9889 as f64) * 2.9)) * self.f_hsh_902_0(((i_6_9889 as f64) * 2.1))) * 4.0));;
                    if (self.f_hsh_902_0(((i_6_9889 as f64) * 5.3)) > q_7_9866) {
                        break 'c8;
                    }
                    self.f_gp_906_0((74.0 + (m::cos(a_10_9884) * x_7_9875)), (27.0 + (m::sin(a_10_9884) * x_7_9875)), (if (self.f_hsh_902_1((i_6_9889 * 7)) > 0.5) { 2 } else { 1 }), 1, &c_6_9860, 0.75);
                }
                i_6_9889 = i_6_9889 + 1;
            }
        }
    }

    fn f_frame_997(&self, G_7115: &R<S10>) {
        let mut g_7116: Ta<f64> = <Ta<f64>>::u();
        let mut q_7118: f64 = f64::NAN;
        let mut lr_7119: Arr<f64> = <Arr<f64>>::u();
        let mut wm_7120: f64 = f64::NAN;
        let mut wl_7121: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9904: f64 = f64::NAN;
        g_7116 = G_7115.g_.get();
        lr_7119 = G_7115.lr_.get();
        wm_7120 = G_7115.warm_.get();
        self.g_clip_6.x0_.set(39.0);;
        self.g_clip_6.x1_.set(109.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.y1_.set(62.0);;
        self.f_skyRows_954(&G_7115);
        self.f_heavens_961(&G_7115);
        self.f_shore_962(&G_7115);
        self.f_seaFill_919(&G_7115);
        self.f_sunPath_994(&G_7115);
        self.f_mist_995(&G_7115);
        self.f_whale_947(&G_7115);
        self.f_gateOver_999(&G_7115);
        self.f_rays_996(&G_7115);
        self.f_beam_921((G_7115.be_.get() * 0.42), (0.05 * m::sin((self.g_TT_6294.get() * 0.25))));
        self.f_berg_967(&G_7115);
        if (g_7116.get(11) > 0.01) {
            self.f_gateOver_999(&G_7115);
        }
        self.f_kelp_922(&G_7115, self.g_KEL_6312.get(3));
        self.f_kelp_922(&G_7115, self.g_KEL_6312.get(5));
        self.f_plankton_950(&G_7115);
        self.f_school_949(&G_7115);
        self.f_guest_948(&G_7115);
        q_7118 = ((self.g_TT_6294.get() % 13.0) / 13.0);;
        if (q_7118 < 0.6) {
            self.f_bubs_952(&G_7115, 71, (55.0 - (q_7118 * 6.0)), 5, 26, q_7118, 1.4);
        }
        self.f_kelp_922(&G_7115, self.g_KEL_6312.get(0));
        self.f_kelp_922(&G_7115, self.g_KEL_6312.get(1));
        self.f_kelp_922(&G_7115, self.g_KEL_6312.get(2));
        self.f_kelp_922(&G_7115, self.g_KEL_6312.get(4));
        self.f_rainIn_972(&G_7115);
        self.f_hail_974(&G_7115);
        self.f_flakes_975(&G_7115);
        self.f_skin_976(&G_7115);
        self.f_floes_968(&G_7115);
        self.f_slush_970(&G_7115);
        self.f_film_978(&G_7115);
        self.f_pane_981(&G_7115);
        self.f_noClip_19();
        {  let t0 = { let wm_7120 = wm_7120.clone(); let lr_7119 = lr_7119.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>, a1_: f64| -> Arr<f64> { { let mut h_7122: Arr<f64> = a0_.clone(); let mut l_7123: f64 = a1_;         let mut h_2_9905: Arr<f64> = <Arr<f64>>::u();
        let mut l_2_9906: f64 = f64::NAN;
        h_2_9905 = w_.f_C_1(&h_7122);;
        l_2_9906 = (l_7123 * wm_7120);;
        return Arr::<f64>::of(vec![((i32f(m::min(255.0, (h_2_9905.get(0) * ((lr_7119.get(0) / 200.0) + l_2_9906)))) | i32i(0)) as f64), ((i32f(m::min(255.0, (h_2_9905.get(1) * ((lr_7119.get(1) / 200.0) + (l_2_9906 * 0.74))))) | i32i(0)) as f64), ((i32f(m::min(255.0, (h_2_9905.get(2) * ((lr_7119.get(2) / 200.0) + (l_2_9906 * 0.4))))) | i32i(0)) as f64)]);
 } }); FnV::of(r_) }; G_7115.R1_.set(t0); };
        q_2_9904 = ((((0.34 + ((0.34 * g_7116.get(6)) * (0.4 + (g_7116.get(5) * 0.6)))) + (G_7115.fl_.get() * 0.5)) + (G_7115.au_.get() * 0.14)) + (G_7115.gl_.get() * 0.1));;
        wl_7121 = self.f_mix_4(&G_7115.w0_.get(), &G_7115.shc_.get(), (0.4 + (0.2 * G_7115.du_.get())));;
        self.f_roomBlit_912(&self.f_cabin_909(), [(lr_7119.get(0) / 200.0), (lr_7119.get(1) / 200.0), (lr_7119.get(2) / 200.0)], [(0.95 * wm_7120), (0.64 * wm_7120), (0.32 * wm_7120)], [((wl_7121.get(0) / 255.0) * q_2_9904), ((wl_7121.get(1) / 255.0) * q_2_9904), ((wl_7121.get(2) / 255.0) * q_2_9904)], ((0.35 + (0.75 * g_7116.get(6))) + (0.25 * G_7115.ni_.get())), self.g_TT_6294.get());
        self.f_parts_984(&G_7115);
    }

    fn f_anon_991(&self, c_7066: &R<S7>, o_7067: &R<S0>) {
        let mut k_7068: R<S9> = <R<S9>>::u();
        let mut t_7069: f64 = f64::NAN;
        let mut dt_7070: f64 = f64::NAN;
        let mut st_7071: R<S6> = <R<S6>>::u();
        let mut first_7072: bool = false;
        let mut q_7074: i64 = 0;
        let mut page_7075: Sym = Sym(0);
        let mut tn_7076: i64 = 0;
        let mut G_7077: R<S10> = <R<S10>>::u();
        k_7068 = self.f_wk_88(&c_7066, &o_7067);
        t_7069 = k_7068.t_.get();
        dt_7070 = k_7068.dt_.get();
        st_7071 = c_7066.st_.r().subm2_.get();
        first_7072 = !st_7071.clone().some();
        if first_7072 {
            st_7071 = { let t0 = c_7066.st_.get(); let t1 = self.f_newState_986(); t0.subm2_.set(t1.clone()); t1 };;
        }
        self.g_ST_6297.set(st_7071.clone());;
        self.g_TT_6294.set(t_7069);;
        self.g_DT_6295.set(dt_7070);;
        self.g_FIRST_6296.set(first_7072);;
        page_7075 = { let t2 = self.g_PGS_6373.dg(o_7067.page_.get()); if t2.some() { t2 } else { (if k_7068.storm_.get() { Sym(85) } else { (if k_7068.snow_.get() { Sym(80) } else { (if k_7068.rain_.get() { Sym(84) } else { (if (o_7067.wind_.get() >= 19.0) { Sym(89) } else { (if k_7068.cloudy_.get() { Sym(81) } else { Sym(69) }) }) }) }) }) } };
        tn_7076 = (if (o_7067.tod_.get() == Sym(134)) { 2 } else { (if (o_7067.tod_.get() == Sym(135)) { 1 } else { 0 }) });
        G_7077 = self.f_light_992(page_7075, tn_7076, dt_7070, t_7069);
        self.f_sea_990(&G_7077, first_7072);
        q_7074 = tn_7076;;
        self.f_frame_997(&G_7077);
    }

    fn f___frame_1001(&self, op_7135: f64, t_7136: f64, dt_7137: f64, tod_7138: Sym, wx_7139: Sym, wind_7140: f64, page_7141: Sym, haze_7142: f64, lights_7143: bool, k_7144: f64, tt_7145: f64, p_7146: f64) {
        let mut o_7147: R<S0> = <R<S0>>::u();
        if (op_7135 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), subm2_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7147 = R::new(S0 { tod_: Cell::new(tod_7138), wx_: Cell::new(wx_7139), wind_: Cell::new(wind_7140), haze_: Cell::new(haze_7142), lights_: Cell::new(lights_7143), future_: Cell::new(wx_7139), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7141) });
        self.g___c_308.t_.set(t_7136);;
        self.g___c_308.dt_.set(dt_7137);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_991(&self.g___c_308, &o_7147);
        self.f_noClip_19();
    }
}
