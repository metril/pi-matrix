// Converted from the JS world "icemoon" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("icemoon.bin");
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
    sp_icem_: JC<R<S4>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { ev_: Ld::ld(r), wk_: Ld::ld(r), sp_icem_: Ld::ld(r) } } }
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
    /// sc0 since el clk gt kt ct wt fall dr ft fn cur rb rv kb kv rw kw mx my be dv sh pd live
    d: [Cell<f64>; 26],
    x: Extra<f64>,
    star_: JC<Arr<R<S9>>>,
    nz_: JC<Ta<f32>>,
    wd_: JC<Ta<f32>>,
    st_: JC<Ta<f32>>,
    sy_: JC<Ta<i16>>,
    by_: JC<Ta<i16>>,
    fy_: JC<Ta<i16>>,
    fr_: JC<Ta<i16>>,
    syn_: JC<Ta<i16>>,
    byn_: JC<Ta<i16>>,
    lit_: JC<Ta<i8>>,
    pl_: JC<Ta<u8>>,
    ic_: JC<Ta<f32>>,
    ck_: JC<Arr<Arr<f64>>>,
    tr_: JC<Arr<Arr<[f64; 4]>>>,
    pn_: JC<Arr<[f64; 8]>>,
    tx_: JC<Ta<u8>>,
    sc_: JC<Ta<u8>>,
    id_: JC<Ta<u8>>,
    tp_: JC<Ta<u8>>,
    tn_: JC<Ta<f32>>,
    gw_: JC<Ta<f32>>,
    gr_: JC<Ta<f32>>,
    lf_: JC<Ta<f32>>,
    mo_: JC<Arr<Arr<f64>>>,
    v_: JC<Ta<f64>>,
    vg_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    wg_: JC<Ta<f64>>,
    dw_: JC<Ta<f64>>,
    pc_: JC<Arr<Arr<f64>>>,
    ri_: JC<Ta<u8>>,
    ro_: JC<Ta<u8>>,
    pt_: JC<Arr<R<S14>>>,
    bb_: JC<Arr<R<S15>>>,
    db_: JC<Arr<R<S16>>>,
    q_: JC<R<S10>>,
    op_: JC<Arr<f64>>,
    z_: JC<R<S8>>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), star_: Ld::ld(r), nz_: Ld::ld(r), wd_: Ld::ld(r), st_: Ld::ld(r), sy_: Ld::ld(r), by_: Ld::ld(r), fy_: Ld::ld(r), fr_: Ld::ld(r), syn_: Ld::ld(r), byn_: Ld::ld(r), lit_: Ld::ld(r), pl_: Ld::ld(r), ic_: Ld::ld(r), ck_: Ld::ld(r), tr_: Ld::ld(r), pn_: Ld::ld(r), tx_: Ld::ld(r), sc_: Ld::ld(r), id_: Ld::ld(r), tp_: Ld::ld(r), tn_: Ld::ld(r), gw_: Ld::ld(r), gr_: Ld::ld(r), lf_: Ld::ld(r), mo_: Ld::ld(r), v_: Ld::ld(r), vg_: Ld::ld(r), w_: Ld::ld(r), wg_: Ld::ld(r), dw_: Ld::ld(r), pc_: Ld::ld(r), ri_: Ld::ld(r), ro_: Ld::ld(r), pt_: Ld::ld(r), bb_: Ld::ld(r), db_: Ld::ld(r), q_: Ld::ld(r), op_: Ld::ld(r), z_: Ld::ld(r) } } }
static K_S4: [Sym; 26] = [Sym(139), Sym(140), Sym(141), Sym(142), Sym(143), Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164)];
#[inline] fn K_S4_(k: Sym) -> Option<usize> { match k.0 { 139 => Some(0), 140 => Some(1), 141 => Some(2), 142 => Some(3), 143 => Some(4), 144 => Some(5), 145 => Some(6), 146 => Some(7), 147 => Some(8), 148 => Some(9), 149 => Some(10), 150 => Some(11), 151 => Some(12), 152 => Some(13), 153 => Some(14), 154 => Some(15), 155 => Some(16), 156 => Some(17), 157 => Some(18), 158 => Some(19), 159 => Some(20), 160 => Some(21), 161 => Some(22), 162 => Some(23), 163 => Some(24), 164 => Some(25), _ => None } }
impl S4 {
    fn dg(&self, k: Sym) -> f64 { match K_S4_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S4_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S5 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S1>>,
    s_: JC<R<S18>>,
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
    r1_: JC<Arr<f64>>,
    r2_: JC<Arr<f64>>,
    r3_: JC<Arr<f64>>,
    k0_: JC<Arr<f64>>,
    k1_: JC<Arr<f64>>,
    k2_: JC<Arr<f64>>,
    k3_: JC<Arr<f64>>,
    g0_: JC<Arr<f64>>,
    g1_: JC<Arr<f64>>,
    g2_: JC<Arr<f64>>,
    g3_: JC<Arr<f64>>,
    g4_: JC<Arr<f64>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { r1_: Ld::ld(r), r2_: Ld::ld(r), r3_: Ld::ld(r), k0_: Ld::ld(r), k1_: Ld::ld(r), k2_: Ld::ld(r), k3_: Ld::ld(r), g0_: Ld::ld(r), g1_: Ld::ld(r), g2_: Ld::ld(r), g3_: Ld::ld(r), g4_: Ld::ld(r) } } }
pub struct S9 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    b_: Cell<f64>,
    p_: Cell<f64>,
    big_: Cell<bool>,
    c_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { x_: Ld::ld(r), y_: Ld::ld(r), b_: Ld::ld(r), p_: Ld::ld(r), big_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S10 {
    gl_: JC<Arr<f64>>,
    lw_: JC<Arr<f64>>,
    sh_: Cell<f64>,
    add_: Cell<f64>,
    under_: Cell<f64>,
    snow_: Cell<f64>,
    fla_: Cell<f64>,
    top_: Cell<f64>,
    deep_: Cell<f64>,
    sl_: Cell<f64>,
    shf_: Cell<f64>,
    dim_: Cell<f64>,
    wc_: JC<Arr<f64>>,
    wa_: Cell<f64>,
    rc_: JC<Arr<f64>>,
    ra_: Cell<f64>,
    ft_: Cell<f64>,
    k1_: JC<Arr<f64>>,
    k2_: JC<Arr<f64>>,
    h1_: JC<Arr<f64>>,
    h2_: JC<Arr<f64>>,
    hot_: JC<Arr<f64>>,
    x1_: JC<Arr<f64>>,
    x2_: JC<Arr<f64>>,
    w1_: JC<Arr<f64>>,
    w2_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    s2_: JC<Arr<f64>>,
    wh_: JC<Arr<f64>>,
    h2w_: JC<Arr<f64>>,
    br_: JC<Arr<f64>>,
    br2_: JC<Arr<f64>>,
    gl2_: JC<Arr<f64>>,
    sl1_: JC<Arr<f64>>,
    sl2_: JC<Arr<f64>>,
    lk1_: JC<Arr<f64>>,
    lk2_: JC<Arr<f64>>,
    m0_: JC<Arr<f64>>,
    m1_: JC<Arr<f64>>,
    m2_: JC<Arr<f64>>,
    cab_: JC<Arr<f64>>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { gl_: Ld::ld(r), lw_: Ld::ld(r), sh_: Ld::ld(r), add_: Ld::ld(r), under_: Ld::ld(r), snow_: Ld::ld(r), fla_: Ld::ld(r), top_: Ld::ld(r), deep_: Ld::ld(r), sl_: Ld::ld(r), shf_: Ld::ld(r), dim_: Ld::ld(r), wc_: Ld::ld(r), wa_: Ld::ld(r), rc_: Ld::ld(r), ra_: Ld::ld(r), ft_: Ld::ld(r), k1_: Ld::ld(r), k2_: Ld::ld(r), h1_: Ld::ld(r), h2_: Ld::ld(r), hot_: Ld::ld(r), x1_: Ld::ld(r), x2_: Ld::ld(r), w1_: Ld::ld(r), w2_: Ld::ld(r), s1_: Ld::ld(r), s2_: Ld::ld(r), wh_: Ld::ld(r), h2w_: Ld::ld(r), br_: Ld::ld(r), br2_: Ld::ld(r), gl2_: Ld::ld(r), sl1_: Ld::ld(r), sl2_: Ld::ld(r), lk1_: Ld::ld(r), lk2_: Ld::ld(r), m0_: Ld::ld(r), m1_: Ld::ld(r), m2_: Ld::ld(r), cab_: Ld::ld(r) } } }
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
static K_S12: [Sym; 3] = [Sym(165), Sym(166), Sym(167)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 165 => Some(0), 166 => Some(1), 167 => Some(2), _ => None } }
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
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    k_: Cell<f64>,
    on_: Cell<f64>,
    vy_: Cell<f64>,
    a_: Cell<f64>,
    g_: Cell<f64>,
    b_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), k_: Ld::ld(r), on_: Ld::ld(r), vy_: Ld::ld(r), a_: Ld::ld(r), g_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S15 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    on_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S16 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    l_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), l_: Ld::ld(r) } } }
