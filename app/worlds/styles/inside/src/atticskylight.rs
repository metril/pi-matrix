// Converted from the JS world "atticskylight" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("atticskylight.bin");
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
    attc_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), attc_: Ld::ld(r) } } }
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
    pg_: Cell<Sym>,
    age_: Cell<f64>,
    gu_: Cell<f64>,
    sd_: Cell<f64>,
    dr_: Cell<f64>,
    sa_: Cell<f64>,
    cl_: JC<Arr<R<S22>>>,
    wn_: JC<Arr<f64>>,
    R_: JC<Arr<R<S23>>>,
    S_: JC<Arr<R<S24>>>,
    L_: JC<Arr<R<S25>>>,
    K_: JC<Arr<R<S26>>>,
    D_: JC<Arr<R<S27>>>,
    H_: JC<Arr<R<S28>>>,
    C_: JC<Arr<R<S29>>>,
    hb_: Cell<f64>,
    sb_: Cell<f64>,
    hg_: JC<Arr<f64>>,
    sp_: JC<Arr<f64>>,
    bw_: Cell<f64>,
    bow_: Cell<f64>,
    aD_: Cell<f64>,
    lk_: Cell<f64>,
    lo_: Cell<f64>,
    ps_: Cell<f64>,
    bx_: Cell<f64>,
    L0_: JC<Ta<f64>>,
    L1_: JC<Ta<f64>>,
    sfr_: JC<R<S16>>,
    stw_: Cell<f64>,
    dfa_: Cell<f64>,
    sk_: JC<Ta<f32>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { q_: Ld::ld(r), pg_: Ld::ld(r), age_: Ld::ld(r), gu_: Ld::ld(r), sd_: Ld::ld(r), dr_: Ld::ld(r), sa_: Ld::ld(r), cl_: Ld::ld(r), wn_: Ld::ld(r), R_: Ld::ld(r), S_: Ld::ld(r), L_: Ld::ld(r), K_: Ld::ld(r), D_: Ld::ld(r), H_: Ld::ld(r), C_: Ld::ld(r), hb_: Ld::ld(r), sb_: Ld::ld(r), hg_: Ld::ld(r), sp_: Ld::ld(r), bw_: Ld::ld(r), bow_: Ld::ld(r), aD_: Ld::ld(r), lk_: Ld::ld(r), lo_: Ld::ld(r), ps_: Ld::ld(r), bx_: Ld::ld(r), L0_: Ld::ld(r), L1_: Ld::ld(r), sfr_: Ld::ld(r), stw_: Ld::ld(r), dfa_: Ld::ld(r), sk_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S39>>,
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
    tw_: JC<Ta<u8>>,
    lw_: JC<Arr<Arr<f64>>>,
    ip_: JC<Ta<i32>>,
    iu_: JC<Ta<f32>>,
    iv_: JC<Ta<u8>>,
    pn_: JC<Ta<u8>>,
    ch_: JC<Arr<[f64; 2]>>,
    nz_: JC<Ta<f32>>,
    fr_: JC<Ta<f32>>,
    co_: JC<Ta<f32>>,
    cl_: JC<R<S20>>,
    lid_: JC<Ta<u8>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { tw_: Ld::ld(r), lw_: Ld::ld(r), ip_: Ld::ld(r), iu_: Ld::ld(r), iv_: Ld::ld(r), pn_: Ld::ld(r), ch_: Ld::ld(r), nz_: Ld::ld(r), fr_: Ld::ld(r), co_: Ld::ld(r), cl_: Ld::ld(r), lid_: Ld::ld(r) } } }
pub struct S14 {
    p_: JC<Arr<f64>>,
    c_: JC<Arr<f64>>,
    lv_: JC<Arr<f64>>,
    du_: JC<Arr<f64>>,
    fl_: JC<Arr<f64>>,
    sh_: JC<Arr<f64>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { p_: Ld::ld(r), c_: Ld::ld(r), lv_: Ld::ld(r), du_: Ld::ld(r), fl_: Ld::ld(r), sh_: Ld::ld(r) } } }
pub struct S15 {
    /// pu wn su sh sk rf ra fg fl wt fz ha sl sn
    d: [Cell<f64>; 14],
    x: Extra<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 14] = [Sym(189), Sym(185), Sym(177), Sym(187), Sym(186), Sym(188), Sym(181), Sym(184), Sym(183), Sym(180), Sym(191), Sym(182), Sym(179), Sym(178)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 189 => Some(0), 185 => Some(1), 177 => Some(2), 187 => Some(3), 186 => Some(4), 188 => Some(5), 181 => Some(6), 184 => Some(7), 183 => Some(8), 180 => Some(9), 191 => Some(10), 182 => Some(11), 179 => Some(12), 178 => Some(13), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> f64 { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S16 {
    m_: JC<R<S34>>,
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
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S18 {
    /// day dusk night
    d: [JC<R<S17>>; 3],
    x: Extra<R<S17>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> R<S17> { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S17>) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S20 {
    /// fair fair2 tall wide tornA tornB cold moon
    d: [JC<R<S21>>; 8],
    x: Extra<R<S21>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 8] = [Sym(192), Sym(193), Sym(194), Sym(142), Sym(195), Sym(196), Sym(197), Sym(198)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 192 => Some(0), 193 => Some(1), 194 => Some(2), 142 => Some(3), 195 => Some(4), 196 => Some(5), 197 => Some(6), 198 => Some(7), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> R<S21> { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S21>) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    a_: JC<Ta<u8>>,
    d_: JC<Ta<u8>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { w_: Ld::ld(r), h_: Ld::ld(r), a_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S22 {
    a_: Cell<f64>,
    x_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { a_: Ld::ld(r), x_: Ld::ld(r) } } }
pub struct S23 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    on_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S24 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    on_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S25 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    a_: Cell<f64>,
    on_: Cell<f64>,
    w_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { x_: Ld::ld(r), y_: Ld::ld(r), a_: Ld::ld(r), on_: Ld::ld(r), w_: Ld::ld(r) } } }
pub struct S26 {
    n_: Cell<f64>,
    on_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { n_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S27 {
    u_: Cell<f64>,
    v_: Cell<f64>,
    m_: Cell<f64>,
    s_: Cell<f64>,
    on_: Cell<f64>,
    w_: Cell<f64>,
    t_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { u_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r), s_: Ld::ld(r), on_: Ld::ld(r), w_: Ld::ld(r), t_: Ld::ld(r) } } }
pub struct S28 {
    n_: Cell<f64>,
    on_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { n_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S29 {
    v_: Cell<f64>,
    u_: Cell<f64>,
    on_: Cell<f64>,
    t_: Cell<f64>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { v_: Ld::ld(r), u_: Ld::ld(r), on_: Ld::ld(r), t_: Ld::ld(r) } } }
pub struct S30 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<Sym>; 12],
    x: Extra<Sym>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 12] = [Sym(136), Sym(221), Sym(222), Sym(223), Sym(224), Sym(133), Sym(225), Sym(226), Sym(227), Sym(135), Sym(228), Sym(134)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 221 => Some(1), 222 => Some(2), 223 => Some(3), 224 => Some(4), 133 => Some(5), 225 => Some(6), 226 => Some(7), 227 => Some(8), 135 => Some(9), 228 => Some(10), 134 => Some(11), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> Sym { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S31 {
    /// C P W O F R D H E N G S
    d: [JC<Arr<f64>>; 12],
    x: Extra<Arr<f64>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S31: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S31_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S31 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S31_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S31_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S32 {
    /// C0 C1 C2 P0 P1 P2 W0 W1 W2 O0 O1 O2 F0 F1 F2 R0 R1 R2 D0 D1 D2 H0 H1 H2 E0 E1 E2 N0 N1 N2 G0 G1 G2 S0 S1 S2
    d: [JC<Arr<f64>>; 36],
    x: Extra<Arr<f64>>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 36] = [Sym(229), Sym(166), Sym(168), Sym(230), Sym(231), Sym(232), Sym(233), Sym(234), Sym(235), Sym(236), Sym(237), Sym(238), Sym(239), Sym(240), Sym(241), Sym(242), Sym(243), Sym(244), Sym(245), Sym(172), Sym(174), Sym(246), Sym(247), Sym(248), Sym(249), Sym(250), Sym(251), Sym(252), Sym(253), Sym(254), Sym(255), Sym(256), Sym(257), Sym(258), Sym(259), Sym(260)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 229 => Some(0), 166 => Some(1), 168 => Some(2), 230 => Some(3), 231 => Some(4), 232 => Some(5), 233 => Some(6), 234 => Some(7), 235 => Some(8), 236 => Some(9), 237 => Some(10), 238 => Some(11), 239 => Some(12), 240 => Some(13), 241 => Some(14), 242 => Some(15), 243 => Some(16), 244 => Some(17), 245 => Some(18), 172 => Some(19), 174 => Some(20), 246 => Some(21), 247 => Some(22), 248 => Some(23), 249 => Some(24), 250 => Some(25), 251 => Some(26), 252 => Some(27), 253 => Some(28), 254 => Some(29), 255 => Some(30), 256 => Some(31), 257 => Some(32), 258 => Some(33), 259 => Some(34), 260 => Some(35), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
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
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S34 {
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
    en_: JC<Arr<R<S35>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S34 { fn ld(r: &mut Rd) -> Self { let _ = &r; S34 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S35 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S35 { fn ld(r: &mut Rd) -> Self { let _ = &r; S35 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S36 {
    g_: JC<R<S15>>,
    page_: Cell<Sym>,
    tn_: Cell<f64>,
    du_: Cell<f64>,
    ni_: Cell<f64>,
    dy_: Cell<f64>,
    warm_: Cell<f64>,
    A0_: JC<Arr<f64>>,
    A1_: JC<Arr<f64>>,
    A2_: JC<Arr<f64>>,
    lt_: JC<Arr<f64>>,
    lp_: JC<Arr<f64>>,
    fl_: Cell<f64>,
    fx_: Cell<f64>,
    fy_: Cell<f64>,
    S_: JC<Ta<f32>>,
    mT_: JC<NMap<Arr<f64>>>,
    sh_: JC<Ta<f32>>,
    gust_: Cell<f64>,
    on_: Cell<f64>,
    back_: Cell<f64>,
    CL_: JC<Arr<Arr<f64>>>,
}
impl Ld for S36 { fn ld(r: &mut Rd) -> Self { let _ = &r; S36 { g_: Ld::ld(r), page_: Ld::ld(r), tn_: Ld::ld(r), du_: Ld::ld(r), ni_: Ld::ld(r), dy_: Ld::ld(r), warm_: Ld::ld(r), A0_: Ld::ld(r), A1_: Ld::ld(r), A2_: Ld::ld(r), lt_: Ld::ld(r), lp_: Ld::ld(r), fl_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), S_: Ld::ld(r), mT_: Ld::ld(r), sh_: Ld::ld(r), gust_: Ld::ld(r), on_: Ld::ld(r), back_: Ld::ld(r), CL_: Ld::ld(r) } } }
pub struct S37 {
    _0_: Cell<Sym>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S37 { fn ld(r: &mut Rd) -> Self { let _ = &r; S37 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S38 {
    /// r w
    d: [JC<Arr<f64>>; 2],
    x: Extra<Arr<f64>>,
}
impl Ld for S38 { fn ld(r: &mut Rd) -> Self { let _ = &r; S38 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S38: [Sym; 2] = [Sym(116), Sym(121)];
#[inline] fn K_S38_(k: Sym) -> Option<usize> { match k.0 { 116 => Some(0), 121 => Some(1), _ => None } }
impl S38 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S38_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S38_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S39 {
}
impl Ld for S39 { fn ld(r: &mut Rd) -> Self { let _ = &r; S39 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S18>,
    g_SKY_KEYS_85: Arr<R<S19>>,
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
    g_PAL_6270: R<S32>,
    g_GN_6271: Arr<Sym>,
    g_GR_6272: R<S31>,
    g_XA_6280: Ta<i16>,
    g_XB_6281: Ta<i16>,
    g_SC_6282: Ta<f32>,
    g_MP_6284: JC<R<S13>>,
    g_G_6285: JC<R<S36>>,
    g_ST_6286: JC<R<S8>>,
    g_TT_6287: Cell<f64>,
    g_DT_6288: Cell<f64>,
    g_FIRST_6289: Cell<bool>,
    g_RM_6294: JC<R<S14>>,
    g_QC_6295: Arr<[f64; 3]>,
    g_ROW_6303: Ta<u8>,
    g_SN_6304: Ta<f32>,
    g_FL_6308: Ta<f32>,
    g_PANE_6319: JC<Ta<u8>>,
    g_STAR_6322: Arr<[f64; 4]>,
    g_CLD_6326: Arr<R<S37>>,
    g_FLO_6332: Arr<[f64; 2]>,
    g_BLP_6335: Arr<Sym>,
    g_FWK_6339: Arr<[f64; 2]>,
    g_FWC_6340: Arr<Arr<Arr<f64>>>,
    g_LFC_6349: Arr<Arr<f64>>,
    g_CLOT_6353: Arr<Arr<Sym>>,
    g_PUM_6359: JC<Ta<f32>>,
}
impl Core for W {
    const ID: &'static str = "atticskylight";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_DATA_3697: Ld::ld(r), g_MAPS_3702: Ld::ld(r), g_NZ_3703: Ld::ld(r), g_C64_3704: Ld::ld(r), g_RAMP_3706: Ld::ld(r), g_GAP_3707: Ld::ld(r), g_BLT_3708: Ld::ld(r), g_PUL_3709: Ld::ld(r), g_PAL_6270: Ld::ld(r), g_GN_6271: Ld::ld(r), g_GR_6272: Ld::ld(r), g_XA_6280: Ld::ld(r), g_XB_6281: Ld::ld(r), g_SC_6282: Ld::ld(r), g_MP_6284: Ld::ld(r), g_G_6285: Ld::ld(r), g_ST_6286: Ld::ld(r), g_TT_6287: Ld::ld(r), g_DT_6288: Ld::ld(r), g_FIRST_6289: Ld::ld(r), g_RM_6294: Ld::ld(r), g_QC_6295: Ld::ld(r), g_ROW_6303: Ld::ld(r), g_SN_6304: Ld::ld(r), g_FL_6308: Ld::ld(r), g_PANE_6319: Ld::ld(r), g_STAR_6322: Ld::ld(r), g_CLD_6326: Ld::ld(r), g_FLO_6332: Ld::ld(r), g_BLP_6335: Ld::ld(r), g_FWK_6339: Ld::ld(r), g_FWC_6340: Ld::ld(r), g_LFC_6349: Ld::ld(r), g_CLOT_6353: Ld::ld(r), g_PUM_6359: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_983(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut k_2_8212: i64 = 0;
        let mut k_3_8213: i64 = 0;
        let mut k_4_8214: i64 = 0;
        let mut i_2_8215: i64 = 0;
        let mut i_3_8216: i64 = 0;
        let mut i_4_8217: i64 = 0;
        let mut p_2_8222: i64 = 0;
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
        i_2_8215 = 0;;
        'l2: while (i_2_8215 < self.st.len(s_3748)) {
            v_3754 = (i32i(i32i(i32i(v_3754) << (6 & 31))) | i32f(L_3749.get((self.st.char_at(s_3748, (i_2_8215 as f64)).0 as f64))));;
            k_3755 = (k_3755 + 6);;
            if (k_3755 >= 8) {
                k_3755 = (k_3755 - 8);;
                let _ = B_3753.push(((i32i((i32i(v_3754) >> (k_3755 & 31))) & i32i(255)) as f64));
                v_3754 = (i32i(v_3754) & i32i((i32i(i32i(1) << (k_3755 & 31)) - 1)));;
            }
            i_2_8215 = i_2_8215 + 1;
        }
        i_3_8216 = 0;;
        'l3: while (i_3_8216 < 4) {
            code_3757.set(((code_3757.get() * 256.0) + { let t0 = B_3753.get({ let o_ = at_3758.get(); at_3758.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8216 = i_3_8216 + 1;
        }
        y_3752 = 0;;
        'l4: while (y_3752 < 40) {
            x_3751 = 0;;
            'l5: while (x_3751 < 148) {
                'c5: {
                    i_4_8217 = ((y_3752 * 148) + x_3751);;
                    l_3763 = (if (x_3751 != 0) { (i_4_8217 - 1) } else { (-1) });;
                    u_3764 = (if (y_3752 != 0) { (i_4_8217 - 148) } else { (-1) });;
                    a_3766 = { let t1 = i_4_8217; let t2 = self.f_sym_594((((((if (l_3763 < 0) { 0 } else { A_3760.geti(l_3763) }) * 16) + ((if (u_3764 < 0) { 0 } else { A_3760.geti(u_3764) }) * 4)) + (if ((u_3764 < 0) || (x_3751 == (148 - 1))) { 0 } else { A_3760.geti((u_3764 + 1)) })) * 4), 2, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); A_3760.seti(t1, t2); t2 };;
                    if !(a_3766 != 0) {
                        if (l_3763 >= 0) {
                            H_3761.seti(i_4_8217, H_3761.geti(l_3763));;
                            U_3762.seti(i_4_8217, U_3762.geti(l_3763));;
                        }
                        break 'c5;
                    }
                    p_3765 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { H_3761.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { H_3761.geti(l_3763) } else { (i32i(((H_3761.geti(l_3763) + H_3761.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    k_2_8212 = (if ((l_3763 < 0) || (u_3764 < 0)) { 0 } else { 3.min((H_3761.geti(l_3763) - H_3761.geti(u_3764)).abs()) });;
                    { let t3 = i_4_8217; let t4 = self.f_sym_594((1024 + (((p_3765 * 4) + k_2_8212) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); H_3761.seti(t3, t4); };
                    k_3_8213 = (H_3761.geti(i_4_8217) - p_3765);;
                    k_4_8214 = (if (k_3_8213 < (-1)) { 0 } else { (if (k_3_8213 < 0) { 1 } else { (if (k_3_8213 == 0) { 2 } else { (if (k_3_8213 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8222 = (if ((l_3763 < 0) || !(A_3760.geti(l_3763) != 0)) { (if (u_3764 < 0) { 0 } else { U_3762.geti(u_3764) }) } else { (if ((u_3764 < 0) || !(A_3760.geti(u_3764) != 0)) { U_3762.geti(l_3763) } else { (i32i(((U_3762.geti(l_3763) + U_3762.geti(u_3764)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8217; let t6 = self.f_sym_594((4096 + (((p_2_8222 * 5) + k_4_8214) * 16)), 4, &P_3759, &rng_3756, &code_3757, &B_3753, &at_3758); U_3762.seti(t5, t6); };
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
        let mut c_2_7066: Arr<f64> = <Arr<f64>>::u();
        c_2_7066 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7066.get(0));
        g_341 = self.f_lin_9(c_2_7066.get(1));
        b_342 = self.f_lin_9(c_2_7066.get(2));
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
        let mut l_2_7067: f64 = f64::NAN;
        let mut m_2_7068: f64 = f64::NAN;
        let mut s_2_7069: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7067 = ((l_347 * l_347) * l_347);;
        m_2_7068 = ((m_348 * m_348) * m_348);;
        s_2_7069 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7067) - (3.3077115913 * m_2_7068)) + (0.2309699292 * s_2_7069))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7067) + (2.6097574011 * m_2_7068)) - (0.3413193965 * s_2_7069))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7067) - (0.7034186147 * m_2_7068)) + (1.707614701 * s_2_7069))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S19>> = <Arr<R<S19>>>::u();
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
        let mut T_816: R<S17> = <R<S17>>::u();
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

    fn f_T_911(&self, x0_6435: f64, y0_6436: f64, w_6437: f64, h_6438: f64, c_6439: i64, m_6419: &R<S13>) {
        let mut a_6440: f64 = f64::NAN;
        let mut b_6441: f64 = f64::NAN;
        a_6440 = y0_6436;
        'l1: while (a_6440 < (y0_6436 + h_6438)) {
            b_6441 = x0_6435;
            'l2: while (b_6441 < (x0_6435 + w_6437)) {
                if ((((b_6441 >= 0.0) && (b_6441 < 128.0)) && (a_6440 >= 0.0)) && (a_6440 < 47.0)) {
                    m_6419.tw_.r().setif(((a_6440 * 128.0) + b_6441), c_6439);;
                }
                b_6441 = b_6441 + 1.0;
            }
            a_6440 = a_6440 + 1.0;
        }
    }

    fn f_hsh_901_0(&self, n_6367: f64) -> f64 {
        let mut s_6368: f64 = f64::NAN;
        s_6368 = (m::sin(((n_6367 * 127.1) + 3.7)) * 43758.5453);
        return (s_6368 - (i64f(m::floor(s_6368)) as f64));
    }

    fn f_hsh_901_1(&self, n_6367: i64) -> f64 {
        let mut s_6368: f64 = f64::NAN;
        s_6368 = (m::sin((((n_6367 as f64) * 127.1) + 3.7)) * 43758.5453);
        return (s_6368 - (i64f(m::floor(s_6368)) as f64));
    }

    fn f_lamp_912(&self, a_6442: f64, b_6443: f64, w_6444: f64, h_6445: f64, m_6419: &R<S13>) {
        let _ = m_6419.lw_.r().push(Arr::<f64>::of(vec![a_6442, b_6443, { let t0 = w_6444; if tr(t0) { t0 } else { 1.0 } }, { let t1 = h_6445; if tr(t1) { t1 } else { 1.0 } }]));
    }

    fn f_q_903(&self, i_6378: f64, j_6379: i64, p_6372: f64, s_6371: i64) -> f64 {
        let mut i_6378 = i_6378;
        if tr(p_6372) {
            i_6378 = (((i_6378 % p_6372) + p_6372) % p_6372);;
        }
        return self.f_hsh_901_0((((i_6378 * 3.17) + ((j_6379 as f64) * 57.3)) + ((s_6371 as f64) * 11.9)));
    }

    fn f_lerp_3(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_vn_902(&self, x_6369: f64, y_6370: f64, s_6371: i64, p_6372: f64) -> f64 {
        let mut a_6373: i64 = 0;
        let mut b_6374: i64 = 0;
        let mut u_6375: f64 = f64::NAN;
        let mut v_6376: f64 = f64::NAN;
        let mut u_2_9404: f64 = f64::NAN;
        let mut v_2_9405: f64 = f64::NAN;
        a_6373 = i64f(m::floor(x_6369));
        b_6374 = i64f(m::floor(y_6370));
        u_6375 = (x_6369 - (a_6373 as f64));
        v_6376 = (y_6370 - (b_6374 as f64));
        u_2_9404 = ((u_6375 * u_6375) * (3.0 - (2.0 * u_6375)));;
        v_2_9405 = ((v_6376 * v_6376) * (3.0 - (2.0 * v_6376)));;
        return self.f_lerp_3(self.f_lerp_3(self.f_q_903((a_6373 as f64), b_6374, p_6372, s_6371), self.f_q_903(((a_6373 + 1) as f64), b_6374, p_6372, s_6371), u_2_9404), self.f_lerp_3(self.f_q_903((a_6373 as f64), (b_6374 + 1), p_6372, s_6371), self.f_q_903(((a_6373 + 1) as f64), (b_6374 + 1), p_6372, s_6371), u_2_9404), v_2_9405);
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_mass_909(&self, w_6399: i64, h_6400: i64, sd_6401: i64, E_6402: &Arr<[f64; 4]>, base_6403: i64, rough_6404: f64) -> R<S21> {
        let mut D_6405: Ta<f32> = <Ta<f32>>::u();
        let mut A_6406: Ta<u8> = <Ta<u8>>::u();
        let mut K_6407: Ta<u8> = <Ta<u8>>::u();
        let mut x_6408: i64 = 0;
        let mut y_6409: i64 = 0;
        let mut i_6410: i64 = 0;
        let mut d_6411: f64 = f64::NAN;
        let mut e_6412: [f64; 4] = <[f64; 4]>::u();
        let mut u_6413: f64 = f64::NAN;
        let mut v_6414: f64 = f64::NAN;
        let mut q_6415: f64 = f64::NAN;
        let mut r_6416: i64 = 0;
        let mut B_6417: Ta<u8> = <Ta<u8>>::u();
        let mut N_6418: [f64; 5] = <[f64; 5]>::u();
        let mut y_2_9414: i64 = 0;
        let mut y_3_9415: i64 = 0;
        let mut y_4_9416: i64 = 0;
        let mut x_3_9418: i64 = 0;
        let mut x_4_9419: i64 = 0;
        let mut x_5_9420: i64 = 0;
        let mut d_3_9422: f64 = f64::NAN;
        let mut i_3_9424: i64 = 0;
        let mut i_4_9425: i64 = 0;
        let mut i_5_9426: i64 = 0;
        let mut u_3_9429: f64 = f64::NAN;
        let mut u_4_9430: i64 = 0;
        let mut u_5_9431: i64 = 0;
        let mut v_3_9433: f64 = f64::NAN;
        let mut v_4_9434: i64 = 0;
        let mut q_3_9436: i64 = 0;
        D_6405 = Ta::<f32>::new(((w_6399 * h_6400) as f64));
        A_6406 = Ta::<u8>::new(((w_6399 * h_6400) as f64));
        K_6407 = Ta::<u8>::new(((w_6399 * h_6400) as f64));
        y_6409 = 0;;
        'l1: while (y_6409 < h_6400) {
            x_6408 = 0;;
            'l2: while (x_6408 < w_6399) {
                d_6411 = -9.0;;
                i_6410 = 0;;
                'l3: while (i_6410 < E_6402.len()) {
                    e_6412 = E_6402.get(i_6410);;
                    u_6413 = (((x_6408 as f64) - e_6412[0]) / e_6412[2]);;
                    v_6414 = (((y_6409 as f64) - e_6412[1]) / e_6412[3]);;
                    d_6411 = m::max(d_6411, ((1.0 - (u_6413 * u_6413)) - (v_6414 * v_6414)));;
                    i_6410 = i_6410 + 1;
                }
                d_6411 = (d_6411 + ((((self.f_vn_902(((x_6408 as f64) / 6.5), ((y_6409 as f64) / 4.5), sd_6401, f64::NAN) - 0.5) * 1.1) * rough_6404) + (((self.f_vn_902(((x_6408 as f64) / 2.6), ((y_6409 as f64) / 2.1), (sd_6401 + 4), f64::NAN) - 0.5) * 0.55) * rough_6404)));;
                if (y_6409 > (base_6403 - 1)) {
                    d_6411 = (d_6411 - ((((y_6409 - base_6403) + 1) as f64) * 0.42));;
                }
                D_6405.set(((y_6409 * w_6399) + x_6408), d_6411);;
                x_6408 = x_6408 + 1;
            }
            y_6409 = y_6409 + 1;
        }
        y_2_9414 = 0;;
        'l4: while (y_2_9414 < h_6400) {
            x_3_9418 = 0;;
            'l5: while (x_3_9418 < w_6399) {
                'c5: {
                    i_3_9424 = ((y_2_9414 * w_6399) + x_3_9418);;
                    d_3_9422 = D_6405.get(i_3_9424);;
                    if (d_3_9422 <= 0.0) {
                        break 'c5;
                    }
                    u_3_9429 = D_6405.get(((0.max((y_2_9414 - 3)) * w_6399) + (w_6399 - 1).min((x_3_9418 + 2))));;
                    v_3_9433 = D_6405.get((((h_6400 - 1).min((y_2_9414 + 3)) * w_6399) + 0.max((x_3_9418 - 2))));;
                    q_6415 = ((((v_3_9433 - u_3_9429) * 0.7) + ((self.f_vn_902(((x_3_9418 as f64) / 5.0), ((y_2_9414 as f64) / 3.2), (sd_6401 + 8), f64::NAN) - 0.5) * 0.5)) + (((((base_6403 as f64) * 0.55) - (y_2_9414 as f64)) / (base_6403 as f64)) * 0.9));;
                    A_6406.seti(i_3_9424, (if (y_2_9414 >= (base_6403 - 1)) { 4 } else { (if (q_6415 > 0.2) { 1 } else { (if (q_6415 > (-0.24)) { 2 } else { 3 }) }) }));;
                    { let t0 = i_3_9424; let t1 = self.f_clamp_2_1(i64f(m::round((d_3_9422 * 170.0))), 1, 255); K_6407.seti(t0, t1); };
                }
                x_3_9418 = x_3_9418 + 1;
            }
            y_2_9414 = y_2_9414 + 1;
        }
        y_3_9415 = 1;;
        'l6: while (y_3_9415 < (h_6400 - 1)) {
            x_4_9419 = 1;;
            'l7: while (x_4_9419 < (w_6399 - 1)) {
                'c7: {
                    i_4_9425 = ((y_3_9415 * w_6399) + x_4_9419);;
                    if !(A_6406.geti(i_4_9425) != 0) {
                        break 'c7;
                    }
                    q_3_9436 = ((((if (A_6406.geti((i_4_9425 - 1)) != 0) { 1 } else { 0 }) + (if (A_6406.geti((i_4_9425 + 1)) != 0) { 1 } else { 0 })) + (if (A_6406.geti((i_4_9425 - w_6399)) != 0) { 1 } else { 0 })) + (if (A_6406.geti((i_4_9425 + w_6399)) != 0) { 1 } else { 0 }));;
                    if (q_3_9436 < 2) {
                        A_6406.seti(i_4_9425, 0);;
                    } else {
                        if (((A_6406.geti(i_4_9425) != A_6406.geti((i_4_9425 - 1))) && (A_6406.geti(i_4_9425) != A_6406.geti((i_4_9425 + 1)))) && (A_6406.geti((i_4_9425 - 1)) != 0)) {
                            A_6406.seti(i_4_9425, A_6406.geti((i_4_9425 - 1)));;
                        }
                    }
                }
                x_4_9419 = x_4_9419 + 1;
            }
            y_3_9415 = y_3_9415 + 1;
        }
        r_6416 = 0;
        'l8: while (r_6416 < 2) {
            B_6417 = A_6406.slice(f64::NAN, f64::NAN);
            y_4_9416 = 1;;
            'l9: while (y_4_9416 < (h_6400 - 1)) {
                x_5_9420 = 1;;
                'l10: while (x_5_9420 < (w_6399 - 1)) {
                    'c10: {
                        i_5_9426 = ((y_4_9416 * w_6399) + x_5_9420);;
                        if (!(B_6417.geti(i_5_9426) != 0) || (B_6417.geti(i_5_9426) == 4)) {
                            if ((((!(B_6417.geti(i_5_9426) != 0) && (B_6417.geti((i_5_9426 - 1)) != 0)) && (B_6417.geti((i_5_9426 + 1)) != 0)) && (B_6417.geti((i_5_9426 - w_6399)) != 0)) && (B_6417.geti((i_5_9426 + w_6399)) != 0)) {
                                A_6406.seti(i_5_9426, B_6417.geti((i_5_9426 - 1)));;
                                K_6407.seti(i_5_9426, K_6407.geti((i_5_9426 - 1)));;
                            }
                            break 'c10;
                        }
                        N_6418 = [0.0, 0.0, 0.0, 0.0, 0.0];;
                        u_4_9430 = (-1);;
                        'l11: while (u_4_9430 < 2) {
                            v_4_9434 = (-1);;
                            'l12: while (v_4_9434 < 2) {
                                { let t2 = B_6417.geti(((i_5_9426 + (u_4_9430 * w_6399)) + v_4_9434)); let t3 = vg(&N_6418, t2); let n_ = t3 + 1.0; N_6418[t2 as usize] = n_;  };
                                v_4_9434 = v_4_9434 + 1;
                            }
                            u_4_9430 = u_4_9430 + 1;
                        }
                        u_5_9431 = 1;;
                        'l13: while (u_5_9431 < 4) {
                            if (vg(&N_6418, u_5_9431) > 4.0) {
                                A_6406.seti(i_5_9426, u_5_9431);;
                            }
                            u_5_9431 = u_5_9431 + 1;
                        }
                    }
                    x_5_9420 = x_5_9420 + 1;
                }
                y_4_9416 = y_4_9416 + 1;
            }
            r_6416 = r_6416 + 1;
        }
        return R::new(S21 { w_: Cell::new((w_6399 as f64)), h_: Cell::new((h_6400 as f64)), a_: JC::new(A_6406.clone()), d_: JC::new(K_6407.clone()) });
    }

    fn f_maps_910(&self) -> R<S13> {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let l_g_SC_6282 = self.g_SC_6282.sl();
        let mut m_6419: R<S13> = <R<S13>>::u();
        let mut x_6420: i64 = 0;
        let mut y_6421: i64 = 0;
        let mut i_6422: i64 = 0;
        let mut j_6423: i64 = 0;
        let mut n_6424: i64 = 0;
        let mut L_6425: Arr<f64> = <Arr<f64>>::u();
        let mut U_6426: Arr<f64> = <Arr<f64>>::u();
        let mut V_6427: Arr<f64> = <Arr<f64>>::u();
        let mut P_6428: Arr<f64> = <Arr<f64>>::u();
        let mut a_6431: i64 = 0;
        let mut b_6432: i64 = 0;
        let mut e_6433: f64 = f64::NAN;
        let mut f_6434: f64 = f64::NAN;
        let mut x_2_9439: i64 = 0;
        let mut x_3_9440: i64 = 0;
        let mut x_4_9441: f64 = f64::NAN;
        let mut x_5_9442: i64 = 0;
        let mut y_3_9444: i64 = 0;
        let mut y_4_9445: i64 = 0;
        let mut y_5_9446: f64 = f64::NAN;
        let mut y_6_9447: i64 = 0;
        let mut y_7_9448: f64 = f64::NAN;
        let mut y_8_9449: i64 = 0;
        let mut i_2_9450: i64 = 0;
        let mut i_3_9451: i64 = 0;
        let mut i_4_9452: i64 = 0;
        let mut i_5_9453: i64 = 0;
        let mut i_6_9454: i64 = 0;
        let mut i_7_9455: f64 = f64::NAN;
        let mut i_8_9456: i64 = 0;
        let mut n_3_9458: f64 = f64::NAN;
        let mut n_4_9459: i64 = 0;
        let mut n_5_9460: i64 = 0;
        let mut n_6_9461: f64 = f64::NAN;
        let mut j_3_9463: i64 = 0;
        let mut j_4_9464: i64 = 0;
        let mut j_5_9465: i64 = 0;
        let mut j_6_9466: i64 = 0;
        let mut j_7_9467: f64 = f64::NAN;
        let mut j_8_9468: f64 = f64::NAN;
        let mut a_3_9470: f64 = f64::NAN;
        if self.g_MP_6284.get().some() {
            return self.g_MP_6284.get();
        }
        m_6419 = { let a_ = R::new(S13 { tw_: JC::new(Ta::<u8>::new(((128 * 47) as f64))), lw_: JC::new(Arr::<Arr<f64>>::of(vec![])), ip_: JC::new(<Ta<i32>>::u()), iu_: JC::new(<Ta<f32>>::u()), iv_: JC::new(<Ta<u8>>::u()), pn_: JC::new(<Ta<u8>>::u()), ch_: JC::new(<Arr<[f64; 2]>>::u()), nz_: JC::new(<Ta<f32>>::u()), fr_: JC::new(<Ta<f32>>::u()), co_: JC::new(<Ta<f32>>::u()), cl_: JC::new(<R<S20>>::u()), lid_: JC::new(<Ta<u8>>::u()) }); self.g_MP_6284.set(a_.clone()); a_ };
        L_6425 = Arr::<f64>::of(vec![]);
        U_6426 = Arr::<f64>::of(vec![]);
        V_6427 = Arr::<f64>::of(vec![]);
        P_6428 = Arr::<f64>::of(vec![]);
        x_6420 = 0;;
        'l1: while (x_6420 < 128) {
            y_6421 = i64f(m::round(((32.6 + (1.5 * m::sin((((x_6420 as f64) * 0.075) + 0.4)))) + m::sin((((x_6420 as f64) * 0.031) + 2.0)))));;
            self.f_T_911((x_6420 as f64), (y_6421 as f64), 1.0, ((47 - y_6421) as f64), 1, &m_6419);
            x_6420 = x_6420 + 1;
        }
        x_2_9439 = 14;; i_6422 = 0;;
        'l2: while (x_2_9439 < 114) {
            n_6424 = (4 + (i32f((self.f_hsh_901_0(((i_6422 as f64) * 3.1)) * 4.0)) | i32i(0)));;
            y_3_9444 = (35 + (i32f((self.f_hsh_901_0(((i_6422 as f64) * 5.3)) * 2.4)) | i32i(0)));;
            self.f_T_911((x_2_9439 as f64), ((y_3_9444 + 1) as f64), (n_6424 as f64), 12.0, 2, &m_6419);
            self.f_T_911(((x_2_9439 + 1) as f64), (y_3_9444 as f64), ((n_6424 - 2) as f64), 1.0, 3, &m_6419);
            self.f_T_911((x_2_9439 as f64), ((y_3_9444 + 1) as f64), (n_6424 as f64), 1.0, 3, &m_6419);
            if (self.f_hsh_901_1(i_6422) > 0.35) {
                self.f_lamp_912((((x_2_9439 + 1) + (i_6422 % 2)) as f64), ((y_3_9444 + 3) as f64), f64::NAN, f64::NAN, &m_6419);
            }
            x_2_9439 = (x_2_9439 + n_6424);;
            i_6422 = i_6422 + 1;
        }
        y_4_9445 = 38;;
        'l3: while (y_4_9445 < 43) {
            self.f_T_911(12.0, (y_4_9445 as f64), vg(&([27.0, 29.0, 32.0, 33.0, 31.0]), (y_4_9445 - 38)), 1.0, 4, &m_6419);
            y_4_9445 = y_4_9445 + 1;
        }
        self.f_T_911(28.0, 37.0, 17.0, 1.0, 5, &m_6419);
        self.f_T_911(28.0, 38.0, 17.0, 1.0, 5, &m_6419);
        i_2_9450 = 0;;
        'l4: while (i_2_9450 < 4) {
            self.f_T_911(((28 + (i_2_9450 * 4)) as f64), 39.0, 1.0, 2.0, 5, &m_6419);
            i_2_9450 = i_2_9450 + 1;
        }
        (Arr::<[f64; 4]>::of(vec![[42.0, 39.0, 8.0, 0.0], [50.0, 40.0, 9.0, 1.0], [58.0, 38.0, 7.0, 0.0], [76.0, 39.0, 9.0, 1.0], [84.0, 38.0, 8.0, 0.0], [91.0, 39.0, 10.0, 1.0], [100.0, 38.0, 9.0, 0.0], [108.0, 39.0, 8.0, 1.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut r_6446: [f64; 4] = b0_; let mut k_6447: i64 = b1_;         self.f_T_911(r_6446[0], (r_6446[1] + 2.0), r_6446[2], 8.0, (if ((k_6447 % 2) != 0) { 6 } else { 7 }), &m_6419);
        if tr(r_6446[3]) {
            self.f_T_911((r_6446[0] + 1.0), r_6446[1], (r_6446[2] - 2.0), 1.0, 14, &m_6419);
            self.f_T_911(r_6446[0], (r_6446[1] + 1.0), r_6446[2], 1.0, 13, &m_6419);
        } else {
            j_6423 = 0;;
            'l5: while (j_6423 < 3) {
                self.f_T_911(((r_6446[0] + 2.0) - (j_6423 as f64)), ((r_6446[1] - 1.0) + (j_6423 as f64)), ((r_6446[2] - 4.0) + ((j_6423 * 2) as f64)), 1.0, (if (j_6423 != 0) { 13 } else { 14 }), &m_6419);
                j_6423 = j_6423 + 1;
            }
        }
        j_3_9463 = 1;;
        'l6: while ((j_3_9463 as f64) < (r_6446[2] - 1.0)) {
            self.f_lamp_912((r_6446[0] + (j_3_9463 as f64)), (r_6446[1] + 3.0), 1.0, 1.0, &m_6419);
            j_3_9463 = (j_3_9463 + 3);;
        }
 });
        self.f_T_911(50.0, 22.0, 1.0, 3.0, 10, &m_6419);
        self.f_T_911(49.0, 25.0, 3.0, 2.0, 9, &m_6419);
        j_4_9464 = 0;;
        'l7: while (j_4_9464 < 7) {
            n_3_9458 = vg(&([2.0, 4.0, 5.0, 6.0, 7.0, 7.0, 7.0]), j_4_9464);;
            self.f_T_911((51.0 - n_3_9458), ((27 + j_4_9464) as f64), (n_3_9458 * 2.0), 1.0, 15, &m_6419);
            self.f_T_911((51.0 - n_3_9458), ((27 + j_4_9464) as f64), m::max(1.0, (n_3_9458 - 3.0)), 1.0, 16, &m_6419);
            self.f_T_911(((51 + (i32f(n_3_9458) >> (1 & 31))) as f64), ((27 + j_4_9464) as f64), (n_3_9458 - ((i32f(n_3_9458) >> (1 & 31)) as f64)), 1.0, 17, &m_6419);
            j_4_9464 = j_4_9464 + 1;
        }
        j_5_9465 = 1;;
        'l8: while (j_5_9465 < 6) {
            self.f_T_911(((50 - (if (j_5_9465 > 2) { 1 } else { 0 })) as f64), ((28 + j_5_9465) as f64), 1.0, 1.0, 17, &m_6419);
            j_5_9465 = j_5_9465 + 1;
        }
        self.f_T_911(43.0, 34.0, 16.0, 1.0, 10, &m_6419);
        self.f_T_911(44.0, 35.0, 14.0, 4.0, 9, &m_6419);
        i_3_9451 = 0;;
        'l9: while (i_3_9451 < 5) {
            self.f_T_911(((46 + (i_3_9451 * 3)) as f64), 35.0, 1.0, 3.0, 8, &m_6419);
            i_3_9451 = i_3_9451 + 1;
        }
        self.f_T_911(42.0, 38.0, 18.0, 1.0, 10, &m_6419);
        self.f_T_911(42.0, 39.0, 18.0, 5.0, 9, &m_6419);
        self.f_T_911(54.0, 39.0, 6.0, 5.0, 8, &m_6419);
        i_4_9452 = 0;;
        'l10: while (i_4_9452 < 5) {
            self.f_lamp_912(((44 + (i_4_9452 * 3)) as f64), 40.0, 1.0, 2.0, &m_6419);
            i_4_9452 = i_4_9452 + 1;
        }
        self.f_T_911(61.0, 35.0, 9.0, 1.0, 11, &m_6419);
        self.f_T_911(60.0, 36.0, 10.0, 2.0, 12, &m_6419);
        self.f_T_911(60.0, 38.0, 10.0, 7.0, 9, &m_6419);
        i_5_9453 = 0;;
        'l11: while (i_5_9453 < 3) {
            self.f_lamp_912(((61 + (i_5_9453 * 3)) as f64), 40.0, 1.0, 3.0, &m_6419);
            i_5_9453 = i_5_9453 + 1;
        }
        self.f_T_911(69.0, 27.0, 7.0, 18.0, 9, &m_6419);
        self.f_T_911(74.0, 27.0, 2.0, 18.0, 8, &m_6419);
        self.f_T_911(68.0, 26.0, 9.0, 1.0, 10, &m_6419);
        j_6_9466 = 0;;
        'l12: while (j_6_9466 < 14) {
            n_4_9459 = (1 + (i32f(((j_6_9466 as f64) * 0.43)) | i32i(0)));;
            self.f_T_911((((72 - (i32i(n_4_9459) >> (1 & 31))) - (if (n_4_9459 > 5) { 0 } else { 0 })) as f64), ((12 + j_6_9466) as f64), (n_4_9459 as f64), 1.0, 11, &m_6419);
            self.f_T_911(72.0, ((12 + j_6_9466) as f64), (i64f(m::ceil(((n_4_9459 as f64) / 2.0))) as f64), 1.0, 12, &m_6419);
            j_6_9466 = j_6_9466 + 1;
        }
        self.f_T_911(69.0, 24.0, 1.0, 2.0, 11, &m_6419);
        self.f_T_911(75.0, 24.0, 1.0, 2.0, 12, &m_6419);
        self.f_T_911(72.0, 11.0, 1.0, 1.0, 18, &m_6419);
        self.f_T_911(71.0, 29.0, 3.0, 3.0, 10, &m_6419);
        m_6419.tw_.r().seti(((30 * 128) + 72), 12);;
        self.f_lamp_912(71.0, 34.0, 1.0, 3.0, &m_6419);
        self.f_lamp_912(73.0, 34.0, 1.0, 3.0, &m_6419);
        (Arr::<[f64; 4]>::of(vec![[16.0, 44.0, 20.0, 0.0], [34.0, 43.0, 17.0, 1.0], [52.0, 44.0, 19.0, 0.0], [70.0, 43.0, 16.0, 1.0], [85.0, 43.0, 26.0, 0.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut r_6448: [f64; 4] = b0_; let mut k_6449: i64 = b1_;         y_5_9446 = r_6448[1];;
        'l13: while (y_5_9446 < 47.0) {
            j_7_9467 = (y_5_9446 - r_6448[1]);;
            self.f_T_911((r_6448[0] - j_7_9467), y_5_9446, (r_6448[2] + (j_7_9467 * 2.0)), 1.0, (if tr(r_6448[3]) { 20 } else { 19 }), &m_6419);
            y_5_9446 = y_5_9446 + 1.0;
        }
        self.f_T_911(r_6448[0], r_6448[1], r_6448[2], 1.0, 21, &m_6419);
 });
        (Arr::<[f64; 4]>::of(vec![[23.0, 40.0, 4.0, 5.0], [42.0, 39.0, 3.0, 5.0], [63.0, 41.0, 4.0, 4.0], [92.0, 39.0, 4.0, 5.0], [104.0, 41.0, 3.0, 4.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut r_6450: [f64; 4] = b0_;         self.f_T_911(r_6450[0], r_6450[1], r_6450[2], r_6450[3], 22, &m_6419);
        self.f_T_911((r_6450[0] - 1.0), r_6450[1], (r_6450[2] + 2.0), 1.0, 23, &m_6419);
        i_6_9454 = 0;;
        'l14: while ((i_6_9454 as f64) < r_6450[2]) {
            self.f_T_911((r_6450[0] + (i_6_9454 as f64)), (r_6450[1] - 1.0), 1.0, 1.0, 22, &m_6419);
            i_6_9454 = (i_6_9454 + 2);;
        }
 });
        m_6419.ch_.set(Arr::<[f64; 2]>::of(vec![[24.0, 38.0], [94.0, 37.0], [105.0, 39.0]]));;
        (Arr::<[f64; 2]>::of(vec![[33.0, 45.0], [56.0, 46.0], [80.0, 45.0], [98.0, 45.0]])).for_each(|b0_: [f64; 2], b1_: i64| { let mut r_6451: [f64; 2] = b0_;         self.f_lamp_912(r_6451[0], r_6451[1], 2.0, 1.0, &m_6419);
 });
        m_6419.lw_.get().for_each(|b0_: Arr<f64>, b1_: i64| { let mut z_6452: Arr<f64> = b0_; let mut k_6453: i64 = b1_;         let _ = { let t0 = z_6452.clone(); t0.push(self.f_hsh_901_0((((k_6453 as f64) * 7.3) + 1.0))); t0.push(self.f_hsh_901_0(((k_6453 as f64) * 2.9))); t0.len() };
 });
        {  let t1 = m_6419.lw_.get().filter(|b0_: Arr<f64>, b1_: i64| -> bool { let mut z_6454: Arr<f64> = b0_;         return (((z_6454.get(0) < 60.0) || (z_6454.get(0) > 68.0)) || (z_6454.get(1) < 44.0));
 }); m_6419.lw_.set(t1); };
        y_6_9447 = 0;;
        'l15: while (y_6_9447 < 47) {
            x_3_9440 = l_g_XA_6280.geti(y_6_9447);;
            'l16: while (x_3_9440 < l_g_XB_6281.geti(y_6_9447)) {
                'c16: {
                    if ((x_3_9440 < 0) || (x_3_9440 >= 128)) {
                        break 'c16;
                    }
                    let _ = L_6425.push((((y_6_9447 * 128) + x_3_9440) as f64));
                    i_7_9455 = (45.0 + ((((x_3_9440 as f64) + 0.5) - 64.0) / l_g_SC_6282.get(y_6_9447)));;
                    let _ = U_6426.push(i_7_9455);
                    let _ = V_6427.push((y_6_9447 as f64));
                    let _ = P_6428.push(((if (i_7_9455 < 22.0) { 0 } else { (if (i_7_9455 < 68.0) { 1 } else { 2 }) }) as f64));
                }
                x_3_9440 = x_3_9440 + 1;
            }
            y_6_9447 = y_6_9447 + 1;
        }
        m_6419.ip_.set(Ta::<i32>::from(&L_6425));;
        m_6419.iu_.set(Ta::<f32>::from(&U_6426));;
        m_6419.iv_.set(Ta::<u8>::from(&V_6427));;
        m_6419.pn_.set(Ta::<u8>::from(&P_6428));;
        n_5_9460 = L_6425.len();;
        m_6419.nz_.set(Ta::<f32>::new((n_5_9460 as f64)));;
        m_6419.fr_.set(Ta::<f32>::new((n_5_9460 as f64)));;
        m_6419.co_.set(Ta::<f32>::new((n_5_9460 as f64)));;
        i_8_9456 = 0;;
        'l17: while (i_8_9456 < n_5_9460) {
            x_4_9441 = U_6426.get(i_8_9456);;
            y_7_9448 = V_6427.get(i_8_9456);;
            { let t2 = m_6419.nz_.get(); let t3 = i_8_9456; let t4 = (((self.f_vn_902((x_4_9441 / 11.0), (y_7_9448 / 9.0), 5, f64::NAN) * 0.55) + (self.f_vn_902((x_4_9441 / 4.0), (y_7_9448 / 3.0), 6, f64::NAN) * 0.3)) + (self.f_vn_902((x_4_9441 / 1.7), (y_7_9448 / 1.7), 7, f64::NAN) * 0.15)); t2.set(t3, t4); };
            { let t5 = m_6419.co_.get(); let t6 = i_8_9456; let t7 = (((self.f_vn_902((x_4_9441 / 9.0), 0.5, 21, f64::NAN) * 5.0) + (self.f_vn_902((x_4_9441 / 3.0), 0.5, 22, f64::NAN) * 2.4)) + (if (self.f_hsh_901_0(((i64f(m::floor(x_4_9441)) as f64) * 3.3)) > 0.7) { 0.8 } else { 0.0 })); t5.set(t6, t7); };
            j_8_9468 = P_6428.get(i_8_9456);;
            a_6431 = (if (j_8_9468 == 0.0) { 0 } else { (if (j_8_9468 == 1.0) { 22 } else { 68 }) });
            b_6432 = (if (j_8_9468 == 0.0) { 22 } else { (if (j_8_9468 == 1.0) { 68 } else { 90 }) });
            e_6433 = m::min((x_4_9441 - (a_6431 as f64)), ((b_6432 as f64) - x_4_9441));
            f_6434 = (47.0 - y_7_9448);
            { let t8 = m_6419.fr_.get(); let t9 = i_8_9456; let t10 = ((1.02 - (m::min(m::min(e_6433, (f_6434 * 0.75)), ((e_6433 + f_6434) * 0.42)) / 9.0)) - (self.f_vn_902(((x_4_9441 / 2.2) + (y_7_9448 / 3.5)), ((y_7_9448 / 2.2) - (x_4_9441 / 5.0)), 31, f64::NAN) * 0.62)); t8.set(t9, t10); };
            i_8_9456 = i_8_9456 + 1;
        }
        {  let t11 = { let t12: R<S21> = self.f_mass_909(34, 12, 3, &Arr::<[f64; 4]>::of(vec![[17.0, 7.0, 13.0, 5.0], [23.0, 5.0, 8.0, 5.0]]), 9, 0.8); let t13: R<S21> = self.f_mass_909(25, 9, 14, &Arr::<[f64; 4]>::of(vec![[10.0, 5.0, 8.0, 4.0], [16.0, 5.0, 7.0, 3.0]]), 7, 0.8); let t14: R<S21> = self.f_mass_909(62, 32, 25, &Arr::<[f64; 4]>::of(vec![[35.0, 13.0, 15.0, 12.0], [23.0, 20.0, 17.0, 9.0], [46.0, 21.0, 13.0, 8.0], [40.0, 8.0, 9.0, 8.0]]), 27, 0.8); let t15: R<S21> = self.f_mass_909(56, 21, 38, &Arr::<[f64; 4]>::of(vec![[19.0, 11.0, 14.0, 8.0], [35.0, 13.0, 17.0, 6.0], [15.0, 8.0, 8.0, 7.0]]), 17, 0.85); let t16: R<S21> = self.f_mass_909(56, 9, 46, &Arr::<[f64; 4]>::of(vec![[20.0, 4.0, 17.0, 3.0], [38.0, 3.0, 16.0, 1.7]]), 12, 0.75); let t17: R<S21> = self.f_mass_909(40, 8, 57, &Arr::<[f64; 4]>::of(vec![[25.0, 4.0, 13.0, 3.0], [12.0, 5.0, 12.0, 1.5]]), 12, 0.75); let t18: R<S21> = self.f_mass_909(44, 15, 61, &Arr::<[f64; 4]>::of(vec![[14.0, 8.0, 11.0, 6.0], [29.0, 7.0, 12.0, 5.0]]), 12, 1.1); let t19: R<S21> = self.f_mass_909(48, 10, 77, &Arr::<[f64; 4]>::of(vec![[18.0, 5.0, 15.0, 3.4], [34.0, 6.0, 12.0, 2.0]]), 9, 0.8); R::new(S20 { d: [JC::new(t12), JC::new(t13), JC::new(t14), JC::new(t15), JC::new(t16), JC::new(t17), JC::new(t18), JC::new(t19)], x: Default::default() }) }; m_6419.cl_.set(t11); };
        m_6419.lid_.set(Ta::<u8>::new(((192 * 34) as f64)));;
        x_5_9442 = 0;;
        'l18: while (x_5_9442 < 192) {
            n_6_9461 = ((25.0 + (9.0 * (self.f_vn_902(((x_5_9442 as f64) / 16.0), 0.5, 14, 12.0) - 0.5))) + (3.4 * (self.f_vn_902(((x_5_9442 as f64) / 4.0), 2.5, 16, 48.0) - 0.5)));;
            y_8_9449 = 0;;
            'l19: while (y_8_9449 < 34) {
                a_3_9470 = ((self.f_vn_902((((x_5_9442 + (y_8_9449 * 3)) as f64) / 32.0), ((y_8_9449 as f64) / 6.5), 42, 6.0) * 0.8) + (self.f_vn_902((((x_5_9442 + (y_8_9449 * 3)) as f64) / 12.0), ((y_8_9449 as f64) / 3.0), 44, 16.0) * 0.2));;
                if ((y_8_9449 as f64) < n_6_9461) {
                    m_6419.lid_.r().seti(((y_8_9449 * 192) + x_5_9442), (if ((n_6_9461 - (y_8_9449 as f64)) < 2.4) { 1 } else { (if (a_3_9470 < 0.44) { 1 } else { (if (a_3_9470 < 0.6) { 2 } else { (if (a_3_9470 < 0.72) { 3 } else { 4 }) }) }) }));;
                }
                y_8_9449 = y_8_9449 + 1;
            }
            x_5_9442 = x_5_9442 + 1;
        }
        return m_6419.clone();
    }

    fn f_mod_904_0(&self, a_6380: i64, n_6381: i64) -> f64 {
        return ((((a_6380 as f64) % (n_6381 as f64)) + (n_6381 as f64)) % (n_6381 as f64));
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
        let mut x_2_8396: i64 = 0;
        let mut y_2_8397: i64 = 0;
        x_2_8396 = self.f_fl__615((x_4082 as f64));;
        y_2_8397 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8396 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8396 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8397 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8397 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8397 * 128) + x_2_8396) * 3);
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
        let mut x_2_8398: i64 = 0;
        let mut y_2_8399: i64 = 0;
        let mut w_2_8400: i64 = 0;
        let mut h_2_8401: i64 = 0;
        x_2_8398 = self.f_fl__615(x_4087);;
        y_2_8399 = self.f_fl__615(y_4088);;
        w_2_8400 = i64f(m::ceil(w_4089));;
        h_2_8401 = i64f(m::ceil(h_4090));;
        xa_4093 = (if ((x_2_8398 as f64) < self.g_clip_6.x0_.get()) { self.g_clip_6.x0_.get() } else { (x_2_8398 as f64) });
        xb_4094 = (if (((x_2_8398 + w_2_8400) as f64) > self.g_clip_6.x1_.get()) { self.g_clip_6.x1_.get() } else { ((x_2_8398 + w_2_8400) as f64) });
        ya_4095 = (if ((y_2_8399 as f64) < self.g_clip_6.y0_.get()) { self.g_clip_6.y0_.get() } else { (y_2_8399 as f64) });
        yb_4096 = (if (((y_2_8399 + h_2_8401) as f64) > self.g_clip_6.y1_.get()) { self.g_clip_6.y1_.get() } else { ((y_2_8399 + h_2_8401) as f64) });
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
        self.f_rect_617((x_4104 as f64), (y_4105 as f64), (w_4106 as f64), 1.0, &c_4107, a_4108);
    }

    fn f_xu_906_0(&self, u_6383: i64, y_6384: i64) -> f64 {
        let l_g_SC_6282 = self.g_SC_6282.sl();
        let mut y_2_9406: i64 = 0;
        y_2_9406 = (if (y_6384 < 0) { 0 } else { (if (y_6384 > (47 - 1)) { (47 - 1) } else { (i32i(y_6384) | i32i(0)) }) });;
        return (64.0 + (((u_6383 - 45) as f64) * l_g_SC_6282.get(y_2_9406)));
    }

    fn f_vl_619(&self, x_4109: i64, y_4110: i64, h_4111: i64, c_4112: &Arr<f64>, a_4113: f64) {
        self.f_rect_617((x_4109 as f64), (y_4110 as f64), 1.0, (h_4111 as f64), &c_4112, a_4113);
    }

    fn f_disc_620(&self, cx_4114: i64, cy_4115: i64, r_4116: i64, c_4117: &Arr<f64>, a_4118: f64) {
        let mut rr_4119: f64 = f64::NAN;
        let mut i_4120: i64 = 0;
        let mut j_4121: i64 = 0;
        let mut i_2_8404: i64 = 0;
        rr_4119 = (((r_4116 * r_4116) as f64) + ((r_4116 as f64) * 0.6));
        i_4120 = r_4116;
        j_4121 = (-r_4116);;
        'l1: while (j_4121 <= r_4116) {
            i_2_8404 = r_4116;;
            'l2: while ((i_2_8404 > 0) && ((((i_2_8404 * i_2_8404) + (j_4121 * j_4121)) as f64) > rr_4119)) {
                i_2_8404 = i_2_8404 - 1;
            }
            self.f_rect_617(((cx_4114 - i_2_8404) as f64), ((cy_4115 + j_4121) as f64), (((2 * i_2_8404) + 1) as f64), 1.0, &c_4117, a_4118);
            j_4121 = j_4121 + 1;
        }
    }

    fn f_hl_618_1(&self, x_4104: f64, y_4105: f64, w_4106: f64, c_4107: &Arr<f64>, a_4108: f64) {
        self.f_rect_617(x_4104, y_4105, w_4106, 1.0, &c_4107, a_4108);
    }

    fn f_tline_654_0(&self, x0_4468: i64, y0_4469: i64, x1_4470: i64, y1_4471: i64, th_4472: i64, col_4473: &Arr<f64>) {
        let mut n_4474: i64 = 0;
        let mut i_4475: i64 = 0;
        let mut h_4476: f64 = f64::NAN;
        n_4474 = (((x1_4470 - x0_4468).abs()).max((y1_4471 - y0_4469).abs()) * 2);
        h_4476 = ((th_4472 as f64) / 2.0);
        i_4475 = 0;;
        'l1: while (i_4475 <= n_4474) {
            self.f_rect_617((i64f(m::round(((self.f_lerp_3((x0_4468 as f64), (x1_4470 as f64), ((i_4475 as f64) / (n_4474 as f64))) - h_4476) + 0.01))) as f64), (i64f(m::round(((self.f_lerp_3((y0_4469 as f64), (y1_4471 as f64), ((i_4475 as f64) / (n_4474 as f64))) - h_4476) + 0.01))) as f64), (th_4472 as f64), (th_4472 as f64), &col_4473, f64::NAN);
            i_4475 = i_4475 + 1;
        }
    }

    fn f_tline_654_1(&self, x0_4468: f64, y0_4469: f64, x1_4470: f64, y1_4471: f64, th_4472: i64, col_4473: &Arr<f64>) {
        let mut n_4474: i64 = 0;
        let mut i_4475: i64 = 0;
        let mut h_4476: f64 = f64::NAN;
        n_4474 = (i64f(m::ceil(m::max(m::abs((x1_4470 - x0_4468)), m::abs((y1_4471 - y0_4469))))) * 2);
        h_4476 = ((th_4472 as f64) / 2.0);
        i_4475 = 0;;
        'l1: while (i_4475 <= n_4474) {
            self.f_rect_617((i64f(m::round(((self.f_lerp_3(x0_4468, x1_4470, ((i_4475 as f64) / (n_4474 as f64))) - h_4476) + 0.01))) as f64), (i64f(m::round(((self.f_lerp_3(y0_4469, y1_4471, ((i_4475 as f64) / (n_4474 as f64))) - h_4476) + 0.01))) as f64), (th_4472 as f64), (th_4472 as f64), &col_4473, f64::NAN);
            i_4475 = i_4475 + 1;
        }
    }

    fn f_tline_654_2(&self, x0_4468: f64, y0_4469: f64, x1_4470: f64, y1_4471: f64, th_4472: f64, col_4473: &Arr<f64>) {
        let mut n_4474: i64 = 0;
        let mut i_4475: i64 = 0;
        let mut h_4476: f64 = f64::NAN;
        n_4474 = (i64f(m::ceil(m::max(m::abs((x1_4470 - x0_4468)), m::abs((y1_4471 - y0_4469))))) * 2);
        h_4476 = (th_4472 / 2.0);
        i_4475 = 0;;
        'l1: while (i_4475 <= n_4474) {
            self.f_rect_617((i64f(m::round(((self.f_lerp_3(x0_4468, x1_4470, ((i_4475 as f64) / (n_4474 as f64))) - h_4476) + 0.01))) as f64), (i64f(m::round(((self.f_lerp_3(y0_4469, y1_4471, ((i_4475 as f64) / (n_4474 as f64))) - h_4476) + 0.01))) as f64), th_4472, th_4472, &col_4473, f64::NAN);
            i_4475 = i_4475 + 1;
        }
    }

    fn f_scopeArt_922(&self) {
        let mut X_6470: i64 = 0;
        let mut Y_6471: i64 = 0;
        let mut ux_6472: f64 = f64::NAN;
        let mut uy_6473: f64 = f64::NAN;
        let mut i_6474: i64 = 0;
        let mut i_2_9501: i64 = 0;
        X_6470 = 85;
        Y_6471 = 37;
        ux_6472 = 0.8;
        uy_6473 = (-0.6);
        self.f_tline_654_0(X_6470, (Y_6471 + 2), 77, 60, 2, &Arr::of(vec![168.0, 100.0, 124.0]));
        self.f_tline_654_0(X_6470, (Y_6471 + 2), 95, 60, 2, &Arr::of(vec![168.0, 100.0, 124.0]));
        self.f_tline_654_0((X_6470 + 1), (Y_6471 + 2), 87, 57, 1, &Arr::of(vec![200.0, 140.0, 148.0]));
        self.f_hl_618_0(81, 50, 9, &Arr::of(vec![200.0, 140.0, 148.0]), f64::NAN);
        self.f_tline_654_1(((X_6470 as f64) - (ux_6472 * 13.0)), ((Y_6471 as f64) - (uy_6473 * 13.0)), ((X_6470 as f64) - (ux_6472 * 9.0)), ((Y_6471 as f64) - (uy_6473 * 9.0)), 3, &Arr::of(vec![180.0, 92.0, 96.0]));
        self.f_tline_654_1(((X_6470 as f64) - (ux_6472 * 9.0)), ((Y_6471 as f64) - (uy_6473 * 9.0)), ((X_6470 as f64) + (ux_6472 * 5.0)), ((Y_6471 as f64) + (uy_6473 * 5.0)), 5, &Arr::of(vec![224.0, 160.0, 64.0]));
        self.f_tline_654_1(((X_6470 as f64) + (ux_6472 * 4.0)), ((Y_6471 as f64) + (uy_6473 * 4.0)), ((X_6470 as f64) + (ux_6472 * 14.6)), ((Y_6471 as f64) + (uy_6473 * 14.6)), 7, &Arr::of(vec![240.0, 188.0, 88.0]));
        self.f_tline_654_2((((X_6470 as f64) - (ux_6472 * 9.0)) - 1.0), (((Y_6471 as f64) - (uy_6473 * 9.0)) - 1.4), (((X_6470 as f64) + (ux_6472 * 5.0)) - 1.0), (((Y_6471 as f64) + (uy_6473 * 5.0)) - 1.4), 1.4, &Arr::of(vec![255.0, 232.0, 168.0]));
        self.f_tline_654_1((((X_6470 as f64) + (ux_6472 * 5.0)) - 1.6), (((Y_6471 as f64) + (uy_6473 * 5.0)) - 2.0), (((X_6470 as f64) + (ux_6472 * 14.6)) - 1.6), (((Y_6471 as f64) + (uy_6473 * 14.6)) - 2.0), 2, &Arr::of(vec![255.0, 236.0, 180.0]));
        self.f_tline_654_2((((X_6470 as f64) + (ux_6472 * 5.0)) + 2.0), (((Y_6471 as f64) + (uy_6473 * 5.0)) + 2.4), (((X_6470 as f64) + (ux_6472 * 14.6)) + 2.0), (((Y_6471 as f64) + (uy_6473 * 14.6)) + 2.4), 1.4, &Arr::of(vec![200.0, 132.0, 64.0]));
        i_6474 = (-5);
        'l1: while (i_6474 <= 5) {
            self.f_rect_617((i64f(m::round(((((X_6470 as f64) + (ux_6472 * 17.4)) + ((i_6474 as f64) * 0.6)) - 1.0))) as f64), (i64f(m::round((((Y_6471 as f64) + (uy_6473 * 17.4)) + ((i_6474 as f64) * 0.8)))) as f64), 2.0, 2.0, &Arr::of(vec![200.0, 100.0, 84.0]), f64::NAN);
            self.f_rect_617((i64f(m::round(((((X_6470 as f64) + (ux_6472 * 19.0)) + ((i_6474 as f64) * 0.6)) - 1.0))) as f64), (i64f(m::round((((Y_6471 as f64) + (uy_6473 * 19.0)) + ((i_6474 as f64) * 0.8)))) as f64), 1.0, 1.0, &Arr::of(vec![164.0, 220.0, 240.0]), f64::NAN);
            i_6474 = i_6474 + 1;
        }
        i_2_9501 = (-3);;
        'l2: while (i_2_9501 <= 3) {
            self.f_rect_617((i64f(m::round(((((X_6470 as f64) + (ux_6472 * 4.0)) + ((i_2_9501 as f64) * 0.6)) - 1.0))) as f64), (i64f(m::round((((Y_6471 as f64) + (uy_6473 * 4.0)) + ((i_2_9501 as f64) * 0.8)))) as f64), 2.0, 1.0, &Arr::of(vec![200.0, 100.0, 84.0]), f64::NAN);
            i_2_9501 = i_2_9501 + 1;
        }
        self.f_rect_617(((X_6470 - 2) as f64), ((Y_6471 + 1) as f64), 5.0, 4.0, &Arr::of(vec![180.0, 92.0, 96.0]), f64::NAN);
        self.f_rect_617(((X_6470 - 1) as f64), ((Y_6471 + 1) as f64), 2.0, 2.0, &Arr::of(vec![232.0, 140.0, 120.0]), f64::NAN);
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_room_919(&self) -> R<S14> {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut sv_6455: Ta<u8> = <Ta<u8>>::u();
        let mut x_6456: i64 = 0;
        let mut y_6457: i64 = 0;
        let mut i_6458: f64 = f64::NAN;
        let mut j_6459: f64 = f64::NAN;
        let mut n_6460: f64 = f64::NAN;
        let mut a_6461: i64 = 0;
        let mut b_6462: f64 = f64::NAN;
        let mut s_6463: i64 = 0;
        let mut R_6464: R<S14> = <R<S14>>::u();
        let mut cs_6465: [f64; 4] = <[f64; 4]>::u();
        let mut z_6466: f64 = f64::NAN;
        let mut SH_6467: Ta<u8> = <Ta<u8>>::u();
        let mut y_2_9475: i64 = 0;
        let mut y_3_9476: i64 = 0;
        let mut y_4_9477: i64 = 0;
        let mut y_5_9478: i64 = 0;
        let mut y_6_9479: i64 = 0;
        let mut y_7_9480: i64 = 0;
        let mut x_3_9482: i64 = 0;
        let mut x_4_9483: i64 = 0;
        let mut x_5_9484: f64 = f64::NAN;
        let mut i_3_9487: f64 = f64::NAN;
        let mut i_4_9488: i64 = 0;
        let mut i_5_9489: i64 = 0;
        let mut i_6_9490: i64 = 0;
        let mut a_2_9491: i64 = 0;
        let mut a_4_9493: f64 = f64::NAN;
        let mut j_3_9495: i64 = 0;
        let mut j_4_9496: i64 = 0;
        let mut s_2_9498: f64 = f64::NAN;
        if self.g_RM_6294.get().some() {
            return self.g_RM_6294.get();
        }
        sv_6455 = self.g_fb_5.slice(f64::NAN, f64::NAN);
        R_6464 = { let a_ = R::new(S14 { p_: JC::new(Arr::<f64>::of(vec![])), c_: JC::new(Arr::<f64>::of(vec![])), lv_: JC::new(Arr::<f64>::of(vec![])), du_: JC::new(Arr::<f64>::of(vec![])), fl_: JC::new(Arr::<f64>::of(vec![])), sh_: JC::new(Arr::<f64>::of(vec![])) }); self.g_RM_6294.set(a_.clone()); a_ };
        cs_6465 = [self.g_clip_6.x0_.get(), self.g_clip_6.y0_.get(), self.g_clip_6.x1_.get(), self.g_clip_6.y1_.get()];
        SH_6467 = Ta::<u8>::new(((128 * 64) as f64));
        self.f_noClip_19();
        y_6457 = 0;;
        'l1: while (y_6457 < (47 + 1)) {
            x_6456 = 0;;
            'l2: while (x_6456 < 128) {
                z_6466 = (1.0 + ((((47 - 1) - y_6457) as f64) * 0.0082));;
                i_6458 = self.f_mod_904_0(i64f(m::floor(((((x_6456 - 64) as f64) / z_6466) + 200.0))), 8);;
                self.f_px_616_0(x_6456, y_6457, (if (i_6458 == 0.0) { [168.0, 134.0, 184.0] } else { (if (i_6458 == 1.0) { [204.0, 168.0, 208.0] } else { [190.0, 156.0, 198.0] }) }), f64::NAN);
                x_6456 = x_6456 + 1;
            }
            y_6457 = y_6457 + 1;
        }
        y_2_9475 = 0;;
        'l3: while (y_2_9475 < 47) {
            self.f_hl_618_0((l_g_XA_6280.geti(y_2_9475) - 3), y_2_9475, 3, &Arr::of(vec![251.0, 239.0, 220.0]), f64::NAN);
            self.f_hl_618_0((l_g_XA_6280.geti(y_2_9475) - 4), y_2_9475, 1, &Arr::of(vec![216.0, 188.0, 204.0]), f64::NAN);
            self.f_hl_618_0(l_g_XB_6281.geti(y_2_9475), y_2_9475, 3, &Arr::of(vec![240.0, 220.0, 208.0]), f64::NAN);
            self.f_hl_618_0((l_g_XB_6281.geti(y_2_9475) + 3), y_2_9475, 2, &Arr::of(vec![140.0, 108.0, 164.0]), f64::NAN);
            self.f_hl_618_0(l_g_XA_6280.geti(y_2_9475), y_2_9475, (l_g_XB_6281.geti(y_2_9475) - l_g_XA_6280.geti(y_2_9475)), &Arr::of(vec![1.0, 2.0, 3.0]), f64::NAN);
            y_2_9475 = y_2_9475 + 1;
        }
        y_3_9476 = 0;;
        'l4: while (y_3_9476 < 47) {
            a_6461 = i64f(m::round(self.f_xu_906_0(22, y_3_9476)));;
            self.f_hl_618_0((a_6461 - 1), y_3_9476, 2, &Arr::of(vec![251.0, 239.0, 220.0]), f64::NAN);
            self.f_hl_618_0((a_6461 + 1), y_3_9476, 1, &Arr::of(vec![200.0, 168.0, 188.0]), f64::NAN);
            a_2_9491 = i64f(m::round(self.f_xu_906_0(68, y_3_9476)));;
            self.f_hl_618_0((a_2_9491 - 1), y_3_9476, 2, &Arr::of(vec![251.0, 239.0, 220.0]), f64::NAN);
            self.f_hl_618_0((a_2_9491 + 1), y_3_9476, 1, &Arr::of(vec![200.0, 168.0, 188.0]), f64::NAN);
            y_3_9476 = y_3_9476 + 1;
        }
        self.f_hl_618_0(0, 47, 128, &Arr::of(vec![255.0, 244.0, 228.0]), f64::NAN);
        self.f_hl_618_0(0, (47 + 1), 128, &Arr::of(vec![240.0, 204.0, 180.0]), f64::NAN);
        self.f_hl_618_0(0, (47 + 2), 128, &Arr::of(vec![196.0, 148.0, 164.0]), f64::NAN);
        self.f_rect_617(0.0, ((47 + 3) as f64), 128.0, 3.0, &Arr::of(vec![176.0, 136.0, 180.0]), f64::NAN);
        self.f_hl_618_0(0, (47 + 5), 128, &Arr::of(vec![148.0, 116.0, 164.0]), f64::NAN);
        y_4_9477 = 53;;
        'l5: while (y_4_9477 < 64) {
            x_3_9482 = 0;;
            'l6: while (x_3_9482 < 128) {
                i_3_9487 = self.f_mod_904_0(i64f(m::floor(((((x_3_9482 - 64) as f64) / (1.0 + (((y_4_9477 - 53) as f64) * 0.05))) + 300.0))), 11);;
                self.f_px_616_0(x_3_9482, y_4_9477, (if (i_3_9487 == 0.0) { [192.0, 124.0, 136.0] } else { [220.0, 156.0, 156.0] }), f64::NAN);
                x_3_9482 = x_3_9482 + 1;
            }
            y_4_9477 = y_4_9477 + 1;
        }
        y_5_9478 = 55;;
        'l7: while (y_5_9478 < 64) {
            j_6459 = m::sqrt((1.0 - m::sq((((y_5_9478 as f64) - 59.5) / 5.0))));;
            self.f_hl_618_0(i64f(m::round((50.0 - (j_6459 * 25.0)))), y_5_9478, i64f(m::round((j_6459 * 50.0))), &Arr::of(vec![108.0, 176.0, 180.0]), f64::NAN);
            if (j_6459 > 0.45) {
                self.f_hl_618_0((i64f(m::round((50.0 - (j_6459 * 25.0)))) + 3), y_5_9478, (i64f(m::round((j_6459 * 50.0))) - 6), &Arr::of(vec![168.0, 212.0, 200.0]), f64::NAN);
            }
            if ((y_5_9478 > 56) && (y_5_9478 < 62)) {
                self.f_hl_618_0((i64f(m::round((50.0 - (j_6459 * 25.0)))) + 6), y_5_9478, (i64f(m::round((j_6459 * 50.0))) - 12), &Arr::of(vec![140.0, 196.0, 192.0]), f64::NAN);
            }
            y_5_9478 = y_5_9478 + 1;
        }
        self.f_rect_617(0.0, 55.0, 27.0, 9.0, &Arr::of(vec![88.0, 160.0, 176.0]), f64::NAN);
        self.f_rect_617(0.0, 55.0, 27.0, 2.0, &Arr::of(vec![140.0, 204.0, 208.0]), f64::NAN);
        self.f_hl_618_0(0, 59, 27, &Arr::of(vec![64.0, 128.0, 156.0]), f64::NAN);
        self.f_vl_619(26, 55, 9, &Arr::of(vec![64.0, 128.0, 156.0]), f64::NAN);
        self.f_rect_617(5.0, 57.0, 2.0, 6.0, &Arr::of(vec![240.0, 192.0, 112.0]), f64::NAN);
        self.f_rect_617(19.0, 57.0, 2.0, 6.0, &Arr::of(vec![240.0, 192.0, 112.0]), f64::NAN);
        self.f_rect_617(12.0, 58.0, 3.0, 3.0, &Arr::of(vec![248.0, 216.0, 128.0]), f64::NAN);
        self.f_rect_617(2.0, 47.0, 21.0, 8.0, &Arr::of(vec![232.0, 128.0, 108.0]), f64::NAN);
        self.f_rect_617(2.0, 47.0, 21.0, 2.0, &Arr::of(vec![255.0, 180.0, 148.0]), f64::NAN);
        self.f_hl_618_0(2, 51, 21, &Arr::of(vec![192.0, 92.0, 96.0]), f64::NAN);
        self.f_vl_619(22, 47, 8, &Arr::of(vec![192.0, 92.0, 96.0]), f64::NAN);
        self.f_vl_619(2, 49, 6, &Arr::of(vec![192.0, 92.0, 96.0]), f64::NAN);
        self.f_rect_617(11.0, 50.0, 3.0, 2.0, &Arr::of(vec![248.0, 216.0, 128.0]), f64::NAN);
        self.f_rect_617(8.0, 45.0, 8.0, 2.0, &Arr::of(vec![232.0, 180.0, 80.0]), f64::NAN);
        self.f_rect_617(11.0, 43.0, 2.0, 2.0, &Arr::of(vec![232.0, 180.0, 80.0]), f64::NAN);
        self.f_disc_620(12, 38, 5, &Arr::of(vec![88.0, 176.0, 220.0]), f64::NAN);
        (Arr::<[f64; 3]>::of(vec![[9.0, 34.0, 4.0], [8.0, 35.0, 5.0], [7.0, 36.0, 5.0], [8.0, 37.0, 3.0], [14.0, 36.0, 2.0], [13.0, 37.0, 4.0], [14.0, 38.0, 3.0], [15.0, 39.0, 2.0], [9.0, 40.0, 4.0], [9.0, 41.0, 4.0], [10.0, 42.0, 2.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut r_6468: [f64; 3] = b0_;         self.f_hl_618_1(r_6468[0], r_6468[1], r_6468[2], &Arr::of(vec![140.0, 212.0, 140.0]), f64::NAN);
 });
        self.f_hl_618_0(9, 34, 3, &Arr::of(vec![196.0, 236.0, 192.0]), f64::NAN);
        self.f_vl_619(18, 36, 5, &Arr::of(vec![232.0, 180.0, 80.0]), f64::NAN);
        self.f_px_616_0(17, 34, [232.0, 180.0, 80.0], f64::NAN);
        self.f_px_616_0(17, 35, [232.0, 180.0, 80.0], f64::NAN);
        self.f_px_616_0(17, 41, [232.0, 180.0, 80.0], f64::NAN);
        self.f_px_616_0(16, 42, [232.0, 180.0, 80.0], f64::NAN);
        self.f_hl_618_0(12, 44, 4, &Arr::of(vec![232.0, 180.0, 80.0]), f64::NAN);
        self.f_rect_617(63.0, 54.0, 9.0, 5.0, &Arr::of(vec![108.0, 156.0, 216.0]), f64::NAN);
        self.f_hl_618_0(62, 53, 11, &Arr::of(vec![244.0, 248.0, 255.0]), f64::NAN);
        self.f_hl_618_0(64, 59, 7, &Arr::of(vec![76.0, 116.0, 176.0]), f64::NAN);
        self.f_vl_619(64, 55, 3, &Arr::of(vec![168.0, 204.0, 244.0]), f64::NAN);
        self.f_rect_617(28.0, 43.0, 6.0, 4.0, &Arr::of(vec![240.0, 140.0, 120.0]), f64::NAN);
        self.f_hl_618_0(27, 42, 8, &Arr::of(vec![255.0, 180.0, 156.0]), f64::NAN);
        self.f_vl_619(33, 43, 4, &Arr::of(vec![200.0, 100.0, 108.0]), f64::NAN);
        (Arr::<[f64; 4]>::of(vec![[29.0, 40.0, 4.0, 0.0], [27.0, 39.0, 3.0, 1.0], [31.0, 38.0, 3.0, 1.0], [33.0, 40.0, 3.0, 0.0], [28.0, 37.0, 2.0, 0.0], [30.0, 36.0, 2.0, 1.0], [34.0, 38.0, 2.0, 1.0], [26.0, 41.0, 2.0, 0.0], [25.0, 42.0, 2.0, 1.0], [25.0, 43.0, 1.0, 0.0], [35.0, 41.0, 2.0, 0.0], [36.0, 42.0, 1.0, 1.0], [25.0, 45.0, 2.0, 1.0], [29.0, 41.0, 5.0, 0.0], [36.0, 44.0, 2.0, 0.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut r_6469: [f64; 4] = b0_;         self.f_hl_618_1(r_6469[0], r_6469[1], r_6469[2], &(if tr(r_6469[3]) { Arr::of(vec![152.0, 220.0, 140.0]) } else { Arr::of(vec![76.0, 172.0, 124.0]) }), f64::NAN);
 });
        self.f_rect_617(103.0, 53.0, 25.0, 11.0, &Arr::of(vec![244.0, 228.0, 216.0]), f64::NAN);
        y_6_9479 = 52;;
        'l8: while (y_6_9479 < 62) {
            x_4_9483 = (103 - (i32i((y_6_9479 - 52)) >> (2 & 31)));;
            'l9: while (x_4_9483 < 128) {
                i_4_9488 = (i32f(((((x_4_9483 - 100) + (i32i((y_6_9479 - 52)) >> (1 & 31))) as f64) / 5.0)) | i32i(0));;
                j_3_9495 = (i32f((((y_6_9479 - 52) as f64) / 3.0)) | i32i(0));;
                self.f_px_616_0(x_4_9483, y_6_9479, self.g_QC_6295.get(((((i_4_9488 * 2) + (j_3_9495 * 3)) + ((i_4_9488 * j_3_9495) % 3)) % 6)), f64::NAN);
                if (self.f_mod_904_0(((x_4_9483 - 100) + (i32i((y_6_9479 - 52)) >> (1 & 31))), 5) == 0.0) {
                    self.f_px_616_0(x_4_9483, y_6_9479, [255.0, 244.0, 228.0], f64::NAN);
                }
                x_4_9483 = x_4_9483 + 1;
            }
            y_6_9479 = y_6_9479 + 1;
        }
        self.f_hl_618_0(103, 51, 25, &Arr::of(vec![255.0, 244.0, 228.0]), f64::NAN);
        self.f_hl_618_0(101, 62, 27, &Arr::of(vec![200.0, 148.0, 164.0]), f64::NAN);
        self.f_hl_618_0(101, 63, 27, &Arr::of(vec![168.0, 112.0, 144.0]), f64::NAN);
        self.f_rect_617(115.0, 49.0, 12.0, 4.0, &Arr::of(vec![255.0, 250.0, 244.0]), f64::NAN);
        self.f_hl_618_0(116, 48, 10, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
        self.f_hl_618_0(115, 52, 12, &Arr::of(vec![220.0, 200.0, 220.0]), f64::NAN);
        self.f_rect_617(101.0, 49.0, 2.0, 15.0, &Arr::of(vec![208.0, 140.0, 132.0]), f64::NAN);
        self.f_rect_617(101.0, 48.0, 2.0, 1.0, &Arr::of(vec![240.0, 184.0, 160.0]), f64::NAN);
        self.f_hl_618_0(111, 46, 5, &Arr::of(vec![232.0, 180.0, 80.0]), f64::NAN);
        self.f_rect_617(113.0, 42.0, 1.0, 4.0, &Arr::of(vec![232.0, 180.0, 80.0]), f64::NAN);
        i_5_9489 = 0;;
        'l10: while (i_5_9489 < 6) {
            self.f_hl_618_0((111 - (i32i(i_5_9489) >> (1 & 31))), (36 + i_5_9489), (5 + ((i32i(i_5_9489) >> (1 & 31)) * 2)), &(if (i_5_9489 != 0) { Arr::of(vec![255.0, 232.0, 196.0]) } else { Arr::of(vec![248.0, 208.0, 164.0]) }), f64::NAN);
            i_5_9489 = i_5_9489 + 1;
        }
        self.f_scopeArt_922();
        i_6_9490 = 0;;
        'l11: while (i_6_9490 < (128 * 64)) {
            'c11: {
                j_4_9496 = (i_6_9490 * 3);;
                if (((l_g_fb_5.geti(j_4_9496) == 1) && (l_g_fb_5.geti((j_4_9496 + 1)) == 2)) && (l_g_fb_5.geti((j_4_9496 + 2)) == 3)) {
                    break 'c11;
                }
                x_5_9484 = ((i_6_9490 % 128) as f64);;
                y_7_9480 = (i32f(((i_6_9490 as f64) / 128.0)) | i32i(0));;
                let _ = R_6464.p_.r().push((j_4_9496 as f64));
                let _ = { let t0 = R_6464.c_.get(); t0.push((l_g_fb_5.geti(j_4_9496) as f64)); t0.push((l_g_fb_5.geti((j_4_9496 + 1)) as f64)); t0.push((l_g_fb_5.geti((j_4_9496 + 2)) as f64)); t0.len() };
                a_4_9493 = (1.1 - (m::sqrt((m::sq((x_5_9484 - 113.0)) + m::sq((((y_7_9480 - 42) as f64) * 1.15)))) / 58.0));;
                b_6462 = (0.9 - (m::sqrt((m::sq((x_5_9484 - 12.0)) + m::sq((((y_7_9480 - 38) as f64) * 1.1)))) / 46.0));;
                let _ = R_6464.lv_.get().push(self.f_clamp_2_2((m::max(a_4_9493, 0.0) + m::max(b_6462, 0.0)), 0, 1.1));
                s_6463 = 0;;
                n_6460 = (x_5_9484 - (((y_7_9480 - 46) as f64) * 1.2));;
                if (y_7_9480 > 49) {
                    s_2_9498 = (if ((((n_6460 > 58.0) && (n_6460 < 122.0)) && !((n_6460 > 72.0) && (n_6460 < 75.0))) && !((n_6460 > 98.0) && (n_6460 < 100.0))) { 0.7 } else { 0.02 });;
                } else {
                    if (y_7_9480 >= 47) {
                        s_2_9498 = (if (x_5_9484 > 60.0) { 0.6 } else { 0.2 });;
                    } else {
                        s_2_9498 = (if (x_5_9484 > ((l_g_XB_6281.geti(y_7_9480) - 1) as f64)) { 0.62 } else { (if (x_5_9484 < 30.0) { 0.04 } else { (if (x_5_9484 > 74.0) { 0.42 } else { 0.15 }) }) });;
                    }
                }
                let _ = R_6464.du_.r().push(s_2_9498);
                let _ = R_6464.fl_.r().push(((if (y_7_9480 > 49) { 1 } else { (if (y_7_9480 > 42) { 2 } else { 0 }) }) as f64));
            }
            i_6_9490 = i_6_9490 + 1;
        }
        self.g_fb_5.put(&sv_6455, f64::NAN);
        self.g_clip_6.x0_.set(cs_6465[0]);;
        self.g_clip_6.y0_.set(cs_6465[1]);;
        self.g_clip_6.x1_.set(cs_6465[2]);;
        self.g_clip_6.y1_.set(cs_6465[3]);;
        R_6464.p_.set(R_6464.p_.r().conv::<i32>());;
        R_6464.c_.set(R_6464.c_.r().conv::<f32>());;
        R_6464.lv_.set(R_6464.lv_.r().conv::<f32>());;
        R_6464.du_.set(R_6464.du_.r().conv::<f32>());;
        R_6464.fl_.set(R_6464.fl_.r().conv::<u8>());;
        return R_6464.clone();
    }

    fn f_es_940_0(&self, id_6657: Sym, v_6658: f64, r_6659: f64) -> f64 {
        let mut z_6660: Arr<f64> = <Arr<f64>>::u();
        let mut f_6661: f64 = f64::NAN;
        z_6660 = self.g_ST_6286.r().q_.r().get((id_6657.0 as f64));
        if !z_6660.clone().some() {
            z_6660 = { let t0 = (self.g_ST_6286.r().q_.get()); let t1 = id_6657; let t2 = Arr::<f64>::of(vec![(v_6658 + 1e-9), (v_6658 + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_6661 = (1.0 - m::exp(((-self.g_DT_6288.get()) * { let t3 = r_6659; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_6660.get(0); let t5 = (t4 + ((v_6658 - z_6660.get(0)) * f_6661)); z_6660.set(0, t5);  };
        {  let t6 = z_6660.get(1); let t7 = (t6 + ((z_6660.get(0) - z_6660.get(1)) * f_6661)); z_6660.set(1, t7);  };
        return z_6660.get(1);
    }

    fn f_es_940_1(&self, id_6657: Sym, v_6658: i64, r_6659: f64) -> f64 {
        let mut z_6660: Arr<f64> = <Arr<f64>>::u();
        let mut f_6661: f64 = f64::NAN;
        z_6660 = self.g_ST_6286.r().q_.r().get((id_6657.0 as f64));
        if !z_6660.clone().some() {
            z_6660 = { let t0 = (self.g_ST_6286.r().q_.get()); let t1 = id_6657; let t2 = Arr::<f64>::of(vec![((v_6658 as f64) + 1e-9), ((v_6658 as f64) + 1e-9)]); t0.set((t1.0 as f64), t2.clone()); t2 };;
        }
        f_6661 = (1.0 - m::exp(((-self.g_DT_6288.get()) * { let t3 = r_6659; if tr(t3) { t3 } else { 0.5 } })));
        {  let t4 = z_6660.get(0); let t5 = (t4 + (((v_6658 as f64) - z_6660.get(0)) * f_6661)); z_6660.set(0, t5);  };
        {  let t6 = z_6660.get(1); let t7 = (t6 + ((z_6660.get(0) - z_6660.get(1)) * f_6661)); z_6660.set(1, t7);  };
        return z_6660.get(1);
    }

    fn f_pc_980(&self, j_6993: i64, st_6956: &R<S8>) -> Arr<f64> {
        return Arr::<f64>::of(vec![st_6956.L1_.r().get((j_6993 * 3)), st_6956.L1_.r().get(((j_6993 * 3) + 1)), st_6956.L1_.r().get(((j_6993 * 3) + 2))]);
    }

    fn f_am_981(&self, p_6994: Sym, page_6963: Sym) -> f64 {
        return self.f_es_940_1(self.st.cat(Sym(114), p_6994), (if (page_6963 == p_6994) { 1 } else { 0 }), 0.6);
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

    fn f_make_595(&self, c_3777: &R<S33>) -> R<S16> {
        let mut f_3778: R<S16> = <R<S16>>::u();
        f_3778 = R::new(S16 { m_: JC::new(<R<S34>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3777.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3777.tint_.get().is_nan()) { 0.45 } else { c_3777.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3777.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3777.rain_.get().is_nan()) { 1.0 } else { c_3777.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3777.ground_.get(); if tr(t7) { t7 } else { c_3777.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3777.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3777.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3777.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3777.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3777.haze_.get().is_nan()) { 0.2 } else { c_3777.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3777.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3777.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3777.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3777.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3777.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3777.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3777.flash_.get().is_nan()) { 1.0 } else { c_3777.flash_.get() })), top_: Cell::new((if (c_3777.top_.get().is_nan()) { 1.0 } else { c_3777.top_.get() })), pt_: Cell::new(0.0) });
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
        let mut i_2_8225: i64 = 0;
        o_3795 = Arr::<f64>::of(vec![]);
        i_3792 = 0;;
        'l1: while (i_3792 < K_3783) {
            let _ = o_3795.push((i_3792 as f64));
            i_3792 = i_3792 + 1;
        }
        i_2_8225 = (K_3783 - 1);;
        'l2: while (i_2_8225 > 0) {
            j_3793 = i64f(m::floor((self.f_hs_588_0((id_3779 + ((b_3791 * 17) as f64)), i_2_8225) * ((i_2_8225 + 1) as f64))));;
            v_3794 = o_3795.get(i_2_8225);;
            o_3795.set(i_2_8225, o_3795.get(j_3793));;
            o_3795.set(j_3793, v_3794);;
            i_2_8225 = i_2_8225 - 1;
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
        let mut j_2_8209: i64 = 0;
        let mut f_2_8210: f64 = f64::NAN;
        let mut g_2_8211: f64 = f64::NAN;
        i_3741 = i64f(m::floor(x_3739));
        j_3742 = i64f(m::floor(y_3740));
        f_3743 = (x_3739 - (i_3741 as f64));
        g_3744 = (y_3740 - (j_3742 as f64));
        f_2_8210 = ((f_3743 * f_3743) * (3.0 - (2.0 * f_3743)));;
        g_2_8211 = ((g_3744 * g_3744) * (3.0 - (2.0 * g_3744)));;
        a_3745 = i32i(i32i((i32i(j_3742) & i32i(63))) << (6 & 31));;
        b_3746 = i32i(i32i((i32i((j_3742 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8209 = (i32i((i_3741 + 1)) & i32i(63));;
        i_3741 = (i32i(i_3741) & i32i(63));;
        return ((((l_g_NZ_3703.get((a_3745 + i_3741)) * (1.0 - f_2_8210)) + (l_g_NZ_3703.get((a_3745 + j_2_8209)) * f_2_8210)) * (1.0 - g_2_8211)) + (((l_g_NZ_3703.get((b_3746 + i_3741)) * (1.0 - f_2_8210)) + (l_g_NZ_3703.get((b_3746 + j_2_8209)) * f_2_8210)) * g_2_8211));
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
        let mut m_3824: R<S34> = <R<S34>>::u();
        let mut cw_3825: f64 = f64::NAN;
        let mut lo_3826: f64 = f64::NAN;
        let mut hi_3827: f64 = f64::NAN;
        let mut ma_3828: f64 = f64::NAN;
        let mut mb_3829: f64 = f64::NAN;
        let mut y_2_8228: i64 = 0;
        let mut y_3_8229: i64 = 0;
        let mut y_4_8230: i64 = 0;
        let mut y_5_8231: i64 = 0;
        let mut y_6_8232: i64 = 0;
        let mut x_3_8234: i64 = 0;
        let mut x_4_8235: i64 = 0;
        let mut x_5_8236: i64 = 0;
        let mut d_3_8238: f64 = f64::NAN;
        let mut c_3_8240: i64 = 0;
        let mut c_4_8241: i64 = 0;
        let mut c_5_8242: i64 = 0;
        let mut b_3_8244: f64 = f64::NAN;
        let mut a_3_8246: f64 = f64::NAN;
        let mut a_4_8247: f64 = f64::NAN;
        let mut i_3_8249: i64 = 0;
        let mut i_4_8250: i64 = 0;
        let mut i_5_8251: i64 = 0;
        let mut p_3_8253: i64 = 0;
        let mut p_4_8254: f64 = f64::NAN;
        let mut j_3_8256: i64 = 0;
        let mut j_4_8257: i64 = 0;
        let mut q_3_8259: i64 = 0;
        let mut q_4_8260: f64 = f64::NAN;
        let mut g_3_8262: i64 = 0;
        let mut g_4_8263: f64 = f64::NAN;
        let mut g_5_8264: f64 = f64::NAN;
        let mut g_6_8265: f64 = f64::NAN;
        let mut g_7_8266: f64 = f64::NAN;
        let mut g_8_8267: f64 = f64::NAN;
        let mut e_3_8269: f64 = f64::NAN;
        let mut e_4_8270: R<S35> = <R<S35>>::u();
        let mut hi_3_8273: f64 = f64::NAN;
        let mut lo_3_8275: f64 = f64::NAN;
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
                g_3_8262 = ((((y_3810 + 1) * s_3807) + x_3809) + 1);;
                if (a_3813 > 0.0) {
                    A_3821.set(g_3_8262, (a_3813 / d_3816));;
                    H_3822.set(g_3_8262, ((b_3814 / a_3813) / 15.0));;
                    U_3823.set(g_3_8262, ((c_3815 / a_3813) / 15.0));;
                }
                x_3809 = x_3809 + 1;
            }
            y_3810 = y_3810 + 1;
        }
        e_3_8269 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3803))));;
        if (e_3_8269 > 1.01) {
            i_3_8249 = 0;;
            'l5: while (i_3_8249 < A_3821.len()) {
                { let t0 = i_3_8249; let t1 = self.f_cl_590_0((0.45 + ((H_3822.get(i_3_8249) - 0.45) * e_3_8269)), 0, 1); H_3822.set(t0, t1); };
                { let t2 = i_3_8249; let t3 = self.f_cl_590_0((0.4 + ((U_3823.get(i_3_8249) - 0.4) * e_3_8269)), 0, 1); U_3823.set(t2, t3); };
                i_3_8249 = i_3_8249 + 1;
            }
        }
        m_3824 = {  let t4 = R::new(S34 { w_: Cell::new((w_3805 as f64)), h_: Cell::new((h_3806 as f64)), sx_: Cell::new(sx_3803), sy_: Cell::new(sy_3804), A_: JC::new(A_3821.clone()), H_: JC::new(H_3822.clone()), U_: JC::new(U_3823.clone()), a_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), t_: JC::new(Ta::<f32>::new(((w_3805 * h_3806) as f64))), by_: JC::new(Ta::<i16>::new((w_3805 as f64))), ty_: JC::new(Ta::<i16>::new((w_3805 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3805 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3806 as f64))), rn_: JC::new(k_3797.r_.get()), fl_: Cell::new(fl_3808), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S35>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3796.m_.set(t4.clone()); t4 };;
        x_3_8234 = 0;;
        'l6: while (x_3_8234 < w_3805) {
            { let t8 = m_3824.by_.get(); let t9 = x_3_8234; let t10 = { let t5 = m_3824.ty_.get(); let t6 = x_3_8234; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8228 = 0;;
            'l7: while (y_2_8228 < h_3806) {
                if (A_3821.get(((((y_2_8228 + 1) * s_3807) + x_3_8234) + 1)) > 0.6) {
                    if (m_3824.ty_.r().geti(x_3_8234) < 0) {
                        m_3824.ty_.r().seti(x_3_8234, y_2_8228);;
                    }
                    m_3824.by_.r().seti(x_3_8234, y_2_8228);;
                }
                y_2_8228 = y_2_8228 + 1;
            }
            x_3_8234 = x_3_8234 + 1;
        }
        ma_3828 = 0.0;
        mb_3829 = 0.0;
        m_3824.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3824.en_.set(Arr::<R<S35>>::of(vec![]));;
        i_4_8250 = 0;;
        'l8: while (i_4_8250 < 2) {
            c_3_8240 = 0;; y_3_8229 = 1;;
            'l9: while (y_3_8229 <= h_3806) {
                if (A_3821.get(((y_3_8229 * s_3807) + (if (i_4_8250 != 0) { (w_3805 - 1) } else { 2 }))) > 0.5) {
                    c_3_8240 = c_3_8240 + 1;
                }
                y_3_8229 = y_3_8229 + 1;
            }
            q_3_8259 = i64f({ let t11 = m_3824.L_.get(); let t12 = i_4_8250; let t13 = ((if (tr(k_3797.c_.get()) && ((c_3_8240 as f64) > (3.0 * sy_3804))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3803 * 1.1))) * self.f_cl_590_1((((c_3_8240 as f64) / 17.0) / sy_3804), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8270 = R::new(S35 { p_: JC::new(Ta::<i32>::new(((q_3_8259 * h_3806) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8259 * h_3806) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8259 * h_3806) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8259 as f64))) });;
            let _ = m_3824.en_.r().push(e_4_8270.clone());
            d_3_8238 = (((f_3796.storm_.get() * 5.0) + (f_3796.id_.get() % 97.0)) + ((i_4_8250 * 40) as f64));;
            x_4_8235 = 0;;
            'l10: while (x_4_8235 < q_3_8259) {
                u_3802 = (((x_4_8235 as f64) + 0.5) / (q_3_8259 as f64));;
                j_3_8256 = (w_3805 - 1).min((3 + i64f(m::round(((x_4_8235 as f64) * 1.35)))));;
                if (i_4_8250 != 0) {
                    j_3_8256 = ((w_3805 - 1) - j_3_8256);;
                }
                g_4_8263 = m::max(0.0, (1.0 - (1.12 * u_3802)));;
                a_3_8246 = self.f_cl_590_1((m::pow(g_4_8263, 0.95) * (1.0 + ((0.55 * u_3802) * ((self.f_nz_591(((((x_4_8235 as f64) * 0.17) / sx_3803) + d_3_8238), 3.0) * 2.0) + self.f_nz_591(((((x_4_8235 as f64) * 0.45) / sx_3803) + d_3_8238), 9.0))))), 0.05, 1);;
                a_4_8247 = (1.0 - ((1.0 - a_3_8246) * m::min(1.0, ((x_4_8235 as f64) / 3.0))));;
                b_3_8244 = (((25.5 - (4.0 * u_3802)) + (3.0 * self.f_nz_591(((((x_4_8235 as f64) * 0.09) / sx_3803) + d_3_8238), 20.0))) * sy_3804);;
                lo_3826 = { let a_ = -1.0; hi_3827 = a_; a_ };;
                y_4_8230 = (h_3806 - 1);;
                'l11: while (y_4_8230 >= 0) {
                    if (A_3821.get(((((y_4_8230 + 1) * s_3807) + j_3_8256) + 1)) > 0.5) {
                        if (hi_3827 < 0.0) {
                            hi_3827 = (y_4_8230 as f64);;
                        }
                        lo_3826 = (y_4_8230 as f64);;
                    } else {
                        if ((hi_3827 >= 0.0) && ((lo_3826 - (y_4_8230 as f64)) > (1.5 * sy_3804))) {
                            break 'l11;
                        }
                    }
                    y_4_8230 = y_4_8230 - 1;
                }
                if ((x_4_8235 != 0) && (hi_3827 >= 0.0)) {
                    lo_3826 = (ma_3828 + ((lo_3826 - ma_3828) * 0.25));;
                    hi_3827 = (mb_3829 + ((hi_3827 - mb_3829) * 0.25));;
                } else {
                    if (x_4_8235 != 0) {
                        lo_3826 = ma_3828;;
                        hi_3827 = mb_3829;;
                    }
                }
                ma_3828 = lo_3826;;
                mb_3829 = hi_3827;;
                e_4_8270.m_.r().set(x_4_8235, (0.85 * m::min(1.0, (((x_4_8235 + 1) as f64) / 4.0))));;
                y_5_8231 = 0;;
                'l12: while (y_5_8231 < h_3806) {
                    'c12: {
                        g_5_8264 = (b_3_8244 + ((((y_5_8231 as f64) + 0.5) - b_3_8244) / (if ((y_5_8231 as f64) < b_3_8244) { a_4_8247 } else { (0.2 + (0.8 * a_4_8247)) })));;
                        p_3_8253 = i64f(m::floor(g_5_8264));;
                        if (((p_3_8253 < 0) && (k_3797.c_.get() == 2.0)) && (p_3_8253 > (-5))) {
                            p_3_8253 = 0;;
                        }
                        c_4_8241 = ((y_5_8231 * q_3_8259) + x_4_8235);;
                        if ((p_3_8253 < 0) || (p_3_8253 >= h_3806)) {
                            e_4_8270.k_.r().seti(c_4_8241, 0);;
                            break 'c12;
                        }
                        e_4_8270.p_.r().seti(c_4_8241, ((p_3_8253 * w_3805) + j_3_8256));;
                        g_6_8265 = ((0.5 + (self.f_nz_591((((((x_4_8235 as f64) * 0.1) / sx_3803) + ((y_5_8231 as f64) * 0.05)) + d_3_8238), ((((y_5_8231 as f64) * 0.62) / sy_3804) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8235 as f64) * 0.31) / sx_3803) + d_3_8238), ((((y_5_8231 as f64) * 0.9) / sy_3804) + 31.0)) * 0.45));;
                        { let t14 = e_4_8270.k_.get(); let t15 = c_4_8241; let t16 = self.f_cl_590_0((((g_6_8265 + 0.62) - ((1.25 * u_3802) * m::sqrt(u_3802))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8253 as f64) < (lo_3826 - 1.0)) {
                            { let t17 = e_4_8270.k_.get(); let t18 = c_4_8241; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8235 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8266 = self.f_cl_590_0((((p_3_8253 as f64) - lo_3826) / m::max(1.0, (hi_3827 - lo_3826))), 0, 1);;
                        { let t21 = e_4_8270.v_.get(); let t22 = c_4_8241; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8266)) + (0.4 * self.f_nz_591(((((x_4_8235 as f64) * 0.13) / sx_3803) + d_3_8238), ((((y_5_8231 as f64) * 0.3) / sy_3804) + 50.0)))) + ((if ((((if (i_4_8250 != 0) { 1 } else { (-1) }) as f64) * f_3796.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3802 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8231 = y_5_8231 + 1;
                }
                x_4_8235 = x_4_8235 + 1;
            }
            i_4_8250 = i_4_8250 + 1;
        }
        m_3824.F_.set(Ta::<f32>::new(((w_3805 * h_3806) as f64)));;
        i_5_8251 = 0;;
        'l13: while (i_5_8251 < 2) {
            if !tr(m_3824.L_.r().get(i_5_8251)) {
                y_6_8232 = 0;;
                'l14: while (y_6_8232 < h_3806) {
                    'c14: {
                        x_5_8236 = 0;;
                        'l15: while ((x_5_8236 < w_3805) && (A_3821.get((((y_6_8232 + 1) * s_3807) + (if (i_5_8251 != 0) { (w_3805 - x_5_8236) } else { (x_5_8236 + 1) }))) < 0.3)) {
                            m_3824.F_.r().seti(((y_6_8232 * w_3805) + (if (i_5_8251 != 0) { ((w_3805 - 1) - x_5_8236) } else { x_5_8236 })), 1);;
                            x_5_8236 = x_5_8236 + 1;
                        }
                        if (x_5_8236 >= w_3805) {
                            break 'c14;
                        }
                        j_4_8257 = 0;;
                        'l16: while ((j_4_8257 < 26) && ((x_5_8236 + j_4_8257) < w_3805)) {
                            c_5_8242 = (if (i_5_8251 != 0) { (((w_3805 - 1) - x_5_8236) - j_4_8257) } else { (x_5_8236 + j_4_8257) });;
                            g_8_8267 = ((0.45 + (self.f_nz_591(((((c_5_8242 as f64) * 0.09) / sx_3803) + ((i_5_8251 * 40) as f64)), ((((y_6_8232 as f64) * 0.34) / sy_3804) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8242 as f64) * 0.3) / sx_3803), ((((y_6_8232 as f64) * 0.8) / sy_3804) + 90.0)) * 0.35));;
                            { let t24 = m_3824.F_.get(); let t25 = ((y_6_8232 * w_3805) + c_5_8242); let t26 = m::max(m_3824.F_.r().get(((y_6_8232 * w_3805) + c_5_8242)), (1.0 - self.f_cl_590_0((((j_4_8257 as f64) - (sx_3803 * ((6.5 * self.f_cl_590_2(g_8_8267, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8232 as f64) / sy_3804) - 25.5) - (2.0 * self.f_nz_591((((c_5_8242 as f64) * 0.1) / sx_3803), 7.0)))))) * self.f_cl_590_0(((((y_6_8232 as f64) / sy_3804) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8257 = j_4_8257 + 1;
                        }
                    }
                    y_6_8232 = y_6_8232 + 1;
                }
            }
            i_5_8251 = i_5_8251 + 1;
        }
        m_3824.c_.set(k_3797.c_.get());;
        p_4_8254 = ((if fl_3808 { (148.0 - (k_3797.f_.get() + 10.0)) } else { (k_3797.f_.get() + 10.0) }) * sx_3803);;
        q_4_8260 = (f_3796.free_.get()[1] - f_3796.free_.get()[0]);;
        f_3796.rest_.set(((((f_3796.free_.get()[0] + f_3796.free_.get()[1]) / 2.0) - p_4_8254) + (((v3_3801 - 0.5) * q_4_8260) * 0.4)));;
        lo_3_8275 = ((f_3796.x1_.get() - (w_3805 as f64)) + 4.0);;
        hi_3_8273 = (f_3796.x0_.get() - 4.0);;
        if !tr(k_3797.c_.get()) {
            lo_3_8275 = { let a_ = f_3796.rest_.get(); hi_3_8273 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3796.rest_.get(), lo_3_8275, hi_3_8273))) as f64); f_3796.rest_.set(t27); };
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
        let mut m_3838: R<S34> = <R<S34>>::u();
        let mut k_3839: f64 = f64::NAN;
        let mut x_3840: f64 = f64::NAN;
        let mut n_3841: f64 = f64::NAN;
        let mut w_2_8276: f64 = f64::NAN;
        let mut p_2_8277: i64 = 0;
        let mut p_3_8278: f64 = f64::NAN;
        let mut p_4_8279: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8280: i64 = 0;
        let mut a_3_8281: f64 = f64::NAN;
        let mut u_2_8282: f64 = f64::NAN;
        let mut u_3_8283: f64 = f64::NAN;
        let mut u_4_8284: f64 = f64::NAN;
        let mut i_3_8286: i64 = 0;
        let mut k_3_8288: f64 = f64::NAN;
        let mut k_4_8289: f64 = f64::NAN;
        dt_3833 = (t_3832 - f_3830.t_.get());
        f_3830.t_.set(t_3832);;
        if !((dt_3833 > 0.0) && (dt_3833 < 0.3)) {
            dt_3833 = (if (dt_3833 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8276 = self.f_cl_590_0(w_3831, 0, 1);;
        if !tr(f_3830.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3830.w_.set(t2); t2 }; f_3830.bolt_.set(t1); t1 }; f_3830.flash_.set(t0); };
            if (w_2_8276 < 0.004) {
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
            f_3830.u_.set((if tr(f_3830.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8276) + 1e-9) }));;
            self.f_fit_598(&f_3830);
        }
        m_3838 = f_3830.m_.get();;
        f_3830.born_.set(1.0);;
        p_3836 = (1.0 - w_2_8276);;
        a_3837 = (dt_3833 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3836 - f_3830.u_.get()))))), ((0.03 + (0.7 * (if (f_3830.side_.get() > 0.0) { (1.03 - f_3830.u_.get()) } else { (f_3830.u_.get() + 0.02) }))) + (if (f_3830.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3830.u_.set((if (p_3836 > f_3830.u_.get()) { m::min(p_3836, (f_3830.u_.get() + a_3837)) } else { m::max(p_3836, (f_3830.u_.get() - a_3837)) }));;
        f_3830.w_.set(w_2_8276);;
        u_3834 = self.f_cl_590_0(((f_3830.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3834 >= 0.999) && (w_2_8276 < 0.004)) {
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
        if ((w_2_8276 > 0.8) && (u_3834 < 0.2)) {
            {  let t8 = f_3830.clk_.get(); let t9 = (t8 + dt_3833); f_3830.clk_.set(t9);  };
        }
        {  let t10 = f_3830.ub_.get(); let t11 = (t10 + dt_3833); f_3830.ub_.set(t11);  };
        if (((f_3830.clk_.get() >= f_3830.tb_.get()) && (w_2_8276 > 0.8)) && (u_3834 < 0.2)) {
            i_3835 = ((f_3830.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3830.id_.get() + 5.0), f_3830.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3830.tb_.get(); let t13 = (t12 + self.g_GAP_3707.getf(i_3835)); f_3830.tb_.set(t13);  };
            f_3830.bs_.set(i_3835);;
            f_3830.ub_.set(0.0);;
            k_3839 = f_3830.last_.get();;
            a_2_8280 = 0;;
            'l1: while (a_2_8280 < 6) {
                x_3840 = (0.08 + (0.84 * self.f_hs_588_1(((f_3830.id_.get() + (f_3830.storm_.get() * 7.0)) + ((a_2_8280 * 3) as f64)), f_3830.nb_.get())));;
                if (m::abs((x_3840 - k_3839)) > 0.2) {
                    p_2_8277 = i64f(m::round(((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))) - f_3830.X_.get())));;
                    if (((p_2_8277 > 0) && ((p_2_8277 as f64) < m_3838.w_.get())) && (((m_3838.by_.r().geti(p_2_8277) - m_3838.ty_.r().geti(p_2_8277)) as f64) > (5.0 * m_3838.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8280 = a_2_8280 + 1;
            }
            f_3830.last_.set(x_3840);;
            f_3830.px_.set((f_3830.x0_.get() + (x_3840 * (f_3830.x1_.get() - f_3830.x0_.get()))));;
            p_3_8278 = self.f_cl_590_4(i64f(m::round((f_3830.px_.get() - f_3830.X_.get()))), 0, (m_3838.w_.get() - 1.0));;
            {  let t14 = (if (m_3838.by_.r().getif(p_3_8278) < 0) { (f_3830.base_.get() - (8.0 * m_3838.sy_.get())) } else { ((m_3838.Y_.get() + (m_3838.ty_.r().getif(p_3_8278) as f64)) + (((m_3838.by_.r().getif(p_3_8278) - m_3838.ty_.r().getif(p_3_8278)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3830.nb_.get(), f_3830.id_.get()))))) }); f_3830.py_.set(t14); };
            {  let t15 = f_3830.nb_.get(); let n_ = t15 + 1.0; f_3830.nb_.set(n_);  };
        }
        a_3_8281 = 0.0;;
        f_3830.bolt_.set(1e-9);;
        if (f_3830.ub_.get() < 2.4) {
            p_4_8279 = self.g_PUL_3709.getf(((((f_3830.nb_.get() * 2.0) + f_3830.id_.get()) + f_3830.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                p_4_8279 = self.g_PUL_3709.get(((i32f(f_3830.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8286 = 0;;
            'l2: while (i_3_8286 < p_4_8279.len()) {
                'c2: {
                    u_2_8282 = (f_3830.ub_.get() - p_4_8279.at(i_3_8286)[0]);;
                    if (u_2_8282 < 0.0) {
                        break 'c2;
                    }
                    u_3_8283 = ((if (u_2_8282 < 0.07) { (u_2_8282 / 0.07) } else { m::exp(((-(u_2_8282 - 0.07)) * 4.2)) }) * p_4_8279.at(i_3_8286)[1]);;
                    if (u_3_8283 >= a_3_8281) {
                        a_3_8281 = u_3_8283;;
                        {  let t16 = ((if (((i_3_8286 != 0) && same(f_3830.bid_.get(), f_3830.nb_.get())) && tr(f_3830.pn_.get())) { f_3830.bx_.get() } else { f_3830.px_.get() }) + (((self.f_hs_588_0(f_3830.nb_.get(), i_3_8286) - 0.5) * 17.0) * m_3838.sx_.get())); f_3830.fx_.set(t16); };
                        {  let t17 = (f_3830.py_.get() + (((self.f_hs_588_0(f_3830.nb_.get(), (i_3_8286 + 5)) - 0.5) * 6.0) * m_3838.sy_.get())); f_3830.fy_.set(t17); };
                    }
                }
                i_3_8286 = i_3_8286 + 1;
            }
            if tr(self.g_BLT_3708.getf(f_3830.bs_.get())) {
                u_4_8284 = ((f_3830.ub_.get() - p_4_8279.at(1)[0]) - 0.03);;
                k_3_8288 = (0.11 + (0.09 * self.f_hs_588_0(f_3830.nb_.get(), 9)));;
                if (u_4_8284 >= 0.0) {
                    f_3830.bolt_.set((if (u_4_8284 < k_3_8288) { 1.0 } else { m::exp(((-(u_4_8284 - k_3_8288)) * 6.0)) }));;
                }
                if (f_3830.bolt_.get() < 0.03) {
                    f_3830.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8289 = (self.f_cl_590_0(((w_2_8276 - 0.7) * 5.0), 0, 1) * f_3830.gain_.get());;
        f_3830.flash_.set((if (a_3_8281 < 0.02) { 1e-9 } else { (a_3_8281 * k_4_8289) }));;
        {  let t18 = f_3830.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8289)); f_3830.bolt_.set(t19);  };
        return f_3830.clone();
    }

    fn f_storm__941(&self, st_6662: &R<S8>, on_6663: bool, dt_6664: f64, t_6665: f64) -> R<S16> {
        let mut f_6666: R<S16> = <R<S16>>::u();
        f_6666 = { let t0 = st_6662.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S33 { id_: Cell::new(Sym(141)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(40.0), top_: Cell::new(1.0), base_: Cell::new(23.0), ground_: Cell::new(34.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.15), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(0)), free_: Cell::new([20.0, 72.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(142)) })); st_6662.sfr_.set(t1.clone()); t1 } } };
        {  let t2 = (if (st_6662.stw_.get().is_nan()) { ((if on_6663 { 1 } else { 0 }) as f64) } else { self.f_clamp_2_0((st_6662.stw_.get() + (if on_6663 { (dt_6664 / 4.0) } else { ((-dt_6664) / 6.0) })), 0, 1) }); st_6662.stw_.set(t2); };
        let _ = self.f_step_599(&f_6666, ((st_6662.stw_.get() * st_6662.stw_.get()) * (3.0 - (2.0 * st_6662.stw_.get()))), t_6665);
        {  let t3 = (if (st_6662.dfa_.get().is_nan()) { ((if tr(f_6666.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((st_6662.dfa_.get() + ((if tr(f_6666.on_.get()) { (-dt_6664) } else { dt_6664 }) / 1.5)), 0, 1) }); st_6662.dfa_.set(t3); };
        return f_6666.clone();
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7062: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7063: Arr<f64> = <Arr<f64>>::u();
        a_2_7062 = self.f_C_1(&a_324);;
        b_2_7063 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7062.get(0) + ((b_2_7063.get(0) - a_2_7062.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7062.get(1) + ((b_2_7063.get(1) - a_2_7062.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7062.get(2) + ((b_2_7063.get(2) - a_2_7062.get(2)) * t_326)))) as f64)]);
    }

    fn f_mod_904_1(&self, a_6380: f64, n_6381: i64) -> f64 {
        return (((a_6380 % (n_6381 as f64)) + (n_6381 as f64)) % (n_6381 as f64));
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_skyBlit_923(&self, m_6475: &R<S13>, S_6476: &Ta<f32>) {
        let mut f_6477: Ta<u8> = <Ta<u8>>::u();
        let mut L_6478: Ta<i32> = <Ta<i32>>::u();
        let mut n_6479: i64 = 0;
        let mut i_6480: i64 = 0;
        let mut j_6481: i64 = 0;
        let mut v_6482: i64 = 0;
        f_6477 = self.g_fb_5.clone();
        L_6478 = m_6475.ip_.get();
        n_6479 = L_6478.len();
        i_6480 = 0;;
        'l1: while (i_6480 < n_6479) {
            j_6481 = (L_6478.geti(i_6480) * 3);;
            v_6482 = (m_6475.iv_.r().geti(i_6480) * 3);;
            f_6477.set(j_6481, S_6476.get(v_6482));;
            f_6477.set((j_6481 + 1), S_6476.get((v_6482 + 1)));;
            f_6477.set((j_6481 + 2), S_6476.get((v_6482 + 2)));;
            i_6480 = i_6480 + 1;
        }
    }

    fn f_sky_943(&self, m_6669: &R<S13>) {
        let mut g_6670: R<S15> = <R<S15>>::u();
        let mut S_6671: Ta<f32> = <Ta<f32>>::u();
        let mut y_6672: i64 = 0;
        let mut q_6674: f64 = f64::NAN;
        let mut z_6675: Arr<f64> = <Arr<f64>>::u();
        let mut l_6676: f64 = f64::NAN;
        g_6670 = self.g_G_6285.r().g_.get();
        S_6671 = self.g_G_6285.r().S_.get();
        l_6676 = (self.g_G_6285.r().fl_.get() * 0.3);
        y_6672 = 0;;
        'l1: while (y_6672 < 47) {
            q_6674 = m::min(1.0, ((y_6672 as f64) / 35.0));;
            z_6675 = (if (q_6674 < 0.5) { self.f_mix_4(&self.g_G_6285.r().A0_.get(), &self.g_G_6285.r().A1_.get(), (q_6674 * 2.0)) } else { self.f_mix_4(&self.g_G_6285.r().A1_.get(), &self.g_G_6285.r().A2_.get(), ((q_6674 * 2.0) - 1.0)) });;
            S_6671.set((y_6672 * 3), (z_6675.get(0) + ((236.0 - z_6675.get(0)) * l_6676)));;
            S_6671.set(((y_6672 * 3) + 1), (z_6675.get(1) + ((222.0 - z_6675.get(1)) * l_6676)));;
            S_6671.set(((y_6672 * 3) + 2), (z_6675.get(2) + ((255.0 - z_6675.get(2)) * l_6676)));;
            y_6672 = y_6672 + 1;
        }
        self.f_skyBlit_923(&m_6669, &S_6671);
    }

    fn f_inZone_140(&self, x_1314: f64, y_1315: f64) -> bool {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut x_2_7466: i64 = 0;
        let mut y_2_7467: i64 = 0;
        x_2_7466 = i64f(m::floor(x_1314));;
        y_2_7467 = i64f(m::floor(y_1315));;
        return (((((x_2_7466 >= 0) && (y_2_7467 >= 0)) && (x_2_7466 < 128)) && (y_2_7467 < 64)) && (l_g_ZONE_130.geti(((y_2_7467 * 128) + x_2_7466)) == 1));
    }

    fn f_pp_907_0(&self, x_6385: f64, y_6386: f64, c_6387: [f64; 3], a_6388: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut x_2_9407: i64 = 0;
        let mut y_2_9408: i64 = 0;
        x_2_9407 = self.f_fl__615(x_6385);;
        y_2_9408 = self.f_fl__615(y_6386);;
        if ((((y_2_9408 >= 0) && (y_2_9408 < 47)) && (x_2_9407 >= l_g_XA_6280.geti(y_2_9408))) && (x_2_9407 < l_g_XB_6281.geti(y_2_9408))) {
            self.f_px_616_0(x_2_9407, y_2_9408, c_6387, a_6388);
        }
    }

    fn f_stars_945(&self, a_6679: f64) {
        let mut i_6680: i64 = 0;
        let mut s_6681: [f64; 4] = <[f64; 4]>::u();
        let mut x_6682: f64 = f64::NAN;
        let mut y_6683: f64 = f64::NAN;
        let mut q_6684: f64 = f64::NAN;
        let mut an_6685: f64 = f64::NAN;
        if (a_6679 < 0.02) {
            return;
        }
        { let t0 = self.g_ST_6286.get(); let t1 = t0.sa_.get(); let t2 = (t1 + (self.g_DT_6288.get() * 0.007)); t0.sa_.set(t2);  };
        i_6680 = 0;;
        'l1: while (i_6680 < 110) {
            'c1: {
                s_6681 = self.g_STAR_6322.get(i_6680);;
                an_6685 = (s_6681[1] - self.g_ST_6286.r().sa_.get());;
                x_6682 = (58.0 + (m::cos(an_6685) * s_6681[0]));;
                y_6683 = (30.0 + (m::sin(an_6685) * s_6681[0]));;
                if ((y_6683 > 33.0) || (y_6683 < 0.0)) {
                    break 'c1;
                }
                q_6684 = (((a_6679 * (0.4 + (s_6681[2] * 0.6))) * (if self.f_inZone_140(x_6682, y_6683) { 0.65 } else { 1.0 })) * m::min(1.0, ((34.0 - y_6683) / 8.0)));;
                self.f_pp_907_0(x_6682, y_6683, (if (s_6681[3] > 0.7) { [255.0, 240.0, 204.0] } else { [200.0, 216.0, 255.0] }), q_6684);
                if (s_6681[2] > 0.9) {
                    self.f_pp_907_0(x_6682, y_6683, [255.0, 255.0, 255.0], q_6684);
                    self.f_pp_907_0((x_6682 + 1.0), y_6683, [220.0, 232.0, 255.0], (q_6684 * 0.55));
                    self.f_pp_907_0(x_6682, (y_6683 + 1.0), [220.0, 232.0, 255.0], (q_6684 * 0.55));
                    self.f_pp_907_0((x_6682 - 1.0), y_6683, [220.0, 232.0, 255.0], (q_6684 * 0.35));
                    self.f_pp_907_0(x_6682, (y_6683 - 1.0), [220.0, 232.0, 255.0], (q_6684 * 0.35));
                }
            }
            i_6680 = i_6680 + 1;
        }
    }

    fn f_auroraBlit_936(&self, a_6635: f64, t_6636: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut f_6637: Ta<u8> = <Ta<u8>>::u();
        let mut x_6638: i64 = 0;
        let mut y_6639: i64 = 0;
        let mut b_6640: f64 = f64::NAN;
        let mut h_6641: f64 = f64::NAN;
        let mut r_6642: f64 = f64::NAN;
        let mut j_6643: i64 = 0;
        let mut q_6644: f64 = f64::NAN;
        let mut g_6645: f64 = f64::NAN;
        f_6637 = self.g_fb_5.clone();
        x_6638 = 2;;
        'l1: while (x_6638 < 126) {
            b_6640 = ((25.0 + (5.0 * m::sin((((x_6638 as f64) * 0.052) + (t_6636 * 0.21))))) + (2.4 * m::sin((((x_6638 as f64) * 0.13) - (t_6636 * 0.33)))));;
            h_6641 = (15.0 + (5.0 * m::sin(((((x_6638 as f64) * 0.09) - (t_6636 * 0.17)) + 2.0))));;
            r_6642 = ((0.62 + (0.25 * m::sin((((x_6638 as f64) * 0.41) + (t_6636 * 0.7))))) + (0.2 * m::sin((((x_6638 as f64) * 0.83) - (t_6636 * 0.45)))));;
            if (r_6642 < 0.2) {
                r_6642 = 0.2;;
            }
            y_6639 = 0.max(i64f(m::floor((b_6640 - h_6641))));;
            'l2: while ((y_6639 as f64) <= b_6640) {
                'c2: {
                    if ((x_6638 < l_g_XA_6280.geti(y_6639)) || (x_6638 >= l_g_XB_6281.geti(y_6639))) {
                        break 'c2;
                    }
                    q_6644 = m::min(1.0, ((b_6640 - (y_6639 as f64)) / h_6641));;
                    g_6645 = ((a_6635 * r_6642) * (if (q_6644 < 0.12) { (q_6644 / 0.12) } else { m::pow((1.0 - q_6644), 1.1) }));;
                    j_6643 = (((y_6639 * 128) + x_6638) * 3);;
                    f_6637.set(j_6643, m::min(255.0, ((f_6637.geti(j_6643) as f64) + (g_6645 * (30.0 + (150.0 * q_6644))))));;
                    f_6637.set((j_6643 + 1), m::min(255.0, ((f_6637.geti((j_6643 + 1)) as f64) + (g_6645 * (215.0 - (150.0 * q_6644))))));;
                    f_6637.set((j_6643 + 2), m::min(255.0, ((f_6637.geti((j_6643 + 2)) as f64) + (g_6645 * (110.0 + (60.0 * q_6644))))));;
                }
                y_6639 = y_6639 + 1;
            }
            x_6638 = x_6638 + 1;
        }
    }

    fn f_lite_932_0(&self, cx_6584: f64, cy_6585: f64, rx_6586: f64, ry_6587: f64, g_6588: f64, r1_6589: i64, g1_6590: f64, b1_6591: f64, pane_6592: i64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut ya_6593: i64 = 0;
        let mut yb_6594: i64 = 0;
        let mut x_6595: i64 = 0;
        let mut xa_6596: i64 = 0;
        let mut xb_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut d_6599: f64 = f64::NAN;
        let mut v_6600: f64 = f64::NAN;
        let mut i_6601: i64 = 0;
        let mut f_6602: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9544: f64 = f64::NAN;
        if (g_6588 < 0.02) {
            return;
        }
        ya_6593 = 0.max(i64f(m::ceil((cy_6585 - ry_6587))));
        yb_6594 = (if (pane_6592 != 0) { (47 - 1) } else { (64 - 1) }).min(i64f(m::floor((cy_6585 + ry_6587))));
        f_6602 = self.g_fb_5.clone();
        y_6598 = ya_6593;;
        'l1: while (y_6598 <= yb_6594) {
            v_6600 = (((y_6598 as f64) - cy_6585) / ry_6587);;
            v_6600 = (v_6600 * v_6600);;
            xa_6596 = ((if (pane_6592 != 0) { l_g_XA_6280.geti(y_6598) } else { 0 }).max(0)).max(i64f(m::ceil((cx_6584 - rx_6586))));;
            xb_6597 = ((128 - 1).min((if (pane_6592 != 0) { (l_g_XB_6281.geti(y_6598) - 1) } else { 128 }))).min(i64f(m::floor((cx_6584 + rx_6586))));;
            x_6595 = xa_6596;; i_6601 = (((y_6598 * 128) + xa_6596) * 3);;
            'l2: while (x_6595 <= xb_6597) {
                'c2: {
                    d_6599 = (((x_6595 as f64) - cx_6584) / rx_6586);;
                    d_2_9544 = ((1.0 - (d_6599 * d_6599)) - v_6600);;
                    if (d_2_9544 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9544 = (d_2_9544 * ((d_2_9544 * g_6588) * 255.0));;
                    f_6602.set(i_6601, m::min(255.0, ((f_6602.geti(i_6601) as f64) + (d_2_9544 * (r1_6589 as f64)))));;
                    f_6602.set((i_6601 + 1), m::min(255.0, ((f_6602.geti((i_6601 + 1)) as f64) + (d_2_9544 * g1_6590))));;
                    f_6602.set((i_6601 + 2), m::min(255.0, ((f_6602.geti((i_6601 + 2)) as f64) + (d_2_9544 * b1_6591))));;
                }
                x_6595 = x_6595 + 1; i_6601 = (i_6601 + 3);;
            }
            y_6598 = y_6598 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_pr_908_0(&self, x_6389: f64, y_6390: f64, w_6391: i64, h_6392: i64, c_6393: &Arr<f64>, a_6394: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut j_6395: i64 = 0;
        let mut z_6396: i64 = 0;
        let mut xa_6397: i64 = 0;
        let mut xb_6398: i64 = 0;
        let mut x_2_9409: i64 = 0;
        let mut y_2_9410: i64 = 0;
        x_2_9409 = i64f(m::round(x_6389));;
        y_2_9410 = i64f(m::round(y_6390));;
        j_6395 = 0;
        'l1: while (j_6395 < h_6392) {
            'c1: {
                z_6396 = (y_2_9410 + j_6395);
                if ((z_6396 < 0) || (z_6396 >= 47)) {
                    break 'c1;
                }
                xa_6397 = x_2_9409.max(l_g_XA_6280.geti(z_6396));
                xb_6398 = (x_2_9409 + w_6391).min(l_g_XB_6281.geti(z_6396));
                if (xb_6398 > xa_6397) {
                    self.f_rect_617((xa_6397 as f64), (z_6396 as f64), ((xb_6398 - xa_6397) as f64), 1.0, &c_6393, a_6394);
                }
            }
            j_6395 = j_6395 + 1;
        }
    }

    fn f_lite_932_1(&self, cx_6584: i64, cy_6585: i64, rx_6586: i64, ry_6587: i64, g_6588: f64, r1_6589: f64, g1_6590: f64, b1_6591: i64, pane_6592: i64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut ya_6593: i64 = 0;
        let mut yb_6594: i64 = 0;
        let mut x_6595: i64 = 0;
        let mut xa_6596: i64 = 0;
        let mut xb_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut d_6599: f64 = f64::NAN;
        let mut v_6600: f64 = f64::NAN;
        let mut i_6601: i64 = 0;
        let mut f_6602: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9544: f64 = f64::NAN;
        if (g_6588 < 0.02) {
            return;
        }
        ya_6593 = 0.max((cy_6585 - ry_6587));
        yb_6594 = (if (pane_6592 != 0) { (47 - 1) } else { (64 - 1) }).min((cy_6585 + ry_6587));
        f_6602 = self.g_fb_5.clone();
        y_6598 = ya_6593;;
        'l1: while (y_6598 <= yb_6594) {
            v_6600 = (((y_6598 - cy_6585) as f64) / (ry_6587 as f64));;
            v_6600 = (v_6600 * v_6600);;
            xa_6596 = ((if (pane_6592 != 0) { l_g_XA_6280.geti(y_6598) } else { 0 }).max(0)).max((cx_6584 - rx_6586));;
            xb_6597 = ((128 - 1).min((if (pane_6592 != 0) { (l_g_XB_6281.geti(y_6598) - 1) } else { 128 }))).min((cx_6584 + rx_6586));;
            x_6595 = xa_6596;; i_6601 = (((y_6598 * 128) + xa_6596) * 3);;
            'l2: while (x_6595 <= xb_6597) {
                'c2: {
                    d_6599 = (((x_6595 - cx_6584) as f64) / (rx_6586 as f64));;
                    d_2_9544 = ((1.0 - (d_6599 * d_6599)) - v_6600);;
                    if (d_2_9544 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9544 = (d_2_9544 * ((d_2_9544 * g_6588) * 255.0));;
                    f_6602.set(i_6601, m::min(255.0, ((f_6602.geti(i_6601) as f64) + (d_2_9544 * r1_6589))));;
                    f_6602.set((i_6601 + 1), m::min(255.0, ((f_6602.geti((i_6601 + 1)) as f64) + (d_2_9544 * g1_6590))));;
                    f_6602.set((i_6601 + 2), m::min(255.0, ((f_6602.geti((i_6601 + 2)) as f64) + (d_2_9544 * (b1_6591 as f64)))));;
                }
                x_6595 = x_6595 + 1; i_6601 = (i_6601 + 3);;
            }
            y_6598 = y_6598 + 1;
        }
    }

    fn f_pr_908_1(&self, x_6389: i64, y_6390: i64, w_6391: i64, h_6392: i64, c_6393: &Arr<f64>, a_6394: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut j_6395: i64 = 0;
        let mut z_6396: i64 = 0;
        let mut xa_6397: i64 = 0;
        let mut xb_6398: i64 = 0;
        let mut x_2_9409: i64 = 0;
        let mut y_2_9410: i64 = 0;
        x_2_9409 = x_6389;;
        y_2_9410 = y_6390;;
        j_6395 = 0;
        'l1: while (j_6395 < h_6392) {
            'c1: {
                z_6396 = (y_2_9410 + j_6395);
                if ((z_6396 < 0) || (z_6396 >= 47)) {
                    break 'c1;
                }
                xa_6397 = x_2_9409.max(l_g_XA_6280.geti(z_6396));
                xb_6398 = (x_2_9409 + w_6391).min(l_g_XB_6281.geti(z_6396));
                if (xb_6398 > xa_6397) {
                    self.f_rect_617((xa_6397 as f64), (z_6396 as f64), ((xb_6398 - xa_6397) as f64), 1.0, &c_6393, a_6394);
                }
            }
            j_6395 = j_6395 + 1;
        }
    }

    fn f_sun_946(&self, m_6686: &R<S13>) {
        let mut g_6687: R<S15> = <R<S15>>::u();
        let mut dn_6688: f64 = f64::NAN;
        let mut a_6689: f64 = f64::NAN;
        let mut up_6690: f64 = f64::NAN;
        let mut x_6691: f64 = f64::NAN;
        let mut y_6692: f64 = f64::NAN;
        let mut j_6693: i64 = 0;
        let mut n_6694: i64 = 0;
        let mut s1_6695: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6696: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9578: f64 = f64::NAN;
        let mut x_2_9579: i64 = 0;
        let mut y_2_9580: i64 = 0;
        let mut j_3_9584: i64 = 0;
        let mut n_3_9586: i64 = 0;
        g_6687 = self.g_G_6285.r().g_.get();
        dn_6688 = self.f_clamp_2_0((self.g_G_6285.r().du_.get() + self.g_G_6285.r().ni_.get()), 0, 1);
        a_6689 = self.f_clamp_2_0(((g_6687.d[2].get() * 1.5) - 0.1), 0, 1);
        up_6690 = ((self.g_ST_6286.r().bw_.get() * 30.0) + ((1.0 - a_6689) * 6.0));
        x_6691 = self.f_lerp_3(107.0, 45.0, dn_6688);
        y_6692 = (((self.f_lerp_3(14.0, 28.0, dn_6688) - (10.0 * m::sin((3.141592653589793 * dn_6688)))) + (self.g_G_6285.r().ni_.get() * 26.0)) - (if (self.g_G_6285.r().du_.get() < 0.5) { up_6690 } else { 0.0 }));
        a_6689 = (a_6689 * self.g_ST_6286.r().dfa_.get());;
        if ((a_6689 > 0.03) && (self.g_G_6285.r().ni_.get() < 0.9)) {
            self.f_lite_932_0(x_6691, y_6692, (24.0 + (22.0 * self.g_G_6285.r().du_.get())), (18.0 + (2.0 * self.g_G_6285.r().du_.get())), ((a_6689 * (1.0 - self.g_G_6285.r().ni_.get())) * (0.42 + (0.2 * self.g_G_6285.r().du_.get()))), 1, (0.9 - (0.35 * self.g_G_6285.r().du_.get())), (0.6 - (0.45 * self.g_G_6285.r().du_.get())), 1);
            s1_6695 = self.f_mix_4(&Arr::of(vec![255.0, 248.0, 208.0]), &Arr::of(vec![255.0, 244.0, 176.0]), self.g_G_6285.r().du_.get());;
            s2_6696 = self.f_mix_4(&Arr::of(vec![255.0, 236.0, 160.0]), &Arr::of(vec![255.0, 212.0, 104.0]), self.g_G_6285.r().du_.get());;
            j_6693 = (-5);;
            'l1: while (j_6693 <= 5) {
                n_6694 = i64f(m::round(m::sqrt(((29 - (j_6693 * j_6693)) as f64))));;
                self.f_pr_908_0((x_6691 - (n_6694 as f64)), (y_6692 + (j_6693 as f64)), ((n_6694 * 2) + 1), 1, &(if (j_6693 > 1) { s2_6696.clone() } else { s1_6695.clone() }), self.f_clamp_2_3(((a_6689 * 2.0) - 0.6), 0.0, 1.0));
                j_6693 = j_6693 + 1;
            }
        }
        a_2_9578 = self.f_clamp_2_3(((g_6687.d[2].get() * 1.5) - 0.1), 0.0, 1.0);;
        if (self.g_G_6285.r().page_.get() == Sym(80)) {
            a_2_9578 = self.f_clamp_2_3((1.0 - (g_6687.d[4].get() * 0.3)), 0.0, 1.0);;
        }
        a_2_9578 = (a_2_9578 * (self.f_clamp_2_0(((self.g_G_6285.r().ni_.get() * 2.0) - 0.4), 0, 1) * self.g_ST_6286.r().dfa_.get()));;
        if (a_2_9578 > 0.02) {
            x_2_9579 = (105 + i64f(m::round(((1.0 - self.g_G_6285.r().ni_.get()) * 8.0))));;
            y_2_9580 = (13 + i64f(m::round(((1.0 - self.g_G_6285.r().ni_.get()) * 34.0))));;
            self.f_lite_932_1(x_2_9579, y_2_9580, 20, 16, (a_2_9578 * 0.36), 0.6, 0.75, 1, 1);
            j_3_9584 = (-5);;
            'l2: while (j_3_9584 <= 5) {
                n_3_9586 = i64f(m::round(m::sqrt(((29 - (j_3_9584 * j_3_9584)) as f64))));;
                self.f_pr_908_1((x_2_9579 - n_3_9586), (y_2_9580 + j_3_9584), ((n_3_9586 * 2) + 1), 1, &Arr::of(vec![255.0, 248.0, 228.0]), a_2_9578);
                j_3_9584 = j_3_9584 + 1;
            }
            self.f_pr_908_1((x_2_9579 - 3), (y_2_9580 - 2), 3, 2, &Arr::of(vec![220.0, 220.0, 220.0]), a_2_9578);
            self.f_pr_908_1((x_2_9579 + 1), (y_2_9580 + 1), 2, 2, &Arr::of(vec![220.0, 220.0, 220.0]), a_2_9578);
            self.f_pr_908_1((x_2_9579 - 1), (y_2_9580 + 3), 2, 1, &Arr::of(vec![232.0, 228.0, 220.0]), a_2_9578);
        }
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150(p_1389, 0.0, a_1390) * (1.0 - self.f_smooth01_150(p_1389, b_1391, 1.0)));
    }

    fn f_meteor_958(&self, a_6769: f64) {
        let mut n_6770: i64 = 0;
        let mut q_6771: f64 = f64::NAN;
        let mut i_6772: i64 = 0;
        let mut x_6773: f64 = f64::NAN;
        let mut y_6774: f64 = f64::NAN;
        if (a_6769 < 0.3) {
            return;
        }
        n_6770 = i64f(m::floor(((self.g_TT_6287.get() + 5.0) / 8.0)));
        q_6771 = ((self.g_TT_6287.get() + 5.0) - ((n_6770 * 8) as f64));
        x_6773 = (86.0 - (self.f_hsh_901_0(((n_6770 as f64) * 3.3)) * 34.0));
        y_6774 = (3.0 + (self.f_hsh_901_0(((n_6770 as f64) * 1.9)) * 7.0));
        if (q_6771 > 1.3) {
            return;
        }
        q_6771 = (q_6771 / 1.3);;
        i_6772 = 0;;
        'l1: while (i_6772 < 18) {
            self.f_pp_907_0(((x_6773 - (q_6771 * 34.0)) + (i_6772 as f64)), ((y_6774 + (q_6771 * 14.0)) - ((i_6772 as f64) * 0.42)), (if (i_6772 < 2) { [255.0, 255.0, 255.0] } else { [216.0, 232.0, 255.0] }), ((a_6769 * (1.0 - ((i_6772 as f64) / 18.0))) * self.f_env_151(q_6771, 0.12, 0.7)));
            i_6772 = i_6772 + 1;
        }
    }

    fn f_bow_947(&self, a_6697: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let mut x_6698: i64 = 0;
        let mut y_6699: i64 = 0;
        let mut n_6700: f64 = f64::NAN;
        let mut B_6701: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        if (a_6697 < 0.02) {
            return;
        }
        B_6701 = Arr::<[f64; 3]>::of(vec![[168.0, 120.0, 240.0], [88.0, 160.0, 248.0], [96.0, 216.0, 144.0], [255.0, 240.0, 128.0], [255.0, 176.0, 88.0], [255.0, 112.0, 112.0]]);
        y_6699 = 0;;
        'l1: while (y_6699 < 35) {
            x_6698 = l_g_XA_6280.geti(y_6699);;
            'l2: while (x_6698 < 74) {
                n_6700 = (m::sqrt(((((x_6698 - 22) * (x_6698 - 22)) + ((y_6699 - 56) * (y_6699 - 56))) as f64)) - 45.0);;
                if ((n_6700 >= 0.0) && (n_6700 < 6.0)) {
                    self.f_px_616_0(x_6698, y_6699, B_6701.get((i32f(n_6700) | i32i(0))), (a_6697 * 0.5));
                }
                x_6698 = x_6698 + 1;
            }
            y_6699 = y_6699 + 1;
        }
    }

    fn f_streaks_949(&self, a_6709: f64) {
        let mut i_6710: i64 = 0;
        let mut x_6711: i64 = 0;
        let mut q_6712: f64 = f64::NAN;
        let mut c_6713: Arr<f64> = <Arr<f64>>::u();
        if (a_6709 < 0.03) {
            return;
        }
        i_6710 = 0;;
        'l1: while (i_6710 < 5) {
            c_6713 = (if ((i_6710 % 2) != 0) { self.f_mix_4(&self.g_G_6285.r().A1_.get(), &(if ((self.g_G_6285.r().du_.get() > 0.4) && (i_6710 > 1)) { Arr::of(vec![255.0, 200.0, 144.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }), 0.3) } else { self.f_mix_4(&self.g_G_6285.r().A0_.get(), &Arr::of(vec![56.0, 68.0, 108.0]), 0.17) });;
            x_6711 = 0;;
            'l2: while (x_6711 < 128) {
                q_6712 = (m::sin(((((x_6711 as f64) + (self.g_ST_6286.r().dr_.get() * 0.9)) * 0.041) + ((i_6710 as f64) * 2.1))) + (0.4 * m::sin(((((x_6711 as f64) + (self.g_ST_6286.r().dr_.get() * 0.6)) * 0.083) - ((i_6710 as f64) * 1.3)))));;
                if (q_6712 > 0.0) {
                    self.f_pr_908_1(x_6711, ((4 + (i_6710 * 6)) + i64f(m::round(((m::sin((((x_6711 as f64) * 0.035) + (i_6710 as f64))) * 1.3) - (m::min(1.0, q_6712) * 1.2))))), 1, (1 + i64f(m::round((q_6712 * 2.0)))), &c_6713, ((a_6709 * 0.62) * m::min(1.0, (q_6712 * 3.0))));
                }
                x_6711 = x_6711 + 1;
            }
            i_6710 = i_6710 + 1;
        }
    }

    fn f_cloudBlit_934(&self, K_6606: &R<S21>, X_6607: f64, Y_6608: f64, c_6609: &Arr<Arr<f64>>, amt_6610: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut f_6611: Ta<u8> = <Ta<u8>>::u();
        let mut x_6612: i64 = 0;
        let mut y_6613: i64 = 0;
        let mut q_6614: i64 = 0;
        let mut xa_6615: i64 = 0;
        let mut xb_6616: f64 = f64::NAN;
        let mut z_6617: f64 = f64::NAN;
        let mut j_6618: f64 = f64::NAN;
        let mut th_6619: f64 = f64::NAN;
        let mut k_6620: f64 = f64::NAN;
        let mut X_2_9546: i64 = 0;
        let mut q_2_9552: Arr<f64> = <Arr<f64>>::u();
        if (amt_6610 < 0.02) {
            return;
        }
        f_6611 = self.g_fb_5.clone();
        th_6619 = (if (amt_6610 >= 1.0) { 0.0 } else { ((1.0 - amt_6610) * 256.0) });
        X_2_9546 = i64f(m::round(X_6607));;
        y_6613 = 0;;
        'l1: while ((y_6613 as f64) < K_6606.h_.get()) {
            'c1: {
                z_6617 = (Y_6608 + (y_6613 as f64));;
                if ((z_6617 < 0.0) || (z_6617 >= 47.0)) {
                    break 'c1;
                }
                xa_6615 = (0.max((l_g_XA_6280.getif(z_6617) - X_2_9546))).max((-X_2_9546));;
                xb_6616 = m::min(m::min(K_6606.w_.get(), ((l_g_XB_6281.getif(z_6617) - X_2_9546) as f64)), ((128 - X_2_9546) as f64));;
                x_6612 = xa_6615;;
                'l2: while ((x_6612 as f64) < xb_6616) {
                    'c2: {
                        k_6620 = (((y_6613 as f64) * K_6606.w_.get()) + (x_6612 as f64));;
                        q_6614 = K_6606.a_.r().getif(k_6620);;
                        if (!(q_6614 != 0) || ((K_6606.d_.r().getif(k_6620) as f64) < th_6619)) {
                            break 'c2;
                        }
                        q_2_9552 = c_6609.get(q_6614);;
                        j_6618 = ((((z_6617 * 128.0) + (X_2_9546 as f64)) + (x_6612 as f64)) * 3.0);;
                        f_6611.setf(j_6618, q_2_9552.get(0));;
                        f_6611.setf((j_6618 + 1.0), q_2_9552.get(1));;
                        f_6611.setf((j_6618 + 2.0), q_2_9552.get(2));;
                    }
                    x_6612 = x_6612 + 1;
                }
            }
            y_6613 = y_6613 + 1;
        }
    }

    fn f_clouds_948(&self, m_6702: &R<S13>) {
        let mut i_6703: i64 = 0;
        let mut z_6704: R<S37> = <R<S37>>::u();
        let mut c_6705: R<S22> = <R<S22>>::u();
        let mut on_6706: bool = false;
        let mut K_6707: R<S21> = <R<S21>>::u();
        let mut L_6708: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        L_6708 = self.g_G_6285.r().CL_.get();
        i_6703 = 0;;
        'l1: while (i_6703 < self.g_CLD_6326.len()) {
            'c1: {
                z_6704 = self.g_CLD_6326.get(i_6703);;
                c_6705 = self.g_ST_6286.r().cl_.r().get(i_6703);;
                if !c_6705.clone().some() {
                    c_6705 = { let t0 = (self.g_ST_6286.r().cl_.get()); let t1 = i_6703; let t2 = R::new(S22 { a_: Cell::new(((if (self.g_G_6285.r().page_.get() == z_6704._1_.get()) { 1 } else { 0 }) as f64)), x_: Cell::new((z_6704._2_.get() + 1e-9)) }); t0.set(t1, t2.clone()); t2 };;
                }
                on_6706 = ((self.g_G_6285.r().page_.get() == z_6704._1_.get()) && ((z_6704._1_.get() != Sym(80)) || (self.g_G_6285.r().tn_.get() == 2.0)));;
                K_6707 = m_6702.cl_.r().dg(z_6704._0_.get());;
                if (on_6706 && (c_6705.a_.get() <= 0.0)) {
                    c_6705.x_.set(z_6704._2_.get());;
                }
                {  let t3 = self.f_clamp_2_0((c_6705.a_.get() + (if on_6706 { (self.g_DT_6288.get() / 7.0) } else { ((-self.g_DT_6288.get()) / 6.0) })), 0, 1); c_6705.a_.set(t3); };
                if !tr(c_6705.a_.get()) {
                    break 'c1;
                }
                {  let t4 = c_6705.x_.get(); let t5 = (t4 + (self.g_DT_6288.get() * z_6704._4_.get())); c_6705.x_.set(t5);  };
                if (c_6705.x_.get() > ((128 + 2) as f64)) {
                    c_6705.x_.set((if (z_6704._1_.get() == Sym(82)) { -64.0 } else { ((-K_6707.w_.get()) - 2.0) }));;
                }
                self.f_cloudBlit_934(&K_6707, c_6705.x_.get(), z_6704._3_.get(), &L_6708, c_6705.a_.get());
            }
            i_6703 = i_6703 + 1;
        }
    }

    fn f_lite_932_2(&self, cx_6584: f64, cy_6585: f64, rx_6586: i64, ry_6587: i64, g_6588: f64, r1_6589: f64, g1_6590: f64, b1_6591: f64, pane_6592: i64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut ya_6593: i64 = 0;
        let mut yb_6594: i64 = 0;
        let mut x_6595: i64 = 0;
        let mut xa_6596: i64 = 0;
        let mut xb_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut d_6599: f64 = f64::NAN;
        let mut v_6600: f64 = f64::NAN;
        let mut i_6601: i64 = 0;
        let mut f_6602: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9544: f64 = f64::NAN;
        if (g_6588 < 0.02) {
            return;
        }
        ya_6593 = 0.max(i64f(m::ceil((cy_6585 - (ry_6587 as f64)))));
        yb_6594 = (if (pane_6592 != 0) { (47 - 1) } else { (64 - 1) }).min(i64f(m::floor((cy_6585 + (ry_6587 as f64)))));
        f_6602 = self.g_fb_5.clone();
        y_6598 = ya_6593;;
        'l1: while (y_6598 <= yb_6594) {
            v_6600 = (((y_6598 as f64) - cy_6585) / (ry_6587 as f64));;
            v_6600 = (v_6600 * v_6600);;
            xa_6596 = ((if (pane_6592 != 0) { l_g_XA_6280.geti(y_6598) } else { 0 }).max(0)).max(i64f(m::ceil((cx_6584 - (rx_6586 as f64)))));;
            xb_6597 = ((128 - 1).min((if (pane_6592 != 0) { (l_g_XB_6281.geti(y_6598) - 1) } else { 128 }))).min(i64f(m::floor((cx_6584 + (rx_6586 as f64)))));;
            x_6595 = xa_6596;; i_6601 = (((y_6598 * 128) + xa_6596) * 3);;
            'l2: while (x_6595 <= xb_6597) {
                'c2: {
                    d_6599 = (((x_6595 as f64) - cx_6584) / (rx_6586 as f64));;
                    d_2_9544 = ((1.0 - (d_6599 * d_6599)) - v_6600);;
                    if (d_2_9544 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9544 = (d_2_9544 * ((d_2_9544 * g_6588) * 255.0));;
                    f_6602.set(i_6601, m::min(255.0, ((f_6602.geti(i_6601) as f64) + (d_2_9544 * r1_6589))));;
                    f_6602.set((i_6601 + 1), m::min(255.0, ((f_6602.geti((i_6601 + 1)) as f64) + (d_2_9544 * g1_6590))));;
                    f_6602.set((i_6601 + 2), m::min(255.0, ((f_6602.geti((i_6601 + 2)) as f64) + (d_2_9544 * b1_6591))));;
                }
                x_6595 = x_6595 + 1; i_6601 = (i_6601 + 3);;
            }
            y_6598 = y_6598 + 1;
        }
    }

    fn f_FY_961(&self, k_6791: i64, n_6792: i64) -> f64 {
        return self.g_FWK_6339.at((((n_6792 * 3) + (k_6791 * 2)) % 5))[1];
    }

    fn f_FX_960(&self, k_6789: i64, n_6790: i64) -> f64 {
        return self.g_FWK_6339.at((((n_6790 * 3) + (k_6789 * 2)) % 5))[0];
    }

    fn f_px_616_1(&self, x_4082: i64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8396: i64 = 0;
        let mut y_2_8397: i64 = 0;
        x_2_8396 = self.f_fl__615((x_4082 as f64));;
        y_2_8397 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8396 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8396 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8397 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8397 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8397 * 128) + x_2_8396) * 3);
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

    fn f_pp_907_1(&self, x_6385: f64, y_6386: f64, c_6387: &Arr<f64>, a_6388: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut x_2_9407: i64 = 0;
        let mut y_2_9408: i64 = 0;
        x_2_9407 = self.f_fl__615(x_6385);;
        y_2_9408 = self.f_fl__615(y_6386);;
        if ((((y_2_9408 >= 0) && (y_2_9408 < 47)) && (x_2_9407 >= l_g_XA_6280.geti(y_2_9408))) && (x_2_9407 < l_g_XB_6281.geti(y_2_9408))) {
            self.f_px_616_1(x_2_9407, y_2_9408, &c_6387, a_6388);
        }
    }

    fn f_rockets_959(&self, a_6775: f64) {
        let mut k_6776: i64 = 0;
        let mut p_6777: f64 = f64::NAN;
        let mut n_6778: i64 = 0;
        let mut q_6779: f64 = f64::NAN;
        let mut i_6780: i64 = 0;
        let mut e_6781: f64 = f64::NAN;
        let mut x_6782: f64 = f64::NAN;
        let mut y_6783: f64 = f64::NAN;
        let mut z_6784: [f64; 2] = <[f64; 2]>::u();
        let mut an_6785: f64 = f64::NAN;
        let mut r_6786: f64 = f64::NAN;
        let mut c_6787: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut f_6788: f64 = f64::NAN;
        let mut q_2_9618: f64 = f64::NAN;
        let mut z_2_9620: f64 = f64::NAN;
        let mut x_2_9623: f64 = f64::NAN;
        let mut y_2_9625: f64 = f64::NAN;
        let mut e_2_9627: f64 = f64::NAN;
        let mut e_4_9629: i64 = 0;
        let mut i_3_9631: i64 = 0;
        if (a_6775 < 0.1) {
            return;
        }
        k_6776 = 0;;
        'l1: while (k_6776 < 3) {
            'c1: {
                p_6777 = (((self.g_TT_6287.get() + 3.0) + ((k_6776 as f64) * 1.9)) / 5.7);;
                n_6778 = i64f(m::floor(p_6777));;
                q_6779 = ((p_6777 - (n_6778 as f64)) * 5.7);;
                z_6784 = self.g_FWK_6339.get((((n_6778 * 3) + (k_6776 * 2)) % 5));;
                c_6787 = self.g_FWC_6340.get(((n_6778 + (k_6776 * 2)) % 5));;
                x_6782 = z_6784[0];;
                y_6783 = z_6784[1];;
                if (q_6779 < 1.2) {
                    e_6781 = (q_6779 / 1.2);;
                    e_2_9627 = (1.0 - ((1.0 - e_6781) * (1.0 - e_6781)));;
                    i_6780 = 0;;
                    'l2: while (i_6780 < 5) {
                        self.f_pp_907_0((x_6782 + ((1.0 - e_2_9627) * 3.0)), (self.f_lerp_3(38.0, y_6783, e_2_9627) + (i_6780 as f64)), [255.0, 216.0, 160.0], (a_6775 * (1.0 - ((i_6780 as f64) / 5.0))));
                        i_6780 = i_6780 + 1;
                    }
                    break 'c1;
                }
                q_2_9618 = ((q_6779 - 1.2) / 3.6);;
                if (q_2_9618 > 1.0) {
                    break 'c1;
                }
                f_6788 = (a_6775 * (1.0 - ((q_2_9618 * q_2_9618) * q_2_9618)));;
                self.f_lite_932_2(x_6782, (y_6783 + 2.0), 26, 17, ((f_6788 * 0.3) * (1.0 - q_2_9618)), ((self.f_C_1(&c_6787.get(0))).get(0) / 255.0), ((self.f_C_1(&c_6787.get(0))).get(1) / 255.0), ((self.f_C_1(&c_6787.get(0))).get(2) / 255.0), 1);
                i_3_9631 = 0;;
                'l3: while (i_3_9631 < 11) {
                    an_6785 = (((((i_3_9631 as f64) + (self.f_hsh_901_0((((i_3_9631 as f64) * 2.3) + (n_6778 as f64))) * 0.7)) / 11.0) * 6.283185307179586) + (n_6778 as f64));;
                    r_6786 = (7.0 + (self.f_hsh_901_0((((i_3_9631 as f64) * 3.7) + (n_6778 as f64))) * 8.0));;
                    e_4_9629 = 0;;
                    'l4: while (e_4_9629 < 9) {
                        z_2_9620 = ((q_2_9618 - 0.02) - ((e_4_9629 as f64) * 0.036));;
                        if (z_2_9620 <= 0.0) {
                            break 'l4;
                        }
                        x_2_9623 = (m::pow(z_2_9620, 0.62) * r_6786);;
                        y_2_9625 = self.f_FY_961(k_6776, n_6778);;
                        self.f_pp_907_1((self.f_FX_960(k_6776, n_6778) + (m::cos(an_6785) * x_2_9623)), ((y_2_9625 + ((m::sin(an_6785) * x_2_9623) * 0.8)) + ((z_2_9620 * z_2_9620) * 11.0)), &(if (e_4_9629 < 1) { Arr::of(vec![255.0, 251.0, 232.0]) } else { c_6787.get((if (e_4_9629 < 4) { 0 } else { 1 })) }), (f_6788 * (1.0 - ((e_4_9629 as f64) * 0.1))));
                        e_4_9629 = e_4_9629 + 1;
                    }
                    i_3_9631 = i_3_9631 + 1;
                }
            }
            k_6776 = k_6776 + 1;
        }
    }

    fn f_pane_942(&self) -> Ta<u8> {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut x_6667: i64 = 0;
        let mut y_6668: i64 = 0;
        if !self.g_PANE_6319.get().some() {
            self.g_PANE_6319.set(Ta::<u8>::new(((128 * 64) as f64)));;
            y_6668 = 0;;
            'l1: while (y_6668 < 47) {
                x_6667 = 0.max(l_g_XA_6280.geti(y_6668));;
                'l2: while ((x_6667 < l_g_XB_6281.geti(y_6668)) && (x_6667 < 128)) {
                    self.g_PANE_6319.r().seti(((y_6668 * 128) + x_6667), 1);;
                    x_6667 = x_6667 + 1;
                }
                y_6668 = y_6668 + 1;
            }
        }
        return self.g_PANE_6319.get();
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
        let mut u_2_8306: f64 = f64::NAN;
        let mut u_4_8308: f64 = f64::NAN;
        let mut n_2_8310: i64 = 0;
        let mut n_3_8311: i64 = 0;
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
                n_2_8310 = 0;;
                'l3: while (n_2_8310 < 3) {
                    c_3880.set(((i_3881 * 3) + n_2_8310), (((vg(&self.g_RAMP_3706.at(0).at(i_3881), n_2_8310) * hw_3877[0]) + (vg(&self.g_RAMP_3706.at(1).at(i_3881), n_2_8310) * hw_3877[1])) + (vg(&self.g_RAMP_3706.at(2).at(i_3881), n_2_8310) * hw_3877[2])));;
                    n_2_8310 = n_2_8310 + 1;
                }
                if sky_3878.clone().some() {
                    a_3885 = sky_3878.get(0);;
                    b_3886 = sky_3878.get((sky_3878.len() - 1));;
                    f_3876.q_.r().set(0, c_3880.get((i_3881 * 3)));;
                    f_3876.q_.r().set(1, c_3880.get(((i_3881 * 3) + 1)));;
                    f_3876.q_.r().set(2, c_3880.get(((i_3881 * 3) + 2)));;
                    u_2_8306 = ((i_3881 as f64) / 7.0);;
                    g_3888 = (self.f_lum_601(&f_3876.q_.get()) / ((self.f_lum_601(&a_3885) * (1.0 - u_2_8306)) + (self.f_lum_601(&b_3886) * u_2_8306)));;
                    n_3_8311 = 0;;
                    'l4: while (n_3_8311 < 3) {
                        s_3887 = m::min(255.0, (((a_3885.get(n_3_8311) * (1.0 - u_2_8306)) + (b_3886.get(n_3_8311) * u_2_8306)) * g_3888));;
                        { let t0 = ((i_3881 * 3) + n_3_8311); let t1 = c_3880.get(t0); let t2 = (t1 + ((s_3887 - c_3880.get(((i_3881 * 3) + n_3_8311))) * f_3876.tint_.get())); c_3880.set(t0, t2);  };
                        n_3_8311 = n_3_8311 + 1;
                    }
                }
            }
            i_3881 = i_3881 + 1;
        }
        'l5: while (i_3881 < 11) {
            u_4_8308 = vg(&([0.5, 0.85, 1.0]), (i_3881 - 8));;
            c_3880.set((i_3881 * 3), (c_3880.get(21) + ((255.0 - c_3880.get(21)) * u_4_8308)));;
            c_3880.set(((i_3881 * 3) + 1), (c_3880.get(22) + ((251.0 - c_3880.get(22)) * u_4_8308)));;
            c_3880.set(((i_3881 * 3) + 2), (c_3880.get(23) + (((240.0 + (14.0 * hw_3877[2])) - c_3880.get(23)) * u_4_8308)));;
            i_3881 = i_3881 + 1;
        }
    }

    fn f_boil_600(&self, f_3842: &R<S16>, hw_3843: [f64; 3]) {
        let mut m_3844: R<S34> = <R<S34>>::u();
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
        let mut q_2_8293: f64 = f64::NAN;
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
                    q_2_8293 = (((j_3859 as f64) * s_3847) + (i_3858 as f64));;
                    a_3862 = ((A_3848.getf(q_2_8293) * (1.0 - u_3860)) * (1.0 - v_3861));;
                    b_3863 = ((A_3848.getf((q_2_8293 + 1.0)) * u_3860) * (1.0 - v_3861));;
                    c_3864 = ((A_3848.getf((q_2_8293 + s_3847)) * (1.0 - u_3860)) * v_3861);;
                    d_3865 = ((A_3848.getf(((q_2_8293 + s_3847) + 1.0)) * u_3860) * v_3861);;
                    e_3866 = (((a_3862 + b_3863) + c_3864) + d_3865);;
                    if (e_3866 < 0.05) {
                        m_3844.a_.r().setif(p_3854, 0);;
                        break 'c2;
                    }
                    m_3844.a_.r().setf(p_3854, (if (e_3866 > 0.72) { 1.0 } else { ((e_3866 - 0.05) * 1.49) }));;
                    m_3844.t_.r().setf(p_3854, (((((((H_3849.getf(q_2_8293) * a_3862) + (H_3849.getf((q_2_8293 + 1.0)) * b_3863)) + (H_3849.getf((q_2_8293 + s_3847)) * c_3864)) + (H_3849.getf(((q_2_8293 + s_3847) + 1.0)) * d_3865)) * hd_3873) + (((((U_3850.getf(q_2_8293) * a_3862) + (U_3850.getf((q_2_8293 + 1.0)) * b_3863)) + (U_3850.getf((q_2_8293 + s_3847)) * c_3864)) + (U_3850.getf(((q_2_8293 + s_3847) + 1.0)) * d_3865)) * hu_3872)) / e_3866));;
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

    fn f_rain_604(&self, f_3891: &R<S16>, buf_3892: &Ta<u8>, bw_3893: f64, bh_3894: f64, X_3895: i64, mask_3896: &Ta<u8>) {
        let mut m_3897: R<S34> = <R<S34>>::u();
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
                            if (((((((xs_3907 as f64) < f_3891.x0_.get()) || ((xs_3907 as f64) >= f_3891.x1_.get())) || ((y_3901 + (d_3906 as f64)) < f_3891.y0_.get())) || ((y_3901 + (d_3906 as f64)) >= f_3891.y1_.get())) || ((y_3901 + (d_3906 as f64)) >= bh_3894)) || (mask_3896.clone().some() && !(mask_3896.getif((((y_3901 + (d_3906 as f64)) * bw_3893) + (xs_3907 as f64))) != 0))) {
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

    fn f_forge_605(&self, f_3914: &R<S16>, X_3915: i64, bw_3916: f64, bh_3917: f64, mask_3918: &Ta<u8>) {
        let mut m_3919: R<S34> = <R<S34>>::u();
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
        let mut lean_2_8329: f64 = f64::NAN;
        let mut run_2_8330: i64 = 0;
        let mut x_3_8332: i64 = 0;
        let mut k_3_8334: i64 = 0;
        let mut k_4_8335: f64 = f64::NAN;
        let mut k_5_8336: i64 = 0;
        let mut k_6_8337: i64 = 0;
        let mut k_7_8338: i64 = 0;
        let mut y0_3_8340: f64 = f64::NAN;
        let mut g_3_8342: f64 = f64::NAN;
        let mut n_3_8344: f64 = f64::NAN;
        let mut y_3_8347: f64 = f64::NAN;
        let mut y_4_8348: i64 = 0;
        let mut v_3_8350: f64 = f64::NAN;
        let mut v_4_8351: f64 = f64::NAN;
        let mut xx_2_8352: f64 = f64::NAN;
        let mut d_2_8353: i64 = 0;
        let mut i_3_8355: i64 = 0;
        let mut bn_3_8357: i64 = 0;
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
                    if (!mask_3918.clone().some() || (((mask_3918.getif(((y_3924 * bw_3916) + (x_3923 as f64))) != 0) && (mask_3918.getif((((y_3924 * bw_3916) + (x_3923 as f64)) + 2.0)) != 0)) && (mask_3918.getif((((y_3924 * bw_3916) + (x_3923 as f64)) - 2.0)) != 0))) {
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
        x_3_8332 = best_3939;;
        k_3_8334 = (x_3_8332 - X_3915);;
        y0_3_8340 = (m_3919.Y_.get() + (m_3919.by_.r().geti(k_3_8334) as f64));;
        g_3_8342 = self.f_gnd_603(&f_3914, x_3_8332);;
        f_3914.bx_.set((x_3_8332 as f64));;
        f_3914.by_.set(y0_3_8340);;
        n_3_8344 = (g_3_8342 - y0_3_8340);;
        lean_2_8329 = ((self.f_R_607(sd_3920, &r_3931) - 0.5) * 0.7);;
        v_3_8350 = 0.0;;
        run_2_8330 = 0;;
        xx_3941 = (x_3_8332 as f64);;
        d_3928 = (if (self.f_R_607(sd_3920, &r_3931) < 0.5) { (-1) } else { 1 });;
        y_3_8347 = (y0_3_8340 - 3.0);;
        'l3: while (y_3_8347 < g_3_8342) {
            if ({ let o_ = run_2_8330; run_2_8330 = o_ - 1; o_ } <= 0) {
                d_3928 = (if (m::abs((xx_3941 - (x_3_8332 as f64))) > (3.0 + (n_3_8344 * 0.2))) { (if (xx_3941 > (x_3_8332 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3920, &r_3931) < 0.72) { (-d_3928) } else { d_3928 }) });;
                k_4_8335 = self.f_R_607(sd_3920, &r_3931);;
                v_3_8350 = (((d_3928 as f64) * (if (k_4_8335 < 0.3) { 0.2 } else { (if (k_4_8335 < 0.65) { 0.5 } else { (if (k_4_8335 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8329);;
                run_2_8330 = (if ((v_3_8350 * v_3_8350) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 3.6)))) });;
            }
            i_3921 = i64f(m::round(xx_3941));;
            xx_3941 = self.f_cl_590_3((xx_3941 + v_3_8350), (f_3914.x0_.get() + 1.0), (f_3914.x1_.get() - 2.0));;
            k_5_8336 = i64f(m::round(xx_3941));;
            self.f_put_606(i_3921, y_3_8347, (if (y_3_8347 < y0_3_8340) { (0.35 + (0.2 * ((y_3_8347 - y0_3_8340) + 3.0))) } else { 1.0 }), &f_3914);
            if ((k_5_8336 - i_3921).abs() > 1) {
                bn_3932 = (i_3921 + (if (k_5_8336 > i_3921) { 1 } else { (-1) }));;
                'l4: while (bn_3932 != k_5_8336) {
                    self.f_put_606(bn_3932, y_3_8347, (if (y_3_8347 < y0_3_8340) { 0.4 } else { 1.0 }), &f_3914);
                    bn_3932 = (bn_3932 + (if (k_5_8336 > i_3921) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3937.push([(i_3921 as f64), y_3_8347, v_3_8350]);
            y_3_8347 = y_3_8347 + 1.0;
        }
        bn_3_8357 = (if (n_3_8344 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3920, &r_3931) * 2.99)))) });;
        i_3_8355 = 0;;
        'l5: while (i_3_8355 < bn_3_8357) {
            'c5: {
                k_6_8337 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8355 as f64) + (self.f_R_607(sd_3920, &r_3931) * 0.8))) / (bn_3_8357 as f64))) * n_3_8344))));;
                if (k_6_8337 >= (S_3937.len() - 2)) {
                    break 'c5;
                }
                bx_3933 = S_3937.at(k_6_8337)[0];;
                by_3934 = S_3937.at(k_6_8337)[1];;
                d_2_8353 = (if ((i_3_8355 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3920, 3) < 0.5) {
                    d_2_8353 = (-d_2_8353);;
                }
                len_3935 = m::min(((g_3_8342 - 1.0) - by_3934), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3920, &r_3931))) * n_3_8344)))) as f64));;
                v_4_8351 = ((d_2_8353 as f64) * (0.8 + (self.f_R_607(sd_3920, &r_3931) * 0.7)));;
                xx_2_8352 = (bx_3933 + (d_2_8353 as f64));;
                y_4_8348 = 1;;
                'l6: while ((y_4_8348 as f64) <= len_3935) {
                    self.f_put_606(i64f(m::round(xx_2_8352)), (by_3934 + (y_4_8348 as f64)), (0.72 - ((0.5 * (y_4_8348 as f64)) / len_3935)), &f_3914);
                    k_7_8338 = i64f(m::round(xx_2_8352));;
                    xx_2_8352 = (xx_2_8352 + (v_4_8351 * (0.45 + (1.0 * self.f_R_607(sd_3920, &r_3931)))));;
                    if ((((i64f(m::round(xx_2_8352)) - k_7_8338)).abs() > 1) && ((y_4_8348 as f64) < len_3935)) {
                        self.f_put_606((k_7_8338 + d_2_8353), (by_3934 + (y_4_8348 as f64)), (0.66 - ((0.5 * (y_4_8348 as f64)) / len_3935)), &f_3914);
                    }
                    y_4_8348 = y_4_8348 + 1;
                }
            }
            i_3_8355 = i_3_8355 + 1;
        }
    }

    fn f_dot_609(&self, x_3968: i64, y_3969: i64, r_3970: f64, g_3971: f64, bl_3972: f64, a_3973: f64, f_3948: &R<S16>, bh_3951: f64, mask_3954: &Ta<u8>, bw_3950: f64, buf_3949: &Ta<u8>) {
        let mut j_7028: f64 = f64::NAN;
        if ((((((x_3968 as f64) < f_3948.x0_.get()) || ((x_3968 as f64) >= f_3948.x1_.get())) || ((y_3969 as f64) < f_3948.y0_.get())) || ((y_3969 as f64) >= bh_3951)) || (mask_3954.clone().some() && !(mask_3954.getif((((y_3969 as f64) * bw_3950) + (x_3968 as f64))) != 0))) {
            return;
        }
        j_7028 = ((((y_3969 as f64) * bw_3950) + (x_3968 as f64)) * 3.0);;
        { let t0 = j_7028; let t1 = buf_3949.getif(t0); let t2 = ((t1 as f64) + ((r_3970 - (buf_3949.getif(j_7028) as f64)) * a_3973)); buf_3949.setf(t0, t2);  };
        { let t3 = (j_7028 + 1.0); let t4 = buf_3949.getif(t3); let t5 = ((t4 as f64) + ((g_3971 - (buf_3949.getif((j_7028 + 1.0)) as f64)) * a_3973)); buf_3949.setf(t3, t5);  };
        { let t6 = (j_7028 + 2.0); let t7 = buf_3949.getif(t6); let t8 = ((t7 as f64) + ((bl_3972 - (buf_3949.getif((j_7028 + 2.0)) as f64)) * a_3973)); buf_3949.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3948: &R<S16>, buf_3949: &Ta<u8>, bw_3950: f64, bh_3951: f64, X_3952: i64, hw_3953: [f64; 3], mask_3954: &Ta<u8>) {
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
        let mut q_2_8365: f64 = f64::NAN;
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
                    q_2_8365 = self.f_cl_590_0(((b_3961 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3956, y_3957, (hr_3963 + ((255.0 - hr_3963) * q_2_8365)), ((hg_3964 as f64) + (((254 - hg_3964) as f64) * q_2_8365)), (hb_3965 + ((246.0 - hb_3965) * q_2_8365)), (core_3962 * a_3958), &f_3948, bh_3951, &mask_3954, bw_3950, &buf_3949);
                }
                i_3955 = i_3955 + 1;
            }
            k_3960 = k_3960 + 1;
        }
    }

    fn f_draw_610(&self, f_3974: &R<S16>, buf_3975: &Ta<u8>, bw_3976: f64, bh_3977: f64, hw_3978: [f64; 3], sky_3979: &Arr<Arr<f64>>, tones_3980: &Arr<Arr<f64>>, mask_3981: &Ta<u8>) {
        let mut m_3982: R<S34> = <R<S34>>::u();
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
        let mut E_4005: R<S35> = <R<S35>>::u();
        let mut L_4006: f64 = f64::NAN;
        let mut M_4007: f64 = f64::NAN;
        let mut R_4008: f64 = f64::NAN;
        let mut lv_4009: f64 = f64::NAN;
        let mut hz_4010: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8367: f64 = f64::NAN;
        let mut R_2_8368: f64 = f64::NAN;
        let mut x_3_8371: f64 = f64::NAN;
        let mut x_4_8372: f64 = f64::NAN;
        let mut v_3_8374: f64 = f64::NAN;
        let mut v_4_8375: f64 = f64::NAN;
        let mut v_5_8376: f64 = f64::NAN;
        let mut v_6_8377: f64 = f64::NAN;
        let mut v_7_8378: f64 = f64::NAN;
        let mut v_8_8379: f64 = f64::NAN;
        let mut y_3_8381: f64 = f64::NAN;
        let mut y_4_8382: f64 = f64::NAN;
        let mut E_2_8384: R<S35> = <R<S35>>::u();
        let mut q_2_8385: f64 = f64::NAN;
        let mut p_3_8387: f64 = f64::NAN;
        let mut j_3_8390: f64 = f64::NAN;
        let mut i_3_8394: f64 = f64::NAN;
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
            R_2_8368 = ((10.0 * m_3982.sy_.get()) + 1.5);;
            y_3989 = 0;;
            'l2: while ((y_3989 as f64) < h_3985) {
                v_3_8374 = ((((y_3989 as f64) + Y_3987) - f_3974.fy_.get()) / R_2_8368);;
                if (v_3_8374 > 0.0) {
                    v_3_8374 = (v_3_8374 * 1.15);;
                }
                m_3982.gy_.r().set(y_3989, m::exp(((-v_3_8374) * v_3_8374)));;
                y_3989 = y_3989 + 1;
            }
        } else {
            F_4002 = 0.0;;
        }
        xa_4000 = m::max((-L_4006), (f_3974.x0_.get() - (X_3986 as f64)));;
        xb_4001 = m::min((w_3984 + M_4007), (f_3974.x1_.get() - (X_3986 as f64)));;
        y_3_8381 = m::max(0.0, (f_3974.y0_.get() - Y_3987));;
        'l3: while (((y_3_8381 < h_3985) && ((y_3_8381 + Y_3987) < f_3974.y1_.get())) && ((y_3_8381 + Y_3987) < bh_3977)) {
            H_3999 = (if hz_4010.clone().some() { (f_3974.haze_.get() * self.f_cl_590_0(((y_3_8381 - (20.0 * m_3982.sy_.get())) / (14.0 * m_3982.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8371 = xa_4000;;
            'l4: while (x_3_8371 < xb_4001) {
                'c4: {
                    e_2_8367 = 0.0;;
                    if ((x_3_8371 < 0.0) || (x_3_8371 >= w_3984)) {
                        E_4005 = m_3982.en_.r().get((if (x_3_8371 < 0.0) { 0 } else { 1 }));;
                        q_3997 = (if (x_3_8371 < 0.0) { (((y_3_8381 * L_4006) - 1.0) - x_3_8371) } else { (((y_3_8381 * M_4007) + x_3_8371) - w_3984) });;
                        if (E_4005.k_.r().getf(q_3997) == 0.0) {
                            break 'c4;
                        }
                        p_3990 = (E_4005.p_.r().getif(q_3997) as f64);;
                        a_3991 = (m_3982.a_.r().getf(p_3990) * E_4005.k_.r().getf(q_3997));;
                        e_2_8367 = E_4005.m_.r().getf((if (x_3_8371 < 0.0) { (-1.0 - x_3_8371) } else { (x_3_8371 - w_3984) }));;
                    } else {
                        p_3990 = ((y_3_8381 * w_3984) + x_3_8371);;
                        a_3991 = m_3982.a_.r().getf(p_3990);;
                        if (Z_4004 > 0.0) {
                            a_3991 = (a_3991 * (1.0 - (Z_4004 * m_3982.F_.r().getf(p_3990))));;
                            if (x_3_8371 < 3.0) {
                                p_3990 = (p_3990 + (3.0 - x_3_8371));;
                            } else {
                                if (x_3_8371 > (w_3984 - 4.0)) {
                                    p_3990 = (p_3990 - ((x_3_8371 - w_3984) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3991 == 0.0) {
                        break 'c4;
                    }
                    j_3995 = ((((y_3_8381 + Y_3987) * bw_3976) + x_3_8371) + (X_3986 as f64));;
                    if (mask_3981.clone().some() && !(mask_3981.getif(j_3995) != 0)) {
                        break 'c4;
                    }
                    v_4_8375 = (m_3982.t_.r().getf(p_3990) * 7.4);;
                    if (e_2_8367 != 0.0) {
                        v_4_8375 = (v_4_8375 + ((E_4005.v_.r().getf(q_3997) - v_4_8375) * e_2_8367));;
                    }
                    g_3993 = 0.0;;
                    if (F_4002 > 0.0) {
                        g_3993 = (m_3982.gx_.r().getf((x_3_8371 + 50.0)) * m_3982.gy_.r().getf(y_3_8381));;
                        v_4_8375 = (v_4_8375 + ((F_4002 * ((g_3993 * (2.1 + (0.5 * v_4_8375))) + 0.45)) * (if tr(lv_4009) { 0.55 } else { 1.0 })));;
                        g_3993 = (g_3993 * (F_4002 * 0.35));;
                    }
                    if tr(lv_4009) {
                        if (a_3991 < 0.5) {
                            break 'c4;
                        }
                        a_3991 = 1.0;;
                        v_5_8376 = ((((i64f(m::floor(((v_4_8375 / 8.0) * lv_4009))) as f64) + 0.5) / lv_4009) * 7.99);;
                        if ((v_5_8376 > 7.99) && (F_4002 == 0.0)) {
                            v_5_8376 = 7.99;;
                        }
                        k_3996 = (v_5_8376 - ((i32f(v_5_8376) | i32i(0)) as f64));;
                        i_3994 = (i32f(v_5_8376) | i32i(0));;
                    } else {
                        i_3994 = (i32f(v_4_8375) | i32i(0));;
                        v_4_8375 = (v_4_8375 - (i_3994 as f64));;
                        k_3996 = (if (i_3994 > 6) { v_4_8375 } else { (if (v_4_8375 > 0.68) { ((v_4_8375 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8377 = (c_3983.getf(q_3997) + ((c_3983.getf((q_3997 + 3.0)) - c_3983.getf(q_3997)) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_6_8377 = (v_6_8377 + ((hz_4010.get(0) - v_6_8377) * n_3998));;
                    }
                    { let t0 = j_3995; let t1 = buf_3975.getif(t0); let t2 = ((t1 as f64) + ((v_6_8377 - (buf_3975.getif(j_3995) as f64)) * a_3991)); buf_3975.setf(t0, t2);  };
                    v_7_8378 = (c_3983.getf((q_3997 + 1.0)) + ((c_3983.getf((q_3997 + 4.0)) - c_3983.getf((q_3997 + 1.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_7_8378 = (v_7_8378 + ((hz_4010.get(1) - v_7_8378) * n_3998));;
                    }
                    { let t3 = (j_3995 + 1.0); let t4 = buf_3975.getif(t3); let t5 = ((t4 as f64) + ((v_7_8378 - (buf_3975.getif((j_3995 + 1.0)) as f64)) * a_3991)); buf_3975.setf(t3, t5);  };
                    v_8_8379 = (c_3983.getf((q_3997 + 2.0)) + ((c_3983.getf((q_3997 + 5.0)) - c_3983.getf((q_3997 + 2.0))) * k_3996));;
                    if (n_3998 > 0.0) {
                        v_8_8379 = (v_8_8379 + ((hz_4010.get(2) - v_8_8379) * n_3998));;
                    }
                    { let t6 = (j_3995 + 2.0); let t7 = buf_3975.getif(t6); let t8 = ((t7 as f64) + ((v_8_8379 - (buf_3975.getif((j_3995 + 2.0)) as f64)) * a_3991)); buf_3975.setf(t6, t8);  };
                }
                x_3_8371 = x_3_8371 + 1.0;
            }
            y_3_8381 = y_3_8381 + 1.0;
        }
        if ((m_3982.c_.get() == 2.0) && (Y_3987 > f_3974.y0_.get())) {
            y_4_8382 = f_3974.y0_.get();;
            'l5: while (y_4_8382 < Y_3987) {
                x_4_8372 = f_3974.x0_.get();;
                'l6: while (x_4_8372 < f_3974.x1_.get()) {
                    'c6: {
                        p_3_8387 = (x_4_8372 - (X_3986 as f64));;
                        if ((p_3_8387 < (-L_4006)) || (p_3_8387 >= (w_3984 + M_4007))) {
                            break 'c6;
                        }
                        if ((p_3_8387 < 0.0) || (p_3_8387 >= w_3984)) {
                            E_2_8384 = m_3982.en_.r().get((if (p_3_8387 < 0.0) { 0 } else { 1 }));;
                            q_2_8385 = (if (p_3_8387 < 0.0) { (-1.0 - p_3_8387) } else { (p_3_8387 - w_3984) });;
                            if ((E_2_8384.k_.r().getf(q_2_8385) * m_3982.a_.r().get(E_2_8384.p_.r().getif(q_2_8385))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3982.a_.r().getf(p_3_8387) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8390 = (((y_4_8382 * bw_3976) + x_4_8372) * 3.0);;
                        if (mask_3981.clone().some() && !(mask_3981.getif((j_3_8390 / 3.0)) != 0)) {
                            break 'c6;
                        }
                        i_3_8394 = (((Y_3987 * bw_3976) + x_4_8372) * 3.0);;
                        buf_3975.setif(j_3_8390, buf_3975.getif(i_3_8394));;
                        buf_3975.setif((j_3_8390 + 1.0), buf_3975.getif((i_3_8394 + 1.0)));;
                        buf_3975.setif((j_3_8390 + 2.0), buf_3975.getif((i_3_8394 + 2.0)));;
                    }
                    x_4_8372 = x_4_8372 + 1.0;
                }
                y_4_8382 = y_4_8382 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3708.getf(f_3974.bs_.get())) && (f_3974.ub_.get() < 0.3)) && !same(f_3974.bid_.get(), f_3974.nb_.get())) {
            self.f_forge_605(&f_3974, X_3986, bw_3976, bh_3977, &mask_3981);
        }
        if (f_3974.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3974, &buf_3975, bw_3976, bh_3977, X_3986, hw_3978, &mask_3981);
        }
    }

    fn f_lidBlit_935(&self, m_6621: &R<S13>, off_6622: f64, dy_6623: i64, c_6624: &Arr<Arr<f64>>, fx_6625: f64, fl_6626: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut f_6627: Ta<u8> = <Ta<u8>>::u();
        let mut x_6628: i64 = 0;
        let mut y_6629: i64 = 0;
        let mut u_6630: i64 = 0;
        let mut k_6631: i64 = 0;
        let mut j_6632: i64 = 0;
        let mut q_6633: f64 = f64::NAN;
        let mut z_6634: i64 = 0;
        let mut k_3_9560: Arr<f64> = <Arr<f64>>::u();
        f_6627 = self.g_fb_5.clone();
        x_6628 = 0;;
        'l1: while (x_6628 < 128) {
            u_6630 = (i32f(self.f_mod_904_1(((x_6628 as f64) + off_6622), 192)) | i32i(0));;
            q_6633 = (if (fl_6626 > 0.01) { (fl_6626 * m::max(0.0, (1.0 - (m::abs(((x_6628 as f64) - fx_6625)) / 34.0)))) } else { 0.0 });;
            y_6629 = 0;;
            'l2: while (y_6629 < 34) {
                'c2: {
                    z_6634 = (y_6629 + dy_6623);;
                    if ((((z_6634 < 0) || (z_6634 >= 47)) || (x_6628 < l_g_XA_6280.geti(z_6634))) || (x_6628 >= l_g_XB_6281.geti(z_6634))) {
                        break 'c2;
                    }
                    k_6631 = m_6621.lid_.r().geti(((y_6629 * 192) + u_6630));;
                    if !(k_6631 != 0) {
                        break 'c2;
                    }
                    k_3_9560 = c_6624.get(k_6631);;
                    j_6632 = (((z_6634 * 128) + x_6628) * 3);;
                    f_6627.set(j_6632, (k_3_9560.get(0) + ((236.0 - k_3_9560.get(0)) * q_6633)));;
                    f_6627.set((j_6632 + 1), (k_3_9560.get(1) + ((224.0 - k_3_9560.get(1)) * q_6633)));;
                    f_6627.set((j_6632 + 2), (k_3_9560.get(2) + ((255.0 - k_3_9560.get(2)) * q_6633)));;
                }
                y_6629 = y_6629 + 1;
            }
            x_6628 = x_6628 + 1;
        }
    }

    fn f_storm_950(&self, m_6714: &R<S13>) {
        let mut a_6715: f64 = f64::NAN;
        let mut d_6716: Arr<f64> = <Arr<f64>>::u();
        let mut K_6717: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        a_6715 = self.g_G_6285.r().g_.r().d[3].get();
        if (a_6715 < 0.03) {
            return;
        }
        d_6716 = self.f_mix_4(&self.g_G_6285.r().A0_.get(), &Arr::of(vec![12.0, 20.0, 48.0]), 0.18);
        K_6717 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), d_6716.clone(), self.f_mix_4(&d_6716, &self.g_G_6285.r().A1_.get(), 0.5), self.f_mix_4(&d_6716, &self.g_G_6285.r().A1_.get(), 0.9), self.f_mix_4(&self.g_G_6285.r().A1_.get(), &Arr::of(vec![144.0, 160.0, 192.0]), 0.22)]);
        self.f_lidBlit_935(&m_6714, (((-(self.g_ST_6286.r().sd_.get())) * 1.6) + 4000.0), i64f(m::round(((a_6715 - 1.0) * 36.0))), &K_6717, (self.g_G_6285.r().fx_.get() + 34.0), (self.g_G_6285.r().fl_.get() * 0.6));
    }

    fn f_lite_932_3(&self, cx_6584: f64, cy_6585: i64, rx_6586: i64, ry_6587: i64, g_6588: f64, r1_6589: f64, g1_6590: f64, b1_6591: i64, pane_6592: i64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut ya_6593: i64 = 0;
        let mut yb_6594: i64 = 0;
        let mut x_6595: i64 = 0;
        let mut xa_6596: i64 = 0;
        let mut xb_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut d_6599: f64 = f64::NAN;
        let mut v_6600: f64 = f64::NAN;
        let mut i_6601: i64 = 0;
        let mut f_6602: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9544: f64 = f64::NAN;
        if (g_6588 < 0.02) {
            return;
        }
        ya_6593 = 0.max((cy_6585 - ry_6587));
        yb_6594 = (if (pane_6592 != 0) { (47 - 1) } else { (64 - 1) }).min((cy_6585 + ry_6587));
        f_6602 = self.g_fb_5.clone();
        y_6598 = ya_6593;;
        'l1: while (y_6598 <= yb_6594) {
            v_6600 = (((y_6598 - cy_6585) as f64) / (ry_6587 as f64));;
            v_6600 = (v_6600 * v_6600);;
            xa_6596 = ((if (pane_6592 != 0) { l_g_XA_6280.geti(y_6598) } else { 0 }).max(0)).max(i64f(m::ceil((cx_6584 - (rx_6586 as f64)))));;
            xb_6597 = ((128 - 1).min((if (pane_6592 != 0) { (l_g_XB_6281.geti(y_6598) - 1) } else { 128 }))).min(i64f(m::floor((cx_6584 + (rx_6586 as f64)))));;
            x_6595 = xa_6596;; i_6601 = (((y_6598 * 128) + xa_6596) * 3);;
            'l2: while (x_6595 <= xb_6597) {
                'c2: {
                    d_6599 = (((x_6595 as f64) - cx_6584) / (rx_6586 as f64));;
                    d_2_9544 = ((1.0 - (d_6599 * d_6599)) - v_6600);;
                    if (d_2_9544 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9544 = (d_2_9544 * ((d_2_9544 * g_6588) * 255.0));;
                    f_6602.set(i_6601, m::min(255.0, ((f_6602.geti(i_6601) as f64) + (d_2_9544 * r1_6589))));;
                    f_6602.set((i_6601 + 1), m::min(255.0, ((f_6602.geti((i_6601 + 1)) as f64) + (d_2_9544 * g1_6590))));;
                    f_6602.set((i_6601 + 2), m::min(255.0, ((f_6602.geti((i_6601 + 2)) as f64) + (d_2_9544 * (b1_6591 as f64)))));;
                }
                x_6595 = x_6595 + 1; i_6601 = (i_6601 + 3);;
            }
            y_6598 = y_6598 + 1;
        }
    }

    fn f_T_937(&self, h_6646: &Arr<f64>) -> Arr<f64> {
        let mut z_6647: Arr<f64> = <Arr<f64>>::u();
        let mut v_6648: Arr<f64> = <Arr<f64>>::u();
        let mut l_6649: Arr<f64> = <Arr<f64>>::u();
        z_6647 = self.g_G_6285.r().mT_.r().get(ckey(&h_6646.clone().slice(f64::NAN, f64::NAN).arr3()));
        if z_6647.clone().some() {
            return z_6647.clone();
        }
        v_6648 = self.f_C_1(&h_6646);
        l_6649 = self.g_G_6285.r().lt_.get();
        return { let t0 = (self.g_G_6285.r().mT_.get()); let t1 = h_6646.clone(); let t2 = Arr::<f64>::of(vec![(255.min((i32f(((v_6648.get(0) * l_6649.get(0)) / 200.0)) | i32i(0))) as f64), (255.min((i32f(((v_6648.get(1) * l_6649.get(1)) / 200.0)) | i32i(0))) as f64), (255.min((i32f(((v_6648.get(2) * l_6649.get(2)) / 200.0)) | i32i(0))) as f64)]); t0.set(ckey(&t1.slice(f64::NAN, f64::NAN).arr3()), t2.clone()); t2 };
    }

    fn f_swallowAt_952(&self, i_6731: i64, t_6732: f64) -> [f64; 3] {
        let mut d_6733: f64 = f64::NAN;
        d_6733 = ((t_6732 * 0.4) + ((((i_6731 as f64) + ((self.f_hsh_901_0(((i_6731 as f64) * 3.7)) - 0.5) * 0.2)) * 6.283185307179586) / 5.0));
        return [(62.0 + (47.0 * m::sin(d_6733))), ((15.0 - (10.0 * m::cos(d_6733))) + (1.5 * m::sin((t_6732 * 0.3)))), m::cos(d_6733)];
    }

    fn f_pp_907_2(&self, x_6385: i64, y_6386: i64, c_6387: &Arr<f64>, a_6388: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut x_2_9407: i64 = 0;
        let mut y_2_9408: i64 = 0;
        x_2_9407 = self.f_fl__615((x_6385 as f64));;
        y_2_9408 = self.f_fl__615((y_6386 as f64));;
        if ((((y_2_9408 >= 0) && (y_2_9408 < 47)) && (x_2_9407 >= l_g_XA_6280.geti(y_2_9408))) && (x_2_9407 < l_g_XB_6281.geti(y_2_9408))) {
            self.f_px_616_1(x_2_9407, y_2_9408, &c_6387, a_6388);
        }
    }

    fn f_swallows_951(&self, a_6718: f64) {
        let mut i_6719: i64 = 0;
        let mut X_6722: i64 = 0;
        let mut Y_6723: i64 = 0;
        let mut d_6724: i64 = 0;
        let mut q_6725: f64 = f64::NAN;
        let mut v_6726: i64 = 0;
        let mut p_6727: [f64; 3] = <[f64; 3]>::u();
        let mut t_6728: f64 = f64::NAN;
        let mut c_6729: Arr<f64> = <Arr<f64>>::u();
        let mut up_6730: f64 = f64::NAN;
        if (a_6718 < 0.02) {
            return;
        }
        t_6728 = self.g_TT_6287.get();
        c_6729 = self.f_mix_4(&self.f_T_937(&Arr::of(vec![68.0, 60.0, 104.0])), &self.g_G_6285.r().A2_.get(), 0.1);
        up_6730 = (((1.0 - a_6718) * (1.0 - a_6718)) * 60.0);
        i_6719 = 0;;
        'l1: while (i_6719 < 5) {
            'c1: {
                p_6727 = self.f_swallowAt_952(i_6719, t_6728);;
                X_6722 = i64f(m::round(p_6727[0]));;
                Y_6723 = i64f(m::round((p_6727[1] - up_6730)));;
                d_6724 = (if (p_6727[2] > 0.0) { 1 } else { (-1) });;
                if (m::abs(p_6727[2]) < 0.2) {
                    self.f_pr_908_1((X_6722 - 1), Y_6723, 3, 1, &c_6729, f64::NAN);
                    self.f_pp_907_2((X_6722 - d_6724), (Y_6723 - 1), &c_6729, f64::NAN);
                    break 'c1;
                }
                q_6725 = (if (m::sin(((t_6728 * 1.1) + ((i_6719 as f64) * 2.1))) > 0.1) { 1.0 } else { m::sin(((t_6728 * 14.0) + ((i_6719 * 2) as f64))) });;
                v_6726 = (if (q_6725 > 0.3) { (-1) } else { (if (q_6725 < (-0.3)) { 1 } else { 0 }) });;
                self.f_pr_908_1((X_6722 - 2), Y_6723, 5, 1, &c_6729, f64::NAN);
                self.f_pp_907_2((X_6722 - (d_6724 * 3)), (Y_6723 - 1), &c_6729, f64::NAN);
                self.f_pp_907_2((X_6722 - (d_6724 * 3)), (Y_6723 + 1), &c_6729, f64::NAN);
                if (v_6726 != 0) {
                    self.f_pp_907_2((X_6722 + d_6724), (Y_6723 + v_6726), &c_6729, f64::NAN);
                    self.f_pp_907_2(X_6722, (Y_6723 + v_6726), &c_6729, f64::NAN);
                    self.f_pp_907_2(X_6722, (Y_6723 + (v_6726 * 2)), &c_6729, f64::NAN);
                    self.f_pp_907_2((X_6722 - d_6724), (Y_6723 + (v_6726 * 2)), &c_6729, f64::NAN);
                } else {
                    self.f_pp_907_2(X_6722, (Y_6723 - 1), &c_6729, f64::NAN);
                    self.f_pp_907_2((X_6722 + d_6724), (Y_6723 - 1), &c_6729, f64::NAN);
                }
            }
            i_6719 = i_6719 + 1;
        }
    }

    fn f_pigeons_953(&self, a_6734: f64) {
        let mut i_6735: i64 = 0;
        let mut x_6736: i64 = 0;
        let mut y_6737: i64 = 0;
        let mut d_6738: f64 = f64::NAN;
        let mut q_6739: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6740: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6741: Arr<f64> = <Arr<f64>>::u();
        let mut t_6742: f64 = f64::NAN;
        let mut up_6743: f64 = f64::NAN;
        let mut X_6744: f64 = f64::NAN;
        let mut Y_6745: f64 = f64::NAN;
        if (a_6734 < 0.02) {
            return;
        }
        c1_6740 = self.f_T_937(&Arr::of(vec![248.0, 248.0, 255.0]));
        c2_6741 = self.f_mix_4(&self.f_T_937(&Arr::of(vec![104.0, 111.0, 152.0])), &self.g_G_6285.r().A2_.get(), 0.1);
        t_6742 = self.g_TT_6287.get();
        up_6743 = (((1.0 - a_6734) * (1.0 - a_6734)) * 50.0);
        X_6744 = (46.0 + (32.0 * m::sin((t_6742 * 0.42))));
        Y_6745 = (9.0 - (5.0 * m::cos((t_6742 * 0.42))));
        i_6735 = 0;;
        'l1: while (i_6735 < 9) {
            d_6738 = ((t_6742 * 0.42) - ((i_6735 as f64) * 0.09));;
            x_6736 = i64f(m::round((X_6744 + self.g_FLO_6332.at(i_6735)[0])));;
            y_6737 = i64f(m::round(((Y_6745 + self.g_FLO_6332.at(i_6735)[1]) - up_6743)));;
            q_6739 = (if (m::cos((d_6738 + 0.6)) > 0.0) { c1_6740.clone() } else { c2_6741.clone() });;
            self.f_pr_908_1(x_6736, y_6737, 3, 1, &q_6739, f64::NAN);
            if (m::sin(((t_6742 * 12.0) + ((i_6735 as f64) * 2.3))) > 0.0) {
                self.f_pp_907_2((x_6736 + 1), (y_6737 - 1), &q_6739, f64::NAN);
            } else {
                self.f_pp_907_2((x_6736 + 1), (y_6737 + 1), &q_6739, f64::NAN);
            }
            i_6735 = i_6735 + 1;
        }
    }

    fn f_geese_954(&self, a_6746: f64) {
        let mut i_6747: i64 = 0;
        let mut j_6748: i64 = 0;
        let mut x_6749: i64 = 0;
        let mut y_6750: i64 = 0;
        let mut q_6751: f64 = f64::NAN;
        let mut X_6752: i64 = 0;
        let mut c_6753: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9609: i64 = 0;
        if (a_6746 < 0.02) {
            return;
        }
        X_6752 = i64f(m::round((146.0 - self.f_mod_904_1(((self.g_TT_6287.get() * 5.4) + 36.0), 190))));
        c_6753 = self.f_mix_4(&self.f_T_937(&Arr::of(vec![80.0, 64.0, 108.0])), &self.g_G_6285.r().A2_.get(), 0.05);
        i_6747 = 0;;
        'l1: while (i_6747 < 7) {
            j_6748 = (if (i_6747 < 4) { i_6747 } else { (i_6747 - 3) });;
            x_6749 = (X_6752 + (j_6748 * 8));;
            y_6750 = i64f(m::round(((12.0 + (if (i_6747 < 4) { ((j_6748 as f64) * 3.6) } else { (((-j_6748) as f64) * 3.6) })) - (((1.0 - a_6746) * (1.0 - a_6746)) * 40.0))));;
            q_6751 = m::sin(((self.g_TT_6287.get() * 7.0) + ((i_6747 as f64) * 1.3)));;
            q_2_9609 = (if (q_6751 > 0.3) { (-1) } else { (if (q_6751 < (-0.3)) { 1 } else { 0 }) });;
            self.f_pr_908_1((x_6749 - 2), y_6750, 5, 1, &c_6753, f64::NAN);
            if (q_2_9609 != 0) {
                self.f_pr_908_1(x_6749, (y_6750 + q_2_9609), 2, 1, &c_6753, f64::NAN);
            }
            i_6747 = i_6747 + 1;
        }
    }

    fn f_scl_5(&self, c_327: &Arr<f64>, k_328: f64) -> Arr<f64> {
        let mut c_2_7064: Arr<f64> = <Arr<f64>>::u();
        c_2_7064 = self.f_C_1(&c_327);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_1(i64f(m::round((c_2_7064.get(0) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7064.get(1) * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_7064.get(2) * k_328))), 0, 255) as f64)]);
    }

    fn f_lite_932_4(&self, cx_6584: i64, cy_6585: i64, rx_6586: i64, ry_6587: i64, g_6588: f64, r1_6589: i64, g1_6590: f64, b1_6591: f64, pane_6592: i64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut ya_6593: i64 = 0;
        let mut yb_6594: i64 = 0;
        let mut x_6595: i64 = 0;
        let mut xa_6596: i64 = 0;
        let mut xb_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut d_6599: f64 = f64::NAN;
        let mut v_6600: f64 = f64::NAN;
        let mut i_6601: i64 = 0;
        let mut f_6602: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9544: f64 = f64::NAN;
        if (g_6588 < 0.02) {
            return;
        }
        ya_6593 = 0.max((cy_6585 - ry_6587));
        yb_6594 = (if (pane_6592 != 0) { (47 - 1) } else { (64 - 1) }).min((cy_6585 + ry_6587));
        f_6602 = self.g_fb_5.clone();
        y_6598 = ya_6593;;
        'l1: while (y_6598 <= yb_6594) {
            v_6600 = (((y_6598 - cy_6585) as f64) / (ry_6587 as f64));;
            v_6600 = (v_6600 * v_6600);;
            xa_6596 = ((if (pane_6592 != 0) { l_g_XA_6280.geti(y_6598) } else { 0 }).max(0)).max((cx_6584 - rx_6586));;
            xb_6597 = ((128 - 1).min((if (pane_6592 != 0) { (l_g_XB_6281.geti(y_6598) - 1) } else { 128 }))).min((cx_6584 + rx_6586));;
            x_6595 = xa_6596;; i_6601 = (((y_6598 * 128) + xa_6596) * 3);;
            'l2: while (x_6595 <= xb_6597) {
                'c2: {
                    d_6599 = (((x_6595 - cx_6584) as f64) / (rx_6586 as f64));;
                    d_2_9544 = ((1.0 - (d_6599 * d_6599)) - v_6600);;
                    if (d_2_9544 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9544 = (d_2_9544 * ((d_2_9544 * g_6588) * 255.0));;
                    f_6602.set(i_6601, m::min(255.0, ((f_6602.geti(i_6601) as f64) + (d_2_9544 * (r1_6589 as f64)))));;
                    f_6602.set((i_6601 + 1), m::min(255.0, ((f_6602.geti((i_6601 + 1)) as f64) + (d_2_9544 * g1_6590))));;
                    f_6602.set((i_6601 + 2), m::min(255.0, ((f_6602.geti((i_6601 + 2)) as f64) + (d_2_9544 * b1_6591))));;
                }
                x_6595 = x_6595 + 1; i_6601 = (i_6601 + 3);;
            }
            y_6598 = y_6598 + 1;
        }
    }

    fn f_balloon_955(&self, X_6754: f64, Y_6755: f64, c1_6756: &Arr<f64>, c2_6757: &Arr<f64>, sm_6758: i64, n_6759: i64) {
        let mut i_6760: i64 = 0;
        let mut j_6761: i64 = 0;
        let mut r_6762: Sym = Sym(0);
        let mut b_6763: f64 = f64::NAN;
        let mut P_6764: R<S38> = <R<S38>>::u();
        let mut X_2_9611: i64 = 0;
        let mut Y_2_9612: i64 = 0;
        let mut i_3_9614: i64 = 0;
        b_6763 = 0.0;
        if (Y_6755 < -16.0) {
            return;
        }
        if (self.g_G_6285.r().du_.get() > 0.1) {
            b_6763 = (self.g_G_6285.r().du_.get() * m::sq((0.5 + (0.5 * m::sin(((self.g_TT_6287.get() * 0.8) + ((n_6759 * 2) as f64)))))));;
        }
        P_6764 = { let t0: Arr<f64> = self.f_mix_4(&self.f_mix_4(&self.f_T_937(&c1_6756), &self.g_G_6285.r().A2_.get(), (0.12 + ((sm_6758 as f64) * 0.2))), &Arr::of(vec![255.0, 192.0, 96.0]), (b_6763 * 0.6)); let t1: Arr<f64> = self.f_mix_4(&self.f_mix_4(&self.f_T_937(&c2_6757), &self.g_G_6285.r().A2_.get(), (0.1 + ((sm_6758 as f64) * 0.2))), &Arr::of(vec![255.0, 232.0, 160.0]), (b_6763 * 0.7)); R::new(S38 { d: [JC::new(t0), JC::new(t1)], x: Default::default() }) };;
        X_2_9611 = i64f(m::round(X_6754));;
        Y_2_9612 = i64f(m::round(Y_6755));;
        if (sm_6758 != 0) {
            (Arr::<Sym>::of(vec![Sym(149), Sym(150), Sym(150), Sym(149), Sym(151)])).for_each(|b0_: Sym, b1_: i64| { let mut r_6765: Sym = b0_; let mut j_6766: i64 = b1_;         i_6760 = 0;;
        'l1: while (i_6760 < 5) {
            if (P_6764.dg(self.st.char_at(r_6765, (i_6760 as f64)))).some() {
                self.f_pp_907_2((X_2_9611 + i_6760), (Y_2_9612 + j_6766), &P_6764.dg(self.st.char_at(r_6765, (i_6760 as f64))), f64::NAN);
            }
            i_6760 = i_6760 + 1;
        }
 });
            self.f_pr_908_1((X_2_9611 + 2), (Y_2_9612 + 6), 1, 1, &self.f_T_937(&Arr::of(vec![124.0, 80.0, 104.0])), f64::NAN);
            return;
        }
        j_6761 = 0;;
        'l2: while (j_6761 < 10) {
            i_3_9614 = 0;;
            'l3: while (i_3_9614 < 9) {
                r_6762 = self.st.char_at(self.g_BLP_6335.get(j_6761), (i_3_9614 as f64));;
                if (r_6762 != Sym(48)) {
                    self.f_pp_907_2((X_2_9611 + i_3_9614), (Y_2_9612 + j_6761), &(if (i_3_9614 > 6) { self.f_scl_5(&P_6764.dg(r_6762), 0.84) } else { P_6764.dg(r_6762) }), f64::NAN);
                }
                i_3_9614 = i_3_9614 + 1;
            }
            j_6761 = j_6761 + 1;
        }
        self.f_pp_907_2((X_2_9611 + 3), (Y_2_9612 + 10), &self.f_T_937(&Arr::of(vec![124.0, 80.0, 104.0])), f64::NAN);
        self.f_pp_907_2((X_2_9611 + 5), (Y_2_9612 + 10), &self.f_T_937(&Arr::of(vec![124.0, 80.0, 104.0])), f64::NAN);
        self.f_pr_908_1((X_2_9611 + 3), (Y_2_9612 + 11), 3, 2, &self.f_T_937(&Arr::of(vec![168.0, 100.0, 112.0])), f64::NAN);
        if (b_6763 > 0.05) {
            self.f_lite_932_4((X_2_9611 + 4), (Y_2_9612 + 6), 9, 9, (b_6763 * 0.45), 1, 0.7, 0.3, 1);
        }
    }

    fn f_balloons_957(&self, a_6767: f64) {
        let mut u_6768: f64 = f64::NAN;
        if (a_6767 < 0.02) {
            return;
        }
        u_6768 = (((1.0 - a_6767) * (1.0 - a_6767)) * 50.0);
        self.f_balloon_955((self.f_mod_904_1(((self.g_TT_6287.get() * 1.9) + 52.0), 156) - 16.0), ((8.0 + (3.0 * m::sin((self.g_TT_6287.get() * 0.13)))) - u_6768), &Arr::of(vec![240.0, 96.0, 88.0]), &Arr::of(vec![255.0, 240.0, 200.0]), 0, 0);
        self.f_balloon_955((self.f_mod_904_1(((self.g_TT_6287.get() * 1.3) + 104.0), 150) - 12.0), ((19.0 + (2.0 * m::sin(((self.g_TT_6287.get() * 0.11) + 2.0)))) - u_6768), &Arr::of(vec![136.0, 104.0, 216.0]), &Arr::of(vec![248.0, 200.0, 104.0]), 1, 1);
    }

    fn f_TW_939(&self, h_6655: &Arr<f64>, z_6656: f64) -> Arr<f64> {
        return self.f_mix_4(&self.f_T_937(&h_6655), &self.g_G_6285.r().A2_.get(), self.f_clamp_2_0((z_6656 + (self.g_G_6285.r().g_.r().d[7].get() * 0.3)), 0, 1));
    }

    fn f_townBlit_924(&self, m_6483: &R<S13>, K_6484: &Arr<Arr<f64>>, sh_6485: &Ta<f32>) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut f_6486: Ta<u8> = <Ta<u8>>::u();
        let mut T_6487: Ta<u8> = <Ta<u8>>::u();
        let mut y_6488: i64 = 0;
        let mut x_6489: i64 = 0;
        let mut i_6490: i64 = 0;
        let mut j_6491: i64 = 0;
        let mut c_6492: Arr<f64> = <Arr<f64>>::u();
        let mut k_6493: i64 = 0;
        let mut s_6494: f64 = f64::NAN;
        f_6486 = self.g_fb_5.clone();
        T_6487 = m_6483.tw_.get();
        y_6488 = 11;;
        'l1: while (y_6488 < 47) {
            x_6489 = (if (l_g_XA_6280.geti(y_6488) < 0) { 0 } else { l_g_XA_6280.geti(y_6488) });;
            'l2: while ((x_6489 < l_g_XB_6281.geti(y_6488)) && (x_6489 < 128)) {
                'c2: {
                    i_6490 = ((y_6488 * 128) + x_6489);;
                    k_6493 = T_6487.geti(i_6490);;
                    if !(k_6493 != 0) {
                        break 'c2;
                    }
                    c_6492 = K_6484.get(k_6493);;
                    s_6494 = sh_6485.get(x_6489);;
                    j_6491 = (i_6490 * 3);;
                    f_6486.set(j_6491, (c_6492.get(0) * s_6494));;
                    f_6486.set((j_6491 + 1), (c_6492.get(1) * s_6494));;
                    f_6486.set((j_6491 + 2), (c_6492.get(2) * s_6494));;
                }
                x_6489 = x_6489 + 1;
            }
            y_6488 = y_6488 + 1;
        }
    }

    fn f_pr_908_2(&self, x_6389: f64, y_6390: i64, w_6391: i64, h_6392: i64, c_6393: &Arr<f64>, a_6394: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut j_6395: i64 = 0;
        let mut z_6396: i64 = 0;
        let mut xa_6397: i64 = 0;
        let mut xb_6398: i64 = 0;
        let mut x_2_9409: i64 = 0;
        let mut y_2_9410: i64 = 0;
        x_2_9409 = i64f(m::round(x_6389));;
        y_2_9410 = y_6390;;
        j_6395 = 0;
        'l1: while (j_6395 < h_6392) {
            'c1: {
                z_6396 = (y_2_9410 + j_6395);
                if ((z_6396 < 0) || (z_6396 >= 47)) {
                    break 'c1;
                }
                xa_6397 = x_2_9409.max(l_g_XA_6280.geti(z_6396));
                xb_6398 = (x_2_9409 + w_6391).min(l_g_XB_6281.geti(z_6396));
                if (xb_6398 > xa_6397) {
                    self.f_rect_617((xa_6397 as f64), (z_6396 as f64), ((xb_6398 - xa_6397) as f64), 1.0, &c_6393, a_6394);
                }
            }
            j_6395 = j_6395 + 1;
        }
    }

    fn f_pp_907_3(&self, x_6385: f64, y_6386: i64, c_6387: &Arr<f64>, a_6388: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut x_2_9407: i64 = 0;
        let mut y_2_9408: i64 = 0;
        x_2_9407 = self.f_fl__615(x_6385);;
        y_2_9408 = self.f_fl__615((y_6386 as f64));;
        if ((((y_2_9408 >= 0) && (y_2_9408 < 47)) && (x_2_9407 >= l_g_XA_6280.geti(y_2_9408))) && (x_2_9407 < l_g_XB_6281.geti(y_2_9408))) {
            self.f_px_616_1(x_2_9407, y_2_9408, &c_6387, a_6388);
        }
    }

    fn f_city_962(&self, m_6793: &R<S13>) {
        let mut g_6794: R<S15> = <R<S15>>::u();
        let mut s_6795: f64 = f64::NAN;
        let mut wh_6796: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6797: Arr<f64> = <Arr<f64>>::u();
        let mut i_6798: i64 = 0;
        let mut x_6799: f64 = f64::NAN;
        let mut y_6800: i64 = 0;
        let mut q_6801: f64 = f64::NAN;
        let mut z_6802: f64 = f64::NAN;
        let mut lu_6803: f64 = f64::NAN;
        let mut au_6804: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6805: f64 = f64::NAN;
        let mut K_6806: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_2_9635: f64 = f64::NAN;
        let mut i_3_9637: i64 = 0;
        let mut i_4_9638: i64 = 0;
        let mut x_3_9641: f64 = f64::NAN;
        g_6794 = self.g_G_6285.r().g_.get();
        s_6795 = self.f_clamp_2_0(((g_6794.d[5].get() * 1.25) - 0.2), 0, 1);
        wh_6796 = self.f_mix_4(&self.f_T_937(&Arr::of(vec![255.0, 255.0, 255.0])), &self.g_G_6285.r().A2_.get(), 0.12);
        w2_6797 = self.f_mix_4(&self.f_T_937(&Arr::of(vec![220.0, 228.0, 250.0])), &self.g_G_6285.r().A2_.get(), 0.15);
        lu_6803 = ((self.g_G_6285.r().du_.get() * g_6794.d[2].get()) * 0.6);
        au_6804 = self.f_mix_4(&self.g_G_6285.r().A2_.get(), &Arr::of(vec![255.0, 180.0, 104.0]), 0.5);
        wt_6805 = (g_6794.d[6].get() * 0.12);
        K_6806 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_mix_4(&self.f_TW_939(&Arr::of(vec![124.0, 164.0, 176.0]), 0.42), &w2_6797, (s_6795 * 0.6)), self.f_TW_939(&Arr::of(vec![212.0, 176.0, 176.0]), 0.36), self.f_mix_4(&self.f_TW_939(&Arr::of(vec![196.0, 128.0, 140.0]), 0.32), &wh_6796, (s_6795 * 0.85)), self.f_mix_4(&self.f_mix_4(&self.g_G_6285.r().A1_.get(), &self.g_G_6285.r().A2_.get(), 0.55), &Arr::of(vec![76.0, 144.0, 192.0]), (0.25 * (1.0 - self.g_G_6285.r().du_.get()))), self.f_TW_939(&Arr::of(vec![168.0, 144.0, 168.0]), 0.2), self.f_TW_939(&Arr::of(vec![240.0, 208.0, 188.0]), 0.12), self.f_TW_939(&Arr::of(vec![232.0, 188.0, 180.0]), 0.12), self.f_TW_939(&Arr::of(vec![164.0, 132.0, 156.0]), 0.12), self.f_TW_939(&Arr::of(vec![240.0, 220.0, 200.0]), 0.12), self.f_TW_939(&Arr::of(vec![255.0, 240.0, 220.0]), 0.1), self.f_TW_939(&Arr::of(vec![144.0, 164.0, 208.0]), 0.1), self.f_TW_939(&Arr::of(vec![96.0, 116.0, 172.0]), 0.1), self.f_mix_4(&self.f_TW_939(&Arr::of(vec![200.0, 100.0, 92.0]), 0.1), &wh_6796, (s_6795 * 0.8)), self.f_mix_4(&self.f_TW_939(&Arr::of(vec![236.0, 148.0, 120.0]), 0.1), &wh_6796, s_6795), self.f_mix_4(&self.f_TW_939(&Arr::of(vec![100.0, 184.0, 164.0]), 0.1), &wh_6796, (s_6795 * 0.4)), self.f_mix_4(&self.f_TW_939(&Arr::of(vec![72.0, 148.0, 140.0]), 0.1), &w2_6797, (s_6795 * 0.3)), self.f_mix_4(&self.f_TW_939(&Arr::of(vec![152.0, 220.0, 192.0]), 0.1), &wh_6796, (s_6795 * 0.9)), self.f_TW_939(&Arr::of(vec![255.0, 216.0, 112.0]), 0.0), self.f_mix_4(&self.f_TW_939(&Arr::of(vec![180.0, 92.0, 100.0]), 0.0), &w2_6797, (s_6795 * 0.95)), self.f_mix_4(&self.f_TW_939(&Arr::of(vec![124.0, 100.0, 148.0]), 0.0), &w2_6797, (s_6795 * 0.92)), self.f_mix_4(&self.f_TW_939(&Arr::of(vec![240.0, 164.0, 136.0]), 0.0), &wh_6796, s_6795), self.f_TW_939(&Arr::of(vec![164.0, 88.0, 104.0]), 0.0), self.f_mix_4(&self.f_TW_939(&Arr::of(vec![220.0, 140.0, 128.0]), 0.0), &wh_6796, s_6795)]);
        if (lu_6803 > 0.02) {
            {  let t0 = self.f_mix_4(&K_6806.get(9), &au_6804, (lu_6803 * 0.7)); K_6806.set(9, t0); };
            {  let t1 = self.f_mix_4(&K_6806.get(10), &Arr::of(vec![255.0, 216.0, 144.0]), lu_6803); K_6806.set(10, t1); };
            {  let t2 = self.f_mix_4(&K_6806.get(11), &au_6804, (lu_6803 * 0.8)); K_6806.set(11, t2); };
            {  let t3 = self.f_mix_4(&K_6806.get(14), &Arr::of(vec![255.0, 192.0, 112.0]), lu_6803); K_6806.set(14, t3); };
            {  let t4 = self.f_mix_4(&K_6806.get(21), &Arr::of(vec![255.0, 200.0, 120.0]), lu_6803); K_6806.set(21, t4); };
            {  let t5 = self.f_mix_4(&K_6806.get(16), &Arr::of(vec![255.0, 208.0, 136.0]), (lu_6803 * 0.9)); K_6806.set(16, t5); };
            {  let t6 = self.f_mix_4(&K_6806.get(23), &Arr::of(vec![255.0, 200.0, 120.0]), lu_6803); K_6806.set(23, t6); };
        }
        q_6801 = self.f_clamp_2_0(((g_6794.d[3].get() * 0.95) + (self.g_ST_6286.r().aD_.get() * 0.6)), 0, 1);;
        if (q_6801 > 0.02) {
            {  let t7 = self.f_mix_4(&K_6806.get(11), &self.f_mix_4(&self.g_G_6285.r().A1_.get(), &Arr::of(vec![228.0, 236.0, 255.0]), 0.5), q_6801); K_6806.set(11, t7); };
            {  let t8 = self.f_mix_4(&K_6806.get(12), &self.f_mix_4(&self.g_G_6285.r().A1_.get(), &Arr::of(vec![228.0, 236.0, 255.0]), 0.24), q_6801); K_6806.set(12, t8); };
        }
        if (wt_6805 > 0.01) {
            {  let t9 = self.f_scl_5(&K_6806.get(19), (1.0 - wt_6805)); K_6806.set(19, t9); };
            {  let t10 = self.f_scl_5(&K_6806.get(20), (1.0 - wt_6805)); K_6806.set(20, t10); };
        }
        self.f_townBlit_924(&m_6793, &K_6806, &self.g_G_6285.r().sh_.get());
        q_2_9635 = (g_6794.d[2].get() * (((self.g_G_6285.r().du_.get() * 1.0) + (self.g_G_6285.r().ni_.get() * 0.25)) + (self.g_G_6285.r().dy_.get() * 0.35)));;
        y_6800 = 38;;
        'l1: while (y_6800 < 43) {
            i_6798 = 0;;
            'l2: while (i_6798 < 4) {
                z_6802 = m::sin((((self.g_TT_6287.get() * 1.3) + ((y_6800 as f64) * 2.3)) + ((i_6798 as f64) * 1.9)));;
                if (z_6802 > 0.0) {
                    x_6799 = ((((if (self.g_G_6285.r().du_.get() > 0.4) { 34 } else { (12 + (i_6798 * 7)) }) as f64) + (m::sin((((i_6798 as f64) * 3.1) + (y_6800 as f64))) * 5.0)) + (z_6802 * 2.0));;
                    if ((((x_6799 > 10.0) && (x_6799 < 40.0)) && (m_6793.tw_.r().geti(((y_6800 * 128) + i64f(m::round(x_6799)))) == 4)) && (m_6793.tw_.r().geti((((y_6800 * 128) + i64f(m::round(x_6799))) + 2)) == 4)) {
                        self.f_pr_908_2(x_6799, y_6800, 3, 1, &self.f_mix_4(&self.g_G_6285.r().A2_.get(), &Arr::of(vec![255.0, 244.0, 200.0]), 0.6), m::max(q_2_9635, 0.16));
                    }
                }
                i_6798 = i_6798 + 1;
            }
            y_6800 = y_6800 + 1;
        }
        x_3_9641 = (50.0 - self.f_mod_904_1(((self.g_TT_6287.get() * 1.15) + 20.0), 48));;
        if (self.g_G_6285.r().g_.r().d[7].get() < 0.6) {
            i_3_9637 = 0;;
            'l3: while (i_3_9637 < 6) {
                if ((x_3_9641 + (i_3_9637 as f64)) < 37.0) {
                    self.f_pp_907_3((x_3_9641 + (i_3_9637 as f64)), 41, &self.f_T_937(&Arr::of(vec![92.0, 80.0, 124.0])), f64::NAN);
                    if ((i_3_9637 > 0) && (i_3_9637 < 5)) {
                        self.f_pp_907_3((x_3_9641 + (i_3_9637 as f64)), 40, &self.f_mix_4(&self.f_T_937(&Arr::of(vec![255.0, 244.0, 232.0])), &Arr::of(vec![255.0, 216.0, 120.0]), self.g_G_6285.r().on_.get()), f64::NAN);
                    }
                }
                i_3_9637 = i_3_9637 + 1;
            }
            i_4_9638 = 7;;
            'l4: while (i_4_9638 < 12) {
                if ((x_3_9641 + (i_4_9638 as f64)) < 37.0) {
                    self.f_pp_907_3((x_3_9641 + (i_4_9638 as f64)), 41, &self.f_mix_4(&self.g_G_6285.r().A2_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), 0.6);
                }
                i_4_9638 = (i_4_9638 + 2);;
            }
        }
    }

    fn f_pr_908_3(&self, x_6389: f64, y_6390: f64, w_6391: f64, h_6392: f64, c_6393: &Arr<f64>, a_6394: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut j_6395: i64 = 0;
        let mut z_6396: i64 = 0;
        let mut xa_6397: i64 = 0;
        let mut xb_6398: f64 = f64::NAN;
        let mut x_2_9409: i64 = 0;
        let mut y_2_9410: i64 = 0;
        x_2_9409 = i64f(m::round(x_6389));;
        y_2_9410 = i64f(m::round(y_6390));;
        j_6395 = 0;
        'l1: while ((j_6395 as f64) < h_6392) {
            'c1: {
                z_6396 = (y_2_9410 + j_6395);
                if ((z_6396 < 0) || (z_6396 >= 47)) {
                    break 'c1;
                }
                xa_6397 = x_2_9409.max(l_g_XA_6280.geti(z_6396));
                xb_6398 = m::min(((x_2_9409 as f64) + w_6391), (l_g_XB_6281.geti(z_6396) as f64));
                if (xb_6398 > (xa_6397 as f64)) {
                    self.f_rect_617((xa_6397 as f64), (z_6396 as f64), (xb_6398 - (xa_6397 as f64)), 1.0, &c_6393, a_6394);
                }
            }
            j_6395 = j_6395 + 1;
        }
    }

    fn f_windows_963(&self, m_6807: &R<S13>) {
        let mut i_6808: i64 = 0;
        let mut z_6809: Arr<f64> = <Arr<f64>>::u();
        let mut a_6810: f64 = f64::NAN;
        let mut q_6811: f64 = f64::NAN;
        let mut c_6812: Arr<f64> = <Arr<f64>>::u();
        let mut n_6813: i64 = 0;
        let mut q_2_9643: f64 = f64::NAN;
        if (self.g_G_6285.r().on_.get() < 0.01) {
            return;
        }
        c_6812 = self.f_mix_4(&self.g_G_6285.r().A2_.get(), &Arr::of(vec![255.0, 216.0, 112.0]), 0.86);;
        i_6808 = 0;;
        'l1: while (i_6808 < m_6807.lw_.r().len()) {
            z_6809 = m_6807.lw_.r().get(i_6808);;
            q_6811 = z_6809.get(4);;
            n_6813 = i64f(m::floor(((self.g_TT_6287.get() / 23.0) + z_6809.get(5))));;
            a_6810 = (self.f_clamp_2_0((((self.g_G_6285.r().on_.get() * 1.25) - q_6811) * 6.0), 0, 1) * ((if (self.f_hsh_901_0((((n_6813 as f64) * 3.1) + (i_6808 as f64))) > 0.2) { 1 } else { 0 }) as f64));;
            q_2_9643 = self.g_ST_6286.r().wn_.r().get(i_6808);;
            if q_2_9643.is_nan() {
                q_2_9643 = (a_6810 + 1e-9);;
            }
            q_2_9643 = (q_2_9643 + ((a_6810 - q_2_9643) * (1.0 - m::exp(((-self.g_DT_6288.get()) * 2.0)))));;
            self.g_ST_6286.r().wn_.r().set(i_6808, q_2_9643);;
            if (q_2_9643 > 0.03) {
                self.f_pr_908_3(z_6809.get(0), z_6809.get(1), z_6809.get(2), z_6809.get(3), &c_6812, q_2_9643);
            }
            i_6808 = i_6808 + 1;
        }
    }

    fn f_smoke_964(&self, m_6814: &R<S13>) {
        let mut a_6815: f64 = f64::NAN;
        let mut n_6816: i64 = 0;
        let mut i_6817: i64 = 0;
        let mut q_6818: f64 = f64::NAN;
        let mut w_6819: f64 = f64::NAN;
        let mut c_6820: Arr<f64> = <Arr<f64>>::u();
        a_6815 = (1.0 - self.f_clamp_2_0(((self.g_G_6285.r().g_.r().d[6].get() * 1.8) + (self.g_G_6285.r().g_.r().d[7].get() * 0.6)), 0, 1));
        w_6819 = m::min(1.0, self.g_G_6285.r().g_.r().d[1].get());
        if (a_6815 < 0.03) {
            return;
        }
        c_6820 = self.f_mix_4(&self.g_G_6285.r().A2_.get(), &(if (self.g_G_6285.r().ni_.get() > 0.5) { Arr::of(vec![168.0, 176.0, 216.0]) } else { Arr::of(vec![255.0, 255.0, 255.0]) }), 0.55);;
        n_6816 = 0;;
        'l1: while (n_6816 < 3) {
            i_6817 = 0;;
            'l2: while (i_6817 < 16) {
                q_6818 = self.f_mod_904_1((((self.g_TT_6287.get() * 0.085) + ((i_6817 as f64) / 16.0)) + ((n_6816 as f64) * 0.3)), 1);;
                self.f_pr_908_0(((m_6814.ch_.r().at(n_6816)[0] + (q_6818 * (4.0 + (w_6819 * 40.0)))) + (m::sin((((q_6818 * 6.0) + (self.g_TT_6287.get() * 0.4)) + (n_6816 as f64))) * 1.2)), (m_6814.ch_.r().at(n_6816)[1] - ((q_6818 * 15.0) * (1.0 - (0.72 * w_6819)))), (if (q_6818 > 0.3) { 3 } else { 2 }), 1, &c_6820, (((a_6815 * 0.62) * (1.0 - q_6818)) * m::min(1.0, (q_6818 * 8.0))));
                i_6817 = i_6817 + 1;
            }
            n_6816 = n_6816 + 1;
        }
    }

    fn f_fogBlit_931(&self, m_6568: &R<S13>, al_6569: f64, lev_6570: f64, thin_6571: f64, c_6572: &Arr<f64>, d_6573: &Arr<f64>, t_6574: f64) {
        let l_g_FL_6308 = self.g_FL_6308.sl();
        let mut f_6575: Ta<u8> = <Ta<u8>>::u();
        let mut L_6576: Ta<i32> = <Ta<i32>>::u();
        let mut n_6577: i64 = 0;
        let mut i_6578: i64 = 0;
        let mut j_6579: i64 = 0;
        let mut v_6580: i64 = 0;
        let mut a_6581: f64 = f64::NAN;
        let mut x_6582: i64 = 0;
        let mut q_6583: f64 = f64::NAN;
        let mut x_2_9534: f64 = f64::NAN;
        f_6575 = self.g_fb_5.clone();
        L_6576 = m_6568.ip_.get();
        n_6577 = L_6576.len();
        x_6582 = 0;;
        'l1: while (x_6582 < 128) {
            l_g_FL_6308.set(x_6582, (((lev_6570 + (2.2 * m::sin((((x_6582 as f64) * 0.055) + (t_6574 * 0.16))))) + (1.4 * m::sin((((x_6582 as f64) * 0.13) - (t_6574 * 0.23))))) + (0.8 * m::sin((((x_6582 as f64) * 0.31) + (t_6574 * 0.3))))));;
            x_6582 = x_6582 + 1;
        }
        i_6578 = 0;;
        'l2: while (i_6578 < n_6577) {
            'c2: {
                v_6580 = m_6568.iv_.r().geti(i_6578);;
                if (v_6580 < 10) {
                    break 'c2;
                }
                x_2_9534 = ((L_6576.geti(i_6578) % 128) as f64);;
                a_6581 = ((v_6580 as f64) - l_g_FL_6308.getf(x_2_9534));;
                q_6583 = (if (a_6581 < 0.0) { (thin_6571 * m::min(1.0, (((v_6580 - 9) as f64) / 10.0))) } else { (if (a_6581 < 2.0) { 0.6 } else { (if (a_6581 < 5.0) { 0.8 } else { 0.93 }) }) });;
                q_6583 = (q_6583 * al_6569);;
                j_6579 = (L_6576.geti(i_6578) * 3);;
                if ((a_6581 >= 0.0) && (a_6581 < 2.0)) {
                    { let t0 = j_6579; let t1 = f_6575.geti(t0); let t2 = ((t1 as f64) + ((d_6573.get(0) - (f_6575.geti(j_6579) as f64)) * q_6583)); f_6575.set(t0, t2);  };
                    { let t3 = (j_6579 + 1); let t4 = f_6575.geti(t3); let t5 = ((t4 as f64) + ((d_6573.get(1) - (f_6575.geti((j_6579 + 1)) as f64)) * q_6583)); f_6575.set(t3, t5);  };
                    { let t6 = (j_6579 + 2); let t7 = f_6575.geti(t6); let t8 = ((t7 as f64) + ((d_6573.get(2) - (f_6575.geti((j_6579 + 2)) as f64)) * q_6583)); f_6575.set(t6, t8);  };
                } else {
                    { let t9 = j_6579; let t10 = f_6575.geti(t9); let t11 = ((t10 as f64) + ((c_6572.get(0) - (f_6575.geti(j_6579) as f64)) * q_6583)); f_6575.set(t9, t11);  };
                    { let t12 = (j_6579 + 1); let t13 = f_6575.geti(t12); let t14 = ((t13 as f64) + ((c_6572.get(1) - (f_6575.geti((j_6579 + 1)) as f64)) * q_6583)); f_6575.set(t12, t14);  };
                    { let t15 = (j_6579 + 2); let t16 = f_6575.geti(t15); let t17 = ((t16 as f64) + ((c_6572.get(2) - (f_6575.geti((j_6579 + 2)) as f64)) * q_6583)); f_6575.set(t15, t17);  };
                }
            }
            i_6578 = i_6578 + 1;
        }
    }

    fn f_lite_932_5(&self, cx_6584: f64, cy_6585: f64, rx_6586: i64, ry_6587: i64, g_6588: f64, r1_6589: i64, g1_6590: f64, b1_6591: f64, pane_6592: i64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut ya_6593: i64 = 0;
        let mut yb_6594: i64 = 0;
        let mut x_6595: i64 = 0;
        let mut xa_6596: i64 = 0;
        let mut xb_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut d_6599: f64 = f64::NAN;
        let mut v_6600: f64 = f64::NAN;
        let mut i_6601: i64 = 0;
        let mut f_6602: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9544: f64 = f64::NAN;
        if (g_6588 < 0.02) {
            return;
        }
        ya_6593 = 0.max(i64f(m::ceil((cy_6585 - (ry_6587 as f64)))));
        yb_6594 = (if (pane_6592 != 0) { (47 - 1) } else { (64 - 1) }).min(i64f(m::floor((cy_6585 + (ry_6587 as f64)))));
        f_6602 = self.g_fb_5.clone();
        y_6598 = ya_6593;;
        'l1: while (y_6598 <= yb_6594) {
            v_6600 = (((y_6598 as f64) - cy_6585) / (ry_6587 as f64));;
            v_6600 = (v_6600 * v_6600);;
            xa_6596 = ((if (pane_6592 != 0) { l_g_XA_6280.geti(y_6598) } else { 0 }).max(0)).max(i64f(m::ceil((cx_6584 - (rx_6586 as f64)))));;
            xb_6597 = ((128 - 1).min((if (pane_6592 != 0) { (l_g_XB_6281.geti(y_6598) - 1) } else { 128 }))).min(i64f(m::floor((cx_6584 + (rx_6586 as f64)))));;
            x_6595 = xa_6596;; i_6601 = (((y_6598 * 128) + xa_6596) * 3);;
            'l2: while (x_6595 <= xb_6597) {
                'c2: {
                    d_6599 = (((x_6595 as f64) - cx_6584) / (rx_6586 as f64));;
                    d_2_9544 = ((1.0 - (d_6599 * d_6599)) - v_6600);;
                    if (d_2_9544 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9544 = (d_2_9544 * ((d_2_9544 * g_6588) * 255.0));;
                    f_6602.set(i_6601, m::min(255.0, ((f_6602.geti(i_6601) as f64) + (d_2_9544 * (r1_6589 as f64)))));;
                    f_6602.set((i_6601 + 1), m::min(255.0, ((f_6602.geti((i_6601 + 1)) as f64) + (d_2_9544 * g1_6590))));;
                    f_6602.set((i_6601 + 2), m::min(255.0, ((f_6602.geti((i_6601 + 2)) as f64) + (d_2_9544 * b1_6591))));;
                }
                x_6595 = x_6595 + 1; i_6601 = (i_6601 + 3);;
            }
            y_6598 = y_6598 + 1;
        }
    }

    fn f_falls_965(&self) {
        let mut g_6821: R<S15> = <R<S15>>::u();
        let mut i_6822: i64 = 0;
        let mut p_6823: R<S23> = <R<S23>>::u();
        let mut j_6824: i64 = 0;
        let mut n_6825: i64 = 0;
        let mut c_6826: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6827: f64 = f64::NAN;
        let mut ln_6828: i64 = 0;
        let mut wh_6829: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9649: i64 = 0;
        let mut p_3_9651: R<S24> = <R<S24>>::u();
        g_6821 = self.g_G_6285.r().g_.get();
        sl_6827 = (0.08 + (g_6821.d[1].get() * 0.55));
        ln_6828 = (4 + i64f(m::round((3.0 * self.g_ST_6286.r().aD_.get()))));
        wh_6829 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![200.0, 216.0, 255.0]), (self.g_G_6285.r().ni_.get() * 0.4));
        c_6826 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&self.g_G_6285.r().A2_.get(), &self.g_G_6285.r().A1_.get(), g_6821.d[3].get()), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45), &Arr::of(vec![168.0, 196.0, 255.0]), (self.g_G_6285.r().ni_.get() * 0.4));;
        i_6822 = 0;;
        'l1: while (i_6822 < 70) {
            p_6823 = self.g_ST_6286.r().R_.r().get(i_6822);;
            if !p_6823.clone().some() {
                p_6823 = { let t0 = (self.g_ST_6286.r().R_.get()); let t1 = i_6822; let t2 = { let t3: f64 = ((self.f_hsh_901_0(((i_6822 as f64) * 1.7)) * 150.0) - 20.0); let t4: f64 = (self.f_hsh_901_0((((i_6822 as f64) * 3.1) + 2.0)) * 52.0); let t5: f64 = self.f_hsh_901_0(((i_6822 as f64) * 5.3)); let t6: f64 = ((if ((i_6822 as f64) < (70.0 * g_6821.d[6].get())) { 1 } else { 0 }) as f64); R::new(S23 { x_: Cell::new(t3), y_: Cell::new(t4), z_: Cell::new(t5), on_: Cell::new(t6) }) }; t0.set(t1, t2.clone()); t2 };;
            }
            if tr(p_6823.on_.get()) {
                {  let t7 = p_6823.y_.get(); let t8 = (t7 + (self.g_DT_6288.get() * (56.0 + (p_6823.z_.get() * 26.0)))); p_6823.y_.set(t8);  };
                {  let t9 = p_6823.x_.get(); let t10 = (t9 + ((self.g_DT_6288.get() * 56.0) * sl_6827)); p_6823.x_.set(t10);  };
            }
            if ((p_6823.y_.get() > 54.0) || !tr(p_6823.on_.get())) {
                p_6823.on_.set(((if ((i_6822 as f64) < ((70.0 * g_6821.d[6].get()) - 0.6)) { 1 } else { 0 }) as f64));;
                if (p_6823.y_.get() > 54.0) {
                    p_6823.y_.set((-6.0 - (p_6823.z_.get() * 14.0)));;
                    {  let t11 = (((self.f_hsh_901_0(((i_6822 as f64) + self.g_TT_6287.get())) * 160.0) - (34.0 * sl_6827)) - 14.0); p_6823.x_.set(t11); };
                }
            }
            if tr(p_6823.on_.get()) {
                j_6824 = 0;;
                'l2: while (j_6824 < ln_6828) {
                    self.f_pp_907_1((p_6823.x_.get() - ((j_6824 as f64) * sl_6827)), (p_6823.y_.get() - (j_6824 as f64)), &c_6826, (if (p_6823.z_.get() > 0.5) { 0.5 } else { 0.28 }));
                    j_6824 = j_6824 + 1;
                }
            }
            i_6822 = i_6822 + 1;
        }
        i_2_9649 = 0;;
        'l3: while (i_2_9649 < 80) {
            p_3_9651 = self.g_ST_6286.r().S_.r().get(i_2_9649);;
            if !p_3_9651.clone().some() {
                p_3_9651 = { let t12 = (self.g_ST_6286.r().S_.get()); let t13 = i_2_9649; let t14 = { let t15: f64 = ((self.f_hsh_901_0(((i_2_9649 as f64) * 2.3)) * 140.0) - 6.0); let t16: f64 = (self.f_hsh_901_0((((i_2_9649 as f64) * 4.1) + 1.0)) * 50.0); let t17: f64 = self.f_hsh_901_0(((i_2_9649 as f64) * 6.7)); let t18: f64 = ((if ((i_2_9649 as f64) < (80.0 * g_6821.d[8].get())) { 1 } else { 0 }) as f64); R::new(S24 { x_: Cell::new(t15), y_: Cell::new(t16), z_: Cell::new(t17), on_: Cell::new(t18) }) }; t12.set(t13, t14.clone()); t14 };;
            }
            if tr(p_3_9651.on_.get()) {
                {  let t19 = p_3_9651.y_.get(); let t20 = (t19 + (self.g_DT_6288.get() * (4.0 + (p_3_9651.z_.get() * 7.0)))); p_3_9651.y_.set(t20);  };
                {  let t21 = p_3_9651.x_.get(); let t22 = (t21 + (self.g_DT_6288.get() * ((m::sin(((self.g_TT_6287.get() * 0.8) + (i_2_9649 as f64))) * 2.0) + (g_6821.d[1].get() * 12.0)))); p_3_9651.x_.set(t22);  };
            }
            if ((p_3_9651.y_.get() > 50.0) || !tr(p_3_9651.on_.get())) {
                p_3_9651.on_.set(((if ((i_2_9649 as f64) < ((80.0 * g_6821.d[8].get()) - 0.6)) { 1 } else { 0 }) as f64));;
                if (p_3_9651.y_.get() > 50.0) {
                    p_3_9651.y_.set((-2.0 - (p_3_9651.z_.get() * 6.0)));;
                    {  let t23 = ((self.f_hsh_901_0(((i_2_9649 as f64) + self.g_TT_6287.get())) * 150.0) - 14.0); p_3_9651.x_.set(t23); };
                }
            }
            if tr(p_3_9651.on_.get()) {
                n_6825 = (if (p_3_9651.z_.get() > 0.6) { 2 } else { 1 });;
                self.f_pr_908_0(p_3_9651.x_.get(), p_3_9651.y_.get(), n_6825, n_6825, &wh_6829, (if (n_6825 > 1) { 1.0 } else { 0.75 }));
            }
            i_2_9649 = i_2_9649 + 1;
        }
    }

    fn f_leafAt_966_0(&self, x_6830: f64, y_6831: f64, q_6832: f64, c_6833: &Arr<f64>) {
        if (q_6832 > 0.3) {
            self.f_pr_908_0(x_6830, y_6831, 3, 1, &c_6833, f64::NAN);
            self.f_pr_908_0((x_6830 + 1.0), (y_6831 + 1.0), 2, 1, &c_6833, f64::NAN);
        } else {
            if (q_6832 > (-0.3)) {
                self.f_pr_908_0(x_6830, y_6831, 2, 2, &c_6833, f64::NAN);
            } else {
                self.f_pr_908_0(x_6830, y_6831, 1, 2, &c_6833, f64::NAN);
                self.f_pr_908_0((x_6830 + 1.0), (y_6831 - 1.0), 1, 2, &c_6833, f64::NAN);
            }
        }
    }

    fn f_xu_906_1(&self, u_6383: f64, y_6384: f64) -> f64 {
        let l_g_SC_6282 = self.g_SC_6282.sl();
        let mut y_2_9406: i64 = 0;
        y_2_9406 = (if (y_6384 < 0.0) { 0 } else { (if (y_6384 > ((47 - 1) as f64)) { (47 - 1) } else { (i32f(y_6384) | i32i(0)) }) });;
        return (64.0 + ((u_6383 - 45.0) * l_g_SC_6282.get(y_2_9406)));
    }

    fn f_pr_908_4(&self, x_6389: i64, y_6390: f64, w_6391: i64, h_6392: i64, c_6393: &Arr<f64>, a_6394: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut j_6395: i64 = 0;
        let mut z_6396: i64 = 0;
        let mut xa_6397: i64 = 0;
        let mut xb_6398: i64 = 0;
        let mut x_2_9409: i64 = 0;
        let mut y_2_9410: i64 = 0;
        x_2_9409 = x_6389;;
        y_2_9410 = i64f(m::round(y_6390));;
        j_6395 = 0;
        'l1: while (j_6395 < h_6392) {
            'c1: {
                z_6396 = (y_2_9410 + j_6395);
                if ((z_6396 < 0) || (z_6396 >= 47)) {
                    break 'c1;
                }
                xa_6397 = x_2_9409.max(l_g_XA_6280.geti(z_6396));
                xb_6398 = (x_2_9409 + w_6391).min(l_g_XB_6281.geti(z_6396));
                if (xb_6398 > xa_6397) {
                    self.f_rect_617((xa_6397 as f64), (z_6396 as f64), ((xb_6398 - xa_6397) as f64), 1.0, &c_6393, a_6394);
                }
            }
            j_6395 = j_6395 + 1;
        }
    }

    fn f_leafAt_966_1(&self, x_6830: i64, y_6831: f64, q_6832: f64, c_6833: &Arr<f64>) {
        if (q_6832 > 0.3) {
            self.f_pr_908_4(x_6830, y_6831, 3, 1, &c_6833, f64::NAN);
            self.f_pr_908_4((x_6830 + 1), (y_6831 + 1.0), 2, 1, &c_6833, f64::NAN);
        } else {
            if (q_6832 > (-0.3)) {
                self.f_pr_908_4(x_6830, y_6831, 2, 2, &c_6833, f64::NAN);
            } else {
                self.f_pr_908_4(x_6830, y_6831, 1, 2, &c_6833, f64::NAN);
                self.f_pr_908_4((x_6830 + 1), (y_6831 - 1.0), 1, 2, &c_6833, f64::NAN);
            }
        }
    }

    fn f_leaves_967(&self, a_6834: f64) {
        let mut i_6835: i64 = 0;
        let mut p_6836: R<S25> = <R<S25>>::u();
        let mut c_6837: Arr<f64> = <Arr<f64>>::u();
        let mut n_6838: i64 = 0;
        let mut k_6839: f64 = f64::NAN;
        let mut z_6840: i64 = 0;
        let mut u_6841: f64 = f64::NAN;
        let mut v_6842: f64 = f64::NAN;
        let mut q_6843: f64 = f64::NAN;
        let mut i_2_9654: i64 = 0;
        let mut p_3_9656: R<S26> = <R<S26>>::u();
        let mut k_2_9657: i64 = 0;
        let mut v_2_9662: i64 = 0;
        n_6838 = self.g_ST_6286.r().L_.r().len();
        i_6835 = 0;;
        'l1: while (i_6835 < 20) {
            'c1: {
                p_6836 = self.g_ST_6286.r().L_.r().get(i_6835);;
                if !p_6836.clone().some() {
                    p_6836 = { let t0 = (self.g_ST_6286.r().L_.get()); let t1 = i_6835; let t2 = { let t3: f64 = ((self.f_hsh_901_1(i_6835) * 130.0) - 4.0); let t4: f64 = (2.0 + (self.f_hsh_901_1((i_6835 * 3)) * 38.0)); let t5: f64 = (self.f_hsh_901_1((i_6835 * 7)) * 9.0); let t6: f64 = ((if (a_6834 > 0.5) { 1 } else { 0 }) as f64); let t7: f64 = ((i_6835 as f64) * 0.35); R::new(S25 { x_: Cell::new(t3), y_: Cell::new(t4), a_: Cell::new(t5), on_: Cell::new(t6), w_: Cell::new(t7) }) }; t0.set(t1, t2.clone()); t2 };;
                }
                if !tr(p_6836.on_.get()) {
                    if (a_6834 > 0.3) {
                        {  let t8 = p_6836.w_.get(); let t9 = (t8 - self.g_DT_6288.get()); p_6836.w_.set(t9);  };
                        if (p_6836.w_.get() <= 0.0) {
                            p_6836.on_.set(1.0);;
                            p_6836.x_.set(-6.0);;
                            {  let t10 = (2.0 + (self.f_hsh_901_0((((i_6835 * 3) as f64) + self.g_TT_6287.get())) * 38.0)); p_6836.y_.set(t10); };
                        }
                    }
                    break 'c1;
                }
                {  let t11 = p_6836.a_.get(); let t12 = (t11 + self.g_DT_6288.get()); p_6836.a_.set(t12);  };
                {  let t13 = p_6836.x_.get(); let t14 = (t13 + ((self.g_DT_6288.get() * ((24 + ((i_6835 % 5) * 7)) as f64)) * self.g_G_6285.r().gust_.get())); p_6836.x_.set(t14);  };
                if (p_6836.x_.get() > 132.0) {
                    p_6836.on_.set(0.0);;
                    {  let t15 = (self.f_hsh_901_0(((i_6835 as f64) + self.g_TT_6287.get())) * 0.8); p_6836.w_.set(t15); };
                }
                self.f_leafAt_966_0(p_6836.x_.get(), (p_6836.y_.get() + (m::sin(((p_6836.a_.get() * 2.1) + ((i_6835 * 2) as f64))) * 4.0)), m::sin(((p_6836.a_.get() * 5.0) + (i_6835 as f64))), &self.f_T_937(&self.g_LFC_6349.get((i_6835 % 4))));
            }
            i_6835 = i_6835 + 1;
        }
        i_2_9654 = 0;;
        'l2: while (i_2_9654 < 4) {
            'c2: {
                k_6839 = ((self.g_TT_6287.get() / 7.5) + ((i_2_9654 as f64) * 0.27));
                z_6840 = i64f(m::floor(k_6839));
                q_6843 = ((k_6839 - (z_6840 as f64)) * 7.5);
                p_3_9656 = self.g_ST_6286.r().K_.r().get(i_2_9654);;
                if !p_3_9656.clone().some() {
                    p_3_9656 = { let t16 = (self.g_ST_6286.r().K_.get()); let t17 = i_2_9654; let t18 = R::new(S26 { n_: Cell::new(-1.0), on_: Cell::new(0.0) }); t16.set(t17, t18.clone()); t18 };;
                }
                if (p_3_9656.n_.get() != (z_6840 as f64)) {
                    p_3_9656.on_.set(((if ((a_6834 > 0.4) && ((p_3_9656.n_.get() >= 0.0) || self.g_FIRST_6289.get())) { 1 } else { 0 }) as f64));;
                    p_3_9656.n_.set((z_6840 as f64));;
                }
                if !tr(p_3_9656.on_.get()) {
                    break 'c2;
                }
                u_6841 = (12.0 + (self.f_hsh_901_0((((z_6840 as f64) * 3.7) + ((i_2_9654 * 11) as f64))) * 66.0));;
                v_6842 = (8.0 + (self.f_hsh_901_0((((z_6840 as f64) * 1.9) + ((i_2_9654 * 5) as f64))) * 24.0));;
                if (q_6843 < 0.8) {
                    u_6841 = (u_6841 - ((0.8 - q_6843) * 130.0));;
                    v_6842 = (v_6842 - ((0.8 - q_6843) * 14.0));;
                } else {
                    if (q_6843 < 5.0) {
                        v_6842 = (v_6842 + ((q_6843 - 0.8) * 1.7));;
                    } else {
                        v_6842 = (v_6842 + (7.2 - ((q_6843 - 5.0) * 5.0)));;
                        u_6841 = (u_6841 + (((q_6843 - 5.0) * (q_6843 - 5.0)) * 40.0));;
                    }
                }
                c_6837 = self.g_LFC_6349.get(((z_6840 + i_2_9654) % 4));;
                k_2_9657 = (i32f(self.f_xu_906_1(u_6841, v_6842)) | i32i(0));;
                if ((q_6843 < 0.75) || (q_6843 > 5.0)) {
                    self.f_leafAt_966_1(k_2_9657, v_6842, m::sin((q_6843 * 14.0)), &self.f_T_937(&c_6837));
                } else {
                    v_2_9662 = i64f(m::round(v_6842));;
                    self.f_pr_908_1((k_2_9657 + 2), (v_2_9662 - 1), 3, 1, &self.f_T_937(&c_6837), f64::NAN);
                    self.f_pr_908_1((k_2_9657 + 1), v_2_9662, 3, 1, &self.f_T_937(&c_6837), f64::NAN);
                    self.f_pr_908_1(k_2_9657, (v_2_9662 + 1), 3, 1, &self.f_mix_4(&self.f_T_937(&c_6837), &self.g_G_6285.r().A0_.get(), 0.2), f64::NAN);
                    self.f_pp_907_2((k_2_9657 - 1), (v_2_9662 + 2), &self.f_T_937(&Arr::of(vec![168.0, 96.0, 92.0])), f64::NAN);
                    self.f_pp_907_2((k_2_9657 + 3), (v_2_9662 - 1), &self.f_mix_4(&self.f_T_937(&c_6837), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), f64::NAN);
                    self.f_pp_907_2((k_2_9657 + 2), v_2_9662, &self.f_mix_4(&self.f_T_937(&c_6837), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), f64::NAN);
                }
            }
            i_2_9654 = i_2_9654 + 1;
        }
    }

    fn f_sn_929(&self, v_6553: f64) -> f64 {
        let l_g_SN_6304 = self.g_SN_6304.sl();
        return l_g_SN_6304.get((i32i((i32f((v_6553 * 40.7437)) | i32i(0))) & i32i(255)));
    }

    fn f_filmBlit_930(&self, a_6554: f64, t_6555: f64, hi_6556: &Arr<f64>, lean_6557: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let l_g_SC_6282 = self.g_SC_6282.sl();
        let l_g_ROW_6303 = self.g_ROW_6303.sl();
        let mut f_6558: Ta<u8> = <Ta<u8>>::u();
        let mut y_6559: i64 = 0;
        let mut x_6560: i64 = 0;
        let mut u_6561: f64 = f64::NAN;
        let mut q_6562: i64 = 0;
        let mut s_6563: i64 = 0;
        let mut j_6564: i64 = 0;
        let mut z_6565: i64 = 0;
        let mut xa_6566: i64 = 0;
        let mut xb_6567: i64 = 0;
        let mut q_2_9529: i64 = 0;
        let mut q_3_9530: f64 = f64::NAN;
        let mut q_4_9531: f64 = f64::NAN;
        f_6558 = self.g_fb_5.clone();
        y_6559 = 0;;
        'l1: while (y_6559 < 47) {
            j_6564 = ((y_6559 * 128) * 3);;
            xa_6566 = 0.max(l_g_XA_6280.geti(y_6559));;
            xb_6567 = 128.min(l_g_XB_6281.geti(y_6559));;
            self.g_ROW_6303.put(&(f_6558.slice((j_6564 as f64), ((j_6564 + (128 * 3)) as f64))), f64::NAN);
            x_6560 = xa_6566;;
            'l2: while (x_6560 < xb_6567) {
                u_6561 = ((45.0 + (((x_6560 - 64) as f64) / l_g_SC_6282.get(y_6559))) + (((47 - y_6559) as f64) * lean_6557));;
                s_6563 = i64f(m::round(((self.f_sn_929((((((y_6559 as f64) * 0.42) - (t_6555 * 2.4)) + (u_6561 * 0.21)) + 60.0)) * a_6554) * 1.35)));;
                q_6562 = (x_6560 + s_6563);;
                q_2_9529 = (if (q_6562 < xa_6566) { xa_6566 } else { (if (q_6562 >= xb_6567) { (xb_6567 - 1) } else { q_6562 }) });;
                z_6565 = (j_6564 + (x_6560 * 3));;
                q_2_9529 = (q_2_9529 * 3);;
                f_6558.seti(z_6565, l_g_ROW_6303.geti(q_2_9529));;
                f_6558.seti((z_6565 + 1), l_g_ROW_6303.geti((q_2_9529 + 1)));;
                f_6558.seti((z_6565 + 2), l_g_ROW_6303.geti((q_2_9529 + 2)));;
                q_3_9530 = (self.f_sn_929((((u_6561 * 0.52) + (1.7 * self.f_sn_929(((u_6561 * 0.13) + 50.0)))) + 60.0)) + (0.45 * self.f_sn_929((((((y_6559 as f64) * 0.33) - (t_6555 * 5.0)) + (u_6561 * 1.9)) + 600.0))));;
                if (q_3_9530 > (1.22 - (a_6554 * 0.42))) {
                    q_4_9531 = (a_6554 * 0.42);;
                    { let t0 = z_6565; let t1 = f_6558.geti(t0); let t2 = ((t1 as f64) + ((hi_6556.get(0) - (f_6558.geti(z_6565) as f64)) * q_4_9531)); f_6558.set(t0, t2);  };
                    { let t3 = (z_6565 + 1); let t4 = f_6558.geti(t3); let t5 = ((t4 as f64) + ((hi_6556.get(1) - (f_6558.geti((z_6565 + 1)) as f64)) * q_4_9531)); f_6558.set(t3, t5);  };
                    { let t6 = (z_6565 + 2); let t7 = f_6558.geti(t6); let t8 = ((t7 as f64) + ((hi_6556.get(2) - (f_6558.geti((z_6565 + 2)) as f64)) * q_4_9531)); f_6558.set(t6, t8);  };
                }
                x_6560 = x_6560 + 1;
            }
            y_6559 = y_6559 + 1;
        }
    }

    fn f_frostBlit_927(&self, m_6543: &R<S13>, a_6544: f64, c_6545: &Arr<f64>) {
        let mut f_6546: Ta<u8> = <Ta<u8>>::u();
        let mut L_6547: Ta<i32> = <Ta<i32>>::u();
        let mut n_6548: i64 = 0;
        let mut i_6549: i64 = 0;
        let mut j_6550: i64 = 0;
        let mut d_6551: f64 = f64::NAN;
        let mut d_2_9520: f64 = f64::NAN;
        f_6546 = self.g_fb_5.clone();
        L_6547 = m_6543.ip_.get();
        n_6548 = L_6547.len();
        i_6549 = 0;;
        'l1: while (i_6549 < n_6548) {
            'c1: {
                d_6551 = ((m_6543.fr_.r().get(i_6549) - ((1.0 - a_6544) * 0.62)) - 0.12);;
                if (d_6551 < 0.0) {
                    break 'c1;
                }
                d_2_9520 = (if (d_6551 > 0.2) { 0.8 } else { (if (d_6551 > 0.09) { 0.55 } else { 0.3 }) });;
                j_6550 = (L_6547.geti(i_6549) * 3);;
                { let t0 = j_6550; let t1 = f_6546.geti(t0); let t2 = ((t1 as f64) + ((c_6545.get(0) - (f_6546.geti(j_6550) as f64)) * d_2_9520)); f_6546.set(t0, t2);  };
                { let t3 = (j_6550 + 1); let t4 = f_6546.geti(t3); let t5 = ((t4 as f64) + ((c_6545.get(1) - (f_6546.geti((j_6550 + 1)) as f64)) * d_2_9520)); f_6546.set(t3, t5);  };
                { let t6 = (j_6550 + 2); let t7 = f_6546.geti(t6); let t8 = ((t7 as f64) + ((c_6545.get(2) - (f_6546.geti((j_6550 + 2)) as f64)) * d_2_9520)); f_6546.set(t6, t8);  };
            }
            i_6549 = i_6549 + 1;
        }
    }

    fn f_xu_906_2(&self, u_6383: f64, y_6384: i64) -> f64 {
        let l_g_SC_6282 = self.g_SC_6282.sl();
        let mut y_2_9406: i64 = 0;
        y_2_9406 = (if (y_6384 < 0) { 0 } else { (if (y_6384 > (47 - 1)) { (47 - 1) } else { (i32i(y_6384) | i32i(0)) }) });;
        return (64.0 + ((u_6383 - 45.0) * l_g_SC_6282.get(y_2_9406)));
    }

    fn f_drops_968(&self) {
        let mut g_6844: R<S15> = <R<S15>>::u();
        let mut N_6845: i64 = 0;
        let mut want_6846: f64 = f64::NAN;
        let mut i_6847: i64 = 0;
        let mut j_6848: i64 = 0;
        let mut p_6849: R<S27> = <R<S27>>::u();
        let mut o_6850: R<S27> = <R<S27>>::u();
        let mut x_6851: f64 = f64::NAN;
        let mut y_6852: i64 = 0;
        let mut n_6853: i64 = 0;
        let mut c1_6854: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6855: Arr<f64> = <Arr<f64>>::u();
        let mut lean_6856: f64 = f64::NAN;
        let mut k_6857: f64 = f64::NAN;
        let mut j_3_9668: i64 = 0;
        g_6844 = self.g_G_6285.r().g_.get();
        N_6845 = 46;
        want_6846 = ((N_6845 as f64) * m::min(1.0, (g_6844.d[9].get() * 1.35)));
        c1_6854 = self.f_mix_4(&self.f_mix_4(&self.g_G_6285.r().A2_.get(), &self.g_G_6285.r().A1_.get(), g_6844.d[3].get()), &Arr::of(vec![255.0, 255.0, 255.0]), (0.72 - (g_6844.d[3].get() * 0.3)));
        c2_6855 = self.f_mix_4(&self.g_G_6285.r().A0_.get(), &Arr::of(vec![16.0, 28.0, 64.0]), 0.22);
        lean_6856 = (if (g_6844.d[1].get() > 0.5) { ((g_6844.d[1].get() - 0.5) * 0.9) } else { 0.0 });
        i_6847 = 0;;
        'l1: while (i_6847 < N_6845) {
            'c1: {
                p_6849 = self.g_ST_6286.r().D_.r().get(i_6847);;
                if !p_6849.clone().some() {
                    p_6849 = { let t0 = (self.g_ST_6286.r().D_.get()); let t1 = i_6847; let t2 = { let t3: f64 = (1.0 + (self.f_hsh_901_0(((i_6847 as f64) * 3.3)) * 88.0)); let t4: f64 = (self.f_hsh_901_0(((i_6847 as f64) * 2.1)) * 46.0); let t5: f64 = (0.6 + (self.f_hsh_901_0(((i_6847 as f64) * 5.7)) * 1.6)); let t6: f64 = 1e-9; let t7: f64 = ((if ((i_6847 as f64) < want_6846) { 1 } else { 0 }) as f64); let t8: f64 = ((self.f_hsh_901_0(((i_6847 as f64) * 9.1)) * 5.0) + 1e-9); let t9: f64 = (3.0 + 1e-9); R::new(S27 { u_: Cell::new(t3), v_: Cell::new(t4), m_: Cell::new(t5), s_: Cell::new(t6), on_: Cell::new(t7), w_: Cell::new(t8), t_: Cell::new(t9) }) }; t0.set(t1, t2.clone()); t2 };;
                }
                if !tr(p_6849.on_.get()) {
                    if ((i_6847 as f64) < (want_6846 - 0.5)) {
                        {  let t10 = p_6849.w_.get(); let t11 = (t10 - self.g_DT_6288.get()); p_6849.w_.set(t11);  };
                        if (p_6849.w_.get() <= 0.0) {
                            p_6849.on_.set(1.0);;
                            {  let t12 = (1.0 + (self.f_hsh_901_0(((i_6847 as f64) + self.g_TT_6287.get())) * 88.0)); p_6849.u_.set(t12); };
                            {  let t13 = (self.f_hsh_901_0((((i_6847 * 3) as f64) + (self.g_TT_6287.get() * 1.7))) * 40.0); p_6849.v_.set(t13); };
                            {  let t14 = (0.5 + (self.f_hsh_901_0((((i_6847 * 7) as f64) + self.g_TT_6287.get())) * 0.7)); p_6849.m_.set(t14); };
                            p_6849.s_.set(0.0);;
                            p_6849.t_.set(0.0);;
                        }
                    }
                    break 'c1;
                }
                {  let t15 = p_6849.m_.get(); let t16 = (t15 + ((self.g_DT_6288.get() * (0.09 + (g_6844.d[9].get() * 0.22))) * (if ((i_6847 as f64) < want_6846) { 1.0 } else { 0.6 }))); p_6849.m_.set(t16);  };
                if (p_6849.m_.get() > 1.9) {
                    {  let t17 = p_6849.s_.get(); let t18 = (t17 + (((13.0 + (g_6844.d[9].get() * 16.0)) - p_6849.s_.get()) * m::min(1.0, (self.g_DT_6288.get() * 2.5)))); p_6849.s_.set(t18);  };
                } else {
                    {  let t19 = p_6849.s_.get(); let t20 = (t19 * (1.0 - m::min(1.0, (self.g_DT_6288.get() * 3.0)))); p_6849.s_.set(t20);  };
                }
                if (p_6849.s_.get() > 0.5) {
                    k_6857 = ((p_6849.s_.get() * self.g_DT_6288.get()) * (0.65 + (0.35 * m::sin(((self.g_TT_6287.get() * 3.0) + (i_6847 as f64))))));;
                    {  let t21 = p_6849.v_.get(); let t22 = (t21 + k_6857); p_6849.v_.set(t22);  };
                    {  let t23 = p_6849.u_.get(); let t24 = (t23 + ((k_6857 * lean_6856) + (if (m::sin(((p_6849.v_.get() * 0.7) + (i_6847 as f64))) > 0.6) { (self.g_DT_6288.get() * 3.0) } else { 0.0 }))); p_6849.u_.set(t24);  };
                    p_6849.t_.set(m::min(9.0, (p_6849.t_.get() + k_6857)));;
                    {  let t25 = p_6849.m_.get(); let t26 = (t25 - (k_6857 * 0.012)); p_6849.m_.set(t26);  };
                }
                if ((p_6849.v_.get() > 47.0) || (p_6849.u_.get() > 91.0)) {
                    p_6849.on_.set(0.0);;
                    {  let t27 = (self.f_hsh_901_0(((i_6847 as f64) + self.g_TT_6287.get())) * 1.2); p_6849.w_.set(t27); };
                    break 'c1;
                }
                if (p_6849.s_.get() > 2.0) {
                    j_6848 = 0;;
                    'l2: while (j_6848 < N_6845) {
                        o_6850 = self.g_ST_6286.r().D_.r().get(j_6848);;
                        if (((((((j_6848 != i_6847) && o_6850.clone().some()) && tr(o_6850.on_.get())) && (o_6850.s_.get() < 2.0)) && (o_6850.v_.get() > p_6849.v_.get())) && (o_6850.v_.get() < (p_6849.v_.get() + 3.0))) && (m::abs((o_6850.u_.get() - p_6849.u_.get())) < 2.2)) {
                            p_6849.m_.set(m::min(3.0, (p_6849.m_.get() + (o_6850.m_.get() * 0.5))));;
                            o_6850.on_.set(0.0);;
                            {  let t28 = (0.3 + self.f_hsh_901_0(((j_6848 as f64) + self.g_TT_6287.get()))); o_6850.w_.set(t28); };
                        }
                        j_6848 = j_6848 + 1;
                    }
                }
                y_6852 = i64f(m::floor(p_6849.v_.get()));;
                x_6851 = self.f_xu_906_2(p_6849.u_.get(), y_6852);;
                n_6853 = (i32f(p_6849.t_.get()) | i32i(0));;
                if (p_6849.s_.get() > 1.0) {
                    j_3_9668 = 2;;
                    'l3: while (j_3_9668 < (n_6853 + 2)) {
                        if ((y_6852 - j_3_9668) >= 0) {
                            self.f_pp_907_3(self.f_xu_906_2((p_6849.u_.get() - ((j_3_9668 as f64) * lean_6856)), (y_6852 - j_3_9668)), (y_6852 - j_3_9668), &c1_6854, (0.36 * (1.0 - (((j_3_9668 - 2) as f64) / (n_6853 as f64)))));
                        }
                        j_3_9668 = j_3_9668 + 1;
                    }
                }
                if (p_6849.m_.get() > 1.5) {
                    self.f_pr_908_2(x_6851, (y_6852 - 1), 2, 1, &c2_6855, 0.5);
                    self.f_pr_908_2(x_6851, y_6852, 2, 1, &c1_6854, 0.32);
                    self.f_pp_907_3(x_6851, (y_6852 + 1), &c1_6854, 0.9);
                    self.f_pp_907_3((x_6851 + 1.0), (y_6852 + 1), &c1_6854, 0.6);
                } else {
                    self.f_pp_907_3(x_6851, y_6852, &c1_6854, 0.6);
                    self.f_pp_907_3(x_6851, (y_6852 - 1), &c2_6855, 0.4);
                }
            }
            i_6847 = i_6847 + 1;
        }
    }

    fn f_hail_969(&self) {
        let mut a_6858: f64 = f64::NAN;
        let mut i_6859: i64 = 0;
        let mut p_6860: R<S28> = <R<S28>>::u();
        let mut q_6861: f64 = f64::NAN;
        let mut per_6862: f64 = f64::NAN;
        let mut h_6863: f64 = f64::NAN;
        let mut u_6864: f64 = f64::NAN;
        let mut v_6865: i64 = 0;
        let mut k_6866: f64 = f64::NAN;
        let mut wh_6867: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6868: Arr<f64> = <Arr<f64>>::u();
        let mut k_3_9674: i64 = 0;
        let mut k_4_9675: f64 = f64::NAN;
        let mut h_2_9676: i64 = 0;
        let mut h_4_9678: f64 = f64::NAN;
        let mut u_3_9680: f64 = f64::NAN;
        let mut v_3_9682: f64 = f64::NAN;
        let mut q_2_9684: f64 = f64::NAN;
        a_6858 = self.g_G_6285.r().g_.r().d[11].get();
        wh_6867 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &self.g_G_6285.r().A2_.get(), 0.06);
        sh_6868 = self.f_mix_4(&self.g_G_6285.r().A1_.get(), &Arr::of(vec![64.0, 80.0, 140.0]), 0.35);
        { let t0 = self.g_ST_6286.get(); let t1 = self.f_clamp_2_0((self.g_ST_6286.r().hb_.get() + (self.g_DT_6288.get() * (if (a_6858 > 0.5) { 0.09 } else { (-0.055) }))), 0, 1); t0.hb_.set(t1); };
        if (self.g_ST_6286.r().hb_.get() > 0.02) {
            k_6866 = (-0.5);;
            'l1: while (k_6866 < 90.0) {
                h_6863 = (((2.2 + (4.2 * self.f_vn_902((k_6866 / 8.0), 1.5, 9, f64::NAN))) - (1.6 * m::cos((k_6866 * 0.1)))) * self.g_ST_6286.r().hb_.get());;
                h_2_9676 = i64f(m::round(((h_6863 + ((self.f_hsh_901_1(i64f(m::floor((k_6866 / 1.6)))) * 0.9) * self.g_ST_6286.r().hb_.get())) - 0.4)));;
                if (h_2_9676 > 0) {
                    u_6864 = self.f_xu_906_2(k_6866, (47 - 1));;
                    self.f_pr_908_2(u_6864, (47 - h_2_9676), 1, h_2_9676, &self.f_mix_4(&wh_6867, &sh_6868, 0.28), f64::NAN);
                    self.f_pr_908_2(u_6864, (47 - h_2_9676), 1, 1, &wh_6867, f64::NAN);
                    v_6865 = 1;;
                    'l2: while (v_6865 < h_2_9676) {
                        if (self.f_hsh_901_0((((i64f(m::floor(k_6866)) as f64) * 1.7) + ((v_6865 as f64) * 5.3))) > 0.52) {
                            self.f_pr_908_2(u_6864, ((47 - h_2_9676) + v_6865), 1, 1, &wh_6867, f64::NAN);
                        }
                        v_6865 = v_6865 + 1;
                    }
                }
                k_6866 = (k_6866 + 0.8);;
            }
        }
        i_6859 = 0;;
        'l3: while (i_6859 < 24) {
            'c3: {
                per_6862 = (1.5 + (self.f_hsh_901_0(((i_6859 as f64) * 2.7)) * 1.3));;
                q_6861 = ((self.g_TT_6287.get() / per_6862) + self.f_hsh_901_0(((i_6859 as f64) * 4.4)));;
                k_3_9674 = i64f(m::floor(q_6861));;
                q_2_9684 = ((q_6861 - (k_3_9674 as f64)) * per_6862);;
                p_6860 = self.g_ST_6286.r().H_.r().get(i_6859);;
                if !p_6860.clone().some() {
                    p_6860 = { let t2 = (self.g_ST_6286.r().H_.get()); let t3 = i_6859; let t4 = R::new(S28 { n_: Cell::new((k_3_9674 as f64)), on_: Cell::new(((if ((i_6859 as f64) < (24.0 * a_6858)) { 1 } else { 0 }) as f64)) }); t2.set(t3, t4.clone()); t4 };;
                }
                if (p_6860.n_.get() != (k_3_9674 as f64)) {
                    p_6860.n_.set((k_3_9674 as f64));;
                    p_6860.on_.set(((if ((i_6859 as f64) < ((24.0 * a_6858) - 0.5)) { 1 } else { 0 }) as f64));;
                }
                if !tr(p_6860.on_.get()) {
                    break 'c3;
                }
                u_3_9680 = (3.0 + (self.f_hsh_901_0((((k_3_9674 as f64) * 3.1) + ((i_6859 * 7) as f64))) * 82.0));;
                v_3_9682 = (4.0 + (self.f_hsh_901_0((((k_3_9674 as f64) * 1.7) + ((i_6859 * 13) as f64))) * 26.0));;
                if (q_2_9684 < 0.18) {
                    h_4_9678 = ((0.18 - q_2_9684) * 220.0);;
                } else {
                    v_3_9682 = (v_3_9682 + ((((q_2_9684 - 0.18) * (q_2_9684 - 0.18)) * 16.0) + ((q_2_9684 - 0.18) * 7.0)));;
                    h_4_9678 = (if (q_2_9684 < 0.6) { (9.0 * m::sin((((q_2_9684 - 0.18) / 0.42) * 3.141592653589793))) } else { (if (q_2_9684 < 0.86) { (3.5 * m::sin((((q_2_9684 - 0.6) / 0.26) * 3.141592653589793))) } else { 0.0 }) });;
                    u_3_9680 = (u_3_9680 + (((q_2_9684 - 0.18) * (self.f_hsh_901_1((i_6859 + k_3_9674)) - 0.5)) * 9.0));;
                }
                if (v_3_9682 > ((47 - 3) as f64)) {
                    break 'c3;
                }
                k_4_9675 = self.f_xu_906_1(u_3_9680, v_3_9682);;
                if ((h_4_9678 > 1.0) && (h_4_9678 < 12.0)) {
                    self.f_pr_908_0(k_4_9675, (v_3_9682 + 1.0), 2, 1, &sh_6868, 0.5);
                }
                self.f_pr_908_0(k_4_9675, (v_3_9682 - h_4_9678), 2, 2, &wh_6867, f64::NAN);
                if (h_4_9678 < 1.0) {
                    self.f_pr_908_0((k_4_9675 + 1.0), ((v_3_9682 - h_4_9678) + 1.0), 1, 1, &sh_6868, 0.5);
                }
            }
            i_6859 = i_6859 + 1;
        }
    }

    fn f_slush_970(&self) {
        let mut a_6869: f64 = f64::NAN;
        let mut i_6870: i64 = 0;
        let mut p_6871: R<S29> = <R<S29>>::u();
        let mut q_6872: f64 = f64::NAN;
        let mut k_6873: i64 = 0;
        let mut u_6874: f64 = f64::NAN;
        let mut v_6875: i64 = 0;
        let mut x_6876: i64 = 0;
        let mut j_6877: i64 = 0;
        let mut h_6878: i64 = 0;
        let mut z_6879: i64 = 0;
        let mut c1_6880: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6881: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6882: Arr<f64> = <Arr<f64>>::u();
        let mut P_6883: Arr<Sym> = <Arr<Sym>>::u();
        let mut q_2_9688: f64 = f64::NAN;
        let mut q_4_9690: Sym = Sym(0);
        let mut q_5_9691: f64 = f64::NAN;
        let mut j_2_9694: i64 = 0;
        let mut z_3_9697: i64 = 0;
        let mut x_3_9699: f64 = f64::NAN;
        let mut k_3_9701: f64 = f64::NAN;
        let mut h_3_9703: i64 = 0;
        a_6869 = self.g_G_6285.r().g_.r().d[12].get();
        c1_6880 = self.f_mix_4(&self.f_T_937(&Arr::of(vec![255.0, 255.0, 255.0])), &self.g_G_6285.r().A2_.get(), 0.15);
        c2_6881 = self.f_mix_4(&self.g_G_6285.r().A1_.get(), &self.g_G_6285.r().A2_.get(), 0.5);
        c3_6882 = self.f_mix_4(&c2_6881, &c1_6880, 0.35);
        { let t0 = self.g_ST_6286.get(); let t1 = self.f_clamp_2_0((self.g_ST_6286.r().sb_.get() + (self.g_DT_6288.get() * (if (a_6869 > 0.5) { 0.07 } else { (-0.06) }))), 0, 1); t0.sb_.set(t1); };
        i_6870 = 0;;
        'l1: while (i_6870 < 18) {
            'c1: {
                p_6871 = self.g_ST_6286.r().C_.r().get(i_6870);;
                if !p_6871.clone().some() {
                    p_6871 = { let t2 = (self.g_ST_6286.r().C_.get()); let t3 = i_6870; let t4 = { let t5: f64 = ((self.f_hsh_901_0(((i_6870 as f64) * 3.9)) * 48.0) - 2.0); let t6: f64 = (((((i_6870 as f64) * 13.7) + (self.f_hsh_901_1(i_6870) * 5.0)) % 88.0) + 1.0); let t7: f64 = ((if ((i_6870 as f64) < (18.0 * a_6869)) { 1 } else { 0 }) as f64); let t8: f64 = (16.0 + 1e-9); R::new(S29 { v_: Cell::new(t5), u_: Cell::new(t6), on_: Cell::new(t7), t_: Cell::new(t8) }) }; t2.set(t3, t4.clone()); t4 };;
                }
                if !tr(p_6871.on_.get()) {
                    if ((i_6870 as f64) < ((18.0 * a_6869) - 0.5)) {
                        p_6871.on_.set(1.0);;
                        {  let t9 = (-5.0 - (self.f_hsh_901_0(((i_6870 as f64) + self.g_TT_6287.get())) * 14.0)); p_6871.v_.set(t9); };
                        p_6871.t_.set(0.0);;
                        {  let t10 = (((((i_6870 as f64) * 13.7) + (self.f_hsh_901_0(((i_6870 as f64) + self.g_TT_6287.get())) * 5.0)) % 88.0) + 1.0); p_6871.u_.set(t10); };
                    }
                    break 'c1;
                }
                q_6872 = (0.5 + (0.5 * m::sin(((self.g_TT_6287.get() * (0.7 + (self.f_hsh_901_1(i_6870) * 0.5))) + ((i_6870 as f64) * 2.3)))));;
                q_2_9688 = ((self.g_DT_6288.get() * (1.1 + (((9.0 * q_6872) * q_6872) * q_6872))) * (0.7 + (self.f_hsh_901_1((i_6870 * 7)) * 0.7)));;
                {  let t11 = p_6871.v_.get(); let t12 = (t11 + q_2_9688); p_6871.v_.set(t12);  };
                p_6871.t_.set(m::min(20.0, (p_6871.t_.get() + q_2_9688)));;
                if (p_6871.v_.get() > 47.0) {
                    p_6871.on_.set(0.0);;
                    break 'c1;
                }
                P_6883 = self.g_CLOT_6353.get((i_6870 % 4));;
                v_6875 = i64f(m::round(p_6871.v_.get()));;
                j_6877 = 0;;
                'l2: while (j_6877 < P_6883.len()) {
                    'c2: {
                        z_6879 = (v_6875 + j_6877);;
                        if ((z_6879 < 0) || (z_6879 >= 47)) {
                            break 'c2;
                        }
                        x_6876 = (i64f(m::round(self.f_xu_906_2(p_6871.u_.get(), z_6879))) - 3);;
                        k_6873 = 0;;
                        'l3: while (k_6873 < self.st.len(P_6883.get(j_6877))) {
                            q_4_9690 = self.st.char_at(P_6883.get(j_6877), (k_6873 as f64));;
                            if (q_4_9690 != Sym(48)) {
                                self.f_pp_907_2((x_6876 + k_6873), z_6879, &(if (q_4_9690 == Sym(99)) { c1_6880.clone() } else { c3_6882.clone() }), f64::NAN);
                            }
                            k_6873 = k_6873 + 1;
                        }
                    }
                    j_6877 = j_6877 + 1;
                }
                h_6878 = self.st.len(P_6883.get(0));;
                j_2_9694 = 1;;
                'l4: while ((j_2_9694 as f64) < p_6871.t_.get()) {
                    z_3_9697 = (v_6875 - j_2_9694);;
                    if (z_3_9697 < 0) {
                        break 'l4;
                    }
                    q_5_9691 = ((j_2_9694 as f64) / p_6871.t_.get());;
                    x_3_9699 = ((self.f_xu_906_2(p_6871.u_.get(), z_3_9697) - 3.0) + ((if (q_5_9691 > 0.35) { 1 } else { 0 }) as f64));;
                    self.f_pr_908_2(x_3_9699, z_3_9697, 1.max(((h_6878 - (if (q_5_9691 > 0.35) { 2 } else { 0 })) - (if (q_5_9691 > 0.7) { 1 } else { 0 }))), 1, &(if (q_5_9691 < 0.3) { c3_6882.clone() } else { c2_6881.clone() }), (0.72 * (1.0 - q_5_9691)));
                    j_2_9694 = j_2_9694 + 1;
                }
            }
            i_6870 = i_6870 + 1;
        }
        if (self.g_ST_6286.r().sb_.get() > 0.02) {
            k_3_9701 = (-0.5);;
            'l5: while (k_3_9701 < 90.0) {
                h_3_9703 = i64f(m::round((((2.0 + (5.0 * self.f_vn_902((k_3_9701 / 6.0), 2.5, 19, f64::NAN))) + (1.4 * self.f_vn_902((k_3_9701 / 2.0), 0.5, 20, f64::NAN))) * self.g_ST_6286.r().sb_.get())));;
                if (h_3_9703 > 0) {
                    u_6874 = self.f_xu_906_2(k_3_9701, (47 - 1));;
                    self.f_pr_908_2(u_6874, (47 - h_3_9703), 1, h_3_9703, &c3_6882, f64::NAN);
                    self.f_pr_908_2(u_6874, (47 - h_3_9703), 1, (1 + (if (h_3_9703 > 4) { 1 } else { 0 })), &c1_6880, f64::NAN);
                }
                k_3_9701 = (k_3_9701 + 0.8);;
            }
        }
    }

    fn f_snowBlit_926(&self, m_6530: &R<S13>, hg_6531: &Arr<f64>, c1_6532: &Arr<f64>, c2_6533: &Arr<f64>, c3_6534: &Arr<f64>, c4_6535: &Arr<f64>) {
        let mut f_6536: Ta<u8> = <Ta<u8>>::u();
        let mut L_6537: Ta<i32> = <Ta<i32>>::u();
        let mut n_6538: i64 = 0;
        let mut i_6539: i64 = 0;
        let mut j_6540: i64 = 0;
        let mut d_6541: f64 = f64::NAN;
        let mut c_6542: Arr<f64> = <Arr<f64>>::u();
        f_6536 = self.g_fb_5.clone();
        L_6537 = m_6530.ip_.get();
        n_6538 = L_6537.len();
        i_6539 = 0;;
        'l1: while (i_6539 < n_6538) {
            'c1: {
                d_6541 = ((m_6530.iv_.r().geti(i_6539) as f64) - (((47.0 - hg_6531.get(m_6530.pn_.r().geti(i_6539))) - (m_6530.co_.r().get(i_6539) * 0.8)) + 3.0));;
                if (d_6541 < 0.0) {
                    break 'c1;
                }
                if (hg_6531.get(m_6530.pn_.r().geti(i_6539)) < 1.0) {
                    break 'c1;
                }
                c_6542 = (if (d_6541 < 1.0) { c1_6532.clone() } else { (if (d_6541 < (5.0 + (m_6530.nz_.r().get(i_6539) * 5.0))) { c2_6533.clone() } else { (if (d_6541 < (15.0 + (m_6530.nz_.r().get(i_6539) * 7.0))) { c3_6534.clone() } else { c4_6535.clone() }) }) });;
                j_6540 = (L_6537.geti(i_6539) * 3);;
                f_6536.set(j_6540, c_6542.get(0));;
                f_6536.set((j_6540 + 1), c_6542.get(1));;
                f_6536.set((j_6540 + 2), c_6542.get(2));;
            }
            i_6539 = i_6539 + 1;
        }
    }

    fn f_snowPanes_971(&self, m_6884: &R<S13>) {
        let mut a_6885: f64 = f64::NAN;
        let mut i_6886: i64 = 0;
        let mut q_6887: f64 = f64::NAN;
        let mut h_6888: Arr<f64> = <Arr<f64>>::u();
        let mut c_6889: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9706: Arr<f64> = <Arr<f64>>::u();
        a_6885 = self.g_G_6285.r().g_.r().d[13].get();
        h_6888 = self.g_ST_6286.r().hg_.get();
        c_6889 = self.f_mix_4(&self.f_T_937(&Arr::of(vec![255.0, 255.0, 255.0])), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45);
        i_6886 = 0;;
        'l1: while (i_6886 < 3) {
            if self.g_FIRST_6289.get() {
                self.g_ST_6286.r().sp_.r().set(i_6886, vg(&([17.0, 31.0, 5.0]), i_6886));;
                h_6888.set(i_6886, (if (a_6885 > 0.5) { (10.0 + (self.g_ST_6286.r().sp_.r().get(i_6886) * 0.72)) } else { 1e-9 }));;
            }
            { let t0 = (self.g_ST_6286.r().sp_.get()); let t1 = i_6886; let t2 = t0.get(t1); let t3 = (t2 + self.g_DT_6288.get()); t0.set(t1, t3);  };
            if (self.g_G_6285.r().page_.get() == Sym(80)) {
                q_6887 = (self.g_ST_6286.r().sp_.r().get(i_6886) % 42.0);;
                if (q_6887 < 37.0) {
                    h_6888.set(i_6886, m::min((h_6888.get(i_6886) + (self.g_DT_6288.get() * (if (h_6888.get(i_6886) < 8.0) { 1.5 } else { 0.74 }))), 37.0));;
                } else {
                    h_6888.set(i_6886, m::max(-2.0, (h_6888.get(i_6886) - (self.g_DT_6288.get() * (4.0 + ((q_6887 - 37.0) * 34.0))))));;
                }
            } else {
                h_6888.set(i_6886, m::max(-2.0, (h_6888.get(i_6886) - (self.g_DT_6288.get() * (2.0 + (self.g_ST_6286.r().age_.get() * 4.0))))));;
            }
            i_6886 = i_6886 + 1;
        }
        if (((h_6888.get(0) > 0.0) || (h_6888.get(1) > 0.0)) || (h_6888.get(2) > 0.0)) {
            q_3_9706 = self.f_mix_4(&self.f_mix_4(&self.g_G_6285.r().A0_.get(), &Arr::of(vec![140.0, 160.0, 224.0]), 0.45), &self.g_G_6285.r().A1_.get(), (0.2 + (0.4 * self.g_G_6285.r().ni_.get())));; self.f_snowBlit_926(&m_6884, &h_6888, &c_6889, &self.f_mix_4(&c_6889, &q_3_9706, 0.12), &self.f_mix_4(&c_6889, &q_3_9706, 0.26), &self.f_mix_4(&c_6889, &q_3_9706, 0.42));
        }
    }

    fn f_roomBlit_925(&self, R_6495: &R<S14>, r_6496: [f64; 3], w_6497: [f64; 3], d_6498: f64, dq_6499: f64, b_6500: [f64; 3], ba_6501: f64, bx_6502: f64, bw_6503: i64, bs_6504: f64, sh_6505: &Ta<f32>, wob_6506: f64, t_6507: f64) {
        let mut f_6508: Ta<u8> = <Ta<u8>>::u();
        let mut n_6509: i64 = 0;
        let mut i_6510: i64 = 0;
        let mut j_6511: f64 = f64::NAN;
        let mut k_6512: i64 = 0;
        let mut l_6513: f64 = f64::NAN;
        let mut x_6514: i64 = 0;
        let mut y_6515: i64 = 0;
        let mut q_6516: f64 = f64::NAN;
        let mut g_6517: f64 = f64::NAN;
        let mut u_6518: f64 = f64::NAN;
        let mut r0_6519: f64 = f64::NAN;
        let mut r1_6520: f64 = f64::NAN;
        let mut r2_6521: f64 = f64::NAN;
        let mut w0_6522: f64 = f64::NAN;
        let mut w1_6523: f64 = f64::NAN;
        let mut w2_6524: f64 = f64::NAN;
        let mut b0_6525: f64 = f64::NAN;
        let mut b1_6526: f64 = f64::NAN;
        let mut b2_6527: f64 = f64::NAN;
        let mut h1_6528: f64 = f64::NAN;
        let mut h2_6529: f64 = f64::NAN;
        f_6508 = self.g_fb_5.clone();
        n_6509 = R_6495.p_.r().len();
        r0_6519 = r_6496[0];
        r1_6520 = r_6496[1];
        r2_6521 = r_6496[2];
        w0_6522 = w_6497[0];
        w1_6523 = w_6497[1];
        w2_6524 = w_6497[2];
        b0_6525 = b_6500[0];
        b1_6526 = b_6500[1];
        b2_6527 = b_6500[2];
        h1_6528 = (((bw_6503 * 22) as f64) / 90.0);
        h2_6529 = (((bw_6503 * 68) as f64) / 90.0);
        i_6510 = 0;; k_6512 = 0;;
        'l1: while (i_6510 < n_6509) {
            j_6511 = R_6495.p_.r().get(i_6510);;
            l_6513 = R_6495.lv_.r().get(i_6510);;
            g_6517 = (R_6495.du_.r().get(i_6510) * dq_6499);;
            if (tr(R_6495.fl_.r().get(i_6510)) && (ba_6501 > 0.01)) {
                x_6514 = (i32f((j_6511 / 3.0)) | i32i(0));;
                y_6515 = (i32f(((x_6514 as f64) / 128.0)) | i32i(0));;
                x_6514 = (x_6514 - (y_6515 * 128));;
                q_6516 = (((x_6514 as f64) - bx_6502) - (((y_6515 - 50) as f64) * bs_6504));;
                u_6518 = ((bw_6503 as f64) + (((y_6515 - 50) as f64) * 0.5));;
                if (((q_6516 > 0.0) && (q_6516 < u_6518)) && ((R_6495.fl_.r().get(i_6510) == 1.0) || (x_6514 < 26))) {
                    g_6517 = (g_6517 + (((((if (((q_6516 > (h1_6528 - 1.2)) && (q_6516 < (h1_6528 + 1.2))) || ((q_6516 > (h2_6529 - 1.2)) && (q_6516 < (h2_6529 + 1.2)))) { 0.2 } else { 1.0 }) * m::min(m::min(1.0, (q_6516 * 0.6)), ((u_6518 - q_6516) * 0.6))) * ba_6501) * sh_6505.get(x_6514)) * (if (wob_6506 > 0.02) { (1.0 - (wob_6506 * (0.5 + (0.5 * m::sin((((q_6516 * 0.7) + ((y_6515 as f64) * 0.5)) - (t_6507 * 1.5))))))) } else { 1.0 })));;
                }
            }
            f_6508.setf(j_6511, m::min(255.0, (R_6495.c_.r().get(k_6512) * ((r0_6519 + (w0_6522 * l_6513)) + (b0_6525 * g_6517)))));;
            f_6508.setf((j_6511 + 1.0), m::min(255.0, (R_6495.c_.r().get((k_6512 + 1)) * ((r1_6520 + (w1_6523 * l_6513)) + (b1_6526 * g_6517)))));;
            f_6508.setf((j_6511 + 2.0), m::min(255.0, (R_6495.c_.r().get((k_6512 + 2)) * ((r2_6521 + (w2_6524 * l_6513)) + (b2_6527 * g_6517)))));;
            i_6510 = i_6510 + 1; k_6512 = (k_6512 + 3);;
        }
    }

    fn f_pool_975(&self, a_6930: f64) {
        let mut n_6931: i64 = 0;
        let mut x_6932: i64 = 0;
        let mut y_6933: i64 = 0;
        let mut i_6934: i64 = 0;
        let mut q_6935: f64 = f64::NAN;
        let mut c_6936: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6937: Arr<f64> = <Arr<f64>>::u();
        let mut f_6938: Ta<u8> = <Ta<u8>>::u();
        let mut e_6939: f64 = f64::NAN;
        let mut y_3_9730: i64 = 0;
        let mut y_4_9731: f64 = f64::NAN;
        let mut x_3_9733: i64 = 0;
        let mut x_4_9734: f64 = f64::NAN;
        let mut q_3_9736: f64 = f64::NAN;
        let mut i_3_9738: i64 = 0;
        let mut e_3_9740: f64 = f64::NAN;
        if (a_6930 < 0.03) {
            return;
        }
        c_6936 = self.f_mix_4(&self.f_mix_4(&self.g_G_6285.r().A1_.get(), &self.g_G_6285.r().A2_.get(), 0.5), &Arr::of(vec![80.0, 136.0, 200.0]), 0.25);
        hi_6937 = self.f_mix_4(&self.g_G_6285.r().A1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4);
        f_6938 = self.g_fb_5.clone();
        if !self.g_PUM_6359.get().some() {
            self.g_PUM_6359.set(Ta::<f32>::new(((128 * 9) as f64)));;
            y_6933 = 0;;
            'l1: while (y_6933 < 9) {
                x_6932 = 0;;
                'l2: while (x_6932 < 128) {
                    { let t0 = self.g_PUM_6359.get(); let t1 = ((y_6933 * 128) + x_6932); let t2 = (((1.0 - m::sq((((x_6932 - 58) as f64) / 34.0))) - m::sq((((y_6933 as f64) - 4.6) / 4.4))) + ((self.f_vn_902(((x_6932 as f64) / 7.0), ((y_6933 as f64) / 2.2), 71, f64::NAN) - 0.5) * 0.7)); t0.set(t1, t2); };
                    x_6932 = x_6932 + 1;
                }
                y_6933 = y_6933 + 1;
            }
        }
        y_3_9730 = 0;;
        'l3: while (y_3_9730 < 9) {
            x_3_9733 = 27;;
            'l4: while (x_3_9733 < 100) {
                'c4: {
                    q_6935 = (self.g_PUM_6359.r().get(((y_3_9730 * 128) + x_3_9733)) - ((1.0 - a_6930) * 1.15));;
                    if (q_6935 < 0.0) {
                        break 'c4;
                    }
                    i_6934 = ((((y_3_9730 + 55) * 128) + x_3_9733) * 3);;
                    e_6939 = (if (q_6935 < 0.07) { 0.75 } else { 0.55 });;
                    { let t3 = i_6934; let t4 = f_6938.geti(t3); let t5 = ((t4 as f64) + (((if (q_6935 < 0.07) { hi_6937.get(0) } else { c_6936.get(0) }) - (f_6938.geti(i_6934) as f64)) * e_6939)); f_6938.set(t3, t5);  };
                    { let t6 = (i_6934 + 1); let t7 = f_6938.geti(t6); let t8 = ((t7 as f64) + (((if (q_6935 < 0.07) { hi_6937.get(1) } else { c_6936.get(1) }) - (f_6938.geti((i_6934 + 1)) as f64)) * e_6939)); f_6938.set(t6, t8);  };
                    { let t9 = (i_6934 + 2); let t10 = f_6938.geti(t9); let t11 = ((t10 as f64) + (((if (q_6935 < 0.07) { hi_6937.get(2) } else { c_6936.get(2) }) - (f_6938.geti((i_6934 + 2)) as f64)) * e_6939)); f_6938.set(t9, t11);  };
                }
                x_3_9733 = x_3_9733 + 1;
            }
            y_3_9730 = y_3_9730 + 1;
        }
        i_3_9738 = 0;;
        'l5: while (i_3_9738 < 2) {
            q_3_9736 = self.f_mod_904_1(((self.g_TT_6287.get() * 0.42) + ((i_3_9738 as f64) / 2.0)), 1);;
            e_3_9740 = (2.0 + (q_3_9736 * 12.0));;
            n_6931 = 0;;
            'l6: while (n_6931 < 26) {
                'c6: {
                    x_4_9734 = (66.0 + (m::cos((((n_6931 as f64) / 26.0) * 6.283185307179586)) * e_3_9740));;
                    y_4_9731 = (60.0 + ((m::sin((((n_6931 as f64) / 26.0) * 6.283185307179586)) * e_3_9740) * 0.3));;
                    if (((y_4_9731 < 55.0) || (y_4_9731 > 63.0)) || ((self.g_PUM_6359.r().get((((i64f(m::round(y_4_9731)) - 55) * 128) + i64f(m::round(x_4_9734)))) - ((1.0 - a_6930) * 1.15)) < 0.0)) {
                        break 'c6;
                    }
                    self.f_px_616_1(i64f(m::round(x_4_9734)), i64f(m::round(y_4_9731)), &hi_6937, ((a_6930 * 0.6) * (1.0 - q_3_9736)));
                }
                n_6931 = n_6931 + 1;
            }
            i_3_9738 = i_3_9738 + 1;
        }
    }

    fn f_A_938(&self, h_6650: &Arr<f64>, k_6651: f64) -> Arr<f64> {
        let mut v_6652: Arr<f64> = <Arr<f64>>::u();
        let mut l_6653: f64 = f64::NAN;
        let mut r_6654: Arr<f64> = <Arr<f64>>::u();
        v_6652 = self.f_C_1(&h_6650);
        l_6653 = ({ let t0 = k_6651; if tr(t0) { t0 } else { 0.0 } } * self.g_G_6285.r().warm_.get());
        r_6654 = self.g_G_6285.r().lp_.get();
        return Arr::<f64>::of(vec![(255.min((i32f((v_6652.get(0) * ((r_6654.get(0) / 200.0) + l_6653))) | i32i(0))) as f64), (255.min((i32f((v_6652.get(1) * ((r_6654.get(1) / 200.0) + (l_6653 * 0.68)))) | i32i(0))) as f64), (255.min((i32f((v_6652.get(2) * ((r_6654.get(2) / 200.0) + (l_6653 * 0.34)))) | i32i(0))) as f64)]);
    }

    fn f_lite_932_6(&self, cx_6584: i64, cy_6585: i64, rx_6586: i64, ry_6587: i64, g_6588: f64, r1_6589: i64, g1_6590: f64, b1_6591: f64, pane_6592: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut ya_6593: i64 = 0;
        let mut yb_6594: i64 = 0;
        let mut x_6595: i64 = 0;
        let mut xa_6596: i64 = 0;
        let mut xb_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut d_6599: f64 = f64::NAN;
        let mut v_6600: f64 = f64::NAN;
        let mut i_6601: i64 = 0;
        let mut f_6602: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9544: f64 = f64::NAN;
        if (g_6588 < 0.02) {
            return;
        }
        ya_6593 = 0.max((cy_6585 - ry_6587));
        yb_6594 = (if tr(pane_6592) { (47 - 1) } else { (64 - 1) }).min((cy_6585 + ry_6587));
        f_6602 = self.g_fb_5.clone();
        y_6598 = ya_6593;;
        'l1: while (y_6598 <= yb_6594) {
            v_6600 = (((y_6598 - cy_6585) as f64) / (ry_6587 as f64));;
            v_6600 = (v_6600 * v_6600);;
            xa_6596 = ((if tr(pane_6592) { l_g_XA_6280.geti(y_6598) } else { 0 }).max(0)).max((cx_6584 - rx_6586));;
            xb_6597 = ((128 - 1).min((if tr(pane_6592) { (l_g_XB_6281.geti(y_6598) - 1) } else { 128 }))).min((cx_6584 + rx_6586));;
            x_6595 = xa_6596;; i_6601 = (((y_6598 * 128) + xa_6596) * 3);;
            'l2: while (x_6595 <= xb_6597) {
                'c2: {
                    d_6599 = (((x_6595 - cx_6584) as f64) / (rx_6586 as f64));;
                    d_2_9544 = ((1.0 - (d_6599 * d_6599)) - v_6600);;
                    if (d_2_9544 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9544 = (d_2_9544 * ((d_2_9544 * g_6588) * 255.0));;
                    f_6602.set(i_6601, m::min(255.0, ((f_6602.geti(i_6601) as f64) + (d_2_9544 * (r1_6589 as f64)))));;
                    f_6602.set((i_6601 + 1), m::min(255.0, ((f_6602.geti((i_6601 + 1)) as f64) + (d_2_9544 * g1_6590))));;
                    f_6602.set((i_6601 + 2), m::min(255.0, ((f_6602.geti((i_6601 + 2)) as f64) + (d_2_9544 * b1_6591))));;
                }
                x_6595 = x_6595 + 1; i_6601 = (i_6601 + 3);;
            }
            y_6598 = y_6598 + 1;
        }
    }

    fn f_lite_932_7(&self, cx_6584: i64, cy_6585: i64, rx_6586: i64, ry_6587: i64, g_6588: f64, r1_6589: f64, g1_6590: f64, b1_6591: f64, pane_6592: f64) {
        let l_g_XA_6280 = self.g_XA_6280.sl();
        let l_g_XB_6281 = self.g_XB_6281.sl();
        let mut ya_6593: i64 = 0;
        let mut yb_6594: i64 = 0;
        let mut x_6595: i64 = 0;
        let mut xa_6596: i64 = 0;
        let mut xb_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut d_6599: f64 = f64::NAN;
        let mut v_6600: f64 = f64::NAN;
        let mut i_6601: i64 = 0;
        let mut f_6602: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9544: f64 = f64::NAN;
        if (g_6588 < 0.02) {
            return;
        }
        ya_6593 = 0.max((cy_6585 - ry_6587));
        yb_6594 = (if tr(pane_6592) { (47 - 1) } else { (64 - 1) }).min((cy_6585 + ry_6587));
        f_6602 = self.g_fb_5.clone();
        y_6598 = ya_6593;;
        'l1: while (y_6598 <= yb_6594) {
            v_6600 = (((y_6598 - cy_6585) as f64) / (ry_6587 as f64));;
            v_6600 = (v_6600 * v_6600);;
            xa_6596 = ((if tr(pane_6592) { l_g_XA_6280.geti(y_6598) } else { 0 }).max(0)).max((cx_6584 - rx_6586));;
            xb_6597 = ((128 - 1).min((if tr(pane_6592) { (l_g_XB_6281.geti(y_6598) - 1) } else { 128 }))).min((cx_6584 + rx_6586));;
            x_6595 = xa_6596;; i_6601 = (((y_6598 * 128) + xa_6596) * 3);;
            'l2: while (x_6595 <= xb_6597) {
                'c2: {
                    d_6599 = (((x_6595 - cx_6584) as f64) / (rx_6586 as f64));;
                    d_2_9544 = ((1.0 - (d_6599 * d_6599)) - v_6600);;
                    if (d_2_9544 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9544 = (d_2_9544 * ((d_2_9544 * g_6588) * 255.0));;
                    f_6602.set(i_6601, m::min(255.0, ((f_6602.geti(i_6601) as f64) + (d_2_9544 * r1_6589))));;
                    f_6602.set((i_6601 + 1), m::min(255.0, ((f_6602.geti((i_6601 + 1)) as f64) + (d_2_9544 * g1_6590))));;
                    f_6602.set((i_6601 + 2), m::min(255.0, ((f_6602.geti((i_6601 + 2)) as f64) + (d_2_9544 * b1_6591))));;
                }
                x_6595 = x_6595 + 1; i_6601 = (i_6601 + 3);;
            }
            y_6598 = y_6598 + 1;
        }
    }

    fn f_glows_976(&self) {
        let mut on_6940: f64 = f64::NAN;
        let mut fk_6941: f64 = f64::NAN;
        let mut e_6942: f64 = f64::NAN;
        let mut i_6943: i64 = 0;
        let mut c_6944: Arr<f64> = <Arr<f64>>::u();
        on_6940 = self.f_clamp_2_0((self.g_G_6285.r().warm_.get() * 2.2), 0, 1);
        fk_6941 = (0.97 + (0.03 * m::sin((self.g_TT_6287.get() * 1.7))));
        e_6942 = (0.32 + (0.68 * m::min(1.0, (self.g_G_6285.r().ni_.get() + (self.g_G_6285.r().du_.get() * 0.55)))));
        if (on_6940 < 0.03) {
            return;
        }
        c_6944 = self.f_mix_4(&self.f_A_938(&Arr::of(vec![255.0, 232.0, 196.0]), 0.5), &Arr::of(vec![255.0, 240.0, 184.0]), on_6940);;
        i_6943 = 0;;
        'l1: while (i_6943 < 6) {
            self.f_hl_618_0((111 - (i32i(i_6943) >> (1 & 31))), (36 + i_6943), (5 + ((i32i(i_6943) >> (1 & 31)) * 2)), &(if (i_6943 != 0) { c_6944.clone() } else { self.f_mix_4(&self.f_A_938(&Arr::of(vec![248.0, 208.0, 164.0]), 0.5), &Arr::of(vec![255.0, 204.0, 120.0]), on_6940) }), f64::NAN);
            i_6943 = i_6943 + 1;
        }
        self.f_lite_932_6(113, 41, 32, 24, (((on_6940 * 0.3) * e_6942) * fk_6941), 1, 0.7, 0.2, f64::NAN);
        self.f_lite_932_6(113, 40, 9, 9, ((on_6940 * 0.2) * e_6942), 1, 0.8, 0.4, f64::NAN);
        self.f_lite_932_7(12, 38, 17, 15, ((on_6940 * 0.42) * e_6942), 0.7, 0.8, 0.45, f64::NAN);
        self.f_disc_620(12, 38, 3, &Arr::of(vec![255.0, 244.0, 184.0]), ((on_6940 * 0.22) * e_6942));
    }

    fn f_px_616_2(&self, x_4082: f64, y_4083: f64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8396: i64 = 0;
        let mut y_2_8397: i64 = 0;
        x_2_8396 = self.f_fl__615(x_4082);;
        y_2_8397 = self.f_fl__615(y_4083);;
        if (((((x_2_8396 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8396 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8397 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8397 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8397 * 128) + x_2_8396) * 3);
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

    fn f_gleam_977(&self) {
        let mut q_6945: f64 = f64::NAN;
        let mut x_6946: f64 = f64::NAN;
        let mut y_6947: f64 = f64::NAN;
        let mut i_6948: i64 = 0;
        let mut a_6949: f64 = f64::NAN;
        q_6945 = (self.f_mod_904_1((self.g_TT_6287.get() / 7.0), 1) * 1.8);
        a_6949 = ((0.75 * m::max(self.g_G_6285.r().g_.r().d[2].get(), 0.35)) * (1.0 - (self.g_G_6285.r().ni_.get() * 0.4)));
        if (q_6945 > 1.0) {
            return;
        }
        i_6948 = (-1);;
        'l1: while (i_6948 <= 1) {
            x_6946 = ((76.0 + (q_6945 * 22.0)) + (i_6948 as f64));;
            y_6947 = (42.0 - (q_6945 * 16.5));;
            self.f_px_616_2(x_6946, y_6947, [255.0, 252.0, 232.0], (a_6949 * (if (i_6948 != 0) { 0.5 } else { 1.0 })));
            self.f_px_616_2((x_6946 + 0.6), (y_6947 + 1.0), [255.0, 252.0, 232.0], (a_6949 * (if (i_6948 != 0) { 0.4 } else { 0.8 })));
            i_6948 = i_6948 + 1;
        }
    }

    fn f_px_616_3(&self, x_4082: f64, y_4083: f64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8396: i64 = 0;
        let mut y_2_8397: i64 = 0;
        x_2_8396 = self.f_fl__615(x_4082);;
        y_2_8397 = self.f_fl__615(y_4083);;
        if (((((x_2_8396 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8396 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8397 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8397 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8397 * 128) + x_2_8396) * 3);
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

    fn f_dust_973(&self, a_6916: f64) {
        let mut i_6917: i64 = 0;
        let mut x_6918: f64 = f64::NAN;
        let mut y_6919: f64 = f64::NAN;
        let mut q_6920: f64 = f64::NAN;
        let mut c_6921: Arr<f64> = <Arr<f64>>::u();
        if (a_6916 < 0.03) {
            return;
        }
        c_6921 = self.f_mix_4(&Arr::of(vec![255.0, 244.0, 200.0]), &Arr::of(vec![255.0, 208.0, 144.0]), self.g_G_6285.r().du_.get());
        i_6917 = 0;;
        'l1: while (i_6917 < 18) {
            'c1: {
                q_6920 = self.f_mod_904_1((((self.g_TT_6287.get() * 0.018) * (0.7 + (self.f_hsh_901_1(i_6917) * 0.7))) + self.f_hsh_901_0(((i_6917 as f64) * 3.7))), 1);;
                y_6919 = ((62.0 - (q_6920 * 22.0)) + (m::sin(((self.g_TT_6287.get() * 0.35) + (i_6917 as f64))) * 2.0));;
                x_6918 = ((((self.g_ST_6286.r().bx_.get() + 10.0) + (self.f_hsh_901_0(((i_6917 as f64) * 5.1)) * 50.0)) - ((y_6919 - 50.0) * 0.8)) + (m::sin(((self.g_TT_6287.get() * 0.23) + ((i_6917 * 2) as f64))) * 5.0));;
                if (((x_6918 < 27.0) || (x_6918 > 74.0)) || ((y_6919 < 48.0) && (y_6919 > 60.0))) {
                    break 'c1;
                }
                self.f_px_616_3(x_6918, y_6919, &c_6921, ((a_6916 * m::sin((q_6920 * 3.141592653589793))) * (0.35 + (0.65 * m::max(0.0, m::sin(((self.g_TT_6287.get() * 0.8) + ((i_6917 as f64) * 1.7))))))));
            }
            i_6917 = i_6917 + 1;
        }
    }

    fn f_px_616_4(&self, x_4082: i64, y_4083: f64, c_4084: [f64; 3], a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084;
        let mut i_4086: i64 = 0;
        let mut x_2_8396: i64 = 0;
        let mut y_2_8397: i64 = 0;
        x_2_8396 = self.f_fl__615((x_4082 as f64));;
        y_2_8397 = self.f_fl__615(y_4083);;
        if (((((x_2_8396 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8396 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8397 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8397 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8397 * 128) + x_2_8396) * 3);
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

    fn f_leak_974(&self) {
        let mut a_6922: f64 = f64::NAN;
        let mut per_6923: f64 = f64::NAN;
        let mut q_6924: f64 = f64::NAN;
        let mut y_6925: f64 = f64::NAN;
        let mut c_6926: Arr<f64> = <Arr<f64>>::u();
        let mut n_6928: f64 = f64::NAN;
        a_6922 = m::max(self.f_clamp_2_0((self.g_G_6285.r().g_.r().d[6].get() * 2.0), 0, 1), (self.g_G_6285.r().g_.r().d[12].get() * 0.8));
        per_6923 = (2.6 - (1.7 * self.g_ST_6286.r().aD_.get()));
        c_6926 = self.f_mix_4(&self.g_G_6285.r().A2_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        { let t0 = self.g_ST_6286.get(); let t1 = t0.lk_.get(); let t2 = (t1 + (self.g_DT_6288.get() / per_6923)); t0.lk_.set(t2);  };
        if (self.g_ST_6286.r().lk_.get() >= 1.0) {
            { let t3 = self.g_ST_6286.get(); let t4 = t3.lk_.get(); let t5 = (t4 - 1.0); t3.lk_.set(t5);  };
            self.g_ST_6286.r().lo_.set(((if (a_6922 > 0.3) { 1 } else { 0 }) as f64));;
        }
        q_6924 = (self.g_ST_6286.r().lk_.get() * per_6923);;
        if tr(self.g_ST_6286.r().lo_.get()) {
            if (q_6924 < 0.62) {
                y_6925 = ((q_6924 * q_6924) * 138.0);;
                self.f_rect_617(67.0, y_6925, 1.0, 3.0, &c_6926, f64::NAN);
                self.f_px_616_4(67, (y_6925 + 3.0), [255.0, 255.0, 255.0], f64::NAN);
            } else {
                if (q_6924 < 0.95) {
                    n_6928 = ((q_6924 - 0.62) / 0.33);;
                    self.f_px_616_2((66.0 - (n_6928 * 3.0)), (52.0 - (m::sin((n_6928 * 3.141592653589793)) * 3.0)), [255.0, 255.0, 255.0], f64::NAN);
                    self.f_px_616_2((68.0 + (n_6928 * 3.0)), (52.0 - (m::sin((n_6928 * 3.141592653589793)) * 2.4)), [255.0, 255.0, 255.0], f64::NAN);
                }
            }
        }
        if (self.g_ST_6286.r().ps_.get() > 0.3) {
            self.f_hl_618_0(63, 53, 9, &c_6926, f64::NAN);
            if (self.g_ST_6286.r().ps_.get() > 0.6) {
                self.f_vl_619(62, 54, 5, &c_6926, 0.7);
                self.f_vl_619(71, 54, 5, &c_6926, 0.5);
            }
        }
    }

    fn f_px_616_5(&self, x_4082: f64, y_4083: i64, c_4084: &Arr<f64>, a_4085: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4084 = c_4084.clone();
        let mut i_4086: i64 = 0;
        let mut x_2_8396: i64 = 0;
        let mut y_2_8397: i64 = 0;
        x_2_8396 = self.f_fl__615(x_4082);;
        y_2_8397 = self.f_fl__615((y_4083 as f64));;
        if (((((x_2_8396 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8396 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8397 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8397 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4086 = (((y_2_8397 * 128) + x_2_8396) * 3);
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

    fn f_ship_972(&self) {
        let mut w_6890: f64 = f64::NAN;
        let mut th_6891: f64 = f64::NAN;
        let mut sw_6892: f64 = f64::NAN;
        let mut X_6893: f64 = f64::NAN;
        let mut Y_6894: i64 = 0;
        let mut cs_6895: f64 = f64::NAN;
        let mut sn__6896: f64 = f64::NAN;
        let mut i_6897: i64 = 0;
        let mut j_6898: i64 = 0;
        let mut a_6899: f64 = f64::NAN;
        let mut b_6900: f64 = f64::NAN;
        let mut s_6901: f64 = f64::NAN;
        let mut mx_6902: f64 = f64::NAN;
        let mut hw_6903: f64 = f64::NAN;
        let mut top_6904: f64 = f64::NAN;
        let mut c_6905: i64 = 0;
        let mut k_6906: f64 = f64::NAN;
        let mut R1_6907: Arr<f64> = <Arr<f64>>::u();
        let mut R2_6908: Arr<f64> = <Arr<f64>>::u();
        let mut CR_6909: Arr<f64> = <Arr<f64>>::u();
        let mut GD_6910: Arr<f64> = <Arr<f64>>::u();
        let mut DK_6911: Arr<f64> = <Arr<f64>>::u();
        let mut S1_6912: Arr<f64> = <Arr<f64>>::u();
        let mut S2_6913: Arr<f64> = <Arr<f64>>::u();
        let mut lean_6914: f64 = f64::NAN;
        let mut back_6915: f64 = f64::NAN;
        let mut j_2_9707: i64 = 0;
        let mut j_3_9708: i64 = 0;
        let mut j_4_9709: i64 = 0;
        let mut j_5_9710: i64 = 0;
        let mut a_3_9712: f64 = f64::NAN;
        let mut hw_3_9714: f64 = f64::NAN;
        let mut b_3_9716: f64 = f64::NAN;
        let mut s_3_9718: i64 = 0;
        let mut i_2_9719: i64 = 0;
        let mut i_3_9720: i64 = 0;
        w_6890 = self.g_G_6285.r().g_.r().d[1].get();
        th_6891 = ((0.95 * m::sin(((self.g_TT_6287.get() * (0.24 + 0.0)) + 0.6))) + (0.35 * m::sin((self.g_ST_6286.r().gu_.get() * 0.9))));
        sw_6892 = (m::sin((self.g_ST_6286.r().gu_.get() * 1.25)) * (0.5 + (w_6890 * 3.4)));
        X_6893 = (21.0 + sw_6892);
        Y_6894 = (25 + i64f(m::round((m::abs(sw_6892) * 0.2))));
        cs_6895 = m::cos(th_6891);
        sn__6896 = m::sin(th_6891);
        k_6906 = 0.35;
        R1_6907 = self.f_A_938(&Arr::of(vec![200.0, 96.0, 92.0]), k_6906);
        R2_6908 = self.f_A_938(&Arr::of(vec![232.0, 140.0, 112.0]), k_6906);
        CR_6909 = self.f_A_938(&Arr::of(vec![255.0, 240.0, 216.0]), k_6906);
        GD_6910 = self.f_A_938(&Arr::of(vec![232.0, 180.0, 80.0]), k_6906);
        DK_6911 = self.f_A_938(&Arr::of(vec![140.0, 80.0, 112.0]), k_6906);
        S1_6912 = self.f_mix_4(&self.f_A_938(&Arr::of(vec![255.0, 244.0, 224.0]), k_6906), &Arr::of(vec![124.0, 136.0, 192.0]), (0.26 * self.g_G_6285.r().g_.r().d[13].get()));
        S2_6913 = self.f_mix_4(&self.f_A_938(&Arr::of(vec![220.0, 188.0, 196.0]), k_6906), &Arr::of(vec![112.0, 120.0, 176.0]), (0.3 * self.g_G_6285.r().g_.r().d[13].get()));
        lean_6914 = (sw_6892 * 0.09);
        back_6915 = self.g_G_6285.r().back_.get();
        if (back_6915 > 0.02) {
            S1_6912 = self.f_mix_4(&S1_6912, &self.f_mix_4(&self.g_G_6285.r().A2_.get(), &Arr::of(vec![255.0, 240.0, 192.0]), 0.4), (back_6915 * 0.5));;
            S2_6913 = self.f_mix_4(&S2_6913, &self.g_G_6285.r().A2_.get(), (back_6915 * 0.4));;
        }
        j_6898 = 0;;
        'l1: while (j_6898 < (Y_6894 - 14)) {
            self.f_px_616_5(((X_6893 - (lean_6914 * 8.0)) - (((sw_6892 / 14.0) * (((Y_6894 - 14) - j_6898) as f64)) * 0.6)), j_6898, &self.f_A_938(&Arr::of(vec![140.0, 112.0, 144.0]), k_6906), 0.7);
            j_6898 = j_6898 + 1;
        }
        j_2_9707 = 0;;
        'l2: while (j_2_9707 < 5) {
            a_6899 = vg(&([11.0, 10.5, 10.0, 8.5, 6.5]), j_2_9707);;
            hw_6903 = vg(&([2.4, 2.4, 2.0, 1.6, 1.0]), j_2_9707);;
            b_6900 = ((a_6899 * cs_6895) + (hw_6903 * m::abs(sn__6896)));;
            s_6901 = b_6900;;
            self.f_hl_618_0(i64f(m::round((X_6893 - s_6901))), (Y_6894 + j_2_9707), i64f(m::round((s_6901 * 2.0))), &(if (j_2_9707 == 0) { CR_6909.clone() } else { (if (j_2_9707 == 1) { R2_6908.clone() } else { (if (j_2_9707 == 2) { GD_6910.clone() } else { (if (j_2_9707 == 3) { R1_6907.clone() } else { DK_6911.clone() }) }) }) }), f64::NAN);
            j_2_9707 = j_2_9707 + 1;
        }
        self.f_rect_617((i64f(m::round((X_6893 - (11.0 * cs_6895)))) as f64), ((Y_6894 - 2) as f64), (3.max(i64f(m::round((5.0 * cs_6895)))) as f64), 2.0, &R2_6908, f64::NAN);
        self.f_hl_618_0(i64f(m::round((X_6893 - (11.0 * cs_6895)))), (Y_6894 - 2), 3.max(i64f(m::round((5.0 * cs_6895)))), &CR_6909, f64::NAN);
        self.f_rect_617((i64f(m::round((X_6893 + (8.0 * cs_6895)))) as f64), ((Y_6894 - 1) as f64), (2.max(i64f(m::round((3.0 * cs_6895)))) as f64), 1.0, &CR_6909, f64::NAN);
        i_6897 = 0;;
        'l3: while (i_6897 < 4) {
            self.f_px_616_5((X_6893 + (((11 + i_6897) as f64) * cs_6895)), (((Y_6894 - 1) - (i32i(i_6897) >> (1 & 31))) - (if (i_6897 > 2) { 0 } else { 0 })), &DK_6911, f64::NAN);
            i_6897 = i_6897 + 1;
        }
        i_2_9719 = (-1);;
        'l4: while (i_2_9719 <= 1) {
            j_3_9708 = 1;;
            'l5: while (j_3_9708 < 4) {
                self.f_px_616_5(((X_6893 + (((i_2_9719 as f64) * 4.5) * cs_6895)) + 0.5), (Y_6894 + 1), &DK_6911, f64::NAN);
                j_3_9708 = j_3_9708 + 1;
            }
            i_2_9719 = i_2_9719 + 1;
        }
        i_3_9720 = 0;;
        'l6: while (i_3_9720 < 3) {
            mx_6902 = (X_6893 + (vg(&([(-6.4), 0.2, 6.4]), i_3_9720) * cs_6895));;
            top_6904 = vg(&([11.0, 14.0, 11.0]), i_3_9720);;
            j_4_9709 = 0;;
            'l7: while ((j_4_9709 as f64) < top_6904) {
                self.f_px_616_5((mx_6902 - ((lean_6914 * (j_4_9709 as f64)) * 0.6)), ((Y_6894 - 1) - j_4_9709), &DK_6911, f64::NAN);
                j_4_9709 = j_4_9709 + 1;
            }
            j_5_9710 = 0;;
            'l8: while (j_5_9710 < (if (i_3_9720 == 1) { 3 } else { 2 })) {
                a_3_9712 = (if (i_3_9720 == 1) { vg(&([4.0, 4.0, 3.0]), j_5_9710) } else { vg(&([4.0, 3.0]), j_5_9710) });;
                hw_3_9714 = ((vg(&([3.0, 2.6, 1.9]), j_5_9710) * (0.86 + (0.3 * m::abs(sn__6896)))) - (if (i_3_9720 == 1) { 0.0 } else { 0.2 }));;
                b_3_9716 = (((Y_6894 - 3) as f64) - (if (i_3_9720 == 1) { vg(&([3.0, 8.0, 12.0]), j_5_9710) } else { vg(&([3.0, 7.0]), j_5_9710) }));;
                s_3_9718 = 0;;
                'l9: while ((s_3_9718 as f64) < (a_3_9712 - ((if ((i_3_9720 != 1) && (j_5_9710 == 0)) { 0 } else { 1 }) as f64))) {
                    c_6905 = i64f(m::round(((((mx_6902 - hw_3_9714) + 0.4) + (if ((s_3_9718 > 0) && ((s_3_9718 as f64) < (a_3_9712 - 1.0))) { (if (sn__6896 >= 0.0) { 0.5 } else { (-0.5) }) } else { 0.0 })) - (lean_6914 * 6.0))));;
                    self.f_rect_617((c_6905 as f64), (b_3_9716 + (s_3_9718 as f64)), (i64f(m::round((hw_3_9714 * 2.0))) as f64), 1.0, &S1_6912, f64::NAN);
                    self.f_rect_617(((if (sn__6896 > 0.0) { ((c_6905 + i64f(m::round((hw_3_9714 * 2.0)))) - 1) } else { c_6905 }) as f64), (b_3_9716 + (s_3_9718 as f64)), 1.0, 1.0, &S2_6913, f64::NAN);
                    s_3_9718 = s_3_9718 + 1;
                }
                j_5_9710 = j_5_9710 + 1;
            }
            i_3_9720 = i_3_9720 + 1;
        }
    }

    fn f_settle_933(&self) {
        let mut i_6603: i64 = 0;
        let mut f_6604: Ta<u8> = <Ta<u8>>::u();
        let mut n_6605: i64 = 0;
        i_6603 = 0;
        f_6604 = self.g_fb_5.clone();
        n_6605 = ((128 * 64) * 3);
        'l1: while (i_6603 < n_6605) {
            f_6604.seti(i_6603, (i32i((i32i(f_6604.geti(i_6603)) & i32i(252))) | i32i(2)));;
            i_6603 = i_6603 + 1;
        }
    }

    fn f_anon_979(&self, c_6951: &R<S9>, o_6952: &R<S0>) {
        let mut k_6953: R<S12> = <R<S12>>::u();
        let mut m_6954: R<S13> = <R<S13>>::u();
        let mut rm_6955: R<S14> = <R<S14>>::u();
        let mut st_6956: R<S8> = <R<S8>>::u();
        let mut i_6957: i64 = 0;
        let mut q_6958: f64 = f64::NAN;
        let mut a_6959: f64 = f64::NAN;
        let mut n_6960: [f64; 2] = <[f64; 2]>::u();
        let mut x_6961: i64 = 0;
        let mut page_6963: Sym = Sym(0);
        let mut tn_6964: i64 = 0;
        let mut gr_6965: Arr<f64> = <Arr<f64>>::u();
        let mut g_6966: R<S15> = <R<S15>>::u();
        let mut tp_6967: Arr<f64> = <Arr<f64>>::u();
        let mut du_6969: f64 = f64::NAN;
        let mut ni_6970: f64 = f64::NAN;
        let mut lt_6971: Arr<f64> = <Arr<f64>>::u();
        let mut lr_6972: Arr<f64> = <Arr<f64>>::u();
        let mut lp_6973: Arr<f64> = <Arr<f64>>::u();
        let mut lb_6974: Arr<f64> = <Arr<f64>>::u();
        let mut warm_6975: f64 = f64::NAN;
        let mut aC_6977: f64 = f64::NAN;
        let mut aP_6978: f64 = f64::NAN;
        let mut aW_6979: f64 = f64::NAN;
        let mut aO_6980: f64 = f64::NAN;
        let mut aG_6981: f64 = f64::NAN;
        let mut aS_6982: f64 = f64::NAN;
        let mut fn_6983: i64 = 0;
        let mut fv_6984: f64 = f64::NAN;
        let mut fl_6985: f64 = f64::NAN;
        let mut sh_6986: Ta<f32> = <Ta<f32>>::u();
        let mut sf_6987: R<S16> = <R<S16>>::u();
        let mut lit_6988: f64 = f64::NAN;
        let mut S2_6989: Ta<f32> = <Ta<f32>>::u();
        let mut w_6990: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6991: f64 = f64::NAN;
        let mut sr_6992: f64 = f64::NAN;
        let mut q_2_9744: f64 = f64::NAN;
        let mut q_3_9745: f64 = f64::NAN;
        let mut q_4_9746: Arr<f64> = <Arr<f64>>::u();
        let mut q_5_9747: f64 = f64::NAN;
        let mut q_6_9748: f64 = f64::NAN;
        let mut i_2_9749: i64 = 0;
        let mut i_3_9750: i64 = 0;
        let mut lr_2_9751: [f64; 3] = <[f64; 3]>::u();
        let mut lb_2_9752: Arr<f64> = <Arr<f64>>::u();
        let mut fl_2_9753: f64 = f64::NAN;
        let mut a_3_9755: f64 = f64::NAN;
        let mut a_4_9756: f64 = f64::NAN;
        let mut n_3_9758: f64 = f64::NAN;
        k_6953 = self.f_wk_88(&c_6951, &o_6952);
        m_6954 = self.f_maps_910();
        rm_6955 = self.f_room_919();
        st_6956 = c_6951.st_.r().attc_.get();
        self.g_FIRST_6289.set(!st_6956.clone().some());;
        self.g_TT_6287.set(k_6953.t_.get());;
        self.g_DT_6288.set(k_6953.dt_.get());;
        if self.g_FIRST_6289.get() {
            st_6956 = { let t0 = c_6951.st_.get(); let t1 = R::new(S8 { q_: JC::new(<NMap<Arr<f64>>>::of()), pg_: Cell::new(Sym(1)), age_: Cell::new((60.0 + 1e-9)), gu_: Cell::new(1e-9), sd_: Cell::new((30.0 + 1e-9)), dr_: Cell::new(1e-9), sa_: Cell::new(1e-9), cl_: JC::new(Arr::<R<S22>>::of(vec![])), wn_: JC::new(Arr::<f64>::of(vec![])), R_: JC::new(Arr::<R<S23>>::of(vec![])), S_: JC::new(Arr::<R<S24>>::of(vec![])), L_: JC::new(Arr::<R<S25>>::of(vec![])), K_: JC::new(Arr::<R<S26>>::of(vec![])), D_: JC::new(Arr::<R<S27>>::of(vec![])), H_: JC::new(Arr::<R<S28>>::of(vec![])), C_: JC::new(Arr::<R<S29>>::of(vec![])), hb_: Cell::new(1e-9), sb_: Cell::new(1e-9), hg_: JC::new(Arr::<f64>::of(vec![1e-9, 1e-9, 1e-9])), sp_: JC::new(Arr::<f64>::of(vec![1e-9, 1e-9, 1e-9])), bw_: Cell::new(0.0), bow_: Cell::new(0.0), aD_: Cell::new(1e-9), lk_: Cell::new(0.3), lo_: Cell::new(0.0), ps_: Cell::new(1e-9), bx_: Cell::new(24.0), L0_: JC::new(<Ta<f64>>::u()), L1_: JC::new(<Ta<f64>>::u()), sfr_: JC::new(<R<S16>>::u()), stw_: Cell::new(f64::NAN), dfa_: Cell::new(f64::NAN), sk_: JC::new(<Ta<f32>>::u()) }); t0.attc_.set(t1.clone()); t1 };;
        }
        self.g_ST_6286.set(st_6956.clone());;
        page_6963 = { let t2 = ({ let t3: Sym = Sym(69); let t4: Sym = Sym(82); let t5: Sym = Sym(89); let t6: Sym = Sym(81); let t7: Sym = Sym(72); let t8: Sym = Sym(84); let t9: Sym = Sym(70); let t10: Sym = Sym(74); let t11: Sym = Sym(71); let t12: Sym = Sym(80); let t13: Sym = Sym(73); let t14: Sym = Sym(85); R::new(S30 { d: [Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t6), Cell::new(t7), Cell::new(t8), Cell::new(t9), Cell::new(t10), Cell::new(t11), Cell::new(t12), Cell::new(t13), Cell::new(t14)], x: Default::default() }) }).dg(o_6952.page_.get()); if t2.some() { t2 } else { (if k_6953.storm_.get() { Sym(85) } else { (if k_6953.snow_.get() { Sym(80) } else { (if k_6953.rain_.get() { Sym(84) } else { (if (o_6952.wind_.get() >= 19.0) { Sym(89) } else { (if k_6953.cloudy_.get() { Sym(81) } else { Sym(69) }) }) }) }) }) } };
        tn_6964 = (if (o_6952.tod_.get() == Sym(132)) { 2 } else { (if (o_6952.tod_.get() == Sym(131)) { 1 } else { 0 }) });
        gr_6965 = self.g_GR_6272.dg(page_6963);
        g_6966 = R::new(S15 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() });
        tp_6967 = self.g_PAL_6270.dg(self.st.cat(page_6963, self.st.num((tn_6964 as f64))));
        if (st_6956.pg_.get() != page_6963) {
            if st_6956.pg_.get().some() {
                st_6956.bow_.set(((if (re_test("[RDHE]", &self.st.str(st_6956.pg_.get())) && re_test("[CP]", &self.st.str(page_6963))) { 1 } else { 0 }) as f64));;
                st_6956.age_.set(0.0);;
            } else {
                if (page_6963 == Sym(74)) {
                    st_6956.hb_.set(0.8);;
                } else {
                    if (page_6963 == Sym(71)) {
                        st_6956.sb_.set(0.85);;
                    }
                }
            }
            st_6956.pg_.set(page_6963);;
        }
        {  let t15 = st_6956.age_.get(); let t16 = (t15 + self.g_DT_6288.get()); st_6956.age_.set(t16);  };
        if !st_6956.L0_.get().some() {
            st_6956.L0_.set(Ta::<f64>::from(&tp_6967));;
            st_6956.L1_.set(Ta::<f64>::from(&tp_6967));;
        }
        q_6958 = (1.0 - m::exp(((-self.g_DT_6288.get()) * 0.55)));;
        i_6957 = 0;;
        'l1: while (i_6957 < 21) {
            { let t17 = st_6956.L0_.get(); let t18 = i_6957; let t19 = t17.get(t18); let t20 = (t19 + ((tp_6967.get(i_6957) - st_6956.L0_.r().get(i_6957)) * q_6958)); t17.set(t18, t20);  };
            { let t21 = st_6956.L1_.get(); let t22 = i_6957; let t23 = t21.get(t22); let t24 = (t23 + ((st_6956.L0_.r().get(i_6957) - st_6956.L1_.r().get(i_6957)) * q_6958)); t21.set(t22, t24);  };
            i_6957 = i_6957 + 1;
        }
        i_2_9749 = 0;;
        'l2: while (i_2_9749 < self.g_GN_6271.len()) {
            { let t25 = self.g_GN_6271.get(i_2_9749); let t26 = self.f_es_940_0(self.g_GN_6271.get(i_2_9749), gr_6965.get(i_2_9749), (if (i_2_9749 == 12) { 0.22 } else { (if (i_2_9749 == 11) { 0.3 } else { (if ((i_2_9749 > 1) && (i_2_9749 < 4)) { 0.36 } else { 0.5 }) }) })); g_6966.ds(t25, t26); };
            i_2_9749 = i_2_9749 + 1;
        }
        du_6969 = self.f_es_940_1(Sym(137), (if (tn_6964 == 1) { 1 } else { 0 }), f64::NAN);
        ni_6970 = self.f_es_940_1(Sym(138), (if (tn_6964 == 2) { 1 } else { 0 }), f64::NAN);
        lt_6971 = self.f_pc_980(3, &st_6956);
        lr_6972 = self.f_pc_980(4, &st_6956);
        lp_6973 = self.f_pc_980(5, &st_6956);
        lb_6974 = self.f_pc_980(6, &st_6956);
        warm_6975 = self.f_es_940_0(Sym(139), (if (tn_6964 == 2) { (if (page_6963 == Sym(73)) { 0.36 } else { 0.62 }) } else { (if (tn_6964 == 1) { (if re_test("[CPW]", &self.st.str(page_6963)) { 0.16 } else { (if (page_6963 == Sym(73)) { 0.12 } else { 0.42 }) }) } else { (if re_test("[RDES]", &self.st.str(page_6963)) { 0.3 } else { (if (page_6963 == Sym(72)) { 0.16 } else { 0.02 }) }) }) }), 0.8);
        aC_6977 = self.f_am_981(Sym(69), page_6963);
        aP_6978 = self.f_am_981(Sym(82), page_6963);
        aW_6979 = self.f_am_981(Sym(89), page_6963);
        aO_6980 = self.f_am_981(Sym(81), page_6963);
        aG_6981 = self.f_am_981(Sym(73), page_6963);
        aS_6982 = self.f_am_981(Sym(85), page_6963);
        {  let t27 = self.f_am_981(Sym(70), page_6963); st_6956.aD_.set(t27); };
        st_6956.ps_.set(g_6966.d[0].get());;
        {  let t28 = self.f_es_940_1(Sym(140), (if ((tr(st_6956.bow_.get()) && (st_6956.age_.get() < 82.0)) && (tn_6964 == 0)) { 1 } else { 0 }), (if (st_6956.age_.get() < 20.0) { 3.0 } else { 0.35 })); st_6956.bw_.set(t28); };
        {  let t29 = st_6956.gu_.get(); let t30 = (t29 + (self.g_DT_6288.get() * (0.55 + (g_6966.d[1].get() * 1.1)))); st_6956.gu_.set(t30);  };
        {  let t31 = st_6956.dr_.get(); let t32 = (t31 + (self.g_DT_6288.get() * (1.3 + (g_6966.d[1].get() * 8.0)))); st_6956.dr_.set(t32);  };
        {  let t33 = st_6956.sd_.get(); let t34 = (t33 + (self.g_DT_6288.get() * (2.0 + (g_6966.d[1].get() * 7.0)))); st_6956.sd_.set(t34);  };
        fn_6983 = i64f(m::floor((self.g_TT_6287.get() / 7.4)));
        fv_6984 = (((self.g_TT_6287.get() - ((fn_6983 as f64) * 7.4)) - 1.2) - (self.f_hsh_901_1(fn_6983) * 1.3));
        fl_6985 = ((aG_6981 + ((aS_6982 * 0.55) * ((fn_6983 % 2) as f64))) * (if (fv_6984 < 0.0) { 0.0 } else { (if (fv_6984 < 0.22) { (fv_6984 / 0.22) } else { m::exp(((-(fv_6984 - 0.22)) * 1.9)) }) }));
        sh_6986 = Ta::<f32>::new(128.0);
        sf_6987 = self.f_storm__941(&st_6956, (page_6963 == Sym(73)), self.g_DT_6288.get(), self.g_TT_6287.get());
        lit_6988 = { let t35 = sf_6987.on_.get(); if tr(t35) { ((page_6963 != Sym(85)) as i64 as f64) } else { t35 } };
        S2_6989 = Ta::<f32>::new(128.0);
        w_6990 = self.f_mix_4(&self.f_pc_980(2, &st_6956), &Arr::of(vec![255.0, 255.0, 255.0]), 0.85);
        x_6961 = 0;;
        'l3: while (x_6961 < 128) {
            q_2_9744 = 1.0;;
            if (aP_6978 > 0.02) {
                a_6959 = self.f_mod_904_1(((x_6961 as f64) - (st_6956.sd_.get() * 2.4)), 84);;
                q_2_9744 = (1.0 - (((aP_6978 * (0.27 - (0.1 * ni_6970))) * self.f_smooth01_150(a_6959, 0.0, 8.0)) * (1.0 - self.f_smooth01_150(a_6959, 38.0, 48.0))));;
            }
            S2_6989.set(x_6961, q_2_9744);;
            sh_6986.set(x_6961, (1.0 - ((1.0 - q_2_9744) * 2.4)));;
            x_6961 = x_6961 + 1;
        }
        self.g_G_6285.set({ let t36: R<S15> = g_6966.clone(); let t37: Sym = page_6963; let t38: f64 = (tn_6964 as f64); let t39: f64 = du_6969; let t40: f64 = ni_6970; let t41: f64 = self.f_clamp_2_0(((1.0 - du_6969) - ni_6970), 0, 1); let t42: f64 = warm_6975; let t43: Arr<f64> = self.f_pc_980(0, &st_6956); let t44: Arr<f64> = self.f_pc_980(1, &st_6956); let t45: Arr<f64> = self.f_pc_980(2, &st_6956); let t46: Arr<f64> = lt_6971.clone(); let t47: Arr<f64> = lp_6973.clone(); let t48: f64 = { let a_ = (if tr(lit_6988) { sf_6987.flash_.get() } else { fl_6985 }); fl_2_9753 = a_; a_ }; let t50: f64 = (if tr(lit_6988) { { let t49 = sf_6987.fx_.get(); if tr(t49) { t49 } else { 64.0 } } } else { vg(&([15.0, 27.0, 21.0, 12.0]), (fn_6983 % 4)) }); let t52: f64 = (if tr(lit_6988) { { let t51 = sf_6987.fy_.get(); if tr(t51) { t51 } else { 12.0 } } } else { vg(&([8.0, 5.0, 15.0, 19.0]), (fn_6983 % 4)) }); let t55: Ta<f32> = { let t53 = st_6956.sk_.get(); if t53.some() { t53 } else { {  let t54 = Ta::<f32>::new(((47 * 3) as f64)); st_6956.sk_.set(t54.clone()); t54 } } }; let t56: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t57: Ta<f32> = S2_6989.clone(); let t58: f64 = (0.7 + ((0.4 * m::sin((st_6956.gu_.get() * 1.1))) * m::sin(((st_6956.gu_.get() * 0.43) + 1.0)))); let t59: f64 = self.f_es_940_0(Sym(146), (if (tn_6964 == 2) { 1.0 } else { (if (tn_6964 == 1) { (if re_test("[CPW]", &self.st.str(page_6963)) { 0.45 } else { 0.72 }) } else { (if re_test("[SD]", &self.st.str(page_6963)) { 0.45 } else { (if re_test("[FRE]", &self.st.str(page_6963)) { 0.25 } else { 0.0 }) }) }) }), 0.3); let t60: f64 = (du_6969 * self.f_clamp_2_0(g_6966.d[2].get(), 0, 1)); R::new(S36 { g_: JC::new(t36), page_: Cell::new(t37), tn_: Cell::new(t38), du_: Cell::new(t39), ni_: Cell::new(t40), dy_: Cell::new(t41), warm_: Cell::new(t42), A0_: JC::new(t43), A1_: JC::new(t44), A2_: JC::new(t45), lt_: JC::new(t46), lp_: JC::new(t47), fl_: Cell::new(t48), fx_: Cell::new(t50), fy_: Cell::new(t52), S_: JC::new(t55), mT_: JC::new(t56), sh_: JC::new(t57), gust_: Cell::new(t58), on_: Cell::new(t59), back_: Cell::new(t60), CL_: JC::new(<Arr<Arr<f64>>>::u()) }) });;
        { let t61 = self.g_G_6285.get(); let t62 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &self.f_mix_4(&self.g_G_6285.r().A2_.get(), &Arr::of(vec![255.0, 240.0, 216.0]), 0.35), du_6969), &self.f_mix_4(&self.g_G_6285.r().A2_.get(), &Arr::of(vec![232.0, 238.0, 255.0]), 0.45), ni_6970), self.f_mix_4(&self.f_mix_4(&Arr::of(vec![228.0, 238.0, 252.0]), &self.f_mix_4(&self.g_G_6285.r().A1_.get(), &self.g_G_6285.r().A2_.get(), 0.55), du_6969), &self.f_mix_4(&self.g_G_6285.r().A1_.get(), &self.g_G_6285.r().A2_.get(), 0.9), ni_6970), self.f_mix_4(&self.f_mix_4(&Arr::of(vec![192.0, 210.0, 240.0]), &self.f_mix_4(&self.g_G_6285.r().A1_.get(), &Arr::of(vec![208.0, 120.0, 128.0]), 0.35), du_6969), &self.f_mix_4(&self.g_G_6285.r().A1_.get(), &self.g_G_6285.r().A2_.get(), 0.45), ni_6970), self.f_mix_4(&self.f_mix_4(&Arr::of(vec![164.0, 188.0, 228.0]), &self.f_mix_4(&self.g_G_6285.r().A2_.get(), &Arr::of(vec![255.0, 152.0, 96.0]), 0.5), du_6969), &self.f_mix_4(&self.g_G_6285.r().A0_.get(), &self.g_G_6285.r().A1_.get(), 0.75), ni_6970)]); t61.CL_.set(t62); };
        sr_6992 = self.f_clamp_2_0(((g_6966.d[2].get() * 1.3) - 0.2), 0, 1);
        self.f_sky_943(&m_6954);
        self.f_stars_945((((ni_6970 * (if (page_6963 == Sym(80)) { 0.7 } else { 1.0 })) * m::max(sr_6992, self.f_es_940_0(Sym(147), (if ((page_6963 == Sym(80)) || (page_6963 == Sym(73))) { 0.7 } else { 0.0 }), f64::NAN))) * (1.0 - g_6966.d[3].get())));
        if ((aW_6979 * ni_6970) > 0.02) {
            self.f_auroraBlit_936(((0.62 * aW_6979) * ni_6970), self.g_TT_6287.get());
        }
        self.f_sun_946(&m_6954);
        self.f_meteor_958((aC_6977 * ni_6970));
        self.f_bow_947(self.f_es_940_1(Sym(148), (if (((tr(st_6956.bow_.get()) && (st_6956.age_.get() > 6.0)) && (st_6956.age_.get() < 76.0)) && (tn_6964 == 0)) { 1 } else { 0 }), 0.7));
        self.f_streaks_949(g_6966.d[4].get());
        self.f_clouds_948(&m_6954);
        if ((aP_6978 * ni_6970) > 0.1) {
            self.f_rockets_959((aP_6978 * ni_6970));
        }
        if tr(self.g_ST_6286.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_ST_6286.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.g_G_6285.r().dy_.get(), du_6969, ni_6970], &Arr::<Arr<f64>>::of(vec![self.g_G_6285.r().A0_.get(), self.g_G_6285.r().A1_.get(), self.g_G_6285.r().A2_.get()]), &<Arr<Arr<f64>>>::u(), &self.f_pane_942());
        }
        self.f_storm_950(&m_6954);
        if ((fl_2_9753 * aS_6982) > 0.01) {
            self.f_lite_932_3((self.g_G_6285.r().fx_.get() + 40.0), 30, 44, 18, (fl_2_9753 * 0.5), 0.85, 0.75, 1, 1);
        }
        q_3_9745 = (1.0 - ni_6970);;
        self.f_swallows_951(m::max((aC_6977 * q_3_9745), 0.0));
        self.f_pigeons_953((aO_6980 * q_3_9745));
        self.f_geese_954((aP_6978 * du_6969));
        self.f_balloons_957((aC_6977 * q_3_9745));
        self.f_city_962(&m_6954);
        self.f_windows_963(&m_6954);
        self.f_smoke_964(&m_6954);
        if (g_6966.d[7].get() > 0.02) {
            q_4_9746 = self.f_mix_4(&self.g_G_6285.r().A2_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.12 * self.g_G_6285.r().dy_.get()));;
            a_3_9755 = self.f_es_940_0(Sym(152), (if (page_6963 == Sym(72)) { 1.0 } else { 0.28 }), 0.45);;
            self.f_fogBlit_931(&m_6954, (g_6966.d[7].get() * a_3_9755), ((33.0 + (3.4 * m::sin(((self.g_TT_6287.get() * 0.17) + 0.6)))) + ((1.0 - g_6966.d[7].get()) * 6.0)), 0.26, &q_4_9746, &self.f_mix_4(&q_4_9746, &Arr::of(vec![255.0, 255.0, 255.0]), 0.22), self.g_TT_6287.get());
            if ((a_3_9755 > 0.5) && (self.g_G_6285.r().on_.get() > 0.1)) {
                i_3_9750 = 0;;
                'l4: while (i_3_9750 < 6) {
                    n_6960 = (Arr::<[f64; 2]>::of(vec![[24.0, 40.0], [47.0, 41.0], [63.0, 39.0], [73.0, 36.0], [96.0, 40.0], [107.0, 42.0]])).get(i_3_9750);;
                    self.f_lite_932_5(n_6960[0], n_6960[1], (6 + ((i_3_9750 % 3) * 2)), 5, (((((self.g_G_6285.r().on_.get() * (a_3_9755 - 0.5)) * 0.7) * m::min(1.0, (du_6969 + ni_6970))) * g_6966.d[7].get()) * (0.8 + (0.2 * m::sin(((self.g_TT_6287.get() * 0.5) + (i_3_9750 as f64)))))), 1, 0.72, 0.32, 1);
                    i_3_9750 = i_3_9750 + 1;
                }
            }
        }
        self.f_falls_965();
        self.f_leaves_967(m::max(aW_6979, aS_6982));
        q_5_9747 = self.f_clamp_2_0(((g_6966.d[9].get() - 0.5) * 2.0), 0, 1);;
        if (q_5_9747 > 0.02) {
            self.f_filmBlit_930(q_5_9747, self.g_TT_6287.get(), &self.f_mix_4(&self.f_mix_4(&self.g_G_6285.r().A2_.get(), &self.g_G_6285.r().A1_.get(), (aS_6982 * 0.7)), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), (aS_6982 * 0.8));
        }
        if (g_6966.d[10].get() > 0.02) {
            self.f_frostBlit_927(&m_6954, g_6966.d[10].get(), &self.f_mix_4(&self.f_T_937(&Arr::of(vec![255.0, 255.0, 255.0])), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3));
        }
        if ((g_6966.d[9].get() > 0.02) || (st_6956.D_.r().len() != 0)) {
            self.f_drops_968();
        }
        self.f_hail_969();
        self.f_slush_970();
        self.f_snowPanes_971(&m_6954);
        st_6956.bx_.set((25.0 + (11.0 * m::sin(((self.g_TT_6287.get() * 0.055) + 0.4)))));;
        q_6_9748 = self.f_clamp_2_0((1.0 - (st_6956.hg_.r().get(1) / 34.0)), 0, 1);;
        n_3_9758 = (self.f_clamp_2_0((1.0 - (du_6969 * 1.3)), 0, 1) * self.f_clamp_2_0((((g_6966.d[2].get() * (0.35 + (0.65 * q_6_9748))) + ((if (page_6963 == Sym(80)) { 0 } else { 0 }) as f64)) + (fl_2_9753 * 0.5)), 0, 1));;
        dk_6991 = (1.0 + (fl_2_9753 * 0.22));;
        a_4_9756 = (g_6966.d[13].get() * ((0.12 * q_6_9748) - 0.05));;
        lr_2_9751 = [(((lr_6972.get(0) / 200.0) * dk_6991) + a_4_9756), (((lr_6972.get(1) / 200.0) * dk_6991) + a_4_9756), (((lr_6972.get(2) / 200.0) * dk_6991) + (a_4_9756 * 1.2))];;
        lb_2_9752 = (if ((fl_2_9753 * aG_6981) > 0.05) { self.f_mix_4(&lb_6974, &Arr::of(vec![120.0, 104.0, 184.0]), ((fl_2_9753 * aG_6981) * (1.0 - du_6969))) } else { lb_6974.clone() });;
        self.f_roomBlit_925(&rm_6955, lr_2_9751, [(0.9 * warm_6975), (0.64 * warm_6975), (0.14 * warm_6975)], du_6969, (du_6969 * (1.0 - ((1.0 - sh_6986.get(100)) * 0.6))), [(lb_2_9752.get(0) / 200.0), (lb_2_9752.get(1) / 200.0), (lb_2_9752.get(2) / 200.0)], (n_3_9758 * 1.05), st_6956.bx_.get(), 50, (-0.9), &sh_6986, g_6966.d[9].get(), self.g_TT_6287.get());
        self.f_pool_975(g_6966.d[0].get());
        self.f_glows_976();
        self.f_gleam_977();
        self.f_dust_973(((self.f_clamp_2_0(((g_6966.d[2].get() * 1.3) - 0.2), 0, 1) * (1.0 - (ni_6970 * 0.6))) * (0.35 + (0.65 * sh_6986.get(50)))));
        self.f_leak_974();
        self.f_ship_972();
        self.f_settle_933();
    }

    fn f___frame_983(&self, op_6996: f64, t_6997: f64, dt_6998: f64, tod_6999: Sym, wx_7000: Sym, wind_7001: f64, page_7002: Sym, haze_7003: f64, lights_7004: bool, k_7005: f64, tt_7006: f64, p_7007: f64) {
        let mut o_7008: R<S0> = <R<S0>>::u();
        let mut a_7009: R<S1> = <R<S1>>::u();
        let mut q_7010: R<S2> = <R<S2>>::u();
        let mut q_2_9759: R<S2> = <R<S2>>::u();
        let mut q_4_9761: R<S2> = <R<S2>>::u();
        let mut a_2_9762: R<S1> = <R<S1>>::u();
        let mut a_3_9763: R<S1> = <R<S1>>::u();
        let mut a_4_9764: R<S1> = <R<S1>>::u();
        if (op_6996 == 9.0) {
            self.f_anon_611();
            self.g___c_308.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), attc_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_7008 = R::new(S0 { tod_: Cell::new(tod_6999), wx_: Cell::new(wx_7000), wind_: Cell::new(wind_7001), haze_: Cell::new(haze_7003), lights_: Cell::new(lights_7004), future_: Cell::new(wx_7000), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7002) });
        self.g___c_308.t_.set(t_6997);;
        self.g___c_308.dt_.set(dt_6998);;
        if (op_6996 == 1.0) {
            q_7010 = self.f_evCtx_154(&o_7008, &self.g___c_308);;
            a_7009 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7005)), t0_: Cell::new(t_6997), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7006), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7009.clone());;
            if (a_7009.d_.r().start_.get()).some() {
                self.call0((a_7009.d_.r().start_.get()), &a_7009.clone(), &q_7010.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7009.skip_.get());;
            self.g___dur_311.set(a_7009.dur_.get());;
            if a_7009.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6996 == 2.0) {
            a_2_9762 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9762.clone().some() {
                a_2_9762.tt_.set(tt_7006);;
                a_2_9762.p_.set(p_7007);;
                if (a_2_9762.d_.r().draw_.get()).some() {
                    q_2_9759 = self.f_evCtx_154(&o_7008, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9762.d_.r().draw_.get()), &a_2_9762.clone(), &q_2_9759.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6996 == 3.0) {
            a_3_9763 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9763.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9763.d_.r().end_.get()).some() {
                    q_4_9761 = self.f_evCtx_154(&o_7008, &self.g___c_308);;
                    self.call2((a_3_9763.d_.r().end_.get()), &a_3_9763.clone(), &q_4_9761.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9764 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9764.clone().some() {
            a_4_9764.tt_.set(tt_7006);;
            a_4_9764.p_.set(p_7007);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_979(&self.g___c_308, &o_7008);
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
}
