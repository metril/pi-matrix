// Converted from the JS world "nebuladrift" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("nebuladrift.bin");
static BLOBS: [&[u8]; 23] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/982b28544d.bin"), include_bytes!("blobs/7af3af8792.bin"), include_bytes!("blobs/2d1dd85f8b.bin"), include_bytes!("blobs/a6ca7511aa.bin"), include_bytes!("blobs/518b3477bb.bin"), include_bytes!("blobs/60e9acb447.bin"), include_bytes!("blobs/1890738e99.bin"), include_bytes!("blobs/922b4b25c8.bin"), include_bytes!("blobs/b831cbb422.bin"), include_bytes!("blobs/3eea65b2bb.bin"), include_bytes!("blobs/30b91716cc.bin"), include_bytes!("blobs/81f151e19a.bin"), include_bytes!("blobs/87aee0b749.bin"), include_bytes!("blobs/a88e48ce6b.bin"), include_bytes!("blobs/144be69e63.bin"), include_bytes!("blobs/62099173c0.bin"), include_bytes!("blobs/7aac3ce7d1.bin"), include_bytes!("blobs/758d6675ec.bin"), include_bytes!("blobs/4d2c720bb3.bin"), include_bytes!("blobs/1486254642.bin"), include_bytes!("blobs/c7150ce1c4.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("probe", 900.0, 34.0).night().ok(|q| !q.storm),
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
    ndrift_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), ndrift_: Ld::ld(r) } } }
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
    buf_: JC<Ta<f32>>,
    fi_: JC<Ta<f32>>,
    sh_: JC<Ta<f32>>,
    P_: JC<Ta<f32>>,
    w_: JC<Ta<f64>>,
    v_: JC<Ta<f64>>,
    pr_: JC<Ta<f64>>,
    fl_: JC<Ta<f64>>,
    ev_: JC<Ta<f64>>,
    rc_: JC<Ta<f64>>,
    cf_: JC<Ta<f64>>,
    ch_: JC<Ta<f64>>,
    cn_: JC<Ta<f64>>,
    gr_: JC<Arr<Arr<R<S20>>>>,
    cl_: JC<Arr<R<S21>>>,
    D_: JC<R<S11>>,
    star_: JC<Arr<R<S22>>>,
    el_: Cell<f64>,
    t_: Cell<f64>,
    ph_: Cell<f64>,
    g3_: Cell<f64>,
    g4_: Cell<f64>,
    vd_: Cell<f64>,
    cd_: Cell<f64>,
    cs_: Cell<f64>,
    cw_: Cell<f64>,
    tb_: JC<Ta<f32>>,
    px_: JC<Ta<f64>>,
    sf_: Cell<f64>,
    ct_: Cell<f64>,
    snow_: Cell<f64>,
    et_: Cell<f64>,
    en_: Cell<f64>,
    sc_: Cell<f64>,
    since_: Cell<f64>,
    cx_: Cell<f64>,
    hx_: Cell<f64>,
    hy_: Cell<f64>,
    cv_: JC<Ta<f32>>,
    shOn_: Cell<f64>,
    shz_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { buf_: Ld::ld(r), fi_: Ld::ld(r), sh_: Ld::ld(r), P_: Ld::ld(r), w_: Ld::ld(r), v_: Ld::ld(r), pr_: Ld::ld(r), fl_: Ld::ld(r), ev_: Ld::ld(r), rc_: Ld::ld(r), cf_: Ld::ld(r), ch_: Ld::ld(r), cn_: Ld::ld(r), gr_: Ld::ld(r), cl_: Ld::ld(r), D_: Ld::ld(r), star_: Ld::ld(r), el_: Ld::ld(r), t_: Ld::ld(r), ph_: Ld::ld(r), g3_: Ld::ld(r), g4_: Ld::ld(r), vd_: Ld::ld(r), cd_: Ld::ld(r), cs_: Ld::ld(r), cw_: Ld::ld(r), tb_: Ld::ld(r), px_: Ld::ld(r), sf_: Ld::ld(r), ct_: Ld::ld(r), snow_: Ld::ld(r), et_: Ld::ld(r), en_: Ld::ld(r), sc_: Ld::ld(r), since_: Ld::ld(r), cx_: Ld::ld(r), hx_: Ld::ld(r), hy_: Ld::ld(r), cv_: Ld::ld(r), shOn_: Ld::ld(r), shz_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S27>>,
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
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S11 {
    disc_: Cell<f64>,
    core_: Cell<f64>,
    emb_: Cell<f64>,
    gas_: Cell<f64>,
    reach_: Cell<f64>,
    hz0_: Cell<f64>,
    hz1_: Cell<f64>,
    hz2_: Cell<f64>,
    key_: Cell<f64>,
    clu_: Cell<f64>,
    fil_: Cell<f64>,
    echo_: Cell<f64>,
    stars_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { disc_: Ld::ld(r), core_: Ld::ld(r), emb_: Ld::ld(r), gas_: Ld::ld(r), reach_: Ld::ld(r), hz0_: Ld::ld(r), hz1_: Ld::ld(r), hz2_: Ld::ld(r), key_: Ld::ld(r), clu_: Ld::ld(r), fil_: Ld::ld(r), echo_: Ld::ld(r), stars_: Ld::ld(r) } } }
pub struct S12 {
    w_: Cell<f64>,
    h_: Cell<f64>,
    ox_: Cell<f64>,
    oy_: Cell<f64>,
    a_: Cell<Sym>,
    l0_: Cell<Sym>,
    m_: Cell<Sym>,
    o_: Cell<Sym>,
    h1_: Cell<Sym>,
    s_: Cell<Sym>,
    f_: Cell<Sym>,
    l1_: Cell<Sym>,
    g0_: Cell<Sym>,
    g1_: Cell<Sym>,
    g2_: Cell<Sym>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { w_: Ld::ld(r), h_: Ld::ld(r), ox_: Ld::ld(r), oy_: Ld::ld(r), a_: Ld::ld(r), l0_: Ld::ld(r), m_: Ld::ld(r), o_: Ld::ld(r), h1_: Ld::ld(r), s_: Ld::ld(r), f_: Ld::ld(r), l1_: Ld::ld(r), g0_: Ld::ld(r), g1_: Ld::ld(r), g2_: Ld::ld(r) } } }
pub struct S13 {
    ord: Ord_,
    /// o h1 s f a l0 l1 m g0 g1 g2 ev tl sn ic
    d: [JC<Ta<f32>>; 15],
    x: Extra<Ta<f32>>,
    w_: Cell<f64>,
    h_: Cell<f64>,
    ox_: Cell<f64>,
    oy_: Cell<f64>,
    sps_: JC<R<S16>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), w_: Ld::ld(r), h_: Ld::ld(r), ox_: Ld::ld(r), oy_: Ld::ld(r), sps_: Ld::ld(r) } } }
static K_S13: [Sym; 15] = [Sym(113), Sym(147), Sym(117), Sym(104), Sym(99), Sym(148), Sym(149), Sym(111), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157)];
#[inline] fn K_S13_(k: Sym) -> Option<usize> { match k.0 { 113 => Some(0), 147 => Some(1), 117 => Some(2), 104 => Some(3), 99 => Some(4), 148 => Some(5), 149 => Some(6), 111 => Some(7), 151 => Some(8), 152 => Some(9), 153 => Some(10), 154 => Some(11), 155 => Some(12), 156 => Some(13), 157 => Some(14), _ => None } }
impl S13 {
    fn dg(&self, k: Sym) -> Ta<f32> { match K_S13_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Ta<f32>) { match K_S13_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S14 {
    /// gas hero far c3 near
    d: [JC<R<S13>>; 5],
    x: Extra<R<S13>>,
    st_: JC<Ta<f32>>,
    so_: JC<Ta<f32>>,
    ray_: JC<Ta<f32>>,
    band_: JC<Ta<f32>>,
    cur_: JC<Ta<f32>>,
    U_: JC<Ta<i16>>,
    V_: JC<Ta<i16>>,
    ux_: JC<Ta<f32>>,
    uy_: JC<Ta<f32>>,
    r_: JC<Ta<f32>>,
    th_: JC<Ta<i16>>,
    tf_: JC<Ta<f32>>,
    core_: JC<Ta<f32>>,
    emb_: JC<Ta<f32>>,
    rs_: JC<Ta<f32>>,
    calm_: JC<Ta<f32>>,
    g4_: JC<Ta<f32>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(), st_: Ld::ld(r), so_: Ld::ld(r), ray_: Ld::ld(r), band_: Ld::ld(r), cur_: Ld::ld(r), U_: Ld::ld(r), V_: Ld::ld(r), ux_: Ld::ld(r), uy_: Ld::ld(r), r_: Ld::ld(r), th_: Ld::ld(r), tf_: Ld::ld(r), core_: Ld::ld(r), emb_: Ld::ld(r), rs_: Ld::ld(r), calm_: Ld::ld(r), g4_: Ld::ld(r) } } }
static K_S14: [Sym; 5] = [Sym(139), Sym(140), Sym(141), Sym(145), Sym(142)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 139 => Some(0), 140 => Some(1), 141 => Some(2), 145 => Some(3), 142 => Some(4), _ => None } }
impl S14 {
    fn dg(&self, k: Sym) -> R<S13> { match K_S14_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S13>) { match K_S14_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S15 {
    ord: Ord_,
    /// hero far near gas c1 c2 c3
    d: [JC<R<S12>>; 7],
    x: Extra<R<S12>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { ord: Ld::ld(r), d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 7] = [Sym(140), Sym(141), Sym(142), Sym(139), Sym(143), Sym(144), Sym(145)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 140 => Some(0), 141 => Some(1), 142 => Some(2), 139 => Some(3), 143 => Some(4), 144 => Some(5), 145 => Some(6), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> R<S12> { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S12>) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } self.ord.add(k); }
}
pub struct S16 {
    /// ev tl sn g0 g1 g2 a
    d: [JC<Ta<i16>>; 7],
    x: Extra<Ta<i16>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 7] = [Sym(154), Sym(155), Sym(156), Sym(151), Sym(152), Sym(153), Sym(99)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 154 => Some(0), 155 => Some(1), 156 => Some(2), 151 => Some(3), 152 => Some(4), 153 => Some(5), 99 => Some(6), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> Ta<i16> { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Ta<i16>) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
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
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S20 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    z_: Cell<f64>,
    s_: Cell<f64>,
    h_: Cell<f64>,
    f_: Cell<f64>,
    on_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), z_: Ld::ld(r), s_: Ld::ld(r), h_: Ld::ld(r), f_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S21 {
    _0_: Cell<Sym>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r) } } }
pub struct S22 {
    x_: Cell<f64>,
    y_: Cell<f64>,
    b_: Cell<f64>,
    p_: Cell<f64>,
    big_: Cell<bool>,
    c_: Cell<f64>,
    bk_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { x_: Ld::ld(r), y_: Ld::ld(r), b_: Ld::ld(r), p_: Ld::ld(r), big_: Ld::ld(r), c_: Ld::ld(r), bk_: Ld::ld(r) } } }
pub struct S23 {
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [JC<R<S24>>; 12],
    x: Extra<R<S24>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S23: [Sym; 12] = [Sym(136), Sym(159), Sym(160), Sym(158), Sym(161), Sym(133), Sym(162), Sym(163), Sym(164), Sym(135), Sym(165), Sym(134)];
#[inline] fn K_S23_(k: Sym) -> Option<usize> { match k.0 { 136 => Some(0), 159 => Some(1), 160 => Some(2), 158 => Some(3), 161 => Some(4), 133 => Some(5), 162 => Some(6), 163 => Some(7), 164 => Some(8), 135 => Some(9), 165 => Some(10), 134 => Some(11), _ => None } }
impl S23 {
    fn dg(&self, k: Sym) -> R<S24> { match K_S23_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S24>) { match K_S23_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S24 {
    wx_: Cell<Sym>,
    wind_: Cell<f64>,
    page_: Cell<Sym>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { wx_: Ld::ld(r), wind_: Ld::ld(r), page_: Ld::ld(r) } } }
pub struct S25 {
    _0_: Cell<Sym>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S26 {
    n_: Cell<f64>,
    w_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { n_: Ld::ld(r), w_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r) } } }
pub struct S27 {
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S9>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S18>,
    g_SKY_KEYS_85: Arr<R<S19>>,
    g_ZONE_130: Ta<u8>,
    g_WFLOOR_300: Cell<f64>,
    g_W3SK_304: R<S23>,
    g___c_308: R<S7>,
    g___skip_310: Cell<bool>,
    g___dur_311: Cell<f64>,
    g___evd_312: Arr<R<S8>>,
    g_ORD_6140: Arr<Sym>,
    g_MAPS_6142: R<S15>,
    g_AB_6143: Sym,
    g_DEC_6144: JC<NMap<f64>>,
    g_G_6146: JC<R<S14>>,
    g_FLOW_6148: Arr<f64>,
    g_REACH_6149: Arr<f64>,
    g_CORE_6150: Arr<[f64; 3]>,
    g_DISC_6151: Arr<f64>,
    g_EMB_6152: Arr<f64>,
    g_GAS_6153: Arr<f64>,
    g_HAZE_6154: Arr<[f64; 3]>,
    g_P36_6156: Arr<Arr<Arr<f64>>>,
    g_KIND_6168: Arr<R<S26>>,
    g_EVD_6171: [f64; 6],
    g_EVO_6172: Arr<f64>,
    g_CL_6175: Arr<[f64; 4]>,
    g_FLS_6178: Arr<[f64; 3]>,
    g_PCL_6183: Arr<R<S25>>,
}
impl Core for W {
    const ID: &'static str = "nebuladrift";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_ZONE_130: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g_W3SK_304: Ld::ld(r), g___c_308: Ld::ld(r), g___skip_310: Ld::ld(r), g___dur_311: Ld::ld(r), g___evd_312: Ld::ld(r), g_ORD_6140: Ld::ld(r), g_MAPS_6142: Ld::ld(r), g_AB_6143: Ld::ld(r), g_DEC_6144: Ld::ld(r), g_G_6146: Ld::ld(r), g_FLOW_6148: Ld::ld(r), g_REACH_6149: Ld::ld(r), g_CORE_6150: Ld::ld(r), g_DISC_6151: Ld::ld(r), g_EMB_6152: Ld::ld(r), g_GAS_6153: Ld::ld(r), g_HAZE_6154: Ld::ld(r), g_P36_6156: Ld::ld(r), g_KIND_6168: Ld::ld(r), g_EVD_6171: Ld::ld(r), g_EVO_6172: Ld::ld(r), g_CL_6175: Ld::ld(r), g_FLS_6178: Ld::ld(r), g_PCL_6183: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_310.get(), self.g___dur_311.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_937(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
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

