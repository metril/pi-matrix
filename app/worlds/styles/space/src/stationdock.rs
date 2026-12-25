// Converted from the JS world "stationdock" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("stationdock.bin");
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
    sp_dock_: JC<R<S4>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { ev_: Ld::ld(r), wk_: Ld::ld(r), sp_dock_: Ld::ld(r) } } }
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
    /// sc since el clk warm nc bm cl spk burn burnE brk inb dr0 wind ice hail np lk lp cx rice rx tx vo fo po r1 r2 ft fn fl cap dkn lf0 lift0 rimA ngt rl rip run
    d: [Cell<f64>; 41],
    x: Extra<f64>,
    st_: JC<R<S12>>,
    pl_: JC<Ta<f32>>,
    cn_: JC<Ta<f32>>,
    oc_: JC<Ta<f32>>,
    fi_: JC<Ta<f32>>,
    star_: JC<Arr<R<S8>>>,
    sh_: JC<Arr<R<S13>>>,
    sm_: JC<R<S14>>,
    rk_: JC<R<S15>>,
    bs_: JC<NMap<R<S16>>>,
    open_: JC<Ta<u8>>,
    si_: JC<Arr<f64>>,
    sd_: JC<Arr<f64>>,
    top_: JC<Arr<f64>>,
    und_: JC<Arr<f64>>,
    la_: JC<Arr<[f64; 3]>>,
    pi_: JC<Arr<f64>>,
    pn_: JC<Arr<f64>>,
    pu_: JC<Arr<f64>>,
    pv_: JC<Arr<f64>>,
    rm_: JC<Arr<[f64; 4]>>,
    pc_: JC<Arr<f64>>,
    pq_: JC<Arr<f64>>,
    at_: JC<Arr<[f64; 4]>>,
    pa_: JC<Arr<f64>>,
    cy_: JC<Arr<f64>>,
    sp_: JC<Arr<f64>>,
    ry_: JC<Ta<f32>>,
    v_: JC<Ta<f64>>,
    vg_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    wg_: JC<Ta<f64>>,
    dw_: JC<Ta<f64>>,
    pcl_: JC<Arr<Arr<f64>>>,
    lut_: JC<Ta<f32>>,
    skl_: JC<Ta<f32>>,
    shd_: JC<Ta<f32>>,
    lhl_: JC<Arr<f64>>,
    lhd_: JC<Arr<f64>>,
    L_: JC<Ta<f64>>,
    LR_: Cell<[f64; 3]>,
    wht_: JC<Arr<f64>>,
    edg_: JC<Arr<f64>>,
    hc_: JC<Arr<f64>>,
    fbl_: JC<Arr<f64>>,
    ryc_: JC<Arr<f64>>,
    fleet_: JC<Arr<R<S17>>>,
    belt_: JC<Arr<R<S18>>>,
    arm_: JC<R<S19>>,
    wt_: JC<Arr<R<S20>>>,
    lift_: JC<R<S21>>,
    dk_: JC<R<S17>>,
    wav_: JC<Ta<f64>>,
    pf_: JC<Arr<Arr<f64>>>,
    pt_: JC<Arr<R<S22>>>,
    lsh_: JC<Arr<f64>>,
    rimC_: JC<Arr<f64>>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), st_: Ld::ld(r), pl_: Ld::ld(r), cn_: Ld::ld(r), oc_: Ld::ld(r), fi_: Ld::ld(r), star_: Ld::ld(r), sh_: Ld::ld(r), sm_: Ld::ld(r), rk_: Ld::ld(r), bs_: Ld::ld(r), open_: Ld::ld(r), si_: Ld::ld(r), sd_: Ld::ld(r), top_: Ld::ld(r), und_: Ld::ld(r), la_: Ld::ld(r), pi_: Ld::ld(r), pn_: Ld::ld(r), pu_: Ld::ld(r), pv_: Ld::ld(r), rm_: Ld::ld(r), pc_: Ld::ld(r), pq_: Ld::ld(r), at_: Ld::ld(r), pa_: Ld::ld(r), cy_: Ld::ld(r), sp_: Ld::ld(r), ry_: Ld::ld(r), v_: Ld::ld(r), vg_: Ld::ld(r), w_: Ld::ld(r), wg_: Ld::ld(r), dw_: Ld::ld(r), pcl_: Ld::ld(r), lut_: Ld::ld(r), skl_: Ld::ld(r), shd_: Ld::ld(r), lhl_: Ld::ld(r), lhd_: Ld::ld(r), L_: Ld::ld(r), LR_: Ld::ld(r), wht_: Ld::ld(r), edg_: Ld::ld(r), hc_: Ld::ld(r), fbl_: Ld::ld(r), ryc_: Ld::ld(r), fleet_: Ld::ld(r), belt_: Ld::ld(r), arm_: Ld::ld(r), wt_: Ld::ld(r), lift_: Ld::ld(r), dk_: Ld::ld(r), wav_: Ld::ld(r), pf_: Ld::ld(r), pt_: Ld::ld(r), lsh_: Ld::ld(r), rimC_: Ld::ld(r) } } }
static K_S4: [Sym; 41] = [Sym(144), Sym(145), Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(142), Sym(137), Sym(135), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(169), Sym(170), Sym(171), Sym(172), Sym(138), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180)];
#[inline] fn K_S4_(k: Sym) -> Option<usize> { match k.0 { 144 => Some(0), 145 => Some(1), 146 => Some(2), 147 => Some(3), 148 => Some(4), 149 => Some(5), 150 => Some(6), 151 => Some(7), 152 => Some(8), 153 => Some(9), 154 => Some(10), 155 => Some(11), 156 => Some(12), 157 => Some(13), 142 => Some(14), 137 => Some(15), 135 => Some(16), 158 => Some(17), 159 => Some(18), 160 => Some(19), 161 => Some(20), 162 => Some(21), 163 => Some(22), 164 => Some(23), 165 => Some(24), 166 => Some(25), 167 => Some(26), 168 => Some(27), 169 => Some(28), 170 => Some(29), 171 => Some(30), 172 => Some(31), 138 => Some(32), 173 => Some(33), 174 => Some(34), 175 => Some(35), 176 => Some(36), 177 => Some(37), 178 => Some(38), 179 => Some(39), 180 => Some(40), _ => None } }
impl S4 {
    fn dg(&self, k: Sym) -> f64 { match K_S4_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S4_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S5 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S1>>,
    s_: JC<R<S25>>,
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
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S10 {
    /// day dusk night
    d: [JC<R<S9>>; 3],
    x: Extra<R<S9>>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S10: [Sym; 3] = [Sym(181), Sym(182), Sym(183)];
#[inline] fn K_S10_(k: Sym) -> Option<usize> { match k.0 { 181 => Some(0), 182 => Some(1), 183 => Some(2), _ => None } }
impl S10 {
    fn dg(&self, k: Sym) -> R<S9> { match K_S10_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S9>) { match K_S10_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S11 {
    e_: Cell<f64>,
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S12 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
    a_: JC<Ta<f32>>,
    b_: JC<Ta<f32>>,
    n_: JC<Ta<f32>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { w_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r), a_: Ld::ld(r), b_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S13 {
    s_: JC<R<S16>>,
    sl_: JC<Arr<[f64; 2]>>,
    hx_: Cell<f64>,
    ey_: Cell<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { s_: Ld::ld(r), sl_: Ld::ld(r), hx_: Ld::ld(r), ey_: Ld::ld(r) } } }
pub struct S14 {
    y_: JC<R<S16>>,
    t_: JC<R<S16>>,
    c_: JC<R<S16>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { y_: Ld::ld(r), t_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S15 {
    v_: JC<Arr<[f64; 3]>>,
    f_: JC<Arr<[f64; 3]>>,
    c_: JC<Arr<f64>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { v_: Ld::ld(r), f_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S16 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
    a_: JC<Ta<f32>>,
    b_: JC<Ta<f32>>,
    n_: JC<Ta<f32>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { w_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r), a_: Ld::ld(r), b_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S17 {
    k_: Cell<f64>,
    ph_: Cell<f64>,
    t_: Cell<f64>,
    s_: JC<R<S16>>,
    full_: JC<Arr<f64>>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    sn_: Cell<f64>,
    v_: Cell<f64>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { k_: Ld::ld(r), ph_: Ld::ld(r), t_: Ld::ld(r), s_: Ld::ld(r), full_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), sn_: Ld::ld(r), v_: Ld::ld(r) } } }
pub struct S18 {
    x_: Cell<f64>,
    c_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { x_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S19 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    st_: Cell<f64>,
    w_: Cell<f64>,
    i_: Cell<f64>,
    hold_: Cell<f64>,
    g_: Cell<f64>,
    o_: Cell<f64>,
    p_: Cell<f64>,
    tool_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { x_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), st_: Ld::ld(r), w_: Ld::ld(r), i_: Ld::ld(r), hold_: Ld::ld(r), g_: Ld::ld(r), o_: Ld::ld(r), p_: Ld::ld(r), tool_: Ld::ld(r) } } }
pub struct S20 {
    x_: Cell<f64>,
    v_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), v_: Ld::ld(r) } } }
pub struct S21 {
    p_: Cell<f64>,
    c_: Cell<f64>,
    k_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { p_: Ld::ld(r), c_: Ld::ld(r), k_: Ld::ld(r) } } }
pub struct S22 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    k_: Cell<f64>,
    on_: Cell<f64>,
    c_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    b_: Cell<f64>,
    g_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), k_: Ld::ld(r), on_: Ld::ld(r), c_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), b_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S23 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 12] = [Sym(133), Sym(184), Sym(185), Sym(134), Sym(186), Sym(132), Sym(187), Sym(135), Sym(188), Sym(131), Sym(189), Sym(130)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 184 => Some(1), 185 => Some(2), 134 => Some(3), 186 => Some(4), 132 => Some(5), 187 => Some(6), 135 => Some(7), 188 => Some(8), 131 => Some(9), 189 => Some(10), 130 => Some(11), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> f64 { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    _0_: Cell<f64>,
    _1_: Cell<[f64; 3]>,
    _2_: Cell<[f64; 3]>,
    _3_: Cell<[f64; 3]>,
    _4_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S25 {
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S6>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S10>,
    g_SKY_KEYS_85: Arr<R<S11>>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S5>,
    g_IX_6134: R<S23>,
    g_PAL_6135: Arr<Arr<Arr<[f64; 3]>>>,
    g_MAT_6136: Arr<Arr<f64>>,
    g_COVER_6149: Arr<f64>,
    g_SV_6150: Arr<f64>,
    g_VEIL_6151: Arr<f64>,
    g_CYC_6152: Arr<f64>,
    g_AUR_6153: Arr<f64>,
    g_TOOL_6154: Arr<f64>,
    g_SHW_6155: Arr<f64>,
    g_RAY_6156: Arr<f64>,
    g_BEAM_6157: Arr<f64>,
    g_CALL_6158: Arr<[f64; 3]>,
    g_BOX_6159: Arr<Arr<f64>>,
    g_FLP_6182: Arr<[f64; 2]>,
    g_SPOT_6206: Arr<[f64; 2]>,
    g_WAIT_6209: Arr<[f64; 5]>,
}
impl Core for W {
    const ID: &'static str = "stationdock";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_IX_6134: Ld::ld(r), g_PAL_6135: Ld::ld(r), g_MAT_6136: Ld::ld(r), g_COVER_6149: Ld::ld(r), g_SV_6150: Ld::ld(r), g_VEIL_6151: Ld::ld(r), g_CYC_6152: Ld::ld(r), g_AUR_6153: Ld::ld(r), g_TOOL_6154: Ld::ld(r), g_SHW_6155: Ld::ld(r), g_RAY_6156: Ld::ld(r), g_BEAM_6157: Ld::ld(r), g_CALL_6158: Ld::ld(r), g_BOX_6159: Ld::ld(r), g_FLP_6182: Ld::ld(r), g_SPOT_6206: Ld::ld(r), g_WAIT_6209: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_996(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut c_2_7116: Arr<f64> = <Arr<f64>>::u();
        c_2_7116 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7116.get(0));
        g_341 = self.f_lin_9(c_2_7116.get(1));
        b_342 = self.f_lin_9(c_2_7116.get(2));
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
        let mut l_2_7117: f64 = f64::NAN;
        let mut m_2_7118: f64 = f64::NAN;
        let mut s_2_7119: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7117 = ((l_347 * l_347) * l_347);;
        m_2_7118 = ((m_348 * m_348) * m_348);;
        s_2_7119 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7117) - (3.3077115913 * m_2_7118)) + (0.2309699292 * s_2_7119))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7117) + (2.6097574011 * m_2_7118)) - (0.3413193965 * s_2_7119))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7117) - (0.7034186147 * m_2_7118)) + (1.707614701 * s_2_7119))) as f64)]);
    }

    fn f_mixLab_14(&self, a_351: &Arr<f64>, b_352: &Arr<f64>, t_353: f64) -> Arr<f64> {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(&a_351);
        B_355 = self.f_labOf_13(&b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<Arr<f64>> {
        let mut k_716: Arr<R<S11>> = <Arr<R<S11>>>::u();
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
        let mut T_816: R<S9> = <R<S9>>::u();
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

    fn f_spr_908_0(&self, w_6252: i64, h_6253: i64) -> R<S12> {
        return R::new(S12 { w_: Cell::new((w_6252 as f64)), h_: Cell::new((h_6253 as f64)), m_: JC::new(Ta::<u8>::new(((w_6252 * h_6253) as f64))), a_: JC::new(Ta::<f32>::new(((w_6252 * h_6253) as f64))), b_: JC::new(Ta::<f32>::new(((w_6252 * h_6253) as f64))), n_: JC::new(Ta::<f32>::new(((w_6252 * h_6253) as f64))) });
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_7262: f64 = f64::NAN;
        n_2_7262 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7262 - (i64f(m::floor(n_2_7262)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_7262: f64 = f64::NAN;
        n_2_7262 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7262 - (i64f(m::floor(n_2_7262)) as f64));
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
        let mut xf_2_8456: f64 = f64::NAN;
        let mut yf_2_8458: f64 = f64::NAN;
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
                    xf_2_8456 = ((xf_4116 * xf_4116) * (3.0 - (2.0 * xf_4116)));;
                    yf_2_8458 = ((yf_4117 * yf_4117) * (3.0 - (2.0 * yf_4117)));;
                    a_4120 = self.f_hsh_84_0((((xi_4114 + (yi_4115 * 57)) + seed_4098) + (o_4104 * 991)));
                    b_4121 = self.f_hsh_84_1((((x2_4118 + ((yi_4115 * 57) as f64)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    c_4122 = self.f_hsh_84_1(((((xi_4114 as f64) + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    d_4123 = self.f_hsh_84_1((((x2_4118 + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    v_4108 = (v_4108 + (am_4109 * (((a_4120 + ((b_4121 - a_4120) * xf_2_8456)) + ((c_4122 - a_4120) * yf_2_8458)) + (((((a_4120 - b_4121) - c_4122) + d_4123) * xf_2_8456) * yf_2_8458))));;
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

    fn f_calm_915(&self, m_6301: &Ta<f32>, n_6302: i64) -> Ta<f32> {
        let mut m_6301 = m_6301.clone();
        let mut i_6303: i64 = 0;
        let mut x_6304: i64 = 0;
        let mut y_6305: i64 = 0;
        let mut o_6306: Ta<f32> = <Ta<f32>>::u();
        i_6303 = 0;;
        'l1: while (i_6303 < n_6302) {
            o_6306 = Ta::<f32>::new((m_6301.len() as f64));;
            y_6305 = 0;;
            'l2: while (y_6305 < 64) {
                x_6304 = 0;;
                'l3: while (x_6304 < 256) {
                    o_6306.set(((y_6305 * 256) + x_6304), ((((((m_6301.get(((y_6305 * 256) + x_6304)) * 2.0) + m_6301.get(((y_6305 * 256) + (i32i((x_6304 + 1)) & i32i(255))))) + m_6301.get(((y_6305 * 256) + (i32i((x_6304 + 255)) & i32i(255))))) + m_6301.get((((i32i((y_6305 + 1)) & i32i(63)) * 256) + x_6304))) + m_6301.get((((i32i((y_6305 + 63)) & i32i(63)) * 256) + x_6304))) / 6.0));;
                    x_6304 = x_6304 + 1;
                }
                y_6305 = y_6305 + 1;
            }
            m_6301 = o_6306.clone();;
            i_6303 = i_6303 + 1;
        }
        return m_6301.clone();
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

    fn f_spr_908_1(&self, w_6252: i64, h_6253: i64) -> R<S16> {
        return R::new(S16 { w_: Cell::new((w_6252 as f64)), h_: Cell::new((h_6253 as f64)), m_: JC::new(Ta::<u8>::new(((w_6252 * h_6253) as f64))), a_: JC::new(Ta::<f32>::new(((w_6252 * h_6253) as f64))), b_: JC::new(Ta::<f32>::new(((w_6252 * h_6253) as f64))), n_: JC::new(Ta::<f32>::new(((w_6252 * h_6253) as f64))) });
    }

    fn f_put_909_0(&self, s_6254: &R<S16>, x_6255: i64, y_6256: i64, m_6257: i64, a_6258: f64, b_6259: f64, n_6260: f64) {
        let mut i_6261: f64 = f64::NAN;
        if ((((x_6255 < 0) || (y_6256 < 0)) || ((x_6255 as f64) >= s_6254.w_.get())) || ((y_6256 as f64) >= s_6254.h_.get())) {
            return;
        }
        i_6261 = (((y_6256 as f64) * s_6254.w_.get()) + (x_6255 as f64));
        s_6254.m_.r().setif(i_6261, m_6257);;
        s_6254.a_.r().setf(i_6261, a_6258);;
        s_6254.b_.r().setf(i_6261, (if b_6259.is_nan() { (a_6258 * 0.6) } else { b_6259 }));;
        s_6254.n_.r().setf(i_6261, (if n_6260.is_nan() { 0.4 } else { n_6260 }));;
    }

    fn f_hull_911(&self, s_6273: &R<S16>, x0_6274: i64, x1_6275: i64, ft_6276: u16, fb2_6277: u16, m_6278: i64) {
        let mut x_6279: i64 = 0;
        let mut y_6280: i64 = 0;
        let mut t_6281: i64 = 0;
        let mut b_6282: i64 = 0;
        let mut v_6283: f64 = f64::NAN;
        x_6279 = x0_6274;;
        'l1: while (x_6279 <= x1_6275) {
            t_6281 = i64f(m::round(self.call0(ft_6276, (x_6279 as f64))));;
            b_6282 = i64f(m::round(self.call1(fb2_6277, (x_6279 as f64))));;
            y_6280 = t_6281;;
            'l2: while (y_6280 <= b_6282) {
                v_6283 = ((((y_6280 - t_6281) as f64) + 0.5) / (((b_6282 - t_6281) + 1) as f64));;
                self.f_put_909_0(&s_6273, x_6279, y_6280, m_6278, (if (v_6283 < 0.2) { 1.05 } else { (if (v_6283 < 0.45) { 0.86 } else { (if (v_6283 < 0.7) { 0.55 } else { (if (v_6283 < 0.88) { 0.24 } else { 0.05 }) }) }) }), (if (v_6283 < 0.2) { 0.95 } else { (if (v_6283 < 0.5) { 0.42 } else { (if (v_6283 < 0.75) { 0.2 } else { 0.05 }) }) }), (if (v_6283 < 0.2) { 0.45 } else { (if (v_6283 < 0.6) { 0.3 } else { (if (v_6283 < 0.85) { 0.62 } else { 0.85 }) }) }));
                y_6280 = y_6280 + 1;
            }
            x_6279 = x_6279 + 1;
        }
    }

    fn f_clamp_2_1(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_dye_912(&self, s_6284: &R<S16>, x_6285: i64, y_6286: i64, w_6287: i64, h_6288: i64, m_6289: i64, k_6290: f64) {
        let mut j_6291: i64 = 0;
        let mut i_6292: i64 = 0;
        let mut q_6293: f64 = f64::NAN;
        j_6291 = y_6286;
        'l1: while (j_6291 < (y_6286 + h_6288)) {
            i_6292 = x_6285;
            'l2: while (i_6292 < (x_6285 + w_6287)) {
                q_6293 = (((j_6291 as f64) * s_6284.w_.get()) + (i_6292 as f64));
                if (((((i_6292 >= 0) && ((i_6292 as f64) < s_6284.w_.get())) && (j_6291 >= 0)) && ((j_6291 as f64) < s_6284.h_.get())) && (s_6284.m_.r().getif(q_6293) != 0)) {
                    s_6284.m_.r().setif(q_6293, m_6289);;
                    if tr(k_6290) {
                        { let t0 = s_6284.a_.get(); let t1 = q_6293; let t2 = self.f_clamp_2_1((s_6284.a_.r().getf(q_6293) + k_6290), 0, 1.2); t0.setf(t1, t2); };
                        { let t3 = s_6284.n_.get(); let t4 = q_6293; let t5 = self.f_clamp_2_2((s_6284.n_.r().getf(q_6293) + (k_6290 * 0.5)), 0.0, 1.2); t3.setf(t4, t5); };
                    }
                }
                i_6292 = i_6292 + 1;
            }
            j_6291 = j_6291 + 1;
        }
    }

    fn f_box_910_0(&self, s_6262: &R<S16>, x_6263: i64, y_6264: i64, w_6265: i64, h_6266: i64, m_6267: i64, a_6268: f64, b_6269: f64, n_6270: f64) {
        let mut j_6271: i64 = 0;
        let mut i_6272: i64 = 0;
        j_6271 = 0;
        'l1: while (j_6271 < h_6266) {
            i_6272 = 0;
            'l2: while (i_6272 < w_6265) {
                self.f_put_909_0(&s_6262, (x_6263 + i_6272), (y_6264 + j_6271), m_6267, a_6268, b_6269, n_6270);
                i_6272 = i_6272 + 1;
            }
            j_6271 = j_6271 + 1;
        }
    }

    fn f_put_909_1(&self, s_6254: &R<S16>, x_6255: i64, y_6256: i64, m_6257: i64, a_6258: i64, b_6259: f64, n_6260: f64) {
        let mut i_6261: f64 = f64::NAN;
        if ((((x_6255 < 0) || (y_6256 < 0)) || ((x_6255 as f64) >= s_6254.w_.get())) || ((y_6256 as f64) >= s_6254.h_.get())) {
            return;
        }
        i_6261 = (((y_6256 as f64) * s_6254.w_.get()) + (x_6255 as f64));
        s_6254.m_.r().setif(i_6261, m_6257);;
        s_6254.a_.r().setif(i_6261, a_6258);;
        s_6254.b_.r().setf(i_6261, (if b_6259.is_nan() { ((a_6258 as f64) * 0.6) } else { b_6259 }));;
        s_6254.n_.r().setf(i_6261, (if n_6260.is_nan() { 0.4 } else { n_6260 }));;
    }

    fn f_box_910_1(&self, s_6262: &R<S16>, x_6263: i64, y_6264: i64, w_6265: i64, h_6266: i64, m_6267: i64, a_6268: i64, b_6269: f64, n_6270: f64) {
        let mut j_6271: i64 = 0;
        let mut i_6272: i64 = 0;
        j_6271 = 0;
        'l1: while (j_6271 < h_6266) {
            i_6272 = 0;
            'l2: while (i_6272 < w_6265) {
                self.f_put_909_1(&s_6262, (x_6263 + i_6272), (y_6264 + j_6271), m_6267, a_6268, b_6269, n_6270);
                i_6272 = i_6272 + 1;
            }
            j_6271 = j_6271 + 1;
        }
    }

    fn f_rims_913(&self, s_6294: &R<S16>) -> R<S16> {
        let mut x_6295: i64 = 0;
        let mut y_6296: i64 = 0;
        let mut i_6297: f64 = f64::NAN;
        y_6296 = 0;;
        'l1: while ((y_6296 as f64) < s_6294.h_.get()) {
            x_6295 = 0;;
            'l2: while ((x_6295 as f64) < s_6294.w_.get()) {
                'c2: {
                    i_6297 = (((y_6296 as f64) * s_6294.w_.get()) + (x_6295 as f64));;
                    if ((!(s_6294.m_.r().getif(i_6297) != 0) || (s_6294.m_.r().getif(i_6297) == 13)) || ((s_6294.m_.r().getif(i_6297) > 16) && (s_6294.m_.r().getif(i_6297) < 19))) {
                        break 'c2;
                    }
                    if (!(y_6296 != 0) || !(s_6294.m_.r().getif((i_6297 - s_6294.w_.get())) != 0)) {
                        s_6294.b_.r().setf(i_6297, 1.55);;
                        s_6294.a_.r().setf(i_6297, m::max(s_6294.a_.r().getf(i_6297), 1.15));;
                    } else {
                        if (!(x_6295 != 0) || !(s_6294.m_.r().getif((i_6297 - 1.0)) != 0)) {
                            s_6294.b_.r().setf(i_6297, 1.4);;
                        }
                    }
                    if (((y_6296 as f64) == (s_6294.h_.get() - 1.0)) || !(s_6294.m_.r().getif((i_6297 + s_6294.w_.get())) != 0)) {
                        s_6294.n_.r().setf(i_6297, m::max(s_6294.n_.r().getf(i_6297), 0.9));;
                    }
                }
                x_6295 = x_6295 + 1;
            }
            y_6296 = y_6296 + 1;
        }
        return s_6294.clone();
    }

    fn f_ships_916(&self) -> Arr<R<S13>> {
        let mut L_6307: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut s_6308: R<S16> = <R<S16>>::u();
        let mut i_6309: i64 = 0;
        let mut x_6310: i64 = 0;
        let mut s_2_9423: R<S16> = <R<S16>>::u();
        let mut s_3_9424: R<S16> = <R<S16>>::u();
        let mut s_4_9425: R<S16> = <R<S16>>::u();
        let mut i_2_9426: i64 = 0;
        let mut i_3_9427: i64 = 0;
        let mut x_2_9428: i64 = 0;
        let mut x_3_9429: i64 = 0;
        let mut x_4_9430: i64 = 0;
        L_6307 = Arr::<R<S13>>::of(vec![]);
        s_6308 = self.f_spr_908_1(52, 20);;
        self.f_hull_911(&s_6308, 4, 50, 917, 918, 5);
        self.f_dye_912(&s_6308, 4, 15, 47, 1, 1, 0.2);
        self.f_dye_912(&s_6308, 4, 16, 47, 4, 6, f64::NAN);
        self.f_box_910_0(&s_6308, 4, 9, 8, 2, 1, 0.9, 0.5, 0.5);
        self.f_box_910_0(&s_6308, 6, 2, 5, 3, 1, 0.95, 0.5, 0.4);
        self.f_box_910_1(&s_6308, 7, 3, 4, 1, 13, 1, f64::NAN, f64::NAN);
        self.f_box_910_0(&s_6308, 9, 0, 1, 2, 12, 0.8, f64::NAN, f64::NAN);
        self.f_box_910_1(&s_6308, 13, 10, 29, 1, 12, 1, 1.0, 0.6);
        self.f_box_910_0(&s_6308, 0, 7, 4, 4, 15, 0.5, 0.9, 0.4);
        self.f_box_910_0(&s_6308, 0, 12, 4, 4, 15, 0.3, 0.7, 0.5);
        self.f_box_910_1(&s_6308, 0, 7, 4, 1, 12, 1, 1.3, f64::NAN);
        self.f_box_910_0(&s_6308, 0, 12, 4, 1, 12, 0.8, 1.2, f64::NAN);
        i_6309 = 0;;
        'l1: while (i_6309 < 3) {
            self.f_box_910_1(&s_6308, (43 + (i_6309 * 2)), 9, 1, 2, 13, 1, f64::NAN, f64::NAN);
            i_6309 = i_6309 + 1;
        }
        self.f_box_910_1(&s_6308, 47, 13, 2, 1, 17, 1, f64::NAN, f64::NAN);
        x_6310 = 15;;
        'l2: while (x_6310 < 41) {
            self.f_box_910_1(&s_6308, x_6310, 13, 2, 1, 17, 1, f64::NAN, f64::NAN);
            x_6310 = (x_6310 + 6);;
        }
        let _ = L_6307.clone().push(R::new(S13 { s_: JC::new(self.f_rims_913(&s_6308)), sl_: JC::new(Arr::<[f64; 2]>::of(vec![[14.0, 3.0], [23.0, 3.0], [32.0, 3.0]])), hx_: Cell::new(17.0), ey_: Cell::new(11.0) }));
        s_2_9423 = self.f_spr_908_1(60, 16);;
        self.f_hull_911(&s_2_9423, 3, 59, 919, 920, 1);
        self.f_dye_912(&s_2_9423, 3, 12, 57, 1, 8, f64::NAN);
        self.f_dye_912(&s_2_9423, 3, 13, 54, 3, 4, f64::NAN);
        x_2_9428 = 27;;
        'l3: while (x_2_9428 < 53) {
            self.f_box_910_1(&s_2_9423, x_2_9428, 7, 2, 1, 13, 1, f64::NAN, f64::NAN);
            if (x_2_9428 < 50) {
                self.f_box_910_1(&s_2_9423, (x_2_9428 - 1), 10, 2, 1, 13, 1, f64::NAN, f64::NAN);
            }
            x_2_9428 = (x_2_9428 + 3);;
        }
        self.f_box_910_1(&s_2_9423, 53, 7, 4, 1, 13, 1, f64::NAN, f64::NAN);
        self.f_box_910_1(&s_2_9423, 4, 1, 3, 1, 8, 1, f64::NAN, f64::NAN);
        self.f_box_910_0(&s_2_9423, 4, 2, 4, 2, 8, 0.8, f64::NAN, f64::NAN);
        self.f_box_910_0(&s_2_9423, 4, 4, 5, 2, 8, 0.7, f64::NAN, f64::NAN);
        self.f_box_910_0(&s_2_9423, 4, 6, 6, 3, 8, 0.6, f64::NAN, f64::NAN);
        self.f_box_910_0(&s_2_9423, 0, 9, 3, 3, 15, 0.5, 0.8, 0.5);
        self.f_box_910_1(&s_2_9423, 0, 9, 3, 1, 12, 1, 1.3, f64::NAN);
        let _ = L_6307.clone().push(R::new(S13 { s_: JC::new(self.f_rims_913(&s_2_9423)), sl_: JC::new(Arr::<[f64; 2]>::of(vec![[11.0, 2.0], [21.0, 2.0]])), hx_: Cell::new(16.0), ey_: Cell::new(10.0) }));
        s_3_9424 = self.f_spr_908_1(56, 20);;
        self.f_hull_911(&s_3_9424, 4, 54, 921, 922, 11);
        self.f_hull_911(&s_3_9424, 25, 45, 923, 924, 1);
        self.f_dye_912(&s_3_9424, 34, 4, 2, 9, 11, f64::NAN);
        self.f_dye_912(&s_3_9424, 28, 4, 1, 9, 12, f64::NAN);
        self.f_dye_912(&s_3_9424, 41, 4, 1, 9, 12, f64::NAN);
        self.f_dye_912(&s_3_9424, 4, 17, 50, 3, 6, f64::NAN);
        self.f_box_910_1(&s_3_9424, 48, 8, 5, 2, 13, 1, f64::NAN, f64::NAN);
        self.f_box_910_0(&s_3_9424, 4, 14, 40, 1, 7, 0.9, f64::NAN, f64::NAN);
        self.f_box_910_0(&s_3_9424, 5, 5, 3, 7, 11, 0.7, f64::NAN, f64::NAN);
        self.f_box_910_0(&s_3_9424, 5, 5, 3, 1, 1, 1.1, f64::NAN, f64::NAN);
        self.f_box_910_0(&s_3_9424, 0, 11, 4, 5, 15, 0.45, 0.8, 0.5);
        self.f_box_910_1(&s_3_9424, 0, 11, 4, 1, 12, 1, 1.3, f64::NAN);
        let _ = L_6307.clone().push(R::new(S13 { s_: JC::new(self.f_rims_913(&s_3_9424)), sl_: JC::new(Arr::<[f64; 2]>::of(vec![[9.0, 5.0]])), hx_: Cell::new(17.0), ey_: Cell::new(13.0) }));
        s_4_9425 = self.f_spr_908_1(54, 20);;
        self.f_hull_911(&s_4_9425, 4, 52, 925, 926, 19);
        x_3_9429 = 28;;
        'l4: while (x_3_9429 < 45) {
            i_2_9426 = (8 + i64f(m::round(((((x_3_9429 - 35).abs() as f64) * 0.28) + (1.4 * self.f_hsh_84_1(((x_3_9429 as f64) * 2.3)))))));;
            self.f_box_910_0(&s_4_9425, x_3_9429, i_2_9426, 1, (11 - i_2_9426), 18, (0.5 + (0.5 * self.f_hsh_84_0(x_3_9429))), 0.4, 0.2);
            x_3_9429 = x_3_9429 + 1;
        }
        x_4_9430 = 27;;
        'l5: while (x_4_9430 < 46) {
            self.f_box_910_0(&s_4_9425, x_4_9430, 11, 1, 6, 7, 0.7, f64::NAN, f64::NAN);
            x_4_9430 = (x_4_9430 + 6);;
        }
        self.f_box_910_1(&s_4_9425, 4, 8, 11, 1, 7, 1, f64::NAN, f64::NAN);
        self.f_box_910_1(&s_4_9425, 7, 5, 7, 2, 13, 1, f64::NAN, f64::NAN);
        self.f_box_910_0(&s_4_9425, 0, 7, 4, 3, 15, 0.5, 0.9, f64::NAN);
        self.f_box_910_0(&s_4_9425, 0, 12, 4, 4, 15, 0.3, 0.7, f64::NAN);
        self.f_box_910_1(&s_4_9425, 0, 7, 4, 1, 12, 1, 1.3, f64::NAN);
        self.f_box_910_1(&s_4_9425, 48, 10, 3, 1, 17, 1, f64::NAN, f64::NAN);
        self.f_dye_912(&s_4_9425, 4, 16, 48, 3, 6, f64::NAN);
        i_3_9427 = 0;;
        'l6: while (i_3_9427 < s_4_9425.m_.r().len()) {
            if (s_4_9425.m_.r().geti(i_3_9427) == 18) {
                s_4_9425.m_.r().seti(i_3_9427, 14);;
            }
            i_3_9427 = i_3_9427 + 1;
        }
        let _ = L_6307.clone().push(R::new(S13 { s_: JC::new(self.f_rims_913(&s_4_9425)), sl_: JC::new(Arr::<[f64; 2]>::of(vec![[17.0, 4.0]])), hx_: Cell::new(17.0), ey_: Cell::new(11.0) }));
        return L_6307.clone();
    }

    fn f_smalls_927(&self) -> R<S14> {
        let mut o_6321: R<S14> = <R<S14>>::u();
        let mut s_6322: R<S16> = <R<S16>>::u();
        let mut x_6323: i64 = 0;
        let mut s_2_9431: R<S16> = <R<S16>>::u();
        let mut s_3_9432: R<S16> = <R<S16>>::u();
        o_6321 = R::new(S14 { y_: JC::new(<R<S16>>::u()), t_: JC::new(<R<S16>>::u()), c_: JC::new(<R<S16>>::u()) });
        s_6322 = self.f_spr_908_1(11, 8);
        self.f_hull_911(&s_6322, 1, 8, 928, 929, 7);
        self.f_box_910_1(&s_6322, 1, 3, 3, 2, 13, 1, f64::NAN, f64::NAN);
        self.f_dye_912(&s_6322, 1, 5, 8, 1, 6, f64::NAN);
        self.f_box_910_0(&s_6322, 9, 3, 2, 3, 15, 0.6, f64::NAN, f64::NAN);
        self.f_box_910_1(&s_6322, 5, 0, 2, 1, 5, 1, f64::NAN, f64::NAN);
        {  let t0 = self.f_rims_913(&s_6322); o_6321.y_.set(t0); };
        s_2_9431 = self.f_spr_908_1(11, 7);;
        self.f_hull_911(&s_2_9431, 1, 8, 930, 931, 11);
        self.f_box_910_1(&s_2_9431, 1, 2, 2, 2, 13, 1, f64::NAN, f64::NAN);
        self.f_dye_912(&s_2_9431, 1, 4, 8, 1, 1, f64::NAN);
        self.f_box_910_0(&s_2_9431, 9, 2, 2, 3, 15, 0.6, f64::NAN, f64::NAN);
        {  let t1 = self.f_rims_913(&s_2_9431); o_6321.t_.set(t1); };
        s_3_9432 = self.f_spr_908_1(64, 12);;
        self.f_hull_911(&s_3_9432, 0, 60, 932, 933, 4);
        x_6323 = 8;
        'l1: while (x_6323 < 58) {
            self.f_box_910_1(&s_3_9432, x_6323, 7, 2, 1, 13, 1, f64::NAN, f64::NAN);
            x_6323 = (x_6323 + 4);;
        }
        {  let t2 = self.f_rims_913(&s_3_9432); o_6321.c_.set(t2); };
        return o_6321.clone();
    }

    fn f_md_870(&self, a_5964: f64, b_5965: f64, mid_5961: &NMap<f64>, V_5959: &Arr<[f64; 3]>) -> f64 {
        let mut key_5966: Sym = Sym(0);
        key_5966 = (if (a_5964 < b_5965) { self.st.cat(self.st.cat(self.st.num(a_5964), Sym(97)), self.st.num(b_5965)) } else { self.st.cat(self.st.cat(self.st.num(b_5965), Sym(97)), self.st.num(a_5964)) });
        if ((mid_5961.get((key_5966.0 as f64))).is_nan()) {
            mid_5961.set((key_5966.0 as f64), (V_5959.len() as f64));;
            let _ = V_5959.push([((V_5959.atf(a_5964)[0] + V_5959.atf(b_5965)[0]) / 2.0), ((V_5959.atf(a_5964)[1] + V_5959.atf(b_5965)[1]) / 2.0), ((V_5959.atf(a_5964)[2] + V_5959.atf(b_5965)[2]) / 2.0)]);
        }
        return mid_5961.get((key_5966.0 as f64));
    }

    fn f_mkRock_869(&self, seed_5956: i64, sq_5957: f64) -> R<S15> {
        let mut t_5958: f64 = f64::NAN;
        let mut V_5959: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut F_5960: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut mid_5961: NMap<f64> = <NMap<f64>>::u();
        let mut G_5962: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        t_5958 = ((1.0 + m::sqrt(5.0)) / 2.0);
        V_5959 = Arr::<[f64; 3]>::of(vec![[-1.0, t_5958, 0.0], [1.0, t_5958, 0.0], [-1.0, (-t_5958), 0.0], [1.0, (-t_5958), 0.0], [0.0, -1.0, t_5958], [0.0, 1.0, t_5958], [0.0, -1.0, (-t_5958)], [0.0, 1.0, (-t_5958)], [t_5958, 0.0, -1.0], [t_5958, 0.0, 1.0], [(-t_5958), 0.0, -1.0], [(-t_5958), 0.0, 1.0]]);
        F_5960 = Arr::<[f64; 3]>::of(vec![[0.0, 11.0, 5.0], [0.0, 5.0, 1.0], [0.0, 1.0, 7.0], [0.0, 7.0, 10.0], [0.0, 10.0, 11.0], [1.0, 5.0, 9.0], [5.0, 11.0, 4.0], [11.0, 10.0, 2.0], [10.0, 7.0, 6.0], [7.0, 1.0, 8.0], [3.0, 9.0, 4.0], [3.0, 4.0, 2.0], [3.0, 2.0, 6.0], [3.0, 6.0, 8.0], [3.0, 8.0, 9.0], [4.0, 9.0, 5.0], [2.0, 4.0, 11.0], [6.0, 2.0, 10.0], [8.0, 6.0, 7.0], [9.0, 8.0, 1.0]]);
        mid_5961 = <NMap<f64>>::of();
        G_5962 = Arr::<[f64; 3]>::of(vec![]);
        F_5960.clone().for_each(|b0_: [f64; 3], b1_: i64| { let mut f_5967: [f64; 3] = b0_;         let mut a_5968: f64 = f64::NAN;
        let mut b_5969: f64 = f64::NAN;
        let mut c_5970: f64 = f64::NAN;
        a_5968 = self.f_md_870(f_5967[0], f_5967[1], &mid_5961, &V_5959);
        b_5969 = self.f_md_870(f_5967[1], f_5967[2], &mid_5961, &V_5959);
        c_5970 = self.f_md_870(f_5967[2], f_5967[0], &mid_5961, &V_5959);
        let _ = { let t0 = G_5962.clone(); t0.push([f_5967[0], a_5968, c_5970]); t0.push([f_5967[1], b_5969, a_5968]); t0.push([f_5967[2], c_5970, b_5969]); t0.push([a_5968, b_5969, c_5970]); t0.len() };
 });
        V_5959 = V_5959.clone().map(|b0_: [f64; 3], b1_: i64| -> [f64; 3] { let mut v_5971: [f64; 3] = b0_; let mut i_5972: i64 = b1_;         let mut l_5973: f64 = f64::NAN;
        let mut r_5974: f64 = f64::NAN;
        l_5973 = m::sqrt((((v_5971[0] * v_5971[0]) + (v_5971[1] * v_5971[1])) + (v_5971[2] * v_5971[2])));
        r_5974 = ((0.78 + (0.3 * self.f_hsh_84_1(((seed_5956 as f64) + ((i_5972 as f64) * 3.7))))) / l_5973);
        return [((v_5971[0] * r_5974) * 1.12), ((v_5971[1] * r_5974) * sq_5957), (v_5971[2] * r_5974)];
 });;
        return R::new(S15 { v_: JC::new(V_5959.clone()), f_: JC::new(G_5962.clone()), c_: JC::new(G_5962.clone().map(|b0_: [f64; 3], b1_: i64| -> f64 { let mut g_5975: [f64; 3] = b0_; let mut i_5976: i64 = b1_;         return ((if (self.f_hsh_84_1(((seed_5956 as f64) + ((i_5976 as f64) * 5.3))) > 0.8) { 1 } else { 0 }) as f64);
 })) });
    }

    fn f_put_909_2(&self, s_6254: &R<S16>, x_6255: i64, y_6256: i64, m_6257: f64, a_6258: f64, b_6259: f64, n_6260: f64) {
        let mut i_6261: f64 = f64::NAN;
        if ((((x_6255 < 0) || (y_6256 < 0)) || ((x_6255 as f64) >= s_6254.w_.get())) || ((y_6256 as f64) >= s_6254.h_.get())) {
            return;
        }
        i_6261 = (((y_6256 as f64) * s_6254.w_.get()) + (x_6255 as f64));
        s_6254.m_.r().setf(i_6261, m_6257);;
        s_6254.a_.r().setf(i_6261, a_6258);;
        s_6254.b_.r().setf(i_6261, (if b_6259.is_nan() { (a_6258 * 0.6) } else { b_6259 }));;
        s_6254.n_.r().setf(i_6261, (if n_6260.is_nan() { 0.4 } else { n_6260 }));;
    }

    fn f_box_910_2(&self, s_6262: &R<S16>, x_6263: i64, y_6264: i64, w_6265: i64, h_6266: i64, m_6267: f64, a_6268: f64, b_6269: f64, n_6270: f64) {
        let mut j_6271: i64 = 0;
        let mut i_6272: i64 = 0;
        j_6271 = 0;
        'l1: while (j_6271 < h_6266) {
            i_6272 = 0;
            'l2: while (i_6272 < w_6265) {
                self.f_put_909_2(&s_6262, (x_6263 + i_6272), (y_6264 + j_6271), m_6267, a_6268, b_6269, n_6270);
                i_6272 = i_6272 + 1;
            }
            j_6271 = j_6271 + 1;
        }
    }

    fn f_put_909_3(&self, s_6254: &R<S16>, x_6255: i64, y_6256: i64, m_6257: f64, a_6258: i64, b_6259: f64, n_6260: f64) {
        let mut i_6261: f64 = f64::NAN;
        if ((((x_6255 < 0) || (y_6256 < 0)) || ((x_6255 as f64) >= s_6254.w_.get())) || ((y_6256 as f64) >= s_6254.h_.get())) {
            return;
        }
        i_6261 = (((y_6256 as f64) * s_6254.w_.get()) + (x_6255 as f64));
        s_6254.m_.r().setf(i_6261, m_6257);;
        s_6254.a_.r().setif(i_6261, a_6258);;
        s_6254.b_.r().setf(i_6261, (if b_6259.is_nan() { ((a_6258 as f64) * 0.6) } else { b_6259 }));;
        s_6254.n_.r().setf(i_6261, (if n_6260.is_nan() { 0.4 } else { n_6260 }));;
    }

    fn f_box_910_3(&self, s_6262: &R<S16>, x_6263: i64, y_6264: i64, w_6265: i64, h_6266: i64, m_6267: f64, a_6268: i64, b_6269: f64, n_6270: f64) {
        let mut j_6271: i64 = 0;
        let mut i_6272: i64 = 0;
        j_6271 = 0;
        'l1: while (j_6271 < h_6266) {
            i_6272 = 0;
            'l2: while (i_6272 < w_6265) {
                self.f_put_909_3(&s_6262, (x_6263 + i_6272), (y_6264 + j_6271), m_6267, a_6268, b_6269, n_6270);
                i_6272 = i_6272 + 1;
            }
            j_6271 = j_6271 + 1;
        }
    }

    fn f_mkBox_914(&self, m_6298: f64) -> R<S16> {
        let mut s_6299: R<S16> = <R<S16>>::u();
        let mut x_6300: i64 = 0;
        s_6299 = self.f_spr_908_1(9, 7);
        self.f_box_910_2(&s_6299, 0, 0, 9, 7, m_6298, 0.72, 0.4, 0.5);
        self.f_box_910_2(&s_6299, 0, 0, 9, 1, m_6298, 1.25, 1.4, 0.7);
        x_6300 = 1;;
        'l1: while (x_6300 < 9) {
            self.f_box_910_2(&s_6299, x_6300, 2, 1, 4, m_6298, 0.38, 0.18, 0.3);
            x_6300 = (x_6300 + 2);;
        }
        self.f_box_910_2(&s_6299, 0, 6, 9, 1, m_6298, 0.15, 0.08, 0.5);
        self.f_box_910_3(&s_6299, 0, 1, 1, 5, m_6298, 1, 1.35, 0.6);
        self.f_box_910_0(&s_6299, 3, 2, 3, 2, 1, 0.9, 0.6, 0.7);
        return s_6299.clone();
    }

    fn f_out_936(&self, x_6362: f64, y_6363: f64, s_6364: f64) -> f64 {
        let mut X_6365: f64 = f64::NAN;
        let mut Y_6366: f64 = f64::NAN;
        X_6365 = ((((x_6362 - 50.0) / s_6364) + 50.0) - 57.0);
        Y_6366 = ((((y_6363 - 29.0) / s_6364) + 29.0) - 31.0);
        return (m::pow((m::abs(X_6365) / 51.0), 2.7) + m::pow((m::abs(Y_6366) / 28.5), 2.7));
    }

    fn f_put_909_4(&self, s_6254: &R<S12>, x_6255: i64, y_6256: i64, m_6257: i64, a_6258: f64, b_6259: f64, n_6260: f64) {
        let mut i_6261: f64 = f64::NAN;
        if ((((x_6255 < 0) || (y_6256 < 0)) || ((x_6255 as f64) >= s_6254.w_.get())) || ((y_6256 as f64) >= s_6254.h_.get())) {
            return;
        }
        i_6261 = (((y_6256 as f64) * s_6254.w_.get()) + (x_6255 as f64));
        s_6254.m_.r().setif(i_6261, m_6257);;
        s_6254.a_.r().setf(i_6261, a_6258);;
        s_6254.b_.r().setf(i_6261, (if b_6259.is_nan() { (a_6258 * 0.6) } else { b_6259 }));;
        s_6254.n_.r().setf(i_6261, (if n_6260.is_nan() { 0.4 } else { n_6260 }));;
    }

    fn f_box_910_4(&self, s_6262: &R<S12>, x_6263: i64, y_6264: i64, w_6265: i64, h_6266: i64, m_6267: i64, a_6268: f64, b_6269: f64, n_6270: f64) {
        let mut j_6271: i64 = 0;
        let mut i_6272: i64 = 0;
        j_6271 = 0;
        'l1: while (j_6271 < h_6266) {
            i_6272 = 0;
            'l2: while (i_6272 < w_6265) {
                self.f_put_909_4(&s_6262, (x_6263 + i_6272), (y_6264 + j_6271), m_6267, a_6268, b_6269, n_6270);
                i_6272 = i_6272 + 1;
            }
            j_6271 = j_6271 + 1;
        }
    }

    fn f_R_937(&self, x_6367: i64, y_6368: i64, w_6369: i64, h_6370: i64, m_6371: i64, a_6372: f64, b_6373: f64, n_6374: f64, F_6342: &R<S12>) {
        self.f_box_910_4(&F_6342, x_6367, y_6368, w_6369, h_6370, m_6371, a_6372, b_6373, n_6374);
    }

    fn f_put_909_5(&self, s_6254: &R<S12>, x_6255: f64, y_6256: f64, m_6257: i64, a_6258: f64, b_6259: f64, n_6260: f64) {
        let mut i_6261: f64 = f64::NAN;
        if ((((x_6255 < 0.0) || (y_6256 < 0.0)) || (x_6255 >= s_6254.w_.get())) || (y_6256 >= s_6254.h_.get())) {
            return;
        }
        i_6261 = ((y_6256 * s_6254.w_.get()) + x_6255);
        s_6254.m_.r().setif(i_6261, m_6257);;
        s_6254.a_.r().setf(i_6261, a_6258);;
        s_6254.b_.r().setf(i_6261, (if b_6259.is_nan() { (a_6258 * 0.6) } else { b_6259 }));;
        s_6254.n_.r().setf(i_6261, (if n_6260.is_nan() { 0.4 } else { n_6260 }));;
    }

    fn f_smooth01_150(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_anon_939(&self, S_6330: &R<S4>) {
        {  let t0 = S_6330.pn_.r().conv::<f32>(); S_6330.pn_.set(t0); };
    }

    fn f_anon_940(&self, S_6330: &R<S4>) {
        {  let t0 = S_6330.pu_.r().conv::<f32>(); S_6330.pu_.set(t0); };
    }

    fn f_anon_941(&self, S_6330: &R<S4>) {
        {  let t0 = S_6330.pv_.r().conv::<f32>(); S_6330.pv_.set(t0); };
    }

    fn f_anon_942(&self, S_6330: &R<S4>) {
        {  let t0 = S_6330.pc_.r().conv::<f32>(); S_6330.pc_.set(t0); };
    }

    fn f_anon_943(&self, S_6330: &R<S4>) {
        {  let t0 = S_6330.pq_.r().conv::<f32>(); S_6330.pq_.set(t0); };
    }

    fn f_anon_944(&self, S_6330: &R<S4>) {
        {  let t0 = S_6330.pa_.r().conv::<f32>(); S_6330.pa_.set(t0); };
    }

    fn f_anon_945(&self, S_6330: &R<S4>) {
        {  let t0 = S_6330.cy_.r().conv::<f32>(); S_6330.cy_.set(t0); };
    }

    fn f_build_934(&self, S_6330: &R<S4>) {
        let mut x_6331: i64 = 0;
        let mut y_6332: i64 = 0;
        let mut i_6333: f64 = f64::NAN;
        let mut j_6334: i64 = 0;
        let mut d_6335: f64 = f64::NAN;
        let mut s_6336: f64 = f64::NAN;
        let mut lo_6337: f64 = f64::NAN;
        let mut hi_6338: f64 = f64::NAN;
        let mut q_6339: f64 = f64::NAN;
        let mut c_6340: f64 = f64::NAN;
        let mut sn_6341: f64 = f64::NAN;
        let mut F_6342: R<S12> = <R<S12>>::u();
        let mut n_6343: i64 = 0;
        let mut up_6345: f64 = f64::NAN;
        let mut du_6346: f64 = f64::NAN;
        let mut ni_6347: f64 = f64::NAN;
        let mut ct_6349: f64 = f64::NAN;
        let mut st_6350: f64 = f64::NAN;
        let mut cT_6351: f64 = f64::NAN;
        let mut sT_6352: f64 = f64::NAN;
        let mut X_6353: f64 = f64::NAN;
        let mut Y_6354: f64 = f64::NAN;
        let mut Z_6355: f64 = f64::NAN;
        let mut e_6356: f64 = f64::NAN;
        let mut a_6357: f64 = f64::NAN;
        let mut xx_6358: f64 = f64::NAN;
        let mut yy_6359: f64 = f64::NAN;
        let mut zz_6360: f64 = f64::NAN;
        let mut y_2_9433: i64 = 0;
        let mut y_3_9434: i64 = 0;
        let mut y_4_9435: i64 = 0;
        let mut y_5_9436: i64 = 0;
        let mut y_6_9437: f64 = f64::NAN;
        let mut y_7_9438: i64 = 0;
        let mut y_8_9439: i64 = 0;
        let mut y_9_9440: i64 = 0;
        let mut x_3_9442: i64 = 0;
        let mut x_4_9443: i64 = 0;
        let mut x_5_9444: i64 = 0;
        let mut x_6_9445: i64 = 0;
        let mut x_7_9446: f64 = f64::NAN;
        let mut x_8_9447: f64 = f64::NAN;
        let mut x_9_9448: i64 = 0;
        let mut x_10_9449: i64 = 0;
        let mut x_11_9450: i64 = 0;
        let mut lo_3_9452: f64 = f64::NAN;
        let mut hi_3_9454: f64 = f64::NAN;
        let mut j_2_9455: f64 = f64::NAN;
        let mut j_4_9457: i64 = 0;
        let mut s_3_9459: f64 = f64::NAN;
        let mut d_3_9461: f64 = f64::NAN;
        let mut d_4_9462: f64 = f64::NAN;
        let mut d_5_9463: f64 = f64::NAN;
        let mut d_6_9464: f64 = f64::NAN;
        let mut c_3_9466: f64 = f64::NAN;
        let mut q_3_9469: f64 = f64::NAN;
        let mut q_4_9470: f64 = f64::NAN;
        let mut q_5_9471: f64 = f64::NAN;
        let mut q_6_9472: f64 = f64::NAN;
        let mut i_3_9474: i64 = 0;
        let mut i_4_9475: i64 = 0;
        let mut X_2_9479: f64 = f64::NAN;
        let mut X_4_9481: i64 = 0;
        let mut Y_2_9482: f64 = f64::NAN;
        let mut Y_4_9484: i64 = 0;
        let mut a_2_9490: f64 = f64::NAN;
        let mut a_4_9492: f64 = f64::NAN;
        let mut a_5_9493: f64 = f64::NAN;
        F_6342 = {  let t0 = self.f_spr_908_0(128, 64); S_6330.st_.set(t0.clone()); t0 };
        n_6343 = (128 * 64);
        {  let t1 = self.f_calm_915(&self.f_tile_617(77, 5, 5), 2); S_6330.pl_.set(t1); };
        {  let t2 = self.f_calm_915(&self.f_tile_617(58, 6, 8), 3); S_6330.cn_.set(t2); };
        {  let t3 = self.f_tile_617(23, 2, 7); S_6330.oc_.set(t3); };
        {  let t4 = self.f_tile_617(91, 12, 13); S_6330.fi_.set(t4); };
        {  let t5 = self.f_mkStars_623(70, 62, 33); S_6330.star_.set(t5); };
        {  let t6 = self.f_ships_916(); S_6330.sh_.set(t6); };
        {  let t7 = self.f_smalls_927(); S_6330.sm_.set(t7); };
        {  let t8 = self.f_mkRock_869(12, 0.9); S_6330.rk_.set(t8); };
        S_6330.bs_.set(<NMap<R<S16>>>::of());;
        Arr::of([5.0, 7.0, 8.0, 9.0, 10.0, 11.0, 14.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut m_6361: f64 = b0_;         { let t9 = S_6330.bs_.get(); let t10 = m_6361; let t11 = self.f_mkBox_914(m_6361); t9.set(t10, t11); };
 });
        S_6330.open_.set(Ta::<u8>::new((n_6343 as f64)));;
        y_6332 = 0;;
        'l1: while (y_6332 < 64) {
            x_6331 = 0;;
            'l2: while (x_6331 < 128) {
                'c2: {
                    if (self.f_out_936((x_6331 as f64), (y_6332 as f64), 1.0) < 1.0) {
                        S_6330.open_.r().seti(((y_6332 * 128) + x_6331), 1);;
                        break 'c2;
                    }
                    lo_6337 = 1.0;;
                    hi_6338 = 3.0;;
                    j_6334 = 0;;
                    'l3: while (j_6334 < 14) {
                        s_6336 = ((lo_6337 + hi_6338) / 2.0);;
                        if (self.f_out_936((x_6331 as f64), (y_6332 as f64), s_6336) > 1.0) {
                            lo_6337 = s_6336;;
                        } else {
                            hi_6338 = s_6336;;
                        }
                        j_6334 = j_6334 + 1;
                    }
                    d_6335 = (m::log(lo_6337) * 4.6);;
                    c_6340 = m::atan2((((y_6332 - 31) as f64) / 28.0), (((x_6331 - 57) as f64) / 50.0));;
                    sn_6341 = m::sin(c_6340);;
                    q_6339 = ((d_6335 - 0.42) / 0.95);;
                    i_6333 = (q_6339 - (i64f(m::floor(q_6339)) as f64));;
                    up_6345 = (0.58 + (0.34 * sn_6341));
                    du_6346 = (0.16 + (0.62 * self.f_clamp_2_0(((m::cos(c_6340) * 1.2) + (0.2 * sn_6341)), 0, 1)));
                    ni_6347 = (0.34 + (0.16 * sn_6341));
                    if (d_6335 < 0.42) {
                        self.f_put_909_4(&F_6342, x_6331, y_6332, (if (d_6335 < 0.14) { 1 } else { 5 }), (up_6345 + 0.3), (du_6346 + 0.6), 0.75);
                    } else {
                        if (i_6333 < 0.46) {
                            self.f_put_909_4(&F_6342, x_6331, y_6332, 2, (up_6345 + (if (i_6333 < 0.14) { 0.35 } else { 0.1 })), (du_6346 + (if (i_6333 < 0.14) { 0.5 } else { 0.1 })), (ni_6347 + (if (i_6333 < 0.14) { 0.35 } else { 0.15 })));
                        } else {
                            self.f_put_909_4(&F_6342, x_6331, y_6332, (if (i_6333 < 0.56) { 6 } else { 3 }), (up_6345 - (if (i_6333 < 0.56) { 0.1 } else { 0.22 })), (du_6346 - 0.08), (ni_6347 - 0.08));
                        }
                    }
                    j_2_9455 = ((c_6340 * 9.0) / 3.141592653589793);;
                    if (((d_6335 > 0.42) && (i_6333 >= 0.56)) && (m::abs((j_2_9455 - (i64f(m::round(j_2_9455)) as f64))) < 0.09)) {
                        self.f_put_909_4(&F_6342, x_6331, y_6332, 4, (up_6345 - 0.2), (du_6346 - 0.1), (ni_6347 - 0.1));
                    }
                }
                x_6331 = x_6331 + 1;
            }
            y_6332 = y_6332 + 1;
        }
        self.f_R_937(52, 46, 58, 1, 1, 1.2, 1.4, 0.8, &F_6342);
        self.f_R_937(52, 47, 58, 2, 12, 0.7, 0.5, 0.5, &F_6342);
        self.f_R_937(52, 49, 58, 1, 5, 0.8, 0.6, 0.6, &F_6342);
        self.f_R_937(53, 50, 57, 1, 6, 0.4, 0.2, 0.3, &F_6342);
        x_3_9442 = 60;;
        'l4: while (x_3_9442 < 108) {
            self.f_R_937(x_3_9442, 51, 3, 1, 4, 0.6, 0.4, 0.5, &F_6342);
            self.f_R_937((x_3_9442 + 1), 52, 1, 1, 4, 0.5, 0.4, 0.4, &F_6342);
            x_3_9442 = (x_3_9442 + 12);;
        }
        self.f_R_937(50, 45, 3, 6, 7, 0.9, 1.35, 0.7, &F_6342);
        self.f_R_937(50, 45, 3, 1, 7, 1.3, 1.6, 0.9, &F_6342);
        x_4_9443 = 60;;
        'l5: while (x_4_9443 < 108) {
            self.f_R_937(x_4_9443, 53, 3, 1, 17, 1.0, f64::NAN, f64::NAN, &F_6342);
            x_4_9443 = (x_4_9443 + 12);;
        }
        self.f_R_937(53, 39, 1, 7, 12, 0.8, 1.3, 0.5, &F_6342);
        self.f_R_937(52, 37, 3, 2, 17, 1.0, f64::NAN, f64::NAN, &F_6342);
        x_5_9444 = 107;;
        'l6: while (x_5_9444 < 128) {
            d_3_9461 = (((x_5_9444 - 107) as f64) / 21.0);;
            q_3_9469 = (if (d_3_9461 < 0.12) { 1.05 } else { (if (d_3_9461 < 0.4) { 0.9 } else { (if (d_3_9461 < 0.7) { 0.66 } else { 0.4 }) }) });;
            y_2_9433 = 10;;
            'l7: while (y_2_9433 < 64) {
                self.f_put_909_4(&F_6342, x_5_9444, y_2_9433, 1, q_3_9469, (if (d_3_9461 < 0.08) { 1.6 } else { (if (d_3_9461 < 0.25) { 1.1 } else { (if (d_3_9461 < 0.5) { 0.55 } else { 0.18 }) }) }), (if (d_3_9461 < 0.3) { 0.62 } else { 0.4 }));
                y_2_9433 = y_2_9433 + 1;
            }
            x_5_9444 = x_5_9444 + 1;
        }
        self.f_R_937(105, 9, 23, 1, 1, 1.3, 1.5, 0.8, &F_6342);
        self.f_R_937(105, 10, 23, 2, 5, 0.9, 0.7, 0.6, &F_6342);
        self.f_R_937(107, 12, 21, 1, 4, 0.4, 0.2, 0.3, &F_6342);
        self.f_R_937(107, 32, 21, 1, 4, 0.5, 0.3, 0.3, &F_6342);
        self.f_R_937(107, 33, 21, 1, 5, 0.9, 0.8, 0.6, &F_6342);
        self.f_R_937(107, 55, 21, 1, 4, 0.5, 0.3, 0.3, &F_6342);
        self.f_R_937(118, 14, 8, 41, 3, 0.3, 0.2, 0.2, &F_6342);
        y_3_9434 = 17;;
        'l8: while (y_3_9434 < 55) {
            self.f_R_937(118, y_3_9434, 8, 1, 4, 0.4, 0.2, 0.25, &F_6342);
            y_3_9434 = (y_3_9434 + 5);;
        }
        self.f_R_937(117, 13, 1, 43, 12, 0.9, 0.7, 0.6, &F_6342);
        self.f_R_937(126, 13, 1, 43, 12, 0.5, 0.3, 0.4, &F_6342);
        self.f_R_937(106, 37, 9, 10, 5, 0.95, 1.0, 0.7, &F_6342);
        self.f_R_937(107, 38, 8, 8, 6, 0.1, 0.05, 0.15, &F_6342);
        self.f_R_937(106, 36, 10, 1, 1, 1.2, 1.4, 0.7, &F_6342);
        self.f_R_937(109, 50, 5, 3, 13, 1.0, f64::NAN, f64::NAN, &F_6342);
        self.f_R_937(109, 58, 5, 2, 13, 1.0, f64::NAN, f64::NAN, &F_6342);
        self.f_R_937(109, 28, 5, 2, 13, 1.0, f64::NAN, f64::NAN, &F_6342);
        y_4_9435 = 14;;
        'l9: while (y_4_9435 < 29) {
            x_6_9445 = 106;;
            'l10: while (x_6_9445 < 118) {
                if ((((x_6_9445 - 112) * (x_6_9445 - 112)) + ((y_4_9435 - 21) * (y_4_9435 - 21))) < 34) {
                    self.f_put_909_4(&F_6342, x_6_9445, y_4_9435, 4, 0.5, 0.4, 0.4);
                }
                x_6_9445 = x_6_9445 + 1;
            }
            y_4_9435 = y_4_9435 + 1;
        }
        (Arr::<[f64; 3]>::of(vec![[86.0, 56.0, 10.0], [96.0, 56.0, 7.0], [91.0, 49.0, 8.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut p_6375: [f64; 3] = b0_; let mut k_6376: i64 = b1_;         let mut b_6377: R<S16> = <R<S16>>::u();
        let mut x_6378: i64 = 0;
        let mut y_6379: i64 = 0;
        if (k_6376 > 1) {
            return;
        }
        b_6377 = S_6330.bs_.r().get(p_6375[2]);
        y_6379 = 0;;
        'l11: while (y_6379 < 7) {
            x_6378 = 0;;
            'l12: while (x_6378 < 9) {
                self.f_put_909_5(&F_6342, (p_6375[0] + (x_6378 as f64)), (p_6375[1] + (y_6379 as f64)), (if (p_6375[2] == 7.0) { b_6377.m_.r().geti(((y_6379 * 9) + x_6378)) } else { b_6377.m_.r().geti(((y_6379 * 9) + x_6378)) }), b_6377.a_.r().get(((y_6379 * 9) + x_6378)), (b_6377.b_.r().get(((y_6379 * 9) + x_6378)) * 0.8), b_6377.n_.r().get(((y_6379 * 9) + x_6378)));
                x_6378 = x_6378 + 1;
            }
            y_6379 = y_6379 + 1;
        }
 });
        S_6330.si_.set(Arr::<f64>::of(vec![]));;
        S_6330.sd_.set(Arr::<f64>::of(vec![]));;
        S_6330.top_.set(Arr::<f64>::of(vec![]));;
        S_6330.und_.set(Arr::<f64>::of(vec![]));;
        i_3_9474 = 0;;
        'l13: while (i_3_9474 < n_6343) {
            if (F_6342.m_.r().geti(i_3_9474) != 0) {
                x_7_9446 = ((i_3_9474 % 128) as f64);;
                y_5_9436 = (i32f(((i_3_9474 as f64) / 128.0)) | i32i(0));;
                let _ = S_6330.si_.r().push((i_3_9474 as f64));
                d_4_9462 = m::sqrt((((x_7_9446 - 46.0) * (x_7_9446 - 46.0)) + ((((y_5_9436 - 37) * (y_5_9436 - 37)) as f64) * 1.5)));;
                let _ = S_6330.sd_.r().push((m::max(0.0, (1.0 - (d_4_9462 / 78.0))) * (if (S_6330.open_.r().geti(i_3_9474) != 0) { 1.0 } else { 0.8 })));
                if (((((y_5_9436 > 8) && (x_7_9446 < 126.0)) && (F_6342.m_.r().geti(i_3_9474) != 6)) && (F_6342.m_.r().geti(i_3_9474) != 13)) && ((((!(F_6342.m_.r().geti((i_3_9474 - 128)) != 0) || (((y_5_9436 == 46) && (x_7_9446 < 106.0)) && (x_7_9446 > 53.0))) || (((y_5_9436 == 36) && (x_7_9446 > 105.0)) && (x_7_9446 < 116.0))) || ((y_5_9436 == 9) && (x_7_9446 > 104.0))) || (((y_5_9436 == 56) && (x_7_9446 > 85.0)) && (x_7_9446 < 105.0)))) {
                    let _ = S_6330.top_.r().push((i_3_9474 as f64));
                }
                if ((((((y_5_9436 < (64 - 1)) && !(F_6342.m_.r().geti((i_3_9474 + 128)) != 0)) && (x_7_9446 > 6.0)) && (x_7_9446 < 107.0)) && (F_6342.m_.r().geti(i_3_9474) != 17)) && ((y_5_9436 < 16) || (y_5_9436 == 50))) {
                    let _ = S_6330.und_.r().push((i_3_9474 as f64));
                }
            }
            i_3_9474 = i_3_9474 + 1;
        }
        {  let t12 = S_6330.si_.r().conv::<i32>(); S_6330.si_.set(t12); };
        {  let t13 = S_6330.sd_.r().conv::<f32>(); S_6330.sd_.set(t13); };
        S_6330.la_.set(Arr::<[f64; 3]>::of(vec![]));;
        i_4_9475 = 0;;
        'l14: while (i_4_9475 < 26) {
            c_3_9466 = (3.141592653589793 * (0.62 + ((i_4_9475 as f64) * 0.0705)));;
            lo_3_9452 = 0.0;;
            hi_3_9454 = 90.0;;
            j_4_9457 = 0;;
            'l15: while (j_4_9457 < 16) {
                s_3_9459 = ((lo_3_9452 + hi_3_9454) / 2.0);;
                x_8_9447 = (57.0 + (m::cos(c_3_9466) * s_3_9459));;
                y_6_9437 = (31.0 + (m::sin(c_3_9466) * s_3_9459));;
                if (self.f_out_936(x_8_9447, y_6_9437, 1.0) < 1.04) {
                    lo_3_9452 = s_3_9459;;
                } else {
                    hi_3_9454 = s_3_9459;;
                }
                j_4_9457 = j_4_9457 + 1;
            }
            x_9_9448 = i64f(m::round((57.0 + (m::cos(c_3_9466) * lo_3_9452))));;
            y_7_9438 = i64f(m::round((31.0 + (m::sin(c_3_9466) * lo_3_9452))));;
            if ((((x_9_9448 >= 0) && (y_7_9438 >= 0)) && (x_9_9448 < 105)) && (y_7_9438 < 64)) {
                let _ = S_6330.la_.r().push([(x_9_9448 as f64), (y_7_9438 as f64), (i_4_9475 as f64)]);
            }
            i_4_9475 = i_4_9475 + 1;
        }
        S_6330.pi_.set(Arr::<f64>::of(vec![]));;
        S_6330.pn_.set(Arr::<f64>::of(vec![]));;
        S_6330.pu_.set(Arr::<f64>::of(vec![]));;
        S_6330.pv_.set(Arr::<f64>::of(vec![]));;
        S_6330.rm_.set(Arr::<[f64; 4]>::of(vec![]));;
        S_6330.pc_.set(Arr::<f64>::of(vec![]));;
        S_6330.pq_.set(Arr::<f64>::of(vec![]));;
        S_6330.at_.set(Arr::<[f64; 4]>::of(vec![]));;
        S_6330.pa_.set(Arr::<f64>::of(vec![]));;
        S_6330.cy_.set(Arr::<f64>::of(vec![]));;
        S_6330.sp_.set(Arr::<f64>::of(vec![]));;
        ct_6349 = m::cos(0.24);
        st_6350 = m::sin(0.24);
        cT_6351 = m::cos(0.34);
        sT_6352 = m::sin(0.34);
        y_8_9439 = 0;;
        'l16: while (y_8_9439 < 64) {
            x_10_9449 = 0;;
            'l17: while (x_10_9449 < 86) {
                X_6353 = (((x_10_9449 - 35) as f64) / 24.0);;
                Y_6354 = (((y_8_9439 - 35) as f64) / 24.0);;
                d_5_9463 = m::sqrt(((X_6353 * X_6353) + (Y_6354 * Y_6354)));;
                if (d_5_9463 < (1.0 + (0.5 / 24.0))) {
                    e_6356 = m::min(0.999, d_5_9463);;
                    Z_6355 = m::sqrt((1.0 - (e_6356 * e_6356)));;
                    xx_6358 = ((X_6353 * ct_6349) + (Y_6354 * st_6350));
                    yy_6359 = (-(((((X_6353 * st_6350) * cT_6351) - ((Y_6354 * ct_6349) * cT_6351)) - (Z_6355 * sT_6352))));
                    zz_6360 = ((((X_6353 * st_6350) * sT_6352) - ((Y_6354 * ct_6349) * sT_6352)) + (Z_6355 * cT_6351));
                    let _ = S_6330.pi_.r().push((((y_8_9439 * 128) + x_10_9449) as f64));
                    let _ = { let t14 = S_6330.pn_.get(); t14.push(X_6353); t14.push(Y_6354); t14.push(Z_6355); t14.len() };
                    let _ = S_6330.pu_.r().push((((m::atan2(xx_6358, zz_6360) / 6.283185307179586) * 256.0) + 256.0));
                    let _ = S_6330.pv_.get().push((((m::asin(self.f_clamp_2_0(yy_6359, (-1), 1)) / 3.141592653589793) * 60.0) + 32.0));
                    let _ = S_6330.pc_.get().push(self.f_clamp_2_0((((1.0 - d_5_9463) * 24.0) + 0.5), 0, 1));
                    let _ = S_6330.pq_.get().push(self.f_clamp_2_0((((1.0 - (yy_6359 * yy_6359)) * 2.2) - 0.25), 0, 1));
                    a_6357 = (m::asin(self.f_clamp_2_0((-yy_6359), (-1), 1)) - 0.74);;
                    q_4_9470 = m::atan2(xx_6358, zz_6360);;
                    let _ = S_6330.pa_.get().push((((if (a_6357 < 0.0) { m::exp((((-a_6357) * a_6357) / 0.005)) } else { m::max(m::exp((((-a_6357) * a_6357) / 0.007)), (0.55 * m::exp(((-a_6357) / 0.13)))) }) * self.f_smooth01_150(q_4_9470, (-1.5), (-0.7))) * (1.0 - self.f_smooth01_150(q_4_9470, 0.7, 1.4))));
                    X_2_9479 = (((x_10_9449 as f64) - 35.5) / 9.5);;
                    Y_2_9482 = (((y_8_9439 as f64) - 35.5) / 8.2);;
                    q_5_9471 = m::sqrt(((X_2_9479 * X_2_9479) + (Y_2_9482 * Y_2_9482)));;
                    a_2_9490 = m::atan2(Y_2_9482, X_2_9479);;
                    let _ = { let t15 = S_6330.cy_.get(); t15.push(q_5_9471); t15.push(a_2_9490); t15.len() };
                } else {
                    if (d_5_9463 < 1.28) {
                        let _ = S_6330.at_.r().push([(((y_8_9439 * 128) + x_10_9449) as f64), ((d_5_9463 - 1.0) * 24.0), (X_6353 / d_5_9463), (Y_6354 / d_5_9463)]);
                    }
                }
                a_4_9492 = (1.0 - (m::abs((((d_5_9463 - 1.0) * 24.0) + 0.1)) / 1.05));;
                if (a_4_9492 > 0.0) {
                    let _ = S_6330.rm_.r().push([(((y_8_9439 * 128) + x_10_9449) as f64), m::min(1.0, (a_4_9492 * 1.5)), ((((x_10_9449 - 35) as f64) / 24.0) / d_5_9463), ((((y_8_9439 - 35) as f64) / 24.0) / d_5_9463)]);
                }
                x_10_9449 = x_10_9449 + 1;
            }
            y_8_9439 = y_8_9439 + 1;
        }
        self.f_anon_939(&S_6330); self.f_anon_940(&S_6330); self.f_anon_941(&S_6330); self.f_anon_942(&S_6330); self.f_anon_943(&S_6330); self.f_anon_944(&S_6330); self.f_anon_945(&S_6330);
        {  let t16 = S_6330.pi_.r().conv::<i32>(); S_6330.pi_.set(t16); };
        S_6330.ry_.set(Ta::<f32>::new((n_6343 as f64)));;
        y_9_9440 = 0;;
        'l18: while (y_9_9440 < 64) {
            x_11_9450 = 0;;
            'l19: while (x_11_9450 < 128) {
                X_4_9481 = (x_11_9450 - 54);;
                Y_4_9484 = (y_9_9440 - 20);;
                d_6_9464 = m::sqrt((((X_4_9481 * X_4_9481) + (Y_4_9484 * Y_4_9484)) as f64));;
                a_5_9493 = m::atan2((Y_4_9484 as f64), (X_4_9481 as f64));;
                q_6_9472 = (0.5 + (0.5 * m::sin(((a_5_9493 * 9.0) + (1.1 * m::sin(((a_5_9493 * 4.0) + 1.0)))))));;
                { let t17 = S_6330.ry_.get(); let t18 = ((y_9_9440 * 128) + x_11_9450); let t19 = ((((((if (X_4_9481 > 0) { 1.0 } else { m::max(0.0, (1.0 + ((X_4_9481 as f64) / 9.0))) }) * self.f_smooth01_150(q_6_9472, 0.35, 0.8)) * self.f_smooth01_150(d_6_9464, 5.0, 16.0)) * m::max(0.0, (1.0 - (d_6_9464 / 95.0)))) * (if (a_5_9493 > (-0.9)) { 1.0 } else { 0.35 })) * (if ((x_11_9450 > 98) && (y_9_9440 < 10)) { 0.5 } else { 1.0 })); t17.set(t18, t19); };
                x_11_9450 = x_11_9450 + 1;
            }
            y_9_9440 = y_9_9440 + 1;
        }
    }

    fn f_rgb3_904(&self) -> Arr<f64> {
        return Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
    }

    fn f_spr_908_2(&self, w_6252: f64, h_6253: f64) -> R<S16> {
        return R::new(S16 { w_: Cell::new(w_6252), h_: Cell::new(h_6253), m_: JC::new(Ta::<u8>::new((w_6252 * h_6253))), a_: JC::new(Ta::<f32>::new((w_6252 * h_6253))), b_: JC::new(Ta::<f32>::new((w_6252 * h_6253))), n_: JC::new(Ta::<f32>::new((w_6252 * h_6253))) });
    }

    fn f_stamp_964_0(&self, S_6700: &R<S4>, o_6701: &R<S17>, i_6702: i64) {
        let mut q_6703: R<S13> = <R<S13>>::u();
        let mut e_6704: [f64; 2] = <[f64; 2]>::u();
        let mut b_6705: R<S16> = <R<S16>>::u();
        let mut s_6706: R<S16> = <R<S16>>::u();
        let mut x_6707: i64 = 0;
        let mut y_6708: i64 = 0;
        let mut p_6709: f64 = f64::NAN;
        let mut r_6710: i64 = 0;
        q_6703 = S_6700.sh_.r().getf(o_6701.k_.get());
        e_6704 = q_6703.sl_.r().get(i_6702);
        b_6705 = S_6700.bs_.r().get(self.g_BOX_6159.atf(o_6701.k_.get()).get(i_6702));
        s_6706 = o_6701.s_.get();
        y_6708 = 0;;
        'l1: while (y_6708 < 7) {
            x_6707 = 0;;
            'l2: while (x_6707 < 9) {
                p_6709 = ((((e_6704[1] + (y_6708 as f64)) * s_6706.w_.get()) + e_6704[0]) + (x_6707 as f64));;
                r_6710 = ((y_6708 * 9) + x_6707);;
                if tr(o_6701.full_.r().get(i_6702)) {
                    s_6706.m_.r().setif(p_6709, b_6705.m_.r().geti(r_6710));;
                    s_6706.a_.r().setf(p_6709, b_6705.a_.r().get(r_6710));;
                    s_6706.b_.r().setf(p_6709, b_6705.b_.r().get(r_6710));;
                    s_6706.n_.r().setf(p_6709, b_6705.n_.r().get(r_6710));;
                } else {
                    s_6706.m_.r().setif(p_6709, q_6703.s_.r().m_.r().getif(p_6709));;
                    s_6706.a_.r().setf(p_6709, q_6703.s_.r().a_.r().getf(p_6709));;
                    s_6706.b_.r().setf(p_6709, q_6703.s_.r().b_.r().getf(p_6709));;
                    s_6706.n_.r().setf(p_6709, q_6703.s_.r().n_.r().getf(p_6709));;
                }
                x_6707 = x_6707 + 1;
            }
            y_6708 = y_6708 + 1;
        }
    }

    fn f_newShip_963(&self, S_6692: &R<S4>, k_6693: f64, ph_6694: i64) -> R<S17> {
        let mut q_6695: R<S13> = <R<S13>>::u();
        let mut s_6696: R<S16> = <R<S16>>::u();
        let mut c_6697: R<S16> = <R<S16>>::u();
        let mut i_6698: i64 = 0;
        let mut o_6699: R<S17> = <R<S17>>::u();
        q_6695 = S_6692.sh_.r().getf(k_6693);
        s_6696 = q_6695.s_.get();
        c_6697 = self.f_spr_908_2(s_6696.w_.get(), s_6696.h_.get());
        o_6699 = R::new(S17 { k_: Cell::new(k_6693), ph_: Cell::new((ph_6694 as f64)), t_: Cell::new(1e-9), s_: JC::new(c_6697.clone()), full_: JC::new(Arr::<f64>::of(vec![])), x_: Cell::new((-14.5)), y_: Cell::new(20.5), z_: Cell::new((0.26 + 1e-9)), sn_: Cell::new(1e-9), v_: Cell::new(1e-9) });
        c_6697.m_.r().put(&s_6696.m_.r(), f64::NAN);
        c_6697.a_.r().put(&s_6696.a_.r(), f64::NAN);
        c_6697.b_.r().put(&s_6696.b_.r(), f64::NAN);
        c_6697.n_.r().put(&s_6696.n_.r(), f64::NAN);
        i_6698 = 0;;
        'l1: while (i_6698 < q_6695.sl_.r().len()) {
            let _ = o_6699.full_.r().push(1.0);
            self.f_stamp_964_0(&S_6692, &o_6699, i_6698);
            i_6698 = i_6698 + 1;
        }
        return o_6699.clone();
    }

    fn f_dockY_965(&self, S_6711: &R<S4>, o_6712: &R<S17>) -> f64 {
        return (44.0 - (S_6711.sh_.r().atf(o_6712.k_.get()).s_.r().h_.get() / 2.0));
    }

    fn f_init_987(&self, S_6977: &R<S4>, sc_6978: f64, k_6979: &R<S7>) {
        let mut i_6980: i64 = 0;
        let mut i_2_9764: R<S17> = <R<S17>>::u();
        let mut i_3_9765: i64 = 0;
        S_6977.v_.set(Ta::<f64>::new(12.0));;
        S_6977.vg_.set(Ta::<f64>::new(12.0));;
        S_6977.w_.set(Ta::<f64>::new(12.0));;
        S_6977.wg_.set(Ta::<f64>::new(12.0));;
        S_6977.dw_.set(Ta::<f64>::new(3.0));;
        { let t3 = S_6977.v_.get(); let t4 = sc_6978; let t5 = { let t0 = S_6977.vg_.get(); let t1 = sc_6978; let t2 = 1; t0.setif(t1, t2); t2 }; t3.setif(t4, t5); };
        S_6977.d[0].set(sc_6978);;
        S_6977.d[1].set((99.0 + 1e-9));;
        S_6977.d[2].set(k_6979.el_.get());;
        S_6977.d[3].set((0.5 + 1e-9));;
        S_6977.pcl_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_6980 = 0;;
        'l1: while (i_6980 < 10) {
            let _ = S_6977.pcl_.get().push(self.f_rgb3_904());
            i_6980 = i_6980 + 1;
        }
        S_6977.lut_.set(Ta::<f32>::new((((self.g_MAT_6136.len() * 20) * 3) as f64)));;
        S_6977.skl_.set(Ta::<f32>::new(72.0));;
        S_6977.shd_.set(Ta::<f32>::new(260.0));;
        {  let t6 = self.f_rgb3_904(); S_6977.lhl_.set(t6); };
        {  let t7 = self.f_rgb3_904(); S_6977.lhd_.set(t7); };
        S_6977.L_.set(Ta::<f64>::new(5.0));;
        S_6977.LR_.set([0.5, (-0.6), 0.6]);;
        {  let t8 = self.f_rgb3_904(); S_6977.wht_.set(t8); };
        {  let t9 = self.f_rgb3_904(); S_6977.edg_.set(t9); };
        {  let t10 = self.f_rgb3_904(); S_6977.hc_.set(t10); };
        {  let t11 = self.f_C_1(&Arr::of(vec![192.0, 236.0, 255.0])); S_6977.fbl_.set(t11); };
        {  let t12 = self.f_C_1(&Arr::of(vec![255.0, 196.0, 104.0])); S_6977.ryc_.set(t12); };
        S_6977.d[4].set(1e-9);;
        S_6977.fleet_.set(Arr::<R<S17>>::of(vec![]));;
        S_6977.d[5].set(0.0);;
        S_6977.belt_.set(Arr::<R<S18>>::of(vec![]));;
        S_6977.d[6].set(1e-9);;
        S_6977.arm_.set(R::new(S19 { x_: Cell::new((90.0 + 1e-9)), y_: Cell::new((20.0 + 1e-9)), v_: Cell::new(1e-9), st_: Cell::new(0.0), w_: Cell::new(1e-9), i_: Cell::new(0.0), hold_: Cell::new(-1.0), g_: Cell::new((1.0 - 1e-9)), o_: Cell::new(1e-9), p_: Cell::new((if tr(self.g_TOOL_6154.getf(sc_6978)) { (1.0 - 1e-9) } else { 1e-9 })), tool_: Cell::new(self.g_TOOL_6154.getf(sc_6978)) }));;
        if (self.g_TOOL_6154.getf(sc_6978) > 2.0) {
            S_6977.arm_.r().x_.set(78.5);;
            S_6977.arm_.r().y_.set(15.5);;
        }
        S_6977.wt_.set(Arr::<R<S20>>::of(vec![R::new(S20 { x_: Cell::new((-13.5)), v_: Cell::new(1e-9) }), R::new(S20 { x_: Cell::new((-13.5)), v_: Cell::new(1e-9) }), R::new(S20 { x_: Cell::new((-13.5)), v_: Cell::new(1e-9) })]));;
        S_6977.lift_.set(R::new(S21 { p_: Cell::new((0.3 + 1e-9)), c_: Cell::new(8.0), k_: Cell::new(1.0) }));;
        S_6977.d[7].set((1.0 - 1e-9));;
        S_6977.d[8].set(1e-9);;
        S_6977.d[9].set(1e-9);;
        S_6977.d[10].set(1e-9);;
        S_6977.d[11].set(0.0);;
        S_6977.d[12].set(0.0);;
        S_6977.dk_.set(<R<S17>>::u());;
        let _ = S_6977.fleet_.get().push(self.f_newShip_963(&S_6977, self.g_CALL_6158.atf(sc_6978)[0], 2));
        i_2_9764 = S_6977.fleet_.r().get(0);;
        i_2_9764.x_.set(78.0);;
        {  let t13 = self.f_dockY_965(&S_6977, &i_2_9764); i_2_9764.y_.set(t13); };
        i_2_9764.z_.set(1.0);;
        i_2_9764.sn_.set(((if ((sc_6978 == 9.0) || (sc_6978 == 7.0)) { 1 } else { 0 }) as f64));;
        S_6977.dk_.set(i_2_9764.clone());;
        S_6977.d[13].set(1e-9);;
        S_6977.d[14].set(1e-9);;
        S_6977.d[15].set(1e-9);;
        S_6977.d[16].set(1e-9);;
        S_6977.wav_.set(Ta::<f64>::new(128.0));;
        i_3_9765 = 0;;
        'l2: while (i_3_9765 < 128) {
            S_6977.wav_.r().set(i_3_9765, (3.0 * m::sin(((i_3_9765 as f64) * 0.06))));;
            i_3_9765 = i_3_9765 + 1;
        }
        S_6977.pf_.set(Arr::<Arr<f64>>::of(vec![]));;
        S_6977.pt_.set(Arr::<R<S22>>::of(vec![]));;
        S_6977.d[17].set(1e-9);;
        S_6977.d[18].set(0.0);;
        S_6977.d[19].set(5.0);;
        S_6977.d[20].set((Arr::<f64>::of(vec![40.5, 150.5, (-60.5), (-120.5), (-30.5), (-150.5), (-90.5), (-130.5), (-40.5), (-100.5), (-170.5), (-190.5)])).getf(sc_6978));;
        S_6977.d[21].set(((if (sc_6978 == 7.0) { 1 } else { 0 }) as f64));;
        S_6977.d[22].set((Arr::<f64>::of(vec![60.5, (-40.5), 128.5, 100.5, 90.5, 20.5, (-20.5), 104.5, 30.5, (-70.5), (-110.5), (-110.5)])).getf(sc_6978));;
        S_6977.d[23].set((70.5 - (sc_6978 * 9.0)));;
        S_6977.d[24].set(1e-9);;
        S_6977.d[25].set(1e-9);;
        S_6977.d[26].set(1e-9);;
        S_6977.d[27].set(1e-9);;
        S_6977.d[28].set(1e-9);;
        S_6977.d[29].set((5.0 + 1e-9));;
        S_6977.d[30].set(0.0);;
        S_6977.d[31].set(1e-9);;
    }

    fn f_weigh_906(&self, S_6232: &R<S4>, sc_6233: f64, dt_6234: f64) {
        let mut i_6235: i64 = 0;
        let mut q_6236: i64 = 0;
        let mut a_6237: f64 = f64::NAN;
        let mut b_6238: f64 = f64::NAN;
        let mut v_6239: Ta<f64> = <Ta<f64>>::u();
        let mut g_6240: Ta<f64> = <Ta<f64>>::u();
        let mut i_2_9406: i64 = 0;
        a_6237 = 0.0;
        b_6238 = 0.0;
        v_6239 = S_6232.v_.get();
        g_6240 = S_6232.vg_.get();
        i_6235 = 0;;
        'l1: while (i_6235 < 12) {
            q_6236 = (if ((i_6235 as f64) == sc_6233) { 1 } else { (-1) });;
            { let t0 = i_6235; let t1 = self.f_clamp_2_0((v_6239.get(i_6235) + (((q_6236 as f64) * dt_6234) / 10.0)), 0, 1); v_6239.set(t0, t1); };
            if (S_6232.d[1].get() > 4.0) {
                { let t2 = i_6235; let t3 = self.f_clamp_2_0((g_6240.get(i_6235) + (((q_6236 as f64) * dt_6234) / 12.0)), 0, 1); g_6240.set(t2, t3); };
            }
            S_6232.w_.r().set(i_6235, ((v_6239.get(i_6235) * v_6239.get(i_6235)) * (3.0 - (2.0 * v_6239.get(i_6235)))));;
            S_6232.wg_.r().set(i_6235, ((g_6240.get(i_6235) * g_6240.get(i_6235)) * (3.0 - (2.0 * g_6240.get(i_6235)))));;
            a_6237 = (a_6237 + S_6232.w_.r().get(i_6235));;
            b_6238 = (b_6238 + S_6232.wg_.r().get(i_6235));;
            i_6235 = i_6235 + 1;
        }
        i_2_9406 = 0;;
        'l2: while (i_2_9406 < 12) {
            { let t4 = S_6232.w_.get(); let t5 = i_2_9406; let t6 = t4.get(t5); let t7 = (t6 / { let t8 = a_6237; if tr(t8) { t8 } else { 1.0 } }); t4.set(t5, t7);  };
            { let t9 = S_6232.wg_.get(); let t10 = i_2_9406; let t11 = t9.get(t10); let t12 = (t11 / { let t13 = b_6238; if tr(t13) { t13 } else { 1.0 } }); t9.set(t10, t12);  };
            i_2_9406 = i_2_9406 + 1;
        }
    }

    fn f_lerp_3_0(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_num3_616(&self, k_4093: &R<S7>, d_4094: f64, u_4095: f64, n_4096: f64) -> f64 {
        let mut e_4097: f64 = f64::NAN;
        e_4097 = k_4093.el_.get();
        return (if (e_4097 >= 0.12) { self.f_lerp_3_0(u_4095, d_4094, self.f_clamp_2_0(((e_4097 - 0.12) / 0.6), 0, 1)) } else { self.f_lerp_3_0(u_4095, n_4096, self.f_clamp_2_0(((0.12 - e_4097) / 0.5), 0, 1)) });
    }

    fn f_tone_907(&self, S_6241: &R<S4>, n_6242: i64, w_6243: &Ta<f64>, o_6244: &Arr<f64>) {
        let mut r_6245: f64 = f64::NAN;
        let mut g_6246: f64 = f64::NAN;
        let mut b_6247: f64 = f64::NAN;
        let mut i_6248: i64 = 0;
        let mut j_6249: i64 = 0;
        let mut c_6250: [f64; 3] = <[f64; 3]>::u();
        let mut m_6251: f64 = f64::NAN;
        r_6245 = 1e-7;
        g_6246 = 1e-7;
        b_6247 = 1e-7;
        i_6248 = 0;;
        'l1: while (i_6248 < 12) {
            if (w_6243.get(i_6248) > 0.001) {
                j_6249 = 0;;
                'l2: while (j_6249 < 3) {
                    if (S_6241.dw_.r().get(j_6249) > 0.001) {
                        c_6250 = self.g_PAL_6135.at(i_6248).at(j_6249).get(n_6242);;
                        m_6251 = (w_6243.get(i_6248) * S_6241.dw_.r().get(j_6249));;
                        r_6245 = (r_6245 + (c_6250[0] * m_6251));;
                        g_6246 = (g_6246 + (c_6250[1] * m_6251));;
                        b_6247 = (b_6247 + (c_6250[2] * m_6251));;
                    }
                    j_6249 = j_6249 + 1;
                }
            }
            i_6248 = i_6248 + 1;
        }
        o_6244.set(0, r_6245);;
        o_6244.set(1, g_6246);;
        o_6244.set(2, b_6247);;
    }

    fn f_val_905(&self, L_6228: &Arr<f64>, w_6229: &Ta<f64>) -> f64 {
        let mut s_6230: f64 = f64::NAN;
        let mut i_6231: i64 = 0;
        s_6230 = 1e-9;
        i_6231 = 0;;
        'l1: while (i_6231 < 12) {
            s_6230 = (s_6230 + (L_6228.get(i_6231) * w_6229.get(i_6231)));;
            i_6231 = i_6231 + 1;
        }
        return s_6230;
    }

    fn f_eas_986(&self, key_6973: Sym, to_6974: f64, up_6975: f64, dn_6976: f64, S_6926: &R<S4>, first_6927: bool, dt_6928: f64) -> f64 {
        { let t0 = key_6973; let t1 = (if first_6927 { to_6974 } else { (S_6926.dg(key_6973) + self.f_clamp_2_2((to_6974 - S_6926.dg(key_6973)), ((-dt_6928) / dn_6976), (dt_6928 / up_6975))) }); S_6926.ds(t0, t1); };
        return S_6926.dg(key_6973);
    }

    fn f_lerp_3_1(&self, a_321: i64, b_322: i64, t_323: f64) -> f64 {
        return ((a_321 as f64) + (((b_322 - a_321) as f64) * t_323));
    }

    fn f_lerp_3_2(&self, a_321: i64, b_322: f64, t_323: f64) -> f64 {
        return ((a_321 as f64) + ((b_322 - (a_321 as f64)) * t_323));
    }

    fn f_shipTick_966(&self, S_6713: &R<S4>, dt_6714: f64, sc_6715: f64) {
        let mut i_6716: i64 = 0;
        let mut o_6717: R<S17> = <R<S17>>::u();
        let mut n_6718: i64 = 0;
        let mut q_6719: f64 = f64::NAN;
        let mut z_6720: f64 = f64::NAN;
        let mut L_6721: Arr<R<S17>> = <Arr<R<S17>>>::u();
        let mut hold_6722: bool = false;
        let mut slow_6723: bool = false;
        let mut o_3_9637: R<S17> = <R<S17>>::u();
        let mut q_2_9638: f64 = f64::NAN;
        let mut q_3_9639: f64 = f64::NAN;
        let mut q_4_9640: f64 = f64::NAN;
        let mut q_6_9642: [f64; 3] = <[f64; 3]>::u();
        let mut q_7_9643: i64 = 0;
        let mut z_2_9644: i64 = 0;
        n_6718 = 0;
        L_6721 = S_6713.fleet_.get();
        hold_6722 = ((sc_6715 == 11.0) || (sc_6715 == 6.0));
        slow_6723 = (sc_6715 == 10.0);
        S_6713.d[9].set(0.0);;
        S_6713.d[11].set(0.0);;
        S_6713.d[12].set(0.0);;
        S_6713.dk_.set(<R<S17>>::u());;
        i_6716 = 0;;
        'l1: while (i_6716 < L_6721.len()) {
            'c1: {
                o_6717 = L_6721.get(i_6716);;
                if (o_6717.ph_.get() == 0.0) {
                    if !(hold_6722 && (o_6717.t_.get() < 1.2)) {
                        {  let t0 = o_6717.t_.get(); let t1 = (t0 + dt_6714); o_6717.t_.set(t1);  };
                    }
                    q_6719 = self.f_clamp_2_0((o_6717.t_.get() / 11.0), 0, 1);;
                    z_6720 = (1.0 - m::pow((1.0 - q_6719), 1.9));;
                    q_2_9638 = m::pow(q_6719, 1.25);;
                    q_3_9639 = ((q_2_9638 * q_2_9638) * (3.0 - (2.0 * q_2_9638)));;
                    o_6717.z_.set((1.0 / (1.0 + (2.9 * (1.0 - q_3_9639)))));;
                    {  let t2 = self.f_lerp_3_1((-10), 78, ((((z_6720 * z_6720) * (3.0 - (2.0 * z_6720))) * 0.5) + (q_3_9639 * 0.5))); o_6717.x_.set(t2); };
                    {  let t3 = self.f_lerp_3_2(19, self.f_dockY_965(&S_6713, &o_6717), q_3_9639); o_6717.y_.set(t3); };
                    S_6713.d[12].set(1.0);;
                    if (o_6717.t_.get() > 6.5) {
                        S_6713.d[11].set(1.0);;
                    }
                    if (o_6717.t_.get() >= 11.0) {
                        o_6717.ph_.set(1.0);;
                        o_6717.t_.set(0.0);;
                        o_6717.z_.set(1.0);;
                        o_6717.x_.set(78.0);;
                        {  let t4 = self.f_dockY_965(&S_6713, &o_6717); o_6717.y_.set(t4); };
                        S_6713.d[8].set(1.6);;
                    }
                } else {
                    if (o_6717.ph_.get() == 1.0) {
                        {  let t5 = o_6717.t_.get(); let t6 = (t5 + dt_6714); o_6717.t_.set(t6);  };
                        if (o_6717.t_.get() > 1.6) {
                            o_6717.ph_.set(2.0);;
                            o_6717.t_.set(0.0);;
                        }
                    } else {
                        if (o_6717.ph_.get() == 2.0) {
                            {  let t7 = o_6717.t_.get(); let t8 = (t7 + dt_6714); o_6717.t_.set(t8);  };
                            q_4_9640 = 0.0;;
                            z_2_9644 = 0;;
                            'l2: while (z_2_9644 < o_6717.full_.r().len()) {
                                q_4_9640 = (q_4_9640 + o_6717.full_.r().get(z_2_9644));;
                                z_2_9644 = z_2_9644 + 1;
                            }
                            if (((((!tr(q_4_9640) && (S_6713.arm_.r().hold_.get() < 0.0)) && (o_6717.t_.get() > 16.0)) && !hold_6722) && !slow_6723) && (S_6713.d[1].get() > 1.0)) {
                                o_6717.ph_.set(3.0);;
                                o_6717.t_.set(0.0);;
                            }
                        } else {
                            if (o_6717.ph_.get() == 3.0) {
                                {  let t9 = o_6717.t_.get(); let t10 = (t9 + dt_6714); o_6717.t_.set(t10);  };
                                if (o_6717.t_.get() > 1.5) {
                                    o_6717.ph_.set(4.0);;
                                    o_6717.t_.set(0.0);;
                                    o_6717.v_.set(0.0);;
                                }
                            } else {
                                {  let t11 = o_6717.t_.get(); let t12 = (t11 + dt_6714); o_6717.t_.set(t12);  };
                                if (o_6717.t_.get() < 1.4) {
                                    S_6713.d[9].set((o_6717.t_.get() / 1.4));;
                                } else {
                                    S_6713.d[9].set(1.0);;
                                    {  let t13 = o_6717.v_.get(); let t14 = (t13 + ((3.0 + (o_6717.v_.get() * 0.9)) * dt_6714)); o_6717.v_.set(t14);  };
                                    {  let t15 = o_6717.x_.get(); let t16 = (t15 + (o_6717.v_.get() * dt_6714)); o_6717.x_.set(t16);  };
                                }
                                {  let t17 = S_6713.d[9].get(); let t18 = (t17 * self.f_clamp_2_0(((150.0 - o_6717.x_.get()) / 45.0), 0, 1)); S_6713.d[9].set(t18);  };
                                if (o_6717.x_.get() > 165.0) {
                                    break 'c1;
                                }
                            }
                        }
                    }
                }
                if ((o_6717.ph_.get() > 0.0) && (o_6717.ph_.get() < 4.0)) {
                    S_6713.dk_.set(o_6717.clone());;
                }
                L_6721.set({ let o_ = n_6718; n_6718 = o_ + 1; o_ }, o_6717.clone());;
            }
            i_6716 = i_6716 + 1;
        }
        L_6721.set_len((n_6718 as f64));
        if (!(n_6718 != 0) || (((n_6718 == 1) && (L_6721.at(0).ph_.get() == 4.0)) && (L_6721.at(0).x_.get() > 96.0))) {
            if !hold_6722 {
                q_6_9642 = self.g_CALL_6158.getf(sc_6715);;
                S_6713.d[5].set(((S_6713.d[5].get() + 1.0) % 3.0));;
                let _ = L_6721.clone().push(self.f_newShip_963(&S_6713, vgf(&q_6_9642, S_6713.d[5].get()), 0));
            }
        }
        o_3_9637 = S_6713.dk_.get();;
        q_7_9643 = (if (o_3_9637.clone().some() && ((o_3_9637.ph_.get() == 1.0) || (o_3_9637.ph_.get() == 2.0))) { 1 } else { 0 });;
        {  let t19 = self.f_clamp_2_0((S_6713.d[7].get() + ((if (q_7_9643 != 0) { dt_6714 } else { (-dt_6714) }) / 1.1)), 0, 1); S_6713.d[7].set(t19); };
        S_6713.d[8].set(m::max(0.0, (S_6713.d[8].get() - dt_6714)));;
    }

    fn f_stamp_964_1(&self, S_6700: &R<S4>, o_6701: &R<S17>, i_6702: f64) {
        let mut q_6703: R<S13> = <R<S13>>::u();
        let mut e_6704: [f64; 2] = <[f64; 2]>::u();
        let mut b_6705: R<S16> = <R<S16>>::u();
        let mut s_6706: R<S16> = <R<S16>>::u();
        let mut x_6707: i64 = 0;
        let mut y_6708: i64 = 0;
        let mut p_6709: f64 = f64::NAN;
        let mut r_6710: i64 = 0;
        q_6703 = S_6700.sh_.r().getf(o_6701.k_.get());
        e_6704 = q_6703.sl_.r().getf(i_6702);
        b_6705 = S_6700.bs_.r().get(self.g_BOX_6159.atf(o_6701.k_.get()).getf(i_6702));
        s_6706 = o_6701.s_.get();
        y_6708 = 0;;
        'l1: while (y_6708 < 7) {
            x_6707 = 0;;
            'l2: while (x_6707 < 9) {
                p_6709 = ((((e_6704[1] + (y_6708 as f64)) * s_6706.w_.get()) + e_6704[0]) + (x_6707 as f64));;
                r_6710 = ((y_6708 * 9) + x_6707);;
                if tr(o_6701.full_.r().getf(i_6702)) {
                    s_6706.m_.r().setif(p_6709, b_6705.m_.r().geti(r_6710));;
                    s_6706.a_.r().setf(p_6709, b_6705.a_.r().get(r_6710));;
                    s_6706.b_.r().setf(p_6709, b_6705.b_.r().get(r_6710));;
                    s_6706.n_.r().setf(p_6709, b_6705.n_.r().get(r_6710));;
                } else {
                    s_6706.m_.r().setif(p_6709, q_6703.s_.r().m_.r().getif(p_6709));;
                    s_6706.a_.r().setf(p_6709, q_6703.s_.r().a_.r().getf(p_6709));;
                    s_6706.b_.r().setf(p_6709, q_6703.s_.r().b_.r().getf(p_6709));;
                    s_6706.n_.r().setf(p_6709, q_6703.s_.r().n_.r().getf(p_6709));;
                }
                x_6707 = x_6707 + 1;
            }
            y_6708 = y_6708 + 1;
        }
    }

    fn f_armTick_967(&self, S_6724: &R<S4>, dt_6725: f64, sc_6726: f64) {
        let mut A_6727: R<S19> = <R<S19>>::u();
        let mut o_6728: R<S17> = <R<S17>>::u();
        let mut i_6729: i64 = 0;
        let mut e_6730: i64 = 0;
        let mut tx_6731: f64 = f64::NAN;
        let mut ty_6732: f64 = f64::NAN;
        let mut d_6733: f64 = f64::NAN;
        let mut sp_6734: f64 = f64::NAN;
        let mut rest_6735: bool = false;
        let mut bx_6736: f64 = f64::NAN;
        let mut by_6737: f64 = f64::NAN;
        let mut tool_6738: f64 = f64::NAN;
        let mut busy_6739: bool = false;
        let mut e_2_9646: [f64; 2] = <[f64; 2]>::u();
        let mut e_3_9647: f64 = f64::NAN;
        let mut e_4_9648: i64 = 0;
        let mut e_5_9649: i64 = 0;
        let mut e_6_9650: i64 = 0;
        let mut i_3_9652: i64 = 0;
        let mut i_4_9653: i64 = 0;
        let mut d_2_9654: R<S18> = <R<S18>>::u();
        A_6727 = S_6724.arm_.get();
        o_6728 = S_6724.dk_.get();
        rest_6735 = (((sc_6726 == 11.0) || (sc_6726 == 10.0)) || (sc_6726 == 6.0));
        tool_6738 = self.g_TOOL_6154.getf(sc_6726);
        {  let t0 = A_6727.w_.get(); let t1 = (t0 + dt_6725); A_6727.w_.set(t1);  };
        e_6730 = (if (((A_6727.st_.get() == 0.0) && same(tool_6738, A_6727.tool_.get())) && (A_6727.tool_.get() > 0.0)) { 1 } else { (if ((same(A_6727.tool_.get(), tool_6738) && (tool_6738 < 3.0)) && tr(tool_6738)) { 1 } else { 0 }) });;
        {  let t2 = self.f_clamp_2_0((A_6727.p_.get() + ((if (e_6730 != 0) { dt_6725 } else { (-dt_6725) }) / 1.6)), 0, 1); A_6727.p_.set(t2); };
        if (A_6727.p_.get() == 0.0) {
            A_6727.tool_.set(tool_6738);;
        }
        busy_6739 = ((tool_6738 > 2.0) || (A_6727.tool_.get() > 2.0));;
        if (A_6727.st_.get() == 0.0) {
            tx_6731 = (if rest_6735 { 97.0 } else { (90.0 + (9.0 * m::sin((S_6724.d[3].get() * 0.3)))) });;
            ty_6732 = (if rest_6735 { 19.0 } else { (20.0 + (2.0 * m::sin((S_6724.d[3].get() * 0.5)))) });;
            if (busy_6739 && (A_6727.st_.get() == 0.0)) {
                if (tool_6738 == 3.0) {
                    tx_6731 = (82.0 - (15.0 * m::cos((S_6724.d[3].get() * 0.7))));;
                    ty_6732 = (16.0 + ((0.012 * (tx_6731 - 82.0)) * (tx_6731 - 82.0)));;
                } else {
                    if (tool_6738 == 4.0) {
                        tx_6731 = 76.0;;
                        ty_6732 = (15.0 + (0.6 * m::sin(S_6724.d[3].get())));;
                    } else {
                        if (tool_6738 == 5.0) {
                            tx_6731 = (79.0 + (15.0 * m::sin((S_6724.d[3].get() * 0.33))));;
                            ty_6732 = 17.0;;
                        } else {
                            tx_6731 = 90.0;;
                            ty_6732 = 18.0;;
                        }
                    }
                }
            }
            if (((o_6728.clone().some() && (o_6728.ph_.get() == 2.0)) && !rest_6735) && !busy_6739) {
                i_6729 = 0;;
                'l1: while (i_6729 < o_6728.full_.r().len()) {
                    if tr(o_6728.full_.r().get(i_6729)) {
                        A_6727.i_.set((i_6729 as f64));;
                        A_6727.st_.set(1.0);;
                        A_6727.w_.set(0.0);;
                        break 'l1;
                    }
                    i_6729 = i_6729 + 1;
                }
            }
        }
        if ((A_6727.st_.get() > 0.0) && (A_6727.st_.get() < 4.0)) {
            if !o_6728.clone().some() {
                A_6727.st_.set(0.0);;
            } else {
                e_2_9646 = S_6724.sh_.r().atf(o_6728.k_.get()).sl_.r().getf(A_6727.i_.get());;
                bx_6736 = (((o_6728.x_.get() - (S_6724.sh_.r().atf(o_6728.k_.get()).s_.r().w_.get() / 2.0)) + e_2_9646[0]) + 4.5);;
                by_6737 = ((o_6728.y_.get() - (S_6724.sh_.r().atf(o_6728.k_.get()).s_.r().h_.get() / 2.0)) + e_2_9646[1]);;
            }
        }
        if (A_6727.st_.get() == 1.0) {
            tx_6731 = bx_6736;;
            ty_6732 = (by_6737 - 7.0);;
        } else {
            if (A_6727.st_.get() == 2.0) {
                tx_6731 = bx_6736;;
                ty_6732 = (by_6737 - 1.0);;
            } else {
                if (A_6727.st_.get() == 3.0) {
                    tx_6731 = bx_6736;;
                    ty_6732 = (by_6737 - 9.0);;
                } else {
                    if (A_6727.st_.get() == 4.0) {
                        tx_6731 = 97.5;;
                        ty_6732 = 24.0;;
                    } else {
                        if (A_6727.st_.get() == 5.0) {
                            tx_6731 = 97.5;;
                            ty_6732 = 38.0;;
                        } else {
                            if (A_6727.st_.get() == 6.0) {
                                tx_6731 = 97.5;;
                                ty_6732 = 30.0;;
                            }
                        }
                    }
                }
            }
        }
        d_6733 = m::sqrt((((tx_6731 - A_6727.x_.get()) * (tx_6731 - A_6727.x_.get())) + ((ty_6732 - A_6727.y_.get()) * (ty_6732 - A_6727.y_.get()))));;
        sp_6734 = (m::min(((if ((A_6727.st_.get() == 2.0) || (A_6727.st_.get() == 5.0)) { 10 } else { 17 }) as f64), ((d_6733 * 2.6) + 0.6)) * (if (sc_6726 == 4.0) { 0.65 } else { 1.0 }));;
        {  let t3 = A_6727.v_.get(); let t4 = (t3 + self.f_clamp_2_2((sp_6734 - A_6727.v_.get()), (-30.0 * dt_6725), (14.0 * dt_6725))); A_6727.v_.set(t4);  };
        e_3_9647 = m::min(d_6733, (A_6727.v_.get() * dt_6725));;
        if (d_6733 > 0.001) {
            {  let t5 = A_6727.x_.get(); let t6 = (t5 + (((tx_6731 - A_6727.x_.get()) / d_6733) * e_3_9647)); A_6727.x_.set(t6);  };
            {  let t7 = A_6727.y_.get(); let t8 = (t7 + (((ty_6732 - A_6727.y_.get()) / d_6733) * e_3_9647)); A_6727.y_.set(t8);  };
        }
        if ((d_6733 < 0.35) && tr(A_6727.st_.get())) {
            if (A_6727.st_.get() == 1.0) {
                A_6727.st_.set(2.0);;
                A_6727.w_.set(0.0);;
            } else {
                if (A_6727.st_.get() == 2.0) {
                    if ((A_6727.w_.get() > 0.9) && (A_6727.g_.get() < 0.05)) {
                        A_6727.hold_.set(self.g_BOX_6159.atf(o_6728.k_.get()).getf(A_6727.i_.get()));;
                        o_6728.full_.r().setf(A_6727.i_.get(), 0.0);;
                        self.f_stamp_964_1(&S_6724, &o_6728, A_6727.i_.get());
                        A_6727.st_.set(3.0);;
                    }
                } else {
                    if (A_6727.st_.get() == 3.0) {
                        A_6727.st_.set(4.0);;
                        A_6727.w_.set(0.0);;
                    } else {
                        if (A_6727.st_.get() == 4.0) {
                            i_3_9652 = 0;; e_4_9648 = 1;;
                            'l2: while (i_3_9652 < S_6724.belt_.r().len()) {
                                if (S_6724.belt_.r().at(i_3_9652).x_.get() < 107.0) {
                                    e_4_9648 = 0;;
                                }
                                i_3_9652 = i_3_9652 + 1;
                            }
                            if (e_4_9648 != 0) {
                                A_6727.st_.set(5.0);;
                                A_6727.w_.set(0.0);;
                            }
                        } else {
                            if (A_6727.st_.get() == 5.0) {
                                let _ = S_6724.belt_.r().push(R::new(S18 { x_: Cell::new(97.5), c_: Cell::new(A_6727.hold_.get()) }));
                                A_6727.hold_.set(-1.0);;
                                A_6727.st_.set(6.0);;
                            } else {
                                A_6727.st_.set(0.0);;
                            }
                        }
                    }
                }
            }
        } else {
            if (A_6727.st_.get() != 2.0) {
                A_6727.w_.set(0.0);;
            }
        }
        e_5_9649 = (if (((A_6727.st_.get() == 2.0) && (d_6733 < 1.2)) || (A_6727.hold_.get() >= 0.0)) { 0 } else { 1 });;
        {  let t9 = self.f_clamp_2_0((A_6727.g_.get() + ((if (e_5_9649 != 0) { dt_6725 } else { (-dt_6725) }) * 2.4)), 0, 1); A_6727.g_.set(t9); };
        {  let t10 = self.f_clamp_2_0((A_6727.o_.get() + ((if tr(A_6727.st_.get()) { dt_6725 } else { (-dt_6725) }) * 2.0)), 0, 1); A_6727.o_.set(t10); };
        i_4_9653 = 0;; e_6_9650 = 0;;
        'l3: while (i_4_9653 < S_6724.belt_.r().len()) {
            d_2_9654 = S_6724.belt_.r().get(i_4_9653);;
            {  let t11 = d_2_9654.x_.get(); let t12 = (t11 + (4.5 * dt_6725)); d_2_9654.x_.set(t12);  };
            if (d_2_9654.x_.get() < 122.0) {
                S_6724.belt_.r().set({ let o_ = e_6_9650; e_6_9650 = o_ + 1; o_ }, d_2_9654.clone());;
            } else {
                S_6724.lift_.r().c_.set(d_2_9654.c_.get());;
            }
            i_4_9653 = i_4_9653 + 1;
        }
        S_6724.belt_.r().set_len((e_6_9650 as f64));
        if (S_6724.belt_.r().len() != 0) {
            {  let t13 = S_6724.d[6].get(); let t14 = (t13 + (4.5 * dt_6725)); S_6724.d[6].set(t14);  };
        }
        { let t15 = S_6724.lift_.get(); let t16 = t15.p_.get(); let t17 = (t16 + (dt_6725 * 0.055)); t15.p_.set(t17);  };
        if (S_6724.lift_.r().p_.get() > 1.0) {
            { let t18 = S_6724.lift_.get(); let t19 = t18.p_.get(); let t20 = (t19 - 1.0); t18.p_.set(t20);  };
            S_6724.lift_.r().k_.set(((S_6724.lift_.r().k_.get() + 1.0) % 5.0));;
        }
    }

    fn f_lutFill_946(&self, S_6380: &R<S4>, hl_6381: &Arr<f64>, hd_6382: &Arr<f64>, ed_6383: &Arr<f64>, lamp_6384: f64, fro_6385: f64, snow_6386: f64) {
        let mut m_6387: i64 = 0;
        let mut l_6388: i64 = 0;
        let mut k_6389: f64 = f64::NAN;
        let mut r_6390: f64 = f64::NAN;
        let mut g_6391: f64 = f64::NAN;
        let mut b_6392: f64 = f64::NAN;
        let mut L_6393: Ta<f32> = <Ta<f32>>::u();
        let mut i_6394: i64 = 0;
        let mut c_6395: Arr<f64> = <Arr<f64>>::u();
        let mut a_6396: f64 = f64::NAN;
        let mut k_2_9497: f64 = f64::NAN;
        let mut k_3_9498: f64 = f64::NAN;
        let mut k_4_9499: f64 = f64::NAN;
        let mut k_5_9500: f64 = f64::NAN;
        let mut k_6_9501: f64 = f64::NAN;
        let mut r_2_9503: f64 = f64::NAN;
        let mut g_2_9505: f64 = f64::NAN;
        let mut b_2_9507: f64 = f64::NAN;
        L_6393 = S_6380.lut_.get();
        i_6394 = 0;
        a_6396 = S_6380.d[4].get();
        m_6387 = 0;;
        'l1: while (m_6387 < self.g_MAT_6136.len()) {
            c_6395 = self.f_C_1(&self.g_MAT_6136.get(m_6387));;
            l_6388 = 0;;
            'l2: while (l_6388 < 20) {
                k_6389 = ((l_6388 as f64) / 10.0);;
                S_6380.d[35].set(((S_6380.d[34].get() * (if (l_6388 < 9) { (1.0 - ((l_6388 as f64) / 9.0)) } else { 0.0 })) + (S_6380.d[34].get() * 0.12)));;
                if (k_6389 <= 1.0) {
                    r_6390 = (hd_6382.get(0) + ((hl_6381.get(0) - hd_6382.get(0)) * k_6389));;
                    g_6391 = (hd_6382.get(1) + ((hl_6381.get(1) - hd_6382.get(1)) * k_6389));;
                    b_6392 = (hd_6382.get(2) + ((hl_6381.get(2) - hd_6382.get(2)) * k_6389));;
                } else {
                    k_2_9497 = ((k_6389 - 1.0) / 0.6);;
                    if (k_2_9497 > 1.0) {
                        k_2_9497 = 1.0;;
                    }
                    r_6390 = (hl_6381.get(0) + ((ed_6383.get(0) - hl_6381.get(0)) * k_2_9497));;
                    g_6391 = (hl_6381.get(1) + ((ed_6383.get(1) - hl_6381.get(1)) * k_2_9497));;
                    b_6392 = (hl_6381.get(2) + ((ed_6383.get(2) - hl_6381.get(2)) * k_2_9497));;
                }
                k_3_9498 = (if (l_6388 > 10) { (((l_6388 - 10) as f64) * 0.075) } else { 0.0 });;
                r_2_9503 = ((r_6390 * (c_6395.get(0) + ((255.0 - c_6395.get(0)) * k_3_9498))) / 255.0);;
                g_2_9505 = ((g_6391 * (c_6395.get(1) + ((255.0 - c_6395.get(1)) * k_3_9498))) / 255.0);;
                b_2_9507 = ((b_6392 * (c_6395.get(2) + ((255.0 - c_6395.get(2)) * k_3_9498))) / 255.0);;
                if (((S_6380.d[35].get() > 0.01) && (m_6387 < 17)) && (m_6387 != 13)) {
                    k_4_9499 = S_6380.d[35].get();;
                    r_2_9503 = (r_2_9503 + ((S_6380.lsh_.r().get(0) - r_2_9503) * k_4_9499));;
                    g_2_9505 = (g_2_9505 + ((S_6380.lsh_.r().get(1) - g_2_9505) * k_4_9499));;
                    b_2_9507 = (b_2_9507 + ((S_6380.lsh_.r().get(2) - b_2_9507) * k_4_9499));;
                }
                if ((m_6387 == 2) && (snow_6386 > 0.01)) {
                    k_5_9500 = (snow_6386 * 0.75);;
                    r_2_9503 = (r_2_9503 + ((hl_6381.get(0) - r_2_9503) * k_5_9500));;
                    g_2_9505 = (g_2_9505 + ((hl_6381.get(1) - g_2_9505) * k_5_9500));;
                    b_2_9507 = (b_2_9507 + ((hl_6381.get(2) - b_2_9507) * k_5_9500));;
                }
                if (((fro_6385 > 0.01) && (m_6387 != 13)) && (m_6387 < 17)) {
                    k_6_9501 = (fro_6385 * 0.3);;
                    r_2_9503 = (r_2_9503 + (((hl_6381.get(0) * 0.86) - r_2_9503) * k_6_9501));;
                    g_2_9505 = (g_2_9505 + (((hl_6381.get(1) * 0.95) - g_2_9505) * k_6_9501));;
                    b_2_9507 = (b_2_9507 + ((hl_6381.get(2) - b_2_9507) * k_6_9501));;
                }
                if (m_6387 == 13) {
                    r_2_9503 = (r_2_9503 + ((255.0 - r_2_9503) * lamp_6384));;
                    g_2_9505 = (g_2_9505 + ((214.0 - g_2_9505) * lamp_6384));;
                    b_2_9507 = (b_2_9507 + ((128.0 - b_2_9507) * lamp_6384));;
                } else {
                    if (m_6387 == 17) {
                        r_2_9503 = (r_2_9503 + ((255.0 - r_2_9503) * lamp_6384));;
                        g_2_9505 = (g_2_9505 + ((226.0 - g_2_9505) * lamp_6384));;
                        b_2_9507 = (b_2_9507 + ((156.0 - b_2_9507) * lamp_6384));;
                    } else {
                        if (m_6387 == 18) {
                            r_2_9503 = (r_2_9503 + ((150.0 - r_2_9503) * lamp_6384));;
                            g_2_9505 = (g_2_9505 + ((246.0 - g_2_9505) * lamp_6384));;
                            b_2_9507 = (b_2_9507 + ((255.0 - b_2_9507) * lamp_6384));;
                        }
                    }
                }
                L_6393.set(i_6394, r_2_9503);;
                L_6393.set((i_6394 + 1), g_2_9505);;
                L_6393.set((i_6394 + 2), b_2_9507);;
                l_6388 = l_6388 + 1; i_6394 = (i_6394 + 3);;
            }
            m_6387 = m_6387 + 1;
        }
    }

    fn f_mix_4(&self, a_324: &Arr<f64>, b_325: &Arr<f64>, t_326: f64) -> Arr<f64> {
        let mut a_2_7112: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7113: Arr<f64> = <Arr<f64>>::u();
        a_2_7112 = self.f_C_1(&a_324);;
        b_2_7113 = self.f_C_1(&b_325);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7112.get(0) + ((b_2_7113.get(0) - a_2_7112.get(0)) * t_326)))) as f64), (i64f(m::round((a_2_7112.get(1) + ((b_2_7113.get(1) - a_2_7112.get(1)) * t_326)))) as f64), (i64f(m::round((a_2_7112.get(2) + ((b_2_7113.get(2) - a_2_7112.get(2)) * t_326)))) as f64)]);
    }

    fn f_skyPx_947(&self, S_6397: &R<S4>, c0_6398: &Arr<f64>, c1_6399: &Arr<f64>, c2_6400: &Arr<f64>, sx_6401: f64, sy_6402: f64) {
        let mut x_6403: i64 = 0;
        let mut y_6404: i64 = 0;
        let mut i_6405: i64 = 0;
        let mut d_6406: f64 = f64::NAN;
        let mut F_6407: Ta<u8> = <Ta<u8>>::u();
        let mut T_6408: Ta<f32> = <Ta<f32>>::u();
        let mut k_6409: i64 = 0;
        let mut a_6410: f64 = f64::NAN;
        let mut p_6411: Arr<f64> = <Arr<f64>>::u();
        let mut q_6412: Arr<f64> = <Arr<f64>>::u();
        let mut sd_6413: bool = false;
        let mut k_2_9509: i64 = 0;
        i_6405 = 0;
        F_6407 = self.g_fb_5.clone();
        T_6408 = S_6397.skl_.get();
        sd_6413 = (S_6397.d[13].get() > 0.98);
        k_6409 = 0;;
        'l1: while (k_6409 < 24) {
            a_6410 = ((k_6409 as f64) / 12.0);;
            if (a_6410 < 1.0) {
                p_6411 = c2_6400.clone();;
                q_6412 = c1_6399.clone();;
            } else {
                p_6411 = c1_6399.clone();;
                q_6412 = c0_6398.clone();;
                a_6410 = (a_6410 - 1.0);;
            }
            T_6408.set((k_6409 * 3), (p_6411.get(0) + ((q_6412.get(0) - p_6411.get(0)) * a_6410)));;
            T_6408.set(((k_6409 * 3) + 1), (p_6411.get(1) + ((q_6412.get(1) - p_6411.get(1)) * a_6410)));;
            T_6408.set(((k_6409 * 3) + 2), (p_6411.get(2) + ((q_6412.get(2) - p_6411.get(2)) * a_6410)));;
            k_6409 = k_6409 + 1;
        }
        y_6404 = 0;;
        'l2: while (y_6404 < 64) {
            x_6403 = 0;;
            'l3: while (x_6403 < 128) {
                'c3: {
                    if (!(S_6397.open_.r().geti(((y_6404 * 128) + x_6403)) != 0) || (sd_6413 && ((x_6403 < 17) || (x_6403 > 84)))) {
                        break 'c3;
                    }
                    d_6406 = m::sqrt((((((x_6403 as f64) - sx_6401) * ((x_6403 as f64) - sx_6401)) * 0.62) + ((((y_6404 as f64) - sy_6402) * ((y_6404 as f64) - sy_6402)) * 1.35)));;
                    k_2_9509 = (i32f((d_6406 * 0.3)) | i32i(0));;
                    if (k_2_9509 > 23) {
                        k_2_9509 = 23;;
                    }
                    k_2_9509 = (k_2_9509 * 3);;
                    F_6407.set(i_6405, T_6408.get(k_2_9509));;
                    F_6407.set((i_6405 + 1), T_6408.get((k_2_9509 + 1)));;
                    F_6407.set((i_6405 + 2), T_6408.get((k_2_9509 + 2)));;
                }
                x_6403 = x_6403 + 1; i_6405 = (i_6405 + 3);;
            }
            y_6404 = y_6404 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7121: i64 = 0;
        let mut y_2_7122: i64 = 0;
        let mut c_2_7123: Arr<f64> = <Arr<f64>>::u();
        x_2_7121 = i64f(m::floor(x_367));;
        y_2_7122 = i64f(m::floor(y_368));;
        if (((((x_2_7121 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7121 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7122 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7122 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7123 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7122 * 128) + x_2_7121) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7123.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7123.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7123.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7123.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7123.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7123.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_px_20_1(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7121: i64 = 0;
        let mut y_2_7122: i64 = 0;
        let mut c_2_7123: Arr<f64> = <Arr<f64>>::u();
        x_2_7121 = x_367;;
        y_2_7122 = y_368;;
        if (((((x_2_7121 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7121 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7122 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7122 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7123 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7122 * 128) + x_2_7121) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7123.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7123.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7123.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7123.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7123.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7123.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_glow_620_0(&self, cx_4144: f64, cy_4145: f64, r_4146: i64, col_4147: &Arr<f64>, a_4148: f64) {
        let mut j_4149: i64 = 0;
        let mut i_4150: i64 = 0;
        let mut d_4151: f64 = f64::NAN;
        let mut cx_2_8470: i64 = 0;
        let mut cy_2_8471: i64 = 0;
        let mut col_2_8472: Arr<f64> = <Arr<f64>>::u();
        if (a_4148 < 0.02) {
            return;
        }
        col_2_8472 = self.f_C_1(&col_4147);;
        cx_2_8470 = i64f(m::round(cx_4144));;
        cy_2_8471 = i64f(m::round(cy_4145));;
        j_4149 = (-r_4146);
        'l1: while (j_4149 <= r_4146) {
            i_4150 = (-r_4146);
            'l2: while (i_4150 <= r_4146) {
                d_4151 = (1.0 - (m::sqrt((((i_4150 * i_4150) + (j_4149 * j_4149)) as f64)) / (r_4146 as f64)));
                if (d_4151 > 0.0) {
                    self.f_px_20_1((cx_2_8470 + i_4150), (cy_2_8471 + j_4149), &col_2_8472, ((a_4148 * d_4151) * d_4151));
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
        let mut c_2_8478: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8479: f64 = f64::NAN;
        c_2_8478 = self.f_C_1(&c_4164);;
        a_2_8479 = (if a_4165.is_nan() { 1.0 } else { a_4165 });;
        R_4166 = i64f(m::ceil((r_4163 + 1.0)));
        X_4167 = i64f(m::floor(cx_4161));
        Y_4168 = i64f(m::floor(cy_4162));
        j_4169 = (-R_4166);
        'l1: while (j_4169 <= R_4166) {
            i_4170 = (-R_4166);
            'l2: while (i_4170 <= R_4166) {
                d_4171 = ((r_4163 + 0.5) - m::sqrt((((((X_4167 + i_4170) as f64) - cx_4161) * (((X_4167 + i_4170) as f64) - cx_4161)) + ((((Y_4168 + j_4169) as f64) - cy_4162) * (((Y_4168 + j_4169) as f64) - cy_4162)))));
                if (d_4171 > 0.0) {
                    self.f_px_20_1((X_4167 + i_4170), (Y_4168 + j_4169), &c_2_8478, (a_2_8479 * m::min(1.0, d_4171)));
                }
                i_4170 = i_4170 + 1;
            }
            j_4169 = j_4169 + 1;
        }
    }

    fn f_comet_984(&self, a_6916: f64, x_6917: f64, y_6918: i64, c_6919: &Arr<f64>) {
        let mut i_6920: i64 = 0;
        let mut j_6921: i64 = 0;
        let mut k_6922: f64 = f64::NAN;
        i_6920 = 0;;
        'l1: while (i_6920 < 40) {
            k_6922 = (1.0 - ((i_6920 as f64) / 40.0));;
            j_6921 = 0;;
            'l2: while ((j_6921 as f64) < (1.0 + ((i_6920 as f64) * 0.16))) {
                self.f_px_20_0((x_6917 - (i_6920 as f64)), ((((y_6918 as f64) + ((i_6920 as f64) * 0.34)) + (j_6921 as f64)) - ((i_6920 as f64) * 0.05)), &c_6919, (((a_6916 * k_6922) * 0.5) * (if (((x_6917 - (i_6920 as f64)) < 62.0) && (((y_6918 as f64) + ((i_6920 as f64) * 0.34)) < 18.0)) { 0.7 } else { 1.0 })));
                j_6921 = j_6921 + 1;
            }
            i_6920 = i_6920 + 1;
        }
        self.f_aaDisc_622(x_6917, (y_6918 as f64), 1.6, &Arr::of(vec![255.0, 255.0, 255.0]), a_6916);
    }

    fn f_veilPx_948(&self, S_6414: &R<S4>, a_6415: f64, c1_6416: &Arr<f64>, c2_6417: &Arr<f64>, c3_6418: &Arr<f64>, off_6419: i64) {
        let mut x_6420: i64 = 0;
        let mut y_6421: i64 = 0;
        let mut i_6422: i64 = 0;
        let mut u_6423: i64 = 0;
        let mut m_6424: f64 = f64::NAN;
        let mut T_6425: Ta<f32> = <Ta<f32>>::u();
        let mut F_6426: Ta<u8> = <Ta<u8>>::u();
        let mut c_6427: Arr<f64> = <Arr<f64>>::u();
        let mut k_6428: f64 = f64::NAN;
        T_6425 = S_6414.oc_.get();
        F_6426 = self.g_fb_5.clone();
        y_6421 = 0;;
        'l1: while (y_6421 < 64) {
            x_6420 = 0;;
            'l2: while (x_6420 < 128) {
                'c2: {
                    if !(S_6414.open_.r().geti(((y_6421 * 128) + x_6420)) != 0) {
                        break 'c2;
                    }
                    u_6423 = (i32i(((x_6420 + off_6419) + (i32i(y_6421) >> (1 & 31)))) & i32i(255));;
                    m_6424 = T_6425.get((i32i(i32i((i32f((((y_6421 as f64) * 1.3) + ((x_6420 as f64) * 0.12))) & i32i(63))) << (8 & 31)) + u_6423));;
                    c_6427 = (if (m_6424 > 0.62) { c1_6416.clone() } else { (if (m_6424 > 0.42) { c2_6417.clone() } else { c3_6418.clone() }) });;
                    k_6428 = (a_6415 * (if (m_6424 > 0.62) { 1.0 } else { (if (m_6424 > 0.42) { 0.9 } else { 0.72 }) }));;
                    i_6422 = (((y_6421 * 128) + x_6420) * 3);;
                    { let t0 = i_6422; let t1 = F_6426.geti(t0); let t2 = ((t1 as f64) + ((c_6427.get(0) - (F_6426.geti(i_6422) as f64)) * k_6428)); F_6426.set(t0, t2);  };
                    { let t3 = (i_6422 + 1); let t4 = F_6426.geti(t3); let t5 = ((t4 as f64) + ((c_6427.get(1) - (F_6426.geti((i_6422 + 1)) as f64)) * k_6428)); F_6426.set(t3, t5);  };
                    { let t6 = (i_6422 + 2); let t7 = F_6426.geti(t6); let t8 = ((t7 as f64) + ((c_6427.get(2) - (F_6426.geti((i_6422 + 2)) as f64)) * k_6428)); F_6426.set(t6, t8);  };
                }
                x_6420 = x_6420 + 1;
            }
            y_6421 = y_6421 + 1;
        }
    }

    fn f_sprPx_957(&self, S_6569: &R<S4>, s_6570: &R<S16>, X_6571: f64, Y_6572: f64, z_6573: f64, D_6574: f64, U_6575: f64, N_6576: f64, dim_6577: f64, hc_6578: &Arr<f64>, ha_6579: f64, flip_6580: i64) {
        let mut w_6581: f64 = f64::NAN;
        let mut h_6582: f64 = f64::NAN;
        let mut x0_6583: i64 = 0;
        let mut x1_6584: i64 = 0;
        let mut y0_6585: i64 = 0;
        let mut y1_6586: i64 = 0;
        let mut q_6587: i64 = 0;
        let mut x_6588: i64 = 0;
        let mut y_6589: i64 = 0;
        let mut i_6590: i64 = 0;
        let mut j_6591: i64 = 0;
        let mut u_6592: f64 = f64::NAN;
        let mut v_6593: i64 = 0;
        let mut k_6594: f64 = f64::NAN;
        let mut l_6595: i64 = 0;
        let mut o_6596: i64 = 0;
        let mut n_6597: f64 = f64::NAN;
        let mut r_6598: f64 = f64::NAN;
        let mut g_6599: f64 = f64::NAN;
        let mut b_6600: f64 = f64::NAN;
        let mut F_6601: Ta<u8> = <Ta<u8>>::u();
        let mut T_6602: Ta<f32> = <Ta<f32>>::u();
        let mut SH_6603: Ta<f32> = <Ta<f32>>::u();
        let mut L_6604: f64 = f64::NAN;
        let mut M_6605: f64 = f64::NAN;
        let mut iz_6606: f64 = f64::NAN;
        let mut st_6607: f64 = f64::NAN;
        let mut f0_6608: f64 = f64::NAN;
        let mut k_3_9602: i64 = 0;
        w_6581 = (s_6570.w_.get() * z_6573);
        h_6582 = (s_6570.h_.get() * z_6573);
        x0_6583 = 0.max(i64f(m::floor((X_6571 - (w_6581 / 2.0)))));
        x1_6584 = (128 - 1).min(i64f(m::ceil((X_6571 + (w_6581 / 2.0)))));
        y0_6585 = 0.max(i64f(m::floor((Y_6572 - (h_6582 / 2.0)))));
        y1_6586 = (64 - 1).min(i64f(m::ceil((Y_6572 + (h_6582 / 2.0)))));
        q_6587 = (if (z_6573 < 0.5) { 3 } else { 2 });
        F_6601 = self.g_fb_5.clone();
        T_6602 = S_6569.lut_.get();
        SH_6603 = S_6569.shd_.get();
        L_6604 = (X_6571 - (w_6581 / 2.0));
        M_6605 = (Y_6572 - (h_6582 / 2.0));
        iz_6606 = (1.0 / z_6573);
        st_6607 = (1.0 / (q_6587 as f64));
        f0_6608 = (st_6607 / 2.0);
        if (((z_6573 > 0.999) && (L_6604 == (i64f(m::floor(L_6604)) as f64))) && (M_6605 == (i64f(m::floor(M_6605)) as f64))) {
            q_6587 = 1;;
            st_6607 = 1.0;;
            f0_6608 = 0.5;;
        }
        y_6589 = y0_6585;;
        'l1: while (y_6589 <= y1_6586) {
            x_6588 = x0_6583;;
            'l2: while (x_6588 <= x1_6584) {
                'c2: {
                    n_6597 = 0.0;;
                    r_6598 = { let a_ = { let a_ = 1e-7; b_6600 = a_; a_ }; g_6599 = a_; a_ };;
                    j_6591 = 0;;
                    'l3: while (j_6591 < q_6587) {
                        'c3: {
                            v_6593 = i64f(m::floor((((((y_6589 as f64) + f0_6608) + ((j_6591 as f64) * st_6607)) - M_6605) * iz_6606)));;
                            if ((v_6593 < 0) || ((v_6593 as f64) >= s_6570.h_.get())) {
                                break 'c3;
                            }
                            i_6590 = 0;;
                            'l4: while (i_6590 < q_6587) {
                                'c4: {
                                    u_6592 = (i64f(m::floor((((((x_6588 as f64) + f0_6608) + ((i_6590 as f64) * st_6607)) - L_6604) * iz_6606))) as f64);;
                                    if ((u_6592 < 0.0) || (u_6592 >= s_6570.w_.get())) {
                                        break 'c4;
                                    }
                                    if (flip_6580 != 0) {
                                        u_6592 = ((s_6570.w_.get() - 1.0) - u_6592);;
                                    }
                                    k_6594 = (((v_6593 as f64) * s_6570.w_.get()) + u_6592);;
                                    if !(s_6570.m_.r().getif(k_6594) != 0) {
                                        break 'c4;
                                    }
                                    l_6595 = (i32f((((((((s_6570.a_.r().getf(k_6594) * D_6574) + ((s_6570.b_.r().getf(k_6594) + 0.12) * U_6575)) + ((s_6570.n_.r().getf(k_6594) + 0.32) * N_6576)) - dim_6577) - SH_6603.get((x_6588 + (i32i(y_6589) >> (1 & 31))))) * 10.0) + 0.5)) | i32i(0));;
                                    if (l_6595 < 0) {
                                        l_6595 = 0;;
                                    }
                                    if (l_6595 > 19) {
                                        l_6595 = 19;;
                                    }
                                    o_6596 = (((s_6570.m_.r().getif(k_6594) * 20) + l_6595) * 3);;
                                    r_6598 = (r_6598 + T_6602.get(o_6596));;
                                    g_6599 = (g_6599 + T_6602.get((o_6596 + 1)));;
                                    b_6600 = (b_6600 + T_6602.get((o_6596 + 2)));;
                                    n_6597 = n_6597 + 1.0;
                                }
                                i_6590 = i_6590 + 1;
                            }
                        }
                        j_6591 = j_6591 + 1;
                    }
                    if !tr(n_6597) {
                        break 'c2;
                    }
                    r_6598 = (r_6598 / n_6597);;
                    g_6599 = (g_6599 / n_6597);;
                    b_6600 = (b_6600 / n_6597);;
                    if (ha_6579 > 0.01) {
                        r_6598 = (r_6598 + ((hc_6578.get(0) - r_6598) * ha_6579));;
                        g_6599 = (g_6599 + ((hc_6578.get(1) - g_6599) * ha_6579));;
                        b_6600 = (b_6600 + ((hc_6578.get(2) - b_6600) * ha_6579));;
                    }
                    n_6597 = (n_6597 / ((q_6587 * q_6587) as f64));;
                    k_3_9602 = (((y_6589 * 128) + x_6588) * 3);;
                    { let t0 = k_3_9602; let t1 = F_6601.geti(t0); let t2 = ((t1 as f64) + ((r_6598 - (F_6601.geti(k_3_9602) as f64)) * n_6597)); F_6601.set(t0, t2);  };
                    { let t3 = (k_3_9602 + 1); let t4 = F_6601.geti(t3); let t5 = ((t4 as f64) + ((g_6599 - (F_6601.geti((k_3_9602 + 1)) as f64)) * n_6597)); F_6601.set(t3, t5);  };
                    { let t6 = (k_3_9602 + 2); let t7 = F_6601.geti(t6); let t8 = ((t7 as f64) + ((b_6600 - (F_6601.geti((k_3_9602 + 2)) as f64)) * n_6597)); F_6601.set(t6, t8);  };
                }
                x_6588 = x_6588 + 1;
            }
            y_6589 = y_6589 + 1;
        }
    }

    fn f_lightDir_988(&self, S_6981: &R<S4>, z_6982: f64, sx_6983: f64, sy_6984: f64) {
        let mut x_6985: f64 = f64::NAN;
        let mut y_6986: f64 = f64::NAN;
        let mut d_6987: f64 = f64::NAN;
        let mut r_6988: f64 = f64::NAN;
        let mut L_6989: Ta<f64> = <Ta<f64>>::u();
        x_6985 = (sx_6983 - 35.0);
        y_6986 = (sy_6984 - 35.0);
        d_6987 = { let t0 = m::sqrt(((x_6985 * x_6985) + (y_6986 * y_6986))); if tr(t0) { t0 } else { 1.0 } };
        r_6988 = m::sqrt((1.0 - (z_6982 * z_6982)));
        L_6989 = S_6981.L_.get();
        if (d_6987 < 6.0) {
            x_6985 = 0.8;;
            y_6986 = (-0.6);;
            d_6987 = 1.0;;
        }
        x_6985 = (x_6985 / d_6987);;
        y_6986 = (y_6986 / d_6987);;
        L_6989.set(0, (x_6985 * r_6988));;
        L_6989.set(1, (y_6986 * r_6988));;
        L_6989.set(2, z_6982);;
        L_6989.set(3, x_6985);;
        L_6989.set(4, y_6986);;
        S_6981.LR_.set([x_6985, y_6986, m::max(0.15, z_6982)]);;
    }

    fn f_planetPx_949(&self, S_6429: &R<S4>, A_6430: &Arr<f64>, B_6431: &Arr<f64>, D2_6432: &Arr<f64>, cl_6433: &Arr<f64>, sh_6434: &Arr<f64>, lx_6435: f64, ly_6436: f64, lz_6437: f64, rot_6438: f64, rot2_6439: f64, thr_6440: f64, soft_6441: f64, cyc_6442: f64, amb_6443: f64, rim_6444: f64) {
        let mut i_6445: i64 = 0;
        let mut j_6446: i64 = 0;
        let mut n_6447: i64 = 0;
        let mut F_6448: Ta<u8> = <Ta<u8>>::u();
        let mut T_6449: Ta<f32> = <Ta<f32>>::u();
        let mut V_6450: Ta<f32> = <Ta<f32>>::u();
        let mut u_6451: f64 = f64::NAN;
        let mut v_6452: f64 = f64::NAN;
        let mut m_6453: f64 = f64::NAN;
        let mut w_6454: f64 = f64::NAN;
        let mut q_6455: f64 = f64::NAN;
        let mut r_6456: f64 = f64::NAN;
        let mut g_6457: f64 = f64::NAN;
        let mut b_6458: f64 = f64::NAN;
        let mut c_6459: Arr<f64> = <Arr<f64>>::u();
        let mut s_6460: f64 = f64::NAN;
        let mut d_6461: f64 = f64::NAN;
        let mut a_6462: f64 = f64::NAN;
        let mut x_6463: i64 = 0;
        let mut R1_6464: i64 = 0;
        let mut f_6465: f64 = f64::NAN;
        let mut R2_6466: i64 = 0;
        let mut f2_6467: f64 = f64::NAN;
        let mut N_6468: Arr<f64> = <Arr<f64>>::u();
        let mut k_6469: i64 = 0;
        let mut t_6470: f64 = f64::NAN;
        let mut sd_6471: bool = false;
        let mut x_2_9524: i64 = 0;
        let mut k_2_9526: i64 = 0;
        let mut k_3_9527: f64 = f64::NAN;
        let mut q_2_9531: f64 = f64::NAN;
        let mut q_3_9532: f64 = f64::NAN;
        let mut q_4_9533: f64 = f64::NAN;
        let mut c_2_9535: Arr<f64> = <Arr<f64>>::u();
        let mut r_2_9537: f64 = f64::NAN;
        let mut g_2_9539: f64 = f64::NAN;
        let mut b_2_9541: f64 = f64::NAN;
        let mut s_2_9543: f64 = f64::NAN;
        let mut s_3_9544: f64 = f64::NAN;
        let mut d_3_9547: f64 = f64::NAN;
        let mut a_2_9548: f64 = f64::NAN;
        let mut a_4_9550: f64 = f64::NAN;
        let mut a_5_9551: f64 = f64::NAN;
        let mut a_6_9552: f64 = f64::NAN;
        let mut a_7_9553: f64 = f64::NAN;
        let mut a_8_9554: f64 = f64::NAN;
        let mut a_9_9555: f64 = f64::NAN;
        n_6447 = S_6429.pi_.r().len();
        F_6448 = self.g_fb_5.clone();
        T_6449 = S_6429.pl_.get();
        V_6450 = S_6429.cn_.get();
        R1_6464 = (i32f(rot_6438) | i32i(0));
        f_6465 = (rot_6438 - (R1_6464 as f64));
        R2_6466 = (i32f(rot2_6439) | i32i(0));
        f2_6467 = (rot2_6439 - (R2_6466 as f64));
        N_6468 = S_6429.pn_.get();
        t_6470 = (S_6429.d[3].get() * 0.16);
        sd_6471 = (S_6429.d[13].get() > 0.98);
        i_6445 = 0;;
        'l1: while (i_6445 < n_6447) {
            'c1: {
                j_6446 = (i_6445 * 3);;
                if (sd_6471 && ((i32f(S_6429.pi_.r().get(i_6445)) & i32i(127)) < 17)) {
                    break 'c1;
                }
                u_6451 = S_6429.pu_.r().get(i_6445);;
                v_6452 = S_6429.pv_.r().get(i_6445);;
                x_6463 = i32i(i32i((i32f(((v_6452 * 2.0) + 9.0)) & i32i(63))) << (8 & 31));;
                k_6469 = (i32f((u_6451 + (R1_6464 as f64))) | i32i(0));;
                m_6453 = ((T_6449.get((x_6463 + (i32i(k_6469) & i32i(255)))) * (1.0 - f_6465)) + (T_6449.get((x_6463 + (i32i((k_6469 + 1)) & i32i(255)))) * f_6465));;
                w_6454 = (v_6452 + (((m_6453 - 0.5) * 5.0) * S_6429.pq_.r().get(i_6445)));;
                q_6455 = (((w_6454 + 1.0) / 5.0) % 6.0);;
                if (q_6455 < 0.0) {
                    q_6455 = (q_6455 + 6.0);;
                }
                if (v_6452 < 14.0) {
                    q_6455 = 0.0;;
                }
                c_6459 = (if (q_6455 < 1.6) { A_6430.clone() } else { (if (q_6455 < 2.7) { B_6431.clone() } else { (if (q_6455 < 3.7) { D2_6432.clone() } else { (if (q_6455 < 4.6) { B_6431.clone() } else { (if (q_6455 < 5.3) { A_6430.clone() } else { D2_6432.clone() }) }) }) }) });;
                r_6456 = c_6459.get(0);;
                g_6457 = c_6459.get(1);;
                b_6458 = c_6459.get(2);;
                if ((S_6429.d[32].get() > 2.0) && (v_6452 < (S_6429.d[32].get() + ((m_6453 - 0.5) * 9.0)))) {
                    r_6456 = ((r_6456 * 0.12) + (cl_6433.get(0) * 0.88));;
                    g_6457 = ((g_6457 * 0.12) + (cl_6433.get(1) * 0.88));;
                    b_6458 = ((b_6458 * 0.12) + (cl_6433.get(2) * 0.88));;
                }
                x_2_9524 = i32i(i32i((i32f(((v_6452 * 2.3) + 5.0)) & i32i(63))) << (8 & 31));;
                k_2_9526 = (i32f(((u_6451 * 0.8) + (R2_6466 as f64))) | i32i(0));;
                s_6460 = ((V_6450.get((x_2_9524 + (i32i(k_2_9526) & i32i(255)))) * (1.0 - f2_6467)) + (V_6450.get((x_2_9524 + (i32i((k_2_9526 + 1)) & i32i(255)))) * f2_6467));;
                if (cyc_6442 > 0.01) {
                    d_6461 = S_6429.cy_.r().get((i_6445 * 2));;
                    a_6462 = S_6429.cy_.r().get(((i_6445 * 2) + 1));;
                    if (d_6461 < 1.7) {
                        q_2_9531 = (0.5 + (0.5 * m::sin((((a_6462 * 2.0) - (3.6 * m::log((d_6461 + 0.05)))) + (t_6470 * 2.0)))));;
                        q_3_9532 = (if (d_6461 < 0.1) { 0.1 } else { (if (d_6461 < 0.42) { 1.0 } else { (if (d_6461 > 1.1) { ((q_2_9531 * (1.7 - d_6461)) / 0.6) } else { q_2_9531 }) }) });;
                        q_4_9533 = (if (q_3_9532 > 0.62) { 1.05 } else { (if (q_3_9532 > 0.36) { 0.75 } else { 0.1 }) });;
                        a_2_9548 = (if (d_6461 < 1.25) { cyc_6442 } else { ((cyc_6442 * (1.7 - d_6461)) / 0.45) });;
                        s_6460 = (s_6460 + ((q_4_9533 - s_6460) * a_2_9548));;
                    }
                }
                a_4_9550 = (((s_6460 * S_6429.pq_.r().get(i_6445)) + (0.35 * (1.0 - S_6429.pq_.r().get(i_6445)))) - thr_6440);;
                if (a_4_9550 > 0.0) {
                    a_5_9551 = (if (a_4_9550 > 0.16) { 1.0 } else { (if (a_4_9550 > 0.05) { 0.78 } else { 0.5 }) });;
                    a_6_9552 = ((a_5_9551 * (1.0 - soft_6441)) + (soft_6441 * (0.5 + (a_5_9551 * 0.45))));;
                    r_6456 = (r_6456 + ((cl_6433.get(0) - r_6456) * a_6_9552));;
                    g_6457 = (g_6457 + ((cl_6433.get(1) - g_6457) * a_6_9552));;
                    b_6458 = (b_6458 + ((cl_6433.get(2) - b_6458) * a_6_9552));;
                }
                d_3_9547 = (((N_6468.get(j_6446) * lx_6435) + (N_6468.get((j_6446 + 1)) * ly_6436)) + (N_6468.get((j_6446 + 2)) * lz_6437));;
                s_2_9543 = ((d_3_9547 * 1.15) + 0.4);;
                if (s_2_9543 > 1.0) {
                    s_2_9543 = 1.0;;
                }
                if (s_2_9543 < 0.0) {
                    s_2_9543 = 0.0;;
                }
                s_3_9544 = ((i64f(m::floor(((s_2_9543 * 6.0) + 0.4))) as f64) / 6.0);;
                if (S_6429.d[37].get() > 0.0) {
                    s_3_9544 = (s_3_9544 * (1.0 - (0.3 * S_6429.d[37].get())));;
                }
                if (s_3_9544 < amb_6443) {
                    s_3_9544 = amb_6443;;
                }
                if (s_3_9544 > 1.0) {
                    s_3_9544 = 1.0;;
                }
                r_2_9537 = (sh_6434.get(0) + ((r_6456 - sh_6434.get(0)) * s_3_9544));;
                g_2_9539 = (sh_6434.get(1) + ((g_6457 - sh_6434.get(1)) * s_3_9544));;
                b_2_9541 = (sh_6434.get(2) + ((b_6458 - sh_6434.get(2)) * s_3_9544));;
                if ((rim_6444 > 0.02) && (N_6468.get((j_6446 + 2)) < 0.36)) {
                    a_7_9553 = ((((N_6468.get(j_6446) * lx_6435) + (N_6468.get((j_6446 + 1)) * ly_6436)) * 1.25) - 0.28);;
                    if (a_7_9553 > 0.0) {
                        a_8_9554 = (((m::min(1.0, (a_7_9553 * 1.6)) * rim_6444) * (if (N_6468.get((j_6446 + 1)) > 0.15) { m::max(0.25, (1.0 - ((N_6468.get((j_6446 + 1)) - 0.15) * 2.0))) } else { 1.0 })) * (if (N_6468.get((j_6446 + 2)) < 0.2) { 1.0 } else { 0.5 }));;
                        c_2_9535 = S_6429.edg_.get();;
                        r_2_9537 = (r_2_9537 + ((c_2_9535.get(0) - r_2_9537) * a_8_9554));;
                        g_2_9539 = (g_2_9539 + ((c_2_9535.get(1) - g_2_9539) * a_8_9554));;
                        b_2_9541 = (b_2_9541 + ((c_2_9535.get(2) - b_2_9541) * a_8_9554));;
                    }
                }
                a_9_9555 = S_6429.pc_.r().get(i_6445);;
                k_3_9527 = (S_6429.pi_.r().get(i_6445) * 3.0);;
                { let t0 = k_3_9527; let t1 = F_6448.getif(t0); let t2 = ((t1 as f64) + ((r_2_9537 - (F_6448.getif(k_3_9527) as f64)) * a_9_9555)); F_6448.setf(t0, t2);  };
                { let t3 = (k_3_9527 + 1.0); let t4 = F_6448.getif(t3); let t5 = ((t4 as f64) + ((g_2_9539 - (F_6448.getif((k_3_9527 + 1.0)) as f64)) * a_9_9555)); F_6448.setf(t3, t5);  };
                { let t6 = (k_3_9527 + 2.0); let t7 = F_6448.getif(t6); let t8 = ((t7 as f64) + ((b_2_9541 - (F_6448.getif((k_3_9527 + 2.0)) as f64)) * a_9_9555)); F_6448.setf(t6, t8);  };
            }
            i_6445 = i_6445 + 1;
        }
    }

    fn f_airPx_951(&self, S_6483: &R<S4>, c_6484: &Arr<f64>, a_6485: f64, lx_6486: f64, ly_6487: f64, base_6488: f64) {
        let mut i_6489: i64 = 0;
        let mut q_6490: [f64; 4] = <[f64; 4]>::u();
        let mut k_6491: f64 = f64::NAN;
        let mut p_6492: f64 = f64::NAN;
        let mut F_6493: Ta<u8> = <Ta<u8>>::u();
        let mut L_6494: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut k_2_9560: f64 = f64::NAN;
        F_6493 = self.g_fb_5.clone();
        L_6494 = S_6483.at_.get();
        i_6489 = 0;;
        'l1: while (i_6489 < L_6494.len()) {
            'c1: {
                q_6490 = L_6494.get(i_6489);;
                if (q_6490[1] > 6.0) {
                    break 'c1;
                }
                k_6491 = ((q_6490[2] * lx_6486) + (q_6490[3] * ly_6487));;
                k_2_9560 = (base_6488 + ((1.0 - base_6488) * self.f_clamp_2_0(((k_6491 * 1.3) - 0.1), 0, 1)));;
                k_2_9560 = (k_2_9560 * (a_6485 * (if (q_6490[1] < 1.6) { 0.85 } else { (if (q_6490[1] < 3.2) { 0.5 } else { 0.24 }) })));;
                if (k_2_9560 < 0.02) {
                    break 'c1;
                }
                p_6492 = (q_6490[0] * 3.0);;
                { let t0 = p_6492; let t1 = F_6493.getif(t0); let t2 = ((t1 as f64) + ((c_6484.get(0) - (F_6493.getif(p_6492) as f64)) * k_2_9560)); F_6493.setf(t0, t2);  };
                { let t3 = (p_6492 + 1.0); let t4 = F_6493.getif(t3); let t5 = ((t4 as f64) + ((c_6484.get(1) - (F_6493.getif((p_6492 + 1.0)) as f64)) * k_2_9560)); F_6493.setf(t3, t5);  };
                { let t6 = (p_6492 + 2.0); let t7 = F_6493.getif(t6); let t8 = ((t7 as f64) + ((c_6484.get(2) - (F_6493.getif((p_6492 + 2.0)) as f64)) * k_2_9560)); F_6493.setf(t6, t8);  };
            }
            i_6489 = i_6489 + 1;
        }
    }

    fn f_rimPx_950(&self, S_6472: &R<S4>, c_6473: &Arr<f64>, a_6474: f64, lx_6475: f64, ly_6476: f64) {
        let mut i_6477: i64 = 0;
        let mut q_6478: [f64; 4] = <[f64; 4]>::u();
        let mut k_6479: f64 = f64::NAN;
        let mut p_6480: f64 = f64::NAN;
        let mut F_6481: Ta<u8> = <Ta<u8>>::u();
        let mut L_6482: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        F_6481 = self.g_fb_5.clone();
        L_6482 = S_6472.rm_.get();
        i_6477 = 0;;
        'l1: while (i_6477 < L_6482.len()) {
            q_6478 = L_6482.get(i_6477);;
            k_6479 = ((m::min(1.0, a_6474) * q_6478[1]) * (0.68 + (0.3 * ((q_6478[2] * lx_6475) + (q_6478[3] * ly_6476)))));;
            p_6480 = (q_6478[0] * 3.0);;
            { let t0 = p_6480; let t1 = F_6481.getif(t0); let t2 = ((t1 as f64) + ((c_6473.get(0) - (F_6481.getif(p_6480) as f64)) * k_6479)); F_6481.setf(t0, t2);  };
            { let t3 = (p_6480 + 1.0); let t4 = F_6481.getif(t3); let t5 = ((t4 as f64) + ((c_6473.get(1) - (F_6481.getif((p_6480 + 1.0)) as f64)) * k_6479)); F_6481.setf(t3, t5);  };
            { let t6 = (p_6480 + 2.0); let t7 = F_6481.getif(t6); let t8 = ((t7 as f64) + ((c_6473.get(2) - (F_6481.getif((p_6480 + 2.0)) as f64)) * k_6479)); F_6481.setf(t6, t8);  };
            i_6477 = i_6477 + 1;
        }
    }

    fn f_auroraPx_952(&self, S_6495: &R<S4>, a_6496: f64, c1_6497: &Arr<f64>, c2_6498: &Arr<f64>) {
        let mut i_6499: i64 = 0;
        let mut k_6500: f64 = f64::NAN;
        let mut q_6501: f64 = f64::NAN;
        let mut p_6502: f64 = f64::NAN;
        let mut F_6503: Ta<u8> = <Ta<u8>>::u();
        let mut n_6504: i64 = 0;
        let mut T_6505: Ta<f32> = <Ta<f32>>::u();
        let mut t_6506: f64 = f64::NAN;
        let mut u_6507: i64 = 0;
        let mut f_6508: f64 = f64::NAN;
        let mut u_2_9564: Arr<f64> = <Arr<f64>>::u();
        let mut k_2_9566: f64 = f64::NAN;
        F_6503 = self.g_fb_5.clone();
        n_6504 = S_6495.pi_.r().len();
        T_6505 = S_6495.fi_.get();
        t_6506 = (S_6495.d[3].get() * 5.0);
        f_6508 = (t_6506 - ((i32f(t_6506) | i32i(0)) as f64));;
        i_6499 = 0;;
        'l1: while (i_6499 < n_6504) {
            'c1: {
                q_6501 = S_6495.pa_.r().get(i_6499);;
                if (q_6501 < 0.05) {
                    break 'c1;
                }
                u_6507 = (i32f(((S_6495.pu_.r().get(i_6499) * 1.5) + t_6506)) | i32i(0));;
                k_6500 = ((T_6505.get((i32i(i32i(11) << (8 & 31)) + (i32i(u_6507) & i32i(255)))) * (1.0 - f_6508)) + (T_6505.get((i32i(i32i(11) << (8 & 31)) + (i32i((u_6507 + 1)) & i32i(255)))) * f_6508));;
                k_2_9566 = ((a_6496 * q_6501) * (0.8 + (0.7 * self.f_smooth01_150(k_6500, 0.25, 0.7))));;
                if (k_2_9566 > 1.0) {
                    k_2_9566 = 1.0;;
                }
                p_6502 = (S_6495.pi_.r().get(i_6499) * 3.0);;
                u_2_9564 = (if (q_6501 > 0.7) { c1_6497.clone() } else { c2_6498.clone() });;
                { let t0 = p_6502; let t1 = F_6503.getif(t0); let t2 = ((t1 as f64) + ((u_2_9564.get(0) - (F_6503.getif(p_6502) as f64)) * k_2_9566)); F_6503.setf(t0, t2);  };
                { let t3 = (p_6502 + 1.0); let t4 = F_6503.getif(t3); let t5 = ((t4 as f64) + ((u_2_9564.get(1) - (F_6503.getif((p_6502 + 1.0)) as f64)) * k_2_9566)); F_6503.setf(t3, t5);  };
                { let t6 = (p_6502 + 2.0); let t7 = F_6503.getif(t6); let t8 = ((t7 as f64) + ((u_2_9564.get(2) - (F_6503.getif((p_6502 + 2.0)) as f64)) * k_2_9566)); F_6503.setf(t6, t8);  };
            }
            i_6499 = i_6499 + 1;
        }
    }

    fn f_flashPx_953(&self, S_6509: &R<S4>, a_6510: f64, q_6511: [f64; 2]) {
        let mut x_6512: f64 = f64::NAN;
        let mut y_6513: f64 = f64::NAN;
        let mut d_6514: f64 = f64::NAN;
        let mut p_6515: f64 = f64::NAN;
        let mut F_6516: Ta<u8> = <Ta<u8>>::u();
        let mut k_6517: f64 = f64::NAN;
        F_6516 = self.g_fb_5.clone();
        y_6513 = (q_6511[1] - 11.0);;
        'l1: while (y_6513 < (q_6511[1] + 12.0)) {
            x_6512 = (q_6511[0] - 15.0);;
            'l2: while (x_6512 < (q_6511[0] + 16.0)) {
                'c2: {
                    d_6514 = ((1.0 - (m::sqrt(((((x_6512 - q_6511[0]) * (x_6512 - q_6511[0])) * 0.5) + ((y_6513 - q_6511[1]) * (y_6513 - q_6511[1])))) / 11.0)) + ((S_6509.fi_.r().get((i32i(i32i((i32f((y_6513 * 3.0)) & i32i(63))) << (8 & 31)) + (i32f((x_6512 * 5.0)) & i32i(255)))) - 0.5) * 0.5));;
                    if ((((d_6514 <= 0.0) || (y_6513 > 63.0)) || (x_6512 < 0.0)) || ((((x_6512 - 35.0) * (x_6512 - 35.0)) + ((y_6513 - 35.0) * (y_6513 - 35.0))) > ((24 * 24) as f64))) {
                        break 'c2;
                    }
                    p_6515 = (((y_6513 * 128.0) + x_6512) * 3.0);;
                    k_6517 = (a_6510 * (if (d_6514 > 0.5) { 1.0 } else { (if (d_6514 > 0.22) { 0.72 } else { 0.38 }) }));;
                    { let t0 = p_6515; let t1 = F_6516.getif(t0); let t2 = ((t1 as f64) + (((250 - F_6516.getif(p_6515)) as f64) * k_6517)); F_6516.setf(t0, t2);  };
                    { let t3 = (p_6515 + 1.0); let t4 = F_6516.getif(t3); let t5 = ((t4 as f64) + (((240 - F_6516.getif((p_6515 + 1.0))) as f64) * k_6517)); F_6516.setf(t3, t5);  };
                    { let t6 = (p_6515 + 2.0); let t7 = F_6516.getif(t6); let t8 = ((t7 as f64) + (((255 - F_6516.getif((p_6515 + 2.0))) as f64) * k_6517)); F_6516.setf(t6, t8);  };
                }
                x_6512 = x_6512 + 1.0;
            }
            y_6513 = y_6513 + 1.0;
        }
    }

    fn f_rockLut_879(&self, lit_6028: &Arr<f64>, mid_6029: &Arr<f64>, dk_6030: &Arr<f64>) -> Arr<Arr<f64>> {
        let mut o_6031: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut i_6032: i64 = 0;
        let mut t_6033: f64 = f64::NAN;
        o_6031 = Arr::<Arr<f64>>::of(vec![]);
        Arr::of([0.0, 0.28].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut d_6034: f64 = b0_;         let mut c_6035: Arr<f64> = <Arr<f64>>::u();
        i_6032 = 0;;
        'l1: while (i_6032 < 6) {
            t_6033 = ((i_6032 as f64) / 5.0);;
            c_6035 = (if (t_6033 < 0.5) { self.f_mixLab_14(&dk_6030, &mid_6029, (t_6033 * 2.0)) } else { self.f_mixLab_14(&mid_6029, &lit_6028, ((t_6033 * 2.0) - 1.0)) });
            let _ = o_6031.clone().push((if tr(d_6034) { self.f_mix_4(&c_6035, &dk_6030, d_6034) } else { c_6035.clone() }));
            i_6032 = i_6032 + 1;
        }
 });
        return o_6031.clone();
    }

    fn f_clamp_2_3(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_tri3_878(&self, a_6014: [f64; 3], b_6015: [f64; 3], c_6016: [f64; 3], col_6017: &Arr<f64>) {
        let mut y0_6018: i64 = 0;
        let mut y1_6019: i64 = 0;
        let mut y_6020: i64 = 0;
        let mut E_6021: Arr<Arr<[f64; 3]>> = <Arr<Arr<[f64; 3]>>>::u();
        let mut i_6022: i64 = 0;
        let mut lo_6023: f64 = f64::NAN;
        let mut hi_6024: f64 = f64::NAN;
        let mut p_6025: [f64; 3] = <[f64; 3]>::u();
        let mut q_6026: [f64; 3] = <[f64; 3]>::u();
        let mut x_6027: f64 = f64::NAN;
        let mut i_2_9368: i64 = 0;
        y0_6018 = 0.max(i64f(m::ceil((m::min(m::min(a_6014[1], b_6015[1]), c_6016[1]) - 0.5))));
        y1_6019 = (64 - 1).min(i64f(m::floor((m::max(m::max(a_6014[1], b_6015[1]), c_6016[1]) + 0.5))));
        E_6021 = Arr::<Arr<[f64; 3]>>::of(vec![Arr::<[f64; 3]>::of(vec![a_6014, b_6015]), Arr::<[f64; 3]>::of(vec![b_6015, c_6016]), Arr::<[f64; 3]>::of(vec![c_6016, a_6014])]);
        y_6020 = y0_6018;;
        'l1: while (y_6020 <= y1_6019) {
            lo_6023 = 999.0;
            hi_6024 = -999.0;
            i_6022 = 0;;
            'l2: while (i_6022 < 3) {
                'c2: {
                    p_6025 = E_6021.at(i_6022).get(0);
                    q_6026 = E_6021.at(i_6022).get(1);
                    if ((p_6025[1] <= (y_6020 as f64)) == (q_6026[1] <= (y_6020 as f64))) {
                        break 'c2;
                    }
                    x_6027 = (p_6025[0] + ((((y_6020 as f64) - p_6025[1]) / (q_6026[1] - p_6025[1])) * (q_6026[0] - p_6025[0])));
                    if (x_6027 < lo_6023) {
                        lo_6023 = x_6027;;
                    }
                    if (x_6027 > hi_6024) {
                        hi_6024 = x_6027;;
                    }
                }
                i_6022 = i_6022 + 1;
            }
            if (hi_6024 >= lo_6023) {
                i_2_9368 = i64f(m::round(lo_6023));;
                'l3: while (i_2_9368 <= i64f(m::round(hi_6024))) {
                    self.f_px_20_1(i_2_9368, y_6020, &col_6017, f64::NAN);
                    i_2_9368 = i_2_9368 + 1;
                }
            }
            y_6020 = y_6020 + 1;
        }
    }

    fn f_drawRock_874(&self, m_5977: &R<S15>, cx_5978: f64, cy_5979: f64, r_5980: f64, ax_5981: f64, ay_5982: f64, L_5983: [f64; 3], lut_5984: &Arr<Arr<f64>>) {
        let mut ca_5985: f64 = f64::NAN;
        let mut sa_5986: f64 = f64::NAN;
        let mut cb_5987: f64 = f64::NAN;
        let mut sb_5988: f64 = f64::NAN;
        let mut T_5989: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut O_5990: Arr<R<S24>> = <Arr<R<S24>>>::u();
        let mut i_5991: i64 = 0;
        let mut l_5992: f64 = f64::NAN;
        let mut a_5993: [f64; 3] = <[f64; 3]>::u();
        let mut b_5994: [f64; 3] = <[f64; 3]>::u();
        let mut c_5995: [f64; 3] = <[f64; 3]>::u();
        let mut ux_5996: f64 = f64::NAN;
        let mut uy_5997: f64 = f64::NAN;
        let mut uz_5998: f64 = f64::NAN;
        let mut vx_5999: f64 = f64::NAN;
        let mut vy_6000: f64 = f64::NAN;
        let mut vz_6001: f64 = f64::NAN;
        let mut nx_6002: f64 = f64::NAN;
        let mut ny_6003: f64 = f64::NAN;
        let mut nz_6004: f64 = f64::NAN;
        let mut s_6005: i64 = 0;
        let mut nl_6006: f64 = f64::NAN;
        ca_5985 = m::cos(ax_5981);
        sa_5986 = m::sin(ax_5981);
        cb_5987 = m::cos(ay_5982);
        sb_5988 = m::sin(ay_5982);
        T_5989 = m_5977.v_.get().map(|b0_: [f64; 3], b1_: i64| -> [f64; 3] { let mut v_6007: [f64; 3] = b0_;         let mut x_6008: f64 = f64::NAN;
        let mut z_6009: f64 = f64::NAN;
        let mut y_6010: f64 = f64::NAN;
        let mut z_2_9365: f64 = f64::NAN;
        x_6008 = ((v_6007[0] * cb_5987) + (v_6007[2] * sb_5988));
        z_6009 = (((-(v_6007[0])) * sb_5988) + (v_6007[2] * cb_5987));
        y_6010 = ((v_6007[1] * ca_5985) - (z_6009 * sa_5986));
        z_2_9365 = ((v_6007[1] * sa_5986) + (z_6009 * ca_5985));;
        return [(cx_5978 + (x_6008 * r_5980)), (cy_5979 + (y_6010 * r_5980)), (z_2_9365 * r_5980)];
 });
        O_5990 = Arr::<R<S24>>::of(vec![]);
        l_5992 = m::sqrt((((L_5983[0] * L_5983[0]) + (L_5983[1] * L_5983[1])) + (L_5983[2] * L_5983[2])));
        i_5991 = 0;;
        'l1: while (i_5991 < m_5977.f_.r().len()) {
            'c1: {
                a_5993 = T_5989.getf(m_5977.f_.r().at(i_5991)[0]);
                b_5994 = T_5989.getf(m_5977.f_.r().at(i_5991)[1]);
                c_5995 = T_5989.getf(m_5977.f_.r().at(i_5991)[2]);
                ux_5996 = (b_5994[0] - a_5993[0]);
                uy_5997 = (b_5994[1] - a_5993[1]);
                uz_5998 = (b_5994[2] - a_5993[2]);
                vx_5999 = (c_5995[0] - a_5993[0]);
                vy_6000 = (c_5995[1] - a_5993[1]);
                vz_6001 = (c_5995[2] - a_5993[2]);
                nx_6002 = ((uy_5997 * vz_6001) - (uz_5998 * vy_6000));
                ny_6003 = ((uz_5998 * vx_5999) - (ux_5996 * vz_6001));
                nz_6004 = ((ux_5996 * vy_6000) - (uy_5997 * vx_5999));
                if ((nz_6004 * ((if (((((a_5993[0] - cx_5978) * nx_6002) + ((a_5993[1] - cy_5979) * ny_6003)) + (a_5993[2] * nz_6004)) > 0.0) { 1 } else { (-1) }) as f64)) <= 0.0) {
                    break 'c1;
                }
                s_6005 = (if (nz_6004 < 0.0) { (-1) } else { 1 });
                nl_6006 = { let t0 = m::sqrt((((nx_6002 * nx_6002) + (ny_6003 * ny_6003)) + (nz_6004 * nz_6004))); if tr(t0) { t0 } else { 1.0 } };
                let _ = O_5990.clone().push(R::new(S24 { _0_: Cell::new(((a_5993[2] + b_5994[2]) + c_5995[2])), _1_: Cell::new(a_5993), _2_: Cell::new(b_5994), _3_: Cell::new(c_5995), _4_: Cell::new(((self.f_clamp_2_3(i64f(m::floor((((((((((nx_6002 * L_5983[0]) + (ny_6003 * L_5983[1])) + (nz_6004 * L_5983[2])) * (s_6005 as f64)) / nl_6006) / l_5992) * 0.95) + 0.3) * 6.0))), 0, 5) as f64) + (m_5977.c_.r().get(i_5991) * 6.0))) }));
            }
            i_5991 = i_5991 + 1;
        }
        let _ = O_5990.clone().sort(|b0_: R<S24>, b1_: R<S24>| -> f64 { let mut p_6011: R<S24> = b0_; let mut q_6012: R<S24> = b1_;         return (p_6011._0_.get() - q_6012._0_.get());
 });
        O_5990.clone().for_each(|b0_: R<S24>, b1_: i64| { let mut o_6013: R<S24> = b0_;         self.f_tri3_878(o_6013._1_.get(), o_6013._2_.get(), o_6013._3_.get(), &lut_5984.getf(o_6013._4_.get()));
 });
    }

    fn f_flameL_991(&self, x_7017: f64, y_7018: f64, n_7019: f64) {
        let mut i_7020: i64 = 0;
        i_7020 = 0;
        'l1: while ((i_7020 as f64) < n_7019) {
            self.f_px_20_0((x_7017 + (i_7020 as f64)), y_7018, &(if (i_7020 < 2) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![136.0, 212.0, 255.0]) }), (1.0 - ((i_7020 as f64) / n_7019)));
            if ((i_7020 as f64) < (n_7019 * 0.5)) {
                self.f_px_20_0((x_7017 + (i_7020 as f64)), (y_7018 + 1.0), &Arr::of(vec![136.0, 212.0, 255.0]), 0.6);
            }
            i_7020 = i_7020 + 1;
        }
    }

    fn f_plasmaPx_954(&self, S_6518: &R<S4>, a_6519: f64, c1_6520: &Arr<f64>, c2_6521: &Arr<f64>, off_6522: f64) {
        let mut x_6523: i64 = 0;
        let mut y_6524: i64 = 0;
        let mut i_6525: i64 = 0;
        let mut m_6526: f64 = f64::NAN;
        let mut k_6527: f64 = f64::NAN;
        let mut c_6528: Arr<f64> = <Arr<f64>>::u();
        let mut F_6529: Ta<u8> = <Ta<u8>>::u();
        let mut o_6530: i64 = 0;
        let mut f_6531: f64 = f64::NAN;
        let mut u_6532: i64 = 0;
        let mut T_6533: Ta<f32> = <Ta<f32>>::u();
        let mut r_6534: i64 = 0;
        F_6529 = self.g_fb_5.clone();
        o_6530 = (i32f(off_6522) | i32i(0));
        f_6531 = (off_6522 - (o_6530 as f64));
        T_6533 = S_6518.oc_.get();
        y_6524 = 0;;
        'l1: while (y_6524 < 64) {
            x_6523 = 0;;
            'l2: while (x_6523 < 128) {
                'c2: {
                    i_6525 = ((y_6524 * 128) + x_6523);;
                    if !(S_6518.open_.r().geti(i_6525) != 0) {
                        break 'c2;
                    }
                    if ((S_6518.d[13].get() > 0.98) && (((x_6523 as f64) < (30.0 - ((y_6524 as f64) * 0.2))) || ((x_6523 as f64) > (68.0 + ((y_6524 as f64) * 0.24))))) {
                        break 'c2;
                    }
                    r_6534 = i32i(i32i((i32f((((((y_6524 as f64) * 1.25) - ((x_6523 as f64) * 0.55)) + 90.0) + S_6518.wav_.r().get(x_6523))) & i32i(63))) << (8 & 31));;
                    u_6532 = (x_6523 + o_6530);;
                    m_6526 = ((T_6533.get((r_6534 + (i32i(u_6532) & i32i(255)))) * (1.0 - f_6531)) + (T_6533.get((r_6534 + (i32i((u_6532 + 1)) & i32i(255)))) * f_6531));;
                    if (m_6526 < 0.56) {
                        break 'c2;
                    }
                    k_6527 = (a_6519 * (if (m_6526 > 0.78) { 0.72 } else { (if (m_6526 > 0.67) { 0.46 } else { 0.22 }) }));;
                    if ((x_6523 < 62) && (y_6524 < 18)) {
                        k_6527 = (k_6527 * 0.6);;
                    }
                    c_6528 = (if (m_6526 > 0.72) { c1_6520.clone() } else { c2_6521.clone() });;
                    i_6525 = (i_6525 * 3);;
                    { let t0 = i_6525; let t1 = F_6529.geti(t0); let t2 = ((t1 as f64) + ((c_6528.get(0) - (F_6529.geti(i_6525) as f64)) * k_6527)); F_6529.set(t0, t2);  };
                    { let t3 = (i_6525 + 1); let t4 = F_6529.geti(t3); let t5 = ((t4 as f64) + ((c_6528.get(1) - (F_6529.geti((i_6525 + 1)) as f64)) * k_6527)); F_6529.set(t3, t5);  };
                    { let t6 = (i_6525 + 2); let t7 = F_6529.geti(t6); let t8 = ((t7 as f64) + ((c_6528.get(2) - (F_6529.geti((i_6525 + 2)) as f64)) * k_6527)); F_6529.set(t6, t8);  };
                }
                x_6523 = x_6523 + 1;
            }
            y_6524 = y_6524 + 1;
        }
    }

    fn f_motes_983(&self, S_6907: &R<S4>, t_6908: f64, a_6909: f64, c_6910: &Arr<f64>, sp_6911: f64) {
        let mut i_6912: i64 = 0;
        let mut x_6913: f64 = f64::NAN;
        let mut y_6914: f64 = f64::NAN;
        let mut p_6915: f64 = f64::NAN;
        i_6912 = 0;;
        'l1: while (i_6912 < 34) {
            if (((i_6912 as f64) / 34.0) > a_6909) {
                return;
            }
            p_6915 = ((((t_6908 * sp_6911) * (0.7 + (0.6 * self.f_hsh_84_1(((i_6912 as f64) * 1.9))))) + self.f_hsh_84_1(((i_6912 as f64) * 4.1))) % 1.0);;
            x_6913 = (132.0 - (p_6915 * 145.0));;
            y_6914 = ((((self.f_hsh_84_1(((i_6912 as f64) * 8.3)) * 44.0) - 6.0) + (p_6915 * 22.0)) + (1.5 * m::sin(((p_6915 * 9.0) + (i_6912 as f64)))));;
            self.f_px_20_0(x_6913, y_6914, &c_6910, (if ((x_6913 < 62.0) && (y_6914 < 18.0)) { 0.45 } else { 0.95 }));
            self.f_px_20_0((x_6913 + 1.0), y_6914, &c_6910, 0.6);
            if ((i_6912 % 3) == 0) {
                self.f_px_20_0((x_6913 + 2.0), (y_6914 - 1.0), &c_6910, 0.4);
                self.f_px_20_0((x_6913 + 3.0), (y_6914 - 1.0), &c_6910, 0.25);
            }
            i_6912 = i_6912 + 1;
        }
    }

    fn f_even_974(&self, p_6812: &R<S22>, i_6813: i64) -> f64 {
        {  let t0 = p_6812.c_.get(); let t1 = (t0 + 1.0); p_6812.c_.set(t1);  };
        return ((((((i_6813 as f64) * 0.618034) + (p_6812.c_.get() * 0.754878)) + (0.05 * self.f_hsh_84_1((((i_6813 as f64) * 3.3) + p_6812.c_.get())))) % 1.0) * 156.0);
    }

    fn f_land_975(&self, S_6814: &R<S4>, p_6815: &R<S22>, i_6816: i64) -> f64 {
        let mut o_6817: R<S17> = <R<S17>>::u();
        let mut x_6818: f64 = f64::NAN;
        let mut y_6819: i64 = 0;
        let mut s_6820: R<S16> = <R<S16>>::u();
        let mut j_6821: i64 = 0;
        o_6817 = S_6814.dk_.get();
        if ((((p_6815.k_.get() == 2.0) && (S_6814.arm_.r().tool_.get() == 4.0)) && (S_6814.arm_.r().p_.get() > 0.3)) && (m::abs(((p_6815.x_.get() - 4.0) - S_6814.arm_.r().x_.get())) < (20.0 * S_6814.arm_.r().p_.get()))) {
            return (S_6814.arm_.r().y_.get() + 1.5);
        }
        if (p_6815.k_.get() < 2.0) {
            return 70.0;
        }
        x_6818 = (p_6815.x_.get() - ((if (p_6815.k_.get() == 2.0) { 9 } else { 0 }) as f64));;
        if (x_6818 > 104.0) {
            return ((if ((x_6818 < 117.0) && ((i_6816 % 2) != 0)) { 36 } else { 70 }) as f64);
        }
        if (o_6817.clone().some() && ((i_6816 % 5) < 3)) {
            s_6820 = o_6817.s_.get();;
            y_6819 = i64f(m::floor(((x_6818 - o_6817.x_.get()) + (s_6820.w_.get() / 2.0))));;
            if ((y_6819 >= 0) && ((y_6819 as f64) < s_6820.w_.get())) {
                j_6821 = 0;
                'l1: while ((j_6821 as f64) < s_6820.h_.get()) {
                    if (s_6820.m_.r().getif((((j_6821 as f64) * s_6820.w_.get()) + (y_6819 as f64))) != 0) {
                        return (((o_6817.y_.get() - (s_6820.h_.get() / 2.0)) + (j_6821 as f64)) - 0.5);
                    }
                    j_6821 = j_6821 + 1;
                }
            }
        }
        if ((x_6818 > 52.0) && ((i_6816 % 5) < 4)) {
            return 45.5;
        }
        return 70.0;
    }

    fn f_fallTick_973(&self, S_6802: &R<S4>, n_6803: i64, kind_6804: f64, dt_6805: f64, first_6806: bool, wnd_6807: f64) {
        let mut i_6808: i64 = 0;
        let mut p_6809: R<S22> = <R<S22>>::u();
        let mut P_6810: Arr<R<S22>> = <Arr<R<S22>>>::u();
        let mut o_6811: R<S17> = <R<S17>>::u();
        let mut i_3_9683: i64 = 0;
        P_6810 = S_6802.pt_.get();
        o_6811 = S_6802.dk_.get();
        'l1: while (P_6810.len() < 170) {
            i_6808 = P_6810.len();;
            let _ = P_6810.clone().push({ let t0: f64 = ((self.f_hsh_84_1(((i_6808 as f64) * 3.1)) * 150.0) + 1e-9); let t1: f64 = ((self.f_hsh_84_1(((i_6808 as f64) * 7.7)) * 66.0) + 1e-9); let t2: f64 = self.f_hsh_84_1(((i_6808 as f64) * 5.3)); let t3: f64 = kind_6804; let t4: f64 = 0.0; let t5: f64 = 0.0; let t6: f64 = 1e-9; let t7: f64 = 1e-9; let t8: f64 = 0.0; let t9: f64 = 60.5; R::new(S22 { x_: Cell::new(t0), y_: Cell::new(t1), z_: Cell::new(t2), k_: Cell::new(t3), on_: Cell::new(t4), c_: Cell::new(t5), vx_: Cell::new(t6), vy_: Cell::new(t7), b_: Cell::new(t8), g_: Cell::new(t9) }) });
        }
        i_3_9683 = 0;;
        'l2: while (i_3_9683 < 170) {
            'c2: {
                p_6809 = P_6810.get(i_3_9683);;
                if !tr(p_6809.on_.get()) {
                    if ((i_3_9683 >= n_6803) || (!first_6806 && (self.f_hsh_84_1((((i_3_9683 as f64) * 1.7) + (i64f(m::floor((S_6802.d[3].get() * 20.0))) as f64))) > 0.035))) {
                        break 'c2;
                    }
                    p_6809.on_.set(1.0);;
                    p_6809.k_.set(kind_6804);;
                    p_6809.b_.set(0.0);;
                    {  let t10 = self.f_even_974(&p_6809, i_3_9683); p_6809.x_.set(t10); };
                    {  let t11 = (if first_6806 { (self.f_hsh_84_1(((i_3_9683 as f64) * 7.7)) * 60.0) } else { (-2.0 - (p_6809.z_.get() * 14.0)) }); p_6809.y_.set(t11); };
                    {  let t12 = self.f_land_975(&S_6802, &p_6809, i_3_9683); p_6809.g_.set(t12); };
                }
                if (p_6809.k_.get() == 0.0) {
                    {  let t13 = p_6809.y_.get(); let t14 = (t13 + ((64.0 + (20.0 * p_6809.z_.get())) * dt_6805)); p_6809.y_.set(t14);  };
                } else {
                    if (p_6809.k_.get() == 1.0) {
                        {  let t15 = p_6809.y_.get(); let t16 = (t15 + ((84.0 + (22.0 * p_6809.z_.get())) * dt_6805)); p_6809.y_.set(t16);  };
                    } else {
                        if (p_6809.k_.get() == 3.0) {
                            {  let t17 = p_6809.y_.get(); let t18 = (t17 + ((36.0 + (12.0 * p_6809.z_.get())) * dt_6805)); p_6809.y_.set(t18);  };
                            {  let t19 = p_6809.x_.get(); let t20 = (t19 - (6.0 * dt_6805)); p_6809.x_.set(t20);  };
                        } else {
                            if (p_6809.k_.get() == 4.0) {
                                {  let t21 = p_6809.y_.get(); let t22 = (t21 + ((6.0 + (5.0 * p_6809.z_.get())) * dt_6805)); p_6809.y_.set(t22);  };
                                {  let t23 = p_6809.x_.get(); let t24 = (t23 + (((m::sin(((S_6802.d[3].get() * 0.8) + (i_3_9683 as f64))) * 2.2) - 3.0) * dt_6805)); p_6809.x_.set(t24);  };
                            } else {
                                if !tr(p_6809.b_.get()) {
                                    {  let t25 = p_6809.y_.get(); let t26 = (t25 + (62.0 * dt_6805)); p_6809.y_.set(t26);  };
                                    {  let t27 = p_6809.x_.get(); let t28 = (t27 - (14.0 * dt_6805)); p_6809.x_.set(t28);  };
                                    if (p_6809.y_.get() >= p_6809.g_.get()) {
                                        p_6809.y_.set(p_6809.g_.get());;
                                        p_6809.b_.set(1.0);;
                                        p_6809.vy_.set((-17.0 - (15.0 * p_6809.z_.get())));;
                                        {  let t29 = (-10.0 + (22.0 * self.f_hsh_84_1(((i_3_9683 as f64) * 2.9)))); p_6809.vx_.set(t29); };
                                    }
                                } else {
                                    {  let t30 = p_6809.vy_.get(); let t31 = (t30 + (74.0 * dt_6805)); p_6809.vy_.set(t31);  };
                                    {  let t32 = p_6809.y_.get(); let t33 = (t32 + (p_6809.vy_.get() * dt_6805)); p_6809.y_.set(t33);  };
                                    {  let t34 = p_6809.x_.get(); let t35 = (t34 + (p_6809.vx_.get() * dt_6805)); p_6809.x_.set(t35);  };
                                    if ((p_6809.y_.get() > (p_6809.g_.get() + 1.0)) && (p_6809.vy_.get() > 0.0)) {
                                        if ((((p_6809.b_.get() == 1.0) && (p_6809.x_.get() > 52.0)) && (p_6809.x_.get() < 108.0)) && (p_6809.g_.get() > 30.0)) {
                                            p_6809.b_.set(2.0);;
                                            p_6809.vy_.set(-9.0);;
                                            p_6809.y_.set(p_6809.g_.get());;
                                        } else {
                                            if ((p_6809.y_.get() > 66.0) || (p_6809.b_.get() == 2.0)) {
                                                p_6809.y_.set(99.0);;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if ((((p_6809.y_.get() >= p_6809.g_.get()) && (p_6809.k_.get() != 2.0)) || (p_6809.y_.get() > 66.0)) || (p_6809.x_.get() < -6.0)) {
                    p_6809.on_.set(((if (i_3_9683 < n_6803) { 1 } else { 0 }) as f64));;
                    p_6809.k_.set(kind_6804);;
                    p_6809.b_.set(0.0);;
                    {  let t36 = (-2.0 - (self.f_hsh_84_1(((i_3_9683 as f64) + S_6802.d[3].get())) * 10.0)); p_6809.y_.set(t36); };
                    {  let t37 = self.f_even_974(&p_6809, i_3_9683); p_6809.x_.set(t37); };
                    {  let t38 = self.f_land_975(&S_6802, &p_6809, i_3_9683); p_6809.g_.set(t38); };
                }
            }
            i_3_9683 = i_3_9683 + 1;
        }
    }

    fn f_ripples_976(&self, S_6822: &R<S4>, a_6823: f64, c_6824: &Arr<f64>) {
        let mut n_6825: f64 = f64::NAN;
        let mut i_6826: i64 = 0;
        let mut e_6827: f64 = f64::NAN;
        let mut p_6828: [f64; 2] = <[f64; 2]>::u();
        let mut r_6829: f64 = f64::NAN;
        let mut x_6830: i64 = 0;
        let mut y_6831: i64 = 0;
        let mut d_6832: f64 = f64::NAN;
        let mut k_6833: f64 = f64::NAN;
        let mut j_6834: i64 = 0;
        let mut e_2_9688: f64 = f64::NAN;
        S_6822.d[39].set((i64f(m::floor((S_6822.d[3].get() / 0.62))) as f64));;
        n_6825 = S_6822.d[39].get();
        i_6826 = 0;;
        'l1: while (i_6826 < 4) {
            'c1: {
                e_6827 = (S_6822.d[3].get() - ((n_6825 - (i_6826 as f64)) * 0.62));;
                p_6828 = self.g_SPOT_6206.getf((((n_6825 - (i_6826 as f64)) * 7.0) % 10.0));;
                if ((n_6825 - (i_6826 as f64)) < 0.0) {
                    break 'c1;
                }
                if (e_6827 < 0.3) {
                    j_6834 = 0;;
                    'l2: while (j_6834 < 4) {
                        self.f_px_20_0(p_6828[0], ((p_6828[1] - ((0.3 - e_6827) * 46.0)) - (j_6834 as f64)), &c_6824, (a_6823 * (1.0 - ((j_6834 as f64) * 0.2))));
                        j_6834 = j_6834 + 1;
                    }
                    break 'c1;
                }
                e_2_9688 = ((e_6827 - 0.3) / 1.75);;
                if (e_2_9688 > 1.0) {
                    break 'c1;
                }
                r_6829 = (0.4 + (4.8 * (1.0 - ((1.0 - e_2_9688) * (1.0 - e_2_9688)))));;
                k_6833 = ((a_6823 * (1.0 - e_2_9688)) * (if ((p_6828[1] < 20.0) && (p_6828[0] < 62.0)) { 0.65 } else { 0.95 }));;
                if (e_2_9688 < 0.12) {
                    self.f_px_20_0(p_6828[0], p_6828[1], &Arr::of(vec![255.0, 255.0, 255.0]), a_6823);
                }
                y_6831 = (-6);;
                'l3: while (y_6831 < 7) {
                    x_6830 = (-6);;
                    'l4: while (x_6830 < 7) {
                        d_6832 = (1.05 - m::abs((m::sqrt((((x_6830 * x_6830) + (y_6831 * y_6831)) as f64)) - r_6829)));;
                        if (d_6832 > 0.0) {
                            self.f_px_20_0((p_6828[0] + (x_6830 as f64)), (p_6828[1] + (y_6831 as f64)), &c_6824, (k_6833 * m::min(1.0, d_6832)));
                        }
                        x_6830 = x_6830 + 1;
                    }
                    y_6831 = y_6831 + 1;
                }
            }
            i_6826 = i_6826 + 1;
        }
    }

    fn f_fallPx_979(&self, S_6861: &R<S4>, back_6862: bool, c_6863: &Arr<f64>, w2_6864: &Arr<f64>) {
        let mut i_6865: i64 = 0;
        let mut p_6866: R<S22> = <R<S22>>::u();
        let mut x_6867: f64 = f64::NAN;
        let mut y_6868: f64 = f64::NAN;
        let mut j_6869: i64 = 0;
        let mut L_6870: [f64; 2] = <[f64; 2]>::u();
        let mut P_6871: Arr<R<S22>> = <Arr<R<S22>>>::u();
        let mut q_6872: f64 = f64::NAN;
        let mut j_3_9715: i64 = 0;
        let mut j_4_9716: i64 = 0;
        let mut j_5_9717: i64 = 0;
        let mut L_3_9719: i64 = 0;
        let mut L_4_9720: i64 = 0;
        P_6871 = S_6861.pt_.get();
        i_6865 = 0;;
        'l1: while (i_6865 < P_6871.len()) {
            'c1: {
                p_6866 = P_6871.get(i_6865);;
                if (!tr(p_6866.on_.get()) || ((p_6866.k_.get() < 2.0) != back_6862)) {
                    break 'c1;
                }
                x_6867 = p_6866.x_.get();;
                y_6868 = p_6866.y_.get();;
                if (y_6868 < -4.0) {
                    break 'c1;
                }
                q_6872 = (if ((x_6867 < 62.0) && (y_6868 < 18.0)) { 0.5 } else { 1.0 });;
                if (p_6866.k_.get() == 0.0) {
                    j_6869 = 0;;
                    'l2: while (j_6869 < 4) {
                        L_6870 = self.g_SPOT_6206.getf(((((S_6861.d[39].get() - (j_6869 as f64)) + 10.0) * 7.0) % 10.0));;
                        if (((m::abs((x_6867 - L_6870[0])) < 8.0) && (y_6868 > (L_6870[1] - 8.0))) && (y_6868 < (L_6870[1] + 13.0))) {
                            break 'l2;
                        }
                        j_6869 = j_6869 + 1;
                    }
                    if (j_6869 < 4) {
                        break 'c1;
                    }
                    L_3_9719 = (if (p_6866.z_.get() > 0.4) { 5 } else { 3 });;
                    j_3_9715 = 0;;
                    'l3: while (j_3_9715 < L_3_9719) {
                        self.f_px_20_0(x_6867, (y_6868 - (j_3_9715 as f64)), &c_6863, (q_6872 * (0.8 - ((j_3_9715 as f64) * 0.13))));
                        j_3_9715 = j_3_9715 + 1;
                    }
                } else {
                    if (p_6866.k_.get() == 1.0) {
                        L_4_9720 = (if (p_6866.z_.get() > 0.5) { 8 } else { 5 });;
                        j_4_9716 = 0;;
                        'l4: while (j_4_9716 < L_4_9720) {
                            self.f_px_20_0(x_6867, (y_6868 - (j_4_9716 as f64)), &c_6863, (q_6872 * 0.72));
                            j_4_9716 = j_4_9716 + 1;
                        }
                        if (p_6866.z_.get() > 0.8) {
                            j_5_9717 = 0;;
                            'l5: while (j_5_9717 < 6) {
                                self.f_px_20_0((x_6867 + 1.0), ((y_6868 - (j_5_9717 as f64)) - 1.0), &c_6863, (q_6872 * 0.45));
                                j_5_9717 = j_5_9717 + 1;
                            }
                        }
                    } else {
                        if (p_6866.k_.get() == 2.0) {
                            self.f_px_20_0(x_6867, y_6868, &w2_6864, q_6872);
                            if (p_6866.z_.get() > 0.3) {
                                self.f_px_20_0((x_6867 + 1.0), y_6868, &w2_6864, q_6872);
                                self.f_px_20_0(x_6867, (y_6868 + 1.0), &c_6863, q_6872);
                                self.f_px_20_0((x_6867 + 1.0), (y_6868 + 1.0), &c_6863, q_6872);
                            }
                        } else {
                            if (p_6866.k_.get() == 3.0) {
                                if ((i_6865 % 3) != 0) {
                                    self.f_px_20_0(x_6867, y_6868, &c_6863, (0.8 * q_6872));
                                    self.f_px_20_0(x_6867, (y_6868 - 1.0), &c_6863, (0.6 * q_6872));
                                    self.f_px_20_0(x_6867, (y_6868 - 2.0), &c_6863, (0.35 * q_6872));
                                } else {
                                    self.f_px_20_0(x_6867, y_6868, &w2_6864, q_6872);
                                    self.f_px_20_0((x_6867 + 1.0), y_6868, &w2_6864, (0.8 * q_6872));
                                    self.f_px_20_0(x_6867, (y_6868 + 1.0), &c_6863, (0.8 * q_6872));
                                }
                            } else {
                                self.f_px_20_0(x_6867, y_6868, &w2_6864, q_6872);
                                if (p_6866.z_.get() > 0.5) {
                                    self.f_px_20_0((x_6867 + 1.0), y_6868, &w2_6864, q_6872);
                                    self.f_px_20_0(x_6867, (y_6868 + 1.0), &w2_6864, (q_6872 * 0.9));
                                    self.f_px_20_0((x_6867 + 1.0), (y_6868 + 1.0), &w2_6864, (q_6872 * 0.8));
                                }
                            }
                        }
                    }
                }
            }
            i_6865 = i_6865 + 1;
        }
    }

    fn f_flameS_990(&self, x_7011: f64, y_7012: f64, p_7013: f64, t_7014: f64) {
        let mut i_7015: i64 = 0;
        let mut n_7016: f64 = f64::NAN;
        n_7016 = (4.0 + (8.0 * p_7013));
        if (p_7013 < 0.03) {
            return;
        }
        i_7015 = 0;;
        'l1: while ((i_7015 as f64) < n_7016) {
            self.f_px_20_0((x_7011 - (i_7015 as f64)), y_7012, &(if ((i_7015 as f64) < (n_7016 * 0.4)) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![124.0, 200.0, 255.0]) }), ((1.0 - ((i_7015 as f64) / n_7016)) * m::min(1.0, (p_7013 * 1.6))));
            if ((p_7013 > 0.5) && ((i_7015 as f64) < (n_7016 * 0.6))) {
                self.f_px_20_0((x_7011 - (i_7015 as f64)), (y_7012 - 1.0), &Arr::of(vec![168.0, 224.0, 255.0]), ((1.0 - ((i_7015 as f64) / n_7016)) * 0.6));
                self.f_px_20_0((x_7011 - (i_7015 as f64)), (y_7012 + 1.0), &Arr::of(vec![168.0, 224.0, 255.0]), ((1.0 - ((i_7015 as f64) / n_7016)) * 0.6));
            }
            i_7015 = i_7015 + 1;
        }
    }

    fn f_px_20_2(&self, x_367: f64, y_368: f64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7121: i64 = 0;
        let mut y_2_7122: i64 = 0;
        let mut c_2_7123: Arr<f64> = <Arr<f64>>::u();
        x_2_7121 = i64f(m::floor(x_367));;
        y_2_7122 = i64f(m::floor(y_368));;
        if (((((x_2_7121 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7121 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7122 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7122 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7123 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7122 * 128) + x_2_7121) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7123.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7123.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7123.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7123.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7123.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7123.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_waiters_978(&self, S_6847: &R<S4>, dt_6848: f64, on_6849: bool, first_6850: bool, D_6851: f64, U_6852: f64, N_6853: f64, hz_6854: f64) {
        let mut i_6855: i64 = 0;
        let mut q_6856: [f64; 5] = <[f64; 5]>::u();
        let mut p_6857: R<S20> = <R<S20>>::u();
        let mut d_6858: f64 = f64::NAN;
        let mut s_6859: R<S16> = <R<S16>>::u();
        let mut y_6860: f64 = f64::NAN;
        i_6855 = 0;;
        'l1: while (i_6855 < 3) {
            'c1: {
                q_6856 = self.g_WAIT_6209.get(i_6855);;
                p_6857 = S_6847.wt_.r().get(i_6855);;
                if (first_6850 && on_6849) {
                    p_6857.x_.set(q_6856[1]);;
                }
                if (on_6849 && (p_6857.x_.get() <= q_6856[1])) {
                    d_6858 = (q_6856[1] - p_6857.x_.get());;
                    p_6857.v_.set(m::min(9.0, ((d_6858 * 0.9) + (if (d_6858 > 0.05) { 0.25 } else { 0.0 }))));;
                    if (S_6847.d[1].get() < q_6856[4]) {
                        p_6857.v_.set(0.0);;
                    }
                } else {
                    if (p_6857.x_.get() > -13.0) {
                        {  let t0 = p_6857.v_.get(); let t1 = (t0 + (5.0 * dt_6848)); p_6857.v_.set(t1);  };
                    }
                }
                if ((p_6857.x_.get() <= -13.0) && !on_6849) {
                    p_6857.v_.set(0.0);;
                }
                {  let t2 = p_6857.x_.get(); let t3 = (t2 + (p_6857.v_.get() * dt_6848)); p_6857.x_.set(t3);  };
                if (p_6857.x_.get() > 125.0) {
                    p_6857.x_.set((-13.5));;
                    p_6857.v_.set(0.0);;
                }
                if ((p_6857.x_.get() < -12.0) || (p_6857.x_.get() > 116.0)) {
                    break 'c1;
                }
                s_6859 = S_6847.sh_.r().atf(q_6856[0]).s_.get();;
                y_6860 = (q_6856[2] + (0.7 * m::sin(((S_6847.d[3].get() * 0.5) + q_6856[4]))));;
                if (p_6857.v_.get() > 3.0) {
                    self.f_flameS_990((p_6857.x_.get() - ((s_6859.w_.get() / 2.0) * q_6856[3])), y_6860, 0.45, S_6847.d[3].get());
                }
                self.f_sprPx_957(&S_6847, &s_6859, p_6857.x_.get(), y_6860, q_6856[3], D_6851, U_6852, N_6853, 0.0, &S_6847.hc_.get(), hz_6854, 0);
                self.f_px_20_2((p_6857.x_.get() + ((s_6859.w_.get() * q_6856[3]) / 2.0)), y_6860, &Arr::of(vec![255.0, 244.0, 200.0]), 1);
                self.f_glow_620_0(((p_6857.x_.get() + ((s_6859.w_.get() * q_6856[3]) / 2.0)) + 1.0), y_6860, 5, &Arr::of(vec![255.0, 232.0, 160.0]), 0.75);
                self.f_px_20_0((p_6857.x_.get() - ((s_6859.w_.get() * q_6856[3]) / 2.0)), (y_6860 - 1.0), &Arr::of(vec![255.0, 112.0, 96.0]), 0.9);
            }
            i_6855 = i_6855 + 1;
        }
    }

    fn f_px_20_3(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7121: i64 = 0;
        let mut y_2_7122: i64 = 0;
        let mut c_2_7123: Arr<f64> = <Arr<f64>>::u();
        x_2_7121 = i64f(m::floor(x_367));;
        y_2_7122 = y_368;;
        if (((((x_2_7121 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7121 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7122 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7122 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7123 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7122 * 128) + x_2_7121) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7123.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7123.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7123.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7123.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7123.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7123.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_runnels_977(&self, S_6835: &R<S4>, a_6836: f64, c_6837: &Arr<f64>, c2_6838: &Arr<f64>) {
        let mut i_6839: i64 = 0;
        let mut x_6840: f64 = f64::NAN;
        let mut y_6841: i64 = 0;
        let mut h_6842: f64 = f64::NAN;
        let mut t_6843: f64 = f64::NAN;
        let mut q_6844: i64 = 0;
        let mut j_6845: i64 = 0;
        let mut r_6846: f64 = f64::NAN;
        let mut q_2_9702: f64 = f64::NAN;
        i_6839 = 0;;
        'l1: while (i_6839 < 17) {
            if (((i_6839 as f64) / 17.0) > (a_6836 * 1.05)) {
                break 'l1;
            }
            r_6846 = self.f_hsh_84_1(((i_6839 as f64) * 2.7));;
            x_6840 = ((9.0 + ((i_6839 as f64) * 5.7)) + (2.0 * r_6846));;
            h_6842 = (((S_6835.d[3].get() * (13.0 + (9.0 * r_6846))) + (r_6846 * 70.0)) % 82.0);;
            j_6845 = 0;;
            y_6841 = 3;;
            'l2: while (y_6841 < 61) {
                'c2: {
                    if ((y_6841 % 9) == ((i_6839 * 4) % 9)) {
                        j_6845 = (j_6845 + (if (self.f_hsh_84_1((((y_6841 as f64) * 1.7) + (i_6839 as f64))) < 0.5) { (-1) } else { 1 }));;
                    }
                    if (j_6845 > 2) {
                        j_6845 = 1;;
                    }
                    if (j_6845 < (-2)) {
                        j_6845 = (-1);;
                    }
                    q_6844 = i64f(m::round((x_6840 + (j_6845 as f64))));;
                    if (((q_6844 < 0) || (q_6844 > 105)) || !(S_6835.open_.r().geti(((y_6841 * 128) + q_6844)) != 0)) {
                        break 'c2;
                    }
                    t_6843 = (h_6842 - (y_6841 as f64));;
                    q_2_9702 = (if ((t_6843 >= 0.0) && (t_6843 < 3.0)) { 0.95 } else { (if ((t_6843 >= 3.0) && (t_6843 < 26.0)) { (0.62 * (1.0 - (t_6843 / 34.0))) } else { 0.16 }) });;
                    q_2_9702 = (q_2_9702 * (a_6836 * (if ((x_6840 < 62.0) && (y_6841 < 18)) { 0.6 } else { 1.0 })));;
                    self.f_px_20_3((x_6840 + (j_6845 as f64)), y_6841, &(if ((t_6843 >= 0.0) && (t_6843 < 3.0)) { c2_6838.clone() } else { c_6837.clone() }), q_2_9702);
                    if ((t_6843 >= 0.0) && (t_6843 < 2.0)) {
                        self.f_px_20_3(((x_6840 + (j_6845 as f64)) + 1.0), y_6841, &c2_6838, (q_2_9702 * 0.8));
                    }
                }
                y_6841 = y_6841 + 1;
            }
            i_6839 = i_6839 + 1;
        }
    }

    fn f_fogPx_955(&self, S_6535: &R<S4>, a_6536: f64, c_6537: &Arr<f64>, off_6538: i64, row_6539: i64, y0_6540: i64) {
        let mut x_6541: i64 = 0;
        let mut y_6542: i64 = 0;
        let mut i_6543: i64 = 0;
        let mut m_6544: f64 = f64::NAN;
        let mut k_6545: f64 = f64::NAN;
        let mut F_6546: Ta<u8> = <Ta<u8>>::u();
        let mut T_6547: Ta<f32> = <Ta<f32>>::u();
        F_6546 = self.g_fb_5.clone();
        T_6547 = S_6535.oc_.get();
        y_6542 = y0_6540;;
        'l1: while (y_6542 < 64) {
            x_6541 = 0;;
            'l2: while (x_6541 < 128) {
                m_6544 = T_6547.get((i32i(i32i((i32f((((y_6542 as f64) * 1.1) + (row_6539 as f64))) & i32i(63))) << (8 & 31)) + (i32i((x_6541 + off_6538)) & i32i(255))));;
                k_6545 = (a_6536 * (if (m_6544 > 0.66) { 1.0 } else { (if (m_6544 > 0.48) { 0.78 } else { (if (m_6544 > 0.3) { 0.55 } else { 0.36 }) }) }));;
                if ((y_6542 - y0_6540) < 8) {
                    k_6545 = (k_6545 * (((y_6542 - y0_6540) as f64) / 8.0));;
                }
                i_6543 = (((y_6542 * 128) + x_6541) * 3);;
                { let t0 = i_6543; let t1 = F_6546.geti(t0); let t2 = ((t1 as f64) + ((c_6537.get(0) - (F_6546.geti(i_6543) as f64)) * k_6545)); F_6546.set(t0, t2);  };
                { let t3 = (i_6543 + 1); let t4 = F_6546.geti(t3); let t5 = ((t4 as f64) + ((c_6537.get(1) - (F_6546.geti((i_6543 + 1)) as f64)) * k_6545)); F_6546.set(t3, t5);  };
                { let t6 = (i_6543 + 2); let t7 = F_6546.geti(t6); let t8 = ((t7 as f64) + ((c_6537.get(2) - (F_6546.geti((i_6543 + 2)) as f64)) * k_6545)); F_6546.set(t6, t8);  };
                x_6541 = x_6541 + 1;
            }
            y_6542 = y_6542 + 1;
        }
    }

    fn f_puff_972_0(&self, S_6795: &R<S4>, x_6796: f64, y_6797: f64, vx_6798: f64, vy_6799: f64, life_6800: f64, hot_6801: i64) {
        if (S_6795.pf_.r().len() < 70) {
            let _ = S_6795.pf_.r().push(Arr::<f64>::of(vec![x_6796, y_6797, vx_6798, vy_6799, 1e-9, life_6800, (hot_6801 as f64)]));
        }
    }

    fn f_puff_972_1(&self, S_6795: &R<S4>, x_6796: f64, y_6797: i64, vx_6798: f64, vy_6799: i64, life_6800: f64, hot_6801: i64) {
        if (S_6795.pf_.r().len() < 70) {
            let _ = S_6795.pf_.r().push(Arr::<f64>::of(vec![x_6796, (y_6797 as f64), vx_6798, (vy_6799 as f64), 1e-9, life_6800, (hot_6801 as f64)]));
        }
    }

    fn f_flame_970(&self, x_6777: f64, y_6778: f64, p_6779: f64, t_6780: f64) {
        let mut i_6781: i64 = 0;
        let mut n_6782: f64 = f64::NAN;
        let mut w_6783: f64 = f64::NAN;
        let mut k_6784: f64 = f64::NAN;
        let mut j_6785: i64 = 0;
        n_6782 = (7.0 + (12.0 * p_6779));
        i_6781 = 0;;
        'l1: while ((i_6781 as f64) < n_6782) {
            k_6784 = ((i_6781 as f64) / n_6782);;
            w_6783 = (((1.0 - k_6784) * (1.5 + (p_6779 * 1.6))) + (0.35 * m::sin(((t_6780 * 9.0) - (i_6781 as f64)))));;
            if (w_6783 < 0.4) {
                break 'l1;
            }
            j_6785 = (-(i64f(m::ceil(w_6783))));
            'l2: while ((j_6785 as f64) <= w_6783) {
                self.f_px_20_0((x_6777 - (i_6781 as f64)), (y_6778 + (j_6785 as f64)), &(if (k_6784 < 0.25) { Arr::of(vec![255.0, 255.0, 255.0]) } else { (if (k_6784 < 0.6) { Arr::of(vec![200.0, 240.0, 255.0]) } else { Arr::of(vec![88.0, 176.0, 255.0]) }) }), (((1.0 - (k_6784 * 0.75)) * p_6779) * (if ((j_6785.abs() as f64) > (w_6783 - 1.0)) { 0.6 } else { 1.0 })));
                j_6785 = j_6785 + 1;
            }
            i_6781 = i_6781 + 1;
        }
    }

    fn f_beamPx_960(&self, x0_6647: f64, y0_6648: f64, an_6649: f64, wd_6650: f64, len_6651: f64, c_6652: &Arr<f64>, a_6653: f64) {
        let mut x_6654: i64 = 0;
        let mut y_6655: i64 = 0;
        let mut dx_6656: f64 = f64::NAN;
        let mut dy_6657: f64 = f64::NAN;
        let mut u_6658: f64 = f64::NAN;
        let mut v_6659: f64 = f64::NAN;
        let mut k_6660: f64 = f64::NAN;
        let mut i_6661: i64 = 0;
        let mut F_6662: Ta<u8> = <Ta<u8>>::u();
        let mut ux_6663: f64 = f64::NAN;
        let mut uy_6664: f64 = f64::NAN;
        let mut xa_6665: i64 = 0;
        let mut xb_6666: i64 = 0;
        let mut ya_6667: i64 = 0;
        let mut yb_6668: i64 = 0;
        let mut v_2_9618: f64 = f64::NAN;
        F_6662 = self.g_fb_5.clone();
        ux_6663 = m::cos(an_6649);
        uy_6664 = m::sin(an_6649);
        xa_6665 = 0.max(i64f(m::floor(m::min(x0_6647, (x0_6647 + ((ux_6663 - wd_6650) * len_6651))))));
        xb_6666 = (128 - 1).min(i64f(m::ceil(m::max(x0_6647, (x0_6647 + ((ux_6663 + wd_6650) * len_6651))))));
        ya_6667 = 0.max(i64f(m::floor(m::min(y0_6648, (y0_6648 + ((uy_6664 - wd_6650) * len_6651))))));
        yb_6668 = (64 - 1).min(i64f(m::ceil(m::max(y0_6648, (y0_6648 + ((uy_6664 + wd_6650) * len_6651))))));
        y_6655 = ya_6667;;
        'l1: while (y_6655 <= yb_6668) {
            x_6654 = xa_6665;;
            'l2: while (x_6654 <= xb_6666) {
                'c2: {
                    dx_6656 = ((x_6654 as f64) - x0_6647);;
                    dy_6657 = ((y_6655 as f64) - y0_6648);;
                    u_6658 = ((dx_6656 * ux_6663) + (dy_6657 * uy_6664));;
                    if ((u_6658 < 0.5) || (u_6658 > len_6651)) {
                        break 'c2;
                    }
                    v_6659 = (((dx_6656 * uy_6664) - (dy_6657 * ux_6663)) / (0.8 + (u_6658 * wd_6650)));;
                    v_2_9618 = (1.0 - (v_6659 * v_6659));;
                    if (v_2_9618 <= 0.0) {
                        break 'c2;
                    }
                    k_6660 = ((a_6653 * m::min(1.0, (v_2_9618 * 1.8))) * (1.0 - (u_6658 / len_6651)));;
                    if ((x_6654 < 62) && (y_6655 < 18)) {
                        k_6660 = (k_6660 * 0.5);;
                    }
                    if (k_6660 > 0.62) {
                        k_6660 = 0.62;;
                    }
                    i_6661 = (((y_6655 * 128) + x_6654) * 3);;
                    { let t0 = i_6661; let t1 = F_6662.geti(t0); let t2 = ((t1 as f64) + ((c_6652.get(0) - (F_6662.geti(i_6661) as f64)) * k_6660)); F_6662.set(t0, t2);  };
                    { let t3 = (i_6661 + 1); let t4 = F_6662.geti(t3); let t5 = ((t4 as f64) + ((c_6652.get(1) - (F_6662.geti((i_6661 + 1)) as f64)) * k_6660)); F_6662.set(t3, t5);  };
                    { let t6 = (i_6661 + 2); let t7 = F_6662.geti(t6); let t8 = ((t7 as f64) + ((c_6652.get(2) - (F_6662.geti((i_6661 + 2)) as f64)) * k_6660)); F_6662.set(t6, t8);  };
                }
                x_6654 = x_6654 + 1;
            }
            y_6655 = y_6655 + 1;
        }
    }

    fn f_shipSnow_981(&self, S_6886: &R<S4>, o_6887: &R<S17>, c_6888: &Arr<f64>, a_6889: f64, n_6890: i64) {
        let mut s_6891: R<S16> = <R<S16>>::u();
        let mut x_6892: i64 = 0;
        let mut y_6893: i64 = 0;
        let mut X_6894: f64 = f64::NAN;
        let mut Y_6895: f64 = f64::NAN;
        s_6891 = o_6887.s_.get();
        X_6894 = (o_6887.x_.get() - (s_6891.w_.get() / 2.0));
        Y_6895 = (o_6887.y_.get() - (s_6891.h_.get() / 2.0));
        x_6892 = 0;;
        'l1: while ((x_6892 as f64) < s_6891.w_.get()) {
            'c1: {
                if (self.f_hsh_84_1(((x_6892 as f64) * 2.1)) > (a_6889 * 1.1)) {
                    break 'c1;
                }
                y_6893 = 0;;
                'l2: while ((y_6893 as f64) < s_6891.h_.get()) {
                    if (s_6891.m_.r().getif((((y_6893 as f64) * s_6891.w_.get()) + (x_6892 as f64))) != 0) {
                        self.f_px_20_2((X_6894 + (x_6892 as f64)), (Y_6895 + (y_6893 as f64)), &c_6888, 1);
                        if (((n_6890 != 0) && (a_6889 > 0.6)) && ((x_6892 % 7) > 1)) {
                            self.f_px_20_2((X_6894 + (x_6892 as f64)), ((Y_6895 + (y_6893 as f64)) - 1.0), &c_6888, 1);
                        }
                        break 'l2;
                    }
                    y_6893 = y_6893 + 1;
                }
            }
            x_6892 = x_6892 + 1;
        }
    }

    fn f_puff_972_2(&self, S_6795: &R<S4>, x_6796: f64, y_6797: f64, vx_6798: i64, vy_6799: i64, life_6800: i64, hot_6801: i64) {
        if (S_6795.pf_.r().len() < 70) {
            let _ = S_6795.pf_.r().push(Arr::<f64>::of(vec![x_6796, y_6797, (vx_6798 as f64), (vy_6799 as f64), 1e-9, (life_6800 as f64), (hot_6801 as f64)]));
        }
    }

    fn f_shipDraw_989(&self, S_6990: &R<S4>, o_6991: &R<S17>, D_6992: f64, U_6993: f64, N_6994: f64, dim_6995: f64, fog_6996: f64, snow_6997: f64, dt_6998: f64) {
        let mut s_6999: R<S16> = <R<S16>>::u();
        let mut h_7000: f64 = f64::NAN;
        let mut t_7001: f64 = f64::NAN;
        let mut i_7002: i64 = 0;
        let mut j_7003: f64 = f64::NAN;
        let mut n_7004: f64 = f64::NAN;
        let mut x_7005: f64 = f64::NAN;
        let mut y_7006: i64 = 0;
        let mut X_7007: f64 = f64::NAN;
        let mut Y_7008: f64 = f64::NAN;
        let mut q_7009: R<S13> = <R<S13>>::u();
        let mut k_7010: f64 = f64::NAN;
        let mut q_2_9766: f64 = f64::NAN;
        let mut i_3_9768: i64 = 0;
        let mut n_3_9770: f64 = f64::NAN;
        let mut j_3_9772: f64 = f64::NAN;
        let mut y_3_9774: f64 = f64::NAN;
        s_6999 = o_6991.s_.get();
        h_7000 = (((1.0 - o_6991.z_.get()) * (0.25 + (0.55 * fog_6996))) + (0.1 * fog_6996));
        t_7001 = S_6990.d[3].get();
        X_7007 = o_6991.x_.get();
        Y_7008 = o_6991.y_.get();
        q_7009 = S_6990.sh_.r().getf(o_6991.k_.get());
        k_7010 = o_6991.z_.get();
        if ((o_6991.ph_.get() == 2.0) || (o_6991.ph_.get() == 1.0)) {
            X_7007 = 78.0;;
            if ((S_6990.d[14].get() > 0.3) && (o_6991.ph_.get() == 2.0)) {
                Y_7008 = (Y_7008 + (i64f(m::round(((0.9 * m::sin((t_7001 * 1.5))) * S_6990.d[14].get()))) as f64));;
            }
        }
        if ((o_6991.ph_.get() == 4.0) && (o_6991.t_.get() < 0.02)) {
            S_6990.d[8].set(0.0);;
        }
        if (o_6991.ph_.get() == 0.0) {
            self.f_flameS_990((X_7007 - ((s_6999.w_.get() / 2.0) * k_7010)), (Y_7008 + ((q_7009.ey_.get() - (s_6999.h_.get() / 2.0)) * k_7010)), ((if (o_6991.t_.get() < 7.0) { 1.0 } else { m::max(0.0, (1.0 - ((o_6991.t_.get() - 7.0) / 1.5))) }) * k_7010), t_7001);
            if (((o_6991.t_.get() > 7.0) && (o_6991.t_.get() < 10.6)) && (self.f_hsh_84_0(i64f(m::floor((t_7001 * 12.0)))) < 0.6)) {
                self.f_puff_972_0(&S_6990, (X_7007 + (((s_6999.w_.get() / 2.0) - 3.0) * k_7010)), (Y_7008 + 1.0), (9.0 + (6.0 * self.f_hsh_84_1(t_7001))), (5.0 * (self.f_hsh_84_1((t_7001 * 3.0)) - 0.5)), 0.8, 0);
            }
        }
        if ((o_6991.ph_.get() == 3.0) && (self.f_hsh_84_0(i64f(m::floor((t_7001 * 12.0)))) < 0.6)) {
            self.f_puff_972_1(&S_6990, (X_7007 + ((self.f_hsh_84_1((t_7001 * 5.0)) - 0.5) * 36.0)), 44, (8.0 * (self.f_hsh_84_1((t_7001 * 7.0)) - 0.5)), 4, 0.7, 0);
        }
        if (o_6991.ph_.get() == 4.0) {
            self.f_flame_970((X_7007 - (s_6999.w_.get() / 2.0)), ((Y_7008 + q_7009.ey_.get()) - (s_6999.h_.get() / 2.0)), (if (S_6990.d[9].get() > 0.01) { m::min(1.0, (o_6991.t_.get() / 1.4)) } else { 0.0 }), t_7001);
        }
        self.f_sprPx_957(&S_6990, &s_6999, X_7007, Y_7008, (if (k_7010 > 0.999) { 0.9999 } else { k_7010 }), D_6992, U_6993, N_6994, (dim_6995 * k_7010), &S_6990.hc_.get(), h_7000, 0);
        if (((S_6990.d[15].get() > 0.05) && (k_7010 > 0.999)) && (o_6991.ph_.get() < 4.0)) {
            i_7002 = 5;;
            'l1: while ((i_7002 as f64) < (s_6999.w_.get() - 6.0)) {
                'c1: {
                    n_7004 = self.f_hsh_84_1(((i_7002 as f64) * 2.9));;
                    if (n_7004 < 0.45) {
                        break 'c1;
                    }
                    j_7003 = (s_6999.h_.get() - 1.0);;
                    'l2: while ((j_7003 > 0.0) && !(s_6999.m_.r().getif(((j_7003 * s_6999.w_.get()) + (i_7002 as f64))) != 0)) {
                        j_7003 = j_7003 - 1.0;
                    }
                    y_7006 = 1;;
                    'l3: while ((y_7006 as f64) < ((S_6990.d[15].get() * (n_7004 - 0.3)) * 8.0)) {
                        self.f_px_20_0(((X_7007 - (s_6999.w_.get() / 2.0)) + (i_7002 as f64)), (((Y_7008 - (s_6999.h_.get() / 2.0)) + j_7003) + (y_7006 as f64)), &Arr::of(vec![240.0, 248.0, 255.0]), 0.95);
                        y_7006 = y_7006 + 1;
                    }
                }
                i_7002 = i_7002 + 1;
            }
        }
        if (fog_6996 > 0.05) {
            q_2_9766 = ((X_7007 + ((s_6999.w_.get() / 2.0) * k_7010)) - 2.0);;
            self.f_beamPx_960(q_2_9766, (Y_7008 - 1.0), 0.1, 0.2, (14.0 + (24.0 * k_7010)), &self.f_C_1(&Arr::of(vec![255.0, 242.0, 192.0])), (0.7 * fog_6996));
            self.f_glow_620_0(q_2_9766, (Y_7008 - 1.0), 5, &Arr::of(vec![255.0, 242.0, 192.0]), (fog_6996 * 0.9));
        }
        if ((S_6990.d[14].get() > 0.05) && (k_7010 > 0.6)) {
            i_3_9768 = 0;;
            'l4: while (i_3_9768 < 64) {
                n_3_9770 = ((-1.75) + ((i_3_9768 as f64) * 0.029));;
                j_3_9772 = m::min(1.0, ((S_6990.d[14].get() * (1.1 + (0.6 * m::sin(((t_7001 * 2.2) - ((i_3_9768 as f64) * 0.16)))))) * m::sin((((i_3_9768 as f64) / 63.0) * 3.141592653589793))));;
                x_7005 = (X_7007 + ((((s_6999.w_.get() / 2.0) + 5.0) * k_7010) * m::cos(n_3_9770)));;
                y_3_9774 = (Y_7008 + ((15.0 * k_7010) * m::sin(n_3_9770)));;
                self.f_px_20_0(x_7005, y_3_9774, &Arr::of(vec![255.0, 251.0, 216.0]), j_3_9772);
                self.f_px_20_0(x_7005, (y_3_9774 - 1.0), &Arr::of(vec![255.0, 232.0, 144.0]), (j_3_9772 * 0.8));
                self.f_px_20_0((x_7005 + 1.0), (y_3_9774 - 2.0), &Arr::of(vec![255.0, 154.0, 72.0]), (j_3_9772 * 0.55));
                self.f_px_20_0((x_7005 - 1.0), (y_3_9774 + 1.0), &Arr::of(vec![255.0, 255.0, 255.0]), (j_3_9772 * 0.35));
                i_3_9768 = i_3_9768 + 1;
            }
        }
        {  let t0 = self.f_clamp_2_0((o_6991.sn_.get() + (if (((snow_6997 > 0.3) || (S_6990.d[16].get() > 0.3)) && (o_6991.ph_.get() == 2.0)) { (dt_6998 / 12.0) } else { (if ((o_6991.ph_.get() == 4.0) || ((snow_6997 < 0.3) && (S_6990.d[16].get() < 0.3))) { ((-dt_6998) / 4.0) } else { 0.0 }) })), 0, 1); o_6991.sn_.set(t0); };
        if ((o_6991.sn_.get() > 0.03) && (k_7010 > 0.999)) {
            self.f_shipSnow_981(&S_6990, &o_6991, &S_6990.wht_.get(), o_6991.sn_.get(), 1);
            if ((o_6991.ph_.get() == 4.0) && (self.f_hsh_84_1((t_7001 * 9.0)) < 0.6)) {
                self.f_puff_972_2(&S_6990, ((X_7007 - 10.0) + (30.0 * (self.f_hsh_84_1((t_7001 * 3.0)) - 0.5))), (Y_7008 - 6.0), (-14), 6, 1, 0);
            }
        }
    }

    fn f_doorPx_962(&self, S_6677: &R<S4>, p_6678: f64, gl_6679: &Arr<f64>, D_6680: f64) {
        let mut x_6681: i64 = 0;
        let mut y_6682: i64 = 0;
        let mut a_6683: f64 = f64::NAN;
        let mut b_6684: f64 = f64::NAN;
        let mut c_6685: i64 = 0;
        let mut s_6686: f64 = f64::NAN;
        let mut k_6687: f64 = f64::NAN;
        let mut i_6688: i64 = 0;
        let mut F_6689: Ta<u8> = <Ta<u8>>::u();
        let mut l_6690: f64 = f64::NAN;
        let mut T_6691: Ta<f32> = <Ta<f32>>::u();
        let mut k_2_9631: f64 = f64::NAN;
        F_6689 = self.g_fb_5.clone();
        T_6691 = S_6677.lut_.get();
        y_6682 = 0;;
        'l1: while (y_6682 < 64) {
            a_6683 = (-8.0 + (p_6678 * (38.0 - ((y_6682 as f64) * 0.2))));;
            b_6684 = (130.0 - (p_6678 * (62.0 - ((y_6682 as f64) * 0.24))));;
            x_6681 = 0;;
            'l2: while (x_6681 < 128) {
                'c2: {
                    if ((((x_6681 as f64) > a_6683) && ((x_6681 as f64) < b_6684)) || !(S_6677.open_.r().geti(((y_6682 * 128) + x_6681)) != 0)) {
                        break 'c2;
                    }
                    s_6686 = (if ((x_6681 as f64) <= a_6683) { (a_6683 - (x_6681 as f64)) } else { ((x_6681 as f64) - b_6684) });;
                    i_6688 = (((y_6682 * 128) + x_6681) * 3);;
                    l_6690 = (if (s_6686 < 1.0) { 1.5 } else { (if (s_6686 < 3.0) { 1.0 } else { (0.8 - (((y_6682 % 13) as f64) * 0.03)) }) });;
                    if ((y_6682 % 13) == 0) {
                        l_6690 = 0.15;;
                    } else {
                        if ((y_6682 % 13) == 1) {
                            l_6690 = (l_6690 + 0.25);;
                        }
                    }
                    if ((s_6686 >= 3.0) && (s_6686 < 4.0)) {
                        l_6690 = 0.1;;
                    }
                    c_6685 = ((((if (s_6686 < 1.0) { 1 } else { (if (s_6686 < 3.0) { 7 } else { (if ((x_6681 as f64) <= a_6683) { 3 } else { 12 }) }) }) * 20) + (i32f((l_6690 * 10.0)) | i32i(0))) * 3);;
                    k_6687 = (0.6 - (s_6686 * 0.035));;
                    k_2_9631 = (if (k_6687 > 0.0) { (k_6687 * p_6678) } else { 0.0 });;
                    F_6689.set(i_6688, (T_6691.get(c_6685) + ((gl_6679.get(0) - T_6691.get(c_6685)) * k_2_9631)));;
                    F_6689.set((i_6688 + 1), (T_6691.get((c_6685 + 1)) + ((gl_6679.get(1) - T_6691.get((c_6685 + 1))) * k_2_9631)));;
                    F_6689.set((i_6688 + 2), (T_6691.get((c_6685 + 2)) + ((gl_6679.get(2) - T_6691.get((c_6685 + 2))) * k_2_9631)));;
                }
                x_6681 = x_6681 + 1;
            }
            y_6682 = y_6682 + 1;
        }
    }

    fn f_lt_959_0(&self, S_6642: &R<S4>, m_6643: i64, l_6644: f64) -> Arr<f64> {
        let mut o_6645: i64 = 0;
        let mut T_6646: Ta<f32> = <Ta<f32>>::u();
        o_6645 = (((m_6643 * 20) + self.f_clamp_2_3((i32f((l_6644 * 10.0)) | i32i(0)), 0, 19)) * 3);
        T_6646 = S_6642.lut_.get();
        return Arr::<f64>::of(vec![T_6646.get(o_6645), T_6646.get((o_6645 + 1)), T_6646.get((o_6645 + 2))]);
    }

    fn f_px_20_4(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7121: i64 = 0;
        let mut y_2_7122: i64 = 0;
        let mut c_2_7123: Arr<f64> = <Arr<f64>>::u();
        x_2_7121 = x_367;;
        y_2_7122 = y_368;;
        if (((((x_2_7121 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7121 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7122 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7122 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7123 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7122 * 128) + x_2_7121) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7123.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7123.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7123.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7123.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7123.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7123.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_rect_23_0(&self, x_380: i64, y_381: i64, w_382: i64, h_383: i64, c_384: &Arr<f64>, a_385: i64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_4((x_380 + i_387), (y_381 + j_386), &c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_clampPx_969(&self, S_6765: &R<S4>, c_6766: f64, D_6767: f64, U_6768: f64, N_6769: f64, dim_6770: f64) {
        let mut i_6771: i64 = 0;
        let mut x_6772: i64 = 0;
        let mut h_6773: i64 = 0;
        let mut g_6774: i64 = 0;
        let mut l_6775: f64 = f64::NAN;
        let mut o_6776: Arr<f64> = <Arr<f64>>::u();
        h_6773 = i64f(m::round((7.0 * self.f_smooth01_150(c_6766, 0.0, 0.75))));
        g_6774 = (if (c_6766 > 0.8) { 1 } else { 0 });
        l_6775 = ((((D_6767 * 0.9) + (U_6768 * 0.9)) + (N_6769 * 0.75)) - dim_6770);
        if (h_6773 < 1) {
            return;
        }
        i_6771 = 0;;
        'l1: while (i_6771 < 2) {
            x_6772 = (if (i_6771 != 0) { 90 } else { 63 });;
            o_6776 = self.f_lt_959_0(&S_6765, 12, l_6775);;
            self.f_rect_23_0(x_6772, (46 - h_6773), 3, h_6773, &self.f_lt_959_0(&S_6765, 15, l_6775), 1);
            self.f_rect_23_0(x_6772, (46 - h_6773), 1, h_6773, &o_6776, 1);
            self.f_rect_23_0(((x_6772 - 1) + ((if (i_6771 != 0) { (-g_6774) } else { g_6774 }) * 0)), (45 - h_6773), 5, 2, &self.f_lt_959_0(&S_6765, 7, (l_6775 + 0.2)), 1);
            self.f_px_20_4((x_6772 + 1), (47 - h_6773), &self.f_lt_959_0(&S_6765, 8, l_6775), 1);
            i_6771 = i_6771 + 1;
        }
    }

    fn f_placePx_956(&self, S_6548: &R<S4>, D_6549: f64, U_6550: f64, N_6551: f64, dim_6552: f64, fc_6553: &Arr<f64>, fa_6554: f64, xc_6555: &Arr<f64>, xa_6556: f64) {
        let mut i_6557: i64 = 0;
        let mut j_6558: f64 = f64::NAN;
        let mut k_6559: f64 = f64::NAN;
        let mut o_6560: i64 = 0;
        let mut l_6561: i64 = 0;
        let mut s_6562: f64 = f64::NAN;
        let mut n_6563: i64 = 0;
        let mut F_6564: Ta<u8> = <Ta<u8>>::u();
        let mut T_6565: Ta<f32> = <Ta<f32>>::u();
        let mut P_6566: R<S12> = <R<S12>>::u();
        let mut SH_6567: Ta<f32> = <Ta<f32>>::u();
        let mut x_6568: i64 = 0;
        let mut s_2_9586: f64 = f64::NAN;
        let mut s_3_9587: f64 = f64::NAN;
        n_6563 = S_6548.si_.r().len();
        F_6564 = self.g_fb_5.clone();
        T_6565 = S_6548.lut_.get();
        P_6566 = S_6548.st_.get();
        SH_6567 = S_6548.shd_.get();
        i_6557 = 0;;
        'l1: while (i_6557 < n_6563) {
            j_6558 = S_6548.si_.r().get(i_6557);;
            x_6568 = (i32f(j_6558) & i32i(127));;
            s_6562 = SH_6567.get((x_6568 + (i32f(j_6558) >> (8 & 31))));;
            l_6561 = (i32f((((((((P_6566.a_.r().getf(j_6558) * D_6549) + (P_6566.b_.r().getf(j_6558) * U_6550)) + (P_6566.n_.r().getf(j_6558) * N_6551)) - s_6562) - dim_6552) * 10.0) + 0.5)) | i32i(0));;
            if (l_6561 < 0) {
                l_6561 = 0;;
            }
            if (l_6561 > 19) {
                l_6561 = 19;;
            }
            o_6560 = (((P_6566.m_.r().getif(j_6558) * 20) + l_6561) * 3);;
            k_6559 = (j_6558 * 3.0);;
            F_6564.setf(k_6559, T_6565.get(o_6560));;
            F_6564.setf((k_6559 + 1.0), T_6565.get((o_6560 + 1)));;
            F_6564.setf((k_6559 + 2.0), T_6565.get((o_6560 + 2)));;
            if (fa_6554 > 0.02) {
                s_2_9586 = (S_6548.sd_.r().get(i_6557) * fa_6554);;
                { let t0 = k_6559; let t1 = F_6564.getif(t0); let t2 = ((t1 as f64) + ((fc_6553.get(0) - (F_6564.getif(k_6559) as f64)) * s_2_9586)); F_6564.setf(t0, t2);  };
                { let t3 = (k_6559 + 1.0); let t4 = F_6564.getif(t3); let t5 = ((t4 as f64) + ((fc_6553.get(1) - (F_6564.getif((k_6559 + 1.0)) as f64)) * s_2_9586)); F_6564.setf(t3, t5);  };
                { let t6 = (k_6559 + 2.0); let t7 = F_6564.getif(t6); let t8 = ((t7 as f64) + ((fc_6553.get(2) - (F_6564.getif((k_6559 + 2.0)) as f64)) * s_2_9586)); F_6564.setf(t6, t8);  };
            }
            if (xa_6556 > 0.02) {
                s_3_9587 = (S_6548.sd_.r().get(i_6557) * xa_6556);;
                { let t9 = k_6559; let t10 = F_6564.getif(t9); let t11 = ((t10 as f64) + ((xc_6555.get(0) - (F_6564.getif(k_6559) as f64)) * s_3_9587)); F_6564.setf(t9, t11);  };
                { let t12 = (k_6559 + 1.0); let t13 = F_6564.getif(t12); let t14 = ((t13 as f64) + ((xc_6555.get(1) - (F_6564.getif((k_6559 + 1.0)) as f64)) * s_3_9587)); F_6564.setf(t12, t14);  };
                { let t15 = (k_6559 + 2.0); let t16 = F_6564.getif(t15); let t17 = ((t16 as f64) + ((xc_6555.get(2) - (F_6564.getif((k_6559 + 2.0)) as f64)) * s_3_9587)); F_6564.setf(t15, t17);  };
            }
            i_6557 = i_6557 + 1;
        }
    }

    fn f_beltPx_992(&self, S_7021: &R<S4>, D_7022: f64, U_7023: f64, N_7024: f64, dim_7025: f64) {
        let mut x_7026: i64 = 0;
        let mut l_7027: Arr<f64> = <Arr<f64>>::u();
        let mut h_7028: i64 = 0;
        l_7027 = self.f_lt_959_0(&S_7021, 15, (((D_7022 * 0.6) + (U_7023 * 0.5)) + (N_7024 * 0.5)));
        h_7028 = (i32f(S_7021.d[6].get()) | i32i(0));
        x_7026 = 54;;
        'l1: while (x_7026 < 107) {
            if (((((x_7026 - h_7028) % 5) + 5) % 5) < 1) {
                self.f_px_20_4(x_7026, 47, &l_7027, 1);
            }
            x_7026 = x_7026 + 1;
        }
    }

    fn f_lt_959_1(&self, S_6642: &R<S4>, m_6643: f64, l_6644: f64) -> Arr<f64> {
        let mut o_6645: f64 = f64::NAN;
        let mut T_6646: Ta<f32> = <Ta<f32>>::u();
        o_6645 = (((m_6643 * 20.0) + (self.f_clamp_2_3((i32f((l_6644 * 10.0)) | i32i(0)), 0, 19) as f64)) * 3.0);
        T_6646 = S_6642.lut_.get();
        return Arr::<f64>::of(vec![T_6646.getf(o_6645), T_6646.getf((o_6645 + 1.0)), T_6646.getf((o_6645 + 2.0))]);
    }

    fn f_liftPx_993(&self, S_7029: &R<S4>, D_7030: f64, U_7031: f64, N_7032: f64, dim_7033: f64) {
        let mut L_7034: R<S21> = <R<S21>>::u();
        let mut y_7035: f64 = f64::NAN;
        let mut m_7036: f64 = f64::NAN;
        let mut a_7037: f64 = f64::NAN;
        let mut i_7038: i64 = 0;
        let mut j_7039: i64 = 0;
        let mut l_7040: f64 = f64::NAN;
        let mut y_2_9776: i64 = 0;
        let mut j_2_9777: i64 = 0;
        L_7034 = S_7029.lift_.get();
        y_7035 = (if (L_7034.p_.get() < 0.5) { (L_7034.p_.get() * 2.0) } else { (2.0 - (L_7034.p_.get() * 2.0)) });
        m_7036 = vgf(&([8.0, 10.0, 7.0, 9.0, 14.0]), L_7034.k_.get());
        y_2_9776 = i64f(m::round((5.0 + (42.0 * self.f_smooth01_150(y_7035, 0.04, 0.92)))));;
        a_7037 = ((((D_7030 * 0.85) + (U_7031 * 0.55)) + (N_7032 * 0.75)) - dim_7033);;
        if (y_2_9776 > 8) {
            self.f_rect_23_0(118, (y_2_9776 + 6), 8, 1, &self.f_lt_959_0(&S_7029, 12, a_7037), 1);
        }
        j_7039 = 0.max((14 - y_2_9776));;
        'l1: while (j_7039 < 6) {
            i_7038 = 0;;
            'l2: while (i_7038 < 6) {
                l_7040 = (if (j_7039 == 0) { (a_7037 + 0.3) } else { (if ((((i_7038 % 2) != 0) && (j_7039 > 1)) && (j_7039 < 5)) { (a_7037 - 0.35) } else { a_7037 }) });;
                self.f_px_20_4((119 + i_7038), (y_2_9776 + j_7039), &self.f_lt_959_1(&S_7029, m_7036, l_7040), 1);
                i_7038 = i_7038 + 1;
            }
            j_7039 = j_7039 + 1;
        }
        if (y_2_9776 > 14) {
            j_2_9777 = 14;;
            'l3: while (j_2_9777 < y_2_9776) {
                self.f_px_20_4(121, j_2_9777, &self.f_lt_959_0(&S_7029, 12, (a_7037 - 0.3)), 1);
                j_2_9777 = j_2_9777 + 1;
            }
        }
    }

    fn f_px_20_5(&self, x_367: i64, y_368: f64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7121: i64 = 0;
        let mut y_2_7122: i64 = 0;
        let mut c_2_7123: Arr<f64> = <Arr<f64>>::u();
        x_2_7121 = x_367;;
        y_2_7122 = i64f(m::floor(y_368));;
        if (((((x_2_7121 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7121 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7122 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7122 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7123 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7122 * 128) + x_2_7121) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7123.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7123.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7123.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7123.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7123.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7123.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_iciclePx_982(&self, S_6896: &R<S4>, ice_6897: f64, c_6898: &Arr<f64>, t_6899: f64) {
        let mut i_6900: i64 = 0;
        let mut x_6901: i64 = 0;
        let mut y_6902: i64 = 0;
        let mut j_6903: i64 = 0;
        let mut h_6904: f64 = f64::NAN;
        let mut L_6905: Arr<f64> = <Arr<f64>>::u();
        let mut r_6906: f64 = f64::NAN;
        let mut j_2_9729: f64 = f64::NAN;
        L_6905 = S_6896.und_.get();
        i_6900 = 0;;
        'l1: while (i_6900 < L_6905.len()) {
            'c1: {
                x_6901 = (i32f(L_6905.get(i_6900)) & i32i(127));;
                y_6902 = (i32f(L_6905.get(i_6900)) >> (7 & 31));;
                r_6906 = self.f_hsh_84_1((((x_6901 as f64) * 3.7) + ((y_6902 as f64) * 0.3)));;
                if (r_6906 < 0.5) {
                    break 'c1;
                }
                h_6904 = (((ice_6897 * (r_6906 - 0.4)) * ((if (y_6902 < 30) { 12 } else { 13 }) as f64)) * (if ((x_6901 < 62) && (y_6902 < 18)) { 0.55 } else { 1.0 }));;
                j_6903 = 1;;
                'l2: while ((j_6903 as f64) <= h_6904) {
                    self.f_px_20_1(x_6901, (y_6902 + j_6903), &c_6898, (if ((j_6903 as f64) > (h_6904 - 1.0)) { 0.7 } else { 0.95 }));
                    j_6903 = j_6903 + 1;
                }
                if ((r_6906 > 0.9) && (ice_6897 > 0.5)) {
                    j_2_9729 = (((t_6899 * 0.5) + (r_6906 * 37.0)) % 1.0);;
                    if (j_2_9729 < 0.6) {
                        self.f_px_20_5(x_6901, ((((y_6902 as f64) + h_6904) + 2.0) + ((j_2_9729 * j_2_9729) * 60.0)), &c_6898, 0.9);
                    }
                }
            }
            i_6900 = i_6900 + 1;
        }
    }

    fn f_capsPx_980(&self, S_6873: &R<S4>, snow_6874: f64, hail_6875: f64, slu_6876: f64, c1_6877: &Arr<f64>, c2_6878: &Arr<f64>, c3_6879: &Arr<f64>) {
        let mut i_6880: i64 = 0;
        let mut x_6881: i64 = 0;
        let mut y_6882: i64 = 0;
        let mut L_6883: Arr<f64> = <Arr<f64>>::u();
        let mut r_6884: f64 = f64::NAN;
        let mut o_6885: R<S17> = <R<S17>>::u();
        L_6883 = S_6873.top_.get();
        o_6885 = S_6873.dk_.get();
        i_6880 = 0;;
        'l1: while (i_6880 < L_6883.len()) {
            x_6881 = (i32f(L_6883.get(i_6880)) & i32i(127));;
            y_6882 = (i32f(L_6883.get(i_6880)) >> (7 & 31));;
            r_6884 = self.f_hsh_84_1((((x_6881 as f64) * 1.7) + (y_6882 as f64)));;
            if (snow_6874 > ((r_6884 * 0.9) + 0.05)) {
                self.f_px_20_4(x_6881, y_6882, &c1_6877, 1);
                if (snow_6874 > (0.45 + (r_6884 * 0.4))) {
                    self.f_px_20_4(x_6881, (y_6882 - 1), &c1_6877, 1);
                }
                if ((snow_6874 > 0.75) && (((((x_6881 as f64) * 0.31) + (y_6882 as f64)) % 2.7) > 0.9)) {
                    self.f_px_20_4(x_6881, (y_6882 - 2), &c1_6877, 1);
                }
                if (y_6882 < 60) {
                    self.f_px_20_1(x_6881, (y_6882 + 1), &c2_6878, (0.45 * snow_6874));
                }
            } else {
                if (hail_6875 > r_6884) {
                    self.f_px_20_4(x_6881, y_6882, &c2_6878, 1);
                    self.f_px_20_4(x_6881, (y_6882 - 1), &(if (r_6884 < 0.7) { c1_6877.clone() } else { c2_6878.clone() }), 1);
                    if ((hail_6875 > 0.5) && ((m::sin(((x_6881 as f64) * 0.45)) + m::sin((((x_6881 as f64) * 0.27) + 1.0))) > (1.1 - (hail_6875 * 0.7)))) {
                        self.f_px_20_4(x_6881, (y_6882 - 2), &(if (r_6884 < 0.5) { c1_6877.clone() } else { c2_6878.clone() }), 1);
                    }
                } else {
                    if (slu_6876 > ((r_6884 * 0.8) + 0.1)) {
                        self.f_px_20_1(x_6881, y_6882, &c3_6879, 0.95);
                        if (r_6884 < (0.55 * slu_6876)) {
                            self.f_px_20_4(x_6881, (y_6882 - 1), &(if (r_6884 < 0.2) { c1_6877.clone() } else { c3_6879.clone() }), 1);
                        }
                    }
                }
            }
            i_6880 = i_6880 + 1;
        }
    }

    fn f_glow_620_1(&self, cx_4144: i64, cy_4145: i64, r_4146: i64, col_4147: &Arr<f64>, a_4148: f64) {
        let mut j_4149: i64 = 0;
        let mut i_4150: i64 = 0;
        let mut d_4151: f64 = f64::NAN;
        let mut cx_2_8470: i64 = 0;
        let mut cy_2_8471: i64 = 0;
        let mut col_2_8472: Arr<f64> = <Arr<f64>>::u();
        if (a_4148 < 0.02) {
            return;
        }
        col_2_8472 = self.f_C_1(&col_4147);;
        cx_2_8470 = cx_4144;;
        cy_2_8471 = cy_4145;;
        j_4149 = (-r_4146);
        'l1: while (j_4149 <= r_4146) {
            i_4150 = (-r_4146);
            'l2: while (i_4150 <= r_4146) {
                d_4151 = (1.0 - (m::sqrt((((i_4150 * i_4150) + (j_4149 * j_4149)) as f64)) / (r_4146 as f64)));
                if (d_4151 > 0.0) {
                    self.f_px_20_1((cx_2_8470 + i_4150), (cy_2_8471 + j_4149), &col_2_8472, ((a_4148 * d_4151) * d_4151));
                }
                i_4150 = i_4150 + 1;
            }
            j_4149 = j_4149 + 1;
        }
    }

    fn f_lampsPx_994(&self, S_7042: &R<S4>, lamp_7043: f64, t_7044: f64, sto_7045: f64, dark_7046: f64, inb_7047: f64) {
        let mut i_7048: i64 = 0;
        let mut q_7049: [f64; 3] = <[f64; 3]>::u();
        let mut a_7050: f64 = f64::NAN;
        let mut r_7051: f64 = f64::NAN;
        let mut c_7052: Arr<f64> = <Arr<f64>>::u();
        let mut e_7053: f64 = f64::NAN;
        let mut i_2_9780: i64 = 0;
        r_7051 = {  let t0 = ((if ((S_7042.d[40].get()).is_nan()) { 0.0 } else { S_7042.d[40].get() }) + ((inb_7047 - { let t1 = S_7042.d[40].get(); if tr(t1) { t1 } else { 0.0 } }) * 0.03)); S_7042.d[40].set(t0); t0 };
        c_7052 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 216.0, 144.0]), &Arr::of(vec![124.0, 240.0, 255.0]), r_7051), &Arr::of(vec![255.0, 76.0, 88.0]), sto_7045);
        i_7048 = 0;;
        'l1: while (i_7048 < S_7042.la_.r().len()) {
            q_7049 = S_7042.la_.r().get(i_7048);;
            e_7053 = (((t_7044 * 0.8) - (q_7049[2] * 0.09)) % 1.0);;
            if (e_7053 < 0.0) {
                e_7053 = (e_7053 + 1.0);;
            }
            a_7050 = ((0.45 + (0.35 * lamp_7043)) + ((r_7051 * (1.0 - e_7053)) * 0.35));;
            if (sto_7045 > 0.3) {
                a_7050 = (0.5 + ((0.5 * m::sin(((t_7044 * 3.0) + q_7049[2]))) * sto_7045));;
            }
            if ((q_7049[0] < 62.0) && (q_7049[1] < 18.0)) {
                a_7050 = (a_7050 * 0.7);;
            }
            self.f_px_20_0(q_7049[0], q_7049[1], &c_7052, a_7050);
            self.f_px_20_0((q_7049[0] + ((if (q_7049[0] < 57.0) { (-1) } else { 1 }) as f64)), q_7049[1], &c_7052, (a_7050 * 0.8));
            if ((dark_7046 > 0.3) || (lamp_7043 > 0.6)) {
                self.f_glow_620_0(q_7049[0], q_7049[1], 4, &c_7052, ((a_7050 * 0.4) * lamp_7043));
            }
            i_7048 = i_7048 + 1;
        }
        if (lamp_7043 > 0.3) {
            self.f_glow_620_1(53, 37, 5, &Arr::of(vec![255.0, 224.0, 160.0]), (0.6 * lamp_7043));
            i_2_9780 = 0;;
            'l2: while (i_2_9780 < 4) {
                self.f_glow_620_1((61 + (i_2_9780 * 12)), 53, 4, &Arr::of(vec![255.0, 208.0, 128.0]), ((0.45 * lamp_7043) * (0.4 + (0.6 * dark_7046))));
                i_2_9780 = i_2_9780 + 1;
            }
        }
    }

    fn f_limb_958(&self, S_6609: &R<S4>, x0_6610: f64, y0_6611: f64, x1_6612: f64, y1_6613: f64, r_6614: f64, m_6615: i64, D_6616: f64, U_6617: f64, N_6618: f64, dim_6619: f64) {
        let mut dx_6620: f64 = f64::NAN;
        let mut dy_6621: f64 = f64::NAN;
        let mut L_6622: f64 = f64::NAN;
        let mut ux_6623: f64 = f64::NAN;
        let mut uy_6624: f64 = f64::NAN;
        let mut nx_6625: f64 = f64::NAN;
        let mut ny_6626: f64 = f64::NAN;
        let mut xa_6627: i64 = 0;
        let mut xb_6628: i64 = 0;
        let mut ya_6629: i64 = 0;
        let mut yb_6630: i64 = 0;
        let mut x_6631: i64 = 0;
        let mut y_6632: i64 = 0;
        let mut u_6633: f64 = f64::NAN;
        let mut v_6634: f64 = f64::NAN;
        let mut l_6635: f64 = f64::NAN;
        let mut o_6636: i64 = 0;
        let mut k_6637: i64 = 0;
        let mut F_6638: Ta<u8> = <Ta<u8>>::u();
        let mut T_6639: Ta<f32> = <Ta<f32>>::u();
        let mut a_6640: f64 = f64::NAN;
        let mut e_6641: f64 = f64::NAN;
        let mut l_2_9610: i64 = 0;
        dx_6620 = (x1_6612 - x0_6610);
        dy_6621 = (y1_6613 - y0_6611);
        L_6622 = { let t0 = m::sqrt(((dx_6620 * dx_6620) + (dy_6621 * dy_6621))); if tr(t0) { t0 } else { 1.0 } };
        ux_6623 = (dx_6620 / L_6622);
        uy_6624 = (dy_6621 / L_6622);
        nx_6625 = (-uy_6624);
        ny_6626 = ux_6623;
        xa_6627 = 0.max(i64f(m::floor((m::min(x0_6610, x1_6612) - r_6614))));
        xb_6628 = (128 - 1).min(i64f(m::ceil((m::max(x0_6610, x1_6612) + r_6614))));
        ya_6629 = 0.max(i64f(m::floor((m::min(y0_6611, y1_6613) - r_6614))));
        yb_6630 = (64 - 1).min(i64f(m::ceil((m::max(y0_6611, y1_6613) + r_6614))));
        F_6638 = self.g_fb_5.clone();
        T_6639 = S_6609.lut_.get();
        if (ny_6626 > 0.0) {
            nx_6625 = (-nx_6625);;
            ny_6626 = (-ny_6626);;
        }
        y_6632 = ya_6629;;
        'l1: while (y_6632 <= yb_6630) {
            x_6631 = xa_6627;;
            'l2: while (x_6631 <= xb_6628) {
                'c2: {
                    u_6633 = ((((x_6631 as f64) - x0_6610) * ux_6623) + (((y_6632 as f64) - y0_6611) * uy_6624));;
                    v_6634 = ((((x_6631 as f64) - x0_6610) * nx_6625) + (((y_6632 as f64) - y0_6611) * ny_6626));;
                    e_6641 = (if (u_6633 < 0.0) { (-u_6633) } else { (if (u_6633 > L_6622) { (u_6633 - L_6622) } else { 0.0 }) });;
                    a_6640 = ((r_6614 + 0.5) - m::sqrt(((v_6634 * v_6634) + (e_6641 * e_6641))));;
                    if (a_6640 <= 0.0) {
                        break 'c2;
                    }
                    if (a_6640 > 1.0) {
                        a_6640 = 1.0;;
                    }
                    v_6634 = (v_6634 / r_6614);;
                    l_6635 = ((((D_6616 * (if (v_6634 > 0.45) { 1.2 } else { (if (v_6634 > (-0.3)) { 0.85 } else { 0.3 }) })) + (U_6617 * (if (v_6634 > 0.45) { 1.5 } else { (if (v_6634 > (-0.2)) { 0.6 } else { 0.12 }) }))) + (N_6618 * (if (v_6634 > 0.4) { 0.85 } else { (if (v_6634 > (-0.4)) { 0.9 } else { 1.2 }) }))) - dim_6619);;
                    l_2_9610 = (i32f(((l_6635 * 10.0) + 0.5)) | i32i(0));;
                    if (l_2_9610 < 0) {
                        l_2_9610 = 0;;
                    }
                    if (l_2_9610 > 19) {
                        l_2_9610 = 19;;
                    }
                    o_6636 = (((m_6615 * 20) + l_2_9610) * 3);;
                    k_6637 = (((y_6632 * 128) + x_6631) * 3);;
                    { let t1 = k_6637; let t2 = F_6638.geti(t1); let t3 = ((t2 as f64) + ((T_6639.get(o_6636) - (F_6638.geti(k_6637) as f64)) * a_6640)); F_6638.set(t1, t3);  };
                    { let t4 = (k_6637 + 1); let t5 = F_6638.geti(t4); let t6 = ((t5 as f64) + ((T_6639.get((o_6636 + 1)) - (F_6638.geti((k_6637 + 1)) as f64)) * a_6640)); F_6638.set(t4, t6);  };
                    { let t7 = (k_6637 + 2); let t8 = F_6638.geti(t7); let t9 = ((t8 as f64) + ((T_6639.get((o_6636 + 2)) - (F_6638.geti((k_6637 + 2)) as f64)) * a_6640)); F_6638.set(t7, t9);  };
                }
                x_6631 = x_6631 + 1;
            }
            y_6632 = y_6632 + 1;
        }
    }

    fn f_rect_23_1(&self, x_380: i64, y_381: i64, w_382: i64, h_383: i64, c_384: &Arr<f64>, a_385: f64) {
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

    fn f_rect_23_2(&self, x_380: f64, y_381: f64, w_382: i64, h_383: i64, c_384: &Arr<f64>, a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_0((x_380 + (i_387 as f64)), (y_381 + (j_386 as f64)), &c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_armPx_968(&self, S_6740: &R<S4>, D_6741: f64, U_6742: f64, N_6743: f64, dim_6744: f64, snow_6745: f64) {
        let mut h_6746: i64 = 0;
        let mut A_6747: R<S19> = <R<S19>>::u();
        let mut dx_6748: f64 = f64::NAN;
        let mut dy_6749: f64 = f64::NAN;
        let mut d_6750: f64 = f64::NAN;
        let mut a_6751: f64 = f64::NAN;
        let mut q_6752: f64 = f64::NAN;
        let mut ex_6753: f64 = f64::NAN;
        let mut ey_6754: f64 = f64::NAN;
        let mut g_6755: i64 = 0;
        let mut x_6756: f64 = f64::NAN;
        let mut y_6757: f64 = f64::NAN;
        let mut b_6758: i64 = 0;
        let mut X_6759: i64 = 0;
        let mut Y_6760: i64 = 0;
        let mut f_6761: Arr<f64> = <Arr<f64>>::u();
        let mut f2_6762: Arr<f64> = <Arr<f64>>::u();
        let mut l_6763: Arr<f64> = <Arr<f64>>::u();
        let mut l2_6764: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9656: f64 = f64::NAN;
        let mut q_4_9657: i64 = 0;
        let mut q_5_9658: i64 = 0;
        let mut q_6_9659: i64 = 0;
        let mut q_7_9660: f64 = f64::NAN;
        let mut q_8_9661: i64 = 0;
        let mut q_9_9662: i64 = 0;
        let mut a_2_9663: i64 = 0;
        let mut a_3_9664: f64 = f64::NAN;
        let mut a_4_9665: Arr<f64> = <Arr<f64>>::u();
        let mut a_5_9666: Arr<f64> = <Arr<f64>>::u();
        let mut a_6_9667: f64 = f64::NAN;
        let mut a_7_9668: f64 = f64::NAN;
        let mut b_2_9669: f64 = f64::NAN;
        let mut b_3_9670: i64 = 0;
        let mut h_2_9671: i64 = 0;
        let mut h_4_9673: f64 = f64::NAN;
        A_6747 = S_6740.arm_.get();
        dx_6748 = (A_6747.x_.get() - 113.0);
        dy_6749 = (A_6747.y_.get() - 21.0);
        d_6750 = m::sqrt(((dx_6748 * dx_6748) + (dy_6749 * dy_6749)));
        if (d_6750 > (((26 + 24) as f64) - 0.5)) {
            q_6752 = ((((26 + 24) as f64) - 0.5) / d_6750);;
            dx_6748 = (dx_6748 * q_6752);;
            dy_6749 = (dy_6749 * q_6752);;
            d_6750 = (((26 + 24) as f64) - 0.5);;
        }
        x_6756 = (113.0 + dx_6748);;
        y_6757 = (21.0 + dy_6749);;
        a_6751 = (((((26 * 26) - (24 * 24)) as f64) + (d_6750 * d_6750)) / (2.0 * d_6750));;
        q_3_9656 = m::sqrt(m::max(0.0, (((26 * 26) as f64) - (a_6751 * a_6751))));;
        ex_6753 = ((113.0 + ((dx_6748 * a_6751) / d_6750)) - ((dy_6749 * q_3_9656) / d_6750));;
        ey_6754 = ((21.0 + ((dy_6749 * a_6751) / d_6750)) + ((dx_6748 * q_3_9656) / d_6750));;
        if (ey_6754 < 3.0) {
            ey_6754 = 3.0;;
        }
        if (A_6747.hold_.get() >= 0.0) {
            self.f_sprPx_957(&S_6740, &S_6740.bs_.r().get(A_6747.hold_.get()), x_6756, (y_6757 + 4.5), 0.9999, D_6741, U_6742, N_6743, dim_6744, &S_6740.hc_.get(), 0.0, 0);
        }
        self.f_limb_958(&S_6740, 113.0, 21.0, ex_6753, ey_6754, 2.3, 7, D_6741, U_6742, N_6743, dim_6744);
        self.f_limb_958(&S_6740, (113.0 + ((ex_6753 - 113.0) * 0.3)), (21.0 + ((ey_6754 - 21.0) * 0.3)), (113.0 + ((ex_6753 - 113.0) * 0.62)), (21.0 + ((ey_6754 - 21.0) * 0.62)), 1.0, 15, D_6741, U_6742, N_6743, dim_6744);
        self.f_limb_958(&S_6740, ex_6753, ey_6754, x_6756, (y_6757 - 5.0), 1.7, 7, D_6741, U_6742, N_6743, dim_6744);
        self.f_limb_958(&S_6740, 113.0, 21.0, (113.0 + 0.01), 21.0, 4.0, 12, D_6741, U_6742, N_6743, dim_6744);
        self.f_limb_958(&S_6740, 113.0, 21.0, (113.0 + 0.01), 21.0, 1.6, 6, D_6741, U_6742, N_6743, dim_6744);
        self.f_limb_958(&S_6740, ex_6753, ey_6754, (ex_6753 + 0.01), ey_6754, 2.9, 12, D_6741, U_6742, N_6743, dim_6744);
        self.f_limb_958(&S_6740, ex_6753, ey_6754, (ex_6753 + 0.01), ey_6754, 1.0, 5, D_6741, U_6742, N_6743, dim_6744);
        X_6759 = i64f(m::round(x_6756));
        Y_6760 = i64f(m::round(y_6757));
        f_6761 = self.f_lt_959_0(&S_6740, 7, ((((1.05 * D_6741) + (0.95 * U_6742)) + (1.05 * N_6743)) - dim_6744));
        f2_6762 = self.f_lt_959_0(&S_6740, 5, ((((0.8 * D_6741) + (0.6 * U_6742)) + (0.9 * N_6743)) - dim_6744));
        l_6763 = self.f_lt_959_0(&S_6740, 6, ((((0.55 * D_6741) + (0.4 * U_6742)) + (0.8 * N_6743)) - dim_6744));
        l2_6764 = self.f_lt_959_0(&S_6740, 12, ((((1.1 * D_6741) + (1.3 * U_6742)) + N_6743) - dim_6744));
        g_6755 = i64f(m::round((3.0 + (A_6747.o_.get() * (2.0 + A_6747.g_.get())))));;
        b_6758 = (if ((A_6747.g_.get() < 0.5) || (A_6747.o_.get() < 0.5)) { 1 } else { 0 });;
        self.f_rect_23_0((X_6759 - 1), (Y_6760 - 5), 3, 2, &l_6763, 1);
        self.f_rect_23_0((X_6759 - g_6755), (Y_6760 - 3), ((g_6755 * 2) + 1), 2, &l_6763, 1);
        self.f_rect_23_0((X_6759 - g_6755), (Y_6760 - 3), ((g_6755 * 2) + 1), 1, &l2_6764, 1);
        q_4_9657 = (-1);;
        'l1: while (q_4_9657 < 2) {
            a_2_9663 = (X_6759 + (q_4_9657 * g_6755));;
            self.f_rect_23_0((if (q_4_9657 < 0) { a_2_9663 } else { (a_2_9663 - 1) }), (Y_6760 - 1), 2, 2, &f_6761, 1);
            self.f_rect_23_0(a_2_9663, (Y_6760 + 1), 1, 2, &f_6761, 1);
            self.f_rect_23_0(a_2_9663, (Y_6760 + 3), 1, 1, &f2_6762, 1);
            if (b_6758 != 0) {
                self.f_px_20_4((a_2_9663 - q_4_9657), (Y_6760 + 3), &f2_6762, 1);
            }
            q_4_9657 = (q_4_9657 + 2);;
        }
        if ((A_6747.tool_.get() > 2.0) && (A_6747.p_.get() > 0.02)) {
            b_2_9669 = A_6747.p_.get();;
            if (A_6747.tool_.get() == 3.0) {
                h_6746 = i64f(m::round((9.0 * b_2_9669)));;
                self.f_rect_23_0((X_6759 - 1), (Y_6760 + 1), 2, h_6746, &self.f_lt_959_0(&S_6740, 6, (((0.5 * D_6741) + (0.4 * U_6742)) + (0.9 * N_6743))), 1);
                self.f_rect_23_1((X_6759 + (if (m::sin((S_6740.d[3].get() * 0.7)) > 0.0) { 1 } else { (-2) })), (Y_6760 + 1), 1, h_6746, &S_6740.wht_.get(), 0.9);
                q_5_9658 = 0;;
                'l2: while (q_5_9658 < 3) {
                    a_3_9664 = (((S_6740.d[3].get() * 0.9) + ((q_5_9658 as f64) / 3.0)) % 1.0);;
                    self.f_px_20_5(((X_6759 - 1) + (q_5_9658 % 2)), ((((Y_6760 + 1) + h_6746) as f64) + ((a_3_9664 * a_3_9664) * 14.0)), &S_6740.wht_.get(), ((1.0 - a_3_9664) * b_2_9669));
                    q_5_9658 = q_5_9658 + 1;
                }
            } else {
                h_2_9671 = i64f(m::round((if (A_6747.tool_.get() == 4.0) { (4.0 + (18.0 * b_2_9669)) } else { (3.0 + (5.0 * b_2_9669)) })));;
                a_4_9665 = self.f_lt_959_0(&S_6740, (if (A_6747.tool_.get() == 4.0) { 12 } else { 15 }), (((0.95 * D_6741) + (0.9 * U_6742)) + (0.95 * N_6743)));;
                self.f_rect_23_0((X_6759 - h_2_9671), (Y_6760 + 3), ((h_2_9671 * 2) + 1), 2, &a_4_9665, 1);
                if (A_6747.tool_.get() == 4.0) {
                    self.f_rect_23_0((X_6759 - h_2_9671), (Y_6760 + 3), ((h_2_9671 * 2) + 1), 1, &l2_6764, 1);
                    q_6_9659 = (-h_2_9671);;
                    'l3: while (q_6_9659 <= h_2_9671) {
                        if (((i32i((q_6_9659 + 40)) >> (1 & 31)) % 4) == 0) {
                            self.f_px_20_4((X_6759 + q_6_9659), (Y_6760 + 4), &f_6761, 1);
                        }
                        if ((S_6740.d[16].get() > 0.1) && (self.f_hsh_84_1(((q_6_9659 as f64) * 1.9)) < S_6740.d[16].get())) {
                            self.f_px_20_4((X_6759 + q_6_9659), (Y_6760 + 2), &S_6740.wht_.get(), 1);
                        }
                        q_6_9659 = q_6_9659 + 1;
                    }
                } else {
                    self.f_rect_23_1((X_6759 - h_2_9671), (Y_6760 + 5), ((h_2_9671 * 2) + 1), 1, &Arr::of(vec![255.0, 176.0, 64.0]), b_2_9669);
                    self.f_rect_23_1(((X_6759 - h_2_9671) + 2), (Y_6760 + 5), ((h_2_9671 * 2) - 3), 1, &Arr::of(vec![255.0, 240.0, 160.0]), b_2_9669);
                    self.f_beamPx_960((X_6759 as f64), ((Y_6760 + 1) as f64), (3.141592653589793 / 2.0), 0.42, 24.0, &self.f_C_1(&Arr::of(vec![255.0, 144.0, 48.0])), (0.62 * b_2_9669));
                }
            }
        } else {
            if (tr(A_6747.tool_.get()) && (A_6747.p_.get() > 0.02)) {
                a_5_9666 = (if (A_6747.tool_.get() == 1.0) { Arr::of(vec![255.0, 246.0, 208.0]) } else { Arr::of(vec![255.0, 200.0, 96.0]) });;
                self.f_rect_23_1((X_6759 - 1), (Y_6760 - 1), 3, 1, &a_5_9666, A_6747.p_.get());
                self.f_beamPx_960((X_6759 as f64), ((Y_6760 - 1) as f64), (3.141592653589793 / 2.0), 0.34, 30.0, &self.f_C_1(&a_5_9666), ((if (A_6747.tool_.get() == 1.0) { 0.5 } else { 0.6 }) * A_6747.p_.get()));
                if (A_6747.tool_.get() == 2.0) {
                    q_7_9660 = (0.55 + (0.45 * m::sin((S_6740.d[3].get() * 2.6))));;
                    self.f_rect_23_2((ex_6753 - 0.5), (ey_6754 - 4.0), 2, 2, &Arr::of(vec![255.0, 176.0, 64.0]), A_6747.p_.get());
                    self.f_glow_620_0(ex_6753, (ey_6754 - 3.0), 7, &Arr::of(vec![255.0, 176.0, 64.0]), (q_7_9660 * A_6747.p_.get()));
                }
            }
        }
        if (S_6740.d[15].get() > 0.05) {
            q_8_9661 = 1;;
            'l4: while (q_8_9661 < 9) {
                a_6_9667 = ((q_8_9661 as f64) / 9.0);;
                h_4_9673 = (S_6740.d[15].get() * (1.5 + (4.0 * self.f_hsh_84_1(((q_8_9661 as f64) * 4.7)))));;
                b_3_9670 = 0;;
                'l5: while ((b_3_9670 as f64) < h_4_9673) {
                    self.f_px_20_0((113.0 + ((ex_6753 - 113.0) * a_6_9667)), (((21.0 + ((ey_6754 - 21.0) * a_6_9667)) + 2.6) + (b_3_9670 as f64)), &Arr::of(vec![240.0, 248.0, 255.0]), 0.95);
                    if ((q_8_9661 < 6) && (m::abs((ex_6753 - x_6756)) > 5.0)) {
                        self.f_px_20_0((ex_6753 + ((x_6756 - ex_6753) * a_6_9667)), (((ey_6754 + (((y_6757 - 5.0) - ey_6754) * a_6_9667)) + 2.0) + (b_3_9670 as f64)), &Arr::of(vec![228.0, 240.0, 255.0]), 0.95);
                    }
                    b_3_9670 = b_3_9670 + 1;
                }
                q_8_9661 = q_8_9661 + 1;
            }
        }
        if (snow_6745 > 0.05) {
            q_9_9662 = 0;;
            'l6: while (q_9_9662 < 26) {
                'c6: {
                    a_7_9668 = ((q_9_9662 as f64) / 25.0);;
                    if ((self.f_hsh_84_1(((q_9_9662 as f64) * 3.3)) > (snow_6745 * 1.1)) || ((a_7_9668 > 0.12) && (m::abs((ex_6753 - 113.0)) < 9.0))) {
                        break 'c6;
                    }
                    self.f_px_20_2((113.0 + ((ex_6753 - 113.0) * a_7_9668)), ((21.0 + ((ey_6754 - 21.0) * a_7_9668)) - 2.4), &S_6740.wht_.get(), 1);
                    self.f_px_20_2((113.0 + ((ex_6753 - 113.0) * a_7_9668)), ((21.0 + ((ey_6754 - 21.0) * a_7_9668)) - 3.2), &S_6740.wht_.get(), 1);
                }
                q_9_9662 = q_9_9662 + 1;
            }
        }
    }

    fn f_rayPx_961(&self, S_6669: &R<S4>, c_6670: &Arr<f64>, a_6671: f64) {
        let mut i_6672: i64 = 0;
        let mut k_6673: f64 = f64::NAN;
        let mut p_6674: i64 = 0;
        let mut F_6675: Ta<u8> = <Ta<u8>>::u();
        let mut n_6676: i64 = 0;
        F_6675 = self.g_fb_5.clone();
        n_6676 = (128 * 64);
        i_6672 = 0;;
        'l1: while (i_6672 < n_6676) {
            'c1: {
                k_6673 = (S_6669.ry_.r().get(i_6672) * a_6671);;
                if (k_6673 < 0.02) {
                    break 'c1;
                }
                p_6674 = (i_6672 * 3);;
                { let t0 = p_6674; let t1 = F_6675.geti(t0); let t2 = ((t1 as f64) + ((c_6670.get(0) - (F_6675.geti(p_6674) as f64)) * k_6673)); F_6675.set(t0, t2);  };
                { let t3 = (p_6674 + 1); let t4 = F_6675.geti(t3); let t5 = ((t4 as f64) + ((c_6670.get(1) - (F_6675.geti((p_6674 + 1)) as f64)) * k_6673)); F_6675.set(t3, t5);  };
                { let t6 = (p_6674 + 2); let t7 = F_6675.geti(t6); let t8 = ((t7 as f64) + ((c_6670.get(2) - (F_6675.geti((p_6674 + 2)) as f64)) * k_6673)); F_6675.set(t6, t8);  };
            }
            i_6672 = i_6672 + 1;
        }
    }

    fn f_puffs_971(&self, S_6786: &R<S4>, dt_6787: f64, c_6788: &Arr<f64>) {
        let mut i_6789: i64 = 0;
        let mut n_6790: i64 = 0;
        let mut q_6791: Arr<f64> = <Arr<f64>>::u();
        let mut L_6792: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_6793: f64 = f64::NAN;
        let mut w_6794: f64 = f64::NAN;
        n_6790 = 0;
        L_6792 = S_6786.pf_.get();
        i_6789 = 0;;
        'l1: while (i_6789 < L_6792.len()) {
            'c1: {
                q_6791 = L_6792.get(i_6789);;
                {  let t0 = q_6791.get(4); let t1 = (t0 + dt_6787); q_6791.set(4, t1);  };
                if (q_6791.get(4) > q_6791.get(5)) {
                    break 'c1;
                }
                {  let t2 = q_6791.get(0); let t3 = (t2 + (q_6791.get(2) * dt_6787)); q_6791.set(0, t3);  };
                {  let t4 = q_6791.get(1); let t5 = (t4 + (q_6791.get(3) * dt_6787)); q_6791.set(1, t5);  };
                {  let t6 = q_6791.get(2); let t7 = (t6 * (1.0 - (1.2 * dt_6787))); q_6791.set(2, t7);  };
                {  let t8 = q_6791.get(3); let t9 = (t8 * (1.0 - (1.2 * dt_6787))); q_6791.set(3, t9);  };
                a_6793 = (1.0 - (q_6791.get(4) / q_6791.get(5)));
                w_6794 = (1.0 + (q_6791.get(4) * 1.6));
                if tr(q_6791.get(6)) {
                    self.f_px_20_0(q_6791.get(0), q_6791.get(1), &(if (a_6793 > 0.5) { Arr::of(vec![255.0, 244.0, 192.0]) } else { Arr::of(vec![255.0, 160.0, 64.0]) }), m::min(1.0, (a_6793 * 1.6)));
                } else {
                    self.f_px_20_0(q_6791.get(0), q_6791.get(1), &c_6788, (a_6793 * 0.85));
                    self.f_px_20_0((q_6791.get(0) + (w_6794 * 0.6)), q_6791.get(1), &c_6788, (a_6793 * 0.6));
                    self.f_px_20_0(q_6791.get(0), (q_6791.get(1) + (w_6794 * 0.6)), &c_6788, (a_6793 * 0.5));
                }
                L_6792.set({ let o_ = n_6790; n_6790 = o_ + 1; o_ }, q_6791.clone());;
            }
            i_6789 = i_6789 + 1;
        }
        L_6792.set_len((n_6790 as f64));
    }

    fn f_puff_972_3(&self, S_6795: &R<S4>, x_6796: i64, y_6797: i64, vx_6798: f64, vy_6799: f64, life_6800: f64, hot_6801: i64) {
        if (S_6795.pf_.r().len() < 70) {
            let _ = S_6795.pf_.r().push(Arr::<f64>::of(vec![(x_6796 as f64), (y_6797 as f64), vx_6798, vy_6799, 1e-9, life_6800, (hot_6801 as f64)]));
        }
    }

    fn f_anon_985(&self, c_6923: &R<S5>, o_6924: &R<S0>) {
        let mut k_6925: R<S7> = <R<S7>>::u();
        let mut S_6926: R<S4> = <R<S4>>::u();
        let mut first_6927: bool = false;
        let mut dt_6928: f64 = f64::NAN;
        let mut i_6929: i64 = 0;
        let mut q_6931: i64 = 0;
        let mut a_6932: f64 = f64::NAN;
        let mut b_6933: f64 = f64::NAN;
        let mut y_6935: f64 = f64::NAN;
        let mut sc_6937: f64 = f64::NAN;
        let mut w_6938: Ta<f64> = <Ta<f64>>::u();
        let mut v_6939: Ta<f64> = <Ta<f64>>::u();
        let mut t_6940: f64 = f64::NAN;
        let mut D_6941: f64 = f64::NAN;
        let mut U_6942: f64 = f64::NAN;
        let mut N_6943: f64 = f64::NAN;
        let mut dark_6944: f64 = f64::NAN;
        let mut late_6945: bool = false;
        let mut c0_6947: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6948: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6949: Arr<f64> = <Arr<f64>>::u();
        let mut hl_6950: Arr<f64> = <Arr<f64>>::u();
        let mut hd_6951: Arr<f64> = <Arr<f64>>::u();
        let mut sunv_6952: f64 = f64::NAN;
        let mut veil_6953: f64 = f64::NAN;
        let mut sto_6954: f64 = f64::NAN;
        let mut fog_6955: f64 = f64::NAN;
        let mut snow_6956: f64 = f64::NAN;
        let mut hail_6957: f64 = f64::NAN;
        let mut slu_6958: f64 = f64::NAN;
        let mut ice_6959: f64 = f64::NAN;
        let mut cap_6960: f64 = f64::NAN;
        let mut fro_6961: f64 = f64::NAN;
        let mut melt_6962: f64 = f64::NAN;
        let mut lamp_6963: f64 = f64::NAN;
        let mut wind_6964: f64 = f64::NAN;
        let mut door_6965: f64 = f64::NAN;
        let mut dr_6966: f64 = f64::NAN;
        let mut sx_6967: f64 = f64::NAN;
        let mut sy_6968: f64 = f64::NAN;
        let mut ec_6969: f64 = f64::NAN;
        let mut dim_6970: f64 = f64::NAN;
        let mut fla_6971: f64 = f64::NAN;
        let mut fst_6972: f64 = f64::NAN;
        let mut i_2_9736: i64 = 0;
        let mut i_3_9737: i64 = 0;
        let mut i_4_9738: i64 = 0;
        let mut i_5_9739: i64 = 0;
        let mut i_6_9740: i64 = 0;
        let mut i_7_9741: i64 = 0;
        let mut i_8_9742: i64 = 0;
        let mut i_9_9743: i64 = 0;
        let mut i_10_9744: i64 = 0;
        let mut q_2_9745: f64 = f64::NAN;
        let mut q_3_9746: f64 = f64::NAN;
        let mut q_4_9747: Arr<f64> = <Arr<f64>>::u();
        let mut q_5_9748: R<S8> = <R<S8>>::u();
        let mut q_6_9749: Arr<f64> = <Arr<f64>>::u();
        let mut q_7_9750: f64 = f64::NAN;
        let mut q_8_9751: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9752: f64 = f64::NAN;
        let mut a_3_9753: f64 = f64::NAN;
        let mut a_4_9754: f64 = f64::NAN;
        let mut a_5_9755: f64 = f64::NAN;
        let mut a_6_9756: f64 = f64::NAN;
        let mut a_7_9757: f64 = f64::NAN;
        let mut a_8_9758: i64 = 0;
        let mut a_9_9759: f64 = f64::NAN;
        let mut a_10_9760: f64 = f64::NAN;
        let mut a_11_9761: f64 = f64::NAN;
        let mut b_2_9762: i64 = 0;
        k_6925 = self.f_wk_88(&c_6923, &o_6924);
        S_6926 = c_6923.st_.r().sp_dock_.get();
        first_6927 = !S_6926.clone().some();
        dt_6928 = k_6925.dt_.get();
        if !S_6926.clone().some() {
            S_6926 = { let t0 = c_6923.st_.get(); let t1 = R::new(S4 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), st_: JC::new(<R<S12>>::u()), pl_: JC::new(<Ta<f32>>::u()), cn_: JC::new(<Ta<f32>>::u()), oc_: JC::new(<Ta<f32>>::u()), fi_: JC::new(<Ta<f32>>::u()), star_: JC::new(<Arr<R<S8>>>::u()), sh_: JC::new(<Arr<R<S13>>>::u()), sm_: JC::new(<R<S14>>::u()), rk_: JC::new(<R<S15>>::u()), bs_: JC::new(<NMap<R<S16>>>::u()), open_: JC::new(<Ta<u8>>::u()), si_: JC::new(<Arr<f64>>::u()), sd_: JC::new(<Arr<f64>>::u()), top_: JC::new(<Arr<f64>>::u()), und_: JC::new(<Arr<f64>>::u()), la_: JC::new(<Arr<[f64; 3]>>::u()), pi_: JC::new(<Arr<f64>>::u()), pn_: JC::new(<Arr<f64>>::u()), pu_: JC::new(<Arr<f64>>::u()), pv_: JC::new(<Arr<f64>>::u()), rm_: JC::new(<Arr<[f64; 4]>>::u()), pc_: JC::new(<Arr<f64>>::u()), pq_: JC::new(<Arr<f64>>::u()), at_: JC::new(<Arr<[f64; 4]>>::u()), pa_: JC::new(<Arr<f64>>::u()), cy_: JC::new(<Arr<f64>>::u()), sp_: JC::new(<Arr<f64>>::u()), ry_: JC::new(<Ta<f32>>::u()), v_: JC::new(<Ta<f64>>::u()), vg_: JC::new(<Ta<f64>>::u()), w_: JC::new(<Ta<f64>>::u()), wg_: JC::new(<Ta<f64>>::u()), dw_: JC::new(<Ta<f64>>::u()), pcl_: JC::new(<Arr<Arr<f64>>>::u()), lut_: JC::new(<Ta<f32>>::u()), skl_: JC::new(<Ta<f32>>::u()), shd_: JC::new(<Ta<f32>>::u()), lhl_: JC::new(<Arr<f64>>::u()), lhd_: JC::new(<Arr<f64>>::u()), L_: JC::new(<Ta<f64>>::u()), LR_: Cell::new(<[f64; 3]>::u()), wht_: JC::new(<Arr<f64>>::u()), edg_: JC::new(<Arr<f64>>::u()), hc_: JC::new(<Arr<f64>>::u()), fbl_: JC::new(<Arr<f64>>::u()), ryc_: JC::new(<Arr<f64>>::u()), fleet_: JC::new(<Arr<R<S17>>>::u()), belt_: JC::new(<Arr<R<S18>>>::u()), arm_: JC::new(<R<S19>>::u()), wt_: JC::new(<Arr<R<S20>>>::u()), lift_: JC::new(<R<S21>>::u()), dk_: JC::new(<R<S17>>::u()), wav_: JC::new(<Ta<f64>>::u()), pf_: JC::new(<Arr<Arr<f64>>>::u()), pt_: JC::new(<Arr<R<S22>>>::u()), lsh_: JC::new(<Arr<f64>>::u()), rimC_: JC::new(<Arr<f64>>::u()) }); t0.sp_dock_.set(t1.clone()); t1 };;
            self.f_build_934(&S_6926);
        }
        sc_6937 = (if (o_6924.page_.get().some() && !((self.g_IX_6134.dg(o_6924.page_.get())).is_nan())) { self.g_IX_6134.dg(o_6924.page_.get()) } else { ((if (k_6925.wx_.get() == Sym(133)) { (if (k_6925.wind_.get() > ((if (S_6926.d[0].get() == 2.0) { 16 } else { 20 }) as f64)) { 2 } else { 0 }) } else { (if (k_6925.wx_.get() == Sym(134)) { 3 } else { (if (k_6925.wx_.get() == Sym(132)) { 5 } else { (if (k_6925.wx_.get() == Sym(131)) { 9 } else { 11 }) }) }) }) as f64) });
        if first_6927 {
            self.f_init_987(&S_6926, sc_6937, &k_6925);
        }
        if !same(S_6926.d[0].get(), sc_6937) {
            S_6926.d[0].set(sc_6937);;
            S_6926.d[1].set(0.0);;
        }
        {  let t2 = S_6926.d[1].get(); let t3 = (t2 + dt_6928); S_6926.d[1].set(t3);  };
        {  let t4 = S_6926.d[3].get(); let t5 = (t4 + dt_6928); S_6926.d[3].set(t5);  };
        {  let t6 = S_6926.d[2].get(); let t7 = (t6 + self.f_clamp_2_2((k_6925.el_.get() - S_6926.d[2].get()), ((-0.06) * dt_6928), (0.06 * dt_6928))); S_6926.d[2].set(t7);  };
        k_6925.el_.set(S_6926.d[2].get());;
        self.f_weigh_906(&S_6926, sc_6937, dt_6928);
        w_6938 = S_6926.w_.get();
        v_6939 = S_6926.v_.get();
        t_6940 = S_6926.d[3].get();
        D_6941 = self.f_num3_616(&k_6925, 1.0, 0.0, 0.0);
        U_6942 = self.f_num3_616(&k_6925, 0.0, 1.0, 0.0);
        N_6943 = self.f_num3_616(&k_6925, 0.0, 0.0, 1.0);
        dark_6944 = m::min(1.0, (U_6942 + N_6943));
        late_6945 = ((S_6926.d[1].get() > 4.0) || first_6927);
        S_6926.dw_.r().set(0, D_6941);;
        S_6926.dw_.r().set(1, U_6942);;
        S_6926.dw_.r().set(2, N_6943);;
        i_6929 = 0;;
        'l1: while (i_6929 < 10) {
            self.f_tone_907(&S_6926, i_6929, &(if ((i_6929 > 2) && (i_6929 < 7)) { S_6926.wg_.get() } else { w_6938.clone() }), &S_6926.pcl_.r().get(i_6929));
            i_6929 = i_6929 + 1;
        }
        c0_6947 = S_6926.pcl_.r().get(0);
        c1_6948 = S_6926.pcl_.r().get(1);
        c2_6949 = S_6926.pcl_.r().get(2);
        hl_6950 = S_6926.pcl_.r().get(7);
        hd_6951 = S_6926.pcl_.r().get(8);
        sunv_6952 = self.f_val_905(&self.g_SV_6150, &w_6938);
        veil_6953 = self.f_val_905(&self.g_VEIL_6151, &w_6938);
        sto_6954 = self.f_smooth01_150(v_6939.get(11), 0.0, 1.0);
        fog_6955 = self.f_smooth01_150(v_6939.get(4), 0.0, 1.0);
        snow_6956 = self.f_eas_986(Sym(131), ((if ((sc_6937 == 9.0) && late_6945) { 1 } else { 0 }) as f64), 13.0, 10.0, &S_6926, first_6927, dt_6928);
        hail_6957 = self.f_eas_986(Sym(135), ((if ((sc_6937 == 7.0) && late_6945) { 1 } else { 0 }) as f64), 11.0, 9.0, &S_6926, first_6927, dt_6928);
        slu_6958 = self.f_eas_986(Sym(136), ((if ((sc_6937 == 8.0) && late_6945) { 1 } else { 0 }) as f64), 10.0, 9.0, &S_6926, first_6927, dt_6928);
        ice_6959 = self.f_eas_986(Sym(137), ((if ((sc_6937 == 8.0) && late_6945) { 1 } else { 0 }) as f64), 12.0, 7.0, &S_6926, first_6927, dt_6928);
        cap_6960 = self.f_eas_986(Sym(138), (if late_6945 { (Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 20.0, 15.0, 28.0, 0.0, 0.0])).getf(sc_6937) } else { { let t8 = S_6926.d[32].get(); if tr(t8) { t8 } else { 0.0 } } }), 0.5, 0.5, &S_6926, first_6927, dt_6928);
        fro_6961 = self.f_eas_986(Sym(139), (if ((sc_6937 == 8.0) && late_6945) { 1.0 } else { (if (((sc_6937 == 9.0) && late_6945) || ((sc_6937 == 7.0) && late_6945)) { 0.5 } else { 0.0 }) }), 10.0, 8.0, &S_6926, first_6927, dt_6928);
        melt_6962 = self.f_eas_986(Sym(140), ((if ((sc_6937 == 6.0) && (first_6927 || (S_6926.d[1].get() > 5.0))) { 1 } else { 0 }) as f64), 9.0, 7.0, &S_6926, first_6927, dt_6928);
        lamp_6963 = self.f_eas_986(Sym(141), (if ((((dark_6944 > 0.4) || ((sc_6937 > 2.0) && (sc_6937 < 7.0))) || (sc_6937 == 8.0)) || (sc_6937 > 9.0)) { 1.0 } else { 0.15 }), 4.0, 4.0, &S_6926, first_6927, dt_6928);
        wind_6964 = self.f_eas_986(Sym(142), ((if ((sc_6937 == 2.0) && late_6945) { 1 } else { 0 }) as f64), 9.0, 7.0, &S_6926, first_6927, dt_6928);
        self.f_shipTick_966(&S_6926, dt_6928, sc_6937);
        self.f_armTick_967(&S_6926, dt_6928, sc_6937);
        q_6931 = 0;;
        i_2_9736 = 0;;
        'l2: while (i_2_9736 < S_6926.fleet_.r().len()) {
            if ((S_6926.fleet_.r().at(i_2_9736).ph_.get() == 0.0) || ((S_6926.fleet_.r().at(i_2_9736).ph_.get() == 4.0) && (S_6926.fleet_.r().at(i_2_9736).x_.get() < 100.0))) {
                q_6931 = 1;;
            }
            i_2_9736 = i_2_9736 + 1;
        }
        door_6965 = self.f_eas_986(Sym(143), ((if ((sc_6937 == 11.0) && (first_6927 || ((S_6926.d[1].get() > 4.0) && !(q_6931 != 0)))) { 1 } else { 0 }) as f64), 9.0, 8.0, &S_6926, first_6927, dt_6928);
        dr_6966 = self.f_smooth01_150(door_6965, 0.0, 1.0);
        {  let t9 = S_6926.d[10].get(); let t10 = (t9 + ((S_6926.d[9].get() - S_6926.d[10].get()) * m::min(1.0, (dt_6928 * 4.0)))); S_6926.d[10].set(t10);  };
        S_6926.d[13].set(dr_6966);;
        {  let t11 = S_6926.d[20].get(); let t12 = (t11 - (6.5 * dt_6928)); S_6926.d[20].set(t12);  };
        if (S_6926.d[20].get() < ((if (sc_6937 == 1.0) { (-40) } else { (-190) }) as f64)) {
            S_6926.d[20].set(168.0);;
        }
        sx_6967 = self.f_num3_616(&k_6925, 71.0, 54.0, 45.0);
        sy_6968 = self.f_num3_616(&k_6925, 9.0, 20.0, 27.0);
        ec_6969 = ((self.f_clamp_2_0(((36.0 - m::abs((S_6926.d[20].get() - 71.0))) / 6.0), 0, 1) * D_6941) * m::min(1.0, (sunv_6952 * 1.2)));
        dim_6970 = (((0.08 * ec_6969) + ((0.06 * veil_6953) * D_6941)) + (0.12 * sto_6954));
        a_6932 = self.f_clamp_2_0({ let t13 = S_6926.d[31].get(); if tr(t13) { t13 } else { 0.0 } }, 0, 1);;
        {  let t14 = S_6926.d[29].get(); let t15 = (t14 + dt_6928); S_6926.d[29].set(t15);  };
        if (S_6926.d[29].get() > 5.6) {
            S_6926.d[29].set(0.0);;
            S_6926.d[30].set(((S_6926.d[30].get() + 1.0) % 5.0));;
        }
        q_2_9745 = S_6926.d[29].get();;
        fla_6971 = (((self.f_smooth01_150(q_2_9745, 0.1, 0.9) * (1.0 - self.f_smooth01_150(q_2_9745, 1.1, 2.3))) + ((0.5 * self.f_smooth01_150(q_2_9745, 1.9, 2.5)) * (1.0 - self.f_smooth01_150(q_2_9745, 2.7, 4.0)))) * self.f_smooth01_150(v_6939.get(10), 0.3, 1.0));
        fst_6972 = ((self.f_smooth01_150(q_2_9745, 0.1, 0.8) * (1.0 - self.f_smooth01_150(q_2_9745, 1.0, 2.6))) * self.f_smooth01_150(v_6939.get(11), 0.5, 1.0));
        b_6933 = ((self.f_val_905(&self.g_SHW_6155, &w_6938) * sunv_6952) * ((D_6941 * 0.55) + (U_6942 * 0.35)));;
        i_3_9737 = 0;;
        'l3: while (i_3_9737 < 160) {
            q_3_9746 = m::abs(((((i_3_9737 - 26) as f64) - (S_6926.d[20].get() * 1.2)) + 14.0));;
            { let t16 = S_6926.shd_.get(); let t17 = i_3_9737; let t18 = (if (b_6933 < 0.01) { 0.0 } else { (b_6933 * (1.0 - self.f_smooth01_150(q_3_9746, 24.0, 32.0))) }); t16.set(t17, t18); };
            i_3_9737 = i_3_9737 + 1;
        }
        S_6926.d[4].set(lamp_6963);;
        S_6926.d[33].set(dark_6944);;
        q_4_9747 = S_6926.lhd_.get();;
        i_4_9738 = 0;;
        'l4: while (i_4_9738 < 3) {
            a_2_9752 = (((0.62 * D_6941) + (0.66 * U_6942)) + (0.72 * N_6943));;
            q_4_9747.set(i_4_9738, (hd_6951.get(i_4_9738) * a_2_9752));;
            S_6926.lhl_.r().set(i_4_9738, (hl_6950.get(i_4_9738) + (((vg(&([255.0, 244.0, 232.0]), i_4_9738) - hl_6950.get(i_4_9738)) * 0.6) * N_6943)));;
            i_4_9738 = i_4_9738 + 1;
        }
        S_6926.d[34].set((((0.12 * D_6941) + (0.42 * U_6942)) + (0.36 * N_6943)));;
        S_6926.lsh_.set(hd_6951.clone());;
        self.f_lutFill_946(&S_6926, &S_6926.lhl_.get(), &q_4_9747, &S_6926.pcl_.r().get(9), (lamp_6963 * (0.35 + (0.65 * m::max(dark_6944, sto_6954)))), fro_6961, m::max(snow_6956, 0.0));
        {  let t19 = self.f_mix_4(&hl_6950, &Arr::of(vec![255.0, 255.0, 255.0]), ((0.5 * D_6941) + 0.15)); S_6926.wht_.set(t19); };
        {  let t20 = self.f_mix_4(&S_6926.pcl_.r().get(9), &c2_6949, 0.25); S_6926.edg_.set(t20); };
        {  let t21 = self.f_mix_4(&c1_6948, &c2_6949, 0.5); S_6926.hc_.set(t21); };
        self.f_skyPx_947(&S_6926, &c0_6947, &c1_6948, &c2_6949, sx_6967, sy_6968);
        a_3_9753 = (((N_6943 * 0.95) + ((U_6942 * 0.3) * (1.0 - veil_6953))) + 0.0);;
        a_3_9753 = (a_3_9753 * (1.0 - (veil_6953 * 0.8)));;
        if (a_3_9753 > 0.03) {
            i_5_9739 = 0;;
            'l5: while (i_5_9739 < S_6926.star_.r().len()) {
                q_5_9748 = S_6926.star_.r().get(i_5_9739);;
                if (S_6926.open_.r().getif(((q_5_9748.y_.get() * 128.0) + q_5_9748.x_.get())) != 0) {
                    self.f_px_20_0(q_5_9748.x_.get(), q_5_9748.y_.get(), &(if (q_5_9748.c_.get() > 0.7) { Arr::of(vec![255.0, 224.0, 176.0]) } else { Arr::of(vec![232.0, 244.0, 255.0]) }), (((a_3_9753 * (if ((q_5_9748.x_.get() < 62.0) && (q_5_9748.y_.get() < 18.0)) { 0.5 } else { 1.0 })) * q_5_9748.b_.get()) * (0.85 + (0.15 * m::sin(((t_6940 * 0.7) + q_5_9748.p_.get()))))));
                    if (q_5_9748.big_.get() && (q_5_9748.x_.get() > 62.0)) {
                        self.f_px_20_0((q_5_9748.x_.get() + 1.0), q_5_9748.y_.get(), &Arr::of(vec![232.0, 244.0, 255.0]), (a_3_9753 * 0.5));
                    }
                }
                i_5_9739 = i_5_9739 + 1;
            }
        }
        if ((sunv_6952 > 0.02) && (N_6943 < 0.9)) {
            a_4_9754 = ((sunv_6952 * (1.0 - N_6943)) * (1.0 - (0.55 * ec_6969)));;
            self.f_glow_620_0(sx_6967, sy_6968, 20, &self.f_mix_4(&Arr::of(vec![255.0, 251.0, 224.0]), &Arr::of(vec![255.0, 208.0, 112.0]), U_6942), (0.8 * a_4_9754));
            self.f_aaDisc_622(sx_6967, sy_6968, 5.0, &self.f_mix_4(&Arr::of(vec![255.0, 242.0, 160.0]), &Arr::of(vec![255.0, 212.0, 104.0]), U_6942), a_4_9754);
            self.f_aaDisc_622(sx_6967, sy_6968, 3.4, &Arr::of(vec![255.0, 253.0, 240.0]), a_4_9754);
        }
        if ((N_6943 > 0.05) && (veil_6953 < 0.9)) {
            a_5_9755 = (self.f_smooth01_150(N_6943, 0.2, 1.0) * (1.0 - veil_6953));;
            self.f_aaDisc_622(71.0, 8.0, 3.6, &Arr::of(vec![244.0, 236.0, 216.0]), a_5_9755);
            self.f_aaDisc_622(72.6, 6.9, 2.7, &self.f_mix_4(&c0_6947, &c1_6948, 0.6), (a_5_9755 * 0.8));
        }
        if (v_6939.get(9) > 0.01) {
            self.f_comet_984((self.f_smooth01_150(v_6939.get(9), 0.2, 1.0) * (0.9 - (0.2 * D_6941))), (88.0 - ((t_6940 * 0.25) % 6.0)), 6, &self.f_mix_4(&S_6926.wht_.get(), &c2_6949, (0.3 * D_6941)));
        }
        if (veil_6953 > 0.02) {
            {  let t22 = S_6926.d[24].get(); let t23 = (t22 + (dt_6928 * (2.0 + (6.0 * sto_6954)))); S_6926.d[24].set(t23);  };
            self.f_veilPx_948(&S_6926, (veil_6953 * 0.92), &self.f_mix_4(&S_6926.pcl_.r().get(6), &c2_6949, 0.55), &self.f_mix_4(&c1_6948, &c2_6949, 0.4), &self.f_mix_4(&c1_6948, &c0_6947, 0.3), (i32f(S_6926.d[24].get()) | i32i(0)));
        }
        if ((S_6926.d[20].get() < 170.0) && (S_6926.d[20].get() > -40.0)) {
            self.f_sprPx_957(&S_6926, &S_6926.sm_.r().c_.get(), S_6926.d[20].get(), 9.0, 0.9999, (D_6941 * 0.4), U_6942, N_6943, 0.0, &S_6926.hc_.get(), 0.42, 0);
        }
        {  let t24 = self.f_mix_4(&c2_6949, &Arr::of(vec![255.0, 255.0, 255.0]), (((0.7 * D_6941) + (0.25 * U_6942)) + (0.35 * N_6943))); S_6926.rimC_.set(t24); };
        S_6926.d[36].set((((0.95 * D_6941) + (0.75 * U_6942)) + (0.8 * N_6943)));;
        S_6926.d[37].set(N_6943);;
        self.f_lightDir_988(&S_6926, self.f_num3_616(&k_6925, 0.32, (-0.3), 0.05), sx_6967, sy_6968);
        {  let t25 = S_6926.d[27].get(); let t26 = (t25 + (dt_6928 * ((1.5 + (2.2 * wind_6964)) + sto_6954))); S_6926.d[27].set(t26);  };
        {  let t27 = S_6926.d[28].get(); let t28 = (t27 + (dt_6928 * ((2.3 + (5.0 * wind_6964)) + (2.5 * sto_6954)))); S_6926.d[28].set(t28);  };
        q_6_9749 = self.f_mix_4(&S_6926.pcl_.r().get(5), &Arr::of(vec![48.0, 68.0, 140.0]), 0.5);;
        a_6_9756 = self.f_val_905(&self.g_COVER_6149, &w_6938);;
        self.f_planetPx_949(&S_6926, &S_6926.pcl_.r().get(3), &S_6926.pcl_.r().get(4), &self.f_mix_4(&S_6926.pcl_.r().get(5), &S_6926.pcl_.r().get(4), 0.3), &(if (v_6939.get(10) > 0.01) { self.f_mix_4(&S_6926.pcl_.r().get(6), &Arr::of(vec![255.0, 255.0, 255.0]), ((0.5 * v_6939.get(10)) * (D_6941 + (0.4 * N_6943)))) } else { S_6926.pcl_.r().get(6) }), &self.f_mix_4(&q_6_9749, &c0_6947, (0.55 * dark_6944)), S_6926.L_.r().get(0), S_6926.L_.r().get(1), S_6926.L_.r().get(2), S_6926.d[27].get(), S_6926.d[28].get(), (1.02 - (a_6_9756 * 0.92)), m::max((wind_6964 * 0.6), (0.4 * v_6939.get(3))), self.f_val_905(&self.g_CYC_6152, &w_6938), (((((0.3 * N_6943) + ((0.14 + (0.24 * v_6939.get(3))) * D_6941)) + (0.12 * U_6942)) + ((0.2 * U_6942) * veil_6953)) + ((0.34 * U_6942) * v_6939.get(10))), (((U_6942 * 0.95) + (N_6943 * 0.75)) * (1.0 - (0.5 * veil_6953))));
        self.f_airPx_951(&S_6926, &self.f_mix_4(&c2_6949, &(if (U_6942 > 0.3) { S_6926.pcl_.r().get(9) } else { Arr::of(vec![255.0, 255.0, 255.0]) }), 0.4), (0.95 - (0.3 * veil_6953)), S_6926.L_.r().get(3), S_6926.L_.r().get(4), (((0.6 * D_6941) + (0.35 * U_6942)) + (0.4 * N_6943)));
        self.f_rimPx_950(&S_6926, &S_6926.rimC_.get(), S_6926.d[36].get(), S_6926.L_.r().get(3), S_6926.L_.r().get(4));
        a_7_9757 = (self.f_val_905(&self.g_AUR_6153, &w_6938) * ((N_6943 + (0.35 * U_6942)) + (D_6941 * m::max((0.75 * sto_6954), (0.3 * wind_6964)))));;
        if (a_7_9757 > 0.03) {
            self.f_auroraPx_952(&S_6926, a_7_9757, &self.f_C_1(&(if (sto_6954 > 0.5) { Arr::of(vec![124.0, 255.0, 192.0]) } else { Arr::of(vec![132.0, 255.0, 208.0]) })), &self.f_C_1(&(if (sto_6954 > 0.5) { Arr::of(vec![255.0, 112.0, 200.0]) } else { Arr::of(vec![108.0, 196.0, 255.0]) })));
        }
        if (fla_6971 > 0.02) {
            self.f_flashPx_953(&S_6926, fla_6971, self.g_FLP_6182.getf(S_6926.d[30].get()));
        }
        if (fst_6972 > 0.02) {
            self.f_flashPx_953(&S_6926, (fst_6972 * 0.8), self.g_FLP_6182.getf(((S_6926.d[30].get() + 2.0) % 5.0)));
        }
        {  let t29 = S_6926.d[22].get(); let t30 = (t29 - (5.2 * dt_6928)); S_6926.d[22].set(t30);  };
        if (S_6926.d[22].get() < -110.0) {
            if (sc_6937 < 10.0) {
                S_6926.d[22].set(132.0);;
                S_6926.d[21].set(((if (sc_6937 == 7.0) { 1 } else { 0 }) as f64));;
            } else {
                S_6926.d[22].set(-110.0);;
            }
        }
        if ((S_6926.d[22].get() > -20.0) && (S_6926.d[22].get() < 131.0)) {
            y_6935 = (25.0 - (3.0 * m::sin(((S_6926.d[22].get() + 10.0) / 45.0))));;
            q_7_9750 = S_6926.d[38].get();;
            self.f_drawRock_874(&S_6926.rk_.get(), S_6926.d[22].get(), y_6935, 6.2, (0.4 + (t_6940 * 0.12)), (0.7 + (t_6940 * 0.05)), S_6926.LR_.get(), &(if tr(S_6926.d[21].get()) { self.f_rockLut_879(&self.f_mix_4(&S_6926.wht_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), &self.f_mix_4(&Arr::of(vec![168.0, 220.0, 255.0]), &hl_6950, 0.3), &self.f_mix_4(&Arr::of(vec![92.0, 156.0, 224.0]), &hd_6951, 0.4)) } else { self.f_rockLut_879(&self.f_mix_4(&Arr::of(vec![216.0, 180.0, 200.0]), &hl_6950, 0.4), &self.f_mix_4(&Arr::of(vec![160.0, 124.0, 168.0]), &hd_6951, 0.4), &self.f_mix_4(&Arr::of(vec![92.0, 72.0, 128.0]), &hd_6951, 0.3)) }));
            self.f_sprPx_957(&S_6926, &S_6926.sm_.r().y_.get(), (S_6926.d[22].get() + 11.5), (y_6935 + 0.5), 0.9999, D_6941, U_6942, N_6943, 0.0, &S_6926.hc_.get(), (0.12 + (0.4 * fog_6955)), 0);
            self.f_flameL_991((S_6926.d[22].get() + 17.0), (y_6935 + 1.0), (5.0 + (1.2 * m::sin((t_6940 * 7.0)))));
        }
        {  let t31 = S_6926.d[23].get(); let t32 = (t31 - ((if (S_6926.d[23].get() > 60.0) { 5.5 } else { 5.5 }) * dt_6928)); S_6926.d[23].set(t32);  };
        if (S_6926.d[23].get() < -70.0) {
            S_6926.d[23].set(118.0);;
        }
        if ((S_6926.d[23].get() < 116.0) && (S_6926.d[23].get() > -8.0)) {
            self.f_sprPx_957(&S_6926, &S_6926.sm_.r().t_.get(), S_6926.d[23].get(), (53.0 + (1.2 * m::sin((t_6940 * 0.6)))), 0.9999, D_6941, U_6942, N_6943, 0.0, &S_6926.hc_.get(), (0.08 + (0.4 * fog_6955)), 0);
            if (((t_6940 * 0.7) % 1.0) < 0.5) {
                self.f_flameL_991((S_6926.d[23].get() + 5.5), (53.5 + (1.2 * m::sin((t_6940 * 0.6)))), 3.0);
            }
        }
        if ((wind_6964 > 0.02) || (sto_6954 > 0.02)) {
            {  let t33 = S_6926.d[26].get(); let t34 = (t33 + (dt_6928 * (26.0 + (16.0 * sto_6954)))); S_6926.d[26].set(t34);  };
            if (wind_6964 > 0.02) {
                self.f_plasmaPx_954(&S_6926, (wind_6964 * (0.95 - (0.1 * D_6941))), &self.f_mix_4(&Arr::of(vec![255.0, 251.0, 208.0]), &Arr::of(vec![176.0, 255.0, 224.0]), N_6943), &self.f_mix_4(&(if (U_6942 > 0.4) { Arr::of(vec![255.0, 156.0, 80.0]) } else { Arr::of(vec![255.0, 224.0, 112.0]) }), &Arr::of(vec![64.0, 216.0, 168.0]), N_6943), S_6926.d[26].get());
            }
            if (sto_6954 > 0.02) {
                self.f_plasmaPx_954(&S_6926, sto_6954, &self.f_C_1(&Arr::of(vec![255.0, 216.0, 160.0])), &self.f_C_1(&Arr::of(vec![255.0, 92.0, 128.0])), S_6926.d[26].get());
            }
            self.f_motes_983(&S_6926, t_6940, m::max(wind_6964, (sto_6954 * 0.8)), &self.f_mix_4(&Arr::of(vec![255.0, 244.0, 176.0]), &Arr::of(vec![255.0, 208.0, 176.0]), sto_6954), 0.2);
        }
        a_8_9758 = (if ((sc_6937 > 4.0) && (sc_6937 < 10.0)) { 1 } else { 0 });;
        if (((a_8_9758 != 0) && !same(S_6926.d[19].get(), sc_6937)) && (first_6927 || (S_6926.d[17].get() < 0.06))) {
            S_6926.d[19].set(sc_6937);;
            S_6926.d[18].set((sc_6937 - 5.0));;
        }
        if ((a_8_9758 != 0) && !same(S_6926.d[19].get(), sc_6937)) {
            a_8_9758 = 0;;
        }
        {  let t35 = (if first_6927 { (a_8_9758 as f64) } else { self.f_clamp_2_0((S_6926.d[17].get() + (if (a_8_9758 != 0) { (if (S_6926.d[1].get() > 3.0) { (dt_6928 / 8.0) } else { 0.0 }) } else { ((-dt_6928) / 3.5) })), 0, 1) }); S_6926.d[17].set(t35); };
        self.f_fallTick_973(&S_6926, i64f(m::round(((S_6926.d[17].get() * S_6926.d[17].get()) * vgf(&([46.0, 170.0, 62.0, 90.0, 92.0]), S_6926.d[18].get())))), S_6926.d[18].get(), dt_6928, first_6927, f64::NAN);
        q_8_9751 = self.f_mix_4(&c2_6949, &Arr::of(vec![255.0, 255.0, 255.0]), (0.72 - (0.2 * N_6943)));;
        if ((((v_6939.get(6) > 0.0) || (S_6926.wt_.r().at(0).x_.get() > -13.0)) || (S_6926.wt_.r().at(1).x_.get() > -13.0)) || (S_6926.wt_.r().at(2).x_.get() > -13.0)) {
            b_2_9762 = 1;;
        } else {
            b_2_9762 = 0;;
        }
        if ((S_6926.d[18].get() == 0.0) && (S_6926.d[17].get() > 0.05)) {
            self.f_ripples_976(&S_6926, S_6926.d[17].get(), &q_8_9751);
        }
        self.f_fallPx_979(&S_6926, true, &q_8_9751, &S_6926.wht_.get());
        if (b_2_9762 != 0) {
            self.f_waiters_978(&S_6926, dt_6928, (sc_6937 == 6.0), first_6927, D_6941, U_6942, N_6943, (0.4 * fog_6955));
        }
        if (melt_6962 > 0.02) {
            self.f_runnels_977(&S_6926, melt_6962, &q_8_9751, &S_6926.wht_.get());
        }
        if (fog_6955 > 0.02) {
            {  let t36 = S_6926.d[25].get(); let t37 = (t36 + (dt_6928 * 2.6)); S_6926.d[25].set(t37);  };
            self.f_fogPx_955(&S_6926, (fog_6955 * 0.86), &self.f_mix_4(&c2_6949, &S_6926.pcl_.r().get(6), 0.3), (i32f(S_6926.d[25].get()) | i32i(0)), 0, 0);
        }
        i_6_9740 = 0;;
        'l6: while (i_6_9740 < S_6926.fleet_.r().len()) {
            if (S_6926.fleet_.r().at(i_6_9740).ph_.get() == 0.0) {
                self.f_shipDraw_989(&S_6926, &S_6926.fleet_.r().get(i_6_9740), D_6941, U_6942, N_6943, dim_6970, fog_6955, snow_6956, dt_6928);
            }
            i_6_9740 = i_6_9740 + 1;
        }
        if (dr_6966 > 0.005) {
            self.f_doorPx_962(&S_6926, dr_6966, &self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 120.0, 104.0]), &Arr::of(vec![255.0, 176.0, 144.0]), (0.4 * fst_6972)), &c2_6949, 0.3), D_6941);
        }
        i_7_9741 = 0;;
        'l7: while (i_7_9741 < S_6926.fleet_.r().len()) {
            if (S_6926.fleet_.r().at(i_7_9741).ph_.get() > 0.0) {
                self.f_shipDraw_989(&S_6926, &S_6926.fleet_.r().get(i_7_9741), D_6941, U_6942, N_6943, dim_6970, fog_6955, snow_6956, dt_6928);
            }
            i_7_9741 = i_7_9741 + 1;
        }
        self.f_clampPx_969(&S_6926, S_6926.d[7].get(), D_6941, U_6942, N_6943, dim_6970);
        i_8_9742 = 0;;
        'l8: while (i_8_9742 < S_6926.belt_.r().len()) {
            self.f_sprPx_957(&S_6926, &S_6926.bs_.r().get(S_6926.belt_.r().at(i_8_9742).c_.get()), S_6926.belt_.r().at(i_8_9742).x_.get(), 42.5, 0.9999, D_6941, U_6942, N_6943, dim_6970, &S_6926.hc_.get(), 0.0, 0);
            i_8_9742 = i_8_9742 + 1;
        }
        self.f_placePx_956(&S_6926, D_6941, U_6942, N_6943, dim_6970, &S_6926.fbl_.get(), (S_6926.d[10].get() * 0.75), &self.f_C_1(&(if (sto_6954 > 0.5) { Arr::of(vec![255.0, 156.0, 168.0]) } else { Arr::of(vec![240.0, 224.0, 255.0]) })), (0.42 * m::max(fla_6971, fst_6972)));
        self.f_beltPx_992(&S_6926, D_6941, U_6942, N_6943, dim_6970);
        self.f_liftPx_993(&S_6926, D_6941, U_6942, N_6943, dim_6970);
        if (ice_6959 > 0.02) {
            self.f_iciclePx_982(&S_6926, ice_6959, &self.f_mix_4(&S_6926.wht_.get(), &Arr::of(vec![184.0, 220.0, 255.0]), 0.3), t_6940);
        }
        if (((snow_6956 > 0.02) || (hail_6957 > 0.02)) || (slu_6958 > 0.02)) {
            self.f_capsPx_980(&S_6926, snow_6956, hail_6957, slu_6958, &S_6926.wht_.get(), &self.f_mix_4(&S_6926.wht_.get(), &hd_6951, 0.4), &self.f_mix_4(&hl_6950, &hd_6951, 0.35));
        }
        self.f_lampsPx_994(&S_6926, lamp_6963, t_6940, sto_6954, dark_6944, S_6926.d[12].get());
        self.f_armPx_968(&S_6926, D_6941, U_6942, N_6943, dim_6970, snow_6956);
        a_9_9759 = (self.f_val_905(&self.g_RAY_6156, &w_6938) * U_6942);;
        if (a_9_9759 > 0.02) {
            self.f_rayPx_961(&S_6926, &S_6926.ryc_.get(), (a_9_9759 * 0.55));
        }
        a_10_9760 = (self.f_val_905(&self.g_BEAM_6157, &w_6938) * (((0.28 * N_6943) + (0.2 * U_6942)) + (0.24 * fog_6955)));;
        if (a_10_9760 > 0.02) {
            self.f_beamPx_960(53.5, 38.0, ((-0.12) + (0.3 * m::sin((t_6940 * 0.35)))), 0.17, 58.0, &self.f_C_1(&Arr::of(vec![255.0, 240.0, 192.0])), (a_10_9760 * 1.6));
            self.f_beamPx_960(((113 - 5) as f64), 11.0, (2.55 + (0.28 * m::sin(((t_6940 * 0.27) + 2.0)))), 0.16, 62.0, &self.f_C_1(&Arr::of(vec![208.0, 240.0, 255.0])), (a_10_9760 * 1.25));
            if (N_6943 > 0.05) {
                i_9_9743 = 0;;
                'l9: while (i_9_9743 < 4) {
                    self.f_beamPx_960(((61 + (i_9_9743 * 12)) as f64), 53.0, (3.141592653589793 / 2.0), 0.7, 11.0, &self.f_C_1(&Arr::of(vec![255.0, 216.0, 144.0])), (N_6943 * 0.4));
                    i_9_9743 = i_9_9743 + 1;
                }
            }
        }
        self.f_fallPx_979(&S_6926, false, &self.f_mix_4(&S_6926.wht_.get(), &hd_6951, 0.3), &S_6926.wht_.get());
        self.f_puffs_971(&S_6926, dt_6928, &S_6926.wht_.get());
        if (S_6926.d[8].get() > 0.0) {
            i_10_9744 = 0;;
            'l10: while (i_10_9744 < 2) {
                a_11_9761 = self.f_hsh_84_1(((t_6940 * 31.0) + ((i_10_9744 * 7) as f64)));;
                if (self.f_hsh_84_1(((t_6940 * 17.0) + (i_10_9744 as f64))) < 0.5) {
                    self.f_puff_972_3(&S_6926, (if (i_10_9744 != 0) { 91 } else { 65 }), 40, ((a_11_9761 - 0.5) * 34.0), (-6.0 - (20.0 * self.f_hsh_84_1(((t_6940 * 13.0) + (i_10_9744 as f64))))), (0.55 + (a_11_9761 * 0.5)), 1);
                }
                i_10_9744 = i_10_9744 + 1;
            }
        }
        if (fog_6955 > 0.02) {
            self.f_fogPx_955(&S_6926, (fog_6955 * 0.34), &self.f_mix_4(&c2_6949, &S_6926.pcl_.r().get(6), 0.4), (i32f((S_6926.d[25].get() * 1.9)) | i32i(0)), 29, 22);
        }
    }

    fn f___frame_996(&self, op_7055: f64, t_7056: f64, dt_7057: f64, tod_7058: Sym, wx_7059: Sym, wind_7060: f64, page_7061: Sym, haze_7062: f64, lights_7063: bool, k_7064: f64, tt_7065: f64, p_7066: f64) {
        let mut o_7067: R<S0> = <R<S0>>::u();
        if (op_7055 == 9.0) {
            self.g___c_308.st_.set(R::new(S1 { ev_: JC::new(R::new(S2 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S3>>::u()), sp_dock_: JC::new(<R<S4>>::u()) }));;
            return;
        }
        o_7067 = R::new(S0 { tod_: Cell::new(tod_7058), wx_: Cell::new(wx_7059), wind_: Cell::new(wind_7060), haze_: Cell::new(haze_7062), lights_: Cell::new(lights_7063), future_: Cell::new(wx_7059), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7061) });
        self.g___c_308.t_.set(t_7056);;
        self.g___c_308.dt_.set(dt_7057);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_985(&self.g___c_308, &o_7067);
        self.f_noClip_19();
    }

    fn f_anon_917(&self, x_6311: f64) -> f64 {
        return (if (x_6311 < 13.0) { 5.0 } else { (if (x_6311 < 42.0) { 10.0 } else { ((10.0 - (5.0 * m::sin((m::min(1.0, ((x_6311 - 41.0) / 4.0)) * 1.57)))) + (if (x_6311 > 46.0) { (((x_6311 - 46.0) * (x_6311 - 46.0)) * 0.32) } else { 0.0 })) }) });
    }

    fn f_anon_919(&self, x_6313: f64) -> f64 {
        return (if (x_6313 < 24.0) { 9.0 } else { (if (x_6313 < 30.0) { (9.0 - ((x_6313 - 23.0) * 0.8)) } else { (if (x_6313 < 46.0) { 4.0 } else { (4.0 + (((x_6313 - 45.0) * (x_6313 - 45.0)) * 0.038)) }) }) });
    }

    fn f_anon_921(&self, x_6315: f64) -> f64 {
        return (if (x_6315 < 46.0) { 12.0 } else { (if (x_6315 < 52.0) { 6.0 } else { (7.0 + ((x_6315 - 51.0) * 1.4)) }) });
    }

    fn f_anon_923(&self, x_6317: f64) -> f64 {
        return (if (x_6317 < 27.0) { (7.0 - (x_6317 - 25.0)) } else { (if (x_6317 > 43.0) { (5.0 + (x_6317 - 43.0)) } else { 5.0 }) });
    }

    fn f_anon_925(&self, x_6319: f64) -> f64 {
        return (if (x_6319 < 15.0) { 4.0 } else { (if (x_6319 < 45.0) { 11.0 } else { (7.0 + (if (x_6319 > 48.0) { ((x_6319 - 48.0) * 0.8) } else { 0.0 })) }) });
    }

    fn f_anon_928(&self, x_6324: f64) -> f64 {
        return (if (x_6324 < 3.0) { (4.0 - (x_6324 * 0.7)) } else { 1.6 });
    }

    fn f_anon_930(&self, x_6326: f64) -> f64 {
        return ((if (x_6326 < 2.0) { 2 } else { 1 }) as f64);
    }

    fn f_anon_932(&self, x_6328: f64) -> f64 {
        return (if (x_6328 < 24.0) { (7.4 - (x_6328 * 0.12)) } else { (if (x_6328 < 42.0) { 4.4 } else { (if (x_6328 < 46.0) { (4.4 - ((x_6328 - 41.0) * 0.7)) } else { (1.5 + (if (x_6328 > 56.0) { ((x_6328 - 56.0) * 1.2) } else { 0.0 })) }) }) });
    }

    fn call0(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            917 => self.f_anon_917(a0_),
            919 => self.f_anon_919(a0_),
            921 => self.f_anon_921(a0_),
            923 => self.f_anon_923(a0_),
            925 => self.f_anon_925(a0_),
            928 => self.f_anon_928(a0_),
            930 => self.f_anon_930(a0_),
            932 => self.f_anon_932(a0_),
            _ => undef_fn(f_),
        }
    }

    fn f_anon_918(&self, x_6312: f64) -> f64 {
        return (if (x_6312 < 8.0) { (16.0 + ((x_6312 - 4.0) * 0.5)) } else { (if (x_6312 < 44.0) { 18.0 } else { (18.0 - (((x_6312 - 43.0) * (x_6312 - 43.0)) * 0.1)) }) });
    }

    fn f_anon_920(&self, x_6314: f64) -> f64 {
        return (if (x_6314 < 10.0) { (11.0 + ((x_6314 - 3.0) * 0.4)) } else { (if (x_6314 < 40.0) { 14.0 } else { (14.0 - (((x_6314 - 39.0) * (x_6314 - 39.0)) * 0.0085)) }) });
    }

    fn f_anon_922(&self, x_6316: f64) -> f64 {
        return (if (x_6316 < 9.0) { (15.0 + ((x_6316 - 4.0) * 0.6)) } else { (if (x_6316 < 46.0) { 18.0 } else { (18.0 - (((x_6316 - 45.0) * (x_6316 - 45.0)) * 0.06)) }) });
    }

    fn f_anon_924(&self, x_6318: f64) -> f64 {
        return 12.0;
    }

    fn f_anon_926(&self, x_6320: f64) -> f64 {
        return (if (x_6320 < 48.0) { 18.0 } else { (18.0 - ((x_6320 - 47.0) * 0.9)) });
    }

    fn f_anon_929(&self, x_6325: f64) -> f64 {
        return (if (x_6325 < 3.0) { (5.0 + (x_6325 * 0.4)) } else { 6.0 });
    }

    fn f_anon_931(&self, x_6327: f64) -> f64 {
        return 5.0;
    }

    fn f_anon_933(&self, x_6329: f64) -> f64 {
        return (if (x_6329 < 24.0) { (8.0 + (x_6329 * 0.09)) } else { (if (x_6329 < 50.0) { 10.0 } else { (10.0 - ((x_6329 - 49.0) * 0.25)) }) });
    }

    fn call1(&self, f_: u16, a0_: f64) -> f64 {
        match f_ {
            918 => self.f_anon_918(a0_),
            920 => self.f_anon_920(a0_),
            922 => self.f_anon_922(a0_),
            924 => self.f_anon_924(a0_),
            926 => self.f_anon_926(a0_),
            929 => self.f_anon_929(a0_),
            931 => self.f_anon_931(a0_),
            933 => self.f_anon_933(a0_),
            _ => undef_fn(f_),
        }
    }
}
