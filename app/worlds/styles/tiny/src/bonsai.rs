// Converted from the JS world "bonsai" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("bonsai.bin");
static BLOBS: [&[u8]; 30] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/a9c7201f91.bin"), include_bytes!("blobs/e5c360e946.bin"), include_bytes!("blobs/3df1bc0b88.bin"), include_bytes!("blobs/6fe28a55fd.bin"), include_bytes!("blobs/562f73879a.bin"), include_bytes!("blobs/aa7dac4bfe.bin"), include_bytes!("blobs/290966d9b4.bin"), include_bytes!("blobs/65649f9af7.bin"), include_bytes!("blobs/bc4b2e96be.bin"), include_bytes!("blobs/dfd72a9351.bin"), include_bytes!("blobs/0be904c540.bin"), include_bytes!("blobs/ad7416fbd3.bin"), include_bytes!("blobs/501ab31474.bin"), include_bytes!("blobs/92d09c9c78.bin"), include_bytes!("blobs/34c6a91f52.bin"), include_bytes!("blobs/03fa1bd67d.bin"), include_bytes!("blobs/08fd28bdba.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    bons_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), bons_: Ld::ld(r) } } }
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
    sd_: Cell<f64>,
    t_: Cell<f64>,
    w_: JC<Ta<f64>>,
    w1_: JC<Ta<f64>>,
    ev_: Cell<f64>,
    r0_: JC<NMap<R<S11>>>,
    V_: JC<R<S10>>,
    P_: JC<Arr<R<S17>>>,
    gt_: Cell<f64>,
    fx_: Cell<f64>,
    lights_: JC<Arr<[f64; 4]>>,
    now_: Cell<f64>,
    sn_: Cell<f64>,
    wet_: Cell<f64>,
    rb_: Cell<f64>,
    fz_: Cell<f64>,
    bn_: Cell<f64>,
    dro_: JC<Arr<[f64; 3]>>,
    lv_: JC<Arr<R<S18>>>,
    nd_: JC<Arr<R<S19>>>,
    nw_: Cell<f64>,
    lo_: Cell<f64>,
    sg_: Cell<f64>,
    orb_: Cell<f64>,
    lm_: Cell<f64>,
    dp_: Cell<f64>,
    sh_: Cell<f64>,
    ge_: Cell<f64>,
    gn_: Cell<f64>,
    gu_: Cell<f64>,
    lf_: JC<Arr<R<S20>>>,
    r_: JC<R<S21>>,
    sfr_: JC<R<S12>>,
    px0_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { sd_: Ld::ld(r), t_: Ld::ld(r), w_: Ld::ld(r), w1_: Ld::ld(r), ev_: Ld::ld(r), r0_: Ld::ld(r), V_: Ld::ld(r), P_: Ld::ld(r), gt_: Ld::ld(r), fx_: Ld::ld(r), lights_: Ld::ld(r), now_: Ld::ld(r), sn_: Ld::ld(r), wet_: Ld::ld(r), rb_: Ld::ld(r), fz_: Ld::ld(r), bn_: Ld::ld(r), dro_: Ld::ld(r), lv_: Ld::ld(r), nd_: Ld::ld(r), nw_: Ld::ld(r), lo_: Ld::ld(r), sg_: Ld::ld(r), orb_: Ld::ld(r), lm_: Ld::ld(r), dp_: Ld::ld(r), sh_: Ld::ld(r), ge_: Ld::ld(r), gn_: Ld::ld(r), gu_: Ld::ld(r), lf_: Ld::ld(r), r_: Ld::ld(r), sfr_: Ld::ld(r), px0_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S33>>,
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
    dark_: Cell<f64>,
    sunC_: JC<Arr<f64>>,
    rim_: Cell<f64>,
    rimS_: Cell<f64>,
    w1_: JC<Arr<f64>>,
    w2_: JC<Arr<f64>>,
    wt_: JC<Arr<f64>>,
    wd_: JC<Arr<f64>>,
    stC_: JC<Arr<f64>>,
    nd_: JC<Arr<f64>>,
    bam_: JC<Arr<f64>>,
    bamM_: JC<Arr<f64>>,
    bamD_: JC<Arr<f64>>,
    rob_: JC<R<S16>>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r), dark_: Ld::ld(r), sunC_: Ld::ld(r), rim_: Ld::ld(r), rimS_: Ld::ld(r), w1_: Ld::ld(r), w2_: Ld::ld(r), wt_: Ld::ld(r), wd_: Ld::ld(r), stC_: Ld::ld(r), nd_: Ld::ld(r), bam_: Ld::ld(r), bamM_: Ld::ld(r), bamD_: Ld::ld(r), rob_: Ld::ld(r) } } }
