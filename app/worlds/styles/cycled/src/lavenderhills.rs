// Converted from the JS world "lavenderhills" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("lavenderhills.bin");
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
    lvn_: JC<R<S5>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), lvn_: Ld::ld(r) } } }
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
    wt_: JC<R<S11>>,
    first_: Cell<bool>,
    hw_: JC<Arr<f64>>,
    g_: JC<NMap<f64>>,
    sc_: Cell<Sym>,
    hr_: Cell<f64>,
    ka_: Cell<f64>,
    kh_: Cell<f64>,
    gt_: Cell<f64>,
    wp_: Cell<f64>,
    dd_: Cell<f64>,
    sd_: Cell<f64>,
    ac_: JC<R<S12>>,
    lm_: Cell<f64>,
    bow_: Cell<f64>,
    ld__: Cell<f64>,
    sfr_: JC<R<S13>>,
    dfa_: Cell<f64>,
    bi_: Cell<f64>,
    wn_: Cell<f64>,
    su_: Cell<f64>,
    wh_: JC<R<S14>>,
    sw__: JC<R<S15>>,
    pt__: JC<Arr<R<S16>>>,
    pa_: Cell<f64>,
    rn_: JC<Arr<R<S17>>>,
    rg_: JC<Arr<Arr<f64>>>,
    fk_: JC<Arr<R<S18>>>,
    hb_: JC<Arr<R<S19>>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), p_: Ld::ld(r), acc_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), smt_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sa_: Ld::ld(r), rot_: Ld::ld(r), cr_: Ld::ld(r), hot_: Ld::ld(r), tw_: Ld::ld(r), wt_: Ld::ld(r), first_: Ld::ld(r), hw_: Ld::ld(r), g_: Ld::ld(r), sc_: Ld::ld(r), hr_: Ld::ld(r), ka_: Ld::ld(r), kh_: Ld::ld(r), gt_: Ld::ld(r), wp_: Ld::ld(r), dd_: Ld::ld(r), sd_: Ld::ld(r), ac_: Ld::ld(r), lm_: Ld::ld(r), bow_: Ld::ld(r), ld__: Ld::ld(r), sfr_: Ld::ld(r), dfa_: Ld::ld(r), bi_: Ld::ld(r), wn_: Ld::ld(r), su_: Ld::ld(r), wh_: Ld::ld(r), sw__: Ld::ld(r), pt__: Ld::ld(r), pa_: Ld::ld(r), rn_: Ld::ld(r), rg_: Ld::ld(r), fk_: Ld::ld(r), hb_: Ld::ld(r) } } }
pub struct S6 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S38>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S7 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S8 {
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
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S9 {
    a_: Cell<f64>,
    n_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { a_: Ld::ld(r), n_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r) } } }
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
    ord: Ord_,
    /// downpour storm cloudy fog lightning partly windy rain sleet snow hail
    d: [Cell<f64>; 11],
    x: Extra<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S11: [Sym; 11] = [Sym(144), Sym(130), Sym(141), Sym(145), Sym(146), Sym(143), Sym(142), Sym(132), Sym(147), Sym(131), Sym(148)];
#[inline] fn K_S11_(k: Sym) -> Option<usize> { match k.0 { 144 => Some(0), 130 => Some(1), 141 => Some(2), 145 => Some(3), 146 => Some(4), 143 => Some(5), 142 => Some(6), 132 => Some(7), 147 => Some(8), 131 => Some(9), 148 => Some(10), _ => None } }
impl S11 {
    fn dg(&self, k: Sym) -> f64 { match K_S11_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S11_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S12 {
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 {  } } }
pub struct S13 {
    m_: JC<R<S31>>,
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
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S14 {
    on_: Cell<f64>,
    w_: Cell<f64>,
    x_: Cell<f64>,
    a_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { on_: Ld::ld(r), w_: Ld::ld(r), x_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S15 {
    w_: Cell<f64>,
    on_: Cell<f64>,
    dir_: Cell<f64>,
    u_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { w_: Ld::ld(r), on_: Ld::ld(r), dir_: Ld::ld(r), u_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S16 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    on_: Cell<bool>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S17 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    g_: Cell<f64>,
    r_: Cell<f64>,
    on_: Cell<bool>,
    d_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), r_: Ld::ld(r), on_: Ld::ld(r), d_: Ld::ld(r) } } }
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
    on_: Cell<bool>,
    k_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x_: Ld::ld(r), y_: Ld::ld(r), g_: Ld::ld(r), v_: Ld::ld(r), b_: Ld::ld(r), on_: Ld::ld(r), k_: Ld::ld(r) } } }
pub struct S20 {
    /// day dusk night
    d: [JC<R<S10>>; 3],
    x: Extra<R<S10>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 3] = [Sym(212), Sym(213), Sym(214)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 212 => Some(0), 213 => Some(1), 214 => Some(2), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> R<S10> { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S10>) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S22 {
    m_: JC<Ta<u8>>,
    sh_: JC<Ta<u8>>,
    z_: JC<Ta<f32>>,
    az_: JC<Ta<f32>>,
    sn_: JC<Ta<f32>>,
    ha_: JC<Ta<f32>>,
    sl_: JC<Ta<f32>>,
    fl_: JC<Ta<f32>>,
    ph_: JC<Ta<u8>>,
    q_: JC<Ta<u8>>,
    tx_: JC<Ta<f32>>,
    wp_: JC<Ta<f32>>,
    sx_: JC<Ta<f32>>,
    sy_: JC<Ta<u8>>,
    tl_: JC<Ta<f32>>,
    fz_: JC<Ta<f32>>,
    L_: JC<Arr<Ta<f32>>>,
    st_: JC<Ta<f32>>,
    nb_: JC<Ta<f32>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { m_: Ld::ld(r), sh_: Ld::ld(r), z_: Ld::ld(r), az_: Ld::ld(r), sn_: Ld::ld(r), ha_: Ld::ld(r), sl_: Ld::ld(r), fl_: Ld::ld(r), ph_: Ld::ld(r), q_: Ld::ld(r), tx_: Ld::ld(r), wp_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), tl_: Ld::ld(r), fz_: Ld::ld(r), L_: Ld::ld(r), st_: Ld::ld(r), nb_: Ld::ld(r) } } }
