// Converted from the JS world "greenhouse" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("greenhouse.bin");
static BLOBS: [&[u8]; 14] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("meteor", 900.0, 3.0).night().ok(|q| (q.night && q.clear)),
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
    ghse_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), ghse_: Ld::ld(r) } } }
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
    q_: JC<NMap<Arr<f64>>>,
    cl_: JC<Arr<R<S23>>>,
    c_: Cell<f64>,
    age_: Cell<f64>,
    gu_: Cell<f64>,
    gi_: Cell<f64>,
    sd_: Cell<f64>,
    dr_: Cell<f64>,
    hl_: JC<Arr<R<S24>>>,
    ht_: Cell<f64>,
    sc_: JC<Ta<f32>>,
    rg_: JC<Arr<R<S25>>>,
    ri_: Cell<f64>,
    rt_: Cell<f64>,
    fr_: Cell<f64>,
    fk_: Cell<f64>,
    lk_: Cell<f64>,
    ln_: Cell<f64>,
    pw_: Cell<f64>,
    dz_: JC<Arr<R<S25>>>,
    pt_: JC<Arr<R<S25>>>,
    od_: Cell<f64>,
    ow_: Cell<f64>,
    pg_: Cell<Sym>,
    L_: JC<Arr<Arr<f64>>>,
    sfr_: JC<R<S16>>,
    stw_: Cell<f64>,
    dfa_: Cell<f64>,
    pp_: JC<Arr<R<S25>>>,
    p1_: JC<Arr<R<S25>>>,
    sb_: JC<Arr<f64>>,
    gd_: JC<Arr<R<S25>>>,
    ls_: JC<NMap<f64>>,
    hj_: Cell<f64>,
    ear_: JC<R<S26>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { q_: Ld::ld(r), cl_: Ld::ld(r), c_: Ld::ld(r), age_: Ld::ld(r), gu_: Ld::ld(r), gi_: Ld::ld(r), sd_: Ld::ld(r), dr_: Ld::ld(r), hl_: Ld::ld(r), ht_: Ld::ld(r), sc_: Ld::ld(r), rg_: Ld::ld(r), ri_: Ld::ld(r), rt_: Ld::ld(r), fr_: Ld::ld(r), fk_: Ld::ld(r), lk_: Ld::ld(r), ln_: Ld::ld(r), pw_: Ld::ld(r), dz_: Ld::ld(r), pt_: Ld::ld(r), od_: Ld::ld(r), ow_: Ld::ld(r), pg_: Ld::ld(r), L_: Ld::ld(r), sfr_: Ld::ld(r), stw_: Ld::ld(r), dfa_: Ld::ld(r), pp_: Ld::ld(r), p1_: Ld::ld(r), sb_: Ld::ld(r), gd_: Ld::ld(r), ls_: Ld::ld(r), hj_: Ld::ld(r), ear_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S46>>,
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
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S13 {
    ip_: JC<Arr<f64>>,
    ir_: JC<Arr<f64>>,
    sd_: JC<Arr<f64>>,
    pos_: JC<Arr<f64>>,
    ln_: JC<Ta<f32>>,
    pn_: JC<Ta<f32>>,
    nz_: JC<Arr<Arr<f64>>>,
    rv_: JC<Arr<f64>>,
    rp_: JC<Arr<f64>>,
    wall_: JC<Ta<u8>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { ip_: Ld::ld(r), ir_: Ld::ld(r), sd_: Ld::ld(r), pos_: Ld::ld(r), ln_: Ld::ld(r), pn_: Ld::ld(r), nz_: Ld::ld(r), rv_: Ld::ld(r), rp_: Ld::ld(r), wall_: Ld::ld(r) } } }
pub struct S14 {
    p_: JC<Arr<f64>>,
    c_: JC<Arr<f64>>,
    fl_: JC<Ta<u8>>,
    lv_: JC<Arr<f64>>,
    sa_: JC<Arr<f64>>,
    sb_: JC<Arr<f64>>,
    m_: JC<Ta<u8>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { p_: Ld::ld(r), c_: Ld::ld(r), fl_: Ld::ld(r), lv_: Ld::ld(r), sa_: Ld::ld(r), sb_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S15 {
    /// sr sl wn su sh sk sn fg pu vt fd
    d: [Cell<f64>; 11],
    x: Extra<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 11] = [Sym(183), Sym(184), Sym(189), Sym(190), Sym(192), Sym(191), Sym(185), Sym(188), Sym(186), Sym(193), Sym(187)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 183 => Some(0), 184 => Some(1), 189 => Some(2), 190 => Some(3), 192 => Some(4), 191 => Some(5), 185 => Some(6), 188 => Some(7), 186 => Some(8), 193 => Some(9), 187 => Some(10), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> f64 { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S16 {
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
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S17 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S8>>,
    R_: JC<FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + 'static>>,
    g_: JC<R<S15>>,
    du_: Cell<f64>,
    ni_: Cell<f64>,
    dy_: Cell<f64>,
    wi_: Cell<f64>,
    gi_: Cell<f64>,
    gust_: Cell<f64>,
    first_: Cell<bool>,
    A0_: JC<Arr<f64>>,
    A1_: JC<Arr<f64>>,
    A2_: JC<Arr<f64>>,
    page_: Cell<Sym>,
    tn_: Cell<f64>,
    lamp_: Cell<f64>,
    stv_: Cell<f64>,
    aD_: Cell<f64>,
    aW_: Cell<f64>,
    wa_: JC<Arr<f64>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), R_: Ld::ld(r), g_: Ld::ld(r), du_: Ld::ld(r), ni_: Ld::ld(r), dy_: Ld::ld(r), wi_: Ld::ld(r), gi_: Ld::ld(r), gust_: Ld::ld(r), first_: Ld::ld(r), A0_: Ld::ld(r), A1_: Ld::ld(r), A2_: Ld::ld(r), page_: Ld::ld(r), tn_: Ld::ld(r), lamp_: Ld::ld(r), stv_: Ld::ld(r), aD_: Ld::ld(r), aW_: Ld::ld(r), wa_: Ld::ld(r) } } }
pub struct S18 {
    a_: JC<Ta<u8>>,
    f_: JC<Ta<f32>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { a_: Ld::ld(r), f_: Ld::ld(r) } } }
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
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
    _5_: Cell<f64>,
    _6_: JC<Arr<f64>>,
    _7_: JC<Arr<f64>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r), _5_: Ld::ld(r), _6_: Ld::ld(r), _7_: Ld::ld(r) } } }
pub struct S23 {
    x_: Cell<f64>,
    s_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S24 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    g_: Cell<f64>,
    a_: Cell<f64>,
    r_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), g_: Ld::ld(r), a_: Ld::ld(r), r_: Ld::ld(r) } } }
pub struct S25 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    r_: Cell<f64>,
    s_: Cell<f64>,
    a_: Cell<f64>,
    w_: Cell<f64>,
    g_: Cell<f64>,
    v_: Cell<f64>,
    sp_: Cell<f64>,
    sx_: Cell<f64>,
    p_: Cell<f64>,
    k_: Cell<f64>,
    z_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { x_: Ld::ld(r), y_: Ld::ld(r), r_: Ld::ld(r), s_: Ld::ld(r), a_: Ld::ld(r), w_: Ld::ld(r), g_: Ld::ld(r), v_: Ld::ld(r), sp_: Ld::ld(r), sx_: Ld::ld(r), p_: Ld::ld(r), k_: Ld::ld(r), z_: Ld::ld(r) } } }
pub struct S26 {
    w_: Cell<f64>,
    th_: Cell<f64>,
    v_: Cell<f64>,
    tip_: Cell<f64>,
    d_: Cell<f64>,
    p_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { w_: Ld::ld(r), th_: Ld::ld(r), v_: Ld::ld(r), tip_: Ld::ld(r), d_: Ld::ld(r), p_: Ld::ld(r) } } }
pub struct S27 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<Sym>; 12],
    x: Extra<Sym>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S27: [Sym; 12] = [Sym(136), Sym(292), Sym(293), Sym(294), Sym(295), Sym(133), Sym(296), Sym(297), Sym(298), Sym(135), Sym(299), Sym(134)];
#[inline] fn K_S27_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 292 => Some(1), 293 => Some(2), 294 => Some(3), 295 => Some(4), 133 => Some(5), 296 => Some(6), 297 => Some(7), 298 => Some(8), 135 => Some(9), 299 => Some(10), 134 => Some(11), _ => None } }
impl S27 {
    fn dg(&self, k: Sym) -> Sym { match K_S27_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S27_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S28 {
    /// C0 C1 C2 P0 P1 P2 W0 W1 W2 O0 O1 O2 F0 F1 F2 R0 R1 R2 D0 D1 D2 H0 H1 H2 E0 E1 E2 N0 N1 N2 G0 G1 G2 S0 S1 S2
    d: [JC<Arr<f64>>; 36],
    x: Extra<Arr<f64>>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S28: [Sym; 36] = [Sym(300), Sym(172), Sym(174), Sym(301), Sym(302), Sym(303), Sym(304), Sym(305), Sym(306), Sym(307), Sym(308), Sym(309), Sym(310), Sym(311), Sym(312), Sym(313), Sym(314), Sym(315), Sym(316), Sym(178), Sym(180), Sym(317), Sym(318), Sym(319), Sym(320), Sym(321), Sym(322), Sym(323), Sym(324), Sym(325), Sym(326), Sym(327), Sym(328), Sym(329), Sym(330), Sym(331)];
#[inline] fn K_S28_(k: Sym) -> Option<usize> { match k.0 { 300 => Some(0), 172 => Some(1), 174 => Some(2), 301 => Some(3), 302 => Some(4), 303 => Some(5), 304 => Some(6), 305 => Some(7), 306 => Some(8), 307 => Some(9), 308 => Some(10), 309 => Some(11), 310 => Some(12), 311 => Some(13), 312 => Some(14), 313 => Some(15), 314 => Some(16), 315 => Some(17), 316 => Some(18), 178 => Some(19), 180 => Some(20), 317 => Some(21), 318 => Some(22), 319 => Some(23), 320 => Some(24), 321 => Some(25), 322 => Some(26), 323 => Some(27), 324 => Some(28), 325 => Some(29), 326 => Some(30), 327 => Some(31), 328 => Some(32), 329 => Some(33), 330 => Some(34), 331 => Some(35), _ => None } }
impl S28 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S28_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S28_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S29 {
    /// C P W O F R D H E N G S
    d: [JC<Arr<f64>>; 12],
    x: Extra<Arr<f64>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S29: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S29_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S29 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S29_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S29_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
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
    /// 1 2 3
    d: [JC<Arr<f64>>; 3],
    x: Extra<Arr<f64>>,
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S33: [Sym; 3] = [Sym(51), Sym(52), Sym(53)];
#[inline] fn K_S33_(k: Sym) -> Option<usize> { match k.0 { 51 => Some(0), 52 => Some(1), 53 => Some(2), _ => None } }
impl S33 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S33_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S33_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S34 {
    /// 1 2 3
    d: [JC<Arr<f64>>; 3],
    x: Extra<Arr<f64>>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S34: [Sym; 3] = [Sym(51), Sym(52), Sym(53)];
#[inline] fn K_S34_(k: Sym) -> Option<usize> { match k.0 { 51 => Some(0), 52 => Some(1), 53 => Some(2), _ => None } }
impl S34 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S34_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S34_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S35 {
    /// W P C S H
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S35: [Sym; 5] = [Sym(89), Sym(82), Sym(69), Sym(85), Sym(74)];
#[inline] fn K_S35_(k: Sym) -> Option<usize> { match k.0 { 89 => Some(0), 82 => Some(1), 69 => Some(2), 85 => Some(3), 74 => Some(4), _ => None } }
impl S35 {
    fn dg(&self, k: Sym) -> f64 { match K_S35_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S35_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S36 {
    /// p w y g
    d: [JC<Arr<f64>>; 4],
    x: Extra<Arr<f64>>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S36: [Sym; 4] = [Sym(114), Sym(121), Sym(123), Sym(105)];
#[inline] fn K_S36_(k: Sym) -> Option<usize> { match k.0 { 114 => Some(0), 121 => Some(1), 123 => Some(2), 105 => Some(3), _ => None } }
impl S36 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S36_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S36_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S37 {
    /// w s c y g
    d: [JC<Arr<f64>>; 5],
    x: Extra<Arr<f64>>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S37: [Sym; 5] = [Sym(121), Sym(117), Sym(101), Sym(123), Sym(105)];
#[inline] fn K_S37_(k: Sym) -> Option<usize> { match k.0 { 121 => Some(0), 117 => Some(1), 101 => Some(2), 123 => Some(3), 105 => Some(4), _ => None } }
impl S37 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S37_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S37_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S38 {
    /// C P W O F R D H E N G S
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S38: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S38_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S38 {
    fn dg(&self, k: Sym) -> f64 { match K_S38_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S38_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S39 {
    /// C P W O F R D H E N G S
    d: [Cell<[f64; 3]>; 12],
    x: Extra<[f64; 3]>,
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S39: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S39_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S39 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S39_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S39_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S40 {
    /// C P W O F R D H E N G S
    d: [Cell<[f64; 3]>; 12],
    x: Extra<[f64; 3]>,
}
impl Ld for S40 { fn ld(r: &mut Rd) -> Self { let _ = &r; S40 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S40: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S40_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S40 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S40_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S40_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S41 {
    /// 1 2 3
    d: [JC<Arr<f64>>; 3],
    x: Extra<Arr<f64>>,
}
impl Ld for S41 { fn ld(r: &mut Rd) -> Self { let _ = &r; S41 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S41: [Sym; 3] = [Sym(51), Sym(52), Sym(53)];
#[inline] fn K_S41_(k: Sym) -> Option<usize> { match k.0 { 51 => Some(0), 52 => Some(1), 53 => Some(2), _ => None } }
impl S41 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S41_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S41_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S42 {
    /// m w y g
    d: [JC<Arr<f64>>; 4],
    x: Extra<Arr<f64>>,
}
impl Ld for S42 { fn ld(r: &mut Rd) -> Self { let _ = &r; S42 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S42: [Sym; 4] = [Sym(111), Sym(121), Sym(123), Sym(105)];
#[inline] fn K_S42_(k: Sym) -> Option<usize> { match k.0 { 111 => Some(0), 121 => Some(1), 123 => Some(2), 105 => Some(3), _ => None } }
impl S42 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S42_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S42_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S43 {
    /// D S R E N
    d: [Cell<f64>; 5],
    x: Extra<f64>,
}
impl Ld for S43 { fn ld(r: &mut Rd) -> Self { let _ = &r; S43 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S43: [Sym; 5] = [Sym(70), Sym(85), Sym(84), Sym(71), Sym(80)];
#[inline] fn K_S43_(k: Sym) -> Option<usize> { match k.0 { 70 => Some(0), 85 => Some(1), 84 => Some(2), 71 => Some(3), 80 => Some(4), _ => None } }
impl S43 {
    fn dg(&self, k: Sym) -> f64 { match K_S43_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S43_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S44 {
    /// C P W O F R D S E N G
    d: [Cell<f64>; 11],
    x: Extra<f64>,
}
impl Ld for S44 { fn ld(r: &mut Rd) -> Self { let _ = &r; S44 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S44: [Sym; 11] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(85), Sym(71), Sym(80), Sym(73)];
#[inline] fn K_S44_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 85 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), _ => None } }
impl S44 {
    fn dg(&self, k: Sym) -> f64 { match K_S44_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S44_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S45 {
    /// O R E N C G P D
    d: [Cell<f64>; 8],
    x: Extra<f64>,
}
impl Ld for S45 { fn ld(r: &mut Rd) -> Self { let _ = &r; S45 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S45: [Sym; 8] = [Sym(81), Sym(84), Sym(71), Sym(80), Sym(69), Sym(73), Sym(82), Sym(70)];
#[inline] fn K_S45_(k: Sym) -> Option<usize> { match k.0 { 81 => Some(0), 84 => Some(1), 71 => Some(2), 80 => Some(3), 69 => Some(4), 73 => Some(5), 82 => Some(6), 70 => Some(7), _ => None } }
impl S45 {
    fn dg(&self, k: Sym) -> f64 { match K_S45_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S45_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S46 {
}
impl Ld for S46 { fn ld(r: &mut Rd) -> Self { let _ = &r; S46 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S20>,
    g_SKY_KEYS_85: Arr<R<S21>>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S9>,
    g___skip_310: Cell<bool>,
    g___dur_311: Cell<f64>,
    g___evd_312: Arr<R<S10>>,
    g_DATA_3697: Arr<R<S4>>,
    g_MAPS_3702: Arr<R<S3>>,
    g_NZ_3703: Ta<f32>,
    g_C64_3704: Sym,
    g_RAMP_3706: Arr<Arr<[f64; 3]>>,
    g_GAP_3707: Arr<f64>,
    g_BLT_3708: Arr<f64>,
    g_PUL_3709: Arr<Arr<[f64; 2]>>,
    g_LX_6272: [f64; 2],
    g_PAL_6273: R<S28>,
    g_GN_6275: Arr<Sym>,
    g_GR_6276: R<S29>,
    g_CIT_6277: Arr<Sym>,
    g_TREE_6278: Arr<Sym>,
    g_FAIR_6279: Arr<Arr<Sym>>,
    g_PINK_6280: Arr<Arr<Sym>>,
    g_VICT_6281: Arr<Arr<Sym>>,
    g_ORCH_6282: Arr<Arr<Sym>>,
    g_BMS_6286: JC<Arr<R<S18>>>,
    g_BT_6288: Ta<f32>,
    g_MTX_6291: JC<Ta<f32>>,
    g_MEX_6293: Ta<f32>,
    g_PM_6299: JC<Arr<[f64; 3]>>,
    g_PADS_6305: Arr<[f64; 4]>,
    g_FRP_6307: JC<Arr<f64>>,
    g_GM_6311: JC<R<S13>>,
    g_RM_6314: JC<R<S14>>,
    g_BARS_6315: JC<Arr<Arr<f64>>>,
    g_fsx_6324: Ta<f32>,
    g_PFR_6327: Arr<[f64; 4]>,
    g_BLV_6329: Arr<[f64; 7]>,
    g_OSP_6333: Arr<[f64; 5]>,
}
impl Core for W {
    const ID: &'static str = "greenhouse";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_LX_6272: Ld::ld(r), g_PAL_6273: Ld::ld(r), g_GN_6275: Ld::ld(r), g_GR_6276: Ld::ld(r), g_CIT_6277: Ld::ld(r), g_TREE_6278: Ld::ld(r), g_FAIR_6279: Ld::ld(r), g_PINK_6280: Ld::ld(r), g_VICT_6281: Ld::ld(r), g_ORCH_6282: Ld::ld(r), g_BMS_6286: Ld::ld(r), g_BT_6288: Ld::ld(r), g_MTX_6291: Ld::ld(r), g_MEX_6293: Ld::ld(r), g_PM_6299: Ld::ld(r), g_PADS_6305: Ld::ld(r), g_FRP_6307: Ld::ld(r), g_GM_6311: Ld::ld(r), g_RM_6314: Ld::ld(r), g_BARS_6315: Ld::ld(r), g_fsx_6324: Ld::ld(r), g_PFR_6327: Ld::ld(r), g_BLV_6329: Ld::ld(r), g_OSP_6333: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_993(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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

    fn f_open_592(&self, n_3747: f64) -> R<S3> {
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
        let mut k_2_8332: i64 = 0;
        let mut k_3_8333: i64 = 0;
        let mut k_4_8334: i64 = 0;
        let mut i_2_8335: i64 = 0;
        let mut i_3_8336: i64 = 0;
        let mut i_4_8337: i64 = 0;
        let mut p_2_8342: i64 = 0;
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
        i_2_8335 = 0;;
        'l2: while (i_2_8335 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8335 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8335 = i_2_8335 + 1;
        }
        i_3_8336 = 0;;
        'l3: while (i_3_8336 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8336 = i_3_8336 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8337 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8337 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8337 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8337; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8337, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8337, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8332 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8337; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8332) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8333 = (H_3761.geti(i_4_8337) - p_3765);;
                    k_4_8334 = (if (k_3_8333 < (-1)) { 0 } else { (if (k_3_8333 < 0) { 1 } else { (if (k_3_8333 == 0) { 2 } else { (if (k_3_8333 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8342 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8337; let t6 = self.f_sym_594((4096 + (((p_2_8342 * 5) + k_4_8334) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
                }
                x_3751 = x_3751 + 1;
            }
            y_3752 = y_3752 + 1;
        }
        return { let t7 = n_3747; let t8 = R::new(S3 { A_: JC::new(A_3760.clone()), H_: JC::new(H_3761.clone()), U_: JC::new(U_3762.clone()) }); self.g_MAPS_3702.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4011: i64 = 0;
        i_4011 = 0;
        'l1: while (i_4011 < 11) {
            let _ = self.f_open_592((i_4011 as f64));
            i_4011 = i_4011 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1421: &R<S0>, c_1422: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1421.clone()), tod_: Cell::new(o_1421.tod_.get()), day_: Cell::new((o_1421.tod_.get() == Sym(130))), dusk_: Cell::new((o_1421.tod_.get() == Sym(131))), night_: Cell::new((o_1421.tod_.get() == Sym(132))), wx_: Cell::new(o_1421.wx_.get()), wind_: Cell::new(o_1421.wind_.get()), haze_: Cell::new(o_1421.haze_.get()), lights_: Cell::new(o_1421.lights_.get()), rain_: Cell::new(((o_1421.wx_.get() == Sym(133)) || (o_1421.wx_.get() == Sym(134)))), snow_: Cell::new((o_1421.wx_.get() == Sym(135))), storm_: Cell::new((o_1421.wx_.get() == Sym(134))), clear_: Cell::new((o_1421.wx_.get() == Sym(136))), t_: Cell::new(c_1422.t_.get()), dt_: Cell::new({ let t0 = c_1422.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1421.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_363: i64, y_364: i64, w_365: i64, h_366: i64) {
        self.g_clip_6.x0_.set((0.max(x_363) as f64));;
        self.g_clip_6.y0_.set((0.max(y_364) as f64));;
        self.g_clip_6.x1_.set((128.min((x_363 + w_365)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_364 + h_366)) as f64));;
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
        let mut c_2_7186: Arr<f64> = <Arr<f64>>::u();
        c_2_7186 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7186.get(0));
        g_341 = self.f_lin_9(c_2_7186.get(1));
        b_342 = self.f_lin_9(c_2_7186.get(2));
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
        let mut l_2_7187: f64 = f64::NAN;
        let mut m_2_7188: f64 = f64::NAN;
        let mut s_2_7189: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7187 = ((l_347 * l_347) * l_347);;
        m_2_7188 = ((m_348 * m_348) * m_348);;
        s_2_7189 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7187) - (3.3077115913 * m_2_7188)) + (0.2309699292 * s_2_7189))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7187) + (2.6097574011 * m_2_7188)) - (0.3413193965 * s_2_7189))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7187) - (0.7034186147 * m_2_7188)) + (1.707614701 * s_2_7189))) as f64)]);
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

    fn f_wk_88(&self, c_813: &R<S9>, o_814: &R<S0>) -> R<S12> {
        let mut s_815: R<S7> = <R<S7>>::u();
        let mut T_816: R<S19> = <R<S19>>::u();
        let mut dt_817: f64 = f64::NAN;
        let mut t_818: f64 = f64::NAN;
        let mut storm_819: bool = false;
        let mut kk_820: f64 = f64::NAN;
        let mut wf_821: f64 = f64::NAN;
        let mut el_822: f64 = f64::NAN;
        s_815 = c_813.st_.r().wk_.get();
        if !s_815.clone().some() {
            s_815 = { let t0 = c_813.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_814.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_814.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_814.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_816 = { let t2 = self.g_TOD_84.dg(o_814.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_817 = m::min(0.1, { let t3 = c_813.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_818 = c_813.t_.get();
        storm_819 = (o_814.wx_.get() == Sym(134));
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
        {  let t16 = self.f_clamp_2_0((s_815.sa_.get() + (dt_817 * (if (o_814.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_814.wx_.get() == Sym(133)) || storm_819) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_815.sa_.set(t16); };
        el_822 = s_815.el_.get();
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S7> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_ins_924(&self, r_6546: f64, ax_6544: f64, y_6539: i64) -> bool {
        let mut sp_6547: f64 = f64::NAN;
        let mut q_6548: f64 = f64::NAN;
        if (ax_6544 > (36.0 * r_6546)) {
            return false;
        }
        sp_6547 = (34.0 - (6.0 * r_6546));
        if (((y_6539 as f64) + 0.5) >= sp_6547) {
            return ((y_6539 as f64) < (34.0 + (10.0 * r_6546)));
        }
        q_6548 = (ax_6544 / (36.0 * r_6546));
        return (((y_6539 as f64) + 0.5) >= (sp_6547 - ((19.0 * r_6546) * m::sqrt((1.0 - (q_6548 * q_6548))))));
    }

    fn f_anon_925(&self, m_6537: &R<S13>) {
        m_6537.pos_.set(m_6537.pos_.r().conv::<f32>());;
    }

    fn f_anon_926(&self, m_6537: &R<S13>) {
        m_6537.ip_.set(m_6537.ip_.r().conv::<f32>());;
    }

    fn f_anon_927(&self, m_6537: &R<S13>) {
        m_6537.ir_.set(m_6537.ir_.r().conv::<f32>());;
    }

    fn f_anon_928(&self, m_6537: &R<S13>) {
        m_6537.sd_.set(m_6537.sd_.r().conv::<f32>());;
    }

    fn f_anon_929(&self, m_6537: &R<S13>) {
        m_6537.rv_.set(m_6537.rv_.r().conv::<f32>());;
    }

    fn f_anon_930(&self, m_6537: &R<S13>) {
        m_6537.rp_.set(m_6537.rp_.r().conv::<f32>());;
    }

    fn f_gmaps_923(&self) -> R<S13> {
        let mut m_6537: R<S13> = <R<S13>>::u();
        let mut x_6538: i64 = 0;
        let mut y_6539: i64 = 0;
        let mut i_6540: i64 = 0;
        let mut j_6541: i64 = 0;
        let mut r_6542: f64 = f64::NAN;
        let mut a_6543: f64 = f64::NAN;
        let mut ax_6544: f64 = f64::NAN;
        let mut i_2_9594: i64 = 0;
        if self.g_GM_6311.get().some() {
            return self.g_GM_6311.get();
        }
        m_6537 = { let a_ = R::new(S13 { ip_: JC::new(Arr::<f64>::of(vec![])), ir_: JC::new(Arr::<f64>::of(vec![])), sd_: JC::new(Arr::<f64>::of(vec![])), pos_: JC::new(Arr::<f64>::of(vec![])), ln_: JC::new(Ta::<f32>::new(((128 * 64) as f64))), pn_: JC::new(Ta::<f32>::new(((128 * 64) as f64))), nz_: JC::new(Arr::<Arr<f64>>::of(vec![])), rv_: JC::new(Arr::<f64>::of(vec![])), rp_: JC::new(Arr::<f64>::of(vec![])), wall_: JC::new(Ta::<u8>::new(((128 * 64) as f64))) }); self.g_GM_6311.set(a_.clone()); a_ };
        i_6540 = 0;;
        'l1: while (i_6540 < 64) {
            let _ = m_6537.nz_.r().push(Arr::<f64>::of(vec![]));
            j_6541 = 0;;
            'l2: while (j_6541 < 32) {
                let _ = m_6537.nz_.r().at(i_6540).push((((0.5 + (0.28 * m::sin((((i_6540 as f64) * 0.42) + ((j_6541 as f64) * 0.3))))) + (0.2 * m::sin(((((j_6541 as f64) * 0.55) - ((i_6540 as f64) * 0.21)) + 2.0)))) + (0.1 * m::sin((((i_6540 as f64) * 1.1) + ((j_6541 as f64) * 0.9))))));
                j_6541 = j_6541 + 1;
            }
            i_6540 = i_6540 + 1;
        }
        y_6539 = 0;;
        'l3: while (y_6539 < 48) {
            x_6538 = 0;;
            'l4: while (x_6538 < 128) {
                'c4: {
                    m_6537.ln_.r().set(((y_6539 * 128) + x_6538), (m::sin((((x_6538 as f64) * 0.08) + ((y_6539 as f64) * 0.9))) + (0.5 * m::sin((((x_6538 as f64) * 0.17) - ((y_6539 as f64) * 0.5))))));;
                    m_6537.pn_.r().set(((y_6539 * 128) + x_6538), (m::sin(((((x_6538 as f64) * 0.11) + ((y_6539 as f64) * 0.7)) + 2.0)) + m::sin((((x_6538 as f64) * 0.05) - ((y_6539 as f64) * 1.3)))));;
                    ax_6544 = m::abs((((x_6538 as f64) + 0.5) - 70.0));
                    if self.f_ins_924(1.0, ax_6544, y_6539) {
                        m_6537.wall_.r().seti(((y_6539 * 128) + x_6538), 1);;
                        break 'c4;
                    }
                    r_6542 = 1.0;;
                    'l5: while (r_6542 < 3.0) {
                        if self.f_ins_924(r_6542, ax_6544, y_6539) {
                            break 'l5;
                        }
                        r_6542 = (r_6542 + 0.02);;
                    }
                    if ((y_6539 as f64) >= (34.0 - (6.0 * r_6542))) {
                        break 'c4;
                    }
                    a_6543 = m::atan2((((34.0 - (6.0 * r_6542)) - (y_6539 as f64)) / (19.0 * r_6542)), (ax_6544 / (36.0 * r_6542)));;
                    let _ = m_6537.pos_.r().push((((y_6539 * 128) + x_6538) as f64));
                    let _ = m_6537.ip_.r().push((63.min((i32f(((1.0 - (a_6543 / (3.141592653589793 / 2.0))) * 64.0)) | i32i(0))) as f64));
                    let _ = m_6537.ir_.r().push((31.min((i32f(((r_6542 - 1.0) * 26.0)) | i32i(0))) as f64));
                    let _ = m_6537.sd_.r().push(((if (x_6538 < 70) { 0 } else { 1 }) as f64));
                    i_2_9594 = (m_6537.ip_.r().len() - 1);;
                    let _ = m_6537.rv_.r().push(m::sin((((m_6537.ir_.r().get(i_2_9594) * 1.7) + (m_6537.sd_.r().get(i_2_9594) * 2.0)) + (m_6537.ip_.r().get(i_2_9594) * 0.05))));
                    let _ = m_6537.rp_.r().push((((m_6537.ip_.r().get(i_2_9594) * 0.42) + (m_6537.ir_.r().get(i_2_9594) * 0.9)) + (m::sin((m_6537.ir_.r().get(i_2_9594) * 1.3)) * 2.0)));
                }
                x_6538 = x_6538 + 1;
            }
            y_6539 = y_6539 + 1;
        }
        self.f_anon_925(&m_6537); self.f_anon_926(&m_6537); self.f_anon_927(&m_6537); self.f_anon_928(&m_6537); self.f_anon_929(&m_6537); self.f_anon_930(&m_6537);
        return m_6537.clone();
    }

    fn f_fl__615(&self, v_4080: f64) -> i64 {
        let mut n_4081: i64 = 0;
        n_4081 = (i32f(v_4080) | i32i(0));
        return (if (v_4080 < (n_4081 as f64)) { (n_4081 - 1) } else { n_4081 });
    }

    fn f_px_616_0(&self, x_4082: i64, y_4083: i64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8516: i64 = 0;
        let mut y_2_8517: i64 = 0;
        x_2_8516 = self.f_fl__615((x_4082 as f64));;
        y_2_8517 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8516 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8516 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8517 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8517 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8517 * 128) + x_2_8516) * 3);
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

    fn f_px_616_1(&self, x_4082: f64, y_4083: f64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8516: i64 = 0;
        let mut y_2_8517: i64 = 0;
        x_2_8516 = self.f_fl__615(x_4082);;
        y_2_8517 = self.f_fl__615(y_4083);;
        if (((((x_2_8516 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8516 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8517 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8517 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8517 * 128) + x_2_8516) * 3);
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

    fn f_leaf_651_0(&self, x_4439: f64, y_4440: f64, ang_4441: f64, len_4442: f64, wid_4443: f64, bend_4444: f64, col_4445: &Arr<f64>, rib_4446: &Arr<f64>) {
        let mut x_4439 = x_4439;
        let mut y_4440 = y_4440;
        let mut i_4447: i64 = 0;
        let mut j_4448: f64 = f64::NAN;
        let mut n_4449: i64 = 0;
        let mut hw_4450: f64 = f64::NAN;
        let mut a_4451: f64 = f64::NAN;
        let mut dx_4452: f64 = f64::NAN;
        let mut dy_4453: f64 = f64::NAN;
        let mut u_4454: f64 = f64::NAN;
        let mut col_2_8639: Arr<f64> = <Arr<f64>>::u();
        let mut rib_2_8640: Arr<f64> = <Arr<f64>>::u();
        n_4449 = i64f(m::ceil((len_4442 * 1.3)));
        col_2_8639 = self.f_C_1(&col_4445);;
        rib_2_8640 = (if rib_4446.clone().some() { self.f_C_1(&rib_4446) } else { <Arr<f64>>::u() });;
        i_4447 = 0;;
        'l1: while (i_4447 <= n_4449) {
            u_4454 = ((i_4447 as f64) / (n_4449 as f64));
            a_4451 = (ang_4441 + (bend_4444 * u_4454));;
            dx_4452 = m::cos(a_4451);;
            dy_4453 = m::sin(a_4451);;
            x_4439 = (x_4439 + ((dx_4452 * len_4442) / (n_4449 as f64)));;
            y_4440 = (y_4440 + ((dy_4453 * len_4442) / (n_4449 as f64)));;
            hw_4450 = (wid_4443 * m::sin((3.141592653589793 * m::pow(u_4454, 0.75))));;
            j_4448 = (-hw_4450);;
            'l2: while (j_4448 <= hw_4450) {
                self.f_px_616_1((x_4439 - (dy_4453 * j_4448)), (y_4440 + (dx_4452 * j_4448)), &col_2_8639, f64::NAN);
                j_4448 = (j_4448 + 0.6);;
            }
            if (rib_2_8640.clone().some() && (u_4454 < 0.92)) {
                self.f_px_616_1(x_4439, y_4440, &rib_2_8640, f64::NAN);
            }
            i_4447 = i_4447 + 1;
        }
    }

    fn f_lf_932(&self, a_6574: &R<S22>) {
        self.f_leaf_651_0(a_6574._0_.get(), a_6574._1_.get(), a_6574._2_.get(), a_6574._3_.get(), a_6574._4_.get(), a_6574._5_.get(), &a_6574._6_.get(), &a_6574._7_.get());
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
        let mut x_2_8518: i64 = 0;
        let mut y_2_8519: i64 = 0;
        let mut w_2_8520: i64 = 0;
        let mut h_2_8521: i64 = 0;
        x_2_8518 = self.f_fl__615(x_4087);;
        y_2_8519 = self.f_fl__615(y_4088);;
        w_2_8520 = i64f(m::ceil(w_4089));;
        h_2_8521 = i64f(m::ceil(h_4090));;
        xa_4093 = (if ((x_2_8518 as f64) < self.g_clip_6.x0_.get()) { self.g_clip_6.x0_.get() } else { (x_2_8518 as f64) });
        xb_4094 = (if (((x_2_8518 + w_2_8520) as f64) > self.g_clip_6.x1_.get()) { self.g_clip_6.x1_.get() } else { ((x_2_8518 + w_2_8520) as f64) });
        ya_4095 = (if ((y_2_8519 as f64) < self.g_clip_6.y0_.get()) { self.g_clip_6.y0_.get() } else { (y_2_8519 as f64) });
        yb_4096 = (if (((y_2_8519 + h_2_8521) as f64) > self.g_clip_6.y1_.get()) { self.g_clip_6.y1_.get() } else { ((y_2_8519 + h_2_8521) as f64) });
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

    fn f_px_616_2(&self, x_4082: f64, y_4083: f64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8516: i64 = 0;
        let mut y_2_8517: i64 = 0;
        x_2_8516 = self.f_fl__615(x_4082);;
        y_2_8517 = self.f_fl__615(y_4083);;
        if (((((x_2_8516 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8516 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8517 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8517 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8517 * 128) + x_2_8516) * 3);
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
        self.f_rect_617((x_4109 as f64), (y_4110 as f64), 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_hl_618_0(&self, x_4104: i64, y_4105: i64, w_4106: i64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617((x_4104 as f64), (y_4105 as f64), (w_4106 as f64), 1.0, &c_4107, a_4108);
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_anon_934(&self, R_6562: &R<S14>) {
        R_6562.c_.set(R_6562.c_.r().conv::<f32>());;
    }

    fn f_anon_935(&self, R_6562: &R<S14>) {
        R_6562.lv_.set(R_6562.lv_.r().conv::<f32>());;
    }

    fn f_anon_936(&self, R_6562: &R<S14>) {
        R_6562.sa_.set(R_6562.sa_.r().conv::<f32>());;
    }

    fn f_anon_937(&self, R_6562: &R<S14>) {
        R_6562.sb_.set(R_6562.sb_.r().conv::<f32>());;
    }

    fn f_room_931(&self) -> R<S14> {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut save_6549: Ta<u8> = <Ta<u8>>::u();
        let mut sc_6550: [f64; 4] = <[f64; 4]>::u();
        let mut i_6551: i64 = 0;
        let mut x_6552: i64 = 0;
        let mut y_6553: i64 = 0;
        let mut n_6554: i64 = 0;
        let mut r_6555: f64 = f64::NAN;
        let mut u_6556: f64 = f64::NAN;
        let mut z_6557: f64 = f64::NAN;
        let mut row_6558: i64 = 0;
        let mut jx_6559: bool = false;
        let mut jz_6560: bool = false;
        let mut R_6562: R<S14> = <R<S14>>::u();
        let mut k_6563: i64 = 0;
        let mut fl_6564: bool = false;
        let mut l_6565: f64 = f64::NAN;
        let mut a_6566: f64 = f64::NAN;
        let mut b_6567: f64 = f64::NAN;
        let mut dx_6568: f64 = f64::NAN;
        let mut dy_6569: f64 = f64::NAN;
        let mut su_6570: f64 = f64::NAN;
        let mut md_6571: f64 = f64::NAN;
        let mut bx_6572: f64 = f64::NAN;
        let mut s_6573: i64 = 0;
        let mut i_2_9599: i64 = 0;
        let mut i_3_9600: i64 = 0;
        let mut i_4_9601: i64 = 0;
        let mut y_2_9602: i64 = 0;
        let mut y_3_9603: i64 = 0;
        let mut x_3_9605: i64 = 0;
        let mut x_4_9606: i64 = 0;
        let mut x_5_9607: i64 = 0;
        let mut r_3_9609: f64 = f64::NAN;
        let mut u_3_9611: f64 = f64::NAN;
        let mut z_3_9613: f64 = f64::NAN;
        let mut k_2_9620: i64 = 0;
        if self.g_RM_6314.get().some() {
            return self.g_RM_6314.get();
        }
        save_6549 = self.g_fb_5.slice(f64::NAN, f64::NAN);
        sc_6550 = [self.g_clip_6.x0_.get(), self.g_clip_6.y0_.get(), self.g_clip_6.x1_.get(), self.g_clip_6.y1_.get()];
        self.f_noClip_19();
        i_6551 = 0;;
        'l1: while (i_6551 < (128 * 64)) {
            l_g_fb_5.seti((i_6551 * 3), 255);;
            l_g_fb_5.seti(((i_6551 * 3) + 1), 0);;
            l_g_fb_5.seti(((i_6551 * 3) + 2), 254);;
            i_6551 = i_6551 + 1;
        }
        y_6553 = 44;;
        'l2: while (y_6553 < 64) {
            x_6552 = 0;;
            'l3: while (x_6552 < 128) {
                r_6555 = ((((y_6553 as f64) + 0.5) - 34.0) / 10.0);
                u_6556 = ((((x_6552 as f64) + 0.5) - 70.0) / r_6555);
                z_6557 = (1.0 / r_6555);
                row_6558 = i64f(m::floor((z_6557 * 9.5)));
                jx_6559 = (((((u_6556 + 5.0) % 10.0) + 10.0) % 10.0) < (0.1 + (0.55 / r_6555)));
                jz_6560 = (i64f(m::floor((z_6557 * 9.5))) != i64f(m::floor(((10.0 / (((y_6553 as f64) + 1.5) - 34.0)) * 9.5))));
                self.f_px_616_0(x_6552, y_6553, (if (jx_6559 || jz_6560) { [236.0, 200.0, 172.0] } else { [248.0, 220.0, 192.0] }), f64::NAN);
                x_6552 = x_6552 + 1;
            }
            y_6553 = y_6553 + 1;
        }
        (Arr::<R<S22>>::of(vec![R::new(S22 { _0_: Cell::new(4.0), _1_: Cell::new(56.0), _2_: Cell::new(-2.0), _3_: Cell::new(20.0), _4_: Cell::new(5.0), _5_: Cell::new((-0.5)), _6_: JC::new(Arr::of(vec![52.0, 144.0, 120.0])), _7_: JC::new(Arr::of(vec![108.0, 196.0, 152.0])) }), R::new(S22 { _0_: Cell::new(9.0), _1_: Cell::new(57.0), _2_: Cell::new((-1.5)), _3_: Cell::new(18.0), _4_: Cell::new(5.0), _5_: Cell::new(0.5), _6_: JC::new(Arr::of(vec![60.0, 156.0, 128.0])), _7_: JC::new(Arr::of(vec![124.0, 208.0, 160.0])) }), R::new(S22 { _0_: Cell::new(20.0), _1_: Cell::new(57.0), _2_: Cell::new((-2.1)), _3_: Cell::new(15.0), _4_: Cell::new(4.0), _5_: Cell::new((-0.5)), _6_: JC::new(Arr::of(vec![52.0, 144.0, 120.0])), _7_: JC::new(Arr::of(vec![108.0, 196.0, 152.0])) }), R::new(S22 { _0_: Cell::new(24.0), _1_: Cell::new(57.0), _2_: Cell::new((-1.2)), _3_: Cell::new(13.0), _4_: Cell::new(4.0), _5_: Cell::new(0.7), _6_: JC::new(Arr::of(vec![68.0, 172.0, 132.0])), _7_: JC::new(Arr::of(vec![140.0, 220.0, 164.0])) }), R::new(S22 { _0_: Cell::new(15.0), _1_: Cell::new(60.0), _2_: Cell::new((-1.7)), _3_: Cell::new(16.0), _4_: Cell::new(5.0), _5_: Cell::new((-0.3)), _6_: JC::new(Arr::of(vec![68.0, 172.0, 132.0])), _7_: JC::new(Arr::of(vec![140.0, 220.0, 164.0])) }), R::new(S22 { _0_: Cell::new(14.0), _1_: Cell::new(60.0), _2_: Cell::new((-0.75)), _3_: Cell::new(17.0), _4_: Cell::new(4.0), _5_: Cell::new(0.7), _6_: JC::new(Arr::of(vec![84.0, 188.0, 136.0])), _7_: JC::new(Arr::of(vec![164.0, 232.0, 168.0])) }), R::new(S22 { _0_: Cell::new(2.0), _1_: Cell::new(62.0), _2_: Cell::new((-1.1)), _3_: Cell::new(20.0), _4_: Cell::new(5.0), _5_: Cell::new(0.5), _6_: JC::new(Arr::of(vec![60.0, 156.0, 128.0])), _7_: JC::new(Arr::of(vec![124.0, 208.0, 160.0])) }), R::new(S22 { _0_: Cell::new(124.0), _1_: Cell::new(58.0), _2_: Cell::new((-1.9)), _3_: Cell::new(18.0), _4_: Cell::new(5.0), _5_: Cell::new((-0.5)), _6_: JC::new(Arr::of(vec![52.0, 144.0, 120.0])), _7_: JC::new(Arr::of(vec![108.0, 196.0, 152.0])) }), R::new(S22 { _0_: Cell::new(126.0), _1_: Cell::new(58.0), _2_: Cell::new((-1.3)), _3_: Cell::new(20.0), _4_: Cell::new(5.0), _5_: Cell::new(0.4), _6_: JC::new(Arr::of(vec![60.0, 156.0, 128.0])), _7_: JC::new(Arr::of(vec![124.0, 208.0, 160.0])) }), R::new(S22 { _0_: Cell::new(104.0), _1_: Cell::new(47.0), _2_: Cell::new(-1.0), _3_: Cell::new(9.0), _4_: Cell::new(2.5), _5_: Cell::new(0.6), _6_: JC::new(Arr::of(vec![60.0, 156.0, 128.0])), _7_: JC::new(Arr::of(vec![124.0, 208.0, 160.0])) }), R::new(S22 { _0_: Cell::new(91.0), _1_: Cell::new(47.0), _2_: Cell::new(-2.0), _3_: Cell::new(8.0), _4_: Cell::new(2.4), _5_: Cell::new((-0.7)), _6_: JC::new(Arr::of(vec![52.0, 144.0, 120.0])), _7_: JC::new(Arr::of(vec![108.0, 196.0, 152.0])) }), R::new(S22 { _0_: Cell::new(48.0), _1_: Cell::new(46.0), _2_: Cell::new((-1.9)), _3_: Cell::new(7.0), _4_: Cell::new(2.2), _5_: Cell::new((-0.6)), _6_: JC::new(Arr::of(vec![52.0, 144.0, 120.0])), _7_: JC::new(Arr::of(vec![108.0, 196.0, 152.0])) }), R::new(S22 { _0_: Cell::new(47.0), _1_: Cell::new(46.0), _2_: Cell::new(-1.0), _3_: Cell::new(7.0), _4_: Cell::new(2.2), _5_: Cell::new(0.6), _6_: JC::new(Arr::of(vec![60.0, 156.0, 128.0])), _7_: JC::new(Arr::of(vec![124.0, 208.0, 160.0])) })])).for_each(|b0_: R<S22>, b1_: i64| { self.f_lf_932(&b0_); });
        (Arr::<[f64; 2]>::of(vec![[123.0, 43.0], [120.0, 47.0], [6.0, 47.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut f_6575: [f64; 2] = b0_; let mut q_6576: i64 = b1_;         x_3_9605 = 0;;
        'l4: while (x_3_9605 < 3) {
            self.f_rect_617((f_6575[0] + ((if ((x_3_9605 % 2) != 0) { 1 } else { (-2) }) as f64)), (f_6575[1] + ((x_3_9605 * 2) as f64)), 3.0, 2.0, &(if (q_6576 == 1) { Arr::of(vec![255.0, 184.0, 72.0]) } else { Arr::of(vec![255.0, 108.0, 88.0]) }), f64::NAN);
            self.f_px_616_2((f_6575[0] + ((if ((x_3_9605 % 2) != 0) { 3 } else { (-2) }) as f64)), (f_6575[1] + ((x_3_9605 * 2) as f64)), [255.0, 224.0, 112.0], f64::NAN);
            x_3_9605 = x_3_9605 + 1;
        }
 });
        self.f_rect_617(112.0, 0.0, 3.0, 38.0, &Arr::of(vec![108.0, 128.0, 136.0]), f64::NAN);
        self.f_vl_619_0(112, 0, 38, &Arr::of(vec![140.0, 160.0, 164.0]), f64::NAN);
        self.f_rect_617(106.0, 37.0, 14.0, 2.0, &Arr::of(vec![140.0, 160.0, 164.0]), f64::NAN);
        self.f_rect_617(107.0, 39.0, 12.0, 14.0, &Arr::of(vec![92.0, 112.0, 120.0]), f64::NAN);
        self.f_rect_617(107.0, 39.0, 3.0, 14.0, &Arr::of(vec![116.0, 136.0, 140.0]), f64::NAN);
        self.f_rect_617(110.0, 43.0, 7.0, 6.0, &Arr::of(vec![60.0, 76.0, 92.0]), f64::NAN);
        self.f_rect_617(107.0, 53.0, 2.0, 3.0, &Arr::of(vec![76.0, 92.0, 104.0]), f64::NAN);
        self.f_rect_617(117.0, 53.0, 2.0, 3.0, &Arr::of(vec![76.0, 92.0, 104.0]), f64::NAN);
        self.f_hl_618_0(106, 52, 14, &Arr::of(vec![140.0, 160.0, 164.0]), f64::NAN);
        R_6562 = { let a_ = R::new(S14 { p_: JC::new(Arr::<f64>::of(vec![])), c_: JC::new(Arr::<f64>::of(vec![])), fl_: JC::new(Ta::<u8>::new(((128 * 64) as f64))), lv_: JC::new(Arr::<f64>::of(vec![])), sa_: JC::new(Arr::<f64>::of(vec![])), sb_: JC::new(Arr::<f64>::of(vec![])), m_: JC::new(Ta::<u8>::new(((128 * 64) as f64))) }); self.g_RM_6314.set(a_.clone()); a_ };
        y_2_9602 = 0;;
        'l5: while (y_2_9602 < 64) {
            x_4_9606 = 0;;
            'l6: while (x_4_9606 < 128) {
                'c6: {
                    i_2_9599 = (((y_2_9602 * 128) + x_4_9606) * 3);;
                    if (((l_g_fb_5.geti(i_2_9599) == 255) && (l_g_fb_5.geti((i_2_9599 + 1)) == 0)) && (l_g_fb_5.geti((i_2_9599 + 2)) == 254)) {
                        break 'c6;
                    }
                    R_6562.m_.r().seti(((y_2_9602 * 128) + x_4_9606), 1);;
                }
                x_4_9606 = x_4_9606 + 1;
            }
            y_2_9602 = y_2_9602 + 1;
        }
        y_3_9603 = 0;;
        'l7: while (y_3_9603 < 64) {
            x_5_9607 = 0;;
            'l8: while (x_5_9607 < 128) {
                'c8: {
                    n_6554 = ((y_3_9603 * 128) + x_5_9607);;
                    if !(R_6562.m_.r().geti(n_6554) != 0) {
                        break 'c8;
                    }
                    i_3_9600 = (n_6554 * 3);;
                    fl_6564 = ((y_3_9603 >= 44) && (((l_g_fb_5.geti(i_3_9600) == 236) && (l_g_fb_5.geti((i_3_9600 + 1)) == 200)) || ((l_g_fb_5.geti(i_3_9600) == 248) && (l_g_fb_5.geti((i_3_9600 + 1)) == 220))));
                    l_6565 = 0.0;
                    R_6562.fl_.r().seti(n_6554, (if fl_6564 { 1 } else { 0 }));;
                    k_6563 = 0;;
                    'l9: while (k_6563 < 2) {
                        dx_6568 = (((x_5_9607 as f64) - vg(&self.g_LX_6272, k_6563)) / ((if fl_6564 { 34 } else { 38 }) as f64));
                        dy_6569 = (((y_3_9603 - (if fl_6564 { 55 } else { 26 })) as f64) / ((if fl_6564 { 15 } else { 34 }) as f64));
                        l_6565 = (l_6565 + self.f_clamp_2_0((1.0 - m::sqrt(((dx_6568 * dx_6568) + (dy_6569 * dy_6569)))), 0, 1));;
                        k_6563 = k_6563 + 1;
                    }
                    if fl_6564 {
                        r_3_9609 = ((((y_3_9603 as f64) + 0.5) - 34.0) / 10.0);;
                        u_3_9611 = ((((x_5_9607 as f64) + 0.5) - 70.0) / r_3_9609);;
                        z_3_9613 = (1.0 / r_3_9609);;
                        su_6570 = ((u_3_9611 + (z_3_9613 * 26.0)) - 12.0);
                        md_6571 = (((su_6570 % 14.0) + 14.0) % 14.0);
                        a_6566 = ((if ((((((su_6570 > -22.0) && (su_6570 < 20.0)) && (md_6571 > 2.0)) && (m::abs((z_3_9613 - 0.66)) > 0.03)) && (m::abs((z_3_9613 - 0.46)) > 0.02)) && (z_3_9613 < 0.9)) { 1 } else { 0 }) as f64);;
                        b_6567 = 1.0;;
                        k_2_9620 = 0;;
                        'l10: while (k_2_9620 < 4) {
                            bx_6572 = ((34 + (k_2_9620 * 24)) as f64);
                            bx_6572 = (bx_6572 + (((bx_6572 - 70.0) * ((y_3_9603 - 44) as f64)) * 0.09));;
                            if (m::abs(((x_5_9607 as f64) - bx_6572)) < (1.0 + (((y_3_9603 - 44) as f64) * 0.09))) {
                                b_6567 = 0.12;;
                            }
                            k_2_9620 = k_2_9620 + 1;
                        }
                        b_6567 = (b_6567 * (self.f_clamp_2_0((1.25 - (((y_3_9603 - 44) as f64) / 26.0)), 0, 1) * self.f_clamp_2_0((1.5 - (((x_5_9607 - 70).abs() as f64) / 60.0)), 0, 1)));;
                    } else {
                        a_6566 = self.f_clamp_2_1((((50 - y_3_9603) as f64) / 40.0), 0, 0.7);;
                        b_6567 = (self.f_clamp_2_0((0.75 - (m::sqrt(((((x_5_9607 - 70) * (x_5_9607 - 70)) + ((y_3_9603 - 30) * (y_3_9603 - 30))) as f64)) / 90.0)), 0, 1) * 0.7);;
                        s_6573 = (if (x_5_9607 < 70) { 1 } else { (-1) });
                        if (!(R_6562.m_.r().geti((n_6554 + s_6573)) != 0) || !(R_6562.m_.r().geti((n_6554 - 128)) != 0)) {
                            b_6567 = m::min(1.3, ((b_6567 * 2.2) + 0.15));;
                            a_6566 = (a_6566 + 0.25);;
                        }
                    }
                    let _ = R_6562.p_.r().push((i_3_9600 as f64));
                    let _ = { let t0 = R_6562.c_.get(); t0.push((l_g_fb_5.geti(i_3_9600) as f64)); t0.push((l_g_fb_5.geti((i_3_9600 + 1)) as f64)); t0.push((l_g_fb_5.geti((i_3_9600 + 2)) as f64)); t0.len() };
                    let _ = R_6562.lv_.r().push(m::min(1.1, l_6565));
                    let _ = R_6562.sa_.r().push(a_6566);
                    let _ = R_6562.sb_.r().push(b_6567);
                }
                x_5_9607 = x_5_9607 + 1;
            }
            y_3_9603 = y_3_9603 + 1;
        }
        i_4_9601 = 0;;
        'l11: while (i_4_9601 < R_6562.p_.r().len()) {
            if (R_6562.fl_.r().getif((R_6562.p_.r().get(i_4_9601) / 3.0)) != 0) {
                { let t1 = R_6562.lv_.get(); let t2 = i_4_9601; let t3 = t1.get(t2); let t4 = (t3 * 0.8); t1.set(t2, t4);  };
            }
            i_4_9601 = i_4_9601 + 1;
        }
        R_6562.p_.set(R_6562.p_.r().conv::<i32>());;
        self.f_anon_934(&R_6562); self.f_anon_935(&R_6562); self.f_anon_936(&R_6562); self.f_anon_937(&R_6562);
        self.g_fb_5.put(&save_6549, f64::NAN);
        self.g_clip_6.x0_.set(sc_6550[0]);;
        self.g_clip_6.y0_.set(sc_6550[1]);;
        self.g_clip_6.x1_.set(sc_6550[2]);;
        self.g_clip_6.y1_.set(sc_6550[3]);;
        return R_6562.clone();
    }

    fn f_grid_642(&self, n_4331: i64, fn_4332: u16) -> Arr<R<S25>> {
        let mut a_4333: Arr<R<S25>> = <Arr<R<S25>>>::u();
        let mut i_4334: i64 = 0;
        a_4333 = Arr::<R<S25>>::of(vec![]);
        i_4334 = 0;
        'l1: while (i_4334 < n_4331) {
            let _ = a_4333.clone().push(self.call3(fn_4332, (i_4334 as f64)));
            i_4334 = i_4334 + 1;
        }
        return a_4333.clone();
    }

    fn f_pick_938_0(&self, o_6577: &R<S28>, k_6578: Sym) -> Arr<f64> {
        return o_6577.dg(k_6578);
    }

    fn f_pc_971(&self, j_6989: i64, Lg_6890: &Arr<Arr<f64>>) -> Arr<f64> {
        return Arr::<f64>::of(vec![Lg_6890.at(1).get((j_6989 * 3)), Lg_6890.at(1).get(((j_6989 * 3) + 1)), Lg_6890.at(1).get(((j_6989 * 3) + 2))]);
    }

    fn f_pick_938_1(&self, o_6577: &R<S29>, k_6578: Sym) -> Arr<f64> {
        return o_6577.dg(k_6578);
    }

    fn f_es_969(&self, id_6983: Sym, v_6984: f64, r_6985: f64, st_6876: &R<S8>, dt_6873: f64) -> f64 {
        let mut z_6986: Arr<f64> = <Arr<f64>>::u();
        let mut f_6987: f64 = f64::NAN;
        z_6986 = st_6876.q_.r().get((id_6983.0 as f64));
        if !z_6986.clone().some() {
            z_6986 = { let t0 = st_6876.q_.get(); let t1 = id_6983; let t2 = Arr::<f64>::of(vec![v_6984, v_6984]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_6987 = (1.0 - m::exp(((-dt_6873) * { let t3 = r_6985; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_6986.get(0); let t5 = (t4 + ((v_6984 - z_6986.get(0)) * f_6987)); z_6986.set(0, t5);  };
        {  let t6 = z_6986.get(1); let t7 = (t6 + ((z_6986.get(0) - z_6986.get(1)) * f_6987)); z_6986.set(1, t7);  };
        return z_6986.get(1);
    }

    fn f_setk_939(&self, o_6579: &R<S15>, k_6580: Sym, v_6581: f64) {
        o_6579.ds(k_6580, v_6581);;
    }

    fn f_am_970(&self, p_6988: Sym, st_6876: &R<S8>, dt_6873: f64, page_6885: Sym) -> f64 {
        return self.f_es_969(self.st.cat(Sym(114), p_6988), ((if (page_6885 == p_6988) { 1 } else { 0 }) as f64), f64::NAN, &st_6876, dt_6873);
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_7332: f64 = f64::NAN;
        n_2_7332 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7332 - (i64f(m::floor(n_2_7332)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_7332: f64 = f64::NAN;
        n_2_7332 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7332 - (i64f(m::floor(n_2_7332)) as f64));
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

    fn f_make_595(&self, c_3777: &R<S30>) -> R<S16> {
        let mut f_3778: R<S16> = <R<S16>>::u();
        f_3778 = R::new(S16 { m_: JC::new(<R<S31>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
        f_3778.sy_.set(((f_3778.base_.get() - f_3778.top_.get()) / 29.0));;
        f_3778.sa_.set(m::min((f_3778.sy_.get() * 1.08), 1.0));;
        if !f_3778.free_.get().some() {
            f_3778.free_.set([f_3778.x0_.get(), f_3778.x1_.get()]);;
        }
        f_3778.sx_.set((if (c_3777.size_.get() == Sym(142)) { 1.0 } else { (if (c_3777.size_.get() == Sym(143)) { 0.66 } else { (if (c_3777.size_.get() == Sym(144)) { 0.42 } else { ((c_3777.size_.get().some() || tr(m::min(1.0, (f_3778.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8345: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8345 = (K_3783 - 1);;
        'l2: while (i_2_8345 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8345) * ((i_2_8345 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8345);;
            o_3795.set(i_2_8345, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8345 = i_2_8345 - 1;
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
        let mut j_2_8329: i64 = 0;
        let mut f_2_8330: f64 = f64::NAN;
        let mut g_2_8331: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8330 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8331 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8329 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8330)) + (l_g_NZ_3703.get((a_3745 + j_2_8329)) * f_2_8330)) * (1.0 - g_2_8331)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8330)) + (l_g_NZ_3703.get((b_3746 + j_2_8329)) * f_2_8330)) * g_2_8331));
    }

    fn f_cl_590_2(&self, v_3736: f64, a_3737: i64, b_3738: f64) -> f64 {
        return (if (v_3736 < (a_3737 as f64)) { (a_3737 as f64) } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_cl_590_3(&self, v_3736: f64, a_3737: f64, b_3738: f64) -> f64 {
        return (if (v_3736 < a_3737) { a_3737 } else { (if (v_3736 > b_3738) { b_3738 } else { v_3736 }) });
    }

    fn f_fit_598(&self, f_3796: &R<S16>) {
        let mut k_3797: R<S4> = <R<S4>>::u();
        let mut M_3798: R<S3> = <R<S3>>::u();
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
        let mut y_2_8348: i64 = 0;
        let mut y_3_8349: i64 = 0;
        let mut y_4_8350: i64 = 0;
        let mut y_5_8351: i64 = 0;
        let mut y_6_8352: i64 = 0;
        let mut x_3_8354: i64 = 0;
        let mut x_4_8355: i64 = 0;
        let mut x_5_8356: i64 = 0;
        let mut d_3_8358: f64 = f64::NAN;
        let mut c_3_8360: i64 = 0;
        let mut c_4_8361: i64 = 0;
        let mut c_5_8362: i64 = 0;
        let mut b_3_8364: f64 = f64::NAN;
        let mut a_3_8366: f64 = f64::NAN;
        let mut a_4_8367: f64 = f64::NAN;
        let mut i_3_8369: i64 = 0;
        let mut i_4_8370: i64 = 0;
        let mut i_5_8371: i64 = 0;
        let mut p_3_8373: i64 = 0;
        let mut p_4_8374: f64 = f64::NAN;
        let mut j_3_8376: i64 = 0;
        let mut j_4_8377: i64 = 0;
        let mut q_3_8379: i64 = 0;
        let mut q_4_8380: f64 = f64::NAN;
        let mut g_3_8382: i64 = 0;
        let mut g_4_8383: f64 = f64::NAN;
        let mut g_5_8384: f64 = f64::NAN;
        let mut g_6_8385: f64 = f64::NAN;
        let mut g_7_8386: f64 = f64::NAN;
        let mut g_8_8387: f64 = f64::NAN;
        let mut e_3_8389: f64 = f64::NAN;
        let mut e_4_8390: R<S32> = <R<S32>>::u();
        let mut hi_3_8393: f64 = f64::NAN;
        let mut lo_3_8395: f64 = f64::NAN;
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
                g_3_8382 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8382, (a_3813 / d_3816));;
                    H_3822.set(g_3_8382, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8382, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8389 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8389 > 1.01) {
            i_3_8369 = 0;;
            'l5: while (i_3_8369 < A_3821.len()) {
                { let t0 = i_3_8369; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8369) - 0.45) * e_3_8389)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8369; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8369) - 0.4) * e_3_8389)), 0, 1); U_3823.set(t2, t3); };
                i_3_8369 = i_3_8369 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S31 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S32>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8354 = 0;;
        'l6: while (x_3_8354 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8354; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8354; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8348 = 0;;
            'l7: while (y_2_8348 < h_3806) {
                if (A_3821.get(((((y_2_8348 + 1) * s_3807) + x_3_8354) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8354) < 0) {
                        m_3824.ty_.r().seti(x_3_8354, y_2_8348);;
                    }
                    m_3824.by_.r().seti(x_3_8354, y_2_8348);;
                }
                y_2_8348 = y_2_8348 + 1;
            }
            x_3_8354 = x_3_8354 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S32>>::of(vec![]));;
        i_4_8370 = 0;;
        'l8: while (i_4_8370 < 2) {
            c_3_8360 = 0;; y_3_8349 = 1;;
            'l9: while (y_3_8349 <= h_3806) {
                if (A_3821.get(((y_3_8349 * s_3807) + (if (i_4_8370 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8360 = c_3_8360 + 1;
                }
                y_3_8349 = y_3_8349 + 1;
            }
            q_3_8379 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8370; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8360 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8360 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8390 = R::new(S32 { p_: JC::new(Ta::<i32>::new(((q_3_8379 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8379 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8379 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8379 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8390.clone());
            d_3_8358 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8370 * 40) as f64));;
            x_4_8355 = 0;;
            'l10: while (x_4_8355 < q_3_8379) {
                u_3802 = (((x_4_8355 as f64) + 0.5) / (q_3_8379 as f64));;
                j_3_8376 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8355 as f64) * 1.35)))));;
                if (i_4_8370 != 0) {
                    j_3_8376 = ((w_3805 - 1) - j_3_8376);;
                }
                g_4_8383 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8366 = self.f_cl_590_1((m::pow(g_4_8383, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8355 as f64) * 0.17) / sx_3803) + d_3_8358), 3.0) * 2.0) + self.f_nz_591(((((x_4_8355 as f64) * 0.45) / sx_3803) + d_3_8358), 9.0))))), 0.05, 1);;
                a_4_8367 = (1.0 - ((1.0 - a_3_8366) * m::min(1.0, ((x_4_8355 as f64) / 3.0))));;
                b_3_8364 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8355 as f64) * 0.09) / sx_3803) + d_3_8358), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8350 = (h_3806 - 1);;
                'l11: while (y_4_8350 >= 0) {
                    if (A_3821.get(((((y_4_8350 + 1) * s_3807) + j_3_8376) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8350 as f64);;
                        }
                        lo_3826 = (y_4_8350 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8350 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8350 = y_4_8350 - 1;
                }
                if ((x_4_8355 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8355 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8390.m_.r().set(x_4_8355, (0.85 * m::min(1.0, (((x_4_8355 + 1) as f64) / 4.0))));;
                y_5_8351 = 0;;
                'l12: while (y_5_8351 < h_3806) {
                    'c12: {
                        g_5_8384 = (b_3_8364 + ((((y_5_8351 as f64) + 0.5) - b_3_8364) / (if ((y_5_8351 as f64) < b_3_8364) { a_4_8367 } else { (0.2 + (0.8 * a_4_8367)) })));;
                        p_3_8373 = i64f(m::floor(g_5_8384));;
                        if (((p_3_8373 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8373 > (-5))) {
                            p_3_8373 = 0;;
                        }
                        c_4_8361 = ((y_5_8351 * q_3_8379) + x_4_8355);;
                        if ((p_3_8373 < 0) || (p_3_8373 >= h_3806)) {
                            e_4_8390.k_.r().seti(c_4_8361, 0);;
                            break 'c12;
                        }
                        e_4_8390.p_.r().seti(c_4_8361, ((p_3_8373 * w_3805) + j_3_8376));;
                        g_6_8385 = ((0.5 + (self.f_nz_591((((((x_4_8355 as f64) * 0.1) / sx_3803) + ((y_5_8351 as f64) * 0.05)) + d_3_8358), ((((y_5_8351 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8355 as f64) * 0.31) / sx_3803) + d_3_8358), ((((y_5_8351 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8390.k_.get(); let t15 = c_4_8361; let t16 = self.f_cl_590_0((((g_6_8385 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8373 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8390.k_.get(); let t18 = c_4_8361; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8355 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8386 = self.f_cl_590_0((((p_3_8373 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8390.v_.get(); let t22 = c_4_8361; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8386)) + (0.4 * self.f_nz_591(((((x_4_8355 as f64) * 0.13) / sx_3803) + d_3_8358), ((((y_5_8351 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8370 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8351 = y_5_8351 + 1;
                }
                x_4_8355 = x_4_8355 + 1;
            }
            i_4_8370 = i_4_8370 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8371 = 0;;
        'l13: while (i_5_8371 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8371)) {
                y_6_8352 = 0;;
                'l14: while (y_6_8352 < h_3806) {
                    'c14: {
                        x_5_8356 = 0;;
                        'l15: while ((x_5_8356 < w_3805) && (A_3821.get((((y_6_8352 + 1) * s_3807) + (if (i_5_8371 != 0) { (w_3805 - x_5_8356) } else { (x_5_8356 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8352 * w_3805) + (if (i_5_8371 != 0) { ((w_3805 - 1) - x_5_8356) } else { x_5_8356 })), 1);;
                            x_5_8356 = x_5_8356 + 1;
                        }
                        if (x_5_8356 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8377 = 0;;
                        'l16: while ((j_4_8377 < 26) && ((x_5_8356 + j_4_8377) < w_3805)) {
                            c_5_8362 = (if (i_5_8371 != 0) { (((w_3805 - 1) - x_5_8356) - j_4_8377) } else { (x_5_8356 + j_4_8377) });;
                            g_8_8387 = ((0.45 + (self.f_nz_591(((((c_5_8362 as f64) * 0.09) / sx_3803) + ((i_5_8371 * 40) as f64)), ((((y_6_8352 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8362 as f64) * 0.3) / sx_3803), ((((y_6_8352 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8352 * w_3805) + c_5_8362); let t26 = m::max(m_3824.F_.r().get(((y_6_8352 * w_3805) + c_5_8362)), (1.0 - self.f_cl_590_0((((j_4_8377 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8387, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8352 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8362 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8352 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8377 = j_4_8377 + 1;
                        }
                    }
                    y_6_8352 = y_6_8352 + 1;
                }
            }
            i_5_8371 = i_5_8371 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8374 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8380 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8374) + (((v3_3801 - 0.5) * q_4_8380) * 0.4)));;
        lo_3_8395 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8393 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8395 = { let a_ = f_3796.rest_.get(); hi_3_8393 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8395, hi_3_8393))) as f64); f_3796.rest_.set(t27); };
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
        let mut m_3838: R<S31> = <R<S31>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8396: f64 = f64::NAN;
        let mut p_2_8397: i64 = 0;
        let mut p_3_8398: f64 = f64::NAN;
        let mut p_4_8399: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8400: i64 = 0;
        let mut a_3_8401: f64 = f64::NAN;
        let mut u_2_8402: f64 = f64::NAN;
        let mut u_3_8403: f64 = f64::NAN;
        let mut u_4_8404: f64 = f64::NAN;
        let mut i_3_8406: i64 = 0;
        let mut k_3_8408: f64 = f64::NAN;
        let mut k_4_8409: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8396 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8396 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8396) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8396);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8396);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8396 < 0.004)) {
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
        if ((w_2_8396 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8396 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8400 = 0;;
            'l1: while (a_2_8400 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8400 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8397 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8397 > 0) && ((p_2_8397 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8397) - m_3838.ty_.r().geti(p_2_8397)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8400 = a_2_8400 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8398 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8398) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8398) as f64)) + (((m_3838.by_.r().getif(p_3_8398) - m_3838.ty_.r().getif(p_3_8398)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8401 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8399 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8399 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8406 = 0;;
            'l2: while (i_3_8406 < p_4_8399.len()) {
                'c2: {
                    u_2_8402 = (f_3830.ub_.get() - p_4_8399.at(i_3_8406)[0]);;
                    if (u_2_8402 < 0.0) {
                        break 'c2;
                    }
                    u_3_8403 = ((if (u_2_8402 < 0.07) { (u_2_8402 / 0.07) } else { m::exp(((-(u_2_8402 - 0.07)) * 4.2)) }) * p_4_8399.at(i_3_8406)[1]);;
                    if (u_3_8403 >= a_3_8401) {
                        a_3_8401 = u_3_8403;;
                        {  let t16 = ((if (((i_3_8406 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8406) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8406 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8406 = i_3_8406 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8404 = ((f_3830.ub_.get() - p_4_8399.at(1)[0]) - 0.03);;
                k_3_8408 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8404 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8404 < k_3_8408) { 1.0 } else { m::exp(((-(u_4_8404 - k_3_8408)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8409 = (self.f_cl_590_0(((w_2_8396 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8401 < 0.02) { 1e-9 } else { (a_3_8401 * k_4_8409) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8409)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__921(&self, st_6530: &R<S8>, on_6531: bool, dt_6532: f64, t_6533: f64) -> R<S16> {
        let mut f_6534: R<S16> = <R<S16>>::u();
        f_6534 = { let t0 = st_6530.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S30 { id_: Cell::new(Sym(141)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(30.0), top_: Cell::new(1.0), base_: Cell::new(17.0), ground_: Cell::new(25.0), light_: Cell::new(-1.0), from_: Cell::new(1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.15), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([40.0, 104.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(142)) })); st_6530.sfr_.set(t1.clone()); t1 } } };
        {  let t2 = (if (st_6530.stw_.get().is_nan()) { ((if on_6531 { 1 } else { 0 }) as f64) } else { self.f_clamp_2_0((st_6530.stw_.get() + (if on_6531 { (dt_6532 / 4.0) } else { ((-dt_6532) / 6.0) })), 0, 1) }); st_6530.stw_.set(t2); };
        let _ = self.f_step_599(&f_6534, ((st_6530.stw_.get() * st_6530.stw_.get()) * (3.0 - (2.0 * st_6530.stw_.get()))), t_6533);
        {  let t3 = (if (st_6530.dfa_.get().is_nan()) { ((if tr(f_6534.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((st_6530.dfa_.get() + ((if tr(f_6534.on_.get()) { (-dt_6532) } else { dt_6532 }) / 1.5)), 0, 1) }); st_6530.dfa_.set(t3); };
        return f_6534.clone();
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7182: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7183: Arr<f64> = <Arr<f64>>::u();
        a_2_7182 = self.f_C_1(&a_324);;
        b_2_7183 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7182.get(0) + ((b_2_7183.get(0) - a_2_7182.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7182.get(1) + ((b_2_7183.get(1) - a_2_7182.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7182.get(2) + ((b_2_7183.get(2) - a_2_7182.get(2)) * t_326)))) as f64)]);
    }

    fn f_lerp_3_0(&self, a_321: i64, b_322: i64, t_323: f64) -> f64 {
        return ((a_321 as f64) + (((b_322 - a_321) as f64) * t_323));
    }

    fn f_liteBlit_946(&self, cx_6685: f64, cy_6686: f64, rx_6687: f64, ry_6688: f64, gg_6689: f64, cr_6690: f64, cg_6691: f64, cb_6692: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut ya_6693: f64 = f64::NAN;
        let mut yb_6694: f64 = f64::NAN;
        let mut xa_6695: f64 = f64::NAN;
        let mut xb_6696: f64 = f64::NAN;
        let mut v_6697: f64 = f64::NAN;
        let mut d_6698: f64 = f64::NAN;
        let mut b_6699: f64 = f64::NAN;
        let mut z_6700: f64 = f64::NAN;
        let mut e_6701: f64 = f64::NAN;
        let mut ix_6702: f64 = f64::NAN;
        let mut iy_6703: f64 = f64::NAN;
        let mut Y_6704: f64 = f64::NAN;
        let mut X_6705: f64 = f64::NAN;
        let mut z_2_9677: f64 = f64::NAN;
        let mut z_3_9678: f64 = f64::NAN;
        ya_6693 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6686 - ry_6688))) as f64));
        yb_6694 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6686 + ry_6688))) as f64));
        xa_6695 = m::max(self.g_clip_6.x0_.get(), (i64f(m::ceil((cx_6685 - rx_6687))) as f64));
        xb_6696 = m::min((self.g_clip_6.x1_.get() - 1.0), (i64f(m::floor((cx_6685 + rx_6687))) as f64));
        ix_6702 = (1.0 / (rx_6687 * rx_6687));
        iy_6703 = (1.0 / (ry_6688 * ry_6688));
        Y_6704 = ya_6693;
        'l1: while (Y_6704 <= yb_6694) {
            e_6701 = (1.0 - (((Y_6704 - cy_6686) * (Y_6704 - cy_6686)) * iy_6703));;
            X_6705 = xa_6695;
            'l2: while (X_6705 <= xb_6696) {
                'c2: {
                    d_6698 = (e_6701 - (((X_6705 - cx_6685) * (X_6705 - cx_6685)) * ix_6702));;
                    if (d_6698 <= 0.0) {
                        break 'c2;
                    }
                    b_6699 = (((Y_6704 * 128.0) + X_6705) * 3.0);;
                    v_6697 = (gg_6689 * d_6698);;
                    z_6700 = ((l_g_fb_5.getif(b_6699) as f64) + (((((l_g_fb_5.getif(b_6699) as f64) * 0.8) + 40.0) * v_6697) * cr_6690));;
                    l_g_fb_5.setf(b_6699, (if (z_6700 > 255.0) { 255.0 } else { z_6700 }));;
                    z_2_9677 = ((l_g_fb_5.getif((b_6699 + 1.0)) as f64) + (((((l_g_fb_5.getif((b_6699 + 1.0)) as f64) * 0.8) + 30.0) * v_6697) * cg_6691));;
                    l_g_fb_5.setf((b_6699 + 1.0), (if (z_2_9677 > 255.0) { 255.0 } else { z_2_9677 }));;
                    z_3_9678 = ((l_g_fb_5.getif((b_6699 + 2.0)) as f64) + (((((l_g_fb_5.getif((b_6699 + 2.0)) as f64) * 0.8) + 16.0) * v_6697) * cb_6692));;
                    l_g_fb_5.setf((b_6699 + 2.0), (if (z_3_9678 > 255.0) { 255.0 } else { z_3_9678 }));;
                }
                X_6705 = X_6705 + 1.0;
            }
            Y_6704 = Y_6704 + 1.0;
        }
    }

    fn f_lite_975(&self, cx_6997: f64, cy_6998: f64, rx_6999: f64, ry_7000: f64, gg_7001: f64, cr_7002: f64, cg_7003: f64, cb_7004: f64) {
        if (gg_7001 >= 0.03) {
            self.f_liteBlit_946(cx_6997, cy_6998, rx_6999, ry_7000, gg_7001, cr_7002, cg_7003, cb_7004);
        }
    }

    fn f_disc_620(&self, cx_4114: i64, cy_4115: i64, r_4116: i64, c_4117: &Arr<f64>, a_4118: f64) {
        let mut rr_4119: f64 = f64::NAN;
        let mut i_4120: i64 = 0;
        let mut j_4121: i64 = 0;
        let mut i_2_8524: i64 = 0;
        rr_4119 = (((r_4116 * r_4116) as f64) + ((r_4116 as f64) * 0.6));
        i_4120 = r_4116;
        j_4121 = (-r_4116);;
        'l1: while (j_4121 <= r_4116) {
            i_2_8524 = r_4116;;
            'l2: while ((i_2_8524 > 0) && ((((i_2_8524 * i_2_8524) + (j_4121 * j_4121)) as f64) > rr_4119)) {
                i_2_8524 = i_2_8524 - 1;
            }
            self.f_rect_617(((cx_4114 - i_2_8524) as f64), ((cy_4115 + j_4121) as f64), (((2 * i_2_8524) + 1) as f64), 1.0, &c_4117, a_4118);
            j_4121 = j_4121 + 1;
        }
    }

    fn f_inZone_140_0(&self, x_1314: i64, y_1315: i64) -> bool {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_7586: i64 = 0;
        let mut y_2_7587: i64 = 0;
        x_2_7586 = x_1314;;
        y_2_7587 = y_1315;;
        return (((((x_2_7586 >= 0) && (y_2_7587 >= 0)) && (x_2_7586 < 128)) && (y_2_7587 < 64)) && (l_g_ZONE_130.geti(((y_2_7587 * 128) + x_2_7586)) == 1));
    }

    fn f_px_616_3(&self, x_4082: i64, y_4083: f64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8516: i64 = 0;
        let mut y_2_8517: i64 = 0;
        x_2_8516 = self.f_fl__615((x_4082 as f64));;
        y_2_8517 = self.f_fl__615(y_4083);;
        if (((((x_2_8516 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8516 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8517 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8517 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8517 * 128) + x_2_8516) * 3);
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

    fn f_rowsAt_901_0(&self, S_6344: &Arr<Sym>, x_6345: i64, y_6346: f64, P_6347: &R<S33>, sh_6348: f64) {
        let mut j_6349: i64 = 0;
        let mut r_6350: Sym = Sym(0);
        let mut o_6351: i64 = 0;
        let mut i_6352: i64 = 0;
        let mut c_6353: Arr<f64> = <Arr<f64>>::u();
        j_6349 = 0;
        'l1: while (j_6349 < S_6344.len()) {
            r_6350 = S_6344.get(j_6349);
            o_6351 = (x_6345 + (if tr(sh_6348) { i64f(m::round((sh_6348 * m::pow((1.0 - ((j_6349 as f64) / (S_6344.len() as f64))), 1.3)))) } else { 0 }));
            i_6352 = 0;
            'l2: while (i_6352 < self.st.len(r_6350)) {
                c_6353 = P_6347.dg(self.st.char_at(r_6350, (i_6352 as f64)));
                if c_6353.clone().some() {
                    self.f_px_616_3((o_6351 + i_6352), (y_6346 + (j_6349 as f64)), &c_6353, f64::NAN);
                }
                i_6352 = i_6352 + 1;
            }
            j_6349 = j_6349 + 1;
        }
    }

    fn f_lum_601(&self, c_3875: &Arr<f64>) -> f64 {
        return ((((c_3875.get(0) * 0.3) + (c_3875.get(1) * 0.59)) + (c_3875.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3876: &R<S16>, hw_3877: [f64; 3], sky_3878: &Arr<Arr<f64>>, tones_3879: &Arr<Arr<f64>>) {
        let mut c_3880: Ta<f64> = <Ta<f64>>::u();
        let mut i_3881: i64 = 0;
        let mut n_3882: i64 = 0;
        let mut u_3883: f64 = f64::NAN;
        let mut k_3884: i64 = 0;
        let mut a_3885: Arr<f64> = <Arr<f64>>::u();
        let mut b_3886: Arr<f64> = <Arr<f64>>::u();
        let mut s_3887: f64 = f64::NAN;
        let mut g_3888: f64 = f64::NAN;
        let mut u_2_8426: f64 = f64::NAN;
        let mut u_4_8428: f64 = f64::NAN;
        let mut n_2_8430: i64 = 0;
        let mut n_3_8431: i64 = 0;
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
                n_2_8430 = 0;;
                'l3: while (n_2_8430 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8430), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8430) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8430) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8430) * hw_3877[2])));;
                    n_2_8430 = n_2_8430 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8426 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8426)) + (self.f_lum_601(&b_3886) * u_2_8426)));;
                    n_3_8431 = 0;;
                    'l4: while (n_3_8431 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8431) * (1.0 - u_2_8426)) + (b_3886.get(n_3_8431) * u_2_8426)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8431); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8431))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8431 = n_3_8431 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8428 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8428)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8428)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8428)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S16>, hw_3843: [f64; 3]) {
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
        let mut q_2_8413: f64 = f64::NAN;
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
                    q_2_8413 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8413) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8413 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8413 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8413 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8413) * a_3862) + (H_3849.getf((q_2_8413 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8413 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8413 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8413) * a_3862) + (U_3850.getf((q_2_8413 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8413 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8413 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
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
        let mut lean_2_8449: f64 = f64::NAN;
        let mut run_2_8450: i64 = 0;
        let mut x_3_8452: i64 = 0;
        let mut k_3_8454: i64 = 0;
        let mut k_4_8455: f64 = f64::NAN;
        let mut k_5_8456: i64 = 0;
        let mut k_6_8457: i64 = 0;
        let mut k_7_8458: i64 = 0;
        let mut y0_3_8460: f64 = f64::NAN;
        let mut g_3_8462: f64 = f64::NAN;
        let mut n_3_8464: f64 = f64::NAN;
        let mut y_3_8467: f64 = f64::NAN;
        let mut y_4_8468: i64 = 0;
        let mut v_3_8470: f64 = f64::NAN;
        let mut v_4_8471: f64 = f64::NAN;
        let mut xx_2_8472: f64 = f64::NAN;
        let mut d_2_8473: i64 = 0;
        let mut i_3_8475: i64 = 0;
        let mut bn_3_8477: i64 = 0;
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
        x_3_8452 = best_3939;;
        k_3_8454 = (x_3_8452 - X_3915);;
        y0_3_8460 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8454) as f64));;
        g_3_8462 = self.f_gnd_603(&f_3914, x_3_8452);;
        f_3914.bx_.set((x_3_8452 as f64));;
        f_3914.by_.set(y0_3_8460);;
        n_3_8464 = (g_3_8462 - y0_3_8460);;
        lean_2_8449 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8470 = 0.0;;
        run_2_8450 = 0;;
        xx_3941 = (x_3_8452 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8467 = (y0_3_8460 - 3.0);;
        'l3: while (y_3_8467 < g_3_8462) {
            if ({ let o_ = run_2_8450; run_2_8450 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8452 as f64))) > (3.0 + (n_3_8464 * 0.2))) { (if (xx_3941 > (x_3_8452 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8455 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8470 = (((d_3928 as f64) * (if (k_4_8455 < 0.3) { 0.2 } else { (if (k_4_8455 < 0.65) { 0.5 } else { (if (k_4_8455 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8449);;
                run_2_8450 = (if ((v_3_8470 * v_3_8470) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8470), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8456 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8467, (if (y_3_8467 < y0_3_8460) { (0.35 + (0.2 * ((y_3_8467 - y0_3_8460) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8456 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8456 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8456) {
                    self.f_put_606(bn_3932, y_3_8467, (if (y_3_8467 < y0_3_8460) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8456 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8467, v_3_8470]);
            y_3_8467 = y_3_8467 + 1.0;
        }
        bn_3_8477 = (if (n_3_8464 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8475 = 0;;
        'l5: while (i_3_8475 < bn_3_8477) {
            'c5: {
                k_6_8457 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8475 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8477 as f64))) * n_3_8464))));;
                if (k_6_8457 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8457)[0];;
                by_3934 = S_3937.at(k_6_8457)[1];;
                d_2_8473 = (if ((i_3_8475 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8473 = (-d_2_8473);;
                }
                len_3935 = m::min(((g_3_8462 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8464)))) as f64));;
                v_4_8471 = ((d_2_8473 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8472 = (bx_3933 + (d_2_8473 as f64));;
                y_4_8468 = 1;;
                'l6: while ((y_4_8468 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8472)), (by_3934 + (y_4_8468 as f64)), (0.72 - ((0.5 * (y_4_8468 as f64)) / len_3935)), &f_3914);
                    k_7_8458 = i64f(m::round(xx_2_8472));;
                    xx_2_8472 = (xx_2_8472 + (v_4_8471 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8472)) - k_7_8458)).abs() > 1) && ((y_4_8468 as f64) < len_3935)) {
                        self.f_put_606((k_7_8458 + d_2_8473), (by_3934 + (y_4_8468 as f64)), (0.66 - ((0.5 * (y_4_8468 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8468 = y_4_8468 + 1;
                }
            }
            i_3_8475 = i_3_8475 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S16>, bh_3951: f64, mask_3954: &Arr<f64>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7139: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !tr(mask_3954.getf((((y_3969 as f64) * bw_3950) + (x_3968 as f64)))))) {
            return;
        }
        j_7139 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7139; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7139) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7139 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7139 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7139 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7139 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S16>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Arr<f64>) {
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
        let mut q_2_8485: f64 = f64::NAN;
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
                    q_2_8485 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8485)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8485)), (hb_3965 + ((246.0 - hb_3965) * q_2_8485)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S16>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Arr<f64>) {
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
        let mut e_2_8487: f64 = f64::NAN;
        let mut R_2_8488: f64 = f64::NAN;
        let mut x_3_8491: f64 = f64::NAN;
        let mut x_4_8492: f64 = f64::NAN;
        let mut v_3_8494: f64 = f64::NAN;
        let mut v_4_8495: f64 = f64::NAN;
        let mut v_5_8496: f64 = f64::NAN;
        let mut v_6_8497: f64 = f64::NAN;
        let mut v_7_8498: f64 = f64::NAN;
        let mut v_8_8499: f64 = f64::NAN;
        let mut y_3_8501: f64 = f64::NAN;
        let mut y_4_8502: f64 = f64::NAN;
        let mut E_2_8504: R<S32> = <R<S32>>::u();
        let mut q_2_8505: f64 = f64::NAN;
        let mut p_3_8507: f64 = f64::NAN;
        let mut j_3_8510: f64 = f64::NAN;
        let mut i_3_8514: f64 = f64::NAN;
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
            R_2_8488 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8494 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8488);;
                if (v_3_8494 > 0.0) {
                    v_3_8494 = (v_3_8494 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8494) * v_3_8494)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8501 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8501 < h_3985) && ((y_3_8501 + Y_3987) < f_3974.y1_.get())) && ((y_3_8501 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8501 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8491 = xa_4000;;
            'l4: while (x_3_8491 < xb_4001) {
                'c4: {
                    e_2_8487 = 0.0;;
                    if ((x_3_8491 < 0.0) || (x_3_8491 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8491 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8491 < 0.0) { (((y_3_8501 * L_4006) - 1.0) - x_3_8491) } else { (((y_3_8501 * M_4007) + x_3_8491) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8487 = E_4005.m_.r().getf((if (x_3_8491 < 0.0) { (-1.0 - x_3_8491) } else { (x_3_8491 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8501 * w_3984) + x_3_8491);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8491 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8491));;
                            } else {
                                if (x_3_8491 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8491 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8501 + Y_3987) * bw_3976) + x_3_8491) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !tr(mask_3981.getf(j_3995))) {
                        break 'c4;
                    }
                    v_4_8495 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8487 != 0.0) {
                        v_4_8495 = (v_4_8495 + ((E_4005.v_.r().getf(q_3997) - v_4_8495) * e_2_8487));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8491 + 50.0)) * m_3982.gy_.r().getf(y_3_8501));;
                        v_4_8495 = (v_4_8495 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8495))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8496 = ((((i64f(m::floor(((v_4_8495 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8496 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8496 = 7.99;;
                        }
                        k_3996 = (v_5_8496 - ((i32f(v_5_8496) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8496) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8495) | i32i(0));;
                        v_4_8495 = (v_4_8495 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8495 } else { (if (v_4_8495 > 0.68) { ((v_4_8495 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8497 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8497 = (v_6_8497 + ((hz_4010.get(0) - v_6_8497) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8497 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8498 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8498 = (v_7_8498 + ((hz_4010.get(1) - v_7_8498) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8498 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8499 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8499 = (v_8_8499 + ((hz_4010.get(2) - v_8_8499) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8499 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8491 = x_3_8491 + 1.0;
            }
            y_3_8501 = y_3_8501 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8502 = f_3974.y0_.get();;
            'l5: while (y_4_8502 < Y_3987) {
                x_4_8492 = f_3974.x0_.get();;
                'l6: while (x_4_8492 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8507 = (x_4_8492 - (X_3986 as f64));;
                        if ((p_3_8507 < (-L_4006)) || (p_3_8507 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8507 < 0.0) || (p_3_8507 >= w_3984)) {
                            E_2_8504 = m_3982.en_.r().get((if (p_3_8507 < 0.0) { 0 } else { 1 }));;
                            q_2_8505 = (if (p_3_8507 < 0.0) { (-1.0 - p_3_8507) } else { (p_3_8507 - w_3984) });;
                            if ((E_2_8504.k_.r().getf(q_2_8505) * m_3982.a_.r().get(E_2_8504.p_.r().getif(q_2_8505))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8507) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8510 = (((y_4_8502 * bw_3976) + x_4_8492) * 3.0);;
                        if (mask_3981.clone().some() && !tr(mask_3981.getf((j_3_8510 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8514 = (((Y_3987 * bw_3976) + x_4_8492) * 3.0);;
                        buf_3975.setif(j_3_8510, buf_3975.getif(i_3_8514));;
                        buf_3975.setif((j_3_8510 + 1.0), buf_3975.getif((i_3_8514 + 1.0)));;
                        buf_3975.setif((j_3_8510 + 2.0), buf_3975.getif((i_3_8514 + 2.0)));;
                    }
                    x_4_8492 = x_4_8492 + 1.0;
                }
                y_4_8502 = y_4_8502 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_evOf_161(&self, c_1464: &R<S9>, ident_1465: Sym) -> R<S1> {
        let mut S_1466: R<S6> = <R<S6>>::u();
        let mut a_1467: R<S1> = <R<S1>>::u();
        S_1466 = c_1464.st_.r().ev_.get();
        a_1467 = (if S_1466.clone().some() { S_1466.act_.get() } else { <R<S1>>::u() });
        return (if (a_1467.clone().some() && (a_1467.d_.r().id_.get() == ident_1465)) { a_1467.clone() } else { <R<S1>>::u() });
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150(p_1389, 0.0, a_1390) * (1.0 - self.f_smooth01_150(p_1389, b_1391, 1.0)));
    }

    fn f_skyPart_977(&self, A0_6894: &Arr<f64>, A1_6895: &Arr<f64>, A2_6896: &Arr<f64>, sx_6938: &Cell<f64>, du_6905: f64, ni_6906: f64, g_6903: &R<S15>, aO_6913: f64, aS_6915: f64, aH_6916: f64, aG_6914: f64, st_6876: &R<S8>, t_6872: f64, page_6885: Sym, dt_6873: f64, w_6909: f64, fl_6930: f64, fx_6931: f64, c_6869: &R<S9>) {
        let mut i_7011: i64 = 0;
        let mut n_7013: f64 = f64::NAN;
        let mut x_7014: i64 = 0;
        let mut y_7015: i64 = 0;
        let mut e_7016: R<S1> = <R<S1>>::u();
        let mut q_7017: f64 = f64::NAN;
        let mut sy_7018: f64 = f64::NAN;
        let mut sv_7019: f64 = f64::NAN;
        let mut rs_7020: RngF = <RngF>::u();
        let mut ma_7021: f64 = f64::NAN;
        let mut my_7022: i64 = 0;
        let mut FC_7023: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut cl_7024: R<S23> = <R<S23>>::u();
        let mut y_2_9795: i64 = 0;
        let mut y_3_9796: f64 = f64::NAN;
        let mut q_3_9798: f64 = f64::NAN;
        let mut q_4_9799: f64 = f64::NAN;
        let mut q_5_9800: f64 = f64::NAN;
        let mut q_6_9801: f64 = f64::NAN;
        let mut n_3_9803: f64 = f64::NAN;
        let mut i_3_9806: i64 = 0;
        let mut i_4_9807: i64 = 0;
        let mut i_5_9808: i64 = 0;
        let mut x_3_9810: i64 = 0;
        let mut x_4_9811: i64 = 0;
        y_7015 = 0;;
        'l1: while (y_7015 < 48) {
            q_7017 = ((y_7015 as f64) / 31.0);;
            self.f_rect_617(0.0, (y_7015 as f64), 128.0, 1.0, &(if (q_7017 < 0.5) { self.f_mix_4(&A0_6894, &A1_6895, (q_7017 * 2.0)) } else { self.f_mix_4(&A1_6895, &A2_6896, m::min(1.0, ((q_7017 - 0.5) * 2.0))) }), f64::NAN);
            y_7015 = y_7015 + 1;
        }
        sx_6938.set(self.f_lerp_3_0(77, 70, (du_6905 + ni_6906)));;
        sy_7018 = (self.f_lerp_3_0(15, 26, du_6905) + (ni_6906 * 28.0));
        sv_7019 = (self.f_clamp_2_0((g_6903.d[3].get() + ((du_6905 * (((aO_6913 + aS_6915) + aH_6916) + aG_6914)) * 0.4)), 0, 1) * (1.0 - ni_6906));
        sv_7019 = (sv_7019 * st_6876.dfa_.get());;
        if (sv_7019 > 0.03) {
            q_3_9798 = du_6905;;
            self.f_lite_975(sx_6938.get(), sy_7018, (17.0 + (16.0 * du_6905)), (13.0 + (5.0 * du_6905)), (sv_7019 * (0.3 + (0.5 * du_6905))), 1.0, (0.8 - (0.2 * du_6905)), (0.45 - (0.3 * du_6905)));
            if (g_6903.d[3].get() > 0.25) {
                self.f_disc_620(i64f(m::round(sx_6938.get())), i64f(m::round(sy_7018)), 5, &self.f_mix_4(&Arr::of(vec![255.0, 233.0, 160.0]), &Arr::of(vec![255.0, 156.0, 80.0]), q_3_9798), ((0.35 * g_6903.d[3].get()) * st_6876.dfa_.get()));
                self.f_disc_620(i64f(m::round(sx_6938.get())), i64f(m::round(sy_7018)), 4, &self.f_mix_4(&Arr::of(vec![255.0, 242.0, 176.0]), &Arr::of(vec![255.0, 212.0, 112.0]), q_3_9798), (m::min(1.0, (g_6903.d[3].get() * 1.2)) * st_6876.dfa_.get()));
            }
        }
        if (ni_6906 > 0.03) {
            n_7013 = self.f_clamp_2_0(((ni_6906 * (g_6903.d[3].get() - (g_6903.d[4].get() * 0.5))) + ((aG_6914 * ni_6906) * 0.4)), 0, 1);;
            if (n_7013 > 0.03) {
                rs_7020 = RngF::of(12.0);
                i_7011 = 0;;
                'l2: while (i_7011 < 60) {
                    x_7014 = i64f(m::floor((rs_7020.clone().next() * 128.0)));;
                    y_2_9795 = (1 + i64f(m::floor((rs_7020.clone().next() * 26.0))));;
                    q_4_9799 = (0.4 + (rs_7020.clone().next() * 0.6));;
                    self.f_px_616_0(x_7014, y_2_9795, (if (q_4_9799 > 0.88) { [255.0, 255.0, 255.0] } else { [184.0, 200.0, 255.0] }), (((n_7013 * q_4_9799) * (0.8 + (0.2 * m::sin(((t_6872 * 0.7) + (q_4_9799 * 40.0)))))) * (if self.f_inZone_140_0(x_7014, y_2_9795) { 0.45 } else { 1.0 })));
                    i_7011 = i_7011 + 1;
                }
            }
            ma_7021 = ((ni_6906 * g_6903.d[3].get()) * st_6876.dfa_.get());
            my_7022 = i64f(m::round((15.0 + ((1.0 - ni_6906) * 22.0))));
            if (ma_7021 > 0.03) {
                self.f_lite_975(77.0, (my_7022 as f64), 17.0, 14.0, (ma_7021 * 0.35), 0.5, 0.7, 1.0);
                self.f_disc_620(77, my_7022, 4, &Arr::of(vec![255.0, 248.0, 224.0]), ma_7021);
                self.f_rect_617(75.0, ((my_7022 - 1) as f64), 2.0, 2.0, &Arr::of(vec![228.0, 220.0, 200.0]), ma_7021);
                self.f_px_616_0(79, (my_7022 + 1), [228.0, 220.0, 200.0], ma_7021);
            }
        }
        if (g_6903.d[5].get() > 0.03) {
            i_3_9806 = 0;;
            'l3: while (i_3_9806 < 3) {
                x_3_9810 = 0;;
                'l4: while (x_3_9810 < 128) {
                    q_5_9800 = (m::sin(((((x_3_9810 as f64) + (st_6876.dr_.get() * 0.7)) * 0.043) + ((i_3_9806 as f64) * 2.3))) + (0.35 * m::sin((((x_3_9810 as f64) * 0.021) - (i_3_9806 as f64)))));;
                    if (q_5_9800 > (-0.1)) {
                        self.f_vl_619_0(x_3_9810, ((5 + (i_3_9806 * 6)) + i64f(m::round((m::sin((((x_3_9810 as f64) * 0.03) + (i_3_9806 as f64))) * 1.2)))), (if (q_5_9800 > 0.55) { 3 } else { 2 }), &(if ((i_3_9806 % 2) != 0) { self.f_mix_4(&A1_6895, &self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &A2_6896, du_6905), 0.32) } else { self.f_mix_4(&A0_6894, &Arr::of(vec![64.0, 80.0, 108.0]), 0.2) }), ((g_6903.d[5].get() * 0.55) * m::min(1.0, ((q_5_9800 + 0.1) * 1.6))));
                    }
                    x_3_9810 = x_3_9810 + 1;
                }
                i_3_9806 = i_3_9806 + 1;
            }
        }
        FC_7023 = (if (page_6885 == Sym(82)) { Arr::<[f64; 2]>::of(vec![[0.0, 40.0], [1.0, 84.0], [0.0, -14.0]]) } else { (if (page_6885 == Sym(89)) { Arr::<[f64; 2]>::of(vec![[2.0, 44.0], [1.0, 96.0]]) } else { (if (page_6885 == Sym(69)) { Arr::<[f64; 2]>::of(vec![[1.0, 88.0]]) } else { (if (page_6885 == Sym(74)) { Arr::<[f64; 2]>::of(vec![[1.0, 50.0]]) } else { Arr::<[f64; 2]>::of(vec![]) }) }) }) });
        i_4_9807 = 0;;
        'l5: while (i_4_9807 < 3) {
            'c5: {
                cl_7024 = st_6876.cl_.r().get(i_4_9807);
                if (!cl_7024.clone().some()) {
                    { let t0 = st_6876.cl_.get(); let t1 = i_4_9807; let t2 = { let a_ = R::new(S23 { x_: Cell::new((if FC_7023.get(i_4_9807).some() { (FC_7023.at(i_4_9807)[1] + 1e-7) } else { 200.0 })), s_: Cell::new((if FC_7023.get(i_4_9807).some() { FC_7023.at(i_4_9807)[0] } else { 0.0 })) }); cl_7024 = a_.clone(); a_ }; t0.set(t1, t2); };
                }
                {  let t3 = cl_7024.x_.get(); let t4 = (t3 + (dt_6873 * (((1.6 + (w_6909 * 7.0)) * (1.0 - ((i_4_9807 as f64) * 0.2))) + ((if (i_4_9807 < FC_7023.len()) { 0 } else { 9 }) as f64)))); cl_7024.x_.set(t4);  };
                if (cl_7024.x_.get() > 130.0) {
                    if ((i_4_9807 < FC_7023.len()) && (st_6876.age_.get() > ((2 + (i_4_9807 * 3)) as f64))) {
                        cl_7024.x_.set(-38.0);;
                        cl_7024.s_.set(FC_7023.at(i_4_9807)[0]);;
                    } else {
                        cl_7024.x_.set(200.0);;
                        break 'c5;
                    }
                }
                n_3_9803 = self.f_clamp_2_0(g_6903.d[3].get(), 0, 1);;
                self.f_rowsAt_901_0(&self.g_FAIR_6279.getf(cl_7024.s_.get()), i64f(m::round(cl_7024.x_.get())), (vg(&([6.0, 12.0, 9.0]), i_4_9807) - ((if (cl_7024.s_.get() == 2.0) { 3 } else { 0 }) as f64)), &{ let t5: Arr<f64> = self.f_mix_4(&A1_6895, &self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 212.0, 156.0]), du_6905), &self.f_mix_4(&A1_6895, &Arr::of(vec![200.0, 212.0, 255.0]), 0.45), ni_6906), (0.3 + (0.7 * n_3_9803))); let t6: Arr<f64> = self.f_mix_4(&A1_6895, &self.f_mix_4(&self.f_mix_4(&Arr::of(vec![220.0, 232.0, 248.0]), &self.f_mix_4(&A1_6895, &Arr::of(vec![224.0, 136.0, 112.0]), 0.35), du_6905), &self.f_mix_4(&A1_6895, &Arr::of(vec![136.0, 152.0, 216.0]), 0.4), ni_6906), (0.3 + (0.7 * n_3_9803))); let t7: Arr<f64> = self.f_mix_4(&A1_6895, &self.f_mix_4(&self.f_mix_4(&Arr::of(vec![180.0, 200.0, 232.0]), &self.f_mix_4(&A1_6895, &Arr::of(vec![140.0, 92.0, 132.0]), 0.4), du_6905), &self.f_mix_4(&A0_6894, &A1_6895, 0.6), ni_6906), (0.3 + (0.7 * n_3_9803))); R::new(S33 { d: [JC::new(t5), JC::new(t6), JC::new(t7)], x: Default::default() }) }, f64::NAN);
            }
            i_4_9807 = i_4_9807 + 1;
        }
        if tr(st_6876.sfr_.r().on_.get()) {
            self.f_draw_610(&st_6876.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.f_clamp_2_0(((1.0 - du_6905) - ni_6906), 0, 1), du_6905, ni_6906], &Arr::<Arr<f64>>::of(vec![A0_6894.clone(), A1_6895.clone(), A2_6896.clone()]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (g_6903.d[4].get() > 0.03) {
            x_4_9811 = 0;;
            'l6: while (x_4_9811 < 128) {
                y_3_9796 = (-8.0 + (g_6903.d[4].get() * (((34.0 - ((x_4_9811 as f64) * 0.12)) + (m::sin((((x_4_9811 as f64) * 0.075) + (t_6872 * 0.06))) * 2.0)) + (m::sin((((x_4_9811 as f64) * 0.19) + 1.0)) * 0.8))));;
                q_6_9801 = ((fl_6930 * 0.5) * m::max(0.0, (1.0 - (m::abs(((x_4_9811 as f64) - fx_6931)) / 34.0))));;
                if (y_3_9796 > 0.0) {
                    self.f_vl_619_0(x_4_9811, 0, i64f(m::round(y_3_9796)), &self.f_mix_4(&self.f_mix_4(&A0_6894, &Arr::of(vec![12.0, 16.0, 32.0]), 0.14), &Arr::of(vec![216.0, 200.0, 255.0]), q_6_9801), f64::NAN);
                    self.f_vl_619_0(x_4_9811, i64f(m::round(y_3_9796)), 2, &self.f_mix_4(&self.f_mix_4(&A0_6894, &A1_6895, 0.5), &Arr::of(vec![232.0, 220.0, 255.0]), q_6_9801), f64::NAN);
                }
                x_4_9811 = x_4_9811 + 1;
            }
        }
        if (fl_6930 > 0.01) {
            self.f_lite_975(fx_6931, 22.0, 54.0, 20.0, (fl_6930 * 0.22), 0.8, 0.7, 0.9);
        }
        e_7016 = self.f_evOf_161(&c_6869, Sym(146));;
        if e_7016.clone().some() {
            i_5_9808 = 0;;
            'l7: while (i_5_9808 < 12) {
                self.f_px_616_2(((104.0 - (e_7016.p_.get() * 40.0)) + (i_5_9808 as f64)), ((6.0 + (e_7016.p_.get() * 9.0)) - ((i_5_9808 as f64) * 0.25)), [255.0, 255.0, 255.0], ((self.f_env_151(e_7016.p_.get(), 0.15, 0.7) * (1.0 - ((i_5_9808 as f64) / 12.0))) * (1.0 - g_6903.d[5].get())));
                i_5_9808 = i_5_9808 + 1;
            }
        }
    }

    fn f_T_973(&self, h_6992: &Arr<f64>, mT_6933: &NMap<Arr<f64>>, lt_6899: &Arr<f64>) -> Arr<f64> {
        let mut v_6993: Arr<f64> = <Arr<f64>>::u();
        if (mT_6933.get(ckey(&h_6992.clone().slice(f64::NAN, f64::NAN).arr3()))).some() {
            return mT_6933.get(ckey(&h_6992.clone().slice(f64::NAN, f64::NAN).arr3()));
        }
        v_6993 = self.f_C_1(&h_6992);
        return { let t0 = h_6992.clone(); let t1 = Arr::<f64>::of(vec![(255.min((i32f(((v_6993.get(0) * lt_6899.get(0)) / 200.0)) | i32i(0))) as f64), (255.min((i32f(((v_6993.get(1) * lt_6899.get(1)) / 200.0)) | i32i(0))) as f64), (255.min((i32f(((v_6993.get(2) * lt_6899.get(2)) / 200.0)) | i32i(0))) as f64)]); mT_6933.set(ckey(&t0.slice(f64::NAN, f64::NAN).arr3()), t1.clone()); t1 };
    }

    fn f_vl_619_1(&self, x_4109: i64, y_4110: f64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617((x_4109 as f64), y_4110, 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_clamp_2_2(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_7184: Arr<f64> = <Arr<f64>>::u();
        c_2_7184 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_2(i64f(m::round((c_2_7184.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_2(i64f(m::round((c_2_7184.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_2(i64f(m::round((c_2_7184.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_warmL_976(&self, cx_7005: f64, cy_7006: i64, rx_7007: i64, ry_7008: i64, gg_7009: f64) {
        self.f_lite_975(cx_7005, (cy_7006 as f64), (rx_7007 as f64), (ry_7008 as f64), gg_7009, 1.1, 0.64, 0.14);
    }

    fn f_blend_940_0(&self, b_6582: i64, c_6583: &Arr<f64>, a_6584: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = b_6582; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6583.get(0) - (l_g_fb_5.geti(b_6582) as f64)) * a_6584)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (b_6582 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6583.get(1) - (l_g_fb_5.geti((b_6582 + 1)) as f64)) * a_6584)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (b_6582 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6583.get(2) - (l_g_fb_5.geti((b_6582 + 2)) as f64)) * a_6584)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_fogBlit_945(&self, al_6674: f64, y0_6675: i64, y1_6676: i64, sd_6677: f64, fc_6678: &Arr<f64>, t_6679: f64) {
        let l_g_fsx_6324 = self.g_fsx_6324.sl();
        let mut X_6680: i64 = 0;
        let mut Y_6681: i64 = 0;
        let mut b_6682: i64 = 0;
        let mut a_6683: f64 = f64::NAN;
        let mut sY_6684: f64 = f64::NAN;
        let mut X_2_9668: i64 = 0;
        X_6680 = 0;;
        'l1: while (X_6680 < 64) {
            l_g_fsx_6324.set(X_6680, (0.16 * m::sin(((((X_6680 as f64) * 0.1) + (sd_6677 * 2.0)) + (t_6679 * 0.3)))));;
            X_6680 = X_6680 + 1;
        }
        Y_6681 = y0_6675;;
        'l2: while (Y_6681 < y1_6676) {
            sY_6684 = m::sin(((((Y_6681 as f64) * 0.17) - (t_6679 * 0.12)) + sd_6677));
            b_6682 = ((Y_6681 * 128) * 3);;
            X_2_9668 = 0;;
            'l3: while (X_2_9668 < 64) {
                a_6683 = (al_6674 * (0.88 + (l_g_fsx_6324.get(X_2_9668) * sY_6684)));;
                if (a_6683 > 0.97) {
                    a_6683 = 0.97;;
                }
                self.f_blend_940_0(b_6682, &fc_6678, a_6683);
                self.f_blend_940_0((b_6682 + 3), &fc_6678, a_6683);
                X_2_9668 = X_2_9668 + 1; b_6682 = (b_6682 + 6);;
            }
            Y_6681 = Y_6681 + 1;
        }
    }

    fn f_fogR_978(&self, al_7025: f64, y0_7026: i64, y1_7027: i64, sd_7028: f64, g_6903: &R<S15>, fc_6939: &Arr<f64>, t_6872: f64) {
        let mut al_7025 = al_7025;
        al_7025 = (al_7025 * g_6903.d[7].get());;
        if (al_7025 >= 0.02) {
            self.f_fogBlit_945(al_7025, y0_7026, y1_7027, sd_7028, &fc_6939, t_6872);
        }
    }

    fn f_hl_618_1(&self, x_4104: f64, y_4105: i64, w_4106: f64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, (y_4105 as f64), w_4106, 1.0, &c_4107, a_4108);
    }

    fn f_px_616_4(&self, x_4082: f64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8516: i64 = 0;
        let mut y_2_8517: i64 = 0;
        x_2_8516 = self.f_fl__615(x_4082);;
        y_2_8517 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8516 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8516 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8517 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8517 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8517 * 128) + x_2_8516) * 3);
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

    fn f_shade_972(&self, X_6990: i64, aP_6911: f64, st_6876: &R<S8>) -> f64 {
        let mut u_6991: f64 = f64::NAN;
        if (aP_6911 < 0.02) {
            return 0.0;
        }
        u_6991 = (((((X_6990 as f64) - st_6876.sd_.get()) % 64.0) + 64.0) % 64.0);
        return (aP_6911 * (self.f_smooth01_150(u_6991, 0.0, 6.0) - self.f_smooth01_150(u_6991, 26.0, 32.0)));
    }

    fn f_lawnBlit_941(&self, m_6585: &R<S13>, sn_6586: &Arr<f64>, l1_6587: &Arr<f64>, pth_6588: &Arr<f64>, pud_6589: &Arr<f64>, pv_6590: f64, sh_6591: &Arr<f64>, SH_6592: &Arr<f64>, ev_6593: f64, lit_6594: &Arr<f64>, sx_6595: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6596: i64 = 0;
        let mut hw_6597: f64 = f64::NAN;
        let mut sk_6598: i64 = 0;
        let mut wd_6599: f64 = f64::NAN;
        let mut x_6600: i64 = 0;
        let mut i_6601: i64 = 0;
        let mut b_6602: i64 = 0;
        let mut c_6603: Arr<f64> = <Arr<f64>>::u();
        let mut q_6604: f64 = f64::NAN;
        let mut q_3_9638: f64 = f64::NAN;
        y_6596 = 35;
        'l1: while (y_6596 < 48) {
            hw_6597 = (4.0 + (((y_6596 - 35) as f64) * 0.9));
            sk_6598 = (i32f(((((y_6596 - 40) as f64) * 0.8) + 8.0)) | i32i(0));
            wd_6599 = (5.0 + (((y_6596 - 35) as f64) * 1.8));
            x_6600 = 0;
            'l2: while (x_6600 < 128) {
                i_6601 = ((y_6596 * 128) + x_6600);
                b_6602 = (i_6601 * 3);
                c_6603 = (if (((x_6600 - 70).abs() as f64) < hw_6597) { pth_6588.clone() } else { (if (m_6585.ln_.r().get(i_6601) > 0.6) { l1_6587.clone() } else { sn_6586.clone() }) });
                if (((pv_6590 < 1.74) && (y_6596 > 37)) && (m_6585.pn_.r().get(i_6601) > pv_6590)) {
                    c_6603 = pud_6589.clone();;
                }
                l_g_fb_5.set(b_6602, c_6603.get(0));;
                l_g_fb_5.set((b_6602 + 1), c_6603.get(1));;
                l_g_fb_5.set((b_6602 + 2), c_6603.get(2));;
                if sh_6591.clone().some() {
                    q_6604 = sh_6591.get((x_6600 + sk_6598));;
                    if (q_6604 > 0.01) {
                        self.f_blend_940_0(b_6602, &SH_6592, (q_6604 * 0.8));
                    }
                }
                if (ev_6593 > 0.03) {
                    q_3_9638 = (1.0 - (m::abs(((x_6600 as f64) - sx_6595)) / wd_6599));;
                    if (q_3_9638 > 0.0) {
                        self.f_blend_940_0(b_6602, &lit_6594, (ev_6593 * m::min(1.0, (q_3_9638 * 1.7))));
                    }
                }
                x_6600 = x_6600 + 1;
            }
            y_6596 = y_6596 + 1;
        }
    }

    fn f_hl_618_3(&self, x_4104: f64, y_4105: f64, w_4106: f64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, y_4105, w_4106, 1.0, &c_4107, a_4108);
    }

    fn f_lerp_3_1(&self, a_321: i64, b_322: f64, t_323: f64) -> f64 {
        return ((a_321 as f64) + ((b_322 - (a_321 as f64)) * t_323));
    }

    fn f_tline_654(&self, x0_4468: i64, y0_4469: i64, x1_4470: f64, y1_4471: i64, th_4472: i64, col_4473: &Arr<f64>) {
        let mut n_4474: i64 = 0;
        let mut i_4475: i64 = 0;
        let mut h_4476: f64 = f64::NAN;
        n_4474 = (i64f(m::ceil(m::max(m::abs((x1_4470 - (x0_4468 as f64))), ((y1_4471 - y0_4469).abs() as f64)))) * 2);
        h_4476 = ((th_4472 as f64) / 2.0);
        i_4475 = 0;;
        'l1: while (i_4475 <= n_4474) {
            self.f_rect_617((i64f(m::round(((self.f_lerp_3_1(x0_4468, x1_4470, ((i_4475 as f64) / (n_4474 as f64))) - h_4476) + 0.01))) as f64), (i64f(m::round(((self.f_lerp_3_0(y0_4469, y1_4471, ((i_4475 as f64) / (n_4474 as f64))) - h_4476) + 0.01))) as f64), (th_4472 as f64), (th_4472 as f64), &col_4473, f64::NAN);
            i_4475 = i_4475 + 1;
        }
    }

    fn f_px_616_5(&self, x_4082: i64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8516: i64 = 0;
        let mut y_2_8517: i64 = 0;
        x_2_8516 = self.f_fl__615((x_4082 as f64));;
        y_2_8517 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8516 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8516 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8517 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8517 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8517 * 128) + x_2_8516) * 3);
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

    fn f_rowsAt_901_1(&self, S_6344: &Arr<Sym>, x_6345: i64, y_6346: i64, P_6347: &R<S34>, sh_6348: f64) {
        let mut j_6349: i64 = 0;
        let mut r_6350: Sym = Sym(0);
        let mut o_6351: i64 = 0;
        let mut i_6352: i64 = 0;
        let mut c_6353: Arr<f64> = <Arr<f64>>::u();
        j_6349 = 0;
        'l1: while (j_6349 < S_6344.len()) {
            r_6350 = S_6344.get(j_6349);
            o_6351 = (x_6345 + (if tr(sh_6348) { i64f(m::round((sh_6348 * m::pow((1.0 - ((j_6349 as f64) / (S_6344.len() as f64))), 1.3)))) } else { 0 }));
            i_6352 = 0;
            'l2: while (i_6352 < self.st.len(r_6350)) {
                c_6353 = P_6347.dg(self.st.char_at(r_6350, (i_6352 as f64)));
                if c_6353.clone().some() {
                    self.f_px_616_5((o_6351 + i_6352), (y_6346 + j_6349), &c_6353, f64::NAN);
                }
                i_6352 = i_6352 + 1;
            }
            j_6349 = j_6349 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_anon_980(&self, bend_6926: f64, t_6872: f64, w_6909: f64, bl2_6949: &Arr<f64>, bal_6948: &Arr<f64>, bl3_6950: &Arr<f64>, mT_6933: &NMap<Arr<f64>>, lt_6899: &Arr<f64>, g_6903: &R<S15>, wh_6940: &Arr<f64>) {
        let mut s2_7033: f64 = f64::NAN;
        let mut P_7034: R<S34> = <R<S34>>::u();
        let mut tb_7035: Arr<f64> = <Arr<f64>>::u();
        let mut i_7176: i64 = 0;
        let mut j_7177: i64 = 0;
        let mut q_7178: i64 = 0;
        s2_7033 = ((bend_6926 * 0.75) + (m::sin((t_6872 * 1.1)) * (0.4 + (w_6909 * 0.6))));
        P_7034 = { let t0: Arr<f64> = bl2_6949.clone(); let t1: Arr<f64> = bal_6948.clone(); let t2: Arr<f64> = bl3_6950.clone(); R::new(S34 { d: [JC::new(t0), JC::new(t1), JC::new(t2)], x: Default::default() }) };
        tb_7035 = self.f_T_973(&Arr::of(vec![164.0, 132.0, 132.0]), &mT_6933, &lt_6899);
        self.f_tline_654(48, 41, (48.0 + (s2_7033 * 0.3)), 27, 2, &tb_7035);
        self.f_rowsAt_901_1(&self.g_TREE_6278, 38, 15, &P_7034, s2_7033);
        if (g_6903.d[6].get() > 0.15) {
            i_7176 = 0;;
            'l1: while (i_7176 < 22) {
                j_7177 = 0;;
                'l2: while (j_7177 < 12) {
                    if (self.st.char_at(self.g_TREE_6278.get(j_7177), (i_7176 as f64)) != Sym(48)) {
                        q_7178 = ((38 + i_7176) + i64f(m::round((s2_7033 * m::pow((1.0 - ((j_7177 as f64) / 15.0)), 1.3)))));;
                        self.f_vl_619_0(q_7178, (15 + j_7177), (if (g_6903.d[6].get() > 0.6) { 2 } else { 1 }), &wh_6940, self.f_clamp_2_3(((g_6903.d[6].get() * 1.8) - (self.f_hsh_84_0(i_7176) * 0.6)), 0.0, 1.0));
                        break 'l2;
                    }
                    j_7177 = j_7177 + 1;
                }
                i_7176 = i_7176 + 1;
            }
        }
    }

    fn f_dens_984(&self, a_7084: f64) -> f64 {
        return (if (a_7084 < 0.02) { 0.0 } else { a_7084 });
    }

    fn f_inZone_140_1(&self, x_1314: f64, y_1315: f64) -> bool {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_7586: i64 = 0;
        let mut y_2_7587: i64 = 0;
        x_2_7586 = i64f(m::floor(x_1314));;
        y_2_7587 = i64f(m::floor(y_1315));;
        return (((((x_2_7586 >= 0) && (y_2_7587 >= 0)) && (x_2_7586 < 128)) && (y_2_7587 < 64)) && (l_g_ZONE_130.geti(((y_2_7587 * 128) + x_2_7586)) == 1));
    }

    fn f_blend_940_1(&self, b_6582: f64, c_6583: &Arr<f64>, a_6584: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = b_6582; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((c_6583.get(0) - (l_g_fb_5.getif(b_6582) as f64)) * a_6584)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (b_6582 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((c_6583.get(1) - (l_g_fb_5.getif((b_6582 + 1.0)) as f64)) * a_6584)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (b_6582 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((c_6583.get(2) - (l_g_fb_5.getif((b_6582 + 2.0)) as f64)) * a_6584)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_roofBlit_942(&self, m_6605: &R<S13>, sr_6606: f64, sl_6607: f64, run_6608: f64, aD_6609: f64, t_6610: f64, off_6611: i64, sb_6612: &Arr<f64>, held_6613: f64, snE_6614: &Arr<f64>, hush_6615: &Arr<f64>, slc_6616: &Arr<f64>, wtr_6617: &Arr<f64>, wt2_6618: &Arr<f64>) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut i_6619: i64 = 0;
        let mut L_6620: i64 = 0;
        let mut ip_6621: f64 = f64::NAN;
        let mut ir_6622: f64 = f64::NAN;
        let mut sd_6623: f64 = f64::NAN;
        let mut n_6624: f64 = f64::NAN;
        let mut q_6625: f64 = f64::NAN;
        let mut b_6626: f64 = f64::NAN;
        let mut k_6627: f64 = f64::NAN;
        let mut a_6628: f64 = f64::NAN;
        let mut q_3_9646: f64 = f64::NAN;
        let mut n_3_9648: f64 = f64::NAN;
        i_6619 = 0;
        L_6620 = m_6605.pos_.r().len();
        'l1: while (i_6619 < L_6620) {
            'c1: {
                ip_6621 = m_6605.ip_.r().get(i_6619);
                ir_6622 = m_6605.ir_.r().get(i_6619);
                sd_6623 = m_6605.sd_.r().get(i_6619);
                b_6626 = m_6605.pos_.r().get(i_6619);
                k_6627 = ((sd_6623 * 2.0) + ((if (ir_6622 > 7.0) { 1 } else { 0 }) as f64));
                a_6628 = (if (l_g_ZONE_130.getif(b_6626) != 0) { 0.86 } else { 0.95 });
                b_6626 = (b_6626 * 3.0);;
                if (sr_6606 > 0.02) {
                    q_6625 = sb_6612.getf(k_6627);;
                    n_6624 = m_6605.nz_.r().atf(ip_6621).get((i32f((ir_6622 + (sd_6623 * 9.0))) & i32i(31)));;
                    if (if (held_6613 == k_6627) { ((ip_6621 / 64.0) >= q_6625) } else { (n_6624 < (((sr_6606 * 1.1) + 0.02) - (q_6625 * 1.15))) }) {
                        self.f_blend_940_1(b_6626, &(if (if (held_6613 == k_6627) { ((ip_6621 / 64.0) < (q_6625 + 0.05)) } else { (n_6624 > (((sr_6606 * 1.1) - 0.03) - (q_6625 * 1.15))) }) { snE_6614.clone() } else { hush_6615.clone() }), a_6628);
                        break 'c1;
                    }
                }
                if (sl_6607 > 0.02) {
                    n_3_9648 = m_6605.nz_.r().at((i32f(((ip_6621 - (off_6611 as f64)) + 6400.0)) & i32i(63))).get((i32f(((ir_6622 * 2.0) + (sd_6623 * 9.0))) & i32i(31)));;
                    if (n_3_9648 < (sl_6607 * 0.42)) {
                        self.f_blend_940_1(b_6626, &(if (n_3_9648 > (sl_6607 * 0.36)) { snE_6614.clone() } else { slc_6616.clone() }), 0.86);
                        break 'c1;
                    }
                }
                if ((run_6608 > 0.02) && (m_6605.rv_.r().get(i_6619) > (0.35 - (aD_6609 * 0.5)))) {
                    q_3_9646 = ((m::sin((m_6605.rp_.r().get(i_6619) - (t_6610 * 7.0))) * 0.5) + 0.5);;
                    self.f_blend_940_1(b_6626, &(if (q_3_9646 > 0.5) { wtr_6617.clone() } else { wt2_6618.clone() }), ((run_6608 * 0.42) * q_3_9646));
                }
            }
            i_6619 = i_6619 + 1;
        }
    }

    fn f_arch_922(&self, a_6535: f64, r_6536: f64) -> [f64; 2] {
        return [(70.0 + ((36.0 * r_6536) * m::cos(a_6535))), (34.0 - ((6.0 + (19.0 * m::sin(a_6535))) * r_6536))];
    }

    fn f_inA_917(&self, x_6504: i64, y_6505: i64) -> bool {
        let mut u_6506: f64 = f64::NAN;
        let mut v_6507: f64 = f64::NAN;
        u_6506 = (((x_6504 - 70) as f64) / 35.5);
        v_6507 = (((28 - y_6505) as f64) / 19.0);
        return (if (y_6505 < 23) { (((u_6506 * u_6506) + (v_6507 * v_6507)) < 1.0) } else { ((((y_6505 > 24) && (y_6505 < 44)) && (x_6504 > 35)) && (x_6504 < 105)) });
    }

    fn f_put_918(&self, x_6508: f64, y_6509: f64, b_6510: f64, a_6511: f64, best_6493: &Ta<f32>, al_6494: &Ta<f32>) {
        let mut k_6512: i64 = 0;
        let mut x_2_9585: i64 = 0;
        let mut y_2_9586: i64 = 0;
        x_2_9585 = i64f(m::round(x_6508));;
        y_2_9586 = i64f(m::round(y_6509));;
        if !self.f_inA_917(x_2_9585, y_2_9586) {
            return;
        }
        k_6512 = ((y_2_9586 * 128) + x_2_9585);
        if (b_6510 < best_6493.get(k_6512)) {
            best_6493.set(k_6512, b_6510);;
        }
        if (a_6511 > al_6494.get(k_6512)) {
            al_6494.set(k_6512, a_6511);;
        }
    }

    fn f_frostMap_916(&self) -> Arr<f64> {
        let mut o_6492: Arr<f64> = <Arr<f64>>::u();
        let mut best_6493: Ta<f32> = <Ta<f32>>::u();
        let mut al_6494: Ta<f32> = <Ta<f32>>::u();
        let mut x_6495: i64 = 0;
        let mut y_6496: i64 = 0;
        let mut n_6497: i64 = 0;
        let mut L_6498: Arr<f64> = <Arr<f64>>::u();
        let mut p_6501: [f64; 2] = <[f64; 2]>::u();
        let mut d_6502: f64 = f64::NAN;
        let mut w_6503: f64 = f64::NAN;
        let mut n_2_9575: i64 = 0;
        let mut n_3_9576: i64 = 0;
        let mut n_4_9577: i64 = 0;
        let mut n_5_9578: i64 = 0;
        let mut n_6_9579: i64 = 0;
        let mut d_2_9582: f64 = f64::NAN;
        if self.g_FRP_6307.get().some() {
            return self.g_FRP_6307.get();
        }
        o_6492 = Arr::<f64>::of(vec![]);
        best_6493 = (Ta::<f32>::new(((128 * 64) as f64))).fill(9.0, f64::NAN, f64::NAN);
        al_6494 = Ta::<f32>::new(((128 * 64) as f64));
        L_6498 = Arr::<f64>::of(vec![]);
        n_6497 = 0;;
        'l1: while (n_6497 <= 160) {
            p_6501 = self.f_arch_922((((n_6497 as f64) * 3.141592653589793) / 160.0), 1.0);
            let _ = { let t0 = L_6498.clone(); t0.push(p_6501[0]); t0.push(p_6501[1]); t0.len() };
            n_6497 = n_6497 + 1;
        }
        n_2_9575 = 34;;
        'l2: while (n_2_9575 < 107) {
            let _ = { let t1 = L_6498.clone(); t1.push((n_2_9575 as f64)); t1.push(23.0); t1.len() };
            n_2_9575 = n_2_9575 + 1;
        }
        n_3_9576 = 24;;
        'l3: while (n_3_9576 < 44) {
            let _ = { let t2 = L_6498.clone(); t2.push(58.0); t2.push((n_3_9576 as f64)); t2.push(82.0); t2.push((n_3_9576 as f64)); t2.push(70.0); t2.push((n_3_9576 as f64)); t2.push(34.0); t2.push((n_3_9576 as f64)); t2.push(106.0); t2.push((n_3_9576 as f64)); t2.len() };
            n_3_9576 = n_3_9576 + 1;
        }
        n_4_9577 = 0;;
        'l4: while (n_4_9577 < 13) {
            let _ = { let t3 = L_6498.clone(); t3.push((54.0 - ((n_4_9577 as f64) * 0.4))); t3.push((23.0 - ((n_4_9577 as f64) * 0.85))); t3.push((86.0 + ((n_4_9577 as f64) * 0.4))); t3.push((23.0 - ((n_4_9577 as f64) * 0.85))); t3.len() };
            n_4_9577 = n_4_9577 + 1;
        }
        y_6496 = 9;;
        'l5: while (y_6496 < 44) {
            x_6495 = 34;;
            'l6: while (x_6495 < 107) {
                d_6502 = 99.0;
                n_5_9578 = 0;;
                'l7: while (n_5_9578 < L_6498.len()) {
                    d_6502 = m::min(d_6502, (((L_6498.get(n_5_9578) - (x_6495 as f64)) * (L_6498.get(n_5_9578) - (x_6495 as f64))) + ((L_6498.get((n_5_9578 + 1)) - (y_6496 as f64)) * (L_6498.get((n_5_9578 + 1)) - (y_6496 as f64)))));;
                    n_5_9578 = (n_5_9578 + 2);;
                }
                d_2_9582 = m::sqrt(d_6502);;
                w_6503 = (((1.5 + (1.3 * m::sin((((x_6495 as f64) * 0.31) + ((y_6496 as f64) * 0.17))))) + (0.9 * m::sin(((((x_6495 as f64) * 0.83) - ((y_6496 as f64) * 0.6)) + 1.0)))) + (self.f_hsh_84_1((((x_6495 as f64) * 1.7) + ((y_6496 as f64) * 3.1))) * 0.7));
                if (y_6496 > 24) {
                    w_6503 = (w_6503 - 0.6);;
                }
                if (d_2_9582 < w_6503) {
                    self.f_put_918((x_6495 as f64), (y_6496 as f64), (d_2_9582 * 0.12), (0.95 - (d_2_9582 * 0.16)), &best_6493, &al_6494);
                }
                x_6495 = x_6495 + 1;
            }
            y_6496 = y_6496 + 1;
        }
        (Arr::<[f64; 5]>::of(vec![[40.0, 20.0, (-0.25), 11.0, 0.07], [44.0, 15.0, 0.75, 13.0, (-0.1)], [50.0, 12.0, 0.35, 9.0, 0.11], [58.0, 10.0, 0.95, 12.0, (-0.13)], [53.0, 22.0, (-0.5), 14.0, (-0.07)], [66.0, 9.0, 0.5, 8.0, 0.15], [64.0, 22.0, (-0.35), 7.0, (-0.16)], [78.0, 9.0, 2.5, 7.0, (-0.16)], [83.0, 10.0, 2.0, 14.0, 0.09], [79.0, 22.0, (-2.8), 9.0, 0.12], [87.0, 22.0, (-2.55), 12.0, 0.08], [91.0, 12.0, 2.7, 10.0, (-0.12)], [97.0, 15.0, 2.35, 13.0, 0.1], [101.0, 21.0, (-2.9), 10.0, (-0.05)], [59.0, 43.0, -1.0, 10.0, 0.1], [59.0, 32.0, (-0.4), 6.0, 0.16], [81.0, 43.0, (-2.3), 12.0, (-0.09)], [81.0, 30.0, 2.8, 6.0, (-0.17)], [57.0, 42.0, (-2.4), 9.0, 0.12], [83.0, 42.0, (-0.7), 9.0, (-0.13)], [70.0, 26.0, 0.6, 7.0, 0.14], [69.0, 25.0, 2.7, 6.0, (-0.18)]])).for_each(|b0_: [f64; 5], b1_: i64| { let mut f_6513: [f64; 5] = b0_; let mut n_6514: i64 = b1_;         let mut x_6515: f64 = f64::NAN;
        let mut y_6516: f64 = f64::NAN;
        let mut a_6517: f64 = f64::NAN;
        let mut i_6518: i64 = 0;
        let mut j_6519: i64 = 0;
        let mut s_6520: i64 = 0;
        let mut m_6521: f64 = f64::NAN;
        let mut u_6522: f64 = f64::NAN;
        let mut j_3_9591: i64 = 0;
        x_6515 = f_6513[0];
        y_6516 = f_6513[1];
        a_6517 = f_6513[2];
        i_6518 = 0;;
        'l8: while ((i_6518 as f64) < f_6513[3]) {
            u_6522 = ((i_6518 as f64) / f_6513[3]);;
            self.f_put_918(x_6515, y_6516, (0.15 + (u_6522 * 0.8)), (0.95 - (u_6522 * 0.5)), &best_6493, &al_6494);
            s_6520 = (if (f_6513[4] > 0.0) { (-1) } else { 1 });;
            m_6521 = ((1.0 - u_6522) * (2.6 + (self.f_hsh_84_0(((n_6514 * 3) + i_6518)) * 3.0)));;
            if (((i_6518 + n_6514) % 3) == 0) {
                j_6519 = 1;;
                'l9: while ((j_6519 as f64) < m_6521) {
                    self.f_put_918((x_6515 + (m::cos((a_6517 + ((s_6520 as f64) * (0.95 - ((j_6519 as f64) * 0.09))))) * (j_6519 as f64))), (y_6516 + (m::sin((a_6517 + ((s_6520 as f64) * (0.95 - ((j_6519 as f64) * 0.09))))) * (j_6519 as f64))), ((0.2 + (u_6522 * 0.8)) + ((j_6519 as f64) * 0.04)), ((0.85 - (u_6522 * 0.4)) - ((j_6519 as f64) * 0.09)), &best_6493, &al_6494);
                    j_6519 = j_6519 + 1;
                }
            }
            if ((((i_6518 + n_6514) % 5) == 2) && (u_6522 < 0.6)) {
                j_3_9591 = 1;;
                'l10: while (j_3_9591 < 3) {
                    self.f_put_918((x_6515 + (m::cos((a_6517 - ((s_6520 as f64) * 0.8))) * (j_3_9591 as f64))), (y_6516 + (m::sin((a_6517 - ((s_6520 as f64) * 0.8))) * (j_3_9591 as f64))), (0.25 + u_6522), (0.6 - (u_6522 * 0.3)), &best_6493, &al_6494);
                    j_3_9591 = j_3_9591 + 1;
                }
            }
            x_6515 = (x_6515 + m::cos(a_6517));;
            y_6516 = (y_6516 + m::sin(a_6517));;
            a_6517 = (a_6517 + (f_6513[4] * (0.6 + (u_6522 * 1.2))));;
            i_6518 = i_6518 + 1;
        }
 });
        n_6_9579 = 0;;
        'l11: while (n_6_9579 < (128 * 64)) {
            if (al_6494.get(n_6_9579) > 0.05) {
                let _ = { let t4 = o_6492.clone(); t4.push((n_6_9579 as f64)); t4.push(best_6493.get(n_6_9579)); t4.push(al_6494.get(n_6_9579)); t4.len() };
            }
            n_6_9579 = n_6_9579 + 1;
        }
        return { let a_ = o_6492.clone(); self.g_FRP_6307.set(a_.clone()); a_ };
    }

    fn f_frostBlit_920(&self, g_6523: f64, c_6524: &Arr<f64>, b_6525: &Arr<f64>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut F_6526: Arr<f64> = <Arr<f64>>::u();
        let mut i_6527: i64 = 0;
        let mut p_6528: f64 = f64::NAN;
        let mut q_6529: f64 = f64::NAN;
        F_6526 = self.f_frostMap_916();
        i_6527 = 0;;
        'l1: while (i_6527 < F_6526.len()) {
            'c1: {
                q_6529 = ((g_6523 - F_6526.get((i_6527 + 1))) * 6.0);;
                if (q_6529 <= 0.0) {
                    break 'c1;
                }
                p_6528 = (F_6526.get(i_6527) * 3.0);;
                self.f_blend_940_1(p_6528, &(if (((l_g_fb_5.getif(p_6528) + l_g_fb_5.getif((p_6528 + 1.0))) + l_g_fb_5.getif((p_6528 + 2.0))) > 600) { b_6525.clone() } else { c_6524.clone() }), (F_6526.get((i_6527 + 2)) * (if (q_6529 > 1.0) { 1.0 } else { q_6529 })));
            }
            i_6527 = (i_6527 + 3);;
        }
    }

    fn f_glassPart_982(&self, st_6876: &R<S8>, dt_6873: f64, page_6885: Sym, Ah_6957: &Cell<f64>, aD_6919: f64, aS_6915: f64, w_6909: f64, A2_6896: &Arr<f64>, ni_6906: f64, t_6872: f64, SN_6897: &Arr<f64>, A0_6894: &Arr<f64>, A1_6895: &Arr<f64>, g_6903: &R<S15>, m_6874: &R<S13>, first_6884: bool, mT_6933: &NMap<Arr<f64>>, lt_6899: &Arr<f64>, aW_6912: f64, du_6905: f64, wh_6940: &Arr<f64>) {
        let mut i_7044: i64 = 0;
        let mut j_7045: i64 = 0;
        let mut n_7046: f64 = f64::NAN;
        let mut x_7047: f64 = f64::NAN;
        let mut y_7048: f64 = f64::NAN;
        let mut q_7050: R<S25> = <R<S25>>::u();
        let mut P0_7051: Arr<R<S25>> = <Arr<R<S25>>>::u();
        let mut Aw_7052: f64 = f64::NAN;
        let mut As_7053: f64 = f64::NAN;
        let mut nr_7055: i64 = 0;
        let mut sl_7056: f64 = f64::NAN;
        let mut cr_7057: Arr<f64> = <Arr<f64>>::u();
        let mut len_7058: i64 = 0;
        let mut P1_7059: Arr<R<S25>> = <Arr<R<S25>>>::u();
        let mut ns_7060: i64 = 0;
        let mut hush_7061: Arr<f64> = <Arr<f64>>::u();
        let mut snE_7062: Arr<f64> = <Arr<f64>>::u();
        let mut slc_7063: Arr<f64> = <Arr<f64>>::u();
        let mut wtr_7064: Arr<f64> = <Arr<f64>>::u();
        let mut wt2_7065: Arr<f64> = <Arr<f64>>::u();
        let mut run_7066: f64 = f64::NAN;
        let mut sN_7067: i64 = 0;
        let mut sF_7068: f64 = f64::NAN;
        let mut held_7069: f64 = f64::NAN;
        let mut nd_7070: i64 = 0;
        let mut GD_7071: Arr<R<S25>> = <Arr<R<S25>>>::u();
        let mut dh_7072: Arr<f64> = <Arr<f64>>::u();
        let mut ap_7073: [f64; 2] = <[f64; 2]>::u();
        let mut s1_7074: i64 = 0;
        let mut p0_7075: f64 = f64::NAN;
        let mut r0_7076: f64 = f64::NAN;
        let mut b0_7077: f64 = f64::NAN;
        let mut a0_7078: [f64; 2] = <[f64; 2]>::u();
        let mut As2_7079: f64 = f64::NAN;
        let mut on9_7080: bool = false;
        let mut out_7081: f64 = f64::NAN;
        let mut frs_7082: f64 = f64::NAN;
        let mut i_2_9822: i64 = 0;
        let mut i_3_9823: i64 = 0;
        let mut i_4_9824: i64 = 0;
        let mut i_5_9825: i64 = 0;
        let mut i_6_9826: i64 = 0;
        let mut i_7_9827: i64 = 0;
        let mut q_3_9829: R<S25> = <R<S25>>::u();
        let mut q_4_9830: R<S25> = <R<S25>>::u();
        let mut q_5_9831: f64 = f64::NAN;
        let mut q_6_9832: f64 = f64::NAN;
        let mut q_7_9833: f64 = f64::NAN;
        let mut q_8_9834: i64 = 0;
        let mut j_3_9836: i64 = 0;
        let mut j_4_9837: i64 = 0;
        let mut x_3_9839: f64 = f64::NAN;
        let mut x_4_9840: f64 = f64::NAN;
        let mut x_5_9841: i64 = 0;
        let mut y_3_9843: f64 = f64::NAN;
        let mut y_4_9844: f64 = f64::NAN;
        let mut n_3_9846: i64 = 0;
        let mut n_4_9847: i64 = 0;
        P0_7051 = { let t0 = st_6876.pp_.get(); if t0.some() { t0 } else { {  let t1 = self.f_grid_642(110, 983); st_6876.pp_.set(t1.clone()); t1 } } };
        Aw_7052 = self.f_es_969(Sym(148), ((if (re_test("[RDS]", &self.st.str(page_6885)) || (page_6885 == Sym(71))) { 1 } else { 0 }) as f64), 0.62, &st_6876, dt_6873);
        As_7053 = self.f_es_969(Sym(149), (if (page_6885 == Sym(80)) { 1.0 } else { (if (page_6885 == Sym(71)) { 0.4 } else { 0.0 }) }), 0.62, &st_6876, dt_6873);
        Ah_6957.set(self.f_es_969(Sym(150), ((if (page_6885 == Sym(74)) { 1 } else { 0 }) as f64), 0.62, &st_6876, dt_6873));;
        nr_7055 = i64f(m::round((self.f_dens_984(Aw_7052) * ((26.0 + (60.0 * aD_6919)) + (34.0 * aS_6915)))));
        sl_7056 = (0.06 + (w_6909 * 0.5));
        cr_7057 = self.f_mix_4(&self.f_mix_4(&A2_6896, &Arr::of(vec![255.0, 255.0, 255.0]), 0.55), &Arr::of(vec![168.0, 200.0, 255.0]), (ni_6906 * 0.4));
        len_7058 = (4 + i64f(m::round(((3.0 * aD_6919) + (2.0 * aS_6915)))));
        i_7044 = 0;;
        'l1: while (i_7044 < 110) {
            q_7050 = P0_7051.get(i_7044);;
            {  let t2 = q_7050.y_.get(); let t3 = (t2 + (((82.0 + (q_7050.z_.get() * 34.0)) * (1.0 + (0.3 * aD_6919))) * dt_6873)); q_7050.y_.set(t3);  };
            {  let t4 = q_7050.x_.get(); let t5 = (t4 + (((82.0 + (q_7050.z_.get() * 34.0)) * sl_7056) * dt_6873)); q_7050.x_.set(t5);  };
            if (q_7050.y_.get() > 50.0) {
                {  let t6 = q_7050.y_.get(); let t7 = (t6 - 54.0); q_7050.y_.set(t7);  };
                {  let t8 = (((self.f_hsh_84_1((((i_7044 as f64) * 2.3) + (i64f(m::floor((t_6872 * 7.0))) as f64))) * (134.0 + (40.0 * sl_7056))) - 6.0) - (40.0 * sl_7056)); q_7050.x_.set(t8); };
            }
            if (i_7044 < nr_7055) {
                j_7045 = 0;;
                'l2: while (j_7045 < len_7058) {
                    self.f_px_616_1((q_7050.x_.get() - ((j_7045 as f64) * sl_7056)), (q_7050.y_.get() - (j_7045 as f64)), &cr_7057, (((0.3 + (0.35 * q_7050.z_.get())) * (1.0 - ((j_7045 as f64) / ((len_7058 + 2) as f64)))) * (if self.f_inZone_140_1(q_7050.x_.get(), q_7050.y_.get()) { 0.6 } else { 1.0 })));
                    j_7045 = j_7045 + 1;
                }
            }
            i_7044 = i_7044 + 1;
        }
        P1_7059 = { let t9 = st_6876.p1_.get(); if t9.some() { t9 } else { {  let t10 = self.f_grid_642(64, 985); st_6876.p1_.set(t10.clone()); t10 } } };
        ns_7060 = i64f(m::round((self.f_dens_984(As_7053) * 64.0)));
        i_2_9822 = 0;;
        'l3: while (i_2_9822 < 64) {
            q_3_9829 = P1_7059.get(i_2_9822);;
            {  let t11 = q_3_9829.y_.get(); let t12 = (t11 + ((5.0 + (q_3_9829.z_.get() * 6.0)) * dt_6873)); q_3_9829.y_.set(t12);  };
            {  let t13 = q_3_9829.x_.get(); let t14 = (t13 + ((0.6 + (w_6909 * 12.0)) * dt_6873)); q_3_9829.x_.set(t14);  };
            if (q_3_9829.y_.get() > 48.0) {
                {  let t15 = q_3_9829.y_.get(); let t16 = (t15 - 50.0); q_3_9829.y_.set(t16);  };
                {  let t17 = ((self.f_hsh_84_1((((i_2_9822 as f64) * 2.1) + (i64f(m::floor(t_6872)) as f64))) * 134.0) - 4.0); q_3_9829.x_.set(t17); };
            }
            if (q_3_9829.x_.get() > 132.0) {
                {  let t18 = q_3_9829.x_.get(); let t19 = (t18 - 136.0); q_3_9829.x_.set(t19);  };
            }
            if (i_2_9822 < ns_7060) {
                x_7047 = (q_3_9829.x_.get() + (m::sin(((t_6872 * 0.8) + (i_2_9822 as f64))) * 1.5));;
                if (q_3_9829.z_.get() > 0.45) {
                    self.f_rect_617(x_7047, q_3_9829.y_.get(), 2.0, 2.0, &Arr::of(vec![255.0, 255.0, 255.0]), (if self.f_inZone_140_1(x_7047, q_3_9829.y_.get()) { 0.6 } else { 1.0 }));
                } else {
                    self.f_px_616_2(x_7047, q_3_9829.y_.get(), [255.0, 255.0, 255.0], 0.85);
                }
            }
            i_2_9822 = i_2_9822 + 1;
        }
        hush_7061 = self.f_mix_4(&self.f_mix_4(&SN_6897, &A0_6894, 0.3), &Arr::of(vec![255.0, 255.0, 255.0]), 0.12);
        snE_7062 = self.f_mix_4(&hush_7061, &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        slc_7063 = self.f_mix_4(&self.f_mix_4(&A1_6895, &SN_6897, 0.6), &Arr::of(vec![255.0, 255.0, 255.0]), 0.1);
        wtr_7064 = self.f_mix_4(&self.f_mix_4(&A1_6895, &A2_6896, 0.5), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        wt2_7065 = self.f_mix_4(&A0_6894, &A1_6895, 0.6);
        run_7066 = (Aw_7052 * ((0.42 + (0.75 * aD_6919)) + (0.4 * aS_6915)));
        if !st_6876.sb_.get().some() {
            st_6876.sb_.set(Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0]));;
        }
        sN_7067 = i64f(m::floor((st_6876.c_.get() / 5.0)));
        sF_7068 = (st_6876.c_.get() - ((sN_7067 * 5) as f64));
        i_3_9823 = 0;;
        'l4: while (i_3_9823 < 4) {
            if (((((sN_7067 % 4) as f64) == vg(&([2.0, 0.0, 3.0, 1.0]), i_3_9823)) && (g_6903.d[0].get() > 0.7)) && (sF_7068 < 2.0)) {
                st_6876.sb_.r().set(i_3_9823, m::min(1.1, (st_6876.sb_.r().get(i_3_9823) + (dt_6873 / (1.9 - (0.9 * st_6876.sb_.r().get(i_3_9823)))))));;
            } else {
                st_6876.sb_.r().set(i_3_9823, m::max(0.0, (st_6876.sb_.r().get(i_3_9823) - (dt_6873 / 9.0))));;
            }
            i_3_9823 = i_3_9823 + 1;
        }
        held_7069 = (if ((sF_7068 < 2.0) && (g_6903.d[0].get() > 0.7)) { vg(&([1.0, 3.0, 0.0, 2.0]), (sN_7067 % 4)) } else { -1.0 });
        if (((g_6903.d[0].get() > 0.02) || (g_6903.d[1].get() > 0.02)) || (run_7066 > 0.02)) {
            self.f_roofBlit_942(&m_6874, g_6903.d[0].get(), g_6903.d[1].get(), run_7066, aD_6919, t_6872, i64f(m::floor((st_6876.c_.get() * 3.0))), &st_6876.sb_.get(), held_7069, &snE_7062, &hush_7061, &slc_7063, &wtr_7064, &wt2_7065);
        }
        nd_7070 = i64f(m::round((self.f_es_969(Sym(151), ((if re_test("[RDSE]", &self.st.str(page_6885)) { 1 } else { 0 }) as f64), 0.5, &st_6876, dt_6873) * 34.0)));
        GD_7071 = { let t20 = st_6876.gd_.get(); if t20.some() { t20 } else { {  let t21 = self.f_grid_642(34, 986); st_6876.gd_.set(t21.clone()); t21 } } };
        dh_7072 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![196.0, 216.0, 255.0]), (ni_6906 * 0.6));
        i_4_9824 = 0;;
        'l5: while (i_4_9824 < 34) {
            'c5: {
                q_4_9830 = GD_7071.get(i_4_9824);;
                {  let t22 = q_4_9830.p_.get(); let t23 = (t22 + (((q_4_9830.v_.get() * dt_6873) * (1.0 + aD_6919)) * (if (m::sin(((t_6872 * 1.3) + (i_4_9824 as f64))) > (-0.2)) { 1.3 } else { 0.15 }))); q_4_9830.p_.set(t23);  };
                if (q_4_9830.p_.get() > 1.0) {
                    q_4_9830.p_.set(0.0);;
                    {  let t24 = (36.0 + (self.f_hsh_84_1(((i_4_9824 as f64) + t_6872)) * 68.0)); q_4_9830.x_.set(t24); };
                }
                if (i_4_9824 >= nd_7070) {
                    break 'c5;
                }
                if !tr(q_4_9830.r_.get()) {
                    y_7048 = (14.0 + (q_4_9830.p_.get() * 30.0));;
                    j_3_9836 = 0;;
                    'l6: while (j_3_9836 < 5) {
                        self.f_px_616_1(q_4_9830.x_.get(), (y_7048 - (j_3_9836 as f64)), &dh_7072, (0.75 - ((j_3_9836 as f64) * 0.14)));
                        j_3_9836 = j_3_9836 + 1;
                    }
                    self.f_px_616_1((q_4_9830.x_.get() + 1.0), y_7048, &dh_7072, 0.8);
                } else {
                    n_7046 = ((3.141592653589793 / 2.0) + (((((if ((i_4_9824 % 2) != 0) { 1 } else { (-1) }) as f64) * q_4_9830.p_.get()) * 3.141592653589793) / 2.0));;
                    j_4_9837 = 0;;
                    'l7: while (j_4_9837 < 4) {
                        ap_7073 = self.f_arch_922((n_7046 - ((((if ((i_4_9824 % 2) != 0) { 1 } else { (-1) }) * j_4_9837) as f64) * 0.05)), q_4_9830.r_.get());
                        self.f_px_616_1(ap_7073[0], ap_7073[1], &dh_7072, ((0.8 - ((j_4_9837 as f64) * 0.18)) * (if self.f_inZone_140_1(ap_7073[0], ap_7073[1]) { 0.6 } else { 1.0 })));
                        j_4_9837 = j_4_9837 + 1;
                    }
                }
            }
            i_4_9824 = i_4_9824 + 1;
        }
        if (Ah_6957.get() > 0.03) {
            i_5_9825 = 0;;
            'l8: while ((i_5_9825 as f64) < (22.0 * Ah_6957.get())) {
                q_5_9831 = ((t_6872 * (0.55 + (self.f_hsh_84_0(i_5_9825) * 0.25))) + self.f_hsh_84_1(((i_5_9825 as f64) * 3.7)));;
                n_3_9846 = i64f(m::floor(q_5_9831));;
                q_5_9831 = (q_5_9831 - (n_3_9846 as f64));;
                s1_7074 = (if (self.f_hsh_84_1(((i_5_9825 as f64) + ((n_3_9846 as f64) * 1.3))) > 0.5) { 1 } else { (-1) });
                p0_7075 = (0.1 + (self.f_hsh_84_0(((i_5_9825 * 2) + n_3_9846)) * 0.5));
                r0_7076 = (1.02 + (self.f_hsh_84_0(((i_5_9825 * 5) + n_3_9846)) * 0.7));
                b0_7077 = (if (q_5_9831 < 0.2) { ((0.2 - q_5_9831) * 130.0) } else { ((m::abs(m::sin(((q_5_9831 - 0.2) * 9.5))) * 6.0) * (1.0 - q_5_9831)) });
                a0_7078 = self.f_arch_922(((3.141592653589793 / 2.0) - ((((s1_7074 as f64) * (p0_7075 + (m::max(0.0, (q_5_9831 - 0.2)) * 0.6))) * 3.141592653589793) / 2.0)), r0_7076);
                self.f_rect_617((a0_7078[0] + (if (q_5_9831 < 0.2) { ((-(0.2 - q_5_9831)) * 12.0) } else { 0.0 })), ((a0_7078[1] - b0_7077) - 1.0), 2.0, 2.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                i_5_9825 = i_5_9825 + 1;
            }
        }
        As2_7079 = self.f_am_970(Sym(85), &st_6876, dt_6873, page_6885);
        i_6_9826 = 0;;
        'l9: while (i_6_9826 < 9) {
            'c9: {
                q_6_9832 = ((t_6872 * 0.11) + self.f_hsh_84_1(((i_6_9826 as f64) * 5.1)));;
                n_4_9847 = i64f(m::floor(q_6_9832));;
                q_6_9832 = (q_6_9832 - (n_4_9847 as f64));;
                on9_7080 = ((As2_7079 > 0.6) && (page_6885 == Sym(85)));
                if (!on9_7080 && !(st_6876.ls_.get().some() && tr(st_6876.ls_.r().get((i_6_9826 as f64))))) {
                    break 'c9;
                }
                st_6876.ls_.set({ let t25 = st_6876.ls_.get(); if t25.some() { t25 } else { <NMap<f64>>::of() } });;
                if (st_6876.ls_.r().get((i_6_9826 as f64)) != ((n_4_9847 + 1) as f64)) {
                    if (!on9_7080 || ((q_6_9832 > 0.12) && !first_6884)) {
                        if (q_6_9832 < 0.9) {
                            if tr(st_6876.ls_.r().get((i_6_9826 as f64))) {
                                st_6876.ls_.r().set((i_6_9826 as f64), 0.0);;
                            }
                            break 'c9;
                        }
                    }
                    st_6876.ls_.r().set((i_6_9826 as f64), ((n_4_9847 + 1) as f64));;
                }
                x_3_9839 = (38.0 + (self.f_hsh_84_1((((i_6_9826 as f64) * 3.7) + (n_4_9847 as f64))) * 62.0));;
                y_3_9843 = (13.0 + (self.f_hsh_84_1((((i_6_9826 as f64) * 2.9) + ((n_4_9847 as f64) * 1.7))) * 26.0));;
                if (q_6_9832 < 0.05) {
                    x_3_9839 = (x_3_9839 - ((0.05 - q_6_9832) * 900.0));;
                    y_3_9843 = (y_3_9843 - ((0.05 - q_6_9832) * 200.0));;
                } else {
                    if (q_6_9832 > 0.93) {
                        x_3_9839 = (x_3_9839 + ((q_6_9832 - 0.93) * 1000.0));;
                        y_3_9843 = (y_3_9843 - ((q_6_9832 - 0.93) * 260.0));;
                    } else {
                        y_3_9843 = (y_3_9843 + ((q_6_9832 - 0.05) * 5.0));;
                    }
                }
                self.f_rect_617(x_3_9839, y_3_9843, 3.0, 2.0, &self.f_T_973(&(Arr::<Arr<f64>>::of(vec![Arr::of(vec![232.0, 160.0, 80.0]), Arr::of(vec![124.0, 192.0, 104.0]), Arr::of(vec![224.0, 120.0, 80.0])])).get((i_6_9826 % 3)), &mT_6933, &lt_6899), f64::NAN);
                self.f_px_616_1((x_3_9839 + ((if ((i_6_9826 % 2) != 0) { 3 } else { (-1) }) as f64)), (y_3_9843 + ((i_6_9826 % 2) as f64)), &self.f_T_973(&Arr::of(vec![216.0, 144.0, 88.0]), &mT_6933, &lt_6899), f64::NAN);
            }
            i_6_9826 = i_6_9826 + 1;
        }
        out_7081 = m::max(aW_6912, (As2_7079 * 0.9));
        if (out_7081 > 0.3) {
            i_7_9827 = 0;;
            'l10: while (i_7_9827 < 12) {
                'c10: {
                    q_7_9833 = (((t_6872 * (0.32 + (self.f_hsh_84_0(i_7_9827) * 0.16))) + self.f_hsh_84_1(((i_7_9827 as f64) * 9.1))) % 1.0);;
                    if (((i_7_9827 as f64) / 12.0) > out_7081) {
                        break 'c10;
                    }
                    x_4_9840 = (24.0 + (q_7_9833 * 92.0));;
                    y_4_9844 = ((16.0 + (self.f_hsh_84_1(((i_7_9827 as f64) * 4.7)) * 24.0)) - (m::sin(((q_7_9833 * 5.0) + (i_7_9827 as f64))) * 6.0));;
                    if ((x_4_9840 > 34.0) && (x_4_9840 < 105.0)) {
                        self.f_rect_617(x_4_9840, y_4_9844, ((if (m::sin(((t_6872 * 7.0) + (i_7_9827 as f64))) > 0.0) { 3 } else { 2 }) as f64), 2.0, &self.f_T_973(&(if ((i_7_9827 % 3) != 0) { Arr::of(vec![255.0, 184.0, 88.0]) } else { Arr::of(vec![160.0, 212.0, 104.0]) }), &mT_6933, &lt_6899), f64::NAN);
                    }
                }
                i_7_9827 = i_7_9827 + 1;
            }
        }
        frs_7082 = self.f_es_969(Sym(152), (if (page_6885 == Sym(80)) { 1.15 } else { (if (page_6885 == Sym(71)) { 0.35 } else { 0.0 }) }), 0.16, &st_6876, dt_6873);
        if (frs_7082 > 0.05) {
            self.f_frostBlit_920((frs_7082 * (0.94 + (0.06 * m::sin((st_6876.c_.get() * 0.3))))), &self.f_mix_4(&self.f_mix_4(&Arr::of(vec![244.0, 252.0, 255.0]), &Arr::of(vec![255.0, 224.0, 216.0]), (du_6905 * 0.6)), &Arr::of(vec![180.0, 212.0, 255.0]), (ni_6906 * 0.7)), &self.f_mix_4(&Arr::of(vec![120.0, 168.0, 236.0]), &Arr::of(vec![124.0, 152.0, 224.0]), du_6905));
        }
        if (g_6903.d[6].get() > 0.1) {
            x_5_9841 = 34;;
            'l11: while (x_5_9841 < 107) {
                q_8_9834 = i64f(m::round((g_6903.d[6].get() * ((2.2 + (1.4 * m::sin(((x_5_9841 as f64) * 0.16)))) + (if ((x_5_9841 - 70).abs() < 12) { -1.0 } else { 0.6 })))));;
                if (q_8_9834 > 0) {
                    self.f_vl_619_0(x_5_9841, (44 - q_8_9834), q_8_9834, &self.f_mix_4(&SN_6897, &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), f64::NAN);
                    self.f_px_616_5(x_5_9841, (44 - q_8_9834), &wh_6940, f64::NAN);
                }
                x_5_9841 = x_5_9841 + 1;
            }
        }
    }

    fn f_R_974(&self, h_6994: &Arr<f64>, l_6995: f64, s_6996: f64, lr_6901: &Arr<f64>, wm_6924: [f64; 3], ls_6902: &Arr<f64>) -> Arr<f64> {
        let mut h_2_9792: Arr<f64> = <Arr<f64>>::u();
        let mut l_2_9793: f64 = f64::NAN;
        let mut s_2_9794: f64 = f64::NAN;
        h_2_9792 = self.f_C_1(&h_6994);;
        l_2_9793 = (if l_6995.is_nan() { 0.5 } else { l_6995 });;
        s_2_9794 = { let t0 = s_6996; if tr(t0) { t0 } else { 0.0 } };;
        return Arr::<f64>::of(vec![(255.min((i32f((h_2_9792.get(0) * (((lr_6901.get(0) / 200.0) + (wm_6924[0] * l_2_9793)) + ((ls_6902.get(0) / 200.0) * s_2_9794)))) | i32i(0))) as f64), (255.min((i32f((h_2_9792.get(1) * (((lr_6901.get(1) / 200.0) + (wm_6924[1] * l_2_9793)) + ((ls_6902.get(1) / 200.0) * s_2_9794)))) | i32i(0))) as f64), (255.min((i32f((h_2_9792.get(2) * (((lr_6901.get(2) / 200.0) + (wm_6924[2] * l_2_9793)) + ((ls_6902.get(2) / 200.0) * s_2_9794)))) | i32i(0))) as f64)]);
    }

    fn f_b_988(&self, x_7093: f64, y_7094: f64, c_7095: f64, seen_7088: &NMap<f64>, o_7087: &Arr<Arr<f64>>) {
        let mut z_7096: i64 = 0;
        let mut x_2_9858: i64 = 0;
        let mut y_2_9859: i64 = 0;
        x_2_9858 = i64f(m::round(x_7093));;
        y_2_9859 = i64f(m::round(y_7094));;
        if ((((x_2_9858 < 0) || (y_2_9859 < 0)) || (x_2_9858 >= 128)) || (y_2_9859 >= 52)) {
            return;
        }
        z_7096 = ((y_2_9859 * 128) + x_2_9858);
        if !((seen_7088.get((z_7096 as f64))).is_nan()) {
            if tr(c_7095) {
                o_7087.atf(seen_7088.get((z_7096 as f64))).set(1, 1.0);;
            }
            return;
        }
        seen_7088.set((z_7096 as f64), (o_7087.len() as f64));;
        let _ = o_7087.push(Arr::<f64>::of(vec![(z_7096 as f64), c_7095]));
    }

    fn f_anon_987(&self) -> Arr<Arr<f64>> {
        let mut o_7087: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut seen_7088: NMap<f64> = <NMap<f64>>::u();
        let mut a_7090: f64 = f64::NAN;
        let mut r_7091: f64 = f64::NAN;
        let mut j_7092: i64 = 0;
        let mut y_7179: f64 = f64::NAN;
        let mut x_7180: i64 = 0;
        let mut y_3_9856: i64 = 0;
        let mut y_4_9857: i64 = 0;
        o_7087 = Arr::<Arr<f64>>::of(vec![]);
        seen_7088 = <NMap<f64>>::of();
        (Arr::<[f64; 2]>::of(vec![[1.8, 1.0], [1.33, 0.0], [1.0, 1.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut f_7097: [f64; 2] = b0_;         let mut p_7098: [f64; 2] = <[f64; 2]>::u();
        r_7091 = f_7097[0];;
        a_7090 = 0.0;;
        'l1: while (a_7090 <= 3.141592653589793) {
            p_7098 = self.f_arch_922(a_7090, r_7091);
            self.f_b_988(p_7098[0], p_7098[1], f_7097[1], &seen_7088, &o_7087);
            if (r_7091 > 1.5) {
                self.f_b_988(p_7098[0], (p_7098[1] + 1.0), 1.0, &seen_7088, &o_7087);
            }
            a_7090 = (a_7090 + 0.005);;
        }
        y_7179 = (34.0 - (6.0 * r_7091));;
        'l2: while (y_7179 < (34.0 + (10.0 * r_7091))) {
            self.f_b_988((70.0 - (36.0 * r_7091)), y_7179, f_7097[1], &seen_7088, &o_7087);
            self.f_b_988((70.0 + (36.0 * r_7091)), y_7179, f_7097[1], &seen_7088, &o_7087);
            if (r_7091 > 1.5) {
                self.f_b_988(((70.0 - (36.0 * r_7091)) + 1.0), y_7179, 1.0, &seen_7088, &o_7087);
                self.f_b_988(((70.0 + (36.0 * r_7091)) - 1.0), y_7179, 1.0, &seen_7088, &o_7087);
            }
            y_7179 = y_7179 + 1.0;
        }
 });
        Arr::of([0.36, 0.7, 1.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut p_7099: f64 = b0_;         let mut z_7100: [f64; 2] = <[f64; 2]>::u();
        j_7092 = (-1);;
        'l3: while (j_7092 < 2) {
            r_7091 = 1.0;;
            'l4: while (r_7091 < 2.7) {
                z_7100 = self.f_arch_922(((3.141592653589793 / 2.0) - ((((j_7092 as f64) * p_7099) * 3.141592653589793) / 2.0)), r_7091);
                self.f_b_988(z_7100[0], z_7100[1], 0.0, &seen_7088, &o_7087);
                r_7091 = (r_7091 + 0.01);;
            }
            j_7092 = (j_7092 + 2);;
        }
 });
        x_7180 = 34;;
        'l5: while (x_7180 < 107) {
            self.f_b_988((x_7180 as f64), 23.0, 1.0, &seen_7088, &o_7087);
            x_7180 = x_7180 + 1;
        }
        y_3_9856 = 11;;
        'l6: while (y_3_9856 < 44) {
            if (y_3_9856 > 23) {
                self.f_b_988(58.0, (y_3_9856 as f64), 1.0, &seen_7088, &o_7087);
                self.f_b_988(82.0, (y_3_9856 as f64), 1.0, &seen_7088, &o_7087);
            }
            y_3_9856 = y_3_9856 + 1;
        }
        y_4_9857 = 0;;
        'l7: while (y_4_9857 <= 12) {
            self.f_b_988((54.0 - ((y_4_9857 as f64) * 0.4)), (23.0 - ((y_4_9857 as f64) * 0.85)), 0.0, &seen_7088, &o_7087);
            self.f_b_988((86.0 + ((y_4_9857 as f64) * 0.4)), (23.0 - ((y_4_9857 as f64) * 0.85)), 0.0, &seen_7088, &o_7087);
            y_4_9857 = y_4_9857 + 1;
        }
        return o_7087.clone();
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
        let mut i_2_8648: i64 = 0;
        let mut j_2_8650: i64 = 0;
        n_4462 = pts_4455.len();
        f_4463 = ((if col_4456.clone().some() { Sym(154) } else { Sym(155) }) == Sym(156));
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
            i_2_8648 = 0;;
            'l3: while ((i_2_8648 + 1) < xs_4461.len()) {
                j_2_8650 = i64f(m::round(xs_4461.get(i_2_8648)));;
                'l4: while (j_2_8650 < i64f(m::round(xs_4461.get((i_2_8648 + 1))))) {
                    self.f_px_616_5(j_2_8650, y_4458, &col_4456, a_4457);
                    j_2_8650 = j_2_8650 + 1;
                }
                i_2_8648 = (i_2_8648 + 2);;
            }
            y_4458 = y_4458 + 1;
        }
    }

    fn f_pick_938_2(&self, o_6577: &R<S35>, k_6578: Sym) -> f64 {
        return o_6577.dg(k_6578);
    }

    fn f_frond_903_0(&self, x_6373: f64, y_6374: f64, ang_6375: f64, len_6376: f64, droop_6377: f64, wid_6378: f64, cu_6379: &Arr<f64>, cl_6380: &Arr<f64>, rib_6381: &Arr<f64>) {
        let mut x_6373 = x_6373;
        let mut y_6374 = y_6374;
        let mut i_6382: i64 = 0;
        let mut j_6383: f64 = f64::NAN;
        let mut u_6384: f64 = f64::NAN;
        let mut a_6385: f64 = f64::NAN;
        let mut dx_6386: f64 = f64::NAN;
        let mut dy_6387: f64 = f64::NAN;
        let mut L_6388: f64 = f64::NAN;
        let mut s_6389: i64 = 0;
        let mut X_6390: f64 = f64::NAN;
        let mut Y_6391: f64 = f64::NAN;
        i_6382 = 0;;
        'l1: while ((i_6382 as f64) <= (len_6376 * 1.7)) {
            u_6384 = (((i_6382 as f64) / len_6376) / 1.7);;
            a_6385 = (ang_6375 + ((droop_6377 * u_6384) * u_6384));;
            dx_6386 = m::cos(a_6385);;
            dy_6387 = m::sin(a_6385);;
            x_6373 = (x_6373 + (dx_6386 / 1.7));;
            y_6374 = (y_6374 + (dy_6387 / 1.7));;
            L_6388 = ((wid_6378 * m::pow(m::sin((3.141592653589793 * m::min(1.0, (0.1 + (u_6384 * 0.88))))), 0.7)) * m::min(1.0, (0.15 + (u_6384 * 3.2))));;
            if ((i_6382 % 7) > 4) {
                L_6388 = (L_6388 * 0.5);;
            }
            s_6389 = (-1);;
            'l2: while (s_6389 < 2) {
                j_6383 = 0.7;;
                'l3: while (j_6383 <= L_6388) {
                    X_6390 = ((x_6373 - (((dy_6387 * j_6383) * (s_6389 as f64)) * 0.75)) + ((dx_6386 * j_6383) * 0.7));;
                    Y_6391 = (((y_6374 + (((dx_6386 * j_6383) * (s_6389 as f64)) * 0.75)) + ((dy_6387 * j_6383) * 0.7)) + ((j_6383 * j_6383) * 0.05));;
                    self.f_px_616_1(X_6390, Y_6391, &(if (if (dx_6386 > 0.0) { (s_6389 < 0) } else { (s_6389 > 0) }) { cu_6379.clone() } else { cl_6380.clone() }), f64::NAN);
                    j_6383 = (j_6383 + 0.7);;
                }
                s_6389 = (s_6389 + 2);;
            }
            self.f_px_616_1(x_6373, y_6374, &rib_6381, f64::NAN);
            i_6382 = i_6382 + 1;
        }
    }

    fn f_palmTree_947(&self, E_6706: &R<S17>) {
        let mut R_6707: FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>>::u();
        let mut s_6708: f64 = f64::NAN;
        let mut t1_6709: Arr<f64> = <Arr<f64>>::u();
        let mut t2_6710: Arr<f64> = <Arr<f64>>::u();
        let mut i_6711: i64 = 0;
        let mut x_6712: i64 = 0;
        let mut y_6713: i64 = 0;
        let mut cx_6714: f64 = f64::NAN;
        let mut cy_6715: i64 = 0;
        let mut up_6716: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6717: Arr<f64> = <Arr<f64>>::u();
        let mut rb_6718: Arr<f64> = <Arr<f64>>::u();
        let mut up2_6719: Arr<f64> = <Arr<f64>>::u();
        let mut lo2_6720: Arr<f64> = <Arr<f64>>::u();
        let mut f_6721: [f64; 4] = <[f64; 4]>::u();
        let mut a_6722: f64 = f64::NAN;
        let mut i_2_9680: i64 = 0;
        R_6707 = E_6706.R_.get();
        s_6708 = ((0.35 * E_6706.dy_.get()) + (0.36 * E_6706.du_.get()));
        t1_6709 = (R_6707.f())(self, &(Arr::of(vec![200.0, 164.0, 140.0])), 0.5, s_6708);
        t2_6710 = (R_6707.f())(self, &(Arr::of(vec![152.0, 120.0, 108.0])), 0.4, (s_6708 * 0.4));
        cx_6714 = (16.0 + (m::sin((E_6706.gi_.get() * 0.7)) * (0.3 + E_6706.wi_.get())));
        cy_6715 = 21;
        i_6711 = 0;;
        'l1: while (i_6711 <= 34) {
            y_6713 = (55 - i_6711);;
            x_6712 = i64f(m::round((11.0 + ((cx_6714 - 11.0) * m::pow(((i_6711 as f64) / 34.0), 1.4)))));;
            self.f_hl_618_0((x_6712 - 1), y_6713, 4, &(if ((i_6711 % 4) != 0) { t1_6709.clone() } else { t2_6710.clone() }), f64::NAN);
            self.f_px_616_5((x_6712 - 1), y_6713, &t2_6710, f64::NAN);
            i_6711 = i_6711 + 1;
        }
        up_6716 = (R_6707.f())(self, &(Arr::of(vec![100.0, 200.0, 144.0])), 0.55, s_6708);
        lo_6717 = (R_6707.f())(self, &(Arr::of(vec![60.0, 156.0, 128.0])), 0.5, (s_6708 * 0.5));
        rb_6718 = (R_6707.f())(self, &(Arr::of(vec![168.0, 232.0, 160.0])), 0.6, s_6708);
        up2_6719 = (R_6707.f())(self, &(Arr::of(vec![76.0, 176.0, 136.0])), 0.45, (s_6708 * 0.7));
        lo2_6720 = (R_6707.f())(self, &(Arr::of(vec![48.0, 136.0, 124.0])), 0.35, (s_6708 * 0.3));
        i_2_9680 = 0;;
        'l2: while (i_2_9680 < self.g_PFR_6327.len()) {
            f_6721 = self.g_PFR_6327.get(i_2_9680);
            a_6722 = ((m::sin(((E_6706.gi_.get() * (1.1 + ((i_2_9680 as f64) * 0.07))) + ((i_2_9680 as f64) * 1.7))) * (0.05 + (E_6706.wi_.get() * 0.17))) + ((E_6706.wi_.get() * E_6706.gust_.get()) * (if (f_6721[0] > (-1.6)) { 0.05 } else { 0.22 })));
            self.f_frond_903_0(cx_6714, (cy_6715 as f64), (f_6721[0] + a_6722), f_6721[1], (f_6721[2] + (a_6722 * 0.8)), f_6721[3], &(if (i_2_9680 < 3) { up2_6719.clone() } else { up_6716.clone() }), &(if (i_2_9680 < 3) { lo2_6720.clone() } else { lo_6717.clone() }), &(if (i_2_9680 < 3) { up_6716.clone() } else { rb_6718.clone() }));
            i_2_9680 = i_2_9680 + 1;
        }
        self.f_rect_617((cx_6714 - 1.0), (cy_6715 as f64), 3.0, 2.0, &lo_6717, f64::NAN);
        self.f_px_616_4((cx_6714 + 1.0), (cy_6715 - 1), &up2_6719, f64::NAN);
        self.f_rect_617(cx_6714, ((cy_6715 + 2) as f64), 2.0, 2.0, &(R_6707.f())(self, &(Arr::of(vec![255.0, 176.0, 80.0])), 0.8, 0.3), f64::NAN);
        self.f_rect_617((cx_6714 + 3.0), ((cy_6715 + 3) as f64), 2.0, 2.0, &(R_6707.f())(self, &(Arr::of(vec![255.0, 152.0, 80.0])), 0.8, 0.3), f64::NAN);
    }

    fn f_blade_902(&self, x_6354: f64, y_6355: f64, ang_6356: f64, len_6357: f64, wid_6358: f64, bend_6359: f64, cu_6360: &Arr<f64>, cl_6361: &Arr<f64>, rib_6362: &Arr<f64>, torn_6363: f64) {
        let mut x_6354 = x_6354;
        let mut y_6355 = y_6355;
        let mut n_6364: i64 = 0;
        let mut i_6365: i64 = 0;
        let mut j_6366: f64 = f64::NAN;
        let mut u_6367: f64 = f64::NAN;
        let mut a_6368: f64 = f64::NAN;
        let mut dx_6369: f64 = f64::NAN;
        let mut dy_6370: f64 = f64::NAN;
        let mut hw_6371: f64 = f64::NAN;
        let mut up_6372: i64 = 0;
        n_6364 = i64f(m::ceil((len_6357 * 1.25)));
        i_6365 = 0;;
        'l1: while (i_6365 <= n_6364) {
            u_6367 = ((i_6365 as f64) / (n_6364 as f64));;
            a_6368 = (ang_6356 + (bend_6359 * u_6367));;
            dx_6369 = m::cos(a_6368);;
            dy_6370 = m::sin(a_6368);;
            x_6354 = (x_6354 + ((dx_6369 * len_6357) / (n_6364 as f64)));;
            y_6355 = (y_6355 + ((dy_6370 * len_6357) / (n_6364 as f64)));;
            hw_6371 = (wid_6358 * m::sin((3.141592653589793 * m::pow(u_6367, 0.7))));;
            up_6372 = (if (dx_6369 > 0.0) { (-1) } else { 1 });;
            j_6366 = 0.0;;
            'l2: while (j_6366 <= hw_6371) {
                if ((tr(torn_6363) && ((i_6365 % 7) == 3)) && (j_6366 > (hw_6371 * 0.45))) {
                    break 'l2;
                }
                self.f_px_616_1((x_6354 - ((dy_6370 * j_6366) * (up_6372 as f64))), (y_6355 + ((dx_6369 * j_6366) * (up_6372 as f64))), &cu_6360, f64::NAN);
                self.f_px_616_1((x_6354 + ((dy_6370 * j_6366) * (up_6372 as f64))), (y_6355 - ((dx_6369 * j_6366) * (up_6372 as f64))), &cl_6361, f64::NAN);
                j_6366 = (j_6366 + 0.7);;
            }
            if (u_6367 < 0.93) {
                self.f_px_616_1(x_6354, y_6355, &rib_6362, f64::NAN);
            }
            i_6365 = i_6365 + 1;
        }
    }

    fn f_banana_948(&self, E_6723: &R<S17>) {
        let mut R_6724: FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>>::u();
        let mut s_6725: f64 = f64::NAN;
        let mut i_6726: i64 = 0;
        let mut C1_6727: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut C2_6728: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rb_6729: Arr<f64> = <Arr<f64>>::u();
        let mut b_6730: [f64; 7] = <[f64; 7]>::u();
        let mut a_6731: f64 = f64::NAN;
        R_6724 = E_6723.R_.get();
        s_6725 = ((0.3 * E_6723.dy_.get()) + (0.34 * E_6723.du_.get()));
        C1_6727 = Arr::<Arr<f64>>::of(vec![(R_6724.f())(self, &(Arr::of(vec![92.0, 196.0, 140.0])), 0.5, s_6725), (R_6724.f())(self, &(Arr::of(vec![72.0, 176.0, 132.0])), 0.45, s_6725)]);
        C2_6728 = Arr::<Arr<f64>>::of(vec![(R_6724.f())(self, &(Arr::of(vec![56.0, 152.0, 124.0])), 0.45, (s_6725 * 0.4)), (R_6724.f())(self, &(Arr::of(vec![48.0, 144.0, 124.0])), 0.4, (s_6725 * 0.4))]);
        rb_6729 = (R_6724.f())(self, &(Arr::of(vec![180.0, 236.0, 168.0])), 0.8, s_6725);
        i_6726 = 0;;
        'l1: while (i_6726 < self.g_BLV_6329.len()) {
            b_6730 = self.g_BLV_6329.get(i_6726);
            a_6731 = (m::sin(((E_6723.gi_.get() * (0.9 + ((i_6726 as f64) * 0.11))) + ((i_6726 as f64) * 2.1))) * (0.03 + (E_6723.wi_.get() * 0.1)));
            self.f_blade_902(b_6730[0], b_6730[1], (b_6730[2] + a_6731), b_6730[3], b_6730[4], (b_6730[5] + a_6731), &C1_6727.getf(b_6730[6]), &C2_6728.getf(b_6730[6]), &rb_6729, 1.0);
            i_6726 = i_6726 + 1;
        }
    }

    fn f_fern_951(&self, E_6743: &R<S17>) {
        let mut R_6744: FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>>::u();
        let mut n_6745: i64 = 0;
        let mut u_6746: f64 = f64::NAN;
        let mut up_6747: f64 = f64::NAN;
        let mut x_6748: f64 = f64::NAN;
        let mut y_6749: f64 = f64::NAN;
        let mut a_6750: f64 = f64::NAN;
        let mut i_6751: i64 = 0;
        let mut L_6752: f64 = f64::NAN;
        let mut c_6753: Arr<f64> = <Arr<f64>>::u();
        let mut d_6754: Arr<f64> = <Arr<f64>>::u();
        let mut h_6755: f64 = f64::NAN;
        let mut r_6756: f64 = f64::NAN;
        let mut k_6757: f64 = f64::NAN;
        let mut j_6760: i64 = 0;
        let mut i_2_9696: i64 = 0;
        R_6744 = E_6743.R_.get();
        c_6753 = (R_6744.f())(self, &(Arr::of(vec![164.0, 228.0, 124.0])), 0.8, 0.35);
        d_6754 = (R_6744.f())(self, &(Arr::of(vec![92.0, 184.0, 120.0])), 0.6, 0.15);
        n_6745 = 0;;
        'l1: while (n_6745 < 2) {
            u_6746 = ((((E_6743.t_.get() / 46.0) + 0.36) + ((n_6745 as f64) * 0.5)) % 1.0);;
            up_6747 = self.f_smooth01_150(u_6746, 0.0, 0.36);;
            k_6757 = self.f_smooth01_150(u_6746, 0.78, 1.0);;
            h_6755 = (8.0 + (15.0 * up_6747));;
            x_6748 = (((23 + (n_6745 * 4)) as f64) + 1e-7);;
            y_6749 = (51.0 + (k_6757 * 22.0));;
            a_6750 = ((-1.75) + ((n_6745 as f64) * 0.42));;
            r_6756 = (1.0 - up_6747);;
            i_6751 = 0;;
            'l2: while ((i_6751 as f64) < h_6755) {
                a_6750 = (a_6750 + ((((if (n_6745 != 0) { 1 } else { (-1) }) as f64) * (0.015 + (((0.05 * up_6747) * (i_6751 as f64)) / h_6755))) + (m::sin((E_6743.gi_.get() + (n_6745 as f64))) * 0.004)));;
                x_6748 = (x_6748 + m::cos(a_6750));;
                y_6749 = (y_6749 + m::sin(a_6750));;
                L_6752 = ((m::sin((3.141592653589793 * m::min(1.0, (((i_6751 as f64) / h_6755) + 0.12)))) * 4.5) * self.f_clamp_2_0(((up_6747 * 2.2) - (((i_6751 as f64) / h_6755) * 1.2)), 0, 1));;
                if ((i_6751 % 2) != 0) {
                    j_6760 = 1;
                    'l3: while ((j_6760 as f64) <= L_6752) {
                        self.f_px_616_1((x_6748 - (j_6760 as f64)), (y_6749 + ((j_6760 as f64) * 0.35)), &d_6754, f64::NAN);
                        self.f_px_616_1((x_6748 + (j_6760 as f64)), (y_6749 + ((j_6760 as f64) * 0.35)), &c_6753, f64::NAN);
                        j_6760 = j_6760 + 1;
                    }
                }
                self.f_px_616_1(x_6748, y_6749, &c_6753, f64::NAN);
                if ((i_6751 as f64) < (h_6755 * 0.5)) {
                    self.f_px_616_1((x_6748 + 1.0), y_6749, &d_6754, f64::NAN);
                }
                i_6751 = i_6751 + 1;
            }
            i_2_9696 = 0;;
            'l4: while ((i_2_9696 as f64) < (16.0 * r_6756)) {
                a_6750 = (a_6750 + (((if (n_6745 != 0) { 1 } else { (-1) }) as f64) * (0.3 + ((i_2_9696 as f64) * 0.045))));;
                x_6748 = (x_6748 + (m::cos(a_6750) * 0.8));;
                y_6749 = (y_6749 + (m::sin(a_6750) * 0.8));;
                self.f_px_616_1(x_6748, y_6749, &c_6753, f64::NAN);
                i_2_9696 = i_2_9696 + 1;
            }
            n_6745 = n_6745 + 1;
        }
    }

    fn f_roomBlit_943(&self, rm_6629: &R<S14>, r_6630: &Arr<f64>, wm_6631: [f64; 3], s_6632: &Arr<f64>, du_6633: f64, aP_6634: f64, sC_6635: &Ta<f32>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut P_6636: Arr<f64> = <Arr<f64>>::u();
        let mut C1_6637: Arr<f64> = <Arr<f64>>::u();
        let mut LV1_6638: Arr<f64> = <Arr<f64>>::u();
        let mut SA_6639: Arr<f64> = <Arr<f64>>::u();
        let mut SB_6640: Arr<f64> = <Arr<f64>>::u();
        let mut n_6641: i64 = 0;
        let mut up_6642: f64 = f64::NAN;
        let mut r0_6643: f64 = f64::NAN;
        let mut r1_6644: f64 = f64::NAN;
        let mut r2_6645: f64 = f64::NAN;
        let mut s0_6646: f64 = f64::NAN;
        let mut s1_6647: f64 = f64::NAN;
        let mut s2_6648: f64 = f64::NAN;
        let mut w0_6649: f64 = f64::NAN;
        let mut w1_6650: f64 = f64::NAN;
        let mut w2_6651: f64 = f64::NAN;
        let mut v_6652: f64 = f64::NAN;
        let mut i_6653: i64 = 0;
        let mut p_6654: f64 = f64::NAN;
        let mut l_6655: f64 = f64::NAN;
        let mut z_6656: f64 = f64::NAN;
        let mut c_6657: i64 = 0;
        let mut x_6658: i64 = 0;
        let mut y_6659: i64 = 0;
        let mut v_2_9655: f64 = f64::NAN;
        let mut v_3_9656: f64 = f64::NAN;
        P_6636 = rm_6629.p_.get();
        C1_6637 = rm_6629.c_.get();
        LV1_6638 = rm_6629.lv_.get();
        SA_6639 = rm_6629.sa_.get();
        SB_6640 = rm_6629.sb_.get();
        n_6641 = P_6636.len();
        up_6642 = (1.0 - du_6633);
        r0_6643 = (r_6630.get(0) / 200.0);
        r1_6644 = (r_6630.get(1) / 200.0);
        r2_6645 = (r_6630.get(2) / 200.0);
        s0_6646 = (s_6632.get(0) / 200.0);
        s1_6647 = (s_6632.get(1) / 200.0);
        s2_6648 = (s_6632.get(2) / 200.0);
        w0_6649 = wm_6631[0];
        w1_6650 = wm_6631[1];
        w2_6651 = wm_6631[2];
        i_6653 = 0;
        'l1: while (i_6653 < n_6641) {
            p_6654 = P_6636.get(i_6653);
            l_6655 = LV1_6638.get(i_6653);
            z_6656 = ((SA_6639.get(i_6653) * up_6642) + (SB_6640.get(i_6653) * du_6633));
            c_6657 = (i_6653 * 3);
            if (aP_6634 > 0.02) {
                x_6658 = (i32f((p_6654 / 3.0)) | i32i(0));
                y_6659 = (i32f(((x_6658 as f64) / 128.0)) | i32i(0));
                z_6656 = ((((z_6656 * 0.5) + ((if (y_6659 >= 44) { 0.6 } else { 0.3 }) * aP_6634)) * (1.0 + (0.35 * aP_6634))) * sC_6635.get(((x_6658 % 128) + (if (y_6659 > 36) { (i32f((((y_6659 - 36) as f64) * 0.6)) | i32i(0)) } else { 0 }))));;
            }
            v_6652 = (C1_6637.get(c_6657) * ((r0_6643 + (w0_6649 * l_6655)) + (s0_6646 * z_6656)));;
            l_g_fb_5.setf(p_6654, (if (v_6652 > 255.0) { 255.0 } else { v_6652 }));;
            v_2_9655 = (C1_6637.get((c_6657 + 1)) * ((r1_6644 + (w1_6650 * l_6655)) + (s1_6647 * z_6656)));;
            l_g_fb_5.setf((p_6654 + 1.0), (if (v_2_9655 > 255.0) { 255.0 } else { v_2_9655 }));;
            v_3_9656 = (C1_6637.get((c_6657 + 2)) * ((r2_6645 + (w2_6651 * l_6655)) + (s2_6648 * z_6656)));;
            l_g_fb_5.setf((p_6654 + 2.0), (if (v_3_9656 > 255.0) { 255.0 } else { v_3_9656 }));;
            i_6653 = i_6653 + 1;
        }
    }

    fn f_wetFloor_944(&self, rm_6660: &R<S14>, fw_6661: f64, fd_6662: f64, t_6663: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6664: i64 = 0;
        let mut ys_6665: i64 = 0;
        let mut o_6666: i64 = 0;
        let mut f_6667: f64 = f64::NAN;
        let mut a_6668: i64 = 0;
        let mut e_6669: f64 = f64::NAN;
        let mut x_6670: i64 = 0;
        let mut n_6671: i64 = 0;
        let mut X_6672: i64 = 0;
        let mut q_6673: i64 = 0;
        let mut X_2_9665: i64 = 0;
        y_6664 = (44 + 1);
        'l1: while (y_6664 < 63) {
            ys_6665 = ((44 - 1) - i64f(m::round((((y_6664 - 44) as f64) * 1.35))));
            o_6666 = i64f(m::round((m::sin((((y_6664 as f64) * 1.1) + (t_6663 * 2.0))) * (0.6 + fd_6662))));
            f_6667 = ((fw_6661 * 0.62) * (1.0 - ((0.35 * ((y_6664 - 44) as f64)) / 20.0)));
            a_6668 = (i32i(8.max((47 - ((y_6664 - 44) * 2)))) | i32i(0));
            e_6669 = m::min(124.0, (94.0 + (((y_6664 - 44) as f64) * 2.4)));
            x_6670 = a_6668;
            'l2: while ((x_6670 as f64) < e_6669) {
                'c2: {
                    if !(rm_6660.fl_.r().geti(((y_6664 * 128) + x_6670)) != 0) {
                        break 'c2;
                    }
                    n_6671 = (((y_6664 * 128) + x_6670) * 3);
                    X_6672 = (x_6670 + o_6666);
                    X_2_9665 = (if (X_6672 < 34) { 34 } else { (if (X_6672 > 104) { 104 } else { X_6672 }) });;
                    q_6673 = (((ys_6665 * 128) + (i32i(X_2_9665) & i32i(254))) * 3);
                    { let t0 = n_6671; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((l_g_fb_5.geti(q_6673) - l_g_fb_5.geti(n_6671)) as f64) * f_6667)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (n_6671 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((l_g_fb_5.geti((q_6673 + 1)) - l_g_fb_5.geti((n_6671 + 1))) as f64) * f_6667)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (n_6671 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((l_g_fb_5.geti((q_6673 + 2)) - l_g_fb_5.geti((n_6671 + 2))) as f64) * f_6667)); l_g_fb_5.set(t6, t8);  };
                }
                x_6670 = x_6670 + 1;
            }
            y_6664 = y_6664 + 1;
        }
    }

    fn f_vl_619_2(&self, x_4109: i64, y_4110: f64, h_4111: f64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617((x_4109 as f64), y_4110, 1.0, h_4111, &c_4112, a_4113);
    }

    fn f_pick_938_3(&self, o_6577: &R<S38>, k_6578: Sym) -> f64 {
        return o_6577.dg(k_6578);
    }

    fn f_bowl_956(&self, c2_6816: &Arr<f64>, c1_6815: &Arr<f64>, c3_6817: &Arr<f64>) {
        self.f_rect_617(69.0, 44.0, 3.0, 8.0, &c2_6816, f64::NAN);
        self.f_vl_619_0(69, 44, 8, &c1_6815, f64::NAN);
        self.f_vl_619_0(71, 45, 7, &c3_6817, f64::NAN);
        self.f_hl_618_0(68, 47, 5, &c1_6815, f64::NAN);
        self.f_hl_618_0(63, 40, 15, &c1_6815, f64::NAN);
        self.f_hl_618_0(64, 41, 13, &c2_6816, f64::NAN);
        self.f_hl_618_0(66, 42, 9, &c2_6816, f64::NAN);
        self.f_hl_618_0(68, 43, 5, &c3_6817, f64::NAN);
        self.f_px_616_5(63, 41, &c2_6816, f64::NAN);
        self.f_hl_618_0(68, 51, 5, &c2_6816, f64::NAN);
        self.f_rect_617(69.0, 37.0, 3.0, 3.0, &c2_6816, f64::NAN);
    }

    fn f_jets_957(&self, t_6804: f64, H1_6822: f64, lean_6820: f64, ww_6819: &Arr<f64>, wa_6818: &Arr<f64>) {
        let mut N_6830: i64 = 0;
        let mut p_6831: f64 = f64::NAN;
        let mut d_6832: i64 = 0;
        let mut vx_6833: f64 = f64::NAN;
        let mut i_7172: i64 = 0;
        let mut y_7173: f64 = f64::NAN;
        let mut x_7174: f64 = f64::NAN;
        let mut q_7175: f64 = f64::NAN;
        let mut i_2_9733: i64 = 0;
        let mut i_3_9734: i64 = 0;
        let mut y_3_9739: i64 = 0;
        let mut q_2_9741: f64 = f64::NAN;
        N_6830 = 34;
        i_7172 = 0;;
        'l1: while (i_7172 < N_6830) {
            'c1: {
                p_6831 = (((t_6804 * 0.95) + (((i_7172 as f64) / (N_6830 as f64)) * 3.0)) % 1.0);;
                d_6832 = ((i_7172 % 3) - 1);;
                vx_6833 = ((d_6832 as f64) * (4.0 + (((i_7172 % 4) as f64) * 0.7)));;
                y_7173 = ((37.0 - ((((H1_6822 * (if (d_6832 != 0) { 0.82 } else { 1.0 })) * 4.0) * p_6831) * (1.0 - p_6831))) + (if (p_6831 > 0.5) { ((p_6831 - 0.5) * 6.0) } else { 0.0 }));;
                x_7174 = ((70.0 + (vx_6833 * p_6831)) + ((lean_6820 * p_6831) * p_6831));;
                if ((y_7173 > 39.0) || ((d_6832 == 0) && (p_6831 > 0.55))) {
                    break 'c1;
                }
                self.f_rect_617(x_7174, y_7173, 1.0, ((if (p_6831 > 0.6) { 2 } else { 1 }) as f64), &(if (p_6831 < 0.6) { ww_6819.clone() } else { wa_6818.clone() }), f64::NAN);
                if (p_6831 < 0.5) {
                    self.f_px_616_1(x_7174, (y_7173 + 1.0), &wa_6818, f64::NAN);
                }
            }
            i_7172 = i_7172 + 1;
        }
        i_2_9733 = 0;;
        'l2: while ((i_2_9733 as f64) < (H1_6822 * 0.9)) {
            if (self.f_hsh_84_0((i_2_9733 + i64f(m::floor((t_6804 * 9.0))))) > 0.12) {
                self.f_px_616_4((70.0 + ((lean_6820 * (i_2_9733 as f64)) * 0.02)), (36 - i_2_9733), &(if ((i_2_9733 as f64) > (H1_6822 * 0.65)) { wa_6818.clone() } else { ww_6819.clone() }), f64::NAN);
            }
            i_2_9733 = i_2_9733 + 1;
        }
        q_7175 = (37.0 - H1_6822);;
        i_3_9734 = 0;;
        'l3: while (i_3_9734 < 3) {
            self.f_px_616_1((((69 + i_3_9734) as f64) + (lean_6820 * 0.3)), ((q_7175 + ((if ((i_3_9734 % 2) != 0) { (-1) } else { 0 }) as f64)) + (m::sin(((t_6804 * 5.0) + ((i_3_9734 * 2) as f64))) * 0.6)), &ww_6819, f64::NAN);
            i_3_9734 = i_3_9734 + 1;
        }
        Arr::of([63.0, 65.0, 75.0, 77.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut X_6834: f64 = b0_; let mut n_6835: i64 = b1_;         let mut on_6836: f64 = f64::NAN;
        on_6836 = (if ((n_6835 == 0) || (n_6835 == 3)) { 0.72 } else { 0.5 });
        y_3_9739 = 41;;
        'l4: while (y_3_9739 < 53) {
            q_2_9741 = (((((y_3_9739 as f64) * 0.13) - (t_6804 * 3.1)) + ((n_6835 as f64) * 0.37)) % 1.0);;
            if (q_2_9741 < 0.0) {
                q_2_9741 = (q_2_9741 + 1.0);;
            }
            if (q_2_9741 < on_6836) {
                self.f_px_616_4(((X_6834 + ((((if (n_6835 < 2) { (-1) } else { 1 }) as f64) * m::pow((((y_3_9739 - 41) as f64) / 12.0), 0.6)) * 1.6)) + (((lean_6820 * 0.12) * ((y_3_9739 - 41) as f64)) / 6.0)), y_3_9739, &(if (q_2_9741 < 0.25) { ww_6819.clone() } else { wa_6818.clone() }), f64::NAN);
            }
            y_3_9739 = y_3_9739 + 1;
        }
 });
    }

    fn f_stoneRim_913(&self, cT_6461: &Arr<f64>, cE_6462: &Arr<f64>, cF_6463: &Arr<f64>, cJ_6464: &Arr<f64>) {
        let mut x_6465: i64 = 0;
        let mut q_6467: f64 = f64::NAN;
        let mut y0_6468: i64 = 0;
        let mut y1_6469: i64 = 0;
        let mut a_6470: f64 = f64::NAN;
        x_6465 = 41;;
        'l1: while (x_6465 < 100) {
            a_6470 = ((((x_6465 as f64) + 0.5) - 70.5) / 29.0);;
            q_6467 = m::sqrt(m::max(0.0, (1.0 - (a_6470 * a_6470))));;
            y0_6468 = i64f(m::round((52.0 - (7.2 * q_6467))));;
            y1_6469 = i64f(m::round(((52.0 + 0.6) + (7.2 * q_6467))));;
            self.f_vl_619_0(x_6465, y0_6468, (y1_6469 - y0_6468), &cT_6461, f64::NAN);
            self.f_vl_619_0(x_6465, y1_6469, (if (q_6467 > 0.35) { 3 } else { 2 }), &cF_6463, f64::NAN);
            self.f_px_616_5(x_6465, (y1_6469 - 1), &cE_6462, f64::NAN);
            if (((x_6465 - 41) % 9) == 4) {
                self.f_vl_619_0(x_6465, y1_6469, 3, &cJ_6464, f64::NAN);
            }
            x_6465 = x_6465 + 1;
        }
    }

    fn f_pondMap_910(&self) -> Arr<[f64; 3]> {
        let mut y_6441: i64 = 0;
        let mut q_6442: f64 = f64::NAN;
        let mut q_2_9557: f64 = f64::NAN;
        if self.g_PM_6299.get().some() {
            return self.g_PM_6299.get();
        }
        self.g_PM_6299.set(Arr::<[f64; 3]>::of(vec![]));;
        y_6441 = 44;
        'l1: while (y_6441 < 60) {
            'c1: {
                q_6442 = (((((y_6441 as f64) + 0.5) - 52.0) - 0.5) / 5.4);
                if ((q_6442 * q_6442) >= 1.0) {
                    break 'c1;
                }
                q_2_9557 = (25.5 * m::sqrt((1.0 - (q_6442 * q_6442))));;
                let _ = self.g_PM_6299.r().push([(y_6441 as f64), (i64f(m::round(((70.0 + 0.5) - q_2_9557))) as f64), (i64f(m::round(((70.0 + 0.5) + q_2_9557))) as f64)]);
            }
            y_6441 = y_6441 + 1;
        }
        return self.g_PM_6299.get();
    }

    fn f_pondBlit_912(&self, deep_6447: &Arr<f64>, amp_6448: f64, t_6449: f64, mir_6450: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut P_6451: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut r_6452: i64 = 0;
        let mut y_6453: f64 = f64::NAN;
        let mut x_6454: f64 = f64::NAN;
        let mut b_6455: f64 = f64::NAN;
        let mut q_6456: i64 = 0;
        let mut o_6457: f64 = f64::NAN;
        let mut ys_6458: i64 = 0;
        let mut X_6459: i64 = 0;
        let mut f_6460: f64 = f64::NAN;
        P_6451 = self.f_pondMap_910();
        r_6452 = 0;;
        'l1: while (r_6452 < P_6451.len()) {
            y_6453 = P_6451.at(r_6452)[0];;
            ys_6458 = i64f(m::round((45.0 - ((y_6453 - 46.0) * 2.6))));;
            if (ys_6458 < 6) {
                ys_6458 = 6;;
            }
            o_6457 = (m::sin(((y_6453 * 1.7) + (t_6449 * 1.8))) * amp_6448);;
            f_6460 = (mir_6450 * (0.62 + (0.13 * m::sin(((y_6453 * 2.1) - (t_6449 * 1.3))))));;
            x_6454 = P_6451.at(r_6452)[1];;
            'l2: while (x_6454 < P_6451.at(r_6452)[2]) {
                X_6459 = i64f(m::round(((x_6454 + o_6457) + ((m::sin((((x_6454 * 0.35) + y_6453) - t_6449)) * amp_6448) * 0.5))));;
                q_6456 = (((ys_6458 * 128) + (i32i(X_6459) & i32i(254))) * 3);;
                b_6455 = (((y_6453 * 128.0) + x_6454) * 3.0);;
                l_g_fb_5.setf(b_6455, (deep_6447.get(0) + (((l_g_fb_5.geti(q_6456) as f64) - deep_6447.get(0)) * f_6460)));;
                l_g_fb_5.setf((b_6455 + 1.0), (deep_6447.get(1) + (((l_g_fb_5.geti((q_6456 + 1)) as f64) - deep_6447.get(1)) * f_6460)));;
                l_g_fb_5.setf((b_6455 + 2.0), (deep_6447.get(2) + (((l_g_fb_5.geti((q_6456 + 2)) as f64) - deep_6447.get(2)) * f_6460)));;
                x_6454 = x_6454 + 1.0;
            }
            r_6452 = r_6452 + 1;
        }
    }

    fn f_addRing_954_0(&self, st_6796: &R<S8>, x_6797: f64, y_6798: f64, s_6799: i64) {
        let mut r_6800: R<S25> = <R<S25>>::u();
        r_6800 = st_6796.rg_.get().getf({  let t0 = ((st_6796.ri_.get() + 1.0) % (st_6796.rg_.r().len() as f64)); st_6796.ri_.set(t0); t0 });
        r_6800.x_.set(x_6797);;
        r_6800.y_.set(y_6798);;
        r_6800.r_.set(0.5);;
        r_6800.s_.set((s_6799 as f64));;
    }

    fn f_inPond_911_0(&self, x_6443: i64, y_6444: i64) -> bool {
        let mut a_6445: f64 = f64::NAN;
        let mut b_6446: f64 = f64::NAN;
        a_6445 = (((x_6443 - 70) as f64) / 25.5);
        b_6446 = (((y_6444 - 52) as f64) / 5.4);
        return (((a_6445 * a_6445) + (b_6446 * b_6446)) < 0.96);
    }

    fn f_ringAt_914(&self, x_6471: f64, y_6472: f64, r_6473: f64, c_6474: &Arr<f64>, a_6475: f64) {
        let mut n_6476: i64 = 0;
        let mut i_6477: i64 = 0;
        let mut X_6478: i64 = 0;
        let mut Y_6479: i64 = 0;
        let mut l_6480: i64 = 0;
        n_6476 = 6.max(i64f(m::ceil((r_6473 * 5.0))));
        l_6480 = (-1);
        i_6477 = 0;;
        'l1: while (i_6477 < n_6476) {
            'c1: {
                X_6478 = i64f(m::round((x_6471 + (m::cos((((i_6477 as f64) * 6.283) / (n_6476 as f64))) * r_6473))));;
                Y_6479 = i64f(m::round((y_6472 + ((m::sin((((i_6477 as f64) * 6.283) / (n_6476 as f64))) * r_6473) * 0.27))));;
                if ((((Y_6479 * 128) + X_6478) == l_6480) || !self.f_inPond_911_0(X_6478, Y_6479)) {
                    break 'c1;
                }
                l_6480 = ((Y_6479 * 128) + X_6478);;
                self.f_px_616_5(X_6478, Y_6479, &c_6474, a_6475);
            }
            i_6477 = i_6477 + 1;
        }
    }

    fn f_hl_618_4(&self, x_4104: f64, y_4105: f64, w_4106: i64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, y_4105, (w_4106 as f64), 1.0, &c_4107, a_4108);
    }

    fn f_padAt_915(&self, p_6481: [f64; 4], bob_6482: i64, cT_6483: &Arr<f64>, cL_6484: &Arr<f64>, cE_6485: &Arr<f64>, cN_6486: &Arr<f64>) {
        let mut j_6487: i64 = 0;
        let mut h_6488: f64 = f64::NAN;
        let mut x_6489: f64 = f64::NAN;
        let mut y_6490: f64 = f64::NAN;
        let mut r_6491: i64 = 0;
        let mut h_2_9573: i64 = 0;
        x_6489 = p_6481[0];
        y_6490 = (p_6481[1] + (bob_6482 as f64));
        r_6491 = i64f(m::ceil(p_6481[3]));
        j_6487 = (-r_6491);;
        'l1: while (j_6487 <= r_6491) {
            'c1: {
                h_6488 = (1.0 - (((j_6487 as f64) / (p_6481[3] + 0.45)) * ((j_6487 as f64) / (p_6481[3] + 0.45))));;
                if (h_6488 <= 0.0) {
                    break 'c1;
                }
                h_2_9573 = i64f(m::round((p_6481[2] * m::sqrt(h_6488))));;
                self.f_hl_618_4((x_6489 - (h_2_9573 as f64)), (y_6490 + (j_6487 as f64)), ((h_2_9573 * 2) + 1), &(if (j_6487 < 0) { cL_6484.clone() } else { cT_6483.clone() }), f64::NAN);
            }
            j_6487 = j_6487 + 1;
        }
        self.f_hl_618_3(((x_6489 - p_6481[2]) + 2.0), ((y_6490 + (r_6491 as f64)) + ((if (p_6481[3] < 1.4) { 0 } else { 0 }) as f64)), ((p_6481[2] * 2.0) - 3.0), &cE_6485, f64::NAN);
        self.f_hl_618_4((x_6489 + 1.0), y_6490, i64f(m::round((p_6481[2] * 0.5))), &cN_6486, f64::NAN);
    }

    fn f_pick_938_4(&self, o_6577: &R<S39>, k_6578: Sym) -> [f64; 3] {
        return o_6577.dg(k_6578);
    }

    fn f_pick_938_5(&self, o_6577: &R<S40>, k_6578: Sym) -> [f64; 3] {
        return o_6577.dg(k_6578);
    }

    fn f_rowsAt_901_2(&self, S_6344: &Arr<Sym>, x_6345: f64, y_6346: f64, P_6347: &R<S36>, sh_6348: i64) {
        let mut j_6349: i64 = 0;
        let mut r_6350: Sym = Sym(0);
        let mut o_6351: f64 = f64::NAN;
        let mut i_6352: i64 = 0;
        let mut c_6353: Arr<f64> = <Arr<f64>>::u();
        j_6349 = 0;
        'l1: while (j_6349 < S_6344.len()) {
            r_6350 = S_6344.get(j_6349);
            o_6351 = (x_6345 + ((if (sh_6348 != 0) { i64f(m::round(((sh_6348 as f64) * m::pow((1.0 - ((j_6349 as f64) / (S_6344.len() as f64))), 1.3)))) } else { 0 }) as f64));
            i_6352 = 0;
            'l2: while (i_6352 < self.st.len(r_6350)) {
                c_6353 = P_6347.dg(self.st.char_at(r_6350, (i_6352 as f64)));
                if c_6353.clone().some() {
                    self.f_px_616_1((o_6351 + (i_6352 as f64)), (y_6346 + (j_6349 as f64)), &c_6353, f64::NAN);
                }
                i_6352 = i_6352 + 1;
            }
            j_6349 = j_6349 + 1;
        }
    }

    fn f_rowsAt_901_3(&self, S_6344: &Arr<Sym>, x_6345: i64, y_6346: i64, P_6347: &R<S37>, sh_6348: i64) {
        let mut j_6349: i64 = 0;
        let mut r_6350: Sym = Sym(0);
        let mut o_6351: i64 = 0;
        let mut i_6352: i64 = 0;
        let mut c_6353: Arr<f64> = <Arr<f64>>::u();
        j_6349 = 0;
        'l1: while (j_6349 < S_6344.len()) {
            r_6350 = S_6344.get(j_6349);
            o_6351 = (x_6345 + (if (sh_6348 != 0) { i64f(m::round(((sh_6348 as f64) * m::pow((1.0 - ((j_6349 as f64) / (S_6344.len() as f64))), 1.3)))) } else { 0 }));
            i_6352 = 0;
            'l2: while (i_6352 < self.st.len(r_6350)) {
                c_6353 = P_6347.dg(self.st.char_at(r_6350, (i_6352 as f64)));
                if c_6353.clone().some() {
                    self.f_px_616_5((o_6351 + i_6352), (y_6346 + j_6349), &c_6353, f64::NAN);
                }
                i_6352 = i_6352 + 1;
            }
            j_6349 = j_6349 + 1;
        }
    }

    fn f_pondAll_955(&self, E_6801: &R<S17>) {
        let mut R_6802: FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>>::u();
        let mut st_6803: R<S8> = <R<S8>>::u();
        let mut t_6804: f64 = f64::NAN;
        let mut dt_6805: f64 = f64::NAN;
        let mut g_6806: R<S15> = <R<S15>>::u();
        let mut s_6807: f64 = f64::NAN;
        let mut i_6808: i64 = 0;
        let mut j_6809: f64 = f64::NAN;
        let mut q_6810: R<S25> = <R<S25>>::u();
        let mut n_6811: f64 = f64::NAN;
        let mut x_6812: f64 = f64::NAN;
        let mut y_6813: f64 = f64::NAN;
        let mut amp_6814: f64 = f64::NAN;
        let mut c1_6815: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6816: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6817: Arr<f64> = <Arr<f64>>::u();
        let mut wa_6818: Arr<f64> = <Arr<f64>>::u();
        let mut ww_6819: Arr<f64> = <Arr<f64>>::u();
        let mut lean_6820: f64 = f64::NAN;
        let mut hj_6821: f64 = f64::NAN;
        let mut H1_6822: f64 = f64::NAN;
        let mut od_6825: f64 = f64::NAN;
        let mut ow_6826: f64 = f64::NAN;
        let mut P1_6827: R<S36> = <R<S36>>::u();
        let mut P2_6828: R<S37> = <R<S37>>::u();
        let mut S2_6829: Arr<Sym> = <Arr<Sym>>::u();
        let mut j_3_9722: f64 = f64::NAN;
        let mut i_2_9723: i64 = 0;
        let mut i_3_9724: i64 = 0;
        let mut i_4_9725: i64 = 0;
        let mut q_3_9727: f64 = f64::NAN;
        let mut q_4_9728: f64 = f64::NAN;
        let mut n_3_9730: f64 = f64::NAN;
        R_6802 = E_6801.R_.get();
        st_6803 = E_6801.st_.get();
        t_6804 = E_6801.t_.get();
        dt_6805 = E_6801.dt_.get();
        g_6806 = E_6801.g_.get();
        s_6807 = ((0.35 * E_6801.dy_.get()) + (0.26 * E_6801.du_.get()));
        amp_6814 = ((0.8 + (E_6801.wi_.get() * 1.2)) + E_6801.aD_.get());
        c1_6815 = (R_6802.f())(self, &(Arr::of(vec![236.0, 228.0, 240.0])), 0.62, s_6807);
        c2_6816 = (R_6802.f())(self, &(Arr::of(vec![180.0, 168.0, 192.0])), 0.65, (s_6807 * 0.3));
        c3_6817 = (R_6802.f())(self, &(Arr::of(vec![132.0, 120.0, 156.0])), 0.4, (s_6807 * 0.2));
        wa_6818 = {  let t0 = self.f_mix_4(&self.f_mix_4(&E_6801.A1_.get(), &E_6801.A2_.get(), 0.6), &(R_6802.f())(self, &(Arr::of(vec![244.0, 252.0, 255.0])), 1.0, 0.3), 0.6); E_6801.wa_.set(t0.clone()); t0 };
        ww_6819 = self.f_mix_4(&wa_6818, &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        lean_6820 = ((((E_6801.wi_.get() * E_6801.gust_.get()) * 9.0) * E_6801.aW_.get()) + (m::sin(E_6801.gi_.get()) * 0.4));
        hj_6821 = self.f_pick_938_3(&{ let t1: f64 = 10.0; let t2: f64 = 10.0; let t3: f64 = 9.5; let t4: f64 = 5.5; let t5: f64 = 5.0; let t6: f64 = 7.0; let t7: f64 = 10.5; let t8: f64 = 8.5; let t9: f64 = 5.0; let t10: f64 = 4.5; let t11: f64 = 4.5; let t12: f64 = 8.0; R::new(S38 { d: [Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12)], x: Default::default() }) }, E_6801.page_.get());
        {  let t13 = (if (st_6803.hj_.get().is_nan()) { (hj_6821 + 1e-7) } else { (st_6803.hj_.get() + self.f_clamp_2_3((hj_6821 - st_6803.hj_.get()), ((-dt_6805) * 0.7), (dt_6805 * 0.7))) }); st_6803.hj_.set(t13); };
        H1_6822 = ((st_6803.hj_.get() + (((m::sin((t_6804 * 0.5)) * 1.6) * st_6803.hj_.get()) / 10.0)) + (m::sin(((t_6804 * 0.23) + 1.0)) * 0.6));
        self.f_bowl_956(&c2_6816, &c1_6815, &c3_6817);
        self.f_jets_957(t_6804, H1_6822, lean_6820, &ww_6819, &wa_6818);
        self.f_stoneRim_913(&c1_6815, &(R_6802.f())(self, &(Arr::of(vec![255.0, 250.0, 240.0])), 0.68, s_6807), &c2_6816, &c3_6817);
        self.f_pondBlit_912(&(R_6802.f())(self, &(Arr::of(vec![52.0, 156.0, 188.0])), 0.35, 0.1), amp_6814, t_6804, 0.6);
        {  let t14 = st_6803.fr_.get(); let t15 = (t14 - dt_6805); st_6803.fr_.set(t15);  };
        if (st_6803.fr_.get() < 0.0) {
            st_6803.fr_.set(0.62);;
            j_6809 = {  let t16 = ((st_6803.fk_.get() + 1.0) % 4.0); st_6803.fk_.set(t16); t16 };;
            self.f_addRing_954_0(&st_6803, vgf(&([62.0, 78.0, 65.0, 75.0]), j_6809), (52.0 + (j_6809 % 2.0)), 1);
        }
        i_6808 = 0;;
        'l1: while (i_6808 < st_6803.rg_.r().len()) {
            'c1: {
                q_6810 = st_6803.rg_.r().get(i_6808);;
                if (q_6810.r_.get() <= 0.0) {
                    break 'c1;
                }
                {  let t17 = q_6810.r_.get(); let t18 = (t17 + (dt_6805 * (3.2 + (q_6810.s_.get() * 1.5)))); q_6810.r_.set(t18);  };
                n_6811 = (1.0 - (q_6810.r_.get() / (5.0 + (q_6810.s_.get() * 3.5))));;
                if (n_6811 <= 0.0) {
                    q_6810.r_.set(0.0);;
                    break 'c1;
                }
                self.f_ringAt_914(q_6810.x_.get(), q_6810.y_.get(), q_6810.r_.get(), &ww_6819, (n_6811 * 0.75));
                if ((q_6810.s_.get() > 1.5) && (q_6810.r_.get() > 3.0)) {
                    self.f_ringAt_914(q_6810.x_.get(), q_6810.y_.get(), (q_6810.r_.get() - 2.5), &wa_6818, (n_6811 * 0.6));
                }
            }
            i_6808 = i_6808 + 1;
        }
        i_2_9723 = 0;;
        'l2: while (i_2_9723 < 4) {
            self.f_padAt_915(self.g_PADS_6305.get(i_2_9723), (if ((m::sin(((t_6804 * 0.8) + ((i_2_9723 as f64) * 1.9))) * 0.4) > 0.25) { 1 } else { 0 }), &(R_6802.f())(self, &(Arr::of(vec![88.0, 192.0, 124.0])), 0.5, s_6807), &(R_6802.f())(self, &(Arr::of(vec![140.0, 228.0, 148.0])), 0.6, s_6807), &(R_6802.f())(self, &(Arr::of(vec![176.0, 104.0, 140.0])), 0.6, 0.1), &(R_6802.f())(self, &(Arr::of(vec![52.0, 144.0, 120.0])), 0.4, f64::NAN));
            i_2_9723 = i_2_9723 + 1;
        }
        od_6825 = vgf(&(self.f_pick_938_4(&{ let t19: [f64; 3] = [3.0, 1.0, 0.0]; let t20: [f64; 3] = [3.0, 1.0, 0.0]; let t21: [f64; 3] = [2.0, 1.0, 0.0]; let t22: [f64; 3] = [2.0, 1.0, 0.0]; let t23: [f64; 3] = [1.0, 0.0, 0.0]; let t24: [f64; 3] = [2.0, 1.0, 0.0]; let t25: [f64; 3] = [0.0, 0.0, 0.0]; let t26: [f64; 3] = [1.0, 0.0, 0.0]; let t27: [f64; 3] = [1.0, 0.0, 0.0]; let t28: [f64; 3] = [3.0, 2.0, 1.0]; let t29: [f64; 3] = [3.0, 1.0, 0.0]; let t30: [f64; 3] = [0.0, 0.0, 0.0]; R::new(S39 { d: [Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t24), Cell::new(t25), Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30)], x: Default::default() }) }, E_6801.page_.get())), E_6801.tn_.get());
        ow_6826 = vgf(&(self.f_pick_938_5(&{ let t31: [f64; 3] = [0.0, 2.0, 3.0]; let t32: [f64; 3] = [0.0, 1.0, 3.0]; let t33: [f64; 3] = [0.0, 1.0, 3.0]; let t34: [f64; 3] = [0.0, 1.0, 2.0]; let t35: [f64; 3] = [1.0, 2.0, 3.0]; let t36: [f64; 3] = [0.0, 1.0, 2.0]; let t37: [f64; 3] = [0.0, 1.0, 1.0]; let t38: [f64; 3] = [0.0, 1.0, 2.0]; let t39: [f64; 3] = [0.0, 1.0, 1.0]; let t40: [f64; 3] = [0.0, 1.0, 3.0]; let t41: [f64; 3] = [0.0, 1.0, 2.0]; let t42: [f64; 3] = [0.0, 0.0, 1.0]; R::new(S40 { d: [Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37), Cell::new(t38), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42)], x: Default::default() }) }, E_6801.page_.get())), E_6801.tn_.get());
        if E_6801.first_.get() {
            st_6803.od_.set((od_6825 + 1e-7));;
            st_6803.ow_.set((ow_6826 + 1e-7));;
        }
        {  let t43 = st_6803.od_.get(); let t44 = (t43 + self.f_clamp_2_3((od_6825 - st_6803.od_.get()), ((-dt_6805) * 0.3), (dt_6805 * 0.3))); st_6803.od_.set(t44);  };
        {  let t45 = st_6803.ow_.get(); let t46 = (t45 + self.f_clamp_2_3((ow_6826 - st_6803.ow_.get()), ((-dt_6805) * 0.3), (dt_6805 * 0.3))); st_6803.ow_.set(t46);  };
        P1_6827 = { let t47: Arr<f64> = (R_6802.f())(self, &(Arr::of(vec![255.0, 136.0, 184.0])), 1.0, 0.5); let t48: Arr<f64> = (R_6802.f())(self, &(Arr::of(vec![255.0, 228.0, 240.0])), 1.0, 0.5); let t49: Arr<f64> = (R_6802.f())(self, &(Arr::of(vec![255.0, 224.0, 96.0])), 1.0, 0.5); let t50: Arr<f64> = (R_6802.f())(self, &(Arr::of(vec![76.0, 168.0, 120.0])), 0.6, f64::NAN); R::new(S36 { d: [JC::new(t47), JC::new(t48), JC::new(t49), JC::new(t50)], x: Default::default() }) };
        P2_6828 = { let t51: Arr<f64> = self.f_mix_4(&(R_6802.f())(self, &(Arr::of(vec![255.0, 252.0, 244.0])), 1.0, 0.6), &Arr::of(vec![255.0, 255.0, 255.0]), (0.45 * E_6801.ni_.get())); let t52: Arr<f64> = self.f_mix_4(&(R_6802.f())(self, &(Arr::of(vec![200.0, 180.0, 220.0])), 1.0, 0.3), &Arr::of(vec![176.0, 184.0, 240.0]), (0.4 * E_6801.ni_.get())); let t53: Arr<f64> = self.f_mix_4(&(R_6802.f())(self, &(Arr::of(vec![255.0, 216.0, 228.0])), 1.0, 0.5), &Arr::of(vec![255.0, 232.0, 244.0]), (0.4 * E_6801.ni_.get())); let t54: Arr<f64> = Arr::of(vec![255.0, 224.0, 120.0]); let t55: Arr<f64> = (R_6802.f())(self, &(Arr::of(vec![76.0, 168.0, 120.0])), 0.7, f64::NAN); R::new(S37 { d: [JC::new(t51), JC::new(t52), JC::new(t53), JC::new(t54), JC::new(t55)], x: Default::default() }) };
        (Arr::<[f64; 3]>::of(vec![[51.0, 51.0, 0.0], [58.0, 56.0, 0.35], [92.0, 54.0, 0.7]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut f_6837: [f64; 3] = b0_; let mut n_6838: i64 = b1_;         let mut S_6839: Arr<Sym> = <Arr<Sym>>::u();
        S_6839 = self.g_PINK_6280.clone().get(self.f_clamp_2_2(i64f(m::floor(((st_6803.od_.get() - (f_6837[2] * (if (st_6803.od_.get() > 2.9) { 0.0 } else { 0.8 }))) + 0.5))), 0, 3));
        if ((n_6838 == 2) && (st_6803.od_.get() < 0.5)) {
            S_6839 = self.g_PINK_6280.get(0);;
        }
        self.f_rowsAt_901_2(&S_6839, (f_6837[0] - ((i32i(self.st.len(S_6839.get(0))) >> (1 & 31)) as f64)), ((f_6837[1] - (S_6839.len() as f64)) + 1.0), &P1_6827, 0);
 });
        S2_6829 = self.g_VICT_6281.clone().get(self.f_clamp_2_2(i64f(m::round(st_6803.ow_.get())), 0, 3));
        if ((E_6801.ni_.get() > 0.1) && (st_6803.ow_.get() > 1.5)) {
            self.f_liteBlit_946(83.0, 53.0, 13.0, 9.0, ((0.2 * E_6801.ni_.get()) * (st_6803.ow_.get() - 1.5)), 0.75, 0.85, 1.0);
        }
        self.f_rowsAt_901_3(&S2_6829, (83 - (i32i(self.st.len(S2_6829.get(0))) >> (1 & 31))), (58 - S2_6829.len()), &P2_6828, 0);
        self.f_bowl_956(&c2_6816, &c1_6815, &c3_6817);
        self.f_jets_957(t_6804, H1_6822, lean_6820, &ww_6819, &wa_6818);
        i_3_9724 = 0;;
        'l3: while (i_3_9724 < 6) {
            q_3_9727 = (((t_6804 * 2.2) + ((i_3_9724 as f64) * 0.37)) % 1.0);;
            self.f_px_616_1((((if ((i_3_9724 % 2) != 0) { 78 } else { 62 }) as f64) + ((((i_3_9724 as f64) - 2.5) * q_3_9727) * 1.1)), (52.0 - (m::sin((q_3_9727 * 3.141592653589793)) * 2.4)), &ww_6819, f64::NAN);
            i_3_9724 = i_3_9724 + 1;
        }
        q_4_9728 = self.f_clamp_2_3(((g_6806.d[10].get() * 1.5) - 0.5), 0.0, 1.0);;
        if (q_4_9728 > 0.03) {
            i_4_9725 = 0;;
            'l4: while (i_4_9725 < 9) {
                x_6812 = ((47.0 + ((i_4_9725 as f64) * 5.6)) + (self.f_hsh_84_0(i_4_9725) * 2.0));;
                j_3_9722 = (52.0 + (7.2 * m::sqrt(m::max(0.0, (1.0 - m::sq(((x_6812 - 70.0) / 29.0)))))));;
                n_3_9730 = (((t_6804 * 1.6) + self.f_hsh_84_0((i_4_9725 * 4))) % 1.0);;
                self.f_hl_618_4((x_6812 - 1.0), j_3_9722, 4, &ww_6819, q_4_9728);
                y_6813 = j_3_9722;;
                'l5: while (y_6813 < 63.0) {
                    if (((((((y_6813 * 0.21) - (t_6804 * 3.4)) + ((i_4_9725 as f64) * 0.3)) % 1.0) + 1.0) % 1.0) < 0.58) {
                        self.f_hl_618_4(x_6812, y_6813, (1 + (i_4_9725 % 2)), &(if ((i_4_9725 % 3) != 0) { wa_6818.clone() } else { ww_6819.clone() }), q_4_9728);
                    }
                    y_6813 = y_6813 + 1.0;
                }
                self.f_hl_618_1(((x_6812 - 2.0) - (n_3_9730 * 3.0)), 62, (3.0 + (n_3_9730 * 4.0)), &ww_6819, ((q_4_9728 * (1.0 - n_3_9730)) * 0.8));
                i_4_9725 = i_4_9725 + 1;
            }
        }
    }

    fn f_line_624_0(&self, x0_4147: i64, y0_4148: i64, x1_4149: i64, y1_4150: i64, c_4151: &Arr<f64>, a_4152: f64) {
        let mut c_4151 = c_4151.clone();
        let mut dx_4153: i64 = 0;
        let mut dy_4154: i64 = 0;
        let mut n_4155: i64 = 0;
        let mut i_4156: i64 = 0;
        dx_4153 = (x1_4149 - x0_4147);
        dy_4154 = (y1_4150 - y0_4148);
        n_4155 = 1.max(dx_4153.abs().max(dy_4154.abs()));
        i_4156 = 0;;
        'l1: while (i_4156 <= n_4155) {
            self.f_px_616_1((((x0_4147 as f64) + (((dx_4153 * i_4156) as f64) / (n_4155 as f64))) + 0.5), (((y0_4148 as f64) + (((dy_4154 * i_4156) as f64) / (n_4155 as f64))) + 0.5), &c_4151, a_4152);
            i_4156 = i_4156 + 1;
        }
    }

    fn f_rowsAt_901_4(&self, S_6344: &Arr<Sym>, x_6345: i64, y_6346: i64, P_6347: &R<S41>, sh_6348: f64) {
        let mut j_6349: i64 = 0;
        let mut r_6350: Sym = Sym(0);
        let mut o_6351: i64 = 0;
        let mut i_6352: i64 = 0;
        let mut c_6353: Arr<f64> = <Arr<f64>>::u();
        j_6349 = 0;
        'l1: while (j_6349 < S_6344.len()) {
            r_6350 = S_6344.get(j_6349);
            o_6351 = (x_6345 + (if tr(sh_6348) { i64f(m::round((sh_6348 * m::pow((1.0 - ((j_6349 as f64) / (S_6344.len() as f64))), 1.3)))) } else { 0 }));
            i_6352 = 0;
            'l2: while (i_6352 < self.st.len(r_6350)) {
                c_6353 = P_6347.dg(self.st.char_at(r_6350, (i_6352 as f64)));
                if c_6353.clone().some() {
                    self.f_px_616_5((o_6351 + i_6352), (y_6346 + j_6349), &c_6353, f64::NAN);
                }
                i_6352 = i_6352 + 1;
            }
            j_6349 = j_6349 + 1;
        }
    }

    fn f_citrus_949(&self, E_6732: &R<S17>) {
        let mut R_6733: FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>>::u();
        let mut s_6734: f64 = f64::NAN;
        let mut x_6735: f64 = f64::NAN;
        let mut sh_6738: f64 = f64::NAN;
        let mut tr_6739: Arr<f64> = <Arr<f64>>::u();
        let mut P_6740: R<S41> = <R<S41>>::u();
        R_6733 = E_6732.R_.get();
        s_6734 = ((0.35 * E_6732.dy_.get()) + (0.4 * E_6732.du_.get()));
        sh_6738 = (m::sin((E_6732.gi_.get() * 1.2)) * (0.35 + (E_6732.wi_.get() * 1.7)));
        tr_6739 = (R_6733.f())(self, &(Arr::of(vec![176.0, 136.0, 112.0])), 0.6, s_6734);
        P_6740 = { let t0: Arr<f64> = (R_6733.f())(self, &(Arr::of(vec![124.0, 212.0, 148.0])), 0.7, s_6734); let t1: Arr<f64> = (R_6733.f())(self, &(Arr::of(vec![76.0, 176.0, 124.0])), 0.7, (s_6734 * 0.7)); let t2: Arr<f64> = (R_6733.f())(self, &(Arr::of(vec![52.0, 144.0, 108.0])), 0.45, (s_6734 * 0.3)); R::new(S41 { d: [JC::new(t0), JC::new(t1), JC::new(t2)], x: Default::default() }) };
        self.f_tline_654(37, 47, (37.0 + (sh_6738 * 0.2)), 36, 2, &tr_6739);
        self.f_line_624_0(37, 40, 41, 37, &tr_6739, f64::NAN);
        self.f_rowsAt_901_4(&self.g_CIT_6277, 27, 26, &P_6740, sh_6738);
        (Arr::<[f64; 2]>::of(vec![[31.0, 30.0], [38.0, 28.0], [34.0, 34.0], [42.0, 32.0], [39.0, 36.0], [29.0, 34.0], [44.0, 36.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut f_6741: [f64; 2] = b0_; let mut n_6742: i64 = b1_;         x_6735 = (f_6741[0] + (i64f(m::round(((sh_6738 * m::pow(m::max(0.0, (1.0 - ((f_6741[1] - 26.0) / 13.0))), 1.3)) + ((m::sin(((E_6732.gi_.get() * 2.0) + (n_6742 as f64))) * E_6732.wi_.get()) * 0.8)))) as f64));;
        self.f_rect_617(x_6735, f_6741[1], 2.0, 3.0, &(R_6733.f())(self, &(Arr::of(vec![255.0, 224.0, 64.0])), 0.8, 0.4), f64::NAN);
        self.f_px_616_1(x_6735, f_6741[1], &(R_6733.f())(self, &(Arr::of(vec![255.0, 251.0, 176.0])), 0.8, 0.4), f64::NAN);
 });
        self.f_rect_617(31.0, 46.0, 13.0, 2.0, &(R_6733.f())(self, &(Arr::of(vec![255.0, 156.0, 116.0])), 0.7, s_6734), f64::NAN);
        self.f_rect_617(32.0, 48.0, 11.0, 6.0, &(R_6733.f())(self, &(Arr::of(vec![232.0, 124.0, 92.0])), 0.6, (s_6734 * 0.6)), f64::NAN);
        self.f_rect_617(32.0, 48.0, 3.0, 6.0, &(R_6733.f())(self, &(Arr::of(vec![248.0, 148.0, 108.0])), 0.7, s_6734), f64::NAN);
        self.f_hl_618_0(33, 54, 9, &(R_6733.f())(self, &(Arr::of(vec![184.0, 92.0, 80.0])), 0.5, f64::NAN), f64::NAN);
    }

    fn f_rowsAt_901_5(&self, S_6344: &Arr<Sym>, x_6345: i64, y_6346: i64, P_6347: &R<S42>, sh_6348: i64) {
        let mut j_6349: i64 = 0;
        let mut r_6350: Sym = Sym(0);
        let mut o_6351: i64 = 0;
        let mut i_6352: i64 = 0;
        let mut c_6353: Arr<f64> = <Arr<f64>>::u();
        j_6349 = 0;
        'l1: while (j_6349 < S_6344.len()) {
            r_6350 = S_6344.get(j_6349);
            o_6351 = (x_6345 + (if (sh_6348 != 0) { i64f(m::round(((sh_6348 as f64) * m::pow((1.0 - ((j_6349 as f64) / (S_6344.len() as f64))), 1.3)))) } else { 0 }));
            i_6352 = 0;
            'l2: while (i_6352 < self.st.len(r_6350)) {
                c_6353 = P_6347.dg(self.st.char_at(r_6350, (i_6352 as f64)));
                if c_6353.clone().some() {
                    self.f_px_616_5((o_6351 + i_6352), (y_6346 + j_6349), &c_6353, f64::NAN);
                }
                i_6352 = i_6352 + 1;
            }
            j_6349 = j_6349 + 1;
        }
    }

    fn f_orchids_952(&self, E_6761: &R<S17>) {
        let mut R_6762: FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>>::u();
        let mut n_6763: i64 = 0;
        let mut i_6764: i64 = 0;
        let mut u_6765: f64 = f64::NAN;
        let mut x_6766: f64 = f64::NAN;
        let mut y_6767: f64 = f64::NAN;
        let mut g1_6768: Arr<f64> = <Arr<f64>>::u();
        let mut P_6769: Arr<R<S42>> = <Arr<R<S42>>>::u();
        let mut o_6770: [f64; 5] = <[f64; 5]>::u();
        let mut N_6771: f64 = f64::NAN;
        let mut sw_6772: f64 = f64::NAN;
        let mut k_6773: f64 = f64::NAN;
        let mut S_6774: Arr<Sym> = <Arr<Sym>>::u();
        let mut f_6775: f64 = f64::NAN;
        let mut j_6776: i64 = 0;
        let mut i_2_9703: i64 = 0;
        let mut u_3_9706: f64 = f64::NAN;
        R_6762 = E_6761.R_.get();
        g1_6768 = (R_6762.f())(self, &(Arr::of(vec![108.0, 184.0, 124.0])), 0.7, 0.2);
        P_6769 = Arr::<R<S42>>::of(vec![{ let t0: Arr<f64> = (R_6762.f())(self, &(Arr::of(vec![255.0, 112.0, 192.0])), 0.9, 0.35); let t1: Arr<f64> = (R_6762.f())(self, &(Arr::of(vec![255.0, 240.0, 252.0])), 0.9, 0.3); let t2: Arr<f64> = (R_6762.f())(self, &(Arr::of(vec![255.0, 216.0, 80.0])), 0.9, 0.3); let t3: Arr<f64> = g1_6768.clone(); R::new(S42 { d: [JC::new(t0), JC::new(t1), JC::new(t2), JC::new(t3)], x: Default::default() }) }, { let t4: Arr<f64> = (R_6762.f())(self, &(Arr::of(vec![255.0, 244.0, 228.0])), 0.9, 0.35); let t5: Arr<f64> = (R_6762.f())(self, &(Arr::of(vec![255.0, 192.0, 216.0])), 0.9, 0.3); let t6: Arr<f64> = (R_6762.f())(self, &(Arr::of(vec![255.0, 144.0, 56.0])), 0.9, 0.3); let t7: Arr<f64> = g1_6768.clone(); R::new(S42 { d: [JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7)], x: Default::default() }) }]);
        n_6763 = 0;;
        'l1: while (n_6763 < 2) {
            o_6770 = self.g_OSP_6333.get(n_6763);
            N_6771 = o_6770[4];
            sw_6772 = (m::sin(((E_6761.gi_.get() * 1.4) + ((n_6763 * 2) as f64))) * (0.3 + (E_6761.wi_.get() * 1.6)));
            i_6764 = 0;;
            'l2: while (i_6764 <= 18) {
                u_6765 = ((i_6764 as f64) / 18.0);;
                self.f_px_616_1(((o_6770[0] + ((o_6770[2] - o_6770[0]) * u_6765)) + (sw_6772 * u_6765)), ((o_6770[1] + ((o_6770[3] - o_6770[1]) * u_6765)) - (m::sin((u_6765 * 3.141592653589793)) * 5.0)), &g1_6768, f64::NAN);
                i_6764 = i_6764 + 1;
            }
            i_2_9703 = 0;;
            'l3: while ((i_2_9703 as f64) < N_6771) {
                u_3_9706 = (0.42 + ((0.58 * (i_2_9703 as f64)) / (N_6771 - 1.0)));;
                x_6766 = ((o_6770[0] + (((o_6770[2] - o_6770[0]) * u_3_9706) * 1.12)) + (sw_6772 * u_3_9706));;
                y_6767 = (((o_6770[1] + ((o_6770[3] - o_6770[1]) * u_3_9706)) - (m::sin((u_3_9706 * 3.141592653589793)) * 5.0)) + ((if ((i_2_9703 % 2) != 0) { 1 } else { (-1) }) as f64));;
                k_6773 = (((((E_6761.t_.get() / 52.0) + 0.2) + ((i_2_9703 as f64) * 0.13)) + ((n_6763 as f64) * 0.45)) % 1.0);;
                if (k_6773 < 0.92) {
                    S_6774 = self.g_ORCH_6282.get((if (k_6773 < 0.1) { 0 } else { (if (k_6773 < 0.17) { 1 } else { 2 }) }));
                    self.f_rowsAt_901_5(&S_6774, i64f(m::round((x_6766 - ((self.st.len(S_6774.get(0)) as f64) / 2.0)))), i64f(m::round(y_6767)), &P_6769.get(n_6763), 0);
                }
                if (k_6773 > 0.92) {
                    f_6775 = ((k_6773 - 0.92) * 52.0);
                    j_6776 = 0;
                    'l4: while (j_6776 < 3) {
                        self.f_rect_617(((x_6766 + (((j_6776 - 1) as f64) * (1.0 + (f_6775 * 1.1)))) + (m::sin(((f_6775 * 2.2) + ((j_6776 * 2) as f64))) * 1.5)), (y_6767 + (f_6775 * (3.6 + ((j_6776 as f64) * 0.8)))), 2.0, 1.0, &P_6769.at(n_6763).d[0].get(), f64::NAN);
                        j_6776 = j_6776 + 1;
                    }
                }
                i_2_9703 = i_2_9703 + 1;
            }
            n_6763 = n_6763 + 1;
        }
    }

    fn f_pick_938_6(&self, o_6577: &R<S43>, k_6578: Sym) -> f64 {
        return o_6577.dg(k_6578);
    }

    fn f_line_624_1(&self, x0_4147: i64, y0_4148: i64, x1_4149: i64, y1_4150: f64, c_4151: &Arr<f64>, a_4152: f64) {
        let mut c_4151 = c_4151.clone();
        let mut dx_4153: i64 = 0;
        let mut dy_4154: f64 = f64::NAN;
        let mut n_4155: i64 = 0;
        let mut i_4156: i64 = 0;
        dx_4153 = (x1_4149 - x0_4147);
        dy_4154 = (y1_4150 - (y0_4148 as f64));
        n_4155 = 1.max(i64f(m::round(m::max((dx_4153.abs() as f64), m::abs(dy_4154)))));
        i_4156 = 0;;
        'l1: while (i_4156 <= n_4155) {
            self.f_px_616_1((((x0_4147 as f64) + (((dx_4153 * i_4156) as f64) / (n_4155 as f64))) + 0.5), (((y0_4148 as f64) + ((dy_4154 * (i_4156 as f64)) / (n_4155 as f64))) + 0.5), &c_4151, a_4152);
            i_4156 = i_4156 + 1;
        }
    }

    fn f_addRing_954_1(&self, st_6796: &R<S8>, x_6797: f64, y_6798: i64, s_6799: f64) {
        let mut r_6800: R<S25> = <R<S25>>::u();
        r_6800 = st_6796.rg_.get().getf({  let t0 = ((st_6796.ri_.get() + 1.0) % (st_6796.rg_.r().len() as f64)); st_6796.ri_.set(t0); t0 });
        r_6800.x_.set(x_6797);;
        r_6800.y_.set((y_6798 as f64));;
        r_6800.r_.set(0.5);;
        r_6800.s_.set(s_6799);;
    }

    fn f_earPlant_953(&self, E_6777: &R<S17>) {
        let mut R_6778: FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_> = <FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>>::u();
        let mut st_6779: R<S8> = <R<S8>>::u();
        let mut z_6780: R<S26> = <R<S26>>::u();
        let mut s_6781: f64 = f64::NAN;
        let mut dt_6782: f64 = f64::NAN;
        let mut rate_6783: f64 = f64::NAN;
        let mut c1_6784: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6785: Arr<f64> = <Arr<f64>>::u();
        let mut rb_6786: Arr<f64> = <Arr<f64>>::u();
        let mut d1_6787: Arr<f64> = <Arr<f64>>::u();
        let mut d2_6788: Arr<f64> = <Arr<f64>>::u();
        let mut sm_6789: Arr<f64> = <Arr<f64>>::u();
        let mut i_6790: i64 = 0;
        let mut x_6791: f64 = f64::NAN;
        let mut y_6792: f64 = f64::NAN;
        let mut q_6793: f64 = f64::NAN;
        let mut a_6794: f64 = f64::NAN;
        let mut an_6795: f64 = f64::NAN;
        let mut q_2_9713: f64 = f64::NAN;
        let mut q_3_9714: f64 = f64::NAN;
        let mut q_4_9715: f64 = f64::NAN;
        let mut q_5_9716: f64 = f64::NAN;
        let mut y_2_9717: f64 = f64::NAN;
        let mut y_3_9718: f64 = f64::NAN;
        let mut i_2_9719: i64 = 0;
        R_6778 = E_6777.R_.get();
        st_6779 = E_6777.st_.get();
        z_6780 = st_6779.ear_.get();
        s_6781 = ((0.4 * E_6777.dy_.get()) + (0.34 * E_6777.du_.get()));
        dt_6782 = E_6777.dt_.get();
        rate_6783 = { let t0 = self.f_pick_938_6(&{ let t1: f64 = 0.3; let t2: f64 = 0.11; let t3: f64 = 0.13; let t4: f64 = 0.1; let t5: f64 = 0.06; R::new(S43 { d: [Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5)], x: Default::default() }) }, E_6777.page_.get()); if tr(t0) { t0 } else { 0.078 } };
        c1_6784 = (R_6778.f())(self, &(Arr::of(vec![116.0, 216.0, 152.0])), 0.65, s_6781);
        c2_6785 = (R_6778.f())(self, &(Arr::of(vec![72.0, 172.0, 132.0])), 0.6, (s_6781 * 0.5));
        rb_6786 = (R_6778.f())(self, &(Arr::of(vec![204.0, 244.0, 180.0])), 0.9, s_6781);
        d1_6787 = (R_6778.f())(self, &(Arr::of(vec![68.0, 168.0, 132.0])), 0.6, (s_6781 * 0.5));
        d2_6788 = (R_6778.f())(self, &(Arr::of(vec![52.0, 140.0, 120.0])), 0.4, (s_6781 * 0.3));
        sm_6789 = (R_6778.f())(self, &(Arr::of(vec![116.0, 184.0, 120.0])), 0.7, (s_6781 * 0.6));
        if !z_6780.clone().some() {
            z_6780 = {  let t6 = R::new(S26 { w_: Cell::new((0.5 + 1e-7)), th_: Cell::new((0.15 + 1e-7)), v_: Cell::new(1e-7), tip_: Cell::new(0.0), d_: Cell::new(1e-7), p_: Cell::new(1e-7) }); st_6779.ear_.set(t6.clone()); t6 };;
        }
        {  let t7 = z_6780.p_.get(); let t8 = (t7 + ((dt_6782 * (rate_6783 / 0.078)) * 0.75)); z_6780.p_.set(t8);  };
        q_6793 = (z_6780.p_.get() % 1.0);;
        if (z_6780.w_.get() >= 1.0) {
            z_6780.tip_.set(1.0);;
        }
        if tr(z_6780.tip_.get()) {
            if (z_6780.th_.get() > 0.55) {
                {  let t9 = z_6780.w_.get(); let t10 = (t9 - (dt_6782 / 1.7)); z_6780.w_.set(t10);  };
            }
            if (z_6780.w_.get() <= 0.02) {
                z_6780.w_.set(0.0);;
                z_6780.tip_.set(0.0);;
            }
        } else {
            {  let t11 = z_6780.w_.get(); let t12 = (t11 + (dt_6782 * rate_6783)); z_6780.w_.set(t12);  };
        }
        a_6794 = ((if tr(z_6780.tip_.get()) { 0.95 } else { (z_6780.w_.get() * 0.3) }) + (m::sin((E_6777.gi_.get() * 1.1)) * (0.02 + (E_6777.wi_.get() * 0.1))));;
        {  let t13 = z_6780.v_.get(); let t14 = (t13 + ((((a_6794 - z_6780.th_.get()) * 16.0) - (z_6780.v_.get() * 2.2)) * dt_6782)); z_6780.v_.set(t14);  };
        {  let t15 = z_6780.th_.get(); let t16 = (t15 + (z_6780.v_.get() * dt_6782)); z_6780.th_.set(t16);  };
        self.f_blade_902(100.0, 47.0, ((-1.25) + (m::sin(E_6777.gi_.get()) * (0.02 + (E_6777.wi_.get() * 0.07)))), 17.0, 4.0, 0.9, &d1_6787, &d2_6788, &sm_6789, f64::NAN);
        self.f_blade_902(100.0, 47.0, ((-1.75) + (m::sin(((E_6777.gi_.get() * 0.8) + 1.0)) * (0.02 + (E_6777.wi_.get() * 0.07)))), 19.0, 3.6, 0.3, &d1_6787, &d2_6788, &sm_6789, f64::NAN);
        self.f_line_624_0(100, 47, 99, 41, &sm_6789, f64::NAN);
        self.f_line_624_1(99, 41, 97, (37.0 + (z_6780.th_.get() * 2.0)), &sm_6789, f64::NAN);
        an_6795 = ((3.141592653589793 + 0.26) - (z_6780.th_.get() * 0.74));
        self.f_blade_902(98.0, (37.0 + (z_6780.th_.get() * 2.0)), an_6795, 15.0, 4.8, ((-0.3) - (z_6780.th_.get() * 0.25)), &c1_6784, &c2_6785, &rb_6786, f64::NAN);
        q_2_9713 = (15.0 * 0.96);;
        x_6791 = (98.0 + (m::cos(((an_6795 - 0.15) - (z_6780.th_.get() * 0.12))) * q_2_9713));;
        y_6792 = ((37.0 + (z_6780.th_.get() * 2.0)) + (m::sin(((an_6795 - 0.15) - (z_6780.th_.get() * 0.12))) * q_2_9713));;
        if ((z_6780.w_.get() > 0.12) && !tr(z_6780.tip_.get())) {
            self.f_hl_618_1((90.0 - (z_6780.w_.get() * 4.0)), (i64f(m::round(((37.0 + (z_6780.th_.get() * 2.0)) + (m::sin(an_6795) * 8.0)))) - 1), (2.0 + (z_6780.w_.get() * 6.0)), &self.f_mix_4(&E_6777.wa_.get(), &Arr::of(vec![88.0, 200.0, 240.0]), 0.5), 0.9);
        }
        if ((tr(z_6780.tip_.get()) && (z_6780.th_.get() > 0.55)) && (z_6780.w_.get() > 0.02)) {
            i_6790 = i64f(m::round(y_6792));;
            'l1: while (i_6790 < 53) {
                q_3_9714 = ((((i_6790 as f64) * 0.17) - (E_6777.t_.get() * 5.0)) % 1.0);;
                if (q_3_9714 < 0.0) {
                    q_3_9714 = (q_3_9714 + 1.0);;
                }
                if (q_3_9714 < 0.78) {
                    self.f_rect_617((x_6791 - (((i_6790 as f64) - y_6792) * 0.2)), (i_6790 as f64), ((if (q_3_9714 < 0.35) { 2 } else { 3 }) as f64), 1.0, &(if (q_3_9714 < 0.3) { Arr::of(vec![255.0, 255.0, 255.0]) } else { E_6777.wa_.get() }), f64::NAN);
                }
                i_6790 = i_6790 + 1;
            }
            {  let t17 = st_6779.rt_.get(); let t18 = (t17 - dt_6782); st_6779.rt_.set(t18);  };
            if (st_6779.rt_.get() < 0.0) {
                st_6779.rt_.set(0.25);;
                self.f_addRing_954_1(&st_6779, (x_6791 - 1.0), 53, 1.7);
            }
            q_4_9715 = ((E_6777.t_.get() * 3.0) % 1.0);;
            i_2_9719 = (-2);;
            'l2: while (i_2_9719 < 3) {
                if (i_2_9719 != 0) {
                    self.f_px_616_2((x_6791 + ((i_2_9719 as f64) * (1.0 + (q_4_9715 * 2.0)))), (52.0 - (m::sin((q_4_9715 * 3.141592653589793)) * ((5 - i_2_9719.abs()) as f64))), [255.0, 255.0, 255.0], f64::NAN);
                }
                i_2_9719 = i_2_9719 + 1;
            }
        }
        q_5_9716 = (z_6780.p_.get() % 1.0);;
        y_2_9717 = (12.0 + ((60.0 * q_5_9716) * q_5_9716));;
        if (q_5_9716 < 0.35) {
            self.f_px_616_5(89, 12, &E_6777.wa_.get(), f64::NAN);
        } else {
            y_3_9718 = (12.0 + (23.0 * m::sq(((q_5_9716 - 0.35) / 0.65))));;
            if (!tr(z_6780.tip_.get()) && (y_3_9718 < 32.0)) {
                self.f_vl_619_1(89, y_3_9718, 2, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                self.f_px_616_3(89, (y_3_9718 - 1.0), &E_6777.wa_.get(), f64::NAN);
            }
        }
        self.f_rect_617(96.0, 46.0, 9.0, 2.0, &(R_6778.f())(self, &(Arr::of(vec![124.0, 204.0, 232.0])), 0.7, s_6781), f64::NAN);
        self.f_rect_617(97.0, 48.0, 7.0, 5.0, &(R_6778.f())(self, &(Arr::of(vec![92.0, 176.0, 212.0])), 0.6, (s_6781 * 0.6)), f64::NAN);
        self.f_rect_617(97.0, 48.0, 2.0, 5.0, &(R_6778.f())(self, &(Arr::of(vec![120.0, 200.0, 232.0])), 0.7, s_6781), f64::NAN);
    }

    fn f_line_624_2(&self, x0_4147: f64, y0_4148: i64, x1_4149: f64, y1_4150: i64, c_4151: &Arr<f64>, a_4152: f64) {
        let mut c_4151 = c_4151.clone();
        let mut dx_4153: f64 = f64::NAN;
        let mut dy_4154: i64 = 0;
        let mut n_4155: i64 = 0;
        let mut i_4156: i64 = 0;
        dx_4153 = (x1_4149 - x0_4147);
        dy_4154 = (y1_4150 - y0_4148);
        n_4155 = 1.max(i64f(m::round(m::max(m::abs(dx_4153), (dy_4154.abs() as f64)))));
        i_4156 = 0;;
        'l1: while (i_4156 <= n_4155) {
            self.f_px_616_1(((x0_4147 + ((dx_4153 * (i_4156 as f64)) / (n_4155 as f64))) + 0.5), (((y0_4148 as f64) + (((dy_4154 * i_4156) as f64) / (n_4155 as f64))) + 0.5), &c_4151, a_4152);
            i_4156 = i_4156 + 1;
        }
    }

    fn f_vl_619_3(&self, x_4109: f64, y_4110: i64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617(x_4109, (y_4110 as f64), 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_pick_938_7(&self, o_6577: &R<S44>, k_6578: Sym) -> f64 {
        return o_6577.dg(k_6578);
    }

    fn f_addRing_954_2(&self, st_6796: &R<S8>, x_6797: f64, y_6798: f64, s_6799: f64) {
        let mut r_6800: R<S25> = <R<S25>>::u();
        r_6800 = st_6796.rg_.get().getf({  let t0 = ((st_6796.ri_.get() + 1.0) % (st_6796.rg_.r().len() as f64)); st_6796.ri_.set(t0); t0 });
        r_6800.x_.set(x_6797);;
        r_6800.y_.set(y_6798);;
        r_6800.r_.set(0.5);;
        r_6800.s_.set(s_6799);;
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_vl_619_4(&self, x_4109: f64, y_4110: f64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617(x_4109, y_4110, 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_addRing_954_3(&self, st_6796: &R<S8>, x_6797: i64, y_6798: i64, s_6799: f64) {
        let mut r_6800: R<S25> = <R<S25>>::u();
        r_6800 = st_6796.rg_.get().getf({  let t0 = ((st_6796.ri_.get() + 1.0) % (st_6796.rg_.r().len() as f64)); st_6796.ri_.set(t0); t0 });
        r_6800.x_.set((x_6797 as f64));;
        r_6800.y_.set((y_6798 as f64));;
        r_6800.r_.set(0.5);;
        r_6800.s_.set(s_6799);;
    }

    fn f_inPond_911_1(&self, x_6443: f64, y_6444: f64) -> bool {
        let mut a_6445: f64 = f64::NAN;
        let mut b_6446: f64 = f64::NAN;
        a_6445 = ((x_6443 - 70.0) / 25.5);
        b_6446 = ((y_6444 - 52.0) / 5.4);
        return (((a_6445 * a_6445) + (b_6446 * b_6446)) < 0.96);
    }

    fn f_dropsAll_960(&self, E_6840: &R<S17>, SH9_6841: &Arr<f64>, Ah_6842: f64) {
        let mut st_6843: R<S8> = <R<S8>>::u();
        let mut dt_6844: f64 = f64::NAN;
        let mut t_6845: f64 = f64::NAN;
        let mut i_6846: i64 = 0;
        let mut q_6847: R<S25> = <R<S25>>::u();
        let mut y_6848: i64 = 0;
        let mut ra_6849: f64 = f64::NAN;
        let mut d_6850: i64 = 0;
        let mut HL_6851: Arr<R<S24>> = <Arr<R<S24>>>::u();
        let mut pad_6852: [f64; 4] = <[f64; 4]>::u();
        let mut i_2_9742: i64 = 0;
        let mut i_3_9743: i64 = 0;
        let mut i_4_9744: i64 = 0;
        let mut q_3_9746: f64 = f64::NAN;
        let mut q_4_9747: f64 = f64::NAN;
        let mut q_5_9748: R<S24> = <R<S24>>::u();
        let mut y_3_9751: i64 = 0;
        st_6843 = E_6840.st_.get();
        dt_6844 = E_6840.dt_.get();
        t_6845 = E_6840.t_.get();
        ra_6849 = { let t0 = self.f_pick_938_7(&{ let t1: f64 = 0.35; let t2: f64 = 0.35; let t3: f64 = 0.2; let t4: f64 = 0.5; let t5: f64 = 0.8; let t6: f64 = 1.1; let t7: f64 = 2.0; let t8: f64 = 0.9; let t9: f64 = 1.1; let t10: f64 = 0.5; let t11: f64 = 0.35; R::new(S44 { d: [Cell::new(t1), Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11)], x: Default::default() }) }, E_6840.page_.get()); if tr(t0) { t0 } else { 0.3 } };
        i_6846 = 0;;
        'l1: while (i_6846 < st_6843.dz_.r().len()) {
            q_6847 = st_6843.dz_.r().get(i_6846);;
            {  let t12 = q_6847.a_.get(); let t13 = (t12 + dt_6844); q_6847.a_.set(t13);  };
            if (q_6847.s_.get() == 0.0) {
                if (q_6847.a_.get() > q_6847.w_.get()) {
                    q_6847.s_.set(1.0);;
                    q_6847.a_.set(0.0);;
                    {  let t14 = (48.0 + (self.f_hsh_84_1((((i_6846 as f64) * 3.1) + (i64f(m::floor((t_6845 * 3.0))) as f64))) * 44.0)); q_6847.x_.set(t14); };
                    if ((q_6847.x_.get() > 66.0) && (q_6847.x_.get() < 74.0)) {
                        {  let t15 = q_6847.x_.get(); let t16 = (t15 + 9.0); q_6847.x_.set(t16);  };
                    }
                    q_6847.y_.set((35.0 - (6.0 + (19.0 * m::sqrt(m::max(0.0, (1.0 - m::sq(((q_6847.x_.get() - 70.0) / 36.0)))))))));;
                    {  let t17 = (49.0 + (self.f_hsh_84_0(((i_6846 * 7) + i64f(m::floor(t_6845)))) * 6.0)); q_6847.g_.set(t17); };
                    q_6847.v_.set(0.0);;
                }
            } else {
                if (q_6847.a_.get() < 1.0) {
                    self.f_rect_617(q_6847.x_.get(), q_6847.y_.get(), 1.0, ((if (q_6847.a_.get() > 0.5) { 2 } else { 1 }) as f64), &E_6840.wa_.get(), f64::NAN);
                } else {
                    {  let t18 = q_6847.v_.get(); let t19 = (t18 + (70.0 * dt_6844)); q_6847.v_.set(t19);  };
                    {  let t20 = q_6847.y_.get(); let t21 = (t20 + (q_6847.v_.get() * dt_6844)); q_6847.y_.set(t21);  };
                    if (q_6847.y_.get() >= q_6847.g_.get()) {
                        self.f_addRing_954_2(&st_6843, q_6847.x_.get(), q_6847.g_.get(), 1.3);
                        q_6847.s_.set(0.0);;
                        q_6847.a_.set(0.0);;
                        {  let t22 = (((0.5 + self.f_rU_134()) * 4.0) / ra_6849); q_6847.w_.set(t22); };
                        q_6847.sp_.set(0.35);;
                        q_6847.sx_.set(q_6847.x_.get());;
                    } else {
                        self.f_vl_619_4(q_6847.x_.get(), (q_6847.y_.get() - 2.0), 3, &E_6840.wa_.get(), f64::NAN);
                        self.f_px_616_2(q_6847.x_.get(), q_6847.y_.get(), [255.0, 255.0, 255.0], f64::NAN);
                    }
                }
            }
            if (q_6847.sp_.get() > 0.0) {
                {  let t23 = q_6847.sp_.get(); let t24 = (t23 - dt_6844); q_6847.sp_.set(t24);  };
                d_6850 = (-1);
                'l2: while (d_6850 < 2) {
                    self.f_px_616_2((q_6847.sx_.get() + ((d_6850 as f64) * (1.5 + ((0.35 - q_6847.sp_.get()) * 7.0)))), ((q_6847.g_.get() - 1.0) - (m::sin((((0.35 - q_6847.sp_.get()) / 0.35) * 3.141592653589793)) * 3.0)), [255.0, 255.0, 255.0], f64::NAN);
                    d_6850 = (d_6850 + 2);;
                }
            }
            i_6846 = i_6846 + 1;
        }
        if (E_6840.aD_.get() > 0.3) {
            (Arr::<[f64; 2]>::of(vec![[57.0, 53.0], [79.0, 50.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut p_6853: [f64; 2] = b0_; let mut n_6854: i64 = b1_;         let mut X_6855: f64 = f64::NAN;
        let mut a_6856: f64 = f64::NAN;
        let mut n_2_9753: f64 = f64::NAN;
        X_6855 = p_6853[0];
        a_6856 = (self.f_clamp_2_0((((E_6840.aD_.get() * 1.4) - 0.4) - ((n_6854 as f64) * 0.2)), 0, 1) * (0.75 + (0.25 * m::sin(((t_6845 * 0.8) + ((n_6854 * 2) as f64))))));
        y_6848 = i64f(m::round((29.0 - (19.0 * m::sqrt((1.0 - (((X_6855 - 70.0) * (X_6855 - 70.0)) / 1296.0)))))));;
        'l3: while ((y_6848 as f64) < p_6853[1]) {
            q_3_9746 = (((((y_6848 as f64) * 0.15) - (t_6845 * 4.6)) + ((n_6854 as f64) * 0.4)) % 1.0);;
            q_4_9747 = (if (q_3_9746 < 0.0) { (q_3_9746 + 1.0) } else { q_3_9746 });;
            if (q_4_9747 < (0.6 * a_6856)) {
                self.f_rect_617((X_6855 + ((if (y_6848 > 34) { (if ((y_6848 % 3) == 0) { 1 } else { 0 }) } else { 0 }) as f64)), (y_6848 as f64), ((if (q_4_9747 < 0.16) { 2 } else { 1 }) as f64), 1.0, &(if (q_4_9747 < 0.22) { Arr::of(vec![255.0, 255.0, 255.0]) } else { E_6840.wa_.get() }), f64::NAN);
            }
            y_6848 = y_6848 + 1;
        }
        n_2_9753 = ((t_6845 * 3.1) % 1.0);;
        i_2_9742 = (-2);;
        'l4: while (i_2_9742 <= 2) {
            if (i_2_9742 != 0) {
                self.f_px_616_2((X_6855 + ((i_2_9742 as f64) * (1.0 + (n_2_9753 * 2.4)))), ((p_6853[1] - 1.0) - ((m::sin((n_2_9753 * 3.141592653589793)) * (6.0 - ((i_2_9742.abs() as f64) * 1.4))) * a_6856)), [255.0, 255.0, 255.0], f64::NAN);
            }
            i_2_9742 = i_2_9742 + 1;
        }
        self.f_hl_618_4((X_6855 - 2.0), p_6853[1], 6, &E_6840.wa_.get(), a_6856);
 });
        }
        if (E_6840.aD_.get() > 0.5) {
            {  let t25 = st_6843.lk_.get(); let t26 = (t25 - dt_6844); st_6843.lk_.set(t26);  };
            if (st_6843.lk_.get() < 0.0) {
                st_6843.lk_.set(0.45);;
                st_6843.ln_.set((1.0 - st_6843.ln_.get()));;
                self.f_addRing_954_3(&st_6843, (if tr(st_6843.ln_.get()) { 57 } else { 79 }), (if tr(st_6843.ln_.get()) { 53 } else { 50 }), 1.8);
            }
        }
        HL_6851 = st_6843.hl_.get();
        if ((Ah_6842 > 0.4) && (E_6840.page_.get() == Sym(74))) {
            {  let t27 = st_6843.ht_.get(); let t28 = (t27 - dt_6844); st_6843.ht_.set(t28);  };
            if (st_6843.ht_.get() < 0.0) {
                st_6843.ht_.set(0.24);;
                let _ = HL_6851.clone().push({ let t29: f64 = (80.0 + (self.f_rU_134() * 9.0)); let t30: f64 = (10.0 + 1e-7); let t31: f64 = (-34.0 + (self.f_rU_134() * 46.0)); let t32: f64 = (8.0 + 1e-7); let t33: f64 = (48.0 + (self.f_rU_134() * 14.0)); let t34: f64 = 1e-7; let t35: f64 = 0.0; R::new(S24 { x_: Cell::new(t29), y_: Cell::new(t30), vx_: Cell::new(t31), vy_: Cell::new(t32), g_: Cell::new(t33), a_: Cell::new(t34), r_: Cell::new(t35) }) });
            }
        }
        if (E_6840.first_.get() && (E_6840.page_.get() == Sym(74))) {
            i_3_9743 = 0;;
            'l5: while (i_3_9743 < 12) {
                let _ = HL_6851.push(R::new(S24 { x_: Cell::new(((44.0 + ((i_3_9743 as f64) * 4.7)) + 1e-7)), y_: Cell::new(((61 + (i_3_9743 % 2)) as f64)), vx_: Cell::new(1e-7), vy_: Cell::new(1e-7), g_: Cell::new(((61 + (i_3_9743 % 2)) as f64)), a_: Cell::new((1.0 + ((i_3_9743 as f64) * 0.4))), r_: Cell::new(1.0) }));
                i_3_9743 = i_3_9743 + 1;
            }
        }
        i_4_9744 = (HL_6851.len() - 1);;
        'l6: while (i_4_9744 >= 0) {
            'c6: {
                q_5_9748 = HL_6851.get(i_4_9744);;
                {  let t36 = q_5_9748.a_.get(); let t37 = (t36 + dt_6844); q_5_9748.a_.set(t37);  };
                if !tr(q_5_9748.r_.get()) {
                    {  let t38 = q_5_9748.vy_.get(); let t39 = (t38 + (80.0 * dt_6844)); q_5_9748.vy_.set(t39);  };
                    {  let t40 = q_5_9748.y_.get(); let t41 = (t40 + (q_5_9748.vy_.get() * dt_6844)); q_5_9748.y_.set(t41);  };
                    {  let t42 = q_5_9748.x_.get(); let t43 = (t42 + (q_5_9748.vx_.get() * dt_6844)); q_5_9748.x_.set(t43);  };
                    if (q_5_9748.y_.get() > q_5_9748.g_.get()) {
                        if self.f_inPond_911_1(q_5_9748.x_.get(), q_5_9748.g_.get()) {
                            pad_6852 = <[f64; 4]>::u();
                            self.g_PADS_6305.clone().for_each(|b0_: [f64; 4], b1_: i64| { let mut p_6857: [f64; 4] = b0_;         if ((m::abs((q_5_9748.x_.get() - p_6857[0])) < (p_6857[2] - 1.0)) && (m::abs((q_5_9748.g_.get() - p_6857[1])) < 2.5)) {
            pad_6852 = p_6857;;
        }
 });
                            if (pad_6852.some() && (q_5_9748.vy_.get() > 14.0)) {
                                q_5_9748.g_.set(pad_6852[1]);;
                                q_5_9748.y_.set(q_5_9748.g_.get());;
                                {  let t44 = q_5_9748.vy_.get(); let t45 = (t44 * (-0.4)); q_5_9748.vy_.set(t45);  };
                                {  let t46 = q_5_9748.vx_.get(); let t47 = (t46 * 0.3); q_5_9748.vx_.set(t47);  };
                            } else {
                                if pad_6852.some() {
                                    q_5_9748.r_.set(1.0);;
                                    q_5_9748.vx_.set(0.0);;
                                    q_5_9748.y_.set(q_5_9748.g_.get());;
                                } else {
                                    self.f_addRing_954_2(&st_6843, q_5_9748.x_.get(), q_5_9748.g_.get(), 1.6);
                                    q_5_9748.r_.set(2.0);;
                                    q_5_9748.a_.set(0.0);;
                                }
                            }
                        } else {
                            q_5_9748.y_.set(q_5_9748.g_.get());;
                            if (q_5_9748.vy_.get() > 14.0) {
                                {  let t48 = q_5_9748.vy_.get(); let t49 = (t48 * (-0.5)); q_5_9748.vy_.set(t49);  };
                                {  let t50 = q_5_9748.vx_.get(); let t51 = (t50 * 0.7); q_5_9748.vx_.set(t51);  };
                                if (q_5_9748.g_.get() < 60.0) {
                                    q_5_9748.g_.set(m::min(62.0, (q_5_9748.g_.get() + 5.0)));;
                                }
                            } else {
                                q_5_9748.vy_.set(0.0);;
                                q_5_9748.r_.set(1.0);;
                            }
                        }
                    }
                } else {
                    if (q_5_9748.r_.get() == 1.0) {
                        {  let t52 = q_5_9748.x_.get(); let t53 = (t52 + (q_5_9748.vx_.get() * dt_6844)); q_5_9748.x_.set(t53);  };
                        {  let t54 = q_5_9748.vx_.get(); let t55 = (t54 * (1.0 - (dt_6844 * 2.0))); q_5_9748.vx_.set(t55);  };
                    }
                }
                {  let t56 = self.f_clamp_2_0(q_5_9748.x_.get(), 34, 106); q_5_9748.x_.set(t56); };
                if (q_5_9748.r_.get() == 2.0) {
                    if (q_5_9748.a_.get() > 0.35) {
                        let _ = HL_6851.splice((i_4_9744 as f64), 1.0, vec![]);
                        break 'c6;
                    }
                    y_3_9751 = (-1);;
                    'l7: while (y_3_9751 < 2) {
                        self.f_px_616_2((q_5_9748.x_.get() + ((y_3_9751 as f64) * (1.0 + (q_5_9748.a_.get() * 9.0)))), ((q_5_9748.g_.get() - 1.0) - (m::sin(((q_5_9748.a_.get() / 0.35) * 3.141592653589793)) * ((if (y_3_9751 != 0) { 3 } else { 6 }) as f64))), [255.0, 255.0, 255.0], f64::NAN);
                        y_3_9751 = y_3_9751 + 1;
                    }
                } else {
                    self.f_rect_617(q_5_9748.x_.get(), (q_5_9748.y_.get() - 1.0), ((if (q_5_9748.a_.get() > 5.0) { 1 } else { 2 }) as f64), ((if (q_5_9748.a_.get() > 5.0) { 1 } else { 2 }) as f64), &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                    if tr(q_5_9748.r_.get()) {
                        self.f_hl_618_4(q_5_9748.x_.get(), (q_5_9748.y_.get() + 1.0), 2, &SH9_6841, 0.5);
                    }
                    if (q_5_9748.a_.get() > 6.0) {
                        let _ = HL_6851.splice((i_4_9744 as f64), 1.0, vec![]);
                    }
                }
            }
            i_4_9744 = i_4_9744 - 1;
        }
    }

    fn f_pick_938_8(&self, o_6577: &R<S45>, k_6578: Sym) -> f64 {
        return o_6577.dg(k_6578);
    }

    fn f_mistTex_908(&self) -> Ta<f32> {
        let mut y_6413: i64 = 0;
        let mut x_6414: i64 = 0;
        let mut u_6415: f64 = f64::NAN;
        let mut v_6416: f64 = f64::NAN;
        if self.g_MTX_6291.get().some() {
            return self.g_MTX_6291.get();
        }
        self.g_MTX_6291.set(Ta::<f32>::new(((64 * 64) as f64)));;
        y_6413 = 0;
        'l1: while (y_6413 < 64) {
            x_6414 = 0;
            'l2: while (x_6414 < 64) {
                u_6415 = (((x_6414 as f64) * 3.141592653589793) / 32.0);
                v_6416 = (((y_6413 as f64) * 3.141592653589793) / 32.0);
                { let t0 = self.g_MTX_6291.get(); let t1 = ((y_6413 * 64) + x_6414); let t2 = self.f_clamp_2_0((((0.42 + ((0.3 * m::sin(((u_6415 * 2.0) + (m::sin((v_6416 * 2.0)) * 1.2)))) * m::sin(((v_6416 * 2.0) + 1.0)))) + (0.24 * m::sin(((((u_6415 * 3.0) - (v_6416 * 2.0)) + 2.0) + (m::sin(u_6415) * 1.1))))) + (0.16 * m::sin(((u_6415 * 5.0) + (v_6416 * 3.0))))), 0, 1); t0.set(t1, t2); };
                x_6414 = x_6414 + 1;
            }
            y_6413 = y_6413 + 1;
        }
        return self.g_MTX_6291.get();
    }

    fn f_mistBlit_909(&self, x0_6417: i64, x1_6418: i64, y0_6419: i64, y1_6420: i64, al_6421: f64, c_6422: &Arr<f64>, ox_6423: i64, oy_6424: i64, top_6425: i64, bot_6426: i64, wd_6427: f64) {
        let l_g_MEX_6293 = self.g_MEX_6293.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut T_6428: Ta<f32> = <Ta<f32>>::u();
        let mut x_6429: i64 = 0;
        let mut y_6430: i64 = 0;
        let mut q_6431: f64 = f64::NAN;
        let mut e_6432: f64 = f64::NAN;
        let mut b_6433: i64 = 0;
        let mut r_6434: f64 = f64::NAN;
        let mut g_6435: f64 = f64::NAN;
        let mut u_6436: f64 = f64::NAN;
        let mut k_6437: i64 = 0;
        let mut sh_6438: i64 = 0;
        let mut a_6439: i64 = 0;
        let mut z_6440: i64 = 0;
        let mut x_2_9552: i64 = 0;
        if (al_6421 < 0.02) {
            return;
        }
        T_6428 = self.f_mistTex_908();
        r_6434 = c_6422.get(0);
        g_6435 = c_6422.get(1);
        u_6436 = c_6422.get(2);
        sh_6438 = (if tr(wd_6427) { 1 } else { 0 });
        a_6439 = 0.max(x0_6417);
        z_6440 = 128.min(x1_6418);
        x_6429 = a_6439;;
        'l1: while (x_6429 < z_6440) {
            l_g_MEX_6293.set(x_6429, m::min(m::min(1.0, ((((x_6429 - x0_6417) + 1) as f64) / 7.0)), (((x1_6418 - x_6429) as f64) / 7.0)));;
            x_6429 = (x_6429 + 2);;
        }
        y_6430 = y0_6419;;
        'l2: while (y_6430 < y1_6420) {
            e_6432 = (al_6421 * m::min(m::min(1.0, ((((y_6430 - y0_6419) + 1) as f64) / (top_6425 as f64))), (((y1_6420 - y_6430) as f64) / (bot_6426 as f64))));;
            k_6437 = i32i(i32i((i32i((y_6430 + oy_6424)) & i32i(63))) << (6 & 31));;
            x_2_9552 = a_6439;;
            'l3: while (x_2_9552 < z_6440) {
                'c3: {
                    q_6431 = ((T_6428.get((k_6437 + (i32i(((i32i(x_2_9552) >> (sh_6438 & 31)) + ox_6423)) & i32i(63)))) * e_6432) * l_g_MEX_6293.get(x_2_9552));;
                    if (q_6431 < 0.03) {
                        break 'c3;
                    }
                    if (q_6431 > 0.94) {
                        q_6431 = 0.94;;
                    }
                    b_6433 = (((y_6430 * 128) + x_2_9552) * 3);;
                    { let t0 = b_6433; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6434 - (l_g_fb_5.geti(b_6433) as f64)) * q_6431)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (b_6433 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6435 - (l_g_fb_5.geti((b_6433 + 1)) as f64)) * q_6431)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (b_6433 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((u_6436 - (l_g_fb_5.geti((b_6433 + 2)) as f64)) * q_6431)); l_g_fb_5.set(t6, t8);  };
                    { let t9 = (b_6433 + 3); let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((r_6434 - (l_g_fb_5.geti((b_6433 + 3)) as f64)) * q_6431)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (b_6433 + 4); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((g_6435 - (l_g_fb_5.geti((b_6433 + 4)) as f64)) * q_6431)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (b_6433 + 5); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((u_6436 - (l_g_fb_5.geti((b_6433 + 5)) as f64)) * q_6431)); l_g_fb_5.set(t15, t17);  };
                }
                x_2_9552 = (x_2_9552 + 2);;
            }
            y_6430 = y_6430 + 1;
        }
    }

    fn f_beamMaps_904(&self) -> Arr<R<S18>> {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        if self.g_BMS_6286.get().some() {
            return self.g_BMS_6286.get();
        }
        self.g_BMS_6286.set((Arr::<[f64; 2]>::of(vec![[77.0, 15.0], [70.0, 27.0]])).map(|b0_: [f64; 2], b1_: i64| -> R<S18> { let mut s_6392: [f64; 2] = b0_; let mut k_6393: i64 = b1_;         let mut a_6394: Ta<u8> = <Ta<u8>>::u();
        let mut f_6395: Ta<f32> = <Ta<f32>>::u();
        let mut x_6396: i64 = 0;
        let mut y_6397: i64 = 0;
        let mut d_6398: f64 = f64::NAN;
        a_6394 = Ta::<u8>::new(((128 * 64) as f64));
        f_6395 = Ta::<f32>::new(((128 * 64) as f64));
        y_6397 = 0;;
        'l1: while (y_6397 < 64) {
            x_6396 = 0;;
            'l2: while (x_6396 < 128) {
                d_6398 = m::sqrt(((((x_6396 as f64) - s_6392[0]) * ((x_6396 as f64) - s_6392[0])) + (((y_6397 as f64) - s_6392[1]) * ((y_6397 as f64) - s_6392[1]))));;
                { let t0 = ((y_6397 * 128) + x_6396); let t1 = self.f_clamp_2_2(i64f(m::round(((m::atan2((((y_6397 as f64) - s_6392[1]) + 0.5), ((x_6396 as f64) - s_6392[0])) / 3.141592653589793) * 255.0))), 0, 255); a_6394.seti(t0, t1); };
                { let t2 = ((y_6397 * 128) + x_6396); let t3 = (((((if (y_6397 < 20) { 0.0 } else { self.f_clamp_2_0((((y_6397 - 19) as f64) / 8.0), 0, 1) }) * self.f_clamp_2_0(((d_6398 - 12.0) / 22.0), 0, 1)) * self.f_clamp_2_0((1.5 - (d_6398 / 72.0)), 0, 1)) * (if (l_g_ZONE_130.geti(((y_6397 * 128) + x_6396)) != 0) { 0.45 } else { 1.0 })) * (if (y_6397 > 58) { 0.6 } else { 1.0 })); f_6395.set(t2, t3); };
                x_6396 = x_6396 + 1;
            }
            y_6397 = y_6397 + 1;
        }
        return R::new(S18 { a_: JC::new(a_6394.clone()), f_: JC::new(f_6395.clone()) });
 }));;
        return self.g_BMS_6286.get();
    }

    fn f_beamTable_906(&self, p_6399: f64, n_6400: i64) {
        let l_g_BT_6288 = self.g_BT_6288.sl();
        let mut i_6401: i64 = 0;
        let mut v_6402: f64 = f64::NAN;
        i_6401 = 0;
        'l1: while (i_6401 < 256) {
            v_6402 = ((m::sin(((((i_6401 as f64) * 0.142) * (n_6400 as f64)) + p_6399)) * 0.6) + (m::sin((((((i_6401 as f64) * 0.083) * (n_6400 as f64)) - (p_6399 * 0.6)) + 1.0)) * 0.5));
            l_g_BT_6288.set(i_6401, (if (v_6402 < 0.05) { 0.0 } else { (if (v_6402 > 0.55) { 1.0 } else { ((v_6402 - 0.05) * 2.0) }) }));;
            i_6401 = i_6401 + 1;
        }
    }

    fn f_beamBlit_907(&self, m_6403: &R<S18>, c_6404: [f64; 3], al_6405: f64, sC_6406: &Ta<f32>) {
        let l_g_BT_6288 = self.g_BT_6288.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut A_6407: Ta<u8> = <Ta<u8>>::u();
        let mut F_6408: Ta<f32> = <Ta<f32>>::u();
        let mut i_6409: i64 = 0;
        let mut n_6410: i64 = 0;
        let mut q_6411: f64 = f64::NAN;
        let mut b_6412: i64 = 0;
        A_6407 = m_6403.a_.get();
        F_6408 = m_6403.f_.get();
        i_6409 = (20 * 128);
        n_6410 = (63 * 128);
        'l1: while (i_6409 < n_6410) {
            'c1: {
                q_6411 = (F_6408.get(i_6409) * l_g_BT_6288.get(A_6407.geti(i_6409)));;
                if (q_6411 < 0.02) {
                    break 'c1;
                }
                q_6411 = (q_6411 * al_6405);;
                if sC_6406.clone().some() {
                    q_6411 = (q_6411 * sC_6406.get((i_6409 % 128)));;
                }
                b_6412 = (i_6409 * 3);;
                l_g_fb_5.set(b_6412, m::min(255.0, ((l_g_fb_5.geti(b_6412) as f64) + (c_6404[0] * q_6411))));;
                l_g_fb_5.set((b_6412 + 1), m::min(255.0, ((l_g_fb_5.geti((b_6412 + 1)) as f64) + (c_6404[1] * q_6411))));;
                l_g_fb_5.set((b_6412 + 2), m::min(255.0, ((l_g_fb_5.geti((b_6412 + 2)) as f64) + (c_6404[2] * q_6411))));;
            }
            i_6409 = i_6409 + 1;
        }
    }

    fn f_lerp_3_2(&self, a_321: f64, b_322: i64, t_323: f64) -> f64 {
        return (a_321 + (((b_322 as f64) - a_321) * t_323));
    }

    fn f_petals_963(&self, E_6858: &R<S17>) {
        let mut L_6859: Arr<R<S25>> = <Arr<R<S25>>>::u();
        let mut i_6860: i64 = 0;
        let mut q_6861: R<S25> = <R<S25>>::u();
        let mut p_6862: f64 = f64::NAN;
        let mut x_6863: f64 = f64::NAN;
        let mut y_6864: f64 = f64::NAN;
        let mut on_6865: bool = false;
        let mut dt_6866: f64 = f64::NAN;
        let mut C9_6867: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        L_6859 = E_6858.st_.r().pt_.get();
        on_6865 = (E_6858.page_.get() == Sym(89));
        dt_6866 = E_6858.dt_.get();
        C9_6867 = Arr::<Arr<f64>>::of(vec![(E_6858.R_.get().f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])), 1.0, 0.5), (E_6858.R_.get().f())(self, &(Arr::of(vec![255.0, 152.0, 200.0])), 1.0, 0.5), (E_6858.R_.get().f())(self, &(Arr::of(vec![255.0, 212.0, 228.0])), 1.0, 0.5)]);
        i_6860 = 0;;
        'l1: while (i_6860 < L_6859.len()) {
            'c1: {
                q_6861 = L_6859.get(i_6860);;
                if (E_6858.first_.get() && on_6865) {
                    q_6861.p_.set(((i_6860 as f64) / (L_6859.len() as f64)));;
                }
                if (q_6861.p_.get() >= 1.0) {
                    if (!on_6865 || (E_6858.t_.get() < E_6858.st_.r().pw_.get())) {
                        break 'c1;
                    }
                    q_6861.p_.set(0.0);;
                    E_6858.st_.r().pw_.set((E_6858.t_.get() + 0.3));;
                    {  let t0 = self.f_hsh_84_0((i_6860 + i64f(m::floor(E_6858.t_.get())))); q_6861.k_.set(t0); };
                }
                {  let t1 = q_6861.p_.get(); let t2 = (t1 + ((dt_6866 * (0.13 + (0.09 * E_6858.gust_.get()))) * (0.85 + (q_6861.k_.get() * 0.3)))); q_6861.p_.set(t2);  };
                p_6862 = m::min(1.0, q_6861.p_.get());;
                x_6863 = ((self.f_lerp_3_2((24.0 + (q_6861.k_.get() * 16.0)), 86, p_6862) + ((m::sin(((p_6862 * 7.0) + (i_6860 as f64))) * (1.0 - p_6862)) * 7.0)) + ((m::sin((p_6862 * 3.141592653589793)) * 14.0) * (q_6861.k_.get() - 0.2)));;
                y_6864 = (if (p_6862 < 0.6) { (34.0 + (m::sin(((p_6862 / 0.6) * 3.141592653589793)) * (9.0 + (q_6861.k_.get() * 6.0)))) } else { (34.0 - (m::pow(((p_6862 - 0.6) / 0.4), 1.3) * 29.0)) });;
                self.f_rect_617(x_6863, y_6864, ((if (m::sin(((E_6858.t_.get() * 6.0) + ((i_6860 * 2) as f64))) > 0.0) { 3 } else { 2 }) as f64), 2.0, &C9_6867.get((i_6860 % 3)), f64::NAN);
            }
            i_6860 = i_6860 + 1;
        }
    }

    fn f_leaf_651_1(&self, x_4439: f64, y_4440: f64, ang_4441: f64, len_4442: i64, wid_4443: i64, bend_4444: f64, col_4445: &Arr<f64>, rib_4446: &Arr<f64>) {
        let mut x_4439 = x_4439;
        let mut y_4440 = y_4440;
        let mut i_4447: i64 = 0;
        let mut j_4448: f64 = f64::NAN;
        let mut n_4449: i64 = 0;
        let mut hw_4450: f64 = f64::NAN;
        let mut a_4451: f64 = f64::NAN;
        let mut dx_4452: f64 = f64::NAN;
        let mut dy_4453: f64 = f64::NAN;
        let mut u_4454: f64 = f64::NAN;
        let mut col_2_8639: Arr<f64> = <Arr<f64>>::u();
        let mut rib_2_8640: Arr<f64> = <Arr<f64>>::u();
        n_4449 = i64f(m::ceil(((len_4442 as f64) * 1.3)));
        col_2_8639 = self.f_C_1(&col_4445);;
        rib_2_8640 = (if rib_4446.clone().some() { self.f_C_1(&rib_4446) } else { <Arr<f64>>::u() });;
        i_4447 = 0;;
        'l1: while (i_4447 <= n_4449) {
            u_4454 = ((i_4447 as f64) / (n_4449 as f64));
            a_4451 = (ang_4441 + (bend_4444 * u_4454));;
            dx_4452 = m::cos(a_4451);;
            dy_4453 = m::sin(a_4451);;
            x_4439 = (x_4439 + ((dx_4452 * (len_4442 as f64)) / (n_4449 as f64)));;
            y_4440 = (y_4440 + ((dy_4453 * (len_4442 as f64)) / (n_4449 as f64)));;
            hw_4450 = ((wid_4443 as f64) * m::sin((3.141592653589793 * m::pow(u_4454, 0.75))));;
            j_4448 = (-hw_4450);;
            'l2: while (j_4448 <= hw_4450) {
                self.f_px_616_1((x_4439 - (dy_4453 * j_4448)), (y_4440 + (dx_4452 * j_4448)), &col_2_8639, f64::NAN);
                j_4448 = (j_4448 + 0.6);;
            }
            if (rib_2_8640.clone().some() && (u_4454 < 0.92)) {
                self.f_px_616_1(x_4439, y_4440, &rib_2_8640, f64::NAN);
            }
            i_4447 = i_4447 + 1;
        }
    }

    fn f_anon_965(&self, c_6869: &R<S9>, o_6870: &R<S0>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut k_6871: R<S12> = <R<S12>>::u();
        let mut t_6872: f64 = f64::NAN;
        let mut dt_6873: f64 = f64::NAN;
        let mut m_6874: R<S13> = <R<S13>>::u();
        let mut rm_6875: R<S14> = <R<S14>>::u();
        let mut st_6876: R<S8> = <R<S8>>::u();
        let mut i_6877: i64 = 0;
        let mut j_6878: i64 = 0;
        let mut n_6879: f64 = f64::NAN;
        let mut x_6880: i64 = 0;
        let mut y_6881: f64 = f64::NAN;
        let mut q_6883: f64 = f64::NAN;
        let mut first_6884: bool = false;
        let mut page_6885: Sym = Sym(0);
        let mut tn_6886: i64 = 0;
        let mut pg_6887: Sym = Sym(0);
        let mut Lg_6890: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut tp_6891: Arr<f64> = <Arr<f64>>::u();
        let mut f5_6892: f64 = f64::NAN;
        let mut A0_6894: Arr<f64> = <Arr<f64>>::u();
        let mut A1_6895: Arr<f64> = <Arr<f64>>::u();
        let mut A2_6896: Arr<f64> = <Arr<f64>>::u();
        let mut SN_6897: Arr<f64> = <Arr<f64>>::u();
        let mut SH_6898: Arr<f64> = <Arr<f64>>::u();
        let mut lt_6899: Arr<f64> = <Arr<f64>>::u();
        let mut lp_6900: Arr<f64> = <Arr<f64>>::u();
        let mut lr_6901: Arr<f64> = <Arr<f64>>::u();
        let mut ls_6902: Arr<f64> = <Arr<f64>>::u();
        let mut g_6903: R<S15> = <R<S15>>::u();
        let mut gr_6904: Arr<f64> = <Arr<f64>>::u();
        let mut du_6905: f64 = f64::NAN;
        let mut ni_6906: f64 = f64::NAN;
        let mut dy_6907: f64 = f64::NAN;
        let mut lamp_6908: f64 = f64::NAN;
        let mut w_6909: f64 = f64::NAN;
        let mut stv_6910: f64 = f64::NAN;
        let mut aP_6911: f64 = f64::NAN;
        let mut aW_6912: f64 = f64::NAN;
        let mut aO_6913: f64 = f64::NAN;
        let mut aG_6914: f64 = f64::NAN;
        let mut aS_6915: f64 = f64::NAN;
        let mut aH_6916: f64 = f64::NAN;
        let mut aC_6917: f64 = f64::NAN;
        let mut aN_6918: f64 = f64::NAN;
        let mut aD_6919: f64 = f64::NAN;
        let mut aE_6920: f64 = f64::NAN;
        let mut aR_6921: f64 = f64::NAN;
        let mut flick_6922: f64 = f64::NAN;
        let mut wmL_6923: f64 = f64::NAN;
        let mut wm_6924: [f64; 3] = <[f64; 3]>::u();
        let mut gust_6925: f64 = f64::NAN;
        let mut bend_6926: f64 = f64::NAN;
        let mut fn_6928: i64 = 0;
        let mut fv_6929: f64 = f64::NAN;
        let mut fl_6930: f64 = f64::NAN;
        let mut fx_6931: f64 = f64::NAN;
        let mut sf_6932: R<S16> = <R<S16>>::u();
        let mut mT_6933: NMap<Arr<f64>> = <NMap<Arr<f64>>>::u();
        let sx_6938 = Cell::new(f64::NAN);
        let mut fc_6939: Arr<f64> = <Arr<f64>>::u();
        let mut wh_6940: Arr<f64> = <Arr<f64>>::u();
        let mut w1_6942: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6943: Arr<f64> = <Arr<f64>>::u();
        let mut wl_6944: Arr<f64> = <Arr<f64>>::u();
        let mut wg_6945: f64 = f64::NAN;
        let mut hd_6946: Arr<f64> = <Arr<f64>>::u();
        let mut hh_6947: Arr<f64> = <Arr<f64>>::u();
        let mut bal_6948: Arr<f64> = <Arr<f64>>::u();
        let mut bl2_6949: Arr<f64> = <Arr<f64>>::u();
        let mut bl3_6950: Arr<f64> = <Arr<f64>>::u();
        let mut L1_6951: Arr<f64> = <Arr<f64>>::u();
        let mut lit_6952: Arr<f64> = <Arr<f64>>::u();
        let mut pth_6953: Arr<f64> = <Arr<f64>>::u();
        let mut pud_6954: Arr<f64> = <Arr<f64>>::u();
        let mut shA_6955: Arr<f64> = <Arr<f64>>::u();
        let mut qf__6956: Arr<f64> = <Arr<f64>>::u();
        let Ah_6957 = Cell::new(f64::NAN);
        let mut bc_6958: Arr<f64> = <Arr<f64>>::u();
        let mut bc2_6959: Arr<f64> = <Arr<f64>>::u();
        let mut wet_6960: f64 = f64::NAN;
        let mut BR_6961: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut spN_6962: Arr<f64> = <Arr<f64>>::u();
        let mut od_6963: f64 = f64::NAN;
        let mut vy_6964: f64 = f64::NAN;
        let mut wi_6965: f64 = f64::NAN;
        let mut gi_6966: f64 = f64::NAN;
        let mut sC_6967: Ta<f32> = <Ta<f32>>::u();
        let mut wc_6968: Arr<f64> = <Arr<f64>>::u();
        let mut dl_6969: f64 = f64::NAN;
        let mut E9_6970: R<S17> = <R<S17>>::u();
        let mut fw_6971: f64 = f64::NAN;
        let mut mc_6972: Arr<f64> = <Arr<f64>>::u();
        let mut mi_6973: f64 = f64::NAN;
        let mut br_6974: f64 = f64::NAN;
        let mut bm_6975: Arr<R<S18>> = <Arr<R<S18>>>::u();
        let mut bs1_6976: f64 = f64::NAN;
        let mut bs2_6977: f64 = f64::NAN;
        let mut bs3_6978: f64 = f64::NAN;
        let mut sw_6979: f64 = f64::NAN;
        let mut fr_6980: f64 = f64::NAN;
        let mut i_2_9758: i64 = 0;
        let mut i_3_9759: i64 = 0;
        let mut i_4_9760: i64 = 0;
        let mut i_5_9761: i64 = 0;
        let mut i_6_9762: i64 = 0;
        let mut i_7_9763: i64 = 0;
        let mut i_8_9764: i64 = 0;
        let mut i_9_9765: i64 = 0;
        let mut x_2_9766: i64 = 0;
        let mut x_3_9767: i64 = 0;
        let mut x_4_9768: i64 = 0;
        let mut n_3_9770: f64 = f64::NAN;
        let mut n_4_9771: Arr<f64> = <Arr<f64>>::u();
        let mut n_5_9772: i64 = 0;
        let mut n_6_9773: f64 = f64::NAN;
        let mut y_2_9774: f64 = f64::NAN;
        let mut y_4_9776: i64 = 0;
        let mut q_3_9778: f64 = f64::NAN;
        let mut q_4_9779: f64 = f64::NAN;
        let mut q_5_9780: f64 = f64::NAN;
        let mut q_6_9781: f64 = f64::NAN;
        let mut q_7_9782: f64 = f64::NAN;
        let mut q_8_9783: f64 = f64::NAN;
        let mut q_9_9784: f64 = f64::NAN;
        let mut q_10_9785: f64 = f64::NAN;
        let mut hh_2_9786: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9788: i64 = 0;
        let mut j_4_9789: i64 = 0;
        let mut vy_2_9791: i64 = 0;
        k_6871 = self.f_wk_88(&c_6869, &o_6870);
        t_6872 = k_6871.t_.get();
        dt_6873 = k_6871.dt_.get();
        m_6874 = self.f_gmaps_923();
        rm_6875 = self.f_room_931();
        st_6876 = c_6869.st_.r().ghse_.get();
        first_6884 = !st_6876.clone().some();
        if first_6884 {
            st_6876 = { let t0 = c_6869.st_.get(); let t1 = { let t2: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t3: Arr<R<S23>> = Arr::<R<S23>>::of(vec![]); let t4: f64 = 0.0; let t5: f64 = 60.0; let t6: f64 = 1e-7; let t7: f64 = 1e-7; let t8: f64 = 20.0; let t9: f64 = 1e-7; let t10: Arr<R<S24>> = Arr::<R<S24>>::of(vec![]); let t11: f64 = 0.0; let t12: Ta<f32> = (Ta::<f32>::new(((128 + 40) as f64))).fill(1.0, f64::NAN, f64::NAN); let t13: Arr<R<S25>> = self.f_grid_642(16, 966); let t14: f64 = 0.0; let t15: f64 = 1e-7; let t16: f64 = 1e-7; let t17: f64 = 0.0; let t18: f64 = 1e-7; let t19: f64 = 0.0; let t20: f64 = 0.0; let t21: Arr<R<S25>> = self.f_grid_642(6, 967); let t22: Arr<R<S25>> = self.f_grid_642(14, 968); let t23: f64 = 1e-7; let t24: f64 = 1e-7; R::new(S8 { q_: JC::new(t2), cl_: JC::new(t3), c_: Cell::new(t4), age_: Cell::new(t5), gu_: Cell::new(t6), gi_: Cell::new(t7), sd_: Cell::new(t8), dr_: Cell::new(t9), hl_: JC::new(t10), ht_: Cell::new(t11), sc_: JC::new(t12), rg_: JC::new(t13), ri_: Cell::new(t14), rt_: Cell::new(t15), fr_: Cell::new(t16), fk_: Cell::new(t17), lk_: Cell::new(t18), ln_: Cell::new(t19), pw_: Cell::new(t20), dz_: JC::new(t21), pt_: JC::new(t22), od_: Cell::new(t23), ow_: Cell::new(t24), pg_: Cell::new(Sym(0)), L_: JC::new(<Arr<Arr<f64>>>::u()), sfr_: JC::new(<R<S16>>::u()), stw_: Cell::new(f64::NAN), dfa_: Cell::new(f64::NAN), pp_: JC::new(<Arr<R<S25>>>::u()), p1_: JC::new(<Arr<R<S25>>>::u()), sb_: JC::new(<Arr<f64>>::u()), gd_: JC::new(<Arr<R<S25>>>::u()), ls_: JC::new(<NMap<f64>>::u()), hj_: Cell::new(f64::NAN), ear_: JC::new(<R<S26>>::u()) }) }; t0.ghse_.set(t1.clone()); t1 };;
        }
        page_6885 = { let t25 = ({ let t26: Sym = Sym(69); let t27: Sym = Sym(82); let t28: Sym = Sym(89); let t29: Sym = Sym(81); let t30: Sym = Sym(72); let t31: Sym = Sym(84); let t32: Sym = Sym(70); let t33: Sym = Sym(74); let t34: Sym = Sym(71); let t35: Sym = Sym(80); let t36: Sym = Sym(73); let t37: Sym = Sym(85); R::new(S27 { d: [Cell::new(t26), Cell::new(t27), Cell::new(t28), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t37)], x: Default::default() }) }).dg(o_6870.page_.get()); if t25.some() { t25 } else { (if k_6871.storm_.get() { Sym(85) } else { (if k_6871.snow_.get() { Sym(80) } else { (if k_6871.rain_.get() { Sym(84) } else { (if (o_6870.wind_.get() >= 19.0) { Sym(89) } else { (if k_6871.cloudy_.get() { Sym(81) } else { Sym(69) }) }) }) }) }) } };
        tn_6886 = (if (o_6870.tod_.get() == Sym(132)) { 2 } else { (if (o_6870.tod_.get() == Sym(131)) { 1 } else { 0 }) });
        pg_6887 = self.st.cat(page_6885, self.st.num((tn_6886 as f64)));
        if (st_6876.pg_.get() != page_6885) {
            if st_6876.pg_.get().some() {
                st_6876.age_.set(0.0);;
            }
            st_6876.pg_.set(page_6885);;
        }
        {  let t38 = st_6876.age_.get(); let t39 = (t38 + dt_6873); st_6876.age_.set(t39);  };
        {  let t40 = st_6876.c_.get(); let t41 = (t40 + dt_6873); st_6876.c_.set(t41);  };
        Lg_6890 = { let t42 = st_6876.L_.get(); if t42.some() { t42 } else { {  let t43 = Arr::<Arr<f64>>::of(vec![self.g_PAL_6273.dg(pg_6887).slice(f64::NAN, f64::NAN), self.g_PAL_6273.dg(pg_6887).slice(f64::NAN, f64::NAN)]); st_6876.L_.set(t43.clone()); t43 } } };
        tp_6891 = self.f_pick_938_0(&self.g_PAL_6273, pg_6887);
        f5_6892 = (1.0 - m::exp(((-dt_6873) * 0.55)));
        i_6877 = 0;;
        'l1: while (i_6877 < 27) {
            { let t44 = Lg_6890.get(0); let t45 = i_6877; let t46 = t44.get(t45); let t47 = (t46 + ((tp_6891.get(i_6877) - Lg_6890.at(0).get(i_6877)) * f5_6892)); t44.set(t45, t47);  };
            { let t48 = Lg_6890.get(1); let t49 = i_6877; let t50 = t48.get(t49); let t51 = (t50 + ((Lg_6890.at(0).get(i_6877) - Lg_6890.at(1).get(i_6877)) * f5_6892)); t48.set(t49, t51);  };
            i_6877 = i_6877 + 1;
        }
        A0_6894 = self.f_pc_971(0, &Lg_6890);
        A1_6895 = self.f_pc_971(1, &Lg_6890);
        A2_6896 = self.f_pc_971(2, &Lg_6890);
        SN_6897 = self.f_pc_971(3, &Lg_6890);
        SH_6898 = self.f_pc_971(4, &Lg_6890);
        lt_6899 = self.f_pc_971(5, &Lg_6890);
        lp_6900 = self.f_pc_971(6, &Lg_6890);
        lr_6901 = self.f_pc_971(7, &Lg_6890);
        ls_6902 = self.f_pc_971(8, &Lg_6890);
        g_6903 = R::new(S15 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() });
        gr_6904 = self.f_pick_938_1(&self.g_GR_6276, page_6885);
        i_2_9758 = 0;;
        'l2: while (i_2_9758 < self.g_GN_6275.len()) {
            self.f_setk_939(&g_6903, self.g_GN_6275.get(i_2_9758), self.f_es_969(self.g_GN_6275.get(i_2_9758), gr_6904.get(i_2_9758), (if (i_2_9758 < 5) { 0.3 } else { (if ((i_2_9758 > 9) && (i_2_9758 < 12)) { 0.8 } else { 0.5 }) }), &st_6876, dt_6873));
            i_2_9758 = i_2_9758 + 1;
        }
        {  let t52 = self.f_clamp_2_0(((g_6903.d[0].get() - 0.1) / 0.88), 0, 1); g_6903.d[0].set(t52); };
        {  let t53 = self.f_clamp_2_0(((g_6903.d[1].get() - 0.1) / 0.88), 0, 1); g_6903.d[1].set(t53); };
        du_6905 = self.f_es_969(Sym(137), ((if (tn_6886 == 1) { 1 } else { 0 }) as f64), f64::NAN, &st_6876, dt_6873);
        ni_6906 = self.f_es_969(Sym(138), ((if (tn_6886 == 2) { 1 } else { 0 }) as f64), f64::NAN, &st_6876, dt_6873);
        dy_6907 = self.f_clamp_2_0(((1.0 - du_6905) - ni_6906), 0, 1);
        lamp_6908 = self.f_es_969(Sym(139), (if (tn_6886 == 2) { (if (page_6885 == Sym(73)) { 0.6 } else { 1.0 }) } else { (if (tn_6886 == 1) { 0.8 } else { gr_6904.get(13) }) }), 0.9, &st_6876, dt_6873);
        w_6909 = g_6903.d[2].get();
        stv_6910 = self.f_es_969(Sym(140), (if ((((tn_6886 != 0) && (page_6885 != Sym(69))) && (page_6885 != Sym(82))) && (page_6885 != Sym(89))) { m::max(gr_6904.get(12), 0.7) } else { gr_6904.get(12) }), 0.7, &st_6876, dt_6873);
        aP_6911 = self.f_am_970(Sym(82), &st_6876, dt_6873, page_6885);
        aW_6912 = self.f_am_970(Sym(89), &st_6876, dt_6873, page_6885);
        aO_6913 = self.f_am_970(Sym(81), &st_6876, dt_6873, page_6885);
        aG_6914 = self.f_am_970(Sym(73), &st_6876, dt_6873, page_6885);
        aS_6915 = self.f_am_970(Sym(85), &st_6876, dt_6873, page_6885);
        aH_6916 = self.f_am_970(Sym(74), &st_6876, dt_6873, page_6885);
        aC_6917 = self.f_am_970(Sym(69), &st_6876, dt_6873, page_6885);
        aN_6918 = self.f_am_970(Sym(80), &st_6876, dt_6873, page_6885);
        aD_6919 = self.f_am_970(Sym(70), &st_6876, dt_6873, page_6885);
        aE_6920 = self.f_am_970(Sym(71), &st_6876, dt_6873, page_6885);
        aR_6921 = self.f_am_970(Sym(84), &st_6876, dt_6873, page_6885);
        flick_6922 = ((1.0 + (0.05 * m::sin((t_6872 * 1.9)))) + (0.03 * m::sin(((t_6872 * 3.1) + 1.0))));
        wmL_6923 = ((lamp_6908 * ((0.12 + (0.88 * ((du_6905 * 0.6) + ni_6906))) + (dy_6907 * (((aS_6915 * 0.5) + (aR_6921 * 0.14)) + (aE_6920 * 0.2))))) * flick_6922);
        wm_6924 = [(0.98 * wmL_6923), (0.68 * wmL_6923), (0.3 * wmL_6923)];
        {  let t54 = st_6876.gu_.get(); let t55 = (t54 + (dt_6873 * (0.5 + w_6909))); st_6876.gu_.set(t55);  };
        gust_6925 = (0.65 + ((0.35 * m::sin((st_6876.gu_.get() * 1.1))) * m::sin(((st_6876.gu_.get() * 0.43) + 1.0))));
        bend_6926 = (((w_6909 * gust_6925) * 4.0) + (m::sin((st_6876.gu_.get() * 1.7)) * (0.3 + (w_6909 * 0.9))));
        {  let t56 = st_6876.dr_.get(); let t57 = (t56 + (dt_6873 * (1.2 + (w_6909 * 9.0)))); st_6876.dr_.set(t57);  };
        {  let t58 = st_6876.sd_.get(); let t59 = (t58 + (dt_6873 * 5.0)); st_6876.sd_.set(t59);  };
        fn_6928 = i64f(m::floor((t_6872 / 7.4)));
        fv_6929 = (((t_6872 - ((fn_6928 as f64) * 7.4)) - 1.2) - (self.f_hsh_84_0(fn_6928) * 1.3));
        fl_6930 = ((aG_6914 + ((aS_6915 * 0.35) * ((fn_6928 % 2) as f64))) * (if (fv_6929 < 0.0) { 0.0 } else { (if (fv_6929 < 0.22) { (fv_6929 / 0.22) } else { m::exp(((-(fv_6929 - 0.22)) * 1.8)) }) }));
        fx_6931 = (48.0 + (self.f_hsh_84_1(((fn_6928 as f64) * 3.1)) * 44.0));
        sf_6932 = self.f_storm__921(&st_6876, (page_6885 == Sym(73)), dt_6873, t_6872);
        if (tr(sf_6932.on_.get()) && (page_6885 != Sym(85))) {
            fl_6930 = sf_6932.flash_.get();;
            fx_6931 = { let t60 = sf_6932.fx_.get(); if tr(t60) { t60 } else { 64.0 } };;
        }
        mT_6933 = <NMap<Arr<f64>>>::of();
        self.f_noClip_19();
        self.f_skyPart_977(&A0_6894, &A1_6895, &A2_6896, &sx_6938, du_6905, ni_6906, &g_6903, aO_6913, aS_6915, aH_6916, aG_6914, &st_6876, t_6872, page_6885, dt_6873, w_6909, fl_6930, fx_6931, &c_6869);
        fc_6939 = self.f_mix_4(&A2_6896, &A1_6895, 0.25);
        wh_6940 = self.f_mix_4(&SN_6897, &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        w1_6942 = self.f_mix_4(&self.f_mix_4(&self.f_T_973(&Arr::of(vec![120.0, 180.0, 164.0]), &mT_6933, &lt_6899), &A2_6896, 0.42), &wh_6940, (g_6903.d[6].get() * 0.3));
        w2_6943 = self.f_mix_4(&self.f_mix_4(&self.f_T_973(&Arr::of(vec![92.0, 164.0, 140.0]), &mT_6933, &lt_6899), &A2_6896, 0.2), &wh_6940, (g_6903.d[6].get() * 0.25));
        x_6880 = 0;;
        'l3: while (x_6880 < 128) {
            n_6879 = (4.0 * m::exp(((((-(x_6880 - 70)) * (x_6880 - 70)) as f64) / 90.0)));;
            y_6881 = ((25.0 + n_6879) + (i64f(m::round(((1.6 * m::sin((((x_6880 as f64) * 0.05) + 1.0))) + (0.9 * m::sin(((x_6880 as f64) * 0.13)))))) as f64));;
            self.f_vl_619_1(x_6880, y_6881, 10, &w1_6942, f64::NAN);
            y_2_9774 = ((28.0 + (n_6879 * 0.5)) + (i64f(m::round(((1.4 * m::sin((((x_6880 as f64) * 0.09) + 3.0))) + ((bend_6926 * 0.12) * m::sin(((x_6880 as f64) * 0.3)))))) as f64));;
            self.f_vl_619_1(x_6880, y_2_9774, 6, &w2_6943, f64::NAN);
            x_6880 = x_6880 + 1;
        }
        wl_6944 = self.f_mix_4(&self.f_T_973(&Arr::of(vec![240.0, 200.0, 164.0]), &mT_6933, &lt_6899), &A2_6896, 0.12);
        wg_6945 = m::max(m::max(m::max(m::max(du_6905, ni_6906), (aS_6915 * 0.8)), (aG_6914 * 0.6)), (g_6903.d[7].get() * 0.5));
        self.f_rect_617(85.0, 25.0, 12.0, 7.0, &wl_6944, f64::NAN);
        i_3_9759 = 0;;
        'l4: while (i_3_9759 < 5) {
            self.f_hl_618_0((83 + i_3_9759), (24 - i_3_9759), (16 - (i_3_9759 * 2)), &self.f_mix_4(&self.f_T_973(&Arr::of(vec![200.0, 108.0, 100.0]), &mT_6933, &lt_6899), &wh_6940, self.f_clamp_2_1((((g_6903.d[6].get() * 1.6) - ((i_3_9759 as f64) * 0.12)) - 0.3), 0, 0.95)), f64::NAN);
            i_3_9759 = i_3_9759 + 1;
        }
        self.f_rect_617(93.0, 17.0, 2.0, 4.0, &self.f_scl_5(&wl_6944, 0.8), f64::NAN);
        self.f_rect_617(86.0, 27.0, 2.0, 2.0, &self.f_mix_4(&self.f_T_973(&Arr::of(vec![92.0, 104.0, 144.0]), &mT_6933, &lt_6899), &Arr::of(vec![255.0, 216.0, 120.0]), wg_6945), f64::NAN);
        self.f_rect_617(90.0, 27.0, 2.0, 3.0, &self.f_mix_4(&self.f_T_973(&Arr::of(vec![92.0, 104.0, 144.0]), &mT_6933, &lt_6899), &Arr::of(vec![255.0, 216.0, 120.0]), wg_6945), f64::NAN);
        self.f_rect_617(94.0, 27.0, 2.0, 2.0, &self.f_mix_4(&self.f_T_973(&Arr::of(vec![92.0, 104.0, 144.0]), &mT_6933, &lt_6899), &Arr::of(vec![255.0, 200.0, 96.0]), wg_6945), f64::NAN);
        if (wg_6945 > 0.1) {
            self.f_warmL_976(91.0, 28, 11, 6, ((wg_6945 * 0.35) * (1.0 - (dy_6907 * 0.6))));
        }
        i_4_9760 = 0;;
        'l5: while (i_4_9760 < 8) {
            q_6883 = (((t_6872 * 0.13) + ((i_4_9760 as f64) / 8.0)) % 1.0);;
            self.f_rect_617(((93.0 + (q_6883 * (3.0 + (w_6909 * 26.0)))) + ((m::sin(((q_6883 * 7.0) + (t_6872 * 0.4))) * 1.2) * (1.0 - (w_6909 * 0.6)))), (16.0 - ((q_6883 * 13.0) * (1.0 - (0.8 * m::min(1.0, w_6909))))), ((if (q_6883 > 0.35) { 3 } else { 2 }) as f64), 2.0, &self.f_mix_4(&A2_6896, &Arr::of(vec![255.0, 255.0, 255.0]), (0.5 - (0.35 * ni_6906))), ((0.55 * (1.0 - q_6883)) * (1.0 - g_6903.d[7].get())));
            i_4_9760 = i_4_9760 + 1;
        }
        self.f_fogR_978(0.93, 0, 35, 0.0, &g_6903, &fc_6939, t_6872);
        hd_6946 = self.f_mix_4(&self.f_T_973(&Arr::of(vec![60.0, 148.0, 120.0]), &mT_6933, &lt_6899), &A2_6896, 0.06);
        hh_6947 = self.f_mix_4(&self.f_T_973(&Arr::of(vec![108.0, 192.0, 144.0]), &mT_6933, &lt_6899), &self.f_mix_4(&A2_6896, &Arr::of(vec![255.0, 216.0, 144.0]), 0.4), ((du_6905 * g_6903.d[3].get()) * 0.6));
        hh_2_9786 = self.f_mix_4(&hh_6947, &wh_6940, self.f_clamp_2_0(((g_6903.d[6].get() * 1.8) - 0.5), 0, 1));;
        self.f_rect_617(0.0, 31.0, 64.0, 6.0, &hd_6946, f64::NAN);
        self.f_rect_617(77.0, 31.0, 51.0, 6.0, &hd_6946, f64::NAN);
        self.f_hl_618_0(0, 30, 64, &hh_2_9786, f64::NAN);
        self.f_hl_618_0(77, 30, 51, &hh_2_9786, f64::NAN);
        if (g_6903.d[6].get() > 0.7) {
            self.f_hl_618_0(0, 31, 64, &hh_2_9786, f64::NAN);
            self.f_hl_618_0(77, 31, 51, &hh_2_9786, f64::NAN);
        }
        bal_6948 = self.f_mix_4(&self.f_T_973(&Arr::of(vec![76.0, 168.0, 132.0]), &mT_6933, &lt_6899), &A2_6896, 0.04);
        bl2_6949 = self.f_mix_4(&self.f_T_973(&Arr::of(vec![108.0, 196.0, 148.0]), &mT_6933, &lt_6899), &self.f_mix_4(&A2_6896, &Arr::of(vec![255.0, 216.0, 144.0]), 0.3), (0.15 + (du_6905 * 0.3)));
        bl3_6950 = self.f_mix_4(&self.f_T_973(&Arr::of(vec![56.0, 140.0, 120.0]), &mT_6933, &lt_6899), &A2_6896, 0.04);
        Arr::of([62.0, 78.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut X_7029: f64 = b0_; let mut n_7030: i64 = b1_;         let mut h_7031: f64 = f64::NAN;
        let mut s2_7032: i64 = 0;
        j_6878 = 0;;
        'l6: while (j_6878 < 13) {
            h_7031 = (Arr::<f64>::of(vec![1.0, 1.0, 2.0, 2.0, 3.0, 2.0, 3.0, 3.0, 3.0, 3.0, 3.0, 2.0, 1.0])).get(j_6878);
            s2_7032 = i64f(m::round((((bend_6926 * (1.5 + ((n_7030 as f64) * 0.2))) * m::pow((1.0 - ((j_6878 as f64) / 13.0)), 1.6)) + (m::sin((((t_6872 * 1.3) + ((n_7030 * 2) as f64)) - ((j_6878 as f64) * 0.2))) * (0.3 + (w_6909 * 0.4))))));
            self.f_hl_618_1(((X_7029 - ((i32f(h_7031) >> (1 & 31)) as f64)) + (s2_7032 as f64)), (24 + j_6878), (h_7031 + 1.0), &bal_6948, f64::NAN);
            self.f_px_616_4(((X_7029 - ((i32f(h_7031) >> (1 & 31)) as f64)) + (s2_7032 as f64)), (24 + j_6878), &bl2_6949, f64::NAN);
            if ((h_7031 > 1.0) && ((j_6878 % 3) != 1)) {
                self.f_px_616_4(((X_7029 + ((i32f(h_7031) >> (1 & 31)) as f64)) + (s2_7032 as f64)), (24 + j_6878), &bl3_6950, f64::NAN);
            }
            if ((g_6903.d[6].get() > 0.4) && ((j_6878 % 4) < 2)) {
                self.f_hl_618_2(((X_7029 - ((i32f(h_7031) >> (1 & 31)) as f64)) + (s2_7032 as f64)), (24 + j_6878), 2, &wh_6940, f64::NAN);
            }
            j_6878 = j_6878 + 1;
        }
 });
        self.f_fogR_978((0.62 + (0.14 * m::sin((t_6872 * 0.32)))), 18, 38, 1.3, &g_6903, &fc_6939, t_6872);
        L1_6951 = self.f_mix_4(&SN_6897, &SH_6898, 0.5);
        lit_6952 = self.f_mix_4(&A2_6896, &Arr::of(vec![255.0, 216.0, 144.0]), 0.4);
        pth_6953 = self.f_mix_4(&self.f_mix_4(&self.f_T_973(&Arr::of(vec![240.0, 220.0, 192.0]), &mT_6933, &lt_6899), &SN_6897, (g_6903.d[6].get() * 0.9)), &self.f_mix_4(&A1_6895, &A2_6896, 0.4), (g_6903.d[8].get() * 0.5));
        pud_6954 = self.f_mix_4(&A1_6895, &A2_6896, 0.55);
        shA_6955 = <Arr<f64>>::u();
        if (aP_6911 > 0.02) {
            shA_6955 = Arr::<f64>::of(vec![]);;
            x_2_9766 = 0;;
            'l7: while (x_2_9766 < (128 + 20)) {
                let _ = shA_6955.clone().push(self.f_shade_972((x_2_9766 - 8), aP_6911, &st_6876));
                x_2_9766 = x_2_9766 + 1;
            }
        }
        self.f_lawnBlit_941(&m_6874, &SN_6897, &L1_6951, &pth_6953, &pud_6954, (if (g_6903.d[8].get() > 0.05) { (1.75 - (g_6903.d[8].get() * 1.1)) } else { 9.0 }), &shA_6955, &SH_6898, ((du_6905 * g_6903.d[3].get()) * 0.8), &lit_6952, sx_6938.get());
        if ((aD_6919 + aR_6921) > 0.05) {
            i_5_9761 = 0;;
            'l8: while (i_5_9761 < 12) {
                n_3_9770 = ((t_6872 * 1.1) + self.f_hsh_84_1(((i_5_9761 as f64) * 7.1)));;
                j_3_9788 = i64f(m::floor(n_3_9770));;
                n_3_9770 = (n_3_9770 - (j_3_9788 as f64));;
                self.f_hl_618_3(((38.0 + (self.f_hsh_84_1((((i_5_9761 as f64) * 3.3) + ((j_3_9788 as f64) * 1.7))) * 64.0)) - (n_3_9770 * 3.0)), (37.0 + (self.f_hsh_84_1((((i_5_9761 as f64) * 5.9) + ((j_3_9788 as f64) * 2.3))) * 7.0)), (1.0 + (n_3_9770 * 6.0)), &Arr::of(vec![232.0, 248.0, 255.0]), ((0.7 * (1.0 - n_3_9770)) * (aD_6919 + (aR_6921 * 0.6))));
                i_5_9761 = i_5_9761 + 1;
            }
        }
        q_3_9778 = self.f_es_969(Sym(147), ((if (page_6885 == Sym(74)) { 1 } else { 0 }) as f64), 0.3, &st_6876, dt_6873);;
        if (q_3_9778 > 0.03) {
            i_6_9762 = 0;;
            'l9: while (i_6_9762 < 26) {
                if (self.f_hsh_84_1(((i_6_9762 as f64) * 2.7)) < q_3_9778) {
                    self.f_rect_617((35.0 + (self.f_hsh_84_1(((i_6_9762 as f64) * 1.3)) * 70.0)), (36.0 + (self.f_hsh_84_1((((i_6_9762 as f64) * 4.1) + 2.0)) * 8.0)), ((1 + (i_6_9762 % 2)) as f64), ((1 + (i_6_9762 % 2)) as f64), &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                }
                i_6_9762 = i_6_9762 + 1;
            }
        }
        self.f_anon_980(bend_6926, t_6872, w_6909, &bl2_6949, &bal_6948, &bl3_6950, &mT_6933, &lt_6899, &g_6903, &wh_6940);
        (Arr::<[f64; 2]>::of(vec![[98.0, 1.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut cn_7038: [f64; 2] = b0_;         let mut cx_7039: f64 = f64::NAN;
        let mut cb_7040: i64 = 0;
        let mut hw2_7041: i64 = 0;
        let mut of_7042: i64 = 0;
        cx_7039 = cn_7038[0];
        cb_7040 = 42;
        j_4_9789 = 0;;
        'l10: while (j_4_9789 < 17) {
            hw2_7041 = i64f(m::round(((j_4_9789 as f64) * 0.33)));
            of_7042 = i64f(m::round(((bend_6926 * 0.4) * m::sq((1.0 - ((j_4_9789 as f64) / 17.0))))));
            self.f_hl_618_2(((cx_7039 - (hw2_7041 as f64)) + (of_7042 as f64)), ((cb_7040 - 16) + j_4_9789), ((hw2_7041 * 2) + 1), &bal_6948, f64::NAN);
            self.f_hl_618_2(((cx_7039 + ((if tr(cn_7038[1]) { (-hw2_7041) } else { (hw2_7041 - i64f(m::round(((hw2_7041 as f64) * 0.6)))) }) as f64)) + (of_7042 as f64)), ((cb_7040 - 16) + j_4_9789), 1.max(i64f(m::round(((hw2_7041 as f64) * 0.7)))), &self.f_mix_4(&bal_6948, &hh_2_9786, 0.55), f64::NAN);
            if ((g_6903.d[6].get() > 0.4) && ((j_4_9789 < 4) || ((j_4_9789 % 5) == 0))) {
                self.f_hl_618_2(((cx_7039 - (hw2_7041 as f64)) + (of_7042 as f64)), ((cb_7040 - 16) + j_4_9789), (hw2_7041 + (if (j_4_9789 < 4) { (hw2_7041 + 1) } else { 1 })), &wh_6940, f64::NAN);
            }
            j_4_9789 = j_4_9789 + 1;
        }
        self.f_rect_617((cx_7039 - 2.0), ((cb_7040 + 1) as f64), 5.0, 2.0, &self.f_T_973(&Arr::of(vec![240.0, 176.0, 144.0]), &mT_6933, &lt_6899), f64::NAN);
 });
        self.f_fogR_978(0.34, 26, 46, 2.2, &g_6903, &fc_6939, t_6872);
        if (fl_6930 > 0.02) {
            qf__6956 = self.f_mix_4(&A2_6896, &Arr::of(vec![240.0, 232.0, 255.0]), 0.7);
            y_4_9776 = 24;;
            'l11: while (y_4_9776 < 46) {
                self.f_hl_618_0(0, y_4_9776, 128, &qf__6956, (fl_6930 * 0.22));
                y_4_9776 = y_4_9776 + 1;
            }
        }
        self.f_glassPart_982(&st_6876, dt_6873, page_6885, &Ah_6957, aD_6919, aS_6915, w_6909, &A2_6896, ni_6906, t_6872, &SN_6897, &A0_6894, &A1_6895, &g_6903, &m_6874, first_6884, &mT_6933, &lt_6899, aW_6912, du_6905, &wh_6940);
        bc_6958 = self.f_R_974(&Arr::of(vec![232.0, 248.0, 240.0]), 0.5, (du_6905 * 0.25), &lr_6901, wm_6924, &ls_6902);
        bc2_6959 = self.f_R_974(&Arr::of(vec![200.0, 228.0, 220.0]), 0.3, (du_6905 * 0.15), &lr_6901, wm_6924, &ls_6902);
        wet_6960 = self.f_es_969(Sym(153), (if (page_6885 == Sym(70)) { 1.0 } else { (if re_test("[RSE]", &self.st.str(page_6885)) { 0.45 } else { 0.0 }) }), 0.3, &st_6876, dt_6873);
        BR_6961 = { let t61 = self.g_BARS_6315.get(); if t61.some() { t61 } else { { let a_ = self.f_anon_987(); self.g_BARS_6315.set(a_.clone()); a_ } } };
        i_7_9763 = 0;;
        'l12: while (i_7_9763 < BR_6961.len()) {
            q_4_9779 = (BR_6961.at(i_7_9763).get(0) * 3.0);;
            n_4_9771 = (if tr(BR_6961.at(i_7_9763).get(1)) { bc_6958.clone() } else { bc2_6959.clone() });;
            l_g_fb_5.setf(q_4_9779, n_4_9771.get(0));;
            l_g_fb_5.setf((q_4_9779 + 1.0), n_4_9771.get(1));;
            l_g_fb_5.setf((q_4_9779 + 2.0), n_4_9771.get(2));;
            i_7_9763 = i_7_9763 + 1;
        }
        spN_6962 = self.f_mix_4(&A1_6895, &Arr::of(vec![64.0, 48.0, 76.0]), 0.6);
        od_6963 = self.f_clamp_2_0(((aS_6915 * m::pow(m::max(0.0, m::sin((st_6876.c_.get() * 1.5))), 6.0)) * 0.14), 0, 1);
        i_8_9764 = 0;;
        'l13: while (i_8_9764 < 2) {
            n_5_9772 = i64f(m::round((12.0 * (1.0 - od_6963))));;
            if (n_5_9772 < 1) {
                n_5_9772 = 1;;
            }
            x_3_9767 = (if (i_8_9764 != 0) { (82 - n_5_9772) } else { 58 });;
            self.f_vl_619_0((if (i_8_9764 != 0) { (82 - n_5_9772) } else { (58 + n_5_9772) }), 24, 20, &bc_6958, f64::NAN);
            if (n_5_9772 > 3) {
                self.f_rect_617((x_3_9767 as f64), 41.0, (n_5_9772 as f64), 3.0, &bc2_6959, f64::NAN);
                if (n_5_9772 > 6) {
                    self.f_hl_618_0((x_3_9767 + 1), 41, (n_5_9772 - 1), &bc_6958, f64::NAN);
                }
            }
            i_8_9764 = i_8_9764 + 1;
        }
        self.f_hl_618_0(57, 24, 27, &bc_6958, f64::NAN);
        vy_6964 = (11.0 - (g_6903.d[9].get() * 6.0));
        if (w_6909 > 0.6) {
            vy_6964 = (vy_6964 + ((m::sin((st_6876.gu_.get() * 5.0)) * 0.8) * g_6903.d[9].get()));;
        }
        vy_2_9791 = i64f(m::round(vy_6964));;
        self.f_poly_652(&Arr::<[f64; 2]>::of(vec![[74.0, 8.0], [93.0, ((vy_2_9791 + 1) as f64)], [93.0, ((vy_2_9791 + 3) as f64)], [74.0, 10.0]]), &bc_6958, f64::NAN);
        self.f_hl_618_0(88, (vy_2_9791 + 3), 5, &bc2_6959, f64::NAN);
        wi_6965 = self.f_es_969(Sym(157), { let t62 = self.f_pick_938_2(&{ let t63: f64 = 1.0; let t64: f64 = 0.28; let t65: f64 = 0.18; let t66: f64 = 0.22; let t67: f64 = 0.3; R::new(S35 { d: [Cell::new(t63), Cell::new(t64), Cell::new(t65), Cell::new(t66), Cell::new(t67)], x: Default::default() }) }, page_6885); if tr(t62) { t62 } else { 0.1 } }, 0.6, &st_6876, dt_6873);
        {  let t68 = st_6876.gi_.get(); let t69 = (t68 + (dt_6873 * (0.55 + (wi_6965 * 1.1)))); st_6876.gi_.set(t69);  };
        gi_6966 = st_6876.gi_.get();
        sC_6967 = <Ta<f32>>::u();
        wc_6968 = self.f_mix_4(&A1_6895, &A2_6896, 0.4);
        dl_6969 = (0.3 + ((0.7 * dy_6907) * m::max(g_6903.d[3].get(), 0.3)));
        if (aP_6911 > 0.02) {
            sC_6967 = st_6876.sc_.get();;
            x_4_9768 = 0;;
            'l14: while (x_4_9768 < (128 + 40)) {
                { let t70 = x_4_9768; let t71 = (1.0 - (0.95 * self.f_shade_972(x_4_9768, aP_6911, &st_6876))); sC_6967.set(t70, t71); };
                x_4_9768 = x_4_9768 + 1;
            }
        }
        E9_6970 = R::new(S17 { t_: Cell::new(t_6872), dt_: Cell::new(dt_6873), st_: JC::new(st_6876.clone()), R_: JC::new({ let lr_6901 = lr_6901.clone(); let wm_6924 = wm_6924.clone(); let ls_6902 = ls_6902.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>, a1_: f64, a2_: f64| -> Arr<f64> { w_.f_R_974(a0_, a1_, a2_, &lr_6901, wm_6924, &ls_6902) }); FnV::of(r_) }), g_: JC::new(g_6903.clone()), du_: Cell::new(du_6905), ni_: Cell::new(ni_6906), dy_: Cell::new(dy_6907), wi_: Cell::new(wi_6965), gi_: Cell::new(gi_6966), gust_: Cell::new(gust_6925), first_: Cell::new(first_6884), A0_: JC::new(A0_6894.clone()), A1_: JC::new(A1_6895.clone()), A2_: JC::new(A2_6896.clone()), page_: Cell::new(page_6885), tn_: Cell::new((tn_6886 as f64)), lamp_: Cell::new(lamp_6908), stv_: Cell::new(stv_6910), aD_: Cell::new(aD_6919), aW_: Cell::new(aW_6912), wa_: JC::new(<Arr<f64>>::u()) });
        self.f_palmTree_947(&E9_6970);
        self.f_banana_948(&E9_6970);
        self.f_fern_951(&E9_6970);
        self.f_roomBlit_943(&rm_6875, &lr_6901, wm_6924, &ls_6902, m::max(du_6905, ((aG_6914 * dy_6907) * 0.85)), aP_6911, &{ let t72 = sC_6967.clone(); if t72.some() { t72 } else { st_6876.sc_.get() } });
        fw_6971 = self.f_clamp_2_1(((wet_6960 * 0.6) + (g_6903.d[10].get() * 0.55)), 0, 0.85);
        if (fw_6971 > 0.03) {
            self.f_wetFloor_944(&rm_6875, fw_6971, g_6903.d[10].get(), t_6872);
        }
        if (stv_6910 > 0.02) {
            n_6_9773 = (0.8 + ((0.2 * m::sin((t_6872 * 2.3))) * m::sin(((t_6872 * 1.1) + 1.0))));;
            self.f_rect_617(110.0, 43.0, 7.0, 6.0, &self.f_mix_4(&self.f_R_974(&Arr::of(vec![60.0, 76.0, 92.0]), f64::NAN, f64::NAN, &lr_6901, wm_6924, &ls_6902), &Arr::of(vec![255.0, 124.0, 48.0]), stv_6910), f64::NAN);
            i_9_9765 = 0;;
            'l15: while (i_9_9765 < 7) {
                q_5_9780 = (2.0 + ((2.2 * (0.5 + (0.5 * m::sin(((t_6872 * (3.1 + ((i_9_9765 as f64) * 0.37))) + ((i_9_9765 as f64) * 2.1)))))) * stv_6910));;
                self.f_vl_619_2((110 + i_9_9765), (49.0 - q_5_9780), q_5_9780, &self.f_mix_4(&self.f_R_974(&Arr::of(vec![60.0, 76.0, 92.0]), f64::NAN, f64::NAN, &lr_6901, wm_6924, &ls_6902), &(if ((i_9_9765 % 3) != 0) { Arr::of(vec![255.0, 200.0, 80.0]) } else { Arr::of(vec![255.0, 240.0, 160.0]) }), stv_6910), f64::NAN);
                i_9_9765 = i_9_9765 + 1;
            }
            q_6_9781 = self.f_clamp_2_0(((stv_6910 * 1.6) - 0.7), 0, 1);;
            self.f_vl_619_0(113, 24, 13, &Arr::of(vec![255.0, 132.0, 88.0]), (0.4 * q_6_9781));
            self.f_hl_618_0(107, 38, 12, &Arr::of(vec![255.0, 152.0, 96.0]), (0.45 * q_6_9781));
            self.f_hl_618_0(108, 51, 10, &Arr::of(vec![255.0, 140.0, 80.0]), (0.5 * q_6_9781));
            q_7_9782 = (stv_6910 * (0.4 + (0.6 * (1.0 - dy_6907))));;
            self.f_warmL_976(104.0, 57, 30, 9, ((q_7_9782 * 0.6) * n_6_9773));
            self.f_lite_975(113.0, 45.0, 19.0, 17.0, ((q_7_9782 * 0.5) * n_6_9773), 1.1, 0.5, 0.1);
        }
        self.f_pondAll_955(&E9_6970);
        self.f_citrus_949(&E9_6970);
        self.f_orchids_952(&E9_6970);
        self.f_earPlant_953(&E9_6970);
        Arr::of(self.g_LX_6272.to_vec()).for_each(|b0_: f64, b1_: i64| { let mut X_7101: f64 = b0_; let mut n_7102: i64 = b1_;         let mut so_7103: i64 = 0;
        let mut f_7104: Arr<f64> = <Arr<f64>>::u();
        let mut Y_7105: i64 = 0;
        so_7103 = i64f(m::round((m::sin(((gi_6966 * 1.6) + ((n_7102 as f64) * 1.3))) * (0.3 + (wi_6965 * 1.8)))));
        f_7104 = self.f_R_974(&Arr::of(vec![92.0, 116.0, 128.0]), 0.7, f64::NAN, &lr_6901, wm_6924, &ls_6902);
        Y_7105 = 21;
        self.f_line_624_2(X_7101, (9 - n_7102), (X_7101 + (so_7103 as f64)), (Y_7105 - 1), &self.f_R_974(&Arr::of(vec![168.0, 196.0, 192.0]), 0.4, f64::NAN, &lr_6901, wm_6924, &ls_6902), f64::NAN);
        self.f_hl_618_2(((X_7101 + (so_7103 as f64)) - 1.0), (Y_7105 - 1), 3, &f_7104, f64::NAN);
        self.f_hl_618_2(((X_7101 + (so_7103 as f64)) - 2.0), Y_7105, 5, &f_7104, f64::NAN);
        self.f_rect_617(((X_7101 + (so_7103 as f64)) - 2.0), ((Y_7105 + 1) as f64), 5.0, 5.0, &self.f_mix_4(&self.f_R_974(&Arr::of(vec![200.0, 220.0, 224.0]), f64::NAN, f64::NAN, &lr_6901, wm_6924, &ls_6902), &Arr::of(vec![255.0, 216.0, 112.0]), lamp_6908), f64::NAN);
        self.f_rect_617(((X_7101 + (so_7103 as f64)) - 1.0), ((Y_7105 + 2) as f64), 3.0, 3.0, &self.f_mix_4(&self.f_R_974(&Arr::of(vec![220.0, 236.0, 236.0]), f64::NAN, f64::NAN, &lr_6901, wm_6924, &ls_6902), &Arr::of(vec![255.0, 246.0, 200.0]), lamp_6908), f64::NAN);
        self.f_vl_619_3((X_7101 + (so_7103 as f64)), (Y_7105 + 3), 2, &self.f_mix_4(&self.f_R_974(&Arr::of(vec![255.0, 248.0, 232.0]), f64::NAN, f64::NAN, &lr_6901, wm_6924, &ls_6902), &Arr::of(vec![255.0, 255.0, 255.0]), lamp_6908), f64::NAN);
        self.f_hl_618_2(((X_7101 + (so_7103 as f64)) - 2.0), (Y_7105 + 6), 5, &f_7104, f64::NAN);
        q_8_9783 = ((lamp_6908 * flick_6922) * (1.0 - (dy_6907 * 0.75)));;
        self.f_lite_975((X_7101 + (so_7103 as f64)), ((Y_7105 + 3) as f64), (14.0 + (5.0 * g_6903.d[7].get())), (14.0 + (5.0 * g_6903.d[7].get())), (q_8_9783 * 0.5), 1.0, 0.7, 0.25);
        self.f_warmL_976((X_7101 + (so_7103 as f64)), 53, 23, 9, (q_8_9783 * 0.24));
 });
        self.f_dropsAll_960(&E9_6970, &spN_6962, Ah_6957.get());
        mc_6972 = self.f_mix_4(&self.f_mix_4(&A2_6896, &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 * dy_6907)), &self.f_R_974(&Arr::of(vec![255.0, 240.0, 216.0]), 1.2, f64::NAN, &lr_6901, wm_6924, &ls_6902), 0.45);
        mi_6973 = self.f_es_969(Sym(158), { let t73 = self.f_pick_938_8(&{ let t74: f64 = 1.25; let t75: f64 = 0.4; let t76: f64 = 0.7; let t77: f64 = 0.55; let t78: f64 = 0.4; let t79: f64 = 0.35; let t80: f64 = 0.25; let t81: f64 = 0.3; R::new(S45 { d: [Cell::new(t74), Cell::new(t75), Cell::new(t76), Cell::new(t77), Cell::new(t78), Cell::new(t79), Cell::new(t80), Cell::new(t81)], x: Default::default() }) }, page_6885); if tr(t73) { t73 } else { 0.0 } }, 0.4, &st_6876, dt_6873);
        br_6974 = (0.72 + (0.28 * m::sin((t_6872 * 0.42))));
        if (mi_6973 > 0.03) {
            self.f_mistBlit_909(0, 48, 22, 52, ((mi_6973 * 0.62) * br_6974), &mc_6972, i64f(m::floor((t_6872 * 1.3))), i64f(m::floor((t_6872 * 2.6))), 9, 8, f64::NAN);
            self.f_mistBlit_909(82, 128, 20, 52, ((mi_6973 * 0.58) * (1.44 - br_6974)), &mc_6972, i64f(m::floor((20.0 - (t_6872 * 1.1)))), (i64f(m::floor((t_6872 * 2.3))) + 30), 9, 8, f64::NAN);
        }
        q_9_9784 = self.f_es_969(Sym(159), (if ((page_6885 == Sym(80)) || (page_6885 == Sym(71))) { 0.6 } else { 0.0 }), 0.4, &st_6876, dt_6873);;
        if (q_9_9784 > 0.03) {
            self.f_mistBlit_909(42, 100, 34, 56, q_9_9784, &self.f_mix_4(&mc_6972, &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), i64f(m::floor((t_6872 * 1.5))), i64f(m::floor((t_6872 * 4.0))), 12, 5, f64::NAN);
        }
        if (g_6903.d[7].get() > 0.15) {
            q_10_9785 = self.f_clamp_2_0(((g_6903.d[7].get() - 0.15) * 1.2), 0, 1);;
            self.f_mistBlit_909((-6), 134, 43, 64, (q_10_9785 * 1.15), &self.f_mix_4(&fc_6939, &Arr::of(vec![255.0, 255.0, 255.0]), ((0.15 * dy_6907) + 0.08)), i64f(m::floor((t_6872 * 1.5))), (9 + i64f(m::round((m::sin((t_6872 * 0.2)) * 3.0)))), 7, 2, 1.0);
            self.f_mistBlit_909((-6), 134, 32, 52, (q_10_9785 * 0.5), &fc_6939, i64f(m::floor((-t_6872))), 40, 8, 6, 1.0);
        }
        bm_6975 = self.f_beamMaps_904();
        bs1_6976 = ((self.f_clamp_2_0(g_6903.d[3].get(), 0, 1) * dy_6907) + ((aG_6914 * 0.25) * dy_6907));
        bs2_6977 = (du_6905 * self.f_clamp_2_0((((g_6903.d[3].get() + (0.25 * aO_6913)) + (0.4 * aG_6914)) + (0.3 * aH_6916)), 0, 1));
        bs3_6978 = (ni_6906 * self.f_clamp_2_0(g_6903.d[3].get(), 0, 1));
        self.f_beamTable_906(((st_6876.c_.get() * 0.13) + 1.0), 1);
        if (bs1_6976 > 0.03) {
            self.f_beamBlit_907(&bm_6975.get(0), [255.0, 232.0, 160.0], (bs1_6976 * 0.2), &sC_6967);
        }
        if (bs2_6977 > 0.03) {
            self.f_beamBlit_907(&bm_6975.get(1), [A2_6896.get(0), (A2_6896.get(1) * 0.8), (A2_6896.get(2) * 0.55)], (bs2_6977 * 0.26), &sC_6967);
        }
        if (bs3_6978 > 0.03) {
            self.f_beamBlit_907(&bm_6975.get(0), [130.0, 170.0, 255.0], (bs3_6978 * 0.27), &sC_6967);
        }
        self.f_petals_963(&E9_6970);
        sw_6979 = (m::sin((gi_6966 * 0.9)) * (0.03 + (wi_6965 * 0.09)));
        fr_6980 = ((du_6905 * 0.35) + (0.1 * dy_6907));
        self.f_leaf_651_1(132.0, 68.0, ((-2.35) + sw_6979), 30, 6, (-0.25), &self.f_R_974(&Arr::of(vec![44.0, 140.0, 116.0]), 0.25, fr_6980, &lr_6901, wm_6924, &ls_6902), &self.f_R_974(&Arr::of(vec![100.0, 196.0, 152.0]), 0.4, fr_6980, &lr_6901, wm_6924, &ls_6902));
        self.f_leaf_651_1(134.0, 60.0, ((-1.95) + (sw_6979 * 0.8)), 24, 5, (-0.5), &self.f_R_974(&Arr::of(vec![56.0, 160.0, 128.0]), 0.3, fr_6980, &lr_6901, wm_6924, &ls_6902), &self.f_R_974(&Arr::of(vec![128.0, 216.0, 164.0]), 0.4, fr_6980, &lr_6901, wm_6924, &ls_6902));
        self.f_leaf_651_1(-5.0, 70.0, ((-0.8) + sw_6979), 28, 6, 0.3, &self.f_R_974(&Arr::of(vec![44.0, 140.0, 116.0]), 0.2, fr_6980, &lr_6901, wm_6924, &ls_6902), &self.f_R_974(&Arr::of(vec![68.0, 164.0, 132.0]), 0.3, fr_6980, &lr_6901, wm_6924, &ls_6902));
        self.f_leaf_651_1(-6.0, 62.0, ((-1.1) + (sw_6979 * 0.8)), 22, 5, 0.7, &self.f_R_974(&Arr::of(vec![56.0, 160.0, 128.0]), 0.25, fr_6980, &lr_6901, wm_6924, &ls_6902), &self.f_R_974(&Arr::of(vec![88.0, 184.0, 144.0]), 0.3, fr_6980, &lr_6901, wm_6924, &ls_6902));
    }

    fn f___frame_993(&self, op_7107: f64, t_7108: f64, dt_7109: f64, tod_7110: Sym, wx_7111: Sym, wind_7112: f64, page_7113: Sym, haze_7114: f64, lights_7115: bool, k_7116: f64, tt_7117: f64, p_7118: f64) {
        let mut o_7119: R<S0> = <R<S0>>::u();
        let mut a_7120: R<S1> = <R<S1>>::u();
        let mut q_7121: R<S2> = <R<S2>>::u();
        let mut q_2_9862: R<S2> = <R<S2>>::u();
        let mut q_4_9864: R<S2> = <R<S2>>::u();
        let mut a_2_9865: R<S1> = <R<S1>>::u();
        let mut a_3_9866: R<S1> = <R<S1>>::u();
        let mut a_4_9867: R<S1> = <R<S1>>::u();
        if (op_7107 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), ghse_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_7119 = R::new(S0 { tod_: Cell::new(tod_7110), wx_: Cell::new(wx_7111), wind_: Cell::new(wind_7112), haze_: Cell::new(haze_7114), lights_: Cell::new(lights_7115), future_: Cell::new(wx_7111), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7113) });
        self.g___c_308.t_.set(t_7108);;
        self.g___c_308.dt_.set(dt_7109);;
        if (op_7107 == 1.0) {
            q_7121 = self.f_evCtx_154(&o_7119, &self.g___c_308);;
            a_7120 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7116)), t0_: Cell::new(t_7108), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7117), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7120.clone());;
            if (a_7120.d_.r().start_.get()).some() {
                self.call0((a_7120.d_.r().start_.get()), &a_7120.clone(), &q_7121.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7120.skip_.get());;
            self.g___dur_311.set(a_7120.dur_.get());;
            if a_7120.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7107 == 2.0) {
            a_2_9865 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9865.clone().some() {
                a_2_9865.tt_.set(tt_7117);;
                a_2_9865.p_.set(p_7118);;
                if (a_2_9865.d_.r().draw_.get()).some() {
                    q_2_9862 = self.f_evCtx_154(&o_7119, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9865.d_.r().draw_.get()), &a_2_9865.clone(), &q_2_9862.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7107 == 3.0) {
            a_3_9866 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9866.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9866.d_.r().end_.get()).some() {
                    q_4_9864 = self.f_evCtx_154(&o_7119, &self.g___c_308);;
                    self.call2((a_3_9866.d_.r().end_.get()), &a_3_9866.clone(), &q_4_9864.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9867 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9867.clone().some() {
            a_4_9867.tt_.set(tt_7117);;
            a_4_9867.p_.set(p_7118);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_965(&self.g___c_308, &o_7119);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_966(&self) -> R<S25> {
        return R::new(S25 { x_: Cell::new(1e-7), y_: Cell::new(1e-7), r_: Cell::new(0.0), s_: Cell::new(1e-7), a_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN), g_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), sp_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), p_: Cell::new(f64::NAN), k_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN) });
    }

    fn f_anon_967(&self, i_6981: f64) -> R<S25> {
        return R::new(S25 { x_: Cell::new(1e-7), y_: Cell::new(1e-7), r_: Cell::new(f64::NAN), s_: Cell::new(0.0), a_: Cell::new(1e-7), w_: Cell::new((0.4 + (i_6981 * 0.9))), g_: Cell::new(1e-7), v_: Cell::new(1e-7), sp_: Cell::new(1e-7), sx_: Cell::new(1e-7), p_: Cell::new(f64::NAN), k_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN) });
    }

    fn f_anon_968(&self, i_6982: f64) -> R<S25> {
        return R::new(S25 { x_: Cell::new(f64::NAN), y_: Cell::new(f64::NAN), r_: Cell::new(f64::NAN), s_: Cell::new(f64::NAN), a_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN), g_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), sp_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), p_: Cell::new(1.0), k_: Cell::new(self.f_hsh_84_1((i_6982 * 3.3))), z_: Cell::new(f64::NAN) });
    }

    fn f_anon_983(&self, i_7083: f64) -> R<S25> {
        return { let t0: f64 = ((self.f_hsh_84_1((i_7083 * 1.7)) * 140.0) - 10.0); let t1: f64 = (self.f_hsh_84_1(((i_7083 * 3.1) + 2.0)) * 48.0); let t2: f64 = self.f_hsh_84_1((i_7083 * 5.3)); R::new(S25 { x_: Cell::new(t0), y_: Cell::new(t1), r_: Cell::new(f64::NAN), s_: Cell::new(f64::NAN), a_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN), g_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), sp_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), p_: Cell::new(f64::NAN), k_: Cell::new(f64::NAN), z_: Cell::new(t2) }) };
    }

    fn f_anon_985(&self, i_7085: f64) -> R<S25> {
        return { let t0: f64 = (self.f_hsh_84_1((i_7085 * 1.9)) * 134.0); let t1: f64 = (self.f_hsh_84_1(((i_7085 * 2.9) + 1.0)) * 48.0); let t2: f64 = self.f_hsh_84_1((i_7085 * 7.3)); R::new(S25 { x_: Cell::new(t0), y_: Cell::new(t1), r_: Cell::new(f64::NAN), s_: Cell::new(f64::NAN), a_: Cell::new(f64::NAN), w_: Cell::new(f64::NAN), g_: Cell::new(f64::NAN), v_: Cell::new(f64::NAN), sp_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), p_: Cell::new(f64::NAN), k_: Cell::new(f64::NAN), z_: Cell::new(t2) }) };
    }

    fn f_anon_986(&self, i_7086: f64) -> R<S25> {
        return { let t0: f64 = (if tr((i_7086 % 3.0)) { (1.05 + (self.f_hsh_84_1(i_7086) * 0.75)) } else { 0.0 }); let t1: f64 = self.f_hsh_84_1((i_7086 * 3.3)); let t2: f64 = (36.0 + (self.f_hsh_84_1((i_7086 * 4.4)) * 68.0)); let t3: f64 = self.f_hsh_84_1((i_7086 * 7.7)); let t4: f64 = (0.12 + (self.f_hsh_84_1((i_7086 * 2.2)) * 0.16)); R::new(S25 { x_: Cell::new(t2), y_: Cell::new(f64::NAN), r_: Cell::new(t0), s_: Cell::new(f64::NAN), a_: Cell::new(t1), w_: Cell::new(f64::NAN), g_: Cell::new(f64::NAN), v_: Cell::new(t4), sp_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), p_: Cell::new(t3), k_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN) }) };
    }

    fn call3(&self, f_: u16, a0_: f64) -> R<S25> {
        match f_ {
            966 => self.f_anon_966(),
            967 => self.f_anon_967(a0_),
            968 => self.f_anon_968(a0_),
            983 => self.f_anon_983(a0_),
            985 => self.f_anon_985(a0_),
            986 => self.f_anon_986(a0_),
            _ => undef_fn(f_),
        }
    }
}
