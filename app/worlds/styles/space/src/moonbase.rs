// Converted from the JS world "moonbase" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("moonbase.bin");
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
    sp_moon_: JC<R<S4>>,
}
impl Ld for S1 { fn ld(r: &mut Rd) -> Self { let _ = &r; S1 { ev_: Ld::ld(r), wk_: Ld::ld(r), sp_moon_: Ld::ld(r) } } }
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
    /// sink cov shq fog pn sc since d t li lb frost frm shut wall lamp glow shipA shipX door dirty dr ev ln lnb tank acc strike ps dish dt2 foun com cur shd si rl hit skf fa fq ra
    d: [Cell<f64>; 42],
    x: Extra<f64>,
    v_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    LU_: JC<Ta<f32>>,
    P_: JC<Ta<f32>>,
    trk_: JC<Ta<f32>>,
    lc_: Cell<[f64; 3]>,
    gc_: Cell<[f64; 3]>,
    teal_: Cell<[f64; 3]>,
    pits_: JC<Arr<Arr<f64>>>,
    sk_: JC<Arr<Arr<f64>>>,
    R_: JC<R<S9>>,
    gcol_: JC<Arr<[f64; 3]>>,
}
impl Ld for S4 { fn ld(r: &mut Rd) -> Self { let _ = &r; S4 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), v_: Ld::ld(r), w_: Ld::ld(r), LU_: Ld::ld(r), P_: Ld::ld(r), trk_: Ld::ld(r), lc_: Ld::ld(r), gc_: Ld::ld(r), teal_: Ld::ld(r), pits_: Ld::ld(r), sk_: Ld::ld(r), R_: Ld::ld(r), gcol_: Ld::ld(r) } } }
static K_S4: [Sym; 42] = [Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(102), Sym(118), Sym(192), Sym(193), Sym(170), Sym(194), Sym(166), Sym(169), Sym(195), Sym(196), Sym(197), Sym(198), Sym(167), Sym(199), Sym(200), Sym(201), Sym(202), Sym(203), Sym(204), Sym(205), Sym(206), Sym(207), Sym(208), Sym(184), Sym(171), Sym(172), Sym(173), Sym(209), Sym(210), Sym(211), Sym(212), Sym(213), Sym(214), Sym(215), Sym(216)];
#[inline] fn K_S4_(k: Sym) -> Option<usize> { match k.0 { 185 => Some(0), 186 => Some(1), 187 => Some(2), 188 => Some(3), 189 => Some(4), 190 => Some(5), 191 => Some(6), 102 => Some(7), 118 => Some(8), 192 => Some(9), 193 => Some(10), 170 => Some(11), 194 => Some(12), 166 => Some(13), 169 => Some(14), 195 => Some(15), 196 => Some(16), 197 => Some(17), 198 => Some(18), 167 => Some(19), 199 => Some(20), 200 => Some(21), 201 => Some(22), 202 => Some(23), 203 => Some(24), 204 => Some(25), 205 => Some(26), 206 => Some(27), 207 => Some(28), 208 => Some(29), 184 => Some(30), 171 => Some(31), 172 => Some(32), 173 => Some(33), 209 => Some(34), 210 => Some(35), 211 => Some(36), 212 => Some(37), 213 => Some(38), 214 => Some(39), 215 => Some(40), 216 => Some(41), _ => None } }
impl S4 {
    fn dg(&self, k: Sym) -> f64 { match K_S4_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S4_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S5 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S1>>,
    s_: JC<R<S17>>,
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
    sky_: JC<Arr<[f64; 3]>>,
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
    m_: JC<Ta<u8>>,
    m2_: JC<Ta<u8>>,
    st_: JC<Ta<f32>>,
    t_: JC<Arr<Ta<u8>>>,
    s_: JC<Arr<Ta<f32>>>,
    t2_: JC<Arr<Ta<u8>>>,
    wx_: JC<Ta<f32>>,
    wh_: JC<Ta<f32>>,
    ly_: JC<Ta<u8>>,
    fr_: JC<Ta<f32>>,
    nz_: JC<Ta<f32>>,
    nl_: JC<Ta<f32>>,
    ns_: JC<Ta<f32>>,
    la_: JC<Ta<f32>>,
    lb_: JC<Ta<f32>>,
    LD_: JC<Arr<[f64; 3]>>,
    rim_: JC<Ta<u8>>,
    rail_: JC<Arr<[f64; 2]>>,
    sr_: JC<Ta<f32>>,
    star_: JC<Arr<R<S10>>>,
    globe_: JC<R<S14>>,
    rov_: JC<Ta<i16>>,
    bed_: JC<Ta<i16>>,
    lan_: JC<Ta<i16>>,
    far_: JC<Ta<i16>>,
    box__: JC<Ta<i16>>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { m_: Ld::ld(r), m2_: Ld::ld(r), st_: Ld::ld(r), t_: Ld::ld(r), s_: Ld::ld(r), t2_: Ld::ld(r), wx_: Ld::ld(r), wh_: Ld::ld(r), ly_: Ld::ld(r), fr_: Ld::ld(r), nz_: Ld::ld(r), nl_: Ld::ld(r), ns_: Ld::ld(r), la_: Ld::ld(r), lb_: Ld::ld(r), LD_: Ld::ld(r), rim_: Ld::ld(r), rail_: Ld::ld(r), sr_: Ld::ld(r), star_: Ld::ld(r), globe_: Ld::ld(r), rov_: Ld::ld(r), bed_: Ld::ld(r), lan_: Ld::ld(r), far_: Ld::ld(r), box__: Ld::ld(r) } } }
pub struct S9 {
    x_: Cell<f64>,
    v_: Cell<f64>,
    a_: Cell<f64>,
    arm_: Cell<f64>,
    dr_: Cell<f64>,
    load_: Cell<f64>,
    tip_: Cell<f64>,
    foil_: Cell<f64>,
    wing_: Cell<f64>,
    dk_: Cell<f64>,
    ph_: Cell<f64>,
    dir_: Cell<f64>,
    dig_: Cell<f64>,
    ex_: Cell<f64>,
    ey_: Cell<f64>,
    tip2_: Cell<f64>,
}
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { x_: Ld::ld(r), v_: Ld::ld(r), a_: Ld::ld(r), arm_: Ld::ld(r), dr_: Ld::ld(r), load_: Ld::ld(r), tip_: Ld::ld(r), foil_: Ld::ld(r), wing_: Ld::ld(r), dk_: Ld::ld(r), ph_: Ld::ld(r), dir_: Ld::ld(r), dig_: Ld::ld(r), ex_: Ld::ld(r), ey_: Ld::ld(r), tip2_: Ld::ld(r) } } }
pub struct S10 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    b_: Cell<f64>,
    p_: Cell<f64>,
    big_: Cell<bool>,
    c_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { x_: Ld::ld(r), y_: Ld::ld(r), b_: Ld::ld(r), p_: Ld::ld(r), big_: Ld::ld(r), c_: Ld::ld(r) } } }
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
static K_S12: [Sym; 3] = [Sym(217), Sym(164), Sym(165)];
#[inline] fn K_S12_(k: Sym) -> Option<usize> { match k.0 { 217 => Some(0), 164 => Some(1), 165 => Some(2), _ => None } }
impl S12 {
    fn dg(&self, k: Sym) -> R<S11> { match K_S12_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S11>) { match K_S12_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S13 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S14 {
    cx_: Cell<f64>,
    cy_: Cell<f64>,
    r_: Cell<f64>,
    tex_: JC<Ta<u8>>,
    p_: JC<Arr<[f64; 8]>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { cx_: Ld::ld(r), cy_: Ld::ld(r), r_: Ld::ld(r), tex_: Ld::ld(r), p_: Ld::ld(r) } } }
pub struct S15 {
    /// H k m o b l y
    d: [Cell<f64>; 7],
    x: Extra<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 7] = [Sym(74), Sym(109), Sym(111), Sym(113), Sym(100), Sym(110), Sym(123)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 74 => Some(0), 109 => Some(1), 111 => Some(2), 113 => Some(3), 100 => Some(4), 110 => Some(5), 123 => Some(6), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> f64 { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S16 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<f64>; 12],
    x: Extra<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 12] = [Sym(133), Sym(218), Sym(219), Sym(163), Sym(188), Sym(132), Sym(220), Sym(221), Sym(222), Sym(131), Sym(223), Sym(130)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 218 => Some(1), 219 => Some(2), 163 => Some(3), 188 => Some(4), 132 => Some(5), 220 => Some(6), 221 => Some(7), 222 => Some(8), 131 => Some(9), 223 => Some(10), 130 => Some(11), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> f64 { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 {  } } }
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
    g_IX_6134: R<S16>,
    g_PAL_6135: Arr<Arr<Arr<[f64; 3]>>>,
    g_MATS_6159: Arr<[f64; 3]>,
    g_GEO_6165: JC<R<S8>>,
    g_CRS_6166: Arr<[f64; 4]>,
    g_BLK_6167: Arr<[f64; 5]>,
    g_CMAP_6169: R<S15>,
    g_MODE_6183: Arr<Sym>,
    g_TILT_6184: Arr<f64>,
    g_FLY_6185: Arr<f64>,
    g_AWAY_6186: Arr<f64>,
    g_RAIL_6187: Arr<f64>,
    g_SHUT_6188: Arr<f64>,
    g_LAMP_6189: Arr<f64>,
    g_SPOTS_6190: Arr<[f64; 2]>,
}
impl Core for W {
    const ID: &'static str = "moonbase";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___c_308: Ld::ld(r), g_IX_6134: Ld::ld(r), g_PAL_6135: Ld::ld(r), g_MATS_6159: Ld::ld(r), g_GEO_6165: Ld::ld(r), g_CRS_6166: Ld::ld(r), g_BLK_6167: Ld::ld(r), g_CMAP_6169: Ld::ld(r), g_MODE_6183: Ld::ld(r), g_TILT_6184: Ld::ld(r), g_FLY_6185: Ld::ld(r), g_AWAY_6186: Ld::ld(r), g_RAIL_6187: Ld::ld(r), g_SHUT_6188: Ld::ld(r), g_LAMP_6189: Ld::ld(r), g_SPOTS_6190: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_961(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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

