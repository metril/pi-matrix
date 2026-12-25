// Converted from the JS world "terrarium" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("terrarium.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/052d90949a.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("sprout", 1100.0, 26.0).night(),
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
    d_: JC<R<S10>>,
    t0_: Cell<f64>,
    tt_: Cell<f64>,
    p_: Cell<f64>,
    dur_: Cell<f64>,
    skip_: Cell<bool>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { d_: Ld::ld(r), t0_: Ld::ld(r), tt_: Ld::ld(r), p_: Ld::ld(r), dur_: Ld::ld(r), skip_: Ld::ld(r) } } }
pub struct S2 {
    o_: JC<R<S0>>,
    tod_: Cell<Sym>,
    day_: Cell<bool>,
    dusk_: Cell<bool>,
    night_: Cell<bool>,
    wx_: Cell<Sym>,
    wind_: Cell<f64>,
    haze_: Cell<f64>,
    lights_: Cell<bool>,
    rain_: Cell<bool>,
    snow_: Cell<bool>,
    storm_: Cell<bool>,
    clear_: Cell<bool>,
    t_: Cell<f64>,
    dt_: Cell<f64>,
    wf_: Cell<f64>,
}
impl Ld for S2 { fn ld(r: &mut Rd) -> Self { let _ = &r; S2 { o_: Ld::ld(r), tod_: Ld::ld(r), day_: Ld::ld(r), dusk_: Ld::ld(r), night_: Ld::ld(r), wx_: Ld::ld(r), wind_: Ld::ld(r), haze_: Ld::ld(r), lights_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), clear_: Ld::ld(r), t_: Ld::ld(r), dt_: Ld::ld(r), wf_: Ld::ld(r) } } }
pub struct S3 {
    A_: JC<Ta<u8>>,
    H_: JC<Ta<u8>>,
    U_: JC<Ta<u8>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r) } } }
pub struct S4 {
    n_: Cell<Sym>,
    f_: Cell<f64>,
    c_: Cell<f64>,
    r_: JC<Arr<[f64; 4]>>,
    b_: Cell<Sym>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { n_: Ld::ld(r), f_: Ld::ld(r), c_: Ld::ld(r), r_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S5 {
    ev_: JC<R<S6>>,
    wk_: JC<R<S7>>,
    terr_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), terr_: Ld::ld(r) } } }
pub struct S6 {
    act_: JC<R<S1>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { act_: Ld::ld(r) } } }
pub struct S7 {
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
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), p_: Ld::ld(r), acc_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), smt_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sa_: Ld::ld(r), rot_: Ld::ld(r), cr_: Ld::ld(r), hot_: Ld::ld(r), tw_: Ld::ld(r) } } }
pub struct S8 {
    W_: JC<Arr<f64>>,
    ev_: Cell<f64>,
    nw_: Cell<f64>,
    ch_: Cell<f64>,
    L_: JC<R<S12>>,
    can_: Cell<f64>,
    P_: JC<Arr<R<S22>>>,
    sp_: JC<Arr<Arr<f64>>>,
    acc_: Cell<f64>,
    g_: Cell<f64>,
    fz_: Cell<f64>,
    wet_: Cell<f64>,
    rb_: Cell<f64>,
    ro_: Cell<f64>,
    ic_: Cell<f64>,
    bo_: Cell<f64>,
    bx_: Cell<f64>,
    lf_: JC<R<S23>>,
    seeds_: JC<Arr<R<S24>>>,
    sa_: Cell<f64>,
    plop_: Cell<f64>,
    uf_: Cell<f64>,
    W1_: JC<Arr<f64>>,
    sfr_: JC<R<S25>>,
    ug_: Cell<f64>,
    to_: JC<R<S14>>,
    tk_: JC<Arr<Arr<f64>>>,
    dc_: Cell<f64>,
    sn9_: JC<R<S13>>,
    fg_: JC<R<S15>>,
    gk_: JC<R<S16>>,
    ac_: JC<Arr<f64>>,
    lv_: JC<Arr<R<S26>>>,
    la9_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { W_: Ld::ld(r), ev_: Ld::ld(r), nw_: Ld::ld(r), ch_: Ld::ld(r), L_: Ld::ld(r), can_: Ld::ld(r), P_: Ld::ld(r), sp_: Ld::ld(r), acc_: Ld::ld(r), g_: Ld::ld(r), fz_: Ld::ld(r), wet_: Ld::ld(r), rb_: Ld::ld(r), ro_: Ld::ld(r), ic_: Ld::ld(r), bo_: Ld::ld(r), bx_: Ld::ld(r), lf_: Ld::ld(r), seeds_: Ld::ld(r), sa_: Ld::ld(r), plop_: Ld::ld(r), uf_: Ld::ld(r), W1_: Ld::ld(r), sfr_: Ld::ld(r), ug_: Ld::ld(r), to_: Ld::ld(r), tk_: Ld::ld(r), dc_: Ld::ld(r), sn9_: Ld::ld(r), fg_: Ld::ld(r), gk_: Ld::ld(r), ac_: Ld::ld(r), lv_: Ld::ld(r), la9_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S40>>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S10 {
    id_: Cell<Sym>,
    start_: Cell<u16>,
    draw_: Cell<u16>,
    end_: Cell<u16>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { id_: Ld::ld(r), start_: Ld::ld(r), draw_: Ld::ld(r), end_: Ld::ld(r) } } }
pub struct S11 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S12 {
    /// wi cl sc ra sl sn dk sb ss fl ha fo mi ve sh gr
    d: [Cell<f64>; 16],
    x: Extra<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S12: [Sym; 16] = [Sym(149), Sym(138), Sym(151), Sym(144), Sym(146), Sym(147), Sym(143), Sym(141), Sym(152), Sym(148), Sym(145), Sym(150), Sym(139), Sym(142), Sym(140), Sym(153)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 149 => Some(0), 138 => Some(1), 151 => Some(2), 144 => Some(3), 146 => Some(4), 147 => Some(5), 143 => Some(6), 141 => Some(7), 152 => Some(8), 148 => Some(9), 145 => Some(10), 150 => Some(11), 139 => Some(12), 142 => Some(13), 140 => Some(14), 153 => Some(15), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> f64 { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    x_: Cell<f64>,
    d_: Cell<f64>,
    tx_: Cell<f64>,
    r_: Cell<f64>,
    m_: Cell<f64>,
    w_: Cell<f64>,
    on_: Cell<bool>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { x_: Ld::ld(r), d_: Ld::ld(r), tx_: Ld::ld(r), r_: Ld::ld(r), m_: Ld::ld(r), w_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S14 {
    x_: Cell<f64>,
    d_: Cell<f64>,
    f_: Cell<f64>,
    tk_: Cell<f64>,
    m_: Cell<f64>,
    w_: Cell<f64>,
    tx_: Cell<f64>,
    sl_: Cell<f64>,
    nib_: Cell<f64>,
    up_: Cell<f64>,
    climb_: Cell<f64>,
    s0_: Cell<f64>,
    st_: Cell<f64>,
    lk_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { x_: Ld::ld(r), d_: Ld::ld(r), f_: Ld::ld(r), tk_: Ld::ld(r), m_: Ld::ld(r), w_: Ld::ld(r), tx_: Ld::ld(r), sl_: Ld::ld(r), nib_: Ld::ld(r), up_: Ld::ld(r), climb_: Ld::ld(r), s0_: Ld::ld(r), st_: Ld::ld(r), lk_: Ld::ld(r) } } }
pub struct S15 {
    at_: Cell<Sym>,
    to_: Cell<Sym>,
    j_: Cell<f64>,
    w_: Cell<f64>,
    d_: Cell<f64>,
    f_: Cell<f64>,
    ix_: Cell<f64>,
    th_: Cell<f64>,
    n_: Cell<f64>,
    ey_: Cell<f64>,
    jt_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { at_: Ld::ld(r), to_: Ld::ld(r), j_: Ld::ld(r), w_: Ld::ld(r), d_: Ld::ld(r), f_: Ld::ld(r), ix_: Ld::ld(r), th_: Ld::ld(r), n_: Ld::ld(r), ey_: Ld::ld(r), jt_: Ld::ld(r) } } }
pub struct S16 {
    x_: Cell<f64>,
    d_: Cell<f64>,
    dn_: Cell<f64>,
    m_: Cell<f64>,
    w_: Cell<f64>,
    n_: Cell<f64>,
    st_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { x_: Ld::ld(r), d_: Ld::ld(r), dn_: Ld::ld(r), m_: Ld::ld(r), w_: Ld::ld(r), n_: Ld::ld(r), st_: Ld::ld(r) } } }
pub struct S17 {
    /// E g p l m o
    d: [Cell<[f64; 3]>; 6],
    x: Extra<[f64; 3]>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 6] = [Sym(71), Sym(105), Sym(114), Sym(110), Sym(111), Sym(113)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 71 => Some(0), 105 => Some(1), 114 => Some(2), 110 => Some(3), 111 => Some(4), 113 => Some(5), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S7>>,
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
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S19 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S20 {
    /// day dusk night
    d: [JC<R<S19>>; 3],
    x: Extra<R<S19>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> R<S19> { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S19>) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S22 {
    k_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    h_: Cell<f64>,
    g_: Cell<f64>,
    b_: Cell<f64>,
    r_: Cell<f64>,
    sh_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { k_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), h_: Ld::ld(r), g_: Ld::ld(r), b_: Ld::ld(r), r_: Ld::ld(r), sh_: Ld::ld(r) } } }
pub struct S23 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    m_: Cell<f64>,
    p_: Cell<f64>,
    x0_: Cell<f64>,
    x1_: Cell<f64>,
    w_: Cell<f64>,
    xs_: Cell<f64>,
    bk_: Cell<bool>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), y_: Ld::ld(r), m_: Ld::ld(r), p_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), w_: Ld::ld(r), xs_: Ld::ld(r), bk_: Ld::ld(r) } } }
pub struct S24 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    r_: Cell<f64>,
    a_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S25 {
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
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S26 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    r_: Cell<f64>,
    a_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), a_: Ld::ld(r) } } }
pub struct S27 {
    ord: Ord_,
    /// cl mi sh sb ve dk ra ha sl sn fl wi fo sc ss gr
    d: [JC<Arr<f64>>; 16],
    x: Extra<Arr<f64>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 16] = [Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 139 => Some(1), 140 => Some(2), 141 => Some(3), 142 => Some(4), 143 => Some(5), 144 => Some(6), 145 => Some(7), 146 => Some(8), 147 => Some(9), 148 => Some(10), 149 => Some(11), 150 => Some(12), 151 => Some(13), 152 => Some(14), 153 => Some(15), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S28 {
    /// cl mi sh sb ve dk ra ha sl sn fl wi fo sc ss gr
    d: [Cell<[f64; 3]>; 16],
    x: Extra<[f64; 3]>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 16] = [Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 138 => Some(0), 139 => Some(1), 140 => Some(2), 141 => Some(3), 142 => Some(4), 143 => Some(5), 144 => Some(6), 145 => Some(7), 146 => Some(8), 147 => Some(9), 148 => Some(10), 149 => Some(11), 150 => Some(12), 151 => Some(13), 152 => Some(14), 153 => Some(15), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
    /// peek hide up tuck sleep watch eat trudge
    d: [Cell<f64>; 8],
    x: Extra<f64>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 8] = [Sym(178), Sym(179), Sym(173), Sym(163), Sym(164), Sym(177), Sym(176), Sym(175)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 178 => Some(0), 179 => Some(1), 173 => Some(2), 163 => Some(3), 164 => Some(4), 177 => Some(5), 176 => Some(6), 175 => Some(7), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> f64 { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
    /// tour pad sing cap fern dive knot
    d: [Cell<Sym>; 7],
    x: Extra<Sym>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 7] = [Sym(182), Sym(165), Sym(185), Sym(166), Sym(167), Sym(183), Sym(168)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 182 => Some(0), 165 => Some(1), 185 => Some(2), 166 => Some(3), 167 => Some(4), 183 => Some(5), 168 => Some(6), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> Sym { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    /// pace rest flat
    d: [Cell<[f64; 2]>; 3],
    x: Extra<[f64; 2]>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 3] = [Sym(263), Sym(262), Sym(264)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 263 => Some(0), 262 => Some(1), 264 => Some(2), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> [f64; 2] { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 2]) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    /// g G E p w b o
    d: [Cell<[f64; 3]>; 7],
    x: Extra<[f64; 3]>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 7] = [Sym(105), Sym(73), Sym(71), Sym(114), Sym(121), Sym(100), Sym(113)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 105 => Some(0), 73 => Some(1), 71 => Some(2), 114 => Some(3), 121 => Some(4), 100 => Some(5), 113 => Some(6), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    /// k t o b E e
    d: [Cell<[f64; 3]>; 6],
    x: Extra<[f64; 3]>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S36: [Sym; 6] = [Sym(109), Sym(118), Sym(113), Sym(100), Sym(71), Sym(103)];
#[inline] fn K_S36_(k: Sym) -> Option<usize> { match k.0 { 109 => Some(0), 118 => Some(1), 113 => Some(2), 100 => Some(3), 71 => Some(4), 103 => Some(5), _ => None } }
impl S36 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S36_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S36_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S37 {
    /// d a o r n k e m
    d: [Cell<[f64; 3]>; 8],
    x: Extra<[f64; 3]>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S37: [Sym; 8] = [Sym(102), Sym(99), Sym(113), Sym(116), Sym(112), Sym(109), Sym(103), Sym(111)];
#[inline] fn K_S37_(k: Sym) -> Option<usize> { match k.0 { 102 => Some(0), 99 => Some(1), 113 => Some(2), 116 => Some(3), 112 => Some(4), 109 => Some(5), 103 => Some(6), 111 => Some(7), _ => None } }
impl S37 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S37_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S37_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S38 {
    /// s S b e
    d: [Cell<[f64; 3]>; 4],
    x: Extra<[f64; 3]>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S38: [Sym; 4] = [Sym(117), Sym(85), Sym(100), Sym(103)];
#[inline] fn K_S38_(k: Sym) -> Option<usize> { match k.0 { 117 => Some(0), 85 => Some(1), 100 => Some(2), 103 => Some(3), _ => None } }
impl S38 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S38_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S38_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S39 {
    ord: Ord_,
    /// g G E p l m w o
    d: [JC<Arr<f64>>; 8],
    x: Extra<Arr<f64>>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S39: [Sym; 8] = [Sym(105), Sym(73), Sym(71), Sym(114), Sym(110), Sym(111), Sym(121), Sym(113)];
#[inline] fn K_S39_(k: Sym) -> Option<usize> { match k.0 { 105 => Some(0), 73 => Some(1), 71 => Some(2), 114 => Some(3), 110 => Some(4), 111 => Some(5), 121 => Some(6), 113 => Some(7), _ => None } }
impl S39 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S39_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S39_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S40 {
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S20>,
    g_SKY_KEYS_85: Arr<R<S21>>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___L1_306: u16,
    g___c_311: R<S9>,
    g___skip_313: Cell<bool>,
    g___dur_314: Cell<f64>,
    g___evd_315: Arr<R<S10>>,
    g_DATA_3701: Arr<R<S4>>,
    g_MAPS_3706: Arr<R<S3>>,
    g_NZ_3707: Ta<f32>,
    g_C64_3708: Sym,
    g_RAMP_3710: Arr<Arr<[f64; 3]>>,
    g_GAP_3711: Arr<f64>,
    g_BLT_3712: Arr<f64>,
    g_PUL_3713: Arr<Arr<[f64; 2]>>,
    g_SAVE_4019: Ta<u8>,
    g_JAR_4060: Ta<f32>,
    g_JARE_4061: Arr<f64>,
    g_PG_5948: Arr<Sym>,
    g_SKT_5950: Arr<Arr<[f64; 3]>>,
    g_SKM_5951: Arr<Arr<[f64; 3]>>,
    g_SKL_5952: Arr<Arr<[f64; 3]>>,
    g_WAL_5953: Arr<Arr<[f64; 3]>>,
    g_AMB_5954: Arr<Arr<[f64; 3]>>,
    g_SUN_5955: Arr<Arr<[f64; 3]>>,
    g_SNS_5956: Arr<[f64; 3]>,
    g_ORB_5957: Arr<[f64; 3]>,
    g_MO1_5958: Arr<Arr<[f64; 3]>>,
    g_MO2_5959: Arr<Arr<[f64; 3]>>,
    g_LV_5960: R<S27>,
    g_LT_5961: R<S28>,
    g_GR_5967: Arr<f64>,
    g_GN_5968: Ta<f32>,
    g_CM_5969: Ta<f32>,
    g_BM_5970: Ta<f32>,
    g_MM_5971: Ta<f32>,
    g_DP_5972: Ta<u8>,
    g_SNP_5973: Ta<u8>,
    g_WIPE_5974: Ta<f32>,
    g_COND_5975: Ta<f32>,
    g_RUNS9_5976: Arr<[f64; 4]>,
    g_GLOW9_5977: JC<Ta<f64>>,
    g_PLIST_5981: Arr<[f64; 4]>,
    g_SHELL_5983: Arr<Sym>,
    g_THEAD_5984: Arr<Sym>,
    g_FSIT_5985: Arr<Sym>,
    g_FFLY_5986: Arr<Sym>,
    g_SNB_5987: Arr<Sym>,
    g_SNS1_5988: Arr<Sym>,
    g_PT_5991: R<S37>,
    g_PF_5992: R<S35>,
    g_PG9_5993: R<S36>,
    g_PS_5994: R<S38>,
    g_PLAN_5995: Arr<Arr<Arr<Sym>>>,
    g_GEK_5996: R<S34>,
    g_GKO_5997: Arr<Sym>,
    g_FACE_5998: Arr<Sym>,
    g_PFC_5999: R<S39>,
}
impl Core for W {
    const ID: &'static str = "terrarium";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___c_311: Ld::ld(r), g___skip_313: Ld::ld(r), g___dur_314: Ld::ld(r), g___evd_315: Ld::ld(r), g_DATA_3701: Ld::ld(r), g_MAPS_3706: Ld::ld(r), g_NZ_3707: Ld::ld(r), g_C64_3708: Ld::ld(r), g_RAMP_3710: Ld::ld(r), g_GAP_3711: Ld::ld(r), g_BLT_3712: Ld::ld(r), g_PUL_3713: Ld::ld(r), g_SAVE_4019: Ld::ld(r), g_JAR_4060: Ld::ld(r), g_JARE_4061: Ld::ld(r), g_PG_5948: Ld::ld(r), g_SKT_5950: Ld::ld(r), g_SKM_5951: Ld::ld(r), g_SKL_5952: Ld::ld(r), g_WAL_5953: Ld::ld(r), g_AMB_5954: Ld::ld(r), g_SUN_5955: Ld::ld(r), g_SNS_5956: Ld::ld(r), g_ORB_5957: Ld::ld(r), g_MO1_5958: Ld::ld(r), g_MO2_5959: Ld::ld(r), g_LV_5960: Ld::ld(r), g_LT_5961: Ld::ld(r), g_GR_5967: Ld::ld(r), g_GN_5968: Ld::ld(r), g_CM_5969: Ld::ld(r), g_BM_5970: Ld::ld(r), g_MM_5971: Ld::ld(r), g_DP_5972: Ld::ld(r), g_SNP_5973: Ld::ld(r), g_WIPE_5974: Ld::ld(r), g_COND_5975: Ld::ld(r), g_RUNS9_5976: Ld::ld(r), g_GLOW9_5977: Ld::ld(r), g_PLIST_5981: Ld::ld(r), g_SHELL_5983: Ld::ld(r), g_THEAD_5984: Ld::ld(r), g_FSIT_5985: Ld::ld(r), g_FFLY_5986: Ld::ld(r), g_SNB_5987: Ld::ld(r), g_SNS1_5988: Ld::ld(r), g_PT_5991: Ld::ld(r), g_PF_5992: Ld::ld(r), g_PG9_5993: Ld::ld(r), g_PS_5994: Ld::ld(r), g_PLAN_5995: Ld::ld(r), g_GEK_5996: Ld::ld(r), g_GKO_5997: Ld::ld(r), g_FACE_5998: Ld::ld(r), g_PFC_5999: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_313.get(), self.g___dur_314.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_943(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_942(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
        self.call1(self.g___L1_306);
    }

    fn f_bit_593(&self, c_3773: i64, P_3763: &Ta<u16>, rng_3760: &Cell<i64>, code_3761: &Cell<f64>, B_3757: &Arr<f64>, at_3762: &Cell<i64>) -> i64 {
        let mut q_3774: i64 = 0;
        let mut b_3775: i64 = 0;
        let mut r_3776: i64 = 0;
        q_3774 = P_3763.geti(c_3773);
        b_3775 = (i64f(m::floor(((rng_3760.get() as f64) / 2048.0))) * q_3774);
        if (code_3761.get() < (b_3775 as f64)) {
            rng_3760.set(b_3775);;
            P_3763.seti(c_3773, (q_3774 + (i32i((2048 - q_3774)) >> (4 & 31))));;
            r_3776 = 0;;
        } else {
            code_3761.set((code_3761.get() - (b_3775 as f64)));;
            rng_3760.set((rng_3760.get() - b_3775));;
            P_3763.seti(c_3773, (q_3774 - (i32i(q_3774) >> (4 & 31))));;
            r_3776 = 1;;
        }
        'l1: while (rng_3760.get() < 16777216) {
            rng_3760.set((rng_3760.get() * 256));;
            code_3761.set(((code_3761.get() * 256.0) + { let t0 = B_3757.get({ let o_ = at_3762.get(); at_3762.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3776;
    }

    fn f_sym_594(&self, c_3777: i64, n_3778: i64, P_3763: &Ta<u16>, rng_3760: &Cell<i64>, code_3761: &Cell<f64>, B_3757: &Arr<f64>, at_3762: &Cell<i64>) -> i64 {
        let mut m_3779: i64 = 0;
        let mut i_3780: i64 = 0;
        m_3779 = 1;
        i_3780 = 0;;
        'l1: while (i_3780 < n_3778) {
            m_3779 = (i32i(i32i(i32i(m_3779) << (1 & 31))) | i32i(self.f_bit_593((c_3777 + m_3779), &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762)));;
            i_3780 = i_3780 + 1;
        }
        return (m_3779 - i32i(i32i(1) << (n_3778 & 31)));
    }

    fn f_open_592(&self, n_3751: f64) -> R<S3> {
        let mut s_3752: Sym = Sym(0);
        let mut L_3753: NMap<f64> = <NMap<f64>>::u();
        let mut i_3754: i64 = 0;
        let mut x_3755: i64 = 0;
        let mut y_3756: i64 = 0;
        let mut B_3757: Arr<f64> = <Arr<f64>>::u();
        let mut v_3758: i64 = 0;
        let mut k_3759: i64 = 0;
        let rng_3760 = Cell::new(0);
        let code_3761 = Cell::new(f64::NAN);
        let at_3762 = Cell::new(0);
        let mut P_3763: Ta<u16> = <Ta<u16>>::u();
        let mut A_3764: Ta<u8> = <Ta<u8>>::u();
        let mut H_3765: Ta<u8> = <Ta<u8>>::u();
        let mut U_3766: Ta<u8> = <Ta<u8>>::u();
        let mut l_3767: i64 = 0;
        let mut u_3768: i64 = 0;
        let mut p_3769: i64 = 0;
        let mut a_3770: i64 = 0;
        let mut k_2_7668: i64 = 0;
        let mut k_3_7669: i64 = 0;
        let mut k_4_7670: i64 = 0;
        let mut i_2_7671: i64 = 0;
        let mut i_3_7672: i64 = 0;
        let mut i_4_7673: i64 = 0;
        let mut p_2_7678: i64 = 0;
        if self.g_MAPS_3706.getf(n_3751).some() {
            return self.g_MAPS_3706.getf(n_3751);
        }
        s_3752 = self.g_DATA_3701.atf(n_3751).b_.get();
        L_3753 = <NMap<f64>>::of();
        B_3757 = Arr::<f64>::of(vec![]);
        v_3758 = 0;
        k_3759 = 0;
        rng_3760.set(4294967295);
        code_3761.set(0.0);
        at_3762.set(1);
        P_3763 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3764 = Ta::<u8>::new(((148 * 40) as f64));
        H_3765 = Ta::<u8>::new(((148 * 40) as f64));
        U_3766 = Ta::<u8>::new(((148 * 40) as f64));
        i_3754 = 0;;
        'l1: while (i_3754 < 64) {
            L_3753.set((self.st.char_at(self.g_C64_3708, (i_3754 as f64)).0 as f64), (i_3754 as f64));;
            i_3754 = i_3754 + 1;
        }
        i_2_7671 = 0;;
        'l2: while (i_2_7671 < self.st.len(s_3752)) {
            v_3758 = (i32i(i32i(i32i(v_3758) << (6 & 31))) | i32f(L_3753.get((self.st.char_at(s_3752, (i_2_7671 as f64)).0 as f64))));;
            k_3759 = (k_3759 + 6);;
            if (k_3759 >= 8) {
                k_3759 = (k_3759 - 8);;
                let _ = B_3757.push(((i32i((i32i(v_3758) >> (k_3759 & 31))) & i32i(255)) as f64));
                v_3758 = (i32i(v_3758) & i32i((i32i(i32i(1) << (k_3759 & 31)) - 1)));;
            }
            i_2_7671 = i_2_7671 + 1;
        }
        i_3_7672 = 0;;
        'l3: while (i_3_7672 < 4) {
            code_3761.set(((code_3761.get() * 256.0) + { let t0 = B_3757.get({ let o_ = at_3762.get(); at_3762.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7672 = i_3_7672 + 1;
        }
        y_3756 = 0;;
        'l4: while (y_3756 < 40) {
            x_3755 = 0;;
            'l5: while (x_3755 < 148) {
                'c5: {
                    i_4_7673 = ((y_3756 * 148) + x_3755);;
                    l_3767 = (if (x_3755 != 0) { (i_4_7673 - 1) } else { (-1) });;
                    u_3768 = (if (y_3756 != 0) { (i_4_7673 - 148) } else { (-1) });;
                    a_3770 = { let t1 = i_4_7673; let t2 = self.f_sym_594((((((if (l_3767 < 0) { 0 } else { A_3764.geti(l_3767) }) * 16) + ((if (u_3768 < 0) { 0 } else { A_3764.geti(u_3768) }) * 4)) + (if ((u_3768 < 0) || (x_3755 == (148 - 1))) { 0 } else { A_3764.geti((u_3768 + 1)) })) * 4), 2, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); A_3764.seti(t1, t2); t2 };;
                    if !(a_3770 != 0) {
                        if (l_3767 >= 0) {
                            H_3765.seti(i_4_7673, H_3765.geti(l_3767));;
                            U_3766.seti(i_4_7673, U_3766.geti(l_3767));;
                        }
                        break 'c5;
                    }
                    p_3769 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { H_3765.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { H_3765.geti(l_3767) } else { (i32i(((H_3765.geti(l_3767) + H_3765.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    k_2_7668 = (if ((l_3767 < 0) || (u_3768 < 0)) { 0 } else { 3.min((H_3765.geti(l_3767) - H_3765.geti(u_3768)).abs()) });;
                    { let t3 = i_4_7673; let t4 = self.f_sym_594((1024 + (((p_3769 * 4) + k_2_7668) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); H_3765.seti(t3, t4); };
                    k_3_7669 = (H_3765.geti(i_4_7673) - p_3769);;
                    k_4_7670 = (if (k_3_7669 < (-1)) { 0 } else { (if (k_3_7669 < 0) { 1 } else { (if (k_3_7669 == 0) { 2 } else { (if (k_3_7669 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7678 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { U_3766.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { U_3766.geti(l_3767) } else { (i32i(((U_3766.geti(l_3767) + U_3766.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7673; let t6 = self.f_sym_594((4096 + (((p_2_7678 * 5) + k_4_7670) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); U_3766.seti(t5, t6); };
                }
                x_3755 = x_3755 + 1;
            }
            y_3756 = y_3756 + 1;
        }
        return { let t7 = n_3751; let t8 = R::new(S3 { A_: JC::new(A_3764.clone()), H_: JC::new(H_3765.clone()), U_: JC::new(U_3766.clone()) }); self.g_MAPS_3706.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4015: i64 = 0;
        i_4015 = 0;
        'l1: while (i_4015 < 11) {
            let _ = self.f_open_592((i_4015 as f64));
            i_4015 = i_4015 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1425: &R<S0>, c_1426: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1425.clone()), tod_: Cell::new(o_1425.tod_.get()), day_: Cell::new((o_1425.tod_.get() == Sym(130))), dusk_: Cell::new((o_1425.tod_.get() == Sym(131))), night_: Cell::new((o_1425.tod_.get() == Sym(132))), wx_: Cell::new(o_1425.wx_.get()), wind_: Cell::new(o_1425.wind_.get()), haze_: Cell::new(o_1425.haze_.get()), lights_: Cell::new(o_1425.lights_.get()), rain_: Cell::new(((o_1425.wx_.get() == Sym(133)) || (o_1425.wx_.get() == Sym(134)))), snow_: Cell::new((o_1425.wx_.get() == Sym(135))), storm_: Cell::new((o_1425.wx_.get() == Sym(134))), clear_: Cell::new((o_1425.wx_.get() == Sym(136))), t_: Cell::new(c_1426.t_.get()), dt_: Cell::new({ let t0 = c_1426.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1425.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_367: i64, y_368: i64, w_369: i64, h_370: f64) {
        self.g_clip_6.x0_.set((0.max(x_367) as f64));;
        self.g_clip_6.y0_.set((0.max(y_368) as f64));;
        self.g_clip_6.x1_.set((128.min((x_367 + w_369)) as f64));;
        self.g_clip_6.y1_.set(m::min(64.0, ((y_368 as f64) + h_370)));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2_0(&self, v_322: f64, a_323: i64, b_324: i64) -> f64 {
        return (if (v_322 < (a_323 as f64)) { (a_323 as f64) } else { (if (v_322 > (b_324 as f64)) { (b_324 as f64) } else { v_322 }) });
    }

    fn f_C_1(&self, h_319: &Arr<f64>) -> Arr<f64> {
        let mut c_320: f64 = f64::NAN;
        let mut v_321: f64 = f64::NAN;
        return h_319.clone();
    }

    fn f_lin9_6(&self, v_333: f64) -> f64 {
        let mut v_333 = v_333;
        v_333 = (v_333 / 255.0);;
        return (if (v_333 <= 0.04045) { (v_333 / 12.92) } else { m::pow(((v_333 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_339: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_339 >= 0.0) && (v_339 <= 255.0)) && (v_339 == (i64f(m::floor(v_339)) as f64))) { l_g_LIN9_17.getf(v_339) } else { self.f_lin9_6(v_339) });
    }

    fn f_toLab_11(&self, c_343: &Arr<f64>) -> [f64; 3] {
        let mut r_344: f64 = f64::NAN;
        let mut g_345: f64 = f64::NAN;
        let mut b_346: f64 = f64::NAN;
        let mut l_347: f64 = f64::NAN;
        let mut m_348: f64 = f64::NAN;
        let mut s_349: f64 = f64::NAN;
        let mut c_2_6522: Arr<f64> = <Arr<f64>>::u();
        c_2_6522 = self.f_C_1(&c_343);;
        r_344 = self.f_lin_9(c_2_6522.get(0));
        g_345 = self.f_lin_9(c_2_6522.get(1));
        b_346 = self.f_lin_9(c_2_6522.get(2));
        l_347 = m::cbrt((((0.4122214708 * r_344) + (0.5363325363 * g_345)) + (0.0514459929 * b_346)));
        m_348 = m::cbrt((((0.2119034982 * r_344) + (0.6806995451 * g_345)) + (0.1073969566 * b_346)));
        s_349 = m::cbrt((((0.0883024619 * r_344) + (0.2817188376 * g_345)) + (0.6299787005 * b_346)));
        return [(((0.2104542553 * l_347) + (0.793617785 * m_348)) - (0.0040720468 * s_349)), (((1.9779984951 * l_347) - (2.428592205 * m_348)) + (0.4505937099 * s_349)), (((0.0259040371 * l_347) + (0.7827717662 * m_348)) - (0.808675766 * s_349))];
    }

    fn f_labOf_13(&self, h_354: &Arr<f64>) -> [f64; 3] {
        return self.f_toLab_11(&h_354);
    }

    fn f_dlin_10(&self, v_340: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_341: i64 = 0;
        let mut i_342: i64 = 0;
        a_341 = 0;
        i_342 = 128;;
        'l1: while (i_342 >= 1) {
            if (v_340 >= l_g_DLI9_18.get(((a_341 + i_342) - 1))) {
                a_341 = (a_341 + i_342);;
            }
            i_342 = (i32i(i_342) >> (1 & 31));;
        }
        return a_341;
    }

    fn f_fromLab_12(&self, L_350: [f64; 3]) -> Arr<f64> {
        let mut l_351: f64 = f64::NAN;
        let mut m_352: f64 = f64::NAN;
        let mut s_353: f64 = f64::NAN;
        let mut l_2_6523: f64 = f64::NAN;
        let mut m_2_6524: f64 = f64::NAN;
        let mut s_2_6525: f64 = f64::NAN;
        l_351 = ((L_350[0] + (0.3963377774 * L_350[1])) + (0.2158037573 * L_350[2]));
        m_352 = ((L_350[0] - (0.1055613458 * L_350[1])) - (0.0638541728 * L_350[2]));
        s_353 = ((L_350[0] - (0.0894841775 * L_350[1])) - (1.291485548 * L_350[2]));
        l_2_6523 = ((l_351 * l_351) * l_351);;
        m_2_6524 = ((m_352 * m_352) * m_352);;
        s_2_6525 = ((s_353 * s_353) * s_353);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6523) - (3.3077115913 * m_2_6524)) + (0.2309699292 * s_2_6525))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6523) + (2.6097574011 * m_2_6524)) - (0.3413193965 * s_2_6525))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6523) - (0.7034186147 * m_2_6524)) + (1.707614701 * s_2_6525))) as f64)]);
    }

    fn f_mixLab_14(&self, a_355: &Arr<f64>, b_356: &Arr<f64>, t_357: f64) -> Arr<f64> {
        let mut A_358: [f64; 3] = <[f64; 3]>::u();
        let mut B_359: [f64; 3] = <[f64; 3]>::u();
        A_358 = self.f_labOf_13(&a_355);
        B_359 = self.f_labOf_13(&b_356);
        return self.f_fromLab_12([(A_358[0] + ((B_359[0] - A_358[0]) * t_357)), (A_358[1] + ((B_359[1] - A_358[1]) * t_357)), (A_358[2] + ((B_359[2] - A_358[2]) * t_357))]);
    }

    fn f_skyAt_75(&self, el_719: f64) -> Arr<Arr<f64>> {
        let mut k_720: Arr<R<S21>> = <Arr<R<S21>>>::u();
        let mut i_721: i64 = 0;
        let mut t_722: f64 = f64::NAN;
        k_720 = self.g_SKY_KEYS_85.clone();
        if (el_719 <= k_720.at(0).e_.get()) {
            return k_720.at(0).c_.get();
        }
        if (el_719 >= k_720.at((k_720.len() - 1)).e_.get()) {
            return k_720.at((k_720.len() - 1)).c_.get();
        }
        i_721 = 1;;
        'l1: while (i_721 < k_720.len()) {
            if (el_719 <= k_720.at(i_721).e_.get()) {
                t_722 = ((el_719 - k_720.at((i_721 - 1)).e_.get()) / (k_720.at(i_721).e_.get() - k_720.at((i_721 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut n_723: f64 = b0_;         return self.f_mixLab_14(&k_720.at((i_721 - 1)).c_.r().getf(n_723), &k_720.at(i_721).c_.r().getf(n_723), t_722);
 });
            }
            i_721 = i_721 + 1;
        }
        <Arr<Arr<f64>>>::u()
    }

    fn f_wk_88(&self, c_817: &R<S9>, o_818: &R<S0>) -> R<S18> {
        let mut s_819: R<S7> = <R<S7>>::u();
        let mut T_820: R<S19> = <R<S19>>::u();
        let mut dt_821: f64 = f64::NAN;
        let mut t_822: f64 = f64::NAN;
        let mut storm_823: bool = false;
        let mut kk_824: f64 = f64::NAN;
        let mut wf_825: f64 = f64::NAN;
        let mut el_826: f64 = f64::NAN;
        s_819 = c_817.st_.r().wk_.get();
        if !s_819.clone().some() {
            s_819 = { let t0 = c_817.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_818.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_818.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_818.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_820 = { let t2 = self.g_TOD_84.dg(o_818.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_821 = m::min(0.1, { let t3 = c_817.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_822 = c_817.t_.get();
        storm_823 = (o_818.wx_.get() == Sym(134));
        if (s_819.el_.get().is_nan()) {
            s_819.el_.set(T_820.el_.get());;
            s_819.bx_.set(T_820.bx_.get());;
            s_819.by_.set(T_820.by_.get());;
        }
        kk_824 = (1.0 - m::exp(((-dt_821) * 1.3)));
        {  let t4 = s_819.el_.get(); let t5 = (t4 + ((T_820.el_.get() - s_819.el_.get()) * kk_824)); s_819.el_.set(t5);  };
        {  let t6 = s_819.bx_.get(); let t7 = (t6 + ((T_820.bx_.get() - s_819.bx_.get()) * kk_824)); s_819.bx_.set(t7);  };
        {  let t8 = s_819.by_.get(); let t9 = (t8 + ((T_820.by_.get() - s_819.by_.get()) * kk_824)); s_819.by_.set(t9);  };
        {  let t10 = s_819.wind_.get(); let t11 = (t10 + ((o_818.wind_.get() - s_819.wind_.get()) * (1.0 - m::exp(((-dt_821) * 0.8))))); s_819.wind_.set(t11);  };
        wf_825 = (s_819.wind_.get() / 40.0);
        {  let t12 = s_819.dr_.get(); let t13 = (t12 + (dt_821 * (0.9 + (s_819.wind_.get() * 0.35)))); s_819.dr_.set(t13);  };
        {  let t14 = s_819.sw_.get(); let t15 = (t14 + (dt_821 * (0.7 + (wf_825 * 3.0)))); s_819.sw_.set(t15);  };
        if (storm_823 && (self.rng.next() < (dt_821 * 0.45))) {
            s_819.fl_.set(1.0);;
            s_819.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_819.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_819.fl_.set(m::max(0.0, (s_819.fl_.get() - (dt_821 * 4.5))));;
        {  let t16 = self.f_clamp_2_0((s_819.sa_.get() + (dt_821 * (if (o_818.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_818.wx_.get() == Sym(133)) || storm_823) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_819.sa_.set(t16); };
        el_826 = s_819.el_.get();
        return { let t17: f64 = t_822; let t18: f64 = dt_821; let t19: R<S7> = s_819.clone(); let t20: f64 = el_826; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_826); let t22: f64 = self.f_clamp_2_0(((el_826 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_819.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_819.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_826 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_826) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_826 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_819.wind_.get(); let t29: f64 = wf_825; let t30: f64 = s_819.dr_.get(); let t31: f64 = s_819.sw_.get(); let t32: f64 = s_819.fl_.get(); let t33: Sym = o_818.wx_.get(); let t34: bool = ((o_818.wx_.get() == Sym(133)) || storm_823); let t35: bool = (o_818.wx_.get() == Sym(135)); let t36: bool = storm_823; let t37: bool = (o_818.wx_.get() != Sym(136)); let t38: bool = o_818.lights_.get(); let t39: f64 = o_818.haze_.get(); let t40: Sym = o_818.future_.get(); let t41: f64 = s_819.sa_.get(); R::new(S18 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_smooth01_150_0(&self, p_1389: f64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - (a_1390 as f64)) / ((b_1391 - a_1390) as f64)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_anon_886(&self, c_6067: &R<S9>, o_6068: &R<S0>, t_6069: &Cell<f64>, dt_6070: &Cell<f64>, S_6071: &JC<R<S8>>, now_6072: &Cell<i64>, ph_6073: &Cell<i64>, first_6074: &Cell<bool>, act_6075: &JC<Arr<f64>>, sum_6076: &Cell<f64>, nd_6077: &Cell<f64>, nF_6078: &Cell<f64>, TW3_6079: &Cell<[f64; 3]>, L_6080: &JC<R<S12>>) {
        let mut k_6152: R<S18> = <R<S18>>::u();
        let mut i_6153: i64 = 0;
        let mut q_6157: Sym = Sym(0);
        let mut tg_6161: f64 = f64::NAN;
        let mut ti_6162: [f64; 3] = <[f64; 3]>::u();
        let mut q_3_8662: f64 = f64::NAN;
        let mut q_4_8663: Sym = Sym(0);
        k_6152 = self.f_wk_88(&c_6067, &o_6068);; t_6069.set(k_6152.t_.get());; dt_6070.set(k_6152.dt_.get());; S_6071.set(c_6067.st_.r().terr_.get());; now_6072.set({ let x_ = o_6068.page_.get(); self.g_PG_5948.index_by(|y| *y == x_) });;
        if (now_6072.get() < 0) {
            now_6072.set((if (o_6068.wx_.get() == Sym(134)) { 11 } else { (if (o_6068.wx_.get() == Sym(135)) { 9 } else { (if (o_6068.wx_.get() == Sym(133)) { 5 } else { (if (o_6068.wind_.get() >= 20.0) { 2 } else { (if (o_6068.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }));;
        }
        ph_6073.set((if (o_6068.tod_.get() == Sym(131)) { 1 } else { (if (o_6068.tod_.get() == Sym(132)) { 2 } else { 0 }) }));; first_6074.set(!S_6071.get().some());;
        if !S_6071.get().some() {
            S_6071.set({ let t0 = c_6067.st_.get(); let t1 = R::new(S8 { W_: JC::new(self.g_PG_5948.clone().map(|b0_: Sym, b1_: i64| -> f64 { let mut v_6163: Sym = b0_; let mut i_6164: i64 = b1_;         return ((if (i_6164 == now_6072.get()) { 1 } else { 0 }) as f64);
 })), ev_: Cell::new((ph_6073.get() as f64)), nw_: Cell::new((now_6072.get() as f64)), ch_: Cell::new(99.0), L_: JC::new(R::new(S12 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() })), can_: Cell::new(((if (ph_6073.get() != 0) { 1 } else { 0 }) as f64)), P_: JC::new(Arr::<R<S22>>::of(vec![])), sp_: JC::new(Arr::<Arr<f64>>::of(vec![])), acc_: Cell::new(0.0), g_: Cell::new(0.0), fz_: Cell::new(4.0), wet_: Cell::new(0.0), rb_: Cell::new(-1.0), ro_: Cell::new(0.0), ic_: Cell::new(((if (now_6072.get() == 8) { 1 } else { 0 }) as f64)), bo_: Cell::new(((if (now_6072.get() == 6) { 1 } else { 0 }) as f64)), bx_: Cell::new(0.0), lf_: JC::new(R::new(S23 { x_: Cell::new(80.0), y_: Cell::new(53.0), m_: Cell::new(0.0), p_: Cell::new(f64::NAN), x0_: Cell::new(f64::NAN), x1_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN), xs_: Cell::new(f64::NAN), bk_: Cell::new(false) })), seeds_: JC::new(Arr::<R<S24>>::of(vec![])), sa_: Cell::new(0.0), plop_: Cell::new(0.0), uf_: Cell::new(9.0), W1_: JC::new(<Arr<f64>>::u()), sfr_: JC::new(<R<S25>>::u()), ug_: Cell::new(f64::NAN), to_: JC::new(<R<S14>>::u()), tk_: JC::new(<Arr<Arr<f64>>>::u()), dc_: Cell::new(f64::NAN), sn9_: JC::new(<R<S13>>::u()), fg_: JC::new(<R<S15>>::u()), gk_: JC::new(<R<S16>>::u()), ac_: JC::new(<Arr<f64>>::u()), lv_: JC::new(<Arr<R<S26>>>::u()), la9_: Cell::new(f64::NAN) }); t0.terr_.set(t1.clone()); t1 });;
            { let t2 = S_6071.get(); let t3 = S_6071.r().W_.r().slice(f64::NAN, f64::NAN); t2.W1_.set(t3); };
            let t4 = self.g_LV_5960.clone();
            'l1: for k_ in t4.ord.keys(&[Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153)]) {
                let on_ = match k_ { _ => t4.dg(k_).some() };
                if !on_ { continue; }
                q_6157 = k_;
                    S_6071.r().L_.r().ds(q_6157, self.g_LV_5960.dg(q_6157).get(now_6072.get()));;
            }
        }
        if ((now_6072.get() as f64) != S_6071.r().nw_.get()) {
            if ((S_6071.r().wet_.get() > 6.0) && (now_6072.get() < 4)) {
                S_6071.r().rb_.set(0.0);;
            }
            S_6071.r().nw_.set((now_6072.get() as f64));;
            S_6071.r().ch_.set(0.0);;
        }
        { let t5 = S_6071.get(); let t6 = t5.ch_.get(); let t7 = (t6 + dt_6070.get()); t5.ch_.set(t7);  };
        S_6071.r().wet_.set((if ((now_6072.get() > 4) && (now_6072.get() < 9)) { m::min(20.0, (S_6071.r().wet_.get() + dt_6070.get())) } else { (if (((now_6072.get() == 3) || (now_6072.get() == 4)) || ((now_6072.get() < 3) && (S_6071.r().ch_.get() < 1.0))) { S_6071.r().wet_.get() } else { 0.0 }) }));;
        q_3_8662 = (1.0 - m::exp(((-dt_6070.get()) * 0.45)));;
        act_6075.set(Arr::<f64>::of(vec![]));; sum_6076.set(0.0);;
        i_6153 = 0;;
        'l2: while (i_6153 < 12) {
            { let t8 = (S_6071.r().W1_.get()); let t9 = i_6153; let t10 = t8.get(t9); let t11 = (t10 + ((((if (i_6153 == now_6072.get()) { 1 } else { 0 }) as f64) - S_6071.r().W1_.r().get(i_6153)) * q_3_8662)); t8.set(t9, t11);  };
            { let t12 = (S_6071.r().W_.get()); let t13 = i_6153; let t14 = t12.get(t13); let t15 = (t14 + ((S_6071.r().W1_.r().get(i_6153) - S_6071.r().W_.r().get(i_6153)) * q_3_8662)); t12.set(t13, t15);  };
            if (S_6071.r().W_.r().get(i_6153) > 0.004) {
                let _ = act_6075.r().push((i_6153 as f64));
                sum_6076.set((sum_6076.get() + S_6071.r().W_.r().get(i_6153)));;
            }
            i_6153 = i_6153 + 1;
        }
        S_6071.r().ev_.set((if (S_6071.r().ev_.get() < (ph_6073.get() as f64)) { m::min((ph_6073.get() as f64), (S_6071.r().ev_.get() + (dt_6070.get() / 10.0))) } else { m::max((ph_6073.get() as f64), (S_6071.r().ev_.get() - (dt_6070.get() / ((if (S_6071.r().ev_.get() > 1.0) { 7 } else { 8 }) as f64)))) }));;
        nd_6077.set(self.f_smooth01_150_0(S_6071.r().ev_.get(), 0, 1));; nF_6078.set(self.f_smooth01_150_0(S_6071.r().ev_.get(), 1, 2));; TW3_6079.set([(1.0 - nd_6077.get()), (nd_6077.get() * (1.0 - nF_6078.get())), nF_6078.get()]);; L_6080.set(S_6071.r().L_.get());;
        let t16 = self.g_LV_5960.clone();
        'l3: for k_ in t16.ord.keys(&[Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153)]) {
            let on_ = match k_ { _ => t16.dg(k_).some() };
            if !on_ { continue; }
            q_4_8663 = k_;
                tg_6161 = self.g_LV_5960.dg(q_4_8663).get(now_6072.get());; ti_6162 = self.g_LT_5961.dg(q_4_8663);;
                if (S_6071.r().ch_.get() > (if (tg_6161 > L_6080.r().dg(q_4_8663)) { ti_6162[0] } else { 0.4 })) {
                    L_6080.r().ds(q_4_8663, (if (tg_6161 > L_6080.r().dg(q_4_8663)) { m::min(tg_6161, (L_6080.r().dg(q_4_8663) + (dt_6070.get() / ti_6162[1]))) } else { m::max(tg_6161, (L_6080.r().dg(q_4_8663) - (dt_6070.get() / ti_6162[2]))) }));;
                }
        }
    }

    fn f_P_888(&self, tb_6165: &Arr<Arr<[f64; 3]>>, act_6075: &JC<Arr<f64>>, S_6071: &JC<R<S8>>, sum_6076: &Cell<f64>, TW3_6079: &Cell<[f64; 3]>) -> Arr<f64> {
        let mut r_6166: f64 = f64::NAN;
        let mut g_6167: f64 = f64::NAN;
        let mut b_6168: f64 = f64::NAN;
        let mut m_6169: i64 = 0;
        let mut n_6170: i64 = 0;
        let mut w_6171: f64 = f64::NAN;
        let mut v_6172: [f64; 3] = <[f64; 3]>::u();
        r_6166 = 0.0;
        g_6167 = 0.0;
        b_6168 = 0.0;
        m_6169 = 0;;
        'l1: while (m_6169 < act_6075.r().len()) {
            n_6170 = 0;;
            'l2: while (n_6170 < 3) {
                w_6171 = ((S_6071.r().W_.r().getf(act_6075.r().get(m_6169)) / sum_6076.get()) * vg(&TW3_6079.get(), n_6170));;
                if (w_6171 > 0.0) {
                    v_6172 = tb_6165.atf(act_6075.r().get(m_6169)).get(n_6170);;
                    r_6166 = (r_6166 + (v_6172[0] * w_6171));;
                    g_6167 = (g_6167 + (v_6172[1] * w_6171));;
                    b_6168 = (b_6168 + (v_6172[2] * w_6171));;
                }
                n_6170 = n_6170 + 1;
            }
            m_6169 = m_6169 + 1;
        }
        return Arr::<f64>::of(vec![r_6166, g_6167, b_6168]);
    }

    fn f_Q1_889(&self, tb_6173: &Arr<[f64; 3]>, act_6075: &JC<Arr<f64>>, S_6071: &JC<R<S8>>, sum_6076: &Cell<f64>, TW3_6079: &Cell<[f64; 3]>) -> f64 {
        let mut r_6174: f64 = f64::NAN;
        let mut m_6175: i64 = 0;
        let mut n_6176: i64 = 0;
        r_6174 = 0.0;
        m_6175 = 0;;
        'l1: while (m_6175 < act_6075.r().len()) {
            n_6176 = 0;;
            'l2: while (n_6176 < 3) {
                r_6174 = (r_6174 + (((S_6071.r().W_.r().getf(act_6075.r().get(m_6175)) / sum_6076.get()) * vg(&TW3_6079.get(), n_6176)) * vg(&tb_6173.atf(act_6075.r().get(m_6175)), n_6176)));;
                n_6176 = n_6176 + 1;
            }
            m_6175 = m_6175 + 1;
        }
        return r_6174;
    }

    fn f_sm_891(&self, v_6180: f64) -> f64 {
        return self.f_smooth01_150_0(v_6180, 0, 1);
    }

    fn f_idn_589(&self, s_3737: Sym) -> f64 {
        let mut i_3738: i64 = 0;
        let mut h_3739: f64 = f64::NAN;
        h_3739 = 7.0;
        i_3738 = 0;;
        'l1: while (i_3738 < self.st.len(s_3737)) {
            h_3739 = (((h_3739 * 31.0) + self.st.code_at(s_3737, (i_3738 as f64))) % 9973.0);;
            i_3738 = i_3738 + 1;
        }
        return h_3739;
    }

    fn f_make_595(&self, c_3781: &R<S29>) -> R<S25> {
        let mut f_3782: R<S25> = <R<S25>>::u();
        f_3782 = R::new(S25 { m_: JC::new(<R<S30>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3781.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3781.tint_.get().is_nan()) { 0.45 } else { c_3781.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3781.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3781.rain_.get().is_nan()) { 1.0 } else { c_3781.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3781.ground_.get(); if tr(t7) { t7 } else { c_3781.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3781.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3781.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3781.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3781.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3781.haze_.get().is_nan()) { 0.2 } else { c_3781.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3781.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3781.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3781.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3781.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3781.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3781.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3781.flash_.get().is_nan()) { 1.0 } else { c_3781.flash_.get() })), top_: Cell::new((if (c_3781.top_.get().is_nan()) { 1.0 } else { c_3781.top_.get() })), pt_: Cell::new(0.0) });
        f_3782.sy_.set(((f_3782.base_.get() - f_3782.top_.get()) / 29.0));;
        f_3782.sa_.set(m::min((f_3782.sy_.get() * 1.08), 1.0));;
        if !f_3782.free_.get().some() {
            f_3782.free_.set([f_3782.x0_.get(), f_3782.x1_.get()]);;
        }
        f_3782.sx_.set((if (c_3781.size_.get() == Sym(157)) { 1.0 } else { (if (c_3781.size_.get() == Sym(155)) { 0.66 } else { (if (c_3781.size_.get() == Sym(158)) { 0.42 } else { ((c_3781.size_.get().some() || tr(m::min(1.0, (f_3782.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3782.sx_.set(m::max(f_3782.sx_.get(), (((f_3782.x1_.get() - f_3782.x0_.get()) + 12.0) / 148.0)));;
        return f_3782.clone();
    }

    fn f_cl_590_0(&self, v_3740: f64, a_3741: i64, b_3742: i64) -> f64 {
        return (if (v_3740 < (a_3741 as f64)) { (a_3741 as f64) } else { (if (v_3740 > (b_3742 as f64)) { (b_3742 as f64) } else { v_3740 }) });
    }

    fn f_hs_588_0(&self, a_3734: f64, b_3735: i64) -> f64 {
        let mut n_3736: f64 = f64::NAN;
        n_3736 = (m::sin((((a_3734 * 127.1) + ((b_3735 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3736 - (i64f(m::floor(n_3736)) as f64));
    }

    fn f_deal_597(&self, b_3795: i64, K_3787: i64, id_3783: f64) -> Arr<f64> {
        let mut i_3796: i64 = 0;
        let mut j_3797: i64 = 0;
        let mut v_3798: f64 = f64::NAN;
        let mut o_3799: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_7681: i64 = 0;
        o_3799 = Arr::<f64>::of(vec![]);
        i_3796 = 0;;
        'l1: while (i_3796 < K_3787) {
            let _ = o_3799.push((i_3796 as f64));
            i_3796 = i_3796 + 1;
        }
        i_2_7681 = (K_3787 - 1);;
        'l2: while (i_2_7681 > 0) {
            j_3797 = i64f(m::floor((self.f_hs_588_0((id_3783 + ((b_3795 * 17) as f64)), i_2_7681) * ((i_2_7681 + 1) as f64))));;
            v_3798 = o_3799.get(i_2_7681);;
            o_3799.set(i_2_7681, o_3799.get(j_3797));;
            o_3799.set(j_3797, v_3798);;
            i_2_7681 = i_2_7681 - 1;
        }
        return o_3799.clone();
    }

    fn f_hs_588_1(&self, a_3734: f64, b_3735: f64) -> f64 {
        let mut n_3736: f64 = f64::NAN;
        n_3736 = (m::sin((((a_3734 * 127.1) + (b_3735 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3736 - (i64f(m::floor(n_3736)) as f64));
    }

    fn f_pick_596(&self, id_3783: f64, n_3784: f64, only_3785: Sym) -> f64 {
        let mut L_3786: Sym = Sym(0);
        let mut K_3787: i64 = 0;
        let mut b_3788: i64 = 0;
        let mut i_3789: i64 = 0;
        let mut o_3790: Arr<f64> = <Arr<f64>>::u();
        let mut p_3791: f64 = f64::NAN;
        let mut v_3792: Sym = Sym(0);
        let mut V_3793: Arr<f64> = <Arr<f64>>::u();
        L_3786 = { let t0 = only_3785; if t0.some() { t0 } else { Sym(159) } };
        K_3787 = self.st.len(L_3786);
        b_3788 = i64f(m::floor((n_3784 / (K_3787 as f64))));
        V_3793 = Arr::<f64>::of(vec![]);
        o_3790 = (if (K_3787 == 2) { Arr::<f64>::of(vec![(id_3783 % 2.0), (1.0 - (id_3783 % 2.0))]) } else { self.f_deal_597(b_3788, K_3787, id_3783) });;
        if ((K_3787 > 2) && (b_3788 > 0)) {
            p_3791 = (self.f_deal_597((b_3788 - 1), K_3787, id_3783)).get((K_3787 - 1));;
            if same(o_3790.get(0), p_3791) {
                o_3790.set(0, o_3790.get(1));;
                o_3790.set(1, p_3791);;
            }
        }
        v_3792 = self.st.char_at(L_3786, o_3790.getf((n_3784 - ((b_3788 * K_3787) as f64))));;
        i_3789 = 0;;
        'l1: while (i_3789 < 11) {
            if (self.st.char_at(self.g_DATA_3701.at(i_3789).n_.get(), 0.0) == v_3792) {
                let _ = V_3793.push((i_3789 as f64));
            }
            i_3789 = i_3789 + 1;
        }
        return V_3793.clone().getf((((b_3788 + i64f(m::floor((self.f_hs_588_1(id_3783, self.st.code_at(v_3792, 0.0)) * (V_3793.len() as f64))))) as f64) % (V_3793.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3740: f64, a_3741: f64, b_3742: i64) -> f64 {
        return (if (v_3740 < a_3741) { a_3741 } else { (if (v_3740 > (b_3742 as f64)) { (b_3742 as f64) } else { v_3740 }) });
    }

    fn f_nz_591(&self, x_3743: f64, y_3744: f64) -> f64 {
        let l_g_NZ_3707 = self.g_NZ_3707.sl();
        let mut i_3745: i64 = 0;
        let mut j_3746: i64 = 0;
        let mut f_3747: f64 = f64::NAN;
        let mut g_3748: f64 = f64::NAN;
        let mut a_3749: i64 = 0;
        let mut b_3750: i64 = 0;
        let mut j_2_7665: i64 = 0;
        let mut f_2_7666: f64 = f64::NAN;
        let mut g_2_7667: f64 = f64::NAN;
        i_3745 = i64f(m::floor(x_3743));
        j_3746 = i64f(m::floor(y_3744));
        f_3747 = (x_3743 - (i_3745 as f64));
        g_3748 = (y_3744 - (j_3746 as f64));
        f_2_7666 = ((f_3747 * f_3747) * (3.0 - (2.0 * f_3747)));;
        g_2_7667 = ((g_3748 * g_3748) * (3.0 - (2.0 * g_3748)));;
        a_3749 = i32i(i32i((i32i(j_3746) & i32i(63))) << (6 & 31));;
        b_3750 = i32i(i32i((i32i((j_3746 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7665 = (i32i((i_3745 + 1)) & i32i(63));;
        i_3745 = (i32i(i_3745) & i32i(63));;
        return ((((l_g_NZ_3707.get((a_3749 + i_3745)) * (1.0 - f_2_7666)) + (l_g_NZ_3707.get((a_3749 + j_2_7665)) * f_2_7666)) * (1.0 - g_2_7667)) + (((l_g_NZ_3707.get((b_3750 + i_3745)) * (1.0 - f_2_7666)) + (l_g_NZ_3707.get((b_3750 + j_2_7665)) * f_2_7666)) * g_2_7667));
    }

    fn f_cl_590_2(&self, v_3740: f64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < (a_3741 as f64)) { (a_3741 as f64) } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_cl_590_3(&self, v_3740: f64, a_3741: f64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { a_3741 } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_fit_598(&self, f_3800: &R<S25>) {
        let mut k_3801: R<S4> = <R<S4>>::u();
        let mut M_3802: R<S3> = <R<S3>>::u();
        let mut v1_3803: f64 = f64::NAN;
        let mut v2_3804: f64 = f64::NAN;
        let mut v3_3805: f64 = f64::NAN;
        let mut u_3806: f64 = f64::NAN;
        let mut sx_3807: f64 = f64::NAN;
        let mut sy_3808: f64 = f64::NAN;
        let mut w_3809: i64 = 0;
        let mut h_3810: i64 = 0;
        let mut s_3811: i64 = 0;
        let mut fl_3812: bool = false;
        let mut x_3813: i64 = 0;
        let mut y_3814: i64 = 0;
        let mut i_3815: i64 = 0;
        let mut j_3816: i64 = 0;
        let mut a_3817: f64 = f64::NAN;
        let mut b_3818: f64 = f64::NAN;
        let mut c_3819: f64 = f64::NAN;
        let mut d_3820: f64 = f64::NAN;
        let mut e_3821: f64 = f64::NAN;
        let mut g_3822: i64 = 0;
        let mut p_3823: f64 = f64::NAN;
        let mut q_3824: f64 = f64::NAN;
        let mut A_3825: Ta<f32> = <Ta<f32>>::u();
        let mut H_3826: Ta<f32> = <Ta<f32>>::u();
        let mut U_3827: Ta<f32> = <Ta<f32>>::u();
        let mut m_3828: R<S30> = <R<S30>>::u();
        let mut cw_3829: f64 = f64::NAN;
        let mut lo_3830: f64 = f64::NAN;
        let mut hi_3831: f64 = f64::NAN;
        let mut ma_3832: f64 = f64::NAN;
        let mut mb_3833: f64 = f64::NAN;
        let mut y_2_7684: i64 = 0;
        let mut y_3_7685: i64 = 0;
        let mut y_4_7686: i64 = 0;
        let mut y_5_7687: i64 = 0;
        let mut y_6_7688: i64 = 0;
        let mut x_3_7690: i64 = 0;
        let mut x_4_7691: i64 = 0;
        let mut x_5_7692: i64 = 0;
        let mut d_3_7694: f64 = f64::NAN;
        let mut c_3_7696: i64 = 0;
        let mut c_4_7697: i64 = 0;
        let mut c_5_7698: i64 = 0;
        let mut b_3_7700: f64 = f64::NAN;
        let mut a_3_7702: f64 = f64::NAN;
        let mut a_4_7703: f64 = f64::NAN;
        let mut i_3_7705: i64 = 0;
        let mut i_4_7706: i64 = 0;
        let mut i_5_7707: i64 = 0;
        let mut p_3_7709: i64 = 0;
        let mut p_4_7710: f64 = f64::NAN;
        let mut j_3_7712: i64 = 0;
        let mut j_4_7713: i64 = 0;
        let mut q_3_7715: i64 = 0;
        let mut q_4_7716: f64 = f64::NAN;
        let mut g_3_7718: i64 = 0;
        let mut g_4_7719: f64 = f64::NAN;
        let mut g_5_7720: f64 = f64::NAN;
        let mut g_6_7721: f64 = f64::NAN;
        let mut g_7_7722: f64 = f64::NAN;
        let mut g_8_7723: f64 = f64::NAN;
        let mut e_3_7725: f64 = f64::NAN;
        let mut e_4_7726: R<S31> = <R<S31>>::u();
        let mut hi_3_7729: f64 = f64::NAN;
        let mut lo_3_7731: f64 = f64::NAN;
        k_3801 = self.g_DATA_3701.getf(f_3800.kind_.get());
        M_3802 = self.f_open_592(f_3800.kind_.get());
        v1_3803 = self.f_hs_588_0((f_3800.id_.get() + (f_3800.storm_.get() * 3.0)), 1);
        v2_3804 = self.f_hs_588_0((f_3800.id_.get() + (f_3800.storm_.get() * 3.0)), 2);
        v3_3805 = self.f_hs_588_0((f_3800.id_.get() + (f_3800.storm_.get() * 3.0)), 4);
        sx_3807 = ((if tr(k_3801.c_.get()) { f_3800.sx_.get() } else { f_3800.sa_.get() }) * (1.0 + (0.07 * v1_3803)));
        sy_3808 = (f_3800.sy_.get() * (0.95 + (0.07 * v2_3804)));
        w_3809 = i64f(m::ceil((148.0 * sx_3807)));
        h_3810 = i64f(m::ceil((40.0 * sy_3808)));
        s_3811 = (w_3809 + 2);
        fl_3812 = (f_3800.light_.get() > 0.0);
        A_3825 = Ta::<f32>::new(((s_3811 * (h_3810 + 2)) as f64));
        H_3826 = Ta::<f32>::new(((s_3811 * (h_3810 + 2)) as f64));
        U_3827 = Ta::<f32>::new(((s_3811 * (h_3810 + 2)) as f64));
        cw_3829 = (f_3800.x1_.get() - f_3800.x0_.get());
        y_3814 = 0;;
        'l1: while (y_3814 < h_3810) {
            x_3813 = 0;;
            'l2: while (x_3813 < w_3809) {
                a_3817 = { let a_ = { let a_ = { let a_ = 0.0; d_3820 = a_; a_ }; c_3819 = a_; a_ }; b_3818 = a_; a_ };;
                i_3815 = i64f(m::floor(((y_3814 as f64) / sy_3808)));;
                'l3: loop {
                    p_3823 = (m::min(((i_3815 + 1) as f64), (((y_3814 + 1) as f64) / sy_3808)) - m::max((i_3815 as f64), ((y_3814 as f64) / sy_3808)));;
                    if ((i_3815 < 40) && (p_3823 > 0.0)) {
                        j_3816 = i64f(m::floor(((x_3813 as f64) / sx_3807)));;
                        'l4: loop {
                            q_3824 = (m::min(((j_3816 + 1) as f64), (((x_3813 + 1) as f64) / sx_3807)) - m::max((j_3816 as f64), ((x_3813 as f64) / sx_3807)));;
                            if ((j_3816 < 148) && (q_3824 > 0.0)) {
                                g_3822 = ((i_3815 * 148) + (if fl_3812 { ((148 - 1) - j_3816) } else { j_3816 }));;
                                e_3821 = (((p_3823 * q_3824) * (M_3802.A_.r().geti(g_3822) as f64)) / 3.0);;
                                a_3817 = (a_3817 + e_3821);;
                                b_3818 = (b_3818 + (e_3821 * (M_3802.H_.r().geti(g_3822) as f64)));;
                                c_3819 = (c_3819 + (e_3821 * (M_3802.U_.r().geti(g_3822) as f64)));;
                                d_3820 = (d_3820 + (p_3823 * q_3824));;
                            }
                            j_3816 = j_3816 + 1;
                            if !(((j_3816 as f64) < (((x_3813 + 1) as f64) / sx_3807))) { break; }
                        }
                    }
                    i_3815 = i_3815 + 1;
                    if !(((i_3815 as f64) < (((y_3814 + 1) as f64) / sy_3808))) { break; }
                }
                g_3_7718 = ((((y_3814 + 1) * s_3811) + x_3813) + 1);;
                if (a_3817 > 0.0) {
                    A_3825.set(g_3_7718, (a_3817 / d_3820));;
                    H_3826.set(g_3_7718, ((b_3818 / a_3817) / 15.0));;
                    U_3827.set(g_3_7718, ((c_3819 / a_3817) / 15.0));;
                }
                x_3813 = x_3813 + 1;
            }
            y_3814 = y_3814 + 1;
        }
        e_3_7725 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3807))));;
        if (e_3_7725 > 1.01) {
            i_3_7705 = 0;;
            'l5: while (i_3_7705 < A_3825.len()) {
                { let t0 = i_3_7705; let t1 = self.f_cl_590_0((0.45 + ((H_3826.get(i_3_7705) - 0.45) * e_3_7725)), 0, 1); H_3826.set(t0, t1); };
                { let t2 = i_3_7705; let t3 = self.f_cl_590_0((0.4 + ((U_3827.get(i_3_7705) - 0.4) * e_3_7725)), 0, 1); U_3827.set(t2, t3); };
                i_3_7705 = i_3_7705 + 1;
            }
        }
        m_3828 = {  let t4 = R::new(S30 { w_: Cell::new((w_3809 as f64)), h_: Cell::new((h_3810 as f64)), sx_: Cell::new(sx_3807), sy_: Cell::new(sy_3808), A_: JC::new(A_3825.clone()), H_: JC::new(H_3826.clone()), U_: JC::new(U_3827.clone()), a_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), t_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), by_: JC::new(Ta::<i16>::new((w_3809 as f64))), ty_: JC::new(Ta::<i16>::new((w_3809 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3809 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3810 as f64))), rn_: JC::new(k_3801.r_.get()), fl_: Cell::new(fl_3812), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S31>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3800.m_.set(t4.clone()); t4 };;
        x_3_7690 = 0;;
        'l6: while (x_3_7690 < w_3809) {
            { let t8 = m_3828.by_.get(); let t9 = x_3_7690; let t10 = { let t5 = m_3828.ty_.get(); let t6 = x_3_7690; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7684 = 0;;
            'l7: while (y_2_7684 < h_3810) {
                if (A_3825.get(((((y_2_7684 + 1) * s_3811) + x_3_7690) + 1)) > 0.6) {
                    if (m_3828.ty_.r().geti(x_3_7690) < 0) {
                        m_3828.ty_.r().seti(x_3_7690, y_2_7684);;
                    }
                    m_3828.by_.r().seti(x_3_7690, y_2_7684);;
                }
                y_2_7684 = y_2_7684 + 1;
            }
            x_3_7690 = x_3_7690 + 1;
        }
        ma_3832 = 0.0;
        mb_3833 = 0.0;
        m_3828.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3828.en_.set(Arr::<R<S31>>::of(vec![]));;
        i_4_7706 = 0;;
        'l8: while (i_4_7706 < 2) {
            c_3_7696 = 0;; y_3_7685 = 1;;
            'l9: while (y_3_7685 <= h_3810) {
                if (A_3825.get(((y_3_7685 * s_3811) + (if (i_4_7706 != 0) { (w_3809 - 1) } else { 2 }))) > 0.5) {
                    c_3_7696 = c_3_7696 + 1;
                }
                y_3_7685 = y_3_7685 + 1;
            }
            q_3_7715 = i64f({ let t11 = m_3828.L_.get(); let t12 = i_4_7706; let t13 = ((if (tr(k_3801.c_.get()) && ((c_3_7696 as f64) > (3.0 * sy_3808))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3807 * 1.1))) * self.f_cl_590_1((((c_3_7696 as f64) / 17.0) / sy_3808), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_7726 = R::new(S31 { p_: JC::new(Ta::<i32>::new(((q_3_7715 * h_3810) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_7715 * h_3810) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_7715 * h_3810) as f64))), m_: JC::new(Ta::<f32>::new((q_3_7715 as f64))) });;
            let _ = m_3828.en_.r().push(e_4_7726.clone());
            d_3_7694 = (((f_3800.storm_.get() * 5.0) + (f_3800.id_.get() % 97.0)) + ((i_4_7706 * 40) as f64));;
            x_4_7691 = 0;;
            'l10: while (x_4_7691 < q_3_7715) {
                u_3806 = (((x_4_7691 as f64) + 0.5) / (q_3_7715 as f64));;
                j_3_7712 = (w_3809 - 1).min((3 + i64f(m::round(((x_4_7691 as f64) * 1.35)))));;
                if (i_4_7706 != 0) {
                    j_3_7712 = ((w_3809 - 1) - j_3_7712);;
                }
                g_4_7719 = m::max(0.0, (1.0 - (1.12 * u_3806)));;
                a_3_7702 = self.f_cl_590_1((m::pow(g_4_7719, 0.95) * (1.0 + ((0.55 * u_3806) * ((self.f_nz_591(((((x_4_7691 as f64) * 0.17) / sx_3807) + d_3_7694), 3.0) * 2.0) + self.f_nz_591(((((x_4_7691 as f64) * 0.45) / sx_3807) + d_3_7694), 9.0))))), 0.05, 1);;
                a_4_7703 = (1.0 - ((1.0 - a_3_7702) * m::min(1.0, ((x_4_7691 as f64) / 3.0))));;
                b_3_7700 = (((25.5 - (4.0 * u_3806)) + (3.0 * self.f_nz_591(((((x_4_7691 as f64) * 0.09) / sx_3807) + d_3_7694), 20.0))) * sy_3808);;
                lo_3830 = { let a_ = -1.0; hi_3831 = a_; a_ };;
                y_4_7686 = (h_3810 - 1);;
                'l11: while (y_4_7686 >= 0) {
                    if (A_3825.get(((((y_4_7686 + 1) * s_3811) + j_3_7712) + 1)) > 0.5) {
                        if (hi_3831 < 0.0) {
                            hi_3831 = (y_4_7686 as f64);;
                        }
                        lo_3830 = (y_4_7686 as f64);;
                    } else {
                        if ((hi_3831 >= 0.0) && ((lo_3830 - (y_4_7686 as f64)) > (1.5 * sy_3808))) {
                            break 'l11;
                        }
                    }
                    y_4_7686 = y_4_7686 - 1;
                }
                if ((x_4_7691 != 0) && (hi_3831 >= 0.0)) {
                    lo_3830 = (ma_3832 + ((lo_3830 - ma_3832) * 0.25));;
                    hi_3831 = (mb_3833 + ((hi_3831 - mb_3833) * 0.25));;
                } else {
                    if (x_4_7691 != 0) {
                        lo_3830 = ma_3832;;
                        hi_3831 = mb_3833;;
                    }
                }
                ma_3832 = lo_3830;;
                mb_3833 = hi_3831;;
                e_4_7726.m_.r().set(x_4_7691, (0.85 * m::min(1.0, (((x_4_7691 + 1) as f64) / 4.0))));;
                y_5_7687 = 0;;
                'l12: while (y_5_7687 < h_3810) {
                    'c12: {
                        g_5_7720 = (b_3_7700 + ((((y_5_7687 as f64) + 0.5) - b_3_7700) / (if ((y_5_7687 as f64) < b_3_7700) { a_4_7703 } else { (0.2 + (0.8 * a_4_7703)) })));;
                        p_3_7709 = i64f(m::floor(g_5_7720));;
                        if (((p_3_7709 < 0) && (k_3801.c_.get() == 2.0)) && (p_3_7709 > (-5))) {
                            p_3_7709 = 0;;
                        }
                        c_4_7697 = ((y_5_7687 * q_3_7715) + x_4_7691);;
                        if ((p_3_7709 < 0) || (p_3_7709 >= h_3810)) {
                            e_4_7726.k_.r().seti(c_4_7697, 0);;
                            break 'c12;
                        }
                        e_4_7726.p_.r().seti(c_4_7697, ((p_3_7709 * w_3809) + j_3_7712));;
                        g_6_7721 = ((0.5 + (self.f_nz_591((((((x_4_7691 as f64) * 0.1) / sx_3807) + ((y_5_7687 as f64) * 0.05)) + d_3_7694), ((((y_5_7687 as f64) * 0.62) / sy_3808) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7691 as f64) * 0.31) / sx_3807) + d_3_7694), ((((y_5_7687 as f64) * 0.9) / sy_3808) + 31.0)) * 0.45));;
                        { let t14 = e_4_7726.k_.get(); let t15 = c_4_7697; let t16 = self.f_cl_590_0((((g_6_7721 + 0.62) - ((1.25 * u_3806) * m::sqrt(u_3806))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7709 as f64) < (lo_3830 - 1.0)) {
                            { let t17 = e_4_7726.k_.get(); let t18 = c_4_7697; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_7691 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_7722 = self.f_cl_590_0((((p_3_7709 as f64) - lo_3830) / m::max(1.0, (hi_3831 - lo_3830))), 0, 1);;
                        { let t21 = e_4_7726.v_.get(); let t22 = c_4_7697; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_7722)) + (0.4 * self.f_nz_591(((((x_4_7691 as f64) * 0.13) / sx_3807) + d_3_7694), ((((y_5_7687 as f64) * 0.3) / sy_3808) + 50.0)))) + ((if ((((if (i_4_7706 != 0) { 1 } else { (-1) }) as f64) * f_3800.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3806 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7687 = y_5_7687 + 1;
                }
                x_4_7691 = x_4_7691 + 1;
            }
            i_4_7706 = i_4_7706 + 1;
        }
        m_3828.F_.set(Ta::<f32>::new(((w_3809 * h_3810) as f64)));;
        i_5_7707 = 0;;
        'l13: while (i_5_7707 < 2) {
            if !tr(m_3828.L_.r().get(i_5_7707)) {
                y_6_7688 = 0;;
                'l14: while (y_6_7688 < h_3810) {
                    'c14: {
                        x_5_7692 = 0;;
                        'l15: while ((x_5_7692 < w_3809) && (A_3825.get((((y_6_7688 + 1) * s_3811) + (if (i_5_7707 != 0) { (w_3809 - x_5_7692) } else { (x_5_7692 + 1) }))) < 0.3)) {
                            m_3828.F_.r().seti(((y_6_7688 * w_3809) + (if (i_5_7707 != 0) { ((w_3809 - 1) - x_5_7692) } else { x_5_7692 })), 1);;
                            x_5_7692 = x_5_7692 + 1;
                        }
                        if (x_5_7692 >= w_3809) {
                            break 'c14;
                        }
                        j_4_7713 = 0;;
                        'l16: while ((j_4_7713 < 26) && ((x_5_7692 + j_4_7713) < w_3809)) {
                            c_5_7698 = (if (i_5_7707 != 0) { (((w_3809 - 1) - x_5_7692) - j_4_7713) } else { (x_5_7692 + j_4_7713) });;
                            g_8_7723 = ((0.45 + (self.f_nz_591(((((c_5_7698 as f64) * 0.09) / sx_3807) + ((i_5_7707 * 40) as f64)), ((((y_6_7688 as f64) * 0.34) / sy_3808) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7698 as f64) * 0.3) / sx_3807), ((((y_6_7688 as f64) * 0.8) / sy_3808) + 90.0)) * 0.35));;
                            { let t24 = m_3828.F_.get(); let t25 = ((y_6_7688 * w_3809) + c_5_7698); let t26 = m::max(m_3828.F_.r().get(((y_6_7688 * w_3809) + c_5_7698)), (1.0 - self.f_cl_590_0((((j_4_7713 as f64) - (sx_3807 * ((6.5 * self.f_cl_590_2(g_8_7723, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7688 as f64) / sy_3808) - 25.5) - (2.0 * self.f_nz_591((((c_5_7698 as f64) * 0.1) / sx_3807), 7.0)))))) * self.f_cl_590_0(((((y_6_7688 as f64) / sy_3808) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_7713 = j_4_7713 + 1;
                        }
                    }
                    y_6_7688 = y_6_7688 + 1;
                }
            }
            i_5_7707 = i_5_7707 + 1;
        }
        m_3828.c_.set(k_3801.c_.get());;
        p_4_7710 = ((if fl_3812 { (148.0 - (k_3801.f_.get() + 10.0)) } else { (k_3801.f_.get() + 10.0) }) * sx_3807);;
        q_4_7716 = (f_3800.free_.get()[1] - f_3800.free_.get()[0]);;
        f_3800.rest_.set(((((f_3800.free_.get()[0] + f_3800.free_.get()[1]) / 2.0) - p_4_7710) + (((v3_3805 - 0.5) * q_4_7716) * 0.4)));;
        lo_3_7731 = ((f_3800.x1_.get() - (w_3809 as f64)) + 4.0);;
        hi_3_7729 = (f_3800.x0_.get() - 4.0);;
        if !tr(k_3801.c_.get()) {
            lo_3_7731 = { let a_ = f_3800.rest_.get(); hi_3_7729 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3800.rest_.get(), lo_3_7731, hi_3_7729))) as f64); f_3800.rest_.set(t27); };
        m_3828.Y_.set((i64f(m::round(((f_3800.base_.get() - (30.0 * sy_3808)) + ((v2_3804 - 0.5) * 1.6)))) as f64));;
        f_3800.row_.set(0.0);;
        f_3800.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3740: i64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { (a_3741 as f64) } else { (if ((v_3740 as f64) > b_3742) { b_3742 } else { (v_3740 as f64) }) });
    }

    fn f_step_599(&self, f_3834: &R<S25>, w_3835: f64, t_3836: f64) -> R<S25> {
        let mut dt_3837: f64 = f64::NAN;
        let mut u_3838: f64 = f64::NAN;
        let mut i_3839: f64 = f64::NAN;
        let mut p_3840: f64 = f64::NAN;
        let mut a_3841: f64 = f64::NAN;
        let mut m_3842: R<S30> = <R<S30>>::u();
        let mut k_3843: f64 = f64::NAN;
        let mut x_3844: f64 = f64::NAN;
        let mut n_3845: f64 = f64::NAN;
        let mut w_2_7732: f64 = f64::NAN;
        let mut p_2_7733: i64 = 0;
        let mut p_3_7734: f64 = f64::NAN;
        let mut p_4_7735: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_7736: i64 = 0;
        let mut a_3_7737: f64 = f64::NAN;
        let mut u_2_7738: f64 = f64::NAN;
        let mut u_3_7739: f64 = f64::NAN;
        let mut u_4_7740: f64 = f64::NAN;
        let mut i_3_7742: i64 = 0;
        let mut k_3_7744: f64 = f64::NAN;
        let mut k_4_7745: f64 = f64::NAN;
        dt_3837 = (t_3836 - f_3834.t_.get());
        f_3834.t_.set(t_3836);;
        if !((dt_3837 > 0.0) && (dt_3837 < 0.3)) {
            dt_3837 = (if (dt_3837 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_7732 = self.f_cl_590_0(w_3835, 0, 1);;
        if !tr(f_3834.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3834.w_.set(t2); t2 }; f_3834.bolt_.set(t1); t1 }; f_3834.flash_.set(t0); };
            if (w_2_7732 < 0.004) {
                f_3834.born_.set(1.0);;
                return f_3834.clone();
            }
            f_3834.on_.set(1.0);;
            {  let t3 = f_3834.storm_.get(); let n_ = t3 + 1.0; f_3834.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3834.id_.get(), f_3834.storm_.get(), f_3834.only_.get()); f_3834.kind_.set(t4); };
            f_3834.side_.set(1.0);;
            f_3834.clk_.set(1e-9);;
            f_3834.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3834.id_.get(), f_3834.storm_.get()) * 1.6)); f_3834.tb_.set(t5); };
            f_3834.ub_.set(9.01);;
            f_3834.bid_.set(-1.0);;
            f_3834.u_.set((if tr(f_3834.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_7732) + 1e-9) }));;
            self.f_fit_598(&f_3834);
        }
        m_3842 = f_3834.m_.get();;
        f_3834.born_.set(1.0);;
        p_3840 = (1.0 - w_2_7732);;
        a_3841 = (dt_3837 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3840 - f_3834.u_.get()))))), ((0.03 + (0.7 * (if (f_3834.side_.get() > 0.0) { (1.03 - f_3834.u_.get()) } else { (f_3834.u_.get() + 0.02) }))) + (if (f_3834.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3834.u_.set((if (p_3840 > f_3834.u_.get()) { m::min(p_3840, (f_3834.u_.get() + a_3841)) } else { m::max(p_3840, (f_3834.u_.get() - a_3841)) }));;
        f_3834.w_.set(w_2_7732);;
        u_3838 = self.f_cl_590_0(((f_3834.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3838 >= 0.999) && (w_2_7732 < 0.004)) {
            f_3834.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3834.bolt_.set(t7); t7 }; f_3834.flash_.set(t6); };
            return f_3834.clone();
        }
        f_3834.sl_.set(u_3838);;
        if (u_3838 == 0.0) {
            f_3834.side_.set(-1.0);;
        }
        n_3845 = (f_3834.from_.get() * f_3834.side_.get());;
        f_3834.X_.set(((f_3834.rest_.get() + (if (n_3845 < 0.0) { ((-u_3838) * ((((f_3834.rest_.get() + m_3842.w_.get()) + m_3842.L_.r().get(1)) - f_3834.x0_.get()) + 1.0)) } else { (u_3838 * (((f_3834.x1_.get() - f_3834.rest_.get()) + m_3842.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3838) * 1.8) * m::sin(((t_3836 * 0.045) + f_3834.id_.get())))));;
        if ((w_2_7732 > 0.8) && (u_3838 < 0.2)) {
            {  let t8 = f_3834.clk_.get(); let t9 = (t8 + dt_3837); f_3834.clk_.set(t9);  };
        }
        {  let t10 = f_3834.ub_.get(); let t11 = (t10 + dt_3837); f_3834.ub_.set(t11);  };
        if (((f_3834.clk_.get() >= f_3834.tb_.get()) && (w_2_7732 > 0.8)) && (u_3838 < 0.2)) {
            i_3839 = ((f_3834.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3834.id_.get() + 5.0), f_3834.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3834.tb_.get(); let t13 = (t12 + self.g_GAP_3711.getf(i_3839)); f_3834.tb_.set(t13);  };
            f_3834.bs_.set(i_3839);;
            f_3834.ub_.set(0.0);;
            k_3843 = f_3834.last_.get();;
            a_2_7736 = 0;;
            'l1: while (a_2_7736 < 6) {
                x_3844 = (0.08 + (0.84 * self.f_hs_588_1(((f_3834.id_.get() + (f_3834.storm_.get() * 7.0)) + ((a_2_7736 * 3) as f64)), f_3834.nb_.get())));;
                if (m::abs((x_3844 - k_3843)) > 0.2) {
                    p_2_7733 = i64f(m::round(((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))) - f_3834.X_.get())));;
                    if (((p_2_7733 > 0) && ((p_2_7733 as f64) < m_3842.w_.get())) && (((m_3842.by_.r().geti(p_2_7733) - m_3842.ty_.r().geti(p_2_7733)) as f64) > (5.0 * m_3842.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_7736 = a_2_7736 + 1;
            }
            f_3834.last_.set(x_3844);;
            f_3834.px_.set((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))));;
            p_3_7734 = self.f_cl_590_4(i64f(m::round((f_3834.px_.get() - f_3834.X_.get()))), 0, (m_3842.w_.get() - 1.0));;
            {  let t14 = (if (m_3842.by_.r().getif(p_3_7734) < 0) { (f_3834.base_.get() - (8.0 * m_3842.sy_.get())) } else { ((m_3842.Y_.get() + (m_3842.ty_.r().getif(p_3_7734) as f64)) + (((m_3842.by_.r().getif(p_3_7734) - m_3842.ty_.r().getif(p_3_7734)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3834.nb_.get(), f_3834.id_.get()))))) }); f_3834.py_.set(t14); };
            {  let t15 = f_3834.nb_.get(); let n_ = t15 + 1.0; f_3834.nb_.set(n_);  };
        }
        a_3_7737 = 0.0;;
        f_3834.bolt_.set(1e-9);;
        if (f_3834.ub_.get() < 2.4) {
            p_4_7735 = self.g_PUL_3713.getf(((((f_3834.nb_.get() * 2.0) + f_3834.id_.get()) + f_3834.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                p_4_7735 = self.g_PUL_3713.get(((i32f(f_3834.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_7742 = 0;;
            'l2: while (i_3_7742 < p_4_7735.len()) {
                'c2: {
                    u_2_7738 = (f_3834.ub_.get() - p_4_7735.at(i_3_7742)[0]);;
                    if (u_2_7738 < 0.0) {
                        break 'c2;
                    }
                    u_3_7739 = ((if (u_2_7738 < 0.07) { (u_2_7738 / 0.07) } else { m::exp(((-(u_2_7738 - 0.07)) * 4.2)) }) * p_4_7735.at(i_3_7742)[1]);;
                    if (u_3_7739 >= a_3_7737) {
                        a_3_7737 = u_3_7739;;
                        {  let t16 = ((if (((i_3_7742 != 0) && same(f_3834.bid_.get(), f_3834.nb_.get())) && tr(f_3834.pn_.get())) { f_3834.bx_.get() } else { f_3834.px_.get() }) + (((self.f_hs_588_0(f_3834.nb_.get(), i_3_7742) - 0.5) * 17.0) * m_3842.sx_.get())); f_3834.fx_.set(t16); };
                        {  let t17 = (f_3834.py_.get() + (((self.f_hs_588_0(f_3834.nb_.get(), (i_3_7742 + 5)) - 0.5) * 6.0) * m_3842.sy_.get())); f_3834.fy_.set(t17); };
                    }
                }
                i_3_7742 = i_3_7742 + 1;
            }
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                u_4_7740 = ((f_3834.ub_.get() - p_4_7735.at(1)[0]) - 0.03);;
                k_3_7744 = (0.11 + (0.09 * self.f_hs_588_0(f_3834.nb_.get(), 9)));;
                if (u_4_7740 >= 0.0) {
                    f_3834.bolt_.set((if (u_4_7740 < k_3_7744) { 1.0 } else { m::exp(((-(u_4_7740 - k_3_7744)) * 6.0)) }));;
                }
                if (f_3834.bolt_.get() < 0.03) {
                    f_3834.bolt_.set(1e-9);;
                }
            }
        }
        k_4_7745 = (self.f_cl_590_0(((w_2_7732 - 0.7) * 5.0), 0, 1) * f_3834.gain_.get());;
        f_3834.flash_.set((if (a_3_7737 < 0.02) { 1e-9 } else { (a_3_7737 * k_4_7745) }));;
        {  let t18 = f_3834.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_7745)); f_3834.bolt_.set(t19);  };
        return f_3834.clone();
    }

    fn f_mix_615(&self, a_4148: &Arr<f64>, b_4149: &Arr<f64>, t_4150: f64) -> Arr<f64> {
        let mut a_4148 = a_4148.clone();
        let mut b_4149 = b_4149.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4148.get(0) + ((b_4149.get(0) - a_4148.get(0)) * t_4150)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4148.get(1) + ((b_4149.get(1) - a_4148.get(1)) * t_4150)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4148.get(2) + ((b_4149.get(2) - a_4148.get(2)) * t_4150)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_span_616_0(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: &Arr<f64>, a_4155: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_4151 = x0_4151;
        let mut x1_4152 = x1_4152;
        let mut i_4156: f64 = f64::NAN;
        let mut e_4157: f64 = f64::NAN;
        let mut r_4158: f64 = f64::NAN;
        let mut g_4159: f64 = f64::NAN;
        let mut b_4160: f64 = f64::NAN;
        if (((y_4153 as f64) < self.g_clip_6.y0_.get()) || ((y_4153 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        if (x0_4151 < self.g_clip_6.x0_.get()) {
            x0_4151 = self.g_clip_6.x0_.get();;
        }
        if (x1_4152 > self.g_clip_6.x1_.get()) {
            x1_4152 = self.g_clip_6.x1_.get();;
        }
        i_4156 = ((((y_4153 * 128) as f64) + x0_4151) * 3.0);
        e_4157 = ((((y_4153 * 128) as f64) + x1_4152) * 3.0);
        r_4158 = c_4154.get(0);
        g_4159 = c_4154.get(1);
        b_4160 = c_4154.get(2);
        if (a_4155 >= 1) {
            'l1: while (i_4156 < e_4157) {
                l_g_fb_5.setf(i_4156, r_4158);;
                l_g_fb_5.setf((i_4156 + 1.0), g_4159);;
                l_g_fb_5.setf((i_4156 + 2.0), b_4160);;
                i_4156 = (i_4156 + 3.0);;
            }
        } else {
            'l2: while (i_4156 < e_4157) {
                l_g_fb_5.setf(i_4156, (((l_g_fb_5.getif(i_4156) as f64) + ((r_4158 - (l_g_fb_5.getif(i_4156) as f64)) * (a_4155 as f64))) + 0.5));;
                l_g_fb_5.setf((i_4156 + 1.0), (((l_g_fb_5.getif((i_4156 + 1.0)) as f64) + ((g_4159 - (l_g_fb_5.getif((i_4156 + 1.0)) as f64)) * (a_4155 as f64))) + 0.5));;
                l_g_fb_5.setf((i_4156 + 2.0), (((l_g_fb_5.getif((i_4156 + 2.0)) as f64) + ((b_4160 - (l_g_fb_5.getif((i_4156 + 2.0)) as f64)) * (a_4155 as f64))) + 0.5));;
                i_4156 = (i_4156 + 3.0);;
            }
        }
    }

    fn f_hsh_622_0(&self, n_4188: f64) -> f64 {
        let mut n_2_7860: f64 = f64::NAN;
        n_2_7860 = (m::sin(((n_4188 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7860 - (i64f(m::floor(n_2_7860)) as f64));
    }

    fn f_hsh_622_1(&self, n_4188: i64) -> f64 {
        let mut n_2_7860: f64 = f64::NAN;
        n_2_7860 = (m::sin((((n_4188 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7860 - (i64f(m::floor(n_2_7860)) as f64));
    }

    fn f_span_616_1(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: [f64; 3], a_4155: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_4151 = x0_4151;
        let mut x1_4152 = x1_4152;
        let mut i_4156: f64 = f64::NAN;
        let mut e_4157: f64 = f64::NAN;
        let mut r_4158: f64 = f64::NAN;
        let mut g_4159: f64 = f64::NAN;
        let mut b_4160: f64 = f64::NAN;
        if (((y_4153 as f64) < self.g_clip_6.y0_.get()) || ((y_4153 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        if (x0_4151 < self.g_clip_6.x0_.get()) {
            x0_4151 = self.g_clip_6.x0_.get();;
        }
        if (x1_4152 > self.g_clip_6.x1_.get()) {
            x1_4152 = self.g_clip_6.x1_.get();;
        }
        i_4156 = ((((y_4153 * 128) as f64) + x0_4151) * 3.0);
        e_4157 = ((((y_4153 * 128) as f64) + x1_4152) * 3.0);
        r_4158 = c_4154[0];
        g_4159 = c_4154[1];
        b_4160 = c_4154[2];
        if (a_4155 >= 1.0) {
            'l1: while (i_4156 < e_4157) {
                l_g_fb_5.setf(i_4156, r_4158);;
                l_g_fb_5.setf((i_4156 + 1.0), g_4159);;
                l_g_fb_5.setf((i_4156 + 2.0), b_4160);;
                i_4156 = (i_4156 + 3.0);;
            }
        } else {
            'l2: while (i_4156 < e_4157) {
                l_g_fb_5.setf(i_4156, (((l_g_fb_5.getif(i_4156) as f64) + ((r_4158 - (l_g_fb_5.getif(i_4156) as f64)) * a_4155)) + 0.5));;
                l_g_fb_5.setf((i_4156 + 1.0), (((l_g_fb_5.getif((i_4156 + 1.0)) as f64) + ((g_4159 - (l_g_fb_5.getif((i_4156 + 1.0)) as f64)) * a_4155)) + 0.5));;
                l_g_fb_5.setf((i_4156 + 2.0), (((l_g_fb_5.getif((i_4156 + 2.0)) as f64) + ((b_4160 - (l_g_fb_5.getif((i_4156 + 2.0)) as f64)) * a_4155)) + 0.5));;
                i_4156 = (i_4156 + 3.0);;
            }
        }
    }

    fn f_px_617_0(&self, x_4161: f64, y_4162: f64, c_4163: [f64; 3], a_4164: f64) {
        let mut c_4163 = c_4163;
        let mut a_4164 = a_4164;
        let mut x_2_7852: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_7852 = ((i32f((x_4161 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_7852 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7852 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_1((x_2_7852 as f64), ((x_2_7852 + 1) as f64), ((i32f((y_4162 + 512.0)) | i32i(0)) - 512), c_4163, a_4164);
    }

    fn f_addpx_621(&self, x_4182: i64, y_4183: i64, c_4184: &Arr<f64>, a_4185: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4184 = c_4184.clone();
        let mut i_4186: i64 = 0;
        let mut v_4187: f64 = f64::NAN;
        let mut x_2_7856: i64 = 0;
        let mut y_2_7857: i64 = 0;
        let mut v_2_7858: f64 = f64::NAN;
        let mut v_3_7859: f64 = f64::NAN;
        x_2_7856 = ((i32i((x_4182 + 512)) | i32i(0)) - 512);;
        y_2_7857 = ((i32i((y_4183 + 512)) | i32i(0)) - 512);;
        if (((((x_2_7856 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7856 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7857 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7857 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4186 = (((y_2_7857 * 128) + x_2_7856) * 3);
        v_4187 = ((l_g_fb_5.geti(i_4186) as f64) + (c_4184.get(0) * a_4185));;
        l_g_fb_5.set(i_4186, (if (v_4187 > 255.0) { 255.0 } else { v_4187 }));;
        v_2_7858 = ((l_g_fb_5.geti((i_4186 + 1)) as f64) + (c_4184.get(1) * a_4185));;
        l_g_fb_5.set((i_4186 + 1), (if (v_2_7858 > 255.0) { 255.0 } else { v_2_7858 }));;
        v_3_7859 = ((l_g_fb_5.geti((i_4186 + 2)) as f64) + (c_4184.get(2) * a_4185));;
        l_g_fb_5.set((i_4186 + 2), (if (v_3_7859 > 255.0) { 255.0 } else { v_3_7859 }));;
    }

    fn f_pool_642_0(&self, cx_4347: i64, cy_4348: f64, r_4349: i64, col_4350: &Arr<f64>, a_4351: f64) {
        let mut x_4352: i64 = 0;
        let mut y_4353: i64 = 0;
        let mut d_4354: f64 = f64::NAN;
        let mut col_2_7904: Arr<f64> = <Arr<f64>>::u();
        if (a_4351 < 0.02) {
            return;
        }
        col_2_7904 = self.f_C_1(&col_4350);;
        y_4353 = i64f(m::floor((cy_4348 - (r_4349 as f64))));;
        'l1: while ((y_4353 as f64) <= (cy_4348 + (r_4349 as f64))) {
            x_4352 = (cx_4347 - r_4349);;
            'l2: while (x_4352 <= (cx_4347 + r_4349)) {
                d_4354 = (1.0 - (((((x_4352 - cx_4347) * (x_4352 - cx_4347)) as f64) + (((y_4353 as f64) - cy_4348) * ((y_4353 as f64) - cy_4348))) / ((r_4349 * r_4349) as f64)));;
                if (d_4354 > 0.0) {
                    self.f_addpx_621(x_4352, y_4353, &col_2_7904, ((a_4351 * d_4354) * d_4354));
                }
                x_4352 = x_4352 + 1;
            }
            y_4353 = y_4353 + 1;
        }
    }

    fn f_span_616_2(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: &Arr<f64>, a_4155: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_4151 = x0_4151;
        let mut x1_4152 = x1_4152;
        let mut i_4156: f64 = f64::NAN;
        let mut e_4157: f64 = f64::NAN;
        let mut r_4158: f64 = f64::NAN;
        let mut g_4159: f64 = f64::NAN;
        let mut b_4160: f64 = f64::NAN;
        if (((y_4153 as f64) < self.g_clip_6.y0_.get()) || ((y_4153 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        if (x0_4151 < self.g_clip_6.x0_.get()) {
            x0_4151 = self.g_clip_6.x0_.get();;
        }
        if (x1_4152 > self.g_clip_6.x1_.get()) {
            x1_4152 = self.g_clip_6.x1_.get();;
        }
        i_4156 = ((((y_4153 * 128) as f64) + x0_4151) * 3.0);
        e_4157 = ((((y_4153 * 128) as f64) + x1_4152) * 3.0);
        r_4158 = c_4154.get(0);
        g_4159 = c_4154.get(1);
        b_4160 = c_4154.get(2);
        if (a_4155 >= 1.0) {
            'l1: while (i_4156 < e_4157) {
                l_g_fb_5.setf(i_4156, r_4158);;
                l_g_fb_5.setf((i_4156 + 1.0), g_4159);;
                l_g_fb_5.setf((i_4156 + 2.0), b_4160);;
                i_4156 = (i_4156 + 3.0);;
            }
        } else {
            'l2: while (i_4156 < e_4157) {
                l_g_fb_5.setf(i_4156, (((l_g_fb_5.getif(i_4156) as f64) + ((r_4158 - (l_g_fb_5.getif(i_4156) as f64)) * a_4155)) + 0.5));;
                l_g_fb_5.setf((i_4156 + 1.0), (((l_g_fb_5.getif((i_4156 + 1.0)) as f64) + ((g_4159 - (l_g_fb_5.getif((i_4156 + 1.0)) as f64)) * a_4155)) + 0.5));;
                l_g_fb_5.setf((i_4156 + 2.0), (((l_g_fb_5.getif((i_4156 + 2.0)) as f64) + ((b_4160 - (l_g_fb_5.getif((i_4156 + 2.0)) as f64)) * a_4155)) + 0.5));;
                i_4156 = (i_4156 + 3.0);;
            }
        }
    }

    fn f_px_617_1(&self, x_4161: i64, y_4162: i64, c_4163: &Arr<f64>, a_4164: f64) {
        let mut c_4163 = c_4163.clone();
        let mut a_4164 = a_4164;
        let mut x_2_7852: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_7852 = ((i32i((x_4161 + 512)) | i32i(0)) - 512);;
        if (((x_2_7852 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7852 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_2((x_2_7852 as f64), ((x_2_7852 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), &c_4163, a_4164);
    }

    fn f_ell_638_0(&self, cx_4295: i64, cy_4296: f64, rx_4297: f64, ry_4298: f64, col_4299: &Arr<f64>, a_4300: f64) {
        let mut m_4301: f64 = f64::NAN;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_7882: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7883: f64 = f64::NAN;
        a_2_7883 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_7882 = self.f_C_1(&col_4299);;
        m_4301 = m::min(rx_4297, ry_4298);
        x0_4304 = i64f(m::floor((((cx_4295 as f64) - rx_4297) - 1.0)));
        x1_4305 = i64f(m::ceil((((cx_4295 as f64) + rx_4297) + 1.0)));
        y0_4306 = i64f(m::floor(((cy_4296 - ry_4298) - 1.0)));
        y1_4307 = i64f(m::ceil(((cy_4296 + ry_4298) + 1.0)));
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - (cx_4295 as f64)) / rx_4297);
                v_4309 = ((((y_4303 as f64) + 0.5) - cy_4296) / ry_4298);
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * m_4301) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617_1(x_4302, y_4303, &col_2_7882, (if (d_4310 >= 1.0) { a_2_7883 } else { (d_4310 * a_2_7883) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_ell_638_1(&self, cx_4295: f64, cy_4296: f64, rx_4297: f64, ry_4298: f64, col_4299: &Arr<f64>, a_4300: f64) {
        let mut m_4301: f64 = f64::NAN;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_7882: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7883: f64 = f64::NAN;
        a_2_7883 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_7882 = self.f_C_1(&col_4299);;
        m_4301 = m::min(rx_4297, ry_4298);
        x0_4304 = i64f(m::floor(((cx_4295 - rx_4297) - 1.0)));
        x1_4305 = i64f(m::ceil(((cx_4295 + rx_4297) + 1.0)));
        y0_4306 = i64f(m::floor(((cy_4296 - ry_4298) - 1.0)));
        y1_4307 = i64f(m::ceil(((cy_4296 + ry_4298) + 1.0)));
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - cx_4295) / rx_4297);
                v_4309 = ((((y_4303 as f64) + 0.5) - cy_4296) / ry_4298);
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * m_4301) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617_1(x_4302, y_4303, &col_2_7882, (if (d_4310 >= 1.0) { a_2_7883 } else { (d_4310 * a_2_7883) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_T3_890(&self, d_6177: &Arr<f64>, u_6178: &Arr<f64>, n_6179: &Arr<f64>, TW3_6079: &Cell<[f64; 3]>) -> Arr<f64> {
        let mut d_2_8670: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_8671: Arr<f64> = <Arr<f64>>::u();
        let mut n_2_8672: Arr<f64> = <Arr<f64>>::u();
        d_2_8670 = self.f_C_1(&d_6177);;
        u_2_8671 = self.f_C_1(&u_6178);;
        n_2_8672 = self.f_C_1(&n_6179);;
        return Arr::<f64>::of(vec![(((d_2_8670.get(0) * TW3_6079.get()[0]) + (u_2_8671.get(0) * TW3_6079.get()[1])) + (n_2_8672.get(0) * TW3_6079.get()[2])), (((d_2_8670.get(1) * TW3_6079.get()[0]) + (u_2_8671.get(1) * TW3_6079.get()[1])) + (n_2_8672.get(1) * TW3_6079.get()[2])), (((d_2_8670.get(2) * TW3_6079.get()[0]) + (u_2_8671.get(2) * TW3_6079.get()[1])) + (n_2_8672.get(2) * TW3_6079.get()[2]))]);
    }

    fn f_mass_883(&self, cx_6033: f64, by_6034: i64, w_6035: f64, h_6036: f64, top_6037: &Arr<f64>, mid_6038: &Arr<f64>, bot_6039: &Arr<f64>, a_6040: i64, sd_6041: f64) {
        let mut x_6042: i64 = 0;
        let mut x0_6043: i64 = 0;
        let mut x1_6044: i64 = 0;
        let mut u_6045: f64 = f64::NAN;
        let mut e_6046: f64 = f64::NAN;
        let mut b1_6047: f64 = f64::NAN;
        let mut b2_6048: f64 = f64::NAN;
        let mut b3_6049: f64 = f64::NAN;
        let mut p_6050: f64 = f64::NAN;
        let mut y0_6051: f64 = f64::NAN;
        let mut y1_6052: f64 = f64::NAN;
        let mut yi_6053: i64 = 0;
        let mut n_6054: f64 = f64::NAN;
        let mut t1_6055: i64 = 0;
        let mut t2_6056: i64 = 0;
        let mut y_6057: i64 = 0;
        if ((w_6035 < 3.0) || (h_6036 < 1.0)) {
            return;
        }
        x0_6043 = i64f(m::floor((cx_6033 - (w_6035 / 2.0))));
        x1_6044 = i64f(m::ceil((cx_6033 + (w_6035 / 2.0))));
        x_6042 = x0_6043;;
        'l1: while (x_6042 < x1_6044) {
            'c1: {
                u_6045 = (((((x_6042 as f64) + 0.5) - cx_6033) / w_6035) + 0.5);
                if ((u_6045 <= 0.0) || (u_6045 >= 1.0)) {
                    break 'c1;
                }
                e_6046 = m::pow((1.0 - m::pow(m::abs(((2.0 * u_6045) - 1.0)), 6.0)), 0.5);
                b1_6047 = (1.0 - m::sq((((u_6045 - 0.4) - (sd_6041 * 0.1)) / 0.27)));
                b2_6048 = (1.0 - m::sq((((u_6045 - 0.72) - (sd_6041 * 0.06)) / 0.23)));
                b3_6049 = (1.0 - m::sq(((u_6045 - 0.17) / 0.17)));
                p_6050 = m::max(m::max(m::max((e_6046 * 0.3), m::sqrt(m::max(0.0, b1_6047))), (0.66 * m::sqrt(m::max(0.0, b2_6048)))), (0.5 * m::sqrt(m::max(0.0, b3_6049))));
                y0_6051 = ((by_6034 as f64) - (h_6036 * p_6050));
                y1_6052 = ((by_6034 as f64) + (e_6046 * (1.0 + (0.8 * m::sin(((u_6045 * 7.0) + (sd_6041 * 3.0)))))));
                yi_6053 = i64f(m::ceil(y0_6051));
                n_6054 = (y1_6052 - y0_6051);
                t1_6055 = i64f(m::round((y0_6051 + m::min((n_6054 * 0.36), 5.0))));
                t2_6056 = i64f(m::round((y1_6052 - m::min((n_6054 * 0.3), 3.5))));
                if ((yi_6053 as f64) > y0_6051) {
                    self.f_span_616_2((x_6042 as f64), ((x_6042 + 1) as f64), (yi_6053 - 1), &top_6037, (((yi_6053 as f64) - y0_6051) * (a_6040 as f64)));
                }
                y_6057 = yi_6053;
                'l2: while ((y_6057 as f64) <= y1_6052) {
                    self.f_span_616_0((x_6042 as f64), ((x_6042 + 1) as f64), y_6057, &(if (y_6057 < t1_6055) { top_6037.clone() } else { (if (y_6057 < t2_6056) { mid_6038.clone() } else { bot_6039.clone() }) }), a_6040);
                    y_6057 = y_6057 + 1;
                }
            }
            x_6042 = x_6042 + 1;
        }
    }

    fn f_rect_618_0(&self, x_4165: f64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_7854 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_7855 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_vl_620_0(&self, x_4177: f64, y_4178: i64, h_4179: i64, c_4180: &Arr<f64>, a_4181: f64) {
        self.f_rect_618_0(x_4177, y_4178, 1, h_4179, &c_4180, a_4181);
    }

    fn f_streak_884(&self, x0_6058: f64, y_6059: i64, w_6060: i64, h_6061: i64, c_6062: &Arr<f64>, a_6063: f64) {
        let mut x_6064: i64 = 0;
        let mut f_6065: f64 = f64::NAN;
        let mut n_6066: i64 = 0;
        x_6064 = 0;
        'l1: while (x_6064 < w_6060) {
            f_6065 = m::sin(((3.141592653589793 * ((x_6064 as f64) + 0.5)) / (w_6060 as f64)));
            n_6066 = 1.max(i64f(m::round(((h_6061 as f64) * f_6065))));
            self.f_vl_620_0((x0_6058 + (x_6064 as f64)), ((y_6059 - (i32i(n_6066) >> (1 & 31))) + i64f(m::round((1.4 * m::sin((((x_6064 as f64) * 0.05) + x0_6058)))))), n_6066, &c_6062, (a_6063 * m::min(1.0, (f_6065 * 1.6))));
            x_6064 = x_6064 + 1;
        }
    }

    fn f_rect_618_1(&self, x_4165: i64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: i64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if false {
            a_4170 = 1;;
        }
        if !(a_4170 > 0) {
            return;
        }
        x_2_7853 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_7854 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_7855 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_0((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_vl_620_1(&self, x_4177: i64, y_4178: i64, h_4179: i64, c_4180: &Arr<f64>, a_4181: i64) {
        self.f_rect_618_1(x_4177, y_4178, 1, h_4179, &c_4180, a_4181);
    }

    fn f_lum_601(&self, c_3879: &Arr<f64>) -> f64 {
        return ((((c_3879.get(0) * 0.3) + (c_3879.get(1) * 0.59)) + (c_3879.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3880: &R<S25>, hw_3881: [f64; 3], sky_3882: &Arr<Arr<f64>>, tones_3883: &Arr<Arr<f64>>) {
        let mut c_3884: Ta<f64> = <Ta<f64>>::u();
        let mut i_3885: i64 = 0;
        let mut n_3886: i64 = 0;
        let mut u_3887: f64 = f64::NAN;
        let mut k_3888: i64 = 0;
        let mut a_3889: Arr<f64> = <Arr<f64>>::u();
        let mut b_3890: Arr<f64> = <Arr<f64>>::u();
        let mut s_3891: f64 = f64::NAN;
        let mut g_3892: f64 = f64::NAN;
        let mut u_2_7762: f64 = f64::NAN;
        let mut u_4_7764: f64 = f64::NAN;
        let mut n_2_7766: i64 = 0;
        let mut n_3_7767: i64 = 0;
        c_3884 = f_3880.c_.get();
        i_3885 = 0;;
        'l1: while (i_3885 < 8) {
            if tones_3883.clone().some() {
                u_3887 = (((i_3885 as f64) / 7.0) * ((tones_3883.len() - 1) as f64));;
                k_3888 = (tones_3883.len() - 2).min(i64f(m::floor(u_3887)));;
                u_3887 = (u_3887 - (k_3888 as f64));;
                n_3886 = 0;;
                'l2: while (n_3886 < 3) {
                    c_3884.set(((i_3885 * 3) + n_3886), (tones_3883.at(k_3888).get(n_3886) + ((tones_3883.at((k_3888 + 1)).get(n_3886) - tones_3883.at(k_3888).get(n_3886)) * u_3887)));;
                    n_3886 = n_3886 + 1;
                }
            } else {
                n_2_7766 = 0;;
                'l3: while (n_2_7766 < 3) {
                    c_3884.set(((i_3885 * 3) + n_2_7766), (((vg(&self.g_RAMP_3710.at(0).at(i_3885), n_2_7766) * hw_3881[0]) + (vg(&self.g_RAMP_3710.at(1).at(i_3885), n_2_7766) * hw_3881[1])) + (vg(&self.g_RAMP_3710.at(2).at(i_3885), n_2_7766) * hw_3881[2])));;
                    n_2_7766 = n_2_7766 + 1;
                }
                if sky_3882.clone().some() {
                    a_3889 = sky_3882.get(0);;
                    b_3890 = sky_3882.get((sky_3882.len() - 1));;
                    f_3880.q_.r().set(0, c_3884.get((i_3885 * 3)));;
                    f_3880.q_.r().set(1, c_3884.get(((i_3885 * 3) + 1)));;
                    f_3880.q_.r().set(2, c_3884.get(((i_3885 * 3) + 2)));;
                    u_2_7762 = ((i_3885 as f64) / 7.0);;
                    g_3892 = (self.f_lum_601(&f_3880.q_.get()) / ((self.f_lum_601(&a_3889) * (1.0 - u_2_7762)) + (self.f_lum_601(&b_3890) * u_2_7762)));;
                    n_3_7767 = 0;;
                    'l4: while (n_3_7767 < 3) {
                        s_3891 = m::min(255.0, (((a_3889.get(n_3_7767) * (1.0 - u_2_7762)) + (b_3890.get(n_3_7767) * u_2_7762)) * g_3892));;
                        { let t0 = ((i_3885 * 3) + n_3_7767); let t1 = c_3884.get(t0); let t2 = (t1 + ((s_3891 - c_3884.get(((i_3885 * 3) + n_3_7767))) * f_3880.tint_.get())); c_3884.set(t0, t2);  };
                        n_3_7767 = n_3_7767 + 1;
                    }
                }
            }
            i_3885 = i_3885 + 1;
        }
        'l5: while (i_3885 < 11) {
            u_4_7764 = vg(&([0.5, 0.85, 1.0]), (i_3885 - 8));;
            c_3884.set((i_3885 * 3), (c_3884.get(21) + ((255.0 - c_3884.get(21)) * u_4_7764)));;
            c_3884.set(((i_3885 * 3) + 1), (c_3884.get(22) + ((251.0 - c_3884.get(22)) * u_4_7764)));;
            c_3884.set(((i_3885 * 3) + 2), (c_3884.get(23) + (((240.0 + (14.0 * hw_3881[2])) - c_3884.get(23)) * u_4_7764)));;
            i_3885 = i_3885 + 1;
        }
    }

    fn f_boil_600(&self, f_3846: &R<S25>, hw_3847: [f64; 3]) {
        let mut m_3848: R<S30> = <R<S30>>::u();
        let mut w_3849: f64 = f64::NAN;
        let mut h_3850: f64 = f64::NAN;
        let mut s_3851: f64 = f64::NAN;
        let mut A_3852: Ta<f32> = <Ta<f32>>::u();
        let mut H_3853: Ta<f32> = <Ta<f32>>::u();
        let mut U_3854: Ta<f32> = <Ta<f32>>::u();
        let mut r_3855: f64 = f64::NAN;
        let mut x_3856: i64 = 0;
        let mut y_3857: f64 = f64::NAN;
        let mut p_3858: f64 = f64::NAN;
        let mut q_3859: f64 = f64::NAN;
        let mut X_3860: f64 = f64::NAN;
        let mut Y_3861: f64 = f64::NAN;
        let mut i_3862: i64 = 0;
        let mut j_3863: i64 = 0;
        let mut u_3864: f64 = f64::NAN;
        let mut v_3865: f64 = f64::NAN;
        let mut a_3866: f64 = f64::NAN;
        let mut b_3867: f64 = f64::NAN;
        let mut c_3868: f64 = f64::NAN;
        let mut d_3869: f64 = f64::NAN;
        let mut e_3870: f64 = f64::NAN;
        let mut t_3871: f64 = f64::NAN;
        let mut fx_3872: f64 = f64::NAN;
        let mut fy_3873: f64 = f64::NAN;
        let mut ax_3874: f64 = f64::NAN;
        let mut ay_3875: f64 = f64::NAN;
        let mut hu_3876: f64 = f64::NAN;
        let mut hd_3877: f64 = f64::NAN;
        let mut g_3878: f64 = f64::NAN;
        let mut q_2_7749: f64 = f64::NAN;
        m_3848 = f_3846.m_.get();
        w_3849 = m_3848.w_.get();
        h_3850 = m_3848.h_.get();
        s_3851 = (w_3849 + 2.0);
        A_3852 = m_3848.A_.get();
        H_3853 = m_3848.H_.get();
        U_3854 = m_3848.U_.get();
        r_3855 = f_3846.row_.get();
        t_3871 = (f_3846.t_.get() + f_3846.id_.get());
        fx_3872 = (0.17 / m_3848.sx_.get());
        fy_3873 = (0.17 / m_3848.sy_.get());
        ax_3874 = (2.5 * m_3848.sx_.get());
        ay_3875 = (2.1 * m_3848.sy_.get());
        hu_3876 = hw_3847[1];
        hd_3877 = (hw_3847[0] + hw_3847[2]);
        y_3857 = (if tr(f_3846.fresh_.get()) { 0.0 } else { r_3855 });;
        'l1: while (y_3857 < h_3850) {
            g_3878 = (1.0 - ((0.6 * y_3857) / h_3850));;
            x_3856 = 0;;
            'l2: while ((x_3856 as f64) < w_3849) {
                'c2: {
                    p_3858 = ((y_3857 * w_3849) + (x_3856 as f64));;
                    q_3859 = ((((y_3857 + 1.0) * s_3851) + (x_3856 as f64)) + 1.0);;
                    if (((((A_3852.getf(q_3859) + A_3852.getf((q_3859 - 1.0))) + A_3852.getf((q_3859 + 1.0))) + A_3852.getf((q_3859 - s_3851))) + A_3852.getf((q_3859 + s_3851))) == 0.0) {
                        m_3848.a_.r().setif(p_3858, 0);;
                        break 'c2;
                    }
                    X_3860 = (((x_3856 + 1) as f64) + ((self.f_nz_591(((x_3856 as f64) * fx_3872), ((y_3857 * fy_3873) + (t_3871 * 0.1))) * ax_3874) * g_3878));;
                    Y_3861 = ((y_3857 + 1.0) + ((self.f_nz_591((((x_3856 as f64) * fx_3872) + 31.0), (((y_3857 * fy_3873) + (t_3871 * 0.13)) + 9.0)) * ay_3875) * g_3878));;
                    if (X_3860 < 1.0) {
                        X_3860 = 1.0;;
                    } else {
                        if (X_3860 > w_3849) {
                            X_3860 = w_3849;;
                        }
                    }
                    if (Y_3861 < 1.0) {
                        Y_3861 = 1.0;;
                    } else {
                        if (Y_3861 > h_3850) {
                            Y_3861 = h_3850;;
                        }
                    }
                    i_3862 = (i32f(X_3860) | i32i(0));;
                    j_3863 = (i32f(Y_3861) | i32i(0));;
                    u_3864 = (X_3860 - (i_3862 as f64));;
                    v_3865 = (Y_3861 - (j_3863 as f64));;
                    q_2_7749 = (((j_3863 as f64) * s_3851) + (i_3862 as f64));;
                    a_3866 = ((A_3852.getf(q_2_7749) * (1.0 - u_3864)) * (1.0 - v_3865));;
                    b_3867 = ((A_3852.getf((q_2_7749 + 1.0)) * u_3864) * (1.0 - v_3865));;
                    c_3868 = ((A_3852.getf((q_2_7749 + s_3851)) * (1.0 - u_3864)) * v_3865);;
                    d_3869 = ((A_3852.getf(((q_2_7749 + s_3851) + 1.0)) * u_3864) * v_3865);;
                    e_3870 = (((a_3866 + b_3867) + c_3868) + d_3869);;
                    if (e_3870 < 0.05) {
                        m_3848.a_.r().setif(p_3858, 0);;
                        break 'c2;
                    }
                    m_3848.a_.r().setf(p_3858, (if (e_3870 > 0.72) { 1.0 } else { ((e_3870 - 0.05) * 1.49) }));;
                    m_3848.t_.r().setf(p_3858, (((((((H_3853.getf(q_2_7749) * a_3866) + (H_3853.getf((q_2_7749 + 1.0)) * b_3867)) + (H_3853.getf((q_2_7749 + s_3851)) * c_3868)) + (H_3853.getf(((q_2_7749 + s_3851) + 1.0)) * d_3869)) * hd_3877) + (((((U_3854.getf(q_2_7749) * a_3866) + (U_3854.getf((q_2_7749 + 1.0)) * b_3867)) + (U_3854.getf((q_2_7749 + s_3851)) * c_3868)) + (U_3854.getf(((q_2_7749 + s_3851) + 1.0)) * d_3869)) * hu_3876)) / e_3870));;
                }
                x_3856 = x_3856 + 1;
            }
            y_3857 = (y_3857 + ((if tr(f_3846.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3846.row_.set(((r_3855 + 1.0) % 3.0));;
        f_3846.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3893: &R<S25>, x_3894: i64) -> f64 {
        return f_3893.ground_.get();
    }

    fn f_rain_604(&self, f_3895: &R<S25>, buf_3896: &Ta<u8>, bw_3897: f64, bh_3898: f64, X_3899: i64, mask_3900: &Arr<f64>) {
        let mut m_3901: R<S30> = <R<S30>>::u();
        let mut R_3902: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3903: i64 = 0;
        let mut x_3904: i64 = 0;
        let mut y_3905: f64 = f64::NAN;
        let mut r_3906: [f64; 4] = <[f64; 4]>::u();
        let mut a_3907: f64 = f64::NAN;
        let mut e_3908: f64 = f64::NAN;
        let mut j_3909: f64 = f64::NAN;
        let mut d_3910: i64 = 0;
        let mut xs_3911: i64 = 0;
        let mut x0_3912: f64 = f64::NAN;
        let mut x1_3913: f64 = f64::NAN;
        let mut sl_3914: f64 = f64::NAN;
        let mut n_3915: f64 = f64::NAN;
        let mut c_3916: Ta<f64> = <Ta<f64>>::u();
        let mut K_3917: f64 = f64::NAN;
        m_3901 = f_3895.m_.get();
        R_3902 = m_3901.rn_.get();
        c_3916 = f_3895.c_.get();
        K_3917 = (148.0 * m_3901.sx_.get());
        i_3903 = 0;;
        'l1: while (i_3903 < R_3902.len()) {
            r_3906 = R_3902.get(i_3903);;
            x0_3912 = ((if m_3901.fl_.get() { (((148 - 10) as f64) - r_3906[1]) } else { (r_3906[0] + 10.0) }) * m_3901.sx_.get());;
            x1_3913 = ((if m_3901.fl_.get() { (((148 - 10) as f64) - r_3906[0]) } else { (r_3906[1] + 10.0) }) * m_3901.sx_.get());;
            sl_3914 = (((if m_3901.fl_.get() { (-1) } else { 1 }) as f64) * r_3906[3]);;
            x_3904 = i64f(m::ceil(x0_3912));;
            'l2: while (((x_3904 as f64) < x1_3913) && ((x_3904 as f64) < K_3917)) {
                'c2: {
                    if (m_3901.by_.r().geti(x_3904) < 0) {
                        break 'c2;
                    }
                    e_3908 = ((m::min(m::min(1.0, ((((x_3904 as f64) - x0_3912) + 1.0) / (7.0 * m_3901.sx_.get()))), ((x1_3913 - (x_3904 as f64)) / (7.0 * m_3901.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3904 as f64) * 0.23) / m_3901.sx_.get()) + 7.0), ((f_3895.t_.get() * 0.14) + ((i_3903 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3904 as f64) * 0.7), ((f_3895.t_.get() * 0.3) + 20.0))))) * f_3895.rain_.get());;
                    if (e_3908 <= 0.02) {
                        break 'c2;
                    }
                    y_3905 = (m_3901.Y_.get() + (m_3901.by_.r().geti(x_3904) as f64));;
                    n_3915 = m::min((r_3906[2] * m_3901.sy_.get()), ((self.f_gnd_603_0(&f_3895, (x_3904 + X_3899)) - y_3905) + 1.0));;
                    d_3910 = 0;;
                    'l3: while ((d_3910 as f64) < n_3915) {
                        'c3: {
                            xs_3911 = ((X_3899 + x_3904) - i64f(m::round(((((y_3905 + (d_3910 as f64)) - m_3901.Y_.get()) - (26.0 * m_3901.sy_.get())) * sl_3914))));;
                            if (((((((xs_3911 as f64) < f_3895.x0_.get()) || ((xs_3911 as f64) >= f_3895.x1_.get())) || ((y_3905 + (d_3910 as f64)) < f_3895.y0_.get())) || ((y_3905 + (d_3910 as f64)) >= f_3895.y1_.get())) || ((y_3905 + (d_3910 as f64)) >= bh_3898)) || (mask_3900.clone().some() && !tr(mask_3900.getf((((y_3905 + (d_3910 as f64)) * bw_3897) + (xs_3911 as f64)))))) {
                                break 'c3;
                            }
                            a_3907 = (e_3908 * (1.0 - ((d_3910 as f64) / n_3915)));;
                            j_3909 = ((((y_3905 + (d_3910 as f64)) * bw_3897) + (xs_3911 as f64)) * 3.0);;
                            { let t0 = j_3909; let t1 = buf_3896.getif(t0); let t2 = ((t1 as f64) + ((c_3916.get(6) - (buf_3896.getif(j_3909) as f64)) * a_3907)); buf_3896.setf(t0, t2);  };
                            { let t3 = (j_3909 + 1.0); let t4 = buf_3896.getif(t3); let t5 = ((t4 as f64) + ((c_3916.get(7) - (buf_3896.getif((j_3909 + 1.0)) as f64)) * a_3907)); buf_3896.setf(t3, t5);  };
                            { let t6 = (j_3909 + 2.0); let t7 = buf_3896.getif(t6); let t8 = ((t7 as f64) + ((c_3916.get(8) - (buf_3896.getif((j_3909 + 2.0)) as f64)) * a_3907)); buf_3896.setf(t6, t8);  };
                        }
                        d_3910 = d_3910 + 1;
                    }
                }
                x_3904 = x_3904 + 1;
            }
            i_3903 = i_3903 + 1;
        }
    }

    fn f_R_607(&self, sd_3924: f64, r_3935: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3924, (50 + { let o_ = r_3935.get(); r_3935.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3949: i64, y_3950: f64, a_3951: f64, f_3918: &R<S25>) {
        if (f_3918.pn_.get() < 200.0) {
            f_3918.pp_.r().setif((f_3918.pn_.get() * 2.0), x_3949);;
            f_3918.pp_.r().setf(((f_3918.pn_.get() * 2.0) + 1.0), y_3950);;
            { let t0 = f_3918.pa_.get(); let t2 = {  let t1 = f_3918.pn_.get(); let n_ = t1 + 1.0; f_3918.pn_.set(n_); t1 }; let t3 = a_3951; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3918: &R<S25>, X_3919: i64, bw_3920: f64, bh_3921: f64, mask_3922: &Arr<f64>) {
        let mut m_3923: R<S30> = <R<S30>>::u();
        let mut sd_3924: f64 = f64::NAN;
        let mut i_3925: i64 = 0;
        let mut k_3926: i64 = 0;
        let mut x_3927: i64 = 0;
        let mut y_3928: f64 = f64::NAN;
        let mut y0_3929: f64 = f64::NAN;
        let mut g_3930: f64 = f64::NAN;
        let mut n_3931: i64 = 0;
        let mut d_3932: i64 = 0;
        let mut v_3933: f64 = f64::NAN;
        let mut run_3934: f64 = f64::NAN;
        let r_3935 = Cell::new(0);
        let mut bn_3936: i64 = 0;
        let mut bx_3937: f64 = f64::NAN;
        let mut by_3938: f64 = f64::NAN;
        let mut len_3939: f64 = f64::NAN;
        let mut ok_3940: i64 = 0;
        let mut S_3941: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3942: i64 = 0;
        let mut best_3943: i64 = 0;
        let mut bo_3944: f64 = f64::NAN;
        let mut xx_3945: f64 = f64::NAN;
        let mut lean_3946: f64 = f64::NAN;
        let mut lean_2_7785: f64 = f64::NAN;
        let mut run_2_7786: i64 = 0;
        let mut x_3_7788: i64 = 0;
        let mut k_3_7790: i64 = 0;
        let mut k_4_7791: f64 = f64::NAN;
        let mut k_5_7792: i64 = 0;
        let mut k_6_7793: i64 = 0;
        let mut k_7_7794: i64 = 0;
        let mut y0_3_7796: f64 = f64::NAN;
        let mut g_3_7798: f64 = f64::NAN;
        let mut n_3_7800: f64 = f64::NAN;
        let mut y_3_7803: f64 = f64::NAN;
        let mut y_4_7804: i64 = 0;
        let mut v_3_7806: f64 = f64::NAN;
        let mut v_4_7807: f64 = f64::NAN;
        let mut xx_2_7808: f64 = f64::NAN;
        let mut d_2_7809: i64 = 0;
        let mut i_3_7811: i64 = 0;
        let mut bn_3_7813: i64 = 0;
        m_3923 = f_3918.m_.get();
        sd_3924 = ((f_3918.id_.get() + (f_3918.storm_.get() * 31.0)) + (f_3918.nb_.get() * 7.0));
        r_3935.set(0);
        S_3941 = Arr::<[f64; 3]>::of(vec![]);
        best_3943 = (-1);
        bo_3944 = -1.0;
        f_3918.pn_.set(0.0);;
        f_3918.bid_.set(f_3918.nb_.get());;
        lean_3946 = ((f_3918.free_.get()[0] + f_3918.free_.get()[1]) / 2.0);;
        run_3934 = (((f_3918.free_.get()[1] - f_3918.free_.get()[0]) * 0.5) + 6.0);;
        tr_3942 = 0;;
        'l1: while (tr_3942 < 18) {
            'c1: {
                x_3927 = i64f(m::round((lean_3946 + (((self.f_R_607(sd_3924, &r_3935) * 2.0) - 1.0) * run_3934))));;
                if (((x_3927 as f64) < (f_3918.x0_.get() + 4.0)) || ((x_3927 as f64) > (f_3918.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3926 = (x_3927 - X_3919);;
                if (((k_3926 < 0) || ((k_3926 as f64) >= m_3923.w_.get())) || (m_3923.by_.r().geti(k_3926) < 0)) {
                    break 'c1;
                }
                y0_3929 = (m_3923.Y_.get() + (m_3923.by_.r().geti(k_3926) as f64));;
                g_3930 = self.f_gnd_603_0(&f_3918, x_3927);;
                ok_3940 = { let a_ = 0; n_3931 = a_; a_ };;
                y_3928 = y0_3929;;
                'l2: while (y_3928 < g_3930) {
                    n_3931 = n_3931 + 1;
                    if (!mask_3922.clone().some() || ((tr(mask_3922.getf(((y_3928 * bw_3920) + (x_3927 as f64)))) && tr(mask_3922.getf((((y_3928 * bw_3920) + (x_3927 as f64)) + 2.0)))) && tr(mask_3922.getf((((y_3928 * bw_3920) + (x_3927 as f64)) - 2.0))))) {
                        ok_3940 = ok_3940 + 1;
                    }
                    y_3928 = y_3928 + 1.0;
                }
                if (n_3931 < 4) {
                    break 'c1;
                }
                v_3933 = (((((ok_3940 as f64) / (n_3931 as f64)) + (0.35 * m::min(1.0, (((m_3923.by_.r().geti(k_3926) - m_3923.ty_.r().geti(k_3926)) as f64) / (17.0 * m_3923.sy_.get()))))) - ((0.25 * m::abs(((x_3927 as f64) - f_3918.px_.get()))) / (f_3918.x1_.get() - f_3918.x0_.get()))) + (0.1 * self.f_R_607(sd_3924, &r_3935)));;
                if ((((ok_3940 as f64) / (n_3931 as f64)) > 0.6) && (v_3933 > bo_3944)) {
                    bo_3944 = v_3933;;
                    best_3943 = x_3927;;
                }
            }
            tr_3942 = tr_3942 + 1;
        }
        if (best_3943 < 0) {
            return;
        }
        x_3_7788 = best_3943;;
        k_3_7790 = (x_3_7788 - X_3919);;
        y0_3_7796 = (m_3923.Y_.get() + (m_3923.by_.r().geti(k_3_7790) as f64));;
        g_3_7798 = self.f_gnd_603_0(&f_3918, x_3_7788);;
        f_3918.bx_.set((x_3_7788 as f64));;
        f_3918.by_.set(y0_3_7796);;
        n_3_7800 = (g_3_7798 - y0_3_7796);;
        lean_2_7785 = ((self.f_R_607(sd_3924, &r_3935) - 0.5) * 0.7);;
        v_3_7806 = 0.0;;
        run_2_7786 = 0;;
        xx_3945 = (x_3_7788 as f64);;
        d_3932 = (if (self.f_R_607(sd_3924, &r_3935) < 0.5) { (-1) } else { 1 });;
        y_3_7803 = (y0_3_7796 - 3.0);;
        'l3: while (y_3_7803 < g_3_7798) {
            if ({ let o_ = run_2_7786; run_2_7786 = o_ - 1; o_ } <= 0) {
                d_3932 = (if (m::abs((xx_3945 - (x_3_7788 as f64))) > (3.0 + (n_3_7800 * 0.2))) { (if (xx_3945 > (x_3_7788 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3924, &r_3935) < 0.72) { (-d_3932) } else { d_3932 }) });;
                k_4_7791 = self.f_R_607(sd_3924, &r_3935);;
                v_3_7806 = (((d_3932 as f64) * (if (k_4_7791 < 0.3) { 0.2 } else { (if (k_4_7791 < 0.65) { 0.5 } else { (if (k_4_7791 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_7785);;
                run_2_7786 = (if ((v_3_7806 * v_3_7806) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 3.6)))) });;
            }
            i_3925 = i64f(m::round(xx_3945));;
            xx_3945 = self.f_cl_590_3((xx_3945 + v_3_7806), (f_3918.x0_.get() + 1.0), (f_3918.x1_.get() - 2.0));;
            k_5_7792 = i64f(m::round(xx_3945));;
            self.f_put_606(i_3925, y_3_7803, (if (y_3_7803 < y0_3_7796) { (0.35 + (0.2 * ((y_3_7803 - y0_3_7796) + 3.0))) } else { 1.0 }), &f_3918);
            if ((k_5_7792 - i_3925).abs() > 1) {
                bn_3936 = (i_3925 + (if (k_5_7792 > i_3925) { 1 } else { (-1) }));;
                'l4: while (bn_3936 != k_5_7792) {
                    self.f_put_606(bn_3936, y_3_7803, (if (y_3_7803 < y0_3_7796) { 0.4 } else { 1.0 }), &f_3918);
                    bn_3936 = (bn_3936 + (if (k_5_7792 > i_3925) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3941.push([(i_3925 as f64), y_3_7803, v_3_7806]);
            y_3_7803 = y_3_7803 + 1.0;
        }
        bn_3_7813 = (if (n_3_7800 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 2.99)))) });;
        i_3_7811 = 0;;
        'l5: while (i_3_7811 < bn_3_7813) {
            'c5: {
                k_6_7793 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_7811 as f64) + (self.f_R_607(sd_3924, &r_3935) * 0.8))) / (bn_3_7813 as f64))) * n_3_7800))));;
                if (k_6_7793 >= (S_3941.len() - 2)) {
                    break 'c5;
                }
                bx_3937 = S_3941.at(k_6_7793)[0];;
                by_3938 = S_3941.at(k_6_7793)[1];;
                d_2_7809 = (if ((i_3_7811 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3924, 3) < 0.5) {
                    d_2_7809 = (-d_2_7809);;
                }
                len_3939 = m::min(((g_3_7798 - 1.0) - by_3938), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3924, &r_3935))) * n_3_7800)))) as f64));;
                v_4_7807 = ((d_2_7809 as f64) * (0.8 + (self.f_R_607(sd_3924, &r_3935) * 0.7)));;
                xx_2_7808 = (bx_3937 + (d_2_7809 as f64));;
                y_4_7804 = 1;;
                'l6: while ((y_4_7804 as f64) <= len_3939) {
                    self.f_put_606(i64f(m::round(xx_2_7808)), (by_3938 + (y_4_7804 as f64)), (0.72 - ((0.5 * (y_4_7804 as f64)) / len_3939)), &f_3918);
                    k_7_7794 = i64f(m::round(xx_2_7808));;
                    xx_2_7808 = (xx_2_7808 + (v_4_7807 * (0.45 + (1.0 * self.f_R_607(sd_3924, &r_3935)))));;
                    if ((((i64f(m::round(xx_2_7808)) - k_7_7794)).abs() > 1) && ((y_4_7804 as f64) < len_3939)) {
                        self.f_put_606((k_7_7794 + d_2_7809), (by_3938 + (y_4_7804 as f64)), (0.66 - ((0.5 * (y_4_7804 as f64)) / len_3939)), &f_3918);
                    }
                    y_4_7804 = y_4_7804 + 1;
                }
            }
            i_3_7811 = i_3_7811 + 1;
        }
    }

    fn f_dot_609(&self, x_3972: i64, y_3973: i64, r_3974: f64, g_3975: f64, bl_3976: f64, a_3977: f64, f_3952: &R<S25>, bh_3955: f64, mask_3958: &Arr<f64>, bw_3954: f64, buf_3953: &Ta<u8>) {
        let mut j_6514: f64 = f64::NAN;
        if ((((((x_3972 as f64) < f_3952.x0_.get()) || ((x_3972 as f64) >= f_3952.x1_.get())) || ((y_3973 as f64) < f_3952.y0_.get())) || ((y_3973 as f64) >= bh_3955)) || (mask_3958.clone().some() && !tr(mask_3958.getf((((y_3973 as f64) * bw_3954) + (x_3972 as f64)))))) {
            return;
        }
        j_6514 = ((((y_3973 as f64) * bw_3954) + (x_3972 as f64)) * 3.0);;
        { let t0 = j_6514; let t1 = buf_3953.getif(t0); let t2 = ((t1 as f64) + ((r_3974 - (buf_3953.getif(j_6514) as f64)) * a_3977)); buf_3953.setf(t0, t2);  };
        { let t3 = (j_6514 + 1.0); let t4 = buf_3953.getif(t3); let t5 = ((t4 as f64) + ((g_3975 - (buf_3953.getif((j_6514 + 1.0)) as f64)) * a_3977)); buf_3953.setf(t3, t5);  };
        { let t6 = (j_6514 + 2.0); let t7 = buf_3953.getif(t6); let t8 = ((t7 as f64) + ((bl_3976 - (buf_3953.getif((j_6514 + 2.0)) as f64)) * a_3977)); buf_3953.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3952: &R<S25>, buf_3953: &Ta<u8>, bw_3954: f64, bh_3955: f64, X_3956: i64, hw_3957: [f64; 3], mask_3958: &Arr<f64>) {
        let mut i_3959: i64 = 0;
        let mut x_3960: i64 = 0;
        let mut y_3961: i64 = 0;
        let mut a_3962: f64 = f64::NAN;
        let mut k_3964: i64 = 0;
        let mut b_3965: f64 = f64::NAN;
        let mut core_3966: f64 = f64::NAN;
        let mut hr_3967: f64 = f64::NAN;
        let mut hg_3968: i64 = 0;
        let mut hb_3969: f64 = f64::NAN;
        let mut q_3970: f64 = f64::NAN;
        let mut q_2_7821: f64 = f64::NAN;
        b_3965 = f_3952.bolt_.get();
        core_3966 = m::min(1.0, (b_3965 * 1.25));
        hr_3967 = (210.0 + (45.0 * hw_3957[1]));
        hg_3968 = 200;
        hb_3969 = (255.0 - (40.0 * hw_3957[1]));
        if !same(f_3952.bid_.get(), f_3952.nb_.get()) {
            self.f_forge_605(&f_3952, X_3956, bw_3954, bh_3955, &mask_3958);
        }
        k_3964 = 0;;
        'l1: while (k_3964 < 2) {
            i_3959 = 0;;
            'l2: while ((i_3959 as f64) < f_3952.pn_.get()) {
                x_3960 = f_3952.pp_.r().geti((i_3959 * 2));;
                y_3961 = f_3952.pp_.r().geti(((i_3959 * 2) + 1));;
                a_3962 = f_3952.pa_.r().get(i_3959);;
                if !(k_3964 != 0) {
                    q_3970 = (((0.3 * b_3965) * a_3962) * a_3962);;
                    if (q_3970 > 0.02) {
                        self.f_dot_609((x_3960 - 1), y_3961, hr_3967, (hg_3968 as f64), hb_3969, q_3970, &f_3952, bh_3955, &mask_3958, bw_3954, &buf_3953);
                        self.f_dot_609((x_3960 + 1), y_3961, hr_3967, (hg_3968 as f64), hb_3969, q_3970, &f_3952, bh_3955, &mask_3958, bw_3954, &buf_3953);
                    }
                } else {
                    q_2_7821 = self.f_cl_590_0(((b_3965 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3960, y_3961, (hr_3967 + ((255.0 - hr_3967) * q_2_7821)), ((hg_3968 as f64) + (((254 - hg_3968) as f64) * q_2_7821)), (hb_3969 + ((246.0 - hb_3969) * q_2_7821)), (core_3966 * a_3962), &f_3952, bh_3955, &mask_3958, bw_3954, &buf_3953);
                }
                i_3959 = i_3959 + 1;
            }
            k_3964 = k_3964 + 1;
        }
    }

    fn f_draw_610(&self, f_3978: &R<S25>, buf_3979: &Ta<u8>, bw_3980: f64, bh_3981: f64, hw_3982: [f64; 3], sky_3983: &Arr<Arr<f64>>, tones_3984: &Arr<Arr<f64>>, mask_3985: &Arr<f64>) {
        let mut m_3986: R<S30> = <R<S30>>::u();
        let mut c_3987: Ta<f64> = <Ta<f64>>::u();
        let mut w_3988: f64 = f64::NAN;
        let mut h_3989: f64 = f64::NAN;
        let mut X_3990: i64 = 0;
        let mut Y_3991: f64 = f64::NAN;
        let mut x_3992: f64 = f64::NAN;
        let mut y_3993: i64 = 0;
        let mut p_3994: f64 = f64::NAN;
        let mut a_3995: f64 = f64::NAN;
        let mut v_3996: f64 = f64::NAN;
        let mut g_3997: f64 = f64::NAN;
        let mut i_3998: i64 = 0;
        let mut j_3999: f64 = f64::NAN;
        let mut k_4000: f64 = f64::NAN;
        let mut q_4001: f64 = f64::NAN;
        let mut n_4002: f64 = f64::NAN;
        let mut H_4003: f64 = f64::NAN;
        let mut xa_4004: f64 = f64::NAN;
        let mut xb_4005: f64 = f64::NAN;
        let mut F_4006: f64 = f64::NAN;
        let mut e_4007: i64 = 0;
        let mut Z_4008: f64 = f64::NAN;
        let mut E_4009: R<S31> = <R<S31>>::u();
        let mut L_4010: f64 = f64::NAN;
        let mut M_4011: f64 = f64::NAN;
        let mut R_4012: f64 = f64::NAN;
        let mut lv_4013: f64 = f64::NAN;
        let mut hz_4014: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_7823: f64 = f64::NAN;
        let mut R_2_7824: f64 = f64::NAN;
        let mut x_3_7827: f64 = f64::NAN;
        let mut x_4_7828: f64 = f64::NAN;
        let mut v_3_7830: f64 = f64::NAN;
        let mut v_4_7831: f64 = f64::NAN;
        let mut v_5_7832: f64 = f64::NAN;
        let mut v_6_7833: f64 = f64::NAN;
        let mut v_7_7834: f64 = f64::NAN;
        let mut v_8_7835: f64 = f64::NAN;
        let mut y_3_7837: f64 = f64::NAN;
        let mut y_4_7838: f64 = f64::NAN;
        let mut E_2_7840: R<S31> = <R<S31>>::u();
        let mut q_2_7841: f64 = f64::NAN;
        let mut p_3_7843: f64 = f64::NAN;
        let mut j_3_7846: f64 = f64::NAN;
        let mut i_3_7850: f64 = f64::NAN;
        m_3986 = f_3978.m_.get();
        c_3987 = f_3978.c_.get();
        e_4007 = 0;
        Z_4008 = m::min(1.0, (f_3978.sl_.get() * 7.0));
        lv_4013 = f_3978.levels_.get();
        if (!tr(f_3978.on_.get()) || !m_3986.clone().some()) {
            return;
        }
        w_3988 = m_3986.w_.get();;
        h_3989 = m_3986.h_.get();;
        L_4010 = m_3986.L_.r().get(0);;
        M_4011 = m_3986.L_.r().get(1);;
        X_3990 = i64f(m::round(f_3978.X_.get()));;
        Y_3991 = m_3986.Y_.get();;
        self.f_ramp_602(&f_3978, hw_3982, &sky_3983, &tones_3984);
        self.f_boil_600(&f_3978, hw_3982);
        hz_4014 = (if sky_3983.clone().some() { sky_3983.get((sky_3983.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3978.rain_.get() > 0.0) {
            self.f_rain_604(&f_3978, &buf_3979, bw_3980, bh_3981, X_3990, &mask_3985);
        }
        F_4006 = f_3978.flash_.get();;
        if (F_4006 > 0.01) {
            R_4012 = ((15.0 * m_3986.sx_.get()) + 2.0);;
            x_3992 = (-L_4010);;
            'l1: while (x_3992 < (w_3988 + M_4011)) {
                v_3996 = (((x_3992 + (X_3990 as f64)) - f_3978.fx_.get()) / R_4012);;
                m_3986.gx_.r().setf((x_3992 + 50.0), m::exp(((-v_3996) * v_3996)));;
                x_3992 = x_3992 + 1.0;
            }
            R_2_7824 = ((10.0 * m_3986.sy_.get()) + 1.5);;
            y_3993 = 0;;
            'l2: while ((y_3993 as f64) < h_3989) {
                v_3_7830 = ((((y_3993 as f64) + Y_3991) - f_3978.fy_.get()) / R_2_7824);;
                if (v_3_7830 > 0.0) {
                    v_3_7830 = (v_3_7830 * 1.15);;
                }
                m_3986.gy_.r().set(y_3993, m::exp(((-v_3_7830) * v_3_7830)));;
                y_3993 = y_3993 + 1;
            }
        } else {
            F_4006 = 0.0;;
        }
        xa_4004 = m::max((-L_4010), (f_3978.x0_.get() - (X_3990 as f64)));;
        xb_4005 = m::min((w_3988 + M_4011), (f_3978.x1_.get() - (X_3990 as f64)));;
        y_3_7837 = m::max(0.0, (f_3978.y0_.get() - Y_3991));;
        'l3: while (((y_3_7837 < h_3989) && ((y_3_7837 + Y_3991) < f_3978.y1_.get())) && ((y_3_7837 + Y_3991) < bh_3981)) {
            H_4003 = (if hz_4014.clone().some() { (f_3978.haze_.get() * self.f_cl_590_0(((y_3_7837 - (20.0 * m_3986.sy_.get())) / (14.0 * m_3986.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_7827 = xa_4004;;
            'l4: while (x_3_7827 < xb_4005) {
                'c4: {
                    e_2_7823 = 0.0;;
                    if ((x_3_7827 < 0.0) || (x_3_7827 >= w_3988)) {
                        E_4009 = m_3986.en_.r().get((if (x_3_7827 < 0.0) { 0 } else { 1 }));;
                        q_4001 = (if (x_3_7827 < 0.0) { (((y_3_7837 * L_4010) - 1.0) - x_3_7827) } else { (((y_3_7837 * M_4011) + x_3_7827) - w_3988) });;
                        if (E_4009.k_.r().getf(q_4001) == 0.0) {
                            break 'c4;
                        }
                        p_3994 = (E_4009.p_.r().getif(q_4001) as f64);;
                        a_3995 = (m_3986.a_.r().getf(p_3994) * E_4009.k_.r().getf(q_4001));;
                        e_2_7823 = E_4009.m_.r().getf((if (x_3_7827 < 0.0) { (-1.0 - x_3_7827) } else { (x_3_7827 - w_3988) }));;
                    } else {
                        p_3994 = ((y_3_7837 * w_3988) + x_3_7827);;
                        a_3995 = m_3986.a_.r().getf(p_3994);;
                        if (Z_4008 > 0.0) {
                            a_3995 = (a_3995 * (1.0 - (Z_4008 * m_3986.F_.r().getf(p_3994))));;
                            if (x_3_7827 < 3.0) {
                                p_3994 = (p_3994 + (3.0 - x_3_7827));;
                            } else {
                                if (x_3_7827 > (w_3988 - 4.0)) {
                                    p_3994 = (p_3994 - ((x_3_7827 - w_3988) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3995 == 0.0) {
                        break 'c4;
                    }
                    j_3999 = ((((y_3_7837 + Y_3991) * bw_3980) + x_3_7827) + (X_3990 as f64));;
                    if (mask_3985.clone().some() && !tr(mask_3985.getf(j_3999))) {
                        break 'c4;
                    }
                    v_4_7831 = (m_3986.t_.r().getf(p_3994) * 7.4);;
                    if (e_2_7823 != 0.0) {
                        v_4_7831 = (v_4_7831 + ((E_4009.v_.r().getf(q_4001) - v_4_7831) * e_2_7823));;
                    }
                    g_3997 = 0.0;;
                    if (F_4006 > 0.0) {
                        g_3997 = (m_3986.gx_.r().getf((x_3_7827 + 50.0)) * m_3986.gy_.r().getf(y_3_7837));;
                        v_4_7831 = (v_4_7831 + ((F_4006 * ((g_3997 * (2.1 + (0.5 * v_4_7831))) + 0.45)) * (if tr(lv_4013) { 0.55 } else { 1.0 })));;
                        g_3997 = (g_3997 * (F_4006 * 0.35));;
                    }
                    if tr(lv_4013) {
                        if (a_3995 < 0.5) {
                            break 'c4;
                        }
                        a_3995 = 1.0;;
                        v_5_7832 = ((((i64f(m::floor(((v_4_7831 / 8.0) * lv_4013))) as f64) + 0.5) / lv_4013) * 7.99);;
                        if ((v_5_7832 > 7.99) && (F_4006 == 0.0)) {
                            v_5_7832 = 7.99;;
                        }
                        k_4000 = (v_5_7832 - ((i32f(v_5_7832) | i32i(0)) as f64));;
                        i_3998 = (i32f(v_5_7832) | i32i(0));;
                    } else {
                        i_3998 = (i32f(v_4_7831) | i32i(0));;
                        v_4_7831 = (v_4_7831 - (i_3998 as f64));;
                        k_4000 = (if (i_3998 > 6) { v_4_7831 } else { (if (v_4_7831 > 0.68) { ((v_4_7831 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3998 > 7) && (F_4006 == 0.0)) {
                        i_3998 = 7;;
                        k_4000 = 0.0;;
                    } else {
                        if (i_3998 > 8) {
                            i_3998 = 9;;
                            k_4000 = 0.0;;
                        }
                    }
                    q_4001 = ((i_3998 * 3) as f64);;
                    j_3999 = (j_3999 * 3.0);;
                    n_4002 = (H_4003 * (1.0 - g_3997));;
                    v_6_7833 = (c_3987.getf(q_4001) + ((c_3987.getf((q_4001 + 3.0)) - c_3987.getf(q_4001)) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_6_7833 = (v_6_7833 + ((hz_4014.get(0) - v_6_7833) * n_4002));;
                    }
                    { let t0 = j_3999; let t1 = buf_3979.getif(t0); let t2 = ((t1 as f64) + ((v_6_7833 - (buf_3979.getif(j_3999) as f64)) * a_3995)); buf_3979.setf(t0, t2);  };
                    v_7_7834 = (c_3987.getf((q_4001 + 1.0)) + ((c_3987.getf((q_4001 + 4.0)) - c_3987.getf((q_4001 + 1.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_7_7834 = (v_7_7834 + ((hz_4014.get(1) - v_7_7834) * n_4002));;
                    }
                    { let t3 = (j_3999 + 1.0); let t4 = buf_3979.getif(t3); let t5 = ((t4 as f64) + ((v_7_7834 - (buf_3979.getif((j_3999 + 1.0)) as f64)) * a_3995)); buf_3979.setf(t3, t5);  };
                    v_8_7835 = (c_3987.getf((q_4001 + 2.0)) + ((c_3987.getf((q_4001 + 5.0)) - c_3987.getf((q_4001 + 2.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_8_7835 = (v_8_7835 + ((hz_4014.get(2) - v_8_7835) * n_4002));;
                    }
                    { let t6 = (j_3999 + 2.0); let t7 = buf_3979.getif(t6); let t8 = ((t7 as f64) + ((v_8_7835 - (buf_3979.getif((j_3999 + 2.0)) as f64)) * a_3995)); buf_3979.setf(t6, t8);  };
                }
                x_3_7827 = x_3_7827 + 1.0;
            }
            y_3_7837 = y_3_7837 + 1.0;
        }
        if ((m_3986.c_.get() == 2.0) && (Y_3991 > f_3978.y0_.get())) {
            y_4_7838 = f_3978.y0_.get();;
            'l5: while (y_4_7838 < Y_3991) {
                x_4_7828 = f_3978.x0_.get();;
                'l6: while (x_4_7828 < f_3978.x1_.get()) {
                    'c6: {
                        p_3_7843 = (x_4_7828 - (X_3990 as f64));;
                        if ((p_3_7843 < (-L_4010)) || (p_3_7843 >= (w_3988 + M_4011))) {
                            break 'c6;
                        }
                        if ((p_3_7843 < 0.0) || (p_3_7843 >= w_3988)) {
                            E_2_7840 = m_3986.en_.r().get((if (p_3_7843 < 0.0) { 0 } else { 1 }));;
                            q_2_7841 = (if (p_3_7843 < 0.0) { (-1.0 - p_3_7843) } else { (p_3_7843 - w_3988) });;
                            if ((E_2_7840.k_.r().getf(q_2_7841) * m_3986.a_.r().get(E_2_7840.p_.r().getif(q_2_7841))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3986.a_.r().getf(p_3_7843) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_7846 = (((y_4_7838 * bw_3980) + x_4_7828) * 3.0);;
                        if (mask_3985.clone().some() && !tr(mask_3985.getf((j_3_7846 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_7850 = (((Y_3991 * bw_3980) + x_4_7828) * 3.0);;
                        buf_3979.setif(j_3_7846, buf_3979.getif(i_3_7850));;
                        buf_3979.setif((j_3_7846 + 1.0), buf_3979.getif((i_3_7850 + 1.0)));;
                        buf_3979.setif((j_3_7846 + 2.0), buf_3979.getif((i_3_7850 + 2.0)));;
                    }
                    x_4_7828 = x_4_7828 + 1.0;
                }
                y_4_7838 = y_4_7838 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3712.getf(f_3978.bs_.get())) && (f_3978.ub_.get() < 0.3)) && !same(f_3978.bid_.get(), f_3978.nb_.get())) {
            self.f_forge_605(&f_3978, X_3990, bw_3980, bh_3981, &mask_3985);
        }
        if (f_3978.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3978, &buf_3979, bw_3980, bh_3981, X_3990, hw_3982, &mask_3985);
        }
    }

    fn f_rect_618_2(&self, x_4165: i64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_7854 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_7855 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_vl_620_2(&self, x_4177: i64, y_4178: i64, h_4179: i64, c_4180: &Arr<f64>, a_4181: f64) {
        self.f_rect_618_2(x_4177, y_4178, 1, h_4179, &c_4180, a_4181);
    }

    fn f_pool_642_1(&self, cx_4347: i64, cy_4348: i64, r_4349: i64, col_4350: &Arr<f64>, a_4351: f64) {
        let mut x_4352: i64 = 0;
        let mut y_4353: i64 = 0;
        let mut d_4354: f64 = f64::NAN;
        let mut col_2_7904: Arr<f64> = <Arr<f64>>::u();
        if (a_4351 < 0.02) {
            return;
        }
        col_2_7904 = self.f_C_1(&col_4350);;
        y_4353 = (cy_4348 - r_4349);;
        'l1: while (y_4353 <= (cy_4348 + r_4349)) {
            x_4352 = (cx_4347 - r_4349);;
            'l2: while (x_4352 <= (cx_4347 + r_4349)) {
                d_4354 = (1.0 - (((((x_4352 - cx_4347) * (x_4352 - cx_4347)) + ((y_4353 - cy_4348) * (y_4353 - cy_4348))) as f64) / ((r_4349 * r_4349) as f64)));;
                if (d_4354 > 0.0) {
                    self.f_addpx_621(x_4352, y_4353, &col_2_7904, ((a_4351 * d_4354) * d_4354));
                }
                x_4352 = x_4352 + 1;
            }
            y_4353 = y_4353 + 1;
        }
    }

    fn f_anon_892(&self, w_6081: &JC<Arr<f64>>, S_6071: &JC<R<S8>>, s1_6082: &JC<Arr<f64>>, act_6075: &JC<Arr<f64>>, sum_6076: &Cell<f64>, TW3_6079: &Cell<[f64; 3]>, s2_6083: &JC<Arr<f64>>, s3_6084: &JC<Arr<f64>>, wal_6085: &JC<Arr<f64>>, amb_6086: &JC<Arr<f64>>, sun_6087: &JC<Arr<f64>>, ss_6088: &Cell<f64>, orb_6089: &Cell<f64>, wi_6090: &Cell<f64>, L_6080: &JC<R<S12>>, cs_6091: &Cell<f64>, ph_6073: &Cell<i64>, dt_6070: &Cell<f64>, can_6092: &Cell<f64>, t_6069: &Cell<f64>, fl_6094: &Cell<f64>, now_6072: &Cell<i64>, nF_6078: &Cell<f64>, nd_6077: &Cell<f64>, ctop_6095: &JC<Arr<f64>>, cbot_6096: &JC<Arr<f64>>, cmid_6097: &JC<Arr<f64>>) {
        let mut y_6181: i64 = 0;
        let mut a_6182: f64 = f64::NAN;
        let mut stA_6183: f64 = f64::NAN;
        let mut i_6184: i64 = 0;
        let mut sny_6185: f64 = f64::NAN;
        let mut mny_6186: f64 = f64::NAN;
        let mut dr_6187: f64 = f64::NAN;
        let mut x_6188: i64 = 0;
        let mut q_6193: Arr<f64> = <Arr<f64>>::u();
        let mut lp_6194: f64 = f64::NAN;
        let mut sf_6195: R<S25> = <R<S25>>::u();
        let mut msk_6196: Arr<f64> = <Arr<f64>>::u();
        let mut a_3_8674: Arr<f64> = <Arr<f64>>::u();
        let mut a_4_8675: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_8677: i64 = 0;
        let mut i_4_8678: i64 = 0;
        let mut i_5_8679: i64 = 0;
        let mut x_3_8682: i64 = 0;
        w_6081.set(S_6071.r().W_.get());; s1_6082.set(self.f_P_888(&self.g_SKT_5950, &act_6075, &S_6071, &sum_6076, &TW3_6079));; s2_6083.set(self.f_P_888(&self.g_SKM_5951, &act_6075, &S_6071, &sum_6076, &TW3_6079));; s3_6084.set(self.f_P_888(&self.g_SKL_5952, &act_6075, &S_6071, &sum_6076, &TW3_6079));; wal_6085.set(self.f_P_888(&self.g_WAL_5953, &act_6075, &S_6071, &sum_6076, &TW3_6079));; amb_6086.set(self.f_P_888(&self.g_AMB_5954, &act_6075, &S_6071, &sum_6076, &TW3_6079));; sun_6087.set(self.f_P_888(&self.g_SUN_5955, &act_6075, &S_6071, &sum_6076, &TW3_6079));; ss_6088.set(self.f_Q1_889(&self.g_SNS_5956, &act_6075, &S_6071, &sum_6076, &TW3_6079));; orb_6089.set(self.f_Q1_889(&self.g_ORB_5957, &act_6075, &S_6071, &sum_6076, &TW3_6079));; wi_6090.set(L_6080.r().d[0].get());; cs_6091.set(self.f_sm_891(L_6080.r().d[1].get()));;
        { let t0 = S_6071.get(); let t1 = self.f_clamp_2_0((S_6071.r().can_.get() + (if ((ph_6073.get() != 0) && (S_6071.r().ev_.get() > 0.45)) { (dt_6070.get() / 1.6) } else { (if (ph_6073.get() != 0) { 0.0 } else { ((-dt_6070.get()) / 0.8) }) })), 0, 1); t0.can_.set(t1); };
        can_6092.set((self.f_sm_891(S_6071.r().can_.get()) * (0.96 + ((0.04 * m::sin((t_6069.get() * 2.3))) * m::sin((t_6069.get() * 1.1))))));;
        { let t2 = S_6071.get(); let t3 = t2.g_.get(); let t4 = (t3 + (dt_6070.get() * (0.7 + (wi_6090.get() * 2.2)))); t2.g_.set(t4);  };
        
        fl_6094.set(0.0);;
        { let t5 = S_6071.get(); let t6 = t5.fz_.get(); let t7 = (t6 + dt_6070.get()); t5.fz_.set(t7);  };
        if ((((now_6072.get() == 10) || (now_6072.get() == 11)) && (S_6071.r().ch_.get() > 6.0)) && (S_6071.r().fz_.get() > ((if (now_6072.get() == 10) { 7 } else { 12 }) as f64))) {
            S_6071.r().fz_.set(0.0);;
        }
        fl_6094.set((if (S_6071.r().fz_.get() < 0.35) { self.f_sm_891((S_6071.r().fz_.get() / 0.35)) } else { m::exp(((-(S_6071.r().fz_.get() - 0.35)) * 1.3)) }));;
        if (fl_6094.get() < 0.01) {
            fl_6094.set(0.0);;
        }
        fl_6094.set((fl_6094.get() * self.f_clamp_2_0((w_6081.r().get(11) * 0.7), 0, 1)));;
        sf_6195 = { let t8 = S_6071.r().sfr_.get(); if t8.some() { t8 } else { { let t9 = S_6071.get(); let t10 = self.f_make_595(&R::new(S29 { id_: Cell::new(Sym(154)), x0_: Cell::new(30.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(44.0), top_: Cell::new(2.0), base_: Cell::new(24.0), ground_: Cell::new(38.0), light_: Cell::new(-1.0), from_: Cell::new(1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(156)), free_: Cell::new([62.0, 118.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(155)) })); t9.sfr_.set(t10.clone()); t10 } } };
        let _ = self.f_step_599(&sf_6195, w_6081.r().get(10), t_6069.get());
        fl_6094.set(m::max(fl_6094.get(), sf_6195.flash_.get()));;
        y_6181 = 0;;
        'l1: while (y_6181 < 54) {
            a_6182 = ((((i64f(m::floor(((y_6181 as f64) / 4.0))) * 4) + 2) as f64) / 46.0);;
            self.f_span_616_0(30.0, 128.0, y_6181, &(if (a_6182 < 0.5) { self.f_mix_615(&s1_6082.get(), &s2_6083.get(), (a_6182 * 2.0)) } else { self.f_mix_615(&s2_6083.get(), &s3_6084.get(), m::min(1.0, ((a_6182 * 2.0) - 1.0))) }), 1);
            y_6181 = y_6181 + 1;
        }
        stA_6183 = (nF_6078.get() * self.f_clamp_2_0((((w_6081.r().get(0) + (w_6081.r().get(1) * 0.7)) + w_6081.r().get(2)) + (w_6081.r().get(7) * 0.5)), 0, 1));;
        if (stA_6183 > 0.02) {
            i_6184 = 0;;
            'l2: while (i_6184 < 20) {
                self.f_px_617_0((33.0 + (self.f_hsh_622_0(((i_6184 as f64) * 7.3)) * 93.0)), (1.0 + (self.f_hsh_622_0((((i_6184 as f64) * 3.1) + 1.0)) * 33.0)), [220.0, 232.0, 255.0], (stA_6183 * ((0.45 + (0.35 * self.f_hsh_622_1(i_6184))) + (0.15 * m::sin(((t_6069.get() * 0.8) + (i_6184 as f64)))))));
                i_6184 = i_6184 + 1;
            }
        }
        sny_6185 = ((37.0 - (45.0 * (1.0 - nd_6077.get()))) + (14.0 * nF_6078.get()));; mny_6186 = (21.0 + (26.0 * (1.0 - nF_6078.get())));;
        if (((orb_6089.get() > 0.01) && (nd_6077.get() > 0.02)) && (nF_6078.get() < 0.98)) {
            self.f_pool_642_0(74, sny_6185, 24, &Arr::of(vec![255.0, 144.0, 48.0]), (((0.4 * orb_6089.get()) * nd_6077.get()) * (1.0 - nF_6078.get())));
            self.f_ell_638_0(74, sny_6185, 5.4, 5.4, &self.f_mix_615(&Arr::of(vec![255.0, 248.0, 192.0]), &Arr::of(vec![255.0, 224.0, 112.0]), nd_6077.get()), m::min(1.0, (orb_6089.get() * 1.05)));
        }
        if ((orb_6089.get() > 0.01) && (nF_6078.get() > 0.02)) {
            self.f_pool_642_0(80, mny_6186, 15, &Arr::of(vec![96.0, 144.0, 224.0]), ((0.4 * orb_6089.get()) * nF_6078.get()));
            self.f_ell_638_0(80, mny_6186, 4.6, 4.6, &Arr::of(vec![255.0, 248.0, 220.0]), m::min(1.0, (orb_6089.get() * 1.05)));
            self.f_ell_638_1(81.6, (mny_6186 + 0.8), 1.3, 1.2, &Arr::of(vec![220.0, 216.0, 200.0]), ((orb_6089.get() * nF_6078.get()) * 0.8));
        }
        ctop_6095.set(self.f_mix_615(&self.f_T3_890(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![106.0, 106.0, 128.0]), &Arr::of(vec![168.0, 184.0, 224.0]), &TW3_6079), &s1_6082.get(), ((self.f_T3_890(&Arr::of(vec![40.0, 40.0, 40.0]), &Arr::of(vec![140.0, 140.0, 140.0]), &Arr::of(vec![108.0, 108.0, 108.0]), &TW3_6079)).get(0) / 255.0)));; cbot_6096.set(self.f_mix_615(&s2_6083.get(), &self.f_T3_890(&Arr::of(vec![140.0, 164.0, 204.0]), &Arr::of(vec![255.0, 176.0, 112.0]), &Arr::of(vec![32.0, 40.0, 76.0]), &TW3_6079), 0.55));;
        cbot_6096.set(self.f_mix_615(&cbot_6096.get(), &s3_6084.get(), (0.6 * TW3_6079.get()[1])));;
        cmid_6097.set(self.f_mix_615(&ctop_6095.get(), &cbot_6096.get(), 0.45));;
        if (w_6081.r().get(1) > 0.02) {
            dr_6187 = ((t_6069.get() * 1.6) % 150.0);;
            self.f_mass_883((20.0 + dr_6187), 17, (42.0 * self.f_sm_891(w_6081.r().get(1))), (11.0 * self.f_sm_891(w_6081.r().get(1))), &ctop_6095.get(), &cmid_6097.get(), &cbot_6096.get(), 1, 0.4);
        }
        if (w_6081.r().get(2) > 0.02) {
            i_3_8677 = 0;;
            'l3: while (i_3_8677 < 3) {
                self.f_streak_884((((((i_3_8677 * 61) as f64) + (t_6069.get() * 7.0)) % 175.0) - 50.0), (12 + (i_3_8677 * 9)), (44 - (i_3_8677 * 6)), 3, &self.f_mix_615(&ctop_6095.get(), &cbot_6096.get(), (0.7 * TW3_6079.get()[1])), (0.85 * w_6081.r().get(2)));
                i_3_8677 = i_3_8677 + 1;
            }
        }
        if (w_6081.r().get(3) > 0.02) {
            i_4_8678 = 0;;
            'l4: while (i_4_8678 < 3) {
                self.f_streak_884((((((i_4_8678 * 70) as f64) + (t_6069.get() * 0.8)) % 200.0) - 60.0), (9 + (i_4_8678 * 12)), 76, 3, &self.f_mix_615(&s2_6083.get(), &(if ((i_4_8678 % 2) != 0) { s1_6082.get() } else { s3_6084.get() }), 0.6), (0.8 * w_6081.r().get(3)));
                i_4_8678 = i_4_8678 + 1;
            }
        }
        if (w_6081.r().get(7) > 0.02) {
            a_3_8674 = self.f_mix_615(&s1_6082.get(), &Arr::of(vec![48.0, 56.0, 80.0]), 0.4);;
            x_6188 = 30;;
            'l5: while (x_6188 < 128) {
                self.f_vl_620_1(x_6188, 0, i64f(m::round((((19.0 - (9.0 * m::pow((((x_6188 - 30) as f64) / 98.0), 1.5))) + m::sin(((x_6188 as f64) * 0.09))) * self.f_sm_891((w_6081.r().get(7) * 1.05))))), &(if ((x_6188 % 1) != 0) { a_3_8674.clone() } else { self.f_mix_615(&s1_6082.get(), &Arr::of(vec![92.0, 108.0, 144.0]), 0.35) }), 1);
                x_6188 = x_6188 + 1;
            }
        }
        if tr(S_6071.r().sfr_.r().on_.get()) {
            msk_6196 = Arr::<f64>::of(vec![]);
            i_5_8679 = 0;;
            'l6: while (i_5_8679 < 8192) {
                msk_6196.set(i_5_8679, ((if (((i_5_8679 % 128) >= 30) && (i_5_8679 < (44 * 128))) { 1 } else { 0 }) as f64));;
                i_5_8679 = i_5_8679 + 1;
            }
            if tr(S_6071.r().sfr_.r().on_.get()) {
                self.f_draw_610(&S_6071.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, TW3_6079.get(), &Arr::<Arr<f64>>::of(vec![s1_6082.get(), s2_6083.get(), s3_6084.get()]), &<Arr<Arr<f64>>>::u(), &msk_6196);
            }
        }
        if (w_6081.r().get(11) > 0.02) {
            a_4_8675 = self.f_mix_615(&s1_6082.get(), &Arr::of(vec![24.0, 24.0, 40.0]), 0.25);;
            q_6193 = self.f_mix_615(&a_4_8675, &s2_6083.get(), 0.6);;
            x_3_8682 = 30;;
            'l7: while (x_3_8682 < 128) {
                lp_6194 = (((33.0 - (27.0 * m::pow((((x_3_8682 - 30) as f64) / 98.0), 1.4))) + (1.2 * m::sin((((x_3_8682 as f64) * 0.12) + (t_6069.get() * 0.2))))) * self.f_sm_891(w_6081.r().get(11)));;
                self.f_vl_620_2(x_3_8682, 0, i64f(m::round((lp_6194 * 0.65))), &a_4_8675, f64::NAN);
                self.f_vl_620_2(x_3_8682, i64f(m::round((lp_6194 * 0.65))), (i64f(m::round(lp_6194)) - i64f(m::round((lp_6194 * 0.65)))), &q_6193, f64::NAN);
                x_3_8682 = x_3_8682 + 1;
            }
            if (fl_6094.get() > 0.03) {
                self.f_pool_642_1(60, 14, 26, &Arr::of(vec![200.0, 208.0, 240.0]), (0.35 * fl_6094.get()));
            }
        }
    }

    fn f_px_617_2(&self, x_4161: f64, y_4162: f64, c_4163: &Arr<f64>, a_4164: f64) {
        let mut c_4163 = c_4163.clone();
        let mut a_4164 = a_4164;
        let mut x_2_7852: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_7852 = ((i32f((x_4161 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_7852 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7852 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_2((x_2_7852 as f64), ((x_2_7852 + 1) as f64), ((i32f((y_4162 + 512.0)) | i32i(0)) - 512), &c_4163, a_4164);
    }

    fn f_line_623(&self, x0_4189: f64, y0_4190: f64, x1_4191: f64, y1_4192: f64, c_4193: &Arr<f64>, a_4194: f64) {
        let mut c_4193 = c_4193.clone();
        let mut n_4195: i64 = 0;
        let mut i_4196: i64 = 0;
        let mut x0_2_7861: i64 = 0;
        let mut y0_2_7862: i64 = 0;
        let mut x1_2_7863: i64 = 0;
        let mut y1_2_7864: i64 = 0;
        x0_2_7861 = i64f(m::round(x0_4189));;
        y0_2_7862 = i64f(m::round(y0_4190));;
        x1_2_7863 = i64f(m::round(x1_4191));;
        y1_2_7864 = i64f(m::round(y1_4192));;
        n_4195 = (((x1_2_7863 - x0_2_7861).abs()).max((y1_2_7864 - y0_2_7862).abs())).max(1);
        i_4196 = 0;;
        'l1: while (i_4196 <= n_4195) {
            self.f_px_617_2((((x0_2_7861 as f64) + ((((x1_2_7863 - x0_2_7861) * i_4196) as f64) / (n_4195 as f64))) + 0.5), (((y0_2_7862 as f64) + ((((y1_2_7864 - y0_2_7862) * i_4196) as f64) / (n_4195 as f64))) + 0.5), &c_4193, a_4194);
            i_4196 = i_4196 + 1;
        }
    }

    fn f_smooth01_150_1(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - a_1390) / (b_1391 - a_1390)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_gst_893(&self, x_6197: f64, S_6071: &JC<R<S8>>) -> f64 {
        let mut v_6198: f64 = f64::NAN;
        v_6198 = m::sin(((S_6071.r().g_.get() * 1.05) - (x_6197 * 0.035)));
        return (if (v_6198 > 0.0) { (v_6198 * v_6198) } else { 0.0 });
    }

    fn f_rect_618_3(&self, x_4165: i64, y_4166: i64, w_4167: f64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_7854 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_7855 = i64f(m::ceil(w_4167));;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_0(&self, x_4172: i64, y_4173: i64, w_4174: f64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_3(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_anon_894(&self, s3_6084: &JC<Arr<f64>>, TW3_6079: &Cell<[f64; 3]>, s2_6083: &JC<Arr<f64>>, w_6081: &JC<Arr<f64>>, L_6080: &JC<R<S12>>, t_6069: &Cell<f64>, wi_6090: &Cell<f64>, wal_6085: &JC<Arr<f64>>, S_6071: &JC<R<S8>>, sil_6098: &JC<Arr<f64>>) {
        let mut hc_6199: Arr<f64> = <Arr<f64>>::u();
        let mut x_6200: i64 = 0;
        let mut y_6201: i64 = 0;
        let mut a_6202: f64 = f64::NAN;
        let mut i_6203: i64 = 0;
        let mut frm_6204: Arr<f64> = <Arr<f64>>::u();
        let mut frd_6205: Arr<f64> = <Arr<f64>>::u();
        let mut cu1_6206: Arr<f64> = <Arr<f64>>::u();
        let mut cu2_6207: Arr<f64> = <Arr<f64>>::u();
        let mut bw_6208: f64 = f64::NAN;
        let mut sl2_6209: Arr<f64> = <Arr<f64>>::u();
        let mut hc_2_8686: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_8687: f64 = f64::NAN;
        let mut x_3_8688: i64 = 0;
        let mut y_3_8690: f64 = f64::NAN;
        let mut y_4_8691: i64 = 0;
        let mut y_5_8692: i64 = 0;
        let mut a_2_8693: f64 = f64::NAN;
        let mut i_3_8695: i64 = 0;
        hc_6199 = self.f_mix_615(&self.f_mix_615(&s3_6084.get(), &self.f_T3_890(&Arr::of(vec![108.0, 184.0, 144.0]), &Arr::of(vec![44.0, 84.0, 80.0]), &Arr::of(vec![28.0, 60.0, 96.0]), &TW3_6079), 0.62), &s2_6083.get(), (0.25 + (0.5 * w_6081.r().get(4))));;
        hc_2_8686 = self.f_mix_615(&hc_6199, &self.f_T3_890(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![184.0, 184.0, 232.0]), &Arr::of(vec![160.0, 176.0, 232.0]), &TW3_6079), (0.75 * L_6080.r().d[2].get()));;
        x_6200 = 30;;
        'l1: while (x_6200 < 128) {
            y_6201 = i64f(m::round(((41.0 + (2.2 * m::sin((((x_6200 as f64) * 0.06) + 1.0)))) + m::sin(((x_6200 as f64) * 0.15)))));;
            self.f_vl_620_2(x_6200, y_6201, (54 - y_6201), &hc_2_8686, f64::NAN);
            x_6200 = x_6200 + 1;
        }
        a_6202 = self.f_clamp_2_0((L_6080.r().d[3].get() + (L_6080.r().d[4].get() * 0.5)), 0, 1);;
        if (a_6202 > 0.02) {
            i_6203 = 0;;
            'l2: while ((i_6203 as f64) < (26.0 * a_6202)) {
                y_3_8690 = ((((self.f_hsh_622_0(((i_6203 as f64) * 3.7)) * 60.0) + (t_6069.get() * 46.0)) % 60.0) - 6.0);;
                x_2_8687 = (30.0 + (((self.f_hsh_622_0(((i_6203 as f64) * 5.3)) * 98.0) + ((y_3_8690 * wi_6090.get()) * 0.6)) % 98.0));;
                self.f_line_623(x_2_8687, y_3_8690, (x_2_8687 + (2.4 * wi_6090.get())), (y_3_8690 + 4.0), &self.f_mix_615(&s3_6084.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 0.4);
                i_6203 = i_6203 + 1;
            }
        }
        if (L_6080.r().d[5].get() > 0.02) {
            i_3_8695 = 0;;
            'l3: while ((i_3_8695 as f64) < (24.0 * L_6080.r().d[5].get())) {
                self.f_px_617_0((30.0 + (((self.f_hsh_622_0(((i_3_8695 as f64) * 5.3)) * 98.0) + (2.0 * m::sin(((t_6069.get() * 0.7) + (i_3_8695 as f64))))) % 98.0)), (((self.f_hsh_622_0(((i_3_8695 as f64) * 3.7)) * 54.0) + (t_6069.get() * (3.0 + (2.0 * self.f_hsh_622_1(i_3_8695))))) % 54.0), [255.0, 255.0, 255.0], 0.7);
                i_3_8695 = i_3_8695 + 1;
            }
        }
        y_4_8691 = 0;;
        'l4: while (y_4_8691 < 54) {
            self.f_rect_618_2(0, y_4_8691, 28, 6, &self.f_mix_615(&wal_6085.get(), &self.f_T3_890(&Arr::of(vec![255.0, 244.0, 228.0]), &Arr::of(vec![176.0, 112.0, 88.0]), &Arr::of(vec![72.0, 72.0, 120.0]), &TW3_6079), (0.03 + (((y_4_8691 as f64) / 54.0) * 0.34))), f64::NAN);
            y_4_8691 = (y_4_8691 + 6);;
        }
        frm_6204 = self.f_mix_615(&wal_6085.get(), &self.f_T3_890(&Arr::of(vec![255.0, 250.0, 240.0]), &Arr::of(vec![200.0, 160.0, 144.0]), &Arr::of(vec![108.0, 120.0, 168.0]), &TW3_6079), 0.6);; frd_6205 = self.f_mix_615(&wal_6085.get(), &self.f_T3_890(&Arr::of(vec![216.0, 160.0, 152.0]), &Arr::of(vec![64.0, 40.0, 60.0]), &Arr::of(vec![24.0, 28.0, 64.0]), &TW3_6079), 0.5);;
        self.f_rect_618_2(28, 0, 2, 54, &frm_6204, f64::NAN);
        self.f_vl_620_2(30, 0, 54, &frd_6205, f64::NAN);
        self.f_rect_618_2(28, 52, 100, 2, &frm_6204, f64::NAN);
        cu1_6206 = self.f_mix_615(&wal_6085.get(), &self.f_T3_890(&Arr::of(vec![255.0, 224.0, 200.0]), &Arr::of(vec![168.0, 104.0, 88.0]), &Arr::of(vec![76.0, 80.0, 136.0]), &TW3_6079), 0.55);; cu2_6207 = self.f_mix_615(&wal_6085.get(), &self.f_T3_890(&Arr::of(vec![232.0, 168.0, 152.0]), &Arr::of(vec![124.0, 68.0, 72.0]), &Arr::of(vec![52.0, 56.0, 108.0]), &TW3_6079), 0.6);; bw_6208 = (1.0 + ((15.0 * self.f_smooth01_150_1(wi_6090.get(), 0.2, 0.9)) * (0.35 + (0.65 * self.f_gst_893(110.0, &S_6071)))));;
        y_5_8692 = 0;;
        'l5: while (y_5_8692 < 54) {
            x_3_8688 = i64f(m::round((121.0 - ((bw_6208 * m::pow(((y_5_8692 as f64) / 53.0), 1.5)) * (1.0 - ((0.25 * m::sin((((y_5_8692 as f64) * 0.13) - (S_6071.r().g_.get() * 1.6)))) * m::min(1.0, (wi_6090.get() * 2.0))))))));;
            self.f_span_616_0((x_3_8688 as f64), 128.0, y_5_8692, &cu1_6206, 1);
            a_2_8693 = (((128 - x_3_8688) as f64) / 7.0);;
            self.f_span_616_0((i64f(m::round(((x_3_8688 as f64) + (a_2_8693 * 2.4)))) as f64), (i64f(m::round(((x_3_8688 as f64) + (a_2_8693 * 3.4)))) as f64), y_5_8692, &cu2_6207, 1);
            self.f_span_616_0((i64f(m::round(((x_3_8688 as f64) + (a_2_8693 * 5.0)))) as f64), (i64f(m::round(((x_3_8688 as f64) + (a_2_8693 * 6.0)))) as f64), y_5_8692, &cu2_6207, 1);
            y_5_8692 = y_5_8692 + 1;
        }
        sil_6098.set(self.f_mix_615(&wal_6085.get(), &self.f_T3_890(&Arr::of(vec![200.0, 112.0, 108.0]), &Arr::of(vec![84.0, 40.0, 60.0]), &Arr::of(vec![28.0, 28.0, 68.0]), &TW3_6079), 0.55));; sl2_6209 = self.f_mix_615(&sil_6098.get(), &self.f_T3_890(&Arr::of(vec![255.0, 216.0, 200.0]), &Arr::of(vec![255.0, 156.0, 96.0]), &Arr::of(vec![120.0, 136.0, 192.0]), &TW3_6079), 0.4);;
        self.f_rect_618_3(0, 54, 128.0, 10, &sil_6098.get(), f64::NAN);
        self.f_hl_619_0(0, 54, 128.0, &sl2_6209, f64::NAN);
    }

    fn f_ell_638_2(&self, cx_4295: i64, cy_4296: f64, rx_4297: i64, ry_4298: f64, col_4299: &Arr<f64>, a_4300: f64) {
        let mut m_4301: f64 = f64::NAN;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_7882: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7883: f64 = f64::NAN;
        a_2_7883 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_7882 = self.f_C_1(&col_4299);;
        m_4301 = m::min((rx_4297 as f64), ry_4298);
        x0_4304 = ((cx_4295 - rx_4297) - 1);
        x1_4305 = ((cx_4295 + rx_4297) + 1);
        y0_4306 = i64f(m::floor(((cy_4296 - ry_4298) - 1.0)));
        y1_4307 = i64f(m::ceil(((cy_4296 + ry_4298) + 1.0)));
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - (cx_4295 as f64)) / (rx_4297 as f64));
                v_4309 = ((((y_4303 as f64) + 0.5) - cy_4296) / ry_4298);
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * m_4301) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617_1(x_4302, y_4303, &col_2_7882, (if (d_4310 >= 1.0) { a_2_7883 } else { (d_4310 * a_2_7883) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_hl_619_1(&self, x_4172: i64, y_4173: i64, w_4174: i64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_2(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_rect_618_4(&self, x_4165: i64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: [f64; 3], a_4170: f64) {
        let mut c_4169 = c_4169;
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_7854 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_7855 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_vl_620_3(&self, x_4177: i64, y_4178: i64, h_4179: i64, c_4180: [f64; 3], a_4181: f64) {
        self.f_rect_618_4(x_4177, y_4178, 1, h_4179, c_4180, a_4181);
    }

    fn f_save_644(&self) {
        self.g_SAVE_4019.put(&self.g_fb_5, f64::NAN);
    }

    fn f_anon_895(&self, sil_6098: &JC<Arr<f64>>, TW3_6079: &Cell<[f64; 3]>, can_6092: &Cell<f64>, wal_6085: &JC<Arr<f64>>, t_6069: &Cell<f64>, amb_6086: &JC<Arr<f64>>, L_6080: &JC<R<S12>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6210: i64 = 0;
        let mut p_6211: f64 = f64::NAN;
        let mut a_6212: f64 = f64::NAN;
        let mut e_6213: f64 = f64::NAN;
        let mut me_6214: Arr<f64> = <Arr<f64>>::u();
        let mut mh_6215: Arr<f64> = <Arr<f64>>::u();
        let mut fk_6216: f64 = f64::NAN;
        let mut ck_6217: Arr<f64> = <Arr<f64>>::u();
        let mut gt_6218: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8699: f64 = f64::NAN;
        let mut e_3_8700: f64 = f64::NAN;
        let mut ck_2_8703: Arr<f64> = <Arr<f64>>::u();
        self.f_ell_638_2(77, 61.5, 44, 2.4, &self.f_mix_615(&sil_6098.get(), &self.f_T3_890(&Arr::of(vec![156.0, 84.0, 104.0]), &Arr::of(vec![36.0, 20.0, 40.0]), &Arr::of(vec![12.0, 16.0, 48.0]), &TW3_6079), 0.65), 0.85);
        if (can_6092.get() > 0.01) {
            i_6210 = 0;;
            'l1: while (i_6210 < self.g_GLOW9_5977.r().len()) {
                p_6211 = self.g_GLOW9_5977.r().get(i_6210);;
                a_6212 = (self.g_GLOW9_5977.r().get((i_6210 + 1)) * can_6092.get());;
                e_6213 = ((l_g_fb_5.getif(p_6211) as f64) + (224.0 * a_6212));;
                l_g_fb_5.setf(p_6211, (if (e_6213 > 255.0) { 255.0 } else { e_6213 }));;
                e_2_8699 = ((l_g_fb_5.getif((p_6211 + 1.0)) as f64) + (136.0 * a_6212));;
                l_g_fb_5.setf((p_6211 + 1.0), (if (e_2_8699 > 255.0) { 255.0 } else { e_2_8699 }));;
                e_3_8700 = ((l_g_fb_5.getif((p_6211 + 2.0)) as f64) + (56.0 * a_6212));;
                l_g_fb_5.setf((p_6211 + 2.0), (if (e_3_8700 > 255.0) { 255.0 } else { e_3_8700 }));;
                i_6210 = (i_6210 + 2);;
            }
        }
        me_6214 = self.f_mix_615(&self.f_T3_890(&Arr::of(vec![88.0, 136.0, 156.0]), &Arr::of(vec![44.0, 56.0, 72.0]), &Arr::of(vec![32.0, 40.0, 76.0]), &TW3_6079), &Arr::of(vec![255.0, 176.0, 96.0]), (can_6092.get() * 0.18));; mh_6215 = self.f_mix_615(&self.f_T3_890(&Arr::of(vec![160.0, 204.0, 212.0]), &Arr::of(vec![128.0, 104.0, 88.0]), &Arr::of(vec![88.0, 112.0, 160.0]), &TW3_6079), &Arr::of(vec![255.0, 216.0, 144.0]), (can_6092.get() * 0.45));;
        self.f_rect_618_2(14, 31, 3, 1, &me_6214, f64::NAN);
        self.f_vl_620_2(13, 32, 2, &me_6214, f64::NAN);
        self.f_vl_620_2(17, 32, 2, &me_6214, f64::NAN);
        self.f_hl_619_1(13, 34, 5, &me_6214, f64::NAN);
        self.f_hl_619_1(11, 35, 9, &me_6214, f64::NAN);
        self.f_hl_619_1(10, 36, 11, &mh_6215, f64::NAN);
        self.f_rect_618_2(11, 37, 9, 14, &self.f_mix_615(&self.f_mix_615(&wal_6085.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), &Arr::of(vec![255.0, 176.0, 72.0]), (can_6092.get() * 0.72)), f64::NAN);
        self.f_rect_618_2(14, 44, 3, 7, &self.f_mix_615(&Arr::of(vec![255.0, 244.0, 224.0]), &Arr::of(vec![255.0, 232.0, 176.0]), can_6092.get()), f64::NAN);
        self.f_vl_620_3(15, 42, 2, [128.0, 96.0, 112.0], f64::NAN);
        if (can_6092.get() > 0.02) {
            fk_6216 = (m::sin((t_6069.get() * 2.6)) * 0.4);;
            self.f_ell_638_1(15.5, (41.5 - (fk_6216 * 0.3)), 1.5, ((2.9 + (fk_6216 * 0.5)) * can_6092.get()), &Arr::of(vec![255.0, 176.0, 48.0]), f64::NAN);
            self.f_ell_638_1(15.5, 42.2, 0.9, (1.5 * can_6092.get()), &Arr::of(vec![255.0, 252.0, 224.0]), f64::NAN);
        }
        self.f_vl_620_2(11, 37, 14, &me_6214, f64::NAN);
        self.f_vl_620_2(19, 37, 14, &me_6214, f64::NAN);
        self.f_rect_618_2(10, 51, 11, 2, &mh_6215, f64::NAN);
        self.f_rect_618_2(10, 53, 11, 2, &me_6214, f64::NAN);
        ck_6217 = self.f_mix_615(&Arr::of(vec![232.0, 174.0, 120.0]), &wal_6085.get(), 0.12);;
        ck_2_8703 = Arr::<f64>::of(vec![(ck_6217.get(0) * (0.3 + ((0.7 * amb_6086.r().get(0)) / 255.0))), (ck_6217.get(1) * (0.3 + ((0.7 * amb_6086.r().get(1)) / 255.0))), (ck_6217.get(2) * (0.3 + ((0.7 * amb_6086.r().get(2)) / 255.0)))]);;
        self.f_rect_618_2(52, 1, 50, 5, &ck_2_8703, f64::NAN);
        self.f_hl_619_1(52, 1, 50, &self.f_mix_615(&ck_2_8703, &Arr::of(vec![255.0, 240.0, 208.0]), 0.45), f64::NAN);
        self.f_hl_619_1(52, 5, 50, &self.f_mix_615(&ck_2_8703, &Arr::of(vec![128.0, 64.0, 92.0]), 0.4), f64::NAN);
        self.f_save_644();
        gt_6218 = self.f_T3_890(&Arr::of(vec![212.0, 251.0, 224.0]), &Arr::of(vec![255.0, 224.0, 160.0]), &Arr::of(vec![96.0, 200.0, 208.0]), &TW3_6079);;
        self.f_rect_618_0(36.0, 4, 83, 58, &gt_6218, ((((0.36 * TW3_6079.get()[0]) * (1.0 - (0.35 * L_6080.r().d[6].get()))) + (0.1 * TW3_6079.get()[1])) + (0.13 * TW3_6079.get()[2])));
        let _ = self.g_DP_5972.fill(0.0, f64::NAN, f64::NAN);
        self.g_SNP_5973.put(&self.g_fb_5, f64::NAN);
    }

    fn f_px_20(&self, x_371: i64, y_372: i64, c_373: &Arr<f64>, a_374: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_375: i64 = 0;
        let mut x_2_6527: i64 = 0;
        let mut y_2_6528: i64 = 0;
        let mut c_2_6529: Arr<f64> = <Arr<f64>>::u();
        x_2_6527 = x_371;;
        y_2_6528 = y_372;;
        if (((((x_2_6527 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6527 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6528 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6528 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6529 = self.f_C_1(&c_373);;
        i_375 = (((y_2_6528 * 128) + x_2_6527) * 3);
        if (a_374.is_nan() || (a_374 >= 1.0)) {
            l_g_fb_5.set(i_375, c_2_6529.get(0));;
            l_g_fb_5.set((i_375 + 1), c_2_6529.get(1));;
            l_g_fb_5.set((i_375 + 2), c_2_6529.get(2));;
        } else {
            if (a_374 > 0.0) {
                l_g_fb_5.seti(i_375, (i32f((((l_g_fb_5.geti(i_375) as f64) + ((c_2_6529.get(0) - (l_g_fb_5.geti(i_375) as f64)) * a_374)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_375 + 1), (i32f((((l_g_fb_5.geti((i_375 + 1)) as f64) + ((c_2_6529.get(1) - (l_g_fb_5.geti((i_375 + 1)) as f64)) * a_374)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_375 + 2), (i32f((((l_g_fb_5.geti((i_375 + 2)) as f64) + ((c_2_6529.get(2) - (l_g_fb_5.geti((i_375 + 2)) as f64)) * a_374)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_arc_29(&self, cx_437: i64, cy_438: i64, r_439: i64, a0_440: f64, a1_441: i64, c_442: &Arr<f64>, a_443: f64, th_444: i64) {
        let mut R_445: f64 = f64::NAN;
        let mut lo_446: f64 = f64::NAN;
        let mut k_447: i64 = 0;
        let mut span_448: f64 = f64::NAN;
        let mut j_449: i64 = 0;
        let mut i_450: i64 = 0;
        let mut d_451: f64 = f64::NAN;
        let mut ang_452: f64 = f64::NAN;
        let mut rel_453: f64 = f64::NAN;
        let mut th_2_6546: i64 = 0;
        th_2_6546 = { let t0 = th_444; if (t0 != 0) { t0 } else { 1 } };;
        R_445 = ((r_439 as f64) + 0.5);
        lo_446 = (R_445 - (th_2_6546 as f64));
        k_447 = (r_439 + 1);
        span_448 = ((a1_441 as f64) - a0_440);
        j_449 = (-k_447);
        'l1: while (j_449 <= k_447) {
            i_450 = (-k_447);
            'l2: while (i_450 <= k_447) {
                d_451 = m::sqrt((((i_450 * i_450) + (j_449 * j_449)) as f64));
                if ((d_451 <= R_445) && (d_451 > lo_446)) {
                    ang_452 = m::atan2((j_449 as f64), (i_450 as f64));
                    rel_453 = ((((ang_452 - a0_440) % 6.283185307179586) + 6.283185307179586) % 6.283185307179586);
                    if (rel_453 <= span_448) {
                        self.f_px_20((cx_437 + i_450), (cy_438 + j_449), &c_442, a_443);
                    }
                }
                i_450 = i_450 + 1;
            }
            j_449 = j_449 + 1;
        }
    }

    fn f_smooth01_150_2(&self, p_1389: f64, a_1390: f64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - a_1390) / ((b_1391 as f64) - a_1390)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_smooth01_150_3(&self, p_1389: f64, a_1390: i64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - (a_1390 as f64)) / (b_1391 - (a_1390 as f64))), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_clamp_2_1(&self, v_322: f64, a_323: f64, b_324: f64) -> f64 {
        return (if (v_322 < a_323) { a_323 } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
    }

    fn f_anon_897(&self, S_6071: &JC<R<S8>>, dt_6070: &Cell<f64>, now_6072: &Cell<i64>, ph_6073: &Cell<i64>, nd_6077: &Cell<f64>, plan_6099: &JC<Arr<Sym>>, t_6069: &Cell<f64>, wi_6090: &Cell<f64>, L_6080: &JC<R<S12>>, ug_6101: &Cell<f64>) {
        let mut a_6228: f64 = f64::NAN;
        let mut fr1_6229: f64 = f64::NAN;
        if (S_6071.r().rb_.get() >= 0.0) {
            { let t0 = S_6071.get(); let t1 = t0.rb_.get(); let t2 = (t1 + dt_6070.get()); t0.rb_.set(t2);  };
            { let t3 = S_6071.get(); let t4 = self.f_clamp_2_0((S_6071.r().ro_.get() + (if ((now_6072.get() < 4) && !(ph_6073.get() != 0)) { dt_6070.get() } else { ((-dt_6070.get()) / 3.5) })), 0, 1); t3.ro_.set(t4); };
            a_6228 = ((((S_6071.r().ro_.get() * (1.0 - nd_6077.get())) * self.f_smooth01_150_0(S_6071.r().rb_.get(), 7, 13)) * (1.0 - self.f_smooth01_150_0(S_6071.r().rb_.get(), 85, 95))) * 0.62);;
            if ((S_6071.r().rb_.get() > 96.0) || ((S_6071.r().ro_.get() <= 0.0) && (S_6071.r().rb_.get() > 2.0))) {
                S_6071.r().rb_.set(-1.0);;
            }
            if (a_6228 > 0.01) {
                (Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 106.0, 120.0]), Arr::of(vec![255.0, 176.0, 80.0]), Arr::of(vec![255.0, 240.0, 128.0]), Arr::of(vec![104.0, 220.0, 136.0]), Arr::of(vec![88.0, 176.0, 255.0]), Arr::of(vec![160.0, 128.0, 240.0])])).for_each(|b0_: Arr<f64>, b1_: i64| { let mut q_6230: Arr<f64> = b0_; let mut i_6231: i64 = b1_;         self.f_arc_29(80, 46, (29 - i_6231), (-3.141592653589793), 0, &q_6230, a_6228, 1);
 });
                self.g_SNP_5973.put(&self.g_fb_5, f64::NAN);
            }
        }
        plan_6099.set(self.g_PLAN_5995.at(now_6072.get()).get(ph_6073.get()));; fr1_6229 = (m::sin((t_6069.get() * 0.7)) * 0.05);;
        
        S_6071.r().uf_.set((if ((now_6072.get() == 3) && (S_6071.r().ch_.get() > 3.0)) { ((S_6071.r().uf_.get() + dt_6070.get()) % 40.0) } else { (if (S_6071.r().uf_.get() < 14.0) { m::min(14.0, (S_6071.r().uf_.get() + (dt_6070.get() * 2.0))) } else { 14.0 }) }));;
        ug_6101.set((if ((now_6072.get() == 3) || (S_6071.r().uf_.get() < 14.0)) { (self.f_smooth01_150_2(S_6071.r().uf_.get(), 0.5, 13) * (1.0 - self.f_smooth01_150_3(S_6071.r().uf_.get(), 34, 39.9))) } else { 1.0 }));;
        if ((now_6072.get() != 3) && (S_6071.r().uf_.get() >= 14.0)) {
            ug_6101.set(1.0);;
        }
        { let t5 = S_6071.get(); let t6 = (if ((S_6071.r().ug_.get()).is_nan()) { ug_6101.get() } else { (S_6071.r().ug_.get() + self.f_clamp_2_1((ug_6101.get() - S_6071.r().ug_.get()), ((-dt_6070.get()) * 0.35), (dt_6070.get() * 0.35))) }); t5.ug_.set(t6); };
        ug_6101.set(S_6071.r().ug_.get());;
    }

    fn f_fsw_899(&self, x_6232: f64, wi_6090: &Cell<f64>, S_6071: &JC<R<S8>>, L_6080: &JC<R<S12>>) -> f64 {
        return (((((0.05 + (wi_6090.get() * 0.22)) * m::sin(((S_6071.r().g_.get() * 1.1) - (x_6232 * 0.03)))) + (if (wi_6090.get() > 0.15) { ((wi_6090.get() - 0.15) * (0.25 + (0.75 * self.f_gst_893(x_6232, &S_6071)))) } else { 0.0 })) + (self.f_smooth01_150_2(L_6080.r().d[7].get(), 0.2, 1) * 1.0)) + (0.55 * L_6080.r().d[2].get()));
    }

    fn f_fern_900(&self, bx_6233: i64, by_6234: i64, ang_6235: f64, len_6236: i64, curl_6237: f64, col_6238: &Arr<f64>, hi_6239: &Arr<f64>, sw_6240: f64) -> [f64; 2] {
        let mut x_6241: f64 = f64::NAN;
        let mut y_6242: f64 = f64::NAN;
        let mut a_6243: f64 = f64::NAN;
        let mut i_6244: i64 = 0;
        let mut l_6245: f64 = f64::NAN;
        let mut nx_6246: f64 = f64::NAN;
        let mut ny_6247: f64 = f64::NAN;
        let mut fx_6248: f64 = f64::NAN;
        let mut fy_6249: f64 = f64::NAN;
        x_6241 = (bx_6233 as f64);
        y_6242 = (by_6234 as f64);
        i_6244 = 0;;
        'l1: while (i_6244 < len_6236) {
            a_6243 = (ang_6235 + (((curl_6237 + sw_6240) * (i_6244 as f64)) / (len_6236 as f64)));;
            x_6241 = (x_6241 + m::cos(a_6243));;
            y_6242 = (y_6242 + m::sin(a_6243));;
            self.f_px_617_2(x_6241, y_6242, &hi_6239, f64::NAN);
            if ((i_6244 > 3) && ((i_6244 % 2) == 0)) {
                l_6245 = (((5.5 * m::sin((3.141592653589793 * m::min(1.0, ((((len_6236 - i_6244) + 2) as f64) / (len_6236 as f64)))))) * 0.95) + 0.6);
                nx_6246 = (-m::sin(a_6243));
                ny_6247 = m::cos(a_6243);
                fx_6248 = (m::cos(a_6243) * 0.5);
                fy_6249 = (m::sin(a_6243) * 0.5);
                self.f_line_623(x_6241, y_6242, (x_6241 + ((nx_6246 + fx_6248) * l_6245)), (y_6242 + ((ny_6247 + fy_6249) * l_6245)), &col_6238, f64::NAN);
                self.f_line_623(x_6241, y_6242, (x_6241 + (((-nx_6246) + fx_6248) * l_6245)), (y_6242 + (((-ny_6247) + fy_6249) * l_6245)), &hi_6239, f64::NAN);
            }
            i_6244 = i_6244 + 1;
        }
        return [x_6241, y_6242];
    }

    fn f_mark_896(&self, z_6219: i64, ya_6220: f64, yb_6221: f64, xa_6222: f64, xb_6223: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_SNP_5973 = self.g_SNP_5973.sl();
        let l_g_DP_5972 = self.g_DP_5972.sl();
        let mut y_6224: f64 = f64::NAN;
        let mut p_6225: f64 = f64::NAN;
        let mut e_6226: f64 = f64::NAN;
        let mut i_6227: f64 = f64::NAN;
        let mut ya_2_8704: f64 = f64::NAN;
        let mut yb_2_8705: f64 = f64::NAN;
        let mut xa_2_8706: f64 = f64::NAN;
        let mut xb_2_8707: f64 = f64::NAN;
        ya_2_8704 = { let t0 = ya_6220; if tr(t0) { t0 } else { 10.0 } };;
        yb_2_8705 = { let t1 = yb_6221; if tr(t1) { t1 } else { 62.0 } };;
        xa_2_8706 = { let t2 = xa_6222; if tr(t2) { t2 } else { 36.0 } };;
        xb_2_8707 = { let t3 = xb_6223; if tr(t3) { t3 } else { 119.0 } };;
        y_6224 = ya_2_8704;
        'l1: while (y_6224 < yb_2_8705) {
            p_6225 = ((y_6224 * 128.0) + xa_2_8706);
            e_6226 = ((y_6224 * 128.0) + xb_2_8707);
            i_6227 = (p_6225 * 3.0);
            'l2: while (p_6225 < e_6226) {
                if (((l_g_fb_5.getif(i_6227) != l_g_SNP_5973.getif(i_6227)) || (l_g_fb_5.getif((i_6227 + 1.0)) != l_g_SNP_5973.getif((i_6227 + 1.0)))) || (l_g_fb_5.getif((i_6227 + 2.0)) != l_g_SNP_5973.getif((i_6227 + 2.0)))) {
                    l_g_DP_5972.setif(p_6225, z_6219);;
                    l_g_SNP_5973.setif(i_6227, l_g_fb_5.getif(i_6227));;
                    l_g_SNP_5973.setif((i_6227 + 1.0), l_g_fb_5.getif((i_6227 + 1.0)));;
                    l_g_SNP_5973.setif((i_6227 + 2.0), l_g_fb_5.getif((i_6227 + 2.0)));;
                }
                p_6225 = p_6225 + 1.0; i_6227 = (i_6227 + 3.0);;
            }
            y_6224 = y_6224 + 1.0;
        }
    }

    fn f_lerp_3_0(&self, a_325: i64, b_326: f64, t_327: f64) -> f64 {
        return ((a_325 as f64) + ((b_326 - (a_325 as f64)) * t_327));
    }

    fn f_lerp_3_1(&self, a_325: i64, b_326: i64, t_327: f64) -> f64 {
        return ((a_325 as f64) + (((b_326 - a_325) as f64) * t_327));
    }

    fn f_lerp_3_2(&self, a_325: f64, b_326: f64, t_327: f64) -> f64 {
        return (a_325 + ((b_326 - a_325) * t_327));
    }

    fn f_hl_619_2(&self, x_4172: i64, y_4173: i64, w_4174: i64, c_4175: [f64; 3], a_4176: f64) {
        self.f_rect_618_4(x_4172, y_4173, w_4174, 1, c_4175, a_4176);
    }

    fn f_px_617_3(&self, x_4161: i64, y_4162: i64, c_4163: [f64; 3], a_4164: f64) {
        let mut c_4163 = c_4163;
        let mut a_4164 = a_4164;
        let mut x_2_7852: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_7852 = ((i32i((x_4161 + 512)) | i32i(0)) - 512);;
        if (((x_2_7852 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7852 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_1((x_2_7852 as f64), ((x_2_7852 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), c_4163, a_4164);
    }

    fn f_leafDraw_939(&self, S_6071: &JC<R<S8>>, t_6069: &Cell<f64>) {
        let mut f_6476: R<S23> = <R<S23>>::u();
        let mut m_6477: i64 = 0;
        let mut mv_6478: bool = false;
        let mut x_6479: i64 = 0;
        let mut y_6480: i64 = 0;
        f_6476 = S_6071.r().lf_.get();
        m_6477 = (i64f(m::floor((t_6069.get() * 6.0))) % 3);
        mv_6478 = (f_6476.p_.get() > 0.0);
        x_6479 = i64f(m::round(f_6476.x_.get()));
        y_6480 = i64f(m::round(f_6476.y_.get()));
        if (!mv_6478 || (m_6477 == 0)) {
            self.f_hl_619_2((x_6479 - 2), y_6480, 5, [255.0, 136.0, 56.0], f64::NAN);
            self.f_hl_619_2((x_6479 - 1), (y_6480 - 1), 3, [255.0, 184.0, 80.0], f64::NAN);
        } else {
            if (m_6477 == 1) {
                self.f_rect_618_4((x_6479 - 1), (y_6480 - 3), 2, 4, [255.0, 136.0, 56.0], f64::NAN);
                self.f_px_617_3(x_6479, (y_6480 - 4), [255.0, 184.0, 80.0], f64::NAN);
            } else {
                self.f_hl_619_2((x_6479 - 2), (y_6480 - 1), 3, [255.0, 184.0, 80.0], f64::NAN);
                self.f_hl_619_2((x_6479 - 1), y_6480, 3, [255.0, 136.0, 56.0], f64::NAN);
                self.f_px_617_3((x_6479 + 2), (y_6480 - 2), [255.0, 136.0, 56.0], f64::NAN);
            }
        }
    }

    fn f_leafBack_938(&self, S_6071: &JC<R<S8>>, first_6074: &Cell<bool>, now_6072: &Cell<i64>, ph_6073: &Cell<i64>, wi_6090: &Cell<f64>, dt_6070: &Cell<f64>, t_6069: &Cell<f64>) {
        let mut f_6473: R<S23> = <R<S23>>::u();
        let mut on_6474: bool = false;
        let mut u_6475: f64 = f64::NAN;
        f_6473 = S_6071.r().lf_.get();
        if ((first_6074.get() && (now_6072.get() == 2)) && !(ph_6073.get() != 0)) {
            f_6473.m_.set(2.0);;
            f_6473.x_.set(68.0);;
            f_6473.y_.set(53.0);;
            f_6473.p_.set(0.0);;
            {  let t0 = {  let t1 = 68.0; f_6473.x1_.set(t1); t1 }; f_6473.x0_.set(t0); };
            f_6473.w_.set(2.0);;
        }
        on_6474 = (((now_6072.get() == 2) && !(ph_6073.get() != 0)) && (wi_6090.get() > 0.45));
        if (f_6473.m_.get() == 0.0) {
            if on_6474 {
                f_6473.m_.set(1.0);;
                f_6473.p_.set(0.0);;
            }
            return;
        }
        if ((f_6473.m_.get() == 1.0) || (f_6473.m_.get() == 3.0)) {
            {  let t2 = f_6473.p_.get(); let t3 = (t2 + (dt_6070.get() / 1.8)); f_6473.p_.set(t3);  };
            if (f_6473.p_.get() >= 1.0) {
                f_6473.m_.set(((if (f_6473.m_.get() == 1.0) { 2 } else { 0 }) as f64));;
                f_6473.p_.set(0.0);;
                {  let t4 = {  let t5 = {  let t6 = 66.0; f_6473.x1_.set(t6); t6 }; f_6473.x0_.set(t5); t5 }; f_6473.x_.set(t4); };
                f_6473.y_.set(53.0);;
                f_6473.w_.set(3.0);;
                return;
            }
            u_6475 = (if (f_6473.m_.get() == 1.0) { f_6473.p_.get() } else { (1.0 - f_6473.p_.get()) });
            {  let t7 = self.f_lerp_3_0(104, (if (f_6473.m_.get() == 3.0) { f_6473.xs_.get() } else { 66.0 }), u_6475); f_6473.x_.set(t7); };
            {  let t8 = (self.f_lerp_3_1(42, 53, u_6475) - ((60.0 * u_6475) * (1.0 - u_6475))); f_6473.y_.set(t8); };
            f_6473.bk_.set((u_6475 < 0.3));;
        } else {
            {  let t9 = f_6473.w_.get(); let t10 = (t9 - dt_6070.get()); f_6473.w_.set(t10);  };
            if (f_6473.p_.get() > 0.0) {
                {  let t11 = f_6473.p_.get(); let t12 = (t11 + (dt_6070.get() / 1.3)); f_6473.p_.set(t12);  };
                if (f_6473.p_.get() >= 1.0) {
                    f_6473.p_.set(0.0);;
                    f_6473.x0_.set(f_6473.x1_.get());;
                    f_6473.w_.set(2.6);;
                }
            } else {
                if !on_6474 {
                    f_6473.m_.set(3.0);;
                    f_6473.p_.set(0.001);;
                    f_6473.xs_.set(f_6473.x0_.get());;
                    return;
                } else {
                    if (((f_6473.w_.get() < 0.0) && (S_6071.r().to_.get()).some()) && (m::abs((S_6071.r().to_.r().x_.get() - f_6473.x0_.get())) < 14.0)) {
                        f_6473.p_.set(0.001);;
                        f_6473.x1_.set(((if (f_6473.x0_.get() < 76.0) { 91 } else { 65 }) as f64));;
                    }
                }
            }
            {  let t13 = self.f_lerp_3_2(f_6473.x0_.get(), f_6473.x1_.get(), self.f_sm_891(f_6473.p_.get())); f_6473.x_.set(t13); };
            f_6473.y_.set((53.0 - ((((18.0 * f_6473.p_.get()) * (1.0 - f_6473.p_.get())) * 4.0) * 0.8)));;
            f_6473.bk_.set(false);;
        }
        if f_6473.bk_.get() {
            self.f_leafDraw_939(&S_6071, &t_6069);
        }
    }

    fn f_ridge_875_0(&self, x_6005: f64) -> f64 {
        return (((42.0 + (1.2 * m::sin((x_6005 * 0.13)))) - (9.0 * m::exp((-(m::sq(((x_6005 - 106.0) / 13.0))))))) - (2.5 * m::exp((-(m::sq(((x_6005 - 40.0) / 8.0)))))));
    }

    fn f_rect_618_5(&self, x_4165: f64, y_4166: f64, w_4167: f64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_7854 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_7855 = i64f(m::ceil(w_4167));;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_3(&self, x_4172: f64, y_4173: f64, w_4174: f64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_5(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_anon_901(&self, wi_6090: &Cell<f64>, S_6071: &JC<R<S8>>, L_6080: &JC<R<S12>>, m1_6102: &JC<Arr<f64>>, act_6075: &JC<Arr<f64>>, sum_6076: &Cell<f64>, TW3_6079: &Cell<[f64; 3]>, m2_6103: &JC<Arr<f64>>, wh_6104: &JC<Arr<f64>>, first_6074: &Cell<bool>, now_6072: &Cell<i64>, ph_6073: &Cell<i64>, dt_6070: &Cell<f64>, t_6069: &Cell<f64>, fL_6105: &Cell<f64>, pcx_6106: &Cell<f64>, pcy_6107: &Cell<f64>, prx_6108: &Cell<f64>, pry_6109: &Cell<f64>, WF_6110: &Cell<f64>, wa_6111: &JC<Arr<f64>>, s2_6083: &JC<Arr<f64>>, s3_6084: &JC<Arr<f64>>, wb_6112: &JC<Arr<f64>>, fl_6094: &Cell<f64>, ice_6113: &Cell<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_GN_5968 = self.g_GN_5968.sl();
        let mut fd_6250: Arr<f64> = <Arr<f64>>::u();
        let mut fh_6251: Arr<f64> = <Arr<f64>>::u();
        let mut snw_6252: [f64; 3] = <[f64; 3]>::u();
        let mut G_6253: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut peb_6254: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut slu_6255: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6256: f64 = f64::NAN;
        let mut sh2_6257: f64 = f64::NAN;
        let mut i_6258: i64 = 0;
        let mut p_6259: f64 = f64::NAN;
        let mut q_6260: f64 = f64::NAN;
        let mut j_6261: f64 = f64::NAN;
        let mut a_6262: f64 = f64::NAN;
        let mut x_6263: f64 = f64::NAN;
        let mut y_6264: f64 = f64::NAN;
        let mut wv_6265: f64 = f64::NAN;
        let mut i_2_8717: i64 = 0;
        let mut i_3_8718: i64 = 0;
        let mut i_4_8719: i64 = 0;
        let mut q_2_8721: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8724: f64 = f64::NAN;
        let mut a_4_8726: f64 = f64::NAN;
        let mut x_3_8728: f64 = f64::NAN;
        let mut y_3_8730: f64 = f64::NAN;
        fd_6250 = Arr::of(vec![63.0, 159.0, 128.0]);; fh_6251 = Arr::of(vec![108.0, 196.0, 154.0]);; snw_6252 = [244.0, 250.0, 255.0];;
        let _ = self.f_fern_900(43, 44, (-1.35), 22, (-0.5), &fd_6250, &fh_6251, self.f_fsw_899(43.0, &wi_6090, &S_6071, &L_6080));
        self.f_mark_896(2, 14.0, 50.0, 36.0, 74.0);
        m1_6102.set(self.f_P_888(&self.g_MO1_5958, &act_6075, &S_6071, &sum_6076, &TW3_6079));; m2_6103.set(self.f_P_888(&self.g_MO2_5959, &act_6075, &S_6071, &sum_6076, &TW3_6079));; G_6253 = Arr::<Arr<f64>>::of(vec![self.f_mix_615(&m1_6102.get(), &Arr::of(vec![255.0, 255.0, 192.0]), 0.25), m1_6102.get(), m2_6103.get(), self.f_mix_615(&m2_6103.get(), &Arr::of(vec![28.0, 104.0, 88.0]), 0.4), self.f_C_1(&Arr::of(vec![138.0, 74.0, 104.0])), self.f_C_1(&Arr::of(vec![176.0, 104.0, 128.0]))]);; peb_6254 = (Arr::<Arr<f64>>::of(vec![Arr::of(vec![214.0, 228.0, 234.0]), Arr::of(vec![156.0, 196.0, 208.0]), Arr::of(vec![240.0, 200.0, 184.0]), Arr::of(vec![184.0, 168.0, 216.0])])).map(|b0_: Arr<f64>, b1_: i64| { self.f_C_1(&b0_) });; wh_6104.set(self.f_C_1(&Arr::of(vec![248.0, 251.0, 255.0])));; slu_6255 = self.f_C_1(&Arr::of(vec![184.0, 196.0, 212.0]));; sc_6256 = (L_6080.r().d[2].get() * 1.05);; sh2_6257 = (L_6080.r().d[8].get() * 0.62);;
        self.f_leafBack_938(&S_6071, &first_6074, &now_6072, &ph_6073, &wi_6090, &dt_6070, &t_6069);
        i_6258 = 0;;
        'l1: while (i_6258 < self.g_GR_5967.len()) {
            'c1: {
                p_6259 = self.g_GR_5967.get(i_6258);;
                q_6260 = self.g_GR_5967.get((i_6258 + 1));;
                q_2_8721 = G_6253.getf(q_6260);;
                if !((sc_6256 > 0.01) || (sh2_6257 > 0.01)) {
                    l_g_fb_5.setf(p_6259, q_2_8721.get(0));;
                    l_g_fb_5.setf((p_6259 + 1.0), q_2_8721.get(1));;
                    l_g_fb_5.setf((p_6259 + 2.0), q_2_8721.get(2));;
                    break 'c1;
                }
                j_6261 = l_g_GN_5968.getf((p_6259 / 3.0));;
                a_6262 = (if (self.g_GR_5967.get((i_6258 + 1)) < 4.0) { self.f_clamp_2_0(((sc_6256 - j_6261) * 5.0), 0, 1) } else { 0.0 });;
                if (a_6262 > 0.0) {
                    q_2_8721 = self.f_mix_615(&q_2_8721, &wh_6104.get(), (a_6262 * (if (self.g_GR_5967.get((i_6258 + 1)) == 3.0) { 0.75 } else { 1.0 })));;
                }
                if ((sh2_6257 > 0.01) && (self.g_GR_5967.get((i_6258 + 1)) < 4.0)) {
                    a_2_8724 = self.f_clamp_2_0(((sh2_6257 - j_6261) * 4.0), 0, 1);;
                    if (a_2_8724 > 0.0) {
                        q_2_8721 = self.f_mix_615(&q_2_8721, &(if (j_6261 < (sh2_6257 * 0.62)) { wh_6104.get() } else { slu_6255.clone() }), (a_2_8724 * 0.95));;
                    }
                }
                l_g_fb_5.setf(p_6259, q_2_8721.get(0));;
                l_g_fb_5.setf((p_6259 + 1.0), q_2_8721.get(1));;
                l_g_fb_5.setf((p_6259 + 2.0), q_2_8721.get(2));;
            }
            i_6258 = (i_6258 + 2);;
        }
        i_2_8717 = 0;;
        'l2: while (i_2_8717 < 17) {
            self.f_ell_638_1((40.0 + ((i_2_8717 as f64) * 4.7)), (58.8 + (((i_2_8717 % 2) as f64) * 1.2)), 2.7, 1.8, &peb_6254.get((i_2_8717 % 4)), f64::NAN);
            i_2_8717 = i_2_8717 + 1;
        }
        i_3_8718 = 0;;
        'l3: while (i_3_8718 < 9) {
            x_6263 = (Arr::<f64>::of(vec![56.0, 60.0, 64.0, 86.0, 89.0, 93.0, 83.0, 98.0, 53.0])).get(i_3_8718);;
            y_6264 = self.f_ridge_875_0(x_6263);;
            a_4_8726 = (self.f_fsw_899(x_6263, &wi_6090, &S_6071, &L_6080) * 6.0);;
            if (L_6080.r().d[2].get() < 0.8) {
                self.f_line_623(x_6263, y_6264, (x_6263 + a_4_8726), (y_6264 - (((3 + (i_3_8718 % 3)) as f64) * (1.0 - L_6080.r().d[2].get()))), &self.f_mix_615(&m1_6102.get(), &wh_6104.get(), (L_6080.r().d[2].get() * 0.8)), f64::NAN);
            }
            i_3_8718 = i_3_8718 + 1;
        }
        self.f_mark_896(3, f64::NAN, f64::NAN, f64::NAN, f64::NAN);
        fL_6105.set(self.f_sm_891(L_6080.r().d[9].get()));; pcx_6106.set((71.0 + (6.0 * fL_6105.get())));; pcy_6107.set((46.2 - (1.6 * fL_6105.get())));; prx_6108.set((13.0 + (46.0 * fL_6105.get())));; pry_6109.set((2.9 + (1.4 * fL_6105.get())));; WF_6110.set((54.5 - (8.5 * fL_6105.get())));; wv_6265 = m::max(0.0, (wi_6090.get() - 0.4));;
        wa_6111.set(self.f_mix_615(&self.f_mix_615(&s2_6083.get(), &s3_6084.get(), 0.35), &self.f_T3_890(&Arr::of(vec![64.0, 176.0, 224.0]), &Arr::of(vec![32.0, 88.0, 104.0]), &Arr::of(vec![28.0, 80.0, 144.0]), &TW3_6079), (0.45 - (0.15 * TW3_6079.get()[1]))));; wb_6112.set(self.f_mix_615(&wa_6111.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45));;
        if (fl_6094.get() > 0.0) {
            wa_6111.set(self.f_mix_615(&wa_6111.get(), &Arr::of(vec![255.0, 232.0, 216.0]), (fl_6094.get() * 0.5)));;
        }
        ice_6113.set(self.f_clamp_2_0(((L_6080.r().d[2].get() * 1.2) + (L_6080.r().d[8].get() * 0.5)), 0, 1));;
        self.f_ell_638_1(pcx_6106.get(), pcy_6107.get(), (prx_6108.get() + 1.0), (pry_6109.get() + 0.8), &self.f_mix_615(&self.f_mix_615(&m2_6103.get(), &Arr::of(vec![28.0, 88.0, 88.0]), 0.45), &wh_6104.get(), ice_6113.get()), f64::NAN);
        self.f_ell_638_1(pcx_6106.get(), pcy_6107.get(), prx_6108.get(), pry_6109.get(), &self.f_mix_615(&wa_6111.get(), &Arr::of(vec![212.0, 236.0, 250.0]), (ice_6113.get() * 0.55)), f64::NAN);
        i_4_8719 = 0;;
        'l4: while (i_4_8719 < 5) {
            x_3_8728 = (((pcx_6106.get() - (prx_6108.get() * 0.6)) + (((i_4_8719 as f64) * prx_6108.get()) * 0.3)) + (m::sin(((t_6069.get() * 0.5) + (i_4_8719 as f64))) * 1.5));;
            y_3_8730 = ((pcy_6107.get() - (pry_6109.get() * 0.5)) + (((((i_4_8719 * 2) % 3) as f64) * pry_6109.get()) * 0.45));;
            self.f_hl_619_3(x_3_8728, (y_3_8730 - (i64f(m::round(((wv_6265 * 1.6) * m::sin(((t_6069.get() * 2.4) + (i_4_8719 as f64)))))) as f64)), (3.0 + (2.0 * wv_6265)), &wb_6112.get(), (0.55 - (0.3 * ice_6113.get())));
            i_4_8719 = i_4_8719 + 1;
        }
    }

    fn f_hl_619_4(&self, x_4172: f64, y_4173: i64, w_4174: i64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_0(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_rect_618_6(&self, x_4165: f64, y_4166: f64, w_4167: i64, h_4168: i64, c_4169: [f64; 3], a_4170: f64) {
        let mut c_4169 = c_4169;
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_7854 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_7855 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_cap_639(&self, x0_4311: f64, y0_4312: f64, x1_4313: f64, y1_4314: f64, w_4315: f64, col_4316: &Arr<f64>, a_4317: f64) {
        let mut dx_4318: f64 = f64::NAN;
        let mut dy_4319: f64 = f64::NAN;
        let mut L2_4320: f64 = f64::NAN;
        let mut h_4321: f64 = f64::NAN;
        let mut x_4322: i64 = 0;
        let mut y_4323: i64 = 0;
        let mut xa_4324: i64 = 0;
        let mut xb_4325: i64 = 0;
        let mut ya_4326: i64 = 0;
        let mut yb_4327: i64 = 0;
        let mut qx_4328: f64 = f64::NAN;
        let mut qy_4329: f64 = f64::NAN;
        let mut t_4330: f64 = f64::NAN;
        let mut ex_4331: f64 = f64::NAN;
        let mut ey_4332: f64 = f64::NAN;
        let mut d_4333: f64 = f64::NAN;
        let mut col_2_7888: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7889: f64 = f64::NAN;
        a_2_7889 = (if a_4317.is_nan() { 1.0 } else { a_4317 });;
        col_2_7888 = self.f_C_1(&col_4316);;
        dx_4318 = (x1_4313 - x0_4311);
        dy_4319 = (y1_4314 - y0_4312);
        L2_4320 = { let t0 = ((dx_4318 * dx_4318) + (dy_4319 * dy_4319)); if tr(t0) { t0 } else { 1.0 } };
        h_4321 = (w_4315 / 2.0);
        xa_4324 = i64f(m::floor(((m::min(x0_4311, x1_4313) - h_4321) - 1.0)));
        xb_4325 = i64f(m::ceil(((m::max(x0_4311, x1_4313) + h_4321) + 1.0)));
        ya_4326 = i64f(m::floor(((m::min(y0_4312, y1_4314) - h_4321) - 1.0)));
        yb_4327 = i64f(m::ceil(((m::max(y0_4312, y1_4314) + h_4321) + 1.0)));
        y_4323 = ya_4326;;
        'l1: while (y_4323 <= yb_4327) {
            x_4322 = xa_4324;;
            'l2: while (x_4322 <= xb_4325) {
                qx_4328 = (((x_4322 as f64) + 0.5) - x0_4311);
                qy_4329 = (((y_4323 as f64) + 0.5) - y0_4312);
                t_4330 = self.f_clamp_2_0((((qx_4328 * dx_4318) + (qy_4329 * dy_4319)) / L2_4320), 0, 1);
                ex_4331 = (qx_4328 - (dx_4318 * t_4330));
                ey_4332 = (qy_4329 - (dy_4319 * t_4330));
                d_4333 = ((h_4321 + 0.5) - m::sqrt(((ex_4331 * ex_4331) + (ey_4332 * ey_4332))));
                if (d_4333 > 0.0) {
                    self.f_px_617_1(x_4322, y_4323, &col_2_7888, (if (d_4333 >= 1.0) { a_2_7889 } else { (d_4333 * a_2_7889) }));
                }
                x_4322 = x_4322 + 1;
            }
            y_4323 = y_4323 + 1;
        }
    }

    fn f_evOf_161(&self, c_1468: &R<S9>, ident_1469: Sym) -> R<S1> {
        let mut S_1470: R<S6> = <R<S6>>::u();
        let mut a_1471: R<S1> = <R<S1>>::u();
        S_1470 = c_1468.st_.r().ev_.get();
        a_1471 = (if S_1470.clone().some() { S_1470.act_.get() } else { <R<S1>>::u() });
        return (if (a_1471.clone().some() && (a_1471.d_.r().id_.get() == ident_1469)) { a_1471.clone() } else { <R<S1>>::u() });
    }

    fn f_ell_638_3(&self, cx_4295: i64, cy_4296: i64, rx_4297: f64, ry_4298: f64, col_4299: &Arr<f64>, a_4300: f64) {
        let mut m_4301: f64 = f64::NAN;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_7882: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7883: f64 = f64::NAN;
        a_2_7883 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_7882 = self.f_C_1(&col_4299);;
        m_4301 = m::min(rx_4297, ry_4298);
        x0_4304 = i64f(m::floor((((cx_4295 as f64) - rx_4297) - 1.0)));
        x1_4305 = i64f(m::ceil((((cx_4295 as f64) + rx_4297) + 1.0)));
        y0_4306 = i64f(m::floor((((cy_4296 as f64) - ry_4298) - 1.0)));
        y1_4307 = i64f(m::ceil((((cy_4296 as f64) + ry_4298) + 1.0)));
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - (cx_4295 as f64)) / rx_4297);
                v_4309 = ((((y_4303 as f64) + 0.5) - (cy_4296 as f64)) / ry_4298);
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * m_4301) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617_1(x_4302, y_4303, &col_2_7882, (if (d_4310 >= 1.0) { a_2_7883 } else { (d_4310 * a_2_7883) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_anon_902(&self, orb_6089: &Cell<f64>, nd_6077: &Cell<f64>, nF_6078: &Cell<f64>, pcy_6107: &Cell<f64>, pry_6109: &Cell<f64>, t_6069: &Cell<f64>, ice_6113: &Cell<f64>, L_6080: &JC<R<S12>>, S_6071: &JC<R<S8>>, dt_6070: &Cell<f64>, tip_6114: &Cell<[f64; 2]>, ug_6101: &Cell<f64>, wi_6090: &Cell<f64>, mu_6115: &Cell<f64>, TW3_6079: &Cell<[f64; 3]>, dx_6116: &Cell<f64>, dy_6117: &Cell<f64>, c_6067: &R<S9>) {
        let mut a_6266: f64 = f64::NAN;
        let mut q_6267: Arr<f64> = <Arr<f64>>::u();
        let mut x_6268: f64 = f64::NAN;
        let mut y_6269: i64 = 0;
        let mut i_6270: i64 = 0;
        let mut dc_6271: f64 = f64::NAN;
        let mut e_6272: R<S1> = <R<S1>>::u();
        let mut g9_6273: f64 = f64::NAN;
        let mut b9_6274: f64 = f64::NAN;
        let mut q_3_8732: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_8736: i64 = 0;
        a_6266 = (orb_6089.get() * m::max(nd_6077.get(), nF_6078.get()));;
        if (a_6266 > 0.02) {
            q_6267 = self.f_mix_615(&Arr::of(vec![255.0, 224.0, 128.0]), &Arr::of(vec![232.0, 240.0, 255.0]), nF_6078.get());;
            x_6268 = (74.0 + (4.0 * nF_6078.get()));;
            y_6269 = i64f(m::round((pcy_6107.get() - pry_6109.get())));;
            'l1: while ((y_6269 as f64) < ((pcy_6107.get() + pry_6109.get()) - 0.5)) {
                self.f_hl_619_4(((x_6268 - 2.0) + (i64f(m::round(m::sin(((t_6069.get() * 0.9) + ((y_6269 * 2) as f64))))) as f64)), y_6269, (5 - ((y_6269 % 2) * 2)), &q_6267, (a_6266 * (1.0 - (0.6 * ice_6113.get()))));
                y_6269 = y_6269 + 1;
            }
        }
        self.f_mark_896(20, 38.0, 54.0, f64::NAN, f64::NAN);
        if (L_6080.r().d[8].get() > 0.03) {
            (Arr::<[f64; 3]>::of(vec![[66.0, 51.8, 8.0], [84.0, 52.3, 6.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut q_6275: [f64; 3] = b0_;         self.f_ell_638_1(q_6275[0], q_6275[1], ((q_6275[2] + 1.0) * self.f_sm_891(L_6080.r().d[8].get())), (2.0 * self.f_sm_891(L_6080.r().d[8].get())), &Arr::of(vec![244.0, 252.0, 255.0]), f64::NAN);
        self.f_ell_638_1(q_6275[0], q_6275[1], ((q_6275[2] - 0.6) * self.f_sm_891(L_6080.r().d[8].get())), (1.1 * self.f_sm_891(L_6080.r().d[8].get())), &Arr::of(vec![124.0, 156.0, 184.0]), f64::NAN);
 });
        }
        if (L_6080.r().d[2].get() > 0.3) {
            S_6071.r().tk_.set({ let t0 = S_6071.r().tk_.get(); if t0.some() { t0 } else { Arr::<Arr<f64>>::of(vec![]) } });;
            i_6270 = 0;;
            'l2: while (i_6270 < S_6071.r().tk_.r().len()) {
                q_3_8732 = S_6071.r().tk_.r().get(i_6270);;
                self.f_rect_618_6(q_3_8732.get(0), q_3_8732.get(1), 2, 1, [168.0, 184.0, 228.0], (self.f_clamp_2_0((q_3_8732.get(2) / 6.0), 0, 1) * self.f_clamp_2_0(((L_6080.r().d[2].get() - 0.3) * 3.0), 0, 1)));
                {  let t1 = q_3_8732.get(2); let t2 = (t1 - (dt_6070.get() * 0.5)); q_3_8732.set(2, t2);  };
                i_6270 = i_6270 + 1;
            }
            { let t3 = S_6071.get(); let t4 = (S_6071.r().tk_.get()).filter(|b0_: Arr<f64>, b1_: i64| -> bool { let mut q_6276: Arr<f64> = b0_;         return (q_6276.get(2) > 0.0);
 }); t3.tk_.set(t4); };
        }
        self.f_mark_896(3, 46.0, 56.0, f64::NAN, f64::NAN);
        tip_6114.set(self.f_fern_900(86, 43, (-1.62), i64f(m::round((4.0 + (21.0 * ug_6101.get())))), ((5.4 * (1.0 - ug_6101.get())) + (0.35 * ug_6101.get())), &Arr::of(vec![47.0, 154.0, 88.0]), &Arr::of(vec![139.0, 220.0, 106.0]), (self.f_fsw_899(86.0, &wi_6090, &S_6071, &L_6080) * 1.25)));;
        mu_6115.set(self.f_clamp_2_0((TW3_6079.get()[2] + (0.22 * TW3_6079.get()[1])), 0, 1));; dc_6271 = self.f_clamp_2_0(((((1.0 - (L_6080.r().d[3].get() * 1.6)) - L_6080.r().d[4].get()) - L_6080.r().d[5].get()) - L_6080.r().d[10].get()), 0, 1);;
        { let t5 = S_6071.get(); let t6 = (if ((S_6071.r().dc_.get()).is_nan()) { dc_6271 } else { (S_6071.r().dc_.get() + self.f_clamp_2_1((dc_6271 - S_6071.r().dc_.get()), ((-dt_6070.get()) / 4.0), (dt_6070.get() / 6.0))) }); t5.dc_.set(t6); };
        (Arr::<[f64; 4]>::of(vec![[95.0, 40.0, 0.9, 10.0], [101.0, 37.0, 1.35, 11.0], [108.0, 36.0, 0.9, 9.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut m_6277: [f64; 4] = b0_;         self.f_cap_639(m_6277[0], m_6277[1], m_6277[0], ((m_6277[1] - m_6277[3]) + 1.0), 1.3, &Arr::of(vec![255.0, 244.0, 228.0]), f64::NAN);
        self.f_ell_638_1(m_6277[0], (m_6277[1] - m_6277[3]), (2.7 * m_6277[2]), (1.9 * m_6277[2]), &Arr::of(vec![244.0, 228.0, 240.0]), f64::NAN);
 });
        dx_6116.set((63.0 + m::min(11.0, (self.f_fsw_899(58.0, &wi_6090, &S_6071, &L_6080) * 8.0))));; dy_6117.set((30.0 + (m::max(0.0, (self.f_fsw_899(58.0, &wi_6090, &S_6071, &L_6080) - 0.8)) * 7.0)));;
        self.f_line_623(63.0, 43.0, (63.0 + (self.f_fsw_899(58.0, &wi_6090, &S_6071, &L_6080) * 3.0)), 37.0, &Arr::of(vec![88.0, 176.0, 96.0]), f64::NAN);
        self.f_line_623((63.0 + (self.f_fsw_899(58.0, &wi_6090, &S_6071, &L_6080) * 3.0)), 37.0, dx_6116.get(), dy_6117.get(), &Arr::of(vec![88.0, 176.0, 96.0]), f64::NAN);
        self.f_ell_638_1((dx_6116.get() + 0.5), (dy_6117.get() + 0.5), (1.4 + (1.9 * S_6071.r().dc_.get())), (2.0 + (1.3 * S_6071.r().dc_.get())), &self.f_mix_615(&Arr::of(vec![168.0, 208.0, 128.0]), &Arr::of(vec![255.0, 255.0, 255.0]), S_6071.r().dc_.get()), f64::NAN);
        if (S_6071.r().dc_.get() > 0.6) {
            self.f_px_617_0(dx_6116.get(), dy_6117.get(), [200.0, 184.0, 160.0], f64::NAN);
        }
        e_6272 = self.f_evOf_161(&c_6067, Sym(160));;
        if e_6272.clone().some() {
            g9_6273 = (self.f_sm_891(self.f_clamp_2_0((e_6272.p_.get() / 0.4), 0, 1)) * (1.0 - self.f_smooth01_150_2(e_6272.p_.get(), 0.88, 1)));; b9_6274 = (self.f_smooth01_150_1(e_6272.p_.get(), 0.35, 0.6) * (1.0 - self.f_smooth01_150_1(e_6272.p_.get(), 0.8, 0.95)));;
            self.f_cap_639(92.0, 41.0, 92.0, (41.0 - (12.0 * g9_6273)), 1.4, &Arr::of(vec![108.0, 196.0, 88.0]), f64::NAN);
            i_3_8736 = 0;;
            'l3: while (i_3_8736 < 5) {
                if (b9_6274 > 0.05) {
                    self.f_ell_638_1((92.0 + ((m::cos(((((i_3_8736 as f64) * 6.283185307179586) / 5.0) - 0.3)) * 2.6) * b9_6274)), (28.0 + ((m::sin(((((i_3_8736 as f64) * 6.283185307179586) / 5.0) - 0.3)) * 2.6) * b9_6274)), (1.9 * b9_6274), (1.9 * b9_6274), &Arr::of(vec![255.0, 138.0, 192.0]), f64::NAN);
                }
                i_3_8736 = i_3_8736 + 1;
            }
            if (b9_6274 > 0.2) {
                self.f_ell_638_3(92, 28, 1.4, 1.4, &Arr::of(vec![255.0, 224.0, 112.0]), f64::NAN);
            }
        }
        self.f_mark_896(4, 12.0, 46.0, 54.0, f64::NAN);
    }

    fn f_anon_906(&self, N_6118: &JC<R<S13>>, S_6071: &JC<R<S8>>, R_6119: &JC<R<S14>>, F_6120: &JC<R<S15>>, K_6121: &JC<R<S16>>, plan_6099: &JC<Arr<Sym>>, dt_6070: &Cell<f64>, fL_6105: &Cell<f64>, t_6069: &Cell<f64>) {
        let mut fp0_6278: Sym = Sym(0);
        let mut a_6279: Sym = Sym(0);
        let mut want_6280: i64 = 0;
        let mut boat_6281: f64 = f64::NAN;
        let mut nt_6282: f64 = f64::NAN;
        let mut q_6283: i64 = 0;
        N_6118.set(S_6071.r().sn9_.get());; R_6119.set(S_6071.r().to_.get());; F_6120.set(S_6071.r().fg_.get());; K_6121.set(S_6071.r().gk_.get());;
        if !N_6118.get().some() {
            N_6118.set({ let t0 = S_6071.get(); let t1 = R::new(S13 { x_: Cell::new(51.0), d_: Cell::new(1.0), tx_: Cell::new(56.0), r_: Cell::new(((if (plan_6099.r().get(0) == Sym(161)) { 1 } else { 0 }) as f64)), m_: Cell::new(0.0), w_: Cell::new(2.0), on_: Cell::new((plan_6099.r().get(0) == Sym(162))) }); t0.sn9_.set(t1.clone()); t1 });;
            R_6119.set({ let t2 = S_6071.get(); let t3 = R::new(S14 { x_: Cell::new({ let t4 = ({ let t5: f64 = 97.0; let t6: f64 = 106.0; let t7: f64 = 103.0; let t8: f64 = 77.0; let t9: f64 = 82.0; let t10: f64 = 80.0; let t11: f64 = 76.0; let t12: f64 = 80.0; R::new(S32 { d: [Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12)], x: Default::default() }) }).dg(plan_6099.r().get(1)); if tr(t4) { t4 } else { 78.0 } }), d_: Cell::new(((if ((plan_6099.r().get(1) == Sym(163)) || (plan_6099.r().get(1) == Sym(164))) { (-1) } else { (-1) }) as f64)), f_: Cell::new(-1.0), tk_: Cell::new(((if ((plan_6099.r().get(1) == Sym(163)) || (plan_6099.r().get(1) == Sym(164))) { 1 } else { 0 }) as f64)), m_: Cell::new(0.0), w_: Cell::new(2.0), tx_: Cell::new(80.0), sl_: Cell::new(-9.0), nib_: Cell::new(0.0), up_: Cell::new(f64::NAN), climb_: Cell::new(f64::NAN), s0_: Cell::new(f64::NAN), st_: Cell::new(f64::NAN), lk_: Cell::new(f64::NAN) }); t2.to_.set(t3.clone()); t3 });;
            fp0_6278 = ({ let t13: Sym = Sym(165); let t14: Sym = Sym(165); let t15: Sym = Sym(165); let t16: Sym = Sym(166); let t17: Sym = Sym(167); let t18: Sym = Sym(166); let t19: Sym = Sym(168); R::new(S33 { d: [Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19)], x: Default::default() }) }).dg(plan_6099.r().get(2));;
            F_6120.set({ let t20 = S_6071.get(); let t21 = R::new(S15 { at_: Cell::new(fp0_6278), to_: Cell::new(fp0_6278), j_: Cell::new(0.0), w_: Cell::new(2.5), d_: Cell::new(1.0), f_: Cell::new(1.0), ix_: Cell::new(((if (fp0_6278 == Sym(168)) { 104 } else { 90 }) as f64)), th_: Cell::new(0.0), n_: Cell::new(0.0), ey_: Cell::new(((if (fp0_6278 == Sym(168)) { 1 } else { 0 }) as f64)), jt_: Cell::new(f64::NAN) }); t20.fg_.set(t21.clone()); t21 });;
            K_6121.set({ let t22 = S_6071.get(); let t23 = R::new(S16 { x_: Cell::new((if (plan_6099.r().get(3) == Sym(169)) { 104.0 } else { (self.g_GEK_5996.dg(plan_6099.r().get(3)))[0] })), d_: Cell::new(-1.0), dn_: Cell::new(((if (plan_6099.r().get(3) == Sym(169)) { 1 } else { 0 }) as f64)), m_: Cell::new(0.0), w_: Cell::new(4.0), n_: Cell::new(0.0), st_: Cell::new(0.0) }); t22.gk_.set(t23.clone()); t23 });;
        }
        a_6279 = plan_6099.r().get(0);;
        want_6280 = (if (a_6279 == Sym(161)) { 1 } else { 0 });;
        { let t24 = N_6118.get(); let t25 = self.f_clamp_2_0((N_6118.r().r_.get() + (if (want_6280 != 0) { (dt_6070.get() / 1.5) } else { ((-dt_6070.get()) / 2.5) })), 0, 1); t24.r_.set(t25); };
        boat_6281 = S_6071.r().bo_.get();;
        { let t26 = S_6071.get(); let t27 = self.f_clamp_2_0((S_6071.r().bo_.get() + (if (((a_6279 == Sym(162)) && (fL_6105.get() > 0.45)) && (m::abs((N_6118.r().x_.get() - 51.0)) < 0.6)) { (dt_6070.get() / 4.0) } else { ((-dt_6070.get()) / 5.0) })), 0, 1); t26.bo_.set(t27); };
        { let t28 = S_6071.get(); let t29 = ((7.0 * self.f_sm_891(S_6071.r().bo_.get())) * (1.0 + (0.35 * m::sin((t_6069.get() * 0.4))))); t28.bx_.set(t29); };
        if ((S_6071.r().bo_.get() <= 0.0) && (N_6118.r().r_.get() < 0.05)) {
            nt_6282 = (if (a_6279 == Sym(170)) { N_6118.r().tx_.get() } else { ((if (a_6279 == Sym(171)) { 54 } else { 51 }) as f64) });;
            if (m::abs((nt_6282 - N_6118.r().x_.get())) > 0.4) {
                q_6283 = (if (nt_6282 > N_6118.r().x_.get()) { 1 } else { (-1) });;
                if ((N_6118.r().d_.get() * (q_6283 as f64)) < 1.0) {
                    { let t30 = N_6118.get(); let t31 = self.f_clamp_2_0((N_6118.r().d_.get() + (((q_6283 as f64) * dt_6070.get()) * 2.0)), (-1), 1); t30.d_.set(t31); };
                } else {
                    { let t32 = N_6118.get(); let t33 = t32.x_.get(); let t34 = (t33 + (((q_6283 as f64) * dt_6070.get()) * (if (a_6279 == Sym(170)) { 1.5 } else { 3.0 }))); t32.x_.set(t34);  };
                    { let t35 = N_6118.get(); let t36 = t35.m_.get(); let t37 = (t36 + (dt_6070.get() * 2.0)); t35.m_.set(t37);  };
                }
            } else {
                if (a_6279 == Sym(170)) {
                    { let t38 = N_6118.get(); let t39 = t38.w_.get(); let t40 = (t39 - dt_6070.get()); t38.w_.set(t40);  };
                    if (N_6118.r().w_.get() < 0.0) {
                        N_6118.r().w_.set(5.0);;
                        N_6118.r().tx_.set(((if (N_6118.r().tx_.get() > 52.0) { 48 } else { 55 }) as f64));;
                    }
                } else {
                    if (N_6118.r().d_.get() < 1.0) {
                        N_6118.r().d_.set(m::min(1.0, (N_6118.r().d_.get() + (dt_6070.get() * 2.0))));;
                    }
                }
            }
        }
    }

    fn f_anon_907(&self, cx9_6122: &Cell<f64>, t_6069: &Cell<f64>, plan_6099: &JC<Arr<Sym>>, R_6119: &JC<R<S14>>, dt_6070: &Cell<f64>, fL_6105: &Cell<f64>, S_6071: &JC<R<S8>>, L_6080: &JC<R<S12>>) {
        let mut lx9_6284: i64 = 0;
        let mut a_6285: Sym = Sym(0);
        let mut rv_6286: f64 = f64::NAN;
        let mut wt_6287: f64 = f64::NAN;
        let mut tuck_6288: bool = false;
        let mut face_6289: i64 = 0;
        let mut tkT_6290: f64 = f64::NAN;
        let mut q_6291: f64 = f64::NAN;
        let mut wt_2_8742: f64 = f64::NAN;
        lx9_6284 = 0;; cx9_6122.set((77.0 + (21.0 * m::sin((t_6069.get() * 0.17)))));;
        if (plan_6099.r().get(1) == Sym(172)) {
            lx9_6284 = (if (cx9_6122.get() > 77.0) { 80 } else { 91 });;
        }
        a_6285 = plan_6099.r().get(1);;
        rv_6286 = 5.5;; wt_6287 = f64::NAN;; tuck_6288 = ((a_6285 == Sym(163)) || (a_6285 == Sym(164)));; face_6289 = 0;;
        { let t0 = R_6119.get(); let t1 = t0.w_.get(); let t2 = (t1 - dt_6070.get()); t0.w_.set(t2);  };
        if ((R_6119.r().up_.get()).is_nan()) {
            R_6119.r().up_.set(((if (a_6285 == Sym(173)) { 1 } else { 0 }) as f64));;
        }
        if ((a_6285 != Sym(173)) && (R_6119.r().up_.get() > 0.0)) {
            R_6119.r().up_.set((if (fL_6105.get() < 0.35) { m::max(0.0, (R_6119.r().up_.get() - (dt_6070.get() / 1.6))) } else { R_6119.r().up_.get() }));;
            a_6285 = Sym(173);;
            if (R_6119.r().up_.get() > 0.0) {
                R_6119.r().climb_.set(1.0);;
            }
        } else {
            if (((a_6285 == Sym(173)) && (R_6119.r().up_.get() < 1.0)) && (m::abs((R_6119.r().x_.get() - 103.0)) < 1.0)) {
                R_6119.r().up_.set(m::min(1.0, (R_6119.r().up_.get() + (dt_6070.get() / 1.6))));;
                R_6119.r().climb_.set(1.0);;
            } else {
                R_6119.r().climb_.set(0.0);;
            }
        }
        if ((a_6285 == Sym(174)) || (a_6285 == Sym(175))) {
            if (((R_6119.r().x_.get() < 81.5) && (R_6119.r().tx_.get() == 80.0)) && (m::abs((R_6119.r().x_.get() - 80.0)) < 0.6)) {
                if (R_6119.r().w_.get() < (-3.5)) {
                    R_6119.r().tx_.set(91.0);;
                    R_6119.r().w_.set(0.0);;
                }
            } else {
                if ((R_6119.r().tx_.get() == 91.0) && (m::abs((R_6119.r().x_.get() - 91.0)) < 0.6)) {
                    if (R_6119.r().w_.get() < -2.0) {
                        R_6119.r().tx_.set(80.0);;
                        R_6119.r().w_.set(0.0);;
                    }
                } else {
                    R_6119.r().w_.set(0.0);;
                    if ((R_6119.r().tx_.get() != 80.0) && (R_6119.r().tx_.get() != 91.0)) {
                        R_6119.r().tx_.set(80.0);;
                    }
                }
            }
            wt_6287 = R_6119.r().tx_.get();;
            if (a_6285 == Sym(175)) {
                rv_6286 = 3.6;;
            }
        } else {
            if (a_6285 == Sym(172)) {
                wt_6287 = (lx9_6284 as f64);;
            } else {
                if (a_6285 == Sym(176)) {
                    wt_6287 = 78.0;;
                    face_6289 = (-1);;
                } else {
                    if (a_6285 == Sym(177)) {
                        wt_6287 = 79.0;;
                        face_6289 = (-1);;
                    } else {
                        if (a_6285 == Sym(178)) {
                            wt_6287 = 97.0;;
                            face_6289 = (-1);;
                            rv_6286 = 8.0;;
                        } else {
                            if (a_6285 == Sym(173)) {
                                wt_6287 = 103.0;;
                                face_6289 = (-1);;
                                rv_6286 = 9.0;;
                            } else {
                                if (a_6285 == Sym(179)) {
                                    wt_6287 = 107.0;;
                                    rv_6286 = 9.0;;
                                } else {
                                    if (a_6285 == Sym(163)) {
                                        wt_6287 = 80.0;;
                                        rv_6286 = 7.0;;
                                    } else {
                                        if (a_6285 == Sym(164)) {
                                            wt_6287 = 81.0;;
                                        } else {
                                            if (a_6285 == Sym(180)) {
                                                wt_2_8742 = (if (S_6071.r().lf_.r().m_.get() == 2.0) { (S_6071.r().lf_.r().x_.get() + ((if (S_6071.r().lf_.r().x_.get() > R_6119.r().x_.get()) { (-12) } else { 12 }) as f64)) } else { R_6119.r().x_.get() });;
                                                wt_6287 = self.f_clamp_2_0(wt_2_8742, 77, 89);;
                                                rv_6286 = 7.0;;
                                                if (S_6071.r().lf_.r().m_.get() == 2.0) {
                                                    face_6289 = (if (S_6071.r().lf_.r().x_.get() > R_6119.r().x_.get()) { 1 } else { (-1) });;
                                                }
                                            } else {
                                                if (a_6285 == Sym(181)) {
                                                    if (R_6119.r().sl_.get() > -5.0) {
                                                        { let t3 = R_6119.get(); let t4 = t3.sl_.get(); let t5 = (t4 + dt_6070.get()); t3.sl_.set(t5);  };
                                                        if (R_6119.r().sl_.get() < 1.3) {
                                                            { let t6 = R_6119.get(); let t7 = self.f_lerp_3_2(R_6119.r().s0_.get(), (R_6119.r().s0_.get() - 9.0), (1.0 - m::sq((1.0 - self.f_clamp_2_0((R_6119.r().sl_.get() / 1.3), 0, 1))))); t6.x_.set(t7); };
                                                            wt_6287 = R_6119.r().x_.get();;
                                                        } else {
                                                            if (R_6119.r().sl_.get() < 3.0) {
                                                                wt_6287 = R_6119.r().x_.get();;
                                                            } else {
                                                                R_6119.r().sl_.set(-9.0);;
                                                            }
                                                        }
                                                    } else {
                                                        if (R_6119.r().tx_.get() != 94.0) {
                                                            wt_6287 = 90.0;;
                                                            if (m::abs((R_6119.r().x_.get() - 90.0)) < 0.6) {
                                                                face_6289 = (-1);;
                                                                if ((R_6119.r().d_.get() < (-0.9)) && (L_6080.r().d[8].get() > 0.4)) {
                                                                    R_6119.r().sl_.set(0.0);;
                                                                    R_6119.r().s0_.set(R_6119.r().x_.get());;
                                                                    R_6119.r().tx_.set(94.0);;
                                                                }
                                                            }
                                                        } else {
                                                            wt_6287 = 94.0;;
                                                            if (m::abs((R_6119.r().x_.get() - 94.0)) < 0.6) {
                                                                R_6119.r().tx_.set(82.0);;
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
        if (a_6285 != Sym(181)) {
            R_6119.r().sl_.set(-9.0);;
        }
        R_6119.r().st_.set(0.0);;
        if tr(R_6119.r().climb_.get()) {
            { let t8 = R_6119.get(); let t9 = t8.m_.get(); let t10 = (t9 + (dt_6070.get() * 7.0)); t8.m_.set(t10);  };
        }
        tkT_6290 = ((if (tuck_6288 && (wt_6287.is_nan() || (m::abs((R_6119.r().x_.get() - wt_6287)) < 0.7))) { 1 } else { 0 }) as f64);;
        if ((((a_6285 == Sym(163)) && tr(tkT_6290)) && ((t_6069.get() % 9.0) > 6.8)) && ((t_6069.get() % 9.0) < 8.4)) {
            tkT_6290 = 0.45;;
        }
        { let t11 = R_6119.get(); let t12 = t11.tk_.get(); let t13 = (t12 + self.f_clamp_2_1((tkT_6290 - R_6119.r().tk_.get()), ((-dt_6070.get()) * 1.2), (dt_6070.get() * (if (a_6285 == Sym(163)) { 4.0 } else { 0.8 })))); t11.tk_.set(t13);  };
        if (((!wt_6287.is_nan() && !(R_6119.r().sl_.get() > -5.0)) && (R_6119.r().tk_.get() < 0.05)) || ((!wt_6287.is_nan() && (R_6119.r().x_.get() > 90.0)) && !(R_6119.r().sl_.get() > -5.0))) {
            q_6291 = (wt_6287 - R_6119.r().x_.get());;
            if (m::abs(q_6291) > 0.5) {
                face_6289 = (if (q_6291 > 0.0) { 1 } else { (-1) });;
                if ((R_6119.r().d_.get() * (face_6289 as f64)) > 0.95) {
                    { let t14 = R_6119.get(); let t15 = t14.x_.get(); let t16 = (t15 + self.f_clamp_2_1(q_6291, ((-rv_6286) * dt_6070.get()), (rv_6286 * dt_6070.get()))); t14.x_.set(t16);  };
                    { let t17 = R_6119.get(); let t18 = t17.m_.get(); let t19 = (t18 + (rv_6286 * dt_6070.get())); t17.m_.set(t19);  };
                    R_6119.r().st_.set(1.0);;
                }
            }
            if (face_6289 != 0) {
                { let t20 = R_6119.get(); let t21 = self.f_clamp_2_0((R_6119.r().d_.get() + (((face_6289 as f64) * dt_6070.get()) * 2.6)), (-1), 1); t20.d_.set(t21); };
            }
        }
        if (((tr(R_6119.r().st_.get()) && (L_6080.r().d[2].get() > 0.5)) && (R_6119.r().x_.get() < 92.0)) && ((i64f(m::floor((R_6119.r().m_.get() / 3.0))) as f64) != R_6119.r().lk_.get())) {
            R_6119.r().lk_.set((i64f(m::floor((R_6119.r().m_.get() / 3.0))) as f64));;
            S_6071.r().tk_.set({ let t22 = S_6071.r().tk_.get(); if t22.some() { t22 } else { Arr::<Arr<f64>>::of(vec![]) } });;
            let _ = S_6071.r().tk_.r().push(Arr::<f64>::of(vec![(R_6119.r().x_.get() - (R_6119.r().d_.get() * 7.0)), (53.0 + (R_6119.r().lk_.get() % 2.0)), 9.0]));
        }
        R_6119.r().nib_.set((if ((((a_6285 == Sym(176)) || ((a_6285 == Sym(174)) && (R_6119.r().tx_.get() == 80.0))) && !tr(R_6119.r().st_.get())) && (R_6119.r().d_.get() < (-0.9))) { m::max(0.0, m::sin((t_6069.get() * 2.2))) } else { 0.0 }));;
    }

    fn f_perch_908(&self, n_6292: Sym, leanC_6123: &Cell<f64>, tip_6114: &Cell<[f64; 2]>, fL_6105: &Cell<f64>, pcy_6107: &Cell<f64>, F_6120: &JC<R<S15>>, pdx_6124: f64, pdy_6125: f64) -> [f64; 2] {
        return (if (n_6292 == Sym(166)) { [(48.0 + leanC_6123.get()), 29.0] } else { (if (n_6292 == Sym(187)) { [98.0, 42.0] } else { (if (n_6292 == Sym(167)) { [(tip_6114.get()[0] + 1.0), (tip_6114.get()[1] + 6.0)] } else { (if (n_6292 == Sym(184)) { [(77.0 + (10.0 * fL_6105.get())), (pcy_6107.get() + 1.5)] } else { (if ((n_6292 == Sym(186)) || (n_6292 == Sym(168))) { [F_6120.r().ix_.get(), 52.0] } else { [pdx_6124, pdy_6125] }) }) }) }) });
    }

    fn f_jump_910(&self, n_6297: Sym, leanC_6123: &Cell<f64>, tip_6114: &Cell<[f64; 2]>, fL_6105: &Cell<f64>, pcy_6107: &Cell<f64>, F_6120: &JC<R<S15>>, pdx_6124: f64, pdy_6125: f64) {
        let mut q_6298: i64 = 0;
        let mut A_6299: [f64; 2] = <[f64; 2]>::u();
        let mut B_6300: [f64; 2] = <[f64; 2]>::u();
        A_6299 = self.f_perch_908(F_6120.r().at_.get(), &leanC_6123, &tip_6114, &fL_6105, &pcy_6107, &F_6120, pdx_6124, pdy_6125);
        B_6300 = self.f_perch_908(n_6297, &leanC_6123, &tip_6114, &fL_6105, &pcy_6107, &F_6120, pdx_6124, pdy_6125);
        q_6298 = (if (B_6300[0] > A_6299[0]) { 1 } else { (-1) });;
        F_6120.r().f_.set((q_6298 as f64));;
        if ((F_6120.r().d_.get() * (q_6298 as f64)) < 0.95) {
            return;
        }
        F_6120.r().to_.set(n_6297);;
        F_6120.r().j_.set(0.001);;
        F_6120.r().jt_.set((0.5 + (m::abs((B_6300[0] - A_6299[0])) / 90.0)));;
    }

    fn f_anon_909(&self, leanC_6123: &Cell<f64>, wi_6090: &Cell<f64>, S_6071: &JC<R<S8>>, plan_6099: &JC<Arr<Sym>>, F_6120: &JC<R<S15>>, dt_6070: &Cell<f64>, fL_6105: &Cell<f64>, pcy_6107: &Cell<f64>, t_6069: &Cell<f64>, tip_6114: &Cell<[f64; 2]>, pdx_6124: f64, pdy_6125: f64) {
        let mut a_6293: Sym = Sym(0);
        let mut ft_6294: Sym = Sym(0);
        let mut i_6295: i64 = 0;
        let mut inn_6296: bool = false;
        leanC_6123.set((self.f_smooth01_150_2(wi_6090.get(), 0.35, 1) * (3.5 + (1.8 * m::sin((S_6071.r().g_.get() * 1.1))))));;
        a_6293 = plan_6099.r().get(2);;
        ft_6294 = (if (a_6293 == Sym(182)) { (Arr::<Sym>::of(vec![Sym(165), Sym(166)])).getf((F_6120.r().n_.get() % 2.0)) } else { (if (a_6293 == Sym(183)) { (Arr::<Sym>::of(vec![Sym(166), Sym(184), Sym(165)])).getf((F_6120.r().n_.get() % 3.0)) } else { (if (a_6293 == Sym(185)) { Sym(165) } else { a_6293 }) }) });;
        { let t0 = F_6120.get(); let t1 = t0.w_.get(); let t2 = (t1 - dt_6070.get()); t0.w_.set(t2);  };
        if (F_6120.r().j_.get() > 0.0) {
            { let t3 = F_6120.get(); let t4 = t3.j_.get(); let t5 = (t4 + (dt_6070.get() / F_6120.r().jt_.get())); t3.j_.set(t5);  };
            if (F_6120.r().j_.get() >= 1.0) {
                F_6120.r().j_.set(0.0);;
                F_6120.r().at_.set(F_6120.r().to_.get());;
                F_6120.r().w_.set(0.9);;
                if ((F_6120.r().at_.get() == ft_6294) && ((a_6293 == Sym(182)) || (a_6293 == Sym(183)))) {
                    F_6120.r().w_.set((if (a_6293 == Sym(183)) { 2.4 } else { 3.4 }));;
                    { let t6 = F_6120.get(); let t7 = t6.n_.get(); let n_ = t7 + 1.0; t6.n_.set(n_);  };
                }
                if (F_6120.r().at_.get() == Sym(184)) {
                    i_6295 = 0;;
                    'l1: while (i_6295 < 8) {
                        let _ = (S_6071.r().sp_.get()).push(Arr::<f64>::of(vec![(77.0 + (10.0 * fL_6105.get())), pcy_6107.get(), ((self.f_hsh_622_0(((i_6295 as f64) + t_6069.get())) - 0.5) * 22.0), (-16.0 - (12.0 * self.f_hsh_622_0((((i_6295 * 3) as f64) + t_6069.get())))), 0.0]));
                        i_6295 = i_6295 + 1;
                    }
                }
            }
        } else {
            if ((F_6120.r().at_.get() == Sym(168)) || (F_6120.r().at_.get() == Sym(186))) {
                inn_6296 = (a_6293 == Sym(168));;
                if inn_6296 {
                    F_6120.r().ix_.set(m::min(104.0, (F_6120.r().ix_.get() + (dt_6070.get() * 9.0))));;
                    F_6120.r().f_.set(1.0);;
                    if (F_6120.r().ix_.get() >= 104.0) {
                        F_6120.r().at_.set(Sym(168));;
                    }
                } else {
                    if (F_6120.r().ey_.get() <= 0.0) {
                        F_6120.r().ix_.set(m::max(90.0, (F_6120.r().ix_.get() - (dt_6070.get() * 9.0))));;
                    }
                    if (F_6120.r().ix_.get() <= 90.0) {
                        F_6120.r().f_.set(-1.0);;
                        if ((F_6120.r().d_.get() < (-0.9)) && (F_6120.r().w_.get() < 0.0)) {
                            self.f_jump_910(Sym(165), &leanC_6123, &tip_6114, &fL_6105, &pcy_6107, &F_6120, pdx_6124, pdy_6125);
                        }
                    }
                }
            } else {
                if (ft_6294 != F_6120.r().at_.get()) {
                    if ((F_6120.r().w_.get() < 0.0) && (m::abs(F_6120.r().d_.get()) > 0.95)) {
                        self.f_jump_910((if (F_6120.r().at_.get() == Sym(165)) { (if (ft_6294 == Sym(168)) { Sym(186) } else { ft_6294 }) } else { Sym(165) }), &leanC_6123, &tip_6114, &fL_6105, &pcy_6107, &F_6120, pdx_6124, pdy_6125);
                    }
                } else {
                    if (((a_6293 == Sym(182)) || (a_6293 == Sym(183))) && (F_6120.r().w_.get() < 0.0)) {
                        { let t8 = F_6120.get(); let t9 = t8.n_.get(); let n_ = t9 + 1.0; t8.n_.set(n_);  };
                    }
                }
            }
        }
    }

    fn f_anon_911(&self, F_6120: &JC<R<S15>>, dt_6070: &Cell<f64>, plan_6099: &JC<Arr<Sym>>, now_6072: &Cell<i64>, t_6069: &Cell<f64>, K_6121: &JC<R<S16>>, R_6119: &JC<R<S14>>, S_6071: &JC<R<S8>>) {
        let mut sing_6301: f64 = f64::NAN;
        let mut a_6302: Sym = Sym(0);
        let mut gw_6303: [f64; 2] = <[f64; 2]>::u();
        let mut gx_6304: f64 = f64::NAN;
        let mut gd_6305: f64 = f64::NAN;
        let mut q_6306: i64 = 0;
        if tr(F_6120.r().f_.get()) {
            { let t0 = F_6120.get(); let t1 = self.f_clamp_2_0((F_6120.r().d_.get() + ((F_6120.r().f_.get() * dt_6070.get()) * 5.0)), (-1), 1); t0.d_.set(t1); };
        }
        { let t2 = F_6120.get(); let t3 = self.f_clamp_2_0((F_6120.r().ey_.get() + (if (((F_6120.r().at_.get() == Sym(168)) && (plan_6099.r().get(2) == Sym(168))) && (F_6120.r().ix_.get() >= 104.0)) { (dt_6070.get() / 0.5) } else { ((-dt_6070.get()) / 0.4) })), 0, 1); t2.ey_.set(t3); };
        sing_6301 = (if ((((plan_6099.r().get(2) == Sym(185)) && (F_6120.r().at_.get() == Sym(165))) && (F_6120.r().j_.get() == 0.0)) && !((now_6072.get() == 1) && (m::sin((t_6069.get() * 0.17)) < (-0.2)))) { (self.f_clamp_2_0(((m::sin((t_6069.get() * 1.9)) * 1.4) + 0.2), 0, 1) * self.f_smooth01_150_1(m::sin(((t_6069.get() * 0.45) + 1.0)), (-0.5), (-0.1))) } else { 0.0 });;
        { let t4 = F_6120.get(); let t5 = t4.th_.get(); let t6 = (t5 + ((sing_6301 - F_6120.r().th_.get()) * m::min(1.0, (dt_6070.get() * 7.0)))); t4.th_.set(t6);  };
        a_6302 = plan_6099.r().get(3);;
        K_6121.r().st_.set(0.0);;
        if ((a_6302 == Sym(169)) || (R_6119.r().up_.get() > 0.0)) {
            K_6121.r().dn_.set(m::min(1.0, (K_6121.r().dn_.get() + (dt_6070.get() / 1.1))));;
            if (K_6121.r().dn_.get() < 1.0) {
                { let t7 = K_6121.get(); let t8 = t7.m_.get(); let t9 = (t8 + (dt_6070.get() * 9.0)); t7.m_.set(t9);  };
            }
        } else {
            if (K_6121.r().dn_.get() > 0.0) {
                if (S_6071.r().ch_.get() > 1.5) {
                    K_6121.r().dn_.set(m::max(0.0, (K_6121.r().dn_.get() - (dt_6070.get() / 1.6))));;
                    { let t10 = K_6121.get(); let t11 = t10.m_.get(); let t12 = (t11 + (dt_6070.get() * 7.0)); t10.m_.set(t12);  };
                }
            } else {
                gw_6303 = { let t13 = self.g_GEK_5996.dg(a_6302); if t13.some() { t13 } else { self.g_GEK_5996.d[1].get() } };; gx_6304 = vgf(&gw_6303, (K_6121.r().n_.get() % 2.0));; gd_6305 = (gx_6304 - K_6121.r().x_.get());;
                { let t14 = K_6121.get(); let t15 = t14.w_.get(); let t16 = (t15 - dt_6070.get()); t14.w_.set(t16);  };
                if (m::abs(gd_6305) > 0.4) {
                    q_6306 = (if (gd_6305 > 0.0) { 1 } else { (-1) });;
                    if ((K_6121.r().d_.get() * (q_6306 as f64)) < 0.95) {
                        { let t17 = K_6121.get(); let t18 = self.f_clamp_2_0((K_6121.r().d_.get() + (((q_6306 as f64) * dt_6070.get()) * 3.0)), (-1), 1); t17.d_.set(t18); };
                    } else {
                        { let t19 = K_6121.get(); let t20 = t19.x_.get(); let t21 = (t20 + (((q_6306 as f64) * dt_6070.get()) * 5.0)); t19.x_.set(t21);  };
                        { let t22 = K_6121.get(); let t23 = t22.m_.get(); let t24 = (t23 + (dt_6070.get() * 5.0)); t22.m_.set(t24);  };
                        K_6121.r().st_.set(1.0);;
                    }
                } else {
                    if (K_6121.r().w_.get() < 0.0) {
                        K_6121.r().w_.set(6.0);;
                        { let t25 = K_6121.get(); let t26 = t25.n_.get(); let n_ = t26 + 1.0; t25.n_.set(n_);  };
                    } else {
                        if (same(gw_6303[0], gw_6303[1]) && (K_6121.r().d_.get() > -1.0)) {
                            K_6121.r().d_.set(m::max(-1.0, (K_6121.r().d_.get() - (dt_6070.get() * 3.0))));;
                        }
                    }
                }
            }
        }
    }

    fn f_ell_638_4(&self, cx_4295: f64, cy_4296: f64, rx_4297: i64, ry_4298: f64, col_4299: &Arr<f64>, a_4300: f64) {
        let mut m_4301: f64 = f64::NAN;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_7882: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7883: f64 = f64::NAN;
        a_2_7883 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_7882 = self.f_C_1(&col_4299);;
        m_4301 = m::min((rx_4297 as f64), ry_4298);
        x0_4304 = i64f(m::floor(((cx_4295 - (rx_4297 as f64)) - 1.0)));
        x1_4305 = i64f(m::ceil(((cx_4295 + (rx_4297 as f64)) + 1.0)));
        y0_4306 = i64f(m::floor(((cy_4296 - ry_4298) - 1.0)));
        y1_4307 = i64f(m::ceil(((cy_4296 + ry_4298) + 1.0)));
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - cx_4295) / (rx_4297 as f64));
                v_4309 = ((((y_4303 as f64) + 0.5) - cy_4296) / ry_4298);
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * m_4301) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617_1(x_4302, y_4303, &col_2_7882, (if (d_4310 >= 1.0) { a_2_7883 } else { (d_4310 * a_2_7883) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_rect_618_7(&self, x_4165: f64, y_4166: f64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_7854 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_7855 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_5(&self, x_4172: f64, y_4173: f64, w_4174: i64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_7(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_span_616_3(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: [f64; 3], a_4155: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_4151 = x0_4151;
        let mut x1_4152 = x1_4152;
        let mut i_4156: f64 = f64::NAN;
        let mut e_4157: f64 = f64::NAN;
        let mut r_4158: f64 = f64::NAN;
        let mut g_4159: f64 = f64::NAN;
        let mut b_4160: f64 = f64::NAN;
        if (((y_4153 as f64) < self.g_clip_6.y0_.get()) || ((y_4153 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        if (x0_4151 < self.g_clip_6.x0_.get()) {
            x0_4151 = self.g_clip_6.x0_.get();;
        }
        if (x1_4152 > self.g_clip_6.x1_.get()) {
            x1_4152 = self.g_clip_6.x1_.get();;
        }
        i_4156 = ((((y_4153 * 128) as f64) + x0_4151) * 3.0);
        e_4157 = ((((y_4153 * 128) as f64) + x1_4152) * 3.0);
        r_4158 = c_4154[0];
        g_4159 = c_4154[1];
        b_4160 = c_4154[2];
        if (a_4155 >= 1) {
            'l1: while (i_4156 < e_4157) {
                l_g_fb_5.setf(i_4156, r_4158);;
                l_g_fb_5.setf((i_4156 + 1.0), g_4159);;
                l_g_fb_5.setf((i_4156 + 2.0), b_4160);;
                i_4156 = (i_4156 + 3.0);;
            }
        } else {
            'l2: while (i_4156 < e_4157) {
                l_g_fb_5.setf(i_4156, (((l_g_fb_5.getif(i_4156) as f64) + ((r_4158 - (l_g_fb_5.getif(i_4156) as f64)) * (a_4155 as f64))) + 0.5));;
                l_g_fb_5.setf((i_4156 + 1.0), (((l_g_fb_5.getif((i_4156 + 1.0)) as f64) + ((g_4159 - (l_g_fb_5.getif((i_4156 + 1.0)) as f64)) * (a_4155 as f64))) + 0.5));;
                l_g_fb_5.setf((i_4156 + 2.0), (((l_g_fb_5.getif((i_4156 + 2.0)) as f64) + ((b_4160 - (l_g_fb_5.getif((i_4156 + 2.0)) as f64)) * (a_4155 as f64))) + 0.5));;
                i_4156 = (i_4156 + 3.0);;
            }
        }
    }

    fn f_sp2_881_0(&self, rows_6020: &Arr<Sym>, pal_6021: &R<S35>, x_6022: f64, y_6023: f64, d_6024: f64) {
        let mut h_6025: i64 = 0;
        let mut w_6026: i64 = 0;
        let mut n_6027: i64 = 0;
        let mut i_6028: i64 = 0;
        let mut j_6029: i64 = 0;
        let mut q_6030: i64 = 0;
        let mut x_2_8635: i64 = 0;
        let mut y_2_8636: i64 = 0;
        let mut q_2_8638: [f64; 3] = <[f64; 3]>::u();
        h_6025 = rows_6020.len();
        w_6026 = self.st.len(rows_6020.get(0));
        n_6027 = 3.max(i64f(m::round(((w_6026 as f64) * m::abs(d_6024)))));
        x_2_8635 = i64f(m::round((x_6022 - ((n_6027 as f64) / 2.0))));;
        y_2_8636 = (i64f(m::round(y_6023)) - h_6025);;
        j_6029 = 0;;
        'l1: while (j_6029 < h_6025) {
            i_6028 = 0;;
            'l2: while (i_6028 < n_6027) {
                q_6030 = (w_6026 - 1).min(i64f(m::floor(((((i_6028 as f64) + 0.5) / (n_6027 as f64)) * (w_6026 as f64)))));;
                q_2_8638 = pal_6021.dg(self.st.char_at(rows_6020.get(j_6029), ((if (d_6024 < 0.0) { ((w_6026 - 1) - q_6030) } else { q_6030 }) as f64)));;
                if q_2_8638.some() {
                    self.f_span_616_3(((x_2_8635 + i_6028) as f64), (((x_2_8635 + i_6028) + 1) as f64), (y_2_8636 + j_6029), q_2_8638, 1);
                }
                i_6028 = i_6028 + 1;
            }
            j_6029 = j_6029 + 1;
        }
    }

    fn f_frog_915(&self, leanC_6123: &Cell<f64>, tip_6114: &Cell<[f64; 2]>, fL_6105: &Cell<f64>, pcy_6107: &Cell<f64>, F_6120: &JC<R<S15>>, pdx_6124: f64, pdy_6125: f64, t_6069: &Cell<f64>) {
        let mut q_6326: f64 = f64::NAN;
        let mut i_6327: i64 = 0;
        let mut A_6328: [f64; 2] = <[f64; 2]>::u();
        let mut d_6329: f64 = f64::NAN;
        let mut x_6330: f64 = f64::NAN;
        let mut y_6331: f64 = f64::NAN;
        let mut B_6332: [f64; 2] = <[f64; 2]>::u();
        let mut u_6333: f64 = f64::NAN;
        let mut hh_6334: f64 = f64::NAN;
        let mut x_2_8754: f64 = f64::NAN;
        let mut y_2_8755: f64 = f64::NAN;
        A_6328 = self.f_perch_908(F_6120.r().at_.get(), &leanC_6123, &tip_6114, &fL_6105, &pcy_6107, &F_6120, pdx_6124, pdy_6125);
        d_6329 = F_6120.r().d_.get();
        x_6330 = A_6328[0];
        y_6331 = A_6328[1];
        if (m::abs(d_6329) < 0.5) {
            d_6329 = (if (d_6329 < 0.0) { (-0.5) } else { 0.5 });;
        }
        if (F_6120.r().j_.get() > 0.0) {
            B_6332 = self.f_perch_908(F_6120.r().to_.get(), &leanC_6123, &tip_6114, &fL_6105, &pcy_6107, &F_6120, pdx_6124, pdy_6125);
            u_6333 = F_6120.r().j_.get();
            hh_6334 = (7.0 + (m::max(0.0, (A_6328[1] - B_6332[1])) * 0.25));
            x_2_8754 = self.f_lerp_3_2(A_6328[0], B_6332[0], u_6333);;
            y_2_8755 = (self.f_lerp_3_2(A_6328[1], B_6332[1], u_6333) - (((hh_6334 * 4.0) * u_6333) * (1.0 - u_6333)));;
            if ((u_6333 < 0.12) || ((u_6333 > 0.93) && (F_6120.r().to_.get() != Sym(184)))) {
                self.f_sp2_881_0(&self.g_FSIT_5985, &self.g_PF_5992, x_2_8754, y_2_8755, d_6329);
            } else {
                self.f_sp2_881_0(&self.g_FFLY_5986, &self.g_PF_5992, x_2_8754, y_2_8755, d_6329);
            }
            return;
        }
        if (F_6120.r().at_.get() == Sym(184)) {
            self.f_sp2_881_0(&self.g_FSIT_5985.slice(0.0, 5.0), &self.g_PF_5992, x_6330, y_6331, d_6329);
            q_6326 = ((t_6069.get() * 0.9) % 1.0);;
            i_6327 = 0;;
            'l1: while (i_6327 < 14) {
                self.f_px_617_0((x_6330 + (m::cos((((i_6327 as f64) * 6.283185307179586) / 14.0)) * (5.0 + (6.0 * q_6326)))), (y_6331 + (m::sin((((i_6327 as f64) * 6.283185307179586) / 14.0)) * (1.0 + (1.6 * q_6326)))), [240.0, 252.0, 255.0], (1.0 - q_6326));
                i_6327 = i_6327 + 1;
            }
            return;
        }
        if (F_6120.r().th_.get() > 0.05) {
            self.f_ell_638_1((x_6330 + (4.5 * d_6329)), (y_6331 - 3.2), (1.2 + (2.6 * F_6120.r().th_.get())), (1.0 + (2.2 * F_6120.r().th_.get())), &Arr::of(vec![255.0, 240.0, 160.0]), f64::NAN);
        }
        self.f_sp2_881_0(&self.g_FSIT_5985, &self.g_PF_5992, x_6330, y_6331, d_6329);
        if (F_6120.r().th_.get() > 0.05) {
            self.f_ell_638_1((x_6330 + (5.0 * d_6329)), (y_6331 - 2.8), (1.0 + (2.4 * F_6120.r().th_.get())), (0.8 + (2.0 * F_6120.r().th_.get())), &Arr::of(vec![255.0, 244.0, 168.0]), f64::NAN);
        }
    }

    fn f_ell_638_5(&self, cx_4295: i64, cy_4296: f64, rx_4297: i64, ry_4298: i64, col_4299: &Arr<f64>, a_4300: f64) {
        let mut m_4301: i64 = 0;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_7882: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7883: f64 = f64::NAN;
        a_2_7883 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_7882 = self.f_C_1(&col_4299);;
        m_4301 = rx_4297.min(ry_4298);
        x0_4304 = ((cx_4295 - rx_4297) - 1);
        x1_4305 = ((cx_4295 + rx_4297) + 1);
        y0_4306 = i64f(m::floor(((cy_4296 - (ry_4298 as f64)) - 1.0)));
        y1_4307 = i64f(m::ceil(((cy_4296 + (ry_4298 as f64)) + 1.0)));
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - (cx_4295 as f64)) / (rx_4297 as f64));
                v_4309 = ((((y_4303 as f64) + 0.5) - cy_4296) / (ry_4298 as f64));
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * (m_4301 as f64)) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617_1(x_4302, y_4303, &col_2_7882, (if (d_4310 >= 1.0) { a_2_7883 } else { (d_4310 * a_2_7883) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_leafFront_940(&self, S_6071: &JC<R<S8>>, t_6069: &Cell<f64>) {
        if (tr(S_6071.r().lf_.r().m_.get()) && !S_6071.r().lf_.r().bk_.get()) {
            self.f_leafDraw_939(&S_6071, &t_6069);
        }
    }

    fn f_box_628_0(&self, x_4221: i64, y_4222: i64, w_4223: f64, h_4224: i64) -> [f64; 4] {
        let mut o_4225: [f64; 4] = <[f64; 4]>::u();
        o_4225 = [self.g_clip_6.x0_.get(), self.g_clip_6.y0_.get(), self.g_clip_6.x1_.get(), self.g_clip_6.y1_.get()];
        self.g_clip_6.x0_.set(m::max(o_4225[0], (x_4221 as f64)));;
        self.g_clip_6.y0_.set(m::max(o_4225[1], (y_4222 as f64)));;
        self.g_clip_6.x1_.set(m::min(o_4225[2], ((x_4221 as f64) + w_4223)));;
        self.g_clip_6.y1_.set(m::min(o_4225[3], ((y_4222 + h_4224) as f64)));;
        return o_4225;
    }

    fn f_rect_618_8(&self, x_4165: f64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: [f64; 3], a_4170: f64) {
        let mut c_4169 = c_4169;
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_7854 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_7855 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_6(&self, x_4172: f64, y_4173: i64, w_4174: i64, c_4175: [f64; 3], a_4176: f64) {
        self.f_rect_618_8(x_4172, y_4173, w_4174, 1, c_4175, a_4176);
    }

    fn f_sp2_881_1(&self, rows_6020: &Arr<Sym>, pal_6021: &R<S36>, x_6022: i64, y_6023: i64, d_6024: f64) {
        let mut h_6025: i64 = 0;
        let mut w_6026: i64 = 0;
        let mut n_6027: i64 = 0;
        let mut i_6028: i64 = 0;
        let mut j_6029: i64 = 0;
        let mut q_6030: i64 = 0;
        let mut x_2_8635: i64 = 0;
        let mut y_2_8636: i64 = 0;
        let mut q_2_8638: [f64; 3] = <[f64; 3]>::u();
        h_6025 = rows_6020.len();
        w_6026 = self.st.len(rows_6020.get(0));
        n_6027 = 3.max(i64f(m::round(((w_6026 as f64) * m::abs(d_6024)))));
        x_2_8635 = i64f(m::round(((x_6022 as f64) - ((n_6027 as f64) / 2.0))));;
        y_2_8636 = (y_6023 - h_6025);;
        j_6029 = 0;;
        'l1: while (j_6029 < h_6025) {
            i_6028 = 0;;
            'l2: while (i_6028 < n_6027) {
                q_6030 = (w_6026 - 1).min(i64f(m::floor(((((i_6028 as f64) + 0.5) / (n_6027 as f64)) * (w_6026 as f64)))));;
                q_2_8638 = pal_6021.dg(self.st.char_at(rows_6020.get(j_6029), ((if (d_6024 < 0.0) { ((w_6026 - 1) - q_6030) } else { q_6030 }) as f64)));;
                if q_2_8638.some() {
                    self.f_span_616_3(((x_2_8635 + i_6028) as f64), (((x_2_8635 + i_6028) + 1) as f64), (y_2_8636 + j_6029), q_2_8638, 1);
                }
                i_6028 = i_6028 + 1;
            }
            j_6029 = j_6029 + 1;
        }
    }

    fn f_unbox_629(&self, o_4226: [f64; 4]) {
        self.g_clip_6.x0_.set(o_4226[0]);;
        self.g_clip_6.y0_.set(o_4226[1]);;
        self.g_clip_6.x1_.set(o_4226[2]);;
        self.g_clip_6.y1_.set(o_4226[3]);;
    }

    fn f_gecko_916(&self, K_6121: &JC<R<S16>>, L_6080: &JC<R<S12>>, t_6069: &Cell<f64>) {
        let mut y_6335: i64 = 0;
        let mut x_6336: i64 = 0;
        let mut d_6337: f64 = f64::NAN;
        let mut sg_6338: i64 = 0;
        let mut mv_6339: f64 = f64::NAN;
        let mut f_6340: i64 = 0;
        let mut o_6341: [f64; 4] = <[f64; 4]>::u();
        if (K_6121.r().dn_.get() >= 1.0) {
            return;
        }
        y_6335 = ((42 - i64f(m::round((5.0 * L_6080.r().d[2].get())))) + i64f(m::round((11.0 * self.f_sm_891(K_6121.r().dn_.get())))));
        x_6336 = i64f(m::round(K_6121.r().x_.get()));
        d_6337 = (if (m::abs(K_6121.r().d_.get()) < 0.5) { (if (K_6121.r().d_.get() < 0.0) { (-0.5) } else { 0.5 }) } else { K_6121.r().d_.get() });
        sg_6338 = (if (d_6337 < 0.0) { (-1) } else { 1 });
        mv_6339 = { let t0 = K_6121.r().st_.get(); if tr(t0) { t0 } else { ((K_6121.r().dn_.get() > 0.0) as i64 as f64) } };
        f_6340 = (i64f(m::floor((K_6121.r().m_.get() / 1.5))) % 4);
        o_6341 = self.f_box_628_0(0, 0, 128.0, (43 - i64f(m::round((4.0 * L_6080.r().d[2].get())))));
        (Arr::<[f64; 2]>::of(vec![[-2.0, 0.0], [6.0, 2.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut l_6342: [f64; 2] = b0_;         let mut u_6343: f64 = f64::NAN;
        let mut lx_6344: i64 = 0;
        u_6343 = (if tr(mv_6339) { vgf(&([0.0, 1.0, 0.0, -1.0]), (((f_6340 as f64) + l_6342[1]) % 4.0)) } else { 0.0 });
        lx_6344 = (x_6336 + i64f(m::round((l_6342[0] * d_6337))));
        self.f_rect_618_8(((((lx_6344 - (3 * sg_6338)) as f64) - (u_6343 * (sg_6338 as f64))) - 1.0), (y_6335 - 4), 2, 3, [52.0, 120.0, 184.0], f64::NAN);
        self.f_hl_619_6(((((lx_6344 - (3 * sg_6338)) as f64) - (u_6343 * (sg_6338 as f64))) - ((if (sg_6338 > 0) { 1 } else { 2 }) as f64)), (y_6335 - 1), 3, [52.0, 120.0, 184.0], f64::NAN);
        self.f_rect_618_8((((lx_6344 as f64) + (u_6343 * (sg_6338 as f64))) - 1.0), (y_6335 - 4), 3, 3, self.g_PG9_5993.d[0].get(), f64::NAN);
        self.f_hl_619_6((((lx_6344 as f64) + (u_6343 * (sg_6338 as f64))) - ((if (sg_6338 > 0) { 1 } else { 2 }) as f64)), (y_6335 - 1), 4, self.g_PG9_5993.d[0].get(), f64::NAN);
 });
        self.f_sp2_881_1(&self.g_GKO_5997, &self.g_PG9_5993, x_6336, (y_6335 - 2), d_6337);
        if ((t_6069.get() % 5.3) < 0.18) {
            self.f_rect_618_4((x_6336 + (if (sg_6338 > 0) { 6 } else { (-8) })), (y_6335 - 8), 2, 2, self.g_PG9_5993.d[0].get(), f64::NAN);
        }
        self.f_unbox_629(o_6341);
    }

    fn f_sp2_881_2(&self, rows_6020: &Arr<Sym>, pal_6021: &R<S37>, x_6022: i64, y_6023: i64, d_6024: f64) {
        let mut h_6025: i64 = 0;
        let mut w_6026: i64 = 0;
        let mut n_6027: i64 = 0;
        let mut i_6028: i64 = 0;
        let mut j_6029: i64 = 0;
        let mut q_6030: i64 = 0;
        let mut x_2_8635: i64 = 0;
        let mut y_2_8636: i64 = 0;
        let mut q_2_8638: [f64; 3] = <[f64; 3]>::u();
        h_6025 = rows_6020.len();
        w_6026 = self.st.len(rows_6020.get(0));
        n_6027 = 3.max(i64f(m::round(((w_6026 as f64) * m::abs(d_6024)))));
        x_2_8635 = i64f(m::round(((x_6022 as f64) - ((n_6027 as f64) / 2.0))));;
        y_2_8636 = (y_6023 - h_6025);;
        j_6029 = 0;;
        'l1: while (j_6029 < h_6025) {
            i_6028 = 0;;
            'l2: while (i_6028 < n_6027) {
                q_6030 = (w_6026 - 1).min(i64f(m::floor(((((i_6028 as f64) + 0.5) / (n_6027 as f64)) * (w_6026 as f64)))));;
                q_2_8638 = pal_6021.dg(self.st.char_at(rows_6020.get(j_6029), ((if (d_6024 < 0.0) { ((w_6026 - 1) - q_6030) } else { q_6030 }) as f64)));;
                if q_2_8638.some() {
                    self.f_span_616_3(((x_2_8635 + i_6028) as f64), (((x_2_8635 + i_6028) + 1) as f64), (y_2_8636 + j_6029), q_2_8638, 1);
                }
                i_6028 = i_6028 + 1;
            }
            j_6029 = j_6029 + 1;
        }
    }

    fn f_tort_913(&self, R_6119: &JC<R<S14>>, plan_6099: &JC<Arr<Sym>>, L_6080: &JC<R<S12>>, wh_6104: &JC<Arr<f64>>) {
        let mut tk_6311: f64 = f64::NAN;
        let mut y_6312: i64 = 0;
        let mut d_6313: f64 = f64::NAN;
        let mut x_6314: i64 = 0;
        let mut dn_6315: i64 = 0;
        let mut f_6316: i64 = 0;
        let mut sg_6317: i64 = 0;
        let mut ad_6318: f64 = f64::NAN;
        let mut hx_6319: i64 = 0;
        let mut hy_6320: i64 = 0;
        let mut sw_6321: i64 = 0;
        tk_6311 = R_6119.r().tk_.get();
        y_6312 = ((54 - i64f(m::round((13.0 * R_6119.r().up_.get())))) + (if ((R_6119.r().sl_.get() > 0.0) && (R_6119.r().sl_.get() < 2.4)) { 1 } else { 0 }));
        d_6313 = R_6119.r().d_.get();
        x_6314 = i64f(m::round(R_6119.r().x_.get()));
        dn_6315 = i64f(m::round(((2.0 * tk_6311) + ((if ((R_6119.r().sl_.get() > 0.0) && (R_6119.r().sl_.get() < 2.4)) { 1 } else { 0 }) as f64))));
        f_6316 = (i64f(m::floor((R_6119.r().m_.get() / 1.6))) % 4);
        sg_6317 = (if (d_6313 < 0.0) { (-1) } else { 1 });
        ad_6318 = m::max(0.4, m::abs(d_6313));
        if (tk_6311 < 0.95) {
            hx_6319 = (x_6314 + (sg_6317 * i64f(m::round(((11.5 - (6.0 * tk_6311)) * ad_6318)))));
            hy_6320 = (((y_6312 - 3) + i64f(m::round((2.2 * R_6119.r().nib_.get())))) - (if ((plan_6099.r().get(1) == Sym(177)) || (plan_6099.r().get(1) == Sym(178))) { 1 } else { 0 }));
            self.f_sp2_881_2(&self.g_THEAD_5984, &self.g_PT_5991, (hx_6319 + (if (sg_6317 < 0) { 1 } else { 0 })), (hy_6320 + dn_6315), ((sg_6317 as f64) * ad_6318));
        }
        if (tk_6311 < 0.6) {
            sw_6321 = (if ((R_6119.r().sl_.get() > 0.0) && (R_6119.r().sl_.get() < 2.4)) { 3 } else { 0 });
            (Arr::<[f64; 2]>::of(vec![[-5.0, 0.0], [4.0, 2.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut l_6322: [f64; 2] = b0_;         let mut u_6323: f64 = f64::NAN;
        let mut up_6324: i64 = 0;
        let mut lx_6325: f64 = f64::NAN;
        let mut u_2_8753: f64 = f64::NAN;
        u_6323 = (if tr(R_6119.r().st_.get()) { vgf(&([0.0, 1.0, 0.0, -1.0]), (((f_6316 as f64) + l_6322[1]) % 4.0)) } else { 0.0 });
        up_6324 = (if (tr(R_6119.r().st_.get()) && ((((f_6316 as f64) + l_6322[1]) % 4.0) == 1.0)) { 1 } else { 0 });
        lx_6325 = (((x_6314 + (i64f(m::round(((l_6322[0] + ((if (l_6322[0] < 0.0) { (-sw_6321) } else { sw_6321 }) as f64)) * ad_6318))) * 1)) as f64) + (u_6323 * (sg_6317 as f64)));
        self.f_rect_618_8((lx_6325 - 1.0), (y_6312 - 2), 3, (2 - up_6324), self.g_PT_5991.d[5].get(), f64::NAN);
        u_2_8753 = (-u_6323);;
        self.f_rect_618_8(((lx_6325 + ((2 * sg_6317) as f64)) - ((if (sg_6317 < 0) { 1 } else { 0 }) as f64)), (y_6312 - 2), 2, (2 - (if (tr(R_6119.r().st_.get()) && !(up_6324 != 0)) { 0 } else { 0 })), self.g_PT_5991.d[4].get(), f64::NAN);
 });
        }
        self.f_sp2_881_2(&self.g_SHELL_5983, &self.g_PT_5991, x_6314, ((y_6312 - 2) + dn_6315), (if (d_6313 < 0.0) { (-(m::max(0.55, (-d_6313)))) } else { m::max(0.55, d_6313) }));
        if (L_6080.r().d[2].get() > 0.35) {
            self.f_hl_619_1((x_6314 - 3), ((y_6312 - 9) + dn_6315), 6, &wh_6104.get(), self.f_clamp_2_0(((L_6080.r().d[2].get() - 0.35) * 3.0), 0, 1));
            self.f_hl_619_0((x_6314 - 5), ((y_6312 - 8) + dn_6315), (3.0 + (3.0 * L_6080.r().d[2].get())), &wh_6104.get(), self.f_clamp_2_0(((L_6080.r().d[2].get() - 0.5) * 3.0), 0, 1));
        }
    }

    fn f_rect_618_9(&self, x_4165: i64, y_4166: f64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_7854 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_7855 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_vl_620_4(&self, x_4177: i64, y_4178: f64, h_4179: i64, c_4180: &Arr<f64>, a_4181: f64) {
        self.f_rect_618_9(x_4177, y_4178, 1, h_4179, &c_4180, a_4181);
    }

    fn f_ell_638_6(&self, cx_4295: i64, cy_4296: i64, rx_4297: f64, ry_4298: i64, col_4299: &Arr<f64>, a_4300: f64) {
        let mut m_4301: f64 = f64::NAN;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_7882: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7883: f64 = f64::NAN;
        a_2_7883 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_7882 = self.f_C_1(&col_4299);;
        m_4301 = m::min(rx_4297, (ry_4298 as f64));
        x0_4304 = i64f(m::floor((((cx_4295 as f64) - rx_4297) - 1.0)));
        x1_4305 = i64f(m::ceil((((cx_4295 as f64) + rx_4297) + 1.0)));
        y0_4306 = ((cy_4296 - ry_4298) - 1);
        y1_4307 = ((cy_4296 + ry_4298) + 1);
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - (cx_4295 as f64)) / rx_4297);
                v_4309 = ((((y_4303 as f64) + 0.5) - (cy_4296 as f64)) / (ry_4298 as f64));
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * m_4301) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617_1(x_4302, y_4303, &col_2_7882, (if (d_4310 >= 1.0) { a_2_7883 } else { (d_4310 * a_2_7883) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_ell_638_7(&self, cx_4295: i64, cy_4296: f64, rx_4297: f64, ry_4298: i64, col_4299: &Arr<f64>, a_4300: f64) {
        let mut m_4301: f64 = f64::NAN;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_7882: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7883: f64 = f64::NAN;
        a_2_7883 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_7882 = self.f_C_1(&col_4299);;
        m_4301 = m::min(rx_4297, (ry_4298 as f64));
        x0_4304 = i64f(m::floor((((cx_4295 as f64) - rx_4297) - 1.0)));
        x1_4305 = i64f(m::ceil((((cx_4295 as f64) + rx_4297) + 1.0)));
        y0_4306 = i64f(m::floor(((cy_4296 - (ry_4298 as f64)) - 1.0)));
        y1_4307 = i64f(m::ceil(((cy_4296 + (ry_4298 as f64)) + 1.0)));
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - (cx_4295 as f64)) / rx_4297);
                v_4309 = ((((y_4303 as f64) + 0.5) - cy_4296) / (ry_4298 as f64));
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * m_4301) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617_1(x_4302, y_4303, &col_2_7882, (if (d_4310 >= 1.0) { a_2_7883 } else { (d_4310 * a_2_7883) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_rect_618_10(&self, x_4165: i64, y_4166: f64, w_4167: i64, h_4168: i64, c_4169: [f64; 3], a_4170: f64) {
        let mut c_4169 = c_4169;
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_7854 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_7855 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_anon_918(&self, pdx_6124: f64, pdy_6125: f64, wh_6104: &JC<Arr<f64>>, L_6080: &JC<R<S12>>, F_6120: &JC<R<S15>>, leanC_6123: &Cell<f64>, tip_6114: &Cell<[f64; 2]>, fL_6105: &Cell<f64>, pcy_6107: &Cell<f64>, t_6069: &Cell<f64>, S_6071: &JC<R<S8>>, K_6121: &JC<R<S16>>, R_6119: &JC<R<S14>>, plan_6099: &JC<Arr<Sym>>, m1_6102: &JC<Arr<f64>>, wa_6111: &JC<Arr<f64>>, WF_6110: &Cell<f64>, wb_6112: &JC<Arr<f64>>) {
        let mut bk1_6345: Arr<f64> = <Arr<f64>>::u();
        let mut bk2_6346: Arr<f64> = <Arr<f64>>::u();
        let mut bk3_6347: Arr<f64> = <Arr<f64>>::u();
        let mut y_6348: i64 = 0;
        let mut a_6349: f64 = f64::NAN;
        let mut x_6350: i64 = 0;
        let mut q_6351: f64 = f64::NAN;
        let mut tx_6352: i64 = 0;
        let mut cx1_6353: f64 = f64::NAN;
        let mut u_6354: f64 = f64::NAN;
        let mut v_6355: f64 = f64::NAN;
        let mut i_6356: i64 = 0;
        let mut y_2_8756: i64 = 0;
        let mut y_3_8757: i64 = 0;
        let mut y_4_8758: i64 = 0;
        let mut a_3_8760: f64 = f64::NAN;
        let mut x_3_8762: i64 = 0;
        let mut x_4_8763: f64 = f64::NAN;
        let mut x_5_8764: i64 = 0;
        let mut q_3_8766: Arr<f64> = <Arr<f64>>::u();
        self.f_ell_638_4(pdx_6124, pdy_6125, 6, 1.7, &self.f_mix_615(&Arr::of(vec![72.0, 184.0, 104.0]), &wh_6104.get(), (L_6080.r().d[2].get() * 0.8)), f64::NAN);
        self.f_hl_619_5((pdx_6124 - 4.0), (pdy_6125 - 1.0), 6, &self.f_mix_615(&Arr::of(vec![144.0, 224.0, 128.0]), &wh_6104.get(), L_6080.r().d[2].get()), f64::NAN);
        self.f_mark_896(5, 40.0, 54.0, 54.0, 100.0);
        if (((((F_6120.r().at_.get() != Sym(168)) && (F_6120.r().at_.get() != Sym(186))) && (F_6120.r().to_.get() != Sym(186))) && (F_6120.r().at_.get() != Sym(166))) && (F_6120.r().at_.get() != Sym(187))) {
            self.f_frog_915(&leanC_6123, &tip_6114, &fL_6105, &pcy_6107, &F_6120, pdx_6124, pdy_6125, &t_6069);
            self.f_mark_896(9, 14.0, 56.0, f64::NAN, f64::NAN);
        }
        bk1_6345 = Arr::of(vec![200.0, 140.0, 148.0]);; bk2_6346 = Arr::of(vec![164.0, 104.0, 124.0]);; bk3_6347 = Arr::of(vec![228.0, 180.0, 168.0]);;
        self.f_ell_638_0(91, 47.5, 4.2, 6.2, &bk3_6347, f64::NAN);
        self.f_ell_638_5(91, 47.6, 3, 5, &Arr::of(vec![76.0, 44.0, 76.0]), f64::NAN);
        self.f_mark_896(6, 38.0, 56.0, 82.0, 100.0);
        if (((F_6120.r().at_.get() == Sym(168)) || (F_6120.r().at_.get() == Sym(186))) || ((F_6120.r().to_.get() == Sym(186)) && (F_6120.r().j_.get() > 0.0))) {
            if (F_6120.r().at_.get() != Sym(168)) {
                self.f_frog_915(&leanC_6123, &tip_6114, &fL_6105, &pcy_6107, &F_6120, pdx_6124, pdy_6125, &t_6069);
                self.f_mark_896(9, 14.0, 56.0, f64::NAN, f64::NAN);
            }
        }
        self.f_leafFront_940(&S_6071, &t_6069);
        self.f_mark_896(5, 14.0, 56.0, f64::NAN, f64::NAN);
        self.f_gecko_916(&K_6121, &L_6080, &t_6069);
        self.f_mark_896(9, 24.0, 44.0, 84.0, f64::NAN);
        self.f_tort_913(&R_6119, &plan_6099, &L_6080, &wh_6104);
        self.f_mark_896(10, 26.0, 58.0, 62.0, f64::NAN);
        y_6348 = 41;;
        'l1: while (y_6348 < 54) {
            a_6349 = (((y_6348 as f64) - 47.5) / 6.4);;
            x_6350 = i64f(m::round((((91 + 1) as f64) + (if (m::abs(a_6349) < 1.0) { (3.0 * m::sqrt((1.0 - (a_6349 * a_6349)))) } else { 0.0 }))));;
            self.f_span_616_0((x_6350 as f64), 119.0, y_6348, &self.f_C_1(&(if (y_6348 < 43) { bk3_6347.clone() } else { (if (y_6348 < 50) { bk1_6345.clone() } else { bk2_6346.clone() }) })), 1);
            y_6348 = y_6348 + 1;
        }
        self.f_hl_619_1(97, 45, 5, &bk2_6346, f64::NAN);
        self.f_hl_619_1(108, 44, 8, &bk2_6346, f64::NAN);
        self.f_hl_619_2(95, 50, 9, [140.0, 84.0, 112.0], f64::NAN);
        self.f_hl_619_1(109, 49, 7, &bk2_6346, f64::NAN);
        x_3_8762 = 95;;
        'l2: while (x_3_8762 < 119) {
            q_6351 = (40.6 + (m::sin(((x_3_8762 as f64) * 0.5)) * 0.7));;
            self.f_vl_620_4(x_3_8762, q_6351, (2 + (if (self.f_hsh_622_1(x_3_8762) > 0.6) { 1 } else { 0 })), &m1_6102.get(), f64::NAN);
            x_3_8762 = x_3_8762 + 1;
        }
        self.f_ell_638_6(104, 48, 6.6, 5, &bk3_6347, f64::NAN);
        self.f_ell_638_7(104, (48.0 + 0.2), 5.6, 4, &Arr::of(vec![60.0, 36.0, 68.0]), f64::NAN);
        self.f_mark_896(7, 36.0, 56.0, 86.0, f64::NAN);
        if ((F_6120.r().at_.get() == Sym(187)) || ((F_6120.r().to_.get() == Sym(187)) && (F_6120.r().j_.get() > 0.0))) {
            self.f_frog_915(&leanC_6123, &tip_6114, &fL_6105, &pcy_6107, &F_6120, pdx_6124, pdy_6125, &t_6069);
            self.f_mark_896(9, 14.0, 56.0, f64::NAN, f64::NAN);
        }
        tx_6352 = 48;; cx1_6353 = ((tx_6352 as f64) + leanC_6123.get());;
        y_2_8756 = 53;;
        'l3: while (y_2_8756 > 35) {
            a_3_8760 = (((53 - y_2_8756) as f64) / 18.0);;
            x_4_8763 = ((tx_6352 as f64) + ((leanC_6123.get() * a_3_8760) * a_3_8760));;
            self.f_rect_618_4(i64f(m::round(((x_4_8763 - 1.8) - ((if (y_2_8756 > 50) { 1 } else { 0 }) as f64)))), y_2_8756, (if (y_2_8756 > 50) { 6 } else { 4 }), 1, (if (y_2_8756 < 38) { [224.0, 200.0, 192.0] } else { [255.0, 240.0, 220.0] }), f64::NAN);
            y_2_8756 = y_2_8756 - 1;
        }
        y_3_8757 = 26;;
        'l4: while (y_3_8757 < 37) {
            x_5_8764 = 37;;
            'l5: while (x_5_8764 < 66) {
                u_6354 = ((((x_5_8764 as f64) + 0.5) - cx1_6353) / 10.4);; v_6355 = ((((y_3_8757 as f64) + 0.5) - 36.0) / 9.6);;
                if (((u_6354 * u_6354) + (v_6355 * v_6355)) < 1.0) {
                    self.f_span_616_0((x_5_8764 as f64), ((x_5_8764 + 1) as f64), y_3_8757, &self.f_C_1(&(if (v_6355 > (-0.1)) { Arr::of(vec![255.0, 232.0, 208.0]) } else { (if (v_6355 > (-0.24)) { Arr::of(vec![192.0, 56.0, 80.0]) } else { (if ((u_6354 < (-0.35)) && (v_6355 < (-0.45))) { Arr::of(vec![255.0, 120.0, 104.0]) } else { Arr::of(vec![240.0, 80.0, 80.0]) }) }) })), 1);
                }
                x_5_8764 = x_5_8764 + 1;
            }
            y_3_8757 = y_3_8757 + 1;
        }
        (Arr::<[f64; 2]>::of(vec![[-5.0, 32.0], [1.0, 29.0], [5.0, 33.0], [-1.0, 33.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut s_6357: [f64; 2] = b0_; let mut i_6358: i64 = b1_;         self.f_rect_618_10(i64f(m::round((cx1_6353 + s_6357[0]))), s_6357[1], (if ((i_6358 % 2) != 0) { 3 } else { 2 }), 2, [255.0, 244.0, 232.0], f64::NAN);
 });
        self.f_mark_896(8, 24.0, 55.0, 36.0, 70.0);
        if ((F_6120.r().at_.get() == Sym(166)) || ((F_6120.r().to_.get() == Sym(166)) && (F_6120.r().j_.get() > 0.0))) {
            self.f_frog_915(&leanC_6123, &tip_6114, &fL_6105, &pcy_6107, &F_6120, pdx_6124, pdy_6125, &t_6069);
            self.f_mark_896(9, 14.0, 56.0, f64::NAN, f64::NAN);
        }
        if (fL_6105.get() > 0.02) {
            q_3_8766 = self.f_mix_615(&wa_6111.get(), &Arr::of(vec![44.0, 144.0, 184.0]), 0.35);;
            y_4_8758 = i64f(m::floor(WF_6110.get()));;
            'l6: while (y_4_8758 < 61) {
                self.f_span_616_2(36.0, 119.0, y_4_8758, &q_3_8766, ((if (y_4_8758 < 55) { 0.62 } else { 0.4 }) * m::min(1.0, (((y_4_8758 + 1) as f64) - WF_6110.get()))));
                y_4_8758 = y_4_8758 + 1;
            }
            self.f_hl_619_4(36.0, i64f(m::floor(WF_6110.get())), 83, &self.f_mix_615(&wa_6111.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6), 0.85);
            i_6356 = 0;;
            'l7: while (i_6356 < 6) {
                self.f_hl_619_5((40.0 + ((((i_6356 * 13) as f64) + (t_6069.get() * 3.0)) % 74.0)), ((WF_6110.get() + 2.0) + (((i_6356 * 3) % 6) as f64)), 5, &wb_6112.get(), 0.4);
                i_6356 = i_6356 + 1;
            }
            self.g_SNP_5973.put(&self.g_fb_5, f64::NAN);
        }
    }

    fn f_rect_618_11(&self, x_4165: f64, y_4166: f64, w_4167: i64, h_4168: f64, c_4169: [f64; 3], a_4170: f64) {
        let mut c_4169 = c_4169;
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_7854 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_7855 = w_4167;;
        j_4171 = 0;
        'l1: while ((j_4171 as f64) < h_4168) {
            self.f_span_616_1((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_vl_620_5(&self, x_4177: f64, y_4178: f64, h_4179: f64, c_4180: [f64; 3], a_4181: f64) {
        self.f_rect_618_11(x_4177, y_4178, 1, h_4179, c_4180, a_4181);
    }

    fn f_hl_619_7(&self, x_4172: f64, y_4173: f64, w_4174: i64, c_4175: [f64; 3], a_4176: f64) {
        self.f_rect_618_6(x_4172, y_4173, w_4174, 1, c_4175, a_4176);
    }

    fn f_sp2_881_3(&self, rows_6020: &Arr<Sym>, pal_6021: &R<S38>, x_6022: f64, y_6023: f64, d_6024: f64) {
        let mut h_6025: i64 = 0;
        let mut w_6026: i64 = 0;
        let mut n_6027: i64 = 0;
        let mut i_6028: i64 = 0;
        let mut j_6029: i64 = 0;
        let mut q_6030: i64 = 0;
        let mut x_2_8635: i64 = 0;
        let mut y_2_8636: i64 = 0;
        let mut q_2_8638: [f64; 3] = <[f64; 3]>::u();
        h_6025 = rows_6020.len();
        w_6026 = self.st.len(rows_6020.get(0));
        n_6027 = 3.max(i64f(m::round(((w_6026 as f64) * m::abs(d_6024)))));
        x_2_8635 = i64f(m::round((x_6022 - ((n_6027 as f64) / 2.0))));;
        y_2_8636 = (i64f(m::round(y_6023)) - h_6025);;
        j_6029 = 0;;
        'l1: while (j_6029 < h_6025) {
            i_6028 = 0;;
            'l2: while (i_6028 < n_6027) {
                q_6030 = (w_6026 - 1).min(i64f(m::floor(((((i_6028 as f64) + 0.5) / (n_6027 as f64)) * (w_6026 as f64)))));;
                q_2_8638 = pal_6021.dg(self.st.char_at(rows_6020.get(j_6029), ((if (d_6024 < 0.0) { ((w_6026 - 1) - q_6030) } else { q_6030 }) as f64)));;
                if q_2_8638.some() {
                    self.f_span_616_3(((x_2_8635 + i_6028) as f64), (((x_2_8635 + i_6028) + 1) as f64), (y_2_8636 + j_6029), q_2_8638, 1);
                }
                i_6028 = i_6028 + 1;
            }
            j_6029 = j_6029 + 1;
        }
    }

    fn f_anon_920(&self, S_6071: &JC<R<S8>>, fL_6105: &Cell<f64>, t_6069: &Cell<f64>, N_6118: &JC<R<S13>>, L_6080: &JC<R<S12>>, wh_6104: &JC<Arr<f64>>, leanC_6123: &Cell<f64>) {
        let mut bs_6359: f64 = f64::NAN;
        let mut lfy_6360: f64 = f64::NAN;
        let mut lfx_6361: f64 = f64::NAN;
        let mut x_6362: i64 = 0;
        let mut a_6363: f64 = f64::NAN;
        let mut ny_6364: f64 = f64::NAN;
        let mut sx9_6365: f64 = f64::NAN;
        let mut rr_6366: f64 = f64::NAN;
        let mut da_6367: f64 = f64::NAN;
        let mut sgn_6368: i64 = 0;
        let mut q_6369: Arr<Sym> = <Arr<Sym>>::u();
        let mut dp_6370: f64 = f64::NAN;
        let mut th_6371: f64 = f64::NAN;
        let mut u2_6372: f64 = f64::NAN;
        let mut y_6373: i64 = 0;
        let mut e_6374: i64 = 0;
        let mut j_6516: i64 = 0;
        let mut x_2_8770: i64 = 0;
        let mut x_3_8771: i64 = 0;
        let mut x_4_8772: i64 = 0;
        let mut a_3_8774: f64 = f64::NAN;
        let mut q_3_8776: Arr<f64> = <Arr<f64>>::u();
        let mut u2_3_8778: f64 = f64::NAN;
        let mut y_3_8780: i64 = 0;
        let mut y_4_8781: f64 = f64::NAN;
        let mut e_3_8783: f64 = f64::NAN;
        let mut e_4_8784: f64 = f64::NAN;
        bs_6359 = self.f_sm_891(S_6071.r().bo_.get());; lfy_6360 = ((54.0 - (7.4 * fL_6105.get())) + ((m::sin((t_6069.get() * 1.3)) * 0.5) * self.f_smooth01_150_1(fL_6105.get(), 0.15, 0.6)));; lfx_6361 = (51.0 + S_6071.r().bx_.get());;
        x_6362 = (-10);;
        'l1: while (x_6362 < 11) {
            a_6363 = m::sqrt((1.0 - (((x_6362 * x_6362) as f64) / 121.0)));;
            self.f_vl_620_5((lfx_6361 + (x_6362 as f64)), ((lfy_6360 - (a_6363 * 0.8)) - ((if (x_6362.abs() > 8) { 1 } else { 0 }) as f64)), (1.0 + (a_6363 * 1.4)), (if (x_6362 > 7) { [216.0, 136.0, 72.0] } else { [255.0, 180.0, 88.0] }), f64::NAN);
            x_6362 = x_6362 + 1;
        }
        self.f_hl_619_7((lfx_6361 - 8.0), lfy_6360, 15, [224.0, 140.0, 72.0], f64::NAN);
        ny_6364 = (lfy_6360 - 1.0);; sx9_6365 = ((N_6118.r().x_.get() + S_6071.r().bx_.get()) - ((if (S_6071.r().bo_.get() > 0.0) { 0 } else { 0 }) as f64));; rr_6366 = self.f_sm_891(N_6118.r().r_.get());; da_6367 = (if (m::abs(N_6118.r().d_.get()) < 0.5) { (if (N_6118.r().d_.get() < 0.0) { (-0.5) } else { 0.5 }) } else { N_6118.r().d_.get() });; sgn_6368 = (if (da_6367 < 0.0) { (-1) } else { 1 });;
        if (rr_6366 < 0.98) {
            q_6369 = self.g_SNB_5987.clone();;
            if (rr_6366 > 0.02) {
                q_6369 = (self.g_SNB_5987.clone().map(|b0_: Sym, b1_: i64| -> Sym { let mut r_6375: Sym = b0_;         let mut n_6376: i64 = 0;
        n_6376 = i64f(m::round((rr_6366 * 9.0)));
        return self.st.cat(self.st.slice(self.st.cat(self.st.joinf(&(Arr::<f64>::of(vec![f64::NAN; (n_6376 + 1) as usize])), Sym(48)), self.st.slice(r_6375, (n_6376 as f64), f64::NAN)), 0.0, ((18 - n_6376) as f64)), self.st.joinf(&(Arr::<f64>::of(vec![f64::NAN; (n_6376 + 1) as usize])), Sym(48)));
 })).map(|b0_: Sym, b1_: i64| -> Sym { let mut r_6377: Sym = b0_;         return self.st.cat(self.st.slice(r_6377, (i64f(m::round((rr_6366 * 4.0))) as f64), f64::NAN), self.st.joinf(&(Arr::<f64>::of(vec![f64::NAN; (i64f(m::round((rr_6366 * 4.0))) + 1) as usize])), Sym(48)));
 });;
            }
            self.f_sp2_881_3(&q_6369, &self.g_PS_5994, ((sx9_6365 + 0.5) + ((if (m::sin((N_6118.r().m_.get() * 2.0)) > 0.0) { 0 } else { 0 }) as f64)), ny_6364, da_6367);
        }
        self.f_sp2_881_3(&self.g_SNS1_5988, &self.g_PS_5994, (sx9_6365 - ((2.6 * da_6367) * (1.0 - (rr_6366 * 0.6)))), ((ny_6364 - 1.0) + (i64f(m::round(rr_6366)) as f64)), (if (da_6367 < 0.0) { (-(m::max(0.7, (-da_6367)))) } else { m::max(0.7, da_6367) }));
        if (L_6080.r().d[2].get() > 0.4) {
            self.f_hl_619_5((sx9_6365 - 3.0), ((ny_6364 - 9.0) + (i64f(m::round(rr_6366)) as f64)), 4, &wh_6104.get(), f64::NAN);
            self.f_hl_619_3((sx9_6365 - 4.0), ((ny_6364 - 8.0) + (i64f(m::round(rr_6366)) as f64)), (6.0 * L_6080.r().d[2].get()), &wh_6104.get(), f64::NAN);
        }
        self.f_mark_896(9, f64::NAN, f64::NAN, f64::NAN, f64::NAN);
        dp_6370 = L_6080.r().d[2].get();; th_6371 = L_6080.r().d[8].get();;
        if ((dp_6370 > 0.03) || (th_6371 > 0.03)) {
            q_3_8776 = self.f_C_1(&Arr::of(vec![205.0, 214.0, 244.0]));;
            a_3_8774 = m::max(dp_6370, (th_6371 * 0.55));;
            x_2_8770 = 38;;
            'l2: while (x_2_8770 < 60) {
                u2_6372 = (((((x_2_8770 as f64) + 0.5) - 48.0) - leanC_6123.get()) / 11.0);;
                if ((m::abs(u2_6372) < 1.0) && ((dp_6370 > 0.03) || (u2_6372 < 0.1))) {
                    y_6373 = i64f(m::ceil((35.5 - (9.6 * m::sqrt((1.0 - m::min(1.0, ((u2_6372 * u2_6372) * 1.12))))))));;
                    e_6374 = i64f(m::round(((4.2 * a_3_8774) * m::sqrt((1.0 - (u2_6372 * u2_6372))))));;
                    j_6516 = i64f(m::round(((1.8 * a_3_8774) * (1.0 - ((0.5 * u2_6372) * u2_6372)))));;
                    self.f_vl_620_2(x_2_8770, (y_6373 - e_6374), (e_6374 + j_6516), &wh_6104.get(), f64::NAN);
                    self.f_px_617_1(x_2_8770, (y_6373 + j_6516), &q_3_8776, a_3_8774);
                }
                x_2_8770 = x_2_8770 + 1;
            }
            x_3_8771 = 88;;
            'l3: while (x_3_8771 < 119) {
                'c3: {
                    if ((dp_6370 <= 0.03) && (m::sin(((x_3_8771 as f64) * 0.45)) < 0.0)) {
                        break 'c3;
                    }
                    u2_3_8778 = m::min(1.0, (((x_3_8771 - 87) as f64) / 9.0));;
                    e_3_8783 = (((7.5 * a_3_8774) * m::sqrt((1.0 - ((1.0 - u2_3_8778) * (1.0 - u2_3_8778))))) * (0.9 + (0.1 * m::sin(((x_3_8771 as f64) * 0.4)))));;
                    y_3_8780 = i64f(m::round((42.5 - (e_3_8783 * 0.8))));;
                    self.f_vl_620_2(x_3_8771, y_3_8780, i64f(m::round((e_3_8783 + (0.8 * m::sin(((x_3_8771 as f64) * 0.7)))))), &wh_6104.get(), f64::NAN);
                    self.f_px_617_1(x_3_8771, (y_3_8780 + i64f(m::round((e_3_8783 + (0.8 * m::sin(((x_3_8771 as f64) * 0.7))))))), &q_3_8776, a_3_8774);
                }
                x_3_8771 = x_3_8771 + 1;
            }
            if (dp_6370 > 0.03) {
                x_4_8772 = 36;;
                'l4: while (x_4_8772 < 119) {
                    e_4_8784 = (((5.5 * dp_6370) * (0.72 + (0.28 * m::sin((((x_4_8772 as f64) * 0.11) + 1.0))))) + (if (x_4_8772 > 86) { ((2.4 * dp_6370) * self.f_smooth01_150_0((x_4_8772 as f64), 86, 100)) } else { 0.0 }));;
                    if ((x_4_8772 - 51).abs() < 11) {
                        e_4_8784 = (e_4_8784 + ((1.6 * dp_6370) * m::cos((((x_4_8772 - 51) as f64) * 0.14))));;
                    }
                    y_4_8781 = (55.0 - e_4_8784);;
                    self.f_vl_620_0((x_4_8772 as f64), i64f(m::round(y_4_8781)), i64f(m::round(e_4_8784)), &wh_6104.get(), f64::NAN);
                    if (e_4_8784 > 3.0) {
                        self.f_hl_619_4((x_4_8772 as f64), 54, 1, &q_3_8776, f64::NAN);
                    }
                    x_4_8772 = x_4_8772 + 1;
                }
            }
            self.f_mark_896(7, f64::NAN, f64::NAN, f64::NAN, f64::NAN);
        }
    }

    fn f_ell_638_8(&self, cx_4295: f64, cy_4296: f64, rx_4297: f64, ry_4298: i64, col_4299: &Arr<f64>, a_4300: f64) {
        let mut m_4301: f64 = f64::NAN;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_7882: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7883: f64 = f64::NAN;
        a_2_7883 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_7882 = self.f_C_1(&col_4299);;
        m_4301 = m::min(rx_4297, (ry_4298 as f64));
        x0_4304 = i64f(m::floor(((cx_4295 - rx_4297) - 1.0)));
        x1_4305 = i64f(m::ceil(((cx_4295 + rx_4297) + 1.0)));
        y0_4306 = i64f(m::floor(((cy_4296 - (ry_4298 as f64)) - 1.0)));
        y1_4307 = i64f(m::ceil(((cy_4296 + (ry_4298 as f64)) + 1.0)));
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - cx_4295) / rx_4297);
                v_4309 = ((((y_4303 as f64) + 0.5) - cy_4296) / (ry_4298 as f64));
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * m_4301) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617_1(x_4302, y_4303, &col_2_7882, (if (d_4310 >= 1.0) { a_2_7883 } else { (d_4310 * a_2_7883) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_pool_642_2(&self, cx_4347: f64, cy_4348: f64, r_4349: i64, col_4350: &Arr<f64>, a_4351: f64) {
        let mut x_4352: i64 = 0;
        let mut y_4353: i64 = 0;
        let mut d_4354: f64 = f64::NAN;
        let mut col_2_7904: Arr<f64> = <Arr<f64>>::u();
        if (a_4351 < 0.02) {
            return;
        }
        col_2_7904 = self.f_C_1(&col_4350);;
        y_4353 = i64f(m::floor((cy_4348 - (r_4349 as f64))));;
        'l1: while ((y_4353 as f64) <= (cy_4348 + (r_4349 as f64))) {
            x_4352 = i64f(m::floor((cx_4347 - (r_4349 as f64))));;
            'l2: while ((x_4352 as f64) <= (cx_4347 + (r_4349 as f64))) {
                d_4354 = (1.0 - (((((x_4352 as f64) - cx_4347) * ((x_4352 as f64) - cx_4347)) + (((y_4353 as f64) - cy_4348) * ((y_4353 as f64) - cy_4348))) / ((r_4349 * r_4349) as f64)));;
                if (d_4354 > 0.0) {
                    self.f_addpx_621(x_4352, y_4353, &col_2_7904, ((a_4351 * d_4354) * d_4354));
                }
                x_4352 = x_4352 + 1;
            }
            y_4353 = y_4353 + 1;
        }
    }

    fn f_anon_923(&self, L_6080: &JC<R<S12>>, wh_6104: &JC<Arr<f64>>, amb_6086: &JC<Arr<f64>>, sun_6087: &JC<Arr<f64>>, ss_6088: &Cell<f64>, nd_6077: &Cell<f64>, mu_6115: &Cell<f64>, t_6069: &Cell<f64>, w_6081: &JC<Arr<f64>>, fl_6094: &Cell<f64>, can_6092: &Cell<f64>, cx9_6122: &Cell<f64>) {
        let l_g_DP_5972 = self.g_DP_5972.sl();
        let l_g_BM_5970 = self.g_BM_5970.sl();
        let l_g_CM_5969 = self.g_CM_5969.sl();
        let l_g_MM_5971 = self.g_MM_5971.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut sd9_6378: f64 = f64::NAN;
        let mut x_6379: i64 = 0;
        let mut y_6380: i64 = 0;
        let mut p_6381: i64 = 0;
        let mut q_6382: i64 = 0;
        let mut a_6383: f64 = f64::NAN;
        let mut j_6384: i64 = 0;
        let mut ar_6385: f64 = f64::NAN;
        let mut ag_6386: f64 = f64::NAN;
        let mut ab_6387: f64 = f64::NAN;
        let mut sr_6388: f64 = f64::NAN;
        let mut sg3_6389: f64 = f64::NAN;
        let mut sb_6390: f64 = f64::NAN;
        let mut back_6391: f64 = f64::NAN;
        let mut bm_6392: f64 = f64::NAN;
        let mut mg_6393: f64 = f64::NAN;
        let mut cs1_6394: f64 = f64::NAN;
        let mut f2_6395: f64 = f64::NAN;
        let mut i_6396: i64 = 0;
        let mut up_6397: i64 = 0;
        let mut n1_6398: i64 = 0;
        let mut rm_6399: f64 = f64::NAN;
        let mut bl_6400: f64 = f64::NAN;
        let mut z_6401: f64 = f64::NAN;
        let mut cv_6402: f64 = f64::NAN;
        let mut mv_6403: f64 = f64::NAN;
        let mut sh_6404: f64 = f64::NAN;
        let mut f3_6405: f64 = f64::NAN;
        let mut x_3_8788: i64 = 0;
        let mut y_3_8790: i64 = 0;
        let mut p_3_8792: i64 = 0;
        let mut q_3_8794: i64 = 0;
        let mut a_3_8796: f64 = f64::NAN;
        let mut a_4_8797: f64 = f64::NAN;
        let mut a_5_8798: f64 = f64::NAN;
        let mut a_6_8799: f64 = f64::NAN;
        if (L_6080.r().d[8].get() > 0.3) {
            sd9_6378 = (L_6080.r().d[8].get() * 0.9);;
            x_6379 = 38;;
            'l1: while (x_6379 < 117) {
                y_6380 = 14;;
                'l2: while (y_6380 < 54) {
                    p_6381 = ((y_6380 * 128) + x_6379);;
                    q_6382 = l_g_DP_5972.geti(p_6381);;
                    if (((((q_6382 == 8) || (q_6382 == 7)) || (q_6382 == 6)) && (l_g_DP_5972.geti((p_6381 - 128)) < q_6382)) && ((q_6382 != 6) || (y_6380 < 44))) {
                        a_6383 = (sd9_6378 * (0.75 + (0.5 * self.f_hsh_622_1((i32f(((x_6379 as f64) * 0.31)) | i32i(0))))));;
                        j_6384 = 0;;
                        'l3: while ((j_6384 as f64) < a_6383) {
                            if (l_g_DP_5972.geti((p_6381 + (j_6384 * 128))) == q_6382) {
                                self.f_span_616_2((x_6379 as f64), ((x_6379 + 1) as f64), (y_6380 + j_6384), &wh_6104.get(), m::min(1.0, (a_6383 - (j_6384 as f64))));
                            }
                            j_6384 = j_6384 + 1;
                        }
                        y_6380 = (y_6380 + 14);;
                    }
                    y_6380 = y_6380 + 1;
                }
                x_6379 = x_6379 + 1;
            }
        }
        ar_6385 = (amb_6086.r().get(0) / 255.0);; ag_6386 = (amb_6086.r().get(1) / 255.0);; ab_6387 = (amb_6086.r().get(2) / 255.0);; sr_6388 = ((sun_6087.r().get(0) / 255.0) * ss_6088.get());; sg3_6389 = ((sun_6087.r().get(1) / 255.0) * ss_6088.get());; sb_6390 = ((sun_6087.r().get(2) / 255.0) * ss_6088.get());; back_6391 = nd_6077.get();; bm_6392 = (ss_6088.get() * nd_6077.get());; mg_6393 = (mu_6115.get() * (0.92 + (0.08 * m::sin((t_6069.get() * 0.6)))));; cs1_6394 = (w_6081.r().get(1) * (1.0 - (0.6 * nd_6077.get())));; f2_6395 = (fl_6094.get() * 0.7);;
        y_3_8790 = 10;;
        'l4: while (y_3_8790 < 62) {
            x_3_8788 = 36;; p_3_8792 = ((y_3_8790 * 128) + x_3_8788);; i_6396 = (p_3_8792 * 3);;
            'l5: while (x_3_8788 < 119) {
                'c5: {
                    q_3_8794 = l_g_DP_5972.geti(p_3_8792);;
                    if ((q_3_8794 == 0) || (q_3_8794 == 20)) {
                        break 'c5;
                    }
                    up_6397 = l_g_DP_5972.geti((p_3_8792 - 128));; n1_6398 = l_g_DP_5972.geti((if (x_3_8788 < 74) { (p_3_8792 + 1) } else { (p_3_8792 - 1) }));; rm_6399 = (if (((up_6397 < q_3_8794) || (up_6397 == 20)) && (q_3_8794 != 3)) { 0.75 } else { (if (up_6397 == 0) { 0.8 } else { 0.0 }) });;
                    if (q_3_8794 == 2) {
                        rm_6399 = 0.25;;
                    } else {
                        if (q_3_8794 == 4) {
                            rm_6399 = 0.35;;
                        } else {
                            if (((back_6391 > 0.0) && (n1_6398 < q_3_8794)) && (q_3_8794 != 3)) {
                                rm_6399 = m::max(rm_6399, back_6391);;
                            }
                        }
                    }
                    bl_6400 = (if (q_3_8794 == 3) { ((l_g_BM_5970.get(p_3_8792) * 0.55) * nd_6077.get()) } else { 0.0 });; z_6401 = ((rm_6399 + bl_6400) + ((1.0 - nd_6077.get()) * 0.12));; cv_6402 = ((can_6092.get() * l_g_CM_5969.get(p_3_8792)) * (if ((q_3_8794 == 3) && (y_3_8790 > 54)) { 0.5 } else { 1.0 }));; mv_6403 = (mg_6393 * l_g_MM_5971.get(p_3_8792));; sh_6404 = 1.0;;
                    if ((cs1_6394 > 0.01) && (y_3_8790 > 38)) {
                        a_3_8796 = (m::abs((((x_3_8788 as f64) - cx9_6122.get()) - 2.0)) / 17.0);;
                        if (a_3_8796 < 1.0) {
                            sh_6404 = (1.0 - ((0.36 * cs1_6394) * m::min(1.0, ((1.0 - a_3_8796) * 2.5))));;
                        }
                    }
                    f3_6405 = (f2_6395 * (rm_6399 + 0.25));;
                    a_4_8797 = ((l_g_fb_5.geti(i_6396) as f64) * (((((ar_6385 * sh_6404) + (sr_6388 * z_6401)) + (cv_6402 * 0.95)) + (mv_6403 * 0.12)) + f3_6405));;
                    l_g_fb_5.set(i_6396, (if (a_4_8797 > 255.0) { 255.0 } else { a_4_8797 }));;
                    a_5_8798 = ((l_g_fb_5.geti((i_6396 + 1)) as f64) * (((((ag_6386 * sh_6404) + (sg3_6389 * z_6401)) + (cv_6402 * 0.62)) + (mv_6403 * 0.32)) + f3_6405));;
                    l_g_fb_5.set((i_6396 + 1), (if (a_5_8798 > 255.0) { 255.0 } else { a_5_8798 }));;
                    a_6_8799 = ((l_g_fb_5.geti((i_6396 + 2)) as f64) * (((((ab_6387 * sh_6404) + (sb_6390 * z_6401)) + (cv_6402 * 0.3)) + (mv_6403 * 0.25)) + f3_6405));;
                    l_g_fb_5.set((i_6396 + 2), (if (a_6_8799 > 255.0) { 255.0 } else { a_6_8799 }));;
                }
                x_3_8788 = x_3_8788 + 1; p_3_8792 = p_3_8792 + 1; i_6396 = (i_6396 + 3);;
            }
            y_3_8790 = y_3_8790 + 1;
        }
        if (mg_6393 > 0.03) {
            (Arr::<[f64; 2]>::of(vec![[95.0, 29.0], [101.0, 25.0], [108.0, 26.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut m_6406: [f64; 2] = b0_; let mut i_6407: i64 = b1_;         self.f_ell_638_8(m_6406[0], (m_6406[1] + 1.2), (2.0 + (0.5 * ((i_6407 == 1) as i64 as f64))), 1, &Arr::of(vec![200.0, 255.0, 240.0]), (mg_6393 * 0.55));
        self.f_pool_642_2(m_6406[0], (m_6406[1] + 1.0), 7, &Arr::of(vec![48.0, 184.0, 152.0]), (0.26 * mg_6393));
 });
        }
    }

    fn f_box_628_1(&self, x_4221: i64, y_4222: i64, w_4223: i64, h_4224: i64) -> [f64; 4] {
        let mut o_4225: [f64; 4] = <[f64; 4]>::u();
        o_4225 = [self.g_clip_6.x0_.get(), self.g_clip_6.y0_.get(), self.g_clip_6.x1_.get(), self.g_clip_6.y1_.get()];
        self.g_clip_6.x0_.set(m::max(o_4225[0], (x_4221 as f64)));;
        self.g_clip_6.y0_.set(m::max(o_4225[1], (y_4222 as f64)));;
        self.g_clip_6.x1_.set(m::min(o_4225[2], ((x_4221 + w_4223) as f64)));;
        self.g_clip_6.y1_.set(m::min(o_4225[3], ((y_4222 + h_4224) as f64)));;
        return o_4225;
    }

    fn f_lcf_912(&self, p_6307: &R<S39>, TW3_6079: &Cell<[f64; 3]>) -> R<S17> {
        let mut o_6308: R<S17> = <R<S17>>::u();
        let mut q_6309: Sym = Sym(0);
        let mut m_6310: f64 = f64::NAN;
        o_6308 = R::new(S17 { d: [Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u()), Cell::new(<[f64; 3]>::u())], x: Default::default() });
        m_6310 = ((TW3_6079.get()[0] + (0.72 * TW3_6079.get()[1])) + (0.62 * TW3_6079.get()[2]));
        let t0 = p_6307.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(105), Sym(73), Sym(71), Sym(114), Sym(110), Sym(111), Sym(121), Sym(113)]) {
            let on_ = match k_ { _ => t0.dg(k_).some() };
            if !on_ { continue; }
            q_6309 = k_;
                o_6308.ds(q_6309, [(p_6307.dg(q_6309).get(0) * m_6310), (p_6307.dg(q_6309).get(1) * m_6310), (p_6307.dg(q_6309).get(2) * m_6310)]);;
        }
        return o_6308.clone();
    }

    fn f_sp2_881_4(&self, rows_6020: &Arr<Sym>, pal_6021: &R<S17>, x_6022: f64, y_6023: i64, d_6024: i64) {
        let mut h_6025: i64 = 0;
        let mut w_6026: i64 = 0;
        let mut n_6027: i64 = 0;
        let mut i_6028: i64 = 0;
        let mut j_6029: i64 = 0;
        let mut q_6030: i64 = 0;
        let mut x_2_8635: i64 = 0;
        let mut y_2_8636: i64 = 0;
        let mut q_2_8638: [f64; 3] = <[f64; 3]>::u();
        h_6025 = rows_6020.len();
        w_6026 = self.st.len(rows_6020.get(0));
        n_6027 = 3.max((w_6026 * d_6024.abs()));
        x_2_8635 = i64f(m::round((x_6022 - ((n_6027 as f64) / 2.0))));;
        y_2_8636 = (y_6023 - h_6025);;
        j_6029 = 0;;
        'l1: while (j_6029 < h_6025) {
            i_6028 = 0;;
            'l2: while (i_6028 < n_6027) {
                q_6030 = (w_6026 - 1).min(i64f(m::floor(((((i_6028 as f64) + 0.5) / (n_6027 as f64)) * (w_6026 as f64)))));;
                q_2_8638 = pal_6021.dg(self.st.char_at(rows_6020.get(j_6029), ((if (d_6024 < 0) { ((w_6026 - 1) - q_6030) } else { q_6030 }) as f64)));;
                if q_2_8638.some() {
                    self.f_span_616_3(((x_2_8635 + i_6028) as f64), (((x_2_8635 + i_6028) + 1) as f64), (y_2_8636 + j_6029), q_2_8638, 1);
                }
                i_6028 = i_6028 + 1;
            }
            j_6029 = j_6029 + 1;
        }
    }

    fn f_runY_925(&self, q_6408: [f64; 4], t_6069: &Cell<f64>) -> f64 {
        let mut u_6409: f64 = f64::NAN;
        u_6409 = (((t_6069.get() + q_6408[1]) % q_6408[2]) / q_6408[2]);
        return (6.0 + (130.0 * (u_6409 - (0.008 * m::sin((u_6409 * 60.0))))));
    }

    fn f_runX_926(&self, q_6410: [f64; 4], y_6411: f64) -> f64 {
        return (q_6410[0] + (1.6 * m::sin(((y_6411 * 0.16) + q_6410[1]))));
    }

    fn f_smooth01_150_4(&self, p_1389: i64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0((((p_1389 - a_1390) as f64) / ((b_1391 - a_1390) as f64)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_ell_638_9(&self, cx_4295: f64, cy_4296: i64, rx_4297: i64, ry_4298: f64, col_4299: &Arr<f64>, a_4300: f64) {
        let mut m_4301: f64 = f64::NAN;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_7882: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7883: f64 = f64::NAN;
        a_2_7883 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_7882 = self.f_C_1(&col_4299);;
        m_4301 = m::min((rx_4297 as f64), ry_4298);
        x0_4304 = i64f(m::floor(((cx_4295 - (rx_4297 as f64)) - 1.0)));
        x1_4305 = i64f(m::ceil(((cx_4295 + (rx_4297 as f64)) + 1.0)));
        y0_4306 = i64f(m::floor((((cy_4296 as f64) - ry_4298) - 1.0)));
        y1_4307 = i64f(m::ceil((((cy_4296 as f64) + ry_4298) + 1.0)));
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - cx_4295) / (rx_4297 as f64));
                v_4309 = ((((y_4303 as f64) + 0.5) - (cy_4296 as f64)) / ry_4298);
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * m_4301) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617_1(x_4302, y_4303, &col_2_7882, (if (d_4310 >= 1.0) { a_2_7883 } else { (d_4310 * a_2_7883) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_anon_927(&self, L_6080: &JC<R<S12>>, t_6069: &Cell<f64>, fo_6126: &Cell<f64>, s2_6083: &JC<Arr<f64>>, s3_6084: &JC<Arr<f64>>, nF_6078: &Cell<f64>, nd_6077: &Cell<f64>, cs_6091: &Cell<f64>, cx9_6122: &Cell<f64>, ctop_6095: &JC<Arr<f64>>, cmid_6097: &JC<Arr<f64>>, cbot_6096: &JC<Arr<f64>>, TW3_6079: &Cell<[f64; 3]>) {
        let l_g_WIPE_5974 = self.g_WIPE_5974.sl();
        let l_g_DP_5972 = self.g_DP_5972.sl();
        let mut i_6412: i64 = 0;
        let mut q_6413: [f64; 4] = <[f64; 4]>::u();
        let mut e_6414: f64 = f64::NAN;
        let mut a_6415: f64 = f64::NAN;
        let mut y_6416: i64 = 0;
        let mut u2_6417: f64 = f64::NAN;
        let mut x_6418: i64 = 0;
        let mut j_6419: f64 = f64::NAN;
        let mut fc_6420: Arr<f64> = <Arr<f64>>::u();
        let mut p_6421: i64 = 0;
        let mut i_3_8812: i64 = 0;
        let mut q_3_8814: i64 = 0;
        let mut q_4_8815: f64 = f64::NAN;
        let mut q_5_8816: Arr<f64> = <Arr<f64>>::u();
        let mut e_3_8818: f64 = f64::NAN;
        let mut a_3_8820: f64 = f64::NAN;
        let mut a_4_8821: f64 = f64::NAN;
        let mut y_3_8823: i64 = 0;
        let mut y_4_8824: i64 = 0;
        let mut x_3_8827: i64 = 0;
        let mut x_4_8828: f64 = f64::NAN;
        let mut x_5_8829: i64 = 0;
        if (L_6080.r().d[11].get() > 0.01) {
            let _ = self.g_WIPE_5974.fill(0.0, f64::NAN, f64::NAN);
            i_6412 = 0;;
            'l1: while (i_6412 < self.g_RUNS9_5976.len()) {
                q_6413 = self.g_RUNS9_5976.get(i_6412);;
                e_6414 = self.f_runY_925(q_6413, &t_6069);;
                a_6415 = (1.0 - self.f_smooth01_150_0(e_6414, 104, 134));;
                y_6416 = 8;;
                'l2: while ((y_6416 as f64) < m::min(e_6414, 55.0)) {
                    u2_6417 = self.f_runX_926(q_6413, (y_6416 as f64));;
                    x_6418 = i64f(m::floor(((u2_6417 - q_6413[3]) - 1.0)));;
                    'l3: while ((x_6418 as f64) <= ((u2_6417 + q_6413[3]) + 1.0)) {
                        j_6419 = ((self.f_clamp_2_0((((q_6413[3] * a_6415) + 0.5) - m::abs((((x_6418 as f64) + 0.5) - u2_6417))), 0, 1) * self.f_smooth01_150_4(y_6416, 8, 16)) * m::min(1.0, (a_6415 * 3.0)));;
                        if ((x_6418 > 0) && (j_6419 > l_g_WIPE_5974.get(((y_6416 * 128) + x_6418)))) {
                            l_g_WIPE_5974.set(((y_6416 * 128) + x_6418), j_6419);;
                        }
                        x_6418 = x_6418 + 1;
                    }
                    y_6416 = y_6416 + 1;
                }
                i_6412 = i_6412 + 1;
            }
        }
        fo_6126.set(self.f_sm_891(L_6080.r().d[11].get()));;
        if (fo_6126.get() > 0.01) {
            fc_6420 = self.f_mix_615(&s2_6083.get(), &s3_6084.get(), 0.5);;
            y_3_8823 = 10;;
            'l4: while (y_3_8823 < 54) {
                a_3_8820 = (fo_6126.get() * (if (y_3_8823 < 40) { 0.36 } else { self.f_lerp_3_2(0.36, 0.1, (((y_3_8823 - 40) as f64) / 13.0)) }));;
                x_3_8827 = 36;; p_6421 = ((y_3_8823 * 128) + x_3_8827);;
                'l5: while (x_3_8827 < 119) {
                    q_3_8814 = l_g_DP_5972.geti(p_6421);;
                    q_4_8815 = (if (l_g_WIPE_5974.get(p_6421) > 0.0) { (a_3_8820 * (1.0 - (0.95 * l_g_WIPE_5974.get(p_6421)))) } else { (if (q_3_8814 == 0) { (a_3_8820 * 0.8) } else { (if (((q_3_8814 == 8) || (q_3_8814 == 9)) || (q_3_8814 == 10)) { (a_3_8820 * 0.55) } else { a_3_8820 }) }) });;
                    self.f_span_616_2((x_3_8827 as f64), ((x_3_8827 + 1) as f64), y_3_8823, &fc_6420, q_4_8815);
                    x_3_8827 = x_3_8827 + 1; p_6421 = p_6421 + 1;
                }
                y_3_8823 = y_3_8823 + 1;
            }
            i_3_8812 = 0;;
            'l6: while (i_3_8812 < 2) {
                x_4_8828 = (77.0 + (((if (i_3_8812 != 0) { 24 } else { (-26) }) as f64) * m::cos(((t_6069.get() * 0.13) + (i_3_8812 as f64)))));;
                self.f_ell_638_9(x_4_8828, (43 + (i_3_8812 * 4)), 27, 3.4, &self.f_mix_615(&fc_6420, &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 * (1.0 - (nF_6078.get() * 0.7)))), (0.55 * fo_6126.get()));
                i_3_8812 = i_3_8812 + 1;
            }
            if (nd_6077.get() > 0.0) {
                self.f_pool_642_2(self.f_lerp_3_1(74, 52, nF_6078.get()), self.f_lerp_3_1(36, 40, nF_6078.get()), 20, &(if (nF_6078.get() > 0.5) { Arr::of(vec![192.0, 136.0, 72.0]) } else { Arr::of(vec![255.0, 168.0, 88.0]) }), ((0.28 * fo_6126.get()) * nd_6077.get()));
            }
        }
        if (cs_6091.get() > 0.01) {
            self.f_mass_883(cx9_6122.get(), 20, (34.0 * self.f_smooth01_150_3(L_6080.r().d[1].get(), 0, 0.42)), (7.0 * self.f_smooth01_150_3(L_6080.r().d[1].get(), 0, 0.42)), &ctop_6095.get(), &cmid_6097.get(), &cbot_6096.get(), 1, 0.3);
        }
        e_3_8818 = self.f_sm_891(L_6080.r().d[12].get());;
        if (e_3_8818 > 0.01) {
            q_5_8816 = self.f_mix_615(&s2_6083.get(), &self.f_T3_890(&Arr::of(vec![244.0, 250.0, 250.0]), &Arr::of(vec![200.0, 192.0, 188.0]), &Arr::of(vec![140.0, 164.0, 200.0]), &TW3_6079), 0.6);;
            x_5_8829 = 36;;
            'l7: while (x_5_8829 < 119) {
                a_4_8821 = (((4.0 + (13.0 * e_3_8818)) + (1.8 * m::sin((((x_5_8829 as f64) * 0.05) + (t_6069.get() * 0.12))))) + (0.9 * m::sin((((x_5_8829 as f64) * 0.13) - (t_6069.get() * 0.09)))));;
                y_4_8824 = 4;;
                'l8: while ((y_4_8824 as f64) < (a_4_8821 + 5.0)) {
                    self.f_span_616_2((x_5_8829 as f64), ((x_5_8829 + 1) as f64), y_4_8824, &q_5_8816, ((0.85 * e_3_8818) * self.f_clamp_2_0((((a_4_8821 + 5.0) - (y_4_8824 as f64)) / 7.0), 0, 1)));
                    y_4_8824 = y_4_8824 + 1;
                }
                x_5_8829 = x_5_8829 + 1;
            }
        }
    }

    fn f_capTop_876(&self, x_6006: f64) -> f64 {
        let mut u_6007: f64 = f64::NAN;
        u_6007 = (((x_6006 + 0.5) - 48.0) / 10.0);
        return (if (m::abs(u_6007) < 1.0) { (36.0 - (9.5 * m::sqrt((1.0 - (u_6007 * u_6007))))) } else { 99.0 });
    }

    fn f_land_930(&self, x_6440: f64, leanC_6123: &Cell<f64>, L_6080: &JC<R<S12>>, S_6071: &JC<R<S8>>, R_6119: &JC<R<S14>>) -> f64 {
        let mut ct_6441: f64 = f64::NAN;
        ct_6441 = self.f_capTop_876((x_6440 - leanC_6123.get()));
        if (ct_6441 < 60.0) {
            return (ct_6441 - (3.0 * L_6080.r().d[2].get()));
        }
        if ((x_6440 > 88.0) && (L_6080.r().d[2].get() > 0.3)) {
            return 38.0;
        }
        if ((((S_6071.r().to_.get()).some() && (m::abs((x_6440 - R_6119.r().x_.get())) < 7.0)) && (R_6119.r().x_.get() < 88.0)) && (self.rng.next() < 0.8)) {
            return (45.0 + (m::abs((x_6440 - R_6119.r().x_.get())) * 0.4));
        }
        if (x_6440 > 93.0) {
            return (if (self.rng.next() < 0.5) { (self.f_ridge_875_0(x_6440) + 1.0) } else { 41.0 });
        }
        return ((self.f_ridge_875_0(x_6440) + 2.0) + (self.rng.next() * (52.0 - self.f_ridge_875_0(x_6440))));
    }

    fn f_rainStep_929(&self, n_6429: i64, S_6071: &JC<R<S8>>, L_6080: &JC<R<S12>>, first_6074: &Cell<bool>, dt_6070: &Cell<f64>, wi_6090: &Cell<f64>, leanC_6123: &Cell<f64>, R_6119: &JC<R<S14>>, t_6069: &Cell<f64>) {
        let mut PP_6430: Arr<R<S22>> = <Arr<R<S22>>>::u();
        let mut lv_6431: [f64; 4] = <[f64; 4]>::u();
        let mut rt_6432: [f64; 4] = <[f64; 4]>::u();
        let mut q_6433: R<S22> = <R<S22>>::u();
        let mut i_6434: i64 = 0;
        let mut j_6435: i64 = 0;
        let mut z_6436: i64 = 0;
        let mut d_6437: f64 = f64::NAN;
        let mut x_6438: f64 = f64::NAN;
        let mut yy_6439: f64 = f64::NAN;
        PP_6430 = S_6071.r().P_.get();
        lv_6431 = [L_6080.r().d[3].get(), L_6080.r().d[10].get(), L_6080.r().d[4].get(), L_6080.r().d[5].get()];
        rt_6432 = [190.0, 30.0, 48.0, 24.0];
        z_6436 = 0;
        'l1: while (z_6436 < n_6429) {
            d_6437 = (if first_6074.get() { 0.05 } else { dt_6070.get() });
            j_6435 = 0;;
            'l2: while (j_6435 < 4) {
                if (vg(&lv_6431, j_6435) > 0.01) {
                    S_6071.r().ac_.set({ let t0 = S_6071.r().ac_.get(); if t0.some() { t0 } else { Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0]) } });;
                    { let t1 = (S_6071.r().ac_.get()); let t2 = j_6435; let t3 = t1.get(t2); let t4 = (t3 + ((d_6437 * vg(&rt_6432, j_6435)) * vg(&lv_6431, j_6435))); t1.set(t2, t4);  };
                    'l3: while (S_6071.r().ac_.r().get(j_6435) > 1.0) {
                        { let t5 = (S_6071.r().ac_.get()); let t6 = j_6435; let t7 = t5.get(t6); let n_ = t7 - 1.0; t5.set(t6, n_);  };
                        x_6438 = (43.0 + (self.rng.next() * 70.0));
                        yy_6439 = (if (j_6435 == 0) { (((if (L_6080.r().d[3].get() < 0.6) { 17 } else { 22 }) as f64) + (self.rng.next() * 3.0)) } else { (9.0 + (self.rng.next() * 3.0)) });
                        let _ = PP_6430.clone().push({ let t8: f64 = (j_6435 as f64); let t9: f64 = (x_6438 - (if (j_6435 == 0) { (wi_6090.get() * 8.0) } else { 0.0 })); let t10: f64 = yy_6439; let t11: f64 = vg(&([(if (j_6435 == 0) { (30.0 + (48.0 * L_6080.r().d[3].get())) } else { 0.0 }), 46.0, 24.0, (7.0 + (3.0 * self.rng.next()))]), j_6435); let t12: f64 = 0.0; let t13: f64 = self.f_land_930(x_6438, &leanC_6123, &L_6080, &S_6071, &R_6119); let t14: f64 = 0.0; let t15: f64 = self.rng.next(); R::new(S22 { k_: Cell::new(t8), x_: Cell::new(t9), y_: Cell::new(t10), v_: Cell::new(t11), h_: Cell::new(t12), g_: Cell::new(t13), b_: Cell::new(t14), r_: Cell::new(t15), sh_: Cell::new(f64::NAN) }) });
                    }
                }
                j_6435 = j_6435 + 1;
            }
            i_6434 = (PP_6430.len() - 1);;
            'l4: while (i_6434 >= 0) {
                q_6433 = PP_6430.get(i_6434);;
                if (q_6433.k_.get() == 1.0) {
                    {  let t16 = q_6433.v_.get(); let t17 = (t16 + (90.0 * d_6437)); q_6433.v_.set(t17);  };
                    {  let t18 = q_6433.x_.get(); let t19 = (t18 + (q_6433.h_.get() * d_6437)); q_6433.x_.set(t19);  };
                } else {
                    if (q_6433.k_.get() == 0.0) {
                        {  let t20 = q_6433.x_.get(); let t21 = (t20 + (((wi_6090.get() * wi_6090.get()) * 40.0) * d_6437)); q_6433.x_.set(t21);  };
                    } else {
                        if (q_6433.k_.get() == 3.0) {
                            {  let t22 = q_6433.x_.get(); let t23 = (t22 + ((m::sin((t_6069.get() + (q_6433.r_.get() * 9.0))) * 2.0) * d_6437)); q_6433.x_.set(t23);  };
                        }
                    }
                }
                {  let t24 = q_6433.y_.get(); let t25 = (t24 + (q_6433.v_.get() * d_6437)); q_6433.y_.set(t25);  };
                if (q_6433.y_.get() >= q_6433.g_.get()) {
                    if ((q_6433.k_.get() == 1.0) && (q_6433.b_.get() < 2.0)) {
                        {  let t26 = q_6433.b_.get(); let n_ = t26 + 1.0; q_6433.b_.set(n_);  };
                        q_6433.y_.set(q_6433.g_.get());;
                        q_6433.v_.set((-((if (q_6433.b_.get() == 1.0) { (24.0 + (16.0 * q_6433.r_.get())) } else { 13.0 }))));;
                        q_6433.h_.set(((q_6433.r_.get() - 0.5) * 26.0));;
                        if ((q_6433.g_.get() < 42.0) || tr(q_6433.sh_.get())) {
                            {  let t27 = ((self.f_ridge_875_0(self.f_clamp_2_0(q_6433.x_.get(), 40, 114)) + 2.0) + (9.0 * q_6433.r_.get())); q_6433.g_.set(t27); };
                        }
                        if ((q_6433.x_.get() > 88.0) || ((q_6433.x_.get() > 80.0) && (q_6433.h_.get() > 0.0))) {
                            q_6433.g_.set(m::min(q_6433.g_.get(), 41.0));;
                        }
                    } else {
                        if ((q_6433.k_.get() == 0.0) || ((q_6433.k_.get() == 2.0) && (q_6433.r_.get() > 0.5))) {
                            let _ = S_6071.r().sp_.r().push(Arr::<f64>::of(vec![q_6433.x_.get(), q_6433.g_.get(), 0.0, 0.0, 1.0]));
                        }
                        let _ = PP_6430.splice((i_6434 as f64), 1.0, vec![]);
                    }
                }
                i_6434 = i_6434 - 1;
            }
            z_6436 = z_6436 + 1;
        }
    }

    fn f_anon_928(&self, L_6080: &JC<R<S12>>, s1_6082: &JC<Arr<f64>>, TW3_6079: &Cell<[f64; 3]>, s2_6083: &JC<Arr<f64>>, t_6069: &Cell<f64>, fl_6094: &Cell<f64>, S_6071: &JC<R<S8>>, first_6074: &Cell<bool>, dt_6070: &Cell<f64>, wi_6090: &Cell<f64>, leanC_6123: &Cell<f64>, R_6119: &JC<R<S14>>) {
        let mut e_6422: f64 = f64::NAN;
        let mut q_6423: Arr<f64> = <Arr<f64>>::u();
        let mut y_6424: i64 = 0;
        let mut q2_6425: Arr<f64> = <Arr<f64>>::u();
        let mut x_6426: i64 = 0;
        let mut a_6427: f64 = f64::NAN;
        let mut u2_6428: f64 = f64::NAN;
        let mut e_2_8833: f64 = f64::NAN;
        let mut e_3_8834: f64 = f64::NAN;
        let mut q_3_8836: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_8837: Arr<f64> = <Arr<f64>>::u();
        let mut q2_3_8840: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_8842: i64 = 0;
        let mut a_3_8844: f64 = f64::NAN;
        e_6422 = self.f_sm_891(L_6080.r().d[13].get());;
        if (e_6422 > 0.01) {
            q_6423 = self.f_mix_615(&s1_6082.get(), &self.f_T3_890(&Arr::of(vec![168.0, 174.0, 184.0]), &Arr::of(vec![116.0, 120.0, 124.0]), &Arr::of(vec![76.0, 88.0, 104.0]), &TW3_6079), 0.5);;
            y_6424 = 4;;
            'l1: while (y_6424 < 34) {
                self.f_span_616_2(36.0, 119.0, y_6424, &q_6423, ((0.75 * e_6422) * self.f_clamp_2_0((((34 - y_6424) as f64) / 20.0), 0, 1)));
                y_6424 = y_6424 + 1;
            }
        }
        e_2_8833 = self.f_sm_891(L_6080.r().d[14].get());;
        if (e_2_8833 > 0.01) {
            q_3_8836 = self.f_mix_615(&s1_6082.get(), &self.f_T3_890(&Arr::of(vec![80.0, 116.0, 136.0]), &Arr::of(vec![28.0, 60.0, 72.0]), &Arr::of(vec![28.0, 60.0, 76.0]), &TW3_6079), 0.45);;
            q2_6425 = self.f_mix_615(&q_3_8836, &s2_6083.get(), 0.55);;
            x_6426 = 36;;
            'l2: while (x_6426 < 119) {
                a_6427 = ((((19.0 + (2.4 * m::sin((((x_6426 as f64) * 0.17) + 1.0)))) + (2.0 * m::sin((((x_6426 as f64) * 0.41) + (t_6069.get() * 0.15))))) + (1.4 * self.f_hsh_622_1((i32i(x_6426) >> (1 & 31))))) * e_2_8833);;
                self.f_vl_620_0((x_6426 as f64), 4, i64f(m::round((a_6427 - 3.0))), &q_3_8836, f64::NAN);
                self.f_vl_620_0((x_6426 as f64), (i64f(m::round(a_6427)) + 1), 3, &q2_6425, e_2_8833);
                self.f_vl_620_0((x_6426 as f64), (i64f(m::round(a_6427)) + 4), 2, &q2_6425, (0.45 * e_2_8833));
                x_6426 = x_6426 + 1;
            }
            self.f_hl_619_4(36.0, 10, 83, &q2_6425, (0.35 * e_2_8833));
        }
        e_3_8834 = self.f_sm_891(L_6080.r().d[7].get());;
        if (e_3_8834 > 0.01) {
            q_4_8837 = self.f_mix_615(&self.f_T3_890(&Arr::of(vec![76.0, 82.0, 116.0]), &Arr::of(vec![36.0, 31.0, 52.0]), &Arr::of(vec![20.0, 24.0, 48.0]), &TW3_6079), &Arr::of(vec![216.0, 220.0, 240.0]), (fl_6094.get() * 0.3));;
            q2_3_8840 = self.f_mix_615(&q_4_8837, &s2_6083.get(), 0.4);;
            x_3_8842 = 36;;
            'l3: while (x_3_8842 < 119) {
                u2_6428 = (((x_3_8842 - 36) as f64) / (66.0 * e_3_8834));;
                if (u2_6428 > 1.0) {
                    break 'l3;
                }
                a_3_8844 = ((4.0 + (25.0 * m::pow((1.0 - u2_6428), 0.6))) + (0.9 * m::sin((((x_3_8842 as f64) * 0.2) + (t_6069.get() * 0.4)))));;
                self.f_vl_620_0((x_3_8842 as f64), 4, i64f(m::round((a_3_8844 - 4.0))), &q_4_8837, f64::NAN);
                if (a_3_8844 > 7.0) {
                    self.f_vl_620_0((x_3_8842 as f64), (i64f(m::round(a_3_8844)) - 1), 3, &q2_3_8840, f64::NAN);
                }
                x_3_8842 = x_3_8842 + 1;
            }
        }
        self.f_rainStep_929((if first_6074.get() { 90 } else { 1 }), &S_6071, &L_6080, &first_6074, &dt_6070, &wi_6090, &leanC_6123, &R_6119, &t_6069);
    }

    fn f_vl_620_6(&self, x_4177: f64, y_4178: f64, h_4179: i64, c_4180: &Arr<f64>, a_4181: f64) {
        self.f_rect_618_7(x_4177, y_4178, 1, h_4179, &c_4180, a_4181);
    }

    fn f_anon_931(&self, s3_6084: &JC<Arr<f64>>, S_6071: &JC<R<S8>>, L_6080: &JC<R<S12>>, wi_6090: &Cell<f64>, dt_6070: &Cell<f64>, pcy_6107: &Cell<f64>, t_6069: &Cell<f64>, pcx_6106: &Cell<f64>, prx_6108: &Cell<f64>, spo_6127: &Cell<f64>, leanC_6123: &Cell<f64>, wa_6111: &JC<Arr<f64>>) {
        let l_g_DP_5972 = self.g_DP_5972.sl();
        let mut dcl_6442: Arr<f64> = <Arr<f64>>::u();
        let mut i_6443: i64 = 0;
        let mut q_6444: R<S22> = <R<S22>>::u();
        let mut a_6445: i64 = 0;
        let mut j_6446: i64 = 0;
        let mut x_6447: f64 = f64::NAN;
        let mut i_2_8852: i64 = 0;
        let mut i_3_8853: i64 = 0;
        let mut q_3_8855: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_8856: f64 = f64::NAN;
        let mut a_2_8857: f64 = f64::NAN;
        dcl_6442 = self.f_mix_615(&s3_6084.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);;
        i_6443 = 0;;
        'l1: while (i_6443 < S_6071.r().P_.r().len()) {
            'c1: {
                q_6444 = S_6071.r().P_.r().get(i_6443);;
                a_6445 = l_g_DP_5972.geti((((i32f(q_6444.y_.get()) | i32i(0)) * 128) + (i32f(q_6444.x_.get()) | i32i(0))));;
                if (((a_6445 == 9) || (a_6445 == 10)) && (q_6444.k_.get() != 1.0)) {
                    break 'c1;
                }
                if (q_6444.k_.get() == 0.0) {
                    a_2_8857 = (if (L_6080.r().d[3].get() < 0.55) { 2.0 } else { ((2.0 + (4.0 * L_6080.r().d[3].get())) + ((if (q_6444.r_.get() > 0.5) { 1 } else { 0 }) as f64)) });;
                    j_6446 = 0;;
                    'l2: while ((j_6446 as f64) < a_2_8857) {
                        self.f_px_617_2((q_6444.x_.get() - ((((j_6446 as f64) * wi_6090.get()) * wi_6090.get()) * 0.55)), (q_6444.y_.get() - (j_6446 as f64)), &dcl_6442, (if (q_6444.r_.get() > 0.4) { 0.95 } else { 0.6 }));
                        j_6446 = j_6446 + 1;
                    }
                } else {
                    if (q_6444.k_.get() == 1.0) {
                        self.f_rect_618_6(q_6444.x_.get(), (q_6444.y_.get() - 1.0), 2, 2, [255.0, 255.0, 255.0], f64::NAN);
                    } else {
                        if (q_6444.k_.get() == 2.0) {
                            if (q_6444.r_.get() > 0.5) {
                                self.f_vl_620_6(q_6444.x_.get(), (q_6444.y_.get() - 2.0), 3, &self.f_mix_615(&dcl_6442, &Arr::of(vec![144.0, 168.0, 192.0]), 0.3), f64::NAN);
                            } else {
                                self.f_rect_618_6(q_6444.x_.get(), q_6444.y_.get(), 2, 1, [244.0, 248.0, 255.0], f64::NAN);
                            }
                        } else {
                            self.f_rect_618_6(q_6444.x_.get(), q_6444.y_.get(), (if (q_6444.r_.get() > 0.45) { 2 } else { 1 }), (if (q_6444.r_.get() > 0.45) { 2 } else { 1 }), [255.0, 255.0, 255.0], f64::NAN);
                        }
                    }
                }
            }
            i_6443 = i_6443 + 1;
        }
        i_2_8852 = (S_6071.r().sp_.r().len() - 1);;
        'l3: while (i_2_8852 >= 0) {
            'c3: {
                q_3_8855 = S_6071.r().sp_.r().get(i_2_8852);;
                if tr(q_3_8855.get(4)) {
                    {  let t0 = q_3_8855.get(2); let t1 = (t0 + (dt_6070.get() * 5.0)); q_3_8855.set(2, t1);  };
                    if (q_3_8855.get(2) > 1.0) {
                        let _ = S_6071.r().sp_.r().splice((i_2_8852 as f64), 1.0, vec![]);
                        break 'c3;
                    }
                    self.f_px_617_2(((q_3_8855.get(0) - 1.0) - (q_3_8855.get(2) * 2.0)), ((q_3_8855.get(1) - 1.0) - (q_3_8855.get(2) * 1.5)), &dcl_6442, (1.0 - (q_3_8855.get(2) * 0.6)));
                    self.f_px_617_2(((q_3_8855.get(0) + 1.0) + (q_3_8855.get(2) * 2.0)), ((q_3_8855.get(1) - 1.0) - (q_3_8855.get(2) * 1.5)), &dcl_6442, (1.0 - (q_3_8855.get(2) * 0.6)));
                } else {
                    {  let t2 = q_3_8855.get(3); let t3 = (t2 + (70.0 * dt_6070.get())); q_3_8855.set(3, t3);  };
                    {  let t4 = q_3_8855.get(0); let t5 = (t4 + (q_3_8855.get(2) * dt_6070.get())); q_3_8855.set(0, t5);  };
                    {  let t6 = q_3_8855.get(1); let t7 = (t6 + (q_3_8855.get(3) * dt_6070.get())); q_3_8855.set(1, t7);  };
                    if (q_3_8855.get(1) > (pcy_6107.get() + 3.0)) {
                        let _ = S_6071.r().sp_.r().splice((i_2_8852 as f64), 1.0, vec![]);
                        break 'c3;
                    }
                    self.f_px_617_0(q_3_8855.get(0), q_3_8855.get(1), [240.0, 252.0, 255.0], f64::NAN);
                }
            }
            i_2_8852 = i_2_8852 - 1;
        }
        if (L_6080.r().d[3].get() > 0.05) {
            i_3_8853 = 0;;
            'l4: while (i_3_8853 < 4) {
                q_4_8856 = (((t_6069.get() * 0.9) + ((i_3_8853 as f64) * 0.27)) % 1.0);;
                x_6447 = (pcx_6106.get() + (((self.f_hsh_622_1(((i_3_8853 * 3) + i64f(m::floor(((t_6069.get() * 0.9) + ((i_3_8853 as f64) * 0.27)))))) - 0.5) * prx_6108.get()) * 1.3));;
                j_6446 = 0;;
                'l5: while (j_6446 < 12) {
                    self.f_px_617_2((x_6447 + ((m::cos((((j_6446 as f64) * 6.283185307179586) / 12.0)) * 5.0) * q_4_8856)), ((pcy_6107.get() + 0.6) + ((m::sin((((j_6446 as f64) * 6.283185307179586) / 12.0)) * 1.4) * q_4_8856)), &dcl_6442, ((1.0 - q_4_8856) * m::min(1.0, (L_6080.r().d[3].get() * 2.0))));
                    j_6446 = j_6446 + 1;
                }
                i_3_8853 = i_3_8853 + 1;
            }
        }
        spo_6127.set(self.f_smooth01_150_1(L_6080.r().d[3].get(), 0.5, 0.95));;
        if (spo_6127.get() > 0.02) {
            (Arr::<[f64; 3]>::of(vec![[((38 + i64f(m::round(leanC_6123.get()))) as f64), 36.0, 50.0], [94.0, 42.0, 52.0], [111.0, 42.0, 53.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut q_6448: [f64; 3] = b0_; let mut i_6449: i64 = b1_;         let mut l_6450: i64 = 0;
        l_6450 = i64f(m::round(((q_6448[2] - q_6448[1]) * spo_6127.get())));
        self.f_rect_618_7(q_6448[0], q_6448[1], (if (i_6449 != 0) { 1 } else { 2 }), l_6450, &self.f_mix_615(&dcl_6442, &wa_6111.get(), 0.35), f64::NAN);
        j_6446 = 0;;
        'l6: while (j_6446 < l_6450) {
            if (((((j_6446 as f64) - (t_6069.get() * 22.0)) + 9999.0) % 6.0) < 2.5) {
                self.f_px_617_0(q_6448[0], (q_6448[1] + (j_6446 as f64)), [255.0, 255.0, 255.0], f64::NAN);
            }
            j_6446 = j_6446 + 1;
        }
        if (spo_6127.get() > 0.8) {
            self.f_px_617_0((q_6448[0] - 2.0), ((q_6448[2] - 1.0) - ((t_6069.get() * 6.0) % 2.0)), [255.0, 255.0, 255.0], f64::NAN);
            self.f_px_617_0((q_6448[0] + 3.0), ((q_6448[2] - 1.0) - (((t_6069.get() * 5.0) + 1.0) % 2.0)), [255.0, 255.0, 255.0], f64::NAN);
        }
 });
        }
    }

    fn f_rect_618_12(&self, x_4165: f64, y_4166: f64, w_4167: f64, h_4168: f64, c_4169: [f64; 3], a_4170: f64) {
        let mut c_4169 = c_4169;
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_7853: i64 = 0;
        let mut y_2_7854: i64 = 0;
        let mut w_2_7855: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_7853 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_7854 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_7855 = i64f(m::ceil(w_4167));;
        j_4171 = 0;
        'l1: while ((j_4171 as f64) < h_4168) {
            self.f_span_616_1((x_2_7853 as f64), ((x_2_7853 + w_2_7855) as f64), (y_2_7854 + j_4171), c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_vl_620_7(&self, x_4177: f64, y_4178: f64, h_4179: i64, c_4180: [f64; 3], a_4181: f64) {
        self.f_rect_618_6(x_4177, y_4178, 1, h_4179, c_4180, a_4181);
    }

    fn f_anon_933(&self, L_6080: &JC<R<S12>>, spo_6127: &Cell<f64>, t_6069: &Cell<f64>, m2_6103: &JC<Arr<f64>>, leanC_6123: &Cell<f64>, S_6071: &JC<R<S8>>, now_6072: &Cell<i64>, dt_6070: &Cell<f64>) {
        let l_g_DP_5972 = self.g_DP_5972.sl();
        let mut i_6451: i64 = 0;
        let mut q_6452: f64 = f64::NAN;
        let mut x_6453: f64 = f64::NAN;
        let mut y_6454: f64 = f64::NAN;
        let mut a_6455: f64 = f64::NAN;
        let mut i_3_8861: i64 = 0;
        let mut i_4_8862: i64 = 0;
        let mut i_5_8863: i64 = 0;
        let mut q_3_8865: [f64; 4] = <[f64; 4]>::u();
        if ((L_6080.r().d[3].get() > 0.1) && (spo_6127.get() < 0.5)) {
            i_6451 = 0;;
            'l1: while (i_6451 < 3) {
                q_6452 = (((t_6069.get() * 0.7) + ((i_6451 as f64) * 0.36)) % 1.0);;
                x_6453 = vg(&([39.0, 57.0, 52.0]), i_6451);;
                y_6454 = (if (q_6452 < 0.5) { 37.0 } else { (37.0 + (((q_6452 - 0.5) * (q_6452 - 0.5)) * 60.0)) });;
                self.f_rect_618_6(x_6453, y_6454, 1, 2, [255.0, 255.0, 255.0], f64::NAN);
                i_6451 = i_6451 + 1;
            }
        }
        if (L_6080.r().d[15].get() > 0.01) {
            i_3_8861 = 0;;
            'l2: while (i_3_8861 < self.g_PLIST_5981.len()) {
                q_3_8865 = self.g_PLIST_5981.get(i_3_8861);;
                if (q_3_8865[2] < L_6080.r().d[15].get()) {
                    y_6454 = q_3_8865[1];;
                    if (y_6454 > (self.f_ridge_875_0(q_3_8865[0]) + 1.0)) {
                        a_6455 = (l_g_DP_5972.geti(((i64f(m::floor(y_6454)) * 128) + i64f(m::floor(q_3_8865[0])))) as f64);;
                        if ((a_6455 == 3.0) || ((a_6455 == 20.0) && ((i_3_8861 % 2) != 0))) {
                            self.f_rect_618_12(q_3_8865[0], y_6454, q_3_8865[3], q_3_8865[3], [255.0, 255.0, 255.0], f64::NAN);
                            if (a_6455 == 3.0) {
                                self.f_px_617_2((q_3_8865[0] + q_3_8865[3]), (y_6454 + q_3_8865[3]), &self.f_mix_615(&m2_6103.get(), &Arr::of(vec![32.0, 72.0, 88.0]), 0.6), 0.6);
                            }
                        }
                    }
                }
                i_3_8861 = i_3_8861 + 1;
            }
            a_6455 = (i64f(m::round((9.0 * L_6080.r().d[15].get()))) as f64);;
            i_4_8862 = 0;;
            'l3: while ((i_4_8862 as f64) < a_6455) {
                self.f_rect_618_6(((43.0 + ((i_4_8862 as f64) * 1.2)) + leanC_6123.get()), self.f_capTop_876((43.0 + ((i_4_8862 as f64) * 1.2))), 2, 2, (if ((i_4_8862 % 2) != 0) { [255.0, 255.0, 255.0] } else { [228.0, 240.0, 252.0] }), f64::NAN);
                i_4_8862 = i_4_8862 + 1;
            }
            i_5_8863 = 0;;
            'l4: while ((i_5_8863 as f64) < a_6455) {
                self.f_rect_618_4((98 + (i_5_8863 * 2)), (39 + (i_5_8863 % 2)), 2, 2, (if ((i_5_8863 % 2) != 0) { [255.0, 255.0, 255.0] } else { [228.0, 240.0, 252.0] }), f64::NAN);
                i_5_8863 = i_5_8863 + 1;
            }
        }
        { let t0 = S_6071.get(); let t1 = self.f_clamp_2_0((S_6071.r().ic_.get() + (if ((now_6072.get() == 8) && (S_6071.r().ch_.get() > 6.0)) { (dt_6070.get() / 9.0) } else { ((-dt_6070.get()) / 7.0) })), 0, 1); t0.ic_.set(t1); };
        if (S_6071.r().ic_.get() > 0.02) {
            (Arr::<[f64; 3]>::of(vec![[39.0, 37.0, 4.0], [43.0, 37.0, 6.0], [53.0, 37.0, 5.0], [57.0, 37.0, 7.0], [97.0, 44.0, 4.0], [101.0, 53.0, 0.0], [112.0, 44.0, 5.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut q_6456: [f64; 3] = b0_; let mut i_6457: i64 = b1_;         let mut l_6458: i64 = 0;
        l_6458 = i64f(m::round((q_6456[2] * S_6071.r().ic_.get())));
        if (l_6458 < 1) {
            return;
        }
        self.f_rect_618_6(q_6456[0], q_6456[1], (if (l_6458 > 3) { 2 } else { 1 }), 1.max((l_6458 - 2)), [232.0, 248.0, 255.0], f64::NAN);
        self.f_vl_620_7(q_6456[0], q_6456[1], l_6458, [192.0, 228.0, 248.0], f64::NAN);
        a_6455 = (((t_6069.get() * 0.5) + ((i_6457 as f64) * 0.23)) % 1.0);;
        if (a_6455 > 0.5) {
            y_6454 = ((q_6456[1] + (l_6458 as f64)) + (((a_6455 - 0.5) * (a_6455 - 0.5)) * 44.0));;
            if (y_6454 < 53.0) {
                self.f_rect_618_6(q_6456[0], y_6454, 1, 2, [255.0, 255.0, 255.0], f64::NAN);
            }
        }
 });
        }
        if ((L_6080.r().d[2].get() > 0.9) && (now_6072.get() == 9)) {
            S_6071.r().plop_.set(((S_6071.r().plop_.get() + dt_6070.get()) % 11.0));;
            if (S_6071.r().plop_.get() < 0.75) {
                y_6454 = (37.0 + ((S_6071.r().plop_.get() * S_6071.r().plop_.get()) * 30.0));;
                if (y_6454 < 52.0) {
                    self.f_rect_618_10(56, y_6454, 4, 2, [255.0, 255.0, 255.0], f64::NAN);
                    self.f_rect_618_10(57, (y_6454 - 1.0), 2, 1, [255.0, 255.0, 255.0], f64::NAN);
                }
            } else {
                if (S_6071.r().plop_.get() < 1.3) {
                    a_6455 = ((S_6071.r().plop_.get() - 0.75) / 0.55);;
                    Arr::of([-1.0, 1.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut s_6459: f64 = b0_;         self.f_px_617_0((58.0 + (s_6459 * (2.0 + (4.0 * a_6455)))), (51.0 - (((6.0 * a_6455) * (1.0 - a_6455)) * 2.0)), [255.0, 255.0, 255.0], (1.0 - (a_6455 * 0.5)));
 });
                }
            }
        }
    }

    fn f_hl_619_8(&self, x_4172: i64, y_4173: f64, w_4174: i64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_9(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_anon_936(&self, now_6072: &Cell<i64>, L_6080: &JC<R<S12>>, R_6119: &JC<R<S14>>, t_6069: &Cell<f64>, S_6071: &JC<R<S8>>, dt_6070: &Cell<f64>, first_6074: &Cell<bool>, s1_6082: &JC<Arr<f64>>, nd_6077: &Cell<f64>, wi_6090: &Cell<f64>, dx_6116: &Cell<f64>, dy_6117: &Cell<f64>, TW3_6079: &Cell<[f64; 3]>) {
        let l_g_DP_5972 = self.g_DP_5972.sl();
        let mut q_6460: f64 = f64::NAN;
        let mut i_6461: i64 = 0;
        let mut e_6462: R<S26> = <R<S26>>::u();
        let mut j_6463: i64 = 0;
        let mut q_3_8868: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_8869: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_8871: i64 = 0;
        let mut i_4_8872: i64 = 0;
        let mut i_5_8873: i64 = 0;
        let mut e_3_8875: R<S24> = <R<S24>>::u();
        let mut j_3_8877: i64 = 0;
        if ((((((now_6072.get() == 9) || (now_6072.get() == 8)) && ((L_6080.r().d[5].get() + L_6080.r().d[4].get()) > 0.6)) && (R_6119.r().x_.get() > 95.0)) && (R_6119.r().x_.get() < 99.0)) && !tr(R_6119.r().st_.get())) {
            q_6460 = ((t_6069.get() * 0.33) % 1.0);;
            self.f_ell_638_1((85.0 - (5.0 * q_6460)), (48.0 - (4.0 * q_6460)), (1.0 + (2.0 * q_6460)), (0.8 + (1.4 * q_6460)), &Arr::of(vec![255.0, 255.0, 255.0]), (0.7 * (1.0 - q_6460)));
        }
        S_6071.r().lv_.set({ let t0 = S_6071.r().lv_.get(); if t0.some() { t0 } else { Arr::<R<S26>>::of(vec![]) } });;
        S_6071.r().la9_.set(({ let t1 = S_6071.r().la9_.get(); if tr(t1) { t1 } else { 0.0 } } + dt_6070.get()));;
        if (((now_6072.get() == 11) && (L_6080.r().d[7].get() > 0.7)) && (S_6071.r().la9_.get() > 0.55)) {
            S_6071.r().la9_.set(0.0);;
            let _ = S_6071.r().lv_.r().push({ let t2: f64 = 37.0; let t3: f64 = (30.0 + (self.rng.next() * 12.0)); let t4: f64 = self.rng.next(); let t5: f64 = 0.0; R::new(S26 { x_: Cell::new(t2), y_: Cell::new(t3), r_: Cell::new(t4), a_: Cell::new(t5) }) });
        }
        if (first_6074.get() && (now_6072.get() == 11)) {
            i_6461 = 0;;
            'l1: while (i_6461 < 4) {
                let _ = (S_6071.r().lv_.get()).push({ let t6: f64 = ((48 + (i_6461 * 17)) as f64); let t7: f64 = (28.0 + (9.0 * self.f_hsh_622_1((i_6461 * 3)))); let t8: f64 = self.f_hsh_622_1(i_6461); let t9: f64 = (i_6461 as f64); R::new(S26 { x_: Cell::new(t6), y_: Cell::new(t7), r_: Cell::new(t8), a_: Cell::new(t9) }) });
                i_6461 = i_6461 + 1;
            }
        }
        i_3_8871 = (S_6071.r().lv_.r().len() - 1);;
        'l2: while (i_3_8871 >= 0) {
            'c2: {
                e_6462 = S_6071.r().lv_.r().get(i_3_8871);;
                {  let t10 = e_6462.a_.get(); let t11 = (t10 + dt_6070.get()); e_6462.a_.set(t11);  };
                {  let t12 = e_6462.x_.get(); let t13 = (t12 + (dt_6070.get() * (26.0 + (14.0 * m::sin(((e_6462.a_.get() * 2.0) + (e_6462.r_.get() * 6.0))))))); e_6462.x_.set(t13);  };
                {  let t14 = e_6462.y_.get(); let t15 = (t14 + ((dt_6070.get() * 20.0) * m::cos(((e_6462.a_.get() * 3.1) + (e_6462.r_.get() * 9.0))))); e_6462.y_.set(t15);  };
                if (e_6462.y_.get() > 40.0) {
                    e_6462.y_.set(40.0);;
                }
                if (e_6462.y_.get() < 14.0) {
                    e_6462.y_.set(14.0);;
                }
                if (e_6462.x_.get() > 118.0) {
                    let _ = S_6071.r().lv_.r().splice((i_3_8871 as f64), 1.0, vec![]);
                    break 'c2;
                }
                j_6463 = (i64f(m::floor(((e_6462.a_.get() * 5.0) + (e_6462.r_.get() * 3.0)))) % 2);;
                q_3_8868 = self.f_mix_615(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 154.0, 72.0]), Arr::of(vec![168.0, 216.0, 80.0]), Arr::of(vec![240.0, 200.0, 80.0])])).get(i64f(m::floor((e_6462.r_.get() * 3.0)))), &s1_6082.get(), (0.5 * nd_6077.get()));;
                if (l_g_DP_5972.geti((((i32f(e_6462.y_.get()) | i32i(0)) * 128) + (i32f(e_6462.x_.get()) | i32i(0)))) > 7) {
                    break 'c2;
                }
                if (j_6463 != 0) {
                    self.f_hl_619_5((e_6462.x_.get() - 1.0), e_6462.y_.get(), 4, &q_3_8868, f64::NAN);
                    self.f_hl_619_5(e_6462.x_.get(), (e_6462.y_.get() - 1.0), 2, &q_3_8868, f64::NAN);
                } else {
                    self.f_rect_618_7(e_6462.x_.get(), (e_6462.y_.get() - 2.0), 2, 4, &q_3_8868, f64::NAN);
                    self.f_px_617_2((e_6462.x_.get() + 2.0), (e_6462.y_.get() - 1.0), &q_3_8868, f64::NAN);
                }
            }
            i_3_8871 = i_3_8871 - 1;
        }
        if (((now_6072.get() == 2) && (S_6071.r().ch_.get() > 4.0)) && (wi_6090.get() > 0.5)) {
            { let t16 = S_6071.get(); let t17 = t16.sa_.get(); let t18 = (t17 + (dt_6070.get() * (0.5 + (2.6 * self.f_gst_893(58.0, &S_6071))))); t16.sa_.set(t18);  };
            if (S_6071.r().sa_.get() > 1.0) {
                S_6071.r().sa_.set(0.0);;
                let _ = S_6071.r().seeds_.r().push(R::new(S24 { x_: Cell::new((dx_6116.get() + 2.0)), y_: Cell::new(dy_6117.get()), r_: Cell::new(self.rng.next()), a_: Cell::new(0.0) }));
            }
        }
        if (first_6074.get() && (now_6072.get() == 2)) {
            i_4_8872 = 0;;
            'l3: while (i_4_8872 < 6) {
                let _ = (S_6071.r().seeds_.get()).push(R::new(S24 { x_: Cell::new(((64 + (i_4_8872 * 7)) as f64)), y_: Cell::new((28.0 + (5.0 * m::sin(((i_4_8872 * 2) as f64))))), r_: Cell::new(self.f_hsh_622_1(i_4_8872)), a_: Cell::new(1.0) }));
                i_4_8872 = i_4_8872 + 1;
            }
        }
        q_4_8869 = self.f_T3_890(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 168.0]), &Arr::of(vec![224.0, 240.0, 255.0]), &TW3_6079);;
        i_5_8873 = (S_6071.r().seeds_.r().len() - 1);;
        'l4: while (i_5_8873 >= 0) {
            'c4: {
                e_3_8875 = S_6071.r().seeds_.r().get(i_5_8873);;
                {  let t19 = e_3_8875.a_.get(); let t20 = (t19 + dt_6070.get()); e_3_8875.a_.set(t20);  };
                {  let t21 = e_3_8875.x_.get(); let t22 = (t21 + ((dt_6070.get() * (6.0 + ((14.0 * wi_6090.get()) * (0.3 + self.f_gst_893(e_3_8875.x_.get(), &S_6071))))) * (if (e_3_8875.x_.get() > 104.0) { 0.15 } else { 1.0 }))); e_3_8875.x_.set(t22);  };
                {  let t23 = e_3_8875.y_.get(); let t24 = (t23 + (dt_6070.get() * (if (e_3_8875.x_.get() > 104.0) { 7.0 } else { ((-1.6) + (5.0 * m::sin(((e_3_8875.a_.get() * 1.3) + (e_3_8875.r_.get() * 6.0))))) }))); e_3_8875.y_.set(t24);  };
                if (e_3_8875.y_.get() < 16.0) {
                    e_3_8875.y_.set(16.0);;
                }
                if (((e_3_8875.x_.get() > 95.0) && (e_3_8875.y_.get() > self.f_ridge_875_0(e_3_8875.x_.get()))) || (e_3_8875.y_.get() > 50.0)) {
                    let _ = S_6071.r().seeds_.r().splice((i_5_8873 as f64), 1.0, vec![]);
                    break 'c4;
                }
                j_3_8877 = (((i32f(e_3_8875.y_.get()) | i32i(0)) * 128) + (i32f(e_3_8875.x_.get()) | i32i(0)));;
                if ((((l_g_DP_5972.geti(j_3_8877) == 9) || (l_g_DP_5972.geti((j_3_8877 + 2)) == 9)) || (l_g_DP_5972.geti((j_3_8877 - 2)) == 9)) || (l_g_DP_5972.geti((j_3_8877 - (2 * 128))) == 9)) {
                    break 'c4;
                }
                self.f_hl_619_8((i64f(m::round(e_3_8875.x_.get())) - 1), (e_3_8875.y_.get() - 1.0), 3, &q_4_8869, f64::NAN);
                self.f_px_617_2(e_3_8875.x_.get(), (e_3_8875.y_.get() - 2.0), &q_4_8869, f64::NAN);
                self.f_px_617_2(e_3_8875.x_.get(), e_3_8875.y_.get(), &q_4_8869, 0.9);
                self.f_px_617_2(e_3_8875.x_.get(), (e_3_8875.y_.get() + 1.0), &self.f_mix_615(&q_4_8869, &Arr::of(vec![128.0, 96.0, 64.0]), 0.4), f64::NAN);
            }
            i_5_8873 = i_5_8873 - 1;
        }
    }

    fn f_cutTo_645(&self, m_4367: &Ta<f32>) {
        let l_g_SAVE_4019 = self.g_SAVE_4019.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut p_4368: i64 = 0;
        let mut i_4369: i64 = 0;
        let mut a_4370: f64 = f64::NAN;
        p_4368 = 0;
        i_4369 = 0;
        'l1: while (p_4368 < (128 * 64)) {
            'c1: {
                a_4370 = m_4367.get(p_4368);
                if (a_4370 >= 1.0) {
                    break 'c1;
                }
                l_g_fb_5.set(i_4369, ((l_g_SAVE_4019.geti(i_4369) as f64) + (((l_g_fb_5.geti(i_4369) - l_g_SAVE_4019.geti(i_4369)) as f64) * a_4370)));;
                l_g_fb_5.set((i_4369 + 1), ((l_g_SAVE_4019.geti((i_4369 + 1)) as f64) + (((l_g_fb_5.geti((i_4369 + 1)) - l_g_SAVE_4019.geti((i_4369 + 1))) as f64) * a_4370)));;
                l_g_fb_5.set((i_4369 + 2), ((l_g_SAVE_4019.geti((i_4369 + 2)) as f64) + (((l_g_fb_5.geti((i_4369 + 2)) - l_g_SAVE_4019.geti((i_4369 + 2))) as f64) * a_4370)));;
            }
            p_4368 = p_4368 + 1; i_4369 = (i_4369 + 3);;
        }
    }

    fn f_anon_937(&self, fo_6126: &Cell<f64>, s2_6083: &JC<Arr<f64>>, s3_6084: &JC<Arr<f64>>, nF_6078: &Cell<f64>, t_6069: &Cell<f64>, TW3_6079: &Cell<[f64; 3]>, can_6092: &Cell<f64>) {
        let l_g_COND_5975 = self.g_COND_5975.sl();
        let l_g_WIPE_5974 = self.g_WIPE_5974.sl();
        let mut co_6464: Arr<f64> = <Arr<f64>>::u();
        let mut y_6465: i64 = 0;
        let mut x_6466: i64 = 0;
        let mut p_6467: i64 = 0;
        let mut i_6468: i64 = 0;
        let mut q_6469: [f64; 4] = <[f64; 4]>::u();
        let mut eg_6470: Arr<f64> = <Arr<f64>>::u();
        let mut egl_6471: Arr<f64> = <Arr<f64>>::u();
        let mut a_6472: f64 = f64::NAN;
        let mut y_2_8879: f64 = f64::NAN;
        let mut x_3_8882: f64 = f64::NAN;
        let mut x_4_8883: f64 = f64::NAN;
        let mut i_3_8886: i64 = 0;
        if (fo_6126.get() > 0.01) {
            co_6464 = self.f_mix_615(&self.f_mix_615(&s2_6083.get(), &s3_6084.get(), 0.4), &Arr::of(vec![255.0, 255.0, 255.0]), (0.3 * (1.0 - nF_6078.get())));;
            y_6465 = 8;;
            'l1: while (y_6465 < 55) {
                x_6466 = 36;; p_6467 = ((y_6465 * 128) + x_6466);;
                'l2: while (x_6466 < 119) {
                    self.f_span_616_2((x_6466 as f64), ((x_6466 + 1) as f64), y_6465, &co_6464, ((((fo_6126.get() * l_g_COND_5975.get(p_6467)) * 0.8) * (1.0 - l_g_WIPE_5974.get(p_6467))) * (if (y_6465 > 48) { (((55 - y_6465) as f64) / 7.0) } else { 1.0 })));
                    x_6466 = x_6466 + 1; p_6467 = p_6467 + 1;
                }
                y_6465 = y_6465 + 1;
            }
            i_6468 = 0;;
            'l3: while (i_6468 < self.g_RUNS9_5976.len()) {
                q_6469 = self.g_RUNS9_5976.get(i_6468);;
                y_2_8879 = self.f_runY_925(q_6469, &t_6069);;
                if ((y_2_8879 > 10.0) && (y_2_8879 < 53.0)) {
                    x_3_8882 = self.f_runX_926(q_6469, y_2_8879);;
                    self.f_ell_638_1((x_3_8882 + 0.5), y_2_8879, (q_6469[3] * 0.7), 1.8, &self.f_mix_615(&co_6464, &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), (0.8 * fo_6126.get()));
                }
                i_6468 = i_6468 + 1;
            }
        }
        self.f_cutTo_645(&self.g_JAR_4060);
        eg_6470 = self.f_mix_615(&self.f_T3_890(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 224.0, 160.0]), &Arr::of(vec![144.0, 184.0, 232.0]), &TW3_6079), &s3_6084.get(), 0.3);; egl_6471 = self.f_mix_615(&eg_6470, &Arr::of(vec![255.0, 192.0, 104.0]), (can_6092.get() * 0.7));;
        i_3_8886 = 0;;
        'l4: while (i_3_8886 < self.g_JARE_4061.len()) {
            x_4_8883 = self.g_JARE_4061.get(i_3_8886);;
            self.f_px_617_2(x_4_8883, self.g_JARE_4061.get((i_3_8886 + 1)), &(if (x_4_8883 < 60.0) { self.f_mix_615(&egl_6471, &eg_6470, self.f_clamp_2_0(((x_4_8883 - 40.0) / 20.0), 0, 1)) } else { eg_6470.clone() }), (self.g_JARE_4061.get((i_3_8886 + 2)) * (0.75 - (0.12 * TW3_6079.get()[2]))));
            i_3_8886 = (i_3_8886 + 3);;
        }
        a_6472 = ((self.f_T3_890(&Arr::of(vec![192.0, 192.0, 192.0]), &Arr::of(vec![128.0, 128.0, 128.0]), &Arr::of(vec![96.0, 96.0, 96.0]), &TW3_6079)).get(0) / 255.0);;
        self.f_cap_639(42.5, 26.0, 42.5, 38.0, 2.0, &self.f_mix_615(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 208.0, 144.0]), (can_6092.get() * 0.8)), (a_6472 * (1.0 + (0.4 * can_6092.get()))));
        self.f_px_617_3(42, 42, [255.0, 255.0, 255.0], (a_6472 * 0.7));
        self.f_vl_620_3(112, 24, 9, [255.0, 255.0, 255.0], (a_6472 * 0.55));
    }

    fn f_anon_885(&self, c_6067: &R<S9>, o_6068: &R<S0>) {
        let t_6069 = Cell::new(f64::NAN);
        let dt_6070 = Cell::new(f64::NAN);
        let S_6071 = JC::new(<R<S8>>::u());
        let now_6072 = Cell::new(0);
        let ph_6073 = Cell::new(0);
        let first_6074 = Cell::new(false);
        let act_6075 = JC::new(<Arr<f64>>::u());
        let sum_6076 = Cell::new(f64::NAN);
        let nd_6077 = Cell::new(f64::NAN);
        let nF_6078 = Cell::new(f64::NAN);
        let TW3_6079 = Cell::new(<[f64; 3]>::u());
        let L_6080 = JC::new(<R<S12>>::u());
        let w_6081 = JC::new(<Arr<f64>>::u());
        let s1_6082 = JC::new(<Arr<f64>>::u());
        let s2_6083 = JC::new(<Arr<f64>>::u());
        let s3_6084 = JC::new(<Arr<f64>>::u());
        let wal_6085 = JC::new(<Arr<f64>>::u());
        let amb_6086 = JC::new(<Arr<f64>>::u());
        let sun_6087 = JC::new(<Arr<f64>>::u());
        let ss_6088 = Cell::new(f64::NAN);
        let orb_6089 = Cell::new(f64::NAN);
        let wi_6090 = Cell::new(f64::NAN);
        let cs_6091 = Cell::new(f64::NAN);
        let can_6092 = Cell::new(f64::NAN);
        let fl_6094 = Cell::new(f64::NAN);
        let ctop_6095 = JC::new(<Arr<f64>>::u());
        let cbot_6096 = JC::new(<Arr<f64>>::u());
        let cmid_6097 = JC::new(<Arr<f64>>::u());
        let sil_6098 = JC::new(<Arr<f64>>::u());
        let plan_6099 = JC::new(<Arr<Sym>>::u());
        let ug_6101 = Cell::new(f64::NAN);
        let m1_6102 = JC::new(<Arr<f64>>::u());
        let m2_6103 = JC::new(<Arr<f64>>::u());
        let wh_6104 = JC::new(<Arr<f64>>::u());
        let fL_6105 = Cell::new(f64::NAN);
        let pcx_6106 = Cell::new(f64::NAN);
        let pcy_6107 = Cell::new(f64::NAN);
        let prx_6108 = Cell::new(f64::NAN);
        let pry_6109 = Cell::new(f64::NAN);
        let WF_6110 = Cell::new(f64::NAN);
        let wa_6111 = JC::new(<Arr<f64>>::u());
        let wb_6112 = JC::new(<Arr<f64>>::u());
        let ice_6113 = Cell::new(f64::NAN);
        let tip_6114 = Cell::new(<[f64; 2]>::u());
        let mu_6115 = Cell::new(f64::NAN);
        let dx_6116 = Cell::new(f64::NAN);
        let dy_6117 = Cell::new(f64::NAN);
        let N_6118 = JC::new(<R<S13>>::u());
        let R_6119 = JC::new(<R<S14>>::u());
        let F_6120 = JC::new(<R<S15>>::u());
        let K_6121 = JC::new(<R<S16>>::u());
        let cx9_6122 = Cell::new(f64::NAN);
        let leanC_6123 = Cell::new(f64::NAN);
        let mut pdx_6124: f64 = f64::NAN;
        let mut pdy_6125: f64 = f64::NAN;
        let fo_6126 = Cell::new(f64::NAN);
        let spo_6127 = Cell::new(f64::NAN);
        let mut a_6128: i64 = 0;
        let mut bln_6129: bool = false;
        let mut q_6131: R<S17> = <R<S17>>::u();
        let mut jb_6144: [f64; 4] = <[f64; 4]>::u();
        let mut q_2_8659: [f64; 3] = <[f64; 3]>::u();
        self.f_anon_886(&c_6067, &o_6068, &t_6069, &dt_6070, &S_6071, &now_6072, &ph_6073, &first_6074, &act_6075, &sum_6076, &nd_6077, &nF_6078, &TW3_6079, &L_6080);
        self.f_anon_892(&w_6081, &S_6071, &s1_6082, &act_6075, &sum_6076, &TW3_6079, &s2_6083, &s3_6084, &wal_6085, &amb_6086, &sun_6087, &ss_6088, &orb_6089, &wi_6090, &L_6080, &cs_6091, &ph_6073, &dt_6070, &can_6092, &t_6069, &fl_6094, &now_6072, &nF_6078, &nd_6077, &ctop_6095, &cbot_6096, &cmid_6097);
        self.f_anon_894(&s3_6084, &TW3_6079, &s2_6083, &w_6081, &L_6080, &t_6069, &wi_6090, &wal_6085, &S_6071, &sil_6098);
        self.f_anon_895(&sil_6098, &TW3_6079, &can_6092, &wal_6085, &t_6069, &amb_6086, &L_6080);
        self.f_anon_897(&S_6071, &dt_6070, &now_6072, &ph_6073, &nd_6077, &plan_6099, &t_6069, &wi_6090, &L_6080, &ug_6101);
        self.f_anon_901(&wi_6090, &S_6071, &L_6080, &m1_6102, &act_6075, &sum_6076, &TW3_6079, &m2_6103, &wh_6104, &first_6074, &now_6072, &ph_6073, &dt_6070, &t_6069, &fL_6105, &pcx_6106, &pcy_6107, &prx_6108, &pry_6109, &WF_6110, &wa_6111, &s2_6083, &s3_6084, &wb_6112, &fl_6094, &ice_6113);
        self.f_anon_902(&orb_6089, &nd_6077, &nF_6078, &pcy_6107, &pry_6109, &t_6069, &ice_6113, &L_6080, &S_6071, &dt_6070, &tip_6114, &ug_6101, &wi_6090, &mu_6115, &TW3_6079, &dx_6116, &dy_6117, &c_6067);
        self.f_anon_906(&N_6118, &S_6071, &R_6119, &F_6120, &K_6121, &plan_6099, &dt_6070, &fL_6105, &t_6069);
        self.f_anon_907(&cx9_6122, &t_6069, &plan_6099, &R_6119, &dt_6070, &fL_6105, &S_6071, &L_6080);
        pdy_6125 = ((pcy_6107.get() + 1.0) - (0.6 * fL_6105.get()));
        pdx_6124 = ((68.0 + (8.0 * fL_6105.get())) + (m::sin((t_6069.get() * 0.3)) * 0.6));
        self.f_anon_909(&leanC_6123, &wi_6090, &S_6071, &plan_6099, &F_6120, &dt_6070, &fL_6105, &pcy_6107, &t_6069, &tip_6114, pdx_6124, pdy_6125);
        self.f_anon_911(&F_6120, &dt_6070, &plan_6099, &now_6072, &t_6069, &K_6121, &R_6119, &S_6071);
        self.f_anon_918(pdx_6124, pdy_6125, &wh_6104, &L_6080, &F_6120, &leanC_6123, &tip_6114, &fL_6105, &pcy_6107, &t_6069, &S_6071, &K_6121, &R_6119, &plan_6099, &m1_6102, &wa_6111, &WF_6110, &wb_6112);
        self.f_anon_920(&S_6071, &fL_6105, &t_6069, &N_6118, &L_6080, &wh_6104, &leanC_6123);
        self.f_anon_923(&L_6080, &wh_6104, &amb_6086, &sun_6087, &ss_6088, &nd_6077, &mu_6115, &t_6069, &w_6081, &fl_6094, &can_6092, &cx9_6122);
        if (F_6120.r().ey_.get() > 0.0) {
            a_6128 = i64f(m::round((7.0 * (1.0 - F_6120.r().ey_.get()))));;
            bln_6129 = ((t_6069.get() % 4.7) < 0.16);
            jb_6144 = self.f_box_628_1((104 - 6), (48 - 4), 12, 9);
            q_6131 = self.f_lcf_912(&self.g_PFC_5999, &TW3_6079);;
            if bln_6129 {
                q_6131.d[0].set(q_6131.d[1].get());;
                {  let t0 = {  let t1 = q_6131.d[4].get(); q_6131.d[3].set(t1); t1 }; q_6131.d[2].set(t0); };
            }
            self.f_sp2_881_4(&self.g_FACE_5998, &q_6131, (104.0 + 0.5), ((48 + 4) + a_6128), 1);
            self.f_unbox_629(jb_6144);
            if ((a_6128 < 1) && (L_6080.r().d[2].get() < 0.4)) {
                q_2_8659 = (self.f_lcf_912(&{ let t2: Arr<f64> = self.f_C_1(&Arr::of(vec![255.0, 168.0, 72.0])); R::new(S39 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(t2)], x: Default::default(), ord: Ord_::of(vec![Sym(113)]) }) }, &TW3_6079)).d[5].get();;
                self.f_hl_619_2((104 - 5), (48 + 4), 2, q_2_8659, f64::NAN);
                self.f_hl_619_2((104 + 4), (48 + 4), 2, q_2_8659, f64::NAN);
            }
        }
        self.f_anon_927(&L_6080, &t_6069, &fo_6126, &s2_6083, &s3_6084, &nF_6078, &nd_6077, &cs_6091, &cx9_6122, &ctop_6095, &cmid_6097, &cbot_6096, &TW3_6079);
        self.f_anon_928(&L_6080, &s1_6082, &TW3_6079, &s2_6083, &t_6069, &fl_6094, &S_6071, &first_6074, &dt_6070, &wi_6090, &leanC_6123, &R_6119);
        self.f_anon_931(&s3_6084, &S_6071, &L_6080, &wi_6090, &dt_6070, &pcy_6107, &t_6069, &pcx_6106, &prx_6108, &spo_6127, &leanC_6123, &wa_6111);
        self.f_anon_933(&L_6080, &spo_6127, &t_6069, &m2_6103, &leanC_6123, &S_6071, &now_6072, &dt_6070);
        self.f_anon_936(&now_6072, &L_6080, &R_6119, &t_6069, &S_6071, &dt_6070, &first_6074, &s1_6082, &nd_6077, &wi_6090, &dx_6116, &dy_6117, &TW3_6079);
        self.f_anon_937(&fo_6126, &s2_6083, &s3_6084, &nF_6078, &t_6069, &TW3_6079, &can_6092);
    }

    fn f___frame_943(&self, op_6482: f64, t_6483: f64, dt_6484: f64, tod_6485: Sym, wx_6486: Sym, wind_6487: f64, page_6488: Sym, haze_6489: f64, lights_6490: bool, k_6491: f64, tt_6492: f64, p_6493: f64) {
        let mut o_6494: R<S0> = <R<S0>>::u();
        let mut a_6495: R<S1> = <R<S1>>::u();
        let mut q_6496: R<S2> = <R<S2>>::u();
        let mut q_2_8889: R<S2> = <R<S2>>::u();
        let mut q_4_8891: R<S2> = <R<S2>>::u();
        let mut a_2_8892: R<S1> = <R<S1>>::u();
        let mut a_3_8893: R<S1> = <R<S1>>::u();
        let mut a_4_8894: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_942();
        }
        if (op_6482 == 9.0) {
            self.f_anon_611();
            self.g___c_311.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), terr_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6494 = R::new(S0 { tod_: Cell::new(tod_6485), wx_: Cell::new(wx_6486), wind_: Cell::new(wind_6487), haze_: Cell::new(haze_6489), lights_: Cell::new(lights_6490), future_: Cell::new(wx_6486), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6488) });
        self.g___c_311.t_.set(t_6483);;
        self.g___c_311.dt_.set(dt_6484);;
        if (op_6482 == 1.0) {
            q_6496 = self.f_evCtx_154(&o_6494, &self.g___c_311);;
            a_6495 = R::new(S1 { d_: JC::new(self.g___evd_315.getf(k_6491)), t0_: Cell::new(t_6483), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6492), skip_: Cell::new(false) });;
            self.g___c_311.st_.r().ev_.r().act_.set(a_6495.clone());;
            if (a_6495.d_.r().start_.get()).some() {
                self.call2((a_6495.d_.r().start_.get()), &a_6495.clone(), &q_6496.clone(), &self.g___c_311.clone());
            }
            self.g___skip_313.set(a_6495.skip_.get());;
            self.g___dur_314.set(a_6495.dur_.get());;
            if a_6495.skip_.get() {
                self.g___c_311.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6482 == 2.0) {
            a_2_8892 = self.g___c_311.st_.r().ev_.r().act_.get();;
            if a_2_8892.clone().some() {
                a_2_8892.tt_.set(tt_6492);;
                a_2_8892.p_.set(p_6493);;
                if (a_2_8892.d_.r().draw_.get()).some() {
                    q_2_8889 = self.f_evCtx_154(&o_6494, &self.g___c_311);;
                    self.f_setClip_18(0, 0, 95, 64.0);
                    self.call3((a_2_8892.d_.r().draw_.get()), &a_2_8892.clone(), &q_2_8889.clone(), &self.g___c_311.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6482 == 3.0) {
            a_3_8893 = self.g___c_311.st_.r().ev_.r().act_.get();;
            if a_3_8893.clone().some() {
                self.g___c_311.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_8893.d_.r().end_.get()).some() {
                    q_4_8891 = self.f_evCtx_154(&o_6494, &self.g___c_311);;
                    self.call4((a_3_8893.d_.r().end_.get()), &a_3_8893.clone(), &q_4_8891.clone(), &self.g___c_311.clone());
                }
            }
            return;
        }
        a_4_8894 = self.g___c_311.st_.r().ev_.r().act_.get();;
        if a_4_8894.clone().some() {
            a_4_8894.tt_.set(tt_6492);;
            a_4_8894.p_.set(p_6493);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_885(&self.g___c_311, &o_6494);
        self.f_noClip_19();
    }

    fn f_anon_878(&self) {
        let l_g_GN_5968 = self.g_GN_5968.sl();
        let l_g_CM_5969 = self.g_CM_5969.sl();
        let l_g_BM_5970 = self.g_BM_5970.sl();
        let l_g_MM_5971 = self.g_MM_5971.sl();
        let l_g_COND_5975 = self.g_COND_5975.sl();
        let mut x_6008: i64 = 0;
        let mut y_6009: i64 = 0;
        let mut i_6010: i64 = 0;
        let mut r_6011: i64 = 0;
        let mut d_6012: i64 = 0;
        let mut s_6013: f64 = f64::NAN;
        let mut q_6014: i64 = 0;
        let mut dm_6015: f64 = f64::NAN;
        let mut x_2_8623: i64 = 0;
        let mut y_3_8626: i64 = 0;
        x_6008 = 36;;
        'l1: while (x_6008 < 119) {
            r_6011 = i64f(m::floor((self.f_ridge_875_0((x_6008 as f64)) + (if (self.f_hsh_622_1((i32i(x_6008) >> (1 & 31))) > 0.5) { 0.4 } else { 0.0 }))));
            y_6009 = r_6011;;
            'l2: while (y_6009 < 62) {
                d_6012 = (y_6009 - r_6011);
                s_6013 = (55.0 + (0.8 * m::sin(((x_6008 as f64) * 0.3))));
                q_6014 = (if (d_6012 < 1) { 0 } else { (if ((d_6012 as f64) < (4.0 + m::sin(((x_6008 as f64) * 0.2)))) { 1 } else { (if ((y_6009 as f64) < s_6013) { (if ((y_6009 as f64) > (s_6013 - 3.0)) { 3 } else { 2 }) } else { (if (y_6009 < 58) { 4 } else { 5 }) }) }) });
                let _ = { let t0 = self.g_GR_5967.clone(); t0.push(((((y_6009 * 128) + x_6008) * 3) as f64)); t0.push((q_6014 as f64)); t0.len() };
                y_6009 = y_6009 + 1;
            }
            x_6008 = x_6008 + 1;
        }
        y_3_8626 = 0;;
        'l3: while (y_3_8626 < 64) {
            x_2_8623 = 0;;
            'l4: while (x_2_8623 < 128) {
                i_6010 = ((y_3_8626 * 128) + x_2_8623);;
                { let t1 = i_6010; let t2 = self.f_clamp_2_1((((0.5 + (0.28 * m::sin(((((x_2_8623 as f64) * 0.23) + ((y_3_8626 as f64) * 0.31)) + 1.0)))) + (0.22 * m::sin((((x_2_8623 as f64) * 0.11) - ((y_3_8626 as f64) * 0.5))))) + (0.12 * m::sin((((x_2_8623 as f64) * 0.7) + ((y_3_8626 as f64) * 0.2))))), 0.02, 0.98); l_g_GN_5968.set(t1, t2); };
                l_g_CM_5969.set(i_6010, (1.0 / ((1.0 + m::sq((((x_2_8623 - 20) as f64) / 26.0))) + m::sq((((y_3_8626 - 45) as f64) / 26.0)))));;
                l_g_BM_5970.set(i_6010, (if (y_3_8626 < 40) { 0.0 } else { m::exp((-(m::sq((((x_2_8623 - 74) as f64) / (9.0 + (((y_3_8626 - 40) as f64) * 1.7))))))) }));;
                dm_6015 = (m::sq((((x_2_8623 - 100) as f64) / 15.0)) + m::sq((((y_3_8626 - 30) as f64) / 13.0)));
                l_g_MM_5971.set(i_6010, m::exp((-dm_6015)));;
                l_g_COND_5975.set(i_6010, (0.58 + (0.24 * l_g_GN_5968.get(i_6010))));;
                x_2_8623 = x_2_8623 + 1;
            }
            y_3_8626 = y_3_8626 + 1;
        }
    }

    fn f_anon_877(&self) {
        self.f_anon_878();
    }

    fn call0(&self, f_: u16) {
        match f_ {
            877 => { self.f_anon_877(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_880(&self) -> Ta<f64> {
        let mut o_6016: Arr<f64> = <Arr<f64>>::u();
        let mut x_6017: i64 = 0;
        let mut y_6018: i64 = 0;
        let mut a_6019: f64 = f64::NAN;
        let mut a_2_8633: f64 = f64::NAN;
        o_6016 = Arr::<f64>::of(vec![]);
        y_6018 = 14;;
        'l1: while (y_6018 < 64) {
            x_6017 = 0;;
            'l2: while (x_6017 < 52) {
                a_6019 = (1.0 - (((((x_6017 - 15) * (x_6017 - 15)) as f64) / 1150.0) + ((((y_6018 - 43) * (y_6018 - 43)) as f64) / ((if (y_6018 < 43) { 780 } else { 1000 }) as f64))));;
                if (a_6019 > 0.0) {
                    a_2_8633 = (((a_6019 * a_6019) * (if (y_6018 > 53) { 0.62 } else { 0.5 })) * (0.35 + (0.65 * self.f_smooth01_150_4(y_6018, 14, 34))));;
                    if ((x_6017 > 27) && (y_6018 < 52)) {
                        a_2_8633 = (a_2_8633 * 0.25);;
                    }
                    if (a_2_8633 > 0.004) {
                        let _ = { let t0 = o_6016.clone(); t0.push(((((y_6018 * 128) + x_6017) * 3) as f64)); t0.push(a_2_8633); t0.len() };
                    }
                }
                x_6017 = x_6017 + 1;
            }
            y_6018 = y_6018 + 1;
        }
        return Ta::<f64>::from(&o_6016);
    }

    fn f_anon_879(&self) {
        self.g_GLOW9_5977.set(self.f_anon_880());;
    }

    fn call1(&self, f_: u16) {
        match f_ {
            879 => { self.f_anon_879(); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn call3(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn call4(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
