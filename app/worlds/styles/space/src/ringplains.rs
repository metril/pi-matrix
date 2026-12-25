// Converted from the JS world "ringplains" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("ringplains.bin");
static BLOBS: [&[u8]; 3] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("meteor", 700.0, 5.0).night().ok(|q| q.clear),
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
    sp_ring2_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), sp_ring2_: Ld::ld(r) } } }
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
    /// gn rn sc since el clk fs rgi cn wo ro od md ft fn2 live wd x rw rd2 go ps gn2 slt flood liq wet sln
    d: [Cell<f64>; 28],
    x: Extra<f64>,
    star_: JC<Arr<R<S12>>>,
    nz_: JC<Ta<f32>>,
    g1_: JC<Ta<f32>>,
    oc_: JC<Arr<Ta<f32>>>,
    fn__: JC<Ta<f32>>,
    tx_: JC<Ta<u8>>,
    gi_: JC<Ta<i32>>,
    gx_: JC<Ta<f32>>,
    ga_: JC<Ta<f32>>,
    gt_: JC<Ta<i32>>,
    gl_: JC<Ta<i32>>,
    gs_: JC<Ta<u8>>,
    ri_: JC<Ta<i32>>,
    rb_: JC<Ta<u8>>,
    ra_: JC<Ta<f32>>,
    rt_: JC<Ta<i32>>,
    rf_: JC<Ta<i32>>,
    rx_: JC<Ta<f32>>,
    rz_: JC<Ta<f32>>,
    rs_: JC<Ta<f32>>,
    rd_: JC<Ta<u8>>,
    pt_: JC<Ta<u8>>,
    cr_: JC<Ta<u8>>,
    so_: JC<Ta<f32>>,
    hp_: JC<Ta<f32>>,
    dn_: JC<Ta<f32>>,
    mid_: JC<R<S16>>,
    near_: JC<R<S16>>,
    sm_: JC<R<S16>>,
    cu_: JC<Arr<R<S17>>>,
    ht_: JC<Ta<f64>>,
    v_: JC<Ta<f64>>,
    vg_: JC<Ta<f64>>,
    pr_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    wg_: JC<Ta<f64>>,
    dw_: JC<Ta<f64>>,
    pc_: JC<Arr<Arr<f64>>>,
    sk_: JC<Ta<f32>>,
    lv_: JC<Arr<Arr<f64>>>,
    al_: JC<Ta<f32>>,
    lutG_: JC<Ta<f32>>,
    lutR_: JC<Ta<f32>>,
    L_: Cell<[f64; 3]>,
    rl_: JC<Ta<f32>>,
    rr_: JC<Ta<f32>>,
    trk_: JC<Ta<f32>>,
    GC_: JC<R<S11>>,
    pp_: JC<Arr<R<S18>>>,
    rg_: JC<Arr<Arr<f64>>>,
    gt2_: JC<Arr<Arr<f64>>>,
    cx_: JC<Arr<f64>>,
    sl_: JC<Arr<f64>>,
    fall_: JC<Arr<Arr<f64>>>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), star_: Ld::ld(r), nz_: Ld::ld(r), g1_: Ld::ld(r), oc_: Ld::ld(r), fn__: Ld::ld(r), tx_: Ld::ld(r), gi_: Ld::ld(r), gx_: Ld::ld(r), ga_: Ld::ld(r), gt_: Ld::ld(r), gl_: Ld::ld(r), gs_: Ld::ld(r), ri_: Ld::ld(r), rb_: Ld::ld(r), ra_: Ld::ld(r), rt_: Ld::ld(r), rf_: Ld::ld(r), rx_: Ld::ld(r), rz_: Ld::ld(r), rs_: Ld::ld(r), rd_: Ld::ld(r), pt_: Ld::ld(r), cr_: Ld::ld(r), so_: Ld::ld(r), hp_: Ld::ld(r), dn_: Ld::ld(r), mid_: Ld::ld(r), near_: Ld::ld(r), sm_: Ld::ld(r), cu_: Ld::ld(r), ht_: Ld::ld(r), v_: Ld::ld(r), vg_: Ld::ld(r), pr_: Ld::ld(r), w_: Ld::ld(r), wg_: Ld::ld(r), dw_: Ld::ld(r), pc_: Ld::ld(r), sk_: Ld::ld(r), lv_: Ld::ld(r), al_: Ld::ld(r), lutG_: Ld::ld(r), lutR_: Ld::ld(r), L_: Ld::ld(r), rl_: Ld::ld(r), rr_: Ld::ld(r), trk_: Ld::ld(r), GC_: Ld::ld(r), pp_: Ld::ld(r), rg_: Ld::ld(r), gt2_: Ld::ld(r), cx_: Ld::ld(r), sl_: Ld::ld(r), fall_: Ld::ld(r) } } }
static K_S6: [Sym; 28] = [Sym(146), Sym(147), Sym(148), Sym(149), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157), Sym(158), Sym(159), Sym(160), Sym(161), Sym(162), Sym(122), Sym(163), Sym(164), Sym(165), Sym(166), Sym(167), Sym(168), Sym(140), Sym(141), Sym(143), Sym(169)];
#[inline] fn K_S6_(k: Sym) -> Option<usize> { match k.0 { 146 => Some(0), 147 => Some(1), 148 => Some(2), 149 => Some(3), 150 => Some(4), 151 => Some(5), 152 => Some(6), 153 => Some(7), 154 => Some(8), 155 => Some(9), 156 => Some(10), 157 => Some(11), 158 => Some(12), 159 => Some(13), 160 => Some(14), 161 => Some(15), 162 => Some(16), 122 => Some(17), 163 => Some(18), 164 => Some(19), 165 => Some(20), 166 => Some(21), 167 => Some(22), 168 => Some(23), 140 => Some(24), 141 => Some(25), 143 => Some(26), 169 => Some(27), _ => None } }
impl S6 {
    fn dg(&self, k: Sym) -> f64 { match K_S6_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S6_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S24>>,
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
    g_: JC<Arr<Arr<f64>>>,
    ck_: JC<Arr<f64>>,
    lip_: JC<Arr<f64>>,
    far_: JC<Arr<f64>>,
    snow_: Cell<f64>,
    slu_: Cell<f64>,
    hail_: Cell<f64>,
    run_: Cell<f64>,
    rn_: JC<Arr<f64>>,
    cg_: Cell<f64>,
    roll_: Cell<f64>,
    band_: Cell<f64>,
    path_: Cell<f64>,
    sun_: JC<Arr<f64>>,
    wh_: JC<Arr<f64>>,
    hs_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    s2_: JC<Arr<f64>>,
    w1_: JC<Arr<f64>>,
    w3_: JC<Arr<f64>>,
    w2_: JC<Arr<f64>>,
    w_: JC<Arr<f64>>,
    lt_: JC<Arr<f64>>,
    rf_: Cell<f64>,
    amp_: Cell<f64>,
    liq_: Cell<f64>,
    wv_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { g_: Ld::ld(r), ck_: Ld::ld(r), lip_: Ld::ld(r), far_: Ld::ld(r), snow_: Ld::ld(r), slu_: Ld::ld(r), hail_: Ld::ld(r), run_: Ld::ld(r), rn_: Ld::ld(r), cg_: Ld::ld(r), roll_: Ld::ld(r), band_: Ld::ld(r), path_: Ld::ld(r), sun_: Ld::ld(r), wh_: Ld::ld(r), hs_: Ld::ld(r), s1_: Ld::ld(r), s2_: Ld::ld(r), w1_: Ld::ld(r), w3_: Ld::ld(r), w2_: Ld::ld(r), w_: Ld::ld(r), lt_: Ld::ld(r), rf_: Ld::ld(r), amp_: Ld::ld(r), liq_: Ld::ld(r), wv_: Ld::ld(r) } } }
pub struct S12 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    b_: Cell<f64>,
    p_: Cell<f64>,
    big_: Cell<bool>,
    c_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { x_: Ld::ld(r), y_: Ld::ld(r), b_: Ld::ld(r), p_: Ld::ld(r), big_: Ld::ld(r), c_: Ld::ld(r) } } }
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
static K_S14: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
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
    n_: Cell<f64>,
    i_: JC<Ta<i32>>,
    d_: JC<Ta<f32>>,
    u_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
    k_: JC<Ta<u8>>,
    g_: JC<Ta<u8>>,
    t_: JC<Ta<u8>>,
    e_: JC<Ta<f32>>,
    cap_: JC<Arr<[f64; 3]>>,
    und_: JC<Arr<[f64; 2]>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { n_: Ld::ld(r), i_: Ld::ld(r), d_: Ld::ld(r), u_: Ld::ld(r), m_: Ld::ld(r), k_: Ld::ld(r), g_: Ld::ld(r), t_: Ld::ld(r), e_: Ld::ld(r), cap_: Ld::ld(r), und_: Ld::ld(r) } } }
pub struct S17 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    m_: JC<Ta<u8>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { w_: Ld::ld(r), h_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S18 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    k_: Cell<f64>,
    on_: Cell<f64>,
    vy_: Cell<f64>,
    vx_: Cell<f64>,
    b_: Cell<f64>,
    g_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), k_: Ld::ld(r), on_: Ld::ld(r), vy_: Ld::ld(r), vx_: Ld::ld(r), b_: Ld::ld(r), g_: Ld::ld(r) } } }
pub struct S19 {
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 {  } } }
pub struct S20 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    s_: JC<Arr<[f64; 4]>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { w_: Ld::ld(r), h_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S21 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 12] = [Sym(136), Sym(170), Sym(171), Sym(137), Sym(172), Sym(133), Sym(173), Sym(139), Sym(174), Sym(135), Sym(175), Sym(134)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 170 => Some(1), 171 => Some(2), 137 => Some(3), 172 => Some(4), 133 => Some(5), 173 => Some(6), 139 => Some(7), 174 => Some(8), 135 => Some(9), 175 => Some(10), 134 => Some(11), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> f64 { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
    _0_: Cell<[f64; 2]>,
    _1_: JC<Arr<[f64; 4]>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { _0_: Ld::ld(r), _1_: Ld::ld(r) } } }
pub struct S23 {
    rn_: JC<Arr<f64>>,
    wh_: JC<Arr<f64>>,
    hs_: JC<Arr<f64>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { rn_: Ld::ld(r), wh_: Ld::ld(r), hs_: Ld::ld(r) } } }
