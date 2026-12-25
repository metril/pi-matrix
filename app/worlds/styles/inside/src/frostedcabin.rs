// Converted from the JS world "frostedcabin" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("frostedcabin.bin");
static BLOBS: [&[u8]; 13] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    fcab_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), fcab_: Ld::ld(r) } } }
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
    q_: JC<Ta<f64>>,
    L_: JC<Arr<Ta<f64>>>,
    pg_: Cell<Sym>,
    cl_: JC<Arr<R<S13>>>,
    dk_: JC<Arr<R<S14>>>,
    vi_: JC<R<S15>>,
    hh_: JC<Arr<R<S13>>>,
    climb_: Cell<f64>,
    pud_: Cell<f64>,
    dr_: Cell<f64>,
    wv_: Cell<f64>,
    sf_: Cell<f64>,
    tw_: Cell<f64>,
    rk_: Cell<f64>,
    rv_: Cell<f64>,
    sl_: Cell<f64>,
    sfr_: JC<R<S16>>,
    stw_: Cell<f64>,
    dfa_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { q_: Ld::ld(r), L_: Ld::ld(r), pg_: Ld::ld(r), cl_: Ld::ld(r), dk_: Ld::ld(r), vi_: Ld::ld(r), hh_: Ld::ld(r), climb_: Ld::ld(r), pud_: Ld::ld(r), dr_: Ld::ld(r), wv_: Ld::ld(r), sf_: Ld::ld(r), tw_: Ld::ld(r), rk_: Ld::ld(r), rv_: Ld::ld(r), sl_: Ld::ld(r), sfr_: Ld::ld(r), stw_: Ld::ld(r), dfa_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S28>>,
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
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S10 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S11 {
    /// day dusk night
    d: [JC<R<S10>>; 3],
    x: Extra<R<S10>>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S11: [Sym; 3] = [Sym(252), Sym(136), Sym(135)];
#[inline] fn K_S11_(k: Sym) -> Option<usize> { match k.0 { 252 => Some(0), 136 => Some(1), 135 => Some(2), _ => None } }
impl S11 {
    fn dg(&self, k: Sym) -> R<S10> { match K_S11_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S10>) { match K_S11_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S12 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S13 {
    x_: Cell<f64>,
    in__: Cell<f64>,
    p_: Cell<f64>,
    on_: Cell<bool>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { x_: Ld::ld(r), in__: Ld::ld(r), p_: Ld::ld(r), on_: Ld::ld(r) } } }
pub struct S14 {
    x_: Cell<f64>,
    d_: Cell<f64>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { x_: Ld::ld(r), d_: Ld::ld(r) } } }
pub struct S15 {
    k_: Cell<Sym>,
    x_: Cell<f64>,
    d_: Cell<f64>,
    on_: Cell<f64>,
    w_: Cell<f64>,
    m_: Cell<f64>,
    u_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { k_: Ld::ld(r), x_: Ld::ld(r), d_: Ld::ld(r), on_: Ld::ld(r), w_: Ld::ld(r), m_: Ld::ld(r), u_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S16 {
    m_: JC<R<S23>>,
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
    /// clear partly windy cloudy fog rain downpour hail sleet snow lightning storm
    d: [Cell<Sym>; 12],
    x: Extra<Sym>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 12] = [Sym(133), Sym(253), Sym(254), Sym(255), Sym(256), Sym(132), Sym(257), Sym(258), Sym(259), Sym(131), Sym(260), Sym(130)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 133 => Some(0), 253 => Some(1), 254 => Some(2), 255 => Some(3), 256 => Some(4), 132 => Some(5), 257 => Some(6), 258 => Some(7), 259 => Some(8), 131 => Some(9), 260 => Some(10), 130 => Some(11), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> Sym { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    /// C0 C1 C2 P0 P1 P2 W0 W1 W2 O0 O1 O2 F0 F1 F2 R0 R1 R2 D0 D1 D2 H0 H1 H2 E0 E1 E2 N0 N1 N2 G0 G1 G2 S0 S1 S2
    d: [Cell<Sym>; 36],
    x: Extra<Sym>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 36] = [Sym(261), Sym(163), Sym(137), Sym(262), Sym(145), Sym(150), Sym(263), Sym(264), Sym(265), Sym(266), Sym(144), Sym(267), Sym(268), Sym(269), Sym(270), Sym(271), Sym(272), Sym(273), Sym(274), Sym(168), Sym(170), Sym(275), Sym(276), Sym(277), Sym(278), Sym(279), Sym(280), Sym(147), Sym(148), Sym(149), Sym(281), Sym(282), Sym(283), Sym(284), Sym(285), Sym(286)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 261 => Some(0), 163 => Some(1), 137 => Some(2), 262 => Some(3), 145 => Some(4), 150 => Some(5), 263 => Some(6), 264 => Some(7), 265 => Some(8), 266 => Some(9), 144 => Some(10), 267 => Some(11), 268 => Some(12), 269 => Some(13), 270 => Some(14), 271 => Some(15), 272 => Some(16), 273 => Some(17), 274 => Some(18), 168 => Some(19), 170 => Some(20), 275 => Some(21), 276 => Some(22), 277 => Some(23), 278 => Some(24), 279 => Some(25), 280 => Some(26), 147 => Some(27), 148 => Some(28), 149 => Some(29), 281 => Some(30), 282 => Some(31), 283 => Some(32), 284 => Some(33), 285 => Some(34), 286 => Some(35), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> Sym { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Sym) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    /// C P W O F R D H E N G S
    d: [JC<Arr<f64>>; 12],
    x: Extra<Arr<f64>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 12] = [Sym(69), Sym(82), Sym(89), Sym(81), Sym(72), Sym(84), Sym(70), Sym(74), Sym(71), Sym(80), Sym(73), Sym(85)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 69 => Some(0), 82 => Some(1), 89 => Some(2), 81 => Some(3), 72 => Some(4), 84 => Some(5), 70 => Some(6), 74 => Some(7), 71 => Some(8), 80 => Some(9), 73 => Some(10), 85 => Some(11), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    page_: Cell<Sym>,
    pg_: Cell<Sym>,
    tn_: Cell<f64>,
    g_: JC<Ta<f64>>,
    s0_: JC<Arr<f64>>,
    s1_: JC<Arr<f64>>,
    ld_: JC<Arr<f64>>,
    lr_: JC<Arr<f64>>,
    bm_: JC<Arr<f64>>,
    wt_: JC<Arr<f64>>,
    mO_: JC<NMap<Arr<f64>>>,
    du_: Cell<f64>,
    ni_: Cell<f64>,
    lamp_: Cell<f64>,
    pw_: Cell<f64>,
    au_: Cell<f64>,
    moon_: Cell<f64>,
    tw_: Cell<f64>,
    fl_: Cell<f64>,
    fx_: Cell<f64>,
    gu_: Cell<f64>,
    bend_: Cell<f64>,
    size_: Cell<f64>,
    fire_: Cell<f64>,
    warm_: Cell<f64>,
    slip_: Cell<f64>,
    drip_: Cell<f64>,
    rock_: Cell<f64>,
    FC_: JC<Arr<[f64; 3]>>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { page_: Ld::ld(r), pg_: Ld::ld(r), tn_: Ld::ld(r), g_: Ld::ld(r), s0_: Ld::ld(r), s1_: Ld::ld(r), ld_: Ld::ld(r), lr_: Ld::ld(r), bm_: Ld::ld(r), wt_: Ld::ld(r), mO_: Ld::ld(r), du_: Ld::ld(r), ni_: Ld::ld(r), lamp_: Ld::ld(r), pw_: Ld::ld(r), au_: Ld::ld(r), moon_: Ld::ld(r), tw_: Ld::ld(r), fl_: Ld::ld(r), fx_: Ld::ld(r), gu_: Ld::ld(r), bend_: Ld::ld(r), size_: Ld::ld(r), fire_: Ld::ld(r), warm_: Ld::ld(r), slip_: Ld::ld(r), drip_: Ld::ld(r), rock_: Ld::ld(r), FC_: Ld::ld(r) } } }
pub struct S21 {
    /// O0 F0 R0 D0 E0 N0 S0 G0 C1 P1 W1 O1 F1 R1 D1 H1 E1 N1 G1 S1 C2 P2 W2 O2 F2 R2 D2 H2 E2 N2 G2 S2
    d: [Cell<f64>; 32],
    x: Extra<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S21: [Sym; 32] = [Sym(266), Sym(268), Sym(271), Sym(274), Sym(278), Sym(147), Sym(284), Sym(281), Sym(163), Sym(145), Sym(264), Sym(144), Sym(269), Sym(272), Sym(168), Sym(276), Sym(279), Sym(148), Sym(282), Sym(285), Sym(137), Sym(150), Sym(265), Sym(267), Sym(270), Sym(273), Sym(170), Sym(277), Sym(280), Sym(149), Sym(283), Sym(286)];
#[inline] fn K_S21_(k: Sym) -> Option<usize> { match k.0 { 266 => Some(0), 268 => Some(1), 271 => Some(2), 274 => Some(3), 278 => Some(4), 147 => Some(5), 284 => Some(6), 281 => Some(7), 163 => Some(8), 145 => Some(9), 264 => Some(10), 144 => Some(11), 269 => Some(12), 272 => Some(13), 168 => Some(14), 276 => Some(15), 279 => Some(16), 148 => Some(17), 282 => Some(18), 285 => Some(19), 137 => Some(20), 150 => Some(21), 265 => Some(22), 267 => Some(23), 270 => Some(24), 273 => Some(25), 170 => Some(26), 277 => Some(27), 280 => Some(28), 149 => Some(29), 283 => Some(30), 286 => Some(31), _ => None } }
impl S21 {
    fn dg(&self, k: Sym) -> f64 { match K_S21_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S21_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S22 {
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
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S23 {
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
    en_: JC<Arr<R<S24>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S24 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S25 {
    _0_: JC<Arr<Sym>>,
    _1_: Cell<Sym>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S26 {
    /// m D a e f w n
    d: [JC<Arr<f64>>; 7],
    x: Extra<Arr<f64>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 7] = [Sym(111), Sym(70), Sym(99), Sym(103), Sym(104), Sym(121), Sym(112)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 111 => Some(0), 70 => Some(1), 99 => Some(2), 103 => Some(3), 104 => Some(4), 121 => Some(5), 112 => Some(6), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
    p_: JC<Arr<f64>>,
    c_: JC<Arr<f64>>,
    w_: JC<Arr<f64>>,
    a_: JC<Arr<f64>>,
    f_: JC<Arr<f64>>,
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 { p_: Ld::ld(r), c_: Ld::ld(r), w_: Ld::ld(r), a_: Ld::ld(r), f_: Ld::ld(r) } } }
pub struct S28 {
}
impl Ld for S28 { fn ld(r: &mut Rd) -> Self { let _ = &r; S28 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_hc_7: NMap<[f64; 3]>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S11>,
    g_SKY_KEYS_85: Arr<R<S12>>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___c_310: R<S7>,
    g_DATA_3700: Arr<R<S2>>,
    g_MAPS_3705: Arr<R<S1>>,
    g_NZ_3706: Ta<f32>,
    g_C64_3707: Sym,
    g_RAMP_3709: Arr<Arr<[f64; 3]>>,
    g_GAP_3710: Arr<f64>,
    g_BLT_3711: Arr<f64>,
    g_PUL_3712: Arr<Arr<[f64; 2]>>,
    g_NT_6284: Ta<f32>,
    g_ni_6285: Cell<f64>,
    g_PAL_6291: R<S18>,
    g_GR_6292: R<S19>,
    g_RATE_6311: Arr<f64>,
    g_PN_6312: NMap<Arr<f64>>,
    g_TT_6314: Cell<f64>,
    g_DT_6315: Cell<f64>,
    g_FIRST_6316: Cell<bool>,
    g_ST_6317: JC<R<S6>>,
    g_G_6318: JC<R<S20>>,
    g_RDG_6321: Arr<[f64; 2]>,
    g_MT_6322: JC<Ta<u8>>,
    g_SNP_6324: JC<Ta<f32>>,
    g_FERN_6326: JC<Ta<f32>>,
    g_FTONE_6327: JC<Ta<u8>>,
    g_MELT_6328: JC<Ta<f32>>,
    g_MIST_6329: JC<Ta<f32>>,
    g_CLN_6330: JC<Ta<f32>>,
    g_TON_6331: JC<Ta<f32>>,
    g_PX_6334: Arr<[f64; 2]>,
    g_PY_6335: Arr<[f64; 2]>,
    g_CLD_6341: Arr<R<S25>>,
    g_AUR_6346: Ta<f32>,
    g_CRK_6358: Arr<Arr<[f64; 2]>>,
    g_BRN_6359: Arr<[f64; 3]>,
    g_TIER_6366: JC<Arr<[f64; 3]>>,
    g_FOXS_6370: Arr<Sym>,
    g_ELK_6371: Arr<Sym>,
    g_PLU_6377: Arr<[f64; 3]>,
    g_LINE_6383: Ta<f32>,
    g_TRK_6387: Ta<f32>,
    g_ROOM_6393: JC<R<S27>>,
    g_STO_6395: Arr<Arr<f64>>,
    g_BKS_6396: Arr<Arr<f64>>,
    g_LT_6407: JC<Arr<f64>>,
    g_LAMP_6424: R<S21>,
    g_KEY_6425: R<S17>,
}
impl Core for W {
    const ID: &'static str = "frostedcabin";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_hc_7: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___c_310: Ld::ld(r), g_DATA_3700: Ld::ld(r), g_MAPS_3705: Ld::ld(r), g_NZ_3706: Ld::ld(r), g_C64_3707: Ld::ld(r), g_RAMP_3709: Ld::ld(r), g_GAP_3710: Ld::ld(r), g_BLT_3711: Ld::ld(r), g_PUL_3712: Ld::ld(r), g_NT_6284: Ld::ld(r), g_ni_6285: Ld::ld(r), g_PAL_6291: Ld::ld(r), g_GR_6292: Ld::ld(r), g_RATE_6311: Ld::ld(r), g_PN_6312: Ld::ld(r), g_TT_6314: Ld::ld(r), g_DT_6315: Ld::ld(r), g_FIRST_6316: Ld::ld(r), g_ST_6317: Ld::ld(r), g_G_6318: Ld::ld(r), g_RDG_6321: Ld::ld(r), g_MT_6322: Ld::ld(r), g_SNP_6324: Ld::ld(r), g_FERN_6326: Ld::ld(r), g_FTONE_6327: Ld::ld(r), g_MELT_6328: Ld::ld(r), g_MIST_6329: Ld::ld(r), g_CLN_6330: Ld::ld(r), g_TON_6331: Ld::ld(r), g_PX_6334: Ld::ld(r), g_PY_6335: Ld::ld(r), g_CLD_6341: Ld::ld(r), g_AUR_6346: Ld::ld(r), g_CRK_6358: Ld::ld(r), g_BRN_6359: Ld::ld(r), g_TIER_6366: Ld::ld(r), g_FOXS_6370: Ld::ld(r), g_ELK_6371: Ld::ld(r), g_PLU_6377: Ld::ld(r), g_LINE_6383: Ld::ld(r), g_TRK_6387: Ld::ld(r), g_ROOM_6393: Ld::ld(r), g_STO_6395: Ld::ld(r), g_BKS_6396: Ld::ld(r), g_LT_6407: Ld::ld(r), g_LAMP_6424: Ld::ld(r), g_KEY_6425: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_995(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_994(&self) {
        self.g___lateOn_304.set(1);;
        self.call0(self.g___L0_305);
    }

    fn f_bit_593(&self, c_3772: i64, P_3762: &Ta<u16>, rng_3759: &Cell<i64>, code_3760: &Cell<f64>, B_3756: &Arr<f64>, at_3761: &Cell<i64>) -> i64 {
        let mut q_3773: i64 = 0;
        let mut b_3774: i64 = 0;
        let mut r_3775: i64 = 0;
        q_3773 = P_3762.geti(c_3772);
        b_3774 = (i64f(m::floor(((rng_3759.get() as f64) / 2048.0))) * q_3773);
        if (code_3760.get() < (b_3774 as f64)) {
            rng_3759.set(b_3774);;
            P_3762.seti(c_3772, (q_3773 + (i32i((2048 - q_3773)) >> (4 & 31))));;
            r_3775 = 0;;
        } else {
            code_3760.set((code_3760.get() - (b_3774 as f64)));;
            rng_3759.set((rng_3759.get() - b_3774));;
            P_3762.seti(c_3772, (q_3773 - (i32i(q_3773) >> (4 & 31))));;
            r_3775 = 1;;
        }
        'l1: while (rng_3759.get() < 16777216) {
            rng_3759.set((rng_3759.get() * 256));;
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
        }
        return r_3775;
    }

    fn f_sym_594(&self, c_3776: i64, n_3777: i64, P_3762: &Ta<u16>, rng_3759: &Cell<i64>, code_3760: &Cell<f64>, B_3756: &Arr<f64>, at_3761: &Cell<i64>) -> i64 {
        let mut m_3778: i64 = 0;
        let mut i_3779: i64 = 0;
        m_3778 = 1;
        i_3779 = 0;;
        'l1: while (i_3779 < n_3777) {
            m_3778 = (i32i(i32i(i32i(m_3778) << (1 & 31))) | i32i(self.f_bit_593((c_3776 + m_3778), &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761)));;
            i_3779 = i_3779 + 1;
        }
        return (m_3778 - i32i(i32i(1) << (n_3777 & 31)));
    }

    fn f_open_592(&self, n_3750: f64) -> R<S1> {
        let mut s_3751: Sym = Sym(0);
        let mut L_3752: NMap<f64> = <NMap<f64>>::u();
        let mut i_3753: i64 = 0;
        let mut x_3754: i64 = 0;
        let mut y_3755: i64 = 0;
        let mut B_3756: Arr<f64> = <Arr<f64>>::u();
        let mut v_3757: i64 = 0;
        let mut k_3758: i64 = 0;
        let rng_3759 = Cell::new(0);
        let code_3760 = Cell::new(f64::NAN);
        let at_3761 = Cell::new(0);
        let mut P_3762: Ta<u16> = <Ta<u16>>::u();
        let mut A_3763: Ta<u8> = <Ta<u8>>::u();
        let mut H_3764: Ta<u8> = <Ta<u8>>::u();
        let mut U_3765: Ta<u8> = <Ta<u8>>::u();
        let mut l_3766: i64 = 0;
        let mut u_3767: i64 = 0;
        let mut p_3768: i64 = 0;
        let mut a_3769: i64 = 0;
        let mut k_2_8412: i64 = 0;
        let mut k_3_8413: i64 = 0;
        let mut k_4_8414: i64 = 0;
        let mut i_2_8415: i64 = 0;
        let mut i_3_8416: i64 = 0;
        let mut i_4_8417: i64 = 0;
        let mut p_2_8422: i64 = 0;
        if self.g_MAPS_3705.getf(n_3750).some() {
            return self.g_MAPS_3705.getf(n_3750);
        }
        s_3751 = self.g_DATA_3700.atf(n_3750).b_.get();
        L_3752 = <NMap<f64>>::of();
        B_3756 = Arr::<f64>::of(vec![]);
        v_3757 = 0;
        k_3758 = 0;
        rng_3759.set(4294967295);
        code_3760.set(0.0);
        at_3761.set(1);
        P_3762 = (Ta::<u16>::new((i32i(i32i(1) << (15 & 31)) as f64))).fill(1024.0, f64::NAN, f64::NAN);
        A_3763 = Ta::<u8>::new(((148 * 40) as f64));
        H_3764 = Ta::<u8>::new(((148 * 40) as f64));
        U_3765 = Ta::<u8>::new(((148 * 40) as f64));
        i_3753 = 0;;
        'l1: while (i_3753 < 64) {
            L_3752.set((self.st.char_at(self.g_C64_3707, (i_3753 as f64)).0 as f64), (i_3753 as f64));;
            i_3753 = i_3753 + 1;
        }
        i_2_8415 = 0;;
        'l2: while (i_2_8415 < self.st.len(s_3751)) {
            v_3757 = (i32i(i32i(i32i(v_3757) << (6 & 31))) | i32f(L_3752.get((self.st.char_at(s_3751, (i_2_8415 as f64)).0 as f64))));;
            k_3758 = (k_3758 + 6);;
            if (k_3758 >= 8) {
                k_3758 = (k_3758 - 8);;
                let _ = B_3756.push(((i32i((i32i(v_3757) >> (k_3758 & 31))) & i32i(255)) as f64));
                v_3757 = (i32i(v_3757) & i32i((i32i(i32i(1) << (k_3758 & 31)) - 1)));;
            }
            i_2_8415 = i_2_8415 + 1;
        }
        i_3_8416 = 0;;
        'l3: while (i_3_8416 < 4) {
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8416 = i_3_8416 + 1;
        }
        y_3755 = 0;;
        'l4: while (y_3755 < 40) {
            x_3754 = 0;;
            'l5: while (x_3754 < 148) {
                'c5: {
                    i_4_8417 = ((y_3755 * 148) + x_3754);;
                    l_3766 = (if (x_3754 != 0) { (i_4_8417 - 1) } else { (-1) });;
                    u_3767 = (if (y_3755 != 0) { (i_4_8417 - 148) } else { (-1) });;
                    a_3769 = { let t1 = i_4_8417; let t2 = self.f_sym_594((((((if (l_3766 < 0) { 0 } else { A_3763.geti(l_3766) }) * 16) + ((if (u_3767 < 0) { 0 } else { A_3763.geti(u_3767) }) * 4)) + (if ((u_3767 < 0) || (x_3754 == (148 - 1))) { 0 } else { A_3763.geti((u_3767 + 1)) })) * 4), 2, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); A_3763.seti(t1, t2); t2 };;
                    if !(a_3769 != 0) {
                        if (l_3766 >= 0) {
                            H_3764.seti(i_4_8417, H_3764.geti(l_3766));;
                            U_3765.seti(i_4_8417, U_3765.geti(l_3766));;
                        }
                        break 'c5;
                    }
                    p_3768 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { H_3764.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { H_3764.geti(l_3766) } else { (i32i(((H_3764.geti(l_3766) + H_3764.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    k_2_8412 = (if ((l_3766 < 0) || (u_3767 < 0)) { 0 } else { 3.min((H_3764.geti(l_3766) - H_3764.geti(u_3767)).abs()) });;
                    { let t3 = i_4_8417; let t4 = self.f_sym_594((1024 + (((p_3768 * 4) + k_2_8412) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); H_3764.seti(t3, t4); };
                    k_3_8413 = (H_3764.geti(i_4_8417) - p_3768);;
                    k_4_8414 = (if (k_3_8413 < (-1)) { 0 } else { (if (k_3_8413 < 0) { 1 } else { (if (k_3_8413 == 0) { 2 } else { (if (k_3_8413 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8422 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { U_3765.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { U_3765.geti(l_3766) } else { (i32i(((U_3765.geti(l_3766) + U_3765.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8417; let t6 = self.f_sym_594((4096 + (((p_2_8422 * 5) + k_4_8414) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); U_3765.seti(t5, t6); };
                }
                x_3754 = x_3754 + 1;
            }
            y_3755 = y_3755 + 1;
        }
        return { let t7 = n_3750; let t8 = R::new(S1 { A_: JC::new(A_3763.clone()), H_: JC::new(H_3764.clone()), U_: JC::new(U_3765.clone()) }); self.g_MAPS_3705.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4014: i64 = 0;
        i_4014 = 0;
        'l1: while (i_4014 < 11) {
            let _ = self.f_open_592((i_4014 as f64));
            i_4014 = i_4014 + 1;
        }
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2_0(&self, v_321: f64, a_322: i64, b_323: i64) -> f64 {
        return (if (v_321 < (a_322 as f64)) { (a_322 as f64) } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_C_1_0(&self, h_318: [f64; 3]) -> [f64; 3] {
        let mut c_319: f64 = f64::NAN;
        let mut v_320: f64 = f64::NAN;
        return h_318;
    }

    fn f_lin9_6(&self, v_332: f64) -> f64 {
        let mut v_332 = v_332;
        v_332 = (v_332 / 255.0);;
        return (if (v_332 <= 0.04045) { (v_332 / 12.92) } else { m::pow(((v_332 + 0.055) / 1.055), 2.4) });
    }

    fn f_lin_9(&self, v_338: f64) -> f64 {
        let l_g_LIN9_17 = self.g_LIN9_17.sl();
        return (if (((v_338 >= 0.0) && (v_338 <= 255.0)) && (v_338 == (i64f(m::floor(v_338)) as f64))) { l_g_LIN9_17.getf(v_338) } else { self.f_lin9_6(v_338) });
    }

    fn f_toLab_11(&self, c_342: [f64; 3]) -> [f64; 3] {
        let mut r_343: f64 = f64::NAN;
        let mut g_344: f64 = f64::NAN;
        let mut b_345: f64 = f64::NAN;
        let mut l_346: f64 = f64::NAN;
        let mut m_347: f64 = f64::NAN;
        let mut s_348: f64 = f64::NAN;
        let mut c_2_7266: [f64; 3] = <[f64; 3]>::u();
        c_2_7266 = self.f_C_1_0(c_342);;
        r_343 = self.f_lin_9(c_2_7266[0]);
        g_344 = self.f_lin_9(c_2_7266[1]);
        b_345 = self.f_lin_9(c_2_7266[2]);
        l_346 = m::cbrt((((0.4122214708 * r_343) + (0.5363325363 * g_344)) + (0.0514459929 * b_345)));
        m_347 = m::cbrt((((0.2119034982 * r_343) + (0.6806995451 * g_344)) + (0.1073969566 * b_345)));
        s_348 = m::cbrt((((0.0883024619 * r_343) + (0.2817188376 * g_344)) + (0.6299787005 * b_345)));
        return [(((0.2104542553 * l_346) + (0.793617785 * m_347)) - (0.0040720468 * s_348)), (((1.9779984951 * l_346) - (2.428592205 * m_347)) + (0.4505937099 * s_348)), (((0.0259040371 * l_346) + (0.7827717662 * m_347)) - (0.808675766 * s_348))];
    }

    fn f_labOf_13(&self, h_353: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_353);
    }

    fn f_dlin_10(&self, v_339: f64) -> i64 {
        let l_g_DLI9_18 = self.g_DLI9_18.sl();
        let mut a_340: i64 = 0;
        let mut i_341: i64 = 0;
        a_340 = 0;
        i_341 = 128;;
        'l1: while (i_341 >= 1) {
            if (v_339 >= l_g_DLI9_18.get(((a_340 + i_341) - 1))) {
                a_340 = (a_340 + i_341);;
            }
            i_341 = (i32i(i_341) >> (1 & 31));;
        }
        return a_340;
    }

    fn f_fromLab_12(&self, L_349: [f64; 3]) -> [f64; 3] {
        let mut l_350: f64 = f64::NAN;
        let mut m_351: f64 = f64::NAN;
        let mut s_352: f64 = f64::NAN;
        let mut l_2_7267: f64 = f64::NAN;
        let mut m_2_7268: f64 = f64::NAN;
        let mut s_2_7269: f64 = f64::NAN;
        l_350 = ((L_349[0] + (0.3963377774 * L_349[1])) + (0.2158037573 * L_349[2]));
        m_351 = ((L_349[0] - (0.1055613458 * L_349[1])) - (0.0638541728 * L_349[2]));
        s_352 = ((L_349[0] - (0.0894841775 * L_349[1])) - (1.291485548 * L_349[2]));
        l_2_7267 = ((l_350 * l_350) * l_350);;
        m_2_7268 = ((m_351 * m_351) * m_351);;
        s_2_7269 = ((s_352 * s_352) * s_352);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_7267) - (3.3077115913 * m_2_7268)) + (0.2309699292 * s_2_7269))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7267) + (2.6097574011 * m_2_7268)) - (0.3413193965 * s_2_7269))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7267) - (0.7034186147 * m_2_7268)) + (1.707614701 * s_2_7269))) as f64)];
    }

    fn f_mixLab_14(&self, a_354: [f64; 3], b_355: [f64; 3], t_356: f64) -> [f64; 3] {
        let mut A_357: [f64; 3] = <[f64; 3]>::u();
        let mut B_358: [f64; 3] = <[f64; 3]>::u();
        A_357 = self.f_labOf_13(a_354);
        B_358 = self.f_labOf_13(b_355);
        return self.f_fromLab_12([(A_357[0] + ((B_358[0] - A_357[0]) * t_356)), (A_357[1] + ((B_358[1] - A_357[1]) * t_356)), (A_357[2] + ((B_358[2] - A_357[2]) * t_356))]);
    }

    fn f_skyAt_75(&self, el_718: f64) -> Arr<[f64; 3]> {
        let mut k_719: Arr<R<S12>> = <Arr<R<S12>>>::u();
        let mut i_720: i64 = 0;
        let mut t_721: f64 = f64::NAN;
        k_719 = self.g_SKY_KEYS_85.clone();
        if (el_718 <= k_719.at(0).e_.get()) {
            return k_719.at(0).c_.get();
        }
        if (el_718 >= k_719.at((k_719.len() - 1)).e_.get()) {
            return k_719.at((k_719.len() - 1)).c_.get();
        }
        i_720 = 1;;
        'l1: while (i_720 < k_719.len()) {
            if (el_718 <= k_719.at(i_720).e_.get()) {
                t_721 = ((el_718 - k_719.at((i_720 - 1)).e_.get()) / (k_719.at(i_720).e_.get() - k_719.at((i_720 - 1)).e_.get()));
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_722: f64 = b0_;         return self.f_mixLab_14(k_719.at((i_720 - 1)).c_.r().getf(n_722), k_719.at(i_720).c_.r().getf(n_722), t_721);
 });
            }
            i_720 = i_720 + 1;
        }
        <Arr<[f64; 3]>>::u()
    }

    fn f_wk_88(&self, c_816: &R<S7>, o_817: &R<S0>) -> R<S9> {
        let mut s_818: R<S5> = <R<S5>>::u();
        let mut T_819: R<S10> = <R<S10>>::u();
        let mut dt_820: f64 = f64::NAN;
        let mut t_821: f64 = f64::NAN;
        let mut storm_822: bool = false;
        let mut kk_823: f64 = f64::NAN;
        let mut wf_824: f64 = f64::NAN;
        let mut el_825: f64 = f64::NAN;
        s_818 = c_816.st_.r().wk_.get();
        if !s_818.clone().some() {
            s_818 = { let t0 = c_816.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_817.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_817.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_817.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_819 = { let t2 = self.g_TOD_84.dg(o_817.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_820 = m::min(0.1, { let t3 = c_816.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_821 = c_816.t_.get();
        storm_822 = (o_817.wx_.get() == Sym(130));
        if (s_818.el_.get().is_nan()) {
            s_818.el_.set(T_819.el_.get());;
            s_818.bx_.set(T_819.bx_.get());;
            s_818.by_.set(T_819.by_.get());;
        }
        kk_823 = (1.0 - m::exp(((-dt_820) * 1.3)));
        {  let t4 = s_818.el_.get(); let t5 = (t4 + ((T_819.el_.get() - s_818.el_.get()) * kk_823)); s_818.el_.set(t5);  };
        {  let t6 = s_818.bx_.get(); let t7 = (t6 + ((T_819.bx_.get() - s_818.bx_.get()) * kk_823)); s_818.bx_.set(t7);  };
        {  let t8 = s_818.by_.get(); let t9 = (t8 + ((T_819.by_.get() - s_818.by_.get()) * kk_823)); s_818.by_.set(t9);  };
        {  let t10 = s_818.wind_.get(); let t11 = (t10 + ((o_817.wind_.get() - s_818.wind_.get()) * (1.0 - m::exp(((-dt_820) * 0.8))))); s_818.wind_.set(t11);  };
        wf_824 = (s_818.wind_.get() / 40.0);
        {  let t12 = s_818.dr_.get(); let t13 = (t12 + (dt_820 * (0.9 + (s_818.wind_.get() * 0.35)))); s_818.dr_.set(t13);  };
        {  let t14 = s_818.sw_.get(); let t15 = (t14 + (dt_820 * (0.7 + (wf_824 * 3.0)))); s_818.sw_.set(t15);  };
        if (storm_822 && (self.rng.next() < (dt_820 * 0.45))) {
            s_818.fl_.set(1.0);;
            s_818.lx_.set((8.0 + (self.rng.next() * 110.0)));;
            s_818.ly_.set((42.0 + (self.rng.next() * 16.0)));;
        }
        s_818.fl_.set(m::max(0.0, (s_818.fl_.get() - (dt_820 * 4.5))));;
        {  let t16 = self.f_clamp_2_0((s_818.sa_.get() + (dt_820 * (if (o_817.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_817.wx_.get() == Sym(132)) || storm_822) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_818.sa_.set(t16); };
        el_825 = s_818.el_.get();
        return { let t17: f64 = t_821; let t18: f64 = dt_820; let t19: R<S5> = s_818.clone(); let t20: f64 = el_825; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_825); let t22: f64 = self.f_clamp_2_0(((el_825 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_818.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_818.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_825 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_825) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_825 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_818.wind_.get(); let t29: f64 = wf_824; let t30: f64 = s_818.dr_.get(); let t31: f64 = s_818.sw_.get(); let t32: f64 = s_818.fl_.get(); let t33: Sym = o_817.wx_.get(); let t34: bool = ((o_817.wx_.get() == Sym(132)) || storm_822); let t35: bool = (o_817.wx_.get() == Sym(131)); let t36: bool = storm_822; let t37: bool = (o_817.wx_.get() != Sym(133)); let t38: bool = o_817.lights_.get(); let t39: f64 = o_817.haze_.get(); let t40: Sym = o_817.future_.get(); let t41: f64 = s_818.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_grid_642(&self, n_4334: i64, fn_4335: u16) -> Arr<R<S13>> {
        let mut a_4336: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut i_4337: i64 = 0;
        a_4336 = Arr::<R<S13>>::of(vec![]);
        i_4337 = 0;
        'l1: while (i_4337 < n_4334) {
            let _ = a_4336.clone().push(self.call1(fn_4335, (i_4337 as f64)));
            i_4337 = i_4337 + 1;
        }
        return a_4336.clone();
    }

    fn f_newState_985(&self) -> R<S6> {
        return { let t0: Ta<f64> = Ta::<f64>::new(64.0); let t1: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u(); let t2: Sym = Sym(1); let t3: Arr<R<S13>> = self.f_grid_642(6, 986); let t4: Arr<R<S14>> = Arr::<R<S14>>::of(vec![R::new(S14 { x_: Cell::new(128.5), d_: Cell::new(1.0) }), R::new(S14 { x_: Cell::new(137.5), d_: Cell::new(1.0) })]); let t5: R<S15> = R::new(S15 { k_: Cell::new(Sym(134)), x_: Cell::new((-1.5)), d_: Cell::new(-1.0), on_: Cell::new(0.0), w_: Cell::new(5.5), m_: Cell::new(1.001), u_: Cell::new(0.001), n_: Cell::new(0.0) }); let t6: Arr<R<S13>> = self.f_grid_642(30, 987); let t7: f64 = 1e-9; let t8: f64 = 1e-9; let t9: f64 = 1e-9; let t10: f64 = 1e-9; let t11: f64 = 1e-9; let t12: f64 = 1e-9; let t13: f64 = 1e-9; let t14: f64 = 1e-9; let t15: f64 = -1.0; R::new(S6 { q_: JC::new(t0), L_: JC::new(t1), pg_: Cell::new(t2), cl_: JC::new(t3), dk_: JC::new(t4), vi_: JC::new(t5), hh_: JC::new(t6), climb_: Cell::new(t7), pud_: Cell::new(t8), dr_: Cell::new(t9), wv_: Cell::new(t10), sf_: Cell::new(t11), tw_: Cell::new(t12), rk_: Cell::new(t13), rv_: Cell::new(t14), sl_: Cell::new(t15), sfr_: JC::new(<R<S16>>::u()), stw_: Cell::new(f64::NAN), dfa_: Cell::new(f64::NAN) }) };
    }

    fn f_pl_912(&self, P_6492: &Arr<[f64; 2]>, x_6493: i64) -> f64 {
        let mut i_6494: i64 = 0;
        i_6494 = 1;
        'l1: while ((i_6494 < (P_6492.len() - 1)) && (P_6492.at(i_6494)[0] < (x_6493 as f64))) {
            i_6494 = i_6494 + 1;
        }
        return (P_6492.at((i_6494 - 1))[1] + ((P_6492.at(i_6494)[1] - P_6492.at((i_6494 - 1))[1]) * self.f_clamp_2_0((((x_6493 as f64) - P_6492.at((i_6494 - 1))[0]) / (P_6492.at(i_6494)[0] - P_6492.at((i_6494 - 1))[0])), 0, 1)));
    }

    fn f_hs_901_0(&self, n_6431: f64) -> f64 {
        let mut s_6432: f64 = f64::NAN;
        s_6432 = (m::sin(((n_6431 * 91.7) + 13.1)) * 43758.5453);
        return (s_6432 - (i64f(m::floor(s_6432)) as f64));
    }

    fn f_rn_900(&self, v_6430: f64) -> f64 {
        return (i64f(m::round(v_6430)) as f64);
    }

    fn f_vn_903_0(&self, x_6433: f64, y_6434: f64) -> f64 {
        let l_g_NT_6284 = self.g_NT_6284.sl();
        let mut a_6435: i64 = 0;
        let mut b_6436: i64 = 0;
        let mut u_6437: f64 = f64::NAN;
        let mut v_6438: f64 = f64::NAN;
        let mut i_6439: i64 = 0;
        let mut j_6440: i64 = 0;
        let mut a_2_9604: i64 = 0;
        let mut b_2_9605: i64 = 0;
        let mut u_2_9606: f64 = f64::NAN;
        let mut v_2_9607: f64 = f64::NAN;
        a_6435 = i64f(m::floor(x_6433));
        b_6436 = i64f(m::floor(y_6434));
        u_6437 = (x_6433 - (a_6435 as f64));
        v_6438 = (y_6434 - (b_6436 as f64));
        u_2_9606 = ((u_6437 * u_6437) * (3.0 - (2.0 * u_6437)));;
        v_2_9607 = ((v_6438 * v_6438) * (3.0 - (2.0 * v_6438)));;
        i_6439 = (i32i((i32i(a_6435) & i32i(255))) | i32i(i32i(i32i((i32i(b_6436) & i32i(255))) << (8 & 31))));;
        j_6440 = (i32i((i32i((a_6435 + 1)) & i32i(255))) | i32i(i32i(i32i((i32i(b_6436) & i32i(255))) << (8 & 31))));;
        a_2_9604 = (i32i((i32i(a_6435) & i32i(255))) | i32i(i32i(i32i((i32i((b_6436 + 1)) & i32i(255))) << (8 & 31))));;
        b_2_9605 = (i32i((i32i(j_6440) & i32i(255))) | i32i((i32i(a_2_9604) & i32i(65280))));;
        return ((((l_g_NT_6284.get(i_6439) * (1.0 - u_2_9606)) + (l_g_NT_6284.get(j_6440) * u_2_9606)) * (1.0 - v_2_9607)) + (((l_g_NT_6284.get(a_2_9604) * (1.0 - u_2_9606)) + (l_g_NT_6284.get(b_2_9605) * u_2_9606)) * v_2_9607));
    }

    fn f_vn_903_1(&self, x_6433: f64, y_6434: i64) -> f64 {
        let l_g_NT_6284 = self.g_NT_6284.sl();
        let mut a_6435: i64 = 0;
        let mut b_6436: i64 = 0;
        let mut u_6437: f64 = f64::NAN;
        let mut v_6438: i64 = 0;
        let mut i_6439: i64 = 0;
        let mut j_6440: i64 = 0;
        let mut a_2_9604: i64 = 0;
        let mut b_2_9605: i64 = 0;
        let mut u_2_9606: f64 = f64::NAN;
        let mut v_2_9607: i64 = 0;
        a_6435 = i64f(m::floor(x_6433));
        b_6436 = y_6434;
        u_6437 = (x_6433 - (a_6435 as f64));
        v_6438 = (y_6434 - b_6436);
        u_2_9606 = ((u_6437 * u_6437) * (3.0 - (2.0 * u_6437)));;
        v_2_9607 = ((v_6438 * v_6438) * (3 - (2 * v_6438)));;
        i_6439 = (i32i((i32i(a_6435) & i32i(255))) | i32i(i32i(i32i((i32i(b_6436) & i32i(255))) << (8 & 31))));;
        j_6440 = (i32i((i32i((a_6435 + 1)) & i32i(255))) | i32i(i32i(i32i((i32i(b_6436) & i32i(255))) << (8 & 31))));;
        a_2_9604 = (i32i((i32i(a_6435) & i32i(255))) | i32i(i32i(i32i((i32i((b_6436 + 1)) & i32i(255))) << (8 & 31))));;
        b_2_9605 = (i32i((i32i(j_6440) & i32i(255))) | i32i((i32i(a_2_9604) & i32i(65280))));;
        return ((((l_g_NT_6284.get(i_6439) * (1.0 - u_2_9606)) + (l_g_NT_6284.get(j_6440) * u_2_9606)) * ((1 - v_2_9607) as f64)) + (((l_g_NT_6284.get(a_2_9604) * (1.0 - u_2_9606)) + (l_g_NT_6284.get(b_2_9605) * u_2_9606)) * (v_2_9607 as f64)));
    }

    fn f_r_917(&self, n_6543: i64, z_6513: i64) -> f64 {
        return self.f_hs_901_0(((z_6513 as f64) + ((n_6543 as f64) * 5.3)));
    }

    fn f_dot_915(&self, x_6517: f64, y_6518: f64, o_6519: f64, tn_6520: i64, P_6521: [f64; 2], Q_6522: [f64; 2]) {
        let mut n_6523: i64 = 0;
        let mut x_2_9642: i64 = 0;
        let mut y_2_9643: i64 = 0;
        x_2_9642 = i64f(m::floor(x_6517));;
        y_2_9643 = i64f(m::floor(y_6518));;
        if (((((x_2_9642 as f64) < P_6521[0]) || ((x_2_9642 as f64) >= P_6521[1])) || ((y_2_9643 as f64) < Q_6522[0])) || ((y_2_9643 as f64) >= Q_6522[1])) {
            return;
        }
        n_6523 = ((y_2_9643 * 60) + x_2_9642);
        if ((o_6519 < self.g_FERN_6326.r().get(n_6523)) || (tn_6520 > self.g_FTONE_6327.r().geti(n_6523))) {
            self.g_FERN_6326.r().set(n_6523, m::min(self.g_FERN_6326.r().get(n_6523), o_6519));;
            self.g_FTONE_6327.r().seti(n_6523, tn_6520.max(self.g_FTONE_6327.r().geti(n_6523)));;
        }
    }

    fn f_stem_916(&self, x_6524: f64, y_6525: f64, an_6526: f64, cv_6527: f64, L_6528: f64, o0_6529: f64, o1_6530: f64, P_6531: [f64; 2], Q_6532: [f64; 2]) {
        let mut x_6524 = x_6524;
        let mut y_6525 = y_6525;
        let mut an_6526 = an_6526;
        let mut s_6533: f64 = f64::NAN;
        let mut u_6534: f64 = f64::NAN;
        let mut n_6535: f64 = f64::NAN;
        let mut lx_6537: f64 = f64::NAN;
        let mut ly_6538: f64 = f64::NAN;
        let mut la_6539: f64 = f64::NAN;
        let mut ll_6540: f64 = f64::NAN;
        let mut z_6541: f64 = f64::NAN;
        let mut sd_6542: i64 = 0;
        n_6535 = 0.0;
        sd_6542 = 1;
        s_6533 = 0.0;;
        'l1: while (s_6533 < L_6528) {
            u_6534 = (s_6533 / L_6528);;
            self.f_dot_915(x_6524, y_6525, (o0_6529 + ((o1_6530 - o0_6529) * u_6534)), 3, P_6531, Q_6532);
            if ((s_6533 > 1.4) && ((s_6533 - n_6535) >= 1.9)) {
                n_6535 = s_6533;;
                sd_6542 = (-sd_6542);;
                ll_6540 = (((((1.0 - u_6534) * (1.0 - (u_6534 * 0.3))) * L_6528) * 0.42) + 0.8);;
                la_6539 = (an_6526 + ((sd_6542 as f64) * 0.85));;
                lx_6537 = x_6524;;
                ly_6538 = y_6525;;
                z_6541 = 0.0;;
                'l2: while (z_6541 < ll_6540) {
                    lx_6537 = (lx_6537 + (m::cos(la_6539) * 0.5));;
                    ly_6538 = (ly_6538 + (m::sin(la_6539) * 0.5));;
                    la_6539 = (la_6539 - ((sd_6542 as f64) * 0.035));;
                    self.f_dot_915(lx_6537, ly_6538, (((o0_6529 + ((o1_6530 - o0_6529) * u_6534)) + 0.03) + ((z_6541 / ll_6540) * 0.13)), (if (z_6541 > (ll_6540 * 0.7)) { 1 } else { 2 }), P_6531, Q_6532);
                    z_6541 = (z_6541 + 0.5);;
                }
            }
            x_6524 = (x_6524 + (m::cos(an_6526) * 0.5));;
            y_6525 = (y_6525 + (m::sin(an_6526) * 0.5));;
            an_6526 = (an_6526 + (cv_6527 * 0.5));;
            s_6533 = (s_6533 + 0.5);;
        }
    }

    fn f_frost_914(&self) {
        let mut a_6503: i64 = 0;
        let mut b_6504: i64 = 0;
        let mut i_6505: f64 = f64::NAN;
        let mut x_6506: f64 = f64::NAN;
        let mut y_6507: f64 = f64::NAN;
        let mut d_6508: f64 = f64::NAN;
        let mut P_6511: [f64; 2] = <[f64; 2]>::u();
        let mut Q_6512: [f64; 2] = <[f64; 2]>::u();
        let mut z_6513: i64 = 0;
        let mut w_6515: f64 = f64::NAN;
        let mut fl_6516: i64 = 0;
        self.g_FERN_6326.set((Ta::<f32>::new(((60 * 41) as f64))).fill(9.0, f64::NAN, f64::NAN));;
        self.g_FTONE_6327.set(Ta::<u8>::new(((60 * 41) as f64)));;
        b_6504 = 0;;
        'l1: while (b_6504 < 3) {
            a_6503 = 0;;
            'l2: while (a_6503 < 4) {
                P_6511 = self.g_PX_6334.get(a_6503);
                Q_6512 = self.g_PY_6335.get(b_6504);
                z_6513 = ((a_6503 * 7) + (b_6504 * 31));
                w_6515 = (P_6511[1] - P_6511[0]);
                fl_6516 = ((a_6503 + b_6504) % 2);
                self.f_stem_916((if (fl_6516 != 0) { P_6511[0] } else { (P_6511[1] - 0.6) }), (Q_6512[1] - 0.6), (if (fl_6516 != 0) { ((-1.25) + (self.f_r_917(1, z_6513) * 0.4)) } else { (((-3.141592653589793) + 1.25) - (self.f_r_917(1, z_6513) * 0.4)) }), (((if (fl_6516 != 0) { 1 } else { (-1) }) as f64) * (0.055 + (self.f_r_917(2, z_6513) * 0.05))), (15.0 + (self.f_r_917(3, z_6513) * 4.0)), (0.04 + (self.f_r_917(4, z_6513) * 0.08)), (0.62 + (self.f_r_917(5, z_6513) * 0.12)), P_6511, Q_6512);
                self.f_stem_916((if (fl_6516 != 0) { ((P_6511[0] + 5.0) + (self.f_r_917(6, z_6513) * 4.0)) } else { ((P_6511[1] - 6.0) - (self.f_r_917(6, z_6513) * 4.0)) }), (Q_6512[1] - 0.6), (if (fl_6516 != 0) { (-1.1) } else { ((-3.141592653589793) + 1.1) }), (((if (fl_6516 != 0) { 1 } else { (-1) }) as f64) * 0.09), (9.0 + (self.f_r_917(7, z_6513) * 4.0)), (0.12 + (self.f_r_917(8, z_6513) * 0.1)), 0.55, P_6511, Q_6512);
                self.f_stem_916((if (fl_6516 != 0) { (P_6511[1] - 0.6) } else { P_6511[0] }), (Q_6512[0] + (self.f_r_917(9, z_6513) * 3.0)), (if (fl_6516 != 0) { ((3.141592653589793 - 0.7) - (self.f_r_917(10, z_6513) * 0.5)) } else { (0.7 + (self.f_r_917(10, z_6513) * 0.5)) }), (((if (fl_6516 != 0) { 1 } else { (-1) }) as f64) * 0.08), (7.0 + (self.f_r_917(11, z_6513) * 5.0)), (0.1 + (self.f_r_917(12, z_6513) * 0.14)), 0.6, P_6511, Q_6512);
                y_6507 = Q_6512[0];;
                'l3: while (y_6507 < Q_6512[1]) {
                    x_6506 = P_6511[0];;
                    'l4: while (x_6506 < P_6511[1]) {
                        d_6508 = m::min(m::min(m::min((x_6506 - P_6511[0]), ((P_6511[1] - 1.0) - x_6506)), ((y_6507 - Q_6512[0]) + 1.5)), (((Q_6512[1] - 1.0) - y_6507) * 0.8));;
                        i_6505 = ((y_6507 * 60.0) + x_6506);;
                        if !(self.g_FTONE_6327.r().getif(i_6505) != 0) {
                            { let t0 = self.g_FERN_6326.get(); let t1 = i_6505; let t2 = ((0.12 + (d_6508 * 0.2)) + (self.f_vn_903_0((x_6506 / 2.6), ((y_6507 / 2.6) + 150.0)) * 0.22)); t0.setf(t1, t2); };
                        }
                        x_6506 = x_6506 + 1.0;
                    }
                    y_6507 = y_6507 + 1.0;
                }
                a_6503 = a_6503 + 1;
            }
            b_6504 = b_6504 + 1;
        }
    }

    fn f_maps_913(&self) {
        let mut x_6495: i64 = 0;
        let mut y_6496: i64 = 0;
        let mut i_6497: bool = false;
        let mut j_6498: i64 = 0;
        let mut k_6499: f64 = f64::NAN;
        let mut q_6500: i64 = 0;
        let mut tp_6501: f64 = f64::NAN;
        let mut sp_6502: [f64; 2] = <[f64; 2]>::u();
        let mut x_2_9617: i64 = 0;
        let mut x_3_9618: i64 = 0;
        let mut x_4_9619: i64 = 0;
        let mut x_5_9620: i64 = 0;
        let mut q_3_9622: f64 = f64::NAN;
        let mut y_3_9627: i64 = 0;
        let mut y_4_9628: i64 = 0;
        let mut y_5_9629: i64 = 0;
        let mut i_3_9631: i64 = 0;
        self.g_MT_6322.set(Ta::<u8>::new(((60 * 26) as f64)));;
        self.g_SNP_6324.set(Ta::<f32>::new(((60 * 16) as f64)));;
        self.g_TON_6331.set(Ta::<f32>::new(((60 * 16) as f64)));;
        self.g_MIST_6329.set(Ta::<f32>::new(((60 * 41) as f64)));;
        self.g_CLN_6330.set(Ta::<f32>::new(60.0));;
        x_6495 = 0;;
        'l1: while (x_6495 < 60) {
            q_6500 = (x_6495 + 62);;
            tp_6501 = (self.f_pl_912(&self.g_RDG_6321, q_6500) + ((self.f_hs_901_0(((q_6500 as f64) * 1.3)) - 0.5) * 1.1));;
            sp_6502 = (if (q_6500 < 84) { [76.5, 9.0] } else { (if (q_6500 < 101) { [87.5, 16.0] } else { [113.0, 21.0] }) });;
            k_6499 = ((((27.4 + (1.3 * m::sin(((q_6500 as f64) * 0.13)))) - ((if (self.f_hs_901_0(((q_6500 as f64) * 2.1)) > 0.45) { 1 } else { 0 }) as f64)) - ((if (self.f_hs_901_0(((q_6500 as f64) * 3.3)) > 0.75) { 1 } else { 0 }) as f64)) - (if (q_6500 > 104) { (((q_6500 - 104) as f64) * 0.12) } else { 0.0 }));;
            y_6496 = 5;;
            'l2: while (y_6496 < 31) {
                'c2: {
                    if ((y_6496 as f64) < self.f_rn_900(tp_6501)) {
                        break 'c2;
                    }
                    i_6497 = ((q_6500 as f64) > ((sp_6502[0] + (((y_6496 as f64) - sp_6502[1]) * 0.35)) + ((self.f_vn_903_0(((y_6496 as f64) * 0.45), sp_6502[0]) - 0.5) * 6.0)));;
                    j_6498 = (if (((y_6496 as f64) - tp_6501) > (if (q_6500 < 84) { (2.5 + (self.f_vn_903_1(((q_6500 as f64) / 2.1), (9 + (if i_6497 { 0 } else { 5 }))) * 7.0)) } else { (if (q_6500 < 101) { (1.0 + (self.f_vn_903_1(((q_6500 as f64) / 2.0), 9) * 3.6)) } else { ((self.f_vn_903_1(((q_6500 as f64) / 2.0), 14) * 3.0) - 0.6) }) })) { 2 } else { 0 });;
                    self.g_MT_6322.r().seti((((y_6496 - 5) * 60) + x_6495), (if ((y_6496 as f64) >= k_6499) { (if ((y_6496 as f64) >= (k_6499 + 1.6)) { 6 } else { 5 }) } else { ((1 + j_6498) + (if i_6497 { 0 } else { 1 })) }));;
                }
                y_6496 = y_6496 + 1;
            }
            x_6495 = x_6495 + 1;
        }
        y_3_9627 = 0;;
        'l3: while (y_3_9627 < 16) {
            x_2_9617 = 0;;
            'l4: while (x_2_9617 < 60) {
                i_3_9631 = ((y_3_9627 * 60) + x_2_9617);;
                { let t0 = self.g_TON_6331.get(); let t1 = i_3_9631; let t2 = ((self.f_vn_903_0(((x_2_9617 as f64) / 8.0), (((y_3_9627 as f64) / 1.7) + 40.0)) * 0.7) + (self.f_vn_903_1(((x_2_9617 as f64) / 3.0), (y_3_9627 + 60)) * 0.3)); t0.set(t1, t2); };
                q_3_9622 = m::max(((1.0 - m::sq((((x_2_9617 - 21) as f64) / 15.0))) - m::sq((((y_3_9627 as f64) - 9.5) / 4.0))), ((1.0 - m::sq((((x_2_9617 - 39) as f64) / 17.0))) - m::sq((((y_3_9627 - 6) as f64) / 3.4))));;
                { let t3 = self.g_SNP_6324.get(); let t4 = i_3_9631; let t5 = m::min(0.98, (((self.f_vn_903_0(((x_2_9617 as f64) / 7.0), (((y_3_9627 as f64) / 2.4) + 44.0)) * 0.62) + (self.f_vn_903_0(((x_2_9617 as f64) / 2.6), (((y_3_9627 as f64) / 1.3) + 64.0)) * 0.2)) + (if (q_3_9622 > 0.0) { (0.3 + (0.3 * q_3_9622)) } else { 0.0 }))); t3.set(t4, t5); };
                x_2_9617 = x_2_9617 + 1;
            }
            y_3_9627 = y_3_9627 + 1;
        }
        y_4_9628 = 0;;
        'l5: while (y_4_9628 < 41) {
            x_3_9618 = 0;;
            'l6: while (x_3_9618 < 60) {
                { let t6 = self.g_MIST_6329.get(); let t7 = ((y_4_9628 * 60) + x_3_9618); let t8 = ((self.f_vn_903_0(((x_3_9618 as f64) / 9.0), (((y_4_9628 as f64) / 7.0) + 80.0)) * 0.6) + (self.f_vn_903_0(((x_3_9618 as f64) / 3.5), (((y_4_9628 as f64) / 3.0) + 90.0)) * 0.4)); t6.set(t7, t8); };
                x_3_9618 = x_3_9618 + 1;
            }
            y_4_9628 = y_4_9628 + 1;
        }
        x_4_9619 = 0;;
        'l7: while (x_4_9619 < 60) {
            { let t9 = self.g_CLN_6330.get(); let t10 = x_4_9619; let t11 = (self.f_vn_903_1(((x_4_9619 as f64) / 2.2), 120) * 9.0); t9.set(t10, t11); };
            x_4_9619 = x_4_9619 + 1;
        }
        self.f_frost_914();
        self.g_MELT_6328.set(Ta::<f32>::new(((60 * 41) as f64)));;
        y_5_9629 = 0;;
        'l8: while (y_5_9629 < 41) {
            x_5_9620 = 0;;
            'l9: while (x_5_9620 < 60) {
                { let t12 = self.g_MELT_6328.get(); let t13 = ((y_5_9629 * 60) + x_5_9620); let t14 = (m::sqrt((m::sq((((x_5_9620 - 26) as f64) / 21.0)) + m::sq((((y_5_9629 - 22) as f64) / 12.5)))) + ((self.f_vn_903_0(((x_5_9620 as f64) / 3.5), (((y_5_9629 as f64) / 3.5) + 350.0)) - 0.5) * 0.35)); t12.set(t13, t14); };
                x_5_9620 = x_5_9620 + 1;
            }
            y_5_9629 = y_5_9629 + 1;
        }
    }

    fn f_fir0_939(&self) {
        let mut j_6755: i64 = 0;
        let mut tl_6756: i64 = 0;
        let mut a_6757: i64 = 0;
        let mut q_6758: f64 = f64::NAN;
        tl_6756 = 5;
        self.g_TIER_6366.set(Arr::<[f64; 3]>::of(vec![]));;
        j_6755 = 0;;
        'l1: while (j_6755 < 42) {
            a_6757 = i64f(m::floor(((j_6755 as f64) / (tl_6756 as f64))));;
            q_6758 = ((j_6755 as f64) % (tl_6756 as f64));;
            let _ = self.g_TIER_6366.get().push([(((1.0 + ((a_6757 as f64) * 0.95)) + (q_6758 * 0.85)) + (self.f_hs_901_0(((j_6755 as f64) * 1.3)) * 0.9)), (((1.0 + ((a_6757 as f64) * 0.85)) + (q_6758 * 0.9)) + (self.f_hs_901_0(((j_6755 as f64) * 2.7)) * 0.9)), q_6758]);
            j_6755 = j_6755 + 1;
        }
    }

    fn f_C_1_1(&self, h_318: Sym) -> [f64; 3] {
        let mut c_319: [f64; 3] = <[f64; 3]>::u();
        let mut v_320: f64 = f64::NAN;
        c_319 = self.g_hc_7.get((h_318.0 as f64));
        if !c_319.some() {
            v_320 = self.st.parse_int(self.st.slice(h_318, 1.0, f64::NAN), 16 as u32);
            c_319 = { let t0 = h_318; let t1 = [((i32i((i32f(v_320) >> (16 & 31))) & i32i(255)) as f64), ((i32i((i32f(v_320) >> (8 & 31))) & i32i(255)) as f64), ((i32f(v_320) & i32i(255)) as f64)]; self.g_hc_7.set((t0.0 as f64), t1); t1 };;
        }
        return c_319;
    }

    fn f_palN_908(&self, p_6477: Sym) -> Arr<f64> {
        let mut a_6478: Arr<f64> = <Arr<f64>>::u();
        if (self.g_PN_6312.get((p_6477.0 as f64))).some() {
            return self.g_PN_6312.get((p_6477.0 as f64));
        }
        a_6478 = Arr::<f64>::of(vec![]);
        (self.st.split(self.g_PAL_6291.dg(p_6477), Sym(34))).for_each(|b0_: Sym, b1_: i64| { let mut h_6479: Sym = b0_;         let mut h_2_9615: [f64; 3] = <[f64; 3]>::u();
        h_2_9615 = self.f_C_1_1(self.st.cat(Sym(37), h_6479));;
        let _ = { let t0 = a_6478.clone(); t0.push(h_2_9615[0]); t0.push(h_2_9615[1]); t0.push(h_2_9615[2]); t0.len() };
 });
        return { let t1 = p_6477; let t2 = a_6478.clone(); self.g_PN_6312.set((t1.0 as f64), t2.clone()); t2 };
    }

    fn f_es_910_0(&self, i_6480: i64, v_6481: f64, r_6482: f64) -> f64 {
        let mut q_6483: Ta<f64> = <Ta<f64>>::u();
        let mut f_6484: f64 = f64::NAN;
        q_6483 = self.g_ST_6317.r().q_.get();
        f_6484 = (1.0 - m::exp(((-self.g_DT_6315.get()) * r_6482)));
        if self.g_FIRST_6316.get() {
            { let t2 = (i_6480 * 2); let t3 = { let t0 = ((i_6480 * 2) + 1); let t1 = (v_6481 + 1e-9); q_6483.set(t0, t1); t1 }; q_6483.set(t2, t3); };
            return v_6481;
        }
        { let t4 = (i_6480 * 2); let t5 = q_6483.get(t4); let t6 = (t5 + ((v_6481 - q_6483.get((i_6480 * 2))) * f_6484)); q_6483.set(t4, t6);  };
        { let t7 = ((i_6480 * 2) + 1); let t8 = q_6483.get(t7); let t9 = (t8 + ((q_6483.get((i_6480 * 2)) - q_6483.get(((i_6480 * 2) + 1))) * f_6484)); q_6483.set(t7, t9);  };
        return q_6483.get(((i_6480 * 2) + 1));
    }

    fn f_pc_989(&self, j_7192: i64, L_7189: &Arr<Ta<f64>>) -> Arr<f64> {
        return Arr::<f64>::of(vec![L_7189.at(1).get((j_7192 * 3)), L_7189.at(1).get(((j_7192 * 3) + 1)), L_7189.at(1).get(((j_7192 * 3) + 2))]);
    }

    fn f_es_910_1(&self, i_6480: i64, v_6481: i64, r_6482: f64) -> f64 {
        let mut q_6483: Ta<f64> = <Ta<f64>>::u();
        let mut f_6484: f64 = f64::NAN;
        q_6483 = self.g_ST_6317.r().q_.get();
        f_6484 = (1.0 - m::exp(((-self.g_DT_6315.get()) * r_6482)));
        if self.g_FIRST_6316.get() {
            { let t2 = (i_6480 * 2); let t3 = { let t0 = ((i_6480 * 2) + 1); let t1 = ((v_6481 as f64) + 1e-9); q_6483.set(t0, t1); t1 }; q_6483.set(t2, t3); };
            return (v_6481 as f64);
        }
        { let t4 = (i_6480 * 2); let t5 = q_6483.get(t4); let t6 = (t5 + (((v_6481 as f64) - q_6483.get((i_6480 * 2))) * f_6484)); q_6483.set(t4, t6);  };
        { let t7 = ((i_6480 * 2) + 1); let t8 = q_6483.get(t7); let t9 = (t8 + ((q_6483.get((i_6480 * 2)) - q_6483.get(((i_6480 * 2) + 1))) * f_6484)); q_6483.set(t7, t9);  };
        return q_6483.get(((i_6480 * 2) + 1));
    }

    fn f_sm_904_0(&self, v_6441: f64, a_6442: f64, b_6443: f64) -> f64 {
        let mut v_2_9608: f64 = f64::NAN;
        v_2_9608 = self.f_clamp_2_0(((v_6441 - a_6442) / (b_6443 - a_6442)), 0, 1);;
        return ((v_2_9608 * v_2_9608) * (3.0 - (2.0 * v_2_9608)));
    }

    fn f_hs_901_1(&self, n_6431: i64) -> f64 {
        let mut s_6432: f64 = f64::NAN;
        s_6432 = (m::sin((((n_6431 as f64) * 91.7) + 13.1)) * 43758.5453);
        return (s_6432 - (i64f(m::floor(s_6432)) as f64));
    }

    fn f_pile_970(&self) -> f64 {
        let mut p_7051: f64 = f64::NAN;
        let mut q_7052: f64 = f64::NAN;
        p_7051 = ((self.g_TT_6314.get() + 14.0) / 26.0);
        q_7052 = ((p_7051 - (i64f(m::floor(p_7051)) as f64)) * 26.0);
        return q_7052;
    }

    fn f_sm_904_1(&self, v_6441: f64, a_6442: f64, b_6443: i64) -> f64 {
        let mut v_2_9608: f64 = f64::NAN;
        v_2_9608 = self.f_clamp_2_0(((v_6441 - a_6442) / ((b_6443 as f64) - a_6442)), 0, 1);;
        return ((v_2_9608 * v_2_9608) * (3.0 - (2.0 * v_2_9608)));
    }

    fn f_clamp_2_1(&self, v_321: f64, a_322: f64, b_323: f64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_pulse_920(&self, v_6570: f64) -> f64 {
        return (if (v_6570 < 0.0) { 0.0 } else { (if (v_6570 < 0.2) { (v_6570 / 0.2) } else { m::exp(((-(v_6570 - 0.2)) * 2.4)) }) });
    }

    fn f_idn_589(&self, s_3736: Sym) -> f64 {
        let mut i_3737: i64 = 0;
        let mut h_3738: f64 = f64::NAN;
        h_3738 = 7.0;
        i_3737 = 0;;
        'l1: while (i_3737 < self.st.len(s_3736)) {
            h_3738 = (((h_3738 * 31.0) + self.st.code_at(s_3736, (i_3737 as f64))) % 9973.0);;
            i_3737 = i_3737 + 1;
        }
        return h_3738;
    }

    fn f_make_595(&self, c_3780: &R<S22>) -> R<S16> {
        let mut f_3781: R<S16> = <R<S16>>::u();
        f_3781 = R::new(S16 { m_: JC::new(<R<S23>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3780.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3780.tint_.get().is_nan()) { 0.45 } else { c_3780.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3780.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3780.rain_.get().is_nan()) { 1.0 } else { c_3780.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3780.ground_.get(); if tr(t7) { t7 } else { c_3780.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3780.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3780.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3780.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3780.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3780.haze_.get().is_nan()) { 0.2 } else { c_3780.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3780.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3780.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3780.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3780.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3780.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3780.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3780.flash_.get().is_nan()) { 1.0 } else { c_3780.flash_.get() })), top_: Cell::new((if (c_3780.top_.get().is_nan()) { 1.0 } else { c_3780.top_.get() })), pt_: Cell::new(0.0) });
        f_3781.sy_.set(((f_3781.base_.get() - f_3781.top_.get()) / 29.0));;
        f_3781.sa_.set(m::min((f_3781.sy_.get() * 1.08), 1.0));;
        if !f_3781.free_.get().some() {
            f_3781.free_.set([f_3781.x0_.get(), f_3781.x1_.get()]);;
        }
        f_3781.sx_.set((if (c_3780.size_.get() == Sym(141)) { 1.0 } else { (if (c_3780.size_.get() == Sym(139)) { 0.66 } else { (if (c_3780.size_.get() == Sym(142)) { 0.42 } else { ((c_3780.size_.get().some() || tr(m::min(1.0, (f_3781.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
        f_3781.sx_.set(m::max(f_3781.sx_.get(), (((f_3781.x1_.get() - f_3781.x0_.get()) + 12.0) / 148.0)));;
        return f_3781.clone();
    }

    fn f_cl_590_0(&self, v_3739: f64, a_3740: i64, b_3741: i64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > (b_3741 as f64)) { (b_3741 as f64) } else { v_3739 }) });
    }

    fn f_hs_588_0(&self, a_3733: f64, b_3734: i64) -> f64 {
        let mut n_3735: f64 = f64::NAN;
        n_3735 = (m::sin((((a_3733 * 127.1) + ((b_3734 as f64) * 311.7)) + 74.7)) * 43758.5453);
        return (n_3735 - (i64f(m::floor(n_3735)) as f64));
    }

    fn f_deal_597(&self, b_3794: i64, K_3786: i64, id_3782: f64) -> Arr<f64> {
        let mut i_3795: i64 = 0;
        let mut j_3796: i64 = 0;
        let mut v_3797: f64 = f64::NAN;
        let mut o_3798: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_8425: i64 = 0;
        o_3798 = Arr::<f64>::of(vec![]);
        i_3795 = 0;;
        'l1: while (i_3795 < K_3786) {
            let _ = o_3798.push((i_3795 as f64));
            i_3795 = i_3795 + 1;
        }
        i_2_8425 = (K_3786 - 1);;
        'l2: while (i_2_8425 > 0) {
            j_3796 = i64f(m::floor((self.f_hs_588_0((id_3782 + ((b_3794 * 17) as f64)), i_2_8425) * ((i_2_8425 + 1) as f64))));;
            v_3797 = o_3798.get(i_2_8425);;
            o_3798.set(i_2_8425, o_3798.get(j_3796));;
            o_3798.set(j_3796, v_3797);;
            i_2_8425 = i_2_8425 - 1;
        }
        return o_3798.clone();
    }

    fn f_hs_588_1(&self, a_3733: f64, b_3734: f64) -> f64 {
        let mut n_3735: f64 = f64::NAN;
        n_3735 = (m::sin((((a_3733 * 127.1) + (b_3734 * 311.7)) + 74.7)) * 43758.5453);
        return (n_3735 - (i64f(m::floor(n_3735)) as f64));
    }

    fn f_pick_596(&self, id_3782: f64, n_3783: f64, only_3784: Sym) -> f64 {
        let mut L_3785: Sym = Sym(0);
        let mut K_3786: i64 = 0;
        let mut b_3787: i64 = 0;
        let mut i_3788: i64 = 0;
        let mut o_3789: Arr<f64> = <Arr<f64>>::u();
        let mut p_3790: f64 = f64::NAN;
        let mut v_3791: Sym = Sym(0);
        let mut V_3792: Arr<f64> = <Arr<f64>>::u();
        L_3785 = { let t0 = only_3784; if t0.some() { t0 } else { Sym(143) } };
        K_3786 = self.st.len(L_3785);
        b_3787 = i64f(m::floor((n_3783 / (K_3786 as f64))));
        V_3792 = Arr::<f64>::of(vec![]);
        o_3789 = (if (K_3786 == 2) { Arr::<f64>::of(vec![(id_3782 % 2.0), (1.0 - (id_3782 % 2.0))]) } else { self.f_deal_597(b_3787, K_3786, id_3782) });;
        if ((K_3786 > 2) && (b_3787 > 0)) {
            p_3790 = (self.f_deal_597((b_3787 - 1), K_3786, id_3782)).get((K_3786 - 1));;
            if same(o_3789.get(0), p_3790) {
                o_3789.set(0, o_3789.get(1));;
                o_3789.set(1, p_3790);;
            }
        }
        v_3791 = self.st.char_at(L_3785, o_3789.getf((n_3783 - ((b_3787 * K_3786) as f64))));;
        i_3788 = 0;;
        'l1: while (i_3788 < 11) {
            if (self.st.char_at(self.g_DATA_3700.at(i_3788).n_.get(), 0.0) == v_3791) {
                let _ = V_3792.push((i_3788 as f64));
            }
            i_3788 = i_3788 + 1;
        }
        return V_3792.clone().getf((((b_3787 + i64f(m::floor((self.f_hs_588_1(id_3782, self.st.code_at(v_3791, 0.0)) * (V_3792.len() as f64))))) as f64) % (V_3792.len() as f64)));
    }

    fn f_cl_590_1(&self, v_3739: f64, a_3740: f64, b_3741: i64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > (b_3741 as f64)) { (b_3741 as f64) } else { v_3739 }) });
    }

    fn f_nz_591(&self, x_3742: f64, y_3743: f64) -> f64 {
        let l_g_NZ_3706 = self.g_NZ_3706.sl();
        let mut i_3744: i64 = 0;
        let mut j_3745: i64 = 0;
        let mut f_3746: f64 = f64::NAN;
        let mut g_3747: f64 = f64::NAN;
        let mut a_3748: i64 = 0;
        let mut b_3749: i64 = 0;
        let mut j_2_8409: i64 = 0;
        let mut f_2_8410: f64 = f64::NAN;
        let mut g_2_8411: f64 = f64::NAN;
        i_3744 = i64f(m::floor(x_3742));
        j_3745 = i64f(m::floor(y_3743));
        f_3746 = (x_3742 - (i_3744 as f64));
        g_3747 = (y_3743 - (j_3745 as f64));
        f_2_8410 = ((f_3746 * f_3746) * (3.0 - (2.0 * f_3746)));;
        g_2_8411 = ((g_3747 * g_3747) * (3.0 - (2.0 * g_3747)));;
        a_3748 = i32i(i32i((i32i(j_3745) & i32i(63))) << (6 & 31));;
        b_3749 = i32i(i32i((i32i((j_3745 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8409 = (i32i((i_3744 + 1)) & i32i(63));;
        i_3744 = (i32i(i_3744) & i32i(63));;
        return ((((l_g_NZ_3706.get((a_3748 + i_3744)) * (1.0 - f_2_8410)) + (l_g_NZ_3706.get((a_3748 + j_2_8409)) * f_2_8410)) * (1.0 - g_2_8411)) + (((l_g_NZ_3706.get((b_3749 + i_3744)) * (1.0 - f_2_8410)) + (l_g_NZ_3706.get((b_3749 + j_2_8409)) * f_2_8410)) * g_2_8411));
    }

    fn f_cl_590_2(&self, v_3739: f64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_cl_590_3(&self, v_3739: f64, a_3740: f64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_fit_598(&self, f_3799: &R<S16>) {
        let mut k_3800: R<S2> = <R<S2>>::u();
        let mut M_3801: R<S1> = <R<S1>>::u();
        let mut v1_3802: f64 = f64::NAN;
        let mut v2_3803: f64 = f64::NAN;
        let mut v3_3804: f64 = f64::NAN;
        let mut u_3805: f64 = f64::NAN;
        let mut sx_3806: f64 = f64::NAN;
        let mut sy_3807: f64 = f64::NAN;
        let mut w_3808: i64 = 0;
        let mut h_3809: i64 = 0;
        let mut s_3810: i64 = 0;
        let mut fl_3811: bool = false;
        let mut x_3812: i64 = 0;
        let mut y_3813: i64 = 0;
        let mut i_3814: i64 = 0;
        let mut j_3815: i64 = 0;
        let mut a_3816: f64 = f64::NAN;
        let mut b_3817: f64 = f64::NAN;
        let mut c_3818: f64 = f64::NAN;
        let mut d_3819: f64 = f64::NAN;
        let mut e_3820: f64 = f64::NAN;
        let mut g_3821: i64 = 0;
        let mut p_3822: f64 = f64::NAN;
        let mut q_3823: f64 = f64::NAN;
        let mut A_3824: Ta<f32> = <Ta<f32>>::u();
        let mut H_3825: Ta<f32> = <Ta<f32>>::u();
        let mut U_3826: Ta<f32> = <Ta<f32>>::u();
        let mut m_3827: R<S23> = <R<S23>>::u();
        let mut cw_3828: f64 = f64::NAN;
        let mut lo_3829: f64 = f64::NAN;
        let mut hi_3830: f64 = f64::NAN;
        let mut ma_3831: f64 = f64::NAN;
        let mut mb_3832: f64 = f64::NAN;
        let mut y_2_8428: i64 = 0;
        let mut y_3_8429: i64 = 0;
        let mut y_4_8430: i64 = 0;
        let mut y_5_8431: i64 = 0;
        let mut y_6_8432: i64 = 0;
        let mut x_3_8434: i64 = 0;
        let mut x_4_8435: i64 = 0;
        let mut x_5_8436: i64 = 0;
        let mut d_3_8438: f64 = f64::NAN;
        let mut c_3_8440: i64 = 0;
        let mut c_4_8441: i64 = 0;
        let mut c_5_8442: i64 = 0;
        let mut b_3_8444: f64 = f64::NAN;
        let mut a_3_8446: f64 = f64::NAN;
        let mut a_4_8447: f64 = f64::NAN;
        let mut i_3_8449: i64 = 0;
        let mut i_4_8450: i64 = 0;
        let mut i_5_8451: i64 = 0;
        let mut p_3_8453: i64 = 0;
        let mut p_4_8454: f64 = f64::NAN;
        let mut j_3_8456: i64 = 0;
        let mut j_4_8457: i64 = 0;
        let mut q_3_8459: i64 = 0;
        let mut q_4_8460: f64 = f64::NAN;
        let mut g_3_8462: i64 = 0;
        let mut g_4_8463: f64 = f64::NAN;
        let mut g_5_8464: f64 = f64::NAN;
        let mut g_6_8465: f64 = f64::NAN;
        let mut g_7_8466: f64 = f64::NAN;
        let mut g_8_8467: f64 = f64::NAN;
        let mut e_3_8469: f64 = f64::NAN;
        let mut e_4_8470: R<S24> = <R<S24>>::u();
        let mut hi_3_8473: f64 = f64::NAN;
        let mut lo_3_8475: f64 = f64::NAN;
        k_3800 = self.g_DATA_3700.getf(f_3799.kind_.get());
        M_3801 = self.f_open_592(f_3799.kind_.get());
        v1_3802 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 1);
        v2_3803 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 2);
        v3_3804 = self.f_hs_588_0((f_3799.id_.get() + (f_3799.storm_.get() * 3.0)), 4);
        sx_3806 = ((if tr(k_3800.c_.get()) { f_3799.sx_.get() } else { f_3799.sa_.get() }) * (1.0 + (0.07 * v1_3802)));
        sy_3807 = (f_3799.sy_.get() * (0.95 + (0.07 * v2_3803)));
        w_3808 = i64f(m::ceil((148.0 * sx_3806)));
        h_3809 = i64f(m::ceil((40.0 * sy_3807)));
        s_3810 = (w_3808 + 2);
        fl_3811 = (f_3799.light_.get() > 0.0);
        A_3824 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        H_3825 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        U_3826 = Ta::<f32>::new(((s_3810 * (h_3809 + 2)) as f64));
        cw_3828 = (f_3799.x1_.get() - f_3799.x0_.get());
        y_3813 = 0;;
        'l1: while (y_3813 < h_3809) {
            x_3812 = 0;;
            'l2: while (x_3812 < w_3808) {
                a_3816 = { let a_ = { let a_ = { let a_ = 0.0; d_3819 = a_; a_ }; c_3818 = a_; a_ }; b_3817 = a_; a_ };;
                i_3814 = i64f(m::floor(((y_3813 as f64) / sy_3807)));;
                'l3: loop {
                    p_3822 = (m::min(((i_3814 + 1) as f64), (((y_3813 + 1) as f64) / sy_3807)) - m::max((i_3814 as f64), ((y_3813 as f64) / sy_3807)));;
                    if ((i_3814 < 40) && (p_3822 > 0.0)) {
                        j_3815 = i64f(m::floor(((x_3812 as f64) / sx_3806)));;
                        'l4: loop {
                            q_3823 = (m::min(((j_3815 + 1) as f64), (((x_3812 + 1) as f64) / sx_3806)) - m::max((j_3815 as f64), ((x_3812 as f64) / sx_3806)));;
                            if ((j_3815 < 148) && (q_3823 > 0.0)) {
                                g_3821 = ((i_3814 * 148) + (if fl_3811 { ((148 - 1) - j_3815) } else { j_3815 }));;
                                e_3820 = (((p_3822 * q_3823) * (M_3801.A_.r().geti(g_3821) as f64)) / 3.0);;
                                a_3816 = (a_3816 + e_3820);;
                                b_3817 = (b_3817 + (e_3820 * (M_3801.H_.r().geti(g_3821) as f64)));;
                                c_3818 = (c_3818 + (e_3820 * (M_3801.U_.r().geti(g_3821) as f64)));;
                                d_3819 = (d_3819 + (p_3822 * q_3823));;
                            }
                            j_3815 = j_3815 + 1;
                            if !(((j_3815 as f64) < (((x_3812 + 1) as f64) / sx_3806))) { break; }
                        }
                    }
                    i_3814 = i_3814 + 1;
                    if !(((i_3814 as f64) < (((y_3813 + 1) as f64) / sy_3807))) { break; }
                }
                g_3_8462 = ((((y_3813 + 1) * s_3810) + x_3812) + 1);;
                if (a_3816 > 0.0) {
                    A_3824.set(g_3_8462, (a_3816 / d_3819));;
                    H_3825.set(g_3_8462, ((b_3817 / a_3816) / 15.0));;
                    U_3826.set(g_3_8462, ((c_3818 / a_3816) / 15.0));;
                }
                x_3812 = x_3812 + 1;
            }
            y_3813 = y_3813 + 1;
        }
        e_3_8469 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3806))));;
        if (e_3_8469 > 1.01) {
            i_3_8449 = 0;;
            'l5: while (i_3_8449 < A_3824.len()) {
                { let t0 = i_3_8449; let t1 = self.f_cl_590_0((0.45 + ((H_3825.get(i_3_8449) - 0.45) * e_3_8469)), 0, 1); H_3825.set(t0, t1); };
                { let t2 = i_3_8449; let t3 = self.f_cl_590_0((0.4 + ((U_3826.get(i_3_8449) - 0.4) * e_3_8469)), 0, 1); U_3826.set(t2, t3); };
                i_3_8449 = i_3_8449 + 1;
            }
        }
        m_3827 = {  let t4 = R::new(S23 { w_: Cell::new((w_3808 as f64)), h_: Cell::new((h_3809 as f64)), sx_: Cell::new(sx_3806), sy_: Cell::new(sy_3807), A_: JC::new(A_3824.clone()), H_: JC::new(H_3825.clone()), U_: JC::new(U_3826.clone()), a_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), t_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), by_: JC::new(Ta::<i16>::new((w_3808 as f64))), ty_: JC::new(Ta::<i16>::new((w_3808 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3808 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3809 as f64))), rn_: JC::new(k_3800.r_.get()), fl_: Cell::new(fl_3811), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S24>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3799.m_.set(t4.clone()); t4 };;
        x_3_8434 = 0;;
        'l6: while (x_3_8434 < w_3808) {
            { let t8 = m_3827.by_.get(); let t9 = x_3_8434; let t10 = { let t5 = m_3827.ty_.get(); let t6 = x_3_8434; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8428 = 0;;
            'l7: while (y_2_8428 < h_3809) {
                if (A_3824.get(((((y_2_8428 + 1) * s_3810) + x_3_8434) + 1)) > 0.6) {
                    if (m_3827.ty_.r().geti(x_3_8434) < 0) {
                        m_3827.ty_.r().seti(x_3_8434, y_2_8428);;
                    }
                    m_3827.by_.r().seti(x_3_8434, y_2_8428);;
                }
                y_2_8428 = y_2_8428 + 1;
            }
            x_3_8434 = x_3_8434 + 1;
        }
        ma_3831 = 0.0;
        mb_3832 = 0.0;
        m_3827.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3827.en_.set(Arr::<R<S24>>::of(vec![]));;
        i_4_8450 = 0;;
        'l8: while (i_4_8450 < 2) {
            c_3_8440 = 0;; y_3_8429 = 1;;
            'l9: while (y_3_8429 <= h_3809) {
                if (A_3824.get(((y_3_8429 * s_3810) + (if (i_4_8450 != 0) { (w_3808 - 1) } else { 2 }))) > 0.5) {
                    c_3_8440 = c_3_8440 + 1;
                }
                y_3_8429 = y_3_8429 + 1;
            }
            q_3_8459 = i64f({ let t11 = m_3827.L_.get(); let t12 = i_4_8450; let t13 = ((if (tr(k_3800.c_.get()) && ((c_3_8440 as f64) > (3.0 * sy_3807))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3806 * 1.1))) * self.f_cl_590_1((((c_3_8440 as f64) / 17.0) / sy_3807), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8470 = R::new(S24 { p_: JC::new(Ta::<i32>::new(((q_3_8459 * h_3809) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8459 * h_3809) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8459 * h_3809) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8459 as f64))) });;
            let _ = m_3827.en_.r().push(e_4_8470.clone());
            d_3_8438 = (((f_3799.storm_.get() * 5.0) + (f_3799.id_.get() % 97.0)) + ((i_4_8450 * 40) as f64));;
            x_4_8435 = 0;;
            'l10: while (x_4_8435 < q_3_8459) {
                u_3805 = (((x_4_8435 as f64) + 0.5) / (q_3_8459 as f64));;
                j_3_8456 = (w_3808 - 1).min((3 + i64f(m::round(((x_4_8435 as f64) * 1.35)))));;
                if (i_4_8450 != 0) {
                    j_3_8456 = ((w_3808 - 1) - j_3_8456);;
                }
                g_4_8463 = m::max(0.0, (1.0 - (1.12 * u_3805)));;
                a_3_8446 = self.f_cl_590_1((m::pow(g_4_8463, 0.95) * (1.0 + ((0.55 * u_3805) * ((self.f_nz_591(((((x_4_8435 as f64) * 0.17) / sx_3806) + d_3_8438), 3.0) * 2.0) + self.f_nz_591(((((x_4_8435 as f64) * 0.45) / sx_3806) + d_3_8438), 9.0))))), 0.05, 1);;
                a_4_8447 = (1.0 - ((1.0 - a_3_8446) * m::min(1.0, ((x_4_8435 as f64) / 3.0))));;
                b_3_8444 = (((25.5 - (4.0 * u_3805)) + (3.0 * self.f_nz_591(((((x_4_8435 as f64) * 0.09) / sx_3806) + d_3_8438), 20.0))) * sy_3807);;
                lo_3829 = { let a_ = -1.0; hi_3830 = a_; a_ };;
                y_4_8430 = (h_3809 - 1);;
                'l11: while (y_4_8430 >= 0) {
                    if (A_3824.get(((((y_4_8430 + 1) * s_3810) + j_3_8456) + 1)) > 0.5) {
                        if (hi_3830 < 0.0) {
                            hi_3830 = (y_4_8430 as f64);;
                        }
                        lo_3829 = (y_4_8430 as f64);;
                    } else {
                        if ((hi_3830 >= 0.0) && ((lo_3829 - (y_4_8430 as f64)) > (1.5 * sy_3807))) {
                            break 'l11;
                        }
                    }
                    y_4_8430 = y_4_8430 - 1;
                }
                if ((x_4_8435 != 0) && (hi_3830 >= 0.0)) {
                    lo_3829 = (ma_3831 + ((lo_3829 - ma_3831) * 0.25));;
                    hi_3830 = (mb_3832 + ((hi_3830 - mb_3832) * 0.25));;
                } else {
                    if (x_4_8435 != 0) {
                        lo_3829 = ma_3831;;
                        hi_3830 = mb_3832;;
                    }
                }
                ma_3831 = lo_3829;;
                mb_3832 = hi_3830;;
                e_4_8470.m_.r().set(x_4_8435, (0.85 * m::min(1.0, (((x_4_8435 + 1) as f64) / 4.0))));;
                y_5_8431 = 0;;
                'l12: while (y_5_8431 < h_3809) {
                    'c12: {
                        g_5_8464 = (b_3_8444 + ((((y_5_8431 as f64) + 0.5) - b_3_8444) / (if ((y_5_8431 as f64) < b_3_8444) { a_4_8447 } else { (0.2 + (0.8 * a_4_8447)) })));;
                        p_3_8453 = i64f(m::floor(g_5_8464));;
                        if (((p_3_8453 < 0) && (k_3800.c_.get() == 2.0)) && (p_3_8453 > (-5))) {
                            p_3_8453 = 0;;
                        }
                        c_4_8441 = ((y_5_8431 * q_3_8459) + x_4_8435);;
                        if ((p_3_8453 < 0) || (p_3_8453 >= h_3809)) {
                            e_4_8470.k_.r().seti(c_4_8441, 0);;
                            break 'c12;
                        }
                        e_4_8470.p_.r().seti(c_4_8441, ((p_3_8453 * w_3808) + j_3_8456));;
                        g_6_8465 = ((0.5 + (self.f_nz_591((((((x_4_8435 as f64) * 0.1) / sx_3806) + ((y_5_8431 as f64) * 0.05)) + d_3_8438), ((((y_5_8431 as f64) * 0.62) / sy_3807) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8435 as f64) * 0.31) / sx_3806) + d_3_8438), ((((y_5_8431 as f64) * 0.9) / sy_3807) + 31.0)) * 0.45));;
                        { let t14 = e_4_8470.k_.get(); let t15 = c_4_8441; let t16 = self.f_cl_590_0((((g_6_8465 + 0.62) - ((1.25 * u_3805) * m::sqrt(u_3805))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8453 as f64) < (lo_3829 - 1.0)) {
                            { let t17 = e_4_8470.k_.get(); let t18 = c_4_8441; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8435 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8466 = self.f_cl_590_0((((p_3_8453 as f64) - lo_3829) / m::max(1.0, (hi_3830 - lo_3829))), 0, 1);;
                        { let t21 = e_4_8470.v_.get(); let t22 = c_4_8441; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8466)) + (0.4 * self.f_nz_591(((((x_4_8435 as f64) * 0.13) / sx_3806) + d_3_8438), ((((y_5_8431 as f64) * 0.3) / sy_3807) + 50.0)))) + ((if ((((if (i_4_8450 != 0) { 1 } else { (-1) }) as f64) * f_3799.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3805 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8431 = y_5_8431 + 1;
                }
                x_4_8435 = x_4_8435 + 1;
            }
            i_4_8450 = i_4_8450 + 1;
        }
        m_3827.F_.set(Ta::<f32>::new(((w_3808 * h_3809) as f64)));;
        i_5_8451 = 0;;
        'l13: while (i_5_8451 < 2) {
            if !tr(m_3827.L_.r().get(i_5_8451)) {
                y_6_8432 = 0;;
                'l14: while (y_6_8432 < h_3809) {
                    'c14: {
                        x_5_8436 = 0;;
                        'l15: while ((x_5_8436 < w_3808) && (A_3824.get((((y_6_8432 + 1) * s_3810) + (if (i_5_8451 != 0) { (w_3808 - x_5_8436) } else { (x_5_8436 + 1) }))) < 0.3)) {
                            m_3827.F_.r().seti(((y_6_8432 * w_3808) + (if (i_5_8451 != 0) { ((w_3808 - 1) - x_5_8436) } else { x_5_8436 })), 1);;
                            x_5_8436 = x_5_8436 + 1;
                        }
                        if (x_5_8436 >= w_3808) {
                            break 'c14;
                        }
                        j_4_8457 = 0;;
                        'l16: while ((j_4_8457 < 26) && ((x_5_8436 + j_4_8457) < w_3808)) {
                            c_5_8442 = (if (i_5_8451 != 0) { (((w_3808 - 1) - x_5_8436) - j_4_8457) } else { (x_5_8436 + j_4_8457) });;
                            g_8_8467 = ((0.45 + (self.f_nz_591(((((c_5_8442 as f64) * 0.09) / sx_3806) + ((i_5_8451 * 40) as f64)), ((((y_6_8432 as f64) * 0.34) / sy_3807) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8442 as f64) * 0.3) / sx_3806), ((((y_6_8432 as f64) * 0.8) / sy_3807) + 90.0)) * 0.35));;
                            { let t24 = m_3827.F_.get(); let t25 = ((y_6_8432 * w_3808) + c_5_8442); let t26 = m::max(m_3827.F_.r().get(((y_6_8432 * w_3808) + c_5_8442)), (1.0 - self.f_cl_590_0((((j_4_8457 as f64) - (sx_3806 * ((6.5 * self.f_cl_590_2(g_8_8467, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8432 as f64) / sy_3807) - 25.5) - (2.0 * self.f_nz_591((((c_5_8442 as f64) * 0.1) / sx_3806), 7.0)))))) * self.f_cl_590_0(((((y_6_8432 as f64) / sy_3807) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8457 = j_4_8457 + 1;
                        }
                    }
                    y_6_8432 = y_6_8432 + 1;
                }
            }
            i_5_8451 = i_5_8451 + 1;
        }
        m_3827.c_.set(k_3800.c_.get());;
        p_4_8454 = ((if fl_3811 { (148.0 - (k_3800.f_.get() + 10.0)) } else { (k_3800.f_.get() + 10.0) }) * sx_3806);;
        q_4_8460 = (f_3799.free_.get()[1] - f_3799.free_.get()[0]);;
        f_3799.rest_.set(((((f_3799.free_.get()[0] + f_3799.free_.get()[1]) / 2.0) - p_4_8454) + (((v3_3804 - 0.5) * q_4_8460) * 0.4)));;
        lo_3_8475 = ((f_3799.x1_.get() - (w_3808 as f64)) + 4.0);;
        hi_3_8473 = (f_3799.x0_.get() - 4.0);;
        if !tr(k_3800.c_.get()) {
            lo_3_8475 = { let a_ = f_3799.rest_.get(); hi_3_8473 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3799.rest_.get(), lo_3_8475, hi_3_8473))) as f64); f_3799.rest_.set(t27); };
        m_3827.Y_.set((i64f(m::round(((f_3799.base_.get() - (30.0 * sy_3807)) + ((v2_3803 - 0.5) * 1.6)))) as f64));;
        f_3799.row_.set(0.0);;
        f_3799.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3739: i64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { (a_3740 as f64) } else { (if ((v_3739 as f64) > b_3741) { b_3741 } else { (v_3739 as f64) }) });
    }

    fn f_step_599(&self, f_3833: &R<S16>, w_3834: f64, t_3835: f64) -> R<S16> {
        let mut dt_3836: f64 = f64::NAN;
        let mut u_3837: f64 = f64::NAN;
        let mut i_3838: f64 = f64::NAN;
        let mut p_3839: f64 = f64::NAN;
        let mut a_3840: f64 = f64::NAN;
        let mut m_3841: R<S23> = <R<S23>>::u();
        let mut k_3842: f64 = f64::NAN;
        let mut x_3843: f64 = f64::NAN;
        let mut n_3844: f64 = f64::NAN;
        let mut w_2_8476: f64 = f64::NAN;
        let mut p_2_8477: i64 = 0;
        let mut p_3_8478: f64 = f64::NAN;
        let mut p_4_8479: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8480: i64 = 0;
        let mut a_3_8481: f64 = f64::NAN;
        let mut u_2_8482: f64 = f64::NAN;
        let mut u_3_8483: f64 = f64::NAN;
        let mut u_4_8484: f64 = f64::NAN;
        let mut i_3_8486: i64 = 0;
        let mut k_3_8488: f64 = f64::NAN;
        let mut k_4_8489: f64 = f64::NAN;
        dt_3836 = (t_3835 - f_3833.t_.get());
        f_3833.t_.set(t_3835);;
        if !((dt_3836 > 0.0) && (dt_3836 < 0.3)) {
            dt_3836 = (if (dt_3836 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8476 = self.f_cl_590_0(w_3834, 0, 1);;
        if !tr(f_3833.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3833.w_.set(t2); t2 }; f_3833.bolt_.set(t1); t1 }; f_3833.flash_.set(t0); };
            if (w_2_8476 < 0.004) {
                f_3833.born_.set(1.0);;
                return f_3833.clone();
            }
            f_3833.on_.set(1.0);;
            {  let t3 = f_3833.storm_.get(); let n_ = t3 + 1.0; f_3833.storm_.set(n_);  };
            {  let t4 = self.f_pick_596(f_3833.id_.get(), f_3833.storm_.get(), f_3833.only_.get()); f_3833.kind_.set(t4); };
            f_3833.side_.set(1.0);;
            f_3833.clk_.set(1e-9);;
            f_3833.nb_.set(0.0);;
            {  let t5 = (2.2 + (self.f_hs_588_1(f_3833.id_.get(), f_3833.storm_.get()) * 1.6)); f_3833.tb_.set(t5); };
            f_3833.ub_.set(9.01);;
            f_3833.bid_.set(-1.0);;
            f_3833.u_.set((if tr(f_3833.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8476) + 1e-9) }));;
            self.f_fit_598(&f_3833);
        }
        m_3841 = f_3833.m_.get();;
        f_3833.born_.set(1.0);;
        p_3839 = (1.0 - w_2_8476);;
        a_3840 = (dt_3836 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3839 - f_3833.u_.get()))))), ((0.03 + (0.7 * (if (f_3833.side_.get() > 0.0) { (1.03 - f_3833.u_.get()) } else { (f_3833.u_.get() + 0.02) }))) + (if (f_3833.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3833.u_.set((if (p_3839 > f_3833.u_.get()) { m::min(p_3839, (f_3833.u_.get() + a_3840)) } else { m::max(p_3839, (f_3833.u_.get() - a_3840)) }));;
        f_3833.w_.set(w_2_8476);;
        u_3837 = self.f_cl_590_0(((f_3833.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3837 >= 0.999) && (w_2_8476 < 0.004)) {
            f_3833.on_.set(0.0);;
            {  let t6 = {  let t7 = 1e-9; f_3833.bolt_.set(t7); t7 }; f_3833.flash_.set(t6); };
            return f_3833.clone();
        }
        f_3833.sl_.set(u_3837);;
        if (u_3837 == 0.0) {
            f_3833.side_.set(-1.0);;
        }
        n_3844 = (f_3833.from_.get() * f_3833.side_.get());;
        f_3833.X_.set(((f_3833.rest_.get() + (if (n_3844 < 0.0) { ((-u_3837) * ((((f_3833.rest_.get() + m_3841.w_.get()) + m_3841.L_.r().get(1)) - f_3833.x0_.get()) + 1.0)) } else { (u_3837 * (((f_3833.x1_.get() - f_3833.rest_.get()) + m_3841.L_.r().get(0)) + 1.0)) })) + (((1.0 - u_3837) * 1.8) * m::sin(((t_3835 * 0.045) + f_3833.id_.get())))));;
        if ((w_2_8476 > 0.8) && (u_3837 < 0.2)) {
            {  let t8 = f_3833.clk_.get(); let t9 = (t8 + dt_3836); f_3833.clk_.set(t9);  };
        }
        {  let t10 = f_3833.ub_.get(); let t11 = (t10 + dt_3836); f_3833.ub_.set(t11);  };
        if (((f_3833.clk_.get() >= f_3833.tb_.get()) && (w_2_8476 > 0.8)) && (u_3837 < 0.2)) {
            i_3838 = ((f_3833.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3833.id_.get() + 5.0), f_3833.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3833.tb_.get(); let t13 = (t12 + self.g_GAP_3710.getf(i_3838)); f_3833.tb_.set(t13);  };
            f_3833.bs_.set(i_3838);;
            f_3833.ub_.set(0.0);;
            k_3842 = f_3833.last_.get();;
            a_2_8480 = 0;;
            'l1: while (a_2_8480 < 6) {
                x_3843 = (0.08 + (0.84 * self.f_hs_588_1(((f_3833.id_.get() + (f_3833.storm_.get() * 7.0)) + ((a_2_8480 * 3) as f64)), f_3833.nb_.get())));;
                if (m::abs((x_3843 - k_3842)) > 0.2) {
                    p_2_8477 = i64f(m::round(((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))) - f_3833.X_.get())));;
                    if (((p_2_8477 > 0) && ((p_2_8477 as f64) < m_3841.w_.get())) && (((m_3841.by_.r().geti(p_2_8477) - m_3841.ty_.r().geti(p_2_8477)) as f64) > (5.0 * m_3841.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8480 = a_2_8480 + 1;
            }
            f_3833.last_.set(x_3843);;
            f_3833.px_.set((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))));;
            p_3_8478 = self.f_cl_590_4(i64f(m::round((f_3833.px_.get() - f_3833.X_.get()))), 0, (m_3841.w_.get() - 1.0));;
            {  let t14 = (if (m_3841.by_.r().getif(p_3_8478) < 0) { (f_3833.base_.get() - (8.0 * m_3841.sy_.get())) } else { ((m_3841.Y_.get() + (m_3841.ty_.r().getif(p_3_8478) as f64)) + (((m_3841.by_.r().getif(p_3_8478) - m_3841.ty_.r().getif(p_3_8478)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3833.nb_.get(), f_3833.id_.get()))))) }); f_3833.py_.set(t14); };
            {  let t15 = f_3833.nb_.get(); let n_ = t15 + 1.0; f_3833.nb_.set(n_);  };
        }
        a_3_8481 = 0.0;;
        f_3833.bolt_.set(1e-9);;
        if (f_3833.ub_.get() < 2.4) {
            p_4_8479 = self.g_PUL_3712.getf(((((f_3833.nb_.get() * 2.0) + f_3833.id_.get()) + f_3833.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                p_4_8479 = self.g_PUL_3712.get(((i32f(f_3833.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8486 = 0;;
            'l2: while (i_3_8486 < p_4_8479.len()) {
                'c2: {
                    u_2_8482 = (f_3833.ub_.get() - p_4_8479.at(i_3_8486)[0]);;
                    if (u_2_8482 < 0.0) {
                        break 'c2;
                    }
                    u_3_8483 = ((if (u_2_8482 < 0.07) { (u_2_8482 / 0.07) } else { m::exp(((-(u_2_8482 - 0.07)) * 4.2)) }) * p_4_8479.at(i_3_8486)[1]);;
                    if (u_3_8483 >= a_3_8481) {
                        a_3_8481 = u_3_8483;;
                        {  let t16 = ((if (((i_3_8486 != 0) && same(f_3833.bid_.get(), f_3833.nb_.get())) && tr(f_3833.pn_.get())) { f_3833.bx_.get() } else { f_3833.px_.get() }) + (((self.f_hs_588_0(f_3833.nb_.get(), i_3_8486) - 0.5) * 17.0) * m_3841.sx_.get())); f_3833.fx_.set(t16); };
                        {  let t17 = (f_3833.py_.get() + (((self.f_hs_588_0(f_3833.nb_.get(), (i_3_8486 + 5)) - 0.5) * 6.0) * m_3841.sy_.get())); f_3833.fy_.set(t17); };
                    }
                }
                i_3_8486 = i_3_8486 + 1;
            }
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                u_4_8484 = ((f_3833.ub_.get() - p_4_8479.at(1)[0]) - 0.03);;
                k_3_8488 = (0.11 + (0.09 * self.f_hs_588_0(f_3833.nb_.get(), 9)));;
                if (u_4_8484 >= 0.0) {
                    f_3833.bolt_.set((if (u_4_8484 < k_3_8488) { 1.0 } else { m::exp(((-(u_4_8484 - k_3_8488)) * 6.0)) }));;
                }
                if (f_3833.bolt_.get() < 0.03) {
                    f_3833.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8489 = (self.f_cl_590_0(((w_2_8476 - 0.7) * 5.0), 0, 1) * f_3833.gain_.get());;
        f_3833.flash_.set((if (a_3_8481 < 0.02) { 1e-9 } else { (a_3_8481 * k_4_8489) }));;
        {  let t18 = f_3833.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8489)); f_3833.bolt_.set(t19);  };
        return f_3833.clone();
    }

    fn f_storm__921(&self, st_6571: &R<S6>, on_6572: bool, dt_6573: f64, t_6574: f64) -> R<S16> {
        let mut f_6575: R<S16> = <R<S16>>::u();
        f_6575 = { let t0 = st_6571.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S22 { id_: Cell::new(Sym(138)), x0_: Cell::new(62.0), x1_: Cell::new(122.0), y0_: Cell::new(5.0), y1_: Cell::new(31.0), top_: Cell::new(6.0), base_: Cell::new(17.0), ground_: Cell::new(23.0), light_: Cell::new(-1.0), from_: Cell::new(1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(0.15), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(140)), free_: Cell::new([68.0, 114.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(139)) })); st_6571.sfr_.set(t1.clone()); t1 } } };
        {  let t2 = (if (st_6571.stw_.get().is_nan()) { ((if on_6572 { 1 } else { 0 }) as f64) } else { self.f_clamp_2_0((st_6571.stw_.get() + (if on_6572 { (dt_6573 / 4.0) } else { ((-dt_6573) / 6.0) })), 0, 1) }); st_6571.stw_.set(t2); };
        let _ = self.f_step_599(&f_6575, ((st_6571.stw_.get() * st_6571.stw_.get()) * (3.0 - (2.0 * st_6571.stw_.get()))), t_6574);
        {  let t3 = (if (st_6571.dfa_.get().is_nan()) { ((if tr(f_6575.on_.get()) { 0 } else { 1 }) as f64) } else { self.f_clamp_2_0((st_6571.dfa_.get() + ((if tr(f_6575.on_.get()) { (-dt_6573) } else { dt_6573 }) / 1.5)), 0, 1) }); st_6571.dfa_.set(t3); };
        return f_6575.clone();
    }

    fn f_ease_988(&self, page_7179: Sym, tn_7180: i64) {
        let mut st_7181: R<S6> = <R<S6>>::u();
        let mut pg_7182: Sym = Sym(0);
        let mut i_7183: i64 = 0;
        let mut q_7184: f64 = f64::NAN;
        let mut tp_7185: Arr<f64> = <Arr<f64>>::u();
        let mut f5_7186: f64 = f64::NAN;
        let mut g_7187: Ta<f64> = <Ta<f64>>::u();
        let mut gr_7188: Arr<f64> = <Arr<f64>>::u();
        let mut L_7189: Arr<Ta<f64>> = <Arr<Ta<f64>>>::u();
        let mut sf_7191: R<S16> = <R<S16>>::u();
        let mut i_2_9999: i64 = 0;
        let mut i_3_10000: i64 = 0;
        let mut i_4_10001: i64 = 0;
        let mut q_2_10002: f64 = f64::NAN;
        let mut q_3_10003: f64 = f64::NAN;
        let mut q_4_10004: f64 = f64::NAN;
        st_7181 = self.g_ST_6317.get();
        pg_7182 = self.st.cat(page_7179, self.st.num((tn_7180 as f64)));
        tp_7185 = self.f_palN_908(pg_7182);
        f5_7186 = (1.0 - m::exp(((-self.g_DT_6315.get()) * 0.5)));
        g_7187 = Ta::<f64>::new(17.0);
        gr_7188 = self.g_GR_6292.dg(page_7179);
        L_7189 = st_7181.L_.get();
        if !L_7189.clone().some() {
            L_7189 = {  let t0 = Arr::<Ta<f64>>::of(vec![Ta::<f64>::from(&tp_7185), Ta::<f64>::from(&tp_7185)]); st_7181.L_.set(t0.clone()); t0 };;
        }
        i_7183 = 0;;
        'l1: while (i_7183 < 18) {
            { let t1 = L_7189.get(0); let t2 = i_7183; let t3 = t1.get(t2); let t4 = (t3 + ((tp_7185.get(i_7183) - L_7189.at(0).get(i_7183)) * f5_7186)); t1.set(t2, t4);  };
            { let t5 = L_7189.get(1); let t6 = i_7183; let t7 = t5.get(t6); let t8 = (t7 + ((L_7189.at(0).get(i_7183) - L_7189.at(1).get(i_7183)) * f5_7186)); t5.set(t6, t8);  };
            i_7183 = i_7183 + 1;
        }
        i_2_9999 = 0;;
        'l2: while (i_2_9999 < 17) {
            { let t9 = i_2_9999; let t10 = self.f_es_910_0(i_2_9999, gr_7188.get(i_2_9999), self.g_RATE_6311.get(i_2_9999)); g_7187.set(t9, t10); };
            i_2_9999 = i_2_9999 + 1;
        }
        self.g_G_6318.set({ let t11: Sym = page_7179; let t12: Sym = pg_7182; let t13: f64 = (tn_7180 as f64); let t14: Ta<f64> = g_7187.clone(); let t15: Arr<f64> = self.f_pc_989(0, &L_7189); let t16: Arr<f64> = self.f_pc_989(1, &L_7189); let t17: Arr<f64> = self.f_pc_989(2, &L_7189); let t18: Arr<f64> = self.f_pc_989(3, &L_7189); let t19: Arr<f64> = self.f_pc_989(4, &L_7189); let t20: Arr<f64> = self.f_pc_989(5, &L_7189); let t21: NMap<Arr<f64>> = <NMap<Arr<f64>>>::of(); let t22: f64 = self.f_es_910_1(20, (if (tn_7180 == 1) { 1 } else { 0 }), 0.5); let t23: f64 = self.f_es_910_1(21, (if (tn_7180 == 2) { 1 } else { 0 }), 0.5); let t25: f64 = self.f_es_910_0(22, { let t24 = self.g_LAMP_6424.dg(pg_7182); if tr(t24) { t24 } else { 0.001 } }, 0.6); let t26: f64 = self.f_es_910_1(23, (if (page_7179 == Sym(82)) { 1 } else { 0 }), 0.5); let t27: f64 = 0.0; let t28: f64 = 0.0; let t29: f64 = 0.0; let t30: f64 = 1e-9; let t31: f64 = f64::NAN; let t32: f64 = 0.0; let t33: f64 = 0.0; let t34: f64 = 0.0; let t35: f64 = 0.0; let t36: f64 = 0.0; let t37: f64 = 0.0; let t38: f64 = 0.0; let t39: f64 = 0.0; let t40: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u(); R::new(S20 { page_: Cell::new(t11), pg_: Cell::new(t12), tn_: Cell::new(t13), g_: JC::new(t14), s0_: JC::new(t15), s1_: JC::new(t16), ld_: JC::new(t17), lr_: JC::new(t18), bm_: JC::new(t19), wt_: JC::new(t20), mO_: JC::new(t21), du_: Cell::new(t22), ni_: Cell::new(t23), lamp_: Cell::new(t25), pw_: Cell::new(t26), au_: Cell::new(t27), moon_: Cell::new(t28), tw_: Cell::new(t29), fl_: Cell::new(t30), fx_: Cell::new(t31), gu_: Cell::new(t32), bend_: Cell::new(t33), size_: Cell::new(t34), fire_: Cell::new(t35), warm_: Cell::new(t36), slip_: Cell::new(t37), drip_: Cell::new(t38), rock_: Cell::new(t39), FC_: JC::new(t40) }) });;
        { let t41 = self.g_G_6318.get(); let t42 = self.f_es_910_1(24, (if (pg_7182 == Sym(137)) { 1 } else { 0 }), 0.45); t41.au_.set(t42); };
        { let t43 = self.g_G_6318.get(); let t44 = self.f_es_910_1(26, (if re_test("[PWH]", &self.st.str(page_7179)) { 1 } else { 0 }), 0.5); t43.moon_.set(t44); };
        self.g_G_6318.r().size_.set(g_7187.get(16));;
        q_7184 = (self.g_TT_6314.get() / 6.1);;
        i_3_10000 = i64f(m::floor(q_7184));;
        q_7184 = (q_7184 - (i_3_10000 as f64));;
        { let t45 = self.g_G_6318.get(); let t46 = ((self.f_sm_904_0(q_7184, 0.05, 0.3) * (1.0 - self.f_sm_904_0(q_7184, 0.42, 0.9))) * (0.7 + (0.3 * self.f_hs_901_1(i_3_10000)))); t45.gu_.set(t46); };
        self.g_G_6318.r().bend_.set(((if (g_7187.get(13) > 0.2) { ((g_7187.get(13) - 0.2) * (0.28 + (0.75 * self.g_G_6318.r().gu_.get()))) } else { 0.0 }) + (0.05 * m::sin((self.g_TT_6314.get() * 0.6)))));;
        q_2_10002 = self.f_pile_970();;
        { let t47 = self.g_G_6318.get(); let t48 = (((g_7187.get(16) * ((((((0.3 + (0.18 * g_7187.get(10))) + (0.42 * self.g_G_6318.r().du_.get())) + (0.62 * self.g_G_6318.r().ni_.get())) + ((0.3 * g_7187.get(11)) * (1.0 - self.g_G_6318.r().ni_.get()))) + (0.1 * g_7187.get(4))) + (0.12 * g_7187.get(2)))) * ((0.94 + (0.12 * self.f_vn_903_1((self.g_TT_6314.get() * 0.9), 5))) + (0.07 * self.f_vn_903_1((self.g_TT_6314.get() * 2.1), 9)))) * (1.0 + (0.22 * (if (q_2_10002 < 0.6) { self.f_sm_904_0(q_2_10002, 0.1, 0.6) } else { (1.0 - self.f_sm_904_1(q_2_10002, 0.8, 5)) })))); t47.fire_.set(t48); };
        self.g_G_6318.r().fire_.set(m::min(self.g_G_6318.r().fire_.get(), 1.15));;
        { let t49 = self.g_G_6318.get(); let t50 = self.f_clamp_2_0((self.g_G_6318.r().fire_.get() * ((0.25 + (0.6 * self.g_G_6318.r().ni_.get())) + (0.3 * self.g_G_6318.r().du_.get()))), 0, 1); t49.warm_.set(t50); };
        { let t51 = self.g_G_6318.get(); let t52 = (self.f_clamp_2_0((g_7187.get(8) * 2.0), 0, 1) * (1.0 - (g_7187.get(4) * 0.5))); t51.drip_.set(t52); };
        if self.g_FIRST_6316.get() {
            st_7181.tw_.set(((if (page_7179 == Sym(73)) { 1 } else { 0 }) as f64));;
            st_7181.climb_.set((if (page_7179 == Sym(80)) { 0.35 } else { 0.0 }));;
            st_7181.pud_.set(((if (page_7179 == Sym(70)) { 1 } else { 0 }) as f64));;
        }
        {  let t53 = self.f_clamp_2_0((st_7181.tw_.get() + (if (page_7179 == Sym(73)) { (self.g_DT_6315.get() / 9.0) } else { ((-self.g_DT_6315.get()) / 7.0) })), 0, 1); st_7181.tw_.set(t53); };
        self.g_G_6318.r().tw_.set(st_7181.tw_.get());;
        {  let t54 = self.f_clamp_2_0((st_7181.climb_.get() + (if (page_7179 == Sym(80)) { (self.g_DT_6315.get() / 70.0) } else { ((-self.g_DT_6315.get()) / 12.0) })), 0, 1); st_7181.climb_.set(t54); };
        {  let t55 = self.f_clamp_2_0((st_7181.pud_.get() + (if (g_7187.get(2) > 0.5) { (self.g_DT_6315.get() / 14.0) } else { ((-self.g_DT_6315.get()) / 16.0) })), 0, 1); st_7181.pud_.set(t55); };
        {  let t56 = st_7181.dr_.get(); let t57 = (t56 + (self.g_DT_6315.get() * (1.0 + (g_7187.get(13) * 4.0)))); st_7181.dr_.set(t57);  };
        {  let t58 = st_7181.wv_.get(); let t59 = (t58 + (self.g_DT_6315.get() * (0.7 + (g_7187.get(13) * 1.9)))); st_7181.wv_.set(t59);  };
        {  let t60 = st_7181.sf_.get(); let t61 = (t60 + self.g_DT_6315.get()); st_7181.sf_.set(t61);  };
        q_3_10003 = ((if (g_7187.get(13) > 0.35) { (((g_7187.get(13) - 0.3) * self.g_G_6318.r().gu_.get()) * 0.32) } else { 0.0 }) + (0.005 * m::sin((self.g_TT_6314.get() * 1.55))));;
        {  let t62 = st_7181.rv_.get(); let t63 = (t62 + (((((-st_7181.rk_.get()) * 2.6) + q_3_10003) - (st_7181.rv_.get() * 0.35)) * self.g_DT_6315.get())); st_7181.rv_.set(t63);  };
        {  let t64 = st_7181.rk_.get(); let t65 = (t64 + (st_7181.rv_.get() * self.g_DT_6315.get())); st_7181.rk_.set(t65);  };
        { let t66 = self.g_G_6318.get(); let t67 = (self.f_clamp_2_1(st_7181.rk_.get(), (-0.13), 0.13) + (0.018 * m::sin((self.g_TT_6314.get() * 1.55)))); t66.rock_.set(t67); };
        i_4_10001 = i64f(m::floor((self.g_TT_6314.get() / 7.2)));;
        q_4_10004 = (((self.g_TT_6314.get() - ((i_4_10001 as f64) * 7.2)) - 1.0) - (self.f_hs_901_1(i_4_10001) * 1.2));;
        { let t68 = self.g_G_6318.get(); let t69 = ((self.f_es_910_0(25, (if (page_7179 == Sym(73)) { 1.0 } else { (if (page_7179 == Sym(85)) { 0.4 } else { 0.0 }) }), 0.5) * vg(&([1.0, 0.65, 0.85, 0.55, 0.95]), (i_4_10001 % 5))) * m::max(self.f_pulse_920(q_4_10004), (if (((i_4_10001 % 5) == 1) || ((i_4_10001 % 5) == 3)) { 0.0 } else { (0.7 * self.f_pulse_920((q_4_10004 - 0.9))) }))); t68.fl_.set(t69); };
        sf_7191 = self.f_storm__921(&st_7181, (page_7179 == Sym(73)), self.g_DT_6315.get(), self.g_TT_6314.get());
        if (tr(sf_7191.on_.get()) && (page_7179 != Sym(85))) {
            self.g_G_6318.r().fl_.set(sf_7191.flash_.get());;
        }
    }

    fn f_C_1_2(&self, h_318: &Arr<f64>) -> Arr<f64> {
        let mut c_319: f64 = f64::NAN;
        let mut v_320: f64 = f64::NAN;
        return h_318.clone();
    }

    fn f_mix_4(&self, a_327: &Arr<f64>, b_328: &Arr<f64>, t_329: f64) -> Arr<f64> {
        let mut a_2_7262: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_7263: Arr<f64> = <Arr<f64>>::u();
        a_2_7262 = self.f_C_1_2(&a_327);;
        b_2_7263 = self.f_C_1_2(&b_328);;
        return Arr::<f64>::of(vec![(i64f(m::round((a_2_7262.get(0) + ((b_2_7263.get(0) - a_2_7262.get(0)) * t_329)))) as f64), (i64f(m::round((a_2_7262.get(1) + ((b_2_7263.get(1) - a_2_7262.get(1)) * t_329)))) as f64), (i64f(m::round((a_2_7262.get(2) + ((b_2_7263.get(2) - a_2_7262.get(2)) * t_329)))) as f64)]);
    }

    fn f_fl__615(&self, v_4083: f64) -> f64 {
        let mut n_4084: i64 = 0;
        n_4084 = (i32f(v_4083) | i32i(0));
        return ((if (v_4083 < (n_4084 as f64)) { (n_4084 - 1) } else { n_4084 }) as f64);
    }

    fn f_rect_617(&self, x_4090: f64, y_4091: f64, w_4092: f64, h_4093: f64, c_4094: &Arr<f64>, a_4095: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4094 = c_4094.clone();
        let mut xa_4096: f64 = f64::NAN;
        let mut xb_4097: f64 = f64::NAN;
        let mut ya_4098: f64 = f64::NAN;
        let mut yb_4099: f64 = f64::NAN;
        let mut i_4100: f64 = f64::NAN;
        let mut j_4101: f64 = f64::NAN;
        let mut n_4102: f64 = f64::NAN;
        let mut r_4103: f64 = f64::NAN;
        let mut g_4104: f64 = f64::NAN;
        let mut b_4105: f64 = f64::NAN;
        let mut f_4106: bool = false;
        let mut x_2_8598: f64 = f64::NAN;
        let mut y_2_8599: f64 = f64::NAN;
        let mut w_2_8600: i64 = 0;
        let mut h_2_8601: i64 = 0;
        x_2_8598 = self.f_fl__615(x_4090);;
        y_2_8599 = self.f_fl__615(y_4091);;
        w_2_8600 = i64f(m::ceil(w_4092));;
        h_2_8601 = i64f(m::ceil(h_4093));;
        xa_4096 = (if (x_2_8598 < self.g_clip_6.x0_.get()) { self.g_clip_6.x0_.get() } else { x_2_8598 });
        xb_4097 = (if ((x_2_8598 + (w_2_8600 as f64)) > self.g_clip_6.x1_.get()) { self.g_clip_6.x1_.get() } else { (x_2_8598 + (w_2_8600 as f64)) });
        ya_4098 = (if (y_2_8599 < self.g_clip_6.y0_.get()) { self.g_clip_6.y0_.get() } else { y_2_8599 });
        yb_4099 = (if ((y_2_8599 + (h_2_8601 as f64)) > self.g_clip_6.y1_.get()) { self.g_clip_6.y1_.get() } else { (y_2_8599 + (h_2_8601 as f64)) });
        r_4103 = c_4094.get(0);
        g_4104 = c_4094.get(1);
        b_4105 = c_4094.get(2);
        f_4106 = (a_4095.is_nan() || (a_4095 >= 1.0));
        if (!f_4106 && !(a_4095 > 0.0)) {
            return;
        }
        j_4101 = ya_4098;;
        'l1: while (j_4101 < yb_4099) {
            n_4102 = xa_4096;; i_4100 = (((j_4101 * 128.0) + xa_4096) * 3.0);;
            'l2: while (n_4102 < xb_4097) {
                if f_4106 {
                    l_g_fb_5.setf(i_4100, r_4103);;
                    l_g_fb_5.setf((i_4100 + 1.0), g_4104);;
                    l_g_fb_5.setf((i_4100 + 2.0), b_4105);;
                } else {
                    l_g_fb_5.setif(i_4100, (i32f((((l_g_fb_5.getif(i_4100) as f64) + ((r_4103 - (l_g_fb_5.getif(i_4100) as f64)) * a_4095)) + 0.5)) | i32i(0)));;
                    l_g_fb_5.setif((i_4100 + 1.0), (i32f((((l_g_fb_5.getif((i_4100 + 1.0)) as f64) + ((g_4104 - (l_g_fb_5.getif((i_4100 + 1.0)) as f64)) * a_4095)) + 0.5)) | i32i(0)));;
                    l_g_fb_5.setif((i_4100 + 2.0), (i32f((((l_g_fb_5.getif((i_4100 + 2.0)) as f64) + ((b_4105 - (l_g_fb_5.getif((i_4100 + 2.0)) as f64)) * a_4095)) + 0.5)) | i32i(0)));;
                }
                n_4102 = n_4102 + 1.0; i_4100 = (i_4100 + 3.0);;
            }
            j_4101 = j_4101 + 1.0;
        }
    }

    fn f_hl_618_0(&self, x_4107: f64, y_4108: f64, w_4109: f64, c_4110: &Arr<f64>, a_4111: f64) {
        self.f_rect_617(x_4107, y_4108, w_4109, 1.0, &c_4110, a_4111);
    }

    fn f_px_616_0(&self, x_4085: f64, y_4086: f64, c_4087: [f64; 3], a_4088: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4087 = c_4087;
        let mut i_4089: f64 = f64::NAN;
        let mut x_2_8596: f64 = f64::NAN;
        let mut y_2_8597: f64 = f64::NAN;
        x_2_8596 = self.f_fl__615(x_4085);;
        y_2_8597 = self.f_fl__615(y_4086);;
        if ((((x_2_8596 < self.g_clip_6.x0_.get()) || (x_2_8596 >= self.g_clip_6.x1_.get())) || (y_2_8597 < self.g_clip_6.y0_.get())) || (y_2_8597 >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4089 = (((y_2_8597 * 128.0) + x_2_8596) * 3.0);
        if (a_4088.is_nan() || (a_4088 >= 1.0)) {
            l_g_fb_5.setf(i_4089, c_4087[0]);;
            l_g_fb_5.setf((i_4089 + 1.0), c_4087[1]);;
            l_g_fb_5.setf((i_4089 + 2.0), c_4087[2]);;
        } else {
            if (a_4088 > 0.0) {
                l_g_fb_5.setif(i_4089, (i32f((((l_g_fb_5.getif(i_4089) as f64) + ((c_4087[0] - (l_g_fb_5.getif(i_4089) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.setif((i_4089 + 1.0), (i32f((((l_g_fb_5.getif((i_4089 + 1.0)) as f64) + ((c_4087[1] - (l_g_fb_5.getif((i_4089 + 1.0)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.setif((i_4089 + 2.0), (i32f((((l_g_fb_5.getif((i_4089 + 2.0)) as f64) + ((c_4087[2] - (l_g_fb_5.getif((i_4089 + 2.0)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_aurora_924(&self) {
        let l_g_AUR_6346 = self.g_AUR_6346.sl();
        let mut a_6592: f64 = f64::NAN;
        let mut x_6593: i64 = 0;
        let mut y_6594: i64 = 0;
        let mut b_6595: f64 = f64::NAN;
        let mut h_6596: f64 = f64::NAN;
        let mut k_6597: i64 = 0;
        let mut q_6598: f64 = f64::NAN;
        let mut r_6599: f64 = f64::NAN;
        let mut z_6600: f64 = f64::NAN;
        let mut i_6601: i64 = 0;
        let mut f_6602: Ta<u8> = <Ta<u8>>::u();
        let mut x_2_9668: i64 = 0;
        let mut z_2_9669: f64 = f64::NAN;
        let mut z_3_9670: f64 = f64::NAN;
        let mut r_2_9673: f64 = f64::NAN;
        let mut r_3_9674: f64 = f64::NAN;
        a_6592 = self.g_G_6318.r().au_.get();
        f_6602 = self.g_fb_5.clone();
        x_6593 = 0;;
        'l1: while (x_6593 < 60) {
            l_g_AUR_6346.seti(x_6593, 0);;
            x_6593 = x_6593 + 1;
        }
        if (a_6592 < 0.02) {
            return;
        }
        k_6597 = 0;;
        'l2: while (k_6597 < 2) {
            x_2_9668 = 0;;
            'l3: while (x_2_9668 < 60) {
                'c3: {
                    z_6600 = ((x_2_9668 as f64) + (self.g_TT_6314.get() * (if (k_6597 != 0) { (-0.9) } else { 1.3 })));;
                    b_6595 = ((((if (k_6597 != 0) { 14 } else { 21 }) as f64) + (3.4 * m::sin(((z_6600 * 0.085) + ((k_6597 * 2) as f64))))) + (1.6 * m::sin(((z_6600 * 0.19) + (self.g_TT_6314.get() * 0.11)))));;
                    r_6599 = (0.35 + (0.65 * self.f_vn_903_0(((z_6600 / 3.2) + ((k_6597 * 40) as f64)), (self.g_TT_6314.get() * 0.16))));;
                    q_6598 = (((a_6592 * r_6599) * (if (k_6597 != 0) { 0.55 } else { 0.95 })) * (0.55 + (0.45 * m::sin(((((x_2_9668 as f64) * 0.07) + (self.g_TT_6314.get() * 0.2)) + ((k_6597 * 3) as f64))))));;
                    if (q_6598 < 0.03) {
                        break 'c3;
                    }
                    { let t0 = x_2_9668; let t1 = l_g_AUR_6346.get(t0); let t2 = (t1 + q_6598); l_g_AUR_6346.set(t0, t2);  };
                    h_6596 = (11.0 + (7.0 * self.f_vn_903_1((z_6600 / 6.0), (7 + k_6597))));;
                    y_6594 = 5.max(i64f(m::floor((b_6595 - h_6596))));;
                    'l4: while ((y_6594 as f64) <= b_6595) {
                        r_2_9673 = m::max(0.0, (((y_6594 as f64) - (b_6595 - h_6596)) / h_6596));;
                        r_3_9674 = ((m::pow(r_2_9673, 1.5) * q_6598) * 1.8);;
                        i_6601 = ((((y_6594 * 128) + 62) + x_2_9668) * 3);;
                        z_2_9669 = (1.0 - ((b_6595 - (y_6594 as f64)) / h_6596));;
                        f_6602.set(i_6601, m::min(255.0, ((f_6602.geti(i_6601) as f64) + (r_3_9674 * (70.0 + (110.0 * (1.0 - z_2_9669)))))));;
                        f_6602.set((i_6601 + 1), m::min(255.0, ((f_6602.geti((i_6601 + 1)) as f64) + (r_3_9674 * (90.0 + (165.0 * z_2_9669))))));;
                        f_6602.set((i_6601 + 2), m::min(255.0, ((f_6602.geti((i_6601 + 2)) as f64) + (r_3_9674 * (130.0 + (30.0 * (1.0 - z_2_9669)))))));;
                        z_3_9670 = ((x_2_9668 as f64) + (self.g_TT_6314.get() * (if (k_6597 != 0) { (-0.9) } else { 1.3 })));;
                        y_6594 = y_6594 + 1;
                    }
                }
                x_2_9668 = x_2_9668 + 1;
            }
            k_6597 = k_6597 + 1;
        }
    }

    fn f_lite_907(&self, cx_6459: i64, cy_6460: f64, rx_6461: f64, ry_6462: i64, g_6463: f64, r1_6464: f64, g1_6465: f64, b1_6466: f64) {
        let mut ya_6467: f64 = f64::NAN;
        let mut yb_6468: f64 = f64::NAN;
        let mut xa_6469: f64 = f64::NAN;
        let mut xb_6470: f64 = f64::NAN;
        let mut x_6471: f64 = f64::NAN;
        let mut y_6472: f64 = f64::NAN;
        let mut d_6473: f64 = f64::NAN;
        let mut v_6474: f64 = f64::NAN;
        let mut i_6475: f64 = f64::NAN;
        let mut f_6476: Ta<u8> = <Ta<u8>>::u();
        let mut d_2_9611: f64 = f64::NAN;
        let mut d_3_9612: f64 = f64::NAN;
        if (g_6463 < 0.02) {
            return;
        }
        ya_6467 = m::max(self.g_clip_6.y0_.get(), (i64f(m::ceil((cy_6460 - (ry_6462 as f64)))) as f64));
        yb_6468 = m::min((self.g_clip_6.y1_.get() - 1.0), (i64f(m::floor((cy_6460 + (ry_6462 as f64)))) as f64));
        xa_6469 = m::max(self.g_clip_6.x0_.get(), (i64f(m::ceil(((cx_6459 as f64) - rx_6461))) as f64));
        xb_6470 = m::min((self.g_clip_6.x1_.get() - 1.0), (i64f(m::floor(((cx_6459 as f64) + rx_6461))) as f64));
        f_6476 = self.g_fb_5.clone();
        y_6472 = ya_6467;;
        'l1: while (y_6472 <= yb_6468) {
            v_6474 = ((y_6472 - cy_6460) / (ry_6462 as f64));;
            v_6474 = (v_6474 * v_6474);;
            x_6471 = xa_6469;;
            'l2: while (x_6471 <= xb_6470) {
                'c2: {
                    d_6473 = ((x_6471 - (cx_6459 as f64)) / rx_6461);;
                    d_2_9611 = ((d_6473 * d_6473) + v_6474);;
                    if (d_2_9611 >= 1.0) {
                        break 'c2;
                    }
                    d_3_9612 = ((((1.0 - d_2_9611) * (1.0 - d_2_9611)) * g_6463) * 255.0);;
                    i_6475 = (((y_6472 * 128.0) + x_6471) * 3.0);;
                    f_6476.setf(i_6475, m::min(255.0, ((f_6476.getif(i_6475) as f64) + (d_3_9612 * r1_6464))));;
                    f_6476.setf((i_6475 + 1.0), m::min(255.0, ((f_6476.getif((i_6475 + 1.0)) as f64) + (d_3_9612 * g1_6465))));;
                    f_6476.setf((i_6475 + 2.0), m::min(255.0, ((f_6476.getif((i_6475 + 2.0)) as f64) + (d_3_9612 * b1_6466))));;
                }
                x_6471 = x_6471 + 1.0;
            }
            y_6472 = y_6472 + 1.0;
        }
    }

    fn f_disk_923(&self, x_6586: i64, y_6587: f64, c_6588: &Arr<f64>, a_6589: f64) {
        let mut i_6590: i64 = 0;
        let mut n_6591: i64 = 0;
        if (a_6589 < 0.02) {
            return;
        }
        i_6590 = (-3);
        'l1: while (i_6590 <= 3) {
            n_6591 = i64f(m::round(m::sqrt((11.5 - ((i_6590 * i_6590) as f64)))));
            self.f_hl_618_0(((x_6586 - n_6591) as f64), ((i64f(m::round(y_6587)) + i_6590) as f64), (((n_6591 * 2) + 1) as f64), &c_6588, a_6589);
            i_6590 = i_6590 + 1;
        }
    }

    fn f_gp_905_0(&self, x_6444: i64, y_6445: f64, w_6446: f64, h_6447: f64, c_6448: &Arr<f64>, a_6449: f64) {
        self.f_rect_617((x_6444 as f64), (i64f(m::round(y_6445)) as f64), w_6446, h_6447, &c_6448, a_6449);
    }

    fn f_vl_619_0(&self, x_4112: f64, y_4113: f64, h_4114: f64, c_4115: &Arr<f64>, a_4116: f64) {
        self.f_rect_617(x_4112, y_4113, 1.0, h_4114, &c_4115, a_4116);
    }

    fn f_greys_925(&self, a_6603: f64) {
        let mut i_6604: i64 = 0;
        let mut x_6605: i64 = 0;
        let mut q_6606: f64 = f64::NAN;
        let mut c_6607: Arr<f64> = <Arr<f64>>::u();
        let mut d_6608: Arr<f64> = <Arr<f64>>::u();
        c_6607 = self.f_mix_4(&self.g_G_6318.r().s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.18);
        d_6608 = self.f_mix_4(&self.g_G_6318.r().s0_.get(), &Arr::of(vec![48.0, 64.0, 88.0]), 0.1);
        i_6604 = 0;;
        'l1: while (i_6604 < 5) {
            x_6605 = 62;;
            'l2: while (x_6605 < 122) {
                q_6606 = (m::sin(((((x_6605 as f64) + (self.g_TT_6314.get() * (1.0 + ((i_6604 as f64) * 0.3)))) * 0.052) + ((i_6604 as f64) * 2.1))) + (0.5 * m::sin(((((x_6605 as f64) + (self.g_TT_6314.get() * 0.8)) * 0.11) - ((i_6604 as f64) * 1.7)))));;
                if (q_6606 > 0.0) {
                    self.f_vl_619_0((x_6605 as f64), self.f_rn_900(((6.0 + ((i_6604 as f64) * 3.6)) + (m::sin((((x_6605 as f64) * 0.05) + (i_6604 as f64))) * 0.9))), ((if (q_6606 > 0.75) { 2 } else { 1 }) as f64), &(if ((i_6604 % 2) != 0) { c_6607.clone() } else { d_6608.clone() }), ((a_6603 * 0.55) * m::min(1.0, (q_6606 * 2.0))));
                }
                x_6605 = x_6605 + 1;
            }
            i_6604 = i_6604 + 1;
        }
    }

    fn f_lay_918(&self, R_6544: &Arr<Sym>, X_6545: f64, Y_6546: f64, L_6547: &Arr<Arr<f64>>, a_6548: f64) {
        let mut x_6549: i64 = 0;
        let mut y_6550: i64 = 0;
        let mut k_6551: f64 = f64::NAN;
        let mut r_6552: Sym = Sym(0);
        let mut i_6553: f64 = f64::NAN;
        let mut f_6554: Ta<u8> = <Ta<u8>>::u();
        let mut k_2_9652: Arr<f64> = <Arr<f64>>::u();
        f_6554 = self.g_fb_5.clone();
        y_6550 = 0;;
        'l1: while (y_6550 < R_6544.len()) {
            'c1: {
                r_6552 = R_6544.get(y_6550);;
                if ((((y_6550 as f64) + Y_6546) < self.g_clip_6.y0_.get()) || (((y_6550 as f64) + Y_6546) >= self.g_clip_6.y1_.get())) {
                    break 'c1;
                }
                x_6549 = 0;;
                'l2: while (x_6549 < self.st.len(r_6552)) {
                    'c2: {
                        k_6551 = (self.st.code_at(r_6552, (x_6549 as f64)) - 48.0);;
                        if ((((k_6551 < 1.0) || (k_6551 > 5.0)) || (((x_6549 as f64) + X_6545) < self.g_clip_6.x0_.get())) || (((x_6549 as f64) + X_6545) >= self.g_clip_6.x1_.get())) {
                            break 'c2;
                        }
                        k_2_9652 = L_6547.getf(k_6551);;
                        i_6553 = ((((((y_6550 as f64) + Y_6546) * 128.0) + (x_6549 as f64)) + X_6545) * 3.0);;
                        f_6554.setf(i_6553, k_2_9652.get(0));;
                        f_6554.setf((i_6553 + 1.0), k_2_9652.get(1));;
                        f_6554.setf((i_6553 + 2.0), k_2_9652.get(2));;
                    }
                    x_6549 = x_6549 + 1;
                }
            }
            y_6550 = y_6550 + 1;
        }
    }

    fn f_clouds_919(&self) {
        let mut i_6555: i64 = 0;
        let mut z_6556: R<S25> = <R<S25>>::u();
        let mut c_6557: R<S13> = <R<S13>>::u();
        let mut on_6558: i64 = 0;
        let mut w_6559: i64 = 0;
        let mut L_6560: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut s1_6561: Arr<f64> = <Arr<f64>>::u();
        let mut s0_6562: Arr<f64> = <Arr<f64>>::u();
        let mut U_6563: f64 = f64::NAN;
        let mut N_6564: f64 = f64::NAN;
        let mut mm_6565: Arr<f64> = <Arr<f64>>::u();
        let mut a_6566: Arr<f64> = <Arr<f64>>::u();
        let mut b_6567: Arr<f64> = <Arr<f64>>::u();
        let mut d_6568: Arr<f64> = <Arr<f64>>::u();
        let mut e_6569: Arr<f64> = <Arr<f64>>::u();
        s1_6561 = self.g_G_6318.r().s1_.get();
        s0_6562 = self.g_G_6318.r().s0_.get();
        U_6563 = self.g_G_6318.r().du_.get();
        N_6564 = self.g_G_6318.r().ni_.get();
        mm_6565 = self.f_mix_4(&s0_6562, &s1_6561, 0.6);
        a_6566 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![255.0, 255.0, 255.0]), &self.f_mix_4(&s1_6561, &Arr::of(vec![255.0, 240.0, 200.0]), 0.4), U_6563), &self.f_mix_4(&s1_6561, &Arr::of(vec![232.0, 240.0, 255.0]), 0.45), N_6564);
        b_6567 = self.f_mix_4(&self.f_mix_4(&self.f_mix_4(&s1_6561, &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), &self.f_mix_4(&s1_6561, &Arr::of(vec![232.0, 120.0, 136.0]), 0.35), U_6563), &self.f_mix_4(&mm_6565, &s1_6561, 0.7), N_6564);
        d_6568 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![180.0, 204.0, 232.0]), &self.f_mix_4(&mm_6565, &Arr::of(vec![176.0, 100.0, 136.0]), 0.35), U_6563), &mm_6565, N_6564);
        e_6569 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![144.0, 172.0, 212.0]), &self.f_mix_4(&s0_6562, &Arr::of(vec![160.0, 96.0, 136.0]), 0.4), U_6563), &self.f_mix_4(&s0_6562, &s1_6561, 0.35), N_6564);
        L_6560 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), a_6566.clone(), b_6567.clone(), d_6568.clone(), e_6569.clone(), e_6569.clone()]);;
        i_6555 = 0;;
        'l1: while (i_6555 < 6) {
            z_6556 = self.g_CLD_6341.get(i_6555);;
            c_6557 = self.g_ST_6317.r().cl_.r().get(i_6555);;
            on_6558 = (if ((self.g_G_6318.r().page_.get() == z_6556._1_.get()) && (self.g_G_6318.r().pg_.get() != Sym(137))) { 1 } else { 0 });;
            w_6559 = 43;;
            if self.g_FIRST_6316.get() {
                c_6557.x_.set((if (on_6558 != 0) { (z_6556._2_.get() + 1e-9) } else { 200.5 }));;
                c_6557.in__.set(0.0);;
            }
            if (on_6558 != 0) {
                if (c_6557.x_.get() > 124.0) {
                    c_6557.x_.set((((62 - w_6559) as f64) - 1.5));;
                    c_6557.in__.set(((if ((i_6555 % 2) != 0) { 0 } else { 1 }) as f64));;
                }
                if (tr(c_6557.in__.get()) && (c_6557.x_.get() > (z_6556._2_.get() - 24.0))) {
                    c_6557.in__.set(0.0);;
                }
                {  let t0 = c_6557.x_.get(); let t1 = (t0 + (self.g_DT_6315.get() * (z_6556._4_.get() + ((if tr(c_6557.in__.get()) { 7 } else { 0 }) as f64)))); c_6557.x_.set(t1);  };
            } else {
                if (c_6557.x_.get() < 124.0) {
                    {  let t2 = c_6557.x_.get(); let t3 = (t2 + (self.g_DT_6315.get() * 13.0)); c_6557.x_.set(t3);  };
                }
            }
            if ((c_6557.x_.get() < 124.0) && (c_6557.x_.get() > ((62 - w_6559) as f64))) {
                self.f_lay_918(&z_6556._0_.get(), self.f_rn_900(c_6557.x_.get()), z_6556._3_.get(), &L_6560, f64::NAN);
            }
            i_6555 = i_6555 + 1;
        }
    }

    fn f_lum_601(&self, c_3878: &Arr<f64>) -> f64 {
        return ((((c_3878.get(0) * 0.3) + (c_3878.get(1) * 0.59)) + (c_3878.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3879: &R<S16>, hw_3880: [f64; 3], sky_3881: &Arr<Arr<f64>>, tones_3882: &Arr<Arr<f64>>) {
        let mut c_3883: Ta<f64> = <Ta<f64>>::u();
        let mut i_3884: i64 = 0;
        let mut n_3885: i64 = 0;
        let mut u_3886: f64 = f64::NAN;
        let mut k_3887: i64 = 0;
        let mut a_3888: Arr<f64> = <Arr<f64>>::u();
        let mut b_3889: Arr<f64> = <Arr<f64>>::u();
        let mut s_3890: f64 = f64::NAN;
        let mut g_3891: f64 = f64::NAN;
        let mut u_2_8506: f64 = f64::NAN;
        let mut u_4_8508: f64 = f64::NAN;
        let mut n_2_8510: i64 = 0;
        let mut n_3_8511: i64 = 0;
        c_3883 = f_3879.c_.get();
        i_3884 = 0;;
        'l1: while (i_3884 < 8) {
            if tones_3882.clone().some() {
                u_3886 = (((i_3884 as f64) / 7.0) * ((tones_3882.len() - 1) as f64));;
                k_3887 = (tones_3882.len() - 2).min(i64f(m::floor(u_3886)));;
                u_3886 = (u_3886 - (k_3887 as f64));;
                n_3885 = 0;;
                'l2: while (n_3885 < 3) {
                    c_3883.set(((i_3884 * 3) + n_3885), (tones_3882.at(k_3887).get(n_3885) + ((tones_3882.at((k_3887 + 1)).get(n_3885) - tones_3882.at(k_3887).get(n_3885)) * u_3886)));;
                    n_3885 = n_3885 + 1;
                }
            } else {
                n_2_8510 = 0;;
                'l3: while (n_2_8510 < 3) {
                    c_3883.set(((i_3884 * 3) + n_2_8510), (((vg(&self.g_RAMP_3709.at(0).at(i_3884), n_2_8510) * hw_3880[0]) + (vg(&self.g_RAMP_3709.at(1).at(i_3884), n_2_8510) * hw_3880[1])) + (vg(&self.g_RAMP_3709.at(2).at(i_3884), n_2_8510) * hw_3880[2])));;
                    n_2_8510 = n_2_8510 + 1;
                }
                if sky_3881.clone().some() {
                    a_3888 = sky_3881.get(0);;
                    b_3889 = sky_3881.get((sky_3881.len() - 1));;
                    f_3879.q_.r().set(0, c_3883.get((i_3884 * 3)));;
                    f_3879.q_.r().set(1, c_3883.get(((i_3884 * 3) + 1)));;
                    f_3879.q_.r().set(2, c_3883.get(((i_3884 * 3) + 2)));;
                    u_2_8506 = ((i_3884 as f64) / 7.0);;
                    g_3891 = (self.f_lum_601(&f_3879.q_.get()) / ((self.f_lum_601(&a_3888) * (1.0 - u_2_8506)) + (self.f_lum_601(&b_3889) * u_2_8506)));;
                    n_3_8511 = 0;;
                    'l4: while (n_3_8511 < 3) {
                        s_3890 = m::min(255.0, (((a_3888.get(n_3_8511) * (1.0 - u_2_8506)) + (b_3889.get(n_3_8511) * u_2_8506)) * g_3891));;
                        { let t0 = ((i_3884 * 3) + n_3_8511); let t1 = c_3883.get(t0); let t2 = (t1 + ((s_3890 - c_3883.get(((i_3884 * 3) + n_3_8511))) * f_3879.tint_.get())); c_3883.set(t0, t2);  };
                        n_3_8511 = n_3_8511 + 1;
                    }
                }
            }
            i_3884 = i_3884 + 1;
        }
        'l5: while (i_3884 < 11) {
            u_4_8508 = vg(&([0.5, 0.85, 1.0]), (i_3884 - 8));;
            c_3883.set((i_3884 * 3), (c_3883.get(21) + ((255.0 - c_3883.get(21)) * u_4_8508)));;
            c_3883.set(((i_3884 * 3) + 1), (c_3883.get(22) + ((251.0 - c_3883.get(22)) * u_4_8508)));;
            c_3883.set(((i_3884 * 3) + 2), (c_3883.get(23) + (((240.0 + (14.0 * hw_3880[2])) - c_3883.get(23)) * u_4_8508)));;
            i_3884 = i_3884 + 1;
        }
    }

    fn f_boil_600(&self, f_3845: &R<S16>, hw_3846: [f64; 3]) {
        let mut m_3847: R<S23> = <R<S23>>::u();
        let mut w_3848: f64 = f64::NAN;
        let mut h_3849: f64 = f64::NAN;
        let mut s_3850: f64 = f64::NAN;
        let mut A_3851: Ta<f32> = <Ta<f32>>::u();
        let mut H_3852: Ta<f32> = <Ta<f32>>::u();
        let mut U_3853: Ta<f32> = <Ta<f32>>::u();
        let mut r_3854: f64 = f64::NAN;
        let mut x_3855: i64 = 0;
        let mut y_3856: f64 = f64::NAN;
        let mut p_3857: f64 = f64::NAN;
        let mut q_3858: f64 = f64::NAN;
        let mut X_3859: f64 = f64::NAN;
        let mut Y_3860: f64 = f64::NAN;
        let mut i_3861: i64 = 0;
        let mut j_3862: i64 = 0;
        let mut u_3863: f64 = f64::NAN;
        let mut v_3864: f64 = f64::NAN;
        let mut a_3865: f64 = f64::NAN;
        let mut b_3866: f64 = f64::NAN;
        let mut c_3867: f64 = f64::NAN;
        let mut d_3868: f64 = f64::NAN;
        let mut e_3869: f64 = f64::NAN;
        let mut t_3870: f64 = f64::NAN;
        let mut fx_3871: f64 = f64::NAN;
        let mut fy_3872: f64 = f64::NAN;
        let mut ax_3873: f64 = f64::NAN;
        let mut ay_3874: f64 = f64::NAN;
        let mut hu_3875: f64 = f64::NAN;
        let mut hd_3876: f64 = f64::NAN;
        let mut g_3877: f64 = f64::NAN;
        let mut q_2_8493: f64 = f64::NAN;
        m_3847 = f_3845.m_.get();
        w_3848 = m_3847.w_.get();
        h_3849 = m_3847.h_.get();
        s_3850 = (w_3848 + 2.0);
        A_3851 = m_3847.A_.get();
        H_3852 = m_3847.H_.get();
        U_3853 = m_3847.U_.get();
        r_3854 = f_3845.row_.get();
        t_3870 = (f_3845.t_.get() + f_3845.id_.get());
        fx_3871 = (0.17 / m_3847.sx_.get());
        fy_3872 = (0.17 / m_3847.sy_.get());
        ax_3873 = (2.5 * m_3847.sx_.get());
        ay_3874 = (2.1 * m_3847.sy_.get());
        hu_3875 = hw_3846[1];
        hd_3876 = (hw_3846[0] + hw_3846[2]);
        y_3856 = (if tr(f_3845.fresh_.get()) { 0.0 } else { r_3854 });;
        'l1: while (y_3856 < h_3849) {
            g_3877 = (1.0 - ((0.6 * y_3856) / h_3849));;
            x_3855 = 0;;
            'l2: while ((x_3855 as f64) < w_3848) {
                'c2: {
                    p_3857 = ((y_3856 * w_3848) + (x_3855 as f64));;
                    q_3858 = ((((y_3856 + 1.0) * s_3850) + (x_3855 as f64)) + 1.0);;
                    if (((((A_3851.getf(q_3858) + A_3851.getf((q_3858 - 1.0))) + A_3851.getf((q_3858 + 1.0))) + A_3851.getf((q_3858 - s_3850))) + A_3851.getf((q_3858 + s_3850))) == 0.0) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    X_3859 = (((x_3855 + 1) as f64) + ((self.f_nz_591(((x_3855 as f64) * fx_3871), ((y_3856 * fy_3872) + (t_3870 * 0.1))) * ax_3873) * g_3877));;
                    Y_3860 = ((y_3856 + 1.0) + ((self.f_nz_591((((x_3855 as f64) * fx_3871) + 31.0), (((y_3856 * fy_3872) + (t_3870 * 0.13)) + 9.0)) * ay_3874) * g_3877));;
                    if (X_3859 < 1.0) {
                        X_3859 = 1.0;;
                    } else {
                        if (X_3859 > w_3848) {
                            X_3859 = w_3848;;
                        }
                    }
                    if (Y_3860 < 1.0) {
                        Y_3860 = 1.0;;
                    } else {
                        if (Y_3860 > h_3849) {
                            Y_3860 = h_3849;;
                        }
                    }
                    i_3861 = (i32f(X_3859) | i32i(0));;
                    j_3862 = (i32f(Y_3860) | i32i(0));;
                    u_3863 = (X_3859 - (i_3861 as f64));;
                    v_3864 = (Y_3860 - (j_3862 as f64));;
                    q_2_8493 = (((j_3862 as f64) * s_3850) + (i_3861 as f64));;
                    a_3865 = ((A_3851.getf(q_2_8493) * (1.0 - u_3863)) * (1.0 - v_3864));;
                    b_3866 = ((A_3851.getf((q_2_8493 + 1.0)) * u_3863) * (1.0 - v_3864));;
                    c_3867 = ((A_3851.getf((q_2_8493 + s_3850)) * (1.0 - u_3863)) * v_3864);;
                    d_3868 = ((A_3851.getf(((q_2_8493 + s_3850) + 1.0)) * u_3863) * v_3864);;
                    e_3869 = (((a_3865 + b_3866) + c_3867) + d_3868);;
                    if (e_3869 < 0.05) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    m_3847.a_.r().setf(p_3857, (if (e_3869 > 0.72) { 1.0 } else { ((e_3869 - 0.05) * 1.49) }));;
                    m_3847.t_.r().setf(p_3857, (((((((H_3852.getf(q_2_8493) * a_3865) + (H_3852.getf((q_2_8493 + 1.0)) * b_3866)) + (H_3852.getf((q_2_8493 + s_3850)) * c_3867)) + (H_3852.getf(((q_2_8493 + s_3850) + 1.0)) * d_3868)) * hd_3876) + (((((U_3853.getf(q_2_8493) * a_3865) + (U_3853.getf((q_2_8493 + 1.0)) * b_3866)) + (U_3853.getf((q_2_8493 + s_3850)) * c_3867)) + (U_3853.getf(((q_2_8493 + s_3850) + 1.0)) * d_3868)) * hu_3875)) / e_3869));;
                }
                x_3855 = x_3855 + 1;
            }
            y_3856 = (y_3856 + ((if tr(f_3845.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3845.row_.set(((r_3854 + 1.0) % 3.0));;
        f_3845.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3892: &R<S16>, x_3893: i64) -> f64 {
        return f_3892.ground_.get();
    }

    fn f_rain_604(&self, f_3894: &R<S16>, buf_3895: &Ta<u8>, bw_3896: f64, bh_3897: f64, X_3898: i64, mask_3899: &Arr<f64>) {
        let mut m_3900: R<S23> = <R<S23>>::u();
        let mut R_3901: Arr<[f64; 4]> = <Arr<[f64; 4]>>::u();
        let mut i_3902: i64 = 0;
        let mut x_3903: i64 = 0;
        let mut y_3904: f64 = f64::NAN;
        let mut r_3905: [f64; 4] = <[f64; 4]>::u();
        let mut a_3906: f64 = f64::NAN;
        let mut e_3907: f64 = f64::NAN;
        let mut j_3908: f64 = f64::NAN;
        let mut d_3909: i64 = 0;
        let mut xs_3910: i64 = 0;
        let mut x0_3911: f64 = f64::NAN;
        let mut x1_3912: f64 = f64::NAN;
        let mut sl_3913: f64 = f64::NAN;
        let mut n_3914: f64 = f64::NAN;
        let mut c_3915: Ta<f64> = <Ta<f64>>::u();
        let mut K_3916: f64 = f64::NAN;
        m_3900 = f_3894.m_.get();
        R_3901 = m_3900.rn_.get();
        c_3915 = f_3894.c_.get();
        K_3916 = (148.0 * m_3900.sx_.get());
        i_3902 = 0;;
        'l1: while (i_3902 < R_3901.len()) {
            r_3905 = R_3901.get(i_3902);;
            x0_3911 = ((if m_3900.fl_.get() { (((148 - 10) as f64) - r_3905[1]) } else { (r_3905[0] + 10.0) }) * m_3900.sx_.get());;
            x1_3912 = ((if m_3900.fl_.get() { (((148 - 10) as f64) - r_3905[0]) } else { (r_3905[1] + 10.0) }) * m_3900.sx_.get());;
            sl_3913 = (((if m_3900.fl_.get() { (-1) } else { 1 }) as f64) * r_3905[3]);;
            x_3903 = i64f(m::ceil(x0_3911));;
            'l2: while (((x_3903 as f64) < x1_3912) && ((x_3903 as f64) < K_3916)) {
                'c2: {
                    if (m_3900.by_.r().geti(x_3903) < 0) {
                        break 'c2;
                    }
                    e_3907 = ((m::min(m::min(1.0, ((((x_3903 as f64) - x0_3911) + 1.0) / (7.0 * m_3900.sx_.get()))), ((x1_3912 - (x_3903 as f64)) / (7.0 * m_3900.sx_.get()))) * ((0.44 + (0.75 * self.f_nz_591(((((x_3903 as f64) * 0.23) / m_3900.sx_.get()) + 7.0), ((f_3894.t_.get() * 0.14) + ((i_3902 * 9) as f64))))) + (0.3 * self.f_nz_591(((x_3903 as f64) * 0.7), ((f_3894.t_.get() * 0.3) + 20.0))))) * f_3894.rain_.get());;
                    if (e_3907 <= 0.02) {
                        break 'c2;
                    }
                    y_3904 = (m_3900.Y_.get() + (m_3900.by_.r().geti(x_3903) as f64));;
                    n_3914 = m::min((r_3905[2] * m_3900.sy_.get()), ((self.f_gnd_603(&f_3894, (x_3903 + X_3898)) - y_3904) + 1.0));;
                    d_3909 = 0;;
                    'l3: while ((d_3909 as f64) < n_3914) {
                        'c3: {
                            xs_3910 = ((X_3898 + x_3903) - i64f(m::round(((((y_3904 + (d_3909 as f64)) - m_3900.Y_.get()) - (26.0 * m_3900.sy_.get())) * sl_3913))));;
                            if (((((((xs_3910 as f64) < f_3894.x0_.get()) || ((xs_3910 as f64) >= f_3894.x1_.get())) || ((y_3904 + (d_3909 as f64)) < f_3894.y0_.get())) || ((y_3904 + (d_3909 as f64)) >= f_3894.y1_.get())) || ((y_3904 + (d_3909 as f64)) >= bh_3897)) || (mask_3899.clone().some() && !tr(mask_3899.getf((((y_3904 + (d_3909 as f64)) * bw_3896) + (xs_3910 as f64)))))) {
                                break 'c3;
                            }
                            a_3906 = (e_3907 * (1.0 - ((d_3909 as f64) / n_3914)));;
                            j_3908 = ((((y_3904 + (d_3909 as f64)) * bw_3896) + (xs_3910 as f64)) * 3.0);;
                            { let t0 = j_3908; let t1 = buf_3895.getif(t0); let t2 = ((t1 as f64) + ((c_3915.get(6) - (buf_3895.getif(j_3908) as f64)) * a_3906)); buf_3895.setf(t0, t2);  };
                            { let t3 = (j_3908 + 1.0); let t4 = buf_3895.getif(t3); let t5 = ((t4 as f64) + ((c_3915.get(7) - (buf_3895.getif((j_3908 + 1.0)) as f64)) * a_3906)); buf_3895.setf(t3, t5);  };
                            { let t6 = (j_3908 + 2.0); let t7 = buf_3895.getif(t6); let t8 = ((t7 as f64) + ((c_3915.get(8) - (buf_3895.getif((j_3908 + 2.0)) as f64)) * a_3906)); buf_3895.setf(t6, t8);  };
                        }
                        d_3909 = d_3909 + 1;
                    }
                }
                x_3903 = x_3903 + 1;
            }
            i_3902 = i_3902 + 1;
        }
    }

    fn f_R_607(&self, sd_3923: f64, r_3934: &Cell<i64>) -> f64 {
        return self.f_hs_588_0(sd_3923, (50 + { let o_ = r_3934.get(); r_3934.set(o_ + 1); o_ }));
    }

    fn f_put_606(&self, x_3948: i64, y_3949: f64, a_3950: f64, f_3917: &R<S16>) {
        if (f_3917.pn_.get() < 200.0) {
            f_3917.pp_.r().setif((f_3917.pn_.get() * 2.0), x_3948);;
            f_3917.pp_.r().setf(((f_3917.pn_.get() * 2.0) + 1.0), y_3949);;
            { let t0 = f_3917.pa_.get(); let t2 = {  let t1 = f_3917.pn_.get(); let n_ = t1 + 1.0; f_3917.pn_.set(n_); t1 }; let t3 = a_3950; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3917: &R<S16>, X_3918: i64, bw_3919: f64, bh_3920: f64, mask_3921: &Arr<f64>) {
        let mut m_3922: R<S23> = <R<S23>>::u();
        let mut sd_3923: f64 = f64::NAN;
        let mut i_3924: i64 = 0;
        let mut k_3925: i64 = 0;
        let mut x_3926: i64 = 0;
        let mut y_3927: f64 = f64::NAN;
        let mut y0_3928: f64 = f64::NAN;
        let mut g_3929: f64 = f64::NAN;
        let mut n_3930: i64 = 0;
        let mut d_3931: i64 = 0;
        let mut v_3932: f64 = f64::NAN;
        let mut run_3933: f64 = f64::NAN;
        let r_3934 = Cell::new(0);
        let mut bn_3935: i64 = 0;
        let mut bx_3936: f64 = f64::NAN;
        let mut by_3937: f64 = f64::NAN;
        let mut len_3938: f64 = f64::NAN;
        let mut ok_3939: i64 = 0;
        let mut S_3940: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut tr_3941: i64 = 0;
        let mut best_3942: i64 = 0;
        let mut bo_3943: f64 = f64::NAN;
        let mut xx_3944: f64 = f64::NAN;
        let mut lean_3945: f64 = f64::NAN;
        let mut lean_2_8529: f64 = f64::NAN;
        let mut run_2_8530: i64 = 0;
        let mut x_3_8532: i64 = 0;
        let mut k_3_8534: i64 = 0;
        let mut k_4_8535: f64 = f64::NAN;
        let mut k_5_8536: i64 = 0;
        let mut k_6_8537: i64 = 0;
        let mut k_7_8538: i64 = 0;
        let mut y0_3_8540: f64 = f64::NAN;
        let mut g_3_8542: f64 = f64::NAN;
        let mut n_3_8544: f64 = f64::NAN;
        let mut y_3_8547: f64 = f64::NAN;
        let mut y_4_8548: i64 = 0;
        let mut v_3_8550: f64 = f64::NAN;
        let mut v_4_8551: f64 = f64::NAN;
        let mut xx_2_8552: f64 = f64::NAN;
        let mut d_2_8553: i64 = 0;
        let mut i_3_8555: i64 = 0;
        let mut bn_3_8557: i64 = 0;
        m_3922 = f_3917.m_.get();
        sd_3923 = ((f_3917.id_.get() + (f_3917.storm_.get() * 31.0)) + (f_3917.nb_.get() * 7.0));
        r_3934.set(0);
        S_3940 = Arr::<[f64; 3]>::of(vec![]);
        best_3942 = (-1);
        bo_3943 = -1.0;
        f_3917.pn_.set(0.0);;
        f_3917.bid_.set(f_3917.nb_.get());;
        lean_3945 = ((f_3917.free_.get()[0] + f_3917.free_.get()[1]) / 2.0);;
        run_3933 = (((f_3917.free_.get()[1] - f_3917.free_.get()[0]) * 0.5) + 6.0);;
        tr_3941 = 0;;
        'l1: while (tr_3941 < 18) {
            'c1: {
                x_3926 = i64f(m::round((lean_3945 + (((self.f_R_607(sd_3923, &r_3934) * 2.0) - 1.0) * run_3933))));;
                if (((x_3926 as f64) < (f_3917.x0_.get() + 4.0)) || ((x_3926 as f64) > (f_3917.x1_.get() - 5.0))) {
                    break 'c1;
                }
                k_3925 = (x_3926 - X_3918);;
                if (((k_3925 < 0) || ((k_3925 as f64) >= m_3922.w_.get())) || (m_3922.by_.r().geti(k_3925) < 0)) {
                    break 'c1;
                }
                y0_3928 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3925) as f64));;
                g_3929 = self.f_gnd_603(&f_3917, x_3926);;
                ok_3939 = { let a_ = 0; n_3930 = a_; a_ };;
                y_3927 = y0_3928;;
                'l2: while (y_3927 < g_3929) {
                    n_3930 = n_3930 + 1;
                    if (!mask_3921.clone().some() || ((tr(mask_3921.getf(((y_3927 * bw_3919) + (x_3926 as f64)))) && tr(mask_3921.getf((((y_3927 * bw_3919) + (x_3926 as f64)) + 2.0)))) && tr(mask_3921.getf((((y_3927 * bw_3919) + (x_3926 as f64)) - 2.0))))) {
                        ok_3939 = ok_3939 + 1;
                    }
                    y_3927 = y_3927 + 1.0;
                }
                if (n_3930 < 4) {
                    break 'c1;
                }
                v_3932 = (((((ok_3939 as f64) / (n_3930 as f64)) + (0.35 * m::min(1.0, (((m_3922.by_.r().geti(k_3925) - m_3922.ty_.r().geti(k_3925)) as f64) / (17.0 * m_3922.sy_.get()))))) - ((0.25 * m::abs(((x_3926 as f64) - f_3917.px_.get()))) / (f_3917.x1_.get() - f_3917.x0_.get()))) + (0.1 * self.f_R_607(sd_3923, &r_3934)));;
                if ((((ok_3939 as f64) / (n_3930 as f64)) > 0.6) && (v_3932 > bo_3943)) {
                    bo_3943 = v_3932;;
                    best_3942 = x_3926;;
                }
            }
            tr_3941 = tr_3941 + 1;
        }
        if (best_3942 < 0) {
            return;
        }
        x_3_8532 = best_3942;;
        k_3_8534 = (x_3_8532 - X_3918);;
        y0_3_8540 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3_8534) as f64));;
        g_3_8542 = self.f_gnd_603(&f_3917, x_3_8532);;
        f_3917.bx_.set((x_3_8532 as f64));;
        f_3917.by_.set(y0_3_8540);;
        n_3_8544 = (g_3_8542 - y0_3_8540);;
        lean_2_8529 = ((self.f_R_607(sd_3923, &r_3934) - 0.5) * 0.7);;
        v_3_8550 = 0.0;;
        run_2_8530 = 0;;
        xx_3944 = (x_3_8532 as f64);;
        d_3931 = (if (self.f_R_607(sd_3923, &r_3934) < 0.5) { (-1) } else { 1 });;
        y_3_8547 = (y0_3_8540 - 3.0);;
        'l3: while (y_3_8547 < g_3_8542) {
            if ({ let o_ = run_2_8530; run_2_8530 = o_ - 1; o_ } <= 0) {
                d_3931 = (if (m::abs((xx_3944 - (x_3_8532 as f64))) > (3.0 + (n_3_8544 * 0.2))) { (if (xx_3944 > (x_3_8532 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3923, &r_3934) < 0.72) { (-d_3931) } else { d_3931 }) });;
                k_4_8535 = self.f_R_607(sd_3923, &r_3934);;
                v_3_8550 = (((d_3931 as f64) * (if (k_4_8535 < 0.3) { 0.2 } else { (if (k_4_8535 < 0.65) { 0.5 } else { (if (k_4_8535 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8529);;
                run_2_8530 = (if ((v_3_8550 * v_3_8550) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 3.6)))) });;
            }
            i_3924 = i64f(m::round(xx_3944));;
            xx_3944 = self.f_cl_590_3((xx_3944 + v_3_8550), (f_3917.x0_.get() + 1.0), (f_3917.x1_.get() - 2.0));;
            k_5_8536 = i64f(m::round(xx_3944));;
            self.f_put_606(i_3924, y_3_8547, (if (y_3_8547 < y0_3_8540) { (0.35 + (0.2 * ((y_3_8547 - y0_3_8540) + 3.0))) } else { 1.0 }), &f_3917);
            if ((k_5_8536 - i_3924).abs() > 1) {
                bn_3935 = (i_3924 + (if (k_5_8536 > i_3924) { 1 } else { (-1) }));;
                'l4: while (bn_3935 != k_5_8536) {
                    self.f_put_606(bn_3935, y_3_8547, (if (y_3_8547 < y0_3_8540) { 0.4 } else { 1.0 }), &f_3917);
                    bn_3935 = (bn_3935 + (if (k_5_8536 > i_3924) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3940.push([(i_3924 as f64), y_3_8547, v_3_8550]);
            y_3_8547 = y_3_8547 + 1.0;
        }
        bn_3_8557 = (if (n_3_8544 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 2.99)))) });;
        i_3_8555 = 0;;
        'l5: while (i_3_8555 < bn_3_8557) {
            'c5: {
                k_6_8537 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8555 as f64) + (self.f_R_607(sd_3923, &r_3934) * 0.8))) / (bn_3_8557 as f64))) * n_3_8544))));;
                if (k_6_8537 >= (S_3940.len() - 2)) {
                    break 'c5;
                }
                bx_3936 = S_3940.at(k_6_8537)[0];;
                by_3937 = S_3940.at(k_6_8537)[1];;
                d_2_8553 = (if ((i_3_8555 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3923, 3) < 0.5) {
                    d_2_8553 = (-d_2_8553);;
                }
                len_3938 = m::min(((g_3_8542 - 1.0) - by_3937), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3923, &r_3934))) * n_3_8544)))) as f64));;
                v_4_8551 = ((d_2_8553 as f64) * (0.8 + (self.f_R_607(sd_3923, &r_3934) * 0.7)));;
                xx_2_8552 = (bx_3936 + (d_2_8553 as f64));;
                y_4_8548 = 1;;
                'l6: while ((y_4_8548 as f64) <= len_3938) {
                    self.f_put_606(i64f(m::round(xx_2_8552)), (by_3937 + (y_4_8548 as f64)), (0.72 - ((0.5 * (y_4_8548 as f64)) / len_3938)), &f_3917);
                    k_7_8538 = i64f(m::round(xx_2_8552));;
                    xx_2_8552 = (xx_2_8552 + (v_4_8551 * (0.45 + (1.0 * self.f_R_607(sd_3923, &r_3934)))));;
                    if ((((i64f(m::round(xx_2_8552)) - k_7_8538)).abs() > 1) && ((y_4_8548 as f64) < len_3938)) {
                        self.f_put_606((k_7_8538 + d_2_8553), (by_3937 + (y_4_8548 as f64)), (0.66 - ((0.5 * (y_4_8548 as f64)) / len_3938)), &f_3917);
                    }
                    y_4_8548 = y_4_8548 + 1;
                }
            }
            i_3_8555 = i_3_8555 + 1;
        }
    }

    fn f_dot_609(&self, x_3971: i64, y_3972: i64, r_3973: f64, g_3974: f64, bl_3975: f64, a_3976: f64, f_3951: &R<S16>, bh_3954: f64, mask_3957: &Arr<f64>, bw_3953: f64, buf_3952: &Ta<u8>) {
        let mut j_7228: f64 = f64::NAN;
        if ((((((x_3971 as f64) < f_3951.x0_.get()) || ((x_3971 as f64) >= f_3951.x1_.get())) || ((y_3972 as f64) < f_3951.y0_.get())) || ((y_3972 as f64) >= bh_3954)) || (mask_3957.clone().some() && !tr(mask_3957.getf((((y_3972 as f64) * bw_3953) + (x_3971 as f64)))))) {
            return;
        }
        j_7228 = ((((y_3972 as f64) * bw_3953) + (x_3971 as f64)) * 3.0);;
        { let t0 = j_7228; let t1 = buf_3952.getif(t0); let t2 = ((t1 as f64) + ((r_3973 - (buf_3952.getif(j_7228) as f64)) * a_3976)); buf_3952.setf(t0, t2);  };
        { let t3 = (j_7228 + 1.0); let t4 = buf_3952.getif(t3); let t5 = ((t4 as f64) + ((g_3974 - (buf_3952.getif((j_7228 + 1.0)) as f64)) * a_3976)); buf_3952.setf(t3, t5);  };
        { let t6 = (j_7228 + 2.0); let t7 = buf_3952.getif(t6); let t8 = ((t7 as f64) + ((bl_3975 - (buf_3952.getif((j_7228 + 2.0)) as f64)) * a_3976)); buf_3952.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3951: &R<S16>, buf_3952: &Ta<u8>, bw_3953: f64, bh_3954: f64, X_3955: i64, hw_3956: [f64; 3], mask_3957: &Arr<f64>) {
        let mut i_3958: i64 = 0;
        let mut x_3959: i64 = 0;
        let mut y_3960: i64 = 0;
        let mut a_3961: f64 = f64::NAN;
        let mut k_3963: i64 = 0;
        let mut b_3964: f64 = f64::NAN;
        let mut core_3965: f64 = f64::NAN;
        let mut hr_3966: f64 = f64::NAN;
        let mut hg_3967: i64 = 0;
        let mut hb_3968: f64 = f64::NAN;
        let mut q_3969: f64 = f64::NAN;
        let mut q_2_8565: f64 = f64::NAN;
        b_3964 = f_3951.bolt_.get();
        core_3965 = m::min(1.0, (b_3964 * 1.25));
        hr_3966 = (210.0 + (45.0 * hw_3956[1]));
        hg_3967 = 200;
        hb_3968 = (255.0 - (40.0 * hw_3956[1]));
        if !same(f_3951.bid_.get(), f_3951.nb_.get()) {
            self.f_forge_605(&f_3951, X_3955, bw_3953, bh_3954, &mask_3957);
        }
        k_3963 = 0;;
        'l1: while (k_3963 < 2) {
            i_3958 = 0;;
            'l2: while ((i_3958 as f64) < f_3951.pn_.get()) {
                x_3959 = f_3951.pp_.r().geti((i_3958 * 2));;
                y_3960 = f_3951.pp_.r().geti(((i_3958 * 2) + 1));;
                a_3961 = f_3951.pa_.r().get(i_3958);;
                if !(k_3963 != 0) {
                    q_3969 = (((0.3 * b_3964) * a_3961) * a_3961);;
                    if (q_3969 > 0.02) {
                        self.f_dot_609((x_3959 - 1), y_3960, hr_3966, (hg_3967 as f64), hb_3968, q_3969, &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                        self.f_dot_609((x_3959 + 1), y_3960, hr_3966, (hg_3967 as f64), hb_3968, q_3969, &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                    }
                } else {
                    q_2_8565 = self.f_cl_590_0(((b_3964 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3959, y_3960, (hr_3966 + ((255.0 - hr_3966) * q_2_8565)), ((hg_3967 as f64) + (((254 - hg_3967) as f64) * q_2_8565)), (hb_3968 + ((246.0 - hb_3968) * q_2_8565)), (core_3965 * a_3961), &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                }
                i_3958 = i_3958 + 1;
            }
            k_3963 = k_3963 + 1;
        }
    }

    fn f_draw_610(&self, f_3977: &R<S16>, buf_3978: &Ta<u8>, bw_3979: f64, bh_3980: f64, hw_3981: [f64; 3], sky_3982: &Arr<Arr<f64>>, tones_3983: &Arr<Arr<f64>>, mask_3984: &Arr<f64>) {
        let mut m_3985: R<S23> = <R<S23>>::u();
        let mut c_3986: Ta<f64> = <Ta<f64>>::u();
        let mut w_3987: f64 = f64::NAN;
        let mut h_3988: f64 = f64::NAN;
        let mut X_3989: i64 = 0;
        let mut Y_3990: f64 = f64::NAN;
        let mut x_3991: f64 = f64::NAN;
        let mut y_3992: i64 = 0;
        let mut p_3993: f64 = f64::NAN;
        let mut a_3994: f64 = f64::NAN;
        let mut v_3995: f64 = f64::NAN;
        let mut g_3996: f64 = f64::NAN;
        let mut i_3997: i64 = 0;
        let mut j_3998: f64 = f64::NAN;
        let mut k_3999: f64 = f64::NAN;
        let mut q_4000: f64 = f64::NAN;
        let mut n_4001: f64 = f64::NAN;
        let mut H_4002: f64 = f64::NAN;
        let mut xa_4003: f64 = f64::NAN;
        let mut xb_4004: f64 = f64::NAN;
        let mut F_4005: f64 = f64::NAN;
        let mut e_4006: i64 = 0;
        let mut Z_4007: f64 = f64::NAN;
        let mut E_4008: R<S24> = <R<S24>>::u();
        let mut L_4009: f64 = f64::NAN;
        let mut M_4010: f64 = f64::NAN;
        let mut R_4011: f64 = f64::NAN;
        let mut lv_4012: f64 = f64::NAN;
        let mut hz_4013: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8567: f64 = f64::NAN;
        let mut R_2_8568: f64 = f64::NAN;
        let mut x_3_8571: f64 = f64::NAN;
        let mut x_4_8572: f64 = f64::NAN;
        let mut v_3_8574: f64 = f64::NAN;
        let mut v_4_8575: f64 = f64::NAN;
        let mut v_5_8576: f64 = f64::NAN;
        let mut v_6_8577: f64 = f64::NAN;
        let mut v_7_8578: f64 = f64::NAN;
        let mut v_8_8579: f64 = f64::NAN;
        let mut y_3_8581: f64 = f64::NAN;
        let mut y_4_8582: f64 = f64::NAN;
        let mut E_2_8584: R<S24> = <R<S24>>::u();
        let mut q_2_8585: f64 = f64::NAN;
        let mut p_3_8587: f64 = f64::NAN;
        let mut j_3_8590: f64 = f64::NAN;
        let mut i_3_8594: f64 = f64::NAN;
        m_3985 = f_3977.m_.get();
        c_3986 = f_3977.c_.get();
        e_4006 = 0;
        Z_4007 = m::min(1.0, (f_3977.sl_.get() * 7.0));
        lv_4012 = f_3977.levels_.get();
        if (!tr(f_3977.on_.get()) || !m_3985.clone().some()) {
            return;
        }
        w_3987 = m_3985.w_.get();;
        h_3988 = m_3985.h_.get();;
        L_4009 = m_3985.L_.r().get(0);;
        M_4010 = m_3985.L_.r().get(1);;
        X_3989 = i64f(m::round(f_3977.X_.get()));;
        Y_3990 = m_3985.Y_.get();;
        self.f_ramp_602(&f_3977, hw_3981, &sky_3982, &tones_3983);
        self.f_boil_600(&f_3977, hw_3981);
        hz_4013 = (if sky_3982.clone().some() { sky_3982.get((sky_3982.len() - 1)) } else { <Arr<f64>>::u() });;
        if (f_3977.rain_.get() > 0.0) {
            self.f_rain_604(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, &mask_3984);
        }
        F_4005 = f_3977.flash_.get();;
        if (F_4005 > 0.01) {
            R_4011 = ((15.0 * m_3985.sx_.get()) + 2.0);;
            x_3991 = (-L_4009);;
            'l1: while (x_3991 < (w_3987 + M_4010)) {
                v_3995 = (((x_3991 + (X_3989 as f64)) - f_3977.fx_.get()) / R_4011);;
                m_3985.gx_.r().setf((x_3991 + 50.0), m::exp(((-v_3995) * v_3995)));;
                x_3991 = x_3991 + 1.0;
            }
            R_2_8568 = ((10.0 * m_3985.sy_.get()) + 1.5);;
            y_3992 = 0;;
            'l2: while ((y_3992 as f64) < h_3988) {
                v_3_8574 = ((((y_3992 as f64) + Y_3990) - f_3977.fy_.get()) / R_2_8568);;
                if (v_3_8574 > 0.0) {
                    v_3_8574 = (v_3_8574 * 1.15);;
                }
                m_3985.gy_.r().set(y_3992, m::exp(((-v_3_8574) * v_3_8574)));;
                y_3992 = y_3992 + 1;
            }
        } else {
            F_4005 = 0.0;;
        }
        xa_4003 = m::max((-L_4009), (f_3977.x0_.get() - (X_3989 as f64)));;
        xb_4004 = m::min((w_3987 + M_4010), (f_3977.x1_.get() - (X_3989 as f64)));;
        y_3_8581 = m::max(0.0, (f_3977.y0_.get() - Y_3990));;
        'l3: while (((y_3_8581 < h_3988) && ((y_3_8581 + Y_3990) < f_3977.y1_.get())) && ((y_3_8581 + Y_3990) < bh_3980)) {
            H_4002 = (if hz_4013.clone().some() { (f_3977.haze_.get() * self.f_cl_590_0(((y_3_8581 - (20.0 * m_3985.sy_.get())) / (14.0 * m_3985.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8571 = xa_4003;;
            'l4: while (x_3_8571 < xb_4004) {
                'c4: {
                    e_2_8567 = 0.0;;
                    if ((x_3_8571 < 0.0) || (x_3_8571 >= w_3987)) {
                        E_4008 = m_3985.en_.r().get((if (x_3_8571 < 0.0) { 0 } else { 1 }));;
                        q_4000 = (if (x_3_8571 < 0.0) { (((y_3_8581 * L_4009) - 1.0) - x_3_8571) } else { (((y_3_8581 * M_4010) + x_3_8571) - w_3987) });;
                        if (E_4008.k_.r().getf(q_4000) == 0.0) {
                            break 'c4;
                        }
                        p_3993 = (E_4008.p_.r().getif(q_4000) as f64);;
                        a_3994 = (m_3985.a_.r().getf(p_3993) * E_4008.k_.r().getf(q_4000));;
                        e_2_8567 = E_4008.m_.r().getf((if (x_3_8571 < 0.0) { (-1.0 - x_3_8571) } else { (x_3_8571 - w_3987) }));;
                    } else {
                        p_3993 = ((y_3_8581 * w_3987) + x_3_8571);;
                        a_3994 = m_3985.a_.r().getf(p_3993);;
                        if (Z_4007 > 0.0) {
                            a_3994 = (a_3994 * (1.0 - (Z_4007 * m_3985.F_.r().getf(p_3993))));;
                            if (x_3_8571 < 3.0) {
                                p_3993 = (p_3993 + (3.0 - x_3_8571));;
                            } else {
                                if (x_3_8571 > (w_3987 - 4.0)) {
                                    p_3993 = (p_3993 - ((x_3_8571 - w_3987) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3994 == 0.0) {
                        break 'c4;
                    }
                    j_3998 = ((((y_3_8581 + Y_3990) * bw_3979) + x_3_8571) + (X_3989 as f64));;
                    if (mask_3984.clone().some() && !tr(mask_3984.getf(j_3998))) {
                        break 'c4;
                    }
                    v_4_8575 = (m_3985.t_.r().getf(p_3993) * 7.4);;
                    if (e_2_8567 != 0.0) {
                        v_4_8575 = (v_4_8575 + ((E_4008.v_.r().getf(q_4000) - v_4_8575) * e_2_8567));;
                    }
                    g_3996 = 0.0;;
                    if (F_4005 > 0.0) {
                        g_3996 = (m_3985.gx_.r().getf((x_3_8571 + 50.0)) * m_3985.gy_.r().getf(y_3_8581));;
                        v_4_8575 = (v_4_8575 + ((F_4005 * ((g_3996 * (2.1 + (0.5 * v_4_8575))) + 0.45)) * (if tr(lv_4012) { 0.55 } else { 1.0 })));;
                        g_3996 = (g_3996 * (F_4005 * 0.35));;
                    }
                    if tr(lv_4012) {
                        if (a_3994 < 0.5) {
                            break 'c4;
                        }
                        a_3994 = 1.0;;
                        v_5_8576 = ((((i64f(m::floor(((v_4_8575 / 8.0) * lv_4012))) as f64) + 0.5) / lv_4012) * 7.99);;
                        if ((v_5_8576 > 7.99) && (F_4005 == 0.0)) {
                            v_5_8576 = 7.99;;
                        }
                        k_3999 = (v_5_8576 - ((i32f(v_5_8576) | i32i(0)) as f64));;
                        i_3997 = (i32f(v_5_8576) | i32i(0));;
                    } else {
                        i_3997 = (i32f(v_4_8575) | i32i(0));;
                        v_4_8575 = (v_4_8575 - (i_3997 as f64));;
                        k_3999 = (if (i_3997 > 6) { v_4_8575 } else { (if (v_4_8575 > 0.68) { ((v_4_8575 - 0.68) * 3.1) } else { 0.0 }) });;
                    }
                    if ((i_3997 > 7) && (F_4005 == 0.0)) {
                        i_3997 = 7;;
                        k_3999 = 0.0;;
                    } else {
                        if (i_3997 > 8) {
                            i_3997 = 9;;
                            k_3999 = 0.0;;
                        }
                    }
                    q_4000 = ((i_3997 * 3) as f64);;
                    j_3998 = (j_3998 * 3.0);;
                    n_4001 = (H_4002 * (1.0 - g_3996));;
                    v_6_8577 = (c_3986.getf(q_4000) + ((c_3986.getf((q_4000 + 3.0)) - c_3986.getf(q_4000)) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_6_8577 = (v_6_8577 + ((hz_4013.get(0) - v_6_8577) * n_4001));;
                    }
                    { let t0 = j_3998; let t1 = buf_3978.getif(t0); let t2 = ((t1 as f64) + ((v_6_8577 - (buf_3978.getif(j_3998) as f64)) * a_3994)); buf_3978.setf(t0, t2);  };
                    v_7_8578 = (c_3986.getf((q_4000 + 1.0)) + ((c_3986.getf((q_4000 + 4.0)) - c_3986.getf((q_4000 + 1.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_7_8578 = (v_7_8578 + ((hz_4013.get(1) - v_7_8578) * n_4001));;
                    }
                    { let t3 = (j_3998 + 1.0); let t4 = buf_3978.getif(t3); let t5 = ((t4 as f64) + ((v_7_8578 - (buf_3978.getif((j_3998 + 1.0)) as f64)) * a_3994)); buf_3978.setf(t3, t5);  };
                    v_8_8579 = (c_3986.getf((q_4000 + 2.0)) + ((c_3986.getf((q_4000 + 5.0)) - c_3986.getf((q_4000 + 2.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_8_8579 = (v_8_8579 + ((hz_4013.get(2) - v_8_8579) * n_4001));;
                    }
                    { let t6 = (j_3998 + 2.0); let t7 = buf_3978.getif(t6); let t8 = ((t7 as f64) + ((v_8_8579 - (buf_3978.getif((j_3998 + 2.0)) as f64)) * a_3994)); buf_3978.setf(t6, t8);  };
                }
                x_3_8571 = x_3_8571 + 1.0;
            }
            y_3_8581 = y_3_8581 + 1.0;
        }
        if ((m_3985.c_.get() == 2.0) && (Y_3990 > f_3977.y0_.get())) {
            y_4_8582 = f_3977.y0_.get();;
            'l5: while (y_4_8582 < Y_3990) {
                x_4_8572 = f_3977.x0_.get();;
                'l6: while (x_4_8572 < f_3977.x1_.get()) {
                    'c6: {
                        p_3_8587 = (x_4_8572 - (X_3989 as f64));;
                        if ((p_3_8587 < (-L_4009)) || (p_3_8587 >= (w_3987 + M_4010))) {
                            break 'c6;
                        }
                        if ((p_3_8587 < 0.0) || (p_3_8587 >= w_3987)) {
                            E_2_8584 = m_3985.en_.r().get((if (p_3_8587 < 0.0) { 0 } else { 1 }));;
                            q_2_8585 = (if (p_3_8587 < 0.0) { (-1.0 - p_3_8587) } else { (p_3_8587 - w_3987) });;
                            if ((E_2_8584.k_.r().getf(q_2_8585) * m_3985.a_.r().get(E_2_8584.p_.r().getif(q_2_8585))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3985.a_.r().getf(p_3_8587) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8590 = (((y_4_8582 * bw_3979) + x_4_8572) * 3.0);;
                        if (mask_3984.clone().some() && !tr(mask_3984.getf((j_3_8590 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8594 = (((Y_3990 * bw_3979) + x_4_8572) * 3.0);;
                        buf_3978.setif(j_3_8590, buf_3978.getif(i_3_8594));;
                        buf_3978.setif((j_3_8590 + 1.0), buf_3978.getif((i_3_8594 + 1.0)));;
                        buf_3978.setif((j_3_8590 + 2.0), buf_3978.getif((i_3_8594 + 2.0)));;
                    }
                    x_4_8572 = x_4_8572 + 1.0;
                }
                y_4_8582 = y_4_8582 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3711.getf(f_3977.bs_.get())) && (f_3977.ub_.get() < 0.3)) && !same(f_3977.bid_.get(), f_3977.nb_.get())) {
            self.f_forge_605(&f_3977, X_3989, bw_3979, bh_3980, &mask_3984);
        }
        if (f_3977.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, hw_3981, &mask_3984);
        }
    }

    fn f_px_616_1(&self, x_4085: f64, y_4086: f64, c_4087: &Arr<f64>, a_4088: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4087 = c_4087.clone();
        let mut i_4089: f64 = f64::NAN;
        let mut x_2_8596: f64 = f64::NAN;
        let mut y_2_8597: f64 = f64::NAN;
        x_2_8596 = self.f_fl__615(x_4085);;
        y_2_8597 = self.f_fl__615(y_4086);;
        if ((((x_2_8596 < self.g_clip_6.x0_.get()) || (x_2_8596 >= self.g_clip_6.x1_.get())) || (y_2_8597 < self.g_clip_6.y0_.get())) || (y_2_8597 >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4089 = (((y_2_8597 * 128.0) + x_2_8596) * 3.0);
        if (a_4088.is_nan() || (a_4088 >= 1.0)) {
            l_g_fb_5.setf(i_4089, c_4087.get(0));;
            l_g_fb_5.setf((i_4089 + 1.0), c_4087.get(1));;
            l_g_fb_5.setf((i_4089 + 2.0), c_4087.get(2));;
        } else {
            if (a_4088 > 0.0) {
                l_g_fb_5.setif(i_4089, (i32f((((l_g_fb_5.getif(i_4089) as f64) + ((c_4087.get(0) - (l_g_fb_5.getif(i_4089) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.setif((i_4089 + 1.0), (i32f((((l_g_fb_5.getif((i_4089 + 1.0)) as f64) + ((c_4087.get(1) - (l_g_fb_5.getif((i_4089 + 1.0)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
                l_g_fb_5.setif((i_4089 + 2.0), (i32f((((l_g_fb_5.getif((i_4089 + 2.0)) as f64) + ((c_4087.get(2) - (l_g_fb_5.getif((i_4089 + 2.0)) as f64)) * a_4088)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_pourSky_926(&self, a_6609: f64) {
        let mut x_6610: i64 = 0;
        let mut y_6611: i64 = 0;
        let mut h_6612: f64 = f64::NAN;
        let mut u_6613: f64 = f64::NAN;
        let mut c_6614: Arr<f64> = <Arr<f64>>::u();
        let mut d_6615: Arr<f64> = <Arr<f64>>::u();
        let mut n_6616: i64 = 0;
        c_6614 = self.f_mix_4(&self.g_G_6318.r().s0_.get(), &Arr::of(vec![32.0, 48.0, 88.0]), 0.25);
        d_6615 = self.f_mix_4(&self.g_G_6318.r().s0_.get(), &self.g_G_6318.r().s1_.get(), 0.55);
        n_6616 = i64f(m::floor((self.g_TT_6314.get() * 1.2)));
        x_6610 = 62;;
        'l1: while (x_6610 < 122) {
            u_6613 = self.f_hs_901_0(((i64f(m::floor((((x_6610 + n_6616) as f64) / 5.0))) as f64) * 1.7));;
            h_6612 = ((7.0 + (5.0 * self.f_vn_903_1((((x_6610 as f64) + (self.g_TT_6314.get() * 1.2)) / 9.0), 200))) - ((1.0 - a_6609) * 14.0));;
            y_6611 = 5;;
            'l2: while ((y_6611 as f64) < (5.0 + h_6612)) {
                self.f_px_616_1((x_6610 as f64), (y_6611 as f64), &c_6614, 0.85);
                y_6611 = y_6611 + 1;
            }
            'l3: while (y_6611 < 31) {
                self.f_px_616_1((x_6610 as f64), (y_6611 as f64), &(if (u_6613 > 0.5) { d_6615.clone() } else { c_6614.clone() }), (0.3 * a_6609));
                y_6611 = y_6611 + 1;
            }
            x_6610 = x_6610 + 1;
        }
    }

    fn f_lid_927(&self, a_6617: f64) {
        let mut x_6618: i64 = 0;
        let mut y_6619: i64 = 0;
        let mut h_6620: f64 = f64::NAN;
        let mut v_6621: f64 = f64::NAN;
        let mut d_6622: f64 = f64::NAN;
        let mut c0_6623: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6624: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6625: Arr<f64> = <Arr<f64>>::u();
        let mut n_6626: f64 = f64::NAN;
        let mut up_6627: f64 = f64::NAN;
        c0_6623 = self.f_mix_4(&self.g_G_6318.r().s0_.get(), &Arr::of(vec![12.0, 24.0, 32.0]), 0.25);
        c1_6624 = self.f_mix_4(&self.g_G_6318.r().s0_.get(), &self.g_G_6318.r().s1_.get(), 0.16);
        c2_6625 = self.f_mix_4(&self.g_G_6318.r().s0_.get(), &self.g_G_6318.r().s1_.get(), 0.34);
        n_6626 = (self.g_TT_6314.get() * 5.0);
        up_6627 = ((1.0 - a_6617) * 30.0);
        x_6618 = 62;;
        'l1: while (x_6618 < 122) {
            h_6620 = ((((25.0 - (((x_6618 - 62) as f64) * 0.13)) + ((self.f_vn_903_1((((x_6618 as f64) - n_6626) / 7.0), 210) - 0.5) * 7.0)) + ((self.f_vn_903_1((((x_6618 as f64) - n_6626) / 2.3), 215) - 0.5) * 2.5)) - up_6627);;
            y_6619 = 5;;
            'l2: while ((y_6619 as f64) < h_6620) {
                d_6622 = (h_6620 - (y_6619 as f64));;
                v_6621 = (self.f_vn_903_0(((((x_6618 as f64) - n_6626) + ((y_6619 as f64) * 1.5)) / 13.0), (((y_6619 as f64) / 4.4) + 220.0)) + (if (d_6622 < 3.0) { (-0.2) } else { 0.0 }));;
                self.f_px_616_1((x_6618 as f64), (y_6619 as f64), &(if (v_6621 < 0.42) { c0_6623.clone() } else { (if (v_6621 < 0.62) { c1_6624.clone() } else { c2_6625.clone() }) }), f64::NAN);
                y_6619 = y_6619 + 1;
            }
            x_6618 = x_6618 + 1;
        }
    }

    fn f_sky_922(&self) {
        let mut y_6576: i64 = 0;
        let mut q_6578: f64 = f64::NAN;
        let mut c_6579: Arr<f64> = <Arr<f64>>::u();
        let mut g_6580: Ta<f64> = <Ta<f64>>::u();
        let mut i_6581: i64 = 0;
        let mut a_6582: f64 = f64::NAN;
        let mut s0_6583: Arr<f64> = <Arr<f64>>::u();
        let mut s1_6584: Arr<f64> = <Arr<f64>>::u();
        let mut nn_6585: i64 = 0;
        let mut y_2_9659: f64 = f64::NAN;
        let mut y_3_9660: f64 = f64::NAN;
        let mut q_3_9662: f64 = f64::NAN;
        let mut a_2_9664: f64 = f64::NAN;
        let mut i_3_9666: f64 = f64::NAN;
        g_6580 = self.g_G_6318.r().g_.get();
        s0_6583 = self.g_G_6318.r().s0_.get();
        s1_6584 = self.g_G_6318.r().s1_.get();
        nn_6585 = 13;
        y_6576 = 5;;
        'l1: while (y_6576 < 31) {
            q_6578 = ((i64f(m::round((self.f_clamp_2_0((((y_6576 - 5) as f64) / 21.0), 0, 1) * (nn_6585 as f64)))) as f64) / (nn_6585 as f64));;
            c_6579 = self.f_mix_4(&s0_6583, &s1_6584, (q_6578 * (0.6 + (0.4 * q_6578))));;
            self.f_hl_618_0(62.0, (y_6576 as f64), 60.0, &(if (self.g_G_6318.r().fl_.get() > 0.01) { self.f_mix_4(&c_6579, &Arr::of(vec![255.0, 240.0, 255.0]), (self.g_G_6318.r().fl_.get() * 0.16)) } else { c_6579.clone() }), f64::NAN);
            y_6576 = y_6576 + 1;
        }
        a_6582 = (self.g_G_6318.r().ni_.get() * self.f_clamp_2_0(((g_6580.get(0) * 1.6) - 0.4), 0, 1));;
        if (a_6582 > 0.02) {
            i_6581 = 0;;
            'l2: while (i_6581 < 24) {
                q_3_9662 = self.f_hs_901_0(((i_6581 as f64) * 1.9));;
                self.f_px_616_0((62.0 + (self.f_hs_901_0(((i_6581 as f64) * 3.1)) * 60.0)), (5.0 + (self.f_hs_901_0(((i_6581 as f64) * 7.7)) * 17.0)), (if (q_3_9662 > 0.6) { [255.0, 244.0, 216.0] } else { [200.0, 220.0, 255.0] }), ((a_6582 * (0.4 + (q_3_9662 * 0.5))) * (0.8 + (0.2 * m::sin(((self.g_TT_6314.get() * 0.9) + ((i_6581 * 2) as f64)))))));
                i_6581 = i_6581 + 1;
            }
        }
        self.f_aurora_924();
        a_2_9664 = ((self.f_clamp_2_0(((g_6580.get(0) * 1.7) - 0.2), 0, 1) * (1.0 - self.g_G_6318.r().tw_.get())) * self.g_ST_6317.r().dfa_.get());;
        y_2_9659 = (23.0 + ((1.0 - self.g_G_6318.r().du_.get()) * ((if (self.g_G_6318.r().ni_.get() > 0.3) { 13 } else { (-30) }) as f64)));;
        if ((a_2_9664 > 0.02) && (self.g_G_6318.r().du_.get() > 0.02)) {
            self.f_lite_907(99, y_2_9659, 34.0, 17, ((0.4 * a_2_9664) * self.g_G_6318.r().du_.get()), (s1_6584.get(0) / 255.0), (s1_6584.get(1) / 300.0), (s1_6584.get(2) / 380.0));
            self.f_disk_923(99, y_2_9659, &self.f_mix_4(&self.g_G_6318.r().bm_.get(), &Arr::of(vec![255.0, 252.0, 232.0]), 0.7), (a_2_9664 * self.f_clamp_2_0((self.g_G_6318.r().du_.get() * 3.0), 0, 1)));
        }
        y_3_9660 = (11.0 + ((1.0 - self.g_G_6318.r().ni_.get()) * 30.0));;
        if (((a_2_9664 > 0.02) && (self.g_G_6318.r().ni_.get() > 0.1)) && (self.g_G_6318.r().moon_.get() > 0.01)) {
            i_3_9666 = (a_2_9664 * self.g_G_6318.r().moon_.get());;
            self.f_lite_907(99, y_3_9660, 20.0, 14, (i_3_9666 * 0.36), 0.6, 0.75, 1.0);
            self.f_disk_923(99, y_3_9660, &Arr::of(vec![255.0, 248.0, 228.0]), i_3_9666);
            self.f_gp_905_0((99 - 2), (y_3_9660 - 1.0), 2.0, 2.0, &Arr::of(vec![220.0, 216.0, 224.0]), i_3_9666);
            self.f_gp_905_0((99 + 1), (y_3_9660 + 1.0), 2.0, 1.0, &Arr::of(vec![220.0, 216.0, 224.0]), i_3_9666);
        }
        if (g_6580.get(10) > 0.03) {
            self.f_greys_925(g_6580.get(10));
        }
        self.f_clouds_919();
        if tr(self.g_ST_6317.r().sfr_.r().on_.get()) {
            self.f_draw_610(&self.g_ST_6317.r().sfr_.get(), &self.g_fb_5, 128.0, 64.0, [self.f_clamp_2_0(((1.0 - self.g_G_6318.r().du_.get()) - self.g_G_6318.r().ni_.get()), 0, 1), self.g_G_6318.r().du_.get(), self.g_G_6318.r().ni_.get()], &Arr::<Arr<f64>>::of(vec![s0_6583.clone(), s1_6584.clone()]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (g_6580.get(2) > 0.03) {
            self.f_pourSky_926(g_6580.get(2));
        }
        if (g_6580.get(11) > 0.02) {
            self.f_lid_927(g_6580.get(11));
        }
    }

    fn f_clamp_2_2(&self, v_321: f64, a_322: i64, b_323: f64) -> f64 {
        return (if (v_321 < (a_322 as f64)) { (a_322 as f64) } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_O_911(&self, h_6485: [f64; 3], d_6486: f64) -> Arr<f64> {
        let mut z_6487: Sym = Sym(0);
        let mut v_6488: Arr<f64> = <Arr<f64>>::u();
        let mut k_6489: f64 = f64::NAN;
        let mut r_6490: Arr<f64> = <Arr<f64>>::u();
        let mut i_6491: i64 = 0;
        let mut v_2_9616: [f64; 3] = <[f64; 3]>::u();
        z_6487 = self.st.cat(self.st.hex(&h_6485), self.st.num(d_6486));
        v_6488 = self.g_G_6318.r().mO_.r().get((z_6487.0 as f64));
        if v_6488.clone().some() {
            return v_6488.clone();
        }
        v_2_9616 = self.f_C_1_0(h_6485);;
        k_6489 = self.f_clamp_2_2((d_6486 * (((0.35 + (self.g_G_6318.r().g_.r().get(9) * 1.1)) + (self.g_G_6318.r().g_.r().get(1) * 0.25)) + (self.g_G_6318.r().g_.r().get(4) * 0.4))), 0, 0.97);;
        r_6490 = Arr::<f64>::of(vec![0.0, 0.0, 0.0]);;
        i_6491 = 0;;
        'l1: while (i_6491 < 3) {
            r_6490.set(i_6491, ((m::min(255.0, (((vg(&v_2_9616, i_6491) * self.g_G_6318.r().ld_.r().get(i_6491)) / 200.0) + (self.g_G_6318.r().fl_.get() * 26.0))) * (1.0 - k_6489)) + (self.g_G_6318.r().s1_.r().get(i_6491) * k_6489)));;
            i_6491 = i_6491 + 1;
        }
        return { let t0 = (self.g_G_6318.r().mO_.get()); let t1 = z_6487; let t2 = r_6490.clone(); t0.set((t1.0 as f64), t2.clone()); t2 };
    }

    fn f_gp_905_1(&self, x_6444: f64, y_6445: f64, w_6446: f64, h_6447: f64, c_6448: &Arr<f64>, a_6449: f64) {
        self.f_rect_617((i64f(m::round(x_6444)) as f64), (i64f(m::round(y_6445)) as f64), w_6446, h_6447, &c_6448, a_6449);
    }

    fn f_cottage_929(&self) {
        let mut on_6645: f64 = f64::NAN;
        let mut c_6646: Arr<f64> = <Arr<f64>>::u();
        let mut rs_6647: Arr<f64> = <Arr<f64>>::u();
        let mut r_6648: Arr<f64> = <Arr<f64>>::u();
        let mut w_6649: Arr<f64> = <Arr<f64>>::u();
        let mut i_6650: i64 = 0;
        let mut wd_6651: f64 = f64::NAN;
        let mut s_6652: Arr<f64> = <Arr<f64>>::u();
        on_6645 = self.f_clamp_2_0((((((self.g_G_6318.r().du_.get() * 1.4) + (self.g_G_6318.r().ni_.get() * 1.5)) + self.g_G_6318.r().g_.r().get(11)) + (self.g_G_6318.r().g_.r().get(9) * 0.5)) + (self.g_G_6318.r().g_.r().get(2) * 0.6)), 0, 1);
        c_6646 = self.f_O_911([216.0, 120.0, 104.0], 0.3);
        rs_6647 = self.f_O_911([255.0, 255.0, 255.0], 0.25);
        r_6648 = self.f_mix_4(&self.f_O_911([140.0, 108.0, 132.0], 0.3), &rs_6647, self.f_sm_904_0(self.g_G_6318.r().g_.r().get(6), 0.5, 0.75));
        w_6649 = self.f_mix_4(&self.f_O_911([124.0, 88.0, 112.0], 0.3), &Arr::of(vec![255.0, 224.0, 136.0]), on_6645);
        wd_6651 = (0.3 + (self.g_G_6318.r().g_.r().get(13) * 1.4));
        s_6652 = self.f_mix_4(&self.g_G_6318.r().s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        self.f_rect_617(80.0, 28.0, 7.0, 3.0, &c_6646, f64::NAN);
        self.f_hl_618_0(79.0, 27.0, 9.0, &r_6648, f64::NAN);
        self.f_hl_618_0(80.0, 26.0, 7.0, &r_6648, f64::NAN);
        self.f_hl_618_0(82.0, 25.0, 4.0, &r_6648, f64::NAN);
        if (self.g_G_6318.r().g_.r().get(6) > 0.2) {
            self.f_hl_618_0(79.0, 27.0, 4.0, &rs_6647, f64::NAN);
            self.f_hl_618_0(80.0, 26.0, 2.0, &rs_6647, f64::NAN);
            self.f_hl_618_0(86.0, 27.0, 2.0, &rs_6647, f64::NAN);
        }
        self.f_rect_617(84.0, 24.0, 1.0, 2.0, &c_6646, f64::NAN);
        self.f_rect_617(81.0, 29.0, 2.0, 1.0, &w_6649, f64::NAN);
        self.f_rect_617(84.0, 29.0, 2.0, 1.0, &w_6649, f64::NAN);
        if (self.g_G_6318.r().g_.r().get(9) < 0.6) {
            i_6650 = 0;;
            'l1: while (i_6650 < 8) {
                self.f_gp_905_1(((84.0 + ((i_6650 as f64) * wd_6651)) + (m::sin(((self.g_TT_6314.get() * 0.8) - ((i_6650 as f64) * 0.7))) * (0.3 + ((i_6650 as f64) * 0.08)))), (23.0 - ((i_6650 as f64) * (1.1 - (wd_6651 * 0.35)))), ((if (i_6650 > 3) { 2 } else { 1 }) as f64), 1.0, &s_6652, (0.75 - ((i_6650 as f64) * 0.08)));
                i_6650 = i_6650 + 1;
            }
        }
        if (on_6645 > 0.1) {
            self.f_lite_907(83, 29.0, 9.0, 4, (on_6645 * 0.3), 1.0, 0.8, 0.4);
        }
    }

    fn f_mountains_928(&self) {
        let mut g_6628: Ta<f64> = <Ta<f64>>::u();
        let mut x_6629: i64 = 0;
        let mut y_6630: i64 = 0;
        let mut k_6631: i64 = 0;
        let mut i_6632: i64 = 0;
        let mut f_6633: Ta<u8> = <Ta<u8>>::u();
        let mut cv_6634: f64 = f64::NAN;
        let mut L_6635: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut c_6636: Arr<f64> = <Arr<f64>>::u();
        let mut w1_6637: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6638: Arr<f64> = <Arr<f64>>::u();
        let mut low_6639: f64 = f64::NAN;
        let mut S_6640: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut th_6641: f64 = f64::NAN;
        let mut sh_6642: f64 = f64::NAN;
        let mut pw_6643: f64 = f64::NAN;
        let mut v_6644: f64 = f64::NAN;
        let mut c_3_9690: Arr<f64> = <Arr<f64>>::u();
        g_6628 = self.g_G_6318.r().g_.get();
        f_6633 = self.g_fb_5.clone();
        cv_6634 = g_6628.get(6);
        L_6635 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), self.f_O_911([248.0, 252.0, 255.0], 0.45), self.f_O_911([148.0, 176.0, 228.0], 0.4), self.f_O_911([168.0, 176.0, 212.0], 0.4), self.f_O_911([124.0, 140.0, 192.0], 0.4), self.f_O_911([124.0, 172.0, 144.0], 0.4), self.f_O_911([92.0, 144.0, 128.0], 0.3)]);
        w1_6637 = L_6635.get(1);
        w2_6638 = self.f_O_911([220.0, 232.0, 252.0], 0.4);
        low_6639 = (self.g_G_6318.r().du_.get() * g_6628.get(0));
        S_6640 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), w1_6637.clone(), L_6635.get(2), w1_6637.clone(), L_6635.get(2), self.f_mix_4(&L_6635.get(5), &w2_6638, 0.75), self.f_mix_4(&L_6635.get(6), &w2_6638, 0.45)]);
        th_6641 = (cv_6634 * 1.15);
        sh_6642 = (self.g_ST_6317.r().dr_.get() * 2.2);
        pw_6643 = self.g_G_6318.r().pw_.get();
        if (low_6639 > 0.05) {
            c_6636 = self.f_mix_4(&L_6635.get(1), &self.g_G_6318.r().bm_.get(), (0.5 * low_6639));;
            L_6635.set(1, c_6636.clone());;
            S_6640.set(1, c_6636.clone());;
            S_6640.set(3, c_6636.clone());;
            {  let t0 = self.f_mix_4(&L_6635.get(3), &self.g_G_6318.r().bm_.get(), (0.4 * low_6639)); L_6635.set(3, t0); };
        }
        y_6630 = 0;;
        'l1: while (y_6630 < 26) {
            x_6629 = 0;;
            'l2: while (x_6629 < 60) {
                'c2: {
                    k_6631 = self.g_MT_6322.r().geti(((y_6630 * 60) + x_6629));;
                    if !(k_6631 != 0) {
                        break 'c2;
                    }
                    c_3_9690 = (if (((k_6631 > 2) && (cv_6634 > 0.02)) && (((self.g_MIST_6329.r().get(((y_6630 * 60) + x_6629)) * 0.8) + 0.1) < th_6641)) { S_6640.get(k_6631) } else { L_6635.get(k_6631) });;
                    v_6644 = 1.0;;
                    if ((pw_6643 > 0.02) && (k_6631 != 0)) {
                        v_6644 = (1.0 - ((pw_6643 * 0.3) * self.f_sm_904_0(m::sin(((((x_6629 as f64) + ((y_6630 as f64) * 0.8)) - sh_6642) * 0.13)), (-0.1), 0.35)));;
                    }
                    i_6632 = (((((y_6630 + 5) * 128) + x_6629) + 62) * 3);;
                    f_6633.set(i_6632, (c_3_9690.get(0) * v_6644));;
                    f_6633.set((i_6632 + 1), (c_3_9690.get(1) * ((v_6644 * 0.8) + 0.2)));;
                    f_6633.set((i_6632 + 2), (c_3_9690.get(2) * ((v_6644 * 0.35) + 0.65)));;
                }
                x_6629 = x_6629 + 1;
            }
            y_6630 = y_6630 + 1;
        }
        self.f_cottage_929();
    }

    fn f_gp_905_2(&self, x_6444: f64, y_6445: i64, w_6446: f64, h_6447: f64, c_6448: &Arr<f64>, a_6449: f64) {
        self.f_rect_617((i64f(m::round(x_6444)) as f64), (y_6445 as f64), w_6446, h_6447, &c_6448, a_6449);
    }

    fn f_line_624_0(&self, x0_4150: i64, y0_4151: i64, x1_4152: i64, y1_4153: i64, c_4154: &Arr<f64>, a_4155: f64) {
        let mut c_4154 = c_4154.clone();
        let mut dx_4156: i64 = 0;
        let mut dy_4157: i64 = 0;
        let mut n_4158: i64 = 0;
        let mut i_4159: i64 = 0;
        dx_4156 = (x1_4152 - x0_4150);
        dy_4157 = (y1_4153 - y0_4151);
        n_4158 = 1.max(dx_4156.abs().max(dy_4157.abs()));
        i_4159 = 0;;
        'l1: while (i_4159 <= n_4158) {
            self.f_px_616_1((((x0_4150 as f64) + (((dx_4156 * i_4159) as f64) / (n_4158 as f64))) + 0.5), (((y0_4151 as f64) + (((dy_4157 * i_4159) as f64) / (n_4158 as f64))) + 0.5), &c_4154, a_4155);
            i_4159 = i_4159 + 1;
        }
    }

    fn f_sm_904_2(&self, v_6441: f64, a_6442: i64, b_6443: i64) -> f64 {
        let mut v_2_9608: f64 = f64::NAN;
        v_2_9608 = self.f_clamp_2_0(((v_6441 - (a_6442 as f64)) / ((b_6443 - a_6442) as f64)), 0, 1);;
        return ((v_2_9608 * v_2_9608) * (3.0 - (2.0 * v_2_9608)));
    }

    fn f_line_624_1(&self, x0_4150: f64, y0_4151: f64, x1_4152: f64, y1_4153: f64, c_4154: &Arr<f64>, a_4155: f64) {
        let mut c_4154 = c_4154.clone();
        let mut dx_4156: f64 = f64::NAN;
        let mut dy_4157: f64 = f64::NAN;
        let mut n_4158: i64 = 0;
        let mut i_4159: i64 = 0;
        dx_4156 = (x1_4152 - x0_4150);
        dy_4157 = (y1_4153 - y0_4151);
        n_4158 = 1.max(i64f(m::round(m::max(m::abs(dx_4156), m::abs(dy_4157)))));
        i_4159 = 0;;
        'l1: while (i_4159 <= n_4158) {
            self.f_px_616_1(((x0_4150 + ((dx_4156 * (i_4159 as f64)) / (n_4158 as f64))) + 0.5), ((y0_4151 + ((dy_4157 * (i_4159 as f64)) / (n_4158 as f64))) + 0.5), &c_4154, a_4155);
            i_4159 = i_4159 + 1;
        }
    }

    fn f_crackLine_933(&self, P_6699: &Arr<[f64; 2]>, u_6700: f64, c_6701: &Arr<f64>, d_6702: &Arr<f64>, a_6703: f64) {
        let mut i_6704: i64 = 0;
        let mut n_6705: i64 = 0;
        let mut z_6706: f64 = f64::NAN;
        let mut k_6707: f64 = f64::NAN;
        n_6705 = (P_6699.len() - 1);
        z_6706 = (u_6700 * (n_6705 as f64));
        i_6704 = 0;;
        'l1: while ((i_6704 < n_6705) && ((i_6704 as f64) < z_6706)) {
            k_6707 = m::min(1.0, (z_6706 - (i_6704 as f64)));;
            self.f_line_624_1(P_6699.at(i_6704)[0], (P_6699.at(i_6704)[1] + 1.0), (P_6699.at(i_6704)[0] + ((P_6699.at((i_6704 + 1))[0] - P_6699.at(i_6704)[0]) * k_6707)), ((P_6699.at(i_6704)[1] + 1.0) + ((P_6699.at((i_6704 + 1))[1] - P_6699.at(i_6704)[1]) * k_6707)), &d_6702, a_6703);
            self.f_line_624_1(P_6699.at(i_6704)[0], P_6699.at(i_6704)[1], (P_6699.at(i_6704)[0] + ((P_6699.at((i_6704 + 1))[0] - P_6699.at(i_6704)[0]) * k_6707)), (P_6699.at(i_6704)[1] + ((P_6699.at((i_6704 + 1))[1] - P_6699.at(i_6704)[1]) * k_6707)), &c_6701, a_6703);
            i_6704 = i_6704 + 1;
        }
    }

    fn f_cracks_934(&self, ice_6708: f64) {
        let mut p_6709: f64 = f64::NAN;
        let mut n_6710: i64 = 0;
        let mut q_6711: f64 = f64::NAN;
        let mut a_6712: f64 = f64::NAN;
        let mut c_6713: Arr<f64> = <Arr<f64>>::u();
        let mut d_6714: Arr<f64> = <Arr<f64>>::u();
        let mut P_6715: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut B_6716: [f64; 3] = <[f64; 3]>::u();
        let mut s_6717: f64 = f64::NAN;
        let mut u_6718: f64 = f64::NAN;
        let mut u_2_9731: f64 = f64::NAN;
        p_6709 = ((self.g_TT_6314.get() + 8.0) / 21.0);
        n_6710 = i64f(m::floor(p_6709));
        q_6711 = ((p_6709 - (n_6710 as f64)) * 21.0);
        a_6712 = self.f_clamp_2_0(((ice_6708 * 3.0) - 1.6), 0, 1);
        c_6713 = self.f_O_911([255.0, 255.0, 255.0], 0.0);
        d_6714 = self.f_O_911([108.0, 156.0, 208.0], 0.0);
        P_6715 = self.g_CRK_6358.get((n_6710 % 3));
        B_6716 = self.g_BRN_6359.get((n_6710 % 3));
        self.f_line_624_0(66, 33, 78, 32, &d_6714, (0.5 * a_6712));
        self.f_line_624_0(78, 32, 90, 34, &d_6714, (0.5 * a_6712));
        self.f_line_624_0(104, 33, 118, 35, &d_6714, (0.5 * a_6712));
        s_6717 = (a_6712 * (1.0 - self.f_sm_904_2(q_6711, 12, 20)));;
        u_6718 = m::min(1.0, (m::max(0.0, (q_6711 - 0.4)) / 1.1));;
        u_2_9731 = (1.0 - ((1.0 - u_6718) * (1.0 - u_6718)));;
        if (s_6717 < 0.03) {
            return;
        }
        self.f_crackLine_933(&P_6715, u_2_9731, &c_6713, &d_6714, s_6717);
        if (u_2_9731 > 0.6) {
            self.f_crackLine_933(&Arr::<[f64; 2]>::of(vec![P_6715.getf(B_6716[0]), [B_6716[1], B_6716[2]]]), m::min(1.0, ((u_2_9731 - 0.6) * 3.0)), &c_6713, &d_6714, s_6717);
        }
    }

    fn f_rings_931(&self, q_6682: f64, c_6683: &Arr<f64>) {
        let mut i_6684: i64 = 0;
        let mut e_6685: f64 = f64::NAN;
        let mut j_6686: i64 = 0;
        let mut x_6687: f64 = f64::NAN;
        let mut y_6688: i64 = 0;
        i_6684 = 0;;
        'l1: while (i_6684 < 16) {
            'c1: {
                if (self.f_hs_901_0(((i_6684 as f64) * 1.7)) > q_6682) {
                    break 'c1;
                }
                e_6685 = ((self.g_TT_6314.get() * 1.1) + self.f_hs_901_0(((i_6684 as f64) * 3.3)));;
                j_6686 = i64f(m::floor(e_6685));;
                e_6685 = (e_6685 - (j_6686 as f64));;
                y_6688 = (33 + i64f(m::floor((self.f_hs_901_0((((i_6684 as f64) * 2.9) + ((j_6686 as f64) * 7.3))) * 11.0))));;
                x_6687 = (((62 + 10) as f64) + (self.f_hs_901_0((((i_6684 as f64) * 5.7) + ((j_6686 as f64) * 3.1))) * 48.0));;
                if (e_6685 < 0.25) {
                    self.f_gp_905_2(x_6687, (y_6688 - (if (self.g_G_6318.r().g_.r().get(2) > 0.5) { 2 } else { 1 })), 1.0, ((if (self.g_G_6318.r().g_.r().get(2) > 0.5) { 3 } else { 2 }) as f64), &Arr::of(vec![255.0, 255.0, 255.0]), 0.8);
                } else {
                    self.f_hl_618_0(((self.f_rn_900(x_6687) - 1.0) - (i64f(m::floor((e_6685 * 3.0))) as f64)), (y_6688 as f64), 2.0, &c_6683, (0.7 * (1.0 - e_6685)));
                    self.f_hl_618_0((self.f_rn_900(x_6687) + (i64f(m::floor((e_6685 * 3.0))) as f64)), (y_6688 as f64), 2.0, &c_6683, (0.7 * (1.0 - e_6685)));
                }
            }
            i_6684 = i_6684 + 1;
        }
    }

    fn f_caps_932(&self, w_6689: f64) {
        let mut i_6690: i64 = 0;
        let mut u_6691: f64 = f64::NAN;
        let mut k_6692: i64 = 0;
        let mut x_6693: f64 = f64::NAN;
        let mut y_6694: i64 = 0;
        let mut a_6695: f64 = f64::NAN;
        let mut L_6696: i64 = 0;
        let mut c_6697: Arr<f64> = <Arr<f64>>::u();
        let mut d_6698: Arr<f64> = <Arr<f64>>::u();
        c_6697 = self.f_O_911([255.0, 255.0, 255.0], 0.0);
        d_6698 = self.f_O_911([208.0, 232.0, 248.0], 0.0);
        i_6690 = 0;;
        'l1: while (i_6690 < 13) {
            'c1: {
                if (self.f_hs_901_0(((i_6690 as f64) * 6.1)) > (w_6689 * 1.05)) {
                    break 'c1;
                }
                y_6694 = (32 + i64f(m::floor((self.f_hs_901_0(((i_6690 as f64) * 2.3)) * 10.0))));;
                u_6691 = (((self.g_TT_6314.get() * (0.16 + (self.f_hs_901_1(i_6690) * 0.05))) * (0.7 + (w_6689 * 0.4))) + self.f_hs_901_0(((i_6690 as f64) * 4.7)));;
                k_6692 = i64f(m::floor(u_6691));;
                u_6691 = (u_6691 - (k_6692 as f64));;
                x_6693 = ((62.0 + (self.f_hs_901_0((((i_6690 as f64) * 7.9) + ((k_6692 as f64) * 3.7))) * 52.0)) + (u_6691 * (7.0 + (((y_6694 - 31) as f64) * 1.2))));;
                a_6695 = m::min(m::min(1.0, (u_6691 * 5.0)), ((1.0 - u_6691) * 3.0));;
                L_6696 = (2 + i64f(m::floor((((y_6694 - 31) as f64) * 0.4))));;
                self.f_gp_905_2(x_6693, (y_6694 - 1), (L_6696 as f64), 1.0, &c_6697, a_6695);
                self.f_gp_905_2((x_6693 - (L_6696 as f64)), y_6694, ((L_6696 + 1) as f64), 1.0, &d_6698, (a_6695 * 0.75));
                if ((w_6689 > 0.95) && (y_6694 > 36)) {
                    self.f_gp_905_2((x_6693 + 1.0), (y_6694 - 2), ((L_6696 - 1) as f64), 1.0, &c_6697, a_6695);
                    self.f_gp_905_2(((x_6693 - 2.0) - (u_6691 * 4.0)), (y_6694 - 3), 2.0, 1.0, &c_6697, (a_6695 * 0.5));
                }
            }
            i_6690 = i_6690 + 1;
        }
    }

    fn f_smokeIce_948(&self, ice_6849: f64) {
        let mut x_6850: i64 = 0;
        let mut y_6851: i64 = 0;
        let mut q_6852: f64 = f64::NAN;
        let mut i_6853: i64 = 0;
        let mut f_6854: Ta<u8> = <Ta<u8>>::u();
        let mut c_6855: Arr<f64> = <Arr<f64>>::u();
        let mut w_6856: f64 = f64::NAN;
        let mut a_6857: f64 = f64::NAN;
        f_6854 = self.g_fb_5.clone();
        c_6855 = self.f_O_911([255.0, 255.0, 255.0], 0.0);
        w_6856 = self.f_clamp_2_0(((self.g_G_6318.r().g_.r().get(13) * 1.15) - 0.05), 0, 1);
        a_6857 = (self.f_sm_904_0(ice_6849, 0.6, 0.95) * w_6856);
        if (a_6857 < 0.03) {
            return;
        }
        y_6851 = 32;;
        'l1: while (y_6851 < 44) {
            x_6850 = 62;;
            'l2: while (x_6850 < 122) {
                'c2: {
                    q_6852 = (self.f_clamp_2_2((((((self.f_vn_903_0((((x_6850 as f64) - ((self.g_TT_6314.get() * 13.0) * (0.6 + (w_6856 * 0.4)))) / 9.0), (((y_6851 as f64) / 1.5) + 420.0)) * 0.7) + (self.f_vn_903_0((((x_6850 as f64) - ((self.g_TT_6314.get() * 17.0) * (0.6 + (w_6856 * 0.4)))) / 3.5), (((y_6851 as f64) / 1.2) + 440.0)) * 0.3)) - 0.5) + (self.g_G_6318.r().gu_.get() * 0.12)) * 4.0), 0, 0.92) * a_6857);;
                    if (q_6852 < 0.04) {
                        break 'c2;
                    }
                    i_6853 = (((y_6851 * 128) + x_6850) * 3);;
                    { let t0 = i_6853; let t1 = f_6854.geti(t0); let t2 = ((t1 as f64) + ((c_6855.get(0) - (f_6854.geti(i_6853) as f64)) * q_6852)); f_6854.set(t0, t2);  };
                    { let t3 = (i_6853 + 1); let t4 = f_6854.geti(t3); let t5 = ((t4 as f64) + ((c_6855.get(1) - (f_6854.geti((i_6853 + 1)) as f64)) * q_6852)); f_6854.set(t3, t5);  };
                    { let t6 = (i_6853 + 2); let t7 = f_6854.geti(t6); let t8 = ((t7 as f64) + ((c_6855.get(2) - (f_6854.geti((i_6853 + 2)) as f64)) * q_6852)); f_6854.set(t6, t8);  };
                }
                x_6850 = x_6850 + 1;
            }
            y_6851 = y_6851 + 1;
        }
    }

    fn f_ducks_936(&self) {
        let mut i_6732: i64 = 0;
        let mut z_6733: R<S14> = <R<S14>>::u();
        let mut want_6734: bool = false;
        let mut D_6735: Arr<R<S14>> = <Arr<R<S14>>>::u();
        let mut d_6736: f64 = f64::NAN;
        let mut tx_6737: f64 = f64::NAN;
        let mut x_6738: f64 = f64::NAN;
        let mut y_6739: i64 = 0;
        let mut d_2_9736: f64 = f64::NAN;
        want_6734 = (!tr(self.g_G_6318.r().tn_.get()) && re_test("[RD]", &self.st.str(self.g_G_6318.r().page_.get())));
        D_6735 = self.g_ST_6317.r().dk_.get();
        i_6732 = 0;;
        'l1: while (i_6732 < 2) {
            'c1: {
                z_6733 = D_6735.get(i_6732);;
                tx_6737 = (if want_6734 { (((97 + (i_6732 * 8)) as f64) + (((3 - i_6732) as f64) * m::sin(((self.g_TT_6314.get() * 0.13) + ((i_6732 as f64) * 0.8))))) } else { ((128 + (i_6732 * 9)) as f64) });;
                if self.g_FIRST_6316.get() {
                    z_6733.x_.set((tx_6737 + 1e-9));;
                }
                d_6736 = self.f_clamp_2_1((tx_6737 - z_6733.x_.get()), (if want_6734 { (-3.2) } else { -7.0 }), (if want_6734 { 3.2 } else { 7.0 }));;
                if (m::abs(d_6736) > 0.3) {
                    z_6733.d_.set(((if (d_6736 > 0.0) { 1 } else { (-1) }) as f64));;
                }
                {  let t0 = z_6733.x_.get(); let t1 = (t0 + ((self.f_clamp_2_0(d_6736, (-7), 7) * self.g_DT_6315.get()) * (if (m::abs((tx_6737 - z_6733.x_.get())) > 6.0) { 1.4 } else { 1.0 }))); z_6733.x_.set(t1);  };
                if (z_6733.x_.get() > 124.0) {
                    break 'c1;
                }
                x_6738 = self.f_rn_900(z_6733.x_.get());;
                y_6739 = (38 - (i_6732 * 3));;
                d_2_9736 = z_6733.d_.get();;
                self.f_hl_618_0(((x_6738 - 4.0) - ((if (d_2_9736 > 0.0) { 3 } else { 0 }) as f64)), ((y_6739 + 1) as f64), 12.0, &self.f_mix_4(&self.g_G_6318.r().wt_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4), 0.55);
                self.f_rect_617((x_6738 - 2.0), ((y_6739 - 1) as f64), 5.0, 2.0, &self.f_O_911((if (i_6732 != 0) { [200.0, 156.0, 132.0] } else { [232.0, 228.0, 232.0] }), 0.0), f64::NAN);
                self.f_px_616_1((x_6738 - (2.0 * d_2_9736)), ((y_6739 - 2) as f64), &self.f_O_911((if (i_6732 != 0) { [200.0, 156.0, 132.0] } else { [108.0, 84.0, 112.0] }), 0.0), f64::NAN);
                self.f_rect_617((x_6738 + ((if (d_2_9736 > 0.0) { 2 } else { (-3) }) as f64)), ((y_6739 - 3) as f64), 2.0, 2.0, &self.f_O_911((if (i_6732 != 0) { [168.0, 120.0, 96.0] } else { [44.0, 156.0, 124.0] }), 0.0), f64::NAN);
                self.f_px_616_1(((x_6738 + (d_2_9736 * 4.0)) - ((if (d_2_9736 < 0.0) { 0 } else { 0 }) as f64)), ((y_6739 - 2) as f64), &self.f_O_911([255.0, 200.0, 80.0], 0.0), f64::NAN);
            }
            i_6732 = i_6732 + 1;
        }
    }

    fn f_line_624_2(&self, x0_4150: i64, y0_4151: i64, x1_4152: f64, y1_4153: f64, c_4154: &Arr<f64>, a_4155: f64) {
        let mut c_4154 = c_4154.clone();
        let mut dx_4156: f64 = f64::NAN;
        let mut dy_4157: f64 = f64::NAN;
        let mut n_4158: i64 = 0;
        let mut i_4159: i64 = 0;
        dx_4156 = (x1_4152 - (x0_4150 as f64));
        dy_4157 = (y1_4153 - (y0_4151 as f64));
        n_4158 = 1.max(i64f(m::round(m::max(m::abs(dx_4156), m::abs(dy_4157)))));
        i_4159 = 0;;
        'l1: while (i_4159 <= n_4158) {
            self.f_px_616_1((((x0_4150 as f64) + ((dx_4156 * (i_4159 as f64)) / (n_4158 as f64))) + 0.5), (((y0_4151 as f64) + ((dy_4157 * (i_4159 as f64)) / (n_4158 as f64))) + 0.5), &c_4154, a_4155);
            i_4159 = i_4159 + 1;
        }
    }

    fn f_boat_935(&self, ice_6719: f64) {
        let mut g_6720: Ta<f64> = <Ta<f64>>::u();
        let mut r_6721: f64 = f64::NAN;
        let mut w_6722: f64 = f64::NAN;
        let mut a_6723: f64 = f64::NAN;
        let mut X_6724: f64 = f64::NAN;
        let mut Y_6725: f64 = f64::NAN;
        let mut c_6726: Arr<f64> = <Arr<f64>>::u();
        let mut h_6727: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6728: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6729: Arr<f64> = <Arr<f64>>::u();
        let mut i_6730: i64 = 0;
        let mut y_6731: f64 = f64::NAN;
        let mut X_2_9732: f64 = f64::NAN;
        g_6720 = self.g_G_6318.r().g_.get();
        r_6721 = (1.0 - ice_6719);
        w_6722 = g_6720.get(13);
        a_6723 = ((m::sin((self.g_TT_6314.get() * (1.2 + (w_6722 * 0.7)))) * r_6721) * (0.45 + (w_6722 * 0.7)));
        X_6724 = (78.0 + ((m::sin((self.g_TT_6314.get() * 0.4)) * 0.8) * r_6721));
        Y_6725 = ((39.0 - (g_6720.get(14) * 1.6)) + (((m::sin((self.g_TT_6314.get() * (0.9 + w_6722))) * r_6721) * w_6722) * 0.7));
        c_6726 = self.f_O_911([252.0, 200.0, 88.0], 0.0);
        h_6727 = self.f_O_911([255.0, 248.0, 232.0], 0.0);
        dk_6728 = self.f_O_911([140.0, 84.0, 112.0], 0.0);
        sn_6729 = self.f_O_911([255.0, 255.0, 255.0], 0.0);
        X_2_9732 = self.f_rn_900(X_6724);;
        if (ice_6719 < 0.5) {
            self.f_hl_618_0((X_2_9732 - 1.0), (self.f_rn_900(Y_6725) + 4.0), 12.0, &self.f_mix_4(&self.g_G_6318.r().wt_.get(), &Arr::of(vec![32.0, 48.0, 88.0]), 0.3), 0.5);
        }
        i_6730 = 0;;
        'l1: while (i_6730 < 10) {
            y_6731 = (self.f_rn_900((Y_6725 + ((((i_6730 as f64) - 4.5) / 4.5) * a_6723))) - ((if ((i_6730 < 2) || (i_6730 > 8)) { 1 } else { 0 }) as f64));;
            self.f_px_616_1((X_2_9732 + (i_6730 as f64)), y_6731, &h_6727, f64::NAN);
            self.f_px_616_1((X_2_9732 + (i_6730 as f64)), (y_6731 + 1.0), &c_6726, f64::NAN);
            if ((i_6730 > 0) && (i_6730 < 9)) {
                self.f_px_616_1((X_2_9732 + (i_6730 as f64)), (y_6731 + 2.0), &c_6726, f64::NAN);
            }
            if ((i_6730 > 1) && (i_6730 < 8)) {
                self.f_px_616_1((X_2_9732 + (i_6730 as f64)), (y_6731 + 3.0), &dk_6728, f64::NAN);
            }
            if (((g_6720.get(6) > 0.5) && (i_6730 > 0)) && (i_6730 < 9)) {
                self.f_vl_619_0((X_2_9732 + (i_6730 as f64)), (y_6731 - ((if (g_6720.get(6) > 0.6) { 1 } else { 0 }) as f64)), ((if (g_6720.get(6) > 0.6) { 2 } else { 1 }) as f64), &sn_6729, f64::NAN);
            } else {
                if (((g_6720.get(14) > 0.7) && (i_6730 > 1)) && (i_6730 < 8)) {
                    self.f_px_616_1((X_2_9732 + (i_6730 as f64)), y_6731, &self.f_mix_4(&self.g_G_6318.r().s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.2), f64::NAN);
                }
            }
            i_6730 = i_6730 + 1;
        }
        self.f_rect_617(89.0, 35.0, 2.0, 8.0, &dk_6728, f64::NAN);
        self.f_hl_618_0(89.0, 34.0, 2.0, &(if (g_6720.get(6) > 0.3) { sn_6729.clone() } else { h_6727.clone() }), f64::NAN);
        if (ice_6719 < 0.6) {
            self.f_line_624_2(89, 37, (X_2_9732 + 9.0), (Y_6725 - 1.0), &dk_6728, f64::NAN);
        }
    }

    fn f_lake_930(&self) {
        let mut g_6653: Ta<f64> = <Ta<f64>>::u();
        let mut f_6654: Ta<u8> = <Ta<u8>>::u();
        let mut x_6655: i64 = 0;
        let mut y_6656: i64 = 0;
        let mut j_6657: i64 = 0;
        let mut i_6658: i64 = 0;
        let mut e_6659: f64 = f64::NAN;
        let mut sy_6660: f64 = f64::NAN;
        let mut sx_6661: f64 = f64::NAN;
        let mut q_6662: f64 = f64::NAN;
        let mut ice_6663: f64 = f64::NAN;
        let mut w_6664: f64 = f64::NAN;
        let mut t_6665: f64 = f64::NAN;
        let mut amp_6666: f64 = f64::NAN;
        let mut wt_6667: Arr<f64> = <Arr<f64>>::u();
        let mut k_6668: f64 = f64::NAN;
        let mut ty_6669: f64 = f64::NAN;
        let mut ic_6670: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6671: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6672: Arr<f64> = <Arr<f64>>::u();
        let mut wd_6673: f64 = f64::NAN;
        let mut r_6674: f64 = f64::NAN;
        let mut c1_6675: f64 = f64::NAN;
        let mut c2_6676: f64 = f64::NAN;
        let mut c3_6677: f64 = f64::NAN;
        let mut v_6678: f64 = f64::NAN;
        let mut sh_6679: f64 = f64::NAN;
        let mut sp_6680: Arr<f64> = <Arr<f64>>::u();
        let mut fr_6681: i64 = 0;
        let mut y_2_9696: i64 = 0;
        let mut y_3_9697: i64 = 0;
        let mut j_3_9699: i64 = 0;
        let mut q_2_9702: f64 = f64::NAN;
        let mut q_3_9703: f64 = f64::NAN;
        let mut q_5_9705: f64 = f64::NAN;
        let mut q_6_9706: f64 = f64::NAN;
        let mut e_3_9709: f64 = f64::NAN;
        let mut e_4_9710: f64 = f64::NAN;
        let mut r_2_9716: f64 = f64::NAN;
        let mut r_3_9717: Arr<f64> = <Arr<f64>>::u();
        let mut r_5_9719: f64 = f64::NAN;
        g_6653 = self.g_G_6318.r().g_.get();
        f_6654 = self.g_fb_5.clone();
        ice_6663 = g_6653.get(7);
        w_6664 = m::min(1.2, g_6653.get(13));
        t_6665 = self.g_ST_6317.r().wv_.get();
        amp_6666 = ((0.12 + (w_6664 * 2.0)) + (g_6653.get(1) * 0.7));
        wt_6667 = self.g_G_6318.r().wt_.get();
        k_6668 = (((0.3 + (w_6664 * 0.28)) + (g_6653.get(1) * 0.12)) + (g_6653.get(9) * 0.3));
        ty_6669 = self.f_sm_904_0(ice_6663, 0.62, 0.95);
        ic_6670 = self.f_mix_4(&self.f_O_911([168.0, 192.0, 216.0], 0.05), &self.f_O_911([180.0, 216.0, 248.0], 0.05), ty_6669);
        dk_6671 = self.f_mix_4(&self.f_O_911([136.0, 164.0, 200.0], 0.05), &self.f_O_911([120.0, 172.0, 224.0], 0.05), ty_6669);
        sn_6672 = self.f_mix_4(&self.f_O_911([204.0, 216.0, 228.0], 0.05), &self.f_O_911([255.0, 255.0, 255.0], 0.05), ty_6669);
        wd_6673 = (1.0 - ((0.3 * (1.0 - ty_6669)) * (1.0 - (self.g_G_6318.r().ni_.get() * 0.5))));
        sh_6679 = (self.g_ST_6317.r().dr_.get() * 2.2);
        sp_6680 = self.f_mix_4(&self.g_G_6318.r().s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.45);
        fr_6681 = 0;
        y_6656 = 31;;
        'l1: while (y_6656 < 46) {
            j_6657 = (y_6656 - 31);;
            sy_6660 = m::max(5.0, self.f_rn_900((30.0 - ((j_6657 as f64) * 1.9))));;
            x_6655 = 62;;
            'l2: while (x_6655 < 122) {
                q_6662 = (m::sin(((((x_6655 as f64) * 0.42) + ((y_6656 as f64) * 2.3)) + (t_6665 * 1.6))) + (0.6 * m::sin(((((x_6655 as f64) * 0.19) - ((y_6656 as f64) * 3.1)) - t_6665))));;
                sx_6661 = self.f_clamp_2_1(self.f_rn_900(((x_6655 as f64) + ((q_6662 * amp_6666) * (0.4 + ((j_6657 as f64) * 0.12))))), 62.0, ((122 - 1) as f64));;
                e_6659 = (((sy_6660 * 128.0) + sx_6661) * 3.0);;
                i_6658 = (((y_6656 * 128) + x_6655) * 3);;
                v_6678 = (k_6668 + ((j_6657 as f64) * 0.012));;
                c1_6675 = (((f_6654.getif(e_6659) as f64) + ((wt_6667.get(0) - (f_6654.getif(e_6659) as f64)) * v_6678)) * wd_6673);;
                c2_6676 = (((f_6654.getif((e_6659 + 1.0)) as f64) + ((wt_6667.get(1) - (f_6654.getif((e_6659 + 1.0)) as f64)) * v_6678)) * wd_6673);;
                c3_6677 = (((f_6654.getif((e_6659 + 2.0)) as f64) + ((wt_6667.get(2) - (f_6654.getif((e_6659 + 2.0)) as f64)) * v_6678)) * wd_6673);;
                if (j_6657 == 0) {
                    c1_6675 = (c1_6675 * 0.86);;
                    c2_6676 = (c2_6676 * 0.88);;
                    c3_6677 = (c3_6677 * 0.92);;
                }
                if ((q_6662 > (1.25 - (w_6664 * 0.3))) && !(g_6653.get(9) > 0.6)) {
                    c1_6675 = (c1_6675 + ((sp_6680.get(0) - c1_6675) * 0.28));;
                    c2_6676 = (c2_6676 + ((sp_6680.get(1) - c2_6676) * 0.28));;
                    c3_6677 = (c3_6677 + ((sp_6680.get(2) - c3_6677) * 0.28));;
                }
                if (ice_6663 > 0.01) {
                    r_6674 = self.g_SNP_6324.r().get((((j_6657 * 60) + x_6655) - 62));;
                    if (r_6674 < (ice_6663 * 1.05)) {
                        r_2_9716 = self.g_TON_6331.r().get((((j_6657 * 60) + x_6655) - 62));;
                        r_3_9717 = (if (r_2_9716 > 0.6) { sn_6672.clone() } else { (if (r_2_9716 > 0.33) { ic_6670.clone() } else { dk_6671.clone() }) });;
                        q_2_9702 = (if (r_3_9717.clone().same(&sn_6672.clone())) { 0.92 } else { (if (r_3_9717.clone().same(&ic_6670.clone())) { 0.75 } else { 0.6 }) });;
                        c1_6675 = (c1_6675 + ((r_3_9717.get(0) - c1_6675) * q_2_9702));;
                        c2_6676 = (c2_6676 + ((r_3_9717.get(1) - c2_6676) * q_2_9702));;
                        c3_6677 = (c3_6677 + ((r_3_9717.get(2) - c3_6677) * q_2_9702));;
                    } else {
                        if (r_6674 < ((ice_6663 * 1.05) + 0.05)) {
                            c1_6675 = (c1_6675 * 0.85);;
                            c2_6676 = (c2_6676 * 0.88);;
                            c3_6677 = (c3_6677 * 0.92);;
                        }
                    }
                }
                if (self.g_G_6318.r().pw_.get() > 0.02) {
                    q_3_9703 = (1.0 - ((self.g_G_6318.r().pw_.get() * 0.36) * self.f_sm_904_0(m::sin((((((x_6655 - 30) as f64) + ((y_6656 as f64) * 1.5)) - sh_6679) * 0.1)), (-0.1), 0.3)));;
                    c1_6675 = (c1_6675 * q_3_9703);;
                    c2_6676 = (c2_6676 * ((q_3_9703 * 0.8) + 0.2));;
                    c3_6677 = (c3_6677 * ((q_3_9703 * 0.35) + 0.65));;
                }
                f_6654.set(i_6658, c1_6675);;
                f_6654.set((i_6658 + 1), c2_6676);;
                f_6654.set((i_6658 + 2), c3_6677);;
                x_6655 = x_6655 + 1;
            }
            y_6656 = y_6656 + 1;
        }
        q_5_9705 = ((self.f_clamp_2_0(((g_6653.get(0) * 1.6) - 0.3), 0, 1) * m::max(self.g_G_6318.r().du_.get(), ((self.g_G_6318.r().ni_.get() * 0.75) * self.g_G_6318.r().moon_.get()))) * (1.0 - self.g_G_6318.r().tw_.get()));;
        if (q_5_9705 > 0.03) {
            y_2_9696 = 31;;
            'l3: while (y_2_9696 < 43) {
                j_3_9699 = 0;;
                'l4: while (j_3_9699 < 2) {
                    e_3_9709 = m::sin((((t_6665 * 1.4) + ((y_2_9696 as f64) * 2.3)) + ((j_3_9699 as f64) * 2.6)));;
                    r_5_9719 = (2.0 + (((y_2_9696 - 31) as f64) * 0.3));;
                    if ((e_3_9709 > (-0.45)) || (ice_6663 > 0.5)) {
                        self.f_gp_905_2((((99.0 - (r_5_9719 / 2.0)) + ((e_3_9709 * (1.0 - (ice_6663 * 0.7))) * 2.0)) + (((j_3_9699 as f64) - 0.5) * 3.0)), y_2_9696, self.f_rn_900(r_5_9719), 1.0, &self.f_mix_4(&self.g_G_6318.r().bm_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.3), (q_5_9705 * (0.75 - (0.4 * ice_6663))));
                    }
                    j_3_9699 = j_3_9699 + 1;
                }
                y_2_9696 = y_2_9696 + 1;
            }
        }
        if (((self.g_G_6318.r().du_.get() + self.g_G_6318.r().ni_.get()) > 0.1) && (ice_6663 < 0.7)) {
            y_3_9697 = 32;;
            'l5: while (y_3_9697 < 38) {
                e_4_9710 = m::sin(((t_6665 * 1.2) + ((y_3_9697 as f64) * 1.9)));;
                self.f_gp_905_2((82.0 + (e_4_9710 * 0.8)), y_3_9697, 2.0, 1.0, &Arr::of(vec![255.0, 216.0, 128.0]), (((self.g_G_6318.r().du_.get() + self.g_G_6318.r().ni_.get()) * 0.5) * (1.0 - (((y_3_9697 - 32) as f64) / 7.0))));
                self.f_gp_905_2((85.0 + (e_4_9710 * 0.8)), y_3_9697, 1.0, 1.0, &Arr::of(vec![255.0, 216.0, 128.0]), (((self.g_G_6318.r().du_.get() + self.g_G_6318.r().ni_.get()) * 0.45) * (1.0 - (((y_3_9697 - 32) as f64) / 7.0))));
                y_3_9697 = y_3_9697 + 1;
            }
        }
        if (ice_6663 > 0.3) {
            self.f_cracks_934(ice_6663);
        }
        q_6_9706 = (self.f_clamp_2_0(((g_6653.get(1) * 1.3) + (g_6653.get(5) * 0.5)), 0, 1) * (1.0 - ice_6663));;
        if (q_6_9706 > 0.05) {
            self.f_rings_931(q_6_9706, &sp_6680);
        }
        if ((w_6664 > 0.35) && (ice_6663 < 0.7)) {
            self.f_caps_932((w_6664 * (1.0 - (ice_6663 * 0.6))));
        }
        if (ice_6663 > 0.6) {
            self.f_smokeIce_948(ice_6663);
        }
        self.f_ducks_936();
        self.f_boat_935(ice_6663);
    }

    fn f_bankY_937_0(&self, x_6741: f64) -> f64 {
        return (((43.2 + (0.7 * m::sin((x_6741 * 0.17)))) - (self.f_sm_904_2(x_6741, 107, 121) * 3.4)) - (self.f_sm_904_2(x_6741, 74, 63) * 1.4));
    }

    fn f_sm_904_3(&self, v_6441: i64, a_6442: i64, b_6443: i64) -> f64 {
        let mut v_2_9608: f64 = f64::NAN;
        v_2_9608 = self.f_clamp_2_0((((v_6441 - a_6442) as f64) / ((b_6443 - a_6442) as f64)), 0, 1);;
        return ((v_2_9608 * v_2_9608) * (3.0 - (2.0 * v_2_9608)));
    }

    fn f_bankY_937_1(&self, x_6741: i64) -> f64 {
        return (((43.2 + (0.7 * m::sin(((x_6741 as f64) * 0.17)))) - (self.f_sm_904_3(x_6741, 107, 121) * 3.4)) - (self.f_sm_904_3(x_6741, 74, 63) * 1.4));
    }

    fn f_line_624_3(&self, x0_4150: i64, y0_4151: f64, x1_4152: f64, y1_4153: f64, c_4154: &Arr<f64>, a_4155: f64) {
        let mut c_4154 = c_4154.clone();
        let mut dx_4156: f64 = f64::NAN;
        let mut dy_4157: f64 = f64::NAN;
        let mut n_4158: i64 = 0;
        let mut i_4159: i64 = 0;
        dx_4156 = (x1_4152 - (x0_4150 as f64));
        dy_4157 = (y1_4153 - y0_4151);
        n_4158 = 1.max(i64f(m::round(m::max(m::abs(dx_4156), m::abs(dy_4157)))));
        i_4159 = 0;;
        'l1: while (i_4159 <= n_4158) {
            self.f_px_616_1((((x0_4150 as f64) + ((dx_4156 * (i_4159 as f64)) / (n_4158 as f64))) + 0.5), ((y0_4151 + ((dy_4157 * (i_4159 as f64)) / (n_4158 as f64))) + 0.5), &c_4154, a_4155);
            i_4159 = i_4159 + 1;
        }
    }

    fn f_bank_938(&self) {
        let mut g_6742: Ta<f64> = <Ta<f64>>::u();
        let mut x_6743: i64 = 0;
        let mut y_6744: f64 = f64::NAN;
        let mut b_6745: f64 = f64::NAN;
        let mut c_6746: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6747: Arr<f64> = <Arr<f64>>::u();
        let mut w_6748: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6749: Arr<f64> = <Arr<f64>>::u();
        let mut k_6750: f64 = f64::NAN;
        let mut s_6751: f64 = f64::NAN;
        let mut q_6752: f64 = f64::NAN;
        let mut i_6753: i64 = 0;
        let mut sw_6754: f64 = f64::NAN;
        let mut x_2_9740: i64 = 0;
        let mut y_3_9743: f64 = f64::NAN;
        let mut q_3_9745: f64 = f64::NAN;
        g_6742 = self.g_G_6318.r().g_.get();
        c_6746 = self.f_O_911([184.0, 176.0, 148.0], 0.0);
        c2_6747 = self.f_O_911([140.0, 156.0, 140.0], 0.0);
        w_6748 = self.f_O_911([255.0, 255.0, 255.0], 0.0);
        w2_6749 = self.f_O_911([196.0, 216.0, 244.0], 0.0);
        k_6750 = g_6742.get(6);
        s_6751 = g_6742.get(15);
        x_6743 = 62;;
        'l1: while (x_6743 < 122) {
            b_6745 = self.f_rn_900((self.f_bankY_937_0((x_6743 as f64)) + (g_6742.get(14) * 1.6)));;
            y_6744 = b_6745;;
            'l2: while (y_6744 < 46.0) {
                q_6752 = ((self.f_vn_903_0(((x_6743 as f64) / 4.0), ((y_6744 / 1.4) + 370.0)) * 0.8) + (self.f_hs_901_0((((x_6743 as f64) * 1.7) + (y_6744 * 5.3))) * 0.2));;
                self.f_px_616_1((x_6743 as f64), y_6744, &(if ((k_6750 * 1.25) > (q_6752 + 0.05)) { (if (y_6744 > (b_6745 + 1.0)) { w2_6749.clone() } else { w_6748.clone() }) } else { (if ((s_6751 * 0.6) > q_6752) { w2_6749.clone() } else { (if (y_6744 == b_6745) { c_6746.clone() } else { c2_6747.clone() }) }) }), f64::NAN);
                y_6744 = y_6744 + 1.0;
            }
            x_6743 = x_6743 + 1;
        }
        if (g_6742.get(7) < 0.8) {
            i_6753 = 0;;
            'l3: while (i_6753 < 9) {
                x_2_9740 = (if (i_6753 < 5) { (101 + (i_6753 * 2)) } else { (73 + ((i_6753 - 5) * 2)) });;
                y_3_9743 = (self.f_bankY_937_1(x_2_9740) + 1.0);;
                sw_6754 = ((m::sin(((self.g_TT_6314.get() * (1.3 + g_6742.get(13))) + ((i_6753 as f64) * 0.8))) * (0.4 + g_6742.get(13))) + (g_6742.get(13) * 1.4));;
                q_3_9745 = ((3.5 + (self.f_hs_901_1((i_6753 * 3)) * 3.5)) * (1.0 - g_6742.get(7)));;
                self.f_line_624_3(x_2_9740, y_3_9743, ((x_2_9740 as f64) + sw_6754), (y_3_9743 - q_3_9745), &self.f_O_911((if ((i_6753 % 2) != 0) { [220.0, 196.0, 140.0] } else { [180.0, 156.0, 120.0] }), 0.0), f64::NAN);
                i_6753 = i_6753 + 1;
            }
        }
    }

    fn f_q0_941_0(&self, x_6785: f64, y_6786: f64, w_6787: f64, c_6788: &Arr<f64>) {
        if (w_6787 > 0.0) {
            self.f_rect_617(x_6785, y_6786, w_6787, 1.0, &c_6788, f64::NAN);
        }
    }

    fn f_fir_940(&self, cx_6759: f64, by_6760: i64, h_6761: i64, d_6762: f64, ph_6763: i64) {
        let mut q_6764: i64 = 0;
        let mut g_6765: Ta<f64> = <Ta<f64>>::u();
        let mut w_6766: f64 = f64::NAN;
        let mut j_6767: i64 = 0;
        let mut T_6768: [f64; 3] = <[f64; 3]>::u();
        let mut l_6769: f64 = f64::NAN;
        let mut r_6770: f64 = f64::NAN;
        let mut x_6771: f64 = f64::NAN;
        let mut y_6772: i64 = 0;
        let mut off_6773: f64 = f64::NAN;
        let mut c_6774: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6775: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6776: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6777: Arr<f64> = <Arr<f64>>::u();
        let mut s2_6778: Arr<f64> = <Arr<f64>>::u();
        let mut cv_6779: f64 = f64::NAN;
        let mut s_6780: f64 = f64::NAN;
        let mut b_6781: f64 = f64::NAN;
        let mut u_6782: f64 = f64::NAN;
        let mut th_6783: f64 = f64::NAN;
        let mut wet_6784: f64 = f64::NAN;
        let mut q_2_9750: f64 = f64::NAN;
        q_6764 = 0;
        g_6765 = self.g_G_6318.r().g_.get();
        w_6766 = g_6765.get(13);
        c_6774 = self.f_O_911([76.0, 144.0, 128.0], d_6762);
        c2_6775 = self.f_O_911([60.0, 120.0, 120.0], d_6762);
        hi_6776 = self.f_O_911([128.0, 192.0, 144.0], d_6762);
        sn_6777 = self.f_O_911([255.0, 255.0, 255.0], d_6762);
        s2_6778 = self.f_O_911([192.0, 212.0, 244.0], d_6762);
        cv_6779 = (g_6765.get(6) * (1.0 - (0.45 * self.g_G_6318.r().slip_.get())));
        s_6780 = ((h_6761 as f64) / 42.0);
        b_6781 = ((((m::sin(((self.g_TT_6314.get() * (0.9 + (w_6766 * 0.9))) + (ph_6763 as f64))) * (0.25 + (w_6766 * 0.9))) + ((w_6766 * 2.2) * (0.5 + self.g_G_6318.r().gu_.get()))) * (h_6761 as f64)) / 34.0);
        th_6783 = (self.f_clamp_2_0((cv_6779 * 5.0), 0, 1) * (1.0 - self.f_sm_904_0(cv_6779, 0.5, 0.65)));
        wet_6784 = self.f_clamp_2_0(((g_6765.get(1) + g_6765.get(15)) + (th_6783 * 0.8)), 0, 1);
        j_6767 = 0;;
        'l1: while (j_6767 < h_6761) {
            'c1: {
                T_6768 = self.g_TIER_6366.r().get(41.min(i64f(m::floor(((j_6767 as f64) / s_6780)))));;
                y_6772 = ((by_6760 - h_6761) + j_6767);;
                if ((y_6772 < 5) || (y_6772 >= 46)) {
                    break 'c1;
                }
                u_6782 = (1.0 - ((j_6767 as f64) / (h_6761 as f64)));;
                off_6773 = ((b_6781 * u_6782) * u_6782);;
                l_6769 = (T_6768[0] * s_6780);;
                r_6770 = (T_6768[1] * s_6780);;
                if (w_6766 > 0.3) {
                    r_6770 = (r_6770 + ((m::sin(((self.g_TT_6314.get() * 2.9) + ((j_6767 as f64) * 0.62))) * w_6766) * 0.4));;
                }
                x_6771 = self.f_rn_900(((cx_6759 + off_6773) - l_6769));;
                self.f_q0_941_0((x_6771 - 2.0), (y_6772 as f64), self.f_rn_900(((l_6769 + r_6770) + 3.0)), &c2_6775);
                self.f_q0_941_0(self.f_rn_900(((cx_6759 + off_6773) - (l_6769 * 0.3))), (y_6772 as f64), self.f_rn_900((((l_6769 * 0.3) + r_6770) + 1.0)), &c_6774);
                if (T_6768[2] > 1.0) {
                    self.f_q0_941_0(self.f_rn_900(((cx_6759 + off_6773) + (r_6770 * 0.5))), (y_6772 as f64), m::max(1.0, self.f_rn_900((r_6770 * 0.3))), &hi_6776);
                }
                if ((cv_6779 > 0.05) && (T_6768[2] < ((0.6 + (cv_6779 * 2.4)) - (if (th_6783 > 0.1) { (self.f_hs_901_0((((i64f(m::floor((((j_6767 as f64) / s_6780) / 5.0))) as f64) * 3.7) + (ph_6763 as f64))) * 1.6) } else { 0.0 })))) {
                    q_2_9750 = (if (th_6783 > 0.1) { self.f_hs_901_0(((((i64f(m::floor((((j_6767 as f64) / s_6780) / 5.0))) as f64) * 5.1) + (ph_6763 as f64)) + 2.0)) } else { 0.0 });;
                    self.f_q0_941_0(self.f_rn_900((((x_6771 + 1.0) + (((q_2_9750 * th_6783) * (l_6769 + r_6770)) * 0.45)) + ((th_6783 * (1.0 - T_6768[2])) * 1.4))), (y_6772 as f64), self.f_rn_900((((l_6769 + r_6770) * self.f_clamp_2_0((cv_6779 * 1.1), 0, 1)) - (th_6783 * (2.0 - (T_6768[2] * 1.6))))), &(if (T_6768[2] > 1.0) { s2_6778.clone() } else { sn_6777.clone() }));
                } else {
                    if (((wet_6784 > 0.3) && (T_6768[2] == 4.0)) && ((((self.g_TT_6314.get() * 1.3) + ((j_6767 as f64) * 0.37)) % 1.0) < 0.45)) {
                        self.f_gp_905_1((x_6771 + self.f_rn_900((l_6769 + r_6770))), (((y_6772 + 1) as f64) + ((((self.g_TT_6314.get() * 1.3) + ((j_6767 as f64) * 0.37)) % 1.0) * 7.0)), 1.0, 2.0, &Arr::of(vec![255.0, 255.0, 255.0]), (0.6 * wet_6784));
                    }
                }
            }
            j_6767 = j_6767 + 1;
        }
    }

    fn f_fogs_943(&self) {
        let mut a_6799: f64 = f64::NAN;
        let mut x_6800: i64 = 0;
        let mut y_6801: i64 = 0;
        let mut q_6802: f64 = f64::NAN;
        let mut i_6803: i64 = 0;
        let mut f_6804: Ta<u8> = <Ta<u8>>::u();
        let mut c_6805: Arr<f64> = <Arr<f64>>::u();
        let mut u_6806: f64 = f64::NAN;
        let mut q_2_9764: f64 = f64::NAN;
        a_6799 = self.g_G_6318.r().g_.r().get(9);
        f_6804 = self.g_fb_5.clone();
        c_6805 = self.f_mix_4(&self.g_G_6318.r().s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.3 * (1.0 - self.g_G_6318.r().ni_.get())));
        if (a_6799 < 0.03) {
            return;
        }
        y_6801 = 9;;
        'l1: while (y_6801 < 46) {
            u_6806 = (self.f_sm_904_3(y_6801, 8, 24) * (1.0 - (0.35 * self.f_sm_904_3(y_6801, 37, 46))));;
            x_6800 = 62;;
            'l2: while (x_6800 < 122) {
                q_6802 = ((a_6799 * u_6806) * self.f_clamp_2_2((0.32 + ((((self.f_vn_903_0((((x_6800 as f64) + (self.g_TT_6314.get() * 2.1)) / 17.0), (((y_6801 as f64) / 5.5) + 240.0)) * 0.65) + (self.f_vn_903_0((((x_6800 as f64) - (self.g_TT_6314.get() * 1.3)) / 8.0), (((y_6801 as f64) / 3.0) + 250.0)) * 0.35)) - 0.44) * 2.6)), 0, 0.86));;
                q_2_9764 = ((i64f(m::round((q_6802 * 14.0))) as f64) / 14.0);;
                i_6803 = (((y_6801 * 128) + x_6800) * 3);;
                { let t0 = i_6803; let t1 = f_6804.geti(t0); let t2 = ((t1 as f64) + ((c_6805.get(0) - (f_6804.geti(i_6803) as f64)) * q_2_9764)); f_6804.set(t0, t2);  };
                { let t3 = (i_6803 + 1); let t4 = f_6804.geti(t3); let t5 = ((t4 as f64) + ((c_6805.get(1) - (f_6804.geti((i_6803 + 1)) as f64)) * q_2_9764)); f_6804.set(t3, t5);  };
                { let t6 = (i_6803 + 2); let t7 = f_6804.geti(t6); let t8 = ((t7 as f64) + ((c_6805.get(2) - (f_6804.geti((i_6803 + 2)) as f64)) * q_2_9764)); f_6804.set(t6, t8);  };
                x_6800 = x_6800 + 1;
            }
            y_6801 = y_6801 + 1;
        }
    }

    fn f_lb_906(&self, x0_6450: f64, y0_6451: f64, x1_6452: f64, y1_6453: f64, c_6454: &Arr<f64>, w_6455: f64, h_6456: f64) {
        let mut n_6457: i64 = 0;
        let mut z_6458: i64 = 0;
        n_6457 = 1.max(i64f(m::round(m::max(m::abs((x1_6452 - x0_6450)), m::abs((y1_6453 - y0_6451))))));
        z_6458 = 0;;
        'l1: while (z_6458 <= n_6457) {
            self.f_rect_617((i64f(m::round((x0_6450 + (((x1_6452 - x0_6450) * (z_6458 as f64)) / (n_6457 as f64))))) as f64), (i64f(m::round((y0_6451 + (((y1_6453 - y0_6451) * (z_6458 as f64)) / (n_6457 as f64))))) as f64), w_6455, { let t0 = h_6456; if tr(t0) { t0 } else { w_6455 } }, &c_6454, f64::NAN);
            z_6458 = z_6458 + 1;
        }
    }

    fn f_sprite_623(&self, rows_4139: &Arr<Sym>, pal_4140: &R<S26>, x_4141: f64, y_4142: f64, flip_4143: bool, a_4144: f64) {
        let mut j_4145: i64 = 0;
        let mut i_4146: i64 = 0;
        let mut w_4147: Sym = Sym(0);
        let mut n_4148: i64 = 0;
        let mut col_4149: Arr<f64> = <Arr<f64>>::u();
        j_4145 = 0;
        'l1: while (j_4145 < rows_4139.len()) {
            i_4146 = 0;
            w_4147 = rows_4139.get(j_4145);
            n_4148 = self.st.len(w_4147);
            'l2: while (i_4146 < n_4148) {
                col_4149 = pal_4140.dg(self.st.char_at(w_4147, ((if flip_4143 { ((n_4148 - 1) - i_4146) } else { i_4146 }) as f64)));
                if col_4149.clone().some() {
                    self.f_px_616_1((x_4141 + (i_4146 as f64)), (y_4142 + (j_4145 as f64)), &col_4149, a_4144);
                }
                i_4146 = i_4146 + 1;
            }
            j_4145 = j_4145 + 1;
        }
    }

    fn f_visitor_942(&self) {
        let mut v_6789: R<S15> = <R<S15>>::u();
        let mut g_6790: Ta<f64> = <Ta<f64>>::u();
        let mut want_6791: Sym = Sym(0);
        let mut d_6792: f64 = f64::NAN;
        let mut x_6793: f64 = f64::NAN;
        let mut i_6794: i64 = 0;
        let mut B_6795: f64 = f64::NAN;
        let mut P_6796: R<S26> = <R<S26>>::u();
        let mut q_6797: i64 = 0;
        let mut sp_6798: f64 = f64::NAN;
        let mut q_2_9758: f64 = f64::NAN;
        let mut q_3_9759: f64 = f64::NAN;
        let mut P_2_9760: R<S26> = <R<S26>>::u();
        let mut i_2_9761: i64 = 0;
        v_6789 = self.g_ST_6317.r().vi_.get();
        g_6790 = self.g_G_6318.r().g_.get();
        want_6791 = (if (((self.g_G_6318.r().page_.get() == Sym(72)) || (self.g_G_6318.r().pg_.get() == Sym(144))) || (self.g_G_6318.r().pg_.get() == Sym(145))) { Sym(146) } else { (if (((((self.g_G_6318.r().pg_.get() == Sym(137)) || (self.g_G_6318.r().pg_.get() == Sym(147))) || (self.g_G_6318.r().pg_.get() == Sym(148))) || (self.g_G_6318.r().pg_.get() == Sym(149))) || (self.g_G_6318.r().pg_.get() == Sym(150))) { Sym(134) } else { Sym(1) }) });
        if (self.g_FIRST_6316.get() && (self.g_G_6318.r().page_.get() == Sym(72))) {
            v_6789.k_.set(Sym(146));;
            v_6789.x_.set(104.5);;
            v_6789.d_.set(-1.0);;
            v_6789.on_.set(1.0);;
        }
        {  let t0 = v_6789.w_.get(); let t1 = (t0 - self.g_DT_6315.get()); v_6789.w_.set(t1);  };
        if !tr(v_6789.on_.get()) {
            if (!want_6791.some() || (v_6789.w_.get() > 0.0)) {
                return;
            }
            v_6789.k_.set(want_6791);;
            {  let t2 = ((if tr(({  let t3 = v_6789.n_.get(); let n_ = t3 + 1.0; v_6789.n_.set(n_); t3 } % 2.0)) { 1 } else { (-1) }) as f64); v_6789.d_.set(t2); };
            v_6789.x_.set((if (v_6789.d_.get() > 0.0) { (62.0 - 12.5) } else { (122.0 + 12.5) }));;
            v_6789.on_.set(1.0);;
        }
        sp_6798 = (if (v_6789.k_.get() == Sym(146)) { 2.0 } else { 8.5 });;
        if (want_6791 != v_6789.k_.get()) {
            sp_6798 = (sp_6798 * 1.8);;
        }
        q_6797 = (if (((v_6789.k_.get() == Sym(146)) && (want_6791 == Sym(146))) && (m::sin((self.g_TT_6314.get() * 0.45)) > 0.55)) { 0 } else { 1 });;
        {  let t4 = v_6789.m_.get(); let t5 = (t4 + (((q_6797 as f64) - v_6789.m_.get()) * m::min(1.0, (self.g_DT_6315.get() * 3.0)))); v_6789.m_.set(t5);  };
        {  let t6 = v_6789.x_.get(); let t7 = (t6 + (((v_6789.d_.get() * sp_6798) * v_6789.m_.get()) * self.g_DT_6315.get())); v_6789.x_.set(t7);  };
        {  let t8 = v_6789.u_.get(); let t9 = (t8 + ((sp_6798 * v_6789.m_.get()) * self.g_DT_6315.get())); v_6789.u_.set(t9);  };
        if ((v_6789.x_.get() < ((62 - 14) as f64)) || (v_6789.x_.get() > ((122 + 14) as f64))) {
            v_6789.on_.set(0.0);;
            v_6789.w_.set(((if (self.g_G_6318.r().page_.get() == Sym(72)) { 6 } else { 17 }) as f64));;
            return;
        }
        d_6792 = v_6789.d_.get();;
        x_6793 = self.f_rn_900(v_6789.x_.get());;
        B_6795 = (44.0 - self.f_rn_900((self.f_sm_904_2(v_6789.x_.get(), 107, 121) * 3.0)));;
        if (v_6789.k_.get() == Sym(146)) {
            P_6796 = { let t10: Arr<f64> = self.f_O_911([140.0, 100.0, 116.0], 0.16); let t11: Arr<f64> = self.f_O_911([108.0, 76.0, 104.0], 0.16); let t12: Arr<f64> = self.f_O_911([200.0, 164.0, 136.0], 0.14); let t13: Arr<f64> = self.f_O_911([48.0, 40.0, 64.0], 0.1); R::new(S26 { d: [JC::new(t10), JC::new(t11), JC::new(t12), JC::new(t13), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u())], x: Default::default() }) };;
            i_6794 = 0;;
            'l1: while (i_6794 < 4) {
                q_2_9758 = ((m::sin(((v_6789.u_.get() * 0.62) + vg(&([0.0, 3.14, 3.5, 0.4]), i_6794))) * 1.7) * v_6789.m_.get());;
                self.f_lb_906((x_6793 + (d_6792 * vg(&([-6.0, -5.0, 1.0, 3.0]), i_6794))), (B_6795 - 8.0), ((x_6793 + (d_6792 * vg(&([-6.0, -5.0, 1.0, 3.0]), i_6794))) + q_2_9758), ((B_6795 - 1.0) - ((if ((q_2_9758 * d_6792) > 1.0) { 1 } else { 0 }) as f64)), &(if ((i_6794 % 2) != 0) { P_6796.d[0].get() } else { P_6796.d[1].get() }), 1.0, f64::NAN);
                i_6794 = i_6794 + 1;
            }
            self.f_sprite_623(&self.g_ELK_6371, &P_6796, (x_6793 - ((if (d_6792 > 0.0) { 9 } else { 8 }) as f64)), (B_6795 - 15.0), (d_6792 < 0.0), f64::NAN);
        } else {
            P_2_9760 = { let t14: Arr<f64> = self.f_O_911([255.0, 140.0, 72.0], 0.0); let t15: Arr<f64> = self.f_O_911([255.0, 248.0, 240.0], 0.0); let t16: Arr<f64> = self.f_O_911([48.0, 40.0, 64.0], 0.0); let t17: Arr<f64> = self.f_O_911([48.0, 40.0, 64.0], 0.0); R::new(S26 { d: [JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(<Arr<f64>>::u()), JC::new(t16), JC::new(t14), JC::new(t15), JC::new(t17)], x: Default::default() }) };;
            i_2_9761 = 0;;
            'l2: while (i_2_9761 < 4) {
                q_3_9759 = (m::sin(((v_6789.u_.get() * 0.8) + vg(&([0.0, 3.1, 3.5, 0.4]), i_2_9761))) * 1.6);;
                self.f_line_624_1((x_6793 + (d_6792 * vg(&([-3.0, -2.0, 3.0, 4.0]), i_2_9761))), (B_6795 - 3.0), ((x_6793 + (d_6792 * vg(&([-3.0, -2.0, 3.0, 4.0]), i_2_9761))) + q_3_9759), (B_6795 - ((if ((q_3_9759 * d_6792) > 1.0) { 1 } else { 0 }) as f64)), &self.f_O_911([140.0, 76.0, 80.0], 0.0), f64::NAN);
                i_2_9761 = i_2_9761 + 1;
            }
            self.f_sprite_623(&self.g_FOXS_6370, &P_2_9760, (x_6793 - 7.0), (B_6795 - 8.0), (d_6792 < 0.0), f64::NAN);
        }
    }

    fn f_spin_947(&self, a_6838: f64) {
        let mut i_6839: i64 = 0;
        let mut k_6840: i64 = 0;
        let mut z_6841: [f64; 3] = <[f64; 3]>::u();
        let mut x_6842: f64 = f64::NAN;
        let mut y_6843: f64 = f64::NAN;
        let mut q_6844: f64 = f64::NAN;
        let mut n_6845: f64 = f64::NAN;
        let mut c_6846: Arr<f64> = <Arr<f64>>::u();
        let mut t_6847: f64 = f64::NAN;
        let mut h_6848: f64 = f64::NAN;
        let mut i_2_9786: i64 = 0;
        let mut k_3_9790: i64 = 0;
        let mut q_3_9792: f64 = f64::NAN;
        let mut n_2_9793: i64 = 0;
        c_6846 = self.f_O_911([255.0, 255.0, 255.0], 0.05);
        t_6847 = (self.g_TT_6314.get() * 11.0);
        if (a_6838 < 0.03) {
            return;
        }
        i_6839 = 0;;
        'l1: while (i_6839 < 5) {
            z_6841 = self.g_PLU_6377.get(i_6839);;
            h_6848 = (if (i_6839 < 3) { 1.1 } else { (0.7 + self.g_G_6318.r().gu_.get()) });;
            k_6840 = 0;;
            'l2: while (((k_6840 as f64) < z_6841[2]) && ((z_6841[0] + (k_6840 as f64)) < 122.0)) {
                q_6844 = ((k_6840 as f64) / z_6841[2]);;
                n_6845 = self.f_vn_903_1((((k_6840 as f64) - t_6847) / 4.5), (380 + (i_6839 * 7)));;
                y_6843 = (((z_6841[1] - 1.0) - (q_6844 * (if (i_6839 < 3) { 2.4 } else { 1.0 }))) + (((n_6845 - 0.5) * 3.0) * q_6844));;
                x_6842 = (1.6 + ((3.6 * m::sin((q_6844 * 2.6))) * (0.5 + n_6845)));;
                n_2_9793 = 0;;
                'l3: while ((n_2_9793 as f64) < x_6842) {
                    self.f_px_616_1((z_6841[0] + (k_6840 as f64)), (self.f_rn_900(y_6843) + (n_2_9793 as f64)), &c_6846, (((a_6838 * h_6848) * (1.0 - q_6844)) * (if (n_2_9793 != 0) { 0.6 } else { 0.85 })));
                    n_2_9793 = n_2_9793 + 1;
                }
                k_6840 = k_6840 + 1;
            }
            i_6839 = i_6839 + 1;
        }
        i_2_9786 = 0;;
        'l4: while (i_2_9786 < 16) {
            q_3_9792 = ((self.g_TT_6314.get() * (0.42 + (self.f_hs_901_1(i_2_9786) * 0.2))) + self.f_hs_901_0(((i_2_9786 as f64) * 3.9)));;
            k_3_9790 = i64f(m::floor(q_3_9792));;
            q_3_9792 = (q_3_9792 - (k_3_9790 as f64));;
            self.f_gp_905_1((((62 - 4) as f64) + (q_3_9792 * 70.0)), ((8.0 + (self.f_hs_901_0((((i_2_9786 as f64) * 2.3) + (k_3_9790 as f64))) * 33.0)) + (m::sin(((q_3_9792 * 9.0) + (i_2_9786 as f64))) * 2.0)), ((if ((i_2_9786 % 3) != 0) { 2 } else { 3 }) as f64), 1.0, &Arr::of(vec![255.0, 255.0, 255.0]), (a_6838 * 0.85));
            i_2_9786 = i_2_9786 + 1;
        }
    }

    fn f_blown_949(&self, w_6858: f64) {
        let mut i_6859: i64 = 0;
        let mut u_6860: f64 = f64::NAN;
        let mut k_6861: i64 = 0;
        let mut x_6862: f64 = f64::NAN;
        let mut y_6863: f64 = f64::NAN;
        let mut a_6864: f64 = f64::NAN;
        let mut c_6865: Arr<f64> = <Arr<f64>>::u();
        a_6864 = self.f_clamp_2_0(((w_6858 * 2.0) - 0.9), 0, 1);
        i_6859 = 0;;
        'l1: while (i_6859 < 7) {
            'c1: {
                if (self.f_hs_901_0(((i_6859 as f64) * 7.1)) > (a_6864 * 0.95)) {
                    break 'c1;
                }
                u_6860 = ((self.g_TT_6314.get() * (0.32 + (self.f_hs_901_1(i_6859) * 0.12))) + self.f_hs_901_0(((i_6859 as f64) * 3.9)));;
                k_6861 = i64f(m::floor(u_6860));;
                u_6860 = (u_6860 - (k_6861 as f64));;
                x_6862 = (((62 - 6) as f64) + (u_6860 * 76.0));;
                y_6863 = ((10.0 + (self.f_hs_901_0((((i_6859 as f64) * 2.3) + (k_6861 as f64))) * 26.0)) + (m::sin(((u_6860 * 13.0) + (i_6859 as f64))) * 4.0));;
                c_6865 = self.f_O_911((if ((i_6859 % 2) != 0) { [124.0, 180.0, 148.0] } else { [200.0, 160.0, 124.0] }), 0.0);;
                if (m::sin(((self.g_TT_6314.get() * 7.0) + ((i_6859 * 2) as f64))) > 0.0) {
                    self.f_gp_905_1(x_6862, y_6863, 2.0, 1.0, &c_6865, f64::NAN);
                    self.f_gp_905_1((x_6862 + 1.0), (y_6863 + 1.0), 1.0, 1.0, &c_6865, f64::NAN);
                } else {
                    self.f_gp_905_1(x_6862, y_6863, 1.0, 2.0, &c_6865, f64::NAN);
                }
            }
            i_6859 = i_6859 + 1;
        }
    }

    fn f_falling_946(&self) {
        let mut g_6828: Ta<f64> = <Ta<f64>>::u();
        let mut i_6829: i64 = 0;
        let mut x_6830: f64 = f64::NAN;
        let mut y_6831: f64 = f64::NAN;
        let mut u_6832: f64 = f64::NAN;
        let mut k_6833: i64 = 0;
        let mut w_6834: f64 = f64::NAN;
        let mut n_6835: f64 = f64::NAN;
        let mut v_6836: f64 = f64::NAN;
        let mut L_6837: i64 = 0;
        g_6828 = self.g_G_6318.r().g_.get();
        w_6834 = g_6828.get(13);
        n_6835 = m::max(g_6828.get(4), g_6828.get(5));;
        if (n_6835 > 0.03) {
            i_6829 = 0;;
            'l1: while (i_6829 < 54) {
                'c1: {
                    if (self.f_hs_901_0(((i_6829 as f64) * 2.9)) > n_6835) {
                        break 'c1;
                    }
                    k_6833 = (i_6829 % 3);;
                    v_6836 = (if (g_6828.get(4) >= g_6828.get(5)) { (0.085 + ((k_6833 as f64) * 0.045)) } else { (0.24 + ((k_6833 as f64) * 0.1)) });;
                    u_6832 = ((self.g_ST_6317.r().sf_.get() * v_6836) + self.f_hs_901_0(((i_6829 as f64) * 5.1)));;
                    L_6837 = i64f(m::floor(u_6832));;
                    u_6832 = (u_6832 - (L_6837 as f64));;
                    y_6831 = (((5 - 2) as f64) + (u_6832 * 43.0));;
                    x_6830 = ((((62.0 + (self.f_hs_901_0((((i_6829 as f64) * 3.7) + ((L_6837 as f64) * 1.9))) * 60.0)) + (m::sin(((self.g_TT_6314.get() * 0.9) + (i_6829 as f64))) * (if (g_6828.get(4) > 0.4) { 1.6 } else { 0.4 }))) + ((w_6834 * y_6831) * 0.3)) - 3.0);;
                    self.f_gp_905_1(x_6830, y_6831, ((if (k_6833 != 0) { 2 } else { 1 }) as f64), ((if ((k_6833 == 2) && (g_6828.get(5) > 0.5)) { 3 } else { (if (k_6833 != 0) { 2 } else { 1 }) }) as f64), &(if (k_6833 == 0) { self.f_O_911([224.0, 236.0, 255.0], 0.3) } else { Arr::of(vec![255.0, 255.0, 255.0]) }), (if (k_6833 != 0) { 1.0 } else { 0.8 }));
                }
                i_6829 = i_6829 + 1;
            }
        }
        if (w_6834 > 0.4) {
            self.f_spin_947((self.f_sm_904_0(w_6834, 0.4, 0.8) * self.f_sm_904_0(g_6828.get(6), 0.45, 0.7)));
            if (g_6828.get(11) > 0.1) {
                self.f_blown_949((w_6834 * g_6828.get(11)));
            }
        }
    }

    fn f_rU_134(&self) -> f64 {
        return self.rng.u();
    }

    fn f_rR_135(&self, a_1310: i64, b_1311: i64) -> f64 {
        return ((a_1310 as f64) + (self.f_rU_134() * ((b_1311 - a_1310) as f64)));
    }

    fn f_hail_950(&self) {
        let mut a_6866: f64 = f64::NAN;
        let mut H_6867: Arr<R<S13>> = <Arr<R<S13>>>::u();
        let mut i_6868: i64 = 0;
        let mut z_6869: R<S13> = <R<S13>>::u();
        let mut q_6870: f64 = f64::NAN;
        let mut y_6871: f64 = f64::NAN;
        let mut b_6872: f64 = f64::NAN;
        let mut w_6873: f64 = f64::NAN;
        let mut q_2_9806: f64 = f64::NAN;
        a_6866 = self.g_G_6318.r().g_.r().get(3);
        H_6867 = self.g_ST_6317.r().hh_.get();
        if (a_6866 < 0.02) {
            return;
        }
        i_6868 = 0;;
        'l1: while (i_6868 < 30) {
            'c1: {
                z_6869 = H_6867.get(i_6868);;
                {  let t0 = z_6869.p_.get(); let t1 = (t0 + (self.g_DT_6315.get() * (0.85 + (self.f_hs_901_1(i_6868) * 0.25)))); z_6869.p_.set(t1);  };
                if (z_6869.p_.get() >= 1.0) {
                    {  let t2 = z_6869.p_.get(); let t3 = (t2 - 1.0); z_6869.p_.set(t3);  };
                    {  let t4 = (self.f_hs_901_0(((i_6868 as f64) * 4.1)) < (a_6866 * 1.05)); z_6869.on_.set(t4); };
                    {  let t5 = self.f_rR_135((62 + 1), (122 - 3)); z_6869.x_.set(t5); };
                }
                if !z_6869.on_.get() {
                    break 'c1;
                }
                q_6870 = z_6869.p_.get();;
                b_6872 = (if ((i_6868 % 2) != 0) { 44.0 } else { (34.0 + (self.f_hs_901_0(((i_6868 as f64) * 3.3)) * 8.0)) });;
                if (q_6870 < 0.42) {
                    y_6871 = (3.0 + ((((b_6872 - 3.0) * q_6870) * q_6870) / 0.1764));;
                } else {
                    q_2_9806 = ((q_6870 - 0.42) / 0.58);;
                    y_6871 = (b_6872 - (if (q_2_9806 < 0.6) { ((((11 * 4) as f64) * (q_2_9806 / 0.6)) * (1.0 - (q_2_9806 / 0.6))) } else { ((((3 * 4) as f64) * ((q_2_9806 - 0.6) / 0.4)) * (1.0 - ((q_2_9806 - 0.6) / 0.4))) }));;
                }
                w_6873 = (if (z_6869.p_.get() > 0.42) { (((z_6869.p_.get() - 0.42) * 7.0) * ((if ((i_6868 % 4) < 2) { 1 } else { (-1) }) as f64)) } else { 0.0 });;
                self.f_gp_905_1((z_6869.x_.get() + w_6873), y_6871, 2.0, 2.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
            }
            i_6868 = i_6868 + 1;
        }
    }

    fn f_slide_951(&self) {
        let mut g_6874: Ta<f64> = <Ta<f64>>::u();
        let mut a_6875: f64 = f64::NAN;
        let mut P_6876: i64 = 0;
        let mut p_6877: f64 = f64::NAN;
        let mut n_6878: i64 = 0;
        let mut q_6879: f64 = f64::NAN;
        let mut x0_6880: f64 = f64::NAN;
        let mut w_6881: f64 = f64::NAN;
        let mut x_6882: i64 = 0;
        let mut y_6883: f64 = f64::NAN;
        let mut yy_6884: f64 = f64::NAN;
        let mut h_6885: f64 = f64::NAN;
        let mut c_6886: Arr<f64> = <Arr<f64>>::u();
        let mut d_6887: Arr<f64> = <Arr<f64>>::u();
        let mut u_6888: f64 = f64::NAN;
        let mut i_6889: f64 = f64::NAN;
        let mut f_6890: Ta<u8> = <Ta<u8>>::u();
        let mut x_3_9813: i64 = 0;
        let mut h_3_9815: i64 = 0;
        let mut y_3_9817: i64 = 0;
        g_6874 = self.g_G_6318.r().g_.get();
        a_6875 = self.f_clamp_2_0(m::max(((g_6874.get(6) * 1.6) - 0.5), g_6874.get(15)), 0, 1);
        P_6876 = 23;
        p_6877 = ((self.g_TT_6314.get() + 12.5) / (P_6876 as f64));
        n_6878 = i64f(m::floor(p_6877));
        q_6879 = ((p_6877 - (n_6878 as f64)) * (P_6876 as f64));
        x0_6880 = (((62 + 4) as f64) + (self.f_hs_901_0(((n_6878 as f64) * 3.3)) * 22.0));
        w_6881 = (24.0 + (self.f_hs_901_1(n_6878) * 8.0));
        c_6886 = self.f_O_911([255.0, 255.0, 255.0], 0.0);
        d_6887 = self.f_O_911([168.0, 196.0, 240.0], 0.0);
        f_6890 = self.g_fb_5.clone();
        { let t0 = self.g_G_6318.get(); let t1 = (a_6875 * (if (q_6879 < 0.5) { 0.0 } else { (1.0 - self.f_sm_904_2(q_6879, 6, 20)) })); t0.slip_.set(t1); };
        if (q_6879 < 0.3) {
            self.g_ST_6317.r().sl_.set(((if (a_6875 > 0.6) { n_6878 } else { (-1) }) as f64));;
        }
        if ((self.g_ST_6317.r().sl_.get() != (n_6878 as f64)) || (q_6879 > 4.0)) {
            return;
        }
        if (q_6879 < 1.5) {
            yy_6884 = (-14.0 + (((66.0 * q_6879) * q_6879) / 1.3));;
            x_6882 = 0;;
            'l1: while ((x_6882 as f64) < w_6881) {
                h_6885 = ((7.0 + (6.0 * self.f_vn_903_1(((x_6882 as f64) / 5.0), ((n_6878 * 7) + 1)))) * m::min(m::min(1.0, (((x_6882 + 1) as f64) / 6.0)), ((w_6881 - (x_6882 as f64)) / 6.0)));;
                y_6883 = ((yy_6884 + (5.0 * self.f_vn_903_1(((x_6882 as f64) / 4.0), ((n_6878 * 3) + 20)))) + (m::abs(((x_6882 as f64) - (w_6881 * 0.4))) * 0.12));;
                self.f_vl_619_0(self.f_rn_900((x0_6880 + (x_6882 as f64))), self.f_rn_900((y_6883 - h_6885)), self.f_rn_900(h_6885), &c_6886, f64::NAN);
                if (h_6885 > 5.0) {
                    self.f_vl_619_0(self.f_rn_900((x0_6880 + (x_6882 as f64))), self.f_rn_900((y_6883 - (h_6885 * 0.4))), self.f_rn_900((h_6885 * 0.4)), &d_6887, f64::NAN);
                }
                if (self.f_hs_901_1(((x_6882 * 3) + n_6878)) > 0.55) {
                    self.f_gp_905_1((x0_6880 + (x_6882 as f64)), (((y_6883 - h_6885) - 2.0) - (self.f_hs_901_1(x_6882) * 9.0)), 2.0, 2.0, &c_6886, f64::NAN);
                }
                x_6882 = x_6882 + 1;
            }
        }
        u_6888 = ((self.f_sm_904_0(q_6879, 0.7, 1.3) * (1.0 - self.f_sm_904_1(q_6879, 1.6, 4))) * 0.75);;
        if (u_6888 > 0.03) {
            y_3_9817 = 22;;
            'l2: while (y_3_9817 < 46) {
                x_3_9813 = 62;;
                'l3: while (x_3_9813 < 122) {
                    'c3: {
                        i_6889 = (((self.f_clamp_2_0(((self.f_vn_903_0((((x_3_9813 as f64) - (q_6879 * 3.0)) / 6.0), ((((y_3_9817 as f64) + (q_6879 * 2.0)) / 5.0) + 260.0)) - 0.35) * 2.4), 0, 1) * u_6888) * self.f_sm_904_3(y_3_9817, 20, 36)) * m::min(1.0, m::max(0.0, (1.3 - (m::abs((((x_3_9813 as f64) - x0_6880) - (w_6881 / 2.0))) / (w_6881 * 0.7))))));;
                        if (i_6889 < 0.04) {
                            break 'c3;
                        }
                        h_3_9815 = (((y_3_9817 * 128) + x_3_9813) * 3);;
                        { let t2 = h_3_9815; let t3 = f_6890.geti(t2); let t4 = ((t3 as f64) + ((c_6886.get(0) - (f_6890.geti(h_3_9815) as f64)) * i_6889)); f_6890.set(t2, t4);  };
                        { let t5 = (h_3_9815 + 1); let t6 = f_6890.geti(t5); let t7 = ((t6 as f64) + ((c_6886.get(1) - (f_6890.geti((h_3_9815 + 1)) as f64)) * i_6889)); f_6890.set(t5, t7);  };
                        { let t8 = (h_3_9815 + 2); let t9 = f_6890.geti(t8); let t10 = ((t9 as f64) + ((c_6886.get(2) - (f_6890.geti((h_3_9815 + 2)) as f64)) * i_6889)); f_6890.set(t8, t10);  };
                    }
                    x_3_9813 = x_3_9813 + 1;
                }
                y_3_9817 = y_3_9817 + 1;
            }
        }
    }

    fn f_outside_990(&self) {
        self.g_clip_6.x0_.set(62.0);;
        self.g_clip_6.x1_.set(122.0);;
        self.g_clip_6.y0_.set(5.0);;
        self.g_clip_6.y1_.set(46.0);;
        self.f_sky_922();
        self.f_mountains_928();
        self.g_G_6318.r().slip_.set(0.0);;
        self.f_lake_930();
        self.f_bank_938();
        self.f_fir_940(115.0, 42, 17, 0.12, 2);
        self.f_fir_940(120.0, 43, 22, 0.08, 4);
        self.f_fogs_943();
        self.f_visitor_942();
        self.f_fir_940(64.2, 48, 45, 0.0, 0);
        self.f_falling_946();
        self.f_hail_950();
        self.f_slide_951();
    }

    fn f_icicles_944(&self) {
        let mut cv_6807: f64 = f64::NAN;
        let mut a_6808: f64 = f64::NAN;
        let mut th_6809: f64 = f64::NAN;
        let mut i_6810: i64 = 0;
        let mut x_6811: f64 = f64::NAN;
        let mut h_6812: f64 = f64::NAN;
        let mut u_6813: f64 = f64::NAN;
        let mut c_6814: Arr<f64> = <Arr<f64>>::u();
        let mut d_6815: Arr<f64> = <Arr<f64>>::u();
        cv_6807 = self.g_G_6318.r().g_.r().get(6);
        a_6808 = (self.f_clamp_2_0(((cv_6807 * 4.0) - 0.4), 0, 1) * (1.0 - self.g_G_6318.r().g_.r().get(12)));
        th_6809 = (a_6808 * (1.0 - self.f_sm_904_0(cv_6807, 0.5, 0.65)));
        c_6814 = self.f_O_911([232.0, 246.0, 255.0], 0.0);
        d_6815 = self.f_O_911([168.0, 204.0, 240.0], 0.0);
        if (a_6808 < 0.1) {
            return;
        }
        i_6810 = 0;;
        'l1: while (i_6810 < 6) {
            x_6811 = vg(&([64.0, 71.0, 74.0, 88.0, 103.0, 118.0]), i_6810);;
            h_6812 = self.f_rn_900(((1.6 + (self.f_hs_901_0(((i_6810 as f64) * 3.1)) * 2.6)) * a_6808));;
            self.f_vl_619_0(x_6811, 5.0, h_6812, &c_6814, f64::NAN);
            self.f_vl_619_0((x_6811 + 1.0), 5.0, ((i32f(h_6812) >> (1 & 31)) as f64), &d_6815, f64::NAN);
            if ((th_6809 > 0.2) && ((i_6810 % 2) == 0)) {
                u_6813 = (((self.g_TT_6314.get() * 0.55) + self.f_hs_901_1(i_6810)) % 1.0);;
                if (u_6813 < 0.4) {
                    self.f_px_616_0(x_6811, (5.0 + h_6812), [255.0, 255.0, 255.0], (u_6813 * 2.5));
                } else {
                    self.f_gp_905_1(x_6811, (((5.0 + h_6812) + (((80.0 * (u_6813 - 0.4)) * (u_6813 - 0.4)) / 0.72)) + ((u_6813 - 0.4) * 12.0)), 1.0, 2.0, &Arr::of(vec![255.0, 255.0, 255.0]), (0.9 * th_6809));
                }
            }
            i_6810 = i_6810 + 1;
        }
    }

    fn f_mirror_959(&self) {
        let mut a_6976: f64 = f64::NAN;
        a_6976 = ((self.g_G_6318.r().ni_.get() * (0.4 + (0.6 * (1.0 - self.g_G_6318.r().g_.r().get(0))))) + ((self.g_G_6318.r().g_.r().get(11) * 0.3) * (1.0 - self.g_G_6318.r().ni_.get())));
        if (a_6976 < 0.05) {
            return;
        }
        self.f_lite_907(71, 38.0, 17.0, 12, ((a_6976 * self.g_G_6318.r().fire_.get()) * 0.17), 1.0, 0.5, 0.2);
    }

    fn f_eaves_953(&self) {
        let mut a_6903: f64 = f64::NAN;
        let mut i_6904: i64 = 0;
        let mut x_6905: f64 = f64::NAN;
        let mut y_6906: i64 = 0;
        let mut q_6907: f64 = f64::NAN;
        let mut h_6908: f64 = f64::NAN;
        let mut c_6909: Arr<f64> = <Arr<f64>>::u();
        a_6903 = self.f_clamp_2_0(((self.g_G_6318.r().g_.r().get(2) * 1.5) - 0.2), 0, 1);
        c_6909 = self.f_mix_4(&self.g_G_6318.r().s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.6);
        if (a_6903 < 0.03) {
            return;
        }
        i_6904 = 0;;
        'l1: while (i_6904 < 7) {
            x_6905 = vg(&([65.0, 72.0, 81.0, 88.0, 97.0, 111.0, 118.0]), i_6904);;
            h_6908 = ((5.0 + (a_6903 * 44.0)) - ((self.f_hs_901_1(i_6904) * 6.0) * (1.0 - a_6903)));;
            y_6906 = 5;;
            'l2: while ((y_6906 as f64) < h_6908) {
                q_6907 = (m::sin(((((y_6906 as f64) * 0.4) - (self.g_TT_6314.get() * 8.0)) + ((i_6904 as f64) * 2.1))) + m::sin(((((y_6906 as f64) * 0.21) - (self.g_TT_6314.get() * 5.4)) + ((i_6904 * 5) as f64))));;
                if (q_6907 > (-0.35)) {
                    self.f_gp_905_1((x_6905 + (m::sin(((((y_6906 as f64) * 0.16) - (self.g_TT_6314.get() * 3.0)) + (i_6904 as f64))) * (0.4 + ((y_6906 as f64) * 0.03)))), (y_6906 as f64), ((if (q_6907 > 0.4) { 2 } else { 1 }) as f64), 1.0, &(if (q_6907 > 0.9) { Arr::of(vec![255.0, 255.0, 255.0]) } else { c_6909.clone() }), 0.85);
                }
                y_6906 = y_6906 + 1;
            }
            i_6904 = i_6904 + 1;
        }
    }

    fn f_sheets_952(&self) {
        let l_g_LINE_6383 = self.g_LINE_6383.sl();
        let mut g_6891: Ta<f64> = <Ta<f64>>::u();
        let mut a_6892: f64 = f64::NAN;
        let mut f_6893: Ta<u8> = <Ta<u8>>::u();
        let mut x_6894: i64 = 0;
        let mut y_6895: i64 = 0;
        let mut i_6896: i64 = 0;
        let mut j_6897: f64 = f64::NAN;
        let mut u_6898: f64 = f64::NAN;
        let mut q_6899: f64 = f64::NAN;
        let mut o_6900: i64 = 0;
        let mut s_6901: f64 = f64::NAN;
        let mut d_6902: f64 = f64::NAN;
        let mut i_2_9820: i64 = 0;
        let mut q_2_9824: f64 = f64::NAN;
        let mut j_2_9826: f64 = f64::NAN;
        g_6891 = self.g_G_6318.r().g_.get();
        a_6892 = self.f_clamp_2_2(((((g_6891.get(1) * 0.55) + (g_6891.get(2) * 0.95)) + (g_6891.get(11) * 0.4)) - 0.12), 0, 1.6);
        f_6893 = self.g_fb_5.clone();
        d_6902 = (g_6891.get(11) * 0.5);
        if (a_6892 < 0.05) {
            return;
        }
        y_6895 = 5;;
        'l1: while (y_6895 < 46) {
            o_6900 = ((y_6895 * 128) * 3);;
            i_6896 = (62 * 3);;
            'l2: while (i_6896 < (122 * 3)) {
                l_g_LINE_6383.seti(i_6896, f_6893.geti((o_6900 + i_6896)));;
                i_6896 = i_6896 + 1;
            }
            x_6894 = 62;;
            'l3: while (x_6894 < 122) {
                'c3: {
                    u_6898 = ((self.g_CLN_6330.r().get((x_6894 - 62)) - (((y_6895 as f64) - ((x_6894 as f64) * d_6902)) * 0.17)) + (self.g_TT_6314.get() * (1.6 + (g_6891.get(2) * 0.9))));;
                    q_6899 = (m::sin(u_6898) + (0.5 * m::sin(((u_6898 * 2.3) + ((x_6894 as f64) * 0.21)))));;
                    if (q_6899 < (1.05 - (a_6892 * 0.5))) {
                        break 'c3;
                    }
                    j_6897 = (self.f_rn_900((((q_6899 - 0.4) * a_6892) * 1.6)) * ((if (self.g_CLN_6330.r().get((x_6894 - 62)) > 4.0) { 1 } else { (-1) }) as f64));;
                    j_2_9826 = (self.f_clamp_2_1(((x_6894 as f64) + j_6897), 62.0, ((122 - 1) as f64)) * 3.0);;
                    i_2_9820 = (o_6900 + (x_6894 * 3));;
                    s_6901 = (1.0 + (0.13 * a_6892));;
                    q_2_9824 = (9.0 * a_6892);;
                    f_6893.set(i_2_9820, m::min(255.0, ((l_g_LINE_6383.getf(j_2_9826) * s_6901) + q_2_9824)));;
                    f_6893.set((i_2_9820 + 1), m::min(255.0, ((l_g_LINE_6383.getf((j_2_9826 + 1.0)) * s_6901) + q_2_9824)));;
                    f_6893.set((i_2_9820 + 2), m::min(255.0, ((l_g_LINE_6383.getf((j_2_9826 + 2.0)) * s_6901) + (q_2_9824 * 1.3))));;
                }
                x_6894 = x_6894 + 1;
            }
            y_6895 = y_6895 + 1;
        }
    }

    fn f_rain_945(&self) {
        let mut g_6816: Ta<f64> = <Ta<f64>>::u();
        let mut i_6817: i64 = 0;
        let mut x_6818: f64 = f64::NAN;
        let mut y_6819: f64 = f64::NAN;
        let mut u_6820: f64 = f64::NAN;
        let mut k_6821: i64 = 0;
        let mut w_6822: f64 = f64::NAN;
        let mut n_6823: i64 = 0;
        let mut c_6824: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6825: f64 = f64::NAN;
        let mut v_6826: f64 = f64::NAN;
        let mut L_6827: f64 = f64::NAN;
        g_6816 = self.g_G_6318.r().g_.get();
        w_6822 = g_6816.get(13);
        c_6824 = self.f_mix_4(&self.g_G_6318.r().s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        if (g_6816.get(1) > 0.03) {
            n_6823 = 46;;
            sl_6825 = (0.06 + (m::max(0.0, (w_6822 - 0.3)) * 0.75));;
            L_6827 = (3.0 + (g_6816.get(2) * 4.0));;
            i_6817 = 0;;
            'l1: while (i_6817 < n_6823) {
                'c1: {
                    if (self.f_hs_901_0(((i_6817 as f64) * 2.9)) > (g_6816.get(1) * (0.5 + (0.5 * m::max(g_6816.get(2), g_6816.get(11)))))) {
                        break 'c1;
                    }
                    v_6826 = (1.25 + (self.f_hs_901_0(((i_6817 as f64) * 1.3)) * 0.5));;
                    u_6820 = ((self.g_TT_6314.get() * v_6826) + self.f_hs_901_0(((i_6817 as f64) * 5.1)));;
                    k_6821 = i64f(m::floor(u_6820));;
                    u_6820 = (u_6820 - (k_6821 as f64));;
                    y_6819 = (((5 - 6) as f64) + (u_6820 * 48.0));;
                    x_6818 = ((((62 - 14) as f64) + (self.f_hs_901_0((((i_6817 as f64) * 3.7) + ((k_6821 as f64) * 1.9))) * 78.0)) + ((y_6819 - 5.0) * sl_6825));;
                    self.f_line_624_1((x_6818 - (sl_6825 * L_6827)), (y_6819 - L_6827), x_6818, y_6819, &c_6824, 0.55);
                }
                i_6817 = i_6817 + 1;
            }
        }
    }

    fn f_drift_957(&self) {
        let mut g_6946: Ta<f64> = <Ta<f64>>::u();
        let mut x_6947: i64 = 0;
        let mut h_6948: f64 = f64::NAN;
        let mut i_6949: f64 = f64::NAN;
        let mut q_6950: f64 = f64::NAN;
        let mut w_6951: Arr<f64> = <Arr<f64>>::u();
        let mut w2_6952: Arr<f64> = <Arr<f64>>::u();
        let mut cv_6953: f64 = f64::NAN;
        let mut s_6954: f64 = f64::NAN;
        let mut hl0_6955: f64 = f64::NAN;
        let mut cl_6956: f64 = f64::NAN;
        let mut r_6957: i64 = 0;
        let mut h_2_9860: f64 = f64::NAN;
        let mut h_3_9861: f64 = f64::NAN;
        g_6946 = self.g_G_6318.r().g_.get();
        w_6951 = self.f_O_911([255.0, 255.0, 255.0], 0.0);
        w2_6952 = self.f_O_911([196.0, 216.0, 248.0], 0.0);
        cv_6953 = (self.f_sm_904_0(g_6946.get(6), 0.48, 0.8) * (0.55 + (0.45 * g_6946.get(4))));
        s_6954 = g_6946.get(15);
        hl0_6955 = g_6946.get(3);
        cl_6956 = self.g_ST_6317.r().climb_.get();
        if (((cv_6953 < 0.03) && (s_6954 < 0.03)) && (hl0_6955 < 0.03)) {
            return;
        }
        x_6947 = 62;;
        'l1: while (x_6947 < 122) {
            q_6950 = (((x_6947 - 62) as f64) / 60.0);;
            i_6949 = (m::abs((q_6950 - 0.45)) * 2.0);;
            h_6948 = ((((cv_6953 * ((1.6 + ((i_6949 * i_6949) * 3.0)) + (self.f_vn_903_1(((x_6947 as f64) / 6.0), 270) * 2.0))) + (cl_6956 * ((3.0 + ((i_6949 * i_6949) * 5.0)) + (self.f_vn_903_1(((x_6947 as f64) / 7.0), 280) * 3.0)))) + (s_6954 * (1.0 + (self.f_vn_903_1(((x_6947 as f64) / 3.0), 290) * 2.4)))) + (hl0_6955 * ((0.6 + (self.f_vn_903_1(((x_6947 as f64) / 1.5), 300) * 2.2)) + i_6949)));;
            h_2_9860 = self.f_rn_900(h_6948);;
            if (h_2_9860 > 0.0) {
                self.f_vl_619_0((x_6947 as f64), (46.0 - h_2_9860), h_2_9860, &w_6951, f64::NAN);
                if (h_2_9860 > 2.0) {
                    self.f_vl_619_0((x_6947 as f64), ((46.0 - h_2_9860) + 2.0), (h_2_9860 - 2.0), &w2_6952, (if ((hl0_6955 > 0.5) && (self.f_hs_901_0(((x_6947 as f64) * 3.1)) > 0.4)) { 0.9 } else { 0.5 }));
                }
            }
            r_6957 = 0;;
            'l2: while (r_6957 < 2) {
                h_3_9861 = self.f_rn_900((((cv_6953 * (0.9 + (self.f_vn_903_1(((x_6947 as f64) / 4.0), (310 + (r_6957 * 9))) * 1.5))) + (s_6954 * (self.f_vn_903_1(((x_6947 as f64) / 3.0), (330 + (r_6957 * 9))) - 0.15))) + (hl0_6955 * ((if (self.f_hs_901_0((((x_6947 as f64) * 5.1) + (r_6957 as f64))) > 0.5) { 1 } else { 0 }) as f64))));;
                if (h_3_9861 > 0.0) {
                    self.f_vl_619_0((x_6947 as f64), (((if (r_6957 != 0) { 32 } else { 18 }) as f64) - h_3_9861), h_3_9861, &w_6951, f64::NAN);
                }
                r_6957 = r_6957 + 1;
            }
            x_6947 = x_6947 + 1;
        }
    }

    fn f_sm_904_4(&self, v_6441: f64, a_6442: i64, b_6443: f64) -> f64 {
        let mut v_2_9608: f64 = f64::NAN;
        v_2_9608 = self.f_clamp_2_0(((v_6441 - (a_6442 as f64)) / (b_6443 - (a_6442 as f64))), 0, 1);;
        return ((v_2_9608 * v_2_9608) * (3.0 - (2.0 * v_2_9608)));
    }

    fn f_mist_955(&self) {
        let l_g_TRK_6387 = self.g_TRK_6387.sl();
        let mut g_6923: Ta<f64> = <Ta<f64>>::u();
        let mut a_6924: f64 = f64::NAN;
        let mut f_6925: Ta<u8> = <Ta<u8>>::u();
        let mut x_6926: i64 = 0;
        let mut y_6927: i64 = 0;
        let mut q_6928: f64 = f64::NAN;
        let mut i_6929: i64 = 0;
        let mut c_6930: Arr<f64> = <Arr<f64>>::u();
        let mut z_6931: f64 = f64::NAN;
        let mut k_6932: i64 = 0;
        let mut hd_6933: f64 = f64::NAN;
        let mut v_6934: f64 = f64::NAN;
        let mut i_2_9840: i64 = 0;
        let mut x_3_9844: i64 = 0;
        let mut q_2_9847: f64 = f64::NAN;
        g_6923 = self.g_G_6318.r().g_.get();
        a_6924 = self.f_clamp_2_0((((g_6923.get(9) * 0.95) + (g_6923.get(15) * 0.4)) + (g_6923.get(1) * 0.22)), 0, 1);
        f_6925 = self.g_fb_5.clone();
        c_6930 = self.f_mix_4(&self.g_G_6318.r().s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), (0.5 - (0.25 * self.g_G_6318.r().ni_.get())));
        if (a_6924 < 0.05) {
            return;
        }
        let _ = self.g_TRK_6387.fill(-9.0, f64::NAN, f64::NAN);
        i_6929 = 0;;
        'l1: while (i_6929 < 6) {
            z_6931 = ((self.g_TT_6314.get() * (0.05 + (self.f_hs_901_1(i_6929) * 0.02))) + self.f_hs_901_0(((i_6929 as f64) * 3.9)));;
            k_6932 = i64f(m::floor(z_6931));;
            z_6931 = (z_6931 - (k_6932 as f64));;
            x_6926 = (2 + i64f(m::floor((self.f_hs_901_0((((i_6929 as f64) * 2.1) + ((k_6932 as f64) * 3.7))) * ((60 - 5) as f64)))));;
            hd_6933 = (((5 + 8) as f64) + (34.0 * self.f_sm_904_4(z_6931, 0, 0.62)));;
            v_6934 = self.f_clamp_2_0(((1.0 - z_6931) * 3.0), 0, 1);;
            l_g_TRK_6387.set(x_6926, (5.0 + ((hd_6933 - 5.0) * v_6934)));;
            if (z_6931 < 0.62) {
                self.f_gp_905_0((x_6926 + 62), (hd_6933 - 1.0), 1.0, 2.0, &Arr::of(vec![255.0, 255.0, 255.0]), 0.7);
            }
            i_6929 = i_6929 + 1;
        }
        y_6927 = 5;;
        'l2: while (y_6927 < 46) {
            x_3_9844 = 0;;
            'l3: while (x_3_9844 < 60) {
                'c3: {
                    q_6928 = (((((self.g_MIST_6329.r().get((((y_6927 - 5) * 60) + x_3_9844)) - 0.66) + (a_6924 * 0.6)) + (self.f_sm_904_2((y_6927 as f64), 24, 46) * 0.16)) * 1.4) * a_6924);;
                    if (q_6928 <= 0.03) {
                        break 'c3;
                    }
                    if (q_6928 > 0.66) {
                        q_6928 = 0.66;;
                    }
                    if ((y_6927 as f64) < l_g_TRK_6387.get(x_3_9844)) {
                        q_6928 = (q_6928 * 0.4);;
                    }
                    q_2_9847 = ((i64f(m::round((q_6928 * 12.0))) as f64) / 12.0);;
                    i_2_9840 = ((((y_6927 * 128) + x_3_9844) + 62) * 3);;
                    { let t0 = i_2_9840; let t1 = f_6925.geti(t0); let t2 = ((t1 as f64) + ((c_6930.get(0) - (f_6925.geti(i_2_9840) as f64)) * q_2_9847)); f_6925.set(t0, t2);  };
                    { let t3 = (i_2_9840 + 1); let t4 = f_6925.geti(t3); let t5 = ((t4 as f64) + ((c_6930.get(1) - (f_6925.geti((i_2_9840 + 1)) as f64)) * q_2_9847)); f_6925.set(t3, t5);  };
                    { let t6 = (i_2_9840 + 2); let t7 = f_6925.geti(t6); let t8 = ((t7 as f64) + ((c_6930.get(2) - (f_6925.geti((i_2_9840 + 2)) as f64)) * q_2_9847)); f_6925.set(t6, t8);  };
                }
                x_3_9844 = x_3_9844 + 1;
            }
            y_6927 = y_6927 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_321: f64, a_322: f64, b_323: i64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_gp_905_3(&self, x_6444: i64, y_6445: i64, w_6446: f64, h_6447: f64, c_6448: &Arr<f64>, a_6449: f64) {
        self.f_rect_617((x_6444 as f64), (y_6445 as f64), w_6446, h_6447, &c_6448, a_6449);
    }

    fn f_ferns_958(&self) {
        let l_g_AUR_6346 = self.g_AUR_6346.sl();
        let mut lv_6958: f64 = f64::NAN;
        let mut f_6959: Ta<u8> = <Ta<u8>>::u();
        let mut x_6960: i64 = 0;
        let mut y_6961: i64 = 0;
        let mut n_6962: i64 = 0;
        let mut o_6963: f64 = f64::NAN;
        let mut t_6964: f64 = f64::NAN;
        let mut i_6965: i64 = 0;
        let mut q_6966: f64 = f64::NAN;
        let mut c_6967: Arr<f64> = <Arr<f64>>::u();
        let mut L_6968: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut a_6969: i64 = 0;
        let mut b_6970: i64 = 0;
        let mut ho_6971: f64 = f64::NAN;
        let mut m_6972: Ta<f64> = <Ta<f64>>::u();
        let mut au_6973: f64 = f64::NAN;
        let mut w_6974: f64 = f64::NAN;
        let mut B_6975: Arr<f64> = <Arr<f64>>::u();
        let mut b_2_9864: i64 = 0;
        let mut a_3_9866: i64 = 0;
        let mut q_3_9868: f64 = f64::NAN;
        let mut q_4_9869: i64 = 0;
        let mut q_5_9870: f64 = f64::NAN;
        let mut q_6_9871: f64 = f64::NAN;
        let mut y_2_9872: i64 = 0;
        let mut x_3_9874: i64 = 0;
        let mut o_2_9876: f64 = f64::NAN;
        let mut o_3_9877: f64 = f64::NAN;
        let mut i_3_9882: i64 = 0;
        lv_6958 = self.g_G_6318.r().g_.r().get(8);
        f_6959 = self.g_fb_5.clone();
        L_6968 = Arr::<Arr<f64>>::of(vec![<Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u(), <Arr<f64>>::u()]);
        ho_6971 = (1.02 + (0.13 * m::sin((self.g_TT_6314.get() * 0.21))));
        m_6972 = Ta::<f64>::new(12.0);
        au_6973 = self.g_G_6318.r().au_.get();
        w_6974 = self.g_G_6318.r().warm_.get();
        if (lv_6958 < 0.02) {
            return;
        }
        B_6975 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![228.0, 242.0, 255.0]), &self.f_mix_4(&Arr::of(vec![224.0, 220.0, 252.0]), &self.g_G_6318.r().s1_.get(), 0.15), self.g_G_6318.r().du_.get()), &Arr::of(vec![176.0, 204.0, 252.0]), self.g_G_6318.r().ni_.get());;
        {  let t0 = self.f_mix_4(&B_6975, &self.g_G_6318.r().s0_.get(), 0.25); L_6968.set(0, t0); };
        {  let t1 = self.f_mix_4(&B_6975, &self.g_G_6318.r().s0_.get(), 0.1); L_6968.set(1, t1); };
        {  let t2 = self.f_mix_4(&B_6975, &Arr::of(vec![255.0, 255.0, 255.0]), 0.5); L_6968.set(2, t2); };
        {  let t3 = self.f_mix_4(&B_6975, &Arr::of(vec![255.0, 255.0, 255.0]), 0.9); L_6968.set(3, t3); };
        b_6970 = 0;;
        'l1: while (b_6970 < 3) {
            a_6969 = 0;;
            'l2: while (a_6969 < 4) {
                q_6966 = m::sin((((self.g_TT_6314.get() * 0.24) + ((a_6969 as f64) * 1.9)) + ((b_6970 as f64) * 2.6)));;
                m_6972.set(((b_6970 * 4) + a_6969), ((((lv_6958 * (1.04 + (0.2 * q_6966))) - (if ((a_6969 == 0) && (b_6970 == 2)) { (self.g_G_6318.r().lamp_.get() * 0.3) } else { 0.0 })) - (((3 - a_6969) as f64) * 0.02)) - (if (b_6970 == 0) { 0.05 } else { 0.0 })));;
                a_6969 = a_6969 + 1;
            }
            b_6970 = b_6970 + 1;
        }
        y_6961 = 0;;
        'l3: while (y_6961 < 41) {
            b_2_9864 = (if (y_6961 < 14) { 0 } else { (if (y_6961 < 28) { 1 } else { 2 }) });;
            x_6960 = 0;;
            'l4: while (x_6960 < 60) {
                'c4: {
                    n_6962 = ((y_6961 * 60) + x_6960);;
                    o_6963 = self.g_FERN_6326.r().get(n_6962);;
                    if (o_6963 > 1.2) {
                        break 'c4;
                    }
                    a_3_9866 = (if (x_6960 < 15) { 0 } else { (if (x_6960 < 30) { 1 } else { (if (x_6960 < 46) { 2 } else { 3 }) }) });;
                    t_6964 = m_6972.get(((b_2_9864 * 4) + a_3_9866));;
                    q_3_9868 = self.g_MELT_6328.r().get(n_6962);;
                    if (q_3_9868 < ho_6971) {
                        t_6964 = (t_6964 - ((ho_6971 - q_3_9868) * 1.5));;
                    }
                    if (o_6963 > t_6964) {
                        break 'c4;
                    }
                    q_4_9869 = self.g_FTONE_6327.r().geti(n_6962);;
                    c_6967 = L_6968.get(q_4_9869);;
                    q_5_9870 = (vg(&([0.42, 0.66, 0.82, 0.95]), q_4_9869) * self.f_clamp_2_3(((t_6964 - o_6963) * 14.0), 0.35, 1));;
                    i_6965 = (((((y_6961 + 5) * 128) + x_6960) + 62) * 3);;
                    o_2_9876 = ((au_6973 * l_g_AUR_6346.get(x_6960)) * 0.5);;
                    { let t4 = i_6965; let t5 = f_6959.geti(t4); let t6 = ((t5 as f64) + (((c_6967.get(0) * (1.0 - (o_2_9876 * 0.55))) - (f_6959.geti(i_6965) as f64)) * q_5_9870)); f_6959.set(t4, t6);  };
                    { let t7 = (i_6965 + 1); let t8 = f_6959.geti(t7); let t9 = ((t8 as f64) + ((m::min(255.0, (c_6967.get(1) * (1.0 + (o_2_9876 * 0.12)))) - (f_6959.geti((i_6965 + 1)) as f64)) * q_5_9870)); f_6959.set(t7, t9);  };
                    { let t10 = (i_6965 + 2); let t11 = f_6959.geti(t10); let t12 = ((t11 as f64) + (((c_6967.get(2) * (1.0 - (o_2_9876 * 0.2))) - (f_6959.geti((i_6965 + 2)) as f64)) * q_5_9870)); f_6959.set(t10, t12);  };
                    o_3_9877 = (w_6974 * (1.0 - ((x_6960 as f64) / 46.0)));;
                    if (o_3_9877 > 0.0) {
                        o_3_9877 = (o_3_9877 * (q_5_9870 * 70.0));;
                        f_6959.set(i_6965, m::min(255.0, ((f_6959.geti(i_6965) as f64) + o_3_9877)));;
                        f_6959.set((i_6965 + 1), m::min(255.0, ((f_6959.geti((i_6965 + 1)) as f64) + (o_3_9877 * 0.45))));;
                        f_6959.set((i_6965 + 2), m::max(0.0, ((f_6959.geti((i_6965 + 2)) as f64) - (o_3_9877 * 0.15))));;
                    }
                }
                x_6960 = x_6960 + 1;
            }
            y_6961 = y_6961 + 1;
        }
        if ((self.g_G_6318.r().g_.r().get(0) > 0.4) && (self.g_G_6318.r().ni_.get() < 0.5)) {
            i_3_9882 = 0;;
            'l5: while (i_3_9882 < 9) {
                'c5: {
                    q_6_9871 = m::sin(((self.g_TT_6314.get() * 0.9) + ((i_3_9882 as f64) * 2.7)));;
                    if (q_6_9871 < 0.55) {
                        break 'c5;
                    }
                    x_3_9874 = i64f(m::floor((self.f_hs_901_0((((i_3_9882 as f64) * 3.1) + ((i64f(m::floor((((self.g_TT_6314.get() * 0.9) + ((i_3_9882 as f64) * 2.7)) / 6.283185307179586))) as f64) * 1.7))) * 60.0)));;
                    y_2_9872 = i64f(m::floor((self.f_hs_901_0((((i_3_9882 as f64) * 5.7) + 1.0)) * 41.0)));;
                    if ((self.g_FTONE_6327.r().geti(((y_2_9872 * 60) + x_3_9874)) > 1) && (self.g_FERN_6326.r().get(((y_2_9872 * 60) + x_3_9874)) < lv_6958)) {
                        self.f_gp_905_3((x_3_9874 + 62), (y_2_9872 + 5), 2.0, 2.0, &self.f_mix_4(&self.g_G_6318.r().bm_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), ((q_6_9871 - 0.55) * 2.0));
                    }
                }
                i_3_9882 = i_3_9882 + 1;
            }
        }
    }

    fn f_clumps_956(&self) {
        let mut g_6935: Ta<f64> = <Ta<f64>>::u();
        let mut a_6936: f64 = f64::NAN;
        let mut i_6937: i64 = 0;
        let mut u_6938: f64 = f64::NAN;
        let mut k_6939: i64 = 0;
        let mut x_6940: f64 = f64::NAN;
        let mut y_6941: f64 = f64::NAN;
        let mut q_6942: f64 = f64::NAN;
        let mut w_6943: i64 = 0;
        let mut c_6944: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6945: Arr<f64> = <Arr<f64>>::u();
        let mut k_2_9850: f64 = f64::NAN;
        let mut y_2_9853: f64 = f64::NAN;
        let mut q_2_9855: f64 = f64::NAN;
        g_6935 = self.g_G_6318.r().g_.get();
        a_6936 = (g_6935.get(5) * self.f_clamp_2_0((g_6935.get(15) * 2.0), 0, 1));
        c_6944 = self.f_O_911([255.0, 255.0, 255.0], 0.0);
        c2_6945 = self.f_O_911([180.0, 200.0, 228.0], 0.0);
        if (a_6936 < 0.05) {
            return;
        }
        i_6937 = 0;;
        'l1: while (i_6937 < 15) {
            'c1: {
                if (self.f_hs_901_0(((i_6937 as f64) * 3.9)) > (a_6936 * 1.1)) {
                    break 'c1;
                }
                u_6938 = ((self.g_TT_6314.get() * (0.07 + (self.f_hs_901_0(((i_6937 as f64) * 1.1)) * 0.05))) + self.f_hs_901_0(((i_6937 as f64) * 5.1)));;
                k_6939 = i64f(m::floor(u_6938));;
                u_6938 = (u_6938 - (k_6939 as f64));;
                x_6940 = self.f_rn_900((((62 + 2) as f64) + (self.f_hs_901_0((((i_6937 as f64) * 7.7) + ((k_6939 as f64) * 2.9))) * 53.0)));;
                y_6941 = (7.0 + (self.f_hs_901_0((((i_6937 as f64) * 2.2) + ((k_6939 as f64) * 5.5))) * 22.0));;
                q_6942 = (u_6938 * 5.0);;
                q_2_9855 = (((i64f(m::floor(q_6942)) as f64) + self.f_sm_904_0((q_6942 - (i64f(m::floor(q_6942)) as f64)), 0.3, 0.9)) / 5.0);;
                w_6943 = (3 + (i_6937 % 3));;
                k_2_9850 = y_6941;;
                y_2_9853 = self.f_rn_900((y_6941 + ((45.0 - y_6941) * q_2_9855)));;
                if ((y_2_9853 - k_2_9850) > 3.0) {
                    self.f_gp_905_1((x_6940 + 1.0), k_2_9850, 1.0, ((y_2_9853 - k_2_9850) - 1.0), &c_6944, 0.25);
                }
                self.f_rect_617(x_6940, (y_2_9853 - 1.0), (w_6943 as f64), 2.0, &c_6944, f64::NAN);
                self.f_hl_618_0((x_6940 + ((i_6937 % 2) as f64)), (y_2_9853 - 2.0), ((w_6943 - 1) as f64), &c_6944, f64::NAN);
                self.f_hl_618_0(x_6940, (y_2_9853 + 1.0), (w_6943 as f64), &c2_6945, f64::NAN);
                if ((i_6937 % 2) != 0) {
                    self.f_px_616_1((x_6940 + 1.0), (y_2_9853 + 2.0), &c2_6945, f64::NAN);
                }
            }
            i_6937 = i_6937 + 1;
        }
    }

    fn f_drops_954(&self) {
        let mut g_6910: Ta<f64> = <Ta<f64>>::u();
        let mut a_6911: f64 = f64::NAN;
        let mut i_6912: i64 = 0;
        let mut u_6913: f64 = f64::NAN;
        let mut k_6914: i64 = 0;
        let mut x_6915: f64 = f64::NAN;
        let mut y_6916: f64 = f64::NAN;
        let mut q_6917: f64 = f64::NAN;
        let mut j_6918: f64 = f64::NAN;
        let mut sl_6919: f64 = f64::NAN;
        let mut c_6920: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6921: Arr<f64> = <Arr<f64>>::u();
        let mut v_6922: f64 = f64::NAN;
        g_6910 = self.g_G_6318.r().g_.get();
        a_6911 = self.f_clamp_2_0(((((g_6910.get(1) * 1.4) + (g_6910.get(5) * 0.3)) + (g_6910.get(9) * 0.2)) + (self.g_G_6318.r().drip_.get() * 0.55)), 0, 1);
        sl_6919 = (self.f_clamp_2_0((g_6910.get(13) - 0.45), 0, 1) * 1.1);
        c_6920 = self.f_mix_4(&self.g_G_6318.r().s1_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.72);
        dk_6921 = self.f_mix_4(&self.g_G_6318.r().s0_.get(), &Arr::of(vec![32.0, 48.0, 80.0]), 0.3);
        if (a_6911 < 0.03) {
            return;
        }
        i_6912 = 0;;
        'l1: while (i_6912 < 22) {
            'c1: {
                if (self.f_hs_901_0(((i_6912 as f64) * 6.7)) > a_6911) {
                    break 'c1;
                }
                u_6913 = (((self.g_TT_6314.get() * (0.06 + (self.f_hs_901_1(i_6912) * 0.06))) * ((1.0 + g_6910.get(2)) + g_6910.get(11))) + self.f_hs_901_0(((i_6912 as f64) * 4.4)));;
                k_6914 = i64f(m::floor(u_6913));;
                u_6913 = (u_6913 - (k_6914 as f64));;
                q_6917 = (if (u_6913 < 0.35) { 0.0 } else { (if (u_6913 < 0.55) { (self.f_sm_904_0(u_6913, 0.35, 0.55) * 0.3) } else { (if (u_6913 < 0.7) { 0.3 } else { (0.3 + (0.7 * self.f_sm_904_1(u_6913, 0.7, 1))) }) }) });;
                v_6922 = (7.0 + (self.f_hs_901_0((((i_6912 as f64) * 9.3) + ((k_6914 as f64) * 1.3))) * 22.0));;
                y_6916 = (v_6922 + ((45.0 - v_6922) * q_6917));;
                x_6915 = ((((62 + 1) as f64) + (self.f_hs_901_0((((i_6912 as f64) * 2.3) + ((k_6914 as f64) * 7.7))) * ((60 - 3) as f64))) - ((y_6916 - v_6922) * sl_6919));;
                j_6918 = m::min(9.0, (y_6916 - v_6922));;
                'l2: while (j_6918 > 1.0) {
                    self.f_px_616_1((x_6915 + (j_6918 * sl_6919)), (y_6916 - j_6918), &c_6920, (0.5 * (1.0 - (j_6918 / 11.0))));
                    j_6918 = j_6918 - 1.0;
                }
                self.f_gp_905_1(x_6915, (y_6916 - 1.0), 1.0, 2.0, &c_6920, self.f_clamp_2_1((u_6913 * 9.0), 0.0, 1.0));
                self.f_gp_905_1((x_6915 + 1.0), y_6916, 1.0, 1.0, &dk_6921, (0.45 * self.f_clamp_2_0((u_6913 * 9.0), 0, 1)));
            }
            i_6912 = i_6912 + 1;
        }
    }

    fn f_onGlass_991(&self) {
        self.f_icicles_944();
        self.f_mirror_959();
        self.f_eaves_953();
        self.f_sheets_952();
        self.f_rain_945();
        self.f_drift_957();
        self.f_mist_955();
        self.f_ferns_958();
        self.f_clumps_956();
        self.f_drops_954();
        self.f_noClip_19();
    }

    fn f_lights_966(&self, x_7015: i64, y_7016: i64) -> [f64; 3] {
        let mut dx_7017: f64 = f64::NAN;
        let mut dy_7018: f64 = f64::NAN;
        let mut q_7019: f64 = f64::NAN;
        let mut a_7020: f64 = f64::NAN;
        let mut f_7021: f64 = f64::NAN;
        let mut dx_2_9920: f64 = f64::NAN;
        let mut dx_3_9921: f64 = f64::NAN;
        let mut dy_2_9922: i64 = 0;
        let mut dy_3_9923: f64 = f64::NAN;
        dx_7017 = (((x_7015 - 90) as f64) * 0.42);
        dy_7018 = (((y_7016 - 40) as f64) * 0.8);
        q_7019 = self.f_clamp_2_3((1.1 - (m::sqrt(((dx_7017 * dx_7017) + (dy_7018 * dy_7018))) / 60.0)), 0.45, 1);
        dx_2_9920 = (((x_7015 - 67) as f64) * 0.8);;
        dy_2_9922 = (y_7016 - 38);;
        a_7020 = m::pow(self.f_clamp_2_0((1.05 - (m::sqrt(((dx_2_9920 * dx_2_9920) + ((dy_2_9922 * dy_2_9922) as f64))) / 34.0)), 0, 1), 1.5);;
        dx_3_9921 = (((x_7015 - 24) as f64) * (if (y_7016 > 50) { 0.5 } else { 0.72 }));;
        dy_3_9923 = (((y_7016 - 47) as f64) * (if (y_7016 > 47) { 0.8 } else { 1.05 }));;
        f_7021 = m::pow(self.f_clamp_2_0((1.06 - (m::sqrt(((dx_3_9921 * dx_3_9921) + (dy_3_9923 * dy_3_9923))) / 42.0)), 0, 1), 1.25);;
        if (((y_7016 < 20) && (x_7015 > 3)) && (x_7015 < 44)) {
            f_7021 = (f_7021 * 0.4);;
        }
        if ((((x_7015 >= 9) && (x_7015 < 41)) && (y_7016 > 28)) && (y_7016 < 52)) {
            f_7021 = 0.72;;
            q_7019 = (q_7019 * 0.75);;
        }
        return [q_7019, a_7020, f_7021];
    }

    fn f_capture_965(&self, fn_7008: u16) -> R<S27> {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut sv_7009: Ta<u8> = <Ta<u8>>::u();
        let mut R_7010: R<S27> = <R<S27>>::u();
        let mut x_7011: i64 = 0;
        let mut y_7012: i64 = 0;
        let mut i_7013: i64 = 0;
        let mut j_7014: i64 = 0;
        let mut i_2_9917: [f64; 3] = <[f64; 3]>::u();
        sv_7009 = self.g_fb_5.slice(f64::NAN, f64::NAN);
        R_7010 = R::new(S27 { p_: JC::new(Arr::<f64>::of(vec![])), c_: JC::new(Arr::<f64>::of(vec![])), w_: JC::new(Arr::<f64>::of(vec![])), a_: JC::new(Arr::<f64>::of(vec![])), f_: JC::new(Arr::<f64>::of(vec![])) });
        self.f_noClip_19();
        i_7013 = 0;;
        'l1: while (i_7013 < ((128 * 64) * 3)) {
            l_g_fb_5.seti(i_7013, 255);;
            l_g_fb_5.seti((i_7013 + 1), 0);;
            l_g_fb_5.seti((i_7013 + 2), 254);;
            i_7013 = (i_7013 + 3);;
        }
        self.call2(fn_7008);
        y_7012 = 0;;
        'l2: while (y_7012 < 64) {
            x_7011 = 0;;
            'l3: while (x_7011 < 128) {
                'c3: {
                    j_7014 = (((y_7012 * 128) + x_7011) * 3);;
                    if (((l_g_fb_5.geti(j_7014) == 255) && (l_g_fb_5.geti((j_7014 + 1)) == 0)) && (l_g_fb_5.geti((j_7014 + 2)) == 254)) {
                        break 'c3;
                    }
                    let _ = R_7010.p_.r().push((j_7014 as f64));
                    let _ = { let t0 = R_7010.c_.get(); t0.push((l_g_fb_5.geti(j_7014) as f64)); t0.push((l_g_fb_5.geti((j_7014 + 1)) as f64)); t0.push((l_g_fb_5.geti((j_7014 + 2)) as f64)); t0.len() };
                    i_2_9917 = self.f_lights_966(x_7011, y_7012);;
                    let _ = R_7010.w_.r().push(i_2_9917[0]);
                    let _ = R_7010.a_.r().push(i_2_9917[1]);
                    let _ = R_7010.f_.r().push(i_2_9917[2]);
                }
                x_7011 = x_7011 + 1;
            }
            y_7012 = y_7012 + 1;
        }
        self.g_fb_5.put(&sv_7009, f64::NAN);
        R_7010.c_.set(R_7010.c_.r().conv::<f32>());;
        R_7010.w_.set(R_7010.w_.r().conv::<f32>());;
        R_7010.a_.set(R_7010.a_.r().conv::<f32>());;
        R_7010.f_.set(R_7010.f_.r().conv::<f32>());;
        R_7010.p_.set(R_7010.p_.r().conv::<i32>());;
        return R_7010.clone();
    }

    fn f_toneBlit_967(&self, R_7022: &R<S27>) {
        let mut f_7023: Ta<u8> = <Ta<u8>>::u();
        let mut n_7024: i64 = 0;
        let mut i_7025: i64 = 0;
        let mut j_7026: f64 = f64::NAN;
        let mut k_7027: i64 = 0;
        let mut l_7028: f64 = f64::NAN;
        let mut q_7029: f64 = f64::NAN;
        let mut u_7030: f64 = f64::NAN;
        let mut lr_7031: Arr<f64> = <Arr<f64>>::u();
        let mut r_7032: f64 = f64::NAN;
        let mut g_7033: f64 = f64::NAN;
        let mut b_7034: f64 = f64::NAN;
        let mut P_7035: Arr<f64> = <Arr<f64>>::u();
        let mut Q_7036: Arr<f64> = <Arr<f64>>::u();
        let mut A1_7037: Arr<f64> = <Arr<f64>>::u();
        let mut B_7038: Arr<f64> = <Arr<f64>>::u();
        let mut D_7039: Arr<f64> = <Arr<f64>>::u();
        let mut w1_7040: f64 = f64::NAN;
        let mut fi_7041: f64 = f64::NAN;
        f_7023 = self.g_fb_5.clone();
        n_7024 = R_7022.p_.r().len();
        lr_7031 = self.g_G_6318.r().lr_.get();
        r_7032 = ((lr_7031.get(0) / 200.0) + (self.g_G_6318.r().fl_.get() * 0.2));
        g_7033 = ((lr_7031.get(1) / 200.0) + (self.g_G_6318.r().fl_.get() * 0.18));
        b_7034 = ((lr_7031.get(2) / 200.0) + (self.g_G_6318.r().fl_.get() * 0.24));
        P_7035 = R_7022.p_.get();
        Q_7036 = R_7022.c_.get();
        A1_7037 = R_7022.w_.get();
        B_7038 = R_7022.a_.get();
        D_7039 = R_7022.f_.get();
        w1_7040 = self.g_G_6318.r().lamp_.get();
        fi_7041 = self.g_G_6318.r().fire_.get();
        i_7025 = 0;; k_7027 = 0;;
        'l1: while (i_7025 < n_7024) {
            j_7026 = P_7035.get(i_7025);;
            l_7028 = (0.68 + (0.36 * A1_7037.get(i_7025)));;
            q_7029 = (B_7038.get(i_7025) * w1_7040);;
            u_7030 = (D_7039.get(i_7025) * fi_7041);;
            f_7023.setf(j_7026, m::min(255.0, (Q_7036.get(k_7027) * (((r_7032 * l_7028) + (1.0 * q_7029)) + (1.05 * u_7030)))));;
            f_7023.setf((j_7026 + 1.0), m::min(255.0, (Q_7036.get((k_7027 + 1)) * (((g_7033 * l_7028) + (0.72 * q_7029)) + (0.5 * u_7030)))));;
            f_7023.setf((j_7026 + 2.0), m::min(255.0, (Q_7036.get((k_7027 + 2)) * (((b_7034 * l_7028) + (0.36 * q_7029)) + (0.2 * u_7030)))));;
            i_7025 = i_7025 + 1; k_7027 = (k_7027 + 3);;
        }
    }

    fn f_near_968(&self, x_7042: i64, y_7043: i64) {
        let mut i_7044: [f64; 3] = <[f64; 3]>::u();
        let mut l_7045: f64 = f64::NAN;
        let mut q_7046: f64 = f64::NAN;
        let mut u_7047: f64 = f64::NAN;
        let mut lr_7048: Arr<f64> = <Arr<f64>>::u();
        i_7044 = self.f_lights_966(x_7042, y_7043);
        l_7045 = (0.74 + (0.3 * i_7044[0]));
        q_7046 = (i_7044[1] * self.g_G_6318.r().lamp_.get());
        u_7047 = (i_7044[2] * self.g_G_6318.r().fire_.get());
        lr_7048 = self.g_G_6318.r().lr_.get();
        self.g_LT_6407.set(Arr::<f64>::of(vec![(((((lr_7048.get(0) / 200.0) * l_7045) + (q_7046 * 0.9)) + (u_7047 * 0.95)) + (self.g_G_6318.r().fl_.get() * 0.12)), (((((lr_7048.get(1) / 200.0) * l_7045) + (q_7046 * 0.66)) + (u_7047 * 0.46)) + (self.g_G_6318.r().fl_.get() * 0.1)), (((((lr_7048.get(2) / 200.0) * l_7045) + (q_7046 * 0.34)) + (u_7047 * 0.2)) + (self.g_G_6318.r().fl_.get() * 0.14))]));;
    }

    fn f_A_969(&self, h_7049: [f64; 3]) -> Arr<f64> {
        let mut v_7050: [f64; 3] = <[f64; 3]>::u();
        v_7050 = self.f_C_1_0(h_7049);
        return Arr::<f64>::of(vec![((i32f(m::min(255.0, (v_7050[0] * self.g_LT_6407.r().get(0)))) | i32i(0)) as f64), ((i32f(m::min(255.0, (v_7050[1] * self.g_LT_6407.r().get(1)))) | i32i(0)) as f64), ((i32f(m::min(255.0, (v_7050[2] * self.g_LT_6407.r().get(2)))) | i32i(0)) as f64)]);
    }

    fn f_archTop_962_0(&self, x_7000: f64) -> i64 {
        let mut u_7001: f64 = f64::NAN;
        u_7001 = (((x_7000 + 0.5) - 25.0) / 16.0);
        return (27 + i64f(m::round((5.0 * m::pow(m::abs(u_7001), 3.0)))));
    }

    fn f_flames_971(&self, E_7053: f64, base_7054: i64, ylo_7055: f64, dim_7056: f64) {
        let mut f_7057: Ta<u8> = <Ta<u8>>::u();
        let mut t_7058: f64 = f64::NAN;
        let mut x_7059: i64 = 0;
        let mut y_7060: f64 = f64::NAN;
        let mut u_7061: f64 = f64::NAN;
        let mut e_7062: f64 = f64::NAN;
        let mut h_7063: f64 = f64::NAN;
        let mut k_7064: f64 = f64::NAN;
        let mut xs_7065: f64 = f64::NAN;
        let mut w_7066: f64 = f64::NAN;
        let mut i_7067: f64 = f64::NAN;
        let mut b_7068: f64 = f64::NAN;
        let mut c_7069: i64 = 0;
        let mut K_7070: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut n0_7071: f64 = f64::NAN;
        let mut E_2_9928: f64 = f64::NAN;
        let mut u_2_9932: f64 = f64::NAN;
        let mut e_2_9934: f64 = f64::NAN;
        let mut h_2_9936: f64 = f64::NAN;
        let mut c_3_9939: [f64; 3] = <[f64; 3]>::u();
        E_2_9928 = m::min((E_7053 * 0.88), 1.05);;
        f_7057 = self.g_fb_5.clone();
        t_7058 = (self.g_TT_6314.get() * 1.75);
        w_7066 = 15.2;
        b_7068 = self.g_G_6318.r().bend_.get();
        K_7070 = self.g_G_6318.r().FC_.get();
        n0_7071 = (1.0 + (0.5 * self.g_G_6318.r().g_.r().get(11)));
        x_7059 = 9;;
        'l1: while (x_7059 < 41) {
            y_7060 = m::max(27.0, ylo_7055);;
            'l2: while (y_7060 < (base_7054 as f64)) {
                'c2: {
                    if (y_7060 < (self.f_archTop_962_0((x_7059 as f64)) as f64)) {
                        break 'c2;
                    }
                    k_7064 = ((base_7054 as f64) - y_7060);;
                    xs_7065 = ((x_7059 as f64) - ((b_7068 * k_7064) * (0.35 + (k_7064 * 0.03))));;
                    u_7061 = ((xs_7065 - 25.0) / w_7066);;
                    u_2_9932 = (1.0 - (u_7061 * u_7061));;
                    if (u_2_9932 <= 0.0) {
                        break 'c2;
                    }
                    e_7062 = ((self.f_vn_903_0(((xs_7065 * 0.23) + 7.0), ((self.g_TT_6314.get() * 0.5) * n0_7071)) * 0.75) + (self.f_vn_903_0(((xs_7065 * 0.5) + 60.0), ((self.g_TT_6314.get() * 0.8) * n0_7071)) * 0.45));;
                    e_2_9934 = (((E_2_9928 * m::pow(u_2_9932, 0.7)) * ((0.12 + ((1.15 * e_7062) * e_7062)) + (0.25 * e_7062))) * 22.0);;
                    if (k_7064 > e_2_9934) {
                        break 'c2;
                    }
                    h_7063 = (1.0 - (k_7064 / e_2_9934));;
                    h_2_9936 = (((h_7063 * 1.0) + ((self.f_vn_903_0((xs_7065 * 0.36), ((y_7060 * 0.19) + (t_7058 * n0_7071))) - 0.5) * 1.05)) - dim_7056);;
                    if (h_2_9936 < 0.1) {
                        break 'c2;
                    }
                    c_7069 = (if (h_2_9936 < 0.3) { 0 } else { (if (h_2_9936 < 0.56) { 1 } else { (if (h_2_9936 < 0.9) { 2 } else { 3 }) }) });;
                    if tr(dim_7056) {
                        if !(c_7069 != 0) {
                            break 'c2;
                        }
                        if (c_7069 == 3) {
                            c_7069 = 2;;
                        }
                    }
                    c_3_9939 = K_7070.get(c_7069);;
                    i_7067 = (((y_7060 * 128.0) + (x_7059 as f64)) * 3.0);;
                    f_7057.setf(i_7067, c_3_9939[0]);;
                    f_7057.setf((i_7067 + 1.0), c_3_9939[1]);;
                    f_7057.setf((i_7067 + 2.0), c_3_9939[2]);;
                }
                y_7060 = y_7060 + 1.0;
            }
            x_7059 = x_7059 + 1;
        }
    }

    fn f_sparks_974(&self, q_7084: f64, E_7085: f64) {
        let mut i_7086: i64 = 0;
        let mut u_7087: f64 = f64::NAN;
        let mut k_7088: i64 = 0;
        let mut x_7089: f64 = f64::NAN;
        let mut y_7090: f64 = f64::NAN;
        let mut n_7091: i64 = 0;
        let mut w_7092: f64 = f64::NAN;
        let mut i_2_9945: i64 = 0;
        let mut u_3_9947: f64 = f64::NAN;
        let mut x_3_9950: f64 = f64::NAN;
        let mut y_3_9952: f64 = f64::NAN;
        n_7091 = 6;
        w_7092 = self.g_G_6318.r().bend_.get();
        self.g_clip_6.x0_.set(9.0);;
        self.g_clip_6.x1_.set(41.0);;
        self.g_clip_6.y0_.set(((27 - 1) as f64));;
        self.g_clip_6.y1_.set(52.0);;
        i_7086 = 0;;
        'l1: while (i_7086 < n_7091) {
            'c1: {
                u_7087 = ((self.g_TT_6314.get() * (0.35 + (self.f_hs_901_1(i_7086) * 0.2))) + self.f_hs_901_0(((i_7086 as f64) * 3.7)));;
                k_7088 = i64f(m::floor(u_7087));;
                u_7087 = (u_7087 - (k_7088 as f64));;
                if (self.f_hs_901_0((((i_7086 as f64) * 1.3) + ((k_7088 as f64) * 2.9))) > (0.3 + (E_7085 * 0.4))) {
                    break 'c1;
                }
                x_7089 = (((16.0 + (self.f_hs_901_1(((i_7086 * 5) + k_7088)) * 17.0)) + (m::sin(((u_7087 * 8.0) + (i_7086 as f64))) * 1.5)) + ((w_7092 * u_7087) * 14.0));;
                y_7090 = (45.0 - (u_7087 * 19.0));;
                self.f_px_616_0(x_7089, y_7090, (if (u_7087 < 0.5) { [255.0, 240.0, 160.0] } else { [255.0, 156.0, 64.0] }), (1.0 - (u_7087 * 0.5)));
            }
            i_7086 = i_7086 + 1;
        }
        self.f_noClip_19();
        if (q_7084 < 2.6) {
            i_2_9945 = 0;;
            'l2: while (i_2_9945 < 26) {
                'c2: {
                    u_3_9947 = (((q_7084 - 0.15) - (self.f_hs_901_1(i_2_9945) * 0.7)) / (0.9 + (self.f_hs_901_1((i_2_9945 * 2)) * 0.9)));;
                    if ((u_3_9947 < 0.0) || (u_3_9947 > 1.0)) {
                        break 'c2;
                    }
                    x_3_9950 = ((24.0 + ((self.f_hs_901_0(((i_2_9945 as f64) * 3.1)) - 0.5) * 18.0)) + (((self.f_hs_901_0(((i_2_9945 as f64) * 4.7)) - 0.4) * 26.0) * u_3_9947));;
                    y_3_9952 = ((45.0 - (((self.f_hs_901_0(((i_2_9945 as f64) * 5.9)) * 22.0) + 9.0) * u_3_9947)) + ((15.0 * u_3_9947) * u_3_9947));;
                    if ((y_3_9952 < (self.f_archTop_962_0(self.f_clamp_2_1(self.f_rn_900(x_3_9950), 9.0, ((41 - 1) as f64))) as f64)) || (((x_3_9950 < 9.0) || (x_3_9950 >= 41.0)) && (y_3_9952 < 53.0))) {
                        break 'c2;
                    }
                    self.f_gp_905_1(x_3_9950, y_3_9952, ((if ((i_2_9945 % 4) != 0) { 1 } else { 2 }) as f64), 1.0, &(if (u_3_9947 < 0.55) { Arr::of(vec![255.0, 244.0, 176.0]) } else { Arr::of(vec![255.0, 148.0, 64.0]) }), (1.0 - ((u_3_9947 * u_3_9947) * 0.6)));
                }
                i_2_9945 = i_2_9945 + 1;
            }
        }
    }

    fn f_kettle_975(&self, E_7093: f64) {
        let mut b_7094: f64 = f64::NAN;
        let mut sw_7095: f64 = f64::NAN;
        let mut X_7096: f64 = f64::NAN;
        let mut c_7097: Arr<f64> = <Arr<f64>>::u();
        let mut h_7098: Arr<f64> = <Arr<f64>>::u();
        let mut d_7099: Arr<f64> = <Arr<f64>>::u();
        let mut ir_7100: Arr<f64> = <Arr<f64>>::u();
        let mut i_7101: i64 = 0;
        let mut u_7102: f64 = f64::NAN;
        let mut a_7103: f64 = f64::NAN;
        let mut k_7104: f64 = f64::NAN;
        b_7094 = self.g_G_6318.r().bend_.get();
        sw_7095 = ((m::sin((self.g_TT_6314.get() * 1.5)) * (0.25 + (m::abs(b_7094) * 1.3))) + (b_7094 * 0.9));
        X_7096 = (26.0 + self.f_rn_900(sw_7095));
        k_7104 = self.f_rn_900((sw_7095 * 0.5));
        self.f_near_968(24, 36);
        ir_7100 = self.f_A_969([92.0, 88.0, 120.0]);;
        self.f_hl_618_0(10.0, 28.0, 19.0, &ir_7100, f64::NAN);
        self.f_hl_618_0(10.0, 29.0, 19.0, &self.f_A_969([68.0, 63.0, 92.0]), f64::NAN);
        self.f_line_624_0(12, 36, 19, 30, &ir_7100, f64::NAN);
        self.f_vl_619_0((26.0 + k_7104), 30.0, 2.0, &ir_7100, f64::NAN);
        c_7097 = self.f_C_1_2(&Arr::of(vec![224.0, 124.0, 72.0]));;
        h_7098 = self.f_C_1_2(&Arr::of(vec![255.0, 204.0, 152.0]));;
        d_7099 = self.f_C_1_2(&Arr::of(vec![168.0, 68.0, 72.0]));;
        self.f_hl_618_0((X_7096 - 3.0), 31.0, 7.0, &ir_7100, f64::NAN);
        self.f_vl_619_0((X_7096 - 4.0), 32.0, 2.0, &ir_7100, f64::NAN);
        self.f_vl_619_0((X_7096 + 4.0), 32.0, 2.0, &ir_7100, f64::NAN);
        self.f_rect_617(X_7096, 32.0, 1.0, 1.0, &h_7098, f64::NAN);
        self.f_hl_618_0((X_7096 - 2.0), 33.0, 5.0, &d_7099, f64::NAN);
        self.f_hl_618_0((X_7096 - 3.0), 34.0, 7.0, &h_7098, f64::NAN);
        self.f_hl_618_0((X_7096 - 4.0), 35.0, 9.0, &c_7097, f64::NAN);
        self.f_rect_617((X_7096 - 5.0), 36.0, 11.0, 2.0, &c_7097, f64::NAN);
        self.f_hl_618_0((X_7096 - 4.0), 39.0, 9.0, &d_7099, f64::NAN);
        self.f_hl_618_0((X_7096 - 5.0), 38.0, 11.0, &self.f_mix_4(&c_7097, &d_7099, 0.5), f64::NAN);
        self.f_rect_617((X_7096 - 4.0), 35.0, 2.0, 3.0, &h_7098, f64::NAN);
        self.f_vl_619_0((X_7096 + 5.0), 36.0, 2.0, &d_7099, f64::NAN);
        self.f_px_616_1((X_7096 + 4.0), 35.0, &d_7099, f64::NAN);
        self.f_hl_618_0((X_7096 - 3.0), 40.0, 7.0, &d_7099, f64::NAN);
        self.f_rect_617((X_7096 - 7.0), 35.0, 2.0, 2.0, &c_7097, f64::NAN);
        self.f_rect_617((X_7096 - 9.0), 33.0, 2.0, 2.0, &c_7097, f64::NAN);
        self.f_px_616_1((X_7096 - 9.0), 33.0, &h_7098, f64::NAN);
        self.f_px_616_1((X_7096 - 8.0), 35.0, &c_7097, f64::NAN);
        i_7101 = 0;;
        'l1: while (i_7101 < 9) {
            u_7102 = (((self.g_TT_6314.get() * 0.42) + ((i_7101 as f64) / 9.0)) % 1.0);;
            a_7103 = (((m::min(1.0, (u_7102 * 5.0)) * (1.0 - u_7102)) * 0.75) * self.f_clamp_2_3((E_7093 * 1.2), 0.3, 1));;
            self.f_gp_905_1(((((X_7096 - 10.0) - (u_7102 * 3.0)) + (m::sin(((self.g_TT_6314.get() * 1.6) + (u_7102 * 7.0))) * 1.1)) + ((b_7094 * u_7102) * 7.0)), (32.0 - (u_7102 * 9.0)), ((if (u_7102 > 0.35) { 2 } else { 1 }) as f64), ((if (u_7102 > 0.6) { 2 } else { 1 }) as f64), &Arr::of(vec![255.0, 255.0, 255.0]), a_7103);
            i_7101 = i_7101 + 1;
        }
    }

    fn f_grate_973(&self) {
        self.f_near_968(24, 54);
    }

    fn f_fire_972(&self) {
        let mut q_7072: f64 = f64::NAN;
        let mut s_7073: f64 = f64::NAN;
        let mut E_7074: f64 = f64::NAN;
        let mut i_7075: i64 = 0;
        let mut x_7076: i64 = 0;
        let mut u_7078: f64 = f64::NAN;
        let mut c1_7080: Arr<f64> = <Arr<f64>>::u();
        let mut c2_7081: Arr<f64> = <Arr<f64>>::u();
        let mut n_7082: f64 = f64::NAN;
        let mut g_7083: Ta<f64> = <Ta<f64>>::u();
        let mut i_2_9941: i64 = 0;
        let mut x_3_9943: i64 = 0;
        q_7072 = self.f_pile_970();
        s_7073 = (if (q_7072 < 0.35) { self.f_sm_904_4(q_7072, 0, 0.35) } else { (1.0 - self.f_sm_904_2(q_7072, 9, 24)) });
        E_7074 = (self.g_G_6318.r().size_.get() * ((1.0 + (0.45 * (if (q_7072 < 0.5) { self.f_sm_904_0(q_7072, 0.1, 0.5) } else { (1.0 - self.f_sm_904_1(q_7072, 0.8, 5)) }))) - ((0.14 * self.f_sm_904_2(q_7072, 5, 9)) * (1.0 - self.f_sm_904_2(q_7072, 14, 24)))));
        g_7083 = self.g_G_6318.r().g_.get();
        { let t0 = self.g_G_6318.get(); let t1 = Arr::<[f64; 3]>::of(vec![self.f_C_1_0([240.0, 88.0, 44.0]), self.f_C_1_0([255.0, 148.0, 48.0]), self.f_C_1_0([255.0, 212.0, 84.0]), self.f_C_1_0([255.0, 251.0, 212.0])]); t0.FC_.set(t1); };
        self.g_clip_6.x0_.set(9.0);;
        self.g_clip_6.x1_.set(41.0);;
        self.g_clip_6.y0_.set(27.0);;
        self.g_clip_6.y1_.set(53.0);;
        self.f_lite_907(25, 47.0, 23.0, 24, (0.26 + (0.2 * E_7074)), 1.0, 0.34, 0.12);
        self.f_near_968(24, 44);
        i_7075 = 0;;
        'l1: while (i_7075 < 2) {
            x_7076 = (if (i_7075 != 0) { 37 } else { 12 });;
            self.f_rect_617((x_7076 as f64), 42.0, 1.0, 10.0, &self.f_A_969([84.0, 72.0, 108.0]), f64::NAN);
            self.f_rect_617(((x_7076 - 1) as f64), 41.0, 3.0, 2.0, &self.f_A_969([252.0, 216.0, 128.0]), f64::NAN);
            i_7075 = i_7075 + 1;
        }
        self.f_flames_971((E_7074 * 1.05), 50, 27.0, 0.0);
        c1_7080 = self.f_C_1_2(&Arr::of(vec![140.0, 76.0, 84.0]));;
        c2_7081 = self.f_C_1_2(&Arr::of(vec![108.0, 60.0, 80.0]));;
        n_7082 = (0.5 + (0.5 * m::sin((self.g_TT_6314.get() * 1.1))));;
        self.f_lb_906(11.0, 48.0, 27.0, 49.0, &c2_7081, 1.0, 3.0);
        self.f_lb_906(22.0, 49.0, 38.0, 47.0, &c1_7080, 1.0, 3.0);
        self.f_hl_618_0(24.0, 48.0, 12.0, &Arr::of(vec![255.0, 140.0, 60.0]), (0.45 + (0.3 * n_7082)));
        self.f_hl_618_0(13.0, 50.0, 12.0, &Arr::of(vec![255.0, 108.0, 48.0]), (0.7 - (0.3 * n_7082)));
        self.f_lb_906((15.0 - (s_7073 * 1.4)), (45.0 + (s_7073 * 2.6)), (31.0 + (s_7073 * 2.0)), (43.5 + (s_7073 * 3.0)), &c1_7080, 1.0, 3.0);
        self.f_lb_906((17.0 - s_7073), (46.4 + (s_7073 * 2.4)), (29.0 + (s_7073 * 2.0)), (45.0 + (s_7073 * 2.8)), &self.f_C_1_2(&Arr::of(vec![255.0, 160.0, 64.0])), 1.0, 1.0);
        self.f_rect_617(self.f_rn_900((31.0 + (s_7073 * 2.0))), self.f_rn_900((43.5 + (s_7073 * 3.0))), 2.0, 3.0, &self.f_C_1_2(&Arr::of(vec![240.0, 180.0, 128.0])), f64::NAN);
        self.f_flames_971((E_7074 * 0.5), 52, 42.0, 0.18);
        i_2_9941 = 0;;
        'l2: while (i_2_9941 < 15) {
            x_3_9943 = (10 + (i_2_9941 * 2));;
            u_7078 = (0.5 + (0.5 * m::sin(((self.g_TT_6314.get() * (0.8 + (self.f_hs_901_1(i_2_9941) * 0.9))) + ((i_2_9941 as f64) * 2.3)))));;
            self.f_rect_617((x_3_9943 as f64), ((51 - (if (self.f_hs_901_1((i_2_9941 * 3)) > 0.5) { 1 } else { 0 })) as f64), 2.0, 2.0, &(if (u_7078 > 0.6) { Arr::of(vec![255.0, 192.0, 80.0]) } else { (if (u_7078 > 0.25) { Arr::of(vec![255.0, 124.0, 52.0]) } else { Arr::of(vec![200.0, 72.0, 56.0]) }) }), f64::NAN);
            i_2_9941 = i_2_9941 + 1;
        }
        self.f_noClip_19();
        self.f_sparks_974(q_7072, E_7074);
        self.f_kettle_975(E_7074);
        self.f_grate_973();
    }

    fn f_gear_977(&self) {
        let mut x_7118: i64 = 0;
        let mut y_7119: i64 = 0;
        let mut c_7120: Arr<f64> = <Arr<f64>>::u();
        let mut d_7121: Arr<f64> = <Arr<f64>>::u();
        let mut w_7122: i64 = 0;
        let mut k_7123: i64 = 0;
        let mut c_2_9967: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9968: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9969: i64 = 0;
        let mut w_3_9971: Arr<f64> = <Arr<f64>>::u();
        let mut k_2_9972: i64 = 0;
        self.f_near_968(51, 34);
        c_7120 = self.f_A_969([240.0, 196.0, 104.0]);;
        d_7121 = self.f_A_969([200.0, 140.0, 92.0]);;
        x_7118 = 0;;
        'l1: while (x_7118 < 2) {
            w_7122 = (46 + (x_7118 * 4));;
            self.f_rect_617((w_7122 as f64), 17.0, 2.0, 36.0, &c_7120, f64::NAN);
            self.f_vl_619_0(((w_7122 + 1) as f64), 18.0, 35.0, &d_7121, f64::NAN);
            self.f_px_616_1(((w_7122 + (if (x_7118 != 0) { 1 } else { 0 })) as f64), 16.0, &c_7120, f64::NAN);
            self.f_px_616_1(((w_7122 + (if (x_7118 != 0) { 2 } else { (-1) })) as f64), 15.0, &c_7120, f64::NAN);
            self.f_hl_618_0((w_7122 as f64), 34.0, 2.0, &self.f_A_969([192.0, 80.0, 92.0]), f64::NAN);
            self.f_hl_618_0((w_7122 as f64), 37.0, 2.0, &self.f_A_969([192.0, 80.0, 92.0]), f64::NAN);
            x_7118 = x_7118 + 1;
        }
        self.f_near_968(56, 28);
        c_2_9967 = self.f_A_969([168.0, 92.0, 96.0]);;
        d_2_9968 = self.f_A_969([252.0, 228.0, 188.0]);;
        w_3_9971 = self.f_A_969([208.0, 160.0, 124.0]);;
        y_7119 = 19;;
        'l2: while (y_7119 < 32) {
            x_2_9969 = 52;;
            'l3: while (x_2_9969 < 59) {
                'c3: {
                    k_7123 = (y_7119 - 19).min((31 - y_7119));;
                    k_2_9972 = (if (k_7123 < 1) { 2 } else { (if (k_7123 < 2) { 1 } else { 0 }) });;
                    if (((x_2_9969 - 52) < k_2_9972) || ((58 - x_2_9969) < k_2_9972)) {
                        break 'c3;
                    }
                    self.f_px_616_1((x_2_9969 as f64), (y_7119 as f64), &(if ((((((y_7119 == 19) || (y_7119 == 31)) || ((x_2_9969 - 52) == k_2_9972)) || ((58 - x_2_9969) == k_2_9972)) || (y_7119 == 23)) || (y_7119 == 28)) { c_2_9967.clone() } else { (if (((x_2_9969 + y_7119) % 2) != 0) { d_2_9968.clone() } else { w_3_9971.clone() }) }), f64::NAN);
                }
                x_2_9969 = x_2_9969 + 1;
            }
            y_7119 = y_7119 + 1;
        }
        self.f_vl_619_0(55.0, 32.0, 5.0, &c_2_9967, f64::NAN);
        self.f_vl_619_0(55.0, 16.0, 3.0, &self.f_A_969([160.0, 108.0, 116.0]), f64::NAN);
    }

    fn f_patches_983(&self) {
        let mut g_7159: Ta<f64> = <Ta<f64>>::u();
        let mut a_7160: f64 = f64::NAN;
        let mut z_7161: i64 = 0;
        let mut x_7162: i64 = 0;
        let mut y_7163: i64 = 0;
        let mut u_7164: f64 = f64::NAN;
        let mut v_7165: i64 = 0;
        let mut i_7166: i64 = 0;
        let mut f_7167: Ta<u8> = <Ta<u8>>::u();
        let mut c_7168: Arr<f64> = <Arr<f64>>::u();
        let mut sl_7169: f64 = f64::NAN;
        let mut fl_7170: f64 = f64::NAN;
        let mut q_7171: f64 = f64::NAN;
        let mut u_2_9988: f64 = f64::NAN;
        g_7159 = self.g_G_6318.r().g_.get();
        a_7160 = ((((g_7159.get(0) * (0.27 + (0.2 * self.g_G_6318.r().du_.get()))) * (1.0 - (self.g_G_6318.r().ni_.get() * 0.45))) * (1.0 - (self.g_G_6318.r().tw_.get() * 0.75))) + (g_7159.get(6) * 0.05));
        f_7167 = self.g_fb_5.clone();
        c_7168 = self.g_G_6318.r().bm_.get();
        sl_7169 = (((-2.2) + (self.g_G_6318.r().du_.get() * 3.0)) + (self.g_G_6318.r().ni_.get() * 1.4));
        fl_7170 = (self.g_G_6318.r().fl_.get() * 0.8);
        if (self.g_G_6318.r().pw_.get() > 0.02) {
            a_7160 = (a_7160 * ((1.0 - self.g_G_6318.r().pw_.get()) + (self.g_G_6318.r().pw_.get() * (0.25 + (1.1 * self.f_sm_904_0(m::sin((self.g_ST_6317.r().dr_.get() * 0.28)), (-0.3), 0.4))))));;
        }
        if ((a_7160 + fl_7170) < 0.02) {
            return;
        }
        y_7163 = 56;;
        'l1: while (y_7163 < 64) {
            'c1: {
                z_7161 = (y_7163 - 55);;
                v_7165 = (if ((z_7161 == 3) || (z_7161 == 6)) { 0 } else { 1 });;
                if !(v_7165 != 0) {
                    break 'c1;
                }
                x_7162 = 40;;
                'l2: while (x_7162 < 128) {
                    'c2: {
                        u_7164 = ((((((x_7162 - 92) as f64) / (1.0 + ((z_7161 as f64) * 0.035))) + 92.0) - ((z_7161 as f64) * sl_7169)) - (4.0 * (1.0 - self.g_G_6318.r().du_.get())));;
                        q_7171 = (if (((((u_7164 > 62.0) && (u_7164 < 75.6)) || ((u_7164 > 77.0) && (u_7164 < 90.6))) || ((u_7164 > 93.0) && (u_7164 < 106.6))) || ((u_7164 > 108.0) && (u_7164 < 122.0))) { a_7160 } else { 0.0 });;
                        if (fl_7170 > 0.01) {
                            u_2_9988 = (((((x_7162 - 92) as f64) / (1.0 + ((z_7161 as f64) * 0.05))) + 92.0) + ((z_7161 as f64) * 1.2));;
                            if (((((u_2_9988 > 62.0) && (u_2_9988 < 75.6)) || ((u_2_9988 > 77.0) && (u_2_9988 < 90.6))) || ((u_2_9988 > 93.0) && (u_2_9988 < 106.6))) || ((u_2_9988 > 108.0) && (u_2_9988 < 122.0))) {
                                q_7171 = (q_7171 + fl_7170);;
                            }
                        }
                        if (((g_7159.get(13) > 0.4) && (g_7159.get(0) > 0.4)) && ((m::sin(((((x_7162 as f64) * 0.4) + ((y_7163 as f64) * 1.7)) + (self.g_TT_6314.get() * 2.4))) + m::sin((((x_7162 as f64) * 0.17) - (self.g_TT_6314.get() * 1.7)))) > 0.9)) {
                            q_7171 = (q_7171 * 0.45);;
                        }
                        if (q_7171 <= 0.0) {
                            break 'c2;
                        }
                        i_7166 = (((y_7163 * 128) + x_7162) * 3);;
                        f_7167.set(i_7166, m::min(255.0, ((f_7167.geti(i_7166) as f64) * (1.0 + ((q_7171 * c_7168.get(0)) / 255.0)))));;
                        f_7167.set((i_7166 + 1), m::min(255.0, ((f_7167.geti((i_7166 + 1)) as f64) * (1.0 + ((q_7171 * c_7168.get(1)) / 255.0)))));;
                        f_7167.set((i_7166 + 2), m::min(255.0, ((f_7167.geti((i_7166 + 2)) as f64) * (1.0 + ((q_7171 * c_7168.get(2)) / 255.0)))));;
                    }
                    x_7162 = x_7162 + 1;
                }
            }
            y_7163 = y_7163 + 1;
        }
    }

    fn f_glowFloor_984(&self) {
        let mut a_7172: f64 = f64::NAN;
        let mut x_7173: i64 = 0;
        let mut y_7174: i64 = 0;
        let mut q_7175: f64 = f64::NAN;
        let mut i_7176: i64 = 0;
        let mut f_7177: Ta<u8> = <Ta<u8>>::u();
        let mut y_2_9992: i64 = 0;
        let mut x_3_9994: i64 = 0;
        let mut q_3_9996: f64 = f64::NAN;
        let mut i_3_9998: i64 = 0;
        a_7172 = self.g_G_6318.r().fire_.get();
        f_7177 = self.g_fb_5.clone();
        if (a_7172 < 0.1) {
            return;
        }
        y_7174 = 53;;
        'l1: while (y_7174 < 64) {
            x_7173 = 0;;
            'l2: while (x_7173 < 92) {
                'c2: {
                    q_7175 = (self.f_vn_903_0(((((x_7173 - 24) as f64) / (5.0 + (((y_7174 - 53) as f64) * 0.8))) + 40.0), ((self.g_TT_6314.get() * 0.7) + ((y_7174 as f64) * 0.05))) - 0.45);;
                    q_7175 = (q_7175 * ((a_7172 * 0.75) * (1.0 - (((x_7173 - 26).abs() as f64) / 68.0))));;
                    if (q_7175 <= 0.0) {
                        break 'c2;
                    }
                    i_7176 = (((y_7174 * 128) + x_7173) * 3);;
                    f_7177.set(i_7176, m::min(255.0, ((f_7177.geti(i_7176) as f64) * (1.0 + q_7175))));;
                    f_7177.set((i_7176 + 1), m::min(255.0, ((f_7177.geti((i_7176 + 1)) as f64) * (1.0 + (q_7175 * 0.62)))));;
                    f_7177.set((i_7176 + 2), m::min(255.0, ((f_7177.geti((i_7176 + 2)) as f64) * (1.0 + (q_7175 * 0.25)))));;
                }
                x_7173 = x_7173 + 1;
            }
            y_7174 = y_7174 + 1;
        }
        y_2_9992 = 0;;
        'l3: while (y_2_9992 < 3) {
            x_3_9994 = 0;;
            'l4: while (x_3_9994 < 128) {
                'c4: {
                    q_3_9996 = ((((self.f_vn_903_0(((x_3_9994 as f64) / 11.0), ((self.g_TT_6314.get() * 0.6) + 9.0)) - 0.3) * a_7172) * 0.6) * (1.0 - ((x_3_9994 as f64) / 140.0)));;
                    if (q_3_9996 <= 0.0) {
                        break 'c4;
                    }
                    i_3_9998 = (((y_2_9992 * 128) + x_3_9994) * 3);;
                    f_7177.set(i_3_9998, m::min(255.0, ((f_7177.geti(i_3_9998) as f64) * (1.0 + q_3_9996))));;
                    f_7177.set((i_3_9998 + 1), m::min(255.0, ((f_7177.geti((i_3_9998 + 1)) as f64) * (1.0 + (q_3_9996 * 0.5)))));;
                }
                x_3_9994 = x_3_9994 + 1;
            }
            y_2_9992 = y_2_9992 + 1;
        }
    }

    fn f_pail_982(&self) {
        let mut g_7151: Ta<f64> = <Ta<f64>>::u();
        let mut r_7152: f64 = f64::NAN;
        let mut c_7153: Arr<f64> = <Arr<f64>>::u();
        let mut i_7154: i64 = 0;
        let mut u_7155: f64 = f64::NAN;
        let mut k_7156: f64 = f64::NAN;
        let mut x_7157: f64 = f64::NAN;
        let mut w_7158: f64 = f64::NAN;
        let mut k_3_9978: f64 = f64::NAN;
        let mut i_3_9980: i64 = 0;
        let mut u_2_9981: f64 = f64::NAN;
        let mut u_3_9982: f64 = f64::NAN;
        g_7151 = self.g_G_6318.r().g_.get();
        r_7152 = self.f_clamp_2_0(((g_7151.get(1) * 1.1) + (g_7151.get(15) * 0.4)), 0, 1);
        w_7158 = self.g_ST_6317.r().pud_.get();
        if (w_7158 > 0.04) {
            k_7156 = (w_7158 * 11.0);;
            i_7154 = 0;;
            'l1: while (i_7154 < 3) {
                self.f_hl_618_0(self.f_rn_900((55.0 - (k_7156 * vg(&([0.7, 1.0, 0.75]), i_7154)))), ((60 + i_7154) as f64), self.f_rn_900((k_7156 * vg(&([1.5, 2.1, 1.4]), i_7154))), &(if (i_7154 != 0) { self.f_mix_4(&self.g_G_6318.r().lr_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35) } else { self.f_mix_4(&self.g_G_6318.r().lr_.get(), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5) }), 0.62);
                i_7154 = i_7154 + 1;
            }
            self.f_lite_907(51, 61.0, k_7156, 2, ((self.g_G_6318.r().fire_.get() * 0.4) * w_7158), 1.0, 0.55, 0.2);
        }
        self.f_near_968(54, 56);
        c_7153 = self.f_A_969([92.0, 140.0, 208.0]);;
        self.f_rect_617(51.0, 54.0, 8.0, 7.0, &c_7153, f64::NAN);
        self.f_hl_618_0(52.0, 61.0, 6.0, &self.f_A_969([68.0, 104.0, 168.0]), f64::NAN);
        self.f_vl_619_0(51.0, 54.0, 6.0, &self.f_A_969([144.0, 184.0, 236.0]), f64::NAN);
        self.f_vl_619_0(52.0, 55.0, 5.0, &self.f_A_969([144.0, 184.0, 236.0]), f64::NAN);
        self.f_hl_618_0(50.0, 53.0, 10.0, &self.f_A_969([208.0, 228.0, 252.0]), f64::NAN);
        self.f_hl_618_0(51.0, 53.0, 8.0, &(if (r_7152 > 0.3) { self.f_mix_4(&self.g_G_6318.r().lr_.get(), &Arr::of(vec![200.0, 236.0, 255.0]), 0.5) } else { self.f_A_969([60.0, 92.0, 148.0]) }), f64::NAN);
        self.f_line_624_0(50, 54, 54, 57, &self.f_A_969([200.0, 208.0, 228.0]), f64::NAN);
        self.f_line_624_0(54, 57, 59, 54, &self.f_A_969([200.0, 208.0, 228.0]), f64::NAN);
        if (r_7152 > 0.1) {
            k_3_9978 = ((0.55 + (g_7151.get(2) * 0.8)) + (g_7151.get(11) * 0.35));;
            i_3_9980 = 0;;
            'l2: while (i_3_9980 < 2) {
                'c2: {
                    u_7155 = ((self.g_TT_6314.get() * k_3_9978) + ((i_3_9980 as f64) * 0.5));;
                    if ((i_3_9980 != 0) && (g_7151.get(2) < 0.4)) {
                        break 'c2;
                    }
                    u_7155 = (u_7155 - (i64f(m::floor(u_7155)) as f64));;
                    if (u_7155 < 0.3) {
                        self.f_gp_905_3(54, 3, 1.0, ((if (u_7155 > 0.15) { 2 } else { 1 }) as f64), &Arr::of(vec![232.0, 248.0, 255.0]), f64::NAN);
                    } else {
                        if (u_7155 < 0.75) {
                            u_2_9981 = ((u_7155 - 0.3) / 0.45);;
                            self.f_gp_905_0(54, (3.0 + ((48.0 * u_2_9981) * u_2_9981)), 1.0, 3.0, &Arr::of(vec![232.0, 248.0, 255.0]), f64::NAN);
                        } else {
                            u_3_9982 = ((u_7155 - 0.75) / 0.25);;
                            x_7157 = (m::sin((u_3_9982 * 3.141592653589793)) * 4.0);;
                            self.f_gp_905_1((53.0 - (u_3_9982 * 4.0)), (52.0 - x_7157), 1.0, 1.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                            self.f_gp_905_1((55.0 + (u_3_9982 * 4.0)), (52.0 - x_7157), 1.0, 1.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                            self.f_hl_618_0(53.0, 53.0, 3.0, &Arr::of(vec![255.0, 255.0, 255.0]), (1.0 - u_3_9982));
                        }
                    }
                }
                i_3_9980 = i_3_9980 + 1;
            }
        }
    }

    fn f_lamp_978(&self) {
        let mut l_7124: f64 = f64::NAN;
        let mut c_7125: Arr<f64> = <Arr<f64>>::u();
        let mut fk_7126: f64 = f64::NAN;
        let mut h_7127: f64 = f64::NAN;
        l_7124 = self.g_G_6318.r().lamp_.get();
        fk_7126 = (0.5 + ((0.5 * m::sin((self.g_TT_6314.get() * 2.1))) * m::sin((self.g_TT_6314.get() * 1.3))));
        self.f_near_968(67, 42);
        c_7125 = self.f_A_969([240.0, 184.0, 80.0]);;
        self.f_rect_617(65.0, 44.0, 5.0, 2.0, &c_7125, f64::NAN);
        self.f_hl_618_0(66.0, 43.0, 3.0, &self.f_A_969([200.0, 136.0, 72.0]), f64::NAN);
        self.f_rect_617(65.0, 40.0, 5.0, 3.0, &c_7125, f64::NAN);
        self.f_hl_618_0(65.0, 40.0, 5.0, &self.f_A_969([255.0, 240.0, 176.0]), f64::NAN);
        self.f_hl_618_0(66.0, 39.0, 3.0, &self.f_A_969([200.0, 136.0, 72.0]), f64::NAN);
        self.f_rect_617(65.0, 33.0, 5.0, 6.0, &Arr::of(vec![255.0, 244.0, 220.0]), (0.22 + (0.1 * l_7124)));
        self.f_vl_619_0(65.0, 34.0, 4.0, &Arr::of(vec![255.0, 255.0, 255.0]), 0.55);
        self.f_vl_619_0(69.0, 34.0, 4.0, &Arr::of(vec![255.0, 255.0, 255.0]), 0.35);
        self.f_rect_617(66.0, 30.0, 3.0, 3.0, &Arr::of(vec![255.0, 255.0, 255.0]), 0.22);
        if (l_7124 > 0.03) {
            h_7127 = (1.0 + self.f_rn_900((l_7124 * (2.2 + (fk_7126 * 0.8)))));;
            self.f_rect_617(66.0, (39.0 - h_7127), 3.0, h_7127, &Arr::of(vec![255.0, 176.0, 60.0]), m::min(1.0, (l_7124 * 2.0)));
            self.f_vl_619_0(67.0, (38.0 - h_7127), (h_7127 + 1.0), &Arr::of(vec![255.0, 244.0, 192.0]), m::min(1.0, (l_7124 * 2.0)));
            self.f_lite_907(67, 36.0, 13.0, 12, ((l_7124 * (0.5 + (0.06 * fk_7126))) * ((1.0 - ((0.55 * self.g_G_6318.r().g_.r().get(8)) * (1.0 - (0.6 * self.g_G_6318.r().ni_.get())))) - ((0.4 * self.g_G_6318.r().g_.r().get(9)) * (1.0 - self.g_G_6318.r().ni_.get())))), 1.0, 0.66, 0.26);
        }
    }

    fn f_at_980(&self, x_7140: f64, y_7141: f64, X_7137: f64, cs_7133: f64, sn_7134: f64) -> [f64; 2] {
        let mut x_7140 = x_7140;
        let mut y_7141 = y_7141;
        x_7140 = (x_7140 - 108.0);;
        y_7141 = (y_7141 - 61.0);;
        return [(((108.0 + X_7137) + (x_7140 * cs_7133)) - (y_7141 * sn_7134)), ((61.0 + (x_7140 * sn_7134)) + (y_7141 * cs_7133))];
    }

    fn f_bar_981(&self, x0_7142: f64, y0_7143: f64, x1_7144: f64, y1_7145: f64, q_7146: &Arr<f64>, w_7147: f64, v_7148: f64, X_7137: f64, cs_7133: f64, sn_7134: f64) {
        let mut a_7149: [f64; 2] = <[f64; 2]>::u();
        let mut b_7150: [f64; 2] = <[f64; 2]>::u();
        a_7149 = self.f_at_980(x0_7142, y0_7143, X_7137, cs_7133, sn_7134);
        b_7150 = self.f_at_980(x1_7144, y1_7145, X_7137, cs_7133, sn_7134);
        self.f_lb_906(a_7149[0], a_7149[1], b_7150[0], b_7150[1], &q_7146, w_7147, v_7148);
    }

    fn f_chair_979(&self) {
        let mut th_7128: f64 = f64::NAN;
        let mut c_7129: Arr<f64> = <Arr<f64>>::u();
        let mut d_7130: Arr<f64> = <Arr<f64>>::u();
        let mut h_7131: Arr<f64> = <Arr<f64>>::u();
        let mut cs_7133: f64 = f64::NAN;
        let mut sn_7134: f64 = f64::NAN;
        let mut i_7135: i64 = 0;
        let mut P_7136: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut X_7137: f64 = f64::NAN;
        let mut i_2_9975: i64 = 0;
        let mut i_3_9976: i64 = 0;
        th_7128 = self.g_G_6318.r().rock_.get();
        cs_7133 = m::cos(th_7128);
        sn_7134 = m::sin(th_7128);
        X_7137 = (th_7128 * 17.0);
        self.f_near_968(108, 50);
        i_7135 = 0;;
        'l1: while (i_7135 < 3) {
            self.g_LT_6407.r().set(i_7135, ((self.g_LT_6407.r().get(i_7135) * 0.8) + 0.2));;
            i_7135 = i_7135 + 1;
        }
        c_7129 = self.f_A_969([228.0, 88.0, 76.0]);;
        d_7130 = self.f_A_969([176.0, 60.0, 80.0]);;
        h_7131 = self.f_A_969([255.0, 148.0, 120.0]);;
        self.f_hl_618_0(97.0, 62.0, 25.0, &self.f_A_969([160.0, 108.0, 116.0]), 0.55);
        P_7136 = Arr::<[f64; 2]>::of(vec![[95.0, 58.4], [98.0, 60.0], [103.0, 61.0], [109.0, 61.2], [115.0, 60.4], [120.0, 58.6], [122.0, 57.0]]);;
        i_2_9975 = 0;;
        'l2: while (i_2_9975 < 6) {
            self.f_bar_981(P_7136.at(i_2_9975)[0], P_7136.at(i_2_9975)[1], P_7136.at((i_2_9975 + 1))[0], P_7136.at((i_2_9975 + 1))[1], &c_7129, 1.0, 2.0, X_7137, cs_7133, sn_7134);
            i_2_9975 = i_2_9975 + 1;
        }
        self.f_bar_981(102.0, 50.0, 101.0, 60.0, &d_7130, 2.0, f64::NAN, X_7137, cs_7133, sn_7134);
        self.f_bar_981(116.0, 50.0, 116.0, 59.0, &d_7130, 2.0, f64::NAN, X_7137, cs_7133, sn_7134);
        self.f_bar_981(102.0, 55.0, 114.0, 55.0, &d_7130, 1.0, f64::NAN, X_7137, cs_7133, sn_7134);
        i_3_9976 = 0;;
        'l3: while (i_3_9976 < 3) {
            self.f_bar_981((((113.4 - ((i_3_9976 * 0) as f64)) + (((1 - i_3_9976) as f64) * 0.9)) + 0.6), ((34 + (i_3_9976 * 5)) as f64), 119.0, ((34 + (i_3_9976 * 5)) as f64), &d_7130, 1.0, 2.0, X_7137, cs_7133, sn_7134);
            i_3_9976 = i_3_9976 + 1;
        }
        self.f_bar_981(112.0, 48.0, 115.0, 28.0, &c_7129, 2.0, f64::NAN, X_7137, cs_7133, sn_7134);
        self.f_bar_981(117.4, 49.0, 120.4, 28.0, &c_7129, 2.0, f64::NAN, X_7137, cs_7133, sn_7134);
        self.f_bar_981(114.0, 27.0, 121.0, 27.0, &h_7131, 1.0, 1.0, X_7137, cs_7133, sn_7134);
        self.f_bar_981(114.0, 28.0, 121.0, 28.0, &c_7129, 1.0, 3.0, X_7137, cs_7133, sn_7134);
        self.f_bar_981(101.0, 47.0, 113.0, 47.0, &self.f_A_969([244.0, 208.0, 132.0]), 1.0, 2.0, X_7137, cs_7133, sn_7134);
        self.f_bar_981(102.0, 47.0, 111.0, 47.0, &self.f_A_969([255.0, 240.0, 192.0]), 1.0, 1.0, X_7137, cs_7133, sn_7134);
        self.f_bar_981(100.0, 49.0, 117.0, 49.0, &c_7129, 1.0, 2.0, X_7137, cs_7133, sn_7134);
        self.f_bar_981(100.0, 49.0, 116.0, 49.0, &h_7131, 1.0, 1.0, X_7137, cs_7133, sn_7134);
        self.f_bar_981(102.0, 41.0, 102.0, 48.0, &d_7130, 1.0, f64::NAN, X_7137, cs_7133, sn_7134);
        self.f_bar_981(100.0, 40.0, 114.0, 40.0, &h_7131, 1.0, 1.0, X_7137, cs_7133, sn_7134);
        self.f_bar_981(100.0, 41.0, 114.0, 41.0, &c_7129, 1.0, 1.0, X_7137, cs_7133, sn_7134);
    }

    fn f_smoke_976(&self) {
        let mut g_7105: Ta<f64> = <Ta<f64>>::u();
        let mut a_7106: f64 = f64::NAN;
        let mut p_7107: f64 = f64::NAN;
        let mut n_7108: i64 = 0;
        let mut q_7109: f64 = f64::NAN;
        let mut x_7110: i64 = 0;
        let mut y_7111: i64 = 0;
        let mut u_7112: f64 = f64::NAN;
        let mut i_7113: i64 = 0;
        let mut k_7114: f64 = f64::NAN;
        let mut f_7115: Ta<u8> = <Ta<u8>>::u();
        let mut c_7116: Arr<f64> = <Arr<f64>>::u();
        let mut e_7117: f64 = f64::NAN;
        let mut a_2_9955: f64 = f64::NAN;
        let mut n_2_9956: i64 = 0;
        let mut x_3_9959: f64 = f64::NAN;
        let mut u_3_9961: f64 = f64::NAN;
        let mut k_2_9962: f64 = f64::NAN;
        let mut k_4_9964: i64 = 0;
        let mut i_3_9966: i64 = 0;
        g_7105 = self.g_G_6318.r().g_.get();
        a_7106 = g_7105.get(11);
        p_7107 = (self.g_TT_6314.get() / 8.5);
        n_7108 = i64f(m::floor(p_7107));
        q_7109 = ((p_7107 - (n_7108 as f64)) * 8.5);
        f_7115 = self.g_fb_5.clone();
        c_7116 = self.f_mix_4(&self.f_mix_4(&Arr::of(vec![200.0, 204.0, 220.0]), &Arr::of(vec![140.0, 136.0, 168.0]), self.g_G_6318.r().ni_.get()), &Arr::of(vec![224.0, 160.0, 128.0]), 0.2);
        e_7117 = ((a_7106 * self.f_sm_904_0(q_7109, 0.6, 2.2)) * (1.0 - self.f_sm_904_1(q_7109, 4.4, 8)));
        if (e_7117 > 0.03) {
            y_7111 = 8;;
            'l1: while (y_7111 < 36) {
                x_7110 = 5;;
                'l2: while (x_7110 < 60) {
                    'c2: {
                        u_7112 = ((1.0 - m::sq(((((x_7110 - 24) as f64) - (q_7109 * 2.4)) / (11.0 + (q_7109 * 2.6))))) - m::sq(((((y_7111 - 31) as f64) + (q_7109 * 2.6)) / (4.5 + (q_7109 * 1.5)))));;
                        if (u_7112 < (-0.4)) {
                            break 'c2;
                        }
                        k_7114 = self.f_clamp_2_0(((u_7112 * 0.9) + ((self.f_vn_903_0((((x_7110 as f64) / 6.0) - (q_7109 * 0.5)), ((((y_7111 as f64) / 4.5) + (q_7109 * 0.8)) + ((n_7108 * 9) as f64))) - 0.5) * 1.7)), 0, 1);;
                        k_2_9962 = ((((i64f(m::ceil((k_7114 * 4.0))) as f64) / 4.0) * 0.62) * e_7117);;
                        if (k_2_9962 < 0.04) {
                            break 'c2;
                        }
                        i_7113 = (((y_7111 * 128) + x_7110) * 3);;
                        { let t0 = i_7113; let t1 = f_7115.geti(t0); let t2 = ((t1 as f64) + ((c_7116.get(0) - (f_7115.geti(i_7113) as f64)) * k_2_9962)); f_7115.set(t0, t2);  };
                        { let t3 = (i_7113 + 1); let t4 = f_7115.geti(t3); let t5 = ((t4 as f64) + ((c_7116.get(1) - (f_7115.geti((i_7113 + 1)) as f64)) * k_2_9962)); f_7115.set(t3, t5);  };
                        { let t6 = (i_7113 + 2); let t7 = f_7115.geti(t6); let t8 = ((t7 as f64) + ((c_7116.get(2) - (f_7115.geti((i_7113 + 2)) as f64)) * k_2_9962)); f_7115.set(t6, t8);  };
                    }
                    x_7110 = x_7110 + 1;
                }
                y_7111 = y_7111 + 1;
            }
        }
        a_2_9955 = g_7105.get(3);;
        if (a_2_9955 > 0.1) {
            i_3_9966 = 0;;
            'l3: while (i_3_9966 < 3) {
                'c3: {
                    u_3_9961 = ((self.g_TT_6314.get() * 0.55) + ((i_3_9966 as f64) * 0.37));;
                    k_4_9964 = i64f(m::floor(u_3_9961));;
                    u_3_9961 = (u_3_9961 - (k_4_9964 as f64));;
                    if (self.f_hs_901_0((((i_3_9966 * 3) as f64) + ((k_4_9964 as f64) * 1.7))) > (a_2_9955 * 0.8)) {
                        break 'c3;
                    }
                    x_3_9959 = (17.0 + (self.f_hs_901_0(((i_3_9966 as f64) + ((k_4_9964 as f64) * 2.3))) * 14.0));;
                    if (u_3_9961 < 0.25) {
                        self.f_gp_905_1(x_3_9959, (((27 + 1) as f64) + (((17.0 * u_3_9961) * u_3_9961) * 16.0)), 2.0, 2.0, &Arr::of(vec![255.0, 255.0, 255.0]), f64::NAN);
                    } else {
                        n_2_9956 = 0;;
                        'l4: while (n_2_9956 < 4) {
                            self.f_gp_905_1((x_3_9959 + (((n_2_9956 as f64) - 1.5) * (1.0 + (u_3_9961 * 2.0)))), (46.0 - ((u_3_9961 - 0.25) * ((12 + (n_2_9956 * 3)) as f64))), 2.0, 1.0, &Arr::of(vec![255.0, 255.0, 255.0]), (0.7 * (1.0 - u_3_9961)));
                            n_2_9956 = n_2_9956 + 1;
                        }
                    }
                }
                i_3_9966 = i_3_9966 + 1;
            }
        }
    }

    fn f_anon_992(&self, c_7193: &R<S7>, o_7194: &R<S0>) {
        let mut k_7195: R<S9> = <R<S9>>::u();
        let mut st_7196: R<S6> = <R<S6>>::u();
        k_7195 = self.f_wk_88(&c_7193, &o_7194);
        st_7196 = c_7193.st_.r().fcab_.get();
        self.g_FIRST_6316.set(!st_7196.clone().some());;
        if self.g_FIRST_6316.get() {
            st_7196 = { let t0 = c_7193.st_.get(); let t1 = self.f_newState_985(); t0.fcab_.set(t1.clone()); t1 };;
        }
        self.g_ST_6317.set(st_7196.clone());;
        self.g_TT_6314.set(k_7195.t_.get());;
        self.g_DT_6315.set(k_7195.dt_.get());;
        if !self.g_MT_6322.get().some() {
            self.f_maps_913();
            self.f_fir0_939();
        }
        self.f_ease_988({ let t2 = self.g_KEY_6425.dg(o_7194.page_.get()); if t2.some() { t2 } else { (if k_7195.storm_.get() { Sym(85) } else { (if k_7195.snow_.get() { Sym(80) } else { (if k_7195.rain_.get() { Sym(84) } else { (if (o_7194.wind_.get() >= 19.0) { Sym(89) } else { (if k_7195.cloudy_.get() { Sym(81) } else { Sym(69) }) }) }) }) }) } }, (if (o_7194.tod_.get() == Sym(135)) { 2 } else { (if (o_7194.tod_.get() == Sym(136)) { 1 } else { 0 }) }));
        self.f_outside_990();
        self.f_onGlass_991();
        if !self.g_ROOM_6393.get().some() {
            self.g_ROOM_6393.set(self.f_capture_965(963));;
        }
        self.f_toneBlit_967(&self.g_ROOM_6393.get());
        self.f_fire_972();
        self.f_gear_977();
        self.f_patches_983();
        self.f_glowFloor_984();
        self.f_pail_982();
        self.f_lamp_978();
        self.f_chair_979();
        self.f_smoke_976();
    }

    fn f___frame_995(&self, op_7198: f64, t_7199: f64, dt_7200: f64, tod_7201: Sym, wx_7202: Sym, wind_7203: f64, page_7204: Sym, haze_7205: f64, lights_7206: bool, k_7207: f64, tt_7208: f64, p_7209: f64) {
        let mut o_7210: R<S0> = <R<S0>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_994();
        }
        if (op_7198 == 9.0) {
            self.f_anon_611();
            self.g___c_310.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), fcab_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_7210 = R::new(S0 { tod_: Cell::new(tod_7201), wx_: Cell::new(wx_7202), wind_: Cell::new(wind_7203), haze_: Cell::new(haze_7205), lights_: Cell::new(lights_7206), future_: Cell::new(wx_7202), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7204) });
        self.g___c_310.t_.set(t_7199);;
        self.g___c_310.dt_.set(dt_7200);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_992(&self.g___c_310, &o_7210);
        self.f_noClip_19();
    }

    fn f_anon_902(&self) {
        let l_g_NT_6284 = self.g_NT_6284.sl();
        self.g_ni_6285.set(0.0);;
        'l1: while (self.g_ni_6285.get() < 65536.0) {
            { let t0 = self.g_ni_6285.get(); let t1 = self.f_hs_901_0(((self.g_ni_6285.get() * 0.731) + 2.2)); l_g_NT_6284.setf(t0, t1); };
            self.g_ni_6285.set(self.g_ni_6285.get() + 1.0);
        }
    }

    fn call0(&self, f_: u16) {
        match f_ {
            902 => { self.f_anon_902(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_986(&self) -> R<S13> {
        return R::new(S13 { x_: Cell::new(200.5), in__: Cell::new(0.0), p_: Cell::new(f64::NAN), on_: Cell::new(false) });
    }

    fn f_anon_987(&self, i_7178: f64) -> R<S13> {
        return { let t0: f64 = self.f_hs_901_0((i_7178 * 2.9)); let t1: f64 = (62.0 + (self.f_hs_901_0(i_7178) * 57.0)); let t2: bool = false; R::new(S13 { x_: Cell::new(t1), in__: Cell::new(f64::NAN), p_: Cell::new(t0), on_: Cell::new(t2) }) };
    }

    fn call1(&self, f_: u16, a0_: f64) -> R<S13> {
        match f_ {
            986 => self.f_anon_986(),
            987 => self.f_anon_987(a0_),
            _ => undef_fn(f_),
        }
    }

    fn f_hyp_961(&self, a_6998: f64, b_6999: f64) -> f64 {
        return m::sqrt(((a_6998 * a_6998) + (b_6999 * b_6999)));
    }

    fn f_stones_960(&self, x0_6977: f64, y0_6978: f64, x1_6979: i64, y1_6980: i64, sd_6981: i64, lo_6982: i64) {
        let mut x_6983: f64 = f64::NAN;
        let mut y_6984: f64 = f64::NAN;
        let mut i_6985: i64 = 0;
        let mut j_6986: i64 = 0;
        let mut a_6987: i64 = 0;
        let mut b_6988: i64 = 0;
        let mut d_6989: f64 = f64::NAN;
        let mut d1_6990: f64 = f64::NAN;
        let mut d2_6991: f64 = f64::NAN;
        let mut k_6992: f64 = f64::NAN;
        let mut r_6993: f64 = f64::NAN;
        let mut c_6994: f64 = f64::NAN;
        let mut e_6995: f64 = f64::NAN;
        let mut X_6996: f64 = f64::NAN;
        let mut Y_6997: f64 = f64::NAN;
        let mut r_3_9891: Arr<f64> = <Arr<f64>>::u();
        y_6984 = y0_6978;;
        'l1: while (y_6984 < (y1_6980 as f64)) {
            x_6983 = x0_6977;;
            'l2: while (x_6983 < (x1_6979 as f64)) {
                'c2: {
                    d1_6990 = { let a_ = 99.0; d2_6991 = a_; a_ };;
                    j_6986 = (-1);;
                    'l3: while (j_6986 < 2) {
                        i_6985 = (-1);;
                        'l4: while (i_6985 < 2) {
                            b_6988 = (i64f(m::floor(((y_6984 - y0_6978) / 5.4))) + j_6986);;
                            a_6987 = (i64f(m::floor((((x_6983 - x0_6977) + (((i32i(b_6988) & i32i(1)) * 4) as f64)) / 8.0))) + i_6985);;
                            r_6993 = (((sd_6981 as f64) + ((a_6987 as f64) * 7.3)) + ((b_6988 as f64) * 19.1));;
                            X_6996 = ((((((a_6987 as f64) + 0.5) + ((self.f_hs_901_0(r_6993) - 0.5) * 0.55)) * 8.0) - (((i32i(b_6988) & i32i(1)) * 4) as f64)) + x0_6977);;
                            Y_6997 = (((((b_6988 as f64) + 0.5) + ((self.f_hs_901_0((r_6993 + 3.3)) - 0.5) * 0.4)) * 5.4) + y0_6978);;
                            e_6995 = ((m::max((m::abs((x_6983 - X_6996)) * 0.62), (m::abs((y_6984 - Y_6997)) * 0.95)) * 0.6) + (self.f_hyp_961((x_6983 - X_6996), ((y_6984 - Y_6997) * 1.4)) * 0.36));;
                            if (e_6995 < d1_6990) {
                                d2_6991 = d1_6990;;
                                d1_6990 = e_6995;;
                                k_6992 = r_6993;;
                                c_6994 = Y_6997;;
                            } else {
                                if (e_6995 < d2_6991) {
                                    d2_6991 = e_6995;;
                                }
                            }
                            i_6985 = i_6985 + 1;
                        }
                        j_6986 = j_6986 + 1;
                    }
                    if ((d2_6991 - d1_6990) < 0.62) {
                        break 'c2;
                    }
                    r_3_9891 = self.g_STO_6395.clone().get(i64f(m::floor((self.f_hs_901_0((k_6992 + 8.8)) * 5.0))));;
                    if (lo_6982 != 0) {
                        r_3_9891 = self.f_mix_4(&r_3_9891, &Arr::of(vec![170.0, 176.0, 204.0]), 0.5);;
                    }
                    d_6989 = (y_6984 - c_6994);;
                    self.f_px_616_1(x_6983, y_6984, &(if (d_6989 < (-1.2)) { self.f_mix_4(&r_3_9891, &Arr::of(vec![255.0, 255.0, 255.0]), (if (lo_6982 != 0) { 0.13 } else { 0.25 })) } else { (if (d_6989 > 1.3) { self.f_mix_4(&r_3_9891, &Arr::of(vec![112.0, 120.0, 164.0]), (if (lo_6982 != 0) { 0.1 } else { 0.26 })) } else { r_3_9891.clone() }) }), f64::NAN);
                }
                x_6983 = x_6983 + 1.0;
            }
            y_6984 = y_6984 + 1.0;
        }
    }

    fn f_archTop_962_1(&self, x_7000: f64) -> f64 {
        let mut u_7001: f64 = f64::NAN;
        u_7001 = (((x_7000 + 0.5) - 25.0) / 16.0);
        return ((27 + i64f(m::round((5.0 * m::pow(m::abs(u_7001), 3.0))))) as f64);
    }

    fn f_hole_630(&self, x_4209: f64, y_4210: f64) {
        self.f_px_616_0(x_4209, y_4210, [255.0, 0.0, 254.0], f64::NAN);
    }

    fn f_paintRoom_963(&self) {
        let mut x_7002: f64 = f64::NAN;
        let mut y_7003: i64 = 0;
        let mut i_7004: i64 = 0;
        let mut c_7005: Arr<f64> = <Arr<f64>>::u();
        let mut r_7006: i64 = 0;
        let mut i_2_9896: i64 = 0;
        let mut i_3_9897: i64 = 0;
        let mut i_4_9898: i64 = 0;
        let mut y_3_9900: i64 = 0;
        let mut y_4_9901: i64 = 0;
        let mut y_5_9902: f64 = f64::NAN;
        let mut y_6_9903: i64 = 0;
        let mut y_7_9904: i64 = 0;
        let mut y_8_9905: i64 = 0;
        let mut x_3_9907: i64 = 0;
        let mut x_4_9908: i64 = 0;
        let mut x_5_9909: i64 = 0;
        let mut x_6_9910: i64 = 0;
        let mut x_7_9911: i64 = 0;
        let mut x_8_9912: i64 = 0;
        let mut x_9_9913: i64 = 0;
        let mut r_3_9915: i64 = 0;
        i_7004 = 0;;
        'l1: while (i_7004 < 11) {
            y_7003 = (1 + (i_7004 * 5));;
            self.f_rect_617(0.0, (y_7003 as f64), 128.0, 5.0, &(if ((i_7004 % 2) != 0) { Arr::of(vec![228.0, 164.0, 128.0]) } else { Arr::of(vec![220.0, 156.0, 124.0]) }), f64::NAN);
            self.f_hl_618_0(0.0, (y_7003 as f64), 128.0, &Arr::of(vec![240.0, 188.0, 148.0]), f64::NAN);
            self.f_hl_618_0(0.0, ((y_7003 + 4) as f64), 128.0, &Arr::of(vec![184.0, 124.0, 112.0]), f64::NAN);
            i_7004 = i_7004 + 1;
        }
        i_2_9896 = 0;;
        'l2: while (i_2_9896 < 26) {
            x_7002 = (self.f_hs_901_0(((i_2_9896 as f64) * 3.3)) * 128.0);;
            y_3_9900 = ((1 + (i64f(m::floor((self.f_hs_901_0(((i_2_9896 as f64) * 1.9)) * 11.0))) * 5)) + 2);;
            self.f_hl_618_0((i64f(m::floor(x_7002)) as f64), (y_3_9900 as f64), ((4 + i64f(m::floor((self.f_hs_901_1(i_2_9896) * 6.0)))) as f64), &Arr::of(vec![204.0, 140.0, 116.0]), f64::NAN);
            i_2_9896 = i_2_9896 + 1;
        }
        self.f_rect_617(0.0, 0.0, 128.0, 2.0, &Arr::of(vec![192.0, 132.0, 120.0]), f64::NAN);
        self.f_hl_618_0(0.0, 2.0, 128.0, &Arr::of(vec![160.0, 104.0, 108.0]), f64::NAN);
        self.f_rect_617(4.0, 0.0, 40.0, 55.0, &Arr::of(vec![136.0, 144.0, 180.0]), f64::NAN);
        self.f_stones_960(4.0, 0.0, 44, 20, 3, 1);
        self.f_stones_960(4.0, 23.0, 44, 53, 71, 0);
        self.f_vl_619_0(43.0, 0.0, 20.0, &Arr::of(vec![140.0, 148.0, 184.0]), f64::NAN);
        self.f_vl_619_0(43.0, 23.0, 30.0, &Arr::of(vec![124.0, 132.0, 172.0]), f64::NAN);
        self.f_rect_617(2.0, 20.0, 44.0, 3.0, &Arr::of(vec![232.0, 176.0, 120.0]), f64::NAN);
        self.f_hl_618_0(2.0, 20.0, 44.0, &Arr::of(vec![252.0, 212.0, 160.0]), f64::NAN);
        self.f_hl_618_0(2.0, 22.0, 44.0, &Arr::of(vec![184.0, 124.0, 104.0]), f64::NAN);
        self.f_hl_618_0(4.0, 23.0, 40.0, &Arr::of(vec![120.0, 128.0, 164.0]), f64::NAN);
        self.f_rect_617(8.0, 15.0, 4.0, 5.0, &Arr::of(vec![192.0, 196.0, 220.0]), f64::NAN);
        self.f_hl_618_0(8.0, 15.0, 4.0, &Arr::of(vec![212.0, 216.0, 236.0]), f64::NAN);
        self.f_px_616_0(12.0, 16.0, [192.0, 196.0, 220.0], f64::NAN);
        self.f_px_616_0(12.0, 18.0, [192.0, 196.0, 220.0], f64::NAN);
        self.f_px_616_0(13.0, 17.0, [192.0, 196.0, 220.0], f64::NAN);
        self.f_rect_617(33.0, 16.0, 2.0, 4.0, &Arr::of(vec![200.0, 152.0, 164.0]), f64::NAN);
        self.f_rect_617(35.0, 15.0, 2.0, 5.0, &Arr::of(vec![168.0, 180.0, 204.0]), f64::NAN);
        self.f_rect_617(37.0, 16.0, 3.0, 4.0, &Arr::of(vec![208.0, 176.0, 164.0]), f64::NAN);
        x_3_9907 = (9 - 2);;
        'l3: while (x_3_9907 < (41 + 2)) {
            y_4_9901 = (if ((x_3_9907 < 9) || (x_3_9907 >= 41)) { 36 } else { (self.f_archTop_962_0((x_3_9907 as f64)) - 2) });;
            if ((x_3_9907 >= 9) && (x_3_9907 < 41)) {
                self.f_vl_619_0((x_3_9907 as f64), (y_4_9901 as f64), 2.0, &(if ((x_3_9907 % 5) == 0) { Arr::of(vec![160.0, 164.0, 196.0]) } else { Arr::of(vec![204.0, 208.0, 228.0]) }), f64::NAN);
            }
            x_3_9907 = x_3_9907 + 1;
        }
        x_4_9908 = 9;;
        'l4: while (x_4_9908 < 41) {
            y_5_9902 = self.f_archTop_962_1((x_4_9908 as f64));;
            self.f_vl_619_0((x_4_9908 as f64), y_5_9902, (52.0 - y_5_9902), &Arr::of(vec![108.0, 72.0, 96.0]), f64::NAN);
            self.f_vl_619_0((x_4_9908 as f64), y_5_9902, 1.0, &Arr::of(vec![84.0, 56.0, 80.0]), f64::NAN);
            if ((x_4_9908 < (9 + 2)) || (x_4_9908 > (41 - 3))) {
                self.f_vl_619_0((x_4_9908 as f64), y_5_9902, (52.0 - y_5_9902), &Arr::of(vec![128.0, 88.0, 108.0]), f64::NAN);
            }
            x_4_9908 = x_4_9908 + 1;
        }
        y_6_9903 = 33;;
        'l5: while (y_6_9903 < 48) {
            x_5_9909 = ((9 + 2) + (if ((y_6_9903 % 8) == 1) { 3 } else { 0 }));;
            'l6: while (x_5_9909 < (41 - 3)) {
                self.f_hl_618_0((x_5_9909 as f64), (y_6_9903 as f64), 5.0, &Arr::of(vec![124.0, 84.0, 108.0]), f64::NAN);
                x_5_9909 = (x_5_9909 + 7);;
            }
            y_6_9903 = (y_6_9903 + 4);;
        }
        self.f_rect_617(0.0, 53.0, 48.0, 4.0, &Arr::of(vec![180.0, 184.0, 208.0]), f64::NAN);
        self.f_hl_618_0(0.0, 53.0, 48.0, &Arr::of(vec![208.0, 212.0, 228.0]), f64::NAN);
        self.f_hl_618_0(0.0, 56.0, 48.0, &Arr::of(vec![140.0, 144.0, 176.0]), f64::NAN);
        self.f_vl_619_0(17.0, 54.0, 2.0, &Arr::of(vec![160.0, 164.0, 192.0]), f64::NAN);
        self.f_vl_619_0(35.0, 54.0, 2.0, &Arr::of(vec![160.0, 164.0, 192.0]), f64::NAN);
        self.f_rect_617(60.0, 48.0, 68.0, 8.0, &Arr::of(vec![168.0, 112.0, 112.0]), f64::NAN);
        x_6_9910 = 61;;
        'l7: while (x_6_9910 < 126) {
            'c7: {
                i_3_9897 = (2 + i64f(m::floor((self.f_hs_901_0(((x_6_9910 as f64) * 1.7)) * 2.0))));;
                r_7006 = (4 + i64f(m::floor((self.f_hs_901_0(((x_6_9910 as f64) * 2.9)) * 3.0))));;
                c_7005 = self.g_BKS_6396.clone().get(i64f(m::floor((self.f_hs_901_0(((x_6_9910 as f64) * 5.3)) * 8.0))));;
                if (self.f_hs_901_0(((x_6_9910 as f64) * 7.7)) < 0.1) {
                    x_6_9910 = (x_6_9910 + 3);;
                    break 'c7;
                }
                self.f_rect_617((x_6_9910 as f64), ((55 - r_7006) as f64), (i_3_9897 as f64), (r_7006 as f64), &c_7005, f64::NAN);
                if (i_3_9897 > 2) {
                    self.f_hl_618_0((x_6_9910 as f64), ((57 - r_7006) as f64), (i_3_9897 as f64), &self.f_mix_4(&c_7005, &Arr::of(vec![255.0, 240.0, 208.0]), 0.5), f64::NAN);
                }
                self.f_vl_619_0((((x_6_9910 + i_3_9897) - 1) as f64), ((55 - r_7006) as f64), (r_7006 as f64), &self.f_mix_4(&c_7005, &Arr::of(vec![128.0, 80.0, 112.0]), 0.22), f64::NAN);
                x_6_9910 = (x_6_9910 + i_3_9897);;
            }
        }
        self.f_hl_618_0(60.0, 55.0, 68.0, &Arr::of(vec![224.0, 160.0, 124.0]), f64::NAN);
        self.f_vl_619_0(60.0, 48.0, 8.0, &Arr::of(vec![224.0, 160.0, 124.0]), f64::NAN);
        self.f_rect_617(0.0, 57.0, 128.0, 7.0, &Arr::of(vec![224.0, 164.0, 132.0]), f64::NAN);
        self.f_rect_617(48.0, 56.0, 80.0, 8.0, &Arr::of(vec![224.0, 164.0, 132.0]), f64::NAN);
        self.f_hl_618_0(48.0, 56.0, 80.0, &Arr::of(vec![192.0, 132.0, 116.0]), f64::NAN);
        self.f_hl_618_0(0.0, 59.0, 128.0, &Arr::of(vec![208.0, 148.0, 120.0]), f64::NAN);
        self.f_hl_618_0(0.0, 62.0, 128.0, &Arr::of(vec![208.0, 148.0, 120.0]), f64::NAN);
        i_4_9898 = 0;;
        'l8: while (i_4_9898 < 12) {
            self.f_vl_619_0((((6 + (i_4_9898 * 11)) + ((i_4_9898 % 3) * 3)) as f64), ((if ((i_4_9898 % 2) != 0) { 60 } else { 57 }) as f64), 2.0, &Arr::of(vec![204.0, 144.0, 120.0]), f64::NAN);
            i_4_9898 = i_4_9898 + 1;
        }
        y_7_9904 = 58;;
        'l9: while (y_7_9904 < 64) {
            x_7_9911 = (63 - (y_7_9904 - 58));;
            r_3_9915 = (118 + (y_7_9904 - 58));;
            self.f_hl_618_0((x_7_9911 as f64), (y_7_9904 as f64), ((r_3_9915 - x_7_9911) as f64), &(if (y_7_9904 == 58) { Arr::of(vec![255.0, 240.0, 212.0]) } else { (if (y_7_9904 == 59) { Arr::of(vec![224.0, 120.0, 104.0]) } else { Arr::of(vec![92.0, 172.0, 176.0]) }) }), f64::NAN);
            self.f_hl_618_0((x_7_9911 as f64), (y_7_9904 as f64), 2.0, &Arr::of(vec![255.0, 240.0, 212.0]), f64::NAN);
            self.f_hl_618_0(((r_3_9915 - 2) as f64), (y_7_9904 as f64), 2.0, &Arr::of(vec![255.0, 240.0, 212.0]), f64::NAN);
            y_7_9904 = y_7_9904 + 1;
        }
        x_8_9912 = 66;;
        'l10: while (x_8_9912 < 116) {
            self.f_hl_618_0((x_8_9912 as f64), 61.0, 4.0, &Arr::of(vec![164.0, 220.0, 208.0]), f64::NAN);
            self.f_hl_618_0(((x_8_9912 + 1) as f64), 62.0, 2.0, &Arr::of(vec![255.0, 240.0, 212.0]), f64::NAN);
            x_8_9912 = (x_8_9912 + 8);;
        }
        self.f_rect_617(59.0, 2.0, 66.0, 46.0, &Arr::of(vec![76.0, 156.0, 148.0]), f64::NAN);
        self.f_hl_618_0(59.0, 2.0, 66.0, &Arr::of(vec![128.0, 204.0, 184.0]), f64::NAN);
        self.f_vl_619_0(59.0, 2.0, 45.0, &Arr::of(vec![128.0, 204.0, 184.0]), f64::NAN);
        self.f_vl_619_0(124.0, 3.0, 44.0, &Arr::of(vec![52.0, 120.0, 124.0]), f64::NAN);
        self.f_rect_617(61.0, 4.0, 62.0, 43.0, &Arr::of(vec![52.0, 120.0, 124.0]), f64::NAN);
        y_8_9905 = 5;;
        'l11: while (y_8_9905 < 46) {
            x_9_9913 = 62;;
            'l12: while (x_9_9913 < 122) {
                self.f_hole_630((x_9_9913 as f64), (y_8_9905 as f64));
                x_9_9913 = x_9_9913 + 1;
            }
            y_8_9905 = y_8_9905 + 1;
        }
        self.f_rect_617(91.0, 5.0, 2.0, 41.0, &Arr::of(vec![76.0, 156.0, 148.0]), f64::NAN);
        self.f_vl_619_0(91.0, 5.0, 41.0, &Arr::of(vec![128.0, 204.0, 184.0]), f64::NAN);
        self.f_vl_619_0(76.0, 5.0, 41.0, &Arr::of(vec![100.0, 176.0, 164.0]), f64::NAN);
        self.f_vl_619_0(107.0, 5.0, 41.0, &Arr::of(vec![100.0, 176.0, 164.0]), f64::NAN);
        Arr::of([18.0, 32.0].to_vec()).for_each(|b0_: f64, b1_: i64| { let mut q_7007: f64 = b0_;         self.f_hl_618_0(62.0, q_7007, 60.0, &Arr::of(vec![100.0, 176.0, 164.0]), f64::NAN);
        self.f_rect_617(75.0, (q_7007 - 1.0), 3.0, 3.0, &Arr::of(vec![100.0, 176.0, 164.0]), f64::NAN);
        self.f_rect_617(106.0, (q_7007 - 1.0), 3.0, 3.0, &Arr::of(vec![100.0, 176.0, 164.0]), f64::NAN);
        self.f_rect_617(90.0, (q_7007 - 1.0), 4.0, 3.0, &Arr::of(vec![100.0, 176.0, 164.0]), f64::NAN);
 });
        self.f_vl_619_0(91.0, 5.0, 41.0, &Arr::of(vec![128.0, 204.0, 184.0]), f64::NAN);
        self.f_rect_617(57.0, 46.0, 70.0, 2.0, &Arr::of(vec![255.0, 240.0, 216.0]), f64::NAN);
        self.f_hl_618_0(57.0, 47.0, 70.0, &Arr::of(vec![216.0, 176.0, 160.0]), f64::NAN);
    }

    fn call2(&self, f_: u16) {
        match f_ {
            963 => { self.f_paintRoom_963(); },
            _ => undef_fn(f_),
        }
    }
}