    fn f_C_1(&self, h_315: [f64; 3]) -> [f64; 3] {
        let mut c_316: f64 = f64::NAN;
        let mut v_317: f64 = f64::NAN;
        return h_315;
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

    fn f_toLab_11(&self, c_339: [f64; 3]) -> [f64; 3] {
        let mut r_340: f64 = f64::NAN;
        let mut g_341: f64 = f64::NAN;
        let mut b_342: f64 = f64::NAN;
        let mut l_343: f64 = f64::NAN;
        let mut m_344: f64 = f64::NAN;
        let mut s_345: f64 = f64::NAN;
        let mut c_2_6895: [f64; 3] = <[f64; 3]>::u();
        c_2_6895 = self.f_C_1(c_339);;
        r_340 = self.f_lin_9(c_2_6895[0]);
        g_341 = self.f_lin_9(c_2_6895[1]);
        b_342 = self.f_lin_9(c_2_6895[2]);
        l_343 = m::cbrt((((0.4122214708 * r_340) + (0.5363325363 * g_341)) + (0.0514459929 * b_342)));
        m_344 = m::cbrt((((0.2119034982 * r_340) + (0.6806995451 * g_341)) + (0.1073969566 * b_342)));
        s_345 = m::cbrt((((0.0883024619 * r_340) + (0.2817188376 * g_341)) + (0.6299787005 * b_342)));
        return [(((0.2104542553 * l_343) + (0.793617785 * m_344)) - (0.0040720468 * s_345)), (((1.9779984951 * l_343) - (2.428592205 * m_344)) + (0.4505937099 * s_345)), (((0.0259040371 * l_343) + (0.7827717662 * m_344)) - (0.808675766 * s_345))];
    }

    fn f_labOf_13(&self, h_350: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_350);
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

    fn f_fromLab_12(&self, L_346: [f64; 3]) -> [f64; 3] {
        let mut l_347: f64 = f64::NAN;
        let mut m_348: f64 = f64::NAN;
        let mut s_349: f64 = f64::NAN;
        let mut l_2_6896: f64 = f64::NAN;
        let mut m_2_6897: f64 = f64::NAN;
        let mut s_2_6898: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6896 = ((l_347 * l_347) * l_347);;
        m_2_6897 = ((m_348 * m_348) * m_348);;
        s_2_6898 = ((s_349 * s_349) * s_349);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6896) - (3.3077115913 * m_2_6897)) + (0.2309699292 * s_2_6898))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6896) + (2.6097574011 * m_2_6897)) - (0.3413193965 * s_2_6898))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6896) - (0.7034186147 * m_2_6897)) + (1.707614701 * s_2_6898))) as f64)];
    }

    fn f_mixLab_14(&self, a_351: [f64; 3], b_352: [f64; 3], t_353: f64) -> [f64; 3] {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(a_351);
        B_355 = self.f_labOf_13(b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<[f64; 3]> {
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
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_719: f64 = b0_;         return self.f_mixLab_14(k_716.at((i_717 - 1)).c_.r().getf(n_719), k_716.at(i_717).c_.r().getf(n_719), t_718);
 });
            }
            i_717 = i_717 + 1;
        }
        <Arr<[f64; 3]>>::u()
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
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S3> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2_0(((el_822 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_822 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_822) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(132)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(131)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(133)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S7 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_wz_904(&self, sy_6211: f64) -> f64 {
        return (41.0 / (sy_6211 - 22.0));
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_7041: f64 = f64::NAN;
        n_2_7041 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7041 - (i64f(m::floor(n_2_7041)) as f64));
    }

    fn f_wnoise_85(&self, x_793: f64, y_794: f64) -> f64 {
        let mut xi_795: i64 = 0;
        let mut yi_796: i64 = 0;
        let mut xf_797: f64 = f64::NAN;
        let mut yf_798: f64 = f64::NAN;
        let mut a_799: f64 = f64::NAN;
        let mut b_800: f64 = f64::NAN;
        let mut c_801: f64 = f64::NAN;
        let mut d_802: f64 = f64::NAN;
        let mut xf_2_7042: f64 = f64::NAN;
        let mut yf_2_7043: f64 = f64::NAN;
        xi_795 = i64f(m::floor(x_793));
        yi_796 = i64f(m::floor(y_794));
        xf_797 = (x_793 - (xi_795 as f64));
        yf_798 = (y_794 - (yi_796 as f64));
        xf_2_7042 = ((xf_797 * xf_797) * (3.0 - (2.0 * xf_797)));;
        yf_2_7043 = ((yf_798 * yf_798) * (3.0 - (2.0 * yf_798)));;
        a_799 = self.f_hsh_84_0((xi_795 + (yi_796 * 57)));
        b_800 = self.f_hsh_84_0(((xi_795 + 1) + (yi_796 * 57)));
        c_801 = self.f_hsh_84_0((xi_795 + ((yi_796 + 1) * 57)));
        d_802 = self.f_hsh_84_0(((xi_795 + 1) + ((yi_796 + 1) * 57)));
        return (((a_799 + ((b_800 - a_799) * xf_2_7042)) + ((c_801 - a_799) * yf_2_7043)) + (((((a_799 - b_800) - c_801) + d_802) * xf_2_7042) * yf_2_7043));
    }

    fn f_smooth01_150_0(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / (b_1387 - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_7041: f64 = f64::NAN;
        n_2_7041 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_7041 - (i64f(m::floor(n_2_7041)) as f64));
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
        let mut xf_2_8235: f64 = f64::NAN;
        let mut yf_2_8237: f64 = f64::NAN;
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
                    xf_2_8235 = ((xf_4116 * xf_4116) * (3.0 - (2.0 * xf_4116)));;
                    yf_2_8237 = ((yf_4117 * yf_4117) * (3.0 - (2.0 * yf_4117)));;
                    a_4120 = self.f_hsh_84_0((((xi_4114 + (yi_4115 * 57)) + seed_4098) + (o_4104 * 991)));
                    b_4121 = self.f_hsh_84_1((((x2_4118 + ((yi_4115 * 57) as f64)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    c_4122 = self.f_hsh_84_1(((((xi_4114 as f64) + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    d_4123 = self.f_hsh_84_1((((x2_4118 + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    v_4108 = (v_4108 + (am_4109 * (((a_4120 + ((b_4121 - a_4120) * xf_2_8235)) + ((c_4122 - a_4120) * yf_2_8237)) + (((((a_4120 - b_4121) - c_4122) + d_4123) * xf_2_8235) * yf_2_8237))));;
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

    fn f_at_908(&self, m_6268: &Ta<f32>, X_6269: f64, z_6270: f64, X0_6215: i64, DX_6216: f64, Z0_6217: f64, DZ_6218: f64, NX_6213: i64, NZ_6214: i64) -> f64 {
        let mut a_6271: f64 = f64::NAN;
        let mut b_6272: f64 = f64::NAN;
        let mut i_6273: i64 = 0;
        let mut j_6274: i64 = 0;
        let mut k_6275: i64 = 0;
        a_6271 = ((X_6269 - (X0_6215 as f64)) / DX_6216);
        b_6272 = ((z_6270 - Z0_6217) / DZ_6218);
        if (a_6271 < 0.0) {
            a_6271 = 0.0;;
        }
        if (a_6271 > ((NX_6213 as f64) - 1.01)) {
            a_6271 = ((NX_6213 as f64) - 1.01);;
        }
        if (b_6272 < 0.0) {
            b_6272 = 0.0;;
        }
        if (b_6272 > ((NZ_6214 as f64) - 1.01)) {
            b_6272 = ((NZ_6214 as f64) - 1.01);;
        }
        i_6273 = (i32f(a_6271) | i32i(0));
        j_6274 = (i32f(b_6272) | i32i(0));
        k_6275 = ((j_6274 * NX_6213) + i_6273);
        a_6271 = (a_6271 - (i_6273 as f64));;
        b_6272 = (b_6272 - (j_6274 as f64));;
        return ((((m_6268.get(k_6275) * (1.0 - a_6271)) + (m_6268.get((k_6275 + 1)) * a_6271)) * (1.0 - b_6272)) + (((m_6268.get((k_6275 + NX_6213)) * (1.0 - a_6271)) + (m_6268.get(((k_6275 + NX_6213) + 1)) * a_6271)) * b_6272));
    }

    fn f_tone_910(&self, d_6278: f64) -> i64 {
        return (if (d_6278 < 0.12) { 1 } else { (if (d_6278 < 0.62) { 2 } else { (if (d_6278 < 1.3) { 3 } else { (if (d_6278 < 1.75) { 4 } else { 5 }) }) }) });
    }

    fn f_anon_911(&self, g_6212: &R<S8>, i_6221: i64, n_6226: i64) {
        let mut q_6279: Ta<f32> = <Ta<f32>>::u();
        let mut cp_6280: Ta<f32> = <Ta<f32>>::u();
        let mut va_6281: f64 = f64::NAN;
        let mut vb_6282: f64 = f64::NAN;
        let mut vc_6283: f64 = f64::NAN;
        let mut p_6888: i64 = 0;
        q_6279 = g_6212.s_.r().get(i_6221);
        cp_6280 = q_6279.slice(f64::NAN, f64::NAN);
        p_6888 = (128 + 1);;
        'l1: while (p_6888 < ((n_6226 - 128) - 1)) {
            if (((g_6212.m_.r().geti(p_6888) != 22) && (g_6212.m_.r().geti((p_6888 - 1)) == g_6212.m_.r().geti(p_6888))) && (g_6212.m_.r().geti((p_6888 + 1)) == g_6212.m_.r().geti(p_6888))) {
                va_6281 = cp_6280.get((p_6888 - 1));
                vb_6282 = cp_6280.get(p_6888);
                vc_6283 = cp_6280.get((p_6888 + 1));
                q_6279.set(p_6888, m::max(m::min(va_6281, vb_6282), m::min(m::max(va_6281, vb_6282), vc_6283)));;
            }
            p_6888 = p_6888 + 1;
        }
    }

    fn f_anon_912(&self, g_6212: &R<S8>, i_6221: i64, n_6226: i64) {
        let mut q_6284: Ta<u8> = <Ta<u8>>::u();
        let mut cp_6285: Ta<u8> = <Ta<u8>>::u();
        let mut va_6286: i64 = 0;
        let mut vb_6287: i64 = 0;
        let mut vc_6288: i64 = 0;
        let mut p_6889: i64 = 0;
        q_6284 = g_6212.t_.r().get(i_6221);
        cp_6285 = q_6284.slice(f64::NAN, f64::NAN);
        p_6889 = (128 + 1);;
        'l1: while (p_6889 < ((n_6226 - 128) - 1)) {
            if (((g_6212.m_.r().geti(p_6889) != 22) && (g_6212.m_.r().geti((p_6889 - 1)) == g_6212.m_.r().geti(p_6889))) && (g_6212.m_.r().geti((p_6889 + 1)) == g_6212.m_.r().geti(p_6889))) {
                va_6286 = cp_6285.geti((p_6889 - 1));
                vb_6287 = cp_6285.geti(p_6889);
                vc_6288 = cp_6285.geti((p_6889 + 1));
                q_6284.seti(p_6889, va_6286.min(vb_6287).max(va_6286.max(vb_6287).min(vc_6288)));;
            }
            p_6889 = p_6889 + 1;
        }
    }

    fn f_put_913(&self, x_6289: i64, y_6290: i64, m_6291: f64, nx_6292: f64, ny_6293: f64, nz_6294: f64, ly_6295: f64, g_6212: &R<S8>, LD_6243: &Arr<[f64; 3]>) {
        let mut p_6296: i64 = 0;
        let mut i_6297: i64 = 0;
        let mut l_6298: f64 = f64::NAN;
        let mut d_6299: f64 = f64::NAN;
        if ((((x_6289 < 0) || (x_6289 >= 128)) || (y_6290 < 0)) || (y_6290 >= 64)) {
            return;
        }
        p_6296 = ((y_6290 * 128) + x_6289);
        l_6298 = { let t0 = m::sqrt((((nx_6292 * nx_6292) + (ny_6293 * ny_6293)) + (nz_6294 * nz_6294))); if tr(t0) { t0 } else { 1.0 } };
        g_6212.m_.r().set(p_6296, m_6291);;
        g_6212.ly_.r().set(p_6296, { let t1 = ly_6295; if tr(t1) { t1 } else { 1.0 } });;
        g_6212.fr_.r().set(p_6296, (if ((((((((((m_6291 == 5.0) || (m_6291 == 4.0)) || ((y_6290 > 43) && (x_6289 < 62))) || ((m_6291 >= 9.0) && (m_6291 <= 12.0))) || (m_6291 == 20.0)) || (m_6291 == 7.0)) || (m_6291 == 6.0)) || (m_6291 == 8.0)) || (nz_6294 > ((ny_6293 * 1.5) + 0.2))) || (ny_6293 < 0.25)) { 9.0 } else { (0.3 + (0.4 * g_6212.nz_.r().get((((i32i((y_6290 * 3)) & i32i(63)) * 256) + (i32i((x_6289 * 3)) & i32i(255)))))) }));;
        i_6297 = 0;;
        'l1: while (i_6297 < 3) {
            d_6299 = ((((nx_6292 * LD_6243.at(i_6297)[0]) + (ny_6293 * LD_6243.at(i_6297)[1])) - (nz_6294 * LD_6243.at(i_6297)[2])) / l_6298);
            g_6212.t_.r().at(i_6297).seti(p_6296, (if (d_6299 < 0.05) { 1 } else { (if (d_6299 < 0.35) { 2 } else { (if (d_6299 < 0.7) { 3 } else { (if (d_6299 < 0.9) { 4 } else { 5 }) }) }) }));;
            g_6212.s_.r().at(i_6297).seti(p_6296, (-1));;
            i_6297 = i_6297 + 1;
        }
    }

    fn f_box_915(&self, x_6312: i64, y_6313: i64, w_6314: i64, h_6315: i64, m_6316: i64, ly_6317: f64, g_6212: &R<S8>, LD_6243: &Arr<[f64; 3]>) {
        let mut j_6318: i64 = 0;
        let mut i_6319: i64 = 0;
        j_6318 = 0;
        'l1: while (j_6318 < h_6315) {
            i_6319 = 0;
            'l2: while (i_6319 < w_6314) {
                self.f_put_913((x_6312 + i_6319), (y_6313 + j_6318), (m_6316 as f64), (if (i_6319 == 0) { (-0.8) } else { (if (i_6319 == (w_6314 - 1)) { 0.8 } else { (-0.1) }) }), (if (j_6318 == 0) { 0.8 } else { 0.3 }), 0.6, ly_6317, &g_6212, &LD_6243);
                i_6319 = i_6319 + 1;
            }
            j_6318 = j_6318 + 1;
        }
    }

    fn f_hab_916(&self, cx_6320: i64, by_6321: i64, rx_6322: i64, ht_6323: i64) -> FnV<dyn Fn(&W, f64, f64, f64, f64) -> f64 + 'static> {
        return { let by_6321 = by_6321.clone(); let cx_6320 = cx_6320.clone(); let rx_6322 = rx_6322.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64, f64, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64, a2_: f64, a3_: f64| -> f64 { { let mut x_6324: f64 = a0_; let mut y_6325: f64 = a1_; let mut a_6326: f64 = a2_; let mut b_6327: f64 = a3_;         if (((a_6326 * 0.5) + b_6327) > (0.74 + (0.08 * m::sin((x_6324 * 1.3))))) {
            return 2.0;
        }
        if ((((y_6325 == ((by_6321 - 3) as f64)) || (y_6325 == ((by_6321 - 4) as f64))) && ((((x_6324 - (cx_6320 as f64)) + 61.0) % 5.0) < 2.0)) && (m::abs((x_6324 - (cx_6320 as f64))) < ((rx_6322 - 1) as f64))) {
            return 5.0;
        }
        if (((((x_6324 - (cx_6320 as f64)) + 61.0) % 5.0) == 3.0) && (y_6325 < (by_6321 as f64))) {
            return 21.0;
        }
        return ((if (y_6325 == (by_6321 as f64)) { 7 } else { 3 }) as f64);
 } }); FnV::of(r_) };
    }

    fn f_dome_914(&self, cx_6300: i64, by_6301: i64, rx_6302: i64, ht_6303: i64, m_6304: i64, f_6305: &FnV<dyn Fn(&W, f64, f64, f64, f64) -> f64 + '_>, g_6212: &R<S8>, LD_6243: &Arr<[f64; 3]>) {
        let mut y_6306: i64 = 0;
        let mut x_6307: i64 = 0;
        let mut a_6308: f64 = f64::NAN;
        let mut b_6309: f64 = f64::NAN;
        let mut q_6310: f64 = f64::NAN;
        let mut mm_6311: f64 = f64::NAN;
        y_6306 = (by_6301 - ht_6303);
        'l1: while (y_6306 <= by_6301) {
            x_6307 = (cx_6300 - rx_6302);
            'l2: while (x_6307 <= (cx_6300 + rx_6302)) {
                a_6308 = (((x_6307 - cx_6300) as f64) / ((rx_6302 as f64) + 0.3));
                b_6309 = (((by_6301 - y_6306) as f64) / ((ht_6303 as f64) + 0.3));
                q_6310 = ((a_6308 * a_6308) + (b_6309 * b_6309));
                if (q_6310 <= 1.0) {
                    mm_6311 = (if f_6305.clone().some() { (f_6305.f())(self, (x_6307 as f64), (y_6306 as f64), a_6308, b_6309) } else { (m_6304 as f64) });
                    if !mm_6311.is_nan() {
                        self.f_put_913(x_6307, y_6306, mm_6311, a_6308, b_6309, m::sqrt((1.0 - q_6310)), f64::NAN, &g_6212, &LD_6243);
                    }
                }
                x_6307 = x_6307 + 1;
            }
            y_6306 = y_6306 + 1;
        }
    }

    fn f_vline_919(&self, x_6330: i64, y_6331: i64, h_6332: i64, m_6333: i64, g_6212: &R<S8>, LD_6243: &Arr<[f64; 3]>) {
        let mut j_6334: i64 = 0;
        j_6334 = 0;
        'l1: while (j_6334 < h_6332) {
            self.f_put_913(x_6330, (y_6331 + j_6334), (m_6333 as f64), (-0.5), 0.5, 0.6, f64::NAN, &g_6212, &LD_6243);
            j_6334 = j_6334 + 1;
        }
    }

    fn f_hl2_920(&self, x_6335: i64, y_6336: i64, n_6337: i64, g_6212: &R<S8>, LD_6243: &Arr<[f64; 3]>) {
        let mut i_6338: i64 = 0;
        i_6338 = 0;
        'l1: while (i_6338 < n_6337) {
            self.f_put_913((x_6335 + i_6338), y_6336, 6.0, 0.0, 0.0, 1.0, f64::NAN, &g_6212, &LD_6243);
            self.f_put_913((x_6335 + i_6338), (y_6336 - 1), 6.0, 0.0, 0.6, 1.0, f64::NAN, &g_6212, &LD_6243);
            i_6338 = i_6338 + 1;
        }
    }

    fn f_pool2_922(&self, m_6350: &Ta<f32>, cx_6351: i64, cy_6352: i64, rx_6353: i64, ry_6354: i64, a_6355: f64, n_6226: i64) {
        let mut p_6356: i64 = 0;
        let mut dx_6357: f64 = f64::NAN;
        let mut dy_6358: f64 = f64::NAN;
        let mut q_6359: f64 = f64::NAN;
        p_6356 = 0;
        'l1: while (p_6356 < n_6226) {
            dx_6357 = ((((p_6356 % 128) - cx_6351) as f64) / (rx_6353 as f64));
            dy_6358 = ((((i32f(((p_6356 as f64) / 128.0)) | i32i(0)) - cy_6352) as f64) / (ry_6354 as f64));
            q_6359 = (1.0 - m::sqrt(((dx_6357 * dx_6357) + (dy_6358 * dy_6358))));
            if (q_6359 > 0.0) {
                m_6350.set(p_6356, m::max(m_6350.get(p_6356), (((i64f(m::ceil((q_6359 * 5.0))) as f64) / 5.0) * a_6355)));;
            }
            p_6356 = p_6356 + 1;
        }
    }

    fn f_mkStars_623(&self, n_4172: i64, y1_4173: i64, seed_4174: i64) -> Arr<R<S10>> {
        let mut r_4175: RngF = <RngF>::u();
        let mut a_4176: Arr<R<S10>> = <Arr<R<S10>>>::u();
        let mut i_4177: i64 = 0;
        r_4175 = RngF::of((seed_4174 as f64));
        a_4176 = Arr::<R<S10>>::of(vec![]);
        i_4177 = 0;;
        'l1: while (i_4177 < n_4172) {
            let _ = a_4176.clone().push({ let t0: f64 = (i64f(m::floor((r_4175.clone().next() * 128.0))) as f64); let t1: f64 = (i64f(m::floor((r_4175.clone().next() * (y1_4173 as f64)))) as f64); let t2: f64 = (0.45 + (r_4175.clone().next() * 0.55)); let t3: f64 = (r_4175.clone().next() * 6.28); let t4: bool = (r_4175.clone().next() > 0.88); let t5: f64 = r_4175.clone().next(); R::new(S10 { x_: Cell::new(t0), y_: Cell::new(t1), b_: Cell::new(t2), p_: Cell::new(t3), big_: Cell::new(t4), c_: Cell::new(t5) }) });
            i_4177 = i_4177 + 1;
        }
        return a_4176.clone();
    }

    fn f_clamp_2_1(&self, v_318: i64, a_319: i64, b_320: i64) -> i64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_bandTex_626(&self, seed_4202: i64, seq_4203: &Arr<f64>, wav_4204: i64, spots_4205: &Arr<Arr<f64>>) -> Ta<u8> {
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
                ({ let t1 = spots_4205.clone(); if t1.some() { t1 } else { Arr::<Arr<f64>>::of(vec![]) } }).for_each(|b0_: Arr<f64>, b1_: i64| { let mut s_4212: Arr<f64> = b0_;         let mut a_4213: f64 = f64::NAN;
        let mut b_4214: f64 = f64::NAN;
        let mut q_4215: f64 = f64::NAN;
        a_4213 = (((x_4208 as f64) - s_4212.get(0)) / s_4212.get(2));
        b_4214 = (((y_4209 as f64) - s_4212.get(1)) / s_4212.get(3));
        q_4215 = ((a_4213 * a_4213) + (b_4214 * b_4214));
        if (q_4215 < 1.0) {
            i_4211 = (if (q_4215 < 0.45) { s_4212.get(4) } else { s_4212.get(5) });;
        }
 });
                t_4207.set(((y_4209 * 256) + x_4208), i_4211);;
                x_4208 = x_4208 + 1;
            }
            y_4209 = y_4209 + 1;
        }
        return t_4207.clone();
    }

    fn f_mkGlobe_625(&self, cx_4185: i64, cy_4186: f64, r_4187: f64, tilt_4188: f64, tex_4189: &Ta<u8>) -> R<S14> {
        let mut g_4190: R<S14> = <R<S14>>::u();
        let mut ct_4191: f64 = f64::NAN;
        let mut st_4192: f64 = f64::NAN;
        let mut x_4193: i64 = 0;
        let mut y_4194: i64 = 0;
        let mut dx_4195: f64 = f64::NAN;
        let mut dy_4196: f64 = f64::NAN;
        let mut d_4197: f64 = f64::NAN;
        let mut cov_4198: f64 = f64::NAN;
        let mut nz_4199: f64 = f64::NAN;
        let mut X_4200: f64 = f64::NAN;
        let mut Y_4201: f64 = f64::NAN;
        g_4190 = R::new(S14 { cx_: Cell::new((cx_4185 as f64)), cy_: Cell::new(cy_4186), r_: Cell::new(r_4187), tex_: JC::new(tex_4189.clone()), p_: JC::new(Arr::<[f64; 8]>::of(vec![])) });
        ct_4191 = m::cos(tilt_4188);
        st_4192 = m::sin(tilt_4188);
        y_4194 = i64f(m::floor(((cy_4186 - r_4187) - 1.0)));;
        'l1: while ((y_4194 as f64) <= ((cy_4186 + r_4187) + 1.0)) {
            x_4193 = i64f(m::floor((((cx_4185 as f64) - r_4187) - 1.0)));;
            'l2: while ((x_4193 as f64) <= (((cx_4185 as f64) + r_4187) + 1.0)) {
                'c2: {
                    if ((((x_4193 < 0) || (y_4194 < 0)) || (x_4193 >= 128)) || (y_4194 >= 64)) {
                        break 'c2;
                    }
                    dx_4195 = (((x_4193 - cx_4185) as f64) / r_4187);
                    dy_4196 = (((y_4194 as f64) - cy_4186) / r_4187);
                    d_4197 = m::sqrt(((dx_4195 * dx_4195) + (dy_4196 * dy_4196)));
                    cov_4198 = self.f_clamp_2_0((((1.0 - d_4197) * r_4187) + 0.5), 0, 1);
                    if (cov_4198 <= 0.0) {
                        break 'c2;
                    }
                    if (d_4197 > 0.998) {
                        dx_4195 = (dx_4195 * (0.998 / d_4197));;
                        dy_4196 = (dy_4196 * (0.998 / d_4197));;
                    }
                    nz_4199 = m::sqrt(((1.0 - (dx_4195 * dx_4195)) - (dy_4196 * dy_4196)));
                    X_4200 = ((dx_4195 * ct_4191) + (dy_4196 * st_4192));
                    Y_4201 = (((-dx_4195) * st_4192) + (dy_4196 * ct_4191));
                    let _ = g_4190.p_.get().push([(x_4193 as f64), (y_4194 as f64), dx_4195, dy_4196, nz_4199, cov_4198, (self.f_clamp_2_1(i64f(m::floor((((m::asin(Y_4201) / 3.141592653589793) + 0.5) * 64.0))), 0, 63) as f64), (i64f(m::floor((((m::atan2(X_4200, nz_4199) / 6.283185307179586) + 1.0) * 256.0))) as f64)]);
                }
                x_4193 = x_4193 + 1;
            }
            y_4194 = y_4194 + 1;
        }
        return g_4190.clone();
    }

    fn f_on_924(&self, x_6371: i64, y_6372: i64, h_6364: i64, w_6365: i64, R_6360: &Arr<Sym>) -> bool {
        return (((((y_6372 >= 0) && (y_6372 < h_6364)) && (x_6371 >= 0)) && (x_6371 < w_6365)) && (self.st.char_at(R_6360.get(y_6372), (x_6371 as f64)) != Sym(48)));
    }

    fn f_spr_923(&self, R_6360: &Arr<Sym>) -> Ta<i16> {
        let mut L_6361: Arr<f64> = <Arr<f64>>::u();
        let mut y_6362: i64 = 0;
        let mut x_6363: i64 = 0;
        let mut h_6364: i64 = 0;
        let mut w_6365: i64 = 0;
        let mut t_6367: bool = false;
        let mut l_6368: bool = false;
        let mut r_6369: bool = false;
        let mut u_6370: bool = false;
        L_6361 = Arr::<f64>::of(vec![]);
        h_6364 = R_6360.len();
        w_6365 = self.st.len(R_6360.get(0));
        y_6362 = 0;;
        'l1: while (y_6362 < h_6364) {
            x_6363 = 0;;
            'l2: while (x_6363 < w_6365) {
                if self.f_on_924(x_6363, y_6362, h_6364, w_6365, &R_6360) {
                    t_6367 = self.f_on_924(x_6363, (y_6362 - 1), h_6364, w_6365, &R_6360);
                    l_6368 = self.f_on_924((x_6363 - 1), y_6362, h_6364, w_6365, &R_6360);
                    r_6369 = self.f_on_924((x_6363 + 1), y_6362, h_6364, w_6365, &R_6360);
                    u_6370 = self.f_on_924(x_6363, (y_6362 + 1), h_6364, w_6365, &R_6360);
                    let _ = { let t0 = L_6361.clone(); t0.push((x_6363 as f64)); t0.push((y_6362 as f64)); t0.push(self.g_CMAP_6169.dg(self.st.char_at(R_6360.get(y_6362), (x_6363 as f64)))); t0.push(((if (!t_6367 || !l_6368) { 5 } else { (if (!r_6369 || !u_6370) { 2 } else { 4 }) }) as f64)); t0.push(((if (!t_6367 || !l_6368) { 5 } else { 1 }) as f64)); t0.push(((if !t_6367 { 4 } else { (if !u_6370 { 1 } else { 2 }) }) as f64)); t0.len() };
                }
                x_6363 = x_6363 + 1;
            }
            y_6362 = y_6362 + 1;
        }
        return Ta::<i16>::from(&L_6361);
    }

    fn f_geo_905(&self) -> R<S8> {
        let mut g_6212: R<S8> = <R<S8>>::u();
        let mut NX_6213: i64 = 0;
        let mut NZ_6214: i64 = 0;
        let mut X0_6215: i64 = 0;
        let mut DX_6216: f64 = f64::NAN;
        let mut Z0_6217: f64 = f64::NAN;
        let mut DZ_6218: f64 = f64::NAN;
        let mut hm_6219: Ta<f32> = <Ta<f32>>::u();
        let mut bm_6220: Ta<f32> = <Ta<f32>>::u();
        let mut i_6221: i64 = 0;
        let mut j_6222: i64 = 0;
        let mut q_6223: i64 = 0;
        let mut x_6224: i64 = 0;
        let mut y_6225: f64 = f64::NAN;
        let mut n_6226: i64 = 0;
        let mut p_6227: i64 = 0;
        let mut cr_6228: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut bl_6229: Arr<[f64; 5]> = <Arr<[f64; 5]>>::u();
        let mut X_6230: f64 = f64::NAN;
        let mut z_6231: f64 = f64::NAN;
        let mut h_6232: f64 = f64::NAN;
        let mut sx_6233: f64 = f64::NAN;
        let mut c_6234: [f64; 4] = <[f64; 4]>::u();
        let mut dx_6235: f64 = f64::NAN;
        let mut dz_6236: f64 = f64::NAN;
        let mut r_6237: f64 = f64::NAN;
        let mut u_6238: f64 = f64::NAN;
        let mut te_6239: f64 = f64::NAN;
        let mut fl_6240: i64 = 0;
        let mut b_6241: f64 = f64::NAN;
        let mut LD_6243: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut gz_6245: Ta<f32> = <Ta<f32>>::u();
        let mut top_6246: i64 = 0;
        let mut e_6247: f64 = f64::NAN;
        let mut nx_6248: f64 = f64::NAN;
        let mut nn_6249: f64 = f64::NAN;
        let mut l_6250: f64 = f64::NAN;
        let mut v_6251: [f64; 3] = <[f64; 3]>::u();
        let mut hv_6252: f64 = f64::NAN;
        let mut vx_6253: f64 = f64::NAN;
        let mut vz_6254: f64 = f64::NAN;
        let mut hor_6255: f64 = f64::NAN;
        let mut d_6256: f64 = f64::NAN;
        let mut j_2_9185: i64 = 0;
        let mut j_3_9186: i64 = 0;
        let mut j_4_9187: i64 = 0;
        let mut j_5_9188: i64 = 0;
        let mut j_6_9189: i64 = 0;
        let mut X_3_9191: f64 = f64::NAN;
        let mut X_4_9192: f64 = f64::NAN;
        let mut z_3_9194: f64 = f64::NAN;
        let mut z_4_9195: f64 = f64::NAN;
        let mut h_3_9197: f64 = f64::NAN;
        let mut h_4_9198: f64 = f64::NAN;
        let mut q_2_9200: f64 = f64::NAN;
        let mut q_3_9201: i64 = 0;
        let mut q_5_9203: f64 = f64::NAN;
        let mut q_6_9204: f64 = f64::NAN;
        let mut q_7_9205: f64 = f64::NAN;
        let mut q_8_9206: f64 = f64::NAN;
        let mut q_9_9207: i64 = 0;
        let mut dx_3_9210: f64 = f64::NAN;
        let mut dz_3_9212: f64 = f64::NAN;
        let mut dz_4_9213: f64 = f64::NAN;
        let mut r_3_9215: f64 = f64::NAN;
        let mut r_4_9216: f64 = f64::NAN;
        let mut r_5_9217: f64 = f64::NAN;
        let mut r_6_9218: f64 = f64::NAN;
        let mut r_7_9219: f64 = f64::NAN;
        let mut u_2_9220: f64 = f64::NAN;
        let mut te_2_9222: f64 = f64::NAN;
        let mut x_2_9226: i64 = 0;
        let mut x_3_9227: f64 = f64::NAN;
        let mut x_4_9228: i64 = 0;
        let mut x_5_9229: i64 = 0;
        let mut x_6_9230: i64 = 0;
        let mut x_7_9231: i64 = 0;
        let mut x_8_9232: i64 = 0;
        let mut x_9_9233: i64 = 0;
        let mut x_10_9234: i64 = 0;
        let mut x_11_9235: i64 = 0;
        let mut x_12_9236: i64 = 0;
        let mut y_3_9239: i64 = 0;
        let mut y_4_9240: i64 = 0;
        let mut y_5_9241: i64 = 0;
        let mut y_6_9242: i64 = 0;
        let mut y_7_9243: i64 = 0;
        let mut y_8_9244: i64 = 0;
        let mut y_9_9245: i64 = 0;
        let mut y_10_9246: i64 = 0;
        let mut y_11_9247: i64 = 0;
        let mut y_12_9248: i64 = 0;
        let mut p_3_9250: i64 = 0;
        let mut p_4_9251: i64 = 0;
        let mut p_5_9252: i64 = 0;
        let mut p_6_9253: i64 = 0;
        let mut l_3_9258: f64 = f64::NAN;
        if self.g_GEO_6165.get().some() {
            return self.g_GEO_6165.get();
        }
        g_6212 = { let a_ = R::new(S8 { m_: JC::new(<Ta<u8>>::u()), m2_: JC::new(<Ta<u8>>::u()), st_: JC::new(<Ta<f32>>::u()), t_: JC::new(<Arr<Ta<u8>>>::u()), s_: JC::new(<Arr<Ta<f32>>>::u()), t2_: JC::new(<Arr<Ta<u8>>>::u()), wx_: JC::new(<Ta<f32>>::u()), wh_: JC::new(<Ta<f32>>::u()), ly_: JC::new(<Ta<u8>>::u()), fr_: JC::new(<Ta<f32>>::u()), nz_: JC::new(<Ta<f32>>::u()), nl_: JC::new(<Ta<f32>>::u()), ns_: JC::new(<Ta<f32>>::u()), la_: JC::new(<Ta<f32>>::u()), lb_: JC::new(<Ta<f32>>::u()), LD_: JC::new(<Arr<[f64; 3]>>::u()), rim_: JC::new(<Ta<u8>>::u()), rail_: JC::new(<Arr<[f64; 2]>>::u()), sr_: JC::new(<Ta<f32>>::u()), star_: JC::new(<Arr<R<S10>>>::u()), globe_: JC::new(<R<S14>>::u()), rov_: JC::new(<Ta<i16>>::u()), bed_: JC::new(<Ta<i16>>::u()), lan_: JC::new(<Ta<i16>>::u()), far_: JC::new(<Ta<i16>>::u()), box__: JC::new(<Ta<i16>>::u()) }); self.g_GEO_6165.set(a_.clone()); a_ };
        NX_6213 = 320;
        NZ_6214 = 240;
        X0_6215 = (-6);
        DX_6216 = (12.0 / (NX_6213 as f64));
        Z0_6217 = 0.85;
        DZ_6218 = (7.6 / (NZ_6214 as f64));
        hm_6219 = Ta::<f32>::new(((NX_6213 * NZ_6214) as f64));
        bm_6220 = Ta::<f32>::new(((NX_6213 * NZ_6214) as f64));
        n_6226 = (128 * 64);
        cr_6228 = self.g_CRS_6166.clone().map(|b0_: [f64; 4], b1_: i64| -> [f64; 4] { let mut c_6264: [f64; 4] = b0_;         let mut z_6265: f64 = f64::NAN;
        z_6265 = self.f_wz_904(c_6264[1]);
        return [(((c_6264[0] - 64.0) * z_6265) / 100.0), z_6265, ((c_6264[2] * z_6265) / 100.0), c_6264[3]];
 });
        bl_6229 = self.g_BLK_6167.clone().map(|b0_: [f64; 5], b1_: i64| -> [f64; 5] { let mut b_6266: [f64; 5] = b0_;         let mut z_6267: f64 = f64::NAN;
        z_6267 = self.f_wz_904(b_6266[1]);
        return [(((b_6266[0] - 64.0) * z_6267) / 100.0), z_6267, ((b_6266[2] * z_6267) / 100.0), ((b_6266[3] * z_6267) / 100.0), b_6266[4]];
 });
        j_6222 = 0;;
        'l1: while (j_6222 < NZ_6214) {
            i_6221 = 0;;
            'l2: while (i_6221 < NX_6213) {
                X_6230 = ((X0_6215 as f64) + ((i_6221 as f64) * DX_6216));
                z_6231 = (Z0_6217 + ((j_6222 as f64) * DZ_6218));
                h_6232 = 0.0;
                sx_6233 = (((X_6230 * 100.0) / z_6231) + 64.0);
                q_6223 = 0;;
                'l3: while (q_6223 < cr_6228.len()) {
                    c_6234 = cr_6228.get(q_6223);
                    dx_6235 = ((X_6230 - c_6234[0]) / c_6234[2]);
                    dz_6236 = ((z_6231 - c_6234[1]) / c_6234[2]);
                    r_6237 = m::sqrt(((dx_6235 * dx_6235) + (dz_6236 * dz_6236)));
                    if (r_6237 < 1.0) {
                        h_6232 = (h_6232 + (c_6234[3] * ((m::pow(r_6237, 3.0) * 1.28) - 1.0)));;
                    } else {
                        if (r_6237 < 1.7) {
                            h_6232 = (h_6232 + ((((c_6234[3] * 0.28) * (1.7 - r_6237)) * (1.7 - r_6237)) / 0.49));;
                        }
                    }
                    q_6223 = q_6223 + 1;
                }
                h_6232 = (h_6232 + (((self.f_wnoise_85(((X_6230 * 1.7) + 9.0), (z_6231 * 1.7)) - 0.5) * 0.035) * self.f_smooth01_150_0(z_6231, 1.2, 2.5)));;
                u_6238 = (((z_6231 - 4.3) - (0.35 * m::sin(((X_6230 * 1.1) + 1.0)))) / 2.4);
                if (u_6238 > 0.0) {
                    u_2_9220 = m::min(1.0, u_6238);;
                    te_6239 = (u_2_9220 * 3.0);
                    fl_6240 = i64f(m::floor(te_6239));
                    te_2_9222 = (((fl_6240 as f64) + self.f_smooth01_150_1((te_6239 - (fl_6240 as f64)), 0.25, 1)) / 3.0);;
                    h_6232 = (h_6232 + ((te_2_9222 * ((0.3 + (0.5 * self.f_wnoise_85(((X_6230 * 0.9) + 3.4), 2.0))) + (0.16 * self.f_wnoise_85((X_6230 * 2.3), 5.0)))) + ((((0.34 * u_2_9220) * (1.0 - (u_2_9220 * 0.5))) * (self.f_wnoise_85(((X_6230 * 1.9) + 20.0), (z_6231 * 0.5)) - 0.5)) * 2.0)));;
                    if (z_6231 > 6.9) {
                        h_6232 = (h_6232 - ((z_6231 - 6.9) * 0.35));;
                    }
                }
                q_2_9200 = ((sx_6233 - 14.0) / 13.0);;
                dz_3_9212 = ((z_6231 - 3.05) / 0.5);;
                r_3_9215 = ((q_2_9200 * q_2_9200) + (dz_3_9212 * dz_3_9212));;
                if ((r_3_9215 < 1.0) && (z_6231 < 4.0)) {
                    r_4_9216 = (1.0 - r_3_9215);;
                    h_6232 = (h_6232 + ((((0.3 + (0.12 * (self.f_wnoise_85((X_6230 * 5.0), (z_6231 * 5.0)) - 0.5))) * r_4_9216) * r_4_9216) * (3.0 - (2.0 * r_4_9216))));;
                }
                hm_6219.set(((j_6222 * NX_6213) + i_6221), h_6232);;
                b_6241 = 0.0;
                q_3_9201 = 0;;
                'l4: while (q_3_9201 < bl_6229.len()) {
                    dx_3_9210 = ((X_6230 - bl_6229.at(q_3_9201)[0]) / bl_6229.at(q_3_9201)[2]);;
                    dz_4_9213 = (((z_6231 - bl_6229.at(q_3_9201)[1]) - (if tr(bl_6229.at(q_3_9201)[4]) { (bl_6229.at(q_3_9201)[2] * 0.6) } else { 0.05 })) / bl_6229.at(q_3_9201)[2]);;
                    r_5_9217 = ((dx_3_9210 * dx_3_9210) + (dz_4_9213 * dz_4_9213));;
                    if (r_5_9217 < 1.0) {
                        b_6241 = m::max(b_6241, (bl_6229.at(q_3_9201)[3] * (if tr(bl_6229.at(q_3_9201)[4]) { m::sqrt((1.0 - r_5_9217)) } else { 1.0 })));;
                    }
                    q_3_9201 = q_3_9201 + 1;
                }
                bm_6220.set(((j_6222 * NX_6213) + i_6221), (h_6232 + b_6241));;
                i_6221 = i_6221 + 1;
            }
            j_6222 = j_6222 + 1;
        }
        {  let t0 = (Ta::<u8>::new((n_6226 as f64))).fill(22.0, f64::NAN, f64::NAN); g_6212.m_.set(t0); };
        {  let t1 = (Ta::<u8>::new((n_6226 as f64))).fill(22.0, f64::NAN, f64::NAN); g_6212.m2_.set(t1); };
        {  let t2 = (Ta::<f32>::new((n_6226 as f64))).fill(9.0, f64::NAN, f64::NAN); g_6212.st_.set(t2); };
        g_6212.t_.set(Arr::<Ta<u8>>::of(vec![Ta::<u8>::new((n_6226 as f64)), Ta::<u8>::new((n_6226 as f64)), Ta::<u8>::new((n_6226 as f64))]));;
        g_6212.s_.set(Arr::<Ta<f32>>::of(vec![Ta::<f32>::new((n_6226 as f64)), Ta::<f32>::new((n_6226 as f64)), Ta::<f32>::new((n_6226 as f64))]));;
        g_6212.t2_.set(Arr::<Ta<u8>>::of(vec![Ta::<u8>::new((n_6226 as f64)), Ta::<u8>::new((n_6226 as f64)), Ta::<u8>::new((n_6226 as f64))]));;
        g_6212.wx_.set(Ta::<f32>::new((n_6226 as f64)));;
        g_6212.wh_.set(Ta::<f32>::new((n_6226 as f64)));;
        g_6212.ly_.set(Ta::<u8>::new((n_6226 as f64)));;
        {  let t3 = (Ta::<f32>::new((n_6226 as f64))).fill(9.0, f64::NAN, f64::NAN); g_6212.fr_.set(t3); };
        {  let t4 = self.f_tile_617(31, 7, 6); g_6212.nz_.set(t4); };
        {  let t5 = self.f_tile_617(77, 4, 14); g_6212.nl_.set(t5); };
        {  let t6 = self.f_tile_617(91, 3, 7); g_6212.ns_.set(t6); };
        g_6212.la_.set(Ta::<f32>::new((n_6226 as f64)));;
        g_6212.lb_.set(Ta::<f32>::new((n_6226 as f64)));;
        LD_6243 = (Arr::<[f64; 3]>::of(vec![[(-0.86), 0.42, (-0.36)], [(-0.5), 0.3, 0.8], [0.42, 0.62, 0.22]])).map(|b0_: [f64; 3], b1_: i64| -> [f64; 3] { let mut v_6276: [f64; 3] = b0_;         let mut l_6277: f64 = f64::NAN;
        l_6277 = m::sqrt((((v_6276[0] * v_6276[0]) + (v_6276[1] * v_6276[1])) + (v_6276[2] * v_6276[2])));
        return [(v_6276[0] / l_6277), (v_6276[1] / l_6277), (v_6276[2] / l_6277)];
 });
        g_6212.LD_.set(LD_6243.clone());;
        gz_6245 = Ta::<f32>::new((n_6226 as f64));
        x_6224 = 0;;
        'l5: while (x_6224 < 128) {
            top_6246 = 64;
            z_3_9194 = 0.98;;
            'l6: while ((z_3_9194 < 8.3) && (top_6246 > 0)) {
                X_3_9191 = (((((x_6224 as f64) + 0.5) - 64.0) * z_3_9194) / 100.0);;
                h_3_9197 = self.f_at_908(&hm_6219, X_3_9191, z_3_9194, X0_6215, DX_6216, Z0_6217, DZ_6218, NX_6213, NZ_6214);;
                y_6225 = (22.0 + (((0.41 - h_3_9197) * 100.0) / z_3_9194));;
                j_2_9185 = (top_6246 - 1);;
                'l7: while (((j_2_9185 as f64) >= y_6225) && (j_2_9185 >= 0)) {
                    p_6227 = ((j_2_9185 * 128) + x_6224);;
                    g_6212.m_.r().seti(p_6227, (if (z_3_9194 > 4.4) { 1 } else { 0 }));;
                    g_6212.wx_.r().set(p_6227, X_3_9191);;
                    g_6212.wh_.r().set(p_6227, h_3_9197);;
                    gz_6245.set(p_6227, z_3_9194);;
                    top_6246 = j_2_9185;;
                    j_2_9185 = j_2_9185 - 1;
                }
                z_3_9194 = (z_3_9194 + (0.004 * z_3_9194));;
            }
            x_6224 = x_6224 + 1;
        }
        g_6212.rim_.set(Ta::<u8>::new(128.0));;
        x_2_9226 = 0;;
        'l8: while (x_2_9226 < 128) {
            y_3_9239 = 0;;
            'l9: while ((y_3_9239 < 64) && (g_6212.m_.r().geti(((y_3_9239 * 128) + x_2_9226)) == 22)) {
                y_3_9239 = y_3_9239 + 1;
            }
            g_6212.rim_.r().seti(x_2_9226, y_3_9239);;
            x_2_9226 = x_2_9226 + 1;
        }
        p_3_9250 = 0;;
        'l10: while (p_3_9250 < n_6226) {
            if (g_6212.m_.r().geti(p_3_9250) != 22) {
                X_4_9192 = g_6212.wx_.r().get(p_3_9250);;
                z_4_9195 = gz_6245.get(p_3_9250);;
                h_4_9198 = g_6212.wh_.r().get(p_3_9250);;
                e_6247 = ((0.02 * z_4_9195) + 0.01);
                nx_6248 = ((-((self.f_at_908(&hm_6219, (X_4_9192 + e_6247), z_4_9195, X0_6215, DX_6216, Z0_6217, DZ_6218, NX_6213, NZ_6214) - self.f_at_908(&hm_6219, (X_4_9192 - e_6247), z_4_9195, X0_6215, DX_6216, Z0_6217, DZ_6218, NX_6213, NZ_6214)))) / (2.0 * e_6247));
                nn_6249 = ((-((self.f_at_908(&hm_6219, X_4_9192, (z_4_9195 + e_6247), X0_6215, DX_6216, Z0_6217, DZ_6218, NX_6213, NZ_6214) - self.f_at_908(&hm_6219, X_4_9192, (z_4_9195 - e_6247), X0_6215, DX_6216, Z0_6217, DZ_6218, NX_6213, NZ_6214)))) / (2.0 * e_6247));
                l_6250 = m::sqrt((((nx_6248 * nx_6248) + (nn_6249 * nn_6249)) + 1.0));
                i_6221 = 0;;
                'l11: while (i_6221 < 3) {
                    v_6251 = LD_6243.get(i_6221);
                    hv_6252 = m::sqrt(((v_6251[0] * v_6251[0]) + (v_6251[2] * v_6251[2])));
                    vx_6253 = (v_6251[0] / hv_6252);
                    vz_6254 = (v_6251[2] / hv_6252);
                    hor_6255 = -1.0;
                    { let t7 = (g_6212.t_.r().get(i_6221)); let t8 = p_3_9250; let t9 = self.f_tone_910((((((nx_6248 * v_6251[0]) + v_6251[1]) + (nn_6249 * v_6251[2])) / l_6250) / v_6251[1])); t7.seti(t8, t9); };
                    if ((i_6221 == 1) && (g_6212.m_.r().geti(p_3_9250) == 1)) {
                        g_6212.t_.r().at(i_6221).seti(p_3_9250, (if (nx_6248 < (-0.12)) { 3 } else { 1 }));;
                    }
                    d_6256 = 0.03;
                    'l12: while (d_6256 < 3.6) {
                        if ((i_6221 == 1) && ((z_4_9195 + (vz_6254 * d_6256)) > 4.2)) {
                            break 'l12;
                        }
                        if ((z_4_9195 + (vz_6254 * d_6256)) < 0.9) {
                            break 'l12;
                        }
                        q_5_9203 = (((self.f_at_908(&bm_6220, (X_4_9192 + (vx_6253 * d_6256)), (z_4_9195 + (vz_6254 * d_6256)), X0_6215, DX_6216, Z0_6217, DZ_6218, NX_6213, NZ_6214) - h_4_9198) - 0.004) / d_6256);;
                        if (q_5_9203 > hor_6255) {
                            hor_6255 = q_5_9203;;
                        }
                        d_6256 = (d_6256 * 1.16);;
                    }
                    g_6212.s_.r().at(i_6221).set(p_3_9250, hor_6255);;
                    i_6221 = i_6221 + 1;
                }
                x_3_9227 = ((p_3_9250 % 128) as f64);;
                y_4_9240 = (i32f(((p_3_9250 as f64) / 128.0)) | i32i(0));;
                g_6212.fr_.r().set(p_3_9250, ((0.15 + (0.75 * g_6212.nz_.r().get((((i32i(i64f(m::floor(((y_4_9240 as f64) * 1.6)))) & i32i(63)) * 256) + (i32f(x_3_9227) & i32i(255)))))) + (if (g_6212.m_.r().geti(p_3_9250) == 1) { 0.12 } else { 0.0 })));;
                if (nn_6249 > 0.5) {
                    { let t10 = g_6212.fr_.get(); let t11 = p_3_9250; let t12 = t10.get(t11); let t13 = (t12 + 0.3); t10.set(t11, t13);  };
                }
                q_6_9204 = ((x_3_9227 - 10.0) / 19.0);;
                r_6_9218 = (((y_4_9240 - 57) as f64) / 6.4);;
                if (((q_6_9204 * q_6_9204) + (r_6_9218 * r_6_9218)) < 0.8) {
                    g_6212.fr_.r().seti(p_3_9250, 9);;
                    i_6221 = 0;;
                    'l13: while (i_6221 < 3) {
                        g_6212.s_.r().at(i_6221).seti(p_3_9250, 9);;
                        i_6221 = i_6221 + 1;
                    }
                    if ((y_4_9240 > 58) && (g_6212.nz_.r().get((((i32i((y_4_9240 * 5)) & i32i(63)) * 256) + (i32f((x_3_9227 * 6.0)) & i32i(255)))) > 0.56)) {
                        g_6212.m_.r().seti(p_3_9250, 15);;
                        i_6221 = 0;;
                        'l14: while (i_6221 < 3) {
                            g_6212.t_.r().at(i_6221).seti(p_3_9250, 2);;
                            g_6212.s_.r().at(i_6221).seti(p_3_9250, (-1));;
                            i_6221 = i_6221 + 1;
                        }
                    }
                }
            }
            p_3_9250 = p_3_9250 + 1;
        }
        i_6221 = 0;;
        'l15: while (i_6221 < 3) {
            self.f_anon_911(&g_6212, i_6221, n_6226);
            self.f_anon_912(&g_6212, i_6221, n_6226);
            i_6221 = i_6221 + 1;
        }
        g_6212.rail_.set(Arr::<[f64; 2]>::of(vec![]));;
        x_4_9228 = 62;;
        'l16: while (x_4_9228 <= 105) {
            y_5_9241 = i64f(m::round((31.0 - ((((x_4_9228 - 62) * 14) as f64) / 43.0))));;
            let _ = g_6212.rail_.r().push([(x_4_9228 as f64), (y_5_9241 as f64)]);
            self.f_put_913(x_4_9228, y_5_9241, 21.0, 0.0, 1.0, 0.2, f64::NAN, &g_6212, &LD_6243);
            self.f_put_913(x_4_9228, (y_5_9241 + 1), 6.0, 0.0, (-0.2), 1.0, f64::NAN, &g_6212, &LD_6243);
            if (((x_4_9228 - 62) % 7) == 3) {
                j_3_9186 = (y_5_9241 + 2);;
                'l17: while (((j_3_9186 < 60) && ((g_6212.m_.r().geti(((j_3_9186 * 128) + x_4_9228)) == 22) || (g_6212.m_.r().geti(((j_3_9186 * 128) + x_4_9228)) == 1))) && (j_3_9186 < (y_5_9241 + 8))) {
                    self.f_put_913(x_4_9228, j_3_9186, 6.0, 0.0, 0.0, 1.0, f64::NAN, &g_6212, &LD_6243);
                    j_3_9186 = j_3_9186 + 1;
                }
            }
            x_4_9228 = x_4_9228 + 1;
        }
        y_6_9242 = 34;;
        'l18: while (y_6_9242 <= 38) {
            x_5_9229 = 101;;
            'l19: while (x_5_9229 <= 127) {
                q_7_9205 = (((x_5_9229 - 114) as f64) / 12.5);;
                r_7_9219 = (((y_6_9242 - 36) as f64) / 2.4);;
                l_3_9258 = ((q_7_9205 * q_7_9205) + (r_7_9219 * r_7_9219));;
                if (l_3_9258 <= 1.0) {
                    self.f_put_913(x_5_9229, y_6_9242, ((if (l_3_9258 > 0.72) { 21 } else { 8 }) as f64), 0.0, 1.0, 0.1, f64::NAN, &g_6212, &LD_6243);
                    g_6212.s_.r().at(0).seti(((y_6_9242 * 128) + x_5_9229), (-1));;
                }
                x_5_9229 = x_5_9229 + 1;
            }
            y_6_9242 = y_6_9242 + 1;
        }
        x_6_9230 = 101;;
        'l20: while (x_6_9230 <= 127) {
            q_8_9206 = (((x_6_9230 - 114) as f64) / 12.5);;
            y_7_9243 = (36 + i64f(m::round((2.4 * m::sqrt(m::max(0.0, (1.0 - (q_8_9206 * q_8_9206))))))));;
            j_4_9187 = 1;;
            'l21: while (j_4_9187 <= 3) {
                self.f_put_913(x_6_9230, (y_7_9243 + j_4_9187), ((if (((x_6_9230 - 101) % 5) == 0) { 6 } else { 3 }) as f64), (-0.3), (-0.1), 1.0, f64::NAN, &g_6212, &LD_6243);
                i_6221 = 0;;
                'l22: while (i_6221 < 3) {
                    g_6212.t_.r().at(i_6221).seti((((y_7_9243 + j_4_9187) * 128) + x_6_9230), (if (((x_6_9230 - 101) % 5) == 0) { 1 } else { 2 }));;
                    i_6221 = i_6221 + 1;
                }
                j_4_9187 = j_4_9187 + 1;
            }
            x_6_9230 = x_6_9230 + 1;
        }
        y_8_9244 = 37;;
        'l23: while (y_8_9244 <= 42) {
            x_7_9231 = (101 - ((y_8_9244 - 36) * 2));;
            'l24: while (x_7_9231 < (104 - (y_8_9244 - 36))) {
                if (x_7_9231 > 88) {
                    self.f_put_913(x_7_9231, y_8_9244, 8.0, 0.0, 1.0, 0.1, f64::NAN, &g_6212, &LD_6243);
                }
                x_7_9231 = x_7_9231 + 1;
            }
            y_8_9244 = y_8_9244 + 1;
        }
        self.f_box_915(66, 45, 1, 1, 6, f64::NAN, &g_6212, &LD_6243);
        self.f_box_915(59, 42, 6, 4, 3, f64::NAN, &g_6212, &LD_6243);
        self.f_box_915(80, 41, 3, 3, 3, f64::NAN, &g_6212, &LD_6243);
        self.f_dome_914(87, 43, 6, 6, 3, &self.f_hab_916(87, 43, 6, 6), &g_6212, &LD_6243);
        self.f_dome_914(72, 46, 9, 10, 3, &self.f_hab_916(72, 46, 9, 10), &g_6212, &LD_6243);
        self.f_vline_919(77, 32, 6, 6, &g_6212, &LD_6243);
        self.f_dome_914(82, 46, 3, 5, 3, &{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64, a2_: f64, a3_: f64| -> f64 { { let mut x_6328: f64 = a0_; let mut y_6329: f64 = a1_;         return ((if (y_6329 == 46.0) { 7 } else { (if (((x_6328 > 80.0) && (x_6328 < 84.0)) && (y_6329 > 42.0)) { 18 } else { 3 }) }) as f64);
 } }); FnV::of(r_) }, &g_6212, &LD_6243);
        self.f_hl2_920(94, 47, 10, &g_6212, &LD_6243);
        self.f_box_915(96, 33, 6, 2, 3, f64::NAN, &g_6212, &LD_6243);
        self.f_box_915(96, 44, 6, 3, 3, f64::NAN, &g_6212, &LD_6243);
        self.f_box_915(96, 35, 6, 9, 4, f64::NAN, &g_6212, &LD_6243);
        y_9_9245 = 35;;
        'l25: while (y_9_9245 < 44) {
            x_8_9232 = 96;;
            'l26: while (x_8_9232 < 102) {
                p_4_9251 = ((y_9_9245 * 128) + x_8_9232);;
                g_6212.ly_.r().seti(p_4_9251, 3);;
                x_8_9232 = x_8_9232 + 1;
            }
            y_9_9245 = y_9_9245 + 1;
        }
        self.f_dome_914(44, 46, 16, 18, 4, &{  let r_: std::rc::Rc<dyn Fn(&W, f64, f64, f64, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64, a1_: f64, a2_: f64, a3_: f64| -> f64 { { let mut x_6339: f64 = a0_; let mut y_6340: f64 = a1_; let mut a_6341: f64 = a2_; let mut b_6342: f64 = a3_;         let mut u_6343: f64 = f64::NAN;
        let mut rib_6344: bool = false;
        let mut ed_6345: bool = false;
        let mut tr_6346: f64 = f64::NAN;
        let mut ti_6347: f64 = f64::NAN;
        let mut nq_6348: f64 = f64::NAN;
        let mut up_6349: f64 = f64::NAN;
        u_6343 = (a_6341 / m::sqrt(m::max(0.02, (1.0 - (b_6342 * b_6342)))));
        rib_6344 = ((((m::abs((m::abs(u_6343) - 0.36)) < 0.035) || (m::abs((m::abs(u_6343) - 0.76)) < 0.045)) || (y_6340 == 40.0)) || (y_6340 == 33.0));
        ed_6345 = (((a_6341 * a_6341) + (b_6342 * b_6342)) > 0.885);
        if (y_6340 >= 45.0) {
            return ((if ((y_6340 == 46.0) && (((x_6339 - 28.0) % 4.0) == 1.0)) { 7 } else { 3 }) as f64);
        }
        if ed_6345 {
            return 13.0;
        }
        tr_6346 = (if (m::abs((x_6339 - 47.0)) < 7.0) { (13.4 - (((x_6339 - 47.0) * (x_6339 - 47.0)) * 0.17)) } else { 0.0 });
        ti_6347 = (if (x_6339 < 40.0) { (4.5 + ((x_6339 - 30.0) * 0.42)) } else { (if (x_6339 > 52.0) { (6.5 - ((x_6339 - 52.0) * 0.35)) } else { 4.0 }) });
        nq_6348 = w_.f_hsh_84_0((((i32f(x_6339) >> (1 & 31)) * 7) + ((i32f(y_6340) >> (1 & 31)) * 31)));
        up_6349 = (45.0 - y_6340);
        if ((tr(tr_6346) && (up_6349 > ((7 - (i32f(x_6339) & i32i(1))) as f64))) && (up_6349 < (tr_6346 + ((w_.f_hsh_84_1((x_6339 * 3.1)) - 0.5) * 2.0)))) {
            return ((if (up_6349 > ((tr_6346 - 2.4) - nq_6348)) { 11 } else { (if (nq_6348 > 0.45) { 10 } else { 9 }) }) as f64);
        }
        if ((((x_6339 == 47.0) || (x_6339 == 46.0)) && (up_6349 <= 8.0)) && (up_6349 > 2.0)) {
            return 12.0;
        }
        if (up_6349 < (ti_6347 + ((w_.f_hsh_84_1(((x_6339 * 5.7) + 2.0)) - 0.5) * 2.4))) {
            return ((if (up_6349 < 2.0) { 12 } else { (if (up_6349 > (ti_6347 - 1.4)) { 11 } else { (if (w_.f_hsh_84_1(((x_6339 * 9.0) + (y_6340 * 3.0))) > 0.93) { 20 } else { (if (nq_6348 > 0.5) { 10 } else { 9 }) }) }) }) as f64);
        }
        return ((if rib_6344 { 13 } else { 4 }) as f64);
 } }); FnV::of(r_) }, &g_6212, &LD_6243);
        y_10_9246 = 28;;
        'l27: while (y_10_9246 < 45) {
            x_9_9233 = 28;;
            'l28: while (x_9_9233 <= 60) {
                p_5_9252 = ((y_10_9246 * 128) + x_9_9233);;
                if ((((g_6212.m_.r().geti(p_5_9252) == 4) || (g_6212.m_.r().geti(p_5_9252) == 13)) || ((g_6212.m_.r().geti(p_5_9252) >= 9) && (g_6212.m_.r().geti(p_5_9252) <= 12))) || (g_6212.m_.r().geti(p_5_9252) == 20)) {
                    g_6212.m2_.r().seti(p_5_9252, (if (((x_9_9233 - 44) % 6) == 3) { 6 } else { 3 }));;
                    g_6212.st_.r().set(p_5_9252, (((45 - y_10_9246) as f64) / 17.0));;
                    i_6221 = 0;;
                    'l29: while (i_6221 < 3) {
                        g_6212.t2_.r().at(i_6221).seti(p_5_9252, g_6212.t_.r().at(i_6221).geti(p_5_9252));;
                        i_6221 = i_6221 + 1;
                    }
                }
                x_9_9233 = x_9_9233 + 1;
            }
            y_10_9246 = y_10_9246 + 1;
        }
        y_11_9247 = 43;;
        'l30: while (y_11_9247 <= 58) {
            x_10_9234 = 101;;
            'l31: while (x_10_9234 < 104) {
                self.f_put_913(x_10_9234, y_11_9247, 18.0, 0.0, -1.0, -1.0, f64::NAN, &g_6212, &LD_6243);
                { let t20 = (g_6212.t_.r().get(0)); let t21 = ((y_11_9247 * 128) + x_10_9234); let t22 = { let t17 = (g_6212.t_.r().get(1)); let t18 = ((y_11_9247 * 128) + x_10_9234); let t19 = { let t14 = (g_6212.t_.r().get(2)); let t15 = ((y_11_9247 * 128) + x_10_9234); let t16 = 1; t14.seti(t15, t16); t16 }; t17.seti(t18, t19); t19 }; t20.seti(t21, t22); };
                x_10_9234 = x_10_9234 + 1;
            }
            y_11_9247 = y_11_9247 + 1;
        }
        y_12_9248 = 40;;
        'l32: while (y_12_9248 <= 61) {
            x_11_9235 = 103;;
            'l33: while (x_11_9235 < 128) {
                'c33: {
                    if (x_11_9235 < 107) {
                        if ((y_12_9248 > 40) || ((x_11_9235 > 103) && (x_11_9235 < 106))) {
                            self.f_put_913(x_11_9235, y_12_9248, ((if (y_12_9248 > 58) { 6 } else { 3 }) as f64), (if (x_11_9235 == 103) { -1.0 } else { 0.1 }), (if (y_12_9248 < 42) { 0.8 } else { 0.3 }), (if (x_11_9235 > 105) { (-0.2) } else { 0.6 }), 2.0, &g_6212, &LD_6243);
                        }
                        break 'c33;
                    }
                    q_9_9207 = (((42 + (if (x_11_9235 > 119) { 1 } else { 0 })) + (if (x_11_9235 > 124) { 1 } else { 0 })) - (if ((x_11_9235 > 109) && (x_11_9235 < 116)) { 1 } else { 0 }));;
                    if (y_12_9248 < q_9_9207) {
                        break 'c33;
                    }
                    i_6221 = (y_12_9248 - q_9_9207);;
                    j_5_9188 = ((x_11_9235 - 108) % 7);;
                    self.f_put_913(x_11_9235, y_12_9248, ((if (y_12_9248 > 58) { 6 } else { (if (y_12_9248 == 55) { 7 } else { (if (((j_5_9188 == 6) && (i_6221 > 0)) && (y_12_9248 < 54)) { 21 } else { (if ((((y_12_9248 > 49) && (y_12_9248 < 53)) && (j_5_9188 > 0)) && (j_5_9188 < 5)) { 5 } else { 3 }) }) }) }) as f64), (if (i_6221 < 2) { (-0.5) } else { (-0.1) }), (if (i_6221 < 2) { 1.0 } else { (if (i_6221 < 5) { 0.6 } else { (if (i_6221 < 8) { 0.3 } else { 0.1 }) }) }), (if (i_6221 < 2) { 0.2 } else { 0.8 }), 2.0, &g_6212, &LD_6243);
                    if (((j_5_9188 == 6) && (i_6221 > 0)) && (y_12_9248 < 54)) {
                        j_6_9189 = 0;;
                        'l34: while (j_6_9189 < 3) {
                            g_6212.t_.r().at(j_6_9189).seti(((y_12_9248 * 128) + x_11_9235), 1);;
                            j_6_9189 = j_6_9189 + 1;
                        }
                    }
                }
                x_11_9235 = x_11_9235 + 1;
            }
            y_12_9248 = y_12_9248 + 1;
        }
        self.f_pool2_922(&g_6212.la_.get(), 73, 49, 24, 8, 1.0, n_6226);
        self.f_pool2_922(&g_6212.la_.get(), 87, 46, 13, 5, 0.8, n_6226);
        self.f_pool2_922(&g_6212.la_.get(), 101, 59, 22, 7, 1.0, n_6226);
        self.f_pool2_922(&g_6212.la_.get(), 114, 37, 18, 5, 0.7, n_6226);
        self.f_pool2_922(&g_6212.lb_.get(), 44, 48, 33, 10, 1.0, n_6226);
        p_6_9253 = 0;;
        'l35: while (p_6_9253 < n_6226) {
            if (((g_6212.m_.r().geti(p_6_9253) == 22) || (g_6212.m_.r().geti(p_6_9253) == 1)) || (g_6212.m_.r().geti(p_6_9253) == 5)) {
                g_6212.la_.r().seti(p_6_9253, 0);;
                g_6212.lb_.r().seti(p_6_9253, 0);;
            }
            p_6_9253 = p_6_9253 + 1;
        }
        g_6212.sr_.set(Ta::<f32>::new(128.0));;
        x_12_9236 = 0;;
        'l36: while (x_12_9236 < 128) {
            { let t23 = g_6212.sr_.get(); let t24 = x_12_9236; let t25 = ((0.16 * self.f_wnoise_85((((x_12_9236 as f64) * 0.055) + 4.0), 9.0)) + (0.05 * self.f_wnoise_85(((x_12_9236 as f64) * 0.2), 3.0))); t23.set(t24, t25); };
            x_12_9236 = x_12_9236 + 1;
        }
        {  let t26 = self.f_mkStars_623(130, 30, 5); g_6212.star_.set(t26); };
        {  let t27 = self.f_mkGlobe_625(84, 9.5, 3.6, 0.35, &self.f_bandTex_626(4, &Arr::<f64>::of(vec![1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0]), 26, &Arr::<Arr<f64>>::of(vec![]))); g_6212.globe_.set(t27); };
        {  let t28 = self.f_spr_923(&Arr::<Sym>::of(vec![Sym(134), Sym(135), Sym(136), Sym(137), Sym(138), Sym(138), Sym(139), Sym(140), Sym(141), Sym(142), Sym(143)])); g_6212.rov_.set(t28); };
        {  let t29 = self.f_spr_923(&Arr::<Sym>::of(vec![Sym(144), Sym(144), Sym(145), Sym(145), Sym(146)])); g_6212.bed_.set(t29); };
        {  let t30 = self.f_spr_923(&Arr::<Sym>::of(vec![Sym(147), Sym(148), Sym(149), Sym(148), Sym(150), Sym(151), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155)])); g_6212.lan_.set(t30); };
        {  let t31 = self.f_spr_923(&Arr::<Sym>::of(vec![Sym(156), Sym(157), Sym(158), Sym(159), Sym(160)])); g_6212.far_.set(t31); };
        {  let t32 = self.f_spr_923(&Arr::<Sym>::of(vec![Sym(161), Sym(161), Sym(162)])); g_6212.box__.set(t32); };
        return g_6212.clone();
    }

    fn f_clamp_2_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_pal_941(&self, n_6655: i64, w_6620: &Ta<f64>, tw_6626: [f64; 3]) -> [f64; 3] {
        let mut r_6656: f64 = f64::NAN;
        let mut gg_6657: f64 = f64::NAN;
        let mut b_6658: f64 = f64::NAN;
        let mut i_6659: i64 = 0;
        let mut j_6660: i64 = 0;
        let mut c_6661: [f64; 3] = <[f64; 3]>::u();
        let mut m_6662: f64 = f64::NAN;
        r_6656 = 1e-7;
        gg_6657 = 1e-7;
        b_6658 = 1e-7;
        i_6659 = 0;;
        'l1: while (i_6659 < 12) {
            if (w_6620.get(i_6659) > 0.001) {
                j_6660 = 0;;
                'l2: while (j_6660 < 3) {
                    if (vg(&tw_6626, j_6660) > 0.001) {
                        c_6661 = self.g_PAL_6135.at(i_6659).at(j_6660).get(n_6655);;
                        m_6662 = (w_6620.get(i_6659) * vg(&tw_6626, j_6660));;
                        r_6656 = (r_6656 + (c_6661[0] * m_6662));;
                        gg_6657 = (gg_6657 + (c_6661[1] * m_6662));;
                        b_6658 = (b_6658 + (c_6661[2] * m_6662));;
                    }
                    j_6660 = j_6660 + 1;
                }
            }
            i_6659 = i_6659 + 1;
        }
        return [r_6656, gg_6657, b_6658];
    }

    fn f_scl_5(&self, c_327: [f64; 3], k_328: f64) -> [f64; 3] {
        let mut c_2_6893: [f64; 3] = <[f64; 3]>::u();
        c_2_6893 = self.f_C_1(c_327);;
        return [(self.f_clamp_2_1(i64f(m::round((c_2_6893[0] * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6893[1] * k_328))), 0, 255) as f64), (self.f_clamp_2_1(i64f(m::round((c_2_6893[2] * k_328))), 0, 255) as f64)];
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_mix_4(&self, a_324: [f64; 3], b_325: [f64; 3], t_326: f64) -> [f64; 3] {
        let mut a_2_6891: [f64; 3] = <[f64; 3]>::u();
        let mut b_2_6892: [f64; 3] = <[f64; 3]>::u();
        a_2_6891 = self.f_C_1(a_324);;
        b_2_6892 = self.f_C_1(b_325);;
        return [(i64f(m::round((a_2_6891[0] + ((b_2_6892[0] - a_2_6891[0]) * t_326)))) as f64), (i64f(m::round((a_2_6891[1] + ((b_2_6892[1] - a_2_6891[1]) * t_326)))) as f64), (i64f(m::round((a_2_6891[2] + ((b_2_6892[2] - a_2_6891[2]) * t_326)))) as f64)];
    }

    fn f_eas_940(&self, key_6651: Sym, to_6652: f64, up_6653: f64, dn_6654: f64, S_6608: &R<S4>, first_6617: bool, dt_6609: f64) -> f64 {
        { let t0 = key_6651; let t1 = (if first_6617 { (to_6652 + 1e-9) } else { (S_6608.dg(key_6651) + self.f_clamp_2_2((to_6652 - S_6608.dg(key_6651)), ((-dt_6609) / dn_6654), (dt_6609 / up_6653))) }); S_6608.ds(t0, t1); };
        return S_6608.dg(key_6651);
    }

    fn f_sm_943(&self, T_6666: &Arr<f64>, w_6620: &Ta<f64>) -> f64 {
        let mut r_6667: f64 = f64::NAN;
        let mut i_6668: i64 = 0;
        r_6667 = 1e-7;
        i_6668 = 0;;
        'l1: while (i_6668 < 12) {
            r_6667 = (r_6667 + (T_6666.get(i_6668) * w_6620.get(i_6668)));;
            i_6668 = i_6668 + 1;
        }
        return r_6667;
    }

    fn f_k3_942(&self, d_6663: [f64; 3], u_6664: [f64; 3], n_6665: [f64; 3], D_6623: f64, Us_6625: f64, N_6624: f64) -> [f64; 3] {
        let mut d_2_9444: [f64; 3] = <[f64; 3]>::u();
        let mut u_2_9445: [f64; 3] = <[f64; 3]>::u();
        let mut n_2_9446: [f64; 3] = <[f64; 3]>::u();
        d_2_9444 = self.f_C_1(d_6663);;
        u_2_9445 = self.f_C_1(u_6664);;
        n_2_9446 = self.f_C_1(n_6665);;
        return [(((d_2_9444[0] * D_6623) + (u_2_9445[0] * Us_6625)) + (n_2_9446[0] * N_6624)), (((d_2_9444[1] * D_6623) + (u_2_9445[1] * Us_6625)) + (n_2_9446[1] * N_6624)), (((d_2_9444[2] * D_6623) + (u_2_9445[2] * Us_6625)) + (n_2_9446[2] * N_6624))];
    }

    fn f_mkLut_926(&self, S_6388: &R<S4>, L_6389: [f64; 3], A_6390: [f64; 3], inn_6391: [f64; 3], winC_6392: [f64; 3]) {
        let mut U_6393: Ta<f32> = <Ta<f32>>::u();
        let mut m_6394: i64 = 0;
        let mut t_6395: i64 = 0;
        let mut j_6396: i64 = 0;
        let mut k_6397: i64 = 0;
        let mut f_6398: [f64; 6] = <[f64; 6]>::u();
        let mut s_6399: [f64; 6] = <[f64; 6]>::u();
        let mut b_6400: f64 = f64::NAN;
        let mut v_6401: f64 = f64::NAN;
        U_6393 = S_6388.LU_.get();
        k_6397 = 0;
        f_6398 = [0.0, 0.0, 0.52, 0.86, 0.95, 1.06];
        s_6399 = [0.72, 1.0, 0.5, 0.0, 0.0, 0.0];
        m_6394 = 0;;
        'l1: while (m_6394 < 22) {
            t_6395 = 0;;
            'l2: while (t_6395 < 6) {
                j_6396 = 0;;
                'l3: while (j_6396 < 3) {
                    b_6400 = vg(&self.g_MATS_6159.at(m_6394), j_6396);
                    if (m_6394 == 5) {
                        v_6401 = vg(&winC_6392, j_6396);;
                    } else {
                        if ((((m_6394 == 4) || (m_6394 == 13)) || ((m_6394 >= 9) && (m_6394 <= 12))) || (m_6394 == 20)) {
                            v_6401 = (((b_6400 * vg(&inn_6391, j_6396)) / 255.0) * (if (m_6394 == 4) { 0.7 } else { 1.0 }));;
                        } else {
                            v_6401 = ((b_6400 / 255.0) * ((vg(&L_6389, j_6396) * vg(&f_6398, t_6395)) + (vg(&A_6390, j_6396) * vg(&s_6399, t_6395))));;
                        }
                    }
                    U_6393.set({ let o_ = k_6397; k_6397 = o_ + 1; o_ }, (if (v_6401 > 255.0) { 255.0 } else { v_6401 }));;
                    j_6396 = j_6396 + 1;
                }
                t_6395 = t_6395 + 1;
            }
            m_6394 = m_6394 + 1;
        }
    }

    fn f_rover_937(&self, S_6564: &R<S4>, md_6565: Sym, dt_6566: f64, first_6567: bool) {
        let mut R_6568: R<S9> = <R<S9>>::u();
        let mut to_6569: f64 = f64::NAN;
        let mut dig_6570: i64 = 0;
        let mut arm_6571: f64 = f64::NAN;
        let mut sp_6572: f64 = f64::NAN;
        let mut tip_6573: i64 = 0;
        let mut foil_6574: i64 = 0;
        let mut wing_6575: i64 = 0;
        let mut q_6576: f64 = f64::NAN;
        let mut v_6577: f64 = f64::NAN;
        R_6568 = S_6564.R_.get();
        to_6569 = R_6568.x_.get();
        dig_6570 = 0;
        arm_6571 = 0.0;
        sp_6572 = 6.0;
        tip_6573 = 0;
        foil_6574 = 0;
        wing_6575 = 0;
        if (md_6565 == Sym(174)) {
            if (R_6568.ph_.get() == 0.0) {
                to_6569 = 32.0;;
                if (m::abs((R_6568.x_.get() - 32.0)) < 0.3) {
                    arm_6571 = 1.0;;
                    if (R_6568.arm_.get() > 0.95) {
                        dig_6570 = 1;;
                        {  let t0 = R_6568.load_.get(); let t1 = (t0 + (dt_6566 / 9.0)); R_6568.load_.set(t1);  };
                    }
                    if (R_6568.load_.get() >= 1.0) {
                        R_6568.load_.set(1.0);;
                        R_6568.ph_.set(1.0);;
                    }
                } else {
                    if ((R_6568.arm_.get() > 0.05) && (m::abs((R_6568.x_.get() - 32.0)) > 3.0)) {
                        to_6569 = R_6568.x_.get();;
                    }
                }
            } else {
                if (R_6568.ph_.get() == 1.0) {
                    if (R_6568.arm_.get() > 0.05) {
                        to_6569 = R_6568.x_.get();;
                    } else {
                        to_6569 = 74.0;;
                        if (R_6568.x_.get() > 73.7) {
                            R_6568.ph_.set(2.0);;
                        }
                    }
                } else {
                    tip_6573 = 1;;
                    to_6569 = R_6568.x_.get();;
                    if (R_6568.tip_.get() > 0.95) {
                        R_6568.load_.set(m::max(0.0, (R_6568.load_.get() - (dt_6566 / 2.6))));;
                    }
                    if (R_6568.load_.get() <= 0.0) {
                        R_6568.tip2_.set(1.0);;
                        tip_6573 = 0;;
                        if (R_6568.tip_.get() < 0.05) {
                            R_6568.ph_.set(0.0);;
                        }
                    }
                }
            }
        } else {
            if (md_6565 == Sym(175)) {
                to_6569 = 56.0;;
                foil_6574 = (if (m::abs((R_6568.x_.get() - 56.0)) < 0.5) { 1 } else { 0 });;
            }
            if (md_6565 == Sym(176)) {
                to_6569 = 80.0;;
                if (m::abs((R_6568.x_.get() - to_6569)) < 0.5) {
                    arm_6571 = 0.75;;
                    dig_6570 = (if (R_6568.arm_.get() > 0.7) { 2 } else { 0 });;
                }
            }
            if (md_6565 == Sym(177)) {
                to_6569 = 97.0;;
            }
            if (md_6565 == Sym(168)) {
                to_6569 = 117.0;;
            }
            if (md_6565 == Sym(178)) {
                arm_6571 = 0.9;;
                sp_6572 = 4.0;;
                if (R_6568.x_.get() < 38.0) {
                    R_6568.dir_.set(1.0);;
                }
                if (R_6568.x_.get() > 72.0) {
                    R_6568.dir_.set(-1.0);;
                }
                to_6569 = ((if (R_6568.dir_.get() > 0.0) { 73 } else { 37 }) as f64);;
                dig_6570 = 3;;
                R_6568.load_.set(m::min(1.0, (R_6568.load_.get() + (dt_6566 / 40.0))));;
            }
            if (md_6565 == Sym(179)) {
                to_6569 = 32.0;;
                if (m::abs((R_6568.x_.get() - to_6569)) < 0.5) {
                    arm_6571 = 1.0;;
                    dig_6570 = (if (R_6568.arm_.get() > 0.95) { 4 } else { 0 });;
                    R_6568.load_.set(m::min(1.0, (R_6568.load_.get() + (dt_6566 / 20.0))));;
                }
            }
            if (md_6565 == Sym(180)) {
                if (S_6564.d[7].get() > 1.5) {
                    sp_6572 = 4.0;;
                    to_6569 = (if (S_6564.d[2].get() > 0.0) { self.f_clamp_2_0(((S_6564.d[18].get() * 0.42) + 40.0), 34, 73) } else { R_6568.x_.get() });;
                } else {
                    sp_6572 = 5.0;;
                    wing_6575 = 1;;
                    if (R_6568.x_.get() < 36.0) {
                        R_6568.dir_.set(1.0);;
                    }
                    if (R_6568.x_.get() > 72.0) {
                        R_6568.dir_.set(-1.0);;
                    }
                    to_6569 = ((if (R_6568.dir_.get() > 0.0) { 73 } else { 35 }) as f64);;
                    q_6576 = ((R_6568.x_.get() - 40.0) - S_6564.d[18].get());;
                    R_6568.dk_.set(((if (((S_6564.d[2].get() > 0.0) && (q_6576 > -26.0)) && (q_6576 < 11.0)) { 1 } else { 0 }) as f64));;
                    if tr(R_6568.dk_.get()) {
                        to_6569 = R_6568.x_.get();;
                    }
                }
            }
            if (md_6565 == Sym(181)) {
                sp_6572 = 2.5;;
                if (R_6568.x_.get() < 36.0) {
                    R_6568.dir_.set(1.0);;
                }
                if (R_6568.x_.get() > 72.0) {
                    R_6568.dir_.set(-1.0);;
                }
                to_6569 = ((if (R_6568.dir_.get() > 0.0) { 73 } else { 35 }) as f64);;
            }
            if (md_6565 == Sym(182)) {
                sp_6572 = 5.0;;
                if (R_6568.x_.get() < 36.0) {
                    R_6568.dir_.set(1.0);;
                }
                if (R_6568.x_.get() > 72.0) {
                    R_6568.dir_.set(-1.0);;
                }
                to_6569 = ((if (R_6568.dir_.get() > 0.0) { 73 } else { 35 }) as f64);;
            }
            if (md_6565 == Sym(183)) {
                to_6569 = 58.0;;
            }
            if ((md_6565 != Sym(178)) && (md_6565 != Sym(179))) {
                R_6568.ph_.set(((if (R_6568.load_.get() > 0.5) { 1 } else { 0 }) as f64));;
            } else {
                R_6568.ph_.set(((if (R_6568.load_.get() > 0.9) { 1 } else { 0 }) as f64));;
            }
        }
        if (((R_6568.x_.get() > 104.0) && (S_6564.d[19].get() > 0.05)) || ((((S_6564.d[19].get() > 0.05) && (to_6569 > 78.0)) && (R_6568.x_.get() > 74.0)) && (R_6568.x_.get() < 104.0))) {
            to_6569 = R_6568.x_.get();;
        }
        if (((R_6568.wing_.get() > 0.05) && (md_6565 == Sym(168))) || ((R_6568.wing_.get() > 0.05) && (md_6565 == Sym(177)))) {
            to_6569 = R_6568.x_.get();;
        }
        {  let t2 = R_6568.wing_.get(); let t3 = (t2 + self.f_clamp_2_2(((wing_6575 as f64) - R_6568.wing_.get()), ((-dt_6566) / 2.5), (dt_6566 / 2.5))); R_6568.wing_.set(t3);  };
        if (((R_6568.foil_.get() > 0.05) && !(foil_6574 != 0)) || ((R_6568.tip_.get() > 0.05) && (md_6565 != Sym(174)))) {
            to_6569 = R_6568.x_.get();;
        }
        if first_6567 {
            R_6568.x_.set(to_6569);;
            R_6568.arm_.set(arm_6571);;
            R_6568.foil_.set((foil_6574 as f64));;
            R_6568.wing_.set((wing_6575 as f64));;
            if (md_6565 == Sym(174)) {
                R_6568.arm_.set(1.0);;
                R_6568.load_.set(0.35);;
            }
        }
        v_6577 = (self.f_clamp_2_0((to_6569 - R_6568.x_.get()), (-1), 1) * sp_6572);
        {  let t4 = R_6568.v_.get(); let t5 = (t4 + self.f_clamp_2_2((v_6577 - R_6568.v_.get()), (-5.0 * dt_6566), (5.0 * dt_6566))); R_6568.v_.set(t5);  };
        if (m::abs((to_6569 - R_6568.x_.get())) < 0.25) {
            {  let t6 = R_6568.v_.get(); let t7 = (t6 * 0.8); R_6568.v_.set(t7);  };
        }
        {  let t8 = R_6568.x_.get(); let t9 = (t8 + (R_6568.v_.get() * dt_6566)); R_6568.x_.set(t9);  };
        {  let t10 = R_6568.a_.get(); let t11 = (t10 + ((R_6568.v_.get() * dt_6566) / 3.0)); R_6568.a_.set(t11);  };
        {  let t12 = R_6568.arm_.get(); let t13 = (t12 + self.f_clamp_2_2((arm_6571 - R_6568.arm_.get()), ((-dt_6566) / 1.6), (dt_6566 / 1.6))); R_6568.arm_.set(t13);  };
        {  let t14 = R_6568.tip_.get(); let t15 = (t14 + self.f_clamp_2_2(((tip_6573 as f64) - R_6568.tip_.get()), ((-dt_6566) / 1.8), (dt_6566 / 1.8))); R_6568.tip_.set(t15);  };
        {  let t16 = R_6568.foil_.get(); let t17 = (t16 + self.f_clamp_2_2(((foil_6574 as f64) - R_6568.foil_.get()), ((-dt_6566) / 3.0), (dt_6566 / 3.0))); R_6568.foil_.set(t17);  };
        if ((dig_6570 != 0) || (R_6568.arm_.get() > 0.6)) {
            {  let t18 = R_6568.dr_.get(); let t19 = (t18 - (dt_6566 * 5.0)); R_6568.dr_.set(t19);  };
        }
        R_6568.dig_.set((dig_6570 as f64));;
    }

    fn f_skyRows_928(&self, a_6448: [f64; 3], b_6449: [f64; 3], k_6450: i64, n_6451: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6452: i64 = 0;
        let mut u_6453: f64 = f64::NAN;
        let mut i_6454: i64 = 0;
        let mut r_6455: f64 = f64::NAN;
        let mut g_6456: f64 = f64::NAN;
        let mut q_6457: f64 = f64::NAN;
        let mut u_2_9312: f64 = f64::NAN;
        let mut u_3_9313: f64 = f64::NAN;
        y_6452 = 0;
        'l1: while (y_6452 < 34) {
            u_6453 = ((((i64f(m::floor(((y_6452 as f64) / 3.0))) * 3) + 1) as f64) / 26.0);
            u_2_9312 = (if (u_6453 > 1.0) { 1.0 } else { u_6453 });;
            u_3_9313 = ((u_2_9312 * u_2_9312) * (k_6450 as f64));;
            r_6455 = (a_6448[0] + ((b_6449[0] - a_6448[0]) * u_3_9313));
            g_6456 = (a_6448[1] + ((b_6449[1] - a_6448[1]) * u_3_9313));
            q_6457 = (a_6448[2] + ((b_6449[2] - a_6448[2]) * u_3_9313));
            i_6454 = ((y_6452 * 128) * 3);;
            'l2: while (i_6454 < (((y_6452 + 1) * 128) * 3)) {
                l_g_fb_5.set(i_6454, r_6455);;
                l_g_fb_5.set((i_6454 + 1), g_6456);;
                l_g_fb_5.set((i_6454 + 2), q_6457);;
                i_6454 = (i_6454 + 3);;
            }
            y_6452 = y_6452 + 1;
        }
    }

    fn f_px_20_0(&self, x_367: f64, y_368: f64, c_369: [f64; 3], a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6900: i64 = 0;
        let mut y_2_6901: i64 = 0;
        let mut c_2_6902: [f64; 3] = <[f64; 3]>::u();
        x_2_6900 = i64f(m::floor(x_367));;
        y_2_6901 = i64f(m::floor(y_368));;
        if (((((x_2_6900 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6900 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6901 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6901 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6902 = self.f_C_1(c_369);;
        i_371 = (((y_2_6901 * 128) + x_2_6900) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6902[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_6902[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_6902[2]);;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6902[0] - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6902[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6902[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_px_20_1(&self, x_367: i64, y_368: i64, c_369: [f64; 3], a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6900: i64 = 0;
        let mut y_2_6901: i64 = 0;
        let mut c_2_6902: [f64; 3] = <[f64; 3]>::u();
        x_2_6900 = x_367;;
        y_2_6901 = y_368;;
        if (((((x_2_6900 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6900 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6901 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6901 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6902 = self.f_C_1(c_369);;
        i_371 = (((y_2_6901 * 128) + x_2_6900) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6902[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_6902[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_6902[2]);;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6902[0] - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6902[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6902[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_milky_944(&self, g_6669: &R<S8>, a_6670: f64) {
        let mut x_6671: i64 = 0;
        let mut y_6672: i64 = 0;
        let mut v_6673: f64 = f64::NAN;
        x_6671 = 56;;
        'l1: while (x_6671 < 128) {
            y_6672 = 0;;
            'l2: while (y_6672 < 24) {
                v_6673 = (1.0 - (m::abs((((y_6672 - 24) as f64) + (((x_6671 - 56) as f64) * 0.36))) / 7.0));;
                if (v_6673 > 0.0) {
                    v_6673 = (v_6673 * (0.4 + g_6669.nz_.r().get((((i32i((y_6672 * 2)) & i32i(63)) * 256) + (i32i((x_6671 * 2)) & i32i(255))))));;
                    if (v_6673 > 0.35) {
                        self.f_px_20_1(x_6671, y_6672, [144.0, 160.0, 232.0], (a_6670 * (if (v_6673 > 0.75) { 0.5 } else { 0.28 })));
                    }
                }
                y_6672 = y_6672 + 1;
            }
            x_6671 = x_6671 + 1;
        }
    }

    fn f_corona_945(&self, cx_6674: i64, cy_6675: i64, c_6676: [f64; 3], a_6677: f64, t_6678: f64) {
        let mut x_6679: i64 = 0;
        let mut y_6680: i64 = 0;
        let mut r_6681: f64 = f64::NAN;
        let mut an_6682: f64 = f64::NAN;
        let mut q_6683: f64 = f64::NAN;
        y_6680 = (-13);;
        'l1: while (y_6680 < 9) {
            x_6679 = (-24);;
            'l2: while (x_6679 <= 24) {
                r_6681 = m::sqrt((((x_6679 * x_6679) as f64) + (((y_6680 * y_6680) as f64) * 2.2)));
                an_6682 = m::atan2(((y_6680 as f64) * 1.5), (x_6679 as f64));
                q_6683 = (1.0 - (r_6681 / ((17.0 + (5.0 * m::sin(((an_6682 * 3.0) + 1.0)))) + (2.0 * m::sin(((an_6682 * 5.0) + (t_6678 * 0.15)))))));
                if (q_6683 > 0.0) {
                    self.f_px_20_1((cx_6674 + x_6679), (cy_6675 + y_6680), c_6676, (((a_6677 * (i64f(m::ceil((q_6683 * 5.0))) as f64)) / 5.0) * q_6683));
                }
                x_6679 = x_6679 + 1;
            }
            y_6680 = y_6680 + 1;
        }
    }

    fn f_aaDisc_622(&self, cx_4161: i64, cy_4162: i64, r_4163: f64, c_4164: [f64; 3], a_4165: f64) {
        let mut R_4166: i64 = 0;
        let mut X_4167: i64 = 0;
        let mut Y_4168: i64 = 0;
        let mut j_4169: i64 = 0;
        let mut i_4170: i64 = 0;
        let mut d_4171: f64 = f64::NAN;
        let mut c_2_8257: [f64; 3] = <[f64; 3]>::u();
        let mut a_2_8258: f64 = f64::NAN;
        c_2_8257 = self.f_C_1(c_4164);;
        a_2_8258 = (if a_4165.is_nan() { 1.0 } else { a_4165 });;
        R_4166 = i64f(m::ceil((r_4163 + 1.0)));
        X_4167 = cx_4161;
        Y_4168 = cy_4162;
        j_4169 = (-R_4166);
        'l1: while (j_4169 <= R_4166) {
            i_4170 = (-R_4166);
            'l2: while (i_4170 <= R_4166) {
                d_4171 = ((r_4163 + 0.5) - m::sqrt((((((X_4167 + i_4170) - cx_4161) * ((X_4167 + i_4170) - cx_4161)) + (((Y_4168 + j_4169) - cy_4162) * ((Y_4168 + j_4169) - cy_4162))) as f64)));
                if (d_4171 > 0.0) {
                    self.f_px_20_1((X_4167 + i_4170), (Y_4168 + j_4169), c_2_8257, (a_2_8258 * m::min(1.0, d_4171)));
                }
                i_4170 = i_4170 + 1;
            }
            j_4169 = j_4169 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2_0((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0, 1);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_streams_929(&self, g_6458: &R<S8>, y0_6459: i64, y1_6460: i64, dr_6461: f64, sl_6462: f64, bend_6463: i64, c1_6464: [f64; 3], c2_6465: [f64; 3], a_6466: f64, th_6467: f64, ys_6468: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut nl_6469: Ta<f32> = <Ta<f32>>::u();
        let mut x_6470: i64 = 0;
        let mut y_6471: i64 = 0;
        let mut v_6472: f64 = f64::NAN;
        let mut yy_6473: f64 = f64::NAN;
        let mut p_6474: i64 = 0;
        let mut q_6475: f64 = f64::NAN;
        let mut c_6476: [f64; 3] = <[f64; 3]>::u();
        let mut q0_6477: f64 = f64::NAN;
        let mut bd_6478: f64 = f64::NAN;
        nl_6469 = (if tr(ys_6468) { g_6458.ns_.get() } else { g_6458.nl_.get() });
        x_6470 = 0;;
        'l1: while (x_6470 < 128) {
            q0_6477 = (((x_6470 - 76) as f64) / 34.0);
            bd_6478 = ((bend_6463 as f64) * m::exp(((-q0_6477) * q0_6477)));
            y_6471 = y0_6459;;
            'l2: while (y_6471 < y1_6460) {
                'c2: {
                    yy_6473 = ((((y_6471 as f64) * { let t0 = ys_6468; if tr(t0) { t0 } else { 2.0 } }) + ((x_6470 as f64) * sl_6462)) + (bd_6478 * ((y_6471 as f64) / 24.0)));;
                    v_6472 = nl_6469.get((((i32i((i32f(yy_6473) | i32i(0))) & i32i(63)) * 256) + (i32f((((x_6470 as f64) * 0.8) - dr_6461)) & i32i(255))));;
                    if (v_6472 < th_6467) {
                        break 'c2;
                    }
                    c_6476 = (if (v_6472 > (th_6467 + 0.16)) { c2_6465 } else { c1_6464 });;
                    q_6475 = (a_6466 * (if (v_6472 > (th_6467 + 0.08)) { 1.0 } else { 0.6 }));;
                    if (x_6470 < 74) {
                        q_6475 = (q_6475 * (0.55 + (0.45 * self.f_smooth01_150_4(x_6470, 40, 74))));;
                    }
                    p_6474 = (((y_6471 * 128) + x_6470) * 3);;
                    { let t1 = p_6474; let t2 = l_g_fb_5.geti(t1); let t3 = ((t2 as f64) + ((c_6476[0] - (l_g_fb_5.geti(p_6474) as f64)) * q_6475)); l_g_fb_5.set(t1, t3);  };
                    { let t4 = (p_6474 + 1); let t5 = l_g_fb_5.geti(t4); let t6 = ((t5 as f64) + ((c_6476[1] - (l_g_fb_5.geti((p_6474 + 1)) as f64)) * q_6475)); l_g_fb_5.set(t4, t6);  };
                    { let t7 = (p_6474 + 2); let t8 = l_g_fb_5.geti(t7); let t9 = ((t8 as f64) + ((c_6476[2] - (l_g_fb_5.geti((p_6474 + 2)) as f64)) * q_6475)); l_g_fb_5.set(t7, t9);  };
                }
                y_6471 = y_6471 + 1;
            }
            x_6470 = x_6470 + 1;
        }
    }

    fn f_rect_23_0(&self, x_380: f64, y_381: f64, w_382: i64, h_383: i64, c_384: [f64; 3], a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_0((x_380 + (i_387 as f64)), (y_381 + (j_386 as f64)), c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_comet_947(&self, x_6693: f64, y_6694: f64, c_6695: [f64; 3], t_6696: f64) {
        let mut i_6697: i64 = 0;
        let mut h_6698: f64 = f64::NAN;
        let mut j_6699: i64 = 0;
        i_6697 = 0;;
        'l1: while (i_6697 < 30) {
            h_6698 = (1.0 + ((i_6697 as f64) * 0.1));;
            j_6699 = (-(i64f(m::floor(h_6698))));;
            'l2: while ((j_6699 as f64) <= h_6698) {
                self.f_px_20_0(((x_6693 + 2.0) + (i_6697 as f64)), ((y_6694 + ((i_6697 as f64) * 0.18)) + (j_6699 as f64)), c_6695, ((0.75 * (1.0 - ((i_6697 as f64) / 30.0))) * (if ((j_6699.abs() as f64) > (h_6698 * 0.6)) { 0.5 } else { 1.0 })));
                j_6699 = j_6699 + 1;
            }
            i_6697 = i_6697 + 1;
        }
        self.f_rect_23_0((x_6693 - 1.0), (y_6694 - 1.0), 4, 3, [255.0, 255.0, 255.0], f64::NAN);
        self.f_px_20_0((x_6693 - 2.0), y_6694, c_6695, f64::NAN);
    }

    fn f_line_26_0(&self, x0_400: f64, y0_401: f64, x1_402: i64, y1_403: f64, c_404: [f64; 3], a_405: f64) {
        let mut dx_406: i64 = 0;
        let mut dy_407: i64 = 0;
        let mut sx_408: i64 = 0;
        let mut sy_409: i64 = 0;
        let mut e_410: i64 = 0;
        let mut n_411: i64 = 0;
        let mut e2_412: i64 = 0;
        let mut x0_2_6910: i64 = 0;
        let mut y0_2_6911: i64 = 0;
        let mut x1_2_6912: i64 = 0;
        let mut y1_2_6913: i64 = 0;
        x0_2_6910 = i64f(m::round(x0_400));;
        y0_2_6911 = i64f(m::round(y0_401));;
        x1_2_6912 = x1_402;;
        y1_2_6913 = i64f(m::round(y1_403));;
        dx_406 = (x1_2_6912 - x0_2_6910).abs();
        dy_407 = (-((y1_2_6913 - y0_2_6911).abs()));
        sx_408 = (if (x0_2_6910 < x1_2_6912) { 1 } else { (-1) });
        sy_409 = (if (y0_2_6911 < y1_2_6913) { 1 } else { (-1) });
        e_410 = (dx_406 + dy_407);
        n_411 = 0;
        'l1: loop {
            self.f_px_20_1(x0_2_6910, y0_2_6911, c_404, a_405);
            if (((x0_2_6910 == x1_2_6912) && (y0_2_6911 == y1_2_6913)) || ({ let o_ = n_411; n_411 = o_ + 1; o_ } > 400)) {
                break 'l1;
            }
            e2_412 = (2 * e_410);
            if (e2_412 >= dy_407) {
                e_410 = (e_410 + dy_407);;
                x0_2_6910 = (x0_2_6910 + sx_408);;
            }
            if (e2_412 <= dx_406) {
                e_410 = (e_410 + dx_406);;
                y0_2_6911 = (y0_2_6911 + sy_409);;
            }
        }
    }

    fn f_line_26_1(&self, x0_400: i64, y0_401: f64, x1_402: i64, y1_403: f64, c_404: [f64; 3], a_405: f64) {
        let mut dx_406: i64 = 0;
        let mut dy_407: i64 = 0;
        let mut sx_408: i64 = 0;
        let mut sy_409: i64 = 0;
        let mut e_410: i64 = 0;
        let mut n_411: i64 = 0;
        let mut e2_412: i64 = 0;
        let mut x0_2_6910: i64 = 0;
        let mut y0_2_6911: i64 = 0;
        let mut x1_2_6912: i64 = 0;
        let mut y1_2_6913: i64 = 0;
        x0_2_6910 = x0_400;;
        y0_2_6911 = i64f(m::round(y0_401));;
        x1_2_6912 = x1_402;;
        y1_2_6913 = i64f(m::round(y1_403));;
        dx_406 = (x1_2_6912 - x0_2_6910).abs();
        dy_407 = (-((y1_2_6913 - y0_2_6911).abs()));
        sx_408 = (if (x0_2_6910 < x1_2_6912) { 1 } else { (-1) });
        sy_409 = (if (y0_2_6911 < y1_2_6913) { 1 } else { (-1) });
        e_410 = (dx_406 + dy_407);
        n_411 = 0;
        'l1: loop {
            self.f_px_20_1(x0_2_6910, y0_2_6911, c_404, a_405);
            if (((x0_2_6910 == x1_2_6912) && (y0_2_6911 == y1_2_6913)) || ({ let o_ = n_411; n_411 = o_ + 1; o_ } > 400)) {
                break 'l1;
            }
            e2_412 = (2 * e_410);
            if (e2_412 >= dy_407) {
                e_410 = (e_410 + dy_407);;
                x0_2_6910 = (x0_2_6910 + sx_408);;
            }
            if (e2_412 <= dx_406) {
                e_410 = (e_410 + dx_406);;
                y0_2_6911 = (y0_2_6911 + sy_409);;
            }
        }
    }

    fn f_curtain_948(&self, S_6700: &R<S4>, g_6701: &R<S8>, c1_6702: [f64; 3], c2_6703: [f64; 3], fla_6704: f64, si_6705: i64) {
        let mut x_6706: i64 = 0;
        let mut y_6707: i64 = 0;
        let mut a_6708: f64 = f64::NAN;
        let mut nz_6709: Ta<f32> = <Ta<f32>>::u();
        let mut h_6710: f64 = f64::NAN;
        let mut T_6711: f64 = f64::NAN;
        let mut q_6712: f64 = f64::NAN;
        let mut P0_6713: [f64; 2] = <[f64; 2]>::u();
        let mut J_6714: Arr<f64> = <Arr<f64>>::u();
        let mut n_6715: i64 = 0;
        let mut px0_6716: f64 = f64::NAN;
        let mut py0_6717: f64 = f64::NAN;
        let mut j_6718: i64 = 0;
        let mut X_6719: i64 = 0;
        let mut Y_6720: f64 = f64::NAN;
        a_6708 = S_6700.d[33].get();
        nz_6709 = g_6701.nz_.get();
        T_6711 = vg(&([106.0, 110.0, 76.0, 114.0]), si_6705);
        x_6706 = 0;;
        'l1: while (x_6706 < 128) {
            h_6710 = (((6.0 + (11.0 * nz_6709.get((i32i(i32i(20) << (8 & 31)) + (i32f(((x_6706 as f64) + (S_6700.d[8].get() * 1.2))) & i32i(255)))))) + (2.0 * nz_6709.get((i32i(i32i(41) << (8 & 31)) + (i32i((x_6706 * 5)) & i32i(255)))))) * a_6708);;
            h_6710 = (h_6710 * (0.72 + (0.28 * self.f_smooth01_150_4(x_6706, 40, 80))));;
            y_6707 = 0;;
            'l2: while ((y_6707 as f64) < h_6710) {
                q_6712 = (m::exp((((-((x_6706 as f64) - T_6711)) * ((x_6706 as f64) - T_6711)) / 500.0)) * fla_6704);
                self.f_px_20_1(x_6706, ((g_6701.rim_.r().geti(x_6706) - 1) - y_6707), (if ((y_6707 as f64) < (h_6710 * 0.4)) { c2_6703 } else { c1_6702 }), ((if ((y_6707 as f64) > (h_6710 - 3.0)) { 0.35 } else { 0.7 }) * 0.7));
                if (q_6712 > 0.01) {
                    self.f_px_20_1(x_6706, ((g_6701.rim_.r().geti(x_6706) - 1) - y_6707), c2_6703, (q_6712 * (if ((y_6707 as f64) > (h_6710 - 3.0)) { 0.4 } else { 0.75 })));
                }
                y_6707 = y_6707 + 1;
            }
            x_6706 = x_6706 + 1;
        }
        if (fla_6704 > 0.45) {
            P0_6713 = (Arr::<[f64; 2]>::of(vec![[94.0, 119.0], [98.0, 123.0], [66.0, 86.0], [103.0, 125.0]])).get(si_6705);
            J_6714 = Arr::<f64>::of(vec![0.0, 2.0, 1.0, 4.0, 3.0, 5.0, 3.0, 4.0, 2.0, 3.0, 1.0, 2.0, 0.0]);
            n_6715 = 12;
            px0_6716 = P0_6713[0];
            py0_6717 = ((g_6701.rim_.r().getif(px0_6716) - 2) as f64);
            j_6718 = 1;;
            'l3: while (j_6718 <= n_6715) {
                X_6719 = i64f(m::round((P0_6713[0] + (((P0_6713[1] - P0_6713[0]) * (j_6718 as f64)) / (n_6715 as f64)))));
                Y_6720 = ((i64f(m::round((((g_6701.rim_.r().getif(P0_6713[0]) - 2) as f64) + ((((g_6701.rim_.r().getif(P0_6713[1]) - g_6701.rim_.r().getif(P0_6713[0])) * j_6718) as f64) / (n_6715 as f64))))) as f64) - J_6714.get((if (((j_6718 + si_6705) % 12) == 0) { 0 } else { (if (j_6718 == n_6715) { 0 } else { ((j_6718 + si_6705) % 12) }) })));
                self.f_line_26_0(px0_6716, py0_6717, X_6719, Y_6720, [255.0, 255.0, 255.0], fla_6704);
                if (j_6718 == 7) {
                    self.f_line_26_1(X_6719, Y_6720, (X_6719 + 2), (Y_6720 - 3.0), [232.0, 220.0, 255.0], (fla_6704 * 0.8));
                    self.f_line_26_1((X_6719 + 2), (Y_6720 - 3.0), (X_6719 + 3), (Y_6720 - 4.0), [232.0, 220.0, 255.0], (fla_6704 * 0.6));
                }
                px0_6716 = (X_6719 as f64);;
                py0_6717 = Y_6720;;
                j_6718 = j_6718 + 1;
            }
        }
    }

    fn f_drawGlobe_628(&self, g_4216: &R<S14>, cols_4217: &Arr<[f64; 3]>, dark_4218: [f64; 3], L_4219: [f64; 3], rot_4220: f64, hit_4221: u16, keep_4222: f64) {
        let mut lut_4223: Arr<Arr<[f64; 3]>> = <Arr<Arr<[f64; 3]>>>::u();
        let mut i_4224: i64 = 0;
        let mut j_4225: i64 = 0;
        let mut q_4226: [f64; 8] = <[f64; 8]>::u();
        let mut l_4227: f64 = f64::NAN;
        let mut lx_4228: f64 = f64::NAN;
        let mut ly_4229: f64 = f64::NAN;
        let mut lz_4230: f64 = f64::NAN;
        let mut u_4231: i64 = 0;
        let mut dk_4232: [f64; 3] = <[f64; 3]>::u();
        let mut a_4233: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut d_4234: f64 = f64::NAN;
        let mut lv_4235: f64 = f64::NAN;
        let mut i_2_8275: i64 = 0;
        lut_4223 = Arr::<Arr<[f64; 3]>>::of(vec![]);
        l_4227 = m::sqrt((((L_4219[0] * L_4219[0]) + (L_4219[1] * L_4219[1])) + (L_4219[2] * L_4219[2])));
        lx_4228 = (L_4219[0] / l_4227);
        ly_4229 = (L_4219[1] / l_4227);
        lz_4230 = (L_4219[2] / l_4227);
        u_4231 = i64f(m::floor(rot_4220));
        i_4224 = 0;;
        'l1: while (i_4224 < cols_4217.len()) {
            dk_4232 = self.f_mix_4(dark_4218, cols_4217.get(i_4224), (if keep_4222.is_nan() { 0.2 } else { keep_4222 }));
            a_4233 = Arr::<[f64; 3]>::of(vec![]);
            j_4225 = 0;;
            'l2: while (j_4225 < 7) {
                let _ = a_4233.clone().push((if (j_4225 == (7 - 1)) { self.f_mix_4(cols_4217.get(i_4224), [255.0, 255.0, 255.0], 0.1) } else { self.f_mixLab_14(dk_4232, cols_4217.get(i_4224), ((j_4225 as f64) / ((7 - 2) as f64))) }));
                j_4225 = j_4225 + 1;
            }
            let _ = lut_4223.push(a_4233.clone());
            i_4224 = i_4224 + 1;
        }
        i_2_8275 = 0;;
        'l3: while (i_2_8275 < g_4216.p_.r().len()) {
            q_4226 = g_4216.p_.r().get(i_2_8275);;
            d_4234 = (((q_4226[2] * lx_4228) + (q_4226[3] * ly_4229)) + (q_4226[4] * lz_4230));
            lv_4235 = ((d_4234 * 1.15) + 0.16);
            if (hit_4221.some() && (d_4234 > 0.0)) {
                lv_4235 = (lv_4235 * self.call0(hit_4221, q_4226[2], q_4226[3], q_4226[4], lx_4228, ly_4229, lz_4230));;
            }
            self.f_px_20_0(q_4226[0], q_4226[1], (lut_4223.get(g_4216.tex_.r().getif(((q_4226[6] * 256.0) + ((i32f((q_4226[7] + (u_4231 as f64))) & i32i(255)) as f64))))).get(self.f_clamp_2_1(i64f(m::floor((lv_4235 * 7.0))), 0, (7 - 1))), q_4226[5]);
            i_2_8275 = i_2_8275 + 1;
        }
    }

    fn f_lutc_932_0(&self, S_6524: &R<S4>, m_6525: i64, t_6526: i64) -> [f64; 3] {
        let mut j_6527: i64 = 0;
        let mut U_6528: Ta<f32> = <Ta<f32>>::u();
        j_6527 = (((m_6525 * 6) + t_6526) * 3);
        U_6528 = S_6524.LU_.get();
        return [U_6528.get(j_6527), U_6528.get((j_6527 + 1)), U_6528.get((j_6527 + 2))];
    }

    fn f_px_20_2(&self, x_367: f64, y_368: i64, c_369: [f64; 3], a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6900: i64 = 0;
        let mut y_2_6901: i64 = 0;
        let mut c_2_6902: [f64; 3] = <[f64; 3]>::u();
        x_2_6900 = i64f(m::floor(x_367));;
        y_2_6901 = y_368;;
        if (((((x_2_6900 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6900 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6901 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6901 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6902 = self.f_C_1(c_369);;
        i_371 = (((y_2_6901 * 128) + x_2_6900) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6902[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_6902[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_6902[2]);;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6902[0] - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6902[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6902[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_rect_23_1(&self, x_380: f64, y_381: i64, w_382: i64, h_383: i64, c_384: [f64; 3], a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_2((x_380 + (i_387 as f64)), (y_381 + j_386), c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_vl_25_0(&self, x_394: f64, y_395: i64, h_396: i64, c_397: [f64; 3], a_398: f64) {
        let mut j_399: i64 = 0;
        j_399 = 0;
        'l1: while (j_399 < h_396) {
            self.f_px_20_2(x_394, (y_395 + j_399), c_397, a_398);
            j_399 = j_399 + 1;
        }
    }

    fn f_hl_24_0(&self, x_388: i64, y_389: i64, w_390: i64, c_391: [f64; 3], a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_1((x_388 + i_393), y_389, c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_rect_23_2(&self, x_380: i64, y_381: i64, w_382: i64, h_383: i64, c_384: [f64; 3], a_385: f64) {
        let mut j_386: i64 = 0;
        let mut i_387: i64 = 0;
        j_386 = 0;
        'l1: while (j_386 < h_383) {
            i_387 = 0;
            'l2: while (i_387 < w_382) {
                self.f_px_20_1((x_380 + i_387), (y_381 + j_386), c_384, a_385);
                i_387 = i_387 + 1;
            }
            j_386 = j_386 + 1;
        }
    }

    fn f_vl_25_1(&self, x_394: i64, y_395: i64, h_396: i64, c_397: [f64; 3], a_398: f64) {
        let mut j_399: i64 = 0;
        j_399 = 0;
        'l1: while (j_399 < h_396) {
            self.f_px_20_1(x_394, (y_395 + j_399), c_397, a_398);
            j_399 = j_399 + 1;
        }
    }

    fn f_station_949(&self, S_6721: &R<S4>, x_6722: f64, y_6723: i64, N_6724: f64, t_6725: f64) {
        let mut h_6726: [f64; 3] = <[f64; 3]>::u();
        let mut s_6727: [f64; 3] = <[f64; 3]>::u();
        let mut b_6728: [f64; 3] = <[f64; 3]>::u();
        let mut l_6729: [f64; 3] = <[f64; 3]>::u();
        let mut i_6730: i64 = 0;
        let mut X_6731: f64 = f64::NAN;
        let mut x_2_9469: i64 = 0;
        h_6726 = self.f_lutc_932_0(&S_6721, 3, 5);
        s_6727 = self.f_lutc_932_0(&S_6721, 6, 4);
        b_6728 = self.f_lutc_932_0(&S_6721, 17, 5);
        l_6729 = self.f_lutc_932_0(&S_6721, 15, 4);
        x_2_9469 = i64f(m::round(x_6722));;
        i_6730 = 0;;
        'l1: while (i_6730 < 4) {
            X_6731 = ((x_2_9469 as f64) + vg(&([-11.0, -7.0, 5.0, 9.0]), i_6730));
            self.f_rect_23_1(X_6731, (y_6723 - 3), 3, 7, b_6728, f64::NAN);
            self.f_vl_25_0(X_6731, (y_6723 - 3), 7, l_6729, f64::NAN);
            i_6730 = i_6730 + 1;
        }
        self.f_hl_24_0((x_2_9469 - 11), y_6723, 23, h_6726, f64::NAN);
        self.f_rect_23_2((x_2_9469 - 3), (y_6723 - 2), 7, 4, h_6726, f64::NAN);
        self.f_hl_24_0((x_2_9469 - 3), (y_6723 + 2), 7, s_6727, f64::NAN);
        self.f_hl_24_0((x_2_9469 - 2), y_6723, 5, [255.0, 208.0, 112.0], f64::NAN);
        self.f_vl_25_1(x_2_9469, (y_6723 - 3), 1, s_6727, f64::NAN);
        if (m::sin((t_6725 * 2.2)) > 0.2) {
            self.f_px_20_1(x_2_9469, (y_6723 + 3), [255.0, 80.0, 72.0], f64::NAN);
        }
    }

    fn f_sprite_925_0(&self, S_6373: &R<S4>, L_6374: &Ta<i16>, X_6375: f64, Y_6376: f64, x1_6377: i64, dim_6378: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut b_6379: f64 = f64::NAN;
        let mut q_6380: f64 = f64::NAN;
        let mut U_6381: Ta<f32> = <Ta<f32>>::u();
        let mut i_6382: i64 = 0;
        let mut p_6383: i64 = 0;
        let mut c_6384: i64 = 0;
        let mut d_6385: i64 = 0;
        let mut x_6386: i64 = 0;
        let mut y_6387: i64 = 0;
        let mut X_2_9286: i64 = 0;
        let mut Y_2_9287: i64 = 0;
        b_6379 = S_6373.d[10].get();
        q_6380 = S_6373.d[9].get();
        U_6381 = S_6373.LU_.get();
        X_2_9286 = i64f(m::round(X_6375));;
        Y_2_9287 = i64f(m::round(Y_6376));;
        i_6382 = 0;;
        'l1: while (i_6382 < L_6374.len()) {
            'c1: {
                x_6386 = (X_2_9286 + L_6374.geti(i_6382));
                y_6387 = (Y_2_9287 + L_6374.geti((i_6382 + 1)));
                if ((((((x_6386 as f64) < self.g_clip_6.x0_.get()) || (x_6386 >= x1_6377)) || ((x_6386 as f64) >= self.g_clip_6.x1_.get())) || (y_6387 < 0)) || (y_6387 >= 64)) {
                    break 'c1;
                }
                p_6383 = (((y_6387 * 128) + x_6386) * 3);;
                c_6384 = (((L_6374.geti((i_6382 + 2)) * 6) + (if tr(dim_6378) { 1 } else { L_6374.getif((((i_6382 + 3) as f64) + q_6380)) })) * 3);;
                d_6385 = (((L_6374.geti((i_6382 + 2)) * 6) + (if tr(dim_6378) { 1 } else { L_6374.getif((((i_6382 + 4) as f64) + q_6380)) })) * 3);;
                l_g_fb_5.set(p_6383, (U_6381.get(c_6384) + ((U_6381.get(d_6385) - U_6381.get(c_6384)) * b_6379)));;
                l_g_fb_5.set((p_6383 + 1), (U_6381.get((c_6384 + 1)) + ((U_6381.get((d_6385 + 1)) - U_6381.get((c_6384 + 1))) * b_6379)));;
                l_g_fb_5.set((p_6383 + 2), (U_6381.get((c_6384 + 2)) + ((U_6381.get((d_6385 + 2)) - U_6381.get((c_6384 + 2))) * b_6379)));;
            }
            i_6382 = (i_6382 + 6);;
        }
    }

    fn f_lerp_3(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_ground_927(&self, S_6402: &R<S4>, g_6403: &R<S8>, x0_6404: i64, y0_6405: i64, x1_6406: i64, y1_6407: i64, ly_6408: i64, e0_6409: f64, e1_6410: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i0_6411: f64 = f64::NAN;
        let mut bl_6412: f64 = f64::NAN;
        let mut U_6413: Ta<f32> = <Ta<f32>>::u();
        let mut tA_6414: Ta<u8> = <Ta<u8>>::u();
        let mut sA_6415: Ta<f32> = <Ta<f32>>::u();
        let mut tB_6416: Ta<u8> = <Ta<u8>>::u();
        let mut sB_6417: Ta<f32> = <Ta<f32>>::u();
        let mut rB_6418: Arr<Ta<u8>> = <Arr<Ta<u8>>>::u();
        let mut m0_6419: Ta<u8> = <Ta<u8>>::u();
        let mut y_6420: i64 = 0;
        let mut x_6421: i64 = 0;
        let mut p_6422: i64 = 0;
        let mut m_6423: f64 = f64::NAN;
        let mut a_6424: i64 = 0;
        let mut b_6425: i64 = 0;
        let mut c_6426: f64 = f64::NAN;
        let mut d_6427: f64 = f64::NAN;
        let mut i_6428: i64 = 0;
        let mut fr_6429: f64 = f64::NAN;
        let mut sh_6430: f64 = f64::NAN;
        let mut wf_6431: f64 = f64::NAN;
        let mut la_6432: f64 = f64::NAN;
        let mut lb_6433: f64 = f64::NAN;
        let mut two_6434: bool = false;
        let mut sp_6435: f64 = f64::NAN;
        let mut sd_6436: i64 = 0;
        let mut X_6437: f64 = f64::NAN;
        let mut v_6438: f64 = f64::NAN;
        let mut LC_6439: [f64; 3] = <[f64; 3]>::u();
        let mut GC_6440: [f64; 3] = <[f64; 3]>::u();
        let mut st_6441: Ta<f32> = <Ta<f32>>::u();
        let mut FRR_6442: Ta<f32> = <Ta<f32>>::u();
        let mut frm_6443: f64 = f64::NAN;
        let mut trk_6444: Ta<f32> = <Ta<f32>>::u();
        let mut r0_6445: f64 = f64::NAN;
        let mut g0_6446: f64 = f64::NAN;
        let mut b1_6447: f64 = f64::NAN;
        let mut v_3_9304: f64 = f64::NAN;
        let mut v_4_9305: f64 = f64::NAN;
        i0_6411 = S_6402.d[9].get();
        bl_6412 = S_6402.d[10].get();
        U_6413 = S_6402.LU_.get();
        tA_6414 = g_6403.t_.r().getf(i0_6411);
        sA_6415 = g_6403.s_.r().getf(i0_6411);
        tB_6416 = g_6403.t_.r().getf((i0_6411 + 1.0));
        sB_6417 = g_6403.s_.r().getf((i0_6411 + 1.0));
        rB_6418 = g_6403.t2_.get();
        m0_6419 = g_6403.m_.get();
        fr_6429 = S_6402.d[11].get();
        sh_6430 = S_6402.d[13].get();
        wf_6431 = S_6402.d[14].get();
        la_6432 = S_6402.d[15].get();
        lb_6433 = S_6402.d[16].get();
        two_6434 = (bl_6412 > 0.004);
        sp_6435 = S_6402.d[17].get();
        sd_6436 = (if (S_6402.d[34].get() > 0.5) { 1 } else { 0 });
        LC_6439 = S_6402.lc_.get();
        GC_6440 = S_6402.gc_.get();
        st_6441 = g_6403.st_.get();
        FRR_6442 = g_6403.fr_.get();
        frm_6443 = S_6402.d[12].get();
        trk_6444 = S_6402.trk_.get();
        y_6420 = y0_6405;;
        'l1: while (y_6420 < y1_6407) {
            x_6421 = x0_6404;;
            'l2: while (x_6421 < x1_6406) {
                'c2: {
                    p_6422 = ((y_6420 * 128) + x_6421);;
                    m_6423 = (m0_6419.geti(p_6422) as f64);;
                    if ((m_6423 == 22.0) || ((ly_6408 != 0) && (g_6403.ly_.r().geti(p_6422) != ly_6408))) {
                        break 'c2;
                    }
                    if (st_6441.get(p_6422) < sh_6430) {
                        m_6423 = (g_6403.m2_.r().geti(p_6422) as f64);;
                        a_6424 = rB_6418.atf(i0_6411).geti(p_6422);;
                        b_6425 = rB_6418.atf((i0_6411 + 1.0)).geti(p_6422);;
                    } else {
                        a_6424 = (if (sA_6415.get(p_6422) > e0_6409) { 0 } else { tA_6414.geti(p_6422) });;
                        b_6425 = (if (sB_6417.get(p_6422) > e1_6410) { 0 } else { tB_6416.geti(p_6422) });;
                    }
                    if (wf_6431 > 0.0) {
                        if ((if (m_6423 == 1.0) { (g_6403.wh_.r().get(p_6422) < (wf_6431 * (0.17 + g_6403.sr_.r().get(x_6421)))) } else { (((wf_6431 * 1.25) - 0.08) > (((x_6421 as f64) + (((64 - y_6420) as f64) * 0.6)) / 166.0)) }) || ((g_6403.ly_.r().geti(p_6422) != 0) && (wf_6431 > (0.15 + (((x_6421 - 28) as f64) / 160.0))))) {
                            if (a_6424 > 1) {
                                a_6424 = 1;;
                            }
                            if (b_6425 > 1) {
                                b_6425 = 1;;
                            }
                        }
                    }
                    if (tr(sp_6435) && (sd_6436 != 0)) {
                        X_6437 = ((((x_6421 - 64) as f64) - (g_6403.wh_.r().get(p_6422) * 26.0)) + (((y_6420 - 22) as f64) * 0.35));;
                        v_6438 = (X_6437 - S_6402.d[18].get());;
                        if ((((v_6438 > -11.0) && (v_6438 < 11.0)) && !((v_6438 > 3.0) && (v_6438 < 5.0))) || ((v_6438 > -26.0) && (v_6438 < -15.0))) {
                            if (a_6424 > 0) {
                                a_6424 = (if (a_6424 > 2) { 1 } else { 1 });;
                            }
                            if (b_6425 > 0) {
                                b_6425 = (if (b_6425 > 2) { 1 } else { 1 });;
                            }
                        }
                    }
                    if ((fr_6429 > FRR_6442.get(p_6422)) && !(((trk_6444.get(x_6421) > 0.0) && (m_6423 == 0.0)) && ((y_6420 == 57) || (y_6420 == 59)))) {
                        m_6423 = frm_6443;;
                    }
                    c_6426 = (((m_6423 * 6.0) + (a_6424 as f64)) * 3.0);;
                    i_6428 = (p_6422 * 3);;
                    r0_6445 = U_6413.getf(c_6426);
                    g0_6446 = U_6413.getf((c_6426 + 1.0));
                    b1_6447 = U_6413.getf((c_6426 + 2.0));
                    if two_6434 {
                        d_6427 = (((m_6423 * 6.0) + (b_6425 as f64)) * 3.0);;
                        r0_6445 = (r0_6445 + ((U_6413.getf(d_6427) - r0_6445) * bl_6412));;
                        g0_6446 = (g0_6446 + ((U_6413.getf((d_6427 + 1.0)) - g0_6446) * bl_6412));;
                        b1_6447 = (b1_6447 + ((U_6413.getf((d_6427 + 2.0)) - b1_6447) * bl_6412));;
                    }
                    v_3_9304 = (g_6403.la_.r().get(p_6422) * la_6432);;
                    if (v_3_9304 > 0.0) {
                        r0_6445 = (r0_6445 + (LC_6439[0] * v_3_9304));;
                        g0_6446 = (g0_6446 + (LC_6439[1] * v_3_9304));;
                        b1_6447 = (b1_6447 + (LC_6439[2] * v_3_9304));;
                    }
                    v_4_9305 = (g_6403.lb_.r().get(p_6422) * lb_6433);;
                    if (v_4_9305 > 0.0) {
                        r0_6445 = (r0_6445 + (GC_6440[0] * v_4_9305));;
                        g0_6446 = (g0_6446 + (GC_6440[1] * v_4_9305));;
                        b1_6447 = (b1_6447 + (GC_6440[2] * v_4_9305));;
                    }
                    l_g_fb_5.set(i_6428, (if (r0_6445 > 255.0) { 255.0 } else { r0_6445 }));;
                    l_g_fb_5.set((i_6428 + 1), (if (g0_6446 > 255.0) { 255.0 } else { g0_6446 }));;
                    l_g_fb_5.set((i_6428 + 2), (if (b1_6447 > 255.0) { 255.0 } else { b1_6447 }));;
                }
                x_6421 = x_6421 + 1;
            }
            y_6420 = y_6420 + 1;
        }
    }

    fn f_pool_946(&self, cx_6684: f64, cy_6685: i64, rx_6686: i64, ry_6687: i64, c_6688: [f64; 3], a_6689: f64) {
        let mut x_6690: i64 = 0;
        let mut y_6691: i64 = 0;
        let mut q_6692: f64 = f64::NAN;
        let mut c_2_9453: [f64; 3] = <[f64; 3]>::u();
        c_2_9453 = self.f_C_1(c_6688);;
        y_6691 = (-ry_6687);;
        'l1: while (y_6691 <= ry_6687) {
            x_6690 = (-rx_6686);;
            'l2: while (x_6690 <= rx_6686) {
                q_6692 = ((((x_6690 * x_6690) as f64) / ((rx_6686 * rx_6686) as f64)) + (((y_6691 * y_6691) as f64) / ((ry_6687 * ry_6687) as f64)));
                if (q_6692 < 1.0) {
                    self.f_px_20_2((cx_6684 + (x_6690 as f64)), (cy_6685 + y_6691), c_2_9453, (if (q_6692 < 0.55) { a_6689 } else { (a_6689 * 0.6) }));
                }
                x_6690 = x_6690 + 1;
            }
            y_6691 = y_6691 + 1;
        }
    }

    fn f_hl_24_1(&self, x_388: f64, y_389: f64, w_390: i64, c_391: [f64; 3], a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_0((x_388 + (i_393 as f64)), y_389, c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_line_26_2(&self, x0_400: f64, y0_401: f64, x1_402: f64, y1_403: f64, c_404: [f64; 3], a_405: f64) {
        let mut dx_406: i64 = 0;
        let mut dy_407: i64 = 0;
        let mut sx_408: i64 = 0;
        let mut sy_409: i64 = 0;
        let mut e_410: i64 = 0;
        let mut n_411: i64 = 0;
        let mut e2_412: i64 = 0;
        let mut x0_2_6910: i64 = 0;
        let mut y0_2_6911: i64 = 0;
        let mut x1_2_6912: i64 = 0;
        let mut y1_2_6913: i64 = 0;
        x0_2_6910 = i64f(m::round(x0_400));;
        y0_2_6911 = i64f(m::round(y0_401));;
        x1_2_6912 = i64f(m::round(x1_402));;
        y1_2_6913 = i64f(m::round(y1_403));;
        dx_406 = (x1_2_6912 - x0_2_6910).abs();
        dy_407 = (-((y1_2_6913 - y0_2_6911).abs()));
        sx_408 = (if (x0_2_6910 < x1_2_6912) { 1 } else { (-1) });
        sy_409 = (if (y0_2_6911 < y1_2_6913) { 1 } else { (-1) });
        e_410 = (dx_406 + dy_407);
        n_411 = 0;
        'l1: loop {
            self.f_px_20_1(x0_2_6910, y0_2_6911, c_404, a_405);
            if (((x0_2_6910 == x1_2_6912) && (y0_2_6911 == y1_2_6913)) || ({ let o_ = n_411; n_411 = o_ + 1; o_ } > 400)) {
                break 'l1;
            }
            e2_412 = (2 * e_410);
            if (e2_412 >= dy_407) {
                e_410 = (e_410 + dy_407);;
                x0_2_6910 = (x0_2_6910 + sx_408);;
            }
            if (e2_412 <= dx_406) {
                e_410 = (e_410 + dx_406);;
                y0_2_6911 = (y0_2_6911 + sy_409);;
            }
        }
    }

    fn f_rays_950(&self, S_6732: &R<S4>, x_6733: f64, y_6734: f64, a_6735: f64) {
        let mut c_6736: [f64; 3] = <[f64; 3]>::u();
        let mut i_6737: i64 = 0;
        let mut q_6738: f64 = f64::NAN;
        c_6736 = self.f_lutc_932_0(&S_6732, 16, 5);
        self.f_hl_24_1((x_6733 - 2.0), y_6734, 5, self.f_lutc_932_0(&S_6732, 0, 0), a_6735);
        self.f_hl_24_1((x_6733 - 2.0), (y_6734 + 1.0), 5, c_6736, a_6735);
        i_6737 = 0;;
        'l1: while (i_6737 < 7) {
            q_6738 = ((-2.9) + ((i_6737 as f64) * 0.95));
            self.f_line_26_2((x_6733 + (4.0 * m::cos(q_6738))), (y_6734 + (1.6 * m::sin(q_6738))), (x_6733 + (((8 + ((i_6737 % 3) * 2)) as f64) * m::cos(q_6738))), (y_6734 + (((3 + (i_6737 % 3)) as f64) * m::sin(q_6738))), c_6736, (a_6735 * 0.6));
            i_6737 = i_6737 + 1;
        }
    }

    fn f_beam_951(&self, x_6739: i64, g_6740: &R<S8>, a_6741: f64) {
        let mut y_6742: i64 = 0;
        let mut i_6743: i64 = 0;
        let mut m_6744: i64 = 0;
        y_6742 = 35;
        'l1: while (y_6742 < 45) {
            i_6743 = ((-2) - (i32i((y_6742 - 35)) >> (2 & 31)));
            'l2: while (i_6743 <= (2 + (i32i((y_6742 - 35)) >> (2 & 31)))) {
                m_6744 = g_6740.m_.r().geti((((y_6742 * 128) + x_6739) + i_6743));
                if (((m_6744 >= 9) && (m_6744 <= 11)) || (m_6744 == 4)) {
                    self.f_px_20_1((x_6739 + i_6743), y_6742, [255.0, 251.0, 208.0], a_6741);
                }
                i_6743 = i_6743 + 1;
            }
            y_6742 = y_6742 + 1;
        }
    }

    fn f_px_20_3(&self, x_367: i64, y_368: f64, c_369: [f64; 3], a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6900: i64 = 0;
        let mut y_2_6901: i64 = 0;
        let mut c_2_6902: [f64; 3] = <[f64; 3]>::u();
        x_2_6900 = x_367;;
        y_2_6901 = i64f(m::floor(y_368));;
        if (((((x_2_6900 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6900 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6901 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6901 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6902 = self.f_C_1(c_369);;
        i_371 = (((y_2_6901 * 128) + x_2_6900) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6902[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_6902[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_6902[2]);;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6902[0] - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6902[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6902[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_dish_931(&self, S_6490: &R<S4>, cx_6491: i64, cy_6492: i64, yaw_6493: f64, tilt_6494: f64) {
        let mut ax_6495: f64 = f64::NAN;
        let mut ay_6496: f64 = f64::NAN;
        let mut az_6497: f64 = f64::NAN;
        let mut x_6498: i64 = 0;
        let mut y_6499: i64 = 0;
        let mut R_6500: f64 = f64::NAN;
        let mut U_6501: Ta<f32> = <Ta<f32>>::u();
        let mut D_6502: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut i_6503: f64 = f64::NAN;
        let mut f_6504: f64 = f64::NAN;
        let mut Y_6505: i64 = 0;
        let mut k_6506: f64 = f64::NAN;
        let mut pa_6507: f64 = f64::NAN;
        let mut A_6508: f64 = f64::NAN;
        let mut B_6509: f64 = f64::NAN;
        let mut Cc_6510: f64 = f64::NAN;
        let mut z_6511: f64 = f64::NAN;
        let mut zs_6512: Arr<f64> = <Arr<f64>>::u();
        let mut j_6513: i64 = 0;
        let mut q_6514: f64 = f64::NAN;
        let mut d_6515: f64 = f64::NAN;
        let mut r2_6516: f64 = f64::NAN;
        let mut nx_6517: f64 = f64::NAN;
        let mut ny_6518: f64 = f64::NAN;
        let mut nz_6519: f64 = f64::NAN;
        let mut l_6520: f64 = f64::NAN;
        let mut inn_6521: bool = false;
        let mut t0_6522: f64 = f64::NAN;
        let mut t1_6523: f64 = f64::NAN;
        let mut q_2_9341: f64 = f64::NAN;
        let mut j_3_9344: i64 = 0;
        let mut j_4_9345: i64 = 0;
        let mut j_5_9346: i64 = 0;
        let mut d_3_9348: f64 = f64::NAN;
        let mut r2_3_9350: f64 = f64::NAN;
        ax_6495 = (m::sin(yaw_6493) * m::cos(tilt_6494));
        ay_6496 = m::sin(tilt_6494);
        az_6497 = ((-m::cos(yaw_6493)) * m::cos(tilt_6494));
        R_6500 = 7.4;
        U_6501 = S_6490.LU_.get();
        D_6502 = self.g_GEO_6165.r().LD_.get();
        i_6503 = S_6490.d[9].get();
        y_6499 = (-8);;
        'l1: while (y_6499 <= 8) {
            x_6498 = (-8);;
            'l2: while (x_6498 <= 8) {
                'c2: {
                    f_6504 = 6.2;
                    Y_6505 = (-y_6499);
                    k_6506 = (1.0 / (2.0 * f_6504));
                    pa_6507 = (((x_6498 as f64) * ax_6495) + ((Y_6505 as f64) * ay_6496));
                    A_6508 = (k_6506 * (1.0 - (az_6497 * az_6497)));
                    B_6509 = ((((-2.0 * k_6506) * az_6497) * pa_6507) - az_6497);
                    Cc_6510 = ((k_6506 * ((((x_6498 * x_6498) + (Y_6505 * Y_6505)) as f64) - (pa_6507 * pa_6507))) - pa_6507);
                    z_6511 = f64::NAN;
                    if (m::abs(A_6508) < 0.0001) {
                        zs_6512 = Arr::<f64>::of(vec![((-Cc_6510) / B_6509)]);;
                    } else {
                        q_6514 = ((B_6509 * B_6509) - ((4.0 * A_6508) * Cc_6510));
                        if (q_6514 < 0.0) {
                            break 'c2;
                        }
                        q_2_9341 = m::sqrt(q_6514);;
                        zs_6512 = Arr::<f64>::of(vec![(((-B_6509) - q_2_9341) / (2.0 * A_6508)), (((-B_6509) + q_2_9341) / (2.0 * A_6508))]);;
                        if (zs_6512.get(0) > zs_6512.get(1)) {
                            let _ = zs_6512.reverse();
                        }
                    }
                    j_6513 = 0;;
                    'l3: while ((j_6513 < zs_6512.len()) && z_6511.is_nan()) {
                        d_6515 = (pa_6507 + (zs_6512.get(j_6513) * az_6497));
                        r2_6516 = (((((x_6498 * x_6498) + (Y_6505 * Y_6505)) as f64) + (zs_6512.get(j_6513) * zs_6512.get(j_6513))) - (d_6515 * d_6515));
                        if (r2_6516 <= (R_6500 * R_6500)) {
                            z_6511 = zs_6512.get(j_6513);;
                        }
                        j_6513 = j_6513 + 1;
                    }
                    if z_6511.is_nan() {
                        break 'c2;
                    }
                    d_3_9348 = (pa_6507 + (z_6511 * az_6497));;
                    nx_6517 = (ax_6495 - (((x_6498 as f64) - (d_3_9348 * ax_6495)) / f_6504));
                    ny_6518 = (ay_6496 - (((Y_6505 as f64) - (d_3_9348 * ay_6496)) / f_6504));
                    nz_6519 = (az_6497 - ((z_6511 - (d_3_9348 * az_6497)) / f_6504));
                    l_6520 = m::sqrt((((nx_6517 * nx_6517) + (ny_6518 * ny_6518)) + (nz_6519 * nz_6519)));
                    inn_6521 = (nz_6519 < 0.0);
                    if !inn_6521 {
                        nx_6517 = (-nx_6517);;
                        ny_6518 = (-ny_6518);;
                        nz_6519 = (-nz_6519);;
                    }
                    t0_6522 = ((((nx_6517 * D_6502.atf(i_6503)[0]) + (ny_6518 * D_6502.atf(i_6503)[1])) + (nz_6519 * D_6502.atf(i_6503)[2])) / l_6520);
                    t1_6523 = ((((nx_6517 * D_6502.atf((i_6503 + 1.0))[0]) + (ny_6518 * D_6502.atf((i_6503 + 1.0))[1])) + (nz_6519 * D_6502.atf((i_6503 + 1.0))[2])) / l_6520);
                    t0_6522 = (t0_6522 + ((t1_6523 - t0_6522) * S_6490.d[10].get()));;
                    r2_3_9350 = (((((x_6498 * x_6498) + (Y_6505 * Y_6505)) as f64) + (z_6511 * z_6511)) - (d_3_9348 * d_3_9348));;
                    j_3_9344 = (if (r2_3_9350 > ((R_6500 * R_6500) * 0.78)) { 5 } else { (if (t0_6522 < 0.0) { 1 } else { (if (t0_6522 < 0.35) { 2 } else { (if (t0_6522 < 0.65) { 3 } else { 4 }) }) }) });;
                    j_4_9345 = ((((if inn_6521 { 3 } else { 6 }) * 6) + j_3_9344) * 3);;
                    self.f_px_20_1((cx_6491 + x_6498), (cy_6492 + y_6499), [U_6501.get(j_4_9345), U_6501.get((j_4_9345 + 1)), U_6501.get((j_4_9345 + 2))], f64::NAN);
                }
                x_6498 = x_6498 + 1;
            }
            y_6499 = y_6499 + 1;
        }
        j_5_9346 = (((7 * 6) + 4) * 3);;
        if (az_6497 < 0.3) {
            self.f_px_20_0(((cx_6491 as f64) + (ax_6495 * 6.0)), ((cy_6492 as f64) - (ay_6496 * 6.0)), [U_6501.get(j_5_9346), U_6501.get((j_5_9346 + 1)), U_6501.get((j_5_9346 + 2))], f64::NAN);
            self.f_px_20_0(((cx_6491 as f64) + (ax_6495 * 3.0)), ((cy_6492 as f64) - (ay_6496 * 3.0)), self.f_lutc_932_0(&S_6490, 6, 3), f64::NAN);
        }
    }

    fn f_rail_952(&self, S_6745: &R<S4>, g_6746: &R<S8>, dt_6747: f64, sc_6748: f64, first_6749: bool) {
        let mut u_6750: f64 = f64::NAN;
        let mut n_6751: i64 = 0;
        let mut q_6752: f64 = f64::NAN;
        let mut p_6753: [f64; 2] = <[f64; 2]>::u();
        let mut i_6754: i64 = 0;
        let mut u_2_9474: f64 = f64::NAN;
        let mut p_2_9475: [f64; 2] = <[f64; 2]>::u();
        let mut i_3_9478: i64 = 0;
        let mut i_4_9479: i64 = 0;
        let mut q_2_9480: f64 = f64::NAN;
        S_6745.d[36].set((if ((S_6745.d[36].get()).is_nan()) { 0.0 } else { S_6745.d[36].get() }));;
        u_6750 = S_6745.d[36].get();
        if (((u_6750 < 14.0) || tr(self.g_RAIL_6187.getf(sc_6748))) || (u_6750 > 14.05)) {
            {  let t0 = S_6745.d[36].get(); let t1 = (t0 + dt_6747); S_6745.d[36].set(t1);  };
        }
        if (S_6745.d[36].get() > 40.0) {
            S_6745.d[36].set(0.0);;
        }
        u_2_9474 = S_6745.d[36].get();;
        n_6751 = g_6746.rail_.r().len();
        if (u_2_9474 < 18.0) {
            p_6753 = g_6746.rail_.r().get((2 + i64f(m::round((m::min(1.0, (u_2_9474 / 6.0)) * 4.0)))));;
            self.f_sprite_925_0(&S_6745, &g_6746.box__.get(), (p_6753[0] - 2.0), (p_6753[1] - 3.0), 128, f64::NAN);
            if (u_2_9474 > 14.0) {
                i_6754 = 0;;
                'l1: while (i_6754 < n_6751) {
                    if (((i_6754 as f64) / (n_6751 as f64)) < ((u_2_9474 - 14.0) / 3.6)) {
                        self.f_px_20_0(g_6746.rail_.r().at(i_6754)[0], g_6746.rail_.r().at(i_6754)[1], [140.0, 240.0, 255.0], f64::NAN);
                    }
                    i_6754 = (i_6754 + 4);;
                }
            }
        } else {
            q_6752 = (u_2_9474 - 18.0);;
            q_2_9480 = (6.0 + ((q_6752 * q_6752) * 34.0));;
            if (q_2_9480 < 90.0) {
                i_3_9478 = i64f(m::round(q_2_9480));;
                p_2_9475 = (if (i_3_9478 < n_6751) { g_6746.rail_.r().get(i_3_9478) } else { [((62 + i_3_9478) as f64), (31.0 - (((i_3_9478 * 14) as f64) / 43.0))] });;
                if (p_2_9475[0] < 134.0) {
                    self.f_sprite_925_0(&S_6745, &g_6746.box__.get(), (p_2_9475[0] - 2.0), (p_2_9475[1] - 3.0), 128, f64::NAN);
                    i_4_9479 = 1;;
                    'l2: while (i_4_9479 < 7) {
                        self.f_px_20_0(((p_2_9475[0] - 2.0) - (i_4_9479 as f64)), ((p_2_9475[1] - 1.0) + ((i_4_9479 as f64) * 0.33)), [168.0, 244.0, 255.0], (0.8 - ((i_4_9479 as f64) * 0.1)));
                        i_4_9479 = i_4_9479 + 1;
                    }
                }
            }
        }
    }

    fn f_cover_954(&self, S_6773: &R<S4>, dt_6774: f64, sc_6775: f64, first_6776: bool, ok_6777: i64) {
        let mut to_6778: i64 = 0;
        let mut y_6779: i64 = 0;
        let mut x_6780: i64 = 0;
        let mut h_6781: i64 = 0;
        let mut t_6782: i64 = 0;
        let mut d_6783: f64 = f64::NAN;
        to_6778 = (if ((sc_6775 == 6.0) && (ok_6777 != 0)) { 1 } else { 0 });
        d_6783 = (S_6773.d[9].get() + S_6773.d[10].get());
        {  let t0 = (if first_6776 { ((to_6778 as f64) + 1e-9) } else { (S_6773.d[1].get() + self.f_clamp_2_2(((to_6778 as f64) - S_6773.d[1].get()), ((-dt_6774) / 4.0), (dt_6774 / 4.0))) }); S_6773.d[1].set(t0); };
        if (S_6773.d[1].get() < 0.01) {
            return;
        }
        y_6779 = 0;;
        'l1: while ((y_6779 as f64) < (17.0 * S_6773.d[1].get())) {
            h_6781 = i64f(m::round((10.0 * m::sqrt((1.0 - (((y_6779 * y_6779) as f64) / 300.0))))));;
            x_6780 = (-h_6781);;
            'l2: while (x_6780 <= h_6781) {
                t_6782 = (if (d_6783 < 0.5) { (if (x_6780 < (-5)) { 5 } else { (if (x_6780 < 1) { 4 } else { (if (x_6780 < 6) { 2 } else { 1 }) }) }) } else { (if (d_6783 < 1.5) { (if (x_6780 < (1 - h_6781)) { 5 } else { 1 }) } else { (if (y_6779 > 12) { 4 } else { (if (x_6780 > 2) { 3 } else { 2 }) }) }) });;
                self.f_px_20_1((114 + x_6780), (38 - y_6779), (if (x_6780 == 0) { self.f_lutc_932_0(&S_6773, 6, 1) } else { (if (y_6779 == 0) { self.f_lutc_932_0(&S_6773, 7, t_6782) } else { self.f_lutc_932_0(&S_6773, 3, t_6782) }) }), f64::NAN);
                x_6780 = x_6780 + 1;
            }
            y_6779 = y_6779 + 1;
        }
    }

    fn f_px_20_4(&self, x_367: i64, y_368: i64, c_369: [f64; 3], a_370: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6900: i64 = 0;
        let mut y_2_6901: i64 = 0;
        let mut c_2_6902: [f64; 3] = <[f64; 3]>::u();
        x_2_6900 = x_367;;
        y_2_6901 = y_368;;
        if (((((x_2_6900 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6900 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6901 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6901 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6902 = self.f_C_1(c_369);;
        i_371 = (((y_2_6901 * 128) + x_2_6900) * 3);
        if (false || (a_370 >= 1)) {
            l_g_fb_5.set(i_371, c_2_6902[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_6902[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_6902[2]);;
        } else {
            if (a_370 > 0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6902[0] - (l_g_fb_5.geti(i_371) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6902[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6902[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * (a_370 as f64))) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_hl_24_2(&self, x_388: i64, y_389: f64, w_390: i64, c_391: [f64; 3], a_392: f64) {
        let mut i_393: i64 = 0;
        i_393 = 0;
        'l1: while (i_393 < w_390) {
            self.f_px_20_3((x_388 + i_393), y_389, c_391, a_392);
            i_393 = i_393 + 1;
        }
    }

    fn f_grain1_934_0(&self, S_6538: &R<S4>, x_6539: f64, y_6540: i64, vx_6541: f64, vy_6542: f64, gy_6543: f64, c_6544: i64, g_6545: i64) {
        let mut P_6546: Ta<f32> = <Ta<f32>>::u();
        let mut i_6547: f64 = f64::NAN;
        P_6546 = S_6538.P_.get();
        i_6547 = S_6538.d[4].get();
        S_6538.d[4].set(((i_6547 + 1.0) % 260.0));;
        P_6546.setf((i_6547 * 7.0), x_6539);;
        P_6546.setif(((i_6547 * 7.0) + 1.0), y_6540);;
        P_6546.setf(((i_6547 * 7.0) + 2.0), vx_6541);;
        P_6546.setf(((i_6547 * 7.0) + 3.0), vy_6542);;
        P_6546.setf(((i_6547 * 7.0) + 4.0), gy_6543);;
        P_6546.setif(((i_6547 * 7.0) + 5.0), c_6544);;
        P_6546.setif(((i_6547 * 7.0) + 6.0), { let t0 = g_6545; if (t0 != 0) { t0 } else { 9 } });;
    }

    fn f_sprite_925_1(&self, S_6373: &R<S4>, L_6374: &Ta<i16>, X_6375: i64, Y_6376: f64, x1_6377: i64, dim_6378: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut b_6379: f64 = f64::NAN;
        let mut q_6380: f64 = f64::NAN;
        let mut U_6381: Ta<f32> = <Ta<f32>>::u();
        let mut i_6382: i64 = 0;
        let mut p_6383: i64 = 0;
        let mut c_6384: i64 = 0;
        let mut d_6385: i64 = 0;
        let mut x_6386: i64 = 0;
        let mut y_6387: i64 = 0;
        let mut X_2_9286: i64 = 0;
        let mut Y_2_9287: i64 = 0;
        b_6379 = S_6373.d[10].get();
        q_6380 = S_6373.d[9].get();
        U_6381 = S_6373.LU_.get();
        X_2_9286 = X_6375;;
        Y_2_9287 = i64f(m::round(Y_6376));;
        i_6382 = 0;;
        'l1: while (i_6382 < L_6374.len()) {
            'c1: {
                x_6386 = (X_2_9286 + L_6374.geti(i_6382));
                y_6387 = (Y_2_9287 + L_6374.geti((i_6382 + 1)));
                if ((((((x_6386 as f64) < self.g_clip_6.x0_.get()) || (x_6386 >= x1_6377)) || ((x_6386 as f64) >= self.g_clip_6.x1_.get())) || (y_6387 < 0)) || (y_6387 >= 64)) {
                    break 'c1;
                }
                p_6383 = (((y_6387 * 128) + x_6386) * 3);;
                c_6384 = (((L_6374.geti((i_6382 + 2)) * 6) + (if tr(dim_6378) { 1 } else { L_6374.getif((((i_6382 + 3) as f64) + q_6380)) })) * 3);;
                d_6385 = (((L_6374.geti((i_6382 + 2)) * 6) + (if tr(dim_6378) { 1 } else { L_6374.getif((((i_6382 + 4) as f64) + q_6380)) })) * 3);;
                l_g_fb_5.set(p_6383, (U_6381.get(c_6384) + ((U_6381.get(d_6385) - U_6381.get(c_6384)) * b_6379)));;
                l_g_fb_5.set((p_6383 + 1), (U_6381.get((c_6384 + 1)) + ((U_6381.get((d_6385 + 1)) - U_6381.get((c_6384 + 1))) * b_6379)));;
                l_g_fb_5.set((p_6383 + 2), (U_6381.get((c_6384 + 2)) + ((U_6381.get((d_6385 + 2)) - U_6381.get((c_6384 + 2))) * b_6379)));;
            }
            i_6382 = (i_6382 + 6);;
        }
    }

    fn f_lander_953(&self, S_6755: &R<S4>, g_6756: &R<S8>, dt_6757: f64, sc_6758: f64, first_6759: bool, e0_6760: f64) {
        let mut u_6761: f64 = f64::NAN;
        let mut hgt_6762: f64 = f64::NAN;
        let mut fire_6763: i64 = 0;
        let mut c_6764: [f64; 3] = <[f64; 3]>::u();
        let mut i_6765: f64 = f64::NAN;
        let mut CY_6766: i64 = 0;
        let mut hold_6767: f64 = f64::NAN;
        let mut X_6768: i64 = 0;
        let mut y_6769: f64 = f64::NAN;
        let mut x_6770: i64 = 0;
        let mut j_6771: i64 = 0;
        let mut f_6772: f64 = f64::NAN;
        let mut u_2_9482: f64 = f64::NAN;
        let mut i_3_9484: i64 = 0;
        let mut i_4_9485: i64 = 0;
        let mut j_3_9488: i64 = 0;
        hgt_6762 = 0.0;
        fire_6763 = 0;
        CY_6766 = 52;
        if first_6759 {
            S_6755.d[23].set(((if tr(self.g_AWAY_6186.getf(sc_6758)) { 30 } else { 4 }) as f64));;
        }
        u_6761 = S_6755.d[23].get();;
        hold_6767 = { let t0 = ({ let t1 = (u_6761 < 16.0); if t1 { !(tr(self.g_FLY_6185.getf(sc_6758)) || tr(self.g_AWAY_6186.getf(sc_6758))) } else { t1 } } as i64 as f64); if tr(t0) { t0 } else { { let t2 = ({ let t3 = (u_6761 >= 26.0); if t3 { (u_6761 < 32.0) } else { t3 } } as i64 as f64); if tr(t2) { { let t4 = { let t5 = self.g_AWAY_6186.getf(sc_6758); if tr(t5) { t5 } else { ((sc_6758 == 6.0) as i64 as f64) } }; if tr(t4) { t4 } else { ((S_6755.d[1].get() > 0.02) as i64 as f64) } } } else { t2 } } } };
        if !tr(hold_6767) {
            {  let t6 = S_6755.d[23].get(); let t7 = (t6 + (dt_6757 * ((if ((tr(self.g_AWAY_6186.getf(sc_6758)) && (u_6761 < 16.0)) && (S_6755.d[6].get() > 1.0)) { 20 } else { 1 }) as f64))); S_6755.d[23].set(t7);  };
        }
        if (S_6755.d[23].get() >= (CY_6766 as f64)) {
            {  let t8 = S_6755.d[23].get(); let t9 = (t8 - (CY_6766 as f64)); S_6755.d[23].set(t9);  };
        }
        u_2_9482 = S_6755.d[23].get();;
        if ((u_2_9482 >= 16.0) && (u_2_9482 < 26.0)) {
            hgt_6762 = (if ((u_2_9482 - 17.0) > 0.0) { (((u_2_9482 - 17.0) * (u_2_9482 - 17.0)) * 0.75) } else { 0.0 });;
            fire_6763 = 1;;
        } else {
            if ((u_2_9482 >= 26.0) && (u_2_9482 < 32.0)) {
                self.f_cover_954(&S_6755, dt_6757, sc_6758, first_6759, 1);
                return;
            } else {
                if ((u_2_9482 >= 32.0) && (u_2_9482 < 46.0)) {
                    i_6765 = ((46.0 - u_2_9482) / 14.0);;
                    hgt_6762 = ((50.0 * i_6765) * i_6765);;
                    fire_6763 = (if (u_2_9482 < 45.8) { 1 } else { 0 });;
                }
            }
        }
        if (hgt_6762 > 48.0) {
            return;
        }
        X_6768 = 108;
        y_6769 = (26.0 - hgt_6762);
        c_6764 = self.f_lutc_932_0(&S_6755, 0, 0);;
        i_3_9484 = i64f(m::round((((114 + 3) as f64) + (hgt_6762 * 0.5))));;
        if ((S_6755.d[9].get() + S_6755.d[10].get()) < 1.4) {
            x_6770 = (i_3_9484 - 6);
            'l1: while (x_6770 <= (i_3_9484 + 6)) {
                j_6771 = 0;
                'l2: while (j_6771 < 2) {
                    if (self.g_GEO_6165.r().ly_.r().geti((((37 + j_6771) * 128) + x_6770)) < 2) {
                        self.f_px_20_4(x_6770, (37 + j_6771), c_6764, (if (x_6770 < 128) { 1 } else { 0 }));
                    }
                    j_6771 = j_6771 + 1;
                }
                x_6770 = x_6770 + 1;
            }
        }
        if (fire_6763 != 0) {
            f_6772 = (3.0 + (m::sin((S_6755.d[8].get() * 9.0)) * 0.6));
            j_3_9488 = 0;;
            'l3: while ((j_3_9488 as f64) < (f_6772 + 2.0)) {
                self.f_hl_24_2((113 - (i32i(j_3_9488) >> (1 & 31))), ((y_6769 + 9.0) + (j_3_9488 as f64)), (3 + ((i32i(j_3_9488) >> (1 & 31)) * 2)), [168.0, 216.0, 255.0], (0.7 - ((j_3_9488 as f64) * 0.1)));
                self.f_hl_24_2(113, ((y_6769 + 9.0) + (j_3_9488 as f64)), 3, [255.0, 255.0, 255.0], (0.9 - ((j_3_9488 as f64) * 0.12)));
                j_3_9488 = j_3_9488 + 1;
            }
            if (hgt_6762 < 16.0) {
                self.f_pool_946(114.0, 37, 12, 2, [207.0, 232.0, 255.0], (0.35 * (1.0 - (hgt_6762 / 16.0))));
                {  let t10 = S_6755.d[26].get(); let t11 = (t10 + ((dt_6757 * 46.0) * (1.0 - (hgt_6762 / 16.0)))); S_6755.d[26].set(t11);  };
                'l4: while (S_6755.d[26].get() > 1.0) {
                    {  let t12 = S_6755.d[26].get(); let n_ = t12 - 1.0; S_6755.d[26].set(n_);  };
                    i_4_9485 = (if (self.rng.next() < 0.5) { (-1) } else { 1 });;
                    self.f_grain1_934_0(&S_6755, (114.0 + ((i_4_9485 as f64) * (4.0 + (self.rng.next() * 5.0)))), 37, ((i_4_9485 as f64) * (16.0 + (self.rng.next() * 18.0))), (-2.0 - (self.rng.next() * 6.0)), (38.0 + (self.rng.next() * 3.0)), 0, 9);
                }
            }
        }
        self.f_sprite_925_1(&S_6755, &g_6756.lan_.get(), X_6768, y_6769, 128, f64::NAN);
        self.f_cover_954(&S_6755, dt_6757, sc_6758, first_6759, (if (hgt_6762 < 0.1) { 1 } else { 0 }));
    }

    fn f_addpx_22(&self, x_375: f64, y_376: f64, c_377: [f64; 3], a_378: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_379: i64 = 0;
        let mut x_2_6905: i64 = 0;
        let mut y_2_6906: i64 = 0;
        let mut c_2_6907: [f64; 3] = <[f64; 3]>::u();
        let mut a_2_6908: f64 = f64::NAN;
        x_2_6905 = i64f(m::floor(x_375));;
        y_2_6906 = i64f(m::floor(y_376));;
        if (((((x_2_6905 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6905 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6906 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6906 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6907 = self.f_C_1(c_377);;
        a_2_6908 = (if a_378.is_nan() { 1.0 } else { a_378 });;
        i_379 = (((y_2_6906 * 128) + x_2_6905) * 3);
        l_g_fb_5.set(i_379, m::min(255.0, ((l_g_fb_5.geti(i_379) as f64) + (c_2_6907[0] * a_2_6908))));;
        l_g_fb_5.set((i_379 + 1), m::min(255.0, ((l_g_fb_5.geti((i_379 + 1)) as f64) + (c_2_6907[1] * a_2_6908))));;
        l_g_fb_5.set((i_379 + 2), m::min(255.0, ((l_g_fb_5.geti((i_379 + 2)) as f64) + (c_2_6907[2] * a_2_6908))));;
    }

    fn f_halo_87_0(&self, cx_805: i64, cy_806: i64, r_807: i64, col_808: [f64; 3], a_809: f64) {
        let mut j_810: i64 = 0;
        let mut i_811: i64 = 0;
        let mut d_812: f64 = f64::NAN;
        j_810 = (-r_807);
        'l1: while (j_810 <= r_807) {
            i_811 = (-r_807);
            'l2: while (i_811 <= r_807) {
                d_812 = m::sqrt((((i_811 * i_811) + (j_810 * j_810)) as f64));
                if (d_812 <= (r_807 as f64)) {
                    self.f_addpx_22(((cx_805 + i_811) as f64), ((cy_806 + j_810) as f64), col_808, (a_809 * (1.0 - (d_812 / (r_807 as f64)))));
                }
                i_811 = i_811 + 1;
            }
            j_810 = j_810 + 1;
        }
    }

    fn f_halo_87_1(&self, cx_805: f64, cy_806: f64, r_807: i64, col_808: [f64; 3], a_809: f64) {
        let mut j_810: i64 = 0;
        let mut i_811: i64 = 0;
        let mut d_812: f64 = f64::NAN;
        j_810 = (-r_807);
        'l1: while (j_810 <= r_807) {
            i_811 = (-r_807);
            'l2: while (i_811 <= r_807) {
                d_812 = m::sqrt((((i_811 * i_811) + (j_810 * j_810)) as f64));
                if (d_812 <= (r_807 as f64)) {
                    self.f_addpx_22((cx_805 + (i_811 as f64)), (cy_806 + (j_810 as f64)), col_808, (a_809 * (1.0 - (d_812 / (r_807 as f64)))));
                }
                i_811 = i_811 + 1;
            }
            j_810 = j_810 + 1;
        }
    }

    fn f_lights_955(&self, S_6784: &R<S4>, g_6785: &R<S8>, w_6786: &Ta<f64>, pul_6787: f64, D_6788: f64, fla_6789: f64, sc_6790: f64) {
        let mut a_6791: f64 = f64::NAN;
        let mut r_6792: f64 = f64::NAN;
        let mut i_6793: i64 = 0;
        let mut q_6794: f64 = f64::NAN;
        let mut b_6795: f64 = f64::NAN;
        let mut i_2_9493: i64 = 0;
        let mut i_3_9494: i64 = 0;
        let mut q_3_9496: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut q_4_9497: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        a_6791 = (1.0 - (D_6788 * 0.35));
        r_6792 = w_6786.get(11);
        b_6795 = (if (m::sin((S_6784.d[8].get() * 1.9)) > 0.3) { 1.0 } else { 0.25 });;
        self.f_px_20_1(77, 31, [255.0, 90.0, 72.0], b_6795);
        if (b_6795 > 0.5) {
            self.f_halo_87_0(77, 31, 3, [255.0, 64.0, 48.0], (0.35 * a_6791));
        }
        i_6793 = 0;;
        'l1: while (i_6793 < 6) {
            q_6794 = (if ((i64f(m::floor((S_6784.d[8].get() * 1.5))) % 6) == i_6793) { 1.0 } else { 0.45 });;
            self.f_px_20_0(vg(&([102.0, 107.0, 113.0, 119.0, 124.0, 114.0]), i_6793), vg(&([36.0, 34.0, 34.0, 34.0, 35.0, 38.0]), i_6793), [255.0, 224.0, 112.0], q_6794);
            i_6793 = i_6793 + 1;
        }
        self.f_px_20_1(98, 32, [96.0, 255.0, 156.0], (0.4 + (0.6 * (1.0 - b_6795))));
        self.f_hl_24_0(104, 42, 3, (if (r_6792 > 0.5) { [255.0, 72.0, 56.0] } else { [255.0, 192.0, 96.0] }), (0.6 + (0.3 * b_6795)));
        if (r_6792 > 0.02) {
            q_3_9496 = Arr::<[f64; 2]>::of(vec![[77.0, 31.0], [44.0, 27.0], [87.0, 36.0], [105.0, 41.0]]);;
            i_2_9493 = 0;;
            'l2: while (i_2_9493 < 4) {
                self.f_px_20_0(q_3_9496.at(i_2_9493)[0], q_3_9496.at(i_2_9493)[1], [255.0, 90.0, 64.0], r_6792);
                self.f_px_20_0((q_3_9496.at(i_2_9493)[0] + 1.0), q_3_9496.at(i_2_9493)[1], [255.0, 90.0, 64.0], r_6792);
                self.f_halo_87_1(q_3_9496.at(i_2_9493)[0], q_3_9496.at(i_2_9493)[1], 7, [255.0, 48.0, 32.0], ((0.55 * r_6792) * (if ((i_2_9493 % 2) != 0) { pul_6787 } else { (1.0 - pul_6787) })));
                i_2_9493 = i_2_9493 + 1;
            }
        }
        if (w_6786.get(10) > 0.02) {
            q_4_9497 = Arr::<[f64; 2]>::of(vec![[77.0, 31.0], [14.0, 15.0], [114.0, 25.0], [98.0, 32.0]]);;
            i_3_9494 = 0;;
            'l3: while (i_3_9494 < 4) {
                self.f_px_20_0(q_4_9497.at(i_3_9494)[0], q_4_9497.at(i_3_9494)[1], [240.0, 232.0, 255.0], w_6786.get(10));
                self.f_halo_87_1(q_4_9497.at(i_3_9494)[0], q_4_9497.at(i_3_9494)[1], 4, [160.0, 112.0, 255.0], (w_6786.get(10) * ((0.35 + (0.2 * pul_6787)) + (0.3 * fla_6789))));
                i_3_9494 = i_3_9494 + 1;
            }
        }
    }

    fn f_sheet_930(&self, y0_6479: i64, y1_6480: i64, am_6481: f64, ph_6482: f64, c_6483: [f64; 3], a_6484: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6485: i64 = 0;
        let mut y_6486: i64 = 0;
        let mut p_6487: i64 = 0;
        let mut t_6488: f64 = f64::NAN;
        let mut q_6489: f64 = f64::NAN;
        if (a_6484 < 0.02) {
            return;
        }
        x_6485 = 0;;
        'l1: while (x_6485 < 128) {
            t_6488 = ((y0_6479 as f64) + (am_6481 * (m::sin((((x_6485 as f64) * 0.045) + ph_6482)) + (0.6 * m::sin(((((x_6485 as f64) * 0.11) - (ph_6482 * 0.7)) + 1.0))))));;
            y_6486 = 0.max(i64f(m::round(t_6488)));;
            'l2: while (y_6486 < y1_6480) {
                q_6489 = (a_6484 * (if ((y_6486 as f64) < (t_6488 + 2.0)) { 0.45 } else { (if (y_6486 > (y1_6480 - 3)) { 0.5 } else { 0.85 }) }));;
                p_6487 = (((y_6486 * 128) + x_6485) * 3);;
                { let t0 = p_6487; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6483[0] - (l_g_fb_5.geti(p_6487) as f64)) * q_6489)); l_g_fb_5.set(t0, t2);  };
                { let t3 = (p_6487 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6483[1] - (l_g_fb_5.geti((p_6487 + 1)) as f64)) * q_6489)); l_g_fb_5.set(t3, t5);  };
                { let t6 = (p_6487 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6483[2] - (l_g_fb_5.geti((p_6487 + 2)) as f64)) * q_6489)); l_g_fb_5.set(t6, t8);  };
                y_6486 = y_6486 + 1;
            }
            x_6485 = x_6485 + 1;
        }
    }

    fn f_grain1_934_1(&self, S_6538: &R<S4>, x_6539: f64, y_6540: f64, vx_6541: f64, vy_6542: f64, gy_6543: f64, c_6544: i64, g_6545: i64) {
        let mut P_6546: Ta<f32> = <Ta<f32>>::u();
        let mut i_6547: f64 = f64::NAN;
        P_6546 = S_6538.P_.get();
        i_6547 = S_6538.d[4].get();
        S_6538.d[4].set(((i_6547 + 1.0) % 260.0));;
        P_6546.setf((i_6547 * 7.0), x_6539);;
        P_6546.setf(((i_6547 * 7.0) + 1.0), y_6540);;
        P_6546.setf(((i_6547 * 7.0) + 2.0), vx_6541);;
        P_6546.setf(((i_6547 * 7.0) + 3.0), vy_6542);;
        P_6546.setf(((i_6547 * 7.0) + 4.0), gy_6543);;
        P_6546.setif(((i_6547 * 7.0) + 5.0), c_6544);;
        P_6546.setif(((i_6547 * 7.0) + 6.0), { let t0 = g_6545; if (t0 != 0) { t0 } else { 9 } });;
    }

    fn f_grain1_934_2(&self, S_6538: &R<S4>, x_6539: f64, y_6540: f64, vx_6541: f64, vy_6542: i64, gy_6543: f64, c_6544: i64, g_6545: i64) {
        let mut P_6546: Ta<f32> = <Ta<f32>>::u();
        let mut i_6547: f64 = f64::NAN;
        P_6546 = S_6538.P_.get();
        i_6547 = S_6538.d[4].get();
        S_6538.d[4].set(((i_6547 + 1.0) % 260.0));;
        P_6546.setf((i_6547 * 7.0), x_6539);;
        P_6546.setf(((i_6547 * 7.0) + 1.0), y_6540);;
        P_6546.setf(((i_6547 * 7.0) + 2.0), vx_6541);;
        P_6546.setif(((i_6547 * 7.0) + 3.0), vy_6542);;
        P_6546.setf(((i_6547 * 7.0) + 4.0), gy_6543);;
        P_6546.setif(((i_6547 * 7.0) + 5.0), c_6544);;
        P_6546.setif(((i_6547 * 7.0) + 6.0), { let t0 = g_6545; if (t0 != 0) { t0 } else { 9 } });;
    }

    fn f_fan_936(&self, S_6555: &R<S4>, x_6556: f64, y_6557: f64, n_6558: i64, v_6559: i64, c_6560: i64) {
        let mut i_6561: i64 = 0;
        let mut a_6562: f64 = f64::NAN;
        let mut u_6563: f64 = f64::NAN;
        i_6561 = 0;
        'l1: while (i_6561 < n_6558) {
            a_6562 = (((((i_6561 as f64) + self.rng.next()) / (n_6558 as f64)) * 2.0) - 1.0);
            u_6563 = ((v_6559 as f64) * (0.5 + (0.5 * self.rng.next())));
            self.f_grain1_934_1(&S_6555, x_6556, (y_6557 - 1.0), ((a_6562 * u_6563) * 0.75), ((-u_6563) * (1.0 - (0.3 * m::abs(a_6562)))), (((y_6557 + 1.0) - (((i32i(i_6561) & i32i(1)) * 2) as f64)) - (self.rng.next() * 3.0)), c_6560, 9);
            i_6561 = i_6561 + 1;
        }
    }

    fn f_grain1_934_3(&self, S_6538: &R<S4>, x_6539: f64, y_6540: i64, vx_6541: f64, vy_6542: f64, gy_6543: i64, c_6544: i64, g_6545: i64) {
        let mut P_6546: Ta<f32> = <Ta<f32>>::u();
        let mut i_6547: f64 = f64::NAN;
        P_6546 = S_6538.P_.get();
        i_6547 = S_6538.d[4].get();
        S_6538.d[4].set(((i_6547 + 1.0) % 260.0));;
        P_6546.setf((i_6547 * 7.0), x_6539);;
        P_6546.setif(((i_6547 * 7.0) + 1.0), y_6540);;
        P_6546.setf(((i_6547 * 7.0) + 2.0), vx_6541);;
        P_6546.setf(((i_6547 * 7.0) + 3.0), vy_6542);;
        P_6546.setif(((i_6547 * 7.0) + 4.0), gy_6543);;
        P_6546.setif(((i_6547 * 7.0) + 5.0), c_6544);;
        P_6546.setif(((i_6547 * 7.0) + 6.0), { let t0 = g_6545; if (t0 != 0) { t0 } else { 9 } });;
    }

    fn f_weather_958(&self, S_6811: &R<S4>, g_6812: &R<S8>, dt_6813: f64, sc_6814: f64, w_6815: &Ta<f64>, L_6816: [f64; 3], A_6817: [f64; 3], late_6818: bool, R_6819: &R<S9>) {
        let mut i_6820: i64 = 0;
        let mut q_6821: [f64; 2] = <[f64; 2]>::u();
        let mut x_6822: f64 = f64::NAN;
        let mut y_6823: f64 = f64::NAN;
        let mut r5_6824: f64 = f64::NAN;
        let mut r6_6825: f64 = f64::NAN;
        let mut n_6826: f64 = f64::NAN;
        let mut F0_6827: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut on_6828: bool = false;
        let mut ev_6829: f64 = f64::NAN;
        let mut q_3_9504: [f64; 2] = <[f64; 2]>::u();
        let mut q_4_9505: [f64; 5] = <[f64; 5]>::u();
        let mut q_5_9506: Arr<f64> = <Arr<f64>>::u();
        let mut q_6_9507: i64 = 0;
        let mut q_7_9508: f64 = f64::NAN;
        let mut i_3_9510: i64 = 0;
        let mut i_4_9511: i64 = 0;
        let mut i_5_9512: i64 = 0;
        let mut i_6_9513: i64 = 0;
        let mut i_7_9514: i64 = 0;
        let mut x_3_9516: f64 = f64::NAN;
        let mut x_4_9517: f64 = f64::NAN;
        let mut x_5_9518: f64 = f64::NAN;
        let mut x_6_9519: i64 = 0;
        let mut x_7_9520: f64 = f64::NAN;
        let mut y_3_9522: f64 = f64::NAN;
        let mut y_4_9523: f64 = f64::NAN;
        let mut y_5_9524: i64 = 0;
        let mut y_6_9525: i64 = 0;
        let mut y_7_9526: i64 = 0;
        let mut y_8_9527: f64 = f64::NAN;
        let mut n_2_9528: i64 = 0;
        let mut n_3_9529: i64 = 0;
        let mut n_4_9530: f64 = f64::NAN;
        r5_6824 = w_6815.get(5);
        r6_6825 = w_6815.get(6);
        F0_6827 = S_6811.sk_.get();
        on_6828 = (((sc_6814 == 5.0) || (sc_6814 == 6.0)) || (sc_6814 == 7.0));
        ev_6829 = (S_6811.d[22].get() % 64.0);
        if (((((sc_6814 < 4.0) || (sc_6814 == 9.0)) || (sc_6814 == 10.0)) && (ev_6829 > 22.0)) && ((ev_6829 - dt_6813) <= 22.0)) {
            S_6811.d[35].set(((i64f(m::floor((S_6811.d[22].get() / 64.0))) as f64) % (self.g_SPOTS_6190.len() as f64)));;
            S_6811.d[27].set(34.0);;
            q_6821 = self.g_SPOTS_6190.getf(S_6811.d[35].get());;
            S_6811.d[37].set(1.2);;
            i_6820 = 0;;
            'l1: while (i_6820 < 46) {
                x_6822 = ((((i_6820 as f64) + self.rng.next()) / 23.0) - 1.0);;
                y_6823 = (0.35 + (0.65 * m::sqrt(self.rng.next())));;
                self.f_grain1_934_1(&S_6811, q_6821[0], (q_6821[1] - 1.0), ((x_6822 * 13.0) * y_6823), ((-((19.0 - (5.0 * m::abs(x_6822))))) * y_6823), ((q_6821[1] + 1.0) + (m::abs(x_6822) * 2.0)), 5, 8);
                i_6820 = i_6820 + 1;
            }
        }
        if (S_6811.d[37].get() > 0.0) {
            {  let t0 = S_6811.d[37].get(); let t1 = (t0 - dt_6813); S_6811.d[37].set(t1);  };
            q_3_9504 = self.g_SPOTS_6190.getf(S_6811.d[35].get());;
            self.f_halo_87_1(q_3_9504[0], q_3_9504[1], 6, [255.0, 240.0, 192.0], (0.8 * m::max(0.0, S_6811.d[37].get())));
        }
        n_6826 = (((if (sc_6814 == 5.0) { 24 } else { (if (sc_6814 == 6.0) { 44 } else { (if (sc_6814 == 7.0) { 15 } else { 0 }) }) }) as f64) * (if ((S_6811.d[6].get() > 3.0) || tr(S_6811.d[38].get())) { m::min(1.0, (w_6815.getf(sc_6814) * 1.2)) } else { 0.0 }));;
        if on_6828 {
            S_6811.d[38].set(1.0);;
        } else {
            S_6811.d[38].set(0.0);;
        }
        S_6811.d[39].set(({ let t2 = S_6811.d[39].get(); if tr(t2) { t2 } else { 0.0 } } + (dt_6813 * n_6826)));;
        'l2: while (S_6811.d[39].get() > 1.0) {
            {  let t3 = S_6811.d[39].get(); let n_ = t3 - 1.0; S_6811.d[39].set(n_);  };
            y_3_9522 = (33.0 + (self.rng.next() * 31.0));;
            x_3_9516 = ((self.rng.next() * 140.0) - 8.0);;
            i_3_9510 = 0;;
            'l3: while (i_3_9510 < self.g_BLK_6167.len()) {
                q_4_9505 = self.g_BLK_6167.get(i_3_9510);;
                if (((m::abs((x_3_9516 - q_4_9505[0])) < (q_4_9505[2] - 1.0)) && (y_3_9522 < (q_4_9505[1] + 6.0))) && (y_3_9522 > (q_4_9505[1] - 14.0))) {
                    y_3_9522 = (q_4_9505[1] - (q_4_9505[3] * (if (i_3_9510 > 2) { 1.0 } else { m::sqrt((1.0 - (((x_3_9516 - q_4_9505[0]) * (x_3_9516 - q_4_9505[0])) / (q_4_9505[2] * q_4_9505[2])))) })));;
                }
                i_3_9510 = i_3_9510 + 1;
            }
            let _ = F0_6827.push(Arr::<f64>::of(vec![(x_3_9516 - (if (sc_6814 == 5.0) { (y_3_9522 * 0.4) } else { 0.0 })), -4.0, ((if (sc_6814 == 5.0) { 58 } else { (if (sc_6814 == 6.0) { 92 } else { 34 }) }) as f64), (if (sc_6814 == 5.0) { 0.4 } else { 0.0 }), y_3_9522, sc_6814]));
        }
        i_4_9511 = (F0_6827.len() - 1);;
        'l4: while (i_4_9511 >= 0) {
            'c4: {
                q_5_9506 = F0_6827.get(i_4_9511);;
                {  let t4 = q_5_9506.get(1); let t5 = (t4 + (q_5_9506.get(2) * dt_6813)); q_5_9506.set(1, t5);  };
                {  let t6 = q_5_9506.get(0); let t7 = (t6 + ((q_5_9506.get(2) * dt_6813) * q_5_9506.get(3))); q_5_9506.set(0, t7);  };
                if (q_5_9506.get(1) >= q_5_9506.get(4)) {
                    x_4_9517 = q_5_9506.get(0);;
                    y_4_9523 = q_5_9506.get(4);;
                    let _ = F0_6827.splice((i_4_9511 as f64), 1.0, vec![]);
                    if ((x_4_9517 < 0.0) || (x_4_9517 > 127.0)) {
                        break 'c4;
                    }
                    n_2_9528 = { let t8 = g_6812.ly_.r().geti(((i64f(m::floor((y_4_9523 + 1.0))) * 128) + i64f(m::floor(x_4_9517)))); if (t8 != 0) { t8 } else { 0 } };;
                    if (q_5_9506.get(5) == 7.0) {
                        self.f_grain1_934_1(&S_6811, x_4_9517, (y_4_9523 - 1.0), ((self.rng.next() - 0.5) * 10.0), (-10.0 - (self.rng.next() * 7.0)), (y_4_9523 + (self.rng.next() * 2.0)), 3, 9);
                        if (n_2_9528 != 0) {
                            self.f_grain1_934_2(&S_6811, x_4_9517, (y_4_9523 - 1.0), ((self.rng.next() - 0.5) * 16.0), (-8), (y_4_9523 + 6.0), 3, 9);
                        }
                    } else {
                        self.f_fan_936(&S_6811, x_4_9517, y_4_9523, (if (q_5_9506.get(5) == 6.0) { 7 } else { 5 }), (if (q_5_9506.get(5) == 6.0) { 14 } else { 9 }), 5);
                        if (((!(n_2_9528 != 0) && (y_4_9523 > 34.0)) && (S_6811.pits_.r().len() < 26)) && !S_6811.pits_.get().any(|b0_: Arr<f64>, b1_: i64| -> bool { let mut e_6830: Arr<f64> = b0_;         return ((m::abs((e_6830.get(0) - x_4_9517)) < 6.0) && (m::abs((e_6830.get(1) - y_4_9523)) < 5.0));
 })) {
                            let _ = S_6811.pits_.r().push(Arr::<f64>::of(vec![(i64f(m::round(x_4_9517)) as f64), (i64f(m::round(y_4_9523)) as f64), ((if (q_5_9506.get(5) == 6.0) { 9 } else { 5 }) as f64), ((if ((q_5_9506.get(5) == 6.0) && (self.rng.next() < 0.4)) { 1 } else { 0 }) as f64)]));
                        }
                    }
                    break 'c4;
                }
                if (q_5_9506.get(5) == 7.0) {
                    self.f_rect_23_2(i64f(m::round(q_5_9506.get(0))), i64f(m::round(q_5_9506.get(1))), 2, 2, [255.0, 255.0, 255.0], f64::NAN);
                } else {
                    n_3_9529 = (if (q_5_9506.get(5) == 6.0) { 10 } else { 7 });;
                    y_5_9524 = 0;;
                    'l5: while (y_5_9524 < n_3_9529) {
                        self.f_px_20_0((q_5_9506.get(0) - ((y_5_9524 as f64) * q_5_9506.get(3))), (q_5_9506.get(1) - (y_5_9524 as f64)), (if (q_5_9506.get(5) == 6.0) { [255.0, 228.0, 200.0] } else { [240.0, 248.0, 255.0] }), ((if ((q_5_9506.get(1) < 18.0) && (q_5_9506.get(0) < 62.0)) { 0.4 } else { 0.95 }) * (1.0 - ((y_5_9524 as f64) / (n_3_9529 as f64)))));
                        y_5_9524 = y_5_9524 + 1;
                    }
                }
            }
            i_4_9511 = i_4_9511 - 1;
        }
        if (r6_6825 > 0.05) {
            i_5_9512 = 0;;
            'l6: while (i_5_9512 < 4) {
                x_5_9518 = vg(&([40.0, 63.0, 92.0, 121.0]), i_5_9512);;
                q_6_9507 = g_6812.rim_.r().getif(x_5_9518);;
                y_6_9525 = (q_6_9507 + 1);;
                'l7: while (y_6_9525 < (q_6_9507 + 12)) {
                    n_4_9530 = (((((y_6_9525 as f64) * 0.7) - (S_6811.d[8].get() * 6.0)) + ((i_5_9512 * 3) as f64)) % 4.0);;
                    if (n_4_9530 < 0.0) {
                        n_4_9530 = (n_4_9530 + 4.0);;
                    }
                    if (n_4_9530 < 2.4) {
                        self.f_px_20_2((x_5_9518 + (((i32i((y_6_9525 - q_6_9507)) >> (2 & 31)) * (if ((i_5_9512 % 2) != 0) { 1 } else { (-1) })) as f64)), y_6_9525, self.f_lutc_932_0(&S_6811, 0, 5), r6_6825);
                        self.f_px_20_2(((x_5_9518 + 1.0) + (((i32i((y_6_9525 - q_6_9507)) >> (2 & 31)) * (if ((i_5_9512 % 2) != 0) { 1 } else { (-1) })) as f64)), y_6_9525, self.f_lutc_932_0(&S_6811, 0, 4), (r6_6825 * 0.8));
                    }
                    y_6_9525 = y_6_9525 + 1;
                }
                i_5_9512 = i_5_9512 + 1;
            }
        }
        if (w_6815.get(7) > 0.05) {
            i_6_9513 = 0;;
            'l8: while (i_6_9513 < 46) {
                x_6_9519 = ((i_6_9513 * 53) % 128);;
                y_7_9526 = (47 + ((i_6_9513 * 29) % 17));;
                if (((((i_6_9513 as f64) / 46.0) < (w_6815.get(7) * 1.1)) && !(g_6812.ly_.r().geti(((y_7_9526 * 128) + x_6_9519)) != 0)) && !((x_6_9519 < 30) && (y_7_9526 > 50))) {
                    self.f_px_20_1(x_6_9519, y_7_9526, [255.0, 255.0, 255.0], f64::NAN);
                    if ((i_6_9513 % 3) == 0) {
                        self.f_px_20_1((x_6_9519 + 1), y_7_9526, [255.0, 255.0, 255.0], f64::NAN);
                    }
                    self.f_px_20_1((x_6_9519 + 1), (y_7_9526 + 1), self.f_lutc_932_0(&S_6811, 0, 0), 0.7);
                }
                i_6_9513 = i_6_9513 + 1;
            }
        }
        if (S_6811.d[31].get() > 0.01) {
            S_6811.d[40].set(({ let t9 = S_6811.d[40].get(); if tr(t9) { t9 } else { 0.0 } } + ((dt_6813 * 26.0) * S_6811.d[31].get())));;
            'l9: while (S_6811.d[40].get() > 1.0) {
                {  let t10 = S_6811.d[40].get(); let n_ = t10 - 1.0; S_6811.d[40].set(n_);  };
                self.f_grain1_934_3(&S_6811, (7.0 + (self.rng.next() * 9.0)), 57, ((self.rng.next() - 0.35) * 9.0), (-15.0 - (self.rng.next() * 5.0)), 58, 3, 8);
            }
            i_7_9514 = 0;;
            'l10: while (i_7_9514 < 44) {
                'c10: {
                    if (((i_7_9514 as f64) / 44.0) > (S_6811.d[31].get() * 1.05)) {
                        break 'l10;
                    }
                    y_8_9527 = ((((S_6811.d[8].get() * (3.4 + (((i_7_9514 % 4) as f64) * 0.7))) + ((i_7_9514 as f64) * 23.7)) % 72.0) - 5.0);;
                    x_7_9520 = ((((i_7_9514 as f64) * 47.3) + 3.0) % 128.0);;
                    q_7_9508 = (if ((i_7_9514 % 3) != 0) { 0.85 } else { 1.0 });;
                    if ((x_7_9520 < 62.0) && (y_8_9527 < 18.0)) {
                        q_7_9508 = (q_7_9508 * 0.45);;
                    }
                    if (y_8_9527 > ((33 + ((i_7_9514 * 17) % 30)) as f64)) {
                        break 'c10;
                    }
                    self.f_px_20_0(x_7_9520, y_8_9527, [255.0, 255.0, 255.0], q_7_9508);
                    if ((i_7_9514 % 3) == 0) {
                        self.f_px_20_0((x_7_9520 + 1.0), y_8_9527, [224.0, 240.0, 255.0], q_7_9508);
                    }
                    if ((i_7_9514 % 6) == 0) {
                        self.f_px_20_0(x_7_9520, (y_8_9527 + 1.0), [224.0, 240.0, 255.0], q_7_9508);
                        self.f_px_20_0((x_7_9520 + 1.0), (y_8_9527 + 1.0), [255.0, 255.0, 255.0], q_7_9508);
                    }
                }
                i_7_9514 = i_7_9514 + 1;
            }
        }
    }

    fn f_grains_935(&self, S_6548: &R<S4>, dt_6549: f64, cols_6550: &Arr<[f64; 3]>, hi_6551: i64) {
        let mut P_6552: Ta<f32> = <Ta<f32>>::u();
        let mut o_6554: i64 = 0;
        P_6552 = S_6548.P_.get();
        o_6554 = 0;;
        'l1: while (o_6554 < 1820) {
            'c1: {
                if (P_6552.get((o_6554 + 5)) >= 0.0) {
                    if (hi_6551 != 0) {
                        if (P_6552.get((o_6554 + 1)) < 52.0) {
                            self.f_px_20_0(P_6552.get(o_6554), P_6552.get((o_6554 + 1)), cols_6550.getf(P_6552.get((o_6554 + 5))), 0.9);
                        }
                        break 'c1;
                    }
                    { let t0 = (o_6554 + 3); let t1 = P_6552.get(t0); let t2 = (t1 + (P_6552.get((o_6554 + 6)) * dt_6549)); P_6552.set(t0, t2);  };
                    { let t3 = o_6554; let t4 = P_6552.get(t3); let t5 = (t4 + (P_6552.get((o_6554 + 2)) * dt_6549)); P_6552.set(t3, t5);  };
                    { let t6 = (o_6554 + 1); let t7 = P_6552.get(t6); let t8 = (t7 + (P_6552.get((o_6554 + 3)) * dt_6549)); P_6552.set(t6, t8);  };
                    if ((P_6552.get((o_6554 + 1)) > P_6552.get((o_6554 + 4))) && (P_6552.get((o_6554 + 3)) > 0.0)) {
                        P_6552.seti((o_6554 + 5), (-1));;
                        break 'c1;
                    }
                    if (P_6552.get((o_6554 + 1)) >= 52.0) {
                        self.f_px_20_0(P_6552.get(o_6554), P_6552.get((o_6554 + 1)), cols_6550.getf(P_6552.get((o_6554 + 5))), 0.9);
                    }
                }
            }
            o_6554 = (o_6554 + 7);;
        }
    }

    fn f_headlight_956(&self, R_6796: &R<S9>, a_6797: f64, fog_6798: f64) {
        let mut X_6799: i64 = 0;
        let mut i_6800: i64 = 0;
        let mut j_6801: i64 = 0;
        let mut s_6802: i64 = 0;
        let mut x0_6803: i64 = 0;
        let mut h_6804: f64 = f64::NAN;
        X_6799 = i64f(m::round(R_6796.x_.get()));
        s_6802 = (if (R_6796.v_.get() > 0.5) { 1 } else { (-1) });
        x0_6803 = (if (s_6802 > 0) { (X_6799 + 25) } else { X_6799 });
        i_6800 = 1;;
        'l1: while (i_6800 < 24) {
            h_6804 = (1.0 + ((i_6800 as f64) * 0.14));;
            j_6801 = (-(i64f(m::round((h_6804 * ((if (fog_6798 > 0.3) { 1 } else { 0 }) as f64))))));;
            'l2: while ((j_6801 as f64) <= h_6804) {
                if ((x0_6803 + (s_6802 * i_6800)) < 104) {
                    self.f_px_20_3((x0_6803 + (s_6802 * i_6800)), ((((if (fog_6798 > 0.3) { 53 } else { 58 }) + j_6801) as f64) + (if (fog_6798 > 0.3) { ((i_6800 as f64) * 0.12) } else { 0.0 })), [255.0, 240.0, 192.0], ((a_6797 * 0.6) * (1.0 - ((i_6800 as f64) / 24.0))));
                }
                j_6801 = j_6801 + 1;
            }
            i_6800 = i_6800 + 1;
        }
    }

    fn f_line_26_3(&self, x0_400: i64, y0_401: i64, x1_402: f64, y1_403: f64, c_404: [f64; 3], a_405: f64) {
        let mut dx_406: i64 = 0;
        let mut dy_407: i64 = 0;
        let mut sx_408: i64 = 0;
        let mut sy_409: i64 = 0;
        let mut e_410: i64 = 0;
        let mut n_411: i64 = 0;
        let mut e2_412: i64 = 0;
        let mut x0_2_6910: i64 = 0;
        let mut y0_2_6911: i64 = 0;
        let mut x1_2_6912: i64 = 0;
        let mut y1_2_6913: i64 = 0;
        x0_2_6910 = x0_400;;
        y0_2_6911 = y0_401;;
        x1_2_6912 = i64f(m::round(x1_402));;
        y1_2_6913 = i64f(m::round(y1_403));;
        dx_406 = (x1_2_6912 - x0_2_6910).abs();
        dy_407 = (-((y1_2_6913 - y0_2_6911).abs()));
        sx_408 = (if (x0_2_6910 < x1_2_6912) { 1 } else { (-1) });
        sy_409 = (if (y0_2_6911 < y1_2_6913) { 1 } else { (-1) });
        e_410 = (dx_406 + dy_407);
        n_411 = 0;
        'l1: loop {
            self.f_px_20_1(x0_2_6910, y0_2_6911, c_404, a_405);
            if (((x0_2_6910 == x1_2_6912) && (y0_2_6911 == y1_2_6913)) || ({ let o_ = n_411; n_411 = o_ + 1; o_ } > 400)) {
                break 'l1;
            }
            e2_412 = (2 * e_410);
            if (e2_412 >= dy_407) {
                e_410 = (e_410 + dy_407);;
                x0_2_6910 = (x0_2_6910 + sx_408);;
            }
            if (e2_412 <= dx_406) {
                e_410 = (e_410 + dx_406);;
                y0_2_6911 = (y0_2_6911 + sy_409);;
            }
        }
    }

    fn f_sprite_925_2(&self, S_6373: &R<S4>, L_6374: &Ta<i16>, X_6375: i64, Y_6376: i64, x1_6377: i64, dim_6378: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut b_6379: f64 = f64::NAN;
        let mut q_6380: f64 = f64::NAN;
        let mut U_6381: Ta<f32> = <Ta<f32>>::u();
        let mut i_6382: i64 = 0;
        let mut p_6383: i64 = 0;
        let mut c_6384: i64 = 0;
        let mut d_6385: i64 = 0;
        let mut x_6386: i64 = 0;
        let mut y_6387: i64 = 0;
        let mut X_2_9286: i64 = 0;
        let mut Y_2_9287: i64 = 0;
        b_6379 = S_6373.d[10].get();
        q_6380 = S_6373.d[9].get();
        U_6381 = S_6373.LU_.get();
        X_2_9286 = X_6375;;
        Y_2_9287 = Y_6376;;
        i_6382 = 0;;
        'l1: while (i_6382 < L_6374.len()) {
            'c1: {
                x_6386 = (X_2_9286 + L_6374.geti(i_6382));
                y_6387 = (Y_2_9287 + L_6374.geti((i_6382 + 1)));
                if ((((((x_6386 as f64) < self.g_clip_6.x0_.get()) || (x_6386 >= x1_6377)) || ((x_6386 as f64) >= self.g_clip_6.x1_.get())) || (y_6387 < 0)) || (y_6387 >= 64)) {
                    break 'c1;
                }
                p_6383 = (((y_6387 * 128) + x_6386) * 3);;
                c_6384 = (((L_6374.geti((i_6382 + 2)) * 6) + (if tr(dim_6378) { 1 } else { L_6374.getif((((i_6382 + 3) as f64) + q_6380)) })) * 3);;
                d_6385 = (((L_6374.geti((i_6382 + 2)) * 6) + (if tr(dim_6378) { 1 } else { L_6374.getif((((i_6382 + 4) as f64) + q_6380)) })) * 3);;
                l_g_fb_5.set(p_6383, (U_6381.get(c_6384) + ((U_6381.get(d_6385) - U_6381.get(c_6384)) * b_6379)));;
                l_g_fb_5.set((p_6383 + 1), (U_6381.get((c_6384 + 1)) + ((U_6381.get((d_6385 + 1)) - U_6381.get((c_6384 + 1))) * b_6379)));;
                l_g_fb_5.set((p_6383 + 2), (U_6381.get((c_6384 + 2)) + ((U_6381.get((d_6385 + 2)) - U_6381.get((c_6384 + 2))) * b_6379)));;
            }
            i_6382 = (i_6382 + 6);;
        }
    }

    fn f_lutc_932_1(&self, S_6524: &R<S4>, m_6525: f64, t_6526: i64) -> [f64; 3] {
        let mut j_6527: f64 = f64::NAN;
        let mut U_6528: Ta<f32> = <Ta<f32>>::u();
        j_6527 = (((m_6525 * 6.0) + (t_6526 as f64)) * 3.0);
        U_6528 = S_6524.LU_.get();
        return [U_6528.getf(j_6527), U_6528.getf((j_6527 + 1.0)), U_6528.getf((j_6527 + 2.0))];
    }

    fn f_wheel_933(&self, S_6529: &R<S4>, x_6530: i64, y_6531: i64, a_6532: f64) {
        let mut d_6533: [f64; 3] = <[f64; 3]>::u();
        let mut r_6534: [f64; 3] = <[f64; 3]>::u();
        let mut h_6535: [f64; 3] = <[f64; 3]>::u();
        let mut i_6536: i64 = 0;
        let mut q_6537: f64 = f64::NAN;
        let mut x_2_9358: i64 = 0;
        d_6533 = self.f_lutc_932_0(&S_6529, 18, 3);
        r_6534 = self.f_lutc_932_0(&S_6529, 18, 5);
        h_6535 = self.f_lutc_932_0(&S_6529, 6, 4);
        x_2_9358 = x_6530;;
        self.f_hl_24_0((x_2_9358 - 1), (y_6531 - 3), 3, r_6534, f64::NAN);
        self.f_hl_24_0((x_2_9358 - 1), (y_6531 + 3), 3, r_6534, f64::NAN);
        self.f_vl_25_1((x_2_9358 - 3), (y_6531 - 1), 3, r_6534, f64::NAN);
        self.f_vl_25_1((x_2_9358 + 3), (y_6531 - 1), 3, r_6534, f64::NAN);
        self.f_rect_23_2((x_2_9358 - 2), (y_6531 - 2), 5, 5, d_6533, f64::NAN);
        i_6536 = 0;;
        'l1: while (i_6536 < 3) {
            q_6537 = (a_6532 + ((i_6536 as f64) * 2.094));;
            self.f_px_20_1(i64f(m::round(((x_2_9358 as f64) + (2.0 * m::cos(q_6537))))), i64f(m::round(((y_6531 as f64) + (2.0 * m::sin(q_6537))))), h_6535, f64::NAN);
            i_6536 = i_6536 + 1;
        }
        self.f_px_20_1(x_2_9358, y_6531, self.f_lutc_932_0(&S_6529, 7, 4), f64::NAN);
    }

    fn f_drawRover_938(&self, S_6578: &R<S4>, g_6579: &R<S8>, dt_6580: f64) {
        let mut a_6581: f64 = f64::NAN;
        let mut hh_6582: i64 = 0;
        let mut dy_6583: i64 = 0;
        let mut R_6584: R<S9> = <R<S9>>::u();
        let mut X_6585: i64 = 0;
        let mut Y_6586: i64 = 0;
        let mut i_6587: i64 = 0;
        let mut q_6588: i64 = 0;
        let mut c_6589: i64 = 0;
        let mut d_6590: f64 = f64::NAN;
        let mut c0_6591: [f64; 3] = <[f64; 3]>::u();
        let mut len_6592: f64 = f64::NAN;
        let mut x_6593: i64 = 0;
        let mut an_6594: f64 = f64::NAN;
        let mut sx_6595: i64 = 0;
        let mut sy_6596: i64 = 0;
        let mut ex_6597: f64 = f64::NAN;
        let mut ey_6598: f64 = f64::NAN;
        let mut m_6599: [f64; 3] = <[f64; 3]>::u();
        let mut bx_6600: i64 = 0;
        let mut fh_6601: i64 = 0;
        let mut wl_6602: i64 = 0;
        let mut i_2_9363: i64 = 0;
        let mut i_3_9364: i64 = 0;
        let mut i_4_9365: i64 = 0;
        let mut i_5_9366: i64 = 0;
        let mut i_6_9367: i64 = 0;
        let mut q_3_9369: i64 = 0;
        let mut q_4_9370: i64 = 0;
        let mut q_5_9371: i64 = 0;
        let mut q_6_9372: f64 = f64::NAN;
        let mut x_3_9374: i64 = 0;
        let mut x_4_9375: i64 = 0;
        let mut x_5_9376: f64 = f64::NAN;
        let mut x_6_9377: i64 = 0;
        let mut x_7_9378: i64 = 0;
        let mut x_8_9379: i64 = 0;
        let mut c_3_9381: [f64; 3] = <[f64; 3]>::u();
        let mut c_4_9382: [f64; 3] = <[f64; 3]>::u();
        let mut ex_2_9383: i64 = 0;
        let mut ey_2_9384: f64 = f64::NAN;
        let mut ey_3_9385: i64 = 0;
        let mut hh_3_9387: i64 = 0;
        let mut hh_4_9388: i64 = 0;
        let mut dy_3_9390: i64 = 0;
        R_6584 = S_6578.R_.get();
        X_6585 = i64f(m::round(R_6584.x_.get()));
        Y_6586 = 43;
        if (X_6585 > 113) {
            return;
        }
        d_6590 = (S_6578.d[9].get() + S_6578.d[10].get());
        c0_6591 = self.f_lutc_932_0(&S_6578, (if ((S_6578.d[11].get() > 0.6) && (S_6578.d[12].get() == 16.0)) { 16 } else { 0 }), 0);
        len_6592 = (if (d_6590 < 1.0) { (9.0 + (14.0 * d_6590)) } else { ((if (d_6590 < 1.5) { 20 } else { 3 }) as f64) });
        i_6587 = 0;;
        'l1: while (i_6587 < 4) {
            q_6588 = ((X_6585 + 2) + (if (d_6590 < 1.0) { i_6587 } else { (i_6587 * 3) }));;
            x_6593 = q_6588;
            'l2: while ((x_6593 as f64) < ((((X_6585 + 24) as f64) + len_6592) - ((i_6587 * 2) as f64))) {
                if (x_6593 < 104) {
                    c_6589 = (((58 + i_6587) * 128) + x_6593);;
                    if (self.g_GEO_6165.r().m_.r().geti(c_6589) != 15) {
                        self.f_px_20_1(x_6593, (58 + i_6587), c0_6591, f64::NAN);
                    }
                }
                x_6593 = x_6593 + 1;
            }
            i_6587 = i_6587 + 1;
        }
        an_6594 = self.f_lerp_3(2.75, 3.62, R_6584.arm_.get());
        sx_6595 = (X_6585 + 2);
        sy_6596 = (Y_6586 + 7);
        ex_6597 = ((sx_6595 as f64) - (8.5 * m::cos((an_6594 - 3.141592653589793))));
        ey_6598 = ((((sy_6596 - 1) as f64) - (9.0 * m::sin((3.141592653589793 - an_6594)))) + 0.0);
        ey_2_9384 = m::min(ey_6598, 56.5);;
        m_6599 = self.f_lutc_932_0(&S_6578, 6, 4);
        self.f_line_26_3(sx_6595, sy_6596, ex_6597, ey_2_9384, m_6599, f64::NAN);
        self.f_line_26_3(sx_6595, (sy_6596 + 1), ex_6597, (ey_2_9384 + 1.0), self.f_lutc_932_0(&S_6578, 6, 2), f64::NAN);
        ex_2_9383 = i64f(m::round(ex_6597));;
        ey_3_9385 = i64f(m::round(ey_2_9384));;
        self.f_rect_23_2((ex_2_9383 - 1), (ey_3_9385 - 2), 3, 5, self.f_lutc_932_0(&S_6578, 19, 4), f64::NAN);
        self.f_rect_23_2((ex_2_9383 - 2), (ey_3_9385 - 1), 5, 3, self.f_lutc_932_0(&S_6578, 19, 3), f64::NAN);
        self.f_px_20_1(i64f(m::round(((ex_2_9383 as f64) + (1.6 * m::cos(R_6584.dr_.get()))))), i64f(m::round(((ey_3_9385 as f64) + (1.6 * m::sin(R_6584.dr_.get()))))), self.f_lutc_932_0(&S_6578, 18, 1), f64::NAN);
        self.f_px_20_1(i64f(m::round(((ex_2_9383 as f64) - (1.6 * m::cos(R_6584.dr_.get()))))), i64f(m::round(((ey_3_9385 as f64) - (1.6 * m::sin(R_6584.dr_.get()))))), self.f_lutc_932_0(&S_6578, 18, 1), f64::NAN);
        R_6584.ex_.set((ex_2_9383 as f64));;
        R_6584.ey_.set((ey_3_9385 as f64));;
        self.f_sprite_925_2(&S_6578, &g_6579.rov_.get(), X_6585, Y_6586, 128, f64::NAN);
        q_3_9369 = i64f(m::round((R_6584.tip_.get() * 4.0)));;
        bx_6600 = (X_6585 + 13);
        if (R_6584.load_.get() > 0.05) {
            c_3_9381 = self.f_lutc_932_0(&S_6578, (if (S_6578.d[20].get() > 0.5) { 21 } else { 15 }), 4);;
            i_2_9363 = 1.max(i64f(m::round((R_6584.load_.get() * 4.0))));;
            x_3_9374 = 1;;
            'l3: while (x_3_9374 < 11) {
                hh_6582 = 0.max(((i_2_9363 - (if ((x_3_9374 < 2) || (x_3_9374 > 9)) { 1 } else { 0 })) - (if (((x_3_9374 * 7) % 3) == 0) { 1 } else { 0 })));; dy_6583 = i64f(m::round((((q_3_9369 * (11 - x_3_9374)) as f64) / 11.0)));;
                self.f_vl_25_1((bx_6600 + x_3_9374), (((Y_6586 + 5) - hh_6582) - dy_6583), (hh_6582 + 1), c_3_9381, f64::NAN);
                if (((x_3_9374 % 3) == 1) && (hh_6582 != 0)) {
                    self.f_px_20_1((bx_6600 + x_3_9374), (((Y_6586 + 5) - hh_6582) - dy_6583), self.f_lutc_932_0(&S_6578, 16, 5), f64::NAN);
                }
                x_3_9374 = x_3_9374 + 1;
            }
        }
        i_3_9364 = 0;;
        'l4: while (i_3_9364 < g_6579.bed_.r().len()) {
            x_4_9375 = g_6579.bed_.r().geti(i_3_9364);;
            dy_3_9390 = i64f(m::round((((q_3_9369 * (11 - x_4_9375)) as f64) / 11.0)));;
            self.f_px_20_1((bx_6600 + x_4_9375), (((Y_6586 + 3) + g_6579.bed_.r().geti((i_3_9364 + 1))) - dy_3_9390), self.f_lutc_932_0(&S_6578, g_6579.bed_.r().geti((i_3_9364 + 2)), g_6579.bed_.r().geti(((i_3_9364 + 3) + (if (d_6590 > 0.5) { (if (d_6590 > 1.5) { 2 } else { 1 }) } else { 0 })))), f64::NAN);
            i_3_9364 = (i_3_9364 + 6);;
        }
        if (R_6584.foil_.get() > 0.02) {
            q_4_9370 = i64f(m::round((R_6584.foil_.get() * 13.0)));;
            self.f_vl_25_1((X_6585 + 8), ((Y_6586 + 3) - q_4_9370), q_4_9370, m_6599, f64::NAN);
            fh_6601 = i64f(m::round((R_6584.foil_.get() * 10.0)));
            self.f_rect_23_2((X_6585 + 5), ((Y_6586 + 3) - q_4_9370), 8, fh_6601, self.f_lutc_932_0(&S_6578, 19, 4), f64::NAN);
            self.f_vl_25_1((X_6585 + 5), ((Y_6586 + 3) - q_4_9370), fh_6601, self.f_lutc_932_0(&S_6578, 19, 5), f64::NAN);
            i_4_9365 = 0;;
            'l5: while (i_4_9365 < fh_6601) {
                x_5_9376 = (((i_4_9365 as f64) + (S_6578.d[8].get() * 3.0)) % 10.0);;
                if (x_5_9376 < 3.0) {
                    self.f_hl_24_0((X_6585 + 6), (((Y_6586 + 3) - q_4_9370) + i_4_9365), 6, S_6578.teal_.get(), 0.55);
                }
                i_4_9365 = i_4_9365 + 1;
            }
        }
        if (R_6584.wing_.get() > 0.02) {
            q_5_9371 = i64f(m::round((R_6584.wing_.get() * 7.0)));;
            self.f_vl_25_1((X_6585 + 9), ((Y_6586 + 3) - q_5_9371), q_5_9371, m_6599, f64::NAN);
            self.f_vl_25_1((X_6585 + 10), ((Y_6586 + 3) - q_5_9371), q_5_9371, m_6599, f64::NAN);
            wl_6602 = i64f(m::round((4.0 + (7.0 * R_6584.wing_.get()))));
            i_5_9366 = (-wl_6602);;
            'l6: while (i_5_9366 <= wl_6602) {
                hh_3_9387 = (((Y_6586 + 2) - q_5_9371) - ((if (i_5_9366 < (-4)) { 0 } else { (if (i_5_9366 < 4) { 1 } else { 2 }) }) * (if (R_6584.wing_.get() > 0.6) { 1 } else { 0 })));;
                x_6_9377 = 0;;
                'l7: while (x_6_9377 < 4) {
                    self.f_px_20_1(((X_6585 + 10) + i_5_9366), ((hh_3_9387 + x_6_9377) - 2), (if (x_6_9377 == 0) { self.f_lutc_932_0(&S_6578, 3, (if tr(R_6584.dk_.get()) { 1 } else { 5 })) } else { (if ((((i_5_9366 + 12) % 4) == 0) || (x_6_9377 == 3)) { self.f_lutc_932_0(&S_6578, 15, (if tr(R_6584.dk_.get()) { 1 } else { 3 })) } else { self.f_lutc_932_0(&S_6578, 17, (if tr(R_6584.dk_.get()) { 1 } else { 5 })) }) }), f64::NAN);
                    x_6_9377 = x_6_9377 + 1;
                }
                i_5_9366 = i_5_9366 + 1;
            }
            if tr(R_6584.dk_.get()) {
                self.f_px_20_1(X_6585, (Y_6586 + 9), [255.0, 240.0, 192.0], f64::NAN);
                self.f_px_20_1((X_6585 + 24), (Y_6586 + 9), [255.0, 240.0, 192.0], f64::NAN);
                self.f_halo_87_0((X_6585 - 1), (Y_6586 + 9), 4, [255.0, 224.0, 160.0], 0.5);
                self.f_halo_87_0((X_6585 + 25), (Y_6586 + 9), 4, [255.0, 224.0, 160.0], 0.5);
            }
        }
        q_6_9372 = S_6578.d[11].get();;
        if (q_6_9372 > 0.3) {
            c_4_9382 = self.f_lutc_932_1(&S_6578, S_6578.d[12].get(), (if ((S_6578.d[9].get() + S_6578.d[10].get()) > 0.7) { 4 } else { 5 }));;
            hh_4_9388 = (if ((S_6578.d[5].get() == 9.0) && (q_6_9372 > 0.7)) { 2 } else { 1 });;
            x_7_9378 = 0;;
            'l8: while (x_7_9378 < 12) {
                if ((x_7_9378 as f64) < (14.0 * q_6_9372)) {
                    self.f_vl_25_1(((X_6585 + 1) + x_7_9378), ((Y_6586 + 4) - (if ((x_7_9378 > 1) && (x_7_9378 < 11)) { hh_4_9388 } else { 1 })), (if ((x_7_9378 % 5) == 2) { (hh_4_9388 + 1) } else { hh_4_9388 }), c_4_9382, f64::NAN);
                    if ((S_6578.d[5].get() == 9.0) && (q_6_9372 > 0.7)) {
                        self.f_px_20_1(((X_6585 + 13) + x_7_9378), ((Y_6586 + 2) - (if ((x_7_9378 % 4) != 0) { 1 } else { 0 })), c_4_9382, f64::NAN);
                    }
                }
                x_7_9378 = x_7_9378 + 1;
            }
            if (S_6578.d[12].get() == 21.0) {
                x_8_9379 = 1;;
                'l9: while (x_8_9379 < 24) {
                    self.f_vl_25_1((X_6585 + x_8_9379), (Y_6586 + 10), i64f(m::round((((1 + (x_8_9379 % 4)) as f64) * m::min(1.0, (q_6_9372 * 2.0))))), self.f_lutc_932_0(&S_6578, 15, 3), f64::NAN);
                    x_8_9379 = (x_8_9379 + 3);;
                }
            }
        }
        if (S_6578.d[3].get() > 0.05) {
            a_6581 = (S_6578.d[3].get() * (if (m::sin((S_6578.d[8].get() * 2.4)) > 0.0) { 1.0 } else { 0.3 }));;
            self.f_px_20_1((X_6585 + 3), (Y_6586 - 1), [255.0, 176.0, 64.0], a_6581);
            self.f_px_20_1((X_6585 + 4), (Y_6586 - 1), [255.0, 176.0, 64.0], a_6581);
            self.f_halo_87_0((X_6585 + 3), (Y_6586 - 1), 7, [255.0, 160.0, 48.0], (0.7 * a_6581));
        }
        self.f_rect_23_2((X_6585 + 4), 53, 17, 4, self.f_lutc_932_0(&S_6578, 18, 1), f64::NAN);
        i_6_9367 = 0;;
        'l10: while (i_6_9367 < 3) {
            self.f_wheel_933(&S_6578, ((X_6585 + 4) + (i_6_9367 * 8)), 56, (R_6584.a_.get() + (i_6_9367 as f64)));
            i_6_9367 = i_6_9367 + 1;
        }
    }

    fn f_grain1_934_4(&self, S_6538: &R<S4>, x_6539: f64, y_6540: f64, vx_6541: f64, vy_6542: f64, gy_6543: i64, c_6544: i64, g_6545: f64) {
        let mut P_6546: Ta<f32> = <Ta<f32>>::u();
        let mut i_6547: f64 = f64::NAN;
        P_6546 = S_6538.P_.get();
        i_6547 = S_6538.d[4].get();
        S_6538.d[4].set(((i_6547 + 1.0) % 260.0));;
        P_6546.setf((i_6547 * 7.0), x_6539);;
        P_6546.setf(((i_6547 * 7.0) + 1.0), y_6540);;
        P_6546.setf(((i_6547 * 7.0) + 2.0), vx_6541);;
        P_6546.setf(((i_6547 * 7.0) + 3.0), vy_6542);;
        P_6546.setif(((i_6547 * 7.0) + 4.0), gy_6543);;
        P_6546.setif(((i_6547 * 7.0) + 5.0), c_6544);;
        P_6546.setf(((i_6547 * 7.0) + 6.0), { let t0 = g_6545; if tr(t0) { t0 } else { 9.0 } });;
    }

    fn f_grain1_934_5(&self, S_6538: &R<S4>, x_6539: f64, y_6540: f64, vx_6541: f64, vy_6542: f64, gy_6543: f64, c_6544: i64, g_6545: f64) {
        let mut P_6546: Ta<f32> = <Ta<f32>>::u();
        let mut i_6547: f64 = f64::NAN;
        P_6546 = S_6538.P_.get();
        i_6547 = S_6538.d[4].get();
        S_6538.d[4].set(((i_6547 + 1.0) % 260.0));;
        P_6546.setf((i_6547 * 7.0), x_6539);;
        P_6546.setf(((i_6547 * 7.0) + 1.0), y_6540);;
        P_6546.setf(((i_6547 * 7.0) + 2.0), vx_6541);;
        P_6546.setf(((i_6547 * 7.0) + 3.0), vy_6542);;
        P_6546.setf(((i_6547 * 7.0) + 4.0), gy_6543);;
        P_6546.setif(((i_6547 * 7.0) + 5.0), c_6544);;
        P_6546.setf(((i_6547 * 7.0) + 6.0), { let t0 = g_6545; if tr(t0) { t0 } else { 9.0 } });;
    }

    fn f_grain1_934_6(&self, S_6538: &R<S4>, x_6539: f64, y_6540: f64, vx_6541: f64, vy_6542: i64, gy_6543: i64, c_6544: i64, g_6545: i64) {
        let mut P_6546: Ta<f32> = <Ta<f32>>::u();
        let mut i_6547: f64 = f64::NAN;
        P_6546 = S_6538.P_.get();
        i_6547 = S_6538.d[4].get();
        S_6538.d[4].set(((i_6547 + 1.0) % 260.0));;
        P_6546.setf((i_6547 * 7.0), x_6539);;
        P_6546.setf(((i_6547 * 7.0) + 1.0), y_6540);;
        P_6546.setf(((i_6547 * 7.0) + 2.0), vx_6541);;
        P_6546.setif(((i_6547 * 7.0) + 3.0), vy_6542);;
        P_6546.setif(((i_6547 * 7.0) + 4.0), gy_6543);;
        P_6546.setif(((i_6547 * 7.0) + 5.0), c_6544);;
        P_6546.setif(((i_6547 * 7.0) + 6.0), { let t0 = g_6545; if (t0 != 0) { t0 } else { 9 } });;
    }

    fn f_work_957(&self, S_6805: &R<S4>, R_6806: &R<S9>, dt_6807: f64) {
        let mut i_6808: i64 = 0;
        let mut u_6809: f64 = f64::NAN;
        let mut X_6810: f64 = f64::NAN;
        let mut u_3_9501: i64 = 0;
        X_6810 = R_6806.x_.get();
        if (X_6810 > 108.0) {
            return;
        }
        S_6805.d[41].set(({ let t0 = S_6805.d[41].get(); if tr(t0) { t0 } else { 0.0 } } + dt_6807));;
        if (R_6806.dig_.get() == 1.0) {
            'l1: while (S_6805.d[41].get() > 0.09) {
                {  let t1 = S_6805.d[41].get(); let t2 = (t1 - 0.09); S_6805.d[41].set(t2);  };
                self.f_grain1_934_4(&S_6805, R_6806.ex_.get(), (R_6806.ey_.get() - 2.0), (14.0 + (self.rng.next() * 4.0)), (-15.0 - (self.rng.next() * 2.0)), 47, 1, 9.5);
            }
        } else {
            if (R_6806.dig_.get() == 2.0) {
                'l2: while (S_6805.d[41].get() > 0.06) {
                    {  let t3 = S_6805.d[41].get(); let t4 = (t3 - 0.06); S_6805.d[41].set(t4);  };
                    self.f_grain1_934_5(&S_6805, R_6806.ex_.get(), (R_6806.ey_.get() - 2.0), (-3.0 - (self.rng.next() * 6.0)), (-17.0 - (self.rng.next() * 3.0)), (37.0 + (self.rng.next() * 4.0)), 0, 9.5);
                }
            } else {
                if (R_6806.dig_.get() == 3.0) {
                    'l3: while (S_6805.d[41].get() > 0.14) {
                        {  let t5 = S_6805.d[41].get(); let t6 = (t5 - 0.14); S_6805.d[41].set(t6);  };
                        self.f_grain1_934_4(&S_6805, R_6806.ex_.get(), (R_6806.ey_.get() - 2.0), (13.0 + (self.rng.next() * 5.0)), (-15.0 - (self.rng.next() * 2.0)), 47, 3, 9.5);
                    }
                } else {
                    if (R_6806.dig_.get() == 4.0) {
                        'l4: while (S_6805.d[41].get() > 0.028) {
                            {  let t7 = S_6805.d[41].get(); let t8 = (t7 - 0.028); S_6805.d[41].set(t8);  };
                            u_6809 = self.rng.next();;
                            if (u_6809 < 0.35) {
                                self.f_grain1_934_4(&S_6805, R_6806.ex_.get(), (R_6806.ey_.get() - 2.0), (12.0 + (self.rng.next() * 6.0)), (-15.0 - (self.rng.next() * 2.0)), 47, 2, 9.5);
                            } else {
                                self.f_grain1_934_5(&S_6805, R_6806.ex_.get(), R_6806.ey_.get(), (-6.0 - (self.rng.next() * 20.0)), (-7.0 - (self.rng.next() * 13.0)), (56.0 + (self.rng.next() * 7.0)), (if (u_6809 < 0.7) { 2 } else { 1 }), 9.5);
                            }
                        }
                    } else {
                        S_6805.d[41].set(0.0);;
                    }
                }
            }
        }
        if ((R_6806.tip_.get() > 0.8) && (R_6806.load_.get() > 0.05)) {
            i_6808 = 0;;
            'l5: while (i_6808 < 2) {
                self.f_grain1_934_6(&S_6805, (X_6810 + 25.0), (48.0 + (self.rng.next() * 2.0)), (1.0 + (self.rng.next() * 6.0)), (-1), 59, (if (i_6808 != 0) { 1 } else { 3 }), 12);
                i_6808 = i_6808 + 1;
            }
        }
        if (((m::abs(R_6806.v_.get()) > 2.0) && (X_6810 < 100.0)) && (self.rng.next() < (dt_6807 * 22.0))) {
            u_3_9501 = (if (R_6806.v_.get() > 0.0) { (-1) } else { 1 });;
            self.f_grain1_934_3(&S_6805, ((X_6810 + 4.0) + ((i64f(m::floor((self.rng.next() * 3.0))) * 8) as f64)), 58, ((u_3_9501 as f64) * (3.0 + (self.rng.next() * 6.0))), (-3.0 - (self.rng.next() * 5.0)), 60, (if (S_6805.d[11].get() > 0.5) { 3 } else { 0 }), 9);
        }
    }

    fn f_anon_939(&self, ctx_6603: &R<S5>, o_6604: &R<S0>) {
        let mut c_6605: [f64; 3] = <[f64; 3]>::u();
        let mut k_6606: R<S7> = <R<S7>>::u();
        let mut g_6607: R<S8> = <R<S8>>::u();
        let mut S_6608: R<S4> = <R<S4>>::u();
        let mut dt_6609: f64 = f64::NAN;
        let mut t_6610: f64 = f64::NAN;
        let mut i_6611: i64 = 0;
        let mut x_6613: i64 = 0;
        let mut y_6614: i64 = 0;
        let mut q_6615: f64 = f64::NAN;
        let mut a_6616: f64 = f64::NAN;
        let mut first_6617: bool = false;
        let mut sc_6618: f64 = f64::NAN;
        let mut tg_6619: i64 = 0;
        let mut w_6620: Ta<f64> = <Ta<f64>>::u();
        let mut sum_6621: f64 = f64::NAN;
        let mut dd_6622: f64 = f64::NAN;
        let mut D_6623: f64 = f64::NAN;
        let mut N_6624: f64 = f64::NAN;
        let mut Us_6625: f64 = f64::NAN;
        let mut tw_6626: [f64; 3] = <[f64; 3]>::u();
        let mut top_6631: [f64; 3] = <[f64; 3]>::u();
        let mut low_6632: [f64; 3] = <[f64; 3]>::u();
        let mut L_6633: [f64; 3] = <[f64; 3]>::u();
        let mut A_6634: [f64; 3] = <[f64; 3]>::u();
        let mut late_6635: bool = false;
        let mut pul_6636: f64 = f64::NAN;
        let mut sp_6637: f64 = f64::NAN;
        let mut si_6638: i64 = 0;
        let mut fla_6639: f64 = f64::NAN;
        let mut ec_6640: f64 = f64::NAN;
        let mut shx_6641: f64 = f64::NAN;
        let mut win_6642: [f64; 3] = <[f64; 3]>::u();
        let mut inn_6643: [f64; 3] = <[f64; 3]>::u();
        let mut R_6644: R<S9> = <R<S9>>::u();
        let mut rc_6645: f64 = f64::NAN;
        let mut cre_6646: f64 = f64::NAN;
        let mut e0_6647: f64 = f64::NAN;
        let mut e1_6648: f64 = f64::NAN;
        let mut fogC_6649: [f64; 3] = <[f64; 3]>::u();
        let mut v_6650: f64 = f64::NAN;
        let mut i_2_9394: i64 = 0;
        let mut i_3_9395: i64 = 0;
        let mut i_4_9396: i64 = 0;
        let mut i_5_9397: i64 = 0;
        let mut i_6_9398: i64 = 0;
        let mut i_7_9399: i64 = 0;
        let mut i_8_9400: i64 = 0;
        let mut i_9_9401: i64 = 0;
        let mut i_10_9402: i64 = 0;
        let mut i_11_9403: i64 = 0;
        let mut i_12_9404: i64 = 0;
        let mut i_13_9405: i64 = 0;
        let mut q_3_9407: f64 = f64::NAN;
        let mut q_4_9408: f64 = f64::NAN;
        let mut q_5_9409: R<S10> = <R<S10>>::u();
        let mut q_6_9410: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut q_7_9411: i64 = 0;
        let mut q_8_9412: Arr<f64> = <Arr<f64>>::u();
        let mut q_9_9413: [f64; 2] = <[f64; 2]>::u();
        let mut q_10_9414: i64 = 0;
        let mut q_11_9415: i64 = 0;
        let mut q_12_9416: i64 = 0;
        let mut q_13_9417: f64 = f64::NAN;
        let mut q_14_9418: bool = false;
        let mut q_15_9419: [f64; 3] = <[f64; 3]>::u();
        let mut q_16_9420: i64 = 0;
        let mut win_2_9421: [f64; 3] = <[f64; 3]>::u();
        let mut inn_2_9422: [f64; 3] = <[f64; 3]>::u();
        let mut x_3_9424: i64 = 0;
        let mut x_4_9425: f64 = f64::NAN;
        let mut x_5_9426: f64 = f64::NAN;
        let mut x_6_9427: i64 = 0;
        let mut x_7_9428: i64 = 0;
        let mut a_2_9429: f64 = f64::NAN;
        let mut a_3_9430: f64 = f64::NAN;
        let mut a_4_9431: f64 = f64::NAN;
        let mut a_5_9432: f64 = f64::NAN;
        let mut a_6_9433: f64 = f64::NAN;
        let mut y_3_9435: i64 = 0;
        let mut y_4_9436: f64 = f64::NAN;
        let mut y_5_9437: i64 = 0;
        let mut y_6_9438: i64 = 0;
        let mut y_7_9439: f64 = f64::NAN;
        k_6606 = self.f_wk_88(&ctx_6603, &o_6604);
        g_6607 = self.f_geo_905();
        S_6608 = ctx_6603.st_.r().sp_moon_.get();
        dt_6609 = k_6606.dt_.get();
        t_6610 = k_6606.t_.get();
        first_6617 = !S_6608.clone().some();
        if !S_6608.clone().some() {
            S_6608 = { let t0 = ctx_6603.st_.get(); let t1 = { let t2: f64 = 1e-9; let t3: f64 = 1e-9; let t4: f64 = 1e-9; let t5: f64 = 1e-9; let t6: Ta<f64> = Ta::<f64>::new(12.0); let t7: Ta<f64> = Ta::<f64>::new(12.0); let t8: Ta<f32> = Ta::<f32>::new(((22 * 18) as f64)); let t9: Ta<f32> = (Ta::<f32>::new(1820.0)).fill(-1.0, f64::NAN, f64::NAN); let t10: f64 = 0.0; let t11: Ta<f32> = Ta::<f32>::new(128.0); let t12: f64 = 0.0; let t13: f64 = 1e-9; let t14: f64 = 1e-9; let t15: f64 = 1e-9; let t16: f64 = 0.0; let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 16.0; let t20: f64 = 1e-9; let t21: f64 = 1e-9; let t22: f64 = 1e-9; let t23: f64 = 1e-9; let t24: [f64; 3] = [0.0, 0.0, 0.0]; let t25: [f64; 3] = [0.0, 0.0, 0.0]; let t26: f64 = 1e-9; let t27: f64 = 1e-9; let t28: [f64; 3] = [0.0, 0.0, 0.0]; let t29: f64 = 1e-9; let t30: f64 = 0.0; let t31: f64 = 1e-9; let t32: f64 = (6.0 + 1e-9); let t33: f64 = 1e-9; let t34: f64 = 1e-9; let t35: f64 = 0.75; let t36: f64 = 1e-9; let t37: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t38: Arr<Arr<f64>> = Arr::<Arr<f64>>::of(vec![]); let t39: f64 = 1e-9; let t40: f64 = 0.0; let t41: f64 = 0.7; let t42: f64 = 0.5; let t43: f64 = 1e-9; let t44: f64 = 1e-9; let t45: f64 = 1e-9; let t46: R<S9> = R::new(S9 { x_: Cell::new((32.0 + 1e-9)), v_: Cell::new(1e-9), a_: Cell::new(1e-9), arm_: Cell::new(1e-9), dr_: Cell::new(1e-9), load_: Cell::new(0.4), tip_: Cell::new(1e-9), foil_: Cell::new(1e-9), wing_: Cell::new(1e-9), dk_: Cell::new(0.0), ph_: Cell::new(0.0), dir_: Cell::new(1.0), dig_: Cell::new(0.0), ex_: Cell::new(0.0), ey_: Cell::new(0.0), tip2_: Cell::new(0.0) }); R::new(S4 { d: [Cell::new(t2), Cell::new(t3), Cell::new(t4), Cell::new(t5), Cell::new(t10), Cell::new(t12), Cell::new(t13), Cell::new(t14), Cell::new(t15), Cell::new(t16), Cell::new(t17), Cell::new(t18), Cell::new(t19), Cell::new(t20), Cell::new(t21), Cell::new(t22), Cell::new(t23), Cell::new(t26), Cell::new(t27), Cell::new(t29), Cell::new(t30), Cell::new(t31), Cell::new(t32), Cell::new(t33), Cell::new(t34), Cell::new(t35), Cell::new(t36), Cell::new(t39), Cell::new(t40), Cell::new(t41), Cell::new(t42), Cell::new(t43), Cell::new(t44), Cell::new(t45), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default(), v_: JC::new(t6), w_: JC::new(t7), LU_: JC::new(t8), P_: JC::new(t9), trk_: JC::new(t11), lc_: Cell::new(t24), gc_: Cell::new(t25), teal_: Cell::new(t28), pits_: JC::new(t37), sk_: JC::new(t38), R_: JC::new(t46), gcol_: JC::new(<Arr<[f64; 3]>>::u()) }) }; t0.sp_moon_.set(t1.clone()); t1 };;
        }
        sc_6618 = (if (o_6604.page_.get().some() && !((self.g_IX_6134.dg(o_6604.page_.get())).is_nan())) { self.g_IX_6134.dg(o_6604.page_.get()) } else { ((if (k_6606.wx_.get() == Sym(133)) { (if (k_6606.wind_.get() > ((if (S_6608.d[5].get() == 2.0) { 16 } else { 20 }) as f64)) { 2 } else { 0 }) } else { (if (k_6606.wx_.get() == Sym(163)) { 3 } else { (if (k_6606.wx_.get() == Sym(132)) { 5 } else { (if (k_6606.wx_.get() == Sym(131)) { 9 } else { 11 }) }) }) }) as f64) });
        tg_6619 = (if (o_6604.tod_.get() == Sym(164)) { 1 } else { (if (o_6604.tod_.get() == Sym(165)) { 2 } else { 0 }) });
        if first_6617 {
            S_6608.v_.r().setif(sc_6618, 1);;
            S_6608.d[5].set(sc_6618);;
            S_6608.d[7].set(((tg_6619 as f64) + 1e-9));;
        }
        if !same(sc_6618, S_6608.d[5].get()) {
            S_6608.d[5].set(sc_6618);;
            S_6608.d[6].set(1e-9);;
        }
        {  let t47 = S_6608.d[6].get(); let t48 = (t47 + dt_6609); S_6608.d[6].set(t48);  };
        {  let t49 = S_6608.d[8].get(); let t50 = (t49 + dt_6609); S_6608.d[8].set(t50);  };
        {  let t51 = S_6608.d[22].get(); let t52 = (t51 + dt_6609); S_6608.d[22].set(t52);  };
        w_6620 = S_6608.w_.get();
        sum_6621 = 1e-7;
        i_6611 = 0;;
        'l1: while (i_6611 < 12) {
            { let t53 = S_6608.v_.get(); let t54 = i_6611; let t55 = self.f_clamp_2_0((S_6608.v_.r().get(i_6611) + ((((if ((i_6611 as f64) == sc_6618) { 1 } else { (-1) }) as f64) * dt_6609) / 9.0)), 0, 1); t53.set(t54, t55); };
            q_6615 = S_6608.v_.r().get(i_6611);;
            w_6620.set(i_6611, ((q_6615 * q_6615) * (3.0 - (2.0 * q_6615))));;
            sum_6621 = (sum_6621 + w_6620.get(i_6611));;
            i_6611 = i_6611 + 1;
        }
        i_2_9394 = 0;;
        'l2: while (i_2_9394 < 12) {
            { let t56 = i_2_9394; let t57 = w_6620.get(t56); let t58 = (t57 / sum_6621); w_6620.set(t56, t58);  };
            i_2_9394 = i_2_9394 + 1;
        }
        {  let t59 = S_6608.d[7].get(); let t60 = (t59 + self.f_clamp_2_2(((tg_6619 as f64) - S_6608.d[7].get()), ((-dt_6609) / 9.0), (dt_6609 / 9.0))); S_6608.d[7].set(t60);  };
        dd_6622 = (if (S_6608.d[7].get() < 1.0) { self.f_smooth01_150_2(S_6608.d[7].get(), 0, 1) } else { (1.0 + self.f_smooth01_150_2(S_6608.d[7].get(), 1, 2)) });
        D_6623 = m::max(0.0, (1.0 - dd_6622));
        N_6624 = m::max(0.0, (dd_6622 - 1.0));
        Us_6625 = ((1.0 - D_6623) - N_6624);
        S_6608.d[9].set(((if (dd_6622 >= 1.0) { 1 } else { 0 }) as f64));;
        S_6608.d[10].set((dd_6622 - S_6608.d[9].get()));;
        if (S_6608.d[9].get() == 0.0) {
            {  let t61 = self.f_smooth01_150_1(S_6608.d[10].get(), 0.35, 1); S_6608.d[10].set(t61); };
        }
        tw_6626 = [D_6623, Us_6625, N_6624];
        top_6631 = self.f_pal_941(0, &w_6620, tw_6626);
        low_6632 = self.f_pal_941(1, &w_6620, tw_6626);
        L_6633 = self.f_scl_5(self.f_pal_941(2, &w_6620, tw_6626), (1.0 - (0.14 * N_6624)));
        A_6634 = self.f_pal_941(3, &w_6620, tw_6626);
        late_6635 = (first_6617 || (S_6608.d[6].get() > 4.0));
        self.g_WFLOOR_300.set((((0.2 * D_6623) + (0.2 * Us_6625)) + (0.17 * N_6624)));;
        pul_6636 = (0.5 + (0.5 * m::sin((S_6608.d[8].get() * 2.6))));
        sp_6637 = ((S_6608.d[8].get() + 1.0) % 6.4);
        si_6638 = (i64f(m::floor(((S_6608.d[8].get() + 1.0) / 6.4))) % 4);
        fla_6639 = (if (w_6620.get(10) < 0.05) { 0.0 } else { ((w_6620.get(10) * self.f_smooth01_150_3(sp_6637, 0, 0.3)) * (1.0 - self.f_smooth01_150_0(sp_6637, 0.7, 2.2))) });
        if (fla_6639 > 0.0) {
            L_6633 = self.f_mix_4(L_6633, [244.0, 232.0, 255.0], (fla_6639 * 0.25));;
            A_6634 = self.f_mix_4(A_6634, [184.0, 152.0, 255.0], (fla_6639 * 0.3));;
        }
        S_6608.d[34].set((1.0 - N_6624));;
        S_6608.d[3].set(w_6620.get(4));;
        ec_6640 = (S_6608.d[22].get() % 64.0);
        let _ = self.f_eas_940(Sym(166), m::max(self.g_SHUT_6188.getf(sc_6618), (if (((sc_6618 < 2.0) && (ec_6640 > 40.0)) && (ec_6640 < 47.0)) { 0.95 } else { 0.0 })), 4.5, 5.5, &S_6608, first_6617, dt_6609);
        let _ = self.f_eas_940(Sym(167), ((if ((self.g_MODE_6183.getf(sc_6618) == Sym(168)) && (S_6608.R_.r().x_.get() > 113.0)) { 1 } else { 0 }) as f64), 2.0, 2.0, &S_6608, first_6617, dt_6609);
        if (first_6617 && (self.g_MODE_6183.getf(sc_6618) == Sym(168))) {
            S_6608.d[19].set(1.0);;
        }
        let _ = self.f_eas_940(Sym(169), ((if (sc_6618 == 3.0) { 1 } else { 0 }) as f64), 9.0, 9.0, &S_6608, first_6617, dt_6609);
        let _ = self.f_eas_940(Sym(170), (if (sc_6618 == 9.0) { 1.0 } else { (if (sc_6618 == 7.0) { 0.42 } else { (if (sc_6618 == 8.0) { 0.5 } else { 0.0 }) }) }), 13.0, 11.0, &S_6608, first_6617, dt_6609);
        S_6608.d[12].set((if (S_6608.d[11].get() < 0.02) { ((if (sc_6618 == 8.0) { 21 } else { 16 }) as f64) } else { S_6608.d[12].get() }));;
        if ((sc_6618 == 9.0) || (sc_6618 == 7.0)) {
            S_6608.d[12].set(16.0);;
        }
        if ((sc_6618 == 8.0) && (w_6620.get(8) > 0.6)) {
            S_6608.d[12].set(21.0);;
        }
        S_6608.d[20].set(((if (sc_6618 == 8.0) { 1 } else { 0 }) as f64));;
        let _ = self.f_eas_940(Sym(171), ((if (sc_6618 == 9.0) { 1 } else { 0 }) as f64), 6.0, 5.0, &S_6608, first_6617, dt_6609);
        let _ = self.f_eas_940(Sym(172), ((if (sc_6618 == 7.0) { 1 } else { 0 }) as f64), 10.0, 8.0, &S_6608, first_6617, dt_6609);
        let _ = self.f_eas_940(Sym(173), ((if (sc_6618 == 10.0) { 1 } else { 0 }) as f64), 9.0, 8.0, &S_6608, first_6617, dt_6609);
        if first_6617 {
            S_6608.d[2].set(((if (sc_6618 == 1.0) { 9 } else { 0 }) as f64));;
        }
        if ((S_6608.d[2].get() > 0.0) || (sc_6618 == 1.0)) {
            {  let t62 = S_6608.d[2].get(); let t63 = (t62 + (dt_6609 * (if (sc_6618 == 1.0) { 1.0 } else { 2.2 }))); S_6608.d[2].set(t63);  };
        }
        if (S_6608.d[2].get() >= 26.0) {
            S_6608.d[2].set(0.0);;
        }
        q_3_9407 = S_6608.d[2].get();;
        S_6608.d[17].set(((if (q_3_9407 > 0.0) { 1 } else { 0 }) as f64));;
        S_6608.d[18].set((-90.0 + (q_3_9407 * 8.0)));;
        shx_6641 = (-10.0 + (q_3_9407 * 5.75));
        q_4_9408 = self.f_clamp_2_0((((N_6624 * 1.0) + (Us_6625 * 0.75)) + (D_6623 * self.f_sm_943(&self.g_LAMP_6189, &w_6620))), 0, 1);;
        S_6608.d[15].set(((q_4_9408 * (0.6 - (0.22 * N_6624))) * (1.0 - (0.8 * w_6620.get(10)))));;
        {  let t64 = self.f_mix_4(self.f_k3_942([255.0, 180.0, 92.0], [255.0, 180.0, 92.0], [255.0, 208.0, 164.0], D_6623, Us_6625, N_6624), [255.0, 72.0, 56.0], (w_6620.get(11) * 0.7)); S_6608.lc_.set(t64); };
        S_6608.d[16].set((((((N_6624 + (Us_6625 * 0.6)) + ((D_6623 * w_6620.get(4)) * 0.4)) * (1.0 - S_6608.d[13].get())) * (1.0 - (0.6 * w_6620.get(10)))) * (0.42 - (0.14 * N_6624))));;
        {  let t65 = self.f_k3_942([160.0, 255.0, 200.0], [176.0, 255.0, 184.0], [124.0, 240.0, 176.0], D_6623, Us_6625, N_6624); S_6608.gc_.set(t65); };
        win_6642 = self.f_mix_4(self.f_k3_942([255.0, 216.0, 136.0], [255.0, 204.0, 112.0], [255.0, 208.0, 120.0], D_6623, Us_6625, N_6624), [255.0, 80.0, 64.0], (w_6620.get(11) * 0.65));
        win_2_9421 = self.f_mix_4(win_6642, self.f_scl_5(A_6634, 0.6), (w_6620.get(10) * 0.8));;
        inn_6643 = self.f_mix_4(self.f_k3_942([255.0, 255.0, 255.0], [244.0, 236.0, 200.0], [220.0, 240.0, 208.0], D_6623, Us_6625, N_6624), low_6632, 0.08);
        inn_2_9422 = self.f_scl_5(inn_6643, (1.0 - (0.42 * w_6620.get(10))));;
        self.f_mkLut_926(&S_6608, L_6633, A_6634, inn_2_9422, win_2_9421);
        {  let t66 = self.f_k3_942([124.0, 255.0, 224.0], [168.0, 255.0, 176.0], [96.0, 255.0, 224.0], D_6623, Us_6625, N_6624); S_6608.teal_.set(t66); };
        self.f_rover_937(&S_6608, self.g_MODE_6183.getf(sc_6618), dt_6609, first_6617);
        R_6644 = S_6608.R_.get();
        if tr(R_6644.tip2_.get()) {
            R_6644.tip2_.set(0.0);;
            S_6608.d[25].set(1.0);;
        }
        S_6608.d[25].set(m::max(0.25, (S_6608.d[25].get() - (dt_6609 * 0.008))));;
        i_3_9395 = 0;;
        'l3: while (i_3_9395 < 128) {
            if (S_6608.trk_.r().get(i_3_9395) > 0.0) {
                { let t67 = S_6608.trk_.get(); let t68 = i_3_9395; let t69 = t67.get(t68); let t70 = (t69 - (dt_6609 / 40.0)); t67.set(t68, t70);  };
            }
            i_3_9395 = i_3_9395 + 1;
        }
        if ((m::abs(R_6644.v_.get()) > 0.3) && (R_6644.x_.get() < 104.0)) {
            i_4_9396 = 0;;
            'l4: while (i_4_9396 < 3) {
                x_6613 = ((i64f(m::round(R_6644.x_.get())) + 4) + (i_4_9396 * 8));;
                if (x_6613 < 128) {
                    S_6608.trk_.r().seti(x_6613, 1);;
                }
                i_4_9396 = i_4_9396 + 1;
            }
        }
        if (first_6617 && (sc_6618 == 9.0)) {
            x_3_9424 = 36;;
            'l5: while (x_3_9424 < 98) {
                S_6608.trk_.r().set(x_3_9424, 0.8);;
                x_3_9424 = x_3_9424 + 1;
            }
        }
        self.f_skyRows_928(top_6631, low_6632, 1, f64::NAN);
        a_6616 = (self.f_sm_943(&Arr::<f64>::of(vec![1.0, 0.9, 0.7, 0.8, 0.35, 0.8, 0.5, 0.8, 0.8, 0.6, 0.5, 0.3]), &w_6620) * (((0.25 * D_6623) + (0.55 * Us_6625)) + N_6624));;
        i_5_9397 = 0;;
        'l6: while (i_5_9397 < g_6607.star_.r().len()) {
            'c6: {
                q_5_9409 = g_6607.star_.r().get(i_5_9397);;
                x_4_9425 = ((D_6623 * 0.8) + (Us_6625 * 0.4));;
                if (((q_5_9409.b_.get() * 1.02) - 0.45) < (x_4_9425 * 0.55)) {
                    break 'c6;
                }
                self.f_px_20_0(q_5_9409.x_.get(), q_5_9409.y_.get(), (if (q_5_9409.c_.get() > 0.7) { [255.0, 224.0, 184.0] } else { [228.0, 236.0, 255.0] }), (((a_6616 * q_5_9409.b_.get()) * (0.8 + (0.2 * m::sin(((t_6610 * 0.8) + q_5_9409.p_.get()))))) * (if ((q_5_9409.x_.get() < 62.0) && (q_5_9409.y_.get() < 18.0)) { 0.55 } else { 1.0 })));
                if ((q_5_9409.big_.get() && (N_6624 > 0.5)) && (q_5_9409.x_.get() > 62.0)) {
                    self.f_px_20_0((q_5_9409.x_.get() + 1.0), q_5_9409.y_.get(), [200.0, 216.0, 255.0], (a_6616 * 0.4));
                }
            }
            i_5_9397 = i_5_9397 + 1;
        }
        if (N_6624 > 0.02) {
            self.f_milky_944(&g_6607, (N_6624 * self.f_sm_943(&Arr::<f64>::of(vec![0.5, 0.4, 0.2, 0.35, 0.1, 0.3, 0.15, 0.3, 0.3, 0.2, 0.1, 0.0]), &w_6620)));
        }
        if (Us_6625 > 0.02) {
            a_2_9429 = ((Us_6625 * (1.0 - (w_6620.get(3) * 0.85))) * (1.0 - (w_6620.get(4) * 0.4)));;
            y_6614 = (17 + i64f(m::round(((D_6623 + N_6624) * 9.0))));;
            self.f_corona_945(34, y_6614, self.f_k3_942([255.0, 240.0, 192.0], (if (w_6620.get(11) > 0.5) { [255.0, 112.0, 64.0] } else { [255.0, 216.0, 144.0] }), [255.0, 192.0, 128.0], D_6623, Us_6625, N_6624), (a_2_9429 * 0.55), S_6608.d[8].get());
            self.f_aaDisc_622(34, y_6614, 2.6, [255.0, 251.0, 232.0], (Us_6625 * (1.0 - w_6620.get(3))));
        }
        if (w_6620.get(2) > 0.01) {
            self.f_streams_929(&g_6607, 1, 30, (S_6608.d[8].get() * 26.0), 0.08, (-11), self.f_k3_942([28.0, 140.0, 132.0], [76.0, 156.0, 92.0], [20.0, 132.0, 124.0], D_6623, Us_6625, N_6624), self.f_k3_942([140.0, 255.0, 228.0], [228.0, 248.0, 144.0], [104.0, 248.0, 216.0], D_6623, Us_6625, N_6624), (w_6620.get(2) * 0.75), 0.55, f64::NAN);
        }
        if (w_6620.get(11) > 0.01) {
            self.f_streams_929(&g_6607, 0, 30, (S_6608.d[8].get() * 46.0), (-0.36), 0, self.f_k3_942([184.0, 48.0, 48.0], [216.0, 60.0, 20.0], [160.0, 32.0, 56.0], D_6623, Us_6625, N_6624), self.f_k3_942([255.0, 140.0, 92.0], [255.0, 176.0, 80.0], [240.0, 96.0, 108.0], D_6623, Us_6625, N_6624), (w_6620.get(11) * 0.7), 0.5, 1.1);
        }
        if (S_6608.d[32].get() > 0.01) {
            self.f_comet_947(((90.0 + ((1.0 - S_6608.d[32].get()) * 50.0)) + m::sin((S_6608.d[8].get() * 0.05))), (6.0 + ((1.0 - S_6608.d[32].get()) * -4.0)), self.f_k3_942([160.0, 224.0, 255.0], [255.0, 232.0, 192.0], [168.0, 220.0, 255.0], D_6623, Us_6625, N_6624), S_6608.d[8].get());
        }
        if (S_6608.d[33].get() > 0.01) {
            self.f_curtain_948(&S_6608, &g_6607, self.f_k3_942([140.0, 104.0, 224.0], [176.0, 68.0, 148.0], [104.0, 64.0, 192.0], D_6623, Us_6625, N_6624), self.f_k3_942([216.0, 192.0, 255.0], [255.0, 156.0, 192.0], [168.0, 136.0, 255.0], D_6623, Us_6625, N_6624), fla_6639, si_6638);
        }
        q_6_9410 = Arr::<[f64; 3]>::of(vec![self.f_k3_942([60.0, 120.0, 216.0], [60.0, 104.0, 184.0], [76.0, 140.0, 240.0], D_6623, Us_6625, N_6624), self.f_k3_942([184.0, 212.0, 244.0], [176.0, 184.0, 220.0], [196.0, 220.0, 255.0], D_6623, Us_6625, N_6624)]);;
        self.f_drawGlobe_628(&g_6607.globe_.get(), &q_6_9410, self.f_mix_4(top_6631, [28.0, 48.0, 96.0], 0.35), [((((-0.8) * D_6623) - (0.85 * Us_6625)) - (0.15 * N_6624)), (((0.05 * D_6623) + (0.35 * Us_6625)) - (0.15 * N_6624)), (((0.75 * D_6623) + (0.1 * Us_6625)) + (1.0 * N_6624))], (S_6608.d[8].get() * 0.25), <u16>::u(), 0.05);
        if (S_6608.d[17].get() > 0.01) {
            self.f_station_949(&S_6608, shx_6641, 4, N_6624, t_6610);
        }
        rc_6645 = ((S_6608.d[22].get() + 34.0) % 64.0);
        if first_6617 {
            S_6608.d[28].set(1.0);;
        }
        if (rc_6645 < 0.1) {
            S_6608.d[28].set(((if ((sc_6618 < 4.0) || ((sc_6618 > 7.0) && (sc_6618 < 10.0))) { 1 } else { 0 }) as f64));;
        }
        if ((rc_6645 < 32.0) && tr(S_6608.d[28].get())) {
            x_5_9426 = (103.0 - (rc_6645 * 1.5));;
            q_7_9411 = 99;;
            i_6_9398 = 1;;
            'l7: while (i_6_9398 < 7) {
                q_7_9411 = q_7_9411.min(g_6607.rim_.r().geti((i64f(m::round(x_5_9426)) + i_6_9398)));;
                i_6_9398 = i_6_9398 + 1;
            }
            self.f_sprite_925_0(&S_6608, &g_6607.far_.get(), x_5_9426, (((q_7_9411 - 4) as f64) + (6.0 * ((1.0 - self.f_smooth01_150_3(rc_6645, 0, 3.5)) + self.f_smooth01_150_2(rc_6645, 28, 32)))), 128, f64::NAN);
        }
        cre_6646 = (0.5 + (0.5 * m::sin((((S_6608.d[8].get() * 6.283185307179586) / 80.0) + 1.0))));
        e0_6647 = self.f_lerp_3(self.f_lerp_3(0.24, 0.5, cre_6646), 0.1, m::min(1.0, S_6608.d[7].get()));
        e1_6648 = self.f_lerp_3(self.f_lerp_3(0.13, 0.24, cre_6646), 0.05, self.f_clamp_2_0((S_6608.d[7].get() - 1.0), 0, 1));
        if tr(S_6608.d[9].get()) {
            e0_6647 = e1_6648;;
            e1_6648 = self.f_lerp_3(0.95, 0.8, cre_6646);;
        }
        self.f_ground_927(&S_6608, &g_6607, 0, 12, 128, 64, 0, e0_6647, e1_6648);
        if (tr(S_6608.d[17].get()) && (N_6624 > 0.02)) {
            self.f_pool_946((shx_6641 - 14.0), 46, 24, 7, [220.0, 232.0, 255.0], (((0.5 * N_6624) * self.f_smooth01_150_2(S_6608.d[2].get(), 0, 4)) * (1.0 - self.f_smooth01_150_2(S_6608.d[2].get(), 22, 26))));
        }
        i_7_9399 = (S_6608.pits_.r().len() - 1);;
        'l8: while (i_7_9399 >= 0) {
            'c8: {
                q_8_9412 = S_6608.pits_.r().get(i_7_9399);;
                {  let t71 = q_8_9412.get(2); let t72 = (t71 - dt_6609); q_8_9412.set(2, t72);  };
                if (q_8_9412.get(2) <= 0.0) {
                    let _ = S_6608.pits_.r().splice((i_7_9399 as f64), 1.0, vec![]);
                    break 'c8;
                }
                a_3_9430 = m::min(1.0, (q_8_9412.get(2) / 3.0));;
                self.f_hl_24_1((q_8_9412.get(0) - 1.0), q_8_9412.get(1), 3, self.f_lutc_932_0(&S_6608, 0, 0), a_3_9430);
                self.f_hl_24_1((q_8_9412.get(0) - 1.0), (q_8_9412.get(1) + 1.0), 3, self.f_lutc_932_0(&S_6608, 0, 5), a_3_9430);
                if tr(q_8_9412.get(3)) {
                    self.f_hl_24_1((q_8_9412.get(0) - 1.0), q_8_9412.get(1), 3, [255.0, 156.0, 80.0], self.f_clamp_2_0(((q_8_9412.get(2) - 4.0) / 4.0), 0, 1));
                }
            }
            i_7_9399 = i_7_9399 - 1;
        }
        if (S_6608.d[27].get() > 0.0) {
            {  let t73 = S_6608.d[27].get(); let t74 = (t73 - dt_6609); S_6608.d[27].set(t74);  };
            q_9_9413 = self.g_SPOTS_6190.getf({ let t75 = S_6608.d[35].get(); if tr(t75) { t75 } else { 0.0 } });;
            self.f_rays_950(&S_6608, q_9_9413[0], q_9_9413[1], m::min(1.0, (S_6608.d[27].get() / 12.0)));
        }
        if (S_6608.d[13].get() < 0.6) {
            x_6_9427 = i64f(m::round((44.0 + (9.0 * m::sin((S_6608.d[8].get() * 0.33))))));;
            self.f_hl_24_0((x_6_9427 - 2), 34, 5, [255.0, 255.0, 255.0], (0.95 * (1.0 - S_6608.d[13].get())));
            self.f_beam_951(x_6_9427, &g_6607, (0.3 * (1.0 - S_6608.d[13].get())));
        }
        q_10_9414 = i64f(m::round((9.0 * S_6608.d[25].get())));;
        y_3_9435 = (44 - q_10_9414);;
        'l9: while (y_3_9435 < 44) {
            self.f_hl_24_0(97, y_3_9435, 4, self.f_mix_4(self.f_lutc_932_0(&S_6608, 14, 4), [80.0, 200.0, 255.0], 0.35), f64::NAN);
            y_3_9435 = y_3_9435 + 1;
        }
        if (q_10_9414 != 0) {
            self.f_hl_24_0(97, (44 - q_10_9414), 4, [216.0, 248.0, 255.0], f64::NAN);
        }
        i_8_9400 = 0;;
        'l10: while (i_8_9400 < 2) {
            y_4_9436 = (43.0 - (((S_6608.d[8].get() * 2.2) + ((i_8_9400 * 4) as f64)) % 9.0));;
            if (y_4_9436 > ((44 - q_10_9414) as f64)) {
                self.f_px_20_3(((98 + (i_8_9400 * 2)) - (i32f((S_6608.d[8].get() * 0.3)) & i32i(1))), y_4_9436, [216.0, 248.0, 255.0], 0.8);
            }
            i_8_9400 = i_8_9400 + 1;
        }
        if ((sc_6618 == 8.0) || ((S_6608.d[11].get() > 0.2) && (S_6608.d[12].get() == 21.0))) {
            a_4_9431 = self.f_clamp_2_0((S_6608.d[11].get() * 2.2), 0, 1);;
            i_9_9401 = 0;;
            'l11: while (i_9_9401 < 5) {
                q_11_9415 = i64f(m::round((vg(&([3.0, 5.0, 2.0, 4.0, 3.0]), i_9_9401) * a_4_9431)));;
                self.f_vl_25_1(((96 + i_9_9401) + (if (i_9_9401 > 2) { 1 } else { 0 })), 35, q_11_9415, self.f_lutc_932_0(&S_6608, 15, 4), f64::NAN);
                i_9_9401 = i_9_9401 + 1;
            }
            i_10_9402 = 0;;
            'l12: while (i_10_9402 < 6) {
                q_12_9416 = i64f(m::round((vg(&([2.0, 4.0, 3.0, 5.0, 2.0, 3.0]), i_10_9402) * a_4_9431)));;
                self.f_vl_25_1(((105 + (i_10_9402 * 4)) - (if (i_10_9402 != 0) { 1 } else { 0 })), 47, q_12_9416, self.f_lutc_932_0(&S_6608, 15, 4), f64::NAN);
                i_10_9402 = i_10_9402 + 1;
            }
        }
        self.f_hl_24_0(99, 59, 5, self.f_lutc_932_0(&S_6608, 6, 2), f64::NAN);
        self.f_hl_24_0(100, 59, 3, [88.0, 200.0, 255.0], (0.5 + (0.4 * R_6644.tip_.get())));
        let _ = self.f_eas_940(Sym(184), self.g_TILT_6184.getf(sc_6618), 7.0, 7.0, &S_6608, first_6617, dt_6609);
        let _ = self.f_eas_940(Sym(185), ((if (sc_6618 == 11.0) { 1 } else { 0 }) as f64), 7.0, 7.0, &S_6608, first_6617, dt_6609);
        q_13_9417 = (if (sc_6618 == 1.0) { (if (S_6608.d[2].get() > 0.0) { m::atan(((shx_6641 - 14.0) / 34.0)) } else { 1.0 }) } else { (if (sc_6618 == 2.0) { (-1.1) } else { (if (((sc_6618 == 8.0) || (sc_6618 == 10.0)) || (sc_6618 == 5.0)) { 0.75 } else { (if (((sc_6618 == 6.0) || (sc_6618 == 7.0)) || (sc_6618 == 11.0)) { 0.4 } else { (1.2 * m::sin(((S_6608.d[8].get() * 0.16) + 0.5))) }) }) }) });;
        if first_6617 {
            S_6608.d[29].set(q_13_9417);;
        }
        {  let t76 = S_6608.d[29].get(); let t77 = (t76 + self.f_clamp_2_2((q_13_9417 - S_6608.d[29].get()), ((-0.28) * dt_6609), (0.28 * dt_6609))); S_6608.d[29].set(t77);  };
        y_5_9437 = (23 + i64f(m::round((S_6608.d[0].get() * 5.0))));;
        self.f_rect_23_2(13, (y_5_9437 - 1), 3, (34 - y_5_9437), self.f_lutc_932_0(&S_6608, 6, 3), f64::NAN);
        self.f_vl_25_1(15, (y_5_9437 - 1), (34 - y_5_9437), self.f_lutc_932_0(&S_6608, 6, 1), f64::NAN);
        self.f_hl_24_0(12, 33, 6, self.f_lutc_932_0(&S_6608, 3, 2), f64::NAN);
        self.f_dish_931(&S_6608, 14, y_5_9437, S_6608.d[29].get(), S_6608.d[30].get());
        if ((w_6620.get(7) > 0.3) || (w_6620.get(9) > 0.3)) {
            a_5_9432 = m::max(w_6620.get(7), w_6620.get(9));;
            q_14_9418 = (w_6620.get(7) > w_6620.get(9));;
            x_7_9428 = (14 + i64f(m::round(((4.0 * m::sin(S_6608.d[29].get())) * m::cos(S_6608.d[30].get())))));;
            i_11_9403 = (y_5_9437 - i64f(m::round((4.4 * m::sin(S_6608.d[30].get())))));;
            c_6605 = self.f_lutc_932_0(&S_6608, 16, 5);;
            if q_14_9418 {
                self.f_hl_24_0((x_7_9428 - 4), i_11_9403, 9, c_6605, a_5_9432);
                self.f_hl_24_0((x_7_9428 - 3), (i_11_9403 - 1), 6, c_6605, a_5_9432);
                if (a_5_9432 > 0.7) {
                    self.f_hl_24_0((x_7_9428 - 1), (i_11_9403 - 2), 3, c_6605, f64::NAN);
                }
            }
        }
        if ((S_6608.d[12].get() == 21.0) && (S_6608.d[11].get() > 0.2)) {
            i_12_9404 = 0;;
            'l13: while (i_12_9404 < 4) {
                self.f_vl_25_1((10 + (i_12_9404 * 3)), ((y_5_9437 - 1) + (i_12_9404 % 2)), i64f(m::round((vg(&([4.0, 6.0, 3.0, 5.0]), i_12_9404) * m::min(1.0, (S_6608.d[11].get() * 2.2))))), self.f_lutc_932_0(&S_6608, 15, 4), f64::NAN);
                i_12_9404 = i_12_9404 + 1;
            }
        }
        self.f_rail_952(&S_6608, &g_6607, dt_6609, sc_6618, first_6617);
        self.f_lander_953(&S_6608, &g_6607, dt_6609, sc_6618, first_6617, e0_6647);
        self.f_lights_955(&S_6608, &g_6607, &w_6620, pul_6636, D_6623, fla_6639, sc_6618);
        if (w_6620.get(2) > 0.02) {
            q_15_9419 = S_6608.teal_.get();;
            a_6_9433 = (w_6620.get(2) * (0.6 + (0.4 * pul_6636)));;
            self.f_halo_87_0(77, 31, 4, q_15_9419, (0.5 * a_6_9433));
            self.f_hl_24_0(75, 31, 5, q_15_9419, a_6_9433);
            self.f_px_20_1(74, 30, q_15_9419, a_6_9433);
            self.f_px_20_1(80, 30, q_15_9419, a_6_9433);
        }
        fogC_6649 = self.f_mix_4(self.f_pal_941(1, &w_6620, tw_6626), self.f_k3_942([255.0, 255.0, 255.0], [255.0, 220.0, 208.0], [196.0, 224.0, 240.0], D_6623, Us_6625, N_6624), 0.72);
        v_6650 = w_6620.get(4);
        if (v_6650 > 0.01) {
            self.f_sheet_930(17, 27, 2.4, (S_6608.d[8].get() * 0.16), self.f_mix_4(fogC_6649, low_6632, 0.35), (v_6650 * 0.75));
            self.f_sheet_930(28, 38, 2.6, (((-(S_6608.d[8].get())) * 0.2) + 3.0), fogC_6649, (v_6650 * 0.95));
            self.f_sheet_930(42, 53, 2.4, ((S_6608.d[8].get() * 0.24) + 2.0), fogC_6649, (v_6650 * 0.95));
        }
        self.f_weather_958(&S_6608, &g_6607, dt_6609, sc_6618, &w_6620, L_6633, A_6634, late_6635, &R_6644);
        {  let t78 = Arr::<[f64; 3]>::of(vec![self.f_lutc_932_0(&S_6608, 0, 5), self.f_lutc_932_0(&S_6608, 15, 5), self.f_lutc_932_0(&S_6608, 21, 3), [255.0, 255.0, 255.0], self.f_lutc_932_0(&S_6608, 0, 3), self.f_mix_4(L_6633, [255.0, 255.0, 255.0], 0.5)]); S_6608.gcol_.set(t78); };
        self.f_grains_935(&S_6608, dt_6609, &S_6608.gcol_.get(), 0);
        if (R_6644.x_.get() < 114.0) {
            if (((N_6624 + Us_6625) > 0.3) || (w_6620.get(4) > 0.3)) {
                self.f_headlight_956(&R_6644, (self.f_clamp_2_0(((N_6624 + (Us_6625 * 0.7)) + w_6620.get(4)), 0, 1) * (1.0 - w_6620.get(10))), w_6620.get(4));
            }
            self.f_drawRover_938(&S_6608, &g_6607, dt_6609);
            self.f_ground_927(&S_6608, &g_6607, 104, 40, 128, 62, 2, e0_6647, e1_6648);
        }
        if (S_6608.d[19].get() > 0.01) {
            q_16_9420 = i64f(m::round((S_6608.d[19].get() * 16.0)));;
            y_6_9438 = 0;;
            'l14: while (y_6_9438 < q_16_9420) {
                self.f_hl_24_0(101, (43 + y_6_9438), 2, (if (((i32i(y_6_9438) >> (1 & 31)) % 2) != 0) { self.f_lutc_932_0(&S_6608, 7, 3) } else { self.f_lutc_932_0(&S_6608, 21, 3) }), f64::NAN);
                y_6_9438 = y_6_9438 + 1;
            }
        }
        self.f_work_957(&S_6608, &R_6644, dt_6609);
        if (v_6650 > 0.01) {
            self.f_sheet_930(57, 64, 1.8, (((-(S_6608.d[8].get())) * 0.28) + 4.0), fogC_6649, (v_6650 * 0.95));
            i_13_9405 = 0;;
            'l15: while (i_13_9405 < 26) {
                y_7_9439 = (60.0 - (((S_6608.d[8].get() * (1.2 + (((i_13_9405 % 3) as f64) * 0.5))) + ((i_13_9405 as f64) * 7.3)) % 34.0));;
                self.f_px_20_0(((((i_13_9405 * 37) % 128) as f64) + (2.0 * m::sin(((S_6608.d[8].get() * 0.2) + (i_13_9405 as f64))))), y_7_9439, [255.0, 255.0, 255.0], ((v_6650 * 0.55) * self.f_smooth01_150_2(y_7_9439, 26, 34)));
                i_13_9405 = i_13_9405 + 1;
            }
        }
        if (w_6620.get(11) > 0.01) {
            self.f_streams_929(&g_6607, 54, 64, (S_6608.d[8].get() * 60.0), 0.1, 0, self.f_k3_942([140.0, 48.0, 64.0], [176.0, 56.0, 24.0], [112.0, 32.0, 56.0], D_6623, Us_6625, N_6624), self.f_k3_942([232.0, 136.0, 104.0], [255.0, 152.0, 80.0], [200.0, 88.0, 104.0], D_6623, Us_6625, N_6624), (w_6620.get(11) * 0.45), 0.56, f64::NAN);
        }
        self.f_grains_935(&S_6608, 0.0, &S_6608.gcol_.get(), 1);
    }

    fn f___frame_961(&self, op_6832: f64, t_6833: f64, dt_6834: f64, tod_6835: Sym, wx_6836: Sym, wind_6837: f64, page_6838: Sym, haze_6839: f64, lights_6840: bool, k_6841: f64, tt_6842: f64, p_6843: f64) {
        let mut o_6844: R<S0> = <R<S0>>::u();
        if (op_6832 == 9.0) {
            self.g___c_308.st_.set(R::new(S1 { ev_: JC::new(R::new(S2 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S3>>::u()), sp_moon_: JC::new(<R<S4>>::u()) }));;
            return;
        }
        o_6844 = R::new(S0 { tod_: Cell::new(tod_6835), wx_: Cell::new(wx_6836), wind_: Cell::new(wind_6837), haze_: Cell::new(haze_6839), lights_: Cell::new(lights_6840), future_: Cell::new(wx_6836), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6838) });
        self.g___c_308.t_.set(t_6833);;
        self.g___c_308.dt_.set(dt_6834);;
        self.g_WFLOOR_300.set(1.0);;
        self.f_noClip_19();
        self.f_anon_939(&self.g___c_308, &o_6844);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: f64, a1_: f64, a2_: f64, a3_: f64, a4_: f64, a5_: f64) -> f64 {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