pub struct S23 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S26>>; 12],
    x: Extra<R<S26>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 12] = [Sym(133), Sym(143), Sym(142), Sym(141), Sym(145), Sym(132), Sym(144), Sym(148), Sym(147), Sym(131), Sym(146), Sym(130)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 143 => Some(1), 142 => Some(2), 141 => Some(3), 145 => Some(4), 132 => Some(5), 144 => Some(6), 148 => Some(7), 147 => Some(8), 131 => Some(9), 146 => Some(10), 130 => Some(11), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> R<S26> { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S26>) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    /// day dusk night
    d: [Cell<f64>; 3],
    x: Extra<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S24: [Sym; 3] = [Sym(212), Sym(213), Sym(214)];
#[inline] fn K_S24_(k: Sym) -> Option<usize> { match k.0 { 212 => Some(0), 213 => Some(1), 214 => Some(2), _ => None } }
impl S24 {
    fn dg(&self, k: Sym) -> f64 { match K_S24_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S24_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S25 {
    /// rain downpour
    d: [Cell<f64>; 2],
    x: Extra<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S25: [Sym; 2] = [Sym(132), Sym(144)];
#[inline] fn K_S25_(k: Sym) -> Option<usize> { match k.0 { 132 => Some(0), 144 => Some(1), _ => None } }
impl S25 {
    fn dg(&self, k: Sym) -> f64 { match K_S25_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S25_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S26 {
    /// bl wa oc ms lu rn fl hz bt ld dr th fk sn su st sl hl ha lc fg sh
    d: [Cell<f64>; 22],
    x: Extra<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 22] = [Sym(184), Sym(185), Sym(188), Sym(189), Sym(149), Sym(193), Sym(153), Sym(187), Sym(154), Sym(197), Sym(155), Sym(190), Sym(196), Sym(150), Sym(191), Sym(195), Sym(152), Sym(194), Sym(151), Sym(198), Sym(186), Sym(192)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 184 => Some(0), 185 => Some(1), 188 => Some(2), 189 => Some(3), 149 => Some(4), 193 => Some(5), 153 => Some(6), 187 => Some(7), 154 => Some(8), 197 => Some(9), 155 => Some(10), 190 => Some(11), 196 => Some(12), 150 => Some(13), 191 => Some(14), 195 => Some(15), 152 => Some(16), 194 => Some(17), 151 => Some(18), 198 => Some(19), 186 => Some(20), 192 => Some(21), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> f64 { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
    /// bl rn ms dk wm lp cy sn bt lu fg oc th su fa dr fl ld sl ha wo po so wa sh lc hz st hl fk
    d: [Cell<f64>; 30],
    x: Extra<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 30] = [Sym(184), Sym(193), Sym(189), Sym(215), Sym(216), Sym(217), Sym(218), Sym(150), Sym(154), Sym(149), Sym(186), Sym(188), Sym(190), Sym(191), Sym(219), Sym(155), Sym(153), Sym(197), Sym(152), Sym(151), Sym(220), Sym(221), Sym(222), Sym(185), Sym(192), Sym(198), Sym(187), Sym(195), Sym(194), Sym(196)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 184 => Some(0), 193 => Some(1), 189 => Some(2), 215 => Some(3), 216 => Some(4), 217 => Some(5), 218 => Some(6), 150 => Some(7), 154 => Some(8), 149 => Some(9), 186 => Some(10), 188 => Some(11), 190 => Some(12), 191 => Some(13), 219 => Some(14), 155 => Some(15), 153 => Some(16), 197 => Some(17), 152 => Some(18), 151 => Some(19), 220 => Some(20), 221 => Some(21), 222 => Some(22), 185 => Some(23), 192 => Some(24), 198 => Some(25), 187 => Some(26), 195 => Some(27), 194 => Some(28), 196 => Some(29), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> f64 { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
    ord: Ord_,
    /// sn ha sl fl lu bt dr
    d: [Cell<f64>; 7],
    x: Extra<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 7] = [Sym(150), Sym(151), Sym(152), Sym(153), Sym(149), Sym(154), Sym(155)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 150 => Some(0), 151 => Some(1), 152 => Some(2), 153 => Some(3), 149 => Some(4), 154 => Some(5), 155 => Some(6), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> f64 { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S29 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<Arr<Arr<[f64; 3]>>>; 12],
    x: Extra<Arr<Arr<[f64; 3]>>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 12] = [Sym(133), Sym(143), Sym(142), Sym(141), Sym(145), Sym(132), Sym(144), Sym(148), Sym(147), Sym(131), Sym(146), Sym(130)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 143 => Some(1), 142 => Some(2), 141 => Some(3), 145 => Some(4), 132 => Some(5), 144 => Some(6), 148 => Some(7), 147 => Some(8), 131 => Some(9), 146 => Some(10), 130 => Some(11), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> Arr<Arr<[f64; 3]>> { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<Arr<[f64; 3]>>) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
    d_: JC<Arr<[f64; 3]>>,
    l_: JC<Arr<[f64; 3]>>,
    y_: JC<Arr<[f64; 3]>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d_: Ld::ld(r), l_: Ld::ld(r), y_: Ld::ld(r) } } }
pub struct S34 {
    d_: JC<Arr<[f64; 3]>>,
    l_: JC<Arr<[f64; 3]>>,
    y_: JC<Arr<[f64; 3]>>,
    b_: JC<Arr<[f64; 3]>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d_: Ld::ld(r), l_: Ld::ld(r), y_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S35 {
    /// clear partly windy lightning
    d: [Cell<f64>; 4],
    x: Extra<f64>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 4] = [Sym(133), Sym(143), Sym(142), Sym(146)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 143 => Some(1), 142 => Some(2), 146 => Some(3), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> f64 { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    y_: Cell<f64>,
    v_: Cell<f64>,
    a_: Cell<f64>,
    f_: Cell<f64>,
    z_: Cell<f64>,
    d_: Cell<f64>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { y_: Ld::ld(r), v_: Ld::ld(r), a_: Ld::ld(r), f_: Ld::ld(r), z_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S37 {
    /// clear partly windy cloudy lightning
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S37: [Sym; 5] = [Sym(133), Sym(143), Sym(142), Sym(141), Sym(146)];
#[inline] fn K_S37_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 143 => Some(1), 142 => Some(2), 141 => Some(3), 146 => Some(4), _ => None } }
impl S37 {
    fn dg(&self, k: Sym) -> f64 { match K_S37_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S37_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S38 {
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S7>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_BAY_44: Arr<f64>,
    g_TOD_84: R<S20>,
    g_SKY_KEYS_85: Arr<R<S21>>,
    g_WFLOOR_300: Cell<f64>,
    g___c_308: R<S6>,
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
    g_LV_7129: R<S34>,
    g_LF_7130: R<S34>,
    g_NUM_7132: R<S23>,
    g_KEYS_7133: Arr<Sym>,
    g_LT_7134: R<S29>,
    g_G_7136: JC<R<S22>>,
    g_WIN_7149: Arr<[f64; 2]>,
    g_PN_7150: JC<Arr<Arr<f64>>>,
    g_SHD_7152: JC<Arr<f64>>,
    g_P_7154: R<S27>,
    g_SK_7155: JC<Arr<Arr<Arr<f64>>>>,
    g_CUR_7156: JC<Arr<Arr<f64>>>,
    g_HWT_7157: JC<Arr<f64>>,
    g_BR_7158: Cell<f64>,
    g_WV_7161: Ta<f32>,
    g_UP_7162: R<S28>,
    g_FP_7173: Arr<[f64; 2]>,
    g_PA_7180: Arr<Ta<f32>>,
    g_PB_7181: Arr<Ta<f32>>,
    g_NN_7182: Ta<u8>,
    g_WL_7183: Ta<u8>,
    g_FC_7185: Ta<f32>,
    g_FW_7186: Ta<f32>,
    g_FS_7187: Ta<f32>,
    g_FU_7188: Ta<f32>,
    g_TW_7189: Ta<f32>,
    g_TS_7190: Ta<f32>,
    g_TL_7191: Ta<f32>,
    g_TH_7192: Ta<f32>,
    g_LPX_7196: Cell<f64>,
    g_LPY_7197: Cell<f64>,
    g_CY_7203: Arr<[f64; 4]>,
    g_PC_7206: Arr<Ta<f32>>,
    g_PSN_7207: Arr<f64>,
    g_SPK_7213: Arr<[f64; 4]>,
    g_SWP_7215: Arr<R<S36>>,
    g_SWF_7216: Arr<Arr<Sym>>,
    g_SWS_7217: Arr<Arr<Sym>>,
}
impl Core for W {
    const ID: &'static str = "lavenderhills";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_BAY_44: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_WX_7127: Ld::ld(r), g_MT_7128: Ld::ld(r), g_LV_7129: Ld::ld(r), g_LF_7130: Ld::ld(r), g_NUM_7132: Ld::ld(r), g_KEYS_7133: Ld::ld(r), g_LT_7134: Ld::ld(r), g_G_7136: Ld::ld(r), g_WIN_7149: Ld::ld(r), g_PN_7150: Ld::ld(r), g_SHD_7152: Ld::ld(r), g_P_7154: Ld::ld(r), g_SK_7155: Ld::ld(r), g_CUR_7156: Ld::ld(r), g_HWT_7157: Ld::ld(r), g_BR_7158: Ld::ld(r), g_WV_7161: Ld::ld(r), g_UP_7162: Ld::ld(r), g_FP_7173: Ld::ld(r), g_PA_7180: Ld::ld(r), g_PB_7181: Ld::ld(r), g_NN_7182: Ld::ld(r), g_WL_7183: Ld::ld(r), g_FC_7185: Ld::ld(r), g_FW_7186: Ld::ld(r), g_FS_7187: Ld::ld(r), g_FU_7188: Ld::ld(r), g_TW_7189: Ld::ld(r), g_TS_7190: Ld::ld(r), g_TL_7191: Ld::ld(r), g_TH_7192: Ld::ld(r), g_LPX_7196: Ld::ld(r), g_LPY_7197: Ld::ld(r), g_CY_7203: Ld::ld(r), g_PC_7206: Ld::ld(r), g_PSN_7207: Ld::ld(r), g_SPK_7213: Ld::ld(r), g_SWP_7215: Ld::ld(r), g_SWF_7216: Ld::ld(r), g_SWS_7217: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_1187(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_9054: i64 = 0;
        let mut k_3_9055: i64 = 0;
        let mut k_4_9056: i64 = 0;
        let mut i_2_9057: i64 = 0;
        let mut i_3_9058: i64 = 0;
        let mut i_4_9059: i64 = 0;
        let mut p_2_9064: i64 = 0;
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
        i_2_9057 = 0;;
        'l2: while (i_2_9057 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_9057 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_9057 = i_2_9057 + 1;
        }
        i_3_9058 = 0;;
        'l3: while (i_3_9058 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_9058 = i_3_9058 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_9059 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_9059 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_9059 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_9059; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_9059, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_9059, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_9054 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_9059; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_9054) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_9055 = (H_3761.geti(i_4_9059) - p_3765);;
                    k_4_9056 = (if (k_3_9055 < (-1)) { 0 } else { (if (k_3_9055 < 0) { 1 } else { (if (k_3_9055 == 0) { 2 } else { (if (k_3_9055 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_9064 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_9059; let t6 = self.f_sym_594((4096 + (((p_2_9064 * 5) + k_4_9056) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7908: Arr<f64> = <Arr<f64>>::u();
        c_2_7908 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7908.get(0));
        g_341 = self.f_lin_9(c_2_7908.get(1));
        b_342 = self.f_lin_9(c_2_7908.get(2));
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
        let mut l_2_7909: f64 = f64::NAN;
        let mut m_2_7910: f64 = f64::NAN;
        let mut s_2_7911: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7909 = ((l_347 * l_347) * l_347);;
        m_2_7910 = ((m_348 * m_348) * m_348);;
        s_2_7911 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7909) - (3.3077115913 * m_2_7910)) + (0.2309699292 * s_2_7911))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7909) + (2.6097574011 * m_2_7910)) - (0.3413193965 * s_2_7911))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7909) - (0.7034186147 * m_2_7910)) + (1.707614701 * s_2_7911))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S21>> = <Arr<R<S21>>>::u();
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

    fn f_wk_88(&self, c_813: &R<S6>, o_814: &R<S0>) -> R<S8> {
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
            s_815 = { let t0 = c_813.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_814.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_814.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_814.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0), wt_: JC::new(<R<S11>>::u()), first_: Cell::new(false), hw_: JC::new(<Arr<f64>>::u()), g_: JC::new(<NMap<f64>>::u()), sc_: Cell::new(Sym(0)), hr_: Cell::new(f64::NAN), ka_: Cell::new(f64::NAN), kh_: Cell::new(f64::NAN), gt_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), dd_: Cell::new(f64::NAN), sd_: Cell::new(f64::NAN), ac_: JC::new(<R<S12>>::u()), lm_: Cell::new(f64::NAN), bow_: Cell::new(f64::NAN), ld__: Cell::new(f64::NAN), sfr_: JC::new(<R<S13>>::u()), dfa_: Cell::new(f64::NAN), bi_: Cell::new(f64::NAN), wn_: Cell::new(f64::NAN), su_: Cell::new(f64::NAN), wh_: JC::new(<R<S14>>::u()), sw__: JC::new(<R<S15>>::u()), pt__: JC::new(<Arr<R<S16>>>::u()), pa_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S17>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), fk_: JC::new(<Arr<R<S18>>>::u()), hb_: JC::new(<Arr<R<S19>>>::u()) }); t0.wk_.set(t1.clone()); t1 };;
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S8 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hsh_615_0(&self, n_4044: i64) -> f64 {
        let mut n_2_9238: f64 = f64::NAN;
        n_2_9238 = (m::sin((((n_4044 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9238 - (i64f(m::floor(n_2_9238)) as f64));
    }

    fn f_wnoise_616_0(&self, x_4045: f64, y_4046: f64) -> f64 {
        let mut xi_4047: i64 = 0;
        let mut yi_4048: i64 = 0;
        let mut xf_4049: f64 = f64::NAN;
        let mut yf_4050: f64 = f64::NAN;
        let mut a_4051: f64 = f64::NAN;
        let mut b_4052: f64 = f64::NAN;
        let mut c_4053: f64 = f64::NAN;
        let mut d_4054: f64 = f64::NAN;
        let mut xf_2_9239: f64 = f64::NAN;
        let mut yf_2_9240: f64 = f64::NAN;
        xi_4047 = i64f(m::floor(x_4045));
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - (xi_4047 as f64));
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9239 = ((xf_4049 * xf_4049) * (3.0 - (2.0 * xf_4049)));;
        yf_2_9240 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_0((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_0(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_0((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_0(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * xf_2_9239)) + ((c_4053 - a_4051) * yf_2_9240)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * xf_2_9239) * yf_2_9240));
    }

    fn f_wfbm_617(&self, x_4055: f64, y_4056: f64) -> f64 {
        return (((self.f_wnoise_616_0(x_4055, y_4056) * 0.55) + (self.f_wnoise_616_0(((x_4055 * 2.1) + 5.2), ((y_4056 * 2.1) + 1.3)) * 0.3)) + (self.f_wnoise_616_0(((x_4055 * 4.3) + 9.1), ((y_4056 * 4.3) + 3.7)) * 0.15));
    }

    fn f_n1_1114(&self, yy_7279: f64, x_7245: f64, fx_7275: f64, fy_7276: f64, o_7277: i64, b_7249: f64) -> f64 {
        return ((self.f_wfbm_617((x_7245 * fx_7275), ((yy_7279 * fy_7276) + (o_7277 as f64))) * (1.0 - b_7249)) + (self.f_wfbm_617(((x_7245 - 256.0) * fx_7275), ((yy_7279 * fy_7276) + (o_7277 as f64))) * b_7249));
    }

    fn f_n2_1113(&self, fx_7275: f64, fy_7276: f64, o_7277: i64, x_7245: f64, b_7249: f64, y_7246: f64, u_7262: f64) -> f64 {
        return ((self.f_n1_1114(y_7246, x_7245, fx_7275, fy_7276, o_7277, b_7249) * (1.0 - u_7262)) + (self.f_n1_1114((y_7246 - 64.0), x_7245, fx_7275, fy_7276, o_7277, b_7249) * u_7262));
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_crest_1110(&self, x_7243: f64) -> f64 {
        return (if (x_7243 < 57.0) { ((23.6 - (11.4 * m::pow((x_7243 / 57.0), 1.9))) + (((0.9 * m::sin((x_7243 * 0.42))) * self.f_smooth01_150_1(x_7243, 4, 12)) * (1.0 - self.f_smooth01_150_1(x_7243, 46, 56)))) } else { (if (x_7243 < 70.0) { ((12.2 + (7.2 * m::pow(((x_7243 - 57.0) / 13.0), 0.75))) + (0.5 * m::sin((x_7243 * 1.3)))) } else { ((19.4 + (2.6 * self.f_smooth01_150_1(x_7243, 70, 100))) + (0.6 * m::sin((x_7243 * 0.3)))) }) });
    }

    fn f_farhill_1111(&self, x_7244: f64) -> f64 {
        return ((((27.6 - (5.6 * m::exp((-(m::sq(((x_7244 - 17.0) / 11.0))))))) - (2.2 * self.f_smooth01_150_1(x_7244, 26, 48))) + (0.5 * m::sin((x_7244 * 0.17)))) - (1.2 * self.f_smooth01_150_1(x_7244, 96, 124)));
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hsh_615_1(&self, n_4044: f64) -> f64 {
        let mut n_2_9238: f64 = f64::NAN;
        n_2_9238 = (m::sin(((n_4044 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_9238 - (i64f(m::floor(n_2_9238)) as f64));
    }

    fn f_bayer_32(&self, x_474: f64, y_475: f64) -> f64 {
        return ((self.g_BAY_44.get((i32i(i32i(i32i((i32f(y_475) & i32i(3))) << (2 & 31))) | i32i((i32f(x_474) & i32i(3))))) + 0.5) / 16.0);
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_m1_619(&self, v_4060: f64, n_4061: i64) -> f64 {
        let mut v_2_9241: f64 = f64::NAN;
        v_2_9241 = (v_4060 % (n_4061 as f64));;
        return (if (v_2_9241 < 0.0) { (v_2_9241 + (n_4061 as f64)) } else { v_2_9241 });
    }

    fn f_gs_1107(&self, a_7235: f64, b_7236: f64) -> f64 {
        return m::exp(((-(a_7235 / b_7236)) * (a_7235 / b_7236)));
    }

    fn f_relief_1108(&self, X_7237: f64, Z_7238: f64) -> f64 {
        return (((((0.7 * self.f_gs_1107((Z_7238 - 15.0), 6.0)) * (((1.0 - (0.7 * self.f_smooth01_150_1(X_7237, (-5), 7))) + (0.8 * self.f_gs_1107((X_7237 + 6.5), 3.5))) - (0.5 * self.f_gs_1107((X_7237 - 1.0), 2.5)))) - (3.4 * self.f_smooth01_150_1(Z_7238, 17, 29))) + (((3.7 * self.f_gs_1107((X_7237 + 13.0), 13.0)) + (2.35 * self.f_gs_1107((X_7237 - 14.0), 14.0))) * self.f_smooth01_150_1(Z_7238, 29, 50))) - (m::max(0.0, (Z_7238 - 53.0)) * 0.12));
    }

    fn f_ribbon_1109(&self, X_7239: f64, Z_7240: f64) -> [f64; 2] {
        let mut e_7241: f64 = f64::NAN;
        let mut w_7242: f64 = f64::NAN;
        e_7241 = (1.2 - ((Z_7240 - 40.0) * 0.12));
        if (Z_7240 < 22.5) {
            return [((((X_7239 / (1.0 + ((m::max(0.0, (X_7239 + 1.0)) * (Z_7240 - 9.0)) * 0.011))) + (0.2 * (Z_7240 - 9.0))) - (4.6 * m::sin((((Z_7240 - 9.0) * 0.17) + 0.9)))) / 1.8), 1.0];
        }
        if (Z_7240 < 24.5) {
            return [0.0, 0.0];
        }
        w_7242 = (X_7239 - e_7241);;
        if ((w_7242 > (-0.3)) && (w_7242 < 1.9)) {
            return [0.0, ((if ((w_7242 > 0.1) && (w_7242 < 1.5)) { (-1) } else { 0 }) as f64)];
        }
        if (w_7242 < 0.0) {
            return [((((X_7239 * 0.8) + (Z_7240 * 0.55)) - (4.5 * m::sin(((Z_7240 - 30.0) * 0.09)))) / 2.7), 2.0];
        }
        if ((Z_7240 > 44.5) || ((X_7239 > 8.2) && (Z_7240 < 37.5))) {
            return [0.0, 0.0];
        }
        return [(((X_7239 - (0.12 * Z_7240)) - (2.6 * m::sin(((Z_7240 - 26.0) * 0.11)))) / 2.5), 3.0];
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_wnoise_616_1(&self, x_4045: i64, y_4046: f64) -> f64 {
        let mut xi_4047: i64 = 0;
        let mut yi_4048: i64 = 0;
        let mut xf_4049: i64 = 0;
        let mut yf_4050: f64 = f64::NAN;
        let mut a_4051: f64 = f64::NAN;
        let mut b_4052: f64 = f64::NAN;
        let mut c_4053: f64 = f64::NAN;
        let mut d_4054: f64 = f64::NAN;
        let mut xf_2_9239: i64 = 0;
        let mut yf_2_9240: f64 = f64::NAN;
        xi_4047 = x_4045;
        yi_4048 = i64f(m::floor(y_4046));
        xf_4049 = (x_4045 - xi_4047);
        yf_4050 = (y_4046 - (yi_4048 as f64));
        xf_2_9239 = ((xf_4049 * xf_4049) * (3 - (2 * xf_4049)));;
        yf_2_9240 = ((yf_4050 * yf_4050) * (3.0 - (2.0 * yf_4050)));;
        a_4051 = self.f_hsh_615_0((xi_4047 + (yi_4048 * 57)));
        b_4052 = self.f_hsh_615_0(((xi_4047 + 1) + (yi_4048 * 57)));
        c_4053 = self.f_hsh_615_0((xi_4047 + ((yi_4048 + 1) * 57)));
        d_4054 = self.f_hsh_615_0(((xi_4047 + 1) + ((yi_4048 + 1) * 57)));
        return (((a_4051 + ((b_4052 - a_4051) * (xf_2_9239 as f64))) + ((c_4053 - a_4051) * yf_2_9240)) + (((((a_4051 - b_4052) - c_4053) + d_4054) * (xf_2_9239 as f64)) * yf_2_9240));
    }

    fn f_near__1115(&self, i_7280: f64, x_7281: f64, y_7282: f64, X_7283: f64, Z_7284: f64, h_7285: f64, hx_7286: f64, r_7287: [f64; 2], q_7288: f64, a_7289: f64) {
        let mut n_7290: bool = false;
        let mut lg_7291: f64 = f64::NAN;
        let mut id_7292: i64 = 0;
        let mut v_7293: f64 = f64::NAN;
        let mut w_7294: f64 = f64::NAN;
        let mut st_7295: i64 = 0;
        let mut q_2_10244: f64 = f64::NAN;
        lg_7291 = m::log(Z_7284);
        id_7292 = i64f(m::floor(r_7287[0]));
        { let t0 = (self.g_G_7136.r().z_.get()); let t1 = i_7280; let t2 = self.f_clamp_2_2((0.06 + ((Z_7284 - 10.0) * 0.0125)), 0.06, 0.62); t0.setf(t1, t2); };
        { let t3 = (self.g_G_7136.r().az_.get()); let t4 = i_7280; let t5 = self.f_clamp_2_3(((Z_7284 - 30.0) * 0.007), 0, 0.18); t3.setf(t4, t5); };
        { let t6 = (self.g_G_7136.r().wp_.get()); let t7 = i_7280; let t8 = self.f_m1_619(((((X_7283 / 27.0) + (Z_7284 / 33.0)) + ((self.f_wnoise_616_0(((X_7283 * 0.35) + 20.0), (Z_7284 * 0.3)) - 0.5) * 0.4)) * 256.0), 256); t6.setf(t7, t8); };
        { let t9 = (self.g_G_7136.r().tl_.get()); let t10 = i_7280; let t11 = self.f_clamp_2_2((hx_7286 * 5.0), (-1.5), 1.5); t9.setf(t10, t11); };
        self.g_G_7136.r().sx_.r().setf(i_7280, ((X_7283 * 2.1) + 400.0));;
        { let t12 = (self.g_G_7136.r().sy_.get()); let t13 = i_7280; let t14 = self.f_clamp_2_1(i64f(m::floor((Z_7284 * 1.2))), 0, 63); t12.setif(t13, t14); };
        { let t18 = (self.g_G_7136.r().sn_.get()); let t19 = i_7280; let t20 = { let t15 = (self.g_G_7136.r().sl_.get()); let t16 = i_7280; let t17 = (0.2 + (0.5 * self.f_wnoise_616_0((X_7283 * 0.8), (Z_7284 * 0.7)))); t15.setf(t16, t17); t17 }; t18.setf(t19, t20); };
        { let t21 = (self.g_G_7136.r().ha_.get()); let t22 = i_7280; let t23 = ((0.05 + (1.05 * self.f_wfbm_617(((X_7283 * 1.1) + 40.0), (Z_7284 * 0.9)))) + (0.06 * self.f_hsh_615_1(((x_7281 * 3.1) + (y_7282 * 7.7))))); t21.setf(t22, t23); };
        { let t24 = (self.g_G_7136.r().fz_.get()); let t25 = i_7280; let t26 = self.f_clamp_2_3(((((self.g_G_7136.r().z_.r().getf(i_7280) * 1.1) + 0.3) - (0.42 * a_7289)) + (if (Z_7284 > 24.0) { self.f_clamp_2_2((0.25 - ((h_7285 + 3.0) * 0.12)), (-0.25), 0.3) } else { ((0.2 + (0.3 * self.f_smooth01_150_1(Z_7284, 12, 19))) - (0.12 * self.f_smooth01_150_1(X_7283, 2, 9))) })), 0, 1.3); t24.setf(t25, t26); };
        if (r_7287[1] > 0.0) {
            self.g_G_7136.r().m_.r().setif(i_7280, 99);;
            q_2_10244 = self.f_m1_619((q_7288 + ((self.f_wnoise_616_0((((id_7292 as f64) * 9.1) + 40.0), (lg_7291 * 11.0)) - 0.5) * (if (Z_7284 < 24.0) { 0.07 } else { 0.04 }))), 1);;
            self.g_G_7136.r().q_.r().setif(i_7280, i64f(m::floor((q_2_10244 * 32.0))));;
            w_7294 = (if (q_2_10244 < 0.72) { m::abs(((q_2_10244 / 0.72) - 0.45)) } else { 0.0 });;
            st_7295 = i64f(m::floor((((lg_7291 * ((if (Z_7284 < 24.0) { 26 } else { 22 }) as f64)) + (w_7294 * 8.0)) + ((id_7292 as f64) * 0.37))));;
            { let t27 = (self.g_G_7136.r().tx_.get()); let t28 = i_7280; let t29 = self.f_clamp_2_0(((0.5 + ((self.f_hsh_615_1(((((st_7295 as f64) * 3.1) + ((id_7292 as f64) * 7.7)) + ((i64f(m::floor((q_2_10244 * ((if (Z_7284 < 24.0) { 7 } else { 3 }) as f64)))) as f64) * 1.3))) - 0.5) * (if (Z_7284 < 24.0) { (if ((x_7281 < 52.0) && (y_7282 > 53.0)) { 0.45 } else { 0.62 }) } else { 0.5 }))) + ((self.f_wnoise_616_1(((id_7292 * 5) + 9), (lg_7291 * 9.0)) - 0.5) * 0.4)), 0, 1); t27.setf(t28, t29); };
            { let t30 = (self.g_G_7136.r().ph_.get()); let t31 = i_7280; let t32 = i64f(m::floor(self.f_m1_619(((((-lg_7291) * 40.0) + (((i32i(id_7292) & i32i(7)) * 5) as f64)) + (w_7294 * 4.0)), 32))); t30.setif(t31, t32); };
            return;
        }
        n_7290 = (r_7287[1] < 0.0);;
        v_7293 = self.f_wnoise_616_0(((X_7283 * 1.3) + 5.0), (Z_7284 * 1.1));;
        self.g_G_7136.r().m_.r().setif(i_7280, (if n_7290 { 7 } else { 6 }));;
        { let t33 = (self.g_G_7136.r().sh_.get()); let t34 = i_7280; let t35 = self.f_clamp_2_1(i64f(m::floor((((0.55 + ((v_7293 - 0.5) * 0.7)) + ((self.f_bayer_32(x_7281, y_7282) - 0.5) * 0.08)) * 5.0))), 0, 4); t33.setif(t34, t35); };
        self.g_G_7136.r().L_.r().at(0).setf(i_7280, (0.8 + (0.14 * v_7293)));;
        { let t36 = (self.g_G_7136.r().L_.r().get(1)); let t37 = i_7280; let t38 = (0.4 + (0.35 * self.f_smooth01_150_2(v_7293, 0.35, 0.65))); t36.setf(t37, t38); };
        self.g_G_7136.r().L_.r().at(2).setf(i_7280, (0.42 + (0.25 * v_7293)));;
        { let t39 = (self.g_G_7136.r().fl_.get()); let t40 = i_7280; let t41 = (if n_7290 { (0.35 + (0.6 * self.f_wnoise_616_0((X_7283 * 1.7), (Z_7284 * 0.8)))) } else { (0.55 + (0.9 * self.f_wnoise_616_0(((X_7283 * 0.6) + 8.0), (Z_7284 * 0.7)))) }); t39.setf(t40, t41); };
        self.g_G_7136.r().ph_.r().setif(i_7280, (i32f((x_7281 + (y_7282 * 5.0))) & i32i(31)));;
    }

    fn f_put_1116(&self, x_7296: f64, y_7297: f64, m_7298: i64, v_7299: i64, l0_7300: f64, l1_7301: f64, l2_7302: f64, sn_7303: f64, ZH_7271: f64) {
        let mut i_7304: f64 = f64::NAN;
        if ((((x_7296 < 0.0) || (x_7296 >= 128.0)) || (y_7297 < 0.0)) || (y_7297 >= 64.0)) {
            return;
        }
        i_7304 = ((y_7297 * 128.0) + x_7296);
        self.g_G_7136.r().m_.r().setif(i_7304, m_7298);;
        self.g_G_7136.r().sh_.r().setif(i_7304, v_7299);;
        self.g_G_7136.r().L_.r().at(0).setf(i_7304, l0_7300);;
        self.g_G_7136.r().L_.r().at(1).setf(i_7304, l1_7301);;
        self.g_G_7136.r().L_.r().at(2).setf(i_7304, l2_7302);;
        { let t3 = (self.g_G_7136.r().sn_.get()); let t4 = i_7304; let t5 = { let t0 = (self.g_G_7136.r().sl_.get()); let t1 = i_7304; let t2 = (if sn_7303.is_nan() { 9.0 } else { sn_7303 }); t0.setf(t1, t2); t2 }; t3.setf(t4, t5); };
        { let t6 = (self.g_G_7136.r().ha_.get()); let t7 = i_7304; let t8 = (if sn_7303.is_nan() { 9.0 } else { (0.25 + (0.6 * self.f_hsh_615_1(((x_7296 * 3.3) + (y_7297 * 7.7))))) }); t6.setf(t7, t8); };
        self.g_G_7136.r().fl_.r().setif(i_7304, 9);;
        self.g_G_7136.r().z_.r().setf(i_7304, ZH_7271);;
        self.g_G_7136.r().fz_.r().setf(i_7304, (ZH_7271 * 1.1));;
        self.g_G_7136.r().az_.r().setif(i_7304, 0);;
        self.g_G_7136.r().tl_.r().setif(i_7304, 0);;
    }

    fn f_box_1117(&self, x0_7305: i64, x1_7306: i64, y0_7307: i64, y1_7308: i64, side_7309: i64, ZH_7271: f64) {
        let mut y_7310: i64 = 0;
        let mut x_7311: i64 = 0;
        let mut a_7312: bool = false;
        y_7310 = y0_7307;
        'l1: while (y_7310 <= y1_7308) {
            x_7311 = x0_7305;
            'l2: while (x_7311 <= x1_7306) {
                a_7312 = (x_7311 > side_7309);
                self.f_put_1116((x_7311 as f64), (y_7310 as f64), 3, (if a_7312 { 1 } else { (if (self.f_hsh_615_0(((x_7311 * 3) + (y_7310 * 11))) > 0.84) { 2 } else { 3 }) }), (if a_7312 { 0.5 } else { 0.96 }), (if a_7312 { 0.12 } else { 0.92 }), (if a_7312 { 0.3 } else { 0.62 }), f64::NAN, ZH_7271);
                x_7311 = x_7311 + 1;
            }
            y_7310 = y_7310 + 1;
        }
    }

    fn f_rf_1118(&self, x_7313: f64, y_7314: f64, lt_7315: bool, v_7316: i64, ZH_7271: f64) {
        self.f_put_1116(x_7313, y_7314, 4, v_7316, (if lt_7315 { 0.95 } else { 0.6 }), (if lt_7315 { 0.95 } else { 0.2 }), 0.7, (if (v_7316 == 1) { f64::NAN } else { (0.12 + (self.f_hsh_615_1((x_7313 + (y_7314 * 3.0))) * 0.3)) }), ZH_7271);
    }

    fn f_set_1124(&self, x_7332: f64, y_7333: i64, s_7334: i64, b_7335: i64, T_7322: &NMap<Arr<f64>>) {
        if (((x_7332 < 86.0) || (x_7332 > 131.0)) || (y_7333 < 8)) {
            return;
        }
        T_7322.set((((y_7333 * 200) as f64) + x_7332), Arr::<f64>::of(vec![x_7332, (y_7333 as f64), (s_7334 as f64), 9.0, (b_7335 as f64)]));;
    }

    fn f_bough_1125(&self, x0_7336: i64, y0_7337: i64, x1_7338: i64, y1_7339: i64, w0_7340: i64, w1_7341: i64, c_7342: f64, T_7322: &NMap<Arr<f64>>) {
        let mut n_7343: i64 = 0;
        let mut i_7344: i64 = 0;
        let mut j_7345: i64 = 0;
        let mut u_7346: f64 = f64::NAN;
        let mut w_7347: i64 = 0;
        n_7343 = i64f(m::ceil(((((x1_7338 - x0_7336).abs()).max((y1_7339 - y0_7337).abs()) as f64) * 1.4)));
        i_7344 = 0;;
        'l1: while (i_7344 <= n_7343) {
            u_7346 = ((i_7344 as f64) / (n_7343 as f64));;
            w_7347 = 1.max(i64f(m::round(((w0_7340 as f64) + (((w1_7341 - w0_7340) as f64) * u_7346)))));;
            j_7345 = 0;;
            'l2: while (j_7345 < w_7347) {
                self.f_set_1124((i64f(m::round((((((x0_7336 as f64) + (((x1_7338 - x0_7336) as f64) * u_7346)) + (c_7342 * m::sin((u_7346 * 3.141592653589793)))) - ((w_7347 as f64) / 2.0)) + (j_7345 as f64)))) as f64), i64f(m::round(((y0_7337 as f64) + (((y1_7339 - y0_7337) as f64) * u_7346)))), (if (j_7345 == 0) { 3 } else { (if ((j_7345 == (w_7347 - 1)) && (w_7347 > 1)) { 1 } else { 2 }) }), 1, &T_7322);
                j_7345 = j_7345 + 1;
            }
            i_7344 = i_7344 + 1;
        }
    }

    fn f_pine__1123(&self) {
        let mut T_7322: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let mut x_7323: f64 = f64::NAN;
        let mut y_7324: i64 = 0;
        let mut u_7325: f64 = f64::NAN;
        let mut v_7326: f64 = f64::NAN;
        let mut n_7327: f64 = f64::NAN;
        let mut w_7328: f64 = f64::NAN;
        let mut z_7331: i64 = 0;
        let mut x_3_10248: i64 = 0;
        let mut v_2_10250: f64 = f64::NAN;
        let mut v_3_10251: f64 = f64::NAN;
        let mut y_3_10256: i64 = 0;
        T_7322 = <NMap<Arr<f64>>>::of();
        self.g_PN_7150.set(Arr::<Arr<f64>>::of(vec![]));;
        self.f_bough_1125(113, 45, 111, 28, 5, 3, 1.2, &T_7322);
        self.f_set_1124(110.0, 45, 3, 1, &T_7322);
        self.f_set_1124(109.0, 45, 2, 1, &T_7322);
        self.f_set_1124(116.0, 45, 0, 1, &T_7322);
        self.f_set_1124(116.0, 44, 1, 1, &T_7322);
        self.f_bough_1125(111, 30, 101, 20, 3, 2, -1.0, &T_7322);
        self.f_bough_1125(111, 29, 111, 17, 3, 2, 0.5, &T_7322);
        self.f_bough_1125(112, 32, 124, 20, 3, 2, 1.5, &T_7322);
        (Arr::<[f64; 5]>::of(vec![[93.0, 111.0, 22.0, 5.5, 0.35], [112.0, 133.0, 21.0, 5.5, 0.55], [96.0, 128.0, 18.0, 6.5, 0.42], [101.0, 122.0, 13.0, 3.4, 0.6]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut q_7348: [f64; 5] = b0_; let mut k_7349: i64 = b1_;         x_7323 = q_7348[0];;
        'l1: while (x_7323 <= q_7348[1]) {
            u_7325 = ((x_7323 - q_7348[0]) / (q_7348[1] - q_7348[0]));;
            v_7326 = (if (u_7325 < q_7348[4]) { (u_7325 / q_7348[4]) } else { ((1.0 - u_7325) / (1.0 - q_7348[4])) });;
            v_2_10250 = m::pow(self.f_clamp_2_0(v_7326, 0, 1), 0.55);;
            n_7327 = (((q_7348[3] * v_2_10250) * (0.62 + (0.6 * self.f_hsh_615_1(((((i32f(x_7323) >> (1 & 31)) as f64) * 3.7) + ((k_7349 * 11) as f64)))))) + 0.8);;
            w_7328 = (q_7348[2] + (i64f(m::round(((self.f_hsh_615_1(((x_7323 * 2.3) + ((k_7349 * 5) as f64))) - 0.6) * 1.6))) as f64));;
            y_7324 = i64f(m::ceil((w_7328 - n_7327)));;
            'l2: while ((y_7324 as f64) <= w_7328) {
                v_3_10251 = ((w_7328 - (y_7324 as f64)) / m::max(2.0, n_7327));;
                self.f_set_1124(x_7323, y_7324, self.f_clamp_2_1(i64f(m::floor((((0.3 + (v_3_10251 * 3.6)) + ((self.f_hsh_615_1((((((i32f(x_7323) >> (1 & 31)) as f64) * 2.9) + ((y_7324 as f64) * 5.3)) + (k_7349 as f64))) - 0.5) * 1.5)) - ((u_7325 - 0.4) * 0.9)))), 0, 4), 0, &T_7322);
                if (T_7322.get((((y_7324 * 200) as f64) + x_7323))).some() { { let t0 = (T_7322.get((((y_7324 * 200) as f64) + x_7323))); let t1 = ((1.42 - (v_3_10251 * 1.1)) + (self.f_hsh_615_1(((((i32f(x_7323) >> (1 & 31)) as f64) * 1.7) + ((y_7324 as f64) * 3.1))) * 0.25)); t0.set(3, t1); }; }
                y_7324 = y_7324 + 1;
            }
            x_7323 = x_7323 + 1.0;
        }
 });
        let t2 = T_7322.clone();
        'l3: for k_ in t2.keys(true) {
            z_7331 = i64f(k_);
                let _ = self.g_PN_7150.r().push(T_7322.get((z_7331 as f64)));
        }
        let _ = self.g_PN_7150.get().sort(|b0_: Arr<f64>, b1_: Arr<f64>| -> f64 { let mut a_7350: Arr<f64> = b0_; let mut b_7351: Arr<f64> = b1_;         return { let t3 = (a_7350.get(1) - b_7351.get(1)); if tr(t3) { t3 } else { (a_7350.get(0) - b_7351.get(0)) } };
 });
        self.g_SHD_7152.set(Arr::<f64>::of(vec![]));;
        y_3_10256 = 38;;
        'l4: while (y_3_10256 < 58) {
            x_3_10248 = 84;;
            'l5: while (x_3_10248 < 128) {
                if (((self.g_G_7136.r().m_.r().geti(((y_3_10256 * 128) + x_3_10248)) != 0) && (self.g_G_7136.r().m_.r().geti(((y_3_10256 * 128) + x_3_10248)) != 3)) && (self.g_G_7136.r().m_.r().geti(((y_3_10256 * 128) + x_3_10248)) != 4)) {
                    let _ = self.g_SHD_7152.r().push((((y_3_10256 * 128) + x_3_10248) as f64));
                }
                x_3_10248 = x_3_10248 + 1;
            }
            y_3_10256 = y_3_10256 + 1;
        }
    }

    fn f_build_1112(&self) {
        let mut x_7245: f64 = f64::NAN;
        let mut y_7246: f64 = f64::NAN;
        let mut i_7247: i64 = 0;
        let mut a_7248: f64 = f64::NAN;
        let mut b_7249: f64 = f64::NAN;
        let mut d_7250: f64 = f64::NAN;
        let mut m_7251: i64 = 0;
        let mut v_7252: f64 = f64::NAN;
        let mut sn_7254: f64 = f64::NAN;
        let mut l0_7255: f64 = f64::NAN;
        let mut l1_7256: f64 = f64::NAN;
        let mut l2_7257: f64 = f64::NAN;
        let mut r_7258: [f64; 2] = <[f64; 2]>::u();
        let mut q_7259: f64 = f64::NAN;
        let mut X_7260: f64 = f64::NAN;
        let mut Z_7261: f64 = f64::NAN;
        let mut u_7262: f64 = f64::NAN;
        let mut top_7263: i64 = 0;
        let mut y1_7264: i64 = 0;
        let mut h_7265: f64 = f64::NAN;
        let mut hx_7266: f64 = f64::NAN;
        let mut gx_7267: Ta<f32> = <Ta<f32>>::u();
        let mut gz_7268: Ta<f32> = <Ta<f32>>::u();
        let mut ZH_7271: f64 = f64::NAN;
        let mut a_3_10220: f64 = f64::NAN;
        let mut a_4_10221: f64 = f64::NAN;
        let mut a_5_10222: f64 = f64::NAN;
        let mut a_6_10223: Sym = Sym(0);
        let mut a_7_10224: f64 = f64::NAN;
        let mut i_2_10225: f64 = f64::NAN;
        let mut i_3_10226: f64 = f64::NAN;
        let mut d_2_10228: f64 = f64::NAN;
        let mut v_2_10230: f64 = f64::NAN;
        self.g_G_7136.set(R::new(S22 { m_: JC::new(Ta::<u8>::new(8192.0)), sh_: JC::new(Ta::<u8>::new(8192.0)), z_: JC::new(Ta::<f32>::new(8192.0)), az_: JC::new(Ta::<f32>::new(8192.0)), sn_: JC::new(Ta::<f32>::new(8192.0)), ha_: JC::new(Ta::<f32>::new(8192.0)), sl_: JC::new(Ta::<f32>::new(8192.0)), fl_: JC::new(Ta::<f32>::new(8192.0)), ph_: JC::new(Ta::<u8>::new(8192.0)), q_: JC::new(Ta::<u8>::new(8192.0)), tx_: JC::new(Ta::<f32>::new(8192.0)), wp_: JC::new(Ta::<f32>::new(8192.0)), sx_: JC::new(Ta::<f32>::new(8192.0)), sy_: JC::new(Ta::<u8>::new(8192.0)), tl_: JC::new(Ta::<f32>::new(8192.0)), fz_: JC::new(Ta::<f32>::new(8192.0)), L_: JC::new(Arr::<Ta<f32>>::of(vec![Ta::<f32>::new(8192.0), Ta::<f32>::new(8192.0), Ta::<f32>::new(8192.0)])), st_: JC::new(Ta::<f32>::new(((256 * 64) as f64))), nb_: JC::new(Ta::<f32>::new(((256 * 64) as f64))) }));;
        gx_7267 = Ta::<f32>::new(8192.0);
        gz_7268 = Ta::<f32>::new(8192.0);
        y_7246 = 0.0;;
        'l1: while (y_7246 < 64.0) {
            x_7245 = 0.0;;
            'l2: while (x_7245 < 256.0) {
                a_7248 = (x_7245 / 256.0);;
                b_7249 = self.f_smooth01_150_0(a_7248, 0.75, 1);;
                u_7262 = self.f_smooth01_150_0((y_7246 / 64.0), 0.75, 1);;
                { let t0 = (self.g_G_7136.r().st_.get()); let t1 = ((y_7246 * 256.0) + x_7245); let t2 = self.f_n2_1113(0.022, 0.17, 3, x_7245, b_7249, y_7246, u_7262); t0.setf(t1, t2); };
                { let t3 = (self.g_G_7136.r().nb_.get()); let t4 = ((y_7246 * 256.0) + x_7245); let t5 = self.f_n2_1113(0.05, 0.06, 9, x_7245, b_7249, y_7246, u_7262); t3.setf(t4, t5); };
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        i_7247 = 0;;
        'l3: while (i_7247 < 8192) {
            { let t15 = (self.g_G_7136.r().sn_.get()); let t16 = i_7247; let t17 = { let t12 = (self.g_G_7136.r().sl_.get()); let t13 = i_7247; let t14 = { let t9 = (self.g_G_7136.r().fl_.get()); let t10 = i_7247; let t11 = { let t6 = (self.g_G_7136.r().ha_.get()); let t7 = i_7247; let t8 = 9; t6.seti(t7, t8); t8 }; t9.seti(t10, t11); t11 }; t12.seti(t13, t14); t14 }; t15.seti(t16, t17); };
            { let t21 = (self.g_G_7136.r().z_.get()); let t22 = i_7247; let t23 = { let t18 = (self.g_G_7136.r().fz_.get()); let t19 = i_7247; let t20 = 1; t18.seti(t19, t20); t20 }; t21.seti(t22, t23); };
            i_7247 = i_7247 + 1;
        }
        y_7246 = 9.0;;
        'l4: while (y_7246 < 40.0) {
            x_7245 = 0.0;;
            'l5: while (x_7245 < 128.0) {
                'c5: {
                    i_2_10225 = ((y_7246 * 128.0) + x_7245);;
                    a_3_10220 = self.f_crest_1110(x_7245);;
                    b_7249 = self.f_farhill_1111(x_7245);;
                    if ((y_7246 >= a_3_10220) && (y_7246 < b_7249)) {
                        m_7251 = 1;;
                        d_7250 = (y_7246 - a_3_10220);;
                        v_7252 = self.f_wnoise_616_0(((x_7245 * 0.2) + (d_7250 * 0.16)), ((d_7250 * 0.13) + 4.0));;
                        u_7262 = self.f_wnoise_616_0((((x_7245 * 0.5) + (d_7250 * 0.4)) + 20.0), (d_7250 * 0.2));;
                        v_2_10230 = (if ((x_7245 > 57.0) && (x_7245 < 72.0)) { (0.18 + (0.3 * v_7252)) } else { (((0.5 + ((v_7252 - 0.5) * 0.9)) + ((u_7262 - 0.5) * 0.35)) - (d_7250 * 0.022)) });;
                        if ((d_7250 < 1.1) && (x_7245 < 58.0)) {
                            v_2_10230 = 0.95;;
                        }
                        self.g_G_7136.r().z_.r().setf(i_2_10225, 0.93);;
                        sn_7254 = ((0.1 + (d_7250 * 0.035)) + (0.3 * u_7262));;
                        l0_7255 = (0.7 + (0.28 * self.f_smooth01_150_2(v_2_10230, 0.4, 0.6)));;
                        l1_7256 = (if (d_7250 < 1.2) { 0.85 } else { (0.14 + (0.35 * self.f_smooth01_150_2(v_2_10230, 0.5, 0.75))) });;
                        l2_7257 = (if (d_7250 < 1.2) { 0.9 } else { (0.25 + (0.4 * self.f_smooth01_150_2(v_2_10230, 0.4, 0.7))) });;
                    } else {
                        if (y_7246 >= b_7249) {
                            d_2_10228 = (y_7246 - b_7249);;
                            u_7262 = (i64f(m::floor((((x_7245 * 0.09) + (d_2_10228 * 0.35)) + 3.0))) as f64);;
                            a_4_10221 = self.f_hsh_615_1(((u_7262 * 5.3) + ((i64f(m::floor((d_2_10228 * 0.35))) as f64) * 2.1)));;
                            m_7251 = (if ((d_2_10228 > 1.5) && (a_4_10221 > 0.55)) { 15 } else { 2 });;
                            v_2_10230 = (if (d_2_10228 < 1.0) { 0.85 } else { (0.3 + (0.45 * a_4_10221)) });;
                            self.g_G_7136.r().z_.r().setf(i_2_10225, (0.72 - (d_2_10228 * 0.02)));;
                            sn_7254 = ((0.15 + (0.03 * d_2_10228)) + (0.4 * self.f_wnoise_616_0((x_7245 * 0.2), (y_7246 * 0.4))));;
                            l0_7255 = (0.7 + (0.25 * a_4_10221));;
                            l1_7256 = (if (d_2_10228 < 1.2) { 0.95 } else { (0.15 + (0.3 * a_4_10221)) });;
                            l2_7257 = (if (d_2_10228 < 1.2) { 0.8 } else { (0.2 + (0.3 * a_4_10221)) });;
                        } else {
                            break 'c5;
                        }
                    }
                    self.g_G_7136.r().fz_.r().setf(i_2_10225, (self.g_G_7136.r().z_.r().getf(i_2_10225) * 1.25));;
                    self.g_G_7136.r().m_.r().setif(i_2_10225, m_7251);;
                    { let t24 = (self.g_G_7136.r().sh_.get()); let t25 = i_2_10225; let t26 = self.f_clamp_2_1(i64f(m::floor(((v_2_10230 + ((self.f_bayer_32(x_7245, y_7246) - 0.5) * 0.06)) * 5.0))), 0, 4); t24.setif(t25, t26); };
                    { let t30 = (self.g_G_7136.r().sn_.get()); let t31 = i_2_10225; let t32 = { let t27 = (self.g_G_7136.r().sl_.get()); let t28 = i_2_10225; let t29 = sn_7254; t27.setf(t28, t29); t29 }; t30.setf(t31, t32); };
                    { let t33 = (self.g_G_7136.r().ha_.get()); let t34 = i_2_10225; let t35 = (if (m_7251 == 1) { 9.0 } else { (0.35 + (0.7 * self.f_hsh_615_1(((x_7245 * 7.1) + (y_7246 * 13.3))))) }); t33.setf(t34, t35); };
                    self.g_G_7136.r().L_.r().at(0).setf(i_2_10225, l0_7255);;
                    self.g_G_7136.r().L_.r().at(1).setf(i_2_10225, l1_7256);;
                    self.g_G_7136.r().L_.r().at(2).setf(i_2_10225, l2_7257);;
                    { let t36 = (self.g_G_7136.r().wp_.get()); let t37 = i_2_10225; let t38 = self.f_m1_619((((x_7245 / 60.0) + (y_7246 / 30.0)) * 256.0), 256); t36.setf(t37, t38); };
                    self.g_G_7136.r().sx_.r().setf(i_2_10225, ((x_7245 * 1.3) + 400.0));;
                    self.g_G_7136.r().sy_.r().setif(i_2_10225, 60);;
                }
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        x_7245 = 0.0;;
        'l6: while (x_7245 < 128.0) {
            top_7263 = 64;; Z_7261 = 8.0;;
            'l7: while ((Z_7261 < 72.0) && (top_7263 > 0)) {
                'c7: {
                    X_7260 = ((((x_7245 + 0.5) - 64.0) / 110.0) * Z_7261);;
                    h_7265 = self.f_relief_1108(X_7260, Z_7261);;
                    r_7258 = self.f_ribbon_1109(X_7260, Z_7261);;
                    q_7259 = (r_7258[0] - (i64f(m::floor(r_7258[0])) as f64));;
                    a_5_10222 = (if ((r_7258[1] > 0.0) && (q_7259 < 0.72)) { m::sqrt(m::max(0.0, m::sin(((q_7259 / 0.72) * 3.141592653589793)))) } else { 0.0 });;
                    y1_7264 = i64f(m::ceil(((20.0 + ((110.0 * ((4.6 - h_7265) - (0.42 * a_5_10222))) / Z_7261)) - 0.5)));;
                    if (y1_7264 >= top_7263) {
                        break 'c7;
                    }
                    y_7246 = ((top_7263 - 1) as f64);;
                    'l8: while (y_7246 >= (0.max(y1_7264) as f64)) {
                        i_3_10226 = ((y_7246 * 128.0) + x_7245);;
                        hx_7266 = ((self.f_relief_1108((X_7260 + 0.3), Z_7261) - self.f_relief_1108((X_7260 - 0.3), Z_7261)) / 0.6);;
                        self.f_near__1115(i_3_10226, x_7245, y_7246, X_7260, Z_7261, h_7265, hx_7266, r_7258, q_7259, a_5_10222);
                        y_7246 = y_7246 - 1.0;
                    }
                    top_7263 = 0.max(y1_7264);;
                }
                Z_7261 = (Z_7261 + 0.03);;
            }
            x_7245 = x_7245 + 1.0;
        }
        ZH_7271 = 0.5;
        ZH_7271 = 0.72;;
        (Arr::<[f64; 4]>::of(vec![[7.0, 24.0, 4.0, 2.0], [11.0, 22.0, 3.0, 3.0], [19.0, 21.0, 4.0, 3.0], [23.0, 23.0, 4.0, 2.0], [27.0, 25.0, 3.0, 2.0], [14.0, 24.0, 5.0, 2.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut q_7317: [f64; 4] = b0_;         x_7245 = q_7317[0];;
        'l9: while (x_7245 < (q_7317[0] + q_7317[2])) {
            self.f_put_1116(x_7245, (q_7317[1] - 1.0), 4, 2, 0.8, 0.5, 0.6, (0.45 + (0.9 * self.f_hsh_615_1((x_7245 * 2.3)))), ZH_7271);
            y_7246 = q_7317[1];;
            'l10: while (y_7246 < (q_7317[1] + q_7317[3])) {
                self.f_put_1116(x_7245, y_7246, 3, (if (x_7245 == ((q_7317[0] + q_7317[2]) - 1.0)) { 1 } else { 2 }), 0.85, (if same(x_7245, q_7317[0]) { 0.8 } else { 0.3 }), 0.5, f64::NAN, ZH_7271);
                y_7246 = y_7246 + 1.0;
            }
            x_7245 = x_7245 + 1.0;
        }
 });
        y_7246 = 16.0;;
        'l11: while (y_7246 < 24.0) {
            x_7245 = 15.0;;
            'l12: while (x_7245 < 18.0) {
                self.f_put_1116(x_7245, y_7246, 3, (if (x_7245 == 17.0) { 1 } else { 3 }), (if (x_7245 == 17.0) { 0.5 } else { 0.95 }), (if (x_7245 == 15.0) { 0.9 } else { 0.25 }), (if (x_7245 == 17.0) { 0.35 } else { 0.65 }), f64::NAN, ZH_7271);
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        self.f_put_1116(16.0, 17.0, 5, 0, 0.5, 0.2, 0.2, f64::NAN, ZH_7271);
        self.f_put_1116(16.0, 18.0, 5, 0, 0.5, 0.2, 0.2, f64::NAN, ZH_7271);
        self.f_put_1116(16.0, 15.0, 4, 2, 0.9, 0.7, 0.7, 0.1, ZH_7271);
        self.f_put_1116(16.0, 14.0, 4, 2, 0.9, 0.7, 0.7, 0.1, ZH_7271);
        ZH_7271 = 0.46;;
        self.f_box_1117(74, 90, 20, 34, 87, ZH_7271);
        y_7246 = 14.0;;
        'l13: while (y_7246 < 20.0) {
            x_7245 = 73.0;;
            'l14: while (x_7245 < 92.0) {
                if ((x_7245 >= ((91.0 - y_7246) - ((if (y_7246 > 17.0) { 1 } else { 0 }) as f64))) && (x_7245 <= (72.0 + y_7246))) {
                    self.f_rf_1118(x_7245, y_7246, (x_7245 < (86.0 + ((y_7246 - 14.0) * 0.5))), (if (y_7246 == 19.0) { 1 } else { (if ((x_7245 % 3.0) == 0.0) { 2 } else { 3 }) }), ZH_7271);
                }
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        y_7246 = 10.0;;
        'l15: while (y_7246 < 15.0) {
            self.f_put_1116(83.0, y_7246, 3, (if (y_7246 == 10.0) { 4 } else { 3 }), 0.95, 0.9, 0.6, (if (y_7246 == 10.0) { 0.2 } else { f64::NAN }), ZH_7271);
            self.f_put_1116(84.0, y_7246, 3, 1, 0.5, 0.15, 0.4, (if (y_7246 == 10.0) { 0.2 } else { f64::NAN }), ZH_7271);
            y_7246 = y_7246 + 1.0;
        }
        self.g_WIN_7149.clone().for_each(|b0_: [f64; 2], b1_: i64| { let mut q_7318: [f64; 2] = b0_;         y_7246 = 0.0;;
        'l16: while (y_7246 < 3.0) {
            self.f_put_1116((q_7318[0] - 1.0), (q_7318[1] + y_7246), 12, 3, 0.98, 0.8, 0.7, f64::NAN, ZH_7271);
            self.f_put_1116((q_7318[0] + 2.0), (q_7318[1] + y_7246), 12, 2, 0.95, 0.55, 0.6, f64::NAN, ZH_7271);
            self.f_put_1116(q_7318[0], (q_7318[1] + y_7246), 11, (if tr(y_7246) { 0 } else { 1 }), 0.7, 0.35, 0.35, f64::NAN, ZH_7271);
            self.f_put_1116((q_7318[0] + 1.0), (q_7318[1] + y_7246), 11, (if tr(y_7246) { 0 } else { 1 }), 0.7, 0.3, 0.3, f64::NAN, ZH_7271);
            y_7246 = y_7246 + 1.0;
        }
 });
        y_7246 = 28.0;;
        'l17: while (y_7246 < 35.0) {
            x_7245 = 82.0;;
            'l18: while (x_7245 < 85.0) {
                self.f_put_1116(x_7245, y_7246, (if (y_7246 == 28.0) { 3 } else { 12 }), (if (y_7246 == 28.0) { 4 } else { (if (x_7245 == 82.0) { 2 } else { 1 }) }), 0.85, 0.6, 0.5, f64::NAN, ZH_7271);
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        self.f_box_1117(91, 103, 26, 35, 101, ZH_7271);
        y_7246 = 22.0;;
        'l19: while (y_7246 < 26.0) {
            x_7245 = 91.0;;
            'l20: while (x_7245 < (102.0 + (y_7246 - 22.0))) {
                self.f_rf_1118(x_7245, y_7246, true, (if (y_7246 == 25.0) { 1 } else { (if (((x_7245 + 1.0) % 3.0) == 0.0) { 2 } else { 3 }) }), ZH_7271);
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        y_7246 = 28.0;;
        'l21: while (y_7246 < 36.0) {
            x_7245 = 93.0;;
            'l22: while (x_7245 < 100.0) {
                if ((y_7246 > 28.0) || ((x_7245 > 93.0) && (x_7245 < 99.0))) {
                    self.f_put_1116(x_7245, y_7246, 5, 0, 0.5, 0.3, 0.3, f64::NAN, ZH_7271);
                }
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        (Arr::<Sym>::of(vec![Sym(134), Sym(135), Sym(136), Sym(137), Sym(138), Sym(139), Sym(140)])).for_each(|b0_: Sym, b1_: i64| { let mut r_7319: Sym = b0_; let mut j_7320: i64 = b1_;         x_7245 = 0.0;;
        'l23: while (x_7245 < 7.0) {
            a_6_10223 = self.st.char_at(r_7319, x_7245);;
            if (a_6_10223 != Sym(48)) {
                self.f_put_1116((93.0 + x_7245), ((29 + j_7320) as f64), 13, (if (a_6_10223 == Sym(74)) { 4 } else { (if (a_6_10223 == Sym(68)) { 1 } else { (if (x_7245 < 2.0) { 3 } else { 2 }) }) }), 0.95, 0.9, 0.8, f64::NAN, ZH_7271);
            }
            x_7245 = x_7245 + 1.0;
        }
 });
        y_7246 = 18.0;;
        'l24: while (y_7246 < 23.0) {
            self.f_put_1116(98.0, y_7246, 3, (if (y_7246 == 18.0) { 4 } else { 3 }), 0.95, 0.9, 0.6, (if (y_7246 == 18.0) { 0.2 } else { f64::NAN }), ZH_7271);
            self.f_put_1116(99.0, y_7246, 3, 1, 0.5, 0.15, 0.4, (if (y_7246 == 18.0) { 0.2 } else { f64::NAN }), ZH_7271);
            y_7246 = y_7246 + 1.0;
        }
        y_7246 = 21.0;;
        'l25: while (y_7246 < 36.0) {
            x_7245 = 61.0;;
            'l26: while (x_7245 < 68.0) {
                a_7_10224 = ((x_7245 - 61.0) / 6.0);;
                self.f_put_1116(x_7245, y_7246, 3, (if (a_7_10224 < 0.2) { 4 } else { (if (a_7_10224 < 0.6) { 3 } else { (if (a_7_10224 < 0.8) { 2 } else { 1 }) }) }), (1.0 - (a_7_10224 * 0.5)), (1.0 - (a_7_10224 * 0.95)), (0.75 - (a_7_10224 * 0.45)), f64::NAN, ZH_7271);
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        y_7246 = 15.0;;
        'l27: while (y_7246 < 21.0) {
            x_7245 = ((64.0 - (y_7246 - 14.0)) + ((if (y_7246 > 18.0) { 0 } else { 1 }) as f64));;
            'l28: while (x_7245 <= ((64.0 + (y_7246 - 14.0)) - ((if (y_7246 > 18.0) { 0 } else { 1 }) as f64))) {
                if (m::abs((x_7245 - 64.0)) < 5.0) {
                    self.f_rf_1118(x_7245, y_7246, (x_7245 < 65.0), (if (y_7246 == 20.0) { 1 } else { (3 - (if (x_7245 > 64.0) { 1 } else { 0 })) }), ZH_7271);
                }
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        self.f_put_1116(64.0, 14.0, 4, 3, 0.95, 0.9, 0.7, 0.1, ZH_7271);
        (Arr::<[f64; 2]>::of(vec![[62.0, 23.0], [64.0, 23.0], [66.0, 23.0], [63.0, 25.0], [65.0, 25.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut q_7321: [f64; 2] = b0_;         self.f_put_1116(q_7321[0], q_7321[1], 5, 0, 0.45, 0.25, 0.25, f64::NAN, ZH_7271);
 });
        x_7245 = 61.0;;
        'l29: while (x_7245 < 68.0) {
            self.f_put_1116(x_7245, 27.0, 3, 4, 0.95, (1.0 - ((x_7245 - 61.0) * 0.14)), 0.75, 0.3, ZH_7271);
            x_7245 = x_7245 + 1.0;
        }
        y_7246 = 31.0;;
        'l30: while (y_7246 < 36.0) {
            x_7245 = 63.0;;
            'l31: while (x_7245 < 65.0) {
                self.f_put_1116(x_7245, y_7246, 12, 1, 0.8, 0.5, 0.5, f64::NAN, ZH_7271);
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        ZH_7271 = 0.24;;
        y_7246 = 40.0;;
        'l32: while (y_7246 < 45.0) {
            x_7245 = 119.0;;
            'l33: while (x_7245 < 127.0) {
                if ((y_7246 > 40.0) || ((x_7245 > 119.0) && (x_7245 < 126.0))) {
                    self.f_put_1116(x_7245, y_7246, 3, (if (y_7246 == 40.0) { 4 } else { (if (((x_7245 + (((i32f(y_7246) & i32i(1)) * 2) as f64)) % 4.0) == 0.0) { 1 } else { (if (x_7245 > 124.0) { 1 } else { 3 }) }) }), (if (y_7246 == 40.0) { 1.0 } else { (0.9 - ((x_7245 - 119.0) * 0.05)) }), (if (y_7246 == 40.0) { 0.8 } else { (0.9 - ((x_7245 - 119.0) * 0.12)) }), 0.6, (if (y_7246 == 40.0) { 0.2 } else { f64::NAN }), ZH_7271);
                }
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        y_7246 = 35.0;;
        'l34: while (y_7246 < 40.0) {
            self.f_put_1116(120.0, y_7246, 16, 1, 0.8, 0.6, 0.5, f64::NAN, ZH_7271);
            self.f_put_1116(125.0, y_7246, 16, 0, 0.7, 0.3, 0.4, f64::NAN, ZH_7271);
            y_7246 = y_7246 + 1.0;
        }
        y_7246 = 32.0;;
        'l35: while (y_7246 < 35.0) {
            x_7245 = (121.0 - (y_7246 - 32.0));;
            'l36: while (x_7245 < (125.0 + (y_7246 - 32.0))) {
                self.f_rf_1118(x_7245, y_7246, (x_7245 < 123.0), (if (y_7246 == 34.0) { 1 } else { 3 }), ZH_7271);
                x_7245 = x_7245 + 1.0;
            }
            y_7246 = y_7246 + 1.0;
        }
        y_7246 = 35.0;;
        'l37: while (y_7246 < 38.0) {
            self.f_put_1116(123.0, y_7246, 16, 2, 0.7, 0.4, 0.5, f64::NAN, ZH_7271);
            y_7246 = y_7246 + 1.0;
        }
        self.f_put_1116(122.0, 38.0, 13, 2, 0.9, 0.7, 0.6, f64::NAN, ZH_7271);
        self.f_put_1116(123.0, 38.0, 13, 1, 0.8, 0.4, 0.5, f64::NAN, ZH_7271);
        self.f_pine__1123();
    }

    fn f_ease__1128_0(&self, w_7352: &R<S11>, n_7353: Sym, dt_7354: f64, T_7355: i64) {
        let mut z_7356: Sym = Sym(0);
        let mut t_7357: f64 = f64::NAN;
        let mut i_7358: f64 = f64::NAN;
        if (w_7352.dg(n_7353) >= 1.0) {
            return;
        }
        t_7357 = m::min(1.0, (w_7352.dg(n_7353) + (dt_7354 / (T_7355 as f64))));
        i_7358 = ((1.0 - t_7357) / (1.0 - w_7352.dg(n_7353)));
        let t0 = w_7352.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(144), Sym(130), Sym(141), Sym(145), Sym(146), Sym(143), Sym(142), Sym(132), Sym(147), Sym(131), Sym(148)]) {
            let on_ = match k_ { _ => !t0.dg(k_).is_nan() };
            if !on_ { continue; }
            z_7356 = k_;
                { let t1 = z_7356; let t2 = w_7352.dg(t1); let t3 = (t2 * i_7358); w_7352.ds(t1, t3);  };
        }
        w_7352.ds(n_7353, t_7357);;
    }

    fn f_ease__1128_1(&self, w_7352: &Arr<f64>, n_7353: f64, dt_7354: f64, T_7355: i64) {
        let mut z_7356: i64 = 0;
        let mut t_7357: f64 = f64::NAN;
        let mut i_7358: f64 = f64::NAN;
        if (w_7352.getf(n_7353) >= 1.0) {
            return;
        }
        t_7357 = m::min(1.0, (w_7352.getf(n_7353) + (dt_7354 / (T_7355 as f64))));
        i_7358 = ((1.0 - t_7357) / (1.0 - w_7352.getf(n_7353)));
        let t0 = w_7352.clone();
        'l1: for i_ in 0..t0.len() {
            z_7356 = i_;
                { let t1 = z_7356; let t2 = w_7352.get(t1); let t3 = (t2 * i_7358); w_7352.set(t1, t3);  };
        }
        w_7352.setf(n_7353, t_7357);;
    }

    fn f_state_1131(&self, k_7363: &R<S8>, s_7364: &R<S5>, o_7365: &R<S0>) -> Sym {
        let mut sc_7366: Sym = Sym(0);
        let mut n_7367: f64 = f64::NAN;
        let mut i_7368: i64 = 0;
        let mut j_7369: i64 = 0;
        let mut w_7370: Sym = Sym(0);
        let mut q_7371: Sym = Sym(0);
        let mut dt_7372: f64 = f64::NAN;
        let mut a_7373: Arr<f64> = <Arr<f64>>::u();
        let mut b_7374: [f64; 3] = <[f64; 3]>::u();
        let mut t_7375: f64 = f64::NAN;
        let mut v_7376: f64 = f64::NAN;
        let mut w_3_10263: Sym = Sym(0);
        let mut q_3_10265: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut t_3_10268: f64 = f64::NAN;
        let mut t_4_10269: i64 = 0;
        let mut j_2_10270: i64 = 0;
        sc_7366 = (if (o_7365.page_.get().some() && (self.g_NUM_7132.dg(o_7365.page_.get())).some()) { o_7365.page_.get() } else { (if (o_7365.wx_.get() == Sym(141)) { Sym(141) } else { (if (o_7365.wx_.get() == Sym(132)) { Sym(132) } else { (if (o_7365.wx_.get() == Sym(131)) { Sym(131) } else { (if (o_7365.wx_.get() == Sym(130)) { Sym(130) } else { (if (o_7365.wind_.get() > 22.0) { Sym(142) } else { Sym(133) }) }) }) }) }) });
        n_7367 = { let t0 = ({ let t1: f64 = 0.0; let t2: f64 = 1.0; let t3: f64 = 2.0; R::new(S24 { d: [Cell::new(t1), Cell::new(t2), Cell::new(t3)], x: Default::default() }) }).dg(o_7365.tod_.get()); if tr(t0) { t0 } else { 0.0 } };
        dt_7372 = k_7363.dt_.get();
        if !s_7364.wt_.get().some() {
            s_7364.first_.set(true);;
            s_7364.wt_.set(R::new(S11 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), ord: Ord_::of(vec![]) }));;
            self.g_WX_7127.clone().for_each(|b0_: Sym, b1_: i64| { let mut w_7377: Sym = b0_;         s_7364.wt_.r().ds(w_7377, 0.0);;
 });
            s_7364.wt_.r().ds(sc_7366, 1.0);;
            s_7364.hw_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0]));;
            s_7364.hw_.r().setf(n_7367, 1.0);;
            s_7364.g_.set(<NMap<f64>>::of());;
            s_7364.sc_.set(sc_7366);;
            s_7364.hr_.set(n_7367);;
            s_7364.ka_.set(99.0);;
            s_7364.kh_.set(99.0);;
            s_7364.gt_.set(0.37);;
            s_7364.wp_.set(0.0);;
            s_7364.dd_.set(0.0);;
            s_7364.sd_.set(0.0);;
            s_7364.ac_.set(R::new(S12 {  }));;
            s_7364.lm_.set(f64::NAN);;
        }
        if (s_7364.sc_.get() != sc_7366) {
            if ((((sc_7366 == Sym(133)) || (sc_7366 == Sym(143))) && tr(({ let t4: f64 = 1.0; let t5: f64 = 1.0; R::new(S25 { d: [Cell::new(t4), Cell::new(t5)], x: Default::default() }) }).dg(s_7364.sc_.get()))) && (s_7364.ka_.get() > 6.0)) {
                s_7364.bow_.set(0.0);;
            } else {
                if ((sc_7366 != Sym(133)) && (sc_7366 != Sym(143))) {
                    s_7364.bow_.set(f64::NAN);;
                }
            }
            s_7364.sc_.set(sc_7366);;
            s_7364.ka_.set(0.0);;
        }
        if !same(s_7364.hr_.get(), n_7367) {
            s_7364.hr_.set(n_7367);;
            s_7364.kh_.set(0.0);;
        }
        {  let t6 = s_7364.ka_.get(); let t7 = (t6 + dt_7372); s_7364.ka_.set(t7);  };
        {  let t8 = s_7364.kh_.get(); let t9 = (t8 + dt_7372); s_7364.kh_.set(t9);  };
        self.f_ease__1128_0(&s_7364.wt_.get(), sc_7366, dt_7372, 10);
        self.f_ease__1128_1(&s_7364.hw_.get(), n_7367, dt_7372, 12);
        self.g_HWT_7157.set(s_7364.hw_.get());;
        self.g_KEYS_7133.clone().for_each(|b0_: Sym, b1_: i64| { let mut q_7378: Sym = b0_;         let mut v_7379: f64 = f64::NAN;
        v_7379 = 0.0;
        let t10 = s_7364.wt_.get();
        'l1: for k_ in t10.ord.keys(&[Sym(144), Sym(130), Sym(141), Sym(145), Sym(146), Sym(143), Sym(142), Sym(132), Sym(147), Sym(131), Sym(148)]) {
            let on_ = match k_ { _ => !t10.dg(k_).is_nan() };
            if !on_ { continue; }
            w_7370 = k_;
                v_7379 = (v_7379 + ({ let t11 = self.g_NUM_7132.dg(w_7370).dg(q_7378); if tr(t11) { t11 } else { 0.0 } } * s_7364.wt_.r().dg(w_7370)));;
        }
        self.g_P_7154.ds(q_7378, v_7379);;
 });
        let t12 = self.g_UP_7162.clone();
        'l2: for k_ in t12.ord.keys(&[Sym(150), Sym(151), Sym(152), Sym(153), Sym(149), Sym(154), Sym(155)]) {
            let on_ = match k_ { _ => !t12.dg(k_).is_nan() };
            if !on_ { continue; }
            q_7371 = k_;
                v_7376 = s_7364.g_.r().get((q_7371.0 as f64));;
                t_7375 = { let t13 = self.g_NUM_7132.dg(sc_7366).dg(q_7371); if tr(t13) { t13 } else { 0.0 } };;
                if v_7376.is_nan() {
                    v_7376 = t_7375;;
                } else {
                    if ((s_7364.ka_.get() > ((if (q_7371 == Sym(149)) { 2 } else { 4 }) as f64)) || ((v_7376 > t_7375) && (s_7364.ka_.get() > 2.0))) {
                        v_7376 = (if (v_7376 < t_7375) { m::min(t_7375, (v_7376 + (dt_7372 / self.g_UP_7162.dg(q_7371)))) } else { m::max(t_7375, (v_7376 - (dt_7372 / self.g_UP_7162.dg(q_7371)))) });;
                    }
                }
                { let t14 = s_7364.g_.get(); let t15 = q_7371; let t16 = { let t17 = q_7371; let t18 = v_7376; self.g_P_7154.ds(t17, t18); t18 }; t14.set((t15.0 as f64), t16); };
        }
        {  let t19 = s_7364.gt_.get(); let t20 = (t19 + (dt_7372 * (0.17 + (0.2 * self.g_P_7154.d[0].get())))); s_7364.gt_.set(t20);  };
        {  let t21 = s_7364.wp_.get(); let t22 = (t21 + (dt_7372 * ((5.0 + (8.0 * self.g_P_7154.d[1].get())) + (4.0 * self.g_P_7154.d[0].get())))); s_7364.wp_.set(t22);  };
        {  let t23 = s_7364.dd_.get(); let t24 = (t23 + (dt_7372 * ((1.0 + (8.0 * self.g_P_7154.d[0].get())) + (1.4 * self.g_P_7154.d[2].get())))); s_7364.dd_.set(t24);  };
        {  let t25 = s_7364.sd_.get(); let t26 = (t25 + (dt_7372 * 5.2)); s_7364.sd_.set(t26);  };
        self.g_CUR_7156.set(Arr::<Arr<f64>>::of(vec![]));;
        j_7369 = 0;;
        'l3: while (j_7369 < 8) {
            let _ = self.g_CUR_7156.r().push(Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]));
            j_7369 = j_7369 + 1;
        }
        self.g_SK_7155.set(Arr::<Arr<Arr<f64>>>::of(vec![<Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u(), <Arr<Arr<f64>>>::u()]));;
        i_7368 = 0;;
        'l4: while (i_7368 < 3) {
            'c4: {
                if (s_7364.hw_.r().get(i_7368) < 0.001) {
                    break 'c4;
                }
                q_3_10265 = { let t27 = self.g_SK_7155.get(); let t28 = i_7368; let t29 = Arr::<Arr<f64>>::of(vec![]); t27.set(t28, t29.clone()); t29 };;
                j_2_10270 = 0;;
                'l5: while (j_2_10270 < 8) {
                    a_7373 = { let t30 = j_2_10270; let t31 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]); q_3_10265.set(t30, t31.clone()); t31 };;
                    let t32 = s_7364.wt_.get();
                    'l6: for k_ in t32.ord.keys(&[Sym(144), Sym(130), Sym(141), Sym(145), Sym(146), Sym(143), Sym(142), Sym(132), Sym(147), Sym(131), Sym(148)]) {
                        let on_ = match k_ { _ => !t32.dg(k_).is_nan() };
                        if !on_ { continue; }
                        w_3_10263 = k_;
                            if (s_7364.wt_.r().dg(w_3_10263) > 0.001) {
                                b_7374 = self.g_LT_7134.dg(w_3_10263).at(i_7368).get(j_2_10270);;
                                t_3_10268 = s_7364.wt_.r().dg(w_3_10263);;
                                {  let t33 = a_7373.get(0); let t34 = (t33 + (b_7374[0] * t_3_10268)); a_7373.set(0, t34);  };
                                {  let t35 = a_7373.get(1); let t36 = (t35 + (b_7374[1] * t_3_10268)); a_7373.set(1, t36);  };
                                {  let t37 = a_7373.get(2); let t38 = (t37 + (b_7374[2] * t_3_10268)); a_7373.set(2, t38);  };
                            }
                    }
                    t_4_10269 = 0;;
                    'l7: while (t_4_10269 < 3) {
                        { let t39 = (self.g_CUR_7156.r().get(j_2_10270)); let t40 = t_4_10269; let t41 = t39.get(t40); let t42 = (t41 + (a_7373.get(t_4_10269) * s_7364.hw_.r().get(i_7368))); t39.set(t40, t42);  };
                        t_4_10269 = t_4_10269 + 1;
                    }
                    j_2_10270 = j_2_10270 + 1;
                }
            }
            i_7368 = i_7368 + 1;
        }
        self.g_P_7154.d[3].set((1.0 - s_7364.hw_.r().get(0)));;
        self.g_BR_7158.set((0.95 + (0.05 * m::sin((k_7363.t_.get() * 0.9)))));;
        return sc_7366;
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

    fn f_make_595(&self, c_3777: &R<S30>) -> R<S13> {
        let mut f_3778: R<S13> = <R<S13>>::u();
        f_3778 = R::new(S13 { m_: JC::new(<R<S31>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(157)) { 1.0 } else { (if (c_3777.size_.get() == Sym(158)) { 0.66 } else { (if (c_3777.size_.get() == Sym(159)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3778.sx_.set(m::max(f_3778.sx_.get(), (((f_3778.x1_.get() - f_3778.x0_.get()) + 12.0) / 148.0)));;
        return f_3778.clone();
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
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
        let mut i_2_9067: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_9067 = (K_3783 - 1);;
        'l2: while (i_2_9067 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_9067) * ((i_2_9067 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_9067);;
            o_3795.set(i_2_9067, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_9067 = i_2_9067 - 1;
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
        L_3782 = { let t0 = only_3781; if t0.some() { t0 } else { Sym(160) } };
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
        let mut j_2_9051: i64 = 0;
        let mut f_2_9052: f64 = f64::NAN;
        let mut g_2_9053: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_9052 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_9053 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_9051 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_9052)) + (l_g_NZ_3703.get((a_3745 + j_2_9051)) * f_2_9052)) * (1.0 - g_2_9053)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_9052)) + (l_g_NZ_3703.get((b_3746 + j_2_9051)) * f_2_9052)) * g_2_9053));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S13>) {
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
        let mut y_2_9070: i64 = 0;
        let mut y_3_9071: i64 = 0;
        let mut y_4_9072: i64 = 0;
        let mut y_5_9073: i64 = 0;
        let mut y_6_9074: i64 = 0;
        let mut x_3_9076: i64 = 0;
        let mut x_4_9077: i64 = 0;
        let mut x_5_9078: i64 = 0;
        let mut d_3_9080: f64 = f64::NAN;
        let mut c_3_9082: i64 = 0;
        let mut c_4_9083: i64 = 0;
        let mut c_5_9084: i64 = 0;
        let mut b_3_9086: f64 = f64::NAN;
        let mut a_3_9088: f64 = f64::NAN;
        let mut a_4_9089: f64 = f64::NAN;
        let mut i_3_9091: i64 = 0;
        let mut i_4_9092: i64 = 0;
        let mut i_5_9093: i64 = 0;
        let mut p_3_9095: i64 = 0;
        let mut p_4_9096: f64 = f64::NAN;
        let mut j_3_9098: i64 = 0;
        let mut j_4_9099: i64 = 0;
        let mut q_3_9101: i64 = 0;
        let mut q_4_9102: f64 = f64::NAN;
        let mut g_3_9104: i64 = 0;
        let mut g_4_9105: f64 = f64::NAN;
        let mut g_5_9106: f64 = f64::NAN;
        let mut g_6_9107: f64 = f64::NAN;
        let mut g_7_9108: f64 = f64::NAN;
        let mut g_8_9109: f64 = f64::NAN;
        let mut e_3_9111: f64 = f64::NAN;
        let mut e_4_9112: R<S32> = <R<S32>>::u();
        let mut hi_3_9115: f64 = f64::NAN;
        let mut lo_3_9117: f64 = f64::NAN;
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
                g_3_9104 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_9104, (a_3813 / d_3816));;
                    H_3822.set(g_3_9104, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_9104, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_9111 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_9111 > 1.01) {
            i_3_9091 = 0;;
            'l5: while (i_3_9091 < A_3821.len()) {
                { let t0 = i_3_9091; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_9091) - 0.45) * e_3_9111)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_9091; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_9091) - 0.4) * e_3_9111)), 0, 1); U_3823.set(t2, t3); };
                i_3_9091 = i_3_9091 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S31 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S32>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_9076 = 0;;
        'l6: while (x_3_9076 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_9076; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_9076; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_9070 = 0;;
            'l7: while (y_2_9070 < h_3806) {
                if (A_3821.get(((((y_2_9070 + 1) * s_3807) + x_3_9076) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_9076) < 0) {
                        m_3824.ty_.r().seti(x_3_9076, y_2_9070);;
                    }
                    m_3824.by_.r().seti(x_3_9076, y_2_9070);;
                }
                y_2_9070 = y_2_9070 + 1;
            }
            x_3_9076 = x_3_9076 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S32>>::of(vec![]));;
        i_4_9092 = 0;;
        'l8: while (i_4_9092 < 2) {
            c_3_9082 = 0;; y_3_9071 = 1;;
            'l9: while (y_3_9071 <= h_3806) {
                if (A_3821.get(((y_3_9071 * s_3807) + (if (i_4_9092 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_9082 = c_3_9082 + 1;
                }
                y_3_9071 = y_3_9071 + 1;
            }
            q_3_9101 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_9092; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_9082 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_9082 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_9112 = R::new(S32 { p_: JC::new(Ta::<i32>::new(((q_3_9101 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_9101 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_9101 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_9101 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_9112.clone());
            d_3_9080 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_9092 * 40) as f64));;
            x_4_9077 = 0;;
            'l10: while (x_4_9077 < q_3_9101) {
                u_3802 = (((x_4_9077 as f64) + 0.5) / (q_3_9101 as f64));;
                j_3_9098 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_9077 as f64) * 1.35)))));;
                if (i_4_9092 != 0) {
                    j_3_9098 = ((w_3805 - 1) - j_3_9098);;
                }
                g_4_9105 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_9088 = self.f_cl_590_1((m::pow(g_4_9105, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_9077 as f64) * 0.17) / sx_3803) + d_3_9080), 3.0) * 2.0) + self.f_nz_591(((((x_4_9077 as f64) * 0.45) / sx_3803) + d_3_9080), 9.0))))), 0.05, 1);;
                a_4_9089 = (1.0 - ((1.0 - a_3_9088) * m::min(1.0, ((x_4_9077 as f64) / 3.0))));;
                b_3_9086 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_9077 as f64) * 0.09) / sx_3803) + d_3_9080), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_9072 = (h_3806 - 1);;
                'l11: while (y_4_9072 >= 0) {
                    if (A_3821.get(((((y_4_9072 + 1) * s_3807) + j_3_9098) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_9072 as f64);;
                        }
                        lo_3826 = (y_4_9072 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_9072 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_9072 = y_4_9072 - 1;
                }
                if ((x_4_9077 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_9077 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_9112.m_.r().set(x_4_9077, (0.85 * m::min(1.0, (((x_4_9077 + 1) as f64) / 4.0))));;
                y_5_9073 = 0;;
                'l12: while (y_5_9073 < h_3806) {
                    'c12: {
                        g_5_9106 = (b_3_9086 + ((((y_5_9073 as f64) + 0.5) - b_3_9086) / (if ((y_5_9073 as f64) < b_3_9086) { a_4_9089 } else { (0.2 + (0.8 * a_4_9089)) })));;
                        p_3_9095 = i64f(m::floor(g_5_9106));;
                        if (((p_3_9095 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_9095 > (-5))) {
                            p_3_9095 = 0;;
                        }
                        c_4_9083 = ((y_5_9073 * q_3_9101) + x_4_9077);;
                        if ((p_3_9095 < 0) || (p_3_9095 >= h_3806)) {
                            e_4_9112.k_.r().seti(c_4_9083, 0);;
                            break 'c12;
                        }
                        e_4_9112.p_.r().seti(c_4_9083, ((p_3_9095 * w_3805) + j_3_9098));;
                        g_6_9107 = ((0.5 + (self.f_nz_591((((((x_4_9077 as f64) * 0.1) / sx_3803) + ((y_5_9073 as f64) * 0.05)) + d_3_9080), ((((y_5_9073 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_9077 as f64) * 0.31) / sx_3803) + d_3_9080), ((((y_5_9073 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_9112.k_.get(); let t15 = c_4_9083; let t16 = self.f_cl_590_0((((g_6_9107 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_9095 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_9112.k_.get(); let t18 = c_4_9083; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_9077 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_9108 = self.f_cl_590_0((((p_3_9095 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_9112.v_.get(); let t22 = c_4_9083; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_9108)) + (0.4 * self.f_nz_591(((((x_4_9077 as f64) * 0.13) / sx_3803) + d_3_9080), ((((y_5_9073 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_9092 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_9073 = y_5_9073 + 1;
                }
                x_4_9077 = x_4_9077 + 1;
            }
            i_4_9092 = i_4_9092 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_9093 = 0;;
        'l13: while (i_5_9093 < 2) {
            if !tr(m_3824.L_.r().get(i_5_9093)) {
                y_6_9074 = 0;;
                'l14: while (y_6_9074 < h_3806) {
                    'c14: {
                        x_5_9078 = 0;;
                        'l15: while ((x_5_9078 < w_3805) && (A_3821.get((((y_6_9074 + 1) * s_3807) + (if (i_5_9093 != 0) { (w_3805 - x_5_9078) } else { (x_5_9078 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_9074 * w_3805) + (if (i_5_9093 != 0) { ((w_3805 - 1) - x_5_9078) } else { x_5_9078 })), 1);;
                            x_5_9078 = x_5_9078 + 1;
                        }
                        if (x_5_9078 >= w_3805) {
                            break 'c14;
                        }
                        j_4_9099 = 0;;
                        'l16: while ((j_4_9099 < 26) && ((x_5_9078 + j_4_9099) < w_3805)) {
                            c_5_9084 = (if (i_5_9093 != 0) { (((w_3805 - 1) - x_5_9078) - j_4_9099) } else { (x_5_9078 + j_4_9099) });;
                            g_8_9109 = ((0.45 + (self.f_nz_591(((((c_5_9084 as f64) * 0.09) / sx_3803) + ((i_5_9093 * 40) as f64)), ((((y_6_9074 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_9084 as f64) * 0.3) / sx_3803), ((((y_6_9074 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_9074 * w_3805) + c_5_9084); let t26 = m::max(m_3824.F_.r().get(((y_6_9074 * w_3805) + c_5_9084)), (1.0 - self.f_cl_590_0((((j_4_9099 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_9109, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_9074 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_9084 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_9074 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_9099 = j_4_9099 + 1;
                        }
                    }
                    y_6_9074 = y_6_9074 + 1;
                }
            }
            i_5_9093 = i_5_9093 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_9096 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_9102 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_9096) + (((v3_3801 - 0.5) * q_4_9102) * 0.4)));;
        lo_3_9117 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_9115 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_9117 = { let a_ = f_3796.rest_.get(); hi_3_9115 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_9117, hi_3_9115))) as f64); f_3796.rest_.set(t27); };
        m_3824.Y_.set((i64f(m::round(((f_3796.base_.get() - (30.0 * sy_3804)) + ((v2_3800 - 0.5) * 1.6)))) as f64));;
        f_3796.row_.set(0.0);;
        f_3796.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3736: i64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { (a_3737 as f64) } else { (if ((v_3736 as f64) > b_3738) { b_3738 } else { (v_3736 as f64) }) });
    }

    fn f_step_599(&self, f_3830: &R<S13>, w_3831: f64, t_3832: f64) -> R<S13> {
        let mut dt_3833: f64 = f64::NAN;
        let mut u_3834: f64 = f64::NAN;
        let mut i_3835: f64 = f64::NAN;
        let mut p_3836: f64 = f64::NAN;
        let mut a_3837: f64 = f64::NAN;
        let mut m_3838: R<S31> = <R<S31>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_9118: f64 = f64::NAN;
        let mut p_2_9119: i64 = 0;
        let mut p_3_9120: f64 = f64::NAN;
        let mut p_4_9121: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_9122: i64 = 0;
        let mut a_3_9123: f64 = f64::NAN;
        let mut u_2_9124: f64 = f64::NAN;
        let mut u_3_9125: f64 = f64::NAN;
        let mut u_4_9126: f64 = f64::NAN;
        let mut i_3_9128: i64 = 0;
        let mut k_3_9130: f64 = f64::NAN;
        let mut k_4_9131: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_9118 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_9118 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_9118) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_9118);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_9118);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_9118 < 0.004)) {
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
        if ((w_2_9118 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_9118 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_9122 = 0;;
            'l1: while (a_2_9122 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_9122 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_9119 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_9119 > 0) && ((p_2_9119 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_9119) - m_3838.ty_.r().geti(p_2_9119)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_9122 = a_2_9122 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_9120 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_9120) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_9120) as f64)) + (((m_3838.by_.r().getif(p_3_9120) - m_3838.ty_.r().getif(p_3_9120)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_9123 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_9121 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_9121 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_9128 = 0;;
            'l2: while (i_3_9128 < p_4_9121.len()) {
                'c2: {
                    u_2_9124 = (f_3830.ub_.get() - p_4_9121.at(i_3_9128)[0]);;
                    if (u_2_9124 < 0.0) {
                        break 'c2;
                    }
                    u_3_9125 = ((if (u_2_9124 < 0.07) { (u_2_9124 / 0.07) } else { m::exp(((-(u_2_9124 - 0.07)) * 4.2)) }) * p_4_9121.at(i_3_9128)[1]);;
                    if (u_3_9125 >= a_3_9123) {
                        a_3_9123 = u_3_9125;;
                        {  let t16 = ((if (((i_3_9128 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_9128) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_9128 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_9128 = i_3_9128 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_9126 = ((f_3830.ub_.get() - p_4_9121.at(1)[0]) - 0.03);;
                k_3_9130 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_9126 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_9126 < k_3_9130) { 1.0 } else { m::exp(((-(u_4_9126 - k_3_9130)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_9131 = (self.f_cl_590_0(((w_2_9118 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_9123 < 0.02) { 1e-9 } else { (a_3_9123 * k_4_9131) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_9131)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__1138(&self, k_7421: &R<S8>, s_7422: &R<S5>) {
        let mut f_7423: R<S13> = <R<S13>>::u();
        f_7423 = { let t0 = s_7422.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S30 { id_: Cell::new(Sym(156)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(30.0), top_: Cell::new(0.0), base_: Cell::new(13.0), ground_: Cell::new(21.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([20.0, 70.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(157)) })); s_7422.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&f_7423, self.f_smooth01_150_3(s_7422.wt_.r().d[4].get(), 0, 0.45), k_7421.t_.get());
        {  let t2 = (if (s_7422.dfa_.get().is_nan()) { ((if tr(f_7423.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((s_7422.dfa_.get() + ((if tr(f_7423.on_.get()) { (-k_7421.dt_.get()) } else { k_7421.dt_.get() }) / 1.5)), 0, 1) }); s_7422.dfa_.set(t2); };
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7913: i64 = 0;
        let mut y_2_7914: i64 = 0;
        let mut c_2_7915: Arr<f64> = <Arr<f64>>::u();
        x_2_7913 = x_367;;
        y_2_7914 = y_368;;
        if (((((x_2_7913 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7913 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7914 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7914 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7915 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7914 * 128) + x_2_7913) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7915.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7915.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7915.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7915.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7915.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7915.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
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
        let mut col_2_9337: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9337 = self.f_C_1(&col_4314);;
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
                    self.f_bl3_618_0((((y_4317 * 128) + x_4316) * 3), &col_2_9337, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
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
        let mut col_2_9337: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9337 = self.f_C_1(&col_4314);;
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
                    self.f_bl3_618_0((((y_4317 * 128) + x_4316) * 3), &col_2_9337, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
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

    fn f_heaven_1139(&self, k_7424: &R<S8>, s_7425: &R<S5>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7426: i64 = 0;
        let mut y_7427: i64 = 0;
        let mut i_7428: i64 = 0;
        let mut f_7429: f64 = f64::NAN;
        let mut c_7430: [f64; 3] = <[f64; 3]>::u();
        let mut a_7431: f64 = f64::NAN;
        let mut w_7432: Arr<f64> = <Arr<f64>>::u();
        let mut N_7433: i64 = 0;
        let mut top_7434: i64 = 0;
        let mut j_7435: i64 = 0;
        let mut open_7436: f64 = f64::NAN;
        let mut sa_7437: f64 = f64::NAN;
        let mut sy_7438: f64 = f64::NAN;
        let mut my_7439: f64 = f64::NAN;
        let mut su_7440: f64 = f64::NAN;
        let mut y_2_10281: i64 = 0;
        let mut i_2_10282: i64 = 0;
        let mut x_3_10287: i64 = 0;
        let mut a_3_10289: f64 = f64::NAN;
        w_7432 = s_7425.hw_.get();
        N_7433 = 9;
        top_7434 = 30;
        y_7427 = 0;; i_7428 = 0;;
        'l1: while (y_7427 < top_7434) {
            f_7429 = m::min(2.0, (((i64f(m::floor((((y_7427.min(25) as f64) / 26.0) * (N_7433 as f64)))) as f64) / ((N_7433 - 1) as f64)) * 2.0));;
            j_7435 = (if (f_7429 < 1.0) { 0 } else { 1 });;
            f_7429 = (f_7429 - (j_7435 as f64));;
            c_7430 = Arr::of([0.0, 1.0, 2.0].to_vec()).mapv::<f64, 3>(|b0_: f64, b1_: i64| -> f64 { let mut n_7441: f64 = b0_;         return (self.g_CUR_7156.r().at(j_7435).getf(n_7441) + ((self.g_CUR_7156.r().at((j_7435 + 1)).getf(n_7441) - self.g_CUR_7156.r().at(j_7435).getf(n_7441)) * f_7429));
 });;
            x_7426 = 0;;
            'l2: while (x_7426 < 128) {
                l_g_fb_5.set(i_7428, c_7430[0]);;
                l_g_fb_5.set((i_7428 + 1), c_7430[1]);;
                l_g_fb_5.set((i_7428 + 2), c_7430[2]);;
                x_7426 = x_7426 + 1; i_7428 = (i_7428 + 3);;
            }
            y_7427 = y_7427 + 1;
        }
        open_7436 = self.f_clamp_2_0(((((1.0 - (self.g_P_7154.d[11].get() * 1.3)) - (self.g_P_7154.d[2].get() * 0.8)) - self.g_P_7154.d[10].get()) - (self.g_P_7154.d[12].get() * 0.5)), 0, 1);
        sa_7437 = (open_7436 * self.f_smooth01_150_0(w_7432.get(2), 0.5, 1));
        if (sa_7437 > 0.02) {
            i_2_10282 = 0;;
            'l3: while (i_2_10282 < 46) {
                x_3_10287 = i64f(m::floor((self.f_hsh_615_1((((i_2_10282 as f64) * 3.7) + 12.0)) * 128.0)));;
                y_2_10281 = i64f(m::floor((self.f_hsh_615_1((((i_2_10282 as f64) * 9.1) + 14.0)) * 20.0)));;
                self.f_px_20_0(x_3_10287, y_2_10281, &(if ((i_2_10282 % 5) != 0) { Arr::of(vec![208.0, 216.0, 255.0]) } else { Arr::of(vec![255.0, 232.0, 208.0]) }), ((sa_7437 * (0.4 + (0.5 * self.f_hsh_615_1(((i_2_10282 as f64) * 1.9))))) * (if ((x_3_10287 < 62) && (y_2_10281 < 18)) { 0.6 } else { 1.0 })));
                i_2_10282 = i_2_10282 + 1;
            }
        }
        sy_7438 = (((-14.0 * w_7432.get(0)) + (18.0 * w_7432.get(1))) + (40.0 * w_7432.get(2)));
        my_7439 = (6.0 + (26.0 * (1.0 - self.f_smooth01_150_3(w_7432.get(2), 0, 0.9))));
        su_7440 = self.g_P_7154.d[13].get();
        if (w_7432.get(1) > 0.02) {
            self.f_puff_659_0(31, 20, 40, &self.g_SK_7155.r().at(1).get(4), (((0.62 * w_7432.get(1)) * (0.2 + (0.8 * su_7440))) * (1.0 - (0.6 * self.g_P_7154.d[2].get()))));
            if (su_7440 > 0.05) {
                a_7431 = m::min(1.0, (w_7432.get(1) * 12.0));;
                self.f_puff_659_1(31, sy_7438, 12, &Arr::of(vec![255.0, 240.0, 184.0]), (((0.7 * su_7440) * a_7431) * s_7425.dfa_.get()));
                self.f_disc_27(31, i64f(m::round(sy_7438)), 4, &Arr::of(vec![255.0, 244.0, 200.0]), ((self.f_smooth01_150_2(su_7440, 0.3, 0.8) * a_7431) * s_7425.dfa_.get()));
            }
        }
        if ((w_7432.get(2) > 0.02) && (su_7440 > 0.05)) {
            self.f_puff_659_1(72, my_7439, 14, &self.g_SK_7155.r().at(2).get(4), (((0.45 * su_7440) * w_7432.get(2)) * s_7425.dfa_.get()));
            a_3_10289 = ((self.f_smooth01_150_2(su_7440, 0.25, 0.8) * self.f_smooth01_150_2(w_7432.get(2), 0.1, 0.5)) * s_7425.dfa_.get());;
            self.f_disc_27(72, i64f(m::round(my_7439)), 3, &Arr::of(vec![246.0, 244.0, 230.0]), a_3_10289);
            self.f_px_20_0((72 + 1), (i64f(m::round(my_7439)) - 1), &Arr::of(vec![212.0, 214.0, 220.0]), a_3_10289);
            self.f_px_20_0((72 - 1), (i64f(m::round(my_7439)) + 1), &Arr::of(vec![220.0, 222.0, 228.0]), a_3_10289);
        }
    }

    fn f_px_20_1(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7913: i64 = 0;
        let mut y_2_7914: i64 = 0;
        let mut c_2_7915: Arr<f64> = <Arr<f64>>::u();
        x_2_7913 = i64f(m::floor(x_367));;
        y_2_7914 = i64f(m::floor(y_368));;
        if (((((x_2_7913 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7913 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7914 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7914 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7915 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7914 * 128) + x_2_7913) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7915.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7915.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7915.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7915.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7915.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7915.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_star_1181(&self, k_7813: &R<S8>, s_7814: &R<S5>) {
        let mut u_7815: f64 = f64::NAN;
        let mut a_7816: f64 = f64::NAN;
        let mut i_7817: i64 = 0;
        let mut n_7818: i64 = 0;
        let mut x_7819: f64 = f64::NAN;
        let mut y_7820: f64 = f64::NAN;
        u_7815 = (self.f_m1_619(k_7813.t_.get(), 19) - 7.0);
        n_7818 = i64f(m::floor((k_7813.t_.get() / 19.0)));
        if ((((self.g_HWT_7157.r().get(2) < 0.9) || (u_7815 < 0.0)) || (u_7815 > 1.1)) || ((((self.g_P_7154.d[11].get() + self.g_P_7154.d[2].get()) + self.g_P_7154.d[10].get()) + self.g_P_7154.d[12].get()) > 0.3)) {
            return;
        }
        x_7819 = ((12.0 + (22.0 * self.f_hsh_615_1(((n_7818 as f64) * 3.1)))) + (u_7815 * 26.0));;
        y_7820 = ((3.0 + (3.0 * self.f_hsh_615_0(n_7818))) + (u_7815 * 7.0));;
        i_7817 = 0;;
        'l1: while (i_7817 < 7) {
            a_7816 = ((1.0 - ((i_7817 as f64) / 7.0)) * m::sin(((u_7815 / 1.1) * 3.141592653589793)));;
            if ((y_7820 - ((i_7817 as f64) * 0.27)) < 13.0) {
                self.f_px_20_1((x_7819 - (i_7817 as f64)), (y_7820 - ((i_7817 as f64) * 0.27)), &Arr::of(vec![232.0, 236.0, 255.0]), (a_7816 * 0.9));
            }
            i_7817 = i_7817 + 1;
        }
    }

    fn f_sm__1136_0(&self, N_7396: &Ta<f32>, x_7397: f64, y_7398: f64) -> f64 {
        let mut xi_7399: i64 = 0;
        let mut yi_7400: i64 = 0;
        let mut u_7401: f64 = f64::NAN;
        let mut v_7402: f64 = f64::NAN;
        let mut a_7403: i64 = 0;
        let mut b_7404: i64 = 0;
        let mut z_7405: i64 = 0;
        xi_7399 = i64f(m::floor(x_7397));
        yi_7400 = i64f(m::floor(y_7398));
        u_7401 = (x_7397 - (xi_7399 as f64));
        v_7402 = (y_7398 - (yi_7400 as f64));
        a_7403 = i32i(i32i((i32i(yi_7400) & i32i(63))) << (8 & 31));
        b_7404 = i32i(i32i((i32i((yi_7400 + 1)) & i32i(63))) << (8 & 31));
        z_7405 = (i32i((xi_7399 + 1)) & i32i(255));
        xi_7399 = (i32i(xi_7399) & i32i(255));;
        return ((((N_7396.get((a_7403 + xi_7399)) * (1.0 - u_7401)) + (N_7396.get((a_7403 + z_7405)) * u_7401)) * (1.0 - v_7402)) + (((N_7396.get((b_7404 + xi_7399)) * (1.0 - u_7401)) + (N_7396.get((b_7404 + z_7405)) * u_7401)) * v_7402));
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7904: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7905: Arr<f64> = <Arr<f64>>::u();
        a_2_7904 = self.f_C_1(&a_324);;
        b_2_7905 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7904.get(0) + ((b_2_7905.get(0) - a_2_7904.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7904.get(1) + ((b_2_7905.get(1) - a_2_7904.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7904.get(2) + ((b_2_7905.get(2) - a_2_7904.get(2)) * t_326)))) as f64)]);
    }

    fn f_sm__1136_1(&self, N_7396: &Ta<f32>, x_7397: f64, y_7398: i64) -> f64 {
        let mut xi_7399: i64 = 0;
        let mut yi_7400: i64 = 0;
        let mut u_7401: f64 = f64::NAN;
        let mut v_7402: i64 = 0;
        let mut a_7403: i64 = 0;
        let mut b_7404: i64 = 0;
        let mut z_7405: i64 = 0;
        xi_7399 = i64f(m::floor(x_7397));
        yi_7400 = y_7398;
        u_7401 = (x_7397 - (xi_7399 as f64));
        v_7402 = (y_7398 - yi_7400);
        a_7403 = i32i(i32i((i32i(yi_7400) & i32i(63))) << (8 & 31));
        b_7404 = i32i(i32i((i32i((yi_7400 + 1)) & i32i(63))) << (8 & 31));
        z_7405 = (i32i((xi_7399 + 1)) & i32i(255));
        xi_7399 = (i32i(xi_7399) & i32i(255));;
        return ((((N_7396.get((a_7403 + xi_7399)) * (1.0 - u_7401)) + (N_7396.get((a_7403 + z_7405)) * u_7401)) * ((1 - v_7402) as f64)) + (((N_7396.get((b_7404 + xi_7399)) * (1.0 - u_7401)) + (N_7396.get((b_7404 + z_7405)) * u_7401)) * (v_7402 as f64)));
    }

    fn f_mass_1141(&self, cx_7442: f64, q_7443: [f64; 6], a0_7444: f64) {
        let mut x_7445: i64 = 0;
        let mut y_7446: i64 = 0;
        let mut u_7447: f64 = f64::NAN;
        let mut e_7448: f64 = f64::NAN;
        let mut t_7449: f64 = f64::NAN;
        let mut v_7450: f64 = f64::NAN;
        let mut g_7451: f64 = f64::NAN;
        let mut c0_7452: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7453: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7454: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut bs_7455: f64 = f64::NAN;
        let mut a_7456: f64 = f64::NAN;
        let mut x0_7457: i64 = 0;
        let mut x1_7458: f64 = f64::NAN;
        let mut e_2_10291: f64 = f64::NAN;
        c0_7452 = self.g_CUR_7156.r().get(6);
        c1_7453 = self.g_CUR_7156.r().get(7);
        cs_7454 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&c0_7452, &c1_7453, 0.15), self.f_mix_4(&c0_7452, &c1_7453, 0.45), self.f_mix_4(&c0_7452, &c1_7453, 0.75), c1_7453.clone()]);
        x0_7457 = 0.max(i64f(m::floor((cx_7442 - q_7443[2]))));
        x1_7458 = m::min(((128 - 1) as f64), (cx_7442 + q_7443[2]));
        if (a0_7444 < 0.01) {
            return;
        }
        x_7445 = x0_7457;;
        'l1: while ((x_7445 as f64) <= x1_7458) {
            u_7447 = (((x_7445 as f64) - cx_7442) / q_7443[2]);;
            e_7448 = (if (u_7447 < q_7443[5]) { ((u_7447 + 1.0) / (q_7443[5] + 1.0)) } else { ((1.0 - u_7447) / (1.0 - q_7443[5])) });;
            e_2_10291 = m::pow(self.f_clamp_2_0(e_7448, 0, 1), 0.75);;
            t_7449 = (((q_7443[3] * e_2_10291) * (0.35 + (1.25 * self.f_sm__1136_0(&self.g_G_7136.r().nb_.get(), ((((x_7445 as f64) - cx_7442) * 3.1) + q_7443[4]), q_7443[4])))) * a0_7444);;
            bs_7455 = (q_7443[1] + (((self.f_sm__1136_1(&self.g_G_7136.r().nb_.get(), ((((x_7445 as f64) - cx_7442) * 5.0) + (q_7443[4] * 3.0)), 7) - 0.5) * 3.0) * e_2_10291));;
            y_7446 = 0.max(i64f(m::floor((bs_7455 - t_7449))));;
            'l2: while ((y_7446 as f64) <= bs_7455) {
                v_7450 = ((bs_7455 - (y_7446 as f64)) / m::max(2.0, q_7443[3]));;
                g_7451 = (self.f_sm__1136_0(&self.g_G_7136.r().nb_.get(), (((((x_7445 as f64) - cx_7442) * 3.6) + ((y_7446 * 2) as f64)) + (q_7443[4] * 2.0)), ((((y_7446 as f64) * 3.6) - (((x_7445 as f64) - cx_7442) * 1.5)) + q_7443[4])) - 0.5);;
                a_7456 = self.f_clamp_2_0((m::min((((y_7446 as f64) - bs_7455) + t_7449), (bs_7455 - (y_7446 as f64))) + 0.8), 0, 1);;
                self.f_bl3_618_0((((y_7446 * 128) + x_7445) * 3), &cs_7454.clone().get(self.f_clamp_2_1(i64f(m::floor((((((v_7450 * 1.1) + 0.3) + (g_7451 * 1.6)) - (u_7447 * 0.12)) * 4.0))), 0, 3)), (0.95 * a_7456));
                y_7446 = y_7446 + 1;
            }
            x_7445 = x_7445 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_mx3_1135(&self, j_7391: i64, p_7392: &Arr<f64>, q_7393: &Arr<f64>, u_7394: f64, a_7395: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_7391; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((p_7392.get(0) + ((q_7393.get(0) - p_7392.get(0)) * u_7394)) - (l_g_fb_5.geti(j_7391) as f64)) * a_7395)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_7391 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((p_7392.get(1) + ((q_7393.get(1) - p_7392.get(1)) * u_7394)) - (l_g_fb_5.geti((j_7391 + 1)) as f64)) * a_7395)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_7391 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((p_7392.get(2) + ((q_7393.get(2) - p_7392.get(2)) * u_7394)) - (l_g_fb_5.geti((j_7391 + 2)) as f64)) * a_7395)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_clouds_1142(&self, k_7459: &R<S8>, s_7460: &R<S5>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7461: i64 = 0;
        let mut y_7462: i64 = 0;
        let mut i_7463: i64 = 0;
        let mut v_7464: f64 = f64::NAN;
        let mut a_7465: f64 = f64::NAN;
        let mut f_7466: f64 = f64::NAN;
        let mut cov_7467: f64 = f64::NAN;
        let mut d_7468: f64 = f64::NAN;
        let mut c0_7469: Arr<f64> = <Arr<f64>>::u();
        let mut c1_7470: Arr<f64> = <Arr<f64>>::u();
        let mut q_7471: f64 = f64::NAN;
        let mut pw_7472: f64 = f64::NAN;
        let mut ww_7473: f64 = f64::NAN;
        let mut w_7474: R<S11> = <R<S11>>::u();
        let mut o1_7475: f64 = f64::NAN;
        let mut y_3_10302: i64 = 0;
        let mut x_3_10305: i64 = 0;
        let mut v_3_10307: f64 = f64::NAN;
        let mut a_3_10309: f64 = f64::NAN;
        let mut a_4_10310: f64 = f64::NAN;
        let mut f_2_10311: f64 = f64::NAN;
        let mut f_4_10313: f64 = f64::NAN;
        d_7468 = s_7460.dd_.get();
        c0_7469 = self.g_CUR_7156.r().get(6);
        c1_7470 = self.g_CUR_7156.r().get(7);
        pw_7472 = s_7460.wt_.r().d[5].get();
        ww_7473 = s_7460.wt_.r().d[6].get();
        w_7474 = s_7460.wt_.get();
        if (self.g_P_7154.d[11].get() > 0.02) {
            q_7471 = (((((6.0 * w_7474.d[7].get()) + (21.0 * w_7474.d[8].get())) + (33.0 * w_7474.d[9].get())) + (44.0 * w_7474.d[0].get())) + (14.0 * w_7474.d[10].get()));;
            o1_7475 = (d_7468 * 0.5);;
            y_7462 = 0;; i_7463 = 0;;
            'l1: while (y_7462 < 26) {
                x_7461 = 0;;
                'l2: while (x_7461 < 128) {
                    v_7464 = self.f_sm__1136_0(&self.g_G_7136.r().st_.get(), ((x_7461 as f64) + o1_7475), (((y_7462 + 8) as f64) + q_7471));;
                    a_7465 = (self.f_clamp_2_0((((v_7464 - 0.8) + (self.g_P_7154.d[11].get() * 0.56)) * 4.0), 0, 1) * (1.0 - ((y_7462 as f64) / 34.0)));;
                    if (a_7465 > 0.0) {
                        f_7466 = self.f_clamp_2_0((((self.f_sm__1136_0(&self.g_G_7136.r().st_.get(), (((x_7461 as f64) + o1_7475) + 30.0), (((y_7462 + 10) as f64) + q_7471)) - 0.34) * 3.0) + ((y_7462 as f64) * 0.02)), 0, 1);;
                        f_2_10311 = ((i64f(m::floor((f_7466 * 5.0))) as f64) / 5.0);;
                        cov_7467 = (a_7465 * 0.85);;
                        { let t0 = i_7463; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((c0_7469.get(0) + ((c1_7470.get(0) - c0_7469.get(0)) * f_2_10311)) - (l_g_fb_5.geti(i_7463) as f64)) * cov_7467)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (i_7463 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((c0_7469.get(1) + ((c1_7470.get(1) - c0_7469.get(1)) * f_2_10311)) - (l_g_fb_5.geti((i_7463 + 1)) as f64)) * cov_7467)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (i_7463 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((c0_7469.get(2) + ((c1_7470.get(2) - c0_7469.get(2)) * f_2_10311)) - (l_g_fb_5.geti((i_7463 + 2)) as f64)) * cov_7467)); l_g_fb_5.set(t6, t8);  };
                    }
                    x_7461 = x_7461 + 1; i_7463 = (i_7463 + 3);;
                }
                y_7462 = y_7462 + 1;
            }
        }
        if (pw_7472 > 0.01) {
            (Arr::<[f64; 6]>::of(vec![[30.0, 15.0, 34.0, 13.0, 40.0, 0.35], [112.0, 11.0, 19.0, 8.0, 130.0, (-0.4)]])).for_each(|b0_: [f64; 6], b1_: i64| { let mut q_7476: [f64; 6] = b0_;         self.f_mass_1141((self.f_m1_619(((q_7476[0] + 40.0) - (d_7468 * 0.8)), 210) - 40.0), q_7476, self.f_smooth01_150_1(pw_7472, 0, 1));
 });
        }
        if (ww_7473 > 0.01) {
            (Arr::<[f64; 6]>::of(vec![[96.0, 6.0, 40.0, 4.5, 77.0, (-0.75)], [22.0, 12.0, 27.0, 3.6, 201.0, (-0.7)], [170.0, 9.0, 22.0, 3.4, 13.0, (-0.6)]])).for_each(|b0_: [f64; 6], b1_: i64| { let mut q_7477: [f64; 6] = b0_; let mut n_7478: i64 = b1_;         self.f_mass_1141((self.f_m1_619(((q_7477[0] + 45.0) - (d_7468 * (0.8 + ((n_7478 as f64) * 0.12)))), 240) - 45.0), q_7477, self.f_smooth01_150_1(ww_7473, 0, 1));
 });
        }
        if (self.g_P_7154.d[2].get() > 0.02) {
            x_3_10305 = 0;;
            'l3: while (x_3_10305 < 128) {
                f_4_10313 = (((((11.0 + (3.0 * self.f_smooth01_150_4(x_3_10305, 0, 20))) - (3.0 * self.f_smooth01_150_4(x_3_10305, 20, 40))) + (14.0 * self.f_smooth01_150_4(x_3_10305, 46, 74))) + ((self.f_sm__1136_1(&self.g_G_7136.r().nb_.get(), (((x_3_10305 * 2) as f64) + (d_7468 * 0.7)), 20) - 0.5) * 11.0)) - ((1.0 - self.g_P_7154.d[2].get()) * 28.0));;
                y_3_10302 = 0;;
                'l4: while ((y_3_10302 as f64) < m::min(27.0, f_4_10313)) {
                    v_3_10307 = self.f_clamp_2_0(((f_4_10313 - (y_3_10302 as f64)) / 2.5), 0, 1);;
                    a_3_10309 = self.f_clamp_2_0(((0.6 - ((f_4_10313 - (y_3_10302 as f64)) * 0.015)) + ((self.f_sm__1136_0(&self.g_G_7136.r().nb_.get(), ((((x_3_10305 as f64) * 1.5) + ((y_3_10302 as f64) * 1.6)) + (d_7468 * 0.8)), ((((y_3_10302 as f64) * 3.2) + 5.0) - ((x_3_10305 as f64) * 0.75))) - 0.5) * 2.9)), 0, 1);;
                    a_4_10310 = ((i64f(m::floor((a_3_10309 * 5.0))) as f64) / 5.0);;
                    self.f_mx3_1135((((y_3_10302 * 128) + x_3_10305) * 3), &c0_7469, &c1_7470, a_4_10310, (v_3_10307 * 0.96));
                    y_3_10302 = y_3_10302 + 1;
                }
                x_3_10305 = x_3_10305 + 1;
            }
        }
    }

    fn f_flash_1145(&self, k_7479: &R<S8>, w_7480: f64) -> R<S9> {
        let mut T_7481: f64 = f64::NAN;
        let mut n_7482: i64 = 0;
        let mut u_7483: f64 = f64::NAN;
        let mut a_7484: f64 = f64::NAN;
        let mut q_7485: [f64; 2] = <[f64; 2]>::u();
        T_7481 = 6.4;
        n_7482 = i64f(m::floor((k_7479.t_.get() / T_7481)));
        u_7483 = ((k_7479.t_.get() - ((n_7482 as f64) * T_7481)) - 1.3);
        a_7484 = (if (u_7483 < 0.0) { 0.0 } else { (if (u_7483 < 0.22) { (u_7483 / 0.22) } else { m::exp(((-(u_7483 - 0.22)) * 1.5)) }) });
        q_7485 = self.g_FP_7173.get((n_7482 % 5));
        return R::new(S9 { a_: Cell::new((if (a_7484 < 0.02) { 0.0 } else { (a_7484 * w_7480) })), n_: Cell::new((n_7482 as f64)), x_: Cell::new(q_7485[0]), y_: Cell::new(q_7485[1]) });
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S13>, hw_3877: &Arr<f64>, sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_9148: f64 = f64::NAN;
        let mut u_4_9150: f64 = f64::NAN;
        let mut n_2_9152: i64 = 0;
        let mut n_3_9153: i64 = 0;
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
                n_2_9152 = 0;;
                'l3: while (n_2_9152 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_9152), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_9152) * hw_3877.get(0)) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_9152) * hw_3877.get(1))) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_9152) * hw_3877.get(2))));;
                    n_2_9152 = n_2_9152 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_9148 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_9148)) + (self.f_lum_601(&b_3886) * u_2_9148)));;
                    n_3_9153 = 0;;
                    'l4: while (n_3_9153 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_9153) * (1.0 - u_2_9148)) + (b_3886.get(n_3_9153) * u_2_9148)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_9153); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_9153))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_9153 = n_3_9153 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_9150 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_9150)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_9150)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877.get(2))) - c_3880.get(23)) * u_4_9150)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S13>, hw_3843: &Arr<f64>) {
        let mut m_3844: R<S31> = <R<S31>>::u();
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
        let mut q_2_9135: f64 = f64::NAN;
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
                    q_2_9135 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_9135) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_9135 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_9135 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_9135 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_9135) * a_3862) + (H_3849.getf((q_2_9135 + 1.0)) * b_3863)) + (H_3849.getf((q_2_9135 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_9135 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_9135) * a_3862) + (U_3850.getf((q_2_9135 + 1.0)) * b_3863)) + (U_3850.getf((q_2_9135 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_9135 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
                }
                x_3852 = x_3852 + 1;
            }
            y_3853 = (y_3853 + ((if tr(f_3842.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3842.row_.set(((r_3851 + 1.0) % 3.0));;
        f_3842.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3889: &R<S13>, x_3890: i64) -> f64 {
        return f_3889.ground_.get();
    }

    fn f_rain_604(&self, f_3891: &R<S13>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Arr<f64>) {
        let mut m_3897: R<S31> = <R<S31>>::u();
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

    fn f_put_606(&self, x_3945: i64, y_3946: f64, a_3947: f64, f_3914: &R<S13>) {
        if (f_3914.pn_.get() < 200.0) {
            f_3914.pp_.r().setif((f_3914.pn_.get() * 2.0), x_3945);;
            f_3914.pp_.r().setf(((f_3914.pn_.get() * 2.0) + 1.0), y_3946);;
            { let t0 = f_3914.pa_.get(); let t2 = {  let t1 = f_3914.pn_.get(); let n_ = t1 + 1.0; f_3914.pn_.set(n_); t1 }; let t3 = a_3947; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3914: &R<S13>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Arr<f64>) {
        let mut m_3919: R<S31> = <R<S31>>::u();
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
        let mut lean_2_9171: f64 = f64::NAN;
        let mut run_2_9172: i64 = 0;
        let mut x_3_9174: i64 = 0;
        let mut k_3_9176: i64 = 0;
        let mut k_4_9177: f64 = f64::NAN;
        let mut k_5_9178: i64 = 0;
        let mut k_6_9179: i64 = 0;
        let mut k_7_9180: i64 = 0;
        let mut y0_3_9182: f64 = f64::NAN;
        let mut g_3_9184: f64 = f64::NAN;
        let mut n_3_9186: f64 = f64::NAN;
        let mut y_3_9189: f64 = f64::NAN;
        let mut y_4_9190: i64 = 0;
        let mut v_3_9192: f64 = f64::NAN;
        let mut v_4_9193: f64 = f64::NAN;
        let mut xx_2_9194: f64 = f64::NAN;
        let mut d_2_9195: i64 = 0;
        let mut i_3_9197: i64 = 0;
        let mut bn_3_9199: i64 = 0;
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
        x_3_9174 = best_3939;;
        k_3_9176 = (x_3_9174 - X_3915);;
        y0_3_9182 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_9176) as f64));;
        g_3_9184 = self.f_gnd_603_0(&f_3914, x_3_9174);;
        f_3914.bx_.set((x_3_9174 as f64));;
        f_3914.by_.set(y0_3_9182);;
        n_3_9186 = (g_3_9184 - y0_3_9182);;
        lean_2_9171 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_9192 = 0.0;;
        run_2_9172 = 0;;
        xx_3941 = (x_3_9174 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_9189 = (y0_3_9182 - 3.0);;
        'l3: while (y_3_9189 < g_3_9184) {
            if ({ let o_ = run_2_9172; run_2_9172 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_9174 as f64))) > (3.0 + (n_3_9186 * 0.2))) { (if (xx_3941 > (x_3_9174 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_9177 = self.f_R_607(sd_3920, &r_3931);;
                v_3_9192 = (((d_3928 as f64) * (if (k_4_9177 < 0.3) { 0.2 } else { (if (k_4_9177 < 0.65) { 0.5 } else { (if (k_4_9177 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_9171);;
                run_2_9172 = (if ((v_3_9192 * v_3_9192) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_9192), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_9178 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_9189, (if (y_3_9189 < y0_3_9182) { (0.35 + (0.2 * ((y_3_9189 - y0_3_9182) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_9178 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_9178 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_9178) {
                    self.f_put_606(bn_3932, y_3_9189, (if (y_3_9189 < y0_3_9182) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_9178 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_9189, v_3_9192]);
            y_3_9189 = y_3_9189 + 1.0;
        }
        bn_3_9199 = (if (n_3_9186 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_9197 = 0;;
        'l5: while (i_3_9197 < bn_3_9199) {
            'c5: {
                k_6_9179 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_9197 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_9199 as f64))) * n_3_9186))));;
                if (k_6_9179 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_9179)[0];;
                by_3934 = S_3937.at(k_6_9179)[1];;
                d_2_9195 = (if ((i_3_9197 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_9195 = (-d_2_9195);;
                }
                len_3935 = m::min(((g_3_9184 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_9186)))) as f64));;
                v_4_9193 = ((d_2_9195 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_9194 = (bx_3933 + (d_2_9195 as f64));;
                y_4_9190 = 1;;
                'l6: while ((y_4_9190 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_9194)), (by_3934 + (y_4_9190 as f64)), (0.72 - ((0.5 * (y_4_9190 as f64)) / len_3935)), &f_3914);
                    k_7_9180 = i64f(m::round(xx_2_9194));;
                    xx_2_9194 = (xx_2_9194 + (v_4_9193 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_9194)) - k_7_9180)).abs() > 1) && ((y_4_9190 as f64) < len_3935)) {
                        self.f_put_606((k_7_9180 + d_2_9195), (by_3934 + (y_4_9190 as f64)), (0.66 - ((0.5 * (y_4_9190 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_9190 = y_4_9190 + 1;
                }
            }
            i_3_9197 = i_3_9197 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S13>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7888: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7888 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7888; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7888) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7888 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7888 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7888 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7888 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S13>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: &Arr<f64>, mask_3954: &Arr<f64>) {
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
        let mut q_2_9207: f64 = f64::NAN;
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
                    q_2_9207 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_9207)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_9207)), (hb_3965 + ((246.0 - hb_3965) * q_2_9207)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S13>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: &Arr<f64>, sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
        let mut m_3982: R<S31> = <R<S31>>::u();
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
        let mut E_4005: R<S32> = <R<S32>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_9209: f64 = f64::NAN;
        let mut R_2_9210: f64 = f64::NAN;
        let mut x_3_9213: f64 = f64::NAN;
        let mut x_4_9214: f64 = f64::NAN;
        let mut v_3_9216: f64 = f64::NAN;
        let mut v_4_9217: f64 = f64::NAN;
        let mut v_5_9218: f64 = f64::NAN;
        let mut v_6_9219: f64 = f64::NAN;
        let mut v_7_9220: f64 = f64::NAN;
        let mut v_8_9221: f64 = f64::NAN;
        let mut y_3_9223: f64 = f64::NAN;
        let mut y_4_9224: f64 = f64::NAN;
        let mut E_2_9226: R<S32> = <R<S32>>::u();
        let mut q_2_9227: f64 = f64::NAN;
        let mut p_3_9229: f64 = f64::NAN;
        let mut j_3_9232: f64 = f64::NAN;
        let mut i_3_9236: f64 = f64::NAN;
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
            R_2_9210 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_9216 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_9210);;
                if (v_3_9216 > 0.0) {
                    v_3_9216 = (v_3_9216 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_9216) * v_3_9216)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_9223 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_9223 < h_3985) && ((y_3_9223 + Y_3987) < f_3974.y1_.get())) && ((y_3_9223 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_9223 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_9213 = xa_4000;;
            'l4: while (x_3_9213 < xb_4001) {
                'c4: {
                    e_2_9209 = 0.0;;
                    if ((x_3_9213 < 0.0) || (x_3_9213 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_9213 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_9213 < 0.0) { (((y_3_9223 * L_4006) - 1.0) - x_3_9213) } else { (((y_3_9223 * M_4007) + x_3_9213) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_9209 = E_4005.m_.r().getf((if (x_3_9213 < 0.0) { (-1.0 - x_3_9213) } else { (x_3_9213 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_9223 * w_3984) + x_3_9213);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_9213 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_9213));;
                            } else {
                                if (x_3_9213 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_9213 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_9223 + Y_3987) * bw_3976) + x_3_9213) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_9217 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_9209 != 0.0) {
                        v_4_9217 = (v_4_9217 + ((E_4005.v_.r().getf(q_3997) - v_4_9217) * e_2_9209));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_9213 + 50.0)) * m_3982.gy_.r().getf(y_3_9223));;
                        v_4_9217 = (v_4_9217 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_9217))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_9218 = ((((i64f(m::floor(((v_4_9217 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_9218 > 7.99) && (F_4002 == 0.0)) {
                            v_5_9218 = 7.99;;
                        }
                        k_3996 = (v_5_9218 - ((i32f(v_5_9218) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_9218) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_9217) | i32i(0));;
                        v_4_9217 = (v_4_9217 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_9217 } else { (if (v_4_9217 > 0.68) { ((v_4_9217 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_9219 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_9219 = (v_6_9219 + ((hz_4010.get(0) - v_6_9219) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_9219 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_9220 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_9220 = (v_7_9220 + ((hz_4010.get(1) - v_7_9220) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_9220 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_9221 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_9221 = (v_8_9221 + ((hz_4010.get(2) - v_8_9221) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_9221 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_9213 = x_3_9213 + 1.0;
            }
            y_3_9223 = y_3_9223 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_9224 = f_3974.y0_.get();;
            'l5: while (y_4_9224 < Y_3987) {
                x_4_9214 = f_3974.x0_.get();;
                'l6: while (x_4_9214 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_9229 = (x_4_9214 - (X_3986 as f64));;
                        if ((p_3_9229 < (-L_4006)) || (p_3_9229 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_9229 < 0.0) || (p_3_9229 >= w_3984)) {
                            E_2_9226 = m_3982.en_.r().get((if (p_3_9229 < 0.0) { 0 } else { 1 }));;
                            q_2_9227 = (if (p_3_9229 < 0.0) { (-1.0 - p_3_9229) } else { (p_3_9229 - w_3984) });;
                            if ((E_2_9226.k_.r().getf(q_2_9227) * m_3982.a_.r().get(E_2_9226.p_.r().getif(q_2_9227))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_9229) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_9232 = (((y_4_9224 * bw_3976) + x_4_9214) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_9232 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_9236 = (((Y_3987 * bw_3976) + x_4_9214) * 3.0);;
                        buf_3975.setif(j_3_9232, buf_3975.getif(i_3_9236));;
                        buf_3975.setif((j_3_9232 + 1.0), buf_3975.getif((i_3_9236 + 1.0)));;
                        buf_3975.setif((j_3_9232 + 2.0), buf_3975.getif((i_3_9236 + 2.0)));;
                    }
                    x_4_9214 = x_4_9214 + 1.0;
                }
                y_4_9224 = y_4_9224 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, &hw_3978, &mask_3981);
        }
    }

    fn f_bolt_1147(&self, F_7490: &R<S9>, x_7491: i64, y_7492: i64, n_7493: i64) {
        let mut x_7491 = x_7491;
        let mut y_7492 = y_7492;
        let mut i_7494: i64 = 0;
        let mut r_7495: f64 = f64::NAN;
        let mut a_7496: f64 = f64::NAN;
        let mut d_7497: i64 = 0;
        if (F_7490.a_.get() < 0.02) {
            return;
        }
        r_7495 = (F_7490.n_.get() * 7.0);
        a_7496 = m::min(1.0, (F_7490.a_.get() * 1.3));
        d_7497 = (if ((i32f(F_7490.n_.get()) & i32i(1)) != 0) { 1 } else { (-1) });
        i_7494 = 0;;
        'l1: while (i_7494 < n_7493) {
            self.f_px_20_0(x_7491, y_7492, &Arr::of(vec![255.0, 255.0, 255.0]), a_7496);
            self.f_px_20_0((x_7491 + 1), y_7492, &Arr::of(vec![244.0, 232.0, 255.0]), (a_7496 * 0.5));
            if ((i_7494 > 3) && (i_7494 < (n_7493 - 2))) {
                self.f_px_20_0((x_7491 + (d_7497 * (i_7494 - 3))), (y_7492 - (i32i((i_7494 - 3)) >> (1 & 31))), &Arr::of(vec![248.0, 240.0, 255.0]), (a_7496 * 0.7));
            }
            y_7492 = y_7492 + 1;
            if (self.f_hsh_615_1((r_7495 + (i_7494 as f64))) > 0.4) {
                x_7491 = (x_7491 + (if (self.f_hsh_615_1((r_7495 + ((i_7494 * 3) as f64))) > 0.45) { (-d_7497) } else { d_7497 }));;
            }
            i_7494 = i_7494 + 1;
        }
    }

    fn f_pals_1153(&self) {
        let mut m_7521: i64 = 0;
        let mut j_7522: i64 = 0;
        let mut c_7523: [f64; 3] = <[f64; 3]>::u();
        let mut a_7524: R<S33> = <R<S33>>::u();
        let mut l_7525: f64 = f64::NAN;
        let mut n_7526: i64 = 0;
        let mut h_7527: i64 = 0;
        let mut t_7528: i64 = 0;
        let mut q_7529: f64 = f64::NAN;
        let mut v_7530: f64 = f64::NAN;
        let mut z_7531: i64 = 0;
        let mut z_3_10329: i64 = 0;
        m_7521 = 1;;
        'l1: while (m_7521 < 17) {
            j_7522 = 0;;
            'l2: while (j_7522 < 5) {
                a_7524 = self.g_MT_7128.get(m_7521);;
                c_7523 = a_7524.d_.r().get(j_7522);;
                if a_7524.l_.get().some() {
                    z_7531 = 0;;
                    'l3: while (z_7531 < 3) {
                        { let t0 = z_7531; let t1 = vg(&c_7523, t0); let t2 = (t1 + ((vg(&a_7524.l_.r().at(j_7522), z_7531) - vg(&c_7523, z_7531)) * self.g_P_7154.d[9].get())); c_7523[t0 as usize] = t2;  };
                        z_7531 = z_7531 + 1;
                    }
                }
                if a_7524.y_.get().some() {
                    z_3_10329 = 0;;
                    'l4: while (z_3_10329 < 3) {
                        { let t3 = z_3_10329; let t4 = vg(&c_7523, t3); let t5 = (t4 + ((vg(&a_7524.y_.r().at(j_7522), z_3_10329) - vg(&c_7523, z_3_10329)) * self.g_P_7154.d[15].get())); c_7523[t3 as usize] = t5;  };
                        z_3_10329 = z_3_10329 + 1;
                    }
                }
                l_7525 = (((c_7523[0] * 0.3) + (c_7523[1] * 0.55)) + (c_7523[2] * 0.15));;
                n_7526 = (((m_7521 * 5) + j_7522) * 3);;
                h_7527 = 0;;
                'l5: while (h_7527 < 3) {
                    if (self.g_SK_7155.r().get(h_7527)).some() {
                        q_7529 = (if (h_7527 != 0) { 0.78 } else { 0.97 });;
                        t_7528 = 0;;
                        'l6: while (t_7528 < 3) {
                            v_7530 = ((vg(&c_7523, t_7528) * q_7529) + (l_7525 * (1.0 - q_7529)));;
                            self.g_PA_7180.at(h_7527).set((n_7526 + t_7528), ((v_7530 * self.g_SK_7155.r().at(h_7527).at(3).get(t_7528)) / 255.0));;
                            self.g_PB_7181.at(h_7527).set((n_7526 + t_7528), ((v_7530 * self.g_SK_7155.r().at(h_7527).at(4).get(t_7528)) / 255.0));;
                            t_7528 = t_7528 + 1;
                        }
                    }
                    h_7527 = h_7527 + 1;
                }
                j_7522 = j_7522 + 1;
            }
            m_7521 = m_7521 + 1;
        }
    }

    fn f_blend4_1154(&self, M_7532: &R<S34>, j_7533: i64) -> [f64; 3] {
        let mut c_7534: [f64; 3] = <[f64; 3]>::u();
        let mut z_7535: i64 = 0;
        c_7534 = M_7532.d_.r().get(j_7533);
        z_7535 = 0;;
        'l1: while (z_7535 < 3) {
            { let t0 = z_7535; let t1 = vg(&c_7534, t0); let t2 = (t1 + ((vg(&M_7532.l_.r().at(j_7533), z_7535) - vg(&c_7534, z_7535)) * self.g_P_7154.d[9].get())); c_7534[t0 as usize] = t2;  };
            { let t3 = z_7535; let t4 = vg(&c_7534, t3); let t5 = (t4 + ((vg(&M_7532.y_.r().at(j_7533), z_7535) - vg(&c_7534, z_7535)) * self.g_P_7154.d[15].get())); c_7534[t3 as usize] = t5;  };
            { let t6 = z_7535; let t7 = vg(&c_7534, t6); let t8 = (t7 + (((vg(&M_7532.b_.r().at(j_7533), z_7535) - vg(&c_7534, z_7535)) * self.g_P_7154.d[8].get()) * 0.25)); c_7534[t6 as usize] = t8;  };
            z_7535 = z_7535 + 1;
        }
        return c_7534;
    }

    fn f_step__1155(&self, L_7536: &Arr<[f64; 3]>, v_7537: f64) -> [f64; 3] {
        let mut i_7538: i64 = 0;
        let mut f_7539: f64 = f64::NAN;
        let mut a_7540: [f64; 3] = <[f64; 3]>::u();
        let mut b_7541: [f64; 3] = <[f64; 3]>::u();
        let mut v_2_10336: f64 = f64::NAN;
        v_2_10336 = self.f_clamp_2_0(v_7537, 0, (L_7536.len() - 1));;
        i_7538 = i64f(m::floor(v_2_10336));
        f_7539 = self.f_smooth01_150_2((v_2_10336 - (i_7538 as f64)), 0.25, 0.75);
        a_7540 = L_7536.get(i_7538);
        b_7541 = L_7536.get((L_7536.len() - 1).min((i_7538 + 1)));
        return (if (f_7539 < 0.01) { a_7540 } else { [(a_7540[0] + ((b_7541[0] - a_7540[0]) * f_7539)), (a_7540[1] + ((b_7541[1] - a_7540[1]) * f_7539)), (a_7540[2] + ((b_7541[2] - a_7540[2]) * f_7539))] });
    }

    fn f_lit_1134_0(&self, c_7380: [f64; 3], L_7381: &Arr<f64>, bo_7382: f64) -> [f64; 3] {
        let mut r_7383: [f64; 3] = <[f64; 3]>::u();
        let mut i_7384: i64 = 0;
        let mut j_7385: i64 = 0;
        let mut m_7386: f64 = f64::NAN;
        let mut w_7387: f64 = f64::NAN;
        let mut l_7388: f64 = f64::NAN;
        let mut u_7389: f64 = f64::NAN;
        let mut q_7390: f64 = f64::NAN;
        let mut j_3_10277: i64 = 0;
        r_7383 = [1e-7, 1e-7, 1e-7];
        m_7386 = (((c_7380[0] * 0.3) + (c_7380[1] * 0.55)) + (c_7380[2] * 0.15));
        i_7384 = 0;;
        'l1: while (i_7384 < 3) {
            'c1: {
                w_7387 = self.g_HWT_7157.r().get(i_7384);;
                if (w_7387 < 0.001) {
                    break 'c1;
                }
                l_7388 = L_7381.get(i_7384);;
                q_7390 = (if (i_7384 != 0) { 0.76 } else { 0.97 });;
                j_7385 = 0;;
                'l2: while (j_7385 < 3) {
                    u_7389 = ((vg(&c_7380, j_7385) * q_7390) + (m_7386 * (1.0 - q_7390)));;
                    { let t0 = j_7385; let t1 = vg(&r_7383, t0); let t2 = (t1 + (((w_7387 * u_7389) * (((self.g_SK_7155.r().at(i_7384).at(3).get(j_7385) * (1.0 - l_7388)) * (if (i_7384 != 0) { { let t3 = bo_7382; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7155.r().at(i_7384).at(4).get(j_7385) * l_7388))) / 255.0)); r_7383[t0 as usize] = t2;  };
                    j_7385 = j_7385 + 1;
                }
            }
            i_7384 = i_7384 + 1;
        }
        j_3_10277 = 0;;
        'l3: while (j_3_10277 < 3) {
            r_7383[j_3_10277 as usize] = m::min(255.0, vg(&r_7383, j_3_10277));;
            j_3_10277 = j_3_10277 + 1;
        }
        return r_7383;
    }

    fn f_lit_1134_1(&self, c_7380: [f64; 3], L_7381: [f64; 3], bo_7382: f64) -> [f64; 3] {
        let mut r_7383: [f64; 3] = <[f64; 3]>::u();
        let mut i_7384: i64 = 0;
        let mut j_7385: i64 = 0;
        let mut m_7386: f64 = f64::NAN;
        let mut w_7387: f64 = f64::NAN;
        let mut l_7388: f64 = f64::NAN;
        let mut u_7389: f64 = f64::NAN;
        let mut q_7390: f64 = f64::NAN;
        let mut j_3_10277: i64 = 0;
        r_7383 = [1e-7, 1e-7, 1e-7];
        m_7386 = (((c_7380[0] * 0.3) + (c_7380[1] * 0.55)) + (c_7380[2] * 0.15));
        i_7384 = 0;;
        'l1: while (i_7384 < 3) {
            'c1: {
                w_7387 = self.g_HWT_7157.r().get(i_7384);;
                if (w_7387 < 0.001) {
                    break 'c1;
                }
                l_7388 = vg(&L_7381, i_7384);;
                q_7390 = (if (i_7384 != 0) { 0.76 } else { 0.97 });;
                j_7385 = 0;;
                'l2: while (j_7385 < 3) {
                    u_7389 = ((vg(&c_7380, j_7385) * q_7390) + (m_7386 * (1.0 - q_7390)));;
                    { let t0 = j_7385; let t1 = vg(&r_7383, t0); let t2 = (t1 + (((w_7387 * u_7389) * (((self.g_SK_7155.r().at(i_7384).at(3).get(j_7385) * (1.0 - l_7388)) * (if (i_7384 != 0) { { let t3 = bo_7382; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7155.r().at(i_7384).at(4).get(j_7385) * l_7388))) / 255.0)); r_7383[t0 as usize] = t2;  };
                    j_7385 = j_7385 + 1;
                }
            }
            i_7384 = i_7384 + 1;
        }
        j_3_10277 = 0;;
        'l3: while (j_3_10277 < 3) {
            r_7383[j_3_10277 as usize] = m::min(255.0, vg(&r_7383, j_3_10277));;
            j_3_10277 = j_3_10277 + 1;
        }
        return r_7383;
    }

    fn f_fieldTable_1156(&self, s_7542: &R<S5>) {
        let l_g_FC_7185 = self.g_FC_7185.sl();
        let l_g_TW_7189 = self.g_TW_7189.sl();
        let l_g_TS_7190 = self.g_TS_7190.sl();
        let l_g_FS_7187 = self.g_FS_7187.sl();
        let l_g_TL_7191 = self.g_TL_7191.sl();
        let l_g_FU_7188 = self.g_FU_7188.sl();
        let l_g_TH_7192 = self.g_TH_7192.sl();
        let l_g_FW_7186 = self.g_FW_7186.sl();
        let mut q_7543: i64 = 0;
        let mut w_7544: i64 = 0;
        let mut u_7545: f64 = f64::NAN;
        let mut v_7546: f64 = f64::NAN;
        let mut c_7547: [f64; 3] = <[f64; 3]>::u();
        let mut row_7548: bool = false;
        let mut L_7549: Arr<f64> = <Arr<f64>>::u();
        let mut i_7550: i64 = 0;
        let mut lv_7551: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut lf_7552: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut wid_7553: f64 = f64::NAN;
        let mut sn_7554: f64 = f64::NAN;
        let mut z_7555: i64 = 0;
        let mut day_7556: f64 = f64::NAN;
        let mut dusk_7557: f64 = f64::NAN;
        let mut night_7558: f64 = f64::NAN;
        let mut b_7559: f64 = f64::NAN;
        let mut up_7560: f64 = f64::NAN;
        let mut dv_7561: f64 = f64::NAN;
        let mut i_2_10337: i64 = 0;
        let mut i_3_10338: i64 = 0;
        let mut w_3_10347: i64 = 0;
        let mut c_2_10349: [f64; 3] = <[f64; 3]>::u();
        let mut c_4_10351: [f64; 3] = <[f64; 3]>::u();
        let mut c_5_10352: [f64; 3] = <[f64; 3]>::u();
        let mut c_6_10353: [f64; 3] = <[f64; 3]>::u();
        lv_7551 = Arr::<[f64; 3]>::of(vec![]);
        lf_7552 = Arr::<[f64; 3]>::of(vec![]);
        wid_7553 = (0.72 - (0.08 * self.f_clamp_2_0((self.g_P_7154.d[16].get() - 0.4), 0, 1)));
        up_7560 = (self.g_P_7154.d[8].get() * 0.22);
        dv_7561 = (0.42 + (0.3 * self.f_clamp_2_0((self.g_P_7154.d[9].get() + (self.g_P_7154.d[11].get() * 0.3)), 0, 1)));
        i_7550 = 0;;
        'l1: while (i_7550 < 5) {
            let _ = lv_7551.clone().push(self.f_blend4_1154(&self.g_LV_7129, i_7550));
            i_7550 = i_7550 + 1;
        }
        i_2_10337 = 0;;
        'l2: while (i_2_10337 < 3) {
            let _ = lf_7552.clone().push(self.f_blend4_1154(&self.g_LF_7130, i_2_10337));
            i_2_10337 = i_2_10337 + 1;
        }
        q_7543 = 0;;
        'l3: while (q_7543 < 32) {
            u_7545 = (((q_7543 as f64) + 0.5) / 32.0);;
            row_7548 = (u_7545 < wid_7553);;
            v_7546 = (if row_7548 { (u_7545 / wid_7553) } else { ((u_7545 - wid_7553) / (1.0 - wid_7553)) });;
            day_7556 = (if row_7548 { (0.99 - (dv_7561 * self.f_smooth01_150_2(v_7546, 0.45, 0.95))) } else { 0.55 });;
            dusk_7557 = (if row_7548 { (1.0 - (self.f_smooth01_150_2(v_7546, 0.22, 0.62) * 0.95)) } else { 0.1 });;
            night_7558 = (if row_7548 { (0.14 + ((0.86 * self.f_smooth01_150_2(v_7546, 0.2, 0.42)) * (1.0 - self.f_smooth01_150_2(v_7546, 0.7, 0.95)))) } else { 0.12 });;
            b_7559 = (if row_7548 { ((2.9 - (2.3 * self.f_smooth01_150_2(v_7546, 0.42, 0.98))) - (0.9 * (1.0 - self.f_smooth01_150_3(v_7546, 0, 0.16)))) } else { 0.0 });;
            if row_7548 {
                b_7559 = ((b_7559 * (1.0 - up_7560)) + (1.5 * up_7560));;
            }
            w_7544 = 0;;
            'l4: while (w_7544 < 8) {
                i_3_10338 = (((q_7543 * 8) + w_7544) * 3);;
                z_7555 = (w_7544 - 3);;
                c_7547 = (if row_7548 { self.f_step__1155(&lv_7551, (b_7559 + ((z_7555 as f64) * 0.6))) } else { self.f_step__1155(&lf_7552, ((if ((v_7546 > 0.2) && (v_7546 < 0.8)) { 1.2 } else { 0.4 }) + ((z_7555 as f64) * 0.35))) });;
                L_7549 = Arr::<f64>::of(vec![self.f_clamp_2_0((day_7556 + ((z_7555 as f64) * 0.07)), 0, 1), self.f_clamp_2_0((dusk_7557 + ((z_7555 as f64) * 0.13)), 0, 1), self.f_clamp_2_0((night_7558 + ((z_7555 as f64) * 0.13)), 0, 1)]);;
                if (s_7542.hw_.r().get(0) > 0.0) {
                    {  let t0 = L_7549.get(0); let t1 = (t0 * (1.0 - self.g_P_7154.d[17].get())); L_7549.set(0, t1);  };
                }
                c_2_10349 = self.f_lit_1134_0(c_7547, &L_7549, f64::NAN);;
                l_g_FC_7185.set(i_3_10338, c_2_10349[0]);;
                l_g_FC_7185.set((i_3_10338 + 1), c_2_10349[1]);;
                l_g_FC_7185.set((i_3_10338 + 2), c_2_10349[2]);;
                w_7544 = w_7544 + 1;
            }
            { let t2 = q_7543; let t3 = (if row_7548 { -1.0 } else { ((self.f_clamp_2_3(((self.g_P_7154.d[16].get() - 0.3) * 1.5), 0, 1.2) * (1.0 - (m::abs((v_7546 - 0.5)) * 1.1))) * 1.5) }); l_g_TW_7189.set(t2, t3); };
            if (((self.g_P_7154.d[16].get() > 0.9) && row_7548) && ((v_7546 < 0.08) || (v_7546 > 0.92))) {
                l_g_TW_7189.set(q_7543, ((self.g_P_7154.d[16].get() - 0.8) * 1.5));;
            }
            sn_7554 = (if row_7548 { (if ((v_7546 > 0.08) && (v_7546 < 0.6)) { 1.6 } else { (if (v_7546 < 0.08) { 0.8 } else { 0.16 }) }) } else { (if (v_7546 < 0.35) { 0.35 } else { 1.1 }) });;
            l_g_TS_7190.set(q_7543, ((self.g_P_7154.d[7].get() * sn_7554) - 0.02));;
            c_4_10351 = self.f_lit_1134_1(self.g_MT_7128.at(9).d_.r().get((if row_7548 { (if (v_7546 < 0.42) { 4 } else { (if (v_7546 < 0.52) { 3 } else { 2 }) }) } else { 1 })), [(if row_7548 { 0.98 } else { 0.6 }), (if row_7548 { ((dusk_7557 * 0.85) + 0.15) } else { 0.15 }), (if row_7548 { ((night_7558 * 0.9) + 0.1) } else { 0.22 })], f64::NAN);;
            l_g_FS_7187.set((q_7543 * 3), c_4_10351[0]);;
            l_g_FS_7187.set(((q_7543 * 3) + 1), c_4_10351[1]);;
            l_g_FS_7187.set(((q_7543 * 3) + 2), c_4_10351[2]);;
            l_g_TL_7191.set(q_7543, (self.g_P_7154.d[18].get() * (if row_7548 { (if ((v_7546 > 0.1) && (v_7546 < 0.5)) { 0.62 } else { 0.3 }) } else { 0.98 })));;
            c_5_10352 = self.f_lit_1134_1(self.g_MT_7128.at(10).d_.r().get((if row_7548 { 3 } else { 2 })), [(if row_7548 { 0.9 } else { 0.55 }), (if row_7548 { ((dusk_7557 * 0.7) + 0.15) } else { 0.25 }), (if row_7548 { ((night_7558 * 0.7) + 0.15) } else { 0.3 })], f64::NAN);;
            l_g_FU_7188.set((q_7543 * 3), c_5_10352[0]);;
            l_g_FU_7188.set(((q_7543 * 3) + 1), c_5_10352[1]);;
            l_g_FU_7188.set(((q_7543 * 3) + 2), c_5_10352[2]);;
            l_g_TH_7192.set(q_7543, (self.g_P_7154.d[19].get() * (if row_7548 { (if ((v_7546 > 0.15) && (v_7546 < 0.5)) { 0.42 } else { 0.3 }) } else { 1.3 })));;
            q_7543 = q_7543 + 1;
        }
        w_3_10347 = 0;;
        'l5: while (w_3_10347 < 5) {
            c_6_10353 = self.f_lit_1134_1(self.g_MT_7128.at(8).d_.r().get(w_3_10347), [0.9, (0.5 + ((w_3_10347 as f64) * 0.1)), (0.5 + ((w_3_10347 as f64) * 0.12))], f64::NAN);;
            l_g_FW_7186.set((w_3_10347 * 3), c_6_10353[0]);;
            l_g_FW_7186.set(((w_3_10347 * 3) + 1), c_6_10353[1]);;
            l_g_FW_7186.set(((w_3_10347 * 3) + 2), c_6_10353[2]);;
            w_3_10347 = w_3_10347 + 1;
        }
    }

    fn f_shadeAt_1159(&self, i_7574: i64) -> f64 {
        return self.f_clamp_2_0(((self.g_G_7136.r().nb_.r().get((i32i(i32i(self.g_G_7136.r().sy_.r().geti(i_7574)) << (8 & 31)) + (i32f((self.g_G_7136.r().sx_.r().get(i_7574) + self.g_P_7154.d[22].get())) & i32i(255)))) - 0.47) * 9.0), 0, 1);
    }

    fn f_rowF_1160(&self, y_7575: i64) {
        let l_g_WV_7161 = self.g_WV_7161.sl();
        let l_g_TW_7189 = self.g_TW_7189.sl();
        let l_g_WL_7183 = self.g_WL_7183.sl();
        let l_g_TS_7190 = self.g_TS_7190.sl();
        let l_g_TL_7191 = self.g_TL_7191.sl();
        let l_g_TH_7192 = self.g_TH_7192.sl();
        let l_g_NN_7182 = self.g_NN_7182.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7576: i64 = 0;
        let mut x_7577: i64 = 0;
        let mut j_7578: i64 = 0;
        let mut q_7579: i64 = 0;
        let mut n_7580: i64 = 0;
        let mut t_7581: f64 = f64::NAN;
        let mut w_7582: f64 = f64::NAN;
        let mut az_7583: f64 = f64::NAN;
        let mut wo_7584: f64 = f64::NAN;
        let mut po_7585: f64 = f64::NAN;
        let mut wa_7586: f64 = f64::NAN;
        let mut cy_7587: f64 = f64::NAN;
        let mut sh_7588: f64 = f64::NAN;
        let mut lean_7589: f64 = f64::NAN;
        let mut wet_7590: bool = false;
        let mut sno_7591: bool = false;
        let mut slu_7592: bool = false;
        let mut hai_7593: bool = false;
        let mut tx_7594: f64 = f64::NAN;
        let mut A_7595: Ta<f32> = <Ta<f32>>::u();
        let mut a0_7596: f64 = f64::NAN;
        let mut a1_7597: f64 = f64::NAN;
        let mut a2_7598: f64 = f64::NAN;
        let mut tv_7599: f64 = f64::NAN;
        let mut wg_7600: f64 = f64::NAN;
        let mut tl_7601: f64 = f64::NAN;
        let mut lp_7602: f64 = f64::NAN;
        let mut ly_7603: f64 = f64::NAN;
        let mut lr_7604: f64 = f64::NAN;
        let mut ly_2_10362: f64 = f64::NAN;
        let mut n_2_10369: f64 = f64::NAN;
        let mut lr_2_10371: f64 = f64::NAN;
        i_7576 = (y_7575 * 128);
        x_7577 = 0;
        wo_7584 = self.g_P_7154.d[20].get();
        po_7585 = self.g_P_7154.d[21].get();
        wa_7586 = (self.g_P_7154.d[23].get() * 3.3);
        cy_7587 = self.g_P_7154.d[6].get();
        sh_7588 = (self.g_P_7154.d[24].get() * 3.6);
        lean_7589 = (if (self.g_P_7154.d[0].get() > 0.3) { ((self.g_P_7154.d[0].get() - 0.3) * 5.0) } else { 0.0 });
        wet_7590 = (self.g_P_7154.d[16].get() > 0.3);
        sno_7591 = (self.g_P_7154.d[7].get() > 0.02);
        slu_7592 = (self.g_P_7154.d[18].get() > 0.02);
        hai_7593 = (self.g_P_7154.d[19].get() > 0.02);
        a0_7596 = self.g_CUR_7156.r().at(5).get(0);
        a1_7597 = self.g_CUR_7156.r().at(5).get(1);
        a2_7598 = self.g_CUR_7156.r().at(5).get(2);
        tv_7599 = (2.4 + (self.g_P_7154.d[8].get() * 0.6));
        wg_7600 = (self.g_P_7154.d[0].get() * 3.0);
        tl_7601 = (1.0 - (1.6 * self.g_HWT_7157.r().get(2)));
        lp_7602 = (self.g_P_7154.d[5].get() * 3.0);
        ly_7603 = (((y_7575 as f64) - self.g_LPY_7197.get()) / 11.0);
        ly_2_10362 = (1.0 - (ly_7603 * ly_7603));;
        if (ly_2_10362 <= 0.0) {
            lp_7602 = 0.0;;
        }
        'l1: while (x_7577 < 128) {
            'c1: {
                if (self.g_G_7136.r().m_.r().geti(i_7576) != 99) {
                    break 'c1;
                }
                j_7578 = (i_7576 * 3);;
                tx_7594 = self.g_G_7136.r().tx_.r().get(i_7576);;
                w_7582 = l_g_WV_7161.get((i32f((self.g_G_7136.r().wp_.r().get(i_7576) + wo_7584)) & i32i(255)));;
                q_7579 = self.g_G_7136.r().q_.r().geti(i_7576);;
                if tr(lean_7589) {
                    q_7579 = (i32i(((q_7579 + 32) - i64f(m::floor((w_7582 * lean_7589))))) & i32i(31));;
                }
                t_7581 = tx_7594;;
                if (wet_7590 && (((t_7581 * 0.6) + 0.2) < l_g_TW_7189.get(q_7579))) {
                    A_7595 = self.g_FW_7186.clone();;
                    n_7580 = (l_g_WL_7183.geti((i32f(((self.g_G_7136.r().ph_.r().geti(i_7576) as f64) - po_7585)) & i32i(31))) * 3);;
                } else {
                    if (sno_7591 && (self.g_G_7136.r().ha_.r().get(i_7576) < l_g_TS_7190.get(q_7579))) {
                        A_7595 = self.g_FS_7187.clone();;
                        n_7580 = (q_7579 * 3);;
                    } else {
                        if (slu_7592 && (self.g_G_7136.r().ha_.r().get(i_7576) < l_g_TL_7191.get(q_7579))) {
                            A_7595 = self.g_FU_7188.clone();;
                            n_7580 = (q_7579 * 3);;
                        } else {
                            if (hai_7593 && (self.g_G_7136.r().ha_.r().get(i_7576) < l_g_TH_7192.get(q_7579))) {
                                A_7595 = self.g_FS_7187.clone();;
                                n_7580 = 15;;
                            } else {
                                A_7595 = self.g_FC_7185.clone();;
                                n_2_10369 = ((((2.1 + (w_7582 * wa_7586)) + ((tx_7594 - 0.5) * (tv_7599 + (w_7582 * wg_7600)))) + (self.g_G_7136.r().tl_.r().get(i_7576) * tl_7601)) + (((l_g_WL_7183.geti((i32f(((self.g_G_7136.r().ph_.r().geti(i_7576) as f64) - po_7585)) & i32i(31))) as f64) - 2.3) * cy_7587));;
                                if (sh_7588 > 0.01) {
                                    n_2_10369 = (n_2_10369 - ((sh_7588 * self.f_shadeAt_1159(i_7576)) - (0.6 * self.g_P_7154.d[24].get())));;
                                }
                                if (lp_7602 > 0.02) {
                                    lr_7604 = ((((x_7577 as f64) - self.g_LPX_7196.get()) - (((y_7575 - 40) as f64) * 0.6)) / 24.0);;
                                    lr_2_10371 = (ly_2_10362 - (lr_7604 * lr_7604));;
                                    if (lr_2_10371 > 0.0) {
                                        n_2_10369 = (n_2_10369 + (lp_7602 * (if (lr_2_10371 > 0.3) { 1.0 } else { (lr_2_10371 * 3.3) })));;
                                    }
                                }
                                n_7580 = (((q_7579 * 8) + (if (n_2_10369 < 0.0) { 0 } else { (if (n_2_10369 > 7.0) { 7 } else { (i32f(n_2_10369) | i32i(0)) }) })) * 3);;
                            }
                        }
                    }
                }
                l_g_NN_7182.seti(i_7576, (if (A_7595.clone().same(&self.g_FW_7186.clone())) { 40 } else { 99 }));;
                az_7583 = self.g_G_7136.r().az_.r().get(i_7576);;
                if (az_7583 > 0.0) {
                    l_g_fb_5.set(j_7578, (A_7595.get(n_7580) + ((a0_7596 - A_7595.get(n_7580)) * az_7583)));;
                    l_g_fb_5.set((j_7578 + 1), (A_7595.get((n_7580 + 1)) + ((a1_7597 - A_7595.get((n_7580 + 1))) * az_7583)));;
                    l_g_fb_5.set((j_7578 + 2), (A_7595.get((n_7580 + 2)) + ((a2_7598 - A_7595.get((n_7580 + 2))) * az_7583)));;
                } else {
                    l_g_fb_5.set(j_7578, A_7595.get(n_7580));;
                    l_g_fb_5.set((j_7578 + 1), A_7595.get((n_7580 + 1)));;
                    l_g_fb_5.set((j_7578 + 2), A_7595.get((n_7580 + 2)));;
                }
            }
            x_7577 = x_7577 + 1; i_7576 = i_7576 + 1;
        }
    }

    fn f_rowM_1161(&self, y_7605: i64, hs_7606: &Arr<f64>, hw_7607: &Arr<f64>) {
        let l_g_NN_7182 = self.g_NN_7182.sl();
        let l_g_WL_7183 = self.g_WL_7183.sl();
        let l_g_WV_7161 = self.g_WV_7161.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7608: i64 = 0;
        let mut e_7609: i64 = 0;
        let mut m_7610: i64 = 0;
        let mut n_7611: i64 = 0;
        let mut r_7612: f64 = f64::NAN;
        let mut g_7613: f64 = f64::NAN;
        let mut b_7614: f64 = f64::NAN;
        let mut j_7615: i64 = 0;
        let mut h_7616: f64 = f64::NAN;
        let mut q_7617: f64 = f64::NAN;
        let mut L_7618: f64 = f64::NAN;
        let mut cs_7619: f64 = f64::NAN;
        let mut ld_7620: f64 = f64::NAN;
        let mut sh_7621: f64 = f64::NAN;
        let mut fl_7622: f64 = f64::NAN;
        let mut sn_7623: f64 = f64::NAN;
        let mut sl_7624: f64 = f64::NAN;
        let mut ha_7625: f64 = f64::NAN;
        let mut wv_7626: f64 = f64::NAN;
        let mut v_7627: f64 = f64::NAN;
        let mut n_2_10375: i64 = 0;
        i_7608 = (y_7605 * 128);
        e_7609 = (i_7608 + 128);
        ld_7620 = (1.0 - self.g_P_7154.d[17].get());
        sh_7621 = (self.g_P_7154.d[24].get() * 0.6);
        fl_7622 = self.g_P_7154.d[16].get();
        sn_7623 = self.g_P_7154.d[7].get();
        sl_7624 = (self.g_P_7154.d[18].get() * 0.62);
        ha_7625 = self.g_P_7154.d[19].get();
        wv_7626 = (self.g_P_7154.d[23].get() * 0.5);
        'l1: while (i_7608 < e_7609) {
            'c1: {
                m_7610 = self.g_G_7136.r().m_.r().geti(i_7608);;
                if (m_7610 == 99) {
                    break 'c1;
                }
                if !(m_7610 != 0) {
                    l_g_NN_7182.seti(i_7608, 0);;
                    break 'c1;
                }
                if (self.g_G_7136.r().fl_.r().get(i_7608) < fl_7622) {
                    n_7611 = (40 + (if ((self.g_G_7136.r().fl_.r().get(i_7608) > (fl_7622 - 0.08)) && (sl_7624 > 0.1)) { 4 } else { l_g_WL_7183.geti((i32f(((self.g_G_7136.r().ph_.r().geti(i_7608) as f64) - self.g_P_7154.d[21].get())) & i32i(31))) }));;
                } else {
                    if (self.g_G_7136.r().sn_.r().get(i_7608) < sn_7623) {
                        n_7611 = (45 + 4.min((2 + (i32i((self.g_G_7136.r().sh_.r().geti(i_7608) + 1)) >> (1 & 31)))));;
                    } else {
                        if (self.g_G_7136.r().sl_.r().get(i_7608) < sl_7624) {
                            n_7611 = (50 + 4.min((1 + self.g_G_7136.r().sh_.r().geti(i_7608))));;
                        } else {
                            if (self.g_G_7136.r().ha_.r().get(i_7608) < ha_7625) {
                                n_7611 = (47 + (i32i(self.g_G_7136.r().sh_.r().geti(i_7608)) >> (1 & 31)));;
                            } else {
                                n_7611 = ((m_7610 * 5) + self.g_G_7136.r().sh_.r().geti(i_7608));;
                                if ((m_7610 == 2) || (m_7610 == 6)) {
                                    v_7627 = (l_g_WV_7161.get((i32f((self.g_G_7136.r().wp_.r().get(i_7608) + self.g_P_7154.d[20].get())) & i32i(255))) * wv_7626);;
                                    if (v_7627 > 0.32) {
                                        n_7611 = ((m_7610 * 5) + 4).min((n_7611 + 1));;
                                    }
                                }
                            }
                        }
                    }
                }
                l_g_NN_7182.seti(i_7608, n_7611);;
                n_7611 = (n_7611 * 3);;
                cs_7619 = (if ((sh_7621 > 0.01) && (((m_7610 == 2) || (m_7610 > 5)) || (m_7610 == 1))) { (1.0 - (sh_7621 * self.f_shadeAt_1159(i_7608))) } else { 1.0 });;
                r_7612 = { let a_ = { let a_ = 0.0; b_7614 = a_; a_ }; g_7613 = a_; a_ };;
                j_7615 = 0;;
                'l2: while (j_7615 < hs_7606.len()) {
                    h_7616 = hs_7606.get(j_7615);;
                    L_7618 = ((self.g_G_7136.r().L_.r().atf(h_7616).get(i_7608) * cs_7619) * (if tr(h_7616) { 1.0 } else { ld_7620 }));;
                    q_7617 = hw_7607.getf(h_7616);;
                    r_7612 = (r_7612 + (q_7617 * ((self.g_PA_7180.atf(h_7616).get(n_7611) * (1.0 - L_7618)) + (self.g_PB_7181.atf(h_7616).get(n_7611) * L_7618))));;
                    g_7613 = (g_7613 + (q_7617 * ((self.g_PA_7180.atf(h_7616).get((n_7611 + 1)) * (1.0 - L_7618)) + (self.g_PB_7181.atf(h_7616).get((n_7611 + 1)) * L_7618))));;
                    b_7614 = (b_7614 + (q_7617 * ((self.g_PA_7180.atf(h_7616).get((n_7611 + 2)) * (1.0 - L_7618)) + (self.g_PB_7181.atf(h_7616).get((n_7611 + 2)) * L_7618))));;
                    j_7615 = j_7615 + 1;
                }
                n_2_10375 = (i_7608 * 3);;
                l_g_fb_5.set(n_2_10375, (if (r_7612 > 255.0) { 255.0 } else { r_7612 }));;
                l_g_fb_5.set((n_2_10375 + 1), (if (g_7613 > 255.0) { 255.0 } else { g_7613 }));;
                l_g_fb_5.set((n_2_10375 + 2), (if (b_7614 > 255.0) { 255.0 } else { b_7614 }));;
            }
            i_7608 = i_7608 + 1;
        }
    }

    fn f_pool_1158(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7567: i64 = 0;
        let mut y_7568: i64 = 0;
        let mut i_7569: i64 = 0;
        let mut a_7570: f64 = f64::NAN;
        let mut b_7571: f64 = f64::NAN;
        let mut l_7572: f64 = f64::NAN;
        let mut y0_7573: i64 = 0;
        let mut a_2_10358: f64 = f64::NAN;
        let mut a_4_10360: f64 = f64::NAN;
        l_7572 = (self.g_P_7154.d[5].get() * 0.2);
        y0_7573 = 24.max((i32f((self.g_LPY_7197.get() - 11.0)) | i32i(0)));
        y_7568 = y0_7573;;
        'l1: while ((y_7568 as f64) < m::min(64.0, (self.g_LPY_7197.get() + 11.0))) {
            x_7567 = 0.max((i32f((self.g_LPX_7196.get() - 40.0)) | i32i(0)));;
            'l2: while ((x_7567 as f64) < m::min(128.0, (self.g_LPX_7196.get() + 40.0))) {
                'c2: {
                    i_7569 = ((y_7568 * 128) + x_7567);;
                    if ((self.g_G_7136.r().m_.r().geti(i_7569) < 2) || (self.g_G_7136.r().m_.r().geti(i_7569) == 99)) {
                        break 'c2;
                    }
                    a_7570 = (((y_7568 as f64) - self.g_LPY_7197.get()) / 11.0);;
                    b_7571 = ((((x_7567 as f64) - self.g_LPX_7196.get()) - (((y_7568 - 40) as f64) * 0.6)) / 24.0);;
                    a_2_10358 = ((1.0 - (a_7570 * a_7570)) - (b_7571 * b_7571));;
                    if (a_2_10358 <= 0.0) {
                        break 'c2;
                    }
                    a_4_10360 = (1.0 + (l_7572 * m::min(1.0, (a_2_10358 * 3.3))));;
                    i_7569 = (i_7569 * 3);;
                    l_g_fb_5.set(i_7569, m::min(255.0, ((l_g_fb_5.geti(i_7569) as f64) * a_4_10360)));;
                    l_g_fb_5.set((i_7569 + 1), m::min(255.0, ((l_g_fb_5.geti((i_7569 + 1)) as f64) * a_4_10360)));;
                    l_g_fb_5.set((i_7569 + 2), m::min(255.0, ((l_g_fb_5.geti((i_7569 + 2)) as f64) * a_4_10360)));;
                }
                x_7567 = x_7567 + 1;
            }
            y_7568 = y_7568 + 1;
        }
    }

    fn f_land_1157(&self, k_7562: &R<S8>, s_7563: &R<S5>) {
        let mut y_7564: i64 = 0;
        let mut hs_7565: Arr<f64> = <Arr<f64>>::u();
        let mut h_7566: i64 = 0;
        hs_7565 = Arr::<f64>::of(vec![]);
        self.f_pals_1153();
        self.f_fieldTable_1156(&s_7563);
        h_7566 = 0;;
        'l1: while (h_7566 < 3) {
            if (s_7563.hw_.r().get(h_7566) > 0.001) {
                let _ = hs_7565.push((h_7566 as f64));
            }
            h_7566 = h_7566 + 1;
        }
        self.g_P_7154.d[20].set((i64f(m::floor((s_7563.gt_.get() * 256.0))) as f64));;
        self.g_P_7154.d[21].set((i64f(m::floor(s_7563.wp_.get())) as f64));;
        self.g_P_7154.d[22].set((i64f(m::floor((s_7563.sd_.get() * 0.9))) as f64));;
        self.g_LPX_7196.set((self.f_m1_619(((s_7563.sd_.get() * 1.5) + 30.0), 178) - 30.0));;
        self.g_LPY_7197.set((40.0 + (9.0 * m::sin((s_7563.sd_.get() * 0.031)))));;
        y_7564 = 11;;
        'l2: while (y_7564 < 64) {
            self.f_rowF_1160(y_7564);
            self.f_rowM_1161(y_7564, &hs_7565, &s_7563.hw_.get());
            y_7564 = y_7564 + 1;
        }
        if (self.g_P_7154.d[5].get() > 0.02) {
            self.f_pool_1158();
        }
    }

    fn f_bl3_618_1(&self, j_4057: i64, c_4058: [f64; 3], a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_4058[0] - (l_g_fb_5.geti(j_4057) as f64)) * a_4059)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (j_4057 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_4058[1] - (l_g_fb_5.geti((j_4057 + 1)) as f64)) * a_4059)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (j_4057 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_4058[2] - (l_g_fb_5.geti((j_4057 + 2)) as f64)) * a_4059)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_edges_1146(&self, f_7486: f64) {
        let l_g_WL_7183 = self.g_WL_7183.sl();
        let mut i_7487: i64 = 0;
        let mut m_7488: i64 = 0;
        let mut n_7489: i64 = 0;
        i_7487 = (9 * 128);;
        'l1: while (i_7487 < 8192) {
            m_7488 = self.g_G_7136.r().m_.r().geti(i_7487);;
            if (m_7488 == 99) {
                n_7489 = l_g_WL_7183.geti(self.g_G_7136.r().q_.r().geti(i_7487));;
                if (n_7489 > 2) {
                    self.f_bl3_618_1((i_7487 * 3), [255.0, 246.0, 255.0], (f_7486 * (if (n_7489 > 3) { 0.55 } else { 0.2 })));
                }
            } else {
                if (((m_7488 == 3) || (m_7488 == 4)) && (((self.g_G_7136.r().m_.r().geti((i_7487 - 128)) != m_7488) && (self.g_G_7136.r().m_.r().geti((i_7487 - 128)) != 11)) || (((self.g_G_7136.r().m_.r().geti((i_7487 - 1)) != m_7488) && (self.g_G_7136.r().m_.r().geti((i_7487 - 1)) != 11)) && (self.g_G_7136.r().L_.r().at(1).get(i_7487) > 0.6)))) {
                    self.f_bl3_618_1((i_7487 * 3), [255.0, 246.0, 236.0], (f_7486 * 0.7));
                } else {
                    if ((m_7488 > 1) && (self.g_G_7136.r().L_.r().at(1).get(i_7487) > 0.6)) {
                        self.f_bl3_618_1((i_7487 * 3), [240.0, 230.0, 255.0], (f_7486 * 0.18));
                    }
                }
            }
            i_7487 = i_7487 + 1;
        }
    }

    fn f_bow__1149(&self, cx_7510: i64, cy_7511: i64, R_7512: i64, w_7513: i64, a_7514: f64) {
        let mut x_7515: i64 = 0;
        let mut y_7516: i64 = 0;
        let mut d_7517: f64 = f64::NAN;
        let mut cl_7518: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        cl_7518 = Arr::<[f64; 3]>::of(vec![[255.0, 96.0, 96.0], [255.0, 176.0, 80.0], [255.0, 238.0, 112.0], [112.0, 224.0, 128.0], [96.0, 184.0, 255.0], [160.0, 128.0, 240.0]]);
        if (a_7514 < 0.01) {
            return;
        }
        y_7516 = 0;;
        'l1: while (y_7516 < 30) {
            x_7515 = 40;;
            'l2: while (x_7515 < 128) {
                'c2: {
                    d_7517 = ((R_7512 as f64) - m::sqrt(((((x_7515 - cx_7510) * (x_7515 - cx_7510)) + ((y_7516 - cy_7511) * (y_7516 - cy_7511))) as f64)));;
                    if (((d_7517 < 0.0) || (d_7517 >= (w_7513 as f64))) || (self.g_G_7136.r().m_.r().geti(((y_7516 * 128) + x_7515)) > 1)) {
                        break 'c2;
                    }
                    self.f_bl3_618_1((((y_7516 * 128) + x_7515) * 3), cl_7518.get(i64f(m::floor(((d_7517 / (w_7513 as f64)) * 6.0)))), a_7514);
                }
                x_7515 = x_7515 + 1;
            }
            y_7516 = y_7516 + 1;
        }
    }

    fn f_lowcloud_1148(&self, k_7498: &R<S8>, s_7499: &R<S5>) {
        let mut a_7500: f64 = f64::NAN;
        let mut x_7501: i64 = 0;
        let mut y_7502: i64 = 0;
        let mut e_7503: f64 = f64::NAN;
        let mut g_7504: f64 = f64::NAN;
        let mut g2_7505: f64 = f64::NAN;
        let mut dn_7506: f64 = f64::NAN;
        let mut l_7507: f64 = f64::NAN;
        let mut d_7508: f64 = f64::NAN;
        let mut cs_7509: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        a_7500 = self.g_P_7154.d[25].get();
        d_7508 = (s_7499.dd_.get() * 1.5);
        cs_7509 = Arr::<Arr<f64>>::of(vec![self.f_mix_4(&self.g_CUR_7156.r().get(6), &self.g_CUR_7156.r().get(7), 0.25), self.f_mix_4(&self.g_CUR_7156.r().get(6), &self.g_CUR_7156.r().get(7), 0.6), self.g_CUR_7156.r().get(7), self.f_mix_4(&self.g_CUR_7156.r().get(7), &self.g_CUR_7156.r().get(2), 0.5)]);
        if (a_7500 < 0.02) {
            return;
        }
        y_7502 = 0;;
        'l1: while (y_7502 < 28) {
            x_7501 = 0;;
            'l2: while (x_7501 < 128) {
                'c2: {
                    e_7503 = (((19.0 - (9.0 * self.f_smooth01_150_4(x_7501, 60, 80))) + (7.0 * self.f_smooth01_150_4(x_7501, 96, 118))) - ((1.0 - a_7500) * 32.0));;
                    if (((e_7503 - (y_7502 as f64)) + 9.0) <= 0.0) {
                        break 'c2;
                    }
                    g_7504 = (self.f_sm__1136_0(&self.g_G_7136.r().nb_.get(), ((((x_7501 as f64) * 1.8) + ((y_7502 as f64) * 1.5)) + d_7508), ((((y_7502 as f64) * 2.3) - ((x_7501 as f64) * 0.75)) + 11.0)) - 0.5);;
                    g2_7505 = (self.f_sm__1136_1(&self.g_G_7136.r().st_.get(), (((x_7501 * 3) as f64) + (d_7508 * 2.0)), ((y_7502 * 2) + 30)) - 0.5);;
                    dn_7506 = (((e_7503 - (y_7502 as f64)) + (g_7504 * 14.0)) + (g2_7505 * 6.0));;
                    if (dn_7506 <= 0.0) {
                        break 'c2;
                    }
                    l_7507 = (((0.36 + (g_7504 * 1.7)) + (g2_7505 * 1.1)) + (if (dn_7506 < 4.0) { 0.28 } else { 0.0 }));;
                    self.f_bl3_618_0((((y_7502 * 128) + x_7501) * 3), &cs_7509.clone().get(self.f_clamp_2_1(i64f(m::floor((l_7507 * 4.0))), 0, 3)), m::min(0.95, (dn_7506 * 0.3)));
                }
                x_7501 = x_7501 + 1;
            }
            y_7502 = y_7502 + 1;
        }
    }

    fn f_lit_1134_2(&self, c_7380: &Arr<f64>, L_7381: [f64; 3], bo_7382: f64) -> Arr<f64> {
        let mut r_7383: Arr<f64> = <Arr<f64>>::u();
        let mut i_7384: i64 = 0;
        let mut j_7385: i64 = 0;
        let mut m_7386: f64 = f64::NAN;
        let mut w_7387: f64 = f64::NAN;
        let mut l_7388: f64 = f64::NAN;
        let mut u_7389: f64 = f64::NAN;
        let mut q_7390: f64 = f64::NAN;
        let mut j_3_10277: i64 = 0;
        r_7383 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7386 = (((c_7380.get(0) * 0.3) + (c_7380.get(1) * 0.55)) + (c_7380.get(2) * 0.15));
        i_7384 = 0;;
        'l1: while (i_7384 < 3) {
            'c1: {
                w_7387 = self.g_HWT_7157.r().get(i_7384);;
                if (w_7387 < 0.001) {
                    break 'c1;
                }
                l_7388 = vg(&L_7381, i_7384);;
                q_7390 = (if (i_7384 != 0) { 0.76 } else { 0.97 });;
                j_7385 = 0;;
                'l2: while (j_7385 < 3) {
                    u_7389 = ((c_7380.get(j_7385) * q_7390) + (m_7386 * (1.0 - q_7390)));;
                    { let t0 = j_7385; let t1 = r_7383.get(t0); let t2 = (t1 + (((w_7387 * u_7389) * (((self.g_SK_7155.r().at(i_7384).at(3).get(j_7385) * (1.0 - l_7388)) * (if (i_7384 != 0) { { let t3 = bo_7382; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7155.r().at(i_7384).at(4).get(j_7385) * l_7388))) / 255.0)); r_7383.set(t0, t2);  };
                    j_7385 = j_7385 + 1;
                }
            }
            i_7384 = i_7384 + 1;
        }
        j_3_10277 = 0;;
        'l3: while (j_3_10277 < 3) {
            r_7383.set(j_3_10277, m::min(255.0, r_7383.get(j_3_10277)));;
            j_3_10277 = j_3_10277 + 1;
        }
        return r_7383.clone();
    }

    fn f_lit_1134_3(&self, c_7380: [f64; 3], L_7381: [f64; 3], bo_7382: f64) -> Arr<f64> {
        let mut r_7383: Arr<f64> = <Arr<f64>>::u();
        let mut i_7384: i64 = 0;
        let mut j_7385: i64 = 0;
        let mut m_7386: f64 = f64::NAN;
        let mut w_7387: f64 = f64::NAN;
        let mut l_7388: f64 = f64::NAN;
        let mut u_7389: f64 = f64::NAN;
        let mut q_7390: f64 = f64::NAN;
        let mut j_3_10277: i64 = 0;
        r_7383 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7386 = (((c_7380[0] * 0.3) + (c_7380[1] * 0.55)) + (c_7380[2] * 0.15));
        i_7384 = 0;;
        'l1: while (i_7384 < 3) {
            'c1: {
                w_7387 = self.g_HWT_7157.r().get(i_7384);;
                if (w_7387 < 0.001) {
                    break 'c1;
                }
                l_7388 = vg(&L_7381, i_7384);;
                q_7390 = (if (i_7384 != 0) { 0.76 } else { 0.97 });;
                j_7385 = 0;;
                'l2: while (j_7385 < 3) {
                    u_7389 = ((vg(&c_7380, j_7385) * q_7390) + (m_7386 * (1.0 - q_7390)));;
                    { let t0 = j_7385; let t1 = r_7383.get(t0); let t2 = (t1 + (((w_7387 * u_7389) * (((self.g_SK_7155.r().at(i_7384).at(3).get(j_7385) * (1.0 - l_7388)) * (if (i_7384 != 0) { { let t3 = bo_7382; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7155.r().at(i_7384).at(4).get(j_7385) * l_7388))) / 255.0)); r_7383.set(t0, t2);  };
                    j_7385 = j_7385 + 1;
                }
            }
            i_7384 = i_7384 + 1;
        }
        j_3_10277 = 0;;
        'l3: while (j_3_10277 < 3) {
            r_7383.set(j_3_10277, m::min(255.0, r_7383.get(j_3_10277)));;
            j_3_10277 = j_3_10277 + 1;
        }
        return r_7383.clone();
    }

    fn f_gust_1129(&self, k_7359: &R<S8>, x_7360: f64) -> f64 {
        let l_g_WV_7161 = self.g_WV_7161.sl();
        return l_g_WV_7161.get((i32i(i64f(m::floor(((((((x_7360 - 84.0) / 30.0) / 1.5) * 256.0) + ((14.0 / 30.0) * 256.0)) + (k_7359.s_.r().gt_.get() * 256.0))))) & i32i(255)));
    }

    fn f_px_20_2(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7913: i64 = 0;
        let mut y_2_7914: i64 = 0;
        let mut c_2_7915: Arr<f64> = <Arr<f64>>::u();
        x_2_7913 = x_367;;
        y_2_7914 = i64f(m::floor(y_368));;
        if (((((x_2_7913 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7913 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7914 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7914 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7915 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7914 * 128) + x_2_7913) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7915.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7915.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7915.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7915.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7915.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7915.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_trees_1162(&self, k_7628: &R<S8>, s_7629: &R<S5>) {
        let mut cs_7630: Arr<Arr<Arr<f64>>> = <Arr<Arr<Arr<f64>>>>::u();
        let mut sn_7631: Arr<f64> = <Arr<f64>>::u();
        let mut nt_7632: f64 = f64::NAN;
        cs_7630 = (Arr::<Arr<f64>>::of(vec![Arr::of(vec![47.0, 116.0, 112.0]), Arr::of(vec![63.0, 144.0, 112.0]), Arr::of(vec![92.0, 176.0, 120.0]), Arr::of(vec![136.0, 204.0, 136.0])])).map(|b0_: Arr<f64>, b1_: i64| -> Arr<Arr<f64>> { let mut h_7633: Arr<f64> = b0_; let mut n_7634: i64 = b1_;         let mut c_7635: Arr<f64> = <Arr<f64>>::u();
        c_7635 = self.f_C_1(&h_7633);
        if tr(self.g_P_7154.d[9].get()) {
            c_7635 = self.f_mix_4(&c_7635, &Arr::of(vec![44.0, 108.0, 124.0]), (0.35 * self.g_P_7154.d[9].get()));;
        }
        return Arr::<Arr<f64>>::of(vec![self.f_lit_1134_2(&c_7635, [(0.6 + ((n_7634 as f64) * 0.12)), (0.05 + ((n_7634 as f64) * 0.3)), 0.1], f64::NAN), self.f_lit_1134_2(&c_7635, [(0.6 + ((n_7634 as f64) * 0.12)), 0.08, (0.05 + ((n_7634 as f64) * 0.3))], f64::NAN)]);
 });
        sn_7631 = self.f_lit_1134_3(self.g_MT_7128.at(9).d_.r().get(4), [0.95, 0.6, 0.6], f64::NAN);
        nt_7632 = self.g_HWT_7157.r().get(2);
        self.g_CY_7203.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut q_7636: [f64; 4] = b0_; let mut n_7637: i64 = b1_;         let mut h_7638: f64 = f64::NAN;
        let mut j_7639: i64 = 0;
        let mut i_7640: i64 = 0;
        let mut w_7641: f64 = f64::NAN;
        let mut bd_7642: f64 = f64::NAN;
        let mut l_7643: i64 = 0;
        let mut r_7644: i64 = 0;
        let mut x_7645: f64 = f64::NAN;
        let mut u_7646: f64 = f64::NAN;
        let mut c_7647: Arr<f64> = <Arr<f64>>::u();
        let mut a_7648: f64 = f64::NAN;
        let mut b_7649: i64 = 0;
        h_7638 = q_7636[2];
        bd_7642 = ((self.g_P_7154.d[0].get() * (1.6 + (3.4 * self.f_gust_1129(&k_7628, (q_7636[0] + 8.0))))) + (0.35 * m::sin(((k_7628.t_.get() * 0.9) + (n_7637 as f64)))));
        j_7639 = 0;;
        'l1: while ((j_7639 as f64) < h_7638) {
            u_7646 = ((j_7639 as f64) / h_7638);;
            w_7641 = ((2.5 * m::pow(m::min(1.0, (u_7646 * 1.9)), 0.8)) * (if (u_7646 > 0.88) { 0.75 } else { 1.0 }));;
            x_7645 = (q_7636[0] - (bd_7642 * m::pow((1.0 - u_7646), 1.6)));;
            l_7643 = i64f(m::round(((x_7645 - w_7641) - ((self.f_hsh_615_1((((j_7639 as f64) * 3.1) + q_7636[3])) - 0.5) * 1.3))));;
            r_7644 = i64f(m::round(((x_7645 + w_7641) + ((self.f_hsh_615_1((((j_7639 as f64) * 5.3) + q_7636[3])) - 0.5) * 1.3))));;
            if (r_7644 < l_7643) {
                r_7644 = l_7643;;
            }
            i_7640 = l_7643;;
            'l2: while (i_7640 <= r_7644) {
                a_7648 = (if (r_7644 == l_7643) { 0.5 } else { (((i_7640 - l_7643) as f64) / ((r_7644 - l_7643) as f64)) });;
                a_7648 = (a_7648 + ((self.f_hsh_615_1(((((i_7640 as f64) * 2.7) + (((i32i(j_7639) >> (1 & 31)) as f64) * 4.1)) + q_7636[3])) - 0.5) * 0.45));;
                b_7649 = (if (nt_7632 > 0.5) { self.f_clamp_2_1(i64f(m::floor((a_7648 * 3.4))), 0, 3) } else { self.f_clamp_2_1(i64f(m::floor(((1.0 - a_7648) * 3.4))), 0, 3) });;
                c_7647 = cs_7630.at(b_7649).get((if (nt_7632 > 0.5) { 1 } else { 0 }));;
                if (((self.g_HWT_7157.r().get(0) < 1.0) && (nt_7632 > 0.0)) && (nt_7632 < 1.0)) {
                    c_7647 = self.f_mix_4(&(cs_7630.clone().get(self.f_clamp_2_1(i64f(m::floor(((1.0 - a_7648) * 3.4))), 0, 3))).get(0), &(cs_7630.clone().get(self.f_clamp_2_1(i64f(m::floor((a_7648 * 3.4))), 0, 3))).get(1), nt_7632);;
                }
                if (((m::max(self.g_P_7154.d[7].get(), (self.g_P_7154.d[18].get() * 0.45)) * 0.62) > self.f_hsh_615_1(((((i_7640 as f64) * 1.3) + (((i32i(j_7639) >> (1 & 31)) as f64) * 7.7)) + (n_7637 as f64)))) && (a_7648 < 0.8)) {
                    c_7647 = sn_7631.clone();;
                }
                self.f_px_20_2(i_7640, ((q_7636[1] - h_7638) + (j_7639 as f64)), &c_7647, f64::NAN);
                i_7640 = i_7640 + 1;
            }
            j_7639 = j_7639 + 1;
        }
 });
    }

    fn f_torn_1137(&self, cx_7406: f64, cy_7407: f64, r_7408: f64, c_7409: &Arr<f64>, a_7410: f64, sd_7411: i64) {
        let mut x_7412: i64 = 0;
        let mut y_7413: i64 = 0;
        let mut d_7414: f64 = f64::NAN;
        let mut ox_7415: f64 = f64::NAN;
        let mut oy_7416: f64 = f64::NAN;
        let mut R_7417: f64 = f64::NAN;
        let mut x0_7418: i64 = 0;
        let mut x1_7419: f64 = f64::NAN;
        let mut y1_7420: f64 = f64::NAN;
        if (a_7410 < 0.05) {
            return;
        }
        ox_7415 = ((cx_7406 * 3.0) - ((sd_7411 * 37) as f64));
        oy_7416 = ((cy_7407 * 3.0) - ((sd_7411 * 61) as f64));
        R_7417 = (r_7408 * 1.3);
        x0_7418 = 0.max(i64f(m::floor((cx_7406 - R_7417))));
        x1_7419 = m::min(((128 - 1) as f64), (cx_7406 + R_7417));
        y1_7420 = m::min(((64 - 1) as f64), (cy_7407 + R_7417));
        y_7413 = 0.max(i64f(m::floor((cy_7407 - R_7417))));;
        'l1: while ((y_7413 as f64) <= y1_7420) {
            x_7412 = x0_7418;;
            'l2: while ((x_7412 as f64) <= x1_7419) {
                d_7414 = (((((((x_7412 as f64) - cx_7406) * ((x_7412 as f64) - cx_7406)) + ((((y_7413 as f64) - cy_7407) * ((y_7413 as f64) - cy_7407)) * 1.3)) / r_7408) / r_7408) + ((self.f_sm__1136_0(&self.g_G_7136.r().nb_.get(), (((x_7412 * 5) as f64) - ox_7415), (((y_7413 * 5) as f64) - oy_7416)) - 0.5) * 3.0));;
                if (d_7414 < 0.9) {
                    self.f_bl3_618_0((((y_7413 * 128) + x_7412) * 3), &c_7409, (a_7410 * m::min(1.0, ((0.9 - d_7414) * 1.6))));
                }
                x_7412 = x_7412 + 1;
            }
            y_7413 = y_7413 + 1;
        }
    }

    fn f_smoke_1168(&self, k_7681: &R<S8>, s_7682: &R<S5>) {
        let mut i_7683: i64 = 0;
        let mut p_7684: f64 = f64::NAN;
        let mut b_7685: f64 = f64::NAN;
        let mut c_7686: Arr<f64> = <Arr<f64>>::u();
        let mut u_7687: f64 = f64::NAN;
        let mut big_7688: f64 = f64::NAN;
        let mut n_7689: f64 = f64::NAN;
        let mut i_2_10414: i64 = 0;
        let mut p_3_10416: f64 = f64::NAN;
        b_7685 = self.g_P_7154.d[0].get();
        c_7686 = self.f_mix_4(&self.g_CUR_7156.r().get(7), &Arr::of(vec![255.0, 250.0, 255.0]), ((0.45 * (1.0 - self.g_P_7154.d[3].get())) + 0.12));
        u_7687 = self.f_m1_619(k_7681.t_.get(), 14);
        big_7688 = (self.f_smooth01_150_2(u_7687, 0.5, 1.6) * (1.0 - self.f_smooth01_150_1(u_7687, 6, 9)));
        i_7683 = 0;;
        'l1: while (i_7683 < 5) {
            p_7684 = self.f_m1_619((((k_7681.t_.get() * 0.075) * (1.0 + b_7685)) + ((i_7683 as f64) / 5.0)), 1);;
            self.f_torn_1137(((83.5 + (m::sin((((i_7683 * 2) as f64) + (p_7684 * 4.0))) * (0.4 + p_7684))) - (m::pow(p_7684, 1.1) * (3.0 + (b_7685 * 40.0)))), (9.0 - ((p_7684 * 9.0) * (1.0 - (b_7685 * 0.6)))), (1.2 + (p_7684 * 1.8)), &c_7686, (((0.5 * (1.0 - p_7684)) * m::min(1.0, (p_7684 * 9.0))) * (1.0 - (0.5 * self.g_P_7154.d[25].get()))), i_7683);
            i_7683 = i_7683 + 1;
        }
        i_2_10414 = 0;;
        'l2: while (i_2_10414 < 7) {
            p_3_10416 = self.f_m1_619((((k_7681.t_.get() * 0.1) * (1.0 + (b_7685 * 0.8))) + ((i_2_10414 as f64) / 7.0)), 1);;
            n_7689 = (big_7688 * self.f_smooth01_150_3((u_7687 - (p_3_10416 * 5.0)), 0, 1.2));;
            self.f_torn_1137(((98.5 + (m::sin((((i_2_10414 as f64) * 1.7) + (p_3_10416 * 4.0))) * (0.5 + (p_3_10416 * 1.6)))) - (m::pow(p_3_10416, 1.2) * (9.0 + (b_7685 * 52.0)))), (16.5 - ((p_3_10416 * (11.0 + (3.0 * n_7689))) * (1.0 - (b_7685 * 0.55)))), (1.5 + (p_3_10416 * (2.6 + (2.4 * n_7689)))), &c_7686, (((((0.6 + (0.35 * n_7689)) * (1.0 - (0.5 * b_7685))) * (1.0 - (p_3_10416 * p_3_10416))) * m::min(1.0, (p_3_10416 * 9.0))) * (1.0 - (0.4 * self.g_P_7154.d[25].get()))), (i_2_10414 + 9));
            i_2_10414 = i_2_10414 + 1;
        }
    }

    fn f_bl3_618_2(&self, j_4057: f64, c_4058: [f64; 3], a_4059: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = j_4057; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_4058[0] - (l_g_fb_5.getif(j_4057) as f64)) * a_4059)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (j_4057 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_4058[1] - (l_g_fb_5.getif((j_4057 + 1.0)) as f64)) * a_4059)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (j_4057 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_4058[2] - (l_g_fb_5.getif((j_4057 + 2.0)) as f64)) * a_4059)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_pineShade_1167(&self, k_7671: &R<S8>) {
        let mut a_7672: f64 = f64::NAN;
        let mut i_7673: i64 = 0;
        let mut z_7674: f64 = f64::NAN;
        let mut x_7675: i64 = 0;
        let mut y_7676: i64 = 0;
        let mut u_7677: f64 = f64::NAN;
        let mut v_7678: f64 = f64::NAN;
        let mut cx_7679: f64 = f64::NAN;
        let mut o_7680: i64 = 0;
        let mut u_2_10411: f64 = f64::NAN;
        a_7672 = (self.f_clamp_2_0((((1.0 - (self.g_P_7154.d[11].get() * 1.2)) - self.g_P_7154.d[2].get()) - self.g_P_7154.d[10].get()), 0, 1) * (((0.42 * self.g_HWT_7157.r().get(0)) + (0.45 * self.g_HWT_7157.r().get(1))) + (0.4 * self.g_HWT_7157.r().get(2))));
        cx_7679 = ((((109.0 * self.g_HWT_7157.r().get(0)) + (124.0 * self.g_HWT_7157.r().get(1))) + (112.0 * self.g_HWT_7157.r().get(2))) - ((self.g_P_7154.d[0].get() * 2.0) * self.f_gust_1129(&k_7671, 112.0)));
        o_7680 = i64f(m::floor((k_7671.t_.get() * (4.0 + (9.0 * self.g_P_7154.d[0].get())))));
        if (a_7672 < 0.03) {
            return;
        }
        i_7673 = 0;;
        'l1: while (i_7673 < self.g_SHD_7152.r().len()) {
            z_7674 = self.g_SHD_7152.r().get(i_7673);;
            x_7675 = (i32f(z_7674) & i32i(127));;
            y_7676 = (i32f(z_7674) >> (7 & 31));;
            u_7677 = (((x_7675 as f64) - cx_7679) / 21.0);;
            v_7678 = (((y_7676 - 47) as f64) / 4.6);;
            u_2_10411 = (((u_7677 * u_7677) + (v_7678 * v_7678)) + ((self.g_G_7136.r().nb_.r().get((((i32i((y_7676 * 4)) & i32i(63)) * 256) + (i32i(((x_7675 * 7) + o_7680)) & i32i(255)))) - 0.5) * 2.6));;
            if (u_2_10411 < 0.9) {
                self.f_bl3_618_2((z_7674 * 3.0), [52.0, 40.0, 110.0], (a_7672 * (if (u_2_10411 > 0.7) { 0.5 } else { 1.0 })));
            }
            i_7673 = i_7673 + 1;
        }
    }

    fn f_mist_1171(&self, k_7705: &R<S8>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut F_7706: f64 = f64::NAN;
        let mut Z_7707: f64 = f64::NAN;
        let mut i_7708: i64 = 0;
        let mut j_7709: i64 = 0;
        let mut x_7710: i64 = 0;
        let mut y_7711: i64 = 0;
        let mut a_7712: f64 = f64::NAN;
        let mut c0_7713: f64 = f64::NAN;
        let mut c1_7714: f64 = f64::NAN;
        let mut c2_7715: f64 = f64::NAN;
        let mut o_7716: i64 = 0;
        let mut r1_7717: i64 = 0;
        let mut gz_7718: Ta<f32> = <Ta<f32>>::u();
        let mut fz_7719: Ta<f32> = <Ta<f32>>::u();
        let mut nb_7720: Ta<f32> = <Ta<f32>>::u();
        let mut lv_7721: f64 = f64::NAN;
        let mut a_2_10428: f64 = f64::NAN;
        F_7706 = self.g_P_7154.d[10].get();
        Z_7707 = (self.g_P_7154.d[26].get() * 0.7);
        if ((F_7706 + self.g_P_7154.d[26].get()) < 0.01) {
            return;
        }
        i_7708 = 0;
        j_7709 = 0;
        c0_7713 = self.g_CUR_7156.r().at(5).get(0);
        c1_7714 = self.g_CUR_7156.r().at(5).get(1);
        c2_7715 = self.g_CUR_7156.r().at(5).get(2);
        o_7716 = i64f(m::floor((k_7705.t_.get() * 2.2)));
        gz_7718 = self.g_G_7136.r().z_.get();
        fz_7719 = self.g_G_7136.r().fz_.get();
        nb_7720 = self.g_G_7136.r().nb_.get();
        lv_7721 = (0.1 * m::sin((k_7705.t_.get() * 0.42)));
        y_7711 = 0;;
        'l1: while (y_7711 < 64) {
            r1_7717 = i32i(i32i((i32i(((i32i(y_7711) >> (1 & 31)) + 20)) & i32i(63))) << (8 & 31));;
            x_7710 = 0;;
            'l2: while (x_7710 < 128) {
                'c2: {
                    a_7712 = ((gz_7718.get(i_7708) * Z_7707) + (F_7706 * ((((fz_7719.get(i_7708) * 1.22) - 0.38) + lv_7721) + (1.15 * (nb_7720.get((r1_7717 + (i32i((x_7710 + o_7716)) & i32i(255)))) - 0.2)))));;
                    if ((fz_7719.get(i_7708) == 1.0) && (a_7712 < (F_7706 * 0.93))) {
                        a_7712 = (F_7706 * 0.93);;
                    }
                    if (a_7712 < 0.06) {
                        break 'c2;
                    }
                    if (a_7712 > 0.93) {
                        a_7712 = 0.93;;
                    }
                    a_2_10428 = ((i64f(m::floor((a_7712 * 16.0))) as f64) / 16.0);;
                    { let t0 = j_7709; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c0_7713 - (l_g_fb_5.geti(j_7709) as f64)) * a_2_10428)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (j_7709 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c1_7714 - (l_g_fb_5.geti((j_7709 + 1)) as f64)) * a_2_10428)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (j_7709 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c2_7715 - (l_g_fb_5.geti((j_7709 + 2)) as f64)) * a_2_10428)); l_g_fb_5.set(t6, t8);  };
                }
                x_7710 = x_7710 + 1; i_7708 = i_7708 + 1; j_7709 = (j_7709 + 3);;
            }
            y_7711 = y_7711 + 1;
        }
    }

    fn f_puff_659_2(&self, cx_4311: f64, cy_4312: f64, r_4313: i64, col_4314: &Arr<f64>, a_4315: f64) {
        let mut x_4316: i64 = 0;
        let mut y_4317: i64 = 0;
        let mut d_4318: f64 = f64::NAN;
        let mut x0_4319: i64 = 0;
        let mut x1_4320: f64 = f64::NAN;
        let mut y1_4321: f64 = f64::NAN;
        let mut q_4322: f64 = f64::NAN;
        let mut col_2_9337: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9337 = self.f_C_1(&col_4314);;
        x0_4319 = 0.max(i64f(m::floor((cx_4311 - (r_4313 as f64)))));
        x1_4320 = m::min(((128 - 1) as f64), (cx_4311 + (r_4313 as f64)));
        y1_4321 = m::min(((64 - 1) as f64), (cy_4312 + (r_4313 as f64)));
        q_4322 = ((1.0 / (r_4313 as f64)) / (r_4313 as f64));
        y_4317 = 0.max(i64f(m::floor((cy_4312 - (r_4313 as f64)))));;
        'l1: while ((y_4317 as f64) <= y1_4321) {
            x_4316 = x0_4319;;
            'l2: while ((x_4316 as f64) <= x1_4320) {
                d_4318 = (((((x_4316 as f64) - cx_4311) * ((x_4316 as f64) - cx_4311)) + (((y_4317 as f64) - cy_4312) * ((y_4317 as f64) - cy_4312))) * q_4322);;
                if (d_4318 < 1.0) {
                    self.f_bl3_618_0((((y_4317 * 128) + x_4316) * 3), &col_2_9337, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
                }
                x_4316 = x_4316 + 1;
            }
            y_4317 = y_4317 + 1;
        }
    }

    fn f_shade__1165(&self, c_7650: &Arr<f64>, l_7651: [f64; 3]) -> Arr<f64> {
        return self.f_lit_1134_2(&self.f_C_1(&c_7650), { let t0 = l_7651; if t0.some() { t0 } else { [0.9, 0.5, 0.55] } }, f64::NAN);
    }

    fn f_puff_659_3(&self, cx_4311: i64, cy_4312: i64, r_4313: f64, col_4314: &Arr<f64>, a_4315: f64) {
        let mut x_4316: i64 = 0;
        let mut y_4317: i64 = 0;
        let mut d_4318: f64 = f64::NAN;
        let mut x0_4319: i64 = 0;
        let mut x1_4320: f64 = f64::NAN;
        let mut y1_4321: f64 = f64::NAN;
        let mut q_4322: f64 = f64::NAN;
        let mut col_2_9337: Arr<f64> = <Arr<f64>>::u();
        if (a_4315 < 0.01) {
            return;
        }
        col_2_9337 = self.f_C_1(&col_4314);;
        x0_4319 = 0.max(i64f(m::floor(((cx_4311 as f64) - r_4313))));
        x1_4320 = m::min(((128 - 1) as f64), ((cx_4311 as f64) + r_4313));
        y1_4321 = m::min(((64 - 1) as f64), ((cy_4312 as f64) + r_4313));
        q_4322 = ((1.0 / r_4313) / r_4313);
        y_4317 = 0.max(i64f(m::floor(((cy_4312 as f64) - r_4313))));;
        'l1: while ((y_4317 as f64) <= y1_4321) {
            x_4316 = x0_4319;;
            'l2: while ((x_4316 as f64) <= x1_4320) {
                d_4318 = (((((x_4316 - cx_4311) * (x_4316 - cx_4311)) + ((y_4317 - cy_4312) * (y_4317 - cy_4312))) as f64) * q_4322);;
                if (d_4318 < 1.0) {
                    self.f_bl3_618_0((((y_4317 * 128) + x_4316) * 3), &col_2_9337, ((a_4315 * (1.0 - d_4318)) * (1.0 - d_4318)));
                }
                x_4316 = x_4316 + 1;
            }
            y_4317 = y_4317 + 1;
        }
    }

    fn f_windows_1169(&self, k_7692: &R<S8>, s_7693: &R<S5>) {
        let mut want_7694: i64 = 0;
        let mut sh_7695: i64 = 0;
        let mut i_7696: i64 = 0;
        let mut v_7697: f64 = f64::NAN;
        let mut z_7698: f64 = f64::NAN;
        let mut c_7699: Arr<f64> = <Arr<f64>>::u();
        let mut a_7700: f64 = f64::NAN;
        let mut e_7701: Arr<f64> = <Arr<f64>>::u();
        let mut y_7702: i64 = 0;
        let mut v_3_10419: f64 = f64::NAN;
        let mut v_4_10420: f64 = f64::NAN;
        let mut y_3_10423: i64 = 0;
        want_7694 = (if (((s_7693.hr_.get() > 0.0) || (s_7693.sc_.get() == Sym(130))) || (s_7693.sc_.get() == Sym(144))) { 1 } else { 0 });
        sh_7695 = (if (s_7693.sc_.get() == Sym(130)) { 1 } else { 0 });
        if (s_7693.wn_.get().is_nan()) {
            s_7693.wn_.set((want_7694 as f64));;
            s_7693.su_.set((sh_7695 as f64));;
        }
        {  let t0 = self.f_clamp_2_0((s_7693.wn_.get() + ((if (want_7694 != 0) { 0.11 } else { (-0.2) }) * k_7692.dt_.get())), 0, 1); s_7693.wn_.set(t0); };
        {  let t1 = self.f_clamp_2_0((s_7693.su_.get() + ((if (sh_7695 != 0) { 0.16 } else { (-0.16) }) * k_7692.dt_.get())), 0, 1); s_7693.su_.set(t1); };
        a_7700 = ((0.4 + (0.6 * self.g_P_7154.d[3].get())) * self.g_BR_7158.get());;
        i_7696 = 0;;
        'l1: while (i_7696 < 3) {
            v_7697 = self.f_clamp_2_0(((s_7693.wn_.get() * 5.0) - ((i_7696 as f64) * 1.6)), 0, 1);;
            if (i_7696 == 1) {
                v_7697 = (v_7697 * (1.0 - ((self.g_HWT_7157.r().get(2) * self.f_smooth01_150_3(self.f_m1_619(k_7692.t_.get(), 34), 15, 16.5)) * (1.0 - self.f_smooth01_150_3(self.f_m1_619(k_7692.t_.get(), 34), 30, 31.5)))));;
            }
            if (i_7696 == 0) {
                v_7697 = (v_7697 * (1.0 - (((self.g_HWT_7157.r().get(2) * ((self.f_smooth01_150_3(self.f_m1_619(k_7692.t_.get(), 34), 32, 33.5) + 1.0) - self.f_smooth01_150_3(self.f_m1_619(k_7692.t_.get(), 34), 13, 14.5))) * 0.999) * ((if ((self.f_m1_619(k_7692.t_.get(), 34) > 14.5) && (self.f_m1_619(k_7692.t_.get(), 34) < 32.0)) { 0 } else { 1 }) as f64))));;
            }
            z_7698 = self.f_clamp_2_0(((s_7693.su_.get() * 4.0) - (i_7696 as f64)), 0, 1);;
            if (v_7697 > 0.02) {
                self.f_puff_659_2((self.g_WIN_7149.at(i_7696)[0] + 1.0), (self.g_WIN_7149.at(i_7696)[1] + 1.0), 6, &Arr::of(vec![255.0, 168.0, 80.0]), (((0.45 * a_7700) * v_7697) * (1.0 - (z_7698 * 0.7))));
                y_7702 = 0;;
                'l2: while (y_7702 < 3) {
                    self.f_px_20_1(self.g_WIN_7149.at(i_7696)[0], (self.g_WIN_7149.at(i_7696)[1] + (y_7702 as f64)), &(if (y_7702 < 1) { Arr::of(vec![255.0, 240.0, 176.0]) } else { Arr::of(vec![255.0, 208.0, 112.0]) }), v_7697);
                    self.f_px_20_1((self.g_WIN_7149.at(i_7696)[0] + 1.0), (self.g_WIN_7149.at(i_7696)[1] + (y_7702 as f64)), &(if (y_7702 < 1) { Arr::of(vec![255.0, 228.0, 156.0]) } else { Arr::of(vec![255.0, 196.0, 96.0]) }), v_7697);
                    y_7702 = y_7702 + 1;
                }
            }
            if (z_7698 > 0.3) {
                c_7699 = self.f_shade__1165(&Arr::of(vec![92.0, 148.0, 220.0]), [0.9, 0.6, 0.6]);;
                e_7701 = self.f_shade__1165(&Arr::of(vec![68.0, 120.0, 196.0]), [0.85, 0.5, 0.55]);;
                y_3_10423 = 0;;
                'l3: while (y_3_10423 < 3) {
                    self.f_px_20_1(self.g_WIN_7149.at(i_7696)[0], (self.g_WIN_7149.at(i_7696)[1] + (y_3_10423 as f64)), &(if ((i32i(y_3_10423) & i32i(1)) != 0) { self.f_mix_4(&c_7699, &Arr::of(vec![255.0, 196.0, 96.0]), (0.35 * v_7697)) } else { c_7699.clone() }), f64::NAN);
                    if (z_7698 > 0.65) {
                        self.f_px_20_1((self.g_WIN_7149.at(i_7696)[0] + 1.0), (self.g_WIN_7149.at(i_7696)[1] + (y_3_10423 as f64)), &(if ((i32i(y_3_10423) & i32i(1)) != 0) { self.f_mix_4(&e_7701, &Arr::of(vec![255.0, 196.0, 96.0]), (0.35 * v_7697)) } else { e_7701.clone() }), f64::NAN);
                    }
                    y_3_10423 = y_3_10423 + 1;
                }
            }
            i_7696 = i_7696 + 1;
        }
        v_3_10419 = ((0.8 + (0.12 * m::sin((k_7692.t_.get() * 3.1)))) + (0.08 * m::sin((k_7692.t_.get() * 5.3))));;
        self.f_px_20_0(94, 35, &Arr::of(vec![255.0, 176.0, 64.0]), 0.95);
        self.f_px_20_0(95, 35, &Arr::of(vec![255.0, 224.0, 128.0]), v_3_10419);
        self.f_px_20_0(93, 35, &Arr::of(vec![255.0, 124.0, 60.0]), (0.6 * v_3_10419));
        self.f_puff_659_3(95, 33, (5.0 + (4.0 * self.g_P_7154.d[3].get())), &Arr::of(vec![255.0, 148.0, 64.0]), ((0.14 + (0.42 * self.g_P_7154.d[3].get())) * v_3_10419));
        if (self.g_P_7154.d[3].get() > 0.02) {
            self.f_puff_659_0(96, 38, 9, &Arr::of(vec![255.0, 168.0, 80.0]), ((0.3 * self.g_P_7154.d[3].get()) * v_3_10419));
        }
        if ((self.g_P_7154.d[10].get() > 0.05) && (self.g_P_7154.d[3].get() > 0.05)) {
            self.f_puff_659_0(79, 24, 15, &Arr::of(vec![255.0, 184.0, 112.0]), (((0.4 * a_7700) * self.g_P_7154.d[10].get()) * self.g_P_7154.d[3].get()));
            self.f_puff_659_0(96, 32, 13, &Arr::of(vec![255.0, 184.0, 112.0]), (((0.45 * a_7700) * self.g_P_7154.d[10].get()) * self.g_P_7154.d[3].get()));
        }
        v_4_10420 = (((self.f_clamp_2_0(((s_7693.wn_.get() * 3.0) - 1.6), 0, 1) * self.g_P_7154.d[3].get()) * (1.0 - (0.8 * self.g_P_7154.d[10].get()))) * (1.0 - (0.5 * self.g_P_7154.d[26].get())));;
        if (v_4_10420 > 0.02) {
            (Arr::<[f64; 2]>::of(vec![[8.0, 25.0], [12.0, 23.0], [20.0, 22.0], [24.0, 24.0], [17.0, 25.0], [28.0, 26.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut q_7703: [f64; 2] = b0_; let mut n_7704: i64 = b1_;         self.f_px_20_1(q_7703[0], q_7703[1], &Arr::of(vec![255.0, 204.0, 120.0]), (v_4_10420 * (0.75 + (0.15 * m::sin((((n_7704 * 2) as f64) + (k_7692.t_.get() * 0.5)))))));
 });
        }
    }

    fn f_gutters_1179(&self, k_7791: &R<S8>, s_7792: &R<S5>) {
        let mut v_7793: f64 = f64::NAN;
        let mut i_7794: i64 = 0;
        let mut y_7795: i64 = 0;
        let mut c_7796: Arr<f64> = <Arr<f64>>::u();
        let mut t_7797: f64 = f64::NAN;
        let mut big_7798: f64 = f64::NAN;
        let mut c_3_10469: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_10470: f64 = f64::NAN;
        let mut y_3_10471: f64 = f64::NAN;
        let mut y_5_10473: f64 = f64::NAN;
        let mut i_2_10474: i64 = 0;
        let mut i_4_10476: i64 = 0;
        v_7793 = self.f_clamp_2_0(((self.g_P_7154.d[1].get() - 0.2) * 1.6), 0, 1);
        t_7797 = k_7791.t_.get();
        big_7798 = self.g_P_7154.d[4].get();
        if (v_7793 > 0.05) {
            c_7796 = self.f_shade__1165(&Arr::of(vec![228.0, 244.0, 255.0]), [0.95, 0.75, 0.8]);;
            y_7795 = 26;;
            'l1: while (y_7795 < 37) {
                if (self.f_wnoise_616_1(3, (((y_7795 as f64) - (t_7797 * 19.0)) * 0.4)) < (0.4 + (0.35 * v_7793))) {
                    self.f_px_20_0(104, y_7795, &c_7796, 0.9);
                    if ((big_7798 > 0.4) && (y_7795 > 27)) {
                        self.f_px_20_0(105, y_7795, &c_7796, 0.7);
                    }
                }
                y_7795 = y_7795 + 1;
            }
            if (self.f_wnoise_616_1(7, (t_7797 * 5.0)) > 0.35) {
                self.f_px_20_0(102, 36, &c_7796, 0.7);
                self.f_px_20_0(106, 36, &c_7796, 0.7);
            }
            i_7794 = 0;;
            'l2: while (i_7794 < 5) {
                y_2_10470 = (20.0 + (self.f_m1_619(((t_7797 * (0.9 + ((i_7794 as f64) * 0.13))) + ((i_7794 as f64) * 0.37)), 1) * 14.0));;
                if (self.f_hsh_615_1(((i_7794 as f64) * 3.1)) < v_7793) {
                    self.f_px_20_2(((73 + (i_7794 * 4)) - (if (i_7794 > 2) { 1 } else { 0 })), y_2_10470, &c_7796, 0.75);
                    if (big_7798 > 0.4) {
                        self.f_px_20_2(((73 + (i_7794 * 4)) - (if (i_7794 > 2) { 1 } else { 0 })), (y_2_10470 - 1.0), &c_7796, 0.6);
                    }
                }
                i_7794 = i_7794 + 1;
            }
            i_2_10474 = 0;;
            'l3: while (i_2_10474 < 2) {
                y_3_10471 = (34.0 + (self.f_m1_619(((t_7797 * 1.3) + ((i_2_10474 as f64) * 0.5)), 1) * 7.0));;
                self.f_px_20_2((100 + (i_2_10474 * 9)), y_3_10471, &c_7796, 0.8);
                i_2_10474 = i_2_10474 + 1;
            }
        }
        if (self.g_P_7154.d[18].get() > 0.4) {
            c_3_10469 = self.f_shade__1165(&Arr::of(vec![234.0, 246.0, 255.0]), [0.95, 0.75, 0.8]);;
            i_4_10476 = 0;;
            'l4: while (i_4_10476 < 6) {
                self.f_px_20_0((74 + (i_4_10476 * 3)), 20, &c_3_10469, f64::NAN);
                if ((i32i(i_4_10476) & i32i(1)) != 0) {
                    self.f_px_20_0((74 + (i_4_10476 * 3)), 21, &c_3_10469, 0.8);
                }
                y_5_10473 = (21.0 + (self.f_m1_619(((t_7797 * (0.6 + ((i_4_10476 as f64) * 0.11))) + ((i_4_10476 as f64) * 0.3)), 1) * 12.0));;
                self.f_px_20_2((74 + (i_4_10476 * 3)), y_5_10473, &c_3_10469, 0.85);
                i_4_10476 = i_4_10476 + 1;
            }
        }
    }

    fn f_whirl_1175(&self, k_7764: &R<S8>, s_7765: &R<S5>) {
        let mut w_7766: R<S14> = <R<S14>>::u();
        let mut ok_7767: f64 = f64::NAN;
        let mut i_7768: i64 = 0;
        let mut p_7769: f64 = f64::NAN;
        let mut h_7770: f64 = f64::NAN;
        let mut r_7771: f64 = f64::NAN;
        let mut x_7772: i64 = 0;
        let mut y_7773: f64 = f64::NAN;
        let mut c_7774: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut bx_7775: f64 = f64::NAN;
        let mut a_7776: f64 = f64::NAN;
        let mut n_7777: i64 = 0;
        let mut f_7778: bool = false;
        let mut i_3_10454: i64 = 0;
        let mut p_3_10456: f64 = f64::NAN;
        let mut r_2_10458: i64 = 0;
        w_7766 = { let t0 = s_7765.wh_.get(); if t0.some() { t0 } else { {  let t1 = R::new(S14 { on_: Cell::new(0.0), w_: Cell::new(4.001), x_: Cell::new(0.001), a_: Cell::new(0.001) }); s_7765.wh_.set(t1.clone()); t1 } } };
        ok_7767 = { let t2 = ((s_7765.hr_.get() < 2.0) as i64 as f64); if tr(t2) { ({ let t3: f64 = 1.0; let t4: f64 = 1.0; let t5: f64 = 1.0; let t6: f64 = 1.0; R::new(S35 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6)], x: Default::default() }) }).dg(s_7765.sc_.get()) } else { t2 } };
        if !tr(w_7766.on_.get()) {
            {  let t7 = w_7766.w_.get(); let t8 = (t7 - k_7764.dt_.get()); w_7766.w_.set(t8);  };
            if (s_7765.first_.get() && tr(ok_7767)) {
                w_7766.w_.set(7.0);;
            }
            if ((!tr(ok_7767) || (w_7766.w_.get() > 0.0)) || (s_7765.ka_.get() < 7.0)) {
                return;
            }
            w_7766.on_.set(1.0);;
            w_7766.x_.set(136.0);;
            w_7766.a_.set(0.0);;
        }
        {  let t9 = w_7766.x_.get(); let t10 = (t9 - (k_7764.dt_.get() * (9.0 + (6.0 * self.g_P_7154.d[0].get())))); w_7766.x_.set(t10);  };
        {  let t11 = self.f_clamp_2_0((w_7766.a_.get() + ((if tr(ok_7767) { 0.5 } else { (-0.5) }) * k_7764.dt_.get())), 0, 1); w_7766.a_.set(t11); };
        if ((w_7766.x_.get() < -14.0) || (!tr(ok_7767) && (w_7766.a_.get() <= 0.0))) {
            w_7766.on_.set(0.0);;
            w_7766.w_.set(9.0);;
            return;
        }
        c_7774 = (Arr::<Arr<f64>>::of(vec![Arr::of(vec![224.0, 168.0, 252.0]), Arr::of(vec![240.0, 184.0, 252.0]), Arr::of(vec![232.0, 176.0, 255.0]), Arr::of(vec![160.0, 112.0, 232.0])])).map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut h_7779: Arr<f64> = b0_;         return self.f_shade__1165(&h_7779, [1.0, 1.0, 0.9]);
 });;
        let _ = c_7774.clone().push(self.f_shade__1165(&Arr::of(vec![64.0, 48.0, 160.0]), [0.5, 0.1, 0.1]));
        bx_7775 = w_7766.x_.get();;
        y_7773 = (50.0 + (2.5 * m::sin((w_7766.x_.get() * 0.045))));;
        n_7777 = 0;;
        'l1: while (n_7777 < 2) {
            i_7768 = 0;;
            'l2: while (i_7768 < 32) {
                'c2: {
                    if (self.f_hsh_615_1(((i_7768 as f64) * 7.7)) > w_7766.a_.get()) {
                        break 'c2;
                    }
                    p_7769 = self.f_m1_619((((i_7768 as f64) / 32.0) + (k_7764.t_.get() * 0.05)), 1);;
                    if ((p_7769 > 0.86) && ((i32i(i_7768) & i32i(1)) != 0)) {
                        break 'c2;
                    }
                    h_7770 = (m::pow(p_7769, 0.9) * 22.0);;
                    r_7771 = (1.0 + (p_7769 * 5.0));;
                    a_7776 = ((p_7769 * 13.0) - (k_7764.t_.get() * 3.0));;
                    x_7772 = i64f(m::round((((bx_7775 + (m::cos(a_7776) * r_7771)) + (h_7770 * 0.4)) + ((m::sin(((k_7764.t_.get() * 0.8) - (p_7769 * 2.5))) * 1.5) * p_7769))));;
                    r_2_10458 = i64f(m::round((((y_7773 - h_7770) + ((m::sin(a_7776) * r_7771) * 0.32)) + (((self.f_hsh_615_1(((i_7768 as f64) * 4.3)) - 0.5) * 1.5) * p_7769))));;
                    f_7778 = (m::sin(a_7776) > (-0.35));;
                    if !(n_7777 != 0) {
                        self.f_px_20_0((x_7772 + 1), (r_2_10458 + 1), &c_7774.get(4), (if f_7778 { 0.7 } else { 0.35 }));
                    } else {
                        self.f_px_20_0(x_7772, r_2_10458, &c_7774.get((if f_7778 { (i_7768 % 3) } else { 3 })), f64::NAN);
                        if ((p_7769 < 0.8) && (self.f_hsh_615_1(((i_7768 as f64) * 2.9)) > 0.2)) {
                            self.f_px_20_0((x_7772 + 1), r_2_10458, &c_7774.get((if f_7778 { ((i_7768 + 1) % 3) } else { 3 })), f64::NAN);
                        }
                    }
                }
                i_7768 = i_7768 + 1;
            }
            n_7777 = n_7777 + 1;
        }
        i_3_10454 = 0;;
        'l3: while (i_3_10454 < 4) {
            p_3_10456 = self.f_m1_619(((k_7764.t_.get() * 0.5) + ((i_3_10454 as f64) / 4.0)), 1);;
            self.f_px_20_0(i64f(m::round((bx_7775 + (((if ((i32i(i_3_10454) & i32i(1)) != 0) { 1 } else { (-1) }) as f64) * (6.0 - (p_3_10456 * 5.0)))))), i64f(m::round(((y_7773 + 1.0) - ((p_3_10456 * p_3_10456) * 2.0)))), &c_7774.get((i_3_10454 % 3)), w_7766.a_.get());
            i_3_10454 = i_3_10454 + 1;
        }
    }

    fn f_walled_1173(&self, x_7744: i64, y_7745: i64) -> bool {
        let mut m_7746: i64 = 0;
        m_7746 = (if ((((x_7744 < 0) || (x_7744 >= 128)) || (y_7745 < 0)) || (y_7745 >= 64)) { 0 } else { self.g_G_7136.r().m_.r().geti(((y_7745 * 128) + x_7744)) });
        return (((m_7746 > 2) && (m_7746 < 6)) || ((m_7746 > 10) && (m_7746 < 14)));
    }

    fn f_swallows_1174(&self, k_7747: &R<S8>, s_7748: &R<S5>) {
        let mut S__7749: R<S15> = <R<S15>>::u();
        let mut ok_7750: f64 = f64::NAN;
        let mut i_7751: i64 = 0;
        let mut q_7752: R<S36> = <R<S36>>::u();
        let mut x_7753: i64 = 0;
        let mut y_7754: i64 = 0;
        let mut R_7755: Arr<Sym> = <Arr<Sym>>::u();
        let mut c_7756: Arr<f64> = <Arr<f64>>::u();
        let mut d_7757: Arr<f64> = <Arr<f64>>::u();
        let mut l_7758: Arr<f64> = <Arr<f64>>::u();
        let mut f_7759: f64 = f64::NAN;
        let mut j_7760: i64 = 0;
        let mut z_7761: i64 = 0;
        let mut g_7762: i64 = 0;
        let mut p_7763: f64 = f64::NAN;
        let mut f_2_10448: f64 = f64::NAN;
        S__7749 = { let t0 = s_7748.sw__.get(); if t0.some() { t0 } else { {  let t1 = R::new(S15 { w_: Cell::new(0.001), on_: Cell::new(0.0), dir_: Cell::new(1.0), u_: Cell::new(0.001), n_: Cell::new(0.0) }); s_7748.sw__.set(t1.clone()); t1 } } };
        ok_7750 = { let t2 = ((s_7748.hr_.get() < 2.0) as i64 as f64); if tr(t2) { ({ let t3: f64 = 1.0; let t4: f64 = 1.0; let t5: f64 = 1.0; let t6: f64 = 1.0; let t7: f64 = 1.0; R::new(S37 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7)], x: Default::default() }) }).dg(s_7748.sc_.get()) } else { t2 } };
        g_7762 = 0;
        if !tr(S__7749.on_.get()) {
            {  let t8 = S__7749.w_.get(); let t9 = (t8 - k_7747.dt_.get()); S__7749.w_.set(t9);  };
            if (((tr(ok_7750) && (S__7749.w_.get() <= 0.0)) && (s_7748.ka_.get() > 6.0)) || (s_7748.first_.get() && tr(ok_7750))) {
                S__7749.on_.set(1.0);;
                S__7749.u_.set((if s_7748.first_.get() { 1.2 } else { 0.0 }));;
                {  let t10 = ((if ((i32f({  let t11 = S__7749.n_.get(); let n_ = t11 + 1.0; S__7749.n_.set(n_); t11 }) & i32i(1)) != 0) { (-1) } else { 1 }) as f64); S__7749.dir_.set(t10); };
            }
            if !tr(S__7749.on_.get()) {
                return;
            }
        }
        {  let t12 = S__7749.u_.get(); let t13 = (t12 + k_7747.dt_.get()); S__7749.u_.set(t13);  };
        c_7756 = self.f_C_1(&Arr::of(vec![12.0, 16.0, 48.0]));;
        d_7757 = self.f_C_1(&Arr::of(vec![28.0, 36.0, 84.0]));;
        l_7758 = self.f_shade__1165(&Arr::of(vec![255.0, 250.0, 244.0]), [1.0, 0.9, 0.7]);;
        i_7751 = 0;;
        'l1: while (i_7751 < 4) {
            'c1: {
                q_7752 = self.g_SWP_7215.get(i_7751);;
                p_7763 = (((S__7749.u_.get() - q_7752.d_.get()) * q_7752.v_.get()) - 8.0);;
                if (p_7763 < 140.0) {
                    g_7762 = 1;;
                }
                if ((p_7763 < -6.0) || (p_7763 > 138.0)) {
                    break 'c1;
                }
                x_7753 = i64f(m::round((if (S__7749.dir_.get() > 0.0) { p_7763 } else { (127.0 - p_7763) })));;
                y_7754 = i64f(m::round((q_7752.y_.get() + (q_7752.a_.get() * m::sin((((p_7763 * 0.05) * q_7752.f_.get()) + ((i_7751 * 2) as f64)))))));;
                f_7759 = self.f_m1_619(((S__7749.u_.get() * 1.1) + ((i_7751 as f64) * 0.4)), 1);;
                f_2_10448 = (if (f_7759 > 0.55) { 1.0 } else { vg(&([0.0, 1.0, 2.0, 1.0]), (i32i(i64f(m::floor(((S__7749.u_.get() * 7.0) + (i_7751 as f64))))) & i32i(3))) });;
                R_7755 = (if tr(q_7752.z_.get()) { self.g_SWF_7216.getf(f_2_10448) } else { self.g_SWS_7217.getf(f_2_10448) });;
                j_7760 = 0;;
                'l2: while (j_7760 < R_7755.len()) {
                    z_7761 = 0;;
                    'l3: while (z_7761 < self.st.len(R_7755.get(j_7760))) {
                        if ((self.st.char_at(R_7755.get(j_7760), (z_7761 as f64)) != Sym(48)) && !self.f_walled_1173((x_7753 + z_7761), (y_7754 + j_7760))) {
                            self.f_px_20_0((x_7753 + z_7761), (y_7754 + j_7760), &(if (self.st.char_at(R_7755.get(j_7760), (z_7761 as f64)) == Sym(110)) { l_7758.clone() } else { (if (self.st.char_at(R_7755.get(j_7760), (z_7761 as f64)) == Sym(121)) { d_7757.clone() } else { c_7756.clone() }) }), f64::NAN);
                        }
                        z_7761 = z_7761 + 1;
                    }
                    j_7760 = j_7760 + 1;
                }
                if (tr(q_7752.z_.get()) && !self.f_walled_1173((x_7753 + (if (S__7749.dir_.get() > 0.0) { 0 } else { 6 })), (y_7754 + 2))) {
                    self.f_px_20_0((x_7753 + (if (S__7749.dir_.get() > 0.0) { 0 } else { 6 })), (y_7754 + 2), &c_7756, f64::NAN);
                }
            }
            i_7751 = i_7751 + 1;
        }
        if !(g_7762 != 0) {
            S__7749.on_.set(0.0);;
            S__7749.w_.set(5.5);;
        }
    }

    fn f_slide_1180(&self, k_7799: &R<S8>, s_7800: &R<S5>) {
        let mut T_7801: i64 = 0;
        let mut u_7802: f64 = f64::NAN;
        let mut p_7803: bool = false;
        let mut r_7804: bool = false;
        let mut i_7805: i64 = 0;
        let mut x_7806: f64 = f64::NAN;
        let mut y_7807: f64 = f64::NAN;
        let mut c_7808: Arr<f64> = <Arr<f64>>::u();
        let mut x0_7809: i64 = 0;
        let mut y0_7810: i64 = 0;
        let mut y1_7811: i64 = 0;
        let mut h_7812: f64 = f64::NAN;
        let mut h_2_10477: f64 = f64::NAN;
        T_7801 = 12;
        u_7802 = (self.f_m1_619(k_7799.t_.get(), T_7801) - 5.0);
        p_7803 = (self.g_P_7154.d[7].get() > 0.75);
        r_7804 = (self.g_P_7154.d[18].get() > 0.6);
        {  let t0 = (if p_7803 { (if ((u_7802 > 0.0) && (u_7802 < 6.9)) { (self.f_smooth01_150_3(u_7802, 0, 0.35) * (1.0 - self.f_smooth01_150_3(u_7802, 3, 6.9))) } else { 0.0 }) } else { 0.0 }); s_7800.ld__.set(t0); };
        if (((!p_7803 && !r_7804) || (u_7802 < 0.0)) || (u_7802 > 2.6)) {
            return;
        }
        c_7808 = self.f_shade__1165(&(if p_7803 { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![212.0, 224.0, 236.0]) }), [0.98, 0.65, 0.75]);;
        x0_7809 = (if p_7803 { 107 } else { 81 });;
        y0_7810 = (if p_7803 { 20 } else { 19 });;
        y1_7811 = (if p_7803 { 44 } else { 35 });;
        i_7805 = 0;;
        'l1: while (i_7805 < 34) {
            'c1: {
                h_7812 = (u_7802 - (self.f_hsh_615_1(((i_7805 as f64) * 2.1)) * 0.35));;
                if (h_7812 < 0.0) {
                    break 'c1;
                }
                x_7806 = ((x0_7809 as f64) + ((self.f_hsh_615_1(((i_7805 as f64) * 3.3)) - 0.5) * ((if p_7803 { 5 } else { 11 }) as f64)));;
                y_7807 = ((y0_7810 as f64) + ((30.0 * h_7812) * h_7812));;
                if (y_7807 < ((y1_7811 as f64) - (self.f_hsh_615_0(i_7805) * 2.0))) {
                    self.f_px_20_1(x_7806, y_7807, &c_7808, f64::NAN);
                    self.f_px_20_1((x_7806 + 1.0), y_7807, &c_7808, 0.9);
                    if ((i32i(i_7805) & i32i(1)) != 0) {
                        self.f_px_20_1(x_7806, (y_7807 + 1.0), &c_7808, 0.9);
                    }
                } else {
                    h_2_10477 = (u_7802 - m::sqrt((((y1_7811 - y0_7810) as f64) / 30.0)));;
                    if ((h_2_10477 > 0.0) && (h_2_10477 < 1.5)) {
                        self.f_px_20_1((x_7806 + (((x_7806 - (x0_7809 as f64)) * h_2_10477) * 0.9)), ((y1_7811 as f64) - (m::sin((m::min(1.0, h_2_10477) * 3.141592653589793)) * (1.5 + (4.0 * self.f_hsh_615_0((i_7805 * 5)))))), &c_7808, (0.85 * (1.0 - (h_2_10477 / 1.5))));
                    }
                }
            }
            i_7805 = i_7805 + 1;
        }
    }

    fn f_lit_1134_4(&self, c_7380: &Arr<f64>, L_7381: f64, bo_7382: f64) -> Arr<f64> {
        let mut r_7383: Arr<f64> = <Arr<f64>>::u();
        let mut i_7384: i64 = 0;
        let mut j_7385: i64 = 0;
        let mut m_7386: f64 = f64::NAN;
        let mut w_7387: f64 = f64::NAN;
        let mut l_7388: f64 = f64::NAN;
        let mut u_7389: f64 = f64::NAN;
        let mut q_7390: f64 = f64::NAN;
        let mut j_3_10277: i64 = 0;
        r_7383 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7386 = (((c_7380.get(0) * 0.3) + (c_7380.get(1) * 0.55)) + (c_7380.get(2) * 0.15));
        i_7384 = 0;;
        'l1: while (i_7384 < 3) {
            'c1: {
                w_7387 = self.g_HWT_7157.r().get(i_7384);;
                if (w_7387 < 0.001) {
                    break 'c1;
                }
                l_7388 = L_7381;;
                q_7390 = (if (i_7384 != 0) { 0.76 } else { 0.97 });;
                j_7385 = 0;;
                'l2: while (j_7385 < 3) {
                    u_7389 = ((c_7380.get(j_7385) * q_7390) + (m_7386 * (1.0 - q_7390)));;
                    { let t0 = j_7385; let t1 = r_7383.get(t0); let t2 = (t1 + (((w_7387 * u_7389) * (((self.g_SK_7155.r().at(i_7384).at(3).get(j_7385) * (1.0 - l_7388)) * (if (i_7384 != 0) { { let t3 = bo_7382; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7155.r().at(i_7384).at(4).get(j_7385) * l_7388))) / 255.0)); r_7383.set(t0, t2);  };
                    j_7385 = j_7385 + 1;
                }
            }
            i_7384 = i_7384 + 1;
        }
        j_3_10277 = 0;;
        'l3: while (j_3_10277 < 3) {
            r_7383.set(j_3_10277, m::min(255.0, r_7383.get(j_3_10277)));;
            j_3_10277 = j_3_10277 + 1;
        }
        return r_7383.clone();
    }

    fn f_pine_1166(&self, k_7652: &R<S8>, s_7653: &R<S5>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7654: i64 = 0;
        let mut n_7655: f64 = f64::NAN;
        let mut q_7656: Arr<f64> = <Arr<f64>>::u();
        let mut c_7657: Arr<f64> = <Arr<f64>>::u();
        let mut x_7658: f64 = f64::NAN;
        let mut j_7659: f64 = f64::NAN;
        let mut w_7660: f64 = f64::NAN;
        let mut bd_7661: f64 = f64::NAN;
        let mut row_7662: f64 = f64::NAN;
        let mut dx_7663: i64 = 0;
        let mut A_7664: Ta<f32> = <Ta<f32>>::u();
        let mut sn_7665: f64 = f64::NAN;
        let mut snq_7666: f64 = f64::NAN;
        let mut o_7667: i64 = 0;
        let mut zf_7668: f64 = f64::NAN;
        let mut fl_7669: f64 = f64::NAN;
        let mut sd_7670: f64 = f64::NAN;
        let mut i_2_10395: i64 = 0;
        let mut n_3_10397: f64 = f64::NAN;
        let mut n_4_10398: f64 = f64::NAN;
        let mut c_2_10399: Arr<f64> = <Arr<f64>>::u();
        let mut c_4_10401: [f64; 3] = <[f64; 3]>::u();
        bd_7661 = ((self.g_P_7154.d[0].get() * (1.2 + (3.2 * self.f_gust_1129(&k_7652, 112.0)))) + (0.3 * m::sin((k_7652.t_.get() * 0.7))));
        row_7662 = -1.0;
        dx_7663 = 0;
        sn_7665 = m::max(m::max((self.g_P_7154.d[7].get() * 1.02), (self.g_P_7154.d[18].get() * 0.5)), (self.g_P_7154.d[19].get() * 0.42));
        o_7667 = i64f(m::floor((k_7652.t_.get() * (5.0 + (10.0 * self.g_P_7154.d[0].get())))));
        zf_7668 = m::min(0.5, ((self.g_P_7154.d[10].get() * (0.3 + (0.08 * m::sin((k_7652.t_.get() * 0.4))))) + (self.g_P_7154.d[26].get() * 0.12)));
        fl_7669 = m::min(1.0, self.g_P_7154.d[14].get());
        sd_7670 = s_7653.ld__.get();
        i_7654 = 0;;
        'l1: while (i_7654 < 5) {
            n_7655 = ((i_7654 as f64) / 4.0);;
            c_7657 = self.f_lit_1134_3(self.g_MT_7128.at(14).d_.r().get(i_7654), [(0.62 + (n_7655 * 0.36)), (0.06 + (n_7655 * 0.86)), (0.12 + (n_7655 * 0.8))], f64::NAN);;
            if tr(self.g_P_7154.d[9].get()) {
                c_7657 = self.f_mix_4(&c_7657, &self.f_lit_1134_4(&self.f_C_1(&Arr::of(vec![44.0, 108.0, 124.0])), 0.6, f64::NAN), (0.25 * self.g_P_7154.d[9].get()));;
            }
            if ((fl_7669 > 0.03) && (i_7654 > 3)) {
                c_7657 = self.f_mix_4(&c_7657, &Arr::of(vec![255.0, 244.0, 255.0]), (fl_7669 * 0.5));;
            }
            if (zf_7668 > 0.02) {
                c_7657 = self.f_mix_4(&c_7657, &self.g_CUR_7156.r().get(5), zf_7668);;
            }
            self.g_PC_7206.at(0).set((i_7654 * 3), c_7657.get(0));;
            self.g_PC_7206.at(0).set(((i_7654 * 3) + 1), c_7657.get(1));;
            self.g_PC_7206.at(0).set(((i_7654 * 3) + 2), c_7657.get(2));;
            c_2_10399 = self.f_lit_1134_3(self.g_MT_7128.at(16).d_.r().get(i_7654), [((0.62 + (n_7655 * 0.88)) - (n_7655 * 0.5)), (0.05 + n_7655), (0.1 + (n_7655 * 0.8))], f64::NAN);;
            if (zf_7668 > 0.02) {
                c_2_10399 = self.f_mix_4(&c_2_10399, &self.g_CUR_7156.r().get(5), zf_7668);;
            }
            self.g_PC_7206.at(1).set((i_7654 * 3), c_2_10399.get(0));;
            self.g_PC_7206.at(1).set(((i_7654 * 3) + 1), c_2_10399.get(1));;
            self.g_PC_7206.at(1).set(((i_7654 * 3) + 2), c_2_10399.get(2));;
            i_7654 = i_7654 + 1;
        }
        c_4_10401 = self.f_lit_1134_1(self.g_MT_7128.at((if (self.g_P_7154.d[18].get() > self.g_P_7154.d[7].get()) { 10 } else { 9 })).d_.r().get(4), [0.96, 0.62, 0.72], f64::NAN);;
        self.g_PSN_7207.set(0, c_4_10401[0]);;
        self.g_PSN_7207.set(1, c_4_10401[1]);;
        self.g_PSN_7207.set(2, c_4_10401[2]);;
        i_2_10395 = 0;;
        'l2: while (i_2_10395 < self.g_PN_7150.r().len()) {
            'c2: {
                q_7656 = self.g_PN_7150.r().get(i_2_10395);;
                if !same(q_7656.get(1), row_7662) {
                    row_7662 = q_7656.get(1);;
                    w_7660 = self.f_clamp_2_3(((45.0 - row_7662) / 32.0), 0, 1.2);;
                    dx_7663 = (-(i64f(m::round(((bd_7661 * m::pow(w_7660, 1.6)) + (if (row_7662 < 22.0) { ((self.g_P_7154.d[0].get() * 0.7) * m::sin(((k_7652.t_.get() * 5.0) + (row_7662 * 0.9)))) } else { 0.0 }))))));;
                }
                x_7658 = (q_7656.get(0) + (dx_7663 as f64));;
                if ((x_7658 < 0.0) || (x_7658 >= 128.0)) {
                    break 'c2;
                }
                j_7659 = (((row_7662 * 128.0) + x_7658) * 3.0);;
                if tr(q_7656.get(4)) {
                    A_7664 = self.g_PC_7206.get(1);;
                    n_3_10397 = (q_7656.get(2) * 3.0);;
                } else {
                    snq_7666 = sn_7665;;
                    if ((((sd_7670 > 0.0) && (q_7656.get(0) > 99.0)) && (q_7656.get(0) < 113.0)) && (row_7662 > 15.0)) {
                        snq_7666 = (snq_7666 - (sd_7670 * 0.8));;
                    }
                    if (q_7656.get(3) < snq_7666) {
                        l_g_fb_5.setf(j_7659, self.g_PSN_7207.get(0));;
                        l_g_fb_5.setf((j_7659 + 1.0), self.g_PSN_7207.get(1));;
                        l_g_fb_5.setf((j_7659 + 2.0), self.g_PSN_7207.get(2));;
                        break 'c2;
                    }
                    A_7664 = self.g_PC_7206.get(0);;
                    n_4_10398 = (q_7656.get(2) + ((if (self.g_G_7136.r().nb_.r().get((((i32f((row_7662 * 3.0)) & i32i(63)) * 256) + (i32f(((q_7656.get(0) * 6.0) + (o_7667 as f64))) & i32i(255)))) > 0.58) { 1 } else { 0 }) as f64));;
                    n_3_10397 = ((if (n_4_10398 > 4.0) { 4.0 } else { n_4_10398 }) * 3.0);;
                }
                l_g_fb_5.setf(j_7659, A_7664.getf(n_3_10397));;
                l_g_fb_5.setf((j_7659 + 1.0), A_7664.getf((n_3_10397 + 1.0)));;
                l_g_fb_5.setf((j_7659 + 2.0), A_7664.getf((n_3_10397 + 2.0)));;
            }
            i_2_10395 = i_2_10395 + 1;
        }
    }

    fn f_petals_1177(&self, k_7780: &R<S8>, s_7781: &R<S5>) {
        let mut L_7782: Arr<R<S16>> = <Arr<R<S16>>>::u();
        let mut i_7783: i64 = 0;
        let mut q_7784: R<S16> = <R<S16>>::u();
        let mut v_7785: f64 = f64::NAN;
        let mut c_7786: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut x_7787: i64 = 0;
        let mut y_7788: i64 = 0;
        let mut rd_7789: u16 = <u16>::u();
        let mut i_3_10464: i64 = 0;
        L_7782 = { let t0 = s_7781.pt__.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S16>>::of(vec![]); s_7781.pt__.set(t1.clone()); t1 } } };
        v_7785 = self.f_clamp_2_0(((self.g_P_7154.d[0].get() - 0.4) * 1.8), 0, 1);
        rd_7789 = 65014;
        if !(L_7782.len() != 0) {
            i_7783 = 0;;
            'l1: while (i_7783 < 40) {
                let _ = L_7782.clone().push({ let t2: f64 = (self.f_hsh_615_1(((i_7783 as f64) * 3.7)) * 140.0); let t3: f64 = (22.0 + (self.f_hsh_615_1(((i_7783 as f64) * 5.3)) * 42.0)); let t4: f64 = (34.0 + (self.f_hsh_615_0(i_7783) * 30.0)); let t5: bool = (self.f_hsh_615_1(((i_7783 as f64) * 2.9)) < v_7785); R::new(S16 { x_: Cell::new(t2), y_: Cell::new(t3), v_: Cell::new(t4), on_: Cell::new(t5) }) });
                i_7783 = i_7783 + 1;
            }
        }
        if ((v_7785 < 0.01) && !tr(s_7781.pa_.get())) {
            return;
        }
        s_7781.pa_.set(0.0);;
        c_7786 = (Arr::<Arr<f64>>::of(vec![Arr::of(vec![200.0, 156.0, 255.0]), Arr::of(vec![240.0, 200.0, 255.0]), Arr::of(vec![255.0, 240.0, 252.0])])).map(|b0_: Arr<f64>, b1_: i64| -> Arr<f64> { let mut h_7790: Arr<f64> = b0_;         return self.f_shade__1165(&h_7790, [1.0, 0.9, 0.8]);
 });;
        i_3_10464 = 0;;
        'l2: while (i_3_10464 < 40) {
            'c2: {
                q_7784 = L_7782.get(i_3_10464);;
                {  let t6 = q_7784.x_.get(); let t7 = (t6 - ((q_7784.v_.get() * k_7780.dt_.get()) * (0.6 + (0.8 * self.g_P_7154.d[0].get())))); q_7784.x_.set(t7);  };
                if (q_7784.x_.get() < -4.0) {
                    {  let t8 = (130.0 + (self.call0(rd_7789, f64::NAN, f64::NAN) * 24.0)); q_7784.x_.set(t8); };
                    {  let t9 = (20.0 + (m::pow(self.call0(rd_7789, f64::NAN, f64::NAN), 0.7) * 42.0)); q_7784.y_.set(t9); };
                    {  let t10 = (self.call0(rd_7789, f64::NAN, f64::NAN) < v_7785); q_7784.on_.set(t10); };
                }
                if !q_7784.on_.get() {
                    break 'c2;
                }
                s_7781.pa_.set(1.0);;
                x_7787 = i64f(m::floor(q_7784.x_.get()));;
                y_7788 = i64f(m::floor((q_7784.y_.get() + (2.4 * m::sin(((q_7784.x_.get() * 0.09) + (i_3_10464 as f64)))))));;
                self.f_px_20_0(x_7787, y_7788, &c_7786.get((i_3_10464 % 3)), 0.95);
                self.f_px_20_0((x_7787 + 1), y_7788, &c_7786.get((i_3_10464 % 3)), 0.6);
                if ((i_3_10464 % 4) == 0) {
                    self.f_px_20_0(x_7787, (y_7788 + 1), &c_7786.get((i_3_10464 % 3)), 0.8);
                }
            }
            i_3_10464 = i_3_10464 + 1;
        }
    }

    fn f_spikes_1172(&self, k_7722: &R<S8>, s_7723: &R<S5>) {
        let mut i_7724: i64 = 0;
        let mut j_7725: i64 = 0;
        let mut q_7726: [f64; 4] = <[f64; 4]>::u();
        let mut h_7727: f64 = f64::NAN;
        let mut x_7728: i64 = 0;
        let mut y_7729: i64 = 0;
        let mut u_7730: f64 = f64::NAN;
        let mut b_7732: f64 = f64::NAN;
        let mut c_7733: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut g_7734: Arr<f64> = <Arr<f64>>::u();
        let mut l_7735: f64 = f64::NAN;
        let mut n_7736: i64 = 0;
        let mut sn_7737: f64 = f64::NAN;
        let mut sc_7738: Arr<f64> = <Arr<f64>>::u();
        let mut fl_7739: f64 = f64::NAN;
        let mut gg_7740: f64 = f64::NAN;
        let mut dk_7741: Arr<f64> = <Arr<f64>>::u();
        let mut a_7742: Arr<f64> = <Arr<f64>>::u();
        let mut f_7743: f64 = f64::NAN;
        let mut i_2_10430: i64 = 0;
        let mut l_3_10432: f64 = f64::NAN;
        let mut a_3_10434: bool = false;
        c_7733 = Arr::<Arr<f64>>::of(vec![]);
        sn_7737 = m::max(m::max(self.g_P_7154.d[7].get(), (self.g_P_7154.d[18].get() * 0.6)), (self.g_P_7154.d[19].get() * 0.5));
        fl_7739 = m::min(1.0, self.g_P_7154.d[14].get());
        i_7724 = 0;;
        'l1: while (i_7724 < 4) {
            l_7735 = ((i_7724 as f64) / 3.0);;
            a_7742 = self.f_lit_1134_3(self.f_blend4_1154(&self.g_LV_7129, (i_7724 + 1)), [(0.75 + (l_7735 * 0.25)), (0.05 + (l_7735 * 0.95)), (0.15 + (l_7735 * 0.85))], 1.2);;
            let _ = c_7733.clone().push((if ((fl_7739 > 0.03) && (i_7724 > 1)) { self.f_mix_4(&a_7742, &Arr::of(vec![255.0, 244.0, 255.0]), (fl_7739 * 0.6)) } else { a_7742.clone() }));
            i_7724 = i_7724 + 1;
        }
        dk_7741 = self.f_lit_1134_3(self.f_blend4_1154(&self.g_LV_7129, 0), [0.35, 0.02, 0.02], f64::NAN);;
        g_7734 = self.f_lit_1134_3(self.f_blend4_1154(&self.g_LF_7130, 2), [0.95, 0.55, 0.55], f64::NAN);;
        sc_7738 = self.f_lit_1134_3(self.g_MT_7128.at(9).d_.r().get(4), [0.97, 0.7, 0.75], f64::NAN);;
        n_7736 = 0;;
        'l2: while (n_7736 < 2) {
            i_2_10430 = 0;;
            'l3: while (i_2_10430 < self.g_SPK_7213.len()) {
                q_7726 = self.g_SPK_7213.get(i_2_10430);;
                h_7727 = q_7726[1];;
                gg_7740 = self.f_gust_1129(&k_7722, (q_7726[0] + 6.0));;
                b_7732 = ((((self.g_P_7154.d[0].get() * (2.0 + (4.2 * gg_7740))) + ((1.6 * gg_7740) * self.g_P_7154.d[23].get())) + (m::sin(((k_7722.t_.get() * (0.9 + (0.13 * (q_7726[2] % 5.0)))) + q_7726[2])) * (0.8 + (self.g_P_7154.d[1].get() * 0.5)))) - (q_7726[3] * (1.0 + (self.g_P_7154.d[8].get() * 0.7))));;
                f_7743 = ((1.0 - ((0.25 * self.g_P_7154.d[0].get()) * gg_7740)) - (0.12 * self.g_P_7154.d[8].get()));;
                j_7725 = 0;;
                'l4: while ((j_7725 as f64) <= h_7727) {
                    'c4: {
                        u_7730 = ((j_7725 as f64) / h_7727);;
                        y_7729 = i64f(m::round((64.0 - ((j_7725 as f64) * f_7743))));;
                        x_7728 = i64f(m::round((q_7726[0] - ((b_7732 * u_7730) * u_7730))));;
                        l_3_10432 = (h_7727 - (j_7725 as f64));;
                        if (u_7730 < 0.36) {
                            if (n_7736 != 0) {
                                self.f_px_20_0(x_7728, y_7729, &g_7734, f64::NAN);
                            } else {
                                self.f_px_20_0((x_7728 + 1), y_7729, &dk_7741, f64::NAN);
                            }
                            break 'c4;
                        }
                        a_3_10434 = (((l_3_10432 % 3.0) == 2.0) && (l_3_10432 < (h_7727 * 0.6)));;
                        if !(n_7736 != 0) {
                            self.f_px_20_0((x_7728 - 2), y_7729, &dk_7741, f64::NAN);
                            self.f_px_20_0((x_7728 + 2), y_7729, &dk_7741, f64::NAN);
                            if (l_3_10432 == 0.0) {
                                self.f_px_20_0(x_7728, (y_7729 - 1), &dk_7741, f64::NAN);
                            }
                            break 'c4;
                        }
                        if ((sn_7737 > 0.1) && (((l_3_10432 < 2.0) && (sn_7737 > 0.3)) || ((((l_3_10432 % 3.0) == 0.0) && (u_7730 > 0.55)) && (self.f_hsh_615_1((((j_7725 * 3) as f64) + q_7726[2])) < sn_7737)))) {
                            self.f_px_20_0(x_7728, y_7729, &sc_7738, f64::NAN);
                            if tr(l_3_10432) {
                                self.f_px_20_0((x_7728 - 1), y_7729, &sc_7738, f64::NAN);
                            }
                            if (l_3_10432 > 1.0) {
                                self.f_px_20_0((x_7728 + 1), y_7729, &c_7733.get(1), f64::NAN);
                            }
                            break 'c4;
                        }
                        if (l_3_10432 < 1.0) {
                            self.f_px_20_0(x_7728, y_7729, &c_7733.get(3), f64::NAN);
                        } else {
                            if (l_3_10432 < 2.0) {
                                self.f_px_20_0(x_7728, y_7729, &c_7733.get(3), f64::NAN);
                                self.f_px_20_0((x_7728 + 1), y_7729, &c_7733.get(1), f64::NAN);
                            } else {
                                self.f_px_20_0((x_7728 - 1), y_7729, &(if a_3_10434 { c_7733.get(2) } else { c_7733.get(3) }), f64::NAN);
                                self.f_px_20_0(x_7728, y_7729, &(if a_3_10434 { c_7733.get(1) } else { c_7733.get(2) }), f64::NAN);
                                self.f_px_20_0((x_7728 + 1), y_7729, &(if a_3_10434 { dk_7741.clone() } else { c_7733.get(1) }), f64::NAN);
                            }
                        }
                    }
                    j_7725 = j_7725 + 1;
                }
                i_2_10430 = i_2_10430 + 1;
            }
            n_7736 = n_7736 + 1;
        }
    }

    fn f_lit_1134_5(&self, c_7380: [f64; 3], L_7381: f64, bo_7382: f64) -> Arr<f64> {
        let mut r_7383: Arr<f64> = <Arr<f64>>::u();
        let mut i_7384: i64 = 0;
        let mut j_7385: i64 = 0;
        let mut m_7386: f64 = f64::NAN;
        let mut w_7387: f64 = f64::NAN;
        let mut l_7388: f64 = f64::NAN;
        let mut u_7389: f64 = f64::NAN;
        let mut q_7390: f64 = f64::NAN;
        let mut j_3_10277: i64 = 0;
        r_7383 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        m_7386 = (((c_7380[0] * 0.3) + (c_7380[1] * 0.55)) + (c_7380[2] * 0.15));
        i_7384 = 0;;
        'l1: while (i_7384 < 3) {
            'c1: {
                w_7387 = self.g_HWT_7157.r().get(i_7384);;
                if (w_7387 < 0.001) {
                    break 'c1;
                }
                l_7388 = L_7381;;
                q_7390 = (if (i_7384 != 0) { 0.76 } else { 0.97 });;
                j_7385 = 0;;
                'l2: while (j_7385 < 3) {
                    u_7389 = ((vg(&c_7380, j_7385) * q_7390) + (m_7386 * (1.0 - q_7390)));;
                    { let t0 = j_7385; let t1 = r_7383.get(t0); let t2 = (t1 + (((w_7387 * u_7389) * (((self.g_SK_7155.r().at(i_7384).at(3).get(j_7385) * (1.0 - l_7388)) * (if (i_7384 != 0) { { let t3 = bo_7382; if tr(t3) { t3 } else { 1.0 } } } else { 1.0 })) + (self.g_SK_7155.r().at(i_7384).at(4).get(j_7385) * l_7388))) / 255.0)); r_7383.set(t0, t2);  };
                    j_7385 = j_7385 + 1;
                }
            }
            i_7384 = i_7384 + 1;
        }
        j_3_10277 = 0;;
        'l3: while (j_3_10277 < 3) {
            r_7383.set(j_3_10277, m::min(255.0, r_7383.get(j_3_10277)));;
            j_3_10277 = j_3_10277 + 1;
        }
        return r_7383.clone();
    }

    fn f_dry_1183_0(&self, x_7823: i64, y_7824: i64) -> bool {
        return false;
    }

    fn f_dry_1183_1(&self, x_7823: f64, y_7824: f64) -> bool {
        return false;
    }

    fn f_px_20_3(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7913: i64 = 0;
        let mut y_2_7914: i64 = 0;
        let mut c_2_7915: Arr<f64> = <Arr<f64>>::u();
        x_2_7913 = i64f(m::floor(x_367));;
        y_2_7914 = i64f(m::floor(y_368));;
        if (((((x_2_7913 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7913 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7914 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7914 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7915 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7914 * 128) + x_2_7913) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7915.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7915.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7915.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7915.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7915.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7915.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_falling_1184(&self, k_7825: &R<S8>, s_7826: &R<S5>) {
        let l_g_NN_7182 = self.g_NN_7182.sl();
        let mut i_7827: i64 = 0;
        let mut q_7828: R<S17> = <R<S17>>::u();
        let mut j_7829: i64 = 0;
        let mut a_7830: f64 = f64::NAN;
        let mut dt_7831: f64 = f64::NAN;
        let mut t_7832: f64 = f64::NAN;
        let mut R_7833: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut c_7834: Arr<f64> = <Arr<f64>>::u();
        let mut n_7835: f64 = f64::NAN;
        let mut sl_7836: f64 = f64::NAN;
        let mut Lh_7837: i64 = 0;
        let mut x_7838: i64 = 0;
        let mut y_7839: i64 = 0;
        let mut rn_7840: f64 = f64::NAN;
        let mut st_7841: f64 = f64::NAN;
        let mut hl_7842: f64 = f64::NAN;
        let mut fk_7843: f64 = f64::NAN;
        let mut big_7844: f64 = f64::NAN;
        let mut g_7845: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rd_7846: u16 = <u16>::u();
        let mut F_7847: Arr<R<S18>> = <Arr<R<S18>>>::u();
        let mut wc_7848: Arr<f64> = <Arr<f64>>::u();
        let mut sc__7849: Arr<f64> = <Arr<f64>>::u();
        let mut Q_7850: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut gg_7851: f64 = f64::NAN;
        let mut i_3_10483: i64 = 0;
        let mut i_4_10484: i64 = 0;
        let mut i_5_10485: i64 = 0;
        let mut i_6_10486: i64 = 0;
        let mut i_7_10487: i64 = 0;
        let mut i_8_10488: i64 = 0;
        let mut q_3_10490: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_10491: R<S18> = <R<S18>>::u();
        let mut q_5_10492: R<S19> = <R<S19>>::u();
        let mut a_3_10494: i64 = 0;
        let mut x_3_10496: i64 = 0;
        let mut x_4_10497: i64 = 0;
        let mut y_3_10499: i64 = 0;
        let mut y_4_10500: i64 = 0;
        dt_7831 = k_7825.dt_.get();
        t_7832 = k_7825.t_.get();
        R_7833 = { let t0 = s_7826.rn_.get(); if t0.some() { t0 } else { {  let t1 = Arr::<R<S17>>::of(vec![]); s_7826.rn_.set(t1.clone()); t1 } } };
        rn_7840 = self.f_clamp_2_0(((self.g_P_7154.d[1].get() - 0.12) * 1.15), 0, 1);
        st_7841 = self.f_clamp_2_0(((self.g_P_7154.d[27].get() - 0.25) * 1.35), 0, 1);
        hl_7842 = self.f_clamp_2_0(((self.g_P_7154.d[28].get() - 0.25) * 1.35), 0, 1);
        fk_7843 = self.f_clamp_2_0(((self.g_P_7154.d[29].get() - 0.25) * 1.35), 0, 1);
        big_7844 = s_7826.wt_.r().d[0].get();
        g_7845 = { let t2 = s_7826.rg_.get(); if t2.some() { t2 } else { {  let t3 = Arr::<Arr<f64>>::of(vec![]); s_7826.rg_.set(t3.clone()); t3 } } };
        rd_7846 = 65014;
        c_7834 = self.f_mix_4(&self.f_lit_1134_5([236.0, 246.0, 255.0], 0.95, f64::NAN), &Arr::of(vec![236.0, 246.0, 255.0]), 0.35);;
        if !(R_7833.len() != 0) {
            i_7827 = 0;;
            'l1: while (i_7827 < 130) {
                let _ = R_7833.clone().push({ let t4: f64 = (self.f_hsh_615_1(((i_7827 as f64) * 3.3)) * 170.0); let t5: f64 = (self.f_hsh_615_1(((i_7827 as f64) * 5.1)) * 70.0); let t6: f64 = (30.0 + (self.f_hsh_615_1(((i_7827 as f64) * 9.7)) * 34.0)); let t7: f64 = self.f_hsh_615_1(((i_7827 as f64) * 1.9)); let t8: bool = (self.f_hsh_615_1(((i_7827 as f64) * 1.9)) < rn_7840); let t9: f64 = ((i_7827 % 3) as f64); R::new(S17 { x_: Cell::new(t4), y_: Cell::new(t5), g_: Cell::new(t6), r_: Cell::new(t7), on_: Cell::new(t8), d_: Cell::new(t9) }) });
                i_7827 = i_7827 + 1;
            }
        }
        sl_7836 = ((-(self.g_P_7154.d[0].get())) * 0.62);;
        i_3_10483 = 0;;
        'l2: while (i_3_10483 < 130) {
            'c2: {
                q_7828 = R_7833.get(i_3_10483);;
                a_7830 = (((if tr(q_7828.d_.get()) { 58 } else { 44 }) as f64) * (0.9 + (q_7828.r_.get() * 0.2)));;
                {  let t10 = q_7828.y_.get(); let t11 = (t10 + (a_7830 * dt_7831)); q_7828.y_.set(t11);  };
                {  let t12 = q_7828.x_.get(); let t13 = (t12 + ((a_7830 * sl_7836) * dt_7831)); q_7828.x_.set(t13);  };
                if (q_7828.y_.get() > q_7828.g_.get()) {
                    x_7838 = i64f(m::floor(q_7828.x_.get()));;
                    y_7839 = i64f(m::floor(q_7828.g_.get()));;
                    if ((((q_7828.on_.get() && (x_7838 > 0)) && (x_7838 < 128)) && (y_7839 < 64)) && !self.f_dry_1183_0(x_7838, y_7839)) {
                        let _ = g_7845.push(Arr::<f64>::of(vec![(x_7838 as f64), (y_7839 as f64), 0.0]));
                    }
                    {  let t14 = (-4.0 - (self.call1(rd_7846, f64::NAN, f64::NAN) * 14.0)); q_7828.y_.set(t14); };
                    {  let t15 = (self.call1(rd_7846, f64::NAN, f64::NAN) * (128.0 - (64.0 * sl_7836))); q_7828.x_.set(t15); };
                    {  let t16 = (30.0 + (self.call1(rd_7846, f64::NAN, f64::NAN) * 34.0)); q_7828.g_.set(t16); };
                    {  let t17 = (self.call1(rd_7846, f64::NAN, f64::NAN) < rn_7840); q_7828.on_.set(t17); };
                }
                if !q_7828.on_.get() {
                    break 'c2;
                }
                Lh_7837 = i64f(m::round((((if tr(q_7828.d_.get()) { 4 } else { 2 }) as f64) + (big_7844 * 5.0))));;
                j_7829 = 0;;
                'l3: while (j_7829 < Lh_7837) {
                    x_3_10496 = i64f(m::floor((q_7828.x_.get() - ((j_7829 as f64) * sl_7836))));;
                    y_3_10499 = i64f(m::floor((q_7828.y_.get() - (j_7829 as f64))));;
                    if (((((x_3_10496 >= 0) && (x_3_10496 < 128)) && (y_3_10499 >= 0)) && (y_3_10499 < 64)) && !self.f_dry_1183_0(x_3_10496, y_3_10499)) {
                        self.f_bl3_618_0((((y_3_10499 * 128) + x_3_10496) * 3), &c_7834, ((if tr(q_7828.d_.get()) { 0.6 } else { 0.34 }) * (1.0 - (((j_7829 as f64) / (Lh_7837 as f64)) * 0.6))));
                    }
                    j_7829 = j_7829 + 1;
                }
            }
            i_3_10483 = i_3_10483 + 1;
        }
        if (g_7845.len() > 26) {
            let _ = g_7845.splice(0.0, ((g_7845.len() - 26) as f64), vec![]);
        }
        i_4_10484 = (g_7845.len() - 1);;
        'l4: while (i_4_10484 >= 0) {
            'c4: {
                q_3_10490 = g_7845.get(i_4_10484);;
                {  let t18 = q_3_10490.get(2); let t19 = (t18 + (dt_7831 * 1.8)); q_3_10490.set(2, t19);  };
                if (q_3_10490.get(2) >= 1.0) {
                    let _ = g_7845.splice((i_4_10484 as f64), 1.0, vec![]);
                    break 'c4;
                }
                if ((l_g_NN_7182.getif(((q_3_10490.get(1) * 128.0) + q_3_10490.get(0))) >= 40) && (l_g_NN_7182.getif(((q_3_10490.get(1) * 128.0) + q_3_10490.get(0))) < 45)) {
                    a_3_10494 = (1 + i64f(m::floor((q_3_10490.get(2) * 3.0))));;
                    self.f_px_20_1((q_3_10490.get(0) - (a_3_10494 as f64)), q_3_10490.get(1), &c_7834, (0.6 * (1.0 - q_3_10490.get(2))));
                    self.f_px_20_1((q_3_10490.get(0) + (a_3_10494 as f64)), q_3_10490.get(1), &c_7834, (0.6 * (1.0 - q_3_10490.get(2))));
                } else {
                    if ((q_3_10490.get(2) < 0.5) && (q_3_10490.get(1) > 42.0)) {
                        self.f_px_20_1((q_3_10490.get(0) - 1.0), (q_3_10490.get(1) - 1.0), &c_7834, 0.5);
                        self.f_px_20_1((q_3_10490.get(0) + 1.0), (q_3_10490.get(1) - 1.0), &c_7834, 0.5);
                    }
                }
            }
            i_4_10484 = i_4_10484 - 1;
        }
        F_7847 = { let t20 = s_7826.fk_.get(); if t20.some() { t20 } else { {  let t21 = Arr::<R<S18>>::of(vec![]); s_7826.fk_.set(t21.clone()); t21 } } };
        if !(F_7847.len() != 0) {
            i_5_10485 = 0;;
            'l5: while (i_5_10485 < 90) {
                let _ = F_7847.clone().push({ let t22: f64 = (self.f_hsh_615_1(((i_5_10485 as f64) * 4.1)) * 128.0); let t23: f64 = (self.f_hsh_615_1(((i_5_10485 as f64) * 6.3)) * 64.0); let t24: f64 = ((if (self.f_hsh_615_1(((i_5_10485 as f64) * 2.3)) < fk_7843) { 1 } else { (if ((i_5_10485 < 60) && (self.f_hsh_615_1(((i_5_10485 as f64) * 2.3)) < st_7841)) { 2 } else { 0 }) }) as f64); let t25: f64 = (5.5 + (self.f_hsh_615_0(i_5_10485) * 5.0)); let t26: bool = ((i_5_10485 % 3) == 0); R::new(S18 { x_: Cell::new(t22), y_: Cell::new(t23), on_: Cell::new(t24), v_: Cell::new(t25), b_: Cell::new(t26) }) });
                i_5_10485 = i_5_10485 + 1;
            }
        }
        wc_7848 = self.f_mix_4(&self.f_lit_1134_5([255.0, 255.0, 255.0], 0.95, f64::NAN), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        sc__7849 = self.f_mix_4(&wc_7848, &self.g_CUR_7156.r().get(5), 0.15);
        i_6_10486 = 0;;
        'l6: while (i_6_10486 < 90) {
            'c6: {
                q_4_10491 = F_7847.get(i_6_10486);;
                {  let t27 = q_4_10491.y_.get(); let t28 = (t27 + (dt_7831 * (if (q_4_10491.on_.get() == 2.0) { 30.0 } else { q_4_10491.v_.get() }))); q_4_10491.y_.set(t28);  };
                {  let t29 = q_4_10491.x_.get(); let t30 = (t29 - ((dt_7831 * (1.0 + (self.g_P_7154.d[0].get() * 26.0))) * ((if (q_4_10491.on_.get() == 2.0) { 3 } else { 1 }) as f64))); q_4_10491.x_.set(t30);  };
                if (q_4_10491.y_.get() > (if q_4_10491.b_.get() { 63.0 } else { (36.0 + (27.0 * self.f_hsh_615_0((i_6_10486 * 8)))) })) {
                    {  let t31 = (-2.0 - (self.call1(rd_7846, f64::NAN, f64::NAN) * 8.0)); q_4_10491.y_.set(t31); };
                    {  let t32 = ((self.call1(rd_7846, f64::NAN, f64::NAN) * 140.0) - 4.0); q_4_10491.x_.set(t32); };
                    n_7835 = self.call1(rd_7846, f64::NAN, f64::NAN);;
                    {  let t33 = ((if (n_7835 < fk_7843) { 1 } else { (if ((i_6_10486 < 60) && (self.call1(rd_7846, f64::NAN, f64::NAN) < st_7841)) { 2 } else { 0 }) }) as f64); q_4_10491.on_.set(t33); };
                }
                if !tr(q_4_10491.on_.get()) {
                    break 'c6;
                }
                x_4_10497 = i64f(m::floor((q_4_10491.x_.get() + (if (q_4_10491.on_.get() == 1.0) { (m::sin(((t_7832 * 0.8) + (i_6_10486 as f64))) * 2.0) } else { 0.0 }))));;
                y_4_10500 = i64f(m::floor(q_4_10491.y_.get()));;
                if (((x_4_10497 < 0) || (x_4_10497 >= 128)) || self.f_dry_1183_0(x_4_10497, y_4_10500)) {
                    break 'c6;
                }
                if (q_4_10491.on_.get() == 2.0) {
                    self.f_px_20_0(x_4_10497, y_4_10500, &sc__7849, 0.9);
                    self.f_px_20_0(x_4_10497, (y_4_10500 - 1), &sc__7849, 0.6);
                    if q_4_10491.b_.get() {
                        self.f_px_20_0((x_4_10497 + 1), y_4_10500, &sc__7849, 0.8);
                        self.f_px_20_0(x_4_10497, (y_4_10500 - 2), &sc__7849, 0.35);
                    }
                } else {
                    self.f_px_20_0(x_4_10497, y_4_10500, &wc_7848, 0.95);
                    if q_4_10491.b_.get() {
                        self.f_px_20_0((x_4_10497 + 1), y_4_10500, &wc_7848, 0.8);
                        self.f_px_20_0(x_4_10497, (y_4_10500 + 1), &wc_7848, 0.8);
                        self.f_px_20_0((x_4_10497 + 1), (y_4_10500 + 1), &wc_7848, 0.6);
                    }
                }
            }
            i_6_10486 = i_6_10486 + 1;
        }
        Q_7850 = { let t34 = s_7826.hb_.get(); if t34.some() { t34 } else { {  let t35 = Arr::<R<S19>>::of(vec![]); s_7826.hb_.set(t35.clone()); t35 } } };
        if !(Q_7850.len() != 0) {
            i_7_10487 = 0;;
            'l7: while (i_7_10487 < 46) {
                let _ = Q_7850.clone().push({ let t36: f64 = (self.f_hsh_615_1(((i_7_10487 as f64) * 4.7)) * 128.0); let t37: f64 = ((self.f_hsh_615_1(((i_7_10487 as f64) * 5.9)) * 60.0) - 4.0); let t38: f64 = (33.0 + (self.f_hsh_615_1(((i_7_10487 as f64) * 8.1)) * 30.0)); let t39: f64 = 58.0; let t40: f64 = 0.0; let t41: bool = (self.f_hsh_615_1(((i_7_10487 as f64) * 3.9)) < hl_7842); R::new(S19 { x_: Cell::new(t36), y_: Cell::new(t37), g_: Cell::new(t38), v_: Cell::new(t39), b_: Cell::new(t40), on_: Cell::new(t41), k_: Cell::new(f64::NAN) }) });
                i_7_10487 = i_7_10487 + 1;
            }
        }
        i_8_10488 = 0;;
        'l8: while (i_8_10488 < 46) {
            'c8: {
                q_5_10492 = Q_7850.get(i_8_10488);;
                gg_7851 = (if (((q_5_10492.x_.get() > 73.0) && (q_5_10492.x_.get() < 91.0)) && (q_5_10492.g_.get() < 36.0)) { 17.0 } else { q_5_10492.g_.get() });
                {  let t42 = q_5_10492.v_.get(); let t43 = (t42 + ((130.0 * dt_7831) * ((if tr(q_5_10492.b_.get()) { 1 } else { 0 }) as f64))); q_5_10492.v_.set(t43);  };
                {  let t44 = q_5_10492.y_.get(); let t45 = (t44 + (q_5_10492.v_.get() * dt_7831)); q_5_10492.y_.set(t45);  };
                {  let t46 = q_5_10492.x_.get(); let t47 = (t46 + (dt_7831 * (if tr(q_5_10492.b_.get()) { q_5_10492.k_.get() } else { -6.0 }))); q_5_10492.x_.set(t47);  };
                if ((q_5_10492.y_.get() >= gg_7851) && (q_5_10492.v_.get() > 0.0)) {
                    if (q_5_10492.b_.get() < 2.0) {
                        q_5_10492.y_.set(gg_7851);;
                        {  let t48 = q_5_10492.b_.get(); let n_ = t48 + 1.0; q_5_10492.b_.set(n_);  };
                        q_5_10492.v_.set(((if (q_5_10492.b_.get() == 1.0) { (-38) } else { (-20) }) as f64));;
                        {  let t49 = ((self.call1(rd_7846, f64::NAN, f64::NAN) - 0.5) * 26.0); q_5_10492.k_.set(t49); };
                    } else {
                        {  let t50 = (-3.0 - (self.call1(rd_7846, f64::NAN, f64::NAN) * 30.0)); q_5_10492.y_.set(t50); };
                        {  let t51 = (self.call1(rd_7846, f64::NAN, f64::NAN) * 128.0); q_5_10492.x_.set(t51); };
                        {  let t52 = (33.0 + (self.call1(rd_7846, f64::NAN, f64::NAN) * 30.0)); q_5_10492.g_.set(t52); };
                        q_5_10492.v_.set(58.0);;
                        q_5_10492.b_.set(0.0);;
                        {  let t53 = (self.call1(rd_7846, f64::NAN, f64::NAN) < hl_7842); q_5_10492.on_.set(t53); };
                    }
                }
                if (!q_5_10492.on_.get() || self.f_dry_1183_1(q_5_10492.x_.get(), q_5_10492.y_.get())) {
                    break 'c8;
                }
                self.f_px_20_3(q_5_10492.x_.get(), q_5_10492.y_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 1);
                if (q_5_10492.g_.get() > 44.0) {
                    self.f_px_20_3((q_5_10492.x_.get() + 1.0), q_5_10492.y_.get(), &wc_7848, 1);
                    self.f_px_20_3(q_5_10492.x_.get(), (q_5_10492.y_.get() + 1.0), &wc_7848, 1);
                    self.f_px_20_3((q_5_10492.x_.get() + 1.0), (q_5_10492.y_.get() + 1.0), &self.f_mix_4(&wc_7848, &Arr::of(vec![144.0, 176.0, 208.0]), 0.4), 1);
                }
            }
            i_8_10488 = i_8_10488 + 1;
        }
    }

    fn f_even_1182(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_7821: i64 = 0;
        let mut n_7822: i64 = 0;
        i_7821 = 0;
        n_7822 = (8192 * 3);
        'l1: while (i_7821 < n_7822) {
            l_g_fb_5.seti(i_7821, (i32i((i32i(l_g_fb_5.geti(i_7821)) & i32i(252))) | i32i(2)));;
            i_7821 = i_7821 + 1;
        }
    }

    fn f_anon_1185(&self, c_7852: &R<S6>, o_7853: &R<S0>) {
        let mut k_7854: R<S8> = <R<S8>>::u();
        let mut s_7855: R<S5> = <R<S5>>::u();
        let mut F_7856: R<S9> = <R<S9>>::u();
        k_7854 = self.f_wk_88(&c_7852, &o_7853);
        s_7855 = { let t0 = c_7852.st_.r().lvn_.get(); if t0.some() { t0 } else { { let t1 = c_7852.st_.get(); let t2 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(f64::NAN), by_: Cell::new(f64::NAN), wind_: Cell::new(f64::NAN), dr_: Cell::new(f64::NAN), sw_: Cell::new(f64::NAN), fl_: Cell::new(f64::NAN), p_: JC::new(<Arr<f64>>::u()), acc_: Cell::new(f64::NAN), rp_: JC::new(<Arr<f64>>::u()), sm_: JC::new(<Arr<f64>>::u()), smt_: Cell::new(f64::NAN), lx_: Cell::new(f64::NAN), ly_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), rot_: Cell::new(f64::NAN), cr_: Cell::new(f64::NAN), hot_: Cell::new(f64::NAN), tw_: Cell::new(f64::NAN), wt_: JC::new(<R<S11>>::u()), first_: Cell::new(false), hw_: JC::new(<Arr<f64>>::u()), g_: JC::new(<NMap<f64>>::u()), sc_: Cell::new(Sym(0)), hr_: Cell::new(f64::NAN), ka_: Cell::new(f64::NAN), kh_: Cell::new(f64::NAN), gt_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), dd_: Cell::new(f64::NAN), sd_: Cell::new(f64::NAN), ac_: JC::new(<R<S12>>::u()), lm_: Cell::new(f64::NAN), bow_: Cell::new(f64::NAN), ld__: Cell::new(f64::NAN), sfr_: JC::new(<R<S13>>::u()), dfa_: Cell::new(f64::NAN), bi_: Cell::new(f64::NAN), wn_: Cell::new(f64::NAN), su_: Cell::new(f64::NAN), wh_: JC::new(<R<S14>>::u()), sw__: JC::new(<R<S15>>::u()), pt__: JC::new(<Arr<R<S16>>>::u()), pa_: Cell::new(f64::NAN), rn_: JC::new(<Arr<R<S17>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), fk_: JC::new(<Arr<R<S18>>>::u()), hb_: JC::new(<Arr<R<S19>>>::u()) }); t1.lvn_.set(t2.clone()); t2 } } };
        if !self.g_G_7136.get().some() {
            self.f_build_1112();
        }
        k_7854.s_.set(s_7855.clone());;
        let _ = self.f_state_1131(&k_7854, &s_7855, &o_7853);
        self.g_P_7154.d[4].set((s_7855.wt_.r().d[0].get() + (s_7855.wt_.r().d[1].get() * 0.6)));;
        self.g_P_7154.d[5].set((s_7855.wt_.r().d[2].get() + ((0.5 * s_7855.wt_.r().d[3].get()) * 0.0)));;
        self.g_P_7154.d[6].set(((0.32 * (1.0 - self.g_P_7154.d[7].get())) * (1.0 - (0.6 * self.g_P_7154.d[8].get()))));;
        s_7855.ld__.set({ let t3 = s_7855.ld__.get(); if tr(t3) { t3 } else { 0.0 } });;
        self.g_WFLOOR_300.set((0.5 - (0.2 * m::max(self.g_P_7154.d[9].get(), (self.g_P_7154.d[10].get() * 0.3)))));;
        self.f_storm__1138(&k_7854, &s_7855);
        self.f_heaven_1139(&k_7854, &s_7855);
        self.f_star_1181(&k_7854, &s_7855);
        self.f_clouds_1142(&k_7854, &s_7855);
        F_7856 = self.f_flash_1145(&k_7854, (self.g_P_7154.d[12].get() + (self.g_P_7154.d[2].get() * 0.7)));;
        if (tr(s_7855.sfr_.r().on_.get()) && (s_7855.wt_.r().d[1].get() < 0.5)) {
            F_7856 = R::new(S9 { a_: Cell::new(s_7855.sfr_.r().flash_.get()), n_: Cell::new(((i32f(s_7855.sfr_.r().nb_.get()) | i32i(0)) as f64)), x_: Cell::new({ let t4 = s_7855.sfr_.r().fx_.get(); if tr(t4) { t4 } else { 40.0 } }), y_: Cell::new({ let t5 = s_7855.sfr_.r().fy_.get(); if tr(t5) { t5 } else { 8.0 } }) });;
        }
        self.g_P_7154.d[14].set(F_7856.a_.get());;
        if tr(s_7855.sfr_.r().on_.get()) {
            self.f_draw_610(&s_7855.sfr_.get(), &self.g_fb_5, 128.0, 64.0, &s_7855.hw_.get(), &Arr::<Arr<f64>>::of(vec![self.g_CUR_7156.r().get(0), self.g_CUR_7156.r().get(1), self.g_CUR_7156.r().get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (((self.g_P_7154.d[2].get() > 0.5) && (F_7856.a_.get() > 0.02)) && !tr(s_7855.sfr_.r().on_.get())) {
            self.f_puff_659_0(62, 6, 26, &Arr::of(vec![232.0, 228.0, 255.0]), (F_7856.a_.get() * 0.5));
            self.f_bolt_1147(&F_7856, 53, 8, 9);
        }
        self.f_land_1157(&k_7854, &s_7855);
        if (self.g_P_7154.d[14].get() > 0.02) {
            self.f_edges_1146(self.g_P_7154.d[14].get());
        }
        if !(s_7855.bow_.get().is_nan()) {
            {  let t6 = s_7855.bow_.get(); let t7 = (t6 + k_7854.dt_.get()); s_7855.bow_.set(t7);  };
            if (s_7855.bow_.get() > 80.0) {
                s_7855.bow_.set(f64::NAN);;
            }
        }
        {  let t8 = self.f_clamp_2_0(({ let t9 = s_7855.bi_.get(); if tr(t9) { t9 } else { 0.0 } } + (if ((s_7855.bow_.get() > 5.0) && (s_7855.hr_.get() == 0.0)) { (k_7854.dt_.get() / 7.0) } else { ((-k_7854.dt_.get()) / 12.0) })), 0, 1); s_7855.bi_.set(t8); };
        self.f_bow__1149(100, 44, 41, 6, ((self.f_smooth01_150_1(s_7855.bi_.get(), 0, 1) * s_7855.hw_.r().get(0)) * 0.45));
        self.f_lowcloud_1148(&k_7854, &s_7855);
        self.f_trees_1162(&k_7854, &s_7855);
        self.f_smoke_1168(&k_7854, &s_7855);
        self.f_pineShade_1167(&k_7854);
        self.f_mist_1171(&k_7854);
        self.f_windows_1169(&k_7854, &s_7855);
        self.f_gutters_1179(&k_7854, &s_7855);
        self.f_whirl_1175(&k_7854, &s_7855);
        self.f_swallows_1174(&k_7854, &s_7855);
        self.f_slide_1180(&k_7854, &s_7855);
        self.f_pine_1166(&k_7854, &s_7855);
        self.f_petals_1177(&k_7854, &s_7855);
        self.f_spikes_1172(&k_7854, &s_7855);
        self.f_falling_1184(&k_7854, &s_7855);
        self.f_even_1182();
        s_7855.first_.set(false);;
    }

    fn f___frame_1187(&self, op_7858: f64, t_7859: f64, dt_7860: f64, tod_7861: Sym, wx_7862: Sym, wind_7863: f64, page_7864: Sym, haze_7865: f64, lights_7866: bool, k_7867: f64, tt_7868: f64, p_7869: f64) {
        let mut o_7870: R<S0> = <R<S0>>::u();
        if (op_7858 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), lvn_: JC::new(<R<S5>>::u()) }));;
            return;
        }
        o_7870 = R::new(S0 { tod_: Cell::new(tod_7861), wx_: Cell::new(wx_7862), wind_: Cell::new(wind_7863), haze_: Cell::new(haze_7865), lights_: Cell::new(lights_7866), future_: Cell::new(wx_7862), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7864) });
        self.g___c_308.t_.set(t_7859);;
        self.g___c_308.dt_.set(dt_7860);;
        self.g_WFLOOR_300.set(1.0);;
        self.f_noClip_19();
        self.f_anon_1185(&self.g___c_308, &o_7870);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: f64, a1_: f64) -> f64 {
        match f_ {
            65014 => self.rng.next(),
            _ => undef_fn(f_),
        }
    }

    fn call1(&self, f_: u16, a0_: f64, a1_: f64) -> f64 {
        match f_ {
            65014 => self.rng.next(),
            _ => undef_fn(f_),
        }
    }
}
