// Converted from the JS world "cometpass" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("cometpass.bin");
static BLOBS: [&[u8]; 2] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin")];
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
    ev_: JC<R<S2>>,
    wk_: JC<R<S3>>,
    sp_cmt_: JC<R<S4>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { ev_: Ld::ld(r), wk_: Ld::ld(r), sp_cmt_: Ld::ld(r) } } }
pub struct S2 {
    act_: Cell<f64>,
}
impl Ld for S2 { fn ld(r: &mut Rd) -> Self { let _ = &r; S2 { act_: Ld::ld(r) } } }
pub struct S3 {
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
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), wind_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), p_: Ld::ld(r), acc_: Ld::ld(r), rp_: Ld::ld(r), sm_: Ld::ld(r), smt_: Ld::ld(r), lx_: Ld::ld(r), ly_: Ld::ld(r), sa_: Ld::ld(r), rot_: Ld::ld(r), cr_: Ld::ld(r), hot_: Ld::ld(r), tw_: Ld::ld(r) } } }
pub struct S4 {
    /// sc since el clk gt dt wo mo rn ev et ew en ed cal live snow slu hail frz
    d: [Cell<f64>; 20],
    x: Extra<f64>,
    nz_: JC<Ta<f32>>,
    n2_: JC<Ta<f32>>,
    oc_: JC<Ta<f32>>,
    od_: JC<Ta<f32>>,
    du_: JC<Ta<f32>>,
    star_: JC<Arr<R<S8>>>,
    g1_: JC<Ta<f32>>,
    ld_: JC<Ta<u8>>,
    mb_: JC<Ta<i16>>,
    ie_: JC<Ta<i16>>,
    bk_: JC<Ta<f32>>,
    bt_: JC<Ta<u8>>,
    bn_: JC<Ta<f32>>,
    zn_: JC<Ta<f32>>,
    moss_: JC<Arr<[f64; 4]>>,
    cu_: JC<Arr<R<S16>>>,
    v_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    dw_: JC<Ta<f64>>,
    pc_: JC<Arr<Arr<f64>>>,
    sk_: JC<Ta<f32>>,
    lc_: JC<Arr<Arr<f64>>>,
    cv_: JC<Ta<f64>>,
    cw_: JC<Ta<f64>>,
    df_: JC<Ta<f64>>,
    dh_: JC<Ta<f64>>,
    gw_: JC<Ta<f64>>,
    gi_: JC<Ta<f64>>,
    gh_: JC<Ta<f64>>,
    al_: JC<Ta<f64>>,
    shd_: JC<Ta<f64>>,
    px_: JC<Ta<f64>>,
    py_: JC<Ta<f64>>,
    vx_: JC<Ta<f64>>,
    vy_: JC<Ta<f64>>,
    pg_: JC<Ta<f64>>,
    pk_: JC<Ta<i8>>,
    pb_: JC<Ta<u8>>,
    pw_: JC<Ta<f64>>,
    rx_: JC<Ta<f64>>,
    ry_: JC<Ta<f64>>,
    ra_: JC<Ta<f64>>,
    op_: JC<Ta<f64>>,
    lv_: JC<Ta<f64>>,
    cx_: JC<Arr<f64>>,
    con_: JC<Arr<f64>>,
    bg_: JC<Ta<u8>>,
    cc_: JC<R<S9>>,
    fc_: JC<R<S10>>,
    wc_: JC<R<S11>>,
    sc2_: JC<R<S12>>,
    capn_: JC<Arr<f64>>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), nz_: Ld::ld(r), n2_: Ld::ld(r), oc_: Ld::ld(r), od_: Ld::ld(r), du_: Ld::ld(r), star_: Ld::ld(r), g1_: Ld::ld(r), ld_: Ld::ld(r), mb_: Ld::ld(r), ie_: Ld::ld(r), bk_: Ld::ld(r), bt_: Ld::ld(r), bn_: Ld::ld(r), zn_: Ld::ld(r), moss_: Ld::ld(r), cu_: Ld::ld(r), v_: Ld::ld(r), w_: Ld::ld(r), dw_: Ld::ld(r), pc_: Ld::ld(r), sk_: Ld::ld(r), lc_: Ld::ld(r), cv_: Ld::ld(r), cw_: Ld::ld(r), df_: Ld::ld(r), dh_: Ld::ld(r), gw_: Ld::ld(r), gi_: Ld::ld(r), gh_: Ld::ld(r), al_: Ld::ld(r), shd_: Ld::ld(r), px_: Ld::ld(r), py_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), pg_: Ld::ld(r), pk_: Ld::ld(r), pb_: Ld::ld(r), pw_: Ld::ld(r), rx_: Ld::ld(r), ry_: Ld::ld(r), ra_: Ld::ld(r), op_: Ld::ld(r), lv_: Ld::ld(r), cx_: Ld::ld(r), con_: Ld::ld(r), bg_: Ld::ld(r), cc_: Ld::ld(r), fc_: Ld::ld(r), wc_: Ld::ld(r), sc2_: Ld::ld(r), capn_: Ld::ld(r) } } }