    fn f_unpack_901(&self, s_6188: Sym, n_6189: f64) -> Ta<f32> {
        let mut q_6190: i64 = 0;
        let mut o_6191: Ta<f32> = <Ta<f32>>::u();
        let mut i_6192: i64 = 0;
        let mut p_6193: i64 = 0;
        let mut ch_6194: Sym = Sym(0);
        let mut v_6195: f64 = f64::NAN;
        let mut m_6196: f64 = f64::NAN;
        if !self.g_DEC_6144.get().some() {
            self.g_DEC_6144.set(<NMap<f64>>::of());;
            q_6190 = 0;
            'l1: while (q_6190 < 64) {
                self.g_DEC_6144.r().set((self.st.char_at(self.g_AB_6143, (q_6190 as f64)).0 as f64), (q_6190 as f64));;
                q_6190 = q_6190 + 1;
            }
        }
        o_6191 = Ta::<f32>::new(n_6189);
        i_6192 = 0;
        p_6193 = 0;
        'l2: while (p_6193 < self.st.len(s_6188)) {
            ch_6194 = self.st.char_at(s_6188, ({ let o_ = p_6193; p_6193 = o_ + 1; o_ } as f64));;
            if (ch_6194 == Sym(35)) {
                v_6195 = (self.g_DEC_6144.r().get((self.st.char_at(s_6188, ({ let o_ = p_6193; p_6193 = o_ + 1; o_ } as f64)).0 as f64)) / 63.0);;
                m_6196 = (self.g_DEC_6144.r().get((self.st.char_at(s_6188, ({ let o_ = p_6193; p_6193 = o_ + 1; o_ } as f64)).0 as f64)) + 1.0);;
                'l3: while tr({ let o_ = m_6196; m_6196 = o_ - 1.0; o_ }) {
                    o_6191.set({ let o_ = i_6192; i_6192 = o_ + 1; o_ }, v_6195);;
                }
            } else {
                o_6191.set({ let o_ = i_6192; i_6192 = o_ + 1; o_ }, (self.g_DEC_6144.r().get((ch_6194.0 as f64)) / 63.0));;
            }
        }
        return o_6191.clone();
    }

    fn f_hsh_84_0(&self, n_792: i64) -> f64 {
        let mut n_2_6940: f64 = f64::NAN;
        n_2_6940 = (m::sin((((n_792 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6940 - (i64f(m::floor(n_2_6940)) as f64));
    }

    fn f_hsh_84_1(&self, n_792: f64) -> f64 {
        let mut n_2_6940: f64 = f64::NAN;
        n_2_6940 = (m::sin(((n_792 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_6940 - (i64f(m::floor(n_2_6940)) as f64));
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
        let mut xf_2_8134: f64 = f64::NAN;
        let mut yf_2_8136: f64 = f64::NAN;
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
                    xf_2_8134 = ((xf_4116 * xf_4116) * (3.0 - (2.0 * xf_4116)));;
                    yf_2_8136 = ((yf_4117 * yf_4117) * (3.0 - (2.0 * yf_4117)));;
                    a_4120 = self.f_hsh_84_0((((xi_4114 + (yi_4115 * 57)) + seed_4098) + (o_4104 * 991)));
                    b_4121 = self.f_hsh_84_1((((x2_4118 + ((yi_4115 * 57) as f64)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    c_4122 = self.f_hsh_84_1(((((xi_4114 as f64) + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    d_4123 = self.f_hsh_84_1((((x2_4118 + (y2_4119 * 57.0)) + (seed_4098 as f64)) + ((o_4104 * 991) as f64)));
                    v_4108 = (v_4108 + (am_4109 * (((a_4120 + ((b_4121 - a_4120) * xf_2_8134)) + ((c_4122 - a_4120) * yf_2_8136)) + (((((a_4120 - b_4121) - c_4122) + d_4123) * xf_2_8134) * yf_2_8136))));;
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

    fn f_clamp_2(&self, v_318: f64, a_319: f64, b_320: f64) -> f64 {
        return (if (v_318 < a_319) { a_319 } else { (if (v_318 > b_320) { b_320 } else { v_318 }) });
    }

    fn f_smooth01_150_0(&self, p_1385: i64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2((((p_1385 - a_1386) as f64) / ((b_1387 - a_1386) as f64)), 0.0, 1.0);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_at_903(&self, M_6232: &Ta<f32>, X_6233: f64, Y_6234: f64, w_6218: f64, h_6219: f64) -> f64 {
        let mut X_2_9136: i64 = 0;
        let mut Y_2_9137: i64 = 0;
        X_2_9136 = i64f(m::round(X_6233));;
        Y_2_9137 = i64f(m::round(Y_6234));;
        return (if ((((X_2_9136 < 0) || (Y_2_9137 < 0)) || ((X_2_9136 as f64) >= w_6218)) || ((Y_2_9137 as f64) >= h_6219)) { 0.0 } else { M_6232.getf((((Y_2_9137 as f64) * w_6218) + (X_2_9136 as f64))) });
    }

    fn f_setup_902(&self) {
        let mut k_6197: Sym = Sym(0);
        let mut m_6198: R<S12> = <R<S12>>::u();
        let mut x_6199: i64 = 0;
        let mut y_6200: i64 = 0;
        let mut i_6201: i64 = 0;
        let mut j_6202: i64 = 0;
        let mut q_6203: f64 = f64::NAN;
        let mut L__6204: R<S13> = <R<S13>>::u();
        let mut z__6205: f64 = f64::NAN;
        let mut a_6206: Ta<f32> = <Ta<f32>>::u();
        let mut b_6207: Ta<f32> = <Ta<f32>>::u();
        let mut d_6208: Ta<f32> = <Ta<f32>>::u();
        let mut u_6209: i64 = 0;
        let mut v_6210: i64 = 0;
        let mut dx_6211: i64 = 0;
        let mut dy_6212: i64 = 0;
        let mut r_6213: f64 = f64::NAN;
        let mut th_6214: f64 = f64::NAN;
        let mut s1_6215: f64 = f64::NAN;
        let mut s2_6216: f64 = f64::NAN;
        let mut sw_6217: f64 = f64::NAN;
        let mut w_6218: f64 = f64::NAN;
        let mut h_6219: f64 = f64::NAN;
        let mut A_6220: Ta<f32> = <Ta<f32>>::u();
        let mut L_6221: Ta<f32> = <Ta<f32>>::u();
        let mut gx_6223: f64 = f64::NAN;
        let mut gy_6224: f64 = f64::NAN;
        let mut gr_6225: f64 = f64::NAN;
        let mut e_6226: f64 = f64::NAN;
        let mut t_6227: f64 = f64::NAN;
        let mut wt_6228: f64 = f64::NAN;
        let mut dep_6229: f64 = f64::NAN;
        let mut up_6230: f64 = f64::NAN;
        let mut sp_6231: Ta<i16> = <Ta<i16>>::u();
        let mut k_3_9089: Sym = Sym(0);
        let mut m_3_9091: R<S13> = <R<S13>>::u();
        let mut m_4_9092: R<S13> = <R<S13>>::u();
        let mut m_5_9093: R<S13> = <R<S13>>::u();
        let mut y_2_9096: i64 = 0;
        let mut y_3_9097: i64 = 0;
        let mut y_4_9098: i64 = 0;
        let mut x_3_9100: i64 = 0;
        let mut x_4_9101: i64 = 0;
        let mut x_5_9102: i64 = 0;
        let mut i_3_9104: i64 = 0;
        let mut i_4_9105: i64 = 0;
        let mut i_5_9106: f64 = f64::NAN;
        let mut q_3_9110: f64 = f64::NAN;
        let mut q_4_9111: f64 = f64::NAN;
        let mut q_5_9112: f64 = f64::NAN;
        let mut q_6_9113: Sym = Sym(0);
        let mut dx_2_9114: f64 = f64::NAN;
        let mut dy_2_9116: i64 = 0;
        let mut r_2_9118: f64 = f64::NAN;
        let mut j_2_9130: i64 = 0;
        let mut j_3_9131: i64 = 0;
        self.g_G_6146.set(R::new(S14 { d: [JC::new(<R<S13>>::u()), JC::new(<R<S13>>::u()), JC::new(<R<S13>>::u()), JC::new(<R<S13>>::u()), JC::new(<R<S13>>::u())], x: Default::default(), st_: JC::new(<Ta<f32>>::u()), so_: JC::new(<Ta<f32>>::u()), ray_: JC::new(<Ta<f32>>::u()), band_: JC::new(<Ta<f32>>::u()), cur_: JC::new(<Ta<f32>>::u()), U_: JC::new(<Ta<i16>>::u()), V_: JC::new(<Ta<i16>>::u()), ux_: JC::new(<Ta<f32>>::u()), uy_: JC::new(<Ta<f32>>::u()), r_: JC::new(<Ta<f32>>::u()), th_: JC::new(<Ta<i16>>::u()), tf_: JC::new(<Ta<f32>>::u()), core_: JC::new(<Ta<f32>>::u()), emb_: JC::new(<Ta<f32>>::u()), rs_: JC::new(<Ta<f32>>::u()), calm_: JC::new(<Ta<f32>>::u()), g4_: JC::new(<Ta<f32>>::u()) }));;
        let t0 = self.g_MAPS_6142.clone();
        'l1: for k_ in t0.ord.keys(&[Sym(140), Sym(141), Sym(142), Sym(139), Sym(143), Sym(144), Sym(145)]) {
            let on_ = match k_ { _ => t0.dg(k_).some() };
            if !on_ { continue; }
            k_6197 = k_;
                m_6198 = self.g_MAPS_6142.dg(k_6197);;
                self.g_G_6146.r().ds(k_6197, { let t1: f64 = m_6198.w_.get(); let t2: f64 = m_6198.h_.get(); let t3: f64 = m_6198.ox_.get(); let t4: f64 = m_6198.oy_.get(); R::new(S13 { d: [JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u()), JC::new(<Ta<f32>>::u())], x: Default::default(), ord: Ord_::of(vec![Sym(121), Sym(106), Sym(137), Sym(138)]), w_: Cell::new(t1), h_: Cell::new(t2), ox_: Cell::new(t3), oy_: Cell::new(t4), sps_: JC::new(<R<S16>>::u()) }) });;
                L__6204 = self.g_G_6146.r().dg(k_6197);
                z__6205 = (m_6198.w_.get() * m_6198.h_.get());
                if (k_6197 == Sym(139)) {
                    {  let t5 = self.f_unpack_901(self.g_MAPS_6142.d[3].r().o_.get(), z__6205); L__6204.d[0].set(t5); };
                    {  let t6 = self.f_unpack_901(self.g_MAPS_6142.d[3].r().h1_.get(), z__6205); L__6204.d[1].set(t6); };
                    {  let t7 = self.f_unpack_901(self.g_MAPS_6142.d[3].r().s_.get(), z__6205); L__6204.d[2].set(t7); };
                    {  let t8 = self.f_unpack_901(self.g_MAPS_6142.d[3].r().f_.get(), z__6205); L__6204.d[3].set(t8); };
                } else {
                    {  let t9 = self.f_unpack_901(m_6198.a_.get(), z__6205); L__6204.d[4].set(t9); };
                    {  let t10 = self.f_unpack_901(m_6198.l0_.get(), z__6205); L__6204.d[5].set(t10); };
                    if m_6198.l1_.get().some() {
                        {  let t11 = self.f_unpack_901(m_6198.l1_.get(), z__6205); L__6204.d[6].set(t11); };
                    }
                    {  let t12 = self.f_unpack_901(m_6198.m_.get(), z__6205); L__6204.d[7].set(t12); };
                    if (k_6197 == Sym(140)) {
                        {  let t13 = self.f_unpack_901(self.g_MAPS_6142.d[0].r().g0_.get(), z__6205); L__6204.d[8].set(t13); };
                        {  let t14 = self.f_unpack_901(self.g_MAPS_6142.d[0].r().g1_.get(), z__6205); L__6204.d[9].set(t14); };
                        {  let t15 = self.f_unpack_901(self.g_MAPS_6142.d[0].r().g2_.get(), z__6205); L__6204.d[10].set(t15); };
                    }
                }
        }
        a_6206 = self.f_tile_617(141, 10, 3);
        b_6207 = self.f_tile_617(77, 9, 2);
        d_6208 = self.f_tile_617(205, 13, 3);
        self.g_G_6146.r().st_.set(Ta::<f32>::new(16384.0));;
        self.g_G_6146.r().so_.set(Ta::<f32>::new(16384.0));;
        y_6200 = 0;;
        'l2: while (y_6200 < 64) {
            x_6199 = 0;;
            'l3: while (x_6199 < 256) {
                i_6201 = ((y_6200 * 256) + x_6199);;
                u_6209 = (i32i(((x_6199 + i64f(m::round(((b_6207.get(i_6201) - 0.5) * 26.0)))) + 512)) & i32i(255));
                v_6210 = (i32i(((y_6200 + i64f(m::round(((d_6208.get(i_6201) - 0.5) * 30.0)))) + 128)) & i32i(63));
                q_6203 = a_6206.get(((v_6210 * 256) + u_6209));;
                self.g_G_6146.r().st_.r().set(i_6201, m::pow((1.0 - m::abs(((2.0 * q_6203) - 1.0))), 1.7));;
                self.g_G_6146.r().so_.r().set(i_6201, d_6208.get(((v_6210 * 256) + (i32i((u_6209 + 77)) & i32i(255)))));;
                x_6199 = x_6199 + 1;
            }
            y_6200 = y_6200 + 1;
        }
        { let t16 = self.g_G_6146.get(); let t17 = self.f_tile_617(311, 40, 2); t16.ray_.set(t17); };
        { let t18 = self.g_G_6146.get(); let t19 = self.f_tile_617(91, 4, 7); t18.band_.set(t19); };
        { let t20 = self.g_G_6146.get(); let t21 = self.f_tile_617(57, 34, 2); t20.cur_.set(t21); };
        self.g_G_6146.r().U_.set(Ta::<i16>::new(8192.0));;
        self.g_G_6146.r().V_.set(Ta::<i16>::new(8192.0));;
        self.g_G_6146.r().ux_.set(Ta::<f32>::new(8192.0));;
        self.g_G_6146.r().uy_.set(Ta::<f32>::new(8192.0));;
        self.g_G_6146.r().r_.set(Ta::<f32>::new(8192.0));;
        self.g_G_6146.r().th_.set(Ta::<i16>::new(8192.0));;
        self.g_G_6146.r().tf_.set(Ta::<f32>::new(8192.0));;
        self.g_G_6146.r().core_.set(Ta::<f32>::new(8192.0));;
        self.g_G_6146.r().emb_.set(Ta::<f32>::new(8192.0));;
        self.g_G_6146.r().rs_.set(Ta::<f32>::new(8192.0));;
        self.g_G_6146.r().calm_.set(Ta::<f32>::new(8192.0));;
        y_2_9096 = 0;;
        'l4: while (y_2_9096 < 64) {
            x_3_9100 = 0;;
            'l5: while (x_3_9100 < 128) {
                i_3_9104 = ((y_2_9096 * 128) + x_3_9100);;
                dx_6211 = (x_3_9100 - 81);
                dy_6212 = (y_2_9096 - 16);
                r_6213 = m::sqrt((((dx_6211 * dx_6211) + (dy_6212 * dy_6212)) as f64));
                th_6214 = m::atan2((dy_6212 as f64), (dx_6211 as f64));
                s1_6215 = ((b_6207.get(((i32i(i32i(y_2_9096) << (8 & 31)) + x_3_9100) + 60)) - 0.5) * 44.0);
                s2_6216 = ((a_6206.get(((i32i(i32i(y_2_9096) << (8 & 31)) + x_3_9100) + 20)) - 0.5) * 60.0);
                self.g_G_6146.r().U_.r().seti(i_3_9104, (i32i((i64f(m::round((((th_6214 / 6.283185307179586) * 256.0) + (s1_6215 * m::min(1.0, (r_6213 / 40.0)))))) + 512)) & i32i(255)));;
                self.g_G_6146.r().V_.r().seti(i_3_9104, (i32i((i64f(m::round(((m::log((r_6213 + 9.0)) * 46.0) + (s2_6216 * 0.4)))) + 640)) & i32i(1023)));;
                self.g_G_6146.r().r_.r().set(i_3_9104, r_6213);;
                q_3_9110 = (((th_6214 / 6.283185307179586) * 256.0) + 512.0);;
                self.g_G_6146.r().th_.r().seti(i_3_9104, (i32i(i64f(m::floor(q_3_9110))) & i32i(255)));;
                self.g_G_6146.r().tf_.r().set(i_3_9104, (q_3_9110 - (i64f(m::floor(q_3_9110)) as f64)));;
                self.g_G_6146.r().rs_.r().set(i_3_9104, (m::sqrt(((((x_3_9100 - 168) * (x_3_9100 - 168)) + ((y_2_9096 + 46) * (y_2_9096 + 46))) as f64)) - 62.0));;
                q_4_9111 = (m::min(1.0, (r_6213 / 9.0)) / { let t22 = r_6213; if tr(t22) { t22 } else { 1.0 } });;
                sw_6217 = (0.5 * (d_6208.get(((i32i(i32i(y_2_9096) << (8 & 31)) + x_3_9100) + 90)) - 0.5));
                self.g_G_6146.r().ux_.r().set(i_3_9104, (((dx_6211 as f64) - ((dy_6212 as f64) * sw_6217)) * q_4_9111));;
                self.g_G_6146.r().uy_.r().set(i_3_9104, (((dy_6212 as f64) + ((dx_6211 as f64) * sw_6217)) * q_4_9111));;
                self.g_G_6146.r().core_.r().set(i_3_9104, ((0.6 * m::exp(((-r_6213) / 4.0))) + (0.26 * m::exp((((-r_6213) * r_6213) / 300.0)))));;
                dx_2_9114 = (((x_3_9100 - 44) as f64) * 0.72);;
                dy_2_9116 = (y_2_9096 - 43);;
                r_2_9118 = m::sqrt(((dx_2_9114 * dx_2_9114) + ((dy_2_9116 * dy_2_9116) as f64)));;
                self.g_G_6146.r().emb_.r().set(i_3_9104, ((0.55 * m::exp(((-r_2_9118) / 7.0))) + (0.6 * m::exp(((-r_2_9118) / 26.0)))));;
                q_5_9112 = m::max((self.f_smooth01_150_0((66 - x_3_9100), 0, 14) * self.f_smooth01_150_0((21 - y_2_9096), 0, 7)), (self.f_smooth01_150_0(x_3_9100, 94, 106) * self.f_smooth01_150_0((13 - y_2_9096), 0, 5)));;
                self.g_G_6146.r().calm_.r().set(i_3_9104, q_5_9112);;
                x_3_9100 = x_3_9100 + 1;
            }
            y_2_9096 = y_2_9096 + 1;
        }
        m_3_9091 = self.g_G_6146.r().d[0].get();;
        self.g_G_6146.r().g4_.set(Ta::<f32>::new(((m_3_9091.w_.get() * m_3_9091.h_.get()) * 4.0)));;
        i_4_9105 = 0;;
        'l6: while ((i_4_9105 as f64) < (m_3_9091.w_.get() * m_3_9091.h_.get())) {
            self.g_G_6146.r().g4_.r().set((i_4_9105 * 4), m_3_9091.d[0].r().get(i_4_9105));;
            self.g_G_6146.r().g4_.r().set(((i_4_9105 * 4) + 1), m_3_9091.d[1].r().get(i_4_9105));;
            self.g_G_6146.r().g4_.r().set(((i_4_9105 * 4) + 2), m_3_9091.d[2].r().get(i_4_9105));;
            self.g_G_6146.r().g4_.r().set(((i_4_9105 * 4) + 3), m_3_9091.d[3].r().get(i_4_9105));;
            i_4_9105 = i_4_9105 + 1;
        }
        m_4_9092 = self.g_G_6146.r().d[1].get();;
        w_6218 = m_4_9092.w_.get();
        h_6219 = m_4_9092.h_.get();
        A_6220 = m_4_9092.d[4].get();
        L_6221 = m_4_9092.d[5].get();
        m_4_9092.d[11].set(Ta::<f32>::new((w_6218 * h_6219)));;
        m_4_9092.d[12].set(Ta::<f32>::new((w_6218 * h_6219)));;
        m_4_9092.d[13].set(Ta::<f32>::new((w_6218 * h_6219)));;
        m_4_9092.d[14].set(Ta::<f32>::new((w_6218 * h_6219)));;
        y_3_9097 = 0;;
        'l7: while ((y_3_9097 as f64) < h_6219) {
            x_4_9101 = 0;;
            'l8: while ((x_4_9101 as f64) < w_6218) {
                i_5_9106 = (((y_3_9097 as f64) * w_6218) + (x_4_9101 as f64));;
                gx_6223 = (((x_4_9101 as f64) - m_4_9092.ox_.get()) - 81.0);
                gy_6224 = (((y_3_9097 as f64) - m_4_9092.oy_.get()) - 16.0);
                gr_6225 = { let t23 = m::sqrt(((gx_6223 * gx_6223) + (gy_6224 * gy_6224))); if tr(t23) { t23 } else { 1.0 } };
                gx_6223 = (gx_6223 / gr_6225);;
                gy_6224 = (gy_6224 / gr_6225);;
                e_6226 = 0.0;
                t_6227 = 0.0;
                wt_6228 = 0.0;
                j_6202 = 1;;
                'l9: while (j_6202 < 9) {
                    e_6226 = (e_6226 + ((self.f_at_903(&A_6220, ((x_4_9101 as f64) + (gx_6223 * (j_6202 as f64))), ((y_3_9097 as f64) + (gy_6224 * (j_6202 as f64))), w_6218, h_6219) * self.f_at_903(&L_6221, ((x_4_9101 as f64) + (gx_6223 * (j_6202 as f64))), ((y_3_9097 as f64) + (gy_6224 * (j_6202 as f64))), w_6218, h_6219)) * m::exp((((-j_6202) as f64) / 3.2))));;
                    wt_6228 = (wt_6228 + m::exp((((-j_6202) as f64) / 3.2)));;
                    j_6202 = j_6202 + 1;
                }
                j_2_9130 = 1;;
                'l10: while (j_2_9130 < 15) {
                    if ((gr_6225 - ((j_2_9130 * 2) as f64)) > 4.0) {
                        t_6227 = m::max(t_6227, (self.f_at_903(&A_6220, ((x_4_9101 as f64) - ((gx_6223 * (j_2_9130 as f64)) * 2.0)), ((y_3_9097 as f64) - ((gy_6224 * (j_2_9130 as f64)) * 2.0)), w_6218, h_6219) * (1.0 - ((j_2_9130 as f64) / 15.0))));;
                    }
                    j_2_9130 = j_2_9130 + 1;
                }
                m_4_9092.d[11].r().setf(i_5_9106, ((e_6226 / wt_6228) * (1.0 - A_6220.getf(i_5_9106))));;
                m_4_9092.d[12].r().setf(i_5_9106, (t_6227 * (1.0 - A_6220.getf(i_5_9106))));;
                dep_6229 = (3.0 + ((2.5 * self.f_hsh_84_1(((i64f(m::floor(((x_4_9101 as f64) / 5.0))) as f64) * 0.31))) * (0.6 + (0.4 * m::sin(((x_4_9101 as f64) * 0.9))))));
                up_6230 = 0.0;
                if (A_6220.getf(i_5_9106) > 0.3) {
                    j_3_9131 = 1;;
                    'l11: while (j_3_9131 < 6) {
                        if (self.f_at_903(&A_6220, (x_4_9101 as f64), ((y_3_9097 - j_3_9131) as f64), w_6218, h_6219) < 0.35) {
                            up_6230 = m::max(up_6230, self.f_clamp_2(((dep_6229 - (j_3_9131 as f64)) + 1.0), 0.0, 1.0));;
                            break 'l11;
                        }
                        j_3_9131 = j_3_9131 + 1;
                    }
                }
                m_4_9092.d[13].r().setf(i_5_9106, up_6230);;
                x_4_9101 = x_4_9101 + 1;
            }
            y_3_9097 = y_3_9097 + 1;
        }
        let t24 = self.g_MAPS_6142.clone();
        'l12: for k_ in t24.ord.keys(&[Sym(140), Sym(141), Sym(142), Sym(139), Sym(143), Sym(144), Sym(145)]) {
            let on_ = match k_ { _ => t24.dg(k_).some() };
            if !on_ { continue; }
            k_3_9089 = k_;
                if (k_3_9089 != Sym(139)) {
                    let t25 = self.g_G_6146.r().dg(k_3_9089);
                    'l13: for k_ in t25.ord.keys(&[Sym(121), Sym(106), Sym(113), Sym(147), Sym(117), Sym(104), Sym(137), Sym(138), Sym(99), Sym(148), Sym(149), Sym(111), Sym(150), Sym(151), Sym(152), Sym(153), Sym(154), Sym(155), Sym(156), Sym(157)]) {
                        let on_ = match k_ { Sym(121) => !t25.w_.get().is_nan(), Sym(106) => !t25.h_.get().is_nan(), Sym(137) => !t25.ox_.get().is_nan(), Sym(138) => !t25.oy_.get().is_nan(), Sym(150) => t25.sps_.get().some(), _ => t25.dg(k_).some() };
                        if !on_ { continue; }
                        q_6_9113 = k_;
                            if (true && (self.st.index_of(Sym(146), q_6_9113) >= 0)) {
                                m_5_9093 = self.g_G_6146.r().dg(k_3_9089);;
                                sp_6231 = Ta::<i16>::new((m_5_9093.h_.get() * 2.0));
                                y_4_9098 = 0;;
                                'l14: while ((y_4_9098 as f64) < m_5_9093.h_.get()) {
                                    sp_6231.seti((y_4_9098 * 2), 999);;
                                    sp_6231.seti(((y_4_9098 * 2) + 1), (-1));;
                                    x_5_9102 = 0;;
                                    'l15: while ((x_5_9102 as f64) < m_5_9093.w_.get()) {
                                        if (m_5_9093.dg(q_6_9113).getf((((y_4_9098 as f64) * m_5_9093.w_.get()) + (x_5_9102 as f64))) > 0.012) {
                                            if (sp_6231.geti((y_4_9098 * 2)) > x_5_9102) {
                                                sp_6231.seti((y_4_9098 * 2), x_5_9102);;
                                            }
                                            sp_6231.seti(((y_4_9098 * 2) + 1), x_5_9102);;
                                        }
                                        x_5_9102 = x_5_9102 + 1;
                                    }
                                    y_4_9098 = y_4_9098 + 1;
                                }
                                ({ let t26 = m_5_9093.sps_.get(); if t26.some() { t26 } else { {  let t27 = R::new(S16 { d: [JC::new(<Ta<i16>>::u()), JC::new(<Ta<i16>>::u()), JC::new(<Ta<i16>>::u()), JC::new(<Ta<i16>>::u()), JC::new(<Ta<i16>>::u()), JC::new(<Ta<i16>>::u()), JC::new(<Ta<i16>>::u())], x: Default::default() }); m_5_9093.sps_.set(t27.clone()); t27 } } }).ds(q_6_9113, sp_6231.clone());;
                            }
                    }
                }
        }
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
        let mut c_2_6794: [f64; 3] = <[f64; 3]>::u();
        c_2_6794 = self.f_C_1(c_339);;
        r_340 = self.f_lin_9(c_2_6794[0]);
        g_341 = self.f_lin_9(c_2_6794[1]);
        b_342 = self.f_lin_9(c_2_6794[2]);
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
        let mut l_2_6795: f64 = f64::NAN;
        let mut m_2_6796: f64 = f64::NAN;
        let mut s_2_6797: f64 = f64::NAN;
        l_347 = ((L_346[0] + (0.3963377774 * L_346[1])) + (0.2158037573 * L_346[2]));
        m_348 = ((L_346[0] - (0.1055613458 * L_346[1])) - (0.0638541728 * L_346[2]));
        s_349 = ((L_346[0] - (0.0894841775 * L_346[1])) - (1.291485548 * L_346[2]));
        l_2_6795 = ((l_347 * l_347) * l_347);;
        m_2_6796 = ((m_348 * m_348) * m_348);;
        s_2_6797 = ((s_349 * s_349) * s_349);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6795) - (3.3077115913 * m_2_6796)) + (0.2309699292 * s_2_6797))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6795) + (2.6097574011 * m_2_6796)) - (0.3413193965 * s_2_6797))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6795) - (0.7034186147 * m_2_6796)) + (1.707614701 * s_2_6797))) as f64)];
    }

    fn f_mixLab_14(&self, a_351: [f64; 3], b_352: [f64; 3], t_353: f64) -> [f64; 3] {
        let mut A_354: [f64; 3] = <[f64; 3]>::u();
        let mut B_355: [f64; 3] = <[f64; 3]>::u();
        A_354 = self.f_labOf_13(a_351);
        B_355 = self.f_labOf_13(b_352);
        return self.f_fromLab_12([(A_354[0] + ((B_355[0] - A_354[0]) * t_353)), (A_354[1] + ((B_355[1] - A_354[1]) * t_353)), (A_354[2] + ((B_355[2] - A_354[2]) * t_353))]);
    }

    fn f_skyAt_75(&self, el_715: f64) -> Arr<[f64; 3]> {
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
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_719: f64 = b0_;         return self.f_mixLab_14(k_716.at((i_717 - 1)).c_.r().getf(n_719), k_716.at(i_717).c_.r().getf(n_719), t_718);
 });
            }
            i_717 = i_717 + 1;
        }
        <Arr<[f64; 3]>>::u()
    }

    fn f_wk_88(&self, c_813: &R<S7>, o_814: &R<S0>) -> R<S10> {
        let mut s_815: R<S5> = <R<S5>>::u();
        let mut T_816: R<S17> = <R<S17>>::u();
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
        {  let t16 = self.f_clamp_2((s_815.sa_.get() + (dt_817 * (if (o_814.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_814.wx_.get() == Sym(133)) || storm_819) { (-0.08) } else { (-0.015) }) }))), 0.0, 1.0); s_815.sa_.set(t16); };
        el_822 = s_815.el_.get();
        return { let t17: f64 = t_818; let t18: f64 = dt_817; let t19: R<S5> = s_815.clone(); let t20: f64 = el_822; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_822); let t22: f64 = self.f_clamp_2(((el_822 + 0.12) / 0.15), 0.0, 1.0); let t23: f64 = (i64f(m::round(s_815.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_815.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_822 / 0.5), 0.0, 1.0); let t26: f64 = self.f_clamp_2(((-el_822) / 0.25), 0.0, 1.0); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_822 - 0.12)) / 0.2)), 0.0, 1.0); let t28: f64 = s_815.wind_.get(); let t29: f64 = wf_821; let t30: f64 = s_815.dr_.get(); let t31: f64 = s_815.sw_.get(); let t32: f64 = s_815.fl_.get(); let t33: Sym = o_814.wx_.get(); let t34: bool = ((o_814.wx_.get() == Sym(133)) || storm_819); let t35: bool = (o_814.wx_.get() == Sym(135)); let t36: bool = storm_819; let t37: bool = (o_814.wx_.get() != Sym(136)); let t38: bool = o_814.lights_.get(); let t39: f64 = o_814.haze_.get(); let t40: Sym = o_814.future_.get(); let t41: f64 = s_815.sa_.get(); R::new(S10 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_mkStars_623(&self, n_4172: i64, y1_4173: i64, seed_4174: i64) -> Arr<R<S22>> {
        let mut r_4175: RngF = <RngF>::u();
        let mut a_4176: Arr<R<S22>> = <Arr<R<S22>>>::u();
        let mut i_4177: i64 = 0;
        r_4175 = RngF::of((seed_4174 as f64));
        a_4176 = Arr::<R<S22>>::of(vec![]);
        i_4177 = 0;;
        'l1: while (i_4177 < n_4172) {
            let _ = a_4176.clone().push({ let t0: f64 = (i64f(m::floor((r_4175.clone().next() * 128.0))) as f64); let t1: f64 = (i64f(m::floor((r_4175.clone().next() * (y1_4173 as f64)))) as f64); let t2: f64 = (0.45 + (r_4175.clone().next() * 0.55)); let t3: f64 = (r_4175.clone().next() * 6.28); let t4: bool = (r_4175.clone().next() > 0.88); let t5: f64 = r_4175.clone().next(); R::new(S22 { x_: Cell::new(t0), y_: Cell::new(t1), b_: Cell::new(t2), p_: Cell::new(t3), big_: Cell::new(t4), c_: Cell::new(t5), bk_: Cell::new(f64::NAN) }) });
            i_4177 = i_4177 + 1;
        }
        return a_4176.clone();
    }

    fn f_smooth01_150_1(&self, p_1385: f64, a_1386: i64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2(((p_1385 - (a_1386 as f64)) / ((b_1387 - a_1386) as f64)), 0.0, 1.0);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_evLife_920(&self, S_6560: &R<S6>, dt_6561: f64) {
        let mut id_6562: f64 = f64::NAN;
        let mut i_6563: i64 = 0;
        {  let t0 = S_6560.et_.get(); let t1 = (t0 - dt_6561); S_6560.et_.set(t1);  };
        if (S_6560.et_.get() <= 0.0) {
            id_6562 = self.g_EVO_6172.getf((S_6560.en_.get() % (self.g_EVO_6172.len() as f64)));
            {  let t2 = S_6560.en_.get(); let n_ = t2 + 1.0; S_6560.en_.set(n_);  };
            S_6560.et_.set((if (id_6562 == 5.0) { 6.0 } else { (vgf(&self.g_EVD_6171, id_6562) + 1.5) }));;
            if (S_6560.ev_.r().getf(id_6562) < 0.0) {
                S_6560.ev_.r().setif(id_6562, 0);;
            }
        }
        i_6563 = 0;
        'l1: while (i_6563 < 6) {
            if (S_6560.ev_.r().get(i_6563) >= 0.0) {
                { let t3 = S_6560.ev_.get(); let t4 = i_6563; let t5 = t3.get(t4); let t6 = (t5 + (dt_6561 / vg(&self.g_EVD_6171, i_6563))); t3.set(t4, t6);  };
                if (S_6560.ev_.r().get(i_6563) >= 1.0) {
                    S_6560.ev_.r().seti(i_6563, (-1));;
                }
            }
            i_6563 = i_6563 + 1;
        }
    }

    fn f_gasPass_907(&self, S_6239: &R<S6>, P_6240: &Ta<f32>, D_6241: &R<S11>) {
        let mut g_6242: R<S13> = <R<S13>>::u();
        let mut w_6243: f64 = f64::NAN;
        let mut A4_6244: Ta<f32> = <Ta<f32>>::u();
        let mut w4_6245: i64 = 0;
        let mut ia_6246: i64 = 0;
        let mut ib_6247: i64 = 0;
        let mut B_6248: Ta<f32> = <Ta<f32>>::u();
        let mut ux_6249: Ta<f32> = <Ta<f32>>::u();
        let mut uy_6250: Ta<f32> = <Ta<f32>>::u();
        let mut p1_6251: f64 = f64::NAN;
        let mut p2_6252: f64 = f64::NAN;
        let mut k1_6253: f64 = f64::NAN;
        let mut k2_6254: f64 = f64::NAN;
        let mut d1_6255: f64 = f64::NAN;
        let mut d2_6256: f64 = f64::NAN;
        let mut ox_6257: f64 = f64::NAN;
        let mut oy_6258: f64 = f64::NAN;
        let mut x_6259: i64 = 0;
        let mut y_6260: i64 = 0;
        let mut i_6261: i64 = 0;
        let mut j_6262: i64 = 0;
        let mut n_6263: i64 = 0;
        let mut X_6264: f64 = f64::NAN;
        let mut Y_6265: f64 = f64::NAN;
        let mut xi_6266: i64 = 0;
        let mut yi_6267: i64 = 0;
        let mut fx_6268: f64 = f64::NAN;
        let mut fy_6269: f64 = f64::NAN;
        let mut a_6270: f64 = f64::NAN;
        let mut b_6271: f64 = f64::NAN;
        let mut c_6272: f64 = f64::NAN;
        let mut d_6273: f64 = f64::NAN;
        let mut o_6274: f64 = f64::NAN;
        let mut h_6275: f64 = f64::NAN;
        let mut s_6276: f64 = f64::NAN;
        let mut f_6277: f64 = f64::NAN;
        let mut br_6278: f64 = f64::NAN;
        let mut mxX_6279: f64 = f64::NAN;
        let mut mxY_6280: f64 = f64::NAN;
        let mut z0_6281: f64 = f64::NAN;
        let mut emb_6282: f64 = f64::NAN;
        let mut core_6283: f64 = f64::NAN;
        let mut E_6284: Ta<f32> = <Ta<f32>>::u();
        let mut K_6285: Ta<f32> = <Ta<f32>>::u();
        let mut t0_6286: f64 = f64::NAN;
        let mut t1_6287: f64 = f64::NAN;
        let mut t2_6288: f64 = f64::NAN;
        let mut q0_6289: f64 = f64::NAN;
        let mut q1_6290: f64 = f64::NAN;
        let mut q2_6291: f64 = f64::NAN;
        let mut st_6292: Ta<f32> = <Ta<f32>>::u();
        let mut U_6293: Ta<i16> = <Ta<i16>>::u();
        let mut V_6294: Ta<i16> = <Ta<i16>>::u();
        let mut off_6295: i64 = 0;
        let mut ff_6296: f64 = f64::NAN;
        let mut fil_6297: f64 = f64::NAN;
        let mut qy_6298: f64 = f64::NAN;
        let mut b0_6299: f64 = f64::NAN;
        let mut b1_6300: f64 = f64::NAN;
        let mut b2_6301: f64 = f64::NAN;
        let mut dd_6302: f64 = f64::NAN;
        let mut kk_6303: f64 = f64::NAN;
        let mut Fi_6304: f64 = f64::NAN;
        let mut R_6305: f64 = f64::NAN;
        let mut Gr_6306: f64 = f64::NAN;
        let mut Bl_6307: f64 = f64::NAN;
        let mut ia_2_9138: i64 = 0;
        let mut ib_2_9139: i64 = 0;
        let mut n_2_9149: i64 = 0;
        let mut X_2_9153: f64 = f64::NAN;
        let mut Y_2_9155: f64 = f64::NAN;
        let mut a_3_9165: f64 = f64::NAN;
        let mut a_4_9166: f64 = f64::NAN;
        let mut a_5_9167: f64 = f64::NAN;
        let mut a_6_9168: f64 = f64::NAN;
        let mut a_7_9169: f64 = f64::NAN;
        let mut a_8_9170: f64 = f64::NAN;
        let mut a_9_9171: f64 = f64::NAN;
        let mut a_10_9172: f64 = f64::NAN;
        let mut a_11_9173: f64 = f64::NAN;
        g_6242 = self.g_G_6146.r().d[0].get();
        w_6243 = g_6242.w_.get();
        A4_6244 = self.g_G_6146.r().g4_.get();
        w4_6245 = (i32f((w_6243 * 4.0)) | i32i(0));
        ia_6246 = 0;
        ib_6247 = 0;
        B_6248 = S_6239.buf_.get();
        ux_6249 = self.g_G_6146.r().ux_.get();
        uy_6250 = self.g_G_6146.r().uy_.get();
        p1_6251 = (S_6239.ph_.get() % 1.0);
        p2_6252 = ((S_6239.ph_.get() + 0.5) % 1.0);
        k1_6253 = (1.0 - m::abs(((2.0 * p1_6251) - 1.0)));
        k2_6254 = (1.0 - k1_6253);
        d1_6255 = ((p1_6251 - 0.5) * D_6241.reach_.get());
        d2_6256 = ((p2_6252 - 0.5) * D_6241.reach_.get());
        ox_6257 = ((g_6242.ox_.get() + 0.000001) - (S_6239.cx_.get() * 0.05));
        oy_6258 = (g_6242.oy_.get() + 0.000001);
        i_6261 = 0;
        j_6262 = 0;
        br_6278 = D_6241.gas_.get();
        mxX_6279 = (w_6243 - 1.01);
        mxY_6280 = (g_6242.h_.get() - 1.01);
        z0_6281 = D_6241.hz0_.get();
        emb_6282 = D_6241.emb_.get();
        core_6283 = D_6241.core_.get();
        E_6284 = self.g_G_6146.r().emb_.get();
        K_6285 = self.g_G_6146.r().core_.get();
        t0_6286 = P_6240.get(0);
        t1_6287 = P_6240.get(1);
        t2_6288 = P_6240.get(2);
        q0_6289 = (P_6240.get(3) - t0_6286);
        q1_6290 = (P_6240.get(4) - t1_6287);
        q2_6291 = (P_6240.get(5) - t2_6288);
        st_6292 = self.g_G_6146.r().st_.get();
        U_6293 = self.g_G_6146.r().U_.get();
        V_6294 = self.g_G_6146.r().V_.get();
        off_6295 = (6400 - i64f(m::floor(S_6239.g3_.get())));
        ff_6296 = (1.0 - (S_6239.g3_.get() % 1.0));
        fil_6297 = D_6241.fil_.get();
        y_6260 = 0;;
        'l1: while (y_6260 < 64) {
            qy_6298 = ((y_6260 as f64) / 63.0);
            b0_6299 = (t0_6286 + (q0_6289 * qy_6298));
            b1_6300 = (t1_6287 + (q1_6290 * qy_6298));
            b2_6301 = (t2_6288 + (q2_6291 * qy_6298));
            x_6259 = 0;;
            'l2: while (x_6259 < 128) {
                o_6274 = { let a_ = { let a_ = { let a_ = 0.0; f_6277 = a_; a_ }; s_6276 = a_; a_ }; h_6275 = a_; a_ };;
                n_6263 = 0;;
                'l3: while (n_6263 < 2) {
                    dd_6302 = (if (n_6263 != 0) { d2_6256 } else { d1_6255 });
                    kk_6303 = (if (n_6263 != 0) { k2_6254 } else { k1_6253 });
                    X_6264 = (((x_6259 as f64) + ox_6257) - (ux_6249.get(i_6261) * dd_6302));;
                    Y_6265 = (((y_6260 as f64) + oy_6258) - (uy_6250.get(i_6261) * dd_6302));;
                    X_2_9153 = (if (X_6264 < 0.0) { 0.0 } else { (if (X_6264 > mxX_6279) { mxX_6279 } else { X_6264 }) });;
                    Y_2_9155 = (if (Y_6265 < 0.0) { 0.0 } else { (if (Y_6265 > mxY_6280) { mxY_6280 } else { Y_6265 }) });;
                    xi_6266 = (i32f(X_2_9153) | i32i(0));;
                    yi_6267 = (i32f(Y_2_9155) | i32i(0));;
                    fx_6268 = (X_2_9153 - (xi_6266 as f64));;
                    fy_6269 = (Y_2_9155 - (yi_6267 as f64));;
                    ia_2_9138 = (i32f((((xi_6266 as f64) + ((yi_6267 as f64) * w_6243)) * 4.0)) | i32i(0));;
                    ib_2_9139 = (ia_2_9138 + w4_6245);;
                    d_6273 = (fx_6268 * fy_6269);;
                    c_6272 = (fy_6269 - d_6273);;
                    b_6271 = (fx_6268 - d_6273);;
                    a_6270 = ((1.0 - fx_6268) - c_6272);;
                    a_6270 = (a_6270 * kk_6303);;
                    b_6271 = (b_6271 * kk_6303);;
                    c_6272 = (c_6272 * kk_6303);;
                    d_6273 = (d_6273 * kk_6303);;
                    o_6274 = (o_6274 + ((((A4_6244.get(ia_2_9138) * a_6270) + (A4_6244.get((ia_2_9138 + 4)) * b_6271)) + (A4_6244.get(ib_2_9139) * c_6272)) + (A4_6244.get((ib_2_9139 + 4)) * d_6273)));;
                    h_6275 = (h_6275 + ((((A4_6244.get((ia_2_9138 + 1)) * a_6270) + (A4_6244.get((ia_2_9138 + 5)) * b_6271)) + (A4_6244.get((ib_2_9139 + 1)) * c_6272)) + (A4_6244.get((ib_2_9139 + 5)) * d_6273)));;
                    s_6276 = (s_6276 + ((((A4_6244.get((ia_2_9138 + 2)) * a_6270) + (A4_6244.get((ia_2_9138 + 6)) * b_6271)) + (A4_6244.get((ib_2_9139 + 2)) * c_6272)) + (A4_6244.get((ib_2_9139 + 6)) * d_6273)));;
                    f_6277 = (f_6277 + ((((A4_6244.get((ia_2_9138 + 3)) * a_6270) + (A4_6244.get((ia_2_9138 + 7)) * b_6271)) + (A4_6244.get((ib_2_9139 + 3)) * c_6272)) + (A4_6244.get((ib_2_9139 + 7)) * d_6273)));;
                    n_6263 = n_6263 + 1;
                }
                n_2_9149 = (i32i(i32i(i32i((i32i((V_6294.geti(i_6261) + off_6295)) & i32i(63))) << (8 & 31))) | i32i(U_6293.geti(i_6261)));;
                Fi_6304 = ((st_6292.get(n_2_9149) * ff_6296) + (st_6292.get((i32i(i32i(i32i((i32i(((V_6294.geti(i_6261) + off_6295) - 1)) & i32i(63))) << (8 & 31))) | i32i(U_6293.geti(i_6261)))) * (1.0 - ff_6296)));
                S_6239.fi_.r().set(i_6261, Fi_6304);;
                R_6305 = b0_6299;
                Gr_6306 = b1_6300;
                Bl_6307 = b2_6301;
                a_3_9165 = ((f_6277 * 0.95) * br_6278);;
                R_6305 = (R_6305 + ((P_6240.get(6) - R_6305) * a_3_9165));;
                Gr_6306 = (Gr_6306 + ((P_6240.get(7) - Gr_6306) * a_3_9165));;
                Bl_6307 = (Bl_6307 + ((P_6240.get(8) - Bl_6307) * a_3_9165));;
                a_4_9166 = ((h_6275 * ((0.72 + (0.5 * f_6277)) + (0.25 * Fi_6304))) * br_6278);;
                if (a_4_9166 > 0.96) {
                    a_4_9166 = 0.96;;
                }
                R_6305 = (R_6305 + ((P_6240.get(9) - R_6305) * a_4_9166));;
                Gr_6306 = (Gr_6306 + ((P_6240.get(10) - Gr_6306) * a_4_9166));;
                Bl_6307 = (Bl_6307 + ((P_6240.get(11) - Bl_6307) * a_4_9166));;
                a_5_9167 = ((s_6276 * ((0.75 + (0.4 * f_6277)) + (0.25 * Fi_6304))) * br_6278);;
                if (a_5_9167 > 0.96) {
                    a_5_9167 = 0.96;;
                }
                R_6305 = (R_6305 + ((P_6240.get(12) - R_6305) * a_5_9167));;
                Gr_6306 = (Gr_6306 + ((P_6240.get(13) - Gr_6306) * a_5_9167));;
                Bl_6307 = (Bl_6307 + ((P_6240.get(14) - Bl_6307) * a_5_9167));;
                a_6_9168 = ((o_6274 * (0.85 + (0.25 * Fi_6304))) * br_6278);;
                if (a_6_9168 > 0.95) {
                    a_6_9168 = 0.95;;
                }
                R_6305 = (R_6305 + ((P_6240.get(15) - R_6305) * a_6_9168));;
                Gr_6306 = (Gr_6306 + ((P_6240.get(16) - Gr_6306) * a_6_9168));;
                Bl_6307 = (Bl_6307 + ((P_6240.get(17) - Bl_6307) * a_6_9168));;
                a_7_9169 = (((f_6277 - 0.42) * fil_6297) * ((0.35 + h_6275) + s_6276));;
                if (a_7_9169 > 0.0) {
                    if (a_7_9169 > 0.5) {
                        a_7_9169 = 0.5;;
                    }
                    R_6305 = (R_6305 + ((P_6240.get(24) - R_6305) * a_7_9169));;
                    Gr_6306 = (Gr_6306 + ((P_6240.get(25) - Gr_6306) * a_7_9169));;
                    Bl_6307 = (Bl_6307 + ((P_6240.get(26) - Bl_6307) * a_7_9169));;
                }
                if (emb_6282 > 0.01) {
                    a_8_9170 = ((E_6284.get(i_6261) * emb_6282) * ((0.75 + (0.7 * f_6277)) + (0.3 * Fi_6304)));;
                    if (a_8_9170 > 0.96) {
                        a_8_9170 = 0.96;;
                    }
                    R_6305 = (R_6305 + ((P_6240.get(12) - R_6305) * a_8_9170));;
                    Gr_6306 = (Gr_6306 + ((P_6240.get(13) - Gr_6306) * a_8_9170));;
                    Bl_6307 = (Bl_6307 + ((P_6240.get(14) - Bl_6307) * a_8_9170));;
                    a_9_9171 = ((a_8_9170 - 0.55) * 1.3);;
                    if (a_9_9171 > 0.0) {
                        R_6305 = (R_6305 + ((P_6240.get(24) - R_6305) * a_9_9171));;
                        Gr_6306 = (Gr_6306 + ((P_6240.get(25) - Gr_6306) * a_9_9171));;
                        Bl_6307 = (Bl_6307 + ((P_6240.get(26) - Bl_6307) * a_9_9171));;
                    }
                }
                a_10_9172 = (K_6285.get(i_6261) * core_6283);;
                if (a_10_9172 > 0.015) {
                    if (a_10_9172 > 0.97) {
                        a_10_9172 = 0.97;;
                    }
                    R_6305 = (R_6305 + ((240.0 - R_6305) * a_10_9172));;
                    Gr_6306 = (Gr_6306 + ((252.0 - Gr_6306) * a_10_9172));;
                    Bl_6307 = (Bl_6307 + ((255.0 - Bl_6307) * a_10_9172));;
                }
                if (z0_6281 > 0.01) {
                    a_11_9173 = z0_6281;;
                    R_6305 = (R_6305 + ((P_6240.get(27) - R_6305) * a_11_9173));;
                    Gr_6306 = (Gr_6306 + ((P_6240.get(28) - Gr_6306) * a_11_9173));;
                    Bl_6307 = (Bl_6307 + ((P_6240.get(29) - Bl_6307) * a_11_9173));;
                }
                B_6248.set(j_6262, R_6305);;
                B_6248.set((j_6262 + 1), Gr_6306);;
                B_6248.set((j_6262 + 2), Bl_6307);;
                x_6259 = x_6259 + 1; i_6261 = i_6261 + 1; j_6262 = (j_6262 + 3);;
            }
            y_6260 = y_6260 + 1;
        }
    }

    fn f_dot_911_0(&self, S_6411: &R<S6>, x_6412: f64, y_6413: f64, r_6414: i64, g_6415: i64, b_6416: i64, a_6417: f64) {
        let mut a_6417 = a_6417;
        let mut i_6418: i64 = 0;
        let mut B_6419: Ta<f32> = <Ta<f32>>::u();
        let mut x_2_9204: i64 = 0;
        let mut y_2_9205: i64 = 0;
        x_2_9204 = i64f(m::floor(x_6412));;
        y_2_9205 = i64f(m::floor(y_6413));;
        if ((((x_2_9204 < 0) || (y_2_9205 < 0)) || (x_2_9204 >= 128)) || (y_2_9205 >= 64)) {
            return;
        }
        i_6418 = ((y_2_9205 * 128) + x_2_9204);
        a_6417 = (a_6417 * (1.0 - (0.55 * self.g_G_6146.r().calm_.r().get(i_6418))));;
        i_6418 = (i_6418 * 3);;
        B_6419 = S_6411.buf_.get();
        { let t0 = i_6418; let t1 = B_6419.get(t0); let t2 = (t1 + (((r_6414 as f64) - B_6419.get(i_6418)) * a_6417)); B_6419.set(t0, t2);  };
        { let t3 = (i_6418 + 1); let t4 = B_6419.get(t3); let t5 = (t4 + (((g_6415 as f64) - B_6419.get((i_6418 + 1))) * a_6417)); B_6419.set(t3, t5);  };
        { let t6 = (i_6418 + 2); let t7 = B_6419.get(t6); let t8 = (t7 + (((b_6416 as f64) - B_6419.get((i_6418 + 2))) * a_6417)); B_6419.set(t6, t8);  };
    }

    fn f_lightAt_910_0(&self, S_6393: &R<S6>, cx_6394: f64, cy_6395: f64, R_6396: i64, r_6397: i64, g_6398: i64, b_6399: i64, k_6400: f64) {
        let mut B_6401: Ta<f32> = <Ta<f32>>::u();
        let mut x_6402: i64 = 0;
        let mut y_6403: i64 = 0;
        let mut i_6404: i64 = 0;
        let mut a_6405: f64 = f64::NAN;
        let mut xa_6406: i64 = 0;
        let mut xb_6407: i64 = 0;
        let mut ya_6408: i64 = 0;
        let mut yb_6409: i64 = 0;
        let mut R2_6410: i64 = 0;
        if (k_6400 < 0.01) {
            return;
        }
        B_6401 = S_6393.buf_.get();
        xa_6406 = 0.max(i64f(m::floor((cx_6394 - (R_6396 as f64)))));
        xb_6407 = (128 - 1).min(i64f(m::ceil((cx_6394 + (R_6396 as f64)))));
        ya_6408 = 0.max(i64f(m::floor((cy_6395 - (R_6396 as f64)))));
        yb_6409 = (64 - 1).min(i64f(m::ceil((cy_6395 + (R_6396 as f64)))));
        R2_6410 = (R_6396 * R_6396);
        y_6403 = ya_6408;;
        'l1: while (y_6403 <= yb_6409) {
            x_6402 = xa_6406;;
            'l2: while (x_6402 <= xb_6407) {
                'c2: {
                    a_6405 = (1.0 - (((((x_6402 as f64) - cx_6394) * ((x_6402 as f64) - cx_6394)) + (((y_6403 as f64) - cy_6395) * ((y_6403 as f64) - cy_6395))) / (R2_6410 as f64)));;
                    if (a_6405 <= 0.0) {
                        break 'c2;
                    }
                    a_6405 = (a_6405 * (a_6405 * k_6400));;
                    i_6404 = (((y_6403 * 128) + x_6402) * 3);;
                    { let t0 = i_6404; let t1 = B_6401.get(t0); let t2 = (t1 + ((r_6397 as f64) * a_6405)); B_6401.set(t0, t2);  };
                    { let t3 = (i_6404 + 1); let t4 = B_6401.get(t3); let t5 = (t4 + ((g_6398 as f64) * a_6405)); B_6401.set(t3, t5);  };
                    { let t6 = (i_6404 + 2); let t7 = B_6401.get(t6); let t8 = (t7 + ((b_6399 as f64) * a_6405)); B_6401.set(t6, t8);  };
                }
                x_6402 = x_6402 + 1;
            }
            y_6403 = y_6403 + 1;
        }
    }

    fn f_smooth01_150_2(&self, p_1385: f64, a_1386: i64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2(((p_1385 - (a_1386 as f64)) / (b_1387 - (a_1386 as f64))), 0.0, 1.0);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_3(&self, p_1385: f64, a_1386: f64, b_1387: f64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2(((p_1385 - a_1386) / (b_1387 - a_1386)), 0.0, 1.0);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_smooth01_150_4(&self, p_1385: f64, a_1386: f64, b_1387: i64) -> f64 {
        let mut t_1388: f64 = f64::NAN;
        t_1388 = self.f_clamp_2(((p_1385 - a_1386) / ((b_1387 as f64) - a_1386)), 0.0, 1.0);
        return ((t_1388 * t_1388) * (3.0 - (2.0 * t_1388)));
    }

    fn f_lightAt_910_1(&self, S_6393: &R<S6>, cx_6394: f64, cy_6395: f64, R_6396: f64, r_6397: f64, g_6398: f64, b_6399: f64, k_6400: f64) {
        let mut B_6401: Ta<f32> = <Ta<f32>>::u();
        let mut x_6402: i64 = 0;
        let mut y_6403: i64 = 0;
        let mut i_6404: i64 = 0;
        let mut a_6405: f64 = f64::NAN;
        let mut xa_6406: i64 = 0;
        let mut xb_6407: i64 = 0;
        let mut ya_6408: i64 = 0;
        let mut yb_6409: i64 = 0;
        let mut R2_6410: f64 = f64::NAN;
        if (k_6400 < 0.01) {
            return;
        }
        B_6401 = S_6393.buf_.get();
        xa_6406 = 0.max(i64f(m::floor((cx_6394 - R_6396))));
        xb_6407 = (128 - 1).min(i64f(m::ceil((cx_6394 + R_6396))));
        ya_6408 = 0.max(i64f(m::floor((cy_6395 - R_6396))));
        yb_6409 = (64 - 1).min(i64f(m::ceil((cy_6395 + R_6396))));
        R2_6410 = (R_6396 * R_6396);
        y_6403 = ya_6408;;
        'l1: while (y_6403 <= yb_6409) {
            x_6402 = xa_6406;;
            'l2: while (x_6402 <= xb_6407) {
                'c2: {
                    a_6405 = (1.0 - (((((x_6402 as f64) - cx_6394) * ((x_6402 as f64) - cx_6394)) + (((y_6403 as f64) - cy_6395) * ((y_6403 as f64) - cy_6395))) / R2_6410));;
                    if (a_6405 <= 0.0) {
                        break 'c2;
                    }
                    a_6405 = (a_6405 * (a_6405 * k_6400));;
                    i_6404 = (((y_6403 * 128) + x_6402) * 3);;
                    { let t0 = i_6404; let t1 = B_6401.get(t0); let t2 = (t1 + (r_6397 * a_6405)); B_6401.set(t0, t2);  };
                    { let t3 = (i_6404 + 1); let t4 = B_6401.get(t3); let t5 = (t4 + (g_6398 * a_6405)); B_6401.set(t3, t5);  };
                    { let t6 = (i_6404 + 2); let t7 = B_6401.get(t6); let t8 = (t7 + (b_6399 * a_6405)); B_6401.set(t6, t8);  };
                }
                x_6402 = x_6402 + 1;
            }
            y_6403 = y_6403 + 1;
        }
    }

    fn f_starPt_921(&self, S_6564: &R<S6>, x_6565: f64, y_6566: f64, r_6567: i64, g_6568: i64, b_6569: i64, k_6570: f64, ray_6571: f64) {
        let mut j_6572: i64 = 0;
        let mut q_6573: f64 = f64::NAN;
        let mut a_6574: f64 = f64::NAN;
        if (k_6570 < 0.02) {
            return;
        }
        self.f_lightAt_910_1(&S_6564, x_6565, y_6566, (4.0 + (5.0 * k_6570)), ((r_6567 as f64) * 0.4), ((g_6568 as f64) * 0.4), ((b_6569 as f64) * 0.4), k_6570);
        self.f_dot_911_0(&S_6564, x_6565, y_6566, 255, 255, 255, m::min(1.0, (k_6570 * 1.4)));
        q_6573 = m::min(1.0, k_6570);
        self.f_dot_911_0(&S_6564, (x_6565 - 1.0), y_6566, 255, 255, 255, (q_6573 * 0.75));
        self.f_dot_911_0(&S_6564, (x_6565 + 1.0), y_6566, 255, 255, 255, (q_6573 * 0.75));
        self.f_dot_911_0(&S_6564, x_6565, (y_6566 - 1.0), 255, 255, 255, (q_6573 * 0.75));
        self.f_dot_911_0(&S_6564, x_6565, (y_6566 + 1.0), 255, 255, 255, (q_6573 * 0.75));
        j_6572 = 2;;
        'l1: while ((j_6572 as f64) <= ray_6571) {
            a_6574 = ((q_6573 * 0.6) * (1.0 - ((j_6572 as f64) / (ray_6571 + 1.0))));
            self.f_dot_911_0(&S_6564, (x_6565 - (j_6572 as f64)), y_6566, 255, 255, 255, a_6574);
            self.f_dot_911_0(&S_6564, (x_6565 + (j_6572 as f64)), y_6566, 255, 255, 255, a_6574);
            self.f_dot_911_0(&S_6564, x_6565, (y_6566 - (j_6572 as f64)), 255, 255, 255, a_6574);
            self.f_dot_911_0(&S_6564, x_6565, (y_6566 + (j_6572 as f64)), 255, 255, 255, a_6574);
            j_6572 = j_6572 + 1;
        }
    }

    fn f_lightAt_910_2(&self, S_6393: &R<S6>, cx_6394: i64, cy_6395: i64, R_6396: f64, r_6397: i64, g_6398: i64, b_6399: i64, k_6400: f64) {
        let mut B_6401: Ta<f32> = <Ta<f32>>::u();
        let mut x_6402: i64 = 0;
        let mut y_6403: i64 = 0;
        let mut i_6404: i64 = 0;
        let mut a_6405: f64 = f64::NAN;
        let mut xa_6406: i64 = 0;
        let mut xb_6407: i64 = 0;
        let mut ya_6408: i64 = 0;
        let mut yb_6409: i64 = 0;
        let mut R2_6410: f64 = f64::NAN;
        if (k_6400 < 0.01) {
            return;
        }
        B_6401 = S_6393.buf_.get();
        xa_6406 = 0.max(i64f(m::floor(((cx_6394 as f64) - R_6396))));
        xb_6407 = (128 - 1).min(i64f(m::ceil(((cx_6394 as f64) + R_6396))));
        ya_6408 = 0.max(i64f(m::floor(((cy_6395 as f64) - R_6396))));
        yb_6409 = (64 - 1).min(i64f(m::ceil(((cy_6395 as f64) + R_6396))));
        R2_6410 = (R_6396 * R_6396);
        y_6403 = ya_6408;;
        'l1: while (y_6403 <= yb_6409) {
            x_6402 = xa_6406;;
            'l2: while (x_6402 <= xb_6407) {
                'c2: {
                    a_6405 = (1.0 - (((((x_6402 - cx_6394) * (x_6402 - cx_6394)) + ((y_6403 - cy_6395) * (y_6403 - cy_6395))) as f64) / R2_6410));;
                    if (a_6405 <= 0.0) {
                        break 'c2;
                    }
                    a_6405 = (a_6405 * (a_6405 * k_6400));;
                    i_6404 = (((y_6403 * 128) + x_6402) * 3);;
                    { let t0 = i_6404; let t1 = B_6401.get(t0); let t2 = (t1 + ((r_6397 as f64) * a_6405)); B_6401.set(t0, t2);  };
                    { let t3 = (i_6404 + 1); let t4 = B_6401.get(t3); let t5 = (t4 + ((g_6398 as f64) * a_6405)); B_6401.set(t3, t5);  };
                    { let t6 = (i_6404 + 2); let t7 = B_6401.get(t6); let t8 = (t7 + ((b_6399 as f64) * a_6405)); B_6401.set(t6, t8);  };
                }
                x_6402 = x_6402 + 1;
            }
            y_6403 = y_6403 + 1;
        }
    }

    fn f_ringPass_916(&self, S_6506: &R<S6>, R_6507: f64, k_6508: f64, wide_6509: i64, c_6510: &Ta<f64>, echo_6511: bool) {
        let mut B_6512: Ta<f32> = <Ta<f32>>::u();
        let mut RR_6513: Ta<f32> = <Ta<f32>>::u();
        let mut tb_6514: Ta<f32> = <Ta<f32>>::u();
        let mut i_6515: i64 = 0;
        let mut j_6516: i64 = 0;
        let mut d_6517: f64 = f64::NAN;
        let mut a_6518: f64 = f64::NAN;
        let mut n_6519: f64 = f64::NAN;
        let mut F_6520: Ta<f32> = <Ta<f32>>::u();
        let mut i_3_9231: i64 = 0;
        let mut d_2_9232: f64 = f64::NAN;
        let mut d_3_9233: f64 = f64::NAN;
        let mut a_3_9236: f64 = f64::NAN;
        B_6512 = S_6506.buf_.get();
        RR_6513 = (if echo_6511 { self.g_G_6146.r().r_.get() } else { self.g_G_6146.r().rs_.get() });
        tb_6514 = S_6506.tb_.get();
        F_6520 = S_6506.fi_.get();
        if !echo_6511 {
            i_6515 = 0;;
            'l1: while (i_6515 < 192) {
                tb_6514.set(i_6515, ((2.4 * m::sin(((((i_6515 - 63) as f64) * 0.07) + (R_6507 * 0.02)))) + (1.3 * m::sin(((((i_6515 - 63) as f64) * 0.19) + 2.0)))));;
                i_6515 = i_6515 + 1;
            }
        }
        i_3_9231 = 0;; j_6516 = 0;;
        'l2: while (i_3_9231 < 8192) {
            'c2: {
                d_6517 = RR_6513.get(i_3_9231);;
                if ((d_6517 > (R_6507 + 9.0)) || (d_6517 < ((R_6507 - (wide_6509 as f64)) - 7.0))) {
                    break 'c2;
                }
                if echo_6511 {
                    d_2_9232 = (R_6507 - d_6517);;
                    a_6518 = (((k_6508 * m::exp((((-d_2_9232) * d_2_9232) * 0.09))) * (0.12 + (0.88 * F_6520.get(i_3_9231)))) * (1.0 - (0.4 * self.g_G_6146.r().calm_.r().get(i_3_9231))));;
                    if (a_6518 < 0.01) {
                        break 'c2;
                    }
                    { let t0 = j_6516; let t1 = B_6512.get(t0); let t2 = (t1 + ((c_6510.get(0) - B_6512.get(j_6516)) * a_6518)); B_6512.set(t0, t2);  };
                    { let t3 = (j_6516 + 1); let t4 = B_6512.get(t3); let t5 = (t4 + ((c_6510.get(1) - B_6512.get((j_6516 + 1))) * a_6518)); B_6512.set(t3, t5);  };
                    { let t6 = (j_6516 + 2); let t7 = B_6512.get(t6); let t8 = (t7 + ((c_6510.get(2) - B_6512.get((j_6516 + 2))) * a_6518)); B_6512.set(t6, t8);  };
                    break 'c2;
                } else {
                    d_3_9233 = (((R_6507 - d_6517) + tb_6514.get((((i32i(i_3_9231) & i32i(127)) - (i32i(i_3_9231) >> (7 & 31))) + 63))) + (2.0 * F_6520.get(i_3_9231)));;
                }
                if ((d_3_9233 < -3.0) || (d_3_9233 > (wide_6509 as f64))) {
                    break 'c2;
                }
                n_6519 = (if (d_3_9233 < 0.0) { (1.0 + (d_3_9233 / 3.0)) } else { (if (d_3_9233 > 16.0) { 0.0 } else { m::exp(((-d_3_9233) * 0.24)) }) });;
                a_3_9236 = m::max((n_6519 * (0.45 + (0.55 * F_6520.get(i_3_9231)))), (if (d_3_9233 < 0.0) { 0.0 } else { ((((if (d_3_9233 < 6.0) { self.f_smooth01_150_1(d_3_9233, 0, 6) } else { 1.0 }) * 0.74) * (1.0 - (d_3_9233 / (wide_6509 as f64)))) * (0.45 + (0.8 * F_6520.get(i_3_9231)))) }));;
                a_3_9236 = (a_3_9236 * k_6508);;
                a_3_9236 = (a_3_9236 * (1.0 - (0.4 * self.g_G_6146.r().calm_.r().get(i_3_9231))));;
                if (a_3_9236 <= 0.0) {
                    break 'c2;
                }
                if (a_3_9236 > 0.92) {
                    a_3_9236 = 0.92;;
                }
                { let t9 = j_6516; let t10 = B_6512.get(t9); let t11 = (t10 + (((c_6510.get(0) + ((c_6510.get(3) - c_6510.get(0)) * n_6519)) - B_6512.get(j_6516)) * a_3_9236)); B_6512.set(t9, t11);  };
                { let t12 = (j_6516 + 1); let t13 = B_6512.get(t12); let t14 = (t13 + (((c_6510.get(1) + ((c_6510.get(4) - c_6510.get(1)) * n_6519)) - B_6512.get((j_6516 + 1))) * a_3_9236)); B_6512.set(t12, t14);  };
                { let t15 = (j_6516 + 2); let t16 = B_6512.get(t15); let t17 = (t16 + (((c_6510.get(2) + ((c_6510.get(5) - c_6510.get(2)) * n_6519)) - B_6512.get((j_6516 + 2))) * a_3_9236)); B_6512.set(t15, t17);  };
            }
            i_3_9231 = i_3_9231 + 1; j_6516 = (j_6516 + 3);;
        }
    }

    fn f_curtainPass_914(&self, S_6457: &R<S6>, P_6458: &Ta<f32>, k_6459: f64, front_6460: bool) {
        let mut B_6461: Ta<f32> = <Ta<f32>>::u();
        let mut T_6462: Ta<f32> = <Ta<f32>>::u();
        let mut x_6463: i64 = 0;
        let mut y_6464: i64 = 0;
        let mut i_6465: i64 = 0;
        let mut sc_6466: f64 = f64::NAN;
        let mut d_6467: f64 = f64::NAN;
        let mut o_6468: i64 = 0;
        let mut f_6469: f64 = f64::NAN;
        let mut a_6470: f64 = f64::NAN;
        let mut n_6471: f64 = f64::NAN;
        let mut cx_6472: f64 = f64::NAN;
        let mut r_6473: f64 = f64::NAN;
        let mut g_6474: f64 = f64::NAN;
        let mut b_6475: f64 = f64::NAN;
        let mut r0_6476: f64 = f64::NAN;
        let mut g0_6477: f64 = f64::NAN;
        let mut b0_6478: f64 = f64::NAN;
        let mut y1_6479: i64 = 0;
        let mut y2_6480: i64 = 0;
        let mut bend_6481: i64 = 0;
        let mut u_6482: i64 = 0;
        let mut x_2_9214: i64 = 0;
        let mut a_3_9216: f64 = f64::NAN;
        let mut a_4_9217: f64 = f64::NAN;
        B_6461 = S_6457.buf_.get();
        T_6462 = self.g_G_6146.r().cur_.get();
        i_6465 = 0;
        sc_6466 = (if front_6460 { 1.0 } else { 0.6 });
        d_6467 = (6400.0 - (S_6457.cd_.get() * sc_6466));
        o_6468 = i64f(m::floor(d_6467));
        f_6469 = (d_6467 - (o_6468 as f64));
        cx_6472 = (S_6457.cx_.get() * (if front_6460 { 1.1 } else { 0.4 }));
        r_6473 = P_6458.get(24);
        g_6474 = P_6458.get(25);
        b_6475 = P_6458.get(26);
        r0_6476 = P_6458.get(15);
        g0_6477 = P_6458.get(16);
        b0_6478 = P_6458.get(17);
        if !S_6457.cv_.get().some() {
            S_6457.cv_.set(Ta::<f32>::new(((128 + 8) as f64)));;
        }
        x_6463 = 0;;
        'l1: while (x_6463 < (128 + 8)) {
            a_6470 = (0.5 + (0.5 * m::sin(((((((x_6463 as f64) + cx_6472) * (if front_6460 { 0.21 } else { 0.13 })) + (if front_6460 { 1.2 } else { 3.0 })) + (0.9 * m::sin(((((x_6463 as f64) + cx_6472) * 0.057) + (S_6457.cs_.get() * 0.23))))) + (0.25 * m::sin((S_6457.cs_.get() * 0.6)))))));;
            S_6457.cv_.r().set(x_6463, (m::pow(a_6470, (if front_6460 { 3.0 } else { 1.6 })) * k_6459));;
            x_6463 = x_6463 + 1;
        }
        y_6464 = 0;;
        'l2: while (y_6464 < 64) {
            y1_6479 = i32i(i32i((i32i((y_6464 + o_6468)) & i32i(63))) << (8 & 31));
            y2_6480 = i32i(i32i((i32i(((y_6464 + o_6468) + 1)) & i32i(63))) << (8 & 31));
            bend_6481 = i64f(m::round((3.0 * m::sin(((((y_6464 as f64) * 0.055) + (S_6457.cs_.get() * 0.4)) + ((if front_6460 { 0 } else { 2 }) as f64))))));
            x_2_9214 = 0;;
            'l3: while (x_2_9214 < 128) {
                'c3: {
                    n_6471 = S_6457.cv_.r().get(((x_2_9214 + bend_6481) + 4));;
                    if (n_6471 < 0.02) {
                        break 'c3;
                    }
                    u_6482 = (i32i(((x_2_9214 * 2) + (if front_6460 { 0 } else { 90 }))) & i32i(255));
                    n_6471 = (n_6471 * (0.3 + (0.95 * ((T_6462.get((y1_6479 + u_6482)) * (1.0 - f_6469)) + (T_6462.get((y2_6480 + u_6482)) * f_6469)))));;
                    a_3_9216 = (n_6471 * (if front_6460 { 0.75 } else { 0.85 }));;
                    if (a_3_9216 > 0.8) {
                        a_3_9216 = 0.8;;
                    }
                    { let t0 = i_6465; let t1 = B_6461.get(t0); let t2 = (t1 + ((r0_6476 - B_6461.get(i_6465)) * a_3_9216)); B_6461.set(t0, t2);  };
                    { let t3 = (i_6465 + 1); let t4 = B_6461.get(t3); let t5 = (t4 + ((g0_6477 - B_6461.get((i_6465 + 1))) * a_3_9216)); B_6461.set(t3, t5);  };
                    { let t6 = (i_6465 + 2); let t7 = B_6461.get(t6); let t8 = (t7 + ((b0_6478 - B_6461.get((i_6465 + 2))) * a_3_9216)); B_6461.set(t6, t8);  };
                    a_4_9217 = ((n_6471 - 0.5) * 1.1);;
                    if (a_4_9217 > 0.0) {
                        { let t9 = i_6465; let t10 = B_6461.get(t9); let t11 = (t10 + ((r_6473 - B_6461.get(i_6465)) * a_4_9217)); B_6461.set(t9, t11);  };
                        { let t12 = (i_6465 + 1); let t13 = B_6461.get(t12); let t14 = (t13 + ((g_6474 - B_6461.get((i_6465 + 1))) * a_4_9217)); B_6461.set(t12, t14);  };
                        { let t15 = (i_6465 + 2); let t16 = B_6461.get(t15); let t17 = (t16 + ((b_6475 - B_6461.get((i_6465 + 2))) * a_4_9217)); B_6461.set(t15, t17);  };
                    }
                }
                x_2_9214 = x_2_9214 + 1; i_6465 = (i_6465 + 3);;
            }
            y_6464 = y_6464 + 1;
        }
    }

    fn f_cluster_922(&self, S_6575: &R<S6>, k_6576: f64, t_6577: f64) {
        let mut i_6578: i64 = 0;
        let mut q_6579: [f64; 4] = <[f64; 4]>::u();
        let mut a_6580: f64 = f64::NAN;
        i_6578 = 0;
        'l1: while (i_6578 < self.g_CL_6175.len()) {
            q_6579 = self.g_CL_6175.get(i_6578);
            a_6580 = ((k_6576 * q_6579[2]) * (0.84 + (0.16 * m::sin(((t_6577 * (0.9 + ((i_6578 as f64) * 0.23))) + ((i_6578 * 2) as f64))))));
            if (i_6578 < 4) {
                self.f_starPt_921(&S_6575, (81.0 + q_6579[0]), (16.0 + q_6579[1]), 150, 215, 255, a_6580, q_6579[3]);
            } else {
                self.f_dot_911_0(&S_6575, (81.0 + q_6579[0]), (16.0 + q_6579[1]), 255, 255, 255, (a_6580 * 1.5));
            }
            i_6578 = i_6578 + 1;
        }
    }

    fn f_passing_928(&self, S_6632: &R<S6>, L_6633: &Arr<R<S21>>, on_6634: bool, first_6635: bool, dt_6636: f64, cy_6637: f64) {
        let mut i_6638: i64 = 0;
        let mut x_6639: f64 = f64::NAN;
        L_6633.set_len(0.0);
        {  let t0 = S_6632.cw_.get(); let t1 = (t0 + self.f_clamp_2(((if on_6634 { (if (S_6632.since_.get() < 9.0) { 20.0 } else { 5.2 }) } else { 46.0 }) - S_6632.cw_.get()), ((-dt_6636) * 12.0), (dt_6636 * 12.0))); S_6632.cw_.set(t1);  };
        i_6638 = 0;
        'l1: while (i_6638 < 2) {
            x_6639 = S_6632.px_.r().get(i_6638);
            if (first_6635 && on_6634) {
                x_6639 = ((if (i_6638 != 0) { 160 } else { 34 }) as f64);;
            }
            if (on_6634 && (x_6639 < -70.0)) {
                x_6639 = (if (i_6638 != 0) { (if (S_6632.px_.r().get(0) > 40.0) { (S_6632.px_.r().get(0) + 140.0) } else { 320.0 }) } else { m::max(188.0, (if ((S_6632.px_.r().get(1) + 140.0) > 320.0) { 188.0 } else { (S_6632.px_.r().get(1) + 140.0) })) });;
            }
            if (x_6639 > -70.0) {
                x_6639 = (x_6639 - (S_6632.cw_.get() * dt_6636));;
                if ((x_6639 < 186.0) && (x_6639 > -62.0)) {
                    let _ = L_6633.push(R::new(S21 { _0_: Cell::new(self.g_PCL_6183.at(i_6638)._0_.get()), _1_: Cell::new(x_6639), _2_: Cell::new((self.g_PCL_6183.at(i_6638)._1_.get() + cy_6637)), _3_: Cell::new(1.0) }));
                }
            }
            S_6632.px_.r().set(i_6638, x_6639);;
            i_6638 = i_6638 + 1;
        }
    }

    fn f_shadeClouds_927(&self, S_6620: &R<S6>, L_6621: &Arr<R<S21>>) {
        let mut s_6622: Ta<f32> = <Ta<f32>>::u();
        let mut i_6623: i64 = 0;
        let mut n_6624: i64 = 0;
        let mut q_6625: R<S21> = <R<S21>>::u();
        let mut m_6626: R<S13> = <R<S13>>::u();
        let mut X0_6627: i64 = 0;
        let mut Y0_6628: i64 = 0;
        let mut x_6629: i64 = 0;
        let mut y_6630: i64 = 0;
        let mut a_6631: f64 = f64::NAN;
        s_6622 = S_6620.sh_.get();
        let _ = s_6622.fill(0.0, f64::NAN, f64::NAN);
        S_6620.shOn_.set(0.0);;
        n_6624 = 0;;
        'l1: while (n_6624 < L_6621.len()) {
            q_6625 = L_6621.get(n_6624);
            m_6626 = self.g_G_6146.r().dg(q_6625._0_.get());
            X0_6627 = i64f(m::round(((q_6625._1_.get() - m_6626.ox_.get()) + ((q_6625._1_.get() - 81.0) * 0.12))));
            Y0_6628 = i64f(m::round(((q_6625._2_.get() - m_6626.oy_.get()) + 17.0)));
            y_6630 = 0.max(Y0_6628);;
            'l2: while ((y_6630 as f64) < m::min(64.0, ((Y0_6628 as f64) + m_6626.h_.get()))) {
                x_6629 = 0.max(X0_6627);;
                'l3: while ((x_6629 as f64) < m::min(128.0, ((X0_6627 as f64) + m_6626.w_.get()))) {
                    a_6631 = ((m_6626.d[4].r().getf((((((y_6630 - Y0_6628) as f64) * m_6626.w_.get()) + (x_6629 as f64)) - (X0_6627 as f64))) * q_6625._3_.get()) * 0.72);;
                    i_6623 = ((y_6630 * 128) + x_6629);;
                    if (a_6631 > s_6622.get(i_6623)) {
                        s_6622.set(i_6623, a_6631);;
                    }
                    x_6629 = x_6629 + 1;
                }
                y_6630 = y_6630 + 1;
            }
            n_6624 = n_6624 + 1;
        }
    }

    fn f_mixc_930(&self, o_6648: i64, P_6649: &Ta<f32>, i_6650: i64, j_6651: i64, k_6652: f64) -> f64 {
        return (P_6649.get((i_6650 + o_6648)) + ((P_6649.get((j_6651 + o_6648)) - P_6649.get((i_6650 + o_6648))) * k_6652));
    }

    fn f_dustPass_908(&self, S_6308: &R<S6>, m_6309: &R<S13>, dx_6310: f64, dy_6311: f64, cs_6312: &Ta<f64>, kD_6313: f64, kE_6314: f64, hz_6315: f64, P_6316: &Ta<f32>, al_6317: f64) {
        let mut w_6318: i64 = 0;
        let mut h_6319: i64 = 0;
        let mut A_6320: Ta<f32> = <Ta<f32>>::u();
        let mut L0_6321: Ta<f32> = <Ta<f32>>::u();
        let mut L1_6322: Ta<f32> = <Ta<f32>>::u();
        let mut M_6323: Ta<f32> = <Ta<f32>>::u();
        let mut B_6324: Ta<f32> = <Ta<f32>>::u();
        let mut Fi_6325: Ta<f32> = <Ta<f32>>::u();
        let mut SH_6326: Ta<f32> = <Ta<f32>>::u();
        let mut fx_6327: f64 = f64::NAN;
        let mut fy_6328: f64 = f64::NAN;
        let mut X0_6329: i64 = 0;
        let mut Y0_6330: i64 = 0;
        let mut x_6331: i64 = 0;
        let mut y_6332: i64 = 0;
        let mut i_6333: i64 = 0;
        let mut p_6334: i64 = 0;
        let mut a_6335: f64 = f64::NAN;
        let mut l_6336: f64 = f64::NAN;
        let mut t_6337: f64 = f64::NAN;
        let mut d11_6338: f64 = f64::NAN;
        let mut d10_6339: f64 = f64::NAN;
        let mut d01_6340: f64 = f64::NAN;
        let mut d00_6341: f64 = f64::NAN;
        let mut ya_6342: i64 = 0;
        let mut yb_6343: i64 = 0;
        let mut xa_6344: i64 = 0;
        let mut xb_6345: i64 = 0;
        let mut c0_6346: f64 = f64::NAN;
        let mut c1_6347: f64 = f64::NAN;
        let mut c2_6348: f64 = f64::NAN;
        let mut e0_6349: f64 = f64::NAN;
        let mut e1_6350: f64 = f64::NAN;
        let mut e2_6351: f64 = f64::NAN;
        let mut h0_6352: f64 = f64::NAN;
        let mut h1_6353: f64 = f64::NAN;
        let mut h2_6354: f64 = f64::NAN;
        let mut sp_6355: Ta<i16> = <Ta<i16>>::u();
        let mut r0_6356: i64 = 0;
        let mut xe_6357: i64 = 0;
        let mut sh_6358: f64 = f64::NAN;
        let mut f_6359: f64 = f64::NAN;
        let mut mm_6360: f64 = f64::NAN;
        let mut R_6361: f64 = f64::NAN;
        let mut Gr_6362: f64 = f64::NAN;
        let mut Bl_6363: f64 = f64::NAN;
        let mut l_2_9187: f64 = f64::NAN;
        let mut t_2_9189: f64 = f64::NAN;
        let mut t_3_9190: f64 = f64::NAN;
        let mut t_4_9191: f64 = f64::NAN;
        w_6318 = (i32f(m_6309.w_.get()) | i32i(0));
        h_6319 = (i32f(m_6309.h_.get()) | i32i(0));
        A_6320 = m_6309.d[4].get();
        L0_6321 = m_6309.d[5].get();
        L1_6322 = { let t0 = m_6309.d[6].get(); if t0.some() { t0 } else { m_6309.d[5].get() } };
        M_6323 = m_6309.d[7].get();
        B_6324 = S_6308.buf_.get();
        Fi_6325 = S_6308.fi_.get();
        SH_6326 = S_6308.sh_.get();
        fx_6327 = (dx_6310 - (i64f(m::floor(dx_6310)) as f64));
        fy_6328 = (dy_6311 - (i64f(m::floor(dy_6311)) as f64));
        X0_6329 = (i32i(i64f(m::floor(dx_6310))) | i32i(0));
        Y0_6330 = (i32i(i64f(m::floor(dy_6311))) | i32i(0));
        d11_6338 = (fx_6327 * fy_6328);
        d10_6339 = (fy_6328 - d11_6338);
        d01_6340 = (fx_6327 - d11_6338);
        d00_6341 = ((1.0 - fx_6327) - d10_6339);
        ya_6342 = 0.max((Y0_6330 + 1));
        yb_6343 = 64.min((Y0_6330 + h_6319));
        xa_6344 = 0.max((X0_6329 + 1));
        xb_6345 = 128.min((X0_6329 + w_6318));
        c0_6346 = cs_6312.get(0);
        c1_6347 = cs_6312.get(1);
        c2_6348 = cs_6312.get(2);
        e0_6349 = (cs_6312.get(3) - c0_6346);
        e1_6350 = (cs_6312.get(4) - c1_6347);
        e2_6351 = (cs_6312.get(5) - c2_6348);
        h0_6352 = P_6316.get(27);
        h1_6353 = P_6316.get(28);
        h2_6354 = P_6316.get(29);
        sp_6355 = m_6309.sps_.r().d[6].get();
        y_6332 = ya_6342;;
        'l1: while (y_6332 < yb_6343) {
            r0_6356 = (y_6332 - Y0_6330);; x_6331 = xa_6344.max((X0_6329 + (sp_6355.geti((r0_6356 * 2))).min(sp_6355.geti(((r0_6356 * 2) - 2)))));; xe_6357 = xb_6345.min(((X0_6329 + 2) + (sp_6355.geti(((r0_6356 * 2) + 1))).max(sp_6355.geti(((r0_6356 * 2) - 1)))));;
            'l2: while (x_6331 < xe_6357) {
                'c2: {
                    p_6334 = (((r0_6356 * w_6318) + x_6331) - X0_6329);;
                    a_6335 = ((((A_6320.get(p_6334) * d00_6341) + (A_6320.get((p_6334 - 1)) * d01_6340)) + (A_6320.get((p_6334 - w_6318)) * d10_6339)) + (A_6320.get(((p_6334 - w_6318) - 1)) * d11_6338));;
                    if (a_6335 < 0.012) {
                        break 'c2;
                    }
                    a_6335 = (a_6335 * al_6317);;
                    i_6333 = ((y_6332 * 128) + x_6331);;
                    sh_6358 = (1.0 - SH_6326.get(i_6333));
                    f_6359 = Fi_6325.get(i_6333);
                    mm_6360 = ((((M_6323.get(p_6334) * d00_6341) + (M_6323.get((p_6334 - 1)) * d01_6340)) + (M_6323.get((p_6334 - w_6318)) * d10_6339)) + (M_6323.get(((p_6334 - w_6318) - 1)) * d11_6338));
                    l_6336 = ((((((L0_6321.get(p_6334) * d00_6341) + (L0_6321.get((p_6334 - 1)) * d01_6340)) + (L0_6321.get((p_6334 - w_6318)) * d10_6339)) + (L0_6321.get(((p_6334 - w_6318) - 1)) * d11_6338)) * kD_6313) * (0.72 + (0.6 * f_6359)));;
                    t_6337 = (if (kE_6314 > 0.01) { ((((((L1_6322.get(p_6334) * d00_6341) + (L1_6322.get((p_6334 - 1)) * d01_6340)) + (L1_6322.get((p_6334 - w_6318)) * d10_6339)) + (L1_6322.get(((p_6334 - w_6318) - 1)) * d11_6338)) * kE_6314) * (0.85 + (0.3 * f_6359))) } else { 0.0 });;
                    l_2_9187 = ((if (l_6336 > t_6337) { (l_6336 + (t_6337 * 0.3)) } else { (t_6337 + (l_6336 * 0.3)) }) * sh_6358);;
                    mm_6360 = (mm_6360 * (0.8 + (0.4 * f_6359)));;
                    R_6361 = (c0_6346 + (e0_6349 * mm_6360));
                    Gr_6362 = (c1_6347 + (e1_6350 * mm_6360));
                    Bl_6363 = (c2_6348 + (e2_6351 * mm_6360));
                    t_2_9189 = ((l_2_9187 - 0.1) * 1.5);;
                    if (t_2_9189 < 0.0) {
                        t_2_9189 = 0.0;;
                    }
                    if (t_2_9189 > 1.0) {
                        t_2_9189 = 1.0;;
                    }
                    t_2_9189 = (t_2_9189 * 0.85);;
                    R_6361 = (R_6361 + ((cs_6312.get(6) - R_6361) * t_2_9189));;
                    Gr_6362 = (Gr_6362 + ((cs_6312.get(7) - Gr_6362) * t_2_9189));;
                    Bl_6363 = (Bl_6363 + ((cs_6312.get(8) - Bl_6363) * t_2_9189));;
                    t_3_9190 = ((l_2_9187 - 0.46) * 1.9);;
                    if (t_3_9190 > 0.0) {
                        if (t_3_9190 > 1.0) {
                            t_3_9190 = 1.0;;
                        }
                        R_6361 = (R_6361 + ((cs_6312.get(9) - R_6361) * t_3_9190));;
                        Gr_6362 = (Gr_6362 + ((cs_6312.get(10) - Gr_6362) * t_3_9190));;
                        Bl_6363 = (Bl_6363 + ((cs_6312.get(11) - Bl_6363) * t_3_9190));;
                    }
                    if (hz_6315 > 0.01) {
                        t_4_9191 = (hz_6315 * (0.8 + (0.4 * f_6359)));;
                        if (t_4_9191 > 1.0) {
                            t_4_9191 = 1.0;;
                        }
                        R_6361 = (R_6361 + ((h0_6352 - R_6361) * t_4_9191));;
                        Gr_6362 = (Gr_6362 + ((h1_6353 - Gr_6362) * t_4_9191));;
                        Bl_6363 = (Bl_6363 + ((h2_6354 - Bl_6363) * t_4_9191));;
                    }
                    i_6333 = (i_6333 * 3);;
                    { let t1 = i_6333; let t2 = B_6324.get(t1); let t3 = (t2 + ((R_6361 - B_6324.get(i_6333)) * a_6335)); B_6324.set(t1, t3);  };
                    { let t4 = (i_6333 + 1); let t5 = B_6324.get(t4); let t6 = (t5 + ((Gr_6362 - B_6324.get((i_6333 + 1))) * a_6335)); B_6324.set(t4, t6);  };
                    { let t7 = (i_6333 + 2); let t8 = B_6324.get(t7); let t9 = (t8 + ((Bl_6363 - B_6324.get((i_6333 + 2))) * a_6335)); B_6324.set(t7, t9);  };
                }
                x_6331 = x_6331 + 1;
            }
            y_6332 = y_6332 + 1;
        }
    }

    fn f_lightAt_910_3(&self, S_6393: &R<S6>, cx_6394: i64, cy_6395: i64, R_6396: i64, r_6397: i64, g_6398: i64, b_6399: i64, k_6400: f64) {
        let mut B_6401: Ta<f32> = <Ta<f32>>::u();
        let mut x_6402: i64 = 0;
        let mut y_6403: i64 = 0;
        let mut i_6404: i64 = 0;
        let mut a_6405: f64 = f64::NAN;
        let mut xa_6406: i64 = 0;
        let mut xb_6407: i64 = 0;
        let mut ya_6408: i64 = 0;
        let mut yb_6409: i64 = 0;
        let mut R2_6410: i64 = 0;
        if (k_6400 < 0.01) {
            return;
        }
        B_6401 = S_6393.buf_.get();
        xa_6406 = 0.max((cx_6394 - R_6396));
        xb_6407 = (128 - 1).min((cx_6394 + R_6396));
        ya_6408 = 0.max((cy_6395 - R_6396));
        yb_6409 = (64 - 1).min((cy_6395 + R_6396));
        R2_6410 = (R_6396 * R_6396);
        y_6403 = ya_6408;;
        'l1: while (y_6403 <= yb_6409) {
            x_6402 = xa_6406;;
            'l2: while (x_6402 <= xb_6407) {
                'c2: {
                    a_6405 = (1.0 - (((((x_6402 - cx_6394) * (x_6402 - cx_6394)) + ((y_6403 - cy_6395) * (y_6403 - cy_6395))) as f64) / (R2_6410 as f64)));;
                    if (a_6405 <= 0.0) {
                        break 'c2;
                    }
                    a_6405 = (a_6405 * (a_6405 * k_6400));;
                    i_6404 = (((y_6403 * 128) + x_6402) * 3);;
                    { let t0 = i_6404; let t1 = B_6401.get(t0); let t2 = (t1 + ((r_6397 as f64) * a_6405)); B_6401.set(t0, t2);  };
                    { let t3 = (i_6404 + 1); let t4 = B_6401.get(t3); let t5 = (t4 + ((g_6398 as f64) * a_6405)); B_6401.set(t3, t5);  };
                    { let t6 = (i_6404 + 2); let t7 = B_6401.get(t6); let t8 = (t7 + ((b_6399 as f64) * a_6405)); B_6401.set(t6, t8);  };
                }
                x_6402 = x_6402 + 1;
            }
            y_6403 = y_6403 + 1;
        }
    }

    fn f_dot_911_1(&self, S_6411: &R<S6>, x_6412: i64, y_6413: i64, r_6414: i64, g_6415: i64, b_6416: i64, a_6417: f64) {
        let mut a_6417 = a_6417;
        let mut i_6418: i64 = 0;
        let mut B_6419: Ta<f32> = <Ta<f32>>::u();
        let mut x_2_9204: i64 = 0;
        let mut y_2_9205: i64 = 0;
        x_2_9204 = x_6412;;
        y_2_9205 = y_6413;;
        if ((((x_2_9204 < 0) || (y_2_9205 < 0)) || (x_2_9204 >= 128)) || (y_2_9205 >= 64)) {
            return;
        }
        i_6418 = ((y_2_9205 * 128) + x_2_9204);
        a_6417 = (a_6417 * (1.0 - (0.55 * self.g_G_6146.r().calm_.r().get(i_6418))));;
        i_6418 = (i_6418 * 3);;
        B_6419 = S_6411.buf_.get();
        { let t0 = i_6418; let t1 = B_6419.get(t0); let t2 = (t1 + (((r_6414 as f64) - B_6419.get(i_6418)) * a_6417)); B_6419.set(t0, t2);  };
        { let t3 = (i_6418 + 1); let t4 = B_6419.get(t3); let t5 = (t4 + (((g_6415 as f64) - B_6419.get((i_6418 + 1))) * a_6417)); B_6419.set(t3, t5);  };
        { let t6 = (i_6418 + 2); let t7 = B_6419.get(t6); let t8 = (t7 + (((b_6416 as f64) - B_6419.get((i_6418 + 2))) * a_6417)); B_6419.set(t6, t8);  };
    }

    fn f_ember_929(&self, S_6640: &R<S6>, D_6641: &R<S11>, tK_6642: f64, k_6643: f64) {
        let mut a_6644: f64 = f64::NAN;
        let mut i_6645: i64 = 0;
        let mut j_6646: i64 = 0;
        let mut q_6647: f64 = f64::NAN;
        if (D_6641.emb_.get() < 0.02) {
            return;
        }
        a_6644 = ((D_6641.emb_.get() * tK_6642) * k_6643);
        if (k_6643 == 1.0) {
            self.f_lightAt_910_3(&S_6640, 44, 43, 9, 70, 50, 30, a_6644);
        }
        j_6646 = (-4);;
        'l1: while (j_6646 <= 4) {
            i_6645 = (-4);;
            'l2: while (i_6645 <= 4) {
                q_6647 = (3.8 - m::sqrt((((i_6645 * i_6645) + (j_6646 * j_6646)) as f64)));;
                if (q_6647 > 0.0) {
                    self.f_dot_911_1(&S_6640, (44 + i_6645), (43 + j_6646), 255, (246 - (5 * 0.max(j_6646))), (200 - (12 * 0.max(j_6646))), ((m::min(1.0, q_6647) * m::min(1.0, (a_6644 * 1.3))) * D_6641.disc_.get()));
                }
                i_6645 = i_6645 + 1;
            }
            j_6646 = j_6646 + 1;
        }
    }

    fn f_mapAdd_909(&self, S_6364: &R<S6>, m_6365: &R<S13>, M_6366: &Ta<f32>, dx_6367: f64, dy_6368: f64, r_6369: f64, g_6370: f64, b_6371: f64, k_6372: f64, fi_6373: f64, add_6374: bool) {
        let mut w_6375: i64 = 0;
        let mut h_6376: i64 = 0;
        let mut B_6377: Ta<f32> = <Ta<f32>>::u();
        let mut F_6378: Ta<f32> = <Ta<f32>>::u();
        let mut X0_6379: i64 = 0;
        let mut Y0_6380: i64 = 0;
        let mut fx_6381: f64 = f64::NAN;
        let mut x_6382: i64 = 0;
        let mut y_6383: i64 = 0;
        let mut p_6384: i64 = 0;
        let mut a_6385: f64 = f64::NAN;
        let mut i_6386: i64 = 0;
        let mut xa_6387: i64 = 0;
        let mut xb_6388: i64 = 0;
        let mut ya_6389: i64 = 0;
        let mut yb_6390: i64 = 0;
        let mut sp_6391: Ta<i16> = <Ta<i16>>::u();
        let mut xe_6392: i64 = 0;
        if (k_6372 < 0.012) {
            return;
        }
        w_6375 = (i32f(m_6365.w_.get()) | i32i(0));
        h_6376 = (i32f(m_6365.h_.get()) | i32i(0));
        B_6377 = S_6364.buf_.get();
        F_6378 = S_6364.fi_.get();
        X0_6379 = (i32i(i64f(m::floor(dx_6367))) | i32i(0));
        Y0_6380 = (i32i(i64f(m::floor(dy_6368))) | i32i(0));
        fx_6381 = (dx_6367 - (X0_6379 as f64));
        xa_6387 = 0.max((X0_6379 + 1));
        xb_6388 = 128.min((X0_6379 + w_6375));
        ya_6389 = 0.max(Y0_6380);
        yb_6390 = 64.min((Y0_6380 + h_6376));
        sp_6391 = (if (M_6366.clone().same(&(m_6365.d[11].get()))) { m_6365.sps_.r().d[0].get() } else { (if (M_6366.clone().same(&(m_6365.d[12].get()))) { m_6365.sps_.r().d[1].get() } else { (if (M_6366.clone().same(&(m_6365.d[13].get()))) { m_6365.sps_.r().d[2].get() } else { (if (M_6366.clone().same(&(m_6365.d[8].get()))) { m_6365.sps_.r().d[3].get() } else { (if (M_6366.clone().same(&(m_6365.d[9].get()))) { m_6365.sps_.r().d[4].get() } else { m_6365.sps_.r().d[5].get() }) }) }) }) });
        y_6383 = ya_6389;;
        'l1: while (y_6383 < yb_6390) {
            x_6382 = xa_6387.max((X0_6379 + sp_6391.geti(((y_6383 - Y0_6380) * 2))));; xe_6392 = xb_6388.min(((X0_6379 + 2) + sp_6391.geti((((y_6383 - Y0_6380) * 2) + 1))));;
            'l2: while (x_6382 < xe_6392) {
                'c2: {
                    p_6384 = ((((y_6383 - Y0_6380) * w_6375) + x_6382) - X0_6379);;
                    a_6385 = (((M_6366.get(p_6384) * (1.0 - fx_6381)) + (M_6366.get((p_6384 - 1)) * fx_6381)) * k_6372);;
                    if (a_6385 < 0.01) {
                        break 'c2;
                    }
                    i_6386 = ((y_6383 * 128) + x_6382);;
                    if tr(fi_6373) {
                        a_6385 = (a_6385 * (((F_6378.get(i_6386) * fi_6373) + 1.0) - (fi_6373 * 0.6)));;
                    }
                    if (a_6385 > 1.0) {
                        a_6385 = 1.0;;
                    }
                    i_6386 = (i_6386 * 3);;
                    if add_6374 {
                        { let t0 = i_6386; let t1 = B_6377.get(t0); let t2 = (t1 + (r_6369 * a_6385)); B_6377.set(t0, t2);  };
                        { let t3 = (i_6386 + 1); let t4 = B_6377.get(t3); let t5 = (t4 + (g_6370 * a_6385)); B_6377.set(t3, t5);  };
                        { let t6 = (i_6386 + 2); let t7 = B_6377.get(t6); let t8 = (t7 + (b_6371 * a_6385)); B_6377.set(t6, t8);  };
                    } else {
                        { let t9 = i_6386; let t10 = B_6377.get(t9); let t11 = (t10 + ((r_6369 - B_6377.get(i_6386)) * a_6385)); B_6377.set(t9, t11);  };
                        { let t12 = (i_6386 + 1); let t13 = B_6377.get(t12); let t14 = (t13 + ((g_6370 - B_6377.get((i_6386 + 1))) * a_6385)); B_6377.set(t12, t14);  };
                        { let t15 = (i_6386 + 2); let t16 = B_6377.get(t15); let t17 = (t16 + ((b_6371 - B_6377.get((i_6386 + 2))) * a_6385)); B_6377.set(t15, t17);  };
                    }
                }
                x_6382 = x_6382 + 1;
            }
            y_6383 = y_6383 + 1;
        }
    }

    fn f_charge_924(&self, S_6593: &R<S6>, t_6594: f64) {
        let mut r_6595: f64 = f64::NAN;
        let mut i_6596: i64 = 0;
        let mut q_6597: f64 = f64::NAN;
        r_6595 = (t_6594 % 17.0);
        { let t4 = S_6593.fl_.get(); let t5 = { let t2 = S_6593.fl_.get(); let t3 = { let t0 = S_6593.fl_.get(); let t1 = 0; t0.seti(2, t1); t1 }; t2.seti(1, t3); t3 }; t4.seti(0, t5); };
        i_6596 = 0;;
        'l1: while (i_6596 < self.g_FLS_6178.len()) {
            q_6597 = (r_6595 - self.g_FLS_6178.at(i_6596)[0]);;
            if ((q_6597 > 0.0) && (q_6597 < 2.6)) {
                { let t6 = S_6593.fl_.get(); let t7 = self.g_FLS_6178.at(i_6596)[1]; let t8 = t6.getf(t7); let t9 = (t8 + (((self.g_FLS_6178.at(i_6596)[2] * self.f_smooth01_150_2(q_6597, 0, 0.22)) * m::exp(((-(m::max(0.0, (q_6597 - 0.3)))) * 1.7))) * (0.85 + (0.15 * m::sin((q_6597 * 9.0)))))); t6.setf(t7, t9);  };
            }
            i_6596 = i_6596 + 1;
        }
    }

    fn f_lerp_3(&self, a_321: f64, b_322: f64, t_323: f64) -> f64 {
        return (a_321 + ((b_322 - a_321) * t_323));
    }

    fn f_dot_911_2(&self, S_6411: &R<S6>, x_6412: i64, y_6413: i64, r_6414: f64, g_6415: f64, b_6416: f64, a_6417: f64) {
        let mut a_6417 = a_6417;
        let mut i_6418: i64 = 0;
        let mut B_6419: Ta<f32> = <Ta<f32>>::u();
        let mut x_2_9204: i64 = 0;
        let mut y_2_9205: i64 = 0;
        x_2_9204 = x_6412;;
        y_2_9205 = y_6413;;
        if ((((x_2_9204 < 0) || (y_2_9205 < 0)) || (x_2_9204 >= 128)) || (y_2_9205 >= 64)) {
            return;
        }
        i_6418 = ((y_2_9205 * 128) + x_2_9204);
        a_6417 = (a_6417 * (1.0 - (0.55 * self.g_G_6146.r().calm_.r().get(i_6418))));;
        i_6418 = (i_6418 * 3);;
        B_6419 = S_6411.buf_.get();
        { let t0 = i_6418; let t1 = B_6419.get(t0); let t2 = (t1 + ((r_6414 - B_6419.get(i_6418)) * a_6417)); B_6419.set(t0, t2);  };
        { let t3 = (i_6418 + 1); let t4 = B_6419.get(t3); let t5 = (t4 + ((g_6415 - B_6419.get((i_6418 + 1))) * a_6417)); B_6419.set(t3, t5);  };
        { let t6 = (i_6418 + 2); let t7 = B_6419.get(t6); let t8 = (t7 + ((b_6416 - B_6419.get((i_6418 + 2))) * a_6417)); B_6419.set(t6, t8);  };
    }

    fn f_sdot_912(&self, S_6420: &R<S6>, x_6421: f64, y_6422: f64, r_6423: f64, g_6424: f64, b_6425: f64, a_6426: f64) {
        let mut X_6427: i64 = 0;
        let mut Y_6428: i64 = 0;
        let mut fx_6429: f64 = f64::NAN;
        let mut fy_6430: f64 = f64::NAN;
        X_6427 = i64f(m::floor(x_6421));
        Y_6428 = i64f(m::floor(y_6422));
        fx_6429 = (x_6421 - (X_6427 as f64));
        fy_6430 = (y_6422 - (Y_6428 as f64));
        self.f_dot_911_2(&S_6420, X_6427, Y_6428, r_6423, g_6424, b_6425, ((a_6426 * (1.0 - fx_6429)) * (1.0 - fy_6430)));
        self.f_dot_911_2(&S_6420, (X_6427 + 1), Y_6428, r_6423, g_6424, b_6425, ((a_6426 * fx_6429) * (1.0 - fy_6430)));
        self.f_dot_911_2(&S_6420, X_6427, (Y_6428 + 1), r_6423, g_6424, b_6425, ((a_6426 * (1.0 - fx_6429)) * fy_6430));
        self.f_dot_911_2(&S_6420, (X_6427 + 1), (Y_6428 + 1), r_6423, g_6424, b_6425, ((a_6426 * fx_6429) * fy_6430));
    }

    fn f_thread_925(&self, S_6598: &R<S6>, t_6599: f64, k_6600: f64, P_6601: &Ta<f32>) {
        let mut r_6602: f64 = f64::NAN;
        let mut j_6603: i64 = 0;
        let mut x_6604: f64 = f64::NAN;
        let mut y_6605: f64 = f64::NAN;
        let mut n_6606: i64 = 0;
        let mut x0_6607: f64 = f64::NAN;
        let mut y0_6608: f64 = f64::NAN;
        let mut x1_6609: f64 = f64::NAN;
        let mut y1_6610: f64 = f64::NAN;
        let mut a_6611: f64 = f64::NAN;
        let mut px0_6612: f64 = f64::NAN;
        let mut py0_6613: f64 = f64::NAN;
        let mut q_6614: f64 = f64::NAN;
        r_6602 = ((t_6599 % 34.0) - 6.2);
        n_6606 = i64f(m::floor((t_6599 / 34.0)));
        x0_6607 = ((72.0 + S_6598.hx_.get()) + 16.0);
        y0_6608 = ((31.0 + S_6598.hy_.get()) + 4.0);
        x1_6609 = ((104.0 + S_6598.hx_.get()) + 16.0);
        y1_6610 = ((33.0 + S_6598.hy_.get()) + 4.0);
        if ((r_6602 < 0.1) || (r_6602 > 1.3)) {
            return;
        }
        a_6611 = ((k_6600 * self.f_smooth01_150_3(r_6602, 0.1, 0.25)) * (1.0 - self.f_smooth01_150_3(r_6602, 0.7, 1.3)));
        px0_6612 = x0_6607;
        py0_6613 = y0_6608;
        j_6603 = 1;;
        'l1: while (j_6603 <= 7) {
            x_6604 = self.f_lerp_3(x0_6607, x1_6609, ((j_6603 as f64) / 7.0));;
            y_6605 = ((self.f_lerp_3(y0_6608, y1_6610, ((j_6603 as f64) / 7.0)) - (7.0 * m::sin((((j_6603 as f64) / 7.0) * 3.14)))) + (if (j_6603 < 7) { ((self.f_hsh_84_1((((j_6603 as f64) * 3.1) + (n_6606 as f64))) - 0.5) * 6.0) } else { 0.0 }));;
            q_6614 = 0.0;
            'l2: while (q_6614 < 1.0) {
                self.f_sdot_912(&S_6598, self.f_lerp_3(px0_6612, x_6604, q_6614), self.f_lerp_3(py0_6613, y_6605, q_6614), 250.0, 244.0, 255.0, a_6611);
                q_6614 = (q_6614 + 0.15);;
            }
            px0_6612 = x_6604;;
            py0_6613 = y_6605;;
            j_6603 = j_6603 + 1;
        }
        self.f_lightAt_910_0(&S_6598, x0_6607, y0_6608, 7, 130, 100, 170, a_6611);
        self.f_lightAt_910_0(&S_6598, x1_6609, y1_6610, 7, 130, 100, 170, a_6611);
    }

    fn f_jetDraw_923(&self, S_6581: &R<S6>, p_6582: f64, P_6583: &Ta<f32>) {
        let mut x0_6584: f64 = f64::NAN;
        let mut y0_6585: f64 = f64::NAN;
        let mut ux_6586: f64 = f64::NAN;
        let mut uy_6587: f64 = f64::NAN;
        let mut L_6588: f64 = f64::NAN;
        let mut k_6589: f64 = f64::NAN;
        let mut j_6590: f64 = f64::NAN;
        let mut a_6591: f64 = f64::NAN;
        let mut q_6592: f64 = f64::NAN;
        let mut j_2_9272: f64 = f64::NAN;
        let mut q_3_9274: f64 = f64::NAN;
        x0_6584 = ((73.0 + S_6581.hx_.get()) + 16.0);
        y0_6585 = ((29.0 + S_6581.hy_.get()) + 4.0);
        ux_6586 = (-0.56);
        uy_6587 = (-0.83);
        L_6588 = (25.0 * self.f_smooth01_150_3(p_6582, 0.05, 0.42));
        k_6589 = ((self.f_smooth01_150_2(p_6582, 0, 0.1) * (1.0 - self.f_smooth01_150_4(p_6582, 0.72, 1))) * (1.0 - (0.8 * S_6581.D_.r().hz0_.get())));
        if (k_6589 < 0.01) {
            return;
        }
        self.f_lightAt_910_0(&S_6581, x0_6584, y0_6585, 7, 44, 28, 24, k_6589);
        j_6590 = 0.0;;
        'l1: while (j_6590 < L_6588) {
            q_6592 = (0.55 + (0.45 * m::sin(((j_6590 * 0.75) - (p_6582 * 70.0)))));;
            a_6591 = ((k_6589 * q_6592) * (1.0 - ((0.45 * j_6590) / 30.0)));;
            self.f_sdot_912(&S_6581, (x0_6584 + (ux_6586 * j_6590)), (y0_6585 + (uy_6587 * j_6590)), 255.0, 240.0, 220.0, a_6591);
            if (j_6590 < (L_6588 * 0.75)) {
                self.f_sdot_912(&S_6581, ((x0_6584 + (ux_6586 * j_6590)) + 0.9), ((y0_6585 + (uy_6587 * j_6590)) - 0.44), P_6583.get(12), P_6583.get(13), P_6583.get(14), (a_6591 * 0.55));
            }
            if (j_6590 < (L_6588 * 0.75)) {
                self.f_sdot_912(&S_6581, ((x0_6584 + (ux_6586 * j_6590)) - 0.9), ((y0_6585 + (uy_6587 * j_6590)) + 0.44), P_6583.get(9), P_6583.get(10), P_6583.get(11), (a_6591 * 0.55));
            }
            j_6590 = (j_6590 + 0.7);;
        }
        if (L_6588 > 4.0) {
            self.f_lightAt_910_0(&S_6581, (x0_6584 + (ux_6586 * L_6588)), (y0_6585 + (uy_6587 * L_6588)), 7, 34, 26, 26, k_6589);
            j_2_9272 = (-2.6);;
            'l2: while (j_2_9272 <= 2.6) {
                q_3_9274 = (L_6588 - ((j_2_9272 * j_2_9272) * 0.33));;
                self.f_sdot_912(&S_6581, ((x0_6584 + (ux_6586 * q_3_9274)) - (uy_6587 * j_2_9272)), ((y0_6585 + (uy_6587 * q_3_9274)) + (ux_6586 * j_2_9272)), 255.0, 248.0, 230.0, (k_6589 * (0.55 - (m::abs(j_2_9272) * 0.14))));
                j_2_9272 = (j_2_9272 + 0.6);;
            }
        }
    }

    fn f_windPass_915(&self, S_6483: &R<S6>, P_6484: &Ta<f32>, k_6485: f64) {
        let mut B_6486: Ta<f32> = <Ta<f32>>::u();
        let mut T_6487: Ta<f32> = <Ta<f32>>::u();
        let mut TH_6488: Ta<i16> = <Ta<i16>>::u();
        let mut V_6489: Ta<i16> = <Ta<i16>>::u();
        let mut r_6490: f64 = f64::NAN;
        let mut g_6491: f64 = f64::NAN;
        let mut b_6492: f64 = f64::NAN;
        let mut x_6493: i64 = 0;
        let mut i_6494: i64 = 0;
        let mut j_6495: i64 = 0;
        let mut n_6496: f64 = f64::NAN;
        let mut a_6497: f64 = f64::NAN;
        let mut o_6498: f64 = f64::NAN;
        let mut oi_6499: i64 = 0;
        let mut f_6500: f64 = f64::NAN;
        let mut RR_6501: Ta<f32> = <Ta<f32>>::u();
        let mut tf_6502: Ta<f32> = <Ta<f32>>::u();
        let mut u_6503: i64 = 0;
        let mut v_6504: i64 = 0;
        let mut z_6505: f64 = f64::NAN;
        let mut n_2_9228: f64 = f64::NAN;
        B_6486 = S_6483.buf_.get();
        T_6487 = self.g_G_6146.r().ray_.get();
        TH_6488 = self.g_G_6146.r().th_.get();
        V_6489 = self.g_G_6146.r().V_.get();
        r_6490 = P_6484.get(24);
        g_6491 = P_6484.get(25);
        b_6492 = P_6484.get(26);
        o_6498 = (6400.0 - S_6483.g4_.get());
        oi_6499 = i64f(m::floor(o_6498));
        f_6500 = (o_6498 - (oi_6499 as f64));
        RR_6501 = self.g_G_6146.r().r_.get();
        tf_6502 = self.g_G_6146.r().tf_.get();
        i_6494 = 0;; j_6495 = 0;;
        'l1: while (i_6494 < 8192) {
            'c1: {
                a_6497 = RR_6501.get(i_6494);;
                if (a_6497 < 9.0) {
                    break 'c1;
                }
                x_6493 = (i32i(V_6489.geti(i_6494)) >> (1 & 31));;
                u_6503 = TH_6488.geti(i_6494);;
                v_6504 = (i32i((u_6503 + 1)) & i32i(255));;
                z_6505 = tf_6502.get(i_6494);;
                if (T_6487.get((i32i(i32i(i32i((i32i((x_6493 + oi_6499)) & i32i(63))) << (8 & 31))) | i32i(u_6503))) < 0.42) {
                    break 'c1;
                }
                n_6496 = ((((T_6487.get((i32i(i32i(i32i((i32i((x_6493 + oi_6499)) & i32i(63))) << (8 & 31))) | i32i(u_6503))) * (1.0 - z_6505)) + (T_6487.get((i32i(i32i(i32i((i32i((x_6493 + oi_6499)) & i32i(63))) << (8 & 31))) | i32i(v_6504))) * z_6505)) * (1.0 - f_6500)) + (((T_6487.get((i32i(i32i(i32i((i32i(((x_6493 + oi_6499) + 1)) & i32i(63))) << (8 & 31))) | i32i(u_6503))) * (1.0 - z_6505)) + (T_6487.get((i32i(i32i(i32i((i32i(((x_6493 + oi_6499) + 1)) & i32i(63))) << (8 & 31))) | i32i(v_6504))) * z_6505)) * f_6500));;
                n_2_9228 = ((((n_6496 - 0.56) * 1.7) * k_6485) * (if (a_6497 > 24.0) { (if (a_6497 > 40.0) { (if (a_6497 > 90.0) { 0.4 } else { (1.0 - ((a_6497 - 40.0) * 0.012)) }) } else { 1.0 }) } else { ((a_6497 - 9.0) / 15.0) }));;
                if (n_2_9228 <= 0.0) {
                    break 'c1;
                }
                if (n_2_9228 > 0.42) {
                    n_2_9228 = 0.42;;
                }
                n_2_9228 = (n_2_9228 * (1.0 - (0.5 * self.g_G_6146.r().calm_.r().get(i_6494))));;
                { let t0 = j_6495; let t1 = B_6486.get(t0); let t2 = (t1 + ((r_6490 - B_6486.get(j_6495)) * n_2_9228)); B_6486.set(t0, t2);  };
                { let t3 = (j_6495 + 1); let t4 = B_6486.get(t3); let t5 = (t4 + ((g_6491 - B_6486.get((j_6495 + 1))) * n_2_9228)); B_6486.set(t3, t5);  };
                { let t6 = (j_6495 + 2); let t7 = B_6486.get(t6); let t8 = (t7 + ((b_6492 - B_6486.get((j_6495 + 2))) * n_2_9228)); B_6486.set(t6, t8);  };
            }
            i_6494 = i_6494 + 1; j_6495 = (j_6495 + 3);;
        }
    }

    fn f_veilPass_913(&self, S_6431: &R<S6>, P_6432: &Ta<f32>, kv_6433: f64, kf_6434: f64, t_6435: f64) {
        let mut B_6436: Ta<f32> = <Ta<f32>>::u();
        let mut T_6437: Ta<f32> = <Ta<f32>>::u();
        let mut x_6438: i64 = 0;
        let mut y_6439: i64 = 0;
        let mut i_6440: i64 = 0;
        let mut o1_6441: i64 = 0;
        let mut f1_6442: f64 = f64::NAN;
        let mut o2_6443: i64 = 0;
        let mut f2_6444: f64 = f64::NAN;
        let mut a_6445: f64 = f64::NAN;
        let mut n_6446: f64 = f64::NAN;
        let mut m_6447: f64 = f64::NAN;
        let mut r_6448: f64 = f64::NAN;
        let mut g_6449: f64 = f64::NAN;
        let mut b_6450: f64 = f64::NAN;
        let mut r2_6451: f64 = f64::NAN;
        let mut g2_6452: f64 = f64::NAN;
        let mut b2_6453: f64 = f64::NAN;
        let mut yy_6454: i64 = 0;
        let mut y3_6455: i64 = 0;
        let mut bnd_6456: f64 = f64::NAN;
        let mut a_2_9212: f64 = f64::NAN;
        B_6436 = S_6431.buf_.get();
        T_6437 = self.g_G_6146.r().band_.get();
        i_6440 = 0;
        o1_6441 = i64f(m::floor(S_6431.vd_.get()));
        f1_6442 = (S_6431.vd_.get() - (o1_6441 as f64));
        o2_6443 = i64f(m::floor((S_6431.vd_.get() * 0.55)));
        f2_6444 = ((S_6431.vd_.get() * 0.55) - (o2_6443 as f64));
        r_6448 = P_6432.get(27);
        g_6449 = P_6432.get(28);
        b_6450 = P_6432.get(29);
        r2_6451 = P_6432.get(24);
        g2_6452 = P_6432.get(25);
        b2_6453 = P_6432.get(26);
        y_6439 = 0;;
        'l1: while (y_6439 < 64) {
            yy_6454 = i32i(i32i((i32i(y_6439) & i32i(63))) << (8 & 31));
            y3_6455 = i32i(i32i((i32i((y_6439 + 29)) & i32i(63))) << (8 & 31));
            bnd_6456 = (0.55 + (0.45 * m::sin((((y_6439 as f64) * 0.09) + (t_6435 * 0.05)))));
            x_6438 = 0;;
            'l2: while (x_6438 < 128) {
                n_6446 = ((T_6437.get((yy_6454 + (i32i((x_6438 + o1_6441)) & i32i(255)))) * (1.0 - f1_6442)) + (T_6437.get((yy_6454 + (i32i(((x_6438 + o1_6441) + 1)) & i32i(255)))) * f1_6442));;
                m_6447 = ((T_6437.get((y3_6455 + (i32i(((x_6438 + o2_6443) + 60)) & i32i(255)))) * (1.0 - f2_6444)) + (T_6437.get((y3_6455 + (i32i(((x_6438 + o2_6443) + 61)) & i32i(255)))) * f2_6444));;
                a_6445 = ((((n_6446 * 0.9) + (m_6447 * 0.6)) - 0.42) * ((kv_6433 * 0.95) + (kf_6434 * 1.0)));;
                if (a_6445 > 0.0) {
                    if (a_6445 > 0.85) {
                        a_6445 = 0.85;;
                    }
                    { let t0 = i_6440; let t1 = B_6436.get(t0); let t2 = (t1 + ((r_6448 - B_6436.get(i_6440)) * a_6445)); B_6436.set(t0, t2);  };
                    { let t3 = (i_6440 + 1); let t4 = B_6436.get(t3); let t5 = (t4 + ((g_6449 - B_6436.get((i_6440 + 1))) * a_6445)); B_6436.set(t3, t5);  };
                    { let t6 = (i_6440 + 2); let t7 = B_6436.get(t6); let t8 = (t7 + ((b_6450 - B_6436.get((i_6440 + 2))) * a_6445)); B_6436.set(t6, t8);  };
                }
                a_2_9212 = (((m_6447 - 0.62) * bnd_6456) * ((kf_6434 * 0.8) + (kv_6433 * 0.45)));;
                if (a_2_9212 > 0.0) {
                    { let t9 = i_6440; let t10 = B_6436.get(t9); let t11 = (t10 + ((r2_6451 - B_6436.get(i_6440)) * a_2_9212)); B_6436.set(t9, t11);  };
                    { let t12 = (i_6440 + 1); let t13 = B_6436.get(t12); let t14 = (t13 + ((g2_6452 - B_6436.get((i_6440 + 1))) * a_2_9212)); B_6436.set(t12, t14);  };
                    { let t15 = (i_6440 + 2); let t16 = B_6436.get(t15); let t17 = (t16 + ((b2_6453 - B_6436.get((i_6440 + 2))) * a_2_9212)); B_6436.set(t15, t17);  };
                }
                x_6438 = x_6438 + 1; i_6440 = (i_6440 + 3);;
            }
            y_6439 = y_6439 + 1;
        }
    }

    fn f_born_918(&self, g_6525: &R<S20>, kd_6526: i64, z_6527: f64, any_6528: bool) {
        let mut K_6529: R<S26> = <R<S26>>::u();
        let mut a_6530: f64 = f64::NAN;
        let mut r_6531: f64 = f64::NAN;
        K_6529 = self.g_KIND_6168.get(kd_6526);
        g_6525.z_.set(z_6527);;
        g_6525.s_.set((self.rng.next() * 6.28));;
        g_6525.h_.set(0.0);;
        g_6525.f_.set(0.0);;
        if (kd_6526 == 4) {
            a_6530 = (self.rng.next() * 6.28);;
            r_6531 = (if any_6528 { (14.0 + (self.rng.next() * 70.0)) } else { (12.0 + (self.rng.next() * 10.0)) });;
            g_6525.x_.set((81.0 + (m::cos(a_6530) * r_6531)));;
            g_6525.y_.set((16.0 + (m::sin(a_6530) * r_6531)));;
            g_6525.vx_.set(m::cos(a_6530));;
            g_6525.vy_.set(m::sin(a_6530));;
            return;
        }
        g_6525.x_.set(((self.rng.next() * 170.0) - 4.0));;
        g_6525.y_.set((if any_6528 { (self.rng.next() * 66.0) } else { (-3.0 - (self.rng.next() * 12.0)) }));;
        g_6525.vx_.set((K_6529.vx_.get() * z_6527));;
        g_6525.vy_.set((K_6529.vy_.get() * z_6527));;
    }

    fn f_heroAt_917(&self, S_6521: &R<S6>, x_6522: f64, y_6523: f64) -> f64 {
        let mut m_6524: R<S13> = <R<S13>>::u();
        let mut x_2_9238: i64 = 0;
        let mut y_2_9239: i64 = 0;
        m_6524 = self.g_G_6146.r().d[1].get();
        x_2_9238 = i64f(m::floor((x_6522 - S_6521.hx_.get())));;
        y_2_9239 = i64f(m::floor((y_6523 - S_6521.hy_.get())));;
        return (if ((((x_2_9238 < 0) || (y_2_9239 < 0)) || ((x_2_9238 as f64) >= m_6524.w_.get())) || ((y_2_9239 as f64) >= m_6524.h_.get())) { 0.0 } else { m_6524.d[4].r().getf((((y_2_9239 as f64) * m_6524.w_.get()) + (x_2_9238 as f64))) });
    }

    fn f_grains_919(&self, S_6532: &R<S6>, kd_6533: i64, P_6534: &Ta<f32>, pr_6535: f64, pg_6536: i64, first_6537: bool, dt_6538: f64, t_6539: f64, tN_6540: f64) {
        let mut K_6541: R<S26> = <R<S26>>::u();
        let mut L_6542: Arr<R<S20>> = <Arr<R<S20>>>::u();
        let mut i_6543: i64 = 0;
        let mut g_6544: R<S20> = <R<S20>>::u();
        let mut a_6545: f64 = f64::NAN;
        let mut n_6546: i64 = 0;
        let mut act_6547: bool = false;
        let mut j_6548: i64 = 0;
        let mut c_6549: u16 = <u16>::u();
        let mut s_6550: u16 = <u16>::u();
        let mut x_6551: f64 = f64::NAN;
        let mut y_6552: f64 = f64::NAN;
        let mut r_6553: f64 = f64::NAN;
        let mut q_6554: f64 = f64::NAN;
        let mut v_6555: i64 = 0;
        let mut lo_6556: bool = false;
        let mut ln_6557: f64 = f64::NAN;
        let mut cc_6558: f64 = f64::NAN;
        let mut ss_6559: f64 = f64::NAN;
        let mut i_3_9241: i64 = 0;
        let mut g_3_9243: R<S20> = <R<S20>>::u();
        let mut q_3_9245: f64 = f64::NAN;
        let mut q_4_9246: f64 = f64::NAN;
        let mut r_3_9248: i64 = 0;
        let mut r_4_9249: i64 = 0;
        let mut r_5_9250: f64 = f64::NAN;
        let mut r_6_9251: f64 = f64::NAN;
        let mut a_3_9253: f64 = f64::NAN;
        let mut x_3_9255: i64 = 0;
        let mut y_3_9257: i64 = 0;
        let mut j_2_9258: i64 = 0;
        let mut j_4_9260: i64 = 0;
        let mut j_5_9261: f64 = f64::NAN;
        let mut j_6_9262: i64 = 0;
        K_6541 = self.g_KIND_6168.get(kd_6533);
        L_6542 = S_6532.gr_.r().get(kd_6533);
        n_6546 = 0;
        act_6547 = ((pg_6536 as f64) == K_6541.w_.get());
        c_6549 = 65006;
        s_6550 = 65005;
        if !L_6542.clone().some() {
            if !act_6547 {
                return;
            }
            L_6542 = { let t0 = S_6532.gr_.get(); let t1 = kd_6533; let t2 = Arr::<R<S20>>::of(vec![]); t0.set(t1, t2.clone()); t2 };;
            i_6543 = 0;;
            'l1: while ((i_6543 as f64) < K_6541.n_.get()) {
                g_6544 = R::new(S20 { x_: Cell::new(1e-9), y_: Cell::new(1e-9), vx_: Cell::new(1e-9), vy_: Cell::new(1e-9), z_: Cell::new((1.0 + 1e-9)), s_: Cell::new(1e-9), h_: Cell::new(0.0), f_: Cell::new(1e-9), on_: Cell::new(((if first_6537 { 1 } else { 0 }) as f64)) });;
                self.f_born_918(&g_6544, kd_6533, (0.6 + (0.8 * self.f_hsh_84_1(((i_6543 as f64) * 0.7)))), first_6537);
                let _ = L_6542.push(g_6544.clone());
                i_6543 = i_6543 + 1;
            }
        }
        i_3_9241 = 0;;
        'l2: while ((i_3_9241 as f64) < K_6541.n_.get()) {
            'c2: {
                g_3_9243 = L_6542.get(i_3_9241);;
                if !tr(g_3_9243.on_.get()) {
                    if (act_6547 && ((i_3_9241 as f64) < (pr_6535 * K_6541.n_.get()))) {
                        g_3_9243.on_.set(1.0);;
                        self.f_born_918(&g_3_9243, kd_6533, g_3_9243.z_.get(), false);
                    } else {
                        break 'c2;
                    }
                }
                n_6546 = n_6546 + 1;
                q_6554 = (if act_6547 { 1.0 } else { 1.5 });;
                if (kd_6533 == 4) {
                    r_6553 = (((g_3_9243.x_.get() - 81.0) * (g_3_9243.x_.get() - 81.0)) + ((g_3_9243.y_.get() - 16.0) * (g_3_9243.y_.get() - 16.0)));;
                    a_6545 = (((16.0 + (m::sqrt(r_6553) * 0.5)) * g_3_9243.z_.get()) * dt_6538);;
                    {  let t3 = g_3_9243.x_.get(); let t4 = (t3 + (g_3_9243.vx_.get() * a_6545)); g_3_9243.x_.set(t4);  };
                    {  let t5 = g_3_9243.y_.get(); let t6 = (t5 + (g_3_9243.vy_.get() * a_6545)); g_3_9243.y_.set(t6);  };
                } else {
                    {  let t7 = g_3_9243.x_.get(); let t8 = (t7 + ((g_3_9243.vx_.get() * dt_6538) * q_6554)); g_3_9243.x_.set(t8);  };
                    {  let t9 = g_3_9243.y_.get(); let t10 = (t9 + ((g_3_9243.vy_.get() * dt_6538) * q_6554)); g_3_9243.y_.set(t10);  };
                    if (kd_6533 == 3) {
                        {  let t11 = g_3_9243.x_.get(); let t12 = (t11 + ((self.call3(s_6550, ((t_6539 * 0.5) + g_3_9243.s_.get()), f64::NAN) * 1.4) * dt_6538)); g_3_9243.x_.set(t12);  };
                    }
                }
                if ((((g_3_9243.y_.get() > 67.0) || (g_3_9243.y_.get() < -20.0)) || (g_3_9243.x_.get() < -8.0)) || ((kd_6533 == 4) && (g_3_9243.x_.get() > 134.0))) {
                    if act_6547 {
                        self.f_born_918(&g_3_9243, kd_6533, g_3_9243.z_.get(), false);
                    } else {
                        g_3_9243.on_.set(0.0);;
                        break 'c2;
                    }
                }
                a_3_9253 = (0.55 + (0.4 * m::min(1.0, g_3_9243.z_.get())));;
                x_6551 = g_3_9243.x_.get();;
                y_6552 = g_3_9243.y_.get();;
                if (kd_6533 == 0) {
                    if tr(g_3_9243.h_.get()) {
                        {  let t13 = g_3_9243.f_.get(); let t14 = (t13 - (dt_6538 * 2.2)); g_3_9243.f_.set(t14);  };
                        if (g_3_9243.f_.get() <= 0.0) {
                            g_3_9243.h_.set(0.0);;
                            self.f_born_918(&g_3_9243, 0, g_3_9243.z_.get(), false);
                            break 'c2;
                        }
                        {  let t15 = {  let t16 = 0.0; g_3_9243.vy_.set(t16); t16 }; g_3_9243.vx_.set(t15); };
                        self.f_lightAt_910_0(&S_6532, x_6551, y_6552, 4, 120, 150, 170, g_3_9243.f_.get());
                        self.f_dot_911_0(&S_6532, x_6551, y_6552, 255, 255, 255, g_3_9243.f_.get());
                        break 'c2;
                    }
                    if ((((g_3_9243.z_.get() > 0.9) && (y_6552 > 12.0)) && (self.f_heroAt_917(&S_6532, x_6551, y_6552) > 0.75)) && ((i_3_9241 % 3) == 0)) {
                        g_3_9243.h_.set(1.0);;
                        g_3_9243.f_.set(1.0);;
                        break 'c2;
                    }
                    r_3_9248 = i64f(m::round((3.0 + (3.0 * g_3_9243.z_.get()))));;
                    j_6548 = 0;;
                    'l3: while (j_6548 < r_3_9248) {
                        self.f_sdot_912(&S_6532, (x_6551 + ((j_6548 as f64) * 0.43)), (y_6552 - (j_6548 as f64)), (if (j_6548 != 0) { P_6534.get(24) } else { 255.0 }), (if (j_6548 != 0) { P_6534.get(25) } else { 255.0 }), (if (j_6548 != 0) { P_6534.get(26) } else { 255.0 }), (a_3_9253 * (1.0 - ((j_6548 as f64) / (r_3_9248 as f64)))));
                        j_6548 = j_6548 + 1;
                    }
                    if (g_3_9243.z_.get() > 1.15) {
                        self.f_sdot_912(&S_6532, (x_6551 - 0.5), (y_6552 + 0.5), 255.0, 255.0, 255.0, (a_3_9253 * 0.7));
                    }
                } else {
                    if (kd_6533 == 1) {
                        if (((!tr(g_3_9243.h_.get()) && (g_3_9243.z_.get() > 1.0)) && (y_6552 > 12.0)) && (self.f_heroAt_917(&S_6532, (x_6551 - 1.0), (y_6552 + 1.0)) > 0.7)) {
                            g_3_9243.h_.set(1.0);;
                            {  let t17 = (9.0 + (8.0 * self.f_hsh_84_1(((i_3_9241 as f64) + t_6539)))); g_3_9243.vx_.set(t17); };
                            {  let t18 = ((-9.0 * self.f_hsh_84_1((((i_3_9241 * 3) as f64) + t_6539))) - 3.0); g_3_9243.vy_.set(t18); };
                            g_3_9243.f_.set(1.0);;
                        }
                        if tr(g_3_9243.h_.get()) {
                            {  let t19 = g_3_9243.vy_.get(); let t20 = (t19 + (9.0 * dt_6538)); g_3_9243.vy_.set(t20);  };
                        }
                        if (g_3_9243.f_.get() > 0.0) {
                            {  let t21 = g_3_9243.f_.get(); let t22 = (t21 - (dt_6538 * 2.0)); g_3_9243.f_.set(t22);  };
                            self.f_lightAt_910_0(&S_6532, (x_6551 + 1.0), (y_6552 + 1.0), 5, 110, 120, 130, g_3_9243.f_.get());
                        }
                        q_3_9245 = m::max(0.0, self.call3(s_6550, (((t_6539 * 2.2) * g_3_9243.z_.get()) + g_3_9243.s_.get()), f64::NAN));;
                        q_3_9245 = (q_3_9245 * (q_3_9245 * q_3_9245));;
                        x_3_9255 = i64f(m::floor(x_6551));;
                        y_3_9257 = i64f(m::floor(y_6552));;
                        r_4_9249 = (if (g_3_9243.z_.get() > 1.12) { 3 } else { (if (g_3_9243.z_.get() > 0.8) { 2 } else { 1 }) });;
                        v_6555 = 0;
                        'l4: while (v_6555 < r_4_9249) {
                            j_2_9258 = 0;;
                            'l5: while (j_2_9258 < r_4_9249) {
                                if ((r_4_9249 < 3) || !(((v_6555 == 0) && (j_2_9258 == 2)) || ((v_6555 == 2) && (j_2_9258 == 0)))) {
                                    lo_6556 = ((r_4_9249 > 1) && ((v_6555 == (r_4_9249 - 1)) || ((r_4_9249 == 3) && (j_2_9258 == 2))));
                                    self.f_dot_911_1(&S_6532, (x_3_9255 + j_2_9258), (y_3_9257 + v_6555), (if lo_6556 { 176 } else { 255 }), (if lo_6556 { 210 } else { 255 }), (if lo_6556 { 244 } else { 255 }), (a_3_9253 + 0.1));
                                }
                                j_2_9258 = j_2_9258 + 1;
                            }
                            v_6555 = v_6555 + 1;
                        }
                        if ((q_3_9245 > 0.35) && (r_4_9249 > 1)) {
                            j_4_9260 = 1;;
                            'l6: while (j_4_9260 < 3) {
                                self.f_dot_911_1(&S_6532, (x_3_9255 - j_4_9260), y_3_9257, 255, 255, 255, ((q_3_9245 * 0.8) / (j_4_9260 as f64)));
                                self.f_dot_911_1(&S_6532, (((x_3_9255 + r_4_9249) - 1) + j_4_9260), y_3_9257, 255, 255, 255, ((q_3_9245 * 0.8) / (j_4_9260 as f64)));
                                self.f_dot_911_1(&S_6532, x_3_9255, (y_3_9257 - j_4_9260), 255, 255, 255, ((q_3_9245 * 0.8) / (j_4_9260 as f64)));
                                self.f_dot_911_1(&S_6532, x_3_9255, (((y_3_9257 + r_4_9249) - 1) + j_4_9260), 255, 255, 255, ((q_3_9245 * 0.8) / (j_4_9260 as f64)));
                                j_4_9260 = j_4_9260 + 1;
                            }
                        }
                    } else {
                        if (kd_6533 == 2) {
                            r_5_9250 = (2.05 + (0.3 * self.call3(s_6550, ((t_6539 * 0.5) + g_3_9243.s_.get()), f64::NAN)));;
                            q_4_9246 = m::abs(self.call3(s_6550, ((t_6539 * 0.45) + g_3_9243.s_.get()), f64::NAN));;
                            ln_6557 = (2.0 + (3.0 * g_3_9243.z_.get()));
                            cc_6558 = self.call4(c_6549, r_5_9250, f64::NAN);
                            ss_6559 = self.call3(s_6550, r_5_9250, f64::NAN);
                            j_5_9261 = ((-ln_6557) / 2.0);;
                            'l7: while (j_5_9261 <= (ln_6557 / 2.0)) {
                                self.f_sdot_912(&S_6532, (x_6551 + (cc_6558 * j_5_9261)), (y_6552 + (ss_6559 * j_5_9261)), (200.0 + (55.0 * q_4_9246)), (222.0 + (33.0 * q_4_9246)), (228.0 + (27.0 * q_4_9246)), (a_3_9253 * (0.55 + (0.45 * q_4_9246))));
                                j_5_9261 = (j_5_9261 + 0.8);;
                            }
                        } else {
                            if (kd_6533 == 3) {
                                self.f_sdot_912(&S_6532, x_6551, y_6552, 255.0, 255.0, 255.0, a_3_9253);
                                if (g_3_9243.z_.get() > 0.95) {
                                    self.f_sdot_912(&S_6532, (x_6551 + 1.0), y_6552, 255.0, 255.0, 255.0, (a_3_9253 * 0.85));
                                    self.f_sdot_912(&S_6532, x_6551, (y_6552 + 1.0), 240.0, 246.0, 255.0, (a_3_9253 * 0.85));
                                    self.f_sdot_912(&S_6532, (x_6551 + 1.0), (y_6552 + 1.0), 225.0, 235.0, 255.0, (a_3_9253 * 0.7));
                                }
                                if (g_3_9243.z_.get() > 1.25) {
                                    self.f_sdot_912(&S_6532, (x_6551 - 1.0), y_6552, 235.0, 242.0, 255.0, (a_3_9253 * 0.5));
                                    self.f_sdot_912(&S_6532, x_6551, (y_6552 - 1.0), 255.0, 255.0, 255.0, (a_3_9253 * 0.6));
                                }
                            } else {
                                r_6_9251 = (3.0 + (4.0 * g_3_9243.z_.get()));;
                                j_6_9262 = 0;;
                                'l8: while ((j_6_9262 as f64) < r_6_9251) {
                                    self.f_sdot_912(&S_6532, (x_6551 - (g_3_9243.vx_.get() * (j_6_9262 as f64))), (y_6552 - (g_3_9243.vy_.get() * (j_6_9262 as f64))), P_6534.get(24), P_6534.get(25), P_6534.get(26), (a_3_9253 * (1.0 - ((j_6_9262 as f64) / r_6_9251))));
                                    j_6_9262 = j_6_9262 + 1;
                                }
                            }
                        }
                    }
                }
            }
            i_3_9241 = i_3_9241 + 1;
        }
        if (!(n_6546 != 0) && !act_6547) {
            S_6532.gr_.r().set(kd_6533, <Arr<R<S20>>>::u());;
        }
    }

    fn f_scene_931(&self, S_6653: &R<S6>, c_6654: &R<S7>, k_6655: &R<S10>, w_6656: &Ta<f64>, pr_6657: &Ta<f64>, pg_6658: i64, first_6659: bool, tD_6660: f64, tK_6661: f64, tN_6662: f64) {
        let mut P_6663: Ta<f32> = <Ta<f32>>::u();
        let mut D_6664: R<S11> = <R<S11>>::u();
        let mut dt_6665: f64 = f64::NAN;
        let mut t_6666: f64 = f64::NAN;
        let mut B_6667: Ta<f32> = <Ta<f32>>::u();
        let mut i_6668: i64 = 0;
        let mut q_6670: R<S22> = <R<S22>>::u();
        let mut a_6671: f64 = f64::NAN;
        let mut e_6672: Ta<f64> = <Ta<f64>>::u();
        let mut hero_6673: R<S13> = <R<S13>>::u();
        let mut X_6674: f64 = f64::NAN;
        let mut cy_6675: f64 = f64::NAN;
        let mut glb_6676: f64 = f64::NAN;
        let mut gx_6677: f64 = f64::NAN;
        let mut gy_6678: f64 = f64::NAN;
        let mut hid_6679: f64 = f64::NAN;
        let mut co_6680: f64 = f64::NAN;
        let mut sr_6681: f64 = f64::NAN;
        let mut sk_6682: f64 = f64::NAN;
        let mut L_6683: Arr<R<S21>> = <Arr<R<S21>>>::u();
        let mut F_6684: Ta<f64> = <Ta<f64>>::u();
        let mut C1_6685: Ta<f64> = <Ta<f64>>::u();
        let mut C2_6686: Ta<f64> = <Ta<f64>>::u();
        let mut o_6687: i64 = 0;
        let mut ke_6688: f64 = f64::NAN;
        let mut fk_6689: f64 = f64::NAN;
        let mut fogs_6690: f64 = f64::NAN;
        let mut fogf_6691: f64 = f64::NAN;
        let mut f0_6692: f64 = f64::NAN;
        let mut f1_6693: f64 = f64::NAN;
        let mut f2_6694: f64 = f64::NAN;
        let mut b0_6695: f64 = f64::NAN;
        let mut b1_6696: f64 = f64::NAN;
        let mut hz_6697: f64 = f64::NAN;
        let mut r5_6698: f64 = f64::NAN;
        let mut rn_6699: f64 = f64::NAN;
        let mut h1_6700: f64 = f64::NAN;
        let mut h2_6701: f64 = f64::NAN;
        let mut a_2_9292: f64 = f64::NAN;
        let mut a_3_9293: f64 = f64::NAN;
        let mut a_4_9294: f64 = f64::NAN;
        let mut a_5_9295: f64 = f64::NAN;
        let mut a_6_9296: f64 = f64::NAN;
        let mut i_3_9298: i64 = 0;
        let mut i_4_9299: i64 = 0;
        let mut q_3_9301: f64 = f64::NAN;
        let mut q_4_9302: f64 = f64::NAN;
        let mut q_5_9303: R<S21> = <R<S21>>::u();
        let mut q_6_9304: f64 = f64::NAN;
        P_6663 = S_6653.P_.get();
        D_6664 = S_6653.D_.get();
        dt_6665 = k_6655.dt_.get();
        t_6666 = S_6653.t_.get();
        B_6667 = S_6653.buf_.get();
        e_6672 = S_6653.ev_.get();
        hero_6673 = self.g_G_6146.r().d[1].get();
        S_6653.cx_.set(((11.0 * m::sin(((t_6666 * 0.066) + 0.4))) + (3.5 * m::sin(((t_6666 * 0.029) + 1.0)))));;
        cy_6675 = (1.8 * m::sin(((t_6666 * 0.045) + 2.0)));
        S_6653.hx_.set((((-hero_6673.ox_.get()) - (S_6653.cx_.get() * 0.62)) + 1e-7));;
        S_6653.hy_.set((((-hero_6673.oy_.get()) + (cy_6675 * 0.7)) + 1e-7));;
        glb_6676 = (if (e_6672.get(2) >= 0.0) { e_6672.get(2) } else { -1.0 });
        gx_6677 = (132.0 - (glb_6676 * 110.0));
        gy_6678 = (15.0 + (2.0 * m::sin((glb_6676 * 5.0))));
        hid_6679 = (if (glb_6676 < 0.0) { 0.0 } else { self.f_smooth01_150_1((16.0 - m::abs((gx_6677 - 81.0))), 0, 12) });
        co_6680 = (D_6664.core_.get() * (1.0 - (0.6 * hid_6679)));
        D_6664.core_.set(co_6680);;
        self.f_gasPass_907(&S_6653, &P_6663, &D_6664);
        a_6671 = D_6664.stars_.get();;
        if (a_6671 > 0.02) {
            i_6668 = 0;;
            'l1: while (i_6668 < S_6653.star_.r().len()) {
                q_6670 = S_6653.star_.r().get(i_6668);;
                self.f_dot_911_0(&S_6653, q_6670.x_.get(), q_6670.y_.get(), (if (q_6670.c_.get() > 0.7) { 255 } else { 220 }), 238, (if (q_6670.c_.get() > 0.7) { 215 } else { 255 }), ((a_6671 * q_6670.b_.get()) * (0.6 + (0.4 * m::sin(((t_6666 * (0.8 + q_6670.c_.get())) + q_6670.p_.get()))))));
                if (q_6670.big_.get() && (a_6671 > 0.3)) {
                    q_6670.bk_.set(((a_6671 * q_6670.b_.get()) * (0.7 + (0.3 * m::sin(((t_6666 * 0.9) + q_6670.p_.get()))))));;
                    self.f_lightAt_910_0(&S_6653, q_6670.x_.get(), q_6670.y_.get(), 4, 50, 70, 100, q_6670.bk_.get());
                }
                i_6668 = i_6668 + 1;
            }
        }
        if (e_6672.get(5) >= 0.0) {
            a_2_9292 = e_6672.get(5);;
            a_3_9293 = ((self.f_smooth01_150_2(a_2_9292, 0, 0.12) * (1.0 - (0.55 * self.f_smooth01_150_3(a_2_9292, 0.16, 0.4)))) * (1.0 - self.f_smooth01_150_4(a_2_9292, 0.55, 1)));;
            self.f_starPt_921(&S_6653, 29.0, 29.0, 255, 220, 190, ((a_3_9293 * 1.3) * (1.0 - (0.7 * D_6664.hz0_.get()))), 6.0);
            self.f_lightAt_910_2(&S_6653, 29, 29, (12.0 + (26.0 * e_6672.get(5))), 120, 60, 90, (a_3_9293 * 0.55));
        }
        if (e_6672.get(3) >= 0.0) {
            a_4_9294 = e_6672.get(3);;
            q_3_9301 = (((1.0 - self.f_smooth01_150_4(a_4_9294, 0.6, 1)) * self.f_smooth01_150_2(a_4_9294, 0, 0.08)) * D_6664.echo_.get());;
            S_6653.rc_.r().set(0, P_6663.get(24));;
            S_6653.rc_.r().set(1, P_6663.get(25));;
            S_6653.rc_.r().set(2, P_6663.get(26));;
            S_6653.rc_.r().seti(3, 255);;
            S_6653.rc_.r().seti(4, 255);;
            S_6653.rc_.r().seti(5, 250);;
            if (q_3_9301 > 0.02) {
                self.f_ringPass_916(&S_6653, (8.0 + (74.0 * a_4_9294)), (q_3_9301 * 0.75), 6, &S_6653.rc_.get(), true);
                self.f_ringPass_916(&S_6653, ((8.0 + (74.0 * a_4_9294)) - 13.0), (q_3_9301 * 0.4), 5, &S_6653.rc_.get(), true);
            }
        }
        if (w_6656.get(6) > 0.01) {
            self.f_curtainPass_914(&S_6653, &P_6663, w_6656.get(6), false);
        }
        self.f_cluster_922(&S_6653, (D_6664.clu_.get() * (1.0 - (0.85 * hid_6679))), t_6666);
        sr_6681 = -99.0;
        sk_6682 = 0.0;
        if (w_6656.get(11) > 0.01) {
            q_4_9302 = (S_6653.sf_.get() % 13.0);;
            sr_6681 = (-8.0 + (q_4_9302 * 17.0));;
            sk_6682 = (w_6656.get(11) * (1.0 - self.f_smooth01_150_2(q_4_9302, 10, 12.4)));;
        }
        S_6653.rc_.r().set(0, P_6663.get(12));;
        S_6653.rc_.r().set(1, P_6663.get(13));;
        S_6653.rc_.r().set(2, P_6663.get(14));;
        S_6653.rc_.r().set(3, P_6663.get(24));;
        S_6653.rc_.r().set(4, P_6663.get(25));;
        S_6653.rc_.r().set(5, P_6663.get(26));;
        if (sk_6682 > 0.02) {
            self.f_ringPass_916(&S_6653, sr_6681, (sk_6682 * 0.9), 46, &S_6653.rc_.get(), false);
        }
        L_6683 = S_6653.cl_.get();
        self.f_passing_928(&S_6653, &L_6683, (pg_6658 == 1), first_6659, dt_6665, cy_6675);
        self.f_shadeClouds_927(&S_6653, &L_6683);
        F_6684 = S_6653.cf_.get();
        C1_6685 = S_6653.ch_.get();
        C2_6686 = S_6653.cn_.get();
        o_6687 = 0;;
        'l2: while (o_6687 < 3) {
            { let t0 = o_6687; let t1 = self.f_mixc_930(o_6687, &P_6663, 18, 6, 0.35); F_6684.set(t0, t1); };
            { let t2 = (3 + o_6687); let t3 = self.f_mixc_930(o_6687, &P_6663, 21, 6, 0.4); F_6684.set(t2, t3); };
            { let t4 = (6 + o_6687); let t5 = self.f_mixc_930(o_6687, &P_6663, 9, 27, 0.35); F_6684.set(t4, t5); };
            { let t6 = (9 + o_6687); let t7 = self.f_mixc_930(o_6687, &P_6663, 24, 12, 0.5); F_6684.set(t6, t7); };
            C1_6685.set(o_6687, P_6663.get((18 + o_6687)));;
            C1_6685.set((3 + o_6687), P_6663.get((21 + o_6687)));;
            { let t8 = (6 + o_6687); let t9 = self.f_mixc_930(o_6687, &P_6663, 9, 12, 0.35); C1_6685.set(t8, t9); };
            C1_6685.set((9 + o_6687), P_6663.get((24 + o_6687)));;
            C2_6686.set(o_6687, (P_6663.get((18 + o_6687)) * 0.86));;
            { let t10 = (3 + o_6687); let t11 = self.f_mixc_930(o_6687, &P_6663, 18, 21, 0.45); C2_6686.set(t10, t11); };
            { let t12 = (6 + o_6687); let t13 = self.f_mixc_930(o_6687, &P_6663, 21, 9, 0.5); C2_6686.set(t12, t13); };
            { let t14 = (9 + o_6687); let t15 = self.f_mixc_930(o_6687, &P_6663, 9, 24, 0.5); C2_6686.set(t14, t15); };
            o_6687 = o_6687 + 1;
        }
        ke_6688 = (D_6664.key_.get() * (1.0 - (0.6 * hid_6679)));
        fk_6689 = (if (sk_6682 > 0.0) { (((0.9 * sk_6682) * self.f_smooth01_150_1(sr_6681, 5, 30)) * (1.0 - self.f_smooth01_150_1(sr_6681, 90, 150))) } else { 0.0 });
        fogs_6690 = ((w_6656.get(4) * 0.32) * m::sin(((S_6653.vd_.get() * 0.05) + 1.4)));
        fogf_6691 = ((w_6656.get(4) * 0.2) * m::sin((S_6653.vd_.get() * 0.037)));
        self.f_dustPass_908(&S_6653, &self.g_G_6146.r().d[2].get(), (((-(self.g_G_6146.r().d[2].r().ox_.get())) - (S_6653.cx_.get() * 0.3)) + 1e-7), (((-(self.g_G_6146.r().d[2].r().oy_.get())) + (cy_6675 * 0.3)) + 1e-7), &F_6684, (ke_6688 * 0.8), D_6664.emb_.get(), self.f_clamp_2((D_6664.hz1_.get() + fogf_6691), 0.0, 0.97), &P_6663, 1.0);
        self.f_ember_929(&S_6653, &D_6664, tK_6661, 1.0);
        if (L_6683.len() != 0) {
            i_3_9298 = 0;;
            'l3: while (i_3_9298 < L_6683.len()) {
                q_5_9303 = L_6683.get(i_3_9298);;
                self.f_dustPass_908(&S_6653, &self.g_G_6146.r().dg(q_5_9303._0_.get()), (q_5_9303._1_.get() - (self.g_G_6146.r().dg(q_5_9303._0_.get())).ox_.get()), (q_5_9303._2_.get() - (self.g_G_6146.r().dg(q_5_9303._0_.get())).oy_.get()), &C1_6685, (((0.36 * tD_6660) + (0.36 * tN_6662)) + (0.2 * tK_6661)), (tK_6661 * 0.6), 0.0, &P_6663, (0.96 * q_5_9303._3_.get()));
                i_3_9298 = i_3_9298 + 1;
            }
        }
        if (glb_6676 >= 0.0) {
            S_6653.shz_.set(1.0);;
            self.f_dustPass_908(&S_6653, &self.g_G_6146.r().d[3].get(), (gx_6677 - self.g_G_6146.r().d[3].r().ox_.get()), (gy_6678 - self.g_G_6146.r().d[3].r().oy_.get()), &C1_6685, (ke_6688 * 0.34), (D_6664.emb_.get() * 0.4), (D_6664.hz0_.get() * 0.7), &P_6663, 0.97);
        }
        self.f_mapAdd_909(&S_6653, &hero_6673, &hero_6673.d[11].get(), S_6653.hx_.get(), S_6653.hy_.get(), P_6663.get(24), P_6663.get(25), P_6663.get(26), ((0.95 * ((tD_6660 + (0.7 * tN_6662)) + (0.3 * tK_6661))) * (1.0 - (0.5 * w_6656.get(3)))), 1.3, false);
        a_5_9295 = ((0.95 * w_6656.get(2)) + (0.7 * w_6656.get(11)));;
        if (a_5_9295 > 0.02) {
            self.f_mapAdd_909(&S_6653, &hero_6673, &hero_6673.d[12].get(), S_6653.hx_.get(), S_6653.hy_.get(), self.f_mixc_930(0, &P_6663, 21, 9, 0.35), self.f_mixc_930(1, &P_6663, 21, 9, 0.35), self.f_mixc_930(2, &P_6663, 21, 9, 0.35), a_5_9295, 1.1, false);
        }
        a_6_9296 = m::min(1.0, (w_6656.get(2) + w_6656.get(11)));;
        if (a_6_9296 > 0.02) {
            self.f_ember_929(&S_6653, &D_6664, tK_6661, a_6_9296);
        }
        self.f_dustPass_908(&S_6653, &hero_6673, S_6653.hx_.get(), S_6653.hy_.get(), &C1_6685, ke_6688, D_6664.emb_.get(), self.f_clamp_2((D_6664.hz2_.get() + fogs_6690), 0.0, 0.95), &P_6663, 1.0);
        self.f_charge_924(&S_6653, S_6653.ct_.get());
        f0_6692 = (S_6653.fl_.r().get(0) * w_6656.get(10));
        f1_6693 = (S_6653.fl_.r().get(1) * w_6656.get(10));
        f2_6694 = (S_6653.fl_.r().get(2) * w_6656.get(10));
        b0_6695 = 0.0;
        b1_6696 = 0.0;
        if (e_6672.get(0) >= 0.0) {
            b0_6695 = (self.f_smooth01_150_3(e_6672.get(0), 0.02, 0.3) * (1.0 - self.f_smooth01_150_4(e_6672.get(0), 0.75, 1)));;
        }
        if (e_6672.get(4) >= 0.0) {
            b1_6696 = (self.f_smooth01_150_3(e_6672.get(4), 0.02, 0.3) * (1.0 - self.f_smooth01_150_4(e_6672.get(4), 0.75, 1)));;
        }
        X_6674 = (0.2 + (0.09 * m::sin((t_6666 * 0.5))));;
        q_6_9304 = (0.2 + (0.09 * m::sin(((t_6666 * 0.41) + 2.0))));;
        hz_6697 = (1.0 - D_6664.hz2_.get());
        r5_6698 = (0.18 + (0.12 * m::sin(((t_6666 * 0.33) + 4.0))));
        rn_6699 = (w_6656.get(5) + (0.6 * w_6656.get(6)));
        X_6674 = (X_6674 + (rn_6699 * 0.18));;
        q_6_9304 = (q_6_9304 + (rn_6699 * 0.22));;
        r5_6698 = (r5_6698 + (rn_6699 * 0.25));;
        self.f_mapAdd_909(&S_6653, &hero_6673, &hero_6673.d[8].get(), S_6653.hx_.get(), S_6653.hy_.get(), self.f_mixc_930(0, &P_6663, 9, 24, (f0_6692 + (b0_6695 * 0.35))), self.f_mixc_930(1, &P_6663, 9, 24, (f0_6692 + (b0_6695 * 0.35))), self.f_mixc_930(2, &P_6663, 9, 24, (f0_6692 + (b0_6695 * 0.35))), (((X_6674 + (f0_6692 * 1.5)) + (b0_6695 * 0.5)) * hz_6697), 0.0, false);
        self.f_mapAdd_909(&S_6653, &hero_6673, &hero_6673.d[9].get(), S_6653.hx_.get(), S_6653.hy_.get(), self.f_mixc_930(0, &P_6663, 9, 24, (f1_6693 + (b1_6696 * 0.35))), self.f_mixc_930(1, &P_6663, 9, 24, (f1_6693 + (b1_6696 * 0.35))), self.f_mixc_930(2, &P_6663, 9, 24, (f1_6693 + (b1_6696 * 0.35))), (((q_6_9304 + (f1_6693 * 1.5)) + (b1_6696 * 0.5)) * hz_6697), 0.0, false);
        self.f_mapAdd_909(&S_6653, &hero_6673, &hero_6673.d[10].get(), S_6653.hx_.get(), S_6653.hy_.get(), self.f_mixc_930(0, &P_6663, 9, 24, (f2_6694 * 0.8)), self.f_mixc_930(1, &P_6663, 9, 24, (f2_6694 * 0.8)), self.f_mixc_930(2, &P_6663, 9, 24, (f2_6694 * 0.8)), ((r5_6698 + (f2_6694 * 1.3)) * hz_6697), 0.0, false);
        h1_6700 = ((107.0 + S_6653.hx_.get()) + hero_6673.ox_.get());
        h2_6701 = ((29.0 + S_6653.hy_.get()) + hero_6673.oy_.get());
        if (b0_6695 > 0.01) {
            self.f_lightAt_910_0(&S_6653, h1_6700, h2_6701, 30, 60, 36, 30, (b0_6695 * 0.6));
            self.f_starPt_921(&S_6653, h1_6700, h2_6701, 200, 165, 130, ((b0_6695 * hz_6697) * 0.85), 5.0);
        }
        if (b1_6696 > 0.01) {
            self.f_lightAt_910_0(&S_6653, (h1_6700 - 42.0), (h2_6701 + 16.0), 24, 60, 36, 30, (b1_6696 * 0.6));
            self.f_starPt_921(&S_6653, (h1_6700 - 42.0), (h2_6701 + 16.0), 200, 165, 130, ((b1_6696 * hz_6697) * 0.85), 4.0);
        }
        if (f0_6692 > 0.02) {
            self.f_lightAt_910_0(&S_6653, (h1_6700 - 4.0), h2_6701, 34, 70, 50, 90, f0_6692);
        }
        if (f1_6693 > 0.02) {
            self.f_lightAt_910_0(&S_6653, (h1_6700 - 42.0), (h2_6701 + 16.0), 32, 70, 50, 90, f1_6693);
        }
        if (f2_6694 > 0.02) {
            self.f_lightAt_910_0(&S_6653, (h1_6700 + 8.0), (h2_6701 + 22.0), 34, 70, 50, 90, f2_6694);
        }
        if (w_6656.get(10) > 0.3) {
            self.f_thread_925(&S_6653, S_6653.ct_.get(), w_6656.get(10), &P_6663);
        }
        if (S_6653.snow_.get() > 0.01) {
            self.f_mapAdd_909(&S_6653, &hero_6673, &hero_6673.d[13].get(), S_6653.hx_.get(), S_6653.hy_.get(), (214.0 + (41.0 * tD_6660)), (226.0 + (20.0 * tD_6660)), 250.0, (S_6653.snow_.get() * (0.95 - (0.2 * tN_6662))), 0.0, false);
        }
        if (e_6672.get(1) >= 0.0) {
            self.f_jetDraw_923(&S_6653, e_6672.get(1), &P_6663);
        }
        if ((w_6656.get(2) + (0.5 * w_6656.get(11))) > 0.02) {
            self.f_windPass_915(&S_6653, &P_6663, (w_6656.get(2) + (0.5 * w_6656.get(11))));
        }
        if (w_6656.get(6) > 0.01) {
            self.f_curtainPass_914(&S_6653, &P_6663, (w_6656.get(6) * 0.9), true);
        }
        if (((w_6656.get(3) + w_6656.get(4)) + (0.5 * w_6656.get(8))) > 0.02) {
            self.f_veilPass_913(&S_6653, &P_6663, ((w_6656.get(3) * 0.6) + (0.35 * w_6656.get(8))), (w_6656.get(4) * 0.62), t_6666);
        }
        self.f_dustPass_908(&S_6653, &self.g_G_6146.r().d[4].get(), (((-(self.g_G_6146.r().d[4].r().ox_.get())) - (S_6653.cx_.get() * 1.7)) + 1e-7), (((-(self.g_G_6146.r().d[4].r().oy_.get())) + (cy_6675 * 1.6)) + 1e-7), &C2_6686, (ke_6688 * 0.6), (D_6664.emb_.get() * 0.7), (0.05 + (0.25 * w_6656.get(4))), &P_6663, 0.94);
        i_4_9299 = 0;;
        'l4: while (i_4_9299 < 5) {
            self.f_grains_919(&S_6653, i_4_9299, &P_6663, pr_6657.getf(self.g_KIND_6168.at(i_4_9299).w_.get()), pg_6658, first_6659, dt_6665, t_6666, tN_6662);
            i_4_9299 = i_4_9299 + 1;
        }
    }

    fn f_finish_926(&self, S_6615: &R<S6>) {
        let mut B_6616: Ta<f32> = <Ta<f32>>::u();
        let mut F_6617: Ta<u8> = <Ta<u8>>::u();
        let mut i_6618: i64 = 0;
        let mut v_6619: f64 = f64::NAN;
        B_6616 = S_6615.buf_.get();
        F_6617 = self.g_fb_5.clone();
        i_6618 = 0;;
        'l1: while (i_6618 < 24576) {
            v_6619 = B_6616.get(i_6618);;
            F_6617.seti(i_6618, (if (v_6619 < 0.0) { 2 } else { (if (v_6619 > 253.0) { 254 } else { (i32i((i32f(v_6619) & i32i(252))) | i32i(2)) }) }));;
            i_6618 = i_6618 + 1;
        }
    }

    fn f_anon_934(&self, c_6706: &R<S7>, o_6707: &R<S0>) {
        let mut k_6708: R<S10> = <R<S10>>::u();
        let mut S_6709: R<S6> = <R<S6>>::u();
        let mut first_6710: bool = false;
        let mut i_6711: i64 = 0;
        let mut j_6712: i64 = 0;
        let mut q_6713: i64 = 0;
        let mut dt_6714: f64 = f64::NAN;
        let mut pg_6715: i64 = 0;
        let mut w_6716: Ta<f64> = <Ta<f64>>::u();
        let mut pr_6717: Ta<f64> = <Ta<f64>>::u();
        let mut tot_6718: f64 = f64::NAN;
        let mut tD_6719: f64 = f64::NAN;
        let mut tN_6720: f64 = f64::NAN;
        let mut tK_6721: f64 = f64::NAN;
        let mut P_6722: Ta<f32> = <Ta<f32>>::u();
        let mut D_6723: R<S11> = <R<S11>>::u();
        let mut fl_6724: f64 = f64::NAN;
        let mut co_6725: f64 = f64::NAN;
        let mut a_6726: Arr<f64> = <Arr<f64>>::u();
        let mut b_6727: Arr<f64> = <Arr<f64>>::u();
        let mut d_6728: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9305: i64 = 0;
        let mut i_3_9306: i64 = 0;
        let mut q_3_9308: f64 = f64::NAN;
        let mut q_4_9309: f64 = f64::NAN;
        if !self.g_G_6146.get().some() {
            self.f_setup_902();
        }
        k_6708 = self.f_wk_88(&c_6706, &o_6707);
        S_6709 = c_6706.st_.r().ndrift_.get();
        first_6710 = !S_6709.clone().some();
        dt_6714 = k_6708.dt_.get();
        if !S_6709.clone().some() {
            S_6709 = { let t0 = c_6706.st_.get(); let t1 = { let t2: Ta<f32> = Ta::<f32>::new(24576.0); let t3: Ta<f32> = Ta::<f32>::new(8192.0); let t4: Ta<f32> = Ta::<f32>::new(8192.0); let t5: Ta<f32> = Ta::<f32>::new(30.0); let t6: Ta<f64> = Ta::<f64>::new(12.0); let t7: Ta<f64> = Ta::<f64>::new(12.0); let t8: Ta<f64> = Ta::<f64>::new(12.0); let t9: Ta<f64> = Ta::<f64>::new(3.0); let t10: Ta<f64> = (Ta::<f64>::new(6.0)).fill(-1.0, f64::NAN, f64::NAN); let t11: Ta<f64> = Ta::<f64>::new(6.0); let t12: Ta<f64> = Ta::<f64>::new(12.0); let t13: Ta<f64> = Ta::<f64>::new(12.0); let t14: Ta<f64> = Ta::<f64>::new(12.0); let t15: Arr<Arr<R<S20>>> = Arr::<Arr<R<S20>>>::of(vec![<Arr<R<S20>>>::u(), <Arr<R<S20>>>::u(), <Arr<R<S20>>>::u(), <Arr<R<S20>>>::u(), <Arr<R<S20>>>::u()]); let t16: Arr<R<S21>> = Arr::<R<S21>>::of(vec![]); let t17: R<S11> = R::new(S11 { disc_: Cell::new(f64::NAN), core_: Cell::new(f64::NAN), emb_: Cell::new(f64::NAN), gas_: Cell::new(f64::NAN), reach_: Cell::new(f64::NAN), hz0_: Cell::new(f64::NAN), hz1_: Cell::new(f64::NAN), hz2_: Cell::new(f64::NAN), key_: Cell::new(f64::NAN), clu_: Cell::new(f64::NAN), fil_: Cell::new(f64::NAN), echo_: Cell::new(f64::NAN), stars_: Cell::new(f64::NAN) }); let t18: Arr<R<S22>> = (self.f_mkStars_623(74, 64, 31)).filter(|b0_: R<S22>, b1_: i64| -> bool { let mut q_6729: R<S22> = b0_;         return (self.g_G_6146.r().r_.r().getf(((q_6729.y_.get() * 128.0) + q_6729.x_.get())) > 27.0);
 }); let t19: f64 = k_6708.el_.get(); let t20: f64 = 0.01; let t21: f64 = 0.13; let t22: f64 = 0.01; let t23: f64 = 0.01; let t24: f64 = 0.01; let t25: f64 = 0.01; let t26: f64 = 0.01; let t27: f64 = 5.2; let t28: Ta<f32> = Ta::<f32>::new(192.0); let t29: Ta<f64> = Ta::<f64>::from(&Arr::of([-99.0, -99.0].to_vec())); let t30: f64 = 0.01; let t31: f64 = 0.01; let t32: f64 = 1e-9; let t33: f64 = 5.01; let t34: f64 = 0.0; let t35: f64 = -1.0; let t36: f64 = 99.0; R::new(S6 { buf_: JC::new(t2), fi_: JC::new(t3), sh_: JC::new(t4), P_: JC::new(t5), w_: JC::new(t6), v_: JC::new(t7), pr_: JC::new(t8), fl_: JC::new(t9), ev_: JC::new(t10), rc_: JC::new(t11), cf_: JC::new(t12), ch_: JC::new(t13), cn_: JC::new(t14), gr_: JC::new(t15), cl_: JC::new(t16), D_: JC::new(t17), star_: JC::new(t18), el_: Cell::new(t19), t_: Cell::new(t20), ph_: Cell::new(t21), g3_: Cell::new(t22), g4_: Cell::new(t23), vd_: Cell::new(t24), cd_: Cell::new(t25), cs_: Cell::new(t26), cw_: Cell::new(t27), tb_: JC::new(t28), px_: JC::new(t29), sf_: Cell::new(t30), ct_: Cell::new(t31), snow_: Cell::new(t32), et_: Cell::new(t33), en_: Cell::new(t34), sc_: Cell::new(t35), since_: Cell::new(t36), cx_: Cell::new(f64::NAN), hx_: Cell::new(f64::NAN), hy_: Cell::new(f64::NAN), cv_: JC::new(<Ta<f32>>::u()), shOn_: Cell::new(f64::NAN), shz_: Cell::new(f64::NAN) }) }; t0.ndrift_.set(t1.clone()); t1 };;
        }
        pg_6715 = (if ((o_6707.page_.get().some() && ({ let x_ = o_6707.page_.get(); self.g_ORD_6140.index_by(|y| *y == x_) } >= 0)) && ((self.g_W3SK_304.dg(o_6707.page_.get())).wx_.get() == k_6708.wx_.get())) { { let x_ = o_6707.page_.get(); self.g_ORD_6140.index_by(|y| *y == x_) } } else { (if k_6708.storm_.get() { 11 } else { (if k_6708.snow_.get() { 9 } else { (if k_6708.rain_.get() { 5 } else { (if (k_6708.wind_.get() > 20.0) { 2 } else { (if (k_6708.wx_.get() == Sym(158)) { 3 } else { 0 }) }) }) }) }) });
        if first_6710 {
            S_6709.v_.r().seti(pg_6715, 1);;
            S_6709.pr_.r().seti(pg_6715, 1);;
            S_6709.sc_.set((pg_6715 as f64));;
            S_6709.snow_.set((if (pg_6715 == 9) { 1.0 } else { (if (pg_6715 == 8) { 0.42 } else { 0.0 }) }));;
        }
        if (S_6709.sc_.get() != (pg_6715 as f64)) {
            S_6709.sc_.set((pg_6715 as f64));;
            S_6709.since_.set(0.0);;
            if (pg_6715 == 10) {
                S_6709.ct_.set(14.9);;
            }
            if (pg_6715 == 11) {
                S_6709.sf_.set(6.0);;
            }
        }
        {  let t37 = S_6709.since_.get(); let t38 = (t37 + dt_6714); S_6709.since_.set(t38);  };
        {  let t39 = S_6709.el_.get(); let t40 = (t39 + self.f_clamp_2((k_6708.el_.get() - S_6709.el_.get()), ((-0.06) * dt_6714), (0.06 * dt_6714))); S_6709.el_.set(t40);  };
        w_6716 = S_6709.w_.get();
        pr_6717 = S_6709.pr_.get();
        tot_6718 = 0.0;
        i_6711 = 0;;
        'l1: while (i_6711 < 12) {
            q_6713 = (if (i_6711 == pg_6715) { 1 } else { (-1) });;
            { let t41 = S_6709.v_.get(); let t42 = i_6711; let t43 = self.f_clamp_2((S_6709.v_.r().get(i_6711) + (((q_6713 as f64) * dt_6714) / 10.0)), 0.0, 1.0); t41.set(t42, t43); };
            if ((q_6713 < 0) || (S_6709.since_.get() > 3.0)) {
                { let t44 = i_6711; let t45 = self.f_clamp_2((pr_6717.get(i_6711) + (((q_6713 as f64) * dt_6714) / ((if (q_6713 > 0) { 9 } else { 5 }) as f64))), 0.0, 1.0); pr_6717.set(t44, t45); };
            }
            { let t46 = i_6711; let t47 = self.f_smooth01_150_1(S_6709.v_.r().get(i_6711), 0, 1); w_6716.set(t46, t47); };
            tot_6718 = (tot_6718 + w_6716.get(i_6711));;
            i_6711 = i_6711 + 1;
        }
        i_2_9305 = 0;;
        'l2: while (i_2_9305 < 12) {
            { let t48 = i_2_9305; let t49 = w_6716.get(t48); let t50 = (t49 / tot_6718); w_6716.set(t48, t50);  };
            i_2_9305 = i_2_9305 + 1;
        }
        q_3_9308 = (if (pg_6715 == 9) { 1.0 } else { (if (pg_6715 == 8) { 0.42 } else { 0.0 }) });;
        if (S_6709.since_.get() > 5.0) {
            {  let t51 = S_6709.snow_.get(); let t52 = (t51 + self.f_clamp_2((q_3_9308 - S_6709.snow_.get()), ((-dt_6714) / 12.0), (dt_6714 / 13.0))); S_6709.snow_.set(t52);  };
        } else {
            if ((pg_6715 != 9) && (pg_6715 != 8)) {
                {  let t53 = S_6709.snow_.get(); let t54 = (t53 + self.f_clamp_2((q_3_9308 - S_6709.snow_.get()), ((-dt_6714) / 14.0), 0.0)); S_6709.snow_.set(t54);  };
            }
        }
        tD_6719 = self.f_clamp_2(((S_6709.el_.get() - 0.12) / 0.6), 0.0, 1.0);
        tN_6720 = self.f_clamp_2(((0.12 - S_6709.el_.get()) / 0.57), 0.0, 1.0);
        tK_6721 = ((1.0 - tD_6719) - tN_6720);
        P_6722 = S_6709.P_.get();
        D_6723 = S_6709.D_.get();
        let _ = P_6722.fill(0.0, f64::NAN, f64::NAN);
        {  let t55 = {  let t56 = {  let t57 = {  let t58 = {  let t59 = {  let t60 = {  let t61 = {  let t62 = 1e-9; D_6723.hz2_.set(t62); t62 }; D_6723.hz1_.set(t61); t61 }; D_6723.hz0_.set(t60); t60 }; D_6723.reach_.set(t59); t59 }; D_6723.gas_.set(t58); t58 }; D_6723.emb_.set(t57); t57 }; D_6723.core_.set(t56); t56 }; D_6723.disc_.set(t55); };
        fl_6724 = 1e-9;
        co_6725 = 1e-9;
        i_3_9306 = 0;;
        'l3: while (i_3_9306 < 12) {
            'c3: {
                q_4_9309 = w_6716.get(i_3_9306);;
                if (q_4_9309 < 0.0005) {
                    break 'c3;
                }
                a_6726 = self.g_P36_6156.at(i_3_9306).get(0);
                b_6727 = self.g_P36_6156.at(i_3_9306).get(1);
                d_6728 = self.g_P36_6156.at(i_3_9306).get(2);
                j_6712 = 0;;
                'l4: while (j_6712 < 30) {
                    { let t63 = j_6712; let t64 = P_6722.get(t63); let t65 = (t64 + (q_4_9309 * (((a_6726.get(j_6712) * tD_6719) + (b_6727.get(j_6712) * tK_6721)) + (d_6728.get(j_6712) * tN_6720)))); P_6722.set(t63, t65);  };
                    j_6712 = j_6712 + 1;
                }
                fl_6724 = (fl_6724 + (q_4_9309 * self.g_FLOW_6148.get(i_3_9306)));;
                co_6725 = (co_6725 + (q_4_9309 * (((self.g_CORE_6150.at(i_3_9306)[0] * tD_6719) + (self.g_CORE_6150.at(i_3_9306)[1] * tK_6721)) + (self.g_CORE_6150.at(i_3_9306)[2] * tN_6720))));;
                {  let t66 = D_6723.emb_.get(); let t67 = (t66 + ((q_4_9309 * self.g_EMB_6152.get(i_3_9306)) * tK_6721)); D_6723.emb_.set(t67);  };
                {  let t68 = D_6723.gas_.get(); let t69 = (t68 + (q_4_9309 * self.g_GAS_6153.get(i_3_9306))); D_6723.gas_.set(t69);  };
                {  let t70 = D_6723.disc_.get(); let t71 = (t70 + (q_4_9309 * self.g_DISC_6151.get(i_3_9306))); D_6723.disc_.set(t71);  };
                {  let t72 = D_6723.reach_.get(); let t73 = (t72 + (q_4_9309 * self.g_REACH_6149.get(i_3_9306))); D_6723.reach_.set(t73);  };
                {  let t74 = D_6723.hz0_.get(); let t75 = (t74 + (q_4_9309 * self.g_HAZE_6154.at(i_3_9306)[0])); D_6723.hz0_.set(t75);  };
                {  let t76 = D_6723.hz1_.get(); let t77 = (t76 + (q_4_9309 * self.g_HAZE_6154.at(i_3_9306)[1])); D_6723.hz1_.set(t77);  };
                {  let t78 = D_6723.hz2_.get(); let t79 = (t78 + (q_4_9309 * self.g_HAZE_6154.at(i_3_9306)[2])); D_6723.hz2_.set(t79);  };
            }
            i_3_9306 = i_3_9306 + 1;
        }
        {  let t80 = (self.f_clamp_2((co_6725 * 1.05), 0.0, 1.1) * ((tD_6719 + (0.85 * tN_6720)) + (0.7 * tK_6721))); D_6723.key_.set(t80); };
        D_6723.core_.set((co_6725 * 0.92));;
        {  let t81 = self.f_clamp_2((co_6725 * 1.05), 0.0, 1.05); D_6723.clu_.set(t81); };
        D_6723.fil_.set((0.5 + (0.3 * tN_6720)));;
        D_6723.echo_.set((1.0 - (0.7 * (w_6716.get(3) + w_6716.get(4)))));;
        {  let t82 = ((((0.75 * tD_6719) + (0.85 * tK_6721)) + tN_6720) * self.f_clamp_2(((((1.0 - (1.3 * D_6723.hz0_.get())) - (0.5 * w_6716.get(5))) - (0.6 * w_6716.get(6))) - (0.8 * w_6716.get(8))), 0.0, 1.0)); D_6723.stars_.set(t82); };
        {  let t83 = D_6723.gas_.get(); let t84 = (t83 * (1.0 + (0.04 * m::sin((S_6709.t_.get() * 0.55))))); D_6723.gas_.set(t84);  };
        {  let t85 = S_6709.t_.get(); let t86 = (t85 + dt_6714); S_6709.t_.set(t86);  };
        {  let t87 = S_6709.ph_.get(); let t88 = (t87 + ((dt_6714 * 0.075) * (0.5 + (0.5 * fl_6724)))); S_6709.ph_.set(t88);  };
        if (S_6709.ph_.get() > 1000.0) {
            {  let t89 = S_6709.ph_.get(); let t90 = (t89 - 1000.0); S_6709.ph_.set(t90);  };
        }
        {  let t91 = S_6709.g3_.get(); let t92 = (t91 + ((dt_6714 * 5.0) * fl_6724)); S_6709.g3_.set(t92);  };
        if (S_6709.g3_.get() > 6400.0) {
            {  let t93 = S_6709.g3_.get(); let t94 = (t93 - 6400.0); S_6709.g3_.set(t94);  };
        }
        {  let t95 = S_6709.g4_.get(); let t96 = (t95 + (dt_6714 * 26.0)); S_6709.g4_.set(t96);  };
        if (S_6709.g4_.get() > 6400.0) {
            {  let t97 = S_6709.g4_.get(); let t98 = (t97 - 6400.0); S_6709.g4_.set(t98);  };
        }
        {  let t99 = S_6709.vd_.get(); let t100 = (t99 + (dt_6714 * 3.2)); S_6709.vd_.set(t100);  };
        {  let t101 = S_6709.cd_.get(); let t102 = (t101 + (dt_6714 * 24.0)); S_6709.cd_.set(t102);  };
        if (S_6709.cd_.get() > (6400.0 / 0.6)) {
            {  let t103 = S_6709.cd_.get(); let t104 = (t103 - (6400.0 / 0.6)); S_6709.cd_.set(t104);  };
        }
        {  let t105 = S_6709.cs_.get(); let t106 = (t105 + dt_6714); S_6709.cs_.set(t106);  };
        {  let t107 = S_6709.sf_.get(); let t108 = (t107 + dt_6714); S_6709.sf_.set(t108);  };
        {  let t109 = S_6709.ct_.get(); let t110 = (t109 + dt_6714); S_6709.ct_.set(t110);  };
        self.f_evLife_920(&S_6709, dt_6714);
        self.f_scene_931(&S_6709, &c_6706, &k_6708, &w_6716, &pr_6717, pg_6715, first_6710, tD_6719, tK_6721, tN_6720);
        self.g_WFLOOR_300.set((((0.3 * tD_6719) + (0.2 * tK_6721)) + (0.1 * tN_6720)));;
        self.f_finish_926(&S_6709);
    }

    fn f___frame_937(&self, op_6731: f64, t_6732: f64, dt_6733: f64, tod_6734: Sym, wx_6735: Sym, wind_6736: f64, page_6737: Sym, haze_6738: f64, lights_6739: bool, k_6740: f64, tt_6741: f64, p_6742: f64) {
        let mut o_6743: R<S0> = <R<S0>>::u();
        let mut a_6744: R<S1> = <R<S1>>::u();
        let mut q_6745: R<S2> = <R<S2>>::u();
        let mut q_2_9314: R<S2> = <R<S2>>::u();
        let mut q_4_9316: R<S2> = <R<S2>>::u();
        let mut a_2_9317: R<S1> = <R<S1>>::u();
        let mut a_3_9318: R<S1> = <R<S1>>::u();
        let mut a_4_9319: R<S1> = <R<S1>>::u();
        if (op_6731 == 9.0) {
            self.g___c_308.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S5>>::u()), ndrift_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_6743 = R::new(S0 { tod_: Cell::new(tod_6734), wx_: Cell::new(wx_6735), wind_: Cell::new(wind_6736), haze_: Cell::new(haze_6738), lights_: Cell::new(lights_6739), future_: Cell::new(wx_6735), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6737) });
        self.g___c_308.t_.set(t_6732);;
        self.g___c_308.dt_.set(dt_6733);;
        if (op_6731 == 1.0) {
            q_6745 = self.f_evCtx_154(&o_6743, &self.g___c_308);;
            a_6744 = R::new(S1 { d_: JC::new(self.g___evd_312.getf(k_6740)), t0_: Cell::new(t_6732), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6741), skip_: Cell::new(false) });;
            self.g___c_308.st_.r().ev_.r().act_.set(a_6744.clone());;
            if (a_6744.d_.r().start_.get()).some() {
                self.call0((a_6744.d_.r().start_.get()), &a_6744.clone(), &q_6745.clone(), &self.g___c_308.clone());
            }
            self.g___skip_310.set(a_6744.skip_.get());;
            self.g___dur_311.set(a_6744.dur_.get());;
            if a_6744.skip_.get() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6731 == 2.0) {
            a_2_9317 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_2_9317.clone().some() {
                a_2_9317.tt_.set(tt_6741);;
                a_2_9317.p_.set(p_6742);;
                if (a_2_9317.d_.r().draw_.get()).some() {
                    q_2_9314 = self.f_evCtx_154(&o_6743, &self.g___c_308);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call1((a_2_9317.d_.r().draw_.get()), &a_2_9317.clone(), &q_2_9314.clone(), &self.g___c_308.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6731 == 3.0) {
            a_3_9318 = self.g___c_308.st_.r().ev_.r().act_.get();;
            if a_3_9318.clone().some() {
                self.g___c_308.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9318.d_.r().end_.get()).some() {
                    q_4_9316 = self.f_evCtx_154(&o_6743, &self.g___c_308);;
                    self.call2((a_3_9318.d_.r().end_.get()), &a_3_9318.clone(), &q_4_9316.clone(), &self.g___c_308.clone());
                }
            }
            return;
        }
        a_4_9319 = self.g___c_308.st_.r().ev_.r().act_.get();;
        if a_4_9319.clone().some() {
            a_4_9319.tt_.set(tt_6741);;
            a_4_9319.p_.set(p_6742);;
        }
        self.g_WFLOOR_300.set(1.0);;
        self.f_noClip_19();
        self.f_anon_934(&self.g___c_308, &o_6743);
        self.f_noClip_19();
    }

    fn call0(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn f_px_20(&self, x_367: i64, y_368: i64, c_369: [f64; 3], a_370: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_371: i64 = 0;
        let mut x_2_6799: i64 = 0;
        let mut y_2_6800: i64 = 0;
        let mut c_2_6801: [f64; 3] = <[f64; 3]>::u();
        x_2_6799 = x_367;;
        y_2_6800 = y_368;;
        if (((((x_2_6799 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6799 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6800 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6800 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6801 = self.f_C_1(c_369);;
        i_371 = (((y_2_6800 * 128) + x_2_6799) * 3);
        if (a_370.is_nan() || (a_370 >= 1.0)) {
            l_g_fb_5.set(i_371, c_2_6801[0]);;
            l_g_fb_5.set((i_371 + 1), c_2_6801[1]);;
            l_g_fb_5.set((i_371 + 2), c_2_6801[2]);;
        } else {
            if (a_370 > 0.0) {
                l_g_fb_5.seti(i_371, (i32f((((l_g_fb_5.geti(i_371) as f64) + ((c_2_6801[0] - (l_g_fb_5.geti(i_371) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 1), (i32f((((l_g_fb_5.geti((i_371 + 1)) as f64) + ((c_2_6801[1] - (l_g_fb_5.geti((i_371 + 1)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_371 + 2), (i32f((((l_g_fb_5.geti((i_371 + 2)) as f64) + ((c_2_6801[2] - (l_g_fb_5.geti((i_371 + 2)) as f64)) * a_370)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_ep_141(&self, x_1316: f64, y_1317: f64, col_1318: [f64; 3], a_1319: f64) {
        let l_g_ZONE_130 = self.g_ZONE_130.sl();
        let mut a_1319 = a_1319;
        let mut x_2_7196: i64 = 0;
        let mut y_2_7197: i64 = 0;
        x_2_7196 = i64f(m::floor(x_1316));;
        y_2_7197 = i64f(m::floor(y_1317));;
        if ((((x_2_7196 < 0) || (y_2_7197 < 0)) || (x_2_7196 >= 128)) || (y_2_7197 >= 64)) {
            return;
        }
        if (l_g_ZONE_130.geti(((y_2_7197 * 128) + x_2_7196)) != 0) {
            a_1319 = ((if a_1319.is_nan() { 1.0 } else { a_1319 }) * 0.5);;
        }
        self.f_px_20(x_2_7196, y_2_7197, col_1318, a_1319);
    }

    fn f_anon_933(&self, e_6703: &R<S1>) {
        let mut x_6704: f64 = f64::NAN;
        let mut y_6705: f64 = f64::NAN;
        x_6704 = (134.0 - (e_6703.p_.get() * 142.0));
        y_6705 = (30.0 - (e_6703.p_.get() * 6.0));
        self.f_ep_141(x_6704, y_6705, [223.0, 230.0, 244.0], 1.0);
        self.f_ep_141((x_6704 + 1.0), y_6705, [136.0, 144.0, 168.0], 1.0);
        self.f_ep_141((x_6704 + 2.0), y_6705, [92.0, 100.0, 132.0], 1.0);
        if (m::sin((e_6703.p_.get() * 80.0)) > 0.3) {
            self.f_ep_141(x_6704, (y_6705 - 1.0), [255.0, 208.0, 112.0], 0.9);
        }
    }

    fn call1(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {
            933 => { self.f_anon_933(a0_); },
            _ => undef_fn(f_),
        }
    }

    fn call2(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S7>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }

    fn call3(&self, f_: u16, a0_: f64, a1_: f64) -> f64 {
        match f_ {
            65005 => m::sin(a0_),
            _ => undef_fn(f_),
        }
    }

    fn call4(&self, f_: u16, a0_: f64, a1_: f64) -> f64 {
        match f_ {
            65006 => m::cos(a0_),
            _ => undef_fn(f_),
        }
    }
}
