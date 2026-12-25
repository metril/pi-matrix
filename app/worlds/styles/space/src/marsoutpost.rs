// Converted from the JS world "marsoutpost" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("marsoutpost.bin");
static BLOBS: [&[u8]; 3] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("supply", 1200.0, 9.0).night().ok(|q| q.clear),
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
    d_: JC<R<S8>>,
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
    ev_: JC<R<S4>>,
    wk_: JC<R<S5>>,
    sp_marso_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), sp_marso_: Ld::ld(r) } } }
pub struct S4 {
    act_: JC<R<S1>>,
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
    sc_: Cell<f64>,
    r_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    dw_: JC<Ta<f64>>,
    pc_: JC<Arr<Arr<f64>>>,
    ice_: JC<Arr<Arr<f64>>>,
    rcol_: JC<Arr<Arr<f64>>>,
    sl_: JC<Ta<f32>>,
    wt_: JC<Ta<f32>>,
    dl_: JC<Ta<f32>>,
    trk_: JC<Ta<f32>>,
    ac_: JC<Ta<f64>>,
    P_: JC<Arr<R<S15>>>,
    sd_: Cell<f64>,
    el_: Cell<f64>,
    clk_: Cell<f64>,
    cx_: Cell<f64>,
    sx_: Cell<f64>,
    rip_: Cell<f64>,
    gl_: Cell<f64>,
    gk_: Cell<f64>,
    lamp_: Cell<f64>,
    cov_: Cell<f64>,
    damp_: Cell<f64>,
    heap_: Cell<f64>,
    bank_: Cell<f64>,
    dust_: Cell<f64>,
    near_: Cell<f64>,
    cut_: Cell<f64>,
    cutx_: Cell<f64>,
    airy_: Cell<f64>,
    heave_: Cell<f64>,
    lum_: Cell<f64>,
    wp_: Cell<f64>,
    wf_: Cell<f64>,
    wW_: Cell<f64>,
    v_: JC<R<S16>>,
    R_: JC<R<S17>>,
    H_: JC<R<S18>>,
    star_: JC<Arr<R<S19>>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { sc_: Ld::ld(r), r_: Ld::ld(r), w_: Ld::ld(r), dw_: Ld::ld(r), pc_: Ld::ld(r), ice_: Ld::ld(r), rcol_: Ld::ld(r), sl_: Ld::ld(r), wt_: Ld::ld(r), dl_: Ld::ld(r), trk_: Ld::ld(r), ac_: Ld::ld(r), P_: Ld::ld(r), sd_: Ld::ld(r), el_: Ld::ld(r), clk_: Ld::ld(r), cx_: Ld::ld(r), sx_: Ld::ld(r), rip_: Ld::ld(r), gl_: Ld::ld(r), gk_: Ld::ld(r), lamp_: Ld::ld(r), cov_: Ld::ld(r), damp_: Ld::ld(r), heap_: Ld::ld(r), bank_: Ld::ld(r), dust_: Ld::ld(r), near_: Ld::ld(r), cut_: Ld::ld(r), cutx_: Ld::ld(r), airy_: Ld::ld(r), heave_: Ld::ld(r), lum_: Ld::ld(r), wp_: Ld::ld(r), wf_: Ld::ld(r), wW_: Ld::ld(r), v_: Ld::ld(r), R_: Ld::ld(r), H_: Ld::ld(r), star_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S23>>,
}
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S8 {
    id_: Cell<Sym>,
    start_: Cell<u16>,
    draw_: Cell<u16>,
    end_: Cell<u16>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { id_: Ld::ld(r), start_: Ld::ld(r), draw_: Ld::ld(r), end_: Ld::ld(r) } } }
pub struct S9 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S10 {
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
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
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
static K_S12: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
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
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S14: [Sym; 12] = [Sym(136), Sym(158), Sym(159), Sym(137), Sym(160), Sym(133), Sym(161), Sym(162), Sym(163), Sym(135), Sym(164), Sym(134)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 158 => Some(1), 159 => Some(2), 137 => Some(3), 160 => Some(4), 133 => Some(5), 161 => Some(6), 162 => Some(7), 163 => Some(8), 135 => Some(9), 164 => Some(10), 134 => Some(11), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> f64 { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    k_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    p_: Cell<f64>,
    b_: Cell<f64>,
    g_: Cell<f64>,
    u_: Cell<f64>,
    l_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { k_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), p_: Ld::ld(r), b_: Ld::ld(r), g_: Ld::ld(r), u_: Ld::ld(r), l_: Ld::ld(r) } } }
pub struct S16 {
    ctr_: Cell<f64>,
    haz_: Cell<f64>,
    ovc_: Cell<f64>,
    sun_: Cell<f64>,
    sta_: Cell<f64>,
    str_: Cell<f64>,
    stm_: Cell<f64>,
    halo_: Cell<f64>,
    wind_: Cell<f64>,
    w0_: Cell<f64>,
    w2_: Cell<f64>,
    w11_: Cell<f64>,
    hzr_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { ctr_: Ld::ld(r), haz_: Ld::ld(r), ovc_: Ld::ld(r), sun_: Ld::ld(r), sta_: Ld::ld(r), str_: Ld::ld(r), stm_: Ld::ld(r), halo_: Ld::ld(r), wind_: Ld::ld(r), w0_: Ld::ld(r), w2_: Ld::ld(r), w11_: Ld::ld(r), hzr_: Ld::ld(r) } } }
pub struct S17 {
    x_: Cell<f64>,
    v_: Cell<f64>,
    w_: Cell<f64>,
    n_: Cell<f64>,
    u_: Cell<f64>,
    key_: Cell<f64>,
    hd_: Cell<f64>,
    hp_: Cell<f64>,
    fold_: Cell<f64>,
    hx_: Cell<f64>,
    hy_: Cell<f64>,
    bite_: Cell<f64>,
    slip_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { x_: Ld::ld(r), v_: Ld::ld(r), w_: Ld::ld(r), n_: Ld::ld(r), u_: Ld::ld(r), key_: Ld::ld(r), hd_: Ld::ld(r), hp_: Ld::ld(r), fold_: Ld::ld(r), hx_: Ld::ld(r), hy_: Ld::ld(r), bite_: Ld::ld(r), slip_: Ld::ld(r) } } }
pub struct S18 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    at_: Cell<f64>,
    go_: Cell<f64>,
    u_: Cell<f64>,
    wait_: Cell<f64>,
    spin_: Cell<f64>,
    air_: Cell<f64>,
    ph_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { x_: Ld::ld(r), y_: Ld::ld(r), at_: Ld::ld(r), go_: Ld::ld(r), u_: Ld::ld(r), wait_: Ld::ld(r), spin_: Ld::ld(r), air_: Ld::ld(r), ph_: Ld::ld(r) } } }
pub struct S19 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    b_: Cell<f64>,
    p_: Cell<f64>,
    big_: Cell<bool>,
    c_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x_: Ld::ld(r), y_: Ld::ld(r), b_: Ld::ld(r), p_: Ld::ld(r), big_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S20 {
    _0_: Cell<Sym>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S21 {
    /// d u n
    d: [JC<Arr<R<S20>>>; 3],
    x: Extra<Arr<R<S20>>>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 3] = [Sym(102), Sym(119), Sym(112)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 102 => Some(0), 119 => Some(1), 112 => Some(2), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> Arr<R<S20>> { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<R<S20>>) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
    /// d u n
    d: [JC<Arr<f64>>; 3],
    x: Extra<Arr<f64>>,
    w_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r) } } }
