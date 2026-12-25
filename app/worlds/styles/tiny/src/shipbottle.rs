// Converted from the JS world "shipbottle" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("shipbottle.bin");
static BLOBS: [&[u8]; 27] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/02c022db16.bin"), include_bytes!("blobs/5a0cac2d23.bin"), include_bytes!("blobs/6989c0bb0a.bin"), include_bytes!("blobs/9fadb4edf8.bin"), include_bytes!("blobs/976dfc5baf.bin"), include_bytes!("blobs/b9f13e11a0.bin"), include_bytes!("blobs/12a449e7a5.bin"), include_bytes!("blobs/a14999f7a0.bin"), include_bytes!("blobs/a2479c009d.bin"), include_bytes!("blobs/b51a8a6c29.bin"), include_bytes!("blobs/74eeaf8ee2.bin"), include_bytes!("blobs/d01913c714.bin"), include_bytes!("blobs/66a68f3808.bin"), include_bytes!("blobs/36598300be.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("comet", 800.0, 6.0).night().ok(|q| !q.day),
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
    shipb_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), shipb_: Ld::ld(r) } } }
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
    t_: Cell<f64>,
    sc_: Cell<f64>,
    hr_: Cell<f64>,
    ch_: Cell<f64>,
    hc_: Cell<f64>,
    w_: JC<Ta<f64>>,
    w0_: JC<Ta<f64>>,
    h_: JC<Ta<f64>>,
    h0_: JC<Ta<f64>>,
    L_: JC<R<S13>>,
    sail_: JC<Arr<f64>>,
    wp_: Cell<f64>,
    wf_: Cell<f64>,
    dr_: Cell<f64>,
    rp_: Cell<f64>,
    fp_: Cell<f64>,
    hy_: Cell<f64>,
    tl_: Cell<f64>,
    lamp_: Cell<f64>,
    dl_: Cell<f64>,
    bow_: Cell<f64>,
    wet_: Cell<f64>,
    spl_: Cell<f64>,
    sy_: Cell<f64>,
    was_: Cell<f64>,
    wx_: Cell<f64>,
    wd_: Cell<f64>,
    wy_: Cell<f64>,
    wt_: Cell<f64>,
    blow_: Cell<bool>,
    fa_: Cell<f64>,
    fx_: Cell<f64>,
    fy_: Cell<f64>,
    hd_: Cell<f64>,
    hv_: Cell<f64>,
    goal_: Cell<f64>,
    tt_: Cell<f64>,
    cx_: Cell<f64>,
    sl_: Cell<f64>,
    sg_: Cell<f64>,
    sh_: Cell<f64>,
    gt_: Cell<f64>,
    cn_: Cell<f64>,
    cv_: Cell<f64>,
    thw_: Cell<f64>,
    sfr_: JC<R<S14>>,
    hb_: Cell<f64>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { t_: Ld::ld(r), sc_: Ld::ld(r), hr_: Ld::ld(r), ch_: Ld::ld(r), hc_: Ld::ld(r), w_: Ld::ld(r), w0_: Ld::ld(r), h_: Ld::ld(r), h0_: Ld::ld(r), L_: Ld::ld(r), sail_: Ld::ld(r), wp_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), rp_: Ld::ld(r), fp_: Ld::ld(r), hy_: Ld::ld(r), tl_: Ld::ld(r), lamp_: Ld::ld(r), dl_: Ld::ld(r), bow_: Ld::ld(r), wet_: Ld::ld(r), spl_: Ld::ld(r), sy_: Ld::ld(r), was_: Ld::ld(r), wx_: Ld::ld(r), wd_: Ld::ld(r), wy_: Ld::ld(r), wt_: Ld::ld(r), blow_: Ld::ld(r), fa_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), hd_: Ld::ld(r), hv_: Ld::ld(r), goal_: Ld::ld(r), tt_: Ld::ld(r), cx_: Ld::ld(r), sl_: Ld::ld(r), sg_: Ld::ld(r), sh_: Ld::ld(r), gt_: Ld::ld(r), cn_: Ld::ld(r), cv_: Ld::ld(r), thw_: Ld::ld(r), sfr_: Ld::ld(r), hb_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S26>>,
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
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S13 {
    /// bl ms sp ra th am up sh rc oc fg cu wi fm fl sn ic hp wt hl fk sl mi fe
    d: [Cell<f64>; 24],
    x: Extra<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S13: [Sym; 24] = [Sym(177), Sym(184), Sym(176), Sym(186), Sym(183), Sym(174), Sym(196), Sym(175), Sym(179), Sym(180), Sym(185), Sym(181), Sym(182), Sym(178), Sym(197), Sym(190), Sym(191), Sym(192), Sym(195), Sym(187), Sym(189), Sym(188), Sym(194), Sym(193)];
#[inline] fn K_S13_(k: Sym) -> Option<usize> { match k.0 { 177 => Some(0), 184 => Some(1), 176 => Some(2), 186 => Some(3), 183 => Some(4), 174 => Some(5), 196 => Some(6), 175 => Some(7), 179 => Some(8), 180 => Some(9), 185 => Some(10), 181 => Some(11), 182 => Some(12), 178 => Some(13), 197 => Some(14), 190 => Some(15), 191 => Some(16), 192 => Some(17), 195 => Some(18), 187 => Some(19), 189 => Some(20), 188 => Some(21), 194 => Some(22), 193 => Some(23), _ => None } }
impl S13 {
    fn dg(&self, k: Sym) -> f64 { match K_S13_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S13_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S14 {
    m_: JC<R<S22>>,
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
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S15 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S16 {
    /// day dusk night
    d: [JC<R<S15>>; 3],
    x: Extra<R<S15>>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 3] = [Sym(130), Sym(131), Sym(132)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 130 => Some(0), 131 => Some(1), 132 => Some(2), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> R<S15> { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S15>) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S18 {
    /// am sh sp bl fm rc oc cu wi th ms fg ra hl sl fk sn ic hp fe mi wt up fl
    d: [JC<Arr<f64>>; 24],
    x: Extra<Arr<f64>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 24] = [Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 174 => Some(0), 175 => Some(1), 176 => Some(2), 177 => Some(3), 178 => Some(4), 179 => Some(5), 180 => Some(6), 181 => Some(7), 182 => Some(8), 183 => Some(9), 184 => Some(10), 185 => Some(11), 186 => Some(12), 187 => Some(13), 188 => Some(14), 189 => Some(15), 190 => Some(16), 191 => Some(17), 192 => Some(18), 193 => Some(19), 194 => Some(20), 195 => Some(21), 196 => Some(22), 197 => Some(23), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    /// am sh sp bl fm oc rc cu wi th ms fg ra hl sl fk sn ic hp fe mi wt up fl
    d: [Cell<[f64; 3]>; 24],
    x: Extra<[f64; 3]>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 24] = [Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(180), Sym(179), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196), Sym(197)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 174 => Some(0), 175 => Some(1), 176 => Some(2), 177 => Some(3), 178 => Some(4), 180 => Some(5), 179 => Some(6), 181 => Some(7), 182 => Some(8), 183 => Some(9), 184 => Some(10), 185 => Some(11), 186 => Some(12), 187 => Some(13), 188 => Some(14), 189 => Some(15), 190 => Some(16), 191 => Some(17), 192 => Some(18), 193 => Some(19), 194 => Some(20), 195 => Some(21), 196 => Some(22), 197 => Some(23), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
    c_: Cell<f64>,
    s_: Cell<f64>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { c_: Ld::ld(r), s_: Ld::ld(r) } } }
pub struct S21 {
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
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S22 {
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
    en_: JC<Arr<R<S23>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S23 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S24 {
    _0_: Cell<[f64; 3]>,
    _1_: Cell<[f64; 3]>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<f64>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S25 {
    _0_: Cell<f64>,
    _1_: Cell<f64>,
    _2_: Cell<f64>,
    _3_: Cell<f64>,
    _4_: Cell<[f64; 3]>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r), _3_: Ld::ld(r), _4_: Ld::ld(r) } } }
pub struct S26 {
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S11>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S16>,
    g_SKY_KEYS_85: Arr<R<S17>>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___c_310: R<S9>,
    g___skip_312: Cell<bool>,
    g___dur_313: Cell<f64>,
    g___evd_314: Arr<R<S10>>,
    g_DATA_3700: Arr<R<S4>>,
    g_MAPS_3705: Arr<R<S3>>,
    g_NZ_3706: Ta<f32>,
    g_C64_3707: Sym,
    g_RAMP_3709: Arr<Arr<[f64; 3]>>,
    g_GAP_3710: Arr<f64>,
    g_BLT_3711: Arr<f64>,
    g_PUL_3712: Arr<Arr<[f64; 2]>>,
    g_PG_5947: Arr<Sym>,
    g_TB_5949: Arr<Arr<Arr<[f64; 3]>>>,
    g_LV_5951: R<S18>,
    g_LT_5952: R<S19>,
    g_LK_5953: Arr<Sym>,
    g_SAILS_5954: Arr<[f64; 5]>,
    g_NZ_5958: Ta<f32>,
    g_RIM_5961: Ta<i32>,
    g_GLS_5962: Ta<f32>,
    g_GRN_5963: Ta<f32>,
    g_FERN_5964: Ta<f32>,
    g_MISTP_5965: JC<Arr<f64>>,
    g_SLAP_5966: Ta<f32>,
    g_INX0_5967: Ta<u8>,
    g_INX1_5968: Ta<u8>,
    g_ROOM_5969: Arr<Ta<u8>>,
    g_RL_5970: Ta<f32>,
    g_DESK_5971: Ta<i32>,
    g_ISC_5980: Arr<[f64; 3]>,
    g_ISLIT_5981: Arr<[f64; 3]>,
    g_ISL_5983: Ta<f32>,
    g_SB_5990: Ta<u8>,
    g_SHC_5992: Arr<[f64; 3]>,
    g_SHLIT_5993: Arr<[f64; 3]>,
    g_SHA_5994: Ta<f32>,
    g_ROWC_5997: Arr<f64>,
    g_MST_6006: Arr<[f64; 3]>,
    g_CU1_6011: Ta<f32>,
    g_CU2_6012: Ta<f32>,
    g_CUR_6013: Arr<Arr<f64>>,
    g_AMB_6015: Arr<Ta<f64>>,
    g_LIT_6016: Arr<Ta<f64>>,
    g_HW_6017: Ta<f64>,
    g_DC_6018: Ta<f64>,
    g_SHP_6019: Arr<f64>,
    g_ISP_6020: Arr<f64>,
    g_SF_6021: Ta<f64>,
    g_WHITE_6022: [f64; 3],
    g_CS_6038: Ta<f64>,
    g_BOWC_6043: Arr<[f64; 3]>,
    g_RCT_6049: Arr<f64>,
    g_RCB_6050: Arr<f64>,
    g_WHALE_6059: Arr<Sym>,
    g_FSH_6060: Arr<R<S24>>,
    g_ROT_6064: R<S20>,
    g_PT_6065: Arr<f64>,
    g_GPR_6074: Arr<[f64; 5]>,
    g_TIN_6076: NMap<[f64; 3]>,
    g_WARM_6089: Arr<f64>,
    g_RBK_6091: Cell<f64>,
    g_RB_6092: Ta<f32>,
    g_RMUL_6095: Ta<f64>,
    g_CW_6100: Ta<f64>,
    g_CV_6101: Ta<f64>,
    g_OUT_6104: Ta<u8>,
    g_SHD_6105: Arr<[f64; 2]>,
    g_HOUSE_6108: Arr<R<S25>>,
}
impl Core for W {
    const ID: &'static str = "shipbottle";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___c_310: Ld::ld(r), g___skip_312: Ld::ld(r), g___dur_313: Ld::ld(r), g___evd_314: Ld::ld(r), g_DATA_3700: Ld::ld(r), g_MAPS_3705: Ld::ld(r), g_NZ_3706: Ld::ld(r), g_C64_3707: Ld::ld(r), g_RAMP_3709: Ld::ld(r), g_GAP_3710: Ld::ld(r), g_BLT_3711: Ld::ld(r), g_PUL_3712: Ld::ld(r), g_PG_5947: Ld::ld(r), g_TB_5949: Ld::ld(r), g_LV_5951: Ld::ld(r), g_LT_5952: Ld::ld(r), g_LK_5953: Ld::ld(r), g_SAILS_5954: Ld::ld(r), g_NZ_5958: Ld::ld(r), g_RIM_5961: Ld::ld(r), g_GLS_5962: Ld::ld(r), g_GRN_5963: Ld::ld(r), g_FERN_5964: Ld::ld(r), g_MISTP_5965: Ld::ld(r), g_SLAP_5966: Ld::ld(r), g_INX0_5967: Ld::ld(r), g_INX1_5968: Ld::ld(r), g_ROOM_5969: Ld::ld(r), g_RL_5970: Ld::ld(r), g_DESK_5971: Ld::ld(r), g_ISC_5980: Ld::ld(r), g_ISLIT_5981: Ld::ld(r), g_ISL_5983: Ld::ld(r), g_SB_5990: Ld::ld(r), g_SHC_5992: Ld::ld(r), g_SHLIT_5993: Ld::ld(r), g_SHA_5994: Ld::ld(r), g_ROWC_5997: Ld::ld(r), g_MST_6006: Ld::ld(r), g_CU1_6011: Ld::ld(r), g_CU2_6012: Ld::ld(r), g_CUR_6013: Ld::ld(r), g_AMB_6015: Ld::ld(r), g_LIT_6016: Ld::ld(r), g_HW_6017: Ld::ld(r), g_DC_6018: Ld::ld(r), g_SHP_6019: Ld::ld(r), g_ISP_6020: Ld::ld(r), g_SF_6021: Ld::ld(r), g_WHITE_6022: Ld::ld(r), g_CS_6038: Ld::ld(r), g_BOWC_6043: Ld::ld(r), g_RCT_6049: Ld::ld(r), g_RCB_6050: Ld::ld(r), g_WHALE_6059: Ld::ld(r), g_FSH_6060: Ld::ld(r), g_ROT_6064: Ld::ld(r), g_PT_6065: Ld::ld(r), g_GPR_6074: Ld::ld(r), g_TIN_6076: Ld::ld(r), g_WARM_6089: Ld::ld(r), g_RBK_6091: Ld::ld(r), g_RB_6092: Ld::ld(r), g_RMUL_6095: Ld::ld(r), g_CW_6100: Ld::ld(r), g_CV_6101: Ld::ld(r), g_OUT_6104: Ld::ld(r), g_SHD_6105: Ld::ld(r), g_HOUSE_6108: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_312.get(), self.g___dur_313.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_986(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_985(&self) {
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

    fn f_open_592(&self, n_3750: f64) -> R<S3> {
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
        let mut k_2_8212: i64 = 0;
        let mut k_3_8213: i64 = 0;
        let mut k_4_8214: i64 = 0;
        let mut i_2_8215: i64 = 0;
        let mut i_3_8216: i64 = 0;
        let mut i_4_8217: i64 = 0;
        let mut p_2_8222: i64 = 0;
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
        i_2_8215 = 0;;
        'l2: while (i_2_8215 < self.st.len(s_3751)) {
            v_3757 = (i32i(i32i(i32i(v_3757) << (6 & 31))) | i32f(L_3752.get((self.st.char_at(s_3751, (i_2_8215 as f64)).0 as f64))));;
            k_3758 = (k_3758 + 6);;
            if (k_3758 >= 8) {
                k_3758 = (k_3758 - 8);;
                let _ = B_3756.push(((i32i((i32i(v_3757) >> (k_3758 & 31))) & i32i(255)) as f64));
                v_3757 = (i32i(v_3757) & i32i((i32i(i32i(1) << (k_3758 & 31)) - 1)));;
            }
            i_2_8215 = i_2_8215 + 1;
        }
        i_3_8216 = 0;;
        'l3: while (i_3_8216 < 4) {
            code_3760.set(((code_3760.get() * 256.0) + { let t0 = B_3756.get({ let o_ = at_3761.get(); at_3761.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8216 = i_3_8216 + 1;
        }
        y_3755 = 0;;
        'l4: while (y_3755 < 40) {
            x_3754 = 0;;
            'l5: while (x_3754 < 148) {
                'c5: {
                    i_4_8217 = ((y_3755 * 148) + x_3754);;
                    l_3766 = (if (x_3754 != 0) { (i_4_8217 - 1) } else { (-1) });;
                    u_3767 = (if (y_3755 != 0) { (i_4_8217 - 148) } else { (-1) });;
                    a_3769 = { let t1 = i_4_8217; let t2 = self.f_sym_594((((((if (l_3766 < 0) { 0 } else { A_3763.geti(l_3766) }) * 16) + ((if (u_3767 < 0) { 0 } else { A_3763.geti(u_3767) }) * 4)) + (if ((u_3767 < 0) || (x_3754 == (148 - 1))) { 0 } else { A_3763.geti((u_3767 + 1)) })) * 4), 2, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); A_3763.seti(t1, t2); t2 };;
                    if !(a_3769 != 0) {
                        if (l_3766 >= 0) {
                            H_3764.seti(i_4_8217, H_3764.geti(l_3766));;
                            U_3765.seti(i_4_8217, U_3765.geti(l_3766));;
                        }
                        break 'c5;
                    }
                    p_3768 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { H_3764.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { H_3764.geti(l_3766) } else { (i32i(((H_3764.geti(l_3766) + H_3764.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    k_2_8212 = (if ((l_3766 < 0) || (u_3767 < 0)) { 0 } else { 3.min((H_3764.geti(l_3766) - H_3764.geti(u_3767)).abs()) });;
                    { let t3 = i_4_8217; let t4 = self.f_sym_594((1024 + (((p_3768 * 4) + k_2_8212) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); H_3764.seti(t3, t4); };
                    k_3_8213 = (H_3764.geti(i_4_8217) - p_3768);;
                    k_4_8214 = (if (k_3_8213 < (-1)) { 0 } else { (if (k_3_8213 < 0) { 1 } else { (if (k_3_8213 == 0) { 2 } else { (if (k_3_8213 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8222 = (if ((l_3766 < 0) || !(A_3763.geti(l_3766) != 0)) { (if (u_3767 < 0) { 0 } else { U_3765.geti(u_3767) }) } else { (if ((u_3767 < 0) || !(A_3763.geti(u_3767) != 0)) { U_3765.geti(l_3766) } else { (i32i(((U_3765.geti(l_3766) + U_3765.geti(u_3767)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8217; let t6 = self.f_sym_594((4096 + (((p_2_8222 * 5) + k_4_8214) * 16)), 4, &P_3762, &rng_3759, &code_3760, &B_3756, &at_3761); U_3765.seti(t5, t6); };
                }
                x_3754 = x_3754 + 1;
            }
            y_3755 = y_3755 + 1;
        }
        return { let t7 = n_3750; let t8 = R::new(S3 { A_: JC::new(A_3763.clone()), H_: JC::new(H_3764.clone()), U_: JC::new(U_3765.clone()) }); self.g_MAPS_3705.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4014: i64 = 0;
        i_4014 = 0;
        'l1: while (i_4014 < 11) {
            let _ = self.f_open_592((i_4014 as f64));
            i_4014 = i_4014 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1424: &R<S0>, c_1425: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1424.clone()), tod_: Cell::new(o_1424.tod_.get()), day_: Cell::new((o_1424.tod_.get() == Sym(130))), dusk_: Cell::new((o_1424.tod_.get() == Sym(131))), night_: Cell::new((o_1424.tod_.get() == Sym(132))), wx_: Cell::new(o_1424.wx_.get()), wind_: Cell::new(o_1424.wind_.get()), haze_: Cell::new(o_1424.haze_.get()), lights_: Cell::new(o_1424.lights_.get()), rain_: Cell::new(((o_1424.wx_.get() == Sym(133)) || (o_1424.wx_.get() == Sym(134)))), snow_: Cell::new((o_1424.wx_.get() == Sym(135))), storm_: Cell::new((o_1424.wx_.get() == Sym(134))), clear_: Cell::new((o_1424.wx_.get() == Sym(136))), t_: Cell::new(c_1425.t_.get()), dt_: Cell::new({ let t0 = c_1425.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1424.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_366: i64, y_367: i64, w_368: i64, h_369: i64) {
        self.g_clip_6.x0_.set((0.max(x_366) as f64));;
        self.g_clip_6.y0_.set((0.max(y_367) as f64));;
        self.g_clip_6.x1_.set((128.min((x_366 + w_368)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_367 + h_369)) as f64));;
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

    fn f_C_1(&self, h_318: [f64; 3]) -> [f64; 3] {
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
        let mut c_2_7066: [f64; 3] = <[f64; 3]>::u();
        c_2_7066 = self.f_C_1(c_342);;
        r_343 = self.f_lin_9(c_2_7066[0]);
        g_344 = self.f_lin_9(c_2_7066[1]);
        b_345 = self.f_lin_9(c_2_7066[2]);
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
        let mut l_2_7067: f64 = f64::NAN;
        let mut m_2_7068: f64 = f64::NAN;
        let mut s_2_7069: f64 = f64::NAN;
        l_350 = ((L_349[0] + (0.3963377774 * L_349[1])) + (0.2158037573 * L_349[2]));
        m_351 = ((L_349[0] - (0.1055613458 * L_349[1])) - (0.0638541728 * L_349[2]));
        s_352 = ((L_349[0] - (0.0894841775 * L_349[1])) - (1.291485548 * L_349[2]));
        l_2_7067 = ((l_350 * l_350) * l_350);;
        m_2_7068 = ((m_351 * m_351) * m_351);;
        s_2_7069 = ((s_352 * s_352) * s_352);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_7067) - (3.3077115913 * m_2_7068)) + (0.2309699292 * s_2_7069))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_7067) + (2.6097574011 * m_2_7068)) - (0.3413193965 * s_2_7069))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_7067) - (0.7034186147 * m_2_7068)) + (1.707614701 * s_2_7069))) as f64)];
    }

    fn f_mixLab_14(&self, a_354: [f64; 3], b_355: [f64; 3], t_356: f64) -> [f64; 3] {
        let mut A_357: [f64; 3] = <[f64; 3]>::u();
        let mut B_358: [f64; 3] = <[f64; 3]>::u();
        A_357 = self.f_labOf_13(a_354);
        B_358 = self.f_labOf_13(b_355);
        return self.f_fromLab_12([(A_357[0] + ((B_358[0] - A_357[0]) * t_356)), (A_357[1] + ((B_358[1] - A_357[1]) * t_356)), (A_357[2] + ((B_358[2] - A_357[2]) * t_356))]);
    }

    fn f_skyAt_75(&self, el_718: f64) -> Arr<[f64; 3]> {
        let mut k_719: Arr<R<S17>> = <Arr<R<S17>>>::u();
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

    fn f_wk_88(&self, c_816: &R<S9>, o_817: &R<S0>) -> R<S12> {
        let mut s_818: R<S7> = <R<S7>>::u();
        let mut T_819: R<S15> = <R<S15>>::u();
        let mut dt_820: f64 = f64::NAN;
        let mut t_821: f64 = f64::NAN;
        let mut storm_822: bool = false;
        let mut kk_823: f64 = f64::NAN;
        let mut wf_824: f64 = f64::NAN;
        let mut el_825: f64 = f64::NAN;
        s_818 = c_816.st_.r().wk_.get();
        if !s_818.clone().some() {
            s_818 = { let t0 = c_816.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_817.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_817.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_817.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_819 = { let t2 = self.g_TOD_84.dg(o_817.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_820 = m::min(0.1, { let t3 = c_816.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_821 = c_816.t_.get();
        storm_822 = (o_817.wx_.get() == Sym(134));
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
        {  let t16 = self.f_clamp_2_0((s_818.sa_.get() + (dt_820 * (if (o_817.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_817.wx_.get() == Sym(133)) || storm_822) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_818.sa_.set(t16); };
        el_825 = s_818.el_.get();
        return { let t17: f64 = t_821; let t18: f64 = dt_820; let t19: R<S7> = s_818.clone(); let t20: f64 = el_825; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_825); let t22: f64 = self.f_clamp_2_0(((el_825 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_818.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_818.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_825 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_825) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_825 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_818.wind_.get(); let t29: f64 = wf_824; let t30: f64 = s_818.dr_.get(); let t31: f64 = s_818.sw_.get(); let t32: f64 = s_818.fl_.get(); let t33: Sym = o_817.wx_.get(); let t34: bool = ((o_817.wx_.get() == Sym(133)) || storm_822); let t35: bool = (o_817.wx_.get() == Sym(135)); let t36: bool = storm_822; let t37: bool = (o_817.wx_.get() != Sym(136)); let t38: bool = o_817.lights_.get(); let t39: f64 = o_817.haze_.get(); let t40: Sym = o_817.future_.get(); let t41: f64 = s_818.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_sceneOf_914(&self, o_6369: &R<S0>) -> i64 {
        let mut n_6370: i64 = 0;
        n_6370 = { let x_ = o_6369.page_.get(); self.g_PG_5947.index_by(|y| *y == x_) };
        return (if (n_6370 >= 0) { n_6370 } else { (if (o_6369.wx_.get() == Sym(134)) { 11 } else { (if (o_6369.wx_.get() == Sym(135)) { 9 } else { (if (o_6369.wx_.get() == Sym(133)) { 5 } else { (if (o_6369.wind_.get() >= 20.0) { 2 } else { (if (o_6369.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) }) });
    }

    fn f_planOf_876_0(&self, sc_6120: f64) -> [f64; 5] {
        return self.g_SAILS_5954.getf(sc_6120);
    }

    fn f_lampOn_918(&self, s_6377: &R<S8>) -> bool {
        return ((((s_6377.hr_.get() > 0.0) || (s_6377.sc_.get() == 4.0)) || (s_6377.sc_.get() == 11.0)) || (s_6377.sc_.get() == 6.0));
    }

    fn f_deskOn_919(&self, s_6378: &R<S8>) -> bool {
        return ((((s_6378.hr_.get() == 2.0) || (s_6378.sc_.get() == 11.0)) || (s_6378.sc_.get() == 6.0)) || ((s_6378.hr_.get() == 1.0) && (((s_6378.sc_.get() == 4.0) || (s_6378.sc_.get() == 5.0)) || (s_6378.sc_.get() == 8.0))));
    }

    fn f_setup_915(&self, c_6371: &R<S9>, o_6372: &R<S0>) -> R<S8> {
        let mut s_6373: R<S8> = <R<S8>>::u();
        s_6373 = { let t0 = c_6371.st_.get(); let t1 = { let t2: f64 = 1e-9; let t3: f64 = (self.f_sceneOf_914(&o_6372) as f64); let t4: f64 = ((if (o_6372.tod_.get() == Sym(131)) { 1 } else { (if (o_6372.tod_.get() == Sym(132)) { 2 } else { 0 }) }) as f64); let t5: f64 = 99.5; let t6: f64 = 99.5; let t7: Ta<f64> = Ta::<f64>::new(12.0); let t8: Ta<f64> = Ta::<f64>::new(12.0); let t9: Ta<f64> = Ta::<f64>::new(3.0); let t10: Ta<f64> = Ta::<f64>::new(3.0); let t11: R<S13> = R::new(S13 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t12: Arr<f64> = <Arr<f64>>::u(); let t13: f64 = 1.5; let t14: f64 = 1e-9; let t15: f64 = 20.5; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = (42.0 + 1e-9); let t19: f64 = 1e-9; let t20: f64 = 1e-9; let t21: f64 = 1e-9; let t22: f64 = (-1.5); let t23: f64 = 1e-9; let t24: f64 = 9.5; let t25: f64 = 1e-9; let t26: f64 = 1e-9; let t27: f64 = 40.5; let t28: f64 = 1.0000001; let t29: f64 = 1e-9; let t30: f64 = 1.0; let t31: bool = false; let t32: f64 = 1e-9; let t33: f64 = 14.5; let t34: f64 = 7.5; let t35: f64 = 1e-9; let t36: f64 = 1e-9; let t37: f64 = 0.0; let t38: f64 = 9.5; let t39: f64 = (66.5 + (if (self.f_sceneOf_914(&o_6372) == 10) { 3.5 } else { 1e-9 })); let t40: f64 = 99.5; let t41: f64 = 4.5; let t42: f64 = 10.5; let t43: f64 = 25.5; let t44: f64 = 0.3; let t45: f64 = 1e-9; let t46: f64 = 1e-9; R::new(S8 { t_: Cell::new(t2), sc_: Cell::new(t3), hr_: Cell::new(t4), ch_: Cell::new(t5), hc_: Cell::new(t6), w_: JC::new(t7), w0_: JC::new(t8), h_: JC::new(t9), h0_: JC::new(t10), L_: JC::new(t11), sail_: JC::new(t12), wp_: Cell::new(t13), wf_: Cell::new(t14), dr_: Cell::new(t15), rp_: Cell::new(t16), fp_: Cell::new(t17), hy_: Cell::new(t18), tl_: Cell::new(t19), lamp_: Cell::new(t20), dl_: Cell::new(t21), bow_: Cell::new(t22), wet_: Cell::new(t23), spl_: Cell::new(t24), sy_: Cell::new(t25), was_: Cell::new(t26), wx_: Cell::new(t27), wd_: Cell::new(t28), wy_: Cell::new(t29), wt_: Cell::new(t30), blow_: Cell::new(t31), fa_: Cell::new(t32), fx_: Cell::new(t33), fy_: Cell::new(t34), hd_: Cell::new(t35), hv_: Cell::new(t36), goal_: Cell::new(t37), tt_: Cell::new(t38), cx_: Cell::new(t39), sl_: Cell::new(t40), sg_: Cell::new(t41), sh_: Cell::new(t42), gt_: Cell::new(t43), cn_: Cell::new(t44), cv_: Cell::new(t45), thw_: Cell::new(t46), sfr_: JC::new(<R<S14>>::u()), hb_: Cell::new(f64::NAN) }) }; t0.shipb_.set(t1.clone()); t1 };
        { let t50 = s_6373.w_.get(); let t51 = s_6373.sc_.get(); let t52 = { let t47 = s_6373.w0_.get(); let t48 = s_6373.sc_.get(); let t49 = 1; t47.setif(t48, t49); t49 }; t50.setif(t51, t52); };
        { let t56 = s_6373.h_.get(); let t57 = s_6373.hr_.get(); let t58 = { let t53 = s_6373.h0_.get(); let t54 = s_6373.hr_.get(); let t55 = 1; t53.setif(t54, t55); t55 }; t56.setif(t57, t58); };
        self.g_LK_5953.clone().for_each(|b0_: Sym, b1_: i64| { let mut k_6375: Sym = b0_;         s_6373.L_.r().ds(k_6375, (self.g_LV_5951.dg(k_6375).getf(s_6373.sc_.get()) + 1e-9));;
 });
        {  let t59 = Arr::of(self.f_planOf_876_0(s_6373.sc_.get()).to_vec()).map(|b0_: f64, b1_: i64| -> f64 { let mut v_6376: f64 = b0_;         return (v_6376 + 1e-9);
 }); s_6373.sail_.set(t59); };
        {  let t60 = (if self.f_lampOn_918(&s_6373) { 1.0 } else { 1e-9 }); s_6373.lamp_.set(t60); };
        {  let t61 = (if self.f_deskOn_919(&s_6373) { 1.0 } else { 1e-9 }); s_6373.dl_.set(t61); };
        return s_6373.clone();
    }

    fn f_planOf_876_1(&self, sc_6120: i64) -> [f64; 5] {
        return self.g_SAILS_5954.get(sc_6120);
    }

    fn f_clamp_2_1(&self, v_321: f64, a_322: f64, b_323: f64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_hues_910(&self, s_6338: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_DC_6018 = self.g_DC_6018.sl();
        let mut n_6339: i64 = 0;
        let mut h_6340: i64 = 0;
        let mut z_6341: i64 = 0;
        let mut a_6342: f64 = f64::NAN;
        let mut c_6343: Ta<f64> = <Ta<f64>>::u();
        let mut r_6344: f64 = f64::NAN;
        let mut g_6345: f64 = f64::NAN;
        let mut b_6346: f64 = f64::NAN;
        let mut i_6347: i64 = 0;
        let mut u_6348: [f64; 3] = <[f64; 3]>::u();
        let mut h_3_9226: i64 = 0;
        let mut a_3_9229: f64 = f64::NAN;
        let mut a_4_9230: f64 = f64::NAN;
        n_6339 = 0;;
        'l1: while (n_6339 < 11) {
            r_6344 = { let a_ = { let a_ = 1e-7; b_6346 = a_; a_ }; g_6345 = a_; a_ };;
            h_6340 = 0;;
            'l2: while (h_6340 < 3) {
                'c2: {
                    if (l_g_HW_6017.get(h_6340) < 0.001) {
                        break 'c2;
                    }
                    if ((n_6339 == 6) || (n_6339 == 7)) {
                        c_6343 = (if (n_6339 == 6) { self.g_AMB_6015.get(h_6340) } else { self.g_LIT_6016.get(h_6340) });;
                        {  let t2 = {  let t1 = {  let t0 = 1e-7; c_6343.set(2, t0); t0 }; c_6343.set(1, t1); t1 }; c_6343.set(0, t2); };
                    }
                    z_6341 = 0;;
                    'l3: while (z_6341 < 12) {
                        'c3: {
                            a_6342 = s_6338.w_.r().get(z_6341);;
                            if (a_6342 < 0.001) {
                                break 'c3;
                            }
                            u_6348 = self.g_TB_5949.at(n_6339).at(z_6341).get(h_6340);;
                            if ((n_6339 == 6) || (n_6339 == 7)) {
                                {  let t3 = c_6343.get(0); let t4 = (t3 + (u_6348[0] * a_6342)); c_6343.set(0, t4);  };
                                {  let t5 = c_6343.get(1); let t6 = (t5 + (u_6348[1] * a_6342)); c_6343.set(1, t6);  };
                                {  let t7 = c_6343.get(2); let t8 = (t7 + (u_6348[2] * a_6342)); c_6343.set(2, t8);  };
                            }
                            a_6342 = (a_6342 * l_g_HW_6017.get(h_6340));;
                            r_6344 = (r_6344 + (u_6348[0] * a_6342));;
                            g_6345 = (g_6345 + (u_6348[1] * a_6342));;
                            b_6346 = (b_6346 + (u_6348[2] * a_6342));;
                        }
                        z_6341 = z_6341 + 1;
                    }
                }
                h_6340 = h_6340 + 1;
            }
            self.g_CUR_6013.at(n_6339).set(0, r_6344);;
            self.g_CUR_6013.at(n_6339).set(1, g_6345);;
            self.g_CUR_6013.at(n_6339).set(2, b_6346);;
            n_6339 = n_6339 + 1;
        }
        i_6347 = 0;;
        'l4: while (i_6347 < 30) {
            a_3_9229 = m::min(1.0, ((i_6347 as f64) / 11.0));;
            a_4_9230 = (if (a_3_9229 < 0.12) { 0.0 } else { a_3_9229 });;
            h_3_9226 = 0;;
            'l5: while (h_3_9226 < 3) {
                l_g_DC_6018.set(((i_6347 * 3) + h_3_9226), (self.g_CUR_6013.at(4).get(h_3_9226) + ((self.g_CUR_6013.at(5).get(h_3_9226) - self.g_CUR_6013.at(4).get(h_3_9226)) * a_4_9230)));;
                h_3_9226 = h_3_9226 + 1;
            }
            i_6347 = i_6347 + 1;
        }
    }

    fn f_state_920(&self, k_6379: &R<S12>, c_6380: &R<S9>, o_6381: &R<S0>) -> R<S8> {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let mut s_6382: R<S8> = <R<S8>>::u();
        let mut dt_6383: f64 = f64::NAN;
        let mut sc_6384: i64 = 0;
        let mut hr_6385: i64 = 0;
        let mut i_6386: i64 = 0;
        let mut q_6387: f64 = f64::NAN;
        let mut n_6388: Sym = Sym(0);
        let mut a_6389: [f64; 3] = <[f64; 3]>::u();
        let mut T_6390: f64 = f64::NAN;
        let mut L_6391: R<S13> = <R<S13>>::u();
        let mut v_6392: f64 = f64::NAN;
        let mut p_6393: f64 = f64::NAN;
        let mut odd_6394: i64 = 0;
        let mut i_2_9236: i64 = 0;
        let mut i_3_9237: i64 = 0;
        let mut i_4_9238: i64 = 0;
        let mut v_3_9243: bool = false;
        let mut v_4_9244: bool = false;
        let mut v_5_9245: f64 = f64::NAN;
        let mut p_3_9247: [f64; 5] = <[f64; 5]>::u();
        s_6382 = { let t0 = c_6380.st_.r().shipb_.get(); if t0.some() { t0 } else { self.f_setup_915(&c_6380, &o_6381) } };
        dt_6383 = k_6379.dt_.get();
        sc_6384 = self.f_sceneOf_914(&o_6381);
        hr_6385 = (if (o_6381.tod_.get() == Sym(131)) { 1 } else { (if (o_6381.tod_.get() == Sym(132)) { 2 } else { 0 }) });
        s_6382.t_.set(k_6379.t_.get());;
        if ((sc_6384 as f64) != s_6382.sc_.get()) {
            if (((((s_6382.wet_.get() > 5.0) && (s_6382.sc_.get() > 4.0)) && (s_6382.sc_.get() < 9.0)) && (sc_6384 < 2)) && (hr_6385 == 0)) {
                s_6382.bow_.set(1e-9);;
            } else {
                if (sc_6384 > 1) {
                    s_6382.bow_.set((if (s_6382.bow_.get() > 5.0) { 90.0 } else { (-1.5) }));;
                }
            }
            s_6382.sc_.set((sc_6384 as f64));;
            s_6382.ch_.set(1e-9);;
        }
        if ((hr_6385 as f64) != s_6382.hr_.get()) {
            s_6382.hr_.set((hr_6385 as f64));;
            s_6382.hc_.set(1e-9);;
        }
        {  let t1 = s_6382.ch_.get(); let t2 = (t1 + dt_6383); s_6382.ch_.set(t2);  };
        {  let t3 = s_6382.hc_.get(); let t4 = (t3 + dt_6383); s_6382.hc_.set(t4);  };
        s_6382.wet_.set((if ((sc_6384 > 4) && (sc_6384 < 9)) { m::min(20.0, (s_6382.wet_.get() + dt_6383)) } else { m::max(0.0, (s_6382.wet_.get() - (dt_6383 * 0.6))) }));;
        q_6387 = (1.0 - m::exp(((-dt_6383) * 0.5)));;
        i_6386 = 0;;
        'l1: while (i_6386 < 12) {
            { let t5 = s_6382.w0_.get(); let t6 = i_6386; let t7 = t5.get(t6); let t8 = (t7 + ((((if (i_6386 == sc_6384) { 1 } else { 0 }) as f64) - s_6382.w0_.r().get(i_6386)) * q_6387)); t5.set(t6, t8);  };
            { let t9 = s_6382.w_.get(); let t10 = i_6386; let t11 = t9.get(t10); let t12 = (t11 + ((s_6382.w0_.r().get(i_6386) - s_6382.w_.r().get(i_6386)) * q_6387)); t9.set(t10, t12);  };
            i_6386 = i_6386 + 1;
        }
        i_2_9236 = 0;;
        'l2: while (i_2_9236 < 3) {
            { let t13 = s_6382.h0_.get(); let t14 = i_2_9236; let t15 = t13.get(t14); let t16 = (t15 + ((((if (i_2_9236 == hr_6385) { 1 } else { 0 }) as f64) - s_6382.h0_.r().get(i_2_9236)) * q_6387)); t13.set(t14, t16);  };
            { let t17 = s_6382.h_.get(); let t18 = i_2_9236; let t19 = t17.get(t18); let t20 = (t19 + ((s_6382.h0_.r().get(i_2_9236) - s_6382.h_.r().get(i_2_9236)) * q_6387)); t17.set(t18, t20);  };
            l_g_HW_6017.set(i_2_9236, s_6382.h_.r().get(i_2_9236));;
            i_2_9236 = i_2_9236 + 1;
        }
        L_6391 = s_6382.L_.get();;
        i_3_9237 = 0;;
        'l3: while (i_3_9237 < self.g_LK_5953.len()) {
            'c3: {
                n_6388 = self.g_LK_5953.get(i_3_9237);;
                T_6390 = self.g_LV_5951.dg(n_6388).get(sc_6384);;
                if same(T_6390, L_6391.dg(n_6388)) {
                    break 'c3;
                }
                a_6389 = self.g_LT_5952.dg(n_6388);;
                if (s_6382.ch_.get() < (if (T_6390 < L_6391.dg(n_6388)) { m::min(a_6389[0], 0.6) } else { a_6389[0] })) {
                    break 'c3;
                }
                v_6392 = L_6391.dg(n_6388);;
                p_6393 = m::max(0.35, self.g_LV_5951.dg(n_6388).reduce(|b0_: f64, b1_: f64, b2_: i64| -> f64 { let mut p__6395: f64 = b0_; let mut q__6396: f64 = b1_;         return m::max(p__6395, q__6396);
 }, (-f64::INFINITY)));;
                if (T_6390 > v_6392) {
                    L_6391.ds(n_6388, m::min(T_6390, (v_6392 + (((dt_6383 * p_6393) / a_6389[1]) * (0.45 + (1.1 * m::min(1.0, (((T_6390 - v_6392) / p_6393) + 0.25))))))));;
                } else {
                    L_6391.ds(n_6388, m::max(T_6390, (v_6392 - (((dt_6383 * p_6393) / a_6389[2]) * (0.4 + (1.1 * m::min(1.0, (((v_6392 - T_6390) / p_6393) + 0.25))))))));;
                }
            }
            i_3_9237 = i_3_9237 + 1;
        }
        {  let t21 = s_6382.wp_.get(); let t22 = (t21 + (dt_6383 * ((0.55 + (0.3 * m::min(1.4, L_6391.d[0].get()))) - (0.2 * L_6391.d[1].get())))); s_6382.wp_.set(t22);  };
        {  let t23 = s_6382.wf_.get(); let t24 = (t23 + (dt_6383 * (3.0 + (9.0 * L_6391.d[2].get())))); s_6382.wf_.set(t24);  };
        {  let t25 = s_6382.dr_.get(); let t26 = (t25 + (dt_6383 * (0.7 + (5.0 * m::max(0.0, (L_6391.d[0].get() - 0.3)))))); s_6382.dr_.set(t26);  };
        {  let t27 = s_6382.rp_.get(); let t28 = (t27 + (dt_6383 * (48.0 + (26.0 * L_6391.d[3].get())))); s_6382.rp_.set(t28);  };
        {  let t29 = s_6382.fp_.get(); let t30 = (t29 + (dt_6383 * (6.5 + (4.0 * L_6391.d[0].get())))); s_6382.fp_.set(t30);  };
        v_3_9243 = self.f_lampOn_918(&s_6382);;
        if (m::min(s_6382.ch_.get(), s_6382.hc_.get()) > 2.5) {
            {  let t31 = self.f_clamp_2_0((s_6382.lamp_.get() + ((if v_3_9243 { dt_6383 } else { (-dt_6383) }) / 1.8)), 0, 1); s_6382.lamp_.set(t31); };
        }
        v_4_9244 = self.f_deskOn_919(&s_6382);;
        if (m::min(s_6382.ch_.get(), s_6382.hc_.get()) > 3.5) {
            {  let t32 = self.f_clamp_2_0((s_6382.dl_.get() + ((if v_4_9244 { dt_6383 } else { (-dt_6383) }) / 1.6)), 0, 1); s_6382.dl_.set(t32); };
        }
        if (s_6382.bow_.get() >= 0.0) {
            {  let t33 = s_6382.bow_.get(); let t34 = (t33 + dt_6383); s_6382.bow_.set(t34);  };
            if (s_6382.bow_.get() > 100.0) {
                s_6382.bow_.set((-1.5));;
            }
        }
        p_3_9247 = self.f_planOf_876_1(sc_6384);;
        i_4_9238 = 0;;
        'l4: while (i_4_9238 < 5) {
            if (s_6382.ch_.get() > (1.5 + ((i_4_9238 as f64) * 0.8))) {
                { let t35 = s_6382.sail_.get(); let t36 = i_4_9238; let t37 = t35.get(t36); let t38 = (t37 + self.f_clamp_2_1((vg(&p_3_9247, i_4_9238) - s_6382.sail_.r().get(i_4_9238)), ((-dt_6383) * 0.24), (dt_6383 * 0.24))); t35.set(t36, t38);  };
            }
            i_4_9238 = i_4_9238 + 1;
        }
        {  let t39 = s_6382.tt_.get(); let t40 = (t39 + dt_6383); s_6382.tt_.set(t40);  };
        odd_6394 = (i32f(s_6382.goal_.get()) & i32i(1));;
        if (s_6382.tt_.get() > ((if (sc_6384 > 9) { (if (odd_6394 != 0) { 9 } else { 1000000000 }) } else { 27 }) as f64)) {
            s_6382.tt_.set(0.0);;
            {  let t41 = s_6382.goal_.get(); let n_ = t41 + 1.0; s_6382.goal_.set(n_);  };
        }
        if ((s_6382.hd_.get() > 6.283185) && (s_6382.goal_.get() > 1.0)) {
            {  let t42 = s_6382.hd_.get(); let t43 = (t42 - 6.283185); s_6382.hd_.set(t43);  };
            {  let t44 = s_6382.goal_.get(); let t45 = (t44 - 2.0); s_6382.goal_.set(t45);  };
        }
        {  let t46 = s_6382.hv_.get(); let t47 = (t46 + ((self.f_clamp_2_1((((s_6382.goal_.get() * 3.141592653589793) - s_6382.hd_.get()) * 0.8), (-0.6), 0.6) - s_6382.hv_.get()) * (1.0 - m::exp(((-dt_6383) * 1.4))))); s_6382.hv_.set(t47);  };
        {  let t48 = s_6382.hd_.get(); let t49 = (t48 + (s_6382.hv_.get() * dt_6383)); s_6382.hd_.set(t49);  };
        v_5_9245 = ((65.2 + (1.3 * m::cos(s_6382.hd_.get()))) + (3.5 * L_6391.d[4].get()));;
        {  let t50 = s_6382.cx_.get(); let t51 = (t50 + self.f_clamp_2_1((v_5_9245 - s_6382.cx_.get()), ((-dt_6383) * 0.6), (dt_6383 * 0.6))); s_6382.cx_.set(t51);  };
        {  let t52 = s_6382.gt_.get(); let t53 = (t52 + dt_6383); s_6382.gt_.set(t53);  };
        if (((s_6382.gt_.get() > 34.0) && (sc_6384 < 4)) && (hr_6385 < 2)) {
            s_6382.gt_.set(0.0);;
        }
        {  let t54 = s_6382.cv_.get(); let t55 = (t54 + (((((((-0.5) + (0.55 * m::sin((s_6382.t_.get() * 0.23)))) + (((0.5 * L_6391.d[5].get()) * m::sin((s_6382.t_.get() * 1.1))) * 0.35)) - s_6382.cn_.get()) * 5.0) - (s_6382.cv_.get() * 0.9)) * dt_6383)); s_6382.cv_.set(t55);  };
        {  let t56 = s_6382.cn_.get(); let t57 = (t56 + (s_6382.cv_.get() * dt_6383)); s_6382.cn_.set(t57);  };
        self.f_hues_910(&s_6382);
        return s_6382.clone();
    }

    fn f_wv_937(&self, th_6541: f64, sh_6542: f64) -> f64 {
        let mut th_6541 = th_6541;
        let mut c_6543: f64 = f64::NAN;
        th_6541 = (th_6541 + ((0.5 * sh_6542) * m::sin((th_6541 - 0.5))));;
        c_6543 = m::cos(th_6541);
        return (if (sh_6542 < 0.02) { c_6543 } else { ((c_6543 * (1.0 - sh_6542)) + ((1.25 - (2.1 * m::pow(m::abs(m::sin((th_6541 * 0.5))), 0.9))) * sh_6542)) });
    }

    fn f_surface_938(&self, s_6544: &R<S8>) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut x_6545: i64 = 0;
        let mut P_6546: R<S13> = <R<S13>>::u();
        let mut am_6547: f64 = f64::NAN;
        let mut b_6548: f64 = f64::NAN;
        P_6546 = s_6544.L_.get();
        am_6547 = P_6546.d[5].get();
        b_6548 = (42.0 - P_6546.d[6].get());
        x_6545 = 0;;
        'l1: while (x_6545 < (128 + 4)) {
            { let t0 = x_6545; let t1 = ((b_6548 - (am_6547 * ((0.85 * self.f_wv_937((((x_6545 as f64) * 0.11219973214285714) - (s_6544.wp_.get() * 1.5)), P_6546.d[7].get())) + (0.24 * m::sin((((x_6545 as f64) * 0.2731819565217391) - (s_6544.wp_.get() * 2.3))))))) - ((0.12 * m::sin((((x_6545 as f64) * 0.5) - (s_6544.wp_.get() * 3.0)))) * m::min(1.0, (am_6547 * 3.0)))); l_g_SF_6021.set(t0, t1); };
            x_6545 = x_6545 + 1;
        }
    }

    fn f_ride_945(&self, s_6652: &R<S8>, dt_6653: f64) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut X_6654: i64 = 0;
        let mut a_6655: f64 = f64::NAN;
        let mut b_6656: f64 = f64::NAN;
        let mut m0_6657: f64 = f64::NAN;
        let mut m_6658: f64 = f64::NAN;
        let mut q_6659: f64 = f64::NAN;
        let mut t_6660: f64 = f64::NAN;
        X_6654 = i64f(m::round(s_6652.cx_.get()));
        a_6655 = (((l_g_SF_6021.get((X_6654 - 20)) + l_g_SF_6021.get((X_6654 - 14))) + l_g_SF_6021.get((X_6654 - 8))) / 3.0);
        b_6656 = (((l_g_SF_6021.get((X_6654 + 8)) + l_g_SF_6021.get((X_6654 + 14))) + l_g_SF_6021.get((X_6654 + 20))) / 3.0);
        m0_6657 = (((a_6655 + b_6656) + l_g_SF_6021.get(X_6654)) / 3.0);
        m_6658 = (m0_6657 - (0.4 * (m0_6657 - m::min(m::min(m::min(a_6655, b_6656), l_g_SF_6021.get(X_6654)), m0_6657))));
        q_6659 = (1.0 - m::exp(((-dt_6653) * 6.0)));
        t_6660 = ((((b_6656 - a_6655) / 28.0) * 0.7) + (((0.035 * m::min(1.0, s_6652.L_.r().d[0].get())) * m::cos(s_6652.hd_.get())) * (1.0 + (m::sin((s_6652.t_.get() * 0.7)) * 0.6))));
        if ((s_6652.ch_.get() > 99.0) && (s_6652.hy_.get() == (42.0 + 1e-9))) {
            q_6659 = 1.0;;
        }
        {  let t0 = s_6652.hy_.get(); let t1 = (t0 + ((m_6658 - s_6652.hy_.get()) * q_6659)); s_6652.hy_.set(t1);  };
        {  let t2 = s_6652.tl_.get(); let t3 = (t2 + ((t_6660 - s_6652.tl_.get()) * q_6659)); s_6652.tl_.set(t3);  };
        self.g_ROT_6064.c_.set(m::cos(s_6652.tl_.get()));;
        self.g_ROT_6064.s_.set(m::sin(s_6652.tl_.get()));;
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

    fn f_make_595(&self, c_3780: &R<S21>) -> R<S14> {
        let mut f_3781: R<S14> = <R<S14>>::u();
        f_3781 = R::new(S14 { m_: JC::new(<R<S22>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3780.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3780.tint_.get().is_nan()) { 0.45 } else { c_3780.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3780.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3780.rain_.get().is_nan()) { 1.0 } else { c_3780.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3780.ground_.get(); if tr(t7) { t7 } else { c_3780.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3780.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3780.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3780.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3780.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3780.haze_.get().is_nan()) { 0.2 } else { c_3780.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3780.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3780.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3780.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3780.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3780.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3780.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3780.flash_.get().is_nan()) { 1.0 } else { c_3780.flash_.get() })), top_: Cell::new((if (c_3780.top_.get().is_nan()) { 1.0 } else { c_3780.top_.get() })), pt_: Cell::new(0.0) });
        f_3781.sy_.set(((f_3781.base_.get() - f_3781.top_.get()) / 29.0));;
        f_3781.sa_.set(m::min((f_3781.sy_.get() * 1.08), 1.0));;
        if !f_3781.free_.get().some() {
            f_3781.free_.set([f_3781.x0_.get(), f_3781.x1_.get()]);;
        }
        f_3781.sx_.set((if (c_3780.size_.get() == Sym(140)) { 1.0 } else { (if (c_3780.size_.get() == Sym(139)) { 0.66 } else { (if (c_3780.size_.get() == Sym(141)) { 0.42 } else { ((c_3780.size_.get().some() || tr(m::min(1.0, (f_3781.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8225: i64 = 0;
        o_3798 = Arr::<f64>::of(vec![]);
        i_3795 = 0;;
        'l1: while (i_3795 < K_3786) {
            let _ = o_3798.push((i_3795 as f64));
            i_3795 = i_3795 + 1;
        }
        i_2_8225 = (K_3786 - 1);;
        'l2: while (i_2_8225 > 0) {
            j_3796 = i64f(m::floor((self.f_hs_588_0((id_3782 + ((b_3794 * 17) as f64)), i_2_8225) * ((i_2_8225 + 1) as f64))));;
            v_3797 = o_3798.get(i_2_8225);;
            o_3798.set(i_2_8225, o_3798.get(j_3796));;
            o_3798.set(j_3796, v_3797);;
            i_2_8225 = i_2_8225 - 1;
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
        L_3785 = { let t0 = only_3784; if t0.some() { t0 } else { Sym(142) } };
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
        let mut j_2_8209: i64 = 0;
        let mut f_2_8210: f64 = f64::NAN;
        let mut g_2_8211: f64 = f64::NAN;
        i_3744 = i64f(m::floor(x_3742));
        j_3745 = i64f(m::floor(y_3743));
        f_3746 = (x_3742 - (i_3744 as f64));
        g_3747 = (y_3743 - (j_3745 as f64));
        f_2_8210 = ((f_3746 * f_3746) * (3.0 - (2.0 * f_3746)));;
        g_2_8211 = ((g_3747 * g_3747) * (3.0 - (2.0 * g_3747)));;
        a_3748 = i32i(i32i((i32i(j_3745) & i32i(63))) << (6 & 31));;
        b_3749 = i32i(i32i((i32i((j_3745 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8209 = (i32i((i_3744 + 1)) & i32i(63));;
        i_3744 = (i32i(i_3744) & i32i(63));;
        return ((((l_g_NZ_3706.get((a_3748 + i_3744)) * (1.0 - f_2_8210)) + (l_g_NZ_3706.get((a_3748 + j_2_8209)) * f_2_8210)) * (1.0 - g_2_8211)) + (((l_g_NZ_3706.get((b_3749 + i_3744)) * (1.0 - f_2_8210)) + (l_g_NZ_3706.get((b_3749 + j_2_8209)) * f_2_8210)) * g_2_8211));
    }

    fn f_cl_590_2(&self, v_3739: f64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < (a_3740 as f64)) { (a_3740 as f64) } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_cl_590_3(&self, v_3739: f64, a_3740: f64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { a_3740 } else { (if (v_3739 > b_3741) { b_3741 } else { v_3739 }) });
    }

    fn f_fit_598(&self, f_3799: &R<S14>) {
        let mut k_3800: R<S4> = <R<S4>>::u();
        let mut M_3801: R<S3> = <R<S3>>::u();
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
        let mut m_3827: R<S22> = <R<S22>>::u();
        let mut cw_3828: f64 = f64::NAN;
        let mut lo_3829: f64 = f64::NAN;
        let mut hi_3830: f64 = f64::NAN;
        let mut ma_3831: f64 = f64::NAN;
        let mut mb_3832: f64 = f64::NAN;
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
        let mut e_4_8270: R<S23> = <R<S23>>::u();
        let mut hi_3_8273: f64 = f64::NAN;
        let mut lo_3_8275: f64 = f64::NAN;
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
                g_3_8262 = ((((y_3813 + 1) * s_3810) + x_3812) + 1);;
                if (a_3816 > 0.0) {
                    A_3824.set(g_3_8262, (a_3816 / d_3819));;
                    H_3825.set(g_3_8262, ((b_3817 / a_3816) / 15.0));;
                    U_3826.set(g_3_8262, ((c_3818 / a_3816) / 15.0));;
                }
                x_3812 = x_3812 + 1;
            }
            y_3813 = y_3813 + 1;
        }
        e_3_8269 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3806))));;
        if (e_3_8269 > 1.01) {
            i_3_8249 = 0;;
            'l5: while (i_3_8249 < A_3824.len()) {
                { let t0 = i_3_8249; let t1 = self.f_cl_590_0((0.45 + ((H_3825.get(i_3_8249) - 0.45) * e_3_8269)), 0, 1); H_3825.set(t0, t1); };
                { let t2 = i_3_8249; let t3 = self.f_cl_590_0((0.4 + ((U_3826.get(i_3_8249) - 0.4) * e_3_8269)), 0, 1); U_3826.set(t2, t3); };
                i_3_8249 = i_3_8249 + 1;
            }
        }
        m_3827 = {  let t4 = R::new(S22 { w_: Cell::new((w_3808 as f64)), h_: Cell::new((h_3809 as f64)), sx_: Cell::new(sx_3806), sy_: Cell::new(sy_3807), A_: JC::new(A_3824.clone()), H_: JC::new(H_3825.clone()), U_: JC::new(U_3826.clone()), a_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), t_: JC::new(Ta::<f32>::new(((w_3808 * h_3809) as f64))), by_: JC::new(Ta::<i16>::new((w_3808 as f64))), ty_: JC::new(Ta::<i16>::new((w_3808 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3808 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3809 as f64))), rn_: JC::new(k_3800.r_.get()), fl_: Cell::new(fl_3811), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S23>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3799.m_.set(t4.clone()); t4 };;
        x_3_8234 = 0;;
        'l6: while (x_3_8234 < w_3808) {
            { let t8 = m_3827.by_.get(); let t9 = x_3_8234; let t10 = { let t5 = m_3827.ty_.get(); let t6 = x_3_8234; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8228 = 0;;
            'l7: while (y_2_8228 < h_3809) {
                if (A_3824.get(((((y_2_8228 + 1) * s_3810) + x_3_8234) + 1)) > 0.6) {
                    if (m_3827.ty_.r().geti(x_3_8234) < 0) {
                        m_3827.ty_.r().seti(x_3_8234, y_2_8228);;
                    }
                    m_3827.by_.r().seti(x_3_8234, y_2_8228);;
                }
                y_2_8228 = y_2_8228 + 1;
            }
            x_3_8234 = x_3_8234 + 1;
        }
        ma_3831 = 0.0;
        mb_3832 = 0.0;
        m_3827.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3827.en_.set(Arr::<R<S23>>::of(vec![]));;
        i_4_8250 = 0;;
        'l8: while (i_4_8250 < 2) {
            c_3_8240 = 0;; y_3_8229 = 1;;
            'l9: while (y_3_8229 <= h_3809) {
                if (A_3824.get(((y_3_8229 * s_3810) + (if (i_4_8250 != 0) { (w_3808 - 1) } else { 2 }))) > 0.5) {
                    c_3_8240 = c_3_8240 + 1;
                }
                y_3_8229 = y_3_8229 + 1;
            }
            q_3_8259 = i64f({ let t11 = m_3827.L_.get(); let t12 = i_4_8250; let t13 = ((if (tr(k_3800.c_.get()) && ((c_3_8240 as f64) > (3.0 * sy_3807))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3806 * 1.1))) * self.f_cl_590_1((((c_3_8240 as f64) / 17.0) / sy_3807), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8270 = R::new(S23 { p_: JC::new(Ta::<i32>::new(((q_3_8259 * h_3809) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8259 * h_3809) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8259 * h_3809) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8259 as f64))) });;
            let _ = m_3827.en_.r().push(e_4_8270.clone());
            d_3_8238 = (((f_3799.storm_.get() * 5.0) + (f_3799.id_.get() % 97.0)) + ((i_4_8250 * 40) as f64));;
            x_4_8235 = 0;;
            'l10: while (x_4_8235 < q_3_8259) {
                u_3805 = (((x_4_8235 as f64) + 0.5) / (q_3_8259 as f64));;
                j_3_8256 = (w_3808 - 1).min((3 + i64f(m::round(((x_4_8235 as f64) * 1.35)))));;
                if (i_4_8250 != 0) {
                    j_3_8256 = ((w_3808 - 1) - j_3_8256);;
                }
                g_4_8263 = m::max(0.0, (1.0 - (1.12 * u_3805)));;
                a_3_8246 = self.f_cl_590_1((m::pow(g_4_8263, 0.95) * (1.0 + ((0.55 * u_3805) * ((self.f_nz_591(((((x_4_8235 as f64) * 0.17) / sx_3806) + d_3_8238), 3.0) * 2.0) + self.f_nz_591(((((x_4_8235 as f64) * 0.45) / sx_3806) + d_3_8238), 9.0))))), 0.05, 1);;
                a_4_8247 = (1.0 - ((1.0 - a_3_8246) * m::min(1.0, ((x_4_8235 as f64) / 3.0))));;
                b_3_8244 = (((25.5 - (4.0 * u_3805)) + (3.0 * self.f_nz_591(((((x_4_8235 as f64) * 0.09) / sx_3806) + d_3_8238), 20.0))) * sy_3807);;
                lo_3829 = { let a_ = -1.0; hi_3830 = a_; a_ };;
                y_4_8230 = (h_3809 - 1);;
                'l11: while (y_4_8230 >= 0) {
                    if (A_3824.get(((((y_4_8230 + 1) * s_3810) + j_3_8256) + 1)) > 0.5) {
                        if (hi_3830 < 0.0) {
                            hi_3830 = (y_4_8230 as f64);;
                        }
                        lo_3829 = (y_4_8230 as f64);;
                    } else {
                        if ((hi_3830 >= 0.0) && ((lo_3829 - (y_4_8230 as f64)) > (1.5 * sy_3807))) {
                            break 'l11;
                        }
                    }
                    y_4_8230 = y_4_8230 - 1;
                }
                if ((x_4_8235 != 0) && (hi_3830 >= 0.0)) {
                    lo_3829 = (ma_3831 + ((lo_3829 - ma_3831) * 0.25));;
                    hi_3830 = (mb_3832 + ((hi_3830 - mb_3832) * 0.25));;
                } else {
                    if (x_4_8235 != 0) {
                        lo_3829 = ma_3831;;
                        hi_3830 = mb_3832;;
                    }
                }
                ma_3831 = lo_3829;;
                mb_3832 = hi_3830;;
                e_4_8270.m_.r().set(x_4_8235, (0.85 * m::min(1.0, (((x_4_8235 + 1) as f64) / 4.0))));;
                y_5_8231 = 0;;
                'l12: while (y_5_8231 < h_3809) {
                    'c12: {
                        g_5_8264 = (b_3_8244 + ((((y_5_8231 as f64) + 0.5) - b_3_8244) / (if ((y_5_8231 as f64) < b_3_8244) { a_4_8247 } else { (0.2 + (0.8 * a_4_8247)) })));;
                        p_3_8253 = i64f(m::floor(g_5_8264));;
                        if (((p_3_8253 < 0) && (k_3800.c_.get() == 2.0)) && (p_3_8253 > (-5))) {
                            p_3_8253 = 0;;
                        }
                        c_4_8241 = ((y_5_8231 * q_3_8259) + x_4_8235);;
                        if ((p_3_8253 < 0) || (p_3_8253 >= h_3809)) {
                            e_4_8270.k_.r().seti(c_4_8241, 0);;
                            break 'c12;
                        }
                        e_4_8270.p_.r().seti(c_4_8241, ((p_3_8253 * w_3808) + j_3_8256));;
                        g_6_8265 = ((0.5 + (self.f_nz_591((((((x_4_8235 as f64) * 0.1) / sx_3806) + ((y_5_8231 as f64) * 0.05)) + d_3_8238), ((((y_5_8231 as f64) * 0.62) / sy_3807) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8235 as f64) * 0.31) / sx_3806) + d_3_8238), ((((y_5_8231 as f64) * 0.9) / sy_3807) + 31.0)) * 0.45));;
                        { let t14 = e_4_8270.k_.get(); let t15 = c_4_8241; let t16 = self.f_cl_590_0((((g_6_8265 + 0.62) - ((1.25 * u_3805) * m::sqrt(u_3805))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8253 as f64) < (lo_3829 - 1.0)) {
                            { let t17 = e_4_8270.k_.get(); let t18 = c_4_8241; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8235 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8266 = self.f_cl_590_0((((p_3_8253 as f64) - lo_3829) / m::max(1.0, (hi_3830 - lo_3829))), 0, 1);;
                        { let t21 = e_4_8270.v_.get(); let t22 = c_4_8241; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8266)) + (0.4 * self.f_nz_591(((((x_4_8235 as f64) * 0.13) / sx_3806) + d_3_8238), ((((y_5_8231 as f64) * 0.3) / sy_3807) + 50.0)))) + ((if ((((if (i_4_8250 != 0) { 1 } else { (-1) }) as f64) * f_3799.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3805 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8231 = y_5_8231 + 1;
                }
                x_4_8235 = x_4_8235 + 1;
            }
            i_4_8250 = i_4_8250 + 1;
        }
        m_3827.F_.set(Ta::<f32>::new(((w_3808 * h_3809) as f64)));;
        i_5_8251 = 0;;
        'l13: while (i_5_8251 < 2) {
            if !tr(m_3827.L_.r().get(i_5_8251)) {
                y_6_8232 = 0;;
                'l14: while (y_6_8232 < h_3809) {
                    'c14: {
                        x_5_8236 = 0;;
                        'l15: while ((x_5_8236 < w_3808) && (A_3824.get((((y_6_8232 + 1) * s_3810) + (if (i_5_8251 != 0) { (w_3808 - x_5_8236) } else { (x_5_8236 + 1) }))) < 0.3)) {
                            m_3827.F_.r().seti(((y_6_8232 * w_3808) + (if (i_5_8251 != 0) { ((w_3808 - 1) - x_5_8236) } else { x_5_8236 })), 1);;
                            x_5_8236 = x_5_8236 + 1;
                        }
                        if (x_5_8236 >= w_3808) {
                            break 'c14;
                        }
                        j_4_8257 = 0;;
                        'l16: while ((j_4_8257 < 26) && ((x_5_8236 + j_4_8257) < w_3808)) {
                            c_5_8242 = (if (i_5_8251 != 0) { (((w_3808 - 1) - x_5_8236) - j_4_8257) } else { (x_5_8236 + j_4_8257) });;
                            g_8_8267 = ((0.45 + (self.f_nz_591(((((c_5_8242 as f64) * 0.09) / sx_3806) + ((i_5_8251 * 40) as f64)), ((((y_6_8232 as f64) * 0.34) / sy_3807) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8242 as f64) * 0.3) / sx_3806), ((((y_6_8232 as f64) * 0.8) / sy_3807) + 90.0)) * 0.35));;
                            { let t24 = m_3827.F_.get(); let t25 = ((y_6_8232 * w_3808) + c_5_8242); let t26 = m::max(m_3827.F_.r().get(((y_6_8232 * w_3808) + c_5_8242)), (1.0 - self.f_cl_590_0((((j_4_8257 as f64) - (sx_3806 * ((6.5 * self.f_cl_590_2(g_8_8267, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8232 as f64) / sy_3807) - 25.5) - (2.0 * self.f_nz_591((((c_5_8242 as f64) * 0.1) / sx_3806), 7.0)))))) * self.f_cl_590_0(((((y_6_8232 as f64) / sy_3807) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8257 = j_4_8257 + 1;
                        }
                    }
                    y_6_8232 = y_6_8232 + 1;
                }
            }
            i_5_8251 = i_5_8251 + 1;
        }
        m_3827.c_.set(k_3800.c_.get());;
        p_4_8254 = ((if fl_3811 { (148.0 - (k_3800.f_.get() + 10.0)) } else { (k_3800.f_.get() + 10.0) }) * sx_3806);;
        q_4_8260 = (f_3799.free_.get()[1] - f_3799.free_.get()[0]);;
        f_3799.rest_.set(((((f_3799.free_.get()[0] + f_3799.free_.get()[1]) / 2.0) - p_4_8254) + (((v3_3804 - 0.5) * q_4_8260) * 0.4)));;
        lo_3_8275 = ((f_3799.x1_.get() - (w_3808 as f64)) + 4.0);;
        hi_3_8273 = (f_3799.x0_.get() - 4.0);;
        if !tr(k_3800.c_.get()) {
            lo_3_8275 = { let a_ = f_3799.rest_.get(); hi_3_8273 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3799.rest_.get(), lo_3_8275, hi_3_8273))) as f64); f_3799.rest_.set(t27); };
        m_3827.Y_.set((i64f(m::round(((f_3799.base_.get() - (30.0 * sy_3807)) + ((v2_3803 - 0.5) * 1.6)))) as f64));;
        f_3799.row_.set(0.0);;
        f_3799.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3739: i64, a_3740: i64, b_3741: f64) -> f64 {
        return (if (v_3739 < a_3740) { (a_3740 as f64) } else { (if ((v_3739 as f64) > b_3741) { b_3741 } else { (v_3739 as f64) }) });
    }

    fn f_step_599(&self, f_3833: &R<S14>, w_3834: f64, t_3835: f64) -> R<S14> {
        let mut dt_3836: f64 = f64::NAN;
        let mut u_3837: f64 = f64::NAN;
        let mut i_3838: f64 = f64::NAN;
        let mut p_3839: f64 = f64::NAN;
        let mut a_3840: f64 = f64::NAN;
        let mut m_3841: R<S22> = <R<S22>>::u();
        let mut k_3842: f64 = f64::NAN;
        let mut x_3843: f64 = f64::NAN;
        let mut n_3844: f64 = f64::NAN;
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
        dt_3836 = (t_3835 - f_3833.t_.get());
        f_3833.t_.set(t_3835);;
        if !((dt_3836 > 0.0) && (dt_3836 < 0.3)) {
            dt_3836 = (if (dt_3836 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8276 = self.f_cl_590_0(w_3834, 0, 1);;
        if !tr(f_3833.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3833.w_.set(t2); t2 }; f_3833.bolt_.set(t1); t1 }; f_3833.flash_.set(t0); };
            if (w_2_8276 < 0.004) {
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
            f_3833.u_.set((if tr(f_3833.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8276) + 1e-9) }));;
            self.f_fit_598(&f_3833);
        }
        m_3841 = f_3833.m_.get();;
        f_3833.born_.set(1.0);;
        p_3839 = (1.0 - w_2_8276);;
        a_3840 = (dt_3836 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3839 - f_3833.u_.get()))))), ((0.03 + (0.7 * (if (f_3833.side_.get() > 0.0) { (1.03 - f_3833.u_.get()) } else { (f_3833.u_.get() + 0.02) }))) + (if (f_3833.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3833.u_.set((if (p_3839 > f_3833.u_.get()) { m::min(p_3839, (f_3833.u_.get() + a_3840)) } else { m::max(p_3839, (f_3833.u_.get() - a_3840)) }));;
        f_3833.w_.set(w_2_8276);;
        u_3837 = self.f_cl_590_0(((f_3833.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3837 >= 0.999) && (w_2_8276 < 0.004)) {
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
        if ((w_2_8276 > 0.8) && (u_3837 < 0.2)) {
            {  let t8 = f_3833.clk_.get(); let t9 = (t8 + dt_3836); f_3833.clk_.set(t9);  };
        }
        {  let t10 = f_3833.ub_.get(); let t11 = (t10 + dt_3836); f_3833.ub_.set(t11);  };
        if (((f_3833.clk_.get() >= f_3833.tb_.get()) && (w_2_8276 > 0.8)) && (u_3837 < 0.2)) {
            i_3838 = ((f_3833.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3833.id_.get() + 5.0), f_3833.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3833.tb_.get(); let t13 = (t12 + self.g_GAP_3710.getf(i_3838)); f_3833.tb_.set(t13);  };
            f_3833.bs_.set(i_3838);;
            f_3833.ub_.set(0.0);;
            k_3842 = f_3833.last_.get();;
            a_2_8280 = 0;;
            'l1: while (a_2_8280 < 6) {
                x_3843 = (0.08 + (0.84 * self.f_hs_588_1(((f_3833.id_.get() + (f_3833.storm_.get() * 7.0)) + ((a_2_8280 * 3) as f64)), f_3833.nb_.get())));;
                if (m::abs((x_3843 - k_3842)) > 0.2) {
                    p_2_8277 = i64f(m::round(((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))) - f_3833.X_.get())));;
                    if (((p_2_8277 > 0) && ((p_2_8277 as f64) < m_3841.w_.get())) && (((m_3841.by_.r().geti(p_2_8277) - m_3841.ty_.r().geti(p_2_8277)) as f64) > (5.0 * m_3841.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8280 = a_2_8280 + 1;
            }
            f_3833.last_.set(x_3843);;
            f_3833.px_.set((f_3833.x0_.get() + (x_3843 * (f_3833.x1_.get() - f_3833.x0_.get()))));;
            p_3_8278 = self.f_cl_590_4(i64f(m::round((f_3833.px_.get() - f_3833.X_.get()))), 0, (m_3841.w_.get() - 1.0));;
            {  let t14 = (if (m_3841.by_.r().getif(p_3_8278) < 0) { (f_3833.base_.get() - (8.0 * m_3841.sy_.get())) } else { ((m_3841.Y_.get() + (m_3841.ty_.r().getif(p_3_8278) as f64)) + (((m_3841.by_.r().getif(p_3_8278) - m_3841.ty_.r().getif(p_3_8278)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3833.nb_.get(), f_3833.id_.get()))))) }); f_3833.py_.set(t14); };
            {  let t15 = f_3833.nb_.get(); let n_ = t15 + 1.0; f_3833.nb_.set(n_);  };
        }
        a_3_8281 = 0.0;;
        f_3833.bolt_.set(1e-9);;
        if (f_3833.ub_.get() < 2.4) {
            p_4_8279 = self.g_PUL_3712.getf(((((f_3833.nb_.get() * 2.0) + f_3833.id_.get()) + f_3833.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                p_4_8279 = self.g_PUL_3712.get(((i32f(f_3833.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8286 = 0;;
            'l2: while (i_3_8286 < p_4_8279.len()) {
                'c2: {
                    u_2_8282 = (f_3833.ub_.get() - p_4_8279.at(i_3_8286)[0]);;
                    if (u_2_8282 < 0.0) {
                        break 'c2;
                    }
                    u_3_8283 = ((if (u_2_8282 < 0.07) { (u_2_8282 / 0.07) } else { m::exp(((-(u_2_8282 - 0.07)) * 4.2)) }) * p_4_8279.at(i_3_8286)[1]);;
                    if (u_3_8283 >= a_3_8281) {
                        a_3_8281 = u_3_8283;;
                        {  let t16 = ((if (((i_3_8286 != 0) && same(f_3833.bid_.get(), f_3833.nb_.get())) && tr(f_3833.pn_.get())) { f_3833.bx_.get() } else { f_3833.px_.get() }) + (((self.f_hs_588_0(f_3833.nb_.get(), i_3_8286) - 0.5) * 17.0) * m_3841.sx_.get())); f_3833.fx_.set(t16); };
                        {  let t17 = (f_3833.py_.get() + (((self.f_hs_588_0(f_3833.nb_.get(), (i_3_8286 + 5)) - 0.5) * 6.0) * m_3841.sy_.get())); f_3833.fy_.set(t17); };
                    }
                }
                i_3_8286 = i_3_8286 + 1;
            }
            if tr(self.g_BLT_3711.getf(f_3833.bs_.get())) {
                u_4_8284 = ((f_3833.ub_.get() - p_4_8279.at(1)[0]) - 0.03);;
                k_3_8288 = (0.11 + (0.09 * self.f_hs_588_0(f_3833.nb_.get(), 9)));;
                if (u_4_8284 >= 0.0) {
                    f_3833.bolt_.set((if (u_4_8284 < k_3_8288) { 1.0 } else { m::exp(((-(u_4_8284 - k_3_8288)) * 6.0)) }));;
                }
                if (f_3833.bolt_.get() < 0.03) {
                    f_3833.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8289 = (self.f_cl_590_0(((w_2_8276 - 0.7) * 5.0), 0, 1) * f_3833.gain_.get());;
        f_3833.flash_.set((if (a_3_8281 < 0.02) { 1e-9 } else { (a_3_8281 * k_4_8289) }));;
        {  let t18 = f_3833.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8289)); f_3833.bolt_.set(t19);  };
        return f_3833.clone();
    }

    fn f_skyFill_923(&self) {
        let l_g_INX0_5967 = self.g_INX0_5967.sl();
        let l_g_INX1_5968 = self.g_INX1_5968.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6398: i64 = 0;
        let mut x_6399: i64 = 0;
        let mut i_6400: i64 = 0;
        let mut f_6401: f64 = f64::NAN;
        let mut A_6402: Arr<f64> = <Arr<f64>>::u();
        let mut B_6403: Arr<f64> = <Arr<f64>>::u();
        let mut r_6404: f64 = f64::NAN;
        let mut g_6405: f64 = f64::NAN;
        let mut b_6406: f64 = f64::NAN;
        y_6398 = 1;;
        'l1: while (y_6398 < 46) {
            f_6401 = (m::min(2.0, (((i64f(m::floor((((0.max((y_6398.min(31) - 2)) as f64) / 29.0) * 11.0))) as f64) / 10.0) * 2.0)) + 1e-9);;
            if (f_6401 < 1.0) {
                A_6402 = self.g_CUR_6013.get(0);;
                B_6403 = self.g_CUR_6013.get(1);;
            } else {
                A_6402 = self.g_CUR_6013.get(1);;
                B_6403 = self.g_CUR_6013.get(2);;
                f_6401 = (f_6401 - 1.0);;
            }
            r_6404 = (A_6402.get(0) + ((B_6403.get(0) - A_6402.get(0)) * f_6401));;
            g_6405 = (A_6402.get(1) + ((B_6403.get(1) - A_6402.get(1)) * f_6401));;
            b_6406 = (A_6402.get(2) + ((B_6403.get(2) - A_6402.get(2)) * f_6401));;
            i_6400 = (((y_6398 * 128) + l_g_INX0_5967.geti(y_6398)) * 3);;
            x_6399 = l_g_INX0_5967.geti(y_6398);;
            'l2: while (x_6399 <= l_g_INX1_5968.geti(y_6398)) {
                l_g_fb_5.set(i_6400, r_6404);;
                l_g_fb_5.set((i_6400 + 1), g_6405);;
                l_g_fb_5.set((i_6400 + 2), b_6406);;
                x_6399 = x_6399 + 1; i_6400 = (i_6400 + 3);;
            }
            y_6398 = y_6398 + 1;
        }
    }

    fn f_hsh_622_0(&self, n_4187: f64) -> f64 {
        let mut n_2_8404: f64 = f64::NAN;
        n_2_8404 = (m::sin(((n_4187 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8404 - (i64f(m::floor(n_2_8404)) as f64));
    }

    fn f_smooth01_150_0(&self, p_1388: f64, a_1389: f64, b_1390: i64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - a_1389) / ((b_1390 as f64) - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_bl_912_0(&self, i_6360: i64, r_6361: f64, g_6362: f64, b_6363: f64, a_6364: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6360; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6361 - (l_g_fb_5.geti(i_6360) as f64)) * a_6364)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6360 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6362 - (l_g_fb_5.geti((i_6360 + 1)) as f64)) * a_6364)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6360 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6363 - (l_g_fb_5.geti((i_6360 + 2)) as f64)) * a_6364)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_dot_913_0(&self, x_6365: i64, y_6366: i64, c_6367: [f64; 3], a_6368: f64) {
        let mut x_2_9234: i64 = 0;
        let mut y_2_9235: i64 = 0;
        x_2_9234 = x_6365;;
        y_2_9235 = y_6366;;
        if ((((x_2_9234 < 1) || (x_2_9234 > 106)) || (y_2_9235 < 1)) || (y_2_9235 > 54)) {
            return;
        }
        self.f_bl_912_0((((y_2_9235 * 128) + x_2_9234) * 3), c_6367[0], c_6367[1], c_6367[2], (if a_6368.is_nan() { 1.0 } else { a_6368 }));
    }

    fn f_glow_924(&self, X_6407: f64, Y_6408: f64, R_6409: f64, c_6410: &Arr<f64>, a_6411: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6412: i64 = 0;
        let mut y_6413: i64 = 0;
        let mut d_6414: f64 = f64::NAN;
        let mut i_6415: i64 = 0;
        let mut x0_6416: i64 = 0;
        let mut x1_6417: f64 = f64::NAN;
        let mut y1_6418: f64 = f64::NAN;
        let mut R2_6419: f64 = f64::NAN;
        let mut d_2_9257: f64 = f64::NAN;
        if (a_6411 < 0.01) {
            return;
        }
        x0_6416 = 1.max(i64f(m::ceil((X_6407 - R_6409))));
        x1_6417 = m::min(118.0, (X_6407 + R_6409));
        y1_6418 = m::min(54.0, (Y_6408 + R_6409));
        R2_6419 = (R_6409 * R_6409);
        y_6413 = 1.max(i64f(m::ceil((Y_6408 - R_6409))));;
        'l1: while ((y_6413 as f64) <= y1_6418) {
            x_6412 = x0_6416;;
            'l2: while ((x_6412 as f64) <= x1_6417) {
                d_6414 = (1.0 - (((((x_6412 as f64) - X_6407) * ((x_6412 as f64) - X_6407)) + (((y_6413 as f64) - Y_6408) * ((y_6413 as f64) - Y_6408))) / R2_6419));;
                if (d_6414 > 0.0) {
                    d_2_9257 = ((d_6414 * d_6414) * a_6411);;
                    i_6415 = (((y_6413 * 128) + x_6412) * 3);;
                    { let t0 = i_6415; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6410.get(0) - (l_g_fb_5.geti(i_6415) as f64)) * d_2_9257)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_6415 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6410.get(1) - (l_g_fb_5.geti((i_6415 + 1)) as f64)) * d_2_9257)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_6415 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6410.get(2) - (l_g_fb_5.geti((i_6415 + 2)) as f64)) * d_2_9257)); l_g_fb_5.set(t6, t8);  };
                }
                x_6412 = x_6412 + 1;
            }
            y_6413 = y_6413 + 1;
        }
    }

    fn f_span_616_0(&self, x0_4150: f64, x1_4151: f64, y_4152: i64, c_4153: [f64; 3], a_4154: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_4150 = x0_4150;
        let mut x1_4151 = x1_4151;
        let mut i_4155: f64 = f64::NAN;
        let mut e_4156: f64 = f64::NAN;
        let mut r_4157: f64 = f64::NAN;
        let mut g_4158: f64 = f64::NAN;
        let mut b_4159: f64 = f64::NAN;
        if (((y_4152 as f64) < self.g_clip_6.y0_.get()) || ((y_4152 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        if (x0_4150 < self.g_clip_6.x0_.get()) {
            x0_4150 = self.g_clip_6.x0_.get();;
        }
        if (x1_4151 > self.g_clip_6.x1_.get()) {
            x1_4151 = self.g_clip_6.x1_.get();;
        }
        i_4155 = ((((y_4152 * 128) as f64) + x0_4150) * 3.0);
        e_4156 = ((((y_4152 * 128) as f64) + x1_4151) * 3.0);
        r_4157 = c_4153[0];
        g_4158 = c_4153[1];
        b_4159 = c_4153[2];
        if (a_4154 >= 1.0) {
            'l1: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, r_4157);;
                l_g_fb_5.setf((i_4155 + 1.0), g_4158);;
                l_g_fb_5.setf((i_4155 + 2.0), b_4159);;
                i_4155 = (i_4155 + 3.0);;
            }
        } else {
            'l2: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, (((l_g_fb_5.getif(i_4155) as f64) + ((r_4157 - (l_g_fb_5.getif(i_4155) as f64)) * a_4154)) + 0.5));;
                l_g_fb_5.setf((i_4155 + 1.0), (((l_g_fb_5.getif((i_4155 + 1.0)) as f64) + ((g_4158 - (l_g_fb_5.getif((i_4155 + 1.0)) as f64)) * a_4154)) + 0.5));;
                l_g_fb_5.setf((i_4155 + 2.0), (((l_g_fb_5.getif((i_4155 + 2.0)) as f64) + ((b_4159 - (l_g_fb_5.getif((i_4155 + 2.0)) as f64)) * a_4154)) + 0.5));;
                i_4155 = (i_4155 + 3.0);;
            }
        }
    }

    fn f_px_617_0(&self, x_4160: i64, y_4161: i64, c_4162: [f64; 3], a_4163: f64) {
        let mut c_4162 = c_4162;
        let mut a_4163 = a_4163;
        let mut x_2_8396: i64 = 0;
        if a_4163.is_nan() {
            a_4163 = 1.0;;
        }
        if !(a_4163 > 0.0) {
            return;
        }
        x_2_8396 = ((i32i((x_4160 + 512)) | i32i(0)) - 512);;
        if (((x_2_8396 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8396 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_8396 as f64), ((x_2_8396 + 1) as f64), ((i32i((y_4161 + 512)) | i32i(0)) - 512), c_4162, a_4163);
    }

    fn f_ell_638(&self, cx_4294: f64, cy_4295: f64, rx_4296: f64, ry_4297: f64, col_4298: [f64; 3], a_4299: f64) {
        let mut m_4300: f64 = f64::NAN;
        let mut x_4301: i64 = 0;
        let mut y_4302: i64 = 0;
        let mut x0_4303: i64 = 0;
        let mut x1_4304: i64 = 0;
        let mut y0_4305: i64 = 0;
        let mut y1_4306: i64 = 0;
        let mut u_4307: f64 = f64::NAN;
        let mut v_4308: f64 = f64::NAN;
        let mut d_4309: f64 = f64::NAN;
        let mut col_2_8426: [f64; 3] = <[f64; 3]>::u();
        let mut a_2_8427: f64 = f64::NAN;
        a_2_8427 = (if a_4299.is_nan() { 1.0 } else { a_4299 });;
        col_2_8426 = self.f_C_1(col_4298);;
        m_4300 = m::min(rx_4296, ry_4297);
        x0_4303 = i64f(m::floor(((cx_4294 - rx_4296) - 1.0)));
        x1_4304 = i64f(m::ceil(((cx_4294 + rx_4296) + 1.0)));
        y0_4305 = i64f(m::floor(((cy_4295 - ry_4297) - 1.0)));
        y1_4306 = i64f(m::ceil(((cy_4295 + ry_4297) + 1.0)));
        y_4302 = y0_4305;;
        'l1: while (y_4302 <= y1_4306) {
            x_4301 = x0_4303;;
            'l2: while (x_4301 <= x1_4304) {
                u_4307 = ((((x_4301 as f64) + 0.5) - cx_4294) / rx_4296);
                v_4308 = ((((y_4302 as f64) + 0.5) - cy_4295) / ry_4297);
                d_4309 = (((1.0 - m::sqrt(((u_4307 * u_4307) + (v_4308 * v_4308)))) * m_4300) + 0.5);
                if (d_4309 > 0.0) {
                    self.f_px_617_0(x_4301, y_4302, col_2_8426, (if (d_4309 >= 1.0) { a_2_8427 } else { (d_4309 * a_2_8427) }));
                }
                x_4301 = x_4301 + 1;
            }
            y_4302 = y_4302 + 1;
        }
    }

    fn f_smooth01_150_1(&self, p_1388: f64, a_1389: i64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - (a_1389 as f64)) / (b_1390 - (a_1389 as f64))), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_smooth01_150_2(&self, p_1388: f64, a_1389: f64, b_1390: f64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - a_1389) / (b_1390 - a_1389)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_dot_913_1(&self, x_6365: i64, y_6366: f64, c_6367: [f64; 3], a_6368: f64) {
        let mut x_2_9234: i64 = 0;
        let mut y_2_9235: i64 = 0;
        x_2_9234 = x_6365;;
        y_2_9235 = i64f(m::floor(y_6366));;
        if ((((x_2_9234 < 1) || (x_2_9234 > 106)) || (y_2_9235 < 1)) || (y_2_9235 > 54)) {
            return;
        }
        self.f_bl_912_0((((y_2_9235 * 128) + x_2_9234) * 3), c_6367[0], c_6367[1], c_6367[2], (if a_6368.is_nan() { 1.0 } else { a_6368 }));
    }

    fn f_heavens_925(&self, s_6420: &R<S8>) {
        let mut w_6421: Ta<f64> = <Ta<f64>>::u();
        let mut P_6422: R<S13> = <R<S13>>::u();
        let mut op_6423: f64 = f64::NAN;
        let mut i_6424: i64 = 0;
        let mut x_6425: i64 = 0;
        let mut y_6426: i64 = 0;
        let mut sy_6427: f64 = f64::NAN;
        let mut a_6428: f64 = f64::NAN;
        let mut su_6429: f64 = f64::NAN;
        let mut sy_3_9264: f64 = f64::NAN;
        let mut a_3_9266: f64 = f64::NAN;
        w_6421 = self.g_HW_6017.clone();
        P_6422 = s_6420.L_.get();
        op_6423 = self.f_clamp_2_0((((((1.0 - (P_6422.d[8].get() * 0.8)) - (P_6422.d[9].get() * 1.3)) - P_6422.d[1].get()) - P_6422.d[10].get()) - P_6422.d[4].get()), 0, 1);
        su_6429 = self.f_clamp_2_0(((((1.0 - P_6422.d[8].get()) - (m::max(0.0, (P_6422.d[9].get() - 0.32)) * 2.3)) - P_6422.d[10].get()) - P_6422.d[1].get()), 0, 1);
        if ((w_6421.get(2) > 0.3) && (op_6423 > 0.05)) {
            i_6424 = 0;;
            'l1: while (i_6424 < 40) {
                x_6425 = (8 + i64f(m::floor((self.f_hsh_622_0((((i_6424 as f64) * 3.3) + 2.0)) * 92.0))));;
                y_6426 = (4 + i64f(m::floor((self.f_hsh_622_0((((i_6424 as f64) * 8.1) + 4.0)) * 21.0))));;
                self.f_dot_913_0(x_6425, y_6426, [220.0, 230.0, 255.0], (((op_6423 * self.f_smooth01_150_0(w_6421.get(2), 0.3, 1)) * (0.35 + (0.5 * self.f_hsh_622_0(((i_6424 as f64) * 1.9))))) * (if ((x_6425 < 62) && (y_6426 < 18)) { 0.6 } else { 1.0 })));
                i_6424 = i_6424 + 1;
            }
        }
        if (w_6421.get(1) > 0.02) {
            self.f_glow_924(32.5, 31.0, 30.0, &self.g_CUR_6013.get(7), ((0.62 * w_6421.get(1)) * (0.35 + (0.65 * su_6429))));
            sy_6427 = (((-16.0 * w_6421.get(0)) + (29.0 * w_6421.get(1))) + (42.0 * w_6421.get(2)));;
            a_6428 = ((su_6429 * m::min(1.0, (w_6421.get(1) * 8.0))) * (1.0 - P_6422.d[4].get()));;
            if (a_6428 > 0.03) {
                self.f_ell_638(32.5, sy_6427, 4.3, 4.3, [255.0, 250.0, 220.0], a_6428);
            }
        }
        if (w_6421.get(2) > 0.02) {
            sy_3_9264 = (22.0 + (22.0 * (1.0 - self.f_smooth01_150_1(w_6421.get(2), 0, 0.95))));;
            a_3_9266 = ((su_6429 * self.f_smooth01_150_2(w_6421.get(2), 0.1, 0.6)) * (1.0 - P_6422.d[4].get()));;
            if (a_3_9266 > 0.03) {
                self.f_glow_924(32.5, sy_3_9264, 13.0, &Arr::<f64>::of(vec![190.0, 214.0, 255.0]), (0.5 * a_3_9266));
                self.f_ell_638(32.5, sy_3_9264, 3.6, 3.6, [248.0, 248.0, 236.0], a_3_9266);
                self.f_dot_913_1(31, (sy_3_9264 - 1.0), [206.0, 214.0, 226.0], a_3_9266);
                self.f_dot_913_1(33, (sy_3_9264 + 1.0), [216.0, 222.0, 232.0], a_3_9266);
            }
        }
    }

    fn f_evOf_161(&self, c_1467: &R<S9>, ident_1468: Sym) -> R<S1> {
        let mut S_1469: R<S6> = <R<S6>>::u();
        let mut a_1470: R<S1> = <R<S1>>::u();
        S_1469 = c_1467.st_.r().ev_.get();
        a_1470 = (if S_1469.clone().some() { S_1469.act_.get() } else { <R<S1>>::u() });
        return (if (a_1470.clone().some() && (a_1470.d_.r().id_.get() == ident_1468)) { a_1470.clone() } else { <R<S1>>::u() });
    }

    fn f_env_151(&self, p_1392: f64, a_1393: f64, b_1394: f64) -> f64 {
        return (self.f_smooth01_150_1(p_1392, 0, a_1393) * (1.0 - self.f_smooth01_150_0(p_1392, b_1394, 1)));
    }

    fn f_dot_913_2(&self, x_6365: f64, y_6366: f64, c_6367: [f64; 3], a_6368: f64) {
        let mut x_2_9234: i64 = 0;
        let mut y_2_9235: i64 = 0;
        x_2_9234 = i64f(m::floor(x_6365));;
        y_2_9235 = i64f(m::floor(y_6366));;
        if ((((x_2_9234 < 1) || (x_2_9234 > 106)) || (y_2_9235 < 1)) || (y_2_9235 > 54)) {
            return;
        }
        self.f_bl_912_0((((y_2_9235 * 128) + x_2_9234) * 3), c_6367[0], c_6367[1], c_6367[2], (if a_6368.is_nan() { 1.0 } else { a_6368 }));
    }

    fn f_tones_927(&self) {
        let l_g_CS_6038 = self.g_CS_6038.sl();
        let mut i_6440: i64 = 0;
        let mut j_6441: i64 = 0;
        i_6440 = 0;
        'l1: while (i_6440 < 5) {
            j_6441 = 0;
            'l2: while (j_6441 < 3) {
                l_g_CS_6038.set(((i_6440 * 3) + j_6441), (self.g_CUR_6013.at(9).get(j_6441) + ((self.g_CUR_6013.at(8).get(j_6441) - self.g_CUR_6013.at(9).get(j_6441)) * (if (i_6440 < 1) { 0.0 } else { (((i_6440 as f64) - 0.6) / 3.4) }))));;
                j_6441 = j_6441 + 1;
            }
            i_6440 = i_6440 + 1;
        }
    }

    fn f_smooth01_150_3(&self, p_1388: f64, a_1389: i64, b_1390: i64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0(((p_1388 - (a_1389 as f64)) / ((b_1390 - a_1389) as f64)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_bl_912_1(&self, i_6360: f64, r_6361: f64, g_6362: f64, b_6363: f64, a_6364: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6360; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6361 - (l_g_fb_5.getif(i_6360) as f64)) * a_6364)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (i_6360 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6362 - (l_g_fb_5.getif((i_6360 + 1.0)) as f64)) * a_6364)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (i_6360 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6363 - (l_g_fb_5.getif((i_6360 + 2.0)) as f64)) * a_6364)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_showCloud_926(&self, A_6430: &Ta<f32>, X_6431: f64, Y_6432: i64, w_6433: i64, a_6434: f64, cs_6435: &Ta<f64>) {
        let mut i_6436: i64 = 0;
        let mut x_6437: f64 = f64::NAN;
        let mut y_6438: f64 = f64::NAN;
        let mut c_6439: f64 = f64::NAN;
        let mut X_2_9267: i64 = 0;
        X_2_9267 = i64f(m::round(X_6431));;
        i_6436 = 0;;
        'l1: while (i_6436 < A_6430.len()) {
            'c1: {
                x_6437 = ((X_2_9267 as f64) + (if (w_6433 < 0) { (-A_6430.get(i_6436)) } else { A_6430.get(i_6436) }));;
                y_6438 = ((Y_6432 as f64) + A_6430.get((i_6436 + 1)));;
                if ((x_6437 < 2.0) || (x_6437 > 110.0)) {
                    break 'c1;
                }
                c_6439 = (A_6430.get((i_6436 + 2)) * 3.0);;
                self.f_bl_912_1((((y_6438 * 128.0) + x_6437) * 3.0), cs_6435.getf(c_6439), cs_6435.getf((c_6439 + 1.0)), cs_6435.getf((c_6439 + 2.0)), a_6434);
            }
            i_6436 = (i_6436 + 3);;
        }
    }

    fn f_nz_879_0(&self, x_6132: f64, y_6133: i64) -> f64 {
        let l_g_NZ_5958 = self.g_NZ_5958.sl();
        return l_g_NZ_5958.get((((i32i((i32i(y_6133) | i32i(0))) & i32i(63)) * 256) + (i32i((i32f((x_6132 + 8192.0)) | i32i(0))) & i32i(255))));
    }

    fn f_wisps_929(&self, s_6457: &R<S8>) {
        let l_g_INX0_5967 = self.g_INX0_5967.sl();
        let l_g_INX1_5968 = self.g_INX1_5968.sl();
        let mut y_6458: i64 = 0;
        let mut x_6459: i64 = 0;
        let mut v_6460: f64 = f64::NAN;
        let mut a_6461: f64 = f64::NAN;
        let mut d_6462: f64 = f64::NAN;
        let mut c_6463: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6464: Arr<f64> = <Arr<f64>>::u();
        a_6461 = s_6457.L_.r().d[12].get();
        d_6462 = (s_6457.dr_.get() * 1.6);
        c_6463 = self.g_CUR_6013.get(8);
        c2_6464 = self.g_CUR_6013.get(9);
        y_6458 = 3;;
        'l1: while (y_6458 < 17) {
            x_6459 = l_g_INX0_5967.geti(y_6458);;
            'l2: while (x_6459 <= l_g_INX1_5968.geti(y_6458)) {
                v_6460 = (((self.f_nz_879_0(((((x_6459 as f64) * 0.75) - d_6462) + ((y_6458 as f64) * 2.4)), ((y_6458 * 3) + 14)) - 0.7) + ((a_6461 - 1.0) * 0.3)) - (((y_6458 - 9).abs() as f64) * 0.012));;
                if (v_6460 > 0.0) {
                    self.f_bl_912_0((((y_6458 * 128) + x_6459) * 3), (if (v_6460 > 0.05) { c_6463.get(0) } else { ((c_6463.get(0) + c2_6464.get(0)) / 2.0) }), (if (v_6460 > 0.05) { c_6463.get(1) } else { ((c_6463.get(1) + c2_6464.get(1)) / 2.0) }), (if (v_6460 > 0.05) { c_6463.get(2) } else { ((c_6463.get(2) + c2_6464.get(2)) / 2.0) }), m::min(0.72, (v_6460 * 12.0)));
                }
                x_6459 = x_6459 + 1;
            }
            y_6458 = y_6458 + 1;
        }
    }

    fn f_nz_879_1(&self, x_6132: f64, y_6133: f64) -> f64 {
        let l_g_NZ_5958 = self.g_NZ_5958.sl();
        return l_g_NZ_5958.get((((i32i((i32f(y_6133) | i32i(0))) & i32i(63)) * 256) + (i32i((i32f((x_6132 + 8192.0)) | i32i(0))) & i32i(255))));
    }

    fn f_overcast2_928(&self, s_6442: &R<S8>) {
        let l_g_INX0_5967 = self.g_INX0_5967.sl();
        let l_g_INX1_5968 = self.g_INX1_5968.sl();
        let mut P_6443: R<S13> = <R<S13>>::u();
        let mut w_6444: Ta<f64> = <Ta<f64>>::u();
        let mut y_6445: i64 = 0;
        let mut x_6446: i64 = 0;
        let mut i_6447: i64 = 0;
        let mut v_6448: f64 = f64::NAN;
        let mut f_6449: f64 = f64::NAN;
        let mut a_6450: f64 = f64::NAN;
        let mut d_6451: f64 = f64::NAN;
        let mut oc_6452: f64 = f64::NAN;
        let mut c0_6453: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6454: Arr<f64> = <Arr<f64>>::u();
        let mut q_6455: f64 = f64::NAN;
        let mut dp_6456: f64 = f64::NAN;
        let mut f_2_9275: f64 = f64::NAN;
        P_6443 = s_6442.L_.get();
        w_6444 = s_6442.w_.get();
        d_6451 = s_6442.dr_.get();
        oc_6452 = m::min(1.0, P_6443.d[9].get());
        c0_6453 = self.g_CUR_6013.get(9);
        c1_6454 = self.g_CUR_6013.get(8);
        q_6455 = (((((20.0 * w_6444.get(5)) + (40.0 * w_6444.get(8))) + (9.0 * w_6444.get(9))) + (52.0 * w_6444.get(6))) + (31.0 * w_6444.get(7)));
        dp_6456 = ((((17.0 + (9.0 * w_6444.get(6))) + (5.0 * w_6444.get(5))) - (4.0 * w_6444.get(7))) - (2.0 * w_6444.get(3)));
        y_6445 = 1;;
        'l1: while (y_6445 < 31) {
            x_6446 = l_g_INX0_5967.geti(y_6445);;
            'l2: while (x_6446 <= l_g_INX1_5968.geti(y_6445)) {
                'c2: {
                    v_6448 = self.f_nz_879_1(((((x_6446 as f64) * 0.8) - (d_6451 * 0.8)) + q_6455), ((((y_6445 as f64) * 1.5) + 9.0) + q_6455));;
                    a_6450 = (self.f_clamp_2_0(((((dp_6456 + ((v_6448 - 0.5) * 26.0)) - (y_6445 as f64)) / 5.0) + ((w_6444.get(3) + w_6444.get(8)) * 0.3)), 0, 1) * oc_6452);;
                    if (a_6450 < 0.02) {
                        break 'c2;
                    }
                    f_6449 = self.f_clamp_2_0(((0.5 + ((self.f_nz_879_1((((((x_6446 as f64) * 0.8) - (d_6451 * 0.9)) + 60.0) + q_6455), (((y_6445 as f64) * 2.2) + q_6455)) - 0.5) * 1.5)) + (((y_6445 - 12) as f64) * 0.014)), 0, 1);;
                    f_2_9275 = ((i64f(m::floor((f_6449 * 4.99))) as f64) / 4.0);;
                    i_6447 = (((y_6445 * 128) + x_6446) * 3);;
                    a_6450 = (a_6450 * 0.86);;
                    self.f_bl_912_0(i_6447, (c0_6453.get(0) + ((c1_6454.get(0) - c0_6453.get(0)) * f_2_9275)), (c0_6453.get(1) + ((c1_6454.get(1) - c0_6453.get(1)) * f_2_9275)), (c0_6453.get(2) + ((c1_6454.get(2) - c0_6453.get(2)) * f_2_9275)), a_6450);
                }
                x_6446 = x_6446 + 1;
            }
            y_6445 = y_6445 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1388: i64, a_1389: i64, b_1390: i64) -> f64 {
        let mut t_1391: f64 = f64::NAN;
        t_1391 = self.f_clamp_2_0((((p_1388 - a_1389) as f64) / ((b_1390 - a_1389) as f64)), 0, 1);
        return ((t_1391 * t_1391) * (3.0 - (2.0 * t_1391)));
    }

    fn f_stormMass_930(&self, s_6465: &R<S8>) {
        let l_g_INX1_5968 = self.g_INX1_5968.sl();
        let mut x_6466: i64 = 0;
        let mut y_6467: i64 = 0;
        let mut v_6468: f64 = f64::NAN;
        let mut a_6469: f64 = f64::NAN;
        let mut f_6470: f64 = f64::NAN;
        let mut d_6471: f64 = f64::NAN;
        let mut m_6472: f64 = f64::NAN;
        let mut c0_6473: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6474: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9283: f64 = f64::NAN;
        d_6471 = (s_6465.dr_.get() * 0.9);
        m_6472 = s_6465.L_.r().d[1].get();
        c0_6473 = self.g_CUR_6013.get(9);
        c1_6474 = self.g_CUR_6013.get(8);
        x_6466 = 2;;
        'l1: while (x_6466 < 120) {
            f_6470 = (((((19.0 + (13.0 * self.f_smooth01_150_4(x_6466, 44, 84))) - (3.0 * self.f_smooth01_150_4(x_6466, 16, 40))) + ((self.f_nz_879_0((((x_6466 as f64) * 1.87) - d_6471), 20) - 0.5) * 9.0)) + ((self.f_nz_879_0((((x_6466 as f64) * 4.63) - (d_6471 * 1.3)), 40) - 0.5) * 4.0)) - ((1.0 - m_6472) * 36.0));;
            y_6467 = 1;;
            'l2: while ((y_6467 as f64) < m::min(31.0, f_6470)) {
                'c2: {
                    if (x_6466 > l_g_INX1_5968.geti(y_6467)) {
                        break 'c2;
                    }
                    v_6468 = m::min(1.0, ((f_6470 - (y_6467 as f64)) / 2.0));;
                    a_6469 = self.f_clamp_2_0((((0.42 + ((self.f_nz_879_1(((((x_6466 as f64) * 0.8) - ((y_6467 as f64) * 0.9)) - d_6471), (((y_6467 as f64) * 1.7) + 5.0)) - 0.5) * 1.5)) + (if ((f_6470 - (y_6467 as f64)) < 2.4) { 0.3 } else { 0.0 })) - ((f_6470 - (y_6467 as f64)) * 0.008)), 0, 1);;
                    a_2_9283 = ((i64f(m::floor((a_6469 * 4.99))) as f64) / 4.0);;
                    self.f_bl_912_0((((y_6467 * 128) + x_6466) * 3), (c0_6473.get(0) + ((c1_6474.get(0) - c0_6473.get(0)) * a_2_9283)), (c0_6473.get(1) + ((c1_6474.get(1) - c0_6473.get(1)) * a_2_9283)), (c0_6473.get(2) + ((c1_6474.get(2) - c0_6473.get(2)) * a_2_9283)), (v_6468 * 0.96));
                }
                y_6467 = y_6467 + 1;
            }
            x_6466 = x_6466 + 1;
        }
    }

    fn f_lum_601(&self, c_3878: &Arr<f64>) -> f64 {
        return ((((c_3878.get(0) * 0.3) + (c_3878.get(1) * 0.59)) + (c_3878.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3879: &R<S14>, hw_3880: &Ta<f64>, sky_3881: &Arr<Arr<f64>>, tones_3882: &Arr<Arr<f64>>) {
        let mut c_3883: Ta<f64> = <Ta<f64>>::u();
        let mut i_3884: i64 = 0;
        let mut n_3885: i64 = 0;
        let mut u_3886: f64 = f64::NAN;
        let mut k_3887: i64 = 0;
        let mut a_3888: Arr<f64> = <Arr<f64>>::u();
        let mut b_3889: Arr<f64> = <Arr<f64>>::u();
        let mut s_3890: f64 = f64::NAN;
        let mut g_3891: f64 = f64::NAN;
        let mut u_2_8306: f64 = f64::NAN;
        let mut u_4_8308: f64 = f64::NAN;
        let mut n_2_8310: i64 = 0;
        let mut n_3_8311: i64 = 0;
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
                n_2_8310 = 0;;
                'l3: while (n_2_8310 < 3) {
                    c_3883.set(((i_3884 * 3) + n_2_8310), (((vg(&self.g_RAMP_3709.at(0).at(i_3884), n_2_8310) * hw_3880.get(0)) + (vg(&self.g_RAMP_3709.at(1).at(i_3884), n_2_8310) * hw_3880.get(1))) + (vg(&self.g_RAMP_3709.at(2).at(i_3884), n_2_8310) * hw_3880.get(2))));;
                    n_2_8310 = n_2_8310 + 1;
                }
                if sky_3881.clone().some() {
                    a_3888 = sky_3881.get(0);;
                    b_3889 = sky_3881.get((sky_3881.len() - 1));;
                    f_3879.q_.r().set(0, c_3883.get((i_3884 * 3)));;
                    f_3879.q_.r().set(1, c_3883.get(((i_3884 * 3) + 1)));;
                    f_3879.q_.r().set(2, c_3883.get(((i_3884 * 3) + 2)));;
                    u_2_8306 = ((i_3884 as f64) / 7.0);;
                    g_3891 = (self.f_lum_601(&f_3879.q_.get()) / ((self.f_lum_601(&a_3888) * (1.0 - u_2_8306)) + (self.f_lum_601(&b_3889) * u_2_8306)));;
                    n_3_8311 = 0;;
                    'l4: while (n_3_8311 < 3) {
                        s_3890 = m::min(255.0, (((a_3888.get(n_3_8311) * (1.0 - u_2_8306)) + (b_3889.get(n_3_8311) * u_2_8306)) * g_3891));;
                        { let t0 = ((i_3884 * 3) + n_3_8311); let t1 = c_3883.get(t0); let t2 = (t1 + ((s_3890 - c_3883.get(((i_3884 * 3) + n_3_8311))) * f_3879.tint_.get())); c_3883.set(t0, t2);  };
                        n_3_8311 = n_3_8311 + 1;
                    }
                }
            }
            i_3884 = i_3884 + 1;
        }
        'l5: while (i_3884 < 11) {
            u_4_8308 = vg(&([0.5, 0.85, 1.0]), (i_3884 - 8));;
            c_3883.set((i_3884 * 3), (c_3883.get(21) + ((255.0 - c_3883.get(21)) * u_4_8308)));;
            c_3883.set(((i_3884 * 3) + 1), (c_3883.get(22) + ((251.0 - c_3883.get(22)) * u_4_8308)));;
            c_3883.set(((i_3884 * 3) + 2), (c_3883.get(23) + (((240.0 + (14.0 * hw_3880.get(2))) - c_3883.get(23)) * u_4_8308)));;
            i_3884 = i_3884 + 1;
        }
    }

    fn f_boil_600(&self, f_3845: &R<S14>, hw_3846: &Ta<f64>) {
        let mut m_3847: R<S22> = <R<S22>>::u();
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
        let mut q_2_8293: f64 = f64::NAN;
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
        hu_3875 = hw_3846.get(1);
        hd_3876 = (hw_3846.get(0) + hw_3846.get(2));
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
                    q_2_8293 = (((j_3862 as f64) * s_3850) + (i_3861 as f64));;
                    a_3865 = ((A_3851.getf(q_2_8293) * (1.0 - u_3863)) * (1.0 - v_3864));;
                    b_3866 = ((A_3851.getf((q_2_8293 + 1.0)) * u_3863) * (1.0 - v_3864));;
                    c_3867 = ((A_3851.getf((q_2_8293 + s_3850)) * (1.0 - u_3863)) * v_3864);;
                    d_3868 = ((A_3851.getf(((q_2_8293 + s_3850) + 1.0)) * u_3863) * v_3864);;
                    e_3869 = (((a_3865 + b_3866) + c_3867) + d_3868);;
                    if (e_3869 < 0.05) {
                        m_3847.a_.r().setif(p_3857, 0);;
                        break 'c2;
                    }
                    m_3847.a_.r().setf(p_3857, (if (e_3869 > 0.72) { 1.0 } else { ((e_3869 - 0.05) * 1.49) }));;
                    m_3847.t_.r().setf(p_3857, (((((((H_3852.getf(q_2_8293) * a_3865) + (H_3852.getf((q_2_8293 + 1.0)) * b_3866)) + (H_3852.getf((q_2_8293 + s_3850)) * c_3867)) + (H_3852.getf(((q_2_8293 + s_3850) + 1.0)) * d_3868)) * hd_3876) + (((((U_3853.getf(q_2_8293) * a_3865) + (U_3853.getf((q_2_8293 + 1.0)) * b_3866)) + (U_3853.getf((q_2_8293 + s_3850)) * c_3867)) + (U_3853.getf(((q_2_8293 + s_3850) + 1.0)) * d_3868)) * hu_3875)) / e_3869));;
                }
                x_3855 = x_3855 + 1;
            }
            y_3856 = (y_3856 + ((if tr(f_3845.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3845.row_.set(((r_3854 + 1.0) % 3.0));;
        f_3845.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3892: &R<S14>, x_3893: i64) -> f64 {
        return f_3892.ground_.get();
    }

    fn f_rain_604(&self, f_3894: &R<S14>, buf_3895: &Ta<u8>, bw_3896: f64, bh_3897: f64, X_3898: i64, mask_3899: &Arr<f64>) {
        let mut m_3900: R<S22> = <R<S22>>::u();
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

    fn f_put_606(&self, x_3948: i64, y_3949: f64, a_3950: f64, f_3917: &R<S14>) {
        if (f_3917.pn_.get() < 200.0) {
            f_3917.pp_.r().setif((f_3917.pn_.get() * 2.0), x_3948);;
            f_3917.pp_.r().setf(((f_3917.pn_.get() * 2.0) + 1.0), y_3949);;
            { let t0 = f_3917.pa_.get(); let t2 = {  let t1 = f_3917.pn_.get(); let n_ = t1 + 1.0; f_3917.pn_.set(n_); t1 }; let t3 = a_3950; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3917: &R<S14>, X_3918: i64, bw_3919: f64, bh_3920: f64, mask_3921: &Arr<f64>) {
        let mut m_3922: R<S22> = <R<S22>>::u();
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
        x_3_8332 = best_3942;;
        k_3_8334 = (x_3_8332 - X_3918);;
        y0_3_8340 = (m_3922.Y_.get() + (m_3922.by_.r().geti(k_3_8334) as f64));;
        g_3_8342 = self.f_gnd_603(&f_3917, x_3_8332);;
        f_3917.bx_.set((x_3_8332 as f64));;
        f_3917.by_.set(y0_3_8340);;
        n_3_8344 = (g_3_8342 - y0_3_8340);;
        lean_2_8329 = ((self.f_R_607(sd_3923, &r_3934) - 0.5) * 0.7);;
        v_3_8350 = 0.0;;
        run_2_8330 = 0;;
        xx_3944 = (x_3_8332 as f64);;
        d_3931 = (if (self.f_R_607(sd_3923, &r_3934) < 0.5) { (-1) } else { 1 });;
        y_3_8347 = (y0_3_8340 - 3.0);;
        'l3: while (y_3_8347 < g_3_8342) {
            if ({ let o_ = run_2_8330; run_2_8330 = o_ - 1; o_ } <= 0) {
                d_3931 = (if (m::abs((xx_3944 - (x_3_8332 as f64))) > (3.0 + (n_3_8344 * 0.2))) { (if (xx_3944 > (x_3_8332 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3923, &r_3934) < 0.72) { (-d_3931) } else { d_3931 }) });;
                k_4_8335 = self.f_R_607(sd_3923, &r_3934);;
                v_3_8350 = (((d_3931 as f64) * (if (k_4_8335 < 0.3) { 0.2 } else { (if (k_4_8335 < 0.65) { 0.5 } else { (if (k_4_8335 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8329);;
                run_2_8330 = (if ((v_3_8350 * v_3_8350) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 3.6)))) });;
            }
            i_3924 = i64f(m::round(xx_3944));;
            xx_3944 = self.f_cl_590_3((xx_3944 + v_3_8350), (f_3917.x0_.get() + 1.0), (f_3917.x1_.get() - 2.0));;
            k_5_8336 = i64f(m::round(xx_3944));;
            self.f_put_606(i_3924, y_3_8347, (if (y_3_8347 < y0_3_8340) { (0.35 + (0.2 * ((y_3_8347 - y0_3_8340) + 3.0))) } else { 1.0 }), &f_3917);
            if ((k_5_8336 - i_3924).abs() > 1) {
                bn_3935 = (i_3924 + (if (k_5_8336 > i_3924) { 1 } else { (-1) }));;
                'l4: while (bn_3935 != k_5_8336) {
                    self.f_put_606(bn_3935, y_3_8347, (if (y_3_8347 < y0_3_8340) { 0.4 } else { 1.0 }), &f_3917);
                    bn_3935 = (bn_3935 + (if (k_5_8336 > i_3924) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3940.push([(i_3924 as f64), y_3_8347, v_3_8350]);
            y_3_8347 = y_3_8347 + 1.0;
        }
        bn_3_8357 = (if (n_3_8344 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3923, &r_3934) * 2.99)))) });;
        i_3_8355 = 0;;
        'l5: while (i_3_8355 < bn_3_8357) {
            'c5: {
                k_6_8337 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8355 as f64) + (self.f_R_607(sd_3923, &r_3934) * 0.8))) / (bn_3_8357 as f64))) * n_3_8344))));;
                if (k_6_8337 >= (S_3940.len() - 2)) {
                    break 'c5;
                }
                bx_3936 = S_3940.at(k_6_8337)[0];;
                by_3937 = S_3940.at(k_6_8337)[1];;
                d_2_8353 = (if ((i_3_8355 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3923, 3) < 0.5) {
                    d_2_8353 = (-d_2_8353);;
                }
                len_3938 = m::min(((g_3_8342 - 1.0) - by_3937), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3923, &r_3934))) * n_3_8344)))) as f64));;
                v_4_8351 = ((d_2_8353 as f64) * (0.8 + (self.f_R_607(sd_3923, &r_3934) * 0.7)));;
                xx_2_8352 = (bx_3936 + (d_2_8353 as f64));;
                y_4_8348 = 1;;
                'l6: while ((y_4_8348 as f64) <= len_3938) {
                    self.f_put_606(i64f(m::round(xx_2_8352)), (by_3937 + (y_4_8348 as f64)), (0.72 - ((0.5 * (y_4_8348 as f64)) / len_3938)), &f_3917);
                    k_7_8338 = i64f(m::round(xx_2_8352));;
                    xx_2_8352 = (xx_2_8352 + (v_4_8351 * (0.45 + (1.0 * self.f_R_607(sd_3923, &r_3934)))));;
                    if ((((i64f(m::round(xx_2_8352)) - k_7_8338)).abs() > 1) && ((y_4_8348 as f64) < len_3938)) {
                        self.f_put_606((k_7_8338 + d_2_8353), (by_3937 + (y_4_8348 as f64)), (0.66 - ((0.5 * (y_4_8348 as f64)) / len_3938)), &f_3917);
                    }
                    y_4_8348 = y_4_8348 + 1;
                }
            }
            i_3_8355 = i_3_8355 + 1;
        }
    }

    fn f_dot_609(&self, x_3971: i64, y_3972: i64, r_3973: f64, g_3974: f64, bl_3975: f64, a_3976: f64, f_3951: &R<S14>, bh_3954: f64, mask_3957: &Arr<f64>, bw_3953: f64, buf_3952: &Ta<u8>) {
        let mut j_7059: f64 = f64::NAN;
        if ((((((x_3971 as f64) < f_3951.x0_.get()) || ((x_3971 as f64) >= f_3951.x1_.get())) || ((y_3972 as f64) < f_3951.y0_.get())) || ((y_3972 as f64) >= bh_3954)) || (mask_3957.clone().some() && !tr(mask_3957.getf((((y_3972 as f64) * bw_3953) + (x_3971 as f64)))))) {
            return;
        }
        j_7059 = ((((y_3972 as f64) * bw_3953) + (x_3971 as f64)) * 3.0);;
        { let t0 = j_7059; let t1 = buf_3952.getif(t0); let t2 = ((t1 as f64) + ((r_3973 - (buf_3952.getif(j_7059) as f64)) * a_3976)); buf_3952.setf(t0, t2);  };
        { let t3 = (j_7059 + 1.0); let t4 = buf_3952.getif(t3); let t5 = ((t4 as f64) + ((g_3974 - (buf_3952.getif((j_7059 + 1.0)) as f64)) * a_3976)); buf_3952.setf(t3, t5);  };
        { let t6 = (j_7059 + 2.0); let t7 = buf_3952.getif(t6); let t8 = ((t7 as f64) + ((bl_3975 - (buf_3952.getif((j_7059 + 2.0)) as f64)) * a_3976)); buf_3952.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3951: &R<S14>, buf_3952: &Ta<u8>, bw_3953: f64, bh_3954: f64, X_3955: i64, hw_3956: &Ta<f64>, mask_3957: &Arr<f64>) {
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
        let mut q_2_8365: f64 = f64::NAN;
        b_3964 = f_3951.bolt_.get();
        core_3965 = m::min(1.0, (b_3964 * 1.25));
        hr_3966 = (210.0 + (45.0 * hw_3956.get(1)));
        hg_3967 = 200;
        hb_3968 = (255.0 - (40.0 * hw_3956.get(1)));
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
                    q_2_8365 = self.f_cl_590_0(((b_3964 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3959, y_3960, (hr_3966 + ((255.0 - hr_3966) * q_2_8365)), ((hg_3967 as f64) + (((254 - hg_3967) as f64) * q_2_8365)), (hb_3968 + ((246.0 - hb_3968) * q_2_8365)), (core_3965 * a_3961), &f_3951, bh_3954, &mask_3957, bw_3953, &buf_3952);
                }
                i_3958 = i_3958 + 1;
            }
            k_3963 = k_3963 + 1;
        }
    }

    fn f_draw_610(&self, f_3977: &R<S14>, buf_3978: &Ta<u8>, bw_3979: f64, bh_3980: f64, hw_3981: &Ta<f64>, sky_3982: &Arr<Arr<f64>>, tones_3983: &Arr<Arr<f64>>, mask_3984: &Arr<f64>) {
        let mut m_3985: R<S22> = <R<S22>>::u();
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
        let mut E_4008: R<S23> = <R<S23>>::u();
        let mut L_4009: f64 = f64::NAN;
        let mut M_4010: f64 = f64::NAN;
        let mut R_4011: f64 = f64::NAN;
        let mut lv_4012: f64 = f64::NAN;
        let mut hz_4013: Arr<f64> = <Arr<f64>>::u();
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
        let mut E_2_8384: R<S23> = <R<S23>>::u();
        let mut q_2_8385: f64 = f64::NAN;
        let mut p_3_8387: f64 = f64::NAN;
        let mut j_3_8390: f64 = f64::NAN;
        let mut i_3_8394: f64 = f64::NAN;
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
        self.f_ramp_602(&f_3977, &hw_3981, &sky_3982, &tones_3983);
        self.f_boil_600(&f_3977, &hw_3981);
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
            R_2_8368 = ((10.0 * m_3985.sy_.get()) + 1.5);;
            y_3992 = 0;;
            'l2: while ((y_3992 as f64) < h_3988) {
                v_3_8374 = ((((y_3992 as f64) + Y_3990) - f_3977.fy_.get()) / R_2_8368);;
                if (v_3_8374 > 0.0) {
                    v_3_8374 = (v_3_8374 * 1.15);;
                }
                m_3985.gy_.r().set(y_3992, m::exp(((-v_3_8374) * v_3_8374)));;
                y_3992 = y_3992 + 1;
            }
        } else {
            F_4005 = 0.0;;
        }
        xa_4003 = m::max((-L_4009), (f_3977.x0_.get() - (X_3989 as f64)));;
        xb_4004 = m::min((w_3987 + M_4010), (f_3977.x1_.get() - (X_3989 as f64)));;
        y_3_8381 = m::max(0.0, (f_3977.y0_.get() - Y_3990));;
        'l3: while (((y_3_8381 < h_3988) && ((y_3_8381 + Y_3990) < f_3977.y1_.get())) && ((y_3_8381 + Y_3990) < bh_3980)) {
            H_4002 = (if hz_4013.clone().some() { (f_3977.haze_.get() * self.f_cl_590_0(((y_3_8381 - (20.0 * m_3985.sy_.get())) / (14.0 * m_3985.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8371 = xa_4003;;
            'l4: while (x_3_8371 < xb_4004) {
                'c4: {
                    e_2_8367 = 0.0;;
                    if ((x_3_8371 < 0.0) || (x_3_8371 >= w_3987)) {
                        E_4008 = m_3985.en_.r().get((if (x_3_8371 < 0.0) { 0 } else { 1 }));;
                        q_4000 = (if (x_3_8371 < 0.0) { (((y_3_8381 * L_4009) - 1.0) - x_3_8371) } else { (((y_3_8381 * M_4010) + x_3_8371) - w_3987) });;
                        if (E_4008.k_.r().getf(q_4000) == 0.0) {
                            break 'c4;
                        }
                        p_3993 = (E_4008.p_.r().getif(q_4000) as f64);;
                        a_3994 = (m_3985.a_.r().getf(p_3993) * E_4008.k_.r().getf(q_4000));;
                        e_2_8367 = E_4008.m_.r().getf((if (x_3_8371 < 0.0) { (-1.0 - x_3_8371) } else { (x_3_8371 - w_3987) }));;
                    } else {
                        p_3993 = ((y_3_8381 * w_3987) + x_3_8371);;
                        a_3994 = m_3985.a_.r().getf(p_3993);;
                        if (Z_4007 > 0.0) {
                            a_3994 = (a_3994 * (1.0 - (Z_4007 * m_3985.F_.r().getf(p_3993))));;
                            if (x_3_8371 < 3.0) {
                                p_3993 = (p_3993 + (3.0 - x_3_8371));;
                            } else {
                                if (x_3_8371 > (w_3987 - 4.0)) {
                                    p_3993 = (p_3993 - ((x_3_8371 - w_3987) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3994 == 0.0) {
                        break 'c4;
                    }
                    j_3998 = ((((y_3_8381 + Y_3990) * bw_3979) + x_3_8371) + (X_3989 as f64));;
                    if (mask_3984.clone().some() && !tr(mask_3984.getf(j_3998))) {
                        break 'c4;
                    }
                    v_4_8375 = (m_3985.t_.r().getf(p_3993) * 7.4);;
                    if (e_2_8367 != 0.0) {
                        v_4_8375 = (v_4_8375 + ((E_4008.v_.r().getf(q_4000) - v_4_8375) * e_2_8367));;
                    }
                    g_3996 = 0.0;;
                    if (F_4005 > 0.0) {
                        g_3996 = (m_3985.gx_.r().getf((x_3_8371 + 50.0)) * m_3985.gy_.r().getf(y_3_8381));;
                        v_4_8375 = (v_4_8375 + ((F_4005 * ((g_3996 * (2.1 + (0.5 * v_4_8375))) + 0.45)) * (if tr(lv_4012) { 0.55 } else { 1.0 })));;
                        g_3996 = (g_3996 * (F_4005 * 0.35));;
                    }
                    if tr(lv_4012) {
                        if (a_3994 < 0.5) {
                            break 'c4;
                        }
                        a_3994 = 1.0;;
                        v_5_8376 = ((((i64f(m::floor(((v_4_8375 / 8.0) * lv_4012))) as f64) + 0.5) / lv_4012) * 7.99);;
                        if ((v_5_8376 > 7.99) && (F_4005 == 0.0)) {
                            v_5_8376 = 7.99;;
                        }
                        k_3999 = (v_5_8376 - ((i32f(v_5_8376) | i32i(0)) as f64));;
                        i_3997 = (i32f(v_5_8376) | i32i(0));;
                    } else {
                        i_3997 = (i32f(v_4_8375) | i32i(0));;
                        v_4_8375 = (v_4_8375 - (i_3997 as f64));;
                        k_3999 = (if (i_3997 > 6) { v_4_8375 } else { (if (v_4_8375 > 0.68) { ((v_4_8375 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8377 = (c_3986.getf(q_4000) + ((c_3986.getf((q_4000 + 3.0)) - c_3986.getf(q_4000)) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_6_8377 = (v_6_8377 + ((hz_4013.get(0) - v_6_8377) * n_4001));;
                    }
                    { let t0 = j_3998; let t1 = buf_3978.getif(t0); let t2 = ((t1 as f64) + ((v_6_8377 - (buf_3978.getif(j_3998) as f64)) * a_3994)); buf_3978.setf(t0, t2);  };
                    v_7_8378 = (c_3986.getf((q_4000 + 1.0)) + ((c_3986.getf((q_4000 + 4.0)) - c_3986.getf((q_4000 + 1.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_7_8378 = (v_7_8378 + ((hz_4013.get(1) - v_7_8378) * n_4001));;
                    }
                    { let t3 = (j_3998 + 1.0); let t4 = buf_3978.getif(t3); let t5 = ((t4 as f64) + ((v_7_8378 - (buf_3978.getif((j_3998 + 1.0)) as f64)) * a_3994)); buf_3978.setf(t3, t5);  };
                    v_8_8379 = (c_3986.getf((q_4000 + 2.0)) + ((c_3986.getf((q_4000 + 5.0)) - c_3986.getf((q_4000 + 2.0))) * k_3999));;
                    if (n_4001 > 0.0) {
                        v_8_8379 = (v_8_8379 + ((hz_4013.get(2) - v_8_8379) * n_4001));;
                    }
                    { let t6 = (j_3998 + 2.0); let t7 = buf_3978.getif(t6); let t8 = ((t7 as f64) + ((v_8_8379 - (buf_3978.getif((j_3998 + 2.0)) as f64)) * a_3994)); buf_3978.setf(t6, t8);  };
                }
                x_3_8371 = x_3_8371 + 1.0;
            }
            y_3_8381 = y_3_8381 + 1.0;
        }
        if ((m_3985.c_.get() == 2.0) && (Y_3990 > f_3977.y0_.get())) {
            y_4_8382 = f_3977.y0_.get();;
            'l5: while (y_4_8382 < Y_3990) {
                x_4_8372 = f_3977.x0_.get();;
                'l6: while (x_4_8372 < f_3977.x1_.get()) {
                    'c6: {
                        p_3_8387 = (x_4_8372 - (X_3989 as f64));;
                        if ((p_3_8387 < (-L_4009)) || (p_3_8387 >= (w_3987 + M_4010))) {
                            break 'c6;
                        }
                        if ((p_3_8387 < 0.0) || (p_3_8387 >= w_3987)) {
                            E_2_8384 = m_3985.en_.r().get((if (p_3_8387 < 0.0) { 0 } else { 1 }));;
                            q_2_8385 = (if (p_3_8387 < 0.0) { (-1.0 - p_3_8387) } else { (p_3_8387 - w_3987) });;
                            if ((E_2_8384.k_.r().getf(q_2_8385) * m_3985.a_.r().get(E_2_8384.p_.r().getif(q_2_8385))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3985.a_.r().getf(p_3_8387) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8390 = (((y_4_8382 * bw_3979) + x_4_8372) * 3.0);;
                        if (mask_3984.clone().some() && !tr(mask_3984.getf((j_3_8390 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8394 = (((Y_3990 * bw_3979) + x_4_8372) * 3.0);;
                        buf_3978.setif(j_3_8390, buf_3978.getif(i_3_8394));;
                        buf_3978.setif((j_3_8390 + 1.0), buf_3978.getif((i_3_8394 + 1.0)));;
                        buf_3978.setif((j_3_8390 + 2.0), buf_3978.getif((i_3_8394 + 2.0)));;
                    }
                    x_4_8372 = x_4_8372 + 1.0;
                }
                y_4_8382 = y_4_8382 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3711.getf(f_3977.bs_.get())) && (f_3977.ub_.get() < 0.3)) && !same(f_3977.bid_.get(), f_3977.nb_.get())) {
            self.f_forge_605(&f_3977, X_3989, bw_3979, bh_3980, &mask_3984);
        }
        if (f_3977.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3977, &buf_3978, bw_3979, bh_3980, X_3989, &hw_3981, &mask_3984);
        }
    }

    fn f_rainbow_931(&self, s_6475: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_INX0_5967 = self.g_INX0_5967.sl();
        let mut b_6476: f64 = f64::NAN;
        let mut a_6477: f64 = f64::NAN;
        let mut x_6478: i64 = 0;
        let mut y_6479: i64 = 0;
        let mut d_6480: f64 = f64::NAN;
        b_6476 = s_6475.bow_.get();
        a_6477 = (if (b_6476 < 0.0) { 0.0 } else { (((self.f_smooth01_150_3(b_6476, 7, 14) * (1.0 - self.f_smooth01_150_3(b_6476, 84, 95))) * 0.62) * l_g_HW_6017.get(0)) });
        if (a_6477 < 0.01) {
            return;
        }
        y_6479 = 3;;
        'l1: while (y_6479 < 31) {
            x_6478 = l_g_INX0_5967.geti(y_6479);;
            'l2: while (x_6478 < 100) {
                'c2: {
                    d_6480 = (33.0 - m::sqrt(((((x_6478 - 51) * (x_6478 - 51)) + ((y_6479 - 37) * (y_6479 - 37))) as f64)));;
                    if ((d_6480 < 0.0) || (d_6480 >= 6.0)) {
                        break 'c2;
                    }
                    self.f_bl_912_0((((y_6479 * 128) + x_6478) * 3), self.g_BOWC_6043.at((i32f(d_6480) | i32i(0)))[0], self.g_BOWC_6043.at((i32f(d_6480) | i32i(0)))[1], self.g_BOWC_6043.at((i32f(d_6480) | i32i(0)))[2], a_6477);
                }
                x_6478 = x_6478 + 1;
            }
            y_6479 = y_6479 + 1;
        }
    }

    fn f_rainCloud_936(&self, s_6529: &R<S8>) {
        let l_g_INX1_5968 = self.g_INX1_5968.sl();
        let l_g_CS_6038 = self.g_CS_6038.sl();
        let mut a_6530: f64 = f64::NAN;
        let mut i_6531: i64 = 0;
        let mut x_6532: i64 = 0;
        let mut y_6533: f64 = f64::NAN;
        let mut X_6534: f64 = f64::NAN;
        let mut t_6535: f64 = f64::NAN;
        let mut b_6536: f64 = f64::NAN;
        let mut f_6537: f64 = f64::NAN;
        let mut c_6538: i64 = 0;
        let mut u_6539: i64 = 0;
        let mut p_6540: i64 = 0;
        a_6530 = self.f_smooth01_150_3(s_6529.L_.r().d[8].get(), 0, 1);
        if (a_6530 < 0.01) {
            return;
        }
        X_6534 = ((32.0 + ((1.0 - a_6530) * 78.0)) + (2.0 * m::sin((s_6529.t_.get() * 0.12))));;
        i_6531 = 0;;
        'l1: while (i_6531 < 56) {
            u_6539 = 34.min(i64f(m::floor((((i_6531 * 34) as f64) / 55.0))));;
            t_6535 = (self.g_RCT_6049.get(u_6539) + 2.0);;
            b_6536 = ((self.g_RCB_6050.get(u_6539) + 1.0) + ((if (self.f_nz_879_0((((i_6531 * 5) as f64) + (s_6529.t_.get() * 1.5)), 3) > 0.62) { 1 } else { 0 }) as f64));;
            x_6532 = i64f(m::round((X_6534 + (i_6531 as f64))));;
            if (x_6532 > 96) {
                break 'l1;
            }
            y_6533 = t_6535;;
            'l2: while (y_6533 <= b_6536) {
                'c2: {
                    if ((x_6532 > l_g_INX1_5968.getif(y_6533)) || (x_6532 < 2)) {
                        break 'c2;
                    }
                    f_6537 = ((((y_6533 - 2.0) - ((t_6535 - 2.0) * 0.55)) / 14.0) + ((self.f_nz_879_1((((i_6531 as f64) * 1.5) + 30.0), ((y_6533 * 1.6) + 8.0)) - 0.5) * 0.7));;
                    c_6538 = (if (y_6533 > (b_6536 - 2.0)) { 0 } else { (if (f_6537 < 0.3) { 4 } else { (if (f_6537 < 0.5) { 3 } else { (if (f_6537 < 0.72) { 2 } else { 1 }) }) }) });;
                    p_6540 = (c_6538 * 3);;
                    self.f_bl_912_1((((y_6533 * 128.0) + (x_6532 as f64)) * 3.0), l_g_CS_6038.get(p_6540), l_g_CS_6038.get((p_6540 + 1)), l_g_CS_6038.get((p_6540 + 2)), 0.97);
                }
                y_6533 = y_6533 + 1.0;
            }
            i_6531 = i_6531 + 1;
        }
    }

    fn f_bl_912_2(&self, i_6360: i64, r_6361: i64, g_6362: i64, b_6363: i64, a_6364: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6360; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((r_6361 - l_g_fb_5.geti(i_6360)) as f64) * a_6364)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6360 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((g_6362 - l_g_fb_5.geti((i_6360 + 1))) as f64) * a_6364)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6360 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((b_6363 - l_g_fb_5.geti((i_6360 + 2))) as f64) * a_6364)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_beam_933(&self, s_6492: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let mut a_6493: f64 = f64::NAN;
        let mut th_6494: f64 = f64::NAN;
        let mut cs_6495: f64 = f64::NAN;
        let mut len_6496: f64 = f64::NAN;
        let mut x_6497: i64 = 0;
        let mut y_6498: i64 = 0;
        let mut d_6499: i64 = 0;
        let mut h_6500: f64 = f64::NAN;
        let mut v_6501: f64 = f64::NAN;
        let mut X_6502: f64 = f64::NAN;
        let mut Y_6503: f64 = f64::NAN;
        let mut dir_6504: i64 = 0;
        a_6493 = ((s_6492.lamp_.get() * ((0.32 + (0.24 * s_6492.L_.r().d[10].get())) + (0.1 * l_g_HW_6017.get(2)))) * (if (l_g_HW_6017.get(0) > 0.6) { 0.7 } else { 1.0 }));
        th_6494 = (s_6492.t_.get() * 0.62);
        cs_6495 = m::cos(th_6494);
        len_6496 = (m::abs(cs_6495) * 88.0);
        X_6502 = (14.0 + 0.5);
        Y_6503 = (15.0 + 0.5);
        dir_6504 = (if (cs_6495 > 0.0) { 1 } else { (-1) });
        if (a_6493 < 0.01) {
            return;
        }
        self.f_glow_924(X_6502, Y_6503, (8.0 + (4.0 * m::max(0.0, m::sin(th_6494)))), &Arr::<f64>::of(vec![255.0, 240.0, 180.0]), ((s_6492.lamp_.get() * (1.0 - (0.5 * s_6492.L_.r().d[4].get()))) * (0.45 + (0.35 * m::max(0.0, m::sin(th_6494))))));
        d_6499 = 3;;
        'l1: while ((d_6499 as f64) < len_6496) {
            x_6497 = i64f(m::round(((X_6502 + ((d_6499 * dir_6504) as f64)) - 0.5)));;
            if ((x_6497 < 2) || (x_6497 > 92)) {
                break 'l1;
            }
            h_6500 = (1.0 + ((d_6499 as f64) * 0.11));;
            v_6501 = ((a_6493 * (1.0 - ((d_6499 as f64) / len_6496))) * m::min(1.0, (len_6496 / 30.0)));;
            y_6498 = i64f(m::ceil((Y_6503 - h_6500)));;
            'l2: while ((y_6498 as f64) <= (Y_6503 + h_6500)) {
                if ((y_6498 > 1) && (y_6498 < 31)) {
                    self.f_bl_912_2((((y_6498 * 128) + x_6497) * 3), 255, 240, 184, (v_6501 * (1.0 - (m::abs(((y_6498 as f64) - Y_6503)) / (h_6500 + 1.0)))));
                }
                y_6498 = y_6498 + 1;
            }
            d_6499 = d_6499 + 1;
        }
    }

    fn f_bank_935(&self, s_6514: &R<S8>, a_6515: f64, base_6516: i64, sp_6517: f64, amp_6518: i64, y1_6519: i64, ph_6520: i64) {
        let l_g_INX0_5967 = self.g_INX0_5967.sl();
        let l_g_INX1_5968 = self.g_INX1_5968.sl();
        let mut x_6521: i64 = 0;
        let mut y_6522: i64 = 0;
        let mut v_6523: f64 = f64::NAN;
        let mut t_6524: f64 = f64::NAN;
        let mut d_6525: f64 = f64::NAN;
        let mut c_6526: [f64; 3] = <[f64; 3]>::u();
        let mut e_6527: Arr<f64> = <Arr<f64>>::u();
        let mut p_6528: i64 = 0;
        d_6525 = (s_6514.t_.get() * sp_6517);
        c_6526 = [(((self.g_CUR_6013.at(2).get(0) * 0.55) + (self.g_CUR_6013.at(9).get(0) * 0.2)) + (self.g_CUR_6013.at(3).get(0) * 0.25)), (((self.g_CUR_6013.at(2).get(1) * 0.55) + (self.g_CUR_6013.at(9).get(1) * 0.2)) + (self.g_CUR_6013.at(3).get(1) * 0.25)), (((self.g_CUR_6013.at(2).get(2) * 0.55) + (self.g_CUR_6013.at(9).get(2) * 0.2)) + (self.g_CUR_6013.at(3).get(2) * 0.25))];
        e_6527 = self.g_CUR_6013.get(8);
        if (a_6515 < 0.02) {
            return;
        }
        x_6521 = 2;;
        'l1: while (x_6521 < 106) {
            t_6524 = ((((base_6516 as f64) + ((1.0 - a_6515) * 18.0)) + ((self.f_nz_879_0(((((x_6521 as f64) * 0.8) - d_6525) + (ph_6520 as f64)), (13 + ph_6520)) - 0.5) * (amp_6518 as f64))) + (((self.f_nz_879_0(((((x_6521 as f64) * 3.1) - (d_6525 * 1.6)) + (ph_6520 as f64)), 37) - 0.5) * (amp_6518 as f64)) * 0.22));;
            y_6522 = 2.max(i64f(m::ceil(t_6524)));;
            'l2: while (y_6522 < y1_6519) {
                'c2: {
                    if ((x_6521 < l_g_INX0_5967.geti(y_6522)) || (x_6521 > l_g_INX1_5968.geti(y_6522))) {
                        break 'c2;
                    }
                    v_6523 = ((y_6522 as f64) - t_6524);;
                    p_6528 = (((y_6522 * 128) + x_6521) * 3);;
                    if (v_6523 < 2.2) {
                        self.f_bl_912_0(p_6528, e_6527.get(0), e_6527.get(1), e_6527.get(2), (0.72 * a_6515));
                    } else {
                        self.f_bl_912_0(p_6528, c_6526[0], c_6526[1], c_6526[2], (m::min(0.9, (0.62 + (v_6523 * 0.05))) * a_6515));
                    }
                }
                y_6522 = y_6522 + 1;
            }
            x_6521 = x_6521 + 1;
        }
    }

    fn f_clamp_2_2(&self, v_321: f64, a_322: f64, b_323: i64) -> f64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > (b_323 as f64)) { (b_323 as f64) } else { v_321 }) });
    }

    fn f_farSea_939(&self, s_6549: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let l_g_INX0_5967 = self.g_INX0_5967.sl();
        let l_g_INX1_5968 = self.g_INX1_5968.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut P_6550: R<S13> = <R<S13>>::u();
        let mut am_6551: f64 = f64::NAN;
        let mut l_6552: i64 = 0;
        let mut x_6553: i64 = 0;
        let mut y_6554: i64 = 0;
        let mut y0_6555: f64 = f64::NAN;
        let mut y1_6556: f64 = f64::NAN;
        let mut th_6557: f64 = f64::NAN;
        let mut v_6558: f64 = f64::NAN;
        let mut sl_6559: f64 = f64::NAN;
        let mut c0_6560: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6561: Arr<f64> = <Arr<f64>>::u();
        let mut cr_6562: Arr<f64> = <Arr<f64>>::u();
        let mut cd_6563: Arr<f64> = <Arr<f64>>::u();
        let mut f_6564: f64 = f64::NAN;
        let mut r_6565: f64 = f64::NAN;
        let mut g_6566: f64 = f64::NAN;
        let mut b_6567: f64 = f64::NAN;
        let mut i_6568: i64 = 0;
        let mut d_6569: f64 = f64::NAN;
        let mut n_6570: f64 = f64::NAN;
        let mut gl_6571: f64 = f64::NAN;
        let mut sc_6572: Arr<f64> = <Arr<f64>>::u();
        let mut pu_6573: f64 = f64::NAN;
        let mut v_2_9314: f64 = f64::NAN;
        let mut v_3_9315: f64 = f64::NAN;
        let mut v_4_9316: f64 = f64::NAN;
        P_6550 = s_6549.L_.get();
        am_6551 = P_6550.d[5].get();
        c0_6560 = self.g_CUR_6013.get(3);
        c1_6561 = self.g_CUR_6013.get(4);
        cr_6562 = self.g_CUR_6013.get(10);
        cd_6563 = self.g_CUR_6013.get(5);
        d_6569 = (s_6549.wf_.get() * 0.5);
        gl_6571 = (m::max(l_g_HW_6017.get(1), l_g_HW_6017.get(2)) * self.f_clamp_2_2(((((1.0 - (m::max(0.0, (P_6550.d[9].get() - 0.5)) * 1.5)) - (P_6550.d[10].get() * 0.5)) - (P_6550.d[1].get() * 0.55)) - (P_6550.d[4].get() * 0.3)), 0.12, 1));
        sc_6572 = self.g_CUR_6013.get(7);
        pu_6573 = P_6550.d[6].get();
        l_6552 = 0;;
        'l1: while (l_6552 < 3) {
            f_6564 = ((l_6552 as f64) * 0.42);;
            r_6565 = (c0_6560.get(0) + ((c1_6561.get(0) - c0_6560.get(0)) * f_6564));;
            g_6566 = (c0_6560.get(1) + ((c1_6561.get(1) - c0_6560.get(1)) * f_6564));;
            b_6567 = (c0_6560.get(2) + ((c1_6561.get(2) - c0_6560.get(2)) * f_6564));;
            x_6553 = 2;;
            'l2: while (x_6553 < 120) {
                th_6557 = (((((x_6553 as f64) * 0.11219973214285714) * (1.9 - ((l_6552 as f64) * 0.35))) - (s_6549.wp_.get() * (1.0 + ((l_6552 as f64) * 0.2)))) + ((l_6552 as f64) * 2.1));;
                v_6558 = self.f_wv_937(th_6557, (P_6550.d[7].get() * 0.8));;
                y0_6555 = (if (l_6552 != 0) { (((33.6 + (((l_6552 - 1) as f64) * 3.6)) - (pu_6573 * (0.3 + (0.35 * (l_6552 as f64))))) - ((am_6551 * (0.16 + (0.2 * (l_6552 as f64)))) * (v_6558 + 0.3))) } else { 31.0 });;
                y1_6556 = (if (l_6552 < 2) { ((36.8 + ((l_6552 * 3) as f64)) + 1.0) } else { m::min(48.0, (l_g_SF_6021.get(x_6553) + 1.0)) });;
                sl_6559 = (m::sin(th_6557) * m::min(1.0, (am_6551 * 0.35)));;
                y_6554 = i64f(m::round(y0_6555));;
                'l3: while ((y_6554 as f64) < y1_6556) {
                    'c3: {
                        if ((x_6553 < l_g_INX0_5967.geti(y_6554)) || (x_6553 > l_g_INX1_5968.geti(y_6554))) {
                            break 'c3;
                        }
                        i_6568 = (((y_6554 * 128) + x_6553) * 3);;
                        n_6570 = ((y_6554 as f64) - y0_6555);;
                        v_2_9314 = (if (sl_6559 > 0.0) { ((sl_6559 * (0.42 + (0.25 * P_6550.d[1].get()))) * m::min(1.0, (n_6570 * 0.5))) } else { (sl_6559 * 0.1) });;
                        l_g_fb_5.set(i_6568, (r_6565 + ((cd_6563.get(0) - r_6565) * v_2_9314)));;
                        l_g_fb_5.set((i_6568 + 1), (g_6566 + ((cd_6563.get(1) - g_6566) * v_2_9314)));;
                        l_g_fb_5.set((i_6568 + 2), (b_6567 + ((cd_6563.get(2) - b_6567) * v_2_9314)));;
                        if (((n_6570 < 1.0) && (l_6552 != 0)) && (am_6551 > 0.25)) {
                            self.f_bl_912_0(i_6568, cr_6562.get(0), cr_6562.get(1), cr_6562.get(2), (((0.3 + (0.2 * m::min(1.0, (am_6551 * 0.4)))) * (1.0 - ((0.85 * P_6550.d[13].get()) * self.f_clamp_2_0(((if (sl_6559 > 0.0) { 1.3 } else { 0.6 }) - m::cos(th_6557)), 0, 1)))) + (if (((P_6550.d[13].get() > 0.3) && (v_2_9314 < 0.12)) && (m::cos(th_6557) > 0.55)) { (0.5 * P_6550.d[13].get()) } else { 0.0 })));
                        } else {
                            if (((((n_6570 < 2.6) && (l_6552 != 0)) && (P_6550.d[13].get() > 0.5)) && (v_2_9314 < 0.05)) && (m::cos(th_6557) > 0.72)) {
                                self.f_bl_912_0(i_6568, cr_6562.get(0), cr_6562.get(1), cr_6562.get(2), (0.7 * P_6550.d[13].get()));
                            } else {
                                v_3_9315 = self.f_nz_879_0((((x_6553 as f64) * (2.6 - ((l_6552 as f64) * 0.6))) + (d_6569 * (1.0 + ((l_6552 as f64) * 0.6)))), ((y_6554 * 9) + (l_6552 * 5)));;
                                if (v_3_9315 > 0.68) {
                                    self.f_bl_912_0(i_6568, cr_6562.get(0), cr_6562.get(1), cr_6562.get(2), ((0.3 * (1.0 - (P_6550.d[10].get() * 0.7))) * (1.0 - (0.6 * P_6550.d[1].get()))));
                                } else {
                                    if (v_3_9315 < 0.3) {
                                        self.f_bl_912_0(i_6568, cd_6563.get(0), cd_6563.get(1), cd_6563.get(2), 0.2);
                                    }
                                }
                            }
                        }
                        if (gl_6571 > 0.05) {
                            v_4_9316 = (m::abs(((x_6553 as f64) - 32.5)) / (3.5 + (((y_6554 - 31) as f64) * 0.62)));;
                            if ((v_4_9316 < 1.0) && (self.f_nz_879_0((((x_6553 * 3) as f64) + (s_6549.t_.get() * 5.0)), (y_6554 * 11)) > (0.3 + (v_4_9316 * 0.4)))) {
                                self.f_bl_912_0(i_6568, sc_6572.get(0), sc_6572.get(1), sc_6572.get(2), (gl_6571 * (0.95 - (v_4_9316 * 0.45))));
                            }
                        }
                    }
                    y_6554 = y_6554 + 1;
                }
                x_6553 = x_6553 + 1;
            }
            l_6552 = l_6552 + 1;
        }
    }

    fn f_lit_911(&self, c_6349: [f64; 3], L_6350: [f64; 3], out_6351: &Arr<f64>, o_6352: i64) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let mut i_6353: i64 = 0;
        let mut w_6355: f64 = f64::NAN;
        let mut l_6356: f64 = f64::NAN;
        let mut r_6357: f64 = f64::NAN;
        let mut g_6358: f64 = f64::NAN;
        let mut b_6359: f64 = f64::NAN;
        r_6357 = 1e-7;
        g_6358 = 1e-7;
        b_6359 = 1e-7;
        i_6353 = 0;;
        'l1: while (i_6353 < 3) {
            'c1: {
                w_6355 = l_g_HW_6017.get(i_6353);;
                if (w_6355 < 0.001) {
                    break 'c1;
                }
                l_6356 = vg(&L_6350, i_6353);;
                w_6355 = (w_6355 / 255.0);;
                r_6357 = (r_6357 + ((w_6355 * c_6349[0]) * ((self.g_AMB_6015.at(i_6353).get(0) * (1.0 - l_6356)) + (self.g_LIT_6016.at(i_6353).get(0) * l_6356))));;
                g_6358 = (g_6358 + ((w_6355 * c_6349[1]) * ((self.g_AMB_6015.at(i_6353).get(1) * (1.0 - l_6356)) + (self.g_LIT_6016.at(i_6353).get(1) * l_6356))));;
                b_6359 = (b_6359 + ((w_6355 * c_6349[2]) * ((self.g_AMB_6015.at(i_6353).get(2) * (1.0 - l_6356)) + (self.g_LIT_6016.at(i_6353).get(2) * l_6356))));;
            }
            i_6353 = i_6353 + 1;
        }
        out_6351.set(o_6352, r_6357);;
        out_6351.set((o_6352 + 1), g_6358);;
        out_6351.set((o_6352 + 2), b_6359);;
    }

    fn f_tint_955(&self, h_6767: [f64; 3], l_6768: [f64; 3]) -> Arr<f64> {
        let mut c_6769: [f64; 3] = <[f64; 3]>::u();
        let mut o_6770: Arr<f64> = <Arr<f64>>::u();
        c_6769 = self.g_TIN_6076.get(ckey(&h_6767));
        if !c_6769.some() {
            c_6769 = { let t0 = h_6767; let t1 = self.f_C_1(h_6767); self.g_TIN_6076.set(ckey(&t0), t1); t1 };;
        }
        o_6770 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        self.f_lit_911(c_6769, { let t2 = l_6768; if t2.some() { t2 } else { [0.85, 0.75, 0.7] } }, &o_6770, 0);
        return o_6770.clone();
    }

    fn f_dot_913_3(&self, x_6365: i64, y_6366: i64, c_6367: &Arr<f64>, a_6368: f64) {
        let mut x_2_9234: i64 = 0;
        let mut y_2_9235: i64 = 0;
        x_2_9234 = x_6365;;
        y_2_9235 = y_6366;;
        if ((((x_2_9234 < 1) || (x_2_9234 > 106)) || (y_2_9235 < 1)) || (y_2_9235 > 54)) {
            return;
        }
        self.f_bl_912_0((((y_2_9235 * 128) + x_2_9234) * 3), c_6367.get(0), c_6367.get(1), c_6367.get(2), (if a_6368.is_nan() { 1.0 } else { a_6368 }));
    }

    fn f_farIce_962(&self, s_6827: &R<S8>) {
        let mut a_6828: f64 = f64::NAN;
        let mut x_6829: i64 = 0;
        let mut y_6830: i64 = 0;
        let mut c_6831: Arr<f64> = <Arr<f64>>::u();
        let mut v_6832: f64 = f64::NAN;
        a_6828 = s_6827.L_.r().d[14].get();
        c_6831 = self.f_tint_955([244.0, 250.0, 255.0], [1.0, 0.6, 0.7]);
        if (a_6828 < 0.4) {
            return;
        }
        y_6830 = 32;;
        'l1: while (y_6830 < 40) {
            x_6829 = 4;;
            'l2: while (x_6829 < 108) {
                v_6832 = self.f_nz_879_1((((x_6829 as f64) * (1.5 - (((y_6830 - 32) as f64) * 0.08))) + 40.0), ((y_6830 as f64) * 4.2));;
                if (v_6832 > (1.12 - (a_6828 * 0.52))) {
                    self.f_dot_913_3(x_6829, y_6830, &c_6831, 0.85);
                }
                x_6829 = x_6829 + 1;
            }
            y_6830 = y_6830 + 1;
        }
    }

    fn f_bl_912_3(&self, i_6360: f64, r_6361: i64, g_6362: i64, b_6363: i64, a_6364: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6360; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + (((r_6361 - l_g_fb_5.getif(i_6360)) as f64) * a_6364)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (i_6360 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + (((g_6362 - l_g_fb_5.getif((i_6360 + 1.0))) as f64) * a_6364)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (i_6360 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + (((b_6363 - l_g_fb_5.getif((i_6360 + 2.0))) as f64) * a_6364)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_island_932(&self, s_6481: &R<S8>) {
        let l_g_ISL_5983 = self.g_ISL_5983.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6482: i64 = 0;
        let mut n_6483: f64 = f64::NAN;
        let mut p_6485: f64 = f64::NAN;
        let mut P_6486: R<S13> = <R<S13>>::u();
        let mut sn_6487: f64 = f64::NAN;
        let mut wa_6488: Arr<f64> = <Arr<f64>>::u();
        let mut lm_6490: f64 = f64::NAN;
        let mut F_6491: f64 = f64::NAN;
        let mut i_2_9287: i64 = 0;
        P_6486 = s_6481.L_.get();
        sn_6487 = (P_6486.d[15].get() * 1.1);
        wa_6488 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        lm_6490 = s_6481.lamp_.get();
        F_6491 = s_6481.fa_.get();
        i_6482 = 0;;
        'l1: while (i_6482 < 13) {
            self.f_lit_911(self.g_ISC_5980.get(i_6482), self.g_ISLIT_5981.get(i_6482), &self.g_ISP_6020, (i_6482 * 3));
            i_6482 = i_6482 + 1;
        }
        self.f_lit_911(self.g_WHITE_6022, [1.0, 0.6, 0.7], &wa_6488, 0);
        i_2_9287 = 0;;
        'l2: while (i_2_9287 < self.g_ISL_5983.len()) {
            'c2: {
                p_6485 = (l_g_ISL_5983.get(i_2_9287) * 3.0);;
                n_6483 = (l_g_ISL_5983.get((i_2_9287 + 1)) * 3.0);;
                if ((l_g_ISL_5983.get((i_2_9287 + 2)) > 0.0) && (l_g_ISL_5983.get((i_2_9287 + 2)) > (1.0 - sn_6487))) {
                    l_g_fb_5.setf(p_6485, wa_6488.get(0));;
                    l_g_fb_5.setf((p_6485 + 1.0), wa_6488.get(1));;
                    l_g_fb_5.setf((p_6485 + 2.0), wa_6488.get(2));;
                    break 'c2;
                }
                l_g_fb_5.setf(p_6485, self.g_ISP_6020.getf(n_6483));;
                l_g_fb_5.setf((p_6485 + 1.0), self.g_ISP_6020.getf((n_6483 + 1.0)));;
                l_g_fb_5.setf((p_6485 + 2.0), self.g_ISP_6020.getf((n_6483 + 2.0)));;
                if ((l_g_ISL_5983.get((i_2_9287 + 3)) == 1.0) && (lm_6490 > 0.0)) {
                    self.f_bl_912_3(p_6485, 255, 206, 110, lm_6490);
                }
                if (l_g_ISL_5983.get((i_2_9287 + 3)) == 2.0) {
                    self.f_bl_912_3(p_6485, 255, 246, 190, (0.25 + (0.75 * lm_6490)));
                }
                if ((F_6491 > 0.02) && (l_g_ISL_5983.get((i_2_9287 + 2)) > 0.6)) {
                    self.f_bl_912_3(p_6485, 236, 226, 255, (F_6491 * 0.6));
                }
            }
            i_2_9287 = (i_2_9287 + 4);;
        }
    }

    fn f_surf_953(&self, s_6748: &R<S8>) {
        let l_g_INX0_5967 = self.g_INX0_5967.sl();
        let mut x_6749: i64 = 0;
        let mut y_6750: i64 = 0;
        let mut P_6751: R<S13> = <R<S13>>::u();
        let mut c_6752: Arr<f64> = <Arr<f64>>::u();
        let mut v_6753: f64 = f64::NAN;
        let mut n_6754: i64 = 0;
        let mut j_6755: i64 = 0;
        P_6751 = s_6748.L_.get();
        c_6752 = self.g_CUR_6013.get(10);
        x_6749 = 2;;
        'l1: while (x_6749 < 38) {
            'c1: {
                v_6753 = (self.f_nz_879_0((((x_6749 * 6) as f64) + (s_6748.wf_.get() * 1.2)), 21) + (0.35 * m::sin(((s_6748.t_.get() * 1.1) + ((x_6749 as f64) * 0.16)))));;
                n_6754 = i64f(m::round(((v_6753 - 0.25) * (1.2 + (2.2 * m::min(2.6, P_6751.d[5].get()))))));;
                if (n_6754 < 1) {
                    break 'c1;
                }
                y_6750 = (35 - i64f(m::round((P_6751.d[6].get() * 0.6))));;
                j_6755 = 0;;
                'l2: while (j_6755 < n_6754.min(9)) {
                    if (x_6749 > l_g_INX0_5967.geti(y_6750)) {
                        self.f_dot_913_3(x_6749, (y_6750 - j_6755), &c_6752, (if (j_6755 < 2) { 0.9 } else { (0.9 - ((j_6755 as f64) * 0.08)) }));
                    }
                    j_6755 = j_6755 + 1;
                }
            }
            x_6749 = x_6749 + 1;
        }
    }

    fn f_dot_913_4(&self, x_6365: f64, y_6366: f64, c_6367: &Arr<f64>, a_6368: f64) {
        let mut x_2_9234: i64 = 0;
        let mut y_2_9235: i64 = 0;
        x_2_9234 = i64f(m::floor(x_6365));;
        y_2_9235 = i64f(m::floor(y_6366));;
        if ((((x_2_9234 < 1) || (x_2_9234 > 106)) || (y_2_9235 < 1)) || (y_2_9235 > 54)) {
            return;
        }
        self.f_bl_912_0((((y_2_9235 * 128) + x_2_9234) * 3), c_6367.get(0), c_6367.get(1), c_6367.get(2), (if a_6368.is_nan() { 1.0 } else { a_6368 }));
    }

    fn f_gulls_954(&self, s_6756: &R<S8>) {
        let mut i_6757: i64 = 0;
        let mut G_6758: [f64; 5] = <[f64; 5]>::u();
        let mut u_6759: f64 = f64::NAN;
        let mut x_6760: f64 = f64::NAN;
        let mut y_6761: f64 = f64::NAN;
        let mut w_6762: Arr<f64> = <Arr<f64>>::u();
        let mut g_6763: Arr<f64> = <Arr<f64>>::u();
        let mut f_6764: i64 = 0;
        let mut d_6765: i64 = 0;
        let mut n_6766: f64 = f64::NAN;
        let mut x_3_9418: i64 = 0;
        let mut y_3_9420: i64 = 0;
        w_6762 = self.f_tint_955([255.0, 255.0, 255.0], [1.0, 0.8, 0.6]);
        g_6763 = self.f_tint_955([152.0, 164.0, 192.0], [0.5, 0.4, 0.4]);
        i_6757 = 0;;
        'l1: while (i_6757 < 3) {
            'c1: {
                G_6758 = self.g_GPR_6074.get(i_6757);;
                u_6759 = ((s_6756.gt_.get() - G_6758[3]) / 17.0);;
                if ((u_6759 <= 0.0) || (u_6759 >= 1.0)) {
                    if ((i_6757 == 0) && (s_6756.L_.r().d[6].get() > 9.0)) {
                        break 'c1;
                    }
                    x_6760 = G_6758[0];;
                    y_6761 = (G_6758[1] - 1.0);;
                    d_6765 = (if (i_6757 == 2) { (-1) } else { 1 });;
                    self.f_dot_913_4(x_6760, y_6761, &w_6762, f64::NAN);
                    self.f_dot_913_4((x_6760 - (d_6765 as f64)), y_6761, &g_6763, f64::NAN);
                    self.f_dot_913_4((x_6760 + (d_6765 as f64)), (y_6761 - 1.0), &w_6762, f64::NAN);
                    if (i_6757 != 2) {
                        self.f_dot_913_4((x_6760 - ((2 * d_6765) as f64)), y_6761, &g_6763, f64::NAN);
                    }
                    break 'c1;
                }
                x_3_9418 = i64f(m::round((G_6758[0] + ((G_6758[2] * 0.5) * (1.0 - m::cos((u_6759 * 6.2832)))))));;
                y_3_9420 = i64f(m::round((((G_6758[1] - 1.0) - (((11 + i_6757) as f64) * m::pow(m::sin((u_6759 * 3.141592653589793)), 0.55))) - (((4 - i_6757) as f64) * m::sin((u_6759 * 6.2832))))));;
                n_6766 = m::sin(((s_6756.t_.get() * 6.2832) * G_6758[4]));;
                if (m::sin(((s_6756.t_.get() * 0.9) + ((i_6757 * 2) as f64))) > 0.55) {
                    n_6766 = 0.0;;
                }
                f_6764 = (if (n_6766 > 0.35) { (-1) } else { (if (n_6766 < (-0.35)) { 1 } else { 0 }) });;
                self.f_dot_913_3(x_3_9418, y_3_9420, &w_6762, f64::NAN);
                self.f_dot_913_3((x_3_9418 - 1), (y_3_9420 + (if (f_6764 < 0) { 0 } else { (if (f_6764 > 0) { 0 } else { 0 }) })), &w_6762, f64::NAN);
                self.f_dot_913_3((x_3_9418 + 1), y_3_9420, &w_6762, f64::NAN);
                self.f_dot_913_3((x_3_9418 - 2), (y_3_9420 + f_6764), &g_6763, f64::NAN);
                self.f_dot_913_3((x_3_9418 + 2), (y_3_9420 + f_6764), &g_6763, f64::NAN);
                if (i_6757 != 2) {
                    self.f_dot_913_3((x_3_9418 - 3), (y_3_9420 + f_6764), &g_6763, f64::NAN);
                    self.f_dot_913_3((x_3_9418 + 3), (y_3_9420 + f_6764), &g_6763, f64::NAN);
                }
            }
            i_6757 = i_6757 + 1;
        }
    }

    fn f_dot_913_5(&self, x_6365: f64, y_6366: i64, c_6367: &Arr<f64>, a_6368: f64) {
        let mut x_2_9234: i64 = 0;
        let mut y_2_9235: i64 = 0;
        x_2_9234 = i64f(m::floor(x_6365));;
        y_2_9235 = y_6366;;
        if ((((x_2_9234 < 1) || (x_2_9234 > 106)) || (y_2_9235 < 1)) || (y_2_9235 > 54)) {
            return;
        }
        self.f_bl_912_0((((y_2_9235 * 128) + x_2_9234) * 3), c_6367.get(0), c_6367.get(1), c_6367.get(2), (if a_6368.is_nan() { 1.0 } else { a_6368 }));
    }

    fn f_foam_941(&self, s_6593: &R<S8>) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut x_6594: i64 = 0;
        let mut y0_6595: i64 = 0;
        let mut P_6596: R<S13> = <R<S13>>::u();
        let mut w_6597: f64 = f64::NAN;
        let mut u_6598: f64 = f64::NAN;
        let mut n_6599: i64 = 0;
        let mut j_6600: i64 = 0;
        let mut cr_6601: Arr<f64> = <Arr<f64>>::u();
        let mut q_6602: f64 = f64::NAN;
        let mut back_6603: bool = false;
        let mut n_2_9339: i64 = 0;
        let mut j_2_9341: i64 = 0;
        let mut j_3_9342: i64 = 0;
        P_6596 = s_6593.L_.get();
        cr_6601 = self.g_CUR_6013.get(10);
        x_6594 = 2;;
        'l1: while (x_6594 < 112) {
            'c1: {
                w_6597 = self.f_wv_937((((x_6594 as f64) * 0.11219973214285714) - (s_6593.wp_.get() * 1.5)), P_6596.d[7].get());;
                if (w_6597 < 0.1) {
                    break 'c1;
                }
                u_6598 = ((x_6594 as f64) - ((s_6593.wp_.get() * 1.5) / 0.11219973214285714));;
                back_6603 = (l_g_SF_6021.get((x_6594 + 1)) < l_g_SF_6021.get((x_6594 - 1)));;
                y0_6595 = i64f(m::round(l_g_SF_6021.get(x_6594)));;
                q_6602 = self.f_clamp_2_0(((self.f_nz_879_0((u_6598 * 7.31), 27) * 2.0) - 0.5), 0, 1);;
                n_6599 = i64f(m::round(((((if back_6603 { (w_6597 - 0.25) } else { ((w_6597 - 0.72) * 2.0) }) * P_6596.d[13].get()) * (if back_6603 { 5.5 } else { 3.0 })) * (0.55 + (0.8 * self.f_nz_879_0((u_6598 * 5.0), 9))))));;
                j_6600 = 0;;
                'l2: while (j_6600 < n_6599) {
                    self.f_dot_913_3(x_6594, (y0_6595 + j_6600), &cr_6601, 0.95);
                    j_6600 = j_6600 + 1;
                }
                if ((back_6603 && (w_6597 < 0.75)) && (q_6602 > (0.45 + (0.4 * P_6596.d[1].get())))) {
                    j_2_9341 = 1;;
                    'l3: while (j_2_9341 < 4) {
                        if (self.f_nz_879_0((u_6598 * 5.7), (33 + (j_2_9341 * 7))) > 0.5) {
                            self.f_dot_913_3((x_6594 - j_2_9341), ((y0_6595 + j_2_9341) + 1), &cr_6601, (0.5 * P_6596.d[13].get()));
                        }
                        j_2_9341 = j_2_9341 + 1;
                    }
                }
                if ((w_6597 > 0.8) && (P_6596.d[13].get() > 0.6)) {
                    n_2_9339 = i64f(m::round(((((w_6597 - 0.7) * 7.0) * P_6596.d[13].get()) * q_6602)));;
                    j_3_9342 = 1;;
                    'l4: while (j_3_9342 <= n_2_9339) {
                        self.f_dot_913_5(((x_6594 as f64) + ((j_3_9342 as f64) * 0.6)), (y0_6595 - j_3_9342), &cr_6601, (0.9 - ((j_3_9342 as f64) * 0.16)));
                        j_3_9342 = j_3_9342 + 1;
                    }
                }
            }
            x_6594 = x_6594 + 1;
        }
    }

    fn f_nearSea_940(&self, s_6574: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let l_g_INX0_5967 = self.g_INX0_5967.sl();
        let l_g_INX1_5968 = self.g_INX1_5968.sl();
        let l_g_DC_6018 = self.g_DC_6018.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6575: i64 = 0;
        let mut y_6576: i64 = 0;
        let mut i_6577: i64 = 0;
        let mut d_6578: i64 = 0;
        let mut P_6579: R<S13> = <R<S13>>::u();
        let mut cr_6580: Arr<f64> = <Arr<f64>>::u();
        let mut cd_6581: Arr<f64> = <Arr<f64>>::u();
        let mut y0_6582: i64 = 0;
        let mut sl_6583: f64 = f64::NAN;
        let mut v_6584: f64 = f64::NAN;
        let mut sh_6585: f64 = f64::NAN;
        let mut sc_6586: Arr<f64> = <Arr<f64>>::u();
        let mut u_6587: f64 = f64::NAN;
        let mut fm_6588: f64 = f64::NAN;
        let mut am_6589: f64 = f64::NAN;
        let mut w_6590: f64 = f64::NAN;
        let mut th_6591: f64 = f64::NAN;
        let mut n_6592: i64 = 0;
        P_6579 = s_6574.L_.get();
        cr_6580 = self.g_CUR_6013.get(10);
        cd_6581 = self.g_CUR_6013.get(5);
        sh_6585 = ((((0.2 * l_g_HW_6017.get(0)) + (0.12 * l_g_HW_6017.get(1))) + (0.14 * l_g_HW_6017.get(2))) * self.f_clamp_2_0((((1.05 - (P_6579.d[9].get() * 1.3)) - P_6579.d[1].get()) - P_6579.d[10].get()), 0, 1));
        sc_6586 = self.g_CUR_6013.get(7);
        fm_6588 = P_6579.d[13].get();
        am_6589 = P_6579.d[5].get();
        x_6575 = 2;;
        'l1: while (x_6575 < 119) {
            y0_6582 = i64f(m::round(l_g_SF_6021.get(x_6575)));;
            sl_6583 = (l_g_SF_6021.get((x_6575 + 1)) - l_g_SF_6021.get((x_6575 - 1)));;
            th_6591 = (((x_6575 as f64) * 0.11219973214285714) - (s_6574.wp_.get() * 1.5));;
            w_6590 = self.f_wv_937(th_6591, P_6579.d[7].get());;
            u_6587 = ((x_6575 as f64) - ((s_6574.wp_.get() * 1.5) / 0.11219973214285714));;
            y_6576 = y0_6582;;
            'l2: while (y_6576 < 55) {
                'c2: {
                    if ((x_6575 < l_g_INX0_5967.geti(y_6576)) || (x_6575 > l_g_INX1_5968.geti(y_6576))) {
                        break 'c2;
                    }
                    i_6577 = (((y_6576 * 128) + x_6575) * 3);;
                    d_6578 = (y_6576 - y0_6582);;
                    n_6592 = (d_6578 * 3);;
                    l_g_fb_5.set(i_6577, l_g_DC_6018.get(n_6592));;
                    l_g_fb_5.set((i_6577 + 1), l_g_DC_6018.get((n_6592 + 1)));;
                    l_g_fb_5.set((i_6577 + 2), l_g_DC_6018.get((n_6592 + 2)));;
                    if (d_6578 == 0) {
                        self.f_bl_912_0(i_6577, cr_6580.get(0), cr_6580.get(1), cr_6580.get(2), (0.78 - ((0.6 * m::min(1.0, fm_6588)) * self.f_clamp_2_0((if (sl_6583 > 0.1) { (1.4 - w_6590) } else { (0.55 - w_6590) }), 0, 1))));
                        break 'c2;
                    }
                    if ((sl_6583 > 0.12) && (d_6578 < 8)) {
                        self.f_bl_912_0(i_6577, cd_6581.get(0), cd_6581.get(1), cd_6581.get(2), (m::min(0.5, (sl_6583 * 0.5)) * (1.0 - ((d_6578 as f64) / 9.0))));
                    } else {
                        if ((sl_6583 < (-0.12)) && (d_6578 < 7)) {
                            self.f_bl_912_0(i_6577, cr_6580.get(0), cr_6580.get(1), cr_6580.get(2), (m::min(0.34, ((-sl_6583) * 0.32)) * (1.0 - ((d_6578 as f64) / 8.0))));
                        }
                    }
                    if (sh_6585 > 0.03) {
                        v_6584 = self.f_nz_879_0(((((x_6575 as f64) + ((d_6578 as f64) * 0.7)) * 2.1) + (s_6574.t_.get() * 1.2)), 5);;
                        if (v_6584 > 0.6) {
                            self.f_bl_912_0(i_6577, sc_6586.get(0), sc_6586.get(1), sc_6586.get(2), ((sh_6585 * m::min(1.0, ((v_6584 - 0.6) * 7.0))) * (1.0 - ((d_6578 as f64) / 16.0))));
                        }
                    }
                }
                y_6576 = y_6576 + 1;
            }
            x_6575 = x_6575 + 1;
        }
        if ((fm_6588 > 0.05) && (am_6589 > 0.7)) {
            self.f_foam_941(&s_6574);
        }
    }

    fn f_lightX_922(&self, s_6397: &R<S8>) -> f64 {
        return (58.0 + (13.0 * m::sin((s_6397.t_.get() * 0.22))));
    }

    fn f_shade_981(&self, s_7003: &R<S8>) {
        let l_g_INX0_5967 = self.g_INX0_5967.sl();
        let mut x_7004: i64 = 0;
        let mut y_7005: i64 = 0;
        let mut i_7006: i64 = 0;
        let mut d_7007: f64 = f64::NAN;
        let mut a_7008: f64 = f64::NAN;
        let mut lx_7009: f64 = f64::NAN;
        let mut c_7010: Arr<f64> = <Arr<f64>>::u();
        let mut q_7011: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9560: f64 = f64::NAN;
        a_7008 = (s_7003.L_.r().d[11].get() * 0.4);
        lx_7009 = self.f_lightX_922(&s_7003);
        c_7010 = self.g_CUR_6013.get(5);
        q_7011 = self.g_CUR_6013.get(7);
        x_7004 = 3;;
        'l1: while (x_7004 < 108) {
            d_7007 = m::min((m::abs(((x_7004 as f64) - lx_7009)) - 10.0), (m::abs((((x_7004 as f64) - lx_7009) + 58.0)) - 7.0));;
            d_2_9560 = self.f_clamp_2_0((d_7007 / 6.0), 0, 1);;
            y_7005 = 31;;
            'l2: while (y_7005 < 48) {
                'c2: {
                    if (x_7004 < l_g_INX0_5967.geti(y_7005)) {
                        break 'c2;
                    }
                    i_7006 = (((y_7005 * 128) + x_7004) * 3);;
                    if (d_2_9560 > 0.0) {
                        self.f_bl_912_0(i_7006, c_7010.get(0), c_7010.get(1), c_7010.get(2), (a_7008 * d_2_9560));
                    }
                    if ((d_2_9560 < 0.6) && (y_7005 < 44)) {
                        self.f_bl_912_0(i_7006, q_7011.get(0), q_7011.get(1), q_7011.get(2), ((a_7008 * 0.45) * (0.6 - d_2_9560)));
                    }
                }
                y_7005 = y_7005 + 1;
            }
            x_7004 = x_7004 + 1;
        }
    }

    fn f_rbox_649(&self, x_4385: f64, y_4386: f64, cx_4387: f64, cy_4388: i64, hw_4389: f64, hh_4390: f64, r_4391: i64) -> f64 {
        let mut qx_4392: f64 = f64::NAN;
        let mut qy_4393: f64 = f64::NAN;
        qx_4392 = ((m::abs((x_4385 - cx_4387)) - hw_4389) + (r_4391 as f64));
        qy_4393 = ((m::abs((y_4386 - (cy_4388 as f64))) - hh_4390) + (r_4391 as f64));
        return (((r_4391 as f64) - m::sqrt(((m::max(qx_4392, 0.0) * m::max(qx_4392, 0.0)) + (m::max(qy_4393, 0.0) * m::max(qy_4393, 0.0))))) - m::min(m::max(qx_4392, qy_4393), 0.0));
    }

    fn f_BF_877_0(&self, x_6121: f64, y_6122: i64) -> f64 {
        let mut b_6123: f64 = f64::NAN;
        let mut n_6124: f64 = f64::NAN;
        let mut s_6125: f64 = f64::NAN;
        b_6123 = self.f_rbox_649(x_6121, (y_6122 as f64), 47.5, 28, 46.0, 25.5, 19);
        n_6124 = self.f_rbox_649(x_6121, (y_6122 as f64), 97.0, 28, 13.5, 7.5, 2);
        s_6125 = m::min(m::min(((25.5 - ((y_6122 - 28).abs() as f64)) - (m::max(0.0, (x_6121 - 78.0)) * 1.08)), (105.0 - x_6121)), (x_6121 - 55.0));
        return m::max(m::max(b_6123, n_6124), s_6125);
    }

    fn f_dot_913_6(&self, x_6365: f64, y_6366: i64, c_6367: [f64; 3], a_6368: f64) {
        let mut x_2_9234: i64 = 0;
        let mut y_2_9235: i64 = 0;
        x_2_9234 = i64f(m::floor(x_6365));;
        y_2_9235 = y_6366;;
        if ((((x_2_9234 < 1) || (x_2_9234 > 106)) || (y_2_9235 < 1)) || (y_2_9235 > 54)) {
            return;
        }
        self.f_bl_912_0((((y_2_9235 * 128) + x_2_9234) * 3), c_6367[0], c_6367[1], c_6367[2], (if a_6368.is_nan() { 1.0 } else { a_6368 }));
    }

    fn f_shoal_942(&self, s_6604: &R<S8>) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut i_6605: i64 = 0;
        let mut j_6606: i64 = 0;
        let mut n_6607: i64 = 0;
        let mut u_6608: i64 = 0;
        let mut x_6609: f64 = f64::NAN;
        let mut y_6610: f64 = f64::NAN;
        let mut y0_6611: i64 = 0;
        let mut q_6612: f64 = f64::NAN;
        let mut d_6613: f64 = f64::NAN;
        let mut r_6614: i64 = 0;
        let mut F_6615: R<S24> = <R<S24>>::u();
        let mut c_6616: Arr<f64> = <Arr<f64>>::u();
        let mut cb_6617: Arr<f64> = <Arr<f64>>::u();
        let mut t_6618: f64 = f64::NAN;
        let mut q_2_9347: f64 = f64::NAN;
        c_6616 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        cb_6617 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        t_6618 = s_6604.t_.get();
        i_6605 = 0;;
        'l1: while (i_6605 < 5) {
            'c1: {
                F_6615 = self.g_FSH_6060.get(i_6605);;
                d_6613 = ((t_6618 * F_6615._3_.get()) + F_6615._4_.get());;
                x_6609 = (48.0 + (((22 + (i_6605 * 4)) as f64) * m::sin(d_6613)));;
                q_6612 = (m::cos(d_6613) * 3.4);;
                q_2_9347 = (if (q_6612 > 1.0) { 1.0 } else { (if (q_6612 < -1.0) { -1.0 } else { q_6612 }) });;
                y_6610 = (((45.5 + ((i_6605 as f64) * 1.15)) + (1.2 * m::sin(((t_6618 * 0.5) + ((i_6605 * 2) as f64))))) + ((if (i_6605 == 4) { (-2) } else { 0 }) as f64));;
                y0_6611 = i64f(m::floor(m::max((l_g_SF_6021.get(i64f(m::round(x_6609))) + 3.0), y_6610)));;
                self.f_lit_911(self.f_C_1(F_6615._0_.get()), [0.9, 0.6, 0.6], &c_6616, 0);
                self.f_lit_911(self.f_C_1(F_6615._1_.get()), [0.5, 0.4, 0.4], &cb_6617, 0);
                n_6607 = 2.max(i64f(m::round((F_6615._2_.get() * m::abs(q_2_9347)))));;
                r_6614 = (if (q_2_9347 < 0.0) { (-1) } else { 1 });;
                u_6608 = (if (m::sin(((t_6618 * 6.0) + ((i_6605 * 2) as f64))) > 0.0) { 0 } else { 1 });;
                if (self.f_BF_877_0(x_6609, (y0_6611 + 1)) < 4.0) {
                    break 'c1;
                }
                j_6606 = 0;;
                'l2: while (j_6606 < n_6607) {
                    self.f_dot_913_5((x_6609 + ((((n_6607 as f64) / 2.0) - (j_6606 as f64)) * (r_6614 as f64))), y0_6611, &c_6616, 0.85);
                    if (j_6606 < (n_6607 - 1)) {
                        self.f_dot_913_5((x_6609 + ((((n_6607 as f64) / 2.0) - (j_6606 as f64)) * (r_6614 as f64))), (y0_6611 + 1), &(if (j_6606 != 0) { cb_6617.clone() } else { c_6616.clone() }), 0.8);
                    }
                    j_6606 = j_6606 + 1;
                }
                self.f_dot_913_5((x_6609 + ((((n_6607 as f64) / 2.0) - (n_6607 as f64)) * (r_6614 as f64))), ((y0_6611 - 1) + u_6608), &cb_6617, 0.8);
                self.f_dot_913_5((x_6609 + ((((n_6607 as f64) / 2.0) - (n_6607 as f64)) * (r_6614 as f64))), ((y0_6611 + 1) + u_6608), &cb_6617, 0.8);
                if (n_6607 > 3) {
                    self.f_dot_913_6(((x_6609 + (((n_6607 as f64) / 2.0) * (r_6614 as f64))) - ((if (r_6614 > 0) { 0 } else { 0 }) as f64)), y0_6611, [40.0, 32.0, 60.0], 0.8);
                }
            }
            i_6605 = i_6605 + 1;
        }
    }

    fn f_BF_877_1(&self, x_6121: f64, y_6122: f64) -> f64 {
        let mut b_6123: f64 = f64::NAN;
        let mut n_6124: f64 = f64::NAN;
        let mut s_6125: f64 = f64::NAN;
        b_6123 = self.f_rbox_649(x_6121, y_6122, 47.5, 28, 46.0, 25.5, 19);
        n_6124 = self.f_rbox_649(x_6121, y_6122, 97.0, 28, 13.5, 7.5, 2);
        s_6125 = m::min(m::min(((25.5 - m::abs((y_6122 - 28.0))) - (m::max(0.0, (x_6121 - 78.0)) * 1.08)), (105.0 - x_6121)), (x_6121 - 55.0));
        return m::max(m::max(b_6123, n_6124), s_6125);
    }

    fn f_deepLife_943(&self, s_6619: &R<S8>, dt_6620: f64) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut P_6621: R<S13> = <R<S13>>::u();
        let mut i_6622: i64 = 0;
        let mut j_6623: i64 = 0;
        let mut n_6624: i64 = 0;
        let mut u_6625: i64 = 0;
        let mut ch_6626: Sym = Sym(0);
        let mut x_6627: f64 = f64::NAN;
        let mut y_6628: f64 = f64::NAN;
        let mut sx_6629: f64 = f64::NAN;
        let mut w_6630: i64 = 0;
        let mut c_6631: Arr<f64> = <Arr<f64>>::u();
        let mut cb_6632: Arr<f64> = <Arr<f64>>::u();
        let mut cl_6633: Arr<f64> = <Arr<f64>>::u();
        let mut q_6634: i64 = 0;
        let mut up_6635: i64 = 0;
        let mut t_6636: f64 = f64::NAN;
        let mut a_6638: f64 = f64::NAN;
        let mut F_6639: Arr<f64> = <Arr<f64>>::u();
        let mut d_6640: f64 = f64::NAN;
        let mut r_6641: i64 = 0;
        let mut u_2_9355: i64 = 0;
        let mut u_3_9356: i64 = 0;
        P_6621 = s_6619.L_.get();
        c_6631 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        cb_6632 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        cl_6633 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        t_6636 = s_6619.t_.get();
        u_6625 = (if ((s_6619.wd_.get() * s_6619.wt_.get()) < 0.0) { 1 } else { 0 });;
        if ((u_6625 != 0) && (s_6619.wy_.get() < (-2.05))) {
            s_6619.wd_.set((s_6619.wt_.get() * 1.0000001));;
            u_6625 = 0;;
        }
        if (s_6619.wx_.get() > 74.0) {
            s_6619.wt_.set(-1.0);;
        }
        if (s_6619.wx_.get() < 22.0) {
            s_6619.wt_.set(1.0);;
        }
        {  let t0 = s_6619.wx_.get(); let t1 = (t0 + ((s_6619.wd_.get() * dt_6620) * (if (u_6625 != 0) { 2.5 } else { 4.6 }))); s_6619.wx_.set(t1);  };
        up_6635 = (if (((!(u_6625 != 0) && (((s_6619.sc_.get() < 2.0) || (s_6619.sc_.get() == 3.0)) || (s_6619.sc_.get() == 4.0))) && (s_6619.wx_.get() < 44.0)) && (s_6619.wx_.get() > 14.0)) { 1 } else { 0 });;
        if (u_6625 != 0) {
            {  let t2 = s_6619.wy_.get(); let t3 = (t2 - (dt_6620 * 1.1)); s_6619.wy_.set(t3);  };
        } else {
            {  let t4 = s_6619.wy_.get(); let t5 = (t4 + (((up_6635 as f64) - s_6619.wy_.get()) * (1.0 - m::exp(((-dt_6620) * 0.7))))); s_6619.wy_.set(t5);  };
        }
        self.f_lit_911(self.f_C_1([104.0, 136.0, 208.0]), [0.6, 0.4, 0.4], &c_6631, 0);
        self.f_lit_911(self.f_C_1([76.0, 104.0, 176.0]), [0.3, 0.2, 0.2], &cb_6632, 0);
        self.f_lit_911(self.f_C_1([224.0, 236.0, 255.0]), [0.7, 0.4, 0.5], &cl_6633, 0);
        w_6630 = self.st.len(self.g_WHALE_6059.get(0));;
        sx_6629 = s_6619.wd_.get();;
        n_6624 = 3.max(i64f(m::round(((w_6630 as f64) * m::abs(sx_6629)))));;
        y_6628 = ((47.6 - (s_6619.wy_.get() * (5.2 + (P_6621.d[6].get() * 0.6)))) + (0.5 * m::sin((t_6636 * 0.8))));;
        x_6627 = s_6619.wx_.get();;
        s_6619.blow_.set((s_6619.wy_.get() > 0.8));;
        j_6623 = 0;;
        'l1: while (j_6623 < 9) {
            i_6622 = 0;;
            'l2: while (i_6622 < n_6624) {
                'c2: {
                    u_2_9355 = (w_6630 - 1).min(i64f(m::floor(((((i_6622 as f64) + 0.5) / (n_6624 as f64)) * (w_6630 as f64)))));;
                    ch_6626 = self.st.char_at(self.g_WHALE_6059.get(j_6623), ((if (sx_6629 < 0.0) { ((w_6630 - 1) - u_2_9355) } else { u_2_9355 }) as f64));;
                    if (ch_6626 == Sym(48)) {
                        break 'c2;
                    }
                    q_6634 = (if ((ch_6626 == Sym(118)) || ((if (sx_6629 < 0.0) { ((w_6630 - 1) - u_2_9355) } else { u_2_9355 }) < 5)) { i64f(m::round((1.2 * m::sin((t_6636 * 2.2))))) } else { 0 });;
                    r_6641 = ((i64f(m::round((y_6628 - 4.0))) + j_6623) + q_6634);;
                    u_3_9356 = (i64f(m::round((x_6627 - ((n_6624 as f64) / 2.0)))) + i_6622);;
                    if ((((u_3_9356 < 3) || (u_3_9356 > 92)) || (r_6641 > 54)) || (self.f_BF_877_1(((u_3_9356 as f64) + 0.5), ((r_6641 as f64) + 0.5)) < 1.0)) {
                        break 'c2;
                    }
                    F_6639 = (if (ch_6626 == Sym(110)) { cl_6633.clone() } else { (if ((((ch_6626 == Sym(104)) || (ch_6626 == Sym(118))) || (ch_6626 == Sym(120))) || (j_6623 < 1)) { cb_6632.clone() } else { c_6631.clone() }) });;
                    d_6640 = ((r_6641 as f64) - l_g_SF_6021.get(u_3_9356));;
                    if (d_6640 < (-4.5)) {
                        break 'c2;
                    }
                    a_6638 = (if (d_6640 < 0.0) { 1.0 } else { (self.f_clamp_2_1((0.82 - (d_6640 * 0.035)), 0.3, 0.8) * (1.0 - (0.3 * P_6621.d[1].get()))) });;
                    if (ch_6626 == Sym(103)) {
                        self.f_bl_912_2((((r_6641 * 128) + u_3_9356) * 3), 24, 20, 48, 0.9);
                    } else {
                        self.f_bl_912_0((((r_6641 * 128) + u_3_9356) * 3), F_6639.get(0), F_6639.get(1), F_6639.get(2), a_6638);
                    }
                }
                i_6622 = i_6622 + 1;
            }
            j_6623 = j_6623 + 1;
        }
    }

    fn f_clamp_2_3(&self, v_321: i64, a_322: i64, b_323: i64) -> i64 {
        return (if (v_321 < a_322) { a_322 } else { (if (v_321 > b_323) { b_323 } else { v_321 }) });
    }

    fn f_hsh_622_1(&self, n_4187: i64) -> f64 {
        let mut n_2_8404: f64 = f64::NAN;
        n_2_8404 = (m::sin((((n_4187 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8404 - (i64f(m::floor(n_2_8404)) as f64));
    }

    fn f_blowhole_944(&self, s_6642: &R<S8>) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut u_6643: f64 = f64::NAN;
        let mut x_6644: f64 = f64::NAN;
        let mut y_6645: f64 = f64::NAN;
        let mut i_6646: i64 = 0;
        let mut h_6647: f64 = f64::NAN;
        let mut c_6648: Arr<f64> = <Arr<f64>>::u();
        let mut a_6649: f64 = f64::NAN;
        let mut q_6650: f64 = f64::NAN;
        let mut j_6651: i64 = 0;
        if (s_6642.wy_.get() < 0.55) {
            return;
        }
        u_6643 = ((s_6642.t_.get() % 5.2) / 2.4);
        x_6644 = (s_6642.wx_.get() + (7.0 * s_6642.wd_.get()));
        y_6645 = (l_g_SF_6021.get(self.f_clamp_2_3(i64f(m::round(x_6644)), 0, 120)) - 2.0);
        c_6648 = self.g_CUR_6013.get(10);
        if ((u_6643 > 1.2) || (x_6644 < 8.0)) {
            return;
        }
        i_6646 = 0;;
        'l1: while (i_6646 < 9) {
            q_6650 = (((i_6646 - 4) as f64) / 4.0);;
            h_6647 = (((8.5 - (m::abs(q_6650) * 3.0)) - (2.0 * self.f_hsh_622_1((i_6646 * 7)))) * m::sin((m::min(1.0, u_6643) * 3.141592653589793)));;
            a_6649 = (0.9 * (1.0 - self.f_smooth01_150_2(u_6643, 0.6, 1.2)));;
            j_6651 = 1;
            'l2: while ((j_6651 as f64) < h_6647) {
                self.f_dot_913_4((x_6644 + ((q_6650 * (j_6651 as f64)) * 0.42)), (y_6645 - (j_6651 as f64)), &c_6648, (a_6649 * (0.55 + (0.45 * self.f_hsh_622_1(((i_6646 * 3) + j_6651))))));
                j_6651 = j_6651 + 1;
            }
            i_6646 = i_6646 + 1;
        }
    }

    fn f_deckTop_956(&self, s_6771: &R<S8>, x_6772: f64) -> f64 {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut y_6773: f64 = f64::NAN;
        y_6773 = l_g_SF_6021.get(self.f_clamp_2_3((i32f(x_6772) | i32i(0)), 0, 128));
        if (m::abs((x_6772 - s_6771.cx_.get())) > ((19.0 * m::abs(m::cos(s_6771.hd_.get()))) + 3.0)) {
            return y_6773;
        }
        return m::min(y_6773, ((s_6771.hy_.get() - 6.0) + ((x_6772 - s_6771.cx_.get()) * self.g_ROT_6064.s_.get())));
    }

    fn f_rainFall_957(&self, s_6774: &R<S8>, back_6775: i64) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut P_6776: R<S13> = <R<S13>>::u();
        let mut a_6777: f64 = f64::NAN;
        let mut i_6778: i64 = 0;
        let mut j_6779: i64 = 0;
        let mut n_6780: i64 = 0;
        let mut x_6781: f64 = f64::NAN;
        let mut y_6782: f64 = f64::NAN;
        let mut l_6783: i64 = 0;
        let mut sl_6784: f64 = f64::NAN;
        let mut c_6785: Arr<f64> = <Arr<f64>>::u();
        let mut h_6786: i64 = 0;
        let mut big_6787: bool = false;
        let mut n_2_9424: i64 = 0;
        let mut sl_2_9425: f64 = f64::NAN;
        let mut i_2_9426: i64 = 0;
        let mut y_3_9428: f64 = f64::NAN;
        let mut x_3_9430: f64 = f64::NAN;
        let mut l_3_9432: i64 = 0;
        let mut l_4_9433: i64 = 0;
        let mut j_3_9435: f64 = f64::NAN;
        P_6776 = s_6774.L_.get();
        a_6777 = P_6776.d[3].get();
        n_6780 = i64f(m::round((74.0 * a_6777)));
        sl_6784 = (0.08 + ((P_6776.d[0].get() - 0.15) * 0.42));
        c_6785 = self.g_CUR_6013.get(10);
        h_6786 = 52;
        big_6787 = ((a_6777 > 0.6) && (P_6776.d[1].get() < 0.5));
        sl_2_9425 = m::max(0.0, sl_6784);;
        if (a_6777 < 0.02) {
            return;
        }
        i_6778 = 0;;
        'l1: while (i_6778 < n_6780) {
            'c1: {
                if ((if ((((i_6778 % 10) as f64) / 10.0) < (P_6776.d[1].get() * 1.2)) { 1 } else { 0 }) != back_6775) {
                    break 'c1;
                }
                y_6782 = (((self.f_hsh_622_0(((i_6778 as f64) * 3.7)) * (h_6786 as f64)) + (s_6774.rp_.get() * (0.85 + (0.35 * self.f_hsh_622_0(((i_6778 as f64) * 2.2)))))) % (h_6786 as f64));;
                x_6781 = (if (P_6776.d[8].get() > 0.02) { (((34.0 + ((1.0 - P_6776.d[8].get()) * 40.0)) + (self.f_hsh_622_0((((i_6778 as f64) * 5.3) + 1.0)) * 54.0)) + ((y_6782 * sl_2_9425) * 0.5)) } else { (2.0 + (((self.f_hsh_622_0((((i_6778 as f64) * 5.3) + 1.0)) * 108.0) + (y_6782 * sl_2_9425)) % 110.0)) });;
                if ((P_6776.d[8].get() > 0.02) && (y_6782 < 14.0)) {
                    break 'c1;
                }
                l_6783 = (if ((i_6778 % 3) != 0) { 3 } else { 5 });;
                if big_6787 {
                    l_6783 = (l_6783 + 2);;
                }
                if (P_6776.d[1].get() > 0.5) {
                    l_6783 = (l_6783 + 2);;
                }
                if ((y_6782 - 2.0) > l_g_SF_6021.get((i32f(x_6781) | i32i(0)))) {
                    break 'c1;
                }
                j_6779 = 0;;
                'l2: while (j_6779 < l_6783) {
                    if ((y_6782 - (j_6779 as f64)) < l_g_SF_6021.get((i32f(x_6781) | i32i(0)))) {
                        self.f_dot_913_4((x_6781 - ((j_6779 as f64) * sl_2_9425)), (y_6782 - (j_6779 as f64)), &c_6785, ((if ((i_6778 % 3) != 0) { 0.42 } else { 0.72 }) * (1.0 - ((j_6779 as f64) * 0.1))));
                    }
                    j_6779 = j_6779 + 1;
                }
            }
            i_6778 = i_6778 + 1;
        }
        if (back_6775 != 0) {
            return;
        }
        n_2_9424 = i64f(m::round((22.0 * m::min(1.0, (a_6777 * 1.3)))));;
        i_2_9426 = 0;;
        'l3: while (i_2_9426 < n_2_9424) {
            'c3: {
                j_3_9435 = ((s_6774.t_.get() * (1.3 + (0.4 * self.f_hsh_622_1(i_2_9426)))) + self.f_hsh_622_1((i_2_9426 * 3)));;
                y_3_9428 = (j_3_9435 % 1.0);;
                x_3_9430 = (if (P_6776.d[8].get() > 0.02) { (36.0 + (self.f_hsh_622_0((((i_2_9426 as f64) * 7.1) + ((i64f(m::floor(j_3_9435)) as f64) * 1.7))) * 52.0)) } else { (5.0 + (self.f_hsh_622_0((((i_2_9426 as f64) * 7.1) + ((i64f(m::floor(j_3_9435)) as f64) * 1.7))) * 86.0)) });;
                if (y_3_9428 > 0.45) {
                    break 'c3;
                }
                l_3_9432 = i64f(m::round(l_g_SF_6021.get((i32f(x_3_9430) | i32i(0)))));;
                if (m::abs((x_3_9430 - s_6774.cx_.get())) > 22.0) {
                    self.f_dot_913_5(((x_3_9430 - 1.0) - (y_3_9428 * 3.0)), l_3_9432, &c_6785, (0.8 - y_3_9428));
                    self.f_dot_913_5(((x_3_9430 + 1.0) + (y_3_9428 * 3.0)), l_3_9432, &c_6785, (0.8 - y_3_9428));
                    self.f_dot_913_5(x_3_9430, ((l_3_9432 - 1) - (if (y_3_9428 < 0.2) { 1 } else { 0 })), &c_6785, (0.7 - y_3_9428));
                } else {
                    l_4_9433 = i64f(m::round(self.f_deckTop_956(&s_6774, x_3_9430)));;
                    self.f_dot_913_4(((x_3_9430 - 1.0) - (y_3_9428 * 2.0)), (((l_4_9433 - 1) as f64) - (y_3_9428 * 3.0)), &c_6785, 0.7);
                    self.f_dot_913_4(((x_3_9430 + 1.0) + (y_3_9428 * 2.0)), (((l_4_9433 - 1) as f64) - (y_3_9428 * 3.0)), &c_6785, 0.7);
                }
            }
            i_2_9426 = i_2_9426 + 1;
        }
    }

    fn f_m_948(&self, i_6669: i64, r_6670: i64, g_6671: i64, b_6672: i64, a_6673: f64) {
        { let t0 = (i_6669 * 3); let t1 = self.g_SHP_6019.get(t0); let t2 = (t1 + (((r_6670 as f64) - self.g_SHP_6019.get((i_6669 * 3))) * a_6673)); self.g_SHP_6019.set(t0, t2);  };
        { let t3 = ((i_6669 * 3) + 1); let t4 = self.g_SHP_6019.get(t3); let t5 = (t4 + (((g_6671 as f64) - self.g_SHP_6019.get(((i_6669 * 3) + 1))) * a_6673)); self.g_SHP_6019.set(t3, t5);  };
        { let t6 = ((i_6669 * 3) + 2); let t7 = self.g_SHP_6019.get(t6); let t8 = (t7 + (((b_6672 as f64) - self.g_SHP_6019.get(((i_6669 * 3) + 2))) * a_6673)); self.g_SHP_6019.set(t6, t8);  };
    }

    fn f_shipPal_947(&self, s_6664: &R<S8>) {
        let mut i_6665: i64 = 0;
        let mut F_6666: f64 = f64::NAN;
        let mut lm_6667: f64 = f64::NAN;
        F_6666 = s_6664.fa_.get();
        lm_6667 = s_6664.lamp_.get();
        i_6665 = 1;;
        'l1: while (i_6665 < 23) {
            self.f_lit_911(self.g_SHC_5992.get(i_6665), self.g_SHLIT_5993.get(i_6665), &self.g_SHP_6019, (i_6665 * 3));
            i_6665 = i_6665 + 1;
        }
        self.f_m_948(13, 255, 204, 108, lm_6667);
        self.f_m_948(16, 255, 240, 176, lm_6667);
        if (F_6666 > 0.02) {
            self.f_m_948(9, 255, 250, 255, (F_6666 * 0.6));
            self.f_m_948(19, 255, 200, 210, (F_6666 * 0.5));
            self.f_m_948(1, 255, 214, 236, (F_6666 * 0.4));
            self.f_m_948(7, 255, 230, 255, (F_6666 * 0.6));
            self.f_m_948(5, 255, 250, 240, (F_6666 * 0.6));
        }
    }

    fn f_sb_895_0(&self, x_6216: f64, y_6217: f64, v_6218: i64) {
        let l_g_SB_5990 = self.g_SB_5990.sl();
        let mut x_2_9177: i64 = 0;
        let mut y_2_9178: i64 = 0;
        x_2_9177 = i64f(m::round(x_6216));;
        y_2_9178 = i64f(m::round(y_6217));;
        if ((((x_2_9177 >= 0) && (x_2_9177 < 78)) && (y_2_9178 >= 0)) && (y_2_9178 < 56)) {
            l_g_SB_5990.seti(((y_2_9178 * 78) + x_2_9177), v_6218);;
        }
    }

    fn f_sbl_896_0(&self, x0_6219: f64, y0_6220: i64, x1_6221: f64, y1_6222: i64, v_6223: i64) {
        let mut n_6224: f64 = f64::NAN;
        let mut i_6225: i64 = 0;
        n_6224 = m::max(m::max(m::abs((x1_6221 - x0_6219)), ((y1_6222 - y0_6220).abs() as f64)), 1.0);
        i_6225 = 0;;
        'l1: while ((i_6225 as f64) <= n_6224) {
            self.f_sb_895_0((x0_6219 + (((x1_6221 - x0_6219) * (i_6225 as f64)) / n_6224)), ((y0_6220 as f64) + ((((y1_6222 - y0_6220) * i_6225) as f64) / n_6224)), v_6223);
            i_6225 = i_6225 + 1;
        }
    }

    fn f_sbl_896_1(&self, x0_6219: f64, y0_6220: i64, x1_6221: i64, y1_6222: i64, v_6223: i64) {
        let mut n_6224: f64 = f64::NAN;
        let mut i_6225: i64 = 0;
        n_6224 = m::max(m::max(m::abs(((x1_6221 as f64) - x0_6219)), ((y1_6222 - y0_6220).abs() as f64)), 1.0);
        i_6225 = 0;;
        'l1: while ((i_6225 as f64) <= n_6224) {
            self.f_sb_895_0((x0_6219 + ((((x1_6221 as f64) - x0_6219) * (i_6225 as f64)) / n_6224)), ((y0_6220 as f64) + ((((y1_6222 - y0_6220) * i_6225) as f64) / n_6224)), v_6223);
            i_6225 = i_6225 + 1;
        }
    }

    fn f_spar_908(&self, ch_6328: f64) {
        self.f_sbl_896_0((39.0 + (18.0 * ch_6328)), (42 - 7), (39.0 + (28.0 * ch_6328)), (42 - 12), 7);
        self.f_sbl_896_0((39.0 + (18.0 * ch_6328)), (42 - 6), (39.0 + (25.0 * ch_6328)), (42 - 10), 8);
    }

    fn f_sb_895_1(&self, x_6216: f64, y_6217: i64, v_6218: i64) {
        let l_g_SB_5990 = self.g_SB_5990.sl();
        let mut x_2_9177: i64 = 0;
        let mut y_2_9178: i64 = 0;
        x_2_9177 = i64f(m::round(x_6216));;
        y_2_9178 = y_6217;;
        if ((((x_2_9177 >= 0) && (x_2_9177 < 78)) && (y_2_9178 >= 0)) && (y_2_9178 < 56)) {
            l_g_SB_5990.seti(((y_2_9178 * 78) + x_2_9177), v_6218);;
        }
    }

    fn f_jibs_906(&self, s_6315: &R<S8>, ch_6316: f64, sh_6317: f64) {
        let mut P_6318: R<S13> = <R<S13>>::u();
        let mut q_6319: f64 = f64::NAN;
        let mut j_6320: i64 = 0;
        let mut xs_6321: f64 = f64::NAN;
        let mut xl_6322: f64 = f64::NAN;
        let mut w_6323: f64 = f64::NAN;
        let mut i_6324: i64 = 0;
        let mut g_6325: i64 = 0;
        let mut bel_6326: f64 = f64::NAN;
        P_6318 = s_6315.L_.get();
        q_6319 = s_6315.sail_.r().get(4);
        g_6325 = (if (ch_6316 < 0.0) { (-1) } else { 1 });
        bel_6326 = (2.2 * m::min(1.0, (P_6318.d[0].get() * 1.5)));
        if (q_6319 > 0.05) {
            j_6320 = 0;;
            'l1: while (j_6320 < 15) {
                xs_6321 = (13.0 + (((j_6320 + 1) as f64) * 0.93));;
                xl_6322 = ((14.2 + ((j_6320 as f64) * 0.25)) + (if (j_6320 > 10) { (((j_6320 - 10) as f64) * 1.6) } else { 0.0 }));;
                w_6323 = ((xs_6321 - xl_6322) * q_6319);;
                i_6324 = 0;;
                'l2: while ((i_6324 as f64) <= (w_6323 * m::abs(ch_6316))) {
                    self.f_sb_895_1((((39.0 + (xs_6321 * ch_6316)) - ((i_6324 * g_6325) as f64)) + ((bel_6326 * m::sin((((j_6320 as f64) / 15.0) * 3.1))) * sh_6317)), ((42 - 26) + j_6320), (if ((i_6324 as f64) > (w_6323 * 0.6)) { 10 } else { (if (i_6324 < 1) { 11 } else { 9 }) }));
                    i_6324 = i_6324 + 1;
                }
                j_6320 = j_6320 + 1;
            }
        } else {
            self.f_sbl_896_0((39.0 + (21.0 * ch_6316)), (42 - 16), (39.0 + (26.0 * ch_6316)), (42 - 12), 10);
        }
    }

    fn f_sb_895_2(&self, x_6216: i64, y_6217: i64, v_6218: i64) {
        let l_g_SB_5990 = self.g_SB_5990.sl();
        let mut x_2_9177: i64 = 0;
        let mut y_2_9178: i64 = 0;
        x_2_9177 = x_6216;;
        y_2_9178 = y_6217;;
        if ((((x_2_9177 >= 0) && (x_2_9177 < 78)) && (y_2_9178 >= 0)) && (y_2_9178 < 56)) {
            l_g_SB_5990.seti(((y_2_9178 * 78) + x_2_9177), v_6218);;
        }
    }

    fn f_sq_904(&self, mx_6266: f64, y0_6267: i64, h_6268: i64, hw_6269: f64, set_6270: f64, sb0_6271: f64, cb_6272: f64, bel_6273: f64, fl_6274: f64, limp_6275: f64, red_6276: bool) {
        let l_g_SB_5990 = self.g_SB_5990.sl();
        let mut L_6277: i64 = 0;
        let mut n_6278: f64 = f64::NAN;
        let mut N_6279: i64 = 0;
        let mut w_6280: f64 = f64::NAN;
        let mut j_6281: i64 = 0;
        let mut t_6283: f64 = f64::NAN;
        let mut b_6284: f64 = f64::NAN;
        let mut x0_6285: i64 = 0;
        let mut x1_6286: i64 = 0;
        let mut x_6287: i64 = 0;
        let mut v_6288: f64 = f64::NAN;
        let mut c_6289: i64 = 0;
        let mut x_2_9195: i64 = 0;
        L_6277 = (if red_6276 { 19 } else { 9 });
        n_6278 = ((h_6268 as f64) * set_6270);
        N_6279 = i64f(m::round(n_6278));
        w_6280 = m::max(1.2, (hw_6269 * m::abs(sb0_6271)));
        if (set_6270 < 0.14) {
            x_6287 = i64f(m::round((mx_6266 - w_6280)));;
            'l1: while (x_6287 <= i64f(m::round((mx_6266 + w_6280)))) {
                self.f_sb_895_2(x_6287, y0_6267, (if ((i32i(x_6287) & i32i(3)) == 1) { (L_6277 + 2) } else { (L_6277 + 1) }));
                x_6287 = x_6287 + 1;
            }
            self.f_sbl_896_0(((mx_6266 - w_6280) - 0.6), (y0_6267 - 1), ((mx_6266 + w_6280) + 0.6), (y0_6267 - 1), 8);
            return;
        }
        j_6281 = 0;;
        'l2: while (j_6281 < N_6279) {
            t_6283 = (((j_6281 as f64) + 0.5) / m::max((N_6279 as f64), ((h_6268 as f64) * 0.5)));;
            b_6284 = (((bel_6273 * m::sin((3.1416 * m::min(1.0, ((t_6283 * 0.94) + 0.03))))) + (fl_6274 * t_6283)) * cb_6272);;
            x0_6285 = i64f(m::round((((mx_6266 - w_6280) - ((j_6281 as f64) * 0.08)) + b_6284)));;
            x1_6286 = i64f(m::round((((mx_6266 + w_6280) + ((j_6281 as f64) * 0.08)) + b_6284)));;
            x_2_9195 = x0_6285;;
            'l3: while (x_2_9195 <= x1_6286) {
                v_6288 = (((x_2_9195 - x0_6285) as f64) / (1.max((x1_6286 - x0_6285)) as f64));;
                c_6289 = (if (v_6288 > 0.82) { 2 } else { (if (v_6288 > 0.58) { 1 } else { 0 }) });;
                if ((limp_6275 > 0.4) && (((x_2_9195 - x0_6285) % 3) == 2)) {
                    c_6289 = 2.min((c_6289 + 1));;
                }
                if ((j_6281 == (N_6279 - 1)) && (c_6289 == 0)) {
                    c_6289 = 1;;
                }
                if (((x_2_9195 >= 0) && (x_2_9195 < 78)) && ((y0_6267 + j_6281) >= 0)) {
                    l_g_SB_5990.seti((((y0_6267 + j_6281) * 78) + x_2_9195), (L_6277 + c_6289));;
                }
                x_2_9195 = x_2_9195 + 1;
            }
            j_6281 = j_6281 + 1;
        }
        self.f_sbl_896_0(((mx_6266 - w_6280) - 0.6), (y0_6267 - 1), ((mx_6266 + w_6280) + 0.6), (y0_6267 - 1), 8);
    }

    fn f_mastDraw_905(&self, k_6290: i64, s_6291: &R<S8>, ch_6292: f64, sh_6293: f64, br_6294: f64) {
        let mut M_6295: [f64; 3] = <[f64; 3]>::u();
        let mut mx_6296: f64 = f64::NAN;
        let mut top_6297: f64 = f64::NAN;
        let mut q_6298: Arr<f64> = <Arr<f64>>::u();
        let mut P_6299: R<S13> = <R<S13>>::u();
        let mut a_6300: f64 = f64::NAN;
        let mut sb0_6301: f64 = f64::NAN;
        let mut cb_6302: f64 = f64::NAN;
        let mut bel_6303: f64 = f64::NAN;
        let mut fl_6304: f64 = f64::NAN;
        let mut lp_6305: f64 = f64::NAN;
        let mut y_6306: f64 = f64::NAN;
        let mut o_6307: i64 = 0;
        let mut xe_6308: f64 = f64::NAN;
        let mut w_6309: f64 = f64::NAN;
        let mut i_6310: i64 = 0;
        let mut m_6311: f64 = f64::NAN;
        let mut g_6312: i64 = 0;
        let mut bb_6313: f64 = f64::NAN;
        let mut y1_6314: f64 = f64::NAN;
        let mut y_2_9203: i64 = 0;
        let mut y_3_9204: i64 = 0;
        let mut y_4_9205: i64 = 0;
        let mut w_3_9208: i64 = 0;
        M_6295 = self.g_MST_6006.get(k_6290);
        mx_6296 = (39.0 + (M_6295[0] * ch_6292));
        top_6297 = (42.0 - M_6295[1]);
        q_6298 = s_6291.sail_.get();
        P_6299 = s_6291.L_.get();
        a_6300 = (br_6294 + s_6291.hd_.get());
        sb0_6301 = m::sin(a_6300);
        cb_6302 = m::cos(a_6300);
        bel_6303 = (2.6 * m::min(1.0, (P_6299.d[0].get() * 1.6)));
        fl_6304 = (if (P_6299.d[0].get() > 0.7) { ((0.7 * m::sin(((s_6291.t_.get() * 5.0) + (k_6290 as f64)))) * (P_6299.d[0].get() - 0.7)) } else { 0.0 });
        lp_6305 = (1.0 - m::min(1.0, (P_6299.d[0].get() * 5.0)));
        o_6307 = (if (k_6290 == 1) { 0 } else { (if (k_6290 == 2) { 1 } else { 3 }) });
        y_6306 = top_6297;;
        'l1: while (y_6306 < ((42 - 5) as f64)) {
            self.f_sb_895_0(mx_6296, y_6306, (if (y_6306 < (top_6297 + 9.0)) { 8 } else { 7 }));
            y_6306 = y_6306 + 1.0;
        }
        if (k_6290 == 0) {
            self.f_sbl_896_0(mx_6296, (42 - 19), (39.0 - (19.5 * ch_6292)), (42 - 22), 8);
            self.f_sbl_896_0(mx_6296, (42 - 10), (39.0 - (21.5 * ch_6292)), (42 - 10), 7);
            if (q_6298.get(3) > 0.05) {
                y_2_9203 = 0;;
                'l2: while (y_2_9203 < 11) {
                    xe_6308 = (39.0 - ((19.2 + ((y_2_9203 as f64) * 0.2)) * ch_6292));
                    w_6309 = ((xe_6308 - mx_6296) * q_6298.get(3));
                    m_6311 = m::abs(w_6309);
                    g_6312 = (if (w_6309 > 0.0) { 1 } else { (-1) });
                    bb_6313 = (((1.6 * m::sin(((((y_2_9203 as f64) + 0.5) / 11.0) * 3.14))) * sh_6293) * m::min(1.0, (P_6299.d[0].get() * 1.5)));
                    y1_6314 = (((42.0 - 20.5) + (y_2_9203 as f64)) - 0.0);
                    i_6310 = 1;;
                    'l3: while ((i_6310 as f64) < m_6311) {
                        if ((y_2_9203 > 0) || ((i_6310 as f64) > (m_6311 * 0.4))) {
                            self.f_sb_895_0(((mx_6296 + ((g_6312 * i_6310) as f64)) + bb_6313), (y1_6314 + 0.5), (if ((i_6310 as f64) > (m_6311 * 0.7)) { 19 } else { (if (i_6310 > 2) { 20 } else { 21 }) }));
                        }
                        i_6310 = i_6310 + 1;
                    }
                    y_2_9203 = y_2_9203 + 1;
                }
            } else {
                self.f_sbl_896_0((mx_6296 - ((1 * (if (ch_6292 < 0.0) { (-1) } else { 1 })) as f64)), (42 - 19), (mx_6296 - ((1 * (if (ch_6292 < 0.0) { (-1) } else { 1 })) as f64)), (42 - 11), 20);
            }
        } else {
            self.f_sq_904(mx_6296, ((42 - 15) + (if (k_6290 == 2) { 1 } else { 0 })), (if (k_6290 == 2) { 5 } else { 6 }), (6.6 * M_6295[2]), q_6298.get(0), sb0_6301, cb_6302, bel_6303, fl_6304, lp_6305, false);
        }
        self.f_sq_904(mx_6296, ((42 - 22) + o_6307), (if (k_6290 != 0) { 5 } else { 4 }), (5.6 * M_6295[2]), q_6298.get(1), sb0_6301, cb_6302, (bel_6303 * 0.9), fl_6304, lp_6305, true);
        self.f_sq_904(mx_6296, ((42 - 27) + o_6307), 3, (4.4 * M_6295[2]), q_6298.get(2), sb0_6301, cb_6302, (bel_6303 * 0.6), fl_6304, lp_6305, false);
        if (P_6299.d[15].get() > 0.25) {
            y_3_9204 = (-5);;
            'l4: while (y_3_9204 < 6) {
                if (self.f_hsh_622_0((((y_3_9204 as f64) * 3.7) + (k_6290 as f64))) < P_6299.d[15].get()) {
                    self.f_sb_895_1((mx_6296 + ((y_3_9204 as f64) * m::abs(sb0_6301))), (((42 - 17) + (if (k_6290 == 2) { 1 } else { 0 })) - (if (k_6290 != 0) { 0 } else { (-8) })), 17);
                    if ((y_3_9204 > (-5)) && (y_3_9204 < 5)) {
                        self.f_sb_895_1((mx_6296 + ((y_3_9204 as f64) * m::abs(sb0_6301))), ((42 - 24) + o_6307), 17);
                    }
                }
                y_3_9204 = y_3_9204 + 1;
            }
        }
        if (((P_6299.d[16].get() > 0.2) && (q_6298.get(0) < 0.2)) && (k_6290 != 0)) {
            y_4_9205 = (-6);;
            'l5: while (y_4_9205 < 7) {
                w_3_9208 = 0;;
                'l6: while (w_3_9208 < i64f(m::round((((1 + (((y_4_9205 + 6) * 7) % 3)) as f64) * P_6299.d[16].get())))) {
                    self.f_sb_895_1((mx_6296 + ((y_4_9205 as f64) * m::abs(sb0_6301))), ((42 - 13) + w_3_9208), 18);
                    w_3_9208 = w_3_9208 + 1;
                }
                y_4_9205 = (y_4_9205 + 3);;
            }
        }
    }

    fn f_railAt_897(&self, u_6226: f64) -> i64 {
        return (if (u_6226 < (-0.52)) { 9 } else { (if (u_6226 > 0.72) { 7 } else { 6 }) });
    }

    fn f_hullDraw_898(&self, ch_6227: f64, sh_6228: f64) {
        let l_g_SB_5990 = self.g_SB_5990.sl();
        let mut n_6229: i64 = 0;
        let mut i_6230: i64 = 0;
        let mut u_6231: f64 = f64::NAN;
        let mut r_6232: i64 = 0;
        let mut y_6233: i64 = 0;
        let mut rail_6234: i64 = 0;
        let mut hl2_6235: f64 = f64::NAN;
        let mut b_6236: f64 = f64::NAN;
        let mut xm_6237: f64 = f64::NAN;
        let mut dx_6238: f64 = f64::NAN;
        let mut x0_6239: i64 = 0;
        let mut x1_6240: i64 = 0;
        let mut x_6241: i64 = 0;
        let mut c_6242: f64 = f64::NAN;
        let mut v_6243: f64 = f64::NAN;
        let mut dir_6244: i64 = 0;
        let mut end_6245: f64 = f64::NAN;
        n_6229 = 60;
        dir_6244 = (if (sh_6228 >= 0.0) { 1 } else { (-1) });
        end_6245 = m::abs(sh_6228);
        i_6230 = 0;;
        'l1: while (i_6230 <= n_6229) {
            u_6231 = (((((i_6230 as f64) / (n_6229 as f64)) * 2.0) - 1.0) * (dir_6244 as f64));;
            rail_6234 = self.f_railAt_897(u_6231);;
            y_6233 = (-rail_6234);;
            'l2: while (y_6233 < 5) {
                hl2_6235 = (if (y_6233 < 0) { (19.5 + (if (u_6231 > 0.0) { (((-y_6233) as f64) * 0.18) } else { 0.0 })) } else { (19.0 - ((y_6233 as f64) * 1.1)) });;
                b_6236 = ((5.2 * (if (u_6231 > 0.2) { (1.0 - m::sq(((u_6231 - 0.2) / 0.8))) } else { (if (u_6231 < (-0.7)) { (1.0 - (((-0.7) - u_6231) * 0.6)) } else { 1.0 }) })) * (if (y_6233 < 0) { 1.0 } else { (1.0 - ((y_6233 as f64) * 0.14)) }));;
                xm_6237 = ((u_6231 * hl2_6235) * ch_6227);;
                dx_6238 = (b_6236 * end_6245);;
                x0_6239 = i64f(m::round(((39.0 + xm_6237) - dx_6238)));;
                x1_6240 = i64f(m::round(((39.0 + xm_6237) + dx_6238)));;
                r_6232 = (y_6233 + 6);;
                v_6243 = (if (r_6232 < 0) { ((if (y_6233 == (-rail_6234)) { 5 } else { (if (y_6233 == ((-rail_6234) + 1)) { 1 } else { 2 }) }) as f64) } else { (if ((u_6231 > 0.72) && (y_6233 < (-5))) { ((if (y_6233 == (-rail_6234)) { 5 } else { 1 }) as f64) } else { (if ((u_6231 < (-0.52)) && (y_6233 == (-6))) { 5.0 } else { self.g_ROWC_5997.get(r_6232) }) }) });;
                if ((((y_6233 > (-5)) && (y_6233 < 0)) && (m::abs(u_6231) > 0.94)) && (((dir_6244 as f64) * u_6231) > 0.0)) {
                    v_6243 = ((if (v_6243 == 4.0) { 4 } else { 3 }) as f64);;
                }
                x_6241 = x0_6239;;
                'l3: while (x_6241 <= x1_6240) {
                    'c3: {
                        if ((x_6241 < 0) || (x_6241 >= 78)) {
                            break 'c3;
                        }
                        c_6242 = v_6243;;
                        if ((((end_6245 > 0.45) && ((x_6241 as f64) > ((39.0 + xm_6237) + (dx_6238 * 0.35)))) && (v_6243 != 5.0)) && (v_6243 != 6.0)) {
                            c_6242 = (if (v_6243 == 1.0) { 2.0 } else { (if (v_6243 == 2.0) { 3.0 } else { (if (v_6243 == 4.0) { 10.0 } else { v_6243 }) }) });;
                        }
                        l_g_SB_5990.set((((42 + y_6233) * 78) + x_6241), c_6242);;
                    }
                    x_6241 = x_6241 + 1;
                }
                y_6233 = y_6233 + 1;
            }
            i_6230 = i_6230 + 1;
        }
    }

    fn f_ports_900(&self, ch_6249: f64, sh_6250: f64, near_6251: i64, w_6252: i64) {
        let mut i_6253: i64 = 0;
        let mut x_6254: f64 = f64::NAN;
        let mut j_6255: i64 = 0;
        i_6253 = 0;;
        'l1: while (i_6253 < 9) {
            x_6254 = ((39.0 + ((if (i_6253 < 6) { ((-6.5) + ((i_6253 as f64) * 4.2)) } else { ((-17.5) + (((i_6253 - 6) * 3) as f64)) }) * ch_6249)) - ((5.0 * sh_6250) * (near_6251 as f64)));;
            j_6255 = 0;;
            'l2: while (j_6255 < w_6252) {
                self.f_sb_895_1((x_6254 + (j_6255 as f64)), (if (i_6253 < 6) { (42 - 3) } else { (42 - 7) }), 13);
                j_6255 = j_6255 + 1;
            }
            i_6253 = i_6253 + 1;
        }
    }

    fn f_greatCabin_901(&self, ch_6256: f64) {
        let mut x_6257: f64 = f64::NAN;
        let mut i_6258: i64 = 0;
        x_6257 = (39.0 - (19.5 * ch_6256));
        i_6258 = (-3);;
        'l1: while (i_6258 < 4) {
            self.f_sb_895_1((x_6257 + (i_6258 as f64)), (42 - 7), (if ((i32i(i_6258) & i32i(1)) != 0) { 13 } else { 4 }));
            self.f_sb_895_1((x_6257 + (i_6258 as f64)), (42 - 6), (if ((i32i(i_6258) & i32i(1)) != 0) { 13 } else { 4 }));
            self.f_sb_895_1((x_6257 + (i_6258 as f64)), (42 - 9), 5);
            self.f_sb_895_1((x_6257 + (i_6258 as f64)), (42 - 4), 5);
            i_6258 = i_6258 + 1;
        }
    }

    fn f_stem_902(&self, ch_6259: f64) {
        let mut x_6260: f64 = f64::NAN;
        let mut y_6261: i64 = 0;
        x_6260 = (39.0 + (19.0 * ch_6259));
        y_6261 = (-7);;
        'l1: while (y_6261 < 3) {
            self.f_sb_895_1(x_6260, (42 + y_6261), (if (y_6261 < (-5)) { 5 } else { 8 }));
            y_6261 = y_6261 + 1;
        }
    }

    fn f_snowRail_903(&self, ch_6262: f64, cold_6263: f64) {
        let mut i_6264: i64 = 0;
        let mut u_6265: f64 = f64::NAN;
        i_6264 = 0;;
        'l1: while (i_6264 < 40) {
            u_6265 = ((((i_6264 as f64) / 39.0) * 2.0) - 1.0);;
            if (self.f_hsh_622_0(((i_6264 as f64) * 1.7)) < (cold_6263 * 1.1)) {
                self.f_sb_895_1((39.0 + ((u_6265 * 19.8) * ch_6262)), ((42 - self.f_railAt_897(u_6265)) - 1), 17);
            }
            i_6264 = i_6264 + 1;
        }
    }

    fn f_hullTrim_899(&self, ch_6246: f64, sh_6247: f64, cold_6248: f64) {
        if ((ch_6246 > 0.35) || (ch_6246 < (-0.35))) {
            self.f_ports_900((ch_6246 + 1e-9), sh_6247, (if (ch_6246 >= 0.0) { 1 } else { (-1) }), (if ((ch_6246 > 0.8) || (ch_6246 < (-0.8))) { 2 } else { 1 }));
        }
        if (sh_6247 < (-0.5)) {
            self.f_greatCabin_901(ch_6246);
        }
        if (sh_6247 > 0.8) {
            self.f_stem_902(ch_6246);
        }
        if (cold_6248 > 0.05) {
            self.f_snowRail_903(ch_6246, cold_6248);
        }
    }

    fn f_dressShip_907(&self, s_6327: &R<S8>) {
        let mut ch_6328: f64 = f64::NAN;
        let mut sh_6329: f64 = f64::NAN;
        let mut br_6330: f64 = f64::NAN;
        let mut P_6331: R<S13> = <R<S13>>::u();
        let mut i_6332: f64 = f64::NAN;
        let mut sh_2_9219: f64 = f64::NAN;
        let mut i_2_9220: i64 = 0;
        ch_6328 = m::cos(s_6327.hd_.get());
        sh_6329 = m::sin(s_6327.hd_.get());
        br_6330 = ((if (sh_6329 < 0.0) { (-0.96) } else { 0.96 }) * ch_6328);
        P_6331 = s_6327.L_.get();
        let _ = self.g_SB_5990.fill(0.0, f64::NAN, f64::NAN);
        self.f_sbl_896_0((39.0 + (0.5 * ch_6328)), (42 - 30), (39.0 + (12.5 * ch_6328)), (42 - 22), 12);
        self.f_sbl_896_1((39.0 - (12.0 * ch_6328)), (42 - 26), 39, (42 - 19), 12);
        self.f_sbl_896_0((39.0 - (12.0 * ch_6328)), (42 - 26), (39.0 - (20.0 * ch_6328)), (42 - 9), 12);
        self.f_sbl_896_0((39.0 + (12.5 * ch_6328)), (42 - 28), (39.0 + (28.0 * ch_6328)), (42 - 12), 12);
        if (sh_6329 <= 0.0) {
            self.f_spar_908(ch_6328);
            self.f_jibs_906(&s_6327, ch_6328, sh_6329);
            self.f_mastDraw_905(2, &s_6327, ch_6328, sh_6329, br_6330);
            self.f_mastDraw_905(1, &s_6327, ch_6328, sh_6329, br_6330);
            self.f_mastDraw_905(0, &s_6327, ch_6328, sh_6329, br_6330);
            self.f_hullDraw_898((ch_6328 + 1e-9), (sh_6329 + 1e-9));
            self.f_hullTrim_899(ch_6328, sh_6329, P_6331.d[15].get());
        } else {
            self.f_mastDraw_905(0, &s_6327, ch_6328, sh_6329, br_6330);
            self.f_mastDraw_905(1, &s_6327, ch_6328, sh_6329, br_6330);
            if (sh_6329 > 0.4) {
                self.f_hullDraw_898((ch_6328 + 1e-9), (sh_6329 + 1e-9));
                self.f_hullTrim_899(ch_6328, sh_6329, P_6331.d[15].get());
                self.f_mastDraw_905(2, &s_6327, ch_6328, sh_6329, br_6330);
                self.f_jibs_906(&s_6327, ch_6328, sh_6329);
            } else {
                self.f_mastDraw_905(2, &s_6327, ch_6328, sh_6329, br_6330);
                self.f_jibs_906(&s_6327, ch_6328, sh_6329);
                self.f_hullDraw_898((ch_6328 + 1e-9), (sh_6329 + 1e-9));
                self.f_hullTrim_899(ch_6328, sh_6329, P_6331.d[15].get());
            }
            self.f_spar_908(ch_6328);
        }
        i_6332 = (39.0 - (20.5 * ch_6328));;
        if (sh_6329 < 0.6) {
            self.f_sb_895_1(i_6332, (42 - 10), 15);
            self.f_sb_895_1(i_6332, (42 - 11), 16);
            self.f_sb_895_1(i_6332, (42 - 12), 16);
            self.f_sb_895_1((i_6332 + 1.0), (42 - 11), 16);
            self.f_sb_895_1((i_6332 + 1.0), (42 - 12), 16);
            self.f_sb_895_1(i_6332, (42 - 13), 15);
            self.f_sb_895_1((i_6332 + 1.0), (42 - 13), 15);
        }
        if (P_6331.d[17].get() > 0.05) {
            i_2_9220 = 0;;
            'l1: while (i_2_9220 < 30) {
                if (self.f_hsh_622_0(((i_2_9220 as f64) * 5.7)) < (P_6331.d[17].get() * 0.7)) {
                    sh_2_9219 = ((((i_2_9220 as f64) / 29.0) * 2.0) - 1.0);;
                    self.f_sb_895_1((39.0 + ((sh_2_9219 * 19.0) * ch_6328)), ((42 - self.f_railAt_897(sh_2_9219)) - 1), 17);
                }
                i_2_9220 = i_2_9220 + 1;
            }
        }
    }

    fn f_drawShip_949(&self, s_6674: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_INX1_5968 = self.g_INX1_5968.sl();
        let l_g_SB_5990 = self.g_SB_5990.sl();
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let l_g_SHA_5994 = self.g_SHA_5994.sl();
        let mut x_6675: i64 = 0;
        let mut y_6676: i64 = 0;
        let mut u_6677: i64 = 0;
        let mut v_6678: i64 = 0;
        let mut i_6679: i64 = 0;
        let mut n_6680: i64 = 0;
        let mut dx_6681: f64 = f64::NAN;
        let mut dy_6682: f64 = f64::NAN;
        let mut c_6683: f64 = f64::NAN;
        let mut r_6684: f64 = f64::NAN;
        let mut a_6685: f64 = f64::NAN;
        let mut d_6686: f64 = f64::NAN;
        let mut m_6687: i64 = 0;
        let mut cy_6688: f64 = f64::NAN;
        let mut sh_6689: f64 = f64::NAN;
        let mut lx_6690: f64 = f64::NAN;
        let mut k_6691: f64 = f64::NAN;
        let mut uu_6692: f64 = f64::NAN;
        let mut vv_6693: f64 = f64::NAN;
        let mut f_6694: f64 = f64::NAN;
        let mut e_6695: f64 = f64::NAN;
        let mut j_6696: i64 = 0;
        let mut q_6697: i64 = 0;
        let mut n2_6698: i64 = 0;
        let mut w_6699: f64 = f64::NAN;
        let mut g_6700: f64 = f64::NAN;
        let mut xa_6701: i64 = 0;
        let mut xb_6702: i64 = 0;
        let mut f_2_9376: f64 = f64::NAN;
        let mut f_4_9378: f64 = f64::NAN;
        let mut j_3_9381: i64 = 0;
        let mut d_2_9385: f64 = f64::NAN;
        c_6683 = self.g_ROT_6064.c_.get();
        r_6684 = self.g_ROT_6064.s_.get();
        cy_6688 = (s_6674.hy_.get() + 0.5);
        sh_6689 = (s_6674.L_.r().d[11].get() * (1.0 - (l_g_HW_6017.get(2) * 0.6)));
        lx_6690 = self.f_lightX_922(&s_6674);
        k_6691 = (0.13 * s_6674.L_.r().d[11].get());
        xa_6701 = 2.max(i64f(m::floor((s_6674.cx_.get() - 33.0))));
        xb_6702 = 104.min(i64f(m::ceil((s_6674.cx_.get() + 33.0))));
        self.f_shipPal_947(&s_6674);
        self.f_dressShip_907(&s_6674);
        y_6676 = 1;;
        'l1: while (y_6676 < 54) {
            x_6675 = xa_6701;;
            'l2: while (x_6675 < xb_6702) {
                'c2: {
                    dx_6681 = (((x_6675 as f64) + 0.5) - s_6674.cx_.get());;
                    dy_6682 = (((y_6676 as f64) + 0.5) - cy_6688);;
                    uu_6692 = ((((dx_6681 * c_6683) + (dy_6682 * r_6684)) + 39.0) + 0.501);;
                    vv_6693 = (((((-dx_6681) * r_6684) + (dy_6682 * c_6683)) + 42.0) + 0.001);;
                    u_6677 = i64f(m::floor(uu_6692));;
                    v_6678 = i64f(m::floor(vv_6693));;
                    if (((((u_6677 < 0) || (v_6678 < 0)) || (u_6677 >= 78)) || (v_6678 >= 56)) || (x_6675 > l_g_INX1_5968.geti(y_6676))) {
                        break 'c2;
                    }
                    n_6680 = l_g_SB_5990.geti(((v_6678 * 78) + u_6677));;
                    f_6694 = (vv_6693 - (v_6678 as f64));;
                    e_6695 = 0.0;;
                    j_6696 = v_6678;;
                    q_6697 = u_6677;;
                    if ((f_6694 < 0.18) && (v_6678 > 0)) {
                        j_6696 = (v_6678 - 1);;
                        e_6695 = (0.5 - (f_6694 * 2.77));;
                    } else {
                        if ((f_6694 > 0.82) && (v_6678 < (56 - 1))) {
                            j_6696 = (v_6678 + 1);;
                            e_6695 = ((f_6694 - 0.82) * 2.77);;
                        } else {
                            f_2_9376 = (uu_6692 - (u_6677 as f64));;
                            if ((f_2_9376 < 0.18) && (u_6677 > 0)) {
                                q_6697 = (u_6677 - 1);;
                                e_6695 = (0.5 - (f_2_9376 * 2.77));;
                            } else {
                                if ((f_2_9376 > 0.82) && (u_6677 < (78 - 1))) {
                                    q_6697 = (u_6677 + 1);;
                                    e_6695 = ((f_2_9376 - 0.82) * 2.77);;
                                }
                            }
                        }
                    }
                    n2_6698 = (if (e_6695 > 0.0) { l_g_SB_5990.geti(((j_6696 * 78) + q_6697)) } else { n_6680 });;
                    if (!(n_6680 != 0) && !(n2_6698 != 0)) {
                        break 'c2;
                    }
                    if (n_6680 == n2_6698) {
                        e_6695 = 0.0;;
                    }
                    i_6679 = (((y_6676 * 128) + x_6675) * 3);;
                    d_6686 = ((y_6676 as f64) - l_g_SF_6021.get(x_6675));;
                    w_6699 = (if (d_6686 > 0.5) { 0.55 } else { 1.0 });;
                    m_6687 = (n_6680 * 3);;
                    if (e_6695 == 0.0) {
                        self.f_bl_912_0(i_6679, self.g_SHP_6019.get(m_6687), self.g_SHP_6019.get((m_6687 + 1)), self.g_SHP_6019.get((m_6687 + 2)), (l_g_SHA_5994.get(n_6680) * w_6699));
                    } else {
                        j_3_9381 = (n2_6698 * 3);;
                        a_6685 = (if (n_6680 != 0) { (l_g_SHA_5994.get(n_6680) * (1.0 - e_6695)) } else { 0.0 });;
                        g_6700 = (if (n2_6698 != 0) { (l_g_SHA_5994.get(n2_6698) * e_6695) } else { 0.0 });;
                        f_4_9378 = (a_6685 + g_6700);;
                        self.f_bl_912_0(i_6679, (((self.g_SHP_6019.get(m_6687) * a_6685) + (self.g_SHP_6019.get(j_3_9381) * g_6700)) / f_4_9378), (((self.g_SHP_6019.get((m_6687 + 1)) * a_6685) + (self.g_SHP_6019.get((j_3_9381 + 1)) * g_6700)) / f_4_9378), (((self.g_SHP_6019.get((m_6687 + 2)) * a_6685) + (self.g_SHP_6019.get((j_3_9381 + 2)) * g_6700)) / f_4_9378), (f_4_9378 * w_6699));
                    }
                    if ((sh_6689 > 0.05) && (d_6686 < 1.0)) {
                        d_2_9385 = (m::abs(((x_6675 as f64) - lx_6690)) - 9.0);;
                        if (d_2_9385 > 0.0) {
                            self.f_bl_912_0(i_6679, self.g_CUR_6013.at(5).get(0), self.g_CUR_6013.at(5).get(1), self.g_CUR_6013.at(5).get(2), (m::min(1.0, (d_2_9385 / 6.0)) * k_6691));
                        }
                    }
                }
                x_6675 = x_6675 + 1;
            }
            y_6676 = y_6676 + 1;
        }
    }

    fn f_place_946(&self, s_6661: &R<S8>, u_6662: f64, v_6663: f64) -> Arr<f64> {
        self.g_PT_6065.set(0, ((s_6661.cx_.get() + ((u_6662 - 39.0) * self.g_ROT_6064.c_.get())) - ((v_6663 - 42.0) * self.g_ROT_6064.s_.get())));;
        self.g_PT_6065.set(1, (((s_6661.hy_.get() + 0.5) + ((u_6662 - 39.0) * self.g_ROT_6064.s_.get())) + ((v_6663 - 42.0) * self.g_ROT_6064.c_.get())));;
        return self.g_PT_6065.clone();
    }

    fn f_dot_913_7(&self, x_6365: i64, y_6366: f64, c_6367: &Arr<f64>, a_6368: f64) {
        let mut x_2_9234: i64 = 0;
        let mut y_2_9235: i64 = 0;
        x_2_9234 = x_6365;;
        y_2_9235 = i64f(m::floor(y_6366));;
        if ((((x_2_9234 < 1) || (x_2_9234 > 106)) || (y_2_9235 < 1)) || (y_2_9235 > 54)) {
            return;
        }
        self.f_bl_912_0((((y_2_9235 * 128) + x_2_9234) * 3), c_6367.get(0), c_6367.get(1), c_6367.get(2), (if a_6368.is_nan() { 1.0 } else { a_6368 }));
    }

    fn f_scuppers_958(&self, s_6788: &R<S8>) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut a_6789: f64 = f64::NAN;
        let mut i_6790: i64 = 0;
        let mut j_6791: i64 = 0;
        let mut q_6792: Arr<f64> = <Arr<f64>>::u();
        let mut x_6793: i64 = 0;
        let mut y_6794: i64 = 0;
        let mut c_6795: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9436: i64 = 0;
        let mut q_3_9438: Arr<f64> = <Arr<f64>>::u();
        let mut x_3_9440: i64 = 0;
        let mut y_3_9442: f64 = f64::NAN;
        let mut j_3_9444: i64 = 0;
        a_6789 = self.f_smooth01_150_2((s_6788.L_.r().d[3].get() * s_6788.L_.r().d[18].get()), 0.5, 0.95);
        c_6795 = self.g_CUR_6013.get(10);
        if (a_6789 < 0.03) {
            return;
        }
        i_6790 = 0;;
        'l1: while (i_6790 < 5) {
            q_6792 = self.f_place_946(&s_6788, (39.0 + (vg(&([-15.0, -8.0, -2.0, 5.0, 13.0]), i_6790) * m::cos(s_6788.hd_.get()))), 38.0);;
            x_6793 = i64f(m::round(q_6792.get(0)));;
            y_6794 = i64f(m::round(q_6792.get(1)));;
            j_6791 = 0;;
            'l2: while (((y_6794 + j_6791) as f64) < l_g_SF_6021.get(x_6793)) {
                if (((((j_6791 * 3) + i64f(m::floor((s_6788.t_.get() * 14.0)))) + (i_6790 * 5)) % 7) > 1) {
                    self.f_dot_913_3((x_6793 - (if (j_6791 < 1) { 0 } else { (if (j_6791 > 4) { 1 } else { 0 }) })), (y_6794 + j_6791), &c_6795, (0.85 * a_6789));
                }
                j_6791 = j_6791 + 1;
            }
            self.f_dot_913_7((x_6793 - 2), (l_g_SF_6021.get(x_6793) - 0.0), &c_6795, (0.8 * a_6789));
            self.f_dot_913_7((x_6793 + 1), l_g_SF_6021.get(x_6793), &c_6795, (0.8 * a_6789));
            i_6790 = i_6790 + 1;
        }
        i_2_9436 = 0;;
        'l3: while (i_2_9436 < 4) {
            q_3_9438 = self.f_place_946(&s_6788, (39.0 + (vg(&([-17.0, -5.0, 6.0, 18.0]), i_2_9436) * m::cos(s_6788.hd_.get()))), 28.0);;
            x_3_9440 = i64f(m::round(q_3_9438.get(0)));;
            y_3_9442 = q_3_9438.get(1);;
            j_3_9444 = 0;;
            'l4: while (j_3_9444 < 16) {
                if ((((j_3_9444 + i64f(m::floor((s_6788.t_.get() * 16.0)))) + (i_2_9436 * 4)) % 6) > 3) {
                    self.f_dot_913_7(x_3_9440, (y_3_9442 + (j_3_9444 as f64)), &c_6795, ((0.5 * a_6789) * (1.0 - ((j_3_9444 as f64) / 20.0))));
                }
                j_3_9444 = j_3_9444 + 1;
            }
            i_2_9436 = i_2_9436 + 1;
        }
    }

    fn f_wash_950(&self, s_6703: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut P_6704: R<S13> = <R<S13>>::u();
        let mut ch_6705: f64 = f64::NAN;
        let mut f_6706: f64 = f64::NAN;
        let mut G_6707: i64 = 0;
        let mut sp_6708: f64 = f64::NAN;
        let mut i_6709: i64 = 0;
        let mut x_6710: i64 = 0;
        let mut y_6711: i64 = 0;
        let mut cr_6712: Arr<f64> = <Arr<f64>>::u();
        let mut n_6713: i64 = 0;
        let mut j_6714: i64 = 0;
        let mut q_6715: f64 = f64::NAN;
        let mut g_6716: f64 = f64::NAN;
        let mut c_6717: [f64; 3] = <[f64; 3]>::u();
        let mut i_2_9391: i64 = 0;
        let mut q_3_9393: f64 = f64::NAN;
        let mut x_3_9395: i64 = 0;
        let mut y_3_9398: i64 = 0;
        P_6704 = s_6703.L_.get();
        ch_6705 = m::cos(s_6703.hd_.get());
        f_6706 = m::abs(ch_6705);
        G_6707 = (if (ch_6705 < 0.0) { (-1) } else { 1 });
        sp_6708 = (P_6704.d[2].get() * (0.25 + (0.75 * f_6706)));
        cr_6712 = self.g_CUR_6013.get(10);
        g_6716 = ((l_g_HW_6017.get(2) * (if (P_6704.d[15].get() < 0.4) { 1.0 } else { 0.4 })) * (1.0 - (0.6 * P_6704.d[1].get())));
        c_6717 = [(cr_6712.get(0) + (((120.0 - cr_6712.get(0)) * g_6716) * 0.75)), (cr_6712.get(1) + (((255.0 - cr_6712.get(1)) * g_6716) * 0.75)), (cr_6712.get(2) + (((232.0 - cr_6712.get(2)) * g_6716) * 0.75))];
        if (sp_6708 < 0.03) {
            return;
        }
        i_6709 = 0;;
        'l1: while (i_6709 < 11) {
            'c1: {
                q_6715 = ((i_6709 as f64) / 10.0);;
                x_6710 = i64f(m::round((s_6703.cx_.get() + ((G_6707 as f64) * ((4.0 + (9.0 * f_6706)) + (i_6709 as f64))))));;
                if (x_6710 > 90) {
                    break 'c1;
                }
                n_6713 = i64f(m::round(((1.0 + (((3.0 - (1.5 * P_6704.d[1].get())) * m::sin((q_6715 * 2.6))) * m::min(1.3, sp_6708))) * (0.6 + (0.6 * self.f_nz_879_0((((x_6710 * 6) as f64) + (s_6703.wf_.get() * 2.5)), 12))))));;
                y_6711 = i64f(m::round(l_g_SF_6021.get(x_6710)));;
                j_6714 = 0;;
                'l2: while (j_6714 < n_6713) {
                    self.f_dot_913_0(x_6710, ((y_6711 - j_6714) + 1), c_6717, m::min(1.0, (sp_6708 * 1.2)));
                    j_6714 = j_6714 + 1;
                }
            }
            i_6709 = i_6709 + 1;
        }
        i_2_9391 = (-12);;
        'l3: while (i_2_9391 < 52) {
            'c3: {
                x_3_9395 = i64f(m::round((s_6703.cx_.get() - (((G_6707 * i_2_9391) as f64) * (0.35 + (0.65 * f_6706))))));;
                if ((x_3_9395 < 4) || (x_3_9395 > 90)) {
                    break 'c3;
                }
                q_3_9393 = (if (i_2_9391 < 20) { 1.0 } else { (1.0 - (((i_2_9391 - 20) as f64) / 32.0)) });;
                if ((self.f_nz_879_0((((x_3_9395 as f64) * 3.2) + (((G_6707 as f64) * s_6703.wf_.get()) * 3.0)), 30) + (self.f_nz_879_0((((x_3_9395 * 7) as f64) + (((G_6707 as f64) * s_6703.wf_.get()) * 5.0)), 44) * 0.4)) < (0.92 - ((q_3_9393 * 0.22) * m::min(1.4, sp_6708)))) {
                    break 'c3;
                }
                y_3_9398 = i64f(m::round(l_g_SF_6021.get(x_3_9395)));;
                self.f_dot_913_0(x_3_9395, y_3_9398, c_6717, ((q_3_9393 * 0.95) * m::min(1.0, (sp_6708 * 2.0))));
                if (q_3_9393 > 0.4) {
                    self.f_dot_913_0(x_3_9395, (y_3_9398 + 1), c_6717, ((q_3_9393 * (0.45 + (0.4 * g_6716))) * m::min(1.0, (sp_6708 * 2.0))));
                }
                if (((g_6716 > 0.3) && (q_3_9393 > 0.25)) && (self.f_nz_879_0((((x_3_9395 * 5) as f64) + (((G_6707 as f64) * s_6703.wf_.get()) * 4.0)), 50) > 0.6)) {
                    self.f_dot_913_0((x_3_9395 - G_6707), (y_3_9398 + 3), c_6717, ((0.6 * g_6716) * q_3_9393));
                }
            }
            i_2_9391 = i_2_9391 + 1;
        }
    }

    fn f_plume_951(&self, s_6718: &R<S8>, dt_6719: f64) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut P_6720: R<S13> = <R<S13>>::u();
        let mut ch_6721: f64 = f64::NAN;
        let mut G_6722: i64 = 0;
        let mut x0_6723: i64 = 0;
        let mut v_6724: f64 = f64::NAN;
        let mut i_6725: i64 = 0;
        let mut j_6726: i64 = 0;
        let mut h_6727: f64 = f64::NAN;
        let mut u_6728: f64 = f64::NAN;
        let mut a_6729: f64 = f64::NAN;
        let mut y0_6730: f64 = f64::NAN;
        let mut cr_6731: Arr<f64> = <Arr<f64>>::u();
        let mut q_6732: f64 = f64::NAN;
        P_6720 = s_6718.L_.get();
        ch_6721 = m::cos(s_6718.hd_.get());
        G_6722 = (if (ch_6721 < 0.0) { (-1) } else { 1 });
        x0_6723 = i64f(m::round((s_6718.cx_.get() + (23.0 * ch_6721))));
        v_6724 = (l_g_SF_6021.get(x0_6723) - s_6718.sy_.get());
        cr_6731 = self.g_CUR_6013.get(10);
        s_6718.sy_.set(l_g_SF_6021.get(x0_6723));;
        {  let t0 = s_6718.spl_.get(); let t1 = (t0 + dt_6719); s_6718.spl_.set(t1);  };
        if (((((((P_6720.d[13].get() > 0.5) && (P_6720.d[2].get() > 0.4)) && (s_6718.was_.get() > 0.0)) && (v_6724 > 0.0)) && (s_6718.spl_.get() > 2.4)) && (l_g_SF_6021.get(x0_6723) < (42.3 - (P_6720.d[5].get() * 0.5)))) && (m::abs(ch_6721) > 0.7)) {
            s_6718.spl_.set(0.0);;
        }
        s_6718.was_.set(((if (v_6724 < 0.0) { 1 } else { 0 }) as f64));;
        if (s_6718.spl_.get() > 1.5) {
            return;
        }
        u_6728 = (s_6718.spl_.get() / 1.5);;
        y0_6730 = (l_g_SF_6021.get(x0_6723) + 1.0);;
        i_6725 = 0;;
        'l1: while (i_6725 < 11) {
            q_6732 = (((i_6725 as f64) - 3.5) / 7.0);;
            h_6727 = (((6.0 + (7.0 * self.f_hsh_622_0(((i_6725 as f64) * 5.3)))) * m::sin((m::min(1.0, (u_6728 * 1.15)) * 3.141592653589793))) * m::min(1.0, (P_6720.d[13].get() + 0.1)));;
            j_6726 = 0;;
            'l2: while ((j_6726 as f64) < h_6727) {
                a_6729 = ((1.0 - self.f_smooth01_150_0(u_6728, 0.55, 1)) * (1.0 - ((j_6726 as f64) / (h_6727 + 3.0))));;
                self.f_dot_913_4(((x0_6723 as f64) + ((G_6722 as f64) * (((((q_6732 * (j_6726 as f64)) * 0.9) - (u_6728 * 5.0)) + ((i_6725 as f64) * 0.3)) - 1.0))), ((y0_6730 - (j_6726 as f64)) + (u_6728 * 2.0)), &cr_6731, a_6729);
                if ((j_6726 as f64) < (h_6727 * 0.45)) {
                    self.f_dot_913_4(((x0_6723 as f64) + ((G_6722 as f64) * ((((q_6732 * (j_6726 as f64)) * 0.9) - (u_6728 * 5.0)) + ((i_6725 as f64) * 0.3)))), ((y0_6730 - (j_6726 as f64)) + (u_6728 * 2.0)), &cr_6731, a_6729);
                }
                j_6726 = j_6726 + 1;
            }
            i_6725 = i_6725 + 1;
        }
    }

    fn f_floes_961(&self, s_6817: &R<S8>) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut a_6818: f64 = f64::NAN;
        let mut i_6819: i64 = 0;
        let mut x_6820: f64 = f64::NAN;
        let mut y_6821: i64 = 0;
        let mut w_6822: i64 = 0;
        let mut j_6823: i64 = 0;
        let mut c_6824: Arr<f64> = <Arr<f64>>::u();
        let mut d_6825: Arr<f64> = <Arr<f64>>::u();
        let mut T_6826: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        a_6818 = s_6817.L_.r().d[14].get();
        c_6824 = self.f_tint_955([255.0, 255.0, 255.0], [1.0, 0.7, 0.8]);
        d_6825 = self.f_tint_955([168.0, 208.0, 240.0], [0.6, 0.3, 0.4]);
        if (a_6818 < 0.03) {
            return;
        }
        T_6826 = Arr::<[f64; 2]>::of(vec![[8.0, 12.0], [24.0, 9.0], [36.0, 5.0], [46.0, 8.0], [70.0, 12.0], [84.0, 6.0]]);;
        i_6819 = 0;;
        'l1: while (i_6819 < 6) {
            'c1: {
                w_6822 = i64f(m::round((T_6826.at(i_6819)[1] * self.f_smooth01_150_2(a_6818, ((i_6819 as f64) * 0.1), (0.5 + ((i_6819 as f64) * 0.1))))));;
                if (w_6822 < 2) {
                    break 'c1;
                }
                x_6820 = (T_6826.at(i_6819)[0] + (i64f(m::round((1.5 * m::sin(((s_6817.t_.get() * 0.2) + ((i_6819 * 2) as f64)))))) as f64));;
                y_6821 = i64f(m::round(l_g_SF_6021.getf((x_6820 + ((i32i(w_6822) >> (1 & 31)) as f64)))));;
                j_6823 = 0;;
                'l2: while (j_6823 < w_6822) {
                    self.f_dot_913_5((x_6820 + (j_6823 as f64)), (y_6821 - 1), &c_6824, (if ((j_6823 != 0) && (j_6823 < (w_6822 - 1))) { 1.0 } else { 0.6 }));
                    self.f_dot_913_5((x_6820 + (j_6823 as f64)), y_6821, &(if ((j_6823 > 1) && (j_6823 < (w_6822 - 1))) { c_6824.clone() } else { d_6825.clone() }), f64::NAN);
                    if ((j_6823 > 1) && (j_6823 < (w_6822 - 2))) {
                        self.f_dot_913_5((x_6820 + (j_6823 as f64)), (y_6821 + 1), &d_6825, 0.9);
                        if ((((i_6819 % 2) == 0) && (j_6823 > 3)) && (j_6823 < (w_6822 - 3))) {
                            self.f_dot_913_5((x_6820 + (j_6823 as f64)), (y_6821 + 2), &d_6825, 0.5);
                        }
                    }
                    j_6823 = j_6823 + 1;
                }
            }
            i_6819 = i_6819 + 1;
        }
    }

    fn f_lamps_967(&self, s_6853: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut ch_6854: f64 = f64::NAN;
        let mut a_6855: f64 = f64::NAN;
        let mut q_6856: Arr<f64> = <Arr<f64>>::u();
        let mut y_6857: i64 = 0;
        let mut v_6858: f64 = f64::NAN;
        let mut x_6859: i64 = 0;
        ch_6854 = m::cos(s_6853.hd_.get());
        a_6855 = (s_6853.lamp_.get() * (((0.35 * l_g_HW_6017.get(0)) + (0.72 * l_g_HW_6017.get(1))) + (0.95 * l_g_HW_6017.get(2))));
        if (a_6855 < 0.01) {
            return;
        }
        q_6856 = self.f_place_946(&s_6853, (39.0 - (20.0 * ch_6854)), (42.0 - 11.5));;
        self.f_glow_924(q_6856.get(0), q_6856.get(1), (12.0 - (5.0 * s_6853.L_.r().d[4].get())), &self.g_WARM_6089, (a_6855 * 0.5));
        v_6858 = q_6856.get(0);;
        y_6857 = i64f(m::round(l_g_SF_6021.get(self.f_clamp_2_3((i32f(v_6858) | i32i(0)), 2, 120))));;
        'l1: while (y_6857 < 53) {
            if (self.f_nz_879_0((((y_6857 * 13) as f64) + (s_6853.t_.get() * 5.0)), 7) > 0.36) {
                x_6859 = (-1);;
                'l2: while (x_6859 < 2) {
                    self.f_dot_913_5(((v_6858 + (x_6859 as f64)) + (m::sin((((y_6857 as f64) * 1.3) + (s_6853.t_.get() * 2.0))) * 1.2)), y_6857, &self.g_WARM_6089, ((a_6855 * 0.5) * (1.0 - (((y_6857 - 42) as f64) / 14.0))));
                    x_6859 = x_6859 + 1;
                }
            }
            y_6857 = y_6857 + 1;
        }
        self.f_glow_924(24.0, 28.0, 7.0, &self.g_WARM_6089, (a_6855 * 0.45));
    }

    fn f_hailFall_959(&self, s_6796: &R<S8>) {
        let mut a_6797: f64 = f64::NAN;
        let mut i_6798: i64 = 0;
        let mut n_6799: i64 = 0;
        let mut x_6800: f64 = f64::NAN;
        let mut y_6801: f64 = f64::NAN;
        let mut u_6802: f64 = f64::NAN;
        let mut g_6803: f64 = f64::NAN;
        let mut w_6804: [f64; 3] = <[f64; 3]>::u();
        let mut v_6805: f64 = f64::NAN;
        a_6797 = s_6796.L_.r().d[19].get();
        n_6799 = i64f(m::round((30.0 * a_6797)));
        w_6804 = [255.0, 255.0, 255.0];
        s_6796.hb_.set(a_6797);;
        if (a_6797 < 0.02) {
            return;
        }
        i_6798 = 0;;
        'l1: while (i_6798 < n_6799) {
            u_6802 = (((s_6796.t_.get() * (0.62 + (0.2 * self.f_hsh_622_0(((i_6798 as f64) * 2.2))))) + self.f_hsh_622_0(((i_6798 as f64) * 3.9))) % 1.35);;
            x_6800 = (5.0 + (self.f_hsh_622_0((((i_6798 as f64) * 5.7) + 2.0)) * 86.0));;
            g_6803 = (self.f_deckTop_956(&s_6796, x_6800) - 1.0);;
            if (u_6802 < 0.8) {
                y_6801 = (1.0 + ((u_6802 / 0.8) * (g_6803 - 1.0)));;
                self.f_dot_913_2(x_6800, y_6801, w_6804, f64::NAN);
                if ((i_6798 % 3) == 0) {
                    self.f_dot_913_2((x_6800 + 1.0), y_6801, w_6804, f64::NAN);
                    self.f_dot_913_2(x_6800, (y_6801 - 1.0), w_6804, f64::NAN);
                    self.f_dot_913_2((x_6800 + 1.0), (y_6801 - 1.0), w_6804, f64::NAN);
                }
            } else {
                v_6805 = ((u_6802 - 0.8) / 0.55);;
                if (m::abs((x_6800 - s_6796.cx_.get())) < 20.0) {
                    self.f_dot_913_2((x_6800 + (((if ((i32i(i_6798) & i32i(1)) != 0) { 5 } else { (-5) }) as f64) * v_6805)), (g_6803 - (5.0 * m::sin((v_6805 * 3.141592653589793)))), w_6804, f64::NAN);
                } else {
                    if (v_6805 < 0.5) {
                        self.f_dot_913_4((x_6800 - (v_6805 * 5.0)), (g_6803 - (m::sin((v_6805 * 6.0)) * 2.0)), &self.g_CUR_6013.get(10), 0.9);
                        self.f_dot_913_4((x_6800 + (v_6805 * 5.0)), (g_6803 - (m::sin((v_6805 * 6.0)) * 2.0)), &self.g_CUR_6013.get(10), 0.9);
                    }
                }
            }
            i_6798 = i_6798 + 1;
        }
    }

    fn f_flakes_960(&self, s_6806: &R<S8>) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let mut a_6807: f64 = f64::NAN;
        let mut b_6808: f64 = f64::NAN;
        let mut i_6809: i64 = 0;
        let mut n_6810: i64 = 0;
        let mut x_6811: f64 = f64::NAN;
        let mut y_6812: f64 = f64::NAN;
        let mut sl_6813: bool = false;
        let mut h_6814: i64 = 0;
        let mut c_6815: [f64; 3] = <[f64; 3]>::u();
        let mut sp_6816: i64 = 0;
        a_6807 = s_6806.L_.r().d[20].get();
        b_6808 = s_6806.L_.r().d[21].get();
        n_6810 = i64f(m::round(((58.0 * a_6807) + (44.0 * b_6808))));
        sl_6813 = (b_6808 > a_6807);
        h_6814 = 50;
        c_6815 = (if sl_6813 { [222.0, 234.0, 242.0] } else { [255.0, 255.0, 255.0] });
        i_6809 = 0;;
        'l1: while (i_6809 < n_6810) {
            'c1: {
                sp_6816 = (if sl_6813 { 3 } else { 1 });;
                y_6812 = (((self.f_hsh_622_0(((i_6809 as f64) * 3.7)) * (h_6814 as f64)) + ((s_6806.fp_.get() * (0.75 + (0.5 * self.f_hsh_622_0(((i_6809 as f64) * 9.1))))) * (sp_6816 as f64))) % (h_6814 as f64));;
                x_6811 = (4.0 + (((((self.f_hsh_622_0((((i_6809 as f64) * 5.3) + 1.0)) * 100.0) + (((s_6806.fp_.get() * 0.5) * s_6806.L_.r().d[0].get()) * (sp_6816 as f64))) + (if sl_6813 { 0.0 } else { (m::sin(((s_6806.t_.get() * 0.8) + (i_6809 as f64))) * 2.2) })) + 200.0) % 102.0));;
                if (y_6812 > (l_g_SF_6021.get((i32f(x_6811) | i32i(0))) - 1.0)) {
                    break 'c1;
                }
                self.f_dot_913_2(x_6811, y_6812, c_6815, 0.95);
                if ((i_6809 % 5) < 2) {
                    self.f_dot_913_2((x_6811 + 1.0), y_6812, c_6815, 0.95);
                    if !sl_6813 {
                        self.f_dot_913_2(x_6811, (y_6812 + 1.0), c_6815, 0.95);
                        self.f_dot_913_2((x_6811 + 1.0), (y_6812 + 1.0), c_6815, 0.95);
                    }
                }
                if sl_6813 {
                    self.f_dot_913_2((x_6811 - 0.6), (y_6812 - 1.0), c_6815, 0.6);
                }
            }
            i_6809 = i_6809 + 1;
        }
    }

    fn f_slap_952(&self, s_6733: &R<S8>, dt_6734: f64) {
        let l_g_SF_6021 = self.g_SF_6021.sl();
        let l_g_SLAP_5966 = self.g_SLAP_5966.sl();
        let mut P_6735: R<S13> = <R<S13>>::u();
        let mut u_6736: f64 = f64::NAN;
        let mut i_6737: i64 = 0;
        let mut x_6738: f64 = f64::NAN;
        let mut y_6739: f64 = f64::NAN;
        let mut d_6740: f64 = f64::NAN;
        let mut h_6741: f64 = f64::NAN;
        let mut yt_6742: f64 = f64::NAN;
        let mut top_6743: f64 = f64::NAN;
        let mut c_6744: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6745: Arr<f64> = <Arr<f64>>::u();
        let mut a_6746: f64 = f64::NAN;
        let mut k_6747: f64 = f64::NAN;
        let mut k_2_9404: f64 = f64::NAN;
        P_6735 = s_6733.L_.get();
        c_6744 = self.g_CUR_6013.get(10);
        c2_6745 = self.g_CUR_6013.get(4);
        {  let t0 = s_6733.sl_.get(); let t1 = (t0 + dt_6734); s_6733.sl_.set(t1);  };
        {  let t2 = s_6733.sg_.get(); let t3 = (t2 + dt_6734); s_6733.sg_.set(t3);  };
        if (((P_6735.d[5].get() > 1.15) && (s_6733.sg_.get() > 11.0)) && (l_g_SF_6021.get(86) < ((42.0 - P_6735.d[6].get()) - (P_6735.d[5].get() * 0.72)))) {
            s_6733.sl_.set(0.0);;
            s_6733.sg_.set(0.0);;
            s_6733.sh_.set(m::min(30.0, (9.0 + (P_6735.d[5].get() * 5.0))));;
        }
        if (s_6733.sl_.get() > 6.0) {
            return;
        }
        u_6736 = s_6733.sl_.get();;
        k_6747 = m::min(1.0, (u_6736 / 0.55));;
        k_2_9404 = (k_6747 * (2.0 - k_6747));;
        top_6743 = ((42.0 - P_6735.d[6].get()) - (s_6733.sh_.get() * k_2_9404));;
        i_6737 = 0;;
        'l1: while (i_6737 < self.g_SLAP_5966.len()) {
            'c1: {
                x_6738 = l_g_SLAP_5966.get(i_6737);;
                y_6739 = l_g_SLAP_5966.get((i_6737 + 1));;
                d_6740 = l_g_SLAP_5966.get((i_6737 + 2));;
                h_6741 = l_g_SLAP_5966.get((i_6737 + 3));;
                if (y_6739 > l_g_SF_6021.getf(x_6738)) {
                    break 'c1;
                }
                yt_6742 = ((top_6743 + (((1.0 - h_6741) * 5.0) * k_2_9404)) + (m::max(0.0, ((u_6736 - 0.5) - (h_6741 * 0.7))) * (5.0 + (9.0 * self.f_hsh_622_0((h_6741 * 91.0))))));;
                if (y_6739 < yt_6742) {
                    break 'c1;
                }
                a_6746 = (if ((y_6739 - yt_6742) < 1.6) { 0.95 } else { ((0.42 + (0.25 * ((if (h_6741 > 0.5) { 1 } else { 0 }) as f64))) - (0.05 * u_6736)) });;
                if (((d_6740 > 5.5) && (h_6741 < 0.6)) && (u_6736 > 0.8)) {
                    break 'c1;
                }
                if (a_6746 > 0.0) {
                    self.f_bl_912_1((((y_6739 * 128.0) + x_6738) * 3.0), (if ((y_6739 - yt_6742) < 1.6) { c_6744.get(0) } else { ((c_6744.get(0) + c2_6745.get(0)) / 2.0) }), (if ((y_6739 - yt_6742) < 1.6) { c_6744.get(1) } else { ((c_6744.get(1) + c2_6745.get(1)) / 2.0) }), (if ((y_6739 - yt_6742) < 1.6) { c_6744.get(2) } else { ((c_6744.get(2) + c2_6745.get(2)) / 2.0) }), a_6746);
                }
            }
            i_6737 = (i_6737 + 4);;
        }
    }

    fn f_beads_966(&self, s_6845: &R<S8>) {
        let mut a_6846: f64 = f64::NAN;
        let mut i_6847: i64 = 0;
        let mut u_6848: f64 = f64::NAN;
        let mut x_6849: f64 = f64::NAN;
        let mut y_6850: f64 = f64::NAN;
        let mut j_6851: i64 = 0;
        let mut c_6852: Arr<f64> = <Arr<f64>>::u();
        a_6846 = (s_6845.L_.r().d[18].get() * (1.0 - s_6845.L_.r().d[15].get()));
        c_6852 = self.g_CUR_6013.get(10);
        if (a_6846 < 0.05) {
            return;
        }
        i_6847 = 0;;
        'l1: while (i_6847 < 7) {
            u_6848 = (((s_6845.t_.get() * (0.03 + (0.03 * self.f_hsh_622_0(((i_6847 as f64) * 2.3))))) + self.f_hsh_622_0(((i_6847 as f64) * 7.7))) % 1.0);;
            x_6849 = (8.0 + (self.f_hsh_622_0(((i_6847 as f64) * 4.1)) * 78.0));;
            y_6850 = (5.0 + (u_6848 * 40.0));;
            j_6851 = 1;;
            'l2: while (j_6851 < 7) {
                self.f_dot_913_4(x_6849, (y_6850 - (j_6851 as f64)), &c_6852, (0.2 * a_6846));
                j_6851 = j_6851 + 1;
            }
            self.f_dot_913_2(x_6849, y_6850, self.g_WHITE_6022, (0.6 * a_6846));
            i_6847 = i_6847 + 1;
        }
    }

    fn f_mistOn_964(&self, a_6836: f64, s_6837: &R<S8>) {
        let mut i_6838: i64 = 0;
        let mut v_6839: f64 = f64::NAN;
        let mut c_6840: Arr<f64> = <Arr<f64>>::u();
        let mut p_6841: f64 = f64::NAN;
        c_6840 = self.g_CUR_6013.get(2);
        if (a_6836 < 0.02) {
            return;
        }
        i_6838 = 0;;
        'l1: while (i_6838 < self.g_MISTP_5965.r().len()) {
            v_6839 = ((((self.g_MISTP_5965.r().get((i_6838 + 1)) - 1.0) + (a_6836 * 0.75)) + ((self.g_MISTP_5965.r().get((i_6838 + 2)) - 0.5) * 0.5)) * 1.3);;
            if (v_6839 > 0.0) {
                p_6841 = self.g_MISTP_5965.r().get(i_6838);;
                self.f_bl_912_1(p_6841, (c_6840.get(0) + ((255.0 - c_6840.get(0)) * 0.35)), (c_6840.get(1) + ((255.0 - c_6840.get(1)) * 0.35)), (c_6840.get(2) + ((255.0 - c_6840.get(2)) * 0.35)), m::min(0.62, v_6839));
            }
            i_6838 = (i_6838 + 3);;
        }
    }

    fn f_ferns_965(&self, a_6842: f64) {
        let l_g_FERN_5964 = self.g_FERN_5964.sl();
        let mut c_6843: Arr<f64> = <Arr<f64>>::u();
        let mut i_6844: i64 = 0;
        c_6843 = self.f_tint_955([244.0, 251.0, 255.0], [1.0, 0.7, 0.8]);
        if (a_6842 < 0.02) {
            return;
        }
        i_6844 = 0;;
        'l1: while (i_6844 < self.g_FERN_5964.len()) {
            if (l_g_FERN_5964.get((i_6844 + 2)) < (a_6842 * 1.05)) {
                self.f_dot_913_4(l_g_FERN_5964.get(i_6844), l_g_FERN_5964.get((i_6844 + 1)), &c_6843, ((l_g_FERN_5964.get((i_6844 + 3)) * 0.8) * m::min(1.0, (((a_6842 * 1.05) - l_g_FERN_5964.get((i_6844 + 2))) * 12.0))));
            }
            i_6844 = (i_6844 + 4);;
        }
    }

    fn f_rim_963(&self) {
        let l_g_RIM_5961 = self.g_RIM_5961.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6833: i64 = 0;
        let mut d_6834: i64 = 0;
        let mut q_6835: i64 = 0;
        i_6833 = 0;
        'l1: while (i_6833 < self.g_RIM_5961.len()) {
            d_6834 = l_g_RIM_5961.geti(i_6833);
            q_6835 = l_g_RIM_5961.geti((i_6833 + 1));
            l_g_fb_5.seti(d_6834, l_g_fb_5.geti(q_6835));;
            l_g_fb_5.seti((d_6834 + 1), l_g_fb_5.geti((q_6835 + 1)));;
            l_g_fb_5.seti((d_6834 + 2), l_g_fb_5.geti((q_6835 + 2)));;
            i_6833 = (i_6833 + 2);;
        }
    }

    fn f_shine_980(&self, s_6982: &R<S8>, lip_6983: i64) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_GRN_5963 = self.g_GRN_5963.sl();
        let l_g_GLS_5962 = self.g_GLS_5962.sl();
        let mut i_6984: i64 = 0;
        let mut p_6985: f64 = f64::NAN;
        let mut g_6986: f64 = f64::NAN;
        let mut a0_6987: f64 = f64::NAN;
        let mut a1_6988: f64 = f64::NAN;
        let mut a2_6989: f64 = f64::NAN;
        let mut r_6990: f64 = f64::NAN;
        let mut gg_6991: f64 = f64::NAN;
        let mut b_6992: f64 = f64::NAN;
        let mut dr_6993: f64 = f64::NAN;
        let mut dg_6994: f64 = f64::NAN;
        let mut db_6995: f64 = f64::NAN;
        let mut x_6996: f64 = f64::NAN;
        let mut e_6997: f64 = f64::NAN;
        let mut sx_6998: f64 = f64::NAN;
        let mut k_6999: f64 = f64::NAN;
        let mut hr_7000: f64 = f64::NAN;
        let mut hg_7001: f64 = f64::NAN;
        let mut hb_7002: f64 = f64::NAN;
        let mut i_2_9553: i64 = 0;
        let mut p_3_9555: f64 = f64::NAN;
        let mut g_2_9556: f64 = f64::NAN;
        a0_6987 = l_g_HW_6017.get(0);
        a1_6988 = l_g_HW_6017.get(1);
        a2_6989 = l_g_HW_6017.get(2);
        r_6990 = (((172.0 * a0_6987) + (206.0 * a1_6988)) + (112.0 * a2_6989));
        gg_6991 = (((238.0 * a0_6987) + (224.0 * a1_6988)) + (196.0 * a2_6989));
        b_6992 = (((212.0 * a0_6987) + (144.0 * a1_6988)) + (214.0 * a2_6989));
        dr_6993 = (((40.0 * a0_6987) + (52.0 * a1_6988)) + (16.0 * a2_6989));
        dg_6994 = (((128.0 * a0_6987) + (92.0 * a1_6988)) + (60.0 * a2_6989));
        db_6995 = (((120.0 * a0_6987) + (84.0 * a1_6988)) + (92.0 * a2_6989));
        sx_6998 = (46.0 + (40.0 * m::sin((s_6982.t_.get() * 0.33))));
        k_6999 = (1.0 + (0.35 * s_6982.fa_.get()));
        hr_7000 = (((255.0 * a0_6987) + (255.0 * a1_6988)) + (190.0 * a2_6989));
        hg_7001 = (((255.0 * a0_6987) + (228.0 * a1_6988)) + (216.0 * a2_6989));
        hb_7002 = (((255.0 * a0_6987) + (190.0 * a1_6988)) + (255.0 * a2_6989));
        i_6984 = 0;;
        'l1: while (i_6984 < self.g_GRN_5963.len()) {
            'c1: {
                p_6985 = l_g_GRN_5963.get(i_6984);;
                g_6986 = l_g_GRN_5963.get((i_6984 + 1));;
                if ((lip_6983 != 0) && ((((p_6985 % 384.0) < 315.0) || ((p_6985 % 384.0) > 324.0)) || (g_6986 < 0.5))) {
                    break 'c1;
                }
                g_2_9556 = l_g_GRN_5963.get((i_6984 + 1));;
                if (g_2_9556 < 0.0) {
                    self.f_bl_912_1(p_6985, dr_6993, dg_6994, db_6995, (-g_2_9556));
                } else {
                    self.f_bl_912_1(p_6985, r_6990, gg_6991, b_6992, (g_2_9556 * 0.92));
                }
            }
            i_6984 = (i_6984 + 2);;
        }
        if (lip_6983 != 0) {
            return;
        }
        i_2_9553 = 0;;
        'l2: while (i_2_9553 < self.g_GLS_5962.len()) {
            p_3_9555 = l_g_GLS_5962.get(i_2_9553);;
            x_6996 = l_g_GLS_5962.get((i_2_9553 + 2));;
            e_6997 = ((x_6996 - sx_6998) / 9.0);;
            self.f_bl_912_1(p_3_9555, hr_7000, hg_7001, hb_7002, m::min(0.9, (((l_g_GLS_5962.get((i_2_9553 + 1)) * (if ((x_6996 < 62.0) && (p_3_9555 < ((18 * 384) as f64))) { 0.7 } else { 1.0 })) * (0.75 + (0.9 * m::exp(((-e_6997) * e_6997))))) * k_6999)));
            i_2_9553 = (i_2_9553 + 3);;
        }
    }

    fn f_roomMix_969(&self) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_RL_5970 = self.g_RL_5970.sl();
        let l_g_RMUL_6095 = self.g_RMUL_6095.sl();
        let l_g_RB_6092 = self.g_RB_6092.sl();
        let mut i_6870: i64 = 0;
        let mut p_6871: f64 = f64::NAN;
        let mut h_6872: i64 = 0;
        let mut A_6873: Ta<u8> = <Ta<u8>>::u();
        let mut B_6874: Ta<u8> = <Ta<u8>>::u();
        let mut D_6875: Ta<u8> = <Ta<u8>>::u();
        let mut a_6876: f64 = f64::NAN;
        let mut b_6877: f64 = f64::NAN;
        let mut d_6878: f64 = f64::NAN;
        let mut v_6879: f64 = f64::NAN;
        A_6873 = self.g_ROOM_5969.get(0);
        B_6874 = self.g_ROOM_5969.get(1);
        D_6875 = self.g_ROOM_5969.get(2);
        a_6876 = l_g_HW_6017.get(0);
        b_6877 = l_g_HW_6017.get(1);
        d_6878 = l_g_HW_6017.get(2);
        i_6870 = 0;;
        'l1: while (i_6870 < self.g_RL_5970.len()) {
            p_6871 = l_g_RL_5970.get(i_6870);;
            h_6872 = 0;;
            'l2: while (h_6872 < 3) {
                v_6879 = (((((A_6873.getif((p_6871 + (h_6872 as f64))) as f64) * a_6876) + ((B_6874.getif((p_6871 + (h_6872 as f64))) as f64) * b_6877)) + ((D_6875.getif((p_6871 + (h_6872 as f64))) as f64) * d_6878)) * l_g_RMUL_6095.get(h_6872));;
                l_g_RB_6092.setf((p_6871 + (h_6872 as f64)), (if (v_6879 > 255.0) { 255.0 } else { v_6879 }));;
                h_6872 = h_6872 + 1;
            }
            i_6870 = (i_6870 + 2);;
        }
    }

    fn f_roomLight_968(&self, s_6860: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_RMUL_6095 = self.g_RMUL_6095.sl();
        let mut h_6861: i64 = 0;
        let mut j_6862: i64 = 0;
        let mut a_6863: f64 = f64::NAN;
        let mut v_6864: f64 = f64::NAN;
        let mut b_6865: f64 = f64::NAN;
        let mut q_6866: f64 = f64::NAN;
        let mut r_6867: f64 = f64::NAN;
        let mut R_6868: [f64; 3] = <[f64; 3]>::u();
        let mut m_6869: f64 = f64::NAN;
        let mut q_2_9468: f64 = f64::NAN;
        let mut q_3_9469: f64 = f64::NAN;
        let mut j_2_9470: i64 = 0;
        q_6866 = 0.0;
        R_6868 = [1.0, 1.0, 1.0];
        j_6862 = 0;;
        'l1: while (j_6862 < 3) {
            v_6864 = 1e-7;;
            b_6865 = 1e-7;;
            h_6861 = 0;;
            'l2: while (h_6861 < 3) {
                a_6863 = ((0.45 * self.g_AMB_6015.at(h_6861).get(j_6862)) + (0.55 * self.g_LIT_6016.at(h_6861).get(j_6862)));;
                v_6864 = (v_6864 + (a_6863 * l_g_HW_6017.get(h_6861)));;
                b_6865 = (b_6865 + (((0.45 * vg(&self.g_TB_5949.at(6).at(0).at(h_6861), j_6862)) + (0.55 * vg(&self.g_TB_5949.at(7).at(0).at(h_6861), j_6862))) * l_g_HW_6017.get(h_6861)));;
                h_6861 = h_6861 + 1;
            }
            R_6868[j_6862 as usize] = (v_6864 / b_6865);;
            j_6862 = j_6862 + 1;
        }
        m_6869 = (((R_6868[0] + R_6868[1]) + R_6868[2]) / 3.0);;
        j_2_9470 = 0;;
        'l3: while (j_2_9470 < 3) {
            r_6867 = ((m_6869 + ((vg(&R_6868, j_2_9470) - m_6869) * 0.55)) * (1.0 + (m::min(0.0, (m_6869 - 0.92)) * vg(&([0.42, 0.12, (-0.35)]), j_2_9470))));;
            l_g_RMUL_6095.set(j_2_9470, ((i64f(m::round(((if (r_6867 > 1.0) { (1.0 + ((r_6867 - 1.0) * 0.5)) } else { (1.0 - ((1.0 - r_6867) * 0.95)) }) * 64.0))) as f64) / 64.0));;
            q_6866 = ((q_6866 * 131.0) + (l_g_RMUL_6095.get(j_2_9470) * 64.0));;
            j_2_9470 = j_2_9470 + 1;
        }
        q_2_9468 = ((q_6866 * 211.0) + (i64f(m::round((l_g_HW_6017.get(0) * 100.0))) as f64));;
        q_3_9469 = ((q_2_9468 * 211.0) + (i64f(m::round((l_g_HW_6017.get(1) * 100.0))) as f64));;
        if (self.g_RBK_6091.get() == q_3_9469) {
            return;
        }
        self.g_RBK_6091.set(q_3_9469);;
        self.f_roomMix_969();
    }

    fn f_roomPaint_970(&self, s_6880: &R<S8>) {
        let l_g_RL_5970 = self.g_RL_5970.sl();
        let l_g_RB_6092 = self.g_RB_6092.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6881: i64 = 0;
        let mut p_6882: f64 = f64::NAN;
        let mut a_6883: f64 = f64::NAN;
        self.f_roomLight_968(&s_6880);
        i_6881 = 0;;
        'l1: while (i_6881 < self.g_RL_5970.len()) {
            p_6882 = l_g_RL_5970.get(i_6881);;
            a_6883 = l_g_RL_5970.get((i_6881 + 1));;
            if (a_6883 >= 1.0) {
                l_g_fb_5.setf(p_6882, l_g_RB_6092.getf(p_6882));;
                l_g_fb_5.setf((p_6882 + 1.0), l_g_RB_6092.getf((p_6882 + 1.0)));;
                l_g_fb_5.setf((p_6882 + 2.0), l_g_RB_6092.getf((p_6882 + 2.0)));;
            } else {
                self.f_bl_912_1(p_6882, l_g_RB_6092.getf(p_6882), l_g_RB_6092.getf((p_6882 + 1.0)), l_g_RB_6092.getf((p_6882 + 2.0)), a_6883);
            }
            i_6881 = (i_6881 + 2);;
        }
    }

    fn f_ad_972(&self, p_6907: i64, r_6908: f64, g_6909: f64, b_6910: f64, a_6911: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6911 = a_6911;
        a_6911 = (a_6911 / 255.0);;
        { let t0 = p_6907; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((((255 - l_g_fb_5.geti(p_6907)) as f64) * r_6908) * a_6911)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (p_6907 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((((255 - l_g_fb_5.geti((p_6907 + 1))) as f64) * g_6909) * a_6911)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (p_6907 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((((255 - l_g_fb_5.geti((p_6907 + 2))) as f64) * b_6910) * a_6911)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_caustic_971(&self, s_6884: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_CW_6100 = self.g_CW_6100.sl();
        let l_g_CV_6101 = self.g_CV_6101.sl();
        let l_g_DESK_5971 = self.g_DESK_5971.sl();
        let mut i_6885: i64 = 0;
        let mut p_6886: i64 = 0;
        let mut x_6887: i64 = 0;
        let mut y_6888: i64 = 0;
        let mut v_6889: f64 = f64::NAN;
        let mut e_6890: f64 = f64::NAN;
        let mut a_6891: f64 = f64::NAN;
        let mut n_6893: f64 = f64::NAN;
        let mut P_6894: R<S13> = <R<S13>>::u();
        let mut op_6895: f64 = f64::NAN;
        let mut X_6896: f64 = f64::NAN;
        let mut w_6897: f64 = f64::NAN;
        let mut g0_6898: f64 = f64::NAN;
        let mut g1_6899: f64 = f64::NAN;
        let mut g2_6900: f64 = f64::NAN;
        let mut r0_6901: f64 = f64::NAN;
        let mut r1_6902: f64 = f64::NAN;
        let mut r2_6903: f64 = f64::NAN;
        let mut am_6904: f64 = f64::NAN;
        let mut t_6905: f64 = f64::NAN;
        let mut h_6906: f64 = f64::NAN;
        let mut x_2_9481: i64 = 0;
        let mut e_2_9484: f64 = f64::NAN;
        let mut e_4_9486: f64 = f64::NAN;
        P_6894 = s_6884.L_.get();
        op_6895 = self.f_clamp_2_2((((((1.05 - (P_6894.d[9].get() * 0.75)) - (P_6894.d[8].get() * 0.6)) - (P_6894.d[1].get() * 0.55)) - (P_6894.d[10].get() * 0.4)) - (P_6894.d[4].get() * 0.45)), 0.12, 1);
        X_6896 = (((50.0 * l_g_HW_6017.get(0)) + (47.0 * l_g_HW_6017.get(1))) + (44.0 * l_g_HW_6017.get(2)));
        w_6897 = (48.0 + (5.0 * l_g_HW_6017.get(1)));
        g0_6898 = (((235.0 * l_g_HW_6017.get(0)) + (255.0 * l_g_HW_6017.get(1))) + (120.0 * l_g_HW_6017.get(2)));
        g1_6899 = (((255.0 * l_g_HW_6017.get(0)) + (200.0 * l_g_HW_6017.get(1))) + (190.0 * l_g_HW_6017.get(2)));
        g2_6900 = (((225.0 * l_g_HW_6017.get(0)) + (70.0 * l_g_HW_6017.get(1))) + (230.0 * l_g_HW_6017.get(2)));
        r0_6901 = (((90.0 * l_g_HW_6017.get(0)) + (70.0 * l_g_HW_6017.get(1))) + (40.0 * l_g_HW_6017.get(2)));
        r1_6902 = (((230.0 * l_g_HW_6017.get(0)) + (230.0 * l_g_HW_6017.get(1))) + (190.0 * l_g_HW_6017.get(2)));
        r2_6903 = (((190.0 * l_g_HW_6017.get(0)) + (120.0 * l_g_HW_6017.get(1))) + (190.0 * l_g_HW_6017.get(2)));
        am_6904 = (op_6895 * (((0.42 * l_g_HW_6017.get(0)) + (0.95 * l_g_HW_6017.get(1))) + (0.36 * l_g_HW_6017.get(2))));
        t_6905 = s_6884.t_.get();
        h_6906 = (0.7 + (0.5 * m::min(2.4, P_6894.d[5].get())));
        am_6904 = (am_6904 * (1.0 - ((0.55 * P_6894.d[11].get()) * (0.5 + (0.5 * m::sin((t_6905 * 0.42)))))));;
        x_6887 = 0;;
        'l1: while (x_6887 < 128) {
            l_g_CW_6100.set(x_6887, (h_6906 * (m::sin((((x_6887 as f64) * 0.15) - (t_6905 * 0.9))) + (0.6 * m::sin((((x_6887 as f64) * 0.34) + (t_6905 * 1.25)))))));;
            l_g_CV_6101.set(x_6887, (h_6906 * (m::sin(((((x_6887 as f64) * 0.12) + (t_6905 * 0.7)) + 2.0)) + (0.7 * m::sin((((x_6887 as f64) * 0.29) - (t_6905 * 1.1)))))));;
            x_6887 = x_6887 + 1;
        }
        i_6885 = 0;;
        'l2: while (i_6885 < self.g_DESK_5971.len()) {
            'c2: {
                p_6886 = l_g_DESK_5971.geti(i_6885);;
                y_6888 = (i32f(((p_6886 as f64) / 128.0)) | i32i(0));;
                if (y_6888 < 52) {
                    break 'c2;
                }
                x_2_9481 = (p_6886 - (y_6888 * 128));;
                e_6890 = ((((x_2_9481 as f64) - X_6896) - (((y_6888 - 57) as f64) * 0.5)) / w_6897);;
                n_6893 = (((y_6888 - 57) as f64) / 7.6);;
                n_6893 = (n_6893 * n_6893);;
                e_2_9484 = ((e_6890 * e_6890) + (n_6893 * n_6893));;
                if (e_2_9484 >= 1.0) {
                    break 'c2;
                }
                e_4_9486 = m::sqrt(e_2_9484);;
                p_6886 = (p_6886 * 3);;
                if (e_4_9486 > 0.84) {
                    a_6891 = (am_6904 * (if ((e_4_9486 > 0.9) && (e_4_9486 < 0.97)) { 0.8 } else { 0.45 }));;
                    self.f_ad_972(p_6886, r0_6901, r1_6902, r2_6903, a_6891);
                    break 'c2;
                }
                v_6889 = m::min(m::abs((((y_6888 - 56) as f64) - l_g_CW_6100.get(x_2_9481))), m::abs((((y_6888 as f64) - 60.5) - l_g_CV_6101.get(x_2_9481))));;
                self.f_ad_972(p_6886, g0_6898, g1_6899, g2_6900, (am_6904 * (if (v_6889 < 0.6) { 0.85 } else { (if (v_6889 < 1.4) { 0.42 } else { (0.14 + (0.1 * l_g_HW_6017.get(1))) }) })));
            }
            i_6885 = i_6885 + 1;
        }
    }

    fn f_bl_912_4(&self, i_6360: i64, r_6361: f64, g_6362: f64, b_6363: f64, a_6364: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6360; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6361 - (l_g_fb_5.geti(i_6360) as f64)) * (a_6364 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6360 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6362 - (l_g_fb_5.geti((i_6360 + 1)) as f64)) * (a_6364 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6360 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6363 - (l_g_fb_5.geti((i_6360 + 2)) as f64)) * (a_6364 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_span_616_1(&self, x0_4150: f64, x1_4151: f64, y_4152: i64, c_4153: &Arr<f64>, a_4154: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_4150 = x0_4150;
        let mut x1_4151 = x1_4151;
        let mut i_4155: f64 = f64::NAN;
        let mut e_4156: f64 = f64::NAN;
        let mut r_4157: f64 = f64::NAN;
        let mut g_4158: f64 = f64::NAN;
        let mut b_4159: f64 = f64::NAN;
        if (((y_4152 as f64) < self.g_clip_6.y0_.get()) || ((y_4152 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        if (x0_4150 < self.g_clip_6.x0_.get()) {
            x0_4150 = self.g_clip_6.x0_.get();;
        }
        if (x1_4151 > self.g_clip_6.x1_.get()) {
            x1_4151 = self.g_clip_6.x1_.get();;
        }
        i_4155 = ((((y_4152 * 128) as f64) + x0_4150) * 3.0);
        e_4156 = ((((y_4152 * 128) as f64) + x1_4151) * 3.0);
        r_4157 = c_4153.get(0);
        g_4158 = c_4153.get(1);
        b_4159 = c_4153.get(2);
        if (a_4154 >= 1.0) {
            'l1: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, r_4157);;
                l_g_fb_5.setf((i_4155 + 1.0), g_4158);;
                l_g_fb_5.setf((i_4155 + 2.0), b_4159);;
                i_4155 = (i_4155 + 3.0);;
            }
        } else {
            'l2: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, (((l_g_fb_5.getif(i_4155) as f64) + ((r_4157 - (l_g_fb_5.getif(i_4155) as f64)) * a_4154)) + 0.5));;
                l_g_fb_5.setf((i_4155 + 1.0), (((l_g_fb_5.getif((i_4155 + 1.0)) as f64) + ((g_4158 - (l_g_fb_5.getif((i_4155 + 1.0)) as f64)) * a_4154)) + 0.5));;
                l_g_fb_5.setf((i_4155 + 2.0), (((l_g_fb_5.getif((i_4155 + 2.0)) as f64) + ((b_4159 - (l_g_fb_5.getif((i_4155 + 2.0)) as f64)) * a_4154)) + 0.5));;
                i_4155 = (i_4155 + 3.0);;
            }
        }
    }

    fn f_rect_618_0(&self, x_4164: i64, y_4165: i64, w_4166: i64, h_4167: i64, c_4168: &Arr<f64>, a_4169: f64) {
        let mut c_4168 = c_4168.clone();
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_8397: i64 = 0;
        let mut y_2_8398: i64 = 0;
        let mut w_2_8399: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_8397 = ((i32i((x_4164 + 512)) | i32i(0)) - 512);;
        y_2_8398 = ((i32i((y_4165 + 512)) | i32i(0)) - 512);;
        w_2_8399 = w_4166;;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_1((x_2_8397 as f64), ((x_2_8397 + w_2_8399) as f64), (y_2_8398 + j_4170), &c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_harbourBoat_978(&self, s_6968: &R<S8>, x_6969: i64, f_6970: i64) {
        let mut c_6971: Arr<f64> = <Arr<f64>>::u();
        let mut y_6972: i64 = 0;
        c_6971 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        y_6972 = (13 + (if ((m::sin((s_6968.t_.get() * 1.2)) * s_6968.L_.r().d[5].get()) > 0.9) { (-1) } else { 0 }));
        self.f_lit_911(self.f_C_1([56.0, 120.0, 184.0]), [0.8, 0.6, 0.6], &c_6971, 0);
        self.f_rect_618_0((x_6969 - 3), (y_6972 + 1), 7, 1, &c_6971, f64::NAN);
        self.f_rect_618_0((x_6969 - 2), (y_6972 + 2), 5, 1, &c_6971, f64::NAN);
        self.f_lit_911(self.f_C_1([255.0, 255.0, 255.0]), [0.9, 0.6, 0.6], &c_6971, 0);
        self.f_rect_618_0((x_6969 - (if (f_6970 > 0) { 2 } else { 0 })), (y_6972 - 1), 3, 2, &c_6971, f64::NAN);
        self.f_px_617_0((x_6969 + (if (f_6970 > 0) { 0 } else { 0 })), (y_6972 - 1), (if (s_6968.lamp_.get() > 0.5) { [255.0, 214.0, 120.0] } else { [80.0, 90.0, 130.0] }), f64::NAN);
        if (s_6968.lamp_.get() > 0.3) {
            self.f_px_617_0((x_6969 - (3 * f_6970)), y_6972, [255.0, 120.0, 90.0], s_6968.lamp_.get());
        }
    }

    fn f_rect_618_1(&self, x_4164: f64, y_4165: f64, w_4166: f64, h_4167: f64, c_4168: &Arr<f64>, a_4169: f64) {
        let mut c_4168 = c_4168.clone();
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_8397: i64 = 0;
        let mut y_2_8398: i64 = 0;
        let mut w_2_8399: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_8397 = ((i32f((x_4164 + 512.0)) | i32i(0)) - 512);;
        y_2_8398 = ((i32f((y_4165 + 512.0)) | i32i(0)) - 512);;
        w_2_8399 = i64f(m::ceil(w_4166));;
        j_4170 = 0;
        'l1: while ((j_4170 as f64) < h_4167) {
            self.f_span_616_1((x_2_8397 as f64), ((x_2_8397 + w_2_8399) as f64), (y_2_8398 + j_4170), &c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_rect_618_2(&self, x_4164: f64, y_4165: f64, w_4166: f64, h_4167: i64, c_4168: &Arr<f64>, a_4169: f64) {
        let mut c_4168 = c_4168.clone();
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_8397: i64 = 0;
        let mut y_2_8398: i64 = 0;
        let mut w_2_8399: i64 = 0;
        if a_4169.is_nan() {
            a_4169 = 1.0;;
        }
        if !(a_4169 > 0.0) {
            return;
        }
        x_2_8397 = ((i32f((x_4164 + 512.0)) | i32i(0)) - 512);;
        y_2_8398 = ((i32f((y_4165 + 512.0)) | i32i(0)) - 512);;
        w_2_8399 = i64f(m::ceil(w_4166));;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_1((x_2_8397 as f64), ((x_2_8397 + w_2_8399) as f64), (y_2_8398 + j_4170), &c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_px_617_1(&self, x_4160: f64, y_4161: i64, c_4162: [f64; 3], a_4163: f64) {
        let mut c_4162 = c_4162;
        let mut a_4163 = a_4163;
        let mut x_2_8396: i64 = 0;
        if a_4163.is_nan() {
            a_4163 = 1.0;;
        }
        if !(a_4163 > 0.0) {
            return;
        }
        x_2_8396 = ((i32f((x_4160 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_8396 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8396 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_8396 as f64), ((x_2_8396 + 1) as f64), ((i32i((y_4161 + 512)) | i32i(0)) - 512), c_4162, a_4163);
    }

    fn f_hl_619(&self, x_4171: i64, y_4172: i64, w_4173: i64, c_4174: &Arr<f64>, a_4175: f64) {
        self.f_rect_618_0(x_4171, y_4172, w_4173, 1, &c_4174, a_4175);
    }

    fn f_px_617_2(&self, x_4160: f64, y_4161: f64, c_4162: &Arr<f64>, a_4163: f64) {
        let mut c_4162 = c_4162.clone();
        let mut a_4163 = a_4163;
        let mut x_2_8396: i64 = 0;
        if a_4163.is_nan() {
            a_4163 = 1.0;;
        }
        if !(a_4163 > 0.0) {
            return;
        }
        x_2_8396 = ((i32f((x_4160 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_8396 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8396 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_1((x_2_8396 as f64), ((x_2_8396 + 1) as f64), ((i32f((y_4161 + 512.0)) | i32i(0)) - 512), &c_4162, a_4163);
    }

    fn f_px_617_3(&self, x_4160: i64, y_4161: f64, c_4162: [f64; 3], a_4163: f64) {
        let mut c_4162 = c_4162;
        let mut a_4163 = a_4163;
        let mut x_2_8396: i64 = 0;
        if a_4163.is_nan() {
            a_4163 = 1.0;;
        }
        if !(a_4163 > 0.0) {
            return;
        }
        x_2_8396 = ((i32i((x_4160 + 512)) | i32i(0)) - 512);;
        if (((x_2_8396 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8396 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_8396 as f64), ((x_2_8396 + 1) as f64), ((i32f((y_4161 + 512.0)) | i32i(0)) - 512), c_4162, a_4163);
    }

    fn f_px_617_4(&self, x_4160: f64, y_4161: f64, c_4162: [f64; 3], a_4163: f64) {
        let mut c_4162 = c_4162;
        let mut a_4163 = a_4163;
        let mut x_2_8396: i64 = 0;
        if a_4163.is_nan() {
            a_4163 = 1.0;;
        }
        if !(a_4163 > 0.0) {
            return;
        }
        x_2_8396 = ((i32f((x_4160 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_8396 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8396 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_8396 as f64), ((x_2_8396 + 1) as f64), ((i32f((y_4161 + 512.0)) | i32i(0)) - 512), c_4162, a_4163);
    }

    fn f_nz_879_2(&self, x_6132: i64, y_6133: i64) -> f64 {
        let l_g_NZ_5958 = self.g_NZ_5958.sl();
        return l_g_NZ_5958.get((((i32i((i32i(y_6133) | i32i(0))) & i32i(63)) * 256) + (i32i((i32i((x_6132 + 8192)) | i32i(0))) & i32i(255))));
    }

    fn f_windowFall_979(&self, s_6973: &R<S8>, cw_6974: &Arr<f64>) {
        let mut P_6975: R<S13> = <R<S13>>::u();
        let mut i_6976: i64 = 0;
        let mut x_6977: f64 = f64::NAN;
        let mut y_6978: f64 = f64::NAN;
        let mut n_6979: i64 = 0;
        let mut c_6980: Arr<f64> = <Arr<f64>>::u();
        let mut j_6981: i64 = 0;
        let mut n_2_9543: i64 = 0;
        let mut n_3_9544: i64 = 0;
        let mut i_2_9545: i64 = 0;
        let mut i_3_9546: i64 = 0;
        let mut y_3_9548: f64 = f64::NAN;
        let mut y_4_9549: f64 = f64::NAN;
        let mut x_3_9551: i64 = 0;
        P_6975 = s_6973.L_.get();
        c_6980 = self.g_CUR_6013.get(10);
        n_6979 = i64f(m::round((16.0 * m::min(1.0, (P_6975.d[3].get() * 1.3)))));;
        i_6976 = 0;;
        'l1: while (i_6976 < n_6979) {
            y_6978 = (((self.f_hsh_622_0(((i_6976 as f64) * 3.7)) * 18.0) + (s_6973.rp_.get() * 0.8)) % 18.0);;
            x_6977 = (97.0 + (((self.f_hsh_622_0(((i_6976 as f64) * 5.3)) * 31.0) + (y_6978 * 0.15)) % 31.0));;
            j_6981 = 0;;
            'l2: while (j_6981 < 3) {
                if (((y_6978 - (j_6981 as f64)) >= 0.0) && ((y_6978 - (j_6981 as f64)) < 16.0)) {
                    self.f_px_617_2(x_6977, (y_6978 - (j_6981 as f64)), &c_6980, 0.5);
                }
                j_6981 = j_6981 + 1;
            }
            i_6976 = i_6976 + 1;
        }
        if (P_6975.d[18].get() > 0.1) {
            i_2_9545 = 0;;
            'l3: while (i_2_9545 < 5) {
                y_3_9548 = (((s_6973.t_.get() * (1.2 + self.f_hsh_622_1(i_2_9545))) + (self.f_hsh_622_1((i_2_9545 * 7)) * 16.0)) % 16.0);;
                self.f_px_617_3(((97 + 2) + (i_2_9545 * 6)), y_3_9548, self.g_WHITE_6022, (0.7 * P_6975.d[18].get()));
                if (y_3_9548 > 1.0) {
                    self.f_px_617_3(((97 + 2) + (i_2_9545 * 6)), (y_3_9548 - 1.0), self.g_WHITE_6022, (0.3 * P_6975.d[18].get()));
                }
                i_2_9545 = i_2_9545 + 1;
            }
        }
        n_2_9543 = i64f(m::round((14.0 * m::max(m::max(P_6975.d[20].get(), P_6975.d[21].get()), P_6975.d[19].get()))));;
        i_3_9546 = 0;;
        'l4: while (i_3_9546 < n_2_9543) {
            y_4_9549 = (((self.f_hsh_622_0(((i_3_9546 as f64) * 3.7)) * 16.0) + (s_6973.fp_.get() * (if (P_6975.d[19].get() > 0.4) { 3.0 } else { 0.8 }))) % 16.0);;
            self.f_px_617_4((97.0 + (((self.f_hsh_622_0(((i_3_9546 as f64) * 5.3)) * 31.0) + ((s_6973.fp_.get() * 0.4) * P_6975.d[0].get())) % 31.0)), y_4_9549, [255.0, 255.0, 255.0], 0.95);
            i_3_9546 = i_3_9546 + 1;
        }
        if (P_6975.d[15].get() > 0.1) {
            x_3_9551 = 97;;
            'l5: while (x_3_9551 < 128) {
                if (x_3_9551 < 117) {
                    n_3_9544 = i64f(m::round((P_6975.d[15].get() * (1.2 + (1.3 * self.f_nz_879_2((x_3_9551 * 4), 9))))));;
                    if (n_3_9544 != 0) {
                        self.f_rect_618_0(x_3_9551, (16 - n_3_9544), 1, n_3_9544, &cw_6974, f64::NAN);
                    }
                }
                x_3_9551 = x_3_9551 + 1;
            }
        }
    }

    fn f_span_616_2(&self, x0_4150: f64, x1_4151: f64, y_4152: i64, c_4153: [f64; 3], a_4154: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x0_4150 = x0_4150;
        let mut x1_4151 = x1_4151;
        let mut i_4155: f64 = f64::NAN;
        let mut e_4156: f64 = f64::NAN;
        let mut r_4157: f64 = f64::NAN;
        let mut g_4158: f64 = f64::NAN;
        let mut b_4159: f64 = f64::NAN;
        if (((y_4152 as f64) < self.g_clip_6.y0_.get()) || ((y_4152 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        if (x0_4150 < self.g_clip_6.x0_.get()) {
            x0_4150 = self.g_clip_6.x0_.get();;
        }
        if (x1_4151 > self.g_clip_6.x1_.get()) {
            x1_4151 = self.g_clip_6.x1_.get();;
        }
        i_4155 = ((((y_4152 * 128) as f64) + x0_4150) * 3.0);
        e_4156 = ((((y_4152 * 128) as f64) + x1_4151) * 3.0);
        r_4157 = c_4153[0];
        g_4158 = c_4153[1];
        b_4159 = c_4153[2];
        if (a_4154 >= 1) {
            'l1: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, r_4157);;
                l_g_fb_5.setf((i_4155 + 1.0), g_4158);;
                l_g_fb_5.setf((i_4155 + 2.0), b_4159);;
                i_4155 = (i_4155 + 3.0);;
            }
        } else {
            'l2: while (i_4155 < e_4156) {
                l_g_fb_5.setf(i_4155, (((l_g_fb_5.getif(i_4155) as f64) + ((r_4157 - (l_g_fb_5.getif(i_4155) as f64)) * (a_4154 as f64))) + 0.5));;
                l_g_fb_5.setf((i_4155 + 1.0), (((l_g_fb_5.getif((i_4155 + 1.0)) as f64) + ((g_4158 - (l_g_fb_5.getif((i_4155 + 1.0)) as f64)) * (a_4154 as f64))) + 0.5));;
                l_g_fb_5.setf((i_4155 + 2.0), (((l_g_fb_5.getif((i_4155 + 2.0)) as f64) + ((b_4159 - (l_g_fb_5.getif((i_4155 + 2.0)) as f64)) * (a_4154 as f64))) + 0.5));;
                i_4155 = (i_4155 + 3.0);;
            }
        }
    }

    fn f_rect_618_3(&self, x_4164: i64, y_4165: i64, w_4166: i64, h_4167: i64, c_4168: [f64; 3], a_4169: i64) {
        let mut c_4168 = c_4168;
        let mut a_4169 = a_4169;
        let mut j_4170: i64 = 0;
        let mut x_2_8397: i64 = 0;
        let mut y_2_8398: i64 = 0;
        let mut w_2_8399: i64 = 0;
        if false {
            a_4169 = 1;;
        }
        if !(a_4169 > 0) {
            return;
        }
        x_2_8397 = ((i32i((x_4164 + 512)) | i32i(0)) - 512);;
        y_2_8398 = ((i32i((y_4165 + 512)) | i32i(0)) - 512);;
        w_2_8399 = w_4166;;
        j_4170 = 0;
        'l1: while (j_4170 < h_4167) {
            self.f_span_616_2((x_2_8397 as f64), ((x_2_8397 + w_2_8399) as f64), (y_2_8398 + j_4170), c_4168, a_4169);
            j_4170 = j_4170 + 1;
        }
    }

    fn f_vl_620(&self, x_4176: i64, y_4177: i64, h_4178: i64, c_4179: [f64; 3], a_4180: i64) {
        self.f_rect_618_3(x_4176, y_4177, 1, h_4178, c_4179, a_4180);
    }

    fn f_windowView_977(&self, s_6951: &R<S8>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_RB_6092 = self.g_RB_6092.sl();
        let mut x_6952: i64 = 0;
        let mut y_6953: i64 = 0;
        let mut P_6954: R<S13> = <R<S13>>::u();
        let mut f_6955: f64 = f64::NAN;
        let mut A_6956: Arr<f64> = <Arr<f64>>::u();
        let mut B_6957: Arr<f64> = <Arr<f64>>::u();
        let mut i_6958: i64 = 0;
        let mut c_6959: Arr<f64> = <Arr<f64>>::u();
        let mut cr_6960: Arr<f64> = <Arr<f64>>::u();
        let mut v_6961: f64 = f64::NAN;
        let mut a_6962: f64 = f64::NAN;
        let mut d_6963: f64 = f64::NAN;
        let mut F_6964: f64 = f64::NAN;
        let mut u_6965: i64 = 0;
        let mut w_6966: R<S25> = <R<S25>>::u();
        let mut cw_6967: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9513: i64 = 0;
        let mut y_3_9514: i64 = 0;
        let mut y_4_9515: i64 = 0;
        let mut y_5_9516: i64 = 0;
        let mut y_6_9517: i64 = 0;
        let mut f_2_9518: f64 = f64::NAN;
        let mut f_4_9520: Arr<f64> = <Arr<f64>>::u();
        let mut f_5_9521: f64 = f64::NAN;
        let mut x_3_9525: f64 = f64::NAN;
        let mut x_4_9526: i64 = 0;
        let mut x_5_9527: i64 = 0;
        let mut x_6_9528: i64 = 0;
        let mut x_7_9529: f64 = f64::NAN;
        let mut x_8_9530: i64 = 0;
        let mut x_9_9531: i64 = 0;
        let mut i_3_9533: i64 = 0;
        let mut i_4_9534: i64 = 0;
        let mut i_5_9535: i64 = 0;
        let mut v_3_9538: i64 = 0;
        let mut v_4_9539: f64 = f64::NAN;
        let mut u_3_9541: f64 = f64::NAN;
        P_6954 = s_6951.L_.get();
        c_6959 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        cr_6960 = self.g_CUR_6013.get(10);
        d_6963 = (s_6951.dr_.get() * 0.5);
        F_6964 = s_6951.fa_.get();
        cw_6967 = Arr::<f64>::of(vec![1e-7, 1e-7, 1e-7]);
        y_6953 = 0;;
        'l1: while (y_6953 < 12) {
            f_6955 = (((y_6953 as f64) / 11.0) * 2.0);;
            A_6956 = (if (f_6955 < 1.0) { self.g_CUR_6013.get(0) } else { self.g_CUR_6013.get(1) });;
            B_6957 = (if (f_6955 < 1.0) { self.g_CUR_6013.get(1) } else { self.g_CUR_6013.get(2) });;
            f_2_9518 = (if (f_6955 < 1.0) { f_6955 } else { (f_6955 - 1.0) });;
            x_6952 = 97;;
            'l2: while (x_6952 < (127 + 1)) {
                i_6958 = (((y_6953 * 128) + x_6952) * 3);;
                l_g_fb_5.set(i_6958, (A_6956.get(0) + ((B_6957.get(0) - A_6956.get(0)) * f_2_9518)));;
                l_g_fb_5.set((i_6958 + 1), (A_6956.get(1) + ((B_6957.get(1) - A_6956.get(1)) * f_2_9518)));;
                l_g_fb_5.set((i_6958 + 2), (A_6956.get(2) + ((B_6957.get(2) - A_6956.get(2)) * f_2_9518)));;
                a_6962 = m::max(m::max((P_6954.d[9].get() * 0.9), P_6954.d[1].get()), (P_6954.d[12].get() * 0.7));;
                if (a_6962 > 0.03) {
                    v_6961 = self.f_nz_879_1(((((x_6952 as f64) * 1.1) - d_6963) + 90.0), (((y_6953 as f64) * 3.4) + 20.0));;
                    if (v_6961 > 0.44) {
                        self.f_bl_912_0(i_6958, (if (v_6961 > 0.58) { self.g_CUR_6013.at(8).get(0) } else { self.g_CUR_6013.at(9).get(0) }), (if (v_6961 > 0.58) { self.g_CUR_6013.at(8).get(1) } else { self.g_CUR_6013.at(9).get(1) }), (if (v_6961 > 0.58) { self.g_CUR_6013.at(8).get(2) } else { self.g_CUR_6013.at(9).get(2) }), ((0.62 * a_6962) * (if (y_6953 > 9) { 0.4 } else { 1.0 })));
                    }
                }
                if (F_6964 > 0.02) {
                    self.f_bl_912_2(i_6958, 238, 226, 255, ((F_6964 * 0.4) * m::max(0.0, (1.0 - (((x_6952 - 102).abs() as f64) / 14.0)))));
                }
                x_6952 = x_6952 + 1;
            }
            y_6953 = y_6953 + 1;
        }
        if (P_6954.d[11].get() > 0.05) {
            u_6965 = (i64f(m::round((((s_6951.dr_.get() * 0.5) + 12.0) % 46.0))) - 12);;
            y_2_9513 = 0;;
            'l3: while (y_2_9513 < 5) {
                x_3_9525 = vg(&([4.0, 2.0, 0.0, 0.0, 1.0]), y_2_9513);;
                'l4: while (x_3_9525 < vg(&([8.0, 11.0, 13.0, 15.0, 14.0]), y_2_9513)) {
                    if (((((97 + u_6965) as f64) + x_3_9525) >= 97.0) && ((((97 + u_6965) as f64) + x_3_9525) < 128.0)) {
                        f_4_9520 = (if (y_2_9513 > 3) { self.g_CUR_6013.get(9) } else { (if ((y_2_9513 > 2) && (x_3_9525 > 5.0)) { self.g_CUR_6013.get(9) } else { self.g_CUR_6013.get(8) }) });;
                        self.f_bl_912_1((((((((y_2_9513 + 2) * 128) + 97) + u_6965) as f64) + x_3_9525) * 3.0), f_4_9520.get(0), f_4_9520.get(1), f_4_9520.get(2), self.f_smooth01_150_3(P_6954.d[11].get(), 0, 1));
                    }
                    x_3_9525 = x_3_9525 + 1.0;
                }
                y_2_9513 = y_2_9513 + 1;
            }
        }
        if ((((l_g_HW_6017.get(2) > 0.3) && (P_6954.d[9].get() < 0.5)) && (P_6954.d[10].get() < 0.3)) && (P_6954.d[1].get() < 0.3)) {
            i_3_9533 = 0;;
            'l5: while (i_3_9533 < 5) {
                x_4_9526 = ((99 + (i_3_9533 * 6)) - (i32i(i_3_9533) & i32i(1)));;
                y_3_9514 = (1 + ((i_3_9533 * 7) % 6));;
                self.f_bl_912_2((((y_3_9514 * 128) + x_4_9526) * 3), 220, 230, 255, (((l_g_HW_6017.get(2) - 0.3) * 0.8) * (1.0 - P_6954.d[9].get())));
                i_3_9533 = i_3_9533 + 1;
            }
        }
        self.f_lit_911(self.g_ISC_5980.get(1), [0.4, 0.2, 0.3], &c_6959, 0);
        x_5_9527 = 97;;
        'l6: while (x_5_9527 < 112) {
            v_3_9538 = i64f(m::round((2.4 - (((x_5_9527 - 97) as f64) * 0.17))));;
            y_4_9515 = 0;;
            'l7: while (y_4_9515 < v_3_9538) {
                self.f_bl_912_4(((((11 - y_4_9515) * 128) + x_5_9527) * 3), ((c_6959.get(0) + self.g_CUR_6013.at(2).get(0)) / 2.0), ((c_6959.get(1) + self.g_CUR_6013.at(2).get(1)) / 2.0), ((c_6959.get(2) + self.g_CUR_6013.at(2).get(2)) / 2.0), 1);
                y_4_9515 = y_4_9515 + 1;
            }
            x_5_9527 = x_5_9527 + 1;
        }
        y_5_9516 = 12;;
        'l8: while (y_5_9516 < 16) {
            x_6_9528 = 97;;
            'l9: while (x_6_9528 < 128) {
                i_4_9534 = (((y_5_9516 * 128) + x_6_9528) * 3);;
                f_5_9521 = (((y_5_9516 - 12) as f64) / 4.0);;
                l_g_fb_5.set(i_4_9534, (self.g_CUR_6013.at(3).get(0) + ((self.g_CUR_6013.at(4).get(0) - self.g_CUR_6013.at(3).get(0)) * f_5_9521)));;
                l_g_fb_5.set((i_4_9534 + 1), (self.g_CUR_6013.at(3).get(1) + ((self.g_CUR_6013.at(4).get(1) - self.g_CUR_6013.at(3).get(1)) * f_5_9521)));;
                l_g_fb_5.set((i_4_9534 + 2), (self.g_CUR_6013.at(3).get(2) + ((self.g_CUR_6013.at(4).get(2) - self.g_CUR_6013.at(3).get(2)) * f_5_9521)));;
                v_4_9539 = self.f_nz_879_0((((x_6_9528 as f64) * 3.4) + (s_6951.wf_.get() * 0.35)), ((y_5_9516 * 11) + 4));;
                if (v_4_9539 > (0.66 - (0.1 * m::min(1.5, P_6954.d[5].get())))) {
                    self.f_bl_912_0(i_4_9534, cr_6960.get(0), cr_6960.get(1), cr_6960.get(2), (0.3 + (0.12 * m::min(3.0, P_6954.d[5].get()))));
                }
                x_6_9528 = x_6_9528 + 1;
            }
            y_5_9516 = y_5_9516 + 1;
        }
        u_3_9541 = (((s_6951.t_.get() * 1.1) + 6.0) % 66.0);;
        x_7_9529 = (if (u_3_9541 < 33.0) { (98.0 + u_3_9541) } else { (164.0 - u_3_9541) });;
        self.f_harbourBoat_978(&s_6951, i64f(m::round((if (x_7_9529 > 97.0) { x_7_9529 } else { 97.0 }))), (if (u_3_9541 < 33.0) { 1 } else { (-1) }));
        self.f_lit_911([255.0, 255.0, 255.0], [1.0, 0.6, 0.7], &cw_6967, 0);
        i_5_9535 = 0;;
        'l10: while (i_5_9535 < 3) {
            w_6966 = self.g_HOUSE_6108.get(i_5_9535);;
            self.f_lit_911(self.f_C_1(w_6966._4_.get()), [0.7, 0.45, 0.4], &c_6959, 0);
            self.f_rect_618_1(w_6966._0_.get(), ((12.0 - w_6966._3_.get()) - 2.0), w_6966._2_.get(), (w_6966._3_.get() + 2.0), &c_6959, f64::NAN);
            self.f_lit_911(self.f_C_1((if (i_5_9535 == 1) { [88.0, 120.0, 176.0] } else { [208.0, 88.0, 88.0] })), [0.7, 0.5, 0.5], &c_6959, 0);
            self.f_rect_618_2((w_6966._0_.get() + 1.0), ((12.0 - w_6966._3_.get()) - 3.0), (w_6966._2_.get() - 2.0), 1, &(if (P_6954.d[15].get() > 0.5) { cw_6967.clone() } else { c_6959.clone() }), f64::NAN);
            self.f_rect_618_2(w_6966._0_.get(), ((12.0 - w_6966._3_.get()) - 2.0), w_6966._2_.get(), 1, &(if (P_6954.d[15].get() > 0.75) { cw_6967.clone() } else { c_6959.clone() }), f64::NAN);
            x_8_9530 = 0;;
            'l11: while (x_8_9530 < 2) {
                self.f_px_617_1(((w_6966._0_.get() + 1.0) + ((x_8_9530 * 3) as f64)), 10, (if ((s_6951.lamp_.get() > 0.5) && (((i_5_9535 + x_8_9530) % 3) != 2)) { [255.0, 214.0, 120.0] } else { [70.0, 66.0, 110.0] }), (if (s_6951.lamp_.get() > 0.5) { 1.0 } else { 0.8 }));
                x_8_9530 = x_8_9530 + 1;
            }
            i_5_9535 = i_5_9535 + 1;
        }
        self.f_lit_911(self.g_ISC_5980.get(2), [0.5, 0.3, 0.3], &c_6959, 0);
        self.f_hl_619(109, 12, 19, &c_6959, f64::NAN);
        if (P_6954.d[10].get() > 0.03) {
            y_6_9517 = 0;;
            'l12: while (y_6_9517 < 16) {
                x_9_9531 = 97;;
                'l13: while (x_9_9531 < 128) {
                    self.f_bl_912_0((((y_6_9517 * 128) + x_9_9531) * 3), self.g_CUR_6013.at(2).get(0), self.g_CUR_6013.at(2).get(1), self.g_CUR_6013.at(2).get(2), (P_6954.d[10].get() * (if (y_6_9517 < 5) { 0.55 } else { 0.78 })));
                    x_9_9531 = x_9_9531 + 1;
                }
                y_6_9517 = y_6_9517 + 1;
            }
        }
        self.f_windowFall_979(&s_6951, &cw_6967);
        self.f_vl_620(112, 0, 16, [l_g_RB_6092.get(((5 * 384) + 285)), l_g_RB_6092.get(((5 * 384) + 286)), l_g_RB_6092.get(((5 * 384) + 287))], 1);
    }

    fn f_compass_976(&self, s_6939: &R<S8>) {
        let mut a_6940: f64 = f64::NAN;
        let mut x_6941: i64 = 0;
        let mut y_6942: i64 = 0;
        let mut u_6943: i64 = 0;
        let mut v_6944: f64 = f64::NAN;
        let mut l_6945: f64 = f64::NAN;
        let mut w_6946: f64 = f64::NAN;
        let mut c_6947: f64 = f64::NAN;
        let mut n_6948: f64 = f64::NAN;
        let mut r_6949: Arr<f64> = <Arr<f64>>::u();
        let mut b_6950: Arr<f64> = <Arr<f64>>::u();
        a_6940 = s_6939.cn_.get();
        c_6947 = m::cos(a_6940);
        n_6948 = m::sin(a_6940);
        r_6949 = self.f_tint_955([232.0, 48.0, 72.0], [0.8, 0.7, 0.8]);
        b_6950 = self.f_tint_955([72.0, 104.0, 168.0], [0.6, 0.6, 0.7]);
        y_6942 = (-3);;
        'l1: while (y_6942 <= 3) {
            x_6941 = (-6);;
            'l2: while (x_6941 <= 6) {
                u_6943 = x_6941;;
                v_6944 = (((-y_6942) as f64) * 1.75);;
                l_6945 = (((u_6943 as f64) * n_6948) + (v_6944 * c_6947));;
                w_6946 = m::abs((((u_6943 as f64) * c_6947) - (v_6944 * n_6948)));;
                if ((m::abs(l_6945) < 5.3) && (w_6946 < (1.8 * (1.0 - (m::abs(l_6945) / 6.4))))) {
                    self.f_px_617_2(((114.5 - 0.5) + (x_6941 as f64)), ((58.5 - 0.5) + (y_6942 as f64)), &(if (l_6945 > 0.0) { r_6949.clone() } else { b_6950.clone() }), f64::NAN);
                }
                x_6941 = x_6941 + 1;
            }
            y_6942 = y_6942 + 1;
        }
    }

    fn f_deskBeam_973(&self, s_6912: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_OUT_6104 = self.g_OUT_6104.sl();
        let mut th_6913: f64 = f64::NAN;
        let mut sn_6914: f64 = f64::NAN;
        let mut cs_6915: f64 = f64::NAN;
        let mut a_6916: f64 = f64::NAN;
        let mut y_6917: i64 = 0;
        let mut x_6918: i64 = 0;
        let mut m_6919: f64 = f64::NAN;
        let mut hw_6920: f64 = f64::NAN;
        let mut d_6921: f64 = f64::NAN;
        let mut p_6922: i64 = 0;
        let mut d_2_9494: f64 = f64::NAN;
        th_6913 = (s_6912.t_.get() * 0.62);
        sn_6914 = m::sin(th_6913);
        cs_6915 = m::cos(th_6913);
        a_6916 = ((s_6912.lamp_.get() * (((0.16 * l_g_HW_6017.get(0)) + (0.4 * l_g_HW_6017.get(1))) + (0.55 * l_g_HW_6017.get(2)))) * self.f_smooth01_150_2(sn_6914, 0.1, 0.5));
        if (a_6916 < 0.01) {
            return;
        }
        y_6917 = 47;;
        'l1: while (y_6917 < 64) {
            m_6919 = (14.0 + ((cs_6915 / sn_6914) * (20.0 + (((y_6917 - 47) as f64) * 1.5))));;
            hw_6920 = (7.0 + (((y_6917 - 47) as f64) * 0.45));;
            x_6918 = 0.max(i64f(m::ceil((m_6919 - hw_6920))));;
            'l2: while ((x_6918 as f64) < m::min(128.0, (m_6919 + hw_6920))) {
                'c2: {
                    p_6922 = ((y_6917 * 128) + x_6918);;
                    if !(l_g_OUT_6104.geti(p_6922) != 0) {
                        break 'c2;
                    }
                    d_6921 = (1.0 - (m::abs(((x_6918 as f64) - m_6919)) / hw_6920));;
                    d_2_9494 = (m::min(1.0, (d_6921 * 2.2)) * a_6916);;
                    self.f_ad_972((p_6922 * 3), 255.0, 226.0, 150.0, (d_2_9494 * 1.15));
                }
                x_6918 = x_6918 + 1;
            }
            y_6917 = y_6917 + 1;
        }
    }

    fn f_deskLamp_975(&self, s_6925: &R<S8>) {
        let l_g_HW_6017 = self.g_HW_6017.sl();
        let l_g_OUT_6104 = self.g_OUT_6104.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6926: f64 = f64::NAN;
        let mut j_6927: i64 = 0;
        let mut x_6928: i64 = 0;
        let mut y_6929: i64 = 0;
        let mut d_6930: f64 = f64::NAN;
        let mut p_6931: i64 = 0;
        let mut i_6932: i64 = 0;
        let mut c_6933: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6934: Arr<f64> = <Arr<f64>>::u();
        let mut br_6935: Arr<f64> = <Arr<f64>>::u();
        let mut k_6936: f64 = f64::NAN;
        let mut q_6937: Arr<f64> = <Arr<f64>>::u();
        let mut gl_6938: f64 = f64::NAN;
        let mut y_3_9497: i64 = 0;
        let mut x_3_9499: f64 = f64::NAN;
        let mut p_3_9501: f64 = f64::NAN;
        let mut d_3_9503: f64 = f64::NAN;
        let mut d_4_9504: f64 = f64::NAN;
        a_6926 = s_6925.dl_.get();
        c_6933 = self.f_tint_955([56.0, 176.0, 128.0], [0.7, 0.6, 0.7]);
        hi_6934 = self.f_tint_955([160.0, 240.0, 200.0], [0.9, 0.8, 0.8]);
        br_6935 = self.f_tint_955([240.0, 184.0, 72.0], [0.8, 0.8, 0.8]);
        k_6936 = (((0.5 * l_g_HW_6017.get(0)) + (0.8 * l_g_HW_6017.get(1))) + l_g_HW_6017.get(2));
        if (a_6926 > 0.01) {
            y_6929 = 42;;
            'l1: while (y_6929 < 64) {
                x_6928 = 88;;
                'l2: while (x_6928 < 128) {
                    'c2: {
                        p_6931 = ((y_6929 * 128) + x_6928);;
                        if !(l_g_OUT_6104.geti(p_6931) != 0) {
                            break 'c2;
                        }
                        d_6930 = (((x_6928 - 120).abs() as f64) / (7.0 + (((y_6929 - 41) as f64) * 1.9)));;
                        if (d_6930 >= 1.0) {
                            break 'c2;
                        }
                        d_3_9503 = ((((1.0 - (d_6930 * d_6930)) * (1.0 - ((0.max((y_6929 - 52)) as f64) * 0.05))) * a_6926) * k_6936);;
                        p_6931 = (p_6931 * 3);;
                        l_g_fb_5.set(p_6931, m::min(255.0, (((l_g_fb_5.geti(p_6931) as f64) * (1.0 + (0.5 * d_3_9503))) + (76.0 * d_3_9503))));;
                        l_g_fb_5.set((p_6931 + 1), m::min(255.0, (((l_g_fb_5.geti((p_6931 + 1)) as f64) * (1.0 + (0.36 * d_3_9503))) + (42.0 * d_3_9503))));;
                        l_g_fb_5.set((p_6931 + 2), m::min(255.0, (((l_g_fb_5.geti((p_6931 + 2)) as f64) * (1.0 + (0.05 * d_3_9503))) + (4.0 * d_3_9503))));;
                    }
                    x_6928 = x_6928 + 1;
                }
                y_6929 = y_6929 + 1;
            }
        }
        self.f_rect_618_0(119, 36, 3, 1, &br_6935, f64::NAN);
        j_6927 = 0;;
        'l3: while (j_6927 < 5) {
            i_6932 = 0;;
            'l4: while ((i_6932 as f64) < self.g_SHD_6105.at(j_6927)[1]) {
                'c4: {
                    x_3_9499 = (self.g_SHD_6105.at(j_6927)[0] + (i_6932 as f64));;
                    if (x_3_9499 > 127.0) {
                        break 'c4;
                    }
                    y_3_9497 = (37 + j_6927);;
                    d_4_9504 = ((i_6932 as f64) / self.g_SHD_6105.at(j_6927)[1]);;
                    q_6937 = (if (j_6927 == 4) { br_6935.clone() } else { (if (((j_6927 == 1) && (d_4_9504 > 0.15)) && (d_4_9504 < 0.55)) { hi_6934.clone() } else { c_6933.clone() }) });
                    gl_6938 = (if (j_6927 == 4) { 0.3 } else { ((0.42 + (0.14 * (j_6927 as f64))) - (m::abs((d_4_9504 - 0.5)) * 0.3)) });
                    p_3_9501 = ((((y_3_9497 * 128) as f64) + x_3_9499) * 3.0);;
                    l_g_fb_5.setf(p_3_9501, (q_6937.get(0) + (((((if (j_6927 == 4) { 255 } else { (120 + (j_6927 * 26)) }) as f64) - q_6937.get(0)) * a_6926) * gl_6938)));;
                    l_g_fb_5.setf((p_3_9501 + 1.0), (q_6937.get(1) + (((255.0 - q_6937.get(1)) * a_6926) * gl_6938)));;
                    l_g_fb_5.setf((p_3_9501 + 2.0), (q_6937.get(2) + (((150.0 - q_6937.get(2)) * a_6926) * gl_6938)));;
                }
                i_6932 = i_6932 + 1;
            }
            j_6927 = j_6927 + 1;
        }
        if (a_6926 > 0.01) {
            self.f_hl_619(114, 42, 13, &Arr::<f64>::of(vec![255.0, 244.0, 190.0]), (a_6926 * 0.9));
            self.f_hl_619(98, 33, 7, &Arr::<f64>::of(vec![255.0, 220.0, 140.0]), (a_6926 * 0.4));
        }
    }

    fn f_anon_983(&self, c_7013: &R<S9>, o_7014: &R<S0>) {
        let l_g_INX0_5967 = self.g_INX0_5967.sl();
        let l_g_INX1_5968 = self.g_INX1_5968.sl();
        let mut k_7015: R<S12> = <R<S12>>::u();
        let mut s_7016: R<S8> = <R<S8>>::u();
        let mut P_7017: R<S13> = <R<S13>>::u();
        let mut dt_7018: f64 = f64::NAN;
        let mut a_7019: f64 = f64::NAN;
        let mut e_7020: R<S1> = <R<S1>>::u();
        let mut i_7021: i64 = 0;
        let mut u_7022: f64 = f64::NAN;
        let mut sf_7023: R<S14> = <R<S14>>::u();
        let mut msk_7024: Arr<f64> = <Arr<f64>>::u();
        let mut q9_7025: i64 = 0;
        k_7015 = self.f_wk_88(&c_7013, &o_7014);
        s_7016 = self.f_state_920(&k_7015, &c_7013, &o_7014);
        P_7017 = s_7016.L_.get();
        dt_7018 = k_7015.dt_.get();
        self.f_surface_938(&s_7016);
        self.f_ride_945(&s_7016, dt_7018);
        sf_7023 = { let t0 = s_7016.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S21 { id_: Cell::new(Sym(138)), x0_: Cell::new(8.0), x1_: Cell::new(112.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(34.0), top_: Cell::new(4.0), base_: Cell::new(21.0), ground_: Cell::new(32.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(67)), free_: Cell::new([14.0, 56.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(139)) })); s_7016.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&sf_7023, s_7016.L_.r().d[4].get(), s_7016.t_.get());
        s_7016.fa_.set(m::max(1e-9, sf_7023.flash_.get()));;
        self.f_skyFill_923();
        self.f_heavens_925(&s_7016);
        e_7020 = self.f_evOf_161(&c_7013, Sym(143));;
        if ((e_7020.clone().some() && (P_7017.d[9].get() < 0.4)) && !tr(P_7017.d[1].get())) {
            i_7021 = 0;;
            'l1: while (i_7021 < 14) {
                u_7022 = ((e_7020.p_.get() * 1.3) - ((i_7021 as f64) * 0.02));;
                if ((u_7022 > 0.0) && (u_7022 < 1.0)) {
                    self.f_dot_913_2((60.0 + (u_7022 * 30.0)), (5.0 + (u_7022 * 11.0)), [230.0, 244.0, 255.0], ((1.0 - ((i_7021 as f64) / 14.0)) * self.f_env_151(u_7022, 0.1, 0.85)));
                }
                i_7021 = i_7021 + 1;
            }
        }
        self.f_tones_927();
        if (P_7017.d[11].get() > 0.02) {
            a_7019 = self.f_smooth01_150_3(P_7017.d[11].get(), 0, 1);;
            self.f_showCloud_926(&self.g_CU1_6011, ((((s_7016.dr_.get() * 0.9) + 6.0) % 170.0) - 40.0), 5, 1, a_7019, &self.g_CS_6038);
            self.f_showCloud_926(&self.g_CU2_6012, ((((s_7016.dr_.get() * 0.9) + 92.0) % 170.0) - 40.0), 11, 1, a_7019, &self.g_CS_6038);
        }
        if (P_7017.d[12].get() > 0.02) {
            self.f_wisps_929(&s_7016);
        }
        if (P_7017.d[9].get() > 0.02) {
            self.f_overcast2_928(&s_7016);
        }
        if (P_7017.d[1].get() > 0.02) {
            self.f_stormMass_930(&s_7016);
        }
        if tr(s_7016.sfr_.r().on_.get()) {
            msk_7024 = Arr::<f64>::of(vec![]);
            q9_7025 = 0;
            'l2: while (q9_7025 < 8192) {
                msk_7024.set(q9_7025, ((if (((q9_7025 % 128) > l_g_INX0_5967.geti((i32i(q9_7025) >> (7 & 31)))) && ((q9_7025 % 128) < l_g_INX1_5968.geti((i32i(q9_7025) >> (7 & 31))))) { 1 } else { 0 }) as f64));;
                q9_7025 = q9_7025 + 1;
            }
            if tr(s_7016.sfr_.r().on_.get()) {
                self.f_draw_610(&s_7016.sfr_.get(), &self.g_fb_5, 128.0, 64.0, &self.g_HW_6017, &Arr::<Arr<f64>>::of(vec![self.g_CUR_6013.get(0), self.g_CUR_6013.get(1), self.g_CUR_6013.get(2)]), &<Arr<Arr<f64>>>::u(), &msk_7024);
            }
        }
        if (s_7016.bow_.get() > 5.0) {
            self.f_rainbow_931(&s_7016);
        }
        self.f_rainCloud_936(&s_7016);
        if (s_7016.lamp_.get() > 0.01) {
            self.f_beam_933(&s_7016);
        }
        if (P_7017.d[10].get() > 0.03) {
            self.f_bank_935(&s_7016, P_7017.d[10].get(), 20, 1.3, 9, 40, 0);
        }
        self.f_farSea_939(&s_7016);
        if (P_7017.d[14].get() > 0.05) {
            self.f_farIce_962(&s_7016);
        }
        self.f_island_932(&s_7016);
        self.f_surf_953(&s_7016);
        self.f_gulls_954(&s_7016);
        if (P_7017.d[10].get() > 0.03) {
            self.f_bank_935(&s_7016, (P_7017.d[10].get() * 0.85), 28, 2.0, 9, 44, 90);
        }
        self.f_nearSea_940(&s_7016);
        if (P_7017.d[11].get() > 0.03) {
            self.f_shade_981(&s_7016);
        }
        self.f_shoal_942(&s_7016);
        self.f_deepLife_943(&s_7016, dt_7018);
        self.f_blowhole_944(&s_7016);
        self.f_rainFall_957(&s_7016, 1);
        self.f_drawShip_949(&s_7016);
        if ((P_7017.d[3].get() * P_7017.d[18].get()) > 0.4) {
            self.f_scuppers_958(&s_7016);
        }
        self.f_wash_950(&s_7016);
        if (P_7017.d[13].get() > 0.4) {
            self.f_plume_951(&s_7016, dt_7018);
        }
        self.f_floes_961(&s_7016);
        if (P_7017.d[10].get() > 0.03) {
            self.f_bank_935(&s_7016, (P_7017.d[10].get() * 0.8), 35, 3.4, 15, 46, 150);
        }
        self.f_lamps_967(&s_7016);
        self.f_rainFall_957(&s_7016, 0);
        self.f_hailFall_959(&s_7016);
        if ((P_7017.d[20].get() + P_7017.d[21].get()) > 0.02) {
            self.f_flakes_960(&s_7016);
        }
        self.f_slap_952(&s_7016, dt_7018);
        self.f_beads_966(&s_7016);
        self.f_mistOn_964(P_7017.d[22].get(), &s_7016);
        self.f_ferns_965(P_7017.d[23].get());
        self.f_rim_963();
        self.f_shine_980(&s_7016, 0);
        self.f_roomPaint_970(&s_7016);
        self.f_shine_980(&s_7016, 1);
        self.f_caustic_971(&s_7016);
        self.f_windowView_977(&s_7016);
        self.f_compass_976(&s_7016);
        self.f_deskBeam_973(&s_7016);
        self.f_deskLamp_975(&s_7016);
    }

    fn f___frame_986(&self, op_7027: f64, t_7028: f64, dt_7029: f64, tod_7030: Sym, wx_7031: Sym, wind_7032: f64, page_7033: Sym, haze_7034: f64, lights_7035: bool, k_7036: f64, tt_7037: f64, p_7038: f64) {
        let mut o_7039: R<S0> = <R<S0>>::u();
        let mut a_7040: R<S1> = <R<S1>>::u();
        let mut q_7041: R<S2> = <R<S2>>::u();
        let mut q_2_9569: R<S2> = <R<S2>>::u();
        let mut q_4_9571: R<S2> = <R<S2>>::u();
        let mut a_2_9572: R<S1> = <R<S1>>::u();
        let mut a_3_9573: R<S1> = <R<S1>>::u();
        let mut a_4_9574: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_985();
        }
        if (op_7027 == 9.0) {
            self.f_anon_611();
            self.g___c_310.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), shipb_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_7039 = R::new(S0 { tod_: Cell::new(tod_7030), wx_: Cell::new(wx_7031), wind_: Cell::new(wind_7032), haze_: Cell::new(haze_7034), lights_: Cell::new(lights_7035), future_: Cell::new(wx_7031), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_7033) });
        self.g___c_310.t_.set(t_7028);;
        self.g___c_310.dt_.set(dt_7029);;
        if (op_7027 == 1.0) {
            q_7041 = self.f_evCtx_154(&o_7039, &self.g___c_310);;
            a_7040 = R::new(S1 { d_: JC::new(self.g___evd_314.getf(k_7036)), t0_: Cell::new(t_7028), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_7037), skip_: Cell::new(false) });;
            self.g___c_310.st_.r().ev_.r().act_.set(a_7040.clone());;
            if (a_7040.d_.r().start_.get()).some() {
                self.call1((a_7040.d_.r().start_.get()), &a_7040.clone(), &q_7041.clone(), &self.g___c_310.clone());
            }
            self.g___skip_312.set(a_7040.skip_.get());;
            self.g___dur_313.set(a_7040.dur_.get());;
            if a_7040.skip_.get() {
                self.g___c_310.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_7027 == 2.0) {
            a_2_9572 = self.g___c_310.st_.r().ev_.r().act_.get();;
            if a_2_9572.clone().some() {
                a_2_9572.tt_.set(tt_7037);;
                a_2_9572.p_.set(p_7038);;
                if (a_2_9572.d_.r().draw_.get()).some() {
                    q_2_9569 = self.f_evCtx_154(&o_7039, &self.g___c_310);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call2((a_2_9572.d_.r().draw_.get()), &a_2_9572.clone(), &q_2_9569.clone(), &self.g___c_310.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_7027 == 3.0) {
            a_3_9573 = self.g___c_310.st_.r().ev_.r().act_.get();;
            if a_3_9573.clone().some() {
                self.g___c_310.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9573.d_.r().end_.get()).some() {
                    q_4_9571 = self.f_evCtx_154(&o_7039, &self.g___c_310);;
                    self.call3((a_3_9573.d_.r().end_.get()), &a_3_9573.clone(), &q_4_9571.clone(), &self.g___c_310.clone());
                }
            }
            return;
        }
        a_4_9574 = self.g___c_310.st_.r().ev_.r().act_.get();;
        if a_4_9574.clone().some() {
            a_4_9574.tt_.set(tt_7037);;
            a_4_9574.p_.set(p_7038);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_983(&self.g___c_310, &o_7039);
        self.f_noClip_19();
    }

    fn f_anon_884(&self) {
        self.g_MISTP_5965.set(self.g_MISTP_5965.r().conv::<f32>());;
    }

    fn call0(&self, f_: u16) {
        match f_ {
            884 => { self.f_anon_884(); },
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

    fn call3(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