static K_S4: [Sym; 20] = [Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(131), Sym(136), Sym(137), Sym(135)];
#[inline] fn K_S4_(k: Sym) -> Option<usize> { match k.0 { 172 => Some(0), 173 => Some(1), 174 => Some(2), 175 => Some(3), 176 => Some(4), 177 => Some(5), 178 => Some(6), 179 => Some(7), 180 => Some(8), 181 => Some(9), 182 => Some(10), 183 => Some(11), 184 => Some(12), 185 => Some(13), 186 => Some(14), 187 => Some(15), 131 => Some(16), 136 => Some(17), 137 => Some(18), 135 => Some(19), _ => None } }
impl S4 {
    fn dg(&self, k: Sym) -> f64 { match K_S4_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S4_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S5 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S1>>,
    s_: JC<R<S19>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { t_: Ld::ld(r), dt_: Ld::ld(r), st_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S6 {
    x0_: Cell<f64>,
    y0_: Cell<f64>,
    x1_: Cell<f64>,
    y1_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { x0_: Ld::ld(r), y0_: Ld::ld(r), x1_: Ld::ld(r), y1_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    s_: JC<R<S3>>,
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
impl Ld for S7 { fn ld(r: &mut Rd) -> Self { let _ = &r; S7 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S8 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    b_: Cell<f64>,
    p_: Cell<f64>,
    big_: Cell<bool>,
    c_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { x_: Ld::ld(r), y_: Ld::ld(r), b_: Ld::ld(r), p_: Ld::ld(r), big_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S9 {
    d1_: JC<Arr<f64>>,
    d2_: JC<Arr<f64>>,
    d3_: JC<Arr<f64>>,
    g_: JC<Arr<f64>>,
    h_: JC<Arr<f64>>,
    da_: Cell<f64>,
    ga_: Cell<f64>,
    dk_: Cell<f64>,
    gn_: Cell<f64>,
    rs_: Cell<f64>,
    cr_: Cell<f64>,
    ho_: Cell<f64>,
    hl_: Cell<f64>,
    cz_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { d1_: Ld::ld(r), d2_: Ld::ld(r), d3_: Ld::ld(r), g_: Ld::ld(r), h_: Ld::ld(r), da_: Ld::ld(r), ga_: Ld::ld(r), dk_: Ld::ld(r), gn_: Ld::ld(r), rs_: Ld::ld(r), cr_: Ld::ld(r), ho_: Ld::ld(r), hl_: Ld::ld(r), cz_: Ld::ld(r) } } }
pub struct S10 {
    wh_: JC<Arr<f64>>,
    hs_: JC<Arr<f64>>,
    rn_: JC<Arr<f64>>,
    gd_: JC<Arr<f64>>,
    lc_: JC<Arr<Arr<Arr<f64>>>>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { wh_: Ld::ld(r), hs_: Ld::ld(r), rn_: Ld::ld(r), gd_: Ld::ld(r), lc_: Ld::ld(r) } } }
pub struct S11 {
    amp_: Cell<f64>,
    wt_: JC<Arr<f64>>,
    deep_: JC<Arr<f64>>,
    wc_: JC<Arr<f64>>,
    cg_: JC<Arr<f64>>,
    gl_: Cell<f64>,
    sg_: Cell<f64>,
    sx_: Cell<f64>,
    frz_: Cell<f64>,
    slu_: Cell<f64>,
    snow_: Cell<f64>,
    i1_: JC<Arr<f64>>,
    i2_: JC<Arr<f64>>,
    ring_: Cell<f64>,
    ra_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { amp_: Ld::ld(r), wt_: Ld::ld(r), deep_: Ld::ld(r), wc_: Ld::ld(r), cg_: Ld::ld(r), gl_: Ld::ld(r), sg_: Ld::ld(r), sx_: Ld::ld(r), frz_: Ld::ld(r), slu_: Ld::ld(r), snow_: Ld::ld(r), i1_: Ld::ld(r), i2_: Ld::ld(r), ring_: Ld::ld(r), ra_: Ld::ld(r) } } }
pub struct S12 {
    gl_: JC<Arr<f64>>,
    gd_: JC<Arr<f64>>,
    lt_: JC<Arr<f64>>,
    dp_: JC<Arr<f64>>,
    rim_: JC<Arr<f64>>,
    w1_: JC<Arr<f64>>,
    w2_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    s2_: JC<Arr<f64>>,
    st_: JC<Arr<f64>>,
    sd_: JC<Arr<f64>>,
    lb_: JC<Arr<f64>>,
    lm_: Cell<f64>,
    gw_: Cell<f64>,
    droop_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { gl_: Ld::ld(r), gd_: Ld::ld(r), lt_: Ld::ld(r), dp_: Ld::ld(r), rim_: Ld::ld(r), w1_: Ld::ld(r), w2_: Ld::ld(r), s1_: Ld::ld(r), s2_: Ld::ld(r), st_: Ld::ld(r), sd_: Ld::ld(r), lb_: Ld::ld(r), lm_: Ld::ld(r), gw_: Ld::ld(r), droop_: Ld::ld(r) } } }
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
static K_S14: [Sym; 3] = [Sym(188), Sym(189), Sym(190)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 188 => Some(0), 189 => Some(1), 190 => Some(2), _ => None } }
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
    w_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { w_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S17 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(133), Sym(191), Sym(192), Sym(134), Sym(193), Sym(132), Sym(194), Sym(137), Sym(195), Sym(131), Sym(196), Sym(130)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 191 => Some(1), 192 => Some(2), 134 => Some(3), 193 => Some(4), 132 => Some(5), 194 => Some(6), 137 => Some(7), 195 => Some(8), 131 => Some(9), 196 => Some(10), 130 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    _0_: JC<Arr<f64>>,
    _1_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S19 {
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S6>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S14>,
    g_SKY_KEYS_85: Arr<R<S15>>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S5>,
    g_IX_6138: R<S17>,
    g_PAL_6139: Arr<Arr<Arr<[f64; 3]>>>,
    g_CS_6140: Arr<f64>,
    g_OV_6141: Arr<f64>,
    g_BK_6142: Arr<f64>,
    g_PT_6143: Arr<f64>,
    g_DA_6144: Arr<f64>,
    g_DW_6145: Arr<f64>,
    g_DC_6146: Arr<f64>,
    g_DK_6147: Arr<f64>,
    g_GN_6148: Arr<f64>,
    g_GA_6149: Arr<f64>,
    g_GM_6150: Arr<f64>,
    g_RS_6151: Arr<f64>,
    g_KN_6152: Arr<f64>,
    g_CR_6153: Arr<f64>,
    g_HO_6154: Arr<f64>,
    g_HL_6155: Arr<f64>,
    g_VG_6156: Arr<f64>,
    g_DT_6157: Arr<R<S18>>,
    g_GT_6158: Arr<R<S18>>,
    g_RO_6159: Arr<f64>,
    g_OP_6160: Arr<f64>,
    g_WI_6161: Arr<f64>,
    g_STA_6162: Arr<f64>,
    g_NP_6163: Arr<f64>,
    g_PK_6164: Arr<f64>,
    g_EVS_6166: Arr<Arr<f64>>,
    g_EDUR_6167: [f64; 6],
    g_LIL_6168: Arr<[f64; 6]>,
    g_LC_6169: Arr<Arr<Arr<f64>>>,
    g_LSP_6170: Arr<Arr<Arr<Sym>>>,
    g_FAL_6199: Arr<[f64; 3]>,
}
impl Core for W {
    const ID: &'static str = "cometpass";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_IX_6138: Ld::ld(r), g_PAL_6139: Ld::ld(r), g_CS_6140: Ld::ld(r), g_OV_6141: Ld::ld(r), g_BK_6142: Ld::ld(r), g_PT_6143: Ld::ld(r), g_DA_6144: Ld::ld(r), g_DW_6145: Ld::ld(r), g_DC_6146: Ld::ld(r), g_DK_6147: Ld::ld(r), g_GN_6148: Ld::ld(r), g_GA_6149: Ld::ld(r), g_GM_6150: Ld::ld(r), g_RS_6151: Ld::ld(r), g_KN_6152: Ld::ld(r), g_CR_6153: Ld::ld(r), g_HO_6154: Ld::ld(r), g_HL_6155: Ld::ld(r), g_VG_6156: Ld::ld(r), g_DT_6157: Ld::ld(r), g_GT_6158: Ld::ld(r), g_RO_6159: Ld::ld(r), g_OP_6160: Ld::ld(r), g_WI_6161: Ld::ld(r), g_STA_6162: Ld::ld(r), g_NP_6163: Ld::ld(r), g_PK_6164: Ld::ld(r), g_EVS_6166: Ld::ld(r), g_EDUR_6167: Ld::ld(r), g_LIL_6168: Ld::ld(r), g_LC_6169: Ld::ld(r), g_LSP_6170: Ld::ld(r), g_FAL_6199: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_946(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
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
        let mut c_2_6782: Arr<f64> = <Arr<f64>>::u();
        c_2_6782 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_6782.get(0));
        g_341 = self.f_lin_9(c_2_6782.get(1));
        b_342 = self.f_lin_9(c_2_6782.get(2));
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
        let mut l_2_6783: f64 = f64::NAN;
        let mut m_2_6784: f64 = f64::NAN;
        let mut s_2_6785: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6783 = ((l_347 * l_347) * l_347);;
        m_2_6784 = ((m_348 * m_348) * m_348);;
        s_2_6785 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6783) - (3.3077115913 * m_2_6784)) + (0.2309699292 * s_2_6785))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6783) + (2.6097574011 * m_2_6784)) - (0.3413193965 * s_2_6785))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6783) - (0.7034186147 * m_2_6784)) + (1.707614701 * s_2_6785))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S15>> = <Arr<R<S15>>>::u();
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

    fn f_wk_88(&self, c_813: &R<S5>, o_814: &R<S0>) -> R<S7> {
        let mut s_815: R<S3> = <R<S3>>::u();
        let mut T_816: R<S13> = <R<S13>>::u();
        let mut dt_817: f64 = f64::NAN;
        let mut t_818: f64 = f64::NAN;
        let mut storm_819: bool = false;
        let mut kk_820: f64 = f64::NAN;
        let mut wf_821: f64 = f64::NAN;
        let mut el_822: f64 = f64::NAN;
        s_815 = c_813.st_.r().wk_.get();
        if !s_815.clone().some() {
            s_815 = { let t0 = c_813.st_.get(); let t1 = R::new(S3 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_814.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_814.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_814.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S3> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S7 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_6928: f64 = f64::NAN;
        n_2_6928 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6928 - (i64f(m::floor(n_2_6928)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_6928: f64 = f64::NAN;
        n_2_6928 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6928 - (i64f(m::floor(n_2_6928)) as f64));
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
        let mut xf_2_8122: f64 = f64::NAN;
        let mut yf_2_8124: f64 = f64::NAN;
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
                    xf_2_8122 = ((xf_4116 * xf_4116) * (3.0 - (2.0 * xf_4116)));;
                    yf_2_8124 = ((yf_4117 * yf_4117) * (3.0 - (2.0 * yf_4117)));;
                    a_4120 = self.f_hsh_84_0((((xi_4114 + (yi_4115 * 57)) + seed_4098) + (o_4104 * 991)));
                    b_4121 = self.f_hsh_84_1((((x2_4118 + ((yi_4115 * 57) as f64)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    c_4122 = self.f_hsh_84_1(((((xi_4114 as f64) + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    d_4123 = self.f_hsh_84_1((((x2_4118 + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    v_4108 = (v_4108 + (am_4109 * (((a_4120 + ((b_4121 - a_4120) * xf_2_8122)) + ((c_4122 - a_4120) * yf_2_8124)) + (((((a_4120 - b_4121) - c_4122) + d_4123) * xf_2_8122) * yf_2_8124))));;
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

    fn f_mkStars_623(&self, n_4172: i64, y1_4173: i64, seed_4174: i64) -> Arr<R<S8>> {
        let mut r_4175: RngF = <RngF>::u();
        let mut a_4176: Arr<R<S8>> = <Arr<R<S8>>>::u();
        let mut i_4177: i64 = 0;
        r_4175 = RngF::of((seed_4174 as f64));
        a_4176 = Arr::<R<S8>>::of(vec![]);
        i_4177 = 0;;
        'l1: while (i_4177 < n_4172) {
            let _ = a_4176.clone().push({ let t0: f64 = (i64f(m::floor((r_4175.clone().next() * 128.0))) as f64); let t1: f64 = (i64f(m::floor((r_4175.clone().next() * (y1_4173 as f64)))) as f64); let t2: f64 = (0.45 + (r_4175.clone().next() * 0.55)); let t3: f64 = (r_4175.clone().next() * 6.28); let t4: bool = (r_4175.clone().next() > 0.88); let t5: f64 = r_4175.clone().next(); R::new(S8 { x_: Cell::new(t0), y_: Cell::new(t1), b_: Cell::new(t2), p_: Cell::new(t3), big_: Cell::new(t4), c_: Cell::new(t5) }) });
            i_4177 = i_4177 + 1;
        }
        return a_4176.clone();
    }

    fn f_prism_913(&self, ax_6254: i64, ay_6255: i64, x0_6256: i64, x1_6257: i64, base_6258: i64, slL_6259: f64, slR_6260: f64, S_6239: &R<S4>) {
        let mut x_6261: i64 = 0;
        let mut t_6262: i64 = 0;
        let mut y_6263: i64 = 0;
        x_6261 = x0_6256;
        'l1: while (x_6261 <= x1_6257) {
            t_6262 = i64f(m::round(((ay_6255 as f64) + (if (x_6261 < ax_6254) { (((ax_6254 - x_6261) as f64) * slL_6259) } else { (((x_6261 - ax_6254) as f64) * slR_6260) }))));
            y_6263 = t_6262;
            'l2: while (y_6263 <= base_6258) {
                S_6239.ld_.r().seti(((y_6263 * 128) + x_6261), (if ((y_6263 == t_6262) && (x_6261 >= ax_6254)) { 5 } else { (if (x_6261 < ax_6254) { 3 } else { 4 }) }));;
                y_6263 = y_6263 + 1;
            }
            S_6239.mb_.r().seti(x_6261, base_6258);;
            x_6261 = x_6261 + 1;
        }
    }

    fn f_s01_907_0(&self, x_6211: i64, a_6212: i64, b_6213: i64) -> f64 {
        let mut x_2_9072: f64 = f64::NAN;
        let mut x_3_9073: f64 = f64::NAN;
        x_2_9072 = (((x_6211 - a_6212) as f64) / ((b_6213 - a_6212) as f64));;
        x_3_9073 = (if (x_2_9072 < 0.0) { 0.0 } else { (if (x_2_9072 > 1.0) { 1.0 } else { x_2_9072 }) });;
        return ((x_3_9073 * x_3_9073) * (3.0 - (2.0 * x_3_9073)));
    }

    fn f_cloud_914(&self, w_6264: i64, s_6265: &Arr<[f64; 3]>, h_6266: i64) -> R<S16> {
        let mut m_6267: Ta<u8> = <Ta<u8>>::u();
        let mut x_6268: i64 = 0;
        let mut y_6269: f64 = f64::NAN;
        let mut i_6270: i64 = 0;
        let mut tp_6271: Arr<f64> = <Arr<f64>>::u();
        let mut u_6272: f64 = f64::NAN;
        let mut l_6273: i64 = 0;
        let mut e_6274: f64 = f64::NAN;
        let mut x_2_9100: i64 = 0;
        m_6267 = Ta::<u8>::new(((w_6264 * h_6266) as f64));
        tp_6271 = Arr::<f64>::of(vec![]);
        x_6268 = 0;;
        'l1: while (x_6268 < w_6264) {
            tp_6271.set(x_6268, (h_6266 as f64));;
            i_6270 = 0;;
            'l2: while (i_6270 < s_6265.len()) {
                if (((x_6268 as f64) >= s_6265.at(i_6270)[0]) && ((x_6268 as f64) <= s_6265.at(i_6270)[1])) {
                    tp_6271.set(x_6268, m::min(tp_6271.get(x_6268), (s_6265.at(i_6270)[2] + ((if (((x_6268 as f64) == s_6265.at(i_6270)[0]) || ((x_6268 as f64) == s_6265.at(i_6270)[1])) { 1 } else { 0 }) as f64))));;
                }
                i_6270 = i_6270 + 1;
            }
            x_6268 = x_6268 + 1;
        }
        x_2_9100 = 0;;
        'l3: while (x_2_9100 < w_6264) {
            y_6269 = tp_6271.get(x_2_9100);;
            'l4: while (y_6269 < ((h_6266 - (if ((x_2_9100 < 4) || (x_2_9100 > (w_6264 - 6))) { 2 } else { (if ((x_2_9100 < 9) || (x_2_9100 > (w_6264 - 12))) { 1 } else { 0 }) })) as f64)) {
                u_6272 = (y_6269 - tp_6271.get(x_2_9100));
                l_6273 = 0;
                'l5: while (((l_6273 < 9) && ((x_2_9100 - l_6273) > 0)) && (tp_6271.get((x_2_9100 - l_6273)) <= y_6269)) {
                    l_6273 = l_6273 + 1;
                }
                e_6274 = (((((h_6266 as f64) * 0.66) + (1.3 * m::sin(((x_2_9100 as f64) * 0.45)))) + (0.8 * m::sin((((x_2_9100 as f64) * 1.1) + 1.0)))) - ((x_2_9100 as f64) * 0.05));
                m_6267.setif(((y_6269 * (w_6264 as f64)) + (x_2_9100 as f64)), (if ((u_6272 < 1.0) && (l_6273 < 7)) { 4 } else { (if ((y_6269 > e_6274) && (u_6272 > 1.0)) { 3 } else { (if ((u_6272 + ((l_6273 as f64) * 0.45)) < 4.4) { 1 } else { 2 }) }) }));;
                y_6269 = y_6269 + 1.0;
            }
            x_2_9100 = x_2_9100 + 1;
        }
        return R::new(S16 { w_: Cell::new((w_6264 as f64)), h_: Cell::new((h_6266 as f64)), m_: JC::new(m_6267.clone()) });
    }

    fn f_build_911(&self, S_6239: &R<S4>) {
        let mut x_6240: i64 = 0;
        let mut y_6241: i64 = 0;
        let mut i_6242: i64 = 0;
        let mut q_6243: i64 = 0;
        let mut u_6244: f64 = f64::NAN;
        let mut f_6245: i64 = 0;
        let mut FR__6246: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut F_6248: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut TP_6249: [f64; 5] = <[f64; 5]>::u();
        let mut tp_6250: f64 = f64::NAN;
        let mut i_2_9079: i64 = 0;
        let mut i_3_9080: i64 = 0;
        let mut x_2_9081: f64 = f64::NAN;
        let mut x_3_9082: f64 = f64::NAN;
        let mut x_4_9083: i64 = 0;
        let mut x_5_9084: i64 = 0;
        let mut x_6_9085: i64 = 0;
        let mut x_7_9086: i64 = 0;
        let mut u_3_9088: f64 = f64::NAN;
        let mut y_3_9090: i64 = 0;
        let mut y_4_9091: f64 = f64::NAN;
        let mut y_5_9092: i64 = 0;
        let mut y_6_9093: i64 = 0;
        let mut y_7_9094: i64 = 0;
        let mut q_3_9097: f64 = f64::NAN;
        {  let t0 = self.f_tile_617(47, 9, 8); S_6239.nz_.set(t0); };
        {  let t1 = self.f_tile_617(83, 14, 9); S_6239.n2_.set(t1); };
        {  let t2 = self.f_tile_617(29, 2, 7); S_6239.oc_.set(t2); };
        {  let t3 = self.f_tile_617(71, 3, 6); S_6239.od_.set(t3); };
        {  let t4 = self.f_tile_617(61, 7, 6); S_6239.du_.set(t4); };
        {  let t5 = self.f_mkStars_623(70, 36, 37); S_6239.star_.set(t5); };
        S_6239.g1_.set(Ta::<f32>::new(256.0));;
        i_6242 = 0;;
        'l1: while (i_6242 < 256) {
            S_6239.g1_.r().set(i_6242, S_6239.n2_.r().get((i32i(i32i(20) << (8 & 31)) + i_6242)));;
            i_6242 = i_6242 + 1;
        }
        S_6239.ld_.set(Ta::<u8>::new(((128 * 64) as f64)));;
        S_6239.mb_.set(Ta::<i16>::new(128.0));;
        x_6240 = 0;;
        'l2: while (x_6240 < 128) {
            S_6239.mb_.r().seti(x_6240, 37);;
            x_6240 = x_6240 + 1;
        }
        FR__6246 = Arr::<[f64; 2]>::of(vec![[16.0, 34.0], [23.0, 35.5], [30.0, 33.0], [36.0, 35.0], [47.0, 35.6], [56.0, 34.0], [62.0, 32.4], [68.0, 34.6], [78.0, 35.4], [88.0, 32.6], [95.0, 34.0], [104.0, 33.0], [112.0, 35.0]]);
        FR__6246.clone().for_each(|b0_: [f64; 2], b1_: i64| { let mut q_6251: [f64; 2] = b0_; let mut n_6252: i64 = b1_;         let mut p_6253: [f64; 2] = <[f64; 2]>::u();
        p_6253 = FR__6246.get((n_6252 + 1));
        if p_6253.some() {
            x_2_9081 = q_6251[0];;
            'l3: while (x_2_9081 < p_6253[0]) {
                u_6244 = (q_6251[1] + (((p_6253[1] - q_6251[1]) * (x_2_9081 - q_6251[0])) / (p_6253[0] - q_6251[0])));;
                y_6241 = i64f(m::round(u_6244));;
                'l4: while (y_6241 <= 37) {
                    S_6239.ld_.r().setif((((y_6241 * 128) as f64) + x_2_9081), (if ((y_6241 as f64) < (u_6244 + 1.0)) { 2 } else { 1 }));;
                    y_6241 = y_6241 + 1;
                }
                x_2_9081 = x_2_9081 + 1.0;
            }
        }
 });
        self.f_prism_913(88, 39, 85, 92, 41, 0.8, 0.5, &S_6239);
        self.f_prism_913(82, 36, 78, 86, 41, 1.3, 1.1, &S_6239);
        self.f_prism_913(76, 38, 71, 79, 41, 0.6, 1.0, &S_6239);
        self.f_prism_913(16, 36, 13, 21, 44, 1.4, 1.5, &S_6239);
        self.f_prism_913(3, 20, 0, 8, 44, 1.5, 1.6, &S_6239);
        self.f_prism_913(11, 28, 8, 15, 44, 1.6, 1.8, &S_6239);
        F_6248 = Arr::<[f64; 2]>::of(vec![[100.0, 105.0], [106.0, 109.0], [110.0, 116.0], [117.0, 121.0], [122.0, 128.0]]);
        TP_6249 = [20.0, 17.0, 19.0, 15.0, 13.0];
        S_6239.ie_.set(Ta::<i16>::new(64.0));;
        y_3_9090 = 0;;
        'l5: while (y_3_9090 < 64) {
            S_6239.ie_.r().set(y_3_9090, (((101.0 + (Arr::<f64>::of(vec![0.0, 0.0, 1.0, 0.0, 0.0, -1.0, -1.0, 0.0, 0.0, 1.0, 1.0, 0.0])).get(((i32i(y_3_9090) >> (1 & 31)) % 12))) + ((if (y_3_9090 < 23) { 1 } else { 0 }) as f64)) + ((if (y_3_9090 > 41) { 1 } else { 0 }) as f64)));;
            y_3_9090 = y_3_9090 + 1;
        }
        f_6245 = 0;;
        'l6: while (f_6245 < 5) {
            x_3_9082 = F_6248.at(f_6245)[0];;
            'l7: while ((x_3_9082 <= F_6248.at(f_6245)[1]) && (x_3_9082 < 128.0)) {
                tp_6250 = (vg(&TP_6249, f_6245) + ((if ((x_3_9082 - F_6248.at(f_6245)[0]) > 3.0) { 1 } else { 0 }) as f64));
                S_6239.mb_.r().setif(x_3_9082, 44);;
                y_4_9091 = tp_6250;;
                'l8: while (y_4_9091 <= 44.0) {
                    'c8: {
                        if (x_3_9082 < (S_6239.ie_.r().getif(y_4_9091) as f64)) {
                            break 'c8;
                        }
                        u_3_9088 = (((x_3_9082 - F_6248.at(f_6245)[0]) + ((if (y_4_9091 > 30.0) { 1 } else { 0 }) as f64)) + ((if (y_4_9091 > 37.0) { (-1) } else { 0 }) as f64));;
                        q_6243 = (if (u_3_9088 < 2.0) { 8 } else { (if (u_3_9088 < 4.0) { 7 } else { 6 }) });;
                        if (y_4_9091 < (tp_6250 + 2.0)) {
                            q_6243 = 9;;
                        } else {
                            if (((y_4_9091 == ((27 + f_6245) as f64)) || (y_4_9091 == ((36 - (i32i(f_6245) & i32i(1))) as f64))) && (u_3_9088 > 0.0)) {
                                q_6243 = 6.max((q_6243 - 1));;
                            } else {
                                if ((y_4_9091 > 40.0) && (q_6243 > 6)) {
                                    q_6243 = (q_6243 - 1);;
                                }
                            }
                        }
                        if (((same(x_3_9082, F_6248.at(f_6245)[0]) && (f_6245 != 0)) && (y_4_9091 > (tp_6250 + 3.0))) && (y_4_9091 < ((40 - (f_6245 * 2)) as f64))) {
                            q_6243 = 10;;
                        }
                        S_6239.ld_.r().setif(((y_4_9091 * 128.0) + x_3_9082), q_6243);;
                    }
                    y_4_9091 = y_4_9091 + 1.0;
                }
                x_3_9082 = x_3_9082 + 1.0;
            }
            f_6245 = f_6245 + 1;
        }
        S_6239.bk_.set(Ta::<f32>::new(128.0));;
        x_4_9083 = 0;;
        'l9: while (x_4_9083 < 128) {
            { let t6 = S_6239.bk_.get(); let t7 = x_4_9083; let t8 = (if (x_4_9083 < 58) { 99.0 } else { (((64.5 - (13.0 * self.f_s01_907_0(x_4_9083, 60, 128))) - (1.2 * m::sin((((x_4_9083 - 60) as f64) * 0.11)))) - (0.9 * self.f_hsh_84_1((((i32i(x_4_9083) >> (1 & 31)) as f64) * 1.7)))) }); t6.set(t7, t8); };
            x_4_9083 = x_4_9083 + 1;
        }
        S_6239.bt_.set(Ta::<u8>::new(((128 * 20) as f64)));;
        S_6239.bn_.set(Ta::<f32>::new(((128 * 20) as f64)));;
        y_5_9092 = 44;;
        'l10: while (y_5_9092 < 64) {
            x_5_9084 = 0;;
            'l11: while (x_5_9084 < 128) {
                q_3_9097 = S_6239.nz_.r().get((i32i(i32i((i32i((y_5_9092 * 5)) & i32i(63))) << (8 & 31)) + (i32i((x_5_9084 * 3)) & i32i(255))));;
                i_2_9079 = (((y_5_9092 - 44) * 128) + x_5_9084);;
                S_6239.bt_.r().seti(i_2_9079, (if (q_3_9097 > 0.63) { 1 } else { (if (q_3_9097 < 0.36) { 2 } else { 0 }) }));;
                S_6239.bn_.r().set(i_2_9079, S_6239.n2_.r().get((i32i(i32i((i32i((y_5_9092 * 7)) & i32i(63))) << (8 & 31)) + (i32i((x_5_9084 * 5)) & i32i(255)))));;
                x_5_9084 = x_5_9084 + 1;
            }
            y_5_9092 = y_5_9092 + 1;
        }
        S_6239.zn_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        y_6_9093 = 0;;
        'l12: while (y_6_9093 < 64) {
            x_6_9085 = 0;;
            'l13: while (x_6_9085 < 128) {
                { let t9 = S_6239.zn_.get(); let t10 = ((y_6_9093 * 128) + x_6_9085); let t11 = ((1.0 - ((0.36 * self.f_s01_907_0(x_6_9085, 88, 106)) * self.f_s01_907_0((-y_6_9093), (-14), (-7)))) * (1.0 - ((0.25 * self.f_s01_907_0((-x_6_9085), (-66), (-56))) * self.f_s01_907_0((-y_6_9093), (-19), (-13))))); t9.set(t10, t11); };
                x_6_9085 = x_6_9085 + 1;
            }
            y_6_9093 = y_6_9093 + 1;
        }
        S_6239.moss_.set(Arr::<[f64; 4]>::of(vec![]));;
        i_3_9080 = 0;;
        'l14: while (i_3_9080 < 26) {
            x_7_9086 = (66 + (i32f((self.f_hsh_84_1(((i_3_9080 as f64) * 3.7)) * 61.0)) | i32i(0)));;
            y_7_9094 = (i32f((((i64f(m::ceil(S_6239.bk_.r().get(x_7_9086))) + 1) as f64) + (self.f_hsh_84_1(((i_3_9080 as f64) * 7.1)) * (62.0 - S_6239.bk_.r().get(x_7_9086))))) | i32i(0));;
            if (y_7_9094 < 64) {
                let _ = S_6239.moss_.get().push([(x_7_9086 as f64), (y_7_9094 as f64), ((i_3_9080 % 3) as f64), self.f_hsh_84_0(i_3_9080)]);
            }
            i_3_9080 = i_3_9080 + 1;
        }
        {  let t12 = Arr::<R<S16>>::of(vec![self.f_cloud_914(44, &Arr::<[f64; 3]>::of(vec![[0.0, 5.0, 12.0], [3.0, 11.0, 9.0], [9.0, 16.0, 5.0], [11.0, 15.0, 4.0], [15.0, 28.0, 1.0], [18.0, 24.0, 0.0], [27.0, 33.0, 3.0], [32.0, 37.0, 7.0], [36.0, 43.0, 11.0]]), 15), self.f_cloud_914(29, &Arr::<[f64; 3]>::of(vec![[0.0, 4.0, 9.0], [3.0, 12.0, 4.0], [5.0, 10.0, 3.0], [11.0, 17.0, 6.0], [16.0, 23.0, 5.0], [22.0, 28.0, 9.0]]), 11), self.f_cloud_914(38, &Arr::<[f64; 3]>::of(vec![[0.0, 7.0, 9.0], [5.0, 13.0, 6.0], [12.0, 17.0, 8.0], [16.0, 24.0, 3.0], [20.0, 30.0, 2.0], [29.0, 37.0, 7.0]]), 13)]); S_6239.cu_.set(t12); };
    }

    fn f_rgb3_906(&self) -> Arr<f64> {
        return Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
    }

    fn f_init_915(&self, S_6275: &R<S4>, sc_6276: f64, k_6277: &R<S7>) {
        let mut i_6278: i64 = 0;
        let mut i_2_9106: i64 = 0;
        let mut i_3_9107: i64 = 0;
        let mut i_4_9108: i64 = 0;
        let mut i_5_9109: i64 = 0;
        let mut i_6_9110: i64 = 0;
        S_6275.v_.set(Ta::<f64>::new(12.0));;
        S_6275.w_.set(Ta::<f64>::new(12.0));;
        S_6275.dw_.set(Ta::<f64>::new(3.0));;
        S_6275.v_.r().setif(sc_6276, 1);;
        S_6275.d[0].set(sc_6276);;
        S_6275.d[1].set((99.0 + 1e-9));;
        S_6275.d[2].set(k_6277.el_.get());;
        S_6275.d[3].set((20.5 + 1e-9));;
        S_6275.d[4].set((9.0 + 1e-9));;
        S_6275.d[5].set((5.0 + 1e-9));;
        S_6275.d[6].set(1e-9);;
        S_6275.d[7].set(1e-9);;
        S_6275.pc_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_6278 = 0;;
        'l1: while (i_6278 < 7) {
            let _ = S_6275.pc_.get().push(self.f_rgb3_906());
            i_6278 = i_6278 + 1;
        }
        S_6275.sk_.set(Ta::<f32>::new(((64 * 3) as f64)));;
        S_6275.lc_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_2_9106 = 0;;
        'l2: while (i_2_9106 < 11) {
            let _ = S_6275.lc_.get().push(self.f_rgb3_906());
            i_2_9106 = i_2_9106 + 1;
        }
        S_6275.cv_.set(Ta::<f64>::new(180.0));;
        S_6275.cw_.set(Ta::<f64>::new(180.0));;
        S_6275.df_.set(Ta::<f64>::new(180.0));;
        S_6275.dh_.set(Ta::<f64>::new(180.0));;
        S_6275.gw_.set(Ta::<f64>::new(180.0));;
        S_6275.gi_.set(Ta::<f64>::new(180.0));;
        S_6275.gh_.set(Ta::<f64>::new(180.0));;
        S_6275.al_.set(Ta::<f64>::new(64.0));;
        S_6275.shd_.set(Ta::<f64>::new(128.0));;
        S_6275.px_.set(Ta::<f64>::new(130.0));;
        S_6275.py_.set(Ta::<f64>::new(130.0));;
        S_6275.vx_.set(Ta::<f64>::new(130.0));;
        S_6275.vy_.set(Ta::<f64>::new(130.0));;
        S_6275.pg_.set(Ta::<f64>::new(130.0));;
        S_6275.pk_.set(Ta::<i8>::new(130.0));;
        S_6275.pb_.set(Ta::<u8>::new(130.0));;
        S_6275.pw_.set(Ta::<f64>::new(130.0));;
        i_3_9107 = 0;;
        'l3: while (i_3_9107 < 130) {
            S_6275.pk_.r().seti(i_3_9107, (-1));;
            S_6275.pw_.r().set(i_3_9107, (((i_3_9107 as f64) / 130.0) * 0.9));;
            i_3_9107 = i_3_9107 + 1;
        }
        S_6275.rx_.set(Ta::<f64>::new(28.0));;
        S_6275.ry_.set(Ta::<f64>::new(28.0));;
        S_6275.ra_.set(Ta::<f64>::new(28.0));;
        i_4_9108 = 0;;
        'l4: while (i_4_9108 < 28) {
            S_6275.ra_.r().seti(i_4_9108, 9);;
            i_4_9108 = i_4_9108 + 1;
        }
        S_6275.d[8].set(0.0);;
        S_6275.op_.set(Ta::<f64>::new((self.g_LIL_6168.len() as f64)));;
        S_6275.lv_.set(Ta::<f64>::new((self.g_LIL_6168.len() as f64)));;
        S_6275.cx_.set(Arr::<f64>::of(vec![(60.0 + 1e-9), (2.0 + 1e-9), (-56.0 + 1e-9)]));;
        i_5_9109 = (if (sc_6276 == 1.0) { 1 } else { 0 });;
        S_6275.con_.set(Arr::<f64>::of(vec![(i_5_9109 as f64), (i_5_9109 as f64), (i_5_9109 as f64)]));;
        S_6275.d[9].set(-1.0);;
        S_6275.d[10].set(1e-9);;
        S_6275.d[11].set((4.0 + 1e-9));;
        S_6275.d[12].set(0.0);;
        S_6275.d[13].set(1e-9);;
        S_6275.d[14].set((99.0 + 1e-9));;
        S_6275.d[15].set(0.0);;
        S_6275.bg_.set(Ta::<u8>::new((((128 * 64) * 3) as f64)));;
        S_6275.cc_.set(R::new(S9 { d1_: JC::new(<Arr<f64>>::u()), d2_: JC::new(<Arr<f64>>::u()), d3_: JC::new(<Arr<f64>>::u()), g_: JC::new(<Arr<f64>>::u()), h_: JC::new(<Arr<f64>>::u()), da_: Cell::new(f64::NAN), ga_: Cell::new(f64::NAN), dk_: Cell::new(f64::NAN), gn_: Cell::new(f64::NAN), rs_: Cell::new(f64::NAN), cr_: Cell::new(f64::NAN), ho_: Cell::new(f64::NAN), hl_: Cell::new(f64::NAN), cz_: Cell::new(f64::NAN) }));;
        S_6275.fc_.set(R::new(S10 { wh_: JC::new(<Arr<f64>>::u()), hs_: JC::new(<Arr<f64>>::u()), rn_: JC::new(<Arr<f64>>::u()), gd_: JC::new(<Arr<f64>>::u()), lc_: JC::new(<Arr<Arr<Arr<f64>>>>::u()) }));;
        S_6275.wc_.set(R::new(S11 { amp_: Cell::new(f64::NAN), wt_: JC::new(<Arr<f64>>::u()), deep_: JC::new(<Arr<f64>>::u()), wc_: JC::new(<Arr<f64>>::u()), cg_: JC::new(<Arr<f64>>::u()), gl_: Cell::new(f64::NAN), sg_: Cell::new(f64::NAN), sx_: Cell::new(f64::NAN), frz_: Cell::new(f64::NAN), slu_: Cell::new(f64::NAN), snow_: Cell::new(f64::NAN), i1_: JC::new(<Arr<f64>>::u()), i2_: JC::new(<Arr<f64>>::u()), ring_: Cell::new(f64::NAN), ra_: Cell::new(f64::NAN) }));;
        S_6275.sc2_.set(R::new(S12 { gl_: JC::new(<Arr<f64>>::u()), gd_: JC::new(<Arr<f64>>::u()), lt_: JC::new(<Arr<f64>>::u()), dp_: JC::new(<Arr<f64>>::u()), rim_: JC::new(<Arr<f64>>::u()), w1_: JC::new(<Arr<f64>>::u()), w2_: JC::new(<Arr<f64>>::u()), s1_: JC::new(<Arr<f64>>::u()), s2_: JC::new(<Arr<f64>>::u()), st_: JC::new(<Arr<f64>>::u()), sd_: JC::new(<Arr<f64>>::u()), lb_: JC::new(<Arr<f64>>::u()), lm_: Cell::new(f64::NAN), gw_: Cell::new(f64::NAN), droop_: Cell::new(f64::NAN) }));;
        i_6_9110 = 0;;
        'l5: while (i_6_9110 < self.g_LIL_6168.len()) {
            S_6275.op_.r().set(i_6_9110, self.g_OP_6160.getf(sc_6276));;
            i_6_9110 = i_6_9110 + 1;
        }
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_weigh_916(&self, S_6279: &R<S4>, sc_6280: f64, dt_6281: f64) {
        let mut i_6282: i64 = 0;
        let mut s_6283: f64 = f64::NAN;
        let mut q_6284: f64 = f64::NAN;
        let mut i_2_9111: i64 = 0;
        let mut q_2_9112: f64 = f64::NAN;
        let mut q_3_9113: f64 = f64::NAN;
        s_6283 = 1e-12;
        i_6282 = 0;;
        'l1: while (i_6282 < 12) {
            q_6284 = S_6279.v_.r().get(i_6282);;
            q_6284 = (q_6284 + (if ((i_6282 as f64) == sc_6280) { (dt_6281 / 9.0) } else { ((-dt_6281) / 9.0) }));;
            S_6279.v_.r().set(i_6282, { let a_ = (if (q_6284 < 0.0) { 0.0 } else { (if (q_6284 > 1.0) { 1.0 } else { q_6284 }) }); q_2_9112 = a_; a_ });;
            q_3_9113 = ((q_2_9112 * q_2_9112) * (3.0 - (2.0 * q_2_9112)));;
            S_6279.w_.r().set(i_6282, q_3_9113);;
            s_6283 = (s_6283 + q_3_9113);;
            i_6282 = i_6282 + 1;
        }
        i_2_9111 = 0;;
        'l2: while (i_2_9111 < 12) {
            { let t0 = S_6279.w_.get(); let t1 = i_2_9111; let t2 = t0.get(t1); let t3 = (t2 / s_6283); t0.set(t1, t3);  };
            i_2_9111 = i_2_9111 + 1;
        }
    }

    fn f_lerp_3(&self, a_321: i64, b_322: i64, t_323: f64) -> f64 {
        return ((a_321 as f64) + (((b_322 - a_321) as f64) * t_323));
    }

    fn f_num3_616(&self, k_4093: &R<S7>, d_4094: i64, u_4095: i64, n_4096: i64) -> f64 {
        let mut e_4097: f64 = f64::NAN;
        e_4097 = k_4093.el_.get();
        return (if (e_4097 >= 0.12) { self.f_lerp_3(u_4095, d_4094, self.f_clamp_2_0(((e_4097 - 0.12) / 0.6), 0, 1)) } else { self.f_lerp_3(u_4095, n_4096, self.f_clamp_2_0(((0.12 - e_4097) / 0.5), 0, 1)) });
    }

    fn f_tone_910(&self, S_6227: &R<S4>, i_6228: i64, o_6229: &Arr<f64>) {
        let mut a_6230: i64 = 0;
        let mut b_6231: i64 = 0;
        let mut p_6232: [f64; 3] = <[f64; 3]>::u();
        let mut r_6233: f64 = f64::NAN;
        let mut g_6234: f64 = f64::NAN;
        let mut l_6235: f64 = f64::NAN;
        let mut w_6236: Ta<f64> = <Ta<f64>>::u();
        let mut dw_6237: Ta<f64> = <Ta<f64>>::u();
        let mut q_6238: f64 = f64::NAN;
        r_6233 = 0.0;
        g_6234 = 0.0;
        l_6235 = 0.0;
        w_6236 = S_6227.w_.get();
        dw_6237 = S_6227.dw_.get();
        a_6230 = 0;;
        'l1: while (a_6230 < 12) {
            if (w_6236.get(a_6230) > 0.0) {
                b_6231 = 0;;
                'l2: while (b_6231 < 3) {
                    if (dw_6237.get(b_6231) > 0.0) {
                        p_6232 = self.g_PAL_6139.at(a_6230).at(b_6231).get(i_6228);;
                        q_6238 = (w_6236.get(a_6230) * dw_6237.get(b_6231));
                        r_6233 = (r_6233 + (p_6232[0] * q_6238));;
                        g_6234 = (g_6234 + (p_6232[1] * q_6238));;
                        l_6235 = (l_6235 + (p_6232[2] * q_6238));;
                    }
                    b_6231 = b_6231 + 1;
                }
            }
            a_6230 = a_6230 + 1;
        }
        o_6229.set(0, r_6233);;
        o_6229.set(1, g_6234);;
        o_6229.set(2, l_6235);;
    }

    fn f_eas_943(&self, key_6713: Sym, on_6714: bool, up_6715: i64, dn_6716: i64, S_6649: &R<S4>, first_6650: bool, dt_6651: f64) -> f64 {
        let mut on_2_9371: i64 = 0;
        on_2_9371 = (if on_6714 { 1 } else { 0 });;
        { let t0 = key_6713; let t1 = (if first_6650 { ((on_2_9371 as f64) + 1e-9) } else { (S_6649.dg(key_6713) + self.f_clamp_2_1(((on_2_9371 as f64) - S_6649.dg(key_6713)), ((-dt_6651) / (dn_6716 as f64)), (dt_6651 / (up_6715 as f64)))) }); S_6649.ds(t0, t1); };
        return S_6649.dg(key_6713);
    }

    fn f_val_908(&self, T_6214: &Arr<f64>, w_6215: &Ta<f64>) -> f64 {
        let mut i_6216: i64 = 0;
        let mut s_6217: f64 = f64::NAN;
        s_6217 = 1e-9;
        i_6216 = 0;;
        'l1: while (i_6216 < 12) {
            s_6217 = (s_6217 + (T_6214.get(i_6216) * w_6215.get(i_6216)));;
            i_6216 = i_6216 + 1;
        }
        return s_6217;
    }

    fn f_events_941(&self, S_6642: &R<S4>, dt_6643: f64, sc_6644: f64) {
        let mut L_6645: Arr<f64> = <Arr<f64>>::u();
        if (S_6642.d[9].get() < 0.0) {
            {  let t0 = S_6642.d[11].get(); let t1 = (t0 - dt_6643); S_6642.d[11].set(t1);  };
            if ((S_6642.d[11].get() < 0.0) && (S_6642.d[1].get() > 9.0)) {
                L_6645 = self.g_EVS_6166.getf(sc_6644);
                S_6642.d[9].set(L_6645.getf((S_6642.d[12].get() % (L_6645.len() as f64))));;
                {  let t2 = S_6642.d[12].get(); let n_ = t2 + 1.0; S_6642.d[12].set(n_);  };
                S_6642.d[10].set(1e-9);;
                if (S_6642.d[9].get() == 3.0) {
                    S_6642.d[14].set(1e-9);;
                }
            }
        } else {
            {  let t3 = S_6642.d[10].get(); let t4 = (t3 + dt_6643); S_6642.d[10].set(t4);  };
            if (S_6642.d[10].get() > vgf(&self.g_EDUR_6167, S_6642.d[9].get())) {
                S_6642.d[9].set(-1.0);;
                S_6642.d[11].set((5.0 + 1e-9));;
            }
        }
    }

    fn f_s01_907_1(&self, x_6211: f64, a_6212: i64, b_6213: i64) -> f64 {
        let mut x_2_9072: f64 = f64::NAN;
        let mut x_3_9073: f64 = f64::NAN;
        x_2_9072 = ((x_6211 - (a_6212 as f64)) / ((b_6213 - a_6212) as f64));;
        x_3_9073 = (if (x_2_9072 < 0.0) { 0.0 } else { (if (x_2_9072 > 1.0) { 1.0 } else { x_2_9072 }) });;
        return ((x_3_9073 * x_3_9073) * (3.0 - (2.0 * x_3_9073)));
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_6778: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_6779: Arr<f64> = <Arr<f64>>::u();
        a_2_6778 = self.f_C_1(&a_324);;
        b_2_6779 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_6778.get(0) + ((b_2_6779.get(0) - a_2_6778.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_6778.get(1) + ((b_2_6779.get(1) - a_2_6778.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_6778.get(2) + ((b_2_6779.get(2) - a_2_6778.get(2)) * t_326)))) as f64)]);
    }

    fn f_skyPx_917(&self, sk_6285: &Ta<f32>, gx_6286: f64, gy_6287: f64, gc_6288: &Arr<f64>, ga_6289: f64) {
        let mut y_6290: i64 = 0;
        let mut x_6291: i64 = 0;
        let mut p_6292: i64 = 0;
        let mut r_6293: f64 = f64::NAN;
        let mut g_6294: f64 = f64::NAN;
        let mut b_6295: f64 = f64::NAN;
        let mut F_6296: Ta<u8> = <Ta<u8>>::u();
        let mut d_6297: f64 = f64::NAN;
        let mut yy_6298: f64 = f64::NAN;
        let mut d_2_9120: f64 = f64::NAN;
        p_6292 = 0;
        F_6296 = self.g_fb_5.clone();
        y_6290 = 0;;
        'l1: while (y_6290 <= 37) {
            r_6293 = sk_6285.get((y_6290 * 3));;
            g_6294 = sk_6285.get(((y_6290 * 3) + 1));;
            b_6295 = sk_6285.get(((y_6290 * 3) + 2));;
            yy_6298 = (((y_6290 as f64) - gy_6287) * 1.5);;
            yy_6298 = (yy_6298 * yy_6298);;
            x_6291 = 0;;
            'l2: while (x_6291 < 128) {
                'c2: {
                    if (ga_6289 > 0.01) {
                        d_6297 = (1.0 - ((yy_6298 + (((x_6291 as f64) - gx_6286) * ((x_6291 as f64) - gx_6286))) / 2600.0));;
                        if (d_6297 > 0.0) {
                            d_2_9120 = ((d_6297 * d_6297) * ga_6289);;
                            F_6296.set(p_6292, (r_6293 + ((gc_6288.get(0) - r_6293) * d_2_9120)));;
                            F_6296.set((p_6292 + 1), (g_6294 + ((gc_6288.get(1) - g_6294) * d_2_9120)));;
                            F_6296.set((p_6292 + 2), (b_6295 + ((gc_6288.get(2) - b_6295) * d_2_9120)));;
                            break 'c2;
                        }
                    }
                    F_6296.set(p_6292, r_6293);;
                    F_6296.set((p_6292 + 1), g_6294);;
                    F_6296.set((p_6292 + 2), b_6295);;
                }
                x_6291 = x_6291 + 1; p_6292 = (p_6292 + 3);;
            }
            y_6290 = y_6290 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6787: i64 = 0;
        let mut y_2_6788: i64 = 0;
        let mut c_2_6789: Arr<f64> = <Arr<f64>>::u();
        x_2_6787 = i64f(m::floor(x_367));;
        y_2_6788 = i64f(m::floor(y_368));;
        if (((((x_2_6787 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6787 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6788 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6788 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6789 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6788 * 128) + x_2_6787) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6789.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6789.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6789.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6789.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6789.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6789.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_massPx_919(&self, A_6318: &Ta<f32>, B_6319: &Ta<f32>, up_6320: f64, c1_6321: &Arr<f64>, c2_6322: &Arr<f64>, off_6323: i64) {
        let mut x_6324: i64 = 0;
        let mut y_6325: i64 = 0;
        let mut q_6326: f64 = f64::NAN;
        let mut e_6327: f64 = f64::NAN;
        let mut p_6328: i64 = 0;
        let mut F_6329: Ta<u8> = <Ta<u8>>::u();
        let mut lv_6330: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_6331: f64 = f64::NAN;
        let mut q_2_9133: Arr<f64> = <Arr<f64>>::u();
        F_6329 = self.g_fb_5.clone();
        lv_6330 = Arr::<Arr<f64>>::of(vec![c2_6322.clone(), self.f_mix_4(&c2_6322, &c1_6321, 0.25), self.f_mix_4(&c2_6322, &c1_6321, 0.5), self.f_mix_4(&c2_6322, &c1_6321, 0.75)]);
        x_6324 = 0;;
        'l1: while (x_6324 < 128) {
            e_6327 = ((((15.0 + (17.0 * self.f_s01_907_0(x_6324, 34, 112))) + ((A_6318.get((i32i(i32i(30) << (8 & 31)) + (i32i(((x_6324 * 2) - (off_6323 * 2))) & i32i(255)))) - 0.5) * 11.0)) + ((B_6319.get((i32i(i32i(9) << (8 & 31)) + (i32i(((x_6324 * 4) - (off_6323 * 4))) & i32i(255)))) - 0.5) * 5.0)) - (44.0 * (1.0 - self.f_s01_907_1(((up_6320 * 1.6) - ((x_6324 as f64) * 0.0047)), 0, 1))));;
            y_6325 = 0;;
            'l2: while (((y_6325 as f64) < e_6327) && (y_6325 <= 37)) {
                q_6326 = ((A_6318.get((i32i(i32i((i32i((y_6325 * 2)) & i32i(63))) << (8 & 31)) + (i32i(((x_6324 - off_6323) + y_6325)) & i32i(255)))) * 0.6) + (B_6319.get((i32i(i32i((i32i((y_6325 * 3)) & i32i(63))) << (8 & 31)) + (i32i((x_6324 - (off_6323 * 2))) & i32i(255)))) * 0.4));;
                a_6331 = (if ((e_6327 - (y_6325 as f64)) < 1.0) { (e_6327 - (y_6325 as f64)) } else { 1.0 });;
                q_2_9133 = lv_6330.get((if ((e_6327 - (y_6325 as f64)) < 2.2) { 3 } else { (if (q_6326 < 0.4) { 0 } else { (if (q_6326 < 0.5) { 1 } else { (if (q_6326 < 0.62) { 2 } else { 3 }) }) }) }));;
                p_6328 = (((y_6325 * 128) + x_6324) * 3);;
                a_6331 = (a_6331 * 0.94);;
                { let t0 = p_6328; let t1 = F_6329.geti(t0); let t2 = ((t1 as f64) + ((q_2_9133.get(0) - (F_6329.geti(p_6328) as f64)) * a_6331)); F_6329.set(t0, t2);  };
                { let t3 = (p_6328 + 1); let t4 = F_6329.geti(t3); let t5 = ((t4 as f64) + ((q_2_9133.get(1) - (F_6329.geti((p_6328 + 1)) as f64)) * a_6331)); F_6329.set(t3, t5);  };
                { let t6 = (p_6328 + 2); let t7 = F_6329.geti(t6); let t8 = ((t7 as f64) + ((q_2_9133.get(2) - (F_6329.geti((p_6328 + 2)) as f64)) * a_6331)); F_6329.set(t6, t8);  };
                y_6325 = y_6325 + 1;
            }
            x_6324 = x_6324 + 1;
        }
    }

    fn f_px_20_1(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6787: i64 = 0;
        let mut y_2_6788: i64 = 0;
        let mut c_2_6789: Arr<f64> = <Arr<f64>>::u();
        x_2_6787 = x_367;;
        y_2_6788 = y_368;;
        if (((((x_2_6787 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6787 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6788 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6788 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6789 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6788 * 128) + x_2_6787) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6789.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6789.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6789.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6789.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6789.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6789.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_glow_620_0(&self, cx_4144: f64, cy_4145: f64, r_4146: i64, col_4147: &Arr<f64>, a_4148: f64) {
        let mut j_4149: i64 = 0;
        let mut i_4150: i64 = 0;
        let mut d_4151: f64 = f64::NAN;
        let mut cx_2_8136: i64 = 0;
        let mut cy_2_8137: i64 = 0;
        let mut col_2_8138: Arr<f64> = <Arr<f64>>::u();
        if (a_4148 < 0.02) {
            return;
        }
        col_2_8138 = self.f_C_1(&col_4147);;
        cx_2_8136 = i64f(m::round(cx_4144));;
        cy_2_8137 = i64f(m::round(cy_4145));;
        j_4149 = (-r_4146);
        'l1: while (j_4149 <= r_4146) {
            i_4150 = (-r_4146);
            'l2: while (i_4150 <= r_4146) {
                d_4151 = (1.0 - (m::sqrt((((i_4150 * i_4150) + (j_4149 * j_4149)) as f64)) / (r_4146 as f64)));
                if (d_4151 > 0.0) {
                    self.f_px_20_1((cx_2_8136 + i_4150), (cy_2_8137 + j_4149), &col_2_8138, ((a_4148 * d_4151) * d_4151));
                }
                i_4150 = i_4150 + 1;
            }
            j_4149 = j_4149 + 1;
        }
    }

    fn f_aaDisc_622(&self, cx_4161: f64, cy_4162: f64, r_4163: f64, c_4164: &Arr<f64>, a_4165: f64) {
        let mut R_4166: i64 = 0;
        let mut X_4167: i64 = 0;
        let mut Y_4168: i64 = 0;
        let mut j_4169: i64 = 0;
        let mut i_4170: i64 = 0;
        let mut d_4171: f64 = f64::NAN;
        let mut c_2_8144: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8145: f64 = f64::NAN;
        c_2_8144 = self.f_C_1(&c_4164);;
        a_2_8145 = (if a_4165.is_nan() { 1.0 } else { a_4165 });;
        R_4166 = i64f(m::ceil((r_4163 + 1.0)));
        X_4167 = i64f(m::floor(cx_4161));
        Y_4168 = i64f(m::floor(cy_4162));
        j_4169 = (-R_4166);
        'l1: while (j_4169 <= R_4166) {
            i_4170 = (-R_4166);
            'l2: while (i_4170 <= R_4166) {
                d_4171 = ((r_4163 + 0.5) - m::sqrt((((((X_4167 + i_4170) as f64) - cx_4161) * (((X_4167 + i_4170) as f64) - cx_4161)) + ((((Y_4168 + j_4169) as f64) - cy_4162) * (((Y_4168 + j_4169) as f64) - cy_4162)))));
                if (d_4171 > 0.0) {
                    self.f_px_20_1((X_4167 + i_4170), (Y_4168 + j_4169), &c_2_8144, (a_2_8145 * m::min(1.0, d_4171)));
                }
                i_4170 = i_4170 + 1;
            }
            j_4169 = j_4169 + 1;
        }
    }

    fn f_veilPx_918(&self, A_6299: &Ta<f32>, B_6300: &Ta<f32>, a0_6301: f64, c1_6302: &Arr<f64>, c2_6303: &Arr<f64>, off_6304: i64, open_6305: f64, cs_6306: f64, sn_6307: f64) {
        let mut x_6308: i64 = 0;
        let mut y_6309: i64 = 0;
        let mut p_6310: i64 = 0;
        let mut q_6311: f64 = f64::NAN;
        let mut a_6312: f64 = f64::NAN;
        let mut F_6313: Ta<u8> = <Ta<u8>>::u();
        let mut lv_6314: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut u_6315: f64 = f64::NAN;
        let mut v_6316: f64 = f64::NAN;
        let mut o2_6317: i64 = 0;
        let mut q_2_9123: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_9126: f64 = f64::NAN;
        let mut u_3_9127: f64 = f64::NAN;
        let mut v_2_9129: f64 = f64::NAN;
        p_6310 = 0;
        F_6313 = self.g_fb_5.clone();
        lv_6314 = Arr::<Arr<f64>>::of(vec![c2_6303.clone(), self.f_mix_4(&c2_6303, &c1_6302, 0.3), self.f_mix_4(&c2_6303, &c1_6302, 0.55), self.f_mix_4(&c2_6303, &c1_6302, 0.8), c1_6302.clone()]);
        o2_6317 = (i32f(((off_6304 as f64) * 1.7)) | i32i(0));
        y_6309 = 0;;
        'l1: while (y_6309 < 37) {
            x_6308 = 0;;
            'l2: while (x_6308 < 128) {
                q_6311 = ((A_6299.get((i32i(i32i(y_6309) << (8 & 31)) + (i32i((x_6308 - off_6304)) & i32i(255)))) * 0.6) + (B_6300.get((i32i(i32i((i32i((y_6309 * 2)) & i32i(63))) << (8 & 31)) + (i32i((x_6308 - o2_6317)) & i32i(255)))) * 0.4));;
                a_6312 = ((a0_6301 * (0.72 + (0.5 * q_6311))) * (if (y_6309 > 27) { (1.0 - (((y_6309 - 27) as f64) / 17.0)) } else { 1.0 }));;
                if (open_6305 > 0.01) {
                    u_6315 = ((((x_6308 - 44) as f64) * cs_6306) - (((y_6309 - 25) as f64) * sn_6307));;
                    v_6316 = (((((x_6308 - 44) as f64) * sn_6307) + (((y_6309 - 25) as f64) * cs_6306)) - (if (u_6315 > 0.0) { (u_6315 * 0.16) } else { 0.0 }));;
                    v_2_9129 = (v_6316 / ((9.0 + (if (u_6315 > 0.0) { (u_6315 * 0.13) } else { 0.0 })) + (7.0 * (q_6311 - 0.5))));;
                    u_2_9126 = (if (u_6315 < 0.0) { (u_6315 * 0.09) } else { (u_6315 * 0.0105) });;
                    u_3_9127 = ((1.0 - (u_2_9126 * u_2_9126)) - (v_2_9129 * v_2_9129));;
                    if (u_3_9127 > 0.0) {
                        a_6312 = (a_6312 * (1.0 - (open_6305 * (if (u_3_9127 > 0.4) { 1.0 } else { (u_3_9127 * 2.5) }))));;
                    }
                }
                if (a_6312 > 1.0) {
                    a_6312 = 1.0;;
                }
                q_2_9123 = lv_6314.get((if (q_6311 < 0.36) { 0 } else { (if (q_6311 < 0.45) { 1 } else { (if (q_6311 < 0.54) { 2 } else { (if (q_6311 < 0.65) { 3 } else { 4 }) }) }) }));;
                { let t0 = p_6310; let t1 = F_6313.geti(t0); let t2 = ((t1 as f64) + ((q_2_9123.get(0) - (F_6313.geti(p_6310) as f64)) * a_6312)); F_6313.set(t0, t2);  };
                { let t3 = (p_6310 + 1); let t4 = F_6313.geti(t3); let t5 = ((t4 as f64) + ((q_2_9123.get(1) - (F_6313.geti((p_6310 + 1)) as f64)) * a_6312)); F_6313.set(t3, t5);  };
                { let t6 = (p_6310 + 2); let t7 = F_6313.geti(t6); let t8 = ((t7 as f64) + ((q_2_9123.get(2) - (F_6313.geti((p_6310 + 2)) as f64)) * a_6312)); F_6313.set(t6, t8);  };
                x_6308 = x_6308 + 1; p_6310 = (p_6310 + 3);;
            }
            y_6309 = y_6309 + 1;
        }
    }

    fn f_s01_907_2(&self, x_6211: f64, a_6212: i64, b_6213: f64) -> f64 {
        let mut x_2_9072: f64 = f64::NAN;
        let mut x_3_9073: f64 = f64::NAN;
        x_2_9072 = ((x_6211 - (a_6212 as f64)) / (b_6213 - (a_6212 as f64)));;
        x_3_9073 = (if (x_2_9072 < 0.0) { 0.0 } else { (if (x_2_9072 > 1.0) { 1.0 } else { x_2_9072 }) });;
        return ((x_3_9073 * x_3_9073) * (3.0 - (2.0 * x_3_9073)));
    }

    fn f_s01_907_3(&self, x_6211: f64, a_6212: f64, b_6213: f64) -> f64 {
        let mut x_2_9072: f64 = f64::NAN;
        let mut x_3_9073: f64 = f64::NAN;
        x_2_9072 = ((x_6211 - a_6212) / (b_6213 - a_6212));;
        x_3_9073 = (if (x_2_9072 < 0.0) { 0.0 } else { (if (x_2_9072 > 1.0) { 1.0 } else { x_2_9072 }) });;
        return ((x_3_9073 * x_3_9073) * (3.0 - (2.0 * x_3_9073)));
    }

    fn f_curtains_923(&self, S_6414: &R<S4>, t_6415: f64, a0_6416: f64, pulse_6417: f64, n_6418: i64) {
        let mut x_6419: i64 = 0;
        let mut y_6420: i64 = 0;
        let mut c_6421: i64 = 0;
        let mut b_6422: f64 = f64::NAN;
        let mut h_6423: f64 = f64::NAN;
        let mut a_6424: f64 = f64::NAN;
        let mut p_6425: i64 = 0;
        let mut q_6426: f64 = f64::NAN;
        let mut F_6427: Ta<u8> = <Ta<u8>>::u();
        let mut G_6428: Ta<f32> = <Ta<f32>>::u();
        let mut e_6429: f64 = f64::NAN;
        let mut r_6430: f64 = f64::NAN;
        let mut e_2_9187: f64 = f64::NAN;
        F_6427 = self.g_fb_5.clone();
        G_6428 = S_6414.g1_.get();
        c_6421 = 0;;
        'l1: while (c_6421 < 2) {
            x_6419 = 0;;
            'l2: while (x_6419 < 128) {
                b_6422 = (((((if (c_6421 != 0) { 33 } else { 27 }) as f64) - (((if (c_6421 != 0) { 5 } else { 9 }) as f64) * self.f_s01_907_0(x_6419, 20, 120))) + (3.2 * m::sin(((((x_6419 as f64) * 0.055) + (t_6415 * (if (c_6421 != 0) { (-0.32) } else { 0.27 }))) + ((c_6421 * 2) as f64))))) + (1.4 * m::sin(((((x_6419 as f64) * 0.17) - (t_6415 * 0.5)) + (c_6421 as f64)))));;
                h_6423 = (((if (c_6421 != 0) { 17 } else { 22 }) as f64) + (5.0 * m::sin(((((x_6419 as f64) * 0.043) - (t_6415 * 0.21)) + ((c_6421 * 4) as f64)))));;
                e_6429 = ((G_6428.get((i32i((i32f((((x_6419 * 5) as f64) + (t_6415 * ((if (c_6421 != 0) { 9 } else { (-7) }) as f64)))) | i32i(0))) & i32i(255))) * 0.65) + (G_6428.get((i32i((i32f(((((x_6419 * 2) as f64) - (t_6415 * 5.0)) + 90.0)) | i32i(0))) & i32i(255))) * 0.5));;
                e_2_9187 = ((((m::max(0.0, (e_6429 - 0.2)) * 2.3) * a0_6416) * (if (c_6421 != 0) { 0.75 } else { 1.0 })) * (0.55 + (0.45 * m::sin(((((x_6419 as f64) * 0.03) - (t_6415 * 0.35)) + ((c_6421 as f64) * 2.2))))));;
                e_2_9187 = (e_2_9187 * (1.0 + (pulse_6417 * m::max(0.0, (1.0 - (((x_6419 - n_6418).abs() as f64) / 26.0))))));;
                y_6420 = (i32f(b_6422) | i32i(0));;
                'l3: while (((y_6420 as f64) > (b_6422 - h_6423)) && (y_6420 >= 0)) {
                    'c3: {
                        q_6426 = ((b_6422 - (y_6420 as f64)) / h_6423);;
                        a_6424 = (e_2_9187 * (if (q_6426 < 0.1) { (0.7 + (q_6426 * 4.0)) } else { (1.1 - q_6426) }));;
                        a_6424 = (a_6424 * (1.0 - ((1.0 - S_6414.zn_.r().get((((if (y_6420 < 0) { 0 } else { y_6420 }) * 128) + x_6419))) * 1.8)));;
                        if ((y_6420 > 37) || (a_6424 <= 0.0)) {
                            break 'c3;
                        }
                        if (a_6424 > 0.85) {
                            a_6424 = 0.85;;
                        }
                        p_6425 = (((y_6420 * 128) + x_6419) * 3);;
                        r_6430 = (if (q_6426 < 0.45) { (110.0 + (q_6426 * 60.0)) } else { (137.0 + ((q_6426 - 0.45) * 190.0)) });;
                        { let t0 = p_6425; let t1 = F_6427.geti(t0); let t2 = ((t1 as f64) + ((r_6430 - (F_6427.geti(p_6425) as f64)) * a_6424)); F_6427.set(t0, t2);  };
                        { let t3 = (p_6425 + 1); let t4 = F_6427.geti(t3); let t5 = ((t4 as f64) + (((if (q_6426 < 0.45) { (255.0 - (q_6426 * 90.0)) } else { (214.0 - ((q_6426 - 0.45) * 250.0)) }) - (F_6427.geti((p_6425 + 1)) as f64)) * a_6424)); F_6427.set(t3, t5);  };
                        { let t6 = (p_6425 + 2); let t7 = F_6427.geti(t6); let t8 = ((t7 as f64) + (((200.0 + (q_6426 * 55.0)) - (F_6427.geti((p_6425 + 2)) as f64)) * a_6424)); F_6427.set(t6, t8);  };
                    }
                    y_6420 = y_6420 - 1;
                }
                x_6419 = x_6419 + 1;
            }
            c_6421 = c_6421 + 1;
        }
    }

    fn f_tails_920(&self, S_6332: &R<S4>, t_6333: f64, D_6334: f64, w_6335: &Ta<f64>, gap_6336: f64) {
        let mut u_6337: i64 = 0;
        let mut a_6338: f64 = f64::NAN;
        let mut g_6339: f64 = f64::NAN;
        let mut amp_6340: f64 = f64::NAN;
        let mut kn_6341: f64 = f64::NAN;
        let mut dc_6342: f64 = f64::NAN;
        let mut dw_6343: f64 = f64::NAN;
        let mut sw_6344: f64 = f64::NAN;
        let mut brk_6345: f64 = f64::NAN;
        let mut d_6346: f64 = f64::NAN;
        let mut a_2_9137: f64 = f64::NAN;
        let mut d_2_9139: f64 = f64::NAN;
        g_6339 = S_6332.d[4].get();
        amp_6340 = self.f_val_908(&self.g_GM_6150, &w_6335);
        kn_6341 = self.f_val_908(&self.g_KN_6152, &w_6335);
        dc_6342 = ((self.f_val_908(&self.g_DC_6146, &w_6335) * (0.6 + (0.4 * (1.0 - D_6334)))) * 25.0);
        dw_6343 = self.f_val_908(&self.g_DW_6145, &w_6335);
        sw_6344 = ((0.4 + (w_6335.get(2) * 1.4)) + (w_6335.get(11) * 1.8));
        brk_6345 = ((0.9 * w_6335.get(11)) + (0.5 * w_6335.get(8)));
        u_6337 = 0;;
        'l1: while (u_6337 < 180) {
            S_6332.cv_.r().set(u_6337, ((dc_6342 * m::pow(((u_6337 as f64) / 90.0), 1.55)) + (((sw_6344 * (u_6337 as f64)) / 70.0) * m::sin((((u_6337 as f64) * 0.07) - (t_6333 * 0.9))))));;
            S_6332.cw_.r().set(u_6337, ((3.2 + ((u_6337 as f64) * 0.135)) * dw_6343));;
            { let t0 = S_6332.df_.get(); let t1 = u_6337; let t2 = (m::min(1.0, (0.25 + ((u_6337 as f64) / 9.0))) * (1.0 - (0.5 * self.f_s01_907_0(u_6337, 20, 110)))); t0.set(t1, t2); };
            { let t3 = S_6332.dh_.get(); let t4 = u_6337; let t5 = (if ((w_6335.get(8) < 0.01) || (u_6337 < 10)) { 1.0 } else { (1.0 - (((0.85 * w_6335.get(8)) * m::min(1.0, (((u_6337 - 9) as f64) / 8.0))) * self.f_s01_907_3((m::sin((((u_6337 as f64) * 0.21) - (S_6332.d[5].get() * 0.21))) + (0.7 * m::sin(((((u_6337 as f64) * 0.47) - (S_6332.d[5].get() * 0.47)) + 2.0)))), 0.1, 0.9))) }); t3.set(t4, t5); };
            S_6332.gw_.r().set(u_6337, ((amp_6340 * m::min(1.4, ((u_6337 as f64) / 46.0))) * ((m::sin((((u_6337 as f64) * 0.15) - (g_6339 * 0.17))) * 1.5) + (m::sin(((((u_6337 as f64) * 0.33) - (g_6339 * 0.3)) + 1.0)) * 0.7))));;
            a_6338 = S_6332.g1_.r().get((i32i((i32f((((u_6337 * 3) as f64) - (g_6339 * 3.0))) | i32i(0))) & i32i(255)));;
            d_6346 = a_6338;;
            a_2_9137 = (0.5 + ((kn_6341 * m::max(0.0, (a_6338 - 0.45))) * 2.4));;
            if ((brk_6345 > 0.02) && (d_6346 < 0.42)) {
                a_2_9137 = (a_2_9137 * (1.0 - (brk_6345 * m::min(1.0, ((0.42 - d_6346) * 9.0)))));;
            }
            if (gap_6336 >= 0.0) {
                d_2_9139 = ((m::abs(((u_6337 as f64) - gap_6336)) - 2.0) - (gap_6336 * 0.08));;
                if (d_2_9139 < 0.0) {
                    a_2_9137 = 0.0;;
                } else {
                    if (d_2_9139 < 3.0) {
                        a_2_9137 = (a_2_9137 * (d_2_9139 / 3.0));;
                    } else {
                        if ((d_2_9139 < 9.0) && ((u_6337 as f64) > gap_6336)) {
                            a_2_9137 = (a_2_9137 * 1.7);;
                        }
                    }
                }
            }
            { let t6 = S_6332.gi_.get(); let t7 = u_6337; let t8 = ((a_2_9137 * m::min(1.0, ((u_6337 as f64) / 5.0))) * (1.0 - (0.35 * self.f_s01_907_0(u_6337, 40, 120)))); t6.set(t7, t8); };
            S_6332.gh_.r().set(u_6337, ((0.9 + ((u_6337 as f64) * 0.02)) + (m::max(0.0, (a_2_9137 - 0.8)) * 1.5)));;
            u_6337 = u_6337 + 1;
        }
    }

    fn f_tint_909(&self, T_6218: &Arr<R<S18>>, w_6219: &Ta<f64>, c_6220: &Arr<f64>) -> Arr<f64> {
        let mut i_6221: i64 = 0;
        let mut a_6222: f64 = f64::NAN;
        let mut r_6223: f64 = f64::NAN;
        let mut g_6224: f64 = f64::NAN;
        let mut b_6225: f64 = f64::NAN;
        let mut q_6226: Arr<f64> = <Arr<f64>>::u();
        r_6223 = c_6220.get(0);
        g_6224 = c_6220.get(1);
        b_6225 = c_6220.get(2);
        i_6221 = 0;;
        'l1: while (i_6221 < 12) {
            if ((w_6219.get(i_6221) > 0.001) && tr(T_6218.at(i_6221)._1_.get())) {
                a_6222 = (T_6218.at(i_6221)._1_.get() * w_6219.get(i_6221));;
                q_6226 = self.f_C_1(&T_6218.at(i_6221)._0_.get());;
                r_6223 = (r_6223 + ((q_6226.get(0) - c_6220.get(0)) * a_6222));;
                g_6224 = (g_6224 + ((q_6226.get(1) - c_6220.get(1)) * a_6222));;
                b_6225 = (b_6225 + ((q_6226.get(2) - c_6220.get(2)) * a_6222));;
            }
            i_6221 = i_6221 + 1;
        }
        return Arr::<f64>::of(vec![r_6223, g_6224, b_6225]);
    }

    fn f_virga_922(&self, S_6396: &R<S4>, cs_6397: f64, sn_6398: f64, vg_6399: f64, c_6400: &Arr<f64>, t_6401: f64) {
        let mut x_6402: i64 = 0;
        let mut y_6403: i64 = 0;
        let mut u_6404: f64 = f64::NAN;
        let mut i_6405: i64 = 0;
        let mut y0_6406: f64 = f64::NAN;
        let mut a_6407: f64 = f64::NAN;
        let mut n_6408: f64 = f64::NAN;
        let mut F_6409: Ta<u8> = <Ta<u8>>::u();
        let mut p_6410: i64 = 0;
        let mut G_6411: Ta<f32> = <Ta<f32>>::u();
        let mut T_6412: Ta<f32> = <Ta<f32>>::u();
        let mut e_6413: f64 = f64::NAN;
        let mut e_2_9178: f64 = f64::NAN;
        F_6409 = self.g_fb_5.clone();
        G_6411 = S_6396.g1_.get();
        T_6412 = S_6396.n2_.get();
        x_6402 = (44 + 6);;
        'l1: while (x_6402 < 128) {
            'c1: {
                u_6404 = (((x_6402 - 44) as f64) / cs_6397);;
                i_6405 = 170.min((i32f(u_6404) | i32i(0)));;
                y0_6406 = ((25.0 - (u_6404 * sn_6398)) + ((S_6396.cv_.r().get(i_6405) + (S_6396.cw_.r().get(i_6405) * 0.3)) / 1.0));;
                e_6413 = ((G_6411.get((i32i(((x_6402 * 7) + (i32f((t_6401 * 2.0)) | i32i(0)))) & i32i(255))) * 0.6) + (G_6411.get((i32i(((x_6402 * 3) - (i32f((t_6401 * 3.0)) | i32i(0)))) & i32i(255))) * 0.4));;
                e_2_9178 = ((m::max(0.0, (e_6413 - 0.36)) * 2.6) * vg_6399);;
                if (e_2_9178 < 0.02) {
                    break 'c1;
                }
                if (y0_6406 < 0.0) {
                    y0_6406 = 0.0;;
                }
                y_6403 = (i32f(y0_6406) | i32i(0));;
                'l2: while (y_6403 <= 37) {
                    n_6408 = T_6412.get((i32i(i32i((i32f((((y_6403 * 3) as f64) - (t_6401 * 60.0))) & i32i(63))) << (8 & 31)) + (i32i((x_6402 * 9)) & i32i(255))));;
                    a_6407 = (((e_2_9178 * (0.35 + (0.75 * n_6408))) * m::min(1.0, ((((y_6403 as f64) - y0_6406) + 1.0) / 4.0))) * S_6396.zn_.r().get(((y_6403 * 128) + x_6402)));;
                    if (a_6407 > 0.8) {
                        a_6407 = 0.8;;
                    }
                    p_6410 = (((y_6403 * 128) + x_6402) * 3);;
                    { let t0 = p_6410; let t1 = F_6409.geti(t0); let t2 = ((t1 as f64) + ((c_6400.get(0) - (F_6409.geti(p_6410) as f64)) * a_6407)); F_6409.set(t0, t2);  };
                    { let t3 = (p_6410 + 1); let t4 = F_6409.geti(t3); let t5 = ((t4 as f64) + ((c_6400.get(1) - (F_6409.geti((p_6410 + 1)) as f64)) * a_6407)); F_6409.set(t3, t5);  };
                    { let t6 = (p_6410 + 2); let t7 = F_6409.geti(t6); let t8 = ((t7 as f64) + ((c_6400.get(2) - (F_6409.geti((p_6410 + 2)) as f64)) * a_6407)); F_6409.set(t6, t8);  };
                    y_6403 = y_6403 + 1;
                }
            }
            x_6402 = x_6402 + 1;
        }
    }

    fn f_cometPx_921(&self, S_6347: &R<S4>, cs_6348: f64, sn_6349: f64, c_6350: &R<S9>, t_6351: f64) {
        let mut x_6352: i64 = 0;
        let mut y_6353: i64 = 0;
        let mut p_6354: i64 = 0;
        let mut dx_6355: i64 = 0;
        let mut dy_6356: i64 = 0;
        let mut u_6357: f64 = f64::NAN;
        let mut v_6358: f64 = f64::NAN;
        let mut i_6359: i64 = 0;
        let mut q_6360: f64 = f64::NAN;
        let mut a_6361: f64 = f64::NAN;
        let mut n_6362: f64 = f64::NAN;
        let mut r_6363: f64 = f64::NAN;
        let mut g_6364: f64 = f64::NAN;
        let mut b_6365: f64 = f64::NAN;
        let mut F_6366: Ta<u8> = <Ta<u8>>::u();
        let mut T_6367: Ta<f32> = <Ta<f32>>::u();
        let mut E_6368: Ta<f32> = <Ta<f32>>::u();
        let mut o_6369: i64 = 0;
        let mut o2_6370: i64 = 0;
        let mut cv_6371: Ta<f64> = <Ta<f64>>::u();
        let mut cw_6372: Ta<f64> = <Ta<f64>>::u();
        let mut df_6373: Ta<f64> = <Ta<f64>>::u();
        let mut gw_6374: Ta<f64> = <Ta<f64>>::u();
        let mut gi_6375: Ta<f64> = <Ta<f64>>::u();
        let mut gh_6376: Ta<f64> = <Ta<f64>>::u();
        let mut h1_6377: Arr<f64> = <Arr<f64>>::u();
        let mut h2_6378: Arr<f64> = <Arr<f64>>::u();
        let mut h3_6379: Arr<f64> = <Arr<f64>>::u();
        let mut gc_6380: Arr<f64> = <Arr<f64>>::u();
        let mut w_6381: i64 = 0;
        let mut z_6382: f64 = f64::NAN;
        let mut cz_6383: f64 = f64::NAN;
        let mut dk_6384: f64 = f64::NAN;
        let mut gn_6385: f64 = f64::NAN;
        let mut rs_6386: f64 = f64::NAN;
        let mut icr_6387: f64 = f64::NAN;
        let mut ho_6388: f64 = f64::NAN;
        let mut hl_6389: f64 = f64::NAN;
        let mut da_6390: f64 = f64::NAN;
        let mut ga_6391: f64 = f64::NAN;
        let mut fan_6392: f64 = f64::NAN;
        let mut zn_6393: Ta<f32> = <Ta<f32>>::u();
        let mut dh_6394: Ta<f64> = <Ta<f64>>::u();
        let mut rag_6395: bool = false;
        let mut q_2_9152: f64 = f64::NAN;
        let mut q_3_9153: f64 = f64::NAN;
        let mut q_4_9154: f64 = f64::NAN;
        let mut q_5_9155: f64 = f64::NAN;
        let mut q_6_9156: f64 = f64::NAN;
        let mut q_8_9158: f64 = f64::NAN;
        let mut q_9_9159: f64 = f64::NAN;
        let mut n_2_9160: f64 = f64::NAN;
        let mut n_4_9162: f64 = f64::NAN;
        let mut n_5_9163: f64 = f64::NAN;
        let mut n_6_9164: f64 = f64::NAN;
        let mut a_2_9165: f64 = f64::NAN;
        let mut a_4_9167: f64 = f64::NAN;
        let mut a_5_9168: f64 = f64::NAN;
        let mut a_6_9169: f64 = f64::NAN;
        let mut a_7_9170: f64 = f64::NAN;
        let mut a_8_9171: f64 = f64::NAN;
        let mut w_3_9173: Arr<f64> = <Arr<f64>>::u();
        let mut w_4_9174: Arr<f64> = <Arr<f64>>::u();
        F_6366 = self.g_fb_5.clone();
        T_6367 = S_6347.du_.get();
        E_6368 = S_6347.n2_.get();
        o_6369 = (i32f((S_6347.d[5].get() * 1.7)) | i32i(0));
        o2_6370 = (i32f((S_6347.d[5].get() * 1.9)) | i32i(0));
        cv_6371 = S_6347.cv_.get();
        cw_6372 = S_6347.cw_.get();
        df_6373 = S_6347.df_.get();
        gw_6374 = S_6347.gw_.get();
        gi_6375 = S_6347.gi_.get();
        gh_6376 = S_6347.gh_.get();
        h1_6377 = c_6350.d1_.get();
        h2_6378 = c_6350.d2_.get();
        h3_6379 = c_6350.d3_.get();
        gc_6380 = c_6350.g_.get();
        cz_6383 = c_6350.cz_.get();
        dk_6384 = c_6350.dk_.get();
        gn_6385 = c_6350.gn_.get();
        rs_6386 = c_6350.rs_.get();
        icr_6387 = (1.0 / c_6350.cr_.get());
        ho_6388 = c_6350.ho_.get();
        hl_6389 = c_6350.hl_.get();
        da_6390 = (c_6350.da_.get() * cz_6383);
        ga_6391 = (c_6350.ga_.get() * cz_6383);
        fan_6392 = self.f_clamp_2_0((rs_6386 - 1.3), 0, 1);
        zn_6393 = S_6347.zn_.get();
        dh_6394 = S_6347.dh_.get();
        rag_6395 = (S_6347.w_.r().get(8) > 0.01);
        y_6353 = 0;;
        'l1: while (y_6353 <= 37) {
            x_6352 = (44 - 18);;
            'l2: while (x_6352 < 128) {
                dx_6355 = (x_6352 - 44);;
                dy_6356 = (y_6353 - 25);;
                u_6357 = (((dx_6355 as f64) * cs_6348) - ((dy_6356 as f64) * sn_6349));;
                v_6358 = (((dx_6355 as f64) * sn_6349) + ((dy_6356 as f64) * cs_6348));;
                p_6354 = (((y_6353 * 128) + x_6352) * 3);;
                r_6363 = (F_6366.geti(p_6354) as f64);;
                g_6364 = (F_6366.geti((p_6354 + 1)) as f64);;
                b_6365 = (F_6366.geti((p_6354 + 2)) as f64);;
                z_6382 = zn_6393.get(((y_6353 * 128) + x_6352));;
                if (u_6357 > 0.0) {
                    i_6359 = (i32f(u_6357) | i32i(0));;
                    q_6360 = ((v_6358 - cv_6371.get(i_6359)) / cw_6372.get(i_6359));;
                    if ((q_6360 > (-1.1)) && (q_6360 < 1.1)) {
                        n_6362 = T_6367.get((i32i(i32i((i32f((((q_6360 * 17.0) + 32.0) + (u_6357 * 0.05))) & i32i(63))) << (8 & 31)) + (i32f(((u_6357 * 1.7) - (o_6369 as f64))) & i32i(255))));;
                        if (gn_6385 > 0.01) {
                            n_6362 = (n_6362 + ((E_6368.get((i32i(i32i((i32f(((q_6360 * 26.0) + 32.0)) & i32i(63))) << (8 & 31)) + (i32f(((u_6357 * 1.9) - (o2_6370 as f64))) & i32i(255)))) - n_6362) * gn_6385));;
                        }
                        n_2_9160 = (0.5 + ((n_6362 - 0.5) * dk_6384));;
                        a_6361 = ((((1.0 - ((q_6360 * q_6360) * 0.83)) * (if (q_6360 < 0.0) { 1.0 } else { (1.0 - (q_6360 * 0.45)) })) * df_6373.get(i_6359)) * (0.44 + (1.0 * n_2_9160)));;
                        if rag_6395 {
                            w_6381 = (i32f(((u_6357 + (q_6360 * 9.0)) + ((T_6367.get((i32i(i32i((i32f(((q_6360 * 40.0) + 32.0)) & i32i(63))) << (8 & 31)) + (i32f(((u_6357 * 1.2) - (S_6347.d[5].get() * 1.2))) & i32i(255)))) - 0.5) * 34.0))) | i32i(0));;
                            a_6361 = (a_6361 * dh_6394.get((if (w_6381 < 0) { 0 } else { (if (w_6381 > 179) { 179 } else { w_6381 }) })));;
                        }
                        a_2_9165 = (((i32f((a_6361 * 9.0)) | i32i(0)) as f64) / 9.0);;
                        if (a_2_9165 > 0.0) {
                            w_3_9173 = (if (a_2_9165 > 0.62) { h1_6377.clone() } else { (if (a_2_9165 > 0.36) { h2_6378.clone() } else { h3_6379.clone() }) });;
                            a_2_9165 = (a_2_9165 * (da_6390 * z_6382));;
                            if (a_2_9165 > 0.95) {
                                a_2_9165 = 0.95;;
                            }
                            r_6363 = (r_6363 + ((w_3_9173.get(0) - r_6363) * a_2_9165));;
                            g_6364 = (g_6364 + ((w_3_9173.get(1) - g_6364) * a_2_9165));;
                            b_6365 = (b_6365 + ((w_3_9173.get(2) - b_6365) * a_2_9165));;
                        }
                    }
                    a_4_9167 = 0.0;;
                    q_2_9152 = ((v_6358 - gw_6374.get(i_6359)) / gh_6376.get(i_6359));;
                    if ((q_2_9152 > -1.0) && (q_2_9152 < 1.0)) {
                        a_4_9167 = (((1.0 - (q_2_9152 * q_2_9152)) * gi_6375.get(i_6359)) * 1.15);;
                    }
                    q_3_9153 = ((v_6358 + ((u_6357 * 0.075) * rs_6386)) - (gw_6374.get(i_6359) * 1.6));;
                    if ((q_3_9153 > (-0.8)) && (q_3_9153 < 0.8)) {
                        a_4_9167 = (a_4_9167 + ((gi_6375.get(((i_6359 + 40) % 180)) * 0.5) * (1.0 - (u_6357 * 0.007))));;
                    }
                    q_4_9154 = ((v_6358 + ((u_6357 * 0.14) * rs_6386)) - (gw_6374.get(i_6359) * 0.7));;
                    if ((q_4_9154 > (-0.7)) && (q_4_9154 < 0.7)) {
                        a_4_9167 = (a_4_9167 + ((gi_6375.get(((i_6359 + 90) % 180)) * 0.32) * (1.0 - (u_6357 * 0.009))));;
                    }
                    if (fan_6392 > 0.01) {
                        q_5_9155 = ((v_6358 - ((u_6357 * 0.11) * rs_6386)) - gw_6374.get(i_6359));;
                        if ((q_5_9155 > (-0.8)) && (q_5_9155 < 0.8)) {
                            a_4_9167 = (a_4_9167 + ((gi_6375.get(((i_6359 + 65) % 180)) * 0.55) * fan_6392));;
                        }
                        q_6_9156 = ((v_6358 - ((u_6357 * 0.2) * rs_6386)) - (gw_6374.get(i_6359) * 1.3));;
                        if ((q_6_9156 > (-0.8)) && (q_6_9156 < 0.8)) {
                            a_4_9167 = (a_4_9167 + ((gi_6375.get(((i_6359 + 120) % 180)) * 0.45) * fan_6392));;
                        }
                    }
                    if (a_4_9167 > 0.0) {
                        a_4_9167 = (a_4_9167 * (ga_6391 * z_6382));;
                        if (a_4_9167 > 0.95) {
                            a_4_9167 = 0.95;;
                        }
                        r_6363 = (r_6363 + ((gc_6380.get(0) - r_6363) * a_4_9167));;
                        g_6364 = (g_6364 + ((gc_6380.get(1) - g_6364) * a_4_9167));;
                        b_6365 = (b_6365 + ((gc_6380.get(2) - b_6365) * a_4_9167));;
                    }
                }
                q_8_9158 = (if (u_6357 > 0.0) { (u_6357 * 0.62) } else { u_6357 });;
                q_9_9159 = (m::sqrt(((q_8_9158 * q_8_9158) + (v_6358 * v_6358))) * icr_6387);;
                if ((q_9_9159 < 13.0) || (((((hl_6389 > 0.02) && (u_6357 < 16.0)) && (u_6357 > -16.0)) && (v_6358 < 16.0)) && (v_6358 > -16.0))) {
                    a_5_9168 = (if (q_9_9159 < 12.5) { (1.0 - (q_9_9159 / 12.5)) } else { 0.0 });;
                    n_4_9162 = (if (q_9_9159 > 3.0) { (0.5 + (0.5 * m::sin(((q_9_9159 * 1.25) - (t_6351 * 2.1))))) } else { 0.0 });;
                    a_6_9169 = (((a_5_9168 * a_5_9168) * 0.9) + (if (u_6357 < 3.0) { ((((n_4_9162 * a_5_9168) * 0.34) * ho_6388) * (1.0 - (if (u_6357 > 0.0) { (u_6357 / 3.0) } else { 0.0 }))) } else { 0.0 }));;
                    if (hl_6389 > 0.02) {
                        n_5_9163 = m::sqrt(((u_6357 * u_6357) + (v_6358 * v_6358)));;
                        n_6_9164 = (1.0 - (m::abs((n_5_9163 - 14.2)) / 1.3));;
                        if (n_6_9164 > 0.0) {
                            a_6_9169 = (a_6_9169 + ((n_6_9164 * 0.5) * hl_6389));;
                        }
                    }
                    a_6_9169 = (a_6_9169 * cz_6383);;
                    if (a_6_9169 > 1.0) {
                        a_6_9169 = 1.0;;
                    }
                    w_4_9174 = c_6350.h_.get();;
                    r_6363 = (r_6363 + ((w_4_9174.get(0) - r_6363) * a_6_9169));;
                    g_6364 = (g_6364 + ((w_4_9174.get(1) - g_6364) * a_6_9169));;
                    b_6365 = (b_6365 + ((w_4_9174.get(2) - b_6365) * a_6_9169));;
                    if (q_9_9159 < 4.6) {
                        a_7_9170 = (1.35 - (q_9_9159 / 3.4));;
                        a_8_9171 = (if (a_7_9170 > 1.0) { 1.0 } else { (if (a_7_9170 < 0.0) { 0.0 } else { a_7_9170 }) });;
                        a_8_9171 = (a_8_9171 * cz_6383);;
                        r_6363 = (r_6363 + ((255.0 - r_6363) * a_8_9171));;
                        g_6364 = (g_6364 + ((255.0 - g_6364) * a_8_9171));;
                        b_6365 = (b_6365 + ((250.0 - b_6365) * a_8_9171));;
                    }
                }
                F_6366.set(p_6354, r_6363);;
                F_6366.set((p_6354 + 1), g_6364);;
                F_6366.set((p_6354 + 2), b_6365);;
                x_6352 = x_6352 + 1;
            }
            y_6353 = y_6353 + 1;
        }
    }

    fn f_s01_907_4(&self, x_6211: f64, a_6212: f64, b_6213: i64) -> f64 {
        let mut x_2_9072: f64 = f64::NAN;
        let mut x_3_9073: f64 = f64::NAN;
        x_2_9072 = ((x_6211 - a_6212) / ((b_6213 as f64) - a_6212));;
        x_3_9073 = (if (x_2_9072 < 0.0) { 0.0 } else { (if (x_2_9072 > 1.0) { 1.0 } else { x_2_9072 }) });;
        return ((x_3_9073 * x_3_9073) * (3.0 - (2.0 * x_3_9073)));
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

    fn f_shower_940(&self, e_6631: f64, a_6632: f64) {
        let mut i_6633: i64 = 0;
        let mut p_6634: f64 = f64::NAN;
        let mut x_6635: f64 = f64::NAN;
        let mut y_6636: f64 = f64::NAN;
        let mut j_6637: i64 = 0;
        let mut u_6638: f64 = f64::NAN;
        let mut dx_6639: f64 = f64::NAN;
        let mut dy_6640: f64 = f64::NAN;
        let mut Y_6641: f64 = f64::NAN;
        i_6633 = 0;;
        'l1: while (i_6633 < 9) {
            'c1: {
                u_6638 = (((e_6631 - 0.4) - ((i_6633 as f64) * 0.75)) / 1.3);;
                if ((u_6638 < 0.0) || (u_6638 > 1.35)) {
                    break 'c1;
                }
                x_6635 = (60.0 + (self.f_hsh_84_1(((i_6633 as f64) * 3.1)) * 40.0));;
                y_6636 = (4.0 + (self.f_hsh_84_1(((i_6633 as f64) * 5.3)) * 10.0));;
                dx_6639 = (if ((i_6633 % 3) == 0) { -24.0 } else { (16.0 + (self.f_hsh_84_0(i_6633) * 16.0)) });;
                dy_6640 = (18.0 + (self.f_hsh_84_1(((i_6633 as f64) * 2.7)) * 12.0));;
                j_6637 = 0;;
                'l2: while (j_6637 < 12) {
                    'c2: {
                        p_6634 = (u_6638 - ((j_6637 as f64) * 0.028));;
                        if ((p_6634 < 0.0) || (p_6634 > 1.0)) {
                            break 'c2;
                        }
                        Y_6641 = (y_6636 + (dy_6640 * p_6634));
                        if (Y_6641 < 37.0) {
                            self.f_px_20_0((x_6635 + (dx_6639 * p_6634)), Y_6641, &(if (j_6637 < 2) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![191.0, 234.0, 255.0]) }), (a_6632 * (1.0 - ((j_6637 as f64) / 12.0))));
                        }
                    }
                    j_6637 = j_6637 + 1;
                }
            }
            i_6633 = i_6633 + 1;
        }
    }

    fn f_px_20_2(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6787: i64 = 0;
        let mut y_2_6788: i64 = 0;
        let mut c_2_6789: Arr<f64> = <Arr<f64>>::u();
        x_2_6787 = x_367;;
        y_2_6788 = y_368;;
        if (((((x_2_6787 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6787 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6788 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6788 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6789 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6788 * 128) + x_2_6787) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_6789.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6789.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6789.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6789.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6789.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6789.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_moon_925(&self, x_6439: i64, y_6440: i64, c1_6441: &Arr<f64>, c2_6442: &Arr<f64>) {
        let mut j_6443: i64 = 0;
        let mut i_6444: i64 = 0;
        let mut d_6445: i64 = 0;
        let mut d_2_9198: f64 = f64::NAN;
        j_6443 = (-4);
        'l1: while (j_6443 <= 4) {
            i_6444 = (-4);
            'l2: while (i_6444 <= 4) {
                'c2: {
                    d_6445 = ((i_6444 * i_6444) + (j_6443 * j_6443));
                    if (((d_6445 as f64) > 14.5) || ((y_6440 + j_6443) > 37)) {
                        break 'c2;
                    }
                    d_2_9198 = (((j_6443 as f64) * 0.55) - ((i_6444 as f64) * 0.84));;
                    self.f_px_20_2((x_6439 + i_6444), (y_6440 + j_6443), &(if (d_2_9198 > 1.7) { c1_6441.clone() } else { (if (d_2_9198 > 0.5) { self.f_mix_4(&c2_6442, &c1_6441, 0.45) } else { (if (d_2_9198 < (-1.9)) { self.f_mix_4(&c2_6442, &Arr::of(vec![0.0, 0.0, 0.0]), 0.12) } else { c2_6442.clone() }) }) }), 1);
                }
                i_6444 = i_6444 + 1;
            }
            j_6443 = j_6443 + 1;
        }
    }

    fn f_cloudPx_924(&self, q_6431: &R<S16>, x0_6432: f64, y0_6433: i64, c_6434: &Arr<Arr<f64>>) {
        let mut x_6435: i64 = 0;
        let mut y_6436: i64 = 0;
        let mut v_6437: i64 = 0;
        let mut m_6438: Ta<u8> = <Ta<u8>>::u();
        let mut x0_2_9194: i64 = 0;
        m_6438 = q_6431.m_.get();
        x0_2_9194 = i64f(m::round(x0_6432));;
        y_6436 = 0;;
        'l1: while ((y_6436 as f64) < q_6431.h_.get()) {
            x_6435 = 0;;
            'l2: while ((x_6435 as f64) < q_6431.w_.get()) {
                v_6437 = m_6438.getif((((y_6436 as f64) * q_6431.w_.get()) + (x_6435 as f64)));;
                if (v_6437 != 0) {
                    self.f_px_20_2((x_6435 + x0_2_9194), (y_6436 + y0_6433), &c_6434.get(v_6437), 1);
                }
                x_6435 = x_6435 + 1;
            }
            y_6436 = y_6436 + 1;
        }
    }

    fn f_M3_944(&self, a_6717: &Arr<f64>, b_6718: &Arr<f64>, c_6719: &Arr<f64>, U_6664: f64, N_6665: f64) -> Arr<f64> {
        return self.f_mix_4(&self.f_mix_4(&a_6717, &b_6718, U_6664), &c_6719, N_6665);
    }

    fn f_landPx_926(&self, S_6446: &R<S4>, ed_6447: f64, crack_6448: f64, fall_6449: f64) {
        let mut x_6450: i64 = 0;
        let mut y_6451: i64 = 0;
        let mut i_6452: i64 = 0;
        let mut m_6453: i64 = 0;
        let mut q_6454: Arr<f64> = <Arr<f64>>::u();
        let mut F_6455: Ta<u8> = <Ta<u8>>::u();
        let mut L_6456: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut ie_6457: Ta<i16> = <Ta<i16>>::u();
        let mut cap_6458: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6459: f64 = f64::NAN;
        let mut y_2_9200: i64 = 0;
        let mut x_3_9202: i64 = 0;
        let mut m_3_9204: i64 = 0;
        let mut q_3_9206: i64 = 0;
        F_6455 = self.g_fb_5.clone();
        L_6456 = S_6446.lc_.get();
        ie_6457 = S_6446.ie_.get();
        cap_6458 = S_6446.capn_.get();
        sn_6459 = S_6446.d[16].get();
        y_6451 = 12;;
        'l1: while (y_6451 <= 44) {
            x_6450 = 0;;
            'l2: while (x_6450 < 128) {
                'c2: {
                    m_6453 = S_6446.ld_.r().geti(((y_6451 * 128) + x_6450));;
                    if !(m_6453 != 0) {
                        break 'c2;
                    }
                    if (m_6453 > 5) {
                        if ((x_6450 as f64) < ((ie_6457.geti(y_6451) as f64) + ed_6447)) {
                            if ((y_6451 < 34) || (y_6451 > 37)) {
                                break 'c2;
                            }
                            m_6453 = (if (y_6451 == 34) { 2 } else { 1 });;
                        } else {
                            if ((ed_6447 > 0.5) && ((x_6450 as f64) < (((ie_6457.geti(y_6451) as f64) + ed_6447) + 1.5))) {
                                m_6453 = 8;;
                            }
                        }
                        if ((((m_6453 > 5) && (crack_6448 > 0.0)) && (x_6450 == ((ie_6457.geti(y_6451) + 6) + (i32i((i32i(y_6451) >> (2 & 31))) & i32i(1))))) && ((y_6451 as f64) < (19.0 + (crack_6448 * 26.0)))) {
                            m_6453 = 10;;
                        }
                    }
                    q_6454 = L_6456.get(m_6453);;
                    if ((m_6453 == 4) && (((sn_6459 > 0.3) && (S_6446.ld_.r().geti((((y_6451 - 1) * 128) + x_6450)) == 5)) || (((sn_6459 > 0.6) && ((i32i(x_6450) & i32i(3)) < 2)) && (S_6446.ld_.r().geti((((y_6451 - 2) * 128) + x_6450)) == 5)))) {
                        q_6454 = cap_6458.clone();;
                    }
                    if (((m_6453 == 3) && (sn_6459 > 0.5)) && (S_6446.ld_.r().geti((((y_6451 - 1) * 128) + x_6450)) < 3)) {
                        q_6454 = cap_6458.clone();;
                    }
                    if ((m_6453 == 5) && (sn_6459 > 0.02)) {
                        q_6454 = self.f_mix_4(&q_6454, &cap_6458, sn_6459);;
                    }
                    if (((m_6453 == 1) && (sn_6459 > 0.5)) && (S_6446.ld_.r().geti((((y_6451 - 1) * 128) + x_6450)) == 0)) {
                        q_6454 = cap_6458.clone();;
                    }
                    i_6452 = (((y_6451 * 128) + x_6450) * 3);;
                    F_6455.set(i_6452, q_6454.get(0));;
                    F_6455.set((i_6452 + 1), q_6454.get(1));;
                    F_6455.set((i_6452 + 2), q_6454.get(2));;
                }
                x_6450 = x_6450 + 1;
            }
            y_6451 = y_6451 + 1;
        }
        if (fall_6449 > 0.0) {
            y_2_9200 = 19;;
            'l3: while (y_2_9200 <= 44) {
                m_3_9204 = (i32f(((y_2_9200 as f64) + fall_6449)) | i32i(0));;
                if (m_3_9204 > 44) {
                    break 'l3;
                }
                x_3_9202 = ie_6457.geti(y_2_9200);;
                'l4: while (x_3_9202 < (ie_6457.geti(y_2_9200) + 6)) {
                    q_3_9206 = S_6446.ld_.r().geti(((y_2_9200 * 128) + x_3_9202));;
                    if (q_3_9206 > 5) {
                        self.f_px_20_2((x_3_9202 - (i32f((fall_6449 * 0.12)) | i32i(0))), m_3_9204, &L_6456.get(q_3_9206), 1);
                    }
                    x_3_9202 = x_3_9202 + 1;
                }
                y_2_9200 = y_2_9200 + 1;
            }
        }
    }

    fn f_px_20_3(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6787: i64 = 0;
        let mut y_2_6788: i64 = 0;
        let mut c_2_6789: Arr<f64> = <Arr<f64>>::u();
        x_2_6787 = i64f(m::floor(x_367));;
        y_2_6788 = y_368;;
        if (((((x_2_6787 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6787 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6788 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6788 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6789 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6788 * 128) + x_2_6787) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6789.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6789.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6789.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6789.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6789.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6789.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_hl_24_0(&self, x_388: f64, y_389: i64, w_390: i64, c_391: &Arr<f64>, a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_3((x_388 + (i_393 as f64)), y_389, &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_falls_936(&self, S_6602: &R<S4>, v_6603: f64, melt_6604: f64, c_6605: &R<S10>, t_6606: f64) {
        let mut i_6607: i64 = 0;
        let mut y_6608: f64 = f64::NAN;
        let mut q_6609: [f64; 3] = <[f64; 3]>::u();
        let mut a_6610: f64 = f64::NAN;
        i_6607 = 0;;
        'l1: while (i_6607 < 7) {
            'c1: {
                q_6609 = self.g_FAL_6199.get(i_6607);;
                a_6610 = (if tr(q_6609[2]) { v_6603 } else { m::max(v_6603, melt_6604) });;
                if (a_6610 < 0.04) {
                    break 'c1;
                }
                y_6608 = q_6609[1];;
                'l2: while (y_6608 <= 44.0) {
                    'c2: {
                        if (((y_6608 - q_6609[1]) / (44.0 - q_6609[1])) > (a_6610 * 1.3)) {
                            break 'l2;
                        }
                        if (self.f_hsh_84_1(((((i32f((y_6608 - ((i32f((t_6606 * ((20 + i_6607) as f64))) | i32i(0)) as f64))) >> (1 & 31)) as f64) * 1.3) + ((i_6607 * 17) as f64))) < 0.36) {
                            break 'c2;
                        }
                        self.f_px_20_0(q_6609[0], y_6608, &(if (y_6608 < (q_6609[1] + 3.0)) { c_6605.wh_.get() } else { c_6605.rn_.get() }), 0.85);
                    }
                    y_6608 = y_6608 + 1.0;
                }
                if (a_6610 > 0.7) {
                    self.f_hl_24_0(((q_6609[0] - 1.0) - ((i32f(((t_6606 * 3.0) + (i_6607 as f64))) & i32i(1)) as f64)), (44 + 1), 4, &c_6605.wh_.get(), 0.7);
                }
            }
            i_6607 = i_6607 + 1;
        }
    }

    fn f_px_20_4(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6787: i64 = 0;
        let mut y_2_6788: i64 = 0;
        let mut c_2_6789: Arr<f64> = <Arr<f64>>::u();
        x_2_6787 = x_367;;
        y_2_6788 = i64f(m::floor(y_368));;
        if (((((x_2_6787 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6787 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6788 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6788 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6789 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6788 * 128) + x_2_6787) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_6789.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6789.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6789.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6789.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6789.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6789.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_icicles_937(&self, S_6611: &R<S4>, a_6612: f64, c_6613: &R<S10>, t_6614: f64) {
        let mut x_6615: i64 = 0;
        let mut L_6616: f64 = f64::NAN;
        let mut e_6617: i64 = 0;
        let mut j_6618: i64 = 0;
        let mut e_2_9305: f64 = f64::NAN;
        x_6615 = 100;;
        'l1: while (x_6615 < 127) {
            e_6617 = (23 + ((x_6615 * 5) % 7));;
            L_6616 = (a_6612 * ((2 + ((x_6615 * 7) % 5)) as f64));;
            j_6618 = 0;
            'l2: while ((j_6618 as f64) < L_6616) {
                if (S_6611.ld_.r().geti((((e_6617 + j_6618) * 128) + x_6615)) != 0) {
                    self.f_px_20_2(x_6615, (e_6617 + j_6618), &(if (j_6618 < 2) { c_6613.wh_.get() } else { c_6613.hs_.get() }), 1);
                }
                j_6618 = j_6618 + 1;
            }
            if ((a_6612 > 0.7) && ((x_6615 % 6) == 0)) {
                e_2_9305 = (((t_6614 * 0.6) + ((x_6615 as f64) * 0.37)) % 1.6);;
                if (e_2_9305 < 1.0) {
                    self.f_px_20_4(x_6615, (30.0 + ((e_2_9305 * e_2_9305) * 14.0)), &c_6613.wh_.get(), 1);
                }
            }
            x_6615 = (x_6615 + 2);;
        }
    }

    fn f_lakePx_927(&self, S_6460: &R<S4>, c_6461: &R<S11>) {
        let mut x_6462: i64 = 0;
        let mut y_6463: i64 = 0;
        let mut n_6464: f64 = f64::NAN;
        let mut d_6465: i64 = 0;
        let mut p_6466: i64 = 0;
        let mut s_6467: i64 = 0;
        let mut sx_6468: i64 = 0;
        let mut sy_6469: i64 = 0;
        let mut r_6470: f64 = f64::NAN;
        let mut g_6471: f64 = f64::NAN;
        let mut b_6472: f64 = f64::NAN;
        let mut F_6473: Ta<u8> = <Ta<u8>>::u();
        let mut B_6474: Ta<u8> = <Ta<u8>>::u();
        let mut A_6475: Ta<f32> = <Ta<f32>>::u();
        let mut E_6476: Ta<f32> = <Ta<f32>>::u();
        let mut mb_6477: i64 = 0;
        let mut o1_6478: i64 = 0;
        let mut o2_6479: i64 = 0;
        let mut am_6480: f64 = f64::NAN;
        let mut wt_6481: Arr<f64> = <Arr<f64>>::u();
        let mut tk_6482: f64 = f64::NAN;
        let mut a_6483: f64 = f64::NAN;
        let mut R_6484: f64 = f64::NAN;
        let mut hx_6485: f64 = f64::NAN;
        let mut fz_6486: f64 = f64::NAN;
        let mut sl_6487: f64 = f64::NAN;
        let mut sn_6488: f64 = f64::NAN;
        let mut i1_6489: Arr<f64> = <Arr<f64>>::u();
        let mut i2_6490: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6491: Ta<f64> = <Ta<f64>>::u();
        let mut bk_6492: Ta<f32> = <Ta<f32>>::u();
        let mut q_6493: f64 = f64::NAN;
        let mut e_6494: f64 = f64::NAN;
        let mut dc_6495: Arr<f64> = <Arr<f64>>::u();
        let mut wc_6496: Arr<f64> = <Arr<f64>>::u();
        let mut cg_6497: Arr<f64> = <Arr<f64>>::u();
        let mut yy_6498: f64 = f64::NAN;
        let mut m_6499: i64 = 0;
        let mut ed_6500: f64 = f64::NAN;
        let mut sol_6501: f64 = f64::NAN;
        let mut tk0_6502: f64 = f64::NAN;
        let mut m_3_9215: i64 = 0;
        let mut e_2_9219: f64 = f64::NAN;
        let mut q_3_9222: f64 = f64::NAN;
        let mut q_4_9223: i64 = 0;
        let mut q_5_9224: f64 = f64::NAN;
        let mut q_6_9225: f64 = f64::NAN;
        let mut q_7_9226: f64 = f64::NAN;
        let mut q_8_9227: f64 = f64::NAN;
        let mut q_9_9228: f64 = f64::NAN;
        let mut a_2_9236: f64 = f64::NAN;
        let mut a_3_9237: f64 = f64::NAN;
        let mut a_4_9238: f64 = f64::NAN;
        let mut a_5_9239: f64 = f64::NAN;
        let mut a_6_9240: f64 = f64::NAN;
        let mut a_7_9241: f64 = f64::NAN;
        let mut a_8_9242: f64 = f64::NAN;
        let mut a_9_9243: f64 = f64::NAN;
        let mut a_10_9244: f64 = f64::NAN;
        let mut a_11_9245: f64 = f64::NAN;
        F_6473 = self.g_fb_5.clone();
        B_6474 = S_6460.bg_.get();
        A_6475 = S_6460.nz_.get();
        E_6476 = S_6460.n2_.get();
        o1_6478 = (i32f(S_6460.d[6].get()) | i32i(0));
        o2_6479 = (i32f((S_6460.d[6].get() * 0.7)) | i32i(0));
        am_6480 = c_6461.amp_.get();
        wt_6481 = c_6461.wt_.get();
        R_6484 = c_6461.ring_.get();
        fz_6486 = c_6461.frz_.get();
        sl_6487 = c_6461.slu_.get();
        sn_6488 = c_6461.snow_.get();
        i1_6489 = c_6461.i1_.get();
        i2_6490 = c_6461.i2_.get();
        sh_6491 = S_6460.shd_.get();
        bk_6492 = S_6460.bk_.get();
        dc_6495 = c_6461.deep_.get();
        wc_6496 = c_6461.wc_.get();
        cg_6497 = c_6461.cg_.get();
        ed_6500 = S_6460.d[13].get();
        y_6463 = (37 + 1);;
        'l1: while (y_6463 < 64) {
            d_6465 = (y_6463 - 37);;
            tk0_6502 = (0.14 + ((d_6465 as f64) * 0.011));;
            hx_6485 = (3.0 + ((d_6465 as f64) * 0.3));;
            yy_6498 = (((y_6463 - 44) as f64) * 4.2);;
            yy_6498 = (yy_6498 * yy_6498);;
            x_6462 = 0;;
            'l2: while (x_6462 < 128) {
                'c2: {
                    mb_6477 = S_6460.mb_.r().geti(x_6462);;
                    if (y_6463 <= mb_6477) {
                        m_6499 = S_6460.ld_.r().geti(((y_6463 * 128) + x_6462));;
                        if ((m_6499 != 0) && ((m_6499 < 6) || ((x_6462 as f64) >= ((S_6460.ie_.r().geti(y_6463) as f64) + ed_6500)))) {
                            break 'c2;
                        }
                    }
                    if ((y_6463 as f64) >= bk_6492.get(x_6462)) {
                        break 'l2;
                    }
                    p_6466 = (((y_6463 * 128) + x_6462) * 3);;
                    sol_6501 = 0.0;;
                    n_6464 = (((A_6475.get((i32i(i32i((i32i((y_6463 * 6)) & i32i(63))) << (8 & 31)) + (i32i(((x_6462 * 2) + o1_6478)) & i32i(255)))) * 0.5) + (E_6476.get((i32i(i32i((i32i(((y_6463 * 5) + 11)) & i32i(63))) << (8 & 31)) + (i32i((x_6462 - o2_6479)) & i32i(255)))) * 0.5)) - 0.5);;
                    e_6494 = 0.0;;
                    if (R_6484 > 0.0) {
                        q_6493 = (m::sqrt(((((x_6462 - 101) * (x_6462 - 101)) as f64) + yy_6498)) - R_6484);;
                        if ((q_6493 > -13.0) && (q_6493 < 2.0)) {
                            e_6494 = ((m::sin((q_6493 * 1.15)) * (if (q_6493 > -5.0) { 1.0 } else { 0.55 })) * c_6461.ra_.get());;
                        }
                    }
                    sx_6468 = (i32f(((x_6462 as f64) + (((n_6464 * am_6480) * 14.0) + (e_6494 * 2.5)))) | i32i(0));;
                    q_3_9222 = (((n_6464 * am_6480) * (5.0 + ((d_6465 as f64) * 0.5))) + (e_6494 * 4.0));;
                    if (sx_6468 < 0) {
                        sx_6468 = 0;;
                    }
                    if (sx_6468 > 127) {
                        sx_6468 = 127;;
                    }
                    sy_6469 = (i32f(((((2 * mb_6477) - y_6463) as f64) + q_3_9222)) | i32i(0));;
                    if ((mb_6477 > 37) && (((((y_6463 <= mb_6477) || (sy_6469 < 12)) || ({ let a_ = S_6460.ld_.r().geti((((if (sy_6469 > mb_6477) { mb_6477 } else { sy_6469 }) * 128) + sx_6468)); m_3_9215 = a_; a_ } == 0)) || (m_3_9215 < 3)) || ((m_3_9215 > 5) && ((sx_6468 as f64) < ((S_6460.ie_.r().geti((if (sy_6469 > mb_6477) { mb_6477 } else { sy_6469 })) as f64) + ed_6500))))) {
                        sy_6469 = (i32f(((((2 * 37) - y_6463) as f64) + q_3_9222)) | i32i(0));;
                        mb_6477 = 37;;
                    } else {
                        if (mb_6477 > 37) {
                            sol_6501 = 0.26;;
                        }
                    }
                    if (sy_6469 < 0) {
                        sy_6469 = 0;;
                    }
                    if (sy_6469 > mb_6477) {
                        sy_6469 = mb_6477;;
                    }
                    s_6467 = (((sy_6469 * 128) + sx_6468) * 3);;
                    tk_6482 = (tk0_6502 + sol_6501);;
                    r_6470 = (B_6474.geti(s_6467) as f64);;
                    g_6471 = (B_6474.geti((s_6467 + 1)) as f64);;
                    b_6472 = (B_6474.geti((s_6467 + 2)) as f64);;
                    r_6470 = (r_6470 + ((wt_6481.get(0) - r_6470) * tk_6482));;
                    g_6471 = (g_6471 + ((wt_6481.get(1) - g_6471) * tk_6482));;
                    b_6472 = (b_6472 + ((wt_6481.get(2) - b_6472) * tk_6482));;
                    a_6483 = (n_6464 * am_6480);;
                    if (a_6483 > 0.1) {
                        a_2_9236 = m::min(0.5, ((a_6483 - 0.08) * 1.7));;
                        r_6470 = (r_6470 + ((wc_6496.get(0) - r_6470) * a_2_9236));;
                        g_6471 = (g_6471 + ((wc_6496.get(1) - g_6471) * a_2_9236));;
                        b_6472 = (b_6472 + ((wc_6496.get(2) - b_6472) * a_2_9236));;
                    } else {
                        if (a_6483 < (-0.08)) {
                            a_3_9237 = m::min(0.5, ((-(a_6483 + 0.06)) * 1.7));;
                            r_6470 = (r_6470 + ((dc_6495.get(0) - r_6470) * a_3_9237));;
                            g_6471 = (g_6471 + ((dc_6495.get(1) - g_6471) * a_3_9237));;
                            b_6472 = (b_6472 + ((dc_6495.get(2) - b_6472) * a_3_9237));;
                        }
                    }
                    if (((y_6463 == (S_6460.mb_.r().geti(x_6462) + 1)) && (mb_6477 > 37)) && (fz_6486 < 0.5)) {
                        a_4_9238 = (0.3 + (0.25 * m::sin((((x_6462 as f64) * 0.9) + (S_6460.d[3].get() * 1.3)))));;
                        r_6470 = (r_6470 + ((wc_6496.get(0) - r_6470) * a_4_9238));;
                        g_6471 = (g_6471 + ((wc_6496.get(1) - g_6471) * a_4_9238));;
                        b_6472 = (b_6472 + ((wc_6496.get(2) - b_6472) * a_4_9238));;
                    }
                    if (e_6494 > 0.3) {
                        a_5_9239 = ((e_6494 - 0.3) * 0.75);;
                        r_6470 = (r_6470 + ((wc_6496.get(0) - r_6470) * a_5_9239));;
                        g_6471 = (g_6471 + ((wc_6496.get(1) - g_6471) * a_5_9239));;
                        b_6472 = (b_6472 + ((wc_6496.get(2) - b_6472) * a_5_9239));;
                    }
                    q_4_9223 = (x_6462 - 44);;
                    if (q_4_9223 < 0) {
                        q_4_9223 = (-q_4_9223);;
                    }
                    if (((q_4_9223 as f64) < hx_6485) && (n_6464 > (0.02 - (0.1 * (1.0 - ((q_4_9223 as f64) / hx_6485)))))) {
                        a_6_9240 = (((1.0 - ((q_4_9223 as f64) / hx_6485)) * c_6461.gl_.get()) * (1.0 - (0.5 * self.f_s01_907_0(y_6463, 50, 58))));;
                        r_6470 = (r_6470 + ((cg_6497.get(0) - r_6470) * a_6_9240));;
                        g_6471 = (g_6471 + ((cg_6497.get(1) - g_6471) * a_6_9240));;
                        b_6472 = (b_6472 + ((cg_6497.get(2) - b_6472) * a_6_9240));;
                    }
                    if (c_6461.sg_.get() > 0.02) {
                        q_5_9224 = m::abs(((x_6462 as f64) - c_6461.sx_.get()));;
                        if ((q_5_9224 < (4.0 + ((d_6465 as f64) * 0.16))) && (n_6464 > (-0.02))) {
                            a_7_9241 = (((1.0 - (q_5_9224 / (4.0 + ((d_6465 as f64) * 0.16)))) * c_6461.sg_.get()) * (if (y_6463 > 53) { 0.55 } else { 1.0 }));;
                            r_6470 = (r_6470 + ((255.0 - r_6470) * a_7_9241));;
                            g_6471 = (g_6471 + ((214.0 - g_6471) * a_7_9241));;
                            b_6472 = (b_6472 + ((130.0 - b_6472) * a_7_9241));;
                        }
                    }
                    if (sh_6491.get(x_6462) > 0.02) {
                        a_8_9242 = (0.42 * sh_6491.get(x_6462));;
                        r_6470 = (r_6470 + ((dc_6495.get(0) - r_6470) * a_8_9242));;
                        g_6471 = (g_6471 + ((dc_6495.get(1) - g_6471) * a_8_9242));;
                        b_6472 = (b_6472 + ((dc_6495.get(2) - b_6472) * a_8_9242));;
                    }
                    if ((fz_6486 > 0.02) || (sl_6487 > 0.02)) {
                        q_6_9225 = E_6476.get((i32i(i32i((i32i((y_6463 * 4)) & i32i(63))) << (8 & 31)) + (i32i(((x_6462 * 2) + 40)) & i32i(255))));;
                        if ((sl_6487 > 0.02) && (q_6_9225 < (sl_6487 * 0.47))) {
                            a_9_9243 = (if (q_6_9225 > ((sl_6487 * 0.47) - 0.05)) { 0.4 } else { 0.8 });;
                            r_6470 = (r_6470 + ((i2_6490.get(0) - r_6470) * a_9_9243));;
                            g_6471 = (g_6471 + ((i2_6490.get(1) - g_6471) * a_9_9243));;
                            b_6472 = (b_6472 + ((i2_6490.get(2) - b_6472) * a_9_9243));;
                        }
                        if ((fz_6486 > 0.02) && (q_6_9225 < (fz_6486 * 1.1))) {
                            r_6470 = (r_6470 + ((i2_6490.get(0) - r_6470) * 0.42));;
                            g_6471 = (g_6471 + ((i2_6490.get(1) - g_6471) * 0.42));;
                            b_6472 = (b_6472 + ((i2_6490.get(2) - b_6472) * 0.42));;
                            q_7_9226 = A_6475.get((i32i(i32i((i32i((y_6463 * 5)) & i32i(63))) << (8 & 31)) + (i32i((x_6462 + 90)) & i32i(255))));;
                            if (q_7_9226 < (sn_6488 * 0.62)) {
                                a_10_9244 = (if (q_7_9226 > ((sn_6488 * 0.62) - 0.07)) { 0.5 } else { 0.9 });;
                                r_6470 = (r_6470 + ((i1_6489.get(0) - r_6470) * a_10_9244));;
                                g_6471 = (g_6471 + ((i1_6489.get(1) - g_6471) * a_10_9244));;
                                b_6472 = (b_6472 + ((i1_6489.get(2) - b_6472) * a_10_9244));;
                            }
                            q_8_9227 = (((x_6462 - 44) as f64) / 17.0);;
                            e_2_9219 = (((y_6463 - 49) as f64) / 7.0);;
                            q_9_9228 = ((1.0 - (q_8_9227 * q_8_9227)) - (e_2_9219 * e_2_9219));;
                            if (q_9_9228 > 0.0) {
                                a_11_9245 = (((q_9_9228 * c_6461.gl_.get()) * 0.75) * fz_6486);;
                                r_6470 = (r_6470 + ((cg_6497.get(0) - r_6470) * a_11_9245));;
                                g_6471 = (g_6471 + ((cg_6497.get(1) - g_6471) * a_11_9245));;
                                b_6472 = (b_6472 + ((cg_6497.get(2) - b_6472) * a_11_9245));;
                            }
                        }
                    }
                    F_6473.set(p_6466, (if (r_6470 > 255.0) { 255.0 } else { r_6470 }));;
                    F_6473.set((p_6466 + 1), (if (g_6471 > 255.0) { 255.0 } else { g_6471 }));;
                    F_6473.set((p_6466 + 2), (if (b_6472 > 255.0) { 255.0 } else { b_6472 }));;
                }
                x_6462 = x_6462 + 1;
            }
            y_6463 = y_6463 + 1;
        }
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_crests_928(&self, S_6503: &R<S4>, a_6504: f64, c_6505: &Arr<f64>, c2_6506: &Arr<f64>, t_6507: f64) {
        let mut i_6508: i64 = 0;
        let mut x_6509: f64 = f64::NAN;
        let mut y_6510: i64 = 0;
        let mut L_6511: f64 = f64::NAN;
        let mut j_6512: i64 = 0;
        let mut p_6513: f64 = f64::NAN;
        let mut h_6514: f64 = f64::NAN;
        let mut X_6515: i64 = 0;
        let mut Y_6516: i64 = 0;
        let mut h_2_9250: f64 = f64::NAN;
        i_6508 = 0;;
        'l1: while (i_6508 < 13) {
            'c1: {
                y_6510 = (41 + ((i_6508 * 7) % 21));;
                p_6513 = ((t_6507 * (7.0 + ((y_6510 as f64) * 0.12))) + (self.f_hsh_84_1(((i_6508 as f64) * 3.3)) * 170.0));;
                x_6509 = ((p_6513 % 170.0) - 24.0);;
                h_6514 = m::sin((((((p_6513 % 170.0) / 170.0) * 3.141592653589793) * 5.0) + (i_6508 as f64)));;
                L_6511 = (((4.0 + (((y_6510 - 38) as f64) * 0.42)) * m::max(0.0, h_6514)) * a_6504);;
                if (L_6511 < 2.0) {
                    break 'c1;
                }
                j_6512 = 0;;
                'l2: while ((j_6512 as f64) < L_6511) {
                    'c2: {
                        X_6515 = i64f(m::round((x_6509 + (j_6512 as f64))));
                        Y_6516 = (y_6510 - (if ((j_6512 as f64) > (L_6511 * 0.55)) { 1 } else { 0 }));
                        if ((((X_6515 < 0) || (X_6515 > 127)) || (Y_6516 <= (S_6503.mb_.r().geti(X_6515) + 1))) || ((Y_6516 as f64) >= (S_6503.bk_.r().get(X_6515) - 1.0))) {
                            break 'c2;
                        }
                        h_2_9250 = (if ((X_6515 < 52) && (Y_6516 > 53)) { 0.4 } else { 1.0 });;
                        self.f_px_20_1(X_6515, Y_6516, &c_6505, ((if ((j_6512 as f64) > (L_6511 - 3.0)) { 1.0 } else { 0.75 }) * h_2_9250));
                        if (((j_6512 as f64) < (L_6511 * 0.7)) && ((j_6512 % 3) != 0)) {
                            self.f_px_20_1((X_6515 - 1), (Y_6516 + 1), &c2_6506, (0.6 * h_2_9250));
                        }
                    }
                    j_6512 = j_6512 + 1;
                }
            }
            i_6508 = i_6508 + 1;
        }
    }

    fn f_px_20_5(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6787: i64 = 0;
        let mut y_2_6788: i64 = 0;
        let mut c_2_6789: Arr<f64> = <Arr<f64>>::u();
        x_2_6787 = i64f(m::floor(x_367));;
        y_2_6788 = i64f(m::floor(y_368));;
        if (((((x_2_6787 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6787 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6788 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6788 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6789 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6788 * 128) + x_2_6787) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_6789.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6789.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6789.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6789.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6789.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6789.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_hl_24_1(&self, x_388: i64, y_389: i64, w_390: i64, c_391: &Arr<f64>, a_392: i64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_2((x_388 + i_393), y_389, &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_hl_24_2(&self, x_388: i64, y_389: i64, w_390: i64, c_391: &Arr<f64>, a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_1((x_388 + i_393), y_389, &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ringsPx_934(&self, S_6583: &R<S4>, dt_6584: f64, c_6585: &Arr<f64>, a0_6586: f64) {
        let mut i_6587: i64 = 0;
        let mut r_6588: f64 = f64::NAN;
        let mut a_6589: f64 = f64::NAN;
        let mut x_6590: i64 = 0;
        let mut y_6591: i64 = 0;
        let mut w_6592: i64 = 0;
        let mut X_6593: i64 = 0;
        i_6587 = 0;;
        'l1: while (i_6587 < 28) {
            'c1: {
                if (S_6583.ra_.r().get(i_6587) > 1.0) {
                    break 'c1;
                }
                { let t0 = S_6583.ra_.get(); let t1 = i_6587; let t2 = t0.get(t1); let t3 = (t2 + (dt_6584 * 1.25)); t0.set(t1, t3);  };
                r_6588 = (1.0 + (S_6583.ra_.r().get(i_6587) * (2.0 + ((S_6583.ry_.r().get(i_6587) - 37.0) * 0.2))));;
                a_6589 = ((1.0 - S_6583.ra_.r().get(i_6587)) * a0_6586);;
                if (a_6589 <= 0.0) {
                    break 'c1;
                }
                x_6590 = i64f(m::round(S_6583.rx_.r().get(i_6587)));;
                y_6591 = i64f(m::round(S_6583.ry_.r().get(i_6587)));;
                w_6592 = i64f(m::round(r_6588));;
                if ((x_6590 < 52) && (y_6591 > 53)) {
                    a_6589 = (a_6589 * 0.6);;
                }
                X_6593 = self.f_clamp_2_3(x_6590, 0, 127);
                if ((y_6591 as f64) >= (S_6583.bk_.r().get(X_6593) - 1.0)) {
                    break 'c1;
                }
                self.f_hl_24_2(((x_6590 - w_6592) + 1), (y_6591 + (if (r_6588 > 2.6) { 1 } else { 0 })), ((w_6592 * 2) - 1), &c_6585, a_6589);
                if (r_6588 > 2.6) {
                    self.f_hl_24_2(((x_6590 - w_6592) + 1), (y_6591 - 1), ((w_6592 * 2) - 1), &c_6585, (a_6589 * 0.7));
                }
                self.f_px_20_1((x_6590 - w_6592), y_6591, &c_6585, a_6589);
                self.f_px_20_1((x_6590 + w_6592), y_6591, &c_6585, a_6589);
            }
            i_6587 = i_6587 + 1;
        }
    }

    fn f_ringAt_933(&self, S_6579: &R<S4>, x_6580: f64, y_6581: f64) {
        let mut n_6582: f64 = f64::NAN;
        n_6582 = S_6579.d[8].get();
        S_6579.d[8].set(((n_6582 + 1.0) % 28.0));;
        S_6579.rx_.r().setf(n_6582, x_6580);;
        S_6579.ry_.r().setf(n_6582, y_6581);;
        S_6579.ra_.r().setif(n_6582, 0);;
    }

    fn f_mistPx_938(&self, T_6619: &Ta<f32>, col_6620: &Arr<f64>, al_6621: &Ta<f64>, off_6622: i64) {
        let mut x_6623: i64 = 0;
        let mut y_6624: i64 = 0;
        let mut i_6625: i64 = 0;
        let mut a_6626: f64 = f64::NAN;
        let mut n_6627: f64 = f64::NAN;
        let mut F_6628: Ta<u8> = <Ta<u8>>::u();
        F_6628 = self.g_fb_5.clone();
        y_6624 = 10;;
        'l1: while (y_6624 < 64) {
            'c1: {
                if (al_6621.get(y_6624) < 0.01) {
                    break 'c1;
                }
                x_6623 = 0;;
                'l2: while (x_6623 < 128) {
                    n_6627 = T_6619.get((i32i(i32i((i32i((y_6624 * 2)) & i32i(63))) << (8 & 31)) + (i32i((x_6623 + off_6622)) & i32i(255))));;
                    a_6626 = (al_6621.get(y_6624) * (if (n_6627 > 0.62) { 1.25 } else { (if (n_6627 > 0.5) { 1.0 } else { (if (n_6627 > 0.38) { 0.72 } else { 0.42 }) }) }));;
                    if (a_6626 > 0.96) {
                        a_6626 = 0.96;;
                    }
                    i_6625 = (((y_6624 * 128) + x_6623) * 3);;
                    { let t0 = i_6625; let t1 = F_6628.geti(t0); let t2 = ((t1 as f64) + ((col_6620.get(0) - (F_6628.geti(i_6625) as f64)) * a_6626)); F_6628.set(t0, t2);  };
                    { let t3 = (i_6625 + 1); let t4 = F_6628.geti(t3); let t5 = ((t4 as f64) + ((col_6620.get(1) - (F_6628.geti((i_6625 + 1)) as f64)) * a_6626)); F_6628.set(t3, t5);  };
                    { let t6 = (i_6625 + 2); let t7 = F_6628.geti(t6); let t8 = ((t7 as f64) + ((col_6620.get(2) - (F_6628.geti((i_6625 + 2)) as f64)) * a_6626)); F_6628.set(t6, t8);  };
                    x_6623 = x_6623 + 1;
                }
            }
            y_6624 = y_6624 + 1;
        }
    }

    fn f_slopePx_929(&self, S_6517: &R<S4>, c_6518: &R<S12>) {
        let mut x_6519: i64 = 0;
        let mut y_6520: i64 = 0;
        let mut q_6521: Arr<f64> = <Arr<f64>>::u();
        let mut i_6522: i64 = 0;
        let mut F_6523: Ta<u8> = <Ta<u8>>::u();
        let mut bk_6524: Ta<f32> = <Ta<f32>>::u();
        let mut sn_6525: f64 = f64::NAN;
        let mut sl_6526: f64 = f64::NAN;
        let mut ha_6527: f64 = f64::NAN;
        let mut a_6528: f64 = f64::NAN;
        let mut r_6529: f64 = f64::NAN;
        let mut g_6530: f64 = f64::NAN;
        let mut b_6531: f64 = f64::NAN;
        let mut k_6532: f64 = f64::NAN;
        let mut n_6533: f64 = f64::NAN;
        let mut i_2_9257: i64 = 0;
        let mut a_2_9265: f64 = f64::NAN;
        F_6523 = self.g_fb_5.clone();
        bk_6524 = S_6517.bk_.get();
        sn_6525 = S_6517.d[16].get();
        sl_6526 = S_6517.d[17].get();
        ha_6527 = S_6517.d[18].get();
        x_6519 = 58;;
        'l1: while (x_6519 < 128) {
            y_6520 = 44.max(i64f(m::ceil(bk_6524.get(x_6519))));;
            'l2: while (y_6520 < 64) {
                i_6522 = (((y_6520 - 44) * 128) + x_6519);;
                k_6532 = ((y_6520 as f64) - bk_6524.get(x_6519));;
                n_6533 = S_6517.bn_.r().get(i_6522);;
                q_6521 = (if (k_6532 < 1.2) { c_6518.rim_.get() } else { (if (S_6517.bt_.r().geti(i_6522) == 1) { c_6518.lt_.get() } else { (if (S_6517.bt_.r().geti(i_6522) == 2) { c_6518.dp_.get() } else { c_6518.gl_.get() }) }) });;
                if ((sn_6525 > 0.02) && (n_6533 < (sn_6525 * 1.15))) {
                    q_6521 = (if ((S_6517.bt_.r().geti(i_6522) == 2) && (k_6532 > 1.2)) { c_6518.w2_.get() } else { c_6518.w1_.get() });;
                } else {
                    if ((sl_6526 > 0.02) && (n_6533 < (sl_6526 * 0.55))) {
                        q_6521 = (if (n_6533 < (sl_6526 * 0.4)) { c_6518.s1_.get() } else { c_6518.s2_.get() });;
                    } else {
                        if ((ha_6527 > 0.02) && (n_6533 < (ha_6527 * 0.5))) {
                            q_6521 = (if ((((x_6519 * 7) + (y_6520 * 3)) % 5) < 3) { c_6518.w1_.get() } else { c_6518.w2_.get() });;
                        }
                    }
                }
                r_6529 = q_6521.get(0);;
                g_6530 = q_6521.get(1);;
                b_6531 = q_6521.get(2);;
                a_6528 = m::min(0.45, (k_6532 * 0.035));;
                r_6529 = (r_6529 + ((c_6518.gd_.r().get(0) - r_6529) * a_6528));;
                g_6530 = (g_6530 + ((c_6518.gd_.r().get(1) - g_6530) * a_6528));;
                b_6531 = (b_6531 + ((c_6518.gd_.r().get(2) - b_6531) * a_6528));;
                if (S_6517.shd_.r().get(x_6519) > 0.02) {
                    a_2_9265 = (1.0 - (0.3 * S_6517.shd_.r().get(x_6519)));;
                    r_6529 = (r_6529 * a_2_9265);;
                    g_6530 = (g_6530 * a_2_9265);;
                    b_6531 = (b_6531 * a_2_9265);;
                }
                i_2_9257 = (((y_6520 * 128) + x_6519) * 3);;
                F_6523.set(i_2_9257, r_6529);;
                F_6523.set((i_2_9257 + 1), g_6530);;
                F_6523.set((i_2_9257 + 2), b_6531);;
                y_6520 = y_6520 + 1;
            }
            x_6519 = x_6519 + 1;
        }
    }

    fn f_glow_620_1(&self, cx_4144: i64, cy_4145: i64, r_4146: i64, col_4147: &Arr<f64>, a_4148: f64) {
        let mut j_4149: i64 = 0;
        let mut i_4150: i64 = 0;
        let mut d_4151: f64 = f64::NAN;
        let mut cx_2_8136: i64 = 0;
        let mut cy_2_8137: i64 = 0;
        let mut col_2_8138: Arr<f64> = <Arr<f64>>::u();
        if (a_4148 < 0.02) {
            return;
        }
        col_2_8138 = self.f_C_1(&col_4147);;
        cx_2_8136 = cx_4144;;
        cy_2_8137 = cy_4145;;
        j_4149 = (-r_4146);
        'l1: while (j_4149 <= r_4146) {
            i_4150 = (-r_4146);
            'l2: while (i_4150 <= r_4146) {
                d_4151 = (1.0 - (m::sqrt((((i_4150 * i_4150) + (j_4149 * j_4149)) as f64)) / (r_4146 as f64)));
                if (d_4151 > 0.0) {
                    self.f_px_20_1((cx_2_8136 + i_4150), (cy_2_8137 + j_4149), &col_2_8138, ((a_4148 * d_4151) * d_4151));
                }
                i_4150 = i_4150 + 1;
            }
            j_4149 = j_4149 + 1;
        }
    }

    fn f_lily_930(&self, S_6534: &R<S4>, n_6535: i64, c_6536: &R<S12>, t_6537: f64, wi_6538: f64) {
        let mut q_6539: [f64; 6] = <[f64; 6]>::u();
        let mut h_6540: f64 = f64::NAN;
        let mut s_6541: f64 = f64::NAN;
        let mut o_6542: f64 = f64::NAN;
        let mut sp_6543: Arr<Sym> = <Arr<Sym>>::u();
        let mut x0_6544: f64 = f64::NAN;
        let mut y0_6545: f64 = f64::NAN;
        let mut bend_6546: f64 = f64::NAN;
        let mut dr_6547: f64 = f64::NAN;
        let mut i_6548: i64 = 0;
        let mut j_6549: i64 = 0;
        let mut x_6550: f64 = f64::NAN;
        let mut y_6551: f64 = f64::NAN;
        let mut u_6552: f64 = f64::NAN;
        let mut L_6553: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut lm_6554: f64 = f64::NAN;
        let mut g_6555: f64 = f64::NAN;
        let mut col_6556: Sym = Sym(0);
        let mut w_6557: i64 = 0;
        let mut k_6558: i64 = 0;
        let mut B_6559: Arr<f64> = <Arr<f64>>::u();
        let mut a_6560: f64 = f64::NAN;
        let mut i_2_9267: i64 = 0;
        let mut i_3_9268: i64 = 0;
        let mut i_4_9269: i64 = 0;
        let mut u_3_9271: f64 = f64::NAN;
        let mut u_4_9272: i64 = 0;
        let mut x_3_9274: f64 = f64::NAN;
        let mut x_4_9275: f64 = f64::NAN;
        let mut x_5_9276: i64 = 0;
        let mut y_2_9277: f64 = f64::NAN;
        let mut y_4_9279: i64 = 0;
        let mut j_2_9280: i64 = 0;
        q_6539 = self.g_LIL_6168.get(n_6535);
        h_6540 = q_6539[2];
        s_6541 = q_6539[3];
        o_6542 = S_6534.op_.r().get(n_6535);
        sp_6543 = self.g_LSP_6170.atf(s_6541).get((if (o_6542 < 0.34) { 0 } else { (if (o_6542 < 0.72) { 1 } else { 2 }) }));
        x0_6544 = q_6539[0];
        y0_6545 = q_6539[1];
        bend_6546 = (((wi_6538 * (h_6540 * 0.42)) * (0.75 + (0.35 * m::sin(((t_6537 * 1.7) - (x0_6544 * 0.09)))))) + (0.55 * m::sin(((t_6537 * 0.8) + ((n_6535 as f64) * 1.9)))));
        dr_6547 = ((c_6536.droop_.get() * h_6540) * 0.16);
        L_6553 = self.g_LC_6169.getf(q_6539[4]);
        lm_6554 = c_6536.lm_.get();
        g_6555 = S_6534.lv_.r().get(n_6535);
        w_6557 = self.st.len(sp_6543.get(0));
        B_6559 = c_6536.lb_.get();
        i_6548 = 0;;
        'l1: while ((i_6548 as f64) <= h_6540) {
            u_6552 = ((i_6548 as f64) / h_6540);;
            x_6550 = (x0_6544 + ((bend_6546 * u_6552) * u_6552));;
            self.f_px_20_5(x_6550, ((y0_6545 - (i_6548 as f64)) + (if (u_6552 > 0.6) { (dr_6547 * (u_6552 - 0.6)) } else { 0.0 })), &(if ((i_6548 as f64) > (h_6540 * 0.5)) { c_6536.st_.get() } else { c_6536.sd_.get() }), 1);
            if ((s_6541 == 2.0) && ((i_6548 as f64) < (h_6540 * 0.5))) {
                self.f_px_20_5((x_6550 + 1.0), (y0_6545 - (i_6548 as f64)), &c_6536.sd_.get(), 1);
            }
            i_6548 = i_6548 + 1;
        }
        i_2_9267 = 0;;
        'l2: while ((i_2_9267 as f64) < (h_6540 * 0.72)) {
            u_3_9271 = ((i_2_9267 as f64) / (h_6540 * 0.72));;
            x_3_9274 = (((x0_6544 - 1.0) - (u_3_9271 * (1.6 + s_6541))) + (((bend_6546 * u_3_9271) * u_3_9271) * 0.7));;
            y_6551 = (y0_6545 - ((i_2_9267 as f64) * (1.0 - (0.18 * u_3_9271))));;
            self.f_px_20_5(x_3_9274, y_6551, &c_6536.st_.get(), 1);
            if (tr(s_6541) && (u_3_9271 < 0.75)) {
                self.f_px_20_5((x_3_9274 + 1.0), y_6551, &c_6536.sd_.get(), 1);
            }
            if ((i_2_9267 as f64) < (h_6540 * 0.55)) {
                x_4_9275 = (((x0_6544 + 1.0) + (u_3_9271 * (2.0 + s_6541))) + (((bend_6546 * u_3_9271) * u_3_9271) * 0.8));;
                y_2_9277 = (y0_6545 - ((i_2_9267 as f64) * 0.9));;
                self.f_px_20_5(x_4_9275, y_2_9277, &c_6536.sd_.get(), 1);
                if (tr(s_6541) && (u_3_9271 < 0.6)) {
                    self.f_px_20_5((x_4_9275 - 1.0), y_2_9277, &c_6536.sd_.get(), 1);
                }
            }
            i_2_9267 = i_2_9267 + 1;
        }
        x_5_9276 = i64f(m::round((x0_6544 + bend_6546)));;
        y_4_9279 = i64f(m::round(((((y0_6545 - h_6540) - (sp_6543.len() as f64)) + 1.0) + (dr_6547 * 0.4))));;
        k_6558 = (i32i(w_6557) >> (1 & 31));;
        if ((g_6555 * c_6536.gw_.get()) > 0.05) {
            self.f_glow_620_1(x_5_9276, (y_4_9279 + 2), (if (s_6541 == 2.0) { 9 } else { 7 }), &L_6553.get(1), (g_6555 * c_6536.gw_.get()));
        }
        j_6549 = 0;;
        'l3: while (j_6549 < sp_6543.len()) {
            i_3_9268 = 0;;
            'l4: while (i_3_9268 < w_6557) {
                'c4: {
                    col_6556 = self.st.char_at(sp_6543.get(j_6549), (i_3_9268 as f64));;
                    if (col_6556 == Sym(48)) {
                        break 'c4;
                    }
                    if (col_6556 == Sym(101)) {
                        self.f_px_20_2(((x_5_9276 - k_6558) + i_3_9268), (y_4_9279 + j_6549), &self.f_mix_4(&L_6553.get(0), &Arr::of(vec![255.0, 255.0, 255.0]), (0.35 + (0.4 * g_6555))), 1);
                        break 'c4;
                    }
                    u_4_9272 = (if (col_6556 == Sym(99)) { 0 } else { (if (col_6556 == Sym(100)) { 1 } else { 2 }) });;
                    a_6560 = m::min(1.0, (lm_6554 + (g_6555 * (if (u_4_9272 == 2) { 0.35 } else { 0.6 }))));
                    self.f_px_20_2(((x_5_9276 - k_6558) + i_3_9268), (y_4_9279 + j_6549), &self.f_mix_4(&B_6559, &L_6553.get(u_4_9272), a_6560), 1);
                }
                i_3_9268 = i_3_9268 + 1;
            }
            j_6549 = j_6549 + 1;
        }
        if ((S_6534.d[16].get() > 0.35) || (S_6534.d[17].get() > 0.5)) {
            i_4_9269 = 0;;
            'l5: while (i_4_9269 < w_6557) {
                j_2_9280 = 0;;
                'l6: while (j_2_9280 < sp_6543.len()) {
                    if (self.st.char_at(sp_6543.get(j_2_9280), (i_4_9269 as f64)) != Sym(48)) {
                        self.f_px_20_2(((x_5_9276 - k_6558) + i_4_9269), ((y_4_9279 + j_2_9280) - (if ((S_6534.d[16].get() > 0.7) && ((i_4_9269 - k_6558).abs() < 2)) { 1 } else { 0 })), &c_6536.w1_.get(), 1);
                        if ((S_6534.d[16].get() > 0.7) && ((i_4_9269 - k_6558).abs() < 2)) {
                            self.f_px_20_2(((x_5_9276 - k_6558) + i_4_9269), (y_4_9279 + j_2_9280), &c_6536.w1_.get(), 1);
                        }
                        break 'l6;
                    }
                    j_2_9280 = j_2_9280 + 1;
                }
                i_4_9269 = i_4_9269 + 1;
            }
        }
    }

    fn f_spawn_931(&self, S_6561: &R<S4>, i_6562: i64, sc_6563: f64, pre_6564: bool) {
        let mut n_6565: f64 = f64::NAN;
        let mut k_6566: f64 = f64::NAN;
        let mut r_6567: u16 = <u16>::u();
        let mut z_6568: f64 = f64::NAN;
        n_6565 = self.g_NP_6163.getf(sc_6563);
        k_6566 = self.g_PK_6164.getf(sc_6563);
        r_6567 = 65014;
        if ((S_6561.d[1].get() < 3.0) && !pre_6564) {
            n_6565 = 0.0;;
        } else {
            if (S_6561.d[1].get() < 12.0) {
                n_6565 = (n_6565 * ((S_6561.d[1].get() - 2.0) / 10.0));;
            }
        }
        if (((i_6562 as f64) >= n_6565) || (S_6561.v_.r().getf(sc_6563) < 0.15)) {
            S_6561.pk_.r().seti(i_6562, (-1));;
            { let t0 = S_6561.pw_.get(); let t1 = i_6562; let t2 = (0.3 + (self.call0(r_6567, f64::NAN, f64::NAN) * 0.5)); t0.set(t1, t2); };
            return;
        }
        if ((k_6566 == 2.0) && ((i_6562 % 5) < 3)) {
            k_6566 = 3.0;;
        }
        S_6561.pk_.r().set(i_6562, k_6566);;
        S_6561.pb_.r().seti(i_6562, 0);;
        { let t3 = S_6561.py_.get(); let t4 = i_6562; let t5 = (-2.0 - (self.call0(r_6567, f64::NAN, f64::NAN) * 10.0)); t3.set(t4, t5); };
        { let t6 = S_6561.pg_.get(); let t7 = i_6562; let t8 = (((37 + 3) as f64) + (self.call0(r_6567, f64::NAN, f64::NAN) * 24.0)); t6.set(t7, t8); };
        z_6568 = (0.6 + ((0.4 * (S_6561.pg_.r().get(i_6562) - 37.0)) / 26.0));
        S_6561.vy_.r().set(i_6562, (vgf(&([46.0, 52.0, 40.0, 24.0, 9.0, 34.0, 74.0, 4.0]), k_6566) * z_6568));;
        S_6561.vx_.r().set(i_6562, (vgf(&([4.0, 7.0, 7.0, 6.0, 2.5, 62.0, 2.0, 40.0]), k_6566) * z_6568));;
        { let t9 = S_6561.px_.get(); let t10 = i_6562; let t11 = (((self.call0(r_6567, f64::NAN, f64::NAN) * 132.0) - 4.0) - (if (k_6566 == 5.0) { (50.0 * self.call0(r_6567, f64::NAN, f64::NAN)) } else { 0.0 })); t9.set(t10, t11); };
        if (k_6566 == 7.0) {
            S_6561.px_.r().seti(i_6562, (-4));;
            { let t12 = S_6561.py_.get(); let t13 = i_6562; let t14 = (24.0 + (self.call0(r_6567, f64::NAN, f64::NAN) * 34.0)); t12.set(t13, t14); };
            { let t15 = S_6561.vx_.get(); let t16 = i_6562; let t17 = (26.0 + (self.call0(r_6567, f64::NAN, f64::NAN) * 22.0)); t15.set(t16, t17); };
            { let t18 = S_6561.vy_.get(); let t19 = i_6562; let t20 = (-2.0 + (self.call0(r_6567, f64::NAN, f64::NAN) * 5.0)); t18.set(t19, t20); };
        }
    }

    fn f_fallTick_932(&self, S_6569: &R<S4>, dt_6570: f64, sc_6571: f64) {
        let mut i_6572: i64 = 0;
        let mut k_6573: i64 = 0;
        let mut x_6574: f64 = f64::NAN;
        let mut y_6575: f64 = f64::NAN;
        let mut g_6576: f64 = f64::NAN;
        let mut X_6577: i64 = 0;
        let mut wet_6578: bool = false;
        S_6569.d[15].set(0.0);;
        i_6572 = 0;;
        'l1: while (i_6572 < 130) {
            'c1: {
                k_6573 = S_6569.pk_.r().geti(i_6572);;
                if (k_6573 < 0) {
                    { let t0 = S_6569.pw_.get(); let t1 = i_6572; let t2 = t0.get(t1); let t3 = (t2 - dt_6570); t0.set(t1, t3);  };
                    if (S_6569.pw_.r().get(i_6572) < 0.0) {
                        self.f_spawn_931(&S_6569, i_6572, sc_6571, false);
                    }
                    break 'c1;
                }
                S_6569.d[15].set(1.0);;
                x_6574 = { let t4 = S_6569.px_.get(); let t5 = i_6572; let t6 = t4.get(t5); let t7 = (t6 + (S_6569.vx_.r().get(i_6572) * dt_6570)); t4.set(t5, t7); t7 };;
                if ((k_6573 == 1) && (S_6569.pb_.r().geti(i_6572) != 0)) {
                    { let t8 = S_6569.vy_.get(); let t9 = i_6572; let t10 = t8.get(t9); let t11 = (t10 + (90.0 * dt_6570)); t8.set(t9, t11);  };
                }
                if (k_6573 == 7) {
                    { let t12 = S_6569.py_.get(); let t13 = i_6572; let t14 = t12.get(t13); let t15 = (t14 + ((m::sin(((S_6569.d[3].get() * 4.0) + (i_6572 as f64))) * 5.0) * dt_6570)); t12.set(t13, t15);  };
                }
                y_6575 = { let t16 = S_6569.py_.get(); let t17 = i_6572; let t18 = t16.get(t17); let t19 = (t18 + (S_6569.vy_.r().get(i_6572) * dt_6570)); t16.set(t17, t19); t19 };;
                if (k_6573 == 4) {
                    { let t20 = S_6569.px_.get(); let t21 = i_6572; let t22 = t20.get(t21); let t23 = (t22 + ((m::sin(((S_6569.d[3].get() * 1.1) + (i_6572 as f64))) * 2.5) * dt_6570)); t20.set(t21, t23);  };
                }
                if (x_6574 > 130.0) {
                    self.f_spawn_931(&S_6569, i_6572, sc_6571, false);
                    break 'c1;
                }
                g_6576 = S_6569.pg_.r().get(i_6572);;
                if ((k_6573 != 7) && (y_6575 >= g_6576)) {
                    X_6577 = self.f_clamp_2_3((i32f(x_6574) | i32i(0)), 0, 127);
                    wet_6578 = ((g_6576 < S_6569.bk_.r().get(X_6577)) && (g_6576 > ((S_6569.mb_.r().geti(X_6577) + 1) as f64)));
                    if (((k_6573 == 1) && !wet_6578) && (S_6569.pb_.r().geti(i_6572) < 2)) {
                        { let t24 = S_6569.pb_.get(); let t25 = i_6572; let t26 = (t24.geti(t25) as f64); let n_ = t26 + 1.0; t24.set(t25, n_);  };
                        S_6569.py_.r().set(i_6572, (g_6576 - 0.1));;
                        S_6569.vy_.r().seti(i_6572, (if (S_6569.pb_.r().geti(i_6572) == 1) { (-24) } else { (-13) }));;
                        S_6569.vx_.r().set(i_6572, ((self.rng.next() - 0.4) * 12.0));;
                        break 'c1;
                    }
                    if (((((wet_6578 && (k_6573 != 4)) && (k_6573 != 3)) && (S_6569.d[19].get() < 0.4)) && ((k_6573 != 6) || ((i_6572 % 3) == 0))) && (k_6573 != 5)) {
                        self.f_ringAt_933(&S_6569, x_6574, g_6576);
                    }
                    self.f_spawn_931(&S_6569, i_6572, sc_6571, false);
                }
            }
            i_6572 = i_6572 + 1;
        }
    }

    fn f_fallPx_935(&self, S_6594: &R<S4>, c_6595: &R<S10>) {
        let mut i_6596: i64 = 0;
        let mut k_6597: i64 = 0;
        let mut x_6598: f64 = f64::NAN;
        let mut y_6599: f64 = f64::NAN;
        let mut a_6600: f64 = f64::NAN;
        let mut j_6601: i64 = 0;
        let mut j_2_9299: i64 = 0;
        let mut j_3_9300: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        i_6596 = 0;;
        'l1: while (i_6596 < 130) {
            'c1: {
                k_6597 = S_6594.pk_.r().geti(i_6596);;
                if (k_6597 < 0) {
                    break 'c1;
                }
                x_6598 = S_6594.px_.r().get(i_6596);;
                y_6599 = S_6594.py_.r().get(i_6596);;
                a_6600 = (if ((x_6598 < 62.0) && (y_6599 < 18.0)) { 0.5 } else { 1.0 });;
                if ((k_6597 == 0) || (k_6597 == 2)) {
                    self.f_px_20_0(x_6598, y_6599, &c_6595.rn_.get(), (0.75 * a_6600));
                    self.f_px_20_0(x_6598, (y_6599 - 1.0), &c_6595.rn_.get(), (0.6 * a_6600));
                    if (S_6594.pg_.r().get(i_6596) > 48.0) {
                        self.f_px_20_0(x_6598, (y_6599 - 2.0), &c_6595.rn_.get(), (0.4 * a_6600));
                    }
                } else {
                    if (k_6597 == 6) {
                        j_6601 = 0;;
                        'l2: while (j_6601 < 5) {
                            self.f_px_20_0(x_6598, (y_6599 - (j_6601 as f64)), &c_6595.rn_.get(), ((0.75 - ((j_6601 as f64) * 0.1)) * a_6600));
                            j_6601 = j_6601 + 1;
                        }
                    } else {
                        if (k_6597 == 1) {
                            self.f_px_20_0(x_6598, y_6599, &c_6595.wh_.get(), a_6600);
                            if (S_6594.pg_.r().get(i_6596) > 46.0) {
                                self.f_px_20_0((x_6598 + 1.0), y_6599, &c_6595.hs_.get(), a_6600);
                                self.f_px_20_0(x_6598, (y_6599 + 1.0), &c_6595.hs_.get(), a_6600);
                            }
                            if !(S_6594.pb_.r().geti(i_6596) != 0) {
                                self.f_px_20_0(x_6598, (y_6599 - 2.0), &c_6595.gd_.get(), (0.55 * a_6600));
                                self.f_px_20_0(x_6598, (y_6599 - 3.0), &c_6595.gd_.get(), (0.3 * a_6600));
                            }
                        } else {
                            if ((k_6597 == 3) || (k_6597 == 4)) {
                                self.f_px_20_0(x_6598, y_6599, &c_6595.wh_.get(), a_6600);
                                if (S_6594.pg_.r().get(i_6596) > 52.0) {
                                    self.f_px_20_0((x_6598 + 1.0), y_6599, &c_6595.wh_.get(), (a_6600 * (if (k_6597 == 4) { 1.0 } else { 0.7 })));
                                    if (k_6597 == 4) {
                                        self.f_px_20_0(x_6598, (y_6599 + 1.0), &c_6595.wh_.get(), a_6600);
                                        self.f_px_20_0((x_6598 + 1.0), (y_6599 + 1.0), &c_6595.hs_.get(), a_6600);
                                    }
                                }
                            } else {
                                if (k_6597 == 5) {
                                    j_2_9299 = 0;;
                                    'l3: while (j_2_9299 < 5) {
                                        self.f_px_20_0((x_6598 - (j_2_9299 as f64)), (y_6599 - ((j_2_9299 as f64) * 0.55)), &(if (j_2_9299 != 0) { c_6595.rn_.get() } else { c_6595.wh_.get() }), ((0.85 - ((j_2_9299 as f64) * 0.15)) * a_6600));
                                        j_2_9299 = j_2_9299 + 1;
                                    }
                                } else {
                                    j_3_9300 = c_6595.lc_.r().get((i_6596 % 3));;
                                    self.f_px_20_5(x_6598, y_6599, &j_3_9300.get(0), 1);
                                    self.f_px_20_5((x_6598 - 1.0), y_6599, &j_3_9300.get(1), 1);
                                    if (m::sin(((S_6594.d[3].get() * 6.0) + (i_6596 as f64))) > 0.0) {
                                        self.f_px_20_5((x_6598 - 1.0), (y_6599 - 1.0), &j_3_9300.get(1), 1);
                                    } else {
                                        self.f_px_20_5(x_6598, (y_6599 + 1.0), &j_3_9300.get(1), 1);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            i_6596 = i_6596 + 1;
        }
    }

    fn f_calm_939(&self, S_6629: &R<S4>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6630: i64 = 0;
        i_6630 = 0;
        'l1: while (i_6630 < ((128 * 64) * 3)) {
            l_g_fb_5.seti(i_6630, (i32i((i32i(l_g_fb_5.geti(i_6630)) & i32i(252))) | i32i(2)));;
            i_6630 = i_6630 + 1;
        }
    }

    fn f_anon_942(&self, c_6646: &R<S5>, o_6647: &R<S0>) {
        let mut k_6648: R<S7> = <R<S7>>::u();
        let mut S_6649: R<S4> = <R<S4>>::u();
        let mut first_6650: bool = false;
        let mut dt_6651: f64 = f64::NAN;
        let mut i_6652: i64 = 0;
        let mut j_6653: i64 = 0;
        let mut q_6654: Arr<f64> = <Arr<f64>>::u();
        let mut r_6655: Arr<f64> = <Arr<f64>>::u();
        let mut a_6656: f64 = f64::NAN;
        let mut x_6657: f64 = f64::NAN;
        let mut y_6658: i64 = 0;
        let mut u_6659: f64 = f64::NAN;
        let mut sc_6660: f64 = f64::NAN;
        let mut t_6661: f64 = f64::NAN;
        let mut w_6662: Ta<f64> = <Ta<f64>>::u();
        let mut D_6663: f64 = f64::NAN;
        let mut U_6664: f64 = f64::NAN;
        let mut N_6665: f64 = f64::NAN;
        let mut late_6666: bool = false;
        let mut dark_6667: f64 = f64::NAN;
        let mut P_6668: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut ct_6669: Arr<f64> = <Arr<f64>>::u();
        let mut cm_6670: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6671: Arr<f64> = <Arr<f64>>::u();
        let mut va_6672: Arr<f64> = <Arr<f64>>::u();
        let mut vb_6673: Arr<f64> = <Arr<f64>>::u();
        let mut gr_6674: Arr<f64> = <Arr<f64>>::u();
        let mut wt_6675: Arr<f64> = <Arr<f64>>::u();
        let mut snow_6677: f64 = f64::NAN;
        let mut frz_6678: f64 = f64::NAN;
        let mut slu_6679: f64 = f64::NAN;
        let mut hail_6680: f64 = f64::NAN;
        let mut pour_6681: f64 = f64::NAN;
        let mut cz_6682: f64 = f64::NAN;
        let mut ov_6683: f64 = f64::NAN;
        let mut bk_6684: f64 = f64::NAN;
        let mut wi_6685: f64 = f64::NAN;
        let mut am_6686: f64 = f64::NAN;
        let mut vg_6687: f64 = f64::NAN;
        let mut sto_6688: f64 = f64::NAN;
        let mut fog_6689: f64 = f64::NAN;
        let mut el_6690: f64 = f64::NAN;
        let mut gap_6691: f64 = f64::NAN;
        let mut open_6692: f64 = f64::NAN;
        let mut sn0_6693: f64 = f64::NAN;
        let mut cs_6694: f64 = f64::NAN;
        let mut sn_6695: f64 = f64::NAN;
        let mut sx_6696: f64 = f64::NAN;
        let mut sy_6697: f64 = f64::NAN;
        let mut sun_6698: f64 = f64::NAN;
        let mut sk_6699: Ta<f32> = <Ta<f32>>::u();
        let mut pt_6700: f64 = f64::NAN;
        let mut pulse_6701: f64 = f64::NAN;
        let mut pn_6702: i64 = 0;
        let mut L_6703: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut sh_6704: f64 = f64::NAN;
        let mut hz_6706: f64 = f64::NAN;
        let mut hc_6707: Arr<f64> = <Arr<f64>>::u();
        let mut fl_6708: f64 = f64::NAN;
        let mut cal_6709: f64 = f64::NAN;
        let mut crack_6710: f64 = f64::NAN;
        let mut fall_6711: f64 = f64::NAN;
        let mut wv_6712: f64 = f64::NAN;
        let mut i_2_9322: i64 = 0;
        let mut i_3_9323: i64 = 0;
        let mut i_4_9324: i64 = 0;
        let mut i_5_9325: i64 = 0;
        let mut i_6_9326: i64 = 0;
        let mut i_7_9327: i64 = 0;
        let mut i_8_9328: i64 = 0;
        let mut i_9_9329: i64 = 0;
        let mut i_10_9330: i64 = 0;
        let mut i_11_9331: i64 = 0;
        let mut i_12_9332: i64 = 0;
        let mut y_2_9333: f64 = f64::NAN;
        let mut y_3_9334: f64 = f64::NAN;
        let mut y_4_9335: i64 = 0;
        let mut y_5_9336: i64 = 0;
        let mut y_6_9337: i64 = 0;
        let mut a_3_9339: f64 = f64::NAN;
        let mut a_4_9340: f64 = f64::NAN;
        let mut a_5_9341: f64 = f64::NAN;
        let mut a_6_9342: f64 = f64::NAN;
        let mut a_7_9343: f64 = f64::NAN;
        let mut a_8_9344: f64 = f64::NAN;
        let mut a_9_9345: f64 = f64::NAN;
        let mut a_10_9346: f64 = f64::NAN;
        let mut q_3_9348: R<S8> = <R<S8>>::u();
        let mut q_4_9349: R<S9> = <R<S9>>::u();
        let mut q_5_9350: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_6_9351: R<S10> = <R<S10>>::u();
        let mut q_7_9352: [f64; 4] = <[f64; 4]>::u();
        let mut q_8_9353: [f64; 6] = <[f64; 6]>::u();
        let mut r_3_9355: f64 = f64::NAN;
        let mut r_4_9356: i64 = 0;
        let mut r_5_9357: f64 = f64::NAN;
        let mut r_6_9358: R<S11> = <R<S11>>::u();
        let mut r_7_9359: R<S12> = <R<S12>>::u();
        let mut j_3_9361: i64 = 0;
        let mut j_4_9362: i64 = 0;
        let mut u_3_9364: f64 = f64::NAN;
        let mut u_4_9365: f64 = f64::NAN;
        let mut u_5_9366: f64 = f64::NAN;
        let mut x_3_9368: i64 = 0;
        let mut x_4_9369: f64 = f64::NAN;
        let mut x_5_9370: i64 = 0;
        k_6648 = self.f_wk_88(&c_6646, &o_6647);
        S_6649 = c_6646.st_.r().sp_cmt_.get();
        first_6650 = !S_6649.clone().some();
        dt_6651 = k_6648.dt_.get();
        if !S_6649.clone().some() {
            S_6649 = { let t0 = c_6646.st_.get(); let t1 = R::new(S4 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), nz_: JC::new(<Ta<f32>>::u()), n2_: JC::new(<Ta<f32>>::u()), oc_: JC::new(<Ta<f32>>::u()), od_: JC::new(<Ta<f32>>::u()), du_: JC::new(<Ta<f32>>::u()), star_: JC::new(<Arr<R<S8>>>::u()), g1_: JC::new(<Ta<f32>>::u()), ld_: JC::new(<Ta<u8>>::u()), mb_: JC::new(<Ta<i16>>::u()), ie_: JC::new(<Ta<i16>>::u()), bk_: JC::new(<Ta<f32>>::u()), bt_: JC::new(<Ta<u8>>::u()), bn_: JC::new(<Ta<f32>>::u()), zn_: JC::new(<Ta<f32>>::u()), moss_: JC::new(<Arr<[f64; 4]>>::u()), cu_: JC::new(<Arr<R<S16>>>::u()), v_: JC::new(<Ta<f64>>::u()), w_: JC::new(<Ta<f64>>::u()), dw_: JC::new(<Ta<f64>>::u()), pc_: JC::new(<Arr<Arr<f64>>>::u()), sk_: JC::new(<Ta<f32>>::u()), lc_: JC::new(<Arr<Arr<f64>>>::u()), cv_: JC::new(<Ta<f64>>::u()), cw_: JC::new(<Ta<f64>>::u()), df_: JC::new(<Ta<f64>>::u()), dh_: JC::new(<Ta<f64>>::u()), gw_: JC::new(<Ta<f64>>::u()), gi_: JC::new(<Ta<f64>>::u()), gh_: JC::new(<Ta<f64>>::u()), al_: JC::new(<Ta<f64>>::u()), shd_: JC::new(<Ta<f64>>::u()), px_: JC::new(<Ta<f64>>::u()), py_: JC::new(<Ta<f64>>::u()), vx_: JC::new(<Ta<f64>>::u()), vy_: JC::new(<Ta<f64>>::u()), pg_: JC::new(<Ta<f64>>::u()), pk_: JC::new(<Ta<i8>>::u()), pb_: JC::new(<Ta<u8>>::u()), pw_: JC::new(<Ta<f64>>::u()), rx_: JC::new(<Ta<f64>>::u()), ry_: JC::new(<Ta<f64>>::u()), ra_: JC::new(<Ta<f64>>::u()), op_: JC::new(<Ta<f64>>::u()), lv_: JC::new(<Ta<f64>>::u()), cx_: JC::new(<Arr<f64>>::u()), con_: JC::new(<Arr<f64>>::u()), bg_: JC::new(<Ta<u8>>::u()), cc_: JC::new(<R<S9>>::u()), fc_: JC::new(<R<S10>>::u()), wc_: JC::new(<R<S11>>::u()), sc2_: JC::new(<R<S12>>::u()), capn_: JC::new(<Arr<f64>>::u()) }); t0.sp_cmt_.set(t1.clone()); t1 };;
            self.f_build_911(&S_6649);
        }
        sc_6660 = (if (o_6647.page_.get().some() && !((self.g_IX_6138.dg(o_6647.page_.get())).is_nan())) { self.g_IX_6138.dg(o_6647.page_.get()) } else { ((if (k_6648.wx_.get() == Sym(133)) { (if (k_6648.wind_.get() > ((if (S_6649.d[0].get() == 2.0) { 16 } else { 20 }) as f64)) { 2 } else { 0 }) } else { (if (k_6648.wx_.get() == Sym(134)) { 3 } else { (if (k_6648.wx_.get() == Sym(132)) { 5 } else { (if (k_6648.wx_.get() == Sym(131)) { 9 } else { 11 }) }) }) }) as f64) });
        if first_6650 {
            self.f_init_915(&S_6649, sc_6660, &k_6648);
        }
        if !same(S_6649.d[0].get(), sc_6660) {
            S_6649.d[0].set(sc_6660);;
            S_6649.d[1].set(1e-9);;
        }
        {  let t2 = S_6649.d[1].get(); let t3 = (t2 + dt_6651); S_6649.d[1].set(t3);  };
        {  let t4 = S_6649.d[3].get(); let t5 = (t4 + dt_6651); S_6649.d[3].set(t5);  };
        {  let t6 = S_6649.d[2].get(); let t7 = (t6 + self.f_clamp_2_1((k_6648.el_.get() - S_6649.d[2].get()), ((-0.06) * dt_6651), (0.06 * dt_6651))); S_6649.d[2].set(t7);  };
        k_6648.el_.set(S_6649.d[2].get());;
        t_6661 = S_6649.d[3].get();
        self.f_weigh_916(&S_6649, sc_6660, dt_6651);
        w_6662 = S_6649.w_.get();
        D_6663 = self.f_num3_616(&k_6648, 1, 0, 0);
        U_6664 = self.f_num3_616(&k_6648, 0, 1, 0);
        N_6665 = self.f_num3_616(&k_6648, 0, 0, 1);
        late_6666 = ((S_6649.d[1].get() > 5.0) || first_6650);
        dark_6667 = m::min(1.0, (U_6664 + N_6665));
        S_6649.dw_.r().set(0, D_6663);;
        S_6649.dw_.r().set(1, U_6664);;
        S_6649.dw_.r().set(2, N_6665);;
        P_6668 = S_6649.pc_.get();
        i_6652 = 0;;
        'l1: while (i_6652 < 7) {
            self.f_tone_910(&S_6649, i_6652, &P_6668.get(i_6652));
            i_6652 = i_6652 + 1;
        }
        ct_6669 = P_6668.get(0);
        cm_6670 = P_6668.get(1);
        cl_6671 = P_6668.get(2);
        va_6672 = P_6668.get(3);
        vb_6673 = P_6668.get(4);
        gr_6674 = P_6668.get(5);
        wt_6675 = P_6668.get(6);
        snow_6677 = self.f_eas_943(Sym(131), ((sc_6660 == 9.0) && late_6666), 13, 12, &S_6649, first_6650, dt_6651);
        frz_6678 = self.f_eas_943(Sym(135), ((sc_6660 == 9.0) && late_6666), 11, 11, &S_6649, first_6650, dt_6651);
        slu_6679 = self.f_eas_943(Sym(136), ((sc_6660 == 8.0) && late_6666), 10, 9, &S_6649, first_6650, dt_6651);
        hail_6680 = self.f_eas_943(Sym(137), ((sc_6660 == 7.0) && late_6666), 14, 10, &S_6649, first_6650, dt_6651);
        pour_6681 = self.f_eas_943(Sym(138), ((sc_6660 == 6.0) && late_6666), 8, 8, &S_6649, first_6650, dt_6651);
        cz_6682 = self.f_val_908(&self.g_CS_6140, &w_6662);
        ov_6683 = self.f_val_908(&self.g_OV_6141, &w_6662);
        bk_6684 = self.f_val_908(&self.g_BK_6142, &w_6662);
        wi_6685 = self.f_val_908(&self.g_WI_6161, &w_6662);
        am_6686 = self.f_val_908(&self.g_RO_6159, &w_6662);
        vg_6687 = self.f_val_908(&self.g_VG_6156, &w_6662);
        sto_6688 = w_6662.get(11);
        fog_6689 = w_6662.get(4);
        el_6690 = w_6662.get(10);
        self.f_events_941(&S_6649, dt_6651, sc_6660);
        gap_6691 = (if (S_6649.d[9].get() == 0.0) { ((S_6649.d[10].get() * 13.0) - 1.0) } else { -1.0 });
        open_6692 = (if (S_6649.d[9].get() == 5.0) { (self.f_s01_907_1(S_6649.d[10].get(), 0, 3) * (1.0 - self.f_s01_907_1(S_6649.d[10].get(), 8, 11))) } else { 0.0 });
        sn0_6693 = (((0.24 * D_6663) + (0.5 * U_6664)) + (0.56 * N_6665));
        cs_6694 = (1.0 / m::sqrt((1.0 + (sn0_6693 * sn0_6693))));
        sn_6695 = (sn0_6693 * cs_6694);
        sx_6696 = (((-14.0 * D_6663) + (21.0 * U_6664)) + (14.0 * N_6665));
        sy_6697 = (((33.0 * D_6663) + (35.0 * U_6664)) + (45.0 * N_6665));
        sun_6698 = m::max(0.0, ((1.0 - m::min(1.0, ((ov_6683 * 1.05) + (0.75 * fog_6689)))) - (0.35 * sto_6688)));
        {  let t8 = S_6649.d[4].get(); let t9 = (t8 + (dt_6651 * ((((15.0 + (12.0 * w_6662.get(2))) + (22.0 * sto_6688)) + (8.0 * w_6662.get(7))) - (8.0 * w_6662.get(8))))); S_6649.d[4].set(t9);  };
        {  let t10 = S_6649.d[5].get(); let t11 = (t10 + (dt_6651 * ((((9.0 + (6.0 * w_6662.get(2))) + (12.0 * sto_6688)) + (8.0 * w_6662.get(7))) - (4.0 * ((w_6662.get(3) + w_6662.get(4)) + w_6662.get(9)))))); S_6649.d[5].set(t11);  };
        sk_6699 = S_6649.sk_.get();
        y_6658 = 0;;
        'l2: while (y_6658 <= 37) {
            a_6656 = (((i64f(m::floor(((y_6658 as f64) / 2.0))) * 2) as f64) / 36.0);;
            if (a_6656 < 0.55) {
                q_6654 = ct_6669.clone();;
                r_6655 = cm_6670.clone();;
                a_6656 = (a_6656 / 0.55);;
            } else {
                q_6654 = cm_6670.clone();;
                r_6655 = cl_6671.clone();;
                a_6656 = ((a_6656 - 0.55) / 0.45);;
            }
            j_6653 = 0;;
            'l3: while (j_6653 < 3) {
                sk_6699.set(((y_6658 * 3) + j_6653), (q_6654.get(j_6653) + ((r_6655.get(j_6653) - q_6654.get(j_6653)) * a_6656)));;
                j_6653 = j_6653 + 1;
            }
            y_6658 = y_6658 + 1;
        }
        self.f_skyPx_917(&sk_6699, sx_6696, sy_6697, &self.f_mix_4(&cl_6671, &Arr::of(vec![255.0, 244.0, 200.0]), 0.6), (sun_6698 * ((0.7 * D_6663) + (0.62 * U_6664))));
        a_3_9339 = (self.f_val_908(&self.g_STA_6162, &w_6662) * (N_6665 + (0.3 * U_6664)));;
        if (a_3_9339 > 0.03) {
            i_2_9322 = 0;;
            'l4: while (i_2_9322 < S_6649.star_.r().len()) {
                'c4: {
                    q_3_9348 = S_6649.star_.r().get(i_2_9322);;
                    if (((q_3_9348.x_.get() < 62.0) && (q_3_9348.y_.get() < 18.0)) && ((i_2_9322 % 3) != 0)) {
                        break 'c4;
                    }
                    self.f_px_20_0(q_3_9348.x_.get(), q_3_9348.y_.get(), &(if (q_3_9348.c_.get() > 0.7) { Arr::of(vec![255.0, 224.0, 176.0]) } else { Arr::of(vec![232.0, 244.0, 255.0]) }), ((a_3_9339 * q_3_9348.b_.get()) * (0.72 + (0.28 * m::sin(((t_6661 * 1.5) + q_3_9348.p_.get()))))));
                }
                i_2_9322 = i_2_9322 + 1;
            }
        }
        if (bk_6684 > 0.02) {
            {  let t12 = S_6649.d[7].get(); let t13 = (t12 + (dt_6651 * 5.0)); S_6649.d[7].set(t13);  };
            if (sto_6688 > 0.01) {
                self.f_massPx_919(&S_6649.oc_.get(), &S_6649.od_.get(), m::min(1.0, (sto_6688 * 1.05)), &va_6672, &vb_6673, (i32f(S_6649.d[7].get()) | i32i(0)));
            }
        }
        if (((U_6664 > 0.05) && (sun_6698 > 0.05)) && (sy_6697 < 40.0)) {
            self.f_glow_620_0(sx_6696, sy_6697, 17, &Arr::of(vec![255.0, 240.0, 176.0]), ((U_6664 * sun_6698) * 0.8));
            self.f_aaDisc_622(sx_6696, sy_6697, 3.6, &Arr::of(vec![255.0, 244.0, 204.0]), (U_6664 * m::min(1.0, (sun_6698 * 1.3))));
        }
        if (ov_6683 > 0.01) {
            self.f_veilPx_918(&S_6649.oc_.get(), &S_6649.od_.get(), ov_6683, &va_6672, &vb_6673, (i32f((t_6661 * 2.5)) | i32i(0)), m::max(open_6692, self.f_val_908(&self.g_PT_6143, &w_6662)), cs_6694, sn_6695);
        }
        pt_6700 = (S_6649.d[3].get() % 6.5);
        pulse_6701 = (self.f_s01_907_2(pt_6700, 0, 0.7) * (1.0 - self.f_s01_907_3(pt_6700, 1.6, 3.4)));
        pn_6702 = (40 + (((i32f((S_6649.d[3].get() / 6.5)) | i32i(0)) * 37) % 80));
        if (el_6690 > 0.02) {
            self.f_curtains_923(&S_6649, t_6661, (el_6690 * (0.72 + (0.2 * N_6665))), (pulse_6701 * 0.9), pn_6702);
        }
        self.f_tails_920(&S_6649, t_6661, D_6663, &w_6662, gap_6691);
        q_4_9349 = S_6649.cc_.get();;
        {  let t14 = self.f_tint_909(&self.g_DT_6157, &w_6662, &self.f_mix_4(&Arr::of(vec![255.0, 251.0, 224.0]), &Arr::of(vec![255.0, 240.0, 192.0]), dark_6667)); q_4_9349.d1_.set(t14); };
        {  let t15 = self.f_tint_909(&self.g_DT_6157, &w_6662, &self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 236.0, 156.0]), &Arr::of(vec![255.0, 200.0, 104.0]), U_6664), &Arr::of(vec![255.0, 220.0, 152.0]), N_6665)); q_4_9349.d2_.set(t15); };
        {  let t16 = self.f_tint_909(&self.g_DT_6157, &w_6662, &self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 208.0, 184.0]), &Arr::of(vec![255.0, 156.0, 96.0]), U_6664), &Arr::of(vec![224.0, 136.0, 144.0]), N_6665)); q_4_9349.d3_.set(t16); };
        {  let t17 = self.f_tint_909(&self.g_GT_6158, &w_6662, &self.f_mix_4(&Arr::of(vec![216.0, 248.0, 255.0]), &Arr::of(vec![108.0, 200.0, 255.0]), (dark_6667 * 0.75))); q_4_9349.g_.set(t17); };
        {  let t18 = self.f_tint_909(&self.g_GT_6158, &w_6662, &self.f_mix_4(&Arr::of(vec![232.0, 255.0, 255.0]), &Arr::of(vec![124.0, 228.0, 244.0]), (dark_6667 * 0.8))); q_4_9349.h_.set(t18); };
        {  let t19 = self.f_mix_4(&q_4_9349.d3_.get(), &cm_6670, (0.12 + (0.12 * dark_6667))); q_4_9349.d3_.set(t19); };
        {  let t20 = (self.f_val_908(&self.g_DA_6144, &w_6662) * ((1.0 + (0.32 * D_6663)) + (0.15 * N_6665))); q_4_9349.da_.set(t20); };
        {  let t21 = (self.f_val_908(&self.g_GA_6149, &w_6662) * (1.0 + ((0.5 * pulse_6701) * el_6690))); q_4_9349.ga_.set(t21); };
        {  let t22 = self.f_val_908(&self.g_DK_6147, &w_6662); q_4_9349.dk_.set(t22); };
        {  let t23 = self.f_val_908(&self.g_GN_6148, &w_6662); q_4_9349.gn_.set(t23); };
        {  let t24 = self.f_val_908(&self.g_RS_6151, &w_6662); q_4_9349.rs_.set(t24); };
        {  let t25 = ((self.f_val_908(&self.g_CR_6153, &w_6662) * (1.0 + (0.05 * m::sin((t_6661 * 0.6))))) + ((0.1 * pulse_6701) * el_6690)); q_4_9349.cr_.set(t25); };
        {  let t26 = self.f_val_908(&self.g_HO_6154, &w_6662); q_4_9349.ho_.set(t26); };
        {  let t27 = self.f_val_908(&self.g_HL_6155, &w_6662); q_4_9349.hl_.set(t27); };
        q_4_9349.cz_.set(m::min(1.0, (cz_6682 + (open_6692 * 0.3))));;
        if (vg_6687 > 0.02) {
            self.f_virga_922(&S_6649, cs_6694, sn_6695, vg_6687, &self.f_mix_4(&q_4_9349.d2_.get(), &cl_6671, 0.35), t_6661);
        }
        self.f_cometPx_921(&S_6649, cs_6694, sn_6695, &q_4_9349, t_6661);
        if (S_6649.d[9].get() == 1.0) {
            u_6659 = (2.0 + (S_6649.d[10].get() * 4.4));;
            i_3_9323 = (i32f(u_6659) | i32i(0));;
            a_4_9340 = (S_6649.cv_.r().get(i_3_9323) + (self.f_s01_907_1(S_6649.d[10].get(), 0, 6) * (3.0 + (u_6659 * 0.05))));;
            x_6657 = ((44.0 + (u_6659 * cs_6694)) + (a_4_9340 * sn_6695));;
            y_2_9333 = ((25.0 - (u_6659 * sn_6695)) + (a_4_9340 * cs_6694));;
            r_3_9355 = self.f_s01_907_4(S_6649.d[10].get(), 0.2, 2);;
            j_3_9361 = 0;;
            'l5: while (j_3_9361 < 15) {
                self.f_px_20_0((x_6657 + ((j_3_9361 as f64) * cs_6694)), ((y_2_9333 - ((j_3_9361 as f64) * sn_6695)) + (((j_3_9361 * j_3_9361) as f64) * 0.012)), &(if (j_3_9361 < 5) { Arr::of(vec![255.0, 255.0, 255.0]) } else { q_4_9349.g_.get() }), ((((1.0 - ((j_3_9361 as f64) / 15.0)) * 0.85) * r_3_9355) * cz_6682));
                j_3_9361 = j_3_9361 + 1;
            }
            self.f_glow_620_0(x_6657, y_2_9333, 6, &Arr::of(vec![255.0, 255.0, 255.0]), ((0.9 * r_3_9355) * cz_6682));
            self.f_rect_23((i64f(m::round(x_6657)) - 1), (i64f(m::round(y_2_9333)) - 1), 2, 2, &Arr::of(vec![255.0, 255.0, 255.0]), (r_3_9355 * cz_6682));
        }
        if (S_6649.d[9].get() == 2.0) {
            self.f_shower_940(S_6649.d[10].get(), 0.95);
        }
        if (S_6649.d[9].get() == 4.0) {
            u_3_9364 = (S_6649.d[10].get() / 24.0);;
            self.f_moon_925(i64f(m::round((24.0 + (u_3_9364 * 74.0)))), i64f(m::round(((41.0 - (u_3_9364 * 60.0)) + ((14.0 * u_3_9364) * u_3_9364)))), &self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 248.0, 232.0]), &Arr::of(vec![255.0, 208.0, 144.0]), U_6664), &Arr::of(vec![192.0, 232.0, 255.0]), N_6665), &self.f_mix_4(&self.f_mix_4(&cm_6670, &Arr::of(vec![92.0, 92.0, 152.0]), 0.5), &Arr::of(vec![28.0, 36.0, 80.0]), (N_6665 * 0.6)));
        }
        if (ov_6683 > 0.05) {
            self.f_veilPx_918(&S_6649.oc_.get(), &S_6649.od_.get(), ((ov_6683 * 0.17) * (1.0 - open_6692)), &va_6672, &vb_6673, (i32f((t_6661 * 2.5)) | i32i(0)), 0.0, cs_6694, sn_6695);
        }
        i_4_9324 = 0;;
        'l6: while (i_4_9324 < 128) {
            S_6649.shd_.r().seti(i_4_9324, 0);;
            i_4_9324 = i_4_9324 + 1;
        }
        r_4_9356 = 0;;
        i_5_9325 = 0;;
        'l7: while (i_5_9325 < 3) {
            'c7: {
                if !tr(S_6649.con_.r().get(i_5_9325)) {
                    if ((sc_6660 == 1.0) && (S_6649.d[1].get() > ((1 + (i_5_9325 * 26)) as f64))) {
                        S_6649.con_.r().set(i_5_9325, 1.0);;
                        S_6649.cx_.r().set(i_5_9325, -52.0);;
                    } else {
                        break 'c7;
                    }
                }
                { let t28 = S_6649.cx_.get(); let t29 = i_5_9325; let t30 = t28.get(t29); let t31 = (t30 + (dt_6651 * (if (sc_6660 == 1.0) { (2.3 + (8.0 * (1.0 - self.f_s01_907_1(S_6649.d[1].get(), 3, 10)))) } else { 15.0 }))); t28.set(t29, t31);  };
                if (S_6649.cx_.r().get(i_5_9325) > 129.0) {
                    S_6649.con_.r().set(i_5_9325, 0.0);;
                    if (sc_6660 == 1.0) {
                        S_6649.con_.r().set(i_5_9325, 1.0);;
                        S_6649.cx_.r().set(i_5_9325, -50.0);;
                    }
                    break 'c7;
                }
                r_4_9356 = 1;;
                x_3_9368 = 0;;
                'l8: while (x_3_9368 < 128) {
                    a_5_9341 = (1.0 - (m::abs(((((x_3_9368 as f64) - S_6649.cx_.r().get(i_5_9325)) - 14.0) - ((i_5_9325 * 8) as f64))) / 32.0));;
                    if (a_5_9341 > 0.0) {
                        { let t32 = S_6649.shd_.get(); let t33 = x_3_9368; let t34 = m::min(1.0, (S_6649.shd_.r().get(x_3_9368) + self.f_s01_907_2(a_5_9341, 0, 0.6))); t32.set(t33, t34); };
                    }
                    x_3_9368 = x_3_9368 + 1;
                }
            }
            i_5_9325 = i_5_9325 + 1;
        }
        if (r_4_9356 != 0) {
            q_5_9350 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_mix_4(&va_6672, &Arr::of(vec![255.0, 255.0, 255.0]), ((0.5 * D_6663) + 0.1)), self.f_mix_4(&va_6672, &vb_6673, 0.38), self.f_mix_4(&self.f_mix_4(&va_6672, &vb_6673, 0.75), &cm_6670, 0.2), self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 228.0, 168.0]), U_6664), &Arr::of(vec![228.0, 244.0, 255.0]), N_6665)]);;
            if tr(S_6649.con_.r().get(1)) {
                self.f_cloudPx_924(&S_6649.cu_.r().get(1), S_6649.cx_.r().get(1), 25, &q_5_9350);
            }
            if tr(S_6649.con_.r().get(2)) {
                self.f_cloudPx_924(&S_6649.cu_.r().get(2), S_6649.cx_.r().get(2), 10, &q_5_9350);
            }
            if tr(S_6649.con_.r().get(0)) {
                self.f_cloudPx_924(&S_6649.cu_.r().get(0), S_6649.cx_.r().get(0), 6, &q_5_9350);
            }
        }
        L_6703 = S_6649.lc_.get();
        sh_6704 = (1.0 - (0.55 * m::min(1.0, ov_6683)));
        hz_6706 = (0.14 + (0.3 * m::min(1.0, ((ov_6683 * 0.6) + fog_6689))));
        hc_6707 = self.f_mix_4(&cm_6670, &cl_6671, 0.4);
        fl_6708 = ((pulse_6701 * el_6690) * 0.25);
        {  let t35 = self.f_mix_4(&self.f_M3_944(&Arr::of(vec![140.0, 152.0, 216.0]), &Arr::of(vec![124.0, 76.0, 132.0]), &Arr::of(vec![36.0, 64.0, 124.0]), U_6664, N_6665), &cl_6671, 0.35); L_6703.set(1, t35); };
        {  let t36 = self.f_mix_4(&self.f_M3_944(&Arr::of(vec![168.0, 180.0, 236.0]), &Arr::of(vec![164.0, 100.0, 140.0]), &Arr::of(vec![60.0, 98.0, 164.0]), U_6664, N_6665), &cl_6671, 0.35); L_6703.set(2, t36); };
        {  let t37 = self.f_mix_4(&self.f_M3_944(&Arr::of(vec![100.0, 92.0, 172.0]), &Arr::of(vec![60.0, 36.0, 88.0]), &Arr::of(vec![24.0, 36.0, 88.0]), U_6664, N_6665), &hc_6707, hz_6706); L_6703.set(3, t37); };
        {  let t38 = self.f_mix_4(&self.f_M3_944(&Arr::of(vec![132.0, 120.0, 196.0]), &Arr::of(vec![92.0, 52.0, 104.0]), &Arr::of(vec![36.0, 52.0, 116.0]), U_6664, N_6665), &hc_6707, hz_6706); L_6703.set(4, t38); };
        {  let t39 = self.f_mix_4(&L_6703.get(4), &self.f_M3_944(&Arr::of(vec![228.0, 236.0, 255.0]), &Arr::of(vec![255.0, 196.0, 132.0]), &Arr::of(vec![164.0, 228.0, 255.0]), U_6664, N_6665), m::min(1.0, ((0.35 + (0.5 * sh_6704)) + fl_6708))); L_6703.set(5, t39); };
        r_5_9357 = (0.6 * (1.0 - sh_6704));;
        {  let t40 = self.f_mix_4(&self.f_M3_944(&Arr::of(vec![120.0, 168.0, 224.0]), &Arr::of(vec![92.0, 76.0, 144.0]), &Arr::of(vec![40.0, 82.0, 156.0]), U_6664, N_6665), &hc_6707, hz_6706); L_6703.set(6, t40); };
        {  let t41 = self.f_mix_4(&self.f_M3_944(&Arr::of(vec![168.0, 216.0, 244.0]), &Arr::of(vec![184.0, 124.0, 164.0]), &Arr::of(vec![72.0, 136.0, 200.0]), U_6664, N_6665), &hc_6707, (hz_6706 + (r_5_9357 * 0.2))); L_6703.set(7, t41); };
        {  let t42 = self.f_mix_4(&self.f_mix_4(&self.f_M3_944(&Arr::of(vec![232.0, 250.0, 255.0]), &Arr::of(vec![255.0, 204.0, 144.0]), &Arr::of(vec![144.0, 216.0, 252.0]), U_6664, N_6665), &L_6703.get(7), r_5_9357), &Arr::of(vec![255.0, 255.0, 255.0]), fl_6708); L_6703.set(8, t42); };
        {  let t43 = self.f_mix_4(&self.f_M3_944(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 228.0, 188.0]), &Arr::of(vec![196.0, 236.0, 255.0]), U_6664, N_6665), &L_6703.get(7), (r_5_9357 * 0.7)); L_6703.set(9, t43); };
        {  let t44 = self.f_mix_4(&L_6703.get(6), &self.f_M3_944(&Arr::of(vec![76.0, 124.0, 200.0]), &Arr::of(vec![60.0, 44.0, 108.0]), &Arr::of(vec![20.0, 48.0, 112.0]), U_6664, N_6665), 0.7); L_6703.set(10, t44); };
        {  let t45 = self.f_mix_4(&self.f_M3_944(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![244.0, 212.0, 224.0]), &Arr::of(vec![184.0, 212.0, 252.0]), U_6664, N_6665), &L_6703.get(4), 0.08); S_6649.capn_.set(t45); };
        cal_6709 = {  let t46 = S_6649.d[14].get(); let t47 = (t46 + dt_6651); S_6649.d[14].set(t47); t47 };
        crack_6710 = (if (cal_6709 < 2.2) { (cal_6709 / 2.2) } else { 0.0 });
        fall_6711 = (if ((cal_6709 > 2.2) && (cal_6709 < 4.0)) { ((14.0 * (cal_6709 - 2.2)) * (cal_6709 - 2.2)) } else { 0.0 });
        if (cal_6709 < 60.0) {
            S_6649.d[13].set((if (cal_6709 < 2.2) { S_6649.d[13].get() } else { (if (cal_6709 < 20.0) { 6.0 } else { m::max(0.0, (6.0 - ((cal_6709 - 20.0) * 0.25))) }) }));;
        }
        self.f_landPx_926(&S_6649, S_6649.d[13].get(), crack_6710, fall_6711);
        q_6_9351 = S_6649.fc_.get();;
        {  let t48 = self.f_mix_4(&self.f_M3_944(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 240.0, 224.0]), &Arr::of(vec![212.0, 236.0, 255.0]), U_6664, N_6665), &cl_6671, 0.06); q_6_9351.wh_.set(t48); };
        {  let t49 = self.f_mix_4(&q_6_9351.wh_.get(), &wt_6675, 0.35); q_6_9351.hs_.set(t49); };
        {  let t50 = self.f_mix_4(&cl_6671, &Arr::of(vec![232.0, 248.0, 255.0]), (0.6 - (0.15 * N_6665))); q_6_9351.rn_.set(t50); };
        {  let t51 = self.f_mix_4(&Arr::of(vec![191.0, 232.0, 255.0]), &Arr::of(vec![255.0, 224.0, 160.0]), U_6664); q_6_9351.gd_.set(t51); };
        q_6_9351.lc_.set(self.g_LC_6169.clone());;
        self.f_falls_936(&S_6649, pour_6681, (if ((frz_6678 < 0.3) && (slu_6679 < 0.5)) { (0.8 * (1.0 - (fog_6689 * 0.4))) } else { 0.0 }), &q_6_9351, t_6661);
        if (slu_6679 > 0.05) {
            self.f_icicles_937(&S_6649, slu_6679, &q_6_9351, t_6661);
        }
        S_6649.bg_.r().put(&self.g_fb_5, f64::NAN);
        {  let t52 = S_6649.d[6].get(); let t53 = (t52 + (dt_6651 * (((4.0 + (9.0 * w_6662.get(2))) + (18.0 * sto_6688)) + (5.0 * pour_6681)))); S_6649.d[6].set(t53);  };
        r_6_9358 = S_6649.wc_.get();;
        r_6_9358.amp_.set(((am_6686 * (1.0 - (0.92 * frz_6678))) * (0.9 + (0.1 * m::sin((t_6661 * 0.5))))));;
        r_6_9358.wt_.set(wt_6675.clone());;
        {  let t54 = self.f_mix_4(&wt_6675, &ct_6669, 0.5); r_6_9358.deep_.set(t54); };
        {  let t55 = self.f_mix_4(&cl_6671, &Arr::of(vec![255.0, 255.0, 255.0]), 0.35); r_6_9358.wc_.set(t55); };
        {  let t56 = self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![196.0, 244.0, 255.0]), (dark_6667 * 0.5)); r_6_9358.cg_.set(t56); };
        r_6_9358.gl_.set(((((0.62 + (0.3 * N_6665)) * cz_6682) * (1.0 - (0.35 * frz_6678))) * (1.0 - (0.4 * sto_6688))));;
        r_6_9358.sg_.set((U_6664 * sun_6698));;
        r_6_9358.sx_.set(sx_6696);;
        r_6_9358.frz_.set(frz_6678);;
        r_6_9358.slu_.set(slu_6679);;
        r_6_9358.snow_.set(snow_6677);;
        {  let t57 = self.f_mix_4(&S_6649.capn_.get(), &cm_6670, 0.1); r_6_9358.i1_.set(t57); };
        {  let t58 = self.f_mix_4(&self.f_mix_4(&wt_6675, &S_6649.capn_.get(), 0.6), &cm_6670, 0.2); r_6_9358.i2_.set(t58); };
        r_6_9358.ring_.set((if ((cal_6709 > 3.3) && (cal_6709 < 10.0)) { ((cal_6709 - 3.3) * 21.0) } else { 0.0 }));;
        {  let t59 = ((1.0 - self.f_s01_907_4(cal_6709, 5.5, 10)) * (1.0 - (0.8 * frz_6678))); r_6_9358.ra_.set(t59); };
        self.f_lakePx_927(&S_6649, &r_6_9358);
        if ((w_6662.get(2) + sto_6688) > 0.05) {
            self.f_crests_928(&S_6649, self.f_clamp_2_2(((w_6662.get(2) * 0.7) + (sto_6688 * 1.1)), 0, 1.1), &q_6_9351.wh_.get(), &q_6_9351.rn_.get(), t_6661);
        }
        if ((cal_6709 > 3.1) && (cal_6709 < 5.4)) {
            u_4_9365 = (cal_6709 - 3.1);;
            i_6_9326 = 0;;
            'l9: while (i_6_9326 < 26) {
                a_6_9342 = (14.0 + (16.0 * self.f_hsh_84_1(((i_6_9326 as f64) * 3.3))));;
                x_4_9369 = (103.0 + (((self.f_hsh_84_1(((i_6_9326 as f64) * 1.9)) - 0.62) * 30.0) * u_4_9365));;
                y_3_9334 = ((((44 + 1) as f64) - (a_6_9342 * u_4_9365)) + ((17.0 * u_4_9365) * u_4_9365));;
                if (y_3_9334 < ((44 + 1) as f64)) {
                    self.f_px_20_5(x_4_9369, y_3_9334, &q_6_9351.wh_.get(), 1);
                    if ((i_6_9326 % 3) == 0) {
                        self.f_px_20_5(x_4_9369, (y_3_9334 + 1.0), &q_6_9351.rn_.get(), 1);
                    }
                }
                i_6_9326 = i_6_9326 + 1;
            }
        }
        if (((cal_6709 > 3.6) && (cal_6709 < 40.0)) && (frz_6678 < 0.5)) {
            i_7_9327 = 0;;
            'l10: while (i_7_9327 < 3) {
                u_5_9366 = (cal_6709 - 3.6);;
                j_4_9362 = 0.max((i32f((vg(&([6.0, 4.0, 3.0]), i_7_9327) - (u_5_9366 / 6.5))) | i32i(0)));;
                x_5_9370 = i64f(m::round((((98 - (i_7_9327 * 5)) as f64) - ((1.0 - m::exp(((-u_5_9366) * 0.12))) * ((18 + (i_7_9327 * 11)) as f64)))));;
                y_4_9335 = (((44 + 3) + (i_7_9327 * 3)) + (if (m::sin(((t_6661 * 1.6) + ((i_7_9327 * 2) as f64))) > 0.3) { 1 } else { 0 }));;
                if (j_4_9362 > 1) {
                    self.f_hl_24_1(x_5_9370, y_4_9335, j_4_9362, &L_6703.get(8), 1);
                    if (j_4_9362 > 3) {
                        self.f_hl_24_1((x_5_9370 + 1), (y_4_9335 - 1), (j_4_9362 - 2), &L_6703.get(9), 1);
                    }
                    self.f_hl_24_2(x_5_9370, (y_4_9335 + 1), j_4_9362, &L_6703.get(6), 0.8);
                }
                i_7_9327 = i_7_9327 + 1;
            }
        }
        self.f_ringsPx_934(&S_6649, dt_6651, &r_6_9358.wc_.get(), 0.8);
        i_8_9328 = i64f(m::floor((t_6661 / 3.1)));;
        if (((((frz_6678 < 0.2) && !((sc_6660 > 4.0) && (sc_6660 < 9.0))) && (sc_6660 != 11.0)) && (sc_6660 != 2.0)) && (i_8_9328 != i64f(m::floor(((t_6661 - dt_6651) / 3.1))))) {
            self.f_ringAt_933(&S_6649, (24.0 + (self.f_hsh_84_0(i_8_9328) * 60.0)), (46.0 + (self.f_hsh_84_1(((i_8_9328 as f64) * 2.3)) * 10.0)));
        }
        if (fog_6689 > 0.02) {
            y_5_9336 = 0;;
            'l11: while (y_5_9336 < 64) {
                S_6649.al_.r().set(y_5_9336, ((fog_6689 * (if (y_5_9336 < 14) { 0.0 } else { (if (y_5_9336 < 32) { (0.08 + (((y_5_9336 - 14) as f64) * 0.02)) } else { (if (y_5_9336 < 48) { (0.78 - (((y_5_9336 - 32) as f64) * 0.014)) } else { (0.42 - (((y_5_9336 - 48) as f64) * 0.012)) }) }) })) * (1.0 - (0.35 * open_6692))));;
                y_5_9336 = y_5_9336 + 1;
            }
            self.f_mistPx_938(&S_6649.oc_.get(), &va_6672, &S_6649.al_.get(), (i32f(((-t_6661) * 4.0)) | i32i(0)));
        }
        r_7_9359 = S_6649.sc2_.get();;
        r_7_9359.gl_.set(gr_6674.clone());;
        {  let t60 = self.f_mix_4(&gr_6674, &wt_6675, 0.7); r_7_9359.gd_.set(t60); };
        {  let t61 = self.f_mix_4(&gr_6674, &cl_6671, 0.22); r_7_9359.lt_.set(t61); };
        {  let t62 = self.f_mix_4(&gr_6674, &wt_6675, 0.32); r_7_9359.dp_.set(t62); };
        {  let t63 = self.f_mix_4(&gr_6674, &self.f_M3_944(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 200.0, 144.0]), &Arr::of(vec![144.0, 232.0, 255.0]), U_6664, N_6665), ((0.42 * sh_6704) + 0.1)); r_7_9359.rim_.set(t63); };
        r_7_9359.w1_.set(S_6649.capn_.get());;
        {  let t64 = self.f_mix_4(&S_6649.capn_.get(), &wt_6675, 0.25); r_7_9359.w2_.set(t64); };
        {  let t65 = self.f_mix_4(&S_6649.capn_.get(), &gr_6674, 0.3); r_7_9359.s1_.set(t65); };
        {  let t66 = self.f_mix_4(&wt_6675, &gr_6674, 0.4); r_7_9359.s2_.set(t66); };
        self.f_slopePx_929(&S_6649, &r_7_9359);
        {  let t67 = self.f_mix_4(&self.f_mix_4(&self.f_M3_944(&Arr::of(vec![72.0, 176.0, 136.0]), &Arr::of(vec![100.0, 128.0, 124.0]), &Arr::of(vec![56.0, 160.0, 156.0]), U_6664, N_6665), &gr_6674, 0.25), &cm_6670, (0.15 * m::min(1.0, ov_6683))); r_7_9359.st_.set(t67); };
        {  let t68 = self.f_mix_4(&r_7_9359.st_.get(), &self.f_M3_944(&Arr::of(vec![44.0, 108.0, 144.0]), &Arr::of(vec![48.0, 44.0, 92.0]), &Arr::of(vec![16.0, 44.0, 96.0]), U_6664, N_6665), 0.5); r_7_9359.sd_.set(t68); };
        {  let t69 = self.f_mix_4(&gr_6674, &cm_6670, 0.5); r_7_9359.lb_.set(t69); };
        r_7_9359.lm_.set(((((0.86 * D_6663) + (0.72 * U_6664)) + (0.62 * N_6665)) - (0.12 * m::min(1.0, ov_6683))));;
        r_7_9359.gw_.set((((0.16 * D_6663) + (0.6 * U_6664)) + (0.8 * N_6665)));;
        r_7_9359.droop_.set((pour_6681 + slu_6679));;
        wv_6712 = ((((t_6661 % 9.0) / 5.0) * 90.0) + 50.0);
        if (snow_6677 < 0.6) {
            i_9_9329 = 0;;
            'l12: while (i_9_9329 < S_6649.moss_.r().len()) {
                q_7_9352 = S_6649.moss_.r().get(i_9_9329);;
                a_7_9343 = (m::max(0.0, (1.0 - (m::abs((q_7_9352[0] - wv_6712)) / 16.0))) * (1.0 - snow_6677));;
                self.f_px_20_0(q_7_9352[0], q_7_9352[1], &self.f_mix_4(&self.g_LC_6169.atf(q_7_9352[2]).get(1), &Arr::of(vec![255.0, 255.0, 255.0]), (0.3 * a_7_9343)), (((0.35 + (0.25 * N_6665)) + (0.6 * a_7_9343)) * (1.0 - snow_6677)));
                i_9_9329 = i_9_9329 + 1;
            }
        }
        i_10_9330 = 0;;
        'l13: while (i_10_9330 < self.g_LIL_6168.len()) {
            q_8_9353 = self.g_LIL_6168.get(i_10_9330);;
            a_8_9344 = self.f_clamp_2_0((((((self.f_val_908(&self.g_OP_6160, &w_6662) + (q_8_9353[5] * 0.6)) - 0.1) - ((0.62 * S_6649.shd_.r().getf(q_8_9353[0])) * ((if (w_6662.get(1) > 0.3) { 1 } else { 0 }) as f64))) + ((0.34 * m::max(0.0, (1.0 - (m::abs((q_8_9353[0] - wv_6712)) / 18.0)))) * ((if (((late_6666 && (snow_6677 < 0.3)) && (pour_6681 < 0.3)) && (hail_6680 < 0.3)) { 1 } else { 0 }) as f64))) - (0.12 * m::sin(((t_6661 * 0.4) + ((i_10_9330 as f64) * 2.4))))), 0, 1);;
            { let t70 = S_6649.op_.get(); let t71 = i_10_9330; let t72 = t70.get(t71); let t73 = (t72 + self.f_clamp_2_1((a_8_9344 - S_6649.op_.r().get(i_10_9330)), ((-0.45) * dt_6651), (0.45 * dt_6651))); t70.set(t71, t73);  };
            a_9_9345 = m::max(0.0, (1.0 - (m::abs((q_8_9353[0] - wv_6712)) / 20.0)));;
            a_10_9346 = (0.3 + (0.7 * a_9_9345));;
            a_10_9346 = (a_10_9346 * (0.25 + (0.75 * S_6649.op_.r().get(i_10_9330))));;
            if (el_6690 > 0.1) {
                a_10_9346 = m::min(1.0, (a_10_9346 + ((el_6690 * 0.4) * pulse_6701)));;
            }
            S_6649.lv_.r().set(i_10_9330, a_10_9346);;
            self.f_lily_930(&S_6649, i_10_9330, &r_7_9359, t_6661, wi_6685);
            i_10_9330 = i_10_9330 + 1;
        }
        if (fog_6689 > 0.02) {
            y_6_9337 = 0;;
            'l14: while (y_6_9337 < 64) {
                S_6649.al_.r().set(y_6_9337, (fog_6689 * (if (y_6_9337 < 40) { 0.0 } else { (0.4 * m::sin(((((y_6_9337 - 40) as f64) / 24.0) * 3.141592653589793))) })));;
                y_6_9337 = y_6_9337 + 1;
            }
            self.f_mistPx_938(&S_6649.od_.get(), &self.f_mix_4(&va_6672, &cl_6671, 0.3), &S_6649.al_.get(), (i32f(((-t_6661) * 7.0)) | i32i(0)));
        }
        if (first_6650 && tr(self.g_NP_6163.getf(sc_6660))) {
            i_11_9331 = 0;;
            'l15: while (i_11_9331 < 130) {
                self.f_spawn_931(&S_6649, i_11_9331, sc_6660, true);
                if ((S_6649.pk_.r().geti(i_11_9331) >= 0) && (S_6649.pk_.r().geti(i_11_9331) != 7)) {
                    S_6649.py_.r().set(i_11_9331, (-10.0 + (self.rng.next() * (S_6649.pg_.r().get(i_11_9331) + 8.0))));;
                }
                i_11_9331 = i_11_9331 + 1;
            }
            i_12_9332 = 0;;
            'l16: while (i_12_9332 < 90) {
                self.f_fallTick_932(&S_6649, 0.05, sc_6660);
                i_12_9332 = i_12_9332 + 1;
            }
        }
        self.f_fallTick_932(&S_6649, dt_6651, sc_6660);
        if tr(S_6649.d[15].get()) {
            self.f_fallPx_935(&S_6649, &S_6649.fc_.get());
        }
        self.f_calm_939(&S_6649);
    }

    fn f___frame_946(&self, op_6721: f64, t_6722: f64, dt_6723: f64, tod_6724: Sym, wx_6725: Sym, wind_6726: f64, page_6727: Sym, haze_6728: f64, lights_6729: bool, k_6730: f64, tt_6731: f64, p_6732: f64) {
        let mut o_6733: R<S0> = <R<S0>>::u();
        if (op_6721 == 9.0) {
            self.g___c_308.st_.set(R::new(S1 { ev_: JC::new(R::new(S2 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S3>>::u()), sp_cmt_: JC::new(<R<S4>>::u()) }));;
            return;
        }
        o_6733 = R::new(S0 { tod_: Cell::new(tod_6724), wx_: Cell::new(wx_6725), wind_: Cell::new(wind_6726), haze_: Cell::new(haze_6728), lights_: Cell::new(lights_6729), future_: Cell::new(wx_6725), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6727) });
        self.g___c_308.t_.set(t_6722);;
        self.g___c_308.dt_.set(dt_6723);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_942(&self.g___c_308, &o_6733);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: f64, a1_: f64) -> f64 {
        match f_ {
            65014 => self.rng.next(),
            _ => undef_fn(f_),
        }
    }
}