pub struct S10 {
    /// wi sc ic c10 c11 wt fo ov c7 c1 c2 gr ss ra st fl sl ha sn
    d: [Cell<f64>; 19],
    x: Extra<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S10: [Sym; 19] = [Sym(186), Sym(180), Sym(185), Sym(190), Sym(192), Sym(184), Sym(179), Sym(193), Sym(191), Sym(188), Sym(189), Sym(182), Sym(181), Sym(175), Sym(187), Sym(183), Sym(177), Sym(176), Sym(178)];
#[inline] fn K_S10_(k: Sym) -> Option<usize> { match k.0 { 186 => Some(0), 180 => Some(1), 185 => Some(2), 190 => Some(3), 192 => Some(4), 184 => Some(5), 179 => Some(6), 193 => Some(7), 191 => Some(8), 188 => Some(9), 189 => Some(10), 182 => Some(11), 181 => Some(12), 175 => Some(13), 187 => Some(14), 183 => Some(15), 177 => Some(16), 176 => Some(17), 178 => Some(18), _ => None } }
impl S10 {
    fn dg(&self, k: Sym) -> f64 { match K_S10_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S10_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S11 {
    v_: Cell<f64>,
    h_: Cell<f64>,
    d_: Cell<f64>,
    g_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { v_: Ld::ld(r), h_: Ld::ld(r), d_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S12 {
    m_: JC<R<S25>>,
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
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S13 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S14 {
    /// day dusk night
    d: [JC<R<S13>>; 3],
    x: Extra<R<S13>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 3] = [Sym(266), Sym(134), Sym(135)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 266 => Some(0), 134 => Some(1), 135 => Some(2), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> R<S13> { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S13>) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S16 {
    /// c d b
    d: [JC<Arr<f64>>; 3],
    x: Extra<Arr<f64>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 3] = [Sym(101), Sym(102), Sym(100)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 101 => Some(0), 102 => Some(1), 100 => Some(2), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    on_: Cell<f64>,
    w_: Cell<f64>,
    k_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    big_: Cell<f64>,
    vy_: Cell<f64>,
    s_: Cell<f64>,
    b_: Cell<f64>,
    sl_: Cell<f64>,
    l_: Cell<f64>,
    z_: Cell<f64>,
    e_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { on_: Ld::ld(r), w_: Ld::ld(r), k_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), big_: Ld::ld(r), vy_: Ld::ld(r), s_: Ld::ld(r), b_: Ld::ld(r), sl_: Ld::ld(r), l_: Ld::ld(r), z_: Ld::ld(r), e_: Ld::ld(r) } } }
pub struct S18 {
    on_: Cell<f64>,
    x_: Cell<f64>,
    b_: Cell<f64>,
    w_: Cell<f64>,
    v_: Cell<f64>,
    h_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { on_: Ld::ld(r), x_: Ld::ld(r), b_: Ld::ld(r), w_: Ld::ld(r), v_: Ld::ld(r), h_: Ld::ld(r) } } }
pub struct S19 {
    on_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    s_: Cell<f64>,
    v_: Cell<f64>,
    e_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { on_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), s_: Ld::ld(r), v_: Ld::ld(r), e_: Ld::ld(r) } } }
pub struct S20 {
    /// a b
    d: [JC<Arr<f64>>; 2],
    x: Extra<Arr<f64>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 2] = [Sym(99), Sym(100)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 99 => Some(0), 100 => Some(1), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S21 {
    at_: Cell<Sym>,
    to_: Cell<Sym>,
    x_: Cell<f64>,
    f_: Cell<f64>,
    tn_: Cell<f64>,
    fly_: Cell<f64>,
    fd_: Cell<f64>,
    tt_: Cell<f64>,
    pre_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { at_: Ld::ld(r), to_: Ld::ld(r), x_: Ld::ld(r), f_: Ld::ld(r), tn_: Ld::ld(r), fly_: Ld::ld(r), fd_: Ld::ld(r), tt_: Ld::ld(r), pre_: Ld::ld(r) } } }
pub struct S22 {
    /// ra ha sl sn fo sc ss gr fl wt ic wi st c1 c2 c10 c7 c11 ov
    d: [JC<Arr<f64>>; 19],
    x: Extra<Arr<f64>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S22: [Sym; 19] = [Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 175 => Some(0), 176 => Some(1), 177 => Some(2), 178 => Some(3), 179 => Some(4), 180 => Some(5), 181 => Some(6), 182 => Some(7), 183 => Some(8), 184 => Some(9), 185 => Some(10), 186 => Some(11), 187 => Some(12), 188 => Some(13), 189 => Some(14), 190 => Some(15), 191 => Some(16), 192 => Some(17), 193 => Some(18), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
    /// ra ha sl sn fo sc ss gr fl wt ic wi st c1 c2 c10 c7 c11 ov
    d: [Cell<[f64; 3]>; 19],
    x: Extra<[f64; 3]>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 19] = [Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 175 => Some(0), 176 => Some(1), 177 => Some(2), 178 => Some(3), 179 => Some(4), 180 => Some(5), 181 => Some(6), 182 => Some(7), 183 => Some(8), 184 => Some(9), 185 => Some(10), 186 => Some(11), 187 => Some(12), 188 => Some(13), 189 => Some(14), 190 => Some(15), 191 => Some(16), 192 => Some(17), 193 => Some(18), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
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
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S25 {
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
    en_: JC<Arr<R<S26>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S26 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S27 {
    _0_: Cell<Sym>,
    _1_: JC<Arr<f64>>,
    _2_: Cell<f64>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S28 {
    sky_: Cell<f64>,
    mtA_: Cell<f64>,
    mtB_: Cell<f64>,
    wood_: Cell<f64>,
    pag_: Cell<f64>,
    roof_: Cell<f64>,
    roof2_: Cell<f64>,
    wall_: Cell<f64>,
    win_: Cell<f64>,
    stone_: Cell<f64>,
    face_: Cell<f64>,
    glz_: Cell<f64>,
    lip_: Cell<f64>,
    foot_: Cell<f64>,
    moss_: Cell<f64>,
    moss2_: Cell<f64>,
    bark_: Cell<f64>,
    bark2_: Cell<f64>,
    dead_: Cell<f64>,
    tile_: Cell<f64>,
    hwal_: Cell<f64>,
    beam_: Cell<f64>,
    hwin_: Cell<f64>,
    pond_: Cell<f64>,
    lacq_: Cell<f64>,
    snow_: Cell<f64>,
    slush_: Cell<f64>,
    cave_: Cell<f64>,
    fsnow_: Cell<f64>,
    rock_: Cell<f64>,
    path_: Cell<f64>,
    run_: Cell<f64>,
    shine_: Cell<f64>,
    lant_: Cell<f64>,
    bowl_: Cell<f64>,
    drip_: Cell<f64>,
    tea_: Cell<f64>,
    bam_: Cell<f64>,
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 { sky_: Ld::ld(r), mtA_: Ld::ld(r), mtB_: Ld::ld(r), wood_: Ld::ld(r), pag_: Ld::ld(r), roof_: Ld::ld(r), roof2_: Ld::ld(r), wall_: Ld::ld(r), win_: Ld::ld(r), stone_: Ld::ld(r), face_: Ld::ld(r), glz_: Ld::ld(r), lip_: Ld::ld(r), foot_: Ld::ld(r), moss_: Ld::ld(r), moss2_: Ld::ld(r), bark_: Ld::ld(r), bark2_: Ld::ld(r), dead_: Ld::ld(r), tile_: Ld::ld(r), hwal_: Ld::ld(r), beam_: Ld::ld(r), hwin_: Ld::ld(r), pond_: Ld::ld(r), lacq_: Ld::ld(r), snow_: Ld::ld(r), slush_: Ld::ld(r), cave_: Ld::ld(r), fsnow_: Ld::ld(r), rock_: Ld::ld(r), path_: Ld::ld(r), run_: Ld::ld(r), shine_: Ld::ld(r), lant_: Ld::ld(r), bowl_: Ld::ld(r), drip_: Ld::ld(r), tea_: Ld::ld(r), bam_: Ld::ld(r) } } }
pub struct S29 {
    c1_: JC<Arr<Ta<i16>>>,
    c2_: JC<Arr<Ta<i16>>>,
    c7_: JC<Arr<Ta<i16>>>,
    c11_: JC<Arr<Ta<i16>>>,
}
impl Ld for S29 { fn ld(r: &mut Rd) -> Self { let _ = &r; S29 { c1_: Ld::ld(r), c2_: Ld::ld(r), c7_: Ld::ld(r), c11_: Ld::ld(r) } } }
pub struct S30 {
    ord: Ord_,
    /// d c o w k b
    d: [JC<Arr<f64>>; 6],
    x: Extra<Arr<f64>>,
}
impl Ld for S30 { fn ld(r: &mut Rd) -> Self { let _ = &r; S30 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S30: [Sym; 6] = [Sym(102), Sym(101), Sym(113), Sym(121), Sym(109), Sym(100)];
#[inline] fn K_S30_(k: Sym) -> Option<usize> { match k.0 { 102 => Some(0), 101 => Some(1), 113 => Some(2), 121 => Some(3), 109 => Some(4), 100 => Some(5), _ => None } }
impl S30 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S30_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S30_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S31 {
    s_: JC<Arr<Sym>>,
    h_: JC<Arr<Sym>>,
    f_: JC<Arr<Sym>>,
    p_: JC<R<S30>>,
}
impl Ld for S31 { fn ld(r: &mut Rd) -> Self { let _ = &r; S31 { s_: Ld::ld(r), h_: Ld::ld(r), f_: Ld::ld(r), p_: Ld::ld(r) } } }
pub struct S32 {
    /// out br rim
    d: [Cell<[f64; 2]>; 3],
    x: Extra<[f64; 2]>,
}
impl Ld for S32 { fn ld(r: &mut Rd) -> Self { let _ = &r; S32 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S32: [Sym; 3] = [Sym(136), Sym(137), Sym(143)];
#[inline] fn K_S32_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 137 => Some(1), 143 => Some(2), _ => None } }
impl S32 {
    fn dg(&self, k: Sym) -> [f64; 2] { match K_S32_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 2]) { match K_S32_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S33 {
}
impl Ld for S33 { fn ld(r: &mut Rd) -> Self { let _ = &r; S33 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S14>,
    g_SKY_KEYS_85: Arr<R<S15>>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___L1_306: u16,
    g___c_311: R<S7>,
    g_DATA_3701: Arr<R<S2>>,
    g_MAPS_3706: Arr<R<S1>>,
    g_NZ_3707: Ta<f32>,
    g_C64_3708: Sym,
    g_RAMP_3710: Arr<Arr<[f64; 3]>>,
    g_GAP_3711: Arr<f64>,
    g_BLT_3712: Arr<f64>,
    g_PUL_3713: Arr<Arr<[f64; 2]>>,
    g_PG_5948: Arr<Sym>,
    g_T1_5950: Arr<Arr<[f64; 3]>>,
    g_T2_5951: Arr<Arr<[f64; 3]>>,
    g_T3_5952: Arr<Arr<[f64; 3]>>,
    g_AMB_5953: Arr<Arr<[f64; 3]>>,
    g_SUN_5954: Arr<Arr<[f64; 3]>>,
    g_LV_5955: R<S22>,
    g_LT_5956: R<S23>,
    g_LK_5957: Arr<Sym>,
    g_ORBV_5958: Arr<[f64; 3]>,
    g_LMP_5959: Arr<[f64; 3]>,
    g_MT_5960: Arr<R<S27>>,
    g_M_5961: R<S28>,
    g_IDX_5963: Ta<u8>,
    g_L0_5964: Ta<u8>,
    g_L1_5965: Ta<u8>,
    g_L2_5966: Ta<u8>,
    g_SNT_5967: Ta<u8>,
    g_SKF_5968: Ta<f32>,
    g_FOGF_5969: Ta<f32>,
    g_TPX_5974: Arr<f64>,
    g_PDS_5980: Arr<[f64; 5]>,
    g_BRN_5981: Arr<Arr<[f64; 2]>>,
    g_FARP_5982: Ta<u8>,
    g_FLP_5983: Arr<f64>,
    g_PUD_5984: Arr<f64>,
    g_PND_5985: Arr<f64>,
    g_SURF_5986: Arr<f64>,
    g_TM_5987: Ta<u8>,
    g_PADP_5989: Arr<Ta<i16>>,
    g_PTOP_5990: Arr<NMap<f64>>,
    g_PBOT_5991: Arr<NMap<f64>>,
    g_CM_5994: R<S29>,
    g_FLA_5999: Cell<f64>,
    g_RMP_6000: Ta<u8>,
    g_SKR_6001: Ta<u8>,
    g_S_SN_6013: JC<Arr<f64>>,
    g_LEAF_6017: Arr<Arr<Sym>>,
    g_ROB_6020: R<S31>,
    g_BOW_6023: Arr<f64>,
    g_BWC_6024: Arr<[f64; 3]>,
    g_SPX_6039: Arr<f64>,
    g_PIL_6042: Arr<[f64; 3]>,
    g_PER_6049: R<S32>,
    g_BIRD_6050: Arr<Arr<Sym>>,
    g_x_6092: Cell<i64>,
    g_y_6093: Cell<i64>,
}
impl Core for W {
    const ID: &'static str = "bonsai";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___c_311: Ld::ld(r), g_DATA_3701: Ld::ld(r), g_MAPS_3706: Ld::ld(r), g_NZ_3707: Ld::ld(r), g_C64_3708: Ld::ld(r), g_RAMP_3710: Ld::ld(r), g_GAP_3711: Ld::ld(r), g_BLT_3712: Ld::ld(r), g_PUL_3713: Ld::ld(r), g_PG_5948: Ld::ld(r), g_T1_5950: Ld::ld(r), g_T2_5951: Ld::ld(r), g_T3_5952: Ld::ld(r), g_AMB_5953: Ld::ld(r), g_SUN_5954: Ld::ld(r), g_LV_5955: Ld::ld(r), g_LT_5956: Ld::ld(r), g_LK_5957: Ld::ld(r), g_ORBV_5958: Ld::ld(r), g_LMP_5959: Ld::ld(r), g_MT_5960: Ld::ld(r), g_M_5961: Ld::ld(r), g_IDX_5963: Ld::ld(r), g_L0_5964: Ld::ld(r), g_L1_5965: Ld::ld(r), g_L2_5966: Ld::ld(r), g_SNT_5967: Ld::ld(r), g_SKF_5968: Ld::ld(r), g_FOGF_5969: Ld::ld(r), g_TPX_5974: Ld::ld(r), g_PDS_5980: Ld::ld(r), g_BRN_5981: Ld::ld(r), g_FARP_5982: Ld::ld(r), g_FLP_5983: Ld::ld(r), g_PUD_5984: Ld::ld(r), g_PND_5985: Ld::ld(r), g_SURF_5986: Ld::ld(r), g_TM_5987: Ld::ld(r), g_PADP_5989: Ld::ld(r), g_PTOP_5990: Ld::ld(r), g_PBOT_5991: Ld::ld(r), g_CM_5994: Ld::ld(r), g_FLA_5999: Ld::ld(r), g_RMP_6000: Ld::ld(r), g_SKR_6001: Ld::ld(r), g_S_SN_6013: Ld::ld(r), g_LEAF_6017: Ld::ld(r), g_ROB_6020: Ld::ld(r), g_BOW_6023: Ld::ld(r), g_BWC_6024: Ld::ld(r), g_SPX_6039: Ld::ld(r), g_PIL_6042: Ld::ld(r), g_PER_6049: Ld::ld(r), g_BIRD_6050: Ld::ld(r), g_x_6092: Ld::ld(r), g_y_6093: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_968(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_967(&self) {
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

    fn f_open_592(&self, n_3751: f64) -> R<S1> {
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
        let mut k_2_8005: i64 = 0;
        let mut k_3_8006: i64 = 0;
        let mut k_4_8007: i64 = 0;
        let mut i_2_8008: i64 = 0;
        let mut i_3_8009: i64 = 0;
        let mut i_4_8010: i64 = 0;
        let mut p_2_8015: i64 = 0;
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
        i_2_8008 = 0;;
        'l2: while (i_2_8008 < self.st.len(s_3752)) {
            v_3758 = (i32i(i32i(i32i(v_3758) << (6 & 31))) | i32f(L_3753.get((self.st.char_at(s_3752, (i_2_8008 as f64)).0 as f64))));;
            k_3759 = (k_3759 + 6);;
            if (k_3759 >= 8) {
                k_3759 = (k_3759 - 8);;
                let _ = B_3757.push(((i32i((i32i(v_3758) >> (k_3759 & 31))) & i32i(255)) as f64));
                v_3758 = (i32i(v_3758) & i32i((i32i(i32i(1) << (k_3759 & 31)) - 1)));;
            }
            i_2_8008 = i_2_8008 + 1;
        }
        i_3_8009 = 0;;
        'l3: while (i_3_8009 < 4) {
            code_3761.set(((code_3761.get() * 256.0) + { let t0 = B_3757.get({ let o_ = at_3762.get(); at_3762.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8009 = i_3_8009 + 1;
        }
        y_3756 = 0;;
        'l4: while (y_3756 < 40) {
            x_3755 = 0;;
            'l5: while (x_3755 < 148) {
                'c5: {
                    i_4_8010 = ((y_3756 * 148) + x_3755);;
                    l_3767 = (if (x_3755 != 0) { (i_4_8010 - 1) } else { (-1) });;
                    u_3768 = (if (y_3756 != 0) { (i_4_8010 - 148) } else { (-1) });;
                    a_3770 = { let t1 = i_4_8010; let t2 = self.f_sym_594((((((if (l_3767 < 0) { 0 } else { A_3764.geti(l_3767) }) * 16) + ((if (u_3768 < 0) { 0 } else { A_3764.geti(u_3768) }) * 4)) + (if ((u_3768 < 0) || (x_3755 == (148 - 1))) { 0 } else { A_3764.geti((u_3768 + 1)) })) * 4), 2, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); A_3764.seti(t1, t2); t2 };;
                    if !(a_3770 != 0) {
                        if (l_3767 >= 0) {
                            H_3765.seti(i_4_8010, H_3765.geti(l_3767));;
                            U_3766.seti(i_4_8010, U_3766.geti(l_3767));;
                        }
                        break 'c5;
                    }
                    p_3769 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { H_3765.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { H_3765.geti(l_3767) } else { (i32i(((H_3765.geti(l_3767) + H_3765.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    k_2_8005 = (if ((l_3767 < 0) || (u_3768 < 0)) { 0 } else { 3.min((H_3765.geti(l_3767) - H_3765.geti(u_3768)).abs()) });;
                    { let t3 = i_4_8010; let t4 = self.f_sym_594((1024 + (((p_3769 * 4) + k_2_8005) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); H_3765.seti(t3, t4); };
                    k_3_8006 = (H_3765.geti(i_4_8010) - p_3769);;
                    k_4_8007 = (if (k_3_8006 < (-1)) { 0 } else { (if (k_3_8006 < 0) { 1 } else { (if (k_3_8006 == 0) { 2 } else { (if (k_3_8006 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8015 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { U_3766.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { U_3766.geti(l_3767) } else { (i32i(((U_3766.geti(l_3767) + U_3766.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8010; let t6 = self.f_sym_594((4096 + (((p_2_8015 * 5) + k_4_8007) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); U_3766.seti(t5, t6); };
                }
                x_3755 = x_3755 + 1;
            }
            y_3756 = y_3756 + 1;
        }
        return { let t7 = n_3751; let t8 = R::new(S1 { A_: JC::new(A_3764.clone()), H_: JC::new(H_3765.clone()), U_: JC::new(U_3766.clone()) }); self.g_MAPS_3706.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4015: i64 = 0;
        i_4015 = 0;
        'l1: while (i_4015 < 11) {
            let _ = self.f_open_592((i_4015 as f64));
            i_4015 = i_4015 + 1;
        }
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
        let mut c_2_6859: Arr<f64> = <Arr<f64>>::u();
        c_2_6859 = self.f_C_1(&c_343);;
        r_344 = self.f_lin_9(c_2_6859.get(0));
        g_345 = self.f_lin_9(c_2_6859.get(1));
        b_346 = self.f_lin_9(c_2_6859.get(2));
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
        let mut l_2_6860: f64 = f64::NAN;
        let mut m_2_6861: f64 = f64::NAN;
        let mut s_2_6862: f64 = f64::NAN;
        l_351 = ((L_350[0] + (0.3963377774 * L_350[1])) + (0.2158037573 * L_350[2]));
        m_352 = ((L_350[0] - (0.1055613458 * L_350[1])) - (0.0638541728 * L_350[2]));
        s_353 = ((L_350[0] - (0.0894841775 * L_350[1])) - (1.291485548 * L_350[2]));
        l_2_6860 = ((l_351 * l_351) * l_351);;
        m_2_6861 = ((m_352 * m_352) * m_352);;
        s_2_6862 = ((s_353 * s_353) * s_353);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6860) - (3.3077115913 * m_2_6861)) + (0.2309699292 * s_2_6862))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6860) + (2.6097574011 * m_2_6861)) - (0.3413193965 * s_2_6862))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6860) - (0.7034186147 * m_2_6861)) + (1.707614701 * s_2_6862))) as f64)]);
    }

    fn f_mixLab_14(&self, a_355: &Arr<f64>, b_356: &Arr<f64>, t_357: f64) -> Arr<f64> {
        let mut A_358: [f64; 3] = <[f64; 3]>::u();
        let mut B_359: [f64; 3] = <[f64; 3]>::u();
        A_358 = self.f_labOf_13(&a_355);
        B_359 = self.f_labOf_13(&b_356);
        return self.f_fromLab_12([(A_358[0] + ((B_359[0] - A_358[0]) * t_357)), (A_358[1] + ((B_359[1] - A_358[1]) * t_357)), (A_358[2] + ((B_359[2] - A_358[2]) * t_357))]);
    }

    fn f_skyAt_75(&self, el_719: f64) -> Arr<Arr<f64>> {
        let mut k_720: Arr<R<S15>> = <Arr<R<S15>>>::u();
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

    fn f_wk_88(&self, c_817: &R<S7>, o_818: &R<S0>) -> R<S9> {
        let mut s_819: R<S5> = <R<S5>>::u();
        let mut T_820: R<S13> = <R<S13>>::u();
        let mut dt_821: f64 = f64::NAN;
        let mut t_822: f64 = f64::NAN;
        let mut storm_823: bool = false;
        let mut kk_824: f64 = f64::NAN;
        let mut wf_825: f64 = f64::NAN;
        let mut el_826: f64 = f64::NAN;
        s_819 = c_817.st_.r().wk_.get();
        if !s_819.clone().some() {
            s_819 = { let t0 = c_817.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_818.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_818.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_818.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_820 = { let t2 = self.g_TOD_84.dg(o_818.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_821 = m::min(0.1, { let t3 = c_817.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_822 = c_817.t_.get();
        storm_823 = (o_818.wx_.get() == Sym(130));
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
        {  let t16 = self.f_clamp_2_0((s_819.sa_.get() + (dt_821 * (if (o_818.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_818.wx_.get() == Sym(132)) || storm_823) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_819.sa_.set(t16); };
        el_826 = s_819.el_.get();
        return { let t17: f64 = t_822; let t18: f64 = dt_821; let t19: R<S5> = s_819.clone(); let t20: f64 = el_826; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_826); let t22: f64 = self.f_clamp_2_0(((el_826 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_819.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_819.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_826 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_826) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_826 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_819.wind_.get(); let t29: f64 = wf_825; let t30: f64 = s_819.dr_.get(); let t31: f64 = s_819.sw_.get(); let t32: f64 = s_819.fl_.get(); let t33: Sym = o_818.wx_.get(); let t34: bool = ((o_818.wx_.get() == Sym(132)) || storm_823); let t35: bool = (o_818.wx_.get() == Sym(131)); let t36: bool = storm_823; let t37: bool = (o_818.wx_.get() != Sym(133)); let t38: bool = o_818.lights_.get(); let t39: f64 = o_818.haze_.get(); let t40: Sym = o_818.future_.get(); let t41: f64 = s_819.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41), dark_: Cell::new(f64::NAN), sunC_: JC::new(<Arr<f64>>::u()), rim_: Cell::new(f64::NAN), rimS_: Cell::new(f64::NAN), w1_: JC::new(<Arr<f64>>::u()), w2_: JC::new(<Arr<f64>>::u()), wt_: JC::new(<Arr<f64>>::u()), wd_: JC::new(<Arr<f64>>::u()), stC_: JC::new(<Arr<f64>>::u()), nd_: JC::new(<Arr<f64>>::u()), bam_: JC::new(<Arr<f64>>::u()), bamM_: JC::new(<Arr<f64>>::u()), bamD_: JC::new(<Arr<f64>>::u()), rob_: JC::new(<R<S16>>::u()) }) };
    }

    fn f_smooth01_150_0(&self, p_1389: f64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - (a_1390 as f64)) / ((b_1391 - a_1390) as f64)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_T_962(&self, tb_6807: &Arr<Arr<[f64; 3]>>, w_6787: &Ta<f64>, dy_6790: f64, dk_6788: f64, nt_6789: f64) -> Arr<f64> {
        let mut r_6808: f64 = f64::NAN;
        let mut g_6809: f64 = f64::NAN;
        let mut b_6810: f64 = f64::NAN;
        let mut i_6811: i64 = 0;
        let mut v_6812: f64 = f64::NAN;
        let mut z_6813: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        r_6808 = 1e-7;
        g_6809 = 1e-7;
        b_6810 = 1e-7;
        i_6811 = 0;;
        'l1: while (i_6811 < 12) {
            'c1: {
                v_6812 = w_6787.get(i_6811);;
                if (v_6812 < 0.002) {
                    break 'c1;
                }
                z_6813 = tb_6807.get(i_6811);;
                r_6808 = (r_6808 + (v_6812 * (((z_6813.at(0)[0] * dy_6790) + (z_6813.at(1)[0] * dk_6788)) + (z_6813.at(2)[0] * nt_6789))));;
                g_6809 = (g_6809 + (v_6812 * (((z_6813.at(0)[1] * dy_6790) + (z_6813.at(1)[1] * dk_6788)) + (z_6813.at(2)[1] * nt_6789))));;
                b_6810 = (b_6810 + (v_6812 * (((z_6813.at(0)[2] * dy_6790) + (z_6813.at(1)[2] * dk_6788)) + (z_6813.at(2)[2] * nt_6789))));;
            }
            i_6811 = i_6811 + 1;
        }
        return Arr::<f64>::of(vec![r_6808, g_6809, b_6810]);
    }

    fn f_smooth01_150_1(&self, p_1389: f64, a_1390: i64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - (a_1390 as f64)) / (b_1391 - (a_1390 as f64))), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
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

    fn f_make_595(&self, c_3781: &R<S24>) -> R<S12> {
        let mut f_3782: R<S12> = <R<S12>>::u();
        f_3782 = R::new(S12 { m_: JC::new(<R<S25>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3781.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3781.tint_.get().is_nan()) { 0.45 } else { c_3781.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3781.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3781.rain_.get().is_nan()) { 1.0 } else { c_3781.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3781.ground_.get(); if tr(t7) { t7 } else { c_3781.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3781.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3781.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3781.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3781.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3781.haze_.get().is_nan()) { 0.2 } else { c_3781.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3781.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3781.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3781.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3781.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3781.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3781.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3781.flash_.get().is_nan()) { 1.0 } else { c_3781.flash_.get() })), top_: Cell::new((if (c_3781.top_.get().is_nan()) { 1.0 } else { c_3781.top_.get() })), pt_: Cell::new(0.0) });
        f_3782.sy_.set(((f_3782.base_.get() - f_3782.top_.get()) / 29.0));;
        f_3782.sa_.set(m::min((f_3782.sy_.get() * 1.08), 1.0));;
        if !f_3782.free_.get().some() {
            f_3782.free_.set([f_3782.x0_.get(), f_3782.x1_.get()]);;
        }
        f_3782.sx_.set((if (c_3781.size_.get() == Sym(140)) { 1.0 } else { (if (c_3781.size_.get() == Sym(139)) { 0.66 } else { (if (c_3781.size_.get() == Sym(141)) { 0.42 } else { ((c_3781.size_.get().some() || tr(m::min(1.0, (f_3782.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8018: i64 = 0;
        o_3799 = Arr::<f64>::of(vec![]);
        i_3796 = 0;;
        'l1: while (i_3796 < K_3787) {
            let _ = o_3799.push((i_3796 as f64));
            i_3796 = i_3796 + 1;
        }
        i_2_8018 = (K_3787 - 1);;
        'l2: while (i_2_8018 > 0) {
            j_3797 = i64f(m::floor((self.f_hs_588_0((id_3783 + ((b_3795 * 17) as f64)), i_2_8018) * ((i_2_8018 + 1) as f64))));;
            v_3798 = o_3799.get(i_2_8018);;
            o_3799.set(i_2_8018, o_3799.get(j_3797));;
            o_3799.set(j_3797, v_3798);;
            i_2_8018 = i_2_8018 - 1;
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
        L_3786 = { let t0 = only_3785; if t0.some() { t0 } else { Sym(142) } };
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
        let mut j_2_8002: i64 = 0;
        let mut f_2_8003: f64 = f64::NAN;
        let mut g_2_8004: f64 = f64::NAN;
        i_3745 = i64f(m::floor(x_3743));
        j_3746 = i64f(m::floor(y_3744));
        f_3747 = (x_3743 - (i_3745 as f64));
        g_3748 = (y_3744 - (j_3746 as f64));
        f_2_8003 = ((f_3747 * f_3747) * (3.0 - (2.0 * f_3747)));;
        g_2_8004 = ((g_3748 * g_3748) * (3.0 - (2.0 * g_3748)));;
        a_3749 = i32i(i32i((i32i(j_3746) & i32i(63))) << (6 & 31));;
        b_3750 = i32i(i32i((i32i((j_3746 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8002 = (i32i((i_3745 + 1)) & i32i(63));;
        i_3745 = (i32i(i_3745) & i32i(63));;
        return ((((l_g_NZ_3707.get((a_3749 + i_3745)) * (1.0 - f_2_8003)) + (l_g_NZ_3707.get((a_3749 + j_2_8002)) * f_2_8003)) * (1.0 - g_2_8004)) + (((l_g_NZ_3707.get((b_3750 + i_3745)) * (1.0 - f_2_8003)) + (l_g_NZ_3707.get((b_3750 + j_2_8002)) * f_2_8003)) * g_2_8004));
    }

    fn f_cl_590_2(&self, v_3740: f64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < (a_3741 as f64)) { (a_3741 as f64) } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_cl_590_3(&self, v_3740: f64, a_3741: f64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { a_3741 } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_fit_598(&self, f_3800: &R<S12>) {
        let mut k_3801: R<S2> = <R<S2>>::u();
        let mut M_3802: R<S1> = <R<S1>>::u();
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
        let mut m_3828: R<S25> = <R<S25>>::u();
        let mut cw_3829: f64 = f64::NAN;
        let mut lo_3830: f64 = f64::NAN;
        let mut hi_3831: f64 = f64::NAN;
        let mut ma_3832: f64 = f64::NAN;
        let mut mb_3833: f64 = f64::NAN;
        let mut y_2_8021: i64 = 0;
        let mut y_3_8022: i64 = 0;
        let mut y_4_8023: i64 = 0;
        let mut y_5_8024: i64 = 0;
        let mut y_6_8025: i64 = 0;
        let mut x_3_8027: i64 = 0;
        let mut x_4_8028: i64 = 0;
        let mut x_5_8029: i64 = 0;
        let mut d_3_8031: f64 = f64::NAN;
        let mut c_3_8033: i64 = 0;
        let mut c_4_8034: i64 = 0;
        let mut c_5_8035: i64 = 0;
        let mut b_3_8037: f64 = f64::NAN;
        let mut a_3_8039: f64 = f64::NAN;
        let mut a_4_8040: f64 = f64::NAN;
        let mut i_3_8042: i64 = 0;
        let mut i_4_8043: i64 = 0;
        let mut i_5_8044: i64 = 0;
        let mut p_3_8046: i64 = 0;
        let mut p_4_8047: f64 = f64::NAN;
        let mut j_3_8049: i64 = 0;
        let mut j_4_8050: i64 = 0;
        let mut q_3_8052: i64 = 0;
        let mut q_4_8053: f64 = f64::NAN;
        let mut g_3_8055: i64 = 0;
        let mut g_4_8056: f64 = f64::NAN;
        let mut g_5_8057: f64 = f64::NAN;
        let mut g_6_8058: f64 = f64::NAN;
        let mut g_7_8059: f64 = f64::NAN;
        let mut g_8_8060: f64 = f64::NAN;
        let mut e_3_8062: f64 = f64::NAN;
        let mut e_4_8063: R<S26> = <R<S26>>::u();
        let mut hi_3_8066: f64 = f64::NAN;
        let mut lo_3_8068: f64 = f64::NAN;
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
                g_3_8055 = ((((y_3814 + 1) * s_3811) + x_3813) + 1);;
                if (a_3817 > 0.0) {
                    A_3825.set(g_3_8055, (a_3817 / d_3820));;
                    H_3826.set(g_3_8055, ((b_3818 / a_3817) / 15.0));;
                    U_3827.set(g_3_8055, ((c_3819 / a_3817) / 15.0));;
                }
                x_3813 = x_3813 + 1;
            }
            y_3814 = y_3814 + 1;
        }
        e_3_8062 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3807))));;
        if (e_3_8062 > 1.01) {
            i_3_8042 = 0;;
            'l5: while (i_3_8042 < A_3825.len()) {
                { let t0 = i_3_8042; let t1 = self.f_cl_590_0((0.45 + ((H_3826.get(i_3_8042) - 0.45) * e_3_8062)), 0, 1); H_3826.set(t0, t1); };
                { let t2 = i_3_8042; let t3 = self.f_cl_590_0((0.4 + ((U_3827.get(i_3_8042) - 0.4) * e_3_8062)), 0, 1); U_3827.set(t2, t3); };
                i_3_8042 = i_3_8042 + 1;
            }
        }
        m_3828 = {  let t4 = R::new(S25 { w_: Cell::new((w_3809 as f64)), h_: Cell::new((h_3810 as f64)), sx_: Cell::new(sx_3807), sy_: Cell::new(sy_3808), A_: JC::new(A_3825.clone()), H_: JC::new(H_3826.clone()), U_: JC::new(U_3827.clone()), a_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), t_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), by_: JC::new(Ta::<i16>::new((w_3809 as f64))), ty_: JC::new(Ta::<i16>::new((w_3809 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3809 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3810 as f64))), rn_: JC::new(k_3801.r_.get()), fl_: Cell::new(fl_3812), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S26>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3800.m_.set(t4.clone()); t4 };;
        x_3_8027 = 0;;
        'l6: while (x_3_8027 < w_3809) {
            { let t8 = m_3828.by_.get(); let t9 = x_3_8027; let t10 = { let t5 = m_3828.ty_.get(); let t6 = x_3_8027; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8021 = 0;;
            'l7: while (y_2_8021 < h_3810) {
                if (A_3825.get(((((y_2_8021 + 1) * s_3811) + x_3_8027) + 1)) > 0.6) {
                    if (m_3828.ty_.r().geti(x_3_8027) < 0) {
                        m_3828.ty_.r().seti(x_3_8027, y_2_8021);;
                    }
                    m_3828.by_.r().seti(x_3_8027, y_2_8021);;
                }
                y_2_8021 = y_2_8021 + 1;
            }
            x_3_8027 = x_3_8027 + 1;
        }
        ma_3832 = 0.0;
        mb_3833 = 0.0;
        m_3828.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3828.en_.set(Arr::<R<S26>>::of(vec![]));;
        i_4_8043 = 0;;
        'l8: while (i_4_8043 < 2) {
            c_3_8033 = 0;; y_3_8022 = 1;;
            'l9: while (y_3_8022 <= h_3810) {
                if (A_3825.get(((y_3_8022 * s_3811) + (if (i_4_8043 != 0) { (w_3809 - 1) } else { 2 }))) > 0.5) {
                    c_3_8033 = c_3_8033 + 1;
                }
                y_3_8022 = y_3_8022 + 1;
            }
            q_3_8052 = i64f({ let t11 = m_3828.L_.get(); let t12 = i_4_8043; let t13 = ((if (tr(k_3801.c_.get()) && ((c_3_8033 as f64) > (3.0 * sy_3808))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3807 * 1.1))) * self.f_cl_590_1((((c_3_8033 as f64) / 17.0) / sy_3808), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8063 = R::new(S26 { p_: JC::new(Ta::<i32>::new(((q_3_8052 * h_3810) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8052 * h_3810) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8052 * h_3810) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8052 as f64))) });;
            let _ = m_3828.en_.r().push(e_4_8063.clone());
            d_3_8031 = (((f_3800.storm_.get() * 5.0) + (f_3800.id_.get() % 97.0)) + ((i_4_8043 * 40) as f64));;
            x_4_8028 = 0;;
            'l10: while (x_4_8028 < q_3_8052) {
                u_3806 = (((x_4_8028 as f64) + 0.5) / (q_3_8052 as f64));;
                j_3_8049 = (w_3809 - 1).min((3 + i64f(m::round(((x_4_8028 as f64) * 1.35)))));;
                if (i_4_8043 != 0) {
                    j_3_8049 = ((w_3809 - 1) - j_3_8049);;
                }
                g_4_8056 = m::max(0.0, (1.0 - (1.12 * u_3806)));;
                a_3_8039 = self.f_cl_590_1((m::pow(g_4_8056, 0.95) * (1.0 + ((0.55 * u_3806) * ((self.f_nz_591(((((x_4_8028 as f64) * 0.17) / sx_3807) + d_3_8031), 3.0) * 2.0) + self.f_nz_591(((((x_4_8028 as f64) * 0.45) / sx_3807) + d_3_8031), 9.0))))), 0.05, 1);;
                a_4_8040 = (1.0 - ((1.0 - a_3_8039) * m::min(1.0, ((x_4_8028 as f64) / 3.0))));;
                b_3_8037 = (((25.5 - (4.0 * u_3806)) + (3.0 * self.f_nz_591(((((x_4_8028 as f64) * 0.09) / sx_3807) + d_3_8031), 20.0))) * sy_3808);;
                lo_3830 = { let a_ = -1.0; hi_3831 = a_; a_ };;
                y_4_8023 = (h_3810 - 1);;
                'l11: while (y_4_8023 >= 0) {
                    if (A_3825.get(((((y_4_8023 + 1) * s_3811) + j_3_8049) + 1)) > 0.5) {
                        if (hi_3831 < 0.0) {
                            hi_3831 = (y_4_8023 as f64);;
                        }
                        lo_3830 = (y_4_8023 as f64);;
                    } else {
                        if ((hi_3831 >= 0.0) && ((lo_3830 - (y_4_8023 as f64)) > (1.5 * sy_3808))) {
                            break 'l11;
                        }
                    }
                    y_4_8023 = y_4_8023 - 1;
                }
                if ((x_4_8028 != 0) && (hi_3831 >= 0.0)) {
                    lo_3830 = (ma_3832 + ((lo_3830 - ma_3832) * 0.25));;
                    hi_3831 = (mb_3833 + ((hi_3831 - mb_3833) * 0.25));;
                } else {
                    if (x_4_8028 != 0) {
                        lo_3830 = ma_3832;;
                        hi_3831 = mb_3833;;
                    }
                }
                ma_3832 = lo_3830;;
                mb_3833 = hi_3831;;
                e_4_8063.m_.r().set(x_4_8028, (0.85 * m::min(1.0, (((x_4_8028 + 1) as f64) / 4.0))));;
                y_5_8024 = 0;;
                'l12: while (y_5_8024 < h_3810) {
                    'c12: {
                        g_5_8057 = (b_3_8037 + ((((y_5_8024 as f64) + 0.5) - b_3_8037) / (if ((y_5_8024 as f64) < b_3_8037) { a_4_8040 } else { (0.2 + (0.8 * a_4_8040)) })));;
                        p_3_8046 = i64f(m::floor(g_5_8057));;
                        if (((p_3_8046 < 0) && (k_3801.c_.get() == 2.0)) && (p_3_8046 > (-5))) {
                            p_3_8046 = 0;;
                        }
                        c_4_8034 = ((y_5_8024 * q_3_8052) + x_4_8028);;
                        if ((p_3_8046 < 0) || (p_3_8046 >= h_3810)) {
                            e_4_8063.k_.r().seti(c_4_8034, 0);;
                            break 'c12;
                        }
                        e_4_8063.p_.r().seti(c_4_8034, ((p_3_8046 * w_3809) + j_3_8049));;
                        g_6_8058 = ((0.5 + (self.f_nz_591((((((x_4_8028 as f64) * 0.1) / sx_3807) + ((y_5_8024 as f64) * 0.05)) + d_3_8031), ((((y_5_8024 as f64) * 0.62) / sy_3808) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8028 as f64) * 0.31) / sx_3807) + d_3_8031), ((((y_5_8024 as f64) * 0.9) / sy_3808) + 31.0)) * 0.45));;
                        { let t14 = e_4_8063.k_.get(); let t15 = c_4_8034; let t16 = self.f_cl_590_0((((g_6_8058 + 0.62) - ((1.25 * u_3806) * m::sqrt(u_3806))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8046 as f64) < (lo_3830 - 1.0)) {
                            { let t17 = e_4_8063.k_.get(); let t18 = c_4_8034; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8028 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8059 = self.f_cl_590_0((((p_3_8046 as f64) - lo_3830) / m::max(1.0, (hi_3831 - lo_3830))), 0, 1);;
                        { let t21 = e_4_8063.v_.get(); let t22 = c_4_8034; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8059)) + (0.4 * self.f_nz_591(((((x_4_8028 as f64) * 0.13) / sx_3807) + d_3_8031), ((((y_5_8024 as f64) * 0.3) / sy_3808) + 50.0)))) + ((if ((((if (i_4_8043 != 0) { 1 } else { (-1) }) as f64) * f_3800.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3806 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8024 = y_5_8024 + 1;
                }
                x_4_8028 = x_4_8028 + 1;
            }
            i_4_8043 = i_4_8043 + 1;
        }
        m_3828.F_.set(Ta::<f32>::new(((w_3809 * h_3810) as f64)));;
        i_5_8044 = 0;;
        'l13: while (i_5_8044 < 2) {
            if !tr(m_3828.L_.r().get(i_5_8044)) {
                y_6_8025 = 0;;
                'l14: while (y_6_8025 < h_3810) {
                    'c14: {
                        x_5_8029 = 0;;
                        'l15: while ((x_5_8029 < w_3809) && (A_3825.get((((y_6_8025 + 1) * s_3811) + (if (i_5_8044 != 0) { (w_3809 - x_5_8029) } else { (x_5_8029 + 1) }))) < 0.3)) {
                            m_3828.F_.r().seti(((y_6_8025 * w_3809) + (if (i_5_8044 != 0) { ((w_3809 - 1) - x_5_8029) } else { x_5_8029 })), 1);;
                            x_5_8029 = x_5_8029 + 1;
                        }
                        if (x_5_8029 >= w_3809) {
                            break 'c14;
                        }
                        j_4_8050 = 0;;
                        'l16: while ((j_4_8050 < 26) && ((x_5_8029 + j_4_8050) < w_3809)) {
                            c_5_8035 = (if (i_5_8044 != 0) { (((w_3809 - 1) - x_5_8029) - j_4_8050) } else { (x_5_8029 + j_4_8050) });;
                            g_8_8060 = ((0.45 + (self.f_nz_591(((((c_5_8035 as f64) * 0.09) / sx_3807) + ((i_5_8044 * 40) as f64)), ((((y_6_8025 as f64) * 0.34) / sy_3808) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8035 as f64) * 0.3) / sx_3807), ((((y_6_8025 as f64) * 0.8) / sy_3808) + 90.0)) * 0.35));;
                            { let t24 = m_3828.F_.get(); let t25 = ((y_6_8025 * w_3809) + c_5_8035); let t26 = m::max(m_3828.F_.r().get(((y_6_8025 * w_3809) + c_5_8035)), (1.0 - self.f_cl_590_0((((j_4_8050 as f64) - (sx_3807 * ((6.5 * self.f_cl_590_2(g_8_8060, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8025 as f64) / sy_3808) - 25.5) - (2.0 * self.f_nz_591((((c_5_8035 as f64) * 0.1) / sx_3807), 7.0)))))) * self.f_cl_590_0(((((y_6_8025 as f64) / sy_3808) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8050 = j_4_8050 + 1;
                        }
                    }
                    y_6_8025 = y_6_8025 + 1;
                }
            }
            i_5_8044 = i_5_8044 + 1;
        }
        m_3828.c_.set(k_3801.c_.get());;
        p_4_8047 = ((if fl_3812 { (148.0 - (k_3801.f_.get() + 10.0)) } else { (k_3801.f_.get() + 10.0) }) * sx_3807);;
        q_4_8053 = (f_3800.free_.get()[1] - f_3800.free_.get()[0]);;
        f_3800.rest_.set(((((f_3800.free_.get()[0] + f_3800.free_.get()[1]) / 2.0) - p_4_8047) + (((v3_3805 - 0.5) * q_4_8053) * 0.4)));;
        lo_3_8068 = ((f_3800.x1_.get() - (w_3809 as f64)) + 4.0);;
        hi_3_8066 = (f_3800.x0_.get() - 4.0);;
        if !tr(k_3801.c_.get()) {
            lo_3_8068 = { let a_ = f_3800.rest_.get(); hi_3_8066 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3800.rest_.get(), lo_3_8068, hi_3_8066))) as f64); f_3800.rest_.set(t27); };
        m_3828.Y_.set((i64f(m::round(((f_3800.base_.get() - (30.0 * sy_3808)) + ((v2_3804 - 0.5) * 1.6)))) as f64));;
        f_3800.row_.set(0.0);;
        f_3800.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3740: i64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { (a_3741 as f64) } else { (if ((v_3740 as f64) > b_3742) { b_3742 } else { (v_3740 as f64) }) });
    }

    fn f_step_599(&self, f_3834: &R<S12>, w_3835: f64, t_3836: f64) -> R<S12> {
        let mut dt_3837: f64 = f64::NAN;
        let mut u_3838: f64 = f64::NAN;
        let mut i_3839: f64 = f64::NAN;
        let mut p_3840: f64 = f64::NAN;
        let mut a_3841: f64 = f64::NAN;
        let mut m_3842: R<S25> = <R<S25>>::u();
        let mut k_3843: f64 = f64::NAN;
        let mut x_3844: f64 = f64::NAN;
        let mut n_3845: f64 = f64::NAN;
        let mut w_2_8069: f64 = f64::NAN;
        let mut p_2_8070: i64 = 0;
        let mut p_3_8071: f64 = f64::NAN;
        let mut p_4_8072: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8073: i64 = 0;
        let mut a_3_8074: f64 = f64::NAN;
        let mut u_2_8075: f64 = f64::NAN;
        let mut u_3_8076: f64 = f64::NAN;
        let mut u_4_8077: f64 = f64::NAN;
        let mut i_3_8079: i64 = 0;
        let mut k_3_8081: f64 = f64::NAN;
        let mut k_4_8082: f64 = f64::NAN;
        dt_3837 = (t_3836 - f_3834.t_.get());
        f_3834.t_.set(t_3836);;
        if !((dt_3837 > 0.0) && (dt_3837 < 0.3)) {
            dt_3837 = (if (dt_3837 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8069 = self.f_cl_590_0(w_3835, 0, 1);;
        if !tr(f_3834.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3834.w_.set(t2); t2 }; f_3834.bolt_.set(t1); t1 }; f_3834.flash_.set(t0); };
            if (w_2_8069 < 0.004) {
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
            f_3834.u_.set((if tr(f_3834.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8069) + 1e-9) }));;
            self.f_fit_598(&f_3834);
        }
        m_3842 = f_3834.m_.get();;
        f_3834.born_.set(1.0);;
        p_3840 = (1.0 - w_2_8069);;
        a_3841 = (dt_3837 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3840 - f_3834.u_.get()))))), ((0.03 + (0.7 * (if (f_3834.side_.get() > 0.0) { (1.03 - f_3834.u_.get()) } else { (f_3834.u_.get() + 0.02) }))) + (if (f_3834.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3834.u_.set((if (p_3840 > f_3834.u_.get()) { m::min(p_3840, (f_3834.u_.get() + a_3841)) } else { m::max(p_3840, (f_3834.u_.get() - a_3841)) }));;
        f_3834.w_.set(w_2_8069);;
        u_3838 = self.f_cl_590_0(((f_3834.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3838 >= 0.999) && (w_2_8069 < 0.004)) {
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
        if ((w_2_8069 > 0.8) && (u_3838 < 0.2)) {
            {  let t8 = f_3834.clk_.get(); let t9 = (t8 + dt_3837); f_3834.clk_.set(t9);  };
        }
        {  let t10 = f_3834.ub_.get(); let t11 = (t10 + dt_3837); f_3834.ub_.set(t11);  };
        if (((f_3834.clk_.get() >= f_3834.tb_.get()) && (w_2_8069 > 0.8)) && (u_3838 < 0.2)) {
            i_3839 = ((f_3834.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3834.id_.get() + 5.0), f_3834.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3834.tb_.get(); let t13 = (t12 + self.g_GAP_3711.getf(i_3839)); f_3834.tb_.set(t13);  };
            f_3834.bs_.set(i_3839);;
            f_3834.ub_.set(0.0);;
            k_3843 = f_3834.last_.get();;
            a_2_8073 = 0;;
            'l1: while (a_2_8073 < 6) {
                x_3844 = (0.08 + (0.84 * self.f_hs_588_1(((f_3834.id_.get() + (f_3834.storm_.get() * 7.0)) + ((a_2_8073 * 3) as f64)), f_3834.nb_.get())));;
                if (m::abs((x_3844 - k_3843)) > 0.2) {
                    p_2_8070 = i64f(m::round(((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))) - f_3834.X_.get())));;
                    if (((p_2_8070 > 0) && ((p_2_8070 as f64) < m_3842.w_.get())) && (((m_3842.by_.r().geti(p_2_8070) - m_3842.ty_.r().geti(p_2_8070)) as f64) > (5.0 * m_3842.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8073 = a_2_8073 + 1;
            }
            f_3834.last_.set(x_3844);;
            f_3834.px_.set((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))));;
            p_3_8071 = self.f_cl_590_4(i64f(m::round((f_3834.px_.get() - f_3834.X_.get()))), 0, (m_3842.w_.get() - 1.0));;
            {  let t14 = (if (m_3842.by_.r().getif(p_3_8071) < 0) { (f_3834.base_.get() - (8.0 * m_3842.sy_.get())) } else { ((m_3842.Y_.get() + (m_3842.ty_.r().getif(p_3_8071) as f64)) + (((m_3842.by_.r().getif(p_3_8071) - m_3842.ty_.r().getif(p_3_8071)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3834.nb_.get(), f_3834.id_.get()))))) }); f_3834.py_.set(t14); };
            {  let t15 = f_3834.nb_.get(); let n_ = t15 + 1.0; f_3834.nb_.set(n_);  };
        }
        a_3_8074 = 0.0;;
        f_3834.bolt_.set(1e-9);;
        if (f_3834.ub_.get() < 2.4) {
            p_4_8072 = self.g_PUL_3713.getf(((((f_3834.nb_.get() * 2.0) + f_3834.id_.get()) + f_3834.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                p_4_8072 = self.g_PUL_3713.get(((i32f(f_3834.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8079 = 0;;
            'l2: while (i_3_8079 < p_4_8072.len()) {
                'c2: {
                    u_2_8075 = (f_3834.ub_.get() - p_4_8072.at(i_3_8079)[0]);;
                    if (u_2_8075 < 0.0) {
                        break 'c2;
                    }
                    u_3_8076 = ((if (u_2_8075 < 0.07) { (u_2_8075 / 0.07) } else { m::exp(((-(u_2_8075 - 0.07)) * 4.2)) }) * p_4_8072.at(i_3_8079)[1]);;
                    if (u_3_8076 >= a_3_8074) {
                        a_3_8074 = u_3_8076;;
                        {  let t16 = ((if (((i_3_8079 != 0) && same(f_3834.bid_.get(), f_3834.nb_.get())) && tr(f_3834.pn_.get())) { f_3834.bx_.get() } else { f_3834.px_.get() }) + (((self.f_hs_588_0(f_3834.nb_.get(), i_3_8079) - 0.5) * 17.0) * m_3842.sx_.get())); f_3834.fx_.set(t16); };
                        {  let t17 = (f_3834.py_.get() + (((self.f_hs_588_0(f_3834.nb_.get(), (i_3_8079 + 5)) - 0.5) * 6.0) * m_3842.sy_.get())); f_3834.fy_.set(t17); };
                    }
                }
                i_3_8079 = i_3_8079 + 1;
            }
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                u_4_8077 = ((f_3834.ub_.get() - p_4_8072.at(1)[0]) - 0.03);;
                k_3_8081 = (0.11 + (0.09 * self.f_hs_588_0(f_3834.nb_.get(), 9)));;
                if (u_4_8077 >= 0.0) {
                    f_3834.bolt_.set((if (u_4_8077 < k_3_8081) { 1.0 } else { m::exp(((-(u_4_8077 - k_3_8081)) * 6.0)) }));;
                }
                if (f_3834.bolt_.get() < 0.03) {
                    f_3834.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8082 = (self.f_cl_590_0(((w_2_8069 - 0.7) * 5.0), 0, 1) * f_3834.gain_.get());;
        f_3834.flash_.set((if (a_3_8074 < 0.02) { 1e-9 } else { (a_3_8074 * k_4_8082) }));;
        {  let t18 = f_3834.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8082)); f_3834.bolt_.set(t19);  };
        return f_3834.clone();
    }

    fn f_mix_615(&self, a_4148: &Arr<f64>, b_4149: &Arr<f64>, t_4150: f64) -> Arr<f64> {
        let mut a_4148 = a_4148.clone();
        let mut b_4149 = b_4149.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4148.get(0) + ((b_4149.get(0) - a_4148.get(0)) * t_4150)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4148.get(1) + ((b_4149.get(1) - a_4148.get(1)) * t_4150)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4148.get(2) + ((b_4149.get(2) - a_4148.get(2)) * t_4150)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_clamp_2_1(&self, v_322: f64, a_323: i64, b_324: f64) -> f64 {
        return (if (v_322 < (a_323 as f64)) { (a_323 as f64) } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
    }

    fn f_clamp_2_2(&self, v_322: i64, a_323: i64, b_324: i64) -> i64 {
        return (if (v_322 < a_323) { a_323 } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
    }

    fn f_scl_5(&self, c_331: &Arr<f64>, k_332: f64) -> Arr<f64> {
        let mut c_2_6857: Arr<f64> = <Arr<f64>>::u();
        c_2_6857 = self.f_C_1(&c_331);;
        return Arr::<f64>::of(vec![(self.f_clamp_2_2(i64f(m::round((c_2_6857.get(0) * k_332))), 0, 255) as f64), (self.f_clamp_2_2(i64f(m::round((c_2_6857.get(1) * k_332))), 0, 255) as f64), (self.f_clamp_2_2(i64f(m::round((c_2_6857.get(2) * k_332))), 0, 255) as f64)]);
    }

    fn f_ramps_940(&self, mt_6484: &Arr<R<S27>>, am_6485: &Arr<f64>, su_6486: &Arr<f64>, hz_6487: &Arr<f64>, V_6488: &R<S10>, S_6489: &R<S6>) {
        let l_g_RMP_6000 = self.g_RMP_6000.sl();
        let mut m_6490: i64 = 0;
        let mut s_6491: i64 = 0;
        let mut c_6492: [f64; 3] = <[f64; 3]>::u();
        let mut b_6493: Arr<f64> = <Arr<f64>>::u();
        let mut d_6494: f64 = f64::NAN;
        let mut k2_6495: f64 = f64::NAN;
        let mut f_6496: f64 = f64::NAN;
        let mut i_6497: i64 = 0;
        let mut hh_6498: Arr<f64> = <Arr<f64>>::u();
        m_6490 = 1;;
        'l1: while (m_6490 < 38) {
            b_6493 = mt_6484.at(m_6490)._1_.get();;
            f_6496 = mt_6484.at(m_6490)._2_.get();;
            if ((V_6488.d[5].get() > 0.01) && ((((((((((m_6490 as f64) == self.g_M_5961.moss_.get()) || ((m_6490 as f64) == self.g_M_5961.moss2_.get())) || ((m_6490 as f64) == self.g_M_5961.stone_.get())) || ((m_6490 as f64) == self.g_M_5961.face_.get())) || ((m_6490 as f64) == self.g_M_5961.bark_.get())) || ((m_6490 as f64) == self.g_M_5961.roof_.get())) || ((m_6490 as f64) == self.g_M_5961.tile_.get())) || ((m_6490 as f64) == self.g_M_5961.path_.get())) || ((m_6490 as f64) == self.g_M_5961.rock_.get()))) {
                b_6493 = self.f_mix_615(&b_6493, &self.f_scl_5(&self.f_mix_615(&b_6493, &Arr::of(vec![60.0, 120.0, 168.0]), 0.25), 0.82), V_6488.d[5].get());;
            }
            d_6494 = m::min(1.0, (((f_6496 * (1.0 + V_6488.d[6].get())) + (V_6488.d[6].get() * (if (f_6496 > 0.1) { 0.2 } else { 0.05 }))) + (if ((m_6490 as f64) == self.g_M_5961.pag_.get()) { (V_6488.d[6].get() * (0.12 + (0.26 * m::sin((S_6489.t_.get() * 0.3))))) } else { 0.0 })));;
            hh_6498 = (if (f_6496 > 0.5) { self.f_mix_615(&hz_6487, &Arr::<f64>::of(vec![(hz_6487.get(0) * 0.8), (hz_6487.get(1) * 0.86), (hz_6487.get(2) * 0.98)]), 0.5) } else { hz_6487.clone() });;
            s_6491 = 0;;
            'l2: while (s_6491 < 16) {
                k2_6495 = ((s_6491 as f64) / 15.0);;
                c_6492 = [((b_6493.get(0) * ((am_6485.get(0) * (0.72 + (0.28 * k2_6495))) + ((su_6486.get(0) * k2_6495) * 0.62))) / 255.0), ((b_6493.get(1) * ((am_6485.get(1) * (0.72 + (0.28 * k2_6495))) + ((su_6486.get(1) * k2_6495) * 0.62))) / 255.0), ((b_6493.get(2) * ((am_6485.get(2) * (0.72 + (0.28 * k2_6495))) + ((su_6486.get(2) * k2_6495) * 0.62))) / 255.0)];;
                if (d_6494 > 0.01) {
                    {  let t0 = c_6492[0]; let t1 = (t0 + (((hh_6498.get(0) - c_6492[0]) * d_6494) * 0.8)); c_6492[0] = t1;  };
                    {  let t2 = c_6492[1]; let t3 = (t2 + (((hh_6498.get(1) - c_6492[1]) * d_6494) * 0.8)); c_6492[1] = t3;  };
                    {  let t4 = c_6492[2]; let t5 = (t4 + (((hh_6498.get(2) - c_6492[2]) * d_6494) * 0.8)); c_6492[2] = t5;  };
                }
                i_6497 = (((m_6490 * 16) + s_6491) * 3);;
                l_g_RMP_6000.set(i_6497, m::min(255.0, c_6492[0]));;
                l_g_RMP_6000.set((i_6497 + 1), m::min(255.0, c_6492[1]));;
                l_g_RMP_6000.set((i_6497 + 2), m::min(255.0, c_6492[2]));;
                s_6491 = s_6491 + 1;
            }
            m_6490 = m_6490 + 1;
        }
    }

    fn f_paintSky_920(&self, ov_6316: f64) {
        let l_g_IDX_5963 = self.g_IDX_5963.sl();
        let l_g_SKF_5968 = self.g_SKF_5968.sl();
        let l_g_SKR_6001 = self.g_SKR_6001.sl();
        let mut F_6317: Ta<u8> = <Ta<u8>>::u();
        let mut x_6318: i64 = 0;
        let mut y_6319: i64 = 0;
        let mut i_6320: i64 = 0;
        let mut q_6321: i64 = 0;
        F_6317 = self.g_fb_5.clone();
        y_6319 = 0;;
        'l1: while (y_6319 < 47) {
            x_6318 = 0;;
            'l2: while (x_6318 < 128) {
                'c2: {
                    if (l_g_IDX_5963.geti(((y_6319 * 128) + x_6318)) != 0) {
                        break 'c2;
                    }
                    q_6321 = (((y_6319 * 16) + (i32f(self.f_clamp_2_0((8.0 + (((l_g_SKF_5968.get(((y_6319 * 128) + x_6318)) - 0.5) * 34.0) * ov_6316)), 0, 15)) | i32i(0))) * 3);;
                    i_6320 = (((y_6319 * 128) + x_6318) * 3);;
                    F_6317.seti(i_6320, l_g_SKR_6001.geti(q_6321));;
                    F_6317.seti((i_6320 + 1), l_g_SKR_6001.geti((q_6321 + 1)));;
                    F_6317.seti((i_6320 + 2), l_g_SKR_6001.geti((q_6321 + 2)));;
                }
                x_6318 = x_6318 + 1;
            }
            y_6319 = y_6319 + 1;
        }
    }

    fn f_hsh_622_0(&self, n_4188: f64) -> f64 {
        let mut n_2_8197: f64 = f64::NAN;
        n_2_8197 = (m::sin(((n_4188 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8197 - (i64f(m::floor(n_2_8197)) as f64));
    }

    fn f_hsh_622_1(&self, n_4188: i64) -> f64 {
        let mut n_2_8197: f64 = f64::NAN;
        n_2_8197 = (m::sin((((n_4188 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8197 - (i64f(m::floor(n_2_8197)) as f64));
    }

    fn f_span_616_0(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: [f64; 3], a_4155: f64) {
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

    fn f_px_617_0(&self, x_4161: i64, y_4162: i64, c_4163: [f64; 3], a_4164: f64) {
        let mut c_4163 = c_4163;
        let mut a_4164 = a_4164;
        let mut x_2_8189: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8189 = ((i32i((x_4161 + 512)) | i32i(0)) - 512);;
        if (((x_2_8189 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8189 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_8189 as f64), ((x_2_8189 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), c_4163, a_4164);
    }

    fn f_stars_928(&self, k_6404: &R<S9>, S_6405: &R<S6>, a_6406: f64) {
        let l_g_IDX_5963 = self.g_IDX_5963.sl();
        let mut i_6407: i64 = 0;
        let mut x_6408: i64 = 0;
        let mut y_6409: i64 = 0;
        if (a_6406 < 0.02) {
            return;
        }
        i_6407 = 0;
        'l1: while (i_6407 < 26) {
            x_6408 = (i32f((self.f_hsh_622_0(((i_6407 as f64) * 3.1)) * 128.0)) | i32i(0));
            y_6409 = (i32f((self.f_hsh_622_0((((i_6407 as f64) * 5.7) + 2.0)) * 26.0)) | i32i(0));
            if !(l_g_IDX_5963.geti(((y_6409 * 128) + x_6408)) != 0) {
                self.f_px_617_0(x_6408, y_6409, [232.0, 240.0, 255.0], (a_6406 * ((0.35 + (0.3 * self.f_hsh_622_1((i_6407 * 9)))) + (0.12 * m::sin(((k_6404.t_.get() * 0.8) + (i_6407 as f64)))))));
            }
            i_6407 = i_6407 + 1;
        }
    }

    fn f_span_616_1(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: &Arr<f64>, a_4155: f64) {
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
        let mut x_2_8189: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8189 = ((i32i((x_4161 + 512)) | i32i(0)) - 512);;
        if (((x_2_8189 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8189 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_1((x_2_8189 as f64), ((x_2_8189 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), &c_4163, a_4164);
    }

    fn f_disc_929(&self, cx_6410: i64, cy_6411: f64, r_6412: f64, col_6413: &Arr<f64>, a_6414: f64, gr_6415: i64, gc_6416: &Arr<f64>) {
        let l_g_IDX_5963 = self.g_IDX_5963.sl();
        let mut x_6417: i64 = 0;
        let mut y_6418: i64 = 0;
        let mut d_6419: f64 = f64::NAN;
        let mut i_6420: f64 = f64::NAN;
        let mut e_6421: f64 = f64::NAN;
        y_6418 = 0.max(i64f(m::floor((cy_6411 - (gr_6415 as f64)))));;
        'l1: while ((y_6418 as f64) <= m::min(46.0, (cy_6411 + (gr_6415 as f64)))) {
            x_6417 = 0.max((cx_6410 - gr_6415));;
            'l2: while (x_6417 <= (128 - 1).min((cx_6410 + gr_6415))) {
                'c2: {
                    if (l_g_IDX_5963.geti(((y_6418 * 128) + x_6417)) != 0) {
                        break 'c2;
                    }
                    d_6419 = m::hypot((((x_6417 as f64) + 0.5) - (cx_6410 as f64)), (((y_6418 as f64) + 0.5) - cy_6411));;
                    i_6420 = self.f_clamp_2_0(((r_6412 - d_6419) + 0.5), 0, 1);;
                    if ((i_6420 < 1.0) && (d_6419 < (gr_6415 as f64))) {
                        e_6421 = (1.0 - (d_6419 / (gr_6415 as f64)));
                        self.f_px_617_1(x_6417, y_6418, &gc_6416, (((a_6414 * e_6421) * e_6421) * 0.8));
                    }
                    if (i_6420 > 0.0) {
                        self.f_px_617_1(x_6417, y_6418, &col_6413, (a_6414 * i_6420));
                    }
                }
                x_6417 = x_6417 + 1;
            }
            y_6418 = y_6418 + 1;
        }
    }

    fn f_smooth01_150_2(&self, p_1389: f64, a_1390: f64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - a_1390) / ((b_1391 as f64) - a_1390)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_px_617_2(&self, x_4161: i64, y_4162: f64, c_4163: [f64; 3], a_4164: f64) {
        let mut c_4163 = c_4163;
        let mut a_4164 = a_4164;
        let mut x_2_8189: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8189 = ((i32i((x_4161 + 512)) | i32i(0)) - 512);;
        if (((x_2_8189 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8189 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_8189 as f64), ((x_2_8189 + 1) as f64), ((i32f((y_4162 + 512.0)) | i32i(0)) - 512), c_4163, a_4164);
    }

    fn f_orbs_937(&self, S_6473: &R<S6>, su_6474: &Arr<f64>) {
        let mut e_6475: f64 = f64::NAN;
        let mut a_6476: f64 = f64::NAN;
        let mut my_6477: f64 = f64::NAN;
        e_6475 = S_6473.ev_.get();
        a_6476 = S_6473.orb_.get();
        if (a_6476 < 0.02) {
            return;
        }
        if ((e_6475 > 0.02) && (e_6475 < 1.7)) {
            self.f_disc_929(23, (if (e_6475 < 1.0) { (-8.0 + (38.0 * self.f_smooth01_150_0(e_6475, 0, 1))) } else { (30.0 + (14.0 * self.f_smooth01_150_1(e_6475, 1, 1.6))) }), 5.0, &self.f_mix_615(&Arr::of(vec![255.0, 244.0, 192.0]), &su_6474, 0.35), a_6476, 24, &su_6474);
        }
        if (e_6475 > 1.1) {
            my_6477 = (40.0 - (26.0 * self.f_smooth01_150_2(e_6475, 1.15, 2)));
            self.f_disc_929(121, my_6477, 4.4, &Arr::of(vec![255.0, 248.0, 228.0]), a_6476, 15, &Arr::of(vec![168.0, 196.0, 255.0]));
            if ((a_6476 > 0.3) && (my_6477 < 34.0)) {
                self.f_px_617_2(120, (my_6477 - 2.0), [216.0, 212.0, 228.0], a_6476);
                self.f_px_617_2(122, (my_6477 + 1.0), [216.0, 212.0, 228.0], a_6476);
                self.f_px_617_2(119, (my_6477 + 1.0), [224.0, 220.0, 232.0], a_6476);
            }
        }
    }

    fn f_off_936(&self, v_6471: f64, w_6472: i64) -> f64 {
        return ((-(1.0 - self.f_smooth01_150_0(v_6471, 0, 1))) * (w_6472 as f64));
    }

    fn f_paintCloud_921(&self, P_6322: &Ta<i16>, x0_6323: f64, y0_6324: i64, rp_6325: &Arr<f64>, dk_6326: i64, al_6327: f64) {
        let l_g_IDX_5963 = self.g_IDX_5963.sl();
        let mut F_6328: Ta<u8> = <Ta<u8>>::u();
        let mut i_6329: i64 = 0;
        let mut x_6330: i64 = 0;
        let mut y_6331: i64 = 0;
        let mut q_6332: i64 = 0;
        let mut k_6333: i64 = 0;
        let mut a_6334: f64 = f64::NAN;
        let mut x0_2_9036: i64 = 0;
        let mut y0_2_9037: i64 = 0;
        F_6328 = self.g_fb_5.clone();
        x0_2_9036 = i64f(m::round(x0_6323));;
        y0_2_9037 = y0_6324;;
        i_6329 = 0;;
        'l1: while (i_6329 < P_6322.len()) {
            'c1: {
                x_6330 = (P_6322.geti(i_6329) + x0_2_9036);;
                y_6331 = (P_6322.geti((i_6329 + 1)) + y0_2_9037);;
                if (((((x_6330 < 0) || (x_6330 >= 128)) || (y_6331 < 0)) || (y_6331 >= 46)) || (l_g_IDX_5963.geti(((y_6331 * 128) + x_6330)) != 0)) {
                    break 'c1;
                }
                k_6333 = ((i32i(((P_6322.geti((i_6329 + 2)) * (256 - dk_6326)) + (P_6322.geti((i_6329 + 4)) * dk_6326))) >> (8 & 31)) * 3);;
                a_6334 = (((P_6322.geti((i_6329 + 3)) as f64) / 255.0) * al_6327);;
                q_6332 = (((y_6331 * 128) + x_6330) * 3);;
                { let t0 = q_6332; let t1 = F_6328.geti(t0); let t2 = ((t1 as f64) + ((rp_6325.get(k_6333) - (F_6328.geti(q_6332) as f64)) * a_6334)); F_6328.set(t0, t2);  };
                { let t3 = (q_6332 + 1); let t4 = F_6328.geti(t3); let t5 = ((t4 as f64) + ((rp_6325.get((k_6333 + 1)) - (F_6328.geti((q_6332 + 1)) as f64)) * a_6334)); F_6328.set(t3, t5);  };
                { let t6 = (q_6332 + 2); let t7 = F_6328.geti(t6); let t8 = ((t7 as f64) + ((rp_6325.get((k_6333 + 2)) - (F_6328.geti((q_6332 + 2)) as f64)) * a_6334)); F_6328.set(t6, t8);  };
            }
            i_6329 = (i_6329 + 5);;
        }
    }

    fn f_lum_601(&self, c_3879: &Arr<f64>) -> f64 {
        return ((((c_3879.get(0) * 0.3) + (c_3879.get(1) * 0.59)) + (c_3879.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3880: &R<S12>, hw_3881: [f64; 3], sky_3882: &Arr<Arr<f64>>, tones_3883: &Arr<Arr<f64>>) {
        let mut c_3884: Ta<f64> = <Ta<f64>>::u();
        let mut i_3885: i64 = 0;
        let mut n_3886: i64 = 0;
        let mut u_3887: f64 = f64::NAN;
        let mut k_3888: i64 = 0;
        let mut a_3889: Arr<f64> = <Arr<f64>>::u();
        let mut b_3890: Arr<f64> = <Arr<f64>>::u();
        let mut s_3891: f64 = f64::NAN;
        let mut g_3892: f64 = f64::NAN;
        let mut u_2_8099: f64 = f64::NAN;
        let mut u_4_8101: f64 = f64::NAN;
        let mut n_2_8103: i64 = 0;
        let mut n_3_8104: i64 = 0;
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
                n_2_8103 = 0;;
                'l3: while (n_2_8103 < 3) {
                    c_3884.set(((i_3885 * 3) + n_2_8103), (((vg(&self.g_RAMP_3710.at(0).at(i_3885), n_2_8103) * hw_3881[0]) + (vg(&self.g_RAMP_3710.at(1).at(i_3885), n_2_8103) * hw_3881[1])) + (vg(&self.g_RAMP_3710.at(2).at(i_3885), n_2_8103) * hw_3881[2])));;
                    n_2_8103 = n_2_8103 + 1;
                }
                if sky_3882.clone().some() {
                    a_3889 = sky_3882.get(0);;
                    b_3890 = sky_3882.get((sky_3882.len() - 1));;
                    f_3880.q_.r().set(0, c_3884.get((i_3885 * 3)));;
                    f_3880.q_.r().set(1, c_3884.get(((i_3885 * 3) + 1)));;
                    f_3880.q_.r().set(2, c_3884.get(((i_3885 * 3) + 2)));;
                    u_2_8099 = ((i_3885 as f64) / 7.0);;
                    g_3892 = (self.f_lum_601(&f_3880.q_.get()) / ((self.f_lum_601(&a_3889) * (1.0 - u_2_8099)) + (self.f_lum_601(&b_3890) * u_2_8099)));;
                    n_3_8104 = 0;;
                    'l4: while (n_3_8104 < 3) {
                        s_3891 = m::min(255.0, (((a_3889.get(n_3_8104) * (1.0 - u_2_8099)) + (b_3890.get(n_3_8104) * u_2_8099)) * g_3892));;
                        { let t0 = ((i_3885 * 3) + n_3_8104); let t1 = c_3884.get(t0); let t2 = (t1 + ((s_3891 - c_3884.get(((i_3885 * 3) + n_3_8104))) * f_3880.tint_.get())); c_3884.set(t0, t2);  };
                        n_3_8104 = n_3_8104 + 1;
                    }
                }
            }
            i_3885 = i_3885 + 1;
        }
        'l5: while (i_3885 < 11) {
            u_4_8101 = vg(&([0.5, 0.85, 1.0]), (i_3885 - 8));;
            c_3884.set((i_3885 * 3), (c_3884.get(21) + ((255.0 - c_3884.get(21)) * u_4_8101)));;
            c_3884.set(((i_3885 * 3) + 1), (c_3884.get(22) + ((251.0 - c_3884.get(22)) * u_4_8101)));;
            c_3884.set(((i_3885 * 3) + 2), (c_3884.get(23) + (((240.0 + (14.0 * hw_3881[2])) - c_3884.get(23)) * u_4_8101)));;
            i_3885 = i_3885 + 1;
        }
    }

    fn f_boil_600(&self, f_3846: &R<S12>, hw_3847: [f64; 3]) {
        let mut m_3848: R<S25> = <R<S25>>::u();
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
        let mut q_2_8086: f64 = f64::NAN;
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
                    q_2_8086 = (((j_3863 as f64) * s_3851) + (i_3862 as f64));;
                    a_3866 = ((A_3852.getf(q_2_8086) * (1.0 - u_3864)) * (1.0 - v_3865));;
                    b_3867 = ((A_3852.getf((q_2_8086 + 1.0)) * u_3864) * (1.0 - v_3865));;
                    c_3868 = ((A_3852.getf((q_2_8086 + s_3851)) * (1.0 - u_3864)) * v_3865);;
                    d_3869 = ((A_3852.getf(((q_2_8086 + s_3851) + 1.0)) * u_3864) * v_3865);;
                    e_3870 = (((a_3866 + b_3867) + c_3868) + d_3869);;
                    if (e_3870 < 0.05) {
                        m_3848.a_.r().setif(p_3858, 0);;
                        break 'c2;
                    }
                    m_3848.a_.r().setf(p_3858, (if (e_3870 > 0.72) { 1.0 } else { ((e_3870 - 0.05) * 1.49) }));;
                    m_3848.t_.r().setf(p_3858, (((((((H_3853.getf(q_2_8086) * a_3866) + (H_3853.getf((q_2_8086 + 1.0)) * b_3867)) + (H_3853.getf((q_2_8086 + s_3851)) * c_3868)) + (H_3853.getf(((q_2_8086 + s_3851) + 1.0)) * d_3869)) * hd_3877) + (((((U_3854.getf(q_2_8086) * a_3866) + (U_3854.getf((q_2_8086 + 1.0)) * b_3867)) + (U_3854.getf((q_2_8086 + s_3851)) * c_3868)) + (U_3854.getf(((q_2_8086 + s_3851) + 1.0)) * d_3869)) * hu_3876)) / e_3870));;
                }
                x_3856 = x_3856 + 1;
            }
            y_3857 = (y_3857 + ((if tr(f_3846.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3846.row_.set(((r_3855 + 1.0) % 3.0));;
        f_3846.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3893: &R<S12>, x_3894: i64) -> f64 {
        return f_3893.ground_.get();
    }

    fn f_rain_604(&self, f_3895: &R<S12>, buf_3896: &Ta<u8>, bw_3897: f64, bh_3898: f64, X_3899: i64, mask_3900: &Arr<f64>) {
        let mut m_3901: R<S25> = <R<S25>>::u();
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

    fn f_put_606(&self, x_3949: i64, y_3950: f64, a_3951: f64, f_3918: &R<S12>) {
        if (f_3918.pn_.get() < 200.0) {
            f_3918.pp_.r().setif((f_3918.pn_.get() * 2.0), x_3949);;
            f_3918.pp_.r().setf(((f_3918.pn_.get() * 2.0) + 1.0), y_3950);;
            { let t0 = f_3918.pa_.get(); let t2 = {  let t1 = f_3918.pn_.get(); let n_ = t1 + 1.0; f_3918.pn_.set(n_); t1 }; let t3 = a_3951; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3918: &R<S12>, X_3919: i64, bw_3920: f64, bh_3921: f64, mask_3922: &Arr<f64>) {
        let mut m_3923: R<S25> = <R<S25>>::u();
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
        let mut lean_2_8122: f64 = f64::NAN;
        let mut run_2_8123: i64 = 0;
        let mut x_3_8125: i64 = 0;
        let mut k_3_8127: i64 = 0;
        let mut k_4_8128: f64 = f64::NAN;
        let mut k_5_8129: i64 = 0;
        let mut k_6_8130: i64 = 0;
        let mut k_7_8131: i64 = 0;
        let mut y0_3_8133: f64 = f64::NAN;
        let mut g_3_8135: f64 = f64::NAN;
        let mut n_3_8137: f64 = f64::NAN;
        let mut y_3_8140: f64 = f64::NAN;
        let mut y_4_8141: i64 = 0;
        let mut v_3_8143: f64 = f64::NAN;
        let mut v_4_8144: f64 = f64::NAN;
        let mut xx_2_8145: f64 = f64::NAN;
        let mut d_2_8146: i64 = 0;
        let mut i_3_8148: i64 = 0;
        let mut bn_3_8150: i64 = 0;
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
        x_3_8125 = best_3943;;
        k_3_8127 = (x_3_8125 - X_3919);;
        y0_3_8133 = (m_3923.Y_.get() + (m_3923.by_.r().geti(k_3_8127) as f64));;
        g_3_8135 = self.f_gnd_603_0(&f_3918, x_3_8125);;
        f_3918.bx_.set((x_3_8125 as f64));;
        f_3918.by_.set(y0_3_8133);;
        n_3_8137 = (g_3_8135 - y0_3_8133);;
        lean_2_8122 = ((self.f_R_607(sd_3924, &r_3935) - 0.5) * 0.7);;
        v_3_8143 = 0.0;;
        run_2_8123 = 0;;
        xx_3945 = (x_3_8125 as f64);;
        d_3932 = (if (self.f_R_607(sd_3924, &r_3935) < 0.5) { (-1) } else { 1 });;
        y_3_8140 = (y0_3_8133 - 3.0);;
        'l3: while (y_3_8140 < g_3_8135) {
            if ({ let o_ = run_2_8123; run_2_8123 = o_ - 1; o_ } <= 0) {
                d_3932 = (if (m::abs((xx_3945 - (x_3_8125 as f64))) > (3.0 + (n_3_8137 * 0.2))) { (if (xx_3945 > (x_3_8125 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3924, &r_3935) < 0.72) { (-d_3932) } else { d_3932 }) });;
                k_4_8128 = self.f_R_607(sd_3924, &r_3935);;
                v_3_8143 = (((d_3932 as f64) * (if (k_4_8128 < 0.3) { 0.2 } else { (if (k_4_8128 < 0.65) { 0.5 } else { (if (k_4_8128 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8122);;
                run_2_8123 = (if ((v_3_8143 * v_3_8143) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 3.6)))) });;
            }
            i_3925 = i64f(m::round(xx_3945));;
            xx_3945 = self.f_cl_590_3((xx_3945 + v_3_8143), (f_3918.x0_.get() + 1.0), (f_3918.x1_.get() - 2.0));;
            k_5_8129 = i64f(m::round(xx_3945));;
            self.f_put_606(i_3925, y_3_8140, (if (y_3_8140 < y0_3_8133) { (0.35 + (0.2 * ((y_3_8140 - y0_3_8133) + 3.0))) } else { 1.0 }), &f_3918);
            if ((k_5_8129 - i_3925).abs() > 1) {
                bn_3936 = (i_3925 + (if (k_5_8129 > i_3925) { 1 } else { (-1) }));;
                'l4: while (bn_3936 != k_5_8129) {
                    self.f_put_606(bn_3936, y_3_8140, (if (y_3_8140 < y0_3_8133) { 0.4 } else { 1.0 }), &f_3918);
                    bn_3936 = (bn_3936 + (if (k_5_8129 > i_3925) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3941.push([(i_3925 as f64), y_3_8140, v_3_8143]);
            y_3_8140 = y_3_8140 + 1.0;
        }
        bn_3_8150 = (if (n_3_8137 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 2.99)))) });;
        i_3_8148 = 0;;
        'l5: while (i_3_8148 < bn_3_8150) {
            'c5: {
                k_6_8130 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8148 as f64) + (self.f_R_607(sd_3924, &r_3935) * 0.8))) / (bn_3_8150 as f64))) * n_3_8137))));;
                if (k_6_8130 >= (S_3941.len() - 2)) {
                    break 'c5;
                }
                bx_3937 = S_3941.at(k_6_8130)[0];;
                by_3938 = S_3941.at(k_6_8130)[1];;
                d_2_8146 = (if ((i_3_8148 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3924, 3) < 0.5) {
                    d_2_8146 = (-d_2_8146);;
                }
                len_3939 = m::min(((g_3_8135 - 1.0) - by_3938), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3924, &r_3935))) * n_3_8137)))) as f64));;
                v_4_8144 = ((d_2_8146 as f64) * (0.8 + (self.f_R_607(sd_3924, &r_3935) * 0.7)));;
                xx_2_8145 = (bx_3937 + (d_2_8146 as f64));;
                y_4_8141 = 1;;
                'l6: while ((y_4_8141 as f64) <= len_3939) {
                    self.f_put_606(i64f(m::round(xx_2_8145)), (by_3938 + (y_4_8141 as f64)), (0.72 - ((0.5 * (y_4_8141 as f64)) / len_3939)), &f_3918);
                    k_7_8131 = i64f(m::round(xx_2_8145));;
                    xx_2_8145 = (xx_2_8145 + (v_4_8144 * (0.45 + (1.0 * self.f_R_607(sd_3924, &r_3935)))));;
                    if ((((i64f(m::round(xx_2_8145)) - k_7_8131)).abs() > 1) && ((y_4_8141 as f64) < len_3939)) {
                        self.f_put_606((k_7_8131 + d_2_8146), (by_3938 + (y_4_8141 as f64)), (0.66 - ((0.5 * (y_4_8141 as f64)) / len_3939)), &f_3918);
                    }
                    y_4_8141 = y_4_8141 + 1;
                }
            }
            i_3_8148 = i_3_8148 + 1;
        }
    }

    fn f_dot_609(&self, x_3972: i64, y_3973: i64, r_3974: f64, g_3975: f64, bl_3976: f64, a_3977: f64, f_3952: &R<S12>, bh_3955: f64, mask_3958: &Arr<f64>, bw_3954: f64, buf_3953: &Ta<u8>) {
        let mut j_6852: f64 = f64::NAN;
        if ((((((x_3972 as f64) < f_3952.x0_.get()) || ((x_3972 as f64) >= f_3952.x1_.get())) || ((y_3973 as f64) < f_3952.y0_.get())) || ((y_3973 as f64) >= bh_3955)) || (mask_3958.clone().some() && !tr(mask_3958.getf((((y_3973 as f64) * bw_3954) + (x_3972 as f64)))))) {
            return;
        }
        j_6852 = ((((y_3973 as f64) * bw_3954) + (x_3972 as f64)) * 3.0);;
        { let t0 = j_6852; let t1 = buf_3953.getif(t0); let t2 = ((t1 as f64) + ((r_3974 - (buf_3953.getif(j_6852) as f64)) * a_3977)); buf_3953.setf(t0, t2);  };
        { let t3 = (j_6852 + 1.0); let t4 = buf_3953.getif(t3); let t5 = ((t4 as f64) + ((g_3975 - (buf_3953.getif((j_6852 + 1.0)) as f64)) * a_3977)); buf_3953.setf(t3, t5);  };
        { let t6 = (j_6852 + 2.0); let t7 = buf_3953.getif(t6); let t8 = ((t7 as f64) + ((bl_3976 - (buf_3953.getif((j_6852 + 2.0)) as f64)) * a_3977)); buf_3953.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3952: &R<S12>, buf_3953: &Ta<u8>, bw_3954: f64, bh_3955: f64, X_3956: i64, hw_3957: [f64; 3], mask_3958: &Arr<f64>) {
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
        let mut q_2_8158: f64 = f64::NAN;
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
                    q_2_8158 = self.f_cl_590_0(((b_3965 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3960, y_3961, (hr_3967 + ((255.0 - hr_3967) * q_2_8158)), ((hg_3968 as f64) + (((254 - hg_3968) as f64) * q_2_8158)), (hb_3969 + ((246.0 - hb_3969) * q_2_8158)), (core_3966 * a_3962), &f_3952, bh_3955, &mask_3958, bw_3954, &buf_3953);
                }
                i_3959 = i_3959 + 1;
            }
            k_3964 = k_3964 + 1;
        }
    }

    fn f_draw_610(&self, f_3978: &R<S12>, buf_3979: &Ta<u8>, bw_3980: f64, bh_3981: f64, hw_3982: [f64; 3], sky_3983: &Arr<Arr<f64>>, tones_3984: &Arr<Arr<f64>>, mask_3985: &Arr<f64>) {
        let mut m_3986: R<S25> = <R<S25>>::u();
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
        let mut E_4009: R<S26> = <R<S26>>::u();
        let mut L_4010: f64 = f64::NAN;
        let mut M_4011: f64 = f64::NAN;
        let mut R_4012: f64 = f64::NAN;
        let mut lv_4013: f64 = f64::NAN;
        let mut hz_4014: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8160: f64 = f64::NAN;
        let mut R_2_8161: f64 = f64::NAN;
        let mut x_3_8164: f64 = f64::NAN;
        let mut x_4_8165: f64 = f64::NAN;
        let mut v_3_8167: f64 = f64::NAN;
        let mut v_4_8168: f64 = f64::NAN;
        let mut v_5_8169: f64 = f64::NAN;
        let mut v_6_8170: f64 = f64::NAN;
        let mut v_7_8171: f64 = f64::NAN;
        let mut v_8_8172: f64 = f64::NAN;
        let mut y_3_8174: f64 = f64::NAN;
        let mut y_4_8175: f64 = f64::NAN;
        let mut E_2_8177: R<S26> = <R<S26>>::u();
        let mut q_2_8178: f64 = f64::NAN;
        let mut p_3_8180: f64 = f64::NAN;
        let mut j_3_8183: f64 = f64::NAN;
        let mut i_3_8187: f64 = f64::NAN;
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
            R_2_8161 = ((10.0 * m_3986.sy_.get()) + 1.5);;
            y_3993 = 0;;
            'l2: while ((y_3993 as f64) < h_3989) {
                v_3_8167 = ((((y_3993 as f64) + Y_3991) - f_3978.fy_.get()) / R_2_8161);;
                if (v_3_8167 > 0.0) {
                    v_3_8167 = (v_3_8167 * 1.15);;
                }
                m_3986.gy_.r().set(y_3993, m::exp(((-v_3_8167) * v_3_8167)));;
                y_3993 = y_3993 + 1;
            }
        } else {
            F_4006 = 0.0;;
        }
        xa_4004 = m::max((-L_4010), (f_3978.x0_.get() - (X_3990 as f64)));;
        xb_4005 = m::min((w_3988 + M_4011), (f_3978.x1_.get() - (X_3990 as f64)));;
        y_3_8174 = m::max(0.0, (f_3978.y0_.get() - Y_3991));;
        'l3: while (((y_3_8174 < h_3989) && ((y_3_8174 + Y_3991) < f_3978.y1_.get())) && ((y_3_8174 + Y_3991) < bh_3981)) {
            H_4003 = (if hz_4014.clone().some() { (f_3978.haze_.get() * self.f_cl_590_0(((y_3_8174 - (20.0 * m_3986.sy_.get())) / (14.0 * m_3986.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8164 = xa_4004;;
            'l4: while (x_3_8164 < xb_4005) {
                'c4: {
                    e_2_8160 = 0.0;;
                    if ((x_3_8164 < 0.0) || (x_3_8164 >= w_3988)) {
                        E_4009 = m_3986.en_.r().get((if (x_3_8164 < 0.0) { 0 } else { 1 }));;
                        q_4001 = (if (x_3_8164 < 0.0) { (((y_3_8174 * L_4010) - 1.0) - x_3_8164) } else { (((y_3_8174 * M_4011) + x_3_8164) - w_3988) });;
                        if (E_4009.k_.r().getf(q_4001) == 0.0) {
                            break 'c4;
                        }
                        p_3994 = (E_4009.p_.r().getif(q_4001) as f64);;
                        a_3995 = (m_3986.a_.r().getf(p_3994) * E_4009.k_.r().getf(q_4001));;
                        e_2_8160 = E_4009.m_.r().getf((if (x_3_8164 < 0.0) { (-1.0 - x_3_8164) } else { (x_3_8164 - w_3988) }));;
                    } else {
                        p_3994 = ((y_3_8174 * w_3988) + x_3_8164);;
                        a_3995 = m_3986.a_.r().getf(p_3994);;
                        if (Z_4008 > 0.0) {
                            a_3995 = (a_3995 * (1.0 - (Z_4008 * m_3986.F_.r().getf(p_3994))));;
                            if (x_3_8164 < 3.0) {
                                p_3994 = (p_3994 + (3.0 - x_3_8164));;
                            } else {
                                if (x_3_8164 > (w_3988 - 4.0)) {
                                    p_3994 = (p_3994 - ((x_3_8164 - w_3988) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3995 == 0.0) {
                        break 'c4;
                    }
                    j_3999 = ((((y_3_8174 + Y_3991) * bw_3980) + x_3_8164) + (X_3990 as f64));;
                    if (mask_3985.clone().some() && !tr(mask_3985.getf(j_3999))) {
                        break 'c4;
                    }
                    v_4_8168 = (m_3986.t_.r().getf(p_3994) * 7.4);;
                    if (e_2_8160 != 0.0) {
                        v_4_8168 = (v_4_8168 + ((E_4009.v_.r().getf(q_4001) - v_4_8168) * e_2_8160));;
                    }
                    g_3997 = 0.0;;
                    if (F_4006 > 0.0) {
                        g_3997 = (m_3986.gx_.r().getf((x_3_8164 + 50.0)) * m_3986.gy_.r().getf(y_3_8174));;
                        v_4_8168 = (v_4_8168 + ((F_4006 * ((g_3997 * (2.1 + (0.5 * v_4_8168))) + 0.45)) * (if tr(lv_4013) { 0.55 } else { 1.0 })));;
                        g_3997 = (g_3997 * (F_4006 * 0.35));;
                    }
                    if tr(lv_4013) {
                        if (a_3995 < 0.5) {
                            break 'c4;
                        }
                        a_3995 = 1.0;;
                        v_5_8169 = ((((i64f(m::floor(((v_4_8168 / 8.0) * lv_4013))) as f64) + 0.5) / lv_4013) * 7.99);;
                        if ((v_5_8169 > 7.99) && (F_4006 == 0.0)) {
                            v_5_8169 = 7.99;;
                        }
                        k_4000 = (v_5_8169 - ((i32f(v_5_8169) | i32i(0)) as f64));;
                        i_3998 = (i32f(v_5_8169) | i32i(0));;
                    } else {
                        i_3998 = (i32f(v_4_8168) | i32i(0));;
                        v_4_8168 = (v_4_8168 - (i_3998 as f64));;
                        k_4000 = (if (i_3998 > 6) { v_4_8168 } else { (if (v_4_8168 > 0.68) { ((v_4_8168 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8170 = (c_3987.getf(q_4001) + ((c_3987.getf((q_4001 + 3.0)) - c_3987.getf(q_4001)) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_6_8170 = (v_6_8170 + ((hz_4014.get(0) - v_6_8170) * n_4002));;
                    }
                    { let t0 = j_3999; let t1 = buf_3979.getif(t0); let t2 = ((t1 as f64) + ((v_6_8170 - (buf_3979.getif(j_3999) as f64)) * a_3995)); buf_3979.setf(t0, t2);  };
                    v_7_8171 = (c_3987.getf((q_4001 + 1.0)) + ((c_3987.getf((q_4001 + 4.0)) - c_3987.getf((q_4001 + 1.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_7_8171 = (v_7_8171 + ((hz_4014.get(1) - v_7_8171) * n_4002));;
                    }
                    { let t3 = (j_3999 + 1.0); let t4 = buf_3979.getif(t3); let t5 = ((t4 as f64) + ((v_7_8171 - (buf_3979.getif((j_3999 + 1.0)) as f64)) * a_3995)); buf_3979.setf(t3, t5);  };
                    v_8_8172 = (c_3987.getf((q_4001 + 2.0)) + ((c_3987.getf((q_4001 + 5.0)) - c_3987.getf((q_4001 + 2.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_8_8172 = (v_8_8172 + ((hz_4014.get(2) - v_8_8172) * n_4002));;
                    }
                    { let t6 = (j_3999 + 2.0); let t7 = buf_3979.getif(t6); let t8 = ((t7 as f64) + ((v_8_8172 - (buf_3979.getif((j_3999 + 2.0)) as f64)) * a_3995)); buf_3979.setf(t6, t8);  };
                }
                x_3_8164 = x_3_8164 + 1.0;
            }
            y_3_8174 = y_3_8174 + 1.0;
        }
        if ((m_3986.c_.get() == 2.0) && (Y_3991 > f_3978.y0_.get())) {
            y_4_8175 = f_3978.y0_.get();;
            'l5: while (y_4_8175 < Y_3991) {
                x_4_8165 = f_3978.x0_.get();;
                'l6: while (x_4_8165 < f_3978.x1_.get()) {
                    'c6: {
                        p_3_8180 = (x_4_8165 - (X_3990 as f64));;
                        if ((p_3_8180 < (-L_4010)) || (p_3_8180 >= (w_3988 + M_4011))) {
                            break 'c6;
                        }
                        if ((p_3_8180 < 0.0) || (p_3_8180 >= w_3988)) {
                            E_2_8177 = m_3986.en_.r().get((if (p_3_8180 < 0.0) { 0 } else { 1 }));;
                            q_2_8178 = (if (p_3_8180 < 0.0) { (-1.0 - p_3_8180) } else { (p_3_8180 - w_3988) });;
                            if ((E_2_8177.k_.r().getf(q_2_8178) * m_3986.a_.r().get(E_2_8177.p_.r().getif(q_2_8178))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3986.a_.r().getf(p_3_8180) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8183 = (((y_4_8175 * bw_3980) + x_4_8165) * 3.0);;
                        if (mask_3985.clone().some() && !tr(mask_3985.getf((j_3_8183 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8187 = (((Y_3991 * bw_3980) + x_4_8165) * 3.0);;
                        buf_3979.setif(j_3_8183, buf_3979.getif(i_3_8187));;
                        buf_3979.setif((j_3_8183 + 1.0), buf_3979.getif((i_3_8187 + 1.0)));;
                        buf_3979.setif((j_3_8183 + 2.0), buf_3979.getif((i_3_8187 + 2.0)));;
                    }
                    x_4_8165 = x_4_8165 + 1.0;
                }
                y_4_8175 = y_4_8175 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3712.getf(f_3978.bs_.get())) && (f_3978.ub_.get() < 0.3)) && !same(f_3978.bid_.get(), f_3978.nb_.get())) {
            self.f_forge_605(&f_3978, X_3990, bw_3980, bh_3981, &mask_3985);
        }
        if (f_3978.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3978, &buf_3979, bw_3980, bh_3981, X_3990, hw_3982, &mask_3985);
        }
    }

    fn f_clouds_935(&self, S_6453: &R<S6>, V_6454: &R<S10>, cr_6455: u16, s1_6456: &Arr<f64>, s2_6457: &Arr<f64>, s3_6458: &Arr<f64>, wh_6459: &Arr<f64>, am_6460: &Arr<f64>, su_6461: &Arr<f64>, dkc_6462: i64, dk_6463: f64, nt_6464: f64, fl_6465: f64) {
        let l_g_IDX_5963 = self.g_IDX_5963.sl();
        let mut r_6466: Arr<f64> = <Arr<f64>>::u();
        let mut g_6467: f64 = f64::NAN;
        let mut msk_6469: Arr<f64> = <Arr<f64>>::u();
        let mut i_6470: i64 = 0;
        let mut r_3_9086: Arr<f64> = <Arr<f64>>::u();
        let mut r_4_9087: Arr<f64> = <Arr<f64>>::u();
        let mut r_5_9088: Arr<f64> = <Arr<f64>>::u();
        if (V_6454.d[9].get() > 0.01) {
            r_6466 = self.call2(cr_6455, &(self.f_mix_615(&self.f_mix_615(&s1_6456, &s2_6457, 0.6), &Arr::of(vec![160.0, 160.0, 200.0]), 0.2)), &(self.f_mix_615(&s2_6457, &wh_6459, 0.55)), &wh_6459.clone());;
            self.f_paintCloud_921(&self.g_CM_5994.c1_.r().get(0), ((-14.0 + self.f_off_936(V_6454.d[9].get(), 90)) + (10.0 * m::sin((S_6453.lo_.get() * 0.05)))), 5, &r_6466, dkc_6462, 1.0);
            self.f_paintCloud_921(&self.g_CM_5994.c1_.r().get(1), ((88.0 + ((1.0 - self.f_smooth01_150_0(V_6454.d[9].get(), 0, 1)) * 60.0)) - (6.0 * m::sin((S_6453.lo_.get() * 0.04)))), 23, &r_6466, dkc_6462, 1.0);
        }
        if (V_6454.d[10].get() > 0.01) {
            r_3_9086 = self.call2(cr_6455, &(self.f_mix_615(&s2_6457, &wh_6459, 0.35)), &(self.f_mix_615(&s2_6457, &wh_6459, 0.6)), &wh_6459.clone());;
            self.f_paintCloud_921(&self.g_CM_5994.c2_.r().get(0), (((((S_6453.lo_.get() * 5.0) + 20.0) % 226.0) - 96.0) + self.f_off_936(V_6454.d[10].get(), 130)), 5, &r_3_9086, dkc_6462, 0.85);
            self.f_paintCloud_921(&self.g_CM_5994.c2_.r().get(1), (((((S_6453.lo_.get() * 6.5) + 120.0) % 210.0) - 76.0) + self.f_off_936(V_6454.d[10].get(), 130)), 15, &r_3_9086, dkc_6462, 0.8);
        }
        if (V_6454.d[8].get() > 0.01) {
            r_4_9087 = self.call2(cr_6455, &(self.f_mix_615(&s1_6456, &Arr::of(vec![92.0, 104.0, 152.0]), 0.35)), &(self.f_mix_615(&s1_6456, &s2_6457, 0.7)), &(self.f_mix_615(&s2_6457, &wh_6459, 0.6)));;
            self.f_paintCloud_921(&self.g_CM_5994.c7_.r().get(0), ((-15.0 + self.f_off_936(V_6454.d[8].get(), 110)) + (2.0 * m::sin((S_6453.lo_.get() * 0.06)))), 0, &r_4_9087, dkc_6462, 1.0);
        }
        if tr(S_6453.sfr_.r().on_.get()) {
            msk_6469 = Arr::<f64>::of(vec![]);
            i_6470 = 0;
            'l1: while (i_6470 < 8192) {
                msk_6469.set(i_6470, ((if (l_g_IDX_5963.geti(i_6470) != 0) { 0 } else { 1 }) as f64));;
                i_6470 = i_6470 + 1;
            }
            if tr(S_6453.sfr_.r().on_.get()) {
                self.f_draw_610(&S_6453.sfr_.get(), &self.g_fb_5, 128.0, 64.0, [((1.0 - dk_6463) - nt_6464), dk_6463, nt_6464], &Arr::<Arr<f64>>::of(vec![s1_6456.clone(), s2_6457.clone(), s3_6458.clone()]), &<Arr<Arr<f64>>>::u(), &msk_6469);
            }
        }
        if (V_6454.d[4].get() > 0.01) {
            g_6467 = (fl_6465 * 0.5);;
            r_5_9088 = self.call2(cr_6455, &(self.f_mix_615(&self.f_scl_5(&s1_6456, 0.7), &Arr::<f64>::of(vec![214.0, 224.0, 255.0]), (g_6467 * 0.5))), &(self.f_mix_615(&s1_6456, &Arr::<f64>::of(vec![214.0, 224.0, 255.0]), (g_6467 * 0.8))), &(self.f_mix_615(&self.f_mix_615(&self.f_mix_615(&s1_6456, &s2_6457, 0.95), &su_6461, (dk_6463 * 0.5)), &Arr::<f64>::of(vec![236.0, 240.0, 255.0]), g_6467)));;
            self.f_paintCloud_921(&self.g_CM_5994.c11_.r().get(0), ((-14.0 + self.f_off_936(V_6454.d[4].get(), 152)) + (3.0 * m::sin((S_6453.lo_.get() * 0.11)))), 0, &r_5_9088, i64f(m::round((dk_6463 * 256.0))), 1.0);
        }
    }

    fn f_px_617_3(&self, x_4161: f64, y_4162: i64, c_4163: [f64; 3], a_4164: f64) {
        let mut c_4163 = c_4163;
        let mut a_4164 = a_4164;
        let mut x_2_8189: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8189 = ((i32f((x_4161 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_8189 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8189 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_8189 as f64), ((x_2_8189 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), c_4163, a_4164);
    }

    fn f_bow_939(&self, a_6482: f64) {
        let l_g_IDX_5963 = self.g_IDX_5963.sl();
        let mut i_6483: i64 = 0;
        i_6483 = 0;
        'l1: while (i_6483 < self.g_BOW_6023.len()) {
            if !(l_g_IDX_5963.getif(self.g_BOW_6023.get(i_6483)) != 0) {
                self.f_px_617_3((self.g_BOW_6023.get(i_6483) % 128.0), (i32f((self.g_BOW_6023.get(i_6483) / 128.0)) | i32i(0)), self.g_BWC_6024.getf((5.0 - self.g_BOW_6023.get((i_6483 + 1)))), a_6482);
            }
            i_6483 = (i_6483 + 2);;
        }
    }

    fn f_paintMap_919(&self, S_6297: &R<S6>, dk_6298: i64, nt_6299: i64, sc_6300: f64, ss_6301: f64) {
        let l_g_L0_5964 = self.g_L0_5964.sl();
        let l_g_L1_5965 = self.g_L1_5965.sl();
        let l_g_L2_5966 = self.g_L2_5966.sl();
        let l_g_SNT_5967 = self.g_SNT_5967.sl();
        let l_g_RMP_6000 = self.g_RMP_6000.sl();
        let mut thF_6302: i64 = 0;
        let mut F_6303: Ta<u8> = <Ta<u8>>::u();
        let mut I_6304: Ta<u8> = <Ta<u8>>::u();
        let mut i_6305: i64 = 0;
        let mut p_6306: i64 = 0;
        let mut n_6307: i64 = 0;
        let mut m_6308: f64 = f64::NAN;
        let mut s_6309: i64 = 0;
        let mut a_6310: i64 = 0;
        let mut thS_6311: i64 = 0;
        let mut thL_6312: i64 = 0;
        let mut sn_6313: f64 = f64::NAN;
        let mut sl_6314: f64 = f64::NAN;
        let mut fs_6315: f64 = f64::NAN;
        let mut m_2_9030: f64 = f64::NAN;
        thF_6302 = (i32f((S_6297.V_.r().d[1].get() * 254.0)) | i32i(0));
        F_6303 = self.g_fb_5.clone();
        I_6304 = self.g_IDX_5963.clone();
        n_6307 = (128 * 64);
        a_6310 = ((256 - dk_6298) - nt_6299);
        thS_6311 = (i32f((sc_6300 * 254.0)) | i32i(0));
        thL_6312 = (i32f((ss_6301 * 175.0)) | i32i(0));
        sn_6313 = self.g_M_5961.snow_.get();
        sl_6314 = self.g_M_5961.slush_.get();
        fs_6315 = self.g_M_5961.fsnow_.get();
        p_6306 = 0;; i_6305 = 0;;
        'l1: while (p_6306 < n_6307) {
            'c1: {
                m_6308 = (I_6304.geti(p_6306) as f64);;
                if !tr(m_6308) {
                    break 'c1;
                }
                s_6309 = (i32i((((l_g_L0_5964.geti(p_6306) * a_6310) + (l_g_L1_5965.geti(p_6306) * dk_6298)) + (l_g_L2_5966.geti(p_6306) * nt_6299))) >> (8 & 31));;
                if (l_g_SNT_5967.geti(p_6306) < 255) {
                    if (l_g_SNT_5967.geti(p_6306) < (if (m_6308 < 9.0) { thF_6302 } else { thS_6311 })) {
                        m_6308 = (if (m_6308 < 9.0) { fs_6315 } else { sn_6313 });;
                        s_6309 = (5 + (i32i((s_6309 * 10)) >> (4 & 31)));;
                    } else {
                        if (l_g_SNT_5967.geti(p_6306) < thL_6312) {
                            m_6308 = (if (m_6308 < 9.0) { m_6308 } else { sl_6314 });;
                        }
                    }
                }
                m_2_9030 = (((m_6308 * 16.0) + (s_6309 as f64)) * 3.0);;
                F_6303.seti(i_6305, l_g_RMP_6000.getif(m_2_9030));;
                F_6303.seti((i_6305 + 1), l_g_RMP_6000.getif((m_2_9030 + 1.0)));;
                F_6303.seti((i_6305 + 2), l_g_RMP_6000.getif((m_2_9030 + 2.0)));;
            }
            p_6306 = p_6306 + 1; i_6305 = (i_6305 + 3);;
        }
    }

    fn f_dapple_941(&self, S_6499: &R<S6>, a_6500: f64, su_6501: &Arr<f64>) {
        let l_g_FOGF_5969 = self.g_FOGF_5969.sl();
        let mut i_6502: i64 = 0;
        let mut p_6503: f64 = f64::NAN;
        let mut x_6504: f64 = f64::NAN;
        let mut y_6505: i64 = 0;
        let mut v_6506: f64 = f64::NAN;
        let mut F_6507: Ta<u8> = <Ta<u8>>::u();
        let mut o_6508: f64 = f64::NAN;
        let mut v_2_9104: f64 = f64::NAN;
        let mut v_3_9105: f64 = f64::NAN;
        if (a_6500 < 0.02) {
            return;
        }
        F_6507 = self.g_fb_5.clone();
        o_6508 = (S_6499.t_.get() * 5.0);
        i_6502 = 0;;
        'l1: while (i_6502 < self.g_TPX_5974.len()) {
            'c1: {
                p_6503 = self.g_TPX_5974.get(i_6502);;
                x_6504 = (p_6503 % 128.0);;
                y_6505 = (i32f((p_6503 / 128.0)) | i32i(0));;
                v_6506 = l_g_FOGF_5969.get((((i32i(((y_6505 * 2) + 5)) & i32i(63)) * 256) + (i32f((((x_6504 * 3.0) + (y_6505 as f64)) + o_6508)) & i32i(255))));;
                v_2_9104 = ((v_6506 - 0.47) * 9.0);;
                if (v_2_9104 <= 0.0) {
                    break 'c1;
                }
                v_3_9105 = ((if (v_2_9104 > 1.0) { 0.8 } else { (if (v_2_9104 > 0.5) { 0.55 } else { 0.25 }) }) * a_6500);;
                p_6503 = (p_6503 * 3.0);;
                F_6507.setf(p_6503, m::min(255.0, ((F_6507.getif(p_6503) as f64) + ((su_6501.get(0) * 0.34) * v_3_9105))));;
                F_6507.setf((p_6503 + 1.0), m::min(255.0, ((F_6507.getif((p_6503 + 1.0)) as f64) + ((su_6501.get(1) * 0.3) * v_3_9105))));;
                F_6507.setf((p_6503 + 2.0), m::min(255.0, ((F_6507.getif((p_6503 + 2.0)) as f64) + ((su_6501.get(2) * 0.22) * v_3_9105))));;
            }
            i_6502 = i_6502 + 1;
        }
    }

    fn f_mulc_926(&self, b_6395: &Arr<f64>, a_6396: &Arr<f64>, s_6397: &Arr<f64>, v_6398: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![m::min(255.0, ((b_6395.get(0) * (a_6396.get(0) + (s_6397.get(0) * v_6398))) / 255.0)), m::min(255.0, ((b_6395.get(1) * (a_6396.get(1) + (s_6397.get(1) * v_6398))) / 255.0)), m::min(255.0, ((b_6395.get(2) * (a_6396.get(2) + (s_6397.get(2) * v_6398))) / 255.0))]);
    }

    fn f_MU_965(&self, h_6820: &Arr<f64>, am_6795: &Arr<f64>, su_6796: &Arr<f64>) -> Arr<f64> {
        return self.f_mulc_926(&self.f_C_1(&h_6820), &am_6795, &su_6796, 0.42);
    }

    fn f_smooth01_150_3(&self, p_1389: i64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0((((p_1389 - a_1390) as f64) / ((b_1391 - a_1390) as f64)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_paintFog_922(&self, S_6335: &R<S6>, a_6336: f64, col_6337: &Arr<f64>) {
        let l_g_IDX_5963 = self.g_IDX_5963.sl();
        let l_g_FARP_5982 = self.g_FARP_5982.sl();
        let l_g_FOGF_5969 = self.g_FOGF_5969.sl();
        let mut F_6338: Ta<u8> = <Ta<u8>>::u();
        let mut x_6339: i64 = 0;
        let mut y_6340: i64 = 0;
        let mut o1_6341: i64 = 0;
        let mut i_6342: i64 = 0;
        let mut v_6343: f64 = f64::NAN;
        let mut m_6344: i64 = 0;
        let mut w2_6345: i64 = 0;
        let mut ya_6346: f64 = f64::NAN;
        let mut v_2_9046: f64 = f64::NAN;
        F_6338 = self.g_fb_5.clone();
        o1_6341 = (i32f(S_6335.fx_.get()) | i32i(0));
        w2_6345 = (128 * 2);
        y_6340 = 14;;
        'l1: while (y_6340 < 60) {
            ya_6346 = (self.f_smooth01_150_3(y_6340, 12, 30) * a_6336);
            x_6339 = 0;;
            'l2: while (x_6339 < 128) {
                'c2: {
                    m_6344 = l_g_FARP_5982.geti(l_g_IDX_5963.geti(((y_6340 * 128) + x_6339)));;
                    v_6343 = l_g_FOGF_5969.getf((((y_6340 * w2_6345) as f64) + (((x_6339 + o1_6341) as f64) % (w2_6345 as f64))));;
                    v_2_9046 = ((v_6343 - 0.36) * 2.6);;
                    if (v_2_9046 <= 0.0) {
                        break 'c2;
                    }
                    if (v_2_9046 > 1.0) {
                        v_2_9046 = 1.0;;
                    }
                    v_2_9046 = (v_2_9046 * (ya_6346 * (if (m_6344 != 0) { 0.62 } else { (if (y_6340 > 36) { 0.3 } else { 0.16 }) })));;
                    i_6342 = (((y_6340 * 128) + x_6339) * 3);;
                    { let t0 = i_6342; let t1 = F_6338.geti(t0); let t2 = ((t1 as f64) + ((col_6337.get(0) - (F_6338.geti(i_6342) as f64)) * v_2_9046)); F_6338.set(t0, t2);  };
                    { let t3 = (i_6342 + 1); let t4 = F_6338.geti(t3); let t5 = ((t4 as f64) + ((col_6337.get(1) - (F_6338.geti((i_6342 + 1)) as f64)) * v_2_9046)); F_6338.set(t3, t5);  };
                    { let t6 = (i_6342 + 2); let t7 = F_6338.geti(t6); let t8 = ((t7 as f64) + ((col_6337.get(2) - (F_6338.geti((i_6342 + 2)) as f64)) * v_2_9046)); F_6338.set(t6, t8);  };
                }
                x_6339 = x_6339 + 1;
            }
            y_6340 = y_6340 + 1;
        }
    }

    fn f_patchSun_931(&self, S_6428: &R<S6>, a_6429: f64, cx_6430: f64) {
        let l_g_IDX_5963 = self.g_IDX_5963.sl();
        let mut F_6431: Ta<u8> = <Ta<u8>>::u();
        let mut x_6432: i64 = 0;
        let mut y_6433: i64 = 0;
        let mut i_6434: i64 = 0;
        let mut m_6435: f64 = f64::NAN;
        let mut xc_6436: f64 = f64::NAN;
        S_6428.px0_.set(cx_6430);;
        F_6431 = self.g_fb_5.clone();
        y_6433 = 24;;
        'l1: while (y_6433 < 64) {
            xc_6436 = (cx_6430 + (((y_6433 - 44) as f64) * (-0.5)));
            x_6432 = 0;;
            'l2: while (x_6432 < 128) {
                'c2: {
                    i_6434 = ((y_6433 * 128) + x_6432);;
                    if !(l_g_IDX_5963.geti(i_6434) != 0) {
                        break 'c2;
                    }
                    m_6435 = (1.0 - (a_6429 * self.f_smooth01_150_0(m::abs(((x_6432 as f64) - xc_6436)), 11, 19)));;
                    i_6434 = (i_6434 * 3);;
                    { let t0 = i_6434; let t1 = F_6431.geti(t0); let t2 = ((t1 as f64) * m_6435); F_6431.set(t0, t2);  };
                    { let t3 = (i_6434 + 1); let t4 = F_6431.geti(t3); let t5 = ((t4 as f64) * m_6435); F_6431.set(t3, t5);  };
                    F_6431.set((i_6434 + 2), ((F_6431.geti((i_6434 + 2)) as f64) * (m_6435 + ((1.0 - m_6435) * 0.25))));;
                }
                x_6432 = x_6432 + 1;
            }
            y_6433 = y_6433 + 1;
        }
    }

    fn f_gust_932_0(&self, S_6437: &R<S6>, x_6438: i64) -> f64 {
        let mut v_6439: f64 = f64::NAN;
        v_6439 = m::sin((((S_6437.gt_.get() * 6.283185307179586) / 4.4) - ((x_6438 as f64) * 0.03)));
        return (if (v_6439 > 0.0) { (v_6439 * v_6439) } else { 0.0 });
    }

    fn f_rect_618_0(&self, x_4165: i64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8190: i64 = 0;
        let mut y_2_8191: i64 = 0;
        let mut w_2_8192: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8190 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_8191 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_8192 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_8190 as f64), ((x_2_8190 + w_2_8192) as f64), (y_2_8191 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_0(&self, x_4172: i64, y_4173: i64, w_4174: i64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_0(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_wisp_947(&self, S_6579: &R<S6>, V_6580: &R<S10>, x0_6581: i64, y0_6582: i64, c_6583: &Arr<f64>, a_6584: f64, wd_6585: i64, hi_6586: i64, sp_6587: f64) {
        let mut n_6588: i64 = 0;
        let mut wi_6589: f64 = f64::NAN;
        let mut h_6590: i64 = 0;
        let mut u_6591: f64 = f64::NAN;
        let mut x_6592: f64 = f64::NAN;
        let mut w_6593: f64 = f64::NAN;
        let mut m_6594: f64 = f64::NAN;
        let mut t_6595: f64 = f64::NAN;
        if (a_6584 < 0.04) {
            return;
        }
        n_6588 = i64f(m::round(((hi_6586 as f64) * (1.0 - (0.5 * m::min(1.0, V_6580.d[0].get()))))));
        wi_6589 = (V_6580.d[0].get() * (1.0 + (0.6 * self.f_gust_932_0(&S_6579, x0_6581))));
        t_6595 = S_6579.t_.get();
        h_6590 = 0;;
        'l1: while (h_6590 < n_6588) {
            u_6591 = ((h_6590 as f64) / (n_6588 as f64));;
            m_6594 = ((a_6584 * (1.0 - u_6591)) * (0.62 + (0.38 * m::sin((((h_6590 as f64) * 0.8) - ((t_6595 * sp_6587) * 24.0))))));;
            x_6592 = ((((x0_6581 as f64) + ((u_6591 * u_6591) * (1.0 + (30.0 * wi_6589)))) + (m::sin((((h_6590 as f64) * 0.42) - ((t_6595 * sp_6587) * 9.0))) * (0.4 + (u_6591 * 1.8)))) + ((m::sin((t_6595 * 0.5)) * u_6591) * 1.5));;
            w_6593 = (((wd_6585 as f64) * (0.6 + (0.7 * m::abs(m::sin(((((h_6590 as f64) * 0.55) - ((t_6595 * sp_6587) * 12.0)) + 1.0)))))) + (u_6591 * 1.6));;
            if (m_6594 > 0.03) {
                self.f_hl_619_0(i64f(m::round((x_6592 - (w_6593 / 2.0)))), (y0_6582 - h_6590), 1.max(i64f(m::round(w_6593))), &c_6583, m_6594);
            }
            h_6590 = h_6590 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - a_1390) / (b_1391 - a_1390)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_rect_618_1(&self, x_4165: f64, y_4166: f64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8190: i64 = 0;
        let mut y_2_8191: i64 = 0;
        let mut w_2_8192: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8190 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8191 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_8192 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_8190 as f64), ((x_2_8190 + w_2_8192) as f64), (y_2_8191 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_vl_620(&self, x_4177: f64, y_4178: f64, h_4179: i64, c_4180: &Arr<f64>, a_4181: f64) {
        self.f_rect_618_1(x_4177, y_4178, 1, h_4179, &c_4180, a_4181);
    }

    fn f_rect_618_2(&self, x_4165: i64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: [f64; 3], a_4170: f64) {
        let mut c_4169 = c_4169;
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8190: i64 = 0;
        let mut y_2_8191: i64 = 0;
        let mut w_2_8192: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8190 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_8191 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_8192 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_0((x_2_8190 as f64), ((x_2_8190 + w_2_8192) as f64), (y_2_8191 + j_4171), c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_1(&self, x_4172: i64, y_4173: i64, w_4174: i64, c_4175: [f64; 3], a_4176: f64) {
        self.f_rect_618_2(x_4172, y_4173, w_4174, 1, c_4175, a_4176);
    }

    fn f_lamps_948(&self, k_6596: &R<S9>, S_6597: &R<S6>, V_6598: &R<S10>, am_6599: &Arr<f64>, su_6600: &Arr<f64>, nt_6601: f64) {
        let mut g_6602: f64 = f64::NAN;
        let mut pp_6603: Arr<f64> = <Arr<f64>>::u();
        let mut dkw_6604: Arr<f64> = <Arr<f64>>::u();
        let mut h_6605: f64 = f64::NAN;
        let mut a_6606: f64 = f64::NAN;
        let mut b_6607: f64 = f64::NAN;
        let mut i_6608: [f64; 3] = <[f64; 3]>::u();
        let mut sw_6609: f64 = f64::NAN;
        let mut f_6610: f64 = f64::NAN;
        let mut F_6611: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut f_2_9150: f64 = f64::NAN;
        let mut f_3_9151: f64 = f64::NAN;
        let mut i_2_9152: [f64; 3] = <[f64; 3]>::u();
        g_6602 = S_6597.lm_.get();
        pp_6603 = self.f_mulc_926(&Arr::<f64>::of(vec![255.0, 240.0, 214.0]), &am_6599, &su_6600, 0.3);
        dkw_6604 = self.f_mulc_926(&Arr::<f64>::of(vec![116.0, 132.0, 172.0]), &am_6599, &su_6600, 0.2);
        h_6605 = self.f_smooth01_150_4(g_6602, 0.15, 0.6);
        a_6606 = self.f_smooth01_150_4(g_6602, 0.3, 0.6);
        b_6607 = self.f_smooth01_150_4(g_6602, 0.5, 0.75);
        sw_6609 = (0.92 + (0.08 * m::sin((S_6597.t_.get() * 1.7))));
        f_6610 = m::max(m::max(m::max(k_6596.dark_.get(), (V_6598.d[6].get() * 0.55)), (V_6598.d[4].get() * 0.5)), (V_6598.d[13].get() * 0.5));
        F_6611 = S_6597.lights_.get();
        self.f_rect_618_0(94, 38, 4, 3, &self.f_mix_615(&dkw_6604, &Arr::<f64>::of(vec![255.0, 214.0, 128.0]), h_6605), f64::NAN);
        self.f_vl_620(96.0, 38.0, 3, &self.f_mix_615(&k_6596.wd_.get(), &Arr::<f64>::of(vec![200.0, 120.0, 70.0]), (h_6605 * 0.5)), f64::NAN);
        self.f_rect_618_0(99, 38, 4, 5, &self.f_mix_615(&pp_6603, &Arr::<f64>::of(vec![255.0, 206.0, 120.0]), (h_6605 * 0.85)), f64::NAN);
        self.f_vl_620(101.0, 38.0, 5, &k_6596.wd_.get(), f64::NAN);
        self.f_hl_619_0(99, 40, 4, &self.f_mix_615(&k_6596.wd_.get(), &Arr::<f64>::of(vec![220.0, 140.0, 80.0]), (h_6605 * 0.6)), f64::NAN);
        if (h_6605 > 0.1) {
            let _ = F_6611.push([97.0, 41.0, 15.0, ((h_6605 * f_6610) * 0.75)]);
        }
        i_6608 = [255.0, 220.0, 130.0];;
        if (a_6606 > 0.02) {
            self.f_px_617_0(36, 42, i_6608, a_6606);
            self.f_px_617_0(36, 41, i_6608, a_6606);
            let _ = F_6611.push([36.0, 42.0, 13.0, (((a_6606 * f_6610) * 0.85) * sw_6609)]);
        }
        if (b_6607 > 0.02) {
            self.f_px_617_0(90, 38, i_6608, b_6607);
            let _ = F_6611.push([90.0, 39.0, 7.0, ((b_6607 * f_6610) * 0.4)]);
        }
        i_2_9152 = [255.0, 214.0, 128.0];;
        f_2_9150 = (g_6602 * k_6596.dark_.get());;
        if (f_2_9150 > 0.03) {
            self.f_rect_618_2(2, 53, 3, 2, i_2_9152, (f_2_9150 * 0.9));
            self.f_rect_618_2(10, 53, 3, 2, i_2_9152, (f_2_9150 * 0.75));
        }
        f_3_9151 = (m::max(f_2_9150, (V_6598.d[6].get() * 0.7)) * (1.0 - (V_6598.d[6].get() * (0.3 + (0.3 * m::sin((S_6597.t_.get() * 0.3)))))));;
        if (f_3_9151 > 0.03) {
            self.f_hl_619_1(12, 33, 3, i_2_9152, f_3_9151);
            self.f_hl_619_1(12, 29, 3, i_2_9152, (f_3_9151 * 0.9));
            self.f_px_617_0(13, 25, i_2_9152, (f_3_9151 * 0.8));
        }
    }

    fn f_nz_877(&self, x_6061: f64, y_6062: f64) -> f64 {
        let mut X_6063: i64 = 0;
        let mut Y_6064: i64 = 0;
        let mut u_6065: f64 = f64::NAN;
        let mut v_6066: f64 = f64::NAN;
        let mut a_6067: f64 = f64::NAN;
        let mut b_6068: f64 = f64::NAN;
        let mut c_6069: f64 = f64::NAN;
        let mut d_6070: f64 = f64::NAN;
        let mut u_2_8960: f64 = f64::NAN;
        let mut v_2_8961: f64 = f64::NAN;
        X_6063 = i64f(m::floor(x_6061));
        Y_6064 = i64f(m::floor(y_6062));
        u_6065 = (x_6061 - (X_6063 as f64));
        v_6066 = (y_6062 - (Y_6064 as f64));
        u_2_8960 = ((u_6065 * u_6065) * (3.0 - (2.0 * u_6065)));;
        v_2_8961 = ((v_6066 * v_6066) * (3.0 - (2.0 * v_6066)));;
        a_6067 = self.f_hsh_622_1((X_6063 + (Y_6064 * 57)));
        b_6068 = self.f_hsh_622_1(((X_6063 + 1) + (Y_6064 * 57)));
        c_6069 = self.f_hsh_622_1(((X_6063 + (Y_6064 * 57)) + 57));
        d_6070 = self.f_hsh_622_1(((X_6063 + 58) + (Y_6064 * 57)));
        return (((a_6067 + ((b_6068 - a_6067) * u_2_8960)) + ((c_6069 - a_6067) * v_2_8961)) + (((((a_6067 - b_6068) - c_6069) + d_6070) * u_2_8960) * v_2_8961));
    }

    fn f_pond_942(&self, k_6509: &R<S9>, S_6510: &R<S6>, V_6511: &R<S10>, wt_6512: &Arr<f64>, wl_6513: &Arr<f64>, w1_6514: &Arr<f64>) {
        let mut i_6515: i64 = 0;
        let mut p_6516: f64 = f64::NAN;
        let mut x_6517: f64 = f64::NAN;
        let mut y_6518: i64 = 0;
        let mut v_6519: f64 = f64::NAN;
        let mut q_6520: i64 = 0;
        let mut m_6521: f64 = f64::NAN;
        let mut c_6522: Arr<f64> = <Arr<f64>>::u();
        let mut F_6523: Ta<u8> = <Ta<u8>>::u();
        let mut ic_6524: f64 = f64::NAN;
        let mut ch_6525: f64 = f64::NAN;
        let mut icc_6526: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9110: f64 = f64::NAN;
        let mut m_2_9114: f64 = f64::NAN;
        let mut m_3_9115: f64 = f64::NAN;
        F_6523 = self.g_fb_5.clone();
        ic_6524 = self.f_clamp_2_0(((V_6511.d[1].get() * 1.3) - 0.15), 0, 1);
        ch_6525 = self.f_clamp_2_0((((V_6511.d[0].get() * 0.8) + (V_6511.d[13].get() * 0.4)) + V_6511.d[14].get()), 0, 1);
        icc_6526 = self.f_mix_615(&w1_6514, &wt_6512, 0.3);
        i_6515 = 0;;
        'l1: while (i_6515 < self.g_PND_5985.len()) {
            p_6516 = self.g_PND_5985.get(i_6515);;
            x_6517 = (p_6516 % 128.0);;
            y_6518 = (i32f((p_6516 / 128.0)) | i32i(0));;
            v_6519 = (m::sin(((((y_6518 as f64) * 2.1) + (S_6510.t_.get() * (1.3 + ch_6525))) + (x_6517 * 0.22))) * (0.5 + (ch_6525 * 1.4)));;
            q_6520 = ((((45 - ((y_6518 - 46) * 5)) * 128) + self.f_clamp_2_2(i64f(m::round((x_6517 + v_6519))), 30, 62)) * 3);;
            c_6522 = (if (y_6518 < 48) { wl_6513.clone() } else { wt_6512.clone() });;
            m_6521 = (0.5 - (0.25 * ch_6525));;
            p_6516 = (p_6516 * 3.0);;
            F_6523.setf(p_6516, (c_6522.get(0) + (((F_6523.geti(q_6520) as f64) - c_6522.get(0)) * m_6521)));;
            F_6523.setf((p_6516 + 1.0), (c_6522.get(1) + (((F_6523.geti((q_6520 + 1)) as f64) - c_6522.get(1)) * m_6521)));;
            F_6523.setf((p_6516 + 2.0), (c_6522.get(2) + (((F_6523.geti((q_6520 + 2)) as f64) - c_6522.get(2)) * m_6521)));;
            v_2_9110 = (m::sin((((x_6517 * 0.42) - (S_6510.t_.get() * (0.9 + (ch_6525 * 2.0)))) + ((y_6518 as f64) * 2.3))) + m::sin((((x_6517 * 0.19) + (S_6510.t_.get() * 0.5)) + (y_6518 as f64))));;
            if (v_2_9110 > (1.45 - (ch_6525 * 0.5))) {
                { let t0 = p_6516; let t1 = F_6523.getif(t0); let t2 = ((t1 as f64) + ((wl_6513.get(0) - (F_6523.getif(p_6516) as f64)) * 0.6)); F_6523.setf(t0, t2);  };
                { let t3 = (p_6516 + 1.0); let t4 = F_6523.getif(t3); let t5 = ((t4 as f64) + ((wl_6513.get(1) - (F_6523.getif((p_6516 + 1.0)) as f64)) * 0.6)); F_6523.setf(t3, t5);  };
                { let t6 = (p_6516 + 2.0); let t7 = F_6523.getif(t6); let t8 = ((t7 as f64) + ((wl_6513.get(2) - (F_6523.getif((p_6516 + 2.0)) as f64)) * 0.6)); F_6523.setf(t6, t8);  };
            }
            if ((ic_6524 > 0.02) && ((m::abs((x_6517 - 59.0)) + (((y_6518 - 48).abs() * 2) as f64)) > (5.0 - (ic_6524 * 2.0)))) {
                m_2_9114 = (ic_6524 * (0.82 + (0.14 * self.f_nz_877((x_6517 * 0.5), ((y_6518 as f64) * 1.5)))));;
                { let t9 = p_6516; let t10 = F_6523.getif(t9); let t11 = ((t10 as f64) + ((icc_6526.get(0) - (F_6523.getif(p_6516) as f64)) * m_2_9114)); F_6523.setf(t9, t11);  };
                { let t12 = (p_6516 + 1.0); let t13 = F_6523.getif(t12); let t14 = ((t13 as f64) + ((icc_6526.get(1) - (F_6523.getif((p_6516 + 1.0)) as f64)) * m_2_9114)); F_6523.setf(t12, t14);  };
                { let t15 = (p_6516 + 2.0); let t16 = F_6523.getif(t15); let t17 = ((t16 as f64) + ((icc_6526.get(2) - (F_6523.getif((p_6516 + 2.0)) as f64)) * m_2_9114)); F_6523.setf(t15, t17);  };
            } else {
                if (((((V_6511.d[2].get() > 0.5) && (V_6511.d[1].get() < 0.3)) && (((x_6517 + ((y_6518 * 3) as f64)) % 11.0) > 6.0)) && (y_6518 != 49)) && (m::abs((x_6517 - 59.0)) > 6.0)) {
                    m_3_9115 = ((V_6511.d[2].get() - 0.5) * 1.5);;
                    { let t18 = p_6516; let t19 = F_6523.getif(t18); let t20 = ((t19 as f64) + ((icc_6526.get(0) - (F_6523.getif(p_6516) as f64)) * m_3_9115)); F_6523.setf(t18, t20);  };
                    { let t21 = (p_6516 + 1.0); let t22 = F_6523.getif(t21); let t23 = ((t22 as f64) + ((icc_6526.get(1) - (F_6523.getif((p_6516 + 1.0)) as f64)) * m_3_9115)); F_6523.setf(t21, t23);  };
                    { let t24 = (p_6516 + 2.0); let t25 = F_6523.getif(t24); let t26 = ((t25 as f64) + ((icc_6526.get(2) - (F_6523.getif((p_6516 + 2.0)) as f64)) * m_3_9115)); F_6523.setf(t24, t26);  };
                }
            }
            i_6515 = i_6515 + 1;
        }
    }

    fn f_flood_945(&self, k_6553: &R<S9>, S_6554: &R<S6>, V_6555: &R<S10>, wt_6556: &Arr<f64>, wl_6557: &Arr<f64>, w1_6558: &Arr<f64>) {
        let mut i_6559: i64 = 0;
        let mut p_6560: f64 = f64::NAN;
        let mut x_6561: f64 = f64::NAN;
        let mut y_6562: i64 = 0;
        let mut v_6563: bool = false;
        let mut l_6564: f64 = f64::NAN;
        let mut F_6565: Ta<u8> = <Ta<u8>>::u();
        let mut c_6566: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9131: i64 = 0;
        let mut p_3_9133: f64 = f64::NAN;
        let mut x_3_9135: f64 = f64::NAN;
        let mut v_3_9138: f64 = f64::NAN;
        let mut c_3_9140: Arr<f64> = <Arr<f64>>::u();
        l_6564 = (V_6555.d[15].get() * 1.05);
        F_6565 = self.g_fb_5.clone();
        if (l_6564 > 0.02) {
            i_6559 = 0;;
            'l1: while (i_6559 < self.g_FLP_5983.len()) {
                if (self.g_FLP_5983.get((i_6559 + 1)) < l_6564) {
                    p_6560 = self.g_FLP_5983.get(i_6559);;
                    x_6561 = (p_6560 % 128.0);;
                    y_6562 = (i32f((p_6560 / 128.0)) | i32i(0));;
                    v_6563 = (m::sin((((x_6561 * 0.5) - (S_6554.t_.get() * 2.2)) + ((y_6562 as f64) * 1.9))) > 0.72);;
                    c_6566 = (if v_6563 { wl_6557.clone() } else { wt_6556.clone() });;
                    p_6560 = (p_6560 * 3.0);;
                    F_6565.setf(p_6560, c_6566.get(0));;
                    F_6565.setf((p_6560 + 1.0), c_6566.get(1));;
                    F_6565.setf((p_6560 + 2.0), c_6566.get(2));;
                }
                i_6559 = (i_6559 + 2);;
            }
        }
        v_3_9138 = (V_6555.d[5].get() * 0.95);;
        if (v_3_9138 > 0.15) {
            i_3_9131 = 0;;
            'l2: while (i_3_9131 < self.g_PUD_5984.len()) {
                if (self.g_PUD_5984.get((i_3_9131 + 1)) < v_3_9138) {
                    p_3_9133 = self.g_PUD_5984.get(i_3_9131);;
                    x_3_9135 = (p_3_9133 % 128.0);;
                    c_3_9140 = (if ((self.g_PUD_5984.get((i_3_9131 + 1)) > 0.8) && (V_6555.d[12].get() > 0.3)) { w1_6558.clone() } else { (if (m::sin(((x_3_9135 * 0.7) + S_6554.t_.get())) > 0.8) { wl_6557.clone() } else { self.f_mix_615(&wt_6556, &wl_6557, 0.4) }) });;
                    p_3_9133 = (p_3_9133 * 3.0);;
                    F_6565.setf(p_3_9133, c_3_9140.get(0));;
                    F_6565.setf((p_3_9133 + 1.0), c_3_9140.get(1));;
                    F_6565.setf((p_3_9133 + 2.0), c_3_9140.get(2));;
                }
                i_3_9131 = (i_3_9131 + 2);;
            }
        }
    }

    fn f_stream_943(&self, k_6527: &R<S9>, S_6528: &R<S6>, X0_6529: i64, X1_6530: i64, y0_6531: i64, ym_6532: i64, y1_6533: i64, w_6534: i64, ln_6535: f64, c0_6536: &Arr<f64>) {
        let mut y_6537: i64 = 0;
        let mut j_6538: i64 = 0;
        let mut x_6539: i64 = 0;
        let mut u_6540: f64 = f64::NAN;
        y_6537 = y0_6531;;
        'l1: while (y_6537 <= y1_6533) {
            j_6538 = 0;;
            'l2: while (j_6538 < w_6534) {
                x_6539 = (((if (y_6537 < ym_6532) { X0_6529 } else { X1_6530 }) + j_6538) + (if (y_6537 > ym_6532) { i64f(m::round((ln_6535 * ((y_6537 - ym_6532) as f64)))) } else { 0 }));;
                if (((y_6537 == ym_6532) && (j_6538 == 0)) && (X1_6530 != X0_6529)) {
                    self.f_px_617_1((x_6539 - 1), y_6537, &k_6527.w1_.get(), f64::NAN);
                }
                u_6540 = ((((y_6537 as f64) - (S_6528.t_.get() * 15.0)) + (self.f_hsh_622_0((((j_6538 as f64) * 3.7) + (X0_6529 as f64))) * 8.0)) % 7.0);;
                if (u_6540 < 0.0) {
                    u_6540 = (u_6540 + 7.0);;
                }
                self.f_px_617_1(x_6539, y_6537, &(if (u_6540 < 2.4) { k_6527.w1_.get() } else { (if (u_6540 < 5.0) { k_6527.w2_.get() } else { c0_6536.clone() }) }), f64::NAN);
                j_6538 = j_6538 + 1;
            }
            y_6537 = y_6537 + 1;
        }
    }

    fn f_px_617_4(&self, x_4161: f64, y_4162: f64, c_4163: &Arr<f64>, a_4164: f64) {
        let mut c_4163 = c_4163.clone();
        let mut a_4164 = a_4164;
        let mut x_2_8189: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8189 = ((i32f((x_4161 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_8189 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8189 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_1((x_2_8189 as f64), ((x_2_8189 + 1) as f64), ((i32f((y_4162 + 512.0)) | i32i(0)) - 512), &c_4163, a_4164);
    }

    fn f_rect_618_3(&self, x_4165: f64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8190: i64 = 0;
        let mut y_2_8191: i64 = 0;
        let mut w_2_8192: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8190 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8191 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_8192 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_8190 as f64), ((x_2_8190 + w_2_8192) as f64), (y_2_8191 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_2(&self, x_4172: f64, y_4173: i64, w_4174: i64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_3(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_falls_944(&self, k_6541: &R<S9>, S_6542: &R<S6>, V_6543: &R<S10>, G_6544: f64) {
        let mut w_6545: i64 = 0;
        let mut fr_6546: f64 = f64::NAN;
        let mut i_6547: i64 = 0;
        let mut x_6548: f64 = f64::NAN;
        let mut y_6549: f64 = f64::NAN;
        let mut ln_6550: f64 = f64::NAN;
        let mut c_6551: Arr<f64> = <Arr<f64>>::u();
        let mut u_6552: i64 = 0;
        let mut i_3_9121: i64 = 0;
        let mut x_3_9123: f64 = f64::NAN;
        let mut y_3_9125: f64 = f64::NAN;
        let mut u_3_9127: f64 = f64::NAN;
        let mut u_4_9128: f64 = f64::NAN;
        let mut u_5_9129: f64 = f64::NAN;
        w_6545 = (3 + (if (V_6543.d[15].get() > 0.35) { 2 } else { (if (V_6543.d[13].get() > 0.5) { 1 } else { 0 }) }));
        fr_6546 = self.f_clamp_2_0(((V_6543.d[1].get() * 1.2) - 0.2), 0, 1);
        ln_6550 = (if (V_6543.d[0].get() > 0.4) { ((0.55 * V_6543.d[0].get()) * (0.3 + G_6544)) } else { 0.0 });
        c_6551 = self.f_mix_615(&k_6541.wt_.get(), &k_6541.w2_.get(), 0.25);
        self.f_stream_943(&k_6541, &S_6542, 64, 61, 38, 43, 48, w_6545, ln_6550, &c_6551);
        if (fr_6546 > 0.02) {
            i_6547 = 0;;
            'l1: while (i_6547 < 6) {
                x_6548 = vg(&([64.0, 66.0, 67.0, 60.0, 62.0, 64.0]), i_6547);;
                y_6549 = vg(&([38.0, 38.0, 38.0, 43.0, 43.0, 44.0]), i_6547);;
                u_6552 = i64f(m::round((vg(&([4.0, 6.0, 4.0, 4.0, 5.0, 3.0]), i_6547) * fr_6546)));;
                if (u_6552 > 0) {
                    self.f_vl_620(x_6548, y_6549, u_6552, &k_6541.w1_.get(), f64::NAN);
                    self.f_vl_620((x_6548 + ((if ((i32i(i_6547) & i32i(1)) != 0) { (-1) } else { 1 }) as f64)), y_6549, 1.max((u_6552 - 2)), &k_6541.w2_.get(), f64::NAN);
                }
                i_6547 = i_6547 + 1;
            }
        }
        i_3_9121 = 0;;
        'l2: while (i_3_9121 < 5) {
            u_3_9127 = (((S_6542.t_.get() * 1.7) + ((i_3_9121 as f64) * 0.21)) % 1.0);;
            x_3_9123 = (((62.0 + ((w_6545 as f64) / 2.0)) + (ln_6550 * 5.0)) + (((self.f_hsh_622_1(((i_3_9121 * 7) + i64f(m::floor(((S_6542.t_.get() * 1.7) + ((i_3_9121 as f64) * 0.21)))))) - 0.5) * (5.0 + (V_6543.d[15].get() * 5.0))) * (0.4 + u_3_9127)));;
            y_3_9125 = (48.0 - (((((2.0 + (V_6543.d[15].get() * 1.6)) * 4.0) * u_3_9127) * (1.0 - u_3_9127)) * 0.7));;
            if (fr_6546 < 0.8) {
                self.f_px_617_4(x_3_9123, y_3_9125, &k_6541.w1_.get(), 0.9);
            }
            i_3_9121 = i_3_9121 + 1;
        }
        self.f_hl_619_2((61.0 + (ln_6550 * 5.0)), 48, (w_6545 + 2), &k_6541.w1_.get(), f64::NAN);
        if (fr_6546 < 0.5) {
            u_4_9128 = ((S_6542.t_.get() * 0.8) % 1.0);;
            self.f_hl_619_2((59.0 - (u_4_9128 * 5.0)), 49, 3, &k_6541.w1_.get(), (0.7 * (1.0 - u_4_9128)));
            self.f_hl_619_2((58.0 - (u_4_9128 * 8.0)), 50, 2, &k_6541.w1_.get(), (0.5 * (1.0 - u_4_9128)));
        }
        if (V_6543.d[15].get() > 0.3) {
            u_5_9129 = self.f_smooth01_150_4(V_6543.d[15].get(), 0.3, 0.8);;
            self.f_stream_943(&k_6541, &S_6542, 74, 73, 40, 44, i64f(m::round((40.0 + (9.0 * u_5_9129)))), 2, 0.0, &c_6551);
            self.f_stream_943(&k_6541, &S_6542, 92, 92, 43, 60, i64f(m::round((43.0 + (7.0 * u_5_9129)))), 2, 0.0, &c_6551);
        }
    }

    fn f_lerp_3(&self, a_325: f64, b_326: f64, t_327: f64) -> f64 {
        return (a_325 + ((b_326 - a_325) * t_327));
    }

    fn f_tipper_946(&self, k_6567: &R<S9>, S_6568: &R<S6>, V_6569: &R<S10>) {
        let mut fz_6570: bool = false;
        let mut per_6571: i64 = 0;
        let mut u_6572: f64 = f64::NAN;
        let mut a_6573: f64 = f64::NAN;
        let mut i_6574: i64 = 0;
        let mut x_6575: i64 = 0;
        let mut y_6576: i64 = 0;
        let mut B_6577: Arr<f64> = <Arr<f64>>::u();
        let mut D_6578: Arr<f64> = <Arr<f64>>::u();
        let mut y_3_9142: i64 = 0;
        let mut y_4_9143: i64 = 0;
        let mut i_2_9144: i64 = 0;
        fz_6570 = ((V_6569.d[1].get() > 0.5) || (V_6569.d[2].get() > 0.7));
        per_6571 = (if (V_6569.d[5].get() > 0.5) { 6 } else { 9 });
        B_6577 = k_6567.bam_.get();
        D_6578 = k_6567.bamD_.get();
        if (!fz_6570 || (S_6568.sh_.get() > 0.1)) {
            {  let t0 = S_6568.sh_.get(); let t1 = (t0 + k_6567.dt_.get()); S_6568.sh_.set(t1);  };
        }
        if (S_6568.sh_.get() > (per_6571 as f64)) {
            S_6568.sh_.set((if fz_6570 { 0.0 } else { (S_6568.sh_.get() - (per_6571 as f64)) }));;
        }
        u_6572 = S_6568.sh_.get();;
        a_6573 = (if (((u_6572 < 5.0) && (u_6572 > 1.9)) || (u_6572 < 0.001)) { ((-0.42) + (0.06 * self.f_smooth01_150_0(u_6572, 3, 5))) } else { (if (u_6572 >= ((per_6571 as f64) - 1.6)) { self.f_lerp_3((-0.36), 0.5, self.f_smooth01_150_4(u_6572, ((per_6571 as f64) - 1.6), ((per_6571 as f64) - 1.2))) } else { (if (u_6572 >= 5.0) { (-0.36) } else { (if (u_6572 < 0.7) { 0.5 } else { (self.f_lerp_3(0.5, (-0.42), self.f_smooth01_150_4(u_6572, 0.7, 1.05)) + (if (u_6572 > 1.05) { ((0.12 * m::exp(((-(u_6572 - 1.05)) * 6.0))) * m::cos(((u_6572 - 1.05) * 22.0))) } else { 0.0 })) }) }) }) });;
        if (fz_6570 && (u_6572 < 0.2)) {
            a_6573 = (-0.42);;
        }
        if !fz_6570 {
            y_6576 = 41;;
            'l1: while (y_6576 < i64f(m::round((44.4 + (m::sin(a_6573) * 4.4))))) {
                if ((((((y_6576 as f64) - (S_6568.t_.get() * 14.0)) % 5.0) + 5.0) % 5.0) < 3.4) {
                    self.f_px_617_1(32, y_6576, &k_6567.w1_.get(), f64::NAN);
                } else {
                    self.f_px_617_1(32, y_6576, &k_6567.w2_.get(), f64::NAN);
                }
                y_6576 = y_6576 + 1;
            }
        }
        if (!fz_6570 && ((u_6572 > ((per_6571 as f64) - 1.25)) || (u_6572 < 0.55))) {
            y_3_9142 = 47;;
            'l2: while (y_3_9142 < 49) {
                self.f_px_617_1((33 + (i32i((i32f(((y_3_9142 as f64) + (S_6568.t_.get() * 12.0))) | i32i(0))) & i32i(1))), y_3_9142, &k_6567.w1_.get(), f64::NAN);
                self.f_px_617_1(34, y_3_9142, &k_6567.w2_.get(), f64::NAN);
                y_3_9142 = y_3_9142 + 1;
            }
        }
        self.f_vl_620(28.0, 44.0, 3, &k_6567.wd_.get(), f64::NAN);
        self.f_vl_620(29.0, 44.0, 3, &k_6567.wd_.get(), f64::NAN);
        i_6574 = (-5);;
        'l3: while (i_6574 <= 5) {
            x_6575 = (28 + i_6574);;
            y_4_9143 = i64f(m::round((44.0 + (m::sin(a_6573) * (i_6574 as f64)))));;
            self.f_px_617_1(x_6575, (y_4_9143 - 1), &(if ((i_6574 == 5) || (i_6574 == 0)) { D_6578.clone() } else { B_6577.clone() }), f64::NAN);
            self.f_px_617_1(x_6575, y_4_9143, &(if (i_6574 == 5) { D_6578.clone() } else { k_6567.bamM_.get() }), f64::NAN);
            i_6574 = i_6574 + 1;
        }
        self.f_hl_619_0(22, 47, 3, &k_6567.stC_.get(), f64::NAN);
        if (V_6569.d[1].get() > 0.3) {
            i_2_9144 = (-4);;
            'l4: while (i_2_9144 <= 4) {
                self.f_px_617_1((28 + i_2_9144), (i64f(m::round((44.0 + (m::sin(a_6573) * (i_2_9144 as f64))))) - 2), &k_6567.w1_.get(), f64::NAN);
                i_2_9144 = (i_2_9144 + 1);;
            }
        }
        if fz_6570 {
            self.f_vl_620(32.0, 41.0, 2, &k_6567.w1_.get(), f64::NAN);
        }
    }

    fn f_lowMist_957(&self, S_6730: &R<S6>, a_6731: f64, c_6732: &Arr<f64>) {
        let l_g_FOGF_5969 = self.g_FOGF_5969.sl();
        let mut F_6733: Ta<u8> = <Ta<u8>>::u();
        let mut x_6734: i64 = 0;
        let mut y_6735: i64 = 0;
        let mut v_6736: f64 = f64::NAN;
        let mut i_6737: i64 = 0;
        let mut o_6738: i64 = 0;
        let mut v_2_9220: f64 = f64::NAN;
        let mut v_3_9221: f64 = f64::NAN;
        if (a_6731 < 0.02) {
            return;
        }
        F_6733 = self.g_fb_5.clone();
        o_6738 = (i32f((S_6730.t_.get() * 4.4)) | i32i(0));
        y_6735 = 41;;
        'l1: while (y_6735 < 51) {
            x_6734 = 19;;
            'l2: while (x_6734 < 108) {
                'c2: {
                    v_6736 = l_g_FOGF_5969.get((((i32i((y_6735 * 2)) & i32i(63)) * 256) + (i32i(((x_6734 + 256000) - o_6738)) & i32i(255))));;
                    v_2_9220 = ((v_6736 - 0.4) * 3.2);;
                    if (v_2_9220 <= 0.0) {
                        break 'c2;
                    }
                    v_3_9221 = (((m::min(1.0, v_2_9220) * a_6731) * 0.85) * self.f_smooth01_150_3(y_6735, 40, 46));;
                    i_6737 = (((y_6735 * 128) + x_6734) * 3);;
                    { let t0 = i_6737; let t1 = F_6733.geti(t0); let t2 = ((t1 as f64) + ((c_6732.get(0) - (F_6733.geti(i_6737) as f64)) * v_3_9221)); F_6733.set(t0, t2);  };
                    { let t3 = (i_6737 + 1); let t4 = F_6733.geti(t3); let t5 = ((t4 as f64) + ((c_6732.get(1) - (F_6733.geti((i_6737 + 1)) as f64)) * v_3_9221)); F_6733.set(t3, t5);  };
                    { let t6 = (i_6737 + 2); let t7 = F_6733.geti(t6); let t8 = ((t7 as f64) + ((c_6732.get(2) - (F_6733.geti((i_6737 + 2)) as f64)) * v_3_9221)); F_6733.set(t6, t8);  };
                }
                x_6734 = x_6734 + 1;
            }
            y_6735 = y_6735 + 1;
        }
    }

    fn f_gust_932_1(&self, S_6437: &R<S6>, x_6438: f64) -> f64 {
        let mut v_6439: f64 = f64::NAN;
        v_6439 = m::sin((((S_6437.gt_.get() * 6.283185307179586) / 4.4) - (x_6438 * 0.03)));
        return (if (v_6439 > 0.0) { (v_6439 * v_6439) } else { 0.0 });
    }

    fn f_dump_930(&self, k_6422: &R<S9>, p_6423: [f64; 5], r_6424: f64) {
        let mut i_6425: i64 = 0;
        let mut x_6426: f64 = f64::NAN;
        let mut y_6427: f64 = f64::NAN;
        i_6425 = 0;
        'l1: while (i_6425 < 12) {
            x_6426 = (p_6423[0] + (((self.f_hsh_622_1((i_6425 * 3)) - 0.5) * p_6423[2]) * 1.5));
            y_6427 = (((p_6423[1] - 1.0) + (4.0 * self.f_hsh_622_1((i_6425 * 5)))) + ((26.0 * r_6424) * r_6424));
            if (y_6427 < ((if (p_6423[0] > 98.0) { 44 } else { 47 }) as f64)) {
                self.f_rect_618_1(x_6426, y_6427, (2 + (i32i(i_6425) & i32i(1))), (1 + (if ((i_6425 % 3) != 0) { 1 } else { 0 })), &k_6422.w1_.get(), f64::NAN);
            }
            i_6425 = i_6425 + 1;
        }
    }

    fn f_bough_949(&self, p_6612: &Arr<[f64; 2]>, dx_6613: i64, dy_6614: i64, c0_6615: &Arr<f64>, c1_6616: &Arr<f64>, c2_6617: &Arr<f64>, s_6618: f64) {
        let l_g_TM_5987 = self.g_TM_5987.sl();
        let mut i_6619: i64 = 0;
        let mut j_6620: i64 = 0;
        let mut h_6621: i64 = 0;
        let mut X_6622: i64 = 0;
        let mut Y_6623: i64 = 0;
        let mut w_6624: i64 = 0;
        let mut u_6625: f64 = f64::NAN;
        let mut A_6626: [f64; 2] = <[f64; 2]>::u();
        let mut B_6627: [f64; 2] = <[f64; 2]>::u();
        let mut N_6628: i64 = 0;
        i_6619 = 0;;
        'l1: while (i_6619 < (p_6612.len() - 1)) {
            A_6626 = p_6612.get(i_6619);;
            B_6627 = p_6612.get((i_6619 + 1));;
            N_6628 = i64f(m::ceil(m::max(m::abs((B_6627[0] - A_6626[0])), m::abs((B_6627[1] - A_6626[1])))));;
            j_6620 = 0;;
            'l2: while (j_6620 <= N_6628) {
                u_6625 = (((i_6619 as f64) + ((j_6620 as f64) / (N_6628 as f64))) / ((p_6612.len() - 1) as f64));;
                w_6624 = i64f(m::round(self.f_lerp_3(4.4, 1.6, u_6625)));;
                X_6622 = i64f(m::round((self.f_lerp_3(A_6626[0], B_6627[0], ((j_6620 as f64) / (N_6628 as f64))) + ((dx_6613 as f64) * u_6625))));;
                Y_6623 = i64f(m::round(((self.f_lerp_3(A_6626[1], B_6627[1], ((j_6620 as f64) / (N_6628 as f64))) + ((dy_6614 as f64) * u_6625)) - ((w_6624 as f64) / 2.0))));;
                h_6621 = (if (s_6618 > 0.5) { (-1) } else { 0 });;
                'l3: while (h_6621 < w_6624) {
                    if !(l_g_TM_5987.geti(((self.f_clamp_2_2((Y_6623 + h_6621), 0, 63) * 128) + X_6622)) != 0) {
                        self.f_px_617_1(X_6622, (Y_6623 + h_6621), &(if (h_6621 < 0) { self.g_S_SN_6013.get() } else { (if (h_6621 == 0) { c1_6616.clone() } else { (if ((h_6621 == (w_6624 - 1)) && (w_6624 > 2)) { c2_6617.clone() } else { c0_6615.clone() }) }) }), f64::NAN);
                    }
                    h_6621 = h_6621 + 1;
                }
                j_6620 = j_6620 + 1;
            }
            i_6619 = i_6619 + 1;
        }
    }

    fn f_paintPad_923(&self, P_6347: &Ta<i16>, x0_6348: f64, y0_6349: f64, tl_6350: f64, dk_6351: i64, nt_6352: i64, rp_6353: &Arr<f64>, sr_6354: &Arr<f64>, th_6355: f64, sl_6356: f64, gx_6357: f64, gw_6358: f64, phs_6359: f64) {
        let mut F_6360: Ta<u8> = <Ta<u8>>::u();
        let mut i_6361: i64 = 0;
        let mut x_6362: f64 = f64::NAN;
        let mut y_6363: f64 = f64::NAN;
        let mut s_6364: i64 = 0;
        let mut q_6365: f64 = f64::NAN;
        let mut k_6366: Arr<f64> = <Arr<f64>>::u();
        let mut a_6367: i64 = 0;
        let mut q_3_9053: f64 = f64::NAN;
        let mut k_2_9054: f64 = f64::NAN;
        F_6360 = self.g_fb_5.clone();
        a_6367 = ((256 - dk_6351) - nt_6352);
        i_6361 = 0;;
        'l1: while (i_6361 < P_6347.len()) {
            'c1: {
                x_6362 = (x0_6348 + (P_6347.geti(i_6361) as f64));;
                y_6363 = ((y0_6349 + (P_6347.geti((i_6361 + 1)) as f64)) + (i64f(m::round(((P_6347.geti(i_6361) as f64) * tl_6350))) as f64));;
                if ((P_6347.geti((i_6361 + 6)) <= 2) && (gw_6358 > 0.25)) {
                    x_6362 = (x_6362 + (i64f(m::round(((gw_6358 * 0.8) + (0.6 * m::sin((phs_6359 + ((P_6347.geti(i_6361) as f64) * 0.5))))))) as f64));;
                }
                if ((((x_6362 < 0.0) || (x_6362 >= 128.0)) || (y_6363 < 0.0)) || (y_6363 >= 64.0)) {
                    break 'c1;
                }
                s_6364 = (i32i((((P_6347.geti((i_6361 + 2)) * a_6367) + (P_6347.geti((i_6361 + 3)) * dk_6351)) + (P_6347.geti((i_6361 + 4)) * nt_6352))) >> (8 & 31));;
                if (gw_6358 > 0.05) {
                    q_6365 = (1.0 - (m::abs((x_6362 - gx_6357)) / 10.0));;
                    if (q_6365 > 0.0) {
                        s_6364 = 15.min((s_6364 + (i32f(((q_6365 * 5.0) * m::min(1.0, gw_6358))) | i32i(0))));;
                    }
                }
                k_6366 = rp_6353.clone();;
                if ((P_6347.geti((i_6361 + 5)) as f64) < th_6355) {
                    k_6366 = sr_6354.clone();;
                    s_6364 = 15.min((6 + (i32i((s_6364 * 10)) >> (4 & 31))));;
                } else {
                    if ((P_6347.geti((i_6361 + 5)) as f64) < sl_6356) {
                        k_6366 = sr_6354.clone();;
                        s_6364 = (1 + (i32i((s_6364 * 8)) >> (4 & 31)));;
                    }
                }
                q_3_9053 = (((y_6363 * 128.0) + x_6362) * 3.0);;
                s_6364 = (s_6364 * 3);;
                F_6360.setf(q_3_9053, k_6366.get(s_6364));;
                F_6360.setf((q_3_9053 + 1.0), k_6366.get((s_6364 + 1)));;
                F_6360.setf((q_3_9053 + 2.0), k_6366.get((s_6364 + 2)));;
                if ((self.g_FLA_5999.get() > 0.04) && (P_6347.geti((i_6361 + 6)) < 3)) {
                    k_2_9054 = ((self.g_FLA_5999.get() * (if (P_6347.geti(i_6361) < 2) { 0.75 } else { 0.4 })) * (if (P_6347.geti((i_6361 + 6)) > 1) { 0.5 } else { 1.0 }));;
                    { let t0 = q_3_9053; let t1 = F_6360.getif(t0); let t2 = ((t1 as f64) + (((255 - F_6360.getif(q_3_9053)) as f64) * k_2_9054)); F_6360.setf(t0, t2);  };
                    { let t3 = (q_3_9053 + 1.0); let t4 = F_6360.getif(t3); let t5 = ((t4 as f64) + (((246 - F_6360.getif((q_3_9053 + 1.0))) as f64) * k_2_9054)); F_6360.setf(t3, t5);  };
                    { let t6 = (q_3_9053 + 2.0); let t7 = F_6360.getif(t6); let t8 = ((t7 as f64) + (((240 - F_6360.getif((q_3_9053 + 2.0))) as f64) * k_2_9054)); F_6360.setf(t6, t8);  };
                }
            }
            i_6361 = (i_6361 + 7);;
        }
    }

    fn f_tree_950(&self, k_6629: &R<S9>, S_6630: &R<S6>, V_6631: &R<S10>, am_6632: &Arr<f64>, su_6633: &Arr<f64>, dk_6634: f64, nt_6635: f64) {
        let mut i_6636: i64 = 0;
        let mut wv_6637: f64 = f64::NAN;
        let mut ld_6638: f64 = f64::NAN;
        let mut b1_6639: Arr<f64> = <Arr<f64>>::u();
        let mut b2_6640: Arr<f64> = <Arr<f64>>::u();
        let mut b3_6641: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6642: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6643: Arr<f64> = <Arr<f64>>::u();
        let mut Dk_6644: i64 = 0;
        let mut Nt_6645: i64 = 0;
        let mut ge_6646: f64 = f64::NAN;
        let mut gl_6647: Arr<f64> = <Arr<f64>>::u();
        let mut gh_6648: Arr<f64> = <Arr<f64>>::u();
        let mut q_6649: f64 = f64::NAN;
        let mut c_6650: Arr<f64> = <Arr<f64>>::u();
        let mut r_6651: f64 = f64::NAN;
        let mut gx_6652: f64 = f64::NAN;
        let mut st_6653: f64 = f64::NAN;
        let mut th_6654: f64 = f64::NAN;
        let mut sl_6655: f64 = f64::NAN;
        let mut dpI_6656: i64 = 0;
        let mut dpT_6657: f64 = f64::NAN;
        let mut p_6658: [f64; 5] = <[f64; 5]>::u();
        let mut g_6659: f64 = f64::NAN;
        let mut dx_6660: i64 = 0;
        let mut sag_6661: f64 = f64::NAN;
        let mut mth_6662: f64 = f64::NAN;
        let mut dy_6663: i64 = 0;
        let mut tl_6664: f64 = f64::NAN;
        let mut i_2_9162: i64 = 0;
        let mut c_2_9164: Arr<f64> = <Arr<f64>>::u();
        let mut dx_2_9168: i64 = 0;
        wv_6637 = V_6631.d[0].get();
        ld_6638 = V_6631.d[1].get();
        b1_6639 = self.f_mulc_926(&Arr::<f64>::of(vec![196.0, 124.0, 116.0]), &am_6632, &su_6633, 0.3);
        b2_6640 = self.f_mulc_926(&Arr::<f64>::of(vec![196.0, 124.0, 116.0]), &am_6632, &su_6633, 0.75);
        b3_6641 = self.f_mulc_926(&Arr::<f64>::of(vec![140.0, 80.0, 112.0]), &am_6632, &su_6633, 0.05);
        hi_6642 = Arr::<f64>::of(vec![]);
        sn_6643 = Arr::<f64>::of(vec![]);
        Dk_6644 = i64f(m::round((dk_6634 * 256.0)));
        Nt_6645 = i64f(m::round((nt_6635 * 256.0)));
        ge_6646 = S_6630.gu_.get();
        gl_6647 = self.f_mix_615(&Arr::<f64>::of(vec![46.0, 128.0, 96.0]), &Arr::<f64>::of(vec![44.0, 120.0, 112.0]), V_6631.d[5].get());
        gh_6648 = self.f_mix_615(&Arr::<f64>::of(vec![176.0, 232.0, 112.0]), &Arr::<f64>::of(vec![120.0, 208.0, 136.0]), V_6631.d[5].get());
        if ((ld_6638 + V_6631.d[2].get()) > 0.05) {
            gl_6647 = self.f_mix_615(&gl_6647, &Arr::<f64>::of(vec![48.0, 124.0, 124.0]), m::min(1.0, (ld_6638 + V_6631.d[2].get())));;
            gh_6648 = self.f_mix_615(&gh_6648, &Arr::<f64>::of(vec![124.0, 196.0, 160.0]), (m::min(1.0, (ld_6638 + V_6631.d[2].get())) * 0.7));;
        }
        i_6636 = 0;;
        'l1: while (i_6636 < 16) {
            q_6649 = ((i_6636 as f64) / 15.0);;
            c_6650 = self.f_mulc_926(&self.f_mix_615(&gl_6647, &gh_6648, m::pow(q_6649, 1.15)), &am_6632, &su_6633, (m::max(0.0, (q_6649 - 0.25)) * 0.85));;
            let _ = { let t0 = hi_6642.clone(); t0.push(c_6650.get(0)); t0.push(c_6650.get(1)); t0.push(c_6650.get(2)); t0.len() };
            c_2_9164 = self.f_mulc_926(&(if (V_6631.d[1].get() > 0.3) { Arr::<f64>::of(vec![246.0, 249.0, 255.0]) } else { Arr::<f64>::of(vec![206.0, 214.0, 222.0]) }), &am_6632, &su_6633, (q_6649 * 0.5));;
            let _ = { let t1 = sn_6643.clone(); t1.push(c_2_9164.get(0)); t1.push(c_2_9164.get(1)); t1.push(c_2_9164.get(2)); t1.len() };
            i_6636 = i_6636 + 1;
        }
        self.g_S_SN_6013.set(Arr::<f64>::of(vec![sn_6643.get(42), sn_6643.get(43), sn_6643.get(44)]));;
        gx_6652 = (if (ge_6646 > 0.02) { (((S_6630.ge_.get() / 3.6) * 170.0) - 20.0) } else { (((((S_6630.gt_.get() * 128.0) / 4.4) * 1.65) % 210.0) - 30.0) });
        st_6653 = V_6631.d[14].get();
        th_6654 = (m::max((V_6631.d[1].get() * 0.96), (V_6631.d[11].get() * 0.22)) * 254.0);
        sl_6655 = ((V_6631.d[12].get() * 0.6) * 254.0);
        S_6630.dp_.set(((S_6630.dp_.get() + (k_6629.dt_.get() * ((if (ld_6638 > 0.8) { 1 } else { 0 }) as f64))) % 45.0));;
        dpI_6656 = i64f(m::floor((S_6630.dp_.get() / 9.0)));
        dpT_6657 = (S_6630.dp_.get() % 9.0);
        i_2_9162 = 0;;
        'l2: while (i_2_9162 < 5) {
            p_6658 = self.g_PDS_5980.get(i_2_9162);
            g_6659 = ((self.f_gust_932_1(&S_6630, p_6658[0]) * wv_6637) + ((ge_6646 * 1.1) * m::max(0.0, (1.0 - (m::abs((p_6658[0] - gx_6652)) / 60.0)))));
            dx_6660 = i64f(m::round((p_6658[4] * ((((if (wv_6637 > 0.4) { ((wv_6637 - 0.3) * 1.6) } else { 0.0 }) + (g_6659 * 2.6)) + (st_6653 * 3.4)) + (m::sin(((S_6630.sg_.get() * 1.1) - ((i_2_9162 as f64) * 0.9))) * (0.55 + (0.4 * wv_6637)))))));
            sag_6661 = (((ld_6638 * 1.8) + (V_6631.d[5].get() * 0.5)) + (V_6631.d[12].get() * 0.8));
            mth_6662 = th_6654;
            if ((ld_6638 > 0.8) && (dpI_6656 == i_2_9162)) {
                if (dpT_6657 < 3.0) {
                    sag_6661 = (sag_6661 + (dpT_6657 * 0.3));;
                } else {
                    r_6651 = (dpT_6657 - 3.0);;
                    sag_6661 = (sag_6661 - ((1.6 * m::exp(((-r_6651) * 0.9))) * m::cos((r_6651 * 5.0))));;
                    mth_6662 = (if (r_6651 < 1.0) { (th_6654 * (1.0 - self.f_smooth01_150_1(r_6651, 0, 0.8))) } else { (th_6654 * self.f_smooth01_150_1(r_6651, 1, 5.8)) });;
                    if (r_6651 < 1.4) {
                        self.f_dump_930(&k_6629, p_6658, r_6651);
                    }
                }
            }
            dx_2_9168 = self.f_clamp_2_2(dx_6660, (-2), 9);;
            dy_6663 = i64f(m::round(((sag_6661 + (m::sin((((S_6630.sg_.get() * 1.1) - ((i_2_9162 as f64) * 0.9)) - 1.0)) * (0.45 + (0.5 * wv_6637)))) + (st_6653 * g_6659))));
            tl_6664 = ((((if ((i32i(i_2_9162) & i32i(1)) != 0) { 1 } else { (if (i_2_9162 == 4) { 0 } else { (-1) }) }) as f64) * ((sag_6661 * 0.03) - (g_6659 * 0.05))) + (st_6653 * 0.03));
            self.f_bough_949(&self.g_BRN_5981.get(i_2_9162), dx_2_9168, dy_6663, &b1_6639, &b2_6640, &b3_6641, ld_6638);
            self.f_paintPad_923(&self.g_PADP_5989.get(i_2_9162), (p_6658[0] + (dx_2_9168 as f64)), (p_6658[1] + (dy_6663 as f64)), tl_6664, Dk_6644, Nt_6645, &hi_6642, &sn_6643, mth_6662, sl_6655, gx_6652, m::max((((wv_6637 * wv_6637) * 1.1) + (st_6653 * 0.3)), ge_6646), ((S_6630.sg_.get() * 3.0) + (i_2_9162 as f64)));
            S_6630.dro_.r().set(i_2_9162, [(p_6658[0] + (dx_2_9168 as f64)), (p_6658[1] + (dy_6663 as f64)), tl_6664]);;
            i_2_9162 = i_2_9162 + 1;
        }
    }

    fn f_face_934_0(&self, a_6450: &R<S21>, f_6451: f64, dt_6452: f64) -> bool {
        if same(a_6450.f_.get(), f_6451) {
            a_6450.tn_.set(0.0);;
            return true;
        }
        {  let t0 = a_6450.tn_.get(); let t1 = (t0 + (dt_6452 / 0.45)); a_6450.tn_.set(t1);  };
        if (a_6450.tn_.get() >= 1.0) {
            a_6450.f_.set(f_6451);;
            a_6450.tn_.set(0.0);;
            return true;
        }
        return false;
    }

    fn f_face_934_1(&self, a_6450: &R<S21>, f_6451: i64, dt_6452: f64) -> bool {
        if (a_6450.f_.get() == (f_6451 as f64)) {
            a_6450.tn_.set(0.0);;
            return true;
        }
        {  let t0 = a_6450.tn_.get(); let t1 = (t0 + (dt_6452 / 0.45)); a_6450.tn_.set(t1);  };
        if (a_6450.tn_.get() >= 1.0) {
            a_6450.f_.set((f_6451 as f64));;
            a_6450.tn_.set(0.0);;
            return true;
        }
        return false;
    }

    fn f_robinStep_958(&self, S_6739: &R<S6>, dt_6740: f64, m_6741: Sym) {
        let mut r_6742: R<S21> = <R<S21>>::u();
        let mut u_6743: f64 = f64::NAN;
        let mut want_6744: Sym = Sym(0);
        let mut a_6745: [f64; 2] = <[f64; 2]>::u();
        let mut b_6746: [f64; 2] = <[f64; 2]>::u();
        r_6742 = S_6739.r_.get();
        u_6743 = (S_6739.t_.get() % 34.0);
        {  let t0 = r_6742.tt_.get(); let t1 = (t0 + dt_6740); r_6742.tt_.set(t1);  };
        want_6744 = (if (m_6741 == Sym(112)) { Sym(136) } else { (if (m_6741 == Sym(120)) { (if (u_6743 < 12.0) { Sym(137) } else { (if (u_6743 < 21.0) { Sym(143) } else { (if (u_6743 < 28.0) { Sym(137) } else { Sym(136) }) }) }) } else { (if (m_6741 == Sym(100)) { (if (u_6743 < 26.0) { Sym(137) } else { Sym(136) }) } else { Sym(137) }) }) });;
        if ((want_6744 == Sym(136)) && (r_6742.at_.get() == Sym(143))) {
            want_6744 = Sym(137);;
        }
        if (r_6742.fly_.get() >= 0.0) {
            {  let t2 = r_6742.fly_.get(); let t3 = (t2 + (dt_6740 / r_6742.fd_.get())); r_6742.fly_.set(t3);  };
            if (r_6742.fly_.get() >= 1.0) {
                r_6742.fly_.set(-1.0);;
                r_6742.at_.set(r_6742.to_.get());;
                r_6742.tt_.set(0.0);;
                r_6742.x_.set((self.g_PER_6049.dg(r_6742.at_.get()))[0]);;
            }
            return;
        }
        if ((r_6742.at_.get() != want_6744) && (r_6742.tt_.get() > 0.8)) {
            if (((want_6744 == Sym(136)) && (r_6742.f_.get() > 0.0)) || ((want_6744 == Sym(143)) && (r_6742.f_.get() < 0.0))) {
                let _ = self.f_face_934_0(&r_6742, (-r_6742.f_.get()), dt_6740);
                return;
            }
            {  let t4 = r_6742.pre_.get(); let t5 = (t4 + dt_6740); r_6742.pre_.set(t5);  };
            if (r_6742.pre_.get() < 0.45) {
                return;
            }
            a_6745 = self.g_PER_6049.dg(r_6742.at_.get());
            b_6746 = self.g_PER_6049.dg(want_6744);
            r_6742.pre_.set(0.0);;
            r_6742.to_.set(want_6744);;
            r_6742.fly_.set(0.0);;
            r_6742.fd_.set(m::max(1.0, (m::hypot((a_6745[0] - b_6746[0]), (a_6745[1] - b_6746[1])) / 30.0)));;
            r_6742.tn_.set(0.0);;
            r_6742.f_.set(((if (b_6746[0] > a_6745[0]) { 1 } else { (-1) }) as f64));;
            return;
        }
        r_6742.pre_.set(0.0);;
        let _ = self.f_face_934_1(&r_6742, (if ((r_6742.at_.get() == Sym(143)) || ((r_6742.tt_.get() % 9.0) < 5.0)) { (-1) } else { 1 }), dt_6740);
    }

    fn f_bod_925_0(&self, k_6380: &R<S9>, rows_6381: &Arr<Sym>, pl_6382: &R<S16>, x_6383: f64, y_6384: f64, f_6385: f64) {
        let mut j_6386: i64 = 0;
        let mut i_6387: i64 = 0;
        let mut w_6388: i64 = 0;
        let mut r_6389: Sym = Sym(0);
        let mut ch_6390: Sym = Sym(0);
        let mut c_6391: Arr<f64> = <Arr<f64>>::u();
        let mut X_6392: i64 = 0;
        let mut nb_6393: i64 = 0;
        let mut o_6394: Sym = Sym(0);
        let mut x_2_9059: i64 = 0;
        let mut y_2_9060: i64 = 0;
        x_2_9059 = i64f(m::round(x_6383));;
        y_2_9060 = i64f(m::round(y_6384));;
        j_6386 = 0;;
        'l1: while (j_6386 < rows_6381.len()) {
            r_6389 = rows_6381.get(j_6386);;
            w_6388 = self.st.len(r_6389);;
            i_6387 = 0;;
            'l2: while (i_6387 < w_6388) {
                'c2: {
                    ch_6390 = self.st.char_at(r_6389, ((if (f_6385 < 0.0) { ((w_6388 - 1) - i_6387) } else { i_6387 }) as f64));;
                    if ((ch_6390 == Sym(48)) || !pl_6382.dg(ch_6390).some()) {
                        break 'c2;
                    }
                    c_6391 = pl_6382.dg(ch_6390);;
                    X_6392 = i_6387;;
                    if ((k_6380.rim_.get() > 0.05) && (ch_6390 != Sym(109))) {
                        nb_6393 = (i_6387 + (if (k_6380.rimS_.get() < 0.0) { (-1) } else { 1 }));
                        o_6394 = (if ((nb_6393 < 0) || (nb_6393 >= w_6388)) { Sym(48) } else { self.st.char_at(r_6389, ((if (f_6385 < 0.0) { ((w_6388 - 1) - nb_6393) } else { nb_6393 }) as f64)) });
                        if (o_6394 == Sym(48)) {
                            c_6391 = self.f_mix_615(&c_6391, &k_6380.sunC_.get(), k_6380.rim_.get());;
                        }
                    }
                    self.f_px_617_1((x_2_9059 + X_6392), (y_2_9060 + j_6386), &c_6391, f64::NAN);
                }
                i_6387 = i_6387 + 1;
            }
            j_6386 = j_6386 + 1;
        }
    }

    fn f_bod_925_1(&self, k_6380: &R<S9>, rows_6381: &Arr<Sym>, pl_6382: &R<S16>, x_6383: i64, y_6384: f64, f_6385: f64) {
        let mut j_6386: i64 = 0;
        let mut i_6387: i64 = 0;
        let mut w_6388: i64 = 0;
        let mut r_6389: Sym = Sym(0);
        let mut ch_6390: Sym = Sym(0);
        let mut c_6391: Arr<f64> = <Arr<f64>>::u();
        let mut X_6392: i64 = 0;
        let mut nb_6393: i64 = 0;
        let mut o_6394: Sym = Sym(0);
        let mut x_2_9059: i64 = 0;
        let mut y_2_9060: i64 = 0;
        x_2_9059 = x_6383;;
        y_2_9060 = i64f(m::round(y_6384));;
        j_6386 = 0;;
        'l1: while (j_6386 < rows_6381.len()) {
            r_6389 = rows_6381.get(j_6386);;
            w_6388 = self.st.len(r_6389);;
            i_6387 = 0;;
            'l2: while (i_6387 < w_6388) {
                'c2: {
                    ch_6390 = self.st.char_at(r_6389, ((if (f_6385 < 0.0) { ((w_6388 - 1) - i_6387) } else { i_6387 }) as f64));;
                    if ((ch_6390 == Sym(48)) || !pl_6382.dg(ch_6390).some()) {
                        break 'c2;
                    }
                    c_6391 = pl_6382.dg(ch_6390);;
                    X_6392 = i_6387;;
                    if ((k_6380.rim_.get() > 0.05) && (ch_6390 != Sym(109))) {
                        nb_6393 = (i_6387 + (if (k_6380.rimS_.get() < 0.0) { (-1) } else { 1 }));
                        o_6394 = (if ((nb_6393 < 0) || (nb_6393 >= w_6388)) { Sym(48) } else { self.st.char_at(r_6389, ((if (f_6385 < 0.0) { ((w_6388 - 1) - nb_6393) } else { nb_6393 }) as f64)) });
                        if (o_6394 == Sym(48)) {
                            c_6391 = self.f_mix_615(&c_6391, &k_6380.sunC_.get(), k_6380.rim_.get());;
                        }
                    }
                    self.f_px_617_1((x_2_9059 + X_6392), (y_2_9060 + j_6386), &c_6391, f64::NAN);
                }
                i_6387 = i_6387 + 1;
            }
            j_6386 = j_6386 + 1;
        }
    }

    fn f_px_617_5(&self, x_4161: i64, y_4162: f64, c_4163: &Arr<f64>, a_4164: f64) {
        let mut c_4163 = c_4163.clone();
        let mut a_4164 = a_4164;
        let mut x_2_8189: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8189 = ((i32i((x_4161 + 512)) | i32i(0)) - 512);;
        if (((x_2_8189 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8189 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_1((x_2_8189 as f64), ((x_2_8189 + 1) as f64), ((i32f((y_4162 + 512.0)) | i32i(0)) - 512), &c_4163, a_4164);
    }

    fn f_robin_959(&self, k_6747: &R<S9>, S_6748: &R<S6>, mode_6749: Sym) {
        let mut r_6750: R<S21> = <R<S21>>::u();
        let mut x_6751: f64 = f64::NAN;
        let mut y_6752: f64 = f64::NAN;
        let mut f_6753: f64 = f64::NAN;
        let mut i_6754: i64 = 0;
        let mut c_6755: R<S16> = <R<S16>>::u();
        let mut w_6756: i64 = 0;
        let mut a_6757: [f64; 2] = <[f64; 2]>::u();
        let mut b_6758: [f64; 2] = <[f64; 2]>::u();
        let mut e_6759: f64 = f64::NAN;
        let mut up_6760: bool = false;
        let mut dip_6761: bool = false;
        let mut rows_6762: Arr<Sym> = <Arr<Sym>>::u();
        let mut bb_6763: i64 = 0;
        let mut x_2_9224: i64 = 0;
        let mut x_3_9225: i64 = 0;
        let mut y_2_9226: i64 = 0;
        let mut y_3_9227: f64 = f64::NAN;
        r_6750 = S_6748.r_.get();
        f_6753 = (if (r_6750.tn_.get() > 0.7) { (-r_6750.f_.get()) } else { r_6750.f_.get() });
        c_6755 = k_6747.rob_.get();
        if ((r_6750.at_.get() == Sym(136)) && (r_6750.fly_.get() < 0.0)) {
            return;
        }
        if (r_6750.fly_.get() >= 0.0) {
            a_6757 = self.g_PER_6049.dg(r_6750.at_.get());
            b_6758 = self.g_PER_6049.dg(r_6750.to_.get());
            e_6759 = self.f_smooth01_150_0(r_6750.fly_.get(), 0, 1);
            up_6760 = (m::sin(((S_6748.t_.get() * 6.283185307179586) * 2.6)) > 0.0);
            x_6751 = self.f_lerp_3(a_6757[0], b_6758[0], e_6759);;
            y_6752 = (self.f_lerp_3(a_6757[1], b_6758[1], e_6759) - (m::sin((r_6750.fly_.get() * 3.141592653589793)) * ((if ((r_6750.at_.get() == Sym(136)) || (r_6750.to_.get() == Sym(136))) { (-7) } else { 2 }) as f64)));;
            self.f_bod_925_0(&k_6747, &self.g_ROB_6020.s_.get(), &c_6755, (x_6751 - 7.0), (y_6752 - 9.0), f_6753);
            x_2_9224 = (i64f(m::round(x_6751)) - (if (f_6753 > 0.0) { 0 } else { 1 }));;
            y_2_9226 = i64f(m::round(y_6752));;
            i_6754 = 0;;
            'l1: while (i_6754 < 5) {
                w_6756 = (5 - i_6754);;
                if up_6760 {
                    self.f_hl_619_2((((x_2_9224 as f64) - (f_6753 * (i_6754 as f64))) - ((if (f_6753 > 0.0) { (w_6756 - 1) } else { 0 }) as f64)), ((y_2_9226 - 6) - i_6754), w_6756, &(if (i_6754 < 2) { c_6755.d[0].get() } else { c_6755.d[1].get() }), f64::NAN);
                } else {
                    self.f_hl_619_2((((x_2_9224 as f64) - ((f_6753 * (i_6754 as f64)) * 0.6)) - ((if (f_6753 > 0.0) { (w_6756 - 1) } else { 0 }) as f64)), ((y_2_9226 - 4) + i_6754), w_6756, &(if (i_6754 < 2) { c_6755.d[0].get() } else { c_6755.d[1].get() }), f64::NAN);
                }
                i_6754 = i_6754 + 1;
            }
            return;
        }
        dip_6761 = (((r_6750.at_.get() == Sym(143)) && ((r_6750.tt_.get() % 3.0) > 1.6)) && ((r_6750.tt_.get() % 3.0) < 2.3));
        rows_6762 = (if ((r_6750.tn_.get() > 0.25) && (r_6750.tn_.get() <= 0.7)) { self.g_ROB_6020.f_.get() } else { (if (dip_6761 || (mode_6749 == Sym(104))) { self.g_ROB_6020.h_.get() } else { self.g_ROB_6020.s_.get() }) });
        bb_6763 = (if (r_6750.at_.get() == Sym(137)) { (if (S_6748.dro_.r().get(0)).some() { i64f(m::round(((S_6748.dro_.r().at(0)[1] - self.g_PDS_5980.at(0)[1]) * 0.5))) } else { 0 }) } else { 0 });
        x_3_9225 = i64f(m::round(r_6750.x_.get()));;
        y_3_9227 = (((self.g_PER_6049.dg(r_6750.at_.get()))[1] + (bb_6763 as f64)) + ((if (r_6750.pre_.get() > 0.15) { 1 } else { 0 }) as f64));;
        self.f_bod_925_1(&k_6747, &rows_6762, &c_6755, (x_3_9225 - (if (rows_6762.clone().same(&self.g_ROB_6020.f_.get())) { 5 } else { 7 })), (y_3_9227 - 9.0), f_6753);
        if (((((r_6750.at_.get() == Sym(137)) && (mode_6749 != Sym(104))) && ((r_6750.tt_.get() % 5.0) < 1.6)) && (rows_6762.clone().same(&self.g_ROB_6020.s_.get()))) && (((r_6750.tt_.get() * 3.0) % 1.0) > 0.5)) {
            self.f_px_617_4(((x_3_9225 as f64) + (6.0 * f_6753)), (y_3_9227 - 5.0), &c_6755.d[2].get(), f64::NAN);
        }
        self.f_px_617_5((x_3_9225 - 1), y_3_9227, &c_6755.d[2].get(), f64::NAN);
        self.f_px_617_5((x_3_9225 + 1), y_3_9227, &c_6755.d[2].get(), f64::NAN);
    }

    fn f_bowl_956(&self, k_6724: &R<S9>, S_6725: &R<S6>, V_6726: &R<S10>) {
        let mut a_6727: f64 = f64::NAN;
        let mut i_6728: i64 = 0;
        let mut u_6729: i64 = 0;
        let mut u_2_9215: f64 = f64::NAN;
        let mut u_4_9217: i64 = 0;
        let mut i_2_9218: i64 = 0;
        a_6727 = ((V_6726.d[13].get() + (V_6726.d[16].get() * 0.6)) + V_6726.d[17].get());
        if (a_6727 < 0.1) {
            u_6729 = i64f(m::round((2.0 * m::sin((S_6725.t_.get() * 0.6)))));;
            self.f_hl_619_0((116 + u_6729), 48, 3, &k_6724.w2_.get(), 0.45);
            return;
        }
        i_6728 = 0;;
        'l1: while (i_6728 < 3) {
            u_2_9215 = (((S_6725.t_.get() * 1.6) + ((i_6728 as f64) * 0.37)) % 1.0);;
            self.f_px_617_5((114 + (((i_6728 * 3) + (i64f(m::floor(((S_6725.t_.get() * 1.6) + ((i_6728 as f64) * 0.37)))) * 2)) % 9)), (47.0 - ((5.0 * u_2_9215) * (1.0 - u_2_9215))), &k_6724.w1_.get(), (a_6727 * (1.0 - (u_2_9215 * 0.6))));
            i_6728 = i_6728 + 1;
        }
        u_4_9217 = (i64f(m::round((S_6725.t_.get() * 5.0))) % 5);;
        self.f_hl_619_0((115 + u_4_9217), 48, 2, &k_6724.w1_.get(), (a_6727 * 0.8));
        if ((V_6726.d[13].get() > 0.8) || (V_6726.d[15].get() > 0.5)) {
            i_2_9218 = 47;;
            'l2: while (i_2_9218 < 57) {
                if ((((((i_2_9218 as f64) - (S_6725.t_.get() * 12.0)) % 7.0) + 7.0) % 7.0) < 3.0) {
                    self.f_px_617_1((if (i_2_9218 < 54) { 111 } else { 113 }), (i_2_9218 + 1), &k_6724.w1_.get(), 0.8);
                }
                i_2_9218 = i_2_9218 + 1;
            }
        }
    }

    fn f_bod_925_2(&self, k_6380: &R<S9>, rows_6381: &Arr<Sym>, pl_6382: &R<S20>, x_6383: f64, y_6384: f64, f_6385: i64) {
        let mut j_6386: i64 = 0;
        let mut i_6387: i64 = 0;
        let mut w_6388: i64 = 0;
        let mut r_6389: Sym = Sym(0);
        let mut ch_6390: Sym = Sym(0);
        let mut c_6391: Arr<f64> = <Arr<f64>>::u();
        let mut X_6392: i64 = 0;
        let mut nb_6393: i64 = 0;
        let mut o_6394: Sym = Sym(0);
        let mut x_2_9059: i64 = 0;
        let mut y_2_9060: i64 = 0;
        x_2_9059 = i64f(m::round(x_6383));;
        y_2_9060 = i64f(m::round(y_6384));;
        j_6386 = 0;;
        'l1: while (j_6386 < rows_6381.len()) {
            r_6389 = rows_6381.get(j_6386);;
            w_6388 = self.st.len(r_6389);;
            i_6387 = 0;;
            'l2: while (i_6387 < w_6388) {
                'c2: {
                    ch_6390 = self.st.char_at(r_6389, ((if (f_6385 < 0) { ((w_6388 - 1) - i_6387) } else { i_6387 }) as f64));;
                    if ((ch_6390 == Sym(48)) || !pl_6382.dg(ch_6390).some()) {
                        break 'c2;
                    }
                    c_6391 = pl_6382.dg(ch_6390);;
                    X_6392 = i_6387;;
                    if ((k_6380.rim_.get() > 0.05) && (ch_6390 != Sym(109))) {
                        nb_6393 = (i_6387 + (if (k_6380.rimS_.get() < 0.0) { (-1) } else { 1 }));
                        o_6394 = (if ((nb_6393 < 0) || (nb_6393 >= w_6388)) { Sym(48) } else { self.st.char_at(r_6389, ((if (f_6385 < 0) { ((w_6388 - 1) - nb_6393) } else { nb_6393 }) as f64)) });
                        if (o_6394 == Sym(48)) {
                            c_6391 = self.f_mix_615(&c_6391, &k_6380.sunC_.get(), k_6380.rim_.get());;
                        }
                    }
                    self.f_px_617_1((x_2_9059 + X_6392), (y_2_9060 + j_6386), &c_6391, f64::NAN);
                }
                i_6387 = i_6387 + 1;
            }
            j_6386 = j_6386 + 1;
        }
    }

    fn f_leaves_933(&self, k_6440: &R<S9>, S_6441: &R<S6>, V_6442: &R<S10>, L_6443: &Arr<R<S18>>, now_6444: i64) {
        let mut i_6445: i64 = 0;
        let mut p_6446: R<S18> = <R<S18>>::u();
        let mut y_6447: f64 = f64::NAN;
        let mut c_6448: R<S20> = <R<S20>>::u();
        let mut rows_6449: Arr<Sym> = <Arr<Sym>>::u();
        i_6445 = 0;;
        'l1: while (i_6445 < L_6443.len()) {
            'c1: {
                p_6446 = L_6443.get(i_6445);;
                if !tr(p_6446.on_.get()) {
                    {  let t0 = p_6446.w_.get(); let t1 = (t0 - k_6440.dt_.get()); p_6446.w_.set(t1);  };
                    if ((((now_6444 == 2) || (now_6444 == 11)) && (V_6442.d[0].get() > 0.5)) && (p_6446.w_.get() < 0.0)) {
                        p_6446.on_.set(1.0);;
                        p_6446.x_.set((((-8) - (i_6445 * 5)) as f64));;
                        p_6446.b_.set(0.0);;
                        {  let t2 = (20.0 + (9.0 * self.f_hsh_622_0((S_6441.t_.get() + (i_6445 as f64))))); p_6446.v_.set(t2); };
                        p_6446.h_.set(((if (i_6445 == 1) { 24 } else { (if (i_6445 == 3) { 29 } else { 45 }) }) as f64));;
                    }
                    break 'c1;
                }
                {  let t3 = p_6446.x_.get(); let t4 = (t3 + (((k_6440.dt_.get() * p_6446.v_.get()) * (0.35 + (0.9 * self.f_gust_932_1(&S_6441, p_6446.x_.get())))) * m::max(0.6, V_6442.d[0].get()))); p_6446.x_.set(t4);  };
                {  let t5 = p_6446.b_.get(); let t6 = (t5 + (k_6440.dt_.get() * 3.0)); p_6446.b_.set(t6);  };
                if (p_6446.x_.get() > 134.0) {
                    p_6446.on_.set(0.0);;
                    {  let t7 = (0.2 + (3.4 * self.f_hsh_622_0((((i_6445 * 3) as f64) + S_6441.t_.get())))); p_6446.w_.set(t7); };
                    break 'c1;
                }
                y_6447 = (p_6446.h_.get() - (m::abs(m::sin(p_6446.b_.get())) * ((if ((i32i(i_6445) & i32i(1)) != 0) { 4 } else { 3 }) as f64)));
                c_6448 = S_6441.lf_.r().get((i_6445 % 3));
                rows_6449 = self.g_LEAF_6017.get((i32i((i32f((p_6446.x_.get() / 5.0)) | i32i(0))) & i32i(3)));
                self.f_bod_925_2(&k_6440, &rows_6449, &c_6448, p_6446.x_.get(), (y_6447 - 3.0), 1);
            }
            i_6445 = i_6445 + 1;
        }
    }

    fn f_rnd_916(&self, S_6270: &R<S6>) -> f64 {
        S_6270.sd_.set(((i32f(((S_6270.sd_.get() * 1103515245.0) + 12345.0)) & i32i(2147483647)) as f64));;
        return (S_6270.sd_.get() / 2147483647.0);
    }

    fn f_rect_618_4(&self, x_4165: i64, y_4166: f64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8190: i64 = 0;
        let mut y_2_8191: i64 = 0;
        let mut w_2_8192: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8190 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_8191 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_8192 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_8190 as f64), ((x_2_8190 + w_2_8192) as f64), (y_2_8191 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_3(&self, x_4172: i64, y_4173: f64, w_4174: i64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_4(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_needles_951(&self, k_6665: &R<S9>, S_6666: &R<S6>, V_6667: &R<S10>) {
        let l_g_IDX_5963 = self.g_IDX_5963.sl();
        let mut i_6668: f64 = f64::NAN;
        let mut j_6669: i64 = 0;
        let mut p_6670: R<S19> = <R<S19>>::u();
        let mut q_6671: [f64; 5] = <[f64; 5]>::u();
        let mut x_6672: i64 = 0;
        let mut L_6673: Arr<R<S19>> = <Arr<R<S19>>>::u();
        let mut dt_6674: f64 = f64::NAN;
        let mut want_6675: f64 = f64::NAN;
        let mut i_3_9176: i64 = 0;
        let mut p_3_9179: R<S19> = <R<S19>>::u();
        let mut q_3_9181: i64 = 0;
        L_6673 = S_6666.nd_.get();
        dt_6674 = k_6665.dt_.get();
        want_6675 = ((0.5 + (9.0 * self.f_smooth01_150_2(V_6667.d[0].get(), 0.35, 1))) + (S_6666.gu_.get() * 16.0));
        if (V_6667.d[1].get() > 0.5) {
            want_6675 = 0.0;;
        }
        {  let t0 = S_6666.nw_.get(); let t1 = (t0 + (dt_6674 * want_6675)); S_6666.nw_.set(t1);  };
        'l1: while (S_6666.nw_.get() > 1.0) {
            {  let t2 = S_6666.nw_.get(); let t3 = (t2 - 1.0); S_6666.nw_.set(t3);  };
            i_6668 = (if (S_6666.gu_.get() > 0.05) { vg(&([0.0, 2.0, 4.0, 0.0]), (i32f((self.f_rnd_916(&S_6666) * 4.0)) | i32i(0))) } else { ((i32f((self.f_rnd_916(&S_6666) * 5.0)) | i32i(0)) as f64) });;
            j_6669 = 0;;
            'l2: while (j_6669 < L_6673.len()) {
                if !tr(L_6673.at(j_6669).on_.get()) {
                    p_6670 = L_6673.get(j_6669);;
                    q_6671 = self.g_PDS_5980.getf(i_6668);;
                    p_6670.on_.set(1.0);;
                    {  let t4 = (q_6671[0] + (((self.f_rnd_916(&S_6666) - 0.5) * q_6671[2]) * 1.7)); p_6670.x_.set(t4); };
                    p_6670.y_.set((q_6671[1] + 1.5));;
                    {  let t5 = (self.f_rnd_916(&S_6666) * 6.0); p_6670.s_.set(t5); };
                    {  let t6 = (10.0 + (self.f_rnd_916(&S_6666) * 7.0)); p_6670.v_.set(t6); };
                    p_6670.e_.set(0.0);;
                    break 'l2;
                }
                j_6669 = j_6669 + 1;
            }
        }
        i_3_9176 = 0;;
        'l3: while (i_3_9176 < L_6673.len()) {
            'c3: {
                p_3_9179 = L_6673.get(i_3_9176);;
                if !tr(p_3_9179.on_.get()) {
                    break 'c3;
                }
                if (p_3_9179.on_.get() == 1.0) {
                    {  let t7 = p_3_9179.y_.get(); let t8 = (t7 + ((p_3_9179.v_.get() * dt_6674) * (if (V_6667.d[0].get() > 0.5) { 0.7 } else { 1.0 }))); p_3_9179.y_.set(t8);  };
                    {  let t9 = p_3_9179.x_.get(); let t10 = (t9 + (dt_6674 * (((m::sin(((S_6666.t_.get() * 2.0) + p_3_9179.s_.get())) * 4.0) + ((46.0 * V_6667.d[0].get()) * V_6667.d[0].get())) + (S_6666.gu_.get() * 5.0)))); p_3_9179.x_.set(t10);  };
                    x_6672 = self.f_clamp_2_2(i64f(m::round(p_3_9179.x_.get())), 0, 127);;
                    q_3_9181 = l_g_IDX_5963.geti(((self.f_clamp_2_2(i64f(m::round(p_3_9179.y_.get())), 0, 63) * 128) + x_6672));;
                    if (p_3_9179.x_.get() > 130.0) {
                        p_3_9179.on_.set(0.0);;
                    } else {
                        if (((q_3_9181 as f64) == self.g_M_5961.pond_.get()) && (p_3_9179.y_.get() > (47.0 + (p_3_9179.s_.get() % 3.0)))) {
                            p_3_9179.on_.set(((if (V_6667.d[15].get() > 0.4) { 0 } else { 2 }) as f64));;
                            p_3_9179.y_.set((i64f(m::round(p_3_9179.y_.get())) as f64));;
                        } else {
                            if (p_3_9179.y_.get() > (self.g_SURF_5986.get(x_6672) + (p_3_9179.s_.get() % 2.0))) {
                                p_3_9179.on_.set(3.0);;
                                p_3_9179.y_.set((i64f(m::round(p_3_9179.y_.get())) as f64));;
                            }
                        }
                    }
                    self.f_hl_619_3(i64f(m::round(p_3_9179.x_.get())), p_3_9179.y_.get(), (if (V_6667.d[0].get() > 0.4) { 3 } else { 2 }), &k_6665.nd_.get(), f64::NAN);
                    if ((V_6667.d[0].get() < 0.4) && (m::sin(((S_6666.t_.get() * 3.0) + p_3_9179.s_.get())) > 0.0)) {
                        self.f_px_617_5((i64f(m::round(p_3_9179.x_.get())) + 2), (p_3_9179.y_.get() - 1.0), &k_6665.nd_.get(), f64::NAN);
                    }
                } else {
                    if (p_3_9179.on_.get() == 2.0) {
                        {  let t11 = p_3_9179.x_.get(); let t12 = (t11 + (dt_6674 * 1.6)); p_3_9179.x_.set(t12);  };
                        if ((p_3_9179.x_.get() > 58.0) || ((l_g_IDX_5963.geti((((i32f(p_3_9179.y_.get()) | i32i(0)) * 128) + (i32f((p_3_9179.x_.get() + 2.0)) | i32i(0)))) as f64) != self.g_M_5961.pond_.get())) {
                            p_3_9179.on_.set(0.0);;
                        }
                        self.f_hl_619_3(i64f(m::round(p_3_9179.x_.get())), (p_3_9179.y_.get() + ((if (m::sin((S_6666.t_.get() + p_3_9179.s_.get())) > 0.6) { 0 } else { 0 }) as f64)), 2, &k_6665.nd_.get(), f64::NAN);
                    } else {
                        {  let t13 = p_3_9179.e_.get(); let t14 = (t13 + dt_6674); p_3_9179.e_.set(t14);  };
                        if (p_3_9179.e_.get() > (1.0 + (p_3_9179.s_.get() * 0.7))) {
                            p_3_9179.on_.set(0.0);;
                        }
                        self.f_hl_619_3(i64f(m::round(p_3_9179.x_.get())), p_3_9179.y_.get(), 2, &k_6665.nd_.get(), f64::NAN);
                    }
                }
            }
            i_3_9176 = i_3_9176 + 1;
        }
    }

    fn f_drips_952(&self, k_6676: &R<S9>, S_6677: &R<S6>, V_6678: &R<S10>, w1_6679: &Arr<f64>) {
        let mut a_6680: f64 = f64::NAN;
        let mut i_6681: i64 = 0;
        let mut pi_6682: i64 = 0;
        let mut d_6683: [f64; 3] = <[f64; 3]>::u();
        let mut bx_6684: i64 = 0;
        let mut b_6685: f64 = f64::NAN;
        let mut u_6686: f64 = f64::NAN;
        let mut x_6687: f64 = f64::NAN;
        let mut y0_6688: f64 = f64::NAN;
        let mut r_6689: f64 = f64::NAN;
        let mut yy_6690: f64 = f64::NAN;
        let mut g_6691: f64 = f64::NAN;
        let mut i_2_9183: i64 = 0;
        let mut u_3_9189: f64 = f64::NAN;
        a_6680 = m::max(m::max(V_6678.d[13].get(), (V_6678.d[16].get() * 0.9)), ((V_6678.d[5].get() * 0.55) * ((if (V_6678.d[5].get() > 0.3) { 1 } else { 0 }) as f64)));
        if (a_6680 < 0.08) {
            return;
        }
        i_6681 = 0;;
        'l1: while (i_6681 < 18) {
            'c1: {
                if (self.f_hsh_622_0(((i_6681 as f64) * 7.7)) > (a_6680 * 1.1)) {
                    break 'c1;
                }
                pi_6682 = (i_6681 % 5);
                d_6683 = S_6677.dro_.r().get(pi_6682);
                bx_6684 = i64f(m::round((((self.f_hsh_622_0(((i_6681 as f64) * 3.3)) - 0.5) * self.g_PDS_5980.at(pi_6682)[2]) * 1.7)));
                b_6685 = self.g_PBOT_5991.at(pi_6682).get((bx_6684 as f64));
                if (b_6685.is_nan() || !d_6683.some()) {
                    break 'c1;
                }
                u_6686 = (((S_6677.t_.get() * (0.35 + (0.25 * self.f_hsh_622_1(i_6681)))) + self.f_hsh_622_1((i_6681 * 5))) % 1.0);
                x_6687 = (d_6683[0] + (bx_6684 as f64));
                y0_6688 = (((d_6683[1] + b_6685) + (i64f(m::round(((bx_6684 as f64) * d_6683[2]))) as f64)) + 1.0);
                if (u_6686 < 0.5) {
                    self.f_rect_618_1(x_6687, y0_6688, 1, (if (u_6686 < 0.25) { 1 } else { 2 }), &w1_6679, f64::NAN);
                } else {
                    r_6689 = ((u_6686 - 0.5) * 2.4);
                    yy_6690 = ((y0_6688 + 1.0) + ((34.0 * r_6689) * r_6689));
                    g_6691 = (self.g_SURF_5986.clone().get(self.f_clamp_2_2(i64f(m::round(x_6687)), 0, 127)) + ((if ((x_6687 > 33.0) && (x_6687 < 60.0)) { 2 } else { 0 }) as f64));
                    if (yy_6690 < g_6691) {
                        self.f_vl_620(x_6687, (yy_6690 - 1.0), 3, &w1_6679, f64::NAN);
                        if (V_6678.d[16].get() > 0.5) {
                            self.f_rect_618_1(x_6687, (yy_6690 - 1.0), 2, 3, &w1_6679, f64::NAN);
                        }
                    } else {
                        if (r_6689 < 1.1) {
                            self.f_px_617_4(((x_6687 - 1.0) - ((i32f((r_6689 * 2.0)) | i32i(0)) as f64)), (g_6691 - 1.0), &w1_6679, 0.7);
                            self.f_px_617_4(((x_6687 + 1.0) + ((i32f((r_6689 * 2.0)) | i32i(0)) as f64)), (g_6691 - 1.0), &w1_6679, 0.7);
                        }
                    }
                }
            }
            i_6681 = i_6681 + 1;
        }
        i_2_9183 = 0;;
        'l2: while (i_2_9183 < 3) {
            u_3_9189 = (((S_6677.t_.get() * (0.8 + (a_6680 * 0.5))) + ((i_2_9183 as f64) * 0.37)) % 1.0);;
            self.f_px_617_4(vg(&([91.0, 98.0, 106.0]), i_2_9183), (37.0 + ((u_3_9189 * u_3_9189) * 6.0)), &w1_6679, a_6680);
            i_2_9183 = i_2_9183 + 1;
        }
    }

    fn f_px_617_6(&self, x_4161: f64, y_4162: i64, c_4163: &Arr<f64>, a_4164: f64) {
        let mut c_4163 = c_4163.clone();
        let mut a_4164 = a_4164;
        let mut x_2_8189: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8189 = ((i32f((x_4161 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_8189 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8189 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_1((x_2_8189 as f64), ((x_2_8189 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), &c_4163, a_4164);
    }

    fn f_spill_953(&self, k_6692: &R<S9>, S_6693: &R<S6>, V_6694: &R<S10>, w1_6695: &Arr<f64>, wt_6696: &Arr<f64>) {
        let mut a_6697: f64 = f64::NAN;
        let mut i_6698: i64 = 0;
        let mut x_6699: f64 = f64::NAN;
        let mut y_6700: f64 = f64::NAN;
        let mut u_6701: f64 = f64::NAN;
        let mut n_6702: f64 = f64::NAN;
        let mut i_2_9195: i64 = 0;
        let mut y_3_9197: i64 = 0;
        let mut y_4_9198: f64 = f64::NAN;
        a_6697 = self.f_smooth01_150_2(V_6694.d[15].get(), 0.6, 1);
        if (a_6697 < 0.02) {
            return;
        }
        i_6698 = 18;;
        'l1: while (i_6698 < 108) {
            y_6700 = (m::sin((((i_6698 as f64) * 0.5) - (S_6693.t_.get() * 2.0))) + m::sin((((i_6698 as f64) * 0.23) + (S_6693.t_.get() * 1.3))));;
            if ((((i_6698 - 18) as f64) / 90.0) < (a_6697 * 1.2)) {
                self.f_px_617_1(i_6698, 51, &(if (y_6700 > 0.7) { w1_6695.clone() } else { wt_6696.clone() }), 0.9);
            }
            i_6698 = i_6698 + 1;
        }
        i_2_9195 = 0;;
        'l2: while (i_2_9195 < self.g_SPX_6039.len()) {
            'c2: {
                if (((i_2_9195 as f64) / (self.g_SPX_6039.len() as f64)) > a_6697) {
                    break 'c2;
                }
                x_6699 = self.g_SPX_6039.get(i_2_9195);;
                n_6702 = (5.0 + (3.0 * self.f_hsh_622_1(i_2_9195)));
                y_3_9197 = 51;;
                'l3: while (y_3_9197 < 60) {
                    u_6701 = ((((((y_3_9197 as f64) - (S_6693.t_.get() * 20.0)) - ((i_2_9195 * 5) as f64)) % n_6702) + n_6702) % n_6702);;
                    if (y_3_9197 < 53) {
                        self.f_px_617_6(x_6699, y_3_9197, &wt_6696, 0.9);
                    } else {
                        if (u_6701 < (n_6702 * 0.66)) {
                            self.f_px_617_6((x_6699 + ((if ((y_3_9197 > 56) && ((i_2_9195 % 3) == 0)) { 1 } else { 0 }) as f64)), y_3_9197, &(if (u_6701 < 1.4) { w1_6695.clone() } else { k_6692.w2_.get() }), 0.95);
                        }
                    }
                    y_3_9197 = y_3_9197 + 1;
                }
                y_4_9198 = (((S_6693.t_.get() * 2.6) + ((i_2_9195 as f64) * 0.37)) % 1.0);;
                self.f_px_617_4(((x_6699 - 1.0) - (y_4_9198 * 2.4)), (59.0 - (((2.4 * y_4_9198) * (1.0 - y_4_9198)) * 4.0)), &w1_6695, (1.0 - y_4_9198));
                self.f_px_617_4(((x_6699 + 1.0) + (y_4_9198 * 2.4)), (59.0 - (((2.0 * y_4_9198) * (1.0 - y_4_9198)) * 4.0)), &w1_6695, (1.0 - y_4_9198));
            }
            i_2_9195 = i_2_9195 + 1;
        }
    }

    fn f_icicle_927_0(&self, x_6399: i64, y_6400: i64, l_6401: i64, c1_6402: &Arr<f64>, c2_6403: &Arr<f64>) {
        self.f_rect_618_0(x_6399, y_6400, 2, 1.max((l_6401 - 2)), &c2_6403, f64::NAN);
        self.f_vl_620((x_6399 as f64), (y_6400 as f64), l_6401, &c1_6402, f64::NAN);
    }

    fn f_icicle_927_1(&self, x_6399: f64, y_6400: f64, l_6401: i64, c1_6402: &Arr<f64>, c2_6403: &Arr<f64>) {
        self.f_rect_618_1(x_6399, y_6400, 2, 1.max((l_6401 - 2)), &c2_6403, f64::NAN);
        self.f_vl_620(x_6399, y_6400, l_6401, &c1_6402, f64::NAN);
    }

    fn f_ice_954(&self, k_6703: &R<S9>, S_6704: &R<S6>, V_6705: &R<S10>, am_6706: &Arr<f64>) {
        let mut c1_6707: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6708: Arr<f64> = <Arr<f64>>::u();
        let mut i_6709: i64 = 0;
        let mut l_6710: i64 = 0;
        let mut pi_6711: i64 = 0;
        let mut d_6712: [f64; 3] = <[f64; 3]>::u();
        let mut bx_6713: i64 = 0;
        let mut b_6714: f64 = f64::NAN;
        let mut i_2_9202: i64 = 0;
        let mut i_3_9203: i64 = 0;
        let mut i_4_9204: i64 = 0;
        let mut l_3_9206: i64 = 0;
        let mut l_4_9207: i64 = 0;
        let mut l_5_9208: i64 = 0;
        if (V_6705.d[2].get() < 0.05) {
            return;
        }
        c1_6707 = self.f_mix_615(&am_6706, &Arr::of(vec![255.0, 255.0, 255.0]), 0.75);
        c2_6708 = self.f_mix_615(&am_6706, &Arr::of(vec![168.0, 220.0, 255.0]), 0.55);
        i_6709 = 0;;
        'l1: while (i_6709 < 9) {
            l_6710 = i64f(m::round(((1.6 + (3.0 * self.f_hsh_622_0(((i_6709 as f64) * 3.7)))) * V_6705.d[2].get())));;
            if (l_6710 > 0) {
                self.f_icicle_927_0((24 + i64f(m::round(((i_6709 as f64) * 9.4)))), 53, l_6710, &c1_6707, &c2_6708);
            }
            i_6709 = i_6709 + 1;
        }
        i_2_9202 = 0;;
        'l2: while (i_2_9202 < 5) {
            l_3_9206 = i64f(m::round(((1.4 + (2.6 * self.f_hsh_622_0(((i_2_9202 as f64) * 5.1)))) * V_6705.d[2].get())));;
            if (l_3_9206 > 0) {
                self.f_vl_620(vg(&([91.0, 93.0, 98.0, 103.0, 105.0]), i_2_9202), 37.0, l_3_9206, &c1_6707, f64::NAN);
            }
            i_2_9202 = i_2_9202 + 1;
        }
        i_3_9203 = 0;;
        'l3: while (i_3_9203 < 4) {
            l_4_9207 = i64f(m::round(((1.0 + (2.0 * self.f_hsh_622_0(((i_3_9203 as f64) * 6.3)))) * V_6705.d[2].get())));;
            if (l_4_9207 > 0) {
                self.f_vl_620(vg(&([43.0, 46.0, 50.0, 53.0]), i_3_9203), vg(&([47.0, 45.0, 45.0, 47.0]), i_3_9203), l_4_9207, &c1_6707, f64::NAN);
            }
            i_3_9203 = i_3_9203 + 1;
        }
        i_4_9204 = 0;;
        'l4: while (i_4_9204 < 14) {
            'c4: {
                pi_6711 = (i_4_9204 % 5);
                d_6712 = S_6704.dro_.r().get(pi_6711);
                bx_6713 = i64f(m::round(((((((i_4_9204 as f64) * 0.37) % 1.0) - 0.5) * self.g_PDS_5980.at(pi_6711)[2]) * 1.6)));
                b_6714 = self.g_PBOT_5991.at(pi_6711).get((bx_6713 as f64));
                if b_6714.is_nan() {
                    break 'c4;
                }
                l_5_9208 = i64f(m::round(((2.0 + (3.0 * self.f_hsh_622_0(((i_4_9204 as f64) * 9.1)))) * V_6705.d[2].get())));;
                if (l_5_9208 > 0) {
                    self.f_icicle_927_1((d_6712[0] + (bx_6713 as f64)), ((d_6712[1] + b_6714) + (i64f(m::round(((bx_6713 as f64) * d_6712[2]))) as f64)), l_5_9208, &c1_6707, &c2_6708);
                }
            }
            i_4_9204 = i_4_9204 + 1;
        }
    }

    fn f_landAt_901(&self, S_6183: &R<S6>, x_6184: f64) -> [f64; 2] {
        let mut r_6185: f64 = f64::NAN;
        let mut i_6186: i64 = 0;
        let mut p_6187: [f64; 5] = <[f64; 5]>::u();
        let mut t_6188: f64 = f64::NAN;
        let mut X_6189: i64 = 0;
        let mut t_3_8978: f64 = f64::NAN;
        r_6185 = self.f_rnd_916(&S_6183);
        X_6189 = i64f(m::round(x_6184));
        if (r_6185 < 0.55) {
            i_6186 = 4;;
            'l1: while (i_6186 >= 0) {
                p_6187 = self.g_PDS_5980.get(i_6186);;
                t_6188 = self.g_PTOP_5990.at(i_6186).get(((X_6189 as f64) - p_6187[0]));;
                if !t_6188.is_nan() {
                    return [((p_6187[1] + t_6188) + 1.0), (i_6186 as f64)];
                }
                i_6186 = i_6186 - 1;
            }
        }
        t_3_8978 = self.g_SURF_5986.clone().get(self.f_clamp_2_2(X_6189, 0, 127));;
        if (((X_6189 > 33) && (X_6189 < 60)) && (r_6185 < 0.9)) {
            return [(47.4 + (self.f_rnd_916(&S_6183) * 3.0)), 8.0];
        }
        return (if ((t_3_8978 > 56.0) || (r_6185 > 0.95)) { [(58.0 + (self.f_rnd_916(&S_6183) * 3.6)), 7.0] } else { [(t_3_8978 + (self.f_rnd_916(&S_6183) * (if ((X_6189 > 65) && (X_6189 < 90)) { 8.0 } else { 1.5 }))), 7.0] });
    }

    fn f_fallStep_917(&self, S_6271: &R<S6>, V_6272: &R<S10>, dt_6273: f64) {
        let mut n_6274: i64 = 0;
        let mut i_6275: i64 = 0;
        let mut P_6276: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut tot_6277: f64 = f64::NAN;
        let mut p_6278: R<S17> = <R<S17>>::u();
        let mut r_6279: f64 = f64::NAN;
        let mut ty_6280: i64 = 0;
        let mut sl0_6281: f64 = f64::NAN;
        let mut L_6282: [f64; 2] = <[f64; 2]>::u();
        n_6274 = 240;
        P_6276 = S_6271.P_.get();
        tot_6277 = m::min(1.0, (((V_6272.d[13].get() + V_6272.d[16].get()) + V_6272.d[18].get()) + (V_6272.d[17].get() * 0.36)));
        i_6275 = 0;;
        'l1: while (i_6275 < n_6274) {
            'c1: {
                p_6278 = P_6276.get(i_6275);
                if !p_6278.clone().some() {
                    p_6278 = { let t0 = i_6275; let t1 = R::new(S17 { on_: Cell::new(0.0), w_: Cell::new((self.f_rnd_916(&S_6271) * 1.2)), k_: Cell::new(f64::NAN), x_: Cell::new(f64::NAN), y_: Cell::new(f64::NAN), big_: Cell::new(f64::NAN), vy_: Cell::new(f64::NAN), s_: Cell::new(f64::NAN), b_: Cell::new(f64::NAN), sl_: Cell::new(f64::NAN), l_: Cell::new(f64::NAN), z_: Cell::new(f64::NAN), e_: Cell::new(f64::NAN) }); P_6276.set(t0, t1.clone()); t1 };;
                }
                if !tr(p_6278.on_.get()) {
                    {  let t2 = p_6278.w_.get(); let t3 = (t2 - dt_6273); p_6278.w_.set(t3);  };
                    if (p_6278.w_.get() > 0.0) {
                        break 'c1;
                    }
                    {  let t4 = (0.05 + ((self.f_rnd_916(&S_6271) * 0.25) * (1.0 - (0.8 * V_6272.d[15].get())))); p_6278.w_.set(t4); };
                    if ((self.f_rnd_916(&S_6271) > tot_6277) || (((i_6275 as f64) / (n_6274 as f64)) > (tot_6277 * (0.8 + (0.25 * V_6272.d[15].get()))))) {
                        break 'c1;
                    }
                    r_6279 = (self.f_rnd_916(&S_6271) * (((V_6272.d[13].get() + V_6272.d[16].get()) + V_6272.d[18].get()) + V_6272.d[17].get()));
                    ty_6280 = (if (r_6279 < V_6272.d[13].get()) { 0 } else { (if (r_6279 < (V_6272.d[13].get() + V_6272.d[17].get())) { 1 } else { (if (r_6279 < ((V_6272.d[13].get() + V_6272.d[17].get()) + V_6272.d[18].get())) { 2 } else { 3 }) }) });
                    p_6278.on_.set(1.0);;
                    p_6278.k_.set((ty_6280 as f64));;
                    {  let t5 = ((self.f_rnd_916(&S_6271) * 170.0) - (38.0 * m::max(0.2, V_6272.d[0].get()))); p_6278.x_.set(t5); };
                    {  let t6 = (-3.0 - (self.f_rnd_916(&S_6271) * 6.0)); p_6278.y_.set(t6); };
                    {  let t7 = ((if (self.f_rnd_916(&S_6271) < (if (ty_6280 == 0) { 0.4 } else { 0.55 })) { 1 } else { 0 }) as f64); p_6278.big_.set(t7); };
                    if (((ty_6280 == 0) && (V_6272.d[15].get() > 0.3)) && (self.f_rnd_916(&S_6271) < (V_6272.d[15].get() * 0.4))) {
                        p_6278.big_.set(2.0);;
                    }
                    {  let t8 = (if (ty_6280 == 0) { (72.0 + (p_6278.big_.get() * 14.0)) } else { (if (ty_6280 == 1) { 66.0 } else { (if (ty_6280 == 2) { (7.0 + (5.0 * self.f_rnd_916(&S_6271))) } else { (30.0 + (8.0 * self.f_rnd_916(&S_6271))) }) }) }); p_6278.vy_.set(t8); };
                    {  let t9 = (self.f_rnd_916(&S_6271) * 6.0); p_6278.s_.set(t9); };
                    p_6278.b_.set(0.0);;
                    sl0_6281 = (if (ty_6280 == 0) { (0.06 + (V_6272.d[0].get() * 0.55)) } else { (if (ty_6280 == 1) { 0.08 } else { (if (ty_6280 == 2) { ((0.3 * V_6272.d[0].get()) + 0.05) } else { 0.14 }) }) });
                    if ((ty_6280 == 0) && (V_6272.d[0].get() < 0.3)) {
                        sl0_6281 = 0.0;;
                    }
                    p_6278.sl_.set(sl0_6281);;
                    L_6282 = self.f_landAt_901(&S_6271, self.f_clamp_2_0((p_6278.x_.get() + (40.0 * sl0_6281)), 0, 127));
                    p_6278.l_.set(L_6282[0]);;
                    p_6278.z_.set(L_6282[1]);;
                }
                if (p_6278.on_.get() == 1.0) {
                    {  let t10 = p_6278.y_.get(); let t11 = (t10 + (p_6278.vy_.get() * dt_6273)); p_6278.y_.set(t11);  };
                    {  let t12 = p_6278.x_.get(); let t13 = (t12 + (((p_6278.vy_.get() * p_6278.sl_.get()) * dt_6273) + (if (p_6278.k_.get() == 2.0) { ((m::sin(((S_6271.t_.get() * 1.1) + p_6278.s_.get())) * dt_6273) * 3.0) } else { 0.0 }))); p_6278.x_.set(t13);  };
                    if (p_6278.k_.get() == 1.0) {
                        {  let t14 = p_6278.vy_.get(); let t15 = (t14 + (60.0 * dt_6273)); p_6278.vy_.set(t15);  };
                        if (p_6278.y_.get() >= p_6278.l_.get()) {
                            p_6278.y_.set(p_6278.l_.get());;
                            if (p_6278.b_.get() < 2.0) {
                                {  let t16 = p_6278.b_.get(); let n_ = t16 + 1.0; p_6278.b_.set(n_);  };
                                {  let t17 = ((-((26.0 - (p_6278.b_.get() * 8.0)))) * (0.7 + (0.5 * self.f_hsh_622_0((p_6278.s_.get() + p_6278.b_.get()))))); p_6278.vy_.set(t17); };
                                {  let t18 = ((self.f_hsh_622_0(((p_6278.s_.get() * 3.0) + p_6278.b_.get())) - 0.5) * (-1.1)); p_6278.sl_.set(t18); };
                                if ((p_6278.z_.get() < 7.0) && (p_6278.b_.get() > 1.0)) {
                                    p_6278.l_.set(((if ((p_6278.x_.get() > 35.0) && (p_6278.x_.get() < 119.0)) { 45 } else { 58 }) as f64));;
                                    p_6278.z_.set(7.0);;
                                }
                            } else {
                                p_6278.on_.set(0.0);;
                            }
                        }
                    } else {
                        if (p_6278.y_.get() >= p_6278.l_.get()) {
                            p_6278.y_.set(p_6278.l_.get());;
                            p_6278.on_.set(((if (p_6278.k_.get() == 2.0) { 0 } else { 2 }) as f64));;
                            p_6278.e_.set(0.0);;
                        }
                    }
                    if (((p_6278.x_.get() > 134.0) || (p_6278.x_.get() < -44.0)) || (p_6278.y_.get() > 64.0)) {
                        p_6278.on_.set(0.0);;
                    }
                } else {
                    if (p_6278.on_.get() == 2.0) {
                        {  let t19 = p_6278.e_.get(); let t20 = (t19 + (dt_6273 * (if tr(p_6278.k_.get()) { 3.0 } else { 4.2 }))); p_6278.e_.set(t20);  };
                        if (p_6278.e_.get() > 1.0) {
                            p_6278.on_.set(0.0);;
                        }
                    }
                }
            }
            i_6275 = i_6275 + 1;
        }
    }

    fn f_piles_955(&self, k_6715: &R<S9>, S_6716: &R<S6>, V_6717: &R<S10>, w1_6718: &Arr<f64>, wt_6719: &Arr<f64>) {
        let l_g_IDX_5963 = self.g_IDX_5963.sl();
        let mut c_6720: Arr<f64> = <Arr<f64>>::u();
        let mut i_6721: i64 = 0;
        let mut p_6722: [f64; 3] = <[f64; 3]>::u();
        let mut m_6723: i64 = 0;
        if (V_6717.d[11].get() < 0.08) {
            return;
        }
        c_6720 = self.f_mix_615(&w1_6718, &wt_6719, 0.4);
        i_6721 = 0;
        'l1: while (i_6721 < self.g_PIL_6042.len()) {
            'c1: {
                p_6722 = self.g_PIL_6042.get(i_6721);
                m_6723 = l_g_IDX_5963.getif(((p_6722[1] * 128.0) + p_6722[0]));
                if (p_6722[2] > V_6717.d[11].get()) {
                    break 'l1;
                }
                if (((((m_6723 as f64) == self.g_M_5961.pond_.get()) || ((m_6723 as f64) == self.g_M_5961.bark_.get())) || ((m_6723 as f64) == self.g_M_5961.glz_.get())) || ((m_6723 as f64) == self.g_M_5961.run_.get())) {
                    break 'c1;
                }
                self.f_rect_618_1(p_6722[0], (p_6722[1] - 1.0), 2, 2, &w1_6718, f64::NAN);
                self.f_px_617_4((p_6722[0] + 1.0), p_6722[1], &c_6720, f64::NAN);
            }
            i_6721 = i_6721 + 1;
        }
    }

    fn f_span_616_2(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: &Arr<f64>, a_4155: i64) {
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

    fn f_rect_618_5(&self, x_4165: f64, y_4166: f64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: i64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8190: i64 = 0;
        let mut y_2_8191: i64 = 0;
        let mut w_2_8192: i64 = 0;
        if false {
            a_4170 = 1;;
        }
        if !(a_4170 > 0) {
            return;
        }
        x_2_8190 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8191 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_8192 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_8190 as f64), ((x_2_8190 + w_2_8192) as f64), (y_2_8191 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_rect_618_6(&self, x_4165: f64, y_4166: f64, w_4167: f64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8190: i64 = 0;
        let mut y_2_8191: i64 = 0;
        let mut w_2_8192: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8190 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8191 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_8192 = i64f(m::ceil(w_4167));;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_8190 as f64), ((x_2_8190 + w_2_8192) as f64), (y_2_8191 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_4(&self, x_4172: f64, y_4173: f64, w_4174: f64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_6(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_drawFall_918(&self, S_6283: &R<S6>, V_6284: &R<S10>, c1_6285: &Arr<f64>, c2_6286: &Arr<f64>) {
        let mut i_6287: i64 = 0;
        let mut p_6288: R<S17> = <R<S17>>::u();
        let mut x_6289: f64 = f64::NAN;
        let mut y_6290: f64 = f64::NAN;
        let mut j_6291: i64 = 0;
        let mut l_6292: i64 = 0;
        let mut xb_6293: i64 = 0;
        let mut yb_6294: i64 = 0;
        let mut sq_6295: f64 = f64::NAN;
        let mut q_6296: f64 = f64::NAN;
        i_6287 = 0;
        'l1: while (i_6287 < S_6283.P_.r().len()) {
            'c1: {
                p_6288 = S_6283.P_.r().get(i_6287);
                x_6289 = p_6288.x_.get();
                y_6290 = p_6288.y_.get();
                if !tr(p_6288.on_.get()) {
                    break 'c1;
                }
                if (p_6288.on_.get() == 1.0) {
                    if (p_6288.k_.get() == 0.0) {
                        l_6292 = (if (p_6288.big_.get() > 1.0) { 10 } else { (if tr(p_6288.big_.get()) { 6 } else { 4 }) });
                        xb_6293 = i64f(m::round(x_6289));
                        yb_6294 = i64f(m::round(y_6290));
                        sq_6295 = (if (p_6288.sl_.get() < 0.25) { 0.0 } else { (if (p_6288.sl_.get() < 0.75) { 0.5 } else { 1.0 }) });
                        j_6291 = 0;;
                        'l2: while (j_6291 < l_6292) {
                            self.f_rect_618_0((xb_6293 - i64f(m::floor(((j_6291 as f64) * sq_6295)))), (yb_6294 - j_6291), 1, 1, &(if (tr(p_6288.big_.get()) && (j_6291 < (l_6292 - 2))) { c1_6285.clone() } else { c2_6286.clone() }), (if (p_6288.big_.get() > 1.0) { 1.0 } else { (if tr(p_6288.big_.get()) { 0.9 } else { 0.7 }) }));
                            j_6291 = j_6291 + 1;
                        }
                    } else {
                        if (p_6288.k_.get() == 1.0) {
                            self.f_rect_618_5(x_6289, (y_6290 - 1.0), 2, 2, &c1_6285, 1);
                            if tr(p_6288.big_.get()) {
                                self.f_px_617_4((x_6289 + 2.0), (y_6290 - 1.0), &c1_6285, f64::NAN);
                                self.f_px_617_4(x_6289, (y_6290 - 2.0), &c1_6285, f64::NAN);
                                self.f_px_617_4((x_6289 + 1.0), (y_6290 - 2.0), &c1_6285, f64::NAN);
                                self.f_px_617_4((x_6289 + 2.0), y_6290, &c2_6286, f64::NAN);
                            }
                        } else {
                            if (p_6288.k_.get() == 2.0) {
                                if tr(p_6288.big_.get()) {
                                    self.f_rect_618_5(x_6289, (y_6290 - 1.0), 2, 2, &c1_6285, 1);
                                } else {
                                    self.f_px_617_4(x_6289, y_6290, &c1_6285, 0.95);
                                }
                            } else {
                                self.f_rect_618_1(x_6289, (y_6290 - 1.0), 1, 2, &c2_6286, 0.9);
                                if tr(p_6288.big_.get()) {
                                    self.f_rect_618_1(x_6289, (y_6290 - 1.0), 2, 2, &c2_6286, 0.9);
                                }
                            }
                        }
                    }
                } else {
                    q_6296 = p_6288.e_.get();
                    if (p_6288.z_.get() == 8.0) {
                        self.f_hl_619_4(((x_6289 - 1.0) - (q_6296 * 2.4)), y_6290, (3.0 + (q_6296 * 4.0)), &c1_6285, (0.7 * (1.0 - q_6296)));
                    } else {
                        self.f_px_617_4(((x_6289 - 1.0) - (q_6296 * 2.0)), (((y_6290 - 1.0) - (q_6296 * 2.0)) + ((q_6296 * q_6296) * 2.0)), &c1_6285, (0.9 * (1.0 - q_6296)));
                        self.f_px_617_4(((x_6289 + 1.0) + (q_6296 * 2.0)), (((y_6290 - 1.0) - (q_6296 * 1.6)) + ((q_6296 * q_6296) * 2.0)), &c1_6285, (0.9 * (1.0 - q_6296)));
                    }
                }
            }
            i_6287 = i_6287 + 1;
        }
    }

    fn f_lampLight_924(&self, S_6368: &R<S6>, cx_6369: f64, cy_6370: f64, r_6371: f64, a_6372: f64, col_6373: [f64; 3]) {
        let l_g_IDX_5963 = self.g_IDX_5963.sl();
        let mut F_6374: Ta<u8> = <Ta<u8>>::u();
        let mut x_6375: i64 = 0;
        let mut y_6376: i64 = 0;
        let mut i_6377: i64 = 0;
        let mut d_6378: f64 = f64::NAN;
        let mut r2_6379: f64 = f64::NAN;
        if (a_6372 < 0.02) {
            return;
        }
        F_6374 = self.g_fb_5.clone();
        r2_6379 = (r_6371 * r_6371);
        y_6376 = 0.max(i64f(m::floor((cy_6370 - r_6371))));;
        'l1: while ((y_6376 as f64) <= m::min(((64 - 1) as f64), (cy_6370 + r_6371))) {
            x_6375 = 0.max(i64f(m::floor((cx_6369 - r_6371))));;
            'l2: while ((x_6375 as f64) <= m::min(((128 - 1) as f64), (cx_6369 + r_6371))) {
                'c2: {
                    d_6378 = (1.0 - (((((x_6375 as f64) - cx_6369) * ((x_6375 as f64) - cx_6369)) + ((((y_6376 as f64) - cy_6370) * ((y_6376 as f64) - cy_6370)) * 1.5)) / r2_6379));;
                    if (d_6378 <= 0.0) {
                        break 'c2;
                    }
                    i_6377 = (((y_6376 * 128) + x_6375) * 3);;
                    if !(l_g_IDX_5963.geti(((y_6376 * 128) + x_6375)) != 0) {
                        d_6378 = (d_6378 * 0.35);;
                    }
                    d_6378 = (d_6378 * (d_6378 * a_6372));;
                    F_6374.set(i_6377, m::min(255.0, ((F_6374.geti(i_6377) as f64) + (((((F_6374.geti(i_6377) as f64) * 0.7) + 34.0) * d_6378) * col_6373[0]))));;
                    F_6374.set((i_6377 + 1), m::min(255.0, ((F_6374.geti((i_6377 + 1)) as f64) + (((((F_6374.geti((i_6377 + 1)) as f64) * 0.7) + 34.0) * d_6378) * col_6373[1]))));;
                    F_6374.set((i_6377 + 2), m::min(255.0, ((F_6374.geti((i_6377 + 2)) as f64) + (((((F_6374.geti((i_6377 + 2)) as f64) * 0.7) + 34.0) * d_6378) * col_6373[2]))));;
                }
                x_6375 = x_6375 + 1;
            }
            y_6376 = y_6376 + 1;
        }
    }

    fn f_anon_960(&self, c_6764: &R<S7>, o_6765: &R<S0>) {
        let l_g_SKR_6001 = self.g_SKR_6001.sl();
        let mut k_6766: R<S9> = <R<S9>>::u();
        let mut S_6767: R<S6> = <R<S6>>::u();
        let mut dt_6768: f64 = f64::NAN;
        let mut i_6769: i64 = 0;
        let mut j_6770: f64 = f64::NAN;
        let mut y_6771: i64 = 0;
        let mut q_6772: f64 = f64::NAN;
        let mut a_6773: Arr<f64> = <Arr<f64>>::u();
        let mut b_6774: i64 = 0;
        let mut p_6775: Arr<f64> = <Arr<f64>>::u();
        let mut now_6776: i64 = 0;
        let mut ph_6777: i64 = 0;
        let mut fresh_6778: bool = false;
        let mut bm_6779: Sym = Sym(0);
        let mut V_6780: R<S10> = <R<S10>>::u();
        let mut LVL_6781: i64 = 0;
        let mut n_6782: Sym = Sym(0);
        let mut r_6783: R<S11> = <R<S11>>::u();
        let mut tg_6784: f64 = f64::NAN;
        let mut T0_6785: [f64; 3] = <[f64; 3]>::u();
        let mut q1_6786: f64 = f64::NAN;
        let mut w_6787: Ta<f64> = <Ta<f64>>::u();
        let mut dk_6788: f64 = f64::NAN;
        let mut nt_6789: f64 = f64::NAN;
        let mut dy_6790: f64 = f64::NAN;
        let mut s1_6792: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6793: Arr<f64> = <Arr<f64>>::u();
        let mut s3_6794: Arr<f64> = <Arr<f64>>::u();
        let mut am_6795: Arr<f64> = <Arr<f64>>::u();
        let mut su_6796: Arr<f64> = <Arr<f64>>::u();
        let mut fl_6797: f64 = f64::NAN;
        let mut sf_6798: R<S12> = <R<S12>>::u();
        let mut wh_6800: Arr<f64> = <Arr<f64>>::u();
        let mut dkc_6801: i64 = 0;
        let mut cw1_6802: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6803: Arr<f64> = <Arr<f64>>::u();
        let mut wl_6804: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9229: i64 = 0;
        let mut i_4_9231: i64 = 0;
        let mut i_5_9232: i64 = 0;
        let mut i_6_9233: i64 = 0;
        let mut i_7_9234: i64 = 0;
        let mut i_8_9235: i64 = 0;
        let mut fl_2_9240: f64 = f64::NAN;
        let mut q_3_9242: f64 = f64::NAN;
        let mut q_4_9243: Sym = Sym(0);
        let mut p_3_9248: [f64; 4] = <[f64; 4]>::u();
        k_6766 = self.f_wk_88(&c_6764, &o_6765);
        S_6767 = c_6764.st_.r().bons_.get();
        dt_6768 = k_6766.dt_.get();
        now_6776 = { let x_ = o_6765.page_.get(); self.g_PG_5948.index_by(|y| *y == x_) };
        ph_6777 = (if (o_6765.tod_.get() == Sym(134)) { 1 } else { (if (o_6765.tod_.get() == Sym(135)) { 2 } else { 0 }) });
        fresh_6778 = !S_6767.clone().some();
        if (now_6776 < 0) {
            now_6776 = (if k_6766.storm_.get() { 11 } else { (if k_6766.snow_.get() { 9 } else { (if k_6766.rain_.get() { 5 } else { (if (o_6765.wind_.get() >= 18.0) { 2 } else { (if k_6766.cloudy_.get() { 3 } else { 0 }) }) }) }) });;
        }
        bm_6779 = self.g_BIRD_6050.at(now_6776).get(ph_6777);
        if !S_6767.clone().some() {
            S_6767 = { let t0 = c_6764.st_.get(); let t1 = R::new(S6 { sd_: Cell::new(4711.0), t_: Cell::new(0.0), w_: JC::new(Ta::<f64>::new(12.0)), w1_: JC::new(Ta::<f64>::new(12.0)), ev_: Cell::new(((ph_6777 as f64) + 1e-9)), r0_: JC::new(<NMap<R<S11>>>::of()), V_: JC::new(R::new(S10 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() })), P_: JC::new(Arr::<R<S17>>::of(vec![])), gt_: Cell::new(1.0), fx_: Cell::new(40.0), lights_: JC::new(Arr::<[f64; 4]>::of(vec![])), now_: Cell::new((now_6776 as f64)), sn_: Cell::new(30.0), wet_: Cell::new(0.0), rb_: Cell::new(-1.0), fz_: Cell::new(3.0), bn_: Cell::new(0.0), dro_: JC::new(Arr::<[f64; 3]>::of(vec![])), lv_: JC::new(Arr::<R<S18>>::of(vec![])), nd_: JC::new(Arr::<R<S19>>::of(vec![])), nw_: Cell::new(0.0), lo_: Cell::new(0.0), sg_: Cell::new(0.0), orb_: Cell::new((vg(&self.g_ORBV_5958.at(now_6776), ph_6777) + 1e-9)), lm_: Cell::new((vg(&self.g_LMP_5959.at(now_6776), ph_6777) + 1e-9)), dp_: Cell::new(0.0), sh_: Cell::new(3.0), ge_: Cell::new(99.0), gn_: Cell::new(7.0), gu_: Cell::new(0.0), lf_: JC::new(<Arr<R<S20>>>::u()), r_: JC::new(R::new(S21 { at_: Cell::new((if (bm_6779 == Sym(112)) { Sym(136) } else { Sym(137) })), to_: Cell::new(Sym(137)), x_: Cell::new(((if (bm_6779 == Sym(112)) { (-14) } else { 66 }) as f64)), f_: Cell::new(-1.0), tn_: Cell::new(0.0), fly_: Cell::new(-1.0), fd_: Cell::new(1.0), tt_: Cell::new(0.0), pre_: Cell::new(0.0) })), sfr_: JC::new(<R<S12>>::u()), px0_: Cell::new(f64::NAN) }); t0.bons_.set(t1.clone()); t1 };;
            { let t5 = S_6767.w_.get(); let t6 = now_6776; let t7 = { let t2 = S_6767.w1_.get(); let t3 = now_6776; let t4 = 1; t2.seti(t3, t4); t4 }; t5.seti(t6, t7); };
            self.g_LK_5957.clone().for_each(|b0_: Sym, b1_: i64| { let mut q_6806: Sym = b0_;         S_6767.r0_.r().set((q_6806.0 as f64), R::new(S11 { v_: Cell::new(self.g_LV_5955.dg(q_6806).get(now_6776)), h_: Cell::new(0.0), d_: Cell::new((self.g_LV_5955.dg(q_6806).get(now_6776) + 1e-9)), g_: Cell::new(self.g_LV_5955.dg(q_6806).get(now_6776)) }));;
 });
            i_6769 = 0;;
            'l1: while (i_6769 < 34) {
                let _ = S_6767.nd_.r().push(R::new(S19 { on_: Cell::new(0.0), x_: Cell::new(1e-9), y_: Cell::new(1e-9), s_: Cell::new(1e-9), v_: Cell::new(1e-9), e_: Cell::new(1e-9) }));
                i_6769 = i_6769 + 1;
            }
            i_2_9229 = 0;;
            'l2: while (i_2_9229 < 7) {
                let _ = S_6767.lv_.r().push(R::new(S18 { on_: Cell::new(((if ((now_6776 == 2) || (now_6776 == 11)) { 1 } else { 0 }) as f64)), x_: Cell::new(((10 + (i_2_9229 * 19)) as f64)), b_: Cell::new((i_2_9229 as f64)), w_: Cell::new(0.0), v_: Cell::new(((22 + (i_2_9229 * 2)) as f64)), h_: Cell::new(((if (i_2_9229 == 1) { 36 } else { (if (i_2_9229 == 3) { 33 } else { (if ((i32i(i_2_9229) & i32i(1)) != 0) { 60 } else { 47 }) }) }) as f64)) }));
                i_2_9229 = i_2_9229 + 1;
            }
        }
        {  let t8 = S_6767.t_.get(); let t9 = (t8 + dt_6768); S_6767.t_.set(t9);  };
        S_6767.lights_.set(Arr::<[f64; 4]>::of(vec![]));;
        if ((now_6776 as f64) != S_6767.now_.get()) {
            if ((S_6767.wet_.get() > 6.0) && ((now_6776 == 0) || (now_6776 == 1))) {
                S_6767.rb_.set(0.0);;
            }
            S_6767.now_.set((now_6776 as f64));;
            S_6767.sn_.set(0.0);;
        }
        {  let t10 = S_6767.sn_.get(); let t11 = (t10 + dt_6768); S_6767.sn_.set(t11);  };
        S_6767.wet_.set((if ((now_6776 >= 5) && (now_6776 <= 8)) { (S_6767.wet_.get() + dt_6768) } else { (if ((now_6776 == 0) || (now_6776 == 1)) { 0.0 } else { m::max(0.0, (S_6767.wet_.get() - dt_6768)) }) }));;
        V_6780 = S_6767.V_.get();
        LVL_6781 = self.g_LK_5957.len();
        i_4_9231 = 0;;
        'l3: while (i_4_9231 < LVL_6781) {
            n_6782 = self.g_LK_5957.get(i_4_9231);;
            r_6783 = S_6767.r0_.r().get((n_6782.0 as f64));;
            tg_6784 = self.g_LV_5955.dg(n_6782).get(now_6776);;
            T0_6785 = self.g_LT_5956.dg(n_6782);;
            if (m::abs((tg_6784 - r_6783.v_.get())) > 0.001) {
                {  let t12 = r_6783.h_.get(); let t13 = (t12 + dt_6768); r_6783.h_.set(t13);  };
                if (r_6783.h_.get() > (if (tg_6784 > r_6783.v_.get()) { T0_6785[0] } else { (T0_6785[0] * 0.35) })) {
                    r_6783.v_.set((if (tg_6784 > r_6783.v_.get()) { m::min(tg_6784, (r_6783.v_.get() + (dt_6768 / T0_6785[1]))) } else { m::max(tg_6784, (r_6783.v_.get() - (dt_6768 / T0_6785[2]))) }));;
                }
            } else {
                r_6783.h_.set(0.0);;
            }
            if !same(r_6783.g_.get(), tg_6784) {
                r_6783.g_.set(tg_6784);;
                r_6783.h_.set(0.0);;
            }
            {  let t14 = r_6783.d_.get(); let t15 = (t14 + ((r_6783.v_.get() - r_6783.d_.get()) * (1.0 - m::exp(((-dt_6768) * 1.6))))); r_6783.d_.set(t15);  };
            V_6780.ds(n_6782, r_6783.d_.get());;
            i_4_9231 = i_4_9231 + 1;
        }
        q1_6786 = (1.0 - m::exp(((-dt_6768) * 0.45)));
        w_6787 = S_6767.w_.get();
        i_5_9232 = 0;;
        'l4: while (i_5_9232 < 12) {
            { let t16 = S_6767.w1_.get(); let t17 = i_5_9232; let t18 = t16.get(t17); let t19 = (t18 + ((((if (i_5_9232 == now_6776) { 1 } else { 0 }) as f64) - S_6767.w1_.r().get(i_5_9232)) * q1_6786)); t16.set(t17, t19);  };
            { let t20 = i_5_9232; let t21 = w_6787.get(t20); let t22 = (t21 + ((S_6767.w1_.r().get(i_5_9232) - w_6787.get(i_5_9232)) * q1_6786)); w_6787.set(t20, t22);  };
            i_5_9232 = i_5_9232 + 1;
        }
        S_6767.ev_.set((if (S_6767.ev_.get() < (ph_6777 as f64)) { m::min((ph_6777 as f64), (S_6767.ev_.get() + (dt_6768 / 9.0))) } else { m::max((ph_6777 as f64), (S_6767.ev_.get() - (dt_6768 / 9.0))) }));;
        dk_6788 = (self.f_smooth01_150_0(S_6767.ev_.get(), 0, 1) - self.f_smooth01_150_0(S_6767.ev_.get(), 1, 2));
        nt_6789 = self.f_smooth01_150_0(S_6767.ev_.get(), 1, 2);
        dy_6790 = ((1.0 - dk_6788) - nt_6789);
        {  let t23 = S_6767.orb_.get(); let t24 = (t23 + ((vg(&self.g_ORBV_5958.at(now_6776), ph_6777) - S_6767.orb_.get()) * (1.0 - m::exp(((-dt_6768) * 0.5))))); S_6767.orb_.set(t24);  };
        {  let t25 = S_6767.lm_.get(); let t26 = (t25 + ((vg(&self.g_LMP_5959.at(now_6776), ph_6777) - S_6767.lm_.get()) * (1.0 - m::exp(((-dt_6768) * 0.5))))); S_6767.lm_.set(t26);  };
        {  let t27 = S_6767.gt_.get(); let t28 = (t27 + dt_6768); S_6767.gt_.set(t28);  };
        S_6767.fx_.set(((S_6767.fx_.get() + (dt_6768 * 3.2)) % 256.0));;
        {  let t29 = S_6767.sg_.get(); let t30 = (t29 + (dt_6768 * (0.8 + (1.5 * V_6780.d[0].get())))); S_6767.sg_.set(t30);  };
        {  let t31 = S_6767.gn_.get(); let t32 = (t31 - dt_6768); S_6767.gn_.set(t32);  };
        if (S_6767.gn_.get() < 0.0) {
            S_6767.gn_.set(19.0);;
            if (((V_6780.d[0].get() < 0.4) && (V_6780.d[1].get() < 0.2)) && (V_6780.d[2].get() < 0.3)) {
                S_6767.ge_.set(0.0);;
            }
        }
        {  let t33 = S_6767.ge_.get(); let t34 = (t33 + dt_6768); S_6767.ge_.set(t34);  };
        S_6767.gu_.set((if (S_6767.ge_.get() < 3.6) { m::sq(m::sin(((S_6767.ge_.get() / 3.6) * 3.141592653589793))) } else { 0.0 }));;
        s1_6792 = self.f_T_962(&self.g_T1_5950, &w_6787, dy_6790, dk_6788, nt_6789);
        s2_6793 = self.f_T_962(&self.g_T2_5951, &w_6787, dy_6790, dk_6788, nt_6789);
        s3_6794 = self.f_T_962(&self.g_T3_5952, &w_6787, dy_6790, dk_6788, nt_6789);
        am_6795 = self.f_T_962(&self.g_AMB_5953, &w_6787, dy_6790, dk_6788, nt_6789);
        su_6796 = self.f_T_962(&self.g_SUN_5954, &w_6787, dy_6790, dk_6788, nt_6789);
        {  let t35 = S_6767.fz_.get(); let t36 = (t35 + dt_6768); S_6767.fz_.set(t36);  };
        if ((((now_6776 == 10) && (V_6780.d[3].get() > 0.8)) || ((now_6776 == 11) && (V_6780.d[4].get() > 0.8))) && (S_6767.fz_.get() > (if (now_6776 == 10) { 6.5 } else { 8.0 }))) {
            S_6767.fz_.set(0.0);;
            {  let t37 = S_6767.bn_.get(); let n_ = t37 + 1.0; S_6767.bn_.set(n_);  };
        }
        fl_6797 = (if (S_6767.fz_.get() < 3.0) { (self.f_smooth01_150_1(S_6767.fz_.get(), 0, 0.35) * (if (S_6767.fz_.get() < 0.35) { 1.0 } else { m::exp(((-(S_6767.fz_.get() - 0.35)) * 1.7)) })) } else { 0.0 });
        sf_6798 = { let t38 = S_6767.sfr_.get(); if t38.some() { t38 } else { {  let t39 = self.f_make_595(&R::new(S24 { id_: Cell::new(Sym(138)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(38.0), top_: Cell::new(1.0), base_: Cell::new(27.0), ground_: Cell::new(36.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(67)), free_: Cell::new([8.0, 58.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(139)) })); S_6767.sfr_.set(t39.clone()); t39 } } };
        let _ = self.f_step_599(&sf_6798, V_6780.d[3].get(), S_6767.t_.get());
        if (now_6776 == 10) {
            fl_2_9240 = sf_6798.flash_.get();;
        } else {
            fl_2_9240 = m::max(fl_6797, sf_6798.flash_.get());;
        }
        if (fl_2_9240 > 0.01) {
            am_6795 = self.f_mix_615(&am_6795, &Arr::<f64>::of(vec![226.0, 214.0, 255.0]), (fl_2_9240 * 0.3));;
        }
        self.g_FLA_5999.set((if (now_6776 == 10) { fl_2_9240 } else { (fl_2_9240 * 0.5) }));;
        k_6766.dark_.set((nt_6789 + (dk_6788 * 0.5)));;
        {  let t40 = self.f_mix_615(&su_6796, &Arr::of(vec![255.0, 255.0, 255.0]), 0.15); k_6766.sunC_.set(t40); };
        {  let t41 = self.f_clamp_2_1((((dk_6788 * 1.1) + (nt_6789 * 0.85)) * (if (((su_6796.get(0) + su_6796.get(1)) + su_6796.get(2)) > 330.0) { 0.75 } else { 0.3 })), 0, 0.8); k_6766.rim_.set(t41); };
        k_6766.rimS_.set(((if ((dk_6788 > nt_6789) || ((fl_2_9240 > 0.1) && (now_6776 == 10))) { (-1) } else { 1 }) as f64));;
        if (fl_2_9240 > 0.05) {
            k_6766.rim_.set(m::max(k_6766.rim_.get(), (fl_2_9240 * 0.8)));;
            {  let t42 = self.f_mix_615(&k_6766.sunC_.get(), &Arr::of(vec![255.0, 244.0, 255.0]), fl_2_9240); k_6766.sunC_.set(t42); };
        }
        self.f_ramps_940(&self.g_MT_5960, &am_6795, &su_6796, &s3_6794, &V_6780, &S_6767);
        y_6771 = 0;;
        'l5: while (y_6771 < 47) {
            q_6772 = ((y_6771 as f64) / 38.0);;
            a_6773 = (if (q_6772 < 0.5) { self.f_mix_615(&s1_6792, &s2_6793, (q_6772 * 2.0)) } else { self.f_mix_615(&s2_6793, &s3_6794, m::min(1.0, ((q_6772 * 2.0) - 1.0))) });;
            i_6_9233 = 0;;
            'l6: while (i_6_9233 < 16) {
                b_6774 = (((y_6771 * 16) + i_6_9233) * 3);;
                j_6770 = (((i_6_9233 - 8) as f64) / 8.0);;
                p_6775 = (if (j_6770 > 0.0) { self.f_mix_615(&a_6773, &s3_6794, (j_6770 * 0.5)) } else { self.f_mix_615(&a_6773, &s1_6792, ((-j_6770) * 0.45)) });;
                l_g_SKR_6001.set(b_6774, p_6775.get(0));;
                l_g_SKR_6001.set((b_6774 + 1), p_6775.get(1));;
                l_g_SKR_6001.set((b_6774 + 2), p_6775.get(2));;
                i_6_9233 = i_6_9233 + 1;
            }
            y_6771 = y_6771 + 1;
        }
        k_6766.t_.set(S_6767.t_.get());;
        self.f_paintSky_920(self.f_clamp_2_0((V_6780.d[7].get() + 0.12), 0, 1));
        self.f_stars_928(&k_6766, &S_6767, (nt_6789 * (1.0 - self.f_clamp_2_0(((((V_6780.d[7].get() + V_6780.d[6].get()) + V_6780.d[4].get()) + (V_6780.d[3].get() * 0.4)) + (V_6780.d[8].get() * 0.4)), 0, 1))));
        self.f_orbs_937(&S_6767, &su_6796);
        wh_6800 = self.f_mix_615(&self.f_mix_615(&Arr::of(vec![255.0, 255.0, 255.0]), &su_6796, (0.25 + (0.5 * dk_6788))), &am_6795, (nt_6789 * 0.45));
        dkc_6801 = i64f(m::round((((dk_6788 * 0.9) + (nt_6789 * 0.5)) * 256.0)));
        {  let t43 = S_6767.lo_.get(); let t44 = (t43 + dt_6768); S_6767.lo_.set(t44);  };
        self.f_clouds_935(&S_6767, &V_6780, 963, &s1_6792, &s2_6793, &s3_6794, &wh_6800, &am_6795, &su_6796, dkc_6801, dk_6788, nt_6789, fl_2_9240);
        if (S_6767.rb_.get() >= 0.0) {
            {  let t45 = S_6767.rb_.get(); let t46 = (t45 + dt_6768); S_6767.rb_.set(t46);  };
            if (now_6776 > 1) {
                S_6767.rb_.set(m::max(S_6767.rb_.get(), 86.0));;
            }
            q_3_9242 = ((self.f_smooth01_150_0(S_6767.rb_.get(), 6, 13) * (1.0 - self.f_smooth01_150_0(S_6767.rb_.get(), 84, 94))) * dy_6790);;
            if (S_6767.rb_.get() > 95.0) {
                S_6767.rb_.set(-1.0);;
            } else {
                if (q_3_9242 > 0.01) {
                    self.f_bow_939((q_3_9242 * 0.6));
                }
            }
        }
        self.f_paintMap_919(&S_6767, i64f(m::round((dk_6788 * 256.0))), i64f(m::round((nt_6789 * 256.0))), m::max(V_6780.d[1].get(), (V_6780.d[11].get() * 0.27)), V_6780.d[12].get());
        self.f_dapple_941(&S_6767, (((((w_6787.get(0) + (w_6787.get(1) * 0.8)) + w_6787.get(2)) + (w_6787.get(10) * 0.4)) + (w_6787.get(7) * 0.5)) * ((dy_6790 + (dk_6788 * 0.7)) + (nt_6789 * 0.5))), &su_6796);
        cw1_6802 = self.f_mix_615(&am_6795, &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        wt_6803 = self.f_mulc_926(&Arr::<f64>::of(vec![120.0, 190.0, 232.0]), &am_6795, &su_6796, 0.35);
        wl_6804 = self.f_mix_615(&wt_6803, &s3_6794, 0.55);
        k_6766.w1_.set(cw1_6802.clone());;
        {  let t47 = self.f_mix_615(&cw1_6802, &wt_6803, 0.45); k_6766.w2_.set(t47); };
        k_6766.wt_.set(wt_6803.clone());;
        {  let t48 = self.f_MU_965(&Arr::of(vec![168.0, 104.0, 88.0]), &am_6795, &su_6796); k_6766.wd_.set(t48); };
        {  let t49 = self.f_MU_965(&Arr::of(vec![200.0, 208.0, 232.0]), &am_6795, &su_6796); k_6766.stC_.set(t49); };
        {  let t50 = self.f_MU_965(&Arr::of(vec![56.0, 160.0, 112.0]), &am_6795, &su_6796); k_6766.nd_.set(t50); };
        {  let t51 = self.f_MU_965(&Arr::of(vec![220.0, 236.0, 144.0]), &am_6795, &su_6796); k_6766.bam_.set(t51); };
        {  let t52 = self.f_MU_965(&Arr::of(vec![164.0, 196.0, 104.0]), &am_6795, &su_6796); k_6766.bamM_.set(t52); };
        {  let t53 = self.f_MU_965(&Arr::of(vec![104.0, 140.0, 80.0]), &am_6795, &su_6796); k_6766.bamD_.set(t53); };
        k_6766.rob_.set(R::new(S16 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() }));;
        let t54 = self.g_ROB_6020.p_.get();
        'l7: for k_ in t54.ord.keys(&[Sym(102), Sym(101), Sym(113), Sym(121), Sym(109), Sym(100)]) {
            let on_ = match k_ { _ => t54.dg(k_).some() };
            if !on_ { continue; }
            q_4_9243 = k_;
                { let t55 = k_6766.rob_.get(); let t56 = q_4_9243; let t57 = self.f_mulc_926(&self.g_ROB_6020.p_.r().dg(q_4_9243), &am_6795, &su_6796, 0.42); t55.ds(t56, t57); };
        }
        {  let t58 = Arr::<R<S20>>::of(vec![{ let t59: Arr<f64> = self.f_MU_965(&Arr::of(vec![255.0, 144.0, 56.0]), &am_6795, &su_6796); let t60: Arr<f64> = self.f_MU_965(&Arr::of(vec![224.0, 80.0, 64.0]), &am_6795, &su_6796); R::new(S20 { d: [JC::new(t59), JC::new(t60)], x: Default::default() }) }, { let t61: Arr<f64> = self.f_MU_965(&Arr::of(vec![255.0, 208.0, 64.0]), &am_6795, &su_6796); let t62: Arr<f64> = self.f_MU_965(&Arr::of(vec![240.0, 160.0, 64.0]), &am_6795, &su_6796); R::new(S20 { d: [JC::new(t61), JC::new(t62)], x: Default::default() }) }, { let t63: Arr<f64> = self.f_MU_965(&Arr::of(vec![240.0, 88.0, 72.0]), &am_6795, &su_6796); let t64: Arr<f64> = self.f_MU_965(&Arr::of(vec![192.0, 56.0, 88.0]), &am_6795, &su_6796); R::new(S20 { d: [JC::new(t63), JC::new(t64)], x: Default::default() }) }]); S_6767.lf_.set(t58); };
        if (V_6780.d[6].get() > 0.02) {
            self.f_paintFog_922(&S_6767, (V_6780.d[6].get() * 1.4), &self.f_mix_615(&s3_6794, &s2_6793, 0.3));
        }
        if (V_6780.d[9].get() > 0.02) {
            self.f_patchSun_931(&S_6767, (V_6780.d[9].get() * (((dy_6790 * 0.34) + (dk_6788 * 0.3)) + (nt_6789 * 0.26))), (66.0 + (46.0 * m::sin((S_6767.t_.get() * 0.3)))));
        }
        self.f_wisp_947(&S_6767, &V_6780, 8, 39, &self.f_mix_615(&s3_6794, &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), self.f_clamp_2_1((((S_6767.lm_.get() * 0.7) + (V_6780.d[1].get() * 0.4)) + 0.25), 0, 0.9), 2, 13, 0.12);
        self.f_lamps_948(&k_6766, &S_6767, &V_6780, &am_6795, &su_6796, nt_6789);
        self.f_pond_942(&k_6766, &S_6767, &V_6780, &wt_6803, &wl_6804, &cw1_6802);
        self.f_flood_945(&k_6766, &S_6767, &V_6780, &wt_6803, &wl_6804, &cw1_6802);
        self.f_falls_944(&k_6766, &S_6767, &V_6780, self.f_gust_932_0(&S_6767, 62));
        self.f_tipper_946(&k_6766, &S_6767, &V_6780);
        self.f_lowMist_957(&S_6767, (V_6780.d[6].get() + ((0.3 * w_6787.get(3)) * nt_6789)), &self.f_mix_615(&s3_6794, &Arr::of(vec![255.0, 255.0, 255.0]), 0.15));
        self.f_tree_950(&k_6766, &S_6767, &V_6780, &am_6795, &su_6796, dk_6788, nt_6789);
        self.f_robinStep_958(&S_6767, dt_6768, bm_6779);
        self.f_robin_959(&k_6766, &S_6767, bm_6779);
        self.f_bowl_956(&k_6766, &S_6767, &V_6780);
        self.f_wisp_947(&S_6767, &V_6780, 118, 46, &self.f_mix_615(&s3_6794, &Arr::of(vec![255.0, 255.0, 255.0]), 0.75), ((0.8 * (1.0 - (0.5 * V_6780.d[13].get()))) * (1.0 - (0.6 * V_6780.d[15].get()))), 3, 17, 0.17);
        self.f_leaves_933(&k_6766, &S_6767, &V_6780, &S_6767.lv_.get(), now_6776);
        self.f_needles_951(&k_6766, &S_6767, &V_6780);
        self.f_drips_952(&k_6766, &S_6767, &V_6780, &cw1_6802);
        self.f_spill_953(&k_6766, &S_6767, &V_6780, &cw1_6802, &wt_6803);
        self.f_ice_954(&k_6766, &S_6767, &V_6780, &am_6795);
        if fresh_6778 {
            i_7_9234 = 0;;
            'l8: while (i_7_9234 < 90) {
                self.f_fallStep_917(&S_6767, &V_6780, 0.05);
                i_7_9234 = i_7_9234 + 1;
            }
        }
        self.f_fallStep_917(&S_6767, &V_6780, dt_6768);
        self.f_piles_955(&k_6766, &S_6767, &V_6780, &cw1_6802, &wt_6803);
        self.f_drawFall_918(&S_6767, &V_6780, &cw1_6802, &k_6766.w2_.get());
        i_8_9235 = 0;;
        'l9: while (i_8_9235 < S_6767.lights_.r().len()) {
            p_3_9248 = S_6767.lights_.r().get(i_8_9235);;
            self.f_lampLight_924(&S_6767, p_3_9248[0], p_3_9248[1], p_3_9248[2], p_3_9248[3], [1.0, 0.66, 0.26]);
            i_8_9235 = i_8_9235 + 1;
        }
    }