pub struct S24 {
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S9>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S14>,
    g_SKY_KEYS_85: Arr<R<S15>>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<i64>,
    g___c_308: R<S7>,
    g___skip_310: Cell<bool>,
    g___dur_311: Cell<f64>,
    g___evd_312: Arr<R<S8>>,
    g_IX_6146: R<S21>,
    g_PAL_6147: Arr<Arr<Arr<[f64; 3]>>>,
    g_OV_6148: Arr<f64>,
    g_VE_6149: Arr<f64>,
    g_SV_6150: Arr<f64>,
    g_STV_6151: Arr<f64>,
    g_NP_6152: Arr<f64>,
    g_GC_6153: Arr<Arr<Arr<f64>>>,
    g_RC_6154: Arr<Arr<Arr<f64>>>,
    g_RA_6155: [f64; 4],
    g_WHITE_6156: Arr<f64>,
    g_ZERO_6157: Arr<f64>,
    g_UU_6166: [f64; 3],
    g_VV_6167: [f64; 3],
    g_NN_6168: [f64; 3],
    g_PK_6172: Arr<Arr<[f64; 4]>>,
    g_ARN_6176: Arr<[f64; 3]>,
    g_ARM_6177: Arr<[f64; 3]>,
    g_CRY_6178: Arr<[f64; 6]>,
    g_CU_6182: Arr<R<S20>>,
    g_CY_6183: [f64; 3],
    g_CSP_6184: [f64; 3],
    g_CRT_6193: Arr<[f64; 5]>,
    g_BOLT_6209: Arr<R<S22>>,
    g_STOPS_6228: [f64; 5],
    g_O5_6231: Arr<f64>,
    g_MOONS_6232: Arr<[f64; 4]>,
}
impl Core for W {
    const ID: &'static str = "ringplains";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_IX_6146: Ld::ld(r), g_PAL_6147: Ld::ld(r), g_OV_6148: Ld::ld(r), g_VE_6149: Ld::ld(r), g_SV_6150: Ld::ld(r), g_STV_6151: Ld::ld(r), g_NP_6152: Ld::ld(r), g_GC_6153: Ld::ld(r), g_RC_6154: Ld::ld(r), g_RA_6155: Ld::ld(r), g_WHITE_6156: Ld::ld(r), g_ZERO_6157: Ld::ld(r), g_UU_6166: Ld::ld(r), g_VV_6167: Ld::ld(r), g_NN_6168: Ld::ld(r), g_PK_6172: Ld::ld(r), g_ARN_6176: Ld::ld(r), g_ARM_6177: Ld::ld(r), g_CRY_6178: Ld::ld(r), g_CU_6182: Ld::ld(r), g_CY_6183: Ld::ld(r), g_CSP_6184: Ld::ld(r), g_CRT_6193: Ld::ld(r), g_BOLT_6209: Ld::ld(r), g_STOPS_6228: Ld::ld(r), g_O5_6231: Ld::ld(r), g_MOONS_6232: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_989(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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
        let mut c_2_7160: Arr<f64> = <Arr<f64>>::u();
        c_2_7160 = self.f_C_1(&c_339);;
        r_340 = self.f_lin_9(c_2_7160.get(0));
        g_341 = self.f_lin_9(c_2_7160.get(1));
        b_342 = self.f_lin_9(c_2_7160.get(2));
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
        let mut l_2_7161: f64 = f64::NAN;
        let mut m_2_7162: f64 = f64::NAN;
        let mut s_2_7163: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_7161 = ((l_347 * l_347) * l_347);;
        m_2_7162 = ((m_348 * m_348) * m_348);;
        s_2_7163 = ((s_349 * s_349) * s_349);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_7161) - (3.3077115913 * m_2_7162)) + (0.2309699292 * s_2_7163))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7161) + (2.6097574011 * m_2_7162)) - (0.3413193965 * s_2_7163))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7161) - (0.7034186147 * m_2_7162)) + (1.707614701 * s_2_7163))) as f64)]);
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

    fn f_wk_88(&self, c_813: &R<S7>, o_814: &R<S0>) -> R<S10> {
        let mut s_815: R<S5> = <R<S5>>::u();
        let mut T_816: R<S13> = <R<S13>>::u();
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

    fn f_mkStars_623(&self, n_4172: i64, y1_4173: i64, seed_4174: i64) -> Arr<R<S12>> {
        let mut r_4175: RngF = <RngF>::u();
        let mut a_4176: Arr<R<S12>> = <Arr<R<S12>>>::u();
        let mut i_4177: i64 = 0;
        r_4175 = RngF::of((seed_4174 as f64));
        a_4176 = Arr::<R<S12>>::of(vec![]);
        i_4177 = 0;;
        'l1: while (i_4177 < n_4172) {
            let _ = a_4176.clone().push({ let t0: f64 = (i64f(m::floor((r_4175.clone().next() * 128.0))) as f64); let t1: f64 = (i64f(m::floor((r_4175.clone().next() * (y1_4173 as f64)))) as f64); let t2: f64 = (0.45 + (r_4175.clone().next() * 0.55)); let t3: f64 = (r_4175.clone().next() * 6.28); let t4: bool = (r_4175.clone().next() > 0.88); let t5: f64 = r_4175.clone().next(); R::new(S12 { x_: Cell::new(t0), y_: Cell::new(t1), b_: Cell::new(t2), p_: Cell::new(t3), big_: Cell::new(t4), c_: Cell::new(t5) }) });
            i_4177 = i_4177 + 1;
        }
        return a_4176.clone();
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_7306: f64 = f64::NAN;
        n_2_7306 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7306 - (i64f(m::floor(n_2_7306)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_7306: f64 = f64::NAN;
        n_2_7306 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7306 - (i64f(m::floor(n_2_7306)) as f64));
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
        let mut xf_2_8500: f64 = f64::NAN;
        let mut yf_2_8502: f64 = f64::NAN;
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
                    xf_2_8500 = ((xf_4116 * xf_4116) * (3.0 - (2.0 * xf_4116)));;
                    yf_2_8502 = ((yf_4117 * yf_4117) * (3.0 - (2.0 * yf_4117)));;
                    a_4120 = self.f_hsh_84_0((((xi_4114 + (yi_4115 * 57)) + seed_4098) + (o_4104 * 991)));
                    b_4121 = self.f_hsh_84_1((((x2_4118 + ((yi_4115 * 57) as f64)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    c_4122 = self.f_hsh_84_1(((((xi_4114 as f64) + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    d_4123 = self.f_hsh_84_1((((x2_4118 + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    v_4108 = (v_4108 + (am_4109 * (((a_4120 + ((b_4121 - a_4120) * xf_2_8500)) + ((c_4122 - a_4120) * yf_2_8502)) + (((((a_4120 - b_4121) - c_4122) + d_4123) * xf_2_8500) * yf_2_8502))));;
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

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_ringXZ_913(&self, x_6259: i64, y_6260: i64, o_6261: &Arr<f64>) {
        let mut dx_6262: i64 = 0;
        let mut dy_6263: i64 = 0;
        dx_6262 = (x_6259 - 86);
        dy_6263 = (y_6260 - 43);
        o_6261.set(0, (((dx_6262 as f64) * 0.9950041652780258) + ((dy_6263 as f64) * (-0.09983341664682815))));;
        o_6261.set(1, ((((dx_6262 as f64) * (-0.09983341664682815)) - ((dy_6263 as f64) * 0.9950041652780258)) / 0.3));;
    }

    fn f_buildSky_914(&self, S_6264: &R<S6>) {
        let mut x_6265: i64 = 0;
        let mut y_6266: i64 = 0;
        let mut i_6267: f64 = f64::NAN;
        let mut o_6268: Arr<f64> = <Arr<f64>>::u();
        let mut n_6269: i64 = 0;
        let mut d_6270: f64 = f64::NAN;
        let mut dx_6271: f64 = f64::NAN;
        let mut dy_6272: f64 = f64::NAN;
        let mut nz_6273: f64 = f64::NAN;
        let mut a_6274: f64 = f64::NAN;
        let mut r_6275: f64 = f64::NAN;
        let mut f_6276: f64 = f64::NAN;
        let mut b_6277: i64 = 0;
        let mut L_6278: Arr<[f64; 7]> = <Arr<[f64; 7]>>::u();
        let mut n1_6279: Ta<f32> = <Ta<f32>>::u();
        let mut v_6280: f64 = f64::NAN;
        let mut seq_6281: Arr<f64> = <Arr<f64>>::u();
        let mut n_2_9452: i64 = 0;
        let mut n_3_9453: i64 = 0;
        let mut L_2_9454: Arr<[f64; 7]> = <Arr<[f64; 7]>>::u();
        let mut y_2_9455: i64 = 0;
        let mut y_3_9456: i64 = 0;
        let mut x_3_9458: i64 = 0;
        let mut x_4_9459: i64 = 0;
        let mut v_3_9461: f64 = f64::NAN;
        let mut dx_3_9464: i64 = 0;
        let mut dy_3_9466: i64 = 0;
        let mut a_3_9469: f64 = f64::NAN;
        o_6268 = Arr::<f64>::of(vec![0.0, 0.0]);
        n_6269 = 0;
        L_6278 = Arr::<[f64; 7]>::of(vec![]);
        n1_6279 = self.f_tile_617(3, 8, 5);
        seq_6281 = Arr::<f64>::of(vec![1.0, 2.0, 1.0, 0.0, 1.0, 3.0, 2.0, 3.0, 4.0, 1.0, 2.0, 3.0, 2.0, 0.0, 1.0, 2.0, 4.0, 3.0, 2.0, 1.0, 0.0, 2.0]);
        S_6264.tx_.set(Ta::<u8>::new(((256 * 64) as f64)));;
        y_6266 = 0;;
        'l1: while (y_6266 < 64) {
            x_6265 = 0;;
            'l2: while (x_6265 < 256) {
                v_6280 = (((y_6266 as f64) + ((n1_6279.get(((y_6266 * 256) + x_6265)) - 0.5) * 7.0)) / 64.0);;
                i_6267 = seq_6281.clone().get(self.f_clamp_2_1(i64f(m::floor((v_6280 * 22.0))), 0, 21));;
                (Arr::<[f64; 4]>::of(vec![[60.0, 15.0, 17.0, 4.0], [170.0, 41.0, 22.0, 5.0]])).for_each(|b0_: [f64; 4], b1_: i64| { let mut s_6282: [f64; 4] = b0_;         let mut a_6283: f64 = f64::NAN;
        let mut b_6284: f64 = f64::NAN;
        let mut q_6285: f64 = f64::NAN;
        a_6283 = (((x_6265 as f64) - s_6282[0]) / s_6282[2]);
        b_6284 = (((y_6266 as f64) - s_6282[1]) / s_6282[3]);
        q_6285 = ((a_6283 * a_6283) + (b_6284 * b_6284));
        if (q_6285 < 1.25) {
            i_6267 = ((if (q_6285 < 0.4) { 3 } else { (if (q_6285 < 0.8) { 1 } else { 0 }) }) as f64);;
        }
 });
                S_6264.tx_.r().set(((y_6266 * 256) + x_6265), i_6267);;
                x_6265 = x_6265 + 1;
            }
            y_6266 = y_6266 + 1;
        }
        y_2_9455 = 0;;
        'l3: while (y_2_9455 < (45 + 1)) {
            x_3_9458 = 0;;
            'l4: while (x_3_9458 < 128) {
                'c4: {
                    dx_6271 = (((x_3_9458 - 86) as f64) / 39.0);;
                    dy_6272 = (((y_2_9455 - 43) as f64) / 39.0);;
                    d_6270 = m::sqrt(((dx_6271 * dx_6271) + (dy_6272 * dy_6272)));;
                    a_6274 = self.f_clamp_2_0((((1.0 - d_6270) * 39.0) + 0.5), 0, 1);;
                    if (a_6274 <= 0.0) {
                        break 'c4;
                    }
                    if (d_6270 > 0.998) {
                        dx_6271 = (dx_6271 * (0.998 / d_6270));;
                        dy_6272 = (dy_6272 * (0.998 / d_6270));;
                    }
                    nz_6273 = m::sqrt(((1.0 - (dx_6271 * dx_6271)) - (dy_6272 * dy_6272)));;
                    v_3_9461 = (((dx_6271 * self.g_NN_6168[0]) + (dy_6272 * self.g_NN_6168[1])) + (nz_6273 * self.g_NN_6168[2]));;
                    let _ = L_6278.clone().push([(((y_2_9455 * 128) + x_3_9458) as f64), dx_6271, dy_6272, nz_6273, a_6274, (i32i(i32i(self.f_clamp_2_1(i64f(m::floor((((m::asin(self.f_clamp_2_0(v_3_9461, (-1), 1)) / 3.141592653589793) + 0.5) * 64.0))), 0, 63)) << (8 & 31)) as f64), (i64f(m::floor((((m::atan2(((dx_6271 * self.g_UU_6166[0]) + (dy_6272 * self.g_UU_6166[1])), (((dx_6271 * self.g_VV_6167[0]) + (dy_6272 * self.g_VV_6167[1])) + (nz_6273 * self.g_VV_6167[2]))) / 6.283185307179586) + 1.0) * 256.0))) as f64)]);
                }
                x_3_9458 = x_3_9458 + 1;
            }
            y_2_9455 = y_2_9455 + 1;
        }
        n_2_9452 = L_6278.len();;
        S_6264.d[0].set((n_2_9452 as f64));;
        S_6264.gi_.set(Ta::<i32>::new((n_2_9452 as f64)));;
        S_6264.gx_.set(Ta::<f32>::new(((n_2_9452 * 3) as f64)));;
        S_6264.ga_.set(Ta::<f32>::new((n_2_9452 as f64)));;
        S_6264.gt_.set(Ta::<i32>::new((n_2_9452 as f64)));;
        S_6264.gl_.set(Ta::<i32>::new((n_2_9452 as f64)));;
        S_6264.gs_.set(Ta::<u8>::new((n_2_9452 as f64)));;
        L_6278.clone().for_each(|b0_: [f64; 7], b1_: i64| { let mut q_6286: [f64; 7] = b0_; let mut k_6287: i64 = b1_;         S_6264.gi_.r().set(k_6287, q_6286[0]);;
        S_6264.gx_.r().set((k_6287 * 3), q_6286[1]);;
        S_6264.gx_.r().set(((k_6287 * 3) + 1), q_6286[2]);;
        S_6264.gx_.r().set(((k_6287 * 3) + 2), q_6286[3]);;
        S_6264.ga_.r().set(k_6287, q_6286[4]);;
        S_6264.gt_.r().set(k_6287, q_6286[5]);;
        S_6264.gl_.r().set(k_6287, q_6286[6]);;
 });
        L_2_9454 = Arr::<[f64; 7]>::of(vec![]);;
        y_3_9456 = 0;;
        'l5: while (y_3_9456 < (45 + 1)) {
            x_4_9459 = 0;;
            'l6: while (x_4_9459 < 128) {
                'c6: {
                    self.f_ringXZ_913(x_4_9459, y_3_9456, &o_6268);
                    r_6275 = m::sqrt(((o_6268.get(0) * o_6268.get(0)) + (o_6268.get(1) * o_6268.get(1))));;
                    a_3_9469 = self.f_clamp_2_0(((m::min((r_6275 - 47.0), (91.0 - r_6275)) * 0.3) + 0.5), 0, 1);;
                    dx_3_9464 = (x_4_9459 - 86);;
                    dy_3_9466 = (y_3_9456 - 43);;
                    if ((a_3_9469 <= 0.0) || ((o_6268.get(1) < 0.0) && (((dx_3_9464 * dx_3_9464) + (dy_3_9466 * dy_3_9466)) < (39 * 39)))) {
                        break 'c6;
                    }
                    f_6276 = ((r_6275 - 47.0) / ((91 - 47) as f64));;
                    if ((f_6276 > 0.5) && (f_6276 < 0.6)) {
                        break 'c6;
                    }
                    if (((f_6276 > 0.5) && (f_6276 < 0.63)) || ((f_6276 < 0.5) && (f_6276 > 0.47))) {
                        a_3_9469 = (a_3_9469 * 0.7);;
                    }
                    b_6277 = (if (f_6276 < 0.14) { 3 } else { (if (f_6276 < 0.24) { 0 } else { (if (f_6276 < 0.4) { 1 } else { (if (f_6276 < 0.5) { 2 } else { (if (f_6276 < 0.72) { 2 } else { (if (f_6276 < 0.86) { 1 } else { (if (f_6276 < 0.93) { 0 } else { 3 }) }) }) }) }) }) });;
                    let _ = L_2_9454.push([(((y_3_9456 * 128) + x_4_9459) as f64), (b_6277 as f64), a_3_9469, ((i32i((i64f(m::floor(((m::atan2(o_6268.get(1), o_6268.get(0)) / 6.283185307179586) * 512.0))) + 1024)) & i32i(511)) as f64), (i32i(i32i((i32i(i64f(m::floor((f_6276 * 26.0)))) & i32i(63))) << (8 & 31)) as f64), o_6268.get(0), o_6268.get(1)]);
                }
                x_4_9459 = x_4_9459 + 1;
            }
            y_3_9456 = y_3_9456 + 1;
        }
        n_3_9453 = L_2_9454.len();;
        S_6264.d[1].set((n_3_9453 as f64));;
        S_6264.ri_.set(Ta::<i32>::new((n_3_9453 as f64)));;
        S_6264.rb_.set(Ta::<u8>::new((n_3_9453 as f64)));;
        S_6264.ra_.set(Ta::<f32>::new((n_3_9453 as f64)));;
        S_6264.rt_.set(Ta::<i32>::new((n_3_9453 as f64)));;
        S_6264.rf_.set(Ta::<i32>::new((n_3_9453 as f64)));;
        S_6264.rx_.set(Ta::<f32>::new((n_3_9453 as f64)));;
        S_6264.rz_.set(Ta::<f32>::new((n_3_9453 as f64)));;
        S_6264.rs_.set(Ta::<f32>::new((n_3_9453 as f64)));;
        L_2_9454.clone().for_each(|b0_: [f64; 7], b1_: i64| { let mut q_6288: [f64; 7] = b0_; let mut k_6289: i64 = b1_;         S_6264.ri_.r().set(k_6289, q_6288[0]);;
        S_6264.rb_.r().set(k_6289, q_6288[1]);;
        S_6264.ra_.r().set(k_6289, q_6288[2]);;
        S_6264.rt_.r().set(k_6289, q_6288[3]);;
        S_6264.rf_.r().set(k_6289, q_6288[4]);;
        S_6264.rx_.r().set(k_6289, q_6288[5]);;
        S_6264.rz_.r().set(k_6289, q_6288[6]);;
 });
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: i64, b_320: f64) -> f64 {
        return (if (v_318 < (a_319 as f64)) { (a_319 as f64) } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_buildLand_919(&self, S_6316: &R<S6>) {
        let mut x_6317: i64 = 0;
        let mut y_6318: i64 = 0;
        let mut i_6319: i64 = 0;
        let mut k_6320: i64 = 0;
        let mut u_6321: f64 = f64::NAN;
        let mut v_6322: f64 = f64::NAN;
        let mut z_6323: f64 = f64::NAN;
        let mut wx1_6324: f64 = f64::NAN;
        let mut best_6325: f64 = f64::NAN;
        let mut d_6327: f64 = f64::NAN;
        let mut q_6328: f64 = f64::NAN;
        let mut jx_6329: f64 = f64::NAN;
        let mut jy_6330: f64 = f64::NAN;
        let mut gx_6331: i64 = 0;
        let mut gy_6332: i64 = 0;
        let mut id_6333: i64 = 0;
        let mut ids_6334: Ta<i32> = <Ta<i32>>::u();
        let mut x_3_9492: i64 = 0;
        let mut x_4_9493: i64 = 0;
        let mut best_3_9495: f64 = f64::NAN;
        let mut id_3_9497: i64 = 0;
        let mut y_3_9499: i64 = 0;
        let mut y_4_9500: i64 = 0;
        let mut u_2_9503: i64 = 0;
        let mut d_3_9511: f64 = f64::NAN;
        let mut i_3_9513: i64 = 0;
        S_6316.rd_.set(Ta::<u8>::new(((128 * 64) as f64)));;
        k_6320 = 1;;
        'l1: while (k_6320 >= 0) {
            x_6317 = 0;;
            'l2: while (x_6317 < 128) {
                best_6325 = 99.0;;
                id_6333 = 0;;
                self.g_PK_6172.get(k_6320).for_each(|b0_: [f64; 4], b1_: i64| { let mut p_6335: [f64; 4] = b0_;         let mut t_6336: f64 = f64::NAN;
        t_6336 = (p_6335[1] + (m::abs(((x_6317 as f64) - p_6335[0])) * (if ((x_6317 as f64) < p_6335[0]) { p_6335[2] } else { p_6335[3] })));
        if (t_6336 < best_6325) {
            best_6325 = t_6336;;
            id_6333 = (if ((x_6317 as f64) < (p_6335[0] - 0.4)) { 1 } else { 2 });;
        }
 });
                y_6318 = 0.max(i64f(m::round(best_6325)));;
                'l3: while (y_6318 < (45 + 1)) {
                    S_6316.rd_.r().seti(((y_6318 * 128) + x_6317), (((if (k_6320 != 0) { 3 } else { 0 }) + (if ((y_6318 == i64f(m::round(best_6325))) && (best_6325 < 44.0)) { 3 } else { id_6333 })) + (if (k_6320 != 0) { 1 } else { 0 })));;
                    y_6318 = y_6318 + 1;
                }
                x_6317 = x_6317 + 1;
            }
            k_6320 = k_6320 - 1;
        }
        S_6316.pt_.set(Ta::<u8>::new(((128 * 64) as f64)));;
        S_6316.cr_.set(Ta::<u8>::new(((128 * 64) as f64)));;
        S_6316.so_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        S_6316.hp_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        S_6316.dn_.set(Ta::<f32>::new(((128 * 64) as f64)));;
        ids_6334 = Ta::<i32>::new(((128 * 64) as f64));
        y_3_9499 = 45;;
        'l4: while (y_3_9499 < 64) {
            x_3_9492 = 0;;
            'l5: while (x_3_9492 < 128) {
                z_6323 = (210.0 / ((y_3_9499 as f64) - 37.5));;
                wx1_6324 = (((((x_3_9492 - 70) as f64) * z_6323) / 12.0) + 90.0);;
                u_6321 = (wx1_6324 / 23.0);;
                v_6322 = (m::log(((y_3_9499 as f64) - 39.5)) * 1.75);;
                u_6321 = (u_6321 + (v_6322 * 0.45));;
                best_3_9495 = 99.0;;
                id_3_9497 = 0;;
                gy_6332 = (i64f(m::floor(v_6322)) - 1);;
                'l6: while (gy_6332 <= (i64f(m::floor(v_6322)) + 1)) {
                    gx_6331 = (i64f(m::floor(u_6321)) - 1);;
                    'l7: while (gx_6331 <= (i64f(m::floor(u_6321)) + 1)) {
                        jx_6329 = (((gx_6331 as f64) + 0.15) + (0.7 * self.f_hsh_84_1((((gx_6331 as f64) * 3.1) + ((gy_6332 as f64) * 17.3)))));;
                        jy_6330 = (((gy_6332 as f64) + 0.2) + (0.6 * self.f_hsh_84_1(((((gx_6331 as f64) * 7.7) + ((gy_6332 as f64) * 5.9)) + 2.0))));;
                        d_6327 = ((m::abs((u_6321 - jx_6329)) * 0.75) + m::sqrt((((u_6321 - jx_6329) * (u_6321 - jx_6329)) + ((v_6322 - jy_6330) * (v_6322 - jy_6330)))));;
                        if (d_6327 < best_3_9495) {
                            best_3_9495 = d_6327;;
                            id_3_9497 = (((gx_6331 * 31) + (gy_6332 * 57)) + 9999);;
                        }
                        gx_6331 = gx_6331 + 1;
                    }
                    gy_6332 = gy_6332 + 1;
                }
                i_6319 = ((y_3_9499 * 128) + x_3_9492);;
                ids_6334.seti(i_6319, id_3_9497);;
                { let t0 = S_6316.pt_.get(); let t1 = i_6319; let t2 = i64f(m::floor((self.f_hsh_84_1(((id_3_9497 as f64) * 1.31)) * 3.0))); t0.seti(t1, t2); };
                u_2_9503 = (if (x_3_9492 < 52) { 0 } else { 1 });;
                S_6316.so_.r().set(i_6319, ((S_6316.g1_.r().get((i32i(i32i((i32i((y_3_9499 * 3)) & i32i(63))) << (8 & 31)) + (i32i((x_3_9492 + 20)) & i32i(255)))) * 0.8) + (S_6316.nz_.r().get((((i32i((y_3_9499 * 3)) & i32i(63)) * 256) + x_3_9492)) * 0.2)));;
                q_6328 = 9.0;;
                (Arr::<[f64; 3]>::of(vec![[12.0, 60.0, 15.0], [36.0, 61.0, 13.0], [54.0, 53.0, 9.0], [97.0, 52.0, 8.0], [116.0, 53.0, 9.0], [112.0, 61.0, 12.0], [24.0, 50.0, 14.0], [80.0, 49.0, 12.0]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut p_6337: [f64; 3] = b0_;         d_3_9511 = (m::sqrt(((((x_3_9492 as f64) - p_6337[0]) * ((x_3_9492 as f64) - p_6337[0])) + ((((y_3_9499 as f64) - p_6337[1]) * ((y_3_9499 as f64) - p_6337[1])) * 9.0))) / p_6337[2]);;
        if (d_3_9511 < q_6328) {
            q_6328 = d_3_9511;;
        }
 });
                S_6316.dn_.r().set(i_6319, ((m::sin(((((x_3_9492 as f64) * 0.085) + ((y_3_9499 as f64) * 0.42)) + (0.6 * m::sin(((x_3_9492 as f64) * 0.05))))) + (0.5 * m::sin(((((x_3_9492 as f64) * 0.19) - ((y_3_9499 as f64) * 0.3)) + 2.0)))) + ((S_6316.so_.r().get(i_6319) - 0.5) * 0.8)));;
                { let t3 = S_6316.hp_.get(); let t4 = i_6319; let t5 = self.f_clamp_2_2(((q_6328 * 0.62) + ((S_6316.nz_.r().get((((i32i((y_3_9499 * 7)) & i32i(63)) * 256) + (i32i((x_3_9492 * 3)) & i32i(255)))) - 0.5) * 0.35)), 0, 1.4); t3.set(t4, t5); };
                x_3_9492 = x_3_9492 + 1;
            }
            y_3_9499 = y_3_9499 + 1;
        }
        y_4_9500 = (45 + 1);;
        'l8: while (y_4_9500 < 64) {
            x_4_9493 = 1;;
            'l9: while (x_4_9493 < 128) {
                'c9: {
                    i_3_9513 = ((y_4_9500 * 128) + x_4_9493);;
                    if (y_4_9500 < 49) {
                        break 'c9;
                    }
                    if ((ids_6334.geti(i_3_9513) != ids_6334.geti((i_3_9513 - 128))) || ((ids_6334.geti(i_3_9513) != ids_6334.geti((i_3_9513 - 1))) && (ids_6334.geti((i_3_9513 - 1)) == ids_6334.geti(((i_3_9513 - 1) - 128))))) {
                        S_6316.cr_.r().seti(i_3_9513, 1);;
                    } else {
                        if ((S_6316.cr_.r().geti((i_3_9513 - 128)) == 1) && (y_4_9500 > 50)) {
                            S_6316.cr_.r().seti(i_3_9513, 2);;
                        }
                    }
                }
                x_4_9493 = x_4_9493 + 1;
            }
            y_4_9500 = y_4_9500 + 1;
        }
    }

    fn f_cr_925(&self, a_6379: f64, b_6380: f64, c_6381: f64, d_6382: f64, u_6383: f64) -> f64 {
        return (0.5 * ((((2.0 * b_6380) + ((c_6381 - a_6379) * u_6383)) + ((((((2.0 * a_6379) - (5.0 * b_6380)) + (4.0 * c_6381)) - d_6382) * u_6383) * u_6383)) + (((((((3.0 * b_6380) - a_6379) - (3.0 * c_6381)) + d_6382) * u_6383) * u_6383) * u_6383)));
    }

    fn f_lerp_3_0(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_wd_926(&self, v_6384: f64, side_6385: i64, rough_6344: f64, seed_6345: i64) -> f64 {
        let mut a_6386: i64 = 0;
        let mut q_6387: f64 = f64::NAN;
        a_6386 = i64f(m::floor(v_6384));
        q_6387 = (v_6384 - (a_6386 as f64));
        return (1.0 + ((rough_6344 * (self.f_lerp_3_0(self.f_hsh_84_1(((((a_6386 as f64) * 3.3) + (seed_6345 as f64)) + ((side_6385 * 7) as f64))), self.f_hsh_84_1((((((a_6386 as f64) * 3.3) + 3.3) + (seed_6345 as f64)) + ((side_6385 * 7) as f64))), q_6387) - 0.5)) * 2.0));
    }

    fn f_q0_927(&self, bk_6388: i64, o_6348: &Arr<Arr<f64>>, x_6360: i64, y_6361: i64, rough_6344: f64, seed_6345: i64, nf_6347: i64, L_6359: &Arr<[f64; 8]>) {
        let mut a_6389: Arr<f64> = <Arr<f64>>::u();
        let mut c_6390: Arr<f64> = <Arr<f64>>::u();
        let mut R_6391: f64 = f64::NAN;
        let mut v_6392: f64 = f64::NAN;
        let mut tx_7144: f64 = f64::NAN;
        let mut ty_7145: f64 = f64::NAN;
        let mut r_7146: f64 = f64::NAN;
        let mut dx_7147: f64 = f64::NAN;
        let mut dy_7148: f64 = f64::NAN;
        let mut s_7149: f64 = f64::NAN;
        let mut d_7150: f64 = f64::NAN;
        let mut m_7151: i64 = 0;
        let mut f_7152: i64 = 0;
        let mut an_7153: f64 = f64::NAN;
        let mut h_7154: f64 = f64::NAN;
        let mut s_2_9528: f64 = f64::NAN;
        a_6389 = o_6348.get(0.max((bk_6388 - 2)));
        c_6390 = o_6348.get((o_6348.len() - 1).min((bk_6388 + 2)));
        R_6391 = o_6348.at(bk_6388).get(2);
        v_6392 = o_6348.at(bk_6388).get(3);
        tx_7144 = (c_6390.get(0) - a_6389.get(0));;
        ty_7145 = (c_6390.get(1) - a_6389.get(1));;
        r_7146 = { let t0 = m::sqrt(((tx_7144 * tx_7144) + (ty_7145 * ty_7145))); if tr(t0) { t0 } else { 1.0 } };;
        tx_7144 = (tx_7144 / r_7146);;
        ty_7145 = (ty_7145 / r_7146);;
        dx_7147 = ((x_6360 as f64) - o_6348.at(bk_6388).get(0));;
        dy_7148 = ((y_6361 as f64) - o_6348.at(bk_6388).get(1));;
        s_7149 = (((dx_7147 * ty_7145) - (dy_7148 * tx_7144)) / R_6391);;
        d_7150 = (m::sqrt(((dx_7147 * dx_7147) + (dy_7148 * dy_7148))) / R_6391);;
        if (s_7149 < 0.0) {
            d_7150 = (d_7150 / self.f_wd_926(v_6392, 0, rough_6344, seed_6345));;
        } else {
            d_7150 = (d_7150 / self.f_wd_926(v_6392, 1, rough_6344, seed_6345));;
        }
        if (d_7150 > 1.0) {
            return;
        }
        s_2_9528 = (if (s_7149 < 0.0) { (-d_7150) } else { d_7150 });;
        m_7151 = i64f(m::floor((v_6392 + ((s_2_9528 * 0.45) * ((if (self.f_hsh_84_0((i64f(m::floor(v_6392)) + seed_6345)) > 0.5) { 1 } else { (-1) }) as f64)))));;
        f_7152 = self.f_clamp_2_1(i64f(m::floor(((((s_2_9528 * 0.5) + 0.5) * (nf_6347 as f64)) + ((self.f_hsh_84_1((((m_7151 as f64) * 1.7) + (seed_6345 as f64))) - 0.5) * 0.7)))), 0, (nf_6347 - 1));;
        an_7153 = ((((((f_7152 as f64) + 0.5) / (nf_6347 as f64)) - 0.5) * 2.5) + ((self.f_hsh_84_1(((((m_7151 as f64) * 5.1) + ((f_7152 as f64) * 3.7)) + (seed_6345 as f64))) - 0.5) * 0.7));;
        h_7154 = ((self.f_hsh_84_1(((((m_7151 as f64) * 2.9) + ((f_7152 as f64) * 7.3)) + (seed_6345 as f64))) - 0.5) * 0.7);;
        let _ = L_6359.push([(x_6360 as f64), (y_6361 as f64), ((m::sin(an_7153) * ty_7145) + (h_7154 * tx_7144)), (((-m::sin(an_7153)) * tx_7144) + (h_7154 * ty_7145)), m::cos(an_7153), 0.0, 0.0, s_2_9528]);
    }

    fn f_tube_924(&self, P_6343: &Arr<[f64; 3]>, rough_6344: f64, seed_6345: i64, step_6346: i64, nf_6347: i64) -> Arr<[f64; 8]> {
        let mut o_6348: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut V_6349: Arr<f64> = <Arr<f64>>::u();
        let mut i_6350: i64 = 0;
        let mut j_6351: i64 = 0;
        let mut u_6352: f64 = f64::NAN;
        let mut n_6353: i64 = 0;
        let mut A_6354: [f64; 3] = <[f64; 3]>::u();
        let mut B_6355: [f64; 3] = <[f64; 3]>::u();
        let mut C0_6356: [f64; 3] = <[f64; 3]>::u();
        let mut D0_6357: [f64; 3] = <[f64; 3]>::u();
        let mut m_6358: i64 = 0;
        let mut L_6359: Arr<[f64; 8]> = <Arr<[f64; 8]>>::u();
        let mut x_6360: i64 = 0;
        let mut y_6361: i64 = 0;
        let mut k_6362: i64 = 0;
        let mut d_6363: f64 = f64::NAN;
        let mut b_6364: f64 = f64::NAN;
        let mut bk_6365: i64 = 0;
        let mut dx_6366: f64 = f64::NAN;
        let mut dy_6367: f64 = f64::NAN;
        let mut len_6375: f64 = f64::NAN;
        o_6348 = Arr::<Arr<f64>>::of(vec![]);
        V_6349 = Arr::<f64>::of(vec![]);
        n_6353 = P_6343.len();
        L_6359 = Arr::<[f64; 8]>::of(vec![]);
        len_6375 = 0.0;
        i_6350 = 0;;
        'l1: while (i_6350 < (n_6353 - 1)) {
            j_6351 = 0;;
            'l2: while (j_6351 < 40) {
                u_6352 = ((j_6351 as f64) / 40.0);;
                A_6354 = P_6343.get(0.max((i_6350 - 1)));;
                B_6355 = P_6343.get(i_6350);;
                C0_6356 = P_6343.get((i_6350 + 1));;
                D0_6357 = P_6343.get((n_6353 - 1).min((i_6350 + 2)));;
                m_6358 = o_6348.len();;
                let _ = o_6348.clone().push(Arr::<f64>::of(vec![self.f_cr_925(A_6354[0], B_6355[0], C0_6356[0], D0_6357[0], u_6352), self.f_cr_925(A_6354[1], B_6355[1], C0_6356[1], D0_6357[1], u_6352), self.f_cr_925(A_6354[2], B_6355[2], C0_6356[2], D0_6357[2], u_6352), 0.0]));
                if (m_6358 != 0) {
                    len_6375 = (len_6375 + m::sqrt((((o_6348.at(m_6358).get(0) - o_6348.at((m_6358 - 1)).get(0)) * (o_6348.at(m_6358).get(0) - o_6348.at((m_6358 - 1)).get(0))) + ((o_6348.at(m_6358).get(1) - o_6348.at((m_6358 - 1)).get(1)) * (o_6348.at(m_6358).get(1) - o_6348.at((m_6358 - 1)).get(1))))));;
                }
                o_6348.at(m_6358).set(3, (len_6375 / (step_6346 as f64)));;
                j_6351 = j_6351 + 1;
            }
            i_6350 = i_6350 + 1;
        }
        y_6361 = 0;;
        'l3: while (y_6361 < 64) {
            x_6360 = 0;;
            'l4: while (x_6360 < 128) {
                'c4: {
                    b_6364 = 99.0;;
                    bk_6365 = 0;;
                    k_6362 = 0;;
                    'l5: while (k_6362 < o_6348.len()) {
                        dx_6366 = ((x_6360 as f64) - o_6348.at(k_6362).get(0));;
                        dy_6367 = ((y_6361 as f64) - o_6348.at(k_6362).get(1));;
                        d_6363 = (((dx_6366 * dx_6366) + (dy_6367 * dy_6367)) / (o_6348.at(k_6362).get(2) * o_6348.at(k_6362).get(2)));;
                        if (d_6363 < b_6364) {
                            b_6364 = d_6363;;
                            bk_6365 = k_6362;;
                        }
                        k_6362 = k_6362 + 1;
                    }
                    if (b_6364 > 2.2) {
                        break 'c4;
                    }
                    self.f_q0_927(bk_6365, &o_6348, x_6360, y_6361, rough_6344, seed_6345, nf_6347, &L_6359);
                }
                x_6360 = x_6360 + 1;
            }
            y_6361 = y_6361 + 1;
        }
        return L_6359.clone();
    }

    fn f_clamp_2_3(&self, v_318: f64, a_319: f64, b_320: i64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > (b_320 as f64)) { (b_320 as f64) } else { v_318 }) });
    }

    fn f_solid_929(&self, parts_6403: &Arr<Arr<[f64; 8]>>, id_6404: f64, clear_6405: f64) -> R<S16> {
        let mut own_6406: Ta<i32> = <Ta<i32>>::u();
        let mut all_6407: Arr<[f64; 8]> = <Arr<[f64; 8]>>::u();
        let mut o_6408: R<S16> = <R<S16>>::u();
        let mut n_6409: i64 = 0;
        let mut i_6410: i64 = 0;
        let mut p_6411: f64 = f64::NAN;
        let mut q_6412: [f64; 8] = <[f64; 8]>::u();
        let mut dx_6413: f64 = f64::NAN;
        let mut dy_6414: f64 = f64::NAN;
        let mut d_6415: f64 = f64::NAN;
        let mut k_6416: i64 = 0;
        let mut low_6417: R<S19> = <R<S19>>::u();
        let mut all_2_9534: Arr<[f64; 8]> = <Arr<[f64; 8]>>::u();
        own_6406 = (Ta::<i32>::new(((128 * 64) as f64))).fill(-1.0, f64::NAN, f64::NAN);
        all_6407 = Arr::<[f64; 8]>::of(vec![]);
        o_6408 = R::new(S16 { n_: Cell::new(f64::NAN), i_: JC::new(<Ta<i32>>::u()), d_: JC::new(<Ta<f32>>::u()), u_: JC::new(<Ta<f32>>::u()), m_: JC::new(<Ta<f32>>::u()), k_: JC::new(<Ta<u8>>::u()), g_: JC::new(<Ta<u8>>::u()), t_: JC::new(<Ta<u8>>::u()), e_: JC::new(<Ta<f32>>::u()), cap_: JC::new(<Arr<[f64; 3]>>::u()), und_: JC::new(<Arr<[f64; 2]>>::u()) });
        low_6417 = R::new(S19 {  });
        parts_6403.clone().for_each(|b0_: Arr<[f64; 8]>, b1_: i64| { let mut L_6418: Arr<[f64; 8]> = b0_;         L_6418.clone().for_each(|b0_: [f64; 8], b1_: i64| { let mut q_6419: [f64; 8] = b0_;         own_6406.setif(((q_6419[1] * 128.0) + q_6419[0]), all_6407.len());;
        let _ = all_6407.push(q_6419);
 });
 });
        all_2_9534 = all_6407.clone().filter(|b0_: [f64; 8], b1_: i64| -> bool { let mut q_6420: [f64; 8] = b0_; let mut i_6421: i64 = b1_;         return (own_6406.getif(((q_6420[1] * 128.0) + q_6420[0])) == i_6421);
 });;
        let _ = own_6406.fill(0.0, f64::NAN, f64::NAN);
        all_2_9534.clone().for_each(|b0_: [f64; 8], b1_: i64| { let mut q_6422: [f64; 8] = b0_;         own_6406.setif(((q_6422[1] * 128.0) + q_6422[0]), 1);;
 });
        n_6409 = i64f({  let t0 = (all_2_9534.len() as f64); o_6408.n_.set(t0); t0 });;
        o_6408.i_.set(Ta::<i32>::new((n_6409 as f64)));;
        o_6408.d_.set(Ta::<f32>::new((n_6409 as f64)));;
        o_6408.u_.set(Ta::<f32>::new((n_6409 as f64)));;
        o_6408.m_.set(Ta::<f32>::new((n_6409 as f64)));;
        o_6408.k_.set(Ta::<u8>::new((n_6409 as f64)));;
        o_6408.g_.set(Ta::<u8>::new((n_6409 as f64)));;
        o_6408.t_.set(Ta::<u8>::new((n_6409 as f64)));;
        o_6408.e_.set(Ta::<f32>::new((n_6409 as f64)));;
        o_6408.cap_.set(Arr::<[f64; 3]>::of(vec![]));;
        o_6408.und_.set(Arr::<[f64; 2]>::of(vec![]));;
        i_6410 = 0;;
        'l1: while (i_6410 < n_6409) {
            q_6412 = all_2_9534.get(i_6410);;
            p_6411 = ((q_6412[1] * 128.0) + q_6412[0]);;
            o_6408.i_.r().set(i_6410, p_6411);;
            o_6408.k_.r().set(i_6410, q_6412[6]);;
            o_6408.g_.r().set(i_6410, q_6412[5]);;
            { let t1 = o_6408.d_.get(); let t2 = i_6410; let t3 = self.f_clamp_2_0((((((q_6412[2] * (-0.62)) + (q_6412[3] * (-0.62))) + (q_6412[4] * 0.48)) * 0.62) + 0.4), 0, 1); t1.set(t2, t3); };
            dx_6413 = (25.0 - q_6412[0]);;
            dy_6414 = (41.0 - q_6412[1]);;
            d_6415 = (m::sqrt(((dx_6413 * dx_6413) + (dy_6414 * dy_6414))) + 1.0);;
            { let t4 = o_6408.u_.get(); let t5 = i_6410; let t6 = ((0.3 * self.f_clamp_2_0(((0.5 + (q_6412[3] * (-0.6))) + (q_6412[2] * 0.35)), 0, 1)) + (self.f_clamp_2_0((((((q_6412[2] * dx_6413) / d_6415) + ((q_6412[3] * dy_6414) / d_6415)) * 1.6) - (0.3 * q_6412[4])), 0, 1) * self.f_clamp_2_3((1.25 - (d_6415 / 105.0)), 0.2, 1))); t4.set(t5, t6); };
            { let t7 = o_6408.m_.get(); let t8 = i_6410; let t9 = self.f_clamp_2_0((((((q_6412[2] * 0.6) + (q_6412[3] * (-0.6))) + (q_6412[4] * 0.45)) * 0.62) + 0.34), 0, 1); t7.set(t8, t9); };
            k_6416 = 0;;
            'l2: while (((k_6416 < 7) && (((q_6412[1] - (k_6416 as f64)) - 1.0) >= 0.0)) && (own_6406.getif((p_6411 - (((k_6416 + 1) * 128) as f64))) != 0)) {
                k_6416 = k_6416 + 1;
            }
            o_6408.t_.r().seti(i_6410, (if (((q_6412[6] == 0.0) && (q_6412[3] > (-0.12))) || ((q_6412[6] > 0.0) && (k_6416 > 1))) { 9 } else { k_6416 }));;
            if ((k_6416 == 0) && (q_6412[3] < (-0.3))) {
                let _ = o_6408.cap_.r().push([q_6412[0], q_6412[1], (if tr(q_6412[6]) { 0.5 } else { 1.0 })]);
            }
            if ((((q_6412[6] == 0.0) && (q_6412[1] < ((64 - 1) as f64))) && !(own_6406.getif((p_6411 + 128.0)) != 0)) && (q_6412[3] > 0.2)) {
                let _ = o_6408.und_.r().push([q_6412[0], q_6412[1]]);
            }
            o_6408.e_.r().seti(i_6410, ((if ((q_6412[0] == 0.0) || !(own_6406.getif((p_6411 - 1.0)) != 0)) { 1 } else { 0 }) + (if ((q_6412[0] == ((128 - 1) as f64)) || !(own_6406.getif((p_6411 + 1.0)) != 0)) { 2 } else { 0 })));;
            i_6410 = i_6410 + 1;
        }
        return o_6408.clone();
    }

    fn f_crystal_928(&self, q_6393: [f64; 6]) -> Arr<[f64; 8]> {
        let mut L_6394: Arr<[f64; 8]> = <Arr<[f64; 8]>>::u();
        let mut x_6395: i64 = 0;
        let mut y_6396: i64 = 0;
        let mut u_6397: f64 = f64::NAN;
        let mut v_6398: f64 = f64::NAN;
        let mut w_6399: f64 = f64::NAN;
        let mut s_6400: f64 = f64::NAN;
        let mut c_6401: f64 = f64::NAN;
        let mut tip_6402: f64 = f64::NAN;
        let mut w_3_9533: i64 = 0;
        L_6394 = Arr::<[f64; 8]>::of(vec![]);
        s_6400 = m::sin(q_6393[2]);
        c_6401 = m::cos(q_6393[2]);
        tip_6402 = (q_6393[3] * 0.3);
        y_6396 = 0;;
        'l1: while (y_6396 < 64) {
            x_6395 = 0;;
            'l2: while (x_6395 < 128) {
                'c2: {
                    u_6397 = ((((x_6395 as f64) - q_6393[0]) * c_6401) + (((y_6396 as f64) - q_6393[1]) * s_6400));;
                    v_6398 = ((((x_6395 as f64) - q_6393[0]) * s_6400) - (((y_6396 as f64) - q_6393[1]) * c_6401));;
                    if ((v_6398 < 0.0) || (v_6398 > q_6393[3])) {
                        break 'c2;
                    }
                    w_6399 = ((q_6393[4] * (if (v_6398 > (q_6393[3] - tip_6402)) { ((q_6393[3] - v_6398) / tip_6402) } else { 1.0 })) + 0.25);;
                    u_6397 = (u_6397 / w_6399);;
                    if (m::abs(u_6397) > 1.0) {
                        break 'c2;
                    }
                    w_3_9533 = (if (u_6397 < (-0.3)) { 0 } else { (if (u_6397 < 0.36) { 1 } else { 2 }) });;
                    if (v_6398 > (q_6393[3] - (tip_6402 * (0.9 + (0.5 * u_6397))))) {
                        let _ = L_6394.push([(x_6395 as f64), (y_6396 as f64), (if (w_3_9533 == 2) { 0.55 } else { (-0.5) }), (-0.6), 0.55, 0.0, (1.0 + q_6393[5]), u_6397]);
                    } else {
                        let _ = L_6394.push([(x_6395 as f64), (y_6396 as f64), vg(&([(-0.85), (-0.12), 0.85]), w_3_9533), vg(&([(-0.1), (-0.2), (-0.05)]), w_3_9533), vg(&([0.5, 0.95, 0.5]), w_3_9533), ((if ((m::abs((u_6397 + 0.3)) * q_6393[4]) < 0.45) { 2 } else { 0 }) as f64), (1.0 + q_6393[5]), u_6397]);
                    }
                }
                x_6395 = x_6395 + 1;
            }
            y_6396 = y_6396 + 1;
        }
        return L_6394.clone();
    }

    fn f_mkCu_934(&self, q_6423: &R<S20>, seed_6424: i64) -> R<S17> {
        let mut m_6425: Ta<u8> = <Ta<u8>>::u();
        let mut i_6426: i64 = 0;
        let mut s_6427: [f64; 4] = <[f64; 4]>::u();
        let mut x_6428: f64 = f64::NAN;
        let mut y_6429: f64 = f64::NAN;
        let mut e_6430: f64 = f64::NAN;
        m_6425 = Ta::<u8>::new((q_6423.w_.get() * q_6423.h_.get()));
        i_6426 = 0;;
        'l1: while (i_6426 < q_6423.s_.r().len()) {
            s_6427 = q_6423.s_.r().get(i_6426);;
            x_6428 = s_6427[0];;
            'l2: while (x_6428 <= s_6427[1]) {
                y_6429 = ((s_6427[2] + ((if (same(x_6428, s_6427[0]) || same(x_6428, s_6427[1])) { 1 } else { 0 }) as f64)) + ((if (self.f_hsh_84_1(((x_6428 * 0.37) + (seed_6424 as f64))) > 0.72) { 1 } else { 0 }) as f64));;
                'l3: while (y_6429 <= s_6427[3]) {
                    if (x_6428 < q_6423.w_.get()) {
                        e_6430 = ((y_6429 - s_6427[2]) + ((x_6428 - s_6427[0]) * 0.22));;
                        m_6425.setif(((y_6429 * q_6423.w_.get()) + x_6428), (if (y_6429 >= (q_6423.h_.get() - 2.0)) { 3 } else { (if (e_6430 < 3.4) { 1 } else { (if (e_6430 < 6.0) { 2 } else { 3 }) }) }));;
                    }
                    y_6429 = y_6429 + 1.0;
                }
                x_6428 = x_6428 + 1.0;
            }
            i_6426 = i_6426 + 1;
        }
        return R::new(S17 { w_: Cell::new(q_6423.w_.get()), h_: Cell::new(q_6423.h_.get()), m_: JC::new(m_6425.clone()) });
    }

    fn f_build_935(&self, S_6431: &R<S6>) {
        let mut i_6432: i64 = 0;
        {  let t0 = self.f_mkStars_623(60, 40, 5); S_6431.star_.set(t0); };
        {  let t1 = self.f_tile_617(47, 9, 8); S_6431.nz_.set(t1); };
        {  let t2 = self.f_tile_617(58, 6, 10); S_6431.g1_.set(t2); };
        {  let t3 = Arr::<Ta<f32>>::of(vec![self.f_tile_617(23, 2, 7), self.f_tile_617(71, 3, 5), self.f_tile_617(93, 2, 10)]); S_6431.oc_.set(t3); };
        {  let t4 = self.f_tile_617(37, 7, 6); S_6431.fn__.set(t4); };
        self.f_buildSky_914(&S_6431);
        self.f_buildLand_919(&S_6431);
        {  let t5 = self.f_solid_929(&Arr::<Arr<[f64; 8]>>::of(vec![(self.f_tube_924(&self.g_ARM_6177, 0.16, 5, 5, 2)).filter(|b0_: [f64; 8], b1_: i64| -> bool { let mut q_6433: [f64; 8] = b0_;         return ((q_6433[1] < 54.0) || ((q_6433[1] == 54.0) && ((q_6433[0] % 4.0) != 1.0)));
 })]), f64::NAN, f64::NAN); S_6431.mid_.set(t5); };
        {  let t6 = self.f_solid_929(&(Arr::<Arr<[f64; 8]>>::of(vec![self.f_tube_924(&self.g_ARN_6176, 0.17, 2, 8, 3)])).concat(&((self.g_CRY_6178.slice(0.0, 5.0)).map(|b0_: [f64; 6], b1_: i64| { self.f_crystal_928(b0_) }))), f64::NAN, f64::NAN); S_6431.near_.set(t6); };
        {  let t7 = self.f_solid_929(&(self.g_CRY_6178.slice(5.0, f64::NAN)).map(|b0_: [f64; 6], b1_: i64| { self.f_crystal_928(b0_) }), f64::NAN, f64::NAN); S_6431.sm_.set(t7); };
        {  let t8 = self.g_CU_6182.clone().map(|b0_: R<S20>, b1_: i64| -> R<S17> { let mut q_6434: R<S20> = b0_; let mut i_6435: i64 = b1_;         return self.f_mkCu_934(&q_6434, ((i_6435 * 9) + 4));
 }); S_6431.cu_.set(t8); };
        S_6431.ht_.set(Ta::<f64>::new(1024.0));;
        i_6432 = 0;;
        'l1: while (i_6432 < 1024) {
            { let t9 = S_6431.ht_.get(); let t10 = i_6432; let t11 = self.f_hsh_84_1(((i_6432 as f64) * 1.37)); t9.set(t10, t11); };
            i_6432 = i_6432 + 1;
        }
    }

    fn f_rgb3_908(&self) -> Arr<f64> {
        return Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
    }

    fn f_init_972(&self, S_6904: &R<S6>, sc_6905: f64, k_6906: &R<S10>) {
        let mut i_6907: i64 = 0;
        let mut i_2_9756: i64 = 0;
        let mut i_3_9757: i64 = 0;
        let mut i_4_9758: i64 = 0;
        S_6904.v_.set(Ta::<f64>::new(12.0));;
        S_6904.vg_.set(Ta::<f64>::new(12.0));;
        S_6904.pr_.set(Ta::<f64>::new(12.0));;
        S_6904.w_.set(Ta::<f64>::new(12.0));;
        S_6904.wg_.set(Ta::<f64>::new(12.0));;
        S_6904.dw_.set(Ta::<f64>::new(3.0));;
        { let t6 = S_6904.v_.get(); let t7 = sc_6905; let t8 = { let t3 = S_6904.vg_.get(); let t4 = sc_6905; let t5 = { let t0 = S_6904.pr_.get(); let t1 = sc_6905; let t2 = 1; t0.setif(t1, t2); t2 }; t3.setif(t4, t5); t5 }; t6.setif(t7, t8); };
        S_6904.d[2].set(sc_6905);;
        S_6904.d[3].set((99.0 + 1e-9));;
        S_6904.d[4].set(k_6906.el_.get());;
        S_6904.d[5].set((3.5 + 1e-9));;
        S_6904.pc_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_6907 = 0;;
        'l1: while (i_6907 < 7) {
            let _ = S_6904.pc_.get().push(self.f_rgb3_908());
            i_6907 = i_6907 + 1;
        }
        S_6904.sk_.set(Ta::<f32>::new(((64 * 3) as f64)));;
        S_6904.lv_.set(Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u()]));;
        S_6904.al_.set(Ta::<f32>::new(64.0));;
        S_6904.lutG_.set(Ta::<f32>::new(((10 * 21) as f64)));;
        S_6904.lutR_.set(Ta::<f32>::new(24.0));;
        S_6904.L_.set([9.0, 9.0, 9.0]);;
        S_6904.rl_.set(Ta::<f32>::new(64.0));;
        S_6904.rr_.set(Ta::<f32>::new(64.0));;
        S_6904.trk_.set(Ta::<f32>::new(128.0));;
        S_6904.GC_.set(R::new(S11 { g_: JC::new(<Arr<Arr<f64>>>::u()), ck_: JC::new(<Arr<f64>>::u()), lip_: JC::new(<Arr<f64>>::u()), far_: JC::new(<Arr<f64>>::u()), snow_: Cell::new(f64::NAN), slu_: Cell::new(f64::NAN), hail_: Cell::new(f64::NAN), run_: Cell::new(f64::NAN), rn_: JC::new(<Arr<f64>>::u()), cg_: Cell::new(f64::NAN), roll_: Cell::new(f64::NAN), band_: Cell::new(f64::NAN), path_: Cell::new(f64::NAN), sun_: JC::new(<Arr<f64>>::u()), wh_: JC::new(<Arr<f64>>::u()), hs_: JC::new(<Arr<f64>>::u()), s1_: JC::new(<Arr<f64>>::u()), s2_: JC::new(<Arr<f64>>::u()), w1_: JC::new(<Arr<f64>>::u()), w3_: JC::new(<Arr<f64>>::u()), w2_: JC::new(<Arr<f64>>::u()), w_: JC::new(<Arr<f64>>::u()), lt_: JC::new(<Arr<f64>>::u()), rf_: Cell::new(f64::NAN), amp_: Cell::new(f64::NAN), liq_: Cell::new(f64::NAN), wv_: Cell::new(f64::NAN) }));;
        S_6904.pp_.set(Arr::<R<S18>>::of(vec![]));;
        i_2_9756 = 0;;
        'l2: while (i_2_9756 < 180) {
            let _ = S_6904.pp_.get().push(R::new(S18 { x_: Cell::new(1e-9), y_: Cell::new(1e-9), z_: Cell::new(self.f_hsh_84_1(((i_2_9756 as f64) * 5.3))), k_: Cell::new(0.0), on_: Cell::new(0.0), vy_: Cell::new(1e-9), vx_: Cell::new(1e-9), b_: Cell::new(0.0), g_: Cell::new(40.5) }));
            i_2_9756 = i_2_9756 + 1;
        }
        S_6904.d[6].set(0.0);;
        S_6904.rg_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_3_9757 = 0;;
        'l3: while (i_3_9757 < 26) {
            let _ = S_6904.rg_.r().push(Arr::<f64>::of(vec![0.0, 0.0, 9.5]));
            i_3_9757 = i_3_9757 + 1;
        }
        S_6904.d[7].set(0.0);;
        S_6904.gt2_.set(Arr::<Arr<f64>>::of(vec![]));;
        i_4_9758 = 0;;
        'l4: while (i_4_9758 < 70) {
            let _ = S_6904.gt2_.r().push(Arr::<f64>::of(vec![1e-9, 1e-9, 1e-9, 1e-9, 0.0]));
            i_4_9758 = i_4_9758 + 1;
        }
        S_6904.cx_.set(Arr::<f64>::of(vec![16.5, 98.5, 60.5]));;
        S_6904.d[8].set(0.0);;
        S_6904.d[9].set(1e-9);;
        S_6904.d[10].set(1e-9);;
        S_6904.d[11].set(1e-9);;
        S_6904.d[12].set(1e-9);;
        S_6904.d[13].set((5.0 + 1e-9));;
        S_6904.d[14].set(0.0);;
        S_6904.d[15].set(0.0);;
        S_6904.d[16].set(1e-9);;
        S_6904.d[17].set(100.5);;
        S_6904.d[18].set(1e-9);;
        S_6904.d[19].set(-1.0);;
        S_6904.d[20].set(88.5);;
        S_6904.d[21].set((2.0 + 1e-9));;
        S_6904.d[22].set(0.0);;
        S_6904.sl_.set(Arr::<f64>::of(vec![-99.0, 1.0]));;
        S_6904.d[23].set(1e-9);;
        S_6904.fall_.set(Arr::<Arr<f64>>::of(vec![]));;
    }

    fn f_clamp_2_4(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_weigh_973(&self, S_6908: &R<S6>, sc_6909: f64, dt_6910: f64) {
        let mut i_6911: i64 = 0;
        let mut q_6912: i64 = 0;
        let mut a_6913: f64 = f64::NAN;
        let mut b_6914: f64 = f64::NAN;
        let mut v_6915: Ta<f64> = <Ta<f64>>::u();
        let mut g_6916: Ta<f64> = <Ta<f64>>::u();
        let mut p_6917: Ta<f64> = <Ta<f64>>::u();
        let mut i_2_9759: i64 = 0;
        a_6913 = 0.0;
        b_6914 = 0.0;
        v_6915 = S_6908.v_.get();
        g_6916 = S_6908.vg_.get();
        p_6917 = S_6908.pr_.get();
        i_6911 = 0;;
        'l1: while (i_6911 < 12) {
            q_6912 = (if ((i_6911 as f64) == sc_6909) { 1 } else { (-1) });;
            { let t0 = i_6911; let t1 = self.f_clamp_2_0((v_6915.get(i_6911) + (((q_6912 as f64) * dt_6910) / 10.0)), 0, 1); v_6915.set(t0, t1); };
            if (S_6908.d[3].get() > 4.0) {
                { let t2 = i_6911; let t3 = self.f_clamp_2_0((g_6916.get(i_6911) + (((q_6912 as f64) * dt_6910) / 12.0)), 0, 1); g_6916.set(t2, t3); };
            }
            if ((q_6912 < 0) || (S_6908.d[3].get() > 3.0)) {
                { let t4 = i_6911; let t5 = self.f_clamp_2_0((p_6917.get(i_6911) + (((q_6912 as f64) * dt_6910) / ((if (q_6912 > 0) { 9 } else { 6 }) as f64))), 0, 1); p_6917.set(t4, t5); };
            }
            S_6908.w_.r().set(i_6911, ((v_6915.get(i_6911) * v_6915.get(i_6911)) * (3.0 - (2.0 * v_6915.get(i_6911)))));;
            S_6908.wg_.r().set(i_6911, ((g_6916.get(i_6911) * g_6916.get(i_6911)) * (3.0 - (2.0 * g_6916.get(i_6911)))));;
            a_6913 = (a_6913 + S_6908.w_.r().get(i_6911));;
            b_6914 = (b_6914 + S_6908.wg_.r().get(i_6911));;
            i_6911 = i_6911 + 1;
        }
        i_2_9759 = 0;;
        'l2: while (i_2_9759 < 12) {
            { let t6 = S_6908.w_.get(); let t7 = i_2_9759; let t8 = t6.get(t7); let t9 = (t8 / { let t10 = a_6913; if tr(t10) { t10 } else { 1.0 } }); t6.set(t7, t9);  };
            { let t11 = S_6908.wg_.get(); let t12 = i_2_9759; let t13 = t11.get(t12); let t14 = (t13 / { let t15 = b_6914; if tr(t15) { t15 } else { 1.0 } }); t11.set(t12, t14);  };
            i_2_9759 = i_2_9759 + 1;
        }
    }

    fn f_lerp_3_1(&self, a_321: f64, b_322: i64, t_323: f64) -> f64 {
        return (a_321 + (((b_322 as f64) - a_321) * t_323));
    }

    fn f_num3_616(&self, k_4093: &R<S10>, d_4094: i64, u_4095: f64, n_4096: i64) -> f64 {
        let mut e_4097: f64 = f64::NAN;
        e_4097 = k_4093.el_.get();
        return (if (e_4097 >= 0.12) { self.f_lerp_3_1(u_4095, d_4094, self.f_clamp_2_0(((e_4097 - 0.12) / 0.6), 0, 1)) } else { self.f_lerp_3_1(u_4095, n_4096, self.f_clamp_2_0(((0.12 - e_4097) / 0.5), 0, 1)) });
    }

    fn f_tone_974(&self, S_6918: &R<S6>, n_6919: i64, w_6920: &Ta<f64>, o_6921: &Arr<f64>) {
        let mut r_6922: f64 = f64::NAN;
        let mut g_6923: f64 = f64::NAN;
        let mut b_6924: f64 = f64::NAN;
        let mut i_6925: i64 = 0;
        let mut j_6926: i64 = 0;
        let mut c_6927: [f64; 3] = <[f64; 3]>::u();
        let mut m_6928: f64 = f64::NAN;
        r_6922 = 1e-7;
        g_6923 = 1e-7;
        b_6924 = 1e-7;
        i_6925 = 0;;
        'l1: while (i_6925 < 12) {
            if (w_6920.get(i_6925) > 0.001) {
                j_6926 = 0;;
                'l2: while (j_6926 < 3) {
                    if (S_6918.dw_.r().get(j_6926) > 0.001) {
                        c_6927 = self.g_PAL_6147.at(i_6925).at(j_6926).get(n_6919);;
                        m_6928 = (w_6920.get(i_6925) * S_6918.dw_.r().get(j_6926));;
                        r_6922 = (r_6922 + (c_6927[0] * m_6928));;
                        g_6923 = (g_6923 + (c_6927[1] * m_6928));;
                        b_6924 = (b_6924 + (c_6927[2] * m_6928));;
                    }
                    j_6926 = j_6926 + 1;
                }
            }
            i_6925 = i_6925 + 1;
        }
        o_6921.set(0, r_6922);;
        o_6921.set(1, g_6923);;
        o_6921.set(2, b_6924);;
    }

    fn f_val_975(&self, L_6929: &Arr<f64>, w_6930: &Ta<f64>) -> f64 {
        let mut s_6931: f64 = f64::NAN;
        let mut i_6932: i64 = 0;
        s_6931 = 1e-9;
        i_6932 = 0;;
        'l1: while (i_6932 < 12) {
            s_6931 = (s_6931 + (L_6929.get(i_6932) * w_6930.get(i_6932)));;
            i_6932 = i_6932 + 1;
        }
        return s_6931;
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_eas_984(&self, key_7045: Sym, to_7046: f64, up_7047: i64, dn_7048: i64, S_6980: &R<S6>, first_6981: bool, dt_6982: f64) -> f64 {
        { let t0 = key_7045; let t1 = (if first_6981 { to_7046 } else { (S_6980.dg(key_7045) + self.f_clamp_2_4((to_7046 - S_6980.dg(key_7045)), ((-dt_6982) / (dn_7048 as f64)), (dt_6982 / (up_7047 as f64)))) }); S_6980.ds(t0, t1); };
        return S_6980.dg(key_7045);
    }

    fn f_smooth01_150_1(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_rivC_922(&self, y_6338: i64) -> f64 {
        let mut u_6339: i64 = 0;
        u_6339 = (y_6338 - 45);
        return (((84.0 - (11.0 * self.f_smooth01_150_1(u_6339, 0, 7))) + (6.0 * self.f_smooth01_150_1(u_6339, 6, 18))) + (0.8 * m::sin(((y_6338 as f64) * 1.3))));
    }

    fn f_rivW_923(&self, y_6340: i64, fl_6341: f64) -> f64 {
        let mut u_6342: i64 = 0;
        u_6342 = (y_6340 - 45);
        return ((((0.8 + (0.7 * (u_6342 as f64))) + ((0.055 * (u_6342 as f64)) * (u_6342 as f64))) * (1.0 + (0.6 * fl_6341))) + ((fl_6341 * 2.0) * m::min(1.0, ((u_6342 as f64) / 4.0))));
    }

    fn f_relight_918(&self, S_6290: &R<S6>, L_6291: [f64; 3]) {
        let mut i_6292: i64 = 0;
        let mut n_6293: f64 = f64::NAN;
        let mut G_6294: Ta<f32> = <Ta<f32>>::u();
        let mut a_6295: f64 = f64::NAN;
        let mut b_6296: f64 = f64::NAN;
        let mut c_6297: f64 = f64::NAN;
        let mut x_6298: f64 = f64::NAN;
        let mut y_6299: f64 = f64::NAN;
        let mut z_6300: f64 = f64::NAN;
        let mut v_6301: f64 = f64::NAN;
        let mut t_6302: f64 = f64::NAN;
        let mut hx1_6303: f64 = f64::NAN;
        let mut hy1_6304: f64 = f64::NAN;
        let mut hz1_6305: f64 = f64::NAN;
        let mut r_6306: f64 = f64::NAN;
        let mut ln_6307: f64 = f64::NAN;
        let mut R0_6308: f64 = f64::NAN;
        let mut R1_6309: f64 = f64::NAN;
        let mut q_6310: f64 = f64::NAN;
        let mut A_6311: Ta<u8> = <Ta<u8>>::u();
        let mut X_6312: f64 = f64::NAN;
        let mut Y_6313: f64 = f64::NAN;
        let mut Z_6314: f64 = f64::NAN;
        let mut d_6315: f64 = f64::NAN;
        let mut n_2_9474: f64 = f64::NAN;
        let mut i_2_9475: i64 = 0;
        let mut v_3_9480: f64 = f64::NAN;
        n_6293 = S_6290.d[0].get();
        G_6294 = S_6290.gx_.get();
        a_6295 = L_6291[0];
        b_6296 = L_6291[1];
        c_6297 = L_6291[2];
        ln_6307 = (((a_6295 * self.g_NN_6168[0]) + (b_6296 * self.g_NN_6168[1])) + (c_6297 * self.g_NN_6168[2]));
        R0_6308 = (47.0 / 39.0);
        R1_6309 = (91.0 / 39.0);
        A_6311 = S_6290.gs_.get();
        i_6292 = 0;;
        'l1: while ((i_6292 as f64) < n_6293) {
            x_6298 = G_6294.get((i_6292 * 3));;
            y_6299 = G_6294.get(((i_6292 * 3) + 1));;
            z_6300 = G_6294.get(((i_6292 * 3) + 2));;
            v_6301 = (((x_6298 * a_6295) + (y_6299 * b_6296)) + (z_6300 * c_6297));;
            q_6310 = self.f_clamp_2_0(((v_6301 * 2.3) + 0.22), 0, 1);;
            t_6302 = ((-((((x_6298 * self.g_NN_6168[0]) + (y_6299 * self.g_NN_6168[1])) + (z_6300 * self.g_NN_6168[2])))) / ln_6307);;
            if ((t_6302 > 0.0) && (v_6301 > 0.0)) {
                hx1_6303 = (x_6298 + (a_6295 * t_6302));;
                hy1_6304 = (y_6299 + (b_6296 * t_6302));;
                hz1_6305 = (z_6300 + (c_6297 * t_6302));;
                r_6306 = ((m::sqrt((((hx1_6303 * hx1_6303) + (hy1_6304 * hy1_6304)) + (hz1_6305 * hz1_6305))) - R0_6308) / (R1_6309 - R0_6308));;
                if (((r_6306 > 0.08) && (r_6306 < 1.0)) && !((r_6306 > 0.5) && (r_6306 < 0.6))) {
                    q_6310 = (q_6310 * 0.52);;
                }
            }
            A_6311.seti(i_6292, i64f(m::round((q_6310 * 6.0))));;
            i_6292 = i_6292 + 1;
        }
        i_2_9475 = 0;; n_2_9474 = S_6290.d[1].get();;
        'l2: while ((i_2_9475 as f64) < n_2_9474) {
            'c2: {
                X_6312 = ((S_6290.rx_.r().get(i_2_9475) * self.g_UU_6166[0]) + (S_6290.rz_.r().get(i_2_9475) * self.g_VV_6167[0]));;
                Y_6313 = ((S_6290.rx_.r().get(i_2_9475) * self.g_UU_6166[1]) + (S_6290.rz_.r().get(i_2_9475) * self.g_VV_6167[1]));;
                Z_6314 = (S_6290.rz_.r().get(i_2_9475) * self.g_VV_6167[2]);;
                v_3_9480 = (((X_6312 * a_6295) + (Y_6313 * b_6296)) + (Z_6314 * c_6297));;
                if (v_3_9480 >= 0.0) {
                    S_6290.rs_.r().seti(i_2_9475, 1);;
                    break 'c2;
                }
                d_6315 = m::sqrt(((((X_6312 * X_6312) + (Y_6313 * Y_6313)) + (Z_6314 * Z_6314)) - (v_3_9480 * v_3_9480)));;
                { let t0 = S_6290.rs_.get(); let t1 = i_2_9475; let t2 = self.f_clamp_2_0((((d_6315 - 39.0) / 5.0) + 0.5), 0, 1); t0.set(t1, t2); };
            }
            i_2_9475 = i_2_9475 + 1;
        }
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_skyPx_938(&self, sk_6436: &Ta<f32>) {
        let mut y_6437: i64 = 0;
        let mut x_6438: i64 = 0;
        let mut p_6439: i64 = 0;
        let mut r_6440: f64 = f64::NAN;
        let mut g_6441: f64 = f64::NAN;
        let mut b_6442: f64 = f64::NAN;
        let mut F_6443: Ta<u8> = <Ta<u8>>::u();
        p_6439 = 0;
        F_6443 = self.g_fb_5.clone();
        y_6437 = 0;;
        'l1: while (y_6437 < (45 + 1)) {
            r_6440 = sk_6436.get((y_6437 * 3));;
            g_6441 = sk_6436.get(((y_6437 * 3) + 1));;
            b_6442 = sk_6436.get(((y_6437 * 3) + 2));;
            x_6438 = 0;;
            'l2: while (x_6438 < 128) {
                F_6443.set(p_6439, r_6440);;
                F_6443.set((p_6439 + 1), g_6441);;
                F_6443.set((p_6439 + 2), b_6442);;
                x_6438 = x_6438 + 1; p_6439 = (p_6439 + 3);;
            }
            y_6437 = y_6437 + 1;
        }
    }

    fn f_bl_912_0(&self, x_6253: f64, y_6254: f64, c_6255: [f64; 3], a_6256: f64) {
        let mut a_6256 = a_6256;
        let mut i_6257: i64 = 0;
        let mut F_6258: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_9450: i64 = 0;
        let mut y_2_9451: i64 = 0;
        x_2_9450 = i64f(m::floor(x_6253));;
        y_2_9451 = i64f(m::floor(y_6254));;
        if ((((x_2_9450 < 0) || (y_2_9451 < 0)) || (x_2_9450 >= 128)) || (y_2_9451 >= 64)) {
            return;
        }
        if (a_6256 > 1.0) {
            a_6256 = 1.0;;
        }
        i_6257 = (((y_2_9451 * 128) + x_2_9450) * 3);
        F_6258 = self.g_fb_5.clone();
        { let t0 = i_6257; let t1 = F_6258.geti(t0); let t2 = ((t1 as f64) + ((c_6255[0] - (F_6258.geti(i_6257) as f64)) * a_6256)); F_6258.set(t0, t2);  };
        { let t3 = (i_6257 + 1); let t4 = F_6258.geti(t3); let t5 = ((t4 as f64) + ((c_6255[1] - (F_6258.geti((i_6257 + 1)) as f64)) * a_6256)); F_6258.set(t3, t5);  };
        { let t6 = (i_6257 + 2); let t7 = F_6258.geti(t6); let t8 = ((t7 as f64) + ((c_6255[2] - (F_6258.geti((i_6257 + 2)) as f64)) * a_6256)); F_6258.set(t6, t8);  };
    }

    fn f_mx_909(&self, a_6244: &Arr<f64>, b_6245: &Arr<f64>, t_6246: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_6244.get(0) + ((b_6245.get(0) - a_6244.get(0)) * t_6246)), (a_6244.get(1) + ((b_6245.get(1) - a_6244.get(1)) * t_6246)), (a_6244.get(2) + ((b_6245.get(2) - a_6244.get(2)) * t_6246))]);
    }

    fn f_tod3_976(&self, S_6933: &R<S6>, A_6934: &Arr<Arr<Arr<f64>>>, o_6935: i64) -> Arr<f64> {
        let mut d_6936: Ta<f64> = <Ta<f64>>::u();
        d_6936 = S_6933.dw_.get();
        return Arr::<f64>::of(vec![(((A_6934.at(0).at(o_6935).get(0) * d_6936.get(0)) + (A_6934.at(1).at(o_6935).get(0) * d_6936.get(1))) + (A_6934.at(2).at(o_6935).get(0) * d_6936.get(2))), (((A_6934.at(0).at(o_6935).get(1) * d_6936.get(0)) + (A_6934.at(1).at(o_6935).get(1) * d_6936.get(1))) + (A_6934.at(2).at(o_6935).get(1) * d_6936.get(2))), (((A_6934.at(0).at(o_6935).get(2) * d_6936.get(0)) + (A_6934.at(1).at(o_6935).get(2) * d_6936.get(1))) + (A_6934.at(2).at(o_6935).get(2) * d_6936.get(2)))]);
    }

    fn f_giantPx_939(&self, S_6444: &R<S6>, lut_6445: &Ta<f32>, rot_6446: f64, a0_6447: i64) {
        let mut i_6448: i64 = 0;
        let mut n_6449: f64 = f64::NAN;
        let mut F_6450: Ta<u8> = <Ta<u8>>::u();
        let mut I_6451: Ta<i32> = <Ta<i32>>::u();
        let mut A_6452: Ta<f32> = <Ta<f32>>::u();
        let mut T_6453: Ta<i32> = <Ta<i32>>::u();
        let mut L_6454: Ta<i32> = <Ta<i32>>::u();
        let mut G_6455: Ta<u8> = <Ta<u8>>::u();
        let mut X_6456: Ta<u8> = <Ta<u8>>::u();
        let mut N_6457: Ta<f32> = <Ta<f32>>::u();
        let mut r1_6458: i64 = 0;
        let mut r2_6459: i64 = 0;
        let mut j_6460: i64 = 0;
        let mut p_6461: i64 = 0;
        let mut a_6462: f64 = f64::NAN;
        let mut t_6463: i64 = 0;
        let mut j_2_9550: i64 = 0;
        n_6449 = S_6444.d[0].get();
        F_6450 = self.g_fb_5.clone();
        I_6451 = S_6444.gi_.get();
        A_6452 = S_6444.ga_.get();
        T_6453 = S_6444.gt_.get();
        L_6454 = S_6444.gl_.get();
        G_6455 = S_6444.gs_.get();
        X_6456 = S_6444.tx_.get();
        N_6457 = S_6444.fn__.get();
        r1_6458 = (i32f(rot_6446) | i32i(0));
        r2_6459 = (i32f((rot_6446 * 1.7)) | i32i(0));
        i_6448 = 0;;
        'l1: while ((i_6448 as f64) < n_6449) {
            t_6463 = T_6453.geti(i_6448);;
            j_6460 = L_6454.geti(i_6448);;
            p_6461 = ((((X_6456.geti((t_6463 + (i32i((j_6460 + r1_6458)) & i32i(255)))) * 2) + (if (N_6457.get((t_6463 + (i32i((j_6460 + r2_6459)) & i32i(255)))) > 0.6) { 1 } else { 0 })) * 21) + (G_6455.geti(i_6448) * 3));;
            j_2_9550 = (I_6451.geti(i_6448) * 3);;
            a_6462 = (A_6452.get(i_6448) * (a0_6447 as f64));;
            { let t0 = j_2_9550; let t1 = F_6450.geti(t0); let t2 = ((t1 as f64) + ((lut_6445.get(p_6461) - (F_6450.geti(j_2_9550) as f64)) * a_6462)); F_6450.set(t0, t2);  };
            { let t3 = (j_2_9550 + 1); let t4 = F_6450.geti(t3); let t5 = ((t4 as f64) + ((lut_6445.get((p_6461 + 1)) - (F_6450.geti((j_2_9550 + 1)) as f64)) * a_6462)); F_6450.set(t3, t5);  };
            { let t6 = (j_2_9550 + 2); let t7 = F_6450.geti(t6); let t8 = ((t7 as f64) + ((lut_6445.get((p_6461 + 2)) - (F_6450.geti((j_2_9550 + 2)) as f64)) * a_6462)); F_6450.set(t6, t8);  };
            i_6448 = i_6448 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: i64, y_368: i64, c_369: &Arr<f64>, a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7165: i64 = 0;
        let mut y_2_7166: i64 = 0;
        let mut c_2_7167: Arr<f64> = <Arr<f64>>::u();
        x_2_7165 = x_367;;
        y_2_7166 = y_368;;
        if (((((x_2_7165 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7165 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7166 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7166 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7167 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7166 * 128) + x_2_7165) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_7167.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7167.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7167.get(2));;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7167.get(0) - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7167.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7167.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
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
        let mut x0_2_7175: i64 = 0;
        let mut y0_2_7176: i64 = 0;
        let mut x1_2_7177: i64 = 0;
        let mut y1_2_7178: i64 = 0;
        x0_2_7175 = i64f(m::round(x0_400));;
        y0_2_7176 = i64f(m::round(y0_401));;
        x1_2_7177 = i64f(m::round(x1_402));;
        y1_2_7178 = i64f(m::round(y1_403));;
        dx_406 = (x1_2_7177 - x0_2_7175).abs();
        dy_407 = (-((y1_2_7178 - y0_2_7176).abs()));
        sx_408 = (if (x0_2_7175 < x1_2_7177) { 1 } else { (-1) });
        sy_409 = (if (y0_2_7176 < y1_2_7178) { 1 } else { (-1) });
        e_410 = (dx_406 + dy_407);
        n_411 = 0;
        'l1: loop {
            self.f_px_20_0(x0_2_7175, y0_2_7176, &c_404, a_405);
            if (((x0_2_7175 == x1_2_7177) && (y0_2_7176 == y1_2_7178)) || ({ let o_ = n_411; n_411 = o_ + 1; o_ } > 400)) {
                break 'l1;
            }
            e2_412 = (2 * e_410);
            if (e2_412 >= dy_407) {
                e_410 = (e_410 + dy_407);;
                x0_2_7175 = (x0_2_7175 + sx_408);;
            }
            if (e2_412 <= dx_406) {
                e_410 = (e_410 + dx_406);;
                y0_2_7176 = (y0_2_7176 + sy_409);;
            }
        }
    }

    fn f_boltPx_959(&self, S_6781: &R<S6>, n_6782: f64, f_6783: f64, c_6784: [f64; 3], core_6785: f64) {
        let mut q_6786: R<S22> = <R<S22>>::u();
        let mut cx_6787: f64 = f64::NAN;
        let mut cy_6788: f64 = f64::NAN;
        let mut x_6789: f64 = f64::NAN;
        let mut y_6790: f64 = f64::NAN;
        let mut d_6791: f64 = f64::NAN;
        let mut i_6792: f64 = f64::NAN;
        let mut T_6793: Ta<f32> = <Ta<f32>>::u();
        let mut L_6794: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3_9712: i64 = 0;
        q_6786 = self.g_BOLT_6209.getf((n_6782 % 5.0));
        cx_6787 = q_6786._0_.get()[0];
        cy_6788 = q_6786._0_.get()[1];
        T_6793 = S_6781.fn__.get();
        y_6790 = m::max(0.0, (cy_6788 - 14.0));;
        'l1: while ((y_6790 < (cy_6788 + 14.0)) && (y_6790 < 45.0)) {
            x_6789 = (cx_6787 - 28.0);;
            'l2: while (x_6789 < (cx_6787 + 28.0)) {
                'c2: {
                    i_6792 = (((x_6789 - 86.0) * (x_6789 - 86.0)) + ((y_6790 - 43.0) * (y_6790 - 43.0)));;
                    if (i_6792 > (((39 * 39) - 40) as f64)) {
                        break 'c2;
                    }
                    d_6791 = ((1.0 - (m::sqrt(((((x_6789 - cx_6787) * (x_6789 - cx_6787)) / 4.0) + ((y_6790 - cy_6788) * (y_6790 - cy_6788)))) / 13.0)) + ((T_6793.get((i32i(i32i((i32f((y_6790 * 4.0)) & i32i(63))) << (8 & 31)) + (i32f((x_6789 * 3.0)) & i32i(255)))) - 0.5) * 0.9));;
                    if (d_6791 > 0.0) {
                        self.f_bl_912_0(x_6789, y_6790, c_6784, ((if (d_6791 > 0.55) { 0.9 } else { (if (d_6791 > 0.25) { 0.62 } else { 0.34 }) }) * f_6783));
                    }
                }
                x_6789 = x_6789 + 1.0;
            }
            y_6790 = y_6790 + 1.0;
        }
        if (core_6785 > 0.03) {
            L_6794 = q_6786._1_.get();; i_3_9712 = 0;;
            'l3: while (i_3_9712 < L_6794.len()) {
                self.f_line_26(L_6794.at(i_3_9712)[0], L_6794.at(i_3_9712)[1], L_6794.at(i_3_9712)[2], L_6794.at(i_3_9712)[3], &Arr::of(vec![255.0, 255.0, 255.0]), core_6785);
                if (i_3_9712 < 4) {
                    self.f_line_26(L_6794.at(i_3_9712)[0], (L_6794.at(i_3_9712)[1] + 1.0), L_6794.at(i_3_9712)[2], (L_6794.at(i_3_9712)[3] + 1.0), &Arr::of(vec![255.0, 244.0, 255.0]), (core_6785 * 0.8));
                }
                i_3_9712 = i_3_9712 + 1;
            }
        }
    }

    fn f_ringPx_940(&self, S_6464: &R<S6>, lut_6465: &Ta<f32>, off_6466: f64, a0_6467: f64) {
        let mut i_6468: i64 = 0;
        let mut n_6469: f64 = f64::NAN;
        let mut F_6470: Ta<u8> = <Ta<u8>>::u();
        let mut I_6471: Ta<i32> = <Ta<i32>>::u();
        let mut B_6472: Ta<u8> = <Ta<u8>>::u();
        let mut A_6473: Ta<f32> = <Ta<f32>>::u();
        let mut T_6474: Ta<i32> = <Ta<i32>>::u();
        let mut Q_6475: Ta<i32> = <Ta<i32>>::u();
        let mut G_6476: Ta<f32> = <Ta<f32>>::u();
        let mut N_6477: Ta<f32> = <Ta<f32>>::u();
        let mut o_6478: i64 = 0;
        let mut p_6479: i64 = 0;
        let mut j_6480: i64 = 0;
        let mut a_6481: f64 = f64::NAN;
        let mut v_6482: f64 = f64::NAN;
        let mut s_6483: f64 = f64::NAN;
        let mut r_6484: f64 = f64::NAN;
        let mut g_6485: f64 = f64::NAN;
        let mut b_6486: f64 = f64::NAN;
        let mut v_2_9554: f64 = f64::NAN;
        n_6469 = S_6464.d[1].get();
        F_6470 = self.g_fb_5.clone();
        I_6471 = S_6464.ri_.get();
        B_6472 = S_6464.rb_.get();
        A_6473 = S_6464.ra_.get();
        T_6474 = S_6464.rt_.get();
        Q_6475 = S_6464.rf_.get();
        G_6476 = S_6464.rs_.get();
        N_6477 = S_6464.fn__.get();
        o_6478 = (i32f(off_6466) | i32i(0));
        i_6468 = 0;;
        'l1: while ((i_6468 as f64) < n_6469) {
            v_6482 = N_6477.get((Q_6475.geti(i_6468) + (i32i((T_6474.geti(i_6468) + o_6478)) & i32i(255))));;
            p_6479 = (B_6472.geti(i_6468) * 6);;
            s_6483 = G_6476.get(i_6468);;
            r_6484 = (lut_6465.get((p_6479 + 3)) + ((lut_6465.get(p_6479) - lut_6465.get((p_6479 + 3))) * s_6483));;
            g_6485 = (lut_6465.get((p_6479 + 4)) + ((lut_6465.get((p_6479 + 1)) - lut_6465.get((p_6479 + 4))) * s_6483));;
            b_6486 = (lut_6465.get((p_6479 + 5)) + ((lut_6465.get((p_6479 + 2)) - lut_6465.get((p_6479 + 5))) * s_6483));;
            a_6481 = ((vg(&self.g_RA_6155, B_6472.geti(i_6468)) * A_6473.get(i_6468)) * a0_6467);;
            if (v_6482 > 0.62) {
                v_2_9554 = (0.4 * s_6483);;
                r_6484 = (r_6484 + ((255.0 - r_6484) * v_2_9554));;
                g_6485 = (g_6485 + ((255.0 - g_6485) * v_2_9554));;
                b_6486 = (b_6486 + ((255.0 - b_6486) * v_2_9554));;
            } else {
                if (v_6482 < 0.36) {
                    a_6481 = (a_6481 * 0.72);;
                }
            }
            j_6480 = (I_6471.geti(i_6468) * 3);;
            { let t0 = j_6480; let t1 = F_6470.geti(t0); let t2 = ((t1 as f64) + ((r_6484 - (F_6470.geti(j_6480) as f64)) * a_6481)); F_6470.set(t0, t2);  };
            { let t3 = (j_6480 + 1); let t4 = F_6470.geti(t3); let t5 = ((t4 as f64) + ((g_6485 - (F_6470.geti((j_6480 + 1)) as f64)) * a_6481)); F_6470.set(t3, t5);  };
            { let t6 = (j_6480 + 2); let t7 = F_6470.geti(t6); let t8 = ((t7 as f64) + ((b_6486 - (F_6470.geti((j_6480 + 2)) as f64)) * a_6481)); F_6470.set(t6, t8);  };
            i_6468 = i_6468 + 1;
        }
    }

    fn f_ringPos_941(&self, f_6487: f64, an_6488: f64, o_6489: &Arr<f64>) {
        let mut r_6490: f64 = f64::NAN;
        let mut X_6491: f64 = f64::NAN;
        let mut Z_6492: f64 = f64::NAN;
        r_6490 = (47.0 + (((91 - 47) as f64) * f_6487));
        X_6491 = (r_6490 * m::cos(an_6488));
        Z_6492 = (r_6490 * m::sin(an_6488));
        o_6489.set(0, ((86.0 + (X_6491 * self.g_UU_6166[0])) + (Z_6492 * self.g_VV_6167[0])));;
        o_6489.set(1, ((43.0 + (X_6491 * self.g_UU_6166[1])) + (Z_6492 * self.g_VV_6167[1])));;
        o_6489.set(2, (Z_6492 * self.g_VV_6167[2]));;
        o_6489.set(3, (o_6489.get(0) - 86.0));;
        o_6489.set(4, (o_6489.get(1) - 43.0));;
    }

    fn f_bl_912_1(&self, x_6253: i64, y_6254: i64, c_6255: &Arr<f64>, a_6256: f64) {
        let mut a_6256 = a_6256;
        let mut i_6257: i64 = 0;
        let mut F_6258: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_9450: i64 = 0;
        let mut y_2_9451: i64 = 0;
        x_2_9450 = x_6253;;
        y_2_9451 = y_6254;;
        if ((((x_2_9450 < 0) || (y_2_9451 < 0)) || (x_2_9450 >= 128)) || (y_2_9451 >= 64)) {
            return;
        }
        if (a_6256 > 1.0) {
            a_6256 = 1.0;;
        }
        i_6257 = (((y_2_9451 * 128) + x_2_9450) * 3);
        F_6258 = self.g_fb_5.clone();
        { let t0 = i_6257; let t1 = F_6258.geti(t0); let t2 = ((t1 as f64) + ((c_6255.get(0) - (F_6258.geti(i_6257) as f64)) * a_6256)); F_6258.set(t0, t2);  };
        { let t3 = (i_6257 + 1); let t4 = F_6258.geti(t3); let t5 = ((t4 as f64) + ((c_6255.get(1) - (F_6258.geti((i_6257 + 1)) as f64)) * a_6256)); F_6258.set(t3, t5);  };
        { let t6 = (i_6257 + 2); let t7 = F_6258.geti(t6); let t8 = ((t7 as f64) + ((c_6255.get(2) - (F_6258.geti((i_6257 + 2)) as f64)) * a_6256)); F_6258.set(t6, t8);  };
    }

    fn f_shadowDot_945(&self, cx_6531: f64, cy_6532: f64, cz_6533: f64, r_6534: f64, L_6535: [f64; 3], dk_6536: &Arr<f64>, a_6537: f64) {
        let mut b_6538: f64 = f64::NAN;
        let mut q_6539: f64 = f64::NAN;
        let mut D_6540: f64 = f64::NAN;
        let mut t_6541: f64 = f64::NAN;
        let mut x_6542: f64 = f64::NAN;
        let mut y_6543: f64 = f64::NAN;
        let mut z_6544: f64 = f64::NAN;
        let mut i_6545: i64 = 0;
        let mut j_6546: i64 = 0;
        let mut k_6547: f64 = f64::NAN;
        let mut q_2_9584: f64 = f64::NAN;
        b_6538 = (((cx_6531 * L_6535[0]) + (cy_6532 * L_6535[1])) + (cz_6533 * L_6535[2]));
        q_6539 = ((((cx_6531 * cx_6531) + (cy_6532 * cy_6532)) + (cz_6533 * cz_6533)) - ((39 * 39) as f64));
        D_6540 = ((b_6538 * b_6538) - q_6539);
        if ((D_6540 <= 0.0) || (b_6538 <= 0.0)) {
            return;
        }
        t_6541 = (b_6538 - m::sqrt(D_6540));;
        if (t_6541 < 0.0) {
            return;
        }
        x_6542 = (cx_6531 - (L_6535[0] * t_6541));;
        y_6543 = (cy_6532 - (L_6535[1] * t_6541));;
        z_6544 = (cz_6533 - (L_6535[2] * t_6541));;
        if (z_6544 < 3.0) {
            return;
        }
        q_2_9584 = m::max(0.5, (z_6544 / 39.0));;
        x_6542 = (x_6542 + 86.0);;
        y_6543 = (y_6543 + 43.0);;
        j_6546 = (-3);;
        'l1: while (j_6546 <= 3) {
            i_6545 = (-3);;
            'l2: while (i_6545 <= 3) {
                k_6547 = self.f_clamp_2_0(((r_6534 + 0.5) - m::sqrt(((((i_6545 * i_6545) as f64) / (q_2_9584 * q_2_9584)) + ((j_6546 * j_6546) as f64)))), 0, 1);;
                if ((k_6547 > 0.0) && ((y_6543 + (j_6546 as f64)) < 45.0)) {
                    self.f_bl_912_1((i64f(m::round(x_6542)) + i_6545), (i64f(m::round(y_6543)) + j_6546), &dk_6536, (a_6537 * k_6547));
                }
                i_6545 = i_6545 + 1;
            }
            j_6546 = j_6546 + 1;
        }
    }

    fn f_lightAt_942(&self, L_6493: [f64; 3], x_6494: f64, y_6495: f64, z_6496: f64) -> f64 {
        let mut v_6497: f64 = f64::NAN;
        v_6497 = (((x_6494 * L_6493[0]) + (y_6495 * L_6493[1])) + (z_6496 * L_6493[2]));
        if (v_6497 >= 0.0) {
            return 1.0;
        }
        return self.f_clamp_2_0((((m::sqrt(((((x_6494 * x_6494) + (y_6495 * y_6495)) + (z_6496 * z_6496)) - (v_6497 * v_6497))) - 39.0) / 4.0) + 0.5), 0, 1);
    }

    fn f_bl_912_2(&self, x_6253: f64, y_6254: f64, c_6255: &Arr<f64>, a_6256: f64) {
        let mut a_6256 = a_6256;
        let mut i_6257: i64 = 0;
        let mut F_6258: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_9450: i64 = 0;
        let mut y_2_9451: i64 = 0;
        x_2_9450 = i64f(m::floor(x_6253));;
        y_2_9451 = i64f(m::floor(y_6254));;
        if ((((x_2_9450 < 0) || (y_2_9451 < 0)) || (x_2_9450 >= 128)) || (y_2_9451 >= 64)) {
            return;
        }
        if (a_6256 > 1.0) {
            a_6256 = 1.0;;
        }
        i_6257 = (((y_2_9451 * 128) + x_2_9450) * 3);
        F_6258 = self.g_fb_5.clone();
        { let t0 = i_6257; let t1 = F_6258.geti(t0); let t2 = ((t1 as f64) + ((c_6255.get(0) - (F_6258.geti(i_6257) as f64)) * a_6256)); F_6258.set(t0, t2);  };
        { let t3 = (i_6257 + 1); let t4 = F_6258.geti(t3); let t5 = ((t4 as f64) + ((c_6255.get(1) - (F_6258.geti((i_6257 + 1)) as f64)) * a_6256)); F_6258.set(t3, t5);  };
        { let t6 = (i_6257 + 2); let t7 = F_6258.geti(t6); let t8 = ((t7 as f64) + ((c_6255.get(2) - (F_6258.geti((i_6257 + 2)) as f64)) * a_6256)); F_6258.set(t6, t8);  };
    }

    fn f_ball_943(&self, cx_6498: f64, cy_6499: f64, r_6500: f64, L_6501: [f64; 3], lit_6502: &Arr<f64>, dk_6503: &Arr<f64>, a_6504: f64, cr_6505: i64) {
        let mut x_6506: i64 = 0;
        let mut y_6507: i64 = 0;
        let mut dx_6508: f64 = f64::NAN;
        let mut dy_6509: f64 = f64::NAN;
        let mut d_6510: f64 = f64::NAN;
        let mut v_6511: f64 = f64::NAN;
        let mut k_6512: f64 = f64::NAN;
        let mut c_6513: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9568: f64 = f64::NAN;
        let mut v_3_9569: f64 = f64::NAN;
        y_6507 = 0.max(i64f(m::floor(((cy_6499 - r_6500) - 1.0))));;
        'l1: while (((y_6507 as f64) <= ((cy_6499 + r_6500) + 1.0)) && (y_6507 < (45 + 1))) {
            x_6506 = i64f(m::floor(((cx_6498 - r_6500) - 1.0)));;
            'l2: while ((x_6506 as f64) <= ((cx_6498 + r_6500) + 1.0)) {
                'c2: {
                    dx_6508 = (((x_6506 as f64) - cx_6498) / r_6500);;
                    dy_6509 = (((y_6507 as f64) - cy_6499) / r_6500);;
                    d_6510 = m::sqrt(((dx_6508 * dx_6508) + (dy_6509 * dy_6509)));;
                    k_6512 = self.f_clamp_2_0((((1.0 - d_6510) * r_6500) + 0.5), 0, 1);;
                    if (k_6512 <= 0.0) {
                        break 'c2;
                    }
                    if (d_6510 > 0.99) {
                        dx_6508 = (dx_6508 * (0.99 / d_6510));;
                        dy_6509 = (dy_6509 * (0.99 / d_6510));;
                    }
                    v_6511 = (((dx_6508 * L_6501[0]) + (dy_6509 * L_6501[1])) + (m::sqrt(((1.0 - (dx_6508 * dx_6508)) - (dy_6509 * dy_6509))) * L_6501[2]));;
                    v_2_9568 = self.f_clamp_2_0(((v_6511 * 2.4) + 0.3), 0, 1);;
                    v_3_9569 = ((i64f(m::round((v_2_9568 * 4.0))) as f64) / 4.0);;
                    if ((cr_6505 != 0) && ((((((dx_6508 + 0.3) * (dx_6508 + 0.3)) * 0.6) + ((dy_6509 - 0.05) * (dy_6509 - 0.05))) < 0.11) || ((((dx_6508 - 0.42) * (dx_6508 - 0.42)) + ((dy_6509 + 0.5) * (dy_6509 + 0.5))) < 0.04))) {
                        v_3_9569 = (v_3_9569 * 0.72);;
                    }
                    c_6513 = self.f_mx_909(&dk_6503, &lit_6502, v_3_9569);;
                    self.f_bl_912_1(x_6506, y_6507, &c_6513, (k_6512 * a_6504));
                }
                x_6506 = x_6506 + 1;
            }
            y_6507 = y_6507 + 1;
        }
    }

    fn f_bl_912_3(&self, x_6253: i64, y_6254: i64, c_6255: [f64; 3], a_6256: f64) {
        let mut a_6256 = a_6256;
        let mut i_6257: i64 = 0;
        let mut F_6258: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_9450: i64 = 0;
        let mut y_2_9451: i64 = 0;
        x_2_9450 = x_6253;;
        y_2_9451 = y_6254;;
        if ((((x_2_9450 < 0) || (y_2_9451 < 0)) || (x_2_9450 >= 128)) || (y_2_9451 >= 64)) {
            return;
        }
        if (a_6256 > 1.0) {
            a_6256 = 1.0;;
        }
        i_6257 = (((y_2_9451 * 128) + x_2_9450) * 3);
        F_6258 = self.g_fb_5.clone();
        { let t0 = i_6257; let t1 = F_6258.geti(t0); let t2 = ((t1 as f64) + ((c_6255[0] - (F_6258.geti(i_6257) as f64)) * a_6256)); F_6258.set(t0, t2);  };
        { let t3 = (i_6257 + 1); let t4 = F_6258.geti(t3); let t5 = ((t4 as f64) + ((c_6255[1] - (F_6258.geti((i_6257 + 1)) as f64)) * a_6256)); F_6258.set(t3, t5);  };
        { let t6 = (i_6257 + 2); let t7 = F_6258.geti(t6); let t8 = ((t7 as f64) + ((c_6255[2] - (F_6258.geti((i_6257 + 2)) as f64)) * a_6256)); F_6258.set(t6, t8);  };
    }

    fn f_bigMoon_944(&self, cx_6514: f64, cy_6515: f64, r_6516: f64, L_6517: [f64; 3], lit_6518: &Arr<f64>, dk_6519: &Arr<f64>) {
        let mut x_6520: i64 = 0;
        let mut y_6521: i64 = 0;
        let mut dx_6522: f64 = f64::NAN;
        let mut dy_6523: f64 = f64::NAN;
        let mut d_6524: f64 = f64::NAN;
        let mut v_6525: f64 = f64::NAN;
        let mut k_6526: f64 = f64::NAN;
        let mut i_6527: i64 = 0;
        let mut q_6528: [f64; 5] = <[f64; 5]>::u();
        let mut m_6529: f64 = f64::NAN;
        let mut c_6530: Arr<f64> = <Arr<f64>>::u();
        let mut v_2_9577: f64 = f64::NAN;
        let mut m_2_9579: f64 = f64::NAN;
        y_6521 = 0.max(i64f(m::floor(((cy_6515 - r_6516) - 1.0))));;
        'l1: while (((y_6521 as f64) <= ((cy_6515 + r_6516) + 1.0)) && (y_6521 < (45 + 1))) {
            x_6520 = i64f(m::floor(((cx_6514 - r_6516) - 1.0)));;
            'l2: while ((x_6520 as f64) <= ((cx_6514 + r_6516) + 1.0)) {
                'c2: {
                    dx_6522 = (((x_6520 as f64) - cx_6514) / r_6516);;
                    dy_6523 = (((y_6521 as f64) - cy_6515) / r_6516);;
                    d_6524 = m::sqrt(((dx_6522 * dx_6522) + (dy_6523 * dy_6523)));;
                    k_6526 = self.f_clamp_2_0((((1.0 - d_6524) * r_6516) + 0.5), 0, 1);;
                    if (k_6526 <= 0.0) {
                        break 'c2;
                    }
                    if (d_6524 > 0.98) {
                        dx_6522 = (dx_6522 * (0.98 / d_6524));;
                        dy_6523 = (dy_6523 * (0.98 / d_6524));;
                    }
                    v_6525 = self.f_clamp_2_0((((((dx_6522 * L_6517[0]) + (dy_6523 * L_6517[1])) + (m::sqrt(((1.0 - (dx_6522 * dx_6522)) - (dy_6523 * dy_6523))) * L_6517[2])) * 3.2) + 0.52), 0, 1);;
                    v_2_9577 = ((i64f(m::round((v_6525 * 5.0))) as f64) / 5.0);;
                    m_6529 = 1.0;;
                    i_6527 = 0;;
                    'l3: while (i_6527 < 4) {
                        q_6528 = self.g_CRT_6193.get(i_6527);;
                        if ((((((dx_6522 - q_6528[0]) * (dx_6522 - q_6528[0])) / q_6528[2]) / q_6528[2]) + ((((dy_6523 - q_6528[1]) * (dy_6523 - q_6528[1])) / q_6528[3]) / q_6528[3])) < 1.0) {
                            m_6529 = q_6528[4];;
                        }
                        i_6527 = i_6527 + 1;
                    }
                    c_6530 = self.f_mx_909(&dk_6519, &lit_6518, v_2_9577);;
                    m_2_9579 = (1.0 - ((1.0 - m_6529) * (if (v_2_9577 > 0.7) { 0.7 } else { 1.0 })));;
                    self.f_bl_912_3(x_6520, y_6521, [(c_6530.get(0) * m_2_9579), (c_6530.get(1) * m_2_9579), (c_6530.get(2) * m_2_9579)], k_6526);
                }
                x_6520 = x_6520 + 1;
            }
            y_6521 = y_6521 + 1;
        }
    }

    fn f_moons_980(&self, S_6960: &R<S6>, L_6961: [f64; 3], lit_6962: &Arr<f64>, dk_6963: &Arr<f64>, sh_6964: &Arr<f64>, a_6965: f64, N_6966: f64) {
        let mut i_6967: i64 = 0;
        let mut q_6968: [f64; 4] = <[f64; 4]>::u();
        let mut an_6969: f64 = f64::NAN;
        let mut o_6970: Arr<f64> = <Arr<f64>>::u();
        let mut k_6971: f64 = f64::NAN;
        let mut u_6972: f64 = f64::NAN;
        let mut x_6973: f64 = f64::NAN;
        let mut y_6974: f64 = f64::NAN;
        let mut i_2_9771: i64 = 0;
        let mut i_3_9772: i64 = 0;
        let mut q_3_9774: [f64; 4] = <[f64; 4]>::u();
        let mut an_3_9776: f64 = f64::NAN;
        let mut an_4_9777: f64 = f64::NAN;
        let mut k_3_9780: f64 = f64::NAN;
        o_6970 = self.g_O5_6231.clone();
        i_6967 = 0;;
        'l1: while (i_6967 < 3) {
            q_6968 = self.g_MOONS_6232.get(i_6967);;
            an_6969 = (q_6968[3] - (S_6960.d[5].get() * q_6968[1]));;
            self.f_ringPos_941(q_6968[0], an_6969, &o_6970);
            if (o_6970.get(2) > 0.0) {
                self.f_shadowDot_945(o_6970.get(3), o_6970.get(4), o_6970.get(2), (q_6968[2] * 0.9), L_6961, &sh_6964, ((0.8 * a_6965) * (1.0 - N_6966)));
            }
            i_6967 = i_6967 + 1;
        }
        if ((S_6960.d[5].get() % 74.0) < 58.0) {
            u_6972 = ((S_6960.d[5].get() % 74.0) / 58.0);;
            x_6973 = (46.0 + (74.0 * u_6972));;
            y_6974 = ((56.0 - (74.0 * u_6972)) + ((10.0 * u_6972) * u_6972));;
            self.f_shadowDot_945(((x_6973 + 14.0) - 86.0), ((y_6974 + 4.0) - 43.0), 60.0, 2.8, L_6961, &sh_6964, ((0.6 * a_6965) * (1.0 - N_6966)));
        }
        i_2_9771 = 0;;
        'l2: while (i_2_9771 < 7) {
            'c2: {
                an_3_9776 = (3.3 - (((S_6960.d[5].get() * (0.1 + (0.02 * self.f_hsh_84_0(i_2_9771)))) + ((i_2_9771 as f64) * 0.47)) % 3.3));;
                self.f_ringPos_941(vg(&([0.3, 0.7, 0.2, 0.8, 0.4, 0.65, 0.34]), i_2_9771), an_3_9776, &o_6970);
                k_6971 = ((self.f_lightAt_942(L_6961, o_6970.get(3), o_6970.get(4), o_6970.get(2)) * a_6965) * (0.65 + (0.35 * m::sin(((S_6960.d[5].get() * 2.0) + ((i_2_9771 * 2) as f64))))));;
                if ((o_6970.get(1) > 45.0) || (k_6971 < 0.05)) {
                    break 'c2;
                }
                self.f_bl_912_2(o_6970.get(0), o_6970.get(1), &self.g_WHITE_6156, k_6971);
                self.f_bl_912_2((o_6970.get(0) + 1.0), o_6970.get(1), &self.g_WHITE_6156, k_6971);
                self.f_bl_912_2((o_6970.get(0) - 1.0), o_6970.get(1), &self.g_WHITE_6156, (k_6971 * 0.45));
                self.f_bl_912_2((o_6970.get(0) + 2.0), o_6970.get(1), &self.g_WHITE_6156, (k_6971 * 0.45));
                self.f_bl_912_2(o_6970.get(0), (o_6970.get(1) - 1.0), &self.g_WHITE_6156, (k_6971 * 0.45));
                self.f_bl_912_2(o_6970.get(0), (o_6970.get(1) + 1.0), &self.g_WHITE_6156, (k_6971 * 0.45));
            }
            i_2_9771 = i_2_9771 + 1;
        }
        i_3_9772 = 0;;
        'l3: while (i_3_9772 < 3) {
            q_3_9774 = self.g_MOONS_6232.get(i_3_9772);;
            an_4_9777 = (q_3_9774[3] - (S_6960.d[5].get() * q_3_9774[1]));;
            self.f_ringPos_941(q_3_9774[0], an_4_9777, &o_6970);
            if ((o_6970.get(1) < ((45 + 3) as f64)) && ((o_6970.get(2) > 0.0) || (((o_6970.get(3) * o_6970.get(3)) + (o_6970.get(4) * o_6970.get(4))) > ((39 * 39) as f64)))) {
                k_3_9780 = (0.35 + (0.65 * self.f_lightAt_942(L_6961, o_6970.get(3), o_6970.get(4), o_6970.get(2))));;
                self.f_ball_943(o_6970.get(0), o_6970.get(1), q_3_9774[2], L_6961, &self.f_mx_909(&dk_6963, &lit_6962, k_3_9780), &dk_6963, a_6965, 0);
            }
            i_3_9772 = i_3_9772 + 1;
        }
        if ((S_6960.d[5].get() % 74.0) < 58.0) {
            self.f_bigMoon_944(x_6973, y_6974, 6.2, L_6961, &lit_6962, &dk_6963);
        }
    }

    fn f_glow_620_0(&self, cx_4144: i64, cy_4145: f64, r_4146: i64, col_4147: &Arr<f64>, a_4148: f64) {
        let mut j_4149: i64 = 0;
        let mut i_4150: i64 = 0;
        let mut d_4151: f64 = f64::NAN;
        let mut cx_2_8514: i64 = 0;
        let mut cy_2_8515: i64 = 0;
        let mut col_2_8516: Arr<f64> = <Arr<f64>>::u();
        if (a_4148 < 0.02) {
            return;
        }
        col_2_8516 = self.f_C_1(&col_4147);;
        cx_2_8514 = cx_4144;;
        cy_2_8515 = i64f(m::round(cy_4145));;
        j_4149 = (-r_4146);
        'l1: while (j_4149 <= r_4146) {
            i_4150 = (-r_4146);
            'l2: while (i_4150 <= r_4146) {
                d_4151 = (1.0 - (m::sqrt((((i_4150 * i_4150) + (j_4149 * j_4149)) as f64)) / (r_4146 as f64)));
                if (d_4151 > 0.0) {
                    self.f_px_20_0((cx_2_8514 + i_4150), (cy_2_8515 + j_4149), &col_2_8516, ((a_4148 * d_4151) * d_4151));
                }
                i_4150 = i_4150 + 1;
            }
            j_4149 = j_4149 + 1;
        }
    }

    fn f_aaDisc_622(&self, cx_4161: i64, cy_4162: f64, r_4163: f64, c_4164: &Arr<f64>, a_4165: f64) {
        let mut R_4166: i64 = 0;
        let mut X_4167: i64 = 0;
        let mut Y_4168: i64 = 0;
        let mut j_4169: i64 = 0;
        let mut i_4170: i64 = 0;
        let mut d_4171: f64 = f64::NAN;
        let mut c_2_8522: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8523: f64 = f64::NAN;
        c_2_8522 = self.f_C_1(&c_4164);;
        a_2_8523 = (if a_4165.is_nan() { 1.0 } else { a_4165 });;
        R_4166 = i64f(m::ceil((r_4163 + 1.0)));
        X_4167 = cx_4161;
        Y_4168 = i64f(m::floor(cy_4162));
        j_4169 = (-R_4166);
        'l1: while (j_4169 <= R_4166) {
            i_4170 = (-R_4166);
            'l2: while (i_4170 <= R_4166) {
                d_4171 = ((r_4163 + 0.5) - m::sqrt((((((X_4167 + i_4170) - cx_4161) * ((X_4167 + i_4170) - cx_4161)) as f64) + ((((Y_4168 + j_4169) as f64) - cy_4162) * (((Y_4168 + j_4169) as f64) - cy_4162)))));
                if (d_4171 > 0.0) {
                    self.f_px_20_0((X_4167 + i_4170), (Y_4168 + j_4169), &c_2_8522, (a_2_8523 * m::min(1.0, d_4171)));
                }
                i_4170 = i_4170 + 1;
            }
            j_4169 = j_4169 + 1;
        }
    }

    fn f_overPx_946(&self, T_6548: &Arr<Ta<f32>>, w0_6549: f64, w1_6550: f64, w2_6551: f64, lv_6552: &Arr<Arr<f64>>, off_6553: i64, ov_6554: f64, lo_6555: f64) {
        let mut x_6556: i64 = 0;
        let mut y_6557: i64 = 0;
        let mut p_6558: i64 = 0;
        let mut j_6559: i64 = 0;
        let mut q_6560: f64 = f64::NAN;
        let mut a_6561: f64 = f64::NAN;
        let mut F_6562: Ta<u8> = <Ta<u8>>::u();
        let mut A_6563: Ta<f32> = <Ta<f32>>::u();
        let mut B_6564: Ta<f32> = <Ta<f32>>::u();
        let mut E_6565: Ta<f32> = <Ta<f32>>::u();
        let mut q_2_9590: Arr<f64> = <Arr<f64>>::u();
        p_6558 = 0;
        F_6562 = self.g_fb_5.clone();
        A_6563 = T_6548.get(0);
        B_6564 = T_6548.get(1);
        E_6565 = T_6548.get(2);
        y_6557 = 0;;
        'l1: while (y_6557 < 45) {
            a_6561 = m::min(1.0, (ov_6554 * (if (y_6557 > 16) { (1.0 - (((y_6557 - 16) as f64) / lo_6555)) } else { 1.0 })));;
            if (a_6561 < 0.01) {
                return;
            }
            x_6556 = 0;;
            'l2: while (x_6556 < 128) {
                j_6559 = (i32i(i32i(y_6557) << (8 & 31)) + (i32i((x_6556 + off_6553)) & i32i(255)));;
                q_6560 = (((A_6563.get(j_6559) * w0_6549) + (B_6564.get(j_6559) * w1_6550)) + (E_6565.get(j_6559) * w2_6551));;
                q_2_9590 = lv_6552.get((if (q_6560 < 0.32) { 0 } else { (if (q_6560 < 0.44) { 1 } else { (if (q_6560 < 0.56) { 2 } else { (if (q_6560 < 0.7) { 3 } else { 4 }) }) }) }));;
                { let t0 = p_6558; let t1 = F_6562.geti(t0); let t2 = ((t1 as f64) + ((q_2_9590.get(0) - (F_6562.geti(p_6558) as f64)) * a_6561)); F_6562.set(t0, t2);  };
                { let t3 = (p_6558 + 1); let t4 = F_6562.geti(t3); let t5 = ((t4 as f64) + ((q_2_9590.get(1) - (F_6562.geti((p_6558 + 1)) as f64)) * a_6561)); F_6562.set(t3, t5);  };
                { let t6 = (p_6558 + 2); let t7 = F_6562.geti(t6); let t8 = ((t7 as f64) + ((q_2_9590.get(2) - (F_6562.geti((p_6558 + 2)) as f64)) * a_6561)); F_6562.set(t6, t8);  };
                x_6556 = x_6556 + 1; p_6558 = (p_6558 + 3);;
            }
            y_6557 = y_6557 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_auroraPx_948(&self, S_6583: &R<S6>, al_6584: f64, x0_6585: i64) {
        let mut k_6586: i64 = 0;
        let mut x_6587: i64 = 0;
        let mut y_6588: i64 = 0;
        let mut b_6589: f64 = f64::NAN;
        let mut h_6590: f64 = f64::NAN;
        let mut a_6591: f64 = f64::NAN;
        let mut u_6592: f64 = f64::NAN;
        let mut n_6593: f64 = f64::NAN;
        let mut F_6594: Ta<u8> = <Ta<u8>>::u();
        let mut i_6595: i64 = 0;
        let mut T_6596: Ta<f32> = <Ta<f32>>::u();
        let mut t_6597: f64 = f64::NAN;
        let mut r_6598: f64 = f64::NAN;
        let mut g_6599: f64 = f64::NAN;
        let mut l_6600: f64 = f64::NAN;
        let mut n_2_9603: f64 = f64::NAN;
        F_6594 = self.g_fb_5.clone();
        T_6596 = S_6583.fn__.get();
        t_6597 = S_6583.d[5].get();
        k_6586 = 0;;
        'l1: while (k_6586 < 3) {
            x_6587 = x0_6585;;
            'l2: while (x_6587 < 128) {
                'c2: {
                    b_6589 = ((vg(&([29.0, 22.0, 15.0]), k_6586) + (4.0 * m::sin(((((x_6587 as f64) * 0.055) + (t_6597 * 0.23)) + ((k_6586 as f64) * 2.1))))) + (2.0 * m::sin(((((x_6587 as f64) * 0.13) - (t_6597 * 0.31)) + (k_6586 as f64)))));;
                    n_6593 = T_6596.get((i32i(i32i(((k_6586 * 17) + 5)) << (8 & 31)) + (i32i((((x_6587 * 3) + (i32f((t_6597 * 5.0)) | i32i(0))) + (k_6586 * 60))) & i32i(255))));;
                    h_6590 = (9.0 + (13.0 * n_6593));;
                    a_6591 = ((al_6584 * (0.25 + (0.95 * n_6593))) * m::min(1.0, (((x_6587 - x0_6585) as f64) / 14.0)));;
                    if (a_6591 < 0.03) {
                        break 'c2;
                    }
                    y_6588 = 0.max(i64f(m::ceil((b_6589 - h_6590))));;
                    'l3: while ((y_6588 as f64) <= (b_6589 + 1.0)) {
                        u_6592 = ((b_6589 - (y_6588 as f64)) / h_6590);;
                        n_2_9603 = ((if (u_6592 < 0.0) { 0.5 } else { ((1.0 - u_6592) * (1.0 - (u_6592 * 0.4))) }) * a_6591);;
                        i_6595 = (((y_6588 * 128) + x_6587) * 3);;
                        r_6598 = (70.0 + (150.0 * u_6592));;
                        g_6599 = (255.0 - (170.0 * u_6592));;
                        l_6600 = (170.0 + (50.0 * u_6592));;
                        { let t0 = i_6595; let t1 = F_6594.geti(t0); let t2 = ((t1 as f64) + (((r_6598 - (F_6594.geti(i_6595) as f64)) * n_2_9603) * 0.7)); F_6594.set(t0, t2);  };
                        { let t3 = (i_6595 + 1); let t4 = F_6594.geti(t3); let t5 = ((t4 as f64) + (((g_6599 - (F_6594.geti((i_6595 + 1)) as f64)) * n_2_9603) * 0.7)); F_6594.set(t3, t5);  };
                        { let t6 = (i_6595 + 2); let t7 = F_6594.geti(t6); let t8 = ((t7 as f64) + (((l_6600 - (F_6594.geti((i_6595 + 2)) as f64)) * n_2_9603) * 0.7)); F_6594.set(t6, t8);  };
                        y_6588 = y_6588 + 1;
                    }
                }
                x_6587 = x_6587 + 1;
            }
            k_6586 = k_6586 + 1;
        }
    }

    fn f_wallPx_947(&self, T_6566: &Ta<f32>, S1_6567: &Ta<f32>, N_6568: &Ta<f32>, c_6569: &Arr<Arr<f64>>, up_6570: f64, off_6571: i64, gl_6572: f64, ga_6573: f64) {
        let mut x_6574: i64 = 0;
        let mut y_6575: i64 = 0;
        let mut e_6576: f64 = f64::NAN;
        let mut j_6577: i64 = 0;
        let mut q_6578: i64 = 0;
        let mut F_6579: Ta<u8> = <Ta<u8>>::u();
        let mut i_6580: i64 = 0;
        let mut t_6581: i64 = 0;
        let mut a_6582: f64 = f64::NAN;
        let mut q_2_9592: f64 = f64::NAN;
        let mut q_3_9593: Arr<f64> = <Arr<f64>>::u();
        F_6579 = self.g_fb_5.clone();
        x_6574 = 0;;
        'l1: while (x_6574 < 128) {
            q_6578 = (x_6574 - off_6571);;
            e_6576 = (((((35.0 - (27.0 * self.f_smooth01_150_1(x_6574, 26, 122))) + ((T_6566.get((i32i(i32i(23) << (8 & 31)) + (i32i(q_6578) & i32i(255)))) - 0.5) * 9.0)) + (2.4 * self.f_hsh_84_0((i32i((i32i(q_6578) >> (3 & 31))) & i32i(63))))) + (1.5 * self.f_hsh_84_0((i32i((i32i(q_6578) >> (1 & 31))) & i32i(127))))) - (50.0 * (1.0 - self.f_smooth01_150_0(((up_6570 * 1.7) - ((x_6574 as f64) * 0.0055)), 0, 1))));;
            if (e_6576 > 40.0) {
                e_6576 = 40.0;;
            }
            y_6575 = 0;;
            'l2: while ((y_6575 as f64) < e_6576) {
                a_6582 = (if ((e_6576 - (y_6575 as f64)) < 1.0) { (e_6576 - (y_6575 as f64)) } else { 1.0 });;
                j_6577 = (i32i(i32i((i32i((y_6575 * 2)) & i32i(63))) << (8 & 31)) + (i32i((q_6578 + (y_6575 * 3))) & i32i(255)));;
                q_2_9592 = (((S1_6567.get(j_6577) * 0.75) + (N_6568.get((((i32i(((y_6575 * 3) + 9)) & i32i(63)) * 256) + (i32i((q_6578 + (y_6575 * 2))) & i32i(255)))) * 0.25)) + (((e_6576 - (y_6575 as f64)) - 14.0) * 0.004));;
                t_6581 = (if ((e_6576 - (y_6575 as f64)) < 1.7) { 4 } else { (if ((e_6576 - (y_6575 as f64)) < 4.5) { 3 } else { (if (q_2_9592 < 0.38) { 0 } else { (if (q_2_9592 < 0.52) { 1 } else { 2 }) }) }) });;
                q_3_9593 = c_6569.get(t_6581);;
                i_6580 = (((y_6575 * 128) + x_6574) * 3);;
                { let t0 = i_6580; let t1 = F_6579.geti(t0); let t2 = ((t1 as f64) + ((q_3_9593.get(0) - (F_6579.geti(i_6580) as f64)) * a_6582)); F_6579.set(t0, t2);  };
                { let t3 = (i_6580 + 1); let t4 = F_6579.geti(t3); let t5 = ((t4 as f64) + ((q_3_9593.get(1) - (F_6579.geti((i_6580 + 1)) as f64)) * a_6582)); F_6579.set(t3, t5);  };
                { let t6 = (i_6580 + 2); let t7 = F_6579.geti(t6); let t8 = ((t7 as f64) + ((q_3_9593.get(2) - (F_6579.geti((i_6580 + 2)) as f64)) * a_6582)); F_6579.set(t6, t8);  };
                q_6578 = (x_6574 - off_6571);;
                y_6575 = y_6575 + 1;
            }
            x_6574 = x_6574 + 1;
        }
    }

    fn f_clouds_977(&self, S_6937: &R<S6>, sc_6938: f64, dt_6939: f64, first_6940: bool) {
        let mut i_6941: i64 = 0;
        let mut on_6942: bool = false;
        let mut i_3_9765: i64 = 0;
        on_6942 = (sc_6938 == 1.0);
        S_6937.d[8].set(0.0);;
        if (first_6940 && !on_6942) {
            i_6941 = 0;;
            'l1: while (i_6941 < 3) {
                S_6937.cx_.r().set(i_6941, (-60.5));;
                i_6941 = i_6941 + 1;
            }
        }
        i_3_9765 = 0;;
        'l2: while (i_3_9765 < 3) {
            if (!on_6942 && (S_6937.cx_.r().get(i_3_9765) <= -45.0)) {
                S_6937.cx_.r().set(i_3_9765, (((-46) - (i_3_9765 * 24)) as f64));;
            } else {
                { let t0 = S_6937.cx_.get(); let t1 = i_3_9765; let t2 = t0.get(t1); let t3 = (t2 + (dt_6939 * (vg(&self.g_CSP_6184, i_3_9765) + ((if on_6942 { (if ((S_6937.cx_.r().get(i_3_9765) < vg(&([8.0, 60.0, 40.0]), i_3_9765)) && (S_6937.v_.r().get(1) < 0.98)) { 9 } else { 0 }) } else { 13 }) as f64)))); t0.set(t1, t3);  };
                if (S_6937.cx_.r().get(i_3_9765) > 128.0) {
                    S_6937.cx_.r().set(i_3_9765, (if on_6942 { (-44.5) } else { ((-60.5) - ((i_3_9765 * 20) as f64)) }));;
                }
            }
            if (S_6937.cx_.r().get(i_3_9765) > -44.0) {
                {  let t4 = S_6937.d[8].get(); let n_ = t4 + 1.0; S_6937.d[8].set(n_);  };
            }
            i_3_9765 = i_3_9765 + 1;
        }
    }

    fn f_cloudPx_949(&self, q_6601: &R<S17>, x0_6602: f64, y0_6603: f64, c_6604: &Arr<Arr<f64>>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6605: i64 = 0;
        let mut y_6606: i64 = 0;
        let mut m_6607: i64 = 0;
        let mut i_6608: f64 = f64::NAN;
        let mut X_6609: i64 = 0;
        let mut x0_2_9613: i64 = 0;
        let mut m_2_9615: Arr<f64> = <Arr<f64>>::u();
        x0_2_9613 = i64f(m::round(x0_6602));;
        y_6606 = 0;;
        'l1: while ((y_6606 as f64) < q_6601.h_.get()) {
            x_6605 = 0;;
            'l2: while ((x_6605 as f64) < q_6601.w_.get()) {
                'c2: {
                    m_6607 = q_6601.m_.r().getif((((y_6606 as f64) * q_6601.w_.get()) + (x_6605 as f64)));;
                    X_6609 = (x0_2_9613 + x_6605);;
                    if ((!(m_6607 != 0) || (X_6609 < 0)) || (X_6609 >= 128)) {
                        break 'c2;
                    }
                    i_6608 = ((((y0_6603 + (y_6606 as f64)) * 128.0) + (X_6609 as f64)) * 3.0);;
                    m_2_9615 = c_6604.get(m_6607);;
                    l_g_fb_5.setf(i_6608, m_2_9615.get(0));;
                    l_g_fb_5.setf((i_6608 + 1.0), m_2_9615.get(1));;
                    l_g_fb_5.setf((i_6608 + 2.0), m_2_9615.get(2));;
                }
                x_6605 = x_6605 + 1;
            }
            y_6606 = y_6606 + 1;
        }
    }

    fn f_ridgePx_950(&self, S_6610: &R<S6>, c_6611: &Arr<Arr<f64>>) {
        let mut i_6612: i64 = 0;
        let mut m_6613: i64 = 0;
        let mut q_6614: Arr<f64> = <Arr<f64>>::u();
        let mut F_6615: Ta<u8> = <Ta<u8>>::u();
        F_6615 = self.g_fb_5.clone();
        i_6612 = (31 * 128);;
        'l1: while (i_6612 < ((45 + 1) * 128)) {
            'c1: {
                m_6613 = S_6610.rd_.r().geti(i_6612);;
                if !(m_6613 != 0) {
                    break 'c1;
                }
                q_6614 = c_6611.get(m_6613);;
                F_6615.set((i_6612 * 3), q_6614.get(0));;
                F_6615.set(((i_6612 * 3) + 1), q_6614.get(1));;
                F_6615.set(((i_6612 * 3) + 2), q_6614.get(2));;
            }
            i_6612 = i_6612 + 1;
        }
    }

    fn f_plume_957(&self, S_6732: &R<S6>, x0_6733: i64, y0_6734: i64, h_6735: f64, w0_6736: f64, w1_6737: f64, lean_6738: f64, a_6739: f64, c1_6740: &Arr<f64>, c2_6741: &Arr<f64>, seed_6742: i64, spd_6743: i64) {
        let mut j_6744: i64 = 0;
        let mut u_6745: f64 = f64::NAN;
        let mut w_6746: f64 = f64::NAN;
        let mut cx_6747: f64 = f64::NAN;
        let mut x_6748: i64 = 0;
        let mut s_6749: f64 = f64::NAN;
        let mut n_6750: i64 = 0;
        let mut d_6751: f64 = f64::NAN;
        let mut T_6752: Ta<f32> = <Ta<f32>>::u();
        let mut o_6753: i64 = 0;
        let mut y_6754: i64 = 0;
        let mut xa_6755: i64 = 0;
        let mut xb_6756: i64 = 0;
        T_6752 = S_6732.fn__.get();
        o_6753 = (i32f((S_6732.d[5].get() * (spd_6743 as f64))) | i32i(0));
        if ((h_6735 < 1.0) || (a_6739 < 0.02)) {
            return;
        }
        j_6744 = 0;;
        'l1: while ((j_6744 as f64) < h_6735) {
            y_6754 = (y0_6734 - j_6744);;
            if (y_6754 < 0) {
                return;
            }
            u_6745 = ((j_6744 as f64) / h_6735);;
            w_6746 = (w0_6736 + ((w1_6737 - w0_6736) * m::pow(u_6745, 0.7)));;
            cx_6747 = ((x0_6733 as f64) + (lean_6738 * m::pow(u_6745, 1.6)));;
            xa_6755 = i64f(m::ceil((cx_6747 - w_6746)));;
            xb_6756 = i64f(m::floor((cx_6747 + w_6746)));;
            n_6750 = i32i(i32i((i32i(((y_6754 * 3) + o_6753)) & i32i(63))) << (8 & 31));;
            x_6748 = xa_6755;;
            'l2: while (x_6748 <= xb_6756) {
                'c2: {
                    s_6749 = (((x_6748 as f64) - cx_6747) / w_6746);;
                    d_6751 = ((((1.0 - (s_6749 * s_6749)) * 1.2) - ((u_6745 * u_6745) * 0.9)) + ((T_6752.get((n_6750 + (i32i(((x_6748 * 6) + seed_6742)) & i32i(255)))) - 0.5) * 1.5));;
                    if (d_6751 <= 0.12) {
                        break 'c2;
                    }
                    self.f_bl_912_1(x_6748, y_6754, &(if (s_6749 < (0.15 - ((d_6751 - 0.6) * 0.3))) { c1_6740.clone() } else { c2_6741.clone() }), (m::min(1.0, (d_6751 * 1.7)) * a_6739));
                }
                x_6748 = x_6748 + 1;
            }
            j_6744 = j_6744 + 1;
        }
    }

    fn f_bl_912_4(&self, x_6253: f64, y_6254: i64, c_6255: &Arr<f64>, a_6256: f64) {
        let mut a_6256 = a_6256;
        let mut i_6257: i64 = 0;
        let mut F_6258: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_9450: i64 = 0;
        let mut y_2_9451: i64 = 0;
        x_2_9450 = i64f(m::floor(x_6253));;
        y_2_9451 = y_6254;;
        if ((((x_2_9450 < 0) || (y_2_9451 < 0)) || (x_2_9450 >= 128)) || (y_2_9451 >= 64)) {
            return;
        }
        if (a_6256 > 1.0) {
            a_6256 = 1.0;;
        }
        i_6257 = (((y_2_9451 * 128) + x_2_9450) * 3);
        F_6258 = self.g_fb_5.clone();
        { let t0 = i_6257; let t1 = F_6258.geti(t0); let t2 = ((t1 as f64) + ((c_6255.get(0) - (F_6258.geti(i_6257) as f64)) * a_6256)); F_6258.set(t0, t2);  };
        { let t3 = (i_6257 + 1); let t4 = F_6258.geti(t3); let t5 = ((t4 as f64) + ((c_6255.get(1) - (F_6258.geti((i_6257 + 1)) as f64)) * a_6256)); F_6258.set(t3, t5);  };
        { let t6 = (i_6257 + 2); let t7 = F_6258.geti(t6); let t8 = ((t7 as f64) + ((c_6255.get(2) - (F_6258.geti((i_6257 + 2)) as f64)) * a_6256)); F_6258.set(t6, t8);  };
    }

    fn f_geyser_958(&self, S_6757: &R<S6>, pw_6758: f64, age_6759: f64, wind_6760: f64, a_6761: f64, c1_6762: &Arr<f64>, c2_6763: &Arr<f64>) {
        let mut x_6764: i64 = 0;
        let mut y_6765: i64 = 0;
        let mut u_6766: f64 = f64::NAN;
        let mut h_6767: f64 = f64::NAN;
        let mut T_6768: Ta<f32> = <Ta<f32>>::u();
        let mut cx_6769: f64 = f64::NAN;
        let mut s_6770: f64 = f64::NAN;
        let mut w_6771: f64 = f64::NAN;
        let mut n_6772: f64 = f64::NAN;
        let mut d_6773: f64 = f64::NAN;
        let mut f_6774: f64 = f64::NAN;
        let mut o_6775: i64 = 0;
        let mut o2_6776: i64 = 0;
        let mut y0_6777: i64 = 0;
        let mut k_6778: f64 = f64::NAN;
        let mut cut_6779: f64 = f64::NAN;
        let mut die_6780: f64 = f64::NAN;
        let mut w_3_9700: f64 = f64::NAN;
        let mut x_3_9702: i64 = 0;
        let mut s_3_9704: f64 = f64::NAN;
        let mut n_3_9706: f64 = f64::NAN;
        let mut n_4_9707: f64 = f64::NAN;
        let mut d_3_9709: f64 = f64::NAN;
        h_6767 = (41.0 * pw_6758);
        T_6768 = S_6757.fn__.get();
        f_6774 = m::max(0.0, (1.0 - ((age_6759 - 0.9) * 0.55)));
        o_6775 = (i32f((S_6757.d[5].get() * 80.0)) | i32i(0));
        o2_6776 = (i32f((S_6757.d[5].get() * 34.0)) | i32i(0));
        y0_6777 = 1.max(i64f(m::ceil((48.0 - h_6767))));
        cut_6779 = ((age_6759 - 5.0) * 0.75);
        die_6780 = self.f_clamp_2_0(((age_6759 - 5.6) / 3.2), 0, 1);
        if ((pw_6758 < 0.03) || (die_6780 >= 1.0)) {
            return;
        }
        y_6765 = y0_6777;;
        'l1: while (y_6765 <= 48) {
            'c1: {
                u_6766 = (((48 - y_6765) as f64) / h_6767);;
                cx_6769 = (69.0 + (((wind_6760 * 24.0) * m::pow(u_6766, 1.7)) * pw_6758));;
                k_6778 = (if (u_6766 > f_6774) { m::min(1.0, ((u_6766 - f_6774) * 5.0)) } else { 0.0 });;
                if (u_6766 > (1.02 - (die_6780 * 0.5))) {
                    k_6778 = (k_6778 * m::max(0.0, (1.0 - (die_6780 * 1.5))));;
                }
                if (k_6778 > 0.0) {
                    w_6771 = ((((12.0 * m::pow(m::max(0.0, (1.0 - u_6766)), 0.62)) * (0.5 + (0.5 * m::min(1.0, (u_6766 * 2.0))))) + 1.5) * (0.6 + (0.4 * m::min(1.0, (age_6759 / 4.0)))));;
                    x_6764 = i64f(m::ceil((cx_6769 - w_6771)));;
                    'l2: while ((x_6764 as f64) <= (cx_6769 + w_6771)) {
                        s_6770 = (((x_6764 as f64) - cx_6769) / w_6771);;
                        n_6772 = T_6768.get((i32i(i32i((i32i((i32f(((y_6765 as f64) - ((o2_6776 as f64) * 0.8))) | i32i(0))) & i32i(63))) << (8 & 31)) + (i32i(((x_6764 * 23) + ((i32i(x_6764) >> (1 & 31)) * 40))) & i32i(255))));;
                        d_6773 = ((((((1.0 - m::abs(s_6770)) * 1.3) + ((n_6772 - 0.5) * 1.7)) - 0.05) - ((1.0 - u_6766) * 0.35)) - (die_6780 * 1.5));;
                        if (d_6773 > 0.0) {
                            self.f_bl_912_4(((x_6764 as f64) + ((((wind_6760 * 9.0) * (1.0 - u_6766)) * u_6766) * 2.0)), y_6765, &(if ((s_6770 + ((n_6772 - 0.5) * 0.5)) < 0.05) { c1_6762.clone() } else { c2_6763.clone() }), (((((if (d_6773 > 0.45) { 0.9 } else { 0.6 }) * a_6761) * m::min(1.0, (pw_6758 * 1.3))) * k_6778) * (0.4 + (0.6 * u_6766))));
                        }
                        x_6764 = x_6764 + 1;
                    }
                }
                if (u_6766 < cut_6779) {
                    break 'c1;
                }
                w_3_9700 = (((1.1 + (2.1 * m::min(1.0, (u_6766 * 1.5)))) * (if (u_6766 > 0.6) { (1.0 - ((u_6766 - 0.6) * 2.1)) } else { 1.0 })) + 0.4);;
                n_3_9706 = T_6768.get((i32i(i32i((i32i((i32f((((y_6765 as f64) * 1.6) + ((o_6775 as f64) * 0.6))) | i32i(0))) & i32i(63))) << (8 & 31)) + 77));;
                w_3_9700 = (w_3_9700 * (0.62 + (0.8 * n_3_9706)));;
                cx_6769 = (cx_6769 + (((n_3_9706 - 0.5) * 2.2) * u_6766));;
                if ((u_6766 - cut_6779) < 0.25) {
                    w_3_9700 = (w_3_9700 * ((u_6766 - cut_6779) * 4.0));;
                }
                x_3_9702 = i64f(m::floor(((cx_6769 - w_3_9700) - 1.0)));;
                'l3: while ((x_3_9702 as f64) <= ((cx_6769 + w_3_9700) + 1.0)) {
                    s_3_9704 = ((x_3_9702 as f64) - cx_6769);;
                    n_4_9707 = T_6768.get((i32i(i32i((i32i(((y_6765 * 2) + o_6775)) & i32i(63))) << (8 & 31)) + (i32i((x_3_9702 * 14)) & i32i(255))));;
                    d_3_9709 = (((w_3_9700 + 0.5) - m::abs(s_3_9704)) + ((n_4_9707 - 0.5) * (1.6 + (2.4 * u_6766))));;
                    if (d_3_9709 > 0.0) {
                        self.f_bl_912_1(x_3_9702, y_6765, &(if (s_3_9704 < (w_3_9700 * 0.35)) { c1_6762.clone() } else { self.f_mx_909(&c1_6762, &c2_6763, 0.6) }), (m::min(1.0, d_3_9709) * a_6761));
                    }
                    x_3_9702 = x_3_9702 + 1;
                }
            }
            y_6765 = y_6765 + 1;
        }
    }

    fn f_mistPx_951(&self, T_6616: &Ta<f32>, col_6617: &Arr<f64>, al_6618: &Ta<f32>, y0_6619: i64, y1_6620: i64, off_6621: i64) {
        let mut x_6622: i64 = 0;
        let mut y_6623: i64 = 0;
        let mut i_6624: i64 = 0;
        let mut a_6625: f64 = f64::NAN;
        let mut n_6626: f64 = f64::NAN;
        let mut F_6627: Ta<u8> = <Ta<u8>>::u();
        let mut c0_6628: f64 = f64::NAN;
        let mut c1_6629: f64 = f64::NAN;
        let mut c2_6630: f64 = f64::NAN;
        F_6627 = self.g_fb_5.clone();
        c0_6628 = col_6617.get(0);
        c1_6629 = col_6617.get(1);
        c2_6630 = col_6617.get(2);
        y_6623 = y0_6619;;
        'l1: while (y_6623 < y1_6620) {
            'c1: {
                if (al_6618.get(y_6623) < 0.01) {
                    break 'c1;
                }
                x_6622 = 0;;
                'l2: while (x_6622 < 128) {
                    n_6626 = T_6616.get((i32i(i32i((i32i((y_6623 * 2)) & i32i(63))) << (8 & 31)) + (i32i(((x_6622 + off_6621) + y_6623)) & i32i(255))));;
                    a_6625 = (al_6618.get(y_6623) * (if (n_6626 > 0.6) { 1.12 } else { (if (n_6626 > 0.4) { 0.9 } else { 0.62 }) }));;
                    if (a_6625 > 1.0) {
                        a_6625 = 1.0;;
                    }
                    i_6624 = (((y_6623 * 128) + x_6622) * 3);;
                    { let t0 = i_6624; let t1 = F_6627.geti(t0); let t2 = ((t1 as f64) + ((c0_6628 - (F_6627.geti(i_6624) as f64)) * a_6625)); F_6627.set(t0, t2);  };
                    { let t3 = (i_6624 + 1); let t4 = F_6627.geti(t3); let t5 = ((t4 as f64) + ((c1_6629 - (F_6627.geti((i_6624 + 1)) as f64)) * a_6625)); F_6627.set(t3, t5);  };
                    { let t6 = (i_6624 + 2); let t7 = F_6627.geti(t6); let t8 = ((t7 as f64) + ((c2_6630 - (F_6627.geti((i_6624 + 2)) as f64)) * a_6625)); F_6627.set(t6, t8);  };
                    x_6622 = x_6622 + 1;
                }
            }
            y_6623 = y_6623 + 1;
        }
    }

    fn f_dark2_986(&self, U_7073: f64, N_7074: f64) -> f64 {
        return (if ((U_7073 + N_7074) > 1.0) { 1.0 } else { (U_7073 + N_7074) });
    }

    fn f_put_911(&self, F_6248: &Ta<u8>, i_6249: i64, r_6250: f64, g_6251: f64, b_6252: f64) {
        F_6248.set(i_6249, (if (r_6250 > 255.0) { 255.0 } else { (if (r_6250 < 0.0) { 0.0 } else { r_6250 }) }));;
        F_6248.set((i_6249 + 1), (if (g_6251 > 255.0) { 255.0 } else { (if (g_6251 < 0.0) { 0.0 } else { g_6251 }) }));;
        F_6248.set((i_6249 + 2), (if (b_6252 > 255.0) { 255.0 } else { (if (b_6252 < 0.0) { 0.0 } else { b_6252 }) }));;
    }

    fn f_solidPx_955(&self, o_6697: &R<S16>, P_6698: &Arr<Arr<Arr<f64>>>, D_6699: f64, U_6700: f64, N_6701: f64, sn_6702: f64, fg_6703: f64, fc_6704: &Arr<f64>, fo_6705: f64, cg_6706: f64) {
        let mut i_6707: i64 = 0;
        let mut n_6708: f64 = f64::NAN;
        let mut F_6709: Ta<u8> = <Ta<u8>>::u();
        let mut v_6710: f64 = f64::NAN;
        let mut t_6711: i64 = 0;
        let mut q_6712: Arr<f64> = <Arr<f64>>::u();
        let mut j_6713: i64 = 0;
        let mut r_6714: f64 = f64::NAN;
        let mut g_6715: f64 = f64::NAN;
        let mut b_6716: f64 = f64::NAN;
        let mut k_6717: i64 = 0;
        let mut sd_6718: f64 = f64::NAN;
        let mut a_6719: f64 = f64::NAN;
        let mut x_6720: i64 = 0;
        let mut q_2_9672: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9673: Arr<f64> = <Arr<f64>>::u();
        n_6708 = o_6697.n_.get();
        F_6709 = self.g_fb_5.clone();
        sd_6718 = (sn_6702 * 7.0);
        i_6707 = 0;;
        'l1: while ((i_6707 as f64) < n_6708) {
            v_6710 = ((((o_6697.d_.r().get(i_6707) * D_6699) + (o_6697.u_.r().get(i_6707) * U_6700)) + (o_6697.m_.r().get(i_6707) * N_6701)) + fo_6705);;
            k_6717 = o_6697.k_.r().geti(i_6707);;
            t_6711 = (if (v_6710 > 0.8) { 4 } else { (if (v_6710 > 0.6) { 3 } else { (if (v_6710 > 0.4) { 2 } else { (if (v_6710 > 0.22) { 1 } else { 0 }) }) }) });;
            if ((o_6697.g_.r().geti(i_6707) == 1) && (t_6711 > 0)) {
                t_6711 = t_6711 - 1;
            } else {
                if ((o_6697.g_.r().geti(i_6707) == 2) && (t_6711 < 4)) {
                    t_6711 = t_6711 + 1;
                }
            }
            q_6712 = P_6698.at(k_6717).get(t_6711);;
            r_6714 = q_6712.get(0);;
            g_6715 = q_6712.get(1);;
            b_6716 = q_6712.get(2);;
            j_6713 = o_6697.i_.r().geti(i_6707);;
            if ((k_6717 != 0) && (cg_6706 > 0.02)) {
                a_6719 = ((cg_6706 * (0.55 + (0.2 * m::sin((((j_6713 as f64) * 0.0021) + fo_6705))))) * (if (t_6711 > 0) { 1.0 } else { 0.7 }));;
                q_2_9672 = P_6698.at(k_6717).get(5);;
                r_6714 = (r_6714 + ((q_2_9672.get(0) - r_6714) * a_6719));;
                g_6715 = (g_6715 + ((q_2_9672.get(1) - g_6715) * a_6719));;
                b_6716 = (b_6716 + ((q_2_9672.get(2) - b_6716) * a_6719));;
            }
            if (sd_6718 > 0.2) {
                x_6720 = (i32i(j_6713) & i32i(127));;
                if ((o_6697.t_.r().geti(i_6707) as f64) < ((sd_6718 * ((0.5 + (0.22 * m::sin(((x_6720 as f64) * 0.6)))) + (0.12 * m::sin(((x_6720 as f64) * 1.7))))) * (if (k_6717 != 0) { 0.4 } else { 1.0 }))) {
                    q_3_9673 = (if (t_6711 > 1) { P_6698.at(3).get(0) } else { P_6698.at(4).get(0) });;
                    r_6714 = q_3_9673.get(0);;
                    g_6715 = q_3_9673.get(1);;
                    b_6716 = q_3_9673.get(2);;
                }
            }
            if (fg_6703 > 0.01) {
                r_6714 = (r_6714 + ((fc_6704.get(0) - r_6714) * fg_6703));;
                g_6715 = (g_6715 + ((fc_6704.get(1) - g_6715) * fg_6703));;
                b_6716 = (b_6716 + ((fc_6704.get(2) - b_6716) * fg_6703));;
            }
            self.f_put_911(&F_6709, (j_6713 * 3), r_6714, g_6715, b_6716);
            i_6707 = i_6707 + 1;
        }
    }

    fn f_solidPx2_985(&self, S_7049: &R<S6>, o_7050: &R<S16>, gl_7051: &Arr<f64>, gd_7052: &Arr<f64>, cl_7053: &Arr<f64>, D_7054: f64, U_7055: f64, N_7056: f64, snow_7057: f64, fg_7058: f64, fc_7059: &Arr<f64>, fl_7060: f64, sto_7061: f64, sun_7062: f64) {
        let mut ic_7063: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut c1_7064: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut c2_7065: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut P_7066: Arr<Arr<Arr<f64>>> = <Arr<Arr<Arr<f64>>>>::u();
        let mut i_7067: i64 = 0;
        let mut m_7068: f64 = f64::NAN;
        let mut a_7069: f64 = f64::NAN;
        let mut q_7070: Arr<f64> = <Arr<f64>>::u();
        let mut sh_7071: Arr<f64> = <Arr<f64>>::u();
        let mut wm_7072: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9839: i64 = 0;
        let mut q_2_9841: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_9843: Arr<f64> = <Arr<f64>>::u();
        let mut q_5_9844: Arr<f64> = <Arr<f64>>::u();
        ic_7063 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![118.0, 150.0, 204.0]), Arr::<f64>::of(vec![156.0, 190.0, 228.0]), Arr::<f64>::of(vec![192.0, 220.0, 240.0]), Arr::<f64>::of(vec![222.0, 240.0, 250.0]), Arr::<f64>::of(vec![250.0, 255.0, 255.0])]);
        c1_7064 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![36.0, 104.0, 150.0]), Arr::<f64>::of(vec![48.0, 142.0, 178.0]), Arr::<f64>::of(vec![84.0, 188.0, 206.0]), Arr::<f64>::of(vec![140.0, 226.0, 228.0]), Arr::<f64>::of(vec![214.0, 255.0, 248.0]), Arr::<f64>::of(vec![120.0, 255.0, 232.0])]);
        c2_7065 = Arr::<Arr<f64>>::of(vec![Arr::<f64>::of(vec![84.0, 64.0, 160.0]), Arr::<f64>::of(vec![116.0, 88.0, 196.0]), Arr::<f64>::of(vec![152.0, 124.0, 224.0]), Arr::<f64>::of(vec![192.0, 170.0, 246.0]), Arr::<f64>::of(vec![236.0, 222.0, 255.0]), Arr::<f64>::of(vec![196.0, 150.0, 255.0])]);
        P_7066 = Arr::<Arr<Arr<f64>>>::of(vec![Arr::<Arr<f64>>::of(vec![]), Arr::<Arr<f64>>::of(vec![]), Arr::<Arr<f64>>::of(vec![]), Arr::<Arr<f64>>::of(vec![]), Arr::<Arr<f64>>::of(vec![])]);
        m_7068 = ((D_7054 + (0.6 * U_7055)) + (0.62 * N_7056));
        sh_7071 = self.f_mx_909(&gd_7052, &Arr::<f64>::of(vec![44.0, 40.0, 100.0]), (0.4 * self.f_dark2_986(U_7055, N_7056)));
        wm_7072 = self.f_mx_909(&cl_7053, &Arr::<f64>::of(vec![255.0, 196.0, 120.0]), 0.55);
        i_7067 = 0;;
        'l1: while (i_7067 < 5) {
            a_7069 = ((i_7067 as f64) / 4.0);;
            q_7070 = self.f_mx_909(&ic_7063.get(i_7067), &self.f_mx_909(&gd_7052, &gl_7051, a_7069), (((0.42 * D_7054) + (0.4 * U_7055)) + (0.42 * N_7056)));;
            q_2_9841 = self.f_mx_909(&sh_7071, &q_7070, (m_7068 * (0.8 + (0.2 * D_7054))));;
            if (U_7055 > 0.02) {
                q_2_9841 = self.f_mx_909(&q_2_9841, &(if (i_7067 > 2) { wm_7072.clone() } else { sh_7071.clone() }), (U_7055 * (if (i_7067 > 2) { (vg(&([0.0, 0.0, 0.0, 0.62, 0.85]), i_7067) * m::max(0.35, sun_7062)) } else { 0.16 })));;
            }
            if ((N_7056 > 0.02) && (i_7067 > 2)) {
                q_2_9841 = self.f_mx_909(&q_2_9841, &Arr::<f64>::of(vec![214.0, 226.0, 255.0]), ((N_7056 * ((i_7067 - 2) as f64)) * 0.26));;
            }
            let _ = P_7066.at(0).push(q_2_9841.clone());
            i_7067 = i_7067 + 1;
        }
        i_2_9839 = 0;;
        'l2: while (i_2_9839 < 6) {
            q_4_9843 = self.f_mx_909(&sh_7071, &c1_7064.get(i_2_9839), (m_7068 * 0.92));;
            if (((U_7055 > 0.02) && (i_2_9839 > 2)) && (i_2_9839 < 5)) {
                q_4_9843 = self.f_mx_909(&q_4_9843, &wm_7072, (U_7055 * 0.5));;
            }
            let _ = P_7066.at(1).push(q_4_9843.clone());
            q_5_9844 = self.f_mx_909(&sh_7071, &c2_7065.get(i_2_9839), (m_7068 * 0.92));;
            if (((U_7055 > 0.02) && (i_2_9839 > 2)) && (i_2_9839 < 5)) {
                q_5_9844 = self.f_mx_909(&q_5_9844, &wm_7072, (U_7055 * 0.5));;
            }
            let _ = P_7066.at(2).push(q_5_9844.clone());
            i_2_9839 = i_2_9839 + 1;
        }
        P_7066.at(1).set(5, c1_7064.get(5));;
        P_7066.at(2).set(5, c2_7065.get(5));;
        { let t0 = P_7066.get(3); let t1 = self.f_mx_909(&gl_7051, &self.g_WHITE_6156, (((0.66 * D_7054) + (0.5 * U_7055)) + (0.42 * N_7056))); t0.set(0, t1); };
        { let t2 = P_7066.get(4); let t3 = self.f_mx_909(&P_7066.at(3).get(0), &gd_7052, 0.3); t2.set(0, t3); };
        self.f_solidPx_955(&o_7050, &P_7066, D_7054, U_7055, N_7056, snow_7057, fg_7058, &fc_7059, ((fl_7060 * 0.3) + 1e-9), ((((0.42 * N_7056) + (0.2 * U_7055)) + (0.4 * sto_7061)) + (0.35 * fl_7060)));
    }

    fn f_band_953(&self, S_6662: &R<S6>, x_6663: i64, y_6664: i64) -> f64 {
        let mut u_6665: f64 = f64::NAN;
        let mut d_6666: f64 = f64::NAN;
        u_6665 = (((((x_6663 as f64) + (((y_6664 - 45) as f64) * 1.5)) - (S_6662.d[5].get() * 5.5)) + ((S_6662.g1_.r().get((i32i(i32i((i32i((y_6664 * 2)) & i32i(63))) << (8 & 31)) + (i32i((x_6663 + 90)) & i32i(255)))) - 0.5) * 5.0)) % 104.0);
        if (u_6665 < 0.0) {
            u_6665 = (u_6665 + 104.0);;
        }
        if (u_6665 < 34.0) {
            d_6666 = (m::min(u_6665, (34.0 - u_6665)) / 3.0);;
        } else {
            if (u_6665 < 42.0) {
                d_6666 = 0.0;;
            } else {
                if (u_6665 < 62.0) {
                    d_6666 = (m::min((u_6665 - 42.0), (62.0 - u_6665)) / 3.0);;
                } else {
                    d_6666 = 0.0;;
                }
            }
        }
        return (if (d_6666 > 1.0) { 1.0 } else { d_6666 });
    }

    fn f_plainRow_952(&self, S_6631: &R<S6>, c_6632: &R<S11>, y_6633: i64) {
        let mut x_6634: i64 = 0;
        let mut i_6635: i64 = 0;
        let mut p_6636: i64 = 0;
        let mut q_6637: Arr<f64> = <Arr<f64>>::u();
        let mut F_6638: Ta<u8> = <Ta<u8>>::u();
        let mut PT_6639: Ta<u8> = <Ta<u8>>::u();
        let mut CR_6640: Ta<u8> = <Ta<u8>>::u();
        let mut SO_6641: Ta<f32> = <Ta<f32>>::u();
        let mut HT_6642: Ta<f64> = <Ta<f64>>::u();
        let mut sn_6643: f64 = f64::NAN;
        let mut sl_6644: f64 = f64::NAN;
        let mut hc_6645: f64 = f64::NAN;
        let mut bd_6646: f64 = f64::NAN;
        let mut ro_6647: f64 = f64::NAN;
        let mut G_6648: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut r_6649: f64 = f64::NAN;
        let mut g_6650: f64 = f64::NAN;
        let mut b_6651: f64 = f64::NAN;
        let mut a_6652: i64 = 0;
        let mut l_6653: f64 = f64::NAN;
        let mut h_6654: f64 = f64::NAN;
        let mut k_6655: f64 = f64::NAN;
        let mut f_6656: Arr<f64> = <Arr<f64>>::u();
        let mut run_6657: f64 = f64::NAN;
        let mut cg_6658: f64 = f64::NAN;
        let mut lp_6659: f64 = f64::NAN;
        let mut sx_6660: f64 = f64::NAN;
        let mut w_6661: f64 = f64::NAN;
        let mut k_2_9625: f64 = f64::NAN;
        let mut q_2_9628: Arr<f64> = <Arr<f64>>::u();
        let mut q_3_9629: Arr<f64> = <Arr<f64>>::u();
        let mut q_4_9630: f64 = f64::NAN;
        let mut q_5_9631: Arr<f64> = <Arr<f64>>::u();
        let mut q_6_9632: Arr<f64> = <Arr<f64>>::u();
        let mut q_7_9633: f64 = f64::NAN;
        let mut q_8_9634: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9639: f64 = f64::NAN;
        let mut a_3_9640: f64 = f64::NAN;
        let mut a_4_9641: f64 = f64::NAN;
        let mut a_5_9642: f64 = f64::NAN;
        let mut a_6_9643: f64 = f64::NAN;
        let mut a_7_9644: f64 = f64::NAN;
        let mut a_8_9645: f64 = f64::NAN;
        let mut a_9_9646: f64 = f64::NAN;
        let mut a_10_9647: f64 = f64::NAN;
        F_6638 = self.g_fb_5.clone();
        PT_6639 = S_6631.pt_.get();
        CR_6640 = S_6631.cr_.get();
        SO_6641 = S_6631.so_.get();
        HT_6642 = S_6631.ht_.get();
        sn_6643 = c_6632.snow_.get();
        sl_6644 = c_6632.slu_.get();
        hc_6645 = c_6632.hail_.get();
        bd_6646 = c_6632.band_.get();
        ro_6647 = c_6632.roll_.get();
        G_6648 = c_6632.g_.get();
        l_6653 = S_6631.rl_.r().get(y_6633);
        h_6654 = S_6631.rr_.r().get(y_6633);
        k_6655 = self.f_clamp_2_0((((y_6633 - 45) as f64) / 15.0), 0, 1);
        f_6656 = c_6632.far_.get();
        run_6657 = c_6632.run_.get();
        cg_6658 = c_6632.cg_.get();
        lp_6659 = c_6632.path_.get();
        sx_6660 = (25.0 + (((y_6633 - 41) as f64) * 0.35));;
        w_6661 = (3.0 + (((y_6633 - 45) as f64) * 0.75));;
        k_2_9625 = (((1.0 - k_6655) * (1.0 - k_6655)) * 0.55);;
        x_6634 = 0;;
        'l1: while (x_6634 < 128) {
            'c1: {
                if (((x_6634 as f64) > l_6653) && ((x_6634 as f64) < h_6654)) {
                    break 'c1;
                }
                p_6636 = ((y_6633 * 128) + x_6634);;
                i_6635 = (p_6636 * 3);;
                q_6637 = G_6648.get(PT_6639.geti(p_6636));;
                r_6649 = q_6637.get(0);;
                g_6650 = q_6637.get(1);;
                b_6651 = q_6637.get(2);;
                a_6652 = CR_6640.geti(p_6636);;
                if (a_6652 == 1) {
                    q_2_9628 = c_6632.ck_.get();;
                    if (run_6657 > 0.02) {
                        a_2_9639 = S_6631.nz_.r().get((i32i(i32i((i32i((y_6633 * 3)) & i32i(63))) << (8 & 31)) + (i32f((((x_6634 * 2) as f64) - ro_6647)) & i32i(255))));;
                        a_3_9640 = (run_6657 * (if (a_2_9639 > 0.6) { 1.0 } else { 0.72 }));;
                        r_6649 = (q_2_9628.get(0) + ((c_6632.rn_.r().get(0) - q_2_9628.get(0)) * a_3_9640));;
                        g_6650 = (q_2_9628.get(1) + ((c_6632.rn_.r().get(1) - q_2_9628.get(1)) * a_3_9640));;
                        b_6651 = (q_2_9628.get(2) + ((c_6632.rn_.r().get(2) - q_2_9628.get(2)) * a_3_9640));;
                    } else {
                        r_6649 = q_2_9628.get(0);;
                        g_6650 = q_2_9628.get(1);;
                        b_6651 = q_2_9628.get(2);;
                    }
                    if (cg_6658 > 0.01) {
                        a_4_9641 = (cg_6658 * (0.7 + (0.3 * m::sin((((x_6634 as f64) * 0.13) - (S_6631.d[5].get() * 0.9))))));;
                        r_6649 = (r_6649 + ((96.0 - r_6649) * a_4_9641));;
                        g_6650 = (g_6650 + ((236.0 - g_6650) * a_4_9641));;
                        b_6651 = (b_6651 + ((232.0 - b_6651) * a_4_9641));;
                    }
                } else {
                    if (a_6652 == 2) {
                        q_3_9629 = c_6632.lip_.get();;
                        r_6649 = q_3_9629.get(0);;
                        g_6650 = q_3_9629.get(1);;
                        b_6651 = q_3_9629.get(2);;
                    }
                }
                r_6649 = (r_6649 + ((f_6656.get(0) - r_6649) * k_2_9625));;
                g_6650 = (g_6650 + ((f_6656.get(1) - g_6650) * k_2_9625));;
                b_6651 = (b_6651 + ((f_6656.get(2) - b_6651) * k_2_9625));;
                a_5_9642 = SO_6641.get(p_6636);;
                if ((sl_6644 > 0.02) && ({ let a_ = ((S_6631.dn_.r().get(p_6636) + 1.6) * 0.31); q_4_9630 = a_; a_ } < (sl_6644 * 0.45))) {
                    q_5_9631 = (if (q_4_9630 < (sl_6644 * 0.36)) { c_6632.s1_.get() } else { c_6632.s2_.get() });;
                    r_6649 = q_5_9631.get(0);;
                    g_6650 = q_5_9631.get(1);;
                    b_6651 = q_5_9631.get(2);;
                }
                if ((hc_6645 > 0.02) && ((S_6631.hp_.r().get(p_6636) < (hc_6645 * 0.52)) || (HT_6642.get((i32i(((x_6634 * 29) + (y_6633 * 131))) & i32i(1023))) < (hc_6645 * 0.07)))) {
                    q_6_9632 = (if (HT_6642.get((i32i(((x_6634 * 13) + (y_6633 * 77))) & i32i(1023))) > 0.3) { c_6632.wh_.get() } else { c_6632.hs_.get() });;
                    r_6649 = q_6_9632.get(0);;
                    g_6650 = q_6_9632.get(1);;
                    b_6651 = q_6_9632.get(2);;
                }
                if ((sn_6643 > 0.01) && (a_5_9642 < ((sn_6643 * 1.25) - 0.1))) {
                    q_7_9633 = S_6631.dn_.r().get(p_6636);;
                    q_8_9634 = (if (q_7_9633 > 0.75) { c_6632.w2_.get() } else { (if (q_7_9633 > 0.1) { c_6632.w3_.get() } else { c_6632.w1_.get() }) });;
                    r_6649 = q_8_9634.get(0);;
                    g_6650 = q_8_9634.get(1);;
                    b_6651 = q_8_9634.get(2);;
                }
                if (bd_6646 > 0.01) {
                    a_6_9643 = (1.0 - ((0.36 * bd_6646) * self.f_band_953(&S_6631, x_6634, y_6633)));;
                    r_6649 = (r_6649 * a_6_9643);;
                    g_6650 = (g_6650 * a_6_9643);;
                    b_6651 = (b_6651 * (1.0 - ((1.0 - a_6_9643) * 0.55)));;
                }
                if (lp_6659 > 0.01) {
                    a_7_9644 = (1.0 - (m::abs(((x_6634 as f64) - sx_6660)) / w_6661));;
                    if (a_7_9644 > 0.0) {
                        a_7_9644 = (a_7_9644 * lp_6659);;
                        r_6649 = (r_6649 + ((c_6632.sun_.r().get(0) - r_6649) * a_7_9644));;
                        g_6650 = (g_6650 + ((c_6632.sun_.r().get(1) - g_6650) * a_7_9644));;
                        b_6651 = (b_6651 + ((c_6632.sun_.r().get(2) - b_6651) * a_7_9644));;
                    }
                    a_8_9645 = ((((x_6634 - 34) as f64) - (((y_6633 - 46) as f64) * 0.9)) / 5.0);;
                    if ((x_6634 as f64) < sx_6660) {
                        a_8_9645 = ((((sx_6660 - 12.0) - (((y_6633 - 45) as f64) * 0.5)) - (x_6634 as f64)) / 5.0);;
                    }
                    if ((a_8_9645 > 0.0) && (y_6633 > 47)) {
                        a_9_9646 = (((m::min(1.0, a_8_9645) * lp_6659) * 0.3) * (if ((x_6634 as f64) < (62.0 + (((y_6633 - 46) as f64) * 1.4))) { 1.0 } else { 0.35 }));;
                        r_6649 = (r_6649 * (1.0 - a_9_9646));;
                        g_6650 = (g_6650 * (1.0 - a_9_9646));;
                        b_6651 = (b_6651 * (1.0 - (a_9_9646 * 0.7)));;
                    }
                }
                if (((((y_6633 >= 50) && (y_6633 < 55)) && (sn_6643 > 0.3)) && (S_6631.trk_.r().get(x_6634) > 0.05)) && ((y_6633 == 51) || (y_6633 == 53))) {
                    a_10_9647 = ((S_6631.trk_.r().get(x_6634) * 0.4) * sn_6643);;
                    r_6649 = (r_6649 + (((c_6632.w2_.r().get(0) * 0.8) - r_6649) * a_10_9647));;
                    g_6650 = (g_6650 + (((c_6632.w2_.r().get(1) * 0.8) - g_6650) * a_10_9647));;
                    b_6651 = (b_6651 + (((c_6632.w2_.r().get(2) * 0.9) - b_6651) * a_10_9647));;
                }
                self.f_put_911(&F_6638, i_6635, r_6649, g_6650, b_6651);
            }
            x_6634 = x_6634 + 1;
        }
    }

    fn f_riverRow_954(&self, S_6667: &R<S6>, c_6668: &R<S11>, y_6669: i64) {
        let mut x_6670: i64 = 0;
        let mut i_6671: i64 = 0;
        let mut j_6672: i64 = 0;
        let mut F_6673: Ta<u8> = <Ta<u8>>::u();
        let mut l_6674: f64 = f64::NAN;
        let mut h_6675: f64 = f64::NAN;
        let mut x0_6676: i64 = 0;
        let mut x1_6677: i64 = 0;
        let mut m_6678: i64 = 0;
        let mut k_6679: f64 = f64::NAN;
        let mut w_6680: Arr<f64> = <Arr<f64>>::u();
        let mut r_6681: f64 = f64::NAN;
        let mut g_6682: f64 = f64::NAN;
        let mut b_6683: f64 = f64::NAN;
        let mut a_6684: f64 = f64::NAN;
        let mut q_6685: Arr<f64> = <Arr<f64>>::u();
        let mut N_6686: Ta<f32> = <Ta<f32>>::u();
        let mut liq_6687: f64 = f64::NAN;
        let mut dx_6688: f64 = f64::NAN;
        let mut X_6689: i64 = 0;
        let mut G_6690: Ta<f32> = <Ta<f32>>::u();
        let mut ro_6691: f64 = f64::NAN;
        let mut sn_6692: f64 = f64::NAN;
        let mut fl_6693: f64 = f64::NAN;
        let mut hc_6694: f64 = f64::NAN;
        let mut v_6695: f64 = f64::NAN;
        let mut u_6696: i64 = 0;
        let mut X_2_9649: i64 = 0;
        let mut v_3_9658: f64 = f64::NAN;
        let mut v_4_9659: f64 = f64::NAN;
        let mut v_5_9660: f64 = f64::NAN;
        let mut a_2_9661: f64 = f64::NAN;
        let mut a_4_9663: f64 = f64::NAN;
        let mut a_5_9664: f64 = f64::NAN;
        let mut a_6_9665: f64 = f64::NAN;
        let mut a_7_9666: f64 = f64::NAN;
        let mut q_3_9668: Arr<f64> = <Arr<f64>>::u();
        F_6673 = self.g_fb_5.clone();
        l_6674 = S_6667.rl_.r().get(y_6669);
        h_6675 = S_6667.rr_.r().get(y_6669);
        x0_6676 = 0.max(i64f(m::ceil((l_6674 + 0.001))));
        x1_6677 = (128 - 1).min((i64f(m::ceil(h_6675)) - 1));
        m_6678 = ((45 - 1) - i64f(m::round((((y_6669 - 45) as f64) * 2.05))));
        k_6679 = (c_6668.rf_.get() - (((y_6669 - 45) as f64) * 0.006));
        w_6680 = c_6668.w_.get();
        N_6686 = S_6667.nz_.get();
        liq_6687 = c_6668.liq_.get();
        dx_6688 = (c_6668.amp_.get() * (m::sin((((y_6669 as f64) * 1.9) - (S_6667.d[5].get() * 1.7))) + (0.7 * m::sin((((y_6669 as f64) * 0.83) + (S_6667.d[5].get() * 1.1))))));
        G_6690 = S_6667.g1_.get();
        ro_6691 = c_6668.roll_.get();
        sn_6692 = c_6668.snow_.get();
        fl_6693 = c_6668.slu_.get();
        hc_6694 = c_6668.hail_.get();
        if (m_6678 < 1) {
            m_6678 = 1;;
        }
        x_6670 = x0_6676;;
        'l1: while (x_6670 <= x1_6677) {
            X_6689 = (x_6670 + i64f(m::round(dx_6688)));;
            X_2_9649 = (if (X_6689 < 1) { 1 } else { (if (X_6689 > 126) { 126 } else { X_6689 }) });;
            j_6672 = (((m_6678 * 128) + X_2_9649) * 3);;
            r_6681 = (((((F_6673.geti(j_6672) + F_6673.geti((j_6672 - 381))) as f64) * 0.5) * k_6679) + (w_6680.get(0) * (1.0 - k_6679)));;
            g_6682 = (((((F_6673.geti((j_6672 + 1)) + F_6673.geti((j_6672 - 380))) as f64) * 0.5) * k_6679) + (w_6680.get(1) * (1.0 - k_6679)));;
            b_6683 = (((((F_6673.geti((j_6672 + 2)) + F_6673.geti((j_6672 - 379))) as f64) * 0.5) * k_6679) + (w_6680.get(2) * (1.0 - k_6679)));;
            i_6671 = (((y_6669 * 128) + x_6670) * 3);;
            u_6696 = ((y_6669 * 128) + x_6670);;
            if (liq_6687 > 0.02) {
                v_6695 = N_6686.get((i32i(i32i((i32i((y_6669 * 5)) & i32i(63))) << (8 & 31)) + (i32f((((x_6670 + (y_6669 * 3)) as f64) - ro_6691)) & i32i(255))));;
                if (v_6695 > 0.52) {
                    a_6684 = m::min(0.6, ((((v_6695 - 0.52) * 3.0) * liq_6687) * c_6668.wv_.get()));;
                    r_6681 = (r_6681 + ((c_6668.lt_.r().get(0) - r_6681) * a_6684));;
                    g_6682 = (g_6682 + ((c_6668.lt_.r().get(1) - g_6682) * a_6684));;
                    b_6683 = (b_6683 + ((c_6668.lt_.r().get(2) - b_6683) * a_6684));;
                } else {
                    if (v_6695 < 0.34) {
                        a_2_9661 = (1.0 - ((0.24 * liq_6687) * c_6668.wv_.get()));;
                        r_6681 = (r_6681 * a_2_9661);;
                        g_6682 = (g_6682 * a_2_9661);;
                        b_6683 = (b_6683 * a_2_9661);;
                    }
                }
            }
            if (liq_6687 < 0.98) {
                v_3_9658 = ((((((x_6670 - 60) as f64) * 0.55) + ((y_6669 as f64) * 1.9)) + (5.0 * m::sin(((y_6669 as f64) * 0.5)))) + (3.0 * m::sin(((x_6670 as f64) * 0.17))));;
                v_3_9658 = (v_3_9658 - ((i64f(m::floor((v_3_9658 / 17.0))) * 17) as f64));;
                if (v_3_9658 < 0.9) {
                    a_4_9663 = (0.55 * (1.0 - liq_6687));;
                    r_6681 = (r_6681 + ((c_6668.lt_.r().get(0) - r_6681) * a_4_9663));;
                    g_6682 = (g_6682 + ((c_6668.lt_.r().get(1) - g_6682) * a_4_9663));;
                    b_6683 = (b_6683 + ((c_6668.lt_.r().get(2) - b_6683) * a_4_9663));;
                }
            }
            if (sn_6692 > 0.02) {
                a_5_9664 = G_6690.get((i32i(i32i((i32i((y_6669 * 6)) & i32i(63))) << (8 & 31)) + (i32i(((x_6670 * 2) + 40)) & i32i(255))));;
                v_4_9659 = (m::min(((x_6670 as f64) - l_6674), (h_6675 - (x_6670 as f64))) / ((h_6675 - l_6674) + 1.0));;
                if (((a_5_9664 * 0.7) + (v_4_9659 * 0.75)) < (sn_6692 * 0.52)) {
                    q_6685 = (if (a_5_9664 > 0.5) { c_6668.w2_.get() } else { c_6668.w1_.get() });;
                    r_6681 = q_6685.get(0);;
                    g_6682 = q_6685.get(1);;
                    b_6683 = q_6685.get(2);;
                }
            }
            if (fl_6693 > 0.02) {
                a_6_9665 = G_6690.get((i32i(i32i((i32i((y_6669 * 5)) & i32i(63))) << (8 & 31)) + (i32i(((x_6670 * 2) - (i32f(ro_6691) >> (2 & 31)))) & i32i(255))));;
                v_5_9660 = ((fl_6693 * 0.52) - a_6_9665);;
                if (v_5_9660 > 0.0) {
                    q_3_9668 = (if (v_5_9660 > 0.05) { c_6668.s1_.get() } else { c_6668.s2_.get() });;
                    r_6681 = q_3_9668.get(0);;
                    g_6682 = q_3_9668.get(1);;
                    b_6683 = q_3_9668.get(2);;
                }
            }
            if ((hc_6694 > 0.05) && (S_6667.ht_.r().get((i32i(((x_6670 * 29) + (y_6669 * 131))) & i32i(1023))) < (hc_6694 * 0.13))) {
                r_6681 = c_6668.wh_.r().get(0);;
                g_6682 = c_6668.wh_.r().get(1);;
                b_6683 = c_6668.wh_.r().get(2);;
            }
            if (((x_6670 == x0_6676) && (x_6670 > 0)) || ((x_6670 == x1_6677) && (x_6670 < 127))) {
                a_7_9666 = 0.45;;
                r_6681 = (r_6681 + ((c_6668.lip_.r().get(0) - r_6681) * a_7_9666));;
                g_6682 = (g_6682 + ((c_6668.lip_.r().get(1) - g_6682) * a_7_9666));;
                b_6683 = (b_6683 + ((c_6668.lip_.r().get(2) - b_6683) * a_7_9666));;
            }
            self.f_put_911(&F_6673, i_6671, r_6681, g_6682, b_6683);
            x_6670 = x_6670 + 1;
        }
    }

    fn f_glowEll_987(&self, cx_7075: i64, cy_7076: i64, rx_7077: i64, ry_7078: i64, c_7079: &Arr<f64>, a_7080: f64) {
        let mut x_7081: i64 = 0;
        let mut y_7082: i64 = 0;
        let mut u_7083: f64 = f64::NAN;
        let mut d_7084: f64 = f64::NAN;
        y_7082 = 45.max((cy_7076 - ry_7078));;
        'l1: while ((y_7082 < 64) && (y_7082 <= (cy_7076 + ry_7078))) {
            u_7083 = (((y_7082 - cy_7076) as f64) / (ry_7078 as f64));;
            u_7083 = (u_7083 * u_7083);;
            x_7081 = 0.max((cx_7075 - rx_7077));;
            'l2: while ((x_7081 < 128) && (x_7081 <= (cx_7075 + rx_7077))) {
                d_7084 = ((1.0 - u_7083) - (((((x_7081 - cx_7075) * (x_7081 - cx_7075)) as f64) / (rx_7077 as f64)) / (rx_7077 as f64)));;
                if (d_7084 > 0.0) {
                    self.f_bl_912_1(x_7081, y_7082, &c_7079, (d_7084 * a_7080));
                }
                x_7081 = x_7081 + 1;
            }
            y_7082 = y_7082 + 1;
        }
    }

    fn f_glit_971(&self, S_6895: &R<S6>, dt_6896: f64, on_6897: f64, WI_6898: f64, c_6899: &Arr<f64>) {
        let mut i_6900: i64 = 0;
        let mut p_6901: Arr<f64> = <Arr<f64>>::u();
        let mut n_6902: i64 = 0;
        let mut L_6903: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        n_6902 = 0;
        L_6903 = S_6895.gt2_.get();
        i_6900 = 0;;
        'l1: while (i_6900 < 70) {
            'c1: {
                p_6901 = L_6903.get(i_6900);;
                if (p_6901.get(4) <= 0.0) {
                    if (((on_6897 > 0.2) && (n_6902 < 2)) && (self.f_hsh_84_1(((i_6900 as f64) + (S_6895.d[5].get() * 7.0))) < 0.3)) {
                        n_6902 = n_6902 + 1;
                        {  let t0 = (69.0 + ((self.f_hsh_84_1((((i_6900 as f64) * 3.1) + S_6895.d[5].get())) - 0.5) * 3.0)); p_6901.set(0, t0); };
                        {  let t1 = (48.0 - ((26.0 * on_6897) * self.f_hsh_84_1((((i_6900 as f64) * 1.9) + (S_6895.d[5].get() * 3.0))))); p_6901.set(1, t1); };
                        {  let t2 = ((self.f_hsh_84_1((((i_6900 as f64) * 5.3) + S_6895.d[5].get())) - 0.5) * 9.0); p_6901.set(2, t2); };
                        {  let t3 = (-12.0 - ((13.0 * on_6897) * self.f_hsh_84_1(((i_6900 as f64) * 9.1)))); p_6901.set(3, t3); };
                        p_6901.set(4, 5.2);;
                    } else {
                        break 'c1;
                    }
                }
                {  let t4 = p_6901.get(4); let t5 = (t4 - dt_6896); p_6901.set(4, t5);  };
                {  let t6 = p_6901.get(3); let t7 = (t6 + (7.5 * dt_6896)); p_6901.set(3, t7);  };
                {  let t8 = p_6901.get(2); let t9 = (t8 + (((WI_6898 * 26.0) - (p_6901.get(2) * 0.12)) * dt_6896)); p_6901.set(2, t9);  };
                {  let t10 = p_6901.get(0); let t11 = (t10 + (p_6901.get(2) * dt_6896)); p_6901.set(0, t11);  };
                {  let t12 = p_6901.get(1); let t13 = (t12 + (p_6901.get(3) * dt_6896)); p_6901.set(1, t13);  };
                if (p_6901.get(1) > (48.0 + (self.f_hsh_84_1(((i_6900 as f64) * 2.7)) * 8.0))) {
                    p_6901.set(4, 0.0);;
                    break 'c1;
                }
                if ((p_6901.get(0) < 62.0) && (p_6901.get(1) < 18.0)) {
                    break 'c1;
                }
                self.f_bl_912_2(p_6901.get(0), p_6901.get(1), &c_6899, (0.6 + (0.4 * m::sin(((S_6895.d[5].get() * 5.0) + ((i_6900 as f64) * 1.7))))));
            }
            i_6900 = i_6900 + 1;
        }
    }

    fn f_drive_978(&self, S_6943: &R<S6>, sc_6944: f64, dt_6945: f64, first_6946: bool) {
        let mut home_6947: bool = false;
        let mut to_6948: f64 = f64::NAN;
        let mut d_6949: f64 = f64::NAN;
        let mut d_2_9766: f64 = f64::NAN;
        home_6947 = (((sc_6944 > 4.0) && (sc_6944 < 9.0)) || (sc_6944 == 11.0));
        to_6948 = (if home_6947 { 105.5 } else { S_6943.d[20].get() });
        if (first_6946 && home_6947) {
            S_6943.d[17].set(to_6948);;
            S_6943.d[21].set(0.0);;
        }
        if ((S_6943.d[21].get() > 0.0) && !home_6947) {
            {  let t0 = S_6943.d[21].get(); let t1 = (t0 - dt_6945); S_6943.d[21].set(t1);  };
            return;
        }
        d_6949 = (to_6948 - S_6943.d[17].get());;
        if (m::abs(d_6949) < 0.15) {
            if !home_6947 {
                S_6943.d[22].set(((S_6943.d[22].get() + 1.0) % 5.0));;
                S_6943.d[20].set(vgf(&self.g_STOPS_6228, S_6943.d[22].get()));;
                S_6943.d[21].set(3.5);;
            }
            return;
        }
        d_2_9766 = (((if (d_6949 > 0.0) { 1 } else { (-1) }) as f64) * m::min(m::abs(d_6949), ((if home_6947 { 4.2 } else { 2.6 }) * dt_6945)));;
        {  let t2 = S_6943.d[17].get(); let t3 = (t2 + d_2_9766); S_6943.d[17].set(t3);  };
        {  let t4 = S_6943.d[18].get(); let t5 = (t4 - d_2_9766); S_6943.d[18].set(t5);  };
    }

    fn f_px_20_1(&self, x_367: f64, y_368: i64, c_369: &Arr<f64>, a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_7165: i64 = 0;
        let mut y_2_7166: i64 = 0;
        let mut c_2_7167: Arr<f64> = <Arr<f64>>::u();
        x_2_7165 = i64f(m::floor(x_367));;
        y_2_7166 = y_368;;
        if (((((x_2_7165 as f64) < self.g_clip_6.x0_.get()) || ((x_2_7165 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_7166 as f64) < self.g_clip_6.y0_.get())) || ((y_2_7166 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_7167 = self.f_C_1(&c_369);;
        i_371 = (((y_2_7166 * 128) + x_2_7165) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_7167.get(0));;
            l_g_fb_5.set((i_371 + 1), c_2_7167.get(1));;
            l_g_fb_5.set((i_371 + 2), c_2_7167.get(2));;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_7167.get(0) - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_7167.get(1) - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_7167.get(2) - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_rect_23(&self, x_380: f64, y_381: i64, w_382: i64, h_383: i64, c_384: &Arr<f64>, a_385: i64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_1((x_380 + (i_387 as f64)), (y_381 + j_386), &c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_r_961(&self, dx_6809: i64, dy_6810: i64, w2_6811: i64, h_6812: i64, c_6813: &Arr<f64>, f_6806: f64, x_6796: f64, y_6797: i64) {
        self.f_rect_23((if (f_6806 > 0.0) { (x_6796 + (dx_6809 as f64)) } else { (((x_6796 - (dx_6809 as f64)) - (w2_6811 as f64)) + 1.0) }), (y_6797 + dy_6810), w2_6811, h_6812, &c_6813, 1);
    }

    fn f_glow_620_1(&self, cx_4144: f64, cy_4145: i64, r_4146: i64, col_4147: &Arr<f64>, a_4148: f64) {
        let mut j_4149: i64 = 0;
        let mut i_4150: i64 = 0;
        let mut d_4151: f64 = f64::NAN;
        let mut cx_2_8514: i64 = 0;
        let mut cy_2_8515: i64 = 0;
        let mut col_2_8516: Arr<f64> = <Arr<f64>>::u();
        if (a_4148 < 0.02) {
            return;
        }
        col_2_8516 = self.f_C_1(&col_4147);;
        cx_2_8514 = i64f(m::round(cx_4144));;
        cy_2_8515 = cy_4145;;
        j_4149 = (-r_4146);
        'l1: while (j_4149 <= r_4146) {
            i_4150 = (-r_4146);
            'l2: while (i_4150 <= r_4146) {
                d_4151 = (1.0 - (m::sqrt((((i_4150 * i_4150) + (j_4149 * j_4149)) as f64)) / (r_4146 as f64)));
                if (d_4151 > 0.0) {
                    self.f_px_20_0((cx_2_8514 + i_4150), (cy_2_8515 + j_4149), &col_2_8516, ((a_4148 * d_4151) * d_4151));
                }
                i_4150 = i_4150 + 1;
            }
            j_4149 = j_4149 + 1;
        }
    }

    fn f_bl_912_5(&self, x_6253: f64, y_6254: i64, c_6255: [f64; 3], a_6256: f64) {
        let mut a_6256 = a_6256;
        let mut i_6257: i64 = 0;
        let mut F_6258: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_9450: i64 = 0;
        let mut y_2_9451: i64 = 0;
        x_2_9450 = i64f(m::floor(x_6253));;
        y_2_9451 = y_6254;;
        if ((((x_2_9450 < 0) || (y_2_9451 < 0)) || (x_2_9450 >= 128)) || (y_2_9451 >= 64)) {
            return;
        }
        if (a_6256 > 1.0) {
            a_6256 = 1.0;;
        }
        i_6257 = (((y_2_9451 * 128) + x_2_9450) * 3);
        F_6258 = self.g_fb_5.clone();
        { let t0 = i_6257; let t1 = F_6258.geti(t0); let t2 = ((t1 as f64) + ((c_6255[0] - (F_6258.geti(i_6257) as f64)) * a_6256)); F_6258.set(t0, t2);  };
        { let t3 = (i_6257 + 1); let t4 = F_6258.geti(t3); let t5 = ((t4 as f64) + ((c_6255[1] - (F_6258.geti((i_6257 + 1)) as f64)) * a_6256)); F_6258.set(t3, t5);  };
        { let t6 = (i_6257 + 2); let t7 = F_6258.geti(t6); let t8 = ((t7 as f64) + ((c_6255[2] - (F_6258.geti((i_6257 + 2)) as f64)) * a_6256)); F_6258.set(t6, t8);  };
    }

    fn f_rover_960(&self, S_6795: &R<S6>, x_6796: f64, y_6797: i64, K_6798: &Arr<Arr<f64>>, lamp_6799: f64, head_6800: f64, D_6801: f64, snow_6802: f64, wc_6803: &Arr<f64>) {
        let mut x_6796 = x_6796;
        let mut y_6797 = y_6797;
        let mut i_6804: i64 = 0;
        let mut w_6805: f64 = f64::NAN;
        let mut f_6806: f64 = f64::NAN;
        let mut j_6808: i64 = 0;
        let mut i_2_9715: f64 = f64::NAN;
        let mut i_3_9716: i64 = 0;
        w_6805 = S_6795.d[18].get();
        f_6806 = S_6795.d[19].get();
        x_6796 = (i64f(m::round(x_6796)) as f64);;
        y_6797 = y_6797;;
        self.f_r_961((-4), (-5), 8, 3, &K_6798.get(0), f_6806, x_6796, y_6797);
        self.f_r_961((-4), (-4), 2, 1, &K_6798.get(1), f_6806, x_6796, y_6797);
        self.f_r_961(2, (-4), 2, 1, &K_6798.get(1), f_6806, x_6796, y_6797);
        self.f_r_961((-4), (-3), 8, 1, &K_6798.get(5), f_6806, x_6796, y_6797);
        self.f_r_961((-6), (-6), 7, 1, &(if (snow_6802 > 0.4) { wc_6803.clone() } else { K_6798.get(2) }), f_6806, x_6796, y_6797);
        self.f_r_961(2, (-8), 2, 2, &K_6798.get(3), f_6806, x_6796, y_6797);
        self.f_r_961(2, (-9), 3, 2, &K_6798.get(0), f_6806, x_6796, y_6797);
        self.f_r_961(4, (-9), 1, 1, &K_6798.get(4), f_6806, x_6796, y_6797);
        self.f_r_961((-5), (-9), 1, 4, &K_6798.get(3), f_6806, x_6796, y_6797);
        i_6804 = (-1);;
        'l1: while (i_6804 < 2) {
            self.f_r_961(((i_6804 * 4) - 1), (-1), 3, 2, &K_6798.get(3), f_6806, x_6796, y_6797);
            self.f_r_961((((i_6804 * 4) - 1) + ((((i32f(((w_6805 * 1.4) + (i_6804 as f64))) | i32i(0)) % 3) + 3) % 3)), (-1), 1, 1, &K_6798.get(6), f_6806, x_6796, y_6797);
            i_6804 = i_6804 + 1;
        }
        self.f_r_961((-4), (-2), 8, 1, &K_6798.get(5), f_6806, x_6796, y_6797);
        i_2_9715 = (if (f_6806 > 0.0) { (x_6796 - 5.0) } else { (x_6796 + 5.0) });;
        if (lamp_6799 > 0.02) {
            self.f_glow_620_1(i_2_9715, (y_6797 - 10), 4, &Arr::of(vec![255.0, 80.0, 64.0]), (lamp_6799 * 0.6));
            self.f_bl_912_5(i_2_9715, (y_6797 - 10), [255.0, 110.0, 84.0], lamp_6799);
            self.f_bl_912_4(i_2_9715, (y_6797 - 10), &self.g_WHITE_6156, (lamp_6799 * 0.3));
        }
        if (head_6800 > 0.03) {
            i_3_9716 = 0;;
            'l2: while (i_3_9716 < 17) {
                j_6808 = (-((i32f(((i_3_9716 as f64) * 0.16)) | i32i(0))));
                'l3: while ((j_6808 as f64) <= (1.0 + ((i_3_9716 as f64) * 0.12))) {
                    self.f_bl_912_5((x_6796 + (f_6806 * ((7 + i_3_9716) as f64))), ((y_6797 - 3) + j_6808), [255.0, 236.0, 170.0], ((head_6800 * (1.0 - ((i_3_9716 as f64) / 17.0))) * 0.6));
                    j_6808 = j_6808 + 1;
                }
                i_3_9716 = i_3_9716 + 1;
            }
            self.f_r_961(4, (-5), 1, 2, &Arr::of(vec![255.0, 244.0, 192.0]), f_6806, x_6796, y_6797);
        }
    }

    fn f_splash_965_0(&self, S_6831: &R<S6>, x_6832: f64, y_6833: i64) {
        let mut q_6834: Arr<f64> = <Arr<f64>>::u();
        q_6834 = S_6831.rg_.get().getf({  let t0 = ((S_6831.d[7].get() + 1.0) % 26.0); S_6831.d[7].set(t0); t0 });
        q_6834.set(0, (i64f(m::round(x_6832)) as f64));;
        q_6834.set(1, (y_6833 as f64));;
        q_6834.set(2, 0.0);;
    }

    fn f_spouts_969(&self, S_6870: &R<S6>, v_6871: f64, c1_6872: &Arr<f64>, c2_6873: &Arr<f64>, thick_6874: f64) {
        let mut k_6875: i64 = 0;
        let mut q_6876: [f64; 2] = <[f64; 2]>::u();
        let mut n_6877: i64 = 0;
        let mut y_6878: f64 = f64::NAN;
        let mut x_6879: f64 = f64::NAN;
        let mut b_6880: i64 = 0;
        let mut U_6881: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut t_6882: f64 = f64::NAN;
        t_6882 = S_6870.d[5].get();
        k_6875 = 0;;
        'l1: while (k_6875 < 2) {
            U_6881 = (if (k_6875 != 0) { S_6870.mid_.r().und_.get() } else { S_6870.near_.r().und_.get() });; n_6877 = 0;;
            'l2: while (n_6877 < U_6881.len()) {
                'c2: {
                    q_6876 = U_6881.get(n_6877);;
                    if ((((n_6877 as f64) % ((if (k_6875 != 0) { 4 } else { 5 }) as f64)) != 2.0) || (self.f_hsh_84_1((((n_6877 as f64) * 3.1) + (k_6875 as f64))) > v_6871)) {
                        break 'c2;
                    }
                    b_6880 = (if (k_6875 != 0) { 51 } else { 57 });;
                    y_6878 = (q_6876[1] + 1.0);;
                    'l3: while (y_6878 < (b_6880 as f64)) {
                        'c3: {
                            x_6879 = q_6876[0];;
                            if (self.f_hsh_84_0((((i32f(((y_6878 * 1.0) - ((i32f((t_6882 * ((22 + (n_6877 % 7)) as f64))) | i32i(0)) as f64))) >> (1 & 31)) + (n_6877 * 31)) + (k_6875 * 9))) < (0.5 - (0.3 * thick_6874))) {
                                break 'c3;
                            }
                            self.f_bl_912_2(x_6879, y_6878, &(if ((y_6878 - q_6876[1]) < 3.0) { c1_6872.clone() } else { c2_6873.clone() }), 0.85);
                            if (((thick_6874 > 0.5) && !(k_6875 != 0)) && (self.f_hsh_84_0(((i32f(y_6878) >> (1 & 31)) + n_6877)) > 0.2)) {
                                self.f_bl_912_2((x_6879 + 1.0), y_6878, &c2_6873, 0.6);
                            }
                        }
                        y_6878 = y_6878 + 1.0;
                    }
                    if ((((t_6882 * 2.2) + (n_6877 as f64)) % 1.0) < 0.06) {
                        self.f_splash_965_0(&S_6870, q_6876[0], (b_6880 + 1));
                    }
                }
                n_6877 = n_6877 + 1;
            }
            k_6875 = k_6875 + 1;
        }
    }

    fn f_bl_912_6(&self, x_6253: f64, y_6254: f64, c_6255: &Arr<f64>, a_6256: i64) {
        let mut a_6256 = a_6256;
        let mut i_6257: i64 = 0;
        let mut F_6258: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_9450: i64 = 0;
        let mut y_2_9451: i64 = 0;
        x_2_9450 = i64f(m::floor(x_6253));;
        y_2_9451 = i64f(m::floor(y_6254));;
        if ((((x_2_9450 < 0) || (y_2_9451 < 0)) || (x_2_9450 >= 128)) || (y_2_9451 >= 64)) {
            return;
        }
        if (a_6256 > 1) {
            a_6256 = 1;;
        }
        i_6257 = (((y_2_9451 * 128) + x_2_9450) * 3);
        F_6258 = self.g_fb_5.clone();
        { let t0 = i_6257; let t1 = F_6258.geti(t0); let t2 = ((t1 as f64) + ((c_6255.get(0) - (F_6258.geti(i_6257) as f64)) * (a_6256 as f64))); F_6258.set(t0, t2);  };
        { let t3 = (i_6257 + 1); let t4 = F_6258.geti(t3); let t5 = ((t4 as f64) + ((c_6255.get(1) - (F_6258.geti((i_6257 + 1)) as f64)) * (a_6256 as f64))); F_6258.set(t3, t5);  };
        { let t6 = (i_6257 + 2); let t7 = F_6258.geti(t6); let t8 = ((t7 as f64) + ((c_6255.get(2) - (F_6258.geti((i_6257 + 2)) as f64)) * (a_6256 as f64))); F_6258.set(t6, t8);  };
    }

    fn f_icicles_970(&self, S_6883: &R<S6>, ice_6884: f64, c1_6885: &Arr<f64>, c2_6886: &Arr<f64>) {
        let mut k_6887: i64 = 0;
        let mut n_6888: i64 = 0;
        let mut U_6889: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut q_6890: [f64; 2] = <[f64; 2]>::u();
        let mut L_6891: f64 = f64::NAN;
        let mut y_6892: f64 = f64::NAN;
        let mut m_6893: i64 = 0;
        let mut u_6894: f64 = f64::NAN;
        let mut m_2_9747: i64 = 0;
        let mut y_3_9754: i64 = 0;
        m_6893 = 0;
        k_6887 = 0;;
        'l1: while (k_6887 < 2) {
            U_6889 = (if (k_6887 != 0) { S_6883.mid_.r().und_.get() } else { S_6883.near_.r().und_.get() });; n_6888 = 0;;
            'l2: while (n_6888 < U_6889.len()) {
                'c2: {
                    q_6890 = U_6889.get(n_6888);;
                    if ((n_6888 % 2) != 0) {
                        break 'c2;
                    }
                    L_6891 = (ice_6884 * (1.5 + (((if (k_6887 != 0) { 3 } else { 7 }) as f64) * self.f_hsh_84_1((((n_6888 as f64) * 7.1) + (k_6887 as f64))))));;
                    u_6894 = (((S_6883.d[5].get() * 0.16) + self.f_hsh_84_1(((n_6888 as f64) * 2.3))) % 1.0);;
                    if (((n_6888 % 6) == 4) && (ice_6884 > 0.7)) {
                        if (u_6894 < 0.2) {
                            y_6892 = (q_6890[1] + (((60.0 * u_6894) * u_6894) * 25.0));;
                            m_2_9747 = 0;;
                            'l3: while ((m_2_9747 as f64) < L_6891) {
                                if ((y_6892 + (m_2_9747 as f64)) < ((if (k_6887 != 0) { 51 } else { 58 }) as f64)) {
                                    self.f_bl_912_6(q_6890[0], (y_6892 + (m_2_9747 as f64)), &(if ((m_2_9747 as f64) > (L_6891 - 2.0)) { c2_6886.clone() } else { c1_6885.clone() }), 1);
                                }
                                m_2_9747 = m_2_9747 + 1;
                            }
                            break 'c2;
                        }
                        L_6891 = (L_6891 * self.f_clamp_2_0(((u_6894 - 0.25) / 0.5), 0, 1));;
                    }
                    y_3_9754 = 0;;
                    'l4: while ((y_3_9754 as f64) < L_6891) {
                        self.f_bl_912_2(q_6890[0], ((q_6890[1] + 1.0) + (y_3_9754 as f64)), &(if ((y_3_9754 as f64) > (L_6891 - 2.0)) { c2_6886.clone() } else { c1_6885.clone() }), 0.95);
                        y_3_9754 = y_3_9754 + 1;
                    }
                }
                n_6888 = n_6888 + 1;
            }
            k_6887 = k_6887 + 1;
        }
    }

    fn f_driftPx_968(&self, S_6855: &R<S6>, v_6856: f64, c_6857: &Arr<f64>, top_6858: i64) {
        let mut x_6859: i64 = 0;
        let mut y_6860: i64 = 0;
        let mut n_6861: f64 = f64::NAN;
        let mut a_6862: f64 = f64::NAN;
        let mut T_6863: Ta<f32> = <Ta<f32>>::u();
        let mut o_6864: i64 = 0;
        let mut i_6865: i64 = 0;
        let mut q_6866: [f64; 3] = <[f64; 3]>::u();
        let mut L_6867: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut k_6868: i64 = 0;
        let mut u_6869: f64 = f64::NAN;
        let mut L_2_9731: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut y_2_9732: f64 = f64::NAN;
        let mut x_3_9734: i64 = 0;
        let mut n_3_9736: f64 = f64::NAN;
        T_6863 = S_6855.g1_.get();
        o_6864 = (i32f((S_6855.d[9].get() * 3.0)) | i32i(0));
        L_6867 = S_6855.near_.r().cap_.get();
        y_6860 = 45;;
        'l1: while (y_6860 < 64) {
            x_6859 = 0;;
            'l2: while (x_6859 < 128) {
                n_6861 = T_6863.get((i32i(i32i((i32i(((y_6860 * 7) + (i32f((m::sin((((x_6859 as f64) * 0.05) + S_6855.d[5].get())) * 1.5)) | i32i(0)))) & i32i(63))) << (8 & 31)) + (i32i(((x_6859 - o_6864) - (y_6860 * 5))) & i32i(255))));;
                if (n_6861 > 0.53) {
                    self.f_bl_912_1(x_6859, y_6860, &c_6857, (((if (n_6861 > 0.62) { 0.85 } else { 0.45 }) * v_6856) * (if ((x_6859 < 52) && (y_6860 > 53)) { 0.6 } else { 1.0 })));
                }
                x_6859 = x_6859 + 1;
            }
            y_6860 = y_6860 + 1;
        }
        k_6868 = 0;;
        'l3: while (k_6868 < 2) {
            L_2_9731 = (if (k_6868 != 0) { S_6855.mid_.r().cap_.get() } else { S_6855.near_.r().cap_.get() });; i_6865 = 0;;
            'l4: while (i_6865 < L_2_9731.len()) {
                'c4: {
                    q_6866 = L_2_9731.get(i_6865);;
                    if ((q_6866[2] < 1.0) || (q_6866[1] > 40.0)) {
                        break 'c4;
                    }
                    x_3_9734 = 0;;
                    'l5: while (x_3_9734 < (if (k_6868 != 0) { 8 } else { 20 })) {
                        u_6869 = ((x_3_9734 as f64) / ((if (k_6868 != 0) { 8 } else { 20 }) as f64));;
                        n_3_9736 = ((S_6855.fn__.r().get((i32i(i32i((i32i((i32f((q_6866[0] + ((40 * k_6868) as f64))) >> (3 & 31))) & i32i(63))) << (8 & 31)) + (i32f((((q_6866[0] + (x_3_9734 as f64)) * 3.0) - ((o_6864 * 2) as f64))) & i32i(255)))) - 0.36) - (u_6869 * 0.4));;
                        if (n_3_9736 > 0.0) {
                            a_6862 = (((m::min(0.5, (n_3_9736 * 1.6)) * v_6856) * (top_6858 as f64)) * (if ((q_6866[1] < 19.0) && (q_6866[0] < 62.0)) { 0.5 } else { 1.0 }));;
                            y_2_9732 = (((q_6866[1] - 1.0) - (u_6869 * 6.0)) + m::sin((((u_6869 * 5.0) - (S_6855.d[5].get() * 2.2)) + ((i32f(q_6866[0]) >> (3 & 31)) as f64))));;
                            self.f_bl_912_2((q_6866[0] + (x_3_9734 as f64)), y_2_9732, &c_6857, a_6862);
                            self.f_bl_912_2((q_6866[0] + (x_3_9734 as f64)), (y_2_9732 - 1.0), &c_6857, (a_6862 * 0.6));
                        }
                        x_3_9734 = x_3_9734 + 1;
                    }
                }
                i_6865 = i_6865 + 1;
            }
            k_6868 = k_6868 + 1;
        }
    }

    fn f_capPx_956(&self, o_6721: &R<S16>, sn_6722: f64, c1_6723: &Arr<f64>, c2_6724: &Arr<f64>, sl_6725: &Arr<f64>) {
        let mut i_6726: i64 = 0;
        let mut q_6727: [f64; 3] = <[f64; 3]>::u();
        let mut h_6728: f64 = f64::NAN;
        let mut y_6729: i64 = 0;
        let mut v_6730: f64 = f64::NAN;
        let mut d_6731: i64 = 0;
        if (sn_6722 < 0.05) {
            return;
        }
        i_6726 = 0;;
        'l1: while (i_6726 < o_6721.cap_.r().len()) {
            q_6727 = o_6721.cap_.r().get(i_6726);;
            v_6730 = q_6727[0];;
            d_6731 = (if ((sl_6725.clone().some() && (v_6730 > (sl_6725.get(0) - 5.0))) && (v_6730 < (sl_6725.get(0) + 5.0))) { 0 } else { 1 });;
            h_6728 = (((sn_6722 * q_6727[2]) * ((1.4 + (1.1 * m::sin(((v_6730 * 0.31) + 1.0)))) + (0.5 * self.f_hsh_84_1(v_6730)))) * (d_6731 as f64));;
            y_6729 = 1;;
            'l2: while ((y_6729 as f64) <= (h_6728 + 0.5)) {
                self.f_bl_912_2(v_6730, (q_6727[1] - (y_6729 as f64)), &(if (((y_6729 as f64) > (h_6728 - 0.8)) && tr((v_6730 % 3.0))) { c1_6723.clone() } else { c1_6723.clone() }), m::min(1.0, ((h_6728 + 1.0) - (y_6729 as f64))));
                y_6729 = y_6729 + 1;
            }
            i_6726 = i_6726 + 1;
        }
    }

    fn f_slides_979(&self, S_6950: &R<S6>, dt_6951: f64, sn_6952: f64, c_6953: &Arr<f64>) {
        let mut i_6954: i64 = 0;
        let mut q_6955: Arr<f64> = <Arr<f64>>::u();
        let mut n_6956: i64 = 0;
        let mut u_6957: f64 = f64::NAN;
        let mut y_6958: i64 = 0;
        let mut w_6959: i64 = 0;
        n_6956 = 0;
        {  let t0 = S_6950.d[23].get(); let t1 = (t0 + dt_6951); S_6950.d[23].set(t1);  };
        if ((sn_6952 > 0.9) && (S_6950.d[23].get() > 13.0)) {
            S_6950.d[23].set(0.0);;
            { let t2 = S_6950.sl_.get(); let t3 = vgf(&([22.0, 33.0, 12.0]), {  let t4 = (({ let t5 = S_6950.d[27].get(); if tr(t5) { t5 } else { 0.0 } } + 1.0) % 3.0); S_6950.d[27].set(t4); t4 }); t2.set(0, t3); };
            S_6950.sl_.r().set(1, 0.0);;
            let _ = S_6950.fall_.r().push(Arr::<f64>::of(vec![S_6950.sl_.r().get(0), 26.0, 1e-9]));
        }
        S_6950.sl_.r().set(1, m::min(1.0, (S_6950.sl_.r().get(1) + (dt_6951 / 9.0))));;
        if (S_6950.sl_.r().get(1) >= 1.0) {
            S_6950.sl_.r().set(0, -99.0);;
        }
        i_6954 = 0;;
        'l1: while (i_6954 < S_6950.fall_.r().len()) {
            'c1: {
                q_6955 = S_6950.fall_.r().get(i_6954);;
                {  let t6 = q_6955.get(2); let t7 = (t6 + dt_6951); q_6955.set(2, t7);  };
                u_6957 = (q_6955.get(2) / 2.2);;
                if (u_6957 >= 1.0) {
                    break 'c1;
                }
                S_6950.fall_.r().set({ let o_ = n_6956; n_6956 = o_ + 1; o_ }, q_6955.clone());;
                y_6958 = 0;;
                'l2: while (y_6958 < 16) {
                    w_6959 = (-4);;
                    'l3: while (w_6959 <= 4) {
                        if (self.f_hsh_84_1(((((w_6959 as f64) * 3.7) + ((y_6958 as f64) * 9.1)) + (((i32f((q_6955.get(2) * 6.0)) | i32i(0)) as f64) * 0.1))) > (0.34 + (u_6957 * 0.5))) {
                            self.f_bl_912_2((q_6955.get(0) + ((w_6959 as f64) * (1.0 + (u_6957 * 0.4)))), m::min(58.0, ((((q_6955.get(1) + (6.0 * u_6957)) + ((34.0 * u_6957) * u_6957)) - (((y_6958 as f64) * u_6957) * 1.2)) + ((i32i(w_6959) & i32i(1)) as f64))), &c_6953, (0.95 - (u_6957 * 0.35)));
                        }
                        w_6959 = w_6959 + 1;
                    }
                    y_6958 = y_6958 + 1;
                }
            }
            i_6954 = i_6954 + 1;
        }
        S_6950.fall_.r().set_len((n_6956 as f64));
    }

    fn f_ringsPx_966(&self, S_6835: &R<S6>, dt_6836: f64, c_6837: &Arr<f64>, a0_6838: f64) {
        let mut i_6839: i64 = 0;
        let mut q_6840: Arr<f64> = <Arr<f64>>::u();
        let mut u_6841: f64 = f64::NAN;
        let mut r_6842: f64 = f64::NAN;
        let mut a_6843: f64 = f64::NAN;
        let mut y_6844: f64 = f64::NAN;
        i_6839 = 0;;
        'l1: while (i_6839 < 26) {
            'c1: {
                q_6840 = S_6835.rg_.r().get(i_6839);;
                if (q_6840.get(2) > 0.8) {
                    break 'c1;
                }
                {  let t0 = q_6840.get(2); let t1 = (t0 + dt_6836); q_6840.set(2, t1);  };
                u_6841 = (q_6840.get(2) / 0.8);;
                y_6844 = q_6840.get(1);;
                if ((y_6844 > 63.0) || (y_6844 < 46.0)) {
                    break 'c1;
                }
                a_6843 = ((1.0 - u_6841) * a0_6838);;
                if ((q_6840.get(0) > (S_6835.rl_.r().getf(y_6844) + 2.0)) && (q_6840.get(0) < (S_6835.rr_.r().getf(y_6844) - 2.0))) {
                    r_6842 = (1.0 + (u_6841 * 3.5));;
                    self.f_bl_912_2((q_6840.get(0) - r_6842), y_6844, &c_6837, a_6843);
                    self.f_bl_912_2((q_6840.get(0) + r_6842), y_6844, &c_6837, a_6843);
                    if (r_6842 < 3.0) {
                        self.f_bl_912_2(q_6840.get(0), (y_6844 - 1.0), &c_6837, (a_6843 * 0.8));
                        self.f_bl_912_2(q_6840.get(0), (y_6844 + 1.0), &c_6837, (a_6843 * 0.8));
                    }
                } else {
                    if (u_6841 < 0.4) {
                        self.f_bl_912_2((q_6840.get(0) - 1.0), (y_6844 - 1.0), &c_6837, (a_6843 * 0.7));
                        self.f_bl_912_2((q_6840.get(0) + 1.0), (y_6844 - 1.0), &c_6837, (a_6843 * 0.7));
                    }
                }
            }
            i_6839 = i_6839 + 1;
        }
    }

    fn f_groundAt_962(&self, S_6814: &R<S6>, x_6815: f64) -> f64 {
        return (46.5 + (17.0 * m::sqrt(self.f_hsh_84_1(((x_6815 * 1.7) + ({  let t0 = S_6814.d[6].get(); let n_ = t0 + 1.0; S_6814.d[6].set(n_); t0 } * 0.37))))));
    }

    fn f_newDrop_963(&self, S_6816: &R<S6>, p_6817: &R<S18>, i_6818: i64, kind_6819: i64, up_6820: f64) {
        p_6817.k_.set((kind_6819 as f64));;
        p_6817.b_.set(0.0);;
        p_6817.y_.set(up_6820);;
        {  let t0 = ((self.f_hsh_84_1(((((i_6818 as f64) * 3.3) + S_6816.d[5].get()) + (S_6816.d[6].get() * 0.1))) * 150.0) - 14.0); p_6817.x_.set(t0); };
        {  let t1 = self.f_groundAt_962(&S_6816, p_6817.x_.get()); p_6817.g_.set(t1); };
        p_6817.vy_.set(0.0);;
        p_6817.vx_.set(0.0);;
    }

    fn f_splash_965_1(&self, S_6831: &R<S6>, x_6832: f64, y_6833: f64) {
        let mut q_6834: Arr<f64> = <Arr<f64>>::u();
        q_6834 = S_6831.rg_.get().getf({  let t0 = ((S_6831.d[7].get() + 1.0) % 26.0); S_6831.d[7].set(t0); t0 });
        q_6834.set(0, (i64f(m::round(x_6832)) as f64));;
        q_6834.set(1, (i64f(m::round(y_6833)) as f64));;
        q_6834.set(2, 0.0);;
    }

    fn f_fallTick_964(&self, S_6821: &R<S6>, n_6822: i64, dt_6823: f64, w_6824: &Ta<f64>, first_6825: bool, WI_6826: f64) {
        let mut i_6827: i64 = 0;
        let mut p_6828: R<S18> = <R<S18>>::u();
        let mut kind_6829: i64 = 0;
        let mut vy_6830: f64 = f64::NAN;
        kind_6829 = (if ((w_6824.get(9) > 0.5) || (w_6824.get(11) > 0.5)) { 3 } else { (if (w_6824.get(8) > 0.5) { 2 } else { (if (w_6824.get(7) > 0.5) { 1 } else { 0 }) }) });
        i_6827 = 0;;
        'l1: while (i_6827 < 180) {
            'c1: {
                p_6828 = S_6821.pp_.r().get(i_6827);;
                if !tr(p_6828.on_.get()) {
                    if ((i_6827 < n_6822) && (first_6825 || (self.f_hsh_84_1((((i_6827 as f64) * 1.7) + (i64f(m::floor((S_6821.d[5].get() * 4.0))) as f64))) < 0.12))) {
                        p_6828.on_.set(1.0);;
                        self.f_newDrop_963(&S_6821, &p_6828, i_6827, kind_6829, (if first_6825 { ((self.f_hsh_84_1(((i_6827 as f64) * 7.7)) * 64.0) - 4.0) } else { (-2.0 - (p_6828.z_.get() * 14.0)) }));
                    } else {
                        break 'c1;
                    }
                }
                if (p_6828.k_.get() == 0.0) {
                    vy_6830 = ((44.0 + (p_6828.z_.get() * 16.0)) + (26.0 * w_6824.get(6)));;
                    {  let t0 = p_6828.y_.get(); let t1 = (t0 + (vy_6830 * dt_6823)); p_6828.y_.set(t1);  };
                    {  let t2 = p_6828.x_.get(); let t3 = (t2 + (((WI_6826 * vy_6830) * 0.4) * dt_6823)); p_6828.x_.set(t3);  };
                } else {
                    if (p_6828.k_.get() == 1.0) {
                        if (p_6828.b_.get() == 0.0) {
                            {  let t4 = p_6828.y_.get(); let t5 = (t4 + (46.0 * dt_6823)); p_6828.y_.set(t5);  };
                            {  let t6 = p_6828.x_.get(); let t7 = (t6 + (3.0 * dt_6823)); p_6828.x_.set(t7);  };
                            if (p_6828.y_.get() >= p_6828.g_.get()) {
                                p_6828.y_.set(p_6828.g_.get());;
                                p_6828.b_.set(1.0);;
                                p_6828.vy_.set((-17.0 - (15.0 * p_6828.z_.get())));;
                                p_6828.vx_.set(((p_6828.z_.get() - 0.4) * 14.0));;
                            }
                        } else {
                            {  let t8 = p_6828.vy_.get(); let t9 = (t8 + (44.0 * dt_6823)); p_6828.vy_.set(t9);  };
                            {  let t10 = p_6828.y_.get(); let t11 = (t10 + (p_6828.vy_.get() * dt_6823)); p_6828.y_.set(t11);  };
                            {  let t12 = p_6828.x_.get(); let t13 = (t12 + (p_6828.vx_.get() * dt_6823)); p_6828.x_.set(t13);  };
                            if (p_6828.y_.get() > p_6828.g_.get()) {
                                p_6828.y_.set(99.0);;
                            }
                        }
                    } else {
                        if (p_6828.k_.get() == 2.0) {
                            {  let t14 = p_6828.y_.get(); let t15 = (t14 + ((28.0 + (p_6828.z_.get() * 10.0)) * dt_6823)); p_6828.y_.set(t15);  };
                            {  let t16 = p_6828.x_.get(); let t17 = (t16 + ((4.0 + (WI_6826 * 8.0)) * dt_6823)); p_6828.x_.set(t17);  };
                        } else {
                            {  let t18 = p_6828.y_.get(); let t19 = (t18 + (((6.0 + (p_6828.z_.get() * 5.0)) + (16.0 * w_6824.get(11))) * dt_6823)); p_6828.y_.set(t19);  };
                            {  let t20 = p_6828.x_.get(); let t21 = (t20 + ((((m::sin(((S_6821.d[5].get() * 0.9) + (i_6827 as f64))) * 2.2) + 1.5) + (62.0 * w_6824.get(11))) * dt_6823)); p_6828.x_.set(t21);  };
                        }
                    }
                }
                if ((((p_6828.y_.get() >= p_6828.g_.get()) && (p_6828.k_.get() != 1.0)) || (p_6828.y_.get() > 64.0)) || (p_6828.x_.get() > 134.0)) {
                    if (((p_6828.k_.get() == 0.0) && ((i_6827 % 2) == 0)) && (p_6828.y_.get() < 64.0)) {
                        self.f_splash_965_1(&S_6821, p_6828.x_.get(), p_6828.g_.get());
                    }
                    p_6828.on_.set(((if (i_6827 < n_6822) { 1 } else { 0 }) as f64));;
                    if tr(p_6828.on_.get()) {
                        self.f_newDrop_963(&S_6821, &p_6828, i_6827, kind_6829, (-2.0 - (self.f_hsh_84_1(((i_6827 as f64) + S_6821.d[5].get())) * 8.0)));
                        if (w_6824.get(11) > 0.5) {
                            {  let t22 = (self.f_hsh_84_1((((i_6827 as f64) * 2.1) + S_6821.d[5].get())) * 56.0); p_6828.y_.set(t22); };
                            p_6828.x_.set((-3.0 - (p_6828.z_.get() * 20.0)));;
                        }
                    }
                }
            }
            i_6827 = i_6827 + 1;
        }
    }

    fn f_fallPx_967(&self, S_6845: &R<S6>, c_6846: &R<S23>, w_6847: &Ta<f64>, WI_6848: f64) {
        let mut i_6849: i64 = 0;
        let mut p_6850: R<S18> = <R<S18>>::u();
        let mut x_6851: f64 = f64::NAN;
        let mut y_6852: f64 = f64::NAN;
        let mut j_6853: f64 = f64::NAN;
        let mut L_6854: f64 = f64::NAN;
        let mut j_2_9728: i64 = 0;
        i_6849 = 0;;
        'l1: while (i_6849 < 180) {
            'c1: {
                p_6850 = S_6845.pp_.r().get(i_6849);;
                if (!tr(p_6850.on_.get()) || (p_6850.y_.get() < -5.0)) {
                    break 'c1;
                }
                x_6851 = p_6850.x_.get();;
                y_6852 = p_6850.y_.get();;
                j_6853 = (if ((x_6851 < 62.0) && (y_6852 < 18.0)) { 0.5 } else { 1.0 });;
                if (p_6850.k_.get() == 0.0) {
                    L_6854 = (((if (p_6850.z_.get() > 0.4) { 3 } else { 2 }) as f64) + (w_6847.get(6) * 3.0));;
                    j_2_9728 = 0;;
                    'l2: while ((j_2_9728 as f64) < L_6854) {
                        self.f_bl_912_2((x_6851 - (((j_2_9728 as f64) * WI_6848) * 0.4)), (y_6852 - (j_2_9728 as f64)), &c_6846.rn_.get(), ((if ((x_6851 < 62.0) && (y_6852 < 18.0)) { 0.4 } else { 0.78 }) * (if (p_6850.z_.get() > 0.4) { 1.0 } else { 0.6 })));
                        j_2_9728 = j_2_9728 + 1;
                    }
                } else {
                    if (p_6850.k_.get() == 1.0) {
                        self.f_bl_912_2(x_6851, y_6852, &c_6846.wh_.get(), j_6853);
                        if (p_6850.z_.get() > 0.3) {
                            self.f_bl_912_2((x_6851 + 1.0), y_6852, &c_6846.hs_.get(), j_6853);
                            self.f_bl_912_2(x_6851, (y_6852 + 1.0), &c_6846.hs_.get(), j_6853);
                        }
                    } else {
                        if (p_6850.k_.get() == 2.0) {
                            if ((i_6849 % 3) != 0) {
                                self.f_bl_912_2(x_6851, y_6852, &c_6846.rn_.get(), (0.8 * j_6853));
                                self.f_bl_912_2(x_6851, (y_6852 - 1.0), &c_6846.rn_.get(), (0.6 * j_6853));
                            } else {
                                self.f_bl_912_2(x_6851, y_6852, &c_6846.wh_.get(), j_6853);
                                self.f_bl_912_2((x_6851 + 1.0), y_6852, &c_6846.wh_.get(), (0.8 * j_6853));
                            }
                        } else {
                            self.f_bl_912_2(x_6851, y_6852, &c_6846.wh_.get(), j_6853);
                            if (w_6847.get(11) > 0.5) {
                                self.f_bl_912_2((x_6851 - 1.0), y_6852, &c_6846.wh_.get(), (j_6853 * 0.6));
                                self.f_bl_912_2((x_6851 - 2.0), y_6852, &c_6846.wh_.get(), (j_6853 * 0.3));
                            } else {
                                if (p_6850.z_.get() > 0.55) {
                                    self.f_bl_912_2((x_6851 + 1.0), y_6852, &c_6846.wh_.get(), j_6853);
                                    self.f_bl_912_2(x_6851, (y_6852 + 1.0), &c_6846.wh_.get(), j_6853);
                                    self.f_bl_912_2((x_6851 + 1.0), (y_6852 + 1.0), &c_6846.wh_.get(), (j_6853 * 0.8));
                                }
                            }
                        }
                    }
                }
            }
            i_6849 = i_6849 + 1;
        }
    }

    fn f_anon_983(&self, c_6977: &R<S7>, o_6978: &R<S0>) {
        let mut k_6979: R<S10> = <R<S10>>::u();
        let mut S_6980: R<S6> = <R<S6>>::u();
        let mut first_6981: bool = false;
        let mut dt_6982: f64 = f64::NAN;
        let mut i_6983: i64 = 0;
        let mut j_6984: f64 = f64::NAN;
        let mut q_6985: f64 = f64::NAN;
        let mut a_6986: f64 = f64::NAN;
        let mut x_6987: i64 = 0;
        let mut y_6988: i64 = 0;
        let mut r_6989: Arr<f64> = <Arr<f64>>::u();
        let mut g_6990: Arr<f64> = <Arr<f64>>::u();
        let mut sc_6992: f64 = f64::NAN;
        let mut w_6993: Ta<f64> = <Ta<f64>>::u();
        let mut wg_6994: Ta<f64> = <Ta<f64>>::u();
        let mut v_6995: Ta<f64> = <Ta<f64>>::u();
        let mut D_6996: f64 = f64::NAN;
        let mut U_6997: f64 = f64::NAN;
        let mut N_6998: f64 = f64::NAN;
        let mut dark_6999: f64 = f64::NAN;
        let mut late_7000: bool = false;
        let mut P_7001: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut ct_7002: Arr<f64> = <Arr<f64>>::u();
        let mut cm_7003: Arr<f64> = <Arr<f64>>::u();
        let mut cl_7004: Arr<f64> = <Arr<f64>>::u();
        let mut gl_7005: Arr<f64> = <Arr<f64>>::u();
        let mut gd_7006: Arr<f64> = <Arr<f64>>::u();
        let mut ca_7007: Arr<f64> = <Arr<f64>>::u();
        let mut cb_7008: Arr<f64> = <Arr<f64>>::u();
        let mut ov_7009: f64 = f64::NAN;
        let mut ve_7010: f64 = f64::NAN;
        let mut sun_7011: f64 = f64::NAN;
        let mut sto_7012: f64 = f64::NAN;
        let mut fog_7013: f64 = f64::NAN;
        let mut elc_7014: f64 = f64::NAN;
        let mut snow_7016: f64 = f64::NAN;
        let mut slu_7017: f64 = f64::NAN;
        let mut hail_7018: f64 = f64::NAN;
        let mut flood_7019: f64 = f64::NAN;
        let mut liq_7020: f64 = f64::NAN;
        let mut ice_7021: f64 = f64::NAN;
        let mut wet_7022: f64 = f64::NAN;
        let mut beam_7023: f64 = f64::NAN;
        let mut wind_7024: f64 = f64::NAN;
        let mut L_7025: [f64; 3] = <[f64; 3]>::u();
        let mut fla_7026: f64 = f64::NAN;
        let mut core_7027: f64 = f64::NAN;
        let mut fl_7028: f64 = f64::NAN;
        let mut sk_7029: Ta<f32> = <Ta<f32>>::u();
        let mut dk_7030: Arr<f64> = <Arr<f64>>::u();
        let mut veil_7031: Arr<f64> = <Arr<f64>>::u();
        let mut lt_7032: Ta<f32> = <Ta<f32>>::u();
        let mut hv_7033: [f64; 2] = <[f64; 2]>::u();
        let mut hz_7034: Arr<f64> = <Arr<f64>>::u();
        let mut fr_7035: Arr<f64> = <Arr<f64>>::u();
        let mut G_7036: R<S11> = <R<S11>>::u();
        let mut st1_7037: Arr<f64> = <Arr<f64>>::u();
        let mut st2_7038: Arr<f64> = <Arr<f64>>::u();
        let mut gp_7039: f64 = f64::NAN;
        let mut er_7040: f64 = f64::NAN;
        let mut ej_7041: f64 = f64::NAN;
        let mut rum_7042: f64 = f64::NAN;
        let mut sh_7043: f64 = f64::NAN;
        let mut le_7044: f64 = f64::NAN;
        let mut i_2_9781: i64 = 0;
        let mut i_3_9782: i64 = 0;
        let mut i_4_9783: i64 = 0;
        let mut i_5_9784: i64 = 0;
        let mut i_6_9785: i64 = 0;
        let mut i_7_9786: i64 = 0;
        let mut i_8_9787: i64 = 0;
        let mut i_9_9788: i64 = 0;
        let mut i_10_9789: i64 = 0;
        let mut i_11_9790: i64 = 0;
        let mut y_2_9791: i64 = 0;
        let mut y_3_9792: f64 = f64::NAN;
        let mut y_4_9793: i64 = 0;
        let mut y_5_9794: i64 = 0;
        let mut y_6_9795: i64 = 0;
        let mut y_7_9796: i64 = 0;
        let mut a_3_9798: f64 = f64::NAN;
        let mut a_4_9799: f64 = f64::NAN;
        let mut a_5_9800: f64 = f64::NAN;
        let mut a_6_9801: i64 = 0;
        let mut a_7_9802: f64 = f64::NAN;
        let mut a_8_9803: f64 = f64::NAN;
        let mut a_9_9804: f64 = f64::NAN;
        let mut a_10_9805: f64 = f64::NAN;
        let mut a_11_9806: f64 = f64::NAN;
        let mut q_3_9808: f64 = f64::NAN;
        let mut q_4_9809: Arr<f64> = <Arr<f64>>::u();
        let mut q_5_9810: R<S12> = <R<S12>>::u();
        let mut q_6_9811: Arr<f64> = <Arr<f64>>::u();
        let mut q_7_9812: Arr<f64> = <Arr<f64>>::u();
        let mut q_8_9813: f64 = f64::NAN;
        let mut q_9_9814: f64 = f64::NAN;
        let mut q_10_9815: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_11_9816: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_12_9817: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_13_9818: Arr<f64> = <Arr<f64>>::u();
        let mut q_14_9819: Arr<f64> = <Arr<f64>>::u();
        let mut q_15_9820: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut q_16_9821: f64 = f64::NAN;
        let mut L_2_9822: [f64; 3] = <[f64; 3]>::u();
        let mut r_3_9824: Arr<f64> = <Arr<f64>>::u();
        let mut r_4_9825: Arr<f64> = <Arr<f64>>::u();
        let mut r_5_9826: f64 = f64::NAN;
        let mut r_6_9827: Arr<f64> = <Arr<f64>>::u();
        let mut j_3_9829: i64 = 0;
        let mut j_4_9830: i64 = 0;
        let mut j_5_9831: i64 = 0;
        let mut j_6_9832: f64 = f64::NAN;
        let mut j_7_9833: f64 = f64::NAN;
        let mut lt_2_9834: Ta<f32> = <Ta<f32>>::u();
        let mut x_3_9836: i64 = 0;
        let mut g_2_9837: Arr<f64> = <Arr<f64>>::u();
        k_6979 = self.f_wk_88(&c_6977, &o_6978);
        S_6980 = c_6977.st_.r().sp_ring2_.get();
        first_6981 = !S_6980.clone().some();
        dt_6982 = k_6979.dt_.get();
        if !S_6980.clone().some() {
            S_6980 = { let t0 = c_6977.st_.get(); let t1 = R::new(S6 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), star_: JC::new(<Arr<R<S12>>>::u()), nz_: JC::new(<Ta<f32>>::u()), g1_: JC::new(<Ta<f32>>::u()), oc_: JC::new(<Arr<Ta<f32>>>::u()), fn__: JC::new(<Ta<f32>>::u()), tx_: JC::new(<Ta<u8>>::u()), gi_: JC::new(<Ta<i32>>::u()), gx_: JC::new(<Ta<f32>>::u()), ga_: JC::new(<Ta<f32>>::u()), gt_: JC::new(<Ta<i32>>::u()), gl_: JC::new(<Ta<i32>>::u()), gs_: JC::new(<Ta<u8>>::u()), ri_: JC::new(<Ta<i32>>::u()), rb_: JC::new(<Ta<u8>>::u()), ra_: JC::new(<Ta<f32>>::u()), rt_: JC::new(<Ta<i32>>::u()), rf_: JC::new(<Ta<i32>>::u()), rx_: JC::new(<Ta<f32>>::u()), rz_: JC::new(<Ta<f32>>::u()), rs_: JC::new(<Ta<f32>>::u()), rd_: JC::new(<Ta<u8>>::u()), pt_: JC::new(<Ta<u8>>::u()), cr_: JC::new(<Ta<u8>>::u()), so_: JC::new(<Ta<f32>>::u()), hp_: JC::new(<Ta<f32>>::u()), dn_: JC::new(<Ta<f32>>::u()), mid_: JC::new(<R<S16>>::u()), near_: JC::new(<R<S16>>::u()), sm_: JC::new(<R<S16>>::u()), cu_: JC::new(<Arr<R<S17>>>::u()), ht_: JC::new(<Ta<f64>>::u()), v_: JC::new(<Ta<f64>>::u()), vg_: JC::new(<Ta<f64>>::u()), pr_: JC::new(<Ta<f64>>::u()), w_: JC::new(<Ta<f64>>::u()), wg_: JC::new(<Ta<f64>>::u()), dw_: JC::new(<Ta<f64>>::u()), pc_: JC::new(<Arr<Arr<f64>>>::u()), sk_: JC::new(<Ta<f32>>::u()), lv_: JC::new(<Arr<Arr<f64>>>::u()), al_: JC::new(<Ta<f32>>::u()), lutG_: JC::new(<Ta<f32>>::u()), lutR_: JC::new(<Ta<f32>>::u()), L_: Cell::new(<[f64; 3]>::u()), rl_: JC::new(<Ta<f32>>::u()), rr_: JC::new(<Ta<f32>>::u()), trk_: JC::new(<Ta<f32>>::u()), GC_: JC::new(<R<S11>>::u()), pp_: JC::new(<Arr<R<S18>>>::u()), rg_: JC::new(<Arr<Arr<f64>>>::u()), gt2_: JC::new(<Arr<Arr<f64>>>::u()), cx_: JC::new(<Arr<f64>>::u()), sl_: JC::new(<Arr<f64>>::u()), fall_: JC::new(<Arr<Arr<f64>>>::u()) }); t0.sp_ring2_.set(t1.clone()); t1 };;
            self.f_build_935(&S_6980);
        }
        sc_6992 = (if (o_6978.page_.get().some() && !((self.g_IX_6146.dg(o_6978.page_.get())).is_nan())) { self.g_IX_6146.dg(o_6978.page_.get()) } else { ((if (k_6979.wx_.get() == Sym(136)) { (if (k_6979.wind_.get() > ((if (S_6980.d[2].get() == 2.0) { 16 } else { 20 }) as f64)) { 2 } else { 0 }) } else { (if (k_6979.wx_.get() == Sym(137)) { 3 } else { (if (k_6979.wx_.get() == Sym(133)) { 5 } else { (if (k_6979.wx_.get() == Sym(135)) { 9 } else { 11 }) }) }) }) as f64) });
        if first_6981 {
            self.f_init_972(&S_6980, sc_6992, &k_6979);
        }
        if !same(S_6980.d[2].get(), sc_6992) {
            S_6980.d[2].set(sc_6992);;
            S_6980.d[3].set(0.0);;
        }
        {  let t2 = S_6980.d[3].get(); let t3 = (t2 + dt_6982); S_6980.d[3].set(t3);  };
        {  let t4 = S_6980.d[5].get(); let t5 = (t4 + dt_6982); S_6980.d[5].set(t5);  };
        {  let t6 = S_6980.d[4].get(); let t7 = (t6 + self.f_clamp_2_4((k_6979.el_.get() - S_6980.d[4].get()), ((-0.06) * dt_6982), (0.06 * dt_6982))); S_6980.d[4].set(t7);  };
        k_6979.el_.set(S_6980.d[4].get());;
        self.f_weigh_973(&S_6980, sc_6992, dt_6982);
        w_6993 = S_6980.w_.get();
        wg_6994 = S_6980.wg_.get();
        v_6995 = S_6980.v_.get();
        D_6996 = self.f_num3_616(&k_6979, 1, 0.0, 0);
        U_6997 = self.f_num3_616(&k_6979, 0, 1.0, 0);
        N_6998 = self.f_num3_616(&k_6979, 0, 0.0, 1);
        dark_6999 = m::min(1.0, (U_6997 + N_6998));
        late_7000 = ((S_6980.d[3].get() > 5.0) || first_6981);
        P_7001 = S_6980.pc_.get();
        S_6980.dw_.r().set(0, D_6996);;
        S_6980.dw_.r().set(1, U_6997);;
        S_6980.dw_.r().set(2, N_6998);;
        i_6983 = 0;;
        'l1: while (i_6983 < 7) {
            self.f_tone_974(&S_6980, i_6983, &(if ((i_6983 == 3) || (i_6983 == 4)) { wg_6994.clone() } else { w_6993.clone() }), &P_7001.get(i_6983));
            i_6983 = i_6983 + 1;
        }
        ct_7002 = P_7001.get(0);
        cm_7003 = P_7001.get(1);
        cl_7004 = P_7001.get(2);
        gl_7005 = P_7001.get(3);
        gd_7006 = P_7001.get(4);
        ca_7007 = P_7001.get(5);
        cb_7008 = P_7001.get(6);
        ov_7009 = self.f_val_975(&self.g_OV_6148, &w_6993);
        ve_7010 = self.f_val_975(&self.g_VE_6149, &w_6993);
        sun_7011 = self.f_val_975(&self.g_SV_6150, &w_6993);
        sto_7012 = self.f_smooth01_150_0(v_6995.get(11), 0, 1);
        fog_7013 = self.f_smooth01_150_0(v_6995.get(4), 0, 1);
        elc_7014 = self.f_smooth01_150_0(v_6995.get(10), 0, 1);
        snow_7016 = self.f_eas_984(Sym(135), ((if ((sc_6992 == 9.0) && (S_6980.d[3].get() > 4.0)) { 1 } else { 0 }) as f64), 13, 12, &S_6980, first_6981, dt_6982);
        slu_7017 = self.f_eas_984(Sym(138), ((if ((sc_6992 == 8.0) && late_7000) { 1 } else { 0 }) as f64), 10, 9, &S_6980, first_6981, dt_6982);
        hail_7018 = self.f_eas_984(Sym(139), ((if ((sc_6992 == 7.0) && late_7000) { 1 } else { 0 }) as f64), 12, 10, &S_6980, first_6981, dt_6982);
        flood_7019 = self.f_eas_984(Sym(140), (if late_7000 { (if (sc_6992 == 6.0) { 1.0 } else { (if (sc_6992 == 5.0) { 0.3 } else { 0.0 }) }) } else { { let t8 = S_6980.d[24].get(); if tr(t8) { t8 } else { 0.0 } } }), 14, 15, &S_6980, first_6981, dt_6982);
        liq_7020 = self.f_eas_984(Sym(141), (if late_7000 { (if ((sc_6992 == 5.0) || (sc_6992 == 6.0)) { 1.0 } else { (if (sc_6992 == 8.0) { 0.7 } else { 0.0 }) }) } else { { let t9 = S_6980.d[25].get(); if tr(t9) { t9 } else { 0.0 } } }), 9, 11, &S_6980, first_6981, dt_6982);
        ice_7021 = self.f_eas_984(Sym(142), ((if ((sc_6992 == 8.0) && late_7000) { 1 } else { 0 }) as f64), 12, 7, &S_6980, first_6981, dt_6982);
        wet_7022 = self.f_eas_984(Sym(143), (if late_7000 { (if (sc_6992 == 6.0) { 1.0 } else { (if (sc_6992 == 5.0) { 0.35 } else { 0.0 }) }) } else { { let t10 = S_6980.d[26].get(); if tr(t10) { t10 } else { 0.0 } } }), 9, 10, &S_6980, first_6981, dt_6982);
        beam_7023 = self.f_eas_984(Sym(144), ((if ((((dark_6999 > 0.4) || (sc_6992 == 4.0)) || (sc_6992 == 6.0)) || (sc_6992 == 11.0)) { 1 } else { 0 }) as f64), 3, 3, &S_6980, first_6981, dt_6982);
        wind_7024 = ((0.1 + (0.75 * w_6993.get(2))) + (1.3 * w_6993.get(11)));
        {  let t11 = S_6980.d[9].get(); let t12 = (t11 + (dt_6982 * ((4.0 + (26.0 * w_6993.get(2))) + (46.0 * w_6993.get(11))))); S_6980.d[9].set(t12);  };
        {  let t13 = S_6980.d[10].get(); let t14 = (t13 + (dt_6982 * ((4.0 + (8.0 * w_6993.get(5))) + (20.0 * w_6993.get(6))))); S_6980.d[10].set(t14);  };
        y_6988 = 45;;
        'l2: while (y_6988 < 64) {
            a_6986 = self.f_rivC_922(y_6988);;
            q_6985 = self.f_rivW_923(y_6988, flood_7019);;
            S_6980.rl_.r().set(y_6988, (a_6986 - q_6985));;
            S_6980.rr_.r().set(y_6988, (a_6986 + q_6985));;
            y_6988 = y_6988 + 1;
        }
        L_7025 = [((((-0.6) * D_6996) - (0.8 * U_6997)) - (0.8 * N_6998)), ((((-0.45) * D_6996) + (0.02 * U_6997)) - (0.12 * N_6998)), (((0.66 * D_6996) - (0.46 * U_6997)) - (0.68 * N_6998))];
        a_3_9798 = m::sqrt((((L_7025[0] * L_7025[0]) + (L_7025[1] * L_7025[1])) + (L_7025[2] * L_7025[2])));;
        L_2_9822 = [(L_7025[0] / a_3_9798), (L_7025[1] / a_3_9798), (L_7025[2] / a_3_9798)];;
        if (((m::abs((L_2_9822[0] - S_6980.L_.get()[0])) + m::abs((L_2_9822[1] - S_6980.L_.get()[1]))) + m::abs((L_2_9822[2] - S_6980.L_.get()[2]))) > 0.002) {
            S_6980.L_.set(L_2_9822);;
            self.f_relight_918(&S_6980, L_2_9822);
        }
        {  let t15 = S_6980.d[13].get(); let t16 = (t15 + dt_6982); S_6980.d[13].set(t16);  };
        if (S_6980.d[13].get() > 5.6) {
            S_6980.d[13].set(0.0);;
            S_6980.d[14].set(((S_6980.d[14].get() + 1.0) % 5.0));;
        }
        q_3_9808 = S_6980.d[13].get();;
        fla_7026 = ((self.f_smooth01_150_2(q_3_9808, 0.1, 0.7) * (1.0 - self.f_smooth01_150_3(q_3_9808, 1, 2.2))) + ((0.6 * self.f_smooth01_150_2(q_3_9808, 1.8, 2.4)) * (1.0 - self.f_smooth01_150_2(q_3_9808, 2.6, 3.8))));
        core_7027 = (self.f_smooth01_150_2(q_3_9808, 0.3, 0.6) * (1.0 - self.f_smooth01_150_2(q_3_9808, 0.9, 1.5)));
        fl_7028 = (fla_7026 * m::max(elc_7014, (0.5 * sto_7012)));
        sk_7029 = S_6980.sk_.get();
        y_2_9791 = 0;;
        'l3: while (y_2_9791 < (45 + 1)) {
            a_4_9799 = (((i64f(m::floor(((y_2_9791 as f64) / 3.0))) * 3) as f64) / 43.0);;
            if (a_4_9799 < 0.5) {
                q_4_9809 = ct_7002.clone();;
                r_6989 = cm_7003.clone();;
                a_4_9799 = (a_4_9799 * 2.0);;
            } else {
                q_4_9809 = cm_7003.clone();;
                r_6989 = cl_7004.clone();;
                a_4_9799 = m::min(1.0, ((a_4_9799 * 2.0) - 1.0));;
            }
            j_6984 = (fl_7028 * 14.0);;
            sk_7029.set((y_2_9791 * 3), m::min(255.0, ((q_4_9809.get(0) + ((r_6989.get(0) - q_4_9809.get(0)) * a_4_9799)) + j_6984)));;
            sk_7029.set(((y_2_9791 * 3) + 1), m::min(255.0, ((q_4_9809.get(1) + ((r_6989.get(1) - q_4_9809.get(1)) * a_4_9799)) + j_6984)));;
            sk_7029.set(((y_2_9791 * 3) + 2), m::min(255.0, ((q_4_9809.get(2) + ((r_6989.get(2) - q_4_9809.get(2)) * a_4_9799)) + j_6984)));;
            y_2_9791 = y_2_9791 + 1;
        }
        self.f_skyPx_938(&sk_7029);
        a_5_9800 = (self.f_val_975(&self.g_STV_6151, &w_6993) * (N_6998 + (0.3 * U_6997)));;
        if (a_5_9800 > 0.03) {
            i_2_9781 = 0;;
            'l4: while (i_2_9781 < S_6980.star_.r().len()) {
                q_5_9810 = S_6980.star_.r().get(i_2_9781);;
                self.f_bl_912_0(q_5_9810.x_.get(), q_5_9810.y_.get(), (if (q_5_9810.c_.get() > 0.7) { [255.0, 224.0, 176.0] } else { [232.0, 244.0, 255.0] }), (((a_5_9800 * (if ((q_5_9810.x_.get() < 62.0) && (q_5_9810.y_.get() < 18.0)) { 0.5 } else { 1.0 })) * q_5_9810.b_.get()) * (0.8 + (0.2 * m::sin(((S_6980.d[5].get() * 0.7) + q_5_9810.p_.get()))))));
                i_2_9781 = i_2_9781 + 1;
            }
        }
        dk_7030 = self.f_mx_909(&self.f_mx_909(&ct_7002, &Arr::<f64>::of(vec![92.0, 40.0, 104.0]), (0.45 * U_6997)), &Arr::<f64>::of(vec![44.0, 36.0, 104.0]), (0.5 * N_6998));
        veil_7031 = self.f_mx_909(&cm_7003, &cl_7004, 0.4);
        lt_7032 = S_6980.lutG_.get();
        hv_7033 = [((0.45 * U_6997) + (0.5 * N_6998)), 0.0];
        if (D_6996 > 0.02) {
            dk_7030 = self.f_mx_909(&dk_7030, &Arr::<f64>::of(vec![140.0, 84.0, 132.0]), (D_6996 * 0.8));;
        }
        i_3_9782 = 0;;
        'l5: while (i_3_9782 < 5) {
            q_6_9811 = self.f_tod3_976(&S_6980, &self.g_GC_6153, i_3_9782);;
            if (elc_7014 > 0.01) {
                q_6_9811 = self.f_mx_909(&q_6_9811, &self.f_mx_909(&self.g_GC_6153.at(3).get(i_3_9782), &q_6_9811, 0.25), (elc_7014 * ((0.9 * D_6996) + (0.55 * dark_6999))));;
            }
            j_3_9829 = 0;;
            'l6: while (j_3_9829 < 2) {
                r_3_9824 = (if (j_3_9829 != 0) { self.f_mx_909(&q_6_9811, &self.g_WHITE_6156, 0.2) } else { q_6_9811.clone() });;
                x_6987 = 0;;
                'l7: while (x_6987 < 7) {
                    g_6990 = self.f_mx_909(&self.f_mx_909(&dk_7030, &r_3_9824, 0.13), &r_3_9824, ((x_6987 as f64) / 6.0));;
                    g_2_9837 = self.f_mx_909(&g_6990, &veil_7031, ve_7010);;
                    a_6_9801 = ((((i_3_9782 * 2) + j_3_9829) * 21) + (x_6987 * 3));;
                    lt_7032.set(a_6_9801, g_2_9837.get(0));;
                    lt_7032.set((a_6_9801 + 1), g_2_9837.get(1));;
                    lt_7032.set((a_6_9801 + 2), g_2_9837.get(2));;
                    x_6987 = x_6987 + 1;
                }
                j_3_9829 = j_3_9829 + 1;
            }
            i_3_9782 = i_3_9782 + 1;
        }
        self.f_giantPx_939(&S_6980, &lt_7032, (S_6980.d[5].get() * 3.4), 1);
        if (elc_7014 > 0.02) {
            self.f_boltPx_959(&S_6980, S_6980.d[14].get(), (fla_7026 * elc_7014), [232.0, 214.0, 255.0], (core_7027 * elc_7014));
        } else {
            if ((N_6998 > 0.3) && (((sc_6992 == 0.0) || (sc_6992 == 2.0)) || (sc_6992 == 7.0))) {
                self.f_boltPx_959(&S_6980, S_6980.d[14].get(), ((fla_7026 * 0.35) * N_6998), [180.0, 170.0, 255.0], 0.0);
            }
        }
        lt_2_9834 = S_6980.lutR_.get();;
        i_4_9783 = 0;;
        'l8: while (i_4_9783 < 4) {
            q_7_9812 = self.f_mx_909(&self.f_tod3_976(&S_6980, &self.g_RC_6154, i_4_9783), &veil_7031, (ve_7010 * 0.9));;
            r_4_9825 = self.f_mx_909(&self.f_mx_909(&q_7_9812, &dk_7030, 0.72), &veil_7031, (ve_7010 * 0.5));;
            j_4_9830 = 0;;
            'l9: while (j_4_9830 < 3) {
                lt_2_9834.set(((i_4_9783 * 6) + j_4_9830), q_7_9812.get(j_4_9830));;
                lt_2_9834.set((((i_4_9783 * 6) + 3) + j_4_9830), r_4_9825.get(j_4_9830));;
                j_4_9830 = j_4_9830 + 1;
            }
            i_4_9783 = i_4_9783 + 1;
        }
        self.f_ringPx_940(&S_6980, &lt_2_9834, (S_6980.d[5].get() * 6.0), (1.0 - (0.35 * ve_7010)));
        self.f_moons_980(&S_6980, L_2_9822, &self.f_mx_909(&Arr::<f64>::of(vec![(((236.0 * D_6996) + (255.0 * U_6997)) + (246.0 * N_6998)), (((232.0 * D_6996) + (226.0 * U_6997)) + (250.0 * N_6998)), (((244.0 * D_6996) + (178.0 * U_6997)) + (255.0 * N_6998))]), &veil_7031, (ve_7010 * 0.3)), &self.f_mx_909(&Arr::<f64>::of(vec![(((126.0 * D_6996) + (122.0 * U_6997)) + (92.0 * N_6998)), (((124.0 * D_6996) + (90.0 * U_6997)) + (96.0 * N_6998)), (((158.0 * D_6996) + (118.0 * U_6997)) + (146.0 * N_6998))]), &veil_7031, (ve_7010 * 0.6)), &self.f_mx_909(&dk_7030, &Arr::<f64>::of(vec![60.0, 24.0, 60.0]), 0.4), (1.0 - (ve_7010 * 0.6)), N_6998);
        y_3_9792 = self.f_num3_616(&k_6979, (-14), 40.5, 62);;
        if (((sun_7011 > 0.02) && (y_3_9792 > -8.0)) && (y_3_9792 < 52.0)) {
            self.f_glow_620_0(25, y_3_9792, 30, &self.f_mx_909(&cl_7004, &Arr::<f64>::of(vec![255.0, 224.0, 150.0]), 0.5), ((sun_7011 * 0.75) * m::min(1.0, (U_6997 * 1.4))));
            self.f_aaDisc_622(25, y_3_9792, 4.6, &Arr::of(vec![255.0, 240.0, 184.0]), sun_7011);
            self.f_aaDisc_622(25, y_3_9792, 3.2, &Arr::of(vec![255.0, 255.0, 232.0]), sun_7011);
        }
        if ((((S_6980.d[5].get() % 19.0) < 1.3) && (dark_6999 > 0.2)) && (ov_7009 < 0.4)) {
            q_8_9813 = ((S_6980.d[5].get() % 19.0) / 1.3);;
            j_5_9831 = (i64f(m::floor((S_6980.d[5].get() / 19.0))) % 3);;
            i_5_9784 = 0;;
            'l10: while (i_5_9784 < 13) {
                a_7_9802 = (q_8_9813 - ((i_5_9784 as f64) * 0.022));;
                if (a_7_9802 > 0.0) {
                    self.f_bl_912_2((vg(&([70.0, 104.0, 88.0]), j_5_9831) + (a_7_9802 * 38.0)), (vg(&([2.0, 4.0, 3.0]), j_5_9831) + (a_7_9802 * 17.0)), &self.g_WHITE_6156, (((1.0 - ((i_5_9784 as f64) / 13.0)) * dark_6999) * m::sin((m::min(1.0, (q_8_9813 * 1.05)) * 3.141592653589793))));
                }
                i_5_9784 = i_5_9784 + 1;
            }
        }
        if (ov_7009 > 0.01) {
            {  let t17 = S_6980.d[11].get(); let t18 = (t17 + (dt_6982 * (1.6 + (5.0 * w_6993.get(2))))); S_6980.d[11].set(t18);  };
            i_6_9785 = 0;;
            'l11: while (i_6_9785 < 5) {
                { let t19 = S_6980.lv_.get(); let t20 = i_6_9785; let t21 = self.f_mx_909(&cb_7008, &ca_7007, ((i_6_9785 as f64) / 4.0)); t19.set(t20, t21); };
                i_6_9785 = i_6_9785 + 1;
            }
            q_9_9814 = ((w_6993.get(3) + w_6993.get(5)) + 0.000001);;
            a_8_9803 = (w_6993.get(4) + w_6993.get(8));;
            r_5_9826 = ((w_6993.get(6) + w_6993.get(9)) + w_6993.get(11));;
            j_6_9832 = ((q_9_9814 + a_8_9803) + r_5_9826);;
            self.f_overPx_946(&S_6980.oc_.get(), (q_9_9814 / j_6_9832), (a_8_9803 / j_6_9832), (r_5_9826 / j_6_9832), &S_6980.lv_.get(), (i32f(S_6980.d[11].get()) | i32i(0)), (ov_7009 * 1.08), ((30.0 + (22.0 * (w_6993.get(6) + w_6993.get(8)))) + (6.0 * w_6993.get(3))));
        }
        if (sto_7012 > 0.01) {
            self.f_auroraPx_948(&S_6980, (self.f_smooth01_150_4(v_6995.get(11), 0.3, 1) * ((0.8 * D_6996) + dark_6999)), 34);
            {  let t22 = S_6980.d[12].get(); let t23 = (t22 + (dt_6982 * 6.0)); S_6980.d[12].set(t23);  };
            r_6_9827 = self.f_mx_909(&cb_7008, &ca_7007, 0.3);;
            q_10_9815 = Arr::<Arr<f64>>::of(vec![cb_7008.clone(), r_6_9827.clone(), self.f_mx_909(&cb_7008, &ca_7007, 0.6), self.f_mx_909(&r_6_9827, &Arr::<f64>::of(vec![70.0, 200.0, 170.0]), 0.22), self.f_mx_909(&r_6_9827, &Arr::<f64>::of(vec![130.0, 255.0, 210.0]), (((0.42 * v_6995.get(11)) * v_6995.get(11)) * v_6995.get(11)))]);;
            self.f_wallPx_947(&S_6980.oc_.r().get(0), &S_6980.g1_.get(), &S_6980.nz_.get(), &q_10_9815, sto_7012, (i32f(S_6980.d[12].get()) | i32i(0)), f64::NAN, f64::NAN);
        }
        self.f_clouds_977(&S_6980, sc_6992, dt_6982, first_6981);
        if (S_6980.d[8].get() > 0.0) {
            q_11_9816 = Arr::<Arr<f64>>::of(vec![self.g_ZERO_6157.clone(), self.f_mx_909(&ca_7007, &self.g_WHITE_6156, (0.6 * D_6996)), self.f_mx_909(&ca_7007, &cb_7008, 0.4), self.f_mx_909(&cb_7008, &cl_7004, (0.4 * U_6997))]);;
            if (U_6997 > 0.05) {
                {  let t24 = self.f_mx_909(&q_11_9816.get(1), &Arr::<f64>::of(vec![255.0, 176.0, 132.0]), (U_6997 * 0.6)); q_11_9816.set(1, t24); };
                {  let t25 = self.f_mx_909(&q_11_9816.get(3), &Arr::<f64>::of(vec![255.0, 206.0, 140.0]), (U_6997 * 0.45)); q_11_9816.set(3, t25); };
            }
            i_7_9786 = 2;;
            'l12: while (i_7_9786 >= 0) {
                if (S_6980.cx_.r().get(i_7_9786) > -44.0) {
                    self.f_cloudPx_949(&S_6980.cu_.r().get(i_7_9786), S_6980.cx_.r().get(i_7_9786), vg(&self.g_CY_6183, i_7_9786), &q_11_9816);
                }
                i_7_9786 = i_7_9786 - 1;
            }
        }
        hz_7034 = self.f_mx_909(&cl_7004, &gl_7005, 0.35);
        fr_7035 = self.f_mx_909(&gl_7005, &self.g_WHITE_6156, ((0.3 * D_6996) + (0.1 * N_6998)));
        G_7036 = S_6980.GC_.get();
        st1_7037 = self.f_mx_909(&self.f_mx_909(&cl_7004, &self.g_WHITE_6156, ((0.75 * D_6996) + (0.4 * dark_6999))), &ca_7007, 0.15);
        st2_7038 = self.f_mx_909(&st1_7037, &self.f_mx_909(&cm_7003, &gd_7006, 0.3), 0.36);
        if (U_6997 > 0.05) {
            st1_7037 = self.f_mx_909(&st1_7037, &Arr::<f64>::of(vec![255.0, 214.0, 168.0]), ((0.5 * U_6997) * m::max(0.3, sun_7011)));;
            st2_7038 = self.f_mx_909(&st2_7038, &Arr::<f64>::of(vec![150.0, 92.0, 140.0]), (0.4 * U_6997));;
        }
        q_12_9817 = Arr::<Arr<f64>>::of(vec![self.g_ZERO_6157.clone(), self.f_mx_909(&gl_7005, &hz_7034, 0.2), self.f_mx_909(&self.f_mx_909(&gl_7005, &gd_7006, 0.55), &hz_7034, 0.2), fr_7035.clone(), self.g_ZERO_6157.clone(), self.f_mx_909(&gl_7005, &hz_7034, 0.62), self.f_mx_909(&self.f_mx_909(&gl_7005, &gd_7006, 0.4), &hz_7034, 0.6), self.f_mx_909(&fr_7035, &hz_7034, 0.5)]);;
        if (snow_7016 > 0.02) {
            i_8_9787 = 1;;
            'l13: while (i_8_9787 < 8) {
                if (i_8_9787 != 4) {
                    { let t26 = i_8_9787; let t27 = self.f_mx_909(&q_12_9817.get(i_8_9787), &self.g_WHITE_6156, ((snow_7016 * (if ((i_8_9787 % 4) == 2) { 0.25 } else { 0.55 })) * (0.5 + (0.5 * D_6996)))); q_12_9817.set(t26, t27); };
                }
                i_8_9787 = i_8_9787 + 1;
            }
        }
        self.f_ridgePx_950(&S_6980, &q_12_9817);
        gp_7039 = (S_6980.d[5].get() % 15.0);
        er_7040 = (self.f_smooth01_150_2(gp_7039, 1.2, 3.2) * (1.0 - self.f_smooth01_150_2(gp_7039, 10.4, 11.4)));
        ej_7041 = (er_7040 * (1.0 - self.f_smooth01_150_3(gp_7039, 6, 8.5)));
        rum_7042 = (0.6 + (0.3 * m::sin((S_6980.d[5].get() * 1.9))));
        sh_7043 = (1.0 - (0.35 * sto_7012));
        le_7044 = (wind_7024 * 22.0);
        self.f_plume_957(&S_6980, 91, 46, (9.0 + (2.0 * m::sin((S_6980.d[5].get() * 0.7)))), 1.0, 3.5, (le_7044 * 0.4), 0.75, &st1_7037, &st2_7038, 30, 26);
        self.f_plume_957(&S_6980, 30, 45, (7.0 + (2.0 * m::sin(((S_6980.d[5].get() * 0.9) + 2.0)))), 1.0, 3.0, (le_7044 * 0.3), 0.7, &st1_7037, &st2_7038, 90, 26);
        self.f_plume_957(&S_6980, 69, 48, ((9.0 * rum_7042) + 5.0), 1.3, 3.4, (le_7044 * 0.35), 0.85, &st1_7037, &st2_7038, 0, 40);
        self.f_geyser_958(&S_6980, (er_7040 * sh_7043), (gp_7039 - 1.4), wind_7024, 0.95, &self.f_mx_909(&st1_7037, &self.g_WHITE_6156, ((0.35 * D_6996) + (0.2 * dark_6999))), &st2_7038);
        if (fog_7013 > 0.02) {
            y_4_9793 = 0;;
            'l14: while (y_4_9793 < 64) {
                { let t28 = S_6980.al_.get(); let t29 = y_4_9793; let t30 = (fog_7013 * self.f_clamp_2_2((((y_4_9793 - 14) as f64) * 0.032), 0, 0.75)); t28.set(t29, t30); };
                y_4_9793 = y_4_9793 + 1;
            }
            self.f_mistPx_951(&S_6980.oc_.r().get(1), &self.f_mx_909(&hz_7034, &self.g_WHITE_6156, (0.12 * D_6996)), &S_6980.al_.get(), 14, (45 + 1), (i32f((S_6980.d[5].get() * 3.0)) | i32i(0)));
        }
        q_13_9818 = self.f_mx_909(&gl_7005, &self.g_WHITE_6156, ((0.62 * D_6996) + (0.2 * N_6998)));;
        {  let t31 = Arr::<Arr<f64>>::of(vec![self.f_mx_909(&gl_7005, &q_13_9818, 0.45), self.f_mx_909(&gl_7005, &gd_7006, 0.12), self.f_mx_909(&gl_7005, &q_13_9818, 0.9)]); G_7036.g_.set(t31); };
        {  let t32 = self.f_mx_909(&gd_7006, &Arr::<f64>::of(vec![40.0, 70.0, 140.0]), 0.4); G_7036.ck_.set(t32); };
        {  let t33 = self.f_mx_909(&gl_7005, &self.g_WHITE_6156, ((0.7 * D_6996) + (0.35 * dark_6999))); G_7036.lip_.set(t33); };
        {  let t34 = self.f_mx_909(&hz_7034, &gl_7005, 0.4); G_7036.far_.set(t34); };
        G_7036.snow_.set(snow_7016);;
        G_7036.slu_.set(slu_7017);;
        G_7036.hail_.set(hail_7018);;
        G_7036.run_.set(m::max(wet_7022, (liq_7020 * 0.8)));;
        {  let t35 = self.f_mx_909(&self.f_mx_909(&cl_7004, &cm_7003, 0.4), &Arr::<f64>::of(vec![150.0, 240.0, 232.0]), 0.45); G_7036.rn_.set(t35); };
        G_7036.cg_.set(((((((0.16 * D_6996) + (0.3 * U_6997)) + (0.55 * N_6998)) * (1.0 - G_7036.run_.get())) * (1.0 - snow_7016)) + ((0.5 * sto_7012) * (0.6 + (0.4 * fla_7026)))));;
        if (G_7036.cg_.get() > 0.9) {
            G_7036.cg_.set(0.9);;
        }
        G_7036.roll_.set(((i32f((S_6980.d[10].get() * 2.0)) | i32i(0)) as f64));;
        {  let t36 = ((self.f_smooth01_150_2(v_6995.get(1), 0.1, 0.9) * (1.0 - (0.4 * N_6998))) + ((0.45 * (w_6993.get(0) + w_6993.get(2))) * D_6996)); G_7036.band_.set(t36); };
        G_7036.path_.set(((U_6997 * sun_7011) * 0.85));;
        {  let t37 = self.f_mx_909(&cl_7004, &Arr::<f64>::of(vec![255.0, 226.0, 150.0]), 0.45); G_7036.sun_.set(t37); };
        {  let t38 = self.f_mx_909(&gl_7005, &self.g_WHITE_6156, ((0.9 * D_6996) + (0.62 * dark_6999))); G_7036.wh_.set(t38); };
        {  let t39 = self.f_mx_909(&self.f_mx_909(&gl_7005, &Arr::<f64>::of(vec![136.0, 170.0, 220.0]), 0.5), &self.g_WHITE_6156, 0.2); G_7036.hs_.set(t39); };
        {  let t40 = self.f_mx_909(&gl_7005, &Arr::<f64>::of(vec![214.0, 226.0, 238.0]), 0.5); G_7036.s1_.set(t40); };
        {  let t41 = self.f_mx_909(&gd_7006, &Arr::<f64>::of(vec![124.0, 140.0, 172.0]), 0.4); G_7036.s2_.set(t41); };
        {  let t42 = self.f_mx_909(&gl_7005, &self.g_WHITE_6156, (((0.6 * D_6996) + (0.42 * U_6997)) + (0.36 * N_6998))); G_7036.w1_.set(t42); };
        {  let t43 = self.f_mx_909(&G_7036.w1_.get(), &gd_7006, 0.2); G_7036.w3_.set(t43); };
        {  let t44 = self.f_mx_909(&G_7036.w1_.get(), &gd_7006, 0.44); G_7036.w2_.set(t44); };
        {  let t45 = self.f_mx_909(&self.f_mx_909(&gd_7006, &ct_7002, 0.45), &(if (D_6996 > 0.5) { Arr::<f64>::of(vec![120.0, 190.0, 220.0]) } else { Arr::<f64>::of(vec![40.0, 60.0, 130.0]) }), 0.45); G_7036.w_.set(t45); };
        if (liq_7020 > 0.01) {
            {  let t46 = self.f_mx_909(&G_7036.w_.get(), &self.f_mx_909(&self.f_mx_909(&cm_7003, &gd_7006, 0.3), &Arr::<f64>::of(vec![70.0, 176.0, 184.0]), 0.45), (liq_7020 * 0.8)); G_7036.w_.set(t46); };
        }
        {  let t47 = self.f_mx_909(&self.f_mx_909(&cl_7004, &self.g_WHITE_6156, 0.4), &cm_7003, 0.2); G_7036.lt_.set(t47); };
        G_7036.rf_.set(((0.82 - (0.2 * liq_7020)) - (0.22 * w_6993.get(6))));;
        G_7036.amp_.set((liq_7020 * (0.9 + (1.4 * w_6993.get(6)))));;
        G_7036.liq_.set(liq_7020);;
        G_7036.wv_.set((0.55 + (0.6 * w_6993.get(6))));;
        self.f_solidPx2_985(&S_6980, &S_6980.sm_.get(), &gl_7005, &gd_7006, &cl_7004, D_6996, U_6997, N_6998, snow_7016, fog_7013, &hz_7034, fl_7028, sto_7012, sun_7011);
        y_5_9794 = 45;;
        'l15: while (y_5_9794 < 64) {
            self.f_plainRow_952(&S_6980, &G_7036, y_5_9794);
            self.f_riverRow_954(&S_6980, &G_7036, y_5_9794);
            y_5_9794 = y_5_9794 + 1;
        }
        if (N_6998 > 0.05) {
            a_9_9804 = ((N_6998 * (1.0 - (ov_7009 * 0.6))) * 0.32);;
            self.f_glowEll_987(80, 53, 46, 11, &self.f_mx_909(&cl_7004, &self.g_WHITE_6156, 0.4), a_9_9804);
        }
        self.f_solidPx2_985(&S_6980, &S_6980.sm_.get(), &gl_7005, &gd_7006, &cl_7004, D_6996, U_6997, N_6998, snow_7016, fog_7013, &hz_7034, fl_7028, sto_7012, sun_7011);
        self.f_solidPx2_985(&S_6980, &S_6980.mid_.get(), &gl_7005, &gd_7006, &cl_7004, D_6996, U_6997, N_6998, snow_7016, (fog_7013 * 0.42), &hz_7034, fl_7028, sto_7012, sun_7011);
        self.f_glit_971(&S_6980, dt_6982, ej_7041, wind_7024, &G_7036.wh_.get());
        self.f_plume_957(&S_6980, 58, 56, (7.0 + (2.0 * m::sin(((S_6980.d[5].get() * 0.8) + 1.0)))), 0.8, 2.6, (le_7044 * 0.3), (0.55 * (1.0 - (0.6 * snow_7016))), &st1_7037, &st2_7038, 150, 24);
        self.f_drive_978(&S_6980, sc_6992, dt_6982, first_6981);
        x_3_9836 = 0;;
        'l16: while (x_3_9836 < 128) {
            S_6980.trk_.r().set(x_3_9836, m::max(0.0, (S_6980.trk_.r().get(x_3_9836) - (dt_6982 / 40.0))));;
            x_3_9836 = x_3_9836 + 1;
        }
        if (snow_7016 > 0.3) {
            { let t51 = S_6980.trk_.get(); let t52 = self.f_clamp_2_1(i64f(m::round(S_6980.d[17].get())), 0, 127); let t53 = { let t48 = S_6980.trk_.get(); let t49 = self.f_clamp_2_1(i64f(m::round((S_6980.d[17].get() - S_6980.d[19].get()))), 0, 127); let t50 = 1; t48.seti(t49, t50); t50 }; t51.seti(t52, t53); };
        }
        a_10_9805 = (((0.62 * D_6996) + (0.55 * U_6997)) + (0.55 * N_6998));;
        q_14_9819 = self.f_mx_909(&gd_7006, &cm_7003, 0.4);;
        q_15_9820 = Arr::<Arr<f64>>::of(vec![self.f_mx_909(&q_14_9819, &Arr::<f64>::of(vec![255.0, 250.0, 240.0]), (a_10_9805 + 0.12)), self.f_mx_909(&q_14_9819, &Arr::<f64>::of(vec![240.0, 150.0, 92.0]), a_10_9805), self.f_mx_909(&q_14_9819, &Arr::<f64>::of(vec![44.0, 88.0, 184.0]), a_10_9805), self.f_mx_909(&q_14_9819, &Arr::<f64>::of(vec![52.0, 44.0, 88.0]), 0.75), Arr::<f64>::of(vec![90.0, 200.0, 240.0]), self.f_mx_909(&q_14_9819, &Arr::<f64>::of(vec![190.0, 190.0, 216.0]), a_10_9805), self.f_mx_909(&q_14_9819, &Arr::<f64>::of(vec![104.0, 100.0, 150.0]), a_10_9805)]);;
        self.f_rover_960(&S_6980, S_6980.d[17].get(), 52, &q_15_9820, self.f_clamp_2_0(((m::sin((S_6980.d[5].get() * 2.6)) * 2.0) - 0.7), 0, 1), (beam_7023 * (((0.25 * D_6996) + (0.75 * dark_6999)) + (0.4 * fog_7013))), D_6996, snow_7016, &G_7036.w1_.get());
        if (fog_7013 > 0.02) {
            y_6_9795 = 0;;
            'l17: while (y_6_9795 < 64) {
                S_6980.al_.r().set(y_6_9795, (fog_7013 * (if (y_6_9795 < 30) { 0.12 } else { (if (y_6_9795 < 50) { (0.12 + (((y_6_9795 - 30) as f64) * 0.024)) } else { 0.5 }) })));;
                y_6_9795 = y_6_9795 + 1;
            }
            self.f_mistPx_951(&S_6980.oc_.r().get(2), &self.f_mx_909(&hz_7034, &self.g_WHITE_6156, ((0.2 * D_6996) + (0.06 * dark_6999))), &S_6980.al_.get(), 22, 64, (i32f((S_6980.d[5].get() * 5.0)) | i32i(0)));
        }
        if (wet_7022 > 0.02) {
            self.f_spouts_969(&S_6980, (wet_7022 * 1.1), &G_7036.wh_.get(), &G_7036.rn_.get(), self.f_smooth01_150_4(wet_7022, 0.5, 1));
        }
        if (ice_7021 > 0.03) {
            self.f_icicles_970(&S_6980, ice_7021, &self.f_mx_909(&G_7036.s1_.get(), &self.g_WHITE_6156, 0.4), &self.f_mx_909(&G_7036.rn_.get(), &self.g_WHITE_6156, 0.3));
        }
        if ((v_6995.get(2) > 0.02) || (sto_7012 > 0.02)) {
            self.f_driftPx_968(&S_6980, (m::max(v_6995.get(2), sto_7012) * (0.75 + (0.2 * sto_7012))), &self.f_mx_909(&gl_7005, &self.g_WHITE_6156, (((0.92 * D_6996) + (0.6 * N_6998)) + (0.6 * U_6997))), 1);
        }
        q_16_9821 = { self.f_solidPx2_985(&S_6980, &S_6980.near_.get(), &gl_7005, &gd_7006, &cl_7004, D_6996, U_6997, N_6998, snow_7016, (fog_7013 * 0.1), &hz_7034, fl_7028, sto_7012, sun_7011); f64::NAN };;
        if (snow_7016 > 0.05) {
            self.f_capPx_956(&S_6980.near_.get(), snow_7016, &G_7036.w1_.get(), &G_7036.w2_.get(), &S_6980.sl_.get());
            self.f_capPx_956(&S_6980.mid_.get(), (snow_7016 * 0.7), &G_7036.w1_.get(), &G_7036.w2_.get(), &<Arr<f64>>::u());
        }
        if ((snow_7016 > 0.05) || (S_6980.fall_.r().len() != 0)) {
            self.f_slides_979(&S_6980, dt_6982, snow_7016, &G_7036.w1_.get());
        }
        if (liq_7020 > 0.1) {
            self.f_ringsPx_966(&S_6980, dt_6982, &G_7036.lt_.get(), 0.7);
        }
        j_7_9833 = 0.0;;
        i_9_9788 = 5;;
        'l18: while (i_9_9788 < 12) {
            j_7_9833 = (j_7_9833 + (self.g_NP_6152.get(i_9_9788) * (if ((i_9_9788 as f64) == sc_6992) { self.f_smooth01_150_0(S_6980.pr_.r().get(i_9_9788), 0, 1) } else { (S_6980.pr_.r().get(i_9_9788) * S_6980.pr_.r().get(i_9_9788)) })));;
            i_9_9788 = i_9_9788 + 1;
        }
        if ((j_7_9833 > 0.0) || tr(S_6980.d[15].get())) {
            a_11_9806 = (0.1 + (0.12 * w_6993.get(6)));;
            self.f_fallTick_964(&S_6980, (i32f(j_7_9833) | i32i(0)), dt_6982, &w_6993, first_6981, a_11_9806);
            if first_6981 {
                i_10_9789 = 0;;
                'l19: while (i_10_9789 < 40) {
                    self.f_fallTick_964(&S_6980, (i32f(j_7_9833) | i32i(0)), 0.05, &w_6993, false, a_11_9806);
                    i_10_9789 = i_10_9789 + 1;
                }
            }
            self.f_fallPx_967(&S_6980, &R::new(S23 { rn_: JC::new(self.f_mx_909(&G_7036.rn_.get(), &self.g_WHITE_6156, 0.35)), wh_: JC::new(G_7036.wh_.get()), hs_: JC::new(G_7036.hs_.get()) }), &w_6993, a_11_9806);
            S_6980.d[15].set(0.0);;
            i_11_9790 = 0;;
            'l20: while (i_11_9790 < 180) {
                if tr(S_6980.pp_.r().at(i_11_9790).on_.get()) {
                    S_6980.d[15].set(1.0);;
                    break 'l20;
                }
                i_11_9790 = i_11_9790 + 1;
            }
        }
        if (fog_7013 > 0.02) {
            y_7_9796 = 0;;
            'l21: while (y_7_9796 < 64) {
                S_6980.al_.r().set(y_7_9796, (fog_7013 * (if (y_7_9796 < 46) { 0.0 } else { (0.5 * m::sin(((((y_7_9796 - 46) as f64) / 18.0) * 3.141592653589793))) })));;
                y_7_9796 = y_7_9796 + 1;
            }
            self.f_mistPx_951(&S_6980.oc_.r().get(2), &self.f_mx_909(&hz_7034, &self.g_WHITE_6156, ((0.25 * D_6996) + (0.08 * dark_6999))), &S_6980.al_.get(), 46, 64, (i32f((S_6980.d[5].get() * 7.0)) | i32i(0)));
        }
    }

    fn f___frame_989(&self, op_7086: f64, t_7087: f64, dt_7088: f64, tod_7089: Sym, wx_7090: Sym, wind_7091: f64, page_7092: Sym, haze_7093: f64, lights_7094: bool, k_7095: f64, tt_7096: f64, p_7097: f64) {
        let mut o_7098: R<S0> = <R<S0>>::u();
        let mut a_7099: R<S1> = <R<S1>>::u();
        let mut q_7100: R<S2> = <R<S2>>::u();
        let mut q_2_9848: R<S2> = <R<S2>>::u();
        let mut q_4_9850: R<S2> = <R<S2>>::u();
        let mut a_2_9851: R<S1> = <R<S1>>::u();
        let mut a_3_9852: R<S1> = <R<S1>>::u();
        let mut a_4_9853: R<S1> = <R<S1>>::u();
        if (op_7086 == 9.0) {
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S5>>::u()), sp_ring2_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7098 = R::new(S0 { tod_: Cell::new(tod_7089), wx_: Cell::new(wx_7090), wind_: Cell::new(wind_7091), haze_: Cell::new(haze_7093), lights_: Cell::new(lights_7094), future_: Cell::new(wx_7090), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7092) });
        self.g___c_308.t_.set(t_7087);;
        self.g___c_308.dt_.set(dt_7088);;
        if (op_7086 == 1.0) {
            q_7100 = self.f_evCtx_154(&o_7098, &self.g___c_308);;
            a_7099 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_7095)), t0_: Cell::new(t_7087), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7096), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_7099.clone());;
            if (a_7099.d_.r().start_.get()).some() {
                self.call0((a_7099.d_.r().start_.get()), &a_7099.clone(), &q_7100.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_7099.skip_.get());;
            self.g___dur_311.set(a_7099.dur_.get());;
            if a_7099.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7086 == 2.0) {
            a_2_9851 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9851.clone().some() {
                a_2_9851.tt_.set(tt_7096);;
                a_2_9851.p_.set(p_7097);;
                if (a_2_9851.d_.r().draw_.get()).some() {
                    q_2_9848 = self.f_evCtx_154(&o_7098, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9851.d_.r().draw_.get()), &a_2_9851.clone(), &q_2_9848.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7086 == 3.0) {
            a_3_9852 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9852.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9852.d_.r().end_.get()).some() {
                    q_4_9850 = self.f_evCtx_154(&o_7098, &self.g___c_308);;
                    self.call2((a_3_9852.d_.r().end_.get()), &a_3_9852.clone(), &q_4_9850.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9853 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9853.clone().some() {
            a_4_9853.tt_.set(tt_7096);;
            a_4_9853.p_.set(p_7097);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_983(&self.g___c_308, &o_7098);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_env_151(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        return (self.f_smooth01_150_3(p_1389, 0, a_1390) * (1.0 - self.f_smooth01_150_4(p_1389, b_1391, 1)));
    }

    fn f_ep_141(&self, x_1316: f64, y_1317: f64, col_1318: &Arr<f64>, a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7562: i64 = 0;
        let mut y_2_7563: i64 = 0;
        x_2_7562 = i64f(m::floor(x_1316));;
        y_2_7563 = i64f(m::floor(y_1317));;
        if ((((x_2_7562 < 0) || (y_2_7563 < 0)) || (x_2_7562 >= 128)) || (y_2_7563 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7563 * 128) + x_2_7562)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20_0(x_2_7562, y_2_7563, &col_1318, a_1319);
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

    fn f_anon_982(&self, e_6976: &R<S1>) {
        self.f_meteor_648(&e_6976, 64, 5, (-8), 16, &Arr::of(vec![216.0, 248.0, 255.0]));
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {
            982 => { self.f_anon_982(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