pub struct S17 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(133), Sym(168), Sym(169), Sym(134), Sym(170), Sym(132), Sym(171), Sym(135), Sym(172), Sym(131), Sym(173), Sym(130)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 168 => Some(1), 169 => Some(2), 134 => Some(3), 170 => Some(4), 132 => Some(5), 171 => Some(6), 135 => Some(7), 172 => Some(8), 131 => Some(9), 173 => Some(10), 130 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> f64 { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S6>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S12>,
    g_SKY_KEYS_85: Arr<R<S13>>,
    g_WFLOOR_300: Cell<f64>,
    g___c_308: R<S5>,
    g_IX_6134: R<S17>,
    g_PAL_6135: Arr<Arr<Arr<[f64; 3]>>>,
    g_SHV_6136: Arr<f64>,
    g_GB_6137: Arr<f64>,
    g_GP_6138: Arr<f64>,
    g_CUR_6139: Arr<f64>,
    g_NA_6140: Arr<f64>,
    g_NO_6141: Arr<f64>,
    g_SWM_6142: Arr<f64>,
    g_SX_6143: Arr<[f64; 2]>,
    g_BX_6144: Arr<[f64; 2]>,
    g_FX_6145: Arr<[f64; 2]>,
    g_FAR_6146: Arr<[f64; 2]>,
    g_CH_6148: Arr<[f64; 6]>,
    g_CR_6150: Arr<[f64; 5]>,
    g_LENS_6151: Arr<[f64; 5]>,
    g_CRX_6152: [f64; 3],
    g_SHF_6153: Arr<[f64; 2]>,
    g_BRI_6154: Arr<[f64; 2]>,
    g_BLK_6155: Arr<f64>,
    g_JH_6166: [f64; 7],
    g_FALL_6194: Arr<[f64; 2]>,
}
impl Core for W {
    const ID: &'static str = "icemoon";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_IX_6134: Ld::ld(r), g_PAL_6135: Ld::ld(r), g_SHV_6136: Ld::ld(r), g_GB_6137: Ld::ld(r), g_GP_6138: Ld::ld(r), g_CUR_6139: Ld::ld(r), g_NA_6140: Ld::ld(r), g_NO_6141: Ld::ld(r), g_SWM_6142: Ld::ld(r), g_SX_6143: Ld::ld(r), g_BX_6144: Ld::ld(r), g_FX_6145: Ld::ld(r), g_FAR_6146: Ld::ld(r), g_CH_6148: Ld::ld(r), g_CR_6150: Ld::ld(r), g_LENS_6151: Ld::ld(r), g_CRX_6152: Ld::ld(r), g_SHF_6153: Ld::ld(r), g_BRI_6154: Ld::ld(r), g_BLK_6155: Ld::ld(r), g_JH_6166: Ld::ld(r), g_FALL_6194: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_954(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut c_2_6880: Arr<f64> = <Arr<f64>>::u();
        c_2_6880 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_6880.get(0));
        g_341 = self.f_lin_9(c_2_6880.get(1));
        b_342 = self.f_lin_9(c_2_6880.get(2));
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
        let mut l_2_6881: f64 = f64::NAN;
        let mut m_2_6882: f64 = f64::NAN;
        let mut s_2_6883: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6881 = ((l_347 * l_347) * l_347);;
        m_2_6882 = ((m_348 * m_348) * m_348);;
        s_2_6883 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6881) - (3.3077115913 * m_2_6882)) + (0.2309699292 * s_2_6883))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6881) + (2.6097574011 * m_2_6882)) - (0.3413193965 * s_2_6883))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6881) - (0.7034186147 * m_2_6882)) + (1.707614701 * s_2_6883))) as f64)]);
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

    fn f_wk_88(&self, c_813: &R<S5>, o_814: &R<S0>) -> R<S7> {
        let mut s_815: R<S3> = <R<S3>>::u();
        let mut T_816: R<S11> = <R<S11>>::u();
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

    fn f_mkStars_623(&self, n_4172: i64, y1_4173: i64, seed_4174: i64) -> Arr<R<S9>> {
        let mut r_4175: RngF = <RngF>::u();
        let mut a_4176: Arr<R<S9>> = <Arr<R<S9>>>::u();
        let mut i_4177: i64 = 0;
        r_4175 = RngF::of((seed_4174 as f64));
        a_4176 = Arr::<R<S9>>::of(vec![]);
        i_4177 = 0;;
        'l1: while (i_4177 < n_4172) {
            let _ = a_4176.clone().push({ let t0: f64 = (i64f(m::floor((r_4175.clone().next() * 128.0))) as f64); let t1: f64 = (i64f(m::floor((r_4175.clone().next() * (y1_4173 as f64)))) as f64); let t2: f64 = (0.45 + (r_4175.clone().next() * 0.55)); let t3: f64 = (r_4175.clone().next() * 6.28); let t4: bool = (r_4175.clone().next() > 0.88); let t5: f64 = r_4175.clone().next(); R::new(S9 { x_: Cell::new(t0), y_: Cell::new(t1), b_: Cell::new(t2), p_: Cell::new(t3), big_: Cell::new(t4), c_: Cell::new(t5) }) });
            i_4177 = i_4177 + 1;
        }
        return a_4176.clone();
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_7026: f64 = f64::NAN;
        n_2_7026 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7026 - (i64f(m::floor(n_2_7026)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_7026: f64 = f64::NAN;
        n_2_7026 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7026 - (i64f(m::floor(n_2_7026)) as f64));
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
        let mut xf_2_8220: f64 = f64::NAN;
        let mut yf_2_8222: f64 = f64::NAN;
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
                    xf_2_8220 = ((xf_4116 * xf_4116) * (3.0 - (2.0 * xf_4116)));;
                    yf_2_8222 = ((yf_4117 * yf_4117) * (3.0 - (2.0 * yf_4117)));;
                    a_4120 = self.f_hsh_84_0((((xi_4114 + (yi_4115 * 57)) + seed_4098) + (o_4104 * 991)));
                    b_4121 = self.f_hsh_84_1((((x2_4118 + ((yi_4115 * 57) as f64)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    c_4122 = self.f_hsh_84_1(((((xi_4114 as f64) + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    d_4123 = self.f_hsh_84_1((((x2_4118 + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    v_4108 = (v_4108 + (am_4109 * (((a_4120 + ((b_4121 - a_4120) * xf_2_8220)) + ((c_4122 - a_4120) * yf_2_8222)) + (((((a_4120 - b_4121) - c_4122) + d_4123) * xf_2_8220) * yf_2_8222))));;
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

    fn f_poly_904(&self, P_6205: &Arr<[f64; 2]>, x_6206: i64) -> f64 {
        let mut i_6207: i64 = 0;
        i_6207 = 1;
        'l1: while (i_6207 < P_6205.len()) {
            if ((x_6206 as f64) <= P_6205.at(i_6207)[0]) {
                return (P_6205.at((i_6207 - 1))[1] + (((P_6205.at(i_6207)[1] - P_6205.at((i_6207 - 1))[1]) * ((x_6206 as f64) - P_6205.at((i_6207 - 1))[0])) / (P_6205.at(i_6207)[0] - P_6205.at((i_6207 - 1))[0])));
            }
            i_6207 = i_6207 + 1;
        }
        return P_6205.at((P_6205.len() - 1))[1];
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_bandTex_626(&self, seed_4202: i64, seq_4203: &Arr<f64>, wav_4204: i64, spots_4205: &Arr<[f64; 6]>) -> Ta<u8> {
        let mut n_4206: Ta<f32> = <Ta<f32>>::u();
        let mut t_4207: Ta<u8> = <Ta<u8>>::u();
        let mut x_4208: i64 = 0;
        let mut y_4209: i64 = 0;
        let mut v_4210: f64 = f64::NAN;
        let mut i_4211: f64 = f64::NAN;
        n_4206 = self.f_tile_617(seed_4202, 8, 5);
        t_4207 = Ta::<u8>::new(((256 * 64) as f64));
        y_4209 = 0;;
        'l1: while (y_4209 < 64) {
            x_4208 = 0;;
            'l2: while (x_4208 < 256) {
                v_4210 = (((y_4209 as f64) + ((n_4206.get(((y_4209 * 256) + x_4208)) - 0.5) * (wav_4204 as f64))) / 64.0);
                i_4211 = seq_4203.clone().get(self.f_clamp_2_1(i64f(m::floor((v_4210 * (seq_4203.len() as f64)))), 0, (seq_4203.len() - 1)));
                ({ let t1 = spots_4205.clone(); if t1.some() { t1 } else { Arr::<[f64; 6]>::of(vec![]) } }).for_each(|b0_: [f64; 6], b1_: i64| { let mut s_4212: [f64; 6] = b0_;         let mut a_4213: f64 = f64::NAN;
        let mut b_4214: f64 = f64::NAN;
        let mut q_4215: f64 = f64::NAN;
        a_4213 = (((x_4208 as f64) - s_4212[0]) / s_4212[2]);
        b_4214 = (((y_4209 as f64) - s_4212[1]) / s_4212[3]);
        q_4215 = ((a_4213 * a_4213) + (b_4214 * b_4214));
        if (q_4215 < 1.0) {
            i_4211 = (if (q_4215 < 0.45) { s_4212[4] } else { s_4212[5] });;
        }
 });
                t_4207.set(((y_4209 * 256) + x_4208), i_4211);;
                x_4208 = x_4208 + 1;
            }
            y_4209 = y_4209 + 1;
        }
        return t_4207.clone();
    }

    fn f_put_909(&self, x_6240: i64, y_6241: f64, k_6242: i64, id_6243: i64, t_6244: f64, S_6208: &R<S4>) {
        let mut i_6245: f64 = f64::NAN;
        if ((((x_6240 < 0) || (x_6240 > 127)) || (y_6241 < 0.0)) || (y_6241 > 63.0)) {
            return;
        }
        i_6245 = ((y_6241 * 128.0) + (x_6240 as f64));
        S_6208.sc_.r().setif(i_6245, k_6242);;
        S_6208.id_.r().setif(i_6245, id_6243);;
        S_6208.tn_.r().setf(i_6245, t_6244);;
    }

    fn f_build_906(&self, S_6208: &R<S4>) {
        let mut x_6209: i64 = 0;
        let mut y_6210: i64 = 0;
        let mut i_6211: i64 = 0;
        let mut q_6213: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut r_6214: f64 = f64::NAN;
        let mut u_6215: f64 = f64::NAN;
        let mut v_6216: f64 = f64::NAN;
        let mut w_6217: f64 = f64::NAN;
        let mut d_6218: f64 = f64::NAN;
        let mut d2_6219: f64 = f64::NAN;
        let mut e_6220: f64 = f64::NAN;
        let mut h_6221: f64 = f64::NAN;
        let mut n_6222: i64 = 0;
        let mut tx_6223: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_9170: i64 = 0;
        let mut x_3_9171: i64 = 0;
        let mut x_4_9172: i64 = 0;
        let mut x_5_9173: i64 = 0;
        let mut x_6_9174: i64 = 0;
        let mut x_7_9175: i64 = 0;
        let mut x_8_9176: i64 = 0;
        let mut u_3_9178: f64 = f64::NAN;
        let mut u_4_9179: f64 = f64::NAN;
        let mut u_5_9180: f64 = f64::NAN;
        let mut u_6_9181: f64 = f64::NAN;
        let mut u_7_9182: f64 = f64::NAN;
        let mut u_8_9183: f64 = f64::NAN;
        let mut q_2_9184: [f64; 6] = <[f64; 6]>::u();
        let mut q_3_9185: [f64; 5] = <[f64; 5]>::u();
        let mut q_4_9186: [f64; 6] = <[f64; 6]>::u();
        let mut q_5_9187: [f64; 5] = <[f64; 5]>::u();
        let mut i_2_9188: i64 = 0;
        let mut i_3_9189: i64 = 0;
        let mut i_4_9190: i64 = 0;
        let mut i_5_9191: i64 = 0;
        let mut y_2_9192: i64 = 0;
        let mut y_3_9193: f64 = f64::NAN;
        let mut y_4_9194: i64 = 0;
        let mut y_5_9195: i64 = 0;
        let mut y_6_9196: i64 = 0;
        let mut y_7_9197: i64 = 0;
        let mut d_3_9200: f64 = f64::NAN;
        let mut d_4_9201: i64 = 0;
        let mut d_5_9202: f64 = f64::NAN;
        let mut d_6_9203: f64 = f64::NAN;
        let mut e_3_9205: f64 = f64::NAN;
        let mut e_4_9206: f64 = f64::NAN;
        let mut e_5_9207: f64 = f64::NAN;
        let mut e_6_9208: f64 = f64::NAN;
        let mut v_3_9210: f64 = f64::NAN;
        let mut v_4_9211: f64 = f64::NAN;
        let mut v_5_9212: f64 = f64::NAN;
        let mut v_6_9213: f64 = f64::NAN;
        let mut v_7_9214: f64 = f64::NAN;
        let mut v_8_9215: f64 = f64::NAN;
        let mut w_3_9217: f64 = f64::NAN;
        let mut w_4_9218: f64 = f64::NAN;
        let mut w_5_9219: f64 = f64::NAN;
        let mut r_3_9221: f64 = f64::NAN;
        let mut r_4_9222: f64 = f64::NAN;
        let mut n_2_9224: i64 = 0;
        let mut n_3_9225: i64 = 0;
        let mut n_4_9226: i64 = 0;
        {  let t0 = self.f_mkStars_623(44, 15, 77); S_6208.star_.set(t0); };
        {  let t1 = self.f_tile_617(47, 9, 8); S_6208.nz_.set(t1); };
        {  let t2 = self.f_tile_617(29, 5, 6); S_6208.wd_.set(t2); };
        {  let t3 = self.f_tile_617(83, 14, 9); S_6208.st_.set(t3); };
        S_6208.sy_.set(Ta::<i16>::new(128.0));;
        S_6208.by_.set(Ta::<i16>::new(128.0));;
        S_6208.fy_.set(Ta::<i16>::new(128.0));;
        S_6208.fr_.set(Ta::<i16>::new(128.0));;
        S_6208.syn_.set(Ta::<i16>::new(128.0));;
        S_6208.byn_.set(Ta::<i16>::new(128.0));;
        S_6208.lit_.set(Ta::<i8>::new(128.0));;
        S_6208.pl_.set(Ta::<u8>::new(128.0));;
        x_6209 = 0;;
        'l1: while (x_6209 < 128) {
            { let t4 = S_6208.sy_.get(); let t5 = x_6209; let t6 = i64f(m::round(self.f_poly_904(&self.g_SX_6143, x_6209))); t4.seti(t5, t6); };
            { let t7 = S_6208.by_.get(); let t8 = x_6209; let t9 = i64f(m::round(self.f_poly_904(&self.g_BX_6144, x_6209))); t7.seti(t8, t9); };
            { let t10 = S_6208.fy_.get(); let t11 = x_6209; let t12 = i64f(m::round((self.f_poly_904(&self.g_FX_6145, x_6209) + (0.7 * m::sin(((x_6209 as f64) * 0.5)))))); t10.seti(t11, t12); };
            { let t13 = S_6208.fr_.get(); let t14 = x_6209; let t15 = i64f(m::round(self.f_poly_904(&self.g_FAR_6146, x_6209))); t13.seti(t14, t15); };
            S_6208.pl_.r().seti(x_6209, (if (x_6209 < 25) { 0 } else { (if (x_6209 < 60) { 1 } else { (if (x_6209 < 111) { 2 } else { 3 }) }) }));;
            u_6215 = (self.f_poly_904(&self.g_SX_6143, 127.min((x_6209 + 1))) - self.f_poly_904(&self.g_SX_6143, 0.max((x_6209 - 1))));;
            S_6208.lit_.r().seti(x_6209, (if (u_6215 < (-0.3)) { 1 } else { (if (u_6215 > 0.3) { (-1) } else { 0 }) }));;
            x_6209 = x_6209 + 1;
        }
        S_6208.ic_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        q_6213 = Arr::<[f64; 3]>::of(vec![]);;
        i_6211 = 0;;
        'l2: while (i_6211 < 13) {
            let _ = q_6213.clone().push([((((i_6211 as f64) * 10.5) + (self.f_hsh_84_1((((i_6211 as f64) * 3.7) + 1.0)) * 7.0)) - 3.0), (15.0 + (self.f_hsh_84_1((((i_6211 as f64) * 5.9) + 2.0)) * 15.0)), vg(&([-1.0, 0.7, (-0.3), 1.0, (-0.7), 0.3]), (i_6211 % 6))]);
            i_6211 = i_6211 + 1;
        }
        y_6210 = 6;;
        'l3: while (y_6210 < 40) {
            x_2_9170 = 0;;
            'l4: while (x_2_9170 < 128) {
                d_6218 = { let a_ = 1000000000.0; d2_6219 = a_; a_ };;
                e_6220 = 0.0;;
                i_2_9188 = 0;;
                'l5: while (i_2_9188 < q_6213.len()) {
                    u_3_9178 = ((((x_2_9170 as f64) - q_6213.at(i_2_9188)[0]) * 0.62) + (((y_6210 as f64) - q_6213.at(i_2_9188)[1]) * 0.35));;
                    v_6216 = ((y_6210 as f64) - q_6213.at(i_2_9188)[1]);;
                    w_6217 = ((u_3_9178 * u_3_9178) + (v_6216 * v_6216));;
                    if (w_6217 < d_6218) {
                        d2_6219 = d_6218;;
                        d_6218 = w_6217;;
                        e_6220 = q_6213.at(i_2_9188)[2];;
                    } else {
                        if (w_6217 < d2_6219) {
                            d2_6219 = w_6217;;
                        }
                    }
                    i_2_9188 = i_2_9188 + 1;
                }
                S_6208.ic_.r().set(((y_6210 * 128) + x_2_9170), e_6220);;
                x_2_9170 = x_2_9170 + 1;
            }
            y_6210 = y_6210 + 1;
        }
        {  let t16 = Arr::of(self.g_CRX_6152.to_vec()).map(|b0_: f64, b1_: i64| -> Arr<f64> { let mut x0_6225: f64 = b0_; let mut n_6226: i64 = b1_;         let mut a_6227: Arr<f64> = <Arr<f64>>::u();
        let mut x_6228: f64 = f64::NAN;
        let mut y_6229: i64 = 0;
        a_6227 = Arr::<f64>::of(vec![]);
        x_6228 = x0_6225;
        y_6229 = 0;;
        'l6: while (y_6229 < 40) {
            let _ = a_6227.push(x_6228);
            if (y_6229 > 11) {
                x_6228 = (x_6228 + vg(&([0.0, 1.0, 0.0, -1.0, -1.0, 0.0, 1.0, 0.0]), (i32i(((y_6229 * 5) + (n_6226 * 3))) & i32i(7))));;
            }
            y_6229 = y_6229 + 1;
        }
        return a_6227.clone();
 }); S_6208.ck_.set(t16); };
        {  let t17 = (Arr::<Arr<Arr<f64>>>::of(vec![Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![8.0, 14.0, 12.0, 19.0, 19.0, 18.0, 22.0, 23.0, 30.0, 21.0, 34.0, 25.0, 41.0, 24.0]), Arr::<f64>::of(vec![22.0, 23.0, 25.0, 27.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![66.0, 14.0, 70.0, 19.0, 78.0, 18.0, 82.0, 23.0, 91.0, 21.0, 95.0, 24.0]), Arr::<f64>::of(vec![78.0, 18.0, 83.0, 16.0, 88.0, 17.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![122.0, 11.0, 119.0, 17.0, 112.0, 18.0, 108.0, 23.0, 100.0, 21.0, 95.0, 24.0, 86.0, 22.0]), Arr::<f64>::of(vec![108.0, 23.0, 105.0, 29.0])]), Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![51.0, 16.0, 55.0, 20.0, 63.0, 19.0, 67.0, 24.0, 76.0, 22.0, 80.0, 25.0])])])).map(|b0_: Arr<Arr<f64>>, b1_: i64| -> Arr<[f64; 4]> { let mut T_6230: Arr<Arr<f64>> = b0_; let mut n_6231: i64 = b1_;         let mut L_6232: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_6233: i64 = 0;
        let mut j_6234: i64 = 0;
        let mut q_6235: Arr<f64> = <Arr<f64>>::u();
        let mut k_6236: i64 = 0;
        let mut m_6237: i64 = 0;
        let mut d_6238: f64 = f64::NAN;
        L_6232 = Arr::<[f64; 4]>::of(vec![]);
        i_6233 = 0;;
        'l7: while (i_6233 < T_6230.len()) {
            q_6235 = T_6230.get(i_6233);;
            k_6236 = (if (i_6233 != 0) { 7 } else { 0 });;
            j_6234 = 2;;
            'l8: while (j_6234 < q_6235.len()) {
                d_6238 = m::max(m::abs((q_6235.get(j_6234) - q_6235.get((j_6234 - 2)))), m::abs((q_6235.get((j_6234 + 1)) - q_6235.get((j_6234 - 1)))));;
                m_6237 = 0;;
                'l9: while ((m_6237 as f64) < d_6238) {
                    let _ = L_6232.push([(i64f(m::round((q_6235.get((j_6234 - 2)) + (((q_6235.get(j_6234) - q_6235.get((j_6234 - 2))) * (m_6237 as f64)) / d_6238)))) as f64), (i64f(m::round((q_6235.get((j_6234 - 1)) + (((q_6235.get((j_6234 + 1)) - q_6235.get((j_6234 - 1))) * (m_6237 as f64)) / d_6238)))) as f64), ({ let o_ = k_6236; k_6236 = o_ + 1; o_ } as f64), (i_6233 as f64)]);
                    m_6237 = m_6237 + 1;
                }
                j_6234 = (j_6234 + 2);;
            }
            i_6233 = i_6233 + 1;
        }
        return L_6232.clone();
 }); S_6208.tr_.set(t17); };
        S_6208.pn_.set(Arr::<[f64; 8]>::of(vec![]));;
        tx_6223 = self.f_bandTex_626(23, &Arr::<f64>::of(vec![2.0, 1.0, 1.0, 0.0, 0.0, 2.0, 1.0, 3.0, 3.0, 1.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 0.0, 1.0, 0.0, 0.0, 2.0, 3.0, 1.0, 0.0, 0.0, 1.0, 3.0, 2.0, 1.0, 0.0, 2.0, 3.0, 1.0, 0.0]), 3, &Arr::<[f64; 6]>::of(vec![[96.0, 17.0, 13.0, 3.0, 3.0, 0.0], [205.0, 12.0, 10.0, 2.0, 0.0, 2.0]]));
        y_2_9192 = 0;;
        'l10: while (y_2_9192 < 18) {
            x_3_9171 = 58;;
            'l11: while (x_3_9171 < 117) {
                'c11: {
                    u_4_9179 = (((x_3_9171 - 87) as f64) / 26.5);;
                    v_3_9210 = (((y_2_9192 - 26) as f64) / 26.5);;
                    d_3_9200 = m::sqrt(((u_4_9179 * u_4_9179) + (v_3_9210 * v_3_9210)));;
                    e_3_9205 = self.f_clamp_2_0((((1.0 - d_3_9200) * 26.5) + 0.5), 0, 1);;
                    if (e_3_9205 <= 0.0) {
                        break 'c11;
                    }
                    if (d_3_9200 > 0.998) {
                        u_4_9179 = (u_4_9179 * (0.998 / d_3_9200));;
                        v_3_9210 = (v_3_9210 * (0.998 / d_3_9200));;
                    }
                    w_3_9217 = m::sqrt(((1.0 - (u_4_9179 * u_4_9179)) - (v_3_9210 * v_3_9210)));;
                    r_6214 = ((u_4_9179 * 0.985) - (v_3_9210 * 0.17));;
                    h_6221 = ((v_3_9210 * 0.985) + (u_4_9179 * 0.17));;
                    let _ = S_6208.pn_.get().push([(((y_2_9192 * 128) + x_3_9171) as f64), u_4_9179, v_3_9210, w_3_9217, e_3_9205, (self.f_clamp_2_1(i64f(m::floor((((m::asin(h_6221) / 3.141592653589793) + 0.5) * 64.0))), 0, 63) as f64), (i64f(m::floor((((m::atan2(r_6214, w_3_9217) / 6.283185307179586) + 1.0) * 256.0))) as f64), d_3_9200]);
                }
                x_3_9171 = x_3_9171 + 1;
            }
            y_2_9192 = y_2_9192 + 1;
        }
        S_6208.tx_.set(tx_6223.clone());;
        S_6208.sc_.set(Ta::<u8>::new(((128 * 64) as f64)));;
        S_6208.id_.set(Ta::<u8>::new(((128 * 64) as f64)));;
        {  let t18 = (Ta::<u8>::new(((128 * 64) as f64))).fill(9.0, f64::NAN, f64::NAN); S_6208.tp_.set(t18); };
        S_6208.tn_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        n_6222 = 0;;
        'l12: while (n_6222 < self.g_CH_6148.len()) {
            q_2_9184 = self.g_CH_6148.get(n_6222);;
            y_3_9193 = q_2_9184[2];;
            'l13: while (y_3_9193 < 64.0) {
                u_5_9180 = self.f_clamp_2_0(((y_3_9193 - q_2_9184[2]) / (q_2_9184[1] - q_2_9184[2])), 0, 1);;
                e_4_9206 = vgf(&([0.9, (-0.5), 0.2, 1.3, 0.0, (-0.6), 0.6]), (((y_3_9193 * 3.0) + ((n_6222 * 5) as f64)) % 7.0));;
                w_4_9218 = ((q_2_9184[3] * (0.55 + (0.5 * u_5_9180))) + (e_4_9206 * 0.55));;
                r_3_9221 = (q_2_9184[0] + (q_2_9184[4] * (1.0 - u_5_9180)));;
                x_4_9172 = i64f(m::floor((r_3_9221 - w_4_9218)));;
                'l14: while ((x_4_9172 as f64) <= (r_3_9221 + w_4_9218)) {
                    v_4_9211 = ((((x_4_9172 as f64) + 0.5) - r_3_9221) / (w_4_9218 + 0.3));;
                    self.f_put_909(x_4_9172, y_3_9193, (if (y_3_9193 < (q_2_9184[2] + 2.0)) { 3 } else { 2 }), (20 + n_6222), (((if (v_4_9211 < (-0.35)) { 0.95 } else { (if (v_4_9211 < 0.3) { 0.55 } else { 0.12 }) }) + (if (e_4_9206 > 0.8) { 0.2 } else { 0.0 })) - (0.25 * u_5_9180)), &S_6208);
                    x_4_9172 = x_4_9172 + 1;
                }
                y_3_9193 = y_3_9193 + 1.0;
            }
            n_6222 = n_6222 + 1;
        }
        x_5_9173 = 0;;
        'l15: while (x_5_9173 < 128) {
            y_4_9194 = S_6208.fy_.r().geti(x_5_9173);;
            'l16: while (y_4_9194 < 64) {
                v_5_9212 = S_6208.nz_.r().get((i32i(i32i((i32i((y_4_9194 * 5)) & i32i(63))) << (8 & 31)) + (i32i((x_5_9173 * 3)) & i32i(255))));;
                self.f_put_909(x_5_9173, (y_4_9194 as f64), 1, 0, (if (y_4_9194 == S_6208.fy_.r().geti(x_5_9173)) { 0.95 } else { ((if (((y_4_9194 - S_6208.fy_.r().geti(x_5_9173)) as f64) < (2.0 + (v_5_9212 * 2.0))) { 0.62 } else { 0.3 }) + (if (v_5_9212 > 0.6) { 0.14 } else { 0.0 })) }), &S_6208);
                y_4_9194 = y_4_9194 + 1;
            }
            x_5_9173 = x_5_9173 + 1;
        }
        n_2_9224 = 0;;
        'l17: while (n_2_9224 < self.g_CR_6150.len()) {
            q_3_9185 = self.g_CR_6150.get(n_2_9224);;
            y_5_9195 = 0;;
            'l18: while ((y_5_9195 as f64) < q_3_9185[3]) {
                u_6_9181 = ((y_5_9195 as f64) / q_3_9185[3]);;
                w_5_9219 = (q_3_9185[2] * (if (u_6_9181 < 0.74) { (0.8 + (0.27 * u_6_9181)) } else { ((1.0 * (1.0 - u_6_9181)) / 0.26) }));;
                r_4_9222 = (q_3_9185[0] + (q_3_9185[4] * u_6_9181));;
                x_6_9174 = i64f(m::floor(((r_4_9222 - w_5_9219) + 0.5)));;
                'l19: while ((x_6_9174 as f64) <= (r_4_9222 + w_5_9219)) {
                    v_6_9213 = ((((x_6_9174 as f64) + 0.5) - r_4_9222) / (w_5_9219 + 0.01));;
                    self.f_put_909(x_6_9174, (q_3_9185[1] - (y_5_9195 as f64)), 4, (n_2_9224 + 1), (if (v_6_9213 < (-0.3)) { 0.9 } else { (if (v_6_9213 < 0.35) { 0.55 } else { 0.15 }) }), &S_6208);
                    x_6_9174 = x_6_9174 + 1;
                }
                y_5_9195 = y_5_9195 + 1;
            }
            n_2_9224 = n_2_9224 + 1;
        }
        x_7_9175 = 0;;
        'l20: while (x_7_9175 < 128) {
            d_4_9201 = 0;;
            y_6_9196 = 27;;
            'l21: while (y_6_9196 < 64) {
                i_3_9189 = ((y_6_9196 * 128) + x_7_9175);;
                if (S_6208.sc_.r().geti(i_3_9189) != 0) {
                    S_6208.tp_.r().seti(i_3_9189, 9.min(d_4_9201));;
                    d_4_9201 = d_4_9201 + 1;
                } else {
                    d_4_9201 = 0;;
                }
                y_6_9196 = y_6_9196 + 1;
            }
            x_7_9175 = x_7_9175 + 1;
        }
        S_6208.gw_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        S_6208.gr_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        y_7_9197 = 24;;
        'l22: while (y_7_9197 < 64) {
            x_8_9176 = 0;;
            'l23: while (x_8_9176 < 128) {
                i_4_9190 = ((y_7_9197 * 128) + x_8_9176);;
                e_5_9207 = 0.0;;
                n_3_9225 = 0;;
                'l24: while (n_3_9225 < self.g_CH_6148.len()) {
                    q_4_9186 = self.g_CH_6148.get(n_3_9225);;
                    u_7_9182 = ((((x_8_9176 as f64) - q_4_9186[0]) - q_4_9186[4]) / ((q_4_9186[3] * 2.4) + 1.0));;
                    v_7_9214 = (((y_7_9197 as f64) - q_4_9186[2]) / ((q_4_9186[3] * 1.8) + 1.0));;
                    d_5_9202 = (1.0 - m::sqrt(((u_7_9182 * u_7_9182) + (v_7_9214 * v_7_9214))));;
                    if (d_5_9202 > 0.0) {
                        e_5_9207 = (e_5_9207 + ((d_5_9202 * d_5_9202) * 0.8));;
                    }
                    n_3_9225 = n_3_9225 + 1;
                }
                S_6208.gw_.r().set(i_4_9190, m::min(1.0, ((i64f(m::floor((e_5_9207 * 11.0))) as f64) / 10.0)));;
                e_6_9208 = 0.0;;
                n_4_9226 = 0;;
                'l25: while (n_4_9226 < self.g_CR_6150.len()) {
                    q_5_9187 = self.g_CR_6150.get(n_4_9226);;
                    u_8_9183 = ((((x_8_9176 as f64) - q_5_9187[0]) - (q_5_9187[4] * 0.5)) / (q_5_9187[2] * 5.5));;
                    v_8_9215 = ((((y_7_9197 as f64) - q_5_9187[1]) + (q_5_9187[3] * 0.55)) / (q_5_9187[3] * 0.95));;
                    d_6_9203 = (1.0 - m::sqrt(((u_8_9183 * u_8_9183) + (v_8_9215 * v_8_9215))));;
                    if (d_6_9203 > 0.0) {
                        e_6_9208 = (e_6_9208 + (d_6_9203 * 0.6));;
                    }
                    n_4_9226 = n_4_9226 + 1;
                }
                S_6208.gr_.r().set(i_4_9190, m::min(0.9, ((i64f(m::floor((e_6_9208 * 9.0))) as f64) / 9.0)));;
                x_8_9176 = x_8_9176 + 1;
            }
            y_7_9197 = y_7_9197 + 1;
        }
        S_6208.lf_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        S_6208.mo_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_5_9191 = 0;;
        'l26: while (i_5_9191 < 54) {
            let _ = S_6208.mo_.get().push(Arr::<f64>::of(vec![(self.f_hsh_84_1(((i_5_9191 as f64) * 2.3)) * 128.0), (29.0 + (self.f_hsh_84_1(((i_5_9191 as f64) * 4.9)) * 30.0)), self.f_hsh_84_1(((i_5_9191 as f64) * 7.1)), (self.f_hsh_84_1(((i_5_9191 as f64) * 9.7)) * 6.28)]));
            i_5_9191 = i_5_9191 + 1;
        }
    }

    fn f_rgb3_905(&self) -> Arr<f64> {
        return Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
    }

    fn f_init_910(&self, S_6246: &R<S4>, sc_6247: f64, k_6248: &R<S7>) {
        let mut i_6249: i64 = 0;
        let mut i_2_9232: i64 = 0;
        let mut i_3_9233: i64 = 0;
        let mut i_4_9234: i64 = 0;
        S_6246.v_.set(Ta::<f64>::new(12.0));;
        S_6246.vg_.set(Ta::<f64>::new(12.0));;
        S_6246.w_.set(Ta::<f64>::new(12.0));;
        S_6246.wg_.set(Ta::<f64>::new(12.0));;
        S_6246.dw_.set(Ta::<f64>::new(3.0));;
        { let t3 = S_6246.v_.get(); let t4 = sc_6247; let t5 = { let t0 = S_6246.vg_.get(); let t1 = sc_6247; let t2 = 1; t0.setif(t1, t2); t2 }; t3.setif(t4, t5); };
        S_6246.d[0].set(sc_6247);;
        S_6246.d[1].set((99.0 + 1e-9));;
        S_6246.d[2].set(k_6248.el_.get());;
        S_6246.d[3].set(((0.5 + (sc_6247 * 5.3)) + 1e-9));;
        S_6246.pc_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_6249 = 0;;
        'l1: while (i_6249 < 14) {
            let _ = S_6246.pc_.get().push(self.f_rgb3_905());
            i_6249 = i_6249 + 1;
        }
        S_6246.ri_.set(Ta::<u8>::new(((33 * 3) as f64)));;
        S_6246.ro_.set(Ta::<u8>::new(((33 * 3) as f64)));;
        S_6246.pt_.set(Arr::<R<S14>>::of(vec![]));;
        S_6246.bb_.set(Arr::<R<S15>>::of(vec![]));;
        S_6246.db_.set(Arr::<R<S16>>::of(vec![]));;
        i_2_9232 = 0;;
        'l2: while (i_2_9232 < 150) {
            let _ = S_6246.pt_.get().push(R::new(S14 { x_: Cell::new(1e-9), y_: Cell::new(1e-9), z_: Cell::new(self.f_hsh_84_1(((i_2_9232 as f64) * 5.3))), k_: Cell::new(-1.0), on_: Cell::new(0.0), vy_: Cell::new(1e-9), a_: Cell::new(((if (i_2_9232 < 40) { 1 } else { 0 }) as f64)), g_: Cell::new(1e-9), b_: Cell::new(0.0) }));
            i_2_9232 = i_2_9232 + 1;
        }
        i_3_9233 = 0;;
        'l3: while (i_3_9233 < 40) {
            let _ = S_6246.bb_.get().push(R::new(S15 { x_: Cell::new(1e-9), y_: Cell::new((-9.0 + 1e-9)), z_: Cell::new(self.f_hsh_84_1(((i_3_9233 as f64) * 3.1))), on_: Cell::new(0.0) }));
            i_3_9233 = i_3_9233 + 1;
        }
        i_4_9234 = 0;;
        'l4: while (i_4_9234 < 26) {
            let _ = S_6246.db_.r().push(R::new(S16 { x_: Cell::new(1e-9), y_: Cell::new(1e-9), vx_: Cell::new(1e-9), vy_: Cell::new(1e-9), l_: Cell::new(1e-9) }));
            i_4_9234 = i_4_9234 + 1;
        }
        S_6246.d[4].set(((Arr::<f64>::of(vec![8.0, 11.0, 5.0, 2.0, 9.0, 4.0, 1.0, 7.0, 3.0, 10.0, 12.0, 6.0])).getf(sc_6247) + 1e-9));;
        S_6246.d[5].set(((Arr::<f64>::of(vec![29.0, 35.0, 14.0, 24.0, 12.0, 38.0, 18.0, 26.0, 33.0, 16.0, 21.0, 5.0])).getf(sc_6247) + 1e-9));;
        S_6246.d[6].set(((Arr::<f64>::of(vec![24.0, 48.0, 34.0, 58.0, 30.0, 20.0, 26.0, 42.0, 52.0, 16.0, 36.0, 55.0])).getf(sc_6247) + 1e-9));;
        S_6246.d[7].set(((Arr::<f64>::of(vec![30.0, 20.0, 36.0, 44.0, 32.0, 26.0, 49.0, 22.0, 40.0, 18.0, 47.0, 41.0])).getf(sc_6247) + 1e-9));;
        S_6246.d[8].set(1e-9);;
        S_6246.d[9].set(1e-9);;
        S_6246.d[10].set((3.4 + 1e-9));;
        S_6246.d[11].set(0.0);;
        S_6246.d[12].set(1e-9);;
        S_6246.d[13].set(((Arr::<f64>::of(vec![62.0, -20.0, 40.0, 110.0, 20.0, 84.0, -30.0, 130.0, 50.0, 100.0, 10.0, 74.0])).getf(sc_6247) + 1e-9));;
        S_6246.d[14].set(((if tr((sc_6247 % 2.0)) { (-1) } else { 1 }) as f64));;
        if (sc_6247 == 1.0) {
            S_6246.d[14].set(1.0);;
        }
        S_6246.d[15].set(((Arr::<f64>::of(vec![-14.0, 100.0, 30.0, -4.0, 120.0, 24.0, 60.0, 40.0, 140.0, 6.0, 112.0, -20.0])).getf(sc_6247) + 1e-9));;
        S_6246.d[16].set((Arr::<f64>::of(vec![1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0, 1.0, -1.0, 1.0, -1.0, 1.0])).getf(sc_6247));;
        S_6246.d[17].set(0.0);;
        S_6246.d[18].set(0.0);;
        S_6246.d[19].set(((66.0 + ((sc_6247 * 23.0) % 50.0)) + 1e-9));;
        S_6246.d[20].set(((14.0 + ((sc_6247 * 31.0) % 90.0)) + 1e-9));;
        S_6246.d[21].set(1e-9);;
        S_6246.d[22].set(0.0);;
        S_6246.d[23].set(1e-9);;
        S_6246.d[24].set(1e-9);;
        S_6246.d[25].set(0.0);;
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_weigh_911(&self, S_6250: &R<S4>, sc_6251: f64, dt_6252: f64) {
        let mut i_6253: i64 = 0;
        let mut q_6254: i64 = 0;
        let mut a_6255: f64 = f64::NAN;
        let mut b_6256: f64 = f64::NAN;
        let mut v_6257: Ta<f64> = <Ta<f64>>::u();
        let mut g_6258: Ta<f64> = <Ta<f64>>::u();
        let mut i_2_9235: i64 = 0;
        a_6255 = 0.0;
        b_6256 = 0.0;
        v_6257 = S_6250.v_.get();
        g_6258 = S_6250.vg_.get();
        i_6253 = 0;;
        'l1: while (i_6253 < 12) {
            q_6254 = (if ((i_6253 as f64) == sc_6251) { 1 } else { (-1) });;
            { let t0 = i_6253; let t1 = self.f_clamp_2_0((v_6257.get(i_6253) + (((q_6254 as f64) * dt_6252) / 10.0)), 0, 1); v_6257.set(t0, t1); };
            if (S_6250.d[1].get() > 4.0) {
                { let t2 = i_6253; let t3 = self.f_clamp_2_0((g_6258.get(i_6253) + (((q_6254 as f64) * dt_6252) / 12.0)), 0, 1); g_6258.set(t2, t3); };
            }
            S_6250.w_.r().set(i_6253, ((v_6257.get(i_6253) * v_6257.get(i_6253)) * (3.0 - (2.0 * v_6257.get(i_6253)))));;
            S_6250.wg_.r().set(i_6253, ((g_6258.get(i_6253) * g_6258.get(i_6253)) * (3.0 - (2.0 * g_6258.get(i_6253)))));;
            a_6255 = (a_6255 + S_6250.w_.r().get(i_6253));;
            b_6256 = (b_6256 + S_6250.wg_.r().get(i_6253));;
            i_6253 = i_6253 + 1;
        }
        i_2_9235 = 0;;
        'l2: while (i_2_9235 < 12) {
            { let t4 = S_6250.w_.get(); let t5 = i_2_9235; let t6 = t4.get(t5); let t7 = (t6 / { let t8 = a_6255; if tr(t8) { t8 } else { 1.0 } }); t4.set(t5, t7);  };
            { let t9 = S_6250.wg_.get(); let t10 = i_2_9235; let t11 = t9.get(t10); let t12 = (t11 / { let t13 = b_6256; if tr(t13) { t13 } else { 1.0 } }); t9.set(t10, t12);  };
            i_2_9235 = i_2_9235 + 1;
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

    fn f_tone_912(&self, S_6259: &R<S4>, n_6260: i64, w_6261: &Ta<f64>, o_6262: &Arr<f64>) {
        let mut r_6263: f64 = f64::NAN;
        let mut g_6264: f64 = f64::NAN;
        let mut b_6265: f64 = f64::NAN;
        let mut i_6266: i64 = 0;
        let mut j_6267: i64 = 0;
        let mut c_6268: [f64; 3] = <[f64; 3]>::u();
        let mut m_6269: f64 = f64::NAN;
        r_6263 = 1e-7;
        g_6264 = 1e-7;
        b_6265 = 1e-7;
        i_6266 = 0;;
        'l1: while (i_6266 < 12) {
            if (w_6261.get(i_6266) > 0.001) {
                j_6267 = 0;;
                'l2: while (j_6267 < 3) {
                    if (S_6259.dw_.r().get(j_6267) > 0.001) {
                        c_6268 = self.g_PAL_6135.at(i_6266).at(j_6267).get(n_6260);;
                        m_6269 = (w_6261.get(i_6266) * S_6259.dw_.r().get(j_6267));;
                        r_6263 = (r_6263 + (c_6268[0] * m_6269));;
                        g_6264 = (g_6264 + (c_6268[1] * m_6269));;
                        b_6265 = (b_6265 + (c_6268[2] * m_6269));;
                    }
                    j_6267 = j_6267 + 1;
                }
            }
            i_6266 = i_6266 + 1;
        }
        o_6262.set(0, r_6263);;
        o_6262.set(1, g_6264);;
        o_6262.set(2, b_6265);;
    }

    fn f_eas_952(&self, key_6814: Sym, to_6815: f64, up_6816: i64, dn_6817: i64, S_6761: &R<S4>, first_6762: bool, dt_6763: f64) -> f64 {
        { let t0 = key_6814; let t1 = (if first_6762 { to_6815 } else { (S_6761.dg(key_6814) + self.f_clamp_2_2((to_6815 - S_6761.dg(key_6814)), ((-dt_6763) / (dn_6817 as f64)), (dt_6763 / (up_6816 as f64)))) }); S_6761.ds(t0, t1); };
        return S_6761.dg(key_6814);
    }

    fn f_val_913(&self, L_6270: &Arr<f64>, w_6271: &Ta<f64>) -> f64 {
        let mut s_6272: f64 = f64::NAN;
        let mut i_6273: i64 = 0;
        s_6272 = 1e-9;
        i_6273 = 0;;
        'l1: while (i_6273 < 12) {
            s_6272 = (s_6272 + (L_6270.get(i_6273) * w_6271.get(i_6273)));;
            i_6273 = i_6273 + 1;
        }
        return s_6272;
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_6876: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_6877: Arr<f64> = <Arr<f64>>::u();
        a_2_6876 = self.f_C_1(&a_324);;
        b_2_6877 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_6876.get(0) + ((b_2_6877.get(0) - a_2_6876.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_6876.get(1) + ((b_2_6877.get(1) - a_2_6876.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_6876.get(2) + ((b_2_6877.get(2) - a_2_6876.get(2)) * t_326)))) as f64)]);
    }

    fn f_ramp_914(&self, o_6274: &Ta<u8>, a_6275: &Arr<f64>, b_6276: &Arr<f64>, c_6277: &Arr<f64>, d_6278: &Arr<f64>) {
        let mut i_6279: i64 = 0;
        let mut j_6280: i64 = 0;
        let mut u_6281: f64 = f64::NAN;
        let mut p_6282: Arr<f64> = <Arr<f64>>::u();
        let mut q_6283: Arr<f64> = <Arr<f64>>::u();
        i_6279 = 0;;
        'l1: while (i_6279 < 33) {
            if (i_6279 < 14) {
                p_6282 = a_6275.clone();;
                q_6283 = b_6276.clone();;
                u_6281 = ((i_6279 as f64) / 14.0);;
            } else {
                if (i_6279 < 26) {
                    p_6282 = b_6276.clone();;
                    q_6283 = c_6277.clone();;
                    u_6281 = (((i_6279 - 14) as f64) / 12.0);;
                } else {
                    p_6282 = c_6277.clone();;
                    q_6283 = d_6278.clone();;
                    u_6281 = (((i_6279 - 26) as f64) / 7.0);;
                }
            }
            j_6280 = 0;;
            'l2: while (j_6280 < 3) {
                o_6274.set(((i_6279 * 3) + j_6280), (p_6282.get(j_6280) + ((q_6283.get(j_6280) - p_6282.get(j_6280)) * u_6281)));;
                j_6280 = j_6280 + 1;
            }
            i_6279 = i_6279 + 1;
        }
    }

    fn f_skyPx_915(&self, a_6284: &Arr<f64>, b_6285: &Arr<f64>, U_6286: f64, sx_6287: f64) {
        let mut x_6288: i64 = 0;
        let mut y_6289: i64 = 0;
        let mut p_6290: i64 = 0;
        let mut r_6291: f64 = f64::NAN;
        let mut u_6292: f64 = f64::NAN;
        let mut F_6293: Ta<u8> = <Ta<u8>>::u();
        p_6290 = 0;
        F_6293 = self.g_fb_5.clone();
        y_6289 = 0;;
        'l1: while (y_6289 < 20) {
            r_6291 = (((i64f(m::floor(((y_6289 as f64) / 3.0))) * 3) as f64) / 15.0);;
            if (r_6291 > 1.0) {
                r_6291 = 1.0;;
            }
            x_6288 = 0;;
            'l2: while (x_6288 < 128) {
                u_6292 = r_6291;;
                F_6293.set(p_6290, (a_6284.get(0) + ((b_6285.get(0) - a_6284.get(0)) * u_6292)));;
                F_6293.set((p_6290 + 1), (a_6284.get(1) + ((b_6285.get(1) - a_6284.get(1)) * u_6292)));;
                F_6293.set((p_6290 + 2), (a_6284.get(2) + ((b_6285.get(2) - a_6284.get(2)) * u_6292)));;
                x_6288 = x_6288 + 1; p_6290 = (p_6290 + 3);;
            }
            y_6289 = y_6289 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6885: i64 = 0;
        let mut y_2_6886: i64 = 0;
        let mut c_2_6887: Arr<f64> = <Arr<f64>>::u();
        x_2_6885 = i64f(m::floor(x_367));;
        y_2_6886 = i64f(m::floor(y_368));;
        if (((((x_2_6885 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6885 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6886 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6886 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6887 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6886 * 128) + x_2_6885) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6887.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6887.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6887.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6887.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6887.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6887.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_px_20_1(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6885: i64 = 0;
        let mut y_2_6886: i64 = 0;
        let mut c_2_6887: Arr<f64> = <Arr<f64>>::u();
        x_2_6885 = x_367;;
        y_2_6886 = y_368;;
        if (((((x_2_6885 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6885 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6886 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6886 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6887 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6886 * 128) + x_2_6885) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6887.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6887.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6887.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6887.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6887.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6887.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_glow_620(&self, cx_4144: i64, cy_4145: i64, r_4146: i64, col_4147: &Arr<f64>, a_4148: f64) {
        let mut j_4149: i64 = 0;
        let mut i_4150: i64 = 0;
        let mut d_4151: f64 = f64::NAN;
        let mut cx_2_8234: i64 = 0;
        let mut cy_2_8235: i64 = 0;
        let mut col_2_8236: Arr<f64> = <Arr<f64>>::u();
        if (a_4148 < 0.02) {
            return;
        }
        col_2_8236 = self.f_C_1(&col_4147);;
        cx_2_8234 = cx_4144;;
        cy_2_8235 = cy_4145;;
        j_4149 = (-r_4146);
        'l1: while (j_4149 <= r_4146) {
            i_4150 = (-r_4146);
            'l2: while (i_4150 <= r_4146) {
                d_4151 = (1.0 - (m::sqrt((((i_4150 * i_4150) + (j_4149 * j_4149)) as f64)) / (r_4146 as f64)));
                if (d_4151 > 0.0) {
                    self.f_px_20_1((cx_2_8234 + i_4150), (cy_2_8235 + j_4149), &col_2_8236, ((a_4148 * d_4151) * d_4151));
                }
                i_4150 = i_4150 + 1;
            }
            j_4149 = j_4149 + 1;
        }
    }

    fn f_aaDisc_622(&self, cx_4161: i64, cy_4162: i64, r_4163: f64, c_4164: &Arr<f64>, a_4165: f64) {
        let mut R_4166: i64 = 0;
        let mut X_4167: i64 = 0;
        let mut Y_4168: i64 = 0;
        let mut j_4169: i64 = 0;
        let mut i_4170: i64 = 0;
        let mut d_4171: f64 = f64::NAN;
        let mut c_2_8242: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8243: f64 = f64::NAN;
        c_2_8242 = self.f_C_1(&c_4164);;
        a_2_8243 = (if a_4165.is_nan() { 1.0 } else { a_4165 });;
        R_4166 = i64f(m::ceil((r_4163 + 1.0)));
        X_4167 = cx_4161;
        Y_4168 = cy_4162;
        j_4169 = (-R_4166);
        'l1: while (j_4169 <= R_4166) {
            i_4170 = (-R_4166);
            'l2: while (i_4170 <= R_4166) {
                d_4171 = ((r_4163 + 0.5) - m::sqrt((((((X_4167 + i_4170) - cx_4161) * ((X_4167 + i_4170) - cx_4161)) + (((Y_4168 + j_4169) - cy_4162) * ((Y_4168 + j_4169) - cy_4162))) as f64)));
                if (d_4171 > 0.0) {
                    self.f_px_20_1((X_4167 + i_4170), (Y_4168 + j_4169), &c_2_8242, (a_2_8243 * m::min(1.0, d_4171)));
                }
                i_4170 = i_4170 + 1;
            }
            j_4169 = j_4169 + 1;
        }
    }

    fn f_giantPx_916(&self, S_6294: &R<S4>, c_6295: &Arr<Arr<f64>>, L_6296: [f64; 3], rot_6297: i64, ecl_6298: f64, fla_6299: f64, spot_6300: f64) {
        let mut i_6301: i64 = 0;
        let mut q_6302: [f64; 8] = <[f64; 8]>::u();
        let mut p_6303: f64 = f64::NAN;
        let mut e_6304: f64 = f64::NAN;
        let mut v_6305: f64 = f64::NAN;
        let mut t_6306: i64 = 0;
        let mut r_6307: f64 = f64::NAN;
        let mut g_6308: f64 = f64::NAN;
        let mut b_6309: f64 = f64::NAN;
        let mut F_6310: Ta<u8> = <Ta<u8>>::u();
        let mut n_6311: i64 = 0;
        let mut l_6312: f64 = f64::NAN;
        let mut lx_6313: f64 = f64::NAN;
        let mut ly_6314: f64 = f64::NAN;
        let mut lz_6315: f64 = f64::NAN;
        let mut a_6316: Arr<f64> = <Arr<f64>>::u();
        let mut k_6317: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9249: f64 = f64::NAN;
        let mut t_2_9251: f64 = f64::NAN;
        let mut e_3_9259: f64 = f64::NAN;
        let mut e_4_9260: f64 = f64::NAN;
        let mut e_5_9261: f64 = f64::NAN;
        let mut e_6_9262: f64 = f64::NAN;
        F_6310 = self.g_fb_5.clone();
        n_6311 = S_6294.pn_.r().len();
        l_6312 = m::sqrt((((L_6296[0] * L_6296[0]) + (L_6296[1] * L_6296[1])) + (L_6296[2] * L_6296[2])));
        lx_6313 = (L_6296[0] / l_6312);
        ly_6314 = (L_6296[1] / l_6312);
        lz_6315 = (L_6296[2] / l_6312);
        i_6301 = 0;;
        'l1: while (i_6301 < n_6311) {
            q_6302 = S_6294.pn_.r().get(i_6301);;
            p_6303 = (q_6302[0] * 3.0);;
            v_6305 = (((((q_6302[1] * lx_6313) + (q_6302[2] * ly_6314)) + (q_6302[3] * lz_6315)) * 1.25) + 0.22);;
            v_2_9249 = (if (v_6305 < 0.0) { 0.0 } else { (if (v_6305 > 1.0) { 1.0 } else { (((i64f(m::floor((v_6305 * 6.0))) as f64) / 6.0) + 0.08) }) });;
            if (v_2_9249 > 1.0) {
                v_2_9249 = 1.0;;
            }
            v_2_9249 = (v_2_9249 * (1.0 - (0.8 * ecl_6298)));;
            t_6306 = S_6294.tx_.r().getif((((q_6302[5] * 128.0) * 2.0) + ((i32f((q_6302[6] + (rot_6297 as f64))) & i32i(255)) as f64)));;
            a_6316 = (if (t_6306 == 0) { c_6295.get(0) } else { (if (t_6306 == 1) { c_6295.get(1) } else { (if (t_6306 == 2) { c_6295.get(2) } else { c_6295.get(3) }) }) });;
            k_6317 = c_6295.get(4);;
            r_6307 = (k_6317.get(0) + ((a_6316.get(0) - k_6317.get(0)) * v_2_9249));;
            g_6308 = (k_6317.get(1) + ((a_6316.get(1) - k_6317.get(1)) * v_2_9249));;
            b_6309 = (k_6317.get(2) + ((a_6316.get(2) - k_6317.get(2)) * v_2_9249));;
            if ((ecl_6298 > 0.02) && (q_6302[7] > 0.9)) {
                e_6304 = m::min(1.0, (((if (q_6302[7] > 0.95) { 1.0 } else { 0.45 }) * ecl_6298) * (0.85 - (0.3 * q_6302[1]))));;
                r_6307 = (r_6307 + ((255.0 - r_6307) * e_6304));;
                g_6308 = (g_6308 + ((226.0 - g_6308) * e_6304));;
                b_6309 = (b_6309 + ((176.0 - b_6309) * e_6304));;
            }
            if (spot_6300 > 0.02) {
                e_3_9259 = ((q_6302[1] - 0.12) / 0.3);;
                t_2_9251 = (((q_6302[2] + 0.72) + (q_6302[1] * 0.2)) / 0.1);;
                e_4_9260 = ((1.0 - (e_3_9259 * e_3_9259)) - (t_2_9251 * t_2_9251));;
                if (e_4_9260 > 0.0) {
                    e_5_9261 = ((if (e_4_9260 > 0.4) { 0.85 } else { 0.5 }) * spot_6300);;
                    r_6307 = (r_6307 + (((c_6295.at(5).get(0) + ((255.0 - c_6295.at(5).get(0)) * fla_6299)) - r_6307) * e_5_9261));;
                    g_6308 = (g_6308 + (((c_6295.at(5).get(1) + ((240.0 - c_6295.at(5).get(1)) * fla_6299)) - g_6308) * e_5_9261));;
                    b_6309 = (b_6309 + (((c_6295.at(5).get(2) + ((255.0 - c_6295.at(5).get(2)) * fla_6299)) - b_6309) * e_5_9261));;
                }
            }
            e_6_9262 = q_6302[4];;
            { let t0 = p_6303; let t1 = F_6310.getif(t0); let t2 = ((t1 as f64) + ((r_6307 - (F_6310.getif(p_6303) as f64)) * e_6_9262)); F_6310.setf(t0, t2);  };
            { let t3 = (p_6303 + 1.0); let t4 = F_6310.getif(t3); let t5 = ((t4 as f64) + ((g_6308 - (F_6310.getif((p_6303 + 1.0)) as f64)) * e_6_9262)); F_6310.setf(t3, t5);  };
            { let t6 = (p_6303 + 2.0); let t7 = F_6310.getif(t6); let t8 = ((t7 as f64) + ((b_6309 - (F_6310.getif((p_6303 + 2.0)) as f64)) * e_6_9262)); F_6310.setf(t6, t8);  };
            i_6301 = i_6301 + 1;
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

    fn f_moonlet_950(&self, x_6751: f64, y_6752: i64, r_6753: i64, c1_6754: &Arr<f64>, c2_6755: &Arr<f64>) {
        let mut i_6756: i64 = 0;
        let mut j_6757: i64 = 0;
        let mut x_2_9493: i64 = 0;
        x_2_9493 = i64f(m::round(x_6751));;
        j_6757 = (-r_6753);;
        'l1: while (j_6757 <= r_6753) {
            i_6756 = (-r_6753);;
            'l2: while (i_6756 <= r_6753) {
                if (((i_6756 * i_6756) + (j_6757 * j_6757)) <= ((r_6753 * r_6753) + 1)) {
                    self.f_px_20_1((x_2_9493 + i_6756), (y_6752 + j_6757), &(if (((i_6756 as f64) + ((j_6757 as f64) * 0.5)) < ((r_6753 as f64) * 0.35)) { c1_6754.clone() } else { c2_6755.clone() }), f64::NAN);
                }
                i_6756 = i_6756 + 1;
            }
            j_6757 = j_6757 + 1;
        }
    }

    fn f_aurora_918(&self, S_6343: &R<S4>, t_6344: f64, a_6345: f64, fla_6346: f64, c_6347: &Arr<f64>) {
        let mut x_6348: i64 = 0;
        let mut y_6349: i64 = 0;
        let mut b_6350: f64 = f64::NAN;
        let mut h_6351: f64 = f64::NAN;
        let mut n_6352: f64 = f64::NAN;
        let mut p_6353: i64 = 0;
        let mut k_6354: f64 = f64::NAN;
        let mut F_6355: Ta<u8> = <Ta<u8>>::u();
        let mut k_2_9281: f64 = f64::NAN;
        F_6355 = self.g_fb_5.clone();
        x_6348 = 40;;
        'l1: while (x_6348 < 128) {
            b_6350 = ((11.0 + (2.6 * m::sin((((x_6348 as f64) * 0.075) + (t_6344 * 0.22))))) + (1.3 * m::sin((((x_6348 as f64) * 0.17) - (t_6344 * 0.31)))));;
            h_6351 = (7.0 + (3.0 * m::sin((((x_6348 as f64) * 0.05) - (t_6344 * 0.17)))));;
            n_6352 = S_6343.st_.r().get((i32i(i32i(20) << (8 & 31)) + (i32f((((x_6348 * 3) as f64) + (t_6344 * 5.0))) & i32i(255))));;
            y_6349 = 0.max(i64f(m::floor((b_6350 - h_6351))));;
            'l2: while ((y_6349 as f64) <= b_6350) {
                'c2: {
                    k_6354 = (1.0 - ((b_6350 - (y_6349 as f64)) / h_6351));;
                    k_2_9281 = (((((1.5 * a_6345) * (0.12 + (0.88 * k_6354))) * (0.3 + (0.95 * n_6352))) * (0.6 + (0.4 * fla_6346))) * m::min(1.0, (((x_6348 - 40) as f64) / 24.0)));;
                    if (k_2_9281 <= 0.0) {
                        break 'c2;
                    }
                    if (k_2_9281 > 0.95) {
                        k_2_9281 = 0.95;;
                    }
                    p_6353 = (((y_6349 * 128) + x_6348) * 3);;
                    { let t0 = p_6353; let t1 = F_6355.geti(t0); let t2 = ((t1 as f64) + ((c_6347.get(0) - (F_6355.geti(p_6353) as f64)) * k_2_9281)); F_6355.set(t0, t2);  };
                    { let t3 = (p_6353 + 1); let t4 = F_6355.geti(t3); let t5 = ((t4 as f64) + ((c_6347.get(1) - (F_6355.geti((p_6353 + 1)) as f64)) * k_2_9281)); F_6355.set(t3, t5);  };
                    { let t6 = (p_6353 + 2); let t7 = F_6355.geti(t6); let t8 = ((t7 as f64) + ((c_6347.get(2) - (F_6355.geti((p_6353 + 2)) as f64)) * k_2_9281)); F_6355.set(t6, t8);  };
                }
                y_6349 = y_6349 + 1;
            }
            x_6348 = x_6348 + 1;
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

    fn f_hl_24_0(&self, x_388: i64, y_389: i64, w_390: i64, c_391: &Arr<f64>, a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_1((x_388 + i_393), y_389, &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_plume_917(&self, S_6318: &R<S4>, x0_6319: i64, y0_6320: i64, h_6321: f64, wd_6322: f64, lean_6323: f64, t_6324: f64, c1_6325: &Arr<f64>, c2_6326: &Arr<f64>, a_6327: f64, sd_6328: i64) {
        let mut x_6329: i64 = 0;
        let mut y_6330: i64 = 0;
        let mut u_6331: f64 = f64::NAN;
        let mut hw_6332: f64 = f64::NAN;
        let mut cx_6333: f64 = f64::NAN;
        let mut d_6334: f64 = f64::NAN;
        let mut n_6335: f64 = f64::NAN;
        let mut p_6336: i64 = 0;
        let mut F_6337: Ta<u8> = <Ta<u8>>::u();
        let mut c_6338: Arr<f64> = <Arr<f64>>::u();
        let mut k_6339: f64 = f64::NAN;
        let mut j_6340: i64 = 0;
        let mut f_6341: f64 = f64::NAN;
        let mut q_6342: i64 = 0;
        let mut f_2_9268: f64 = f64::NAN;
        let mut k_2_9271: f64 = f64::NAN;
        let mut k_4_9273: f64 = f64::NAN;
        F_6337 = self.g_fb_5.clone();
        q_6342 = (i32f(((t_6324 * 20.0) + ((sd_6328 * 40) as f64))) | i32i(0));
        if ((h_6321 < 1.5) || (a_6327 < 0.03)) {
            return;
        }
        y_6330 = y0_6320;;
        'l1: while (((y_6330 as f64) > (((y0_6320 as f64) - h_6321) - 1.0)) && (y_6330 >= 0)) {
            u_6331 = (((y0_6320 - y_6330) as f64) / h_6321);;
            hw_6332 = (1.0 + (wd_6322 * m::pow(u_6331, 1.1)));;
            cx_6333 = ((x0_6319 as f64) + ((((lean_6323 * u_6331) * u_6331) * h_6321) * 0.6));;
            x_6329 = 0.max(i64f(m::floor((cx_6333 - hw_6332))));;
            'l2: while (((x_6329 as f64) <= (cx_6333 + hw_6332)) && (x_6329 < 128)) {
                'c2: {
                    d_6334 = ((((x_6329 as f64) + 0.5) - cx_6333) / hw_6332);;
                    if ((d_6334 < -1.0) || (d_6334 > 1.0)) {
                        break 'c2;
                    }
                    f_6341 = (((d_6334 + 1.0) * 3.0) + 0.5);;
                    j_6340 = (i32f(f_6341) | i32i(0));;
                    f_6341 = (f_6341 - (j_6340 as f64));;
                    f_2_9268 = (if (f_6341 < 0.5) { (1.0 - (2.0 * f_6341)) } else { ((2.0 * f_6341) - 1.0) });;
                    k_6339 = (((vg(&self.g_JH_6166, ((j_6340 + sd_6328) % 7)) * (0.9 + (0.1 * m::sin((((t_6324 * 2.1) + ((j_6340 as f64) * 2.4)) + (sd_6328 as f64)))))) * (1.0 - (0.13 * f_2_9268))) * (1.0 - ((0.35 * d_6334) * d_6334)));;
                    n_6335 = S_6318.st_.r().get((i32i(i32i((i32i(((y_6330 * 2) + q_6342)) & i32i(63))) << (8 & 31)) + (i32i(((j_6340 * 37) + (x_6329 * 5))) & i32i(255))));;
                    k_2_9271 = ((k_6339 - u_6331) + (((n_6335 - 0.5) * 0.5) * (0.3 + u_6331)));;
                    if (k_2_9271 < 0.0) {
                        break 'c2;
                    }
                    c_6338 = (if (((f_2_9268 < 0.4) && (k_2_9271 > 0.2)) || ((m::abs(d_6334) < 0.25) && (u_6331 < 0.6))) { c1_6325.clone() } else { c2_6326.clone() });;
                    k_4_9273 = ((a_6327 * (if (c_6338.clone().same(&c1_6325.clone())) { 0.95 } else { (if (k_2_9271 > 0.12) { 0.75 } else { 0.45 }) })) * (if (x_6329 < 56) { 0.75 } else { 1.0 }));;
                    p_6336 = (((y_6330 * 128) + x_6329) * 3);;
                    { let t0 = p_6336; let t1 = F_6337.geti(t0); let t2 = ((t1 as f64) + ((c_6338.get(0) - (F_6337.geti(p_6336) as f64)) * k_4_9273)); F_6337.set(t0, t2);  };
                    { let t3 = (p_6336 + 1); let t4 = F_6337.geti(t3); let t5 = ((t4 as f64) + ((c_6338.get(1) - (F_6337.geti((p_6336 + 1)) as f64)) * k_4_9273)); F_6337.set(t3, t5);  };
                    { let t6 = (p_6336 + 2); let t7 = F_6337.geti(t6); let t8 = ((t7 as f64) + ((c_6338.get(2) - (F_6337.geti((p_6336 + 2)) as f64)) * k_4_9273)); F_6337.set(t6, t8);  };
                }
                x_6329 = x_6329 + 1;
            }
            y_6330 = y_6330 - 1;
        }
    }

    fn f_patchAt_919_0(&self, x_6356: i64, y_6357: i64, t_6358: f64) -> f64 {
        let mut u_6359: f64 = f64::NAN;
        let mut d_6360: f64 = f64::NAN;
        u_6359 = (((((x_6356 as f64) - (t_6358 * 7.0)) + ((y_6357 as f64) * 0.5)) + 9000.0) % 92.0);
        d_6360 = (if (u_6359 < 46.0) { u_6359 } else { (92.0 - u_6359) });
        return (if (d_6360 < 19.0) { 1.0 } else { (if (d_6360 > 27.0) { 0.0 } else { ((27.0 - d_6360) / 8.0) }) });
    }

    fn f_shellPx_920(&self, S_6361: &R<S4>, q_6362: &R<S10>) {
        let mut x_6363: i64 = 0;
        let mut y_6364: i64 = 0;
        let mut a_6365: i64 = 0;
        let mut b_6366: i64 = 0;
        let mut h_6367: i64 = 0;
        let mut l_6368: f64 = f64::NAN;
        let mut p_6369: i64 = 0;
        let mut i_6370: i64 = 0;
        let mut j_6371: i64 = 0;
        let mut k_6372: f64 = f64::NAN;
        let mut F_6373: Ta<u8> = <Ta<u8>>::u();
        let mut R_6374: Ta<u8> = <Ta<u8>>::u();
        let mut o_6375: i64 = 0;
        let mut G_6376: Arr<f64> = <Arr<f64>>::u();
        let mut lit_6377: i64 = 0;
        let mut t_6378: f64 = f64::NAN;
        let mut k_2_9289: i64 = 0;
        let mut l_2_9293: f64 = f64::NAN;
        let mut l_3_9294: i64 = 0;
        F_6373 = self.g_fb_5.clone();
        R_6374 = S_6361.ri_.get();
        G_6376 = q_6362.gl_.get();
        t_6378 = S_6361.d[3].get();
        x_6363 = 0;;
        'l1: while (x_6363 < 128) {
            a_6365 = S_6361.syn_.r().geti(x_6363);;
            b_6366 = S_6361.byn_.r().geti(x_6363);;
            h_6367 = (b_6366 - a_6365);;
            o_6375 = (a_6365 - S_6361.sy_.r().geti(x_6363));;
            lit_6377 = S_6361.lit_.r().geti(x_6363);;
            k_6372 = (if (q_6362.sh_.get() > 0.01) { (q_6362.sh_.get() * self.f_patchAt_919_0(x_6363, 20, t_6378)) } else { 0.0 });;
            y_6364 = a_6365;;
            'l2: while (y_6364 < b_6366) {
                i_6370 = (y_6364 - a_6365);;
                l_6368 = S_6361.ic_.r().get((((y_6364 - o_6375) * 128) + x_6363));;
                j_6371 = ((b_6366 - 1) - y_6364);;
                if (i_6370 < (3 + (if (lit_6377 > 0) { 1 } else { 0 }))) {
                    l_2_9293 = ((if (i_6370 == 0) { 26 } else { (if (lit_6377 > 0) { 25 } else { (if (lit_6377 < 0) { 15 } else { 21 }) }) }) as f64);;
                } else {
                    l_2_9293 = ((19.0 - (((13 * i_6370) as f64) / (h_6367 as f64))) + (l_6368 * 2.4));;
                }
                l_2_9293 = (l_2_9293 + ((q_6362.add_.get() - (5.0 * k_6372)) + (if (j_6371 < 4) { (((4 - j_6371) as f64) * q_6362.under_.get()) } else { 0.0 })));;
                if ((i_6370 as f64) < q_6362.snow_.get()) {
                    l_2_9293 = 28.0;;
                }
                if (q_6362.fla_.get() > 0.02) {
                    l_2_9293 = (l_2_9293 + (q_6362.fla_.get() * 2.5));;
                }
                l_3_9294 = (if (l_2_9293 < 0.0) { 0 } else { (if (l_2_9293 > 32.0) { 32 } else { (i32f(l_2_9293) | i32i(0)) }) });;
                p_6369 = (((y_6364 * 128) + x_6363) * 3);;
                F_6373.seti(p_6369, R_6374.geti((l_3_9294 * 3)));;
                F_6373.seti((p_6369 + 1), R_6374.geti(((l_3_9294 * 3) + 1)));;
                F_6373.seti((p_6369 + 2), R_6374.geti(((l_3_9294 * 3) + 2)));;
                if (j_6371 < 2) {
                    k_2_9289 = 0;;
                }
                if (j_6371 == 0) {
                    { let t0 = p_6369; let t1 = F_6373.geti(t0); let t2 = ((t1 as f64) + ((G_6376.get(0) - (F_6373.geti(p_6369) as f64)) * 0.62)); F_6373.set(t0, t2);  };
                    { let t3 = (p_6369 + 1); let t4 = F_6373.geti(t3); let t5 = ((t4 as f64) + ((G_6376.get(1) - (F_6373.geti((p_6369 + 1)) as f64)) * 0.62)); F_6373.set(t3, t5);  };
                    { let t6 = (p_6369 + 2); let t7 = F_6373.geti(t6); let t8 = ((t7 as f64) + ((G_6376.get(2) - (F_6373.geti((p_6369 + 2)) as f64)) * 0.62)); F_6373.set(t6, t8);  };
                }
                k_6372 = (if (q_6362.sh_.get() > 0.01) { (q_6362.sh_.get() * self.f_patchAt_919_0(x_6363, y_6364, t_6378)) } else { 0.0 });;
                y_6364 = y_6364 + 1;
            }
            x_6363 = x_6363 + 1;
        }
    }

    fn f_patchAt_919_1(&self, x_6356: f64, y_6357: i64, t_6358: f64) -> f64 {
        let mut u_6359: f64 = f64::NAN;
        let mut d_6360: f64 = f64::NAN;
        u_6359 = ((((x_6356 - (t_6358 * 7.0)) + ((y_6357 as f64) * 0.5)) + 9000.0) % 92.0);
        d_6360 = (if (u_6359 < 46.0) { u_6359 } else { (92.0 - u_6359) });
        return (if (d_6360 < 19.0) { 1.0 } else { (if (d_6360 > 27.0) { 0.0 } else { ((27.0 - d_6360) / 8.0) }) });
    }

    fn f_px_20_2(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6885: i64 = 0;
        let mut y_2_6886: i64 = 0;
        let mut c_2_6887: Arr<f64> = <Arr<f64>>::u();
        x_2_6885 = i64f(m::floor(x_367));;
        y_2_6886 = y_368;;
        if (((((x_2_6885 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6885 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6886 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6886 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6887 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6886 * 128) + x_2_6885) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6887.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6887.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6887.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6887.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6887.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6887.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_lenses_921(&self, S_6379: &R<S4>, q_6380: &R<S10>, t_6381: f64) {
        let mut n_6382: i64 = 0;
        let mut L_6383: [f64; 5] = <[f64; 5]>::u();
        let mut x_6384: f64 = f64::NAN;
        let mut y_6385: i64 = 0;
        let mut u_6386: f64 = f64::NAN;
        let mut v_6387: f64 = f64::NAN;
        let mut e_6388: f64 = f64::NAN;
        let mut a_6389: f64 = f64::NAN;
        let mut c_6390: Arr<f64> = <Arr<f64>>::u();
        let mut o_6391: i64 = 0;
        c_6390 = q_6380.gl_.get();
        n_6382 = 0;;
        'l1: while (n_6382 < self.g_LENS_6151.len()) {
            L_6383 = self.g_LENS_6151.get(n_6382);;
            a_6389 = ((0.5 + (0.28 * m::sin(((t_6381 * 0.5) + ((n_6382 as f64) * 2.1))))) + (q_6380.fla_.get() * 0.5));;
            a_6389 = (a_6389 * (1.0 - ((0.6 * q_6380.sh_.get()) * self.f_patchAt_919_1(L_6383[0], 20, t_6381))));;
            o_6391 = (S_6379.syn_.r().getif(L_6383[0]) - S_6379.sy_.r().getif(L_6383[0]));
            y_6385 = i64f(m::floor(((L_6383[1] - L_6383[3]) - 1.0)));;
            'l2: while ((y_6385 as f64) <= ((L_6383[1] + L_6383[3]) + 1.0)) {
                x_6384 = (L_6383[0] - L_6383[2]);;
                'l3: while (x_6384 <= (L_6383[0] + L_6383[2])) {
                    v_6387 = ((((y_6385 as f64) - L_6383[1]) - ((x_6384 - L_6383[0]) * L_6383[4])) / L_6383[3]);;
                    u_6386 = (m::abs((x_6384 - L_6383[0])) / (L_6383[2] + 0.5));;
                    e_6388 = ((1.0 - u_6386) - ((v_6387 * v_6387) * 0.8));;
                    if (e_6388 > 0.05) {
                        self.f_px_20_2(x_6384, (y_6385 + o_6391), &(if (e_6388 > 0.5) { q_6380.lw_.get() } else { c_6390.clone() }), (a_6389 * (if (e_6388 > 0.28) { 1.0 } else { 0.6 })));
                    }
                    x_6384 = x_6384 + 1.0;
                }
                y_6385 = y_6385 + 1;
            }
            n_6382 = n_6382 + 1;
        }
    }

    fn f_cracks_922(&self, S_6392: &R<S4>, q_6393: &R<S10>, t_6394: f64, op_6395: &Arr<f64>) {
        let mut n_6396: i64 = 0;
        let mut y_6397: i64 = 0;
        let mut x_6398: f64 = f64::NAN;
        let mut a_6399: f64 = f64::NAN;
        let mut b_6400: i64 = 0;
        let mut k_6401: f64 = f64::NAN;
        let mut w_6402: f64 = f64::NAN;
        let mut k_2_9310: f64 = f64::NAN;
        n_6396 = 0;;
        'l1: while (n_6396 < 3) {
            b_6400 = S_6392.byn_.r().getif(vg(&self.g_CRX_6152, n_6396));;
            w_6402 = op_6395.get(n_6396);;
            y_6397 = S_6392.syn_.r().getif(vg(&self.g_CRX_6152, n_6396));;
            'l2: while (y_6397 < b_6400) {
                x_6398 = S_6392.ck_.r().at(n_6396).get(y_6397);;
                k_6401 = (0.5 + (0.5 * m::sin(((((y_6397 as f64) * 0.45) + (t_6394 * 1.9)) + ((n_6396 * 2) as f64)))));;
                k_2_9310 = (k_6401 * k_6401);;
                a_6399 = m::min(1.0, ((0.42 + (0.4 * k_2_9310)) + w_6402));;
                self.f_px_20_2(x_6398, y_6397, &(if (w_6402 > 0.5) { q_6393.lw_.get() } else { q_6393.gl_.get() }), a_6399);
                if (w_6402 > 0.12) {
                    self.f_px_20_2((x_6398 + 1.0), y_6397, &q_6393.gl_.get(), m::min(1.0, (w_6402 * 1.6)));
                    if (w_6402 > 0.6) {
                        self.f_px_20_2((x_6398 - 1.0), y_6397, &q_6393.gl_.get(), (w_6402 * 0.8));
                    }
                }
                y_6397 = y_6397 + 1;
            }
            n_6396 = n_6396 + 1;
        }
    }

    fn f_trees_923(&self, S_6403: &R<S4>, n_6404: f64, f_6405: f64, age_6406: f64, c1_6407: &Arr<f64>, c2_6408: &Arr<f64>) {
        let mut L_6409: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_6410: i64 = 0;
        let mut q_6411: [f64; 4] = <[f64; 4]>::u();
        let mut k_6412: f64 = f64::NAN;
        L_6409 = S_6403.tr_.r().getf(n_6404);
        i_6410 = 0;;
        'l1: while (i_6410 < L_6409.len()) {
            'c1: {
                q_6411 = L_6409.get(i_6410);;
                if (q_6411[2] > (age_6406 * 90.0)) {
                    break 'c1;
                }
                k_6412 = (if tr(q_6411[3]) { 0.8 } else { 1.0 });;
                self.f_px_20_0(q_6411[0], q_6411[1], &c1_6407, (f_6405 * k_6412));
                if !tr(q_6411[3]) {
                    self.f_px_20_0((q_6411[0] + 1.0), q_6411[1], &c1_6407, (f_6405 * 0.85));
                }
                self.f_px_20_0((q_6411[0] - 1.0), q_6411[1], &c2_6408, (f_6405 * 0.4));
                self.f_px_20_0(q_6411[0], (q_6411[1] + 1.0), &c2_6408, (f_6405 * 0.35));
            }
            i_6410 = i_6410 + 1;
        }
    }

    fn f_lightF_924(&self, S_6413: &R<S4>, q_6414: &R<S10>) {
        let mut x_6415: i64 = 0;
        let mut y_6416: i64 = 0;
        let mut n_6417: i64 = 0;
        let mut i_6418: i64 = 0;
        let mut s_6419: [f64; 2] = <[f64; 2]>::u();
        let mut w_6420: f64 = f64::NAN;
        let mut a_6421: f64 = f64::NAN;
        let mut c_6422: f64 = f64::NAN;
        let mut l_6423: f64 = f64::NAN;
        let mut u_6424: f64 = f64::NAN;
        let mut L_6425: Ta<f32> = <Ta<f32>>::u();
        let mut N_6426: Ta<f32> = <Ta<f32>>::u();
        let mut t_6427: f64 = f64::NAN;
        let mut o_6428: i64 = 0;
        let mut rw_6429: i64 = 0;
        let mut y_2_9315: i64 = 0;
        let mut u_3_9317: f64 = f64::NAN;
        let mut x_3_9322: i64 = 0;
        let mut a_3_9324: f64 = f64::NAN;
        L_6425 = S_6413.lf_.get();
        N_6426 = S_6413.wd_.get();
        t_6427 = S_6413.d[3].get();
        o_6428 = (i32f((S_6413.d[9].get() * 2.0)) | i32i(0));
        y_6416 = 24;;
        'l1: while (y_6416 < 64) {
            u_6424 = (((y_6416 - 25) as f64) / 36.0);;
            l_6423 = ((q_6414.top_.get() * m::pow(m::max(0.0, (1.0 - u_6424)), 1.35)) + (q_6414.deep_.get() * u_6424));;
            rw_6429 = i32i(i32i((i32i(((y_6416 * 2) + (i32f((t_6427 * 0.7)) | i32i(0)))) & i32i(63))) << (8 & 31));;
            i_6418 = (y_6416 * 128);;
            x_6415 = 0;;
            'l2: while (x_6415 < 128) {
                a_6421 = N_6426.get((rw_6429 + (i32i((x_6415 + o_6428)) & i32i(255))));;
                L_6425.set(i_6418, (l_6423 + (if (a_6421 > 0.6) { 1.7 } else { (if (a_6421 < 0.4) { (-1.7) } else { 0.0 }) })));;
                x_6415 = x_6415 + 1; i_6418 = i_6418 + 1;
            }
            y_6416 = y_6416 + 1;
        }
        n_6417 = 0;;
        'l3: while (n_6417 < self.g_SHF_6153.len()) {
            s_6419 = self.g_SHF_6153.get(n_6417);;
            y_2_9315 = S_6413.byn_.r().getif(s_6419[0]);;
            'l4: while (y_2_9315 < 60) {
                u_3_9317 = (((y_2_9315 - 26) as f64) / 34.0);;
                c_6422 = (s_6419[0] + (((y_2_9315 - 26) as f64) * q_6414.sl_.get()));;
                w_6420 = ((s_6419[1] * 0.55) + (u_3_9317 * 2.6));;
                a_3_9324 = ((q_6414.shf_.get() * (1.0 - (0.85 * u_3_9317))) * (0.72 + (0.28 * m::sin(((t_6427 * 0.55) + ((n_6417 as f64) * 1.9))))));;
                if (q_6414.sh_.get() > 0.01) {
                    a_3_9324 = (a_3_9324 * (1.0 - ((0.9 * q_6414.sh_.get()) * self.f_patchAt_919_1(s_6419[0], 26, t_6427))));;
                }
                a_3_9324 = (a_3_9324 + ((q_6414.fla_.get() * 9.0) * (1.0 - (0.6 * u_3_9317))));;
                x_3_9322 = 0.max(i64f(m::ceil((c_6422 - w_6420))));;
                'l5: while (((x_3_9322 as f64) <= (c_6422 + w_6420)) && (x_3_9322 < 128)) {
                    { let t0 = ((y_2_9315 * 128) + x_3_9322); let t1 = L_6425.get(t0); let t2 = (t1 + a_3_9324); L_6425.set(t0, t2);  };
                    x_3_9322 = x_3_9322 + 1;
                }
                y_2_9315 = y_2_9315 + 1;
            }
            n_6417 = n_6417 + 1;
        }
    }

    fn f_waterPx_925(&self, S_6430: &R<S4>, q_6431: &R<S10>) {
        let mut x_6432: i64 = 0;
        let mut y_6433: i64 = 0;
        let mut i_6434: i64 = 0;
        let mut p_6435: i64 = 0;
        let mut l_6436: f64 = f64::NAN;
        let mut g_6437: f64 = f64::NAN;
        let mut e_6438: f64 = f64::NAN;
        let mut F_6439: Ta<u8> = <Ta<u8>>::u();
        let mut R_6440: Ta<u8> = <Ta<u8>>::u();
        let mut L_6441: Ta<f32> = <Ta<f32>>::u();
        let mut A_6442: Arr<f64> = <Arr<f64>>::u();
        let mut B_6443: Arr<f64> = <Arr<f64>>::u();
        let mut GW_6444: Ta<f32> = <Ta<f32>>::u();
        let mut GR_6445: Ta<f32> = <Ta<f32>>::u();
        let mut m_6446: f64 = f64::NAN;
        let mut r1_6447: f64 = f64::NAN;
        let mut g1_6448: f64 = f64::NAN;
        let mut b1_6449: f64 = f64::NAN;
        let mut l_2_9330: i64 = 0;
        F_6439 = self.g_fb_5.clone();
        R_6440 = S_6430.ro_.get();
        L_6441 = S_6430.lf_.get();
        A_6442 = q_6431.wc_.get();
        B_6443 = q_6431.rc_.get();
        GW_6444 = S_6430.gw_.get();
        GR_6445 = S_6430.gr_.get();
        m_6446 = q_6431.dim_.get();
        x_6432 = 0;;
        'l1: while (x_6432 < 128) {
            y_6433 = S_6430.byn_.r().geti(x_6432);;
            'l2: while (y_6433 < 64) {
                i_6434 = ((y_6433 * 128) + x_6432);;
                if (S_6430.sc_.r().geti(i_6434) == 1) {
                    break 'l2;
                }
                l_6436 = (L_6441.get(i_6434) * m_6446);;
                l_2_9330 = (if (l_6436 < 0.0) { 0 } else { (if (l_6436 > 31.0) { 31 } else { (i32f(l_6436) | i32i(0)) }) });;
                p_6435 = (i_6434 * 3);;
                r1_6447 = (R_6440.geti((l_2_9330 * 3)) as f64);;
                g1_6448 = (R_6440.geti(((l_2_9330 * 3) + 1)) as f64);;
                b1_6449 = (R_6440.geti(((l_2_9330 * 3) + 2)) as f64);;
                g_6437 = ((GW_6444.get(i_6434) * q_6431.wa_.get()) * m_6446);;
                if (g_6437 > 0.0) {
                    r1_6447 = (r1_6447 + ((A_6442.get(0) - r1_6447) * g_6437));;
                    g1_6448 = (g1_6448 + ((A_6442.get(1) - g1_6448) * g_6437));;
                    b1_6449 = (b1_6449 + ((A_6442.get(2) - b1_6449) * g_6437));;
                }
                e_6438 = ((GR_6445.get(i_6434) * q_6431.ra_.get()) * m_6446);;
                if (e_6438 > 0.0) {
                    r1_6447 = (r1_6447 + ((B_6443.get(0) - r1_6447) * e_6438));;
                    g1_6448 = (g1_6448 + ((B_6443.get(1) - g1_6448) * e_6438));;
                    b1_6449 = (b1_6449 + ((B_6443.get(2) - b1_6449) * e_6438));;
                }
                F_6439.set(p_6435, r1_6447);;
                F_6439.set((p_6435 + 1), g1_6448);;
                F_6439.set((p_6435 + 2), b1_6449);;
                y_6433 = y_6433 + 1;
            }
            x_6432 = x_6432 + 1;
        }
    }

    fn f_drift_948(&self, S_6739: &R<S4>, t_6740: f64, v_6741: f64, c_6742: &Arr<f64>) {
        let mut i_6743: i64 = 0;
        let mut j_6744: i64 = 0;
        let mut x_6745: f64 = f64::NAN;
        let mut y_6746: f64 = f64::NAN;
        let mut u_6747: f64 = f64::NAN;
        let mut L_6748: f64 = f64::NAN;
        i_6743 = 0;;
        'l1: while (i_6743 < 16) {
            u_6747 = (((t_6740 * (0.13 + (0.07 * self.f_hsh_84_1(((i_6743 as f64) * 3.2))))) + self.f_hsh_84_1(((i_6743 as f64) * 6.1))) % 1.0);;
            L_6748 = (12.0 + (12.0 * self.f_hsh_84_1(((i_6743 as f64) * 2.9))));;
            x_6745 = ((u_6747 * 170.0) - 16.0);;
            j_6744 = 0;;
            'l2: while ((j_6744 as f64) < L_6748) {
                'c2: {
                    y_6746 = (((32 + ((i_6743 * 7) % 25)) as f64) + (2.4 * m::sin((((x_6745 - (j_6744 as f64)) * 0.07) + (i_6743 as f64)))));;
                    if (((((x_6745 - (j_6744 as f64)) < 0.0) || ((x_6745 - (j_6744 as f64)) > 127.0)) || (y_6746 < (S_6739.byn_.r().geti((i32f((x_6745 - (j_6744 as f64))) | i32i(0))) as f64))) || (y_6746 > (S_6739.fy_.r().geti((i32f((x_6745 - (j_6744 as f64))) | i32i(0))) as f64))) {
                        break 'c2;
                    }
                    self.f_px_20_0((x_6745 - (j_6744 as f64)), y_6746, &c_6742, ((v_6741 * 0.6) * m::sin((((j_6744 as f64) / L_6748) * 3.141592653589793))));
                }
                j_6744 = j_6744 + 1;
            }
            i_6743 = i_6743 + 1;
        }
    }

    fn f_smoke_926(&self, S_6450: &R<S4>, n_6451: i64, x0_6452: f64, y0_6453: f64, wd_6454: f64, cur_6455: f64, t_6456: f64, c1_6457: &Arr<f64>, c2_6458: &Arr<f64>, c3_6459: &Arr<f64>, str_6460: f64) {
        let mut x_6461: i64 = 0;
        let mut y_6462: f64 = f64::NAN;
        let mut h_6463: f64 = f64::NAN;
        let mut u_6464: f64 = f64::NAN;
        let mut hw_6465: f64 = f64::NAN;
        let mut cx_6466: f64 = f64::NAN;
        let mut d_6467: f64 = f64::NAN;
        let mut k_6468: f64 = f64::NAN;
        let mut p_6469: f64 = f64::NAN;
        let mut c_6470: f64 = f64::NAN;
        let mut r_6471: f64 = f64::NAN;
        let mut g_6472: f64 = f64::NAN;
        let mut b_6473: f64 = f64::NAN;
        let mut F_6474: Ta<u8> = <Ta<u8>>::u();
        let mut a_6475: f64 = f64::NAN;
        let mut top_6476: i64 = 0;
        let mut L_6477: f64 = f64::NAN;
        let mut l_6478: f64 = f64::NAN;
        let mut rr_6479: f64 = f64::NAN;
        let mut d_2_9349: f64 = f64::NAN;
        F_6474 = self.g_fb_5.clone();
        top_6476 = (S_6450.byn_.r().geti(self.f_clamp_2_1((i32f((x0_6452 + (cur_6455 * 6.0))) | i32i(0)), 0, 127)) + 1);
        L_6477 = m::max(8.0, (y0_6453 - (top_6476 as f64)));
        y_6462 = y0_6453;;
        'l1: while (y_6462 > (top_6476 as f64)) {
            h_6463 = (y0_6453 - y_6462);;
            u_6464 = (h_6463 / L_6477);;
            a_6475 = ((str_6460 * (1.0 - m::pow(u_6464, 2.2))) * 0.95);;
            if (a_6475 < 0.04) {
                break 'l1;
            }
            hw_6465 = (((wd_6454 * 0.75) + 0.35) + (h_6463 * 0.17));;
            cx_6466 = ((x0_6452 + ((cur_6455 * h_6463) * 0.55)) + ((0.15 + (h_6463 * 0.055)) * m::sin((((h_6463 * 0.3) - (t_6456 * 1.3)) + ((n_6451 as f64) * 1.7)))));;
            l_6478 = (hw_6465 + ((0.35 * m::sin((((h_6463 * 0.75) - (t_6456 * 2.6)) + (n_6451 as f64)))) * m::min(1.0, (h_6463 * 0.2))));;
            rr_6479 = (hw_6465 + ((0.35 * m::sin(((((h_6463 * 0.62) - (t_6456 * 2.3)) + ((n_6451 * 2) as f64)) + 2.0))) * m::min(1.0, (h_6463 * 0.2))));;
            r_6471 = (c1_6457.get(0) + ((c3_6459.get(0) - c1_6457.get(0)) * u_6464));;
            g_6472 = (c1_6457.get(1) + ((c3_6459.get(1) - c1_6457.get(1)) * u_6464));;
            b_6473 = (c1_6457.get(2) + ((c3_6459.get(2) - c1_6457.get(2)) * u_6464));;
            x_6461 = 0.max(i64f(m::floor((cx_6466 - l_6478))));;
            'l2: while (((x_6461 as f64) <= (cx_6466 + rr_6479)) && (x_6461 < 128)) {
                'c2: {
                    if (y_6462 < (S_6450.byn_.r().geti(x_6461) as f64)) {
                        break 'c2;
                    }
                    d_6467 = (((x_6461 as f64) + 0.5) - cx_6466);;
                    d_2_9349 = (if (d_6467 < 0.0) { ((-d_6467) / l_6478) } else { (d_6467 / rr_6479) });;
                    if (d_2_9349 > 1.0) {
                        break 'c2;
                    }
                    k_6468 = (a_6475 * (if (d_2_9349 > 0.74) { 0.55 } else { 1.0 }));;
                    c_6470 = (if (d_2_9349 > 0.74) { 0.3 } else { (if (((x_6461 as f64) + 0.5) < (cx_6466 + (hw_6465 * 0.12))) { 0.0 } else { 0.16 }) });;
                    p_6469 = (((y_6462 * 128.0) + (x_6461 as f64)) * 3.0);;
                    { let t0 = p_6469; let t1 = F_6474.getif(t0); let t2 = ((t1 as f64) + (((r_6471 + ((c2_6458.get(0) - r_6471) * c_6470)) - (F_6474.getif(p_6469) as f64)) * k_6468)); F_6474.setf(t0, t2);  };
                    { let t3 = (p_6469 + 1.0); let t4 = F_6474.getif(t3); let t5 = ((t4 as f64) + (((g_6472 + ((c2_6458.get(1) - g_6472) * c_6470)) - (F_6474.getif((p_6469 + 1.0)) as f64)) * k_6468)); F_6474.setf(t3, t5);  };
                    { let t6 = (p_6469 + 2.0); let t7 = F_6474.getif(t6); let t8 = ((t7 as f64) + (((b_6473 + ((c2_6458.get(2) - b_6473) * c_6470)) - (F_6474.getif((p_6469 + 2.0)) as f64)) * k_6468)); F_6474.setf(t6, t8);  };
                }
                x_6461 = x_6461 + 1;
            }
            y_6462 = y_6462 - 1.0;
        }
    }

    fn f_sceneryPx_927(&self, S_6480: &R<S4>, q_6481: &R<S10>) {
        let mut x_6482: i64 = 0;
        let mut y_6483: i64 = 0;
        let mut i_6484: i64 = 0;
        let mut k_6485: i64 = 0;
        let mut p_6486: i64 = 0;
        let mut v_6487: f64 = f64::NAN;
        let mut a_6488: Arr<f64> = <Arr<f64>>::u();
        let mut b_6489: Arr<f64> = <Arr<f64>>::u();
        let mut F_6490: Ta<u8> = <Ta<u8>>::u();
        let mut t_6491: f64 = f64::NAN;
        let mut n_6492: i64 = 0;
        let mut e_6493: f64 = f64::NAN;
        let mut m_6494: f64 = f64::NAN;
        let mut r_6495: f64 = f64::NAN;
        let mut g_6496: f64 = f64::NAN;
        let mut bl_6497: f64 = f64::NAN;
        let mut tt_6498: f64 = f64::NAN;
        let mut v_2_9358: f64 = f64::NAN;
        let mut a_2_9361: Arr<f64> = <Arr<f64>>::u();
        let mut e_3_9365: f64 = f64::NAN;
        let mut e_4_9366: f64 = f64::NAN;
        let mut e_5_9367: f64 = f64::NAN;
        let mut tt_3_9369: i64 = 0;
        F_6490 = self.g_fb_5.clone();
        t_6491 = S_6480.d[3].get();
        m_6494 = q_6481.dim_.get();
        y_6483 = 37;;
        'l1: while (y_6483 < 64) {
            x_6482 = 0;;
            'l2: while (x_6482 < 128) {
                'c2: {
                    i_6484 = ((y_6483 * 128) + x_6482);;
                    k_6485 = S_6480.sc_.r().geti(i_6484);;
                    if !(k_6485 != 0) {
                        break 'c2;
                    }
                    n_6492 = S_6480.id_.r().geti(i_6484);;
                    if ((n_6492 == (20 + 3)) && ((y_6483 as f64) < q_6481.ft_.get())) {
                        break 'c2;
                    }
                    v_6487 = S_6480.tn_.r().get(i_6484);;
                    p_6486 = (i_6484 * 3);;
                    if (k_6485 == 1) {
                        a_6488 = q_6481.k1_.get();;
                        b_6489 = q_6481.k2_.get();;
                    } else {
                        if (k_6485 == 4) {
                            a_6488 = q_6481.x1_.get();;
                            b_6489 = q_6481.x2_.get();;
                            e_6493 = m::sin(((((y_6483 as f64) * 0.36) + (t_6491 * 1.5)) + ((n_6492 as f64) * 1.7)));;
                            v_6487 = (v_6487 + (if (e_6493 > 0.3) { ((e_6493 - 0.3) * 0.7) } else { 0.0 }));;
                        } else {
                            a_6488 = q_6481.h1_.get();;
                            b_6489 = q_6481.h2_.get();;
                            if (k_6485 == 3) {
                                a_6488 = { let a_ = q_6481.hot_.get(); b_6489 = a_.clone(); a_ };;
                            } else {
                                tt_6498 = S_6480.nz_.r().get((i32i(i32i((i32i((y_6483 * 6)) & i32i(63))) << (8 & 31)) + (i32i((x_6482 * 9)) & i32i(255))));;
                                if ((tt_6498 > 0.66) && (v_6487 > 0.2)) {
                                    b_6489 = a_6488.clone();;
                                    a_6488 = q_6481.hot_.get();;
                                    v_6487 = (0.45 + (0.4 * m::sin((((t_6491 * 1.3) + ((y_6483 as f64) * 0.5)) + (n_6492 as f64)))));;
                                }
                            }
                        }
                    }
                    v_2_9358 = (if (v_6487 < 0.0) { 0.0 } else { (if (v_6487 > 1.0) { 1.0 } else { v_6487 }) });;
                    r_6495 = (b_6489.get(0) + ((a_6488.get(0) - b_6489.get(0)) * v_2_9358));;
                    g_6496 = (b_6489.get(1) + ((a_6488.get(1) - b_6489.get(1)) * v_2_9358));;
                    bl_6497 = (b_6489.get(2) + ((a_6488.get(2) - b_6489.get(2)) * v_2_9358));;
                    if (k_6485 == 1) {
                        e_3_9365 = ((S_6480.gw_.r().get(i_6484) * q_6481.wa_.get()) * 0.55);;
                        r_6495 = (r_6495 + ((q_6481.wc_.r().get(0) - r_6495) * e_3_9365));;
                        g_6496 = (g_6496 + ((q_6481.wc_.r().get(1) - g_6496) * e_3_9365));;
                        bl_6497 = (bl_6497 + ((q_6481.wc_.r().get(2) - bl_6497) * e_3_9365));;
                        e_4_9366 = ((S_6480.gr_.r().get(i_6484) * q_6481.ra_.get()) * 0.7);;
                        r_6495 = (r_6495 + ((q_6481.rc_.r().get(0) - r_6495) * e_4_9366));;
                        g_6496 = (g_6496 + ((q_6481.rc_.r().get(1) - g_6496) * e_4_9366));;
                        bl_6497 = (bl_6497 + ((q_6481.rc_.r().get(2) - bl_6497) * e_4_9366));;
                    }
                    if ((q_6481.snow_.get() > 0.02) && (k_6485 != 3)) {
                        tt_3_9369 = S_6480.tp_.r().geti(i_6484);;
                        e_5_9367 = (((q_6481.snow_.get() * (if (k_6485 == 1) { 6.0 } else { 2.6 })) - (tt_3_9369 as f64)) - (1.6 * S_6480.nz_.r().get((i32i(i32i(9) << (8 & 31)) + (i32i((x_6482 * 4)) & i32i(255))))));;
                        if (e_5_9367 > 0.0) {
                            a_2_9361 = (if ((tt_3_9369 == 0) || (e_5_9367 > 0.7)) { q_6481.w1_.get() } else { q_6481.w2_.get() });;
                            r_6495 = a_2_9361.get(0);;
                            g_6496 = a_2_9361.get(1);;
                            bl_6497 = a_2_9361.get(2);;
                        }
                    }
                    if (m_6494 < 0.99) {
                        r_6495 = (r_6495 * m_6494);;
                        g_6496 = (g_6496 * m_6494);;
                        bl_6497 = (bl_6497 * m_6494);;
                    }
                    F_6490.set(p_6486, r_6495);;
                    F_6490.set((p_6486 + 1), g_6496);;
                    F_6490.set((p_6486 + 2), bl_6497);;
                }
                x_6482 = x_6482 + 1;
            }
            y_6483 = y_6483 + 1;
        }
    }

    fn f_hl_24_1(&self, x_388: f64, y_389: f64, w_390: i64, c_391: &Arr<f64>, a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_0((x_388 + (i_393 as f64)), y_389, &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_collapse_938(&self, S_6632: &R<S4>, dt_6633: f64, p_6634: f64, q_6635: &R<S10>) {
        let mut i_6636: i64 = 0;
        let mut d_6637: R<S16> = <R<S16>>::u();
        let mut x_6638: i64 = 0;
        let mut y_6639: i64 = 0;
        let mut k_6640: f64 = f64::NAN;
        let mut n_6641: f64 = f64::NAN;
        let mut e_6642: f64 = f64::NAN;
        let mut Q_6643: RngF = <RngF>::u();
        let mut i_3_9435: i64 = 0;
        let mut d_3_9437: R<S16> = <R<S16>>::u();
        let mut k_3_9442: f64 = f64::NAN;
        if ((p_6634 < 0.1) && !tr(S_6632.d[22].get())) {
            S_6632.d[22].set(1.0);;
            Q_6643 = RngF::of(91.0);
            i_6636 = 0;;
            'l1: while (i_6636 < 26) {
                d_6637 = S_6632.db_.r().get(i_6636);;
                {  let t0 = (if (i_6636 < 6) { ((100 + ((i32i(i_6636) & i32i(1)) * 2)) as f64) } else { (98.0 + (Q_6643.clone().next() * 9.0)) }); d_6637.x_.set(t0); };
                {  let t1 = (if (i_6636 < 6) { (44.0 + ((i_6636 as f64) * 1.6)) } else { (42.0 + (Q_6643.clone().next() * 12.0)) }); d_6637.y_.set(t1); };
                {  let t2 = ((Q_6643.clone().next() - 0.4) * ((if (i_6636 < 6) { 6 } else { 12 }) as f64)); d_6637.vx_.set(t2); };
                {  let t3 = (-6.0 * Q_6643.clone().next()); d_6637.vy_.set(t3); };
                d_6637.l_.set(0.0);;
                i_6636 = i_6636 + 1;
            }
        }
        if (p_6634 > 12.0) {
            S_6632.d[22].set(0.0);;
            return;
        }
        y_6639 = 40;;
        'l2: while (y_6639 < 62) {
            x_6638 = 88;;
            'l3: while (x_6638 < 120) {
                'c3: {
                    e_6642 = ((1.0 - m::sq(((((x_6638 - 102) as f64) - (p_6634 * 0.5)) / (4.0 + (p_6634 * 2.6))))) - m::sq((((y_6639 - 55) as f64) / (8.0 - (p_6634 * 0.25)))));;
                    if (e_6642 < 0.0) {
                        break 'c3;
                    }
                    n_6641 = S_6632.nz_.r().get((i32i(i32i((i32i(((y_6639 * 4) + (i32f((p_6634 * 6.0)) | i32i(0)))) & i32i(63))) << (8 & 31)) + (i32i((x_6638 * 3)) & i32i(255))));;
                    k_6640 = ((e_6642 + ((n_6641 - 0.5) * 0.9)) - 0.1);;
                    if (k_6640 > 0.0) {
                        self.f_px_20_1(x_6638, y_6639, &(if (y_6639 < 53) { q_6635.s1_.get() } else { q_6635.s2_.get() }), (((if (k_6640 > 0.45) { 0.62 } else { (if (k_6640 > 0.2) { 0.42 } else { 0.22 }) }) * m::min(1.0, (p_6634 * 1.5))) * (1.0 - (p_6634 / 12.0))));
                    }
                }
                x_6638 = x_6638 + 1;
            }
            y_6639 = y_6639 + 1;
        }
        i_3_9435 = 0;;
        'l4: while (i_3_9435 < 26) {
            d_3_9437 = S_6632.db_.r().get(i_3_9435);;
            if (d_3_9437.y_.get() < 60.0) {
                {  let t4 = d_3_9437.vy_.get(); let t5 = (t4 + (9.0 * dt_6633)); d_3_9437.vy_.set(t5);  };
                if (d_3_9437.vy_.get() > 9.0) {
                    d_3_9437.vy_.set(9.0);;
                }
                {  let t6 = d_3_9437.x_.get(); let t7 = (t6 + (d_3_9437.vx_.get() * dt_6633)); d_3_9437.x_.set(t7);  };
                {  let t8 = d_3_9437.y_.get(); let t9 = (t8 + (d_3_9437.vy_.get() * dt_6633)); d_3_9437.y_.set(t9);  };
                {  let t10 = d_3_9437.vx_.get(); let t11 = (t10 * (1.0 - (dt_6633 * 0.6))); d_3_9437.vx_.set(t11);  };
            }
            k_3_9442 = (if (d_3_9437.y_.get() >= 60.0) { { {  let t12 = d_3_9437.l_.get(); let t13 = (t12 + dt_6633); d_3_9437.l_.set(t13);  }; m::max(0.0, (1.0 - (d_3_9437.l_.get() / 2.0))) } } else { 1.0 });;
            if (i_3_9435 < 6) {
                self.f_hl_24_1(d_3_9437.x_.get(), d_3_9437.y_.get(), 3, &q_6635.h1_.get(), k_3_9442);
                self.f_hl_24_1((d_3_9437.x_.get() + ((i32i(i_3_9435) & i32i(1)) as f64)), (d_3_9437.y_.get() + 1.0), 2, &q_6635.h2_.get(), k_3_9442);
            } else {
                self.f_px_20_0(d_3_9437.x_.get(), d_3_9437.y_.get(), &Arr::of(vec![255.0, 240.0, 176.0]), (k_3_9442 * (0.55 + (0.45 * m::sin(((p_6634 * 4.0) + (i_3_9435 as f64)))))));
            }
            i_3_9435 = i_3_9435 + 1;
        }
    }

    fn f_wing_933(&self, X0_6556: i64, hy_6557: f64, dir_6558: f64, side_6559: i64, h1_6560: f64, h2_6561: f64, c0_6562: &Arr<f64>, c1_6563: &Arr<f64>, c2_6564: &Arr<f64>) {
        let mut i_6565: i64 = 0;
        let mut j_6566: i64 = 0;
        let mut v_6567: f64 = f64::NAN;
        let mut y_6568: i64 = 0;
        let mut x_6569: f64 = f64::NAN;
        let mut ch_6570: i64 = 0;
        let mut a_6571: f64 = f64::NAN;
        let mut py_6572: i64 = 0;
        let mut n_6573: i64 = 0;
        let mut k_6574: Arr<f64> = <Arr<f64>>::u();
        let mut d_6575: i64 = 0;
        let mut a_2_9400: i64 = 0;
        py_6572 = 999;
        n_6573 = 30;
        i_6565 = 0;;
        'l1: while (i_6565 <= n_6573) {
            'c1: {
                v_6567 = ((i_6565 as f64) / (n_6573 as f64));;
                y_6568 = i64f(m::round((hy_6557 + ((side_6559 as f64) * ((((2.0 * v_6567) * (1.0 - v_6567)) * h1_6560) + ((v_6567 * v_6567) * h2_6561))))));;
                if (y_6568 == py_6572) {
                    break 'c1;
                }
                d_6575 = (if ((py_6572 < 999) && ((y_6568 - py_6572).abs() > 1)) { 2 } else { 1 });;
                a_6571 = ((5.4 + v_6567) + (((8.6 * v_6567) * v_6567) * v_6567));;
                ch_6570 = (i64f(m::round(((13.8 + ((2.4 * v_6567) * v_6567)) - ((1.4 * v_6567) * (1.0 - v_6567))))) + 1);;
                a_2_9400 = i64f(m::round(a_6571));;
                ch_6570 = (ch_6570 - a_2_9400);;
                if (ch_6570 < 2) {
                    ch_6570 = 2;;
                }
                j_6566 = 0;;
                'l2: while (j_6566 < ch_6570) {
                    x_6569 = ((X0_6556 as f64) - (dir_6558 * ((a_2_9400 + j_6566) as f64)));;
                    k_6574 = (if (v_6567 > 0.72) { c2_6564.clone() } else { (if ((j_6566 as f64) > ((ch_6570 as f64) * 0.62)) { c2_6564.clone() } else { (if ((j_6566 < 1) && (v_6567 < 0.5)) { c0_6562.clone() } else { c1_6563.clone() }) }) });;
                    self.f_px_20_2(x_6569, y_6568, &k_6574, f64::NAN);
                    if (d_6575 > 1) {
                        self.f_px_20_2(x_6569, (y_6568 - side_6559), &k_6574, f64::NAN);
                    }
                    j_6566 = j_6566 + 1;
                }
                py_6572 = y_6568;;
            }
            i_6565 = i_6565 + 1;
        }
    }

    fn f_kite_934(&self, S_6576: &R<S4>, hx_6577: f64, hy_6578: f64, dir_6579: f64, t_6580: f64, c_6581: &R<S8>) {
        let mut hy_6578 = hy_6578;
        let mut x_6582: i64 = 0;
        let mut y_6583: i64 = 0;
        let mut h_6584: f64 = f64::NAN;
        let mut X0_6585: i64 = 0;
        let mut ph_6586: f64 = f64::NAN;
        let mut b_6587: f64 = f64::NAN;
        let mut g_6588: f64 = f64::NAN;
        let mut x_2_9406: i64 = 0;
        let mut y_3_9408: i64 = 0;
        X0_6585 = i64f(m::round(hx_6577));
        ph_6586 = (t_6580 * 1.7);
        b_6587 = m::sin(ph_6586);
        g_6588 = m::sin((ph_6586 - 0.9));
        hy_6578 = (hy_6578 + (0.9 * m::cos(ph_6586)));;
        x_6582 = 0;;
        'l1: while (x_6582 < 20) {
            y_6583 = i64f(m::round(((hy_6578 + 0.5) + (m::sin((((x_6582 as f64) * 0.34) - (t_6580 * 1.9))) * (0.2 + ((x_6582 as f64) * 0.1))))));;
            self.f_px_20_2(((X0_6585 as f64) - (dir_6579 * ((18 + x_6582) as f64))), y_6583, &(if (x_6582 < 12) { c_6581.k2_.get() } else { c_6581.k3_.get() }), (1.0 - ((x_6582 as f64) * 0.03)));
            if (x_6582 < 6) {
                self.f_px_20_2(((X0_6585 as f64) - (dir_6579 * ((18 + x_6582) as f64))), (y_6583 + 1), &c_6581.k3_.get(), f64::NAN);
            }
            x_6582 = x_6582 + 1;
        }
        self.f_wing_933(X0_6585, (hy_6578 - 1.0), dir_6579, (-1), (1.6 + (1.8 * b_6587)), (3.0 + (3.4 * g_6588)), &c_6581.k2_.get(), &c_6581.k3_.get(), &c_6581.k3_.get());
        self.f_wing_933(X0_6585, (hy_6578 + 1.0), dir_6579, 1, (5.6 - (2.0 * b_6587)), (8.0 - (3.6 * g_6588)), &c_6581.k0_.get(), &c_6581.k1_.get(), &c_6581.k2_.get());
        x_2_9406 = 0;;
        'l2: while (x_2_9406 < 20) {
            h_6584 = (if (x_2_9406 < 5) { (2.1 * m::sqrt((1.0 - (((5.4 - (x_2_9406 as f64)) * (5.4 - (x_2_9406 as f64))) / 31.0)))) } else { (2.1 * (1.0 - (((x_2_9406 - 5) as f64) / 17.0))) });;
            y_3_9408 = i64f(m::round((hy_6578 - h_6584)));;
            'l3: while (y_3_9408 <= i64f(m::round((hy_6578 + h_6584)))) {
                self.f_px_20_2(((X0_6585 as f64) - (dir_6579 * (x_2_9406 as f64))), y_3_9408, &(if ((((y_3_9408 as f64) < (hy_6578 - 0.9)) && (x_2_9406 > 1)) && (x_2_9406 < 12)) { c_6581.k0_.get() } else { (if ((y_3_9408 as f64) > (hy_6578 + 1.0)) { c_6581.k2_.get() } else { c_6581.k1_.get() }) }), f64::NAN);
                y_3_9408 = y_3_9408 + 1;
            }
            x_2_9406 = x_2_9406 + 1;
        }
    }

    fn f_haze_946(&self, S_6712: &R<S4>, c1_6713: &Arr<f64>, c2_6714: &Arr<f64>, a_6715: f64, y0_6716: i64, y1_6717: i64, o_6718: i64, side_6719: i64) {
        let mut x_6720: i64 = 0;
        let mut y_6721: i64 = 0;
        let mut p_6722: i64 = 0;
        let mut n_6723: f64 = f64::NAN;
        let mut k_6724: f64 = f64::NAN;
        let mut F_6725: Ta<u8> = <Ta<u8>>::u();
        let mut e_6726: f64 = f64::NAN;
        let mut c_6727: Arr<f64> = <Arr<f64>>::u();
        F_6725 = self.g_fb_5.clone();
        y_6721 = y0_6716;;
        'l1: while (y_6721 < y1_6717) {
            e_6726 = (m::min(1.0, ((((y_6721 - y0_6716) + 1) as f64) / 7.0)) * a_6715);;
            x_6720 = 0;;
            'l2: while (x_6720 < 128) {
                'c2: {
                    if ((y_6721 < S_6712.byn_.r().geti(x_6720)) && (y0_6716 > 20)) {
                        break 'c2;
                    }
                    n_6723 = S_6712.wd_.r().get((i32i(i32i((i32i((y_6721 * 3)) & i32i(63))) << (8 & 31)) + (i32i((x_6720 + o_6718)) & i32i(255))));;
                    k_6724 = (e_6726 * (if (n_6723 > 0.62) { 1.0 } else { (if (n_6723 > 0.48) { 0.78 } else { (if (n_6723 > 0.34) { 0.5 } else { 0.28 }) }) }));;
                    if (side_6719 != 0) {
                        k_6724 = (k_6724 * self.f_clamp_2_0((((((side_6719 - x_6720) as f64) + (((y_6721 - 40) as f64) * 1.1)) + (n_6723 * 26.0)) / 20.0), 0, 1));;
                    }
                    if (k_6724 < 0.02) {
                        break 'c2;
                    }
                    p_6722 = (((y_6721 * 128) + x_6720) * 3);;
                    c_6727 = (if (n_6723 > 0.55) { c1_6713.clone() } else { c2_6714.clone() });
                    { let t0 = p_6722; let t1 = F_6725.geti(t0); let t2 = ((t1 as f64) + ((c_6727.get(0) - (F_6725.geti(p_6722) as f64)) * k_6724)); F_6725.set(t0, t2);  };
                    { let t3 = (p_6722 + 1); let t4 = F_6725.geti(t3); let t5 = ((t4 as f64) + ((c_6727.get(1) - (F_6725.geti((p_6722 + 1)) as f64)) * k_6724)); F_6725.set(t3, t5);  };
                    { let t6 = (p_6722 + 2); let t7 = F_6725.geti(t6); let t8 = ((t7 as f64) + ((c_6727.get(2) - (F_6725.geti((p_6722 + 2)) as f64)) * k_6724)); F_6725.set(t6, t8);  };
                }
                x_6720 = x_6720 + 1;
            }
            y_6721 = y_6721 + 1;
        }
    }

    fn f_motes_936(&self, S_6612: &R<S4>, dt_6613: f64, n_6614: i64, cur_6615: f64, c1_6616: &Arr<f64>, c2_6617: &Arr<f64>, a_6618: f64) {
        let mut i_6619: i64 = 0;
        let mut p_6620: Arr<f64> = <Arr<f64>>::u();
        let mut L_6621: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut k_6622: f64 = f64::NAN;
        L_6621 = S_6612.mo_.get();
        i_6619 = 0;;
        'l1: while (i_6619 < n_6614) {
            'c1: {
                p_6620 = L_6621.get(i_6619);;
                {  let t0 = p_6620.get(0); let t1 = (t0 + (dt_6613 * ((0.8 + p_6620.get(2)) + (cur_6615 * (6.0 + (5.0 * p_6620.get(2))))))); p_6620.set(0, t1);  };
                {  let t2 = p_6620.get(1); let t3 = (t2 - (dt_6613 * (0.5 + (p_6620.get(2) * 0.7)))); p_6620.set(1, t3);  };
                if (p_6620.get(0) > 128.0) {
                    {  let t4 = p_6620.get(0); let t5 = (t4 - 128.0); p_6620.set(0, t5);  };
                }
                if (p_6620.get(1) < 27.0) {
                    p_6620.set(1, 60.0);;
                }
                if ((p_6620.get(1) < ((S_6612.byn_.r().geti((i32f(p_6620.get(0)) | i32i(0))) + 1) as f64)) || (p_6620.get(1) > (S_6612.fy_.r().geti((i32f(p_6620.get(0)) | i32i(0))) as f64))) {
                    break 'c1;
                }
                k_6622 = (a_6618 * (0.55 + (0.45 * m::sin(((S_6612.d[3].get() * 0.8) + p_6620.get(3))))));;
                self.f_px_20_0(p_6620.get(0), p_6620.get(1), &(if ((i_6619 % 4) != 0) { c1_6616.clone() } else { c2_6617.clone() }), k_6622);
                if ((i_6619 % 5) == 0) {
                    self.f_px_20_0((p_6620.get(0) + 1.0), p_6620.get(1), &c1_6616, (k_6622 * 0.8));
                }
                if (cur_6615 > 0.8) {
                    self.f_px_20_0((p_6620.get(0) - 1.0), p_6620.get(1), &c1_6616, (k_6622 * 0.6));
                    self.f_px_20_0((p_6620.get(0) - 2.0), p_6620.get(1), &c1_6616, (k_6622 * 0.35));
                }
            }
            i_6619 = i_6619 + 1;
        }
    }

    fn f_ribbon_932(&self, S_6543: &R<S4>, hx_6544: f64, dir_6545: f64, t_6546: f64, c_6547: &R<S8>) {
        let mut i_6548: i64 = 0;
        let mut x_6549: i64 = 0;
        let mut y_6550: f64 = f64::NAN;
        let mut h_6551: i64 = 0;
        let mut j_6552: i64 = 0;
        let mut L_6553: i64 = 0;
        let mut u_6554: f64 = f64::NAN;
        let mut g_6555: f64 = f64::NAN;
        let mut y_2_9392: i64 = 0;
        L_6553 = 40;
        i_6548 = L_6553;;
        'l1: while (i_6548 >= 0) {
            'c1: {
                x_6549 = i64f(m::round((hx_6544 - ((i_6548 as f64) * dir_6545))));;
                if ((x_6549 < 0) || (x_6549 > 127)) {
                    break 'c1;
                }
                u_6554 = ((i_6548 as f64) / (L_6553 as f64));;
                y_6550 = ((45.0 + (4.5 * m::sin((((x_6549 as f64) * 0.045) + 1.0)))) + (m::sin((((i_6548 as f64) * 0.26) - (t_6546 * 2.1))) * (0.5 + (3.4 * u_6554))));;
                h_6551 = (if (i_6548 < 2) { 1 } else { (if (i_6548 < 5) { 2 } else { (if (u_6554 < 0.55) { 3 } else { (if (u_6554 < 0.82) { 2 } else { 1 }) }) }) });;
                y_2_9392 = i64f(m::round((y_6550 - ((h_6551 as f64) / 2.0))));;
                j_6552 = 0;;
                'l2: while (j_6552 < h_6551) {
                    self.f_px_20_1(x_6549, (y_2_9392 + j_6552), &(if (j_6552 == 0) { c_6547.r1_.get() } else { (if ((j_6552 == (h_6551 - 1)) && (h_6551 > 1)) { c_6547.r3_.get() } else { c_6547.r2_.get() }) }), 0.95);
                    j_6552 = j_6552 + 1;
                }
                g_6555 = m::sin(((((i_6548 as f64) * 0.26) - (t_6546 * 2.1)) + 1.3));;
                if ((i_6548 > 4) && (u_6554 < 0.86)) {
                    self.f_px_20_1(x_6549, (y_2_9392 - 1), &c_6547.r1_.get(), 0.5);
                    if (g_6555 > (-0.2)) {
                        self.f_px_20_1(x_6549, (y_2_9392 - 2), &c_6547.r1_.get(), 0.32);
                    }
                }
                if ((h_6551 > 1) && (((i_6548 + (i32f((t_6546 * 5.0)) | i32i(0))) % 7) < 2)) {
                    self.f_px_20_1(x_6549, (y_2_9392 + 1), &Arr::of(vec![255.0, 255.0, 255.0]), 0.9);
                }
            }
            i_6548 = i_6548 - 1;
        }
    }

    fn f_block_928(&self, S_6499: &R<S4>, q_6500: &R<S10>, dy_6501: i64) {
        let mut x_6502: i64 = 0;
        let mut y_6503: i64 = 0;
        let mut o_6504: i64 = 0;
        let mut h_6505: f64 = f64::NAN;
        let mut l_6506: i64 = 0;
        let mut R_6507: Ta<u8> = <Ta<u8>>::u();
        let mut c_6508: Arr<f64> = <Arr<f64>>::u();
        o_6504 = (S_6499.byn_.r().geti(70) - S_6499.by_.r().geti(70));
        R_6507 = S_6499.ri_.get();
        c_6508 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);
        x_6502 = 0;;
        'l1: while (x_6502 < self.g_BLK_6155.len()) {
            h_6505 = self.g_BLK_6155.get(x_6502);;
            y_6503 = 0;;
            'l2: while ((y_6503 as f64) < h_6505) {
                l_6506 = (i32f(self.f_clamp_2_0(((((((if (x_6502 < 4) { 18 } else { (if (x_6502 < 7) { 14 } else { 11 }) }) as f64) - ((y_6503 as f64) * 0.6)) + ((if ((y_6503 as f64) == (h_6505 - 1.0)) { 6 } else { 0 }) as f64)) + q_6500.add_.get()) + m::min(7.0, ((dy_6501 as f64) * 1.5))), 0, 32)) | i32i(0));;
                c_6508.set(0, (R_6507.geti((l_6506 * 3)) as f64));;
                c_6508.set(1, (R_6507.geti(((l_6506 * 3) + 1)) as f64));;
                c_6508.set(2, (R_6507.geti(((l_6506 * 3) + 2)) as f64));;
                self.f_px_20_1((67 + x_6502), (((28 + o_6504) + y_6503) + dy_6501), &c_6508, f64::NAN);
                if ((y_6503 as f64) == (h_6505 - 1.0)) {
                    self.f_px_20_1((67 + x_6502), (((28 + o_6504) + y_6503) + dy_6501), &q_6500.gl_.get(), 0.55);
                }
                y_6503 = y_6503 + 1;
            }
            if ((dy_6501 > 0) && (x_6502 < 10)) {
                self.f_px_20_1((67 + x_6502), ((28 + o_6504) + dy_6501), &q_6500.gl_.get(), 0.5);
            }
            x_6502 = x_6502 + 1;
        }
    }

    fn f_pack_942(&self, S_6672: &R<S4>, hail_6673: f64, slu_6674: f64, q_6675: &R<S10>) {
        let mut x_6676: i64 = 0;
        let mut y_6677: i64 = 0;
        let mut b_6678: i64 = 0;
        let mut n_6679: f64 = f64::NAN;
        let mut h_6680: f64 = f64::NAN;
        let mut n_2_9454: i64 = 0;
        x_6676 = 0;;
        'l1: while (x_6676 < 128) {
            'c1: {
                if (((x_6676 > 66) && (x_6676 < 78)) && (hail_6673 < slu_6674)) {
                    break 'c1;
                }
                b_6678 = S_6672.byn_.r().geti(x_6676);;
                n_6679 = S_6672.nz_.r().get((i32i(i32i(12) << (8 & 31)) + (i32i((x_6676 * 7)) & i32i(255))));;
                h_6680 = ((hail_6673 * ((3.4 * n_6679) + 0.8)) + (slu_6674 * (((4.6 * n_6679) * n_6679) + 0.6)));;
                y_6677 = 0;;
                'l2: while ((y_6677 as f64) < (h_6680 - 0.4)) {
                    n_2_9454 = (i32i(((i32i(x_6676) >> (1 & 31)) + (i32i((b_6678 + y_6677)) >> (1 & 31)))) & i32i(1));;
                    if (hail_6673 > slu_6674) {
                        self.f_px_20_1(x_6676, (b_6678 + y_6677), &(if (n_2_9454 != 0) { Arr::of(vec![255.0, 255.0, 255.0]) } else { q_6675.h2w_.get() }), f64::NAN);
                    } else {
                        self.f_px_20_1(x_6676, (b_6678 + y_6677), &(if ((y_6677 as f64) > (h_6680 - 1.6)) { q_6675.sl2_.get() } else { q_6675.sl1_.get() }), f64::NAN);
                    }
                    y_6677 = y_6677 + 1;
                }
            }
            x_6676 = x_6676 + 1;
        }
    }

    fn f_brinicles_943(&self, S_6681: &R<S4>, len_6682: f64, t_6683: f64, q_6684: &R<S10>, run_6685: f64) {
        let mut i_6686: i64 = 0;
        let mut b_6687: [f64; 2] = <[f64; 2]>::u();
        let mut y_6688: i64 = 0;
        let mut x_6689: f64 = f64::NAN;
        let mut L_6690: i64 = 0;
        let mut b_2_9458: i64 = 0;
        let mut y_2_9462: i64 = 0;
        i_6686 = 0;;
        'l1: while (i_6686 < self.g_BRI_6154.len()) {
            'c1: {
                b_6687 = self.g_BRI_6154.get(i_6686);;
                L_6690 = i64f(m::round((len_6682 * (0.45 + (0.75 * self.f_hsh_84_1((((i_6686 as f64) * 4.4) + 2.0)))))));;
                if (L_6690 < 1) {
                    break 'c1;
                }
                x_6689 = b_6687[0];;
                b_2_9458 = S_6681.byn_.r().getif(x_6689);;
                y_6688 = 0;;
                'l2: while (y_6688 < L_6690) {
                    self.f_px_20_2(x_6689, (b_2_9458 + y_6688), &q_6684.wh_.get(), 0.95);
                    if ((y_6688 as f64) < ((L_6690 as f64) * 0.7)) {
                        self.f_px_20_2((x_6689 + 1.0), (b_2_9458 + y_6688), &q_6684.gl2_.get(), 0.95);
                    }
                    if ((y_6688 as f64) < ((L_6690 as f64) * 0.42)) {
                        self.f_px_20_2((x_6689 - 1.0), (b_2_9458 + y_6688), &q_6684.wh_.get(), 0.9);
                    }
                    if ((y_6688 as f64) < ((L_6690 as f64) * 0.2)) {
                        self.f_px_20_2((x_6689 + 2.0), (b_2_9458 + y_6688), &q_6684.gl2_.get(), 0.9);
                    }
                    y_6688 = y_6688 + 1;
                }
                if (run_6685 > 0.05) {
                    y_2_9462 = L_6690;;
                    'l3: while ((y_2_9462 < (12 + L_6690)) && ((b_2_9458 + y_2_9462) < S_6681.fy_.r().getif(x_6689))) {
                        if ((((((((y_2_9462 * 3) as f64) - (t_6683 * 28.0)) + ((i_6686 * 20) as f64)) % 12.0) + 12.0) % 12.0) < 8.0) {
                            self.f_px_20_2((x_6689 + ((if (y_2_9462 > (L_6690 + 7)) { i64f(m::round(m::sin((((y_2_9462 as f64) * 0.6) - (t_6683 * 2.0))))) } else { 0 }) as f64)), (b_2_9458 + y_2_9462), &q_6684.br_.get(), (run_6685 * (0.85 - (((y_2_9462 - L_6690) as f64) * 0.05))));
                        }
                        y_2_9462 = y_2_9462 + 1;
                    }
                }
            }
            i_6686 = i_6686 + 1;
        }
    }

    fn f_pour_944(&self, S_6691: &R<S4>, v_6692: f64, t_6693: f64, lake_6694: f64, q_6695: &R<S10>) {
        let mut n_6696: i64 = 0;
        let mut f_6697: [f64; 2] = <[f64; 2]>::u();
        let mut x_6698: i64 = 0;
        let mut y_6699: i64 = 0;
        let mut k_6700: f64 = f64::NAN;
        let mut w_6701: f64 = f64::NAN;
        let mut b_6702: i64 = 0;
        let mut o_6703: i64 = 0;
        let mut y1_6704: f64 = f64::NAN;
        o_6703 = (i32f((t_6693 * 34.0)) | i32i(0));
        n_6696 = 0;;
        'l1: while (n_6696 < self.g_FALL_6194.len()) {
            f_6697 = self.g_FALL_6194.get(n_6696);;
            b_6702 = S_6691.byn_.r().getif(f_6697[0]);;
            y1_6704 = m::min(lake_6694, (S_6691.fy_.r().getif(f_6697[0]) as f64));;
            y_6699 = b_6702;;
            'l2: while ((y_6699 as f64) < y1_6704) {
                w_6701 = (f_6697[1] * (0.5 + ((0.5 * ((y_6699 - b_6702) as f64)) / 26.0)));;
                x_6698 = (-(i64f(m::ceil(w_6701))));;
                'l3: while ((x_6698 as f64) <= w_6701) {
                    k_6700 = ((S_6691.st_.r().get((i32i(i32i((i32i(((y_6699 * 2) - o_6703)) & i32i(63))) << (8 & 31)) + (i32i((((x_6698 * 19) + (n_6696 * 37)) + 256)) & i32i(255)))) + 0.35) - (((x_6698.abs() as f64) / (w_6701 + 0.8)) * 0.55));;
                    if (k_6700 > (0.5 + ((1.0 - v_6692) * 0.6))) {
                        self.f_px_20_2((f_6697[0] + (x_6698 as f64)), y_6699, &(if (k_6700 > 0.72) { q_6695.br_.get() } else { q_6695.br2_.get() }), (if (k_6700 > 0.72) { 0.9 } else { 0.55 }));
                    }
                    x_6698 = x_6698 + 1;
                }
                y_6699 = y_6699 + 1;
            }
            n_6696 = n_6696 + 1;
        }
    }

    fn f_bubbles_937(&self, S_6623: &R<S4>, dt_6624: f64, on_6625: f64, c1_6626: &Arr<f64>, c2_6627: &Arr<f64>) {
        let mut i_6628: i64 = 0;
        let mut b_6629: R<S15> = <R<S15>>::u();
        let mut x_6630: f64 = f64::NAN;
        let mut L_6631: Arr<R<S15>> = <Arr<R<S15>>>::u();
        L_6631 = S_6623.bb_.get();
        i_6628 = 0;;
        'l1: while (i_6628 < L_6631.len()) {
            'c1: {
                b_6629 = L_6631.get(i_6628);;
                if !tr(b_6629.on_.get()) {
                    if ((on_6625 > 0.05) && (self.f_hsh_84_1((((i_6628 as f64) * 1.9) + (i64f(m::floor((S_6623.d[3].get() * 5.0))) as f64))) < ((0.09 * on_6625) + 0.02))) {
                        b_6629.on_.set(1.0);;
                        b_6629.x_.set((56.0 + (b_6629.z_.get() * 8.0)));;
                        b_6629.y_.set(62.0);;
                    } else {
                        break 'c1;
                    }
                }
                {  let t0 = b_6629.y_.get(); let t1 = (t0 - ((17.0 + (12.0 * b_6629.z_.get())) * dt_6624)); b_6629.y_.set(t1);  };
                x_6630 = ((b_6629.x_.get() + (((60.0 - b_6629.x_.get()) * (62.0 - b_6629.y_.get())) / 50.0)) + (m::sin(((b_6629.y_.get() * 0.4) + (i_6628 as f64))) * 1.2));;
                if (b_6629.y_.get() < ((S_6623.byn_.r().geti(60) - 3) as f64)) {
                    b_6629.on_.set(0.0);;
                    break 'c1;
                }
                self.f_px_20_0(x_6630, b_6629.y_.get(), &c1_6626, 0.95);
                if (b_6629.z_.get() > 0.35) {
                    self.f_px_20_0((x_6630 + 1.0), b_6629.y_.get(), &c1_6626, 0.75);
                    self.f_px_20_0(x_6630, (b_6629.y_.get() + 1.0), &c2_6627, 0.8);
                    self.f_px_20_0((x_6630 + 1.0), (b_6629.y_.get() + 1.0), &c2_6627, 0.6);
                }
            }
            i_6628 = i_6628 + 1;
        }
    }

    fn f_cone_931(&self, S_6524: &R<S4>, X_6525: f64, Y_6526: f64, th_6527: f64, a_6528: f64, c_6529: &Arr<f64>) {
        let mut x_6530: i64 = 0;
        let mut y_6531: i64 = 0;
        let mut dx_6532: f64 = f64::NAN;
        let mut dy_6533: f64 = f64::NAN;
        let mut r_6534: f64 = f64::NAN;
        let mut u_6535: f64 = f64::NAN;
        let mut v_6536: f64 = f64::NAN;
        let mut k_6537: f64 = f64::NAN;
        let mut p_6538: i64 = 0;
        let mut F_6539: Ta<u8> = <Ta<u8>>::u();
        let mut s_6540: f64 = f64::NAN;
        let mut co_6541: f64 = f64::NAN;
        let mut R_6542: i64 = 0;
        let mut k_2_9387: f64 = f64::NAN;
        F_6539 = self.g_fb_5.clone();
        s_6540 = m::sin(th_6527);
        co_6541 = m::cos(th_6527);
        R_6542 = 27;
        y_6531 = 28.max(i64f(m::floor((Y_6526 - 6.0))));;
        'l1: while ((y_6531 < 64) && ((y_6531 as f64) < (Y_6526 + (R_6542 as f64)))) {
            x_6530 = 0.max((i32f((X_6525 - (R_6542 as f64))) | i32i(0)));;
            'l2: while ((x_6530 < 128) && ((x_6530 as f64) < (X_6525 + (R_6542 as f64)))) {
                'c2: {
                    dx_6532 = ((x_6530 as f64) - X_6525);;
                    dy_6533 = ((y_6531 as f64) - Y_6526);;
                    u_6535 = ((dx_6532 * s_6540) + (dy_6533 * co_6541));;
                    if ((u_6535 < 0.5) || (u_6535 > (R_6542 as f64))) {
                        break 'c2;
                    }
                    if (y_6531 < S_6524.byn_.r().geti(x_6530)) {
                        break 'c2;
                    }
                    v_6536 = m::abs(((dx_6532 * co_6541) - (dy_6533 * s_6540)));;
                    r_6534 = (1.0 + (u_6535 * 0.3));;
                    if (v_6536 > r_6534) {
                        break 'c2;
                    }
                    k_6537 = ((a_6528 * (1.0 - (u_6535 / (R_6542 as f64)))) * (if (v_6536 < (r_6534 * 0.55)) { 1.0 } else { 0.55 }));;
                    k_2_9387 = ((i64f(m::ceil((k_6537 * 10.0))) as f64) / 10.0);;
                    p_6538 = (((y_6531 * 128) + x_6530) * 3);;
                    { let t0 = p_6538; let t1 = F_6539.geti(t0); let t2 = ((t1 as f64) + ((c_6529.get(0) - (F_6539.geti(p_6538) as f64)) * k_2_9387)); F_6539.set(t0, t2);  };
                    { let t3 = (p_6538 + 1); let t4 = F_6539.geti(t3); let t5 = ((t4 as f64) + ((c_6529.get(1) - (F_6539.geti((p_6538 + 1)) as f64)) * k_2_9387)); F_6539.set(t3, t5);  };
                    { let t6 = (p_6538 + 2); let t7 = F_6539.geti(t6); let t8 = ((t7 as f64) + ((c_6529.get(2) - (F_6539.geti((p_6538 + 2)) as f64)) * k_2_9387)); F_6539.set(t6, t8);  };
                }
                x_6530 = x_6530 + 1;
            }
            y_6531 = y_6531 + 1;
        }
    }

    fn f_probe_930(&self, S_6514: &R<S4>, q_6515: &R<S10>, X_6516: f64, Y_6517: f64, yc_6518: i64) {
        let mut y_6519: i64 = 0;
        let mut x_6520: i64 = 0;
        let mut i_6521: i64 = 0;
        let mut u_6522: f64 = f64::NAN;
        let mut x0_6523: i64 = 0;
        let mut X_2_9376: i64 = 0;
        let mut Y_2_9377: i64 = 0;
        let mut y_2_9378: i64 = 0;
        y_6519 = 17;;
        'l1: while (y_6519 < yc_6518) {
            self.f_px_20_1(44, y_6519, &q_6515.lw_.get(), 0.55);
            self.f_px_20_1(45, y_6519, &q_6515.gl_.get(), 0.3);
            y_6519 = y_6519 + 1;
        }
        x0_6523 = 44;
        y_2_9378 = 14;;
        'l2: while ((y_2_9378 as f64) < (Y_6517 - 3.0)) {
            u_6522 = (if (y_2_9378 < yc_6518) { 0.0 } else { (((y_2_9378 - yc_6518) as f64) / ((Y_6517 - 3.0) - (yc_6518 as f64))) });;
            x_6520 = i64f(m::round((44.0 + (((X_6516 - 44.0) * u_6522) * u_6522))));;
            self.f_px_20_1(x_6520, y_2_9378, &q_6515.cab_.get(), f64::NAN);
            'l3: while (x0_6523 < (x_6520 - 1)) {
                x0_6523 = x0_6523 + 1;
                self.f_px_20_1(x0_6523, y_2_9378, &q_6515.cab_.get(), f64::NAN);
            }
            'l4: while (x0_6523 > (x_6520 + 1)) {
                x0_6523 = x0_6523 - 1;
                self.f_px_20_1(x0_6523, y_2_9378, &q_6515.cab_.get(), f64::NAN);
            }
            x0_6523 = x_6520;;
            y_2_9378 = y_2_9378 + 1;
        }
        X_2_9376 = i64f(m::round(X_6516));;
        Y_2_9377 = i64f(m::round(Y_6517));;
        self.f_hl_24_0((X_2_9376 - 1), (Y_2_9377 - 3), 3, &q_6515.m2_.get(), f64::NAN);
        i_6521 = 0;;
        'l5: while (i_6521 < 5) {
            self.f_px_20_1((X_2_9376 - 2), ((Y_2_9377 - 2) + i_6521), &q_6515.m0_.get(), f64::NAN);
            self.f_px_20_1((X_2_9376 - 1), ((Y_2_9377 - 2) + i_6521), &(if (i_6521 == 1) { Arr::of(vec![255.0, 108.0, 72.0]) } else { q_6515.m0_.get() }), f64::NAN);
            self.f_px_20_1(X_2_9376, ((Y_2_9377 - 2) + i_6521), &(if (i_6521 == 1) { Arr::of(vec![255.0, 108.0, 72.0]) } else { q_6515.m1_.get() }), f64::NAN);
            self.f_px_20_1((X_2_9376 + 1), ((Y_2_9377 - 2) + i_6521), &(if (i_6521 == 1) { Arr::of(vec![208.0, 72.0, 56.0]) } else { q_6515.m1_.get() }), f64::NAN);
            self.f_px_20_1((X_2_9376 + 2), ((Y_2_9377 - 2) + i_6521), &q_6515.m2_.get(), f64::NAN);
            i_6521 = i_6521 + 1;
        }
        self.f_hl_24_0((X_2_9376 - 1), (Y_2_9377 + 3), 3, &Arr::of(vec![255.0, 246.0, 200.0]), f64::NAN);
        self.f_hl_24_0((X_2_9376 - 1), (Y_2_9377 + 4), 3, &Arr::of(vec![255.0, 232.0, 144.0]), f64::NAN);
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
                    self.f_px_20_1((cx_413 + i_420), (cy_414 + j_419), &c_416, a_417);
                }
                i_420 = i_420 + 1;
            }
            j_419 = j_419 + 1;
        }
    }

    fn f_winch_929(&self, q_6509: &R<S10>, t_6510: f64, dark_6511: f64) {
        let mut a_6513: f64 = f64::NAN;
        a_6513 = (t_6510 * 0.4);
        self.f_hl_24_0(37, 16, 14, &q_6509.m2_.get(), f64::NAN);
        self.f_rect_23(38, 14, 12, 2, &q_6509.m1_.get(), f64::NAN);
        self.f_hl_24_0(38, 13, 5, &q_6509.m0_.get(), f64::NAN);
        self.f_hl_24_0(46, 13, 4, &q_6509.m0_.get(), f64::NAN);
        self.f_disc_27(44, 12, 2, &q_6509.m2_.get(), f64::NAN);
        self.f_px_20_1(44, 12, &q_6509.m0_.get(), f64::NAN);
        self.f_px_20_1((44 + i64f(m::round((1.5 * m::cos(a_6513))))), (12 + i64f(m::round((1.5 * m::sin(a_6513))))), &q_6509.m1_.get(), f64::NAN);
        self.f_vl_25(39, 9, 4, &q_6509.m2_.get(), f64::NAN);
        self.f_px_20_1(37, 6, &q_6509.m0_.get(), f64::NAN);
        self.f_px_20_1(37, 7, &q_6509.m0_.get(), f64::NAN);
        self.f_px_20_1(38, 8, &q_6509.m0_.get(), f64::NAN);
        self.f_px_20_1(39, 9, &q_6509.m0_.get(), f64::NAN);
        self.f_px_20_1(40, 9, &q_6509.m0_.get(), f64::NAN);
        self.f_px_20_1(39, 7, &q_6509.m1_.get(), f64::NAN);
        self.f_px_20_1(49, 12, &(if (m::sin((t_6510 * 2.0)) > 0.0) { Arr::of(vec![255.0, 112.0, 80.0]) } else { q_6509.m2_.get() }), f64::NAN);
    }

    fn f_spawn_939(&self, S_6644: &R<S4>, p_6645: &R<S14>, i_6646: i64, kind_6647: i64, any_6648: bool) {
        let mut gap_6649: i64 = 0;
        let mut x_6650: i64 = 0;
        p_6645.k_.set((kind_6647 as f64));;
        p_6645.b_.set(0.0);;
        p_6645.vy_.set(0.0);;
        {  let t0 = (self.f_hsh_84_1((((i_6646 as f64) * 3.3) + (S_6644.d[3].get() * 1.7))) * 128.0); p_6645.x_.set(t0); };
        if ((kind_6647 == 1) && !tr(p_6645.a_.get())) {
            gap_6649 = (if (S_6644.d[0].get() == 11.0) { 26 } else { 13 });
            {  let t1 = p_6645.x_.get(); let t2 = (t1 * (1.0 - ((gap_6649 as f64) / 128.0))); p_6645.x_.set(t2);  };
            if (p_6645.x_.get() > 37.0) {
                {  let t3 = p_6645.x_.get(); let t4 = (t3 + (gap_6649 as f64)); p_6645.x_.set(t4);  };
            }
        }
        x_6650 = (i32f(p_6645.x_.get()) | i32i(0));
        if tr(p_6645.a_.get()) {
            {  let t5 = (if any_6648 { (self.f_hsh_84_1(((i_6646 as f64) * 7.7)) * 14.0) } else { (-1.0 - (p_6645.z_.get() * 3.0)) }); p_6645.y_.set(t5); };
            p_6645.g_.set((S_6644.sy_.r().geti(x_6650) as f64));;
        } else {
            if (kind_6647 == 1) {
                p_6645.g_.set((S_6644.by_.r().geti(x_6650) as f64));;
                {  let t6 = (if any_6648 { (30.0 + (self.f_hsh_84_1(((i_6646 as f64) * 7.7)) * 28.0)) } else { (S_6644.fy_.r().geti(x_6650) as f64) }); p_6645.y_.set(t6); };
            } else {
                p_6645.g_.set((S_6644.fy_.r().geti(x_6650) as f64));;
                {  let t7 = (if any_6648 { (28.0 + (self.f_hsh_84_1(((i_6646 as f64) * 7.7)) * 30.0)) } else { (S_6644.byn_.r().geti(x_6650) as f64) }); p_6645.y_.set(t7); };
            }
        }
    }

    fn f_fallTick_940(&self, S_6651: &R<S4>, dt_6652: f64, na_6653: f64, no_6654: f64, kind_6655: i64, cur_6656: f64, first_6657: bool) {
        let mut i_6658: i64 = 0;
        let mut p_6659: R<S14> = <R<S14>>::u();
        let mut n_6660: bool = false;
        let mut L_6661: Arr<R<S14>> = <Arr<R<S14>>>::u();
        L_6661 = S_6651.pt_.get();
        S_6651.d[25].set(0.0);;
        i_6658 = 0;;
        'l1: while (i_6658 < 150) {
            'c1: {
                p_6659 = L_6661.get(i_6658);;
                n_6660 = (if tr(p_6659.a_.get()) { ((i_6658 as f64) < na_6653) } else { (((i_6658 - 40) as f64) < no_6654) });;
                if !tr(p_6659.on_.get()) {
                    if (((kind_6655 >= 0) && n_6660) && (first_6657 || (self.f_hsh_84_1((((i_6658 as f64) * 1.7) + (i64f(m::floor((S_6651.d[3].get() * 5.0))) as f64))) < 0.06))) {
                        p_6659.on_.set(1.0);;
                        self.f_spawn_939(&S_6651, &p_6659, i_6658, kind_6655, first_6657);
                    } else {
                        break 'c1;
                    }
                }
                S_6651.d[25].set(1.0);;
                if tr(p_6659.a_.get()) {
                    {  let t0 = p_6659.y_.get(); let t1 = (t0 + (dt_6652 * (if (p_6659.k_.get() == 3.0) { (4.0 + (3.0 * p_6659.z_.get())) } else { ((if (p_6659.k_.get() == 1.0) { 26 } else { 17 }) as f64) }))); p_6659.y_.set(t1);  };
                    {  let t2 = p_6659.x_.get(); let t3 = (t2 + (dt_6652 * (if (p_6659.k_.get() == 3.0) { (1.0 + (cur_6656 * 3.0)) } else { (3.0 + (cur_6656 * 5.0)) }))); p_6659.x_.set(t3);  };
                } else {
                    if (p_6659.k_.get() == 0.0) {
                        {  let t4 = p_6659.y_.get(); let t5 = (t4 + (dt_6652 * (24.0 + (14.0 * p_6659.z_.get())))); p_6659.y_.set(t5);  };
                    } else {
                        if (p_6659.k_.get() == 2.0) {
                            {  let t6 = p_6659.y_.get(); let t7 = (t6 + (dt_6652 * (if ((i_6658 % 3) != 0) { 17.0 } else { (6.0 + (3.0 * p_6659.z_.get())) }))); p_6659.y_.set(t7);  };
                        } else {
                            if (p_6659.k_.get() == 3.0) {
                                {  let t8 = p_6659.y_.get(); let t9 = (t8 + (dt_6652 * (4.5 + (3.5 * p_6659.z_.get())))); p_6659.y_.set(t9);  };
                                {  let t10 = p_6659.x_.get(); let t11 = (t10 + (dt_6652 * ((m::sin(((S_6651.d[3].get() * 0.8) + (i_6658 as f64))) * 2.0) + (cur_6656 * 5.0)))); p_6659.x_.set(t11);  };
                            } else {
                                if (p_6659.b_.get() == 0.0) {
                                    {  let t12 = p_6659.y_.get(); let t13 = (t12 - (dt_6652 * (17.0 + (9.0 * p_6659.z_.get())))); p_6659.y_.set(t13);  };
                                    if (p_6659.y_.get() <= ((S_6651.byn_.r().geti(self.f_clamp_2_1((i32f(p_6659.x_.get()) | i32i(0)), 0, 127)) + 1) as f64)) {
                                        p_6659.b_.set(1.0);;
                                        p_6659.vy_.set((9.0 + (7.0 * p_6659.z_.get())));;
                                    }
                                } else {
                                    {  let t14 = p_6659.vy_.get(); let t15 = (t14 - (24.0 * dt_6652)); p_6659.vy_.set(t15);  };
                                    {  let t16 = p_6659.y_.get(); let t17 = (t16 + (p_6659.vy_.get() * dt_6652)); p_6659.y_.set(t17);  };
                                    {  let t18 = p_6659.x_.get(); let t19 = (t18 + (((p_6659.z_.get() - 0.5) * 9.0) * dt_6652)); p_6659.x_.set(t19);  };
                                    if (p_6659.y_.get() <= ((S_6651.byn_.r().geti(self.f_clamp_2_1((i32f(p_6659.x_.get()) | i32i(0)), 0, 127)) + 1) as f64)) {
                                        {  let t20 = p_6659.b_.get(); let n_ = t20 + 1.0; p_6659.b_.set(n_);  };
                                        p_6659.vy_.set(6.0);;
                                    }
                                }
                            }
                        }
                    }
                }
                if (((p_6659.x_.get() > 129.0) || (p_6659.x_.get() < -2.0)) || (if ((p_6659.k_.get() == 1.0) && !tr(p_6659.a_.get())) { (p_6659.b_.get() > 2.0) } else { (p_6659.y_.get() >= p_6659.g_.get()) })) {
                    if (n_6660 && (kind_6655 >= 0)) {
                        self.f_spawn_939(&S_6651, &p_6659, i_6658, kind_6655, false);
                    } else {
                        p_6659.on_.set(0.0);;
                    }
                }
            }
            i_6658 = i_6658 + 1;
        }
    }

    fn f_px_20_3(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6885: i64 = 0;
        let mut y_2_6886: i64 = 0;
        let mut c_2_6887: Arr<f64> = <Arr<f64>>::u();
        x_2_6885 = x_367;;
        y_2_6886 = i64f(m::floor(y_368));;
        if (((((x_2_6885 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6885 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6886 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6886 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6887 = self.f_C_1(&c_369);;
        i_371 = (((y_2_6886 * 128) + x_2_6885) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6887.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_6887.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_6887.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6887.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6887.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6887.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_hl_24_2(&self, x_388: i64, y_389: f64, w_390: i64, c_391: &Arr<f64>, a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_3((x_388 + i_393), y_389, &c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_fallPx_941(&self, S_6662: &R<S4>, q_6663: &R<S10>, w6_6664: f64) {
        let mut i_6665: i64 = 0;
        let mut p_6666: R<S14> = <R<S14>>::u();
        let mut j_6667: i64 = 0;
        let mut x_6668: f64 = f64::NAN;
        let mut y_6669: f64 = f64::NAN;
        let mut a_6670: f64 = f64::NAN;
        let mut L_6671: f64 = f64::NAN;
        let mut j_2_9451: i64 = 0;
        i_6665 = 0;;
        'l1: while (i_6665 < 150) {
            'c1: {
                p_6666 = S_6662.pt_.r().get(i_6665);;
                if !tr(p_6666.on_.get()) {
                    break 'c1;
                }
                x_6668 = p_6666.x_.get();;
                y_6669 = p_6666.y_.get();;
                a_6670 = (if ((x_6668 < 62.0) && (y_6669 < 17.0)) { 0.55 } else { 1.0 });;
                if tr(p_6666.a_.get()) {
                    if (p_6666.k_.get() == 3.0) {
                        self.f_px_20_0(x_6668, y_6669, &q_6663.wh_.get(), a_6670);
                    } else {
                        if (p_6666.k_.get() == 1.0) {
                            self.f_px_20_0(x_6668, y_6669, &Arr::of(vec![255.0, 255.0, 255.0]), a_6670);
                            self.f_px_20_0((x_6668 - 1.0), (y_6669 - 1.0), &q_6663.wh_.get(), (a_6670 * 0.9));
                            self.f_px_20_0((x_6668 - 1.0), (y_6669 - 2.0), &q_6663.wh_.get(), (a_6670 * 0.6));
                        } else {
                            self.f_px_20_0(x_6668, y_6669, &q_6663.wh_.get(), (a_6670 * 0.85));
                            self.f_px_20_0(x_6668, (y_6669 - 1.0), &q_6663.wh_.get(), (a_6670 * 0.5));
                        }
                    }
                    break 'c1;
                }
                if (p_6666.k_.get() == 0.0) {
                    L_6671 = (((if (p_6666.z_.get() > 0.5) { 5 } else { 3 }) as f64) + (w6_6664 * 2.0));;
                    j_6667 = 0;;
                    'l2: while ((j_6667 as f64) < L_6671) {
                        if ((y_6669 - (j_6667 as f64)) >= (S_6662.byn_.r().geti((i32f(x_6668) | i32i(0))) as f64)) {
                            self.f_px_20_0(x_6668, (y_6669 - (j_6667 as f64)), &q_6663.br_.get(), (0.95 - ((j_6667 as f64) * 0.12)));
                        }
                        j_6667 = j_6667 + 1;
                    }
                    if (y_6669 > (p_6666.g_.get() - 1.5)) {
                        self.f_hl_24_2(((i32f(x_6668) | i32i(0)) - 1), (p_6666.g_.get() - 1.0), 3, &q_6663.br_.get(), 0.7);
                    }
                } else {
                    if (p_6666.k_.get() == 1.0) {
                        self.f_px_20_0(x_6668, y_6669, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                        self.f_px_20_0((x_6668 + 1.0), y_6669, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                        self.f_px_20_0(x_6668, (y_6669 + 1.0), &q_6663.h2w_.get(), f64::NAN);
                        self.f_px_20_0((x_6668 + 1.0), (y_6669 + 1.0), &q_6663.h2w_.get(), f64::NAN);
                    } else {
                        if (p_6666.k_.get() == 2.0) {
                            if ((i_6665 % 3) != 0) {
                                j_2_9451 = 0;;
                                'l3: while (j_2_9451 < 3) {
                                    self.f_px_20_0(x_6668, (y_6669 - (j_2_9451 as f64)), &q_6663.br_.get(), (0.8 - ((j_2_9451 as f64) * 0.2)));
                                    j_2_9451 = j_2_9451 + 1;
                                }
                            } else {
                                self.f_px_20_0(x_6668, y_6669, &q_6663.wh_.get(), f64::NAN);
                                self.f_px_20_0((x_6668 + 1.0), y_6669, &q_6663.wh_.get(), f64::NAN);
                                self.f_px_20_0((x_6668 + 2.0), y_6669, &q_6663.h2w_.get(), 0.8);
                                self.f_px_20_0((x_6668 + 1.0), (y_6669 + 1.0), &q_6663.h2w_.get(), 0.8);
                            }
                        } else {
                            self.f_px_20_0(x_6668, y_6669, &q_6663.wh_.get(), f64::NAN);
                            if (p_6666.z_.get() > 0.4) {
                                self.f_px_20_0((x_6668 + 1.0), y_6669, &q_6663.wh_.get(), 0.9);
                                self.f_px_20_0(x_6668, (y_6669 + 1.0), &q_6663.h2w_.get(), 0.9);
                                self.f_px_20_0((x_6668 + 1.0), (y_6669 + 1.0), &q_6663.h2w_.get(), 0.8);
                            }
                        }
                    }
                }
            }
            i_6665 = i_6665 + 1;
        }
    }

    fn f_lakePx_945(&self, S_6705: &R<S4>, y0_6706: f64, t_6707: f64, q_6708: &R<S10>) {
        let mut x_6709: i64 = 0;
        let mut y_6710: i64 = 0;
        let mut h_6711: i64 = 0;
        if (y0_6706 > 63.4) {
            return;
        }
        x_6709 = 0;;
        'l1: while (x_6709 < 128) {
            h_6711 = i64f(m::round(((y0_6706 + (0.8 * m::sin((((x_6709 as f64) * 0.16) + (t_6707 * 1.6))))) + (0.5 * m::sin((((x_6709 as f64) * 0.37) - (t_6707 * 2.1)))))));;
            y_6710 = h_6711;;
            'l2: while (y_6710 < 64) {
                self.f_px_20_1(x_6709, y_6710, &(if (y_6710 == h_6711) { q_6708.br_.get() } else { (if (y_6710 < (h_6711 + 2)) { q_6708.lk1_.get() } else { q_6708.lk2_.get() }) }), (if (y_6710 == h_6711) { 0.9 } else { 0.72 }));
                y_6710 = y_6710 + 1;
            }
            x_6709 = x_6709 + 1;
        }
    }

    fn f_ion_947(&self, S_6728: &R<S4>, t_6729: f64, v_6730: f64, c1_6731: &Arr<f64>, c2_6732: &Arr<f64>) {
        let mut i_6733: i64 = 0;
        let mut x_6734: f64 = f64::NAN;
        let mut y_6735: f64 = f64::NAN;
        let mut j_6736: i64 = 0;
        let mut L_6737: f64 = f64::NAN;
        let mut u_6738: f64 = f64::NAN;
        let mut i_2_9479: i64 = 0;
        let mut u_3_9481: f64 = f64::NAN;
        let mut x_3_9483: f64 = f64::NAN;
        let mut j_3_9487: f64 = f64::NAN;
        i_6733 = 0;;
        'l1: while (i_6733 < 15) {
            u_6738 = (((t_6729 * (0.3 + (0.12 * self.f_hsh_84_1(((i_6733 as f64) * 2.2))))) + self.f_hsh_84_1(((i_6733 as f64) * 5.5))) % 1.0);;
            x_6734 = ((u_6738 * 176.0) - 30.0);;
            y_6735 = (((3 + ((i_6733 * 5) % 13)) as f64) + (m::sin(((u_6738 * 7.0) + (i_6733 as f64))) * 1.2));;
            L_6737 = (9.0 + (self.f_hsh_84_0(i_6733) * 12.0));;
            j_6736 = 0;;
            'l2: while ((j_6736 as f64) < L_6737) {
                if ((((x_6734 - (j_6736 as f64)) >= 0.0) && ((x_6734 - (j_6736 as f64)) < 128.0)) && (y_6735 < (S_6728.syn_.r().geti((i32f((x_6734 - (j_6736 as f64))) | i32i(0))) as f64))) {
                    self.f_px_20_0((x_6734 - (j_6736 as f64)), (y_6735 + (m::sin(((x_6734 - (j_6736 as f64)) * 0.12)) * 0.8)), &(if ((i_6733 % 3) != 0) { c1_6731.clone() } else { c2_6732.clone() }), ((v_6730 * (1.0 - ((j_6736 as f64) / L_6737))) * (if (x_6734 < 62.0) { 0.4 } else { 0.8 })));
                }
                j_6736 = j_6736 + 1;
            }
            i_6733 = i_6733 + 1;
        }
        i_2_9479 = 0;;
        'l3: while (i_2_9479 < 9) {
            u_3_9481 = (((t_6729 * 0.55) + self.f_hsh_84_1(((i_2_9479 as f64) * 8.8))) % 1.0);;
            j_3_9487 = (Arr::<f64>::of(vec![5.0, 20.0, 35.0, 54.0, 65.0, 77.0, 104.0, 118.0, 122.0])).get(i_2_9479);;
            x_3_9483 = (j_3_9487 + (u_3_9481 * 15.0));;
            self.f_px_20_0(x_3_9483, ((((S_6728.syn_.r().getif(j_3_9487) - 1) as f64) - (u_3_9481 * 3.0)) + m::sin((u_3_9481 * 9.0))), &Arr::of(vec![255.0, 255.0, 255.0]), (v_6730 * (1.0 - u_3_9481)));
            self.f_px_20_0((x_3_9483 - 1.0), (((S_6728.syn_.r().getif(j_3_9487) - 1) as f64) - (u_3_9481 * 3.0)), &c1_6731, ((v_6730 * (1.0 - u_3_9481)) * 0.7));
            i_2_9479 = i_2_9479 + 1;
        }
    }

    fn f_great_935(&self, S_6590: &R<S4>, hx_6591: f64, t_6592: f64, c_6593: &R<S8>, a_6594: f64) {
        let mut i_6595: i64 = 0;
        let mut x_6596: i64 = 0;
        let mut y_6597: i64 = 0;
        let mut u_6598: f64 = f64::NAN;
        let mut top_6599: f64 = f64::NAN;
        let mut bot_6600: f64 = f64::NAN;
        let mut p_6601: i64 = 0;
        let mut k_6602: Arr<f64> = <Arr<f64>>::u();
        let mut F_6603: Ta<u8> = <Ta<u8>>::u();
        let mut cy_6604: f64 = f64::NAN;
        let mut L_6605: i64 = 0;
        let mut e_6606: f64 = f64::NAN;
        let mut w_6607: f64 = f64::NAN;
        let mut v_6608: f64 = f64::NAN;
        let mut f_6609: f64 = f64::NAN;
        let mut fx_6610: f64 = f64::NAN;
        let mut n_6611: i64 = 0;
        let mut i_2_9410: i64 = 0;
        let mut x_3_9412: i64 = 0;
        let mut cy_3_9415: f64 = f64::NAN;
        let mut y_3_9421: f64 = f64::NAN;
        let mut v_3_9424: f64 = f64::NAN;
        let mut k_3_9426: f64 = f64::NAN;
        F_6603 = self.g_fb_5.clone();
        L_6605 = 112;
        f_6609 = m::sin((t_6592 * 0.95));
        i_6595 = 0;;
        'l1: while (i_6595 < L_6605) {
            'c1: {
                x_6596 = i64f(m::round((hx_6591 + (i_6595 as f64))));;
                if ((x_6596 < 0) || (x_6596 > 127)) {
                    break 'c1;
                }
                u_6598 = ((i_6595 as f64) / (L_6605 as f64));;
                cy_6604 = (45.0 + ((0.6 + (5.0 * u_6598)) * m::sin(((u_6598 * 4.6) - (t_6592 * 1.1)))));;
                e_6606 = (if (u_6598 < 0.3) { m::pow(m::sin((((u_6598 / 0.3) * 3.141592653589793) / 2.0)), 0.8) } else { (if (u_6598 < 0.86) { (1.0 - (0.9 * m::pow(((u_6598 - 0.3) / 0.56), 0.8))) } else { 0.1 }) });;
                w_6607 = (if (u_6598 > 0.86) { ((9.0 * m::pow(((u_6598 - 0.86) / 0.14), 0.9)) * (0.5 + (0.45 * m::abs(m::cos(((u_6598 * 4.6) - (t_6592 * 1.1))))))) } else { 0.0 });;
                top_6599 = (((cy_6604 - 0.6) - (6.4 * e_6606)) - w_6607);;
                bot_6600 = (((cy_6604 + 0.6) + (5.0 * e_6606)) + (w_6607 * 0.8));;
                y_6597 = (S_6590.byn_.r().geti(x_6596)).max(i64f(m::round(top_6599)));;
                'l2: while (((y_6597 as f64) <= bot_6600) && (y_6597 < 64)) {
                    'c2: {
                        p_6601 = (((y_6597 * 128) + x_6596) * 3);;
                        v_6608 = (((y_6597 as f64) - top_6599) / ((bot_6600 - top_6599) + 0.1));;
                        if ((u_6598 > 0.91) && (m::abs((v_6608 - 0.5)) < ((u_6598 - 0.91) * 5.4))) {
                            break 'c2;
                        }
                        k_6602 = (if (y_6597 == i64f(m::round(top_6599))) { c_6593.g1_.get() } else { (if (v_6608 < 0.4) { c_6593.g2_.get() } else { (if (v_6608 < 0.74) { c_6593.g3_.get() } else { c_6593.g4_.get() }) }) });;
                        { let t0 = p_6601; let t1 = F_6603.geti(t0); let t2 = ((t1 as f64) + ((k_6602.get(0) - (F_6603.geti(p_6601) as f64)) * a_6594)); F_6603.set(t0, t2);  };
                        { let t3 = (p_6601 + 1); let t4 = F_6603.geti(t3); let t5 = ((t4 as f64) + ((k_6602.get(1) - (F_6603.geti((p_6601 + 1)) as f64)) * a_6594)); F_6603.set(t3, t5);  };
                        { let t6 = (p_6601 + 2); let t7 = F_6603.geti(t6); let t8 = ((t7 as f64) + ((k_6602.get(2) - (F_6603.geti((p_6601 + 2)) as f64)) * a_6594)); F_6603.set(t6, t8);  };
                    }
                    y_6597 = y_6597 + 1;
                }
                k_3_9426 = m::sin(((t_6592 * 1.7) - (u_6598 * 16.0)));;
                if (((u_6598 > 0.07) && (u_6598 < 0.85)) && (k_3_9426 > (-0.45))) {
                    self.f_px_20_3(x_6596, (cy_6604 - (2.6 * e_6606)), &c_6593.g0_.get(), (0.35 + (0.6 * k_3_9426)));
                    if (k_3_9426 > 0.2) {
                        self.f_px_20_3(x_6596, ((cy_6604 + (2.4 * e_6606)) + 1.0), &c_6593.g1_.get(), k_3_9426);
                    }
                }
            }
            i_6595 = i_6595 + 1;
        }
        i_2_9410 = 0;;
        'l3: while (i_2_9410 < 30) {
            v_3_9424 = ((i_2_9410 as f64) / 29.0);;
            n_6611 = i64f(m::round((3.0 + (19.0 * m::pow((1.0 - v_3_9424), 0.75)))));;
            fx_6610 = (((hx_6591 + 22.0) + (9.0 * v_3_9424)) + ((16.0 * v_3_9424) * v_3_9424));;
            cy_3_9415 = (((45.0 + ((0.6 + 1.4) * m::sin((1.3 - (t_6592 * 1.1))))) + 1.0) + (m::pow(v_3_9424, 0.8) * (10.0 + (7.0 * f_6609))));;
            x_3_9412 = 0;;
            'l4: while (x_3_9412 < n_6611) {
                'c4: {
                    y_3_9421 = (cy_3_9415 + ((x_3_9412 as f64) * 0.12));;
                    if (y_3_9421 < (S_6590.byn_.r().geti(self.f_clamp_2_1((i32f((fx_6610 + (x_3_9412 as f64))) | i32i(0)), 0, 127)) as f64)) {
                        break 'c4;
                    }
                    self.f_px_20_0((fx_6610 + (x_3_9412 as f64)), y_3_9421, &(if (x_3_9412 < 1) { c_6593.g0_.get() } else { (if (x_3_9412 < 2) { c_6593.g1_.get() } else { (if ((x_3_9412 as f64) < ((n_6611 as f64) * 0.6)) { c_6593.g2_.get() } else { c_6593.g3_.get() }) }) }), (if (x_3_9412 < 1) { (0.45 + (0.3 * m::sin(((t_6592 * 2.0) - ((i_2_9410 as f64) * 0.3))))) } else { m::min(1.0, (a_6594 + 0.05)) }));
                    self.f_px_20_0((fx_6610 + (x_3_9412 as f64)), (y_3_9421 + 1.0), &(if (x_3_9412 < 1) { c_6593.g1_.get() } else { (if ((x_3_9412 as f64) < ((n_6611 as f64) * 0.6)) { c_6593.g2_.get() } else { c_6593.g3_.get() }) }), m::min(1.0, (a_6594 + 0.05)));
                }
                x_3_9412 = x_3_9412 + 1;
            }
            i_2_9410 = i_2_9410 + 1;
        }
    }

    fn f_calm_949(&self, S_6749: &R<S4>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6750: i64 = 0;
        i_6750 = 0;
        'l1: while (i_6750 < ((128 * 64) * 3)) {
            l_g_fb_5.seti(i_6750, (i32i((i32i(l_g_fb_5.geti(i_6750)) & i32i(252))) | i32i(2)));;
            i_6750 = i_6750 + 1;
        }
    }

    fn f_anon_951(&self, c_6758: &R<S5>, o_6759: &R<S0>) {
        let mut k_6760: R<S7> = <R<S7>>::u();
        let mut S_6761: R<S4> = <R<S4>>::u();
        let mut first_6762: bool = false;
        let mut dt_6763: f64 = f64::NAN;
        let mut t_6764: f64 = f64::NAN;
        let mut i_6765: i64 = 0;
        let mut q_6766: Ta<u8> = <Ta<u8>>::u();
        let mut a_6767: f64 = f64::NAN;
        let mut b_6768: f64 = f64::NAN;
        let mut x_6769: i64 = 0;
        let mut y_6770: i64 = 0;
        let mut p_6771: Arr<f64> = <Arr<f64>>::u();
        let mut r_6772: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6773: f64 = f64::NAN;
        let mut w_6774: Ta<f64> = <Ta<f64>>::u();
        let mut v_6775: Ta<f64> = <Ta<f64>>::u();
        let mut D_6776: f64 = f64::NAN;
        let mut U_6777: f64 = f64::NAN;
        let mut N_6778: f64 = f64::NAN;
        let mut late_6779: bool = false;
        let mut sto_6780: f64 = f64::NAN;
        let mut fog_6781: f64 = f64::NAN;
        let mut P_6782: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut snow_6784: f64 = f64::NAN;
        let mut hail_6785: f64 = f64::NAN;
        let mut slu_6786: f64 = f64::NAN;
        let mut lake_6787: f64 = f64::NAN;
        let mut bri_6788: f64 = f64::NAN;
        let mut cur_6789: f64 = f64::NAN;
        let mut er_6790: f64 = f64::NAN;
        let mut bu_6791: f64 = f64::NAN;
        let mut bd_6792: f64 = f64::NAN;
        let mut ft_6793: f64 = f64::NAN;
        let mut gx_6794: f64 = f64::NAN;
        let mut gd_6795: f64 = f64::NAN;
        let mut fl_6796: f64 = f64::NAN;
        let mut fla_6797: f64 = f64::NAN;
        let mut gl_6798: Arr<f64> = <Arr<f64>>::u();
        let mut lw_6799: Arr<f64> = <Arr<f64>>::u();
        let mut dark_6800: f64 = f64::NAN;
        let mut sunv_6801: f64 = f64::NAN;
        let mut pw_6802: Arr<f64> = <Arr<f64>>::u();
        let mut g1_6803: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6804: Arr<f64> = <Arr<f64>>::u();
        let mut g3_6805: Arr<f64> = <Arr<f64>>::u();
        let mut d1_6806: Arr<f64> = <Arr<f64>>::u();
        let mut d2_6807: Arr<f64> = <Arr<f64>>::u();
        let mut d3_6808: Arr<f64> = <Arr<f64>>::u();
        let mut z_6809: R<S8> = <R<S8>>::u();
        let mut ky_6810: f64 = f64::NAN;
        let mut bx_6811: f64 = f64::NAN;
        let mut by_6812: f64 = f64::NAN;
        let mut th_6813: f64 = f64::NAN;
        let mut i_2_9495: i64 = 0;
        let mut i_3_9496: i64 = 0;
        let mut i_4_9497: i64 = 0;
        let mut x_2_9498: i64 = 0;
        let mut x_3_9499: i64 = 0;
        let mut y_3_9501: i64 = 0;
        let mut y_4_9502: i64 = 0;
        let mut er_2_9503: f64 = f64::NAN;
        let mut bd_2_9504: i64 = 0;
        let mut ft_2_9505: i64 = 0;
        let mut q_2_9506: R<S9> = <R<S9>>::u();
        let mut q_3_9507: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_4_9508: Arr<f64> = <Arr<f64>>::u();
        let mut q_5_9509: R<S10> = <R<S10>>::u();
        let mut a_2_9510: Arr<f64> = <Arr<f64>>::u();
        let mut a_3_9511: f64 = f64::NAN;
        let mut a_4_9512: f64 = f64::NAN;
        let mut a_5_9513: f64 = f64::NAN;
        let mut a_6_9514: f64 = f64::NAN;
        let mut b_3_9516: [f64; 6] = <[f64; 6]>::u();
        let mut b_4_9517: i64 = 0;
        k_6760 = self.f_wk_88(&c_6758, &o_6759);
        S_6761 = c_6758.st_.r().sp_icem_.get();
        first_6762 = !S_6761.clone().some();
        dt_6763 = k_6760.dt_.get();
        if !S_6761.clone().some() {
            S_6761 = { let t0 = c_6758.st_.get(); let t1 = R::new(S4 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), star_: JC::new(<Arr<R<S9>>>::u()), nz_: JC::new(<Ta<f32>>::u()), wd_: JC::new(<Ta<f32>>::u()), st_: JC::new(<Ta<f32>>::u()), sy_: JC::new(<Ta<i16>>::u()), by_: JC::new(<Ta<i16>>::u()), fy_: JC::new(<Ta<i16>>::u()), fr_: JC::new(<Ta<i16>>::u()), syn_: JC::new(<Ta<i16>>::u()), byn_: JC::new(<Ta<i16>>::u()), lit_: JC::new(<Ta<i8>>::u()), pl_: JC::new(<Ta<u8>>::u()), ic_: JC::new(<Ta<f32>>::u()), ck_: JC::new(<Arr<Arr<f64>>>::u()), tr_: JC::new(<Arr<Arr<[f64; 4]>>>::u()), pn_: JC::new(<Arr<[f64; 8]>>::u()), tx_: JC::new(<Ta<u8>>::u()), sc_: JC::new(<Ta<u8>>::u()), id_: JC::new(<Ta<u8>>::u()), tp_: JC::new(<Ta<u8>>::u()), tn_: JC::new(<Ta<f32>>::u()), gw_: JC::new(<Ta<f32>>::u()), gr_: JC::new(<Ta<f32>>::u()), lf_: JC::new(<Ta<f32>>::u()), mo_: JC::new(<Arr<Arr<f64>>>::u()), v_: JC::new(<Ta<f64>>::u()), vg_: JC::new(<Ta<f64>>::u()), w_: JC::new(<Ta<f64>>::u()), wg_: JC::new(<Ta<f64>>::u()), dw_: JC::new(<Ta<f64>>::u()), pc_: JC::new(<Arr<Arr<f64>>>::u()), ri_: JC::new(<Ta<u8>>::u()), ro_: JC::new(<Ta<u8>>::u()), pt_: JC::new(<Arr<R<S14>>>::u()), bb_: JC::new(<Arr<R<S15>>>::u()), db_: JC::new(<Arr<R<S16>>>::u()), q_: JC::new(<R<S10>>::u()), op_: JC::new(<Arr<f64>>::u()), z_: JC::new(<R<S8>>::u()) }); t0.sp_icem_.set(t1.clone()); t1 };;
            self.f_build_906(&S_6761);
        }
        sc_6773 = (if (o_6759.page_.get().some() && !((self.g_IX_6134.dg(o_6759.page_.get())).is_nan())) { self.g_IX_6134.dg(o_6759.page_.get()) } else { ((if (k_6760.wx_.get() == Sym(133)) { (if (k_6760.wind_.get() > ((if (S_6761.d[0].get() == 2.0) { 16 } else { 20 }) as f64)) { 2 } else { 0 }) } else { (if (k_6760.wx_.get() == Sym(134)) { 3 } else { (if (k_6760.wx_.get() == Sym(132)) { 5 } else { (if (k_6760.wx_.get() == Sym(131)) { 9 } else { 11 }) }) }) }) as f64) });
        if first_6762 {
            self.f_init_910(&S_6761, sc_6773, &k_6760);
        }
        if !same(S_6761.d[0].get(), sc_6773) {
            S_6761.d[0].set(sc_6773);;
            S_6761.d[1].set(0.0);;
        }
        {  let t2 = S_6761.d[1].get(); let t3 = (t2 + dt_6763); S_6761.d[1].set(t3);  };
        {  let t4 = S_6761.d[3].get(); let t5 = (t4 + dt_6763); S_6761.d[3].set(t5);  };
        t_6764 = S_6761.d[3].get();;
        {  let t6 = S_6761.d[2].get(); let t7 = (t6 + self.f_clamp_2_2((k_6760.el_.get() - S_6761.d[2].get()), ((-0.06) * dt_6763), (0.06 * dt_6763))); S_6761.d[2].set(t7);  };
        k_6760.el_.set(S_6761.d[2].get());;
        self.f_weigh_911(&S_6761, sc_6773, dt_6763);
        w_6774 = S_6761.w_.get();
        v_6775 = S_6761.v_.get();
        D_6776 = self.f_num3_616(&k_6760, 1, 0, 0);
        U_6777 = self.f_num3_616(&k_6760, 0, 1, 0);
        N_6778 = self.f_num3_616(&k_6760, 0, 0, 1);
        late_6779 = ((S_6761.d[1].get() > 5.0) || first_6762);
        sto_6780 = w_6774.get(11);
        fog_6781 = w_6774.get(4);
        S_6761.dw_.r().set(0, D_6776);;
        S_6761.dw_.r().set(1, U_6777);;
        S_6761.dw_.r().set(2, N_6778);;
        i_6765 = 0;;
        'l1: while (i_6765 < 14) {
            self.f_tone_912(&S_6761, i_6765, &(if (i_6765 > 11) { S_6761.wg_.get() } else { w_6774.clone() }), &S_6761.pc_.r().get(i_6765));
            i_6765 = i_6765 + 1;
        }
        P_6782 = S_6761.pc_.get();
        self.g_WFLOOR_300.set((((0.43 * D_6776) + (0.33 * U_6777)) + (0.2 * N_6778)));;
        snow_6784 = self.f_eas_952(Sym(131), ((if ((sc_6773 == 9.0) && late_6779) { 1 } else { 0 }) as f64), 13, 11, &S_6761, first_6762, dt_6763);
        hail_6785 = self.f_eas_952(Sym(135), ((if ((sc_6773 == 7.0) && late_6779) { 1 } else { 0 }) as f64), 12, 10, &S_6761, first_6762, dt_6763);
        slu_6786 = self.f_eas_952(Sym(136), ((if ((sc_6773 == 8.0) && late_6779) { 1 } else { 0 }) as f64), 11, 10, &S_6761, first_6762, dt_6763);
        lake_6787 = self.f_eas_952(Sym(137), ((if ((sc_6773 == 6.0) && late_6779) { 1 } else { 0 }) as f64), 12, 11, &S_6761, first_6762, dt_6763);
        bri_6788 = self.f_eas_952(Sym(138), (if late_6779 { (if (sc_6773 == 8.0) { 1.0 } else { (if (sc_6773 == 5.0) { 0.45 } else { 0.0 }) }) } else { 0.0 }), 12, 10, &S_6761, first_6762, dt_6763);
        {  let t8 = (if first_6762 { self.g_CUR_6139.getf(sc_6773) } else { (S_6761.d[12].get() + ((self.f_val_913(&self.g_CUR_6139, &w_6774) - S_6761.d[12].get()) * m::min(1.0, (dt_6763 * 0.5)))) }); S_6761.d[12].set(t8); };
        cur_6789 = (S_6761.d[12].get() * ((0.8 + (0.25 * m::sin((t_6764 * 0.5)))) + (0.15 * m::sin((t_6764 * 1.1)))));
        {  let t9 = S_6761.d[9].get(); let t10 = (t9 + (dt_6763 * (0.7 + (cur_6789 * 7.0)))); S_6761.d[9].set(t10);  };
        x_6769 = 0;;
        'l2: while (x_6769 < 128) {
            i_2_9495 = S_6761.pl_.r().geti(x_6769);;
            y_6770 = (if (sto_6780 > 0.1) { i64f(m::round(((sto_6780 * 1.5) * m::sin(((t_6764 * 0.62) + ((i_2_9495 as f64) * 2.1)))))) } else { 0 });;
            S_6761.syn_.r().seti(x_6769, (S_6761.sy_.r().geti(x_6769) + y_6770));;
            S_6761.byn_.r().seti(x_6769, (S_6761.by_.r().geti(x_6769) + y_6770));;
            x_6769 = x_6769 + 1;
        }
        {  let t11 = S_6761.d[4].get(); let t12 = (t11 + dt_6763); S_6761.d[4].set(t12);  };
        if (S_6761.d[4].get() > self.f_val_913(&self.g_GP_6138, &w_6774)) {
            S_6761.d[4].set(0.0);;
        }
        er_6790 = (self.f_smooth01_150(S_6761.d[4].get(), 1.0, 2.6) * (1.0 - self.f_smooth01_150(S_6761.d[4].get(), 5.5, 8.5)));
        bu_6791 = (self.f_smooth01_150(S_6761.d[4].get(), 0.0, 0.8) * (1.0 - self.f_smooth01_150(S_6761.d[4].get(), 4.0, 6.0)));
        er_2_9503 = m::max(er_6790, (self.f_val_913(&self.g_GB_6137, &w_6774) * (0.8 + (0.2 * m::sin((t_6764 * 0.8))))));;
        {  let t13 = S_6761.d[5].get(); let t14 = (t13 + dt_6763); S_6761.d[5].set(t14);  };
        if (S_6761.d[5].get() > ((if (sto_6780 > 0.5) { 13 } else { 41 }) as f64)) {
            S_6761.d[5].set(0.0);;
        }
        bd_6792 = (if (S_6761.d[5].get() < 11.0) { ((5.0 * m::exp(((-0.28) * S_6761.d[5].get()))) * (1.0 - m::cos((1.35 * S_6761.d[5].get())))) } else { 0.0 });
        bd_2_9504 = i64f(m::round(bd_6792));;
        {  let t15 = S_6761.d[6].get(); let t16 = (t15 + dt_6763); S_6761.d[6].set(t16);  };
        if (S_6761.d[6].get() > 66.0) {
            S_6761.d[6].set(0.0);;
        }
        ft_6793 = (if (S_6761.d[6].get() < 0.3) { (44.0 + (S_6761.d[6].get() * 30.0)) } else { (if (S_6761.d[6].get() < 14.0) { 53.0 } else { (if (S_6761.d[6].get() < 48.0) { (53.0 - ((9.0 * (S_6761.d[6].get() - 14.0)) / 34.0)) } else { 44.0 }) }) });
        ft_2_9505 = i64f(m::round(ft_6793));;
        {  let t17 = S_6761.d[7].get(); let t18 = (t17 + dt_6763); S_6761.d[7].set(t18);  };
        if (S_6761.d[7].get() > ((if (sc_6773 == 4.0) { 44 } else { 58 }) as f64)) {
            S_6761.d[7].set(0.0);;
        }
        gx_6794 = (134.0 - (S_6761.d[7].get() * 15.0));
        gd_6795 = (if (S_6761.d[7].get() < 17.5) { (self.f_smooth01_150(S_6761.d[7].get(), 0.5, 4.0) * (1.0 - self.f_smooth01_150(S_6761.d[7].get(), 12.0, 17.0))) } else { 0.0 });
        {  let t19 = S_6761.d[10].get(); let t20 = (t19 + dt_6763); S_6761.d[10].set(t20);  };
        if (S_6761.d[10].get() > 6.4) {
            S_6761.d[10].set(0.0);;
            S_6761.d[11].set(((S_6761.d[11].get() + 1.0) % 4.0));;
        }
        fl_6796 = ((self.f_smooth01_150(S_6761.d[10].get(), 0.0, 0.3) * (1.0 - self.f_smooth01_150(S_6761.d[10].get(), 0.5, 2.6))) + ((0.5 * self.f_smooth01_150(S_6761.d[10].get(), 2.4, 2.9)) * (1.0 - self.f_smooth01_150(S_6761.d[10].get(), 3.0, 4.4))));
        fla_6797 = (fl_6796 * w_6774.get(10));
        gl_6798 = P_6782.get(8);
        lw_6799 = self.f_mix_4(&gl_6798, &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        dark_6800 = m::min(1.0, (U_6777 + N_6778));
        q_6766 = S_6761.ri_.get();;
        self.f_ramp_914(&q_6766, &P_6782.get(7), &P_6782.get(6), &P_6782.get(5), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]));
        self.f_ramp_914(&S_6761.ro_.get(), &P_6782.get(11), &P_6782.get(10), &P_6782.get(9), &self.f_mix_4(&P_6782.get(9), &gl_6798, 0.75));
        self.f_skyPx_915(&P_6782.get(0), &P_6782.get(1), f64::NAN, f64::NAN);
        a_6767 = (1.0 - fog_6781);;
        if (a_6767 > 0.05) {
            i_3_9496 = 0;;
            'l3: while (i_3_9496 < S_6761.star_.r().len()) {
                q_2_9506 = S_6761.star_.r().get(i_3_9496);;
                self.f_px_20_0(q_2_9506.x_.get(), q_2_9506.y_.get(), &(if (q_2_9506.c_.get() > 0.7) { Arr::of(vec![255.0, 224.0, 176.0]) } else { Arr::of(vec![232.0, 244.0, 255.0]) }), ((((a_6767 * q_2_9506.b_.get()) * ((0.45 + (0.4 * N_6778)) + (0.12 * U_6777))) * (if (q_2_9506.x_.get() < 62.0) { 0.6 } else { 1.0 })) * (0.85 + (0.15 * m::sin(((t_6764 * 0.7) + q_2_9506.p_.get()))))));
                i_3_9496 = i_3_9496 + 1;
            }
        }
        sunv_6801 = ((U_6777 * (1.0 - w_6774.get(3))) * (1.0 - (0.5 * fog_6781)));
        if (sunv_6801 > 0.03) {
            self.f_glow_620(57, 13, 15, &self.f_mix_4(&P_6782.get(1), &Arr::of(vec![255.0, 224.0, 160.0]), 0.7), (sunv_6801 * 0.8));
            if (fog_6781 < 0.5) {
                self.f_aaDisc_622(57, 12, 1.4, &Arr::of(vec![255.0, 244.0, 208.0]), sunv_6801);
            }
        }
        if (w_6774.get(3) > 0.03) {
            a_2_9510 = self.f_mix_4(&P_6782.get(1), &Arr::of(vec![255.0, 232.0, 192.0]), 0.55);;
            y_3_9501 = 0;;
            'l4: while (y_3_9501 < 17) {
                x_2_9498 = 52;;
                'l5: while (x_2_9498 < 123) {
                    b_6768 = m::sqrt(((((x_2_9498 - 87) * (x_2_9498 - 87)) + ((y_3_9501 - 26) * (y_3_9501 - 26))) as f64));;
                    if ((b_6768 > 26.0) && (b_6768 < 34.0)) {
                        self.f_px_20_1(x_2_9498, y_3_9501, &a_2_9510, ((w_6774.get(3) * (i64f(m::ceil(((34.0 - b_6768) / 2.0))) as f64)) * 0.17));
                    }
                    x_2_9498 = x_2_9498 + 1;
                }
                y_3_9501 = y_3_9501 + 1;
            }
        }
        {  let t21 = S_6761.d[24].get(); let t22 = (t21 + (dt_6763 * 0.7)); S_6761.d[24].set(t22);  };
        q_3_9507 = Arr::<Arr<f64>>::of(vec![P_6782.get(2), self.f_mix_4(&P_6782.get(2), &P_6782.get(3), 0.55), P_6782.get(3), self.f_mix_4(&P_6782.get(3), &P_6782.get(4), 0.6), self.f_mix_4(&P_6782.get(4), &P_6782.get(0), (0.45 + (0.2 * N_6778))), self.f_mix_4(&P_6782.get(4), &P_6782.get(0), 0.4)]);;
        self.f_giantPx_916(&S_6761, &q_3_9507, [((((-0.62) * D_6776) - (0.9 * U_6777)) - (0.8 * N_6778)), ((((-0.45) * D_6776) + (0.1 * U_6777)) - (0.15 * N_6778)), (((0.7 * D_6776) + (0.1 * U_6777)) - (0.42 * N_6778))], (i32f(S_6761.d[24].get()) | i32i(0)), w_6774.get(3), fl_6796, w_6774.get(10));
        {  let t23 = S_6761.d[19].get(); let t24 = (t23 + (dt_6763 * (0.9 + (1.6 * w_6774.get(1))))); S_6761.d[19].set(t24);  };
        if (S_6761.d[19].get() > 132.0) {
            S_6761.d[19].set(-5.0);;
        }
        {  let t25 = S_6761.d[20].get(); let t26 = (t25 + (dt_6763 * (0.5 + (1.1 * w_6774.get(1))))); S_6761.d[20].set(t26);  };
        if (S_6761.d[20].get() > 132.0) {
            S_6761.d[20].set(-4.0);;
        }
        if (fog_6781 < 0.98) {
            self.f_rect_23(i64f(m::round(S_6761.d[20].get())), 10, 2, 2, &P_6782.get(6), f64::NAN);
            self.f_px_20_1((i64f(m::round(S_6761.d[20].get())) + 1), 11, &P_6782.get(7), f64::NAN);
            self.f_moonlet_950(S_6761.d[19].get(), 5, 2, &P_6782.get(5), &P_6782.get(7));
        }
        if (w_6774.get(10) > 0.02) {
            self.f_aurora_918(&S_6761, t_6764, (w_6774.get(10) * 0.95), fl_6796, &self.f_mix_4(&Arr::of(vec![120.0, 255.0, 216.0]), &Arr::of(vec![208.0, 168.0, 255.0]), (0.3 + (0.35 * m::sin((t_6764 * 0.2))))));
        }
        q_4_9508 = self.f_mix_4(&P_6782.get(7), &P_6782.get(1), 0.4);;
        x_3_9499 = 62;;
        'l6: while (x_3_9499 < 128) {
            self.f_vl_25(x_3_9499, S_6761.fr_.r().geti(x_3_9499), 5, &q_4_9508, f64::NAN);
            x_3_9499 = x_3_9499 + 1;
        }
        if (fog_6781 > 0.02) {
            y_4_9502 = 4;;
            'l7: while (y_4_9502 < 18) {
                self.f_hl_24_0(0, y_4_9502, 128, &P_6782.get(1), ((fog_6781 * m::min(0.85, (((y_4_9502 - 3) as f64) * 0.075))) * 0.8));
                y_4_9502 = y_4_9502 + 1;
            }
        }
        a_3_9511 = (0.12 + (S_6761.d[12].get() * 0.55));;
        p_6771 = self.f_mix_4(&P_6782.get(5), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);;
        r_6772 = self.f_mix_4(&P_6782.get(6), &P_6782.get(5), 0.45);;
        if (sunv_6801 > 0.1) {
            p_6771 = self.f_mix_4(&p_6771, &Arr::of(vec![255.0, 240.0, 184.0]), (sunv_6801 * 0.6));;
            r_6772 = self.f_mix_4(&r_6772, &Arr::of(vec![255.0, 180.0, 104.0]), (sunv_6801 * 0.5));;
        }
        self.f_plume_917(&S_6761, 111, 16, (3.0 + ((12.0 * self.f_val_913(&Arr::<f64>::of(vec![0.3, 0.35, 0.6, 0.2, 0.2, 0.6, 0.95, 0.7, 0.4, 0.8, 0.3, 1.0]), &w_6774)) * (0.85 + (0.15 * m::sin(((t_6764 * 0.9) + 2.0)))))), 5.0, a_3_9511, (t_6764 + 3.0), &p_6771, &r_6772, (0.9 - (0.3 * fog_6781)), 2);
        self.f_plume_917(&S_6761, 25, 15, (2.0 + ((8.0 * self.f_val_913(&Arr::<f64>::of(vec![0.2, 0.3, 0.5, 0.1, 0.1, 0.5, 0.9, 0.5, 0.3, 0.7, 0.2, 0.9]), &w_6774)) * (0.85 + (0.15 * m::sin((t_6764 * 0.7)))))), 3.5, a_3_9511, (t_6764 + 7.0), &p_6771, &r_6772, (0.8 - (0.3 * fog_6781)), 5);
        self.f_plume_917(&S_6761, 60, 16, (17.0 * er_2_9503), 9.0, a_3_9511, t_6764, &p_6771, &r_6772, (1.0 - (0.3 * fog_6781)), 0);
        q_5_9509 = { let t27 = S_6761.q_.get(); if t27.some() { t27 } else { {  let t28 = R::new(S10 { gl_: JC::new(<Arr<f64>>::u()), lw_: JC::new(<Arr<f64>>::u()), sh_: Cell::new(f64::NAN), add_: Cell::new(f64::NAN), under_: Cell::new(f64::NAN), snow_: Cell::new(f64::NAN), fla_: Cell::new(f64::NAN), top_: Cell::new(f64::NAN), deep_: Cell::new(f64::NAN), sl_: Cell::new(f64::NAN), shf_: Cell::new(f64::NAN), dim_: Cell::new(f64::NAN), wc_: JC::new(<Arr<f64>>::u()), wa_: Cell::new(f64::NAN), rc_: JC::new(<Arr<f64>>::u()), ra_: Cell::new(f64::NAN), ft_: Cell::new(f64::NAN), k1_: JC::new(<Arr<f64>>::u()), k2_: JC::new(<Arr<f64>>::u()), h1_: JC::new(<Arr<f64>>::u()), h2_: JC::new(<Arr<f64>>::u()), hot_: JC::new(<Arr<f64>>::u()), x1_: JC::new(<Arr<f64>>::u()), x2_: JC::new(<Arr<f64>>::u()), w1_: JC::new(<Arr<f64>>::u()), w2_: JC::new(<Arr<f64>>::u()), s1_: JC::new(<Arr<f64>>::u()), s2_: JC::new(<Arr<f64>>::u()), wh_: JC::new(<Arr<f64>>::u()), h2w_: JC::new(<Arr<f64>>::u()), br_: JC::new(<Arr<f64>>::u()), br2_: JC::new(<Arr<f64>>::u()), gl2_: JC::new(<Arr<f64>>::u()), sl1_: JC::new(<Arr<f64>>::u()), sl2_: JC::new(<Arr<f64>>::u()), lk1_: JC::new(<Arr<f64>>::u()), lk2_: JC::new(<Arr<f64>>::u()), m0_: JC::new(<Arr<f64>>::u()), m1_: JC::new(<Arr<f64>>::u()), m2_: JC::new(<Arr<f64>>::u()), cab_: JC::new(<Arr<f64>>::u()) }); S_6761.q_.set(t28.clone()); t28 } } };;
        q_5_9509.gl_.set(gl_6798.clone());;
        q_5_9509.lw_.set(lw_6799.clone());;
        {  let t29 = self.f_smooth01_150(v_6775.get(1), 0.05, 0.9); q_5_9509.sh_.set(t29); };
        q_5_9509.add_.set(((((-1.5) * w_6774.get(3)) + (1.5 * w_6774.get(9))) - (5.5 * w_6774.get(10))));;
        q_5_9509.under_.set(((0.5 + (1.6 * N_6778)) + (0.5 * w_6774.get(7))));;
        q_5_9509.snow_.set(((snow_6784 * 3.4) + (hail_6785 * 1.6)));;
        q_5_9509.fla_.set(fla_6797);;
        self.f_shellPx_920(&S_6761, &q_5_9509);
        self.f_lenses_921(&S_6761, &q_5_9509, t_6764);
        S_6761.op_.set({ let t30 = S_6761.op_.get(); if t30.some() { t30 } else { Arr::<f64>::of(vec![0.0, 0.0, 0.0]) } });;
        S_6761.op_.r().set(0, (((0.55 * lake_6787) + (0.7 * sto_6780)) + (0.3 * fla_6797)));;
        S_6761.op_.r().set(1, m::min(1.0, ((er_2_9503 * 0.9) + (0.4 * sto_6780))));;
        S_6761.op_.r().set(2, (((0.55 * lake_6787) + (0.8 * sto_6780)) + (0.2 * fla_6797)));;
        self.f_cracks_922(&S_6761, &q_5_9509, t_6764, &S_6761.op_.get());
        if ((w_6774.get(10) > 0.03) && (fl_6796 > 0.03)) {
            self.f_trees_923(&S_6761, S_6761.d[11].get(), m::min(1.0, (fla_6797 * 1.5)), S_6761.d[10].get(), &Arr::of(vec![255.0, 255.0, 255.0]), &gl_6798);
            self.f_trees_923(&S_6761, ((S_6761.d[11].get() + 2.0) % 4.0), m::min(1.0, (fla_6797 * 0.8)), (S_6761.d[10].get() - 2.4), &lw_6799, &gl_6798);
        }
        q_5_9509.top_.set((25.0 - (2.0 * w_6774.get(3))));;
        q_5_9509.deep_.set((2.0 + (1.5 * w_6774.get(9))));;
        q_5_9509.sl_.set((((0.22 * D_6776) + (0.75 * U_6777)) + (0.05 * N_6778)));;
        {  let t31 = (self.f_val_913(&self.g_SHV_6136, &w_6774) * (((6.5 * D_6776) + (9.0 * U_6777)) + (4.0 * N_6778))); q_5_9509.shf_.set(t31); };
        q_5_9509.dim_.set(((1.0 - (0.3 * gd_6795)) - (0.1 * sto_6780)));;
        {  let t32 = self.f_mix_4(&Arr::of(vec![255.0, 184.0, 104.0]), &Arr::of(vec![255.0, 220.0, 152.0]), D_6776); q_5_9509.wc_.set(t32); };
        q_5_9509.wa_.set((((((0.42 * D_6776) + (0.78 * U_6777)) + (0.95 * N_6778)) * (0.9 + (0.1 * m::sin((t_6764 * 1.3))))) * (1.0 - (0.35 * fog_6781))));;
        {  let t33 = self.f_mix_4(&Arr::of(vec![244.0, 120.0, 208.0]), &P_6782.get(10), (0.25 * D_6776)); q_5_9509.rc_.set(t33); };
        q_5_9509.ra_.set((((((0.4 * D_6776) + (0.55 * U_6777)) + (0.8 * N_6778)) * (0.9 + (0.1 * m::sin((t_6764 * 0.9))))) + (0.3 * fla_6797)));;
        self.f_lightF_924(&S_6761, &q_5_9509);
        self.f_waterPx_925(&S_6761, &q_5_9509);
        if ((w_6774.get(2) > 0.03) || (sto_6780 > 0.05)) {
            self.f_drift_948(&S_6761, t_6764, m::max(w_6774.get(2), (sto_6780 * 0.8)), &self.f_mix_4(&P_6782.get(9), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45));
        }
        pw_6802 = self.f_mix_4(&P_6782.get(9), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        g1_6803 = self.f_mix_4(&Arr::of(vec![255.0, 216.0, 140.0]), &P_6782.get(9), 0.1);
        g2_6804 = self.f_mix_4(&Arr::of(vec![232.0, 168.0, 120.0]), &P_6782.get(10), 0.25);
        g3_6805 = self.f_mix_4(&pw_6802, &Arr::of(vec![255.0, 240.0, 204.0]), 0.5);
        d1_6806 = self.f_mix_4(&self.f_mix_4(&P_6782.get(13), &P_6782.get(12), 0.75), &Arr::of(vec![176.0, 160.0, 220.0]), 0.3);
        d2_6807 = self.f_mix_4(&P_6782.get(13), &P_6782.get(10), 0.3);
        d3_6808 = self.f_mix_4(&pw_6802, &Arr::of(vec![216.0, 204.0, 244.0]), 0.45);
        i_4_9497 = 0;;
        'l8: while (i_4_9497 < self.g_CH_6148.len()) {
            b_3_9516 = self.g_CH_6148.get(i_4_9497);;
            a_4_9512 = (if (i_4_9497 == 3) { (ft_2_9505 as f64) } else { b_3_9516[2] });;
            if tr(b_3_9516[5]) {
                self.f_smoke_926(&S_6761, i_4_9497, ((b_3_9516[0] + b_3_9516[4]) + 0.5), (a_4_9512 - 1.0), (b_3_9516[3] * 0.75), cur_6789, t_6764, &g1_6803, &g2_6804, &g3_6805, (0.95 - (0.25 * gd_6795)));
            } else {
                self.f_smoke_926(&S_6761, i_4_9497, ((b_3_9516[0] + b_3_9516[4]) + 0.5), (a_4_9512 - 1.0), (b_3_9516[3] * 0.8), cur_6789, t_6764, &d1_6806, &d2_6807, &d3_6808, 0.92);
            }
            i_4_9497 = i_4_9497 + 1;
        }
        if ((gd_6795 > 0.0) && (fog_6781 > 0.5)) {
        }
        q_5_9509.ft_.set((ft_2_9505 as f64));;
        q_5_9509.snow_.set(snow_6784);;
        q_5_9509.k1_.set(P_6782.get(12));;
        q_5_9509.k2_.set(P_6782.get(13));;
        {  let t34 = self.f_mix_4(&P_6782.get(12), &Arr::of(vec![255.0, 180.0, 164.0]), (0.5 - (0.15 * N_6778))); q_5_9509.h1_.set(t34); };
        {  let t35 = self.f_mix_4(&P_6782.get(13), &Arr::of(vec![88.0, 40.0, 96.0]), 0.3); q_5_9509.h2_.set(t35); };
        {  let t36 = self.f_mix_4(&Arr::of(vec![255.0, 152.0, 56.0]), &Arr::of(vec![255.0, 208.0, 112.0]), (0.5 + (0.5 * m::sin((t_6764 * 1.1))))); q_5_9509.hot_.set(t36); };
        {  let t37 = self.f_mix_4(&Arr::of(vec![255.0, 212.0, 244.0]), &P_6782.get(9), 0.12); q_5_9509.x1_.set(t37); };
        {  let t38 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![168.0, 72.0, 196.0]), &Arr::of(vec![224.0, 96.0, 192.0]), 0.3), &P_6782.get(11), 0.28); q_5_9509.x2_.set(t38); };
        if (fla_6797 > 0.02) {
            {  let t39 = self.f_mix_4(&q_5_9509.x1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (fla_6797 * 0.6)); q_5_9509.x1_.set(t39); };
            {  let t40 = self.f_mix_4(&q_5_9509.x2_.get(), &Arr::of(vec![255.0, 144.0, 240.0]), (fla_6797 * 0.6)); q_5_9509.x2_.set(t40); };
        }
        {  let t41 = self.f_mix_4(&P_6782.get(5), &Arr::of(vec![255.0, 255.0, 255.0]), (0.4 * D_6776)); q_5_9509.w1_.set(t41); };
        q_5_9509.w2_.set(P_6782.get(6));;
        self.f_sceneryPx_927(&S_6761, &q_5_9509);
        if (tr(S_6761.d[22].get()) || (S_6761.d[6].get() < 0.2)) {
            q_5_9509.s1_.set(g3_6805.clone());;
            {  let t42 = self.f_mix_4(&g3_6805, &P_6782.get(12), 0.35); q_5_9509.s2_.set(t42); };
            self.f_collapse_938(&S_6761, dt_6763, S_6761.d[6].get(), &q_5_9509);
        }
        z_6809 = { let t43 = S_6761.z_.get(); if t43.some() { t43 } else { {  let t44 = R::new(S8 { r1_: JC::new(<Arr<f64>>::u()), r2_: JC::new(<Arr<f64>>::u()), r3_: JC::new(<Arr<f64>>::u()), k0_: JC::new(<Arr<f64>>::u()), k1_: JC::new(<Arr<f64>>::u()), k2_: JC::new(<Arr<f64>>::u()), k3_: JC::new(<Arr<f64>>::u()), g0_: JC::new(<Arr<f64>>::u()), g1_: JC::new(<Arr<f64>>::u()), g2_: JC::new(<Arr<f64>>::u()), g3_: JC::new(<Arr<f64>>::u()), g4_: JC::new(<Arr<f64>>::u()) }); S_6761.z_.set(t44.clone()); t44 } } };
        {  let t45 = self.f_mix_4(&Arr::of(vec![216.0, 255.0, 232.0]), &P_6782.get(9), 0.1); z_6809.r1_.set(t45); };
        {  let t46 = self.f_mix_4(&Arr::of(vec![92.0, 240.0, 184.0]), &P_6782.get(9), 0.18); z_6809.r2_.set(t46); };
        {  let t47 = self.f_mix_4(&Arr::of(vec![40.0, 168.0, 152.0]), &P_6782.get(10), 0.25); z_6809.r3_.set(t47); };
        {  let t48 = self.f_mix_4(&Arr::of(vec![255.0, 224.0, 208.0]), &P_6782.get(9), 0.14); z_6809.k0_.set(t48); };
        {  let t49 = self.f_mix_4(&Arr::of(vec![252.0, 180.0, 172.0]), &P_6782.get(9), 0.16); z_6809.k1_.set(t49); };
        {  let t50 = self.f_mix_4(&Arr::of(vec![220.0, 140.0, 176.0]), &P_6782.get(9), 0.18); z_6809.k2_.set(t50); };
        {  let t51 = self.f_mix_4(&Arr::of(vec![168.0, 112.0, 176.0]), &P_6782.get(10), 0.22); z_6809.k3_.set(t51); };
        if (S_6761.d[17].get() <= 0.0) {
            {  let t52 = S_6761.d[13].get(); let t53 = (t52 + ((dt_6763 * 8.5) * S_6761.d[14].get())); S_6761.d[13].set(t53);  };
            if ((S_6761.d[13].get() > 172.0) || (S_6761.d[13].get() < -44.0)) {
                S_6761.d[17].set(1.5);;
                S_6761.d[14].set((-(S_6761.d[14].get())));;
            }
        } else {
            if tr(self.g_SWM_6142.getf(sc_6773)) {
                {  let t54 = S_6761.d[17].get(); let t55 = (t54 - dt_6763); S_6761.d[17].set(t55);  };
            }
        }
        if (S_6761.d[18].get() <= 0.0) {
            {  let t56 = S_6761.d[15].get(); let t57 = (t56 + ((dt_6763 * 6.5) * S_6761.d[16].get())); S_6761.d[15].set(t57);  };
            if ((S_6761.d[15].get() > 156.0) || (S_6761.d[15].get() < -28.0)) {
                S_6761.d[18].set(3.0);;
                S_6761.d[16].set((-(S_6761.d[16].get())));;
            }
        } else {
            if tr(self.g_SWM_6142.getf(sc_6773)) {
                {  let t58 = S_6761.d[18].get(); let t59 = (t58 - dt_6763); S_6761.d[18].set(t59);  };
            }
        }
        ky_6810 = (((40.0 + (5.0 * m::sin(((S_6761.d[15].get() * 0.04) + 0.6)))) + (7.5 * m::exp((((-(((S_6761.d[15].get() - 60.0) - (6.0 * S_6761.d[16].get())))) * ((S_6761.d[15].get() - 60.0) - (6.0 * S_6761.d[16].get()))) / 1000.0)))) + (1.2 * m::sin((t_6764 * 1.5))));
        if (fog_6781 > 0.02) {
            if (S_6761.d[7].get() < 17.5) {
                z_6809.g0_.set(lw_6799.clone());;
                {  let t60 = self.f_mix_4(&P_6782.get(11), &gl_6798, 0.25); z_6809.g1_.set(t60); };
                {  let t61 = self.f_mix_4(&P_6782.get(11), &P_6782.get(13), 0.35); z_6809.g2_.set(t61); };
                {  let t62 = self.f_mix_4(&P_6782.get(11), &P_6782.get(13), 0.6); z_6809.g3_.set(t62); };
                {  let t63 = self.f_mix_4(&P_6782.get(11), &P_6782.get(13), 0.8); z_6809.g4_.set(t63); };
            }
        }
        self.f_kite_934(&S_6761, S_6761.d[15].get(), ky_6810, S_6761.d[16].get(), t_6764, &z_6809);
        if (fog_6781 > 0.02) {
            self.f_haze_946(&S_6761, &self.f_mix_4(&P_6782.get(9), &Arr::of(vec![255.0, 255.0, 255.0]), (0.25 * D_6776)), &P_6782.get(10), (fog_6781 * 0.8), 32, 64, (i32f((S_6761.d[9].get() * 2.0)) | i32i(0)), 0);
        }
        if (sto_6780 > 0.05) {
            self.f_haze_946(&S_6761, &self.f_mix_4(&P_6782.get(13), &P_6782.get(12), 0.35), &P_6782.get(13), (sto_6780 * 0.85), 27, 64, (i32i((i32f(S_6761.d[9].get()) | i32i(0))) & i32i(255)), 34);
        }
        if ((first_6762 || (S_6761.d[7].get() < 17.5)) || !z_6809.g0_.get().some()) {
            z_6809.g0_.set(lw_6799.clone());;
            {  let t64 = self.f_mix_4(&P_6782.get(11), &gl_6798, 0.45); z_6809.g1_.set(t64); };
            {  let t65 = self.f_mix_4(&P_6782.get(11), &P_6782.get(13), 0.45); z_6809.g2_.set(t65); };
            {  let t66 = self.f_mix_4(&self.f_mix_4(&P_6782.get(11), &P_6782.get(13), 0.7), &Arr::of(vec![16.0, 16.0, 48.0]), 0.25); z_6809.g3_.set(t66); };
            {  let t67 = self.f_mix_4(&self.f_mix_4(&P_6782.get(11), &P_6782.get(13), 0.8), &Arr::of(vec![8.0, 8.0, 32.0]), 0.4); z_6809.g4_.set(t67); };
        }
        self.f_motes_936(&S_6761, dt_6763, 54, cur_6789, &self.f_mix_4(&P_6782.get(9), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6), &self.f_mix_4(&z_6809.k0_.get(), &P_6782.get(9), 0.2), (0.75 + (0.25 * N_6778)));
        self.f_ribbon_932(&S_6761, S_6761.d[13].get(), S_6761.d[14].get(), t_6764, &z_6809);
        {  let t68 = self.f_mix_4(&P_6782.get(5), &Arr::of(vec![255.0, 255.0, 255.0]), ((0.6 * D_6776) + 0.3)); q_5_9509.wh_.set(t68); };
        {  let t69 = self.f_mix_4(&P_6782.get(5), &P_6782.get(6), 0.55); q_5_9509.h2w_.set(t69); };
        {  let t70 = self.f_mix_4(&P_6782.get(9), &Arr::of(vec![255.0, 255.0, 255.0]), 0.62); q_5_9509.br_.set(t70); };
        {  let t71 = self.f_mix_4(&P_6782.get(9), &Arr::of(vec![255.0, 255.0, 255.0]), 0.2); q_5_9509.br2_.set(t71); };
        {  let t72 = self.f_mix_4(&P_6782.get(6), &gl_6798, 0.4); q_5_9509.gl2_.set(t72); };
        {  let t73 = self.f_mix_4(&P_6782.get(5), &P_6782.get(6), 0.3); q_5_9509.sl1_.set(t73); };
        {  let t74 = self.f_mix_4(&P_6782.get(6), &P_6782.get(7), 0.35); q_5_9509.sl2_.set(t74); };
        {  let t75 = self.f_mix_4(&P_6782.get(9), &Arr::of(vec![255.0, 255.0, 255.0]), 0.28); q_5_9509.lk1_.set(t75); };
        q_5_9509.lk2_.set(P_6782.get(9));;
        self.f_block_928(&S_6761, &q_5_9509, bd_2_9504);
        if ((hail_6785 > 0.03) || (slu_6786 > 0.03)) {
            self.f_pack_942(&S_6761, hail_6785, slu_6786, &q_5_9509);
        }
        if (bri_6788 > 0.03) {
            self.f_brinicles_943(&S_6761, (bri_6788 * 13.0), t_6764, &q_5_9509, m::min(1.0, (bri_6788 * 2.0)));
        }
        if (w_6774.get(6) > 0.05) {
            self.f_pour_944(&S_6761, w_6774.get(6), t_6764, (63.0 - (8.0 * lake_6787)), &q_5_9509);
        }
        self.f_bubbles_937(&S_6761, dt_6763, m::max(bu_6791, (0.7 * sto_6780)), &Arr::of(vec![255.0, 255.0, 255.0]), &self.f_mix_4(&gl_6798, &P_6782.get(9), 0.4));
        {  let t76 = self.f_mix_4(&Arr::of(vec![255.0, 244.0, 220.0]), &P_6782.get(5), (0.25 + (0.3 * N_6778))); q_5_9509.m0_.set(t76); };
        {  let t77 = self.f_mix_4(&Arr::of(vec![255.0, 192.0, 72.0]), &P_6782.get(6), (0.12 + (0.2 * N_6778))); q_5_9509.m1_.set(t77); };
        {  let t78 = self.f_mix_4(&Arr::of(vec![88.0, 72.0, 120.0]), &P_6782.get(7), 0.2); q_5_9509.m2_.set(t78); };
        {  let t79 = self.f_mix_4(&Arr::of(vec![255.0, 240.0, 200.0]), &P_6782.get(9), 0.2); q_5_9509.cab_.set(t79); };
        a_5_9513 = ((0.35 + (9.0 * w_6774.get(2))) + (11.0 * sto_6780));;
        bx_6811 = (((44.0 + ((w_6774.get(2) + sto_6780) * 5.5)) + ((a_5_9513 * 0.62) * m::sin((t_6764 * (1.05 + (0.1 * sto_6780)))))) + (0.8 * m::sin((t_6764 * 0.33))));
        by_6812 = ((36.5 + (2.0 * m::sin((t_6764 * 0.16)))) - ((w_6774.get(2) + sto_6780) * 1.5));
        th_6813 = ((0.95 * m::sin(((t_6764 * 0.42) + 0.7))) - (0.02 * (bx_6811 - 44.0)));
        self.f_cone_931(&S_6761, bx_6811, (by_6812 + 4.0), th_6813, ((((0.42 * D_6776) + (0.6 * U_6777)) + (0.72 * N_6778)) + (0.14 * fog_6781)), &self.f_C_1(&Arr::of(vec![255.0, 244.0, 180.0])));
        self.f_probe_930(&S_6761, &q_5_9509, bx_6811, by_6812, S_6761.byn_.r().geti(44));
        self.f_winch_929(&q_5_9509, t_6764, dark_6800);
        b_4_9517 = (if ((sc_6773 == 5.0) || (sc_6773 == 6.0)) { 0 } else { (if (sc_6773 == 7.0) { 1 } else { (if (sc_6773 == 8.0) { 2 } else { (if (sc_6773 == 9.0) { 3 } else { (if (sc_6773 == 11.0) { 1 } else { (-1) }) }) }) }) });;
        if (S_6761.d[1].get() < 3.0) {
            b_4_9517 = (-1);;
        }
        a_6_9514 = (if first_6762 { 1.0 } else { self.f_smooth01_150(v_6775.getf(sc_6773), 0.15, 1.0) });;
        if ((b_4_9517 >= 0) || tr(S_6761.d[25].get())) {
            self.f_fallTick_940(&S_6761, dt_6763, (self.g_NA_6140.getf(sc_6773) * a_6_9514), (self.g_NO_6141.getf(sc_6773) * a_6_9514), b_4_9517, (S_6761.d[12].get() * 0.4), first_6762);
            self.f_fallPx_941(&S_6761, &q_5_9509, w_6774.get(6));
        }
        if (lake_6787 > 0.01) {
            self.f_lakePx_945(&S_6761, (64.0 - (9.0 * lake_6787)), t_6764, &q_5_9509);
        }
        if ((w_6774.get(2) > 0.03) || (sto_6780 > 0.05)) {
            self.f_ion_947(&S_6761, t_6764, m::max(w_6774.get(2), (sto_6780 * 0.55)), &self.f_mix_4(&Arr::of(vec![255.0, 208.0, 240.0]), &P_6782.get(2), 0.4), &Arr::of(vec![160.0, 255.0, 224.0]));
        }
        if (S_6761.d[7].get() < 17.5) {
            self.f_great_935(&S_6761, gx_6794, t_6764, &z_6809, (0.93 - (0.35 * fog_6781)));
        }
        self.f_calm_949(&S_6761);
    }

    fn f___frame_954(&self, op_6819: f64, t_6820: f64, dt_6821: f64, tod_6822: Sym, wx_6823: Sym, wind_6824: f64, page_6825: Sym, haze_6826: f64, lights_6827: bool, k_6828: f64, tt_6829: f64, p_6830: f64) {
        let mut o_6831: R<S0> = <R<S0>>::u();
        if (op_6819 == 9.0) {
            self.g___c_308.st_.set(R::new(S1 { ev_: JC::new(R::new(S2 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S3>>::u()), sp_icem_: JC::new(<R<S4>>::u()) }));;
            return;
        }
        o_6831 = R::new(S0 { tod_: Cell::new(tod_6822), wx_: Cell::new(wx_6823), wind_: Cell::new(wind_6824), haze_: Cell::new(haze_6826), lights_: Cell::new(lights_6827), future_: Cell::new(wx_6823), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6825) });
        self.g___c_308.t_.set(t_6820);;
        self.g___c_308.dt_.set(dt_6821);;
        self.g_WFLOOR_300.set(1.0);;
        self.f_noClip_19();
        self.f_anon_951(&self.g___c_308, &o_6831);
        self.f_noClip_19();
    }
}