    fn f___frame_968(&self, op_6822: f64, t_6823: f64, dt_6824: f64, tod_6825: Sym, wx_6826: Sym, wind_6827: f64, page_6828: Sym, haze_6829: f64, lights_6830: bool, k_6831: f64, tt_6832: f64, p_6833: f64) {
        let mut o_6834: R<S0> = <R<S0>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_967();
        }
        if (op_6822 == 9.0) {
            self.f_anon_611();
            self.g___c_311.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), bons_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_6834 = R::new(S0 { tod_: Cell::new(tod_6825), wx_: Cell::new(wx_6826), wind_: Cell::new(wind_6827), haze_: Cell::new(haze_6829), lights_: Cell::new(lights_6830), future_: Cell::new(wx_6826), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6828) });
        self.g___c_311.t_.set(t_6823);;
        self.g___c_311.dt_.set(dt_6824);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_960(&self.g___c_311, &o_6834);
        self.f_noClip_19();
    }

    fn f_fbm_878(&self, x_6071: f64, y_6072: f64) -> f64 {
        return (((self.f_nz_877(x_6071, y_6072) * 0.55) + (self.f_nz_877(((x_6071 * 2.1) + 5.0), ((y_6072 * 2.1) + 1.0)) * 0.3)) + (self.f_nz_877(((x_6071 * 4.3) + 9.0), ((y_6072 * 4.3) + 3.0)) * 0.15));
    }

    fn f_anon_883(&self) {
        let l_g_SKF_5968 = self.g_SKF_5968.sl();
        self.g_y_6093.set(0);;
        'l1: while (self.g_y_6093.get() < 64) {
            self.g_x_6092.set(0);;
            'l2: while (self.g_x_6092.get() < 128) {
                { let t0 = ((self.g_y_6093.get() * 128) + self.g_x_6092.get()); let t1 = (self.f_fbm_878(((((self.g_x_6092.get() as f64) * 0.022) + 3.0) + ((self.g_y_6093.get() as f64) * 0.03)), (((self.g_y_6093.get() as f64) * 0.19) + 1.0)) + (0.25 * (self.f_nz_877(((self.g_x_6092.get() as f64) * 0.05), (((self.g_y_6093.get() as f64) * 0.5) + 7.0)) - 0.5))); l_g_SKF_5968.set(t0, t1); };
                self.g_x_6092.set(self.g_x_6092.get() + 1);
            }
            self.g_y_6093.set(self.g_y_6093.get() + 1);
        }
    }

    fn call0(&self, f_: u16) {
        match f_ {
            883 => { self.f_anon_883(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_884(&self) {
        let l_g_FOGF_5969 = self.g_FOGF_5969.sl();
        let mut q_6136: f64 = f64::NAN;
        self.g_y_6093.set(0);;
        'l1: while (self.g_y_6093.get() < 64) {
            self.g_x_6092.set(0);;
            'l2: while (self.g_x_6092.get() < (128 * 2)) {
                q_6136 = ((self.g_x_6092.get() as f64) / ((128 * 2) as f64));
                { let t0 = (((self.g_y_6093.get() * 128) * 2) + self.g_x_6092.get()); let t1 = self.f_lerp_3(self.f_fbm_878(((self.g_x_6092.get() as f64) * 0.028), (((self.g_y_6093.get() as f64) * 0.12) + 20.0)), self.f_fbm_878((((self.g_x_6092.get() - (128 * 2)) as f64) * 0.028), (((self.g_y_6093.get() as f64) * 0.12) + 20.0)), self.f_smooth01_150_2(q_6136, 0.7, 1)); l_g_FOGF_5969.set(t0, t1); };
                self.g_x_6092.set(self.g_x_6092.get() + 1);
            }
            self.g_y_6093.set(self.g_y_6093.get() + 1);
        }
    }

    fn call1(&self, f_: u16) {
        match f_ {
            884 => { self.f_anon_884(); },
            _ => undef_fn(f_),
        }
    }

    fn f_cr_963(&self, lo_6814: &Arr<f64>, md_6815: &Arr<f64>, hi_6816: &Arr<f64>) -> Arr<f64> {
        let mut r_6817: Arr<f64> = <Arr<f64>>::u();
        let mut i_6818: i64 = 0;
        r_6817 = Arr::<f64>::of(vec![]);
        i_6818 = 0;;
        'l1: while (i_6818 < 16) {
            ((if (i_6818 < 8) { self.f_mix_615(&lo_6814, &md_6815, ((i_6818 as f64) / 7.5)) } else { self.f_mix_615(&md_6815, &hi_6816, (((i_6818 - 8) as f64) / 7.0)) })).for_each(|b0_: f64, b1_: i64| { let mut q__6819: f64 = b0_;         let _ = r_6817.push(q__6819);
 });
            i_6818 = i_6818 + 1;
        }
        return r_6817.clone();
    }

    fn call2(&self, f_: u16, a0_: &Arr<f64>, a1_: &Arr<f64>, a2_: &Arr<f64>) -> Arr<f64> {
        match f_ {
            963 => self.f_cr_963(a0_, a1_, a2_),
            _ => undef_fn(f_),
        }
    }
}