static K_S22: [Sym; 3] = [Sym(102), Sym(119), Sym(112)];
#[inline] fn K_S22_(k: Sym) -> Option<usize> { match k.0 { 102 => Some(0), 119 => Some(1), 112 => Some(2), _ => None } }
impl S22 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S22_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S22_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S23 {
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S9>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S12>,
    g_SKY_KEYS_85: Arr<R<S13>>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S7>,
    g___skip_310: Cell<bool>,
    g___dur_311: Cell<f64>,
    g___evd_312: Arr<R<S8>>,
    g_IX_6134: R<S14>,
    g_PAL_6135: Arr<Arr<Arr<[f64; 3]>>>,
    g_CTR_6136: Arr<f64>,
    g_HAZ_6137: Arr<f64>,
    g_OVC_6138: Arr<f64>,
    g_SUN_6139: Arr<f64>,
    g_STA_6140: Arr<f64>,
    g_STR_6141: Arr<f64>,
    g_COV_6142: Arr<f64>,
    g_LAY_6144: Ta<u8>,
    g_TYP_6145: Ta<u8>,
    g_SHD_6146: Ta<f32>,
    g_SHU_6147: Ta<f32>,
    g_SHN_6148: Ta<f32>,
    g_HOLD_6149: Ta<f32>,
    g_RIP_6150: Ta<f32>,
    g_STO_6151: Ta<f32>,
    g_STI_6152: Ta<u8>,
    g_NA_6153: JC<Ta<f32>>,
    g_NB_6154: JC<Ta<f32>>,
    g_NC_6155: JC<Ta<f32>>,
    g_ND_6156: JC<Ta<f32>>,
    g_RIMS_6157: Arr<Ta<f32>>,
    g_MADE_6158: Cell<i64>,
    g_PRF_6162: Arr<[f64; 2]>,
    g_FLU_6163: Arr<[f64; 2]>,
    g_FL2_6164: Arr<[f64; 2]>,
    g_STEP_6168: Arr<[f64; 3]>,
    g_DAMP_6171: Arr<[f64; 5]>,
    g_GD_6173: Ta<f32>,
    g_GU_6174: Ta<f32>,
    g_CIR_6175: Ta<u8>,
    g_PEL_6176: Ta<u8>,
    g_ROL_6184: Arr<[f64; 5]>,
    g_WC_6185: Ta<f32>,
    g_WG_6186: Arr<[f64; 3]>,
    g_SPK_6187: Arr<Arr<[f64; 2]>>,
    g_PHO_6193: Arr<Sym>,
    g_LH_6198: Arr<f64>,
    g_LUT_6200: Ta<f32>,
    g_ICE_6201: Ta<f32>,
    g_SHT_6205: Arr<[f64; 4]>,
    g_FT_6206: Ta<f32>,
    g_FALL_6210: Arr<[f64; 5]>,
    g_JOB_6216: Arr<R<S21>>,
    g_STOW_6217: [f64; 2],
    g_DRL_6218: [f64; 2],
    g_TCH_6219: [f64; 2],
    g_RBASE_6224: Arr<[f64; 3]>,
    g_WHL_6227: Arr<Sym>,
    g_NOT_6228: Arr<[f64; 2]>,
    g_PAD_6233: Arr<[f64; 2]>,
    g_TOUR_6234: Arr<R<S22>>,
    g_WANT_6241: Arr<[f64; 2]>,
    g_SLAB_6244: Arr<[f64; 6]>,
    g_DEV_6252: Arr<[f64; 7]>,
}
impl Core for W {
    const ID: &'static str = "marsoutpost";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_IX_6134: Ld::ld(r), g_PAL_6135: Ld::ld(r), g_CTR_6136: Ld::ld(r), g_HAZ_6137: Ld::ld(r), g_OVC_6138: Ld::ld(r), g_SUN_6139: Ld::ld(r), g_STA_6140: Ld::ld(r), g_STR_6141: Ld::ld(r), g_COV_6142: Ld::ld(r), g_LAY_6144: Ld::ld(r), g_TYP_6145: Ld::ld(r), g_SHD_6146: Ld::ld(r), g_SHU_6147: Ld::ld(r), g_SHN_6148: Ld::ld(r), g_HOLD_6149: Ld::ld(r), g_RIP_6150: Ld::ld(r), g_STO_6151: Ld::ld(r), g_STI_6152: Ld::ld(r), g_NA_6153: Ld::ld(r), g_NB_6154: Ld::ld(r), g_NC_6155: Ld::ld(r), g_ND_6156: Ld::ld(r), g_RIMS_6157: Ld::ld(r), g_MADE_6158: Ld::ld(r), g_PRF_6162: Ld::ld(r), g_FLU_6163: Ld::ld(r), g_FL2_6164: Ld::ld(r), g_STEP_6168: Ld::ld(r), g_DAMP_6171: Ld::ld(r), g_GD_6173: Ld::ld(r), g_GU_6174: Ld::ld(r), g_CIR_6175: Ld::ld(r), g_PEL_6176: Ld::ld(r), g_ROL_6184: Ld::ld(r), g_WC_6185: Ld::ld(r), g_WG_6186: Ld::ld(r), g_SPK_6187: Ld::ld(r), g_PHO_6193: Ld::ld(r), g_LH_6198: Ld::ld(r), g_LUT_6200: Ld::ld(r), g_ICE_6201: Ld::ld(r), g_SHT_6205: Ld::ld(r), g_FT_6206: Ld::ld(r), g_FALL_6210: Ld::ld(r), g_JOB_6216: Ld::ld(r), g_STOW_6217: Ld::ld(r), g_DRL_6218: Ld::ld(r), g_TCH_6219: Ld::ld(r), g_RBASE_6224: Ld::ld(r), g_WHL_6227: Ld::ld(r), g_NOT_6228: Ld::ld(r), g_PAD_6233: Ld::ld(r), g_TOUR_6234: Ld::ld(r), g_WANT_6241: Ld::ld(r), g_SLAB_6244: Ld::ld(r), g_DEV_6252: Ld::ld(r) }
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
    fn f_evCtx_154(&self, o_1421: &R<S0>, c_1422: &R<S7>) -> R<S2> {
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
        let mut c_2_7086: Arr<f64> = <Arr<f64>>::u();
        c_2_7086 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7086.get(0));
        g_341 = self.f_lin_9(c_2_7086.get(1));
        b_342 = self.f_lin_9(c_2_7086.get(2));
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
        let mut l_2_7087: f64 = f64::NAN;
        let mut m_2_7088: f64 = f64::NAN;
        let mut s_2_7089: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7087 = ((l_347 * l_347) * l_347);;
        m_2_7088 = ((m_348 * m_348) * m_348);;
        s_2_7089 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7087) - (3.3077115913 * m_2_7088)) + (0.2309699292 * s_2_7089))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7087) + (2.6097574011 * m_2_7088)) - (0.3413193965 * s_2_7089))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7087) - (0.7034186147 * m_2_7088)) + (1.707614701 * s_2_7089))) as f64)]);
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

    fn f_wk_88(&self, c_813: &R<S7>, o_814: &R<S0>) -> R<S10> {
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
            s_815 = { let t0 = c_813.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_814.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_814.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_814.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S10 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_7232: f64 = f64::NAN;
        n_2_7232 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7232 - (i64f(m::floor(n_2_7232)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_7232: f64 = f64::NAN;
        n_2_7232 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7232 - (i64f(m::floor(n_2_7232)) as f64));
    }

    fn f_tile_617(&self, seed_4098: i64, sx_4099: i64, sy_4100: i64) -> Ta<f32> {
        let mut m_4101: Ta<f32> = <Ta<f32>>::u();
        let mut x_4102: i64 = 0;
        let mut y_4103: i64 = 0;
        let mut o_4104: i64 = 0;
        let mut lo_4105: f64 = f64::NAN;
        let mut hi_4106: f64 = f64::NAN;
        let mut i_4107: i64 = 0;
        let mut v_4108: f64 = f64::NAN;
        let mut am_4109: f64 = f64::NAN;
        let mut fx_4110: i64 = 0;
        let mut fy_4111: i64 = 0;
        let mut u_4112: f64 = f64::NAN;
        let mut w_4113: f64 = f64::NAN;
        let mut xi_4114: i64 = 0;
        let mut yi_4115: i64 = 0;
        let mut xf_4116: f64 = f64::NAN;
        let mut yf_4117: f64 = f64::NAN;
        let mut x2_4118: f64 = f64::NAN;
        let mut y2_4119: f64 = f64::NAN;
        let mut a_4120: f64 = f64::NAN;
        let mut b_4121: f64 = f64::NAN;
        let mut c_4122: f64 = f64::NAN;
        let mut d_4123: f64 = f64::NAN;
        let mut xf_2_8426: f64 = f64::NAN;
        let mut yf_2_8428: f64 = f64::NAN;
        m_4101 = Ta::<f32>::new(((256 * 64) as f64));
        lo_4105 = 9.0;
        hi_4106 = -9.0;
        y_4103 = 0;;
        'l1: while (y_4103 < 64) {
            x_4102 = 0;;
            'l2: while (x_4102 < 256) {
                v_4108 = 0.0;
                am_4109 = 0.58;
                fx_4110 = sx_4099;
                fy_4111 = sy_4100;
                o_4104 = 0;;
                'l3: while (o_4104 < 3) {
                    u_4112 = (((x_4102 as f64) / 256.0) * (fx_4110 as f64));
                    w_4113 = (((y_4103 as f64) / 64.0) * (fy_4111 as f64));
                    xi_4114 = i64f(m::floor(u_4112));
                    yi_4115 = i64f(m::floor(w_4113));
                    xf_4116 = (u_4112 - (xi_4114 as f64));
                    yf_4117 = (w_4113 - (yi_4115 as f64));
                    x2_4118 = (((xi_4114 + 1) as f64) % (fx_4110 as f64));
                    y2_4119 = (((yi_4115 + 1) as f64) % (fy_4111 as f64));
                    xf_2_8426 = ((xf_4116 * xf_4116) * (3.0 - (2.0 * xf_4116)));;
                    yf_2_8428 = ((yf_4117 * yf_4117) * (3.0 - (2.0 * yf_4117)));;
                    a_4120 = self.f_hsh_84_0((((xi_4114 + (yi_4115 * 57)) + seed_4098) + (o_4104 * 991)));
                    b_4121 = self.f_hsh_84_1((((x2_4118 + ((yi_4115 * 57) as f64)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    c_4122 = self.f_hsh_84_1(((((xi_4114 as f64) + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    d_4123 = self.f_hsh_84_1((((x2_4118 + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    v_4108 = (v_4108 + (am_4109 * (((a_4120 + ((b_4121 - a_4120) * xf_2_8426)) + ((c_4122 - a_4120) * yf_2_8428)) + (((((a_4120 - b_4121) - c_4122) + d_4123) * xf_2_8426) * yf_2_8428))));;
                    am_4109 = (am_4109 * 0.5);;
                    fx_4110 = (fx_4110 * 2);;
                    fy_4111 = (fy_4111 * 2);;
                    o_4104 = o_4104 + 1;
                }
                m_4101.set(((y_4103 * 256) + x_4102), v_4108);;
                if (v_4108 < lo_4105) {
                    lo_4105 = v_4108;;
                }
                if (v_4108 > hi_4106) {
                    hi_4106 = v_4108;;
                }
                x_4102 = x_4102 + 1;
            }
            y_4103 = y_4103 + 1;
        }
        i_4107 = 0;;
        'l4: while (i_4107 < m_4101.len()) {
            m_4101.set(i_4107, ((m_4101.get(i_4107) - lo_4105) / (hi_4106 - lo_4105)));;
            i_4107 = i_4107 + 1;
        }
        return m_4101.clone();
    }

    fn f_put_906_0(&self, x_6269: i64, y_6270: i64, l_6271: i64, t_6272: i64, d_6273: f64, u_6274: f64, n_6275: f64, h_6276: f64) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_TYP_6145 = self.g_TYP_6145.sl();
        let l_g_SHD_6146 = self.g_SHD_6146.sl();
        let l_g_SHU_6147 = self.g_SHU_6147.sl();
        let l_g_SHN_6148 = self.g_SHN_6148.sl();
        let l_g_HOLD_6149 = self.g_HOLD_6149.sl();
        let l_g_RIP_6150 = self.g_RIP_6150.sl();
        let mut p_6277: i64 = 0;
        if ((((x_6269 < 0) || (x_6269 > 127)) || (y_6270 < 0)) || (y_6270 > 63)) {
            return;
        }
        p_6277 = ((y_6270 * 128) + x_6269);
        l_g_LAY_6144.seti(p_6277, l_6271);;
        l_g_TYP_6145.seti(p_6277, t_6272);;
        l_g_SHD_6146.set(p_6277, d_6273);;
        l_g_SHU_6147.set(p_6277, u_6274);;
        l_g_SHN_6148.set(p_6277, n_6275);;
        l_g_HOLD_6149.set(p_6277, h_6276);;
        l_g_RIP_6150.seti(p_6277, (-1));;
    }

    fn f_pw_905_0(&self, a_6265: &Arr<[f64; 2]>, x_6266: f64) -> f64 {
        let mut i_6267: i64 = 0;
        let mut t_6268: f64 = f64::NAN;
        i_6267 = 1;
        'l1: while (i_6267 < a_6265.len()) {
            if (x_6266 <= a_6265.at(i_6267)[0]) {
                t_6268 = ((x_6266 - a_6265.at((i_6267 - 1))[0]) / (a_6265.at(i_6267)[0] - a_6265.at((i_6267 - 1))[0]));
                return (a_6265.at((i_6267 - 1))[1] + ((a_6265.at(i_6267)[1] - a_6265.at((i_6267 - 1))[1]) * (if (t_6268 < 0.0) { 0.0 } else { t_6268 })));
            }
            i_6267 = i_6267 + 1;
        }
        return a_6265.at((a_6265.len() - 1))[1];
    }

    fn f_ground_908(&self) {
        let l_g_TYP_6145 = self.g_TYP_6145.sl();
        let l_g_SHD_6146 = self.g_SHD_6146.sl();
        let l_g_SHU_6147 = self.g_SHU_6147.sl();
        let l_g_SHN_6148 = self.g_SHN_6148.sl();
        let l_g_HOLD_6149 = self.g_HOLD_6149.sl();
        let mut x_6310: i64 = 0;
        let mut y_6311: i64 = 0;
        let mut p_6312: i64 = 0;
        let mut t_6314: f64 = f64::NAN;
        let mut q_6315: f64 = f64::NAN;
        let mut n_6316: f64 = f64::NAN;
        let mut l_6317: i64 = 0;
        let mut s_6318: f64 = f64::NAN;
        let mut cx_6319: f64 = f64::NAN;
        let mut w_6320: f64 = f64::NAN;
        let mut a_6321: f64 = f64::NAN;
        let mut b_6322: f64 = f64::NAN;
        let mut r_6323: f64 = f64::NAN;
        let mut y_2_9401: i64 = 0;
        let mut y_3_9402: i64 = 0;
        let mut x_3_9404: i64 = 0;
        let mut x_4_9405: i64 = 0;
        let mut q_3_9410: f64 = f64::NAN;
        let mut p_3_9414: i64 = 0;
        y_6311 = 36;;
        'l1: while (y_6311 < 64) {
            x_6310 = 0;;
            'l2: while (x_6310 < 128) {
                n_6316 = self.g_NA_6153.r().get((((i32i(((y_6311 * 2) - 60)) & i32i(63)) * 256) + (i32f((((x_6310 as f64) * 0.9) + 40.0)) | i32i(0))));
                l_6317 = (if (y_6311 < 41) { 6 } else { (if (y_6311 < 46) { 7 } else { 8 }) });
                s_6318 = (3.55 + ((n_6316 - 0.5) * 2.4));
                self.f_put_906_0(x_6310, y_6311, l_6317, 4, s_6318, ((s_6318 - 0.95) + ((if (n_6316 > 0.62) { 1 } else { 0 }) as f64)), (s_6318 - 1.2), ((0.3 + (self.g_NB_6154.r().get(((y_6311 * 256) + x_6310)) * 0.34)) + ((n_6316 - 0.5) * 0.3)));
                x_6310 = x_6310 + 1;
            }
            y_6311 = y_6311 + 1;
        }
        y_2_9401 = 38;;
        'l3: while (y_2_9401 < 53) {
            q_6315 = (((y_2_9401 - 38) as f64) / 15.0);;
            cx_6319 = self.f_pw_905_0(&Arr::<[f64; 2]>::of(vec![[38.0, 33.0], [39.0, 40.0], [40.0, 53.0], [41.0, 60.0], [42.0, 57.0], [43.0, 46.0], [44.0, 33.0], [45.0, 25.0], [46.0, 24.0], [47.0, 30.0], [48.0, 41.0], [49.0, 52.0], [50.0, 60.0], [51.0, 66.0], [52.0, 70.0]]), ((y_2_9401 as f64) + 0.000001));
            w_6320 = ((2.0 + (q_6315 * 7.0)) + (if ((((y_2_9401 == 40) || (y_2_9401 == 43)) || (y_2_9401 == 44)) || (y_2_9401 == 48)) { (3.0 + (q_6315 * 3.0)) } else { 0.0 }));
            x_3_9404 = i64f(m::round((cx_6319 - w_6320)));;
            'l4: while ((x_3_9404 as f64) <= (cx_6319 + w_6320)) {
                'c4: {
                    if (x_3_9404 < 0) {
                        break 'c4;
                    }
                    p_6312 = ((y_2_9401 * 128) + x_3_9404);;
                    l_g_TYP_6145.seti(p_6312, 5);;
                    t_6314 = (((x_3_9404 as f64) - cx_6319) / w_6320);;
                    l_g_SHD_6146.set(p_6312, (4.3 + (if (t_6314 < (-0.72)) { (-1.7) } else { (if (t_6314 > 0.8) { 0.7 } else { 0.0 }) })));;
                    l_g_SHU_6147.set(p_6312, (4.0 + (if (t_6314 < (-0.72)) { (-2.4) } else { ((if (t_6314 > 0.8) { 1 } else { 0 }) as f64) })));;
                    l_g_SHN_6148.set(p_6312, (3.0 + (if (t_6314 > 0.8) { (-1.3) } else { (if (t_6314 < (-0.72)) { 0.8 } else { 0.0 }) })));;
                    l_g_HOLD_6149.set(p_6312, (0.22 + (self.g_NB_6154.r().get(((y_2_9401 * 256) + x_3_9404)) * 0.24)));;
                }
                x_3_9404 = x_3_9404 + 1;
            }
            y_2_9401 = y_2_9401 + 1;
        }
        y_3_9402 = 40;;
        'l5: while (y_3_9402 < 46) {
            x_4_9405 = 1;;
            'l6: while (x_4_9405 < 16) {
                a_6321 = (((x_4_9405 - 8) as f64) / 7.0);
                b_6322 = (((y_3_9402 as f64) - 42.5) / 2.3);
                r_6323 = ((a_6321 * a_6321) + (b_6322 * b_6322));
                if (r_6323 < 1.1) {
                    p_3_9414 = ((y_3_9402 * 128) + x_4_9405);;
                    q_3_9410 = (if (r_6323 > 0.62) { (if ((b_6322 < 0.0) || (a_6321 > 0.5)) { 4.9 } else { 3.9 }) } else { (if (a_6321 < 0.0) { 1.9 } else { 3.2 }) });;
                    l_g_SHD_6146.set(p_3_9414, q_3_9410);;
                    l_g_SHU_6147.set(p_3_9414, (if (r_6323 > 0.62) { 3.6 } else { (if (a_6321 < 0.0) { 1.0 } else { 3.8 }) }));;
                    l_g_SHN_6148.set(p_3_9414, (if (r_6323 > 0.62) { 3.4 } else { (if (a_6321 > 0.0) { 0.9 } else { 2.8 }) }));;
                    l_g_TYP_6145.seti(p_3_9414, 4);;
                    l_g_HOLD_6149.set(p_3_9414, (if (r_6323 > 0.62) { 0.5 } else { 0.2 }));;
                }
                x_4_9405 = x_4_9405 + 1;
            }
            y_3_9402 = y_3_9402 + 1;
        }
    }

    fn f_kn_904_0(&self, x_6261: f64, s_6262: i64) -> f64 {
        let mut i_6263: i64 = 0;
        let mut f_6264: f64 = f64::NAN;
        let mut f_2_9376: f64 = f64::NAN;
        i_6263 = i64f(m::floor(x_6261));
        f_6264 = (x_6261 - (i_6263 as f64));
        f_2_9376 = ((f_6264 * f_6264) * (3.0 - (2.0 * f_6264)));;
        return ((self.f_hsh_84_0((i_6263 + (s_6262 * 131))) * (1.0 - f_2_9376)) + (self.f_hsh_84_0(((i_6263 + 1) + (s_6262 * 131))) * f_2_9376));
    }

    fn f_spur_907(&self, l_6278: i64, rim_6279: u16, foot_6280: u16, x0_6281: i64, wd_6282: i64, ribs_6283: &Arr<[f64; 2]>, amp_6284: f64) {
        let mut x_6285: i64 = 0;
        let mut rx_6286: f64 = f64::NAN;
        let mut fx_6287: f64 = f64::NAN;
        let mut first_6288: i64 = 0;
        let mut y_6289: i64 = 0;
        let mut d_6290: f64 = f64::NAN;
        let mut e_6291: f64 = f64::NAN;
        let mut tal_6292: bool = false;
        let mut wob_6293: f64 = f64::NAN;
        let mut ty_6294: i64 = 0;
        let mut i_6295: i64 = 0;
        let mut lit_6296: i64 = 0;
        let mut edge_6297: f64 = f64::NAN;
        let mut sx_6298: f64 = f64::NAN;
        let mut g0_6299: f64 = f64::NAN;
        let mut wg_6300: f64 = f64::NAN;
        let mut nose_6301: bool = false;
        let mut k_6302: f64 = f64::NAN;
        let mut dd_6303: f64 = f64::NAN;
        let mut uu_6304: f64 = f64::NAN;
        let mut nn_6305: f64 = f64::NAN;
        let mut hh_6306: f64 = f64::NAN;
        let mut g_6307: f64 = f64::NAN;
        let mut led_6308: bool = false;
        let mut und_6309: bool = false;
        x_6285 = 0;
        'l1: while (x_6285 < 128) {
            rx_6286 = self.call3(rim_6279, (x_6285 as f64));
            fx_6287 = self.call4(foot_6280, (x_6285 as f64));
            first_6288 = 1;
            y_6289 = 0.max(i64f(m::floor(rx_6286)));
            'l2: while ((y_6289 as f64) <= fx_6287) {
                'c2: {
                    d_6290 = (((y_6289 as f64) - rx_6286) / (fx_6287 - rx_6286));
                    if (d_6290 < 0.0) {
                        d_6290 = 0.0;;
                    }
                    e_6291 = (((x0_6281 as f64) - ((wd_6282 as f64) * self.f_pw_905_0(&self.g_PRF_6162, d_6290))) + ((self.f_kn_904_0(((y_6289 as f64) * 0.45), l_6278) - 0.5) * 2.0));
                    if ((x_6285 as f64) < e_6291) {
                        break 'c2;
                    }
                    if ((first_6288 != 0) && self.g_RIMS_6157.get(l_6278).some()) {
                        if !tr(self.g_RIMS_6157.at(l_6278).get(x_6285)) {
                            self.g_RIMS_6157.at(l_6278).seti(x_6285, y_6289);;
                        }
                    }
                    first_6288 = 0;;
                    tal_6292 = (d_6290 > 0.57);
                    wob_6293 = ((d_6290 + (0.018 * m::sin((((x_6285 as f64) / 9.0) + ((l_6278 * 2) as f64))))) + (0.012 * m::sin((((x_6285 as f64) / 3.7) + (l_6278 as f64)))));
                    ty_6294 = (if tal_6292 { 3 } else { (if (wob_6293 < 0.09) { 1 } else { (if (wob_6293 < 0.2) { 0 } else { (if (wob_6293 < 0.28) { 2 } else { (if (wob_6293 < 0.4) { 0 } else { (if (wob_6293 < 0.46) { 1 } else { 2 }) }) }) }) }) });
                    lit_6296 = 1;
                    edge_6297 = 9.0;
                    sx_6298 = (((x_6285 as f64) + (((d_6290 - 0.4) * 3.0) * (if (l_6278 == 4) { 1.6 } else { 1.0 }))) + ((self.f_kn_904_0(((y_6289 as f64) * 0.7), (l_6278 + 7)) - 0.5) * 1.3));
                    i_6295 = 0;;
                    'l3: while (i_6295 < ribs_6283.len()) {
                        g0_6299 = (ribs_6283.at(i_6295)[0] - ((if ((i_6295 % 2) != 0) { 1.6 } else { 0.4 }) * d_6290));
                        wg_6300 = (((ribs_6283.at(i_6295)[1] - ribs_6283.at(i_6295)[0]) * self.f_pw_905_0(&(if ((i_6295 % 3) == 1) { self.g_FL2_6164.clone() } else { self.g_FLU_6163.clone() }), d_6290)) * 1.25);
                        if ((sx_6298 >= g0_6299) && (sx_6298 < (g0_6299 + wg_6300))) {
                            lit_6296 = 0;;
                        }
                        edge_6297 = m::min(m::min(edge_6297, m::abs((sx_6298 - g0_6299))), m::abs(((sx_6298 - g0_6299) - wg_6300)));;
                        i_6295 = i_6295 + 1;
                    }
                    nose_6301 = (((x_6285 as f64) - e_6291) < (((wd_6282 as f64) * 0.28) + 2.0));
                    k_6302 = (if tal_6292 { 0.62 } else { 1.0 });
                    if nose_6301 {
                        lit_6296 = 1;;
                    }
                    dd_6303 = (if (lit_6296 != 0) { 4.35 } else { (4.35 - ((2.5 * k_6302) * amp_6284)) });;
                    uu_6304 = (if (lit_6296 != 0) { ((if nose_6301 { 5.2 } else { 4.1 }) - (if tal_6292 { 0.5 } else { 0.0 })) } else { 1.15 });;
                    nn_6305 = (if (lit_6296 != 0) { 1.3 } else { (3.5 - (if tal_6292 { 0.6 } else { 0.0 })) });;
                    if tal_6292 {
                        g_6307 = self.g_NB_6154.r().get((((i32i((y_6289 * 1)) | i32i(0)) * 256) + (i32i((((x_6285 * 3) - (y_6289 * 2)) + 512)) & i32i(255))));
                        dd_6303 = (dd_6303 + ((g_6307 - 0.5) * 1.2));;
                        uu_6304 = (uu_6304 + ((g_6307 - 0.5) * 1.1));;
                        nn_6305 = (nn_6305 + (g_6307 - 0.5));;
                        dd_6303 = (dd_6303 - ((d_6290 - 0.57) * 0.8));;
                    }
                    if (d_6290 < 0.09) {
                        dd_6303 = (dd_6303 + 0.9);;
                        uu_6304 = (uu_6304 + 0.5);;
                        nn_6305 = (nn_6305 + 1.4);;
                    }
                    led_6308 = ((m::abs((wob_6293 - 0.25)) < 0.028) || (m::abs((wob_6293 - 0.435)) < 0.028));
                    und_6309 = (!led_6308 && (((m::abs((wob_6293 - 0.31)) < 0.025) || (m::abs((wob_6293 - 0.495)) < 0.025)) || (m::abs((wob_6293 - 0.115)) < 0.02)));
                    if led_6308 {
                        dd_6303 = (dd_6303 + 0.8);;
                        nn_6305 = (nn_6305 + 1.0);;
                        uu_6304 = (uu_6304 + 0.3);;
                    }
                    if und_6309 {
                        dd_6303 = (dd_6303 - 0.9);;
                        nn_6305 = (nn_6305 - 0.7);;
                        uu_6304 = (uu_6304 - 0.6);;
                    }
                    hh_6306 = (if (d_6290 < 0.09) { ((0.05 + (0.2 * self.f_kn_904_0(((x_6285 as f64) / 3.1), (81 + l_6278)))) + (0.05 * ((if (d_6290 < 0.05) { 0 } else { 1 }) as f64))) } else { (if led_6308 { (0.12 + (0.18 * self.f_kn_904_0(((x_6285 as f64) / 2.7), (84 + l_6278)))) } else { (if tal_6292 { (((0.36 + (if (lit_6296 != 0) { 0.18 } else { 0.0 })) + (self.g_NB_6154.r().get(((y_6289 * 256) + (x_6285 * 2))) * 0.25)) - ((d_6290 - 0.57) * 0.3)) } else { 1.2 }) }) });;
                    self.f_put_906_0(x_6285, y_6289, l_6278, ty_6294, dd_6303, uu_6304, nn_6305, hh_6306);
                }
                y_6289 = y_6289 + 1;
            }
            x_6285 = x_6285 + 1;
        }
    }

    fn f_kn_904_1(&self, x_6261: i64, s_6262: i64) -> f64 {
        let mut i_6263: i64 = 0;
        let mut f_6264: i64 = 0;
        let mut f_2_9376: i64 = 0;
        i_6263 = x_6261;
        f_6264 = (x_6261 - i_6263);
        f_2_9376 = ((f_6264 * f_6264) * (3 - (2 * f_6264)));;
        return ((self.f_hsh_84_0((i_6263 + (s_6262 * 131))) * ((1 - f_2_9376) as f64)) + (self.f_hsh_84_0(((i_6263 + 1) + (s_6262 * 131))) * (f_2_9376 as f64)));
    }

    fn f_put_906_1(&self, x_6269: f64, y_6270: f64, l_6271: i64, t_6272: i64, d_6273: f64, u_6274: f64, n_6275: f64, h_6276: f64) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_TYP_6145 = self.g_TYP_6145.sl();
        let l_g_SHD_6146 = self.g_SHD_6146.sl();
        let l_g_SHU_6147 = self.g_SHU_6147.sl();
        let l_g_SHN_6148 = self.g_SHN_6148.sl();
        let l_g_HOLD_6149 = self.g_HOLD_6149.sl();
        let l_g_RIP_6150 = self.g_RIP_6150.sl();
        let mut p_6277: f64 = f64::NAN;
        if ((((x_6269 < 0.0) || (x_6269 > 127.0)) || (y_6270 < 0.0)) || (y_6270 > 63.0)) {
            return;
        }
        p_6277 = ((y_6270 * 128.0) + x_6269);
        l_g_LAY_6144.setif(p_6277, l_6271);;
        l_g_TYP_6145.setif(p_6277, t_6272);;
        l_g_SHD_6146.setf(p_6277, d_6273);;
        l_g_SHU_6147.setf(p_6277, u_6274);;
        l_g_SHN_6148.setf(p_6277, n_6275);;
        l_g_HOLD_6149.setf(p_6277, h_6276);;
        l_g_RIP_6150.setif(p_6277, (-1));;
    }

    fn f_outcrop_910(&self) {
        let mut y_6338: i64 = 0;
        let mut x_6339: i64 = 0;
        self.g_STEP_6168.clone().for_each(|b0_: [f64; 3], b1_: i64| { let mut s_6340: [f64; 3] = b0_; let mut n_6341: i64 = b1_;         let mut y_6342: f64 = f64::NAN;
        let mut x_6343: f64 = f64::NAN;
        let mut d_6344: f64 = f64::NAN;
        let mut crack_6345: bool = false;
        let mut side_6346: bool = false;
        y_6342 = s_6340[1];
        'l1: while (y_6342 < s_6340[2]) {
            x_6343 = (s_6340[0] + (i64f(m::round((((self.f_kn_904_0((y_6342 * 0.8), (20 + n_6341)) - 0.5) * 2.0) - ((y_6342 - s_6340[1]) * 0.25)))) as f64));
            'l2: while (x_6343 < 128.0) {
                d_6344 = (y_6342 - s_6340[1]);
                crack_6345 = ((m::abs(((x_6343 - ((s_6340[0] + 5.0) + (3.0 * self.f_hsh_84_0(n_6341)))) - (d_6344 * 0.3))) < 0.6) || (m::abs(((x_6343 - ((s_6340[0] + 14.0) + (n_6341 as f64))) + (d_6344 * 0.2))) < 0.6));
                side_6346 = ((x_6343 - s_6340[0]) < 3.0);
                self.f_put_906_1(x_6343, y_6342, 5, (if (d_6344 < 1.0) { 1 } else { (if (((d_6344 + (n_6341 as f64)) % 5.0) == 3.0) { 2 } else { (if ((d_6344 % 5.0) == 4.0) { 1 } else { 0 }) }) }), (if (d_6344 < 1.0) { 5.2 } else { (if side_6346 { 4.3 } else { (if crack_6345 { 1.4 } else { (if (d_6344 < 2.0) { 2.3 } else { 3.1 }) }) }) }), (if (d_6344 < 1.0) { 3.6 } else { (if side_6346 { 5.2 } else { (if crack_6345 { 0.4 } else { 1.7 }) }) }), (if (d_6344 < 1.0) { 4.6 } else { (if side_6346 { 1.0 } else { (if crack_6345 { 0.6 } else { 2.2 }) }) }), (if (d_6344 < 1.0) { (0.05 + (0.22 * self.f_kn_904_0((x_6343 / 2.6), (88 + n_6341)))) } else { (if ((d_6344 < 2.0) && (s_6340[0] < 118.0)) { (0.55 + (0.25 * self.f_kn_904_0((x_6343 / 3.0), (89 + n_6341)))) } else { 1.2 }) }));
                x_6343 = x_6343 + 1.0;
            }
            y_6342 = y_6342 + 1.0;
        }
 });
        y_6338 = 46;
        'l3: while (y_6338 < 51) {
            x_6339 = (i32f((10.0 - (((y_6338 - 46) as f64) * 0.7))) | i32i(0));
            'l4: while ((x_6339 as f64) < (24.0 + (((y_6338 - 46) as f64) * 0.6))) {
                self.f_put_906_0(x_6339, y_6338, 5, (if (y_6338 < 47) { 1 } else { (if (y_6338 == 49) { 2 } else { 0 }) }), (if (y_6338 < 47) { 5.0 } else { (if (x_6339 < 12) { 4.0 } else { (if (x_6339 > 21) { 1.8 } else { 3.0 }) }) }), (if (y_6338 < 47) { 3.8 } else { (if (x_6339 < 12) { 5.0 } else { 1.4 }) }), (if (y_6338 < 47) { 4.2 } else { (if (x_6339 > 20) { 3.2 } else { 1.6 }) }), (if (y_6338 < 47) { (0.06 + (0.2 * self.f_kn_904_0(((x_6339 as f64) / 2.6), 93))) } else { 1.2 }));
                x_6339 = x_6339 + 1;
            }
            y_6338 = y_6338 + 1;
        }
    }

    fn f_put_906_2(&self, x_6269: i64, y_6270: i64, l_6271: i64, t_6272: i64, d_6273: f64, u_6274: i64, n_6275: f64, h_6276: f64) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_TYP_6145 = self.g_TYP_6145.sl();
        let l_g_SHD_6146 = self.g_SHD_6146.sl();
        let l_g_SHU_6147 = self.g_SHU_6147.sl();
        let l_g_SHN_6148 = self.g_SHN_6148.sl();
        let l_g_HOLD_6149 = self.g_HOLD_6149.sl();
        let l_g_RIP_6150 = self.g_RIP_6150.sl();
        let mut p_6277: i64 = 0;
        if ((((x_6269 < 0) || (x_6269 > 127)) || (y_6270 < 0)) || (y_6270 > 63)) {
            return;
        }
        p_6277 = ((y_6270 * 128) + x_6269);
        l_g_LAY_6144.seti(p_6277, l_6271);;
        l_g_TYP_6145.seti(p_6277, t_6272);;
        l_g_SHD_6146.set(p_6277, d_6273);;
        l_g_SHU_6147.seti(p_6277, u_6274);;
        l_g_SHN_6148.set(p_6277, n_6275);;
        l_g_HOLD_6149.set(p_6277, h_6276);;
        l_g_RIP_6150.seti(p_6277, (-1));;
    }

    fn f_stone_912(&self, x_6347: i64, y_6348: i64, w_6349: i64, h_6350: i64) {
        let mut j_6351: i64 = 0;
        let mut i_6352: i64 = 0;
        j_6351 = 0;
        'l1: while (j_6351 < h_6350) {
            i_6352 = 0;
            'l2: while (i_6352 < (w_6349 - (if (j_6351 != 0) { 0 } else { 1 }))) {
                self.f_put_906_2((x_6347 + i_6352), (((y_6348 - h_6350) + 1) + j_6351), 5, 0, (if ((i_6352 == 0) || (j_6351 == 0)) { 4.6 } else { 1.8 }), (if (i_6352 == 0) { 5 } else { 1 }), (if (j_6351 == 0) { 3.8 } else { 1.2 }), (if (j_6351 == 0) { 0.15 } else { 0.9 }));
                i_6352 = i_6352 + 1;
            }
            j_6351 = j_6351 + 1;
        }
    }

    fn f_dune_909(&self, xa_6324: i64, xp_6325: i64, xb_6326: i64, yp_6327: i64, yb_6328: i64, lee_6329: i64) {
        let l_g_RIP_6150 = self.g_RIP_6150.sl();
        let mut x_6330: i64 = 0;
        let mut t_6331: f64 = f64::NAN;
        let mut top_6332: i64 = 0;
        let mut y_6333: i64 = 0;
        let mut d_6334: i64 = 0;
        let mut c_6335: f64 = f64::NAN;
        let mut le_6336: bool = false;
        let mut near_6337: bool = false;
        x_6330 = 0.max(xa_6324);
        'l1: while (x_6330 < 128.min(xb_6326)) {
            t_6331 = (if (x_6330 < xp_6325) { (((x_6330 - xa_6324) as f64) / ((xp_6325 - xa_6324) as f64)) } else { (((xb_6326 - x_6330) as f64) / ((xb_6326 - xp_6325) as f64)) });
            top_6332 = i64f(m::round(((yb_6328 as f64) - (((yb_6328 - yp_6327) as f64) * ((t_6331 * t_6331) * (3.0 - (2.0 * t_6331)))))));
            y_6333 = top_6332;
            'l2: while (y_6333 < 64) {
                d_6334 = (y_6333 - top_6332);
                c_6335 = (((xp_6325 as f64) + (((y_6333 - yp_6327) as f64) * 1.5)) + (2.6 * m::sin(((((y_6333 - yp_6327) as f64) * 0.62) + (xp_6325 as f64)))));
                le_6336 = (((x_6330 as f64) > c_6335) && ((x_6330 as f64) < ((c_6335 + (lee_6329 as f64)) + (((y_6333 - yp_6327) as f64) * 1.2))));
                near_6337 = (m::abs(((x_6330 as f64) - c_6335)) < 1.1);
                self.f_put_906_0(x_6330, y_6333, 8, (if le_6336 { 6 } else { 7 }), (if le_6336 { (2.1 + ((((x_6330 as f64) - c_6335) / ((lee_6329 + 6) as f64)) * 1.3)) } else { (if near_6337 { 4.9 } else { (if (d_6334 < 1) { 4.6 } else { 3.95 }) }) }), (if le_6336 { 0.9 } else { (if near_6337 { 5.0 } else { (if (d_6334 < 1) { 4.5 } else { 3.2 }) }) }), (if le_6336 { 3.0 } else { (if near_6337 { 4.0 } else { (if (d_6334 < 1) { 3.6 } else { 1.9 }) }) }), ((if le_6336 { 0.62 } else { 0.3 }) + (self.g_NB_6154.r().get(((y_6333 * 256) + x_6330)) * 0.24)));
                if ((!le_6336 && !near_6337) && (d_6334 > 0)) {
                    l_g_RIP_6150.set(((y_6333 * 128) + x_6330), (((((((x_6330 as f64) - c_6335) * 0.16) + (((y_6333 - yp_6327) as f64) * 0.36)) + (0.35 * m::sin((((x_6330 as f64) * 0.21) + (xp_6325 as f64))))) + 40.0) % 1.0));;
                }
                y_6333 = y_6333 + 1;
            }
            x_6330 = x_6330 + 1;
        }
    }

    fn f_mkCirrus_924(&self) {
        let l_g_CIR_6175 = self.g_CIR_6175.sl();
        (Arr::<[f64; 4]>::of(vec![[46.0, 15.0, 40.0, 9.0], [128.0, 11.0, 27.0, 6.0], [205.0, 17.0, 36.0, 8.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut c_6377: [f64; 4] = b0_; let mut n_6378: i64 = b1_;         let mut i_6379: f64 = f64::NAN;
        let mut u_6380: f64 = f64::NAN;
        let mut h_6381: f64 = f64::NAN;
        let mut x_6382: i64 = 0;
        let mut top_6383: i64 = 0;
        let mut bs_6384: f64 = f64::NAN;
        let mut y_6385: i64 = 0;
        let mut d_6386: i64 = 0;
        let mut r_6387: f64 = f64::NAN;
        let mut tone_6388: i64 = 0;
        i_6379 = (-(c_6377[2]));
        'l1: while (i_6379 <= c_6377[2]) {
            'c1: {
                u_6380 = (i_6379 / c_6377[2]);
                h_6381 = (((c_6377[3] * m::pow((1.0 - m::abs(u_6380)), 0.7)) * (0.55 + (0.6 * self.f_kn_904_0(((i_6379 + ((n_6378 * 60) as f64)) / 6.5), (60 + n_6378))))) * (if (u_6380 < 0.0) { (0.8 + (0.5 * m::max(0.0, (1.0 - (m::abs((u_6380 + 0.25)) * 3.0))))) } else { 0.75 }));
                x_6382 = (i32f(((c_6377[0] + i_6379) + 256.0)) & i32i(255));
                top_6383 = i64f(m::round((c_6377[1] - h_6381)));
                bs_6384 = (c_6377[1] + (i64f(m::round(((self.f_kn_904_0((i_6379 / 9.0), (70 + n_6378)) * 1.4) - ((1.0 - m::abs(u_6380)) * 0.4)))) as f64));
                if (h_6381 < 0.7) {
                    break 'c1;
                }
                y_6385 = top_6383;
                'l2: while ((y_6385 as f64) <= bs_6384) {
                    d_6386 = (y_6385 - top_6383);
                    r_6387 = ((d_6386.min(9) as f64) / (h_6381 + 1.0));
                    tone_6388 = (if ((d_6386 as f64) < ((1.0 + (h_6381 * 0.34)) + (self.f_kn_904_0((i_6379 / 5.0), (90 + n_6378)) * 1.6))) { 1 } else { (if ((y_6385 as f64) < bs_6384) { 2 } else { 3 }) });
                    if ((h_6381 < 2.4) && (tone_6388 > 1)) {
                        tone_6388 = 2;;
                    }
                    l_g_CIR_6175.seti(((y_6385 * 256) + x_6382), (tone_6388 + (4 * 60.min(i64f(m::floor(((m::abs(u_6380) * 40.0) + (r_6387 * 14.0))))))));;
                    y_6385 = y_6385 + 1;
                }
            }
            i_6379 = i_6379 + 1.0;
        }
 });
    }

    fn f_pw_905_1(&self, a_6265: &Arr<[f64; 2]>, x_6266: i64) -> f64 {
        let mut i_6267: i64 = 0;
        let mut t_6268: f64 = f64::NAN;
        i_6267 = 1;
        'l1: while (i_6267 < a_6265.len()) {
            if ((x_6266 as f64) <= a_6265.at(i_6267)[0]) {
                t_6268 = (((x_6266 as f64) - a_6265.at((i_6267 - 1))[0]) / (a_6265.at(i_6267)[0] - a_6265.at((i_6267 - 1))[0]));
                return (a_6265.at((i_6267 - 1))[1] + ((a_6265.at(i_6267)[1] - a_6265.at((i_6267 - 1))[1]) * (if (t_6268 < 0.0) { 0.0 } else { t_6268 })));
            }
            i_6267 = i_6267 + 1;
        }
        return a_6265.at((a_6265.len() - 1))[1];
    }

    fn f_mkPel_926(&self) {
        let l_g_PEL_6176 = self.g_PEL_6176.sl();
        let mut T_6389: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut x_6390: i64 = 0;
        let mut y_6391: i64 = 0;
        let mut t_6392: f64 = f64::NAN;
        let mut b_6393: f64 = f64::NAN;
        let mut d_6394: f64 = f64::NAN;
        let mut s_6395: f64 = f64::NAN;
        T_6389 = Arr::<[f64; 2]>::of(vec![[54.0, 12.0], [58.0, 10.0], [62.0, 9.0], [65.0, 5.5], [71.0, 4.5], [74.0, 1.5], [83.0, 0.5], [88.0, 2.5], [92.0, 5.0], [99.0, 5.5], [104.0, 8.5], [112.0, 10.0], [119.0, 12.0]]);
        x_6390 = 54;;
        'l1: while (x_6390 < 119) {
            t_6392 = (self.f_pw_905_1(&T_6389, x_6390) + ((self.f_kn_904_0(((x_6390 as f64) / 2.6), 44) - 0.5) * 1.6));
            b_6393 = (13.0 + ((self.f_kn_904_0(((x_6390 as f64) / 6.0), 45) - 0.5) * 1.6));
            y_6391 = 0.max(i64f(m::round(t_6392)));;
            'l2: while ((y_6391 as f64) <= b_6393) {
                d_6394 = (((y_6391 as f64) - t_6392) / ((b_6393 - t_6392) + 0.01));
                s_6395 = ((d_6394 + ((self.f_kn_904_0((((x_6390 as f64) / 4.0) + ((y_6391 as f64) * 0.5)), 46) - 0.5) * 0.5)) + (if (((x_6390 > 84) && (x_6390 < 90)) || ((x_6390 > 62) && (x_6390 < 66))) { 0.18 } else { 0.0 }));
                l_g_PEL_6176.seti(((y_6391 * 128) + x_6390), ((1 + (if (s_6395 < 0.38) { 0 } else { (if (s_6395 < 0.72) { 1 } else { 2 }) })) + (if ((y_6391 as f64) > (b_6393 - 1.0)) { 0 } else { 0 })));;
                y_6391 = y_6391 + 1;
            }
            x_6390 = x_6390 + 1;
        }
    }

    fn f_mkWall_931(&self) {
    }

    fn f_mkSky_923(&self) {
        let l_g_GD_6173 = self.g_GD_6173.sl();
        let l_g_GU_6174 = self.g_GU_6174.sl();
        let mut y_6373: i64 = 0;
        let mut x_6374: i64 = 0;
        let mut a_6375: f64 = f64::NAN;
        let mut b_6376: f64 = f64::NAN;
        y_6373 = 0;
        'l1: while (y_6373 < 48) {
            x_6374 = 0;
            'l2: while (x_6374 < 128) {
                a_6375 = m::sqrt(((((x_6374 - 74) * (x_6374 - 74)) as f64) + ((((y_6373 - 8) * (y_6373 - 8)) as f64) * 1.2)));
                b_6376 = m::sqrt((((((x_6374 - 30) * (x_6374 - 30)) as f64) * 0.75) + ((((y_6373 - 33) * (y_6373 - 33)) as f64) * 1.5)));
                l_g_GD_6173.set(((y_6373 * 128) + x_6374), m::max(0.0, (1.0 - (a_6375 / 30.0))));;
                l_g_GU_6174.set(((y_6373 * 128) + x_6374), m::max(0.0, (1.0 - (b_6376 / 46.0))));;
                x_6374 = x_6374 + 1;
            }
            y_6373 = y_6373 + 1;
        }
    }

    fn f_make_913(&self) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_TYP_6145 = self.g_TYP_6145.sl();
        let l_g_SHD_6146 = self.g_SHD_6146.sl();
        let l_g_SHU_6147 = self.g_SHU_6147.sl();
        let l_g_SHN_6148 = self.g_SHN_6148.sl();
        let l_g_STO_6151 = self.g_STO_6151.sl();
        let l_g_STI_6152 = self.g_STI_6152.sl();
        let mut y_6353: i64 = 0;
        let mut w_6354: f64 = f64::NAN;
        let mut cx_6355: f64 = f64::NAN;
        let mut x_6356: i64 = 0;
        let mut p_6357: i64 = 0;
        let mut t_6358: f64 = f64::NAN;
        self.g_MADE_6158.set(1);;
        self.g_NA_6153.set(self.f_tile_617(41, 7, 5));;
        self.g_NB_6154.set(self.f_tile_617(77, 16, 14));;
        self.g_NC_6155.set(self.f_tile_617(5, 3, 9));;
        self.g_ND_6156.set(self.f_tile_617(23, 10, 4));;
        self.f_ground_908();
        self.f_spur_907(1, 914, 915, (-9), 5, &Arr::<[f64; 2]>::of(vec![[7.0, 11.0], [16.0, 21.0], [48.0, 60.0]]), 0.7);
        self.f_spur_907(2, 916, 917, 52, 13, &Arr::<[f64; 2]>::of(vec![[56.0, 58.0], [61.0, 65.0], [70.0, 75.0]]), 0.85);
        self.f_spur_907(3, 918, 919, 70, 15, &Arr::<[f64; 2]>::of(vec![[74.0, 77.0], [81.0, 86.0], [89.0, 93.0], [98.0, 104.0]]), 1.0);
        self.f_spur_907(4, 920, 921, 99, 13, &Arr::<[f64; 2]>::of(vec![[102.0, 105.0], [110.0, 116.0], [120.0, 123.0]]), 1.05);
        y_6353 = 33;
        'l1: while (y_6353 < 46) {
            w_6354 = ((1.5 + (((y_6353 - 33) as f64) * 0.62)) + ((self.f_kn_904_1(y_6353, 30) - 0.5) * 1.4));
            cx_6355 = (79.5 - (((y_6353 - 33) as f64) * 0.18));
            x_6356 = i64f(m::round((cx_6355 - w_6354)));
            'l2: while ((x_6356 as f64) <= (cx_6355 + w_6354)) {
                'c2: {
                    p_6357 = ((y_6353 * 128) + x_6356);
                    if (l_g_LAY_6144.geti(p_6357) == 4) {
                        break 'c2;
                    }
                    t_6358 = (((x_6356 as f64) - cx_6355) / w_6354);
                    l_g_TYP_6145.seti(p_6357, 3);;
                    l_g_SHD_6146.set(p_6357, (if (t_6358 < 0.25) { 4.7 } else { (if (t_6358 < 0.7) { 3.6 } else { 2.4 }) }));;
                    l_g_SHU_6147.set(p_6357, (if (t_6358 < 0.0) { 4.6 } else { 1.8 }));;
                    l_g_SHN_6148.set(p_6357, (if (t_6358 > 0.2) { 3.2 } else { 1.6 }));;
                }
                x_6356 = x_6356 + 1;
            }
            y_6353 = y_6353 + 1;
        }
        self.f_outcrop_910();
        self.f_stone_912(57, 50, 4, 1);
        self.f_stone_912(35, 47, 3, 2);
        self.f_stone_912(91, 48, 3, 2);
        self.f_stone_912(63, 45, 2, 1);
        self.f_stone_912(97, 52, 4, 2);
        self.f_stone_912(76, 46, 3, 1);
        self.f_dune_909((-22), 31, 70, 53, 60, 9);
        self.f_dune_909(60, 86, 112, 55, 62, 7);
        self.f_dune_909(98, 121, 150, 56, 61, 8);
        let _ = self.g_STO_6151.fill(9.0, f64::NAN, f64::NAN);
        self.g_DAMP_6171.clone().for_each(|b0_: [f64; 5], b1_: i64| { let mut q_6366: [f64; 5] = b0_; let mut n_6367: i64 = b1_;         let mut j_6368: i64 = 0;
        let mut x_6369: f64 = f64::NAN;
        let mut wd_6370: i64 = 0;
        let mut i_6371: i64 = 0;
        let mut p_6372: f64 = f64::NAN;
        j_6368 = 0;
        'l3: while ((j_6368 as f64) <= q_6366[3]) {
            x_6369 = ((q_6366[1] + (q_6366[4] * (j_6368 as f64))) + ((self.f_kn_904_0(((j_6368 as f64) * 0.22), (50 + n_6367)) - 0.5) * 2.4));
            wd_6370 = (if (j_6368 < 2) { 1 } else { (if ((j_6368 as f64) < (q_6366[3] - 2.0)) { (if ((n_6367 % 3) != 0) { 2 } else { 3 }) } else { (if ((n_6367 % 3) != 0) { 1 } else { 2 }) }) });
            i_6371 = 0;
            'l4: while (i_6371 < wd_6370) {
                p_6372 = ((((q_6366[2] + (j_6368 as f64)) * 128.0) + (i64f(m::round(x_6369)) as f64)) + (i_6371 as f64));
                if ((l_g_LAY_6144.getif(p_6372) as f64) == q_6366[0]) {
                    l_g_STO_6151.setf(p_6372, ((j_6368 as f64) / q_6366[3]));;
                    l_g_STI_6152.setif(p_6372, n_6367);;
                }
                i_6371 = i_6371 + 1;
            }
            j_6368 = j_6368 + 1;
        }
 });
        self.f_mkCirrus_924();
        self.f_mkPel_926();
        self.f_mkWall_931();
        self.f_mkSky_923();
    }

    fn f_begin_973(&self, S_6962: &R<S6>, sc_6963: f64, k_6964: &R<S10>) {
        let mut i_6965: i64 = 0;
        let mut r_6966: RngF = <RngF>::u();
        let mut i_2_9722: i64 = 0;
        let mut i_3_9723: i64 = 0;
        let mut i_4_9724: i64 = 0;
        r_6966 = RngF::of(12.0);
        S_6962.sc_.set(sc_6963);;
        S_6962.r_.set(Ta::<f64>::new(12.0));;
        S_6962.r_.r().setif(sc_6963, 1);;
        S_6962.w_.set(Ta::<f64>::new(12.0));;
        S_6962.dw_.set(Ta::<f64>::new(3.0));;
        S_6962.pc_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_6965 = 0;;
        'l1: while (i_6965 < 11) {
            let _ = S_6962.pc_.r().push(Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]));
            i_6965 = i_6965 + 1;
        }
        S_6962.ice_.set(Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]), Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7])]));;
        S_6962.rcol_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_2_9722 = 0;;
        'l2: while (i_2_9722 < 9) {
            let _ = S_6962.rcol_.r().push(Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]));
            i_2_9722 = i_2_9722 + 1;
        }
        S_6962.sl_.set(Ta::<f32>::new((((40 * 10) * 3) as f64)));;
        S_6962.wt_.set(Ta::<f32>::new(15.0));;
        S_6962.dl_.set(Ta::<f32>::new(24.0));;
        S_6962.trk_.set(Ta::<f32>::new(128.0));;
        S_6962.ac_.set(Ta::<f64>::new(5.0));;
        S_6962.P_.set(Arr::<R<S15>>::of(vec![]));;
        S_6962.sd_.set((4711.0 + (sc_6963 * 97.0)));;
        S_6962.el_.set((k_6964.el_.get() + 1e-9));;
        S_6962.clk_.set((6.0 + 1e-9));;
        S_6962.cx_.set((20.0 + 1e-9));;
        S_6962.sx_.set(1e-9);;
        S_6962.rip_.set(1e-9);;
        S_6962.gl_.set(1e-9);;
        S_6962.gk_.set(0.0);;
        S_6962.lamp_.set(1e-9);;
        S_6962.cov_.set((self.g_COV_6142.getf(sc_6963) + 1e-9));;
        S_6962.damp_.set((if (sc_6963 == 5.0) { 0.8 } else { 1e-9 }));;
        S_6962.heap_.set((if (sc_6963 == 6.0) { 0.8 } else { 1e-9 }));;
        S_6962.bank_.set((if (sc_6963 == 11.0) { 0.9 } else { 1e-9 }));;
        S_6962.dust_.set((if (sc_6963 == 11.0) { 0.9 } else { (if (sc_6963 == 2.0) { 0.7 } else { 0.25 }) }));;
        S_6962.near_.set(1e-9);;
        S_6962.cut_.set(1e-9);;
        S_6962.cutx_.set((70.0 + 1e-9));;
        S_6962.airy_.set(0.1);;
        S_6962.heave_.set(1e-9);;
        S_6962.lum_.set(1e-9);;
        {  let t0 = {  let t1 = {  let t2 = 1e-9; S_6962.wW_.set(t2); t2 }; S_6962.wf_.set(t1); t1 }; S_6962.wp_.set(t0); };
        S_6962.v_.set(R::new(S16 { ctr_: Cell::new(1.0001), haz_: Cell::new(1.0001), ovc_: Cell::new(1e-9), sun_: Cell::new(1e-9), sta_: Cell::new(1e-9), str_: Cell::new(1e-9), stm_: Cell::new(1e-9), halo_: Cell::new(1e-9), wind_: Cell::new(7.0001), w0_: Cell::new(1e-9), w2_: Cell::new(1e-9), w11_: Cell::new(1e-9), hzr_: Cell::new(1e-9) }));;
        S_6962.R_.set(R::new(S17 { x_: Cell::new((60.0 + 1e-9)), v_: Cell::new(1e-9), w_: Cell::new(1e-9), n_: Cell::new(0.0), u_: Cell::new(1e-9), key_: Cell::new(-1.0), hd_: Cell::new(1e-9), hp_: Cell::new(1e-9), fold_: Cell::new(1e-9), hx_: Cell::new((12.0 + 1e-9)), hy_: Cell::new((41.0 + 1e-9)), bite_: Cell::new(1e-9), slip_: Cell::new(1e-9) }));;
        S_6962.H_.set(R::new(S18 { x_: Cell::new(1e-9), y_: Cell::new(1e-9), at_: Cell::new(1.0), go_: Cell::new(-1.0), u_: Cell::new(1e-9), wait_: Cell::new(1e-9), spin_: Cell::new(1e-9), air_: Cell::new(1e-9), ph_: Cell::new(1e-9) }));;
        S_6962.star_.set(Arr::<R<S19>>::of(vec![]));;
        i_3_9723 = 0;;
        'l3: while (i_3_9723 < 74) {
            let _ = S_6962.star_.get().push({ let t3: f64 = (i64f(m::floor((r_6966.clone().next() * 128.0))) as f64); let t4: f64 = (i64f(m::floor((r_6966.clone().next() * 35.0))) as f64); let t5: f64 = (0.4 + (r_6966.clone().next() * 0.6)); let t6: f64 = (r_6966.clone().next() * 6.28); let t7: bool = (r_6966.clone().next() > 0.86); let t8: f64 = r_6966.clone().next(); R::new(S19 { x_: Cell::new(t3), y_: Cell::new(t4), b_: Cell::new(t5), p_: Cell::new(t6), big_: Cell::new(t7), c_: Cell::new(t8) }) });
            i_3_9723 = i_3_9723 + 1;
        }
        i_4_9724 = 38;;
        'l4: while (i_4_9724 < 90) {
            if ((sc_6963 != 2.0) && (sc_6963 != 11.0)) {
                { let t9 = S_6962.trk_.get(); let t10 = i_4_9724; let t11 = (0.3 + (0.7 * self.f_hsh_84_0((i32f(((i_4_9724 as f64) * 0.31)) | i32i(0))))); t9.set(t10, t11); };
            }
            i_4_9724 = i_4_9724 + 1;
        }
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_weigh_970(&self, S_6940: &R<S6>, sc_6941: f64, dt_6942: f64) {
        let mut i_6943: i64 = 0;
        let mut a_6944: f64 = f64::NAN;
        let mut b_6945: i64 = 0;
        let mut q_6946: i64 = 0;
        let mut i_2_9717: i64 = 0;
        a_6944 = 0.0;
        b_6945 = 0;
        i_6943 = 0;;
        'l1: while (i_6943 < 12) {
            q_6946 = (if ((i_6943 as f64) == sc_6941) { 1 } else { (-1) });;
            { let t0 = S_6940.r_.get(); let t1 = i_6943; let t2 = self.f_clamp_2_0((S_6940.r_.r().get(i_6943) + (((q_6946 as f64) * dt_6942) / 10.0)), 0, 1); t0.set(t1, t2); };
            S_6940.w_.r().set(i_6943, ((S_6940.r_.r().get(i_6943) * S_6940.r_.r().get(i_6943)) * (3.0 - (2.0 * S_6940.r_.r().get(i_6943)))));;
            a_6944 = (a_6944 + S_6940.w_.r().get(i_6943));;
            i_6943 = i_6943 + 1;
        }
        i_2_9717 = 0;;
        'l2: while (i_2_9717 < 12) {
            { let t3 = S_6940.w_.get(); let t4 = i_2_9717; let t5 = t3.get(t4); let t6 = (t5 / { let t7 = a_6944; if tr(t7) { t7 } else { 1.0 } }); t3.set(t4, t6);  };
            i_2_9717 = i_2_9717 + 1;
        }
    }

    fn f_tone_972(&self, S_6951: &R<S6>, n_6952: i64, o_6953: &Arr<f64>) {
        let mut r_6954: f64 = f64::NAN;
        let mut g_6955: f64 = f64::NAN;
        let mut b_6956: f64 = f64::NAN;
        let mut i_6957: i64 = 0;
        let mut j_6958: i64 = 0;
        let mut c_6959: [f64; 3] = <[f64; 3]>::u();
        let mut m_6960: f64 = f64::NAN;
        let mut w_6961: Ta<f64> = <Ta<f64>>::u();
        r_6954 = 1e-7;
        g_6955 = 1e-7;
        b_6956 = 1e-7;
        w_6961 = S_6951.w_.get();
        i_6957 = 0;;
        'l1: while (i_6957 < 12) {
            if (w_6961.get(i_6957) > 0.001) {
                j_6958 = 0;;
                'l2: while (j_6958 < 3) {
                    if (S_6951.dw_.r().get(j_6958) > 0.001) {
                        c_6959 = self.g_PAL_6135.at(i_6957).at(j_6958).get(n_6952);;
                        m_6960 = (w_6961.get(i_6957) * S_6951.dw_.r().get(j_6958));;
                        r_6954 = (r_6954 + (c_6959[0] * m_6960));;
                        g_6955 = (g_6955 + (c_6959[1] * m_6960));;
                        b_6956 = (b_6956 + (c_6959[2] * m_6960));;
                    }
                    j_6958 = j_6958 + 1;
                }
            }
            i_6957 = i_6957 + 1;
        }
        o_6953.set(0, r_6954);;
        o_6953.set(1, g_6955);;
        o_6953.set(2, b_6956);;
    }

    fn f_val_971(&self, L_6947: &Arr<f64>, w_6948: &Ta<f64>) -> f64 {
        let mut s_6949: f64 = f64::NAN;
        let mut i_6950: i64 = 0;
        s_6949 = 1e-9;
        i_6950 = 0;;
        'l1: while (i_6950 < 12) {
            s_6949 = (s_6949 + (L_6947.get(i_6950) * w_6948.get(i_6950)));;
            i_6950 = i_6950 + 1;
        }
        return s_6949;
    }

    fn f_to_949_0(&self, v_6696: f64, g_6697: f64, d_6698: f64) -> f64 {
        return (if (v_6696 < g_6697) { m::min(g_6697, (v_6696 + d_6698)) } else { m::max(g_6697, (v_6696 - d_6698)) });
    }

    fn f_to_949_1(&self, v_6696: f64, g_6697: i64, d_6698: f64) -> f64 {
        return (if (v_6696 < (g_6697 as f64)) { m::min((g_6697 as f64), (v_6696 + d_6698)) } else { m::max((g_6697 as f64), (v_6696 - d_6698)) });
    }

    fn f_step_974(&self, S_6967: &R<S6>, sc_6968: f64, dt_6969: f64, k_6970: &R<S10>, first_6971: bool) {
        let mut i_6972: i64 = 0;
        let mut w_6973: Ta<f64> = <Ta<f64>>::u();
        let mut v_6974: R<S16> = <R<S16>>::u();
        let mut u_6975: f64 = f64::NAN;
        let mut q_6976: [f64; 3] = <[f64; 3]>::u();
        let mut e_6977: f64 = f64::NAN;
        let mut D_6978: f64 = f64::NAN;
        let mut N_6979: f64 = f64::NAN;
        let mut i_2_9725: i64 = 0;
        let mut i_3_9726: i64 = 0;
        let mut q_2_9727: f64 = f64::NAN;
        let mut q_3_9728: f64 = f64::NAN;
        let mut u_2_9729: f64 = f64::NAN;
        let mut u_4_9731: f64 = f64::NAN;
        let mut u_5_9732: f64 = f64::NAN;
        v_6974 = S_6967.v_.get();
        {  let t0 = S_6967.clk_.get(); let t1 = (t0 + dt_6969); S_6967.clk_.set(t1);  };
        {  let t2 = S_6967.el_.get(); let t3 = (t2 + self.f_clamp_2_1((k_6970.el_.get() - S_6967.el_.get()), ((-0.06) * dt_6969), (0.06 * dt_6969))); S_6967.el_.set(t3);  };
        if first_6971 {
            S_6967.el_.set(k_6970.el_.get());;
        }
        e_6977 = S_6967.el_.get();
        D_6978 = self.f_clamp_2_0(((e_6977 - 0.12) / 0.6), 0, 1);
        N_6979 = self.f_clamp_2_0(((0.12 - e_6977) / 0.5), 0, 1);
        S_6967.dw_.r().set(0, D_6978);;
        S_6967.dw_.r().set(1, ((1.0 - D_6978) - N_6979));;
        S_6967.dw_.r().set(2, N_6979);;
        self.f_weigh_970(&S_6967, sc_6968, dt_6969);
        w_6973 = S_6967.w_.get();;
        i_6972 = 0;;
        'l1: while (i_6972 < 11) {
            self.f_tone_972(&S_6967, i_6972, &S_6967.pc_.r().get(i_6972));
            i_6972 = i_6972 + 1;
        }
        {  let t4 = self.f_val_971(&self.g_CTR_6136, &w_6973); v_6974.ctr_.set(t4); };
        {  let t5 = self.f_val_971(&self.g_HAZ_6137, &w_6973); v_6974.haz_.set(t5); };
        {  let t6 = self.f_val_971(&self.g_OVC_6138, &w_6973); v_6974.ovc_.set(t6); };
        {  let t7 = self.f_val_971(&self.g_SUN_6139, &w_6973); v_6974.sun_.set(t7); };
        {  let t8 = self.f_val_971(&self.g_STA_6140, &w_6973); v_6974.sta_.set(t8); };
        {  let t9 = self.f_val_971(&self.g_STR_6141, &w_6973); v_6974.str_.set(t9); };
        v_6974.stm_.set(w_6973.get(11));;
        v_6974.halo_.set(v_6974.sun_.get());;
        v_6974.w0_.set(w_6973.get(0));;
        v_6974.w2_.set(w_6973.get(2));;
        v_6974.w11_.set(w_6973.get(11));;
        v_6974.hzr_.set((((w_6973.get(4) * 0.3) + (w_6973.get(11) * 0.05)) + (w_6973.get(6) * 0.08)));;
        {  let t10 = v_6974.wind_.get(); let t11 = (t10 + (((k_6970.wind_.get() - v_6974.wind_.get()) * dt_6969) * 0.5)); v_6974.wind_.set(t11);  };
        S_6967.wp_.set((w_6973.get(1) * (1.0 - (0.45 * N_6979))));;
        S_6967.wf_.set(w_6973.get(4));;
        S_6967.wW_.set((w_6973.get(2) + (w_6973.get(11) * 0.5)));;
        {  let t12 = S_6967.cx_.get(); let t13 = (t12 + (dt_6969 * (1.3 + (v_6974.wind_.get() * 0.03)))); S_6967.cx_.set(t13);  };
        {  let t14 = S_6967.sx_.get(); let t15 = (t14 + (dt_6969 * (7.0 + (v_6974.wind_.get() * 1.1)))); S_6967.sx_.set(t15);  };
        S_6967.rip_.set((((S_6967.rip_.get() - (dt_6969 * (0.015 + (v_6974.wind_.get() * 0.0042)))) + 1.0) % 1.0));;
        S_6967.heave_.set((m::sin((S_6967.clk_.get() * 0.21)) * 3.4));;
        q_6976 = [252.0, 252.0, 255.0];;
        i_2_9725 = 0;;
        'l2: while (i_2_9725 < 3) {
            u_6975 = (((D_6978 * vg(&q_6976, i_2_9725)) + (((1.0 - D_6978) - N_6979) * vg(&([250.0, 226.0, 236.0]), i_2_9725))) + (N_6979 * vg(&([178.0, 184.0, 236.0]), i_2_9725)));;
            S_6967.ice_.r().at(0).set(i_2_9725, (u_6975 + ((S_6967.pc_.r().at(2).get(i_2_9725) - u_6975) * 0.16)));;
            u_2_9729 = (((D_6978 * vg(&([206.0, 184.0, 220.0]), i_2_9725)) + (((1.0 - D_6978) - N_6979) * vg(&([136.0, 104.0, 160.0]), i_2_9725))) + (N_6979 * vg(&([86.0, 86.0, 150.0]), i_2_9725)));;
            S_6967.ice_.r().at(1).set(i_2_9725, (u_2_9729 + ((S_6967.pc_.r().at(7).get(i_2_9725) - u_2_9729) * 0.22)));;
            i_2_9725 = i_2_9725 + 1;
        }
        {  let t16 = self.f_to_949_0(S_6967.cov_.get(), (self.g_COV_6142.getf(sc_6968) * (if first_6971 { 1.0 } else { (if (w_6973.getf(sc_6968) > 0.35) { 1.0 } else { 0.2 }) })), (dt_6969 * 0.075)); S_6967.cov_.set(t16); };
        if (((self.g_COV_6142.getf(sc_6968) == 0.0) && (N_6979 > 0.5)) && ((sc_6968 < 2.0) || (sc_6968 == 10.0))) {
            {  let t17 = self.f_to_949_0(S_6967.cov_.get(), 0.27, (dt_6969 * 0.09)); S_6967.cov_.set(t17); };
        }
        {  let t18 = self.f_to_949_1(S_6967.damp_.get(), (if (sc_6968 == 5.0) { 1 } else { 0 }), (dt_6969 * (if (sc_6968 == 5.0) { 0.09 } else { 0.07 }))); S_6967.damp_.set(t18); };
        i_3_9726 = 0;;
        'l3: while (i_3_9726 < self.g_DAMP_6171.len()) {
            u_4_9731 = (((S_6967.clk_.get() + ((i_3_9726 as f64) * 7.3)) % 34.0) / 34.0);;
            q_2_9727 = m::min(1.05, (0.25 + (u_4_9731 * 1.2)));;
            S_6967.dl_.r().set(i_3_9726, (S_6967.damp_.get() * (if (u_4_9731 > 0.93) { (q_2_9727 * (1.0 - ((u_4_9731 - 0.93) * 10.0))) } else { q_2_9727 })));;
            i_3_9726 = i_3_9726 + 1;
        }
        {  let t19 = self.f_to_949_1(S_6967.heap_.get(), (if ((sc_6968 == 6.0) && (w_6973.get(6) > 0.4)) { 1 } else { 0 }), (dt_6969 * 0.07)); S_6967.heap_.set(t19); };
        {  let t20 = self.f_to_949_1(S_6967.bank_.get(), (if (((sc_6968 == 11.0) && (m::abs(S_6967.R_.r().v_.get()) < 0.2)) && (w_6973.get(11) > 0.5)) { 1 } else { 0 }), (dt_6969 * (if (m::abs(S_6967.R_.r().v_.get()) > 0.2) { 0.6 } else { 0.09 }))); S_6967.bank_.set(t20); };
        u_5_9732 = (S_6967.clk_.get() % 6.6);;
        if ((u_5_9732 < dt_6969) && !first_6971) {
            S_6967.gk_.set(((S_6967.gk_.get() + 1.0) % 3.0));;
        }
        S_6967.gl_.set((if (u_5_9732 < 1.8) { (m::pow(m::sin(((u_5_9732 / 1.8) * 3.141592653589793)), 1.4) * (0.75 + (0.25 * m::sin((u_5_9732 * 7.0))))) } else { 0.0 }));;
        q_3_9728 = m::max(m::max(m::max((1.0 - D_6978), (w_6973.get(4) * (0.9 - (0.42 * D_6978)))), w_6973.get(11)), (w_6973.get(8) * 0.5));;
        if ((((w_6973.get(0) + w_6973.get(10)) > 0.5) && (N_6979 < 0.5)) && (D_6978 < 0.9)) {
            q_3_9728 = (q_3_9728 * 0.75);;
        }
        {  let t21 = self.f_to_949_0(S_6967.lamp_.get(), (if (q_3_9728 > 0.35) { q_3_9728 } else { 0.0 }), (dt_6969 * 0.8)); S_6967.lamp_.set(t21); };
        if first_6971 {
            S_6967.lamp_.set((if (q_3_9728 > 0.35) { q_3_9728 } else { 0.0 }));;
        }
        S_6967.airy_.set((((0.06 + (w_6973.get(4) * 0.5)) + (w_6973.get(11) * 0.4)) + (w_6973.get(6) * 0.15)));;
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_rover_950(&self, S_6699: &R<S6>, dt_6700: f64, sc_6701: f64, first_6702: bool) {
        let mut R_6703: R<S17> = <R<S17>>::u();
        let mut key_6704: f64 = f64::NAN;
        let mut L_6705: Arr<R<S20>> = <Arr<R<S20>>>::u();
        let mut j_6706: R<S20> = <R<S20>>::u();
        let mut hd_6707: f64 = f64::NAN;
        let mut hp_6708: f64 = f64::NAN;
        let mut hand_6709: [f64; 2] = <[f64; 2]>::u();
        let mut fold_6710: i64 = 0;
        let mut v_6711: f64 = f64::NAN;
        let mut slip_6712: i64 = 0;
        let mut i_6713: i64 = 0;
        let mut x_6714: i64 = 0;
        let mut act_6715: Sym = Sym(0);
        let mut x_3_9633: i64 = 0;
        R_6703 = S_6699.R_.get();
        key_6704 = ((sc_6701 * 3.0) + ((if (S_6699.dw_.r().get(0) > 0.5) { 0 } else { (if (S_6699.dw_.r().get(1) > 0.45) { 1 } else { 2 }) }) as f64));
        L_6705 = self.g_JOB_6216.atf(sc_6701).dg(self.st.char_at(Sym(138), (key_6704 % 3.0)));
        hd_6707 = 0.6;
        hp_6708 = 0.0;
        hand_6709 = self.g_STOW_6217;
        fold_6710 = 0;
        v_6711 = 0.0;
        slip_6712 = 0;
        if !same(R_6703.key_.get(), key_6704) {
            R_6703.key_.set(key_6704);;
            R_6703.n_.set(0.0);;
            R_6703.u_.set(1e-9);;
        }
        if first_6702 {
            R_6703.x_.set((L_6705.at(0)._1_.get() + 1e-7));;
            R_6703.n_.set((1.0 % (L_6705.len() as f64)));;
        }
        j_6706 = L_6705.getf(R_6703.n_.get());;
        {  let t0 = R_6703.u_.get(); let t1 = (t0 + dt_6700); R_6703.u_.set(t1);  };
        act_6715 = j_6706._0_.get();
        if (((act_6715 == Sym(139)) || (act_6715 == Sym(140))) || (act_6715 == Sym(141))) {
            if ((R_6703.fold_.get() < 0.02) && ((m::abs((R_6703.hx_.get() - self.g_STOW_6217[0])) + m::abs((R_6703.hy_.get() - self.g_STOW_6217[1]))) < 0.6)) {
                v_6711 = (self.f_clamp_2_0(((j_6706._1_.get() - R_6703.x_.get()) * 1.4), (-1), 1) * (if (act_6715 == Sym(139)) { 6.0 } else { (if (act_6715 == Sym(140)) { 3.4 } else { 4.0 }) }));;
                if (act_6715 == Sym(141)) {
                    slip_6712 = (if (m::sin((R_6703.u_.get() * 1.15)) > 0.15) { 1 } else { 0 });;
                    if (slip_6712 != 0) {
                        v_6711 = (v_6711 * 0.12);;
                    }
                }
            }
            hd_6707 = (if (j_6706._1_.get() > R_6703.x_.get()) { 0.9 } else { (-0.9) });;
            if (m::abs((j_6706._1_.get() - R_6703.x_.get())) < 0.5) {
                R_6703.n_.set(((R_6703.n_.get() + 1.0) % (L_6705.len() as f64)));;
                R_6703.u_.set(1e-9);;
            }
        } else {
            if (act_6715 == Sym(142)) {
                hd_6707 = (m::sin((R_6703.u_.get() * 1.5)) * 1.05);;
            } else {
                if (act_6715 == Sym(143)) {
                    hp_6708 = 1.0;;
                    hd_6707 = (m::sin((R_6703.u_.get() * 0.5)) * 1.0);;
                } else {
                    if (act_6715 == Sym(144)) {
                        hd_6707 = -1.0;;
                        hp_6708 = 0.1;;
                    } else {
                        if (act_6715 == Sym(145)) {
                            hd_6707 = -1.0;;
                            hp_6708 = 0.45;;
                        } else {
                            if (act_6715 == Sym(146)) {
                                hand_6709 = (if (R_6703.u_.get() < (j_6706._2_.get() - 1.4)) { self.g_DRL_6218 } else { self.g_STOW_6217 });;
                                hd_6707 = 1.0;;
                                hp_6708 = (-0.6);;
                            } else {
                                if (act_6715 == Sym(147)) {
                                    hand_6709 = (if (R_6703.u_.get() < (j_6706._2_.get() - 1.5)) { self.g_TCH_6219 } else { self.g_STOW_6217 });;
                                    hd_6707 = 1.0;;
                                } else {
                                    if (act_6715 == Sym(148)) {
                                        hd_6707 = ((if (m::sin((R_6703.u_.get() * 0.32)) > 0.0) { (-1) } else { 1 }) as f64);;
                                    } else {
                                        if (act_6715 == Sym(149)) {
                                            fold_6710 = 1;;
                                            hd_6707 = 1.0;;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if (R_6703.u_.get() > j_6706._2_.get()) {
                R_6703.n_.set(((R_6703.n_.get() + 1.0) % (L_6705.len() as f64)));;
                R_6703.u_.set(1e-9);;
            }
        }
        {  let t2 = self.f_to_949_0(R_6703.v_.get(), v_6711, (dt_6700 * 7.0)); R_6703.v_.set(t2); };
        {  let t3 = R_6703.x_.get(); let t4 = (t3 + (R_6703.v_.get() * dt_6700)); R_6703.x_.set(t4);  };
        {  let t5 = R_6703.w_.get(); let t6 = (t5 + ((R_6703.v_.get() + ((if (slip_6712 != 0) { (if (j_6706._1_.get() > R_6703.x_.get()) { 7 } else { (-7) }) } else { 0 }) as f64)) * dt_6700)); R_6703.w_.set(t6);  };
        {  let t7 = self.f_to_949_1(R_6703.slip_.get(), slip_6712, (dt_6700 * 4.0)); R_6703.slip_.set(t7); };
        {  let t8 = self.f_to_949_0(R_6703.hd_.get(), hd_6707, (dt_6700 * 2.4)); R_6703.hd_.set(t8); };
        {  let t9 = self.f_to_949_0(R_6703.hp_.get(), hp_6708, (dt_6700 * 1.8)); R_6703.hp_.set(t9); };
        {  let t10 = self.f_to_949_1(R_6703.fold_.get(), fold_6710, (dt_6700 * 0.7)); R_6703.fold_.set(t10); };
        {  let t11 = self.f_to_949_0(R_6703.hx_.get(), hand_6709[0], (dt_6700 * 5.0)); R_6703.hx_.set(t11); };
        {  let t12 = self.f_to_949_0(R_6703.hy_.get(), hand_6709[1], (dt_6700 * 6.0)); R_6703.hy_.set(t12); };
        if first_6702 {
            R_6703.fold_.set((fold_6710 as f64));;
            R_6703.hx_.set(hand_6709[0]);;
            R_6703.hy_.set(hand_6709[1]);;
            R_6703.hd_.set(hd_6707);;
            R_6703.hp_.set(hp_6708);;
        }
        {  let t13 = (if ((act_6715 == Sym(146)) && (m::abs((R_6703.hy_.get() - self.g_DRL_6218[1])) < 0.5)) { self.f_to_949_1(R_6703.bite_.get(), 1, (dt_6700 * 2.0)) } else { self.f_to_949_1(R_6703.bite_.get(), 0, (dt_6700 * 3.0)) }); R_6703.bite_.set(t13); };
        if (R_6703.bite_.get() > 0.9) {
            S_6699.cut_.set(m::min(1.0, (S_6699.cut_.get() + (dt_6700 * 0.12))));;
        } else {
            S_6699.cut_.set(m::max(0.0, (S_6699.cut_.get() - (dt_6700 * (0.03 + (S_6699.v_.r().str_.get() * 0.05))))));;
        }
        if (R_6703.bite_.get() > 0.5) {
            S_6699.cutx_.set((R_6703.x_.get() + self.g_DRL_6218[0]));;
        }
        i_6713 = (-1);;
        'l1: while (i_6713 < 2) {
            x_6714 = i64f(m::round((R_6703.x_.get() + ((i_6713 * 8) as f64))));;
            if (((m::abs(R_6703.v_.get()) > 0.3) && (x_6714 >= 0)) && (x_6714 < 128)) {
                S_6699.trk_.r().seti(x_6714, 1);;
                if (x_6714 < 127) {
                    S_6699.trk_.r().seti((x_6714 + 1), 1);;
                }
            }
            i_6713 = i_6713 + 1;
        }
        x_3_9633 = 0;;
        'l2: while (x_3_9633 < 128) {
            { let t14 = S_6699.trk_.get(); let t15 = x_3_9633; let t16 = m::max(0.0, (S_6699.trk_.r().get(x_3_9633) - ((dt_6700 * ((0.012 + (S_6699.v_.r().str_.get() * 0.05)) + (S_6699.w_.r().get(5) * 0.01))) * (0.4 + (1.2 * self.f_hsh_84_0((i32f(((x_3_9633 as f64) * 0.31)) | i32i(0)))))))); t14.set(t15, t16); };
            x_3_9633 = x_3_9633 + 1;
        }
        {  let t17 = self.f_clamp_2_2((S_6699.dust_.get() + (dt_6700 * (((((S_6699.v_.r().w2_.get() * 0.07) + (S_6699.v_.r().w11_.get() * 0.1)) + (S_6699.w_.r().get(6) * 0.03)) - (S_6699.w_.r().get(0) * 0.012)) + 0.002))), 0, (if ((S_6699.w_.r().get(2) + S_6699.w_.r().get(11)) > 0.4) { 1.0 } else { 0.55 })); S_6699.dust_.set(t17); };
        if (S_6699.near_.get() > 0.5) {
            S_6699.dust_.set(m::max(0.0, (S_6699.dust_.get() - (dt_6700 * 1.3))));;
        }
    }

    fn f_copter_959(&self, S_6814: &R<S6>, dt_6815: f64, sc_6816: f64, first_6817: bool) {
        let mut H_6818: R<S18> = <R<S18>>::u();
        let mut L_6819: Arr<f64> = <Arr<f64>>::u();
        let mut a_6820: [f64; 2] = <[f64; 2]>::u();
        let mut b_6821: [f64; 2] = <[f64; 2]>::u();
        let mut u_6822: f64 = f64::NAN;
        let mut T_6823: f64 = f64::NAN;
        let mut g_6824: f64 = f64::NAN;
        let mut m_6825: f64 = f64::NAN;
        let mut e_6826: f64 = f64::NAN;
        let mut top_6827: f64 = f64::NAN;
        let mut r_6828: f64 = f64::NAN;
        let mut bs_6829: f64 = f64::NAN;
        let mut r_2_9654: f64 = f64::NAN;
        S_6814.H_.r().ph_.set((if (S_6814.H_.r().spin_.get() > 0.02) { (S_6814.H_.r().ph_.get() + (dt_6815 * (3.0 + (S_6814.H_.r().spin_.get() * 14.0)))) } else { 1e-9 }));;
        H_6818 = S_6814.H_.get();
        L_6819 = self.g_TOUR_6234.atf(sc_6816).dg(self.st.char_at(Sym(138), ((if (S_6814.dw_.r().get(0) > 0.5) { 0 } else { (if (S_6814.dw_.r().get(1) > 0.45) { 1 } else { 2 }) }) as f64)));
        if first_6817 {
            H_6818.at_.set(L_6819.get(0));;
            H_6818.x_.set((self.g_PAD_6233.atf(H_6818.at_.get())[0] + 1e-9));;
            H_6818.y_.set((self.g_PAD_6233.atf(H_6818.at_.get())[1] + 1e-9));;
        }
        if (H_6818.go_.get() < 0.0) {
            {  let t0 = H_6818.wait_.get(); let t1 = (t0 + dt_6815); H_6818.wait_.set(t1);  };
            H_6818.spin_.set(m::max(0.0, (H_6818.spin_.get() - (dt_6815 * 0.8))));;
            g_6824 = -1.0;
            if ({ let x_ = H_6818.at_.get(); L_6819.index_by(|y| *y == x_) } < 0) {
                if (H_6818.wait_.get() > 1.0) {
                    g_6824 = L_6819.get(0);;
                }
            } else {
                if (((L_6819.len() > 1) && (H_6818.wait_.get() > self.g_TOUR_6234.atf(sc_6816).w_.get())) && !((sc_6816 == 0.0) && (((S_6814.clk_.get() % 64.0) > 18.0) && ((S_6814.clk_.get() % 64.0) < 53.0)))) {
                    g_6824 = L_6819.getf(((({ let x_ = H_6818.at_.get(); L_6819.index_by(|y| *y == x_) } + 1) as f64) % (L_6819.len() as f64)));;
                }
            }
            if ((g_6824 >= 0.0) && !same(g_6824, H_6818.at_.get())) {
                H_6818.go_.set(g_6824);;
                H_6818.u_.set(1e-9);;
            }
            H_6818.air_.set(1e-9);;
            return;
        }
        {  let t2 = H_6818.u_.get(); let t3 = (t2 + dt_6815); H_6818.u_.set(t3);  };
        H_6818.spin_.set(m::min(1.0, (H_6818.spin_.get() + (dt_6815 * 0.8))));;
        if (H_6818.u_.get() < 1.4) {
            return;
        }
        a_6820 = self.g_PAD_6233.getf(H_6818.at_.get());;
        b_6821 = self.g_PAD_6233.getf(H_6818.go_.get());;
        T_6823 = (3.5 + (m::abs((a_6820[0] - b_6821[0])) / 16.0));;
        u_6822 = self.f_clamp_2_0(((H_6818.u_.get() - 1.4) / T_6823), 0, 1);;
        m_6825 = self.f_clamp_2_0(((u_6822 - 0.18) / 0.64), 0, 1);
        e_6826 = ((m_6825 * m_6825) * (3.0 - (2.0 * m_6825)));
        top_6827 = (if (m::abs((a_6820[0] - b_6821[0])) > 40.0) { 20.0 } else { (m::min(a_6820[1], b_6821[1]) - 9.0) });
        r_6828 = (if (u_6822 < 0.25) { (u_6822 / 0.25) } else { (if (u_6822 > 0.75) { ((1.0 - u_6822) / 0.25) } else { 1.0 }) });
        r_2_9654 = ((r_6828 * r_6828) * (3.0 - (2.0 * r_6828)));;
        H_6818.x_.set((a_6820[0] + ((b_6821[0] - a_6820[0]) * e_6826)));;
        bs_6829 = (if (u_6822 < 0.5) { a_6820[1] } else { b_6821[1] });
        H_6818.y_.set(((bs_6829 + ((top_6827 - bs_6829) * r_2_9654)) + (if (r_2_9654 > 0.9) { (m::sin((S_6814.clk_.get() * 1.7)) * 0.8) } else { 0.0 })));;
        H_6818.air_.set(r_2_9654);;
        if (u_6822 >= 1.0) {
            H_6818.at_.set(H_6818.go_.get());;
            H_6818.go_.set(-1.0);;
            H_6818.wait_.set(1e-9);;
            H_6818.x_.set(b_6821[0]);;
            H_6818.y_.set(b_6821[1]);;
        }
    }

    fn f_rnd_961(&self, S_6851: &R<S6>) -> f64 {
        S_6851.sd_.set(((S_6851.sd_.get() * 16807.0) % 2147483647.0));;
        return (S_6851.sd_.get() / 2147483647.0);
    }

    fn f_grains_965(&self, S_6890: &R<S6>, dt_6891: f64, first_6892: bool) {
        let mut n_6893: [f64; 5] = <[f64; 5]>::u();
        let mut i_6894: i64 = 0;
        let mut q_6895: R<S15> = <R<S15>>::u();
        let mut k_6896: i64 = 0;
        let mut P_6897: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut g_6898: f64 = f64::NAN;
        let mut w_6899: f64 = f64::NAN;
        let mut a_6900: f64 = f64::NAN;
        let mut dx_6901: f64 = f64::NAN;
        let mut i_2_9686: i64 = 0;
        let mut k_2_9687: f64 = f64::NAN;
        let mut q_3_9691: R<S15> = <R<S15>>::u();
        n_6893 = [0.0, 0.0, 0.0, 0.0, 0.0];
        P_6897 = S_6890.P_.get();
        i_6894 = (P_6897.len() - 1);;
        'l1: while (i_6894 >= 0) {
            { let t0 = P_6897.at(i_6894).k_.get(); let t1 = vgf(&n_6893, t0); let n_ = t1 + 1.0; n_6893[t0 as usize] = n_;  };
            i_6894 = i_6894 - 1;
        }
        k_6896 = 0;;
        'l2: while (k_6896 < 5) {
            w_6899 = S_6890.w_.r().getf(self.g_WANT_6241.at(k_6896)[0]);
            a_6900 = (w_6899 * self.g_WANT_6241.at(k_6896)[1]);
            S_6890.ac_.r().set(k_6896, (if (vg(&n_6893, k_6896) < a_6900) { (S_6890.ac_.r().get(k_6896) + ((dt_6891 * self.g_WANT_6241.at(k_6896)[1]) * 0.28)) } else { 0.0 }));;
            'l3: while (if first_6892 { (vg(&n_6893, k_6896) < a_6900) } else { ((S_6890.ac_.r().get(k_6896) >= 1.0) && (vg(&n_6893, k_6896) < a_6900)) }) {
                { let t2 = S_6890.ac_.get(); let t3 = k_6896; let t4 = t2.get(t3); let t5 = (t4 - 1.0); t2.set(t3, t5);  };
                { let t6 = k_6896; let t7 = vg(&n_6893, t6); let n_ = t7 + 1.0; n_6893[t6 as usize] = n_;  };
                q_6895 = { let t8: f64 = (k_6896 as f64); let t9: f64 = ((1e-9 + (self.f_rnd_961(&S_6890) * 150.0)) - 11.0); let t10: f64 = (if first_6892 { ((self.f_rnd_961(&S_6890) * 60.0) + 1e-9) } else { (-2.0 - (self.f_rnd_961(&S_6890) * 4.0)) }); let t11: f64 = (1e-9 + (if (k_6896 == 0) { (6.0 + (self.f_rnd_961(&S_6890) * 5.0)) } else { (if (k_6896 == 1) { 26.0 } else { (if (k_6896 == 2) { (15.0 + (self.f_rnd_961(&S_6890) * 7.0)) } else { (if (k_6896 == 3) { (34.0 + (self.f_rnd_961(&S_6890) * 14.0)) } else { (8.0 + (self.f_rnd_961(&S_6890) * 8.0)) }) }) }) })); let t12: f64 = (self.f_rnd_961(&S_6890) * 6.28); let t13: f64 = 0.0; let t14: f64 = (45.0 + (self.f_rnd_961(&S_6890) * 18.0)); let t15: f64 = (1e-9 + ((self.f_rnd_961(&S_6890) - 0.5) * 5.0)); let t16: f64 = 1e-9; R::new(S15 { k_: Cell::new(t8), x_: Cell::new(t9), y_: Cell::new(t10), v_: Cell::new(t11), p_: Cell::new(t12), b_: Cell::new(t13), g_: Cell::new(t14), u_: Cell::new(t15), l_: Cell::new(t16) }) };;
                if (k_6896 == 4) {
                    q_6895.x_.set((if first_6892 { q_6895.x_.get() } else { -6.0 }));;
                    {  let t17 = (4.0 + (self.f_rnd_961(&S_6890) * 56.0)); q_6895.y_.set(t17); };
                }
                let _ = P_6897.push(q_6895.clone());
            }
            if (S_6890.ac_.r().get(k_6896) > 2.0) {
                S_6890.ac_.r().seti(k_6896, 2);;
            }
            k_6896 = k_6896 + 1;
        }
        i_2_9686 = (P_6897.len() - 1);;
        'l4: while (i_2_9686 >= 0) {
            'c4: {
                q_3_9691 = P_6897.get(i_2_9686);;
                k_2_9687 = q_3_9691.k_.get();;
                g_6898 = q_3_9691.g_.get();;
                if (k_2_9687 == 1.0) {
                    if (q_3_9691.b_.get() >= 3.0) {
                        {  let t18 = q_3_9691.l_.get(); let t19 = (t18 + dt_6891); q_3_9691.l_.set(t19);  };
                        if (q_3_9691.l_.get() > (5.0 + q_3_9691.p_.get())) {
                            let _ = P_6897.splice((i_2_9686 as f64), 1.0, vec![]);
                        }
                        break 'c4;
                    }
                    {  let t20 = q_3_9691.v_.get(); let t21 = (t20 + (19.0 * dt_6891)); q_3_9691.v_.set(t21);  };
                    {  let t22 = q_3_9691.y_.get(); let t23 = (t22 + (q_3_9691.v_.get() * dt_6891)); q_3_9691.y_.set(t23);  };
                    {  let t24 = q_3_9691.x_.get(); let t25 = (t24 + ((q_3_9691.u_.get() * dt_6891) * (if tr(q_3_9691.b_.get()) { 1.6 } else { 0.4 }))); q_3_9691.x_.set(t25);  };
                    dx_6901 = (q_3_9691.x_.get() - S_6890.R_.r().x_.get());
                    if ((((((q_3_9691.b_.get() < 3.0) && (q_3_9691.v_.get() > 0.0)) && (dx_6901 > -12.0)) && (dx_6901 < 8.0)) && (q_3_9691.y_.get() > ((50 - 13) as f64))) && (q_3_9691.y_.get() < ((50 - 7) as f64))) {
                        q_3_9691.y_.set(((50 - 13) as f64));;
                        q_3_9691.v_.set((-13.0 - q_3_9691.p_.get()));;
                        q_3_9691.u_.set((dx_6901 * 0.7));;
                        {  let t26 = q_3_9691.b_.get(); let n_ = t26 + 1.0; q_3_9691.b_.set(n_);  };
                    } else {
                        if (q_3_9691.y_.get() >= g_6898) {
                            q_3_9691.y_.set(g_6898);;
                            {  let t27 = q_3_9691.v_.get(); let t28 = (t27 * (-0.52)); q_3_9691.v_.set(t28);  };
                            {  let t29 = q_3_9691.b_.get(); let n_ = t29 + 1.0; q_3_9691.b_.set(n_);  };
                            if ((q_3_9691.b_.get() >= 3.0) || (m::abs(q_3_9691.v_.get()) < 3.0)) {
                                q_3_9691.b_.set(3.0);;
                                q_3_9691.v_.set(0.0);;
                            }
                        }
                    }
                    break 'c4;
                }
                if (k_2_9687 == 4.0) {
                    {  let t30 = q_3_9691.x_.get(); let t31 = (t30 + (((S_6890.v_.r().wind_.get() * 1.7) + q_3_9691.v_.get()) * dt_6891)); q_3_9691.x_.set(t31);  };
                    {  let t32 = q_3_9691.y_.get(); let t33 = (t32 + (((m::sin((S_6890.clk_.get() + q_3_9691.p_.get())) * dt_6891) * 4.0) + (1.5 * dt_6891))); q_3_9691.y_.set(t33);  };
                    if (q_3_9691.x_.get() > 134.0) {
                        let _ = P_6897.splice((i_2_9686 as f64), 1.0, vec![]);
                    }
                    break 'c4;
                }
                {  let t34 = q_3_9691.y_.get(); let t35 = (t34 + (q_3_9691.v_.get() * dt_6891)); q_3_9691.y_.set(t35);  };
                {  let t36 = q_3_9691.x_.get(); let t37 = (t36 + ((if (k_2_9687 == 0.0) { ((m::sin(((S_6890.clk_.get() * 0.8) + q_3_9691.p_.get())) * 2.4) + 1.0) } else { ((if (k_2_9687 == 2.0) { 4 } else { (-1) }) as f64) }) * dt_6891)); q_3_9691.x_.set(t37);  };
                if (q_3_9691.y_.get() > g_6898) {
                    let _ = P_6897.splice((i_2_9686 as f64), 1.0, vec![]);
                }
            }
            i_2_9686 = i_2_9686 - 1;
        }
    }

    fn f_skyPx_928(&self, S_6406: &R<S6>, sun_6407: f64) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_GD_6173 = self.g_GD_6173.sl();
        let l_g_GU_6174 = self.g_GU_6174.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut r_6408: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut y_6409: i64 = 0;
        let mut x_6410: i64 = 0;
        let mut p_6411: i64 = 0;
        let mut i_6412: i64 = 0;
        let mut c_6413: f64 = f64::NAN;
        let mut t_6414: f64 = f64::NAN;
        let mut L_6415: Ta<f32> = <Ta<f32>>::u();
        let mut f_6416: i64 = 0;
        let mut gl_6417: Arr<f64> = <Arr<f64>>::u();
        let mut gD_6418: f64 = f64::NAN;
        let mut gU_6419: f64 = f64::NAN;
        let mut ov_6420: f64 = f64::NAN;
        let mut st_6421: f64 = f64::NAN;
        let mut off_6423: f64 = f64::NAN;
        let mut o1_6424: i64 = 0;
        let mut a_6425: Arr<f64> = <Arr<f64>>::u();
        let mut b_6426: Arr<f64> = <Arr<f64>>::u();
        let mut R_6427: f64 = f64::NAN;
        let mut G_6428: f64 = f64::NAN;
        let mut B_6429: f64 = f64::NAN;
        let mut y_2_9462: i64 = 0;
        let mut t_2_9463: f64 = f64::NAN;
        let mut t_4_9465: f64 = f64::NAN;
        let mut i_3_9472: i64 = 0;
        let mut c_2_9473: f64 = f64::NAN;
        r_6408 = S_6406.pc_.get();
        L_6415 = S_6406.sl_.get();
        f_6416 = 0;
        gl_6417 = r_6408.get(10);
        gD_6418 = ((sun_6407 * S_6406.dw_.r().get(0)) * 0.75);
        gU_6419 = (((sun_6407 * S_6406.dw_.r().get(1)) * 0.98) * (0.5 + (0.5 * S_6406.v_.r().halo_.get())));
        ov_6420 = S_6406.v_.r().ovc_.get();
        st_6421 = S_6406.v_.r().stm_.get();
        off_6423 = (S_6406.clk_.get() * 1.6);
        o1_6424 = (i32f(off_6423) | i32i(0));
        y_6409 = 0;;
        'l1: while (y_6409 < 40) {
            t_6414 = (((i64f(m::floor(((y_6409 as f64) / 4.0))) as f64) + 0.5) / 10.0);;
            a_6425 = (if (t_6414 < 0.5) { r_6408.get(0) } else { r_6408.get(1) });;
            b_6426 = (if (t_6414 < 0.5) { r_6408.get(1) } else { r_6408.get(2) });;
            t_2_9463 = (if (t_6414 < 0.5) { (t_6414 * 2.0) } else { ((t_6414 * 2.0) - 1.0) });;
            R_6427 = (a_6425.get(0) + ((b_6426.get(0) - a_6425.get(0)) * t_2_9463));
            G_6428 = (a_6425.get(1) + ((b_6426.get(1) - a_6425.get(1)) * t_2_9463));
            B_6429 = (a_6425.get(2) + ((b_6426.get(2) - a_6425.get(2)) * t_2_9463));
            i_6412 = 0;;
            'l2: while (i_6412 < 10) {
                c_6413 = ((i_6412 as f64) / 9.0);;
                c_2_9473 = ((c_6413 * c_6413) * (1.6 - (0.6 * c_6413)));;
                L_6415.set({ let o_ = f_6416; f_6416 = o_ + 1; o_ }, (R_6427 + ((gl_6417.get(0) - R_6427) * c_2_9473)));;
                L_6415.set({ let o_ = f_6416; f_6416 = o_ + 1; o_ }, (G_6428 + ((gl_6417.get(1) - G_6428) * c_2_9473)));;
                L_6415.set({ let o_ = f_6416; f_6416 = o_ + 1; o_ }, (B_6429 + ((gl_6417.get(2) - B_6429) * c_2_9473)));;
                i_6412 = i_6412 + 1;
            }
            y_6409 = y_6409 + 1;
        }
        y_2_9462 = 0;;
        'l3: while (y_2_9462 < 40) {
            x_6410 = 0;;
            'l4: while (x_6410 < 128) {
                'c4: {
                    p_6411 = ((y_2_9462 * 128) + x_6410);;
                    if (l_g_LAY_6144.geti(p_6411) != 0) {
                        break 'c4;
                    }
                    t_4_9465 = ((l_g_GD_6173.get(p_6411) * gD_6418) + (l_g_GU_6174.get(p_6411) * gU_6419));;
                    i_3_9472 = (((y_2_9462 * 10) + (if (t_4_9465 > 0.98) { 9 } else { (i32f((t_4_9465 * 9.2)) | i32i(0)) })) * 3);;
                    p_6411 = (p_6411 * 3);;
                    l_g_fb_5.set(p_6411, L_6415.get(i_3_9472));;
                    l_g_fb_5.set((p_6411 + 1), L_6415.get((i_3_9472 + 1)));;
                    l_g_fb_5.set((p_6411 + 2), L_6415.get((i_3_9472 + 2)));;
                }
                x_6410 = x_6410 + 1;
            }
            y_2_9462 = y_2_9462 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7091: i64 = 0;
        let mut y_2_7092: i64 = 0;
        let mut c_2_7093: Arr<f64> = <Arr<f64>>::u();
        x_2_7091 = i64f(m::floor(x_367));;
        y_2_7092 = i64f(m::floor(y_368));;
        if (((((x_2_7091 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7091 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7092 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7092 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7093 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7092 * 128) + x_2_7091) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7093.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7093.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7093.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7093.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7093.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7093.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_starPx_935(&self, S_6508: &R<S6>, a_6509: f64) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let mut i_6510: i64 = 0;
        let mut s_6511: R<S19> = <R<S19>>::u();
        let mut b_6512: f64 = f64::NAN;
        i_6510 = 0;
        'l1: while (i_6510 < S_6508.star_.r().len()) {
            'c1: {
                s_6511 = S_6508.star_.r().get(i_6510);
                b_6512 = ((a_6509 * s_6511.b_.get()) * (0.78 + (0.22 * m::sin(((S_6508.clk_.get() * 0.8) + s_6511.p_.get())))));
                if (l_g_LAY_6144.getif(((s_6511.y_.get() * 128.0) + s_6511.x_.get())) != 0) {
                    break 'c1;
                }
                self.f_px_20_0(s_6511.x_.get(), s_6511.y_.get(), &(if (s_6511.c_.get() > 0.6) { Arr::of(vec![255.0, 220.0, 180.0]) } else { Arr::of(vec![220.0, 232.0, 255.0]) }), b_6512);
                if (s_6511.big_.get() && (s_6511.x_.get() > 62.0)) {
                    self.f_px_20_0((s_6511.x_.get() + 1.0), s_6511.y_.get(), &Arr::of(vec![168.0, 184.0, 240.0]), (b_6512 * 0.3));
                    self.f_px_20_0((s_6511.x_.get() - 1.0), s_6511.y_.get(), &Arr::of(vec![168.0, 184.0, 240.0]), (b_6512 * 0.3));
                }
            }
            i_6510 = i_6510 + 1;
        }
    }

    fn f_skyAt2_937(&self, x_6524: i64, y_6525: i64) -> bool {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        return (((((x_6524 >= 0) && (x_6524 < 128)) && (y_6525 >= 0)) && (y_6525 < 64)) && !(l_g_LAY_6144.geti(((y_6525 * 128) + x_6524)) != 0));
    }

    fn f_px_20_1(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7091: i64 = 0;
        let mut y_2_7092: i64 = 0;
        let mut c_2_7093: Arr<f64> = <Arr<f64>>::u();
        x_2_7091 = x_367;;
        y_2_7092 = y_368;;
        if (((((x_2_7091 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7091 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7092 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7092 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7093 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7092 * 128) + x_2_7091) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7093.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7093.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7093.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7093.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7093.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7093.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_streakPx_939(&self, S_6539: &R<S6>) {
        let mut q_6540: f64 = f64::NAN;
        let mut a_6541: f64 = f64::NAN;
        let mut n_6542: i64 = 0;
        let mut x_6543: f64 = f64::NAN;
        let mut y_6544: f64 = f64::NAN;
        let mut i_6545: i64 = 0;
        let mut X_6546: i64 = 0;
        let mut Y_6547: i64 = 0;
        q_6540 = ((S_6539.clk_.get() % 27.0) - 9.0);
        if ((q_6540 < 0.0) || (q_6540 > 1.5)) {
            return;
        }
        a_6541 = ((m::sin(((q_6540 / 1.5) * 3.141592653589793)) * S_6539.v_.r().sta_.get()) * S_6539.dw_.r().get(2));
        n_6542 = (i64f(m::floor((S_6539.clk_.get() / 27.0))) % 3);
        x_6543 = (vg(&([70.0, 96.0, 22.0]), n_6542) + (q_6540 * vg(&([-22.0, -26.0, 24.0]), n_6542)));
        y_6544 = (((4 + (n_6542 * 2)) as f64) + (q_6540 * 7.0));
        i_6545 = 0;;
        'l1: while (i_6545 < 10) {
            X_6546 = i64f(m::round((x_6543 + ((i_6545 * (if (n_6542 < 2) { 1 } else { (-1) })) as f64))));
            Y_6547 = i64f(m::round((y_6544 - ((i_6545 as f64) * 0.3))));
            if self.f_skyAt2_937(X_6546, Y_6547) {
                self.f_px_20_1(X_6546, Y_6547, &(if (i_6545 < 2) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![255.0, 216.0, 160.0]) }), (a_6541 * (1.0 - ((i_6545 as f64) / 10.0))));
            }
            i_6545 = i_6545 + 1;
        }
    }

    fn f_moons_936(&self, S_6513: &R<S6>, a_6514: f64) {
        let mut x_6515: i64 = 0;
        let mut y_6516: i64 = 0;
        let mut i_6517: i64 = 0;
        let mut j_6518: i64 = 0;
        let mut c_6519: Sym = Sym(0);
        let mut h_6520: Arr<f64> = <Arr<f64>>::u();
        let mut m_6521: Arr<f64> = <Arr<f64>>::u();
        let mut d_6522: Arr<f64> = <Arr<f64>>::u();
        let mut r_6523: f64 = f64::NAN;
        let mut j_2_9532: i64 = 0;
        let mut i_3_9534: i64 = 0;
        x_6515 = i64f(m::round(((((S_6513.clk_.get() * 0.35) + 82.0) % 150.0) - 14.0)));
        y_6516 = i64f(m::round((6.0 + (m::sq((((x_6515 - 74) as f64) / 74.0)) * 30.0))));
        h_6520 = Arr::<f64>::of(vec![236.0, 226.0, 226.0]);
        m_6521 = Arr::<f64>::of(vec![176.0, 164.0, 190.0]);
        d_6522 = Arr::<f64>::of(vec![112.0, 104.0, 146.0]);
        if (a_6514 < 0.02) {
            return;
        }
        j_6518 = (-4);;
        'l1: while (j_6518 < 9) {
            i_6517 = (-4);;
            'l2: while (i_6517 < 9) {
                r_6523 = m::sqrt(((((i_6517 - 2) * (i_6517 - 2)) + ((j_6518 - 2) * (j_6518 - 2))) as f64));
                if ((r_6523 < 6.5) && self.f_skyAt2_937((x_6515 + i_6517), (y_6516 + j_6518))) {
                    self.f_px_20_1((x_6515 + i_6517), (y_6516 + j_6518), &Arr::of(vec![168.0, 164.0, 224.0]), ((a_6514 * (1.0 - (r_6523 / 6.5))) * 0.4));
                }
                i_6517 = i_6517 + 1;
            }
            j_6518 = j_6518 + 1;
        }
        j_2_9532 = 0;;
        'l3: while (j_2_9532 < 5) {
            i_3_9534 = 0;;
            'l4: while (i_3_9534 < 5) {
                c_6519 = self.st.char_at(self.g_PHO_6193.get(j_2_9532), (i_3_9534 as f64));;
                if ((c_6519 != Sym(48)) && self.f_skyAt2_937((x_6515 + i_3_9534), (y_6516 + j_2_9532))) {
                    self.f_px_20_1((x_6515 + i_3_9534), (y_6516 + j_2_9532), &(if (c_6519 == Sym(106)) { h_6520.clone() } else { (if (c_6519 == Sym(111)) { m_6521.clone() } else { d_6522.clone() }) }), a_6514);
                }
                i_3_9534 = i_3_9534 + 1;
            }
            j_2_9532 = j_2_9532 + 1;
        }
        self.f_px_20_1(50, 21, &Arr::of(vec![244.0, 236.0, 255.0]), a_6514);
        self.f_px_20_1(51, 21, &Arr::of(vec![216.0, 208.0, 240.0]), (a_6514 * 0.8));
        self.f_px_20_1(50, 22, &Arr::of(vec![192.0, 184.0, 224.0]), (a_6514 * 0.6));
    }

    fn f_sunPx_938(&self, S_6526: &R<S6>, a_6527: f64) {
        let mut u_6528: f64 = f64::NAN;
        let mut x_6529: f64 = f64::NAN;
        let mut y_6530: f64 = f64::NAN;
        let mut r_6531: f64 = f64::NAN;
        let mut i_6532: i64 = 0;
        let mut j_6533: i64 = 0;
        let mut X_6534: i64 = 0;
        let mut Y_6535: i64 = 0;
        let mut d_6536: f64 = f64::NAN;
        let mut q_6538: f64 = f64::NAN;
        let mut X_2_9537: i64 = 0;
        let mut Y_2_9538: i64 = 0;
        let mut j_2_9539: i64 = 0;
        let mut i_3_9541: i64 = 0;
        let mut d_3_9543: f64 = f64::NAN;
        u_6528 = (S_6526.dw_.r().get(1) + S_6526.dw_.r().get(2));
        x_6529 = (74.0 + (((30 - 74) as f64) * m::min(1.0, u_6528)));
        y_6530 = ((8.0 + ((25.0 * m::min(1.0, u_6528)) * (0.4 + (0.6 * m::min(1.0, u_6528))))) + (S_6526.dw_.r().get(2) * 12.0));
        r_6531 = 2.6;
        X_6534 = i64f(m::floor(x_6529));
        Y_6535 = i64f(m::floor(y_6530));
        q_6538 = ((S_6526.clk_.get() % 46.0) - 6.0);
        if ((a_6527 < 0.02) || (S_6526.dw_.r().get(2) > 0.97)) {
            return;
        }
        j_6533 = (-4);;
        'l1: while (j_6533 < 5) {
            i_6532 = (-4);;
            'l2: while (i_6532 < 5) {
                d_6536 = ((r_6531 + 0.5) - m::sqrt((((((X_6534 + i_6532) as f64) - x_6529) * (((X_6534 + i_6532) as f64) - x_6529)) + ((((Y_6535 + j_6533) as f64) - y_6530) * (((Y_6535 + j_6533) as f64) - y_6530)))));;
                if ((d_6536 > 0.0) && self.f_skyAt2_937((X_6534 + i_6532), (Y_6535 + j_6533))) {
                    self.f_px_20_1((X_6534 + i_6532), (Y_6535 + j_6533), &Arr::of(vec![255.0, 255.0, 255.0]), (a_6527 * m::min(1.0, d_6536)));
                }
                i_6532 = i_6532 + 1;
            }
            j_6533 = j_6533 + 1;
        }
        if ((((S_6526.v_.r().w0_.get() > 0.9) && (S_6526.dw_.r().get(0) > 0.95)) && (q_6538 > 0.0)) && (q_6538 < 9.0)) {
            X_2_9537 = i64f(m::round((66.0 + (q_6538 * 1.8))));;
            Y_2_9538 = i64f(m::round((11.6 - (q_6538 * 0.42))));;
            j_2_9539 = 0;;
            'l3: while (j_2_9539 < 2) {
                i_3_9541 = 0;;
                'l4: while (i_3_9541 < 3) {
                    if ((i_3_9541 + j_2_9539) != 3) {
                        d_3_9543 = m::sqrt((((((X_2_9537 + i_3_9541) as f64) - x_6529) * (((X_2_9537 + i_3_9541) as f64) - x_6529)) + ((((Y_2_9538 + j_2_9539) as f64) - y_6530) * (((Y_2_9538 + j_2_9539) as f64) - y_6530))));;
                        if (d_3_9543 < 3.3) {
                            self.f_px_20_1((X_2_9537 + i_3_9541), (Y_2_9538 + j_2_9539), &Arr::of(vec![140.0, 92.0, 100.0]), a_6527);
                        }
                    }
                    i_3_9541 = i_3_9541 + 1;
                }
                j_2_9539 = j_2_9539 + 1;
            }
        }
    }

    fn f_overPx_929(&self, S_6430: &R<S6>, a_6431: f64, low_6432: bool) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cl_6433: Arr<f64> = <Arr<f64>>::u();
        let mut cd_6434: Arr<f64> = <Arr<f64>>::u();
        let mut x_6435: i64 = 0;
        let mut y_6436: i64 = 0;
        let mut p_6437: i64 = 0;
        let mut n_6438: f64 = f64::NAN;
        let mut q_6439: f64 = f64::NAN;
        let mut off_6440: f64 = f64::NAN;
        let mut o1_6441: i64 = 0;
        let mut o2_6442: i64 = 0;
        let mut e_6443: f64 = f64::NAN;
        let mut c_6444: Arr<f64> = <Arr<f64>>::u();
        let mut m_6445: f64 = f64::NAN;
        cl_6433 = S_6430.pc_.r().get(8);
        cd_6434 = S_6430.pc_.r().get(9);
        off_6440 = (25600.0 - (S_6430.clk_.get() * 2.2));
        o1_6441 = i64f(m::floor(off_6440));
        o2_6442 = i64f(m::floor(((off_6440 * 0.5) + 90.0)));
        y_6436 = 0;;
        'l1: while (y_6436 < 34) {
            e_6443 = (a_6431 * (if (y_6436 < 24) { 1.0 } else { (((34 - y_6436) as f64) / 10.0) }));;
            x_6435 = 0;;
            'l2: while (x_6435 < 128) {
                'c2: {
                    if (l_g_LAY_6144.geti(((y_6436 * 128) + x_6435)) != 0) {
                        break 'c2;
                    }
                    n_6438 = (((self.g_NC_6155.r().get(((y_6436 * 256) + (i32i(((x_6435 + o1_6441) + (y_6436 * 2))) & i32i(255)))) * 0.72) + (self.g_NC_6155.r().get((((i32i(((y_6436 * 2) + 20)) & i32i(63)) * 256) + (i32i(((x_6435 + o2_6442) + (y_6436 * 3))) & i32i(255)))) * 0.28)) + (if (y_6436 < 20) { 0.0 } else { (((-(y_6436 - 20)) as f64) * 0.006) }));;
                    q_6439 = (if (n_6438 > 0.62) { 0.5 } else { (if (n_6438 > 0.52) { 0.24 } else { (if (n_6438 > 0.41) { 0.0 } else { (if (n_6438 > 0.31) { (-0.34) } else { (-0.62) }) }) }) });;
                    if (q_6439 == 0.0) {
                        break 'c2;
                    }
                    if (low_6432 && (q_6439 < 0.0)) {
                        q_6439 = (q_6439 * 1.25);;
                    }
                    p_6437 = (((y_6436 * 128) + x_6435) * 3);;
                    c_6444 = (if (q_6439 > 0.0) { cl_6433.clone() } else { cd_6434.clone() });
                    m_6445 = m::min(1.0, ((if (q_6439 > 0.0) { q_6439 } else { (-q_6439) }) * e_6443));
                    { let t0 = p_6437; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6444.get(0) - (l_g_fb_5.geti(p_6437) as f64)) * m_6445)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (p_6437 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6444.get(1) - (l_g_fb_5.geti((p_6437 + 1)) as f64)) * m_6445)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (p_6437 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6444.get(2) - (l_g_fb_5.geti((p_6437 + 2)) as f64)) * m_6445)); l_g_fb_5.set(t6, t8);  };
                }
                x_6435 = x_6435 + 1;
            }
            y_6436 = y_6436 + 1;
        }
    }

    fn f_cirrusPx_930(&self, S_6446: &R<S6>, w_6447: f64) {
        let l_g_CIR_6175 = self.g_CIR_6175.sl();
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cl_6448: Arr<f64> = <Arr<f64>>::u();
        let mut cd_6449: Arr<f64> = <Arr<f64>>::u();
        let mut o_6450: i64 = 0;
        let mut x_6451: i64 = 0;
        let mut y_6452: i64 = 0;
        let mut v_6453: i64 = 0;
        let mut t_6454: i64 = 0;
        let mut p_6455: i64 = 0;
        let mut a_6456: f64 = f64::NAN;
        let mut k_6457: i64 = 0;
        let mut base_6458: Arr<f64> = <Arr<f64>>::u();
        let mut m_6459: f64 = f64::NAN;
        cl_6448 = S_6446.pc_.r().get(8);
        cd_6449 = S_6446.pc_.r().get(9);
        o_6450 = i64f(m::floor(S_6446.cx_.get()));
        k_6457 = i64f(m::floor((w_6447 * 62.0)));
        base_6458 = S_6446.pc_.r().get(2);
        y_6452 = 0;;
        'l1: while (y_6452 < 26) {
            x_6451 = 0;;
            'l2: while (x_6451 < 128) {
                'c2: {
                    v_6453 = l_g_CIR_6175.geti(((y_6452 * 256) + (i32i((x_6451 + o_6450)) & i32i(255))));;
                    if ((!(v_6453 != 0) || ((i32i(v_6453) >> (2 & 31)) >= k_6457)) || (l_g_LAY_6144.geti(((y_6452 * 128) + x_6451)) != 0)) {
                        break 'c2;
                    }
                    t_6454 = (i32i(v_6453) & i32i(3));;
                    a_6456 = (if (t_6454 == 1) { 0.0 } else { (if (t_6454 == 2) { 0.45 } else { 0.85 }) });;
                    p_6455 = (((y_6452 * 128) + x_6451) * 3);;
                    m_6459 = (0.94 - (0.2 * self.f_clamp_2_0((((74 - x_6451) as f64) / 26.0), 0, 1)));
                    { let t0 = p_6455; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((cl_6448.get(0) + ((cd_6449.get(0) - cl_6448.get(0)) * a_6456)) - (l_g_fb_5.geti(p_6455) as f64)) * m_6459)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (p_6455 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((cl_6448.get(1) + ((cd_6449.get(1) - cl_6448.get(1)) * a_6456)) - (l_g_fb_5.geti((p_6455 + 1)) as f64)) * m_6459)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (p_6455 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((cl_6448.get(2) + ((cd_6449.get(2) - cl_6448.get(2)) * a_6456)) - (l_g_fb_5.geti((p_6455 + 2)) as f64)) * m_6459)); l_g_fb_5.set(t6, t8);  };
                }
                x_6451 = x_6451 + 1;
            }
            y_6452 = y_6452 + 1;
        }
    }

    fn f_pelPx_927(&self, S_6396: &R<S6>, w_6397: f64) {
        let l_g_PEL_6176 = self.g_PEL_6176.sl();
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cl_6398: Arr<f64> = <Arr<f64>>::u();
        let mut cd_6399: Arr<f64> = <Arr<f64>>::u();
        let mut x_6400: i64 = 0;
        let mut y_6401: i64 = 0;
        let mut v_6402: i64 = 0;
        let mut a_6403: f64 = f64::NAN;
        let mut p_6404: i64 = 0;
        let mut o_6405: i64 = 0;
        cl_6398 = S_6396.pc_.r().get(8);
        cd_6399 = S_6396.pc_.r().get(9);
        o_6405 = i64f(m::round(((1.0 - w_6397) * 80.0)));
        y_6401 = 0;;
        'l1: while (y_6401 < 17) {
            x_6400 = 54;;
            'l2: while (x_6400 < 119) {
                'c2: {
                    v_6402 = l_g_PEL_6176.geti(((y_6401 * 128) + x_6400));;
                    if ((!(v_6402 != 0) || ((x_6400 + o_6405) > 127)) || (l_g_LAY_6144.geti((((y_6401 * 128) + x_6400) + o_6405)) != 0)) {
                        break 'c2;
                    }
                    a_6403 = (if (v_6402 == 1) { 0.0 } else { (if (v_6402 == 2) { 0.4 } else { 0.85 }) });;
                    p_6404 = ((((y_6401 * 128) + x_6400) + o_6405) * 3);;
                    l_g_fb_5.set(p_6404, (cl_6398.get(0) + ((cd_6399.get(0) - cl_6398.get(0)) * a_6403)));;
                    l_g_fb_5.set((p_6404 + 1), (cl_6398.get(1) + ((cd_6399.get(1) - cl_6398.get(1)) * a_6403)));;
                    l_g_fb_5.set((p_6404 + 2), (cl_6398.get(2) + ((cd_6399.get(2) - cl_6398.get(2)) * a_6403)));;
                }
                x_6400 = x_6400 + 1;
            }
            y_6401 = y_6401 + 1;
        }
    }

    fn f_stormSky_934(&self, S_6493: &R<S6>, a_6494: f64) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cl_6495: Arr<f64> = <Arr<f64>>::u();
        let mut cd_6496: Arr<f64> = <Arr<f64>>::u();
        let mut x_6497: i64 = 0;
        let mut y_6498: i64 = 0;
        let mut p_6499: i64 = 0;
        let mut n_6500: f64 = f64::NAN;
        let mut q_6501: f64 = f64::NAN;
        let mut c_6502: Arr<f64> = <Arr<f64>>::u();
        let mut m_6503: f64 = f64::NAN;
        let mut o1_6504: i64 = 0;
        let mut o2_6505: i64 = 0;
        let mut gp_6506: f64 = f64::NAN;
        let mut e2_6507: f64 = f64::NAN;
        let mut e2_2_9524: f64 = f64::NAN;
        let mut c_3_9527: Arr<f64> = <Arr<f64>>::u();
        let mut m_3_9529: f64 = f64::NAN;
        cl_6495 = S_6493.pc_.r().get(8);
        cd_6496 = S_6493.pc_.r().get(9);
        o1_6504 = i64f(m::floor((S_6493.sx_.get() * 0.5)));
        o2_6505 = i64f(m::floor((S_6493.sx_.get() * 0.9)));
        y_6498 = 0;;
        'l1: while (y_6498 < 40) {
            x_6497 = 0;;
            'l2: while (x_6497 < 128) {
                'c2: {
                    if (l_g_LAY_6144.geti(((y_6498 * 128) + x_6497)) != 0) {
                        break 'c2;
                    }
                    n_6500 = ((self.g_ND_6156.r().get((((i32i((y_6498 + 9)) & i32i(63)) * 256) + (i32i((((x_6497 + (y_6498 * 2)) - o1_6504) + 256000)) & i32i(255)))) * 0.62) + (self.g_ND_6156.r().get((((i32i(((y_6498 * 2) + 30)) & i32i(63)) * 256) + (i32i((((x_6497 + (y_6498 * 3)) - o2_6505) + 256000)) & i32i(255)))) * 0.38));;
                    q_6501 = (if (n_6500 > 0.63) { 0.62 } else { (if (n_6500 > 0.53) { 0.32 } else { (if (n_6500 > 0.42) { 0.0 } else { (if (n_6500 > 0.33) { (-0.4) } else { (-0.75) }) }) }) });;
                    p_6499 = (((y_6498 * 128) + x_6497) * 3);;
                    if ((y_6498 > 18) && (x_6497 < 74)) {
                        gp_6506 = (m::min(1.0, (((y_6498 - 18) as f64) / 13.0)) * m::min(1.0, (((74 - x_6497) as f64) / 34.0)));
                        e2_6507 = self.g_ND_6156.r().get((((i32i(y_6498) & i32i(62)) * 256) + (i32f(((((x_6497 as f64) * 0.7) - (o1_6504 as f64)) + 256000.0)) & i32i(255))));
                        e2_2_9524 = (gp_6506 * (if (e2_6507 > 0.6) { 0.95 } else { (if (e2_6507 > 0.42) { 0.68 } else { (if (e2_6507 > 0.3) { 0.42 } else { 0.2 }) }) }));;
                        if (q_6501 < 0.0) {
                            q_6501 = (q_6501 * (1.0 - gp_6506));;
                        }
                        c_6502 = S_6493.pc_.r().get(10);;
                        m_6503 = (e2_2_9524 * a_6494);;
                        { let t0 = p_6499; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6502.get(0) - (l_g_fb_5.geti(p_6499) as f64)) * m_6503)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_6499 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6502.get(1) - (l_g_fb_5.geti((p_6499 + 1)) as f64)) * m_6503)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_6499 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6502.get(2) - (l_g_fb_5.geti((p_6499 + 2)) as f64)) * m_6503)); l_g_fb_5.set(t6, t8);  };
                        if (gp_6506 > 0.5) {
                            break 'c2;
                        }
                    }
                    if !tr(q_6501) {
                        break 'c2;
                    }
                    c_3_9527 = (if (q_6501 > 0.0) { cl_6495.clone() } else { cd_6496.clone() });;
                    m_3_9529 = ((m::abs(q_6501) * a_6494) * (1.0 - ((0.3 * self.f_clamp_2_0((((74 - x_6497) as f64) / 26.0), 0, 1)) * self.f_clamp_2_0((((26 - y_6498) as f64) / 10.0), 0, 1))));;
                    { let t9 = p_6499; let t10 = l_g_fb_5.geti(t9); let t11 = ((t10 as f64) + ((c_3_9527.get(0) - (l_g_fb_5.geti(p_6499) as f64)) * m_3_9529)); l_g_fb_5.set(t9, t11);  };
                    { let t12 = (p_6499 + 1); let t13 = l_g_fb_5.geti(t12); let t14 = ((t13 as f64) + ((c_3_9527.get(1) - (l_g_fb_5.geti((p_6499 + 1)) as f64)) * m_3_9529)); l_g_fb_5.set(t12, t14);  };
                    { let t15 = (p_6499 + 2); let t16 = l_g_fb_5.geti(t15); let t17 = ((t16 as f64) + ((c_3_9527.get(2) - (l_g_fb_5.geti((p_6499 + 2)) as f64)) * m_3_9529)); l_g_fb_5.set(t15, t17);  };
                }
                x_6497 = x_6497 + 1;
            }
            y_6498 = y_6498 + 1;
        }
    }

    fn f_virga_964(&self, S_6878: &R<S6>, a_6879: f64) {
        let mut x_6880: i64 = 0;
        let mut y_6881: i64 = 0;
        let mut n_6882: f64 = f64::NAN;
        let mut c_6883: Arr<f64> = <Arr<f64>>::u();
        let mut v_6884: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut i_6885: i64 = 0;
        let mut q_6886: [f64; 3] = <[f64; 3]>::u();
        let mut u_6887: f64 = f64::NAN;
        let mut X_6888: i64 = 0;
        let mut Y_6889: i64 = 0;
        let mut n_2_9682: f64 = f64::NAN;
        if (a_6879 < 0.04) {
            return;
        }
        c_6883 = S_6878.pc_.r().get(8);
        v_6884 = Arr::<[f64; 3]>::of(vec![[12.0, 24.0, 28.0], [47.0, 17.0, 24.0], [2.0, 9.0, 22.0]]);
        i_6885 = 0;;
        'l1: while (i_6885 < 3) {
            q_6886 = v_6884.get(i_6885);;
            x_6880 = 0;;
            'l2: while ((x_6880 as f64) < q_6886[1]) {
                y_6881 = 0;;
                'l3: while ((y_6881 as f64) < q_6886[2]) {
                    'c3: {
                        u_6887 = (m::min((x_6880 as f64), (q_6886[1] - (x_6880 as f64))) / (q_6886[1] * 0.35));;
                        if (u_6887 > 1.0) {
                            u_6887 = 1.0;;
                        }
                        n_6882 = self.g_NB_6154.r().get((((i32i(i64f(m::floor((((((y_6881 as f64) * 0.22) - (S_6878.clk_.get() * 1.1)) + 6400.0) + ((i_6885 * 9) as f64))))) & i32i(63)) * 256) + (i32f((((x_6880 as f64) * 3.3) + ((i_6885 * 50) as f64))) & i32i(255))));;
                        if ({ let a_ = ((((n_6882 - 0.22) - (((y_6881 as f64) / q_6886[2]) * 0.3)) - ((1.0 - u_6887) * 0.3)) * 2.6); n_2_9682 = a_; a_ } < 0.08) {
                            break 'c3;
                        }
                        if (n_2_9682 > 1.0) {
                            n_2_9682 = 1.0;;
                        }
                        X_6888 = i64f(m::round((((q_6886[0] + (x_6880 as f64)) - ((y_6881 as f64) * 0.35)) + (m::sin(((S_6878.clk_.get() * 0.05) + (i_6885 as f64))) * 5.0))));
                        Y_6889 = (11 + y_6881);
                        if ((X_6888 >= 0) && (X_6888 < 128)) {
                            self.f_px_20_1(X_6888, Y_6889, &c_6883, ((((n_2_9682 * a_6879) * 0.6) * (1.0 - ((y_6881 as f64) / q_6886[2]))) * (if ((X_6888 < 62) && (Y_6889 < 18)) { 0.6 } else { 1.0 })));
                        }
                    }
                    y_6881 = y_6881 + 1;
                }
                x_6880 = x_6880 + 1;
            }
            i_6885 = i_6885 + 1;
        }
    }

    fn f_mkLut_940(&self, S_6548: &R<S6>) {
        let l_g_LUT_6200 = self.g_LUT_6200.sl();
        let l_g_ICE_6201 = self.g_ICE_6201.sl();
        let mut c_6549: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut rl_6550: Arr<f64> = <Arr<f64>>::u();
        let mut rd_6551: Arr<f64> = <Arr<f64>>::u();
        let mut vi_6552: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6553: Arr<f64> = <Arr<f64>>::u();
        let mut gd_6554: Arr<f64> = <Arr<f64>>::u();
        let mut lo_6555: Arr<f64> = <Arr<f64>>::u();
        let mut il_6556: Arr<f64> = <Arr<f64>>::u();
        let mut id_6557: Arr<f64> = <Arr<f64>>::u();
        let mut l_6558: i64 = 0;
        let mut t_6559: i64 = 0;
        let mut s_6560: i64 = 0;
        let mut j_6561: i64 = 0;
        let mut f_6562: i64 = 0;
        let mut a_6563: f64 = f64::NAN;
        let mut h_6564: f64 = f64::NAN;
        let mut q_6565: f64 = f64::NAN;
        let mut m_6566: f64 = f64::NAN;
        let mut hz_6568: f64 = f64::NAN;
        let mut g_6569: f64 = f64::NAN;
        let mut blue_6570: Arr<f64> = <Arr<f64>>::u();
        let mut f_2_9546: i64 = 0;
        let mut l_2_9547: i64 = 0;
        let mut h_3_9549: f64 = f64::NAN;
        let mut s_3_9552: i64 = 0;
        let mut a_3_9554: f64 = f64::NAN;
        let mut j_3_9556: i64 = 0;
        let mut q_2_9557: f64 = f64::NAN;
        let mut q_4_9559: f64 = f64::NAN;
        c_6549 = S_6548.pc_.get();
        rl_6550 = c_6549.get(3);
        rd_6551 = c_6549.get(4);
        vi_6552 = c_6549.get(5);
        gl_6553 = c_6549.get(6);
        gd_6554 = c_6549.get(7);
        lo_6555 = c_6549.get(2);
        il_6556 = S_6548.ice_.r().get(0);
        id_6557 = S_6548.ice_.r().get(1);
        f_6562 = 0;
        hz_6568 = S_6548.v_.r().haz_.get();
        g_6569 = (S_6548.dw_.r().get(1) * S_6548.v_.r().sun_.get());
        blue_6570 = c_6549.get(10);
        l_6558 = 0;;
        'l1: while (l_6558 < 9) {
            h_6564 = m::min(0.93, (self.g_LH_6198.get(l_6558) * hz_6568));;
            t_6559 = 0;;
            'l2: while (t_6559 < 8) {
                s_6560 = 0;;
                'l3: while (s_6560 < 6) {
                    a_6563 = (((s_6560 as f64) - 0.4) / 4.4);;
                    if (a_6563 > 1.12) {
                        a_6563 = 1.12;;
                    }
                    if (a_6563 < 0.0) {
                        a_6563 = 0.0;;
                    }
                    j_6561 = 0;;
                    'l4: while (j_6561 < 3) {
                        if (t_6559 > 3) {
                            q_6565 = (gd_6554.get(j_6561) + ((gl_6553.get(j_6561) - gd_6554.get(j_6561)) * a_6563));;
                            if (t_6559 == 5) {
                                q_6565 = (q_6565 + ((lo_6555.get(j_6561) - q_6565) * 0.2));;
                                if (g_6569 > 0.01) {
                                    q_6565 = (q_6565 + ((((blue_6570.get(j_6561) - q_6565) * 0.2) * g_6569) * a_6563));;
                                }
                            }
                            if (t_6559 == 6) {
                                q_6565 = (q_6565 + ((rd_6551.get(j_6561) - q_6565) * 0.25));;
                            }
                        } else {
                            q_6565 = (rd_6551.get(j_6561) + ((rl_6550.get(j_6561) - rd_6551.get(j_6561)) * a_6563));;
                            m_6566 = (0.5 * (rl_6550.get(j_6561) + rd_6551.get(j_6561)));;
                            if (t_6559 == 1) {
                                q_6565 = (q_6565 + ((lo_6555.get(j_6561) - q_6565) * 0.36));;
                            } else {
                                if (t_6559 == 2) {
                                    q_6565 = (q_6565 + (((vi_6552.get(j_6561) * (0.55 + (0.55 * a_6563))) - q_6565) * 0.62));;
                                } else {
                                    if (t_6559 == 3) {
                                        q_6565 = (q_6565 + (((gd_6554.get(j_6561) + ((gl_6553.get(j_6561) - gd_6554.get(j_6561)) * a_6563)) - q_6565) * 0.5));;
                                    }
                                }
                            }
                        }
                        if (s_6560 == 5) {
                            q_6565 = (q_6565 + ((255.0 - q_6565) * 0.1));;
                        }
                        q_2_9557 = (if (q_6565 > 255.0) { 255.0 } else { q_6565 });;
                        l_g_LUT_6200.set({ let o_ = f_6562; f_6562 = o_ + 1; o_ }, (q_2_9557 + ((lo_6555.get(j_6561) - q_2_9557) * h_6564)));;
                        j_6561 = j_6561 + 1;
                    }
                    s_6560 = s_6560 + 1;
                }
                t_6559 = t_6559 + 1;
            }
            l_6558 = l_6558 + 1;
        }
        l_2_9547 = 0;; f_2_9546 = 0;;
        'l5: while (l_2_9547 < 9) {
            h_3_9549 = m::min(0.93, (self.g_LH_6198.get(l_2_9547) * hz_6568));;
            s_3_9552 = 0;;
            'l6: while (s_3_9552 < 6) {
                j_3_9556 = 0;;
                'l7: while (j_3_9556 < 3) {
                    a_3_9554 = m::min(1.0, ((s_3_9552 as f64) / 4.2));;
                    q_4_9559 = (id_6557.get(j_3_9556) + ((il_6556.get(j_3_9556) - id_6557.get(j_3_9556)) * a_3_9554));;
                    l_g_ICE_6201.set({ let o_ = f_2_9546; f_2_9546 = o_ + 1; o_ }, (q_4_9559 + ((lo_6555.get(j_3_9556) - q_4_9559) * h_3_9549)));;
                    j_3_9556 = j_3_9556 + 1;
                }
                s_3_9552 = s_3_9552 + 1;
            }
            l_2_9547 = l_2_9547 + 1;
        }
    }

    fn f_landPx_941(&self, S_6571: &R<S6>) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_TYP_6145 = self.g_TYP_6145.sl();
        let l_g_SHD_6146 = self.g_SHD_6146.sl();
        let l_g_SHU_6147 = self.g_SHU_6147.sl();
        let l_g_SHN_6148 = self.g_SHN_6148.sl();
        let l_g_RIP_6150 = self.g_RIP_6150.sl();
        let l_g_HOLD_6149 = self.g_HOLD_6149.sl();
        let l_g_ICE_6201 = self.g_ICE_6201.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_STO_6151 = self.g_STO_6151.sl();
        let l_g_STI_6152 = self.g_STI_6152.sl();
        let l_g_LUT_6200 = self.g_LUT_6200.sl();
        let mut D_6572: f64 = f64::NAN;
        let mut U_6573: f64 = f64::NAN;
        let mut N_6574: f64 = f64::NAN;
        let mut v_6575: R<S16> = <R<S16>>::u();
        let mut ct_6576: f64 = f64::NAN;
        let mut cv_6577: f64 = f64::NAN;
        let mut dm_6578: f64 = f64::NAN;
        let mut sh_6579: f64 = f64::NAN;
        let mut x_6580: i64 = 0;
        let mut y_6581: i64 = 0;
        let mut p_6582: i64 = 0;
        let mut l_6583: i64 = 0;
        let mut t_6584: i64 = 0;
        let mut s_6585: f64 = f64::NAN;
        let mut i_6586: i64 = 0;
        let mut f_6587: i64 = 0;
        let mut r_6588: f64 = f64::NAN;
        let mut a_6589: f64 = f64::NAN;
        let mut off_6590: i64 = 0;
        let mut rp_6591: f64 = f64::NAN;
        let mut amp_6592: f64 = f64::NAN;
        let mut o_6593: f64 = f64::NAN;
        let mut fl_6594: f64 = f64::NAN;
        let mut lum_6595: f64 = f64::NAN;
        let mut s_2_9565: f64 = f64::NAN;
        let mut a_3_9568: f64 = f64::NAN;
        let mut a_4_9569: i64 = 0;
        let mut a_5_9570: i64 = 0;
        let mut r_2_9571: f64 = f64::NAN;
        D_6572 = S_6571.dw_.r().get(0);
        U_6573 = S_6571.dw_.r().get(1);
        N_6574 = S_6571.dw_.r().get(2);
        v_6575 = S_6571.v_.get();
        ct_6576 = v_6575.ctr_.get();
        cv_6577 = S_6571.cov_.get();
        dm_6578 = S_6571.damp_.get();
        sh_6579 = (S_6571.wp_.get() * 1.5);
        off_6590 = i64f(m::floor((S_6571.cx_.get() * 1.6)));
        rp_6591 = S_6571.rip_.get();
        amp_6592 = (0.75 + (S_6571.wW_.get() * 0.5));
        o_6593 = S_6571.clk_.get();
        fl_6594 = (S_6571.gl_.get() * S_6571.w_.r().get(10));
        lum_6595 = S_6571.lum_.get();
        y_6581 = 6;;
        'l1: while (y_6581 < 64) {
            x_6580 = 0;;
            'l2: while (x_6580 < 128) {
                'c2: {
                    p_6582 = ((y_6581 * 128) + x_6580);;
                    l_6583 = l_g_LAY_6144.geti(p_6582);;
                    if !(l_6583 != 0) {
                        break 'c2;
                    }
                    t_6584 = l_g_TYP_6145.geti(p_6582);;
                    s_6585 = (((l_g_SHD_6146.get(p_6582) * D_6572) + (l_g_SHU_6147.get(p_6582) * U_6573)) + (l_g_SHN_6148.get(p_6582) * N_6574));;
                    s_2_9565 = ((2.75 + ((s_6585 - 2.75) * ct_6576)) + lum_6595);;
                    if (sh_6579 > 0.02) {
                        a_6589 = self.g_NC_6155.r().get((((i32i((y_6581 + 12)) & i32i(63)) * 256) + (i32i(((x_6580 + y_6581) + off_6590)) & i32i(255))));;
                        s_2_9565 = (s_2_9565 + (if (a_6589 > 0.53) { (-sh_6579) } else { (if (a_6589 > 0.49) { ((-sh_6579) * 0.5) } else { (0.25 * sh_6579) }) }));;
                    }
                    if ((fl_6594 > 0.02) && (x_6580 < 100)) {
                        s_2_9565 = (s_2_9565 + ((fl_6594 * (if (l_6583 < 5) { 1.3 } else { 0.7 })) * (1.0 - ((x_6580 as f64) / 120.0))));;
                    }
                    r_6588 = l_g_RIP_6150.get(p_6582);;
                    if (r_6588 >= 0.0) {
                        a_3_9568 = ((r_6588 + rp_6591) % 1.0);;
                        if (a_3_9568 < 0.42) {
                            s_2_9565 = (s_2_9565 - (if ((x_6580 < 52) && (y_6581 > 53)) { (amp_6592 * 0.72) } else { (amp_6592 * 1.25) }));;
                        } else {
                            if (a_3_9568 > 0.86) {
                                s_2_9565 = (s_2_9565 + 0.4);;
                            }
                        }
                    }
                    i_6586 = (if (s_2_9565 < 0.5) { 0 } else { (if (s_2_9565 > 5.0) { 5 } else { (i32f((s_2_9565 + 0.5)) | i32i(0)) }) });;
                    f_6587 = (p_6582 * 3);;
                    if (cv_6577 > l_g_HOLD_6149.get(p_6582)) {
                        a_4_9569 = (((l_6583 * 6) + i_6586) * 3);;
                        l_g_fb_5.set(f_6587, l_g_ICE_6201.get(a_4_9569));;
                        l_g_fb_5.set((f_6587 + 1), l_g_ICE_6201.get((a_4_9569 + 1)));;
                        l_g_fb_5.set((f_6587 + 2), l_g_ICE_6201.get((a_4_9569 + 2)));;
                    } else {
                        if ((dm_6578 > 0.02) && (l_g_STO_6151.get(p_6582) < 2.0)) {
                            r_2_9571 = S_6571.dl_.r().get(l_g_STI_6152.geti(p_6582));;
                            if (l_g_STO_6151.get(p_6582) < r_2_9571) {
                                i_6586 = (if (i_6586 > 2) { 1 } else { 0 });;
                                if ((r_2_9571 - l_g_STO_6151.get(p_6582)) < 0.13) {
                                    i_6586 = 4;;
                                }
                                t_6584 = 2;;
                            }
                        }
                        a_5_9570 = (((((l_6583 * 8) + t_6584) * 6) + i_6586) * 3);;
                        l_g_fb_5.set(f_6587, l_g_LUT_6200.get(a_5_9570));;
                        l_g_fb_5.set((f_6587 + 1), l_g_LUT_6200.get((a_5_9570 + 1)));;
                        l_g_fb_5.set((f_6587 + 2), l_g_LUT_6200.get((a_5_9570 + 2)));;
                    }
                }
                x_6580 = x_6580 + 1;
            }
            y_6581 = y_6581 + 1;
        }
    }

    fn f_crest_932(&self, S_6460: &R<S6>) {
        let l_g_WC_6185 = self.g_WC_6185.sl();
        let mut k_6461: i64 = 0;
        let mut i_6462: i64 = 0;
        let mut q_6463: [f64; 5] = <[f64; 5]>::u();
        let mut p_6464: f64 = f64::NAN;
        let mut n_6465: i64 = 0;
        let mut f_6466: f64 = f64::NAN;
        let mut h_6467: f64 = f64::NAN;
        let mut z_6468: f64 = f64::NAN;
        k_6461 = 0;
        'l1: while (k_6461 < 3) {
            i_6462 = 0;
            'l2: while (i_6462 < 200) {
                q_6463 = self.g_ROL_6184.get(k_6461);
                p_6464 = (((((i_6462 as f64) - (S_6460.clk_.get() * q_6463[3])) + 4000.0) / q_6463[1]) + q_6463[4]);
                n_6465 = i64f(m::floor(p_6464));
                f_6466 = (p_6464 - (n_6465 as f64));
                h_6467 = (0.55 + (0.6 * self.f_hsh_84_0(((n_6465 * 3) + (k_6461 * 11)))));
                z_6468 = (if (f_6466 < 0.66) { (0.5 - (0.5 * m::cos(((f_6466 / 0.66) * 3.141592653589793)))) } else { (0.5 + (0.5 * m::cos((((f_6466 - 0.66) / 0.34) * 3.141592653589793)))) });
                { let t0 = ((k_6461 * 200) + i_6462); let t1 = ((((q_6463[0] - (q_6463[2] * (((h_6467 * z_6468) * 2.0) - 0.55))) + ((self.f_kn_904_0(((((i_6462 as f64) - ((S_6460.clk_.get() * q_6463[3]) * 1.15)) + 4000.0) / 3.1), (50 + k_6461)) - 0.5) * 2.4)) + ((self.f_kn_904_0(((((i_6462 as f64) - ((S_6460.clk_.get() * q_6463[3]) * 0.85)) + 4000.0) / 9.0), (54 + k_6461)) - 0.5) * 5.0)) + ((0.max((i_6462 - 96)) as f64) * 0.22)); l_g_WC_6185.set(t0, t1); };
                i_6462 = i_6462 + 1;
            }
            k_6461 = k_6461 + 1;
        }
    }

    fn f_line_26(&self, x0_400: f64, y0_401: f64, x1_402: f64, y1_403: f64, c_404: &Arr<f64>, a_405: f64) {
        let mut dx_406: i64 = 0;
        let mut dy_407: i64 = 0;
        let mut sx_408: i64 = 0;
        let mut sy_409: i64 = 0;
        let mut e_410: i64 = 0;
        let mut n_411: i64 = 0;
        let mut e2_412: i64 = 0;
        let mut x0_2_7101: i64 = 0;
        let mut y0_2_7102: i64 = 0;
        let mut x1_2_7103: i64 = 0;
        let mut y1_2_7104: i64 = 0;
        x0_2_7101 = i64f(m::round(x0_400));;
        y0_2_7102 = i64f(m::round(y0_401));;
        x1_2_7103 = i64f(m::round(x1_402));;
        y1_2_7104 = i64f(m::round(y1_403));;
        dx_406 = (x1_2_7103 - x0_2_7101).abs();
        dy_407 = (-((y1_2_7104 - y0_2_7102).abs()));
        sx_408 = (if (x0_2_7101 < x1_2_7103) { 1 } else { (-1) });
        sy_409 = (if (y0_2_7102 < y1_2_7104) { 1 } else { (-1) });
        e_410 = (dx_406 + dy_407);
        n_411 = 0;
        'l1: loop {
            self.f_px_20_1(x0_2_7101, y0_2_7102, &c_404, a_405);
            if (((x0_2_7101 == x1_2_7103) && (y0_2_7102 == y1_2_7104)) || ({ let o_ = n_411; n_411 = o_ + 1; o_ } > 400)) {
                break 'l1;
            }
            e2_412 = (2 * e_410);
            if (e2_412 >= dy_407) {
                e_410 = (e_410 + dy_407);;
                x0_2_7101 = (x0_2_7101 + sx_408);;
            }
            if (e2_412 <= dx_406) {
                e_410 = (e_410 + dx_406);;
                y0_2_7102 = (y0_2_7102 + sy_409);;
            }
        }
    }

    fn f_wallPx_933(&self, S_6469: &R<S6>, w_6470: f64) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_WC_6185 = self.g_WC_6185.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut sh_6471: i64 = 0;
        let mut cl_6472: Arr<f64> = <Arr<f64>>::u();
        let mut cd_6473: Arr<f64> = <Arr<f64>>::u();
        let mut T_6474: Ta<f32> = <Ta<f32>>::u();
        let mut i_6475: i64 = 0;
        let mut x_6476: i64 = 0;
        let mut y_6477: i64 = 0;
        let mut X_6478: i64 = 0;
        let mut p_6479: i64 = 0;
        let mut v_6480: f64 = f64::NAN;
        let mut u_6481: i64 = 0;
        let mut d_6482: f64 = f64::NAN;
        let mut r_6483: f64 = f64::NAN;
        let mut a_6484: f64 = f64::NAN;
        let mut b_6485: f64 = f64::NAN;
        let mut m_6486: f64 = f64::NAN;
        let mut g_6487: f64 = f64::NAN;
        let mut G_6488: [f64; 3] = <[f64; 3]>::u();
        let mut c_6489: i64 = 0;
        let mut k_6490: i64 = 0;
        let mut gb_6491: i64 = 0;
        let mut o_6492: i64 = 0;
        let mut i_2_9497: i64 = 0;
        let mut i_3_9498: i64 = 0;
        let mut a_3_9500: f64 = f64::NAN;
        let mut a_4_9501: f64 = f64::NAN;
        let mut a_5_9502: f64 = f64::NAN;
        let mut c_3_9504: i64 = 0;
        let mut c_4_9505: i64 = 0;
        let mut b_3_9512: f64 = f64::NAN;
        let mut b_4_9513: f64 = f64::NAN;
        let mut b_5_9514: f64 = f64::NAN;
        let mut v_3_9516: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        sh_6471 = i64f(m::round(((1.0 - w_6470) * -112.0)));
        cl_6472 = S_6469.pc_.r().get(8);
        cd_6473 = S_6469.pc_.r().get(9);
        T_6474 = S_6469.wt_.get();
        g_6487 = S_6469.gl_.get();
        G_6488 = self.g_WG_6186.getf(S_6469.gk_.get());
        gb_6491 = (if (S_6469.dw_.r().get(0) > 0.5) { 226 } else { 246 });
        o_6492 = i64f(m::floor((S_6469.clk_.get() * 4.0)));
        self.f_crest_932(&S_6469);
        i_6475 = 0;;
        'l1: while (i_6475 < 5) {
            a_6484 = ((i_6475 as f64) / 4.0);;
            c_6489 = 0;;
            'l2: while (c_6489 < 3) {
                T_6474.set(((i_6475 * 3) + c_6489), (cd_6473.get(c_6489) + ((cl_6472.get(c_6489) - cd_6473.get(c_6489)) * a_6484)));;
                c_6489 = c_6489 + 1;
            }
            i_6475 = i_6475 + 1;
        }
        y_6477 = 1;;
        'l3: while (y_6477 < 45) {
            x_6476 = 0;;
            'l4: while (x_6476 < 104) {
                'c4: {
                    X_6478 = (x_6476 + sh_6471);;
                    if (X_6478 < 0) {
                        break 'c4;
                    }
                    p_6479 = ((y_6477 * 128) + X_6478);;
                    c_3_9504 = l_g_LAY_6144.geti(p_6479);;
                    if ((c_3_9504 > 1) && (c_3_9504 < 6)) {
                        break 'c4;
                    }
                    u_6481 = (i64f(m::round(((x_6476 as f64) + (((y_6477 - 40) as f64) * 0.42)))) + 40);;
                    if (u_6481 > 199) {
                        break 'c4;
                    }
                    k_6490 = 2;;
                    'l5: while (k_6490 >= 0) {
                        d_6482 = ((y_6477 as f64) - l_g_WC_6185.get(((k_6490 * 200) + u_6481)));;
                        if (d_6482 >= 0.0) {
                            break 'l5;
                        }
                        k_6490 = k_6490 - 1;
                    }
                    if (k_6490 < 0) {
                        break 'c4;
                    }
                    a_3_9500 = self.g_NA_6153.r().get((((i32i(((y_6477 * 2) + (k_6490 * 9))) & i32i(63)) * 256) + (i32f((((((x_6476 as f64) + ((y_6477 as f64) * 0.9)) * 2.6) - (o_6492 as f64)) + 512.0)) & i32i(255))));;
                    b_6485 = self.g_NB_6154.r().get((((i32i(((y_6477 * 3) + (k_6490 * 13))) & i32i(63)) * 256) + (i32f(((((((x_6476 as f64) + ((y_6477 as f64) * 0.6)) * 1.6) - (o_6492 as f64)) + ((k_6490 * 40) as f64)) + 512.0)) & i32i(255))));;
                    if (((k_6490 == 0) && (d_6482 < 4.0)) && (b_6485 < (0.56 - (d_6482 * 0.13)))) {
                        break 'c4;
                    }
                    v_6480 = ((((1.75 + ((if (k_6490 != 0) { 1.05 } else { 1.7 }) * m::max(0.0, (1.0 - (d_6482 / 6.5))))) - (if (d_6482 > 7.0) { m::min(0.7, ((d_6482 - 7.0) * 0.14)) } else { 0.0 })) + ((a_3_9500 - 0.5) * 2.4)) + ((b_6485 - 0.5) * 0.9));;
                    m_6486 = 1.0;;
                    if (y_6477 > 31) {
                        v_6480 = (v_6480 + (((y_6477 - 31) as f64) * 0.14));;
                        m_6486 = (1.0 - (((y_6477 - 31) as f64) / 15.0));;
                        b_3_9512 = self.g_NA_6153.r().get((((i32i((y_6477 * 3)) & i32i(63)) * 256) + (i32f(((((x_6476 as f64) * 2.5) - (o_6492 as f64)) + 512.0)) & i32i(255))));;
                        if (b_3_9512 < (((y_6477 - 34) as f64) * 0.085)) {
                            break 'c4;
                        }
                    }
                    if (v_6480 < 0.55) {
                        v_6480 = 0.55;;
                    }
                    i_2_9497 = (if (v_6480 > 4.0) { 4 } else { (i32f((v_6480 + 0.5)) | i32i(0)) });;
                    i_2_9497 = (i_2_9497 * 3);;
                    p_6479 = (p_6479 * 3);;
                    a_4_9501 = 0.0;;
                    if (g_6487 > 0.01) {
                        a_5_9502 = (((x_6476 as f64) - G_6488[0]) / G_6488[2]);;
                        b_4_9513 = (((y_6477 as f64) - G_6488[1]) / 12.0);;
                        r_6483 = ((1.35 - m::sqrt(((a_5_9502 * a_5_9502) + (b_4_9513 * b_4_9513)))) + ((3.0 - m::min(6.0, d_6482)) * 0.07));;
                        a_4_9501 = (g_6487 * (if (r_6483 > 1.05) { 0.92 } else { (if (r_6483 > 0.75) { 0.68 } else { (if (r_6483 > 0.45) { 0.42 } else { (if (r_6483 > 0.2) { 0.2 } else { 0.0 }) }) }) }));;
                    }
                    c_4_9505 = 0;;
                    'l6: while (c_4_9505 < 3) {
                        b_5_9514 = (T_6474.get((i_2_9497 + c_4_9505)) + ((((if (c_4_9505 == 0) { 240 } else { (if (c_4_9505 == 1) { gb_6491 } else { 255 }) }) as f64) - T_6474.get((i_2_9497 + c_4_9505))) * a_4_9501));;
                        { let t0 = (p_6479 + c_4_9505); let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((b_5_9514 - (l_g_fb_5.geti((p_6479 + c_4_9505)) as f64)) * m_6486)); l_g_fb_5.set(t0, t2);  };
                        c_4_9505 = c_4_9505 + 1;
                    }
                }
                x_6476 = x_6476 + 1;
            }
            y_6477 = y_6477 + 1;
        }
        if ((g_6487 > 0.55) && (w_6470 > 0.9)) {
            v_3_9516 = self.g_SPK_6187.getf(S_6469.gk_.get());;
            i_3_9498 = 1;;
            'l7: while (i_3_9498 < v_3_9516.len()) {
                self.f_line_26(v_3_9516.at((i_3_9498 - 1))[0], v_3_9516.at((i_3_9498 - 1))[1], v_3_9516.at(i_3_9498)[0], v_3_9516.at(i_3_9498)[1], &Arr::of(vec![255.0, 255.0, 255.0]), ((g_6487 - 0.55) * 1.6));
                i_3_9498 = i_3_9498 + 1;
            }
        }
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7082: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7083: Arr<f64> = <Arr<f64>>::u();
        a_2_7082 = self.f_C_1(&a_324);;
        b_2_7083 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7082.get(0) + ((b_2_7083.get(0) - a_2_7082.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7082.get(1) + ((b_2_7083.get(1) - a_2_7082.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7082.get(2) + ((b_2_7083.get(2) - a_2_7082.get(2)) * t_326)))) as f64)]);
    }

    fn f_px_20_2(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7091: i64 = 0;
        let mut y_2_7092: i64 = 0;
        let mut c_2_7093: Arr<f64> = <Arr<f64>>::u();
        x_2_7091 = x_367;;
        y_2_7092 = i64f(m::floor(y_368));;
        if (((((x_2_7091 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7091 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7092 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7092 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7093 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7092 * 128) + x_2_7091) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7093.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7093.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7093.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7093.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7093.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7093.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_puff_946_0(&self, S_6649: &R<S6>, cx_6650: f64, by_6651: f64, rx_6652: f64, ry_6653: f64, seed_6654: i64, col_6655: &Arr<f64>, a_6656: f64) {
        let mut i_6657: i64 = 0;
        let mut j_6658: i64 = 0;
        let mut n_6659: f64 = f64::NAN;
        let mut d_6660: f64 = f64::NAN;
        let mut t_6661: f64 = f64::NAN;
        t_6661 = S_6649.clk_.get();
        j_6658 = 0;;
        'l1: while ((j_6658 as f64) <= ry_6653) {
            i_6657 = (-(i64f(m::ceil(rx_6652))));;
            'l2: while ((i_6657 as f64) <= rx_6652) {
                'c2: {
                    d_6660 = ((((i_6657 * i_6657) as f64) / (rx_6652 * rx_6652)) + (((j_6658 * j_6658) as f64) / (ry_6653 * ry_6653)));;
                    if (d_6660 > 1.0) {
                        break 'c2;
                    }
                    n_6659 = self.g_NB_6154.r().get((((i32i(((((j_6658 * 3) - i64f(m::floor((t_6661 * 5.0)))) + seed_6654) + 6400)) & i32i(63)) * 256) + (i32i(((((i_6657 * 5) + (seed_6654 * 7)) + i64f(m::floor((t_6661 * 4.0)))) + 2560)) & i32i(255))));;
                    if (n_6659 > (0.28 + (d_6660 * 0.5))) {
                        self.f_px_20_0((cx_6650 + (i_6657 as f64)), (by_6651 - (j_6658 as f64)), &col_6655, (a_6656 * (if (n_6659 > 0.6) { 1.0 } else { 0.62 })));
                    }
                }
                i_6657 = i_6657 + 1;
            }
            j_6658 = j_6658 + 1;
        }
    }

    fn f_falls_945(&self, S_6624: &R<S6>, w_6625: f64, col_6626: &Arr<f64>, dk_6627: &Arr<f64>, sp_6628: i64, heap_6629: f64, al_6630: f64) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let mut i_6631: i64 = 0;
        let mut j_6632: i64 = 0;
        let mut y_6633: f64 = f64::NAN;
        let mut x_6634: i64 = 0;
        let mut q_6635: [f64; 5] = <[f64; 5]>::u();
        let mut y0_6636: f64 = f64::NAN;
        let mut y1_6637: f64 = f64::NAN;
        let mut n_6638: f64 = f64::NAN;
        let mut wd_6639: f64 = f64::NAN;
        let mut X_6640: f64 = f64::NAN;
        let mut on_6641: f64 = f64::NAN;
        let mut t_6642: f64 = f64::NAN;
        let mut a_6643: f64 = f64::NAN;
        let mut h_6644: Arr<f64> = <Arr<f64>>::u();
        let mut pul_6645: f64 = f64::NAN;
        let mut g_6646: f64 = f64::NAN;
        let mut hh_6647: f64 = f64::NAN;
        let mut fx_6648: f64 = f64::NAN;
        let mut y_2_9597: i64 = 0;
        let mut j_3_9603: i64 = 0;
        let mut x_3_9605: f64 = f64::NAN;
        t_6642 = (S_6624.clk_.get() * (sp_6628 as f64));
        h_6644 = self.g_LH_6198.clone();
        i_6631 = (if (al_6630 < 1.0) { 1 } else { 0 });;
        'l1: while (i_6631 < self.g_FALL_6210.len()) {
            'c1: {
                q_6635 = self.g_FALL_6210.get(i_6631);;
                if ((w_6625 * 1.25) < (0.12 + ((((i_6631 as f64) * 0.37) % 1.0) * 0.8))) {
                    break 'c1;
                }
                pul_6645 = (0.62 + (0.38 * m::sin(((S_6624.clk_.get() * 0.42) + (q_6635[4] * 9.0)))));
                g_6646 = self.f_clamp_2_0(((((w_6625 * 1.25) - 0.12) - ((((i_6631 as f64) * 0.37) % 1.0) * 0.8)) * 4.0), 0, 1);
                y0_6636 = self.g_RIMS_6157.atf(q_6635[1]).getf(q_6635[0]);;
                if !tr(y0_6636) {
                    break 'c1;
                }
                y1_6637 = (y0_6636 + ((q_6635[3] - y0_6636) * g_6646));;
                a_6643 = ((1.0 - ((self.g_LH_6198.getf(q_6635[1]) * S_6624.v_.r().haz_.get()) * 0.55)) * al_6630);;
                y_6633 = (y0_6636 - 1.0);;
                'l2: while (y_6633 <= y1_6637) {
                    n_6638 = ((y_6633 - y0_6636) / (q_6635[3] - y0_6636));;
                    wd_6639 = ((q_6635[2] * (0.6 + (0.5 * pul_6645))) + ((n_6638 * q_6635[2]) * 0.7));;
                    X_6640 = (((q_6635[0] - (n_6638 * 3.0)) - ((if (n_6638 > 0.26) { 1 } else { 0 }) as f64)) - ((if (n_6638 > 0.45) { 1 } else { 0 }) as f64));;
                    j_6632 = 0;;
                    'l3: while ((j_6632 as f64) < (wd_6639 + 1.0)) {
                        'c3: {
                            x_6634 = i64f(m::round(((X_6640 - (wd_6639 / 2.0)) + (j_6632 as f64))));;
                            on_6641 = self.g_NB_6154.r().get((((i32i(i64f(m::floor((((y_6633 * 0.55) - (t_6642 * 0.55)) + 6400.0)))) & i32i(63)) * 256) + (i32i(((x_6634 * 11) + (i_6631 * 40))) & i32i(255))));;
                            if ((((x_6634 < 0) || (x_6634 > 127)) || ((l_g_LAY_6144.getif(((y_6633 * 128.0) + (x_6634 as f64))) as f64) != q_6635[1])) || (on_6641 < ((0.4 + (if ((j_6632 == 0) || ((j_6632 as f64) >= wd_6639)) { 0.16 } else { 0.0 })) + (n_6638 * 0.06)))) {
                                break 'c3;
                            }
                            self.f_px_20_2(x_6634, y_6633, &(if (on_6641 > 0.6) { col_6626.clone() } else { self.f_mix_4(&dk_6627, &col_6626, 0.55) }), (a_6643 * (if (on_6641 > 0.52) { 0.95 } else { 0.7 })));
                        }
                        j_6632 = j_6632 + 1;
                    }
                    y_6633 = y_6633 + 1.0;
                }
                if (((heap_6629 > 0.05) && (i_6631 != 2)) && (i_6631 != 3)) {
                    hh_6647 = (heap_6629 * (2.4 + (q_6635[2] * 1.1)));
                    fx_6648 = (q_6635[0] - 4.0);
                    y_2_9597 = 0;;
                    'l4: while ((y_2_9597 as f64) <= hh_6647) {
                        j_3_9603 = (-(i64f(m::round(((hh_6647 - (y_2_9597 as f64)) * 1.7)))));;
                        'l5: while ((j_3_9603 as f64) <= ((hh_6647 - (y_2_9597 as f64)) * 1.5)) {
                            'c5: {
                                x_3_9605 = (fx_6648 + (j_3_9603 as f64));;
                                if (((x_3_9605 < 0.0) || (x_3_9605 > 127.0)) || (l_g_LAY_6144.getif(((((q_6635[3] + 1.0) - (y_2_9597 as f64)) * 128.0) + x_3_9605)) == 5)) {
                                    break 'c5;
                                }
                                self.f_px_20_0(x_3_9605, ((q_6635[3] + 1.0) - (y_2_9597 as f64)), &(if ((j_3_9603 as f64) < ((hh_6647 - (y_2_9597 as f64)) * 0.25)) { col_6626.clone() } else { self.f_mix_4(&dk_6627, &col_6626, 0.4) }), a_6643);
                            }
                            j_3_9603 = j_3_9603 + 1;
                        }
                        y_2_9597 = y_2_9597 + 1;
                    }
                }
                if (g_6646 > 0.95) {
                    self.f_puff_946_0(&S_6624, (q_6635[0] - 4.0), (q_6635[3] + 1.0), (5.0 + (q_6635[2] * 1.6)), (4.0 + q_6635[2]), (i_6631 * 17), &col_6626, (((0.62 * a_6643) * (0.5 + (0.5 * pul_6645))) * w_6625));
                }
            }
            i_6631 = (i_6631 + (if (al_6630 < 1.0) { 2 } else { 1 }));;
        }
    }

    fn f_fogTops_942(&self, S_6596: &R<S6>, w_6597: f64) {
        let l_g_FT_6206 = self.g_FT_6206.sl();
        let mut i_6598: i64 = 0;
        let mut x_6599: i64 = 0;
        let mut o_6600: f64 = f64::NAN;
        i_6598 = 0;
        'l1: while (i_6598 < 4) {
            x_6599 = 0;
            'l2: while (x_6599 < 128) {
                o_6600 = ((S_6596.clk_.get() * self.g_SHT_6205.at(i_6598)[2]) * 0.6);
                { let t0 = ((i_6598 * 128) + x_6599); let t1 = ((((self.g_SHT_6205.at(i_6598)[0] + ((1.0 - w_6597) * 30.0)) + ((self.f_kn_904_0(((((x_6599 as f64) - o_6600) + 900.0) / 15.0), (60 + i_6598)) - 0.5) * 9.0)) + ((self.f_kn_904_0(((((x_6599 as f64) - (o_6600 * 1.6)) + 900.0) / 5.0), (64 + i_6598)) - 0.5) * 2.4)) + (S_6596.heave_.get() * (0.5 + ((i_6598 as f64) * 0.12)))); l_g_FT_6206.set(t0, t1); };
                x_6599 = x_6599 + 1;
            }
            i_6598 = i_6598 + 1;
        }
    }

    fn f_fogPx_943(&self, S_6601: &R<S6>, w_6602: f64) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let l_g_FT_6206 = self.g_FT_6206.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut fc_6603: Arr<f64> = <Arr<f64>>::u();
        let mut fd_6604: Arr<f64> = <Arr<f64>>::u();
        let mut y_6605: i64 = 0;
        let mut x_6606: i64 = 0;
        let mut i_6607: i64 = 0;
        let mut l_6608: i64 = 0;
        let mut p_6609: i64 = 0;
        let mut d_6610: f64 = f64::NAN;
        let mut a_6611: f64 = f64::NAN;
        let mut c_6612: Ta<f32> = <Ta<f32>>::u();
        let mut i_2_9577: i64 = 0;
        let mut l_3_9579: i64 = 0;
        let mut l_4_9580: i64 = 0;
        fc_6603 = S_6601.pc_.r().get(8);
        fd_6604 = S_6601.pc_.r().get(9);
        c_6612 = S_6601.wt_.get();
        self.f_fogTops_942(&S_6601, w_6602);
        i_6607 = 0;;
        'l1: while (i_6607 < 4) {
            l_6608 = 0;;
            'l2: while (l_6608 < 3) {
                c_6612.set(((i_6607 * 3) + l_6608), (fc_6603.get(l_6608) + (((fd_6604.get(l_6608) - fc_6603.get(l_6608)) * (i_6607 as f64)) * 0.24)));;
                l_6608 = l_6608 + 1;
            }
            i_6607 = i_6607 + 1;
        }
        y_6605 = 18;;
        'l3: while (y_6605 < 64) {
            x_6606 = 0;;
            'l4: while (x_6606 < 128) {
                l_3_9579 = l_g_LAY_6144.geti(((y_6605 * 128) + x_6606));;
                l_4_9580 = (if (l_3_9579 < 2) { 0 } else { (if (l_3_9579 < 5) { (l_3_9579 - 1) } else { (if (l_3_9579 == 5) { 4 } else { (if (y_6605 < 40) { 1 } else { (if (y_6605 < 44) { 2 } else { 3 }) }) }) }) });;
                p_6609 = (((y_6605 * 128) + x_6606) * 3);;
                i_2_9577 = l_4_9580;;
                'l5: while (i_2_9577 < 4) {
                    'c5: {
                        d_6610 = ((y_6605 as f64) - l_g_FT_6206.get(((i_2_9577 * 128) + x_6606)));;
                        if (d_6610 < 0.0) {
                            break 'c5;
                        }
                        a_6611 = (((if (d_6610 < 1.2) { 0.35 } else { (if (d_6610 < 3.0) { 0.65 } else { 1.0 }) }) * self.g_SHT_6205.at(i_2_9577)[1]) * w_6602);;
                        if ((i_2_9577 == 3) && (y_6605 > 48)) {
                            a_6611 = (a_6611 * m::max(0.3, (1.0 - (((y_6605 - 48) as f64) / 9.0))));;
                        }
                        { let t0 = p_6609; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6612.get((i_2_9577 * 3)) - (l_g_fb_5.geti(p_6609) as f64)) * a_6611)); l_g_fb_5.set(t0, t2);  };
                        { let t3 = (p_6609 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6612.get(((i_2_9577 * 3) + 1)) - (l_g_fb_5.geti((p_6609 + 1)) as f64)) * a_6611)); l_g_fb_5.set(t3, t5);  };
                        { let t6 = (p_6609 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6612.get(((i_2_9577 * 3) + 2)) - (l_g_fb_5.geti((p_6609 + 2)) as f64)) * a_6611)); l_g_fb_5.set(t6, t8);  };
                    }
                    i_2_9577 = i_2_9577 + 1;
                }
                x_6606 = x_6606 + 1;
            }
            y_6605 = y_6605 + 1;
        }
    }

    fn f_slide_947(&self, S_6662: &R<S6>, u_6663: f64, col_6664: &Arr<f64>, dk_6665: &Arr<f64>) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let mut i_6666: f64 = f64::NAN;
        let mut y_6667: i64 = 0;
        let mut x_6668: i64 = 0;
        let mut n_6669: f64 = f64::NAN;
        let mut y0_6670: i64 = 0;
        let mut head_6671: f64 = f64::NAN;
        let mut tail_6672: f64 = f64::NAN;
        let mut w_6673: f64 = f64::NAN;
        let mut f_6674: f64 = f64::NAN;
        let mut a_6675: f64 = f64::NAN;
        let mut rx_6676: f64 = f64::NAN;
        let mut ry_6677: f64 = f64::NAN;
        let mut d_6678: f64 = f64::NAN;
        let mut y_2_9612: i64 = 0;
        let mut n_3_9614: f64 = f64::NAN;
        let mut i_3_9617: i64 = 0;
        let mut x_3_9619: i64 = 0;
        let mut f_3_9621: f64 = f64::NAN;
        if ((u_6663 < 0.0) || (u_6663 > 15.0)) {
            return;
        }
        y0_6670 = 19;
        head_6671 = m::min(45.0, ((y0_6670 as f64) + ((u_6663 * u_6663) * 2.2)));
        tail_6672 = (if (u_6663 < 4.5) { (y0_6670 as f64) } else { ((y0_6670 as f64) + ((u_6663 - 4.5) * 7.0)) });
        y_6667 = i64f(m::floor(tail_6672));;
        'l1: while (((y_6667 as f64) <= head_6671) && (y_6667 < 46)) {
            n_6669 = (((y_6667 - y0_6670) as f64) / 26.0);;
            w_6673 = (1.6 + (n_6669 * 5.5));;
            i_6666 = (-w_6673);;
            'l2: while (i_6666 <= w_6673) {
                x_6668 = i64f(m::round(((81.0 - (n_6669 * 4.0)) + i_6666)));;
                f_6674 = self.g_NB_6154.r().get((((i32i(i64f(m::floor(((((y_6667 as f64) * 1.2) - (u_6663 * 11.0)) + 6400.0)))) & i32i(63)) * 256) + (i32i((x_6668 * 9)) & i32i(255))));;
                if ((f_6674 > (0.2 + ((m::abs(i_6666) / w_6673) * 0.3))) && (l_g_LAY_6144.geti(((y_6667 * 128) + x_6668)) != 4)) {
                    self.f_px_20_1(x_6668, y_6667, &(if (f_6674 > 0.62) { col_6664.clone() } else { (if (f_6674 > 0.48) { self.f_mix_4(&col_6664, &dk_6665, 0.45) } else { dk_6665.clone() }) }), 0.95);
                }
                i_6666 = i_6666 + 1.0;
            }
            y_6667 = y_6667 + 1;
        }
        if (u_6663 > 2.4) {
            f_3_9621 = self.f_clamp_2_0(((u_6663 - 2.4) / 4.0), 0, 1);;
            a_6675 = self.f_clamp_2_0(((15.0 - u_6663) / 6.0), 0, 1);;
            rx_6676 = (6.0 + (f_3_9621 * 24.0));
            ry_6677 = ((5.0 + (f_3_9621 * 13.0)) + ((u_6663 - 2.4) * 0.45));
            y_2_9612 = 0;;
            'l3: while ((y_2_9612 as f64) < ry_6677) {
                i_3_9617 = (-(i64f(m::ceil(rx_6676))));;
                'l4: while ((i_3_9617 as f64) <= rx_6676) {
                    'c4: {
                        d_6678 = ((((i_3_9617 * i_3_9617) as f64) / (rx_6676 * rx_6676)) + (((y_2_9612 * y_2_9612) as f64) / (ry_6677 * ry_6677)));
                        if (d_6678 > 1.0) {
                            break 'c4;
                        }
                        x_3_9619 = (76 + i_3_9617);;
                        if ((l_g_LAY_6144.geti((((45 - y_2_9612) * 128) + x_3_9619)) >= 4) && (l_g_LAY_6144.geti((((45 - y_2_9612) * 128) + x_3_9619)) < 6)) {
                            break 'c4;
                        }
                        n_3_9614 = ((self.g_NA_6153.r().get((((i32i((((y_2_9612 * 4) - i64f(m::floor((u_6663 * 3.0)))) + 640)) & i32i(63)) * 256) + (i32i((((i_3_9617 * 6) + (i64f(m::floor((u_6663 * 4.0))) * (if (i_3_9617 > 0) { (-1) } else { 1 }))) + 1024)) & i32i(255)))) * 0.6) + (self.g_NB_6154.r().get((((i32i(((y_2_9612 * 2) + 640)) & i32i(63)) * 256) + (i32i(((i_3_9617 * 3) + 700)) & i32i(255)))) * 0.4));;
                        if (n_3_9614 > ((0.2 + (d_6678 * 0.42)) + ((1.0 - a_6675) * 0.6))) {
                            self.f_px_20_1(x_3_9619, (45 - y_2_9612), &(if (n_3_9614 > 0.52) { col_6664.clone() } else { self.f_mix_4(&dk_6665, &col_6664, 0.55) }), (0.88 * m::min(1.0, (a_6675 * 1.5))));
                        }
                    }
                    i_3_9617 = i_3_9617 + 1;
                }
                y_2_9612 = y_2_9612 + 1;
            }
        }
    }

    fn f_plume_963(&self, S_6863: &R<S6>, a_6864: f64) {
        let mut i_6865: i64 = 0;
        let mut j_6866: i64 = 0;
        let mut x_6867: f64 = f64::NAN;
        let mut y_6868: f64 = f64::NAN;
        let mut n_6869: f64 = f64::NAN;
        let mut c_6870: Arr<f64> = <Arr<f64>>::u();
        let mut P_6871: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut q_6872: [f64; 3] = <[f64; 3]>::u();
        let mut k_6873: i64 = 0;
        let mut h_6874: f64 = f64::NAN;
        let mut m_6875: f64 = f64::NAN;
        let mut o_6876: i64 = 0;
        let mut g_6877: f64 = f64::NAN;
        if (a_6864 < 0.05) {
            return;
        }
        c_6870 = S_6863.pc_.r().get(8);
        P_6871 = Arr::<[f64; 3]>::of(vec![[75.0, 3.0, 30.0], [101.0, 4.0, 32.0], [53.0, 2.0, 20.0], [126.0, 4.0, 26.0]]);
        o_6876 = i64f(m::floor((S_6863.sx_.get() * 0.9)));
        i_6865 = 0;;
        'l1: while (i_6865 < 4) {
            q_6872 = P_6871.get(i_6865);;
            g_6877 = (0.72 + (0.28 * m::sin(((S_6863.clk_.get() * 0.7) + ((i_6865 * 2) as f64)))));;
            j_6866 = 0;;
            'l2: while ((j_6866 as f64) < (q_6872[2] * g_6877)) {
                x_6867 = (q_6872[0] - (j_6866 as f64));;
                y_6868 = ((self.g_RIMS_6157.atf(q_6872[1]).getf(q_6872[0]) - 1.0) - ((j_6866 as f64) * 0.07));;
                m_6875 = (((j_6866 as f64) / q_6872[2]) / g_6877);;
                h_6874 = (1.4 + ((3.2 * m::sin((m::min(1.0, (m_6875 * 1.6)) * 1.5))) * (1.0 - (m_6875 * 0.75))));;
                k_6873 = 0;;
                'l3: while ((k_6873 as f64) < h_6874) {
                    n_6869 = self.g_NA_6153.r().get((((i32i(((k_6873 * 3) + (i_6865 * 17))) & i32i(63)) * 256) + (i32i((((((j_6866 * 4) - (o_6876 * 4)) + (k_6873 * 5)) + (i_6865 * 60)) + 512000)) & i32i(255))));;
                    if (((n_6869 > (((m_6875 * 0.95) - 0.2) + (if (k_6873 < 1) { 0.0 } else { (((k_6873 as f64) / h_6874) * 0.3) }))) && ((y_6868 - (k_6873 as f64)) > 0.0)) && (x_6867 < 128.0)) {
                        self.f_px_20_0(x_6867, (y_6868 - (k_6873 as f64)), &c_6870, ((a_6864 * (if (n_6869 > 0.55) { 0.92 } else { 0.66 })) * (1.0 - (m_6875 * 0.5))));
                    }
                    k_6873 = k_6873 + 1;
                }
                j_6866 = j_6866 + 1;
            }
            i_6865 = i_6865 + 1;
        }
    }

    fn f_puff_946_1(&self, S_6649: &R<S6>, cx_6650: i64, by_6651: i64, rx_6652: f64, ry_6653: f64, seed_6654: f64, col_6655: &Arr<f64>, a_6656: f64) {
        let mut i_6657: i64 = 0;
        let mut j_6658: i64 = 0;
        let mut n_6659: f64 = f64::NAN;
        let mut d_6660: f64 = f64::NAN;
        let mut t_6661: f64 = f64::NAN;
        t_6661 = S_6649.clk_.get();
        j_6658 = 0;;
        'l1: while ((j_6658 as f64) <= ry_6653) {
            i_6657 = (-(i64f(m::ceil(rx_6652))));;
            'l2: while ((i_6657 as f64) <= rx_6652) {
                'c2: {
                    d_6660 = ((((i_6657 * i_6657) as f64) / (rx_6652 * rx_6652)) + (((j_6658 * j_6658) as f64) / (ry_6653 * ry_6653)));;
                    if (d_6660 > 1.0) {
                        break 'c2;
                    }
                    n_6659 = self.g_NB_6154.r().get((((i32f((((((j_6658 * 3) - i64f(m::floor((t_6661 * 5.0)))) as f64) + seed_6654) + 6400.0)) & i32i(63)) * 256) + (i32f((((((i_6657 * 5) as f64) + (seed_6654 * 7.0)) + (i64f(m::floor((t_6661 * 4.0))) as f64)) + 2560.0)) & i32i(255))));;
                    if (n_6659 > (0.28 + (d_6660 * 0.5))) {
                        self.f_px_20_1((cx_6650 + i_6657), (by_6651 - j_6658), &col_6655, (a_6656 * (if (n_6659 > 0.6) { 1.0 } else { 0.62 })));
                    }
                }
                i_6657 = i_6657 + 1;
            }
            j_6658 = j_6658 + 1;
        }
    }

    fn f_devil_948(&self, S_6679: &R<S6>, x_6680: f64, y_6681: f64, h_6682: f64, w_6683: f64, seed_6684: f64, lit_6685: &Arr<f64>, dk_6686: &Arr<f64>, a_6687: f64) {
        let mut j_6688: i64 = 0;
        let mut i_6689: i64 = 0;
        let mut X_6690: f64 = f64::NAN;
        let mut wd_6691: f64 = f64::NAN;
        let mut n_6692: f64 = f64::NAN;
        let mut t_6693: f64 = f64::NAN;
        let mut u_6694: f64 = f64::NAN;
        let mut e_6695: f64 = f64::NAN;
        t_6693 = S_6679.clk_.get();
        if ((a_6687 < 0.03) || (h_6682 < 2.0)) {
            return;
        }
        j_6688 = 0;;
        'l1: while ((j_6688 as f64) < h_6682) {
            u_6694 = ((j_6688 as f64) / h_6682);
            wd_6691 = ((0.7 + (w_6683 * (0.3 + (0.7 * u_6694)))) * (0.92 + (0.12 * m::sin((((j_6688 as f64) * 0.7) + seed_6684)))));;
            X_6690 = ((x_6680 + (((m::sin((((t_6693 * 1.1) + (u_6694 * 3.2)) + seed_6684)) * w_6683) * 0.5) * u_6694)) + (((u_6694 * u_6694) * w_6683) * 0.9));;
            i_6689 = (-(i64f(m::ceil(wd_6691))));;
            'l2: while ((i_6689 as f64) <= wd_6691) {
                'c2: {
                    if ((i_6689.abs() as f64) > wd_6691) {
                        break 'c2;
                    }
                    e_6695 = ((i_6689 as f64) / wd_6691);
                    n_6692 = (((m::sin((((e_6695 * 1.5) - (t_6693 * 5.0)) + ((j_6688 as f64) * 0.42))) * 0.55) - (e_6695 * 0.55)) + ((self.g_NB_6154.r().get((((i32i((j_6688 * 2)) & i32i(63)) * 256) + (i32i((((i_6689 * 6) + i64f(m::floor((t_6693 * 9.0)))) + 2560)) & i32i(255)))) - 0.5) * 0.9));;
                    if ((u_6694 > 0.78) && (n_6692 < (((u_6694 - 0.78) * 5.0) - 1.1))) {
                        break 'c2;
                    }
                    self.f_px_20_0((X_6690 + (i_6689 as f64)), (y_6681 - (j_6688 as f64)), &(if (n_6692 > 0.3) { lit_6685.clone() } else { (if (n_6692 > (-0.35)) { self.f_mix_4(&lit_6685, &dk_6686, 0.42) } else { (if (n_6692 > (-0.8)) { self.f_mix_4(&lit_6685, &dk_6686, 0.75) } else { dk_6686.clone() }) }) }), ((a_6687 * (if (w_6683 > 4.0) { 0.86 } else { 0.8 })) * (1.0 - (u_6694 * 0.3))));
                }
                i_6689 = i_6689 + 1;
            }
            j_6688 = j_6688 + 1;
        }
        self.f_puff_946_1(&S_6679, i64f(m::round(x_6680)), i64f(m::round(y_6681)), (2.0 + (w_6683 * 1.5)), (1.0 + (w_6683 * 0.6)), seed_6684, &lit_6685, (a_6687 * 0.8));
    }

    fn f_whirls_976(&self, S_6993: &R<S6>) {
        let mut a_6994: f64 = f64::NAN;
        let mut i_6995: i64 = 0;
        let mut q_6996: [f64; 7] = <[f64; 7]>::u();
        let mut x_6997: f64 = f64::NAN;
        let mut n_6998: f64 = f64::NAN;
        let mut g_6999: f64 = f64::NAN;
        a_6994 = (((S_6993.w_.r().get(0) * (S_6993.dw_.r().get(0) + (S_6993.dw_.r().get(1) * 0.7))) + ((S_6993.w_.r().get(1) * 0.8) * S_6993.dw_.r().get(0))) + S_6993.w_.r().get(2));
        n_6998 = S_6993.w_.r().get(2);
        if (a_6994 < 0.05) {
            return;
        }
        i_6995 = 0;;
        'l1: while (i_6995 < 3) {
            'c1: {
                q_6996 = self.g_DEV_6252.get(i_6995);;
                if (!tr(q_6996[6]) && (n_6998 < 0.05)) {
                    break 'c1;
                }
                g_6999 = (if tr(q_6996[6]) { a_6994 } else { n_6998 });
                x_6997 = ((((q_6996[0] + ((S_6993.clk_.get() * q_6996[4]) * (1.0 + n_6998))) + q_6996[5]) % 150.0) - 12.0);;
                self.f_devil_948(&S_6993, x_6997, q_6996[1], (q_6996[2] * m::min(1.0, (g_6999 * 1.3))), q_6996[3], ((i_6995 * 2) as f64), &self.f_mix_4(&S_6993.pc_.r().get(8), &S_6993.pc_.r().get(6), (0.2 + (0.35 * S_6993.dw_.r().get(1)))), &self.f_mix_4(&S_6993.pc_.r().get(9), &S_6993.pc_.r().get(4), 0.3), (m::min(1.0, g_6999) * 0.9));
            }
            i_6995 = i_6995 + 1;
        }
    }

    fn f_hl_24(&self, x_388: i64, y_389: i64, w_390: i64, c_391: &Arr<f64>, a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_1((x_388 + i_393), y_389, &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_tracks_969(&self, S_6935: &R<S6>) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let mut x_6936: i64 = 0;
        let mut a_6937: f64 = f64::NAN;
        let mut c_6938: Arr<f64> = <Arr<f64>>::u();
        let mut d_6939: f64 = f64::NAN;
        let mut x_2_9714: i64 = 0;
        let mut a_2_9715: f64 = f64::NAN;
        c_6938 = S_6935.pc_.r().get(7);
        d_6939 = (if (S_6935.cov_.get() > 0.6) { 0.8 } else { 0.5 });
        x_6936 = 0;;
        'l1: while (x_6936 < 128) {
            'c1: {
                a_6937 = S_6935.trk_.r().get(x_6936);;
                if ((a_6937 < 0.12) || (l_g_LAY_6144.geti(((50 * 128) + x_6936)) == 5)) {
                    break 'c1;
                }
                a_2_9715 = (m::min(1.0, (a_6937 * 1.6)) * d_6939);;
                if ((x_6936 % 3) != 0) {
                    self.f_px_20_1(x_6936, 50, &c_6938, a_2_9715);
                }
                self.f_px_20_1(x_6936, (50 + 1), &c_6938, (a_2_9715 * (if ((x_6936 % 3) != 0) { 0.55 } else { 0.9 })));
                if ((x_6936 % 3) != 1) {
                    self.f_px_20_1(x_6936, (50 - 3), &c_6938, (a_2_9715 * 0.5));
                }
            }
            x_6936 = x_6936 + 1;
        }
        if (S_6935.cut_.get() > 0.05) {
            x_2_9714 = i64f(m::round(S_6935.cutx_.get()));;
            self.f_hl_24((x_2_9714 - 2), 50, 5, &S_6935.pc_.r().get(3), S_6935.cut_.get());
            if (S_6935.cut_.get() > 0.5) {
                self.f_hl_24((x_2_9714 - 1), (50 - 1), 3, &S_6935.pc_.r().get(2), ((S_6935.cut_.get() - 0.5) * 2.0));
            }
        }
    }

    fn f_sandPx_962(&self, S_6852: &R<S6>, a_6853: f64) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let mut x_6854: i64 = 0;
        let mut y_6855: i64 = 0;
        let mut n_6856: f64 = f64::NAN;
        let mut c_6857: Arr<f64> = <Arr<f64>>::u();
        let mut o_6858: f64 = f64::NAN;
        let mut g_6859: f64 = f64::NAN;
        let mut l_6860: i64 = 0;
        let mut yy_6861: i64 = 0;
        let mut sp_6862: i64 = 0;
        if (a_6853 < 0.04) {
            return;
        }
        c_6857 = S_6852.pc_.r().get(8);
        o_6858 = S_6852.sx_.get();
        y_6855 = 42;;
        'l1: while (y_6855 < 64) {
            yy_6861 = (i32i((y_6855 * 5)) & i32i(63));
            sp_6862 = (i64f(m::floor((o_6858 * (0.6 + (((y_6855 - 42) as f64) * 0.03))))) + (y_6855 * 37));
            x_6854 = 0;;
            'l2: while (x_6854 < 128) {
                'c2: {
                    n_6856 = self.g_ND_6156.r().get(((yy_6861 * 256) + (i32f(((((x_6854 as f64) * 0.8) - (sp_6862 as f64)) + 256000.0)) & i32i(255))));;
                    g_6859 = (0.5 + (0.5 * m::sin(((((x_6854 + (y_6855 * 2)) as f64) - (o_6858 * 0.55)) * 0.045))));;
                    n_6856 = (n_6856 + (g_6859 * 0.16));;
                    l_6860 = l_g_LAY_6144.geti(((y_6855 * 128) + x_6854));;
                    if ((l_6860 == 5) || (n_6856 < (0.86 - (a_6853 * 0.13)))) {
                        break 'c2;
                    }
                    self.f_px_20_1(x_6854, y_6855, &c_6857, ((if ((x_6854 < 52) && (y_6855 > 53)) { 0.4 } else { 0.62 }) * m::min(1.0, (a_6853 * 1.3))));
                }
                x_6854 = x_6854 + 1;
            }
            y_6855 = y_6855 + 1;
        }
    }

    fn f_rect_23(&self, x_380: i64, y_381: i64, w_382: i64, h_383: i64, c_384: &Arr<f64>, a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_1((x_380 + i_387), (y_381 + j_386), &c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_vl_25(&self, x_394: i64, y_395: i64, h_396: i64, c_397: &Arr<f64>, a_398: f64) {
        let mut j_399: i64 = 0;
        j_399 = 0;
        'l1: while (j_399 < h_396) {
            self.f_px_20_1(x_394, (y_395 + j_399), &c_397, a_398);
            j_399 = j_399 + 1;
        }
    }

    fn f_slabs_967(&self, S_6912: &R<S6>, w_6913: f64) {
        let mut T_6914: i64 = 0;
        let mut i_6915: i64 = 0;
        let mut q_6916: [f64; 6] = <[f64; 6]>::u();
        let mut u_6917: f64 = f64::NAN;
        let mut x_6918: f64 = f64::NAN;
        let mut y_6919: f64 = f64::NAN;
        let mut s_6920: f64 = f64::NAN;
        let mut j_6921: i64 = 0;
        let mut e_6922: f64 = f64::NAN;
        let mut g_6923: f64 = f64::NAN;
        let mut f_6924: f64 = f64::NAN;
        let mut X_6925: i64 = 0;
        let mut Y_6926: i64 = 0;
        let mut sw_6927: i64 = 0;
        let mut sh_6928: i64 = 0;
        let mut j_3_9706: i64 = 0;
        if (w_6913 < 0.03) {
            return;
        }
        T_6914 = 21;
        i_6915 = 0;;
        'l1: while (i_6915 < 3) {
            'c1: {
                q_6916 = self.g_SLAB_6244.get(i_6915);;
                u_6917 = (((S_6912.clk_.get() + q_6916[5]) % (T_6914 as f64)) / (T_6914 as f64));;
                g_6923 = self.f_clamp_2_0((((w_6913 * 3.0) - 0.3) - ((i_6915 as f64) * 0.5)), 0, 1);
                if (g_6923 <= 0.02) {
                    break 'c1;
                }
                e_6922 = (if (u_6917 < 0.55) { m::pow((u_6917 / 0.55), 1.5) } else { 1.0 });;
                if (u_6917 > 0.9) {
                    break 'c1;
                }
                s_6920 = (((q_6916[4] * (0.55 + (0.45 * e_6922))) * (if (u_6917 > 0.6) { (1.0 - ((u_6917 - 0.6) / 0.3)) } else { 1.0 })) * g_6923);;
                x_6918 = (q_6916[0] + ((q_6916[2] - q_6916[0]) * e_6922));;
                y_6919 = (q_6916[1] + ((q_6916[3] - q_6916[1]) * e_6922));;
                j_6921 = 0;;
                'l2: while ((j_6921 as f64) <= (e_6922 * 24.0)) {
                    f_6924 = ((j_6921 as f64) / 24.0);
                    self.f_px_20_0((q_6916[0] + ((q_6916[2] - q_6916[0]) * f_6924)), ((q_6916[1] + ((q_6916[3] - q_6916[1]) * f_6924)) + 1.0), &S_6912.pc_.r().get(7), ((0.55 * g_6923) * m::min(1.0, ((0.9 - u_6917) * 6.0))));
                    j_6921 = j_6921 + 1;
                }
                if (s_6920 < 1.0) {
                    break 'c1;
                }
                if ((u_6917 < 0.6) && (u_6917 > 0.05)) {
                    j_3_9706 = 1;;
                    'l3: while (j_3_9706 < 9) {
                        self.f_px_20_0(((x_6918 + ((((j_3_9706 as f64) * (q_6916[0] - q_6916[2])) / 34.0) * 1.6)) + (s_6920 * 0.5)), ((y_6919 - ((j_3_9706 as f64) * 0.55)) - (self.f_hsh_84_0((j_3_9706 + i64f(m::floor((S_6912.clk_.get() * 6.0))))) * 2.0)), &S_6912.ice_.r().get(0), (0.65 * (1.0 - ((j_3_9706 as f64) / 9.0))));
                        j_3_9706 = j_3_9706 + 1;
                    }
                }
                X_6925 = i64f(m::round((x_6918 - (s_6920 / 2.0))));
                Y_6926 = i64f(m::round(y_6919));
                sw_6927 = i64f(m::round(s_6920));
                sh_6928 = 1.max(i64f(m::round((s_6920 * 0.5))));
                self.f_rect_23(X_6925, (Y_6926 - sh_6928), sw_6927, sh_6928, &S_6912.ice_.r().get(0), f64::NAN);
                self.f_hl_24(X_6925, Y_6926, sw_6927, &S_6912.ice_.r().get(1), f64::NAN);
                if (sw_6927 > 3) {
                    self.f_hl_24((X_6925 + 1), ((Y_6926 - sh_6928) - 1), (sw_6927 - 2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.9 * (0.5 + (0.5 * S_6912.dw_.r().get(0)))));
                    self.f_vl_25(((X_6925 + sw_6927) - 1), (Y_6926 - sh_6928), sh_6928, &S_6912.ice_.r().get(1), f64::NAN);
                }
            }
            i_6915 = i_6915 + 1;
        }
    }

    fn f_rcols_953(&self, S_6724: &R<S6>) {
        let mut D_6725: f64 = f64::NAN;
        let mut U_6726: f64 = f64::NAN;
        let mut N_6727: f64 = f64::NAN;
        let mut i_6728: i64 = 0;
        let mut j_6729: i64 = 0;
        let mut r_6730: [f64; 3] = <[f64; 3]>::u();
        let mut c_6731: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut h_6732: f64 = f64::NAN;
        let mut l_6733: f64 = f64::NAN;
        let mut q_6734: f64 = f64::NAN;
        D_6725 = S_6724.dw_.r().get(0);
        U_6726 = S_6724.dw_.r().get(1);
        N_6727 = S_6724.dw_.r().get(2);
        r_6730 = [1e-7, 1e-7, 1e-7];
        c_6731 = S_6724.pc_.get();
        h_6732 = S_6724.v_.r().hzr_.get();
        r_6730[0] = ((D_6725 + (U_6726 * 0.86)) + (N_6727 * 0.62));;
        r_6730[1] = ((D_6725 + (U_6726 * 0.74)) + (N_6727 * 0.64));;
        r_6730[2] = ((D_6725 + (U_6726 * 0.84)) + (N_6727 * 0.86));;
        l_6733 = ((1.0 - (0.12 * S_6724.v_.r().ovc_.get())) + (0.05 * S_6724.v_.r().w11_.get()));
        i_6728 = 0;;
        'l1: while (i_6728 < 9) {
            j_6729 = 0;;
            'l2: while (j_6729 < 3) {
                q_6734 = ((vg(&self.g_RBASE_6224.at(i_6728), j_6729) * vg(&r_6730, j_6729)) * l_6733);
                q_6734 = (q_6734 + ((c_6731.at(6).get(j_6729) - q_6734) * 0.1));;
                S_6724.rcol_.r().at(i_6728).set(j_6729, m::min(255.0, (q_6734 + ((c_6731.at(2).get(j_6729) - q_6734) * h_6732))));;
                j_6729 = j_6729 + 1;
            }
            i_6728 = i_6728 + 1;
        }
    }

    fn f_gust_978(&self, S_7004: &R<S6>, a_7005: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_7006: i64 = 0;
        let mut y_7007: i64 = 0;
        let mut n_7008: f64 = f64::NAN;
        let mut c_7009: Arr<f64> = <Arr<f64>>::u();
        let mut o_7010: i64 = 0;
        let mut g_7011: f64 = f64::NAN;
        let mut p_7012: i64 = 0;
        let mut m_7013: f64 = f64::NAN;
        c_7009 = S_7004.pc_.r().get(8);
        o_7010 = i64f(m::floor((S_7004.sx_.get() * 1.15)));
        y_7007 = 14;;
        'l1: while (y_7007 < 62) {
            x_7006 = 0;;
            'l2: while (x_7006 < 128) {
                'c2: {
                    g_7011 = m::sin(((((x_7006 as f64) + ((y_7007 as f64) * 0.8)) - (S_7004.sx_.get() * 0.9)) * 0.05));;
                    n_7008 = (self.g_ND_6156.r().get((((i32i((y_7007 * 2)) & i32i(63)) * 256) + (i32i((((x_7006 + y_7007) - o_7010) + 256000)) & i32i(255)))) + (g_7011 * 0.17));;
                    if (n_7008 < 0.6) {
                        break 'c2;
                    }
                    m_7013 = (((if (n_7008 > 0.72) { 0.34 } else { 0.18 }) * a_7005) * (if ((x_7006 < 52) && (y_7007 > 53)) { 0.6 } else { 1.0 }));;
                    p_7012 = (((y_7007 * 128) + x_7006) * 3);;
                    { let t0 = p_7012; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_7009.get(0) - (l_g_fb_5.geti(p_7012) as f64)) * m_7013)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (p_7012 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_7009.get(1) - (l_g_fb_5.geti((p_7012 + 1)) as f64)) * m_7013)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (p_7012 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_7009.get(2) - (l_g_fb_5.geti((p_7012 + 2)) as f64)) * m_7013)); l_g_fb_5.set(t6, t8);  };
                }
                x_7006 = x_7006 + 1;
            }
            y_7007 = y_7007 + 1;
        }
    }

    fn f_rc_952(&self, S_6722: &R<S6>, n_6723: i64) -> Arr<f64> {
        return S_6722.rcol_.r().get(n_6723);
    }

    fn f_puff_946_2(&self, S_6649: &R<S6>, cx_6650: i64, by_6651: i64, rx_6652: i64, ry_6653: i64, seed_6654: i64, col_6655: &Arr<f64>, a_6656: f64) {
        let mut i_6657: i64 = 0;
        let mut j_6658: i64 = 0;
        let mut n_6659: f64 = f64::NAN;
        let mut d_6660: f64 = f64::NAN;
        let mut t_6661: f64 = f64::NAN;
        t_6661 = S_6649.clk_.get();
        j_6658 = 0;;
        'l1: while (j_6658 <= ry_6653) {
            i_6657 = (-rx_6652);;
            'l2: while (i_6657 <= rx_6652) {
                'c2: {
                    d_6660 = ((((i_6657 * i_6657) as f64) / ((rx_6652 * rx_6652) as f64)) + (((j_6658 * j_6658) as f64) / ((ry_6653 * ry_6653) as f64)));;
                    if (d_6660 > 1.0) {
                        break 'c2;
                    }
                    n_6659 = self.g_NB_6154.r().get((((i32i(((((j_6658 * 3) - i64f(m::floor((t_6661 * 5.0)))) + seed_6654) + 6400)) & i32i(63)) * 256) + (i32i(((((i_6657 * 5) + (seed_6654 * 7)) + i64f(m::floor((t_6661 * 4.0)))) + 2560)) & i32i(255))));;
                    if (n_6659 > (0.28 + (d_6660 * 0.5))) {
                        self.f_px_20_1((cx_6650 + i_6657), (by_6651 - j_6658), &col_6655, (a_6656 * (if (n_6659 > 0.6) { 1.0 } else { 0.62 })));
                    }
                }
                i_6657 = i_6657 + 1;
            }
            j_6658 = j_6658 + 1;
        }
    }

    fn f_copterPx_960(&self, S_6830: &R<S6>) {
        let mut H_6831: R<S18> = <R<S18>>::u();
        let mut x_6832: i64 = 0;
        let mut y_6833: i64 = 0;
        let mut w_6834: Arr<f64> = <Arr<f64>>::u();
        let mut h_6835: Arr<f64> = <Arr<f64>>::u();
        let mut s_6836: Arr<f64> = <Arr<f64>>::u();
        let mut k_6837: Arr<f64> = <Arr<f64>>::u();
        let mut i_6838: i64 = 0;
        let mut j_6840: i64 = 0;
        let mut f_6841: f64 = f64::NAN;
        let mut ice_6842: bool = false;
        let mut sy_6843: i64 = 0;
        let mut bd_6844: Arr<f64> = <Arr<f64>>::u();
        let mut up_6845: f64 = f64::NAN;
        let mut bt_6846: Arr<f64> = <Arr<f64>>::u();
        let mut bl_6847: Arr<f64> = <Arr<f64>>::u();
        let mut a_6848: f64 = f64::NAN;
        let mut L2_6849: i64 = 0;
        let mut yy_6850: i64 = 0;
        let mut i_3_9657: i64 = 0;
        let mut i_4_9658: i64 = 0;
        let mut i_5_9659: i64 = 0;
        H_6831 = S_6830.H_.get();
        x_6832 = i64f(m::round(H_6831.x_.get()));
        y_6833 = i64f(m::round(H_6831.y_.get()));
        w_6834 = self.f_rc_952(&S_6830, 0);
        h_6835 = self.f_rc_952(&S_6830, 1);
        s_6836 = self.f_rc_952(&S_6830, 2);
        k_6837 = self.f_rc_952(&S_6830, 3);
        f_6841 = H_6831.spin_.get();
        ice_6842 = ((S_6830.cov_.get() > 0.42) && (f_6841 < 0.1));
        if (H_6831.air_.get() > 0.15) {
            sy_6843 = (if ((x_6832 < 27) && (x_6832 > 9)) { 47 } else { (if (x_6832 > 118) { 33 } else { (if (x_6832 > 109) { 40 } else { (if (x_6832 > 100) { 46 } else { 48 }) }) }) });
            i_6838 = (-3);;
            'l1: while (i_6838 < 4) {
                self.f_px_20_1((x_6832 + i_6838), sy_6843, &S_6830.pc_.r().get(7), ((0.42 * S_6830.dw_.r().get(0)) + 0.25));
                i_6838 = i_6838 + 1;
            }
        }
        if ((f_6841 > 0.4) && (H_6831.air_.get() < 0.5)) {
            self.f_puff_946_2(&S_6830, x_6832, (i64f(m::round(self.g_PAD_6233.atf((if ((H_6831.air_.get() > 0.02) && (H_6831.u_.get() > 3.0)) { H_6831.go_.get() } else { H_6831.at_.get() }))[1])) + 1), 9, 3, 3, &(if (S_6830.cov_.get() > 0.6) { S_6830.ice_.r().get(0) } else { S_6830.pc_.r().get(6) }), (((1.0 - (H_6831.air_.get() * 2.0)) * 0.7) * f_6841));
        }
        bd_6844 = self.f_mix_4(&k_6837, &self.f_rc_952(&S_6830, 6), 0.45);
        up_6845 = ((0.3 * S_6830.dw_.r().get(1)) + (0.5 * S_6830.dw_.r().get(2)));
        bt_6846 = self.f_mix_4(&s_6836, &w_6834, up_6845);
        bl_6847 = self.f_mix_4(&self.f_mix_4(&k_6837, &self.f_rc_952(&S_6830, 6), 0.35), &w_6834, up_6845);
        i_3_9657 = (-1);;
        'l2: while (i_3_9657 < 2) {
            self.f_px_20_1((x_6832 + (i_3_9657 * 5)), y_6833, &bl_6847, f64::NAN);
            self.f_px_20_1((x_6832 + (i_3_9657 * 4)), (y_6833 - 1), &bl_6847, f64::NAN);
            self.f_px_20_1((x_6832 + (i_3_9657 * 3)), (y_6833 - 2), &bl_6847, f64::NAN);
            self.f_px_20_1((x_6832 + (i_3_9657 * 2)), y_6833, &s_6836, f64::NAN);
            self.f_px_20_1((x_6832 + (i_3_9657 * 2)), (y_6833 - 1), &s_6836, f64::NAN);
            i_3_9657 = (i_3_9657 + 2);;
        }
        self.f_rect_23((x_6832 - 2), (y_6833 - 4), 5, 3, &bd_6844, f64::NAN);
        self.f_hl_24((x_6832 - 2), (y_6833 - 4), 5, &bt_6846, f64::NAN);
        self.f_vl_25(x_6832, (y_6833 - 8), 4, &bl_6847, f64::NAN);
        j_6840 = 0;;
        'l3: while (j_6840 < 2) {
            yy_6850 = ((y_6833 - 8) + (j_6840 * 2));;
            if (f_6841 > 0.62) {
                a_6848 = (m::sin(((S_6830.clk_.get() * 8.0) + ((j_6840 * 2) as f64))) * 5.0);;
                i_4_9658 = (-6);;
                'l4: while (i_4_9658 < 7) {
                    self.f_px_20_1((x_6832 + i_4_9658), yy_6850, &(if (m::abs(((i_4_9658 as f64) - a_6848)) < 1.6) { w_6834.clone() } else { self.f_mix_4(&k_6837, &w_6834, 0.4) }), (if (i_4_9658.abs() > 4) { 0.32 } else { 0.55 }));
                    i_4_9658 = i_4_9658 + 1;
                }
            } else {
                L2_6849 = (if (f_6841 < 0.02) { 6 } else { 3.max(i64f(m::round((6.0 * m::abs(m::cos((H_6831.ph_.get() + ((j_6840 as f64) * 1.3)))))))) });;
                i_5_9659 = (-L2_6849);;
                'l5: while (i_5_9659 <= L2_6849) {
                    self.f_px_20_1((x_6832 + i_5_9659), yy_6850, &(if (ice_6842 && !(j_6840 != 0)) { S_6830.ice_.r().get(0) } else { bl_6847.clone() }), f64::NAN);
                    i_5_9659 = i_5_9659 + 1;
                }
            }
            j_6840 = j_6840 + 1;
        }
        if (S_6830.dw_.r().get(2) > 0.4) {
            self.f_px_20_1((x_6832 + 1), (y_6833 - 3), &Arr::of(vec![124.0, 255.0, 176.0]), ((0.5 + (0.5 * m::sin((S_6830.clk_.get() * 1.3)))) * S_6830.dw_.r().get(2)));
        }
    }

    fn f_lift_954(&self, x_6735: i64) -> i64 {
        let mut d_6736: f64 = f64::NAN;
        d_6736 = m::abs(((x_6735 as f64) - 58.5));
        return (if (d_6736 < 2.6) { 1 } else { 0 });
    }

    fn f_wheel_955(&self, S_6737: &R<S6>, x_6738: i64, y_6739: i64, far_6740: i64, a_6741: f64) {
        let mut c_6742: Arr<f64> = <Arr<f64>>::u();
        let mut i_6743: i64 = 0;
        let mut j_6744: i64 = 0;
        let mut b_6745: Arr<f64> = <Arr<f64>>::u();
        let mut n_6746: [f64; 2] = <[f64; 2]>::u();
        let mut j_2_9636: i64 = 0;
        let mut i_3_9638: i64 = 0;
        c_6742 = self.f_rc_952(&S_6737, 3);
        b_6745 = (if (far_6740 != 0) { self.f_mix_4(&c_6742, &S_6737.pc_.r().get(7), 0.45) } else { c_6742.clone() });
        j_6744 = 0;;
        'l1: while (j_6744 < 5) {
            i_6743 = 0;;
            'l2: while (i_6743 < 5) {
                if (self.st.char_at(self.g_WHL_6227.get(j_6744), (i_6743 as f64)) == Sym(113)) {
                    self.f_px_20_1(((x_6738 - 2) + i_6743), ((y_6739 - 4) + j_6744), &b_6745, f64::NAN);
                }
                i_6743 = i_6743 + 1;
            }
            j_6744 = j_6744 + 1;
        }
        if !(far_6740 != 0) {
            self.f_px_20_1(x_6738, (y_6739 - 2), &self.f_rc_952(&S_6737, 1), f64::NAN);
            i_3_9638 = (((i64f(m::floor((a_6741 * 1.1))) % 8) + 8) % 8);;
            j_2_9636 = 0;;
            'l3: while (j_2_9636 < 8) {
                n_6746 = self.g_NOT_6228.get(((i_3_9638 + j_2_9636) % 8));
                self.f_px_20_0(((((x_6738 - 2) as f64) + n_6746[0]) + ((if (n_6746[0] > 1.0) { 1 } else { 0 }) as f64)), ((((y_6739 - 4) as f64) + n_6746[1]) + ((if (n_6746[1] > 1.0) { 1 } else { 0 }) as f64)), &self.f_rc_952(&S_6737, 2), f64::NAN);
                j_2_9636 = (j_2_9636 + 4);;
            }
        }
    }

    fn f_seg_951_0(&self, x0_6716: i64, y0_6717: i64, x1_6718: i64, y1_6719: i64, c_6720: &Arr<f64>, th_6721: i64) {
        self.f_line_26((x0_6716 as f64), (y0_6717 as f64), (x1_6718 as f64), (y1_6719 as f64), &c_6720, f64::NAN);
        if (th_6721 != 0) {
            self.f_line_26((x0_6716 as f64), ((y0_6717 + 1) as f64), (x1_6718 as f64), ((y1_6719 + 1) as f64), &c_6720, f64::NAN);
        }
    }

    fn f_seg_951_1(&self, x0_6716: i64, y0_6717: i64, x1_6718: f64, y1_6719: f64, c_6720: &Arr<f64>, th_6721: f64) {
        self.f_line_26((x0_6716 as f64), (y0_6717 as f64), x1_6718, y1_6719, &c_6720, f64::NAN);
        if tr(th_6721) {
            self.f_line_26((x0_6716 as f64), ((y0_6717 + 1) as f64), x1_6718, (y1_6719 + 1.0), &c_6720, f64::NAN);
        }
    }

    fn f_seg_951_2(&self, x0_6716: f64, y0_6717: f64, x1_6718: f64, y1_6719: f64, c_6720: &Arr<f64>, th_6721: f64) {
        self.f_line_26(x0_6716, y0_6717, x1_6718, y1_6719, &c_6720, f64::NAN);
        if tr(th_6721) {
            self.f_line_26(x0_6716, (y0_6717 + 1.0), x1_6718, (y1_6719 + 1.0), &c_6720, f64::NAN);
        }
    }

    fn f_headPx_957(&self, S_6787: &R<S6>, x_6788: i64, y_6789: i64, hd_6790: f64, hp_6791: f64, w_6792: &Arr<f64>, h_6793: &Arr<f64>, s_6794: &Arr<f64>, ice_6795: &Arr<f64>) {
        let mut o_6796: i64 = 0;
        let mut l_6797: Arr<f64> = <Arr<f64>>::u();
        let mut g_6798: Arr<f64> = <Arr<f64>>::u();
        let mut up_6799: i64 = 0;
        let mut ly_6800: i64 = 0;
        let mut fx_6801: i64 = 0;
        o_6796 = i64f(m::round((hd_6790 * 1.4)));
        l_6797 = self.f_rc_952(&S_6787, 6);
        g_6798 = self.f_rc_952(&S_6787, 5);
        up_6799 = (if (hp_6791 > 0.6) { 1 } else { 0 });
        self.f_rect_23(((x_6788 - 3) + (if (o_6796 > 0) { 1 } else { 0 })), (y_6789 - 3), 7, 3, &w_6792, f64::NAN);
        self.f_hl_24(((x_6788 - 3) + (if (o_6796 > 0) { 1 } else { 0 })), (y_6789 - 1), 7, &h_6793, f64::NAN);
        if (up_6799 != 0) {
            self.f_hl_24((x_6788 - 2), (y_6789 - 4), 5, &w_6792, f64::NAN);
        }
        ly_6800 = ((y_6789 - 2) - up_6799);
        fx_6801 = ((x_6788 + (o_6796 * 2)) + (if (o_6796 > 0) { 1 } else { 0 }));
        if (o_6796 == 0) {
            self.f_px_20_1((fx_6801 - 1), ly_6800, &l_6797, f64::NAN);
            self.f_px_20_1((fx_6801 + 1), ly_6800, &l_6797, f64::NAN);
            self.f_px_20_1((fx_6801 + 1), (ly_6800 - (if (up_6799 != 0) { 0 } else { 0 })), &l_6797, f64::NAN);
        } else {
            self.f_rect_23((fx_6801 + (if (o_6796 > 0) { (-1) } else { 0 })), ly_6800, 2, (2 - up_6799), &l_6797, f64::NAN);
            self.f_px_20_1((fx_6801 + (if (o_6796 > 0) { 0 } else { 1 })), ly_6800, &g_6798, f64::NAN);
        }
        if (ice_6795.clone().some() && (S_6787.cov_.get() > 0.7)) {
            self.f_hl_24(((x_6788 - 2) + (if (o_6796 > 0) { 1 } else { 0 })), ((y_6789 - 4) - up_6799), 5, &ice_6795, f64::NAN);
        }
    }

    fn f_roverPx_956(&self, S_6747: &R<S6>) {
        let mut R_6748: R<S17> = <R<S17>>::u();
        let mut x_6749: i64 = 0;
        let mut l0_6750: i64 = 0;
        let mut l1_6751: i64 = 0;
        let mut l2_6752: i64 = 0;
        let mut b_6753: i64 = 0;
        let mut y_6754: i64 = 0;
        let mut i_6755: i64 = 0;
        let mut w_6757: Arr<f64> = <Arr<f64>>::u();
        let mut h_6758: Arr<f64> = <Arr<f64>>::u();
        let mut s_6759: Arr<f64> = <Arr<f64>>::u();
        let mut k_6760: Arr<f64> = <Arr<f64>>::u();
        let mut pn_6761: Arr<f64> = <Arr<f64>>::u();
        let mut pl_6762: Arr<f64> = <Arr<f64>>::u();
        let mut U_6763: f64 = f64::NAN;
        let mut D_6764: f64 = f64::NAN;
        let mut ice_6765: Arr<f64> = <Arr<f64>>::u();
        let mut sa_6766: f64 = f64::NAN;
        let mut sl_6767: i64 = 0;
        let mut dk_6768: Arr<f64> = <Arr<f64>>::u();
        let mut by_6769: i64 = 0;
        let mut sx_6770: i64 = 0;
        let mut sy_6771: i64 = 0;
        let mut hx_6772: f64 = f64::NAN;
        let mut hy_6773: f64 = f64::NAN;
        let mut dx_6774: f64 = f64::NAN;
        let mut dy_6775: f64 = f64::NAN;
        let mut d_6776: f64 = f64::NAN;
        let mut a_6777: f64 = f64::NAN;
        let mut q_6778: f64 = f64::NAN;
        let mut ex_6779: f64 = f64::NAN;
        let mut ey_6780: f64 = f64::NAN;
        let mut f_6781: f64 = f64::NAN;
        let mut an_6782: f64 = f64::NAN;
        let mut mx_6783: i64 = 0;
        let mut my_6784: i64 = 0;
        let mut tx_6785: f64 = f64::NAN;
        let mut ty_6786: f64 = f64::NAN;
        let mut i_2_9640: i64 = 0;
        let mut i_3_9641: i64 = 0;
        let mut hx_2_9642: i64 = 0;
        let mut hy_2_9643: i64 = 0;
        R_6748 = S_6747.R_.get();
        x_6749 = i64f(m::round(R_6748.x_.get()));
        l0_6750 = self.f_lift_954((x_6749 - 8));
        l1_6751 = self.f_lift_954(x_6749);
        l2_6752 = self.f_lift_954((x_6749 + 8));
        b_6753 = i64f(m::round(((((l0_6750 + l1_6751) + l2_6752) as f64) / 3.0)));
        y_6754 = (50 - b_6753);
        w_6757 = self.f_rc_952(&S_6747, 0);
        h_6758 = self.f_rc_952(&S_6747, 1);
        s_6759 = self.f_rc_952(&S_6747, 2);
        k_6760 = self.f_rc_952(&S_6747, 3);
        pn_6761 = (if (S_6747.dust_.get() > 0.02) { self.f_mix_4(&self.f_rc_952(&S_6747, 4), &self.f_rc_952(&S_6747, 8), (S_6747.dust_.get() * 0.72)) } else { self.f_rc_952(&S_6747, 4) });
        pl_6762 = (if (S_6747.dust_.get() > 0.02) { self.f_mix_4(&self.f_rc_952(&S_6747, 5), &self.f_rc_952(&S_6747, 8), (S_6747.dust_.get() * 0.6)) } else { self.f_rc_952(&S_6747, 5) });
        U_6763 = S_6747.dw_.r().get(1);
        D_6764 = S_6747.dw_.r().get(0);
        ice_6765 = (if (S_6747.cov_.get() > 0.42) { S_6747.ice_.r().get(0) } else { <Arr<f64>>::u() });
        sa_6766 = ((((0.3 * D_6764) * (if (S_6747.v_.r().ctr_.get() > 0.7) { 1.0 } else { 0.6 })) + ((0.42 * U_6763) * S_6747.v_.r().sun_.get())) + (0.2 * S_6747.dw_.r().get(2)));
        sl_6767 = i64f(m::round((12.0 + ((22.0 * U_6763) * S_6747.v_.r().sun_.get()))));
        i_6755 = (-11);;
        'l1: while (i_6755 < sl_6767) {
            self.f_px_20_1((x_6749 + i_6755), (50 + 1), &S_6747.pc_.r().get(7), sa_6766);
            if (i_6755 > (-9)) {
                self.f_px_20_1(((x_6749 + i_6755) + 1), 50, &S_6747.pc_.r().get(7), (sa_6766 * 0.8));
            }
            if ((U_6763 > 0.3) && (i_6755 > 4)) {
                self.f_px_20_1((x_6749 + i_6755), (50 - 1), &S_6747.pc_.r().get(7), (sa_6766 * 0.6));
            }
            i_6755 = i_6755 + 1;
        }
        self.f_wheel_955(&S_6747, (x_6749 - 5), ((50 - 1) - l0_6750), 1, 0.0);
        self.f_wheel_955(&S_6747, (x_6749 + 3), ((50 - 1) - l1_6751), 1, 0.0);
        self.f_wheel_955(&S_6747, (x_6749 + 11), ((50 - 1) - l2_6752), 1, 0.0);
        self.f_wheel_955(&S_6747, (x_6749 - 8), (50 - l0_6750), 0, R_6748.w_.get());
        self.f_wheel_955(&S_6747, x_6749, (50 - l1_6751), 0, (R_6748.w_.get() + 1.0));
        self.f_wheel_955(&S_6747, (x_6749 + 8), (50 - l2_6752), 0, (R_6748.w_.get() + 2.0));
        dk_6768 = self.f_mix_4(&k_6760, &self.f_rc_952(&S_6747, 6), 0.55);
        by_6769 = (y_6754 - 5);
        self.f_seg_951_0((x_6749 + 2), (y_6754 - 7), (x_6749 + 8), ((50 - 3) - l2_6752), &dk_6768, 1);
        self.f_seg_951_0((x_6749 + 2), (y_6754 - 7), (x_6749 - 4), (by_6769 - 1), &dk_6768, 1);
        self.f_seg_951_0((x_6749 - 4), by_6769, (x_6749 - 8), ((50 - 3) - l0_6750), &dk_6768, 1);
        self.f_seg_951_0((x_6749 - 4), by_6769, x_6749, ((50 - 3) - l1_6751), &dk_6768, 1);
        self.f_px_20_1((x_6749 + 2), (y_6754 - 6), &h_6758, f64::NAN);
        self.f_px_20_1((x_6749 - 4), by_6769, &h_6758, f64::NAN);
        self.f_px_20_1((x_6749 - 8), ((50 - 2) - l0_6750), &h_6758, f64::NAN);
        self.f_px_20_1(x_6749, ((50 - 2) - l1_6751), &h_6758, f64::NAN);
        self.f_px_20_1((x_6749 + 8), ((50 - 2) - l2_6752), &h_6758, f64::NAN);
        self.f_hl_24((x_6749 - 8), (y_6754 - 9), 17, &w_6757, f64::NAN);
        self.f_hl_24((x_6749 - 8), (y_6754 - 8), 17, &h_6758, f64::NAN);
        self.f_hl_24((x_6749 - 7), (y_6754 - 7), 15, &s_6759, f64::NAN);
        self.f_px_20_1((x_6749 - 5), (y_6754 - 8), &self.f_rc_952(&S_6747, 7), f64::NAN);
        self.f_px_20_1((x_6749 - 4), (y_6754 - 8), &self.f_rc_952(&S_6747, 7), f64::NAN);
        self.f_px_20_1((x_6749 + 8), (y_6754 - 8), &(if (S_6747.lamp_.get() > 0.2) { self.f_mix_4(&h_6758, &Arr::of(vec![255.0, 242.0, 184.0]), S_6747.lamp_.get()) } else { k_6760.clone() }), f64::NAN);
        i_2_9640 = (-12);;
        'l2: while (i_2_9640 < 8) {
            self.f_px_20_1((x_6749 + i_2_9640), (y_6754 - 11), &(if ((i_2_9640 == (-12)) || (((i_2_9640 + 12) % 5) == 4)) { pl_6762.clone() } else { pn_6761.clone() }), f64::NAN);
            self.f_px_20_1((x_6749 + i_2_9640), (y_6754 - 10), &(if (((i_2_9640 + 12) % 5) == 4) { pl_6762.clone() } else { self.f_mix_4(&pn_6761, &k_6760, 0.25) }), f64::NAN);
            i_2_9640 = i_2_9640 + 1;
        }
        if ice_6765.clone().some() {
            i_3_9641 = (-12);;
            'l3: while (i_3_9641 < 8) {
                if ((S_6747.cov_.get() > 0.7) || (self.f_hsh_84_0((i_3_9641 + 90)) < (S_6747.cov_.get() * 1.3))) {
                    self.f_px_20_1((x_6749 + i_3_9641), (y_6754 - 12), &ice_6765, f64::NAN);
                }
                i_3_9641 = i_3_9641 + 1;
            }
        }
        self.f_vl_25((x_6749 - 9), (y_6754 - 14), 3, &s_6759, f64::NAN);
        self.f_hl_24((x_6749 - 11), (y_6754 - 16), 4, &h_6758, f64::NAN);
        self.f_hl_24((x_6749 - 10), (y_6754 - 15), 3, &w_6757, f64::NAN);
        self.f_px_20_1((x_6749 - 11), (y_6754 - 17), &w_6757, f64::NAN);
        sx_6770 = (x_6749 + 8);
        sy_6771 = (y_6754 - 8);
        hx_6772 = ((x_6749 as f64) + R_6748.hx_.get());
        hy_6773 = (((50 - 50) as f64) + R_6748.hy_.get());
        dx_6774 = (hx_6772 - (sx_6770 as f64));
        dy_6775 = (hy_6773 - (sy_6771 as f64));
        d_6776 = m::sqrt(((dx_6774 * dx_6774) + (dy_6775 * dy_6775)));
        a_6777 = m::min(6.9, (d_6776 / 2.0));
        q_6778 = m::sqrt(m::max(0.0, (49.0 - (a_6777 * a_6777))));
        ex_6779 = ((((sx_6770 as f64) + hx_6772) / 2.0) + (((dy_6775 / d_6776) * q_6778) * 0.8));
        ey_6780 = ((((sy_6771 as f64) + hy_6773) / 2.0) - (((dx_6774 / d_6776) * q_6778) * 0.8));
        if (d_6776 > 0.1) {
            self.f_seg_951_1(sx_6770, sy_6771, ex_6779, ey_6780, &h_6758, f64::NAN);
            self.f_seg_951_2(ex_6779, ey_6780, hx_6772, hy_6773, &h_6758, f64::NAN);
            self.f_px_20_0(ex_6779, ey_6780, &w_6757, f64::NAN);
        }
        hx_2_9642 = i64f(m::round(hx_6772));;
        hy_2_9643 = i64f(m::round(hy_6773));;
        self.f_rect_23((hx_2_9642 - 1), (hy_2_9643 - 1), 3, 2, &s_6759, f64::NAN);
        self.f_px_20_1(hx_2_9642, (hy_2_9643 - 1), &self.f_rc_952(&S_6747, 7), f64::NAN);
        if (R_6748.hy_.get() > 45.0) {
            self.f_px_20_1(hx_2_9642, (hy_2_9643 + 1), &k_6760, f64::NAN);
            if (50 > (hy_2_9643 + 1)) {
                self.f_px_20_1(hx_2_9642, (hy_2_9643 + 2), &h_6758, f64::NAN);
            }
        }
        f_6781 = R_6748.fold_.get();
        an_6782 = ((3.141592653589793 / 2.0) * (1.0 + f_6781));
        mx_6783 = (x_6749 + 6);
        my_6784 = (y_6754 - 12);
        tx_6785 = ((mx_6783 as f64) + (m::cos(an_6782) * 9.0));
        ty_6786 = ((my_6784 as f64) - (m::sin(an_6782) * 8.0));
        if (f_6781 > 0.97) {
            ty_6786 = ((my_6784 - 1) as f64);;
        }
        self.f_seg_951_1(mx_6783, my_6784, tx_6785, ty_6786, &h_6758, f64::NAN);
        if (f_6781 < 0.03) {
            self.f_vl_25((mx_6783 + 1), (my_6784 - 8), 9, &s_6759, f64::NAN);
        }
        self.f_headPx_957(&S_6747, i64f(m::round(tx_6785)), i64f(m::round(ty_6786)), R_6748.hd_.get(), R_6748.hp_.get(), &w_6757, &h_6758, &s_6759, &ice_6765);
    }

    fn f_drift_968(&self, S_6929: &R<S6>) {
        let mut h_6930: f64 = f64::NAN;
        let mut x_6931: i64 = 0;
        let mut i_6932: i64 = 0;
        let mut y_6933: f64 = f64::NAN;
        let mut j_6934: i64 = 0;
        h_6930 = S_6929.bank_.get();
        x_6931 = i64f(m::round(S_6929.R_.r().x_.get()));
        if (h_6930 < 0.1) {
            return;
        }
        i_6932 = (-19);;
        'l1: while (i_6932 < 13) {
            y_6933 = ((h_6930 * 2.7) * m::max(0.0, (1.0 - (((i_6932 + 6).abs() as f64) / ((if (i_6932 < (-6)) { 13 } else { 18 }) as f64)))));;
            j_6934 = 0;
            'l2: while ((j_6934 as f64) < y_6933) {
                self.f_px_20_1((x_6931 + i_6932), (50 - j_6934), &(if ((j_6934 as f64) > (y_6933 - 1.2)) { S_6929.pc_.r().get(6) } else { self.f_mix_4(&S_6929.pc_.r().get(6), &S_6929.pc_.r().get(7), 0.35) }), f64::NAN);
                j_6934 = j_6934 + 1;
            }
            i_6932 = i_6932 + 1;
        }
    }

    fn f_addpx_22(&self, x_375: i64, y_376: i64, c_377: &Arr<f64>, a_378: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_379: i64 = 0;
        let mut x_2_7096: i64 = 0;
        let mut y_2_7097: i64 = 0;
        let mut c_2_7098: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_7099: f64 = f64::NAN;
        x_2_7096 = x_375;;
        y_2_7097 = y_376;;
        if (((((x_2_7096 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7096 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7097 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7097 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7098 = self.f_C_1(&c_377);;
        a_2_7099 = (if a_378.is_nan() { 1.0 } else { a_378 });;
        i_379 = (((y_2_7097 * 128) + x_2_7096) * 3);
        l_g_fb_5.set(i_379, m::min(255.0, ((l_g_fb_5.geti(i_379) as f64) + (c_2_7098.get(0) * a_2_7099))));;
        l_g_fb_5.set((i_379 + 1), m::min(255.0, ((l_g_fb_5.geti((i_379 + 1)) as f64) + (c_2_7098.get(1) * a_2_7099))));;
        l_g_fb_5.set((i_379 + 2), m::min(255.0, ((l_g_fb_5.geti((i_379 + 2)) as f64) + (c_2_7098.get(2) * a_2_7099))));;
    }

    fn f_lampPx_958(&self, S_6802: &R<S6>) {
        let l_g_LAY_6144 = self.g_LAY_6144.sl();
        let mut R_6803: R<S17> = <R<S17>>::u();
        let mut a_6804: f64 = f64::NAN;
        let mut x_6805: i64 = 0;
        let mut i_6806: i64 = 0;
        let mut j_6807: i64 = 0;
        let mut y_6808: i64 = 0;
        let mut d_6809: f64 = f64::NAN;
        let mut w_6810: f64 = f64::NAN;
        let mut h_6811: f64 = f64::NAN;
        let mut X_6812: i64 = 0;
        let mut l_6813: i64 = 0;
        let mut j_3_9645: i64 = 0;
        let mut i_3_9647: i64 = 0;
        let mut d_3_9649: f64 = f64::NAN;
        R_6803 = S_6802.R_.get();
        a_6804 = S_6802.lamp_.get();
        x_6805 = i64f(m::round(R_6803.x_.get()));
        w_6810 = (S_6802.dw_.r().get(2) * (1.0 - (0.4 * S_6802.v_.r().w11_.get())));
        if (w_6810 > 0.03) {
            j_6807 = (-2);;
            'l1: while (j_6807 < 4) {
                i_6806 = (-9);;
                'l2: while (i_6806 < 10) {
                    d_6809 = (1.0 - m::sqrt(((((i_6806 * i_6806) as f64) / 90.0) + (((j_6807 * j_6807) as f64) / 9.0))));;
                    if (d_6809 > 0.0) {
                        self.f_addpx_22((x_6805 + i_6806), (45 + j_6807), &Arr::of(vec![255.0, 122.0, 52.0]), (((w_6810 * 0.34) * d_6809) * (0.85 + (0.15 * m::sin((S_6802.clk_.get() * 0.9))))));
                    }
                    i_6806 = i_6806 + 1;
                }
                j_6807 = j_6807 + 1;
            }
        }
        if (a_6804 < 0.03) {
            return;
        }
        a_6804 = (a_6804 * (0.9 + (0.1 * m::sin((S_6802.clk_.get() * (if (S_6802.v_.r().w11_.get() > 0.5) { 1.6 } else { 0.5 }))))));;
        i_3_9647 = 0;;
        'l3: while (i_3_9647 < 40) {
            h_6811 = (1.0 + ((i_3_9647 as f64) * 0.2));
            j_3_9645 = i64f(m::ceil(((-h_6811) * 0.7)));;
            'l4: while ((j_3_9645 as f64) <= h_6811) {
                'c4: {
                    X_6812 = ((x_6805 + 11) + i_3_9647);;
                    y_6808 = (((50 - 7) + i64f(m::round(((i_3_9647 as f64) * 0.12)))) + j_3_9645);;
                    if (((X_6812 > 127) || (y_6808 > 55)) || (y_6808 < 0)) {
                        break 'c4;
                    }
                    l_6813 = l_g_LAY_6144.geti(((y_6808 * 128) + X_6812));
                    d_3_9649 = ((1.0 - ((i_3_9647 as f64) / 40.0)) * (1.0 - ((j_3_9645.abs() as f64) / (h_6811 + 1.0))));;
                    d_3_9649 = (d_3_9649 * (if (l_6813 == 5) { 0.75 } else { (if (l_6813 > 5) { 1.1 } else { S_6802.airy_.get() }) }));;
                    self.f_addpx_22(X_6812, y_6808, &Arr::of(vec![255.0, 216.0, 140.0]), ((a_6804 * 0.62) * d_3_9649));
                }
                j_3_9645 = j_3_9645 + 1;
            }
            i_3_9647 = i_3_9647 + 1;
        }
        self.f_px_20_1((x_6805 + 9), (50 - 8), &Arr::of(vec![255.0, 251.0, 224.0]), a_6804);
    }

    fn f_fogFront_944(&self, S_6613: &R<S6>, w_6614: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut fc_6615: Arr<f64> = <Arr<f64>>::u();
        let mut fd_6616: Arr<f64> = <Arr<f64>>::u();
        let mut x_6617: i64 = 0;
        let mut y_6618: i64 = 0;
        let mut p_6619: i64 = 0;
        let mut a_6620: f64 = f64::NAN;
        let mut d_6621: f64 = f64::NAN;
        let mut t_6622: f64 = f64::NAN;
        let mut j_6623: i64 = 0;
        fc_6615 = S_6613.pc_.r().get(8);
        fd_6616 = S_6613.pc_.r().get(9);
        x_6617 = 0;;
        'l1: while (x_6617 < 128) {
            t_6622 = (((50.0 + ((1.0 - w_6614) * 16.0)) - (32.0 * m::max(0.0, (self.f_kn_904_0(((((x_6617 as f64) - (S_6613.clk_.get() * 3.4)) + 900.0) / 44.0), 71) - 0.4)))) - ((self.f_kn_904_0(((((x_6617 as f64) - (S_6613.clk_.get() * 4.2)) + 900.0) / 9.0), 72) - 0.5) * 5.0));;
            y_6618 = 20.max(i64f(m::ceil(t_6622)));;
            'l2: while (y_6618 < 64) {
                d_6621 = ((y_6618 as f64) - t_6622);;
                a_6620 = (((if (d_6621 < 1.5) { 0.25 } else { (if (d_6621 < 3.5) { 0.42 } else { 0.6 }) }) * w_6614) * (if (y_6618 > 52) { 0.8 } else { 1.0 }));;
                p_6619 = (((y_6618 * 128) + x_6617) * 3);;
                j_6623 = 0;;
                'l3: while (j_6623 < 3) {
                    { let t0 = (p_6619 + j_6623); let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((((fc_6615.get(j_6623) * 0.75) + (fd_6616.get(j_6623) * 0.25)) - (l_g_fb_5.geti((p_6619 + j_6623)) as f64)) * a_6620)); l_g_fb_5.set(t0, t2);  };
                    j_6623 = j_6623 + 1;
                }
                y_6618 = y_6618 + 1;
            }
            x_6617 = x_6617 + 1;
        }
    }

    fn f_bigDevil_977(&self, S_7000: &R<S6>) {
        let mut n_7001: f64 = f64::NAN;
        let mut u_7002: f64 = f64::NAN;
        let mut x_7003: f64 = f64::NAN;
        let mut u_2_9737: f64 = f64::NAN;
        n_7001 = S_7000.w_.r().get(2);
        S_7000.near_.set(0.0);;
        if ((n_7001 < 0.1) && (S_7000.w_.r().get(0) < 0.9)) {
            return;
        }
        if (n_7001 >= 0.1) {
            u_7002 = (S_7000.clk_.get() % 22.0);;
            x_7003 = (-14.0 + (u_7002 * 8.6));;
        } else {
            u_2_9737 = ((S_7000.clk_.get() % 64.0) - 30.0);;
            if (((u_2_9737 < 0.0) || (u_2_9737 > 22.0)) || (S_7000.dw_.r().get(2) > 0.3)) {
                return;
            }
            x_7003 = (-14.0 + (u_2_9737 * 7.0));;
            n_7001 = 0.85;;
        }
        if (x_7003 > 150.0) {
            return;
        }
        if (m::abs((x_7003 - S_7000.R_.r().x_.get())) < 11.0) {
            S_7000.near_.set(1.0);;
        }
        self.f_devil_948(&S_7000, x_7003, 52.0, (37.0 * m::min(1.0, (n_7001 * 1.2))), 7.0, 1.7, &self.f_mix_4(&S_7000.pc_.r().get(8), &S_7000.pc_.r().get(6), (0.3 + (0.25 * S_7000.dw_.r().get(1)))), &self.f_mix_4(&S_7000.pc_.r().get(9), &S_7000.pc_.r().get(4), 0.4), m::min(1.0, n_7001));
    }

    fn f_grainPx_966(&self, S_6902: &R<S6>) {
        let mut P_6903: Arr<R<S15>> = <Arr<R<S15>>>::u();
        let mut i_6904: i64 = 0;
        let mut q_6905: R<S15> = <R<S15>>::u();
        let mut x_6906: i64 = 0;
        let mut y_6907: i64 = 0;
        let mut a_6908: f64 = f64::NAN;
        let mut wi_6909: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6910: Arr<f64> = <Arr<f64>>::u();
        let mut sd_6911: Arr<f64> = <Arr<f64>>::u();
        P_6903 = S_6902.P_.get();
        wi_6909 = S_6902.ice_.r().get(0);
        dk_6910 = S_6902.ice_.r().get(1);
        sd_6911 = S_6902.pc_.r().get(8);
        i_6904 = 0;;
        'l1: while (i_6904 < P_6903.len()) {
            q_6905 = P_6903.get(i_6904);;
            x_6906 = i64f(m::round(q_6905.x_.get()));;
            y_6907 = i64f(m::round(q_6905.y_.get()));;
            a_6908 = (if ((x_6906 < 62) && (y_6907 < 18)) { 0.6 } else { 1.0 });;
            if (q_6905.k_.get() == 0.0) {
                self.f_px_20_1(x_6906, y_6907, &wi_6909, a_6908);
                if (q_6905.v_.get() > 8.5) {
                    self.f_px_20_1((x_6906 + 1), y_6907, &wi_6909, a_6908);
                    self.f_px_20_1(x_6906, (y_6907 + 1), &wi_6909, (a_6908 * 0.9));
                    self.f_px_20_1((x_6906 + 1), (y_6907 + 1), &dk_6910, (a_6908 * 0.9));
                }
            } else {
                if (q_6905.k_.get() == 1.0) {
                    self.f_rect_23(x_6906, (y_6907 - 1), 2, 2, &wi_6909, a_6908);
                    if (q_6905.y_.get() > 40.0) {
                        self.f_px_20_1((x_6906 + 1), y_6907, &dk_6910, f64::NAN);
                    }
                } else {
                    if (q_6905.k_.get() == 2.0) {
                        self.f_px_20_1(x_6906, y_6907, &wi_6909, (a_6908 * 0.9));
                        self.f_px_20_1(x_6906, (y_6907 - 1), &dk_6910, (a_6908 * 0.7));
                    } else {
                        if (q_6905.k_.get() == 3.0) {
                            self.f_vl_25(x_6906, y_6907, 3, &sd_6911, (a_6908 * 0.62));
                        } else {
                            self.f_hl_24((x_6906 - 3), y_6907, 4, &sd_6911, (a_6908 * 0.6));
                        }
                    }
                }
            }
            i_6904 = i_6904 + 1;
        }
    }

    fn f_paint_975(&self, S_6980: &R<S6>) {
        let mut w_6981: Ta<f64> = <Ta<f64>>::u();
        let mut v_6982: R<S16> = <R<S16>>::u();
        let mut D_6983: f64 = f64::NAN;
        let mut U_6984: f64 = f64::NAN;
        let mut N_6985: f64 = f64::NAN;
        let mut u_6987: i64 = 0;
        let mut q_6988: f64 = f64::NAN;
        let mut lit_6989: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6990: Arr<f64> = <Arr<f64>>::u();
        let mut H_6992: R<S18> = <R<S18>>::u();
        w_6981 = S_6980.w_.get();
        v_6982 = S_6980.v_.get();
        D_6983 = S_6980.dw_.r().get(0);
        U_6984 = S_6980.dw_.r().get(1);
        N_6985 = S_6980.dw_.r().get(2);
        lit_6989 = S_6980.pc_.r().get(8);
        dk_6990 = S_6980.pc_.r().get(9);
        self.f_skyPx_928(&S_6980, v_6982.sun_.get());
        if ((N_6985 * v_6982.sta_.get()) > 0.03) {
            self.f_starPx_935(&S_6980, (N_6985 * v_6982.sta_.get()));
            self.f_streakPx_939(&S_6980);
        }
        if (((N_6985 * v_6982.sta_.get()) > 0.03) || (N_6985 > 0.03)) {
            self.f_moons_936(&S_6980, (self.f_clamp_2_0(((N_6985 * 1.6) - 0.5), 0, 1) * self.f_clamp_2_0((v_6982.sta_.get() * 1.5), 0, 1)));
        }
        self.f_sunPx_938(&S_6980, self.f_clamp_2_0((v_6982.sun_.get() * 1.2), 0, 1));
        if (v_6982.ovc_.get() > 0.03) {
            self.f_overPx_929(&S_6980, (v_6982.ovc_.get() * 0.92), ((w_6981.get(5) + w_6981.get(8)) > 0.5));
        }
        if (w_6981.get(1) > 0.02) {
            self.f_cirrusPx_930(&S_6980, w_6981.get(1));
        }
        if (w_6981.get(7) > 0.02) {
            self.f_pelPx_927(&S_6980, S_6980.r_.r().get(7));
        }
        if (w_6981.get(11) > 0.02) {
            self.f_stormSky_934(&S_6980, w_6981.get(11));
        }
        if (w_6981.get(5) > 0.05) {
            self.f_virga_964(&S_6980, w_6981.get(5));
        }
        self.f_mkLut_940(&S_6980);
        self.f_landPx_941(&S_6980);
        if (w_6981.get(10) > 0.001) {
            self.f_wallPx_933(&S_6980, S_6980.r_.r().get(10));
        }
        if (w_6981.get(6) > 0.03) {
            self.f_falls_945(&S_6980, w_6981.get(6), &S_6980.pc_.r().get(8), &S_6980.pc_.r().get(9), 26, S_6980.heap_.get(), 1.0);
        }
        if (w_6981.get(4) > 0.02) {
            self.f_fogPx_943(&S_6980, S_6980.r_.r().get(4));
        }
        if (w_6981.get(4) > 0.05) {
            self.f_falls_945(&S_6980, w_6981.get(4), &S_6980.pc_.r().get(8), &S_6980.pc_.r().get(2), 6, 0.0, 0.55);
        }
        q_6988 = (((w_6981.get(0) + w_6981.get(3)) + (w_6981.get(1) * 0.8)) + w_6981.get(7));;
        if (q_6988 > 0.6) {
            self.f_slide_947(&S_6980, (((S_6980.clk_.get() + 20.0) % 52.0) - 14.0), &self.f_mix_4(&S_6980.pc_.r().get(6), &S_6980.pc_.r().get(8), 0.6), &S_6980.pc_.r().get(3));
        }
        if (w_6981.get(9) > 0.6) {
            self.f_slide_947(&S_6980, ((S_6980.clk_.get() % 30.0) - 8.0), &S_6980.ice_.r().get(0), &self.f_mix_4(&S_6980.ice_.r().get(1), &S_6980.pc_.r().get(5), 0.35));
        }
        if (w_6981.get(2) > 0.05) {
            self.f_plume_963(&S_6980, w_6981.get(2));
        }
        self.f_whirls_976(&S_6980);
        self.f_tracks_969(&S_6980);
        self.f_sandPx_962(&S_6980, v_6982.str_.get());
        self.f_slabs_967(&S_6980, w_6981.get(8));
        self.f_rcols_953(&S_6980);
        if (w_6981.get(11) > 0.05) {
            self.f_gust_978(&S_6980, (w_6981.get(11) * 0.7));
        }
        H_6992 = S_6980.H_.get();
        if ((H_6992.x_.get() < 30.0) || (H_6992.y_.get() > 30.0)) {
            self.f_copterPx_960(&S_6980);
        }
        self.f_roverPx_956(&S_6980);
        if !((H_6992.x_.get() < 30.0) || (H_6992.y_.get() > 30.0)) {
            self.f_copterPx_960(&S_6980);
        }
        self.f_drift_968(&S_6980);
        if (S_6980.R_.r().bite_.get() > 0.2) {
            u_6987 = i64f(m::round((S_6980.R_.r().x_.get() + self.g_DRL_6218[0])));;
            self.f_puff_946_2(&S_6980, u_6987, (50 + 1), 5, 4, 9, &S_6980.pc_.r().get(2), (0.75 * S_6980.R_.r().bite_.get()));
        }
        if (S_6980.R_.r().slip_.get() > 0.2) {
            self.f_puff_946_2(&S_6980, (i64f(m::round(S_6980.R_.r().x_.get())) - 10), (50 + 1), 5, 4, 5, &S_6980.ice_.r().get(0), (0.8 * S_6980.R_.r().slip_.get()));
        }
        self.f_lampPx_958(&S_6980);
        if (w_6981.get(4) > 0.02) {
            self.f_fogFront_944(&S_6980, S_6980.r_.r().get(4));
        }
        self.f_bigDevil_977(&S_6980);
        self.f_grainPx_966(&S_6980);
        if (w_6981.get(11) > 0.05) {
            self.f_gust_978(&S_6980, (w_6981.get(11) * 0.4));
        }
    }

    fn f_anon_981(&self, c_7016: &R<S7>, o_7017: &R<S0>) {
        let mut k_7018: R<S10> = <R<S10>>::u();
        let mut S_7019: R<S6> = <R<S6>>::u();
        let mut first_7020: bool = false;
        let mut sc_7021: f64 = f64::NAN;
        k_7018 = self.f_wk_88(&c_7016, &o_7017);
        S_7019 = c_7016.st_.r().sp_marso_.get();
        first_7020 = !S_7019.clone().some();
        sc_7021 = (if (o_7017.page_.get().some() && !((self.g_IX_6134.dg(o_7017.page_.get())).is_nan())) { self.g_IX_6134.dg(o_7017.page_.get()) } else { ((if (k_7018.wx_.get() == Sym(136)) { (if (k_7018.wind_.get() > 20.0) { 2 } else { 0 }) } else { (if (k_7018.wx_.get() == Sym(137)) { 3 } else { (if (k_7018.wx_.get() == Sym(133)) { 5 } else { (if (k_7018.wx_.get() == Sym(135)) { 9 } else { 11 }) }) }) }) as f64) });
        if !(self.g_MADE_6158.get() != 0) {
            self.f_make_913();
        }
        if first_7020 {
            S_7019 = { let t0 = c_7016.st_.get(); let t1 = R::new(S6 { sc_: Cell::new(f64::NAN), r_: JC::new(<Ta<f64>>::u()), w_: JC::new(<Ta<f64>>::u()), dw_: JC::new(<Ta<f64>>::u()), pc_: JC::new(<Arr<Arr<f64>>>::u()), ice_: JC::new(<Arr<Arr<f64>>>::u()), rcol_: JC::new(<Arr<Arr<f64>>>::u()), sl_: JC::new(<Ta<f32>>::u()), wt_: JC::new(<Ta<f32>>::u()), dl_: JC::new(<Ta<f32>>::u()), trk_: JC::new(<Ta<f32>>::u()), ac_: JC::new(<Ta<f64>>::u()), P_: JC::new(<Arr<R<S15>>>::u()), sd_: Cell::new(f64::NAN), el_: Cell::new(f64::NAN), clk_: Cell::new(f64::NAN), cx_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), rip_: Cell::new(f64::NAN), gl_: Cell::new(f64::NAN), gk_: Cell::new(f64::NAN), lamp_: Cell::new(f64::NAN), cov_: Cell::new(f64::NAN), damp_: Cell::new(f64::NAN), heap_: Cell::new(f64::NAN), bank_: Cell::new(f64::NAN), dust_: Cell::new(f64::NAN), near_: Cell::new(f64::NAN), cut_: Cell::new(f64::NAN), cutx_: Cell::new(f64::NAN), airy_: Cell::new(f64::NAN), heave_: Cell::new(f64::NAN), lum_: Cell::new(f64::NAN), wp_: Cell::new(f64::NAN), wf_: Cell::new(f64::NAN), wW_: Cell::new(f64::NAN), v_: JC::new(<R<S16>>::u()), R_: JC::new(<R<S17>>::u()), H_: JC::new(<R<S18>>::u()), star_: JC::new(<Arr<R<S19>>>::u()) }); t0.sp_marso_.set(t1.clone()); t1 };;
            self.f_begin_973(&S_7019, sc_7021, &k_7018);
        }
        S_7019.sc_.set(sc_7021);;
        self.f_step_974(&S_7019, sc_7021, k_7018.dt_.get(), &k_7018, first_7020);
        self.f_rover_950(&S_7019, k_7018.dt_.get(), sc_7021, first_7020);
        self.f_copter_959(&S_7019, k_7018.dt_.get(), sc_7021, first_7020);
        self.f_grains_965(&S_7019, k_7018.dt_.get(), first_7020);
        self.f_paint_975(&S_7019);
    }

    fn f___frame_983(&self, op_7023: f64, t_7024: f64, dt_7025: f64, tod_7026: Sym, wx_7027: Sym, wind_7028: f64, page_7029: Sym, haze_7030: f64, lights_7031: bool, k_7032: f64, tt_7033: f64, p_7034: f64) {
        let mut o_7035: R<S0> = <R<S0>>::u();
        let mut a_7036: R<S1> = <R<S1>>::u();
        let mut q_7037: R<S2> = <R<S2>>::u();
        let mut q_2_9743: R<S2> = <R<S2>>::u();
        let mut q_4_9745: R<S2> = <R<S2>>::u();
        let mut a_2_9746: R<S1> = <R<S1>>::u();
        let mut a_3_9747: R<S1> = <R<S1>>::u();
        let mut a_4_9748: R<S1> = <R<S1>>::u();
        if (op_7023 == 9.0) {
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S5>>::u()), sp_marso_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7035 = R::new(S0 { tod_: Cell::new(tod_7026), wx_: Cell::new(wx_7027), wind_: Cell::new(wind_7028), haze_: Cell::new(haze_7030), lights_: Cell::new(lights_7031), future_: Cell::new(wx_7027), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7029) });
        self.g___c_308.t_.set(t_7024);;
        self.g___c_308.dt_.set(dt_7025);;
        if (op_7023 == 1.0) {
            q_7037 = self.f_evCtx_154(&o_7035, &self.g___c_308);;
            a_7036 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7032)), t0_: Cell::new(t_7024), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7033), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7036.clone());;
            if (a_7036.d_.r().start_.get()).some() {
                self.call0((a_7036.d_.r().start_.get()), &a_7036.clone(), &q_7037.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7036.skip_.get());;
            self.g___dur_311.set(a_7036.dur_.get());;
            if a_7036.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7023 == 2.0) {
            a_2_9746 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9746.clone().some() {
                a_2_9746.tt_.set(tt_7033);;
                a_2_9746.p_.set(p_7034);;
                if (a_2_9746.d_.r().draw_.get()).some() {
                    q_2_9743 = self.f_evCtx_154(&o_7035, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9746.d_.r().draw_.get()), &a_2_9746.clone(), &q_2_9743.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7023 == 3.0) {
            a_3_9747 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9747.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9747.d_.r().end_.get()).some() {
                    q_4_9745 = self.f_evCtx_154(&o_7035, &self.g___c_308);;
                    self.call2((a_3_9747.d_.r().end_.get()), &a_3_9747.clone(), &q_4_9745.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9748 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9748.clone().some() {
            a_4_9748.tt_.set(tt_7033);;
            a_4_9748.p_.set(p_7034);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_981(&self.g___c_308, &o_7035);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150(p_1389, 0.0, a_1390) * (1.0 - self.f_smooth01_150(p_1389, b_1391, 1.0)));
    }

    fn f_ep_141(&self, x_1316: f64, y_1317: f64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7488: i64 = 0;
        let mut y_2_7489: i64 = 0;
        x_2_7488 = i64f(m::floor(x_1316));;
        y_2_7489 = i64f(m::floor(y_1317));;
        if ((((x_2_7488 < 0) || (y_2_7489 < 0)) || (x_2_7488 >= 128)) || (y_2_7489 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7489 * 128) + x_2_7488)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_1(x_2_7488, y_2_7489, &col_1318, a_1319);
    }

    fn f_meteor_648(&self, e_4389: &R<S1>, x0_4390: i64, y0_4391: i64, dx_4392: i64, dy_4393: i64, col_4394: &Arr<f64>) {
        let mut p_4395: f64 = f64::NAN;
        let mut a_4396: f64 = f64::NAN;
        let mut i_4397: i64 = 0;
        let mut u_4398: f64 = f64::NAN;
        p_4395 = e_4389.p_.get();
        a_4396 = self.f_env_151(p_4395, 0.2, 0.7);
        i_4397 = 0;;
        'l1: while (i_4397 < 16) {
            u_4398 = (p_4395 - ((i_4397 as f64) * 0.012));
            self.f_ep_141(((x0_4390 as f64) + ((dx_4392 as f64) * u_4398)), ((y0_4391 as f64) + ((dy_4393 as f64) * u_4398)), &(if (i_4397 < 2) { Arr::of(vec![255.0, 255.0, 255.0]) } else { col_4394.clone() }), (a_4396 * (1.0 - ((i_4397 as f64) / 16.0))));
            i_4397 = i_4397 + 1;
        }
    }

    fn f_anon_980(&self, e_7015: &R<S1>) {
        self.f_meteor_648(&e_7015, 66, 4, (-30), 14, &Arr::of(vec![255.0, 224.0, 184.0]));
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {
            980 => { self.f_anon_980(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_anon_914(&self, x_6359: f64) -> f64 {
        return (self.f_pw_905_0(&Arr::<[f64; 2]>::of(vec![[0.0, 31.0], [3.0, 30.0], [15.0, 30.4], [18.0, 33.0], [21.0, 35.0], [38.0, 35.6], [41.0, 34.0], [43.0, 31.6], [52.0, 31.2], [128.0, 31.0]]), x_6359) + ((self.f_kn_904_0((x_6359 * 0.3), 3) - 0.5) * 0.8));
    }

    fn f_anon_916(&self, x_6360: f64) -> f64 {
        return ((24.5 - ((x_6360 - 44.0) * 0.03)) + ((self.f_kn_904_0((x_6360 * 0.16), 9) - 0.5) * 1.4));
    }

    fn f_anon_918(&self, x_6362: f64) -> f64 {
        return ((18.2 - ((x_6362 - 66.0) * 0.05)) + ((self.f_kn_904_0((x_6362 * 0.13), 12) - 0.5) * 1.8));
    }

    fn f_anon_920(&self, x_6364: f64) -> f64 {
        return ((10.6 - ((x_6364 - 96.0) * 0.07)) + ((self.f_kn_904_0((x_6364 * 0.1), 15) - 0.5) * 1.6));
    }

    fn call3(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            914 => self.f_anon_914(a0_),
            916 => self.f_anon_916(a0_),
            918 => self.f_anon_918(a0_),
            920 => self.f_anon_920(a0_),
            _ => undef_fn(f_),
        }
    }

    fn f_anon_915(&self) -> f64 {
        return 37.0;
    }

    fn f_anon_917(&self, x_6361: f64) -> f64 {
        return (39.0 + ((self.f_kn_904_0((x_6361 * 0.2), 4) - 0.5) * 1.5));
    }

    fn f_anon_919(&self, x_6363: f64) -> f64 {
        return (42.4 + ((self.f_kn_904_0((x_6363 * 0.17), 5) - 0.5) * 2.0));
    }

    fn f_anon_921(&self, x_6365: f64) -> f64 {
        return (47.5 + ((self.f_kn_904_0((x_6365 * 0.15), 6) - 0.5) * 2.0));
    }

    fn call4(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            915 => self.f_anon_915(),
            917 => self.f_anon_917(a0_),
            919 => self.f_anon_919(a0_),
            921 => self.f_anon_921(a0_),
            _ => undef_fn(f_),
        }
    }
}
